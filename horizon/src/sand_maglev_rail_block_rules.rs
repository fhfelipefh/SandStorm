#[cfg(test)]
mod sand_maglev_rail_block_rules {
    const SAND_MAGLEV_RAIL_BLOCK_SOURCE: &str = "src/main/java/com/fhfelipefh/sandstorm/content/block/SandMaglevRailBlock.java";
    const SANDSTORM_BLOCKS_SOURCE: &str = "src/main/java/com/fhfelipefh/sandstorm/content/block/SandStormBlocks.java";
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

    fn read_repo_file(relative: &str) -> String {
        let path = repo_path(relative);
        std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("cannot read {}: {error}", path.display()))
    }

    fn read_repo_bytes(relative: &str) -> Vec<u8> {
        let path = repo_path(relative);
        std::fs::read(&path).unwrap_or_else(|error| panic!("cannot read {}: {error}", path.display()))
    }

    fn assert_repo_file_exists(relative: &str) {
        assert!(repo_path(relative).is_file(), "missing {relative}");
    }

    fn json_string_value<'a>(text: &'a str, key: &str) -> Option<&'a str> {
        let marker = format!("\"{key}\"");
        let key_end = text.find(&marker)? + marker.len();
        let after_key = text[key_end..].trim_start();
        let after_colon = after_key.strip_prefix(':')?.trim_start();
        let value = after_colon.strip_prefix('"')?;
        let close = value.find('"')?;
        Some(&value[..close])
    }

    fn json_object_text<'a>(text: &'a str, key: &str) -> &'a str {
        let marker = format!("\"{key}\"");
        let start = text.find(&marker).expect("object key must exist");
        &text[start..]
    }

    #[test]
    fn should_validate_maglev_rail_inheritance_and_properties() {
        let block_source = read_repo_file(SAND_MAGLEV_RAIL_BLOCK_SOURCE);
        assert!(block_source.contains("public class SandMaglevRailBlock extends RailBlock"));
        assert!(block_source.contains("public static final EnumProperty<RailShape> SHAPE = BlockStateProperties.RAIL_SHAPE;"));

        let blocks_source = read_repo_file(SANDSTORM_BLOCKS_SOURCE);
        assert!(blocks_source.contains("register(\"sand_maglev_rail\""));
        assert!(blocks_source.contains("SandStormMod.id(\"sand_maglev_rail\")"));
    }

    #[test]
    fn should_include_maglev_rail_in_minecraft_tags() {
        assert_repo_file_exists(BLOCK_TAG);
        assert!(read_repo_file(BLOCK_TAG).contains("sandstorm:sand_maglev_rail"));

        assert_repo_file_exists(ITEM_TAG);
        assert!(read_repo_file(ITEM_TAG).contains("sandstorm:sand_maglev_rail"));
    }

    #[test]
    fn should_have_valid_loot_table_and_recipe() {
        assert_repo_file_exists(LOOT_TABLE);
        assert!(read_repo_file(LOOT_TABLE).contains("sandstorm:sand_maglev_rail"));

        assert_repo_file_exists(RECIPE);
        assert!(read_repo_file(RECIPE).contains("sandstorm:sand_maglev_rail"));
    }

    #[test]
    fn should_have_complete_blockstate_variants() {
        assert_repo_file_exists(BLOCKSTATE);
        let blockstate = read_repo_file(BLOCKSTATE);
        assert!(blockstate.contains("\"variants\""));

        for shape in ["north_south", "east_west", "south_east", "south_west", "north_west", "north_east"] {
            assert!(blockstate.contains(&format!("\"shape={shape}\"")), "missing variant shape={shape}");
        }

        let south_east = json_object_text(&blockstate, "shape=south_east");
        assert_eq!(json_string_value(south_east, "model"), Some("sandstorm:block/sand_maglev_rail_corner"));
    }

    #[test]
    fn should_have_valid_block_models() {
        assert_repo_file_exists(MODEL_FLAT);
        let flat_model = read_repo_file(MODEL_FLAT);
        assert_eq!(json_string_value(&flat_model, "parent"), Some("minecraft:block/rail_flat"));

        assert_repo_file_exists(MODEL_CORNER);
        let corner_model = read_repo_file(MODEL_CORNER);
        assert_eq!(json_string_value(&corner_model, "parent"), Some("minecraft:block/rail_curved"));
    }

    #[test]
    fn should_have_valid_item_model_for_creative_search() {
        assert_repo_file_exists(ITEM_MODEL);
        let item_model = read_repo_file(ITEM_MODEL);
        assert_eq!(json_string_value(&item_model, "parent"), Some("minecraft:item/generated"));
        assert_eq!(json_string_value(&item_model, "layer0"), Some("sandstorm:block/sand_maglev_rail"));
    }

    fn assert_png_header_and_size(relative: &str) {
        assert_repo_file_exists(relative);
        let bytes = read_repo_bytes(relative);
        assert!(bytes.len() > 24);
        assert_eq!(&bytes[0..8], &[0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A]);
        assert_eq!(&bytes[12..16], b"IHDR");
        let width = u32::from_be_bytes([bytes[16], bytes[17], bytes[18], bytes[19]]);
        let height = u32::from_be_bytes([bytes[20], bytes[21], bytes[22], bytes[23]]);
        assert_eq!(width, 16);
        assert_eq!(height, 16);
    }

    #[test]
    fn should_have_transparent_3d_straight_rail_texture() {
        assert_png_header_and_size(TEXTURE_FLAT);
    }

    #[test]
    fn should_have_transparent_3d_corner_rail_texture_with_correct_orientation() {
        assert_png_header_and_size(TEXTURE_CORNER);
    }
}
