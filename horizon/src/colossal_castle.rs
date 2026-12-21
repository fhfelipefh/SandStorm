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

#[cfg(test)]
mod colossal_castle_generator_test {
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
}
