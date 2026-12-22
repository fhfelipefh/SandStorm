use crate::proc_common::{
    Machine, NEIGHBORS, block_id, center, key_of, level_in_place, offset, particles, read_tank, write_tank,
};
use mod_api::item::containers::ModBlockEntityFields as Fields;
use mod_api::{
    ActiveEffect, BlockEntityRef, BlockPart, Compound, Hand, Host, HostTransaction, InteractionResult, ItemStack, LevelRef,
    PlayerRef, ServerHost, Tag, Text, UseItemOnEvent,
};

pub const FLUID: &str = "sandstorm:synaptic_fluid";
pub const CONDENSER_CAPACITY: i32 = 64_000;
pub const REPAIRER_CAPACITY: i32 = 8_000;
pub const VACUUM_CAPACITY: i32 = 16_000;
const CONDENSER: &str = "sandstorm:synaptic_condenser";

pub fn tank_of(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3]) -> Option<(BlockEntityRef, i32)> {
    let entity = host.block_entity(level, pos)?;
    let data = entity.data(host)?;
    Some((entity, read_tank(&data)))
}

pub fn set_tank(host: &mut dyn ServerHost, entity: BlockEntityRef, amount: i32) {
    let mut patch = Compound::new();
    write_tank(&mut patch, FLUID, amount);
    let _ = entity.merge_data(host, patch);
}

pub fn transfer(from: i32, to: i32, capacity: i32) -> i32 {
    from.min(capacity - to).max(0)
}

pub struct SynapticCondenser;

impl Machine for SynapticCondenser {
    fn name(&self) -> &'static str {
        "synaptic_condenser"
    }

    fn tick(&self, host: &mut dyn ServerHost, pos: [i32; 3], fields: &mut Fields) {
        let mut amount = read_tank(&fields.nbt);
        let Some(level) = level_in_place(host) else {
            return;
        };
        let min = [f64::from(pos[0]), f64::from(pos[1]) + 1.0, f64::from(pos[2])];
        let max = [min[0] + 1.0, min[1] + 0.1, min[2] + 1.0];
        for entity in level.entities_in(host, min, max).unwrap_or_default() {
            let Some(player) = host.living(entity).and_then(|living| living.player(host)) else {
                continue;
            };
            if entity.is_shift_key_down(host) == Some(true) {
                amount += deposit(host, player, CONDENSER_CAPACITY - amount);
                continue;
            }
            if amount <= 0 {
                continue;
            }
            let given = amount.min(15);
            if player.give_experience_points(host, given as u32) {
                amount -= given;
            }
        }
        write_tank(&mut fields.nbt, FLUID, amount);
    }
}

pub fn deposit_step(level: i32, points: i32, space: i32) -> Option<(i32, i32, i32)> {
    let amount = space.min(15);
    let carried = crate::more_devices::xp_for_level(level) + i64::from(points);
    let amount = i32::try_from(carried.min(i64::from(amount))).unwrap_or(0);
    if amount <= 0 {
        return None;
    }
    let (level, points) = crate::more_devices::drained(level, points, amount);
    Some((amount, level, points))
}

fn deposit(host: &mut dyn ServerHost, player: PlayerRef, space: i32) -> i32 {
    let Some(experience) = player.experience(host) else {
        return 0;
    };
    let points = (experience.progress * crate::more_devices::xp_to_next(experience.level) as f32).round() as i32;
    let Some((amount, level, rest)) = deposit_step(experience.level, points, space) else {
        return 0;
    };
    player.set_experience_levels(host, level);
    player.set_experience_points(host, rest);
    amount
}

pub fn cartridge_step(stored: i32, amount: i32, sneaking: bool) -> Option<(i32, i32)> {
    let moved = if sneaking {
        stored.min(CONDENSER_CAPACITY - amount)
    } else {
        -amount.min(500)
    };
    (moved != 0).then_some((stored - moved, amount + moved))
}

pub fn repair_step(damage: u32, fluid: i32) -> Option<(u32, i32)> {
    (damage > 0 && fluid >= 2).then(|| (damage - 1, fluid - 2))
}

pub struct SynapticRepairer;

impl Machine for SynapticRepairer {
    fn name(&self) -> &'static str {
        "synaptic_repairer"
    }

    fn tick(&self, host: &mut dyn ServerHost, pos: [i32; 3], fields: &mut Fields) {
        let Some(level) = level_in_place(host) else {
            return;
        };
        let time = level.game_time(host).unwrap_or(0);
        let mut fluid = read_tank(&fields.nbt);
        if fluid < REPAIRER_CAPACITY && time % 10 == 0 {
            for (step, _) in NEIGHBORS {
                let neighbor = offset(pos, step);
                if block_id(host, level, neighbor) != CONDENSER {
                    continue;
                }
                let Some((entity, held)) = tank_of(host, level, neighbor) else {
                    continue;
                };
                let pulled = transfer(held, fluid, REPAIRER_CAPACITY);
                if pulled > 0 {
                    set_tank(host, entity, held - pulled);
                    fluid += pulled;
                    break;
                }
            }
        }
        if let Some(Some(item)) = fields.items.first_mut() {
            if let Some((damage, rest)) = repair_step(item.damage(), fluid) {
                item.set_damage(damage);
                fluid = rest;
                if time % 5 == 0 {
                    particles(host, level, "minecraft:electric_spark", center(pos, 0.9), [0.15, 0.1, 0.15], 0.02, 2);
                }
                if damage == 0 {
                    particles(host, level, "minecraft:happy_villager", center(pos, 1.0), [0.2, 0.1, 0.2], 0.02, 5);
                }
            }
        }
        write_tank(&mut fields.nbt, FLUID, fluid);
    }
}

pub struct XpVacuum;

impl Machine for XpVacuum {
    fn name(&self) -> &'static str {
        "xp_vacuum"
    }

    fn tick(&self, host: &mut dyn ServerHost, pos: [i32; 3], fields: &mut Fields) {
        let Some(level) = level_in_place(host) else {
            return;
        };
        let mut amount = read_tank(&fields.nbt);
        if amount < VACUUM_CAPACITY {
            let min = pos.map(|c| f64::from(c - 8));
            let max = pos.map(|c| f64::from(c + 9));
            let target = center(pos, 0.5);
            for orb in level.entities_in(host, min, max).unwrap_or_default() {
                if !orb.kind(host).is_some_and(|kind| kind.id(host) == "minecraft:experience_orb") {
                    continue;
                }
                let Some(at) = orb.position(host) else {
                    continue;
                };
                let delta = [target[0] - at[0], target[1] - at[1], target[2] - at[2]];
                let distance = delta.iter().map(|d| d * d).sum::<f64>().sqrt();
                if distance >= 1.5 {
                    orb.set_velocity(host, delta.map(|d| d / distance * 0.18));
                    continue;
                }
                let value = orb.nbt(host).map_or(0, |nbt| orb_value(&nbt));
                let absorbed = value.min(VACUUM_CAPACITY - amount);
                if absorbed > 0 && orb.discard(host) {
                    amount += absorbed;
                    particles(host, level, "minecraft:happy_villager", center(pos, 0.7), [0.1, 0.1, 0.1], 0.05, 3);
                }
            }
        }
        if amount > 0 && level.game_time(host).unwrap_or(0) % 10 == 0 {
            for (step, _) in NEIGHBORS {
                let neighbor = offset(pos, step);
                if block_id(host, level, neighbor) != CONDENSER {
                    continue;
                }
                let Some((entity, held)) = tank_of(host, level, neighbor) else {
                    continue;
                };
                let moved = transfer(amount, held, CONDENSER_CAPACITY);
                if moved > 0 {
                    set_tank(host, entity, held + moved);
                    amount -= moved;
                    break;
                }
            }
        }
        write_tank(&mut fields.nbt, FLUID, amount);
    }
}

pub fn orb_value(nbt: &Compound) -> i32 {
    match nbt.get(&"Value".into()) {
        Some(Tag::Short(value)) => i32::from(*value),
        Some(Tag::Int(value)) => *value,
        _ => 0,
    }
}

pub struct RadioactiveBarrel;

impl Machine for RadioactiveBarrel {
    fn name(&self) -> &'static str {
        "radioactive_waste_barrel"
    }

    fn tick(&self, host: &mut dyn ServerHost, pos: [i32; 3], _: &mut Fields) {
        let Some(level) = level_in_place(host) else {
            return;
        };
        if level.game_time(host).unwrap_or(0) % 20 != 0 {
            return;
        }
        let min = pos.map(|c| f64::from(c - 4));
        let max = pos.map(|c| f64::from(c + 5));
        let wither = host.effect_key("minecraft:wither");
        let nausea = host.effect_key("minecraft:nausea");
        for entity in level.entities_in(host, min, max).unwrap_or_default() {
            let Some(living) = host.living(entity) else {
                continue;
            };
            if let Some(player) = living.player(host) {
                if player.is_creative(host) == Some(true) || player.is_spectator(host) == Some(true) {
                    continue;
                }
            }
            let Some(distance) = entity.distance_to_sqr(host, center(pos, 0.5)) else {
                continue;
            };
            if distance > 16.0 {
                continue;
            }
            if let Some(id) = wither {
                let amplifier = i32::from(distance <= 4.0);
                living.add_effect(host, &ActiveEffect::new(id, 80, amplifier, false, true, true));
            }
            if let Some(id) = nausea {
                living.add_effect(host, &ActiveEffect::new(id, 100, 0, false, false, false));
            }
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Exchange {
    pub delta: i32,
    pub result: &'static str,
}

pub fn condenser_exchange(held: &str, amount: i32) -> Option<Exchange> {
    let exchange = |delta: i32, result: &'static str| {
        (0..=CONDENSER_CAPACITY).contains(&(amount + delta)).then_some(Exchange { delta, result })
    };
    match held {
        "minecraft:bucket" => exchange(-1000, "sandstorm:synaptic_fluid_bucket"),
        "sandstorm:synaptic_fluid_bucket" => exchange(1000, "minecraft:bucket"),
        "minecraft:glass_bottle" => exchange(-10, "minecraft:experience_bottle"),
        "minecraft:experience_bottle" => exchange(10, "minecraft:glass_bottle"),
        _ => None,
    }
}

#[derive(Clone, Copy)]
pub enum Click {
    Condenser,
    Repairer,
    Vacuum,
    Overdrive,
}

pub struct ClickPart(pub Click);

fn held_slot(host: &dyn Host, player: PlayerRef, hand: Hand) -> Option<u32> {
    match hand {
        Hand::Main => player.selected_slot(host).map(|slot| slot as u32),
        Hand::Off => Some(40),
    }
}

fn take_one(host: &mut dyn ServerHost, player: PlayerRef, hand: Hand, stack: &ItemStack) -> bool {
    let Some(slot) = held_slot(host, player, hand) else {
        return false;
    };
    player.set_inventory_slot(host, slot, stack.clone().shrink(1)).is_ok()
}

fn swap(host: &mut dyn ServerHost, player: PlayerRef, hand: Hand, stack: &ItemStack, result: &str) -> bool {
    if player.is_creative(host) == Some(true) {
        return true;
    }
    let Some(result) = key_of(host, result).and_then(|key| ItemStack::new(key, 1)) else {
        return false;
    };
    if !take_one(host, player, hand, stack) {
        return false;
    }
    if player.give_stack(host, result).is_err() {
        return false;
    }
    true
}

fn report(host: &mut dyn ServerHost, player: PlayerRef, label: &str, amount: i32, capacity: i32) {
    let _ = player.action_bar(host, Text::literal(format!("[{label}] {amount} / {capacity} mB")));
}

#[mod_api::horizon_part]
impl BlockPart for ClickPart {
    fn use_item_on(&self, host: &mut dyn ServerHost, event: &mut UseItemOnEvent<'_>) -> Option<InteractionResult> {
        let click = event.click;
        let player = host.player(click.player)?;
        let level = level_in_place(host)?;
        let (entity, amount) = tank_of(host, level, click.pos)?;
        let held = click.stack.map(|stack| stack.item().id(host)).unwrap_or_default();
        match self.0 {
            Click::Overdrive => {
                let mut shown = amount;
                if held == "sandstorm:synaptic_fluid_bucket"
                    && amount + 1000 <= crate::gap3_grid::OVERDRIVE_CAPACITY
                    && click.stack.is_some_and(|stack| swap(host, player, click.hand, stack, "minecraft:bucket"))
                {
                    shown = amount + 1000;
                    set_tank(host, entity, shown);
                }
                let active = entity.data(host).is_some_and(|data| crate::proc_common::read_int(&data, "active") != 0);
                let state = if active { "§aAtivo" } else { "§7Standby" };
                let line = format!("§3[OVERDRIVE] §b{shown} / {} mB | {state}", crate::gap3_grid::OVERDRIVE_CAPACITY);
                let _ = player.action_bar(host, Text::literal(line));
            }
            Click::Vacuum => report(host, player, "VACUO DE XP", amount, VACUUM_CAPACITY),
            Click::Condenser => {
                let mut shown = amount;
                if held == crate::more_devices::CARTRIDGE
                    && let Some(stack) = click.stack
                {
                    let mut cartridge = stack.clone();
                    let stored = crate::more_inventory::int(&cartridge, "stored_xp");
                    let sneaking = host.entity(click.player_entity_id as u32).and_then(|e| e.is_shift_key_down(host));
                    if let Some((left, tank)) = cartridge_step(stored, amount, sneaking == Some(true))
                        && crate::more_inventory::set_int(&mut cartridge, "stored_xp", left)
                        && let Some(slot) = held_slot(host, player, click.hand)
                        && player.set_inventory_slot(host, slot, Some(cartridge)).is_ok()
                    {
                        shown = tank;
                        set_tank(host, entity, shown);
                    }
                }
                if let (Some(exchange), Some(stack)) = (condenser_exchange(&held, amount), click.stack) {
                    if swap(host, player, click.hand, stack, exchange.result) {
                        shown = amount + exchange.delta;
                        set_tank(host, entity, shown);
                    }
                }
                report(host, player, "CONDENSADOR", shown, CONDENSER_CAPACITY);
            }
            Click::Repairer => {
                let mut shown = amount;
                let stored = entity.item_slot(host, 0).ok().flatten();
                if held == "sandstorm:synaptic_fluid_bucket" && amount + 1000 <= REPAIRER_CAPACITY {
                    if click.stack.is_some_and(|stack| swap(host, player, click.hand, stack, "minecraft:bucket")) {
                        shown = amount + 1000;
                        set_tank(host, entity, shown);
                    }
                } else if let Some(item) = stored {
                    let sneaking = host.entity(click.player_entity_id as u32).and_then(|e| e.is_shift_key_down(host));
                    if click.stack.is_none() || sneaking == Some(true) {
                        let taken = host.transaction(|host, tx| match entity.set_item_slot(host, tx, 0, None) {
                            Ok(true) => Ok(()),
                            _ => Err(()),
                        });
                        if taken.is_ok() {
                            let _ = player.give_stack(host, item);
                        }
                    }
                } else if let Some(stack) = click.stack.filter(|stack| stack.is_damaged()) {
                    let mut single = stack.clone();
                    if single.set_count(1).is_ok() && take_one(host, player, click.hand, stack) {
                        let _ = host.transaction(|host, tx| match entity.set_item_slot(host, tx, 0, Some(single.clone())) {
                            Ok(true) => Ok(()),
                            _ => Err(()),
                        });
                    }
                }
                report(host, player, "REPARADOR", shown, REPAIRER_CAPACITY);
            }
        }
        Some(InteractionResult::SuccessServer)
    }
}

#[cfg(test)]
mod proc_synaptic_rules {
    use super::*;

    #[test]
    fn repairing_costs_two_millibuckets_per_point() {
        assert_eq!(repair_step(5, 10), Some((4, 8)));
        assert_eq!(repair_step(5, 1), None);
        assert_eq!(repair_step(0, 10), None);
    }

    #[test]
    fn transfers_never_overfill() {
        assert_eq!(transfer(100, 7_950, REPAIRER_CAPACITY), 50);
        assert_eq!(transfer(30, 0, REPAIRER_CAPACITY), 30);
        assert_eq!(transfer(30, REPAIRER_CAPACITY, REPAIRER_CAPACITY), 0);
    }

    #[test]
    fn condenser_exchanges_match_java() {
        assert_eq!(condenser_exchange("minecraft:bucket", 999), None);
        assert_eq!(condenser_exchange("minecraft:bucket", 1000).map(|e| e.delta), Some(-1000));
        assert_eq!(condenser_exchange("sandstorm:synaptic_fluid_bucket", 63_001), None);
        assert_eq!(condenser_exchange("minecraft:experience_bottle", 0).map(|e| e.delta), Some(10));
        assert_eq!(condenser_exchange("minecraft:dirt", 1000), None);
    }

    #[test]
    fn sneaking_on_the_condenser_never_takes_more_than_carried() {
        assert_eq!(deposit_step(0, 4, 100).map(|step| step.0), Some(4));
        assert_eq!(deposit_step(10, 0, 100).map(|step| step.0), Some(15));
        assert_eq!(deposit_step(10, 0, 3).map(|step| step.0), Some(3));
        assert_eq!(deposit_step(0, 0, 100), None);
    }

    #[test]
    fn cartridges_fill_in_steps_and_empty_into_free_space() {
        assert_eq!(cartridge_step(0, 900, false), Some((500, 400)));
        assert_eq!(cartridge_step(10, 0, false), None);
        assert_eq!(cartridge_step(800, CONDENSER_CAPACITY - 300, true), Some((500, CONDENSER_CAPACITY)));
    }

    #[test]
    fn orb_values_are_read_from_nbt() {
        let mut nbt = Compound::new();
        assert_eq!(orb_value(&nbt), 0);
        nbt.insert("Value".into(), Tag::Short(17));
        assert_eq!(orb_value(&nbt), 17);
    }
}
