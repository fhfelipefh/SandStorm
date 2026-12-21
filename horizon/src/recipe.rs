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
