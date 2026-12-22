#[cfg(test)]
mod fase26_autonomous_cyborgs_rules {
    use std::fs;
    use std::path::{Path, PathBuf};

    const PNG_HEADER: [u8; 8] = [0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A];

    const JSON_NAMES: [&str; 4] = [
        "cybernetic_command_uplink.json",
        "cyborg_excavator_spawn_egg.json",
        "cyborg_builder_spawn_egg.json",
        "cyborg_harvester_spawn_egg.json",
    ];

    const TEXTURES: [&str; 7] = [
        "textures/item/cybernetic_command_uplink.png",
        "textures/item/cyborg_excavator_spawn_egg.png",
        "textures/item/cyborg_builder_spawn_egg.png",
        "textures/item/cyborg_harvester_spawn_egg.png",
        "textures/entity/cyborg/cyborg_excavator.png",
        "textures/entity/cyborg/cyborg_builder.png",
        "textures/entity/cyborg/cyborg_harvester.png",
    ];

    fn horizon_path(relative: &str) -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join(relative)
    }

    fn assert_non_empty(path: &Path) {
        assert!(path.exists(), "missing: {}", path.display());
        assert!(fs::metadata(path).unwrap().len() > 0, "empty: {}", path.display());
    }

    #[test]
    #[ignore = "no crate counterpart: ResourceKey.create for ENTITY_TYPE needs the Minecraft registry runtime"]
    fn should_register_cyborg_entity_keys() {}

    #[test]
    #[ignore = "no crate counterpart: SandStormMod.itemKey needs the Minecraft registry runtime"]
    fn should_register_item_keys() {}

    #[test]
    #[ignore = "no crate counterpart: CyborgRoutine enum is Java-only"]
    fn should_validate_cyborg_routine_enums() {}

    #[test]
    #[ignore = "no crate counterpart: CyborgSpecialty enum is Java-only"]
    fn should_validate_cyborg_specialty_enums() {}

    #[test]
    #[ignore = "no crate counterpart: CyberneticCommandUplinkItem.UplinkMode is Java-only"]
    fn should_validate_cybernetic_command_uplink_modes() {}

    #[test]
    #[ignore = "no crate counterpart: CyborgTelemetryMenu needs the Minecraft container and slot runtime"]
    fn should_verify_telemetry_menu_slots_and_data_channels() {}

    #[test]
    fn should_verify_item_definition_files_exist() {
        for file in JSON_NAMES {
            assert_non_empty(&horizon_path(&format!("assets/sandstorm/items/{file}")));
        }
    }

    #[test]
    fn should_verify_item_model_files_exist() {
        for file in JSON_NAMES {
            assert_non_empty(&horizon_path(&format!("assets/sandstorm/models/item/{file}")));
        }
    }

    #[test]
    fn should_verify_recipe_files_exist() {
        for file in JSON_NAMES {
            assert_non_empty(&horizon_path(&format!("data/sandstorm/recipe/{file}")));
        }
    }

    #[test]
    fn should_verify_texture_files_have_valid_png_header() {
        for texture in TEXTURES {
            let path = horizon_path(&format!("assets/sandstorm/{texture}"));
            assert!(path.exists(), "missing texture: {}", path.display());
            let bytes = fs::read(&path).unwrap();
            assert!(bytes.len() >= 8, "texture too small: {}", path.display());
            assert_eq!(&bytes[..8], &PNG_HEADER, "invalid PNG header: {}", path.display());
        }
    }
}
