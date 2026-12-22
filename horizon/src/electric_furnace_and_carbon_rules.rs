#[cfg(test)]
mod electric_furnace_and_carbon_rules {
    use std::fs;
    use std::path::{Path, PathBuf};

    fn horizon_path(relative: &str) -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join(relative)
    }

    fn read(relative: &str) -> String {
        fs::read_to_string(horizon_path(relative)).unwrap_or_else(|e| panic!("cannot read {relative}: {e}"))
    }

    #[test]
    #[ignore = "no crate counterpart: ResourceKey.create needs the Minecraft registry runtime"]
    fn test_resource_keys() {}

    #[test]
    #[ignore = "no crate counterpart: AtmosphericCarbonExtractorMenu and block entity need Minecraft menu and slot runtime"]
    fn test_atmospheric_carbon_extractor_menu_and_combustion() {}

    #[test]
    fn test_recipes_and_loot_tables_files() {
        assert!(horizon_path("data/sandstorm/recipe/electric_arc_furnace.json").exists());
        assert!(horizon_path("data/sandstorm/recipe/atmospheric_carbon_extractor.json").exists());

        let recipe1 = read("data/sandstorm/recipe/electric_arc_furnace.json");
        assert!(recipe1.contains("sandstorm:electric_arc_furnace"));
        assert!(recipe1.contains("sandstorm:sandstone_furnace"));
        assert!(recipe1.contains("minecraft:copper_ingot"));

        let recipe2 = read("data/sandstorm/recipe/atmospheric_carbon_extractor.json");
        assert!(recipe2.contains("sandstorm:atmospheric_carbon_extractor"));
        assert!(recipe2.contains("minecraft:iron_bars"));
        assert!(recipe2.contains("minecraft:copper_ingot"));

        assert!(horizon_path("data/sandstorm/loot_table/blocks/electric_arc_furnace.json").exists());
        assert!(horizon_path("data/sandstorm/loot_table/blocks/atmospheric_carbon_extractor.json").exists());

        let pickaxe_tag = read("data/minecraft/tags/block/mineable/pickaxe.json");
        assert!(pickaxe_tag.contains("sandstorm:electric_arc_furnace"));
        assert!(pickaxe_tag.contains("sandstorm:atmospheric_carbon_extractor"));
    }

    #[test]
    fn test_asset_integrity() {
        let textures = [
            "electric_arc_furnace_bottom.png",
            "electric_arc_furnace_top.png",
            "electric_arc_furnace_side.png",
            "electric_arc_furnace_front.png",
            "electric_arc_furnace_front_on.png",
            "atmospheric_carbon_extractor_bottom.png",
            "atmospheric_carbon_extractor_top.png",
            "atmospheric_carbon_extractor_side.png",
            "atmospheric_carbon_extractor_front.png",
            "atmospheric_carbon_extractor_front_on.png",
        ];
        const PNG_HEADER: [u8; 8] = [0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A];
        for file in textures {
            let bytes = fs::read(horizon_path(&format!("assets/sandstorm/textures/block/{file}")))
                .unwrap_or_else(|e| panic!("texture must exist: {file}: {e}"));
            assert!(bytes.len() >= 16, "texture must not be empty: {file}");
            assert_eq!(&bytes[..8], &PNG_HEADER, "invalid PNG signature in {file}");
        }

        let assets = [
            "assets/sandstorm/blockstates/electric_arc_furnace.json",
            "assets/sandstorm/models/block/electric_arc_furnace.json",
            "assets/sandstorm/models/block/electric_arc_furnace_on.json",
            "assets/sandstorm/models/item/electric_arc_furnace.json",
            "assets/sandstorm/items/electric_arc_furnace.json",
            "assets/sandstorm/blockstates/atmospheric_carbon_extractor.json",
            "assets/sandstorm/models/block/atmospheric_carbon_extractor.json",
            "assets/sandstorm/models/block/atmospheric_carbon_extractor_on.json",
            "assets/sandstorm/models/item/atmospheric_carbon_extractor.json",
            "assets/sandstorm/items/atmospheric_carbon_extractor.json",
        ];
        for asset in assets {
            let path = horizon_path(asset);
            assert!(path.exists(), "asset file must exist: {asset}");
            assert!(fs::metadata(&path).unwrap().len() > 0, "asset file must not be empty: {asset}");
        }
    }
}
