use crate::recipes_data::RECIPES;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Stack {
    pub item: &'static str,
    pub count: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Recipe {
    pub machine: &'static str,
    pub output: Stack,
    pub slot0: &'static [Stack],
    pub slot1: &'static [Stack],
    pub energy_cost: u32,
    pub process_ticks: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Held<'a> {
    pub item: &'a str,
    pub count: u32,
}

impl Recipe {
    fn slot_accepts(options: &[Stack], held: Option<Held<'_>>) -> bool {
        if options.is_empty() {
            return true;
        }
        held.is_some_and(|held| options.iter().any(|option| option.item == held.item && held.count >= option.count))
    }

    pub fn accepts(&self, in0: Option<Held<'_>>, in1: Option<Held<'_>>) -> bool {
        Self::slot_accepts(self.slot0, in0) && Self::slot_accepts(self.slot1, in1)
    }

    pub fn output_fits(&self, out: Option<Held<'_>>, max_stack: impl Fn(&str) -> u32) -> bool {
        match out {
            None => true,
            Some(held) => {
                held.item == self.output.item && held.count + self.output.count <= max_stack(held.item)
            }
        }
    }
}

pub fn recipes_for(machine: &str) -> impl Iterator<Item = &'static Recipe> + '_ {
    let key = if machine.contains(':') { machine.to_owned() } else { format!("sandstorm:{machine}") };
    RECIPES.iter().filter(move |recipe| recipe.machine == key)
}

pub fn find_recipe(
    machine: &str,
    in0: Option<Held<'_>>,
    in1: Option<Held<'_>>,
    out: Option<Held<'_>>,
    max_stack: impl Fn(&str) -> u32 + Copy,
) -> Option<&'static Recipe> {
    recipes_for(machine).find(|recipe| {
        let consumes_something = !recipe.slot0.is_empty() || !recipe.slot1.is_empty();
        consumes_something && recipe.accepts(in0, in1) && recipe.output_fits(out, max_stack)
    })
}

macro_rules! printed {
    ($slot0:expr, $slot1:expr, $output:literal, $count:literal) => {
        Recipe {
            machine: "sandstorm:printer_3d",
            output: Stack { item: $output, count: $count },
            slot0: $slot0,
            slot1: $slot1,
            energy_cost: 10,
            process_ticks: 100,
        }
    };
}

const fn one(item: &'static str) -> Stack {
    Stack { item, count: 1 }
}

const SILICON: &[Stack] = &[one("sandstorm:raw_silicon")];
const FILLER: &[Stack] = &[one("sandstorm:raw_silicon"), one("sandstorm:scrap_metal")];
const ACTUATOR: &[Stack] = &[one("sandstorm:nano_actuator")];
const GLASSES: &[Stack] = &[one("minecraft:glass"), one("minecraft:glass_pane")];
const FIBERGLASS: &[Stack] = &[one("sandstorm:fiberglass")];
const COPPER: &[Stack] = &[one("minecraft:copper_ingot")];

static PRINTER_BLOCK: [Recipe; 16] = [
    printed!(&[one("sandstorm:silicon_wafer")], &[one("sandstorm:electric_component")], "sandstorm:geological_scanner", 1),
    printed!(&[one("sandstorm:scrap_metal")], &[one("sandstorm:scrap_metal")], "sandstorm:structural_plate", 1),
    printed!(&[one("sandstorm:circuit_board")], &[one("sandstorm:silicon_wafer")], "sandstorm:field_probe", 1),
    printed!(&[one("sandstorm:scrap_metal")], &[one("sandstorm:electric_component")], "sandstorm:repair_tool", 1),
    printed!(&[one("sandstorm:scrap_metal")], &[one("sandstorm:silicon_wafer")], "sandstorm:circuit_mount", 1),
    printed!(&[one("sandstorm:scrap_metal")], &[one("sandstorm:mineral_salt")], "sandstorm:pressure_seal", 1),
    printed!(&[one("sandstorm:silicon_wafer")], FILLER, "sandstorm:circuit_board", 1),
    printed!(&[one("sandstorm:circuit_board")], ACTUATOR, "sandstorm:plasma_rifle", 1),
    printed!(SILICON, SILICON, "sandstorm:electric_component", 1),
    printed!(&[one("sandstorm:titanium_chitin_composite")], &[one("sandstorm:pressure_seal")], "sandstorm:hypo_injector", 1),
    printed!(GLASSES, GLASSES, "sandstorm:fiberglass", 2),
    printed!(GLASSES, &[], "sandstorm:fiberglass", 1),
    printed!(FIBERGLASS, ACTUATOR, "sandstorm:fiberglass_turbine_blade", 1),
    printed!(FIBERGLASS, FIBERGLASS, "sandstorm:fiberglass_corrugated_sheet", 2),
    printed!(COPPER, FILLER, "sandstorm:copper_coil", 1),
    printed!(&[one("sandstorm:scrap_metal")], COPPER, "sandstorm:copper_coil", 1),
];

pub fn find_printer_recipe(
    in0: Option<Held<'_>>,
    in1: Option<Held<'_>>,
    out: Option<Held<'_>>,
    max_stack: impl Fn(&str) -> u32 + Copy,
) -> Option<&'static Recipe> {
    PRINTER_BLOCK.iter().find(|recipe| {
        (!recipe.slot1.is_empty() || in1.is_none()) && recipe.accepts(in0, in1) && recipe.output_fits(out, max_stack)
    })
}

pub fn machines() -> Vec<&'static str> {
    let mut ids: Vec<&'static str> = RECIPES.iter().map(|recipe| recipe.machine).collect();
    ids.sort_unstable();
    ids.dedup();
    ids
}

#[cfg(test)]
mod tests {
    use super::*;

    fn held(item: &str, count: u32) -> Option<Held<'_>> {
        Some(Held { item, count })
    }

    fn stack_limit(item: &str) -> u32 {
        match item {
            "sandstorm:plasma_rifle" | "sandstorm:vibro_cryknife" => 1,
            _ => 64,
        }
    }

    #[test]
    fn printer_crafts_what_the_java_block_crafts() {
        let limit = |item: &str| match item {
            "sandstorm:plasma_rifle" | "sandstorm:hypo_injector" => 1,
            _ => 64,
        };
        let made = |in0: &str, in1: Option<&str>| {
            let second = in1.and_then(|item| held(item, 1));
            find_printer_recipe(held(in0, 1), second, None, limit).map(|recipe| (recipe.output.item, recipe.output.count))
        };
        assert_eq!(made("sandstorm:silicon_wafer", Some("sandstorm:scrap_metal")), Some(("sandstorm:circuit_board", 1)));
        assert_eq!(made("minecraft:glass", None), Some(("sandstorm:fiberglass", 1)));
        assert_eq!(made("minecraft:glass", Some("minecraft:glass_pane")), Some(("sandstorm:fiberglass", 2)));
        assert_eq!(made("minecraft:copper_ingot", Some("sandstorm:raw_silicon")), Some(("sandstorm:copper_coil", 1)));
        assert_eq!(made("sandstorm:scrap_metal", Some("minecraft:copper_ingot")), Some(("sandstorm:copper_coil", 1)));
        for (in0, in1, output) in [
            ("sandstorm:silicon_wafer", "sandstorm:electric_component", "sandstorm:geological_scanner"),
            ("sandstorm:circuit_board", "sandstorm:silicon_wafer", "sandstorm:field_probe"),
            ("sandstorm:scrap_metal", "sandstorm:electric_component", "sandstorm:repair_tool"),
            ("sandstorm:scrap_metal", "sandstorm:scrap_metal", "sandstorm:structural_plate"),
            ("sandstorm:scrap_metal", "sandstorm:silicon_wafer", "sandstorm:circuit_mount"),
            ("sandstorm:scrap_metal", "sandstorm:mineral_salt", "sandstorm:pressure_seal"),
        ] {
            assert_eq!(made(in0, Some(in1)), Some((output, 1)), "{in0} {in1}");
        }
        assert_eq!(made("sandstorm:raw_silicon", Some("minecraft:copper_ingot")), None);
        let full = held("sandstorm:plasma_rifle", 1);
        let rifle = find_printer_recipe(held("sandstorm:circuit_board", 1), held("sandstorm:nano_actuator", 1), full, limit);
        assert!(rifle.is_none());
    }

    #[test]
    fn recipe_counts_match_the_java_registry() {
        let expected = [
            ("atmospheric_carbon_extractor", 2),
            ("chemical_refinery", 1),
            ("desalination_filter", 1),
            ("dew_condenser", 2),
            ("hydroponic_chamber", 8),
            ("material_deconstructor", 66),
            ("megastructure_constructor", 4),
            ("molecular_modifier", 12),
            ("nanite_fabricator", 4),
            ("printer_3d", 13),
        ];
        for (machine, count) in expected {
            assert_eq!(recipes_for(machine).count(), count, "{machine}");
        }
        assert_eq!(machines().len(), expected.len());
    }

    #[test]
    fn printer_makes_a_circuit_board_from_wafer_and_silicon_or_scrap() {
        let wafer = held("sandstorm:silicon_wafer", 1);
        for filler in ["sandstorm:raw_silicon", "sandstorm:scrap_metal"] {
            let recipe = find_recipe("printer_3d", wafer, held(filler, 1), None, stack_limit).expect(filler);
            assert_eq!(recipe.output.item, "sandstorm:circuit_board");
            assert_eq!(recipe.energy_cost, 200);
            assert_eq!(recipe.process_ticks, 100);
        }
    }

    #[test]
    fn printer_rejects_an_unrelated_second_ingredient() {
        let wafer = held("sandstorm:silicon_wafer", 1);
        assert!(find_recipe("printer_3d", wafer, held("minecraft:dirt", 1), None, stack_limit).is_none());
        assert!(find_recipe("printer_3d", wafer, None, None, stack_limit).is_none());
    }

    #[test]
    fn printer_blocks_when_the_output_slot_holds_something_else() {
        let wafer = held("sandstorm:silicon_wafer", 1);
        let silicon = held("sandstorm:raw_silicon", 1);
        let other = held("minecraft:dirt", 1);
        assert!(find_recipe("printer_3d", wafer, silicon, other, stack_limit).is_none());
        let same = held("sandstorm:circuit_board", 63);
        assert!(find_recipe("printer_3d", wafer, silicon, same, stack_limit).is_some());
        let full = held("sandstorm:circuit_board", 64);
        assert!(find_recipe("printer_3d", wafer, silicon, full, stack_limit).is_none());
    }

    #[test]
    fn recipes_without_inputs_are_never_auto_selected() {
        assert!(find_recipe("atmospheric_carbon_extractor", None, None, None, stack_limit).is_none());
        let coal = recipes_for("atmospheric_carbon_extractor").next().unwrap();
        assert_eq!(coal.output.item, "minecraft:coal");
        assert_eq!(coal.energy_cost, 24_000);
    }

    #[test]
    fn dew_condenser_fills_a_glass_bottle_without_a_second_input() {
        let recipe = find_recipe("dew_condenser", held("minecraft:glass_bottle", 1), None, None, stack_limit).unwrap();
        assert_eq!(recipe.output.item, "sandstorm:potable_water_bottle");
        assert_eq!(recipe.energy_cost, 0);
        assert_eq!(recipe.process_ticks, 200);
    }

    #[test]
    fn bare_machine_names_resolve_to_the_sandstorm_namespace() {
        assert_eq!(recipes_for("printer_3d").count(), recipes_for("sandstorm:printer_3d").count());
        assert_eq!(recipes_for("unknown").count(), 0);
    }

    #[test]
    fn deconstructor_expands_all_copper_variants() {
        let copper = recipes_for("material_deconstructor")
            .filter(|recipe| recipe.output.item == "minecraft:copper_ingot")
            .count();
        assert_eq!(copper, 40);
    }

    #[test]
    fn every_recipe_item_is_namespaced() {
        for recipe in RECIPES {
            for stack in recipe.slot0.iter().chain(recipe.slot1).chain([&recipe.output]) {
                assert!(stack.item.contains(':'), "{}", stack.item);
                assert!(stack.count >= 1);
            }
        }
    }
}

#[cfg(test)]
mod machine_recipe_registry_test {
    use super::*;

    fn all(machine: &str) -> Vec<&'static Recipe> {
        recipes_for(machine).collect()
    }

    fn check(recipe: &Recipe, energy: u32, ticks: u32, slot0: usize, slot1: usize) {
        assert_eq!(recipe.energy_cost, energy);
        assert_eq!(recipe.process_ticks, ticks);
        assert_eq!(recipe.slot0.len(), slot0);
        assert_eq!(recipe.slot1.len(), slot1);
    }

    #[test]
    fn test_printer3_d_recipes() {
        let recipes = all("sandstorm:printer_3d");
        assert!(!recipes.is_empty());
        assert_eq!(recipes.len(), 13);
        let expected = [
            (200, 100, 1, 1),
            (200, 100, 1, 2),
            (200, 100, 1, 1),
            (200, 300, 1, 1),
            (200, 200, 1, 1),
            (200, 200, 1, 1),
            (150, 100, 1, 1),
            (150, 150, 1, 1),
            (150, 150, 1, 1),
            (100, 60, 2, 2),
            (180, 120, 1, 1),
            (120, 80, 1, 1),
            (150, 100, 1, 2),
        ];
        for (recipe, (energy, ticks, s0, s1)) in recipes.iter().zip(expected) {
            check(recipe, energy, ticks, s0, s1);
        }
    }

    #[test]
    fn test_nanite_fabricator_recipes() {
        let recipes = all("sandstorm:nanite_fabricator");
        assert!(!recipes.is_empty());
        assert_eq!(recipes.len(), 4);
        check(recipes[0], 240, 120, 1, 2);
        check(recipes[1], 240, 120, 1, 2);
        check(recipes[2], 240, 1200, 1, 1);
        check(recipes[3], 200, 100, 1, 1);
    }

    #[test]
    fn test_molecular_modifier_recipes() {
        let recipes = all("sandstorm:molecular_modifier");
        assert!(!recipes.is_empty());
        assert_eq!(recipes.len(), 12);
        for recipe in recipes {
            assert_eq!(recipe.energy_cost, 500);
            assert_eq!(recipe.process_ticks, 50);
            assert!(!recipe.slot0.is_empty());
            assert_eq!(recipe.slot1.len(), 1);
        }
    }

    #[test]
    fn test_desalination_filter_recipes() {
        let recipes = all("sandstorm:desalination_filter");
        assert!(!recipes.is_empty());
        assert_eq!(recipes.len(), 1);
        check(recipes[0], 80, 80, 2, 1);
    }

    #[test]
    fn test_atmospheric_carbon_extractor_recipes() {
        let recipes = all("sandstorm:atmospheric_carbon_extractor");
        assert!(!recipes.is_empty());
        assert_eq!(recipes.len(), 2);
        check(recipes[0], 24000, 1200, 0, 0);
        check(recipes[1], 168000, 4800, 1, 0);
    }

    #[test]
    fn test_unknown_machine_recipes() {
        assert!(all("sandstorm:unknown").is_empty());
    }
}
