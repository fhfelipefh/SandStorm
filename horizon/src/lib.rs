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
mod recipe;
mod recipes_data;
mod runtime;

use mod_api::{self, ChunkLoadEvent, Hooks, RegistrationContext, Registrar, ServerHost, ServerTickEvent};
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
