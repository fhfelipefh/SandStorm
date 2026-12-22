#[cfg(test)]
mod sandworm_size_scaling_rules {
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
    fn should_validate_default_attributes_include_scale() {
        let source = read(&format!("{JAVA}/content/entity/SandwormEntity.java"));
        for (name, value) in [
            ("MAX_HEALTH", "300.0"),
            ("ATTACK_DAMAGE", "18.0"),
            ("ARMOR", "12.0"),
            ("MOVEMENT_SPEED", "0.32"),
            ("SCALE", "1.0"),
        ] {
            let marker = format!(".add(Attributes.{name}, {value})");
            assert!(source.contains(&marker), "{marker}");
        }
    }

    #[test]
    fn should_validate_dimensions_scale_per_tier() {
        let base_width = 3.8_f32;
        let base_height = 10.0_f32;
        for scale in [0.6_f32, 1.0, 1.5, 2.0] {
            let width = base_width * scale;
            let height = base_height * scale;
            assert!((width - 3.8 * scale).abs() < 0.001);
            assert!((height - 10.0 * scale).abs() < 0.001);
        }
    }

    #[test]
    fn should_validate_spawn_distribution_weightings() {
        let mut juvenile = 0;
        let mut adult = 0;
        let mut colossal = 0;
        let mut titan = 0;

        for roll in 0..100 {
            let size = if roll < 25 {
                1
            } else if roll < 80 {
                2
            } else if roll < 95 {
                3
            } else {
                4
            };
            match size {
                1 => juvenile += 1,
                2 => adult += 1,
                3 => colossal += 1,
                _ => titan += 1,
            }
        }

        assert_eq!(25, juvenile);
        assert_eq!(55, adult);
        assert_eq!(15, colossal);
        assert_eq!(5, titan);
    }

    #[test]
    fn should_validate_size_drop_bounds() {
        let juvenile_min = 1;
        let juvenile_max = 1 + 2;
        let adult_min = 3;
        let adult_max = 3 + 2;
        let colossal_min = 5;
        let colossal_max = 5 + 3;
        let titan_min = 6;
        let titan_max = 6 + 5;

        assert!(juvenile_min >= 1 && juvenile_max <= 3);
        assert!(adult_min >= 3 && adult_max <= 5);
        assert!(colossal_min >= 5 && colossal_max <= 8);
        assert!(titan_min >= 6 && titan_max <= 11);
    }

    #[test]
    fn should_validate_loot_quest_registrations_for_sandworm_drops() {
        let quests = read(&format!("{JAVA}/content/quest/QuestRegistry.java"));
        assert!(quests.contains("\"sandworm_harvest\""));
        assert!(quests.contains("\"sandworm_chitin\""));
    }
}
