#[cfg(test)]
mod flashlight_focal_model_test {
    use crate::flashlight_focal_model::*;
    use crate::vec3::Vec3;

    fn eye() -> Vec3 {
        Vec3::new(0.0, 10.0, 0.0)
    }

    fn look() -> Vec3 {
        Vec3::new(0.0, 0.0, 1.0)
    }

    #[test]
    fn should_detect_directly_ahead_target_inside_cone() {
        let eye = eye();
        let look = look();
        let target = Vec3::new(0.0, 10.0, 10.0);

        assert!(is_inside_focal_cone(Some(&eye), Some(&look), Some(&target), DEFAULT_CONE_HALF_ANGLE_DEGREES, DEFAULT_MAX_RANGE));

        let intensity = calculate_focal_intensity(Some(&eye), Some(&look), Some(&target), DEFAULT_CONE_HALF_ANGLE_DEGREES, DEFAULT_MAX_RANGE);
        assert!(intensity > 0.5);

        let light_level = calculate_focal_light_level(intensity);
        assert!((8..=15).contains(&light_level));
    }

    #[test]
    fn should_reject_target_behind_player() {
        let eye = eye();
        let look = look();
        let behind = Vec3::new(0.0, 10.0, -5.0);

        assert!(!is_inside_focal_cone(Some(&eye), Some(&look), Some(&behind), DEFAULT_CONE_HALF_ANGLE_DEGREES, DEFAULT_MAX_RANGE));

        let intensity = calculate_focal_intensity(Some(&eye), Some(&look), Some(&behind), DEFAULT_CONE_HALF_ANGLE_DEGREES, DEFAULT_MAX_RANGE);
        assert_eq!(intensity, 0.0);
        assert_eq!(calculate_focal_light_level(intensity), 0);

        let oblique_behind = Vec3::new(-5.0, 10.0, -5.0);
        assert!(!is_inside_focal_cone(Some(&eye), Some(&look), Some(&oblique_behind), DEFAULT_CONE_HALF_ANGLE_DEGREES, DEFAULT_MAX_RANGE));
    }

    #[test]
    fn should_reject_target_outside_cone_angle() {
        let eye = eye();
        let look = look();
        let wide_angle = Vec3::new(10.0, 10.0, 5.0);

        assert!(!is_inside_focal_cone(Some(&eye), Some(&look), Some(&wide_angle), DEFAULT_CONE_HALF_ANGLE_DEGREES, DEFAULT_MAX_RANGE));

        let intensity = calculate_focal_intensity(Some(&eye), Some(&look), Some(&wide_angle), DEFAULT_CONE_HALF_ANGLE_DEGREES, DEFAULT_MAX_RANGE);
        assert_eq!(intensity, 0.0);
    }

    #[test]
    fn should_reject_target_beyond_max_range() {
        let eye = eye();
        let look = look();
        let too_far = Vec3::new(0.0, 10.0, 35.0);

        assert!(!is_inside_focal_cone(Some(&eye), Some(&look), Some(&too_far), DEFAULT_CONE_HALF_ANGLE_DEGREES, DEFAULT_MAX_RANGE));

        let intensity = calculate_focal_intensity(Some(&eye), Some(&look), Some(&too_far), DEFAULT_CONE_HALF_ANGLE_DEGREES, DEFAULT_MAX_RANGE);
        assert_eq!(intensity, 0.0);
    }

    #[test]
    fn should_decrease_intensity_monotonically_with_distance() {
        let eye = eye();
        let look = look();
        let near_target = Vec3::new(0.0, 10.0, 2.0);
        let mid_target = Vec3::new(0.0, 10.0, 12.0);
        let far_target = Vec3::new(0.0, 10.0, 24.0);

        let intensity_near = calculate_focal_intensity(Some(&eye), Some(&look), Some(&near_target), DEFAULT_CONE_HALF_ANGLE_DEGREES, DEFAULT_MAX_RANGE);
        let intensity_mid = calculate_focal_intensity(Some(&eye), Some(&look), Some(&mid_target), DEFAULT_CONE_HALF_ANGLE_DEGREES, DEFAULT_MAX_RANGE);
        let intensity_far = calculate_focal_intensity(Some(&eye), Some(&look), Some(&far_target), DEFAULT_CONE_HALF_ANGLE_DEGREES, DEFAULT_MAX_RANGE);

        assert!(intensity_near > intensity_mid);
        assert!(intensity_mid > intensity_far);
        assert!(intensity_far > 0.0);
    }

    #[test]
    fn should_decrease_intensity_monotonically_with_angle() {
        let eye = eye();
        let look = look();
        let center = Vec3::new(0.0, 10.0, 10.0);
        let offset_small = Vec3::new(1.5, 10.0, 10.0);
        let offset_large = Vec3::new(4.0, 10.0, 10.0);

        let intensity_center = calculate_focal_intensity(Some(&eye), Some(&look), Some(&center), DEFAULT_CONE_HALF_ANGLE_DEGREES, DEFAULT_MAX_RANGE);
        let intensity_small = calculate_focal_intensity(Some(&eye), Some(&look), Some(&offset_small), DEFAULT_CONE_HALF_ANGLE_DEGREES, DEFAULT_MAX_RANGE);
        let intensity_large = calculate_focal_intensity(Some(&eye), Some(&look), Some(&offset_large), DEFAULT_CONE_HALF_ANGLE_DEGREES, DEFAULT_MAX_RANGE);

        assert!(intensity_center > intensity_small);
        assert!(intensity_small > intensity_large);
    }

    #[test]
    fn should_scale_aperture_radius_dynamically() {
        let near_radius = calculate_focal_aperture_radius(2.0, 1920, 1080);
        let far_radius = calculate_focal_aperture_radius(28.0, 1920, 1080);

        assert!(near_radius > 0.0);
        assert!(far_radius > near_radius);
        assert!((near_radius - 1080.0 * 0.28).abs() < 0.01);
        assert!((far_radius - 1080.0 * 0.46).abs() < 0.01);
    }

    #[test]
    fn should_calculate_vignette_alpha_correctly() {
        let aperture_radius = 300.0;

        assert_eq!(calculate_vignette_alpha(100.0, aperture_radius), 0.0);

        let edge_alpha = calculate_vignette_alpha(250.0, aperture_radius);
        assert!(edge_alpha > 0.0 && edge_alpha <= 0.45);

        let outside_alpha = calculate_vignette_alpha(450.0, aperture_radius);
        assert!((0.45..=0.85).contains(&outside_alpha));
    }

    #[test]
    fn should_handle_null_or_degenerate_vectors_safely() {
        let valid = Vec3::ZERO;

        assert!(!is_inside_focal_cone(None, Some(&valid), Some(&valid), 25.0, 28.0));
        assert!(!is_inside_focal_cone(Some(&valid), None, Some(&valid), 25.0, 28.0));
        assert!(!is_inside_focal_cone(Some(&valid), Some(&valid), None, 25.0, 28.0));
        assert!(!is_inside_focal_cone(Some(&valid), Some(&valid), Some(&valid), 25.0, 28.0));

        assert_eq!(calculate_focal_intensity(None, Some(&valid), Some(&valid), 25.0, 28.0), 0.0);
    }

    #[test]
    fn should_return_correct_range_and_cone_angle_per_mode() {
        assert_eq!(get_max_range_for_mode(MODE_LOW), 22.0);
        assert_eq!(get_max_range_for_mode(MODE_MEDIUM), 35.0);
        assert_eq!(get_max_range_for_mode(MODE_HIGH), 50.0);
        assert_eq!(get_max_range_for_mode(MODE_OFF), DEFAULT_MAX_RANGE);

        assert_eq!(get_cone_angle_for_mode(MODE_LOW), 22.0);
        assert_eq!(get_cone_angle_for_mode(MODE_MEDIUM), 30.0);
        assert_eq!(get_cone_angle_for_mode(MODE_HIGH), 38.0);
        assert_eq!(get_cone_angle_for_mode(MODE_OFF), DEFAULT_CONE_HALF_ANGLE_DEGREES);
    }

    #[test]
    fn should_scale_aperture_radius_according_to_mode() {
        let distance = 15.0;

        let low_radius = calculate_focal_aperture_radius_for_mode(distance, 1920, 1080, MODE_LOW);
        let med_radius = calculate_focal_aperture_radius_for_mode(distance, 1920, 1080, MODE_MEDIUM);
        let high_radius = calculate_focal_aperture_radius_for_mode(distance, 1920, 1080, MODE_HIGH);

        assert!(low_radius > 0.0);
        assert!(med_radius > low_radius);
        assert!(high_radius > med_radius);
    }

    #[test]
    fn should_differentiate_cone_reach_by_mode() {
        let eye = eye();
        let look = look();
        let target_at_30 = Vec3::new(0.0, 10.0, 30.0);

        let inside_low = is_inside_focal_cone(
            Some(&eye),
            Some(&look),
            Some(&target_at_30),
            get_cone_angle_for_mode(MODE_LOW),
            get_max_range_for_mode(MODE_LOW),
        );
        assert!(!inside_low);

        let inside_med = is_inside_focal_cone(
            Some(&eye),
            Some(&look),
            Some(&target_at_30),
            get_cone_angle_for_mode(MODE_MEDIUM),
            get_max_range_for_mode(MODE_MEDIUM),
        );
        assert!(inside_med);

        let inside_high = is_inside_focal_cone(
            Some(&eye),
            Some(&look),
            Some(&target_at_30),
            get_cone_angle_for_mode(MODE_HIGH),
            get_max_range_for_mode(MODE_HIGH),
        );
        assert!(inside_high);
    }
}
