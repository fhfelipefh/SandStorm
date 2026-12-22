#[cfg(test)]
mod fase29_quantum_cloning_rules {
    use crate::clone_network_saved_data::CloneNetworkSavedData;
    use std::fs;
    use std::path::{Path, PathBuf};

    const PNG_HEADER: [u8; 8] = [0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A];
    const OVERWORLD: &str = "minecraft:overworld";

    fn horizon_path(relative: &str) -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join(relative)
    }

    fn assert_non_empty(path: &Path) {
        assert!(path.exists(), "missing: {}", path.display());
        assert!(fs::metadata(path).unwrap().len() > 0, "empty: {}", path.display());
    }

    #[test]
    #[ignore = "no crate counterpart: ResourceKey.create and SandStormMod.itemKey need the Minecraft registry runtime"]
    fn should_register_quantum_sleeper_pod_block_and_item_keys() {}

    #[test]
    fn should_test_clone_network_saved_data_proximity_and_transfer() {
        let owner: u128 = 7;
        let mut network = CloneNetworkSavedData::new();
        network.register_pod(Some(owner), Some((100, 64, 100)), Some(OVERWORLD), Some("Pod Alpha"), true, 1000);
        network.register_pod(Some(owner), Some((800, 64, 800)), Some(OVERWORLD), Some("Pod Beta"), true, 1050);

        let nearest_to_alpha = network.find_nearest_ready_pod(Some(owner), Some((120, 64, 110)), Some(OVERWORLD));
        assert_eq!(nearest_to_alpha.map(|r| r.pos), Some((100, 64, 100)));

        let nearest_to_beta = network.find_nearest_ready_pod(Some(owner), Some((750, 64, 780)), Some(OVERWORLD));
        assert_eq!(nearest_to_beta.map(|r| r.pos), Some((800, 64, 800)));
    }

    #[test]
    #[ignore = "no crate counterpart: QuantumSleeperMenu needs the Minecraft container and slot runtime"]
    fn should_test_quantum_sleeper_menu_data_channels() {}

    #[test]
    fn should_verify_phase29_blockstates_and_models_exist() {
        for relative in [
            "assets/sandstorm/blockstates/quantum_sleeper_pod.json",
            "assets/sandstorm/models/block/quantum_sleeper_pod.json",
            "assets/sandstorm/models/block/quantum_sleeper_pod_active.json",
            "assets/sandstorm/models/block/quantum_sleeper_pod_occupied.json",
            "assets/sandstorm/models/item/quantum_sleeper_pod.json",
            "assets/sandstorm/items/quantum_sleeper_pod.json",
            "assets/sandstorm/models/item/quantum_mind_matrix.json",
            "assets/sandstorm/items/quantum_mind_matrix.json",
        ] {
            assert_non_empty(&horizon_path(relative));
        }
    }

    #[test]
    fn should_verify_phase29_textures_are_valid_pngs() {
        for texture in [
            "textures/block/quantum_sleeper_pod_top.png",
            "textures/block/quantum_sleeper_pod_bottom.png",
            "textures/block/quantum_sleeper_pod_side.png",
            "textures/block/quantum_sleeper_pod_front.png",
            "textures/block/quantum_sleeper_pod_front_active.png",
            "textures/block/quantum_sleeper_pod_front_occupied.png",
            "textures/item/quantum_sleeper_pod.png",
            "textures/item/quantum_mind_matrix.png",
        ] {
            let path = horizon_path(&format!("assets/sandstorm/{texture}"));
            assert_non_empty(&path);
            let bytes = fs::read(&path).unwrap();
            assert!(bytes.len() >= 8, "texture too small: {}", path.display());
            assert_eq!(&bytes[..8], &PNG_HEADER, "invalid PNG header: {}", path.display());
        }
    }

    #[test]
    fn should_verify_phase29_recipes_exist() {
        for recipe in ["quantum_sleeper_pod", "quantum_mind_matrix"] {
            assert_non_empty(&horizon_path(&format!("data/sandstorm/recipe/{recipe}.json")));
        }
    }

    #[test]
    fn should_verify_phase29_loot_table_exists() {
        assert_non_empty(&horizon_path("data/sandstorm/loot_table/blocks/quantum_sleeper_pod.json"));
    }
}
