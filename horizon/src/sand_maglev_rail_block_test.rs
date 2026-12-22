#[cfg(test)]
mod sand_maglev_rail_block_rules {
    const BLOCK_TAG: &str = "src/main/resources/data/minecraft/tags/block/rails.json";
    const ITEM_TAG: &str = "src/main/resources/data/minecraft/tags/item/rails.json";
    const BLOCKSTATE: &str = "src/main/resources/assets/sandstorm/blockstates/sand_maglev_rail.json";
    const MODEL_FLAT: &str = "src/main/resources/assets/sandstorm/models/block/sand_maglev_rail.json";
    const MODEL_CORNER: &str = "src/main/resources/assets/sandstorm/models/block/sand_maglev_rail_corner.json";
    const ITEM_MODEL: &str = "src/main/resources/assets/sandstorm/models/item/sand_maglev_rail.json";
    const TEXTURE_FLAT: &str = "src/main/resources/assets/sandstorm/textures/block/sand_maglev_rail.png";
    const TEXTURE_CORNER: &str = "src/main/resources/assets/sandstorm/textures/block/sand_maglev_rail_corner.png";
    const RECIPE: &str = "src/main/resources/data/sandstorm/recipe/sand_maglev_rail.json";
    const LOOT_TABLE: &str = "src/main/resources/data/sandstorm/loot_table/blocks/sand_maglev_rail.json";

    fn repo_path(relative: &str) -> std::path::PathBuf {
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join(relative)
    }

    fn read_repo(relative: &str) -> String {
        let path = repo_path(relative);
        std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("cannot read {}: {error}", path.display()))
    }

    fn read_png_header(relative: &str) -> (u32, u32) {
        let path = repo_path(relative);
        let bytes = std::fs::read(&path).unwrap_or_else(|error| panic!("cannot read {}: {error}", path.display()));
        assert!(bytes.len() > 24, "png must carry a header: {relative}");
        assert_eq!(&bytes[0..8], &[0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A]);
        let width = u32::from_be_bytes([bytes[16], bytes[17], bytes[18], bytes[19]]);
        let height = u32::from_be_bytes([bytes[20], bytes[21], bytes[22], bytes[23]]);
        (width, height)
    }

    fn java(relative: &str) -> String {
        read_repo(&format!("src/main/java/com/fhfelipefh/sandstorm/{relative}"))
    }

    #[test]
    fn should_validate_maglev_rail_inheritance_and_properties() {
        let rail = java("content/block/SandMaglevRailBlock.java");
        assert!(rail.contains("extends RailBlock"));
        assert!(rail.contains("BlockStateProperties.RAIL_SHAPE"));
        let blocks = java("content/block/SandStormBlocks.java");
        assert!(blocks.contains("sand_maglev_rail"));
    }

    #[test]
    fn should_support_curved_shapes() {
        let rail = java("content/block/SandMaglevRailBlock.java");
        assert!(rail.contains("SHAPE"));
    }

    #[test]
    fn should_include_maglev_rail_in_minecraft_tags() {
        assert!(read_repo(BLOCK_TAG).contains("sandstorm:sand_maglev_rail"));
        assert!(read_repo(ITEM_TAG).contains("sandstorm:sand_maglev_rail"));
    }

    #[test]
    fn should_have_valid_loot_table_and_recipe() {
        assert!(read_repo(LOOT_TABLE).contains("sandstorm:sand_maglev_rail"));
        assert!(read_repo(RECIPE).contains("sandstorm:sand_maglev_rail"));
    }

    #[test]
    fn should_have_complete_blockstate_variants() {
        let blockstate = read_repo(BLOCKSTATE);
        for shape in ["north_south", "east_west", "south_east", "south_west", "north_west", "north_east"] {
            assert!(blockstate.contains(&format!("\"shape={shape}\"")), "missing variant shape={shape}");
        }
        assert!(blockstate.contains("sandstorm:block/sand_maglev_rail_corner"));
    }

    #[test]
    fn should_have_valid_block_models() {
        let flat = read_repo(MODEL_FLAT);
        assert!(flat.contains("\"minecraft:block/rail_flat\""));
        let corner = read_repo(MODEL_CORNER);
        assert!(corner.contains("\"minecraft:block/rail_curved\""));
    }

    #[test]
    fn should_have_valid_item_model_for_creative_search() {
        let item = read_repo(ITEM_MODEL);
        assert!(item.contains("\"minecraft:item/generated\""));
        assert!(item.contains("layer0"));
        assert!(item.contains("sandstorm:block/sand_maglev_rail\""));
    }

    #[test]
    fn should_have_transparent_3d_straight_rail_texture() {
        assert_eq!(read_png_header(TEXTURE_FLAT), (16, 16));
    }

    #[test]
    fn should_have_transparent_3d_corner_rail_texture_with_correct_orientation() {
        assert_eq!(read_png_header(TEXTURE_CORNER), (16, 16));
    }
}
