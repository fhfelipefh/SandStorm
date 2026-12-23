use crate::item_fx as fx;
use crate::item_suit;
use mod_api::{
    EntityRef, Hand, Host, HostSide, InteractionResult, ItemPart, LivingEntityUseItemFinishEvent, LivingRef,
    PlayerRef, Registrar, ServerHost, Tag, Text, UseAnimation, UseAnimationV2Event, UseDurationEvent, UseItemEvent,
};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Extra {
    None,
    Brackish,
    Potable,
    HeavySap,
    ThermalPaste,
    Electrolyte,
    Adrenal,
    Biofoam,
    Myomer,
    Endothermic,
    GravDampener,
    Detox,
    Stealth,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Consumable {
    pub item: &'static str,
    pub nutrition: i32,
    pub saturation: f32,
    pub always: bool,
    pub drink: bool,
    pub extra: Extra,
}

const fn food(item: &'static str, nutrition: i32, saturation: f32, always: bool, drink: bool, extra: Extra) -> Consumable {
    Consumable { item, nutrition, saturation, always, drink, extra }
}

pub const CONSUMABLES: [Consumable; 17] = [
    food("sandstorm:brackish_water_bottle", 1, 0.1, true, true, Extra::Brackish),
    food("sandstorm:potable_water_bottle", 6, 8.0, true, true, Extra::Potable),
    food("sandstorm:heavy_sap_bottle", 6, 0.8, false, true, Extra::HeavySap),
    food("sandstorm:adrenal_stim", 0, 0.0, true, true, Extra::Adrenal),
    food("sandstorm:biofoam_cartridge", 0, 0.0, true, true, Extra::Biofoam),
    food("sandstorm:myomer_stim", 0, 0.0, true, true, Extra::Myomer),
    food("sandstorm:endothermic_serum", 0, 0.0, true, true, Extra::Endothermic),
    food("sandstorm:grav_dampener_stim", 0, 0.0, true, true, Extra::GravDampener),
    food("sandstorm:detox_ampoule", 0, 0.0, true, true, Extra::Detox),
    food("sandstorm:stealth_nano_drape", 0, 0.0, true, true, Extra::Stealth),
    food("sandstorm:dune_melon_slice", 3, 0.3, false, false, Extra::None),
    food("sandstorm:cryo_berries", 2, 0.2, false, false, Extra::None),
    food("sandstorm:thermal_nutrient_paste", 5, 0.8, true, false, Extra::ThermalPaste),
    food("sandstorm:electrolyte_juice", 4, 0.6, true, false, Extra::Electrolyte),
    food("sandstorm:cryo_glazed_ration", 8, 1.0, true, false, Extra::None),
    food("sandstorm:hydroponic_feast", 14, 1.2, true, false, Extra::None),
    food("sandstorm:space_ration", 10, 15.0, true, false, Extra::None),
];

const HARMFUL: [&str; 16] = [
    "slowness",
    "mining_fatigue",
    "instant_damage",
    "nausea",
    "blindness",
    "hunger",
    "weakness",
    "poison",
    "wither",
    "levitation",
    "unluck",
    "darkness",
    "bad_omen",
    "trial_omen",
    "raid_omen",
    "infested",
];

pub fn lookup(item: &str) -> Option<Consumable> {
    CONSUMABLES.into_iter().find(|entry| entry.item == item)
}

pub fn is_stim(extra: Extra) -> bool {
    matches!(
        extra,
        Extra::Adrenal
            | Extra::Biofoam
            | Extra::Myomer
            | Extra::Endothermic
            | Extra::GravDampener
            | Extra::Detox
            | Extra::Stealth
    )
}

pub fn feed_modifier(entry: Consumable) -> f32 {
    if entry.nutrition == 0 { 0.0 } else { entry.saturation / (2.0 * entry.nutrition as f32) }
}

fn harmful_effects(host: &dyn ServerHost, living: LivingRef) -> Vec<mod_api::EffectKey> {
    living
        .effects(host)
        .unwrap_or_default()
        .into_iter()
        .map(|active| active.id)
        .filter(|key| {
            let id = key.id(host);
            HARMFUL.iter().any(|name| id == format!("minecraft:{name}"))
        })
        .collect()
}

fn apply(host: &mut dyn ServerHost, entity: EntityRef, living: LivingRef, player: Option<PlayerRef>, extra: Extra) {
    match extra {
        Extra::None => {}
        Extra::Brackish => {
            fx::effect(host, living, "poison", 200, 0);
            fx::effect(host, living, "nausea", 160, 0);
            fx::effect(host, living, "hunger", 300, 1);
        }
        Extra::Potable => {
            living.heal(host, 4.0);
        }
        Extra::HeavySap => {
            fx::effect(host, living, "resistance", 300, 1);
            fx::effect(host, living, "slowness", 100, 0);
        }
        Extra::ThermalPaste => {
            if let Some(player) = player {
                item_suit::set_temperature(host, player, 37.0);
            }
        }
        Extra::Electrolyte => {
            if let Some(player) = player {
                item_suit::receive(host, player, 500);
                if player.is_creative(host) != Some(true) {
                    fx::give_or_drop(host, player, "minecraft:glass_bottle");
                }
            }
        }
        Extra::Adrenal => fx::effect(host, living, "speed", 3600, 1),
        Extra::Biofoam => {
            living.heal(host, 8.0);
            fx::effect(host, living, "regeneration", 300, 1);
        }
        Extra::Myomer => fx::effect(host, living, "strength", 3600, 1),
        Extra::Endothermic => {
            let mut data = mod_api::Compound::default();
            data.insert("Fire".into(), Tag::Short(0));
            entity.merge_nbt(host, data);
            fx::effect(host, living, "fire_resistance", 6000, 0);
        }
        Extra::GravDampener => {
            fx::effect(host, living, "jump_boost", 3600, 1);
            fx::effect(host, living, "slow_falling", 3600, 0);
        }
        Extra::Detox => {
            for key in harmful_effects(host, living) {
                living.remove_effect(host, key);
            }
            fx::effect(host, living, "resistance", 100, 0);
        }
        Extra::Stealth => fx::effect(host, living, "invisibility", 1800, 0),
    }
}

pub fn finish(host: HostSide, event: &mut LivingEntityUseItemFinishEvent<'_>) {
    let HostSide::Server(host) = host else {
        return;
    };
    let Some(entry) = lookup(&fx::item_id(host, event.stack)) else {
        return;
    };
    let Some((entity, living)) = event.entity.and_then(|id| fx::player_living(host, id)) else {
        return;
    };
    let player = living.player(host);
    let creative = player.is_some_and(|player| player.is_creative(host) == Some(true));
    if let Some(player) = player {
        if entry.nutrition > 0 {
            player.feed(host, entry.nutrition, feed_modifier(entry));
        }
    }
    apply(host, entity, living, player, entry.extra);
    if is_stim(entry.extra) {
        if let (Some(at), Some(level)) = (entity.position(host), entity.level(host)) {
            fx::sound(host, level, at, "minecraft:item.bottle.empty", 1.0, 1.0);
        }
    }
    if creative {
        return;
    }
    let mut left = event.stack.clone().shrink(1);
    let remainder = if is_stim(entry.extra) {
        Some("sandstorm:empty_cartridge")
    } else if entry.drink {
        Some("minecraft:glass_bottle")
    } else {
        None
    };
    if let Some(id) = remainder {
        if left.is_none() {
            left = fx::new_stack(host, id, 1);
        } else if let Some(player) = player {
            fx::give_or_drop(host, player, id);
        }
    }
    *event.result = left;
}

pub struct ConsumablePart(pub Consumable);

#[mod_api::horizon_part]
impl ItemPart for ConsumablePart {
    fn use_duration(&self, _: &dyn Host, event: &mut UseDurationEvent<'_>) {
        event.duration = 32;
    }

    fn use_animation_v2(&self, _: &dyn Host, event: &mut UseAnimationV2Event<'_>) {
        *event.animation = if self.0.drink { UseAnimation::Drink } else { UseAnimation::Eat };
    }

    fn use_item(&self, host: HostSide, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };
        if self.0.always {
            return None;
        }
        let player = host.player(event.player)?;
        let full = player.is_creative(host) != Some(true) && player.food(host).is_some_and(|food| food.level >= 20);
        full.then_some(InteractionResult::Fail)
    }
}

struct Stim {
    slot: Option<u32>,
    entry: Consumable,
}

fn find_stim(host: &dyn ServerHost, player: PlayerRef, living: LivingRef) -> Option<Stim> {
    let stim_of = |id: &str| lookup(id).filter(|entry| is_stim(entry.extra));
    if let Some(entry) = living.hand_item(host, Hand::Off).and_then(|stack| stim_of(&fx::item_id(host, &stack))) {
        return Some(Stim { slot: None, entry });
    }
    let mut stims: Vec<Stim> = player
        .inventory_slots(host)
        .unwrap_or_default()
        .into_iter()
        .filter_map(|(slot, stack)| stim_of(&fx::item_id(host, &stack)).map(|entry| Stim { slot: Some(slot), entry }))
        .collect();
    let mut wanted = Vec::new();
    if living.health(host).is_some_and(|health| health < 12.0) {
        wanted.push(Extra::Biofoam);
    }
    if !harmful_effects(host, living).is_empty() {
        wanted.push(Extra::Detox);
    }
    let choice = wanted
        .iter()
        .find_map(|extra| stims.iter().position(|stim| stim.entry.extra == *extra))
        .unwrap_or(0);
    (choice < stims.len()).then(|| stims.swap_remove(choice))
}

pub fn injector_readout(host: &dyn ServerHost, player: PlayerRef) -> Option<(Option<usize>, u32)> {
    let living = host.living(player.entity())?;
    let holds = [Hand::Main, Hand::Off].into_iter().any(|hand| {
        living.hand_item(host, hand).is_some_and(|stack| fx::item_id(host, &stack) == "sandstorm:hypo_injector")
    });
    if !holds {
        return None;
    }
    let total = player
        .inventory_slots(host)
        .unwrap_or_default()
        .into_iter()
        .filter(|(_, stack)| lookup(&fx::item_id(host, stack)).is_some_and(|entry| is_stim(entry.extra)))
        .map(|(_, stack)| stack.count())
        .sum();
    let chosen = find_stim(host, player, living)
        .and_then(|stim| CONSUMABLES.iter().position(|entry| entry.item == stim.entry.item));
    Some((chosen, total))
}

pub struct InjectorPart;

#[mod_api::horizon_part]
impl ItemPart for InjectorPart {
    fn use_item(&self, host: HostSide, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return Some(InteractionResult::Success);
        };
        let player = host.player(event.player)?;
        let (entity, living) = fx::player_living(host, event.player_entity_id)?;
        let level = player.level(host)?;
        let at = entity.position(host)?;
        let Some(stim) = find_stim(host, player, living) else {
            fx::sound(host, level, at, "minecraft:block.dispenser.fail", 0.8, 1.2);
            fx::notify(host, player, "message.sandstorm.hypo_injector.no_stim", Vec::new());
            return Some(InteractionResult::Fail);
        };
        apply(host, entity, living, Some(player), stim.entry.extra);
        fx::sound(host, level, at, "sandstorm:item.hypo_injector.use", 1.0, 1.0);
        if player.is_creative(host) != Some(true) {
            match stim.slot {
                Some(slot) => {
                    let stacks = player.inventory_slots(host).unwrap_or_default();
                    if let Some((_, stack)) = stacks.into_iter().find(|(index, _)| *index == slot) {
                        let _ = player.set_inventory_slot(host, slot, stack.shrink(1));
                    }
                }
                None => fx::consume_held(host, living, Hand::Off),
            }
            fx::give_or_drop(host, player, "sandstorm:empty_cartridge");
            living.hurt_and_break(host, fx::hand_slot(event.hand), 1);
        }
        player.set_item_cooldown(host, "sandstorm:hypo_injector", 4);
        let name = Text::translate(format!("item.{}", stim.entry.item.replace(':', ".")), Vec::new());
        fx::notify(host, player, "message.sandstorm.hypo_injector.injected", vec![name]);
        Some(InteractionResult::Success)
    }
}

pub fn register(r: &mut dyn Registrar) {
    for entry in CONSUMABLES {
        let key = r.item_key(entry.item);
        r.item_part(key, ConsumablePart(entry));
    }
    let injector = r.item_key("sandstorm:hypo_injector");
    r.item_part(injector, InjectorPart);
}

#[cfg(test)]
mod item_consumables_rules {
    use super::*;

    #[test]
    fn saturation_matches_the_java_food_values() {
        let ration = lookup("sandstorm:space_ration").unwrap();
        assert!((ration.nutrition as f32 * feed_modifier(ration) * 2.0 - 15.0).abs() < 1.0e-4);
        assert_eq!(feed_modifier(lookup("sandstorm:adrenal_stim").unwrap()), 0.0);
    }

    #[test]
    fn only_listed_items_are_consumable() {
        assert!(lookup("sandstorm:raw_lead").is_none());
        assert_eq!(CONSUMABLES.into_iter().filter(|entry| is_stim(entry.extra)).count(), 7);
    }
}
