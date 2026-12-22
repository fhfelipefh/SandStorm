#[cfg(test)]
mod fase24_med_bay_and_magic_suppression_rules {
    use std::fs;
    use std::path::{Path, PathBuf};

    const PNG_HEADER: [u8; 8] = [0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A];

    const POD_TEXTURES: [&str; 6] = [
        "bio_regeneration_pod_front.png",
        "bio_regeneration_pod_front_active.png",
        "bio_regeneration_pod_top.png",
        "bio_regeneration_pod_top_active.png",
        "bio_regeneration_pod_side.png",
        "bio_regeneration_pod_bottom.png",
    ];

    const LOCALIZATION_KEYS: [&str; 8] = [
        "block.sandstorm.bio_regeneration_pod",
        "item.sandstorm.bio_regeneration_pod",
        "container.sandstorm.bio_regeneration_pod",
        "tooltip.sandstorm.bio_regeneration_pod_desc",
        "telemetry.sandstorm.medbay_entered",
        "telemetry.sandstorm.magic_suppressed",
        "telemetry.sandstorm.magic_suppressed_potions",
        "telemetry.sandstorm.anvil_redirect",
    ];

    fn horizon_path(relative: &str) -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join(relative)
    }

    #[test]
    #[ignore = "no crate counterpart: ResourceKey.create and SandStormMod.itemKey need the Minecraft registry runtime"]
    fn should_register_keys_for_bio_regeneration_pod_and_med_bay_seat() {}

    #[test]
    #[ignore = "no crate counterpart: BioRegenerationPodBlock properties need Minecraft BlockState"]
    fn should_validate_bio_regeneration_pod_block_properties() {}

    #[test]
    #[ignore = "no crate counterpart: BioRegenerationPodBlockEntity fluid storage needs the Fabric transfer runtime"]
    fn should_expose_fluid_storage_for_bio_regeneration_pod() {}

    #[test]
    #[ignore = "no crate counterpart: BioRegenerationPodBlockEntity is Java-only"]
    fn should_initialize_bio_regeneration_pod_block_entity_and_verify_state() {}

    #[test]
    #[ignore = "no crate counterpart: BioRegenerationPodBlockEntity slot faces need the Minecraft container API"]
    fn should_verify_slot_automation_rules_for_block_entity() {}

    #[test]
    #[ignore = "no crate counterpart: BioRegenerationPodMenu needs the Minecraft container and slot runtime"]
    fn should_verify_bio_regeneration_pod_menu_instantiation_and_data() {}

    #[test]
    #[ignore = "no crate counterpart: MagicSuppressionHandler block interception needs Minecraft Block"]
    fn should_verify_magic_suppression_handler_block_interception() {}

    #[test]
    #[ignore = "no crate counterpart: MagicSuppressionHandler item interception needs Minecraft Item"]
    fn should_verify_magic_suppression_handler_item_interception() {}

    #[test]
    #[ignore = "no crate counterpart: MagicSuppressionHandler entity type interception needs BuiltInRegistries"]
    fn should_verify_magic_suppression_handler_entity_type_interception() {}

    #[test]
    fn should_verify_all_overridden_vanilla_recipes_exist() {
        for recipe in ["enchanting_table.json", "brewing_stand.json", "anvil.json", "chipped_anvil.json", "damaged_anvil.json"] {
            let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join(format!("src/main/resources/data/minecraft/recipe/{recipe}"));
            assert!(path.exists(), "overridden vanilla recipe must exist: {recipe}");
        }
    }

    #[test]
    fn should_verify_assets_and_textures_for_bio_regeneration_pod() {
        for asset in [
            "assets/sandstorm/blockstates/bio_regeneration_pod.json",
            "assets/sandstorm/models/block/bio_regeneration_pod.json",
            "assets/sandstorm/models/block/bio_regeneration_pod_active.json",
            "assets/sandstorm/models/item/bio_regeneration_pod.json",
            "assets/sandstorm/items/bio_regeneration_pod.json",
            "data/sandstorm/loot_table/blocks/bio_regeneration_pod.json",
            "data/sandstorm/recipe/bio_regeneration_pod.json",
        ] {
            assert!(horizon_path(asset).exists(), "missing: {asset}");
        }
        for texture in POD_TEXTURES {
            let bytes = fs::read(horizon_path(&format!("assets/sandstorm/textures/block/{texture}")))
                .unwrap_or_else(|e| panic!("texture must exist: {texture}: {e}"));
            assert!(bytes.len() >= 8, "texture too small: {texture}");
            assert_eq!(&bytes[..8], &PNG_HEADER, "valid PNG header required for {texture}");
        }
    }

    #[test]
    fn should_verify_localization_keys_present_across_all_languages() {
        for lang in ["pt_br", "en_us", "es_es"] {
            let content = fs::read_to_string(horizon_path(&format!("assets/sandstorm/lang/{lang}.json")))
                .unwrap_or_else(|_| panic!("lang file must exist: {lang}"));
            for key in LOCALIZATION_KEYS {
                assert!(content.contains(&format!("\"{key}\"")), "missing {key} in {lang}");
            }
        }
    }
}
