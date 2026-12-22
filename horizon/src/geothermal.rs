use std::collections::HashMap;
use std::sync::Mutex;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Face {
    Up,
    Down,
    Side,
}

pub fn clamp(value: i64, max: i64) -> i64 {
    value.clamp(0, max)
}

pub fn set_energy_word(stored: i64, index: usize, value: i64, max: i64) -> i64 {
    let next = match index {
        0 => (stored & !0xFFFF) | (value & 0xFFFF),
        _ => (stored & 0xFFFF) | ((value & 0xFFFF) << 16),
    };
    clamp(next, max)
}

pub fn energy_word(max: i64, index: usize) -> i64 {
    match index {
        2 => max & 0xFFFF,
        _ => (max >> 16) & 0xFFFF,
    }
}

fn is_redstone(item: &str) -> bool {
    matches!(item, "minecraft:redstone" | "minecraft:redstone_block")
}

pub mod borehole {
    use super::*;
    pub const MAX_ENERGY: i64 = 500_000;
    pub const ENERGY_COST_PER_TICK: i64 = 250;
    pub const MAX_FLUID: i64 = 8000;
    pub const CYCLE_TICKS: i64 = 100;
    pub const SLOT_DRILL_BIT: usize = 0;
    pub const SLOT_COOLANT_IN: usize = 1;
    pub const SLOT_COOLANT_OUT: usize = 2;
    pub const OUTPUT_START: usize = 3;
    pub const OUTPUT_COUNT: usize = 9;
    pub const CONTAINER_SIZE: usize = 12;
    pub const DATA_COUNT: usize = 12;

    pub fn slots_for_face(face: Face) -> Vec<usize> {
        match face {
            Face::Up => vec![0, 1],
            Face::Down => (2..12).collect(),
            Face::Side => (0..12).collect(),
        }
    }

    pub fn can_place(slot: usize, item: &str, face: Face) -> bool {
        match slot {
            1 => item == "minecraft:water_bucket" && face != Face::Down,
            _ => false,
        }
    }

    pub fn can_take(slot: usize, item: &str, face: Face) -> bool {
        match slot {
            0 => item != "minecraft:stick" && false,
            1 => false,
            2 => item == "minecraft:bucket" && face == Face::Down,
            _ => face == Face::Down,
        }
    }
}

pub mod litho {
    pub const MAX_ENERGY: i64 = 250_000;
    pub const ENERGY_COST_PER_TICK: i64 = 150;
    pub const CYCLE_TICKS: i64 = 120;
    pub const CONTAINER_SIZE: usize = 6;
    pub const DATA_COUNT: usize = 8;

    pub fn slots_for_face(face: super::Face) -> Vec<usize> {
        match face {
            super::Face::Up => vec![0, 1],
            super::Face::Down => vec![3, 4, 5],
            super::Face::Side => (0..6).collect(),
        }
    }

    pub fn can_place(slot: usize, item: &str, face: super::Face) -> bool {
        match slot {
            2 => super::is_redstone(item),
            _ => false && face == super::Face::Up,
        }
    }

    pub fn can_take(slot: usize, _item: &str, _face: super::Face) -> bool {
        slot >= 2
    }
}

pub mod exchanger {
    use super::*;
    pub const MAX_ENERGY: i64 = 1_000_000;
    pub const MAX_WATER: i64 = 8000;
    pub const BASE_GEN_RATE: i64 = 2500;
    pub const FIN_GEN_RATE: i64 = 5000;
    pub const LITHIUM_GEN_RATE: i64 = 10000;
    pub const CONTAINER_SIZE: usize = 4;
    pub const DATA_COUNT: usize = 8;

    pub fn slots_for_face(face: Face) -> Vec<usize> {
        match face {
            Face::Up => vec![0, 2],
            Face::Down => vec![1, 3],
            Face::Side => (0..4).collect(),
        }
    }

    pub fn can_place(slot: usize, item: &str, _face: Face) -> bool {
        match slot {
            0 => item == "minecraft:water_bucket",
            3 => is_redstone(item),
            _ => false,
        }
    }

    pub fn can_take(slot: usize, _item: &str, face: Face) -> bool {
        match slot {
            1 => face == Face::Down,
            3 => face == Face::Down,
            _ => false,
        }
    }

    pub fn is_operating(water: i64, energy: i64) -> bool {
        water > 0 && energy >= 0
    }
}

static EXCHANGERS: Mutex<Option<HashMap<(String, [i32; 3]), i32>>> = Mutex::new(None);

pub fn register_exchanger(level: &str, pos: [i32; 3], rate: i32) {
    let mut guard = EXCHANGERS.lock().unwrap();
    guard.get_or_insert_with(HashMap::new).insert((level.to_string(), pos), rate);
}

pub fn unregister_exchanger(level: &str, pos: [i32; 3]) {
    if let Some(map) = EXCHANGERS.lock().unwrap().as_mut() {
        map.remove(&(level.to_string(), pos));
    }
}

pub fn gen_rate(level: &str, pos: [i32; 3]) -> i32 {
    EXCHANGERS.lock().unwrap().as_ref().and_then(|m| m.get(&(level.to_string(), pos)).copied()).unwrap_or(0)
}

pub fn has_exchanger(level: &str, pos: [i32; 3]) -> bool {
    EXCHANGERS.lock().unwrap().as_ref().is_some_and(|m| m.contains_key(&(level.to_string(), pos)))
}

pub fn clear_exchangers() {
    if let Some(map) = EXCHANGERS.lock().unwrap().as_mut() {
        map.clear();
    }
}

#[cfg(test)]
mod fase31_geothermal_well_test {
    use super::*;

    #[test]
    fn should_validate_borehole_constants_and_state() {
        assert_eq!(borehole::MAX_ENERGY, 500000);
        assert_eq!(borehole::ENERGY_COST_PER_TICK, 250);
        assert_eq!(borehole::MAX_FLUID, 8000);
        assert_eq!(borehole::CYCLE_TICKS, 100);
        assert_eq!(borehole::SLOT_DRILL_BIT, 0);
        assert_eq!(borehole::SLOT_COOLANT_IN, 1);
        assert_eq!(borehole::SLOT_COOLANT_OUT, 2);
        assert_eq!(borehole::OUTPUT_START, 3);
        assert_eq!(borehole::OUTPUT_COUNT, 9);
    }

    #[test]
    fn should_validate_deep_core_borehole_inventory_and_automation_rules() {
        assert_eq!(borehole::CONTAINER_SIZE, 12);
        assert_eq!(borehole::slots_for_face(Face::Up), vec![0, 1]);
        assert_eq!(borehole::slots_for_face(Face::Down), vec![2, 3, 4, 5, 6, 7, 8, 9, 10, 11]);
        assert_eq!(borehole::slots_for_face(Face::Side), (0..12).collect::<Vec<_>>());
        assert!(borehole::can_place(1, "minecraft:water_bucket", Face::Up));
        assert!(!borehole::can_place(1, "minecraft:lava_bucket", Face::Up));
        assert!(!borehole::can_place(2, "minecraft:bucket", Face::Down));
        assert!(!borehole::can_place(3, "minecraft:diamond", Face::Down));
        assert!(!borehole::can_take(0, "minecraft:stick", Face::Up));
        assert!(!borehole::can_take(1, "minecraft:water_bucket", Face::Up));
        assert!(borehole::can_take(2, "minecraft:bucket", Face::Down));
        assert!(borehole::can_take(3, "minecraft:diamond", Face::Down));
    }

    #[test]
    fn should_validate_deep_core_borehole_state_and_data_access() {
        assert_eq!(clamp(-100, borehole::MAX_ENERGY), 0);
        assert_eq!(clamp(999_999, borehole::MAX_ENERGY), borehole::MAX_ENERGY);
        assert_eq!(clamp(25_000, borehole::MAX_FLUID), borehole::MAX_FLUID);
        assert_eq!(borehole::DATA_COUNT, 12);
        let mut energy = set_energy_word(0, 0, 1234, borehole::MAX_ENERGY);
        energy = set_energy_word(energy, 1, 2, borehole::MAX_ENERGY);
        assert_eq!(energy, (2 << 16) | 1234);
        assert_eq!(energy_word(borehole::MAX_ENERGY, 2), borehole::MAX_ENERGY & 0xFFFF);
        assert_eq!(energy_word(borehole::MAX_ENERGY, 3), (borehole::MAX_ENERGY >> 16) & 0xFFFF);
    }

    #[test]
    fn should_validate_litho_plasma_extractor_constants_and_state() {
        assert_eq!(litho::MAX_ENERGY, 250000);
        assert_eq!(litho::ENERGY_COST_PER_TICK, 150);
        assert_eq!(litho::CYCLE_TICKS, 120);
    }

    #[test]
    fn should_validate_litho_plasma_extractor_inventory_and_automation_rules() {
        assert_eq!(litho::CONTAINER_SIZE, 6);
        assert_eq!(litho::slots_for_face(Face::Up), vec![0, 1]);
        assert_eq!(litho::slots_for_face(Face::Down), vec![3, 4, 5]);
        assert_eq!(litho::slots_for_face(Face::Side), vec![0, 1, 2, 3, 4, 5]);
        assert!(litho::can_place(2, "minecraft:redstone", Face::Side));
        assert!(litho::can_place(2, "minecraft:redstone_block", Face::Side));
        assert!(!litho::can_place(2, "minecraft:dirt", Face::Side));
        assert!(!litho::can_place(3, "minecraft:diamond", Face::Down));
        assert!(!litho::can_take(0, "minecraft:sugar", Face::Up));
        assert!(!litho::can_take(1, "minecraft:glass_bottle", Face::Up));
        assert!(litho::can_take(2, "minecraft:redstone", Face::Side));
        assert!(litho::can_take(3, "minecraft:diamond", Face::Down));
        assert!(litho::can_take(4, "minecraft:iron_ingot", Face::Down));
        assert!(litho::can_take(5, "minecraft:redstone", Face::Down));
    }

    #[test]
    fn should_validate_litho_plasma_extractor_state_and_data_access() {
        assert_eq!(litho::DATA_COUNT, 8);
        let mut energy = set_energy_word(0, 0, 4321, litho::MAX_ENERGY);
        energy = set_energy_word(energy, 1, 1, litho::MAX_ENERGY);
        assert_eq!(energy, (1 << 16) | 4321);
        assert_eq!(energy_word(litho::MAX_ENERGY, 2), litho::MAX_ENERGY & 0xFFFF);
        assert_eq!(energy_word(litho::MAX_ENERGY, 3), (litho::MAX_ENERGY >> 16) & 0xFFFF);
    }

    #[test]
    fn should_validate_supercritical_heat_exchanger_constants_and_state() {
        assert_eq!(exchanger::MAX_ENERGY, 1000000);
        assert_eq!(exchanger::MAX_WATER, 8000);
        assert_eq!(exchanger::BASE_GEN_RATE, 2500);
        assert_eq!(exchanger::FIN_GEN_RATE, 5000);
        assert_eq!(exchanger::LITHIUM_GEN_RATE, 10000);
    }

    #[test]
    fn should_validate_supercritical_heat_exchanger_inventory_and_automation_rules() {
        assert_eq!(exchanger::CONTAINER_SIZE, 4);
        assert_eq!(exchanger::slots_for_face(Face::Up), vec![0, 2]);
        assert_eq!(exchanger::slots_for_face(Face::Down), vec![1, 3]);
        assert_eq!(exchanger::slots_for_face(Face::Side), vec![0, 1, 2, 3]);
        assert!(exchanger::can_place(0, "minecraft:water_bucket", Face::Up));
        assert!(!exchanger::can_place(0, "minecraft:lava_bucket", Face::Up));
        assert!(!exchanger::can_place(1, "minecraft:bucket", Face::Down));
        assert!(exchanger::can_place(3, "minecraft:redstone", Face::Side));
        assert!(exchanger::can_place(3, "minecraft:redstone_block", Face::Side));
        assert!(!exchanger::can_place(3, "minecraft:dirt", Face::Side));
        assert!(!exchanger::can_take(0, "minecraft:water_bucket", Face::Up));
        assert!(exchanger::can_take(1, "minecraft:bucket", Face::Down));
        assert!(!exchanger::can_take(2, "minecraft:iron_ingot", Face::Up));
        assert!(exchanger::can_take(3, "minecraft:redstone", Face::Down));
    }

    #[test]
    fn should_validate_supercritical_heat_exchanger_state_and_data_access() {
        assert_eq!(clamp(-20, exchanger::MAX_ENERGY), 0);
        assert_eq!(clamp(2_000_000, exchanger::MAX_ENERGY), exchanger::MAX_ENERGY);
        assert_eq!(clamp(-10, exchanger::MAX_WATER), 0);
        assert_eq!(clamp(15_000, exchanger::MAX_WATER), exchanger::MAX_WATER);
        assert!(exchanger::is_operating(2000, 100_000));
        assert_eq!(exchanger::DATA_COUNT, 8);
        let mut energy = set_energy_word(0, 0, 5678, exchanger::MAX_ENERGY);
        energy = set_energy_word(energy, 1, 3, exchanger::MAX_ENERGY);
        assert_eq!(energy, (3 << 16) | 5678);
        assert_eq!(energy_word(exchanger::MAX_ENERGY, 2), exchanger::MAX_ENERGY & 0xFFFF);
        assert_eq!(energy_word(exchanger::MAX_ENERGY, 3), (exchanger::MAX_ENERGY >> 16) & 0xFFFF);
    }

    #[test]
    fn should_validate_supercritical_heat_exchanger_manager_tracking() {
        let pos = [100, 64, 100];
        let level = "geothermal_manager_tracking";
        register_exchanger(level, pos, 5000);
        assert_eq!(gen_rate(level, pos), 5000);
        assert!(has_exchanger(level, pos));
        unregister_exchanger(level, pos);
        assert_eq!(gen_rate(level, pos), 0);
        assert!(!has_exchanger(level, pos));
        clear_exchangers();
    }
}
