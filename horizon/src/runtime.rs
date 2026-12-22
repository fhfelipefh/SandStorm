use crate::machine::{MachineState, TickOutcome, fuel_energy};
use crate::recipe::{Held, find_recipe};
use mod_api::{
    BlockEntityPart, BlockEntityTickEvent, BlockEntityTicksEvent, BlockPart, CanPlaceItemEvent, Compound, Host, Identifier, ItemKey, ItemStack,
    ServerHost, Tag,
};

#[derive(Clone, Copy)]
pub struct MachineConfig {
    pub name: &'static str,
    pub max_progress: i32,
    pub input0: usize,
    pub input1: Option<usize>,
    pub output: usize,
    pub battery: usize,
}

pub struct MachinePart {
    config: MachineConfig,
    block: String,
}

impl MachinePart {
    pub fn new(config: MachineConfig) -> Self {
        Self { block: format!("sandstorm:{}", config.name), config }
    }
}

fn read_int(nbt: &Compound, key: &str) -> i32 {
    match nbt.get(&key.into()) {
        Some(Tag::Int(value)) => *value,
        _ => 0,
    }
}

fn write_int(nbt: &mut Compound, key: &str, value: i32) {
    nbt.insert(key.into(), Tag::Int(value));
}

fn describe(host: &dyn Host, stack: &Option<ItemStack>) -> Option<(String, u32)> {
    stack.as_ref().map(|stack| (stack.item().id(host), stack.count()))
}

fn as_held(entry: &Option<(String, u32)>) -> Option<Held<'_>> {
    entry.as_ref().map(|(item, count)| Held { item, count: *count })
}

#[mod_api::horizon_part]
impl BlockPart for MachinePart {}

#[mod_api::horizon_part]
impl BlockEntityPart for MachinePart {
    fn can_place_item(&self, event: &mut CanPlaceItemEvent<'_>) -> Option<bool> {
        Some(crate::containers::allows(self.config.name, event.slot as usize, event.stack.item()))
    }

    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        if event.block == self.block {
            event.ticks = true;
        }
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let config = self.config;
        let fields = &mut *event.entity;
        if fields.items.len() <= config.battery {
            return;
        }

        let mut state = MachineState::new(config.max_progress);
        state.energy = read_int(&fields.nbt, "energy");
        state.progress = read_int(&fields.nbt, "progress");

        let battery = describe(host, &fields.items[config.battery]);
        if let Some((item, _)) = &battery {
            if state.absorb_fuel(fuel_energy(item)) {
                let spent = fields.items[config.battery].take().and_then(|stack| stack.shrink(1));
                fields.items[config.battery] = spent;
            }
        }

        let in0 = describe(host, &fields.items[config.input0]);
        let in1 = config.input1.and_then(|slot| describe(host, &fields.items[slot]));
        let out = describe(host, &fields.items[config.output]);
        let max_stack = |item: &str| {
            Identifier::parse(item)
                .ok()
                .and_then(|id| host.item_key(&id))
                .and_then(|key| host.max_stack_size(key))
                .unwrap_or(64)
        };
        let recipe = find_recipe(config.name, as_held(&in0), as_held(&in1), as_held(&out), max_stack);

        let outcome = state.tick(recipe.is_some(), 1);
        if outcome == TickOutcome::Completed {
            if let Some(recipe) = recipe {
                consume_input(&mut fields.items[config.input0], recipe.slot0.is_empty());
                if let Some(slot) = config.input1 {
                    consume_input(&mut fields.items[slot], recipe.slot1.is_empty());
                }
                let produced = Identifier::parse(recipe.output.item).ok().and_then(|id| host.item_key(&id));
                deliver_output(&mut fields.items[config.output], produced, recipe.output.count);
            }
        }

        write_int(&mut fields.nbt, "energy", state.energy);
        write_int(&mut fields.nbt, "progress", state.progress);
    }
}

fn consume_input(slot: &mut Option<ItemStack>, ignored: bool) {
    if ignored {
        return;
    }
    *slot = slot.take().and_then(|stack| stack.shrink(1));
}

fn deliver_output(slot: &mut Option<ItemStack>, produced: Option<ItemKey>, count: u32) {
    match slot {
        Some(stack) => {
            let _ = stack.grow(count);
        }
        None => {
            if let Some(key) = produced {
                *slot = ItemStack::new(key, count);
            }
        }
    }
}

pub struct ChemicalRefineryPart {
    block: String,
}

impl ChemicalRefineryPart {
    pub fn new() -> Self {
        Self { block: "sandstorm:chemical_refinery".to_owned() }
    }
}

#[mod_api::horizon_part]
impl BlockPart for ChemicalRefineryPart {}

#[mod_api::horizon_part]
impl BlockEntityPart for ChemicalRefineryPart {
    fn can_place_item(&self, event: &mut CanPlaceItemEvent<'_>) -> Option<bool> {
        Some(crate::containers::allows("chemical_refinery", event.slot as usize, event.stack.item()))
    }

    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        if event.block == self.block {
            event.ticks = true;
        }
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        use crate::chemical_refinery as refinery;
        let fields = &mut *event.entity;
        if fields.items.len() <= refinery::OUTPUT_SLOT {
            return;
        }
        let mut state = MachineState::new(refinery::MAX_PROGRESS);
        state.energy = read_int(&fields.nbt, "energy");
        state.progress = read_int(&fields.nbt, "progress");

        let battery = describe(host, &fields.items[refinery::BATTERY_SLOT]);
        if let Some((item, _)) = &battery {
            if state.absorb_fuel(fuel_energy(item)) {
                let spent = fields.items[refinery::BATTERY_SLOT].take().and_then(|stack| stack.shrink(1));
                fields.items[refinery::BATTERY_SLOT] = spent;
            }
        }

        let salt = describe(host, &fields.items[refinery::SALT_SLOT]);
        let fluid = describe(host, &fields.items[refinery::FLUID_SLOT]);
        let cartridge = describe(host, &fields.items[refinery::CARTRIDGE_SLOT]);
        let out = describe(host, &fields.items[refinery::OUTPUT_SLOT]);
        fn to_held(entry: &Option<(String, u32)>) -> Option<refinery::Held<'_>> {
            entry.as_ref().map(|(item, count)| refinery::Held { item, count: *count })
        }
        let max_stack = |item: &str| {
            Identifier::parse(item)
                .ok()
                .and_then(|id| host.item_key(&id))
                .and_then(|key| host.max_stack_size(key))
                .unwrap_or(64)
        };
        let can = refinery::can_process(to_held(&salt), to_held(&fluid), to_held(&cartridge), to_held(&out), max_stack);
        let produced = Identifier::parse(refinery::OUTPUT_ITEM).ok().and_then(|id| host.item_key(&id));

        if state.tick(can, 1) == TickOutcome::Completed {
            for slot in [refinery::SALT_SLOT, refinery::FLUID_SLOT, refinery::CARTRIDGE_SLOT] {
                consume_input(&mut fields.items[slot], false);
            }
            deliver_output(&mut fields.items[refinery::OUTPUT_SLOT], produced, 1);
        }
        write_int(&mut fields.nbt, "energy", state.energy);
        write_int(&mut fields.nbt, "progress", state.progress);
    }
}

pub struct HydroponicPart {
    block: String,
}

impl HydroponicPart {
    pub fn new() -> Self {
        Self { block: "sandstorm:hydroponic_chamber".to_owned() }
    }
}

#[mod_api::horizon_part]
impl BlockPart for HydroponicPart {}

#[mod_api::horizon_part]
impl BlockEntityPart for HydroponicPart {
    fn can_place_item(&self, event: &mut CanPlaceItemEvent<'_>) -> Option<bool> {
        Some(crate::containers::allows("hydroponic_chamber", event.slot as usize, event.stack.item()))
    }

    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        if event.block == self.block {
            event.ticks = true;
        }
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        use crate::hydroponic as hydro;
        let fields = &mut *event.entity;
        if fields.items.len() <= hydro::BYPRODUCT_SLOT {
            return;
        }
        let inside_dome = false;
        let mut state = MachineState::new(hydro::MAX_PROGRESS);
        state.energy = read_int(&fields.nbt, "energy");
        state.progress = read_int(&fields.nbt, "progress");

        let seed = describe(host, &fields.items[hydro::SEED_SLOT]);
        let water = describe(host, &fields.items[hydro::WATER_SLOT]);
        let nutrient = describe(host, &fields.items[hydro::NUTRIENT_SLOT]);
        let harvest_slot = describe(host, &fields.items[hydro::HARVEST_SLOT]);
        let byproduct_slot = describe(host, &fields.items[hydro::BYPRODUCT_SLOT]);
        fn held(entry: &Option<(String, u32)>) -> Option<hydro::Held<'_>> {
            entry.as_ref().map(|(item, count)| hydro::Held { item, count: *count })
        }
        let max_stack = |item: &str| {
            Identifier::parse(item)
                .ok()
                .and_then(|id| host.item_key(&id))
                .and_then(|key| host.max_stack_size(key))
                .unwrap_or(64)
        };
        let can = hydro::can_process(
            held(&seed), held(&water), held(&nutrient), held(&harvest_slot), held(&byproduct_slot),
            inside_dome, max_stack,
        );
        let harvest = seed.as_ref().and_then(|(item, _)| hydro::harvest(item, inside_dome));
        let byproduct = water.as_ref().map(|(item, _)| hydro::byproduct(item));

        state.progress = hydro::effective_progress_step(state.progress > 0, inside_dome, state.progress, state.max_progress);
        let outcome = state.tick(can, 1);
        if outcome == TickOutcome::Completed {
            if let (Some(harvest), Some(byproduct)) = (harvest, byproduct) {
                for slot in [hydro::SEED_SLOT, hydro::WATER_SLOT, hydro::NUTRIENT_SLOT] {
                    consume_input(&mut fields.items[slot], false);
                }
                let harvest_key = Identifier::parse(harvest.item).ok().and_then(|id| host.item_key(&id));
                let byproduct_key = Identifier::parse(byproduct.item).ok().and_then(|id| host.item_key(&id));
                deliver_output(&mut fields.items[hydro::HARVEST_SLOT], harvest_key, harvest.count);
                deliver_output(&mut fields.items[hydro::BYPRODUCT_SLOT], byproduct_key, byproduct.count);
            }
        }
        write_int(&mut fields.nbt, "energy", state.energy);
        write_int(&mut fields.nbt, "progress", state.progress);
    }
}

pub struct DesalinationPart {
    block: String,
}

impl DesalinationPart {
    pub fn new() -> Self {
        Self { block: "sandstorm:desalination_filter".to_owned() }
    }
}

#[mod_api::horizon_part]
impl BlockPart for DesalinationPart {}

#[mod_api::horizon_part]
impl BlockEntityPart for DesalinationPart {
    fn can_place_item(&self, event: &mut CanPlaceItemEvent<'_>) -> Option<bool> {
        Some(crate::containers::allows("desalination_filter", event.slot as usize, event.stack.item()))
    }

    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        if event.block == self.block {
            event.ticks = true;
        }
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        use crate::desalination as desal;
        let fields = &mut *event.entity;
        if fields.items.len() <= desal::CARTRIDGE_SLOT {
            return;
        }
        let mut state = MachineState::new(desal::MAX_PROGRESS);
        state.energy = read_int(&fields.nbt, "energy");
        state.progress = read_int(&fields.nbt, "progress");
        let mut tanks = desal::Tanks::default();
        tanks.set_water_input(read_int(&fields.nbt, "water_input"));
        tanks.set_water_output(read_int(&fields.nbt, "water_output"));

        let battery = describe(host, &fields.items[desal::BATTERY_SLOT]);
        if let Some((item, _)) = &battery {
            if state.absorb_fuel(fuel_energy(item)) {
                let spent = fields.items[desal::BATTERY_SLOT].take().and_then(|stack| stack.shrink(1));
                fields.items[desal::BATTERY_SLOT] = spent;
            }
        }

        let bottle = describe(host, &fields.items[desal::BOTTLE_SLOT]);
        let water_out = describe(host, &fields.items[desal::WATER_OUTPUT_SLOT]);
        let salt_out = describe(host, &fields.items[desal::SALT_OUTPUT_SLOT]);
        let cartridge = describe(host, &fields.items[desal::CARTRIDGE_SLOT]);
        fn held(entry: &Option<(String, u32)>) -> Option<desal::Held<'_>> {
            entry.as_ref().map(|(item, count)| desal::Held { item, count: *count })
        }
        let max_stack = |item: &str| {
            Identifier::parse(item)
                .ok()
                .and_then(|id| host.item_key(&id))
                .and_then(|key| host.max_stack_size(key))
                .unwrap_or(64)
        };
        let can = desal::has_filter_cartridge(held(&cartridge))
            && tanks.can_process(held(&bottle), held(&water_out), held(&salt_out), max_stack);
        let water_key = Identifier::parse("sandstorm:potable_water_bottle").ok().and_then(|id| host.item_key(&id));
        let salt_key = Identifier::parse("sandstorm:mineral_salt").ok().and_then(|id| host.item_key(&id));

        if state.tick(can, 1) == TickOutcome::Completed {
            if tanks.consume_for_cycle() {
                consume_input(&mut fields.items[desal::BOTTLE_SLOT], false);
            }
            deliver_output(&mut fields.items[desal::WATER_OUTPUT_SLOT], water_key, 1);
            deliver_output(&mut fields.items[desal::SALT_OUTPUT_SLOT], salt_key, desal::SALT_PER_CYCLE);
        }
        write_int(&mut fields.nbt, "energy", state.energy);
        write_int(&mut fields.nbt, "progress", state.progress);
        write_int(&mut fields.nbt, "water_input", tanks.water_input());
        write_int(&mut fields.nbt, "water_output", tanks.water_output());
    }
}
