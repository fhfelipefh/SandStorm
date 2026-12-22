#[cfg(test)]
mod sandstorm_debug_rules {
    use std::fs;
    use std::path::PathBuf;

    const JAVA: &str = "src/main/java/com/fhfelipefh/sandstorm";

    fn repo_root() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..")
    }

    fn read(relative: &str) -> String {
        let path = repo_root().join(relative);
        fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
    }

    fn assert_declared(source: &str, names: &[&str]) {
        for name in names {
            assert!(source.contains(&format!("\"{name}\"")), "{name}");
        }
    }

    #[test]
    fn should_register_all_debug_commands_and_subcommands() {
        let source = read(&format!("{JAVA}/content/command/SandstormDebugCommand.java"));
        assert_declared(
            &source,
            &[
                "sandstorm_debug", "phase", "spawn", "robot", "golem", "setup", "structure", "suit", "refill",
                "drain", "swarm", "status", "reset", "order", "weather", "start", "stop", "seismic", "list",
                "sandstorm", "debug", "sandstorm_golem",
            ],
        );
    }

    #[test]
    fn should_validate_supported_phases_list() {
        let source = read(&format!("{JAVA}/content/command/SandstormDebugCommand.java"));
        assert!(source.contains("getSupportedPhases"));
        assert_declared(&source, &["all"]);
    }

    #[test]
    fn should_validate_supported_spawnables_list() {
        let source = read(&format!("{JAVA}/content/command/SandstormDebugCommand.java"));
        assert!(source.contains("getSupportedSpawnables"));
        assert_declared(
            &source,
            &[
                "cyborg_excavator", "cyborg_builder", "cyborg_harvester", "excavator_vehicle", "megazord",
                "megazord_flight", "megazord_sub", "megazord_apex", "cargo_drone", "builder_drone", "sandworm",
                "sandboard", "scrap_sentinel", "scrap_sentinel_dormant", "aquifer_beetle",
                "aquifer_beetle_hibernating", "derelict_automaton", "cyber_hound", "cyber_steed", "laborer_unit",
                "scout_drone", "crawler_drone", "cybernetic_golem", "grazer", "fanghorn", "frostclaw", "glinthawk",
                "waterwing",
            ],
        );
    }

    #[test]
    fn should_validate_supported_facilities_list() {
        let source = read(&format!("{JAVA}/content/command/SandstormDebugCommand.java"));
        assert!(source.contains("getSupportedFacilities"));
        assert_declared(
            &source,
            &[
                "cyborg_outpost", "medbay_clinic", "bioreactor_lab", "molecular_workshop", "spike_fortress",
                "power_station", "megastructure_site", "hydroponics_dome", "deep_drill_station",
                "defense_perimeter", "refinery_complex", "terraformer_dome", "maglev_station", "starter_base",
                "ancient_ruin_site", "clone_facility", "plasma_defense_complex", "geothermal_well", "orbital_array",
                "colossal_castle", "computer", "biospheres_all", "vault", "carbon_foundry", "carbon", "extractor",
                "furnace",
            ],
        );
    }

    #[test]
    fn should_test_swarm_manager_orders_integration() {
        let swarm = read(&format!("{JAVA}/content/entity/cyborg/CyborgSwarmManager.java"));
        assert!(swarm.contains("setGlobalTacticalOrder("));
        assert!(swarm.contains("getGlobalTacticalOrder()"));
        assert!(swarm.contains("tryReserveBlock("));
        assert!(swarm.contains("isBlockReserved("));
        assert!(swarm.contains("releaseAll()"));
    }
}
