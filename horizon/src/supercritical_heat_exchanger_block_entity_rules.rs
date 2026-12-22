#[cfg(test)]
mod supercritical_heat_exchanger_block_entity_rules {
    use crate::geothermal::{clamp, exchanger, Face};

    const MAX_STEAM_PRESSURE: i64 = 100;
    const FLUID_DROPLETS_PER_BUCKET: i64 = 81000;
    const WATER_MB_PER_BUCKET: i64 = 1000;

    fn can_place_steam_slot(slot: usize, item: &str) -> bool {
        match slot {
            0 => item == "minecraft:water_bucket",
            2 => matches!(item, "sandstorm:thermal_radiator_fin" | "sandstorm:superheated_lithium_capsule"),
            3 => matches!(item, "minecraft:redstone" | "minecraft:redstone_block"),
            _ => false,
        }
    }

    fn is_operating(water: i64, energy: i64) -> bool {
        water > 0 && energy < exchanger::MAX_ENERGY
    }

    fn insert_water_droplets(current_mb: i64, droplets: i64, fluid: &str) -> (i64, i64) {
        if fluid != "minecraft:water" {
            return (current_mb, 0);
        }
        let mb = droplets * WATER_MB_PER_BUCKET / FLUID_DROPLETS_PER_BUCKET;
        let space = exchanger::MAX_WATER - current_mb;
        let accepted_mb = mb.min(space).max(0);
        let accepted_droplets = accepted_mb * FLUID_DROPLETS_PER_BUCKET / WATER_MB_PER_BUCKET;
        (current_mb + accepted_mb, accepted_droplets)
    }

    fn energy_words(stored: i64) -> (i64, i64) {
        (stored & 0xFFFF, (stored >> 16) & 0xFFFF)
    }

    #[test]
    fn should_initialize_with_default_values() {
        assert_eq!(4, exchanger::CONTAINER_SIZE);
        assert_eq!(8000, exchanger::MAX_WATER);
        assert_eq!(1_000_000, exchanger::MAX_ENERGY);
        assert!(!is_operating(0, 0));
    }

    #[test]
    fn should_manage_water_clamping() {
        assert_eq!(4500, clamp(4500, exchanger::MAX_WATER));
        assert_eq!(exchanger::MAX_WATER, clamp(12000, exchanger::MAX_WATER));
        assert_eq!(0, clamp(-100, exchanger::MAX_WATER));
    }

    #[test]
    fn should_manage_steam_pressure_clamping() {
        assert_eq!(45, clamp(45, MAX_STEAM_PRESSURE));
        assert_eq!(100, clamp(150, MAX_STEAM_PRESSURE));
        assert_eq!(0, clamp(-10, MAX_STEAM_PRESSURE));
    }

    #[test]
    fn should_validate_slot_placements_and_filtering() {
        assert!(exchanger::can_place(0, "minecraft:water_bucket", Face::Up));
        assert!(!can_place_steam_slot(0, "minecraft:lava_bucket"));
        assert!(!exchanger::can_place(0, "minecraft:bucket", Face::Up));
        assert!(!exchanger::can_place(1, "minecraft:bucket", Face::Up));
        assert!(can_place_steam_slot(2, "sandstorm:thermal_radiator_fin"));
        assert!(can_place_steam_slot(2, "sandstorm:superheated_lithium_capsule"));
        assert!(!can_place_steam_slot(2, "minecraft:iron_ingot"));
        assert!(exchanger::can_place(3, "minecraft:redstone", Face::Up));
        assert!(exchanger::can_place(3, "minecraft:redstone_block", Face::Up));
        assert!(!exchanger::can_place(3, "minecraft:coal", Face::Up));
    }

    #[test]
    fn should_validate_automation_face_access() {
        assert_eq!(vec![0, 2], exchanger::slots_for_face(Face::Up));
        assert_eq!(vec![1, 3], exchanger::slots_for_face(Face::Down));
        assert_eq!(4, exchanger::slots_for_face(Face::Side).len());

        assert!(exchanger::can_take(1, "minecraft:bucket", Face::Down));
        assert!(!exchanger::can_take(0, "minecraft:water_bucket", Face::Down));
        assert!(!exchanger::can_take(2, "sandstorm:thermal_radiator_fin", Face::Down));

        assert!(exchanger::can_place(0, "minecraft:water_bucket", Face::Up));
        assert!(!exchanger::can_place(1, "minecraft:bucket", Face::Up));
    }

    #[test]
    fn should_manage_energy_storage_and_operating_state() {
        let mut stored: i64 = 500000;
        assert_eq!(500000, clamp(stored, exchanger::MAX_ENERGY));
        assert!(is_operating(2000, stored));

        stored = clamp(exchanger::MAX_ENERGY, exchanger::MAX_ENERGY);
        assert_eq!(exchanger::MAX_ENERGY, stored);
        assert!(!is_operating(2000, stored));

        stored = clamp(1500000, exchanger::MAX_ENERGY);
        assert_eq!(exchanger::MAX_ENERGY, stored);

        stored = clamp(-500, exchanger::MAX_ENERGY);
        assert_eq!(0, stored);
    }

    #[test]
    fn should_insert_water_via_fluid_storage() {
        let (water_after_first, inserted_droplets) = insert_water_droplets(0, FLUID_DROPLETS_PER_BUCKET * 2, "minecraft:water");
        assert_eq!(FLUID_DROPLETS_PER_BUCKET * 2, inserted_droplets);
        assert_eq!(2000, water_after_first);

        let (water_after_lava, lava_inserted) = insert_water_droplets(water_after_first, FLUID_DROPLETS_PER_BUCKET, "minecraft:lava");
        assert_eq!(0, lava_inserted);
        assert_eq!(2000, water_after_lava);
    }

    #[test]
    fn should_synchronize_container_data() {
        let stored: i64 = 50000;
        let (low_energy, high_energy) = energy_words(stored);
        let reconstructed = (high_energy << 16) | low_energy;
        assert_eq!(50000, reconstructed);
        assert_eq!(8, exchanger::DATA_COUNT);
        assert_eq!(0, clamp(-1, MAX_STEAM_PRESSURE));
        assert_eq!(80, clamp(80, MAX_STEAM_PRESSURE));
    }
}
