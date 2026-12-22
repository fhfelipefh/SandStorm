#[cfg(test)]
mod fase16_biomes_and_features_rules {
    use std::fs;
    use std::path::{Path, PathBuf};

    const BLOCKS: [&str; 5] = ["fulgurite_glass", "electrified_sand", "fossilized_amber", "thermal_spring_stone", "ancient_reed_block"];

    fn horizon_path(relative: &str) -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join(relative)
    }

    #[test]
    #[ignore = "no crate counterpart: ResourceKey.create needs the Minecraft registry runtime"]
    fn should_register_phase16_blocks_and_items() {}

    #[test]
    #[ignore = "no crate counterpart: SandStormWorldGen placed feature keys need the Minecraft registry runtime"]
    fn should_have_valid_phase16_placed_feature_keys() {}

    #[test]
    fn should_have_valid_loot_tables_for_phase16_blocks() {
        for block in BLOCKS {
            let path = horizon_path(&format!("data/sandstorm/loot_table/blocks/{block}.json"));
            assert!(path.exists(), "loot table missing for {block}");
            let content = fs::read_to_string(&path).unwrap();
            assert!(content.contains("\"type\""));
            assert!(content.contains("\"pools\""));
        }
    }

    #[test]
    fn should_have_complete_assets_for_phase16() {
        for block in BLOCKS {
            for asset in [
                format!("assets/sandstorm/blockstates/{block}.json"),
                format!("assets/sandstorm/models/block/{block}.json"),
                format!("assets/sandstorm/models/item/{block}.json"),
                format!("assets/sandstorm/items/{block}.json"),
            ] {
                assert!(horizon_path(&asset).exists(), "missing: {asset}");
            }
        }
        for item in ["ancient_seed", "ancient_reed"] {
            for asset in [
                format!("assets/sandstorm/models/item/{item}.json"),
                format!("assets/sandstorm/items/{item}.json"),
                format!("assets/sandstorm/textures/item/{item}.png"),
            ] {
                assert!(horizon_path(&asset).exists(), "missing: {asset}");
            }
        }
    }
}
