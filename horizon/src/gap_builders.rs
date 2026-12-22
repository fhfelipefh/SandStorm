use crate::event_world::{block_id, offset, set_block};
use crate::proc_common::write_int;
use mod_api::{Compound, LevelRef, ServerHost, SoundSource};

const AIR: &str = "minecraft:air";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Facility {
    ColonyOutpost,
    DefensePerimeter,
    Greenhouse,
    MiningComplex,
    EnergyGrid,
    RuinsLaboratory,
}

pub const FACILITIES: [(Facility, [&str; 2], &str); 6] = [
    (Facility::ColonyOutpost, ["colony_outpost", "colony"], "colony"),
    (Facility::DefensePerimeter, ["defense_perimeter", "defense"], "defense"),
    (Facility::Greenhouse, ["hydroponics_greenhouse", "greenhouse"], "greenhouse"),
    (Facility::MiningComplex, ["mining_complex", "mining"], "mining"),
    (Facility::EnergyGrid, ["energy_grid", "energy"], "energy"),
    (Facility::RuinsLaboratory, ["ruins_laboratory", "ruins"], "ruins"),
];

#[derive(Default)]
pub struct Layout {
    pub blocks: Vec<([i32; 3], &'static str)>,
    pub charges: Vec<([i32; 3], &'static str, i32)>,
    pub chests: Vec<([i32; 3], &'static str, &'static [(&'static str, u32)])>,
}

impl Layout {
    fn set(&mut self, at: [i32; 3], block: &'static str) {
        self.blocks.push((at, block));
    }

    fn floor(&mut self, half: i32, height: i32, block: impl Fn(i32, i32) -> &'static str) {
        for x in -half..=half {
            for z in -half..=half {
                self.set([x, 0, z], block(x, z));
                for y in 1..=height {
                    self.set([x, y, z], AIR);
                }
            }
        }
    }

    fn machine(&mut self, at: [i32; 3], block: &'static str, energy: i32) {
        self.set(at, block);
        self.charges.push((at, "energy", energy));
    }

    fn accumulator(&mut self, at: [i32; 3]) {
        self.set(at, "sandstorm:solid_state_accumulator");
        let full = i32::try_from(crate::energy_machines::ACCUMULATOR_CAPACITY).unwrap_or(i32::MAX);
        self.charges.push((at, "storedEnergy", full));
    }

    fn chest(&mut self, at: [i32; 3], facing: &'static str, items: &'static [(&'static str, u32)]) {
        self.chests.push((at, facing, items));
    }
}

fn colony(plan: &mut Layout) {
    let edge = |x: i32, z: i32| x.abs() == 6 || z.abs() == 6;
    plan.floor(6, 6, |x, z| if edge(x, z) { "minecraft:polished_andesite" } else { "minecraft:smooth_sandstone" });
    for x in -6..=6 {
        for z in -6..=6 {
            if edge(x, z) && !(x == 0 && z == 6) {
                plan.set([x, 1, z], "sandstorm:titanium_spike_wall");
            }
        }
    }
    plan.set([0, 1, 0], "sandstorm:habitat_dome");
    plan.set([-4, 1, -4], "sandstorm:wpt_relay_tower");
    plan.accumulator([4, 1, -4]);
    plan.set([4, 1, 4], "sandstorm:grid_monitor_console");
    plan.machine([3, 1, 0], "sandstorm:printer_3d", 10_000);
    plan.machine([3, 1, 1], "sandstorm:nanite_fabricator", 10_000);
    plan.set([3, 1, -1], "sandstorm:sandstone_workbench");
    plan.set([3, 1, -2], "sandstorm:sandstone_furnace");
    plan.machine([-3, 1, 0], "sandstorm:desalination_filter", 10_000);
    plan.set([-3, 1, 1], "sandstorm:dew_condenser");
    plan.machine([-3, 1, -1], "sandstorm:chemical_refinery", 10_000);
    plan.set([-3, 1, -2], "sandstorm:smart_fluid_pipe");
    plan.chest(
        [0, 1, -4],
        "south",
        &[
            ("sandstorm:raw_silicon", 16),
            ("sandstorm:silicon_wafer", 8),
            ("sandstorm:sandworm_chitin", 16),
            ("sandstorm:electric_component", 4),
            ("sandstorm:titanium_chitin_composite", 8),
            ("sandstorm:potable_water_bottle", 8),
            ("sandstorm:space_ration", 16),
        ],
    );
    for [x, z] in [[-2, -2], [2, -2], [-2, 2], [2, 2]] {
        plan.set([x, 1, z], "minecraft:cut_sandstone");
        plan.set([x, 2, z], "minecraft:cut_sandstone");
        plan.set([x, 3, z], "minecraft:sea_lantern");
    }
}

fn defense(plan: &mut Layout) {
    let radius = 8;
    plan.floor(radius + 1, 6, |_, _| "minecraft:polished_deepslate");
    for x in -radius - 1..=radius + 1 {
        for z in -radius - 1..=radius + 1 {
            let distance = f64::from(x * x + z * z).sqrt();
            let ring = |at: i32| (distance - f64::from(at)).abs() <= 0.6;
            if ring(radius + 1) {
                plan.set([x, 1, z], "sandstorm:kinetic_floor_spikes");
            } else if ring(radius) {
                if !(x == 0 && z == radius) {
                    plan.set([x, 1, z], "sandstorm:titanium_spike_wall");
                    plan.set([x, 2, z], "sandstorm:titanium_spike_wall");
                }
            } else if ring(radius - 1) {
                plan.set([x, 1, z], "sandstorm:electrified_spike_barrier");
            }
        }
    }
    plan.set([0, 1, radius], "sandstorm:crushing_spike_gate");
    plan.set([-1, 1, radius], "sandstorm:retractable_spike_wall");
    plan.set([1, 1, radius], "sandstorm:retractable_spike_wall");
    plan.machine([0, 1, 0], "sandstorm:kinetic_shield_generator", 20_000);
    plan.accumulator([0, 1, -2]);
    plan.set([0, 1, 2], "sandstorm:wpt_relay_tower");
    for [x, z] in [[0, -5], [0, 5], [5, 0], [-5, 0]] {
        plan.set([x, 1, z], "minecraft:deepslate_bricks");
        plan.set([x, 2, z], "minecraft:deepslate_bricks");
        plan.machine([x, 3, z], "sandstorm:autonomous_sonic_turret", 10_000);
    }
}

fn greenhouse(plan: &mut Layout) {
    let radius = 6;
    plan.floor(radius, radius, |_, _| "minecraft:smooth_sandstone");
    for y in 1..=radius {
        for x in -radius..=radius {
            for z in -radius..=radius {
                let distance = f64::from(x * x + y * y + z * z).sqrt();
                if (distance - f64::from(radius)).abs() <= 0.75 {
                    plan.set([x, y, z], "sandstorm:fulgurite_glass");
                }
            }
        }
    }
    plan.machine([0, 1, 0], "sandstorm:hydroponic_chamber", 10_000);
    for z in -2..=2 {
        plan.set([-2, 1, z], "sandstorm:xeno_grass_block");
        plan.set([2, 1, z], "sandstorm:salinized_sand");
        plan.set([2, 2, z], "sandstorm:halophyte_plant");
    }
    plan.set([0, 1, -2], "sandstorm:heavy_sap_cactus");
    plan.set([0, 1, 2], "sandstorm:heavy_sap_cactus");
    plan.set([-3, 1, 3], "sandstorm:dew_condenser");
    plan.machine([3, 1, 3], "sandstorm:desalination_filter", 10_000);
    plan.set([0, 1, -4], "sandstorm:atmospheric_terraformer");
    plan.set([-1, 1, 0], "sandstorm:smart_fluid_pipe");
    plan.set([1, 1, 0], "sandstorm:smart_fluid_pipe");
}

fn mining(plan: &mut Layout) {
    plan.floor(7, 6, |_, _| "minecraft:deepslate_bricks");
    for y in -6..=0 {
        plan.set([0, y, 0], AIR);
    }
    plan.machine([0, 1, 0], "sandstorm:deep_core_drill", 50_000);
    plan.set([2, 0, 0], "sandstorm:thermal_spring_stone");
    plan.set([2, 1, 0], "sandstorm:thermal_generator");
    plan.set([-4, 1, -2], "sandstorm:assembly_bay");
    plan.set([-4, 1, 2], "sandstorm:drone_dock");
    for x in -3..=0 {
        plan.set([x, 1, -4], "sandstorm:sand_maglev_rail");
    }
    plan.set([1, 1, 0], "sandstorm:smart_fluid_pipe");
    plan.set([4, 1, 2], "sandstorm:buried_tech_ruins");
    plan.chest(
        [4, 1, -2],
        "west",
        &[
            ("sandstorm:raw_silicon", 32),
            ("sandstorm:silicon_wafer", 16),
            ("sandstorm:scrap_metal", 24),
            ("sandstorm:electric_component", 8),
        ],
    );
}

fn energy(plan: &mut Layout) {
    plan.floor(6, 5, |_, _| "minecraft:cut_sandstone");
    plan.set([0, 1, 0], "sandstorm:wpt_relay_tower");
    plan.set([0, 1, 1], "sandstorm:grid_monitor_console");
    for [x, z] in [[-2, -2], [2, -2], [-2, 2], [2, 2]] {
        plan.accumulator([x, 1, z]);
    }
    for [x, z] in [[-4, -3], [-4, 0], [-4, 3], [4, -3], [4, 0], [4, 3]] {
        plan.set([x, 1, z], "minecraft:iron_bars");
        plan.set([x, 2, z], "sandstorm:wireless_solar_receiver_tier2");
    }
    plan.set([0, 0, -4], "sandstorm:thermal_spring_stone");
    plan.set([0, 1, -4], "sandstorm:thermal_generator");
}

fn laboratory(plan: &mut Layout) {
    plan.floor(5, 5, |_, _| "minecraft:polished_andesite");
    plan.set([0, 1, 0], "minecraft:chiseled_sandstone");
    plan.set([0, 2, 0], "sandstorm:ancient_data_core");
    for at in [[0, 3, 0], [1, 2, 0], [-1, 2, 0], [0, 2, 1], [0, 2, -1]] {
        plan.set(at, "sandstorm:fulgurite_glass");
    }
    plan.set([2, 1, -2], "sandstorm:piezo_quartz_block");
    plan.set([2, 2, -2], "sandstorm:piezo_quartz_cluster");
    plan.set([-2, 1, -2], "sandstorm:buried_tech_ruins");
    plan.set([-2, 2, -2], "sandstorm:fossilized_amber");
    plan.machine([3, 1, 1], "sandstorm:printer_3d", 10_000);
    plan.machine([3, 1, 2], "sandstorm:nanite_fabricator", 10_000);
    plan.chest(
        [-3, 1, 1],
        "east",
        &[
            ("sandstorm:tech_disc", 2),
            ("sandstorm:circuit_board", 4),
            ("sandstorm:silicon_wafer", 8),
            ("sandstorm:raw_silicon", 16),
        ],
    );
}

pub fn layout(facility: Facility) -> Layout {
    let mut plan = Layout::default();
    match facility {
        Facility::ColonyOutpost => colony(&mut plan),
        Facility::DefensePerimeter => defense(&mut plan),
        Facility::Greenhouse => greenhouse(&mut plan),
        Facility::MiningComplex => mining(&mut plan),
        Facility::EnergyGrid => energy(&mut plan),
        Facility::RuinsLaboratory => laboratory(&mut plan),
    }
    plan
}

pub fn build(host: &mut dyn ServerHost, level: LevelRef, origin: [i32; 3], facility: Facility) -> usize {
    let plan = layout(facility);
    let at = |by: [i32; 3]| offset(origin, by[0], by[1], by[2]);
    let dimension = level.dimension_id();
    let mut placed = 0;
    for (by, block) in &plan.blocks {
        let target = at(*by);
        if *block == AIR && block_id(host, level, target).as_deref() == Some(AIR) {
            continue;
        }
        if set_block(host, level, target, block) && *block != AIR {
            placed += 1;
        }
    }
    for (by, key, value) in &plan.charges {
        let Some(entity) = host.block_entity(level, at(*by)) else { continue };
        let mut patch = Compound::new();
        write_int(&mut patch, key, *value);
        let _ = entity.merge_data(host, patch);
    }
    for (by, facing, items) in &plan.chests {
        let [x, y, z] = at(*by);
        set_block(host, level, [x, y, z], &format!("minecraft:chest[facing={facing}]"));
        placed += 1;
        for (slot, (item, count)) in items.iter().enumerate() {
            host.commands().run_command(&format!(
                "execute in {dimension} run item replace block {x} {y} {z} container.{slot} with {item} {count}"
            ));
        }
    }
    let middle = crate::event_world::center(origin);
    level.play_sound(host, "sandstorm:block.megastructure_constructor.complete", middle, SoundSource::Blocks, 2.0, 1.0);
    placed
}

#[cfg(test)]
mod gap_builders_rules {
    use super::*;

    const JAVA: &str =
        include_str!("../../src/main/java/com/fhfelipefh/sandstorm/content/command/SandstormBuildCommand.java");

    #[test]
    fn every_planned_block_ships_with_the_mod() {
        for (facility, ..) in FACILITIES {
            for (_, block) in layout(facility).blocks {
                if let Some(name) = block.strip_prefix("sandstorm:") {
                    let path = format!("{}/data/sandstorm/horizon/block/{name}.json", env!("CARGO_MANIFEST_DIR"));
                    assert!(std::path::Path::new(&path).is_file(), "{block}");
                    assert!(JAVA.contains(&format!("SandStormBlocks.{}", name.to_uppercase())), "{block}");
                }
            }
        }
    }

    #[test]
    fn every_java_chest_item_count_is_kept() {
        let chests: usize = FACILITIES
            .iter()
            .flat_map(|(facility, ..)| layout(*facility).chests)
            .map(|(_, _, items)| items.len())
            .sum();
        assert_eq!(JAVA.matches("chest.setItem(").count(), chests);
    }

    #[test]
    fn blocks_on_top_win_over_the_cleared_floor_volume() {
        let plan = layout(Facility::EnergyGrid);
        let last = plan.blocks.iter().rev().find(|(at, _)| *at == [0, 1, 0]).unwrap();
        assert_eq!(last.1, "sandstorm:wpt_relay_tower");
    }
}
