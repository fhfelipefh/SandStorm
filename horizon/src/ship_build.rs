use crate::struct_plan::block_name;
use std::collections::BTreeMap;

pub const MIN_Y: i32 = -64;
pub const MAX_Y: i32 = 319;
pub const FOUNDATION_DEPTH: i32 = 12;
pub const DESIGN_VERSION: i32 = 4;
pub const STORED_ENERGY: i32 = 25_000;
pub const CRATE: &str = "sandstorm:sandstone_crate";
pub const RECEIVER: &str = "sandstorm:wireless_solar_receiver";
const RECEIVER_TIER2: &str = "sandstorm:wireless_solar_receiver_tier2";
const AIR: &str = "minecraft:air";
const SAND: &str = "minecraft:sand";
const SANDSTONE: &str = "minecraft:sandstone";
const SMOOTH: &str = "minecraft:smooth_stone";
const SLAB: &str = "minecraft:smooth_stone_slab";
const HULL: &str = "minecraft:polished_deepslate";
const DARK: &str = "minecraft:polished_basalt";
const METAL: &str = "minecraft:iron_block";
const ACCENT: &str = "minecraft:prismarine";
const GLASS: &str = "minecraft:tinted_glass";
const LIGHT: &str = "minecraft:sea_lantern";
const ENGINE: &str = "minecraft:crying_obsidian";

pub fn is_air(state: &str) -> bool {
    matches!(block_name(state), "minecraft:air" | "minecraft:cave_air" | "minecraft:void_air")
}

pub fn is_solid(state: &str) -> bool {
    let name = block_name(state).strip_prefix("minecraft:").unwrap_or(block_name(state));
    !(is_air(state)
        || matches!(
            name,
            "water" | "lava" | "bubble_column" | "short_grass" | "tall_grass" | "short_dry_grass" | "tall_dry_grass"
                | "dead_bush" | "bush" | "firefly_bush" | "leaf_litter" | "torch" | "wall_torch" | "soul_torch"
                | "redstone_torch" | "vine" | "glow_lichen" | "cactus_flower" | "seagrass" | "tall_seagrass"
                | "kelp" | "kelp_plant" | "dandelion" | "poppy" | "brown_mushroom" | "red_mushroom" | "sugar_cane"
                | "fire" | "redstone_wire" | "rail" | "ladder" | "snow" | "wildflowers" | "pink_petals"
        ))
}

fn properties(state: &str) -> impl Iterator<Item = &str> {
    state.split_once('[').map_or("", |(_, rest)| rest.trim_end_matches(']')).split(',').filter(|p| !p.is_empty())
}

pub fn satisfies(current: &str, wanted: &str) -> bool {
    block_name(current) == block_name(wanted) && properties(wanted).all(|p| properties(current).any(|q| q == p))
}

pub struct Site<'a> {
    ground: Box<dyn FnMut([i32; 3]) -> &'static str + 'a>,
    seen: BTreeMap<[i32; 3], &'static str>,
    writes: BTreeMap<[i32; 3], &'static str>,
    pub crate_loot: Option<[i32; 3]>,
}

impl<'a> Site<'a> {
    pub fn new(ground: impl FnMut([i32; 3]) -> &'static str + 'a) -> Self {
        Site { ground: Box::new(ground), seen: BTreeMap::new(), writes: BTreeMap::new(), crate_loot: None }
    }

    fn original(&mut self, pos: [i32; 3]) -> &'static str {
        if let Some(state) = self.seen.get(&pos) {
            return state;
        }
        let state = (self.ground)(pos);
        self.seen.insert(pos, state);
        state
    }

    pub fn get(&mut self, pos: [i32; 3]) -> &'static str {
        match self.writes.get(&pos) {
            Some(state) => state,
            None => self.original(pos),
        }
    }

    pub fn set(&mut self, pos: [i32; 3], state: &'static str) {
        self.writes.insert(pos, state);
    }

    fn is(&mut self, pos: [i32; 3], name: &str) -> bool {
        block_name(self.get(pos)) == name
    }

    pub fn changes(mut self) -> BTreeMap<[i32; 3], &'static str> {
        let writes = std::mem::take(&mut self.writes);
        writes.into_iter().filter(|(pos, state)| !satisfies(self.original(*pos), state)).collect()
    }
}

pub fn sample_columns() -> Vec<(i32, i32)> {
    let mut columns = vec![(0, 4)];
    for x in (-6..=6).step_by(2) {
        for z in (-4..=11).step_by(2) {
            columns.push((x, z));
        }
    }
    columns
}

pub fn ground_below(site: &mut Site, x: i32, z: i32, first_free: i32) -> i32 {
    let mut y = (first_free + 2).min(MAX_Y - 1);
    while y > MIN_Y {
        if is_solid(site.get([x, y, z])) {
            return y;
        }
        y -= 1;
    }
    MIN_Y + 64
}

pub fn surface_from(grounds: &[i32]) -> i32 {
    let center = grounds.first().copied().unwrap_or(MIN_Y + 64);
    let highest = grounds.iter().copied().filter(|y| *y > MIN_Y + 10).max().unwrap_or(center).max(center);
    center.max(highest - 1)
}

pub fn choose_surface(site: &mut Site, first_free: &[i32]) -> i32 {
    let grounds: Vec<i32> = sample_columns()
        .into_iter()
        .zip(first_free)
        .map(|((x, z), height)| ground_below(site, x, z, *height))
        .collect();
    let mut surface_y = surface_from(&grounds);
    while surface_y < MAX_Y - 10
        && matches!(block_name(site.get([0, surface_y, 4])), "minecraft:stone" | "minecraft:deepslate")
    {
        surface_y += 1;
    }
    surface_y
}

fn open(site: &mut Site, pos: [i32; 3]) -> bool {
    let state = site.get(pos);
    is_air(state) || !is_solid(state)
}

pub fn lay_foundation(site: &mut Site, surface_y: i32) {
    let bottom = (surface_y - FOUNDATION_DEPTH).max(MIN_Y);
    for x in -7..=7 {
        for z in -5..=12 {
            let mut y = surface_y - 1;
            while y >= bottom && open(site, [x, y, z]) {
                site.set([x, y, z], SANDSTONE);
                y -= 1;
            }
        }
    }
    for x in -3..=3 {
        for z in (-12..=-5).rev() {
            for dy in 1..=5 {
                site.set([x, surface_y + dy, z], AIR);
            }
            let mut y = surface_y;
            while y >= bottom && open(site, [x, y, z]) {
                site.set([x, y, z], if y == surface_y { SAND } else { SANDSTONE });
                y -= 1;
            }
        }
    }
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

pub fn in_original_cabin(rel: [i32; 3]) -> bool {
    (-7..=7).contains(&rel[0]) && (-1..=6).contains(&rel[1]) && (-8..=12).contains(&rel[2])
}

pub struct Ship<'s, 'a> {
    pub site: &'s mut Site<'a>,
    pub cabin: [i32; 3],
    pub bonus: bool,
}

impl Ship<'_, '_> {
    fn at(&self, x: i32, y: i32, z: i32) -> [i32; 3] {
        [self.cabin[0] + x, self.cabin[1] + y, self.cabin[2] + z]
    }

    fn get(&mut self, x: i32, y: i32, z: i32) -> &'static str {
        let pos = self.at(x, y, z);
        self.site.get(pos)
    }

    fn set(&mut self, x: i32, y: i32, z: i32, block: &'static str) {
        let pos = self.at(x, y, z);
        self.site.set(pos, block);
    }

    fn outside(&mut self, x: i32, y: i32, z: i32, block: &'static str) {
        if !in_original_cabin([x, y, z]) {
            self.set(x, y, z, block);
        }
    }

    pub fn rebuild(&mut self, template: &[([i32; 3], &'static str)]) {
        let origin = self.at(-6, -1, -8);
        for (offset, block) in template {
            self.site.set([origin[0] + offset[0], origin[1] + offset[1], origin[2] + offset[2]], block);
        }
        self.carve_cabin();
        self.remove_buried();
        self.expand();
        self.workstations();
    }

    pub fn intact(&mut self) -> bool {
        [[-6, 1, 0], [6, 1, 0], [0, -1, 4], [0, 5, 4], [-8, 2, 4]]
            .into_iter()
            .filter(|[x, y, z]| {
                let state = self.get(*x, *y, *z);
                !is_air(state) && !matches!(block_name(state), "minecraft:sand" | "minecraft:sandstone")
            })
            .count()
            >= 3
    }

    pub fn standable(&mut self) -> bool {
        !is_solid(self.get(0, 0, 0)) && !is_solid(self.get(0, 1, 0)) && is_solid(self.get(0, -1, 0))
    }

    pub fn safe_pocket(&mut self) {
        self.set(0, 0, 0, AIR);
        self.set(0, 1, 0, AIR);
        self.set(0, -1, 0, SLAB);
    }

    pub fn carve_cabin(&mut self) {
        for (xs, zs) in [((-2, 2), (-3, 4)), ((-2, 1), (-8, -4))] {
            for x in xs.0..=xs.1 {
                for z in zs.0..=zs.1 {
                    for y in 0..=3 {
                        self.set(x, y, z, AIR);
                    }
                }
            }
        }
        for x in -2..=2 {
            for z in -8..=4 {
                if is_air(self.get(x, -1, z)) {
                    self.set(x, -1, z, SMOOTH);
                }
            }
        }
        self.set(0, -1, 0, SLAB);
        self.workstations();
    }

    fn remove_buried(&mut self) {
        for x in -7..=7 {
            for z in -8..=12 {
                for y in -8..=0 {
                    let buried = matches!(
                        block_name(self.get(x, y, z)),
                        "minecraft:chest" | "minecraft:trapped_chest" | "minecraft:torch" | "minecraft:wall_torch"
                    );
                    if buried {
                        self.set(x, y, z, AIR);
                    }
                }
            }
        }
    }

    pub fn workstations(&mut self) {
        let stations: [(i32, i32, &'static str); 5] = [
            (-2, 3, "sandstorm:sandstone_workbench"),
            (-2, 2, "sandstorm:printer_3d[facing=east]"),
            (-2, 1, "sandstorm:nanite_fabricator[facing=east]"),
            (2, 2, "sandstorm:desalination_filter"),
            (2, 1, "sandstorm:sandstone_furnace[facing=west]"),
        ];
        for (x, z, block) in stations {
            self.set(x, -1, z, SMOOTH);
            self.set(x, 0, z, block);
            self.set(x, 1, z, AIR);
        }
        if self.bonus {
            self.set(2, -1, 3, SMOOTH);
            self.set(2, 1, 3, AIR);
            let crate_pos = self.at(2, 0, 3);
            if !self.site.is(crate_pos, CRATE) {
                self.site.set(crate_pos, "sandstorm:sandstone_crate[facing=west]");
                self.site.crate_loot = Some(crate_pos);
            }
        }
        self.set(-2, 3, 2, LIGHT);
        self.set(2, 3, 2, LIGHT);
        for x in -1..=1 {
            for z in 0..=2 {
                self.set(x, 5, z, HULL);
            }
        }
        self.set(0, 6, 1, RECEIVER);
        for y in self.cabin[1] + 7..MAX_Y {
            let pos = [self.cabin[0], y, self.cabin[2] + 1];
            if !is_air(self.site.get(pos)) {
                self.site.set(pos, AIR);
            }
        }
        for x in -1..=1 {
            for z in 0..=2 {
                for y in 7..=25 {
                    if !is_air(self.get(x, y, z)) {
                        self.set(x, y, z, AIR);
                    }
                }
            }
        }
        for x in -7..=7 {
            for z in -8..=12 {
                for y in 1..=25 {
                    if [x, y, z] != [0, 6, 1] && matches!(block_name(self.get(x, y, z)), RECEIVER | RECEIVER_TIER2) {
                        self.set(x, y, z, AIR);
                    }
                }
            }
        }
    }

    fn clear_previous(&mut self) {
        for x in -28..=28 {
            for y in 0..=18 {
                for z in -34..=38 {
                    if in_original_cabin([x, y, z]) {
                        continue;
                    }
                    if matches!(block_name(self.get(x, y, z)), HULL | DARK | METAL | GLASS | ENGINE | ACCENT | LIGHT) {
                        self.set(x, y, z, AIR);
                    }
                }
            }
        }
    }

    fn expand(&mut self) {
        self.clear_previous();
        self.fuselage();
        self.wings_and_fin();
        self.fittings();
        self.corridors();
    }

    fn fuselage(&mut self) {
        for z in -30..=30 {
            let half = fuselage_half_width(z);
            for x in -half..=half {
                for y in 0..=10 {
                    let shell = x.abs() == half || y == 0 || y == 10;
                    self.outside(x, y, z, if shell { HULL } else { AIR });
                }
            }
            for x in -half + 1..half {
                self.outside(x, 1, z, METAL);
                if z % 5 == 0 {
                    self.outside(x, 9, z, DARK);
                }
            }
        }
    }

    fn wings_and_fin(&mut self) {
        for z in -20..=18 {
            let span = wing_span(z);
            for x in 10..=span {
                let y = 2 + ((z - 3) / 8).max(0);
                for side in [x, -x] {
                    self.outside(side, y, z, DARK);
                    if x == 10 || x == span {
                        self.outside(side, y + 1, z, ACCENT);
                    }
                }
            }
        }
        for z in 12..=27 {
            let height = (14 - (z - 12) / 2).max(2);
            for y in 10..=height {
                self.outside(0, y, z, DARK);
                self.outside(-1, y, z, HULL);
                self.outside(1, y, z, HULL);
            }
        }
    }

    fn fittings(&mut self) {
        for z in -20..=-12 {
            let half = fuselage_half_width(z);
            for x in -half + 1..half {
                if x.abs() <= half - 2 {
                    self.outside(x, 6, z, GLASS);
                }
            }
        }
        for z in (-18..=22).step_by(8) {
            let half = fuselage_half_width(z);
            self.outside(-half, 4, z, ACCENT);
            self.outside(half, 4, z, ACCENT);
            self.outside(0, 9, z, LIGHT);
        }
        for z in 25..=34 {
            for x in [-7, -4, 4, 7] {
                self.outside(x, 3, z, DARK);
                self.outside(x, 4, z, ENGINE);
                self.outside(x, 5, z, ACCENT);
            }
        }
    }

    fn corridors(&mut self) {
        for (from, to, floor) in [(-16, -4, SMOOTH), (-28, -17, SLAB)] {
            for z in from..=to {
                for x in -2..=2 {
                    for y in 0..=2 {
                        self.set(x, y, z, AIR);
                    }
                    self.set(x, -1, z, floor);
                }
            }
        }
        for z in -26..=-16 {
            self.outside(-3, 1, z, ACCENT);
            self.outside(3, 1, z, ACCENT);
        }
    }
}

pub fn land(site: &mut Site, surface_y: i32, bonus: bool, template: &[([i32; 3], &'static str)]) {
    lay_foundation(site, surface_y);
    let mut ship = Ship { site, cabin: [0, surface_y + 1, 4], bonus };
    ship.rebuild(template);
}

pub fn revisit(site: &mut Site, surface_y: i32, bonus: bool, version: i32, template: &[([i32; 3], &'static str)]) {
    let mut ship = Ship { site, cabin: [0, surface_y + 1, 4], bonus };
    if version < DESIGN_VERSION || !ship.intact() {
        ship.rebuild(template);
    }
    if !ship.standable() {
        ship.carve_cabin();
    }
    ship.workstations();
}

#[cfg(test)]
#[path = "ship_parity_test.rs"]
mod ship_parity;
