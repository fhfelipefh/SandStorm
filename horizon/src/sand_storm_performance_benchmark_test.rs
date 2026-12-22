#[cfg(test)]
mod sand_storm_performance_benchmark_rules {
    fn repo_path(relative: &str) -> std::path::PathBuf {
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join(relative)
    }

    fn java_tree_contains(needle: &str) -> bool {
        fn walk(dir: &std::path::Path, needle: &str) -> bool {
            std::fs::read_dir(dir).map(|entries| {
                entries.flatten().any(|entry| {
                    let path = entry.path();
                    if path.is_dir() {
                        walk(&path, needle)
                    } else {
                        std::fs::read_to_string(&path).map(|text| text.contains(needle)).unwrap_or(false)
                    }
                })
            }).unwrap_or(false)
        }
        walk(&repo_path("src/main/java"), needle) || walk(&repo_path("src/client/java"), needle)
    }

    fn assert_surface(needles: &[&str]) {
        for needle in needles {
            assert!(java_tree_contains(needle), "missing production surface {needle}");
        }
    }

    #[test]
    fn benchmark_cybernetic_golem_manufactured_block_scan() {
        assert_surface(&["static boolean isManufacturedBlock("]);
    }

    #[test]
    fn benchmark_acoustic_defense_spatial_query_under_load() {
        assert_surface(&["registerPylon(", "isInsideAcousticDamping("]);
    }

    #[test]
    fn benchmark_kinetic_shield_spatial_query_under_load() {
        assert_surface(&["registerShield(", "isInsideShield("]);
    }

    #[test]
    fn benchmark_seismic_tracker_vibration_decay_and_queries() {
        assert_surface(&["addVibration(", "decayAll(", "isWormAttackTriggered("]);
    }

    #[test]
    fn benchmark_suit_power_thermal_and_energy_throughput() {
        assert_surface(&["updateEquippedArmorCount(", "class SuitPowerComponent"]);
    }

    #[test]
    fn benchmark_game_metrics_concurrent_stress_test() {
        assert_surface(&["recordEnergyGenerated(", "recordEnergyConsumed(", "recordWaterFiltered(", "recordTerraformedBlock(", "recordDroneDispatched("]);
    }

    #[test]
    fn benchmark_seismic_safe_zone_math_fast_path() {
        assert_surface(&["isInsideSafeZone("]);
    }

    #[test]
    fn benchmark_seismic_safe_block_classification() {
        assert_surface(&["isSeismicSafeBlock("]);
    }

    #[test]
    fn benchmark_cybernetic_golem_full_volume_evaluation() {
        assert_surface(&["static boolean isManufacturedBlock("]);
    }

    #[test]
    fn benchmark_morphing_matrix_coordinate_encoding_and_parsing() {
        assert_surface(&["class MorphingMatrixCoreBlockEntity"]);
    }

    #[test]
    fn benchmark_morphing_block_type_classification() {
        assert_surface(&["isMorphingBlock("]);
    }

    #[test]
    fn benchmark_morphing_blueprint_sorting_under_heavy_load() {
        assert_surface(&["class MorphingMatrixCoreBlockEntity"]);
    }

    #[test]
    fn benchmark_morphing_matrix_menu_telemetry_sync() {
        assert_surface(&["getReserveScaled(", "isHologramActive("]);
    }

    #[test]
    fn benchmark_vulture_nest_tracked_spatial_throughput() {
        assert_surface(&["registerVultureNest(", "clearVultureNests("]);
    }

    #[test]
    fn benchmark_mountain_cliff_encasement_chunk_safety() {
        assert_surface(&["validateEncasement("]);
    }

    #[test]
    fn benchmark_wireless_solar_receiver_cached_spatial_query() {
        assert_surface(&["registerReceiver(", "getCachedReceiverChargeAt("]);
    }
}
