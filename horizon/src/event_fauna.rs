use crate::event_seismic::in_safe_zone;
use crate::event_world::{
    block_id, block_pos, center, chance, distance_sq, is_air, is_sandstorm_world, is_solid, kind_of,
    offset, rng, set_block, top_y, OVERWORLD,
};
use crate::wfc::SplitMix;
use mod_api::{ClipBlock, ClipFluid, EntityRef, LevelRef, PlayerRef, ServerHost, SoundSource, SpawnReason};
use std::sync::Mutex;

const ALLOWED_TAG: &str = "sandstorm.allowed";
const ARTIFICIAL: [&str; 8] = [
    "sandstorm:derelict_automaton",
    "sandstorm:cyber_hound",
    "sandstorm:cyber_mole",
    "sandstorm:cyber_steed",
    "sandstorm:laborer_unit",
    "sandstorm:scout_drone",
    "sandstorm:crawler_drone",
    "sandstorm:scrap_sentinel",
];
const NEST: &str = "sandstorm:vulture_nest";

struct Ambush {
    victim: EntityRef,
    strike: [i32; 3],
    remaining: i32,
}

#[derive(Default)]
struct Fauna {
    ticks: u64,
    cooldown: i32,
    ambush: Option<Ambush>,
    nests: Vec<[i32; 3]>,
}

static FAUNA: Mutex<Option<Fauna>> = Mutex::new(None);

fn with_fauna<T>(run: impl FnOnce(&mut Fauna) -> T) -> Option<T> {
    let mut fauna = FAUNA.lock().ok()?;
    Some(run(fauna.get_or_insert_with(Fauna::default)))
}

pub fn reset() {
    with_fauna(|fauna| *fauna = Fauna::default());
}

pub fn is_artificial(kind: &str) -> bool {
    ARTIFICIAL.contains(&kind)
}

pub fn artificial_mob(roll: i32, underground: bool) -> &'static str {
    if underground {
        match roll {
            ..3 => "sandstorm:cyber_mole",
            3..35 => "sandstorm:derelict_automaton",
            35..65 => "sandstorm:laborer_unit",
            65..85 => "sandstorm:cyber_hound",
            85..95 => "sandstorm:crawler_drone",
            _ => "sandstorm:scrap_sentinel",
        }
    } else {
        match roll {
            ..30 => "sandstorm:derelict_automaton",
            30..55 => "sandstorm:laborer_unit",
            55..70 => "sandstorm:cyber_steed",
            70..85 => "sandstorm:cyber_hound",
            85..91 => "sandstorm:crawler_drone",
            91..96 => "sandstorm:scrap_sentinel",
            _ => "sandstorm:scout_drone",
        }
    }
}

pub fn spawnable_ground(id: &str) -> bool {
    matches!(
        id,
        "minecraft:sand"
            | "minecraft:red_sand"
            | "minecraft:sandstone"
            | "minecraft:red_sandstone"
            | "minecraft:suspicious_sand"
            | "minecraft:terracotta"
    )
}

pub fn subterranean_ground(id: &str) -> bool {
    spawnable_ground(id)
        || matches!(
            id,
            "minecraft:stone"
                | "minecraft:deepslate"
                | "minecraft:tuff"
                | "minecraft:granite"
                | "minecraft:diorite"
                | "minecraft:andesite"
                | "minecraft:smooth_sandstone"
                | "minecraft:dirt"
                | "minecraft:gravel"
        )
}

fn desert(host: &dyn ServerHost, level: LevelRef, pos: [i32; 3]) -> bool {
    matches!(
        level.biome_at(host, pos).as_deref(),
        Some("minecraft:desert" | "minecraft:sulfur_caves")
    )
}

fn nearby(host: &dyn ServerHost, level: LevelRef, at: [f64; 3], radius: f64) -> Vec<EntityRef> {
    let min = [at[0] - radius, at[1] - radius, at[2] - radius];
    let max = [at[0] + radius, at[1] + radius, at[2] + radius];
    level.entities_in(host, min, max).unwrap_or_default()
}

fn facing(host: &dyn ServerHost, entity: EntityRef, target: [f64; 3]) -> Option<f64> {
    let eye = entity.eye_position(host)?;
    let look = entity.view_vector(host)?;
    let delta = [target[0] - eye[0], target[1] - eye[1], target[2] - eye[2]];
    let length = delta.iter().map(|d| d * d).sum::<f64>().sqrt();
    (length > 1e-6).then(|| (look[0] * delta[0] + look[1] * delta[1] + look[2] * delta[2]) / length)
}

fn unobstructed(host: &dyn ServerHost, level: LevelRef, from: [f64; 3], to: [f64; 3]) -> bool {
    level
        .clip(host, from, to, ClipBlock::Visual, ClipFluid::None)
        .is_some_and(|hit| hit.miss)
}

fn visible_to_anyone(host: &dyn ServerHost, level: LevelRef, pos: [i32; 3]) -> bool {
    let target = [f64::from(pos[0]) + 0.5, f64::from(pos[1]) + 1.0, f64::from(pos[2]) + 0.5];
    level.online_players(host).unwrap_or_default().into_iter().any(|player| {
        let entity = player.entity();
        if player.is_spectator(host).unwrap_or(false) {
            return false;
        }
        let Some(at) = entity.position(host) else { return false };
        let distance = distance_sq(at, target);
        if distance < 256.0 {
            return true;
        }
        distance <= 6400.0
            && facing(host, entity, target).is_some_and(|dot| dot > 0.25)
            && entity.eye_position(host).is_some_and(|eye| unobstructed(host, level, eye, target))
    })
}

fn underground_spot(host: &dyn ServerHost, level: LevelRef, x: i32, z: i32, start: i32) -> Option<[i32; 3]> {
    let lowest = (-60).max(start - 32);
    let highest = 315.min(start + 8);
    ((lowest + 1)..=highest).rev().map(|y| [x, y, z]).find(|pos| {
        is_air(host, level, *pos)
            && is_air(host, level, offset(*pos, 0, 1, 0))
            && block_id(host, level, offset(*pos, 0, -1, 0)).is_some_and(|id| subterranean_ground(&id))
    })
}

fn spawn_near(host: &mut dyn ServerHost, level: LevelRef, player: PlayerRef) {
    let entity = player.entity();
    let Some(at) = entity.position(host) else { return };
    if crate::gap_zones::quiet(OVERWORLD, block_pos(at)) {
        return;
    }
    let crowd = nearby(host, level, at, 64.0)
        .into_iter()
        .filter(|other| kind_of(host, *other).is_some_and(|kind| is_artificial(&kind)))
        .count();
    if crowd >= 10 {
        return;
    }
    let yaw = f64::from(entity.rotation(host).map_or(0.0, |rotation| rotation[0]));
    let mut random = rng(13);
    let player_y = block_pos(at)[1];
    for _ in 0..12 {
        let distance = 24.0 + f64::from(random.next_int(3200)) / 100.0;
        let spread = f64::from(random.next_int(1000)) / 1000.0 - 0.5;
        let angle = (yaw + 180.0).to_radians() + spread * std::f64::consts::PI * 1.5;
        let x = (at[0] + angle.cos() * distance).floor() as i32;
        let z = (at[2] + angle.sin() * distance).floor() as i32;
        if x * x + z * z < 256 {
            continue;
        }
        let Some(surface) = top_y(host, OVERWORLD, x, z) else { continue };
        let underground = player_y < surface - 8;
        let deep_roll = random.next_int(10) == 0;
        let target = if underground {
            let Some(pos) = underground_spot(host, level, x, z, player_y) else { continue };
            pos
        } else if deep_roll {
            underground_spot(host, level, x, z, surface).unwrap_or([x, surface, z])
        } else {
            [x, surface, z]
        };
        let Some(ground) = block_id(host, level, offset(target, 0, -1, 0)) else { continue };
        let valid = if underground || target[1] < surface - 4 {
            subterranean_ground(&ground)
        } else {
            spawnable_ground(&ground)
        };
        if !valid
            || crate::spaceship::protected([f64::from(x) + 0.5, f64::from(target[1]), f64::from(z) + 0.5])
            || crate::gap_zones::quiet(OVERWORLD, target)
            || crate::gap_zones::warded(OVERWORLD, target, true)
            || !is_air(host, level, target)
            || !is_air(host, level, offset(target, 0, 1, 0))
            || !desert(host, level, target)
            || visible_to_anyone(host, level, target)
        {
            continue;
        }
        let kind = artificial_mob(random.next_int(100), underground);
        let spot = [f64::from(x) + 0.5, f64::from(target[1]), f64::from(z) + 0.5];
        if let Some(mob) = level.spawn_mob(host, kind, spot, SpawnReason::Natural) {
            mob.add_tag(host, ALLOWED_TAG);
            break;
        }
    }
}

fn nest_near(host: &mut dyn ServerHost, level: LevelRef, player: PlayerRef) {
    let Some(at) = player.entity().position(host) else { return };
    let here = block_pos(at);
    if crate::gap_zones::quiet(OVERWORLD, here) {
        return;
    }
    let mut random = rng(17);
    for _ in 0..8 {
        let x = here[0] + random.next_int(65) - 32;
        let z = here[2] + random.next_int(65) - 32;
        let Some(surface) = top_y(host, OVERWORLD, x, z) else { continue };
        if surface < 72 {
            continue;
        }
        let nest = [x, surface, z];
        let ground = offset(nest, 0, -1, 0);
        if crate::gap_zones::warded(OVERWORLD, nest, false)
            || crate::spaceship::protected([f64::from(x) + 0.5, f64::from(surface), f64::from(z) + 0.5])
            || !is_air(host, level, nest)
            || !level.can_see_sky(host, nest).unwrap_or(false)
            || !is_solid(host, level, ground)
            || block_id(host, level, ground).as_deref() == Some(NEST)
            || !desert(host, level, nest)
        {
            continue;
        }
        let crowded = with_fauna(|fauna| {
            fauna.nests.iter().any(|other| {
                distance_sq(center(*other), center(nest)) <= 36.0 * 36.0
            })
        })
        .unwrap_or(true);
        if crowded || !set_block(host, level, nest, NEST) {
            continue;
        }
        with_fauna(|fauna| fauna.nests.push(nest));
        if chance(&mut random, 0.40) {
            let spot = [f64::from(x) + 0.5, f64::from(surface) + 1.0, f64::from(z) + 0.5];
            if let Some(vulture) = level.spawn_mob(host, "sandstorm:scavenger_vulture", spot, SpawnReason::Event) {
                vulture.add_tag(host, ALLOWED_TAG);
            }
        }
        break;
    }
}

fn cleanup(host: &mut dyn ServerHost, level: LevelRef) {
    let players: Vec<[f64; 3]> = level
        .online_players(host)
        .unwrap_or_default()
        .into_iter()
        .filter_map(|player| player.entity().position(host))
        .collect();
    if players.is_empty() {
        return;
    }
    for entity in level.all_entities(host).unwrap_or_default() {
        if !kind_of(host, entity).is_some_and(|kind| is_artificial(&kind)) {
            continue;
        }
        let Some(at) = entity.position(host) else { continue };
        let kept = entity.custom_name(host).is_ok_and(|name| name.is_some())
            || host.mob(entity).and_then(|mob| mob.persistence_required(host)).unwrap_or(false)
            || host.living(entity).and_then(|living| living.is_tamed(host)).unwrap_or(false);
        if !kept && players.iter().all(|player| distance_sq(*player, at) > 65536.0) {
            entity.discard(host);
        }
    }
}

fn mark_ambush(host: &mut dyn ServerHost, level: LevelRef, player: PlayerRef, random: &mut SplitMix) -> bool {
    let entity = player.entity();
    if player.is_spectator(host).unwrap_or(false) || !entity.is_alive(host).unwrap_or(false) {
        return false;
    }
    let Some(at) = entity.position(host) else { return false };
    let here = block_pos(at);
    if in_safe_zone(here[0], here[2]) || crate::gap_zones::quiet(OVERWORLD, here) {
        return false;
    }
    for mob in nearby(host, level, at, 48.0) {
        if !kind_of(host, mob).is_some_and(|kind| is_artificial(&kind)) || !mob.is_alive(host).unwrap_or(false) {
            continue;
        }
        let (Some(there), Some(head)) = (mob.position(host), mob.eye_position(host)) else { continue };
        let distance = distance_sq(at, there);
        if !(256.0..=2025.0).contains(&distance)
            || !facing(host, entity, head).is_some_and(|dot| dot > 0.2)
            || !entity.eye_position(host).is_some_and(|eye| unobstructed(host, level, eye, head))
        {
            continue;
        }
        if crate::spaceship::protected(there) {
            continue;
        }
        let strike = block_pos(there);
        if !block_id(host, level, offset(strike, 0, -1, 0)).is_some_and(|id| spawnable_ground(&id)) {
            continue;
        }
        let worm_near = nearby(host, level, there, 48.0)
            .into_iter()
            .any(|other| kind_of(host, other).as_deref() == Some("sandstorm:sandworm"));
        if worm_near || random.next_int(15) != 0 {
            continue;
        }
        level.play_sound(host, "sandstorm:entity.sandworm.rumble", there, SoundSource::Hostile, 1.8, 0.75);
        host.commands().run_command(&format!(
            "execute in {OVERWORLD} run particle minecraft:block{{block_state:\"minecraft:sand\"}} {} {} {} 1.2 0.4 1.2 0.2 45",
            there[0],
            there[1] + 0.3,
            there[2]
        ));
        if let Some(body) = host.mob(mob) {
            body.stop(host);
        }
        mob.set_velocity(host, [0.0, 0.0, 0.0]);
        with_fauna(|fauna| {
            fauna.ambush = Some(Ambush { victim: mob, strike, remaining: 25 });
            fauna.cooldown = 1200;
        });
        return true;
    }
    false
}

fn strike(host: &mut dyn ServerHost, level: LevelRef, ambush: Ambush) {
    let pos = ambush.strike;
    if !level.is_loaded(host, pos) || crate::gap_zones::warded(OVERWORLD, pos, false) {
        return;
    }
    let at = [f64::from(pos[0]) + 0.5, f64::from(pos[1]), f64::from(pos[2]) + 0.5];
    let Some(worm) = level.spawn_mob(host, "sandstorm:sandworm", at, SpawnReason::Triggered) else { return };
    worm.add_tag(host, "sandstorm.worm_size:2");
    let victim = ambush.victim;
    if !victim.is_alive(host).unwrap_or(false) {
        return;
    }
    let target = host.living(victim);
    if let Some(mob) = host.mob(worm) {
        mob.set_target(host, target);
    }
    let Some(there) = victim.position(host) else { return };
    victim.hurt(host, "minecraft:mob_attack", 65.0, Some(worm), Some(worm));
    level.play_sound(host, "minecraft:entity.generic.eat", at, SoundSource::Hostile, 1.8, 0.6);
    level.play_sound(host, "minecraft:block.anvil.land", at, SoundSource::Hostile, 1.0, 0.5);
    let scrap = 2 + rng(19).next_int(3) as u32;
    let key = mod_api::Identifier::parse("sandstorm:scrap_metal").ok().and_then(|id| host.item_key(&id));
    if let Some(stack) = key.and_then(|key| mod_api::ItemStack::new(key, scrap)) {
        let _ = level.spawn_item(host, there[0], there[1] + 0.5, there[2], stack, 10);
    }
}

pub fn tick(host: &mut dyn ServerHost) {
    if !is_sandstorm_world(host) {
        return;
    }
    let Some(level) = host.level(OVERWORLD) else { return };
    let Some((ticks, due, may_ambush)) = with_fauna(|fauna| {
        fauna.ticks += 1;
        let due = match fauna.ambush.as_mut() {
            Some(ambush) if ambush.remaining > 1 => {
                ambush.remaining -= 1;
                None
            }
            Some(_) => fauna.ambush.take(),
            None => None,
        };
        fauna.cooldown = (fauna.cooldown - 1).max(0);
        (fauna.ticks, due, fauna.cooldown == 0 && fauna.ambush.is_none())
    }) else {
        return;
    };
    if let Some(ambush) = due {
        strike(host, level, ambush);
    }
    if ticks % 60 == 0 && may_ambush {
        let mut random = rng(23);
        for player in level.online_players(host).unwrap_or_default() {
            if mark_ambush(host, level, player, &mut random) {
                break;
            }
        }
    }
    if ticks % 50 == 0 {
        for player in level.online_players(host).unwrap_or_default() {
            if player.is_spectator(host).unwrap_or(false) {
                continue;
            }
            spawn_near(host, level, player);
            if ticks % 150 == 0 {
                nest_near(host, level, player);
            }
        }
    }
    if ticks % 250 == 0 {
        cleanup(host, level);
    }
}

#[cfg(test)]
mod event_fauna_rules {
    use super::*;

    #[test]
    fn spawn_table_matches_the_java_rolls() {
        assert_eq!(artificial_mob(0, true), "sandstorm:cyber_mole");
        assert_eq!(artificial_mob(95, true), "sandstorm:scrap_sentinel");
        assert_eq!(artificial_mob(0, false), "sandstorm:derelict_automaton");
        assert_eq!(artificial_mob(99, false), "sandstorm:scout_drone");
        assert!((0..100).all(|roll| is_artificial(artificial_mob(roll, roll % 2 == 0))));
    }

    #[test]
    fn ground_rules_separate_surface_and_caves() {
        assert!(spawnable_ground("minecraft:sand"));
        assert!(!spawnable_ground("minecraft:stone"));
        assert!(subterranean_ground("minecraft:stone"));
        assert!(!subterranean_ground("minecraft:air"));
    }
}
