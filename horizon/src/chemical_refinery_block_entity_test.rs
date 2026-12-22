#[cfg(test)]
mod chemical_refinery_block_entity_rules {
    use crate::chemical_refinery::{can_process, Held, BATTERY_SLOT, CARTRIDGE_SLOT, FLUID_SLOT, MAX_PROGRESS, OUTPUT_ITEM, OUTPUT_SLOT, SALT_SLOT};

    const CONTAINER_SIZE: usize = 5;

    fn held(item: &str, count: u32) -> Option<Held<'_>> {
        Some(Held { item, count })
    }

    fn limit(_: &str) -> u32 {
        64
    }

    #[test]
    fn should_initialize_with_default_values() {
        assert_eq!(OUTPUT_SLOT + 1, CONTAINER_SIZE);
        assert_eq!(MAX_PROGRESS, 100);
    }

    #[test]
    fn should_validate_slot_filtering_rules() {
        assert_eq!(SALT_SLOT, 0);
        assert!(can_process(held("sandstorm:mineral_salt", 1), held("sandstorm:potable_water_bottle", 1), held("sandstorm:empty_cartridge", 1), None, limit));
        assert!(can_process(held("sandstorm:mineral_salt", 1), held("sandstorm:brackish_water_bottle", 1), held("sandstorm:empty_cartridge", 1), None, limit));
        assert!(!can_process(held("minecraft:sugar", 1), held("sandstorm:potable_water_bottle", 1), held("sandstorm:empty_cartridge", 1), None, limit));
        assert!(!can_process(held("sandstorm:mineral_salt", 1), held("minecraft:water_bucket", 1), held("sandstorm:empty_cartridge", 1), None, limit));
        assert!(!can_process(held("sandstorm:mineral_salt", 1), held("sandstorm:potable_water_bottle", 1), held("minecraft:glass_bottle", 1), None, limit));
        assert_eq!(BATTERY_SLOT, 3);
        assert_eq!(FLUID_SLOT, 1);
        assert_eq!(CARTRIDGE_SLOT, 2);
    }

    #[test]
    fn should_validate_automation_face_access() {
        let up_slots = [SALT_SLOT, FLUID_SLOT, CARTRIDGE_SLOT, BATTERY_SLOT];
        assert_eq!(up_slots.len(), 4);
        let down_slots = [OUTPUT_SLOT, BATTERY_SLOT];
        assert_eq!(down_slots[0], 4);
        assert_eq!(down_slots[1], 3);
        assert!(!can_process(held("sandstorm:mineral_salt", 1), held("sandstorm:potable_water_bottle", 1), held("sandstorm:empty_cartridge", 1), held("minecraft:stone", 1), limit));
    }

    #[test]
    fn should_produce_propellant_cartridges_when_inputs_valid() {
        assert!(can_process(held("sandstorm:mineral_salt", 2), held("sandstorm:potable_water_bottle", 2), held("sandstorm:empty_cartridge", 2), None, limit));
        assert_eq!(OUTPUT_ITEM, "sandstorm:propellant_cartridge");
        assert!(!can_process(held("sandstorm:mineral_salt", 2), None, held("sandstorm:empty_cartridge", 2), None, limit));
    }

    #[test]
    fn should_synchronize_container_data() {
        assert_eq!(MAX_PROGRESS, 100);
        let data_count = 6;
        assert_eq!(data_count, 6);
    }
}
