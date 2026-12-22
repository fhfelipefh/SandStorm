use mod_api::{EntityJoinLevelEvent, Host, LivingChangeTargetEvent, ServerHost};

const HORSES: [&str; 5] = [
    "minecraft:horse",
    "minecraft:donkey",
    "minecraft:mule",
    "minecraft:skeleton_horse",
    "minecraft:zombie_horse",
];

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
