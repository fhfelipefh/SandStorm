#[cfg(test)]
mod cyber_steed_mount_usability_rules {
    const STEED_SOURCE: &str = "src/main/java/com/fhfelipefh/sandstorm/content/entity/CyberSteedEntity.java";
    const ENTITIES_SOURCE: &str = "src/main/java/com/fhfelipefh/sandstorm/content/entity/SandStormEntities.java";

    fn read_repo_file(relative: &str) -> String {
        let path = format!("{}/../{}", env!("CARGO_MANIFEST_DIR"), relative);
        std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("cannot read {path}: {error}"))
    }

    fn slice_from(source: &str, start: usize, length: usize) -> &str {
        let end = (start + length).min(source.len());
        &source[start..end]
    }

    #[test]
    fn test_inflated_pick_radius_expands_hitbox_for_sprint_mounting() {
        let source = read_repo_file(STEED_SOURCE);
        assert!(source.contains("public float getPickRadius()"));
        assert!(source.contains("return 1.25f;"));
    }

    #[test]
    fn test_mounting_from_standby_mode_automatically_wakes_steed() {
        let source = read_repo_file(STEED_SOURCE);
        assert!(source.contains("if (!this.isVehicle())"));
        assert!(source.contains("if (this.isOrderedToSit())"));
        assert!(source.contains("this.setOrderedToSit(false)"));
        assert!(source.contains("player.startRiding(this)"));
    }

    #[test]
    fn test_secondary_use_dedicated_to_standby_anchor_toggle() {
        let source = read_repo_file(STEED_SOURCE);
        let secondary_index = source
            .find("if (player.isSecondaryUseActive())")
            .expect("secondary use block must exist");
        let block = slice_from(&source, secondary_index, 300);
        assert!(block.contains("setOrderedToSit(!this.isOrderedToSit())"));
        assert!(block.contains("this.jumping = false"));
        assert!(block.contains("this.navigation.stop()"));
    }

    #[test]
    fn test_full_health_scrap_metal_permits_mounting() {
        let source = read_repo_file(STEED_SOURCE);
        let scrap_index = source
            .find("if (itemStack.is(SandStormItems.SCRAP_METAL) && this.getHealth() < this.getMaxHealth())")
            .expect("scrap metal repair branch must exist");
        let after_scrap = slice_from(&source, scrap_index, 800);
        assert!(!after_scrap.contains("return InteractionResult.CONSUME;"));
    }

    #[test]
    fn test_main_hand_interaction_priority_prevents_offhand_conflicts() {
        let source = read_repo_file(STEED_SOURCE);
        assert!(source.contains("if (hand != InteractionHand.MAIN_HAND && !this.isVehicle())"));
        assert!(source.contains("return InteractionResult.PASS;"));
    }

    #[test]
    fn test_approach_stabilization_suppresses_hostile_targets_and_navigation() {
        let source = read_repo_file(STEED_SOURCE);
        assert!(source.contains("private void checkPlayerApproachStabilization()"));
        assert!(source.contains("checkPlayerApproachStabilization();"));
        assert!(source.contains("this.level().getNearestPlayer(this, 5.0)"));
        assert!(source.contains("this.setTarget(null)"));
        assert!(source.contains("this.getNavigation().stop()"));
    }

    #[test]
    fn test_sized_hitbox_contract_in_sand_storm_entities() {
        let source = read_repo_file(ENTITIES_SOURCE);
        assert!(source.contains(".sized(1.4f, 1.6f)"));
        assert!(source.contains(".eyeHeight(1.5f)"));
    }

    #[test]
    fn test_coyote_and_jump_buffer_mechanics_persist_for_responsive_riding() {
        let source = read_repo_file(STEED_SOURCE);
        assert!(source.contains("COYOTE_TIME_TICKS = 2;"));
        assert!(source.contains("JUMP_BUFFER_TICKS = 2;"));
    }

    #[test]
    fn test_sound_feedback_on_standby_wakeup() {
        let source = read_repo_file(STEED_SOURCE);
        assert!(source.contains("SandStormSoundEvents.CYBER_COMPANION_SERVO_EXPAND"));
        assert!(source.contains("SandStormSoundEvents.CYBER_COMPANION_SERVO_RETRACT"));
    }

    #[test]
    fn test_cyber_steed_attributes_support_robust_movement_and_mounting() {
        let source = read_repo_file(STEED_SOURCE);
        assert!(source.contains(".add(Attributes.MAX_HEALTH, 50.0)"));
        assert!(source.contains(".add(Attributes.MOVEMENT_SPEED, 0.32)"));
        assert!(source.contains(".add(Attributes.STEP_HEIGHT, 1.25)"));
        assert!(source.contains(".add(Attributes.SAFE_FALL_DISTANCE, 12.0)"));
    }
}
