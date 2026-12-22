use crate::dungeon_shell::{build_grid_anchored, ROOM_SIZE};
use crate::petra_catalog;
use crate::petra_facade::{dungeon_origin_offset, monumental_facade, portal_corridor, Facing};
use crate::ruins::Cell;

pub const GRID_WIDTH: usize = 5;
pub const GRID_DEPTH: usize = 5;

pub fn anchors(seed: u64) -> Vec<(usize, usize, crate::wfc::DungeonComponent)> {
    let all = petra_catalog::components();
    let find = |id: &str| all.iter().find(|c| c.id == id).copied().unwrap();
    let crypt_x = 1 + (seed % (GRID_WIDTH as u64 - 2).max(1)) as usize;
    let crypt_z = GRID_DEPTH - 1;
    let altar_x = if crypt_x <= GRID_WIDTH / 2 { (GRID_WIDTH - 2).max(1) } else { 1 };
    let altar_z = GRID_DEPTH - 2;
    vec![
        (GRID_WIDTH / 2, 0, petra_catalog::entrance()),
        (crypt_x, crypt_z, find("petra_royal_crypt")),
        (altar_x, altar_z, find("petra_sun_altar_vault")),
    ]
}

pub fn petra_cells(outward: Facing, seed: u64) -> Vec<Cell> {
    let mut cells = monumental_facade(outward);
    let origin = dungeon_origin_offset(outward, GRID_WIDTH as i32, GRID_DEPTH as i32);
    let rooms = build_grid_anchored(&petra_catalog::components(), &anchors(seed), GRID_WIDTH, GRID_DEPTH, seed);
    for c in rooms {
        cells.push(Cell { offset: [c.offset[0] + origin[0], c.offset[1] + origin[1], c.offset[2] + origin[2]], block: c.block });
    }
    cells.extend(portal_corridor(outward, 6));
    cells
}

#[cfg(test)]
mod petra_dungeon_assembly_rules {
    use super::*;

    #[test]
    fn anchors_pin_entrance_crypt_and_altar() {
        let a = anchors(7);
        assert_eq!(a.len(), 3);
        assert_eq!(a[0].2.id, "petra_entrance_vestibule");
        assert_eq!(a[1].2.id, "petra_royal_crypt");
        assert_eq!(a[2].2.id, "petra_sun_altar_vault");
        assert_eq!(a[1].1, GRID_DEPTH - 1);
    }

    #[test]
    fn assembly_includes_facade_rooms_and_corridor() {
        let cells = petra_cells(Facing::South, 3);
        assert!(cells.len() > (GRID_WIDTH * GRID_DEPTH) * (ROOM_SIZE * ROOM_SIZE * 6) as usize);
    }
}
