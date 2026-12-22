use crate::item_fx as fx;
use mod_api::{ClipBlock, ClipFluid, EntityRef, ExplosionInteraction, ExplosionSettings, Falling, LevelRef, LivingRef, ServerHost};
use std::collections::HashSet;
use std::sync::{Mutex, PoisonError};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Smoke,
    Dart,
    MiniNuke,
    Lapse,
    Reversal,
    Void,
}

impl Kind {
    pub fn gravity(self) -> f64 {
        match self {
            Self::Smoke | Self::Dart | Self::MiniNuke => 0.03,
            Self::Lapse | Self::Reversal | Self::Void => 0.0,
        }
    }
}

struct Projectile {
    serial: u64,
    level: LevelRef,
    owner: EntityRef,
    position: [f64; 3],
    velocity: [f64; 3],
    kind: Kind,
    age: u32,
    collapse: u32,
    pierced: HashSet<u32>,
    done: bool,
}

struct Cloud {
    level: LevelRef,
    position: [f64; 3],
    radius: f64,
    shrink: f64,
    ticks: u32,
    nuclear: bool,
}

struct Paralysis {
    target: EntityRef,
    ticks: i32,
}

struct State {
    projectiles: Vec<Projectile>,
    clouds: Vec<Cloud>,
    paralyzed: Vec<Paralysis>,
}

static SERIAL: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);

static STATE: Mutex<State> = Mutex::new(State { projectiles: Vec::new(), clouds: Vec::new(), paralyzed: Vec::new() });

fn state() -> std::sync::MutexGuard<'static, State> {
    STATE.lock().unwrap_or_else(PoisonError::into_inner)
}

pub fn reset() {
    let mut state = state();
    state.projectiles.clear();
    state.clouds.clear();
    state.paralyzed.clear();
}

pub fn launch(level: LevelRef, owner: EntityRef, position: [f64; 3], velocity: [f64; 3], kind: Kind) {
    state().projectiles.push(Projectile {
        level,
        owner,
        position,
        velocity,
        kind,
        serial: SERIAL.fetch_add(1, std::sync::atomic::Ordering::Relaxed),
        age: 0,
        collapse: 0,
        pierced: HashSet::new(),
        done: false,
    });
}

pub fn paralyze(host: &mut dyn ServerHost, target: EntityRef, living: LivingRef, ticks: i32) {
    fx::effect(host, living, "slowness", ticks, 127);
    fx::effect(host, living, "weakness", ticks, 127);
    if let Some(mob) = host.mob(target) {
        mob.set_target(host, None);
        let _ = mob.set_ai_paused(host, true);
        let mut state = state();
        state.paralyzed.retain(|entry| entry.target.id() != target.id());
        state.paralyzed.push(Paralysis { target, ticks });
    }
}

pub fn tick(host: &mut dyn ServerHost) {
    let (mut projectiles, mut clouds) = {
        let mut state = state();
        let mut released = Vec::new();
        state.paralyzed.retain_mut(|entry| {
            entry.ticks -= 1;
            if entry.ticks <= 0 {
                released.push(entry.target);
            }
            entry.ticks > 0
        });
        let projectiles = std::mem::take(&mut state.projectiles);
        let clouds = std::mem::take(&mut state.clouds);
        drop(state);
        for target in released {
            if let Some(mob) = host.mob(target) {
                let _ = mob.set_ai_paused(host, false);
            }
        }
        (projectiles, clouds)
    };
    for projectile in &mut projectiles {
        step(host, projectile, &mut clouds);
        show(host, projectile);
    }
    clouds.retain_mut(|cloud| linger(host, cloud));
    projectiles.retain(|projectile| !projectile.done);
    let mut state = state();
    state.projectiles.append(&mut projectiles);
    state.clouds.append(&mut clouds);
}

fn show(host: &mut dyn ServerHost, projectile: &Projectile) {
    let mode = match projectile.kind {
        Kind::Lapse => 0,
        Kind::Reversal => 1,
        Kind::Void => 2,
        _ => return,
    };
    if !projectile.done {
        let collapsing = projectile.collapse > 0;
        crate::gap2_world::show_sphere(host, projectile.level, projectile.serial, mode, collapsing, projectile.position);
    }
}

fn linger(host: &mut dyn ServerHost, cloud: &mut Cloud) -> bool {
    cloud.ticks = cloud.ticks.saturating_sub(1);
    cloud.radius -= cloud.shrink;
    if cloud.ticks == 0 || cloud.radius < 0.5 || !cloud.level.is_loaded(host, fx::block_of(cloud.position)) {
        return false;
    }
    if cloud.ticks % 5 != 0 {
        return true;
    }
    let spread = [cloud.radius * 0.5, 0.2, cloud.radius * 0.5];
    fx::particles(host, cloud.level, "campfire_cosy_smoke", cloud.position, spread, 0.01, 12);
    let reach = [cloud.radius, 2.0, cloud.radius];
    let found = fx::living_around(host, cloud.level, fx::sub(cloud.position, reach), fx::add(cloud.position, reach), None);
    for (entity, living) in found {
        let Some(at) = entity.position(host) else {
            continue;
        };
        let flat = [at[0] - cloud.position[0], 0.0, at[2] - cloud.position[2]];
        if fx::length(flat) > cloud.radius {
            continue;
        }
        if cloud.nuclear {
            fx::effect(host, living, "poison", 200, 3);
            fx::effect(host, living, "wither", 200, 2);
            fx::effect(host, living, "slowness", 200, 2);
            fx::effect(host, living, "nausea", 200, 1);
        } else {
            fx::effect(host, living, "blindness", 60, 0);
            fx::effect(host, living, "slowness", 60, 1);
        }
    }
    true
}

struct Impact {
    at: [f64; 3],
    block: Option<[i32; 3]>,
    entity: Option<EntityRef>,
}

fn trace(host: &dyn ServerHost, projectile: &Projectile, next: [f64; 3]) -> Option<Impact> {
    let from = projectile.position;
    let mut impact = match projectile.level.clip(host, from, next, ClipBlock::Collider, ClipFluid::None) {
        Some(hit) if !hit.miss => Some(Impact { at: hit.location, block: Some(hit.block), entity: None }),
        _ => None,
    };
    let limit = impact.as_ref().map_or(next, |found| found.at);
    let min = std::array::from_fn(|axis| from[axis].min(limit[axis]) - 1.0);
    let max = std::array::from_fn(|axis| from[axis].max(limit[axis]) + 1.0);
    let mut best = 1.0;
    for (entity, _) in fx::living_around(host, projectile.level, min, max, Some(projectile.owner)) {
        if projectile.pierced.contains(&entity.id()) {
            continue;
        }
        let Some(bounds) = entity.bounding_box(host) else {
            continue;
        };
        if let Some(at) = fx::segment_hits_box(from, limit, bounds, 0.3) {
            if at <= best {
                best = at;
                let point = fx::add(from, fx::scale(fx::sub(limit, from), at));
                impact = Some(Impact { at: point, block: None, entity: Some(entity) });
            }
        }
    }
    impact
}

fn step(host: &mut dyn ServerHost, projectile: &mut Projectile, clouds: &mut Vec<Cloud>) {
    projectile.age += 1;
    let here = fx::block_of(projectile.position);
    if projectile.age > 200 || !projectile.level.is_loaded(host, here) {
        projectile.done = true;
        return;
    }
    if projectile.collapse > 0 {
        collapse(host, projectile);
        return;
    }
    let next = fx::add(projectile.position, projectile.velocity);
    let impact = trace(host, projectile, next);
    projectile.position = impact.as_ref().map_or(next, |found| found.at);
    projectile.velocity = if projectile.kind.gravity() > 0.0 {
        let mut slowed = fx::scale(projectile.velocity, 0.99);
        slowed[1] -= projectile.kind.gravity();
        slowed
    } else {
        projectile.velocity
    };
    visuals(host, projectile);
    match projectile.kind {
        Kind::Smoke => {
            if impact.is_some() {
                smoke(host, projectile, clouds);
            }
        }
        Kind::Dart => {
            if let Some(impact) = impact {
                dart(host, projectile, &impact);
            }
        }
        Kind::MiniNuke => {
            if impact.is_some() {
                nuke(host, projectile, clouds);
            }
        }
        Kind::Lapse => {
            if impact.is_some() || projectile.age >= 55 {
                projectile.collapse = 1;
                fx::sound(host, projectile.level, projectile.position, "minecraft:block.beacon.activate", 1.6, 0.65);
            } else {
                attract(host, projectile, 9.5, 0.38);
            }
        }
        Kind::Reversal => {
            if impact.is_some() || projectile.age >= 40 {
                reversal_burst(host, projectile);
            }
        }
        Kind::Void => void_step(host, projectile, impact),
    }
}

fn visuals(host: &mut dyn ServerHost, projectile: &Projectile) {
    let level = projectile.level;
    let at = projectile.position;
    match projectile.kind {
        Kind::Smoke => fx::particles(host, level, "cloud", at, [0.05; 3], 0.01, 1),
        Kind::Dart => fx::particles(host, level, "electric_spark", at, [0.02; 3], 0.0, 1),
        Kind::MiniNuke => {
            fx::particles(host, level, "campfire_cosy_smoke", at, [0.08; 3], 0.01, 2);
            fx::particles(host, level, "glow", at, [0.04; 3], 0.01, 1);
        }
        Kind::Lapse => {
            fx::dust(host, level, 0x00B8FF, 1.8, at, 0.55, 5);
            fx::particles(host, level, "soul_fire_flame", at, [0.4; 3], 0.04, 3);
            fx::particles(host, level, "reverse_portal", at, [0.9; 3], 0.08, 4);
        }
        Kind::Reversal => {
            fx::dust(host, level, 0xFF1E42, 1.9, at, 0.35, 7);
            fx::particles(host, level, "flame", at, [0.2; 3], 0.03, 3);
            fx::particles(host, level, "end_rod", at, [0.15; 3], 0.02, 2);
        }
        Kind::Void => {
            fx::dust(host, level, 0x9B30FF, 2.3, at, 0.75, 10);
            fx::dust(host, level, 0xE066FF, 1.9, at, 0.55, 6);
            fx::particles(host, level, "witch", at, [0.65; 3], 0.04, 6);
            fx::particles(host, level, "end_rod", at, [0.35; 3], 0.01, 2);
        }
    }
}

fn smoke(host: &mut dyn ServerHost, projectile: &mut Projectile, clouds: &mut Vec<Cloud>) {
    let [x, y, z] = projectile.position;
    fx::particles(host, projectile.level, "campfire_cosy_smoke", [x, y + 0.3, z], [0.8, 0.4, 0.8], 0.05, 50);
    fx::particles(host, projectile.level, "poof", [x, y + 0.3, z], [0.6, 0.3, 0.6], 0.08, 30);
    fx::sound(host, projectile.level, projectile.position, "minecraft:block.fire.extinguish", 1.0, 0.8);
    clouds.push(Cloud {
        level: projectile.level,
        position: projectile.position,
        radius: 5.0,
        shrink: 0.005,
        ticks: 360,
        nuclear: false,
    });
    projectile.done = true;
}

fn dart(host: &mut dyn ServerHost, projectile: &mut Projectile, impact: &Impact) {
    projectile.done = true;
    let level = projectile.level;
    if let Some(target) = impact.entity {
        fx::hurt(host, target, "thrown", 14.0, Some(projectile.owner));
        if let Some(living) = fx::living_of(host, target) {
            if fx::kind_id(host, target).contains("sandworm") {
                fx::effect(host, living, "slowness", 240, 4);
                fx::effect(host, living, "weakness", 240, 3);
                target.set_velocity(host, [0.0; 3]);
                fx::particles(host, level, "electric_spark", impact.at, [0.8; 3], 0.2, 40);
            } else {
                fx::effect(host, living, "slowness", 160, 3);
                fx::effect(host, living, "poison", 160, 1);
            }
        }
        return;
    }
    for (entity, living) in fx::around(host, level, impact.at, 4.0, Some(projectile.owner)) {
        if fx::kind_id(host, entity).contains("sandworm") {
            fx::effect(host, living, "slowness", 240, 4);
            fx::effect(host, living, "weakness", 240, 3);
        }
    }
    let above = [impact.at[0], impact.at[1] + 0.2, impact.at[2]];
    fx::particles(host, level, "sonic_boom", above, [0.0; 3], 0.0, 1);
    fx::particles(host, level, "electric_spark", above, [0.4; 3], 0.1, 20);
}

pub fn nuke_damage(distance: f64) -> Option<f32> {
    if distance <= 6.0 {
        Some(1000.0)
    } else if distance <= 14.0 {
        Some(500.0)
    } else if distance <= 22.0 {
        Some((250.0 * (1.0 - (distance - 14.0) / 8.0)).max(50.0) as f32)
    } else {
        None
    }
}

fn sphere_offsets(radius: i32) -> impl Iterator<Item = [i32; 3]> {
    (-radius..=radius)
        .flat_map(move |x| (-radius..=radius).flat_map(move |y| (-radius..=radius).map(move |z| [x, y, z])))
        .filter(move |[x, y, z]| x * x + y * y + z * z <= radius * radius)
}

fn offset(origin: [i32; 3], by: [i32; 3]) -> [i32; 3] {
    [origin[0] + by[0], origin[1] + by[1], origin[2] + by[2]]
}

pub fn is_movable_block(id: &str) -> bool {
    !matches!(
        id,
        "minecraft:air"
            | "minecraft:cave_air"
            | "minecraft:void_air"
            | "minecraft:bedrock"
            | "minecraft:barrier"
            | "minecraft:water"
            | "minecraft:lava"
            | "minecraft:obsidian"
            | "minecraft:crying_obsidian"
            | "minecraft:chest"
            | "minecraft:trapped_chest"
            | "minecraft:ender_chest"
            | "minecraft:barrel"
            | "minecraft:spawner"
            | "minecraft:end_portal"
            | "minecraft:end_portal_frame"
            | "minecraft:end_gateway"
            | "minecraft:nether_portal"
            | "minecraft:command_block"
            | "minecraft:chain_command_block"
            | "minecraft:repeating_command_block"
            | "minecraft:structure_block"
            | "minecraft:jigsaw"
    )
}

fn nuke(host: &mut dyn ServerHost, projectile: &mut Projectile, clouds: &mut Vec<Cloud>) {
    projectile.done = true;
    let level = projectile.level;
    let at = projectile.position;
    let _ = level.explode(host, Some(projectile.owner), at, 14.0, false, ExplosionInteraction::Block, ExplosionSettings::default());
    for (entity, _) in fx::living_around(host, level, fx::sub(at, [22.0, 14.0, 22.0]), fx::add(at, [22.0, 14.0, 22.0]), None) {
        let Some(position) = entity.position(host) else {
            continue;
        };
        if let Some(damage) = nuke_damage(fx::length(fx::sub(position, at))) {
            fx::hurt(host, entity, "explosion", damage, Some(projectile.owner));
        }
    }
    let glass = fx::state_of(host, "sandstorm:fulgurite_glass");
    let sludge = fx::state_of(host, "sandstorm:radioactive_sludge");
    let origin = fx::block_of(at);
    for by in sphere_offsets(5) {
        let pos = offset(origin, by);
        let id = level.block(host, pos).map(|block| block.id(host)).unwrap_or_default();
        let replacement = if matches!(id.as_str(), "minecraft:sand" | "minecraft:red_sand" | "minecraft:sandstone") {
            glass.filter(|_| fx::random_unit() < 0.65)
        } else if id == "minecraft:air" {
            let below = level.block(host, offset(pos, [0, -1, 0])).map(|block| block.id(host)).unwrap_or_default();
            sludge.filter(|_| is_movable_block(&below) && fx::random_unit() < 0.25)
        } else {
            None
        };
        if let Some(state) = replacement {
            fx::set_block(host, level, pos, state);
        }
    }
    clouds.push(Cloud { level, position: at, radius: 12.0, shrink: 0.008, ticks: 1200, nuclear: true });
    let [x, y, z] = at;
    fx::particles(host, level, "explosion_emitter", [x, y + 0.5, z], [1.2; 3], 0.0, 8);
    fx::particles(host, level, "explosion", [x, y + 1.0, z], [0.8; 3], 0.0, 4);
    fx::particles(host, level, "campfire_cosy_smoke", [x, y + 1.0, z], [4.5, 3.5, 4.5], 0.12, 160);
    fx::particles(host, level, "sonic_boom", [x, y + 1.0, z], [0.0; 3], 0.0, 2);
}

fn throw_block(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3], velocity: [f64; 3]) -> bool {
    let Some(block) = level.block(host, pos) else {
        return false;
    };
    if !is_movable_block(&block.id(host)) {
        return false;
    }
    let Some(state) = level.block_state(host, pos) else {
        return false;
    };
    let mut falling = Falling::default();
    falling.drop_item = false;
    let at = [pos[0] as f64 + 0.5, pos[1] as f64, pos[2] as f64 + 0.5];
    if !host.spawn_falling_block(level.dimension_id(), state, at, velocity, falling) {
        return false;
    }
    level.remove_block(host, pos, false);
    true
}

fn attract(host: &mut dyn ServerHost, projectile: &Projectile, radius: f64, strength: f64) {
    let at = projectile.position;
    for (entity, living) in fx::around(host, projectile.level, at, radius, Some(projectile.owner)) {
        if fx::is_companion(host, living) {
            continue;
        }
        let Some(position) = entity.position(host) else {
            continue;
        };
        let toward = fx::sub(at, [position[0], position[1] + 0.9, position[2]]);
        let distance = fx::length(toward);
        if distance > 0.35 && distance <= radius {
            let pull = fx::scale(fx::normalize(toward), (strength * (radius / (distance + 1.2))).min(1.15));
            let velocity = entity.velocity(host).unwrap_or_default();
            let next = fx::add(fx::scale(velocity, 0.6), [pull[0], pull[1] + 0.08, pull[2]]);
            fx::accelerate(host, entity, next);
        }
        if distance <= 3.6 && projectile.age % 5 == 0 {
            fx::hurt(host, entity, "indirect_magic", 10.0, Some(projectile.owner));
        }
    }
}

fn collapse(host: &mut dyn ServerHost, projectile: &mut Projectile) {
    visuals(host, projectile);
    let at = projectile.position;
    let level = projectile.level;
    let turn = f64::from(projectile.collapse) * 0.55;
    let ring = (3.2 - f64::from(projectile.collapse) * 0.08).max(0.6);
    for index in 0..4 {
        let angle = turn + f64::from(index) * std::f64::consts::FRAC_PI_2;
        let point = [at[0] + angle.cos() * ring, at[1], at[2] + angle.sin() * ring];
        fx::particles(host, level, "end_rod", point, [0.02; 3], 0.01, 1);
    }
    attract(host, projectile, 12.0, 0.55);
    if projectile.collapse % 3 == 0 {
        let origin = fx::block_of(at);
        let mut moved = 0;
        for by in sphere_offsets(3) {
            if moved < 4 && fx::random_unit() < 0.3 {
                let toward = fx::scale(fx::normalize(fx::scale([by[0] as f64, by[1] as f64, by[2] as f64], -1.0)), 0.65);
                if throw_block(host, level, offset(origin, by), [toward[0], toward[1] + 0.25, toward[2]]) {
                    moved += 1;
                }
            }
        }
    }
    projectile.collapse += 1;
    if projectile.collapse < 30 {
        return;
    }
    for (entity, living) in fx::around(host, level, at, 6.5, Some(projectile.owner)) {
        if !fx::is_companion(host, living) {
            fx::hurt(host, entity, "explosion", 40.0, Some(projectile.owner));
        }
    }
    fx::particles(host, level, "sonic_boom", at, [0.2; 3], 0.0, 2);
    fx::dust(host, level, 0x00B8FF, 1.8, at, 2.2, 60);
    fx::sound(host, level, at, "minecraft:entity.generic.explode", 2.5, 1.35);
    fx::sound(host, level, at, "minecraft:entity.warden.sonic_boom", 1.6, 1.25);
    projectile.done = true;
}

fn blast(host: &mut dyn ServerHost, projectile: &Projectile, radius: f64, falloff_rate: f64, base: f64, floor: f64) {
    let at = projectile.position;
    for (entity, living) in fx::around(host, projectile.level, at, radius, Some(projectile.owner)) {
        if fx::is_companion(host, living) {
            continue;
        }
        let Some(position) = entity.position(host) else {
            continue;
        };
        let away = fx::sub([position[0], position[1] + 0.5, position[2]], at);
        let distance = fx::length(away).max(0.4);
        if distance > radius {
            continue;
        }
        let falloff = 1.0 - (distance / radius) * falloff_rate;
        fx::hurt(host, entity, "explosion", (base * falloff).max(floor) as f32, Some(projectile.owner));
        let impulse = fx::scale(fx::normalize(away), 2.8 * falloff);
        fx::accelerate(host, entity, [impulse[0], (impulse[1] + 0.55).max(0.75), impulse[2]]);
    }
}

fn reversal_burst(host: &mut dyn ServerHost, projectile: &mut Projectile) {
    projectile.done = true;
    blast(host, projectile, 12.0, 0.65, 52.0, 18.0);
    let level = projectile.level;
    let at = projectile.position;
    let origin = fx::block_of(at);
    let mut flung = 0;
    for by in sphere_offsets(3) {
        if flung >= 28 {
            break;
        }
        let away = fx::normalize([by[0] as f64, by[1] as f64 + 0.01, by[2] as f64]);
        let launch = fx::scale(away, 1.15 + fx::random_unit() * 0.6);
        if throw_block(host, level, offset(origin, by), [launch[0], (launch[1] + 0.45).max(0.5), launch[2]]) {
            flung += 1;
        }
    }
    fx::particles(host, level, "explosion_emitter", at, [0.5; 3], 0.0, 2);
    fx::particles(host, level, "sonic_boom", at, [0.4; 3], 0.0, 3);
    fx::dust(host, level, 0xFF1E42, 1.9, at, 3.0, 85);
    fx::sound(host, level, at, "sandstorm:entity.megazord.shockwave", 2.4, 1.15);
    fx::sound(host, level, at, "minecraft:entity.generic.explode", 2.5, 0.85);
}

fn carve(host: &mut dyn ServerHost, level: LevelRef, at: [f64; 3], radius: i32) {
    let origin = fx::block_of(at);
    for by in sphere_offsets(radius) {
        let pos = offset(origin, by);
        let square = by[0] * by[0] + by[1] * by[1] + by[2] * by[2];
        if square >= radius * radius - 1 && fx::random_unit() < 0.2 {
            let out = fx::scale(fx::normalize([by[0] as f64, by[1] as f64 + 0.4, by[2] as f64]), 1.05);
            if throw_block(host, level, pos, out) {
                continue;
            }
        }
        if level.block(host, pos).is_some_and(|block| is_movable_block(&block.id(host))) {
            level.remove_block(host, pos, false);
        }
    }
}

fn void_step(host: &mut dyn ServerHost, projectile: &mut Projectile, impact: Option<Impact>) {
    let level = projectile.level;
    if let Some(block) = impact.and_then(|found| found.block) {
        if !level.block(host, block).is_some_and(|key| is_movable_block(&key.id(host))) {
            void_burst(host, projectile);
            return;
        }
    }
    let at = projectile.position;
    carve(host, level, at, 3);
    let direction = fx::normalize(projectile.velocity);
    for (entity, living) in fx::around(host, level, at, 6.0, Some(projectile.owner)) {
        if fx::is_companion(host, living) {
            continue;
        }
        let Some(position) = entity.position(host) else {
            continue;
        };
        if projectile.pierced.insert(entity.id()) {
            fx::hurt(host, entity, "indirect_magic", 95.0, Some(projectile.owner));
        }
        let away = fx::normalize(fx::sub([position[0], position[1] + 0.9, position[2]], at));
        let shear = fx::add(fx::scale(direction, 0.95), fx::scale(away, 0.75));
        fx::accelerate(host, entity, [shear[0], (shear[1] + 0.3).max(0.4), shear[2]]);
    }
    if projectile.age % 6 == 0 {
        fx::sound(host, level, at, "minecraft:block.amethyst_cluster.break", 1.3, 0.55);
    }
    if projectile.age >= 48 {
        void_burst(host, projectile);
    }
}

fn void_burst(host: &mut dyn ServerHost, projectile: &mut Projectile) {
    projectile.done = true;
    let level = projectile.level;
    let at = projectile.position;
    carve(host, level, at, 5);
    blast(host, projectile, 13.5, 0.55, 140.0, 55.0);
    fx::particles(host, level, "explosion_emitter", at, [0.4; 3], 0.0, 2);
    fx::particles(host, level, "sonic_boom", at, [0.6; 3], 0.0, 4);
    fx::dust(host, level, 0x9B30FF, 2.3, at, 3.2, 110);
    fx::particles(host, level, "witch", at, [2.5; 3], 0.15, 45);
    fx::sound(host, level, at, "sandstorm:entity.megazord.shockwave", 2.8, 0.85);
    fx::sound(host, level, at, "minecraft:entity.warden.sonic_boom", 2.4, 0.75);
}

#[cfg(test)]
mod item_sim_rules {
    use super::*;

    #[test]
    fn nuke_damage_follows_the_three_rings() {
        assert_eq!(nuke_damage(0.0), Some(1000.0));
        assert_eq!(nuke_damage(10.0), Some(500.0));
        assert_eq!(nuke_damage(18.0), Some(125.0));
        assert_eq!(nuke_damage(22.0), Some(50.0));
        assert_eq!(nuke_damage(23.0), None);
    }

    #[test]
    fn only_thrown_weapons_fall() {
        assert!(Kind::Dart.gravity() > 0.0);
        assert_eq!(Kind::Void.gravity(), 0.0);
    }

    #[test]
    fn carving_spares_bedrock_fluids_and_containers() {
        assert!(is_movable_block("minecraft:sand"));
        assert!(!is_movable_block("minecraft:bedrock"));
        assert!(!is_movable_block("minecraft:chest"));
        assert_eq!(sphere_offsets(1).count(), 7);
    }
}
