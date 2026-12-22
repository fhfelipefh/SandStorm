#[cfg(test)]
mod pneumatic_sand_blaster_rules {
    fn repo_path(relative: &str) -> std::path::PathBuf {
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join(relative)
    }

    fn read_repo(relative: &str) -> String {
        let path = repo_path(relative);
        std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("cannot read {}: {error}", path.display()))
    }

    fn java(relative: &str) -> String {
        read_repo(&format!("src/main/java/com/fhfelipefh/sandstorm/{relative}"))
    }

    #[test]
    fn should_define_blaster_constants() {
        let blaster = java("content/item/PneumaticSandBlasterItem.java");
        for name in ["MAX_USE_DURATION", "MIN_CHARGE_TICKS", "FULL_CHARGE_TICKS", "MAX_BLAST_RANGE", "COOLDOWN_TICKS"] {
            assert!(blaster.contains(name), "missing constant {name}");
        }
    }

    #[test]
    fn should_calculate_damage_by_proximity() {
        let blaster = java("content/item/PneumaticSandBlasterItem.java");
        assert!(blaster.contains("calculateDamage("));
    }

    #[test]
    fn should_be_registered_in_sand_storm_items() {
        let items = java("content/item/SandStormItems.java");
        assert!(items.contains("PNEUMATIC_SAND_BLASTER"));
    }
}
