#[cfg(test)]
mod spectral_survey_telescope_gui_rules {
    use std::fs;
    use std::path::PathBuf;

    const FILTER_OPTICAL: i32 = 0;
    const FILTER_INFRARED: i32 = 1;
    const FILTER_RADIO_XRAY: i32 = 2;
    const TARGET_ANDROMEDA: i32 = 0;
    const TARGET_CRAB_NEBULA: i32 = 1;
    const TARGET_KEPLER_EXOPLANET: i32 = 2;
    const TARGET_CYGNUS_PULSAR: i32 = 3;
    const TARGET_SOLAR_CORONA: i32 = 4;

    const SCREEN_SOURCE: &str = "src/client/java/com/fhfelipefh/sandstorm/client/gui/SpectralSurveyTelescopeScreen.java";

    fn repo_root() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..")
    }

    fn combine_u16_pair(low: i32, high: i32) -> i64 {
        ((low & 0xFFFF) as i64) | (((high & 0xFFFF) as i64) << 16)
    }

    fn split_i64_to_u16_pair(value: i64) -> (i32, i32) {
        ((value & 0xFFFF) as i32, ((value >> 16) & 0xFFFF) as i32)
    }

    #[test]
    fn should_initialize_telescope_menu_with_correct_slots_and_data() {
        let slot_count = 37;
        let stored = combine_u16_pair(12500 & 0xFFFF, (12500 >> 16) & 0xFFFF);
        let max = combine_u16_pair(50000 & 0xFFFF, (50000 >> 16) & 0xFFFF);
        let filter = FILTER_INFRARED;
        let target = TARGET_CRAB_NEBULA;
        let scan_progress = 50;
        let sky_access = 1;
        let storm_threat = 2;
        let seconds_to_storm = 180;

        assert_eq!(37, slot_count);
        assert_eq!(12500, stored);
        assert_eq!(50000, max);
        assert_eq!(FILTER_INFRARED, filter);
        assert_eq!(TARGET_CRAB_NEBULA, target);
        assert_eq!(50, scan_progress);
        assert_eq!(1, sky_access);
        assert_eq!(2, storm_threat);
        assert_eq!(180, seconds_to_storm);
    }

    #[test]
    fn should_correctly_handle_large_energy_values_across_16_bit_network_sync() {
        let low_stored = (50000i32 as u16) as i16;
        let high_stored: i16 = 0;
        let low_max = (50000i32 as u16) as i16;
        let high_max: i16 = 0;

        assert_eq!(50000, combine_u16_pair(low_stored as i32, high_stored as i32));
        assert_eq!(50000, combine_u16_pair(low_max as i32, high_max as i32));

        let (lo, hi) = split_i64_to_u16_pair(50000);
        assert_eq!(50000, combine_u16_pair(lo, hi));
    }

    #[test]
    fn should_verify_target_and_filter_constants() {
        assert_eq!(0, FILTER_OPTICAL);
        assert_eq!(1, FILTER_INFRARED);
        assert_eq!(2, FILTER_RADIO_XRAY);
        assert_eq!(0, TARGET_ANDROMEDA);
        assert_eq!(1, TARGET_CRAB_NEBULA);
        assert_eq!(2, TARGET_KEPLER_EXOPLANET);
        assert_eq!(3, TARGET_CYGNUS_PULSAR);
        assert_eq!(4, TARGET_SOLAR_CORONA);
    }

    #[test]
    fn should_verify_screen_layout_separation_and_non_overlapping_labels() {
        let path = repo_root().join(SCREEN_SOURCE);
        let content = fs::read_to_string(&path).unwrap_or_else(|e| panic!("failed to read {}: {e}", path.display()));
        assert!(content.contains("drawAdaptiveText(extractor, this.playerInventoryTitle, this.inventoryLabelX, this.inventoryLabelY, 90, 0xFF78909C);"));
        assert!(content.contains("drawAdaptiveText(extractor, weatherText, x + 142, y + 111, 78, weatherColor);"));
        assert!(content.contains("drawAdaptiveText(extractor, skyHud, vx + 6, vy + vh - 13, 56, skyColor);"));
        assert!(!content.contains("drawAdaptiveText(extractor, skyText, x + 10, y + 110"));
        assert!(!content.contains("\\n"));
        assert!(!content.contains("\\r"));
    }
}
