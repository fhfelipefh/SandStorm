use crate::ruins::Cell;

pub const MIN_DEPTH: i32 = 30;
pub const MAX_DEPTH: i32 = 44;

pub fn silo_y(origin_y: i32) -> i32 {
    origin_y.clamp(MIN_DEPTH, MAX_DEPTH)
}

pub fn surface_marker_cells() -> Vec<Cell> {
    vec![
        Cell { offset: [0, 0, 0], block: "minecraft:iron_block" },
        Cell { offset: [0, 1, 0], block: "sandstorm:fluid_pipe" },
        Cell { offset: [0, 2, 0], block: "minecraft:iron_bars" },
    ]
}

pub fn silo_cells() -> Vec<Cell> {
    let mut cells = Vec::new();
    for dx in -4i32..=4 {
        for dz in -4i32..=4 {
            cells.push(Cell { offset: [dx, 0, dz], block: "minecraft:polished_deepslate" });
            let edge = dx.abs() == 4 || dz.abs() == 4;
            for dy in 1..=5 {
                let block = if !edge {
                    "minecraft:air"
                } else if dy == 3 && (dx.abs() == 2 || dz.abs() == 2) {
                    "minecraft:iron_bars"
                } else {
                    "minecraft:deepslate_bricks"
                };
                cells.push(Cell { offset: [dx, dy, dz], block });
            }
            cells.push(Cell { offset: [dx, 6, dz], block: "minecraft:smooth_basalt" });
        }
    }
    cells.push(Cell { offset: [0, 1, 0], block: "minecraft:polished_deepslate" });
    cells.push(Cell { offset: [0, 2, 0], block: "minecraft:raw_copper_block" });
    cells.push(Cell { offset: [0, 3, 0], block: "minecraft:iron_block" });
    for pipe in [[0, 5, 0], [0, 5, 1], [0, 5, 2], [0, 4, 2], [0, 3, 2], [0, 2, 2]] {
        cells.push(Cell { offset: pipe, block: "sandstorm:fluid_pipe" });
    }
    cells.push(Cell { offset: [0, 1, 2], block: "sandstorm:chemical_refinery" });
    cells.push(Cell { offset: [-2, 1, -2], block: "minecraft:chest" });
    cells.push(Cell { offset: [2, 1, -2], block: "minecraft:chest" });
    cells
}

#[cfg(test)]
mod fuel_silo_generator_rules {
    use super::*;

    #[test]
    fn silo_depth_is_clamped() {
        assert_eq!(silo_y(10), 30);
        assert_eq!(silo_y(60), 44);
        assert_eq!(silo_y(35), 35);
    }

    #[test]
    fn silo_holds_refinery_and_two_chests() {
        let cells = silo_cells();
        assert!(cells.iter().any(|c| c.block == "sandstorm:chemical_refinery" && c.offset == [0, 1, 2]));
        assert_eq!(cells.iter().filter(|c| c.block == "minecraft:chest").count(), 2);
    }

    #[test]
    fn surface_marker_has_pipe_and_bars() {
        let cells = surface_marker_cells();
        assert_eq!(cells.len(), 3);
        assert!(cells.iter().any(|c| c.block == "minecraft:iron_bars"));
    }
}
