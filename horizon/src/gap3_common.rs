use crate::proc_common::read_int;
use crate::ui2_canvas::{CYAN, Canvas, LINE};
use crate::ui_layout::split;
use mod_api::{Compound, LevelRef, LivingRef, PlayerRef, ServerHost, Tag, EntityRef};

pub const WIDTH: f32 = 176.0;
pub const HEIGHT: f32 = 166.0;
pub const INVENTORY: [f32; 2] = [8.0, 84.0];

pub fn frame(canvas: &mut Canvas<'_>) {
    canvas.chassis(WIDTH, HEIGHT);
    for [x, y] in [[1.0, 1.0], [WIDTH - 4.0, 1.0], [1.0, HEIGHT - 4.0], [WIDTH - 4.0, HEIGHT - 4.0]] {
        canvas.fill([x, y, 3.0, 3.0], CYAN);
    }
}

pub fn slots(canvas: &mut Canvas<'_>, positions: &[Option<[f32; 2]>]) {
    for at in positions.iter().flatten() {
        canvas.slot(*at, LINE);
    }
}

pub fn publish(values: &[i64]) -> Vec<i32> {
    values.iter().flat_map(|value| split(*value)).collect()
}

pub fn value(data: &[i32], index: usize) -> i64 {
    crate::ui_layout::join(data, index * 2)
}

pub fn flag(nbt: &Compound, key: &str) -> bool {
    read_int(nbt, key) != 0
}

pub fn text_of(nbt: &Compound, key: &str) -> String {
    match nbt.get(&key.into()) {
        Some(Tag::String(value)) => value.to_string_lossy().to_string(),
        _ => String::new(),
    }
}

pub fn living_in(
    host: &dyn ServerHost,
    level: LevelRef,
    low: [f64; 3],
    high: [f64; 3],
) -> Vec<(EntityRef, LivingRef)> {
    level
        .entities_in(host, low, high)
        .unwrap_or_default()
        .into_iter()
        .filter_map(|entity| host.living(entity).map(|living| (entity, living)))
        .filter(|(_, living)| living.health(host).unwrap_or(0.0) > 0.0)
        .collect()
}

pub fn players_in(
    host: &dyn ServerHost,
    level: LevelRef,
    low: [f64; 3],
    high: [f64; 3],
) -> Vec<(EntityRef, LivingRef, PlayerRef)> {
    living_in(host, level, low, high)
        .into_iter()
        .filter_map(|(entity, living)| living.player(host).map(|player| (entity, living, player)))
        .collect()
}

pub fn around(pos: [i32; 3], grow: f64) -> ([f64; 3], [f64; 3]) {
    (pos.map(|axis| f64::from(axis) - grow), pos.map(|axis| f64::from(axis) + 1.0 + grow))
}
