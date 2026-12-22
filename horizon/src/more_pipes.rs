use crate::more_common as common;
use mod_api::{
    BlockEntityPart, BlockEntityTickEvent, BlockEntityTicksEvent, BlockPart, Compound, Direction, FLUIDS, FluidResource, Host,
    HostTransaction, LevelRef, ModFluidTanks, Registrar, ServerHost,
};
use std::sync::Mutex;

pub const PIPES: [(&str, u32); 2] = [("smart_fluid_pipe", 13), ("fiberglass_chemical_pipe", 200)];
pub const CAPACITY: i32 = 1000;

static LAST_INPUT: &str = "lastDirection";

pub fn rate(block: &str) -> Option<u32> {
    let path = block.strip_prefix("sandstorm:")?;
    PIPES.iter().find(|entry| entry.0 == path).map(|entry| entry.1)
}

fn opposite(direction: Direction) -> Direction {
    match direction {
        Direction::Down => Direction::Up,
        Direction::Up => Direction::Down,
        Direction::North => Direction::South,
        Direction::South => Direction::North,
        Direction::West => Direction::East,
        _ => Direction::West,
    }
}

fn transfer(
    host: &mut dyn ServerHost,
    level: LevelRef,
    from: ([i32; 3], Option<Direction>),
    to: ([i32; 3], Option<Direction>),
    limit: u32,
) -> u32 {
    let Some(source) = level.capability(host, &FLUIDS, from.0, from.1) else {
        return 0;
    };
    let Some(target) = level.capability(host, &FLUIDS, to.0, to.1) else {
        return 0;
    };
    for slot in 0..source.size(host) {
        let available = source.amount(host, slot).min(limit);
        let Some(resource): Option<FluidResource> = source.resource(host, slot) else {
            continue;
        };
        if available == 0 {
            continue;
        }
        let moved = host.transaction(|host, tx| {
            let mut inserted = 0;
            for index in 0..target.size(host) {
                inserted += target.insert(host, tx, index, &resource, available - inserted);
            }
            if inserted == 0 || source.extract(host, tx, slot, &resource, inserted) != inserted {
                return Err(());
            }
            Ok(inserted)
        });
        if let Ok(moved) = moved {
            return moved;
        }
    }
    0
}

#[derive(Clone, Copy)]
pub struct PipePart;

#[mod_api::horizon_part]
impl BlockPart for PipePart {}

#[mod_api::horizon_part]
impl BlockEntityPart for PipePart {
    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        if rate(event.block).is_some() {
            event.ticks = true;
        }
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let dimension = host.dimension();
        if let Ok(mut pending) = PENDING.lock() {
            pending.push((dimension, event.pos));
        }
    }
}

static PENDING: Mutex<Vec<(&'static str, [i32; 3])>> = Mutex::new(Vec::new());

pub fn reset() {
    if let Ok(mut pending) = PENDING.lock() {
        pending.clear();
    }
}

pub fn tick(host: &mut dyn ServerHost) {
    let pipes = PENDING.lock().map(|mut pending| std::mem::take(&mut *pending)).unwrap_or_default();
    for (dimension, pos) in pipes {
        flow(host, dimension, pos);
    }
}

fn flow(host: &mut dyn ServerHost, dimension: &str, pos: [i32; 3]) {
    let Some(level) = host.level(dimension) else {
        return;
    };
    let block = common::block_id(host, level, pos);
    let Some(limit) = rate(&block) else {
        return;
    };
    let Some(entity) = host.block_entity(level, pos) else {
        return;
    };
    let data = entity.data(host).unwrap_or_default();
    let mut moved = 0;
    let before = crate::energy_nbt::read(&data, LAST_INPUT, -1);
    let mut received = before;
    for (index, (_, step, direction)) in common::DIRS.iter().enumerate() {
        let neighbor = common::along(pos, *step, 1);
        let side = opposite(*direction);
        let pipe = rate(&common::block_id(host, level, neighbor)).is_some();
        if !pipe {
            let drawn = transfer(host, level, (neighbor, Some(side)), (pos, None), limit);
            if drawn > 0 {
                received = index as i64;
                moved += drawn;
            }
        }
        if received != index as i64 {
            moved += transfer(host, level, (pos, None), (neighbor, Some(side)), limit);
        }
    }
    if received != before {
        let mut patch = Compound::new();
        crate::energy_nbt::write(&mut patch, LAST_INPUT, received);
        let _ = entity.merge_data(host, patch);
    }
    if moved > 0 && level.game_time(host).unwrap_or(0) % 40 == 0 {
        let at = crate::item_fx::center(pos);
        level.play_sound(host, "sandstorm:block.smart_fluid_pipe.flow", at, mod_api::SoundSource::Blocks, 0.15, 1.0);
    }
}

pub fn register(r: &mut dyn Registrar) {
    for (name, _) in PIPES {
        let key = r.block_key(&format!("sandstorm:{name}"));
        let mut tanks = ModFluidTanks::default();
        tanks.tanks = vec![CAPACITY];
        tanks.faces = std::array::from_fn(|_| vec![0]);
        tanks.inputs = vec![0];
        tanks.outputs = vec![0];
        r.block_fluids(&key, tanks);
        let kind = r.block_entity_type(name).blocks(&[name]).build();
        r.block_entity_part(&kind, PipePart).expect("native fluid pipe block entity");
    }
}

#[cfg(test)]
mod more_pipes_rules {
    use super::*;

    #[test]
    fn only_the_two_fluid_pipes_carry_fluid() {
        assert_eq!(rate("sandstorm:smart_fluid_pipe"), Some(13));
        assert_eq!(rate("sandstorm:fiberglass_chemical_pipe"), Some(200));
        assert_eq!(rate("sandstorm:fluid_pipe"), None);
    }

    #[test]
    fn sides_are_reversed_for_the_neighbour() {
        for (_, _, direction) in common::DIRS {
            assert_eq!(opposite(opposite(direction)), direction);
        }
    }
}
