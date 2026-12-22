#[cfg(test)]
mod sand_storm_world_gen_rules {
    const DATA_DIR: &str = "src/main/resources/data";
    const FEATURE_DIR: &str = "src/main/resources/data/sandstorm/worldgen/feature";
    const PLACED_DIR: &str = "src/main/resources/data/sandstorm/worldgen/placed_feature";
    const LEGACY_CONFIGURED_FEATURE_DIR: &str = "src/main/resources/data/sandstorm/worldgen/configured_feature";
    const DESERT_PLANET_WORLD_PRESET: &str = "src/main/resources/data/sandstorm/worldgen/world_preset/desert_planet.json";
    const DESERT_PLANET_NOISE_SETTINGS: &str = "src/main/resources/data/sandstorm/worldgen/noise_settings/desert_planet.json";
    const NORMAL_WORLD_PRESET_TAG: &str = "src/main/resources/data/minecraft/tags/worldgen/world_preset/normal.json";
    const DESERT_BIOME: &str = "src/main/resources/data/minecraft/worldgen/biome/desert.json";
    const HAS_STRUCTURE_TAG_DIR: &str = "src/main/resources/data/minecraft/tags/worldgen/biome/has_structure";

    const FEATURES: [&str; 6] = ["brackish_aquifer", "buried_tech_ruins", "ancient_data_core", "piezo_cavern", "fulgurite_monolith", "fossilized_oasis"];

    fn repo_path(relative: &str) -> std::path::PathBuf {
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join(relative)
    }

    fn read_repo(relative: &str) -> String {
        let path = repo_path(relative);
        std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("cannot read {}: {error}", path.display()))
    }

    #[test]
    fn should_define_valid_placed_feature_keys() {
        let worldgen = read_repo("src/main/java/com/fhfelipefh/sandstorm/content/world/SandStormWorldGen.java");
        for key in ["BRACKISH_AQUIFER_KEY", "BURIED_TECH_RUINS_KEY", "ANCIENT_DATA_CORE_KEY", "PIEZO_CAVERN_KEY", "FULGURITE_MONOLITH_KEY", "FOSSILIZED_OASIS_KEY", "VULTURE_NEST_KEY"] {
            assert!(worldgen.contains(key), "missing placed feature key {key}");
        }
        assert!(worldgen.contains("Registries.PLACED_FEATURE"));
    }

    #[test]
    fn should_initialize_world_gen_without_exception() {
        let worldgen = read_repo("src/main/java/com/fhfelipefh/sandstorm/content/world/SandStormWorldGen.java");
        assert!(worldgen.contains("static void initialize("));
    }

    #[test]
    fn should_have_valid_feature_json() {
        for feature in FEATURES {
            let text = read_repo(&format!("{FEATURE_DIR}/{feature}.json"));
            assert!(text.contains("\"minecraft:ore\""), "feature must be ore: {feature}");
            assert!(!text.contains("\"config\""), "Feature JSON in Minecraft 26.3 must not have a config wrapper: {feature}");
            assert!(text.contains("\"size\""));
            assert!(text.contains("\"discard_chance_on_air_exposure\""));
            assert!(text.contains("\"targets\""));
            assert!(text.contains("\"id\""), "Block state must specify id: {feature}");
            assert!(!text.contains("\"Name\""), "Block state must not use legacy Name: {feature}");
            assert!(text.contains("\"predicate_type\""));
        }
    }

    #[test]
    fn should_have_valid_placed_feature_json() {
        for feature in FEATURES {
            let text = read_repo(&format!("{PLACED_DIR}/{feature}.json"));
            assert!(text.contains(&format!("sandstorm:{feature}\"")), "placed feature must reference sandstorm:{feature}");
            assert!(text.contains("\"placement\""));
        }
    }

    #[test]
    fn should_not_contain_legacy_configured_feature_directory() {
        assert!(!repo_path(LEGACY_CONFIGURED_FEATURE_DIR).exists(), "Legacy worldgen/configured_feature directory must not exist");
        assert!(repo_path(FEATURE_DIR).is_dir(), "worldgen/feature directory is required in Minecraft 26.3");
    }

    #[test]
    fn should_define_valid_world_preset_key() {
        let presets = read_repo("src/main/java/com/fhfelipefh/sandstorm/content/world/SandStormWorldPresets.java");
        assert!(presets.contains("DESERT_PLANET"));
        assert!(presets.contains("Registries.WORLD_PRESET"));
        assert!(presets.contains("desert_planet"));
    }

    #[test]
    fn should_not_override_vanilla_overworld_dimension_or_normal_preset() {
        assert!(!repo_path(&format!("{DATA_DIR}/minecraft/dimension/overworld.json")).exists());
        assert!(!repo_path(&format!("{DATA_DIR}/minecraft/worldgen/world_preset/normal.json")).exists());
        assert!(!repo_path(&format!("{DATA_DIR}/minecraft/worldgen/noise_settings/overworld.json")).exists());
    }

    #[test]
    fn should_enforce_dedicated_desert_planet_world_preset() {
        let preset = read_repo(DESERT_PLANET_WORLD_PRESET);
        assert!(preset.contains("\"dimensions\""));
        assert!(preset.contains("\"minecraft:overworld\""));
        assert!(preset.contains("\"minecraft:noise\""));
        assert!(preset.contains("\"sandstorm:desert_planet\""));
        assert!(preset.contains("\"minecraft:multi_noise\""));
        assert!(preset.contains("\"minecraft:desert\""));
        assert!(preset.contains("\"minecraft:sulfur_caves\""));
    }

    #[test]
    fn should_register_desert_planet_in_normal_world_preset_tag() {
        let tag = read_repo(NORMAL_WORLD_PRESET_TAG);
        assert!(tag.contains("\"replace\""));
        assert!(tag.contains("\"values\""));
        assert!(tag.contains("sandstorm:desert_planet"));
    }

    #[test]
    fn should_enforce_arid_desert_planet_noise_settings() {
        let settings = read_repo(DESERT_PLANET_NOISE_SETTINGS);
        assert!(settings.contains("\"sea_level\""));
        assert!(settings.contains("-64"));
        assert!(settings.contains("\"default_fluid\""));
        assert!(settings.contains("\"minecraft:air\""));
        assert!(settings.contains("\"disable_mob_generation\""));
    }

    #[test]
    fn should_enforce_waterless_and_sterile_desert_biome() {
        let biome = read_repo(DESERT_BIOME);
        for banned in [
            "minecraft:desert_well",
            "minecraft:spring_water",
            "minecraft:underwater_magma",
            "minecraft:patch_cactus_desert",
            "minecraft:flower_default",
            "minecraft:patch_dead_bush_2",
            "minecraft:patch_dry_grass_desert",
            "minecraft:monster_room",
        ] {
            assert!(!biome.contains(banned), "desert biome must not contain {banned}");
        }
        assert!(biome.contains("\"features\""));
        assert!(biome.contains("minecraft:gameplay/natural_mob_spawns"));
    }

    #[test]
    fn should_disable_vanilla_structures() {
        for structure in [
            "ancient_city",
            "desert_pyramid",
            "mineshaft",
            "mineshaft_mesa",
            "stronghold",
            "ruined_portal_desert",
            "ruined_portal_standard",
            "village_desert",
            "village_plains",
            "village_savanna",
            "village_snowy",
            "village_taiga",
            "pillager_outpost",
            "woodland_mansion",
            "jungle_temple",
            "swamp_hut",
            "igloo",
        ] {
            let text = read_repo(&format!("{HAS_STRUCTURE_TAG_DIR}/{structure}.json"));
            assert!(text.contains("\"replace\""), "structure tag override must replace: {structure}");
        }
    }

    #[test]
    fn should_enable_trial_chambers_in_desert_biome() {
        let text = read_repo(&format!("{HAS_STRUCTURE_TAG_DIR}/trial_chambers.json"));
        assert!(text.contains("\"replace\""));
        assert!(text.contains("minecraft:desert"));
    }
}
