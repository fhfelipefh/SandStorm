#[cfg(test)]
mod sonic_blast_visual_effect_test {
    use crate::vec3::Vec3;
    use std::fs;
    use std::path::PathBuf;

    const SONIC: &str = "src/main/java/com/fhfelipefh/sandstorm/content/effect/SonicBlastVisualEffect.java";

    fn repo_root() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..")
    }

    fn java_double_constant(name: &str) -> f64 {
        let path = repo_root().join(SONIC);
        let source = fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        let marker = format!("public static final double {name} = ");
        let start = source.find(&marker).expect("constant declared") + marker.len();
        let end = source[start..].find(';').expect("constant terminated") + start;
        source[start..end].trim().parse().expect("numeric constant")
    }

    #[test]
    fn should_calculate_ray_step_points_correctly() {
        let default_step = java_double_constant("DEFAULT_STEP");
        let sonic_ring_interval = java_double_constant("SONIC_RING_INTERVAL");

        let origin = Vec3::new(10.0, 64.0, 10.0);
        let direction = Vec3::new(1.0, 0.0, 0.0);
        let range = 24.0;

        let end = Vec3::new(origin.x + direction.x * range, origin.y, origin.z);
        assert!((end.x - 34.0).abs() < 0.001);
        assert!((end.y - 64.0).abs() < 0.001);
        assert!((end.z - 10.0).abs() < 0.001);
        assert!((origin.distance_to(end) - 24.0).abs() < 0.001);

        let mut count = 0;
        let mut last_ring_dist = 0.0;
        let mut ring_count = 0;
        let mut d = 0.8;
        while d <= range {
            count += 1;
            if d - last_ring_dist >= sonic_ring_interval {
                ring_count += 1;
                last_ring_dist = d;
            }
            d += default_step;
        }

        assert!(count >= 30);
        assert!(ring_count >= 7);
    }

    #[test]
    fn should_maintain_collinear_direction_along_beam() {
        let default_step = java_double_constant("DEFAULT_STEP");

        let origin = Vec3::new(0.0, 70.0, 0.0);
        let direction = Vec3::new(0.0, 0.0, 1.0).normalize();

        let mut d = 0.8;
        while d <= 10.0 {
            let point = Vec3::new(
                origin.x + direction.x * d,
                origin.y + direction.y * d,
                origin.z + direction.z * d,
            );
            assert!(point.x.abs() < 0.001);
            assert!((point.y - 70.0).abs() < 0.001);
            assert!((point.z - d).abs() < 0.001);
            d += default_step;
        }
    }
}
