#[cfg(test)]
mod trial_chamber_technological_integration_test {
    use std::fs;
    use std::path::PathBuf;

    const PNG_SIGNATURE: [u8; 8] = [0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A];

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

    #[test]
    fn trial_chambers_must_be_enabled_in_desert_biome() {
        let relative = "src/main/resources/data/minecraft/tags/worldgen/biome/has_structure/trial_chambers.json";
        assert!(repo_root().join(relative).exists(), "trial_chambers.json must exist");
        let json = compact(&read_repo_file(relative));
        assert!(json.contains("\"replace\":true"));
        assert!(json.contains("\"values\":[\"minecraft:desert\"]"));
    }

    #[test]
    fn technological_lang_overrides_must_exist() {
        for lang in ["en_us.json", "pt_br.json", "es_es.json"] {
            let relative = format!("src/main/resources/assets/minecraft/lang/{lang}");
            assert!(repo_root().join(&relative).exists(), "Language file must exist: {lang}");
            let content = read_repo_file(&relative);
            assert!(content.contains("item.minecraft.mace"));
            assert!(content.contains("item.minecraft.breeze_rod"));
            assert!(content.contains("item.minecraft.wind_charge"));
            assert!(content.contains("entity.minecraft.breeze"));
            assert!(content.contains("block.minecraft.trial_spawner"));
            assert!(content.contains("block.minecraft.vault"));
        }
    }

    #[test]
    fn technological_textures_must_be_valid_pngs() {
        let textures = [
            "src/main/resources/assets/minecraft/textures/item/mace.png",
            "src/main/resources/assets/minecraft/textures/item/breeze_rod.png",
            "src/main/resources/assets/minecraft/textures/item/wind_charge.png",
            "src/main/resources/assets/minecraft/textures/entity/breeze/breeze.png",
            "src/main/resources/assets/minecraft/textures/entity/breeze/breeze_wind.png",
        ];
        for relative in textures {
            let path = repo_root().join(relative);
            assert!(path.exists(), "Texture must exist: {relative}");
            let bytes = fs::read(&path).unwrap_or_else(|e| panic!("failed to read {relative}: {e}"));
            assert!(bytes.len() > 8, "Texture must not be empty: {relative}");
            assert_eq!(&bytes[..8], &PNG_SIGNATURE, "Invalid PNG signature in {relative}");
        }
    }

    #[test]
    fn suit_glider_module_recipe_from_actuator_must_be_valid() {
        let relative = "src/main/resources/data/sandstorm/recipe/suit_glider_module_from_actuator.json";
        assert!(repo_root().join(relative).exists());
        let content = read_repo_file(relative);
        assert!(content.contains("minecraft:breeze_rod"));
        assert!(content.contains("sandstorm:suit_glider_module"));
    }

    #[test]
    fn showcase_must_include_trial_chamber_equipment() {
        let relative = "src/main/java/com/fhfelipefh/sandstorm/content/world/ShowcaseAutomation.java";
        assert!(repo_root().join(relative).exists());
        let content = read_repo_file(relative);
        assert!(content.contains("Items.MACE"));
        assert!(content.contains("Items.WIND_CHARGE"));
        assert!(content.contains("Items.BREEZE_ROD"));
        assert!(content.contains("Items.TRIAL_KEY"));
        assert!(content.contains("Items.OMINOUS_TRIAL_KEY"));
    }
}
