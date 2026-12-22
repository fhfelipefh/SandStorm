#[cfg(test)]
mod fase24_med_bay_and_magic_suppression_rules {
    use std::path::{Path, PathBuf};

    const PNG_HEADER: [u8; 8] = [0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A];

    const LANGUAGES: [&str; 3] = ["pt_br", "en_us", "es_es"];

    const LANGUAGE_KEYS: [&str; 8] = [
        "block.sandstorm.bio_regeneration_pod",
        "item.sandstorm.bio_regeneration_pod",
        "container.sandstorm.bio_regeneration_pod",
        "tooltip.sandstorm.bio_regeneration_pod_desc",
        "telemetry.sandstorm.medbay_entered",
        "telemetry.sandstorm.magic_suppressed",
        "telemetry.sandstorm.magic_suppressed_potions",
        "telemetry.sandstorm.anvil_redirect",
    ];

    const POD_TEXTURES: [&str; 6] = [
        "bio_regeneration_pod_front.png",
        "bio_regeneration_pod_front_active.png",
        "bio_regeneration_pod_top.png",
        "bio_regeneration_pod_top_active.png",
        "bio_regeneration_pod_side.png",
        "bio_regeneration_pod_bottom.png",
    ];

    fn horizon_path(relative: &str) -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join(relative)
    }

    fn assert_exists(path: &Path) {
        assert!(path.exists(), "Required file must exist: {}", path.display());
    }

    #[test]
    fn should_verify_all_overridden_vanilla_recipes_exist() {
        for recipe in ["enchanting_table.json", "brewing_stand.json", "anvil.json", "chipped_anvil.json", "damaged_anvil.json"] {
            assert_exists(&horizon_path("../src/main/resources/data/minecraft/recipe").join(recipe));
        }
    }

    #[test]
    fn should_verify_assets_and_textures_for_bio_regeneration_pod() {
        assert_exists(&horizon_path("assets/sandstorm/blockstates/bio_regeneration_pod.json"));
        assert_exists(&horizon_path("assets/sandstorm/models/block/bio_regeneration_pod.json"));
        assert_exists(&horizon_path("assets/sandstorm/models/block/bio_regeneration_pod_active.json"));
        assert_exists(&horizon_path("assets/sandstorm/models/item/bio_regeneration_pod.json"));
        assert_exists(&horizon_path("assets/sandstorm/items/bio_regeneration_pod.json"));
        assert_exists(&horizon_path("data/sandstorm/loot_table/blocks/bio_regeneration_pod.json"));
        assert_exists(&horizon_path("data/sandstorm/recipe/bio_regeneration_pod.json"));

        for texture in POD_TEXTURES {
            let path = horizon_path("assets/sandstorm/textures/block").join(texture);
            assert_exists(&path);
            let bytes = std::fs::read(&path).unwrap_or_default();
            assert_eq!(bytes.get(..8), Some(&PNG_HEADER[..]), "Valid PNG header required for {texture}");
        }
    }

    #[test]
    fn should_verify_localization_keys_present_across_all_languages() {
        for language in LANGUAGES {
            let path = horizon_path("assets/sandstorm/lang").join(format!("{language}.json"));
            assert_exists(&path);
            let contents = std::fs::read_to_string(&path).unwrap_or_default();
            for key in LANGUAGE_KEYS {
                assert!(
                    contents.contains(format!("\"{key}\"").as_str()),
                    "Key {key} must exist in {language}"
                );
            }
        }
    }
}
