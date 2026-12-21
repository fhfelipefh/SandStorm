use mod_api::{BlockEdit, BlockRun, BlockState, ChunkLoadEvent, Heightmap, ServerHost};

pub const OUTPOST_RARITY: u64 = 180;
pub const BUNKER_RARITY: u64 = 135;
pub const COMPLEX_DUNGEON_RARITY: u64 = 160;
pub const MULTIFLOOR_DUNGEON_RARITY: u64 = 220;
pub const MILITARY_LAB_RARITY: u64 = 320;
pub const EXCAVATION_HIVE_RARITY: u64 = 260;
pub const CRYO_VAULT_RARITY: u64 = 280;
pub const PETRA_DUNGEON_RARITY: u64 = 240;
pub const MIN_CHUNK_DISTANCE_SQUARED: i32 = 36;
pub const OUTPOST_MIN_SURFACE: i32 = 72;

pub fn hash64(mut k: u64) -> u64 {
    k ^= k >> 33;
    k = k.wrapping_mul(0xff51afd7ed558ccd);
    k ^= k >> 33;
    k = k.wrapping_mul(0xc4ceb9fe1a85ec53);
    k ^= k >> 33;
    k
}

pub fn pack_chunk(x: i32, z: i32) -> u64 {
    (x as u32 as u64) | ((z as u32 as u64) << 32)
}

pub fn is_footprint_loaded(loaded: impl Fn(i32, i32) -> bool, chunk: [i32; 2]) -> bool {
    (-NEIGHBOR_RADIUS..=NEIGHBOR_RADIUS).all(|dx| (-NEIGHBOR_RADIUS..=NEIGHBOR_RADIUS).all(|dz| loaded(chunk[0] + dx, chunk[1] + dz)))
}

pub fn is_candidate_roll(roll: u64) -> bool {
    [
        PETRA_DUNGEON_RARITY,
        MILITARY_LAB_RARITY,
        CRYO_VAULT_RARITY,
        MULTIFLOOR_DUNGEON_RARITY,
        EXCAVATION_HIVE_RARITY,
        COMPLEX_DUNGEON_RARITY,
        OUTPOST_RARITY,
        BUNKER_RARITY,
    ]
    .iter()
    .any(|rarity| roll % rarity == 0)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RuinKind {
    Petra,
    MilitaryLab,
    CryoVault,
    MultifloorRepository,
    ExcavationHive,
    ComplexBunker,
    Outpost,
    Bunker,
    None,
}

pub fn java_roll(hash: u64) -> u64 {
    (hash as i64).wrapping_abs() as u64
}

pub fn ruin_kind(roll: u64, surface_y: i32) -> RuinKind {
    ruin_kind_from(roll, surface_y, false)
}

pub fn ruin_kind_from(roll: u64, surface_y: i32, skip_petra: bool) -> RuinKind {
    if !skip_petra && roll % PETRA_DUNGEON_RARITY == 0 {
        RuinKind::Petra
    } else if roll % MILITARY_LAB_RARITY == 0 {
        RuinKind::MilitaryLab
    } else if roll % CRYO_VAULT_RARITY == 0 {
        RuinKind::CryoVault
    } else if roll % MULTIFLOOR_DUNGEON_RARITY == 0 {
        RuinKind::MultifloorRepository
    } else if roll % EXCAVATION_HIVE_RARITY == 0 {
        RuinKind::ExcavationHive
    } else if roll % COMPLEX_DUNGEON_RARITY == 0 {
        RuinKind::ComplexBunker
    } else if roll % OUTPOST_RARITY == 0 && surface_y >= OUTPOST_MIN_SURFACE {
        RuinKind::Outpost
    } else if roll % BUNKER_RARITY == 0 {
        RuinKind::Bunker
    } else {
        RuinKind::None
    }
}

pub fn bunker_y(hash: u64) -> i32 {
    -15 + ((hash >> 16) % 45) as i32
}

pub fn takes_outpost(roll: u64) -> bool {
    ruin_kind(roll, OUTPOST_MIN_SURFACE) == RuinKind::Outpost
}

pub fn bury_depth(x: i32, z: i32) -> i32 {
    3 + ((x ^ z).unsigned_abs() % 3) as i32
}

pub struct Cell {
    pub offset: [i32; 3],
    pub block: &'static str,
}

fn mix(seed: u64, a: i32, b: i32, c: i32) -> u64 {
    hash64(seed ^ hash64(((a as i64) << 40 ^ (b as i64) << 20 ^ c as i64) as u64))
}

pub fn outpost_cells(seed: u64) -> Vec<Cell> {
    let mut cells = Vec::new();
    for dx in -5i32..=5 {
        for dz in -5i32..=5 {
            cells.push(Cell { offset: [dx, 0, dz], block: "minecraft:polished_andesite" });
            let edge = dx.abs() == 5 || dz.abs() == 5;
            for dy in 1..=4 {
                let block = if edge {
                    if dy == 2 && (dx.abs() == 2 || dz.abs() == 2) {
                        "minecraft:iron_bars"
                    } else if dy <= 2 && dx == 0 && dz == -5 {
                        "minecraft:air"
                    } else if (dx + dz + dy).rem_euclid(3) == 0 {
                        "minecraft:cut_sandstone"
                    } else {
                        "minecraft:smooth_sandstone"
                    }
                } else {
                    "minecraft:air"
                };
                cells.push(Cell { offset: [dx, dy, dz], block });
            }
            let drift = dx.abs() <= 2 && dz.abs() <= 2 && mix(seed, dx, dz, 0) % 100 < 35;
            if drift {
                cells.push(Cell { offset: [dx, 5, dz], block: "minecraft:sand" });
                cells.push(Cell { offset: [dx, 1, dz], block: "minecraft:sand" });
                if mix(seed, dx, dz, 1) % 2 == 0 {
                    cells.push(Cell { offset: [dx, 2, dz], block: "minecraft:sand" });
                }
            } else {
                cells.push(Cell { offset: [dx, 5, dz], block: "minecraft:smooth_sandstone" });
            }
        }
    }
    for corner in [[-4, 1, -4], [4, 1, 4], [-4, 1, 4]] {
        cells.push(Cell { offset: corner, block: "minecraft:sand" });
    }
    cells.push(Cell { offset: [0, 1, 1], block: "minecraft:chiseled_sandstone" });
    cells.push(Cell { offset: [0, 2, 1], block: "sandstorm:ancient_data_core" });
    for pos in [[-2, 0, -2], [2, 0, -2], [-3, 0, 2], [-3, 1, -2], [-3, 1, -1]] {
        cells.push(Cell { offset: pos, block: "sandstorm:buried_tech_ruins" });
    }
    cells.push(Cell { offset: [3, 1, 2], block: "minecraft:chest" });
    cells
}

pub fn chunk_of(pos: [i32; 3]) -> [i32; 2] {
    [pos[0] >> 4, pos[2] >> 4]
}

fn resolve(host: &mut dyn ServerHost, palette: &mut Vec<BlockState>, names: &mut Vec<&'static str>, name: &'static str) -> Option<u32> {
    if let Some(index) = names.iter().position(|known| *known == name) {
        return Some(index as u32);
    }
    let state = host.block_state_id(name)?;
    palette.push(state);
    names.push(name);
    Some((palette.len() - 1) as u32)
}

fn place_cells(host: &mut dyn ServerHost, chunk: [i32; 2], center: [i32; 3], cells: &[Cell]) {
    let mut palette = Vec::new();
    let mut names = Vec::new();
    let mut runs = Vec::new();
    for cell in cells {
        let pos = [center[0] + cell.offset[0], center[1] + cell.offset[1], center[2] + cell.offset[2]];
        if chunk_of(pos) != chunk {
            continue;
        }
        if let Some(index) = resolve(host, &mut palette, &mut names, cell.block) {
            runs.push(BlockRun { x: pos[0], z: pos[2], y: pos[1], height: 1, surface: None, block: index, only: None });
        }
    }
    if !runs.is_empty() {
        let _ = host.edit_blocks("minecraft:overworld", &BlockEdit { palette, filters: Vec::new(), runs });
    }
}

pub const NEIGHBOR_RADIUS: i32 = 3;

pub fn on_chunk_load(host: &mut dyn ServerHost, event: &mut ChunkLoadEvent<'_>) {
    if event.dimension != "minecraft:overworld" || !event.new {
        return;
    }
    for dx in -NEIGHBOR_RADIUS..=NEIGHBOR_RADIUS {
        for dz in -NEIGHBOR_RADIUS..=NEIGHBOR_RADIUS {
            place_ruin_portion(host, event.chunk, [event.chunk[0] + dx, event.chunk[1] + dz]);
        }
    }
}

fn place_ruin_portion(host: &mut dyn ServerHost, target: [i32; 2], origin_chunk: [i32; 2]) {
    let [cx, cz] = origin_chunk;
    if cx * cx + cz * cz < MIN_CHUNK_DISTANCE_SQUARED {
        return;
    }
    let hash = hash64(pack_chunk(cx, cz));
    let roll = java_roll(hash);
    if !is_candidate_roll(roll) {
        return;
    }
    let sample_x = cx * 16 + 8;
    let sample_z = cz * 16 + 8;
    if !is_desert(host, sample_x, sample_z) {
        return;
    }
    let Ok(heights) = host.surface_heights("minecraft:overworld", &[(sample_x, sample_z)], Heightmap::MotionBlocking) else {
        return;
    };
    let Some(surface_y) = heights.first().copied().flatten() else {
        return;
    };
    let mut kind = ruin_kind(roll, surface_y);
    let mut cliff = None;
    if kind == RuinKind::Petra {
        cliff = find_cliff(host, origin_chunk);
        if cliff.is_none() {
            kind = ruin_kind_from(roll, surface_y, true);
        }
    }
    match kind {
        RuinKind::Petra => {
            if let Some((entrance, facing)) = cliff {
                let cells = crate::petra_dungeon::petra_cells(facing, hash);
                place_cells(host, target, entrance, &cells);
            }
        }
        RuinKind::Outpost => {
            let roof_y = surface_y - bury_depth(sample_x, sample_z);
            let center = [sample_x, roof_y - 5, sample_z];
            place_cells(host, target, center, &outpost_cells(roll));
            let caps: Vec<Cell> = (-5..=5)
                .flat_map(|dx| (-5..=5).flat_map(move |dz| (1..=(surface_y - roof_y)).map(move |h| Cell { offset: [dx, h + 5, dz], block: "minecraft:sand" })))
                .collect();
            place_cells(host, target, center, &caps);
            if target == origin_chunk {
                enqueue_outpost_contents(center, roll);
            }
        }
        RuinKind::Bunker => {
            let center = [sample_x, bunker_y(hash), sample_z];
            place_cells(host, target, center, &crate::ancient_bunker::bunker_cells());
            if target == origin_chunk {
                enqueue_bunker_contents(center, hash);
            }
        }
        RuinKind::ComplexBunker => {
            let width = 3 + ((hash >> 26) % 4) as usize;
            let depth = 3 + ((hash >> 30) % 4) as usize;
            let y = -52 + ((hash >> 20) % 33) as i32;
            let cells = crate::dungeon_shell::build_grid(&crate::bunker_catalog::components(), crate::bunker_catalog::entrance(), width, depth, hash);
            place_cells(host, target, [sample_x, y, sample_z], &cells);
        }
        RuinKind::MilitaryLab => {
            let spec = DungeonSpec { base_y: -48 - ((hash >> 16) % 10) as i32, floors: 3 + ((hash >> 20) % 2) as usize, width: 4 + ((hash >> 24) % 3) as usize, depth: 4 + ((hash >> 28) % 3) as usize };
            place_floors(host, target, [sample_x, sample_z], spec, hash, crate::military_lab_catalog::components(), crate::military_lab_catalog::entrance());
        }
        RuinKind::CryoVault => {
            let spec = DungeonSpec { base_y: -48 - ((hash >> 15) % 10) as i32, floors: 3 + ((hash >> 19) % 2) as usize, width: 4 + ((hash >> 23) % 3) as usize, depth: 4 + ((hash >> 27) % 3) as usize };
            place_floors(host, target, [sample_x, sample_z], spec, hash, crate::cryo_vault_catalog::components(), crate::cryo_vault_catalog::entrance());
        }
        RuinKind::MultifloorRepository => {
            let spec = DungeonSpec { base_y: -28 - ((hash >> 18) % 15) as i32, floors: 2 + ((hash >> 22) % 3) as usize, width: 3 + ((hash >> 26) % 3) as usize, depth: 3 + ((hash >> 30) % 3) as usize };
            place_floors(host, target, [sample_x, sample_z], spec, hash, crate::millennial_repository_catalog::components(), crate::millennial_repository_catalog::entrance());
        }
        RuinKind::ExcavationHive => {
            let spec = DungeonSpec { base_y: -35 - ((hash >> 17) % 15) as i32, floors: 3 + ((hash >> 21) % 2) as usize, width: 4 + ((hash >> 25) % 2) as usize, depth: 4 + ((hash >> 29) % 2) as usize };
            place_floors(host, target, [sample_x, sample_z], spec, hash, crate::excavation_hive_catalog::components(), crate::excavation_hive_catalog::entrance());
        }
        _ => {}
    }
}

pub fn desert_probe_command(x: i32, z: i32) -> String {
    format!("execute if loaded {x} 64 {z} if biome {x} 64 {z} minecraft:desert")
}

pub fn is_desert(host: &mut dyn ServerHost, x: i32, z: i32) -> bool {
    host.commands().run_command(&desert_probe_command(x, z))
}

pub fn enqueue_outpost_contents(center: [i32; 3], seed: u64) {
    let mut random = crate::wfc::SplitMix(seed);
    let chest = [center[0] + 3, center[1] + 1, center[2] + 2];
    crate::loot::enqueue(crate::loot::fill_command(chest, &crate::loot::outpost_chest(&mut random)));
    let (cx, cy, cz) = (center[0] as f64, center[1] as f64 + 1.0, center[2] as f64);
    let spawns: [(&str, [f64; 3], bool); 6] = [
        ("sandstorm:scrap_sentinel", [cx + 1.5, cy, cz + 1.5], true),
        ("sandstorm:derelict_automaton", [cx - 1.5, cy, cz - 1.5], false),
        ("sandstorm:cyber_hound", [cx + 2.0, cy, cz - 2.0], false),
        ("sandstorm:laborer_unit", [cx - 2.5, cy, cz + 2.0], false),
        ("sandstorm:scout_drone", [cx + 2.5, cy, cz + 2.0], false),
        ("sandstorm:crawler_drone", [cx, cy, cz - 3.0], false),
    ];
    for (id, pos, dormant) in spawns {
        crate::loot::enqueue(crate::loot::summon_command(id, pos, dormant));
    }
}

pub fn enqueue_bunker_contents(center: [i32; 3], seed: u64) {
    let mut random = crate::wfc::SplitMix(seed);
    for offset in [[-3, 1, -3], [3, 1, 3]] {
        let chest = [center[0] + offset[0], center[1] + offset[1], center[2] + offset[2]];
        crate::loot::enqueue(crate::loot::fill_command(chest, &crate::loot::bunker_chest(&mut random)));
    }
}

pub struct DungeonSpec {
    pub base_y: i32,
    pub floors: usize,
    pub width: usize,
    pub depth: usize,
}

fn place_floors(host: &mut dyn ServerHost, target: [i32; 2], xz: [i32; 2], spec: DungeonSpec, hash: u64, components: Vec<crate::wfc::DungeonComponent>, entrance: crate::wfc::DungeonComponent) {
    for floor in 0..spec.floors {
        let cells = crate::dungeon_shell::build_grid(&components, entrance, spec.width, spec.depth, hash ^ floor as u64);
        let y = spec.base_y + floor as i32 * crate::dungeon_shell::ROOM_SIZE;
        place_cells(host, target, [xz[0], y, xz[1]], &cells);
    }
}

pub fn find_cliff(host: &mut dyn ServerHost, chunk: [i32; 2]) -> Option<([i32; 3], crate::petra_facade::Facing)> {
    use crate::petra_facade::Facing;
    let cell = std::cell::RefCell::new(host);
    let sampler = |x: i32, z: i32| -> i32 {
        match cell.borrow_mut().surface_heights("minecraft:overworld", &[(x, z)], Heightmap::WorldSurface) {
            Ok(values) => values.first().copied().flatten().unwrap_or(crate::mountain_cliff::NO_CHUNK),
            Err(_) => crate::mountain_cliff::NO_CHUNK,
        }
    };
    for local_x in (2..=13).step_by(3) {
        for local_z in (2..=13).step_by(3) {
            let x = chunk[0] * 16 + local_x;
            let z = chunk[1] * 16 + local_z;
            let surface = sampler(x, z);
            if surface == crate::mountain_cliff::NO_CHUNK || surface < 80 {
                continue;
            }
            for facing in [Facing::North, Facing::East, Facing::South, Facing::West] {
                let step = facing.step();
                let (fx, fz) = (x + step[0] * 10, z + step[1] * 10);
                let front = sampler(fx, fz);
                if front == crate::mountain_cliff::NO_CHUNK {
                    continue;
                }
                let difference = surface - front;
                if difference >= 35 {
                    let back = facing.opposite().step();
                    let entrance = [fx + back[0] * 4, front, fz + back[1] * 4];
                    if crate::mountain_cliff::validate_encasement(&sampler, entrance, facing, 23, 27, 35, 10) {
                        return Some((entrance, facing));
                    }
                }
            }
        }
    }
    None
}

#[cfg(test)]
mod abandoned_outpost_generator_rules {
    use super::*;

    #[test]
    fn hash_is_stable_and_spread() {
        assert_eq!(hash64(0), 0);
        assert_ne!(hash64(1), hash64(2));
    }

    #[test]
    fn bury_depth_is_between_three_and_five() {
        for x in -20..20 {
            let depth = bury_depth(x, 7);
            assert!((3..=5).contains(&depth));
        }
    }

    #[test]
    fn outpost_has_door_gap_and_data_core() {
        let cells = outpost_cells(1);
        assert!(cells.iter().any(|c| c.offset == [0, 1, -5] && c.block == "minecraft:air"));
        assert!(cells.iter().any(|c| c.block == "sandstorm:ancient_data_core"));
        assert!(cells.iter().any(|c| c.block == "minecraft:chest"));
    }

    #[test]
    fn outpost_fits_inside_one_chunk_from_sample_point() {
        let cells = outpost_cells(1);
        assert!(cells.iter().all(|c| (8 + c.offset[0]) >> 4 == 0 && (8 + c.offset[2]) >> 4 == 0));
    }

    #[test]
    fn only_outpost_rolls_are_taken() {
        assert!(takes_outpost(OUTPOST_RARITY));
        assert!(!takes_outpost(MILITARY_LAB_RARITY));
    }

    #[test]
    fn kinds_follow_java_priority() {
        assert_eq!(ruin_kind(PETRA_DUNGEON_RARITY, 80), RuinKind::Petra);
        assert_eq!(ruin_kind(OUTPOST_RARITY, 80), RuinKind::Outpost);
        assert_eq!(ruin_kind(OUTPOST_RARITY, 60), RuinKind::None);
        assert_eq!(ruin_kind(BUNKER_RARITY, 80), RuinKind::Bunker);
        assert_eq!(ruin_kind(7, 80), RuinKind::None);
    }

    #[test]
    fn bunker_depth_stays_in_range() {
        for seed in 0..500u64 {
            let y = bunker_y(hash64(seed));
            assert!((-15..30).contains(&y));
        }
    }

    #[test]
    fn dungeon_floor_spacing_matches_room_size() {
        assert_eq!(crate::dungeon_shell::ROOM_SIZE, 7);
    }

    #[test]
    fn outpost_contents_queue_one_chest_and_six_spawns() {
        while !crate::loot::drain_batch().is_empty() {}
        enqueue_outpost_contents([0, 40, 0], 5);
        let mut total = 0;
        loop {
            let batch = crate::loot::drain_batch();
            if batch.is_empty() {
                break;
            }
            total += batch.len();
        }
        assert_eq!(total, 7);
    }

    #[test]
    fn desert_probe_requires_loaded_chunk_then_biome() {
        assert_eq!(desert_probe_command(8, -8), "execute if loaded 8 64 -8 if biome 8 64 -8 minecraft:desert");
    }
}
