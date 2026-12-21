use crate::ruins::Cell;
use crate::wfc::{DungeonDirection, DungeonRotation, DungeonSocket, RotatedComponent, SplitMix, WaveFunctionCollapseSolver};
use crate::wfc::DungeonComponent;

pub const ROOM_SIZE: i32 = 7;

pub fn shell_wall_block(lx: i32, ly: i32, lz: i32) -> &'static str {
    match (lx * 3 + lz * 7 + ly).rem_euclid(6) {
        0 => "sandstorm:weathered_reinforced_concrete",
        1 => "sandstorm:reinforced_concrete",
        2 => "minecraft:cracked_deepslate_bricks",
        _ => "minecraft:deepslate_bricks",
    }
}

pub fn base_shell(size: i32, north: DungeonSocket, east: DungeonSocket, south: DungeonSocket, west: DungeonSocket) -> Vec<Cell> {
    let mid_min = size / 2 - 1;
    let mid_max = size / 2 + 1;
    let corridor = |s: DungeonSocket| s == DungeonSocket::Corridor;
    let mut cells = Vec::new();
    for lx in 0..size {
        for lz in 0..size {
            let even = (lx + lz) % 2 == 0;
            cells.push(Cell { offset: [lx, 0, lz], block: if even { "minecraft:polished_deepslate" } else { "minecraft:deepslate_bricks" } });
            cells.push(Cell { offset: [lx, 5, lz], block: if even { "minecraft:polished_deepslate" } else { "sandstorm:reinforced_concrete" } });
            for ly in 1..=4 {
                let n = lz == 0;
                let s = lz == size - 1;
                let w = lx == 0;
                let e = lx == size - 1;
                let block = if n || s || w || e {
                    let doorway = ly <= 3
                        && ((n && corridor(north) && (mid_min..=mid_max).contains(&lx))
                            || (s && corridor(south) && (mid_min..=mid_max).contains(&lx))
                            || (e && corridor(east) && (mid_min..=mid_max).contains(&lz))
                            || (w && corridor(west) && (mid_min..=mid_max).contains(&lz)));
                    if doorway { "minecraft:air" } else { shell_wall_block(lx, ly, lz) }
                } else {
                    "minecraft:air"
                };
                cells.push(Cell { offset: [lx, ly, lz], block });
            }
        }
    }
    cells
}

pub fn rotate_cells(cells: Vec<Cell>, rotation: DungeonRotation, size: i32) -> Vec<Cell> {
    cells
        .into_iter()
        .map(|c| Cell { offset: rotation.rotate_offset(c.offset[0], c.offset[1], c.offset[2], size), block: c.block })
        .collect()
}

pub fn component_cells(cell: &RotatedComponent, size: i32) -> Vec<Cell> {
    let s = &cell.component.sockets;
    let shell = base_shell(size, s[0], s[1], s[2], s[3]);
    rotate_cells(shell, cell.rotation, size)
}

pub fn build_grid(components: &[DungeonComponent], entrance: DungeonComponent, width: usize, depth: usize, seed: u64) -> Vec<Cell> {
    build_grid_anchored(components, &[(width / 2, 0, entrance)], width, depth, seed)
}

pub fn build_grid_anchored(components: &[DungeonComponent], anchors: &[(usize, usize, DungeonComponent)], width: usize, depth: usize, seed: u64) -> Vec<Cell> {
    let mut solver = WaveFunctionCollapseSolver::new(width, depth, components);
    for (ax, az, component) in anchors {
        solver.pin_anchor(*ax, *az, *component, DungeonRotation::None);
    }
    let solution = solver.solve(&mut SplitMix(seed), 40);
    let mut out = Vec::new();
    for (gx, column) in solution.iter().enumerate() {
        for (gz, cell) in column.iter().enumerate() {
            for c in component_cells(cell, ROOM_SIZE) {
                out.push(Cell {
                    offset: [c.offset[0] + gx as i32 * ROOM_SIZE, c.offset[1], c.offset[2] + gz as i32 * ROOM_SIZE],
                    block: c.block,
                });
            }
        }
    }
    out
}

pub fn facing_for(direction: DungeonDirection) -> &'static str {
    match direction {
        DungeonDirection::North => "north",
        DungeonDirection::East => "east",
        DungeonDirection::South => "south",
        DungeonDirection::West => "west",
    }
}

#[cfg(test)]
mod ancient_bunker_complex_dungeon_rules {
    use super::*;
    use crate::bunker_catalog;

    #[test]
    fn corridor_door_is_open_three_high_and_three_wide() {
        let cells = base_shell(7, DungeonSocket::Corridor, DungeonSocket::Wall, DungeonSocket::Wall, DungeonSocket::Wall);
        let open = cells.iter().filter(|c| c.offset[2] == 0 && c.block == "minecraft:air" && c.offset[1] <= 3).count();
        assert_eq!(open, 9);
    }

    #[test]
    fn grid_covers_every_room() {
        let cells = build_grid(&bunker_catalog::components(), bunker_catalog::entrance(), 4, 4, 5);
        assert_eq!(cells.len(), 4 * 4 * (7 * 7 * 6));
    }

    #[test]
    fn rotation_keeps_shell_inside_room() {
        let cells = component_cells(&RotatedComponent { component: bunker_catalog::entrance(), rotation: DungeonRotation::Clockwise90 }, 7);
        assert!(cells.iter().all(|c| (0..7).contains(&c.offset[0]) && (0..7).contains(&c.offset[2])));
    }

    #[test]
    fn facing_names_match_directions() {
        assert_eq!(facing_for(DungeonDirection::North), "north");
    }
}
