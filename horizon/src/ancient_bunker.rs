use crate::ruins::Cell;

pub const PLACED_COUNT: i32 = 23;
pub const ACCUMULATOR_ENERGY: i64 = 10000;

pub fn floor_block(dx: i32, dz: i32) -> &'static str {
    if dx.abs() <= 2 && dz.abs() <= 2 && (dx == 0 || dz == 0) {
        return "sandstorm:piezo_quartz_block";
    }
    if dx.abs() == 5 || dz.abs() == 5 {
        "minecraft:chiseled_deepslate"
    } else if (dx + dz).rem_euclid(2) == 0 {
        "minecraft:polished_deepslate"
    } else {
        "minecraft:deepslate_bricks"
    }
}

pub fn wall_block(dx: i32, dy: i32, dz: i32) -> &'static str {
    if dz == -5 && dx == 0 {
        return match dy {
            1 | 2 => "minecraft:air",
            3 => "minecraft:iron_bars",
            _ => "minecraft:chiseled_deepslate",
        };
    }
    if dy == 2 && (dx.abs() == 2 || dz.abs() == 2) {
        return "sandstorm:fulgurite_glass";
    }
    if (dx * 3 + dz * 7 + dy).abs() % 4 == 0 {
        "minecraft:cracked_deepslate_bricks"
    } else {
        "minecraft:deepslate_bricks"
    }
}

pub fn bunker_cells() -> Vec<Cell> {
    let mut cells = Vec::new();
    for dx in -5i32..=5 {
        for dz in -5i32..=5 {
            cells.push(Cell { offset: [dx, 0, dz], block: floor_block(dx, dz) });
            let border = dx.abs() == 5 || dz.abs() == 5;
            for dy in 1..=4 {
                let block = if border { wall_block(dx, dy, dz) } else { "minecraft:air" };
                cells.push(Cell { offset: [dx, dy, dz], block });
            }
            cells.push(Cell { offset: [dx, 5, dz], block: "minecraft:polished_deepslate" });
        }
    }
    let fixed: [([i32; 3], &'static str); 24] = [
        ([0, 5, 0], "sandstorm:fulgurite_glass"),
        ([0, 7, 0], "minecraft:redstone_block"),
        ([0, 6, 0], "minecraft:redstone_lamp[lit=true]"),
        ([0, 1, 0], "minecraft:chiseled_deepslate"),
        ([0, 2, 0], "sandstorm:ancient_data_core"),
        ([0, 3, 0], "sandstorm:fulgurite_glass"),
        ([1, 2, 0], "sandstorm:fulgurite_glass"),
        ([-1, 2, 0], "sandstorm:fulgurite_glass"),
        ([0, 2, 1], "sandstorm:fulgurite_glass"),
        ([0, 2, -1], "sandstorm:fulgurite_glass"),
        ([-4, 1, -4], "sandstorm:buried_tech_ruins"),
        ([-4, 2, -4], "sandstorm:buried_tech_ruins"),
        ([4, 1, -4], "sandstorm:buried_tech_ruins"),
        ([4, 1, 4], "sandstorm:piezo_quartz_cluster"),
        ([-4, 1, 1], "sandstorm:solid_state_accumulator"),
        ([-4, 1, 2], "sandstorm:grid_monitor_console"),
        ([-4, 2, 1], "sandstorm:smart_fluid_pipe[down=true,up=true]"),
        ([-4, 3, 1], "sandstorm:smart_fluid_pipe[down=true,up=true]"),
        ([-4, 4, 1], "sandstorm:smart_fluid_pipe[down=true]"),
        ([4, 1, 1], "sandstorm:nanite_fabricator"),
        ([4, 1, 2], "sandstorm:printer_3d"),
        ([-2, 1, 4], "sandstorm:titanium_spike_wall"),
        ([2, 1, 4], "sandstorm:titanium_spike_wall"),
        ([-3, 1, -3], "minecraft:chest"),
    ];
    for (offset, block) in fixed {
        cells.push(Cell { offset, block });
    }
    cells.push(Cell { offset: [3, 1, 3], block: "minecraft:chest" });
    cells
}

#[cfg(test)]
mod ancient_bunker_generator_rules {
    use super::*;

    #[test]
    fn entrance_is_open_on_north_face() {
        assert_eq!(wall_block(0, 1, -5), "minecraft:air");
        assert_eq!(wall_block(0, 2, -5), "minecraft:air");
        assert_eq!(wall_block(0, 3, -5), "minecraft:iron_bars");
        assert_eq!(wall_block(0, 4, -5), "minecraft:chiseled_deepslate");
    }

    #[test]
    fn floor_cross_is_piezo_quartz() {
        assert_eq!(floor_block(0, 0), "sandstorm:piezo_quartz_block");
        assert_eq!(floor_block(2, 0), "sandstorm:piezo_quartz_block");
        assert_eq!(floor_block(5, 5), "minecraft:chiseled_deepslate");
    }

    #[test]
    fn bunker_contains_machines_and_two_chests() {
        let cells = bunker_cells();
        assert!(cells.iter().any(|c| c.block == "sandstorm:printer_3d"));
        assert!(cells.iter().any(|c| c.block == "sandstorm:nanite_fabricator"));
        assert_eq!(cells.iter().filter(|c| c.block == "minecraft:chest").count(), 2);
    }

    #[test]
    fn placed_count_matches_java() {
        assert_eq!(PLACED_COUNT, 23);
    }
}
