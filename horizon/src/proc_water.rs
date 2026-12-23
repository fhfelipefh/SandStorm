use crate::proc_common::{HudLine, hud_line};
use crate::dew_condenser::{self, DewCondenser, Fill, Held};
use crate::irrigation;
use crate::machine::fuel_energy;
use crate::proc_common::{
    key_of, ItemSet, Machine, NEIGHBORS, block_id, center, count, fits, item_id, level_in_place, offset, particles, put, read_int,
    read_tank, set_state, shrink, sound, write_int, write_tank,
};
use mod_api::item::containers::ModBlockEntityFields as Fields;
use mod_api::{
    BlockClick, Hand, HostBlockStates, ItemStack, Text, Compound, Direction, FLUIDS, FluidResource, FluidStack, HostTransaction, ItemKey, LevelRef, ServerHost, Tag,
};
use std::collections::{HashSet, VecDeque};
use std::sync::Mutex;

const WATER: &str = "minecraft:water";

struct Pour {
    pos: [i32; 3],
    player: u128,
    hand: Hand,
}

static POURS: Mutex<Vec<Pour>> = Mutex::new(Vec::new());

fn vessel(item: &str) -> Option<(i32, &'static str, &'static str)> {
    match item {
        "minecraft:glass_bottle" => Some((250, "sandstorm:potable_water_bottle", "minecraft:item.bottle.fill")),
        "minecraft:bucket" => Some((1000, "minecraft:water_bucket", "minecraft:item.bucket.fill")),
        _ => None,
    }
}

pub fn click_condenser(host: &mut dyn ServerHost, click: &BlockClick<'_>) -> bool {
    let holds = click.stack.is_some_and(|stack| vessel(&stack.item().id(host)).is_some());
    let condenser = host
        .player(click.player)
        .and_then(|player| player.level(host))
        .is_some_and(|level| block_id(host, level, click.pos) == "sandstorm:dew_condenser");
    if holds && condenser && let Ok(mut pours) = POURS.lock() {
        pours.push(Pour { pos: click.pos, player: click.player, hand: click.hand });
        return true;
    }
    false
}

fn take_pours(pos: [i32; 3]) -> Vec<Pour> {
    let Ok(mut pours) = POURS.lock() else { return Vec::new() };
    let (here, rest) = std::mem::take(&mut *pours).into_iter().partition(|pour| pour.pos == pos);
    *pours = rest;
    here
}

fn serve(host: &mut dyn ServerHost, level: LevelRef, pour: &Pour, condenser: &mut DewCondenser) {
    let Some(player) = host.player(pour.player) else { return };
    let Some(living) = host.living(player.entity()) else { return };
    let Some(held) = living.hand_item(host, pour.hand) else { return };
    let Some((amount, filled, noise)) = vessel(&held.item().id(host)) else { return };
    if condenser.water() < amount {
        let _ = player.action_bar(host, Text::translate("message.sandstorm.dew_condenser_empty", Vec::new()));
        return;
    }
    condenser.drain(amount);
    sound(host, level, noise, pour.pos, 1.0, 1.0);
    if player.is_creative(host) == Some(true) {
        return;
    }
    let Some(full) = key_of(host, filled).and_then(|key| ItemStack::new(key, 1)) else { return };
    let rest = held.shrink(1);
    if rest.is_none() {
        let _ = living.set_hand_item(host, pour.hand, Some(full));
    } else {
        let _ = living.set_hand_item(host, pour.hand, rest);
        let _ = player.give_stack(host, full);
    }
}

pub struct DewCondenserMachine {
    pub containers: ItemSet,
}

fn push_down(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3], condenser: &mut DewCondenser) {
    let below = offset(pos, [0, -1, 0]);
    let Some(tank) = level.capability(host, &FLUIDS, below, Some(Direction::Up)) else {
        return;
    };
    let Some(water) = host.fluid_key(WATER) else {
        return;
    };
    let resource = FluidResource::of(&FluidStack::new(water, 1));
    let offered = condenser.water().min(dew_condenser::WATER_PER_CYCLE) as u32;
    let moved = host.transaction(|host, tx| {
        let mut moved = 0;
        for index in 0..tank.size(host) {
            moved += tank.insert(host, tx, index, &resource, offered - moved);
        }
        Ok::<u32, ()>(moved)
    });
    condenser.drain(moved.unwrap_or(0) as i32);
}

impl Machine for DewCondenserMachine {
    fn name(&self) -> &'static str {
        "dew_condenser"
    }

    fn admits(&self, slot: usize, item: ItemKey) -> Option<bool> {
        Some(slot == 0 && self.containers.contains(item))
    }

    fn hud(&self, data: &[i32]) -> Vec<HudLine> {
        let value = |index: usize| data.get(index).copied().unwrap_or(0);
        let status = match value(2) {
            0 => "no_sky",
            1 => "wait_night",
            2 => "condensing",
            _ => "tank_full",
        };
        vec![
            hud_line("water_of", vec![value(0).to_string(), dew_condenser::MAX_WATER.to_string()]),
            hud_line("cycle", vec![(value(1) / 2).to_string()]),
            hud_line(status, Vec::new()),
        ]
    }

    fn tick(&self, host: &mut dyn ServerHost, pos: [i32; 3], fields: &mut Fields) {
        if fields.items.len() <= 1 {
            return;
        }
        let Some(level) = level_in_place(host) else {
            return;
        };
        let stored = read_tank(&fields.nbt);
        let mut condenser = DewCondenser::new(stored, read_int(&fields.nbt, "progress"));
        let sky = level.can_see_sky(host, pos).unwrap_or(false);
        let darken = level.get_sky_darken(host).unwrap_or(0);
        for pour in take_pours(pos) {
            serve(host, level, &pour, &mut condenser);
        }
        if condenser.tick(sky, darken) {
            sound(host, level, "minecraft:block.pointed_dripstone.drip_water", pos, 0.5, 1.2);
        }
        let input = item_id(host, &fields.items[0]);
        let output = item_id(host, &fields.items[1]);
        let held_input = fields.items[0].is_some().then_some(Held { item: &input, count: count(&fields.items[0]) });
        let held_output = fields.items[1].is_some().then_some(Held { item: &output, count: count(&fields.items[1]) });
        let limit = fields.items[1].as_ref().and_then(|stack| host.max_stack_size(stack.item())).unwrap_or(64);
        if let Some(fill) = condenser.try_fill(held_input, held_output, |_| limit) {
            let result = match fill {
                Fill::PotableBottle => "sandstorm:potable_water_bottle",
                Fill::WaterBucket => "minecraft:water_bucket",
            };
            shrink(&mut fields.items[0]);
            put(host, &mut fields.items[1], result, 1);
        }
        if condenser.should_push_down(level.game_time(host).unwrap_or(0).unsigned_abs()) {
            push_down(host, level, pos, &mut condenser);
        }
        write_tank(&mut fields.nbt, WATER, condenser.water());
        write_int(&mut fields.nbt, "progress", condenser.progress());
        fields.data = vec![condenser.water(), condenser.progress(), condenser.status(sky, darken)];
    }
}

pub const PUMP_MAX_ENERGY: i32 = 20_000;
pub const PUMP_MAX_WATER: i32 = 10_000;
pub const PUMP_MAX_NUTRIENTS: i32 = 1_000;
const NETWORK_LIMIT: usize = 128;

pub fn pump_fuel(item: &str) -> i32 {
    match item {
        "sandstorm:electric_component" => 8000,
        other => fuel_energy(other),
    }
}

pub fn pump_wireless(energy: i32, charge: i64) -> i32 {
    let limit = i64::from(PUMP_MAX_ENERGY);
    crate::energy_machines::absorb_broadcast(i64::from(energy), limit, charge, PUMP_WPT_FACTOR, i64::MAX) as i32
}

pub const PUMP_WPT_FACTOR: i64 = 12;

pub fn nutrient_value(item: &str) -> i32 {
    match item {
        "sandstorm:mineral_salt" => 25,
        "sandstorm:raw_lithium_salts" => 50,
        "sandstorm:nutrient_bomb" => 100,
        "minecraft:bone_meal" => 15,
        "sandstorm:acid_chitin_plating" => 30,
        "sandstorm:xeno_grass_seeds" => 20,
        "minecraft:wheat_seeds" | "minecraft:beetroot_seeds" => 10,
        _ => 0,
    }
}

pub fn water_value(item: &str) -> Option<(i32, Option<&'static str>)> {
    match item {
        "minecraft:water_bucket" => Some((1000, Some("minecraft:bucket"))),
        "minecraft:potion" => Some((250, Some("minecraft:glass_bottle"))),
        "minecraft:ice" => Some((1000, None)),
        _ => None,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Demand {
    pub radius: i32,
    pub energy: i32,
    pub water: i32,
    pub nutrients: i32,
}

pub fn demand(sprinklers: i32) -> Demand {
    Demand {
        radius: irrigation::compute_reach(sprinklers.max(1) as u32) as i32,
        energy: 45.min(sprinklers * 3),
        water: sprinklers * 2,
        nutrients: 1.max(sprinklers / 3),
    }
}

pub fn sprinkler_network(start: [i32; 3], block: impl Fn([i32; 3]) -> String) -> Vec<[i32; 3]> {
    let node = |id: &str| matches!(id, "sandstorm:irrigation_hose" | "sandstorm:irrigation_sprinkler");
    let mut visited = HashSet::from([start]);
    let mut queue = VecDeque::new();
    let mut found = Vec::new();
    for (step, _) in NEIGHBORS {
        let next = offset(start, step);
        if node(&block(next)) && visited.insert(next) {
            queue.push_back(next);
        }
    }
    while let Some(current) = queue.pop_front() {
        if visited.len() > NETWORK_LIMIT {
            break;
        }
        let id = block(current);
        if id == "sandstorm:irrigation_sprinkler" {
            found.push(current);
            continue;
        }
        let mut steps: Vec<[i32; 3]> = NEIGHBORS.iter().map(|(step, _)| *step).collect();
        for [x, z] in [[1, 0], [-1, 0], [0, 1], [0, -1]] {
            steps.push([x, 1, z]);
            steps.push([x, -1, z]);
        }
        for step in steps {
            let next = offset(current, step);
            if !visited.contains(&next) && node(&block(next)) {
                visited.insert(next);
                queue.push_back(next);
            }
        }
    }
    found
}

fn command_sprinkler(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3], active: bool, radius: i32) {
    if let Some(entity) = host.block_entity(level, pos) {
        let mut patch = Compound::new();
        patch.insert("active".into(), Tag::Byte(i8::from(active)));
        patch.insert("pressureRadius".into(), Tag::Int(radius));
        let _ = entity.merge_data(host, patch);
    }
    host.set_block_property(pos, "active", if active { "true" } else { "false" });
}

pub struct IrrigationPump {
    pub water_items: ItemSet,
    pub fuels: ItemSet,
}

impl Machine for IrrigationPump {
    fn name(&self) -> &'static str {
        "irrigation_pump"
    }

    fn admits(&self, slot: usize, item: ItemKey) -> Option<bool> {
        match slot {
            0 => Some(self.water_items.contains(item)),
            1 => Some(false),
            3 => Some(self.fuels.contains(item)),
            _ => None,
        }
    }

    fn hud(&self, data: &[i32]) -> Vec<HudLine> {
        let value = |index: usize| data.get(index).copied().unwrap_or(0);
        vec![
            hud_line("energy", vec![(value(0)).to_string()]),
            hud_line("water", vec![(value(1)).to_string()]),
            hud_line("nutrients", vec![(value(2)).to_string()]),
            hud_line("sprinklers", vec![(value(3)).to_string()]),
            hud_line("radius", vec![(value(4)).to_string()]),
        ]
    }

    fn tick(&self, host: &mut dyn ServerHost, pos: [i32; 3], fields: &mut Fields) {
        if fields.items.len() <= 3 {
            return;
        }
        let Some(level) = level_in_place(host) else {
            return;
        };
        let mut energy = read_int(&fields.nbt, "energy");
        let mut water = read_tank(&fields.nbt);
        let mut nutrients = read_int(&fields.nbt, "nutrients");
        let mut sprinklers = read_int(&fields.nbt, "connectedSprinklers");
        let mut radius = read_int(&fields.nbt, "pressureRadius");
        let mut active = read_int(&fields.nbt, "active") != 0;

        if energy < PUMP_MAX_ENERGY {
            let now = level.game_time(host).unwrap_or(0);
            let charge = crate::energy_grid::grid().wpt_charge(host.dimension(), pos, now);
            energy = pump_wireless(energy, charge);
        }
        let fuel = pump_fuel(&item_id(host, &fields.items[3]));
        if fuel > 0 && energy + fuel <= PUMP_MAX_ENERGY {
            energy += fuel;
            shrink(&mut fields.items[3]);
        }
        if let Some((amount, empty)) = water_value(&item_id(host, &fields.items[0])) {
            let room = water + amount <= PUMP_MAX_WATER;
            if room && empty.is_none_or(|empty| fits(host, &fields.items[1], empty, 1)) {
                water += amount;
                shrink(&mut fields.items[0]);
                if let Some(empty) = empty {
                    put(host, &mut fields.items[1], empty, 1);
                }
            }
        }
        let gained = nutrient_value(&item_id(host, &fields.items[2]));
        if gained > 0 && nutrients + gained <= PUMP_MAX_NUTRIENTS {
            nutrients += gained;
            shrink(&mut fields.items[2]);
        }

        if level.game_time(host).unwrap_or(0) % 20 == 0 {
            let found = sprinkler_network(pos, |at| block_id(host, level, at));
            sprinklers = found.len() as i32;
            let was_active = active;
            if sprinklers > 0 {
                let need = demand(sprinklers);
                radius = need.radius;
                active = energy >= need.energy && water >= need.water && nutrients >= need.nutrients;
                if active {
                    energy -= need.energy;
                    water -= need.water;
                    nutrients -= need.nutrients;
                }
                for sprinkler in found {
                    command_sprinkler(host, level, sprinkler, active, if active { radius } else { 0 });
                }
            } else {
                active = false;
                radius = 0;
            }
            if was_active != active {
                host.set_block_property(pos, "active", if active { "true" } else { "false" });
            }
        }

        write_int(&mut fields.nbt, "energy", energy);
        write_tank(&mut fields.nbt, WATER, water);
        write_int(&mut fields.nbt, "nutrients", nutrients);
        write_int(&mut fields.nbt, "connectedSprinklers", sprinklers);
        write_int(&mut fields.nbt, "pressureRadius", radius);
        write_int(&mut fields.nbt, "active", i32::from(active));
        fields.data = vec![energy, water, nutrients, sprinklers, radius, i32::from(active)];
    }
}

pub fn flora(roll: u64) -> &'static str {
    match roll {
        0..65 => "minecraft:short_grass",
        65..80 => "minecraft:fern",
        80..90 => "minecraft:dandelion",
        _ => "minecraft:poppy",
    }
}

pub fn arc_cells(from: [i32; 3], to: [i32; 3]) -> Vec<[i32; 3]> {
    let start = center(from, 0.85);
    let end = center(to, 1.0);
    let delta = [end[0] - start[0], end[1] - start[1], end[2] - start[2]];
    let distance = delta.iter().map(|d| d * d).sum::<f64>().sqrt();
    if distance < 0.5 {
        return Vec::new();
    }
    let steps = (distance * 3.0).ceil() as i32;
    (1..steps)
        .map(|i| {
            let t = f64::from(i) / f64::from(steps);
            let arc = (t * std::f64::consts::PI).sin() * 0.45;
            [
                (start[0] + delta[0] * t).floor() as i32,
                (start[1] + delta[1] * t + arc).floor() as i32,
                (start[2] + delta[2] * t).floor() as i32,
            ]
        })
        .filter(|cell| *cell != from && *cell != to)
        .collect()
}

fn replaceable(host: &dyn mod_api::Host, level: LevelRef, pos: [i32; 3]) -> bool {
    level
        .block_state(host, pos)
        .is_some_and(|state| host.block_states().replaceable(state).unwrap_or(false))
}

fn ground_surface(host: &dyn mod_api::Host, level: LevelRef, x: i32, y: i32, z: i32) -> Option<[i32; 3]> {
    (-4..=3).rev().map(|dy| [x, y + dy, z]).find(|at| {
        level.is_loaded(host, *at)
            && !replaceable(host, level, *at)
            && level.collision_boxes(host, unit_box(*at)).is_some_and(|boxes| !boxes.is_empty())
            && replaceable(host, level, offset(*at, [0, 1, 0]))
    })
}

fn unit_box(pos: [i32; 3]) -> [f64; 6] {
    let [x, y, z] = pos.map(f64::from);
    [x + 0.25, y + 0.01, z + 0.25, x + 0.75, y + 0.5, z + 0.75]
}

pub struct IrrigationSprinkler;

impl IrrigationSprinkler {
    fn terraform(&self, host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3], radius: i32, seed: u64) {
        let mut random = Mix(seed);
        let span = (radius * 2 + 1) as u64;
        for _ in 0..(radius / 2).clamp(2, 6) {
            let dx = (random.next() % span) as i32 - radius;
            let dz = (random.next() % span) as i32 - radius;
            if dx * dx + dz * dz > radius * radius || (dx == 0 && dz == 0) {
                continue;
            }
            let Some(target) = ground_surface(host, level, pos[0] + dx, pos[1], pos[2] + dz) else {
                continue;
            };
            let blocked = arc_cells(pos, target).into_iter().any(|cell| {
                let id = block_id(host, level, cell);
                irrigation::is_obstacle(&id) && (irrigation::is_biosphere_barrier(&id) || !replaceable(host, level, cell))
            });
            if blocked {
                continue;
            }
            let id = block_id(host, level, target);
            let change = if irrigation::is_arid_block(&id) {
                Some((target, "minecraft:dirt"))
            } else if irrigation::is_dirt_block(&id) {
                Some((target, "minecraft:grass_block"))
            } else if irrigation::is_grass_block(&id)
                && block_id(host, level, offset(target, [0, 1, 0])) == "minecraft:air"
                && random.next() % 100 < 18
            {
                Some((offset(target, [0, 1, 0]), flora(random.next() % 100)))
            } else {
                None
            };
            if let Some((at, state)) = change {
                set_state(host, level, at, state);
                particles(host, level, "minecraft:happy_villager", center(at, 1.1), [0.3, 0.1, 0.3], 0.05, 5);
                particles(host, level, "minecraft:splash", center(at, 1.05), [0.2, 0.1, 0.2], 0.05, 4);
                sound(host, level, "minecraft:block.grass.place", at, 0.3, 1.0);
                return;
            }
        }
    }
}

pub struct Mix(pub u64);

impl Mix {
    #[allow(clippy::should_implement_trait)]
    pub fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
}

pub fn seed_of(time: i64, pos: [i32; 3]) -> u64 {
    (time as u64)
        ^ (pos[0] as u64).wrapping_mul(0x0005_DEEC_E66D)
        ^ (pos[1] as u64).wrapping_mul(0x2545_F491)
        ^ (pos[2] as u64).wrapping_mul(0x9E37_79B1)
}

impl Machine for IrrigationSprinkler {
    fn name(&self) -> &'static str {
        "irrigation_sprinkler"
    }

    fn tick(&self, host: &mut dyn ServerHost, pos: [i32; 3], fields: &mut Fields) {
        let active = read_int(&fields.nbt, "active") != 0;
        let radius = read_int(&fields.nbt, "pressureRadius");
        if !active || radius <= 0 {
            return;
        }
        let Some(level) = level_in_place(host) else {
            return;
        };
        let time = level.game_time(host).unwrap_or(0);
        if time % 3 == 0 {
            let angle = (time as f64 * 0.45) % std::f64::consts::TAU;
            let spread = [angle.cos() * 0.22, 0.12, angle.sin() * 0.22];
            particles(host, level, "minecraft:splash", center(pos, 0.85), spread, 0.08, 3);
        }
        if time % 20 == 0 {
            self.terraform(host, level, pos, radius, seed_of(time, pos));
        }
    }
}

#[cfg(test)]
mod proc_water_rules {
    use super::*;

    #[test]
    fn pump_tables_match_java() {
        assert_eq!(pump_fuel("sandstorm:electric_component"), 8000);
        assert_eq!(pump_fuel("minecraft:redstone_block"), 3600);
        assert_eq!(nutrient_value("sandstorm:nutrient_bomb"), 100);
        assert_eq!(nutrient_value("minecraft:dirt"), 0);
        assert_eq!(water_value("minecraft:potion"), Some((250, Some("minecraft:glass_bottle"))));
        assert_eq!(water_value("minecraft:ice"), Some((1000, None)));
        assert_eq!(demand(1), Demand { radius: 15, energy: 3, water: 2, nutrients: 1 });
        assert_eq!(demand(30), Demand { radius: 3, energy: 45, water: 60, nutrients: 10 });
    }

    #[test]
    fn hoses_connect_sprinklers_up_and_down_steps() {
        let blocks = [
            ([1, 0, 0], "sandstorm:irrigation_hose"),
            ([2, 1, 0], "sandstorm:irrigation_hose"),
            ([3, 1, 0], "sandstorm:irrigation_sprinkler"),
            ([4, 1, 0], "sandstorm:irrigation_sprinkler"),
        ];
        let lookup = |at: [i32; 3]| {
            blocks.iter().find(|(pos, _)| *pos == at).map_or("minecraft:air", |(_, id)| id).to_owned()
        };
        assert_eq!(sprinkler_network([0, 0, 0], lookup), vec![[3, 1, 0]]);
    }

    #[test]
    fn the_spray_arc_excludes_its_endpoints() {
        let cells = arc_cells([0, 0, 0], [5, -1, 0]);
        assert!(!cells.is_empty());
        assert!(!cells.contains(&[0, 0, 0]) && !cells.contains(&[5, -1, 0]));
    }

    #[test]
    fn flora_rolls_and_random_sequence_vary() {
        assert_eq!([flora(0), flora(65), flora(80), flora(99)], [
            "minecraft:short_grass",
            "minecraft:fern",
            "minecraft:dandelion",
            "minecraft:poppy"
        ]);
        let mut mix = Mix(seed_of(20, [1, 2, 3]));
        assert_ne!(mix.next(), mix.next());
    }
}
