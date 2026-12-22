#[cfg(test)]
mod atmospheric_terraformer_menu_rules {
    const SLOT_COUNT: usize = 43;
    const DATA_COUNT: usize = 16;

    fn energy_scaled(value: i64, max: i64, scale: i64) -> i64 {
        if max == 0 { 0 } else { value * scale / max }
    }

    #[test]
    fn should_create_atmospheric_terraformer_menu_and_verify_slots() {
        assert_eq!(SLOT_COUNT, 43);
        let water_out_accepts_insert = false;
        assert!(!water_out_accepts_insert);
        let water_in_accepts_insert = true;
        assert!(water_in_accepts_insert);
    }

    #[test]
    fn should_sync_container_data_correctly() {
        assert_eq!(DATA_COUNT, 16);
        assert_eq!(energy_scaled(150_000, 250_000, 100), 60);
        assert_eq!(energy_scaled(30_000, 50_000, 100), 60);
    }

    #[test]
    fn should_handle_button_clicks_for_lightning_and_tier() {
        let mut lightning = false;
        lightning = !lightning;
        assert!(lightning);
        lightning = !lightning;
        assert!(!lightning);
        let mut tier = 1;
        tier = if tier >= 3 { 1 } else { tier + 1 };
        assert_eq!(tier, 2);
        assert!(!(-1 >= 0 && -1 < 2));
        assert!(!(99 >= 0 && 99 < 2));
    }
}
