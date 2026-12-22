use crate::chip::ExoSuitChip;
use crate::event_suit::{self, ENERGY_TAG, TEMP_TAG, TIER_TAG, UPGRADE_TAG};
use crate::event_world::{prefixed_value, set_prefixed_tag, tags_of};
use crate::item_fx as fx;
use crate::suit::MAX_CAPACITY_TIER;
use mod_api::{
    Hand, HostSide, InteractionResult, ItemPart, PlayerRef, Registrar, ServerHost, Text, UseItemEvent,
};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Charge {
    pub energy: i64,
    pub temperature: f64,
}

pub fn charge(host: &dyn ServerHost, player: PlayerRef) -> Charge {
    let tags = tags_of(host, player.entity());
    Charge {
        energy: prefixed_value(&tags, ENERGY_TAG).unwrap_or(0),
        temperature: prefixed_value(&tags, TEMP_TAG)
            .filter(|value| *value > 0)
            .map_or(37.0, |value| value as f64 / 100.0),
    }
}

pub fn capacity(tier: i64, battery: bool) -> i64 {
    if tier > 0 {
        100_000_i64 << tier.min(i64::from(MAX_CAPACITY_TIER)) as u32
    } else {
        100_000 + i64::from(battery) * 50_000
    }
}

pub fn consume(host: &mut dyn ServerHost, player: PlayerRef, amount: i64) -> bool {
    if player.is_creative(host) == Some(true) {
        return true;
    }
    let now = charge(host, player);
    if now.energy < amount {
        return crate::gap2_survival::consume(host, player, amount);
    }
    event_suit::set_charge(host, player, now.energy - amount, now.temperature);
    true
}

pub fn receive(host: &mut dyn ServerHost, player: PlayerRef, amount: i64) {
    let now = charge(host, player);
    let tags = tags_of(host, player.entity());
    let battery = tags.iter().any(|tag| *tag == format!("{UPGRADE_TAG}battery"));
    let limit = capacity(prefixed_value(&tags, TIER_TAG).unwrap_or(0), battery);
    event_suit::set_charge(host, player, (now.energy + amount).min(limit), now.temperature);
}

pub fn set_temperature(host: &mut dyn ServerHost, player: PlayerRef, temperature: f64) {
    let now = charge(host, player);
    event_suit::set_charge(host, player, now.energy, temperature);
}

fn reload(host: &mut dyn ServerHost, player: PlayerRef) {
    let now = charge(host, player);
    event_suit::set_charge(host, player, now.energy, now.temperature);
    event_suit::forget(player.uuid());
}

fn chip_by_item(id: &str) -> Option<ExoSuitChip> {
    let path = id.strip_prefix("sandstorm:")?;
    ExoSuitChip::ALL.into_iter().find(|chip| chip.id() == path)
}

pub const UPGRADES: [&str; 5] = ["battery", "thermal", "seismic", "visor", "jetpack"];
pub const EXPANDER: &str = "sandstorm:suit_capacity_expander";

#[derive(Clone, Copy)]
pub enum SuitItem {
    Upgrade(&'static str),
    Expander,
    Chip(ExoSuitChip),
}

pub struct SuitPart(pub SuitItem);

#[mod_api::horizon_part]
impl ItemPart for SuitPart {
    fn use_item(&self, host: HostSide, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return Some(InteractionResult::Success);
        };
        let player = host.player(event.player)?;
        let (_, living) = fx::player_living(host, event.player_entity_id)?;
        let chest = fx::wears(host, living, mod_api::EquipmentSlot::Chest);
        match self.0 {
            SuitItem::Upgrade(id) => Some(upgrade(host, player, living, event.hand, id)),
            _ if !chest => {
                fx::chat(host, player, "message.sandstorm.chip_require_suit", Vec::new());
                Some(InteractionResult::Fail)
            }
            SuitItem::Expander => Some(expand(host, player, living, event.hand)),
            SuitItem::Chip(chip) => Some(install(host, player, living, event.hand, chip)),
        }
    }
}

fn upgrade(
    host: &mut dyn ServerHost,
    player: PlayerRef,
    living: mod_api::LivingRef,
    hand: Hand,
    id: &str,
) -> InteractionResult {
    let tags = tags_of(host, player.entity());
    let fused = tags.iter().any(|tag| tag == "sandstorm.fused_suit");
    if !fused && fx::suit_pieces(host, living) == 0 {
        fx::notify(host, player, "message.sandstorm.suit_upgrade_no_suit", Vec::new());
        return InteractionResult::Fail;
    }
    let tag = format!("{UPGRADE_TAG}{id}");
    if id != "battery" && tags.contains(&tag) {
        fx::notify(host, player, "message.sandstorm.suit_upgrade_already_installed", Vec::new());
        return InteractionResult::Fail;
    }
    player.entity().add_tag(host, &tag);
    fx::consume_held(host, living, hand);
    let name = Text::translate(format!("item.sandstorm.suit_upgrade_{id}"), Vec::new());
    fx::notify(host, player, "message.sandstorm.suit_upgrade_success", vec![name]);
    if let (Some(level), Some(at)) = (player.level(host), player.entity().position(host)) {
        fx::sound(host, level, at, "minecraft:block.beacon.activate", 1.0, 1.5);
        fx::particles(host, level, "electric_spark", [at[0], at[1] + 1.0, at[2]], [0.3, 0.5, 0.3], 0.05, 20);
    }
    InteractionResult::Success
}

fn expand(host: &mut dyn ServerHost, player: PlayerRef, living: mod_api::LivingRef, hand: Hand) -> InteractionResult {
    let entity = player.entity();
    let tier = prefixed_value(&tags_of(host, entity), TIER_TAG).unwrap_or(0);
    if tier >= i64::from(MAX_CAPACITY_TIER) {
        fx::chat(host, player, "message.sandstorm.capacity_expander_max", Vec::new());
        return InteractionResult::Fail;
    }
    set_prefixed_tag(host, entity, TIER_TAG, &(tier + 1).to_string());
    reload(host, player);
    if let (Some(level), Some(at)) = (player.level(host), entity.position(host)) {
        fx::sound(host, level, at, "minecraft:block.respawn_anchor.charge", 1.0, 1.4);
        fx::sound(host, level, at, "minecraft:item.armor.equip_netherite", 1.0, 1.2);
    }
    if player.is_creative(host) != Some(true) {
        fx::consume_held(host, living, hand);
    }
    InteractionResult::Success
}

fn install(
    host: &mut dyn ServerHost,
    player: PlayerRef,
    living: mod_api::LivingRef,
    hand: Hand,
    chip: ExoSuitChip,
) -> InteractionResult {
    let entity = player.entity();
    let tags = tags_of(host, entity);
    let installed: Vec<ExoSuitChip> =
        ExoSuitChip::ALL.into_iter().filter(|other| tags.contains(&event_suit::chip_tag(*other))).collect();
    if installed.contains(&chip) {
        fx::chat(host, player, "message.sandstorm.chip_already_installed", Vec::new());
        return InteractionResult::Fail;
    }
    let ejected = chip.incompatible_chip().filter(|other| installed.contains(other));
    if ejected.is_none() && installed.len() >= 4 {
        fx::chat(host, player, "message.sandstorm.chip_slots_full", Vec::new());
        return InteractionResult::Fail;
    }
    let creative = player.is_creative(host) == Some(true);
    if !creative {
        fx::consume_held(host, living, hand);
    }
    if let Some(other) = ejected {
        entity.remove_tag(host, &event_suit::chip_tag(other));
        fx::give_or_drop(host, player, &format!("sandstorm:{}", other.id()));
        let name = Text::translate(format!("item.sandstorm.{}", other.id()), Vec::new());
        fx::chat(host, player, "message.sandstorm.chip_ejected_incompatible", vec![name]);
    }
    entity.add_tag(host, &event_suit::chip_tag(chip));
    reload(host, player);
    let name = Text::translate(format!("item.sandstorm.{}", chip.id()), Vec::new());
    fx::chat(host, player, "message.sandstorm.chip_installed", vec![name]);
    if let (Some(level), Some(at)) = (player.level(host), entity.position(host)) {
        fx::sound(host, level, at, "minecraft:item.armor.equip_netherite", 1.0, 1.3);
        fx::sound(host, level, at, "minecraft:block.note_block.chime", 0.8, 1.8);
    }
    InteractionResult::Success
}

struct SuitLens;

#[mod_api::horizon_part]
impl ItemPart for SuitLens {
    fn use_item(&self, host: HostSide, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else { return None };
        let player = host.player(event.player)?;
        let (_, living) = fx::player_living(host, event.player_entity_id)?;
        if !fx::wears(host, living, mod_api::EquipmentSlot::Chest) {
            return None;
        }
        let tag = format!("{UPGRADE_TAG}advanced_lens");
        if tags_of(host, player.entity()).contains(&tag) {
            fx::chat(host, player, "message.sandstorm.advanced_lens_already_installed", Vec::new());
            return Some(InteractionResult::Fail);
        }
        player.entity().add_tag(host, &tag);
        if player.is_creative(host) != Some(true) {
            fx::consume_held(host, living, event.hand);
        }
        if let (Some(level), Some(at)) = (player.level(host), player.entity().position(host)) {
            fx::sound(host, level, at, "minecraft:block.beacon.activate", 1.0, 1.5);
        }
        fx::chat(host, player, "message.sandstorm.advanced_lens_installed_suit", Vec::new());
        Some(InteractionResult::Success)
    }
}

pub fn register(r: &mut dyn Registrar) {
    let lens = r.item_key("sandstorm:advanced_refraction_lens");
    r.item_part(lens, SuitLens);
    for id in UPGRADES {
        let key = r.item_key(&format!("sandstorm:suit_upgrade_{id}"));
        r.item_part(key, SuitPart(SuitItem::Upgrade(id)));
    }
    let expander = r.item_key(EXPANDER);
    r.item_part(expander, SuitPart(SuitItem::Expander));
    for chip in ExoSuitChip::ALL {
        let id = format!("sandstorm:{}", chip.id());
        if chip_by_item(&id).is_some() {
            let key = r.item_key(&id);
            r.item_part(key, SuitPart(SuitItem::Chip(chip)));
        }
    }
}

#[cfg(test)]
mod item_suit_rules {
    use super::*;

    #[test]
    fn capacity_doubles_per_tier_and_battery_only_helps_untiered_suits() {
        assert_eq!(capacity(0, false), 100_000);
        assert_eq!(capacity(0, true), 150_000);
        assert_eq!(capacity(3, true), 800_000);
    }

    #[test]
    fn chip_items_resolve_to_their_chip() {
        assert_eq!(chip_by_item("sandstorm:jetboot_module"), Some(ExoSuitChip::JetbootThruster));
        assert_eq!(chip_by_item("sandstorm:raw_lead"), None);
    }
}
