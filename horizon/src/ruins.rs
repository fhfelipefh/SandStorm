use crate::struct_plan::Plan;
use mod_api::{ChunkLoadEvent, Heightmap, ServerHost};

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

pub const NEIGHBOR_RADIUS: i32 = 3;
pub const SPACESHIP_EXCLUSION: i32 = 192;
const MAX_PENDING: usize = 64;
const OVERWORLD: &str = "minecraft:overworld";

struct Pending {
    chunk: [i32; 2],
    kind: RuinKind,
    hash: u64,
    surface_y: i32,
    cliff: Option<([i32; 3], crate::petra_facade::Facing)>,
}

static PENDING: std::sync::Mutex<Vec<Pending>> = std::sync::Mutex::new(Vec::new());

pub fn near_spaceship(x: i32, z: i32) -> bool {
    let (dx, dz) = (x - crate::spaceship::CABIN_X, z - crate::spaceship::CABIN_Z);
    dx * dx + dz * dz <= SPACESHIP_EXCLUSION * SPACESHIP_EXCLUSION
}

pub fn chunk_hash(chunk: [i32; 2], world_seed: i64) -> u64 {
    hash64(pack_chunk(chunk[0], chunk[1]) ^ world_seed as u64)
}

pub fn on_chunk_load(host: &mut dyn ServerHost, event: &mut ChunkLoadEvent<'_>) {
    if event.dimension != OVERWORLD {
        return;
    }
    if event.new {
        if let Some(pending) = survey(host, event.chunk) {
            if let Ok(mut queue) = PENDING.lock() {
                if queue.len() >= MAX_PENDING {
                    queue.remove(0);
                }
                queue.push(pending);
            }
        }
    }
    for pending in take_ready(host, event.chunk) {
        generate(host, pending);
    }
}

fn survey(host: &mut dyn ServerHost, chunk: [i32; 2]) -> Option<Pending> {
    let [cx, cz] = chunk;
    if cx * cx + cz * cz < MIN_CHUNK_DISTANCE_SQUARED {
        return None;
    }
    let sample_x = cx * 16 + 8;
    let sample_z = cz * 16 + 8;
    if near_spaceship(sample_x, sample_z) {
        return None;
    }
    let level = host.level(OVERWORLD)?;
    let hash = chunk_hash(chunk, level.seed(host)?);
    let roll = java_roll(hash);
    if !is_candidate_roll(roll) || !is_desert(host, sample_x, sample_z) {
        return None;
    }
    let surface_y = surface_at(host, sample_x, sample_z)? - 1;
    let mut kind = ruin_kind(roll, surface_y);
    let mut cliff = None;
    if kind == RuinKind::Petra {
        cliff = find_cliff(host, chunk);
        if cliff.is_none() {
            kind = ruin_kind_from(roll, surface_y, true);
        }
    }
    (kind != RuinKind::None).then_some(Pending { chunk, kind, hash, surface_y, cliff })
}

fn surface_at(host: &mut dyn ServerHost, x: i32, z: i32) -> Option<i32> {
    host.surface_heights(OVERWORLD, &[(x, z)], Heightmap::MotionBlocking).ok()?.first().copied().flatten()
}

fn footprint_loaded(host: &mut dyn ServerHost, chunk: [i32; 2]) -> bool {
    let side = -NEIGHBOR_RADIUS..=NEIGHBOR_RADIUS;
    let columns: Vec<(i32, i32)> = side
        .clone()
        .flat_map(|dx| side.clone().map(move |dz| ((chunk[0] + dx) * 16 + 8, (chunk[1] + dz) * 16 + 8)))
        .collect();
    let Ok(heights) = host.surface_heights(OVERWORLD, &columns, Heightmap::MotionBlocking) else {
        return false;
    };
    is_footprint_loaded(
        |x, z| {
            columns
                .iter()
                .position(|c| (c.0 >> 4, c.1 >> 4) == (x, z))
                .is_some_and(|i| heights.get(i).copied().flatten().is_some())
        },
        chunk,
    )
}

fn take_ready(host: &mut dyn ServerHost, loaded: [i32; 2]) -> Vec<Pending> {
    let near: Vec<[i32; 2]> = match PENDING.lock() {
        Ok(queue) => queue
            .iter()
            .map(|p| p.chunk)
            .filter(|c| (c[0] - loaded[0]).abs() <= NEIGHBOR_RADIUS && (c[1] - loaded[1]).abs() <= NEIGHBOR_RADIUS)
            .collect(),
        Err(_) => return Vec::new(),
    };
    let complete: Vec<[i32; 2]> = near.into_iter().filter(|c| footprint_loaded(host, *c)).collect();
    let Ok(mut queue) = PENDING.lock() else { return Vec::new() };
    let (ready, waiting): (Vec<Pending>, Vec<Pending>) = queue.drain(..).partition(|p| complete.contains(&p.chunk));
    *queue = waiting;
    ready
}

fn set_cells(plan: &mut Plan, center: [i32; 3], cells: &[Cell]) {
    for cell in cells {
        plan.set([center[0] + cell.offset[0], center[1] + cell.offset[1], center[2] + cell.offset[2]], cell.block);
    }
}

fn generate(host: &mut dyn ServerHost, pending: Pending) {
    let Pending { chunk, kind, hash, surface_y, cliff } = pending;
    let roll = java_roll(hash);
    let (sample_x, sample_z) = (chunk[0] * 16 + 8, chunk[1] * 16 + 8);
    let spec = dungeon_spec(kind, hash);
    let plan = match kind {
        RuinKind::Petra => {
            let Some((entrance, facing)) = cliff else { return };
            let mut surface = |x: i32, z: i32, host: &mut dyn ServerHost| surface_at(host, x, z);
            crate::struct_dungeon::petra(host, entrance, facing, hash, &mut surface)
        }
        RuinKind::Outpost => {
            let roof_y = surface_y - bury_depth(sample_x, sample_z);
            let center = [sample_x, roof_y - 5, sample_z];
            let mut plan = Plan::default();
            set_cells(&mut plan, center, &outpost_cells(roll));
            for dx in -5..=5 {
                for dz in -5..=5 {
                    for y in roof_y + 1..=surface_y {
                        plan.set([sample_x + dx, y, sample_z + dz], "minecraft:sand");
                    }
                }
            }
            enqueue_outpost_contents(center, roll);
            plan
        }
        RuinKind::Bunker => {
            let center = [sample_x, bunker_y(hash), sample_z];
            let mut plan = Plan::default();
            set_cells(&mut plan, center, &crate::ancient_bunker::bunker_cells());
            enqueue_bunker_contents(center, hash);
            plan
        }
        _ => {
            let Some((dungeon, spec)) = spec else { return };
            let origin = [sample_x, spec.base_y, sample_z];
            let mut templates = crate::struct_dungeon::template_loader(host);
            crate::struct_dungeon::build(dungeon, origin, spec.floors, spec.width, spec.depth, hash, &mut templates)
        }
    };
    crate::struct_plan::place(host, plan.cells.iter());
    crate::struct_plan::queue_contents(&plan, |_| true);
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

pub fn dungeon_spec(kind: RuinKind, hash: u64) -> Option<(crate::struct_dungeon::Kind, DungeonSpec)> {
    use crate::struct_dungeon::Kind;
    let part = |shift: u32, modulus: u64| (java_roll(hash >> shift) % modulus) as usize;
    let signed = |shift: u32, modulus: u64| part(shift, modulus) as i32;
    let (dungeon, base_y, floors, width, depth) = match kind {
        RuinKind::ComplexBunker => (Kind::Bunker, -52 + signed(20, 33), 1, 3 + part(26, 4), 3 + part(30, 4)),
        RuinKind::MilitaryLab => (Kind::MilitaryLab, -48 - signed(16, 10), 3 + part(20, 2), 4 + part(24, 3), 4 + part(28, 3)),
        RuinKind::CryoVault => (Kind::CryoVault, -48 - signed(15, 10), 3 + part(19, 2), 4 + part(23, 3), 4 + part(27, 3)),
        RuinKind::MultifloorRepository => (Kind::Repository, -28 - signed(18, 15), 2 + part(22, 3), 3 + part(26, 3), 3 + part(30, 3)),
        RuinKind::ExcavationHive => (Kind::Hive, -35 - signed(17, 15), 3 + part(21, 2), 4 + part(25, 2), 4 + part(29, 2)),
        _ => return None,
    };
    Some((dungeon, DungeonSpec { base_y, floors, width, depth }))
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
    fn crash_site_keeps_ruins_away() {
        assert!(near_spaceship(0, 4));
        assert!(near_spaceship(192, 4));
        assert!(!near_spaceship(200, 200));
    }

    #[test]
    fn world_seed_changes_the_chunk_roll() {
        assert_ne!(chunk_hash([10, 10], 1), chunk_hash([10, 10], 2));
    }

    #[test]
    fn dungeon_specs_follow_java_ranges() {
        for seed in 0..300u64 {
            let (_, spec) = dungeon_spec(RuinKind::MilitaryLab, hash64(seed)).unwrap();
            assert!((-57..=-48).contains(&spec.base_y));
            assert!((3..=4).contains(&spec.floors) && (4..=6).contains(&spec.width));
        }
    }

    #[test]
    fn desert_probe_requires_loaded_chunk_then_biome() {
        assert_eq!(desert_probe_command(8, -8), "execute if loaded 8 64 -8 if biome 8 64 -8 minecraft:desert");
    }
}
