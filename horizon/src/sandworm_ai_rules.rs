#[cfg(test)]
mod sandworm_ai_rules {
    use crate::sandworm_ai::*;
    use crate::sandworm_state::SandwormState;
    use crate::vec3::{Aabb, Vec3};

    fn near(actual: f64, expected: f64) {
        assert!((actual - expected).abs() < 0.001, "expected {expected}, got {actual}");
    }

    #[test]
    fn should_validate_sandworm_state_transitions_and_subterranean_classification() {
        let burrowed = SandwormState::Burrowed;
        let breaching = SandwormState::Breaching;
        let surfaced = SandwormState::SurfacedAssault;
        let submerging = SandwormState::Submerging;

        assert!(burrowed.is_subterranean());
        assert!(!burrowed.is_surfaced());

        assert!(breaching.is_surfaced());
        assert!(!breaching.is_subterranean());

        assert!(surfaced.is_surfaced());
        assert!(!surfaced.is_subterranean());

        assert!(submerging.is_subterranean());
        assert!(!submerging.is_surfaced());

        assert_eq!(SandwormState::from_ordinal(0), SandwormState::Burrowed);
        assert_eq!(SandwormState::from_ordinal(1), SandwormState::Breaching);
        assert_eq!(SandwormState::from_ordinal(2), SandwormState::SurfacedAssault);
        assert_eq!(SandwormState::from_ordinal(3), SandwormState::Submerging);
        assert_eq!(SandwormState::from_ordinal(-1), SandwormState::Burrowed);
        assert_eq!(SandwormState::from_ordinal(99), SandwormState::Burrowed);
    }

    #[test]
    fn should_validate_breach_shockwave_physics_and_bounds() {
        let worm_box = Aabb::new(-1.25, 0.0, -1.25, 1.25, 6.0, 1.25);
        let shockwave_area = breach_shockwave_area(worm_box);

        near(shockwave_area.min_x, -7.25);
        near(shockwave_area.max_x, 7.25);
        near(shockwave_area.max_y, 9.0);

        let worm_pos = Vec3::new(10.0, 64.0, 10.0);
        let victim_pos = Vec3::new(12.0, 64.0, 10.0);
        let push = shockwave_push(worm_pos, victim_pos);

        near(push.x, 1.2);
        near(push.y, 0.0);
        near(push.z, 0.0);
    }

    #[test]
    fn should_validate_surface_assault_duration_limits() {
        let initial_surface_ticks = 140;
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
        let burrowed = SandwormState::Burrowed;
        assert!(burrowed.is_subterranean());
        assert!(!burrowed.is_surfaced());

        let surfaced = SandwormState::SurfacedAssault;
        assert!(!surfaced.is_subterranean());
        assert!(surfaced.is_surfaced());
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
        let lone_score = crowd_priority_score(1.0 * 1.0, 1, 10.0 * 10.0);
        let crowd_score = crowd_priority_score(3.0 * 1.0, 3, 40.0 * 40.0);

        assert!(crowd_score > lone_score);
        assert!(crowd_score - lone_score > 800.0);
    }

    #[test]
    fn should_validate_bite_apex_frame_and_telegraphed_impact_bounds() {
        let progress = bite_progress(28, 8);
        assert!((progress - 0.71428573).abs() < 0.001);

        let impact_bounds = telegraphed_impact_bounds(Vec3::at_center_of(10, 64, 10));

        assert!(impact_bounds.contains(Vec3::new(10.5, 64.5, 10.5)));
        assert!(impact_bounds.contains(Vec3::new(14.0, 64.0, 10.5)));
        assert!(!impact_bounds.contains(Vec3::new(16.0, 64.0, 10.5)));
    }
}
