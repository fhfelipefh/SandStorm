use crate::entity_rules::{Species, apex_cooldown, apex_phase, bite_bounds, bite_launch, detection_range, prey_noise, turn_towards, wrap_degrees, yaw_towards};
use crate::entity_world::*;
use crate::sandworm_ai::{crowd_priority_score, shockwave_push};
use crate::sandworm_state::SandwormState;
use crate::event_seismic::in_safe_zone;
use crate::vec3::Vec3;
use mod_api::{EntityRef, LevelRef, MobRef, ServerHost, Text};
use std::collections::HashSet;
use std::sync::Mutex;

static BURROWED: Mutex<Option<HashSet<u32>>> = Mutex::new(None);
static ARMORED: Mutex<Option<HashSet<u32>>> = Mutex::new(None);

const SAFE_BLOCKS: [&str; 21] = [
    "minecraft:stone",
    "minecraft:sandstone",
    "minecraft:cut_sandstone",
    "minecraft:smooth_sandstone",
    "minecraft:chiseled_sandstone",
    "minecraft:red_sandstone",
    "minecraft:cut_red_sandstone",
    "minecraft:smooth_red_sandstone",
    "minecraft:chiseled_red_sandstone",
    "minecraft:cobblestone",
    "minecraft:granite",
    "minecraft:diorite",
    "minecraft:andesite",
    "sandstorm:sandstone_workbench",
    "sandstorm:sandstone_furnace",
    "sandstorm:sandstone_crate",
    "sandstorm:insulated_furnace",
    "sandstorm:steel_furnace",
    "sandstorm:seismic_dampener_paving",
    "minecraft:stone_bricks",
    "minecraft:mossy_stone_bricks",
];

pub fn is_seismic_safe_block(id: &str) -> bool {
    id.ends_with("_slab") || id.ends_with("_stairs") || SAFE_BLOCKS.contains(&id)
}

fn mark(set: &Mutex<Option<HashSet<u32>>>, id: u32, present: bool) {
    if let Ok(mut guard) = set.lock() {
        let entries = guard.get_or_insert_with(HashSet::new);
        if present {
            entries.insert(id);
        } else {
            entries.remove(&id);
        }
    }
}

fn marked(set: &Mutex<Option<HashSet<u32>>>, id: u32) -> bool {
    set.lock().ok().is_some_and(|guard| guard.as_ref().is_some_and(|entries| entries.contains(&id)))
}

pub fn is_burrowed(id: u32) -> bool {
    marked(&BURROWED, id)
}

pub fn is_armored(id: u32) -> bool {
    marked(&ARMORED, id)
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WormBody {
    pub scale: f64,
    pub health: f32,
    pub attack: f64,
    pub speed: f64,
    pub armor: f64,
}

const fn body(scale: f64, health: f32, attack: f64, speed: f64, armor: f64) -> WormBody {
    WormBody { scale, health, attack, speed, armor }
}

pub fn worm_body(size: i64) -> WormBody {
    match size {
        1 => body(0.6, 180.0, 11.0, 0.36, 8.0),
        3 => body(1.5, 450.0, 27.0, 0.29, 16.0),
        4 => body(2.0, 600.0, 36.0, 0.26, 20.0),
        _ => body(1.0, 300.0, 18.0, 0.32, 12.0),
    }
}

pub fn tagged_size(tags: &[String], apex: bool) -> i64 {
    if apex {
        return 4;
    }
    tags.iter()
        .find_map(|tag| tag.strip_prefix("sandstorm.worm_size:"))
        .and_then(|size| size.parse::<i64>().ok())
        .map_or(2, |size| size.clamp(1, 4))
}

fn grow(host: &mut dyn ServerHost, species: Species, entity: EntityRef, memory: &mut Memory) {
    let size = tagged_size(&entity.tags(host).unwrap_or_default(), species == Species::ApexSandworm);
    memory.set("size", size);
    let worm = worm_body(size);
    let Some(living) = host.living(entity) else { return };
    for (attribute, value) in [
        ("minecraft:scale", worm.scale),
        ("minecraft:max_health", f64::from(worm.health)),
        ("minecraft:attack_damage", worm.attack),
        ("minecraft:movement_speed", worm.speed),
        ("minecraft:armor", worm.armor),
    ] {
        living.set_attribute_base(host, attribute, value);
    }
    living.set_health(host, worm.health);
}

fn is_worm(kind: &str) -> bool {
    matches!(Species::from_id(kind), Some(Species::Sandworm | Species::ApexSandworm))
}

struct Worm {
    entity: EntityRef,
    mob: MobRef,
    level: LevelRef,
    pos: Vec3,
    scale: f64,
    attack: f64,
}

fn is_prey(host: &dyn ServerHost, worm: &Worm, prey: &Nearby) -> Option<f64> {
    if is_worm(&prey.kind) || Species::from_id(&prey.kind) == Some(Species::ScrapSentinel) || untouchable(host, prey.entity) {
        return None;
    }
    if in_safe_zone(prey.pos.x.floor() as i32, prey.pos.z.floor() as i32) {
        return None;
    }
    let riding = prey.entity.vehicle(host).is_some();
    if !riding && prey.entity.on_ground(host) != Some(true) {
        return None;
    }
    let feet = [prey.pos.x.floor() as i32, prey.pos.y.floor() as i32, prey.pos.z.floor() as i32];
    if crate::gap_zones::shielded(&worm.level.dimension_id(), feet) {
        return None;
    }
    let below = [feet[0], (prey.pos.y - 0.1).floor() as i32, feet[2]];
    if is_seismic_safe_block(&block_id(host, worm.level, below)) || is_seismic_safe_block(&block_id(host, worm.level, feet)) {
        return None;
    }
    let is_player = prey.kind == "minecraft:player";
    let motion = velocity(host, prey.entity);
    let threshold = if is_player { 0.001 } else { 0.002 };
    let moving = motion.x * motion.x + motion.z * motion.z > threshold;
    let sprinting = prey.entity.is_sprinting(host) == Some(true);
    let sneaking = prey.entity.is_shift_key_down(host) == Some(true);
    let range = detection_range(sprinting, riding, sneaking, moving, is_player, 0.0);
    let distance = prey.pos.distance_to(worm.pos);
    if distance > range {
        return None;
    }
    let hurt = prey.entity.hurt_time(host).unwrap_or(0) > 0;
    Some(prey_noise(sprinting, riding, sneaking, moving, is_player, 0.0, hurt))
}

fn choose_target(host: &mut dyn ServerHost, worm: &Worm) {
    let candidates = living_in(host, worm.level, around(worm.pos, 64.0, 24.0, 64.0), worm.entity);
    let prey: Vec<(Nearby, f64)> = candidates
        .into_iter()
        .filter_map(|candidate| is_prey(host, worm, &candidate).map(|noise| (candidate, noise)))
        .collect();
    let score = |index: usize| {
        let origin = prey[index].0.pos;
        let cluster: Vec<f64> = prey.iter().filter(|(other, _)| other.pos.distance_to(origin) <= 16.0).map(|(_, noise)| *noise).collect();
        let distance = origin.distance_to(worm.pos);
        crowd_priority_score(cluster.iter().sum(), cluster.len() as i32, distance * distance)
    };
    let best = (0..prey.len()).map(|index| (index, score(index))).max_by(|a, b| a.1.total_cmp(&b.1));
    let current = worm.mob.target(host);
    let current_score = current
        .and_then(|target| prey.iter().position(|(entry, _)| entry.entity.id() == target.entity().id()))
        .map(score);
    if let Some((index, best_score)) = best {
        if current.is_none() || current_score.is_none_or(|value| best_score > value + 800.0) {
            worm.mob.set_target(host, Some(prey[index].0.living));
        }
    }
}

fn keeps_target(host: &dyn ServerHost, worm: &Worm) -> Option<(EntityRef, Vec3)> {
    let target = worm.mob.target(host)?;
    let entity = target.entity();
    let pos = position(host, entity)?;
    if target.health(host).unwrap_or(0.0) <= 0.0 || untouchable(host, entity) || pos.distance_to(worm.pos) > 80.0 {
        return None;
    }
    let feet = [pos.x.floor() as i32, pos.y.floor() as i32, pos.z.floor() as i32];
    if in_safe_zone(feet[0], feet[2]) || crate::gap_zones::shielded(&worm.level.dimension_id(), feet) {
        return None;
    }
    Some((entity, pos))
}

fn face(host: &mut dyn ServerHost, worm: &Worm, yaw: f32) {
    worm.entity.set_rotation(host, yaw, 0.0);
    worm.entity.set_head_yaw(host, yaw);
    let _ = worm.entity.set_body_yaw(host, yaw);
}

fn hold_still(host: &mut dyn ServerHost, worm: &Worm) {
    worm.mob.stop(host);
    let fall = velocity(host, worm.entity).y.min(0.0);
    worm.entity.set_velocity(host, [0.0, fall, 0.0]);
}

fn submerge(host: &mut dyn ServerHost, worm: &Worm, memory: &mut Memory) {
    memory.set("state", SandwormState::Submerging.ordinal().into());
    memory.set("submerge", 35);
    sound(host, worm.level, "sandstorm:entity.sandworm.rumble", worm.pos, 1.5, 0.75);
    sand_burst(host, worm.level, Vec3::new(worm.pos.x, worm.pos.y + 0.5, worm.pos.z), Vec3::new(1.5, 0.8, 1.5), 0.15, 50);
}

fn shockwave(host: &mut dyn ServerHost, worm: &Worm) {
    let scale = worm.scale;
    let pitch = (0.85 / scale).max(0.4) as f32;
    sound(host, worm.level, "sandstorm:entity.sandworm.emerge", worm.pos, 2.0, pitch);
    let spread = Vec3::new(3.5 * scale, 2.0 * scale, 3.5 * scale);
    sand_burst(host, worm.level, Vec3::new(worm.pos.x, worm.pos.y + 0.5, worm.pos.z), spread, 0.45, (140.0 * scale) as i32);
    particles(host, worm.level, "minecraft:gust_emitter_large", worm.pos, Vec3::ZERO, 0.0, 2);
    particles(host, worm.level, "minecraft:explosion", worm.pos, Vec3::new(1.5 * scale, 0.5, 1.5 * scale), 0.0, (4.0 * scale) as i32);
    let Some([min, max]) = worm.entity.bounding_box(host) else { return };
    let bounds = crate::vec3::Aabb::new(min[0], min[1], min[2], max[0], max[1], max[2]).inflate(6.0 * scale, 3.0 * scale, 6.0 * scale);
    for victim in living_in(host, worm.level, bounds, worm.entity) {
        if is_worm(&victim.kind) || untouchable(host, victim.entity) {
            continue;
        }
        hurt(host, victim.entity, "minecraft:mob_attack", (12.0 * scale) as f32, Some(worm.entity));
        let push = shockwave_push(worm.pos, victim.pos).scale(scale);
        victim.entity.set_velocity(host, [push.x, 0.55 * scale.min(1.4), push.z]);
    }
}

fn bite_impact(host: &mut dyn ServerHost, worm: &Worm, center: Vec3, yaw: f32) {
    let scale = worm.scale;
    sound(host, worm.level, "sandstorm:entity.sandworm.attack", center, 2.2, (0.8 / scale).max(0.4) as f32);
    sand_burst(host, worm.level, Vec3::new(center.x, center.y + 0.5, center.z), Vec3::new(2.2 * scale, 1.2 * scale, 2.2 * scale), 0.35, (90.0 * scale) as i32);
    particles(host, worm.level, "minecraft:gust_emitter_large", center, Vec3::ZERO, 0.0, 2);
    particles(host, worm.level, "minecraft:explosion", center, Vec3::new(scale, 0.5, scale), 0.0, (3.0 * scale) as i32);
    let damage = (worm.attack + 8.0 * scale) as f32;
    for victim in living_in(host, worm.level, bite_bounds(center, scale), worm.entity) {
        if is_worm(&victim.kind) || untouchable(host, victim.entity) {
            continue;
        }
        if in_safe_zone(victim.pos.x.floor() as i32, victim.pos.z.floor() as i32) {
            continue;
        }
        hurt(host, victim.entity, "minecraft:mob_attack", damage, Some(worm.entity));
        effect(host, victim.entity, "minecraft:slowness", 80, 2);
        let heavy = victim.kind != "minecraft:player" && (victim.living.max_health(host).unwrap_or(0.0) >= 80.0 || victim.kind.contains("iron_golem"));
        let launch = bite_launch(center, victim.pos, heavy, scale, yaw);
        victim.entity.set_velocity(host, array(launch));
    }
}

fn body_push(host: &mut dyn ServerHost, worm: &Worm) {
    let scale = worm.scale;
    let Some([min, max]) = worm.entity.bounding_box(host) else { return };
    let bounds = crate::vec3::Aabb::new(min[0], min[1], min[2], max[0], max[1], max[2]).inflate(1.5 * scale, 0.5 * scale, 1.5 * scale);
    for victim in living_in(host, worm.level, bounds, worm.entity) {
        if is_worm(&victim.kind) || matches!(Species::from_id(&victim.kind), Some(Species::SeismicScorpion)) || untouchable(host, victim.entity) {
            continue;
        }
        let dx = victim.pos.x - worm.pos.x;
        let dz = victim.pos.z - worm.pos.z;
        let distance = (dx * dx + dz * dz).sqrt();
        let direction = if distance < 0.05 { Vec3::new(1.0, 0.35, 0.0) } else { Vec3::new(dx / distance, 0.35, dz / distance) }.normalize();
        victim.entity.set_velocity(host, [direction.x * 1.6 * scale, 0.45 * scale.min(1.4), direction.z * 1.6 * scale]);
        hurt(host, victim.entity, "minecraft:mob_attack", (6.0 * scale) as f32, Some(worm.entity));
    }
}

fn boss_bar_key(entity: EntityRef, host: &mut dyn ServerHost) -> String {
    format!("sandstorm:boss_{:x}", entity.uuid(host).unwrap_or(u128::from(entity.id())))
}

pub fn update_boss_bar(host: &mut dyn ServerHost, entity: EntityRef, level: LevelRef, pos: Vec3, name: &str, max: f32) {
    let Some(living) = host.living(entity) else { return };
    let health = living.health(host).unwrap_or(0.0);
    if health <= 0.0 {
        remove_boss_bar(host, entity);
        return;
    }
    let key = boss_bar_key(entity, host);
    let bar = match host.boss_bar(&key) {
        Some(bar) => Some(bar),
        None => host.create_boss_bar(&key, Text::translate(name.to_string(), Vec::new())).ok().flatten(),
    };
    let Some(bar) = bar else { return };
    bar.set_max(host, max as i32);
    bar.set_value(host, health.ceil() as i32);
    for candidate in living_in(host, level, around(pos, 64.0, 48.0, 64.0), entity) {
        if let Some(player) = player_of(host, candidate.entity) {
            bar.add_player(host, player);
        }
    }
}

pub fn remove_boss_bar(host: &mut dyn ServerHost, entity: EntityRef) {
    let key = boss_bar_key(entity, host);
    if let Some(bar) = host.boss_bar(&key) {
        bar.remove(host);
    }
}

fn stunned(host: &mut dyn ServerHost, entity: EntityRef) -> bool {
    let Some(living) = host.living(entity) else { return false };
    let amplifier = |id: &str| host.effect_key(id).and_then(|key| living.effect(host, key)).map(|effect| effect.amplifier);
    let slowness = amplifier("minecraft:slowness");
    let weakness = amplifier("minecraft:weakness");
    slowness.is_some_and(|level| level >= 4) && weakness.is_some_and(|level| level >= 2)
}

fn apex_ability(host: &mut dyn ServerHost, worm: &Worm, memory: &mut Memory) {
    let health = host.living(worm.entity).and_then(|living| living.health(host)).unwrap_or(600.0);
    let phase = apex_phase(health, 600.0);
    mark(&ARMORED, worm.entity.id(), phase == 2);
    if memory.int("tick") % 10 == 0 {
        update_boss_bar(host, worm.entity, worm.level, worm.pos, "entity.sandstorm.apex_sandworm", 600.0);
    }
    if memory.countdown("ability") > 0 {
        return;
    }
    memory.set("ability", apex_cooldown(phase).into());
    let radius = match phase {
        3 => 24.0,
        2 => 16.0,
        _ => 12.0,
    };
    let (particle, noise, count) = match phase {
        3 => ("minecraft:explosion_emitter", "minecraft:entity.generic.explode", 3),
        2 => ("minecraft:flame", "minecraft:block.lava.extinguish", 40),
        _ => ("minecraft:sonic_boom", "minecraft:entity.warden.sonic_boom", 2),
    };
    particles(host, worm.level, particle, Vec3::new(worm.pos.x, worm.pos.y + 1.5, worm.pos.z), Vec3::new(1.0, 0.8, 1.0), 0.0, count);
    sound(host, worm.level, noise, worm.pos, 2.0, 0.8);
    for victim in living_in(host, worm.level, around(worm.pos, radius, radius, radius), worm.entity) {
        match phase {
            3 => {
                let pull = worm.pos.subtract(victim.pos).normalize().scale(0.85);
                if !untouchable(host, victim.entity) {
                    victim.entity.push(host, array(pull));
                    effect(host, victim.entity, "minecraft:slowness", 60, 2);
                }
            }
            2 => {
                hurt(host, victim.entity, "minecraft:mob_attack", 14.0, Some(worm.entity));
                let push = victim.pos.subtract(worm.pos).normalize().scale(1.2);
                if !untouchable(host, victim.entity) {
                    victim.entity.push(host, [push.x, 0.4, push.z]);
                }
            }
            _ => hurt(host, victim.entity, "minecraft:mob_attack", 18.0, Some(worm.entity)),
        }
    }
}

pub fn tick(host: &mut dyn ServerHost, species: Species, entity: EntityRef, mob: MobRef, level: LevelRef, memory: &mut Memory) {
    let Some(pos) = position(host, entity) else { return };
    if !memory.has("size") {
        grow(host, species, entity, memory);
    }
    let size = worm_body(memory.int("size"));
    let worm = Worm { entity, mob, level, pos, scale: size.scale, attack: size.attack };
    let tick = memory.int("tick");
    if !memory.has("state") {
        memory.set("state", SandwormState::SurfacedAssault.ordinal().into());
        memory.set("surface", 140);
    }
    let staggered = stunned(host, entity);
    if staggered && !memory.flag("staggered") {
        surface_and_stagger(memory, 140);
    }
    memory.set_flag("staggered", staggered);
    if tick % 20 == 0 {
        choose_target(host, &worm);
    }
    let bite = memory.countdown("bite");
    if bite == 8 {
        let yaw = entity.rotation(host).map(|rotation| rotation[0]).unwrap_or(0.0);
        let center = memory.point("strike").unwrap_or(pos);
        bite_impact(host, &worm, center, yaw);
    }
    let target = keeps_target(host, &worm);
    if target.is_none() && mob.target(host).is_some() {
        mob.set_target(host, None);
    }
    let mut state = SandwormState::from_ordinal(memory.int("state") as i32);
    match (target, state) {
        (None, SandwormState::Burrowed) => state = SandwormState::SurfacedAssault,
        (Some((_, at)), SandwormState::SurfacedAssault) if at.distance_to(pos) > 20.0 => {
            submerge(host, &worm, memory);
            state = SandwormState::Submerging;
        }
        _ => {}
    }
    match state {
        SandwormState::Submerging => {
            memory.countdown("submerge");
            if memory.int("submerge") <= 0 {
                state = SandwormState::Burrowed;
            }
        }
        SandwormState::Burrowed => {
            if let Some((_, at)) = target {
                if at.distance_to(pos) <= 14.0 {
                    state = SandwormState::Breaching;
                    memory.set("breach", 35);
                    hold_still(host, &worm);
                    face(host, &worm, yaw_towards(pos, at));
                    shockwave(host, &worm);
                } else {
                    if tick % 10 == 0 {
                        mob.move_to(host, array(at), 1.4);
                    }
                    if tick % 3 == 0 {
                        sand_burst(host, level, Vec3::new(pos.x, pos.y + 0.3, pos.z), Vec3::new(2.0, 0.4, 2.0), 0.1, 12);
                        particles(host, level, "minecraft:poof", pos, Vec3::new(0.5, 0.2, 0.5), 0.02, 2);
                    }
                    if tick % 50 == 0 {
                        sound(host, level, "sandstorm:entity.sandworm.rumble", pos, 1.4, 0.7);
                    }
                }
            }
        }
        SandwormState::Breaching => {
            hold_still(host, &worm);
            if let Some((_, at)) = target {
                face(host, &worm, yaw_towards(pos, at));
            }
            memory.countdown("breach");
            if memory.int("breach") <= 0 {
                state = SandwormState::SurfacedAssault;
                memory.set("surface", 140);
            }
        }
        SandwormState::SurfacedAssault => {
            if let Some((victim, at)) = target.filter(|(_, at)| at.distance_to(pos) <= 20.0) {
                hold_still(host, &worm);
                let current = entity.rotation(host).map(|rotation| rotation[0]).unwrap_or(0.0);
                memory.countdown("attack");
                if memory.int("bite") > 0 {
                    let strike = memory.point("strike").unwrap_or(at);
                    face(host, &worm, yaw_towards(pos, strike));
                } else {
                    let wanted = yaw_towards(pos, at);
                    face(host, &worm, turn_towards(current, wanted, 3.5));
                    if wrap_degrees(wanted - current).abs() <= 25.0 && memory.int("attack") <= 0 {
                        memory.set("bite", 28);
                        memory.set_point("strike", position(host, victim).unwrap_or(at));
                        memory.set("attack", 40);
                        sound(host, level, "sandstorm:entity.sandworm.rumble", pos, 1.8, 0.85);
                    }
                }
                memory.countdown("surface");
                if memory.int("surface") <= 0 {
                    submerge(host, &worm, memory);
                    state = SandwormState::Submerging;
                }
            }
        }
    }
    memory.set("state", state.ordinal().into());
    mark(&BURROWED, entity.id(), state == SandwormState::Burrowed);
    if tick % 2 == 0 {
        body_push(host, &worm);
    }
    if species == Species::ApexSandworm {
        apex_ability(host, &worm, memory);
    }
}

pub fn surface_and_stagger(memory: &mut Memory, ticks: i64) {
    memory.set("state", SandwormState::SurfacedAssault.ordinal().into());
    memory.set("surface", ticks);
    memory.set("breach", 0);
    memory.set("submerge", 0);
}

#[cfg(test)]
mod entity_sandworm_rules {
    use super::*;

    #[test]
    fn stone_and_shaped_blocks_hide_the_footsteps() {
        assert!(is_seismic_safe_block("minecraft:sandstone"));
        assert!(is_seismic_safe_block("minecraft:oak_slab"));
        assert!(is_seismic_safe_block("minecraft:brick_stairs"));
        assert!(!is_seismic_safe_block("minecraft:sand"));
    }

    #[test]
    fn worm_size_follows_the_spawn_tag() {
        let tags = ["sandstorm.worm_size:3".to_string()];
        assert_eq!(tagged_size(&tags, false), 3);
        assert_eq!(tagged_size(&[], false), 2);
        assert_eq!(tagged_size(&tags, true), 4);
        assert_eq!(worm_body(3).health, 450.0);
        assert_eq!(worm_body(1).scale, 0.6);
    }

    #[test]
    fn stagger_forces_the_worm_to_the_surface() {
        let mut memory = Memory::default();
        memory.set("state", SandwormState::Burrowed.ordinal().into());
        surface_and_stagger(&mut memory, 140);
        assert!(SandwormState::from_ordinal(memory.int("state") as i32).is_surfaced());
        assert_eq!(memory.int("surface"), 140);
    }
}
