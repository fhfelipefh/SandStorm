use crate::entity_hostiles::Actor;
use crate::entity_rules::{INPUT_BACKWARD, INPUT_FORWARD, INPUT_JUMP};
use crate::entity_world::{Memory, array, block_id, input, load, particles, player_of, store};
use crate::event_world;
use crate::vec3::Vec3;
use mod_api::{LevelRef, PlayerRef, ServerHost, SoundSource};
use std::collections::HashMap;
use std::sync::{LazyLock, Mutex, MutexGuard, PoisonError};

const HARNESS: &str = "sandstorm:rappel_harness";
const COOLDOWN: i64 = 25;
const MAX_DEPTH: i32 = 128;
const ANCHORS: [&str; 2] = ["sandstorm:rappel_anchor", "sandstorm:glowing_rappel_anchor"];
const ROPES: [&str; 2] = ["sandstorm:rappel_rope", "sandstorm:glowing_rappel_rope"];
const CHEST_SLOT: u32 = 38;

#[derive(Default)]
struct Riders {
    cooldown: HashMap<u128, i64>,
}

static RIDERS: LazyLock<Mutex<Riders>> = LazyLock::new(Mutex::default);

fn riders() -> MutexGuard<'static, Riders> {
    RIDERS.lock().unwrap_or_else(PoisonError::into_inner)
}

pub fn reset() {
    riders().cooldown.clear();
}

pub fn travel_limits(anchor_y: i32, depth: i32) -> (f64, f64) {
    (f64::from(anchor_y - depth.max(1)) + 0.1, f64::from(anchor_y) - 0.2)
}

pub fn climb_step(flags: i32, suit: bool, sprinting: bool) -> f64 {
    let boost = if sprinting { 1.75 } else { 1.0 };
    if flags & (INPUT_JUMP | INPUT_FORWARD) != 0 {
        (if suit { 0.45 } else { 0.30 }) * boost
    } else if flags & INPUT_BACKWARD != 0 {
        -(if suit { 0.50 } else { 0.35 }) * boost
    } else {
        0.0
    }
}

fn depth_below(host: &dyn ServerHost, level: LevelRef, anchor: [i32; 3]) -> i32 {
    (1..=MAX_DEPTH)
        .take_while(|step| ROPES.contains(&block_id(host, level, [anchor[0], anchor[1] - step, anchor[2]]).as_str()))
        .count() as i32
}

pub fn attach(host: &mut dyn ServerHost, player: PlayerRef, level: LevelRef, anchor: [i32; 3]) -> bool {
    let entity = player.entity();
    if entity.vehicle(host).is_some() {
        return false;
    }
    let Some(at) = entity.position(host) else { return false };
    let (min_y, max_y) = travel_limits(anchor[1], depth_below(host, level, anchor));
    let middle = [f64::from(anchor[0]) + 0.5, at[1].clamp(min_y, max_y), f64::from(anchor[2]) + 0.5];
    let dimension = level.dimension_id();
    let Some(id) = host.summon(dimension, HARNESS, middle, Default::default()) else { return false };
    let Some(harness) = host.entity(id) else { return false };
    let mut memory = load(host, harness).unwrap_or_default();
    memory.set_point("anchor", Vec3::new(f64::from(anchor[0]), f64::from(anchor[1]), f64::from(anchor[2])));
    memory.set("min_y", (min_y * 1000.0).round() as i64);
    memory.set("max_y", (max_y * 1000.0).round() as i64);
    store(host, harness, memory);
    harness.set_no_gravity(host, true);
    entity.set_velocity(host, [0.0; 3]);
    entity.reset_fall_distance(host);
    if !entity.start_riding(host, harness, true) {
        harness.discard(host);
        return false;
    }
    let sound_at = anchor.map(|axis| f64::from(axis) + 0.5);
    level.play_sound(host, "minecraft:item.armor.equip_chain", sound_at, SoundSource::Players, 1.0, 1.2);
    true
}

fn suited(host: &dyn ServerHost, player: PlayerRef) -> bool {
    player.inventory_slots(host).unwrap_or_default().iter().any(|(slot, stack)| {
        *slot == CHEST_SLOT && stack.item().id(host) == "sandstorm:space_suit_chestplate"
    })
}

fn cooled(uuid: u128, now: i64) -> bool {
    riders().cooldown.get(&uuid).is_some_and(|expiry| now < *expiry)
}

pub fn harness_tick(host: &mut dyn ServerHost, actor: &Actor, memory: &mut Memory) {
    let harness = actor.entity;
    harness.set_no_gravity(host, true);
    harness.reset_fall_distance(host);
    let now = actor.level.game_time(host).unwrap_or(0);
    let Some(anchor) = memory.point("anchor").map(|point| [point.x as i32, point.y as i32, point.z as i32]) else {
        harness.discard(host);
        return;
    };
    if actor.level.is_loaded(host, anchor) && !ANCHORS.contains(&block_id(host, actor.level, anchor).as_str()) {
        harness.discard(host);
        return;
    }
    let rider = harness.passengers(host).and_then(|all| all.into_iter().next());
    let Some((rider, player)) = rider.and_then(|rider| Some((rider, player_of(host, rider)?))) else {
        if let Some(uuid) = memory.uuid("rider") {
            riders().cooldown.insert(uuid, now + COOLDOWN);
            harness.discard(host);
        } else if memory.int("tick") > 10 {
            harness.discard(host);
        }
        return;
    };
    memory.set_uuid("rider", player.uuid());
    rider.reset_fall_distance(host);
    let [min_y, max_y] = ["min_y", "max_y"].map(|key| memory.int(key) as f64 / 1000.0);
    let suit = suited(host, player);
    let sprinting = rider.is_sprinting(host) == Some(true);
    let step = climb_step(input(player.uuid()), suit, sprinting);
    let next = (actor.pos.y + step).clamp(min_y, max_y);
    let to = Vec3::new(f64::from(anchor[0]) + 0.5, next, f64::from(anchor[2]) + 0.5);
    harness.set_velocity(host, array(Vec3::new(to.x - actor.pos.x, next - actor.pos.y, to.z - actor.pos.z)));
    if step == 0.0 {
        return;
    }
    let tick = memory.int("tick");
    if tick % 6 == 0 {
        let pitch = if step > 0.0 { 1.4 } else { 1.1 };
        actor.level.play_sound(host, "minecraft:block.chain.step", array(actor.pos), SoundSource::Players, 0.7, pitch);
    }
    if (suit || sprinting) && tick % 2 == 0 {
        let particle = if step > 0.0 { "minecraft:crit" } else { "minecraft:electric_spark" };
        particles(host, actor.level, particle, to, Vec3::new(0.1, 0.1, 0.1), 0.05, 2);
    }
    if step < 0.0 && next <= min_y + 0.05 {
        riders().cooldown.insert(player.uuid(), now + COOLDOWN);
        rider.stop_riding(host);
        harness.discard(host);
    }
}

fn nearby_anchor(host: &dyn ServerHost, level: LevelRef, at: [f64; 3]) -> Option<[i32; 3]> {
    let base = [at[0].floor() as i32, at[1].floor() as i32, at[2].floor() as i32];
    for dx in [0, -1, 1] {
        for dz in [0, -1, 1] {
            let (x, z) = (base[0] + dx, base[2] + dz);
            let within = |value: f64, start: i32| (f64::from(start) - 1.05..=f64::from(start) + 2.05).contains(&value);
            if !within(at[0], x) || !within(at[2], z) {
                continue;
            }
            for dy in [0, 1] {
                if let Some(anchor) = crate::block_interact::find_anchor(host, level, [x, base[1] + dy, z]) {
                    return Some(anchor);
                }
            }
        }
    }
    None
}

pub fn tick(host: &mut dyn ServerHost) {
    let now = event_world::overworld(host).and_then(|level| level.game_time(host)).unwrap_or(0);
    for player in event_world::players(host) {
        let entity = player.entity();
        let falling = entity.fall_distance(host).is_some_and(|distance| distance > 0.5);
        if !falling
            || entity.on_ground(host) != Some(false)
            || entity.vehicle(host).is_some()
            || player.is_spectator(host) == Some(true)
            || cooled(player.uuid(), now)
        {
            continue;
        }
        let (Some(level), Some(at)) = (player.level(host), entity.position(host)) else { continue };
        if let Some(anchor) = nearby_anchor(host, level, at) {
            attach(host, player, level, anchor);
        }
    }
}

#[cfg(test)]
mod gap2_rappel_rules {
    use super::*;

    #[test]
    fn the_harness_stays_between_the_rope_end_and_the_anchor() {
        assert_eq!(travel_limits(100, 20), (80.1, 99.8));
        assert_eq!(travel_limits(100, 0).0, 99.1);
    }

    #[test]
    fn suit_and_sprint_speed_up_the_winch() {
        assert_eq!(climb_step(INPUT_JUMP, false, false), 0.30);
        assert_eq!(climb_step(INPUT_BACKWARD, true, false), -0.50);
        assert!(climb_step(INPUT_FORWARD, true, true) > 0.78);
        assert_eq!(climb_step(0, true, true), 0.0);
    }
}
