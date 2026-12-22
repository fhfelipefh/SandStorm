#[cfg(test)]
mod deepslate_tools_rules {
    use std::fs;
    use std::path::{Path, PathBuf};

    fn horizon_path(relative: &str) -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join(relative)
    }

    fn read_compact(relative: &str) -> String {
        fs::read_to_string(horizon_path(relative))
            .unwrap_or_else(|e| panic!("cannot read {relative}: {e}"))
            .chars()
            .filter(|c| !c.is_whitespace())
            .collect()
    }

    #[test]
    #[ignore = "no crate counterpart: DEEPSLATE_TOOL_MATERIAL and BlockTags are Minecraft runtime values"]
    fn should_have_correct_tool_material_properties() {}

    #[test]
    #[ignore = "no crate counterpart: TechnologyToolRestrictionHandler.is_authorized_mining_tool is private to technology_tool_restriction_handler_rules"]
    fn should_authorize_deepslate_mining_tools() {}

    #[test]
    fn should_have_complete_and_valid_recipes_for_deepslate_tools() {
        let plate = read_compact("data/sandstorm/recipe/deepslate_composite_plate.json");
        assert!(plate.contains("\"type\":\"minecraft:crafting_shaped\""));
        assert!(plate.contains("\"id\":\"sandstorm:deepslate_composite_plate\""));
        assert!(plate.contains("\"count\":2"));

        let pickaxe = read_compact("data/sandstorm/recipe/deepslate_pickaxe.json");
        assert!(pickaxe.contains("\"type\":\"minecraft:crafting_shaped\""));
        assert!(pickaxe.contains("\"id\":\"sandstorm:deepslate_pickaxe\""));
        assert!(pickaxe.contains("\"count\":1"));

        let paxel = read_compact("data/sandstorm/recipe/deepslate_paxel.json");
        assert!(paxel.contains("\"type\":\"minecraft:crafting_shapeless\""));
        assert!(paxel.contains("\"id\":\"sandstorm:deepslate_paxel\""));
        assert!(paxel.contains("\"count\":1"));

        let multitool = read_compact("data/sandstorm/recipe/deepslate_multitool.json");
        assert!(multitool.contains("\"type\":\"minecraft:crafting_shapeless\""));
        assert!(multitool.contains("\"id\":\"sandstorm:deepslate_multitool\""));
        assert!(multitool.contains("\"count\":1"));
    }

    #[test]
    fn should_have_item_tags_correctly_configured() {
        let pickaxes = read_compact("data/minecraft/tags/item/pickaxes.json");
        assert!(pickaxes.contains("sandstorm:deepslate_pickaxe"));
        assert!(pickaxes.contains("sandstorm:deepslate_paxel"));
        assert!(pickaxes.contains("sandstorm:deepslate_multitool"));

        let shovels = read_compact("data/minecraft/tags/item/shovels.json");
        assert!(shovels.contains("sandstorm:deepslate_paxel"));
        assert!(shovels.contains("sandstorm:deepslate_multitool"));

        let axes = read_compact("data/minecraft/tags/item/axes.json");
        assert!(axes.contains("sandstorm:deepslate_multitool"));

        let repair = read_compact("data/sandstorm/tags/item/deepslate_tool_materials.json");
        assert!(repair.contains("sandstorm:deepslate_composite_plate"));
    }

    #[test]
    fn should_have_matching_item_assets_and_textures() {
        for name in ["deepslate_composite_plate", "deepslate_pickaxe", "deepslate_paxel", "deepslate_multitool"] {
            let definition = format!("assets/sandstorm/items/{name}.json");
            let model = format!("assets/sandstorm/models/item/{name}.json");
            let texture = horizon_path(&format!("assets/sandstorm/textures/item/{name}.png"));

            assert!(horizon_path(&definition).exists());
            assert!(horizon_path(&model).exists());
            assert!(texture.exists());
            assert!(fs::metadata(&texture).unwrap().len() > 100);

            let compact = read_compact(&definition);
            assert!(compact.contains(&format!("\"model\":\"sandstorm:item/{name}\"")));
        }
    }
}
