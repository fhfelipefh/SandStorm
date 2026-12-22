use crate::event_world::{self, block_id, offset, set_block};
use crate::proc_common::{key_of, write_int, write_tank};
use mod_api::{Compound, HostTransaction, ItemStack, LevelRef, PlayerRef, ServerHost, SpawnReason};

pub const AIR: &str = "minecraft:air";
const BIOSPHERE_FRONT_Z: i32 = 179;
const DOME: i32 = 24;

pub const FACILITIES: [&str; 27] = [
    "cyborg_outpost",
    "medbay_clinic",
    "bioreactor_lab",
    "molecular_workshop",
    "spike_fortress",
    "power_station",
    "megastructure_site",
    "hydroponics_dome",
    "deep_drill_station",
    "defense_perimeter",
    "refinery_complex",
    "terraformer_dome",
    "maglev_station",
    "starter_base",
    "ancient_ruin_site",
    "clone_facility",
    "plasma_defense_complex",
    "geothermal_well",
    "orbital_array",
    "colossal_castle",
    "computer",
    "biospheres_all",
    "vault",
    "carbon_foundry",
    "carbon",
    "extractor",
    "furnace",
];

#[derive(Clone, Debug, PartialEq)]
pub enum Op {
    Block([i32; 3], String),
    Flora([i32; 3], &'static str),
    Int([i32; 3], &'static str, i32),
    Water([i32; 3], i32),
    Item([i32; 3], u32, &'static str, u32),
    Disk([i32; 3], u32, &'static str, &'static [(&'static str, i64)]),
    Terraformer([i32; 3], &'static str),
    Pod([i32; 3], bool),
    Mob(&'static str, [f64; 3]),
    Cyborg(&'static str, [f64; 3]),
    Sign([f64; 3], &'static str),
}

#[derive(Default)]
pub struct Plan(pub Vec<Op>);

impl Plan {
    fn set(&mut self, at: [i32; 3], block: impl Into<String>) {
        self.0.push(Op::Block(at, block.into()));
    }

    fn pad(&mut self, half: i32, height: i32, block: &str) {
        for x in -half..=half {
            for z in -half..=half {
                self.set([x, 0, z], block);
                for y in 1..=height {
                    self.set([x, y, z], AIR);
                }
            }
        }
    }

    fn row(&mut self, placed: &[([i32; 3], &str)]) {
        for (at, block) in placed {
            let name = if block.contains(':') {
                (*block).to_owned()
            } else {
                format!("sandstorm:{block}")
            };
            self.set(*at, name);
        }
    }

    fn int(&mut self, at: [i32; 3], key: &'static str, value: i32) {
        self.0.push(Op::Int(at, key, value));
    }

    fn items(&mut self, at: [i32; 3], items: &[(&'static str, u32)]) {
        for (slot, (id, count)) in items.iter().enumerate() {
            self.0.push(Op::Item(at, slot as u32, id, *count));
        }
    }

    fn item(&mut self, at: [i32; 3], slot: u32, id: &'static str, count: u32) {
        self.0.push(Op::Item(at, slot, id, count));
    }

    fn accumulator(&mut self, at: [i32; 3]) {
        self.set(at, "sandstorm:solid_state_accumulator");
        self.int(at, "storedEnergy", 500_000);
    }

    fn powered(&mut self, at: [i32; 3], solar: [i32; 3]) {
        self.accumulator(at);
        self.row(&[(solar, "wireless_solar_receiver_tier2")]);
    }

    fn sign(&mut self, at: [i32; 3], lift: f64, text: &'static str) {
        let at = [f64::from(at[0]) + 0.5, f64::from(at[1]) + lift, f64::from(at[2]) + 0.5];
        self.0.push(Op::Sign(at, text));
    }

    fn clear(&mut self, half_x: i32, low_z: i32, high_z: i32, height: i32) {
        for x in -half_x..=half_x {
            for z in low_z..=high_z {
                for y in 1..=height {
                    self.set([x, y, z], AIR);
                }
            }
        }
    }
}

fn mob_at(at: [i32; 3]) -> [f64; 3] {
    [f64::from(at[0]) + 0.5, f64::from(at[1]), f64::from(at[2]) + 0.5]
}

fn cyborg_outpost(p: &mut Plan) {
    p.pad(3, 4, "minecraft:smooth_sandstone");
    p.row(&[
        ([0, 1, 0], "holo_tactical_spire[active=true]"),
        ([2, 1, 0], "cyborg_docking_station"),
        ([-2, 1, 0], "cyborg_docking_station"),
        ([0, 1, 2], "wireless_solar_receiver_tier2"),
        ([0, 1, -2], "solid_state_accumulator"),
    ]);
    p.int([0, 1, 0], "activeTacticalOrder", 1);
    for (id, at) in [
        ("sandstorm:cyborg_excavator", [1, 1, 1]),
        ("sandstorm:cyborg_builder", [-1, 1, 1]),
        ("sandstorm:cyborg_harvester", [1, 1, -1]),
    ] {
        p.0.push(Op::Cyborg(id, mob_at(at)));
    }
}

fn small_sites(name: &str, p: &mut Plan) -> Option<&'static str> {
    Some(match name {
        "medbay_clinic" => {
            p.pad(2, 3, "minecraft:cut_sandstone");
            p.row(&[
                ([0, 1, 0], "bio_regeneration_pod"),
                ([1, 1, 1], "cyborg_incubator_vat"),
                ([-1, 1, -1], "wpt_relay_tower"),
                ([1, 1, -1], "wireless_solar_receiver_tier2"),
            ]);
            "Clínica Médica Bio-Regenerativa montada com sucesso!"
        }
        "bioreactor_lab" => {
            p.pad(3, 3, "sandstorm:salinized_sand");
            p.row(&[
                ([0, 1, 0], "wpt_relay_tower"),
                ([2, 1, 0], "bioreactor_vat"),
                ([-2, 1, 0], "bioreactor_vat"),
                ([1, 1, 1], "radiotrophic_mycelium"),
                ([-1, 1, 1], "chitinolytic_fungus"),
                ([1, 1, -1], "halophyte_succulent"),
                ([-1, 1, -1], "dune_ephedra"),
            ]);
            "Laboratório de Biorreatores e Cultivo Extremófilo montado com sucesso!"
        }
        "molecular_workshop" => {
            p.pad(2, 3, "minecraft:smooth_stone");
            p.row(&[
                ([0, 1, 0], "molecular_modifier"),
                ([1, 1, 1], "printer_3d"),
                ([-1, 1, 1], "nanite_fabricator"),
                ([0, 1, -1], "solid_state_accumulator"),
                ([-1, 1, -1], "wireless_solar_receiver_tier2"),
            ]);
            "Oficina de Engenharia Molecular e Manufatura 3D montada com sucesso!"
        }
        "spike_fortress" => {
            p.pad(3, 3, "minecraft:smooth_sandstone");
            for x in -3..=3 {
                p.row(&[([x, 1, -3], "titanium_spike_wall"), ([x, 1, 3], "electrified_spike_barrier")]);
            }
            for z in -2..=2 {
                p.row(&[([-3, 1, z], "corrosive_chitin_spike_wall"), ([3, 1, z], "retractable_spike_wall")]);
            }
            p.row(&[
                ([0, 1, 3], "crushing_spike_gate"),
                ([0, 1, 0], "autonomous_sonic_turret"),
                ([1, 1, 0], "kinetic_floor_spikes"),
                ([-1, 1, 0], "kinetic_floor_spikes"),
            ]);
            "Fortaleza Perimétrica de Espinhos e Torreta Sônica montada com sucesso!"
        }
        "power_station" => {
            p.pad(2, 4, "minecraft:cut_sandstone");
            p.row(&[
                ([0, 1, 0], "wpt_relay_tower"),
                ([1, 1, 0], "solid_state_accumulator"),
                ([-1, 1, 0], "solid_state_accumulator"),
                ([0, 1, 1], "wireless_solar_receiver_tier2"),
                ([0, 1, -1], "grid_monitor_console"),
            ]);
            "Estação Elétrica WPT de Alta Tensão montada com sucesso!"
        }
        "megastructure_site" => {
            p.pad(3, 4, "minecraft:smooth_sandstone");
            p.row(&[
                ([0, 1, 0], "megastructure_constructor"),
                ([2, 1, 0], "wireless_solar_receiver_tier2"),
                ([-2, 1, 0], "solid_state_accumulator"),
            ]);
            p.0.push(Op::Mob("sandstorm:builder_drone", [3.0, 3.0, 3.0]));
            p.0.push(Op::Mob("sandstorm:builder_drone", [-2.0, 3.0, -2.0]));
            "Canteiro de Manufatura de Megaestruturas montado com sucesso!"
        }
        "hydroponics_dome" => {
            p.pad(2, 3, "sandstorm:xeno_grass_block");
            p.row(&[
                ([0, 1, 0], "hydroponic_chamber"),
                ([1, 1, 1], "heavy_sap_cactus"),
                ([-1, 1, -1], "halophyte_plant"),
                ([1, 1, -1], "wireless_solar_receiver"),
            ]);
            "Estufa Hidropônica Xeno-Adaptada montada com sucesso!"
        }
        "deep_drill_station" => {
            p.pad(2, 4, "minecraft:deepslate_bricks");
            p.row(&[
                ([0, 1, 0], "deep_core_drill"),
                ([1, 1, 0], "smart_fluid_pipe"),
                ([-1, 1, 0], "solid_state_accumulator"),
                ([0, 1, 1], "wireless_solar_receiver_tier2"),
            ]);
            "Estação de Perfuratriz de Poço Profundo montada com sucesso!"
        }
        "defense_perimeter" => {
            p.pad(3, 3, "minecraft:polished_andesite");
            p.row(&[
                ([0, 1, 0], "kinetic_shield_generator"),
                ([2, 1, 0], "autonomous_sonic_turret"),
                ([-2, 1, 0], "autonomous_sonic_turret"),
                ([0, 1, 2], "thumper"),
                ([0, 1, -2], "electrified_spike_barrier"),
            ]);
            "Perímetro de Defesa com Escudo Cinético e Torretas montado com sucesso!"
        }
        "refinery_complex" => {
            p.pad(2, 4, "minecraft:cut_sandstone");
            p.row(&[
                ([0, 1, 0], "chemical_refinery"),
                ([1, 1, 0], "dew_condenser"),
                ([-1, 1, 0], "smart_fluid_pipe"),
                ([0, 1, 1], "solid_state_accumulator"),
                ([0, 1, -1], "wireless_solar_receiver_tier2"),
            ]);
            "Complexo de Refinaria Química e Dutos de Fluidos montado com sucesso!"
        }
        "terraformer_dome" => {
            p.pad(3, 4, "sandstorm:xeno_grass_block");
            p.row(&[
                ([0, 1, 0], "atmospheric_terraformer"),
                ([1, 1, 0], "halophyte_plant"),
                ([-1, 1, 0], "heavy_sap_cactus"),
                ([0, 1, 1], "wireless_solar_receiver_tier2"),
                ([0, 1, -1], "fulgurite_glass"),
            ]);
            "Cúpula Ecológica de Terraformação Atmosférica montada com sucesso!"
        }
        "maglev_station" => {
            for x in -4..=4 {
                for z in -1..=1 {
                    p.set([x, 0, z], "minecraft:smooth_stone");
                    p.set([x, 1, z], AIR);
                    p.set([x, 2, z], AIR);
                }
            }
            for x in -4..=4 {
                p.row(&[([x, 1, 0], "sand_maglev_rail")]);
            }
            p.row(&[
                ([0, 1, 1], "auto_assembly_line"),
                ([0, 1, -1], "habitat_dome"),
                ([2, 1, 1], "wireless_solar_receiver_tier2"),
            ]);
            "Estação Maglev com Domo e Linha de Montagem montada com sucesso!"
        }
        "starter_base" => {
            p.pad(2, 3, "minecraft:sandstone");
            p.row(&[
                ([0, 1, 0], "sandstone_workbench"),
                ([1, 1, 0], "sandstone_furnace"),
                ([-1, 1, 0], "desalination_filter"),
                ([0, 1, 1], "dew_condenser"),
            ]);
            "Base Inicial de Sobrevivência em Arenito montada com sucesso!"
        }
        "ancient_ruin_site" => {
            p.pad(2, 3, "minecraft:red_sandstone");
            p.row(&[
                ([0, 1, 0], "ancient_data_core"),
                ([1, 1, 1], "buried_tech_ruins"),
                ([-1, 1, -1], "buried_tech_ruins"),
                ([1, 1, -1], "minecraft:chiseled_sandstone"),
                ([-1, 1, 1], "minecraft:chiseled_sandstone"),
            ]);
            "Sítio Arqueológico com Ruínas Tecnológicas e Núcleo montado com sucesso!"
        }
        _ => return None,
    })
}

fn clone_facility(p: &mut Plan) {
    p.pad(3, 4, "minecraft:smooth_basalt");
    for (x, ready) in [(-1, true), (1, false)] {
        p.row(&[([x, 1, 0], "quantum_sleeper_pod")]);
        p.0.push(Op::Pod([x, 1, 0], ready));
    }
    p.row(&[
        ([0, 1, 2], "wpt_relay_tower"),
        ([0, 1, -2], "solid_state_accumulator"),
        ([-2, 1, 2], "bioreactor_vat"),
        ([2, 1, 2], "holo_tactical_spire"),
    ]);
}

fn plasma_complex(p: &mut Plan) {
    p.pad(4, 4, "minecraft:polished_deepslate");
    p.row(&[([0, 1, 0], "plasma_shield_generator[lit=true]")]);
    p.int([0, 1, 0], "storedEnergy", 500_000);
    p.int([0, 1, 0], "shieldActive", 1);
    p.int([0, 1, 0], "shieldRadius", 48);
    for x in [3, -3] {
        p.row(&[([x, 1, 0], "kinetic_railgun[lit=true]")]);
        p.int([x, 1, 0], "energy", 100_000);
        p.item([x, 1, 0], 0, "sandstorm:kinetic_slug", 32);
    }
    for at in [[3, 1, 3], [-3, 1, 3], [3, 1, -3], [-3, 1, -3]] {
        p.row(&[(at, "acoustic_defense_pylon[lit=true]")]);
        p.int(at, "storedEnergy", 50_000);
    }
    p.row(&[([0, 1, 3], "wireless_solar_receiver_tier2"), ([0, 1, -3], "solid_state_accumulator")]);
}

fn geothermal_well(p: &mut Plan) {
    p.pad(3, 4, "minecraft:polished_blackstone_bricks");
    p.row(&[([0, 1, 0], "deep_core_borehole[lit=true]")]);
    p.item([0, 1, 0], 0, "sandstorm:geothermal_core_drill_bit", 1);
    p.item([0, 1, 0], 1, "minecraft:water_bucket", 1);
    p.row(&[([2, 1, 0], "litho_plasma_extractor[lit=true]")]);
    p.item([2, 1, 0], 0, "sandstorm:raw_lithium_salts", 16);
    p.item([2, 1, 0], 1, "sandstorm:bio_coolant_canister", 4);
    p.row(&[([-2, 1, 0], "supercritical_heat_exchanger[lit=true]")]);
    p.item([-2, 1, 0], 0, "minecraft:water_bucket", 1);
    p.item([-2, 1, 0], 2, "sandstorm:thermal_radiator_fin", 2);
    p.row(&[
        ([0, 1, 2], "wpt_relay_tower"),
        ([0, 1, -2], "solid_state_accumulator"),
        ([1, 1, 0], "smart_fluid_pipe"),
        ([-1, 1, 0], "smart_fluid_pipe"),
    ]);
}

fn orbital_array(p: &mut Plan) {
    p.pad(3, 4, "minecraft:polished_andesite");
    p.row(&[
        ([-2, 1, 0], "orbital_mass_driver[lit=true]"),
        ([0, 1, 0], "orbital_ground_station[active=true]"),
        ([2, 1, 0], "spectral_survey_telescope[active=true]"),
        ([0, 1, 2], "wireless_solar_receiver_tier2"),
        ([0, 1, -2], "solid_state_accumulator"),
    ]);
    p.item([-2, 1, 0], 0, "sandstorm:weather_recon_satellite", 1);
}

const DISKS: [(&str, &[(&str, i64)]); 8] = [
    (
        "sandstorm:quantum_storage_cartridge_64k",
        &[
            ("sandstorm:titanium_chitin_composite", 1000),
            ("sandstorm:piezo_quartz_shard", 2000),
            ("sandstorm:superconductor_toroid", 500),
            ("sandstorm:quantum_processor", 250),
            ("sandstorm:bio_neural_core", 128),
            ("sandstorm:mantle_alloy_ingot", 500),
        ],
    ),
    (
        "sandstorm:quantum_storage_cartridge_64k",
        &[
            ("sandstorm:raw_lithium_salts", 2500),
            ("sandstorm:raw_silicon", 2000),
            ("sandstorm:silicon_wafer", 1000),
            ("sandstorm:circuit_board", 500),
            ("sandstorm:nano_actuator", 500),
            ("sandstorm:scrap_metal", 3000),
        ],
    ),
    (
        "sandstorm:quantum_storage_cartridge_16k",
        &[
            ("sandstorm:bio_coolant_canister", 256),
            ("sandstorm:sandworm_chitin", 500),
            ("sandstorm:sandworm_tooth", 128),
            ("sandstorm:potable_water_bottle", 250),
        ],
    ),
    (
        "sandstorm:quantum_storage_cartridge_16k",
        &[
            ("sandstorm:kinetic_slug", 1000),
            ("sandstorm:propellant_cartridge", 200),
            ("sandstorm:piezo_resonator", 100),
            ("sandstorm:adrenal_stim", 64),
            ("sandstorm:biofoam_cartridge", 64),
        ],
    ),
    ("sandstorm:quantum_storage_cartridge_4k", &[]),
    ("sandstorm:quantum_storage_cartridge_1k", &[]),
    ("sandstorm:quantum_storage_cartridge_dimensional", &[]),
    (
        "sandstorm:quantum_storage_cartridge_dimensional",
        &[
            ("sandstorm:survival_datapad", 1),
            ("sandstorm:anomaly_radar", 1),
            ("sandstorm:weather_recon_satellite", 4),
            ("sandstorm:orbital_solar_reflector_satellite", 4),
            ("sandstorm:sar_geological_satellite", 4),
            ("sandstorm:orbital_kinetic_lance_satellite", 4),
        ],
    ),
];

fn computer(p: &mut Plan) {
    p.clear(7, -7, 7, 6);
    for x in -7i32..=7 {
        for z in -7i32..=7 {
            let edge = x.abs() == 7 || z.abs() == 7;
            let corner = x.abs() == 7 && z.abs() == 7;
            let block = if corner { "ochre_froglight" } else if edge { "cut_sandstone" } else { "smooth_stone" };
            p.set([x, 0, z], format!("minecraft:{block}"));
            if edge && !corner && !(x == -7 && z.abs() <= 2) {
                p.row(&[([x, 1, z], "fulgurite_glass")]);
            }
        }
    }
    p.row(&[
        ([-1, 1, -1], "quantum_network_cable"),
        ([0, 1, -1], "quantum_network_cable"),
        ([1, 1, -1], "quantum_network_cable"),
    ]);
    p.powered([-3, 1, 0], [-3, 1, -1]);
    p.row(&[
        ([-1, 1, 0], "quantum_network_controller[active=true]"),
        ([0, 1, 0], "quantum_disk_drive[facing=south]"),
        ([1, 1, 0], "quantum_access_terminal[facing=south]"),
        ([3, 1, 0], "minecraft:chest"),
    ]);
    for (slot, (cartridge, stored)) in DISKS.iter().enumerate() {
        p.0.push(Op::Disk([0, 1, 0], slot as u32, cartridge, stored));
    }
    p.items(
        [3, 1, 0],
        &[
            ("sandstorm:quantum_storage_cartridge_1k", 4),
            ("sandstorm:quantum_storage_cartridge_4k", 4),
            ("sandstorm:quantum_storage_cartridge_16k", 2),
            ("sandstorm:quantum_storage_cartridge_64k", 2),
            ("sandstorm:quantum_storage_cartridge_dimensional", 1),
            ("sandstorm:storage_housing", 8),
            ("sandstorm:quantum_network_cable", 32),
            ("sandstorm:quantum_access_terminal", 2),
            ("sandstorm:quantum_disk_drive", 2),
        ],
    );
    p.sign([0, 0, 0], 3.2, "§b§l[Computador Quântico SandStorm]");
    p.sign([0, 0, 0], 2.85, "§aOnline | 100.000 J | Rede WPT Ativa");
    p.sign([0, 0, 0], 2.5, "§e8/8 Discos Carregados | Clique no Terminal!");
}

fn carbon(p: &mut Plan) {
    p.clear(12, -12, 12, 7);
    for x in -12i32..=12 {
        for z in -12i32..=12 {
            let edge = x.abs() == 12 || z.abs() == 12;
            let corner = x.abs() == 12 && z.abs() == 12;
            let block = if corner { "ochre_froglight" } else if edge { "cut_sandstone" } else { "smooth_stone" };
            p.set([x, 0, z], format!("minecraft:{block}"));
            if edge && !corner && !(x.abs() == 12 && z.abs() <= 2) {
                p.row(&[([x, 1, z], "fulgurite_glass")]);
            }
        }
    }
    p.row(&[([-7, 1, -6], "electric_arc_furnace[facing=south,lit=true]")]);
    p.int([-7, 1, -6], "energy", 10_000);
    p.items([-7, 1, -6], &[("sandstorm:raw_silicon", 32), ("sandstorm:silicon_wafer", 8)]);
    p.powered([-8, 1, -6], [-8, 2, -6]);
    p.sign([-7, 0, -6], 3.2, "§6§l[Fornalha a Arco Elétrico]");
    p.sign([-7, 0, -6], 2.85, "§eIndução Térmica | 40 J/t | Rede WPT");
    p.sign([-7, 0, -6], 2.5, "§aFundição de Silício Puro & Wafers");

    let north = "atmospheric_carbon_extractor[facing=north,lit=true]";
    let south = "atmospheric_carbon_extractor[facing=south,lit=true]";
    p.row(&[([-7, 1, 6], north)]);
    p.int([-7, 1, 6], "energy", 10_000);
    p.item([-7, 1, 6], 1, "minecraft:coal", 16);
    p.powered([-8, 1, 6], [-8, 2, 6]);
    p.sign([-7, 0, 6], 3.2, "§b§l[Captura de Carbono Atmosférico]");
    p.sign([-7, 0, 6], 2.85, "§7Modo Carvão Sólido | 20 J/t");
    p.sign([-7, 0, 6], 2.5, "§aExtrai CO2 Livre da Atmosfera");

    p.row(&[([7, 1, 6], north)]);
    p.int([7, 1, 6], "energy", 10_000);
    p.item([7, 1, 6], 0, "minecraft:diamond", 1);
    p.item([7, 1, 6], 1, "minecraft:diamond", 4);
    p.powered([8, 1, 6], [8, 2, 6]);
    p.sign([7, 0, 6], 3.2, "§d§l[Síntese CVD de Diamantes]");
    p.sign([7, 0, 6], 2.85, "§bFeixe de Plasma | Semente Natural");
    p.sign([7, 0, 6], 2.5, "§eCrescimento Cristalográfico Carbonífero");

    p.row(&[([8, 0, -6], "minecraft:netherrack"), ([8, 1, -6], "minecraft:fire")]);
    p.row(&[([7, 1, -6], south)]);
    p.int([7, 1, -6], "energy", 10_000);
    p.item([7, 1, -6], 1, "minecraft:coal", 32);
    p.powered([7, 1, -7], [7, 2, -7]);
    p.sign([7, 0, -6], 3.2, "§c§l[Arrasto Térmico de Combustão]");
    p.sign([7, 0, -6], 2.85, "§6Fogo Adjacente: Velocidade +200%");
    p.sign([7, 0, -6], 2.5, "§aConvecção de CO2 Hiper-Eficiente");

    p.row(&[([0, 1, -8], "sandstone_furnace")]);
    p.items([0, 1, -8], &[("minecraft:sand", 32), ("minecraft:coal", 16)]);
    p.sign([0, 0, -8], 3.0, "§e§l[Fornalha Solar de Arenito]");
    p.sign([0, 0, -8], 2.65, "§7Fornalha Primária do Deserto");

    p.row(&[([0, 1, 8], "sandstone_crate")]);
    p.items(
        [0, 1, 8],
        &[
            ("sandstorm:raw_silicon", 64),
            ("sandstorm:silicon_wafer", 64),
            ("minecraft:coal", 64),
            ("minecraft:diamond", 16),
            ("sandstorm:synaptic_cartridge", 4),
            ("sandstorm:signal_tracker", 1),
            ("sandstorm:molecular_cargo_capsule", 4),
        ],
    );
    p.sign([0, 0, 8], 3.0, "§6§l[Caixote de Arenito 3D]");
    p.sign([0, 0, 8], 2.65, "§7Armazenamento com Tampa 3D Animada");

    p.row(&[([-2, 1, 0], "minecraft:chest")]);
    p.items(
        [-2, 1, 0],
        &[
            ("sandstorm:atmospheric_carbon_extractor", 4),
            ("sandstorm:electric_arc_furnace", 4),
            ("sandstorm:sandstone_crate", 8),
            ("sandstorm:sandstone_furnace", 4),
            ("sandstorm:synaptic_cartridge", 4),
            ("sandstorm:signal_tracker", 1),
            ("sandstorm:molecular_cargo_capsule", 4),
            ("sandstorm:raw_silicon", 64),
            ("sandstorm:silicon_wafer", 64),
            ("minecraft:coal", 64),
            ("minecraft:diamond", 16),
            ("sandstorm:solid_state_accumulator", 4),
            ("sandstorm:wireless_solar_receiver_tier2", 4),
            ("sandstorm:wpt_relay_tower", 8),
            ("minecraft:netherrack", 16),
            ("minecraft:flint_and_steel", 1),
        ],
    );
    p.sign([-2, 0, 0], 2.5, "§6[Baú de Fornos, Carbono & Síntese]");
}

pub fn vault(p: &mut Plan) {
    p.clear(4, -4, 5, 5);
    for x in -4i32..=4 {
        for z in -4i32..=5 {
            p.set([x, -2, z], "minecraft:deepslate_bricks");
            let rim = x.abs() == 4 || z == -4 || z == 5;
            p.row(&[([x, -1, z], if rim { "vault_wall_seam" } else { "reinforced_concrete" })]);
            let corner = x.abs() == 4 && (z == -4 || z == 5);
            let floor = if corner {
                "minecraft:ochre_froglight"
            } else if rim {
                "vault_wall_seam"
            } else if z == 4 {
                if x.abs() <= 1 { "minecraft:polished_deepslate" } else { "vault_wall_seam" }
            } else if x == 0 && z == 0 {
                "minecraft:sea_lantern"
            } else if (x.abs() <= 1 && z.abs() <= 1) || (x + z) % 2 == 0 {
                "minecraft:polished_deepslate"
            } else {
                "reinforced_concrete"
            };
            p.row(&[([x, 0, z], floor)]);
        }
    }
    for x in -1..=1 {
        for z in -1..=1 {
            if x != 0 || z != 0 {
                p.row(&[([x, 1, z], "seismic_dampener_paving")]);
            }
        }
    }
    for x in -4i32..=4 {
        for z in -4i32..=4 {
            let block = if x.abs() <= 1 && z.abs() <= 1 {
                "minecraft:sea_lantern"
            } else if x.abs() == 4 || z.abs() == 4 {
                "vault_wall_seam"
            } else {
                "weathered_reinforced_concrete"
            };
            p.row(&[([x, 4, z], block)]);
        }
    }
    for (y, joint) in [(1, "bottom"), (2, "middle"), (3, "top")] {
        let panel = format!("sandstorm:vault_wall_panel[vertical={joint}]");
        for x in [-4, 4] {
            p.row(&[([x, y, -4], "vault_wall_seam")]);
        }
        for x in -3..=3 {
            p.set([x, y, -4], panel.clone());
        }
        for z in -3..=3 {
            p.set([-4, y, z], panel.clone());
            p.set([4, y, z], panel.clone());
        }
        p.set([-3, y, 4], panel.clone());
        p.set([3, y, 4], panel.clone());
        for x in [-4, -2, 2, 4] {
            p.row(&[([x, y, 4], "vault_wall_seam")]);
        }
    }
    p.row(&[([0, 1, 4], "vault_door_controller[facing=south]")]);
    for col in 0..=2 {
        for row in 0..=2 {
            if col != 1 || row != 0 {
                let at = crate::more_vault::part_position([0, 1, 4], "south", col, row);
                p.set(at, format!("sandstorm:vault_door_dummy[col={col},facing=south,row={row}]"));
            }
        }
    }
    p.row(&[
        ([2, 1, 5], "vault_wall_seam"),
        ([2, 2, 5], "minecraft:lever[face=floor,facing=south]"),
        ([0, 1, 0], "minecraft:chest[facing=south]"),
    ]);
    p.items(
        [0, 1, 0],
        &[
            ("sandstorm:titanium_chitin_composite", 32),
            ("sandstorm:mantle_alloy_ingot", 16),
            ("sandstorm:quantum_processor", 8),
            ("sandstorm:bio_neural_core", 4),
            ("sandstorm:superconductor_toroid", 16),
            ("sandstorm:quantum_storage_cartridge_dimensional", 2),
            ("sandstorm:ancient_data_core", 1),
            ("sandstorm:vibro_crysknife", 1),
            ("sandstorm:heavy_plasma_cannon", 1),
        ],
    );
    p.sign([0, 0, 4], 6.2, "§6§l[Câmara de Cofre Blindada SandStorm]");
    p.sign([0, 0, 4], 5.85, "§aPorta Mecânica 3x3 Multi-Bloco com Volante");
    p.sign([0, 0, 4], 5.5, "§eClique na Porta ou na Alavanca para Abrir/Fechar");
}

pub fn facility(name: &str) -> Option<(Plan, &'static str)> {
    let mut p = Plan::default();
    let message = match name {
        "cyborg_outpost" => {
            cyborg_outpost(&mut p);
            "Posto Avançado Cibernético montado com sucesso! (Torre Holo-Tática, Docas, Receptores e Enxame)"
        }
        "clone_facility" => {
            clone_facility(&mut p);
            "Complexo Biocibernético de Clonagem Quântica montado com sucesso! (Casulos Alpha e Beta vinculados)"
        }
        "plasma_defense_complex" => {
            plasma_complex(&mut p);
            "Complexo Planetário de Defesa de Plasma montado com sucesso!"
        }
        "geothermal_well" => {
            geothermal_well(&mut p);
            "Complexo Geotérmico de Poço do Manto & Sifão Lito-Plasmático montado com sucesso!"
        }
        "orbital_array" => {
            orbital_array(&mut p);
            "Complexo de Matriz Orbital montado com sucesso!"
        }
        "computer" | "quantum_computer" => {
            computer(&mut p);
            "Computador Quântico completo e energizado montado com sucesso!"
        }
        "biospheres_all" | "biospheres" | "biosferas" => {
            crate::gap2_biospheres::build(&mut p, BIOSPHERE_FRONT_Z, DOME);
            "Domos de Todas as Biosferas Lado a Lado montados com sucesso!"
        }
        "vault" | "armored_vault" | "cofre" => {
            vault(&mut p);
            "Câmara de Cofre Blindada 3x3 montada com sucesso!"
        }
        "carbon_foundry" | "carbon" | "extractor" | "furnace" => {
            carbon(&mut p);
            "Complexo de Carbono & Indução Térmica montado com sucesso!"
        }
        other => small_sites(other, &mut p)?,
    };
    Some((p, message))
}

struct World {
    level: LevelRef,
    origin: [i32; 3],
    player: Option<PlayerRef>,
}

impl World {
    fn at(&self, by: [i32; 3]) -> [i32; 3] {
        offset(self.origin, by[0], by[1], by[2])
    }

    fn point(&self, by: [f64; 3]) -> [f64; 3] {
        std::array::from_fn(|axis| f64::from(self.origin[axis]) + by[axis])
    }
}

fn set_slot(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3], slot: u32, stack: ItemStack) {
    let Some(entity) = host.block_entity(level, pos) else { return };
    let _ = host.transaction(|host, tx| match entity.set_item_slot(host, tx, slot as _, Some(stack.clone())) {
        Ok(true) => Ok(()),
        _ => Err(()),
    });
}

fn merge(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3], patch: Compound) {
    if let Some(entity) = host.block_entity(level, pos) {
        let _ = entity.merge_data(host, patch);
    }
}

fn run_in(host: &mut dyn ServerHost, level: LevelRef, command: &str) {
    let dimension = level.dimension_id();
    host.commands().run_command(&format!("execute in {dimension} run {command}"));
}

fn hologram(host: &mut dyn ServerHost, level: LevelRef, at: [f64; 3], text: &str) {
    let [x, y, z] = at;
    let command = format!(
        "summon minecraft:armor_stand {x} {y} {z} \
         {{Invisible:1b,Marker:1b,NoGravity:1b,NoBasePlate:1b,CustomNameVisible:1b,CustomName:\"{text}\"}}"
    );
    let previous = format!("kill @e[type=minecraft:armor_stand,x={x},y={y},z={z},distance=..0.1]");
    run_in(host, level, &previous);
    run_in(host, level, &command);
}

fn load_chunks(host: &mut dyn ServerHost, level: LevelRef, origin: [i32; 3], plan: &Plan) {
    let chunks: std::collections::BTreeSet<[i32; 2]> = plan
        .0
        .iter()
        .filter_map(|op| match op {
            Op::Block(at, _) => Some([(origin[0] + at[0]) >> 4, (origin[2] + at[2]) >> 4]),
            _ => None,
        })
        .collect();
    for chunk in chunks {
        level.load_chunk(host, chunk);
    }
}

fn cyborg(host: &mut dyn ServerHost, world: &World, id: &str, at: [f64; 3]) {
    let Some(entity) = world.level.spawn_mob(host, id, at, SpawnReason::Command) else { return };
    let mut memory = crate::entity_world::load(host, entity).unwrap_or_default();
    if let Some(player) = world.player {
        memory.set_uuid("owner", player.uuid());
    }
    memory.set("energy", crate::ent2_workers::MAX_ENERGY);
    crate::gap2_cyborg::ensure_vitals(&mut memory);
    memory.set("routine", 0);
    crate::entity_world::store(host, entity, memory);
}

fn apply(host: &mut dyn ServerHost, world: &World, op: &Op) -> bool {
    let level = world.level;
    match op {
        Op::Block(at, block) => {
            let pos = world.at(*at);
            if block == AIR && block_id(host, level, pos).as_deref() == Some(AIR) {
                return false;
            }
            return set_block(host, level, pos, block) && block != AIR;
        }
        Op::Flora(at, block) => {
            let pos = world.at(*at);
            if event_world::is_air(host, level, pos) && !event_world::is_air(host, level, offset(pos, 0, -1, 0)) {
                return set_block(host, level, pos, block);
            }
        }
        Op::Int(at, key, value) => {
            let mut patch = Compound::new();
            write_int(&mut patch, key, *value);
            merge(host, level, world.at(*at), patch);
        }
        Op::Water(at, amount) => {
            let mut patch = Compound::new();
            write_tank(&mut patch, "minecraft:water", *amount);
            merge(host, level, world.at(*at), patch);
        }
        Op::Item(at, slot, id, count) => {
            if let Some(stack) = key_of(host, id).and_then(|key| ItemStack::new(key, *count)) {
                set_slot(host, level, world.at(*at), *slot, stack);
            }
        }
        Op::Disk(at, slot, id, stored) => {
            if let Some(stack) = crate::sys_storage::filled_cartridge(host, id, stored) {
                set_slot(host, level, world.at(*at), *slot, stack);
            }
        }
        Op::Terraformer(at, cartridge) => {
            let pos = world.at(*at);
            crate::gap_terraformer::setup(host, level, pos, 1, false);
            if let Some(stack) = key_of(host, cartridge).and_then(|key| ItemStack::new(key, 1)) {
                set_slot(host, level, pos, crate::gap_terraformer::SLOT_UPGRADE as u32, stack);
            }
        }
        Op::Pod(at, ready) => {
            if let Some(player) = world.player {
                crate::sys_clone::seed(host, player.uuid(), world.at(*at), *ready);
            }
        }
        Op::Mob(id, at) => {
            let [x, y, z] = world.point(*at);
            if id.starts_with("minecraft:") {
                run_in(host, level, &format!("summon {id} {x} {y} {z} {{Age:-24000,PersistenceRequired:1b}}"));
            } else {
                let _ = level.spawn_mob(host, id, [x, y, z], SpawnReason::Command);
            }
        }
        Op::Cyborg(id, at) => cyborg(host, world, id, world.point(*at)),
        Op::Sign(at, text) => hologram(host, level, world.point(*at), text),
    }
    false
}

pub fn build(
    host: &mut dyn ServerHost,
    level: LevelRef,
    origin: [i32; 3],
    player: Option<PlayerRef>,
    plan: &Plan,
) -> usize {
    load_chunks(host, level, origin, plan);
    let world = World { level, origin, player };
    plan.0.iter().filter(|op| apply(host, &world, op)).count()
}

#[cfg(test)]
mod gap2_facility_rules {
    use super::*;

    const JAVA: &str =
        include_str!("../../src/main/java/com/fhfelipefh/sandstorm/content/command/SandstormDebugCommand.java");

    fn check_state(state: &str) {
        let (name, properties) = state.split_once('[').unwrap_or((state, ""));
        let Some(name) = name.strip_prefix("sandstorm:") else {
            assert!(name.starts_with("minecraft:"), "{state}");
            return;
        };
        let path = format!("{}/data/sandstorm/horizon/block/{name}.json", env!("CARGO_MANIFEST_DIR"));
        let text = std::fs::read_to_string(path).unwrap_or_else(|_| panic!("missing block {state}"));
        for pair in properties.trim_end_matches(']').split(',').filter(|pair| !pair.is_empty()) {
            let key = pair.split_once('=').unwrap().0;
            assert!(text.contains(&format!("\"{key}\"")), "{state}");
        }
    }

    #[test]
    fn every_java_facility_builds_with_known_blocks_and_items() {
        let assets = format!("{}/assets/sandstorm/items", env!("CARGO_MANIFEST_DIR"));
        let item = |id: &str| {
            if let Some(name) = id.strip_prefix("sandstorm:") {
                assert!(std::path::Path::new(&format!("{assets}/{name}.json")).is_file(), "{id}");
            }
        };
        for name in FACILITIES {
            assert!(JAVA.contains(&format!("\"{name}\"")), "{name}");
            if name == "colossal_castle" {
                continue;
            }
            let (plan, _) = facility(name).unwrap_or_else(|| panic!("no plan for {name}"));
            assert!(!plan.0.is_empty(), "{name}");
            for op in &plan.0 {
                match op {
                    Op::Block(_, state) => check_state(state),
                    Op::Flora(_, state) => check_state(state),
                    Op::Item(_, _, id, _) | Op::Terraformer(_, id) => item(id),
                    Op::Disk(_, _, id, stored) => {
                        item(id);
                        stored.iter().for_each(|(id, _)| item(id));
                    }
                    _ => {}
                }
            }
        }
    }

    #[test]
    fn the_vault_keeps_its_door_and_chest() {
        let mut plan = Plan::default();
        vault(&mut plan);
        let dummies = plan.0.iter().filter(|op| matches!(op, Op::Block(_, s) if s.contains("vault_door_dummy"))).count();
        assert_eq!(dummies, 8);
        assert_eq!(plan.0.iter().filter(|op| matches!(op, Op::Item(..))).count(), 9);
    }

    #[test]
    fn the_biosphere_distance_follows_the_block_count() {
        let blocks = std::fs::read_dir(format!("{}/data/sandstorm/horizon/block", env!("CARGO_MANIFEST_DIR")))
            .unwrap()
            .count() as i32;
        let rows = (blocks - 9 - 2 + 7) / 8;
        assert_eq!(20 + rows * 5 + 4 + DOME + 16, BIOSPHERE_FRONT_Z);
    }
}
