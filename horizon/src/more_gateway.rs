use crate::energy_grid;
use crate::energy_nbt as nbt;
use crate::item_fx as fx;
use crate::more_common as common;
use mod_api::{
    BlockEntityPart, BlockEntityTickEvent, BlockEntityTicksEvent, BlockPart, Compound, Host,
    InteractionResult, LevelRef, PlayerRef, Registrar, ServerHost, Text, UseItemOnEvent, UseWithoutItemEvent,
};
use std::collections::HashMap;
use std::sync::{LazyLock, Mutex};

pub const BLOCK: &str = "sandstorm:subspace_gateway";
pub const MAX_ENERGY: i64 = 100_000;
pub const JUMP_COST: i64 = 20_000;
pub const IDLE_CONSUMPTION: i64 = 5;
pub const COOLDOWN_TICKS: i64 = 100;
const OVERWORLD: &str = "minecraft:overworld";
const NETHER: &str = "minecraft:the_nether";
const SEARCH: i32 = 12;
const LINK: [&str; 3] = ["linkedX", "linkedY", "linkedZ"];

static JUMPS: Mutex<Vec<(String, u32)>> = Mutex::new(Vec::new());
static COOLDOWNS: LazyLock<Mutex<HashMap<u128, i64>>> = LazyLock::new(Mutex::default);

pub fn reset() {
    common::lock(&JUMPS).clear();
    common::lock(&COOLDOWNS).clear();
}

pub fn stepped(dimension: &str, entity: i32) {
    let Ok(entity) = u32::try_from(entity) else {
        return;
    };
    let mut jumps = common::lock(&JUMPS);
    if jumps.len() < 256 && !jumps.iter().any(|entry| entry.1 == entity) {
        jumps.push((dimension.to_owned(), entity));
    }
}

pub fn fuel_value(item: &str) -> i64 {
    match item {
        "sandstorm:subspace_warp_core" | "sandstorm:superheated_lithium_capsule" => 50_000,
        "sandstorm:solid_state_accumulator" => 25_000,
        "minecraft:coal_block" => 16_000,
        "minecraft:blaze_rod" => 5000,
        "minecraft:magma_block" | "minecraft:glowstone" => 4000,
        "minecraft:fire_charge" => 3000,
        "minecraft:blaze_powder" => 2500,
        "sandstorm:raw_lithium_salts" | "minecraft:magma_cream" => 2000,
        "minecraft:coal" | "minecraft:charcoal" => 1600,
        "minecraft:glowstone_dust" => 1000,
        _ => i64::from(crate::machine::fuel_energy(item)),
    }
}

pub fn scaled(coordinate: i32, to_nether: bool) -> i32 {
    if to_nether {
        (f64::from(coordinate) / 8.0).floor() as i32
    } else {
        coordinate.saturating_mul(8)
    }
}

fn thermal_rate(host: &dyn ServerHost, level: LevelRef, pos: [i32; 3]) -> i64 {
    let mut rate = if level.dimension_id() == NETHER { 20 } else { 0 };
    for neighbor in nbt::neighbors(pos) {
        rate += match common::block_id(host, level, neighbor).as_str() {
            "minecraft:lava" => 5,
            "minecraft:magma_block" | "minecraft:fire" | "minecraft:soul_fire" => 2,
            _ => 0,
        };
    }
    if common::block_id(host, level, [pos[0], pos[1] - 2, pos[2]]) == "minecraft:lava" {
        rate += 5;
    }
    rate
}

fn data(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3]) -> Option<Compound> {
    host.block_entity(level, pos)?.data(host)
}

fn merge(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3], patch: Compound) {
    if let Some(entity) = host.block_entity(level, pos) {
        let _ = entity.merge_data_quiet(host, patch);
    }
}

fn set_energy(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3], energy: i64) {
    let mut patch = Compound::new();
    nbt::write(&mut patch, nbt::ENERGY, energy.clamp(0, MAX_ENERGY));
    merge(host, level, pos, patch);
}

fn tell(host: &mut dyn ServerHost, player: PlayerRef, key: &str, numbers: &[i64]) {
    let arguments = numbers.iter().map(|value| Text::literal(value.to_string())).collect();
    let _ = player.tell(host, Text::translate(key, arguments));
}

fn status_key(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3]) -> &'static str {
    if thermal_rate(host, level, pos) > 0 {
        "telemetry.sandstorm.subspace_gateway_geothermal_status"
    } else {
        "telemetry.sandstorm.subspace_gateway_status"
    }
}

fn surface(host: &dyn ServerHost, level: LevelRef, x: i32, z: i32) -> i32 {
    let (low, height) = level.height(host).unwrap_or((-64, 384));
    let top = (low + height - 1).min(319);
    let found = (64..=top).rev().find(|y| {
        !matches!(common::block_id(host, level, [x, *y, z]).as_str(), "minecraft:air" | "minecraft:cave_air")
    });
    found.map_or(64, |y| y + 1)
}

fn nether_altitude(host: &dyn ServerHost, level: LevelRef, x: i32, z: i32) -> i32 {
    let air = |y| matches!(common::block_id(host, level, [x, y, z]).as_str(), "minecraft:air" | "minecraft:cave_air");
    (40..=90).find(|y| air(*y) && air(*y + 1)).map_or(64, |y| y - 1)
}

fn find_gateway(host: &mut dyn ServerHost, level: LevelRef, center: [i32; 3]) -> Option<[i32; 3]> {
    let min = [center[0] - SEARCH, center[1] - 24, center[2] - SEARCH];
    let max = [center[0] + SEARCH, center[1] + 24, center[2] + SEARCH];
    for x in (min[0] >> 4)..=(max[0] >> 4) {
        for z in (min[2] >> 4)..=(max[2] >> 4) {
            level.load_chunk(host, [x, z]);
        }
    }
    level
        .block_entities(host, min, max)
        .unwrap_or_default()
        .into_iter()
        .map(|found| found.pos)
        .filter(|pos| common::block_id(host, level, *pos) == BLOCK)
        .min_by_key(|pos| (0..3).map(|axis| i64::from(pos[axis] - center[axis]).pow(2)).sum::<i64>())
}

fn build_landing(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3]) {
    for dx in -1..=1 {
        for dz in -1..=1 {
            let floor = [pos[0] + dx, pos[1], pos[2] + dz];
            let id = common::block_id(host, level, floor);
            if dx == 0 && dz == 0 {
                if id != BLOCK && common::set_named(host, level, floor, BLOCK) {
                    common::set(host, level, floor, "lit", "true");
                }
            } else if matches!(id.as_str(), "minecraft:air" | "minecraft:cave_air" | "minecraft:water" | "minecraft:lava") {
                common::set_named(host, level, floor, "minecraft:obsidian");
            }
            for dy in 1..=3 {
                common::set_named(host, level, [floor[0], floor[1] + dy, floor[2]], "minecraft:air");
            }
        }
    }
}

fn jump(host: &mut dyn ServerHost, level: LevelRef, player: PlayerRef, pos: [i32; 3]) {
    let Some(state) = data(host, level, pos) else {
        return;
    };
    let now = level.game_time(host).unwrap_or(0);
    let uuid = player.uuid();
    let recent = |last: i64| (0..COOLDOWN_TICKS).contains(&(now - last));
    if common::lock(&COOLDOWNS).get(&uuid).copied().is_some_and(recent) {
        return;
    }
    if nbt::read(&state, "cooldownUntil", 0) > now {
        return;
    }
    let energy = nbt::read(&state, nbt::ENERGY, 0);
    if energy < JUMP_COST {
        let key = if thermal_rate(host, level, pos) > 0 {
            "telemetry.sandstorm.subspace_gateway_geothermal_charging"
        } else {
            "telemetry.sandstorm.subspace_gateway_insufficient_energy"
        };
        tell(host, player, key, &[energy, JUMP_COST]);
        common::lock(&COOLDOWNS).insert(uuid, now - COOLDOWN_TICKS + 20);
        return;
    }
    let to_nether = match level.dimension_id() {
        OVERWORLD => true,
        NETHER => false,
        _ => return,
    };
    let destination = if to_nether { NETHER } else { OVERWORLD };
    let Some(target) = host.level(destination) else {
        return;
    };
    let x = scaled(pos[0], to_nether);
    let z = scaled(pos[2], to_nether);
    if !target.load_chunk(host, [x >> 4, z >> 4]) {
        return;
    }
    let y = if to_nether { nether_altitude(host, target, x, z) } else { surface(host, target, x, z).max(64) };
    let linked = state.contains_key(&LINK[0].into()).then(|| LINK.map(|key| nbt::read(&state, key, 0) as i32));
    let linked = linked.filter(|at| {
        target.load_chunk(host, [at[0] >> 4, at[2] >> 4]);
        common::block_id(host, target, *at) == BLOCK
    });
    let landing = match linked.or_else(|| find_gateway(host, target, [x, y, z])) {
        Some(found) => found,
        None => {
            build_landing(host, target, [x, y, z]);
            [x, y, z]
        }
    };
    let mut patch = Compound::new();
    nbt::write(&mut patch, nbt::ENERGY, energy - JUMP_COST);
    nbt::write(&mut patch, "cooldownUntil", now + COOLDOWN_TICKS);
    for (key, value) in LINK.iter().zip(landing) {
        nbt::write(&mut patch, key, i64::from(value));
    }
    merge(host, level, pos, patch);
    let mut arrival = data(host, target, landing).unwrap_or_default();
    let held = nbt::read(&arrival, nbt::ENERGY, 0).max(JUMP_COST);
    nbt::write(&mut arrival, nbt::ENERGY, held);
    let target_now = target.game_time(host).unwrap_or(now);
    nbt::write(&mut arrival, "cooldownUntil", target_now + COOLDOWN_TICKS);
    for (key, value) in LINK.iter().zip(pos) {
        nbt::write(&mut arrival, key, i64::from(value));
    }
    merge(host, target, landing, arrival);
    common::lock(&COOLDOWNS).insert(uuid, now);
    crate::event_restrictions::authorize_subspace_transit(uuid);
    let at = [f64::from(landing[0]) + 0.5, f64::from(landing[1]) + 1.0, f64::from(landing[2]) + 1.5];
    player.entity().teleport_to_level(host, destination, at, Some([180.0, 0.0]));
    common::sound(host, target, landing, "block.beacon.activate", 1.0, 1.2);
    common::sound(host, level, pos, "block.beacon.deactivate", 1.0, 0.8);
    let key = if to_nether {
        "telemetry.sandstorm.subspace_transit_nether"
    } else {
        "telemetry.sandstorm.subspace_transit_overworld"
    };
    tell(host, player, key, &[]);
}

pub fn tick(host: &mut dyn ServerHost) {
    let jumps = std::mem::take(&mut *common::lock(&JUMPS));
    for (dimension, entity) in jumps {
        let Some(level) = host.level(&dimension) else {
            continue;
        };
        let Some(entity) = host.entity(entity) else {
            continue;
        };
        let Some(player) = host.living(entity).and_then(|living| living.player(host)) else {
            continue;
        };
        let Some(at) = entity.position(host) else {
            continue;
        };
        let under = [at[0].floor() as i32, (at[1] - 0.2).floor() as i32, at[2].floor() as i32];
        if common::block_id(host, level, under) == BLOCK {
            jump(host, level, player, under);
        }
    }
}

#[derive(Clone, Copy)]
pub struct GatewayPart;

#[mod_api::horizon_part]
impl BlockPart for GatewayPart {
    fn use_without_item(&self, host: &mut dyn ServerHost, event: &mut UseWithoutItemEvent<'_>) -> Option<InteractionResult> {
        let player = host.player(event.click.player)?;
        let level = player.level(host)?;
        let pos = event.click.pos;
        let energy = nbt::neighbor_energy(host, level, pos, nbt::ENERGY)?;
        let key = status_key(host, level, pos);
        tell(host, player, key, &[energy, MAX_ENERGY]);
        Some(InteractionResult::Consume)
    }

    fn use_item_on(&self, host: &mut dyn ServerHost, event: &mut UseItemOnEvent<'_>) -> Option<InteractionResult> {
        let player = host.player(event.click.player)?;
        let level = player.level(host)?;
        let pos = event.click.pos;
        let held = event.click.stack?;
        let item = fx::item_id(host, held);
        let living = host.living(player.entity())?;
        let creative = player.is_creative(host) == Some(true);
        let energy = nbt::neighbor_energy(host, level, pos, nbt::ENERGY)?;
        let bucket = item == "minecraft:lava_bucket";
        let value = if bucket { 20_000 } else { fuel_value(&item) };
        if value > 0 && energy < MAX_ENERGY {
            let next = (energy + value).min(MAX_ENERGY);
            set_energy(host, level, pos, next);
            if !creative {
                if bucket {
                    let empty = fx::new_stack(host, "minecraft:bucket", 1);
                    let _ = living.set_hand_item(host, event.click.hand, empty);
                } else {
                    fx::consume_held(host, living, event.click.hand);
                }
            }
            let sound = if bucket { "item.bucket.empty_lava" } else { "item.firecharge.use" };
            common::sound(host, level, pos, sound, 0.8, 1.2);
            tell(host, player, "telemetry.sandstorm.subspace_gateway_fueled", &[next, MAX_ENERGY]);
            return Some(InteractionResult::Success);
        }
        let key = status_key(host, level, pos);
        tell(host, player, key, &[energy, MAX_ENERGY]);
        Some(InteractionResult::Success)
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for GatewayPart {
    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        if event.block == BLOCK {
            event.ticks = true;
        }
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let dimension = host.dimension();
        let pos = event.pos;
        let Some(level) = host.level(dimension) else {
            return;
        };
        let now = level.game_time(host).unwrap_or(0);
        let before = nbt::read(&event.entity.nbt, nbt::ENERGY, 0);
        let mut energy = before;
        if now % 20 == 0 {
            let income = energy_grid::grid().wpt_charge(dimension, pos, now) * 15;
            energy = (energy + income.max(0)).min(MAX_ENERGY);
        }
        energy = (energy + thermal_rate(host, level, pos)).min(MAX_ENERGY);
        let lit = energy >= JUMP_COST;
        if lit && now % 20 == 0 {
            energy = (energy - IDLE_CONSUMPTION).max(0);
        }
        if (common::prop(host, level, pos, "lit") == "true") != lit {
            common::set(host, level, pos, "lit", if lit { "true" } else { "false" });
        }
        if energy != before {
            nbt::write(&mut event.entity.nbt, nbt::ENERGY, energy);
        }
    }
}

pub fn register(r: &mut dyn Registrar) {
    let key = r.block_key(BLOCK);
    r.block_part(key, GatewayPart);
    let kind = r.block_entity_type("subspace_gateway").blocks(&["subspace_gateway"]).build();
    r.block_entity_part(&kind, GatewayPart).expect("native subspace gateway block entity");
}

#[cfg(test)]
mod more_gateway_rules {
    use super::*;

    #[test]
    fn coordinates_scale_by_eight_between_dimensions() {
        assert_eq!(scaled(800, true), 100);
        assert_eq!(scaled(-9, true), -2);
        assert_eq!(scaled(100, false), 800);
    }

    #[test]
    fn subspace_fuels_keep_their_java_values() {
        assert_eq!(fuel_value("sandstorm:subspace_warp_core"), 50_000);
        assert_eq!(fuel_value("minecraft:coal"), 1600);
        assert!(MAX_ENERGY >= JUMP_COST);
    }
}
