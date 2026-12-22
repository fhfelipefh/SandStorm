#[cfg(test)]
mod dew_condenser_block_entity_test {
    use crate::dew_condenser::*;

    #[test]
    fn should_initialize_with_default_values() {
        let entity = DewCondenser::new(0, 0);
        assert_eq!(entity.water(), 0);
        assert_eq!(MAX_WATER, 3000);
        assert_eq!(entity.progress(), 0);
        assert_eq!(MAX_PROGRESS, 200);
        assert_eq!(CONTAINER_SIZE, 2);
    }

    #[test]
    fn should_calculate_water_level_correctly() {
        assert_eq!(DewCondenser::new(0, 0).water_level(), 0);
        assert_eq!(DewCondenser::new(500, 0).water_level(), 1);
        assert_eq!(DewCondenser::new(1500, 0).water_level(), 2);
        assert_eq!(DewCondenser::new(2800, 0).water_level(), 3);
    }

    #[test]
    fn should_report_full_status_when_water_reaches_capacity() {
        assert_eq!(DewCondenser::new(3000, 0).status(true, 0), 3);
    }

    #[test]
    fn should_expose_fluid_storage_only_on_down_face() {
        assert_eq!(fluid_exposure(Face::Down), (true, false));
        assert_eq!(fluid_exposure(Face::Up), (false, false));
        assert_eq!(fluid_exposure(Face::Side), (false, false));
    }

    #[test]
    fn should_extract_fluid_from_down_face_via_transfer_api() {
        let mut entity = DewCondenser::new(1000, 0);
        let moved = entity.drain(BUCKET_WATER);
        assert_eq!(moved, BUCKET_WATER);
        assert_eq!(entity.water(), 0);
    }

    #[test]
    fn should_manage_item_slot_rules_and_face_distribution() {
        assert!(can_place_item(0, "minecraft:glass_bottle"));
        assert!(can_place_item(0, "minecraft:bucket"));
        assert!(!can_place_item(0, "minecraft:sand"));
        assert!(!can_place_item(1, "minecraft:water_bucket"));
        assert!(can_take_item(1));
        assert!(!can_take_item(0));
        assert_eq!(slots_for_face(Face::Up), vec![0]);
        assert_eq!(slots_for_face(Face::Down), vec![1]);
    }

    #[test]
    fn should_support_menu_data_and_percentage_calculations() {
        assert!((percentage(1500, 3000) - 0.5).abs() < 0.001);
        assert!((percentage(100, 200) - 0.5).abs() < 0.001);
    }

    #[test]
    fn should_drain_water_directly() {
        let mut entity = DewCondenser::new(1000, 0);
        assert_eq!(entity.drain(250), 250);
        assert_eq!(entity.water(), 750);
        assert_eq!(entity.drain(1000), 750);
        assert_eq!(entity.water(), 0);
    }
}
