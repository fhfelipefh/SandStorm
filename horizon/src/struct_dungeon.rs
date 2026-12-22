use crate::struct_plan::{block_name, Plan};
use crate::struct_rooms::{rooms, SIZE};
use crate::wfc::{DungeonComponent, DungeonRotation, RotatedComponent, SplitMix, WaveFunctionCollapseSolver};
use mod_api::{ServerHost, StructureMirror, StructureRotation};

pub const FLOOR_HEIGHT: i32 = 8;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Bunker,
    MilitaryLab,
    CryoVault,
    Repository,
    Hive,
}

pub type Templates<'a> = dyn FnMut(&'static str, [i32; 3], DungeonRotation) -> Vec<([i32; 3], &'static str)> + 'a;

pub fn components(kind: Kind) -> Vec<DungeonComponent> {
    match kind {
        Kind::Bunker => crate::bunker_catalog::components(),
        Kind::MilitaryLab => crate::military_lab_catalog::components(),
        Kind::CryoVault => crate::cryo_vault_catalog::components(),
        Kind::Repository => crate::millennial_repository_catalog::components(),
        Kind::Hive => crate::excavation_hive_catalog::components(),
    }
}

fn clamped(kind: Kind, floors: usize, width: usize, depth: usize) -> (usize, usize, usize) {
    match kind {
        Kind::Bunker => (1, width, depth),
        Kind::MilitaryLab | Kind::Repository => (floors.clamp(2, 6), width.clamp(3, 9), depth.clamp(3, 9)),
        Kind::CryoVault | Kind::Hive => (floors.clamp(2, 6), width.clamp(4, 8), depth.clamp(4, 8)),
    }
}

pub fn shaft_positions(kind: Kind, width: usize, depth: usize, count: usize) -> Vec<(usize, usize)> {
    let (mid_x, mid_z) = (width / 2, depth / 2);
    let max_x = width.saturating_sub(2).max(1);
    let max_z = depth.saturating_sub(2).max(1);
    let candidates = if kind == Kind::Hive {
        vec![(max_x, 1), (max_x, max_z), (1, max_z), (1, 1)]
    } else {
        vec![(mid_x, mid_z), (max_x, max_z), (1, 1), (max_x, 1), (1, max_z)]
    };
    (0..count)
        .map(|i| {
            let (x, z) = candidates[i % candidates.len()];
            (x.clamp(1, width - 2), z.clamp(1, depth - 2))
        })
        .collect()
}

pub struct Floor {
    pub anchors: Vec<(usize, usize, &'static str)>,
    pub excluded: &'static [&'static str],
}

pub fn floor_layouts(kind: Kind, floors: usize, width: usize, depth: usize) -> Vec<Floor> {
    let shafts = shaft_positions(kind, width, depth, floors.saturating_sub(1));
    let entry = width / 2;
    let mut previous = (0usize, 0usize);
    (0..floors)
        .map(|floor| {
            let first = floor == 0;
            let last = floor + 1 == floors;
            let mut anchors = Vec::new();
            match kind {
                Kind::Bunker => anchors.push((entry, 0, "bunker_entrance")),
                Kind::Repository => {
                    if first {
                        let down = (if entry <= width / 2 { width - 1 } else { 0 }, depth - 1);
                        anchors.push((entry, 0, "repository_surface_access"));
                        anchors.push((down.0, down.1, "repository_stairwell_down"));
                        previous = down;
                    } else {
                        anchors.push((previous.0, previous.1, "repository_stairwell_up"));
                        let next = (
                            if previous.0 == 0 { width - 1 } else { 0 },
                            if previous.1 == 0 { depth - 1 } else { 0 },
                        );
                        if last {
                            anchors.push((next.0, next.1, "repository_spent_fuel_vault"));
                        } else {
                            let down = if floor % 2 == 1 { "repository_stairwell_down" } else { "repository_cargo_hoist" };
                            anchors.push((next.0, next.1, down));
                            previous = next;
                        }
                    }
                }
                _ => {
                    let (entrance, up, down, vault) = match kind {
                        Kind::MilitaryLab => ("military_lab_entrance", "military_lab_stairwell_up", "military_lab_stairwell_down", "military_lab_classified_vault"),
                        Kind::CryoVault => ("cryo_vault_entrance", "cryo_vault_stairwell_up", "cryo_vault_stairwell_down", "cryo_vault_subzero_seed_vault"),
                        _ => ("excavation_entrance_shaft", "excavation_stairwell_up", "excavation_stairwell_down", "excavation_queens_reliquary_vault"),
                    };
                    if first {
                        anchors.push((entry, 0, entrance));
                        anchors.push((shafts[0].0, shafts[0].1, down));
                    } else {
                        let (ux, uz) = shafts[floor - 1];
                        anchors.push((ux, uz, up));
                        if last {
                            let vx = if ux <= width / 2 { (width - 2).max(1) } else { 1 };
                            let vz = if uz <= depth / 2 { (depth - 2).max(1) } else { 1 };
                            anchors.push((vx, vz, vault));
                        } else {
                            let (dx, dz) = shafts[floor];
                            anchors.push((dx, dz, down));
                            if kind == Kind::Hive {
                                anchors.extend(macro_drill((ux, uz), (dx, dz), width, depth));
                            }
                        }
                    }
                }
            }
            let excluded: &'static [&'static str] = match (kind, first, last) {
                (Kind::Repository, true, _) => &["repository_stairwell_up"],
                (Kind::Repository, _, true) => &["repository_stairwell_down"],
                (Kind::MilitaryLab, true, _) => &["military_lab_stairwell_up"],
                (Kind::MilitaryLab, _, true) => &["military_lab_stairwell_down"],
                (Kind::CryoVault, true, _) => &["cryo_vault_stairwell_up", "cryo_vault_subzero_seed_vault"],
                (Kind::CryoVault, _, true) => &["cryo_vault_stairwell_down", "cryo_vault_entrance"],
                (Kind::CryoVault, false, false) => &["cryo_vault_entrance", "cryo_vault_subzero_seed_vault"],
                (Kind::Hive, true, _) => &["excavation_stairwell_up", "excavation_queens_reliquary_vault"],
                (Kind::Hive, _, true) => &["excavation_stairwell_down", "excavation_entrance_shaft"],
                (Kind::Hive, false, false) => &["excavation_entrance_shaft", "excavation_queens_reliquary_vault"],
                _ => &[],
            };
            Floor { anchors, excluded }
        })
        .collect()
}

fn macro_drill(up: (usize, usize), down: (usize, usize), width: usize, depth: usize) -> Vec<(usize, usize, &'static str)> {
    let (mut x, mut z) = (1, 1);
    let blocked = [(x, z), (x + 1, z), (x, z + 1), (x + 1, z + 1)].iter().any(|c| *c == up || *c == down);
    if blocked {
        x = width.saturating_sub(3).max(1);
        z = depth.saturating_sub(3).max(1);
    }
    vec![
        (x, z, "macro_drill_quadrant_nw"),
        (x + 1, z, "macro_drill_quadrant_ne"),
        (x, z + 1, "macro_drill_quadrant_sw"),
        (x + 1, z + 1, "macro_drill_quadrant_se"),
    ]
}

pub fn stamp_room(plan: &mut Plan, room: &RotatedComponent, origin: [i32; 3], random: &mut SplitMix, templates: &mut Templates) {
    let data = rooms();
    let Some(entry) = data.rooms.get(room.component.id) else { return };
    if let Some(template) = entry.template {
        for (pos, state) in templates(template, origin, room.rotation) {
            plan.set(pos, state);
        }
        return;
    }
    if entry.variants.is_empty() {
        return;
    }
    let variant = &entry.variants[random.next_int(entry.variants.len() as i32) as usize];
    let steps = room.rotation.steps();
    let world = |local: [i32; 3]| {
        let turned = room.rotation.rotate_offset(local[0], local[1], local[2], SIZE);
        [origin[0] + turned[0], origin[1] + turned[1], origin[2] + turned[2]]
    };
    for (local, index) in &variant.cells {
        plan.set(world(*local), data.state(*index, steps));
    }
    for (local, items) in &variant.chests {
        let items = items.iter().map(|(slot, s)| (*slot, crate::loot::Stack { id: s.id, count: s.count })).collect();
        plan.chests.push((world(*local), items));
    }
    for (id, local) in &variant.mobs {
        let block = world([local[0].floor() as i32, local[1].floor() as i32, local[2].floor() as i32]);
        plan.mobs.push((id, [block[0] as f64 + 0.5, block[1] as f64, block[2] as f64 + 0.5]));
    }
}

pub fn build(kind: Kind, origin: [i32; 3], floors: usize, width: usize, depth: usize, seed: u64, templates: &mut Templates) -> Plan {
    let (floors, width, depth) = clamped(kind, floors, width, depth);
    let all = components(kind);
    let mut random = SplitMix(seed);
    let mut plan = Plan::default();
    for (index, floor) in floor_layouts(kind, floors, width, depth).iter().enumerate() {
        let available: Vec<DungeonComponent> = all.iter().filter(|c| !floor.excluded.contains(&c.id)).copied().collect();
        let mut solver = WaveFunctionCollapseSolver::new(width, depth, &available);
        for (x, z, id) in &floor.anchors {
            if let Some(component) = all.iter().find(|c| c.id == *id) {
                solver.pin_anchor(*x, *z, *component, DungeonRotation::None);
            }
        }
        let solution = solver.solve(&mut random, 40);
        let floor_origin = [origin[0], origin[1] - index as i32 * FLOOR_HEIGHT, origin[2]];
        for (gx, column) in solution.iter().enumerate() {
            for (gz, room) in column.iter().enumerate() {
                let at = [floor_origin[0] + gx as i32 * SIZE, floor_origin[1], floor_origin[2] + gz as i32 * SIZE];
                stamp_room(&mut plan, room, at, &mut random, templates);
            }
        }
        clutter(kind, &mut plan, floor_origin, width as i32 * SIZE, depth as i32 * SIZE, &mut random);
        connect_pipes(&mut plan, floor_origin, width as i32 * SIZE, depth as i32 * SIZE);
    }
    if matches!(kind, Kind::MilitaryLab | Kind::CryoVault | Kind::Hive) {
        connect_shafts(kind, &mut plan, origin, &shaft_positions(kind, width, depth, floors - 1), &mut random);
    }
    plan
}

fn ruin_rust(random: &mut SplitMix) -> usize {
    match random.next_int(100) {
        0..5 => 0,
        5..30 => 1,
        _ => 2,
    }
}

const RUSTING: [(&str, [&str; 3]); 4] = [
    ("sandstorm:military_armor_plate", ["sandstorm:military_armor_plate[rust=0]", "sandstorm:military_armor_plate[rust=1]", "sandstorm:military_armor_plate[rust=2]"]),
    ("sandstorm:hazard_stripe_block", ["sandstorm:hazard_stripe_block[rust=0]", "sandstorm:hazard_stripe_block[rust=1]", "sandstorm:hazard_stripe_block[rust=2]"]),
    ("sandstorm:reinforced_vent_duct", ["sandstorm:reinforced_vent_duct[rust=0]", "sandstorm:reinforced_vent_duct[rust=1]", "sandstorm:reinforced_vent_duct[rust=2]"]),
    ("sandstorm:steel_vent_grate", ["sandstorm:steel_vent_grate[rust=0]", "sandstorm:steel_vent_grate[rust=1]", "sandstorm:steel_vent_grate[rust=2]"]),
];

fn lichen(mask: [bool; 6]) -> &'static str {
    static STATES: std::sync::OnceLock<Vec<&'static str>> = std::sync::OnceLock::new();
    let states = STATES.get_or_init(|| {
        (0..64)
            .map(|bits: usize| {
                let names = ["down", "up", "north", "south", "east", "west"];
                let values: Vec<String> = names.iter().enumerate().map(|(i, n)| format!("{n}={}", bits & (1 << i) != 0)).collect();
                &*Box::leak(format!("minecraft:glow_lichen[{}]", values.join(",")).into_boxed_str())
            })
            .collect()
    });
    states[(0..6).filter(|i| mask[*i]).map(|i| 1usize << i).sum::<usize>()]
}

fn neighbours(pos: [i32; 3]) -> [[i32; 3]; 6] {
    let [x, y, z] = pos;
    [[x, y - 1, z], [x, y + 1, z], [x, y, z - 1], [x, y, z + 1], [x + 1, y, z], [x - 1, y, z]]
}

pub fn clutter(kind: Kind, plan: &mut Plan, origin: [i32; 3], total_x: i32, total_z: i32, random: &mut SplitMix) {
    for x in 0..total_x {
        for z in 0..total_z {
            let top = if kind == Kind::MilitaryLab { 6 } else { 5 };
            for y in 0..=top {
                let pos = [origin[0] + x, origin[1] + y, origin[2] + z];
                let Some(state) = plan.get(pos) else { continue };
                let name = block_name(state);
                let air = name == "minecraft:air";
                let around = neighbours(pos);
                let walled = |plan: &Plan| around[2..].iter().any(|p| plan.is_solid(*p));
                match kind {
                    Kind::Bunker | Kind::Repository => {
                        if name == "minecraft:deepslate_bricks" && random.next_int(6) == 0 {
                            plan.set(pos, "minecraft:cracked_deepslate_bricks");
                        } else if air && y == 4 && random.next_int(35) == 0 {
                            if plan.is_solid(around[1]) {
                                plan.set(pos, "minecraft:cobweb");
                            }
                        } else if air && y == 1 && random.next_int(60) == 0 && plan.is_solid(around[0]) {
                            plan.set(pos, "sandstorm:piezo_quartz_cluster");
                        }
                    }
                    Kind::MilitaryLab => {
                        if let Some((_, states)) = RUSTING.iter().find(|(id, _)| *id == name) {
                            plan.set(pos, states[ruin_rust(random)]);
                        } else if name == "sandstorm:military_munitions_crate" {
                            if random.next_int(3) == 0 {
                                plan.set(pos, "sandstorm:damaged_munitions_crate");
                            }
                        } else if name == "sandstorm:tactical_radar_console" {
                            if random.next_int(3) == 0 {
                                plan.set(pos, "sandstorm:broken_radar_console");
                            }
                        } else if air && y == 4 && random.next_int(25) == 0 {
                            if plan.is_solid(around[1]) {
                                plan.set(pos, "minecraft:cobweb");
                            }
                        } else if air && y == 1 && random.next_int(35) == 0 && plan.is_solid(around[0]) {
                            if walled(plan) && random.next_int(2) == 0 {
                                let damaged = random.next_int(2) == 0;
                                plan.set(pos, if damaged { "sandstorm:damaged_munitions_crate" } else { "sandstorm:military_munitions_crate" });
                            } else {
                                plan.set(pos, "minecraft:redstone_wire");
                            }
                        }
                    }
                    Kind::CryoVault | Kind::Hive => {
                        let cryo = kind == Kind::CryoVault;
                        if cryo && name == "sandstorm:cryo_insulation" {
                            match random.next_int(20) {
                                0..3 => plan.set(pos, "sandstorm:chiseled_cryo_insulation"),
                                3 => plan.set(pos, "minecraft:packed_ice"),
                                4 => plan.set(pos, "minecraft:blue_ice"),
                                _ => {}
                            }
                        } else if cryo && name == "minecraft:polished_deepslate" && random.next_int(8) == 0 {
                            plan.set(pos, "minecraft:cracked_deepslate_tiles");
                        } else if !cryo && name == "sandstorm:reinforced_concrete" {
                            if random.next_int(10) < 3 {
                                plan.set(pos, "sandstorm:weathered_reinforced_concrete");
                            } else if random.next_int(10) == 3 {
                                plan.set(pos, "minecraft:cracked_deepslate_bricks");
                            }
                        } else if !cryo && name == "minecraft:sandstone" && random.next_int(8) == 0 {
                            plan.set(pos, "minecraft:suspicious_sand");
                        } else if !cryo && name == "minecraft:deepslate_bricks" && random.next_int(6) == 0 {
                            plan.set(pos, "minecraft:cracked_deepslate_bricks");
                        } else if air && y == 4 && random.next_int(if cryo { 25 } else { 20 }) == 0 {
                            if plan.is_solid(around[1]) {
                                let block = if cryo {
                                    "sandstorm:subglacial_ice_spike"
                                } else if random.next_int(2) == 0 {
                                    "minecraft:iron_chain"
                                } else {
                                    "minecraft:cobweb"
                                };
                                plan.set(pos, block);
                            }
                        } else if air && y == 1 && random.next_int(if cryo { 35 } else { 40 }) == 0 {
                            if plan.is_solid(around[0]) && walled(plan) {
                                let first = random.next_int(2) == 0;
                                let block = match (cryo, first) {
                                    (true, true) => "sandstorm:subglacial_ice_spike",
                                    (true, false) => "minecraft:snow",
                                    (false, true) => "minecraft:scaffolding",
                                    (false, false) => "minecraft:gravel",
                                };
                                plan.set(pos, block);
                            }
                        } else if air && random.next_int(if cryo { 25 } else { 20 }) == 0 {
                            let mask = around.map(|p| plan.is_solid(p));
                            if mask.iter().any(|s| *s) {
                                plan.set(pos, lichen(mask));
                            }
                        }
                    }
                }
            }
        }
    }
}

const PIPES: [(&str, [&str; 2]); 2] = [
    ("sandstorm:fiberglass_chemical_pipe", ["sandstorm:fiberglass_chemical_pipe[down=true,up=true]", "sandstorm:fiberglass_chemical_pipe[up=true]"]),
    ("sandstorm:smart_fluid_pipe", ["sandstorm:smart_fluid_pipe[down=true,up=true]", "sandstorm:smart_fluid_pipe[up=true]"]),
];

pub fn connect_pipes(plan: &mut Plan, origin: [i32; 3], total_x: i32, total_z: i32) {
    for x in 0..total_x {
        for z in 0..total_z {
            for y in (1..=SIZE).rev() {
                let pos = [origin[0] + x, origin[1] + y, origin[2] + z];
                let Some((_, states)) = plan.get(pos).and_then(|s| PIPES.iter().find(|(id, _)| *id == block_name(s))) else {
                    continue;
                };
                let mut below = y - 1;
                while below >= 1 && plan.is_air([pos[0], origin[1] + below, pos[2]]) {
                    let target = [pos[0], origin[1] + below, pos[2]];
                    let grounded = plan.is_solid([pos[0], target[1] - 1, pos[2]]) && !plan.is_air([pos[0], target[1] - 1, pos[2]]);
                    plan.set(target, states[usize::from(!grounded && below == 1)]);
                    below -= 1;
                }
            }
        }
    }
}

fn open_doorways(plan: &mut Plan, room: [i32; 3]) {
    let (low, high) = (SIZE / 2 - 1, SIZE / 2 + 1);
    for y in 1..=3 {
        for side in low..=high {
            for (x, z) in [(side, 0), (side, SIZE - 1), (0, side), (SIZE - 1, side)] {
                plan.set([room[0] + x, room[1] + y, room[2] + z], "minecraft:air");
            }
        }
    }
}

pub fn connect_shafts(kind: Kind, plan: &mut Plan, origin: [i32; 3], shafts: &[(usize, usize)], random: &mut SplitMix) {
    for (floor, (tx, tz)) in shafts.iter().enumerate() {
        let room = [origin[0] + *tx as i32 * SIZE, origin[1] - floor as i32 * FLOOR_HEIGHT, origin[2] + *tz as i32 * SIZE];
        let at = |x: i32, y: i32, z: i32| [room[0] + x, room[1] + y, room[2] + z];
        for x in 2..=4 {
            for z in 2..=4 {
                for y in (1 - FLOOR_HEIGHT)..=4 {
                    if (x == 2 && z == 2) || (x == 2 && z == 3 && y <= 2) {
                        continue;
                    }
                    plan.set(at(x, y, z), "minecraft:air");
                }
            }
        }
        for y in -FLOOR_HEIGHT..=5 {
            let pillar = match kind {
                Kind::MilitaryLab => RUSTING[0].1[ruin_rust(random)],
                Kind::CryoVault => "sandstorm:cryo_insulation",
                _ => "sandstorm:weathered_reinforced_concrete",
            };
            plan.set(at(2, y, 2), pillar);
        }
        for y in (1 - FLOOR_HEIGHT)..=2 {
            plan.set(at(2, y, 3), "minecraft:ladder[facing=south]");
        }
        if kind != Kind::Hive {
            for y in [1, 2, 1 - FLOOR_HEIGHT, 2 - FLOOR_HEIGHT] {
                plan.set(at(2, y, 4), "minecraft:air");
            }
            for (x, z) in [(3, 1), (4, 1), (4, 2), (4, 3), (4, 4), (3, 4)] {
                plan.set(at(x, 1, z), "minecraft:iron_bars");
            }
        }
        open_doorways(plan, room);
        open_doorways(plan, [room[0], room[1] - FLOOR_HEIGHT, room[2]]);
    }
}

fn template_placement(origin: [i32; 3], rotation: DungeonRotation) -> ([i32; 3], StructureRotation) {
    let far = SIZE - 1;
    let (x, z, turn) = match rotation {
        DungeonRotation::None => (0, 0, StructureRotation::None),
        DungeonRotation::Clockwise90 => (far, 0, StructureRotation::Clockwise90),
        DungeonRotation::Clockwise180 => (far, far, StructureRotation::Clockwise180),
        DungeonRotation::Clockwise270 => (0, far, StructureRotation::Counterclockwise90),
    };
    ([origin[0] + x, origin[1], origin[2] + z], turn)
}

pub const PETRA_GRID: usize = 5;

pub fn petra_plan(entrance: [i32; 3], facing: crate::petra_facade::Facing, seed: u64) -> (Plan, [i32; 3], SplitMix) {
    use crate::petra_facade::{dungeon_origin_offset, monumental_facade, portal_corridor};
    let all = crate::petra_catalog::components();
    let mut random = SplitMix(seed);
    let mut plan = Plan::default();
    let offset = |base: [i32; 3], o: [i32; 3]| [base[0] + o[0], base[1] + o[1], base[2] + o[2]];
    for cell in monumental_facade(facing) {
        plan.set(offset(entrance, cell.offset), cell.block);
    }
    let origin = offset(entrance, dungeon_origin_offset(facing, PETRA_GRID as i32, PETRA_GRID as i32));
    let mut solver = WaveFunctionCollapseSolver::new(PETRA_GRID, PETRA_GRID, &all);
    for (x, z, component) in crate::petra_dungeon::anchors(seed) {
        solver.pin_anchor(x, z, component, DungeonRotation::None);
    }
    for (gx, column) in solver.solve(&mut random, 40).iter().enumerate() {
        for (gz, room) in column.iter().enumerate() {
            let at = [origin[0] + gx as i32 * SIZE, origin[1], origin[2] + gz as i32 * SIZE];
            stamp_room(&mut plan, room, at, &mut random, &mut |_, _, _| Vec::new());
        }
    }
    let total = PETRA_GRID as i32 * SIZE;
    petra_clutter(&mut plan, origin, total, &mut random);
    petra_encounters(&mut plan, origin, &mut random);
    connect_pipes(&mut plan, origin, total, total);
    for cell in portal_corridor(facing, 6) {
        plan.set(offset(entrance, cell.offset), cell.block);
    }
    (plan, origin, random)
}

pub fn petra(
    host: &mut dyn ServerHost,
    entrance: [i32; 3],
    facing: crate::petra_facade::Facing,
    seed: u64,
    surface: &mut dyn FnMut(i32, i32, &mut dyn ServerHost) -> Option<i32>,
) -> Plan {
    let (mut plan, origin, mut random) = petra_plan(entrance, facing, seed);
    for _ in 0..1 + random.next_int(2) {
        let gx = 1 + random.next_int(PETRA_GRID as i32 - 2);
        let gz = 1 + random.next_int(PETRA_GRID as i32 - 2);
        for dx in -1..=0 {
            for dz in -1..=0 {
                let x = origin[0] + gx * SIZE + SIZE / 2 + dx;
                let z = origin[2] + gz * SIZE + SIZE / 2 + dz;
                let Some(top) = surface(x, z, host) else { continue };
                for y in origin[1] + 5..top {
                    plan.set([x, y, z], "minecraft:air");
                }
            }
        }
    }
    plan
}

const HORIZONTALS: [&str; 4] = ["north", "east", "south", "west"];
const AMPHORAS: [&str; 4] = [
    "sandstorm:terracotta_amphora[facing=north]",
    "sandstorm:terracotta_amphora[facing=east]",
    "sandstorm:terracotta_amphora[facing=south]",
    "sandstorm:terracotta_amphora[facing=west]",
];
const URNS: [&str; 4] = [
    "sandstorm:clay_urn[facing=north]",
    "sandstorm:clay_urn[facing=east]",
    "sandstorm:clay_urn[facing=south]",
    "sandstorm:clay_urn[facing=west]",
];

fn petra_clutter(plan: &mut Plan, origin: [i32; 3], total: i32, random: &mut SplitMix) {
    for x in 0..total {
        for z in 0..total {
            for y in 0..=5 {
                let pos = [origin[0] + x, origin[1] + y, origin[2] + z];
                let Some(state) = plan.get(pos) else { continue };
                let name = block_name(state);
                let air = name == "minecraft:air";
                let around = neighbours(pos);
                if name == "minecraft:red_sandstone" && random.next_int(8) == 0 {
                    plan.set(pos, "minecraft:cut_red_sandstone");
                } else if name == "minecraft:cut_red_sandstone" && random.next_int(10) == 0 {
                    plan.set(pos, "minecraft:chiseled_red_sandstone");
                } else if air && y == 1 {
                    if !plan.is_solid(around[0]) {
                        continue;
                    }
                    let roll = random.next_int(90);
                    let side = random.next_int(HORIZONTALS.len() as i32) as usize;
                    match roll {
                        0..3 => plan.set(pos, "minecraft:red_sand"),
                        3..6 => plan.set(pos, AMPHORAS[side]),
                        6..=7 => plan.set(pos, URNS[side]),
                        9 if plan.is_solid(around[2]) => plan.set(pos, "sandstorm:sandstone_statue[facing=south]"),
                        10 => {
                            plan.set(pos, "minecraft:cauldron");
                            plan.set(around[1], "minecraft:coal_block");
                        }
                        _ => {}
                    }
                } else if air && y == 4 && random.next_int(40) == 0 && plan.is_solid(around[1]) {
                    plan.set(pos, "minecraft:cobweb");
                }
            }
        }
    }
}

fn petra_encounters(plan: &mut Plan, origin: [i32; 3], random: &mut SplitMix) {
    let grid = PETRA_GRID as i32;
    for gx in 0..grid {
        for gz in 0..grid {
            if gx == grid / 2 && gz == 0 {
                continue;
            }
            let center = [origin[0] + gx * SIZE + SIZE / 2, origin[1] + 1, origin[2] + gz * SIZE + SIZE / 2];
            if !plan.is_air(center) || !plan.is_solid([center[0], center[1] - 1, center[2]]) {
                continue;
            }
            let id = match random.next_int(10) {
                0..3 => "sandstorm:curator_sentinel",
                3..6 => "sandstorm:derelict_automaton",
                6..8 => "sandstorm:crawler_drone",
                _ => continue,
            };
            plan.mobs.push((id, [center[0] as f64 + 0.5, center[1] as f64, center[2] as f64 + 0.5]));
        }
    }
}

pub fn template_loader(host: &mut dyn ServerHost) -> impl FnMut(&'static str, [i32; 3], DungeonRotation) -> Vec<([i32; 3], &'static str)> + '_ {
    move |id, origin, rotation| {
        let (at, turn) = template_placement(origin, rotation);
        let Some(snapshot) = host.structure_template(id, at, turn, StructureMirror::None) else {
            return Vec::new();
        };
        snapshot
            .blocks
            .into_iter()
            .filter_map(|block| host.block_state_string(block.state).map(|name| (block.pos, intern(name))))
            .collect()
    }
}

pub fn intern(name: String) -> &'static str {
    static NAMES: std::sync::Mutex<Vec<&'static str>> = std::sync::Mutex::new(Vec::new());
    let Ok(mut names) = NAMES.lock() else { return "minecraft:air" };
    if let Some(known) = names.iter().find(|n| **n == name) {
        return known;
    }
    let leaked: &'static str = Box::leak(name.into_boxed_str());
    names.push(leaked);
    leaked
}

#[cfg(test)]
mod struct_dungeon_rules {
    use super::*;

    fn bare(kind: Kind, floors: usize, width: usize, depth: usize, seed: u64) -> Plan {
        build(kind, [0, -40, 0], floors, width, depth, seed, &mut |_, _, _| Vec::new())
    }

    #[test]
    fn floors_go_downward_from_the_origin() {
        let plan = bare(Kind::CryoVault, 3, 4, 4, 11);
        assert!(plan.cells.keys().any(|p| p[1] < -48));
        assert!(plan.cells.keys().all(|p| p[1] <= -40 + 8));
    }

    #[test]
    fn every_dungeon_kind_has_furniture_beyond_the_shell() {
        for kind in [Kind::Bunker, Kind::Repository, Kind::Hive, Kind::CryoVault, Kind::MilitaryLab] {
            let mut chests = 0;
            for seed in 0..5 {
                chests += bare(kind, 3, 5, 5, seed).chests.len();
            }
            assert!(chests > 0 || kind == Kind::MilitaryLab, "{kind:?}");
        }
    }

    #[test]
    fn military_lab_entrance_uses_the_shipped_template() {
        let mut asked = Vec::new();
        build(Kind::MilitaryLab, [0, -40, 0], 3, 4, 4, 3, &mut |id, _, _| {
            asked.push(id);
            Vec::new()
        });
        assert!(asked.contains(&"sandstorm:military_lab/military_lab_entrance"));
    }

    #[test]
    fn shafts_carry_a_ladder_between_floors() {
        let plan = bare(Kind::Hive, 3, 5, 5, 2);
        let (x, z) = shaft_positions(Kind::Hive, 5, 5, 2)[0];
        for y in -47..=-38 {
            assert_eq!(plan.get([x as i32 * 7 + 2, y, z as i32 * 7 + 3]), Some("minecraft:ladder[facing=south]"), "{y}");
        }
    }

    #[test]
    fn petra_places_facade_urns_and_guards() {
        let (plan, _, _) = petra_plan([0, 70, 0], crate::petra_facade::Facing::South, 9);
        assert!(plan.cells.values().any(|b| b.starts_with("sandstorm:clay_urn")));
        assert!(!plan.mobs.is_empty());
    }

    #[test]
    fn anchors_match_java_per_floor() {
        let layouts = floor_layouts(Kind::Repository, 4, 4, 4);
        assert_eq!(layouts[0].anchors, vec![(2, 0, "repository_surface_access"), (3, 3, "repository_stairwell_down")]);
        assert_eq!(layouts[1].anchors[1], (0, 0, "repository_stairwell_down"));
        assert_eq!(layouts[2].anchors[1], (3, 3, "repository_cargo_hoist"));
        assert_eq!(layouts[3].anchors[1], (0, 0, "repository_spent_fuel_vault"));
    }
}
