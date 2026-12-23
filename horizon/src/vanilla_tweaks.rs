use mod_api::{
    EntityInteractEvent, EntityJoinLevelEvent, EntityMountEvent, Hand, Host, InteractionResult, ItemResource, LivingChangeTargetEvent,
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
static UNSNEAKED: Mutex<Vec<u128>> = Mutex::new(Vec::new());

const REDIRECTED: [&str; 7] = [
    "minecraft:horse",
    "minecraft:donkey",
    "minecraft:mule",
    "minecraft:skeleton_horse",
    "minecraft:zombie_horse",
    "minecraft:llama",
    "minecraft:trader_llama",
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sneak {
    Keep,
    Use,
    Ride,
}

pub fn sneaking_with(kind: &str, item: &str, body_item: bool) -> Sneak {
    if !REDIRECTED.contains(&kind) || item.is_empty() {
        return Sneak::Keep;
    }
    let llama = kind.ends_with("llama");
    let worn = body_item && if llama { item.ends_with("_carpet") } else { item.ends_with("_horse_armor") };
    if worn {
        Sneak::Keep
    } else if item == "minecraft:saddle" || item == "minecraft:name_tag" {
        Sneak::Use
    } else {
        Sneak::Ride
    }
}

pub fn quiet_mount(host: &mut dyn ServerHost, event: &EntityInteractEvent<'_>) -> Option<InteractionResult> {
    if event.hand != Hand::Main || !REDIRECTED.contains(&event.kind) {
        return None;
    }
    let horse = host.entity(u32::try_from(event.entity).ok()?)?;
    let player = host.acting_player()?;
    if player.entity().is_shift_key_down(host) != Some(true) || horse.is_vehicle(host) != Some(false) {
        return None;
    }
    if host.living(horse).and_then(|living| living.baby(host)) != Some(false) {
        return None;
    }
    if !matches!(horse.nbt(host)?.get(&"Tame".into()), Some(Tag::Byte(1))) {
        return None;
    }
    let stack = host.living(player.entity())?.hand_item(host, Hand::Main)?;
    let item = crate::item_fx::item_id(host, &stack);
    let body = ItemResource::of(&stack).equippable_slot(host).is_some_and(|slot| slot.eq_ignore_ascii_case("body"));
    match sneaking_with(event.kind, &item, body) {
        Sneak::Keep => None,
        Sneak::Use => {
            if player.set_sneaking(host, false) {
                crate::more_common::lock(&UNSNEAKED).push(player.uuid());
            }
            None
        }
        Sneak::Ride => player.entity().start_riding(host, horse, false).then_some(InteractionResult::Success),
    }
}

pub fn restore_sneak(host: &mut dyn ServerHost) {
    let players = std::mem::take(&mut *crate::more_common::lock(&UNSNEAKED));
    for uuid in players {
        if let Some(player) = host.player(uuid) {
            player.set_sneaking(host, true);
        }
    }
}

pub fn reset() {
    crate::more_common::lock(&UNSNEAKED).clear();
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
    fn sneaking_with_an_item_never_opens_the_horse_inventory() {
        use super::{Sneak, sneaking_with};
        assert_eq!(sneaking_with("minecraft:horse", "", false), Sneak::Keep);
        assert_eq!(sneaking_with("minecraft:horse", "minecraft:iron_horse_armor", true), Sneak::Keep);
        assert_eq!(sneaking_with("minecraft:horse", "minecraft:white_carpet", true), Sneak::Ride);
        assert_eq!(sneaking_with("minecraft:llama", "minecraft:white_carpet", true), Sneak::Keep);
        assert_eq!(sneaking_with("minecraft:horse", "minecraft:saddle", false), Sneak::Use);
        assert_eq!(sneaking_with("minecraft:horse", "minecraft:golden_apple", false), Sneak::Ride);
        assert_eq!(sneaking_with("minecraft:camel", "minecraft:stick", false), Sneak::Keep);
    }

    #[test]
    fn riders_take_half_of_the_fall_beyond_the_horse_safety() {
        assert_eq!(super::rider_fall(20.0, 1.0), (8.0, 0.5));
        assert_eq!(super::rider_fall(5.0, 1.0), (0.0, 0.5));
    }
}
