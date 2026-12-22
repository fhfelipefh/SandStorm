#[cfg(test)]
mod fase28_holo_tactical_spire_rules {
    use std::fs;
    use std::path::{Path, PathBuf};

    const PNG_HEADER: [u8; 8] = [0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A];

    const ITEMS: [&str; 2] = ["neural_synapse_link", "orbital_recon_probe"];

    const TEXTURES: [&str; 6] = [
        "textures/block/holo_tactical_spire_top.png",
        "textures/block/holo_tactical_spire_top_active.png",
        "textures/block/holo_tactical_spire_side.png",
        "textures/block/holo_tactical_spire_bottom.png",
        "textures/item/neural_synapse_link.png",
        "textures/item/orbital_recon_probe.png",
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
    fn should_register_holo_tactical_spire_block_and_item_keys() {}

    #[test]
    #[ignore = "no crate counterpart: SandStormMod.itemKey needs the Minecraft registry runtime"]
    fn should_register_phase28_item_keys() {}

    #[test]
    #[ignore = "no crate counterpart: HoloTacticalSpireMenu needs the Minecraft container and slot runtime"]
    fn should_test_holo_tactical_spire_menu_data_channels() {}

    #[test]
    fn should_verify_phase28_blockstates_and_models_exist() {
        assert_non_empty(&horizon_path("assets/sandstorm/blockstates/holo_tactical_spire.json"));
        assert_non_empty(&horizon_path("assets/sandstorm/models/block/holo_tactical_spire.json"));
        assert_non_empty(&horizon_path("assets/sandstorm/models/block/holo_tactical_spire_active.json"));
        assert_non_empty(&horizon_path("assets/sandstorm/models/item/holo_tactical_spire.json"));
        assert_non_empty(&horizon_path("assets/sandstorm/items/holo_tactical_spire.json"));
    }

    #[test]
    fn should_verify_phase28_item_models_and_definitions_exist() {
        for item in ITEMS {
            assert_non_empty(&horizon_path(&format!("assets/sandstorm/models/item/{item}.json")));
            assert_non_empty(&horizon_path(&format!("assets/sandstorm/items/{item}.json")));
        }
    }

    #[test]
    fn should_verify_phase28_textures_are_valid_pngs() {
        for texture in TEXTURES {
            let path = horizon_path(&format!("assets/sandstorm/{texture}"));
            assert_non_empty(&path);
            let bytes = fs::read(&path).unwrap();
            assert!(bytes.len() >= 8, "texture too small: {}", path.display());
            assert_eq!(&bytes[..8], &PNG_HEADER, "invalid PNG header: {}", path.display());
        }
    }

    #[test]
    fn should_verify_phase28_recipes_exist() {
        for recipe in ["holo_tactical_spire", "neural_synapse_link", "orbital_recon_probe"] {
            assert_non_empty(&horizon_path(&format!("data/sandstorm/recipe/{recipe}.json")));
        }
    }

    #[test]
    fn should_verify_phase28_loot_table_exists() {
        assert_non_empty(&horizon_path("data/sandstorm/loot_table/blocks/holo_tactical_spire.json"));
    }
}
