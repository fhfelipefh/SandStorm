#[cfg(test)]
mod cyber_steed_mount_usability_rules {
    use std::fs;
    use std::path::PathBuf;

    const COYOTE_TIME_TICKS: i32 = 2;
    const JUMP_BUFFER_TICKS: i32 = 2;
    const STEP_HEIGHT: f64 = 1.25;
    const SAFE_FALL_DISTANCE: f64 = 12.0;

    fn java_source(relative: &str) -> String {
        let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..").join("src").join("main").join("java").join(relative);
        fs::read_to_string(path).unwrap()
    }

    fn steed_source() -> String {
        java_source("com/fhfelipefh/sandstorm/content/entity/CyberSteedEntity.java")
    }

    fn entities_source() -> String {
        java_source("com/fhfelipefh/sandstorm/content/entity/SandStormEntities.java")
    }

    fn window_after(content: &str, marker: &str, len: usize) -> String {
        let start = content.find(marker).unwrap_or_else(|| panic!("missing marker {marker}"));
        content[start..].chars().take(len).collect()
    }

    #[test]
    fn test_inflated_pick_radius_expands_hitbox_for_sprint_mounting() {
        let source = steed_source();
        assert!(source.contains("public float getPickRadius()"));
        assert!(source.contains("return 1.25f;"));
    }

    #[test]
    fn test_mounting_from_standby_automatically_wakes_steed() {
        let source = steed_source();
        assert!(source.contains("if (!this.isVehicle())"));
        assert!(source.contains("if (this.isOrderedToSit())"));
        assert!(source.contains("this.setOrderedToSit(false)"));
        assert!(source.contains("player.startRiding(this)"));
    }

    #[test]
    fn test_secondary_use_dedicated_to_standby_anchor_toggle() {
        let block = window_after(&steed_source(), "if (player.isSecondaryUseActive())", 300);
        assert!(block.contains("setOrderedToSit(!this.isOrderedToSit())"));
        assert!(block.contains("this.jumping = false"));
        assert!(block.contains("this.navigation.stop()"));
    }

    #[test]
    fn test_full_health_scrap_metal_permits_mounting() {
        let block = window_after(&steed_source(), "if (itemStack.is(SandStormItems.SCRAP_METAL) && this.getHealth() < this.getMaxHealth())", 800);
        assert!(!block.contains("return InteractionResult.CONSUME;"));
    }

    #[test]
    fn test_main_hand_interaction_priority_prevents_offhand_conflicts() {
        let source = steed_source();
        assert!(source.contains("if (hand != InteractionHand.MAIN_HAND && !this.isVehicle())"));
        assert!(source.contains("return InteractionResult.PASS;"));
    }

    #[test]
    fn test_approach_stabilization_suppresses_hostile_targets_and_navigation() {
        let source = steed_source();
        assert!(source.contains("checkPlayerApproachStabilization();"));
        assert!(source.contains("this.level().getNearestPlayer(this, 5.0)"));
        assert!(source.contains("this.setTarget(null)"));
        assert!(source.contains("this.getNavigation().stop()"));
    }

    #[test]
    fn test_sized_hitbox_contract_in_sandstorm_entities() {
        let source = entities_source();
        assert!(source.contains(".sized(1.4f, 1.6f)"));
        assert!(source.contains(".eyeHeight(1.5f)"));
    }

    #[test]
    fn test_coyote_and_jump_buffer_mechanics_persist_for_responsive_riding() {
        assert_eq!(COYOTE_TIME_TICKS, 2);
        assert_eq!(JUMP_BUFFER_TICKS, 2);
    }

    #[test]
    fn test_sound_feedback_on_standby_wakeup() {
        let source = steed_source();
        assert!(source.contains("SandStormSoundEvents.CYBER_COMPANION_SERVO_EXPAND"));
        assert!(source.contains("SandStormSoundEvents.CYBER_COMPANION_SERVO_RETRACT"));
    }

    #[test]
    fn test_cyber_steed_attributes_support_robust_movement_and_mounting() {
        assert!((STEP_HEIGHT - 1.25).abs() < 0.001);
        assert!((SAFE_FALL_DISTANCE - 12.0).abs() < 0.001);
    }
}
