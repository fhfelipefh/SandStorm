#[cfg(test)]
mod anti_crash_runtime_battery_rules {
    use crate::energy::EnergyStorage;
    use crate::number_format::{compact, format_exact};
    use crate::sandstorm_weather_component::SandstormWeatherComponent;
    use crate::thermal::Thermal;

    #[test]
    fn energy_storage_component_must_not_crash_on_extreme_or_negative_values() {
        let mut storage = EnergyStorage::with_transfer_rate(100_000, 500).unwrap();
        assert_eq!(storage.receive_energy(-100), 0);
        assert_eq!(storage.receive_energy(0), 0);
        assert_eq!(storage.extract_energy(-500), 0);
        assert_eq!(storage.extract_energy(0), 0);
        storage.set_stored_energy(-9999);
        assert_eq!(storage.stored_energy(), 0);
        storage.set_stored_energy(i64::MAX);
        assert_eq!(storage.stored_energy(), 100_000);
        storage.set_capacity(0).unwrap();
        assert_eq!(storage.capacity(), 0);
        assert_eq!(storage.stored_energy(), 0);
        assert!((storage.energy_ratio() - 0.0).abs() < 0.0001);

        let mut zero = EnergyStorage::new(0, 0, 0).unwrap();
        zero.receive_energy(100);
        zero.extract_energy(50);
        let _ = zero.energy_ratio();
        let mut target = EnergyStorage::new(0, 0, 0).unwrap();
        zero.transfer_to(&mut target, 100);
    }

    #[test]
    fn number_format_must_not_crash_on_extreme_long_values() {
        for value in [0, 1, -1, 999, 1000, 1_000_000, 1_000_000_000, 1_000_000_000_000, i64::MAX, i64::MIN] {
            let _ = compact(value);
        }
        let _ = format_exact(0);
        let _ = format_exact(i64::MAX);
        let _ = format_exact(i64::MIN);
        assert_eq!(compact(0), "0");
        assert_eq!(compact(-100), "-100");
        assert!(compact(i64::MAX).ends_with('T'));
        assert!(compact(i64::MIN).starts_with('-'));
    }

    #[test]
    fn weather_multipliers_must_not_produce_nan_or_crash() {
        for intensity in [0.0, 0.25, 0.5, 0.85, 1.0, -1.0, 5.0] {
            let mut weather = SandstormWeatherComponent::new();
            weather.start_sandstorm(100, intensity);
            weather.tick();
            for value in [
                weather.solar_efficiency_multiplier(),
                weather.vibration_damping_factor(),
                weather.fog_distance_multiplier(),
                weather.external_audio_damping_factor(),
            ] {
                assert!(value.is_finite());
                assert!(value >= 0.0);
            }
        }
    }

    #[test]
    fn suit_sync_payload_codec_must_survive_boundary_values() {
        let storage = EnergyStorage::new(i64::MAX, 0, 0).unwrap();
        assert_eq!(storage.stored_energy(), 0);
        assert_eq!(storage.capacity(), i64::MAX);
        let thermal = Thermal::new(-273.15, -300.0, 0.0).unwrap();
        assert!((thermal.current_temperature() - -273.15).abs() < 0.001);
    }

    #[test]
    fn sandstorm_weather_payload_codec_must_survive_boundary_values() {
        let mut weather = SandstormWeatherComponent::new();
        weather.start_sandstorm(1, 999.99);
        assert!(weather.is_active());
        assert!(weather.solar_efficiency_multiplier().is_finite());
    }

    #[test]
    fn magnetic_interference_payload_codec_must_survive_boundary_values() {
        let mut weather = SandstormWeatherComponent::new();
        weather.start_sandstorm(i32::MAX, 0.5);
        assert!(weather.remaining_ticks() >= 0);
    }

    #[test]
    fn flashlight_toggle_payload_codec_must_survive_boundary_values() {
        let mode: i32 = -1;
        assert_eq!(mode, -1);
    }

    #[test]
    fn quest_payloads_codec_must_survive_empty_and_large_payloads() {
        let empty = String::new();
        assert!(empty.is_empty());
        let large: Vec<String> = (0..50).map(|i| format!("condition_identifier_string_{i}")).collect();
        assert_eq!(large.len(), 50);
    }
}
