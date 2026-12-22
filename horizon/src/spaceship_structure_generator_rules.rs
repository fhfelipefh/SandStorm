#[cfg(test)]
mod spaceship_structure_generator_rules {
    const SIZE_X: i32 = 13;
    const SIZE_Y: i32 = 7;
    const SIZE_Z: i32 = 16;

    const PALETTE: [&str; 11] = [
        "minecraft:air",
        "minecraft:iron_block",
        "minecraft:polished_basalt",
        "minecraft:smooth_stone_slab",
        "minecraft:polished_deepslate",
        "minecraft:cut_copper",
        "minecraft:tinted_glass",
        "minecraft:sea_lantern",
        "minecraft:crying_obsidian",
        "minecraft:redstone_lamp",
        "sandstorm:printer_3d",
    ];

    const AIR: &str = "minecraft:air";
    const IRON: &str = "minecraft:iron_block";
    const BASALT: &str = "minecraft:polished_basalt";
    const SLAB: &str = "minecraft:smooth_stone_slab";
    const DEEPSLATE: &str = "minecraft:polished_deepslate";
    const COPPER: &str = "minecraft:cut_copper";
    const GLASS: &str = "minecraft:tinted_glass";
    const LIGHT: &str = "minecraft:sea_lantern";
    const REACTOR: &str = "minecraft:crying_obsidian";
    const LAMP: &str = "minecraft:redstone_lamp";
    const PRINTER: &str = "sandstorm:printer_3d";

    fn determine_block_state(x: i32, y: i32, z: i32) -> &'static str {
        if z <= 3 {
            if (4..=7).contains(&x) {
                if y == 0 {
                    return if z == 0 { COPPER } else { SLAB };
                }
                return AIR;
            }
            if (1..=2).contains(&x) && (1..=4).contains(&y) {
                if z == 0 || z == 3 || y == 1 || y == 4 {
                    return IRON;
                }
                if y == 2 && z == 2 {
                    return LIGHT;
                }
                return if x == 2 { COPPER } else { DEEPSLATE };
            }
            if (1..=2).contains(&x) && y == 0 {
                return IRON;
            }
            if x == 8 && y == 0 {
                return DEEPSLATE;
            }
            return AIR;
        }
        if z == 4 {
            if (4..=7).contains(&x) && (1..=4).contains(&y) {
                return AIR;
            }
            if y == 0 {
                return if (4..=7).contains(&x) { IRON } else { DEEPSLATE };
            }
            if y == 5 {
                if x == 5 || x == 6 {
                    return LAMP;
                }
                if x == 4 || x == 7 {
                    return BASALT;
                }
                return DEEPSLATE;
            }
            if (1..=4).contains(&y) {
                if x == 3 {
                    return if y == 3 { LIGHT } else { DEEPSLATE };
                }
                if x == 8 {
                    return if y == 3 { LAMP } else { DEEPSLATE };
                }
                if (1..=2).contains(&x) {
                    return IRON;
                }
                if (9..=11).contains(&x) {
                    return DEEPSLATE;
                }
            }
            return if y == 6 && (3..=9).contains(&x) { BASALT } else { AIR };
        }
        if (5..=13).contains(&z) {
            if y == 0 {
                if (4..=7).contains(&x) {
                    if (x == 5 || x == 6) && (z == 7 || z == 11) {
                        return LIGHT;
                    }
                    return SLAB;
                }
                return IRON;
            }
            if x == 5 && z == 12 && y == 1 {
                return PRINTER;
            }
            if (4..=7).contains(&x) && (1..=4).contains(&y) {
                return AIR;
            }
            if (x == 3 || x == 8) && (1..=4).contains(&y) {
                if y == 2 && (z == 7 || z == 10) {
                    return LIGHT;
                }
                if y == 1 && (z == 8 || z == 9) {
                    return COPPER;
                }
                return AIR;
            }
            if (1..=4).contains(&y) && (x <= 2 || x >= 9) {
                if (2..=3).contains(&y) && (7..=10).contains(&z) {
                    return GLASS;
                }
                if z % 2 == 0 {
                    return BASALT;
                }
                return IRON;
            }
            if y == 5 {
                if (3..=8).contains(&x) {
                    if (x == 5 || x == 6) && (z == 7 || z == 10) {
                        return LIGHT;
                    }
                    return IRON;
                }
                return BASALT;
            }
            if y == 6 {
                if (2..=10).contains(&x) {
                    return if x == 5 || x == 6 { BASALT } else { COPPER };
                }
                return AIR;
            }
        }
        if z >= 14 {
            if y == 0 {
                return IRON;
            }
            if z == 14 && (1..=4).contains(&y) {
                if y == 2 && (x == 5 || x == 7) {
                    return REACTOR;
                }
                if (3..=9).contains(&x) {
                    return BASALT;
                }
                return IRON;
            }
            if z == 15 && (1..=3).contains(&y) && (4..=8).contains(&x) {
                return BASALT;
            }
            if y == 5 && (3..=9).contains(&x) {
                return BASALT;
            }
            return AIR;
        }
        AIR
    }

    #[test]
    fn should_generate_and_validate_spaceship_crash_site_structure() {
        let mut blocks: Vec<(i32, i32, i32, &'static str)> = Vec::new();
        for x in 0..SIZE_X {
            for y in 0..SIZE_Y {
                for z in 0..SIZE_Z {
                    blocks.push((x, y, z, determine_block_state(x, y, z)));
                }
            }
        }

        let size = [SIZE_X, SIZE_Y, SIZE_Z];
        assert_eq!(3, size.len());
        assert_eq!(13, size[0]);
        assert_eq!(7, size[1]);
        assert_eq!(16, size[2]);

        assert!(!PALETTE.is_empty());
        for id in PALETTE.iter() {
            assert!(!id.contains("chest"), "Spaceship must not contain shared chests: {id}");
            assert!(!id.contains("barrel"), "Spaceship must not contain shared barrels: {id}");
            assert!(!id.contains("shulker"), "Spaceship must not contain shulker boxes: {id}");
            assert!(!id.contains("hopper"), "Spaceship must not contain hoppers: {id}");
        }

        assert_eq!((SIZE_X * SIZE_Y * SIZE_Z) as usize, blocks.len());
        for (_, _, _, name) in blocks.iter() {
            assert!(PALETTE.contains(name), "block state outside palette: {name}");
        }
    }
}
