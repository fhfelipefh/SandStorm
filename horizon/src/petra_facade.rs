use crate::ruins::Cell;

pub const FACADE_WIDTH: i32 = 23;
pub const FACADE_HEIGHT: i32 = 27;
pub const ROOM_SIZE: i32 = 7;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Facing {
    North,
    East,
    South,
    West,
}

impl Facing {
    pub fn step(self) -> [i32; 2] {
        match self {
            Self::North => [0, -1],
            Self::East => [1, 0],
            Self::South => [0, 1],
            Self::West => [-1, 0],
        }
    }

    pub fn opposite(self) -> Self {
        match self {
            Self::North => Self::South,
            Self::East => Self::West,
            Self::South => Self::North,
            Self::West => Self::East,
        }
    }

    pub fn clockwise(self) -> Self {
        match self {
            Self::North => Self::East,
            Self::East => Self::South,
            Self::South => Self::West,
            Self::West => Self::North,
        }
    }

    pub fn from_2d_data_value(value: i32) -> Self {
        match value.rem_euclid(4) {
            0 => Self::South,
            1 => Self::West,
            2 => Self::North,
            _ => Self::East,
        }
    }
}

fn at(lateral: Facing, lat: i32, front: Facing, forward: i32, y: i32) -> [i32; 3] {
    let l = lateral.step();
    let f = front.step();
    [l[0] * lat + f[0] * forward, y, l[1] * lat + f[1] * forward]
}

pub fn monumental_facade(outward: Facing) -> Vec<Cell> {
    let inward = outward.opposite();
    let lateral = outward.clockwise();
    let half = FACADE_WIDTH / 2;
    let mut cells = Vec::new();
    for lat in (-half - 1)..=(half + 1) {
        for front in 1..=3 {
            for y in 0..=FACADE_HEIGHT {
                cells.push(Cell { offset: at(lateral, lat, outward, front, y), block: "minecraft:air" });
            }
        }
    }
    for lat in -half..=half {
        for y in 0..=FACADE_HEIGHT {
            for depth in 0..=3 {
                let block = if y == 0 {
                    "minecraft:smooth_red_sandstone"
                } else if depth == 3 || lat == -half || lat == half || y == FACADE_HEIGHT {
                    "minecraft:red_sandstone"
                } else if y % 4 == 0 {
                    "minecraft:chiseled_red_sandstone"
                } else if y % 3 == 0 {
                    "minecraft:terracotta"
                } else {
                    "minecraft:cut_red_sandstone"
                };
                cells.push(Cell { offset: at(lateral, lat, inward, depth, y), block });
            }
        }
    }
    for lat in (-half + 1)..=(half - 1) {
        for y in 1..=12 {
            for depth in 0..=1 {
                cells.push(Cell { offset: at(lateral, lat, inward, depth, y), block: "minecraft:air" });
            }
        }
    }
    for c_lat in [-10, -6, -2, 2, 6, 10] {
        cells.push(Cell { offset: at(lateral, c_lat, outward, 0, 1), block: "minecraft:chiseled_red_sandstone" });
        for cy in 2..=11 {
            cells.push(Cell { offset: at(lateral, c_lat, outward, 0, cy), block: "minecraft:cut_red_sandstone" });
        }
        cells.push(Cell { offset: at(lateral, c_lat, outward, 0, 12), block: "minecraft:chiseled_red_sandstone" });
    }
    for px in -1..=1 {
        for py in 1..=4 {
            for depth in 0..=2 {
                cells.push(Cell { offset: at(lateral, px, inward, depth, py), block: "minecraft:air" });
            }
        }
    }
    cells
}

pub fn portal_corridor(outward: Facing, length: i32) -> Vec<Cell> {
    let inward = outward.opposite();
    let lateral = inward.clockwise();
    let mut cells = Vec::new();
    for step in 1..=length {
        for dx in -1..=1 {
            for dy in 1..=3 {
                cells.push(Cell { offset: at(lateral, dx, inward, step, dy), block: "minecraft:air" });
            }
            cells.push(Cell { offset: at(lateral, dx, inward, step, 0), block: "minecraft:cut_red_sandstone" });
            cells.push(Cell { offset: at(lateral, dx, inward, step, 4), block: "minecraft:cut_red_sandstone" });
        }
    }
    cells
}

pub fn dungeon_origin_offset(outward: Facing, grid_width: i32, grid_depth: i32) -> [i32; 3] {
    let entry_x = grid_width / 2;
    match outward {
        Facing::South => [-entry_x * ROOM_SIZE, 0, -grid_depth * ROOM_SIZE],
        Facing::North => [-entry_x * ROOM_SIZE, 0, 2],
        Facing::East => [-grid_width * ROOM_SIZE, 0, -entry_x * ROOM_SIZE],
        Facing::West => [2, 0, -entry_x * ROOM_SIZE],
    }
}

#[cfg(test)]
mod petra_cliff_dungeon_rules {
    use super::*;

    #[test]
    fn facade_dimensions_match_java_constants() {
        assert_eq!(FACADE_WIDTH, 23);
        assert_eq!(FACADE_HEIGHT, 27);
    }

    #[test]
    fn dungeon_origin_offsets_follow_facing() {
        assert_eq!(dungeon_origin_offset(Facing::South, 5, 5), [-14, 0, -35]);
        assert_eq!(dungeon_origin_offset(Facing::North, 5, 5), [-14, 0, 2]);
        assert_eq!(dungeon_origin_offset(Facing::East, 5, 5), [-35, 0, -14]);
        assert_eq!(dungeon_origin_offset(Facing::West, 5, 5), [2, 0, -14]);
    }

    #[test]
    fn facade_has_six_columns_and_portal_opening() {
        let cells = monumental_facade(Facing::South);
        let base_columns: std::collections::HashSet<i32> = cells.iter().filter(|c| c.block == "minecraft:chiseled_red_sandstone" && c.offset[1] == 1 && c.offset[2] == 0).map(|c| c.offset[0]).collect();
        assert_eq!(base_columns.len(), 6);
        assert!(cells.iter().any(|c| c.offset == [0, 2, -1] && c.block == "minecraft:air"));
    }

    #[test]
    fn clockwise_matches_minecraft() {
        assert_eq!(Facing::North.clockwise(), Facing::East);
        assert_eq!(Facing::South.clockwise(), Facing::West);
    }

    #[test]
    fn data_value_zero_is_south() {
        assert_eq!(Facing::from_2d_data_value(0), Facing::South);
    }

    #[test]
    fn corridor_connects_portal_to_vestibule() {
        let cells = portal_corridor(Facing::South, 6);
        assert_eq!(cells.len(), 6 * 3 * 5);
    }
}
