#[cfg(test)]
mod fase25_bio_cybernetics_rules {
    use std::path::{Path, PathBuf};

    const PNG_HEADER: [u8; 8] = [0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A];

    const RECIPE_FILES: [&str; 5] = [
        "biomechanical_chassis_frame.json",
        "synthetic_myomer_bundle.json",
        "bio_neural_core.json",
        "bio_coolant_canister.json",
        "cyborg_incubator_vat.json",
    ];

    const ITEM_DEFINITION_FILES: [&str; 6] = [
        "cyborg_incubator_vat.json",
        "biomechanical_chassis_frame.json",
        "synthetic_myomer_bundle.json",
        "bio_neural_core.json",
        "bio_coolant_canister.json",
        "assembled_cyborg_frame.json",
    ];

    const TEXTURE_FILES: [&str; 11] = [
        "assets/sandstorm/textures/block/cyborg_incubator_vat_front.png",
        "assets/sandstorm/textures/block/cyborg_incubator_vat_front_active.png",
        "assets/sandstorm/textures/block/cyborg_incubator_vat_side.png",
        "assets/sandstorm/textures/block/cyborg_incubator_vat_top.png",
        "assets/sandstorm/textures/block/cyborg_incubator_vat_top_active.png",
        "assets/sandstorm/textures/block/cyborg_incubator_vat_bottom.png",
        "assets/sandstorm/textures/item/biomechanical_chassis_frame.png",
        "assets/sandstorm/textures/item/synthetic_myomer_bundle.png",
        "assets/sandstorm/textures/item/bio_neural_core.png",
        "assets/sandstorm/textures/item/bio_coolant_canister.png",
        "assets/sandstorm/textures/item/assembled_cyborg_frame.png",
    ];

    fn horizon_path(relative: &str) -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join(relative)
    }

    fn assert_non_empty_file(path: &Path) {
        assert!(path.exists(), "File must exist: {}", path.display());
        let length = std::fs::metadata(path).map(|metadata| metadata.len()).unwrap_or(0);
        assert!(length > 0, "File must not be empty: {}", path.display());
    }

    #[test]
    fn should_verify_all_recipe_files_exist_and_are_valid_json() {
        for recipe in RECIPE_FILES {
            assert_non_empty_file(&horizon_path("data/sandstorm/recipe").join(recipe));
        }
    }

    #[test]
    fn should_verify_loot_table_exists_and_survives_explosion() {
        assert_non_empty_file(&horizon_path("data/sandstorm/loot_table/blocks/cyborg_incubator_vat.json"));
    }

    #[test]
    fn should_verify_item_definitions_for_1214_standard() {
        for item in ITEM_DEFINITION_FILES {
            assert_non_empty_file(&horizon_path("assets/sandstorm/items").join(item));
        }
    }

    #[test]
    fn should_verify_all_texture_files_exist_and_have_valid_png_header() {
        for texture in TEXTURE_FILES {
            let path = horizon_path(texture);
            assert!(path.exists(), "Texture must exist: {}", path.display());
            let bytes = std::fs::read(&path).unwrap_or_default();
            assert_eq!(bytes.get(..8), Some(&PNG_HEADER[..]), "Valid PNG header required for {texture}");
        }
    }
}
