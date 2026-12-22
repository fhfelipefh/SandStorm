use crate::proc_common::{HudLine, hud_line};
use crate::machine::{MachineState, TickOutcome, fuel_energy};
use crate::molecular;
use crate::proc_common::{
    ItemSet, Machine, block_id, center, fits, item_id, level_in_place, offset, particles, put, read_int, shrink, sound,
    write_int,
};
use crate::proc_power::draw_power;
use mod_api::item::containers::ModBlockEntityFields as Fields;
use mod_api::{Compound, ItemKey, ItemStack, ServerHost, Tag};

pub fn power_hud(data: &[i32]) -> Vec<HudLine> {
    let value = |index: usize| data.get(index).copied().unwrap_or(0);
    let progress = if value(3) > 0 { value(2) * 100 / value(3) } else { 0 };
    vec![
        hud_line("energy_of", vec![value(0).to_string(), value(1).to_string()]),
        hud_line("progress", vec![progress.to_string()]),
    ]
}

fn load(fields: &Fields, max_progress: i32, cost: i32) -> MachineState {
    let mut state = MachineState::new(max_progress);
    state.energy_cost_per_tick = cost;
    state.energy = read_int(&fields.nbt, "energy");
    state.progress = read_int(&fields.nbt, "progress");
    state
}

fn store(fields: &mut Fields, state: &MachineState) {
    write_int(&mut fields.nbt, "energy", state.energy);
    write_int(&mut fields.nbt, "progress", state.progress);
    fields.data = vec![state.energy, state.max_energy, state.progress, state.max_progress];
}

fn charge(host: &mut dyn ServerHost, pos: [i32; 3], state: &mut MachineState, battery: &mut Option<ItemStack>) {
    draw_power(host, pos, state);
    let id = item_id(host, battery);
    if state.absorb_fuel(fuel_energy(&id)) {
        shrink(battery);
    }
}

pub struct AutoAssemblyLine {
    pub inputs: ItemSet,
    pub fuels: ItemSet,
}

pub const ASSEMBLY_INPUT: &str = "sandstorm:scrap_metal";
pub const ASSEMBLY_OUTPUT: &str = "sandstorm:circuit_board";

impl Machine for AutoAssemblyLine {
    fn name(&self) -> &'static str {
        "auto_assembly_line"
    }

    fn admits(&self, slot: usize, item: ItemKey) -> Option<bool> {
        match slot {
            0 => Some(self.inputs.contains(item)),
            2 => Some(self.fuels.contains(item)),
            _ => Some(false),
        }
    }

    fn hud(&self, data: &[i32]) -> Vec<HudLine> {
        power_hud(data)
    }

    fn tick(&self, host: &mut dyn ServerHost, pos: [i32; 3], fields: &mut Fields) {
        if fields.items.len() <= 2 {
            return;
        }
        let mut state = load(fields, 60, 10);
        charge(host, pos, &mut state, &mut fields.items[2]);
        let can = item_id(host, &fields.items[0]) == ASSEMBLY_INPUT && fits(host, &fields.items[1], ASSEMBLY_OUTPUT, 1);
        if state.tick(can, 1) == TickOutcome::Completed {
            shrink(&mut fields.items[0]);
            put(host, &mut fields.items[1], ASSEMBLY_OUTPUT, 1);
            if let Some(level) = level_in_place(host) {
                sound(host, level, "sandstorm:block.assembly_bay.construct", pos, 0.8, 1.0);
                sound(host, level, "minecraft:block.anvil.use", pos, 0.6, 1.4);
                sound(host, level, "minecraft:block.crafter.craft", pos, 0.75, 0.95);
                particles(host, level, "minecraft:poof", center(pos, 0.7), [0.2, 0.1, 0.2], 0.03, 6);
                particles(host, level, "minecraft:electric_spark", center(pos, 0.65), [0.2, 0.1, 0.2], 0.04, 5);
            }
        }
        store(fields, &state);
    }
}

pub fn bioreactor_product(base: &str, medium: &str) -> Option<&'static str> {
    let potable = "sandstorm:potable_water_bottle";
    let table: [(&[&str], &[&str], &'static str); 5] = [
        (
            &["sandstorm:chitinolytic_fungus", "sandstorm:sandworm_chitin"],
            &["sandstorm:heavy_sap_bottle", potable],
            "sandstorm:chitosan_extract",
        ),
        (
            &["sandstorm:radiotrophic_mycelium", "sandstorm:electrified_sand"],
            &["sandstorm:raw_silicon", potable],
            "sandstorm:radioprotective_melanin",
        ),
        (
            &["sandstorm:halophyte_succulent", "sandstorm:salinized_sand"],
            &["sandstorm:brackish_water_bottle", potable],
            "sandstorm:osmolyte_glycerol",
        ),
        (
            &["sandstorm:cryo_xerophilic_lichen", "sandstorm:mineral_salt"],
            &[potable],
            "sandstorm:trehalose_sugar",
        ),
        (
            &["sandstorm:dune_ephedra", "sandstorm:ancient_seed", "sandstorm:xeno_grass_seeds"],
            &["sandstorm:mineral_salt", potable],
            "sandstorm:neuroactive_alkaloids",
        ),
    ];
    table
        .iter()
        .find(|(bases, media, _)| bases.contains(&base) && media.contains(&medium))
        .map(|(_, _, product)| *product)
}

pub fn returns_bottle(medium: &str) -> bool {
    matches!(
        medium,
        "sandstorm:heavy_sap_bottle" | "sandstorm:brackish_water_bottle" | "sandstorm:potable_water_bottle"
    )
}

pub struct BioreactorVat {
    pub fuels: ItemSet,
}

impl Machine for BioreactorVat {
    fn name(&self) -> &'static str {
        "bioreactor_vat"
    }

    fn admits(&self, slot: usize, item: ItemKey) -> Option<bool> {
        match slot {
            2 => Some(self.fuels.contains(item)),
            3 => Some(false),
            _ => None,
        }
    }

    fn hud(&self, data: &[i32]) -> Vec<HudLine> {
        power_hud(data)
    }

    fn tick(&self, host: &mut dyn ServerHost, pos: [i32; 3], fields: &mut Fields) {
        if fields.items.len() <= 3 {
            return;
        }
        let mut state = load(fields, 120, 10);
        charge(host, pos, &mut state, &mut fields.items[2]);
        let base = item_id(host, &fields.items[0]);
        let medium = item_id(host, &fields.items[1]);
        let product = bioreactor_product(&base, &medium).filter(|product| fits(host, &fields.items[3], product, 1));
        if state.tick(product.is_some(), 1) == TickOutcome::Completed {
            if let Some(product) = product {
                shrink(&mut fields.items[0]);
                if returns_bottle(&medium) {
                    shrink(&mut fields.items[1]);
                    if fields.items[1].is_none() {
                        put(host, &mut fields.items[1], "minecraft:glass_bottle", 1);
                    }
                } else {
                    shrink(&mut fields.items[1]);
                }
                put(host, &mut fields.items[3], product, 1);
                if let Some(level) = level_in_place(host) {
                    sound(host, level, "minecraft:block.brewing_stand.brew", pos, 0.85, 1.2);
                    sound(host, level, "minecraft:block.slime_block.place", pos, 0.6, 1.3);
                    particles(host, level, "minecraft:happy_villager", center(pos, 0.8), [0.25, 0.15, 0.25], 0.05, 8);
                    particles(host, level, "minecraft:splash", center(pos, 0.7), [0.2, 0.1, 0.2], 0.05, 10);
                }
            }
        }
        store(fields, &state);
    }
}

pub const COAL_TICKS: i32 = 1200;
pub const DIAMOND_TICKS: i32 = 4800;

pub fn extractor_settings(diamond: bool) -> (i32, i32) {
    if diamond { (DIAMOND_TICKS, 35) } else { (COAL_TICKS, 20) }
}

pub fn is_combustion_source(block: &str, lit: bool) -> bool {
    match block {
        "minecraft:fire" | "minecraft:soul_fire" | "minecraft:lava" | "minecraft:magma_block" => true,
        "minecraft:campfire" | "minecraft:soul_campfire" => lit,
        _ => false,
    }
}

pub fn combustion_positions() -> Vec<[i32; 3]> {
    let mut positions = Vec::new();
    for dx in -1..=1 {
        for dz in -1..=1 {
            for dy in -1..=1 {
                if !(dx == 0 && dz == 0 && dy >= 0) {
                    positions.push([dx, dy, dz]);
                }
            }
        }
    }
    positions
}

pub struct CarbonExtractor {
    pub seeds: ItemSet,
    pub fuels: ItemSet,
}

impl Machine for CarbonExtractor {
    fn name(&self) -> &'static str {
        "atmospheric_carbon_extractor"
    }

    fn admits(&self, slot: usize, item: ItemKey) -> Option<bool> {
        match slot {
            0 => Some(self.seeds.contains(item)),
            2 => Some(self.fuels.contains(item)),
            _ => Some(false),
        }
    }

    fn hud(&self, data: &[i32]) -> Vec<HudLine> {
        let mut lines = power_hud(data);
        lines.push(hud_line("combustion", vec![data.get(4).copied().unwrap_or(0).to_string()]));
        lines
    }

    fn tick(&self, host: &mut dyn ServerHost, pos: [i32; 3], fields: &mut Fields) {
        if fields.items.len() <= 2 {
            return;
        }
        let Some(level) = level_in_place(host) else {
            return;
        };
        let seed = item_id(host, &fields.items[0]);
        let diamond = seed == "minecraft:diamond";
        let (max_progress, cost) = extractor_settings(diamond);
        let mut state = load(fields, max_progress, cost);
        if read_int(&fields.nbt, "diamond") != i32::from(diamond) {
            state.progress = 0;
            write_int(&mut fields.nbt, "diamond", i32::from(diamond));
        }
        let time = level.game_time(host).unwrap_or(0);
        if time % 10 == 0 {
            let sources = combustion_positions()
                .into_iter()
                .filter(|step| {
                    let at = offset(pos, *step);
                    let lit = level.block_property(host, at, "lit").as_deref() == Some("true");
                    is_combustion_source(&block_id(host, level, at), lit)
                })
                .count();
            write_int(&mut fields.nbt, "combustion", sources.min(3) as i32);
        }
        let boost = read_int(&fields.nbt, "combustion");
        charge(host, pos, &mut state, &mut fields.items[2]);
        let above = offset(pos, [0, 1, 0]);
        let open = level.can_see_sky(host, above).unwrap_or(false) || block_id(host, level, above) == "minecraft:air";
        let product = if diamond { "minecraft:diamond" } else { "minecraft:coal" };
        let can = open && (seed.is_empty() || diamond) && fits(host, &fields.items[1], product, 1);
        let was_processing = state.is_processing();
        if state.tick(can, 1 + boost) == TickOutcome::Completed {
            put(host, &mut fields.items[1], product, 1);
            if diamond {
                sound(host, level, "minecraft:block.amethyst_block.chime", pos, 0.75, 1.0);
                particles(host, level, "minecraft:electric_spark", center(pos, 0.6), [0.2, 0.2, 0.2], 0.05, 12);
            } else {
                sound(host, level, "minecraft:entity.item.pickup", pos, 0.75, 1.0);
                particles(host, level, "minecraft:smoke", center(pos, 0.6), [0.2, 0.1, 0.2], 0.03, 8);
            }
        }
        if was_processing != state.is_processing() {
            host.set_block_property(pos, "lit", if state.is_processing() { "true" } else { "false" });
        }
        if state.is_processing() && time % 10 == 0 {
            particles(host, level, "minecraft:cloud", center(pos, 1.1), [0.1, 0.1, 0.1], 0.02, 2);
        }
        store(fields, &state);
        fields.data.push(boost);
    }
}

pub fn merged_enchantments(current: &[(String, u32)], added: &[(&str, u32)]) -> Vec<(String, u32)> {
    let mut merged = current.to_vec();
    for (id, level) in added {
        match merged.iter_mut().find(|(name, _)| name == id) {
            Some(entry) => entry.1 = entry.1.max(*level),
            None => merged.push(((*id).to_owned(), *level)),
        }
    }
    merged
}

pub struct MolecularModifier {
    pub overclocks: ItemSet,
    pub coatings: ItemSet,
    pub fuels: ItemSet,
}

pub const OVERCLOCK_ITEMS: &[&str] = &[
    "sandstorm:vibro_resonator_module",
    "sandstorm:thermal_plasma_emitter",
    "sandstorm:kinetic_focus_module",
    "sandstorm:cavitation_frequency_core",
    "sandstorm:atomic_phase_disrupter",
    "sandstorm:spectrometric_sifter",
    "sandstorm:ballistic_dampener_mesh",
    "sandstorm:ablative_thermal_plating",
    "sandstorm:pneumatic_fall_dampers",
    "sandstorm:reactive_shock_plating",
];
pub const COATING_ITEMS: &[&str] = &["sandstorm:self_healing_nanite_matrix", "sandstorm:titanium_lattice_coating"];

fn enchant(stack: &mut ItemStack, added: &[(&str, u32)]) {
    let mut levels = Compound::new();
    for (id, level) in merged_enchantments(&stack.enchantments(), added) {
        levels.insert(id.as_str().into(), Tag::Int(level as i32));
    }
    let mut patch = Compound::new();
    patch.insert("minecraft:enchantments".into(), Tag::Compound(levels));
    let _ = stack.apply_components(&patch);
}

impl Machine for MolecularModifier {
    fn name(&self) -> &'static str {
        "molecular_modifier"
    }

    fn admits(&self, slot: usize, item: ItemKey) -> Option<bool> {
        match slot {
            molecular::SLOT_MODULE_1..=molecular::SLOT_MODULE_3 => Some(self.overclocks.contains(item)),
            molecular::SLOT_NANOCOATING => Some(self.coatings.contains(item)),
            molecular::SLOT_BATTERY => Some(self.fuels.contains(item)),
            molecular::SLOT_OUTPUT => Some(false),
            _ => None,
        }
    }

    fn hud(&self, data: &[i32]) -> Vec<HudLine> {
        power_hud(data)
    }

    fn tick(&self, host: &mut dyn ServerHost, pos: [i32; 3], fields: &mut Fields) {
        if fields.items.len() < molecular::SLOT_COUNT {
            return;
        }
        let mut state = load(fields, molecular::MAX_PROGRESS, molecular::ENERGY_COST_PER_TICK as i32);
        charge(host, pos, &mut state, &mut fields.items[molecular::SLOT_BATTERY]);
        let target = item_id(host, &fields.items[molecular::SLOT_TARGET]);
        let target = fields.items[molecular::SLOT_TARGET].is_some().then_some(target);
        let damageable = fields.items[molecular::SLOT_TARGET]
            .as_ref()
            .is_some_and(|stack| host.max_damage(stack.item()).is_some_and(|max| max > 0));
        let names: Vec<String> = (molecular::SLOT_MODULE_1..=molecular::SLOT_NANOCOATING)
            .map(|slot| item_id(host, &fields.items[slot]))
            .collect();
        let modules: [Option<&str>; 4] =
            std::array::from_fn(|index| (!names[index].is_empty()).then_some(names[index].as_str()));
        let empty = fields.items[molecular::SLOT_OUTPUT].is_none();
        let can = molecular::can_process(target.as_deref(), damageable, empty, i64::from(state.energy), &modules);
        if state.tick(can, 1) == TickOutcome::Completed {
            let applied = molecular::applied_upgrades(target.as_deref(), damageable, &modules);
            let mut result = fields.items[molecular::SLOT_TARGET].clone();
            if let Some(stack) = result.as_mut() {
                let _ = stack.set_count(1);
                let added: Vec<(&str, u32)> =
                    applied.iter().map(|(_, upgrade)| (upgrade.enchantment, upgrade.level as u32)).collect();
                enchant(stack, &added);
            }
            for (slot, _) in applied {
                shrink(&mut fields.items[slot]);
            }
            shrink(&mut fields.items[molecular::SLOT_TARGET]);
            fields.items[molecular::SLOT_OUTPUT] = result;
            if let Some(level) = level_in_place(host) {
                sound(host, level, "minecraft:block.beacon.activate", pos, 0.85, 1.5);
                sound(host, level, "minecraft:block.amethyst_block.resonate", pos, 0.75, 1.3);
                particles(host, level, "minecraft:enchant", center(pos, 0.7), [0.3, 0.2, 0.3], 0.5, 16);
                particles(host, level, "minecraft:electric_spark", center(pos, 0.7), [0.2, 0.1, 0.2], 0.04, 6);
            }
        }
        store(fields, &state);
    }
}

#[cfg(test)]
mod proc_machines_rules {
    use super::*;

    #[test]
    fn bioreactor_recipes_match_java() {
        assert_eq!(
            bioreactor_product("sandstorm:sandworm_chitin", "sandstorm:heavy_sap_bottle"),
            Some("sandstorm:chitosan_extract")
        );
        assert_eq!(
            bioreactor_product("sandstorm:mineral_salt", "sandstorm:potable_water_bottle"),
            Some("sandstorm:trehalose_sugar")
        );
        assert_eq!(bioreactor_product("sandstorm:mineral_salt", "sandstorm:raw_silicon"), None);
        assert!(returns_bottle("sandstorm:brackish_water_bottle"));
        assert!(!returns_bottle("sandstorm:raw_silicon"));
    }

    #[test]
    fn carbon_extractor_settings_and_combustion() {
        assert_eq!(extractor_settings(false), (1200, 20));
        assert_eq!(extractor_settings(true), (4800, 35));
        assert!(is_combustion_source("minecraft:lava", false));
        assert!(!is_combustion_source("minecraft:campfire", false));
        assert!(is_combustion_source("minecraft:campfire", true));
        let positions = combustion_positions();
        assert_eq!(positions.len(), 25);
        assert!(positions.contains(&[0, -1, 0]));
        assert!(!positions.contains(&[0, 1, 0]));
    }

    #[test]
    fn enchantments_keep_the_highest_level() {
        let current = vec![("minecraft:sharpness".to_owned(), 5)];
        let merged = merged_enchantments(&current, &[("minecraft:sharpness", 3), ("minecraft:mending", 1)]);
        assert_eq!(merged, vec![("minecraft:sharpness".to_owned(), 5), ("minecraft:mending".to_owned(), 1)]);
    }

    #[test]
    fn module_item_lists_match_the_upgrade_table() {
        assert_eq!(OVERCLOCK_ITEMS.len() + COATING_ITEMS.len(), molecular::UPGRADES.len());
        for item in OVERCLOCK_ITEMS {
            assert_eq!(molecular::upgrade_for_item(item).unwrap().slot_type, molecular::ModuleSlotType::Overclock);
        }
        for item in COATING_ITEMS {
            assert_eq!(molecular::upgrade_for_item(item).unwrap().slot_type, molecular::ModuleSlotType::Nanocoating);
        }
    }
}
