#[cfg(test)]
mod sandworm_entity_rules {
    use std::fs;
    use std::path::PathBuf;

    const JAVA: &str = "src/main/java/com/fhfelipefh/sandstorm";

    fn repo_root() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..")
    }

    fn read(relative: &str) -> String {
        let path = repo_root().join(relative);
        fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
    }

    #[test]
    fn should_build_enhanced_attributes_for_apex_threat() {
        let source = read(&format!("{JAVA}/content/entity/SandwormEntity.java"));
        for (name, value) in [
            ("MAX_HEALTH", "300.0"),
            ("ATTACK_DAMAGE", "18.0"),
            ("ARMOR", "12.0"),
            ("MOVEMENT_SPEED", "0.32"),
            ("KNOCKBACK_RESISTANCE", "1.0"),
        ] {
            let marker = format!(".add(Attributes.{name}, {value})");
            assert!(source.contains(&marker), "{marker}");
        }
    }

    #[test]
    fn should_validate_sandworm_combat_loot_items_and_quest_prerequisites() {
        let quests = read(&format!("{JAVA}/content/quest/QuestRegistry.java"));
        for id in [
            "\"seismic_bait\"",
            "\"seismic_thumper\"",
            "\"sandstorm.thumper_activated\"",
            "\"sandworm_hunt\"",
            "\"energized_vibro_blade_quest\"",
            "\"tactical_evasion\"",
            "\"sandstorm.kill_sandworm\"",
            "\"sandworm_spawn_egg\"",
            "\"sandworm_harvest\"",
            "\"sandworm_chitin\"",
            "\"silicon_wafer\"",
        ] {
            assert!(quests.contains(id), "{id}");
        }
    }
}
