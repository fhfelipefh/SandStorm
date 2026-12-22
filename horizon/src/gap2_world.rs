use crate::event_world::{self, block_id, offset};
use crate::gap2_overlay::{self as overlay, Shape};
use crate::more_uplink::{self, Mode, Selection};
use mod_api::{
    AttributeModifier, AttributeOperation, Hand, Identifier, LevelRef, ModifierLifetime, PlayerRef, ServerHost,
};
use std::sync::{Mutex, PoisonError};

const REACH_ID: &str = "sandstorm:megazord_pilot_block_reach";
const REACH_BONUS: f64 = 8.0;
const REACH: &str = "minecraft:block_interaction_range";
const MARK_TICKS: i64 = 100;
const SETTLE_LIMIT: usize = 4096;
const OVERLAY_KEY: u64 = 1 << 60;

static MOVE_MARKS: Mutex<Vec<(u128, [i32; 3], i64)>> = Mutex::new(Vec::new());

pub fn reset() {
    MOVE_MARKS.lock().unwrap_or_else(PoisonError::into_inner).clear();
}

pub fn move_ordered(host: &dyn ServerHost, player: u128, target: [i32; 3]) {
    let now = event_world::overworld(host).and_then(|level| level.game_time(host)).unwrap_or(0);
    let mut marks = MOVE_MARKS.lock().unwrap_or_else(PoisonError::into_inner);
    marks.retain(|mark| mark.0 != player);
    marks.push((player, target, now + MARK_TICKS));
}

pub fn falls(id: &str) -> bool {
    matches!(
        id,
        "minecraft:sand"
            | "minecraft:red_sand"
            | "minecraft:gravel"
            | "minecraft:suspicious_sand"
            | "minecraft:suspicious_gravel"
    ) || id.ends_with("_concrete_powder")
}

pub fn settle(host: &mut dyn ServerHost, level: LevelRef, edited: &[[i32; 3]]) {
    let mut ticked = 0;
    for pos in edited {
        for at in [*pos, offset(*pos, 0, 1, 0)] {
            if ticked >= SETTLE_LIMIT {
                return;
            }
            let loose = block_id(host, level, at).is_some_and(|id| falls(&id));
            if loose && event_world::is_air(host, level, offset(at, 0, -1, 0)) && level.block_tick(host, at) {
                ticked += 1;
            }
        }
    }
}

fn watchers(host: &mut dyn ServerHost, level: LevelRef, at: [f64; 3]) -> Vec<PlayerRef> {
    event_world::players(host)
        .into_iter()
        .filter(|player| player.level(host) == Some(level))
        .filter(|player| {
            player.entity().position(host).is_some_and(|here| {
                (0..3).map(|axis| (here[axis] - at[axis]).powi(2)).sum::<f64>() < 128.0 * 128.0
            })
        })
        .collect()
}

pub fn sphere(serial: u64, mode: u8, collapsing: bool, at: [f64; 3]) -> (u64, Shape) {
    let (radius, core, shell) = match mode {
        2 => (0.82, 0xFAF5_D2FF, 0x709B_30FF),
        1 => (0.48, 0xFAFF_DCFF, 0x60FF_234B),
        _ => (0.48, 0xFADC_FAFF, 0x6000_BEFF),
    };
    let radius = if collapsing && mode != 2 { 0.68 } else { radius };
    let lift = if mode == 2 { 0.55 } else { 0.45 };
    ((2 << 60) | serial, Shape::Sphere { at: [at[0], at[1] + lift, at[2]], radius, core, shell })
}

pub fn show_sphere(host: &mut dyn ServerHost, level: LevelRef, serial: u64, mode: u8, collapsing: bool, at: [f64; 3]) {
    let players = watchers(host, level, at);
    let (key, shape) = sphere(serial, mode, collapsing, at);
    overlay::send(host, &players, key, 3, &[shape]);
}

pub fn welding_shapes(from: [f64; 3], to: [f64; 3]) -> Vec<Shape> {
    let line = |from, to, argb, width| Shape::Line { from, to, argb, width };
    vec![
        line(from, to, 0xFFFF_6E1E, 3.0),
        line(from, to, 0xC8FF_F0B4, 1.0),
        line([to[0] - 0.35, to[1], to[2]], [to[0] + 0.35, to[1], to[2]], 0xC8FF_6400, 2.0),
        line([to[0], to[1], to[2] - 0.35], [to[0], to[1], to[2] + 0.35], 0xC8FF_6400, 2.0),
    ]
}

pub fn show_welding(host: &mut dyn ServerHost, level: LevelRef, drone: u32, from: [f64; 3], to: [f64; 3]) {
    let players = watchers(host, level, from);
    overlay::send(host, &players, (3 << 60) | u64::from(drone), 4, &welding_shapes(from, to));
}

fn pilot_reach(host: &mut dyn ServerHost, player: PlayerRef) {
    let entity = player.entity();
    let piloting = entity.vehicle(host).is_some_and(|mount| {
        event_world::kind_of(host, mount).as_deref() == Some("sandstorm:megazord")
            && mount.passengers(host).and_then(|riders| riders.first().copied()).is_some_and(|first| first.id() == entity.id())
    });
    let (Some(living), Ok(id)) = (host.living(entity), Identifier::parse(REACH_ID)) else { return };
    if piloting {
        let modifier = AttributeModifier::new(id, REACH_BONUS, AttributeOperation::AddValue);
        living.replace_attribute_modifier(host, REACH, modifier, ModifierLifetime::Transient);
    } else {
        living.remove_attribute_modifier(host, REACH, &id);
    }
}

fn mode_color(mode: Mode) -> u32 {
    match mode {
        Mode::Mining => 0x00E5FF,
        Mode::Building => 0xFFAB00,
        Mode::Harvesting => 0x00E676,
        Mode::Patrol => 0xFF1744,
        Mode::MoveOrder => 0xFFFFFF,
    }
}

pub fn zone_shapes(held: Selection) -> Vec<Shape> {
    let argb = 0xC800_0000 | mode_color(held.mode);
    let mut shapes = Vec::new();
    let name = held.mode.id().to_uppercase();
    match (held.first, held.second) {
        (Some(first), Some(second)) => {
            let low: [i32; 3] = std::array::from_fn(|axis| first[axis].min(second[axis]));
            let high: [i32; 3] = std::array::from_fn(|axis| first[axis].max(second[axis]) + 1);
            let size: [i32; 3] = std::array::from_fn(|axis| high[axis] - low[axis]);
            let middle = [f64::from(low[0] + high[0]) * 0.5, f64::from(high[1]) + 0.8, f64::from(low[2] + high[2]) * 0.5];
            let total: i64 = size.iter().map(|axis| i64::from(*axis)).product();
            shapes.push(Shape::Zone { low: low.map(f64::from), high: high.map(f64::from), argb });
            shapes.push(Shape::Label { at: middle, argb: argb | 0xFF00_0000, text: format!("{name} ZONE") });
            let measure = format!("{} x {} x {} - {total} BLOCKS", size[0], size[1], size[2]);
            shapes.push(Shape::Label { at: [middle[0], middle[1] - 0.3, middle[2]], argb: 0xFFFF_FFFF, text: measure });
        }
        (Some(first), None) => {
            shapes.push(Shape::Preview { corner: first, argb });
            let at = [f64::from(first[0]) + 0.5, f64::from(first[1]) + 1.0, f64::from(first[2]) + 0.5];
            shapes.push(Shape::Line { from: at, to: [at[0], at[1] + 4.0, at[2]], argb: argb | 0xFF00_0000, width: 3.0 });
        }
        _ => {}
    }
    if held.mode == Mode::MoveOrder {
        shapes.push(Shape::Cursor { argb: 0xF0FF_FFFF });
    }
    shapes
}

fn holds_uplink(host: &mut dyn ServerHost, player: PlayerRef) -> bool {
    let Some(living) = host.living(player.entity()) else { return false };
    [Hand::Main, Hand::Off].into_iter().any(|hand| {
        living.hand_item(host, hand).is_some_and(|stack| stack.item().id(host) == more_uplink::UPLINK)
    })
}

fn uplink_visuals(host: &mut dyn ServerHost, player: PlayerRef, now: i64) {
    if !holds_uplink(host, player) {
        return;
    }
    let uuid = player.uuid();
    let mut shapes = zone_shapes(more_uplink::selection(uuid));
    let mark = MOVE_MARKS
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .iter()
        .find(|mark| mark.0 == uuid && mark.2 > now)
        .map(|mark| mark.1);
    if let Some([x, y, z]) = mark {
        let at = [f64::from(x) + 0.5, f64::from(y) + 1.01, f64::from(z) + 0.5];
        shapes.push(Shape::Line { from: at, to: [at[0], at[1] + 5.0, at[2]], argb: 0xC0FF_FFFF, width: 3.0 });
    }
    overlay::send(host, &[player], OVERLAY_KEY | (uuid as u64 & 0xFFFF_FFFF), 6, &shapes);
}

pub fn tick(host: &mut dyn ServerHost) {
    let now = event_world::overworld(host).and_then(|level| level.game_time(host)).unwrap_or(0);
    if now % 5 != 0 {
        return;
    }
    for player in event_world::players(host) {
        pilot_reach(host, player);
        uplink_visuals(host, player, now);
    }
}

#[cfg(test)]
mod gap2_world_rules {
    use super::*;

    #[test]
    fn a_finished_zone_is_boxed_and_measured() {
        let held = Selection { mode: Mode::Patrol, first: Some([0, 64, 0]), second: Some([2, 64, 1]) };
        let shapes = zone_shapes(held);
        assert!(matches!(shapes[0], Shape::Zone { low: [0.0, 64.0, 0.0], high: [3.0, 65.0, 2.0], .. }));
        assert!(matches!(&shapes[2], Shape::Label { text, .. } if text == "3 x 1 x 2 - 6 BLOCKS"));
        assert!(zone_shapes(Selection::default()).is_empty());
    }

    #[test]
    fn only_loose_blocks_fall() {
        assert!(falls("minecraft:sand"));
        assert!(falls("minecraft:white_concrete_powder"));
        assert!(!falls("minecraft:sandstone"));
    }
}
