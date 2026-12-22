use crate::selftest_core::{Scenario, at, block_entity, block_name, int, placed, same};

const AT: [i32; 3] = [0, 0, 0];
const NEXT: [i32; 3] = [1, 0, 0];
const REDSTONE: &str = "minecraft:redstone";
const PRESENCE_OFFSET: usize = 180;

const BLOCK_ENTITIES: [&str; 68] = [
    "biosphere_door", "printer_3d", "nanite_fabricator", "desalination_filter", "dew_condenser",
    "thermal_generator", "basic_thermal_generator", "hand_cranked_generator", "material_deconstructor",
    "wireless_solar_receiver", "wireless_solar_receiver_tier2", "wireless_solar_receiver_tier3",
    "wireless_solar_receiver_tier4", "wireless_solar_receiver_tier5", "chemical_refinery", "sandstone_furnace",
    "sandstone_crate", "insulated_furnace", "steel_furnace", "electric_arc_furnace",
    "atmospheric_carbon_extractor", "synaptic_condenser", "xp_vacuum", "synaptic_repairer",
    "neural_overdrive_module", "hydroponic_chamber", "autonomous_sonic_turret", "wpt_relay_tower",
    "solid_state_accumulator", "smart_fluid_pipe", "grid_monitor_console", "deep_core_drill",
    "sand_suction_quarry", "kinetic_shield_generator", "auto_assembly_line", "megastructure_constructor",
    "bioreactor_vat", "molecular_modifier", "bio_regeneration_pod", "cyborg_incubator_vat",
    "cyborg_docking_station", "holo_tactical_spire", "quantum_sleeper_pod", "plasma_shield_generator",
    "kinetic_railgun", "acoustic_defense_pylon", "sonic_wall_emitter", "exclusion_beacon",
    "pressure_dome_emitter", "salt_iron_fence_emitter", "ionic_perimeter_post", "emp_net_emitter",
    "deep_core_borehole", "litho_plasma_extractor", "supercritical_heat_exchanger", "electric_fence_pylon",
    "orbital_mass_driver", "orbital_ground_station", "spectral_survey_telescope", "subspace_gateway",
    "quantum_network_controller", "quantum_disk_drive", "quantum_access_terminal", "morphing_matrix_core",
    "cryogenic_atmospheric_chiller", "amniotic_incubator", "irrigation_pump", "stellar_singularity_reactor",
];

struct Craft {
    name: &'static str,
    block: &'static str,
    inputs: &'static [(usize, &'static str, u32)],
    merge: Option<&'static str>,
    ticks: u32,
    outputs: &'static [(u32, &'static str, u32)],
    energy: Option<i64>,
}

const fn craft(
    name: &'static str,
    block: &'static str,
    inputs: &'static [(usize, &'static str, u32)],
    merge: Option<&'static str>,
    ticks: u32,
    outputs: &'static [(u32, &'static str, u32)],
    energy: Option<i64>,
) -> Craft {
    Craft { name, block, inputs, merge, ticks, outputs, energy }
}

const CRAFTS: &[Craft] = &[
    craft("printer_electric_component", "printer_3d", &[(0, "sandstorm:raw_silicon", 1), (1, "sandstorm:raw_silicon", 1), (3, REDSTONE, 4)], None, 130,
        &[(0, "", 0), (2, "sandstorm:electric_component", 1)], Some(600)),
    craft("printer_circuit_board", "printer_3d", &[(0, "sandstorm:silicon_wafer", 1), (1, "sandstorm:scrap_metal", 1), (3, REDSTONE, 4)], None, 130,
        &[(2, "sandstorm:circuit_board", 1)], Some(600)),
    craft("printer_plasma_rifle", "printer_3d", &[(0, "sandstorm:circuit_board", 1), (1, "sandstorm:nano_actuator", 1), (3, REDSTONE, 4)], None, 130,
        &[(2, "sandstorm:plasma_rifle", 1)], Some(600)),
    craft("printer_hypo_injector", "printer_3d", &[(0, "sandstorm:titanium_chitin_composite", 1), (1, "sandstorm:pressure_seal", 1), (3, REDSTONE, 4)], None, 130,
        &[(2, "sandstorm:hypo_injector", 1)], Some(600)),
    craft("printer_fiberglass_double", "printer_3d", &[(0, "minecraft:glass", 1), (1, "minecraft:glass_pane", 1), (3, REDSTONE, 4)], None, 130,
        &[(2, "sandstorm:fiberglass", 2)], Some(600)),
    craft("printer_fiberglass_single", "printer_3d", &[(0, "minecraft:glass", 1), (3, REDSTONE, 4)], None, 130,
        &[(2, "sandstorm:fiberglass", 1)], Some(600)),
    craft("printer_turbine_blade", "printer_3d", &[(0, "sandstorm:fiberglass", 1), (1, "sandstorm:nano_actuator", 1), (3, REDSTONE, 4)], None, 130,
        &[(2, "sandstorm:fiberglass_turbine_blade", 1)], Some(600)),
    craft("printer_corrugated_sheet", "printer_3d", &[(0, "sandstorm:fiberglass", 1), (1, "sandstorm:fiberglass", 1), (3, REDSTONE, 4)], None, 130,
        &[(2, "sandstorm:fiberglass_corrugated_sheet", 2)], Some(600)),
    craft("printer_copper_coil", "printer_3d", &[(0, "minecraft:copper_ingot", 1), (1, "sandstorm:scrap_metal", 1), (3, REDSTONE, 4)], None, 130,
        &[(2, "sandstorm:copper_coil", 1)], Some(600)),
    craft("printer_refuses_registry_only_recipe", "printer_3d", &[(0, "sandstorm:silicon_wafer", 1), (1, "sandstorm:electric_component", 1), (3, REDSTONE, 4)], None, 330,
        &[(0, "sandstorm:silicon_wafer", 1), (2, "", 0)], None),
    craft("nanite_nano_actuator", "nanite_fabricator", &[(0, "sandstorm:circuit_board", 1), (1, "sandstorm:sandworm_chitin", 1), (3, REDSTONE, 4)], None, 150,
        &[(2, "sandstorm:nano_actuator", 1)], Some(400)),
    craft("nanite_titanium_composite", "nanite_fabricator", &[(0, "sandstorm:sandworm_chitin", 1), (1, "sandstorm:scrap_metal", 1), (3, REDSTONE, 4)], None, 150,
        &[(2, "sandstorm:titanium_chitin_composite", 1)], Some(400)),
    craft("nanite_vibro_crysknife", "nanite_fabricator", &[(0, "sandstorm:sandworm_tooth", 1), (1, "sandstorm:nano_actuator", 1), (3, REDSTONE, 4)], None, 150,
        &[(2, "sandstorm:vibro_crysknife", 1)], Some(400)),
    craft("deconstructor_cut_sandstone", "material_deconstructor", &[(0, "minecraft:cut_sandstone", 1), (2, REDSTONE, 4)], None, 80,
        &[(0, "", 0), (1, "minecraft:sandstone", 1)], Some(600)),
    craft("deconstructor_quartz_block", "material_deconstructor", &[(0, "minecraft:quartz_block", 1), (2, REDSTONE, 4)], None, 80,
        &[(1, "minecraft:quartz", 4)], Some(600)),
    craft("deconstructor_salt_bricks", "material_deconstructor", &[(0, "sandstorm:salt_bricks", 1), (2, REDSTONE, 4)], None, 80,
        &[(1, "sandstorm:mineral_salt", 4)], Some(600)),
    craft("deconstructor_cut_copper", "material_deconstructor", &[(0, "minecraft:cut_copper", 1), (2, REDSTONE, 4)], None, 80,
        &[(1, "minecraft:copper_ingot", 1)], Some(600)),
    craft("refinery_propellant", "chemical_refinery", &[(0, "sandstorm:mineral_salt", 1), (1, "sandstorm:potable_water_bottle", 1), (2, "sandstorm:empty_cartridge", 1), (3, REDSTONE, 4)], None, 130,
        &[(0, "", 0), (1, "", 0), (2, "", 0), (4, "sandstorm:propellant_cartridge", 1)], Some(600)),
    craft("hydroponic_wheat", "hydroponic_chamber", &[(0, "minecraft:wheat_seeds", 1), (1, "sandstorm:potable_water_bottle", 1), (2, "sandstorm:mineral_salt", 1)], Some("{energy:5000}"), 150,
        &[(3, "minecraft:wheat", 2), (4, "minecraft:glass_bottle", 1)], Some(3800)),
    craft("hydroponic_carrot", "hydroponic_chamber", &[(0, "minecraft:carrot", 1), (1, "sandstorm:potable_water_bottle", 1), (2, "sandstorm:mineral_salt", 1)], Some("{energy:5000}"), 150,
        &[(3, "minecraft:carrot", 3)], Some(3800)),
    craft("desalination_no_cartridge", "desalination_filter", &[(0, "sandstorm:brackish_water_bottle", 1), (3, REDSTONE, 4)], None, 110,
        &[(0, "", 0), (1, "sandstorm:potable_water_bottle", 1), (2, "sandstorm:mineral_salt", 2)], Some(800)),
    craft("desalination_with_cartridge_double_speed", "desalination_filter", &[(0, "sandstorm:brackish_water_bottle", 1), (3, REDSTONE, 4), (4, "sandstorm:filter_cartridge", 1)], None, 70,
        &[(1, "sandstorm:potable_water_bottle", 1), (2, "sandstorm:mineral_salt", 2)], Some(1200)),
    craft("arc_furnace_iron", "electric_arc_furnace", &[(0, "minecraft:raw_iron", 1), (2, REDSTONE, 4)], None, 110,
        &[(0, "", 0), (1, "minecraft:iron_ingot", 1)], Some(640)),
    craft("assembly_line_circuit_board", "auto_assembly_line", &[(0, "sandstorm:scrap_metal", 1), (2, REDSTONE, 4)], None, 90,
        &[(0, "", 0), (1, "sandstorm:circuit_board", 1)], Some(1000)),
    craft("bioreactor_trehalose", "bioreactor_vat", &[(0, "sandstorm:mineral_salt", 1), (1, "sandstorm:potable_water_bottle", 1), (2, REDSTONE, 4)], None, 150,
        &[(1, "minecraft:glass_bottle", 1), (3, "sandstorm:trehalose_sugar", 1)], Some(400)),
    craft("carbon_extractor_coal", "atmospheric_carbon_extractor", &[], Some("{energy:10000,progress:1180}"), 40,
        &[(1, "minecraft:coal", 1)], Some(9200)),
    craft("molecular_modifier_vibro_module", "molecular_modifier", &[(0, "minecraft:diamond_sword", 1), (1, "sandstorm:vibro_resonator_module", 1)], Some("{energy:1000}"), 80,
        &[(0, "", 0), (1, "", 0), (6, "minecraft:diamond_sword", 1)], Some(500)),
    craft("sandstone_furnace_smelts", "sandstone_furnace", &[(0, "minecraft:raw_iron", 1), (1, "minecraft:coal", 1)], None, 420,
        &[(2, "minecraft:iron_ingot", 1)], None),
    craft("insulated_furnace_smelts", "insulated_furnace", &[(0, "minecraft:raw_iron", 1), (1, "minecraft:coal", 1)], None, 420,
        &[(2, "minecraft:iron_ingot", 1)], None),
    craft("steel_furnace_smelts", "steel_furnace", &[(0, "minecraft:raw_iron", 1), (1, "minecraft:coal", 1)], None, 420,
        &[(2, "minecraft:iron_ingot", 1)], None),
];

fn crafting(index: usize, spec: &Craft) -> Scenario {
    let mut scenario = placed(index, spec.name);
    scenario.set(AT, &format!("sandstorm:{}", spec.block));
    if let Some(merge) = spec.merge {
        scenario.merge(AT, merge);
    }
    for (slot, item, count) in spec.inputs {
        scenario.load(AT, *slot, item, *count);
    }
    scenario.wait(spec.ticks);
    for (slot, item, count) in spec.outputs {
        scenario.expect_item(AT, *slot, item, *count);
    }
    if let Some(energy) = spec.energy {
        scenario.expect_int(AT, "energy", energy);
    }
    scenario
}

fn smoke(index: usize, block: &str) -> Scenario {
    let mut scenario = placed(index, format!("block_entity_{block}"));
    let id = format!("sandstorm:{block}");
    scenario.set(AT, &id).wait(60).expect_block(AT, &id);
    let pos = scenario.at;
    scenario.check(move |host| {
        let got = if block_entity(host, pos).is_some() { "present" } else { "none" };
        same(&format!("block entity of {}", block_name(host, pos)), "present".to_owned(), got.to_owned())
    });
    scenario
}

fn transfer() -> Vec<Scenario> {
    let mut all = Vec::new();

    let mut s = placed(0, "transfer_accumulator_to_machine");
    s.set(AT, "sandstorm:solid_state_accumulator").merge(AT, "{mode:1,storedEnergy:3000}")
        .set(NEXT, "sandstorm:printer_3d").wait(30)
        .expect_int(NEXT, "energy", 3000).expect_int(AT, "storedEnergy", 0);
    all.push(s);

    let mut s = placed(1, "transfer_machine_drain_is_500_per_tick");
    s.set(AT, "sandstorm:solid_state_accumulator").merge(AT, "{mode:1,storedEnergy:100000}")
        .set(NEXT, "sandstorm:printer_3d").wait(40)
        .expect_int(NEXT, "energy", 10000).expect_int(AT, "storedEnergy", 90000);
    all.push(s);

    let mut s = placed(2, "accumulator_discharge_mode_drains_50");
    s.set(AT, "sandstorm:solid_state_accumulator").merge(AT, "{mode:2,storedEnergy:100000}").wait(5)
        .expect_delta(AT, "storedEnergy", 20, -1000);
    all.push(s);

    let mut s = placed(3, "accumulator_absorbs_redstone_block");
    s.set(AT, "sandstorm:solid_state_accumulator").merge(AT, "{mode:1}").load(AT, 0, "minecraft:redstone_block", 2)
        .wait(20).expect_int(AT, "storedEnergy", 7200).expect_item(AT, 0, "", 0);
    all.push(s);

    let mut s = placed(4, "transfer_hand_crank_pushes_to_machine");
    s.set(AT, "sandstorm:hand_cranked_generator").set(NEXT, "sandstorm:printer_3d")
        .merge(AT, "{energy:400,active_ticks:40}").wait(15)
        .expect_int(AT, "energy", 0);
    let machine = s.pos(1, 0, 0);
    s.check(move |host| {
        let got = int(host, machine, "energy").unwrap_or(-1);
        same("machine received at least the crank buffer", "true".to_owned(), if got >= 400 { "true".to_owned() } else { got.to_string() })
    });
    all.push(s);

    all
}

fn generators() -> Vec<Scenario> {
    let mut all = Vec::new();

    let mut s = placed(0, "thermal_generator_lava_60_per_tick");
    s.set(AT, "sandstorm:thermal_generator").load(AT, 0, "minecraft:lava_bucket", 1).wait(10)
        .expect_item(AT, 0, "", 0).expect_item(AT, 1, "minecraft:bucket", 1).expect_int(AT, "lava_amount", 0)
        .expect_delta(AT, "energy", 20, 1200);
    all.push(s);

    let mut s = placed(1, "basic_thermal_generator_burns_coal_but_java_max_receive_is_zero");
    s.set(AT, "sandstorm:basic_thermal_generator").load(AT, 0, "minecraft:coal", 1).wait(10)
        .expect_item(AT, 0, "", 0).expect_delta(AT, "energy", 20, 0).expect_delta(AT, "burn_time", 20, -20);
    all.push(s);

    let mut s = placed(2, "storm_wind_turbine_java_max_receive_is_zero");
    s.set(AT, "sandstorm:storm_wind_turbine").wait(10).expect_delta(AT, "energy", 20, 0).expect_int(AT, "generation_rate", 30);
    all.push(s);

    let mut s = placed(3, "heat_exchanger_base_2500_per_tick");
    s.set(AT, "sandstorm:supercritical_heat_exchanger").load(AT, 0, "minecraft:water_bucket", 1).wait(10)
        .expect_item(AT, 1, "minecraft:bucket", 1).expect_delta(AT, "energy", 10, 25000)
        .expect_delta(AT, "water_amount", 10, -50);
    all.push(s);

    let mut s = placed(4, "heat_exchanger_lithium_core_10000_per_tick");
    s.set(AT, "sandstorm:supercritical_heat_exchanger")
        .load(AT, 2, "sandstorm:superheated_lithium_capsule", 1).load(AT, 0, "minecraft:water_bucket", 1).wait(10)
        .expect_delta(AT, "energy", 10, 100_000);
    all.push(s);

    let mut s = placed(5, "borehole_drills_250_per_tick");
    s.set(AT, "sandstorm:deep_core_borehole").merge(AT, "{energy:100000}")
        .load(AT, 0, "sandstorm:geothermal_core_drill_bit", 1).wait(5).expect_delta(AT, "energy", 20, -5000)
        .wait(100);
    let pos = s.at;
    s.check(move |host| {
        let got = crate::selftest_core::item(host, pos, 3);
        same("borehole first output", "a mineral".to_owned(), if got == "empty" { got } else { "a mineral".to_owned() })
    });
    all.push(s);

    let mut s = placed(6, "litho_extractor_cycle");
    s.set(AT, "sandstorm:litho_plasma_extractor").merge(AT, "{energy:100000}")
        .load(AT, 0, "sandstorm:raw_lithium_salts", 2).load(AT, 1, "sandstorm:empty_cartridge", 1).wait(150)
        .expect_item(AT, 3, "sandstorm:superheated_lithium_capsule", 1).expect_int(AT, "energy", 82000);
    all.push(s);

    all
}

fn broadcasters() -> Vec<Vec<Scenario>> {
    let mut reactor = placed(0, "stellar_reactor_nether_star_25000_per_tick");
    reactor.set(AT, "sandstorm:stellar_singularity_reactor").load(AT, 0, "minecraft:nether_star", 1).wait(10)
        .expect_item(AT, 0, "", 0).expect_delta(AT, "energy", 20, 500_000);

    let mut solar = placed(0, "solar_receiver_powers_accumulator_and_machine");
    let accumulator = [3, 0, 0];
    let machine = [6, 0, 0];
    solar.set(AT, "sandstorm:wireless_solar_receiver").set(accumulator, "sandstorm:solid_state_accumulator")
        .merge(accumulator, "{mode:1}").set(machine, "sandstorm:printer_3d").wait(60);
    let (receiver, store, printer) = (solar.at, solar.pos(3, 0, 0), solar.pos(6, 0, 0));
    for (label, pos, key) in [("receiver", receiver, "energy"), ("accumulator", store, "storedEnergy"), ("machine", printer, "energy")] {
        solar.check(move |host| {
            let got = int(host, pos, key).unwrap_or(0);
            same(&format!("{label} at {} has charge", at(pos)), "true".to_owned(), (got > 0).to_string())
        });
    }

    let mut relay = placed(0, "relay_tower_activates_near_receiver");
    let tower = [8, 0, 0];
    relay.set(AT, "sandstorm:wireless_solar_receiver").set(tower, "sandstorm:wpt_relay_tower").wait(60)
        .expect_prop(tower, "active", "true");

    vec![vec![reactor], vec![solar], vec![relay]]
}

pub fn batches() -> Vec<Vec<Scenario>> {
    let presence = BLOCK_ENTITIES.iter().enumerate().map(|(index, block)| smoke(index + PRESENCE_OFFSET, block)).collect();
    let processors = CRAFTS.iter().enumerate().map(|(index, spec)| crafting(index, spec)).collect();
    let mut all = vec![presence, processors, transfer(), generators()];
    all.extend(broadcasters());
    all
}
