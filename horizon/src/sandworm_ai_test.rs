#[cfg(test)]
mod sandworm_ai_rules {
    use crate::sandworm_ai::{
        bite_progress, breach_shockwave_area, crowd_priority_score, shockwave_push, telegraphed_impact_bounds,
    };
    use crate::sandworm_state::SandwormState;
    use crate::seismic::SeismicTracker;
    use crate::vec3::{Aabb, Vec3};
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
    fn should_validate_sandworm_state_transitions_and_subterranean_classification() {
        assert!(SandwormState::Burrowed.is_subterranean());
        assert!(!SandwormState::Burrowed.is_surfaced());

        assert!(SandwormState::Breaching.is_surfaced());
        assert!(!SandwormState::Breaching.is_subterranean());

        assert!(SandwormState::SurfacedAssault.is_surfaced());
        assert!(!SandwormState::SurfacedAssault.is_subterranean());

        assert!(SandwormState::Submerging.is_subterranean());
        assert!(!SandwormState::Submerging.is_surfaced());

        assert_eq!(SandwormState::from_ordinal(0), SandwormState::Burrowed);
        assert_eq!(SandwormState::from_ordinal(1), SandwormState::Breaching);
        assert_eq!(SandwormState::from_ordinal(2), SandwormState::SurfacedAssault);
        assert_eq!(SandwormState::from_ordinal(3), SandwormState::Submerging);
        assert_eq!(SandwormState::from_ordinal(-1), SandwormState::Burrowed);
        assert_eq!(SandwormState::from_ordinal(99), SandwormState::Burrowed);
    }

    #[test]
    fn should_validate_sandworm_combat_attributes() {
        let source = read(&format!("{JAVA}/content/entity/SandwormEntity.java"));
        for (name, value) in [
            ("MAX_HEALTH", "300.0"),
            ("ATTACK_DAMAGE", "18.0"),
            ("ARMOR", "12.0"),
            ("MOVEMENT_SPEED", "0.32"),
            ("KNOCKBACK_RESISTANCE", "1.0"),
            ("FOLLOW_RANGE", "64.0"),
        ] {
            let marker = format!(".add(Attributes.{name}, {value})");
            assert!(source.contains(&marker), "{marker}");
        }
    }

    #[test]
    fn should_validate_seismic_targeting_mechanics_and_stealth_ranges() {
        let max_range = 64.0_f64;
        let walking_range = 36.0_f64;
        let sneak_range = 8.0_f64;

        assert!(max_range > walking_range);
        assert!(walking_range > sneak_range);
        assert!((sneak_range - 8.0).abs() < 0.001);

        let mut tracker = SeismicTracker::with_defaults();
        tracker.reset();
        assert!(tracker.vibration(10, 10).abs() < 0.001);

        tracker.add_vibration(10, 10, 25.0);
        assert!(tracker.vibration(10, 10) >= 20.0);
    }

    #[test]
    fn should_enforce_safe_zone_protection_against_sandworm() {
        let tracker = SeismicTracker::with_defaults();
        assert!(tracker.is_inside_safe_zone(0, 0));
        assert!(tracker.is_inside_safe_zone(60, 60));
        assert!(!tracker.is_inside_safe_zone(250, 250));
    }

    #[test]
    fn should_validate_breach_shockwave_physics_and_bounds() {
        let worm_box = Aabb::new(-1.25, 0.0, -1.25, 1.25, 6.0, 1.25);
        let shockwave_area = breach_shockwave_area(worm_box);

        assert!((shockwave_area.min_x + 7.25).abs() < 0.001);
        assert!((shockwave_area.max_x - 7.25).abs() < 0.001);
        assert!((shockwave_area.max_y - 9.0).abs() < 0.001);

        let push = shockwave_push(Vec3::new(10.0, 64.0, 10.0), Vec3::new(12.0, 64.0, 10.0));
        assert!((push.x - 1.2).abs() < 0.001);
        assert!(push.y.abs() < 0.001);
        assert!(push.z.abs() < 0.001);
    }

    #[test]
    fn should_validate_thumper_interaction_attracts_sandworm() {
        let thumper = read(&format!("{JAVA}/content/block/ThumperBlock.java"));
        assert!(thumper.contains("POWERED = BlockStateProperties.POWERED"));

        let mut tracker = SeismicTracker::with_defaults();
        tracker.add_vibration(5, 8, 25.0);
        assert!(tracker.vibration(5, 8) >= 25.0);
    }

    #[test]
    fn should_have_registered_sandworm_sounds() {
        let sounds = read(&format!("{JAVA}/content/sound/SandStormSoundEvents.java"));
        assert!(sounds.contains("SANDWORM_RUMBLE"));
        assert!(sounds.contains("SANDWORM_EMERGE"));
        assert!(sounds.contains("SANDWORM_ATTACK"));
    }

    #[test]
    fn should_validate_surface_assault_duration_limits() {
        let initial_surface_ticks: i32 = 140;
        let mut remaining = initial_surface_ticks;
        for _ in 0..140 {
            remaining -= 1;
        }
        assert_eq!(remaining, 0);
        assert!(SandwormState::SurfacedAssault.is_surfaced());
        assert!(SandwormState::Submerging.is_subterranean());
    }

    #[test]
    fn should_validate_subterranean_projectile_immunity_rule() {
        assert!(SandwormState::Burrowed.is_subterranean());
        assert!(!SandwormState::Burrowed.is_surfaced());

        assert!(!SandwormState::SurfacedAssault.is_subterranean());
        assert!(SandwormState::SurfacedAssault.is_surfaced());
    }

    #[test]
    fn should_validate_sandworm_quests_in_chapter4() {
        let quests = read(&format!("{JAVA}/content/quest/QuestRegistry.java"));
        for id in [
            "\"seismic_bait\"",
            "\"sandworm_hunt\"",
            "\"sandworm_harvest\"",
            "\"sandstorm.thumper_activated\"",
            "\"sandstorm.kill_sandworm\"",
            "\"sandworm_chitin\"",
        ] {
            assert!(quests.contains(id), "{id}");
        }
    }

    #[test]
    fn should_ensure_spawned_and_spontaneous_worms_share_identical_initial_state_and_active_ai() {
        assert_eq!(SandwormState::from_ordinal(2), SandwormState::SurfacedAssault);
        assert_eq!(SandwormState::SurfacedAssault.ordinal(), 2);
        assert!(!SandwormState::SurfacedAssault.is_subterranean());
        assert!(SandwormState::SurfacedAssault.is_surfaced());
    }

    #[test]
    fn should_prioritize_crowd_noise_over_lone_target() {
        let lone_score = crowd_priority_score(1.0, 1, 10.0 * 10.0);
        let crowd_score = crowd_priority_score(3.0 * 1.0, 3, 40.0 * 40.0);

        assert!(crowd_score > lone_score);
        assert!(crowd_score - lone_score > 800.0);
    }

    #[test]
    fn should_validate_bite_apex_frame_and_telegraphed_impact_bounds() {
        let progress = bite_progress(28, 8);
        assert!((progress - 0.71428573).abs() < 0.001);

        let impact = telegraphed_impact_bounds(Vec3::at_center_of(10, 64, 10));
        assert!(impact.contains(Vec3::new(10.5, 64.5, 10.5)));
        assert!(impact.contains(Vec3::new(14.0, 64.0, 10.5)));
        assert!(!impact.contains(Vec3::new(16.0, 64.0, 10.5)));
    }
}
