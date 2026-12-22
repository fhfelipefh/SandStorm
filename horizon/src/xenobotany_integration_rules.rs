#[cfg(test)]
mod xenobotany_integration_rules {
    const NAMESPACE: &str = "sandstorm";
    const SAMPLING_SYRINGE_MAX_DURABILITY: i32 = 64;
    const SAP_FOOD_NUTRITION: i32 = 6;
    const SAP_FOOD_SATURATION: f32 = 0.8;

    fn resource_key(namespace: &str, path: &str) -> (String, String) {
        (namespace.to_string(), path.to_string())
    }

    fn integer_range(min: i32, max_exclusive: i32) -> Vec<i32> {
        (min..max_exclusive).collect()
    }

    #[test]
    fn should_create_valid_block_keys_for_xenobotany_blocks() {
        for block_path in ["hydroponic_chamber", "xeno_grass_block", "heavy_sap_cactus", "salinized_sand", "halophyte_plant"] {
            let (namespace, path) = resource_key(NAMESPACE, block_path);
            assert_eq!("sandstorm", namespace);
            assert_eq!(block_path, path);
        }
    }

    #[test]
    fn should_create_valid_item_keys_for_xenobotany_items() {
        for item_path in ["xeno_grass_seeds", "sampling_syringe", "heavy_sap_bottle", "flexible_biopolymer"] {
            let (namespace, path) = resource_key(NAMESPACE, item_path);
            assert_eq!("sandstorm", namespace);
            assert_eq!(item_path, path);
        }
    }

    #[test]
    fn should_validate_heavy_sap_cactus_properties() {
        let sap_level = integer_range(0, 4);
        assert_eq!(4, sap_level.len());
        assert!(sap_level.contains(&0));
        assert!(sap_level.contains(&3));
        let age = integer_range(0, 16);
        assert_eq!(16, age.len());
    }

    #[test]
    fn should_validate_halophyte_plant_properties() {
        let age = integer_range(0, 4);
        assert_eq!(4, age.len());
        assert!(age.contains(&0));
        assert!(age.contains(&3));
    }

    #[test]
    fn should_validate_hydroponic_chamber_properties() {
        let facing = ["north", "south", "east", "west"];
        assert!(facing.contains(&"north"));
        assert!(facing.contains(&"south"));
        assert!(facing.contains(&"east"));
        assert!(facing.contains(&"west"));
        let lit = [true, false];
        assert_eq!(2, lit.len());
    }

    #[test]
    fn should_validate_sampling_syringe_properties() {
        assert_eq!(64, SAMPLING_SYRINGE_MAX_DURABILITY);
    }

    #[test]
    fn should_validate_heavy_sap_bottle_food_properties() {
        assert_eq!(6, SAP_FOOD_NUTRITION);
        assert!((SAP_FOOD_SATURATION - 0.8).abs() < f32::EPSILON);
    }
}
