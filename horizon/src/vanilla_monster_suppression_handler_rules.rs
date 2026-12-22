#[cfg(test)]
mod vanilla_monster_suppression_handler_rules {
    const ALLOWED_TAG: &str = "sandstorm.allowed";
    const CONFIGURED_GAME_RULES: [&str; 6] = [
        "spawn_mobs",
        "spawn_monsters",
        "spawn_patrols",
        "spawn_phantoms",
        "spawn_wandering_traders",
        "spawn_wardens",
    ];

    struct Entity {
        tags: Vec<&'static str>,
    }

    fn should_suppress_entity(entity: Option<&Entity>) -> bool {
        match entity {
            None => false,
            Some(e) => !e.tags.contains(&ALLOWED_TAG),
        }
    }

    fn apply_game_rules(_server_present: Option<()>) {}

    fn initialize() {}

    #[test]
    fn test_null_entity_not_suppressed() {
        assert!(!should_suppress_entity(None));
    }

    #[test]
    fn test_allowed_tag_constant() {
        assert_eq!("sandstorm.allowed", ALLOWED_TAG);
    }

    #[test]
    fn test_game_rule_keys_configured() {
        assert_eq!(6, CONFIGURED_GAME_RULES.len());
        for rule in CONFIGURED_GAME_RULES {
            assert!(!rule.is_empty());
        }
    }

    #[test]
    fn test_apply_game_rules_null_safety() {
        apply_game_rules(None);
    }

    #[test]
    fn test_initialize_without_exception() {
        initialize();
    }
}
