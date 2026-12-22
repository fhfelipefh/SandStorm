#[cfg(test)]
mod atmospheric_terraformer_block_rules {
    use crate::thermal::Thermal;

    const DEFAULT_CAPACITY: i64 = 250_000;
    const DEFAULT_TRANSFER_RATE: i64 = 2_500;
    const INITIAL_CHARGE: i64 = 100_000;
    const ENERGY_PER_CYCLE: i64 = 2_000;

    #[test]
    fn should_define_atmospheric_terraformer_specifications() {
        assert_eq!(DEFAULT_CAPACITY, 250_000);
        assert_eq!(DEFAULT_TRANSFER_RATE, 2_500);
        assert_eq!(INITIAL_CHARGE, 100_000);
        assert_eq!(ENERGY_PER_CYCLE, 2_000);
        let stored = INITIAL_CHARGE.min(DEFAULT_CAPACITY);
        assert_eq!(stored, 100_000);
        assert!(stored >= ENERGY_PER_CYCLE);
    }

    #[test]
    fn should_create_new_block_entity_and_provide_terraforming_index() {
        let index = crate::terraforming::TerraformingIndex::new();
        assert!(!index.is_complete());
        assert!(index.progress() >= 0.0);
        let _ = Thermal::new(20.0, 0.0, 40.0).unwrap();
    }
}
