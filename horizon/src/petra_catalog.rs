use crate::wfc::DungeonComponent;
use crate::wfc::DungeonSocket::{self, Corridor as C, Door as D, Solid as S, Wall as W};

const fn comp(id: &'static str, weight: i32, unique: bool, sockets: [DungeonSocket; 4]) -> DungeonComponent {
    DungeonComponent { id, weight, unique, sockets }
}

pub fn components() -> Vec<DungeonComponent> {
    vec![
        comp("petra_entrance_vestibule", 10, true, [C, C, D, C]),
        comp("petra_colonnade_hall", 15, false, [C, W, C, W]),
        comp("petra_pottery_sanctum", 12, false, [W, W, D, W]),
        comp("petra_statue_gallery", 10, false, [C, W, C, W]),
        comp("petra_corridor_straight", 25, false, [C, W, C, W]),
        comp("petra_corridor_corner", 20, false, [C, C, W, W]),
        comp("petra_corridor_t_junction", 15, false, [C, C, C, W]),
        comp("petra_corridor_crossroad", 10, false, [C, C, C, C]),
        comp("petra_catacomb_dead_end", 15, false, [W, W, C, W]),
        comp("petra_royal_crypt", 8, true, [W, W, D, W]),
        comp("petra_sun_altar_vault", 6, true, [W, W, D, W]),
        comp("petra_solid_rock", 5, false, [S, S, S, S]),
    ]
}

pub fn entrance() -> DungeonComponent {
    components().into_iter().find(|c| c.id == "petra_entrance_vestibule").unwrap()
}

#[cfg(test)]
mod petra_dungeon_catalog_rules {
    use super::*;
    use crate::wfc::{SplitMix, WaveFunctionCollapseSolver};

    #[test]
    fn catalog_has_twelve_components() {
        assert_eq!(components().len(), 12);
    }

    #[test]
    fn rare_rooms_are_unique() {
        let unique: Vec<_> = components().into_iter().filter(|c| c.unique).map(|c| c.id).collect();
        assert_eq!(unique, vec!["petra_entrance_vestibule", "petra_royal_crypt", "petra_sun_altar_vault"]);
    }

    #[test]
    fn solver_fills_five_by_five_grid() {
        let solver = WaveFunctionCollapseSolver::new(5, 5, &components());
        let grid = solver.solve(&mut SplitMix(3), 20);
        assert_eq!(grid.len(), 5);
    }
}
