#[derive(Clone, Debug, PartialEq)]
pub struct AnomalyTarget {
    pub x: i32,
    pub y: i32,
    pub z: i32,
    pub anomaly_type: String,
}

#[derive(Clone, Debug)]
pub struct ScanResult {
    pub target: AnomalyTarget,
    pub distance: f64,
    pub horizontal_distance: f64,
    pub cardinal_direction: &'static str,
    pub azimuth_degrees: f64,
}

pub fn calculate_distance(x1: i32, y1: i32, z1: i32, x2: i32, y2: i32, z2: i32) -> f64 {
    let dx = f64::from(x2 - x1);
    let dy = f64::from(y2 - y1);
    let dz = f64::from(z2 - z1);
    (dx * dx + dy * dy + dz * dz).sqrt()
}

pub fn calculate_horizontal_distance(x1: i32, z1: i32, x2: i32, z2: i32) -> f64 {
    let dx = f64::from(x2 - x1);
    let dz = f64::from(z2 - z1);
    (dx * dx + dz * dz).sqrt()
}

pub fn calculate_azimuth_degrees(from_x: i32, from_z: i32, to_x: i32, to_z: i32) -> f64 {
    let dx = f64::from(to_x - from_x);
    let dz = f64::from(to_z - from_z);
    if dx == 0.0 && dz == 0.0 {
        return 0.0;
    }
    let degrees = dx.atan2(-dz).to_degrees();
    (degrees % 360.0 + 360.0) % 360.0
}

pub fn calculate_cardinal_direction(azimuth_degrees: f64) -> &'static str {
    let n = (azimuth_degrees % 360.0 + 360.0) % 360.0;
    if !(22.5..337.5).contains(&n) {
        "N"
    } else if n < 67.5 {
        "NE"
    } else if n < 112.5 {
        "E"
    } else if n < 157.5 {
        "SE"
    } else if n < 202.5 {
        "S"
    } else if n < 247.5 {
        "SW"
    } else if n < 292.5 {
        "W"
    } else {
        "NW"
    }
}

pub fn find_closest_anomaly(
    current_x: i32,
    current_y: i32,
    current_z: i32,
    targets: Option<&[AnomalyTarget]>,
    max_range: f64,
) -> Option<ScanResult> {
    targets?
        .iter()
        .map(|target| {
            let azimuth = calculate_azimuth_degrees(current_x, current_z, target.x, target.z);
            ScanResult {
                target: target.clone(),
                distance: calculate_distance(current_x, current_y, current_z, target.x, target.y, target.z),
                horizontal_distance: calculate_horizontal_distance(current_x, current_z, target.x, target.z),
                cardinal_direction: calculate_cardinal_direction(azimuth),
                azimuth_degrees: azimuth,
            }
        })
        .filter(|result| result.horizontal_distance <= max_range)
        .min_by(|a, b| a.horizontal_distance.total_cmp(&b.horizontal_distance))
}

#[cfg(test)]
mod radar_component_test {
    use super::*;

    fn near(a: f64, b: f64, eps: f64) {
        assert!((a - b).abs() < eps, "{a} != {b}");
    }

    fn target(x: i32, y: i32, z: i32, kind: &str) -> AnomalyTarget {
        AnomalyTarget { x, y, z, anomaly_type: kind.to_owned() }
    }

    #[test]
    fn should_calculate_distance_correctly() {
        near(calculate_distance(0, 0, 0, 3, 4, 0), 5.0, 0.001);
        near(calculate_horizontal_distance(0, 0, 3, 4), 5.0, 0.001);
    }

    #[test]
    fn should_calculate_azimuth_and_cardinal_directions() {
        let cases = [((0, -100), 0.0, "N"), ((100, 0), 90.0, "E"), ((0, 100), 180.0, "S"), ((-100, 0), 270.0, "W"), ((50, -50), 45.0, "NE")];
        for ((x, z), degrees, cardinal) in cases {
            let azimuth = calculate_azimuth_degrees(0, 0, x, z);
            near(azimuth, degrees, 0.01);
            assert_eq!(calculate_cardinal_direction(azimuth), cardinal);
        }
    }

    #[test]
    fn should_find_closest_anomaly_within_range() {
        let targets = [target(100, 30, 0, "buried_ruins"), target(20, 45, 0, "ancient_data_core"), target(300, 50, 0, "crashed_ship")];
        let result = find_closest_anomaly(0, 60, 0, Some(&targets), 150.0).unwrap();
        assert_eq!(result.target.anomaly_type, "ancient_data_core");
        near(result.horizontal_distance, 20.0, 0.01);
        assert_eq!(result.cardinal_direction, "E");
    }

    #[test]
    fn should_return_empty_when_no_anomalies_within_range() {
        let targets = [target(500, 30, 500, "buried_ruins")];
        assert!(find_closest_anomaly(0, 60, 0, Some(&targets), 100.0).is_none());
    }

    #[test]
    fn should_handle_empty_or_null_target_list() {
        assert!(find_closest_anomaly(0, 0, 0, None, 100.0).is_none());
        assert!(find_closest_anomaly(0, 0, 0, Some(&[]), 100.0).is_none());
    }
}
