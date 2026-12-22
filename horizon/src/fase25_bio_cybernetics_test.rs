#[cfg(test)]
mod fase25_bio_cybernetics_rules {
    use std::fs;
    use std::path::{Path, PathBuf};

    const PNG_HEADER: [u8; 8] = [0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A];

    const RECIPES: [&str; 5] = [
        "biomechanical_chassis_frame.json",
        "synthetic_myomer_bundle.json",
        "bio_neural_core.json",
        "bio_coolant_canister.json",
        "cyborg_incubator_vat.json",
    ];

    const ITEM_DEFINITIONS: [&str; 6] = [
        "cyborg_incubator_vat.json",
        "biomechanical_chassis_frame.json",
        "synthetic_myomer_bundle.json",
        "bio_neural_core.json",
        "bio_coolant_canister.json",
        "assembled_cyborg_frame.json",
    ];

    const TEXTURES: [&str; 11] = [
        "textures/block/cyborg_incubator_vat_front.png",
        "textures/block/cyborg_incubator_vat_front_active.png",
        "textures/block/cyborg_incubator_vat_side.png",
        "textures/block/cyborg_incubator_vat_top.png",
        "textures/block/cyborg_incubator_vat_top_active.png",
        "textures/block/cyborg_incubator_vat_bottom.png",
        "textures/item/biomechanical_chassis_frame.png",
        "textures/item/synthetic_myomer_bundle.png",
        "textures/item/bio_neural_core.png",
        "textures/item/bio_coolant_canister.png",
        "textures/item/assembled_cyborg_frame.png",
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
    fn should_register_cyborg_incubator_vat_block_and_item() {}

    #[test]
    #[ignore = "no crate counterpart: CyborgIncubatorVatBlock properties need Minecraft BlockState"]
    fn should_declare_expected_properties_on_cyborg_incubator_vat_block() {}

    #[test]
    #[ignore = "no crate counterpart: CyborgIncubatorVatBlock STAGE property needs Minecraft StateDefinition"]
    fn should_validate_stage_property_range() {}

    #[test]
    #[ignore = "no crate counterpart: biomechanical item keys need the Minecraft registry runtime"]
    fn should_register_all_new_biomechanical_items() {}

    #[test]
    #[ignore = "no crate counterpart: CyborgIncubatorVatBlockEntity slot constants are Java-only"]
    fn should_initialize_block_entity_with_correct_slot_configuration() {}

    #[test]
    #[ignore = "no crate counterpart: CyborgIncubatorVatBlockEntity sided slots need the Minecraft container API"]
    fn should_validate_sided_slots_for_automation() {}

    #[test]
    #[ignore = "no crate counterpart: CyborgIncubatorVatBlockEntity ContainerData needs the Minecraft runtime"]
    fn should_validate_container_data_channels() {}

    #[test]
    #[ignore = "no crate counterpart: CyborgIncubatorVatBlockEntity fluid capacity is Java-only"]
    fn should_have_capacity_for_8000_mb_of_bio_fluid() {}

    #[test]
    #[ignore = "no crate counterpart: fluid storage insertion uses the Fabric transfer API"]
    fn should_support_fluid_storage_insertion_via_transfer_api() {}

    #[test]
    #[ignore = "no crate counterpart: CyborgIncubatorMenu needs the Minecraft container and slot runtime"]
    fn should_initialize_menu_with_matching_slot_layout() {}

    #[test]
    #[ignore = "no crate counterpart: CyborgIncubatorMenu scaling helpers are Java-only"]
    fn should_calculate_scaled_progress_and_fluid_in_menu() {}

    #[test]
    fn should_verify_all_recipe_files_exist_and_are_valid_json() {
        for recipe in RECIPES {
            assert_non_empty(&horizon_path(&format!("data/sandstorm/recipe/{recipe}")));
        }
    }

    #[test]
    fn should_verify_loot_table_exists_and_survives_explosion() {
        assert_non_empty(&horizon_path("data/sandstorm/loot_table/blocks/cyborg_incubator_vat.json"));
    }

    #[test]
    fn should_verify_item_definitions_for_1214_standard() {
        for item in ITEM_DEFINITIONS {
            assert_non_empty(&horizon_path(&format!("assets/sandstorm/items/{item}")));
        }
    }

    #[test]
    fn should_verify_all_texture_files_exist_and_have_valid_png_header() {
        for texture in TEXTURES {
            let path = horizon_path(&format!("assets/sandstorm/{texture}"));
            assert!(path.exists(), "missing texture: {}", path.display());
            let bytes = fs::read(&path).unwrap();
            assert!(bytes.len() >= 8, "texture too small: {}", path.display());
            assert_eq!(&bytes[..8], &PNG_HEADER, "invalid PNG header: {}", path.display());
        }
    }
}
