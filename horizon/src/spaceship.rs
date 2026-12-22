use crate::colossal_castle::Column;
use crate::struct_plan::Plan;
use mod_api::{ChunkLoadEvent, GameRuleValue, Heightmap, LevelDimension, PlayerRespawnPositionEvent, PlayerSpawnLocationEvent, ServerHost, StructureMirror, StructureRotation};
use std::sync::atomic::{AtomicI32, Ordering};

pub const OVERWORLD: &str = "minecraft:overworld";
pub const GENERATOR: &str = "sandstorm:desert_planet";
pub const TEMPLATE: &str = "sandstorm:spaceship_crash_site";
pub const CABIN_X: i32 = 0;
pub const CABIN_Z: i32 = 4;
pub const ORIGIN_OFFSET_X: i32 = -6;
pub const ORIGIN_OFFSET_Z: i32 = -8;
pub const CHUNK_RADIUS: i32 = 3;
pub const FOUNDATION_DEPTH: i32 = 12;
const SPAWN_REACH: f64 = 3.0;
const UNSET: i32 = i32::MIN;

static SURFACE_Y: AtomicI32 = AtomicI32::new(UNSET);

pub fn in_ship_area(chunk: [i32; 2]) -> bool {
    let origin_chunk_x = CABIN_X >> 4;
    let origin_chunk_z = CABIN_Z >> 4;
    (chunk[0] - origin_chunk_x).abs() <= CHUNK_RADIUS && (chunk[1] - origin_chunk_z).abs() <= CHUNK_RADIUS
}

pub fn origin_for(surface_y: i32) -> [i32; 3] {
    [CABIN_X + ORIGIN_OFFSET_X, surface_y, CABIN_Z + ORIGIN_OFFSET_Z]
}

pub fn chunk_contains(chunk: [i32; 2], pos: [i32; 3]) -> bool {
    (pos[0] >> 4) == chunk[0] && (pos[2] >> 4) == chunk[1]
}

pub fn cabin_spawn(surface_y: i32) -> [i32; 3] {
    [CABIN_X, surface_y + 1, CABIN_Z]
}

pub fn sample_columns() -> Vec<(i32, i32)> {
    let mut columns = vec![(CABIN_X, CABIN_Z)];
    for x in (-6..=6).step_by(2) {
        for z in (-4..=11).step_by(2) {
            columns.push((x, z));
        }
    }
    columns
}

pub fn surface_from(tops: &[i32]) -> Option<i32> {
    let center = *tops.first()?;
    let highest = tops.iter().copied().max()?;
    Some(center.max(highest - 1))
}

fn is_sandstorm_world(host: &mut dyn ServerHost) -> bool {
    let Some(level) = host.level(OVERWORLD) else { return false };
    level.generator_type(host).is_some_and(|id| id.to_string() == GENERATOR)
}

fn generator_surface(host: &mut dyn ServerHost) -> Option<i32> {
    let columns = host.terrain_surface(OVERWORLD, &sample_columns()).ok()?;
    let tops: Vec<i32> = columns.into_iter().map(|c| c.map(|c| c.height - 1)).collect::<Option<_>>()?;
    surface_from(&tops)
}

fn remember(host: &mut dyn ServerHost, surface_y: i32) {
    SURFACE_Y.store(surface_y, Ordering::Relaxed);
    if let Some(level) = host.level(OVERWORLD) {
        level.set_respawn_data(host, cabin_spawn(surface_y), 0.0, 0.0);
    }
}

fn known_surface(host: &mut dyn ServerHost) -> Option<i32> {
    let cached = SURFACE_Y.load(Ordering::Relaxed);
    if cached != UNSET {
        return Some(cached);
    }
    let surface_y = generator_surface(host)?;
    remember(host, surface_y);
    Some(surface_y)
}

fn loaded_surface(host: &mut dyn ServerHost) -> Option<i32> {
    let heights = host.surface_heights(OVERWORLD, &[(CABIN_X, CABIN_Z)], Heightmap::WorldSurface).ok()?;
    let surface_y = heights.first().copied().flatten()? - 1;
    remember(host, surface_y);
    Some(surface_y)
}

pub fn on_level_load(host: &mut dyn ServerHost, dimension: &str) {
    if dimension != OVERWORLD {
        return;
    }
    SURFACE_Y.store(UNSET, Ordering::Relaxed);
    if !is_sandstorm_world(host) {
        return;
    }
    if let Some(level) = host.level(OVERWORLD) {
        level.set_game_rule(host, "minecraft:respawn_radius", GameRuleValue::Int(0));
    }
}

pub fn on_server_started(host: &mut dyn ServerHost) {
    if is_sandstorm_world(host) {
        if let Some(surface_y) = known_surface(host) {
            remember(host, surface_y);
        }
    }
}

pub fn on_chunk_load(host: &mut dyn ServerHost, event: &mut ChunkLoadEvent<'_>) {
    if event.dimension != OVERWORLD || !event.new || !in_ship_area(event.chunk) || !is_sandstorm_world(host) {
        return;
    }
    let Some(surface_y) = known_surface(host).or_else(|| loaded_surface(host)) else {
        return;
    };
    let Some(snapshot) = host.structure_template(TEMPLATE, origin_for(surface_y), StructureRotation::None, StructureMirror::None) else {
        return;
    };
    let template: Vec<([i32; 3], &'static str)> = snapshot
        .blocks
        .into_iter()
        .filter_map(|block| host.block_state_string(block.state).map(|name| (block.pos, crate::struct_dungeon::intern(name))))
        .collect();
    let base: Vec<Column> = foundation(surface_y)
        .into_iter()
        .filter(|c| chunk_contains(event.chunk, [c.x, c.y, c.z]))
        .collect();
    crate::struct_plan::place_columns(host, &base, true);
    let plan = ship_plan(surface_y, &template);
    crate::struct_plan::place(host, plan.chunk_cells(event.chunk));
}

pub fn on_respawn_position(host: &mut dyn ServerHost, event: &mut PlayerRespawnPositionEvent<'_>) {
    if event.original_level != LevelDimension::Overworld || !near_spawn(event.original_position) || !is_sandstorm_world(host) {
        return;
    }
    let Some(surface_y) = known_surface(host) else { return };
    *event.level = LevelDimension::Overworld;
    *event.position = cabin_position(surface_y);
}

pub fn on_spawn_location(host: &mut dyn ServerHost, event: &mut PlayerSpawnLocationEvent<'_>) {
    if *event.level != LevelDimension::Overworld || !near_spawn(*event.position) || !is_sandstorm_world(host) {
        return;
    }
    let Some(surface_y) = known_surface(host) else { return };
    if (event.position[1] - cabin_position(surface_y)[1]).abs() >= 2.0 {
        *event.position = cabin_position(surface_y);
    }
}

pub fn cabin_position(surface_y: i32) -> [f64; 3] {
    let [x, y, z] = cabin_spawn(surface_y);
    [x as f64 + 0.5, y as f64, z as f64 + 0.5]
}

pub fn near_spawn(position: [f64; 3]) -> bool {
    (position[0] - (CABIN_X as f64 + 0.5)).abs() <= SPAWN_REACH && (position[2] - (CABIN_Z as f64 + 0.5)).abs() <= SPAWN_REACH
}

pub fn foundation(surface_y: i32) -> Vec<Column> {
    let bottom = surface_y - FOUNDATION_DEPTH;
    let mut columns = Vec::new();
    let mut fill = |x: i32, z: i32, top: i32, cap: &'static str| {
        for y in bottom..=top {
            let block = if y == top { cap } else { "minecraft:sandstone" };
            columns.push(Column { x, z, y, height: 1, block });
        }
    };
    for x in -7..=7 {
        for z in -5..=12 {
            fill(x, z, surface_y - 1, "minecraft:sandstone");
        }
    }
    for x in -3..=3 {
        for z in -12..=-5 {
            fill(x, z, surface_y, "minecraft:sand");
        }
    }
    columns
}

pub fn fuselage_half_width(z: i32) -> i32 {
    match (z + 1).abs() {
        27.. => 2,
        20..27 => 4,
        12..20 => 6,
        _ => 8,
    }
}

pub fn wing_span(z: i32) -> i32 {
    if z < -10 {
        10
    } else if z < 6 {
        10 + (z + 10)
    } else {
        (26 - (z - 6)).max(10)
    }
}

fn in_original_cabin(pos: [i32; 3], cabin: [i32; 3]) -> bool {
    let [x, y, z] = [pos[0] - cabin[0], pos[1] - cabin[1], pos[2] - cabin[2]];
    (-7..=7).contains(&x) && (-8..=12).contains(&z) && (-1..=6).contains(&y)
}

struct Builder {
    plan: Plan,
    cabin: [i32; 3],
}

impl Builder {
    fn at(&self, x: i32, y: i32, z: i32) -> [i32; 3] {
        [self.cabin[0] + x, self.cabin[1] + y, self.cabin[2] + z]
    }

    fn set(&mut self, x: i32, y: i32, z: i32, block: &'static str) {
        let pos = self.at(x, y, z);
        self.plan.set(pos, block);
    }

    fn outside(&mut self, x: i32, y: i32, z: i32, block: &'static str) {
        let pos = self.at(x, y, z);
        if !in_original_cabin(pos, self.cabin) {
            self.plan.set(pos, block);
        }
    }

    fn carve_cabin(&mut self) {
        for (xs, zs) in [((-2, 2), (-3, 4)), ((-2, 1), (-8, -4))] {
            for x in xs.0..=xs.1 {
                for z in zs.0..=zs.1 {
                    for y in 0..=3 {
                        self.set(x, y, z, "minecraft:air");
                    }
                }
            }
        }
        for x in -2..=2 {
            for z in -8..=4 {
                if self.plan.is_air(self.at(x, -1, z)) {
                    self.set(x, -1, z, "minecraft:smooth_stone");
                }
            }
        }
        self.set(0, -1, 0, "minecraft:smooth_stone_slab");
    }

    fn strip_old_hull(&mut self) {
        let cabin = self.cabin;
        for (pos, block) in self.plan.cells.iter_mut() {
            let old = matches!(
                crate::struct_plan::block_name(block),
                "minecraft:polished_deepslate" | "minecraft:polished_basalt" | "minecraft:iron_block" | "minecraft:tinted_glass" | "minecraft:crying_obsidian" | "minecraft:prismarine" | "minecraft:sea_lantern"
            );
            if old && pos[1] >= cabin[1] && !in_original_cabin(*pos, cabin) {
                *block = "minecraft:air";
            }
        }
    }

    fn hull(&mut self) {
        let hull = "minecraft:polished_deepslate";
        let dark = "minecraft:polished_basalt";
        let accent = "minecraft:prismarine";
        for z in -30..=30 {
            let half = fuselage_half_width(z);
            for x in -half..=half {
                for y in 0..=10 {
                    let shell = x.abs() == half || y == 0 || y == 10;
                    self.outside(x, y, z, if shell { hull } else { "minecraft:air" });
                }
            }
            for x in -half + 1..half {
                self.outside(x, 1, z, "minecraft:iron_block");
                if z % 5 == 0 {
                    self.outside(x, 9, z, dark);
                }
            }
        }
        for z in -20..=18 {
            let span = wing_span(z);
            for x in 10..=span {
                let y = 2 + ((z - 3) / 8).max(0);
                for side in [x, -x] {
                    self.outside(side, y, z, dark);
                    if x == 10 || x == span {
                        self.outside(side, y + 1, z, accent);
                    }
                }
            }
        }
        for z in 12..=27 {
            let height = (14 - (z - 12) / 2).max(2);
            for y in 10..=height {
                self.outside(0, y, z, dark);
                self.outside(-1, y, z, hull);
                self.outside(1, y, z, hull);
            }
        }
        for z in -20..=-12 {
            let half = fuselage_half_width(z);
            for x in -half + 1..half {
                if x.abs() <= half - 2 {
                    self.outside(x, 6, z, "minecraft:tinted_glass");
                }
            }
        }
        for z in (-18..=22).step_by(8) {
            let half = fuselage_half_width(z);
            self.outside(-half, 4, z, accent);
            self.outside(half, 4, z, accent);
            self.outside(0, 9, z, "minecraft:sea_lantern");
        }
        for z in 25..=34 {
            for x in [-7, -4, 4, 7] {
                self.outside(x, 3, z, dark);
                self.outside(x, 4, z, "minecraft:crying_obsidian");
                self.outside(x, 5, z, accent);
            }
        }
    }

    fn corridors(&mut self) {
        for (from, to, floor) in [(-16, -4, "minecraft:smooth_stone"), (-28, -17, "minecraft:smooth_stone_slab")] {
            for z in from..=to {
                for x in -2..=2 {
                    for y in 0..=2 {
                        self.set(x, y, z, "minecraft:air");
                    }
                    self.set(x, -1, z, floor);
                }
            }
        }
        for z in -26..=-16 {
            self.outside(-3, 1, z, "minecraft:prismarine");
            self.outside(3, 1, z, "minecraft:prismarine");
        }
    }

    fn workstations(&mut self) {
        let stations: [(i32, i32, &'static str); 5] = [
            (-2, 3, "sandstorm:sandstone_workbench"),
            (-2, 2, "sandstorm:printer_3d[facing=east]"),
            (-2, 1, "sandstorm:nanite_fabricator[facing=east]"),
            (2, 2, "sandstorm:desalination_filter"),
            (2, 1, "sandstorm:sandstone_furnace[facing=west]"),
        ];
        for (x, z, block) in stations {
            self.set(x, -1, z, "minecraft:smooth_stone");
            self.set(x, 0, z, block);
            self.set(x, 1, z, "minecraft:air");
        }
        self.set(-2, 3, 2, "minecraft:sea_lantern");
        self.set(2, 3, 2, "minecraft:sea_lantern");
        for x in -1..=1 {
            for z in 0..=2 {
                self.set(x, 5, z, "minecraft:polished_deepslate");
                for y in 7..=40 {
                    self.set(x, y, z, "minecraft:air");
                }
            }
        }
        self.set(0, 6, 1, "sandstorm:wireless_solar_receiver");
    }
}

pub fn ship_plan(surface_y: i32, template: &[([i32; 3], &'static str)]) -> Plan {
    let mut ship = Builder { plan: Plan::default(), cabin: cabin_spawn(surface_y) };
    for x in -3..=3 {
        for z in -16..=-9 {
            for y in 0..=4 {
                ship.set(x, y, z, "minecraft:air");
            }
        }
    }
    for (pos, block) in template {
        ship.plan.set(*pos, block);
    }
    ship.carve_cabin();
    ship.strip_old_hull();
    ship.hull();
    ship.corridors();
    ship.workstations();
    ship.plan
}

#[cfg(test)]
mod spaceship_rules {
    use super::*;

    #[test]
    fn ship_area_covers_spawn_chunks() {
        assert!(in_ship_area([0, 0]));
        assert!(in_ship_area([-3, 3]));
        assert!(!in_ship_area([5, 0]));
    }

    #[test]
    fn origin_matches_java_offsets() {
        assert_eq!(origin_for(70), [-6, 70, -4]);
    }

    #[test]
    fn chunk_membership_uses_block_columns() {
        assert!(chunk_contains([0, 0], [15, 80, 3]));
        assert!(chunk_contains([-1, 0], [-1, 80, 3]));
        assert!(!chunk_contains([0, 0], [16, 80, 3]));
    }

    #[test]
    fn surface_keeps_the_cabin_at_most_one_below_the_highest_dune() {
        assert_eq!(surface_from(&[70, 74, 60]), Some(73));
        assert_eq!(surface_from(&[70, 66]), Some(70));
        assert_eq!(surface_from(&[]), None);
    }

    #[test]
    fn cabin_has_workstations_air_to_stand_and_a_floor() {
        let plan = ship_plan(70, &[]);
        assert_eq!(plan.get([-2, 71, 6]), Some("sandstorm:printer_3d[facing=east]"));
        assert_eq!(plan.get([2, 71, 5]), Some("sandstorm:sandstone_furnace[facing=west]"));
        assert!(plan.is_air([0, 71, 4]));
        assert!(plan.is_air([0, 72, 4]));
        assert_eq!(plan.get([0, 70, 4]), Some("minecraft:smooth_stone_slab"));
        assert_eq!(plan.get([0, 77, 5]), Some("sandstorm:wireless_solar_receiver"));
    }

    #[test]
    fn hull_wings_and_engines_extend_past_the_cabin() {
        let plan = ship_plan(70, &[]);
        assert_eq!(plan.get([8, 75, -1]), Some("minecraft:polished_deepslate"));
        assert!(plan.cells.keys().any(|p| p[0] == 26));
        assert!(plan.cells.values().any(|b| *b == "minecraft:crying_obsidian"));
    }

    #[test]
    fn template_hull_outside_the_cabin_is_stripped_like_java() {
        let plan = ship_plan(70, &[([20, 80, 4], "minecraft:iron_block"), ([20, 80, 5], "minecraft:stone")]);
        assert_eq!(plan.get([20, 80, 4]), Some("minecraft:air"));
        assert_eq!(plan.get([20, 80, 5]), Some("minecraft:stone"));
    }

    #[test]
    fn only_the_world_spawn_column_is_redirected_to_the_cabin() {
        assert!(near_spawn([0.5, 90.0, 4.5]));
        assert!(!near_spawn([300.0, 90.0, 4.5]));
        assert_eq!(cabin_position(70), [0.5, 71.0, 4.5]);
    }

    #[test]
    fn foundation_is_capped_with_sand_at_the_entrance() {
        let columns = foundation(70);
        assert!(columns.iter().any(|c| c.x == 0 && c.z == -10 && c.y == 70 && c.block == "minecraft:sand"));
        assert!(columns.iter().all(|c| c.y >= 58));
    }
}
