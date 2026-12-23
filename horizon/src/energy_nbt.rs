use crate::energy::EnergyStorage;
use mod_api::{Compound, Identifier, ItemKey, ItemStack, LevelRef, ServerHost, Tag};

pub const ENERGY: &str = "energy";
pub const ACCUMULATOR_ENERGY: &str = "storedEnergy";

pub fn read(nbt: &Compound, key: &str, default: i64) -> i64 {
    match nbt.get(&key.into()) {
        Some(Tag::Int(value)) => i64::from(*value),
        _ => default,
    }
}

pub fn write(nbt: &mut Compound, key: &str, value: i64) {
    let value = value.clamp(i64::from(i32::MIN), i64::from(i32::MAX)) as i32;
    nbt.insert(key.into(), Tag::Int(value));
}

pub fn receive(stored: i64, capacity: i64, max_receive: i64, amount: i64) -> i64 {
    let Ok(mut storage) = EnergyStorage::new(capacity, max_receive, 0) else {
        return stored;
    };
    storage.set_stored_energy(stored);
    storage.receive_energy(amount);
    storage.stored_energy()
}

pub fn generate(stored: i64, capacity: i64, amount: i64) -> i64 {
    let Ok(mut storage) = EnergyStorage::new(capacity, 0, 0) else {
        return stored;
    };
    storage.set_stored_energy(stored);
    storage.generate_energy(amount);
    storage.stored_energy()
}

pub fn neighbors(pos: [i32; 3]) -> [[i32; 3]; 6] {
    let [x, y, z] = pos;
    [
        [x, y - 1, z],
        [x, y + 1, z],
        [x, y, z - 1],
        [x, y, z + 1],
        [x - 1, y, z],
        [x + 1, y, z],
    ]
}

pub fn neighbor_energy(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3], key: &str) -> Option<i64> {
    let entity = host.block_entity(level, pos)?;
    let data = entity.data(host)?;
    Some(read(&data, key, 0))
}

pub fn set_neighbor_energy(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3], key: &str, energy: i64) -> bool {
    let Some(entity) = host.block_entity(level, pos) else {
        return false;
    };
    let mut data = Compound::new();
    write(&mut data, key, energy);
    entity.merge_data_quiet(host, data).unwrap_or(false)
}

pub fn set_property(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3], key: &str, value: &str) {
    if level.block_property(host, pos, key).is_some_and(|current| current != value) {
        host.set_block_property(pos, key, value);
    }
}

pub fn item_key(host: &dyn ServerHost, id: &str) -> Option<ItemKey> {
    Identifier::parse(id).ok().and_then(|id| host.item_key(&id))
}

pub fn item_id(host: &dyn ServerHost, slot: &Option<ItemStack>) -> Option<String> {
    slot.as_ref().map(|stack| stack.item().id(host))
}

pub fn take_one(slot: &mut Option<ItemStack>) {
    *slot = slot.take().and_then(|stack| stack.shrink(1));
}

pub fn fits(host: &dyn ServerHost, slot: &Option<ItemStack>, id: &str, count: u32) -> bool {
    match slot {
        None => true,
        Some(stack) => {
            stack.item().id(host) == id && stack.count() + count <= host.max_stack_size(stack.item()).unwrap_or(64)
        }
    }
}

pub fn put(host: &dyn ServerHost, slot: &mut Option<ItemStack>, id: &str, count: u32) -> bool {
    if !fits(host, slot, id, count) {
        return false;
    }
    match slot {
        Some(stack) => stack.grow(count).is_ok(),
        None => {
            *slot = item_key(host, id).and_then(|key| ItemStack::new(key, count));
            slot.is_some()
        }
    }
}

#[cfg(test)]
mod energy_nbt_rules {
    use super::*;

    #[test]
    fn receiving_respects_the_java_rates() {
        assert_eq!(receive(0, 100_000, 500, 60), 60);
        assert_eq!(receive(0, 20_000, 0, 16), 0);
        assert_eq!(receive(99_990, 100_000, 500, 60), 100_000);
    }

    #[test]
    fn missing_values_use_the_default_and_writes_stay_in_range() {
        let mut nbt = Compound::new();
        assert_eq!(read(&nbt, ENERGY, 7), 7);
        write(&mut nbt, ENERGY, i64::MAX);
        assert_eq!(read(&nbt, ENERGY, 0), i64::from(i32::MAX));
    }

    #[test]
    fn the_six_neighbors_are_distinct_and_adjacent() {
        let all = neighbors([1, 2, 3]);
        for (index, pos) in all.iter().enumerate() {
            let steps: i32 = pos.iter().zip([1, 2, 3]).map(|(a, b)| (a - b).abs()).sum();
            assert_eq!(steps, 1);
            assert!(!all[index + 1..].contains(pos));
        }
    }
}
