use crate::item_fx as fx;
use crate::more_common as common;
use crate::more_traps::{self, Cause, Trap};
use mod_api::{HostSide, InteractionResult, ItemPart, LevelRef, Registrar, ServerHost, Text, UseItemEvent, UseOnEvent};
use std::collections::HashMap;
use std::sync::{LazyLock, Mutex};

pub const DETONATOR: &str = "sandstorm:tactical_detonator";
pub const DISARMER: &str = "sandstorm:trap_disarmer_kit";
const TRAPDOOR: &str = "sandstorm:collapsible_trapdoor";
const MAX_LINKS: usize = 8;
const RANGE: i64 = 64;

type Links = HashMap<u128, Vec<(String, [i32; 3])>>;

static LINKS: LazyLock<Mutex<Links>> = LazyLock::new(Mutex::default);

pub fn reset() {
    common::lock(&LINKS).clear();
}

pub fn is_triggerable(block: &str) -> bool {
    block == TRAPDOOR
        || Trap::from_block(block).is_some_and(|trap| {
            matches!(
                trap,
                Trap::Singularity
                    | Trap::Shock
                    | Trap::Vent
                    | Trap::CryoMine
                    | Trap::Decoy
                    | Trap::Ejector
                    | Trap::Mirage
                    | Trap::Snare
            )
        })
}

pub fn is_disarmable(block: &str) -> bool {
    matches!(block, TRAPDOOR | "sandstorm:nanite_quicksand" | "sandstorm:neurotoxic_spikes")
        || Trap::from_block(block).is_some_and(|trap| !matches!(trap, Trap::SpikeWall | Trap::Sprayer))
}

pub fn toggle_link(links: &mut Vec<(String, [i32; 3])>, entry: (String, [i32; 3])) -> bool {
    if let Some(index) = links.iter().position(|held| *held == entry) {
        links.remove(index);
        return false;
    }
    if links.len() >= MAX_LINKS {
        links.remove(0);
    }
    links.push(entry);
    true
}

fn detonate(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3]) -> bool {
    let id = common::block_id(host, level, pos);
    if id == TRAPDOOR {
        if common::prop(host, level, pos, "open") == "true" {
            return false;
        }
        common::set(host, level, pos, "open", "true");
        crate::block_contact::close_trapdoor_later(level, pos);
        common::sound(host, level, pos, "block.iron_trapdoor.open", 1.0, 1.0);
        return true;
    }
    let Some(trap) = Trap::from_block(&id).filter(|_| is_triggerable(&id)) else {
        return false;
    };
    more_traps::fire(host, level, pos, trap, Cause::Use, None)
}

fn tell(host: &mut dyn ServerHost, player: u128, key: &str) {
    if let Some(player) = host.player(player) {
        let _ = player.tell(host, Text::translate(key, Vec::new()));
    }
}

#[derive(Clone, Copy)]
pub enum Kit {
    Detonator,
    Disarmer,
}

pub struct KitPart(pub Kit);

#[mod_api::horizon_part]
impl ItemPart for KitPart {
    fn use_on(&self, host: HostSide, event: &mut UseOnEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };
        let player = host.player(event.player)?;
        let level = player.level(host)?;
        let id = common::block_id(host, level, event.pos);
        match self.0 {
            Kit::Detonator => {
                if player.entity().is_shift_key_down(host) != Some(true) || !is_triggerable(&id) {
                    return None;
                }
                let entry = (level.dimension_id().to_owned(), event.pos);
                let linked = toggle_link(common::lock(&LINKS).entry(event.player).or_default(), entry);
                let key = if linked { "message.sandstorm.detonator_linked" } else { "message.sandstorm.detonator_unlinked" };
                tell(host, event.player, key);
                common::sound(host, level, event.pos, "ui.button.click", 0.8, 1.5);
            }
            Kit::Disarmer => {
                if !is_disarmable(&id) {
                    return None;
                }
                if let Some(stack) = fx::new_stack(host, &id, 1) {
                    let _ = level.pop_resource(host, event.pos, stack);
                }
                level.remove_block(host, event.pos, false);
                if let Some(living) = host.living(player.entity()) {
                    living.hurt_and_break(host, fx::hand_slot(event.hand), 1);
                }
                tell(host, event.player, "message.sandstorm.trap_disarmed");
                common::sound(host, level, event.pos, "block.copper.break", 0.9, 1.4);
                common::particles(host, level, "scrape", fx::center(event.pos), [0.25; 3], 0.05, 12);
            }
        }
        Some(InteractionResult::Success)
    }

    fn use_item(&self, host: HostSide, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        if !matches!(self.0, Kit::Detonator) {
            return None;
        }
        let HostSide::Server(host) = host else {
            return Some(InteractionResult::Success);
        };
        let links = common::lock(&LINKS).get(&event.player).cloned().unwrap_or_default();
        if links.is_empty() {
            tell(host, event.player, "message.sandstorm.detonator_empty");
            return Some(InteractionResult::Pass);
        }
        let player = host.player(event.player)?;
        let level = player.level(host)?;
        let here = fx::block_of(player.entity().position(host)?);
        let mut fired = 0;
        for (dimension, pos) in links {
            let square: i64 = (0..3).map(|axis| i64::from(pos[axis] - here[axis]).pow(2)).sum();
            if dimension == level.dimension_id()
                && square <= RANGE * RANGE
                && level.is_loaded(host, pos)
                && detonate(host, level, pos)
            {
                fired += 1;
            }
        }
        if fired == 0 {
            tell(host, event.player, "message.sandstorm.detonator_out_of_range");
            return Some(InteractionResult::Pass);
        }
        common::sound(host, level, here, "block.note_block.chime", 1.0, 1.8);
        tell(host, event.player, "message.sandstorm.detonator_fired");
        player.set_item_cooldown(host, DETONATOR, 20);
        Some(InteractionResult::Success)
    }
}

pub fn register(r: &mut dyn Registrar) {
    for (item, kit) in [(DETONATOR, Kit::Detonator), (DISARMER, Kit::Disarmer)] {
        let key = r.item_key(item);
        r.item_part(key, KitPart(kit));
    }
}

#[cfg(test)]
mod more_trap_tools_rules {
    use super::*;

    #[test]
    fn links_toggle_and_keep_only_the_newest_eight() {
        let mut links = Vec::new();
        for x in 0..10 {
            assert!(toggle_link(&mut links, (String::new(), [x, 0, 0])));
        }
        assert_eq!(links.len(), 8);
        assert_eq!(links[0].1, [2, 0, 0]);
        assert!(!toggle_link(&mut links, (String::new(), [9, 0, 0])));
        assert_eq!(links.len(), 7);
    }

    #[test]
    fn the_jaw_is_disarmed_but_not_remotely_triggered() {
        assert!(is_disarmable("sandstorm:serrated_jaw_trap"));
        assert!(!is_triggerable("sandstorm:serrated_jaw_trap"));
        assert!(is_triggerable(TRAPDOOR));
        assert!(!is_disarmable("sandstorm:cryo_sprayer"));
    }
}
