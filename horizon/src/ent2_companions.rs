use crate::ent2_common::*;
use crate::entity_hostiles::Actor;
use crate::entity_mobs::wake_from_repair;
use crate::entity_rules::Species;
use crate::entity_world::*;
use crate::sys_quest;
use crate::vec3::Vec3;
use mod_api::{
    BlockPart, EntityRef, Hand, LevelRef, PlayerRef, Registrar, ServerHost, SetPlacedByEvent, Text,
};
use std::collections::{HashMap, HashSet};
use std::sync::{LazyLock, Mutex, MutexGuard, PoisonError};

pub const HOUND_QUEST: &str = "sandstorm.tame_cyber_hound";

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tier {
    pub id: &'static str,
    pub health: f64,
    pub armor: f64,
    pub toughness: f64,
    pub attack: f64,
    pub knockback: f64,
    pub boost_speed: f64,
    pub cooldown: i64,
}

const fn tier(id: &'static str, health: f64, armor: f64, toughness: f64, attack: f64, knockback: f64, boost_speed: f64, cooldown: i64) -> Tier {
    Tier { id, health, armor, toughness, attack, knockback, boost_speed, cooldown }
}

pub const TIERS: [Tier; 5] = [
    tier("iron", 100.0, 10.0, 2.0, 15.0, 0.6, 1.30, 180),
    tier("copper", 85.0, 7.0, 1.0, 13.0, 0.4, 1.45, 120),
    tier("gold", 75.0, 6.0, 0.0, 18.0, 0.3, 1.55, 100),
    tier("netherite", 200.0, 20.0, 8.0, 26.0, 1.0, 1.35, 160),
    tier("composite", 110.0, 12.0, 2.0, 16.0, 0.5, 1.35, 170),
];

pub fn golem_tier(memory: &Memory) -> Tier {
    TIERS[memory.int("tier").clamp(0, 4) as usize]
}

pub fn block_tier(id: &str) -> Option<usize> {
    let (namespace, path) = id.split_once(':').unwrap_or(("minecraft", id));
    let named = ["copper", "iron", "gold", "netherite", "metal", "steel", "titanium", "bronze"];
    let special = namespace == "minecraft" && (path == "heavy_core" || path.ends_with("anvil"));
    if !special && !named.iter().any(|word| path.contains(word)) {
        return None;
    }
    Some(if path.contains("netherite") {
        3
    } else if path.contains("gold") {
        2
    } else if path.contains("copper") {
        1
    } else if path.contains("iron") {
        0
    } else {
        4
    })
}

pub fn dominant_tier(blocks: &[usize]) -> usize {
    (0..5)
        .map(|candidate| (candidate, blocks.iter().filter(|block| **block == candidate).count()))
        .filter(|(_, count)| *count > 0)
        .fold((0, 0), |best, entry| if entry.1 > best.1 { entry } else { best })
        .0
}

#[derive(Clone, Copy, Debug, Default)]
struct Guard {
    tamed: bool,
    dodge: bool,
    cooldown_until: i64,
    escape_from: Option<i32>,
}

static GUARDS: LazyLock<Mutex<HashMap<u32, Guard>>> = LazyLock::new(Mutex::default);
static BURROWED: LazyLock<Mutex<HashSet<u32>>> = LazyLock::new(Mutex::default);
static CLOCK: Mutex<i64> = Mutex::new(0);

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

pub fn reset() {
    lock(&GUARDS).clear();
    lock(&BURROWED).clear();
}

pub fn blocks_damage(species: Species, id: u32, damage_type: &str, causing: i32) -> bool {
    match species {
        Species::CyberMole => {
            lock(&BURROWED).contains(&id) && !damage_type.contains("explosion") && !matches!(damage_type, "minecraft:out_of_world" | "minecraft:generic_kill")
        }
        Species::CyberHound => {
            let now = *lock(&CLOCK);
            let mut guards = lock(&GUARDS);
            let Some(guard) = guards.get_mut(&id).filter(|guard| guard.tamed) else { return false };
            if matches!(damage_type, "minecraft:cactus" | "minecraft:sweet_berry_bush" | "minecraft:stalagmite") {
                return true;
            }
            if !guard.dodge || now < guard.cooldown_until || causing <= 0 {
                return false;
            }
            guard.cooldown_until = now + 30;
            guard.escape_from = Some(causing);
            true
        }
        _ => false,
    }
}

fn link_hound(host: &mut dyn ServerHost, player: u128) {
    sys_quest::complete_condition(host, player, HOUND_QUEST);
}

fn hound(host: &mut dyn ServerHost, actor: &Actor, memory: &mut Memory) {
    let tamed = memory.uuid("owner").is_some();
    let now = host.living(actor.entity).and_then(|_| actor.level.game_time(host)).unwrap_or(0);
    *lock(&CLOCK) = now;
    let escape = {
        let mut guards = lock(&GUARDS);
        let guard = guards.entry(actor.entity.id()).or_default();
        guard.tamed = tamed;
        guard.dodge = memory.flag("dodge");
        guard.escape_from.take()
    };
    if let Some(attacker) = escape.and_then(|id| host.entity(u32::try_from(id).ok()?)) {
        dodge(host, actor, attacker);
    }
    if !tamed {
        return;
    }
    let tick = memory.int("tick");
    if let Some(owner) = memory.uuid("owner") {
        if tick % 40 == 0 && host.player(owner).is_some_and(|player| !player.entity().tags(host).unwrap_or_default().iter().any(|tag| tag == HOUND_QUEST)) {
            link_hound(host, owner);
        }
    }
    if memory.countdown("alert") <= 0 && tick % 10 == 0 {
        let near = owner_of(host, memory).is_some_and(|(_, at)| at.distance_to(actor.pos) < 20.0)
            && living_in(host, actor.level, around(actor.pos, 16.0, 8.0, 16.0), actor.entity)
                .iter()
                .any(|other| Species::from_id(&other.kind) == Some(Species::DerelictAutomaton));
        if near {
            sound(host, actor.level, "minecraft:block.note_block.bit", actor.pos, 1.0, 1.8);
            memory.set("alert", 120);
        }
    }
    if memory.flag("dodge") && tick % 40 == 0 && actor.level.get_sky_darken(host).unwrap_or(15) < 4 {
        if let Some(living) = host.living(actor.entity) {
            if living.health(host) < living.max_health(host) {
                living.heal(host, 1.0);
                particles(host, actor.level, "minecraft:happy_villager", above(actor.pos, 0.5), Vec3::new(0.2, 0.2, 0.2), 0.02, 3);
            }
        }
    }
    if !memory.flag("sitting") {
        leap_traps(host, actor, memory);
    }
}

fn dodge(host: &mut dyn ServerHost, actor: &Actor, attacker: EntityRef) {
    particles(host, actor.level, "minecraft:electric_spark", above(actor.pos, 0.4), Vec3::new(0.2, 0.2, 0.2), 0.05, 10);
    sound(host, actor.level, "minecraft:entity.player.teleport", actor.pos, 0.8, 1.6);
    let Some(from) = position(host, attacker) else { return };
    let away = Vec3::new(actor.pos.x - from.x, 0.0, actor.pos.z - from.z).normalize().scale(5.0);
    let target = cell(Vec3::new(actor.pos.x + away.x, actor.pos.y, actor.pos.z + away.z));
    let free = block_id(host, actor.level, target).ends_with("air");
    let below = block_id(host, actor.level, [target[0], target[1] - 1, target[2]]);
    if free && !below.is_empty() && !below.ends_with("air") {
        actor.entity.teleport_to(host, [f64::from(target[0]) + 0.5, f64::from(target[1]), f64::from(target[2]) + 0.5], None);
    }
}

fn leap_traps(host: &mut dyn ServerHost, actor: &Actor, memory: &mut Memory) {
    if memory.countdown("leap") > 0 || actor.entity.on_ground(host) != Some(true) {
        return;
    }
    let motion = velocity(host, actor.entity);
    if motion.x * motion.x + motion.z * motion.z < 0.0004 {
        return;
    }
    let forward = Vec3::new(motion.x, 0.0, motion.z).normalize();
    let front = cell(Vec3::new(actor.pos.x + forward.x * 1.2, actor.pos.y, actor.pos.z + forward.z * 1.2));
    let hazard = [front, [front[0], front[1] - 1, front[2]]].into_iter().any(|pos| block_id(host, actor.level, pos).contains("spike"));
    if hazard {
        actor.entity.set_velocity(host, [motion.x * 1.35, 0.48, motion.z * 1.35]);
        memory.set("leap", 15);
        sound(host, actor.level, "minecraft:entity.wolf.step", actor.pos, 0.9, 1.4);
    }
}

pub fn apply_tier(host: &mut dyn ServerHost, entity: EntityRef, tier: Tier) {
    for (attribute, value) in [
        ("minecraft:max_health", tier.health),
        ("minecraft:armor", tier.armor),
        ("minecraft:armor_toughness", tier.toughness),
        ("minecraft:attack_damage", tier.attack),
        ("minecraft:knockback_resistance", tier.knockback),
    ] {
        set_base(host, entity, attribute, value);
    }
    if let Some(living) = host.living(entity) {
        living.set_health(host, tier.health as f32);
    }
}

fn overdrive(host: &mut dyn ServerHost, actor: &Actor, memory: &mut Memory, active: bool) {
    memory.set_flag("overdrive", active);
    let speed = if active { golem_tier(memory).boost_speed } else { Species::Golem.stats().speed };
    set_base(host, actor.entity, "minecraft:movement_speed", speed);
}

fn charge(host: &mut dyn ServerHost, actor: &Actor, memory: &mut Memory) {
    overdrive(host, actor, memory, true);
    memory.set("heat", 1000);
    sound(host, actor.level, "minecraft:entity.warden.sonic_charge", actor.pos, 0.8, 1.6);
    sound(host, actor.level, "minecraft:block.beacon.power_select", actor.pos, 0.9, 1.2);
    particles(host, actor.level, "minecraft:electric_spark", above(actor.pos, 1.2), Vec3::new(0.4, 0.6, 0.4), 0.12, 24);
}

fn golem_heat(host: &mut dyn ServerHost, actor: &Actor, memory: &mut Memory) {
    if let Some(target) = target_entity(host, actor) {
        let far = position(host, target).is_some_and(|at| at.subtract(actor.pos).length().powi(2) > 12.0);
        if far && !memory.flag("overdrive") && memory.int("heat") <= 10 {
            charge(host, actor, memory);
        }
        return;
    }
    if memory.flag("overdrive") {
        overdrive(host, actor, memory, false);
    }
    let heat = memory.int("heat");
    if heat > 0 {
        memory.set("heat", (heat - (1000 / golem_tier(memory).cooldown).max(1)).max(0));
        if memory.int("tick") % 4 == 0 {
            particles(host, actor.level, "minecraft:campfire_cosy_smoke", above(actor.pos, 1.1), Vec3::new(0.25, 0.35, 0.25), 0.01, 2);
        }
        if memory.int("tick") % 25 == 0 {
            sound(host, actor.level, "minecraft:block.fire.extinguish", actor.pos, 0.35, 0.65);
        }
    }
}

fn golem_targets(host: &mut dyn ServerHost, actor: &Actor, memory: &Memory) {
    if let Some(target) = actor.mob.target(host).map(|living| living.entity()) {
        let kind = kind_id(host, target);
        if kind == PLAYER || kind == "sandstorm:cybernetic_golem" {
            drop_target(host, actor);
        }
        return;
    }
    if memory.int("tick") % 10 != 5 {
        return;
    }
    let owner = owner_of(host, memory).map(|(entity, _)| entity);
    let threat = living_in(host, actor.level, around(actor.pos, 24.0, 12.0, 24.0), actor.entity)
        .into_iter()
        .filter(|other| matches!(other.kind.as_str(), "minecraft:spider" | "minecraft:cave_spider") || host.entity_type_is_enemy(&other.kind)
            || owner.is_some_and(|owner| host.mob(other.entity).and_then(|mob| mob.target(host)).is_some_and(|target| target.entity().id() == owner.id())))
        .filter(|other| other.kind != PLAYER && other.kind != "sandstorm:cybernetic_golem")
        .min_by(|a, b| a.pos.distance_to(actor.pos).total_cmp(&b.pos.distance_to(actor.pos)));
    if let Some(threat) = threat {
        attack_target(host, actor, threat.entity);
    }
}

fn golem_follow(host: &mut dyn ServerHost, actor: &Actor, memory: &mut Memory) {
    if memory.flag("sentinel") || memory.int("tick") % 10 != 0 || target_entity(host, actor).is_some() {
        return;
    }
    let Some((owner, at)) = owner_of(host, memory) else { return };
    if player_of(host, owner).is_some_and(|player| player.is_creative(host) == Some(true)) {
        return;
    }
    let gap = at.distance_to(actor.pos);
    if gap <= 4.5 {
        actor.mob.stop(host);
    } else if gap > 6.5 {
        let hurry = owner.is_sprinting(host) == Some(true) || gap > 12.0;
        if gap > 20.0 && memory.int("heat") <= 10 && !memory.flag("overdrive") {
            charge(host, actor, memory);
        }
        let back = Vec3::new(actor.pos.x - at.x, 0.0, actor.pos.z - at.z).normalize().scale(4.0);
        actor.mob.move_to(host, [at.x + back.x, at.y, at.z + back.z], if hurry { 1.52 } else { 1.05 });
    }
}

fn golem_sand(host: &mut dyn ServerHost, actor: &Actor, memory: &mut Memory) {
    if memory.int("tick") % 20 != 0 {
        return;
    }
    let head = [cell(actor.pos), cell(above(actor.pos, 1.0)), cell(above(actor.pos, 2.0))];
    let Some(trapped) = head.into_iter().find(|pos| matches!(block_id(host, actor.level, *pos).as_str(), "minecraft:sand" | "minecraft:red_sand")) else {
        memory.set("trapped", 0);
        return;
    };
    let seconds = memory.int("trapped") + 1;
    memory.set("trapped", seconds);
    if seconds >= 3 && crate::item_fx::random_unit() < 0.25 {
        let _ = actor.level.destroy_block(host, trapped, true, None, false);
        memory.set("trapped", 1);
        memory.set("attack_anim", 10);
        sound(host, actor.level, "minecraft:entity.iron_golem.attack", actor.pos, 1.0, 1.0);
        particles(host, actor.level, "minecraft:crit", centre(trapped), Vec3::new(0.25, 0.25, 0.25), 0.1, 12);
    }
}

fn golem(host: &mut dyn ServerHost, actor: &Actor, memory: &mut Memory) {
    memory.countdown("attack_anim");
    golem_targets(host, actor, memory);
    golem_follow(host, actor, memory);
    golem_heat(host, actor, memory);
    golem_sand(host, actor, memory);
}

fn erupt(host: &mut dyn ServerHost, actor: &Actor, memory: &mut Memory, target: EntityRef, at: Vec3) {
    memory.set_flag("burrowed", false);
    memory.set("surfaced", 35);
    hurt(host, target, "minecraft:mob_attack", 18.0, Some(actor.entity));
    let motion = velocity(host, target);
    target.set_velocity(host, [motion.x, motion.y.max(0.65), motion.z]);
    sand_burst(host, actor.level, above(at, 0.3), Vec3::new(0.5, 0.4, 0.5), 0.15, 25);
    particles(host, actor.level, "minecraft:crit", above(at, 0.6), Vec3::new(0.3, 0.3, 0.3), 0.1, 15);
    sound(host, actor.level, "minecraft:entity.generic.explode", at, 0.8, 1.6);
    sound(host, actor.level, "minecraft:block.grindstone.use", at, 1.2, 0.7);
}

fn mole(host: &mut dyn ServerHost, actor: &Actor, memory: &mut Memory) {
    memory.countdown("surfaced");
    let target = target_entity(host, actor).filter(|target| !untouchable(host, *target));
    let target = target.and_then(|target| Some((target, position(host, target)?)));
    let owner = memory.uuid("owner");
    if let Some((target, _)) = target {
        if owner.is_some() && player_of(host, target).map(|player| player.uuid()) == owner {
            drop_target(host, actor);
            return;
        }
    }
    match target.filter(|_| !memory.flag("sitting")) {
        Some((target, at)) if memory.int("surfaced") <= 0 => {
            memory.set_flag("burrowed", true);
            actor.mob.move_to(host, array(at), 1.35);
            if memory.int("tick") % 3 == 0 {
                sand_burst(host, actor.level, above(actor.pos, 0.2), Vec3::new(0.3, 0.2, 0.3), 0.05, 8);
                particles(host, actor.level, "minecraft:poof", above(actor.pos, 0.2), Vec3::new(0.2, 0.1, 0.2), 0.02, 2);
            }
            if at.distance_to(actor.pos) <= 2.5 {
                erupt(host, actor, memory, target, at);
            }
        }
        Some((target, at)) => {
            memory.set_flag("burrowed", false);
            actor.mob.move_to(host, array(at), 1.15);
            if at.distance_to(actor.pos) <= 2.0 && memory.countdown("swipe") <= 0 {
                let _ = actor.mob.do_hurt_target(host, target);
                memory.set("swipe", 15);
            }
        }
        None => memory.set_flag("burrowed", false),
    }
    let mut burrowed = lock(&BURROWED);
    if memory.flag("burrowed") {
        burrowed.insert(actor.entity.id());
    } else {
        burrowed.remove(&actor.entity.id());
    }
}

fn mole_wake(host: &mut dyn ServerHost, actor: &Actor, memory: &mut Memory) {
    memory.set_flag("burrowed", false);
    lock(&BURROWED).remove(&actor.entity.id());
    if !memory.has("reboot") {
        memory.set("reboot", 200);
        actor.mob.stop(host);
    }
    if memory.countdown("reboot") <= 1 {
        memory.set_flag("deactivated", false);
        memory.values.remove(&"reboot".into());
        wake_from_repair(host, actor.species, actor.entity);
    }
}

pub fn deactivated_tick(host: &mut dyn ServerHost, actor: &Actor, memory: &mut Memory) {
    if actor.species == Species::CyberMole {
        mole_wake(host, actor, memory);
    }
}

pub fn tick(host: &mut dyn ServerHost, actor: &Actor, memory: &mut Memory) {
    match actor.species {
        Species::CyberHound => {
            if memory.flag("sitting") {
                drop_target(host, actor);
            }
            defend_owner(host, actor, memory);
            hound(host, actor, memory);
        }
        Species::Golem => golem(host, actor, memory),
        Species::CyberMole => {
            if memory.flag("sitting") {
                drop_target(host, actor);
            }
            defend_owner(host, actor, memory);
            mole(host, actor, memory);
        }
        _ => {}
    }
}

pub fn melee(host: &mut dyn ServerHost, actor: &Actor, memory: &mut Memory, victim: EntityRef) {
    let Some(at) = position(host, victim) else { return };
    if actor.species == Species::CyberHound && memory.flag("claws") {
        effect(host, victim, "minecraft:slowness", 60, 1);
        particles(host, actor.level, "minecraft:electric_spark", above(at, 0.8), Vec3::new(0.2, 0.2, 0.2), 0.05, 8);
        sound(host, actor.level, "minecraft:entity.lightning_bolt.thunder", at, 0.3, 2.0);
    }
    if actor.species != Species::Golem {
        return;
    }
    memory.set("attack_anim", 10);
    victim.push(host, [0.0, 0.42, 0.0]);
    sound(host, actor.level, "minecraft:entity.iron_golem.attack", actor.pos, 1.0, 1.0);
    if memory.flag("overdrive") {
        let bonus = (golem_tier(memory).attack * 0.4) as f32;
        victim.set_invulnerable_time(host, 0);
        hurt(host, victim, "minecraft:mob_attack", bonus, Some(actor.entity));
        particles(host, actor.level, "minecraft:crit", above(at, 1.0), Vec3::new(0.3, 0.3, 0.3), 0.1, 12);
        particles(host, actor.level, "minecraft:electric_spark", above(at, 0.8), Vec3::new(0.4, 0.4, 0.4), 0.08, 10);
    }
}

fn consume_one(host: &mut dyn ServerHost, player: PlayerRef, hand: Hand) {
    if player.is_creative(host) == Some(true) {
        return;
    }
    let Some(living) = host.living(player.entity()) else { return };
    let Some(stack) = living.hand_item(host, hand) else { return };
    let _ = living.set_hand_item(host, hand, stack.shrink(1));
}

fn say(host: &mut dyn ServerHost, player: PlayerRef, key: &str) {
    let _ = player.tell(host, Text::translate(key.to_string(), Vec::new()));
}

fn feedback(host: &mut dyn ServerHost, entity: EntityRef, sound_id: &str) {
    let (Some(level), Some(pos)) = (entity.level(host), position(host, entity)) else { return };
    particles(host, level, "minecraft:electric_spark", above(pos, 0.8), Vec3::new(0.3, 0.3, 0.3), 0.08, 16);
    sound(host, level, sound_id, pos, 1.0, 1.2);
}

pub fn golem_heal(item: &str) -> Option<f32> {
    match item {
        "minecraft:iron_ingot" => Some(25.0),
        "minecraft:copper_ingot" => Some(20.0),
        "minecraft:gold_ingot" => Some(30.0),
        "minecraft:netherite_ingot" => Some(100.0),
        _ => None,
    }
}

pub struct Use<'a> {
    pub species: Species,
    pub entity: EntityRef,
    pub player: PlayerRef,
    pub hand: Hand,
    pub item: &'a str,
    pub sneaking: bool,
}

fn use_golem(host: &mut dyn ServerHost, action: &Use<'_>, memory: &mut Memory) -> bool {
    let Some(living) = host.living(action.entity) else { return false };
    if let Some(amount) = golem_heal(action.item) {
        if living.health(host) < living.max_health(host) {
            consume_one(host, action.player, action.hand);
            living.heal(host, amount);
            feedback(host, action.entity, "minecraft:entity.iron_golem.repair");
            return true;
        }
    }
    let owner = memory.uuid("owner");
    if owner.is_none() {
        memory.set_uuid("owner", action.player.uuid());
        say(host, action.player, "message.sandstorm.golem_linked");
        feedback(host, action.entity, "minecraft:block.beacon.activate");
        return true;
    }
    if owner != Some(action.player.uuid()) || !action.sneaking {
        return false;
    }
    let sentinel = !memory.flag("sentinel");
    memory.set_flag("sentinel", sentinel);
    if sentinel {
        if let Some(mob) = host.mob(action.entity) {
            mob.stop(host);
        }
        say(host, action.player, "message.sandstorm.golem_mode_sentinel");
        feedback(host, action.entity, "minecraft:entity.iron_golem.step");
    } else {
        say(host, action.player, "message.sandstorm.golem_mode_escort");
        feedback(host, action.entity, "minecraft:block.beacon.power_select");
    }
    true
}

fn use_hound(host: &mut dyn ServerHost, action: &Use<'_>, memory: &mut Memory) -> bool {
    if memory.flag("deactivated") {
        if action.item != "sandstorm:scrap_metal" {
            return false;
        }
        consume_one(host, action.player, action.hand);
        let progress = memory.int("repair") + 1;
        memory.set("repair", progress);
        feedback(host, action.entity, "minecraft:entity.iron_golem.repair");
        if progress >= 2 {
            memory.set_flag("deactivated", false);
            memory.set_uuid("owner", action.player.uuid());
            memory.set_flag("overridden", true);
            memory.set_flag("sitting", false);
            wake_from_repair(host, action.species, action.entity);
            if let Some(living) = host.living(action.entity) {
                living.set_tamed(host, true);
            }
            link_hound(host, action.player.uuid());
            feedback(host, action.entity, "minecraft:block.beacon.activate");
        }
        return true;
    }
    if memory.uuid("owner") != Some(action.player.uuid()) {
        return false;
    }
    link_hound(host, action.player.uuid());
    let (key, tag) = match action.item {
        "sandstorm:hound_defense_module" => ("armor_tier", "sandstorm.hound_armor_upgraded"),
        "sandstorm:hound_attack_module" => ("claws", "sandstorm.hound_claws_upgraded"),
        "sandstorm:hound_dodge_module" => ("dodge", "sandstorm.hound_dodge_upgraded"),
        _ => return false,
    };
    let limit = if key == "armor_tier" { 3 } else { 1 };
    let level = memory.int(key);
    if level >= limit {
        return true;
    }
    memory.set(key, level + 1);
    consume_one(host, action.player, action.hand);
    match key {
        "armor_tier" => {
            let stats = Species::CyberHound.stats();
            set_base(host, action.entity, "minecraft:max_health", stats.health + (level + 1) as f64 * 15.0);
            set_base(host, action.entity, "minecraft:armor", stats.armor + (level + 1) as f64 * 4.0);
            if let Some(living) = host.living(action.entity) {
                living.heal(host, 15.0);
            }
            feedback(host, action.entity, "minecraft:item.armor.equip_netherite");
        }
        "claws" => {
            set_base(host, action.entity, "minecraft:attack_damage", 14.0);
            feedback(host, action.entity, "minecraft:block.grindstone.use");
        }
        _ => feedback(host, action.entity, "minecraft:block.beacon.activate"),
    }
    action.player.entity().add_tag(host, tag);
    true
}

pub fn interact(host: &mut dyn ServerHost, action: &Use<'_>, memory: &mut Memory) -> bool {
    match action.species {
        Species::Golem => use_golem(host, action, memory),
        Species::CyberHound => use_hound(host, action, memory),
        _ => false,
    }
}

fn assemble(host: &mut dyn ServerHost, level: LevelRef, head: [i32; 3], builder: Option<PlayerRef>) {
    let at = |dx: i32, dy: i32, dz: i32| [head[0] + dx, head[1] + dy, head[2] + dz];
    let tier_at = |host: &dyn ServerHost, pos: [i32; 3]| block_tier(&block_id(host, level, pos));
    let torso = at(0, -1, 0);
    let base = at(0, -2, 0);
    let (Some(a), Some(b)) = (tier_at(host, torso), tier_at(host, base)) else { return };
    let arms = [[at(1, -1, 0), at(-1, -1, 0)], [at(0, -1, -1), at(0, -1, 1)]]
        .into_iter()
        .find_map(|pair| Some((pair, [tier_at(host, pair[0])?, tier_at(host, pair[1])?])));
    let Some((pair, [c, d])) = arms else { return };
    let chosen = dominant_tier(&[a, b, c, d]);
    let Some(air) = host.block_state_id("minecraft:air") else { return };
    for pos in [head, torso, base, pair[0], pair[1]] {
        crate::item_fx::set_block(host, level, pos, air);
    }
    let spot = Vec3::new(f64::from(head[0]) + 0.5, f64::from(head[1]) - 1.95, f64::from(head[2]) + 0.5);
    particles(host, level, "minecraft:explosion", above(spot, 1.0), Vec3::new(0.4, 0.6, 0.4), 0.05, 3);
    particles(host, level, "minecraft:electric_spark", above(spot, 1.0), Vec3::new(0.6, 0.8, 0.6), 0.15, 30);
    sound(host, level, "minecraft:block.anvil.use", spot, 1.0, 1.0);
    sound(host, level, "minecraft:block.beacon.activate", spot, 1.2, 1.4);
    let dimension = host.dimension();
    let Some(id) = host.summon(dimension, "sandstorm:cybernetic_golem", array(spot), Default::default()) else { return };
    let Some(entity) = host.entity(id) else { return };
    let mut memory = load(host, entity).unwrap_or_default();
    memory.set("tier", chosen as i64);
    if let Some(player) = builder {
        memory.set_uuid("owner", player.uuid());
        say(host, player, "message.sandstorm.golem_linked");
    }
    store(host, entity, memory);
    apply_tier(host, entity, TIERS[chosen]);
}

struct GolemHead;

#[mod_api::horizon_part]
impl BlockPart for GolemHead {
    fn set_placed_by(&self, host: &mut dyn ServerHost, event: &mut SetPlacedByEvent<'_>) {
        let player = event.placer.and_then(|placer| player_of(host, placer));
        assemble(host, event.level, event.pos, player);
    }
}

pub fn register(r: &mut dyn Registrar) {
    let head = r.block_key("sandstorm:cybernetic_golem_head");
    r.block_part(head, GolemHead);
}

#[cfg(test)]
mod ent2_companion_rules {
    use super::*;

    #[test]
    fn metal_blocks_pick_the_golem_tier() {
        assert_eq!(block_tier("minecraft:iron_block"), Some(0));
        assert_eq!(block_tier("minecraft:raw_gold_block"), Some(2));
        assert_eq!(block_tier("minecraft:netherite_block"), Some(3));
        assert_eq!(block_tier("minecraft:heavy_core"), Some(4));
        assert_eq!(block_tier("minecraft:sand"), None);
        assert_eq!(dominant_tier(&[1, 1, 0, 2]), 1);
    }

    #[test]
    fn only_tamed_dodging_hounds_refuse_an_attacker() {
        assert!(!blocks_damage(Species::CyberHound, 900_001, "minecraft:mob_attack", 5));
        lock(&GUARDS).insert(900_002, Guard { tamed: true, dodge: true, cooldown_until: 0, escape_from: None });
        assert!(blocks_damage(Species::CyberHound, 900_002, "minecraft:mob_attack", 5));
        assert!(!blocks_damage(Species::CyberHound, 900_002, "minecraft:mob_attack", 5));
        assert!(blocks_damage(Species::CyberHound, 900_002, "minecraft:cactus", 0));
    }

    #[test]
    fn a_burrowed_mole_only_feels_blasts() {
        lock(&BURROWED).insert(900_003);
        assert!(blocks_damage(Species::CyberMole, 900_003, "minecraft:player_attack", 1));
        assert!(!blocks_damage(Species::CyberMole, 900_003, "minecraft:player_explosion", 1));
    }
}
