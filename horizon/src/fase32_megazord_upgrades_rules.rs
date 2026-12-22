#[cfg(test)]
mod fase32_megazord_upgrades_rules {
    use std::fs;
    use std::path::{Path, PathBuf};

    const PNG_HEADER: [u8; 8] = [0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A];
    const ITEMS: [&str; 5] = [
        "megazord_flight_module",
        "megazord_submersible_hull",
        "megazord_tactical_overdrive",
        "vectored_thruster",
        "hydro_ballast_pump",
    ];

    fn horizon_path(relative: &str) -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join(relative)
    }

    fn repo_read(relative: &str) -> String {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join(relative);
        fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
    }

    #[test]
    #[ignore = "no crate counterpart: SandStormMod.itemKey needs the Minecraft registry runtime"]
    fn should_register_phase32_item_keys() {}

    #[test]
    #[ignore = "no crate counterpart: MegazordVariant.resolve is Java-only (see content/entity/MegazordVariant.java)"]
    fn should_validate_megazord_variant_resolution() {}

    #[test]
    #[ignore = "no crate counterpart: MegazordEntity module specifications are Java-only"]
    fn should_validate_megazord_module_specifications() {}

    #[test]
    #[ignore = "no crate counterpart: MegazordEntity attributes need the Minecraft attribute runtime"]
    fn should_validate_megazord_attributes_with_flight() {}

    #[test]
    fn should_validate_phase32_data_and_recipe_files_exist() {
        for item in ITEMS {
            assert!(horizon_path(&format!("assets/sandstorm/items/{item}.json")).exists());
            assert!(horizon_path(&format!("assets/sandstorm/models/item/{item}.json")).exists());
            assert!(horizon_path(&format!("data/sandstorm/recipe/{item}.json")).exists());
        }
    }

    #[test]
    fn should_include_phase32_in_debug_command_suite() {
        let source = repo_read("src/main/java/com/fhfelipefh/sandstorm/content/command/SandstormDebugCommand.java");
        for name in ["\"32\"", "\"all\"", "\"megazord\"", "\"megazord_flight\"", "\"megazord_sub\"", "\"megazord_apex\""] {
            assert!(source.contains(name), "SandstormDebugCommand must declare {name}");
        }
    }

    #[test]
    fn should_validate_quest_registration_for_megazord_upgrades() {
        let source = repo_read("src/main/java/com/fhfelipefh/sandstorm/content/quest/QuestRegistry.java");
        assert!(source.contains("\"megazord_upgrades\""));
        assert!(source.contains("\"mecha_assembly\""));
        assert!(source.contains("megazord_flight_module"));
    }

    #[test]
    fn should_validate_phase32_png_integrity() {
        for item in ITEMS {
            let bytes = fs::read(horizon_path(&format!("assets/sandstorm/textures/item/{item}.png")))
                .unwrap_or_else(|e| panic!("texture must exist: {item}: {e}"));
            assert!(!bytes.is_empty());
            assert!(bytes.len() >= 8);
            assert_eq!(&bytes[..8], &PNG_HEADER, "invalid PNG header: {item}");
        }
    }
}
