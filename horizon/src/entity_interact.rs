use crate::ent2_companions::{self, Use};
use crate::ent2_wild;
use crate::ent2_workers;
use crate::entity_mobs::{set_allegiance, wake_from_repair};
use crate::entity_rules::Species;
use crate::entity_world::*;
use crate::item_suit;
use mod_api::{
    Text, EntityInteractEvent, EntityRef, Hand, HostSide, InteractionResult, PlayerRef, ServerHost, SoundSource,
};

const REPROGRAM_COST: i64 = 4000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    Nothing,
    Tame,
    Override,
    Repair,
    Heal,
    Upgrade(&'static str),
    Dismantle,
    ToggleSit,
    Module(&'static str),
    Mount,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Target {
    pub owned: bool,
    pub mine: bool,
    pub deactivated: bool,
    pub ridden: bool,
}

pub fn decide(species: Species, item: &str, sneaking: bool, state: Target) -> Action {
    let tool = item == "sandstorm:reprogrammer_tool";
    let lance = item == "sandstorm:neural_override_lance";
    if state.deactivated && species == Species::CyberSteed {
        return if item == "sandstorm:scrap_metal" { Action::Repair } else { Action::Nothing };
    }
    if tool && matches!(species, Species::CyberSteed | Species::CyberHound | Species::Vulture | Species::CyberMole) {
        let firewalled = species == Species::CyberMole && !state.deactivated;
        return if state.owned || firewalled { Action::Nothing } else { Action::Tame };
    }
    if lance && matches!(species, Species::Fanghorn | Species::Frostclaw | Species::Glinthawk | Species::Grazer | Species::CyberMole | Species::Waterwing | Species::Vulture) {
        return if state.owned { Action::Nothing } else { Action::Override };
    }
    match species {
        Species::CyberSteed if state.mine => {
            if let Some(upgrade) = item.strip_prefix("sandstorm:steed_upgrade_") {
                return Action::Upgrade(match upgrade {
                    "sonic_turret" => "turret",
                    "battery" => "battery",
                    "speed" => "overdrive",
                    _ => "cargo",
                });
            }
            if item == "sandstorm:repair_tool" && sneaking {
                return Action::Dismantle;
            }
            if item == "sandstorm:scrap_metal" {
                return Action::Heal;
            }
            if sneaking { Action::ToggleSit } else { Action::Mount }
        }
        Species::CyberHound | Species::Waterwing | Species::CyberMole if state.mine => {
            if item == "sandstorm:scrap_metal" {
                Action::Heal
            } else if species == Species::Waterwing && !sneaking {
                Action::Mount
            } else {
                Action::ToggleSit
            }
        }
        Species::Vulture if state.mine => {
            if item == "sandstorm:scrap_metal" || item == "sandstorm:titanium_chitin_composite" {
                Action::Heal
            } else if sneaking {
                Action::Nothing
            } else {
                Action::ToggleSit
            }
        }
        Species::Waterwing if !state.ridden && !sneaking => Action::Mount,
        Species::Fanghorn | Species::Glinthawk | Species::Grazer if state.owned && !sneaking => Action::Mount,
        Species::Megazord if !state.ridden => match item {
            "sandstorm:megazord_flight_module" => Action::Module("flight"),
            "sandstorm:megazord_submersible_hull" => Action::Module("submersible"),
            "sandstorm:megazord_tactical_overdrive" => Action::Module("overdrive"),
            _ if sneaking => Action::Nothing,
            _ => Action::Mount,
        },
        Species::Excavator | Species::Sandboard if !state.ridden && !sneaking => Action::Mount,
        _ => Action::Nothing,
    }
}

pub fn refusal(species: Species, item: &str, state: Target) -> Option<&'static str> {
    if item == "sandstorm:reprogrammer_tool" {
        return match species {
            Species::CyberSteed if state.owned => Some("message.sandstorm.cyber_steed_already_tamed"),
            Species::CyberHound if state.owned => Some("message.sandstorm.cyber_hound_already_tamed"),
            Species::CyberMole if state.owned => Some("message.sandstorm.cyber_mole_already_tamed"),
            Species::CyberMole if !state.deactivated => Some("message.sandstorm.cyber_mole_firewall_active"),
            _ => None,
        };
    }
    if species == Species::CyberSteed && !state.owned && !state.deactivated {
        return Some("message.sandstorm.cyber_steed_requires_override");
    }
    let hackable = matches!(species, Species::Fanghorn | Species::Frostclaw | Species::Glinthawk | Species::Grazer | Species::CyberMole | Species::Waterwing | Species::Vulture);
    (item == "sandstorm:neural_override_lance" && state.owned && hackable)
        .then_some("message.sandstorm.override_already_overridden")
}

fn consume(host: &mut dyn ServerHost, player: PlayerRef, hand: Hand) {
    if player.is_creative(host) == Some(true) {
        return;
    }
    let Some(living) = host.living(player.entity()) else { return };
    let Some(stack) = living.hand_item(host, hand) else { return };
    let _ = living.set_hand_item(host, hand, stack.shrink(1));
}

fn take_circuit(host: &mut dyn ServerHost, player: PlayerRef) -> bool {
    let slot = player
        .inventory_slots(host)
        .unwrap_or_default()
        .into_iter()
        .find(|(_, stack)| stack.item().id(host) == "sandstorm:circuit_board");
    let Some((slot, stack)) = slot else { return false };
    player.set_inventory_slot(host, slot as _, stack.shrink(1)).is_ok()
}

fn state_of(memory: &Memory, player: Option<u128>, ridden: bool) -> Target {
    let owner = memory.uuid("owner");
    Target { owned: owner.is_some() || memory.flag("overridden"), mine: owner.is_some() && owner == player, deactivated: memory.flag("deactivated"), ridden }
}

pub fn finish_override(host: &mut dyn ServerHost, entity: EntityRef, player: PlayerRef, hand: Hand) {
    let kind = crate::entity_world::kind_id(host, entity);
    let Some(species) = Species::from_id(&kind) else { return };
    let Some(mut memory) = load(host, entity) else { return };
    if state_of(&memory, None, false).owned {
        return;
    }
    apply(host, species, entity, player, hand, Action::Override, &mut memory);
    store(host, entity, memory);
    let name = Text::translate(format!("entity.{}", kind.replace(':', ".")), Vec::new());
    let line = Text::translate("message.sandstorm.override_success", vec![name]);
    let _ = player.tell(host, line);
}

fn apply(host: &mut dyn ServerHost, species: Species, entity: EntityRef, player: PlayerRef, hand: Hand, action: Action, memory: &mut Memory) {
    let level = entity.level(host);
    let pos = position(host, entity);
    let feedback = |host: &mut dyn ServerHost, sound_id: &str| {
        if let (Some(level), Some(pos)) = (level, pos) {
            particles(host, level, "minecraft:electric_spark", crate::vec3::Vec3::new(pos.x, pos.y + 0.8, pos.z), crate::vec3::Vec3::new(0.4, 0.4, 0.4), 0.1, 30);
            sound(host, level, sound_id, pos, 1.0, 1.4);
        }
    };
    match action {
        Action::Tame => {
            let creative = player.is_creative(host) == Some(true);
            if species == Species::CyberMole && !creative && !take_circuit(host, player) {
                tell(host, player, "message.sandstorm.cyber_mole_needs_circuit");
                return;
            }
            if !creative && !item_suit::consume(host, player, REPROGRAM_COST) {
                tell(host, player, "message.sandstorm.reprogrammer_insufficient_power");
                return;
            }
            memory.set_uuid("owner", player.uuid());
            memory.set_flag("overridden", true);
            entity.add_tag(host, crate::item_fx::OVERRIDDEN_TAG);
            memory.set_flag("sitting", false);
            memory.set_flag("deactivated", false);
            set_allegiance(host, species, entity, true);
            if let Some(living) = host.living(entity) {
                living.set_tamed(host, true);
            }
            match species {
                Species::CyberSteed => tell(host, player, "message.sandstorm.cyber_steed_reprogrammed"),
                Species::CyberHound => {
                    tell(host, player, "message.sandstorm.cyber_hound_reprogrammed");
                    crate::sys_quest::complete_condition(host, player.uuid(), ent2_companions::HOUND_QUEST);
                }
                Species::CyberMole => tell(host, player, "message.sandstorm.cyber_mole_reprogrammed"),
                _ => {}
            }
            feedback(host, "minecraft:block.beacon.activate");
        }
        Action::Override => {
            memory.set_uuid("owner", player.uuid());
            memory.set_flag("overridden", true);
            entity.add_tag(host, crate::item_fx::OVERRIDDEN_TAG);
            set_allegiance(host, species, entity, true);
            feedback(host, "minecraft:block.beacon.activate");
        }
        Action::Repair => {
            consume(host, player, hand);
            let progress = memory.int("repair") + 1;
            memory.set("repair", progress);
            if progress >= 3 {
                memory.set_flag("deactivated", false);
                memory.set_uuid("owner", player.uuid());
                wake_from_repair(host, species, entity);
            }
            feedback(host, "minecraft:entity.iron_golem.repair");
        }
        Action::Heal => {
            if let Some(living) = host.living(entity) {
                if living.health(host) < living.max_health(host) {
                    consume(host, player, hand);
                    living.heal(host, 8.0);
                    feedback(host, "minecraft:block.anvil.use");
                }
            }
        }
        Action::Upgrade(module) | Action::Module(module) => {
            if memory.flag(module) {
                tell(host, player, "message.sandstorm.cyber_steed_upgrade_already_present");
            } else {
                memory.set_flag(module, true);
                if species == Species::Megazord && module == "overdrive" {
                    memory.set("energy", crate::entity_rules::megazord_capacity(true));
                }
                consume(host, player, hand);
                feedback(host, "minecraft:block.anvil.use");
                if species == Species::CyberSteed {
                    tell(host, player, "message.sandstorm.cyber_steed_upgrade_installed");
                }
            }
        }
        Action::Dismantle => {
            let mut removed = false;
            for (module, item) in [("turret", "sonic_turret"), ("battery", "battery"), ("overdrive", "speed"), ("cargo", "cargo")] {
                if memory.flag(module) {
                    memory.set_flag(module, false);
                    removed = true;
                    if let Some(stack) = item_stack(host, &format!("sandstorm:steed_upgrade_{item}"), 1) {
                        let _ = entity.spawn_at_location(host, stack, 0.5);
                    }
                    if module == "cargo" {
                        crate::steed_cargo::spill(host, entity, memory);
                    }
                }
            }
            feedback(host, "minecraft:block.smithing_table.use");
            let outcome = if removed { "upgrades_dismantled" } else { "no_upgrades" };
            tell(host, player, &format!("message.sandstorm.cyber_steed_{outcome}"));
        }
        Action::ToggleSit => {
            let sitting = !memory.flag("sitting");
            memory.set_flag("sitting", sitting);
            let servo = if sitting { "retract" } else { "expand" };
            feedback(host, &format!("sandstorm:entity.cyber_companion.servo_{servo}"));
            if species == Species::CyberHound {
                tell(host, player, if sitting { "message.sandstorm.cyber_hound_standby" } else { "message.sandstorm.cyber_hound_active" });
            }
            if species == Species::CyberSteed {
                tell(host, player, if sitting { "message.sandstorm.cyber_steed_standby" } else { "message.sandstorm.cyber_steed_active" });
            }
            feedback(host, "minecraft:block.piston.contract");
        }
        Action::Mount => {
            memory.set_flag("sitting", false);
            player.entity().start_riding(host, entity, true);
        }
        Action::Nothing => {}
    }
}

pub fn on_interact(side: HostSide, event: &mut EntityInteractEvent<'_>) -> Option<InteractionResult> {
    let species = Species::from_id(event.kind)?;
    if event.hand != Hand::Main {
        return None;
    }
    let HostSide::Server(host) = side else { return None };
    let entity = host.entity(u32::try_from(event.entity).ok()?)?;
    let player = host.acting_player()?;
    let item = item_id(host, event.stack);
    let sneaking = player.entity().is_shift_key_down(host) == Some(true);
    let mut memory = load(host, entity)?;
    let used = Use { species, entity, player, hand: event.hand, item: &item, sneaking };
    if ent2_companions::interact(host, &used, &mut memory)
        || ent2_workers::interact(host, &used, &mut memory)
        || ent2_wild::interact(host, &used, &mut memory)
    {
        store(host, entity, memory);
        return Some(InteractionResult::Success);
    }
    let ridden = entity.is_vehicle(host) == Some(true);
    let action = decide(species, &item, sneaking, state_of(&memory, Some(player.uuid()), ridden));
    if action == Action::Nothing {
        let key = refusal(species, &item, state_of(&memory, Some(player.uuid()), ridden))?;
        tell(host, player, key);
        if key == "message.sandstorm.cyber_steed_requires_override"
            && let Some(level) = player.level(host)
            && let Some(at) = entity.position(host)
        {
            level.play_sound(host, "minecraft:entity.iron_golem.attack", at, SoundSource::Neutral, 0.9, 1.4);
        }
        return Some(InteractionResult::Success);
    }
    if action == Action::Override {
        crate::neural_lance::begin(host, player.entity(), entity, event.hand);
        return Some(InteractionResult::Success);
    }
    apply(host, species, entity, player, event.hand, action, &mut memory);
    store(host, entity, memory);
    Some(InteractionResult::Success)
}

#[cfg(test)]
mod entity_interaction_rules {
    use super::*;

    const WILD: Target = Target { owned: false, mine: false, deactivated: false, ridden: false };
    const MINE: Target = Target { owned: true, mine: true, deactivated: false, ridden: false };

    #[test]
    fn reprogrammer_tames_only_wild_companions() {
        assert_eq!(decide(Species::CyberSteed, "sandstorm:reprogrammer_tool", false, WILD), Action::Tame);
        assert_eq!(decide(Species::CyberSteed, "sandstorm:reprogrammer_tool", false, MINE), Action::Nothing);
        assert_eq!(decide(Species::CyberMole, "sandstorm:reprogrammer_tool", false, WILD), Action::Nothing);
    }

    #[test]
    fn deactivated_steed_only_takes_scrap() {
        let broken = Target { deactivated: true, ..WILD };
        assert_eq!(decide(Species::CyberSteed, "sandstorm:scrap_metal", false, broken), Action::Repair);
        assert_eq!(decide(Species::CyberSteed, "", false, broken), Action::Nothing);
    }

    #[test]
    fn steed_owner_rides_sits_and_upgrades() {
        assert_eq!(decide(Species::CyberSteed, "", false, MINE), Action::Mount);
        assert_eq!(decide(Species::CyberSteed, "", true, MINE), Action::ToggleSit);
        assert_eq!(decide(Species::CyberSteed, "sandstorm:steed_upgrade_speed", false, MINE), Action::Upgrade("overdrive"));
        assert_eq!(decide(Species::CyberSteed, "", false, WILD), Action::Nothing);
    }

    #[test]
    fn hostile_machines_are_ridden_only_after_override() {
        assert_eq!(decide(Species::Glinthawk, "", false, WILD), Action::Nothing);
        assert_eq!(decide(Species::Glinthawk, "sandstorm:neural_override_lance", false, WILD), Action::Override);
        assert_eq!(decide(Species::Glinthawk, "", false, MINE), Action::Mount);
    }

    #[test]
    fn megazord_takes_modules_before_a_pilot() {
        assert_eq!(decide(Species::Megazord, "sandstorm:megazord_flight_module", false, WILD), Action::Module("flight"));
        assert_eq!(decide(Species::Megazord, "", false, WILD), Action::Mount);
        assert_eq!(decide(Species::Megazord, "", false, Target { ridden: true, ..WILD }), Action::Nothing);
    }
}
