use crate::ent2_common::PLAYER;
use crate::entity_hostiles::{self, Actor, explode};
use crate::{ent2_companions, ent2_view, ent2_wild, ent2_workers};
use crate::entity_mounts::{self, follow_owner};
use crate::entity_rules::*;
use crate::entity_sandworm::{self, is_armored, is_burrowed, remove_boss_bar};
use crate::entity_world::*;
use crate::wfc::SplitMix;
use mod_api::{
    EntityJoinLevelEvent, EntityRef, EquipmentSlot, ExplosionInteraction, GoalSpec, ItemDrop, LivingDeathEvent, LivingDropsEvent,
    LivingIncomingDamageEvent, MobFilter, MobRef, ServerHost,
};

const PROJECTILE_DAMAGE: [&str; 4] = ["minecraft:arrow", "minecraft:trident", "minecraft:thrown", "minecraft:mob_projectile"];

const MONSTERS: [&str; 12] = [
    "minecraft:zombie",
    "minecraft:husk",
    "minecraft:skeleton",
    "minecraft:stray",
    "minecraft:creeper",
    "minecraft:spider",
    "minecraft:cave_spider",
    "minecraft:witch",
    "minecraft:enderman",
    "sandstorm:scrap_sentinel",
    "sandstorm:seismic_scorpion",
    "sandstorm:sandworm",
];

fn player_target(must_see: bool) -> GoalSpec {
    GoalSpec::NearestTarget { prey: MobFilter::Player, must_see, must_reach: false, interval: 10 }
}

fn add_goals(host: &mut dyn ServerHost, species: Species, mob: MobRef, allied: bool) {
    let brawl = species.brawl();
    mob.add_goal(host, 0, &GoalSpec::Float);
    if let Some((speed, follow_unseen)) = brawl.melee {
        mob.add_goal(host, 2, &GoalSpec::MeleeAttack { speed, follow_unseen });
    }
    if let Some(speed) = brawl.stroll {
        mob.add_goal(host, 4, &GoalSpec::Stroll { speed, interval: 120, water_avoiding: Some(0.001), swim: false, flying: false });
    }
    if let Some(range) = brawl.look_range {
        mob.add_goal(host, 6, &GoalSpec::LookAtPlayer { range, probability: 0.02, only_horizontal: false, mobs: false, only: None });
        mob.add_goal(host, 7, &GoalSpec::RandomLookAround);
    }
    if brawl.retaliates {
        mob.add_target_goal(host, 1, &GoalSpec::HurtByTarget { alert: false });
    }
    if brawl.hunts_worms {
        let prey = MobFilter::Species(vec![Species::Sandworm.id(), Species::ApexSandworm.id()]);
        mob.add_target_goal(host, 2, &GoalSpec::NearestTarget { prey, must_see: true, must_reach: false, interval: 10 });
    }
    if brawl.hunts_players && !allied {
        mob.add_target_goal(host, 3, &player_target(true));
    }
    extra_goals(host, species, mob, allied);
    if allied && species == Species::Frostclaw {
        let prey = MobFilter::Species(MONSTERS.iter().map(|id| id.to_string()).collect());
        mob.add_target_goal(host, 3, &GoalSpec::NearestTarget { prey, must_see: true, must_reach: false, interval: 10 });
    }
}

fn extra_goals(host: &mut dyn ServerHost, species: Species, mob: MobRef, allied: bool) {
    let prey: &[Species] = match species {
        Species::CyberHound => &[Species::DerelictAutomaton],
        Species::CuratorSentinel => &[Species::DerelictAutomaton, Species::CrawlerDrone, Species::DefectiveSentinel],
        _ => &[],
    };
    if !prey.is_empty() {
        let prey = MobFilter::Species(prey.iter().map(|species| species.id()).collect());
        mob.add_target_goal(host, 4, &GoalSpec::NearestTarget { prey, must_see: true, must_reach: false, interval: 10 });
    }
    if species == Species::CyberMole && !allied {
        mob.add_target_goal(host, 4, &GoalSpec::NearestTarget { prey: MobFilter::Species(vec![PLAYER.to_string()]), must_see: true, must_reach: false, interval: 10 });
    }
    if species == Species::Golem {
        mob.add_goal(host, 5, &GoalSpec::Stroll { speed: 0.7, interval: 120, water_avoiding: Some(0.001), swim: false, flying: false });
    }
    if species == Species::CargoDrone {
        mob.add_goal(host, 2, &GoalSpec::Stroll { speed: 0.6, interval: 120, water_avoiding: None, swim: false, flying: false });
    }
}

fn clear_goals(host: &mut dyn ServerHost, mob: MobRef) {
    let ids: Vec<&'static str> = mob.goals(host).unwrap_or_default().into_iter().map(|goal| goal.id).collect();
    for id in ids {
        mob.remove_goal(host, id);
    }
    let ids: Vec<&'static str> = mob.target_goals(host).unwrap_or_default().into_iter().map(|goal| goal.id).collect();
    for id in ids {
        mob.remove_target_goal(host, id);
    }
}

pub fn set_allegiance(host: &mut dyn ServerHost, species: Species, entity: EntityRef, allied: bool) {
    let Some(mob) = host.mob(entity) else { return };
    mob.set_target(host, None);
    mob.set_persistence_required(host);
    clear_goals(host, mob);
    add_goals(host, species, mob, allied);
}

fn apply_stats(host: &mut dyn ServerHost, species: Species, entity: EntityRef) {
    let Some(living) = host.living(entity) else { return };
    let stats = species.stats();
    for (attribute, value) in [
        ("minecraft:max_health", stats.health),
        ("minecraft:movement_speed", stats.speed),
        ("minecraft:attack_damage", stats.attack),
        ("minecraft:armor", stats.armor),
        ("minecraft:armor_toughness", stats.toughness),
        ("minecraft:knockback_resistance", stats.knockback_resistance),
        ("minecraft:follow_range", stats.follow_range),
        ("minecraft:step_height", stats.step_height),
    ] {
        living.set_attribute_base(host, attribute, value);
    }
    if species == Species::CyberSteed {
        living.set_attribute_base(host, "minecraft:safe_fall_distance", 12.0);
        living.set_attribute_base(host, "minecraft:fall_damage_multiplier", 0.25);
    }
    living.set_health(host, stats.health as f32);
}

pub fn wake_from_repair(host: &mut dyn ServerHost, species: Species, entity: EntityRef) {
    apply_stats(host, species, entity);
    if let Some(mob) = host.mob(entity) {
        mob.set_no_ai(host, false);
        mob.set_persistence_required(host);
    }
}

fn strip_template(host: &mut dyn ServerHost, entity: EntityRef, mob: MobRef) {
    mob.set_baby(host, false);
    mob.set_can_pick_up_loot(host, false);
    let Some(living) = host.living(entity) else { return };
    for slot in [EquipmentSlot::MainHand, EquipmentSlot::OffHand, EquipmentSlot::Head, EquipmentSlot::Chest, EquipmentSlot::Legs, EquipmentSlot::Feet] {
        let _ = living.set_equipment(host, slot, None);
    }
}

fn persistent(species: Species) -> bool {
    !matches!(
        species,
        Species::ScrapSentinel
            | Species::DefectiveSentinel
            | Species::DerelictAutomaton
            | Species::LaborerUnit
            | Species::ScoutDrone
            | Species::CrawlerDrone
            | Species::SeismicScorpion
    )
}

pub fn on_join(host: &mut dyn ServerHost, event: &mut EntityJoinLevelEvent<'_>) {
    let Some(species) = Species::from_id(event.kind) else { return };
    let Some(entity) = host.entity(event.entity) else { return };
    let Some(mob) = host.mob(entity) else { return };
    let mut memory = load(host, entity).unwrap_or_default();
    clear_goals(host, mob);
    add_goals(host, species, mob, memory.flag("overridden"));
    if persistent(species) {
        mob.set_persistence_required(host);
    }
    if memory.has("tick") {
        return;
    }
    memory.set("tick", 0);
    memory.set_point("home", vector(event.pos));
    if !event.loaded_from_disk {
        strip_template(host, entity, mob);
        apply_stats(host, species, entity);
    }
    let broken = entity.tags(host).is_some_and(|tags| tags.iter().any(|tag| tag == "sandstorm_deactivated"));
    if broken {
        memory.set_flag("deactivated", true);
        if let Some(living) = host.living(entity) {
            living.set_attribute_base(host, "minecraft:max_health", 1.0);
            living.set_attribute_base(host, "minecraft:knockback_resistance", 1.0);
            living.set_health(host, 1.0);
        }
        mob.set_no_ai(host, true);
    } else if species == Species::ScrapSentinel {
        memory.set_flag("dormant", true);
        mob.set_no_ai(host, true);
    }
    store(host, entity, memory);
}

fn shelter_from_sun(host: &mut dyn ServerHost, entity: EntityRef) {
    if entity.is_in_lava(host) != Some(true) {
        entity.clear_fire(host);
    }
}

pub fn on_tick(host: &mut dyn ServerHost, kind: &str, id: u32) {
    if let Some(species) = Species::from_id(kind) {
        if let Some(entity) = host.entity(id) {
            tick(host, species, entity);
        }
    }
}

fn tick(host: &mut dyn ServerHost, species: Species, entity: EntityRef) {
    let Some(mut memory) = load(host, entity) else { return };
    let deactivated = memory.flag("deactivated");
    crate::entity_voices::tick(host, &species.id(), entity.id(), deactivated);
    let Some(mob) = host.mob(entity) else { return };
    let Some(level) = entity.level(host) else { return };
    let Some(pos) = position(host, entity) else { return };
    let count = memory.int("tick") + 1;
    memory.set("tick", count);
    shelter_from_sun(host, entity);
    if !memory.has("home_x") {
        memory.set_point("home", pos);
    }
    let actor = Actor { species, entity, mob, level, pos };
    if memory.flag("deactivated") {
        mob.stop(host);
        ent2_companions::deactivated_tick(host, &actor, &mut memory);
    } else if matches!(species, Species::Sandworm | Species::ApexSandworm) {
        entity_sandworm::tick(host, species, entity, mob, level, &mut memory);
    } else {
        let ridden = entity.is_vehicle(host) == Some(true);
        if !ridden {
            entity_hostiles::tick(host, &actor, &mut memory);
        }
        if species.is_mount() {
            entity_mounts::tick(host, &actor, &mut memory);
        }
        if species == Species::RappelHarness {
            crate::gap2_rappel::harness_tick(host, &actor, &mut memory);
        }
        if species == Species::CyberHound {
            follow_owner(host, &actor, &memory, 8.0, 1.15);
        }
        if species == Species::CyberMole {
            follow_owner(host, &actor, &memory, 14.0, 1.2);
        }
        ent2_companions::tick(host, &actor, &mut memory);
        ent2_workers::tick(host, &actor, &mut memory);
        ent2_wild::tick(host, &actor, &mut memory);
    }
    ent2_view::publish(host, species, entity, mob, &memory);
    store(host, entity, memory);
}

pub fn blocked_damage(species: Species, damage_type: &str, burrowed: bool) -> bool {
    let worm = matches!(species, Species::Sandworm | Species::ApexSandworm);
    match damage_type {
        "minecraft:in_wall" => worm || matches!(species, Species::Megazord | Species::Excavator),
        "minecraft:fall" => worm || matches!(species, Species::Megazord | Species::Excavator | Species::Glinthawk | Species::Vulture),
        "minecraft:drown" => worm || species == Species::Megazord,
        "minecraft:cactus" | "minecraft:sweet_berry_bush" | "minecraft:stalagmite" => species == Species::CyberSteed,
        other => worm && burrowed && PROJECTILE_DAMAGE.contains(&other),
    }
}

pub fn damage_scale(species: Species, damage_type: &str, armored: bool) -> f32 {
    if species == Species::Fanghorn && PROJECTILE_DAMAGE.contains(&damage_type) {
        return 0.5;
    }
    if species == Species::ApexSandworm && armored {
        return 0.45;
    }
    1.0
}

pub fn on_incoming_damage(event: &mut LivingIncomingDamageEvent<'_>) -> bool {
    let Some(species) = Species::from_id(event.kind) else { return false };
    let id = u32::try_from(event.entity).unwrap_or(0);
    if blocked_damage(species, event.source.damage_type, is_burrowed(id))
        || ent2_companions::blocks_damage(species, id, event.source.damage_type, event.source.causing)
    {
        return true;
    }
    if species == Species::Grazer {
        ent2_wild::rupture_on_hit(id, event.source.damage_type, crate::item_fx::random_unit());
    }
    let mut scale = damage_scale(species, event.source.damage_type, is_armored(id));
    if ent2_workers::is_cyborg(species) && ent2_workers::plated(id) {
        scale *= 0.75;
    }
    if scale < 1.0 {
        let _ = event.container.scale_original(scale);
    }
    false
}

pub fn on_death(host: &mut dyn ServerHost, event: &mut LivingDeathEvent<'_>) {
    let Some(species) = Species::from_id(event.kind) else { return };
    let Some(entity) = host.entity(event.entity) else { return };
    let deactivated = load(host, entity).is_some_and(|memory| memory.flag("deactivated"));
    crate::entity_voices::death(host, event.kind, entity, entity.id(), deactivated);
    if ent2_workers::is_cyborg(species) {
        ent2_workers::release(entity.id());
    }
    if matches!(species, Species::ApexSandworm | Species::WardenAndroid) {
        remove_boss_bar(host, entity);
    }
    if species == Species::DefectiveSentinel {
        if let (Some(level), Some(pos)) = (entity.level(host), position(host, entity)) {
            sound(host, level, "minecraft:entity.generic.explode", pos, 1.0, 1.5);
            explode(host, level, Some(entity), pos, 1.6, ExplosionInteraction::None);
        }
    }
}

pub fn on_drops(host: &mut dyn ServerHost, event: &mut LivingDropsEvent<'_>) {
    let Some(species) = Species::from_id(event.kind) else { return };
    let Some(entity) = host.entity(event.entity) else { return };
    let Some(pos) = position(host, entity) else { return };
    event.drops.clear();
    let memory = load(host, entity).unwrap_or_default();
    let mut stacks = if memory.flag("deactivated") {
        vec![("sandstorm:scrap_metal", 1)]
    } else {
        let seed = entity.level(host).and_then(|level| level.game_time(host)).unwrap_or(0) as u64 ^ u64::from(event.entity);
        roll_drops(species, &mut SplitMix(seed))
    };
    for (module, item) in [
        ("turret", "sandstorm:steed_upgrade_sonic_turret"),
        ("battery", "sandstorm:steed_upgrade_battery"),
        ("cargo", "sandstorm:steed_upgrade_cargo"),
    ] {
        if species == Species::CyberSteed && memory.flag(module) {
            stacks.push((item, 1));
        }
    }
    if species == Species::CyberSteed && memory.flag("overdrive") {
        stacks.push(("sandstorm:steed_upgrade_speed", 1));
    }
    for stack in ent2_workers::drops(host, species, &memory) {
        event.drops.push(ItemDrop::new(stack, [pos.x, pos.y + 0.5, pos.z], [0.0, 0.2, 0.0], 10));
    }
    for (item, amount) in stacks {
        if let Some(stack) = item_stack(host, item, amount) {
            event.drops.push(ItemDrop::new(stack, [pos.x, pos.y + 0.5, pos.z], [0.0, 0.2, 0.0], 10));
        }
    }
}

#[cfg(test)]
mod entity_damage_rules {
    use super::*;

    #[test]
    fn worms_ignore_projectiles_only_while_burrowed() {
        assert!(blocked_damage(Species::Sandworm, "minecraft:arrow", true));
        assert!(!blocked_damage(Species::Sandworm, "minecraft:arrow", false));
        assert!(blocked_damage(Species::ApexSandworm, "minecraft:fall", false));
    }

    #[test]
    fn armored_apex_and_fanghorn_shrug_off_part_of_the_hit() {
        assert_eq!(damage_scale(Species::ApexSandworm, "minecraft:player_attack", true), 0.45);
        assert_eq!(damage_scale(Species::Fanghorn, "minecraft:arrow", false), 0.5);
        assert_eq!(damage_scale(Species::Fanghorn, "minecraft:player_attack", false), 1.0);
    }

    #[test]
    fn steed_is_safe_from_cactus_but_not_from_fire() {
        assert!(blocked_damage(Species::CyberSteed, "minecraft:cactus", false));
        assert!(!blocked_damage(Species::CyberSteed, "minecraft:in_fire", false));
    }
}
