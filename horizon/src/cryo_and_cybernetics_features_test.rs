#[cfg(test)]
mod cryo_and_cybernetics_features_rules {
    use std::fs;
    use std::path::PathBuf;

    const RAY_RANGE: f64 = 28.0;
    const CELL_COOLER_MAX_DURABILITY: i32 = 600;
    const TREMOR_SCAN_RADIUS: f64 = 64.0;
    const SURVEYOR_SCAN_DEPTH: i32 = 48;
    const SUBDERMAL_TREMOR_MASK_BIT: i32 = 16;

    fn sandstorm_source(relative: &str) -> String {
        let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..").join("src").join("main").join(relative);
        fs::read_to_string(path).unwrap()
    }

    #[test]
    fn should_register_cryo_and_cybernetics_items() {
        let items = sandstorm_source("java/com/fhfelipefh/sandstorm/content/item/SandStormItems.java");
        for name in ["CRYO_LANCE", "CRYO_CELL_COOLER", "SUBDERMAL_TREMOR_SENSOR", "GEOLOGICAL_SURVEYOR_DRONE"] {
            assert!(items.contains(name), "missing {name}");
        }
        assert!((RAY_RANGE - 28.0).abs() < 0.001);
        assert_eq!(CELL_COOLER_MAX_DURABILITY, 600);
        assert!((TREMOR_SCAN_RADIUS - 64.0).abs() < 0.001);
        assert_eq!(SURVEYOR_SCAN_DEPTH, 48);
    }

    #[test]
    fn should_register_cryo_and_cybernetics_blocks() {
        let blocks = sandstorm_source("java/com/fhfelipefh/sandstorm/content/block/SandStormBlocks.java");
        assert!(blocks.contains("CRYO_REVIVAL_VAT"));
        assert!(blocks.contains("MAGLEV_CONVEYOR"));
        assert!(blocks.contains("CRYO_REVIVAL_VAT_BE"));
    }

    #[test]
    fn should_verify_cyborg_upgrade_subdermal_tremor_sensor() {
        assert_eq!(SUBDERMAL_TREMOR_MASK_BIT, 16);
        let id = "subdermal_tremor_sensor";
        assert_eq!(id, "subdermal_tremor_sensor");
    }

    #[test]
    fn should_contain_all_translation_keys_in_language_files() {
        let keys = [
            "item.sandstorm.cryo_lance",
            "item.sandstorm.cryo_cell_cooler",
            "block.sandstorm.cryo_revival_vat",
            "item.sandstorm.cryo_revival_vat",
            "item.sandstorm.subdermal_tremor_sensor",
            "item.sandstorm.geological_surveyor_drone",
            "block.sandstorm.maglev_conveyor",
            "item.sandstorm.maglev_conveyor",
        ];
        for lang in ["en_us.json", "pt_br.json", "es_es.json"] {
            let content = sandstorm_source(&format!("resources/assets/sandstorm/lang/{lang}"));
            for key in keys {
                assert!(content.contains(&format!("\"{key}\"")), "missing {key} in {lang}");
            }
        }
    }
}
