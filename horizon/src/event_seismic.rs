use crate::event_weather::vibration_damping;
use crate::event_world::{
    block_id, block_pos, center, dimension_of, is_exempt, is_sandstorm_world, overlay, rng,
    OVERWORLD,
};
use crate::seismic::SeismicTracker;
use mod_api::{LevelRef, PlayerRef, ServerHost, SoundSource, SpawnReason};
use std::sync::Mutex;

pub const WARNING_THRESHOLD: f64 = 60.0;
pub const ATTACK_THRESHOLD: f64 = 100.0;
const SAFE_TAG: &str = "sandstorm:seismic_safe_blocks";

static TRACKER: Mutex<Option<SeismicTracker>> = Mutex::new(None);
static TICKS: Mutex<u64> = Mutex::new(0);

fn with_tracker<T>(run: impl FnOnce(&mut SeismicTracker) -> T) -> Option<T> {
    let mut tracker = TRACKER.lock().ok()?;
    Some(run(tracker.get_or_insert_with(SeismicTracker::with_defaults)))
}

pub fn in_safe_zone(x: i32, z: i32) -> bool {
    with_tracker(|tracker| tracker.is_inside_safe_zone(x, z)).unwrap_or(false)
}

pub fn record_vibration(chunk_x: i32, chunk_z: i32, amount: f64) {
    with_tracker(|tracker| tracker.add_vibration(chunk_x, chunk_z, amount));
}

pub fn reset() {
    with_tracker(SeismicTracker::reset);
}

pub fn step_vibration(sprinting: bool, horizontal_speed_sq: f64, multiplier: f64) -> f64 {
    if sprinting {
        0.8 * multiplier
    } else if horizontal_speed_sq > 0.001 {
        0.2 * multiplier
    } else {
        0.0
    }
}

pub fn worm_size(roll: i32) -> i32 {
    match roll {
        ..25 => 1,
        25..80 => 2,
        80..95 => 3,
        _ => 4,
    }
}

fn is_safe_block(host: &dyn ServerHost, level: LevelRef, pos: [i32; 3]) -> bool {
    let Some(key) = level.block(host, pos) else { return false };
    host.block_in_tag(key, SAFE_TAG).unwrap_or(false)
        || block_id(host, level, pos).is_some_and(|id| {
            matches!(id.as_str(), "sandstorm:seismic_dampener_paving" | "minecraft:deepslate")
        })
}

pub fn tick(host: &mut dyn ServerHost) {
    if !is_sandstorm_world(host) {
        return;
    }
    let ticks = TICKS.lock().map(|mut ticks| {
        *ticks += 1;
        *ticks
    });
    let Ok(ticks) = ticks else { return };
    if ticks % 20 == 0 {
        with_tracker(|tracker| tracker.decay_all(0.5));
    }
    let Some(level) = host.level(OVERWORLD) else { return };
    for player in level.online_players(host).unwrap_or_default() {
        movement(host, level, player, ticks);
    }
}

fn movement(host: &mut dyn ServerHost, level: LevelRef, player: PlayerRef, ticks: u64) {
    let entity = player.entity();
    if is_exempt(host, player)
        || !entity.on_ground(host).unwrap_or(false)
        || dimension_of(host, player) != OVERWORLD
    {
        return;
    }
    let Some(at) = entity.position(host) else { return };
    let pos = block_pos(at);
    if in_safe_zone(pos[0], pos[2]) || crate::gap_zones::quiet(OVERWORLD, pos) {
        return;
    }
    let below = entity.on_block(host).unwrap_or([pos[0], pos[1] - 1, pos[2]]);
    if is_safe_block(host, level, below) || is_safe_block(host, level, pos) {
        return;
    }
    let velocity = entity.velocity(host).unwrap_or_default();
    let mut multiplier = vibration_damping();
    if crate::event_world::tags_of(host, entity).iter().any(|tag| tag == "sandstorm.upgrade.seismic") {
        multiplier *= 0.25;
    }
    let amount = step_vibration(
        entity.is_sprinting(host).unwrap_or(false),
        velocity[0] * velocity[0] + velocity[2] * velocity[2],
        multiplier,
    );
    let (chunk_x, chunk_z) = (pos[0] >> 4, pos[2] >> 4);
    let vibration = with_tracker(|tracker| {
        tracker.add_vibration(chunk_x, chunk_z, amount);
        tracker.vibration(chunk_x, chunk_z)
    })
    .unwrap_or(0.0);
    if vibration >= ATTACK_THRESHOLD {
        spawn_worm_encounter(host, player);
        with_tracker(|tracker| tracker.clear_chunk_vibration(chunk_x, chunk_z));
    } else if vibration >= WARNING_THRESHOLD && ticks % 60 == 0 {
        overlay(host, player, "warning.sandstorm.worm_rumble");
        level.play_sound(host, "sandstorm:entity.sandworm.rumble", center(pos), SoundSource::Hostile, 1.0, 0.8);
    }
}

pub fn spawn_worm_encounter(host: &mut dyn ServerHost, player: PlayerRef) {
    let entity = player.entity();
    let (Some(level), Some(at)) = (player.level(host), entity.position(host)) else { return };
    let yaw = f64::from(entity.rotation(host).map_or(0.0, |rotation| rotation[0]));
    let pos = block_pos(at);
    let spawn = [pos[0] + (yaw.cos() * 16.0) as i32, pos[1], pos[2] + (yaw.sin() * 16.0) as i32];
    let at = [f64::from(spawn[0]), f64::from(spawn[1]), f64::from(spawn[2])];
    let size = worm_size(rng(11).next_int(100));
    if let Some(worm) = level.spawn_mob(host, "sandstorm:sandworm", at, SpawnReason::Triggered) {
        worm.add_tag(host, &format!("sandstorm.worm_size:{size}"));
        overlay(host, player, "warning.sandstorm.worm_emerge");
        level.play_sound(host, "sandstorm:entity.sandworm.emerge", at, SoundSource::Hostile, 1.2, 0.9);
    }
}

#[cfg(test)]
mod event_seismic_rules {
    use super::*;

    #[test]
    fn vibration_amount_matches_the_java_handler() {
        assert!((step_vibration(true, 0.0, 1.0) - 0.8).abs() < 1e-9);
        assert!((step_vibration(false, 0.01, 0.5) - 0.1).abs() < 1e-9);
        assert!(step_vibration(false, 0.0, 1.0).abs() < 1e-9);
    }

    #[test]
    fn worm_size_uses_the_java_distribution() {
        assert_eq!([worm_size(0), worm_size(25), worm_size(80), worm_size(95)], [1, 2, 3, 4]);
    }
}
