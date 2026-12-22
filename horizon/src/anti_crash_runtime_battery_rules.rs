#[cfg(test)]
mod anti_crash_runtime_battery_rules {
    use crate::energy::EnergyStorage;
    use crate::number_format::{compact, format_exact};

    #[test]
    fn energy_storage_component_must_not_crash_on_extreme_or_negative_values() {
        let mut storage = EnergyStorage::new(100000, 500, 500).unwrap();

        assert_eq!(0, storage.receive_energy(-100));
        assert_eq!(0, storage.receive_energy(0));
        assert_eq!(0, storage.extract_energy(-500));
        assert_eq!(0, storage.extract_energy(0));

        storage.set_stored_energy(-9999);
        assert_eq!(0, storage.stored_energy());

        storage.set_stored_energy(i64::MAX);
        assert_eq!(100000, storage.stored_energy());

        storage.set_capacity(0).unwrap();
        assert_eq!(0, storage.capacity());
        assert_eq!(0, storage.stored_energy());
        assert!((storage.energy_ratio() - 0.0).abs() < 0.0001);

        let mut zero_storage = EnergyStorage::new(0, 0, 0).unwrap();
        let mut other = EnergyStorage::new(0, 0, 0).unwrap();
        zero_storage.receive_energy(100);
        zero_storage.extract_energy(50);
        zero_storage.energy_ratio();
        assert_eq!(0, zero_storage.transfer_to(&mut other, 100));
    }

    #[test]
    fn number_format_must_not_crash_on_extreme_long_values() {
        for value in [0, 1, -1, 999, 1000, 1000000, 1000000000, 1000000000000, i64::MAX, i64::MIN] {
            compact(value);
        }
        format_exact(0);
        format_exact(i64::MAX);
        format_exact(i64::MIN);

        assert_eq!("0", compact(0));
        assert_eq!("-100", compact(-100));
        assert!(compact(i64::MAX).ends_with('T'));
        assert!(compact(i64::MIN).starts_with('-'));
    }
}
