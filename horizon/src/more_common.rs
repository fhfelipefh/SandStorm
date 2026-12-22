use crate::item_fx as fx;
use mod_api::{
    Direction, Host, LevelRef, ParticleKey, ParticleOptions, Registrar, ServerHost, SetPlacedByEvent,
};
use std::collections::HashMap;
use std::sync::{Mutex, MutexGuard, OnceLock, PoisonError};

pub const DIRS: [(&str, [i32; 3], Direction); 6] = [
    ("down", [0, -1, 0], Direction::Down),
    ("up", [0, 1, 0], Direction::Up),
    ("north", [0, 0, -1], Direction::North),
    ("south", [0, 0, 1], Direction::South),
    ("west", [-1, 0, 0], Direction::West),
    ("east", [1, 0, 0], Direction::East),
];

const PARTICLES: [&str; 16] = [
    "flame", "poof", "crit", "portal", "reverse_portal", "sonic_boom", "campfire_cosy_smoke", "snowflake",
    "electric_spark", "white_ash", "scrape", "happy_villager", "sculk_soul", "glow", "smoke", "falling_dust",
];

static KEYS: OnceLock<HashMap<&'static str, ParticleKey>> = OnceLock::new();

pub fn register(r: &mut dyn Registrar) {
    let keys = PARTICLES.iter().map(|name| (*name, r.particle_key(&format!("minecraft:{name}")))).collect();
    let _ = KEYS.set(keys);
}

pub fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

pub fn offset(name: &str) -> [i32; 3] {
    DIRS.iter().find(|entry| entry.0 == name).map_or([0, 0, -1], |entry| entry.1)
}

pub fn along(pos: [i32; 3], step: [i32; 3], count: i32) -> [i32; 3] {
    [pos[0] + step[0] * count, pos[1] + step[1] * count, pos[2] + step[2] * count]
}

pub fn facing_from_look(view: [f64; 3], horizontal_only: bool) -> &'static str {
    let [x, y, z] = view;
    if !horizontal_only && y.abs() > x.abs().max(z.abs()) {
        return if y > 0.0 { "down" } else { "up" };
    }
    if x.abs() > z.abs() {
        if x > 0.0 { "west" } else { "east" }
    } else if z > 0.0 {
        "north"
    } else {
        "south"
    }
}

pub fn face_placer(host: &mut dyn ServerHost, event: &SetPlacedByEvent<'_>, horizontal_only: bool) {
    let Some(view) = event.placer.and_then(|placer| placer.view_vector(host)) else {
        return;
    };
    let facing = facing_from_look(view, horizontal_only);
    crate::block_interact::set_property(host, event.level, event.pos, "facing", facing);
}

pub fn block_id(host: &dyn ServerHost, level: LevelRef, pos: [i32; 3]) -> String {
    level.block(host, pos).map(|block| block.id(host)).unwrap_or_default()
}

pub fn prop(host: &dyn Host, level: LevelRef, pos: [i32; 3], key: &str) -> String {
    level.block_property(host, pos, key).unwrap_or_default()
}

pub fn set(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3], key: &str, value: &str) {
    crate::block_interact::set_property(host, level, pos, key, value);
}

pub fn set_named(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3], state: &str) -> bool {
    fx::state_of(host, state).is_some_and(|state| fx::set_block(host, level, pos, state))
}

pub fn sound(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3], id: &str, volume: f32, pitch: f32) {
    fx::block_sound(host, level, pos, &format!("minecraft:{id}"), volume, pitch);
}

pub fn particles(
    host: &mut dyn ServerHost,
    level: LevelRef,
    name: &str,
    at: [f64; 3],
    spread: [f64; 3],
    speed: f64,
    count: i32,
) {
    if let Some(key) = KEYS.get().and_then(|keys| keys.get(name)) {
        level.send_particles(host, &ParticleOptions::simple(*key), None, at, spread, speed, count);
    }
}

pub fn dust_particles(host: &mut dyn ServerHost, level: LevelRef, block: &str, at: [f64; 3], spread: f64, count: i32) {
    let state = fx::state_of(host, block);
    if let Some(key) = KEYS.get().and_then(|keys| keys.get("falling_dust")) {
        level.send_particles(host, &ParticleOptions::simple(*key), state, at, [spread; 3], 0.02, count);
    }
}

#[cfg(test)]
mod more_common_rules {
    use super::*;

    #[test]
    fn placed_blocks_face_the_player() {
        assert_eq!(facing_from_look([0.0, -0.9, 0.3], false), "up");
        assert_eq!(facing_from_look([0.0, -0.9, 0.3], true), "north");
        assert_eq!(facing_from_look([0.9, 0.0, 0.1], true), "west");
        assert_eq!(facing_from_look([0.0, 0.0, -1.0], false), "south");
    }

    #[test]
    fn every_direction_has_a_unit_offset() {
        for (name, step, _) in DIRS {
            assert_eq!(offset(name), step);
            assert_eq!(step.iter().map(|part| part.abs()).sum::<i32>(), 1);
        }
    }
}
