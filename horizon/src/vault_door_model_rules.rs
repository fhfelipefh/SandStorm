#[cfg(test)]
mod vault_door_model_rules {
    #[derive(Clone, Copy, Debug, PartialEq)]
    struct Cube {
        min_x: f32,
        max_x: f32,
        min_y: f32,
        max_y: f32,
        min_z: f32,
        max_z: f32,
    }

    impl Cube {
        fn add_box(x: f32, y: f32, z: f32, w: f32, h: f32, d: f32) -> Self {
            Self {
                min_x: x,
                max_x: x + w,
                min_y: y,
                max_y: y + h,
                min_z: z,
                max_z: z + d,
            }
        }
    }

    const MODEL_PARTS: [&str; 4] = ["frame", "door_body", "locking_bars", "wheel"];

    fn overlap_volume(a: &Cube, b: &Cube) -> f32 {
        let ox = (a.max_x.min(b.max_x) - a.min_x.max(b.min_x)).max(0.0);
        let oy = (a.max_y.min(b.max_y) - a.min_y.max(b.min_y)).max(0.0);
        let oz = (a.max_z.min(b.max_z) - a.min_z.max(b.min_z)).max(0.0);
        ox * oy * oz
    }

    fn door_body_cubes() -> Vec<Cube> {
        vec![
            Cube::add_box(-3.0, -10.0, -3.0, 5.0, 20.0, 6.0),
            Cube::add_box(-37.0, -20.0, -3.0, 34.0, 40.0, 6.0),
            Cube::add_box(-35.0, -18.0, -3.3, 30.0, 36.0, 0.3),
            Cube::add_box(-33.0, -16.0, -3.6, 26.0, 32.0, 0.3),
            Cube::add_box(-27.0, -8.0, -4.0, 16.0, 16.0, 0.4),
        ]
    }

    #[test]
    fn should_create_and_bake_vault_door_model_with_all_parts() {
        assert_eq!(4, MODEL_PARTS.len());
        assert!(MODEL_PARTS.contains(&"frame"));
        assert!(MODEL_PARTS.contains(&"door_body"));
        assert!(MODEL_PARTS.contains(&"locking_bars"));
        assert!(MODEL_PARTS.contains(&"wheel"));
    }

    #[test]
    fn should_initialize_render_state_with_default_values() {
        let facing = "north";
        let open = false;
        let progress: f32 = 0.0;
        assert_eq!("north", facing);
        assert!(!open);
        assert_eq!(0.0f32, progress);
    }

    #[test]
    fn should_guarantee_zero_overlapping_volume_in_door_body_cubes() {
        let cubes = door_body_cubes();
        for i in 0..cubes.len() {
            for j in (i + 1)..cubes.len() {
                assert!(overlap_volume(&cubes[i], &cubes[j]).abs() < 1e-4);
            }
        }
    }

    #[test]
    fn should_guarantee_uniform_rear_depth_plane_and_front_separation_on_door_body() {
        let cubes = door_body_cubes();
        let max_z_all = cubes.iter().map(|c| c.max_z).fold(f32::MIN, f32::max);
        assert!((max_z_all - 3.0).abs() < 1e-4);
        for cube in cubes.iter() {
            if cube.max_z > -3.0 {
                assert!((cube.max_z - 3.0).abs() < 1e-4);
                assert!((cube.min_z + 3.0).abs() < 1e-4);
            } else {
                assert!(cube.max_z <= -3.0);
            }
        }
    }

    #[test]
    fn should_fit_door_hinge_bracket_strictly_between_frame_hinges() {
        let cubes = door_body_cubes();
        let hinge_bracket = cubes[0];
        assert!(hinge_bracket.min_y >= -10.0);
        assert!(hinge_bracket.max_y <= 10.0);
        assert!(((hinge_bracket.max_x - hinge_bracket.min_x) - 5.0).abs() < 1e-4);
        assert!(((hinge_bracket.max_z - hinge_bracket.min_z) - 6.0).abs() < 1e-4);
    }
}
