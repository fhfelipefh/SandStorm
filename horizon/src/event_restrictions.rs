use crate::event_world::{
    block_id, is_sandstorm_world, item_in, overworld, tell, OVERWORLD,
};
use mod_api::{GameRuleValue, ItemStack, LevelRef, PlayerRef, ServerHost, SpawnReason};
use std::collections::HashSet;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};

pub const DISABLED_GAME_RULES: [&str; 7] = [
    "spawn_mobs",
    "spawn_monsters",
    "spawn_patrols",
    "spawn_phantoms",
    "spawn_wandering_traders",
    "spawn_wardens",
    "water_source_conversion",
];

static RULES_APPLIED: AtomicBool = AtomicBool::new(false);
static AUTHORIZED: Mutex<Option<HashSet<u128>>> = Mutex::new(None);

pub fn reset() {
    RULES_APPLIED.store(false, Ordering::Relaxed);
    if let Ok(mut authorized) = AUTHORIZED.lock() {
        *authorized = None;
    }
}

#[allow(dead_code)]
pub fn authorize_subspace_transit(player: u128) {
    if let Ok(mut authorized) = AUTHORIZED.lock() {
        authorized.get_or_insert_with(HashSet::new).insert(player);
    }
}

pub fn consume_subspace_transit(player: u128) -> bool {
    AUTHORIZED
        .lock()
        .ok()
        .and_then(|mut authorized| authorized.as_mut().map(|set| set.remove(&player)))
        .unwrap_or(false)
}

pub fn apply_game_rules(host: &mut dyn ServerHost) {
    if RULES_APPLIED.load(Ordering::Relaxed) || !is_sandstorm_world(host) {
        return;
    }
    let Some(level) = overworld(host) else { return };
    for rule in DISABLED_GAME_RULES {
        level.set_game_rule(host, rule, GameRuleValue::Bool(false));
    }
    level.set_game_rule(host, "block_drops", GameRuleValue::Bool(true));
    RULES_APPLIED.store(true, Ordering::Relaxed);
}

pub fn is_bed(id: &str) -> bool {
    id.strip_prefix("minecraft:").is_some_and(|path| path.ends_with("_bed"))
}

pub fn suppressed_block(id: &str) -> Option<&'static str> {
    match id {
        "minecraft:anvil" | "minecraft:chipped_anvil" | "minecraft:damaged_anvil" => {
            Some("telemetry.sandstorm.anvil_redirect")
        }
        "minecraft:brewing_stand" => Some("telemetry.sandstorm.magic_suppressed_potions"),
        "minecraft:enchanting_table" => Some("telemetry.sandstorm.magic_suppressed"),
        _ => None,
    }
}

pub fn suppressed_item(id: &str) -> bool {
    matches!(
        id.strip_prefix("minecraft:"),
        Some(
            "enchanting_table"
                | "brewing_stand"
                | "enchanted_book"
                | "anvil"
                | "chipped_anvil"
                | "damaged_anvil"
                | "splash_potion"
                | "lingering_potion"
                | "experience_bottle"
        )
    )
}

pub fn block_use_refusal(block: &str, held: Option<&str>) -> Option<&'static str> {
    if is_bed(block) || held.is_some_and(is_bed) {
        return Some("telemetry.sandstorm.bed_disabled");
    }
    let igniter = matches!(held, Some("minecraft:flint_and_steel" | "minecraft:fire_charge"));
    if block == "minecraft:obsidian" && igniter {
        return Some("telemetry.sandstorm.portal_disabled");
    }
    if block == "minecraft:end_portal_frame" && held == Some("minecraft:ender_eye") {
        return Some("telemetry.sandstorm.end_portal_disabled");
    }
    if let Some(message) = suppressed_block(block) {
        return Some(message);
    }
    if held.is_some_and(suppressed_item) {
        return Some("telemetry.sandstorm.magic_suppressed");
    }
    let pumpkin = matches!(
        held,
        Some("minecraft:carved_pumpkin" | "minecraft:jack_o_lantern" | "minecraft:pumpkin")
    );
    (block == "minecraft:iron_block" && pumpkin).then_some("telemetry.sandstorm.iron_golem_disabled")
}

pub fn item_use_refusal(held: &str) -> Option<&'static str> {
    if is_bed(held) {
        Some("telemetry.sandstorm.bed_disabled")
    } else {
        suppressed_item(held).then_some("telemetry.sandstorm.magic_suppressed")
    }
}

fn player_level(host: &dyn ServerHost, uuid: u128) -> Option<(PlayerRef, LevelRef)> {
    let player = host.player(uuid)?;
    let level = player.level(host)?;
    Some((player, level))
}

pub fn refuse_block_use(host: &mut dyn ServerHost, uuid: u128, pos: [i32; 3], stack: Option<&ItemStack>) -> bool {
    if !is_sandstorm_world(host) {
        return false;
    }
    let Some((player, level)) = player_level(host, uuid) else { return false };
    let Some(block) = block_id(host, level, pos) else { return false };
    let held = item_in(host, stack);
    let Some(message) = block_use_refusal(&block, held.as_deref()) else { return false };
    tell(host, player, message);
    true
}

pub fn refuse_item_use(host: &mut dyn ServerHost, uuid: u128, stack: &ItemStack) -> bool {
    if !is_sandstorm_world(host) {
        return false;
    }
    let held = stack.item().id(host);
    let Some(message) = item_use_refusal(&held) else { return false };
    if let Some(player) = host.player(uuid) {
        tell(host, player, message);
    }
    true
}

pub fn refuse_sleep(host: &mut dyn ServerHost, uuid: u128) -> bool {
    if !is_sandstorm_world(host) {
        return false;
    }
    if let Some(player) = host.player(uuid) {
        tell(host, player, "telemetry.sandstorm.bed_disabled");
    }
    true
}

pub fn drop_sand_for_creative(host: &mut dyn ServerHost, pos: [i32; 3], block: &str) {
    if !matches!(
        block,
        "minecraft:sand" | "minecraft:red_sand" | "minecraft:suspicious_sand" | "sandstorm:salinized_sand"
    ) || !is_sandstorm_world(host)
    {
        return;
    }
    let Some(player) = host.acting_player() else { return };
    if !player.is_creative(host).unwrap_or(false) {
        return;
    }
    let Some(level) = player.level(host) else { return };
    let Some(key) = mod_api::Identifier::parse("minecraft:sand").ok().and_then(|id| host.item_key(&id)) else {
        return;
    };
    let _ = level.pop_resource(host, pos, ItemStack::of(key));
}

pub fn forbidden_dimension(dimension: &str) -> bool {
    matches!(dimension, "minecraft:the_nether" | "minecraft:the_end")
}

pub fn changed_dimension(host: &mut dyn ServerHost, uuid: u128, to: &str) {
    if !is_sandstorm_world(host) || consume_subspace_transit(uuid) || !forbidden_dimension(to) {
        return;
    }
    crate::event_fused_suit::send_to_cabin(uuid);
    if let Some(player) = host.player(uuid) {
        tell(host, player, "telemetry.sandstorm.dimension_travel_blocked");
    }
}

pub fn suppresses_spawn(dimension: &str, kind: &str, reason: SpawnReason) -> bool {
    if dimension != OVERWORLD || !kind.starts_with("minecraft:") {
        return false;
    }
    let summoned = matches!(reason, SpawnReason::Triggered | SpawnReason::Dispenser | SpawnReason::MobSummoned);
    if kind == "minecraft:iron_golem" && summoned {
        return true;
    }
    !(summoned || matches!(reason, SpawnReason::SpawnItemUse | SpawnReason::Command | SpawnReason::Breeding))
}

pub fn suppresses_join(kind: &str) -> bool {
    kind == "minecraft:witch"
}

#[cfg(test)]
mod event_restrictions_rules {
    use super::*;

    #[test]
    fn beds_portals_and_magic_are_refused() {
        assert_eq!(block_use_refusal("minecraft:red_bed", None), Some("telemetry.sandstorm.bed_disabled"));
        assert_eq!(
            block_use_refusal("minecraft:obsidian", Some("minecraft:flint_and_steel")),
            Some("telemetry.sandstorm.portal_disabled")
        );
        assert_eq!(
            block_use_refusal("minecraft:end_portal_frame", Some("minecraft:ender_eye")),
            Some("telemetry.sandstorm.end_portal_disabled")
        );
        assert_eq!(
            block_use_refusal("minecraft:damaged_anvil", None),
            Some("telemetry.sandstorm.anvil_redirect")
        );
        assert_eq!(block_use_refusal("minecraft:obsidian", Some("minecraft:stick")), None);
        assert_eq!(item_use_refusal("minecraft:splash_potion"), Some("telemetry.sandstorm.magic_suppressed"));
        assert_eq!(item_use_refusal("sandstorm:space_ration"), None);
    }

    #[test]
    fn only_unrequested_vanilla_overworld_mobs_are_suppressed() {
        assert!(suppresses_spawn(OVERWORLD, "minecraft:zombie", SpawnReason::Natural));
        assert!(!suppresses_spawn(OVERWORLD, "minecraft:zombie", SpawnReason::SpawnItemUse));
        assert!(suppresses_spawn(OVERWORLD, "minecraft:iron_golem", SpawnReason::Triggered));
        assert!(!suppresses_spawn(OVERWORLD, "sandstorm:sandworm", SpawnReason::Natural));
        assert!(!suppresses_spawn("minecraft:the_nether", "minecraft:zombie", SpawnReason::Natural));
        assert!(suppresses_join("minecraft:witch"));
    }
}
