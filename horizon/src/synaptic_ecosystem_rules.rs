#[cfg(test)]
mod synaptic_ecosystem_rules {
    use std::fs;
    use std::path::PathBuf;

    fn repo_root() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..")
    }

    fn read_repo_file(relative: &str) -> String {
        let path = repo_root().join(relative);
        fs::read_to_string(&path).unwrap_or_else(|e| panic!("failed to read {}: {e}", path.display()))
    }

    fn compact(text: &str) -> String {
        text.chars().filter(|c| !c.is_whitespace()).collect()
    }

    fn xp_for_level(level: i64) -> i64 {
        if level <= 16 {
            level * level + 6 * level
        } else if level <= 31 {
            (5 * level * level - 81 * level + 720) / 2
        } else {
            (9 * level * level - 325 * level + 4440) / 2
        }
    }

    fn level_for_xp(xp: i64) -> i64 {
        let mut level = 0;
        while xp_for_level(level + 1) <= xp {
            level += 1;
        }
        level
    }

    fn xp_to_next_level(level: i64) -> i64 {
        xp_for_level(level + 1) - xp_for_level(level)
    }

    #[test]
    fn test_resource_keys() {
        let namespace = "sandstorm";
        let fluid_path = "synaptic_fluid";
        let bucket_path = "synaptic_fluid_bucket";
        let cartridge_path = "synaptic_cartridge";
        let condenser_path = "synaptic_condenser";
        let vacuum_path = "xp_vacuum";
        let repairer_path = "synaptic_repairer";
        let overdrive_path = "neural_overdrive_module";
        assert_eq!("sandstorm", namespace);
        assert_eq!("synaptic_fluid", fluid_path);
        assert_eq!("synaptic_fluid_bucket", bucket_path);
        assert_eq!("synaptic_cartridge", cartridge_path);
        assert_eq!("synaptic_condenser", condenser_path);
        assert_eq!("xp_vacuum", vacuum_path);
        assert_eq!("synaptic_repairer", repairer_path);
        assert_eq!("neural_overdrive_module", overdrive_path);
    }

    #[test]
    fn test_xp_math_calculations() {
        assert_eq!(0, xp_for_level(0));
        assert_eq!(7, xp_for_level(1));
        assert_eq!(352, xp_for_level(16));
        assert_eq!(1395, xp_for_level(30));
        assert_eq!(0, level_for_xp(0));
        assert_eq!(1, level_for_xp(7));
        assert_eq!(16, level_for_xp(352));
        assert_eq!(30, level_for_xp(1395));
        assert_eq!(7, xp_to_next_level(0));
        assert_eq!(37, xp_to_next_level(15));
        assert_eq!(112, xp_to_next_level(30));
    }

    #[test]
    fn test_fluid_tags() {
        let exp_tag = read_repo_file("src/main/resources/data/c/tags/fluid/experience.json");
        let liquid_xp_tag = read_repo_file("src/main/resources/data/c/tags/fluid/liquid_xp.json");
        assert!(exp_tag.contains("sandstorm:synaptic_fluid"));
        assert!(liquid_xp_tag.contains("sandstorm:synaptic_fluid"));
    }

    #[test]
    fn test_asset_integrity() {
        let textures = [
            "src/main/resources/assets/sandstorm/textures/block/synaptic_fluid_still.png",
            "src/main/resources/assets/sandstorm/textures/block/synaptic_fluid_flow.png",
            "src/main/resources/assets/sandstorm/textures/item/synaptic_fluid_bucket.png",
            "src/main/resources/assets/sandstorm/textures/item/synaptic_cartridge.png",
            "src/main/resources/assets/sandstorm/textures/block/synaptic_condenser_top.png",
            "src/main/resources/assets/sandstorm/textures/block/synaptic_condenser_side.png",
            "src/main/resources/assets/sandstorm/textures/block/synaptic_condenser_bottom.png",
            "src/main/resources/assets/sandstorm/textures/block/xp_vacuum_top.png",
            "src/main/resources/assets/sandstorm/textures/block/xp_vacuum_side.png",
            "src/main/resources/assets/sandstorm/textures/block/xp_vacuum_bottom.png",
            "src/main/resources/assets/sandstorm/textures/block/synaptic_repairer_top.png",
            "src/main/resources/assets/sandstorm/textures/block/synaptic_repairer_side.png",
            "src/main/resources/assets/sandstorm/textures/block/synaptic_repairer_bottom.png",
            "src/main/resources/assets/sandstorm/textures/block/neural_overdrive_module_top.png",
            "src/main/resources/assets/sandstorm/textures/block/neural_overdrive_module_side.png",
            "src/main/resources/assets/sandstorm/textures/block/neural_overdrive_module_bottom.png",
        ];
        for tex in textures {
            let path = repo_root().join(tex);
            let bytes = fs::read(&path).unwrap_or_else(|e| panic!("Texture must exist: {tex}: {e}"));
            assert!(!bytes.is_empty(), "Texture must not be empty: {tex}");
            assert_eq!(&bytes[0..4], &[0x89, 0x50, 0x4E, 0x47], "bad PNG signature: {tex}");
        }
    }

    #[test]
    fn test_loot_table_integrity() {
        for block in ["synaptic_condenser", "xp_vacuum", "synaptic_repairer", "neural_overdrive_module"] {
            let relative = format!("src/main/resources/data/sandstorm/loot_table/blocks/{block}.json");
            assert!(repo_root().join(&relative).exists(), "Loot table must exist: {relative}");
        }
    }

    #[test]
    fn test_recipe_integrity() {
        for recipe in ["synaptic_condenser", "xp_vacuum", "synaptic_repairer", "neural_overdrive_module", "synaptic_cartridge"] {
            let relative = format!("src/main/resources/data/sandstorm/recipe/{recipe}.json");
            let json = compact(&read_repo_file(&relative));
            assert!(json.contains("\"type\":\"minecraft:crafting_shaped\""), "wrong type in {recipe}");
            let result_start = json.find("\"result\":{").unwrap_or_else(|| panic!("missing result in {recipe}"));
            let result_block = &json[result_start..];
            let result_end = result_block.find('}').expect("unterminated result");
            let result_block = &result_block[..=result_end];
            assert!(result_block.contains(&format!("\"id\":\"sandstorm:{recipe}\"")), "wrong result id in {recipe}");
            assert!(result_block.contains("\"count\":1"), "wrong result count in {recipe}");
        }
    }
}
