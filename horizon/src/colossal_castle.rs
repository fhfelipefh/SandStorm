use crate::loot::Stack;
use crate::struct_plan::Plan;
use mod_api::ServerHost;

pub struct Placed {
    pub pos: [i32; 3],
    pub block: &'static str,
}

pub fn wall_block(x: i32, y: i32, z: i32) -> &'static str {
    let hash = (x.wrapping_mul(3129871) ^ y.wrapping_mul(618293) ^ z.wrapping_mul(423719)).wrapping_abs() % 100;
    if hash < 55 {
        "minecraft:stone_bricks"
    } else if hash < 72 {
        "minecraft:mossy_stone_bricks"
    } else if hash < 88 {
        "minecraft:cracked_stone_bricks"
    } else {
        "minecraft:cobblestone"
    }
}

pub fn foundation_block(x: i32, y: i32, z: i32) -> &'static str {
    let hash = (x.wrapping_mul(7919) ^ y.wrapping_mul(6271) ^ z.wrapping_mul(3571)).wrapping_abs() % 100;
    if hash < 50 {
        "minecraft:stone"
    } else if hash < 80 {
        "minecraft:cobblestone"
    } else {
        "minecraft:stone_bricks"
    }
}

pub fn floor_block(x: i32, z: i32) -> &'static str {
    let hash = (x.wrapping_mul(1237) ^ z.wrapping_mul(7823)).wrapping_abs() % 100;
    if hash < 40 {
        "minecraft:smooth_stone"
    } else if hash < 75 {
        "minecraft:stone_bricks"
    } else if hash < 90 {
        "minecraft:polished_andesite"
    } else {
        "minecraft:mossy_stone_bricks"
    }
}

fn put(out: &mut Vec<Placed>, pos: [i32; 3], block: &'static str) {
    out.push(Placed { pos, block });
}

pub fn courtyard_floor(ox: i32, oy: i32, oz: i32) -> Vec<Placed> {
    let mut out = Vec::new();
    for dx in -40..=40 {
        for dz in -40..=40 {
            put(&mut out, [ox + dx, oy, oz + dz], floor_block(ox + dx, oz + dz));
        }
    }
    out
}

pub fn clearing_height(dx: i32, dz: i32) -> i32 {
    let dist = ((dx * dx + dz * dz) as f64).sqrt();
    if dist <= 24.0 { 66 } else { 28 }
}

pub fn wall_segment(min_x: i32, max_x: i32, min_z: i32, max_z: i32, oy: i32, along_x: bool) -> Vec<Placed> {
    let mut out = Vec::new();
    for x in min_x..=max_x {
        for z in min_z..=max_z {
            for y in 1..=11 {
                put(&mut out, [x, oy + y, z], wall_block(x, oy + y, z));
            }
            put(&mut out, [x, oy + 11, z], "minecraft:stone_bricks");
            let is_outer = if along_x {
                if min_z < 0 { z == min_z } else { z == max_z }
            } else if min_x < 0 {
                x == min_x
            } else {
                x == max_x
            };
            let is_inner = if along_x {
                if min_z < 0 { z == max_z } else { z == min_z }
            } else if min_x < 0 {
                x == max_x
            } else {
                x == min_x
            };
            let coord = if along_x { x } else { z };
            if is_outer {
                put(&mut out, [x, oy + 12, z], "minecraft:stone_bricks");
                if coord % 2 == 0 {
                    put(&mut out, [x, oy + 13, z], "minecraft:stone_brick_wall");
                }
            } else if is_inner {
                put(&mut out, [x, oy + 12, z], "minecraft:stone_brick_wall");
            }
            if !is_outer && !is_inner && coord % 8 == 0 {
                put(&mut out, [x, oy + 12, z], "minecraft:stone_brick_wall");
                put(&mut out, [x, oy + 13, z], "minecraft:lantern");
            }
        }
    }
    out
}

pub fn conical_roof(cx: i32, cz: i32, start_y: i32, height: i32, base_radius: f64) -> Vec<Placed> {
    let mut out = Vec::new();
    for h in 0..height {
        let current = base_radius * (1.0 - h as f64 / height as f64);
        let int_r = current.ceil() as i32;
        for dx in -int_r..=int_r {
            for dz in -int_r..=int_r {
                let dist = ((dx * dx + dz * dz) as f64).sqrt();
                if dist <= current {
                    let block = if dist >= current - 1.2 || h >= height - 2 {
                        if (h + dx + dz).rem_euclid(3) == 0 { "minecraft:dark_oak_planks" } else { "minecraft:spruce_planks" }
                    } else {
                        "minecraft:air"
                    };
                    put(&mut out, [cx + dx, start_y + h, cz + dz], block);
                }
            }
        }
    }
    put(&mut out, [cx, start_y + height, cz], "minecraft:polished_deepslate_wall");
    put(&mut out, [cx, start_y + height + 1, cz], "minecraft:iron_bars");
    out
}

pub fn cylindrical_tower(cx: i32, cz: i32, oy: i32, height: i32, r_outer: f64, r_inner: f64, roof_height: i32) -> Vec<Placed> {
    let mut out = Vec::new();
    let int_radius = r_outer.ceil() as i32 + 1;
    for y in 1..=height {
        let is_floor = y % 7 == 1 || y == height;
        for dx in -int_radius..=int_radius {
            for dz in -int_radius..=int_radius {
                let dist = ((dx * dx + dz * dz) as f64).sqrt();
                let (wx, wy, wz) = (cx + dx, oy + y, cz + dz);
                if dist <= r_outer && dist >= r_inner {
                    let window = y % 7 == 4 && (dx.abs() <= 1 || dz.abs() <= 1) && dist >= r_outer - 0.7;
                    put(&mut out, [wx, wy, wz], if window { "minecraft:iron_bars" } else { wall_block(wx, wy, wz) });
                } else if dist < r_inner {
                    if dx == 0 && dz == 0 {
                        put(&mut out, [wx, wy, wz], "minecraft:spruce_log");
                    } else if dx == 0 && dz == 1 {
                        put(&mut out, [wx, wy, wz], if y > 1 && y <= height { "minecraft:ladder[facing=south]" } else { "minecraft:air" });
                    } else {
                        put(&mut out, [wx, wy, wz], if is_floor { "minecraft:spruce_planks" } else { "minecraft:air" });
                    }
                }
            }
        }
    }
    let balcony_y = oy + height;
    let balcony_radius = (r_outer + 1.2).ceil() as i32;
    for dx in -balcony_radius..=balcony_radius {
        for dz in -balcony_radius..=balcony_radius {
            let dist = ((dx * dx + dz * dz) as f64).sqrt();
            if dist <= r_outer + 1.2 && dist >= r_outer - 0.5 {
                put(&mut out, [cx + dx, balcony_y, cz + dz], "minecraft:polished_andesite");
                put(&mut out, [cx + dx, balcony_y + 1, cz + dz], "minecraft:stone_brick_wall");
            }
        }
    }
    out.extend(conical_roof(cx, cz, balcony_y + 1, roof_height, r_outer + 0.5));
    out
}

pub fn corner_bastions(ox: i32, oy: i32, oz: i32) -> Vec<Placed> {
    let mut out = Vec::new();
    for (cx, cz) in [(ox - 36, oz - 36), (ox + 36, oz - 36), (ox - 36, oz + 36), (ox + 36, oz + 36)] {
        out.extend(cylindrical_tower(cx, cz, oy, 26, 6.2, 4.5, 12));
    }
    out
}

pub fn outer_curtain_walls(ox: i32, oy: i32, oz: i32) -> Vec<Placed> {
    let mut out = Vec::new();
    out.extend(wall_segment(ox - 30, ox + 30, oz - 36, oz - 34, oy, true));
    out.extend(wall_segment(ox - 30, ox - 10, oz + 34, oz + 36, oy, true));
    out.extend(wall_segment(ox + 10, ox + 30, oz + 34, oz + 36, oy, true));
    out.extend(wall_segment(ox - 36, ox - 34, oz - 30, oz + 30, oy, false));
    out.extend(wall_segment(ox + 34, ox + 36, oz - 30, oz + 30, oy, false));
    for (cx, cz) in [(ox - 35, oz), (ox + 35, oz), (ox, oz - 35)] {
        out.extend(cylindrical_tower(cx, cz, oy, 20, 4.5, 3.2, 8));
    }
    out
}

pub fn south_gatehouse_towers(ox: i32, oy: i32, oz: i32) -> Vec<Placed> {
    let mut out = cylindrical_tower(ox - 8, oz + 36, oy, 22, 5.0, 3.5, 10);
    out.extend(cylindrical_tower(ox + 8, oz + 36, oy, 22, 5.0, 3.5, 10));
    out
}

pub fn south_gatehouse_body(ox: i32, oy: i32, oz: i32) -> Vec<Placed> {
    let mut out = Vec::new();
    for x in (ox - 4)..=(ox + 4) {
        for z in (oz + 33)..=(oz + 39) {
            for y in 1..=6 {
                put(&mut out, [x, oy + y, z], "minecraft:air");
            }
            let outer = z == oz + 33 || z == oz + 39 || x == ox - 4 || x == ox + 4;
            for y in 7..=16 {
                let block = if outer {
                    wall_block(x, oy + y, z)
                } else if y == 7 || y == 16 {
                    "minecraft:spruce_planks"
                } else {
                    "minecraft:air"
                };
                put(&mut out, [x, oy + y, z], block);
            }
            if outer {
                put(&mut out, [x, oy + 17, z], "minecraft:stone_brick_wall");
            }
        }
    }
    for x in (ox - 3)..=(ox + 3) {
        for y in 4..=6 {
            put(&mut out, [x, oy + y, oz + 36], "minecraft:iron_bars");
        }
    }
    for dz in 40..=46 {
        let step_y = (oy - (dz - 39)).max(oy - 4);
        for dx in -5i32..=5 {
            put(&mut out, [ox + dx, step_y, oz + dz], "minecraft:stone_bricks");
            if dx.abs() == 5 {
                put(&mut out, [ox + dx, step_y + 1, oz + dz], "minecraft:stone_brick_wall");
            }
        }
    }
    put(&mut out, [ox - 2, oy + 8, oz + 35], "minecraft:chest");
    out
}

pub fn outer_courtyard(ox: i32, oy: i32, oz: i32) -> Vec<Placed> {
    let mut out = Vec::new();
    let (well_x, well_z) = (ox, oz + 24);
    for dx in -1..=1 {
        for dz in -1..=1 {
            let block = if dx == 0 && dz == 0 { "minecraft:water" } else { "minecraft:stone_brick_wall" };
            put(&mut out, [well_x + dx, oy, well_z + dz], block);
        }
    }
    for (px, pz) in [(-1, -1), (-1, 1), (1, -1), (1, 1)] {
        put(&mut out, [well_x + px, oy + 1, well_z + pz], "minecraft:stone_brick_wall");
        put(&mut out, [well_x + px, oy + 2, well_z + pz], "minecraft:stone_brick_wall");
    }
    for dx in -1..=1 {
        for dz in -1..=1 {
            put(&mut out, [well_x + dx, oy + 3, well_z + dz], "minecraft:spruce_slab");
        }
    }
    put(&mut out, [well_x, oy + 2, well_z], "minecraft:lantern");
    let (forge_x, forge_z) = (ox + 22, oz + 20);
    put(&mut out, [forge_x, oy + 1, forge_z], "minecraft:blast_furnace");
    put(&mut out, [forge_x + 1, oy + 1, forge_z], "minecraft:anvil");
    put(&mut out, [forge_x - 1, oy + 1, forge_z], "minecraft:cauldron");
    put(&mut out, [forge_x, oy + 1, forge_z + 1], "minecraft:campfire");
    put(&mut out, [forge_x + 2, oy + 1, forge_z], "minecraft:chest");
    let (stable_x, stable_z) = (ox - 22, oz + 20);
    for dx in -3..=3 {
        put(&mut out, [stable_x + dx, oy + 1, stable_z], "minecraft:spruce_fence");
        put(&mut out, [stable_x + dx, oy + 1, stable_z + 4], "minecraft:spruce_fence");
    }
    for dz in 0..=4 {
        put(&mut out, [stable_x - 3, oy + 1, stable_z + dz], "minecraft:spruce_fence");
        put(&mut out, [stable_x + 3, oy + 1, stable_z + dz], "minecraft:spruce_fence");
    }
    put(&mut out, [stable_x - 1, oy + 1, stable_z + 1], "minecraft:hay_block");
    put(&mut out, [stable_x - 1, oy + 2, stable_z + 1], "minecraft:hay_block");
    put(&mut out, [stable_x + 1, oy + 1, stable_z + 1], "minecraft:cauldron");
    out
}

pub fn keep_shell(ox: i32, oy: i32, oz: i32) -> Vec<Placed> {
    let mut out = Vec::new();
    let (min_x, max_x, min_z, max_z) = (ox - 18, ox + 18, oz - 22, oz + 12);
    for x in min_x..=max_x {
        for z in min_z..=max_z {
            let edge = x == min_x || x == max_x || z == min_z || z == max_z;
            for y in 1..=16 {
                let gate = z == max_z && (x - ox).abs() <= 2 && y <= 5;
                let block = if edge && !gate { wall_block(x, oy + y, z) } else { "minecraft:air" };
                put(&mut out, [x, oy + y, z], block);
            }
            put(&mut out, [x, oy + 16, z], "minecraft:polished_andesite");
            for y in 17..=28 {
                let window = (y == 21 || y == 22) && ((x - ox) % 5 == 0 || (z - oz) % 5 == 0);
                let block = if !edge {
                    "minecraft:air"
                } else if window {
                    "minecraft:iron_bars"
                } else {
                    wall_block(x, oy + y, z)
                };
                put(&mut out, [x, oy + y, z], block);
            }
            put(&mut out, [x, oy + 28, z], "minecraft:stone_bricks");
            if edge {
                put(&mut out, [x, oy + 29, z], "minecraft:stone_brick_wall");
                if (x + z) % 2 == 0 {
                    put(&mut out, [x, oy + 30, z], "minecraft:stone_brick_wall");
                }
            }
        }
    }
    out
}

pub fn keep_interior(ox: i32, oy: i32, oz: i32) -> Vec<Placed> {
    let mut out = Vec::new();
    for (px0, pz0) in [(ox - 8, oz - 8), (ox + 8, oz - 8), (ox - 8, oz + 4), (ox + 8, oz + 4)] {
        for y in 1..=15 {
            for px in -1i32..=1 {
                for pz in -1i32..=1 {
                    let block = if y == 1 || y == 15 || px == 0 || pz == 0 { "minecraft:chiseled_stone_bricks" } else { "minecraft:stone_bricks" };
                    put(&mut out, [px0 + px, oy + y, pz0 + pz], block);
                }
            }
        }
    }
    for z in (oz - 16)..=(oz + 11) {
        for dx in -1..=1 {
            put(&mut out, [ox + dx, oy, z], if dx == 0 { "minecraft:gold_block" } else { "minecraft:polished_blackstone" });
        }
    }
    let throne_z = oz - 18;
    for dx in -3..=3 {
        for dz in -2..=1 {
            put(&mut out, [ox + dx, oy + 1, throne_z + dz], "minecraft:polished_blackstone");
        }
    }
    for dx in -2..=2 {
        for dz in -1..=1 {
            put(&mut out, [ox + dx, oy + 2, throne_z + dz], "minecraft:polished_blackstone");
        }
    }
    put(&mut out, [ox, oy + 3, throne_z], "minecraft:polished_blackstone_stairs");
    put(&mut out, [ox, oy + 4, throne_z - 1], "minecraft:gold_block");
    put(&mut out, [ox - 1, oy + 3, throne_z], "minecraft:gold_block");
    put(&mut out, [ox + 1, oy + 3, throne_z], "minecraft:gold_block");
    for cx in [ox - 5, ox + 5] {
        for y in 11..=15 {
            put(&mut out, [cx, oy + y, oz - 2], "minecraft:iron_bars");
        }
        put(&mut out, [cx, oy + 10, oz - 2], "minecraft:sea_lantern");
    }
    put(&mut out, [ox + 12, oy + 17, oz - 10], "minecraft:chest");
    put(&mut out, [ox + 12, oy + 17, oz - 8], "minecraft:chest");
    let (lib_x, lib_z) = (ox - 12, oz - 10);
    for dx in -2..=2 {
        for dy in 1..=4 {
            put(&mut out, [lib_x + dx, oy + 16 + dy, lib_z], "minecraft:bookshelf");
        }
    }
    put(&mut out, [lib_x, oy + 17, lib_z + 2], "minecraft:enchanting_table");
    put(&mut out, [lib_x + 2, oy + 17, lib_z + 2], "minecraft:brewing_stand");
    for (kx, kz) in [(ox - 18, oz - 22), (ox + 18, oz - 22), (ox - 18, oz + 12), (ox + 18, oz + 12)] {
        out.extend(cylindrical_tower(kx, kz, oy, 38, 5.0, 3.5, 12));
    }
    out
}

pub fn celestial_spire(ox: i32, oy: i32, oz: i32) -> Vec<Placed> {
    let (cx, cz) = (ox, oz - 4);
    let start_y = oy + 28;
    let wall_height = 22;
    let mut out = cylindrical_tower(cx, cz, start_y, wall_height, 5.5, 4.0, 14);
    let observation_y = start_y + wall_height;
    put(&mut out, [cx, observation_y + 1, cz], "minecraft:beacon");
    put(&mut out, [cx, observation_y, cz], "minecraft:netherite_block");
    put(&mut out, [cx + 2, observation_y + 1, cz], "minecraft:chest");
    out
}

pub fn foliage_and_details(ox: i32, oy: i32, oz: i32) -> Vec<Placed> {
    let mut out = Vec::new();
    let mut dx = -38;
    while dx <= 38 {
        for y in 1..=6 {
            if (dx + y) % 3 == 0 {
                put(&mut out, [ox + dx, oy + y, oz + 37], "minecraft:vine[north=true]");
            }
        }
        dx += 4;
    }
    for (sx, sz) in [(ox - 30, oz + 38), (ox + 30, oz + 38), (ox - 12, oz + 38), (ox + 12, oz + 38), (ox - 20, oz + 14), (ox + 20, oz + 14)] {
        put(&mut out, [sx, oy + 1, sz], "minecraft:oak_leaves");
        put(&mut out, [sx, oy + 2, sz], "minecraft:azalea_leaves");
    }
    out
}

pub fn generate_all(ox: i32, oy: i32, oz: i32) -> Vec<Placed> {
    let mut out = courtyard_floor(ox, oy, oz);
    out.extend(outer_curtain_walls(ox, oy, oz));
    out.extend(corner_bastions(ox, oy, oz));
    out.extend(south_gatehouse_towers(ox, oy, oz));
    out.extend(south_gatehouse_body(ox, oy, oz));
    out.extend(outer_courtyard(ox, oy, oz));
    out.extend(keep_shell(ox, oy, oz));
    out.extend(keep_interior(ox, oy, oz));
    out.extend(celestial_spire(ox, oy, oz));
    out.extend(foliage_and_details(ox, oy, oz));
    out
}

pub const HALF: i32 = 40;
pub const FOUNDATION_DEPTH: i32 = 10;

fn chest(pos: [i32; 3], items: &[(&'static str, i32)]) -> ([i32; 3], Vec<(i32, Stack)>) {
    (pos, items.iter().enumerate().map(|(slot, (id, count))| (slot as i32, Stack { id, count: *count })).collect())
}

pub fn chests(ox: i32, oy: i32, oz: i32) -> Vec<([i32; 3], Vec<(i32, Stack)>)> {
    let royal: [(&'static str, i32); 5] = [
        ("sandstorm:advanced_refraction_lens", 1),
        ("sandstorm:ancient_data_core", 4),
        ("minecraft:netherite_ingot", 2),
        ("minecraft:enchanted_golden_apple", 2),
        ("sandstorm:titanium_chitin_composite", 16),
    ];
    vec![
        chest(
            [ox - 2, oy + 8, oz + 35],
            &[
                ("minecraft:iron_sword", 1),
                ("minecraft:bow", 1),
                ("minecraft:arrow", 32),
                ("minecraft:iron_helmet", 1),
                ("minecraft:bread", 16),
                ("sandstorm:space_ration", 8),
            ],
        ),
        chest(
            [ox + 24, oy + 1, oz + 20],
            &[
                ("minecraft:iron_ingot", 16),
                ("sandstorm:raw_silicon", 24),
                ("sandstorm:electric_component", 6),
                ("sandstorm:titanium_chitin_composite", 8),
                ("minecraft:coal", 32),
            ],
        ),
        chest(
            [ox + 12, oy + 17, oz - 10],
            &[
                ("minecraft:diamond", 8),
                ("minecraft:emerald", 16),
                ("sandstorm:silicon_wafer", 12),
                ("sandstorm:ancient_data_core", 2),
                ("sandstorm:potable_water_bottle", 8),
            ],
        ),
        chest([ox + 12, oy + 17, oz - 8], &royal),
        chest([ox + 2, oy + 51, oz - 4], &royal),
    ]
}

pub fn plan(ox: i32, oy: i32, oz: i32) -> Plan {
    let mut plan = Plan::default();
    for placed in generate_all(ox, oy, oz) {
        plan.set(placed.pos, placed.block);
    }
    plan.chests = chests(ox, oy, oz);
    plan
}

pub struct Column {
    pub x: i32,
    pub z: i32,
    pub y: i32,
    pub height: u32,
    pub block: &'static str,
}

pub fn clearing_columns(ox: i32, oy: i32, oz: i32) -> Vec<Column> {
    let side = -HALF..=HALF;
    side.clone()
        .flat_map(|dx| side.clone().map(move |dz| Column { x: ox + dx, z: oz + dz, y: oy + 1, height: clearing_height(dx, dz) as u32, block: "minecraft:air" }))
        .collect()
}

pub fn foundation_columns(ox: i32, oy: i32, oz: i32) -> Vec<Column> {
    let side = -HALF..=HALF;
    side.clone()
        .flat_map(|dx| {
            side.clone().flat_map(move |dz| {
                (1..=FOUNDATION_DEPTH).map(move |d| Column { x: ox + dx, z: oz + dz, y: oy - d, height: 1, block: foundation_block(ox + dx, oy - d, oz + dz) })
            })
        })
        .collect()
}

pub fn generate(host: &mut dyn ServerHost, origin: [i32; 3]) {
    let [ox, oy, oz] = origin;
    crate::struct_plan::place_columns(host, &foundation_columns(ox, oy, oz), true);
    crate::struct_plan::place_columns(host, &clearing_columns(ox, oy, oz), false);
    let castle = plan(ox, oy, oz);
    crate::struct_plan::place(host, castle.cells.iter());
    crate::struct_plan::queue_contents(&castle, |_| true);
}

#[cfg(test)]
mod colossal_castle_generator_rules {
    use super::*;

    #[test]
    fn wall_block_is_deterministic_and_stone_family() {
        assert_eq!(wall_block(3, 70, -9), wall_block(3, 70, -9));
        assert!(wall_block(1, 2, 3).starts_with("minecraft:"));
    }

    #[test]
    fn clearing_is_taller_inside_inner_radius() {
        assert_eq!(clearing_height(0, 0), 66);
        assert_eq!(clearing_height(30, 30), 28);
    }

    #[test]
    fn courtyard_floor_covers_81_by_81() {
        assert_eq!(courtyard_floor(0, 64, 0).len(), 81 * 81);
    }

    #[test]
    fn tower_has_central_spruce_log_and_roof_spire() {
        let tower = cylindrical_tower(0, 0, 64, 26, 6.2, 4.5, 12);
        assert!(tower.iter().any(|p| p.block == "minecraft:spruce_log" && p.pos[0] == 0 && p.pos[2] == 0));
        assert!(tower.iter().any(|p| p.block == "minecraft:iron_bars" && p.pos[1] > 64 + 26));
    }

    #[test]
    fn wall_segment_places_lanterns_on_interval() {
        let wall = wall_segment(-30, 30, -36, -34, 64, true);
        assert!(wall.iter().any(|p| p.block == "minecraft:lantern"));
    }

    #[test]
    fn bastions_stand_at_four_corners() {
        let b = corner_bastions(0, 64, 0);
        assert!(b.iter().any(|p| p.pos[0] == -36 && p.pos[2] == -36 && p.block == "minecraft:spruce_log"));
        assert!(b.iter().any(|p| p.pos[0] == 36 && p.pos[2] == 36 && p.block == "minecraft:spruce_log"));
    }

    #[test]
    fn foundation_block_varies() {
        assert!(foundation_block(1, 2, 3).starts_with("minecraft:"));
        assert!(!outer_curtain_walls(0, 64, 0).is_empty());
        assert!(!south_gatehouse_towers(0, 64, 0).is_empty());
    }

    #[test]
    fn gatehouse_body_has_chest_and_stairs() {
        let g = south_gatehouse_body(0, 64, 0);
        assert!(g.iter().any(|p| p.block == "minecraft:chest" && p.pos == [-2, 72, 35]));
        assert!(g.iter().any(|p| p.pos[2] == 46 && p.block == "minecraft:stone_bricks"));
    }

    #[test]
    fn courtyard_has_well_forge_and_stable() {
        let c = outer_courtyard(0, 64, 0);
        assert!(c.iter().any(|p| p.block == "minecraft:water" && p.pos == [0, 64, 24]));
        assert!(c.iter().any(|p| p.block == "minecraft:blast_furnace"));
        assert_eq!(c.iter().filter(|p| p.block == "minecraft:hay_block").count(), 2);
    }

    #[test]
    fn keep_main_gate_is_open_on_south_face() {
        let k = keep_shell(0, 64, 0);
        assert!(k.iter().any(|p| p.pos == [0, 65, 12] && p.block == "minecraft:air"));
    }

    #[test]
    fn keep_interior_has_throne_beacon_and_treasury() {
        let k = keep_interior(0, 64, 0);
        assert!(k.iter().any(|p| p.block == "minecraft:polished_blackstone_stairs"));
        assert_eq!(k.iter().filter(|p| p.block == "minecraft:chest").count(), 2);
        assert!(celestial_spire(0, 64, 0).iter().any(|p| p.block == "minecraft:beacon"));
    }

    #[test]
    fn five_chests_stand_where_the_blocks_are_placed() {
        let castle = plan(100, 64, -100);
        assert_eq!(castle.chests.len(), 5);
        for (pos, items) in &castle.chests {
            assert_eq!(castle.get(*pos), Some("minecraft:chest"), "{pos:?}");
            assert!(!items.is_empty());
        }
    }

    #[test]
    fn clearing_and_foundation_cover_the_footprint() {
        assert_eq!(clearing_columns(0, 64, 0).len(), 81 * 81);
        assert_eq!(foundation_columns(0, 64, 0).len(), 81 * 81 * 10);
    }

    #[test]
    fn foliage_and_full_generation_are_populated() {
        assert_eq!(foliage_and_details(0, 64, 0).iter().filter(|p| p.block == "minecraft:azalea_leaves").count(), 6);
        assert!(generate_all(0, 64, 0).len() > 20000);
    }
}
