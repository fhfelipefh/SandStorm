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
    if roll % PETRA_DUNGEON_RARITY == 0 {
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
    let Ok(heights) = host.surface_heights("minecraft:overworld", &[(sample_x, sample_z)], Heightmap::MotionBlocking) else {
        return;
    };
    let Some(surface_y) = heights.first().copied().flatten() else {
        return;
    };
    match ruin_kind(roll, surface_y) {
        RuinKind::Outpost => {
            let roof_y = surface_y - bury_depth(sample_x, sample_z);
            let center = [sample_x, roof_y - 5, sample_z];
            place_cells(host, target, center, &outpost_cells(roll));
            let caps: Vec<Cell> = (-5..=5)
                .flat_map(|dx| (-5..=5).flat_map(move |dz| (1..=(surface_y - roof_y)).map(move |h| Cell { offset: [dx, h + 5, dz], block: "minecraft:sand" })))
                .collect();
            place_cells(host, target, center, &caps);
        }
        RuinKind::Bunker => {
            let center = [sample_x, bunker_y(hash), sample_z];
            place_cells(host, target, center, &crate::ancient_bunker::bunker_cells());
        }
        RuinKind::ComplexBunker => {
            let width = 3 + ((hash >> 26) % 4) as usize;
            let depth = 3 + ((hash >> 30) % 4) as usize;
            let y = -52 + ((hash >> 20) % 33) as i32;
            let cells = crate::dungeon_shell::build_grid(&crate::bunker_catalog::components(), crate::bunker_catalog::entrance(), width, depth, hash);
            place_cells(host, target, [sample_x, y, sample_z], &cells);
        }
        _ => {}
    }
}

#[cfg(test)]
mod abandoned_outpost_generator_test {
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
}
