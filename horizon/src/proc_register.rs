use crate::proc_common::{ItemSet, container, declare, register_particles};
use crate::proc_excavation::{DeepCoreDrill, SandSuctionQuarry, SandstoneCrate};
use crate::proc_furnace::{ElectricArcFurnace, SOLID_FURNACES};
use crate::proc_life::{AmnioticIncubator, CryogenicChiller, INCUBATOR_MAX_WATER};
use crate::proc_machines::{
    AutoAssemblyLine, BioreactorVat, COATING_ITEMS, CarbonExtractor, MolecularModifier, OVERCLOCK_ITEMS,
};
use crate::proc_synaptic::{
    CONDENSER_CAPACITY, Click, ClickPart, FLUID, REPAIRER_CAPACITY, RadioactiveBarrel, SynapticCondenser, SynapticRepairer,
    VACUUM_CAPACITY, XpVacuum,
};
use crate::proc_water::{DewCondenserMachine, IrrigationPump, IrrigationSprinkler, PUMP_MAX_WATER};
use mod_api::{ModFluidTanks, Registrar};

const REDSTONE: &[&str] = &["minecraft:redstone", "minecraft:redstone_block"];
const PUMP_FUEL: &[&str] = &["minecraft:redstone", "minecraft:redstone_block", "sandstorm:electric_component"];
const HOPPER: &str = crate::ui_layout::MACHINE5;
const GRID: &str = crate::ui_layout::MACHINE9;

fn range<const N: usize>(from: usize) -> [usize; N] {
    std::array::from_fn(|index| from + index)
}

fn tank(r: &mut dyn Registrar, name: &str, fluid: &str, capacity: i32, fill: bool, drain: bool) {
    let block = r.block_key(&format!("sandstorm:{name}"));
    let mut tanks = ModFluidTanks::default();
    tanks.tanks = vec![capacity];
    tanks.faces = std::array::from_fn(|_| vec![0]);
    tanks.inputs = if fill { vec![0] } else { Vec::new() };
    tanks.outputs = if drain { vec![0] } else { Vec::new() };
    tanks.filters = vec![vec![fluid.to_owned()]];
    r.block_fluids(&block, tanks);
}

fn containers(r: &mut dyn Registrar) {
    for furnace in SOLID_FURNACES {
        container(r, furnace.name, 3, "minecraft:furnace", &[2, 1], &[0], &[1], &[0, 1], &[2]);
    }
    container(r, "electric_arc_furnace", 5, HOPPER, &[1], &[0], &[0, 2], &[0, 2], &[1]);
    container(r, "auto_assembly_line", 5, HOPPER, &[1], &[0], &[0, 1, 2], &[0, 2], &[1]);
    container(r, "bioreactor_vat", 5, HOPPER, &[3, 2, 1], &[0, 1], &[0, 1, 2, 3], &[0, 1, 2], &[3]);
    container(r, "atmospheric_carbon_extractor", 5, HOPPER, &[1], &[0], &[2], &[0, 2], &[1]);
    container(r, "molecular_modifier", 9, GRID, &[6, 5], &[0], &[1, 2, 3, 4, 5], &[0, 1, 2, 3, 4, 5], &[6]);
    container(r, "dew_condenser", 5, HOPPER, &[1], &[0], &[0, 1], &[0], &[1]);
    container(r, "irrigation_pump", 5, HOPPER, &[1], &[0, 2, 3], &[0, 2, 3, 1], &[0, 2, 3], &[1]);
    container(r, "amniotic_incubator", 5, HOPPER, &[1], &[0, 2], &[0, 1, 2], &[0, 2], &[1]);
    let all = range::<54>(0);
    container(r, "sandstone_crate", 54, "minecraft:generic_9x6", &all, &all, &all, &all, &all);
    let quarry = range::<9>(0);
    container(r, "sand_suction_quarry", 9, GRID, &quarry, &quarry, &quarry, &[], &quarry);
    container(r, "deep_core_drill", 9, GRID, &[1, 2, 3, 4, 5, 6, 7], &[0], &range::<6>(2), &[0], &range::<7>(1));
    let repairer = r.block_key("sandstorm:synaptic_repairer");
    r.block_container(&repairer, mod_api::ModContainer { slots: 1, ..Default::default() });
}

pub fn register(r: &mut dyn Registrar) {
    register_particles(r);
    let _ = r.declare_fluid("synaptic_fluid");
    containers(r);

    tank(r, "dew_condenser", "minecraft:water", crate::dew_condenser::MAX_WATER, false, true);
    tank(r, "irrigation_pump", "minecraft:water", PUMP_MAX_WATER, true, false);
    tank(r, "amniotic_incubator", "minecraft:water", INCUBATOR_MAX_WATER, true, false);
    tank(r, "deep_core_drill", "minecraft:lava", crate::proc_excavation::DRILL_MAX_FLUID, false, true);
    tank(r, "synaptic_condenser", FLUID, CONDENSER_CAPACITY, true, true);
    tank(r, "synaptic_repairer", FLUID, REPAIRER_CAPACITY, true, false);
    tank(r, "xp_vacuum", FLUID, VACUUM_CAPACITY, true, true);

    for furnace in SOLID_FURNACES {
        declare(r, Box::new(furnace));
    }
    declare(r, Box::new(ElectricArcFurnace));
    let line = AutoAssemblyLine {
        inputs: ItemSet::new(r, &["sandstorm:scrap_metal"]),
        fuels: ItemSet::new(r, REDSTONE),
    };
    declare(r, Box::new(line));
    let vat = BioreactorVat { fuels: ItemSet::new(r, REDSTONE) };
    declare(r, Box::new(vat));
    let extractor = CarbonExtractor {
        seeds: ItemSet::new(r, &["minecraft:diamond"]),
        fuels: ItemSet::new(r, REDSTONE),
    };
    declare(r, Box::new(extractor));
    let modifier = MolecularModifier {
        overclocks: ItemSet::new(r, OVERCLOCK_ITEMS),
        coatings: ItemSet::new(r, COATING_ITEMS),
        fuels: ItemSet::new(r, REDSTONE),
    };
    declare(r, Box::new(modifier));
    let condenser = DewCondenserMachine { containers: ItemSet::new(r, &["minecraft:glass_bottle", "minecraft:bucket"]) };
    declare(r, Box::new(condenser));
    let pump = IrrigationPump {
        water_items: ItemSet::new(r, &["minecraft:water_bucket", "minecraft:potion", "minecraft:ice"]),
        fuels: ItemSet::new(r, PUMP_FUEL),
    };
    declare(r, Box::new(pump));
    declare(r, Box::new(IrrigationSprinkler));
    let incubator = AmnioticIncubator {
        water_items: ItemSet::new(
            r,
            &["minecraft:water_bucket", "sandstorm:potable_water_bottle", "sandstorm:brackish_water_bottle"],
        ),
        biomass_items: ItemSet::new(
            r,
            &[
                "sandstorm:xeno_grass_seeds",
                "sandstorm:ancient_seed",
                "minecraft:wheat",
                "minecraft:carrot",
                "minecraft:potato",
                "minecraft:beetroot",
                "minecraft:apple",
                "minecraft:wheat_seeds",
                "minecraft:pumpkin_seeds",
                "minecraft:melon_seeds",
                "minecraft:beetroot_seeds",
                "minecraft:kelp",
                "minecraft:seagrass",
                "minecraft:dried_kelp",
            ],
        ),
    };
    declare(r, Box::new(incubator));
    container(r, "cryogenic_atmospheric_chiller", 1, "sandstorm:machine1", &[], &[], &[], &[], &[]);
    declare(r, Box::new(CryogenicChiller));
    declare(r, Box::new(SynapticCondenser));
    declare(r, Box::new(SynapticRepairer));
    declare(r, Box::new(XpVacuum));
    declare(r, Box::new(RadioactiveBarrel));
    declare(r, Box::new(SandstoneCrate));
    declare(r, Box::new(SandSuctionQuarry));
    let drill = DeepCoreDrill { bucket: ItemSet::new(r, &["minecraft:bucket"]) };
    declare(r, Box::new(drill));

    for (name, click) in [
        ("synaptic_condenser", Click::Condenser),
        ("synaptic_repairer", Click::Repairer),
        ("xp_vacuum", Click::Vacuum),
    ] {
        let block = r.block_key(&format!("sandstorm:{name}"));
        r.block_part(block, ClickPart(click));
    }
}

#[cfg(test)]
mod proc_register_rules {
    use super::*;

    #[test]
    fn slot_ranges_start_where_asked() {
        assert_eq!(range::<3>(2), [2, 3, 4]);
        assert_eq!(range::<54>(0)[53], 53);
    }
}
