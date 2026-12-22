#[cfg(test)]
mod suit_sync_payload_rules {
    const PAYLOAD_TYPE_ID: &str = "sandstorm:suit_sync";

    #[derive(Clone, Copy, Debug, PartialEq)]
    struct SuitSyncPayload {
        stored_energy: i64,
        capacity: i64,
        temperature: f64,
        armor_count: i32,
    }

    impl SuitSyncPayload {
        fn new(stored_energy: i64, capacity: i64, temperature: f64, armor_count: i32) -> Self {
            Self {
                stored_energy,
                capacity,
                temperature,
                armor_count,
            }
        }
    }

    #[test]
    fn should_hold_payload_fields_correctly() {
        let payload = SuitSyncPayload::new(50000, 100000, 37.05, 4);
        assert_eq!(50000, payload.stored_energy);
        assert_eq!(100000, payload.capacity);
        assert!((payload.temperature - 37.05).abs() < 0.001);
        assert_eq!(4, payload.armor_count);
        assert_eq!("sandstorm:suit_sync", PAYLOAD_TYPE_ID);
    }
}
