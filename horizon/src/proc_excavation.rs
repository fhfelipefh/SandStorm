use crate::proc_common::{HudLine, hud_line};
use crate::machine::MachineState;
use crate::proc_common::{
    Machine, NEIGHBORS, block_id, center, count, fits, item_id, key_of, level_in_place, offset, particles, put, read_int,
    read_int_or, read_tank, shrink, sound, write_int, write_tank,
};
use crate::proc_power::draw_power;
use crate::proc_water::{Mix, seed_of};
use mod_api::item::containers::ModBlockEntityFields as Fields;
use mod_api::{
    HostTransaction, ITEMS, ItemKey, ItemResource, ItemStack, LevelRef, ServerHost,
};

pub struct SandstoneCrate;

impl Machine for SandstoneCrate {
    fn name(&self) -> &'static str {
        "sandstone_crate"
    }

    fn tick(&self, _: &mut dyn ServerHost, _: [i32; 3], _: &mut Fields) {}
}

pub const QUARRY_CAPACITY: i32 = 50_000;
pub const QUARRY_ENERGY_PER_BLOCK: i32 = 1000;
pub const QUARRY_CYCLE: i32 = 20;
pub const QUARRY_SLOTS: usize = 9;
const CHECKS_PER_TICK: usize = 128;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Scan {
    pub x: i32,
    pub y: i32,
    pub z: i32,
}

impl Scan {
    pub fn start(center: [i32; 3], radius: i32, top: i32) -> Self {
        Self { x: center[0] - radius, y: top, z: center[2] - radius }
    }

    pub fn advance(&mut self, center: [i32; 3], radius: i32) {
        self.x += 1;
        if self.x > center[0] + radius {
            self.x = center[0] - radius;
            self.z += 1;
            if self.z > center[2] + radius {
                self.z = center[2] - radius;
                self.y -= 1;
            }
        }
    }
}

pub fn is_falling_block(block: &str) -> bool {
    matches!(
        block,
        "minecraft:sand"
            | "minecraft:red_sand"
            | "minecraft:suspicious_sand"
            | "minecraft:gravel"
            | "minecraft:suspicious_gravel"
            | "minecraft:anvil"
            | "minecraft:chipped_anvil"
            | "minecraft:damaged_anvil"
            | "minecraft:dragon_egg"
            | "sandstorm:salinized_sand"
            | "sandstorm:electrified_sand"
            | "sandstorm:nanite_quicksand"
    ) || block.ends_with("_concrete_powder")
}

fn excavatable(host: &dyn mod_api::Host, level: LevelRef, pos: [i32; 3]) -> bool {
    let Some(block) = level.block(host, pos) else {
        return false;
    };
    let id = block.id(host);
    is_falling_block(&id)
        || host.block_in_tag(block, "sandstorm:suction_excavatable") == Some(true)
        || host.block_in_tag(block, "minecraft:sand") == Some(true)
}

fn push_out(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3], stack: &ItemStack) -> u32 {
    let resource = ItemResource::of(stack);
    let mut left = stack.count();
    for (step, side) in NEIGHBORS {
        if left == 0 {
            break;
        }
        let neighbor = offset(pos, step);
        if level.has_item_capability(host, neighbor, Some(side.opposite())) != Some(true) {
            continue;
        }
        let Some(target) = level.capability(host, &ITEMS, neighbor, Some(side.opposite())) else {
            continue;
        };
        let moved = host.transaction(|host, tx| {
            let mut moved = 0;
            for index in 0..target.size(host) {
                if moved == left {
                    break;
                }
                moved += target.insert(host, tx, index, &resource, left - moved);
            }
            Ok::<u32, ()>(moved)
        });
        left -= moved.unwrap_or(0).min(left);
    }
    stack.count() - left
}

fn buffer(host: &dyn mod_api::Host, slots: &mut [Option<ItemStack>], stack: ItemStack) -> Option<ItemStack> {
    let mut left = stack.count();
    let limit = host.max_stack_size(stack.item()).unwrap_or(64);
    for slot in slots.iter_mut().flatten() {
        if slot.is_stackable_with(&stack) {
            let added = limit.saturating_sub(slot.count()).min(left);
            if added > 0 && slot.grow(added).is_ok() {
                left -= added;
            }
        }
    }
    let mut rest = stack;
    if left == 0 || rest.set_count(left).is_err() {
        return None;
    }
    match slots.iter_mut().find(|slot| slot.is_none()) {
        Some(slot) => {
            *slot = Some(rest);
            None
        }
        None => Some(rest),
    }
}

pub struct SandSuctionQuarry;

impl Machine for SandSuctionQuarry {
    fn name(&self) -> &'static str {
        "sand_suction_quarry"
    }

    fn admits(&self, _: usize, _: ItemKey) -> Option<bool> {
        Some(false)
    }

    fn hud(&self, data: &[i32]) -> Vec<HudLine> {
        let value = |index: usize| data.get(index).copied().unwrap_or(0);
        let status = match value(2) {
            1 => "sucking",
            2 => "output_full",
            3 => "done",
            _ => "idle",
        };
        vec![
            hud_line("energy_k", vec![(value(0)).to_string()]),
            hud_line("radius", vec![(value(1)).to_string()]),
            hud_line(status, Vec::new()),
            hud_line("total", vec![(value(3)).to_string()]),
        ]
    }

    fn buttons(&self) -> &'static [&'static str] {
        &["radius_down", "radius_up", "radius_down8", "radius_up8", "pause", "restart"]
    }

    fn press(&self, button: usize, fields: &mut Fields) {
        let radius = read_int_or(&fields.nbt, "Radius", 16);
        let changed = match button {
            0 => Some(radius - 1),
            1 => Some(radius + 1),
            2 => Some(radius - 8),
            3 => Some(radius + 8),
            5 => Some(radius),
            _ => None,
        };
        if let Some(changed) = changed {
            write_int(&mut fields.nbt, "Radius", changed.clamp(1, 64));
            write_int(&mut fields.nbt, "InitializedScan", 0);
        } else if button == 4 {
            let paused = read_int(&fields.nbt, "Paused") == 0;
            write_int(&mut fields.nbt, "Paused", i32::from(paused));
        }
    }

    fn tick(&self, host: &mut dyn ServerHost, pos: [i32; 3], fields: &mut Fields) {
        if fields.items.len() < QUARRY_SLOTS {
            return;
        }
        let Some(level) = level_in_place(host) else {
            return;
        };
        let Some((min_y, height)) = level.height(host) else {
            return;
        };
        let radius = read_int_or(&fields.nbt, "Radius", 16).clamp(1, 64);
        let mut scan = Scan { x: read_int(&fields.nbt, "ScanX"), y: read_int(&fields.nbt, "ScanY"), z: read_int(&fields.nbt, "ScanZ") };
        let mut progress = read_int(&fields.nbt, "progress");
        let mut total = read_int(&fields.nbt, "BlocksExcavatedTotal");
        if read_int(&fields.nbt, "InitializedScan") == 0 {
            scan = Scan::start(pos, radius, min_y + height - 1);
            progress = 0;
        }
        let mut state = MachineState::new(QUARRY_CYCLE);
        state.max_energy = QUARRY_CAPACITY;
        state.energy = read_int(&fields.nbt, "energy");
        draw_power(host, pos, &mut state);
        let mut energy = state.energy;

        if level.game_time(host).unwrap_or(0) % 5 == 0 {
            for slot in fields.items.iter_mut().take(QUARRY_SLOTS) {
                if let Some(stack) = slot.clone() {
                    let moved = push_out(host, level, pos, &stack);
                    if moved > 0 {
                        *slot = stack.shrink(moved);
                    }
                }
            }
        }

        let mut status = 0;
        let mut working = false;
        if read_int(&fields.nbt, "Paused") == 0 && energy >= QUARRY_ENERGY_PER_BLOCK {
            let space = fields.items.iter().take(QUARRY_SLOTS).any(|slot| match slot {
                None => true,
                Some(stack) => stack.count() < host.max_stack_size(stack.item()).unwrap_or(64),
            });
            if !space {
                status = 2;
            } else if scan.y < min_y {
                status = 3;
            } else {
                status = 1;
                let mut found = None;
                for _ in 0..CHECKS_PER_TICK {
                    if scan.y < min_y {
                        status = 3;
                        break;
                    }
                    let at = [scan.x, scan.y, scan.z];
                    if at != pos && level.is_loaded(host, at) && excavatable(host, level, at) {
                        found = Some(at);
                        break;
                    }
                    scan.advance(pos, radius);
                }
                if let Some(at) = found {
                    working = true;
                    progress += 1;
                    if progress % 4 == 0 {
                        particles(host, level, "minecraft:cloud", center(at, 0.8), [0.1, 0.1, 0.1], 0.02, 2);
                    }
                    if progress >= QUARRY_CYCLE {
                        let mut drops = level.block_drops(host, at, None, None).ok().flatten().unwrap_or_default();
                        if drops.is_empty() {
                            let id = block_id(host, level, at);
                            drops.extend(key_of(host, &id).and_then(|key| ItemStack::new(key, 1)));
                        }
                        if crate::proc_common::set_state(host, level, at, "minecraft:air") {
                            for stack in drops {
                                if let Some(rest) = buffer(host, &mut fields.items[..QUARRY_SLOTS], stack) {
                                    let _ = level.pop_resource(host, offset(pos, [0, 1, 0]), rest);
                                }
                            }
                            energy -= QUARRY_ENERGY_PER_BLOCK;
                            total += 1;
                            sound(host, level, "minecraft:block.sand.break", at, 0.8, 1.1);
                            sound(host, level, "minecraft:block.beacon.deactivate", pos, 0.4, 1.8);
                            particles(host, level, "minecraft:electric_spark", center(pos, 1.0), [0.2, 0.1, 0.2], 0.05, 6);
                        }
                        scan.advance(pos, radius);
                        progress = 0;
                    }
                }
            }
        }
        let active = if working { "true" } else { "false" };
        if level.block_property(host, pos, "active").as_deref() != Some(active) {
            host.set_block_property(pos, "active", active);
        }
        write_int(&mut fields.nbt, "energy", energy);
        write_int(&mut fields.nbt, "progress", progress);
        write_int(&mut fields.nbt, "Radius", radius);
        write_int(&mut fields.nbt, "ScanX", scan.x);
        write_int(&mut fields.nbt, "ScanY", scan.y);
        write_int(&mut fields.nbt, "ScanZ", scan.z);
        write_int(&mut fields.nbt, "InitializedScan", 1);
        write_int(&mut fields.nbt, "BlocksExcavatedTotal", total);
        fields.data = vec![energy / 1000, radius, status, total.min(i32::from(i16::MAX))];
    }
}

pub const DRILL_MAX_FLUID: i32 = 4000;
pub const DRILL_CAPACITY: i32 = 50_000;
pub const DRILL_COST: i32 = 50;
pub const DRILL_CYCLE: i32 = 200;
pub const DRILL_FLUID_PER_CYCLE: i32 = 250;

pub fn mantle_mineral(roll: u64, extra: u64) -> (&'static str, u32) {
    match roll {
        0..30 => ("sandstorm:piezo_quartz_shard", 1 + (extra % 2) as u32),
        30..55 => ("minecraft:raw_iron", 1 + (extra % 2) as u32),
        55..75 => ("minecraft:raw_copper", 1 + (extra % 3) as u32),
        75..88 => ("sandstorm:mineral_salt", 2),
        88..97 => ("sandstorm:scrap_metal", 1),
        _ => ("minecraft:diamond", 1),
    }
}

pub struct DeepCoreDrill {
    pub bucket: crate::proc_common::ItemSet,
}

impl Machine for DeepCoreDrill {
    fn name(&self) -> &'static str {
        "deep_core_drill"
    }

    fn admits(&self, slot: usize, item: ItemKey) -> Option<bool> {
        Some(slot == 0 && self.bucket.contains(item))
    }

    fn hud(&self, data: &[i32]) -> Vec<HudLine> {
        let value = |index: usize| data.get(index).copied().unwrap_or(0);
        vec![
            hud_line("energy_k", vec![(value(0)).to_string()]),
            hud_line("fluid", vec![(value(1)).to_string()]),
            hud_line("cycle", vec![(value(2) * 100 / DRILL_CYCLE).to_string()]),
        ]
    }

    fn tick(&self, host: &mut dyn ServerHost, pos: [i32; 3], fields: &mut Fields) {
        if fields.items.len() < 8 {
            return;
        }
        let Some(level) = level_in_place(host) else {
            return;
        };
        let mut state = MachineState::new(DRILL_CYCLE);
        state.max_energy = DRILL_CAPACITY;
        state.energy_cost_per_tick = DRILL_COST;
        state.energy = read_int(&fields.nbt, "energy");
        state.progress = read_int(&fields.nbt, "progress");
        draw_power(host, pos, &mut state);
        let mut fluid = read_tank(&fields.nbt);
        let space = fields.items[2..8].iter().any(|slot| match slot {
            None => true,
            Some(stack) => stack.count() < host.max_stack_size(stack.item()).unwrap_or(64),
        });
        if state.tick(fluid < DRILL_MAX_FLUID || space, 1) == crate::machine::TickOutcome::Completed {
            if fluid + DRILL_FLUID_PER_CYCLE <= DRILL_MAX_FLUID {
                fluid += DRILL_FLUID_PER_CYCLE;
            }
            let mut random = Mix(seed_of(level.game_time(host).unwrap_or(0), pos));
            let (mineral, amount) = mantle_mineral(random.next() % 100, random.next());
            if let Some(slot) = (2..8).find(|slot| fits(host, &fields.items[*slot], mineral, amount)) {
                put(host, &mut fields.items[slot], mineral, amount);
            }
            sound(host, level, "minecraft:block.heavy_core.hit", pos, 1.0, 0.8);
            sound(host, level, "minecraft:block.netherite_block.break", pos, 0.8, 1.2);
            particles(host, level, "minecraft:large_smoke", center(pos, 0.2), [0.3, 0.1, 0.3], 0.05, 6);
        }
        let full = "sandstorm:pressurized_fossil_fluid_bucket";
        if fluid >= 1000
            && item_id(host, &fields.items[0]) == "minecraft:bucket"
            && count(&fields.items[0]) > 0
            && fits(host, &fields.items[1], full, 1)
        {
            shrink(&mut fields.items[0]);
            put(host, &mut fields.items[1], full, 1);
            fluid -= 1000;
        }
        let drilling = if state.is_processing() { "true" } else { "false" };
        if level.block_property(host, pos, "drilling").as_deref() != Some(drilling) {
            host.set_block_property(pos, "drilling", drilling);
        }
        write_int(&mut fields.nbt, "energy", state.energy);
        write_int(&mut fields.nbt, "progress", state.progress);
        write_tank(&mut fields.nbt, "minecraft:lava", fluid);
        fields.data = vec![state.energy / 1000, fluid, state.progress];
    }
}

#[cfg(test)]
mod proc_excavation_rules {
    use super::*;

    #[test]
    fn the_scan_walks_rows_then_layers() {
        let mut scan = Scan::start([0, 0, 0], 1, 10);
        assert_eq!(scan, Scan { x: -1, y: 10, z: -1 });
        for _ in 0..8 {
            scan.advance([0, 0, 0], 1);
        }
        assert_eq!(scan, Scan { x: 1, y: 10, z: 1 });
        scan.advance([0, 0, 0], 1);
        assert_eq!(scan, Scan { x: -1, y: 9, z: -1 });
    }

    #[test]
    fn mantle_table_matches_java_weights() {
        let count = |item: &str| (0..100).filter(|roll| mantle_mineral(*roll, 0).0 == item).count();
        assert_eq!(count("sandstorm:piezo_quartz_shard"), 30);
        assert_eq!(count("minecraft:raw_iron"), 25);
        assert_eq!(count("minecraft:raw_copper"), 20);
        assert_eq!(count("sandstorm:mineral_salt"), 13);
        assert_eq!(count("sandstorm:scrap_metal"), 9);
        assert_eq!(count("minecraft:diamond"), 3);
    }

    #[test]
    fn falling_blocks_are_recognised() {
        assert!(is_falling_block("minecraft:white_concrete_powder"));
        assert!(is_falling_block("sandstorm:nanite_quicksand"));
        assert!(!is_falling_block("minecraft:stone"));
    }
}
