use crate::item_fx as fx;
use mod_api::{BlockPart, BlockUpdateFlags, LevelWriteHost, RandomTickEvent, Registrar};

const FACINGS: [(&str, [i32; 3]); 6] = [
    ("down", [0, -1, 0]),
    ("up", [0, 1, 0]),
    ("north", [0, 0, -1]),
    ("south", [0, 0, 1]),
    ("west", [-1, 0, 0]),
    ("east", [1, 0, 0]),
];
const SANDS: [&str; 2] = ["minecraft:sand", "minecraft:red_sand"];
const GRASS: &str = "sandstorm:xeno_grass_block";

fn pick<T: Copy>(options: &[T], roll: f64) -> T {
    options[((roll * options.len() as f64) as usize).min(options.len() - 1)]
}

fn moved(pos: [i32; 3], by: [i32; 3]) -> [i32; 3] {
    [pos[0] + by[0], pos[1] + by[1], pos[2] + by[2]]
}

fn name_at(level: &dyn LevelWriteHost, pos: [i32; 3]) -> String {
    level.block_state(pos).and_then(|state| level.state_block(state)).unwrap_or_default().to_owned()
}

fn place(level: &mut dyn LevelWriteHost, pos: [i32; 3], name: &str) {
    if let Some(state) = level.block_state_id(name) {
        level.set_block(pos, state, BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS);
    }
}

fn source_water(level: &dyn LevelWriteHost, pos: [i32; 3]) -> bool {
    level.block_state(pos).is_some_and(|state| {
        level.state_block(state) == Some("minecraft:water") && level.state_property(state, "level") == Some("0")
    })
}

struct BuddingQuartz;

#[mod_api::horizon_part]
impl BlockPart for BuddingQuartz {
    fn random_tick(&self, level: &mut dyn LevelWriteHost, event: &mut RandomTickEvent) -> mod_api::Flow {
        if fx::random_unit() < 0.2 {
            let (facing, step) = pick(&FACINGS, fx::random_unit());
            let target = moved([event.pos.x, event.pos.y, event.pos.z], step);
            let water = source_water(level, target);
            if water || name_at(level, target).ends_with("air") {
                let cluster = format!("sandstorm:piezo_quartz_cluster[facing={facing},waterlogged={water}]");
                place(level, target, &cluster);
            }
        }
        mod_api::Flow::Continue
    }
}

struct XenoGrass;

#[mod_api::horizon_part]
impl BlockPart for XenoGrass {
    fn random_tick(&self, level: &mut dyn LevelWriteHost, event: &mut RandomTickEvent) -> mod_api::Flow {
        let pos = [event.pos.x, event.pos.y, event.pos.z];
        let below = moved(pos, [0, -1, 0]);
        if SANDS.contains(&name_at(level, below).as_str()) {
            place(level, below, "minecraft:dirt");
        }
        if fx::random_unit() < 0.25 {
            let target = moved(pos, pick(&FACINGS[2..], fx::random_unit()).1);
            if SANDS.contains(&name_at(level, target).as_str())
                && level.raw_brightness(moved(target, [0, 1, 0]), 0) >= 9
            {
                place(level, target, GRASS);
            }
        }
        mod_api::Flow::Continue
    }
}

pub fn register(r: &mut dyn Registrar) {
    let key = r.block_key("sandstorm:budding_piezo_quartz");
    r.block_part(key, BuddingQuartz);
    let key = r.block_key(GRASS);
    r.block_part(key, XenoGrass);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_roll_picks_every_option_and_stays_in_range() {
        assert_eq!(pick(&[1, 2, 3, 4], 0.0), 1);
        assert_eq!(pick(&[1, 2, 3, 4], 0.75), 4);
        assert_eq!(pick(&[1, 2, 3, 4], 1.0), 4);
    }
}
