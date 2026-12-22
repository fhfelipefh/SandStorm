#[cfg(test)]
mod sand_storm_world_preset_rules {
    use std::fs;
    use std::path::PathBuf;

    const DATA: &str = "src/main/resources/data";
    const ASSETS: &str = "src/main/resources/assets";

    fn repo_root() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..")
    }

    fn exists(relative: &str) -> bool {
        repo_root().join(relative).exists()
    }

    fn read(relative: &str) -> String {
        let path = repo_root().join(relative);
        fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
    }

    fn json_value(text: &str, key: &str) -> Option<String> {
        let marker = format!("\"{key}\"");
        let start = text.find(&marker)? + marker.len();
        let rest = text[start..].trim_start().strip_prefix(':')?.trim_start();
        let end = rest.find(|c: char| c == ',' || c == '}' || c == '\n' || c == '\r').unwrap_or(rest.len());
        Some(rest[..end].trim().trim_matches('"').to_string())
    }

    #[test]
    fn should_define_valid_desert_planet_key() {
        let source = read("src/main/java/com/fhfelipefh/sandstorm/content/world/SandStormWorldPresets.java");
        assert!(source.contains("DESERT_PLANET"));
        assert!(source.contains("\"desert_planet\""));
        assert!(source.contains("SandStormMod.id(\"desert_planet\")"));
    }

    #[test]
    fn should_not_contain_vanilla_destructive_overrides() {
        assert!(!exists(&format!("{DATA}/minecraft/dimension/overworld.json")));
        assert!(!exists(&format!("{DATA}/minecraft/worldgen/world_preset/normal.json")));
        assert!(!exists(&format!("{DATA}/minecraft/worldgen/noise_settings/overworld.json")));
    }

    #[test]
    fn should_have_valid_desert_planet_preset_structure() {
        let path = format!("{DATA}/sandstorm/worldgen/world_preset/desert_planet.json");
        assert!(exists(&path));
        let text = read(&path);

        assert!(text.contains("\"dimensions\""));
        assert!(text.contains("\"minecraft:overworld\""));
        assert!(text.contains("\"minecraft:noise\""));
        assert!(text.contains("\"sandstorm:desert_planet\""));
        assert!(text.contains("\"minecraft:multi_noise\""));
        assert!(text.contains("\"minecraft:desert\""));
        assert!(text.contains("\"minecraft:sulfur_caves\""));
        assert!(text.contains("\"minecraft:the_nether\""));
        assert!(text.contains("\"minecraft:the_end\""));
    }

    #[test]
    fn should_have_valid_noise_settings_structure() {
        let path = format!("{DATA}/sandstorm/worldgen/noise_settings/desert_planet.json");
        assert!(exists(&path));
        let text = read(&path);

        assert_eq!(json_value(&text, "sea_level").as_deref(), Some("-64"));
        assert_eq!(json_value(&text, "default_fluid").as_deref(), Some("minecraft:air"));
        assert_eq!(json_value(&text, "disable_mob_generation").as_deref(), Some("true"));
    }

    #[test]
    fn should_register_in_normal_world_preset_tag() {
        let path = format!("{DATA}/minecraft/tags/worldgen/world_preset/normal.json");
        assert!(exists(&path));
        let text = read(&path);

        assert_eq!(json_value(&text, "replace").as_deref(), Some("false"));
        assert!(text.contains("\"sandstorm:desert_planet\""));
    }

    #[test]
    fn should_contain_translation_keys() {
        for lang in ["pt_br.json", "en_us.json", "es_es.json"] {
            let path = format!("{ASSETS}/sandstorm/lang/{lang}");
            assert!(exists(&path), "{lang}");
            let text = read(&path);

            assert!(text.contains("\"generator.sandstorm.desert_planet\""), "{lang}");
            assert!(text.contains("\"generator.sandstorm.desert_planet.description\""), "{lang}");
            assert_eq!(
                json_value(&text, "generator.sandstorm.desert_planet").as_deref(),
                Some("Sandstorm"),
                "{lang}"
            );
            let description = json_value(&text, "generator.sandstorm.desert_planet.description").unwrap_or_default();
            assert!(!description.trim().is_empty(), "{lang}");
        }
    }
}
