#[cfg(test)]
mod ion_sandstorm_test {
    use crate::radar::{AnomalyTarget, find_closest_anomaly};
    use crate::weather::SandstormWeather;

    fn target(x: i32, y: i32, z: i32, kind: &str) -> AnomalyTarget {
        AnomalyTarget { x, y, z, anomaly_type: kind.to_owned() }
    }

    #[test]
    fn ion_storm_threshold_should_be_reached_at_high_intensity() {
        let mut weather = SandstormWeather::new();
        weather.start_sandstorm(1000, 0.90);
        for _ in 0..200 {
            weather.tick();
        }
        assert!(weather.is_active());
        assert!(weather.intensity() >= 0.70);
    }

    #[test]
    fn low_intensity_sandstorm_should_not_qualify_as_ion_storm() {
        let mut weather = SandstormWeather::new();
        weather.start_sandstorm(1000, 0.40);
        for _ in 0..200 {
            weather.tick();
        }
        assert!(weather.is_active());
        assert!(weather.intensity() < 0.70);
    }

    #[test]
    fn radar_should_identify_fuel_silo_and_outpost_anomalies() {
        let targets = [target(20, 35, 0, "fuel_silo"), target(-40, 64, 0, "outpost_terminal")];
        let silo = find_closest_anomaly(0, 35, 0, Some(&targets), 30.0).unwrap();
        assert_eq!(silo.target.anomaly_type, "fuel_silo");
        assert!((silo.horizontal_distance - 20.0).abs() < 0.01);
        assert_eq!(silo.cardinal_direction, "E");
        let outpost = find_closest_anomaly(-30, 64, 0, Some(&targets), 30.0).unwrap();
        assert_eq!(outpost.target.anomaly_type, "outpost_terminal");
        assert!((outpost.horizontal_distance - 10.0).abs() < 0.01);
        assert_eq!(outpost.cardinal_direction, "W");
    }
}
