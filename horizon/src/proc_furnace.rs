use crate::machine::{MachineState, TickOutcome, fuel_energy};
use crate::proc_common::{Machine, count, item_id, level_in_place, particles, read_int, shrink, sound, center, write_int};
use crate::proc_power::draw_power;
use mod_api::item::containers::ModBlockEntityFields as Fields;
use mod_api::{Identifier, ItemKey, ItemStack, RecipeInput, ServerHost};

pub const INPUT: usize = 0;
pub const FUEL: usize = 1;
pub const RESULT: usize = 2;
pub const DECAY: i32 = 2;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Burn {
    pub lit: i32,
    pub duration: i32,
    pub progress: i32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BurnStep {
    pub consumed_fuel: bool,
    pub crafted: bool,
}

impl Burn {
    pub fn step(&mut self, can_cook: bool, fuel_time: i32, total: i32, turbo: bool) -> BurnStep {
        let mut step = BurnStep::default();
        if turbo && self.lit > 0 && self.progress > 0 && self.progress < total - 1 {
            self.progress += 1;
        }
        if self.lit > 0 {
            self.lit -= 1;
        }
        if self.lit == 0 && can_cook && fuel_time > 0 {
            self.lit = fuel_time;
            self.duration = fuel_time;
            step.consumed_fuel = true;
        }
        if self.lit > 0 && can_cook {
            self.progress += 1;
            if self.progress >= total {
                self.progress = 0;
                step.crafted = true;
            }
        } else if self.lit > 0 {
            self.progress = 0;
        } else if self.progress > 0 {
            self.progress = (self.progress - DECAY).clamp(0, total);
        }
        step
    }
}

#[derive(Clone, Copy)]
pub struct SolidFurnace {
    pub name: &'static str,
    pub fuel_factor: i32,
    pub turbo: bool,
}

pub const SOLID_FURNACES: [SolidFurnace; 3] = [
    SolidFurnace { name: "sandstone_furnace", fuel_factor: 1, turbo: false },
    SolidFurnace { name: "insulated_furnace", fuel_factor: 2, turbo: false },
    SolidFurnace { name: "steel_furnace", fuel_factor: 2, turbo: true },
];

struct Smelt {
    output: ItemStack,
    time: i32,
    experience: f32,
}

fn smelt(host: &mut dyn ServerHost, input: &Option<ItemStack>, recipe_types: &[&str]) -> Option<Smelt> {
    let level = level_in_place(host)?;
    let input = input.clone()?;
    recipe_types.iter().find_map(|kind| {
        let kind = Identifier::parse(kind).ok()?;
        let found = level.recipe_for(host, &kind, &RecipeInput::Single(input.clone())).ok()??;
        let time = i32::try_from(found.processing_time).unwrap_or(200).max(1);
        Some(Smelt { output: found.output, time, experience: found.experience })
    })
}

fn accepts(host: &dyn mod_api::Host, slot: &Option<ItemStack>, output: &ItemStack) -> bool {
    match slot {
        None => true,
        Some(held) => {
            held.is_stackable_with(output) && held.count() + output.count() <= host.max_stack_size(held.item()).unwrap_or(64)
        }
    }
}

fn deliver(slot: &mut Option<ItemStack>, output: ItemStack) {
    match slot {
        Some(held) => {
            let _ = held.grow(output.count());
        }
        None => *slot = Some(output),
    }
}

impl Machine for SolidFurnace {
    fn name(&self) -> &'static str {
        self.name
    }

    fn tick(&self, host: &mut dyn ServerHost, pos: [i32; 3], fields: &mut Fields) {
        if fields.items.len() <= RESULT {
            return;
        }
        let mut burn = Burn {
            lit: read_int(&fields.nbt, "lit_time_remaining"),
            duration: read_int(&fields.nbt, "lit_total_time"),
            progress: read_int(&fields.nbt, "cooking_time_spent"),
        };
        let recipe = if fields.items[INPUT].is_some() { smelt(host, &fields.items[INPUT], &["minecraft:smelting"]) } else { None };
        let can_cook = recipe.as_ref().is_some_and(|smelt| accepts(host, &fields.items[RESULT], &smelt.output));
        let total = recipe.as_ref().map_or(200, |smelt| smelt.time);
        let fuel = fields.items[FUEL].as_ref().map(ItemStack::item);
        let fuel_time = fuel.and_then(|key: ItemKey| host.item_burn_time(key)).unwrap_or(0) * self.fuel_factor;
        let was_lit = burn.lit > 0;
        let step = burn.step(can_cook, fuel_time, total, self.turbo);
        if step.consumed_fuel {
            let remainder = fields.items[FUEL].as_ref().and_then(|stack| host.item_crafting_remainder(stack));
            shrink(&mut fields.items[FUEL]);
            if count(&fields.items[FUEL]) == 0 {
                fields.items[FUEL] = remainder;
            }
        }
        if step.crafted {
            if let Some(recipe) = recipe {
                shrink(&mut fields.items[INPUT]);
                deliver(&mut fields.items[RESULT], recipe.output);
                let stored = read_int(&fields.nbt, crate::gap_furnace::STORED_XP);
                let gained = stored.saturating_add(crate::gap_furnace::milli(recipe.experience));
                write_int(&mut fields.nbt, crate::gap_furnace::STORED_XP, gained);
            }
        }
        if was_lit != (burn.lit > 0) {
            host.set_block_property(pos, "lit", if burn.lit > 0 { "true" } else { "false" });
        }
        write_int(&mut fields.nbt, "lit_time_remaining", burn.lit);
        write_int(&mut fields.nbt, "lit_total_time", burn.duration);
        write_int(&mut fields.nbt, "cooking_time_spent", burn.progress);
        fields.data = vec![burn.lit, burn.duration, burn.progress, total];
    }
}

pub const ARC_INPUT: usize = 0;
pub const ARC_OUTPUT: usize = 1;
pub const ARC_BATTERY: usize = 2;
pub const ARC_MAX_PROGRESS: i32 = 80;
pub const ARC_ENERGY_COST: i32 = 12;

pub struct ElectricArcFurnace;

impl Machine for ElectricArcFurnace {
    fn name(&self) -> &'static str {
        "electric_arc_furnace"
    }

    fn admits(&self, slot: usize, _: ItemKey) -> Option<bool> {
        (slot == ARC_OUTPUT).then_some(false)
    }

    fn hud(&self, data: &[i32]) -> Vec<crate::proc_common::HudLine> {
        crate::proc_machines::power_hud(data)
    }

    fn tick(&self, host: &mut dyn ServerHost, pos: [i32; 3], fields: &mut Fields) {
        if fields.items.len() <= ARC_BATTERY {
            return;
        }
        let mut state = MachineState::new(ARC_MAX_PROGRESS);
        state.energy_cost_per_tick = ARC_ENERGY_COST;
        state.energy = read_int(&fields.nbt, "energy");
        state.progress = read_int(&fields.nbt, "progress");
        draw_power(host, pos, &mut state);
        let battery = item_id(host, &fields.items[ARC_BATTERY]);
        if state.absorb_fuel(fuel_energy(&battery)) {
            shrink(&mut fields.items[ARC_BATTERY]);
        }
        let recipe = if fields.items[ARC_INPUT].is_some() {
            smelt(host, &fields.items[ARC_INPUT], &["minecraft:smelting", "minecraft:blasting"])
        } else {
            None
        };
        let can = recipe.as_ref().is_some_and(|smelt| accepts(host, &fields.items[ARC_OUTPUT], &smelt.output));
        let was_processing = state.is_processing();
        if state.tick(can, 1) == TickOutcome::Completed {
            if let Some(recipe) = recipe {
                shrink(&mut fields.items[ARC_INPUT]);
                deliver(&mut fields.items[ARC_OUTPUT], recipe.output);
                if let Some(level) = level_in_place(host) {
                    sound(host, level, "minecraft:block.furnace.fire_crackle", pos, 0.75, 1.0);
                    particles(host, level, "minecraft:electric_spark", center(pos, 0.7), [0.2, 0.1, 0.2], 0.05, 6);
                    particles(host, level, "minecraft:smoke", center(pos, 0.9), [0.1, 0.1, 0.1], 0.02, 4);
                }
            }
        }
        if was_processing != state.is_processing() {
            host.set_block_property(pos, "lit", if state.is_processing() { "true" } else { "false" });
        }
        write_int(&mut fields.nbt, "energy", state.energy);
        write_int(&mut fields.nbt, "progress", state.progress);
        fields.data = vec![state.energy, state.max_energy, state.progress, state.max_progress];
    }
}

#[cfg(test)]
mod proc_furnace_rules {
    use super::*;

    #[test]
    fn a_furnace_lights_cooks_and_completes() {
        let mut burn = Burn::default();
        let first = burn.step(true, 1600, 200, false);
        assert!(first.consumed_fuel);
        assert_eq!((burn.lit, burn.progress), (1600, 1));
        let crafted = (1..200).filter(|_| burn.step(true, 1600, 200, false).crafted).count();
        assert_eq!(crafted, 1);
        assert_eq!(burn.progress, 0);
    }

    #[test]
    fn steel_furnaces_cook_twice_as_fast() {
        let mut burn = Burn::default();
        let ticks = (1..).find(|_| burn.step(true, 3200, 200, true).crafted).unwrap();
        assert!(ticks <= 102, "{ticks}");
    }

    #[test]
    fn progress_decays_when_the_fire_dies_and_resets_without_a_recipe() {
        let mut burn = Burn { lit: 1, duration: 10, progress: 50 };
        burn.step(true, 0, 200, false);
        assert_eq!(burn.progress, 48);
        let mut lit = Burn { lit: 100, duration: 100, progress: 50 };
        lit.step(false, 100, 200, false);
        assert_eq!(lit.progress, 0);
    }

    #[test]
    fn no_fuel_is_wasted_without_something_to_cook() {
        let mut burn = Burn::default();
        assert!(!burn.step(false, 1600, 200, false).consumed_fuel);
        assert_eq!(burn.lit, 0);
    }

    #[test]
    fn insulated_and_steel_furnaces_double_fuel() {
        let factors: Vec<i32> = SOLID_FURNACES.iter().map(|furnace| furnace.fuel_factor).collect();
        assert_eq!(factors, vec![1, 2, 2]);
    }
}
