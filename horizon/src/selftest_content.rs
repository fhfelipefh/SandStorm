use crate::selftest_core::{Scenario, at, new_stack, placed, same};
use crate::selftest_recipe_ids::{OVERRIDES, SANDSTORM};
use mod_api::{Identifier, ItemStack, RecipeInput, ServerHost};
use std::collections::HashSet;

const RECIPE_TYPES: [&str; 7] = [
    "minecraft:crafting",
    "minecraft:smelting",
    "minecraft:blasting",
    "minecraft:smoking",
    "minecraft:campfire_cooking",
    "minecraft:stonecutting",
    "minecraft:smithing",
];

const COMMANDS: &[(&str, &str)] = &[
    ("weather_start", "sandstorm weather start 600 0.5"),
    ("weather_stop", "sandstorm weather stop"),
    ("weather_toggle", "sandstorm toggle"),
    ("plants", "sandstorm plants 3 {pos}"),
    ("plants_strip", "sandstorm plants strip 3 {pos}"),
    ("plant_field", "sandstorm plant_field 3 {pos}"),
    ("build_clear_area", "sandstorm build clear_area 3"),
    ("debug_spawn", "sandstorm debug spawn cyber_hound"),
    ("debug_seismic", "sandstorm debug seismic"),
    ("debug_suit_refill", "sandstorm debug suit refill"),
    ("debug_suit_drain", "sandstorm debug suit drain"),
    ("debug_golem", "sandstorm debug golem"),
    ("debug_list", "sandstorm debug list"),
    ("claim_all", "sandstorm claim all"),
    ("terraformer_tier1", "sandstorm terraformer tier1"),
    ("auto_status", "sandstorm auto status"),
    ("sandworm_showcase", "sandstorm sandworm showcase 1"),
    ("build_bunker", "sandstorm_build_bunker"),
];

fn registry(index: usize) -> Scenario {
    let mut scenario = placed(index, "recipes_all_sandstorm_json_loaded");
    scenario.check(|host| {
        let mut loaded = HashSet::new();
        for kind in RECIPE_TYPES {
            for recipe in host.recipes_of_type(kind).iter() {
                loaded.insert(recipe.id.clone());
            }
        }
        let missing: Vec<&str> = SANDSTORM
            .iter()
            .copied()
            .filter(|name| !loaded.contains(&format!("sandstorm:{name}")))
            .collect();
        let got = if missing.is_empty() {
            "0".to_owned()
        } else {
            format!("{} missing: {}", missing.len(), missing.iter().take(20).copied().collect::<Vec<_>>().join(","))
        };
        same(&format!("missing of {} recipes", SANDSTORM.len()), "0".to_owned(), got)
    });
    scenario
}

fn overrides(index: usize) -> Scenario {
    let mut scenario = placed(index, "vanilla_recipe_overrides_use_ancient_data_core");
    scenario.check(|host| {
        let core = "sandstorm:ancient_data_core".to_owned();
        if new_stack(host, &core).is_none() {
            return Err("ancient_data_core: item vs none".to_owned());
        }
        let recipes = host.recipes_of_type("minecraft:crafting");
        let mut wrong = Vec::new();
        for name in OVERRIDES {
            let id = format!("minecraft:{name}");
            let Some(recipe) = recipes.iter().find(|recipe| recipe.id == id) else {
                wrong.push(format!("{name} absent"));
                continue;
            };
            let uses_core = recipe.ingredients.len() == 1
                && recipe.ingredients[0].items.contains(&core);
            let output: Vec<String> = recipe.results.iter().map(|stack| stack.item().id(host)).collect();
            if !uses_core || output != [id.clone()] {
                wrong.push(format!("{name} core={uses_core} out={output:?}"));
            }
        }
        let got = if wrong.is_empty() { "none".to_owned() } else { wrong.join(",") };
        same("wrong overrides", "none".to_owned(), got)
    });
    scenario
}

fn crafted(host: &mut dyn ServerHost, grid: [&str; 9]) -> String {
    let slots: Vec<Option<ItemStack>> =
        grid.iter().map(|id| if id.is_empty() { None } else { new_stack(host, id) }).collect();
    let (Some(level), Ok(kind)) = (host.level("minecraft:overworld"), Identifier::parse("minecraft:crafting")) else {
        return "no level".to_owned();
    };
    match level.recipe_for(host, &kind, &RecipeInput::Crafting { width: 3, height: 3, slots }) {
        Ok(Some(found)) => found.output.item().id(host),
        Ok(None) => "none".to_owned(),
        Err(error) => format!("{error:?}"),
    }
}

fn vanilla_patterns(index: usize) -> Scenario {
    let mut scenario = placed(index, "vanilla_tool_patterns_disabled");
    scenario.check(|host| {
        let iron = "minecraft:iron_ingot";
        let stick = "minecraft:stick";
        let sword = crafted(host, ["", iron, "", "", iron, "", "", stick, ""]);
        same("iron sword vanilla pattern", "none".to_owned(), sword)
    });
    scenario.check(|host| {
        let diamond = "minecraft:diamond";
        let stick = "minecraft:stick";
        let pick = crafted(host, [diamond, diamond, diamond, "", stick, "", "", stick, ""]);
        same("diamond pickaxe vanilla pattern", "none".to_owned(), pick)
    });
    scenario.check(|host| {
        let plank = "minecraft:oak_planks";
        let table = crafted(host, [plank, plank, "", plank, plank, "", "", "", ""]);
        same("crafting table control", "minecraft:crafting_table".to_owned(), table)
    });
    scenario
}

fn command(index: usize, name: &str, line: &str) -> Scenario {
    let mut scenario = placed(index, format!("command_{name}"));
    let pos = at(scenario.at);
    let line = line.replace("{pos}", &pos);
    scenario
        .wait(5)
        .command(format!("execute as @a[limit=1] in minecraft:overworld positioned {pos} run {line}"))
        .wait(40);
    scenario
}

fn storm_turbine(index: usize) -> Scenario {
    let mut scenario = placed(index, "turbine_gains_in_sandstorm");
    scenario
        .set([0, 0, 0], "sandstorm:storm_wind_turbine")
        .command("sandstorm weather start 1200 1.0")
        .wait(200);
    let pos = scenario.at;
    scenario.check(move |host| {
        let rate = crate::selftest_core::int(host, pos, "generation_rate").unwrap_or(-1);
        same("generation under full storm above 70", "true".to_owned(), if rate >= 70 { "true".to_owned() } else { rate.to_string() })
    });
    scenario.command("sandstorm weather stop").wait(20);
    scenario
}

pub fn batches() -> Vec<Vec<Scenario>> {
    let recipes = vec![registry(0), overrides(1), vanilla_patterns(2)];
    let mut all = vec![recipes, vec![storm_turbine(0)]];
    for (index, (name, line)) in COMMANDS.iter().enumerate() {
        all.push(vec![command(index, name, line)]);
    }
    all
}
