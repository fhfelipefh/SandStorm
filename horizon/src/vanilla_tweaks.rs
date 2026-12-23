use mod_api::{
    EntityInteractEvent, EntityJoinLevelEvent, EntityMountEvent, Hand, Host, InteractionResult, LivingChangeTargetEvent,
    LivingFallEvent, ServerHost, Tag,
};
use std::collections::BTreeSet;
use std::sync::Mutex;

const HORSES: [&str; 5] = [
    "minecraft:horse",
    "minecraft:donkey",
    "minecraft:mule",
    "minecraft:skeleton_horse",
    "minecraft:zombie_horse",
];

const SPRINT_MOUNTS: [&str; 9] = [
    "minecraft:horse",
    "minecraft:donkey",
    "minecraft:mule",
    "minecraft:skeleton_horse",
    "minecraft:zombie_horse",
    "minecraft:llama",
    "minecraft:trader_llama",
    "minecraft:camel",
    "minecraft:camel_husk",
];
const SAFE_FALL: f64 = 12.0;

static RIDERS: Mutex<BTreeSet<u32>> = Mutex::new(BTreeSet::new());

pub fn reset() {
    if let Ok(mut riders) = RIDERS.lock() {
        riders.clear();
    }
}

pub fn track_rider(event: &EntityMountEvent<'_>) {
    let Ok(mut riders) = RIDERS.lock() else { return };
    if event.mounting && HORSES.contains(&event.vehicle_kind) {
        riders.insert(event.entity);
    } else if !event.mounting {
        riders.remove(&event.entity);
    }
}

pub fn rider_fall(distance: f64, multiplier: f32) -> (f64, f32) {
    ((distance - SAFE_FALL).max(0.0), multiplier * 0.5)
}

pub fn soften_rider_fall(event: &mut LivingFallEvent<'_>) {
    if RIDERS.lock().is_ok_and(|riders| riders.contains(&event.entity)) {
        (event.distance, event.multiplier) = rider_fall(event.distance, event.multiplier);
    }
}

pub fn sprint_mount(host: &mut dyn ServerHost, event: &EntityInteractEvent<'_>) -> Option<InteractionResult> {
    if event.hand != Hand::Main || !SPRINT_MOUNTS.contains(&event.kind) {
        return None;
    }
    let horse = host.entity(u32::try_from(event.entity).ok()?)?;
    let player = host.acting_player()?.entity();
    if player.is_sprinting(host) != Some(true) || horse.is_vehicle(host) != Some(false) {
        return None;
    }
    if host.living(horse).and_then(|living| living.baby(host)) != Some(false) {
        return None;
    }
    let camel = event.kind.starts_with("minecraft:camel");
    let tamed = camel || matches!(horse.nbt(host)?.get(&"Tame".into()), Some(Tag::Byte(1)));
    (tamed && player.start_riding(host, horse, false)).then_some(InteractionResult::Success)
}

pub fn hardy_horse(host: &mut dyn ServerHost, event: &EntityJoinLevelEvent<'_>) {
    if !HORSES.contains(&event.kind) {
        return;
    }
    let Some(living) = host.entity(event.entity).and_then(|entity| host.living(entity)) else { return };
    living.set_attribute_base(host, "minecraft:safe_fall_distance", 12.0);
    living.set_attribute_base(host, "minecraft:fall_damage_multiplier", 0.25);
}

pub fn spare_companions(host: &dyn Host, event: &mut LivingChangeTargetEvent<'_>) -> bool {
    let Some(target) = *event.new_target else { return false };
    let wolf = event.mob.entity().kind(host).is_some_and(|kind| kind.id(host) == "minecraft:wolf");
    wolf && (target.is_tamed(host) == Some(true)
        || target.entity().tags(host).is_some_and(|tags| tags.iter().any(|tag| tag == crate::item_fx::OVERRIDDEN_TAG)))
}

#[cfg(test)]
mod vanilla_tweaks_rules {
    #[test]
    fn riders_take_half_of_the_fall_beyond_the_horse_safety() {
        assert_eq!(super::rider_fall(20.0, 1.0), (8.0, 0.5));
        assert_eq!(super::rider_fall(5.0, 1.0), (0.0, 0.5));
    }
}
