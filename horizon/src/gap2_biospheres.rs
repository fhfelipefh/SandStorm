use crate::gap2_facilities::{AIR, Op, Plan};

const SAND: &str = "minecraft:smooth_sandstone";
const GLASS: &str = "sandstorm:fulgurite_glass";

fn block(p: &mut Plan, at: [i32; 3], name: &str) {
    let name = if name.contains(':') { name.to_owned() } else { format!("minecraft:{name}") };
    p.0.push(Op::Block(at, name));
}

fn flora(p: &mut Plan, at: [i32; 3], name: &'static str) {
    p.0.push(Op::Flora(at, name));
}

fn add(a: [i32; 3], x: i32, y: i32, z: i32) -> [i32; 3] {
    [a[0] + x, a[1] + y, a[2] + z]
}

fn sign(p: &mut Plan, at: [i32; 3], lift: f64, text: &'static str) {
    p.0.push(Op::Sign([f64::from(at[0]) + 0.5, f64::from(at[1]) + lift, f64::from(at[2]) + 0.5], text));
}

fn animal(p: &mut Plan, centre: [i32; 3], x: f64, z: f64, id: &'static str) {
    let at = [f64::from(centre[0]) + x, f64::from(centre[1]) + 1.0, f64::from(centre[2]) + z];
    p.0.push(Op::Mob(id, at));
}

fn wipe(p: &mut Plan, c: [i32; 3], radius: i32, top: i32) {
    for x in -radius - 1..=radius + 1 {
        for z in -radius - 1..=radius + 1 {
            if x * x + z * z <= (radius + 1) * (radius + 1) {
                for y in -2..=top {
                    p.0.push(Op::Block(add(c, x, y, z), AIR.to_owned()));
                }
            }
        }
    }
}

fn shell(
    p: &mut Plan,
    c: [i32; 3],
    radius: i32,
    rim: &str,
    lintel: bool,
    mut floor: impl FnMut(&mut Plan, [i32; 3], i32, i32),
) {
    for x in -radius..=radius {
        for z in -radius..=radius {
            let distance = x * x + z * z;
            if distance > radius * radius {
                continue;
            }
            let at = add(c, x, 0, z);
            block(p, add(at, 0, -1, 0), SAND);
            if distance <= (radius - 1) * (radius - 1) {
                floor(p, at, x, z);
                continue;
            }
            block(p, at, rim);
            if z.abs() > 1 {
                block(p, add(at, 0, 1, 0), GLASS);
                block(p, add(at, 0, 2, 0), GLASS);
            } else if lintel {
                block(p, add(at, 0, 3, 0), rim);
            }
        }
    }
}

fn terraformer(p: &mut Plan, c: [i32; 3], cartridge: &'static str) {
    let at = add(c, 0, 1, 0);
    block(p, at, "sandstorm:atmospheric_terraformer");
    p.0.push(Op::Terraformer(at, cartridge));
}

fn incubator(p: &mut Plan, at: [i32; 3], species: &str) {
    block(p, at, "sandstorm:amniotic_incubator");
    let index = crate::proc_life::SPECIES.iter().position(|name| *name == species).unwrap_or(0);
    p.0.push(Op::Int(at, "energy", 250_000));
    p.0.push(Op::Water(at, 10_000));
    p.0.push(Op::Int(at, "biomassUnits", 32));
    p.0.push(Op::Int(at, "species", index as i32));
    p.0.push(Op::Int(at, "autoEcologicalMode", 1));
}

fn temperate(p: &mut Plan, c: [i32; 3], radius: i32, variant: usize) {
    wipe(p, c, radius, 10);
    let rim = if variant == 2 { "moss_block" } else { "cut_sandstone" };
    shell(p, c, radius, rim, false, |p, at, x, z| {
        let distance = x * x + z * z;
        let pond = (x + 4) * (x + 4) + (z - 4) * (z - 4);
        let floor = match variant {
            0 if pond <= 7 => "water",
            0 if distance % 5 == 0 => "farmland",
            0 => "grass_block",
            1 if distance % 4 == 0 => "podzol",
            1 => "grass_block",
            _ if pond <= 9 => "water",
            _ if distance % 3 == 0 => "mud",
            _ => "moss_block",
        };
        block(p, at, floor);
        let decor = (x * 17 + z * 29).abs() % 11;
        let up = add(at, 0, 1, 0);
        if floor == "water" {
            if decor == 0 {
                flora(p, up, "minecraft:lily_pad");
            }
        } else if floor == "farmland" {
            flora(p, up, if decor % 2 == 0 { "minecraft:wheat" } else { "minecraft:carrots" });
        } else if variant == 2 && decor < 2 {
            flora(p, up, if decor == 0 { "minecraft:bamboo" } else { "minecraft:fern" });
        } else if decor < 3 {
            flora(p, up, if decor == 0 { "minecraft:poppy" } else { "minecraft:short_grass" });
        }
    });
    let cartridges = [
        "sandstorm:biosphere_cartridge_plains",
        "sandstorm:biosphere_cartridge_forest",
        "sandstorm:biosphere_cartridge_jungle",
    ];
    let titles = [
        ("§a[Biosfera de Planícies - Epsilon]", "§7Agricultura, pradarias e zonas alagadas"),
        ("§2[Biosfera Florestal - Zeta]", "§7Sub-bosque, podzol e clareiras"),
        ("§d[Biosfera Tropical - Eta]", "§7Pântano, musgo e vegetação exuberante"),
    ];
    let animals = [
        [(5.5, 5.5, "minecraft:cow"), (-5.5, -5.5, "minecraft:sheep")],
        [(5.5, -5.5, "minecraft:fox"), (-5.5, 5.5, "minecraft:bee")],
        [(5.5, 5.5, "minecraft:parrot"), (-5.5, -5.5, "minecraft:frog")],
    ];
    terraformer(p, c, cartridges[variant]);
    sign(p, c, 3.4, titles[variant].0);
    sign(p, c, 3.1, titles[variant].1);
    for (x, z, id) in animals[variant] {
        animal(p, c, x, z, id);
    }
}

fn spruce(p: &mut Plan, base: [i32; 3], height: i32) {
    for y in 0..height {
        block(p, add(base, 0, y, 0), "spruce_log");
    }
    for (reach, level) in [(2i32, height - 2), (1, height - 1)] {
        for x in -reach..=reach {
            for z in -reach..=reach {
                if x.abs() + z.abs() <= 3 {
                    let at = add(base, x, level, z);
                    block(p, at, "spruce_leaves");
                    flora(p, add(at, 0, 1, 0), "minecraft:snow");
                }
            }
        }
    }
    block(p, add(base, 0, height, 0), "spruce_leaves");
    flora(p, add(base, 0, height + 1, 0), "minecraft:snow");
}

fn cryogenic(p: &mut Plan, c: [i32; 3], radius: i32) {
    wipe(p, c, radius, 14);
    shell(p, c, radius, "packed_ice", true, |p, at, x, z| {
        let ice = (x - 5) * (x - 5) + (z + 4) * (z + 4);
        let rock = (x + 6) * (x + 6) + (z - 8) * (z - 8);
        let floor = if ice <= 10 {
            "blue_ice"
        } else if ice <= 22 {
            "packed_ice"
        } else if rock <= 12 {
            if (x + z) % 2 == 0 { "calcite" } else { "packed_ice" }
        } else {
            "snow_block"
        };
        block(p, at, floor);
        let up = add(at, 0, 1, 0);
        if floor == "snow_block" {
            if x.abs() > 2 || z.abs() > 2 {
                match (x * 13 + z * 19).abs() % 11 {
                    1 | 2 => flora(p, up, "minecraft:snow"),
                    3 => flora(p, up, "sandstorm:cryo_xerophilic_lichen"),
                    4 if (x + z) % 3 == 0 => flora(p, up, "minecraft:fern"),
                    _ => {}
                }
            }
        } else if (floor == "calcite" || floor == "packed_ice") && (x * 7 + z * 5) % 6 == 0 {
            flora(p, up, "sandstorm:cryo_xerophilic_lichen");
        }
    });
    for (x, z, height) in [(-10, -7, 7), (-7, -11, 5), (-12, -2, 4), (9, 8, 6)] {
        spruce(p, add(c, x, 1, z), height);
    }
    for x in 2..=5 {
        block(p, add(c, x, 1, 9), "spruce_log");
        flora(p, add(c, x, 2, 9), "minecraft:snow");
    }
    terraformer(p, c, "sandstorm:biosphere_cartridge_cryo");
    let chiller = add(c, 3, 1, 0);
    block(p, chiller, "sandstorm:cryogenic_atmospheric_chiller");
    p.0.push(Op::Int(chiller, "energy", 500_000));
    incubator(p, add(c, -3, 1, 3), "polar_bear");
    sign(p, c, 3.4, "§b[Biosfera Criogênica - Alpha]");
    sign(p, c, 3.1, "§7Atmosfera Subzero & Permafrost");
    animal(p, c, 6.5, 6.5, "minecraft:polar_bear");
    animal(p, c, -6.5, -6.5, "minecraft:rabbit");
}

fn mushroom(p: &mut Plan, base: [i32; 3], stem: &str, stalk: i32, cap: &str, reach: i32, span: i32) {
    for y in 0..stalk {
        block(p, add(base, 0, y, 0), stem);
    }
    block(p, add(base, 0, stalk - 1, 0), "shroomlight");
    for x in -reach..=reach {
        for z in -reach..=reach {
            if x.abs() + z.abs() <= span {
                block(p, add(base, x, stalk, z), cap);
            }
        }
    }
}

fn fungal(p: &mut Plan, c: [i32; 3], radius: i32) {
    wipe(p, c, radius, 14);
    shell(p, c, radius, "crimson_nylium", true, |p, at, x, z| {
        let radio = (x - 7) * (x - 7) + (z - 6) * (z - 6);
        let warped = (x + 8) * (x + 8) + (z - 5) * (z - 5);
        let crimson = (x + 6) * (x + 6) + (z + 8) * (z + 8);
        let floor = if radio <= 18 {
            "sandstorm:radiotrophic_mycelium"
        } else if warped <= 16 {
            "warped_nylium"
        } else if crimson <= 14 {
            "crimson_nylium"
        } else {
            "mycelium"
        };
        block(p, at, floor);
        let up = add(at, 0, 1, 0);
        match floor {
            "sandstorm:radiotrophic_mycelium" => {
                if (x * 7 + z * 11) % 5 == 0 {
                    flora(p, up, "sandstorm:chitinolytic_fungus");
                }
            }
            "warped_nylium" => {
                if (x * 5 + z * 13) % 4 == 0 {
                    flora(p, up, "minecraft:warped_fungus");
                }
            }
            "crimson_nylium" => {
                if (x * 11 + z * 3) % 4 == 0 {
                    flora(p, up, "minecraft:crimson_fungus");
                }
            }
            _ => match (x * 17 + z * 7).abs() % 13 {
                1 => flora(p, up, "minecraft:brown_mushroom"),
                2 => flora(p, up, "minecraft:red_mushroom"),
                _ => {}
            },
        }
    });
    let red = add(c, 7, 1, 6);
    mushroom(p, red, "mushroom_stem", 5, "red_mushroom_block", 2, 3);
    block(p, add(red, 0, 6, 0), "red_mushroom_block");
    mushroom(p, add(c, -8, 1, 5), "mushroom_stem", 4, "brown_mushroom_block", 2, 4);
    mushroom(p, add(c, -6, 1, -7), "warped_stem", 5, "warped_wart_block", 1, 2);
    let node = add(c, 11, 1, -7);
    for (y, name) in ["mushroom_stem", "mushroom_stem", "shroomlight"].into_iter().enumerate() {
        block(p, add(node, 0, y as i32, 0), name);
    }
    terraformer(p, c, "sandstorm:biosphere_cartridge_fungal");
    incubator(p, add(c, -3, 1, 3), "cow");
    sign(p, c, 3.4, "§d[Biosfera Xeno-Fúngica - Beta]");
    sign(p, c, 3.1, "§7Micélio Radiotrófico & Esporos");
    animal(p, c, -6.5, -6.5, "minecraft:mooshroom");
    animal(p, c, 6.5, 6.5, "minecraft:frog");
}

fn palm(p: &mut Plan, base: [i32; 3], height: i32) {
    for y in 0..height {
        block(p, add(base, 0, y, 0), "jungle_log");
    }
    for x in -2i32..=2 {
        for z in -2i32..=2 {
            if x.abs() + z.abs() <= 3 {
                block(p, add(base, x, height - 1, z), "jungle_leaves");
            }
        }
    }
    block(p, add(base, 0, height, 0), "jungle_leaves");
    flora(p, add(base, 0, height - 2, -1), "minecraft:melon");
}

fn oasis_plant(hash: i32) -> Option<&'static str> {
    Some(match hash {
        1 => "minecraft:poppy",
        2 => "minecraft:cornflower",
        3 => "minecraft:fern",
        4 => "minecraft:dandelion",
        5 => "minecraft:azure_bluet",
        6 | 7 => "minecraft:short_grass",
        _ => return None,
    })
}

fn oasis(p: &mut Plan, c: [i32; 3], radius: i32) {
    wipe(p, c, radius, 14);
    shell(p, c, radius, "moss_block", true, |p, at, x, z| {
        let first = (x + 7) * (x + 7) + (z + 6) * (z + 6);
        let second = (x + 10) * (x + 10) + (z + 3) * (z + 3);
        let up = add(at, 0, 1, 0);
        if first <= 10 || second <= 6 {
            block(p, add(at, 0, -1, 0), "sea_lantern");
            block(p, at, "water");
            if (x + z) % 3 == 0 {
                flora(p, up, "minecraft:lily_pad");
            }
            return;
        }
        if first <= 16 || second <= 11 {
            let shore = if x > -8 { "sand" } else { "moss_block" };
            block(p, at, shore);
            if shore == "moss_block" {
                if (x + z) % 4 == 0 {
                    flora(p, up, "minecraft:flowering_azalea");
                } else if (x + z) % 5 == 0 {
                    flora(p, up, "minecraft:moss_carpet");
                }
            }
            return;
        }
        let xeno = (x - 7) * (x - 7) + (z - 7) * (z - 7);
        let root = ((x - 11) * (x - 11) + (z + 7) * (z + 7)).min((x + 11) * (x + 11) + (z - 8) * (z - 8));
        if xeno <= 20 {
            block(p, at, "sandstorm:xeno_grass_block");
            match (x * 7 + z * 13) % 7 {
                1 => flora(p, up, "minecraft:flowering_azalea"),
                2 => flora(p, up, "minecraft:poppy"),
                _ => {}
            }
        } else if root <= 6 {
            block(p, at, "podzol");
        } else {
            block(p, at, "grass_block");
            if (x.abs() > 2 || z.abs() > 2)
                && let Some(plant) = oasis_plant((x * 23 + z * 11).abs() % 13)
            {
                flora(p, up, plant);
            }
        }
    });
    for (x, z, height) in [(11, -7, 7), (-4, -10, 5), (-11, 8, 6)] {
        palm(p, add(c, x, 1, z), height);
    }
    for y in 1..=3 {
        block(p, add(c, -10, y, 9), "jungle_log");
    }
    block(p, add(c, -10, 4, 9), "jungle_leaves");
    for z in -5i32..=-2 {
        for y in 0..(z * 3).abs() % 4 + 2 {
            flora(p, add(c, -4, 1 + y, z), "minecraft:bamboo");
        }
    }
    terraformer(p, c, "sandstorm:biosphere_cartridge_oasis");
    incubator(p, add(c, 3, 1, -3), "cow");
    sign(p, c, 3.4, "§a[Oásis Primordial - Gamma]");
    sign(p, c, 3.1, "§7Regeneração Biológica & Hidratação");
    animal(p, c, 6.5, -6.5, "minecraft:cow");
    animal(p, c, -6.5, 6.5, "minecraft:sheep");
    animal(p, c, 4.5, 6.5, "minecraft:chicken");
}

fn magnetic(p: &mut Plan, c: [i32; 3], radius: i32) {
    wipe(p, c, radius, 14);
    shell(p, c, radius, "polished_basalt", true, |p, at, x, z| {
        let fissure = (z - (f64::from(x) * 0.7 - 1.0) as i32).abs();
        let geode = (x + 7) * (x + 7) + (z - 7) * (z - 7);
        let floor = if fissure <= 1 {
            "sandstorm:electrified_sand"
        } else if geode <= 9 {
            "amethyst_block"
        } else if geode <= 14 {
            "calcite"
        } else {
            "smooth_basalt"
        };
        block(p, at, floor);
        let up = add(at, 0, 1, 0);
        if geode <= 9 {
            match (x + z) % 3 {
                0 => flora(p, up, "minecraft:amethyst_cluster"),
                1 => flora(p, up, "minecraft:small_amethyst_bud"),
                _ => {}
            }
        } else if floor == "smooth_basalt" {
            match (x * 17 + z * 13).abs() % 11 {
                1 => flora(p, up, "minecraft:medium_amethyst_bud"),
                2 => flora(p, up, "minecraft:iron_bars"),
                _ => {}
            }
        }
    });
    for (x, z, height) in [(10, -7, 6), (9, -7, 4), (10, -6, 5), (11, -7, 3), (9, -6, 2), (11, -6, 4)] {
        let base = add(c, x, 1, z);
        for y in 0..height {
            block(p, add(base, 0, y, 0), "polished_basalt");
        }
        block(p, add(base, 0, height, 0), "smooth_basalt");
    }
    for (x, z, height) in [(-8, -9, 5), (6, 10, 3)] {
        let base = add(c, x, 1, z);
        for y in 0..height {
            block(p, add(base, 0, y, 0), "polished_basalt");
        }
        block(p, add(base, 0, height, 0), "amethyst_block");
        flora(p, add(base, 0, height + 1, 0), "minecraft:amethyst_cluster");
    }
    terraformer(p, c, "sandstorm:biosphere_cartridge_magnetic");
    incubator(p, add(c, 3, 1, 3), "wolf");
    sign(p, c, 3.4, "§6[Floresta Magnética - Delta]");
    sign(p, c, 3.1, "§7Piezoeletricidade & Eletromagnetismo");
    animal(p, c, -6.5, 6.5, "minecraft:wolf");
}

fn path(p: &mut Plan, x: i32, z: i32) {
    let light = (x + z).rem_euclid(16) == 0;
    flora(p, [x, 0, z], if light { "minecraft:sea_lantern" } else { SAND });
}

fn domes(front: i32) -> [[i32; 3]; 7] {
    let back = front + 60;
    [[-96, 0, front], [-32, 0, front], [32, 0, front], [96, 0, front], [-64, 0, back], [0, 0, back], [64, 0, back]]
}

pub fn build(p: &mut Plan, front: i32, radius: i32) {
    let back = front + 60;
    for z in 4..=front {
        for x in -2i32..=2 {
            let edge = x.abs() == 2;
            let name = if x == 0 && z % 5 == 0 {
                "sea_lantern"
            } else if edge {
                "cut_sandstone"
            } else {
                "smooth_sandstone"
            };
            block(p, [x, 0, z], name);
            if edge && (z <= 8 || z >= front - 30) {
                block(p, [x, 1, z], "sandstone_wall");
            }
        }
    }
    for x in -122i32..=122 {
        for z in front - 2..=front + 2 {
            let edge = z == front - 2 || z == front + 2;
            let name = if x % 8 == 0 && z == front {
                "sea_lantern"
            } else if edge {
                "cut_sandstone"
            } else {
                "smooth_sandstone"
            };
            block(p, [x, 0, z], name);
            if edge && (x.abs() < 4 || [16, 48, 80, 112].contains(&x.abs())) {
                block(p, [x, 1, z], "sandstone_wall");
            }
        }
    }
    let entrance = [0, 1, front - radius - 6];
    sign(p, entrance, 1.2, "§6[Complexo de Biosferas Planetárias]");
    sign(p, entrance, 0.9, "§bRestauração de Biomas & Síntese de Fauna");
    let centres = domes(front);
    cryogenic(p, centres[0], radius);
    fungal(p, centres[1], radius);
    oasis(p, centres[2], radius);
    magnetic(p, centres[3], radius);
    for (variant, centre) in centres[4..].iter().enumerate() {
        temperate(p, *centre, radius, variant);
    }
    for x in -126..=126 {
        for z in front - 2..=front + 2 {
            path(p, x, z);
        }
    }
    for x in [-64, 0, 64] {
        for z in front + 3..=back {
            path(p, x, z);
        }
    }
    for x in -78..=78 {
        for z in back - 2..=back + 2 {
            path(p, x, z);
        }
    }
    for centre in centres {
        for x in radius + 2..=radius + 5 {
            block(p, add(centre, x, 1, -4), "sandstorm:biosphere_fence");
            block(p, add(centre, x, 1, 3), "sandstorm:biosphere_fence");
        }
        block(p, add(centre, radius + 3, 1, -4), "sandstorm:biosphere_fence_gate");
        block(p, add(centre, radius + 3, 1, 3), "sandstorm:biosphere_fence_gate");
        block(p, add(centre, 0, 1, 4), "sandstorm:wireless_solar_receiver_tier2");
        for z in 0..3 {
            for y in 0..2 {
                block(p, add(centre, radius, 1 + y, z - 1), &format!("sandstorm:biosphere_door[position={z}]"));
            }
        }
    }
}
