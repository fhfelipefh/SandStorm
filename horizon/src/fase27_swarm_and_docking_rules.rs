#[cfg(test)]
mod fase27_swarm_and_docking_rules {
    use std::fs;
    use std::path::{Path, PathBuf};

    const PNG_HEADER: [u8; 8] = [0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A];

    const JSON_NAMES: [&str; 5] = [
        "cyborg_docking_station.json",
        "acid_chitin_plating.json",
        "cryo_trehalose_cell.json",
        "long_range_lidar_lens.json",
        "piezo_hover_thruster.json",
    ];

    const TEXTURES: [&str; 8] = [
        "textures/block/cyborg_docking_station_top.png",
        "textures/block/cyborg_docking_station_top_active.png",
        "textures/block/cyborg_docking_station_side.png",
        "textures/block/cyborg_docking_station_bottom.png",
        "textures/item/acid_chitin_plating.png",
        "textures/item/cryo_trehalose_cell.png",
        "textures/item/long_range_lidar_lens.png",
        "textures/item/piezo_hover_thruster.png",
    ];

    fn horizon_path(relative: &str) -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join(relative)
    }

    fn assert_non_empty(path: &Path) {
        assert!(path.exists(), "missing: {}", path.display());
        assert!(fs::metadata(path).unwrap().len() > 0, "empty: {}", path.display());
    }

    #[test]
    #[ignore = "no crate counterpart: ResourceKey.create and SandStormMod.itemKey need the Minecraft registry runtime"]
    fn should_register_cyborg_docking_station_block_and_entity_keys() {}

    #[test]
    #[ignore = "no crate counterpart: ResourceKey.create and SandStormMod.itemKey need the Minecraft registry runtime"]
    fn should_register_cyborg_upgrade_item_keys() {}

    #[test]
    #[ignore = "no crate counterpart: CyborgUpgradeItem.CyborgUpgradeType needs the Minecraft Rarity runtime"]
    fn should_validate_cyborg_upgrade_types_and_bitmasks() {}

    #[test]
    #[ignore = "no crate counterpart: CyborgSwarmManager voxel reservation is Java-only"]
    fn should_test_cyborg_swarm_manager_voxel_mutex() {}

    #[test]
    #[ignore = "no crate counterpart: CyborgSwarmManager dock registry is Java-only"]
    fn should_test_cyborg_swarm_manager_dock_registry() {}

    #[test]
    #[ignore = "no crate counterpart: CyborgTelemetryMenu upgrade channels need the Minecraft container runtime"]
    fn should_test_cyborg_telemetry_menu_upgrade_channels() {}

    #[test]
    #[ignore = "no crate counterpart: CyborgDockingStationMenu needs the Minecraft container runtime"]
    fn should_test_cyborg_docking_station_menu_data_channels() {}

    #[test]
    fn should_verify_phase27_item_definitions_exist() {
        for file in JSON_NAMES {
            assert_non_empty(&horizon_path(&format!("assets/sandstorm/items/{file}")));
        }
    }

    #[test]
    fn should_verify_phase27_item_models_exist() {
        for file in JSON_NAMES {
            assert_non_empty(&horizon_path(&format!("assets/sandstorm/models/item/{file}")));
        }
    }

    #[test]
    fn should_verify_phase27_block_models_and_blockstates_exist() {
        assert_non_empty(&horizon_path("assets/sandstorm/blockstates/cyborg_docking_station.json"));
        assert_non_empty(&horizon_path("assets/sandstorm/models/block/cyborg_docking_station.json"));
        assert_non_empty(&horizon_path("assets/sandstorm/models/block/cyborg_docking_station_active.json"));
    }

    #[test]
    fn should_verify_phase27_recipes_exist() {
        for file in JSON_NAMES {
            assert_non_empty(&horizon_path(&format!("data/sandstorm/recipe/{file}")));
        }
    }

    #[test]
    fn should_verify_phase27_loot_table_exists() {
        assert_non_empty(&horizon_path("data/sandstorm/loot_table/blocks/cyborg_docking_station.json"));
    }

    #[test]
    fn should_verify_phase27_textures_have_valid_png_header() {
        for texture in TEXTURES {
            let path = horizon_path(&format!("assets/sandstorm/{texture}"));
            assert!(path.exists(), "missing texture: {}", path.display());
            let bytes = fs::read(&path).unwrap();
            assert!(bytes.len() >= 8, "texture too small: {}", path.display());
            assert_eq!(&bytes[..8], &PNG_HEADER, "invalid PNG header: {}", path.display());
        }
    }
}
