use crate::entity_world;
use crate::item_fx as fx;
use crate::item_suit;
use crate::more_common as common;
use mod_api::{
    EntityInteractEvent, EntityRef, Hand, HostSide, InteractionResult, ItemPart, LevelRef, PlayerRef, Registrar,
    ServerHost, Text, UseItemEvent, UseOnEvent,
};
use std::collections::HashMap;
use std::sync::{LazyLock, Mutex};

pub const UPLINK: &str = "sandstorm:cybernetic_command_uplink";
pub const REPROGRAMMER: &str = "sandstorm:reprogrammer_tool";
const HACK_COST: i64 = 3500;
const IMMUNE: [&str; 3] = ["sandstorm:warden_android", "sandstorm:megazord", "sandstorm:apex_sandworm"];

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Mode {
    #[default]
    Mining,
    Building,
    Harvesting,
    Patrol,
    MoveOrder,
}

impl Mode {
    pub fn next(self) -> Mode {
        match self {
            Self::Mining => Self::Building,
            Self::Building => Self::Harvesting,
            Self::Harvesting => Self::Patrol,
            Self::Patrol => Self::MoveOrder,
            Self::MoveOrder => Self::Mining,
        }
    }

    pub fn id(self) -> &'static str {
        match self {
            Self::Mining => "mining",
            Self::Building => "building",
            Self::Harvesting => "harvesting",
            Self::Patrol => "patrol",
            Self::MoveOrder => "move_order",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Selection {
    pub mode: Mode,
    pub first: Option<[i32; 3]>,
    pub second: Option<[i32; 3]>,
}

impl Selection {
    pub fn mark(&mut self, pos: [i32; 3]) -> Option<[i32; 3]> {
        match (self.first, self.second) {
            (Some(first), None) => {
                self.second = Some(pos);
                Some(std::array::from_fn(|axis| (pos[axis] - first[axis]).abs() + 1))
            }
            _ => {
                self.first = Some(pos);
                self.second = None;
                None
            }
        }
    }
}

static SELECTIONS: LazyLock<Mutex<HashMap<u128, Selection>>> = LazyLock::new(Mutex::default);

pub fn reset() {
    common::lock(&SELECTIONS).clear();
}

pub fn selection(player: u128) -> Selection {
    common::lock(&SELECTIONS).get(&player).copied().unwrap_or_default()
}

fn remember(player: u128, value: Selection) {
    common::lock(&SELECTIONS).insert(player, value);
}

fn say(host: &mut dyn ServerHost, player: PlayerRef, key: &str, arguments: Vec<Text>) {
    let _ = player.tell(host, Text::translate(key, arguments));
}

fn numbers(values: &[i32]) -> Vec<Text> {
    values.iter().map(|value| Text::literal(value.to_string())).collect()
}

fn click_sound(host: &mut dyn ServerHost, player: PlayerRef, level: LevelRef, id: &str, pitch: f32) {
    if let Some(at) = player.entity().position(host) {
        fx::sound(host, level, at, &format!("minecraft:{id}"), 0.9, pitch);
    }
}

fn switch_mode(host: &mut dyn ServerHost, player: PlayerRef, level: LevelRef) {
    let mut held = selection(player.uuid());
    held.mode = held.mode.next();
    remember(player.uuid(), held);
    click_sound(host, player, level, "ui.button.click", 1.2);
    let name = Text::translate(format!("telemetry.sandstorm.uplink_mode.{}", held.mode.id()), Vec::new());
    say(host, player, "telemetry.sandstorm.uplink_mode_switched", vec![name]);
}

pub fn is_cyborg(kind: &str) -> bool {
    kind.starts_with("sandstorm:cyborg_")
}

fn owned_cyborgs(host: &mut dyn ServerHost, player: PlayerRef, level: LevelRef) -> Vec<EntityRef> {
    let Some(at) = player.entity().position(host) else {
        return Vec::new();
    };
    let found: Vec<EntityRef> = fx::around(host, level, at, 64.0, None)
        .into_iter()
        .map(|(entity, _)| entity)
        .filter(|entity| is_cyborg(&fx::kind_id(host, *entity)))
        .collect();
    found
        .into_iter()
        .filter(|entity| {
            entity_world::load(host, *entity).and_then(|memory| memory.uuid("owner")) == Some(player.uuid())
        })
        .collect()
}

pub struct UplinkPart;

#[mod_api::horizon_part]
impl ItemPart for UplinkPart {
    fn use_item(&self, host: HostSide, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };
        let player = host.player(event.player)?;
        let level = player.level(host)?;
        if player.entity().is_shift_key_down(host) == Some(true) {
            switch_mode(host, player, level);
            return Some(InteractionResult::Success);
        }
        let mut held = selection(event.player);
        if held.first.is_none() && held.second.is_none() {
            return None;
        }
        held.first = None;
        held.second = None;
        remember(event.player, held);
        click_sound(host, player, level, "ui.button.click", 0.8);
        say(host, player, "telemetry.sandstorm.uplink_zone_cleared", Vec::new());
        Some(InteractionResult::Success)
    }

    fn use_on(&self, host: HostSide, event: &mut UseOnEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return Some(InteractionResult::Success);
        };
        let player = host.player(event.player)?;
        let level = player.level(host)?;
        if player.entity().is_shift_key_down(host) == Some(true) {
            switch_mode(host, player, level);
            return Some(InteractionResult::Success);
        }
        let mut held = selection(event.player);
        let [x, y, z] = event.pos;
        if held.mode == Mode::MoveOrder {
            let cyborgs = owned_cyborgs(host, player, level);
            let at = [f64::from(x) + 0.5, f64::from(y) + 1.0, f64::from(z) + 0.5];
            for cyborg in &cyborgs {
                if let Some(mob) = host.mob(*cyborg) {
                    mob.move_to(host, at, 1.2);
                }
            }
            click_sound(host, player, level, "block.note_block.bell", 1.6);
            crate::gap2_world::move_ordered(host, event.player, event.pos);
            let count = i32::try_from(cyborgs.len()).unwrap_or(i32::MAX);
            say(host, player, "telemetry.sandstorm.uplink_move_command", numbers(&[count, x, y, z]));
            return Some(InteractionResult::Success);
        }
        match held.mark(event.pos) {
            Some(size) => {
                click_sound(host, player, level, "block.note_block.bell", 1.8);
                say(host, player, "telemetry.sandstorm.uplink_zone_configured", numbers(&size));
            }
            None => {
                click_sound(host, player, level, "block.note_block.chime", 1.4);
                say(host, player, "telemetry.sandstorm.uplink_corner_a_set", numbers(&[x, y, z]));
            }
        }
        remember(event.player, held);
        Some(InteractionResult::Success)
    }
}

fn assign(host: &mut dyn ServerHost, player: PlayerRef, cyborg: EntityRef) -> Option<InteractionResult> {
    let held = selection(player.uuid());
    let mut memory = entity_world::load(host, cyborg)?;
    if memory.uuid("owner").is_none() {
        memory.set_uuid("owner", player.uuid());
    }
    if let (Some(first), Some(second)) = (held.first, held.second) {
        for (name, corner) in [("zone_a", first), ("zone_b", second)] {
            for (axis, value) in ["x", "y", "z"].iter().zip(corner) {
                memory.set(&format!("{name}_{axis}"), i64::from(value));
            }
        }
        memory.set("routine", if held.mode == Mode::Patrol { 2 } else { 0 });
        say(host, player, "telemetry.sandstorm.uplink_zone_assigned", Vec::new());
        if let Some(level) = player.level(host) {
            click_sound(host, player, level, "block.note_block.pling", 1.5);
        }
    }
    entity_world::store(host, cyborg, memory);
    Some(InteractionResult::Success)
}

pub fn hack_chance(max_health: f64) -> f64 {
    (0.24 - (max_health / 250.0) * 0.16).max(0.04)
}

fn hack(host: &mut dyn ServerHost, player: PlayerRef, target: EntityRef, kind: &str) -> Option<InteractionResult> {
    let living = host.living(target)?;
    if IMMUNE.contains(&kind) {
        let text = Text::translate("message.sandstorm.reprogrammer_immune_target", Vec::new());
        let _ = player.action_bar(host, text);
        return Some(InteractionResult::Fail);
    }
    if player.has_item_cooldown(host, REPROGRAMMER) == Some(true) {
        return Some(InteractionResult::Fail);
    }
    if !item_suit::consume(host, player, HACK_COST) {
        let text = Text::translate("message.sandstorm.reprogrammer_insufficient_power", Vec::new());
        let _ = player.action_bar(host, text);
        return Some(InteractionResult::Fail);
    }
    let level = player.level(host)?;
    let at = target.position(host)?;
    let middle = [at[0], at[1] + 0.8, at[2]];
    let success = fx::random_unit() < hack_chance(f64::from(living.max_health(host).unwrap_or(20.0)));
    if success {
        let enemies: Vec<_> = fx::around(host, level, at, 16.0, Some(target))
            .into_iter()
            .filter(|(entity, _)| entity.id() != player.entity().id() && fx::is_hostile(host, *entity))
            .collect();
        if let Some(mob) = host.mob(target) {
            let pick = (fx::random_unit() * enemies.len() as f64) as usize;
            mob.set_target(host, enemies.get(pick).map(|entry| entry.1));
        }
        fx::effect(host, living, "strength", 1200, 0);
        fx::effect(host, living, "regeneration", 400, 0);
        common::particles(host, level, "happy_villager", middle, [0.4, 0.5, 0.4], 0.1, 30);
        common::particles(host, level, "electric_spark", middle, [0.3, 0.4, 0.3], 0.08, 20);
        fx::sound(host, level, at, "minecraft:block.beacon.activate", 1.0, 1.6);
    } else {
        let owner = host.living(player.entity());
        if let Some(mob) = host.mob(target) {
            mob.set_target(host, owner);
        }
        fx::effect(host, living, "speed", 80, 0);
        common::particles(host, level, "smoke", middle, [0.3; 3], 0.05, 15);
        fx::sound(host, level, at, "minecraft:entity.shulker.bullet.hit", 1.0, 0.7);
        player.set_item_cooldown(host, REPROGRAMMER, 100);
    }
    let key = if success {
        "message.sandstorm.reprogrammer_hack_success"
    } else {
        "message.sandstorm.reprogrammer_hack_failed"
    };
    let _ = player.action_bar(host, Text::translate(key, Vec::new()));
    Some(InteractionResult::Success)
}

pub fn interact(host: &mut dyn ServerHost, event: &EntityInteractEvent<'_>) -> Option<InteractionResult> {
    if event.hand != Hand::Main {
        return None;
    }
    let item = fx::item_id(host, event.stack?);
    let uplink = item == UPLINK && is_cyborg(event.kind);
    let tameable = ["sandstorm:cyber_hound", "sandstorm:cyber_mole", "sandstorm:cyber_steed", "sandstorm:scavenger_vulture"];
    let hostile = item == REPROGRAMMER
        && !tameable.contains(&event.kind)
        && (IMMUNE.contains(&event.kind) || host.entity_type_is_enemy(event.kind));
    if !uplink && !hostile {
        return None;
    }
    let target = host.entity(u32::try_from(event.entity).ok()?)?;
    let player = host.acting_player()?;
    if uplink {
        assign(host, player, target)
    } else {
        hack(host, player, target, event.kind)
    }
}

pub fn register(r: &mut dyn Registrar) {
    let key = r.item_key(UPLINK);
    r.item_part(key, UplinkPart);
}

#[cfg(test)]
mod more_uplink_rules {
    use super::*;

    #[test]
    fn the_modes_cycle_through_all_five() {
        let mut mode = Mode::Mining;
        for expected in ["building", "harvesting", "patrol", "move_order", "mining"] {
            mode = mode.next();
            assert_eq!(mode.id(), expected);
        }
    }

    #[test]
    fn two_marks_measure_a_zone_and_a_third_restarts() {
        let mut held = Selection::default();
        assert_eq!(held.mark([0, 0, 0]), None);
        assert_eq!(held.mark([2, -1, 0]), Some([3, 2, 1]));
        assert_eq!(held.mark([5, 5, 5]), None);
        assert_eq!(held.second, None);
    }

    #[test]
    fn tougher_machines_are_harder_to_hack() {
        assert!(hack_chance(20.0) > hack_chance(100.0));
        assert_eq!(hack_chance(1000.0), 0.04);
    }
}
