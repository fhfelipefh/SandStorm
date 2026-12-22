#[allow(dead_code)]
mod energy;
mod hydroponic;
mod chemical_refinery;
#[allow(dead_code)]
mod processor;
#[allow(dead_code)]
mod wireless;
#[allow(dead_code)]
mod thermal;
#[allow(dead_code)]
mod chip;
#[allow(dead_code)]
mod suit;
#[allow(dead_code)]
mod brackish;
#[allow(dead_code)]
mod vibration;
#[allow(dead_code)]
mod radar;
#[allow(dead_code)]
mod seismic;
#[allow(dead_code)]
mod weather;
#[allow(dead_code)]
mod terraforming;
#[allow(dead_code)]
mod desalination;
#[allow(dead_code)]
mod dew_condenser;
#[allow(dead_code)]
mod molecular;
#[allow(dead_code)]
mod number_format;
#[allow(dead_code)]
mod metrics;
mod ion_sandstorm;
#[allow(dead_code)]
mod config;
#[allow(dead_code)]
mod suit_upgrade;
#[allow(dead_code)]
mod player_suit_saved_data;
#[allow(dead_code)]
mod suit_survival;
mod combat_rebalance;
#[allow(dead_code)]
mod specs;
#[allow(dead_code)]
mod thermal_generator;
mod ancient_bunker;
mod bunker_catalog;
mod wfc;
mod terrain;
mod asset_integrity_rules;
mod sand_storm_bonus_chest_rules;
mod sandworm_model_rules;
mod sand_maglev_rail_block_rules;
mod cyber_steed_mount_usability_rules;
mod atmospheric_terraformer_block_entity_rules;
mod fase25_bio_cybernetics_rules;
mod fase24_med_bay_and_magic_suppression_rules;
mod fase23_molecular_modifier_rules;
mod showcase_vulture_and_glider_rules;
mod technology_tool_restriction_handler_rules;
mod vault_door_redstone_and_interaction_rules;
mod clone_network_saved_data;
mod sandstorm_weather_component;
mod anti_crash_runtime_battery_rules;
mod adaptive_text_test;
mod wireless_solar_receiver;
mod electric_fence_pylon;
mod electric_fence_pylon_test;
mod dew_condenser_block_entity;
mod ruins_saved_data;
mod procedural_ruins_manager;
mod geothermal;
mod irrigation;
mod loot;
mod petra_dungeon;
mod mountain_cliff;
mod petra_facade;
mod dungeon_shell;
mod petra_catalog;
mod military_lab_catalog;
mod excavation_hive_catalog;
mod cryo_vault_catalog;
mod millennial_repository_catalog;
mod colossal_castle;
mod fuel_silo;
mod ruins;
mod spaceship;
mod machine;
mod containers;
mod recipe;
mod recipes_data;
mod runtime;

use mod_api::{self, ChunkLoadEvent, DataPackFilesEvent, Hooks, RegistrationContext, Registrar, ServerHost, ServerTickEvent};
use runtime::{ChemicalRefineryPart, DesalinationPart, HydroponicPart, MachineConfig, MachinePart};

const MACHINES: &[MachineConfig] = &[
    MachineConfig { name: "printer_3d", max_progress: 100, input0: 0, input1: Some(1), output: 2, battery: 3 },
    MachineConfig { name: "nanite_fabricator", max_progress: 120, input0: 0, input1: Some(1), output: 2, battery: 3 },
    MachineConfig { name: "material_deconstructor", max_progress: 50, input0: 0, input1: None, output: 1, battery: 2 },
];

#[derive(Default)]
struct SandStorm;

#[mod_api::horizon_mod]
impl Hooks for SandStorm {
    fn server_tick(&self, host: &mut dyn ServerHost, _event: &mut ServerTickEvent<'_>) {
        for (command, attempts) in loot::drain_batch() {
            if !host.commands().run_command(&command) {
                loot::requeue(command, attempts);
            }
        }
    }

    fn data_pack_files(&self, _: &mut dyn ServerHost, event: &mut DataPackFilesEvent<'_>) {
        event.files.extend(vanilla_recipes::pack_files());
    }

    fn chunk_load(&self, host: &mut dyn ServerHost, event: &mut ChunkLoadEvent<'_>) {
        spaceship::on_chunk_load(host, event);
        ruins::on_chunk_load(host, event);
    }

    fn register(&self, r: &mut dyn Registrar, _: &RegistrationContext) {
        for config in MACHINES {
            let kind = r.block_entity_type(config.name).blocks(&[config.name]).build();
            r.block_entity_part(&kind, MachinePart::new(*config))
                .expect("native machine block entity");
        }
        let refinery = r.block_entity_type("chemical_refinery").blocks(&["chemical_refinery"]).build();
        r.block_entity_part(&refinery, ChemicalRefineryPart::new())
            .expect("native chemical refinery block entity");
        let hydroponic = r.block_entity_type("hydroponic_chamber").blocks(&["hydroponic_chamber"]).build();
        r.block_entity_part(&hydroponic, HydroponicPart::new())
            .expect("native hydroponic block entity");
        let desalination = r.block_entity_type("desalination_filter").blocks(&["desalination_filter"]).build();
        r.block_entity_part(&desalination, DesalinationPart::new())
            .expect("native desalination block entity");
        containers::register(r);
        let generator = terrain::DesertPlanet {
            sand: r.block_key("minecraft:sand"),
            sandstone: r.block_key("minecraft:sandstone"),
            stone: r.block_key("minecraft:stone"),
            deepslate: r.block_key("minecraft:deepslate"),
            bedrock: r.block_key("minecraft:bedrock"),
        };
        r.register_chunk_generator("desert_planet", generator);
    }
}
mod abandoned_excavation_hive_dungeon_test;
mod abandoned_military_lab_dungeon_test;
mod abandoned_outpost_generator_test;
mod acoustic_defense_tracker_test;
mod ancient_bunker_generator_test;
mod android_intelligence_and_order_test;
mod anti_crash_runtime_battery_test;
mod aquifer_beetle_test;
mod asset_integrity_test;
mod atmospheric_terraformer_block_entity_test;
mod atmospheric_terraformer_block_test;
mod atmospheric_terraformer_menu_test;
mod autonomous_sonic_turret_model_test;
mod autonomous_sonic_turret_test;
mod base_machine_item_persistence_test;
mod bed_restriction_handler_test;
mod biosphere_system_test;
mod brackish_water_block_test;
mod cargo_drone_entity_test;
mod chemical_refinery_block_entity_test;
mod chemical_refinery_block_test;
mod colossal_castle_generator_test;
mod crushing_spike_gate_block_entity_test;
mod crushing_spike_gate_block_test;
mod cryo_and_cybernetics_features_test;
mod cryo_reactor_mechanic_test;
mod cryo_revival_vat_gui_and_transfer_api_test;
mod cyber_mole_entity_test;
mod cyber_steed_fall_resistance_test;
mod cyber_steed_mount_usability_test;
mod cyber_steed_sprint_mount_and_no_inventory_test;
mod cybernetic_command_uplink_item_test;
mod cybernetic_golem_companion_rules;
mod cybernetic_golem_sand_escape_rules;
mod deep_core_drill_rules;
mod deepslate_tools_rules;
mod desalination_filter_block_entity_rules;
mod desalination_filter_mechanisms_model_rules;
mod dew_condenser_block_rules;
mod dimension_travel_and_phantom_suppression_rules;
mod dungeon_chest_orientation_rules;
mod dungeon_pipe_integrity_and_ground_connection_rules;
mod electric_furnace_and_carbon_rules;
mod emp_paralysis_handler_rules;
mod enemy_damage_integration_rules;
mod excavator_vehicle_entity_rules;
mod exhibition_gallery_manager_rules;
mod extended_machine_menu_rules;
mod fase16_biomes_and_features_rules;
mod fase17_logistics_and_industry_rules;
mod fase18_spike_fortifications_rules;
mod fase19_megastructure_rules;
mod fase21_extremophile_mycology_rules;
mod fase22_bio_pharmacology_rules;
mod fase23_molecular_modifier_test;
mod fase24_med_bay_and_magic_suppression_test;
mod fase25_bio_cybernetics_test;
mod fase26_autonomous_cyborgs_rules;
mod fase27_swarm_and_docking_rules;
mod fase28_holo_tactical_spire_rules;
mod fase29_quantum_cloning_rules;
mod fase30_plasma_defense_rules;
mod fase32_megazord_upgrades_rules;
mod fase33_orbital_satellites_rules;
mod fiberglass_chemical_pipe_rules;
mod fiberglass_spear_item_rules;
mod fiberglass_tools_rules;
mod first_person_suit_arm_rules;
mod flashlight_and_survival_item_rules;
mod flashlight_focal_model;
mod flashlight_focal_model_test;
mod furnace_tiers_and_crate_rules;
mod fused_space_suit_handler_rules;
mod grid_monitor_console_rules;
mod hand_cranked_generator_rules;
mod heavy_kinetic_piston_rules;
mod heavy_machinery_camera_handler_rules;
mod holographic_projection_rules;
mod horizon_machine_recipe_parity_rules;
mod hot_path_performance_rules;
mod hydroponic_chamber_rules;
mod infinite_water_suppression_rules;
mod jei_compatibility_rules;
mod kinetic_shield_generator_rules;
mod kinetic_shield_tracker_rules;
mod machine_completion_feedback_rules;
mod machine_menu_rules;
mod material_deconstructor_rules;
mod megazord_entity_rules;
mod military_lab_block_stages_rules;
mod millennial_repository_dungeon_test;
mod mob_ward_zone_rules;
mod molecular_cargo_capsule_rules;
mod morphing_matrix_system_rules;
mod multiplayer_spawn_handler_rules;
mod nanite_fabricator_block_entity_rules;
mod nanite_fabricator_mechanisms_model_rules;
mod nbt_dungeon_component_rules;
mod new_expansion_blocks_test;
mod nomad_scavenger_test;
mod non_sand_storm_world_compatibility_test;
mod nutrient_terraforming_test;
mod orbital_satellite_test;
mod petra_cliff_dungeon_test;
mod phase15_registry_test;
mod piezo_quartz_test;
mod player_quest_saved_data_test;
mod pneumatic_sand_blaster_test;
mod printer3d_block_entity_test;
mod printer3d_mechanisms_model_test;
mod quantum_cloning_chamber_test;
mod quantum_cloning_hardcore_life_guarantee_test;
mod quantum_disk_drive_block_entity_renderer_test;
mod quantum_disk_storage_test;
mod quantum_sleeper_pod_model_symmetry_test;
mod quantum_terminal_menu_test;
mod quest_claim_integration_test;
mod quest_payload_test;
mod quest_reward_handler_logic_test;
mod questline_progression_graph_test;
mod sand_drop_handler_test;
mod sand_maglev_rail_block_test;
mod sand_storm_blocks_test;
mod sand_storm_bonus_chest_test;
mod sand_storm_items_test;
mod sand_storm_jei_plugin_test;
mod sand_storm_performance_benchmark_test;
mod sand_storm_sound_events_test;
mod sand_storm_world_gen_test;
mod sand_storm_world_helper_test;
mod sand_storm_world_preset_rules;
mod sand_suction_quarry_rules;
mod sandboard_entity_rules;
mod sandstone_furnace_block_rules;
mod sandstone_workbench_block_rules;
mod sandstorm_build_command_rules;
mod sandstorm_claim_command_rules;
mod sandstorm_debug_rules;
mod sandstorm_plant_command_rules;
mod sandstorm_terraformer_command_rules;
mod sandstorm_weather_command_rules;
mod sandstorm_weather_handler_rules;
mod sandstorm_weather_payload_rules;
mod sandworm_ai;
mod sandworm_ai_rules;
mod sandworm_ai_test;
mod sandworm_entity_rules;
mod sandworm_model_test;
mod sandworm_size_scaling_rules;
mod sandworm_state;
mod scavenger_vulture_entity_rules;
mod scrap_sentinel_rules;
mod seismic_scorpion_entity_rules;
mod seismic_survival_handler_rules;
mod shelter_detection_helper_rules;
mod showcase_computer_and_blocks_rules;
mod showcase_layout_geometry_test;
mod showcase_piston_power_architecture_test;
mod showcase_quantum_cloning_test;
mod showcase_vulture_and_glider_test;
mod showcase_world_setup_rules;
mod smart_fluid_pipe_rules;
mod solid_state_accumulator_block_entity_rules;
mod solid_state_accumulator_rules;
mod sonic_blast_visual_effect_test;
mod space_suit_armor_model_rules;
mod space_suit_item_rules;
mod spaceship_landing_manager_rules;
mod spaceship_saved_data_rules;
mod spaceship_structure_generator_rules;
mod spawn_safety_rules;
mod spectral_survey_telescope_gui_rules;
mod storm_wind_turbine_rules;
mod subspace_gateway_rules;
mod subspace_warp_progression_rules;
mod suit_sync_payload_rules;
mod supercritical_heat_exchanger_block_entity_rules;
mod survival_datapad_screen_logic_rules;
mod synaptic_ecosystem_rules;
mod tactical_ordnance_traps_rules;
mod technical_specification_registry_rules;
mod thermal_generator_block_entity_rules;
mod transfer_api_compatibility_rules;
mod transponder_telemetry_rules;
mod trial_chamber_technological_integration_test;
mod vanilla_monster_suppression_handler_rules;
mod vault_door_model_rules;
mod vanilla_recipes;
mod vec3;
mod vehicle_models_rules;
mod vulture_nest_block_rules;
mod weapon_energy_and_combat_rules;
mod weapon_pose_rules;
mod worldgen_json_validation_test;
mod wpc_and_piston_early_game_rules;
mod wpt_relay_tower_rules;
mod xenobotany_integration_rules;
