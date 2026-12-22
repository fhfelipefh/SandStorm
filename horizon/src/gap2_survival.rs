use crate::chip::ExoSuitChip;
use crate::event_suit::{self, ENERGY_TAG, suit_from_tags};
use crate::event_world::{self, prefixed_value, tags_of};
use crate::item_fx as fx;
use crate::suit::SuitPower;
use crate::sys_util as util;
use mod_api::{
    ClientHost, Compound, EntityRef, ItemPart, ItemStack, LevelRef, LivingIncomingDamageEvent, PlayerRef, Registrar,
    ServerHost, Tag, Text, TooltipEvent,
};
use std::collections::HashMap;
use std::sync::{LazyLock, Mutex, MutexGuard, PoisonError};

pub const PACK: &str = "sandstorm:portable_energy_pack";
pub const PACK_CAPACITY: i64 = 50_000;
pub const PASSIVE_COST: i64 = 40;
pub const BLOCK_COST: i64 = 250;
pub const DAMAGE_COST: i64 = 50;
pub const KNOCKBACK_COST: i64 = 50;
pub const DODGE_COST: i64 = 40;
pub const DODGE_COOLDOWN: i64 = 30;
const ENERGY_KEY: &str = "stored_energy";
const CUSTOM_DATA: &str = "minecraft:custom_data";
const EFFECT_GAP: i64 = 6;

#[derive(Clone, Copy)]
struct Guard {
    player: u128,
    barrier: bool,
    dodge: bool,
}

#[derive(Default)]
struct Field {
    guards: HashMap<i32, Guard>,
    spent: HashMap<u128, i64>,
    dodges: Vec<(u128, i32)>,
    cooldown: HashMap<u128, i64>,
    effects: HashMap<u128, i64>,
    now: i64,
}

static FIELD: LazyLock<Mutex<Field>> = LazyLock::new(Mutex::default);

fn field() -> MutexGuard<'static, Field> {
    FIELD.lock().unwrap_or_else(PoisonError::into_inner)
}

pub fn reset() {
    *field() = Field::default();
}

pub fn block_cost(amount: f32) -> i64 {
    BLOCK_COST + (f64::from(amount.max(0.0)) * DAMAGE_COST as f64).round() as i64
}

pub fn lethal_by_design(damage_type: &str) -> bool {
    matches!(damage_type, "minecraft:generic_kill" | "minecraft:out_of_world")
}

fn stored(stack: &ItemStack) -> i64 {
    stack
        .components()
        .and_then(|all| util::child(all.as_nbt(), CUSTOM_DATA))
        .map_or(0, |data| util::long(&data, ENERGY_KEY))
}

fn keep(stack: &mut ItemStack, energy: i64) -> bool {
    let mut data = stack
        .components()
        .and_then(|all| util::child(all.as_nbt(), CUSTOM_DATA))
        .unwrap_or_else(Compound::new);
    util::put_long(&mut data, ENERGY_KEY, energy.clamp(0, PACK_CAPACITY));
    let mut patch = Compound::new();
    util::put(&mut patch, CUSTOM_DATA, Tag::Compound(data));
    stack.apply_components(&patch).is_ok()
}

fn packs(host: &dyn ServerHost, player: u128) -> Vec<(u32, ItemStack)> {
    util::inventory(host, player).into_iter().filter(|(_, stack)| util::item_id(host, stack) == PACK).collect()
}

pub fn pack_total(host: &dyn ServerHost, player: u128) -> i64 {
    packs(host, player).iter().map(|(_, stack)| stored(stack)).sum()
}

pub fn drain_packs(host: &mut dyn ServerHost, player: u128, amount: i64) -> i64 {
    let mut left = amount.max(0);
    for (slot, mut stack) in packs(host, player) {
        let taken = stored(&stack).min(left);
        if taken > 0 {
            let remaining = stored(&stack) - taken;
            if keep(&mut stack, remaining) && util::set_slot(host, player, slot, Some(stack)) {
                left -= taken;
            }
        }
        if left == 0 {
            break;
        }
    }
    amount.max(0) - left
}

fn charge_pack(host: &mut dyn ServerHost, player: u128, amount: i64) {
    for (slot, mut stack) in packs(host, player) {
        let held = stored(&stack);
        if held >= PACK_CAPACITY {
            continue;
        }
        if keep(&mut stack, held + amount) {
            util::set_slot(host, player, slot, Some(stack));
        }
        break;
    }
}

fn feed_suit(host: &mut dyn ServerHost, player: u128, suit: &mut SuitPower, wanted: i64) {
    for (slot, mut stack) in packs(host, player) {
        let held = stored(&stack);
        let taken = held.min(wanted);
        if taken > 0 && keep(&mut stack, held - taken) && util::set_slot(host, player, slot, Some(stack)) {
            suit.energy_storage().receive_energy(taken);
            break;
        }
    }
}

fn drain_suit_then_packs(host: &mut dyn ServerHost, player: u128, suit: &mut SuitPower, amount: i64) {
    let held = suit.energy_storage().stored_energy();
    let taken = held.min(amount);
    suit.energy_storage().set_stored_energy(held - taken);
    if amount > taken {
        drain_packs(host, player, amount - taken);
    }
}

pub fn suit_step(
    host: &mut dyn ServerHost,
    level: LevelRef,
    player: PlayerRef,
    suit: &mut SuitPower,
    sunlight: bool,
    solar: f64,
    tick: u64,
) {
    let uuid = player.uuid();
    let current = suit.energy_storage().stored_energy();
    let capacity = suit.energy_storage().capacity();
    if current >= capacity && sunlight {
        let surplus = (5.0 * solar.clamp(0.0, 1.0)).round() as i64;
        if surplus > 0 {
            charge_pack(host, uuid, surplus);
        }
    } else if current < capacity {
        feed_suit(host, uuid, suit, (capacity - current).min(100));
    }
    let exempt = event_world::is_exempt(host, player);
    let barrier = suit.has_chip(ExoSuitChip::AsymptoticInfinityBarrier)
        && event_suit::equipped_pieces(host, player) == 4;
    if !barrier || exempt {
        return;
    }
    if suit.energy_storage().stored_energy() + pack_total(host, uuid) <= 0 {
        return;
    }
    drain_suit_then_packs(host, uuid, suit, PASSIVE_COST);
    if tick % 4 == 0 && let Some(at) = player.entity().position(host) {
        let angle = (tick as f64 * 0.35) % std::f64::consts::TAU;
        let point = [at[0] + angle.cos() * 0.95, at[1] + 1.0, at[2] + angle.sin() * 0.95];
        fx::particles(host, level, "end_rod", point, [0.02, 0.15, 0.02], 0.005, 1);
    }
}

pub fn consume(host: &mut dyn ServerHost, player: PlayerRef, amount: i64) -> bool {
    let now = crate::item_suit::charge(host, player);
    let uuid = player.uuid();
    if now.energy + pack_total(host, uuid) < amount {
        return false;
    }
    let from_suit = now.energy.min(amount);
    event_suit::set_charge(host, player, now.energy - from_suit, now.temperature);
    drain_packs(host, uuid, amount - from_suit);
    true
}

pub fn shields(host: &dyn ServerHost, entity: EntityRef) -> bool {
    let id = i32::try_from(entity.id()).unwrap_or(-1);
    field().guards.get(&id).is_some_and(|guard| guard.barrier)
}

pub fn incoming_damage(event: &mut LivingIncomingDamageEvent<'_>) -> bool {
    if event.kind != "minecraft:player" || event.container.new_damage() <= 0.0 {
        return false;
    }
    let mut field = field();
    let Some(guard) = field.guards.get(&event.entity).copied() else { return false };
    if guard.barrier && !lethal_by_design(event.source.damage_type) {
        *field.spent.entry(guard.player).or_default() += block_cost(event.container.new_damage());
        return true;
    }
    let now = field.now;
    let ready = field.cooldown.get(&guard.player).is_none_or(|last| now - last >= DODGE_COOLDOWN);
    if guard.dodge && ready {
        field.cooldown.insert(guard.player, now);
        field.dodges.push((guard.player, event.source.causing));
        return true;
    }
    false
}

pub fn knockback(entity: i32) -> bool {
    let mut field = field();
    let Some(guard) = field.guards.get(&entity).copied().filter(|guard| guard.barrier) else { return false };
    *field.spent.entry(guard.player).or_default() += KNOCKBACK_COST;
    true
}

fn guard_of(host: &mut dyn ServerHost, player: PlayerRef) -> Option<Guard> {
    if event_world::is_exempt(host, player) {
        return None;
    }
    let tags = tags_of(host, player.entity());
    let suit = suit_from_tags(&tags);
    let uuid = player.uuid();
    let energy = prefixed_value(&tags, ENERGY_TAG).unwrap_or(0);
    let barrier = suit.has_chip(ExoSuitChip::AsymptoticInfinityBarrier)
        && event_suit::equipped_pieces(host, player) == 4
        && (energy > 0 || pack_total(host, uuid) > 0);
    let dodge = suit.has_chip(ExoSuitChip::EvasiveReflexThruster)
        && (energy >= DODGE_COST || energy + pack_total(host, uuid) >= DODGE_COST);
    (barrier || dodge).then_some(Guard { player: uuid, barrier, dodge })
}

fn deflected(host: &mut dyn ServerHost, player: PlayerRef, cost: i64, now: i64) {
    let uuid = player.uuid();
    let held = crate::item_suit::charge(host, player);
    let from_suit = held.energy.min(cost);
    event_suit::set_charge(host, player, held.energy - from_suit, held.temperature);
    drain_packs(host, uuid, cost - from_suit);
    let due = field().effects.get(&uuid).is_none_or(|last| now - last >= EFFECT_GAP);
    if !due {
        return;
    }
    field().effects.insert(uuid, now);
    let (Some(level), Some(at)) = (player.level(host), player.entity().position(host)) else { return };
    let middle = [at[0], at[1] + 1.0, at[2]];
    fx::sound(host, level, middle, "minecraft:block.amethyst_block.chime", 0.9, 1.65);
    fx::particles(host, level, "electric_spark", middle, [0.65; 3], 0.03, 10);
    fx::particles(host, level, "end_rod", middle, [0.55; 3], 0.02, 5);
}

pub fn escape_direction(from: [f64; 3], away_from: Option<[f64; 3]>, look: [f64; 3]) -> [f64; 2] {
    let raw = away_from.map_or([-look[0], -look[2]], |other| [from[0] - other[0], from[2] - other[2]]);
    let length = raw[0].hypot(raw[1]);
    if length * length < 1.0e-4 { [0.0, 1.0] } else { [raw[0] / length, raw[1] / length] }
}

fn safe(host: &dyn ServerHost, level: LevelRef, pos: [i32; 3]) -> bool {
    event_world::is_solid(host, level, [pos[0], pos[1] - 1, pos[2]])
        && event_world::is_air(host, level, pos)
        && event_world::is_air(host, level, [pos[0], pos[1] + 1, pos[2]])
}

fn dodge_target(host: &dyn ServerHost, level: LevelRef, at: [f64; 3], away: [f64; 2], distance: f64) -> Option<[i32; 3]> {
    let height = at[1].floor() as i32;
    let mut best: Option<[i32; 3]> = None;
    for degrees in [0.0f64, 35.0, -35.0, 60.0, -60.0, 90.0, -90.0] {
        let (sin, cos) = degrees.to_radians().sin_cos();
        let x = (at[0] + (away[0] * cos - away[1] * sin) * distance).floor() as i32;
        let z = (at[2] + (away[0] * sin + away[1] * cos) * distance).floor() as i32;
        for lift in (0..=6).rev() {
            let check = [x, height + lift, z];
            if safe(host, level, check) && best.is_none_or(|found| check[1] > found[1]) {
                best = Some(check);
            }
        }
    }
    best.or_else(|| {
        [-1, -2].into_iter().find_map(|drop| {
            let x = (at[0] + away[0] * distance).floor() as i32;
            let z = (at[2] + away[1] * distance).floor() as i32;
            let check = [x, height + drop, z];
            (safe(host, level, check) && level.can_see_sky(host, check) == Some(true)).then_some(check)
        })
    })
}

fn dodge(host: &mut dyn ServerHost, player: PlayerRef, attacker: i32) {
    if !consume(host, player, DODGE_COST) {
        return;
    }
    let entity = player.entity();
    let (Some(level), Some(at)) = (player.level(host), entity.position(host)) else { return };
    let foe = u32::try_from(attacker).ok().filter(|id| *id != 0).and_then(|id| host.entity(id));
    let worm = foe.is_some_and(|foe| event_world::kind_of(host, foe).is_some_and(|kind| kind.ends_with("sandworm")));
    let from = foe.and_then(|foe| foe.position(host));
    let look = entity.view_vector(host).unwrap_or([0.0, 0.0, 1.0]);
    let away = escape_direction(at, from, look);
    let Some(target) = dodge_target(host, level, at, away, if worm { 20.0 } else { 7.0 }) else { return };
    let to = [f64::from(target[0]) + 0.5, f64::from(target[1]), f64::from(target[2]) + 0.5];
    fx::particles(host, level, "electric_spark", [at[0], at[1] + 0.8, at[2]], [0.25, 0.4, 0.25], 0.08, 18);
    fx::sound(host, level, at, "minecraft:entity.player.teleport", 1.1, 1.5);
    entity.teleport_to(host, to, None);
    entity.reset_fall_distance(host);
    fx::particles(host, level, "poof", [to[0], to[1] + 0.8, to[2]], [0.25, 0.4, 0.25], 0.05, 15);
    fx::sound(host, level, to, "minecraft:entity.generic.explode", 0.35, 1.8);
}

pub fn tick(host: &mut dyn ServerHost) {
    let now = event_world::overworld(host).and_then(|level| level.game_time(host)).unwrap_or(0);
    let (spent, dodges) = {
        let mut field = field();
        field.now = now;
        (std::mem::take(&mut field.spent), std::mem::take(&mut field.dodges))
    };
    let players = event_world::players(host);
    let mut guards = HashMap::new();
    for player in &players {
        let uuid = player.uuid();
        if let Some(cost) = spent.get(&uuid) {
            deflected(host, *player, *cost, now);
        }
        for (_, attacker) in dodges.iter().filter(|(who, _)| *who == uuid) {
            dodge(host, *player, *attacker);
        }
        if let (Some(guard), Ok(id)) = (guard_of(host, *player), i32::try_from(player.entity().id())) {
            guards.insert(id, guard);
        }
    }
    field().guards = guards;
}

struct Pack;

#[mod_api::horizon_part]
impl ItemPart for Pack {
    fn tooltip(&self, _: &dyn ClientHost, event: &mut TooltipEvent<'_>) {
        let description = Text::translate("tooltip.sandstorm.portable_energy_pack.desc", Vec::new());
        event.lines.push((description, 0xFFAA_AAAA));
        let energy = Text::literal(format!("{} / {PACK_CAPACITY} FE", stored(event.stack)));
        event.lines.push((energy, 0xFF55_FFFF));
    }
}

pub fn register(r: &mut dyn Registrar) {
    let key = r.item_key(PACK);
    r.item_part(key, Pack);
}

#[cfg(test)]
mod gap2_survival_rules {
    use super::*;

    const JAVA: &str =
        include_str!("../../src/main/java/com/fhfelipefh/sandstorm/content/survival/MugenInfinityHandler.java");

    #[test]
    fn barrier_costs_match_the_java_handler() {
        for line in [
            format!("PASSIVE_ENERGY_COST_PER_TICK = {PASSIVE_COST}L;"),
            format!("BASE_BLOCK_ENERGY_COST = {BLOCK_COST}L;"),
            format!("DAMAGE_MULTIPLIER_ENERGY_COST = {DAMAGE_COST}L;"),
            format!("KNOCKBACK_BLOCK_ENERGY_COST = {KNOCKBACK_COST}L;"),
        ] {
            assert!(JAVA.contains(&line), "{line}");
        }
        assert_eq!(block_cost(4.0), 450);
        assert!(lethal_by_design("minecraft:out_of_world"));
        assert!(!lethal_by_design("minecraft:mob_attack"));
    }

    #[test]
    fn a_dodge_runs_away_from_the_attacker_or_backwards() {
        assert_eq!(escape_direction([2.0, 0.0, 0.0], Some([0.0; 3]), [0.0; 3]), [1.0, 0.0]);
        assert_eq!(escape_direction([0.0; 3], None, [0.0, 0.0, 1.0]), [-0.0, -1.0]);
        assert_eq!(escape_direction([0.0; 3], Some([0.0; 3]), [0.0; 3]), [0.0, 1.0]);
    }
}
