use crate::loot::Stack;
use mod_api::{BlockEdit, BlockRun, BlockState, HostBlockStates, ServerHost, StatePredicate};
use std::collections::HashMap;

#[derive(Default)]
pub struct Plan {
    pub cells: HashMap<[i32; 3], &'static str>,
    pub chests: Vec<([i32; 3], Vec<(i32, Stack)>)>,
    pub mobs: Vec<(&'static str, [f64; 3])>,
}

impl Plan {
    pub fn set(&mut self, pos: [i32; 3], block: &'static str) {
        self.cells.insert(pos, block);
    }

    pub fn get(&self, pos: [i32; 3]) -> Option<&'static str> {
        self.cells.get(&pos).copied()
    }

    pub fn is_air(&self, pos: [i32; 3]) -> bool {
        self.get(pos) == Some("minecraft:air")
    }

    pub fn is_solid(&self, pos: [i32; 3]) -> bool {
        self.get(pos).is_none_or(|block| {
            let name = block_name(block);
            !matches!(name, "minecraft:air" | "minecraft:cobweb" | "minecraft:snow" | "minecraft:redstone_wire" | "minecraft:glow_lichen" | "minecraft:ladder")
        })
    }

    pub fn chunk_cells(&self, chunk: [i32; 2]) -> impl Iterator<Item = (&[i32; 3], &&'static str)> {
        self.cells.iter().filter(move |(pos, _)| pos[0] >> 4 == chunk[0] && pos[2] >> 4 == chunk[1])
    }
}

pub fn block_name(state: &str) -> &str {
    state.split_once('[').map_or(state, |(name, _)| name)
}

pub fn fallback_name(state: &str) -> &str {
    match block_name(state) {
        "sandstorm:vault_door_dummy" => "sandstorm:vault_wall_panel",
        name => name,
    }
}

fn resolve(host: &mut dyn ServerHost, state: &str) -> Option<BlockState> {
    host.block_state_id(state).or_else(|| host.block_state_id(fallback_name(state)))
}

pub fn place<'a>(host: &mut dyn ServerHost, cells: impl Iterator<Item = (&'a [i32; 3], &'a &'static str)>) {
    let mut palette: Vec<BlockState> = Vec::new();
    let mut known: HashMap<&'static str, Option<u32>> = HashMap::new();
    let mut runs = Vec::new();
    for (pos, block) in cells {
        let index = *known.entry(block).or_insert_with(|| {
            let state = resolve(host, block)?;
            palette.push(state);
            Some(palette.len() as u32 - 1)
        });
        if let Some(index) = index {
            runs.push(BlockRun { x: pos[0], z: pos[2], y: pos[1], height: 1, surface: None, block: index, only: None });
        }
    }
    if !runs.is_empty() {
        let edited: Vec<[i32; 3]> = runs.iter().map(|run| [run.x, run.y, run.z]).collect();
        let _ = host.edit_blocks("minecraft:overworld", &BlockEdit { palette, filters: Vec::new(), runs });
        if let Some(level) = host.level("minecraft:overworld") {
            crate::gap2_world::settle(host, level, &edited);
        }
    }
}

pub fn air_filter(host: &mut dyn ServerHost) -> Option<StatePredicate> {
    let air = host.block_state_id("minecraft:air")?;
    StatePredicate::block(&host.block_states(), air.block(), &[]).ok()
}

pub fn place_columns(host: &mut dyn ServerHost, columns: &[crate::colossal_castle::Column], only_air: bool) {
    let filters: Vec<StatePredicate> = match (only_air, air_filter(host)) {
        (false, _) => Vec::new(),
        (true, Some(filter)) => vec![filter],
        (true, None) => return,
    };
    let only = only_air.then_some(0);
    let mut palette: Vec<BlockState> = Vec::new();
    let mut known: HashMap<&'static str, Option<u32>> = HashMap::new();
    let mut runs = Vec::new();
    for column in columns {
        let index = *known.entry(column.block).or_insert_with(|| {
            let state = resolve(host, column.block)?;
            palette.push(state);
            Some(palette.len() as u32 - 1)
        });
        if let Some(index) = index {
            runs.push(BlockRun { x: column.x, z: column.z, y: column.y, height: column.height, surface: None, block: index, only });
        }
    }
    if !runs.is_empty() {
        let edited: Vec<[i32; 3]> = runs
            .iter()
            .flat_map(|run| [[run.x, run.y, run.z], [run.x, run.y + run.height as i32 - 1, run.z]])
            .collect();
        let _ = host.edit_blocks("minecraft:overworld", &BlockEdit { palette, filters, runs });
        if let Some(level) = host.level("minecraft:overworld") {
            crate::gap2_world::settle(host, level, &edited);
        }
    }
}

pub fn queue_contents(plan: &Plan, wanted: impl Fn([i32; 3]) -> bool) {
    for (pos, items) in &plan.chests {
        if wanted(*pos) {
            crate::loot::enqueue(crate::loot::fill_command(*pos, items));
        }
    }
    for (id, pos) in &plan.mobs {
        if wanted([pos[0].floor() as i32, pos[1].floor() as i32, pos[2].floor() as i32]) {
            crate::loot::enqueue(crate::loot::summon_command(id, *pos, false));
        }
    }
}

#[cfg(test)]
mod struct_plan_rules {
    use super::*;

    #[test]
    fn solidity_ignores_decorations_and_treats_unknown_as_rock() {
        let mut plan = Plan::default();
        plan.set([0, 0, 0], "minecraft:air");
        plan.set([1, 0, 0], "minecraft:glow_lichen[down=true]");
        assert!(!plan.is_solid([0, 0, 0]));
        assert!(!plan.is_solid([1, 0, 0]));
        assert!(plan.is_solid([9, 9, 9]));
    }

    #[test]
    fn missing_vault_dummy_keeps_the_vault_closed() {
        assert_eq!(fallback_name("sandstorm:vault_door_dummy[col=0]"), "sandstorm:vault_wall_panel");
        assert_eq!(fallback_name("minecraft:chest[facing=north]"), "minecraft:chest");
    }
}
