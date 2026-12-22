#[cfg(test)]
mod fase17_logistics_and_industry_rules {
    use std::fs;
    use std::path::{Path, PathBuf};

    const BLOCKS: [&str; 3] = ["sand_maglev_rail", "habitat_dome", "auto_assembly_line"];

    fn horizon_path(relative: &str) -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join(relative)
    }

    #[test]
    #[ignore = "no crate counterpart: ResourceKey.create and MenuType keys need the Minecraft registry runtime"]
    fn should_register_phase17_block_keys_and_menus() {}

    #[test]
    #[ignore = "no crate counterpart: AutoAssemblyLineMenu needs the Minecraft container and slot runtime"]
    fn should_create_auto_assembly_line_menu_and_verify_slots() {}

    #[test]
    fn should_have_complete_assets_for_phase17() {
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
    }

    #[test]
    fn should_have_valid_recipes_for_phase17() {
        for recipe in BLOCKS {
            let path = horizon_path(&format!("data/sandstorm/recipe/{recipe}.json"));
            assert!(path.exists(), "missing recipe: {recipe}");
            let content = fs::read_to_string(&path).unwrap();
            assert!(content.contains("\"type\""));
            assert!(content.contains("\"result\""));
        }
    }

    #[test]
    fn should_have_valid_loot_tables_for_phase17() {
        for block in BLOCKS {
            let path = horizon_path(&format!("data/sandstorm/loot_table/blocks/{block}.json"));
            assert!(path.exists(), "missing loot table: {block}");
            let content = fs::read_to_string(&path).unwrap();
            assert!(content.contains("\"type\""));
            assert!(content.contains("\"pools\""));
        }
    }
}
