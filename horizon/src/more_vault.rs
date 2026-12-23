use crate::item_fx as fx;
use crate::more_common as common;
use mod_api::{
    BlockPart, InteractionResult, LevelHost, LevelRef, LevelWriteHost, NeighborChangedV2Event, PlayerRef, Registrar,
    ServerHost, SetPlacedByEvent, StateForPlacementEvent, UseWithoutItemEvent,
};
use std::collections::HashSet;
use std::sync::Mutex;

pub const CONTROLLER: &str = "sandstorm:vault_door_controller";
pub const DUMMY: &str = "sandstorm:vault_door_dummy";

static SIGNALS: Mutex<Vec<(String, [i32; 3])>> = Mutex::new(Vec::new());

pub fn reset() {
    common::lock(&SIGNALS).clear();
}

fn right_of(facing: &str) -> [i32; 3] {
    match facing {
        "north" => [1, 0, 0],
        "east" => [0, 0, 1],
        "south" => [-1, 0, 0],
        _ => [0, 0, -1],
    }
}

pub fn part_position(controller: [i32; 3], facing: &str, col: i32, row: i32) -> [i32; 3] {
    let right = right_of(facing);
    let [x, y, z] = controller;
    [x + right[0] * (col - 1), y + row, z + right[2] * (col - 1)]
}

pub fn controller_position(part: [i32; 3], facing: &str, col: i32, row: i32) -> [i32; 3] {
    let right = right_of(facing);
    let [x, y, z] = part;
    [x - right[0] * (col - 1), y - row, z - right[2] * (col - 1)]
}

pub fn parts() -> impl Iterator<Item = (i32, i32)> {
    (0..=2).flat_map(|col| (0..=2).map(move |row| (col, row))).filter(|part| *part != (1, 0))
}

fn number(host: &dyn ServerHost, level: LevelRef, pos: [i32; 3], key: &str) -> i32 {
    common::prop(host, level, pos, key).parse().unwrap_or(1)
}

fn controller_of(host: &dyn ServerHost, level: LevelRef, pos: [i32; 3]) -> Option<[i32; 3]> {
    match common::block_id(host, level, pos).as_str() {
        CONTROLLER => Some(pos),
        DUMMY => {
            let facing = common::prop(host, level, pos, "facing");
            let col = number(host, level, pos, "col");
            let row = number(host, level, pos, "row");
            let found = controller_position(pos, &facing, col, row);
            (common::block_id(host, level, found) == CONTROLLER).then_some(found)
        }
        _ => None,
    }
}

fn apply(host: &mut dyn ServerHost, level: LevelRef, controller: [i32; 3], open: bool) {
    let value = if open { "true" } else { "false" };
    let facing = common::prop(host, level, controller, "facing");
    common::set(host, level, controller, "open", value);
    for (col, row) in parts() {
        let pos = part_position(controller, &facing, col, row);
        if common::block_id(host, level, pos) == DUMMY {
            common::set(host, level, pos, "open", value);
        }
    }
    let pitch = if open { 0.85 } else { 0.65 };
    common::sound(host, level, controller, "block.vault.open_shutter", 1.5, pitch);
    common::sound(host, level, controller, "block.iron_door.open", 1.0, pitch);
}

fn powered(host: &dyn ServerHost, level: LevelRef, controller: [i32; 3]) -> bool {
    let facing = common::prop(host, level, controller, "facing");
    level.has_neighbor_signal(host, controller)
        || parts().any(|(col, row)| level.has_neighbor_signal(host, part_position(controller, &facing, col, row)))
}

pub fn tick(host: &mut dyn ServerHost) {
    let signals = std::mem::take(&mut *common::lock(&SIGNALS));
    let mut seen = HashSet::new();
    for (dimension, pos) in signals {
        let Some(level) = host.level(&dimension) else {
            continue;
        };
        let Some(controller) = controller_of(host, level, pos) else {
            continue;
        };
        if !seen.insert((dimension, controller)) {
            continue;
        }
        let signal = powered(host, level, controller);
        if signal != (common::prop(host, level, controller, "powered") == "true") {
            common::set(host, level, controller, "powered", if signal { "true" } else { "false" });
            apply(host, level, controller, signal);
        }
    }
}

pub fn broke(host: &mut dyn ServerHost, player: PlayerRef, pos: [i32; 3], block: &str) {
    if block != CONTROLLER && block != DUMMY {
        return;
    }
    let Some(level) = player.level(host) else {
        return;
    };
    let Some(controller) = controller_of(host, level, pos) else {
        return;
    };
    let facing = common::prop(host, level, controller, "facing");
    for (col, row) in parts() {
        let part = part_position(controller, &facing, col, row);
        if part != pos && common::block_id(host, level, part) == DUMMY {
            level.remove_block(host, part, false);
        }
    }
    if pos != controller {
        let drop = player.is_creative(host) != Some(true);
        let _ = level.destroy_block(host, controller, drop, None, false);
    }
}

pub struct DoorPart {
    controller: bool,
}

#[mod_api::horizon_part]
impl BlockPart for DoorPart {
    fn state_for_placement(
        &self,
        level: &dyn LevelHost,
        event: &mut StateForPlacementEvent<'_>,
    ) -> Option<Option<mod_api::BlockState>> {
        if !self.controller {
            return None;
        }
        let origin = [event.context.pos.x, event.context.pos.y, event.context.pos.z];
        let blocked = ["north", "east"].into_iter().all(|facing| {
            parts().any(|(col, row)| {
                let target = part_position(origin, facing, col, row);
                let block = level.block_state(target).and_then(|state| level.state_block(state));
                !matches!(block, Some("minecraft:air" | "minecraft:cave_air"))
            })
        });
        blocked.then_some(None)
    }

    fn set_placed_by(&self, host: &mut dyn ServerHost, event: &mut SetPlacedByEvent<'_>) {
        if !self.controller {
            return;
        }
        common::face_placer(host, event, true);
        let level = event.level;
        let facing = common::prop(host, level, event.pos, "facing");
        let targets: Vec<_> = parts().map(|(col, row)| (col, row, part_position(event.pos, &facing, col, row))).collect();
        let free = targets
            .iter()
            .all(|(_, _, at)| matches!(common::block_id(host, level, *at).as_str(), "minecraft:air" | "minecraft:cave_air"));
        if !free {
            let _ = level.destroy_block(host, event.pos, true, None, false);
            return;
        }
        for (col, row, at) in targets {
            if common::set_named(host, level, at, DUMMY) {
                common::set(host, level, at, "facing", &facing);
                common::set(host, level, at, "col", &col.to_string());
                common::set(host, level, at, "row", &row.to_string());
            }
        }
        common::lock(&SIGNALS).push((level.dimension_id().to_owned(), event.pos));
    }

    fn neighbor_changed_v2(&self, _: &mut dyn LevelWriteHost, event: &mut NeighborChangedV2Event) {
        let mut signals = common::lock(&SIGNALS);
        if signals.len() < 1024 {
            signals.push((event.dimension.key().id().to_owned(), [event.pos.x, event.pos.y, event.pos.z]));
        }
    }

    fn use_without_item(&self, host: &mut dyn ServerHost, event: &mut UseWithoutItemEvent<'_>) -> Option<InteractionResult> {
        let player = host.player(event.click.player)?;
        let level = player.level(host)?;
        let controller = controller_of(host, level, event.click.pos)?;
        let open = common::prop(host, level, controller, "open") != "true";
        apply(host, level, controller, open);
        common::particles(host, level, "crit", fx::center(controller), [0.2; 3], 0.02, 4);
        Some(InteractionResult::Success)
    }
}

pub fn register(r: &mut dyn Registrar) {
    for (block, controller) in [(CONTROLLER, true), (DUMMY, false)] {
        let key = r.block_key(block);
        r.block_part(key, DoorPart { controller });
    }
}

#[cfg(test)]
mod more_vault_rules {
    use super::*;

    #[test]
    fn every_dummy_points_back_to_its_controller() {
        for facing in ["north", "east", "south", "west"] {
            for (col, row) in parts() {
                let pos = part_position([10, 64, -3], facing, col, row);
                assert_eq!(controller_position(pos, facing, col, row), [10, 64, -3]);
            }
        }
        assert_eq!(parts().count(), 8);
    }

    #[test]
    fn the_door_is_three_blocks_wide_across_the_facing() {
        assert_eq!(part_position([0, 0, 0], "north", 0, 0), [-1, 0, 0]);
        assert_eq!(part_position([0, 0, 0], "east", 2, 2), [0, 2, 1]);
    }
}
