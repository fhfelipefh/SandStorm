use crate::wfc::DungeonComponent;
use crate::wfc::DungeonSocket::{self, Corridor as C, Door as D, Solid as S, VaultDoor as VD, VaultInterior as VI, Wall as W};

const fn comp(id: &'static str, weight: i32, unique: bool, sockets: [DungeonSocket; 4]) -> DungeonComponent {
    DungeonComponent { id, weight, unique, sockets }
}

pub fn components() -> Vec<DungeonComponent> {
    let _ = (D, VD, VI);
    vec![
        comp("repository_surface_access", 1, true, [W, W, C, W]),
        comp("repository_stairwell_down", 3, true, [W, W, C, W]),
        comp("repository_stairwell_up", 3, true, [C, W, W, W]),
        comp("repository_cargo_hoist", 3, true, [C, W, C, W]),
        comp("repository_corridor_straight", 25, false, [C, W, C, W]),
        comp("repository_corridor_corner", 20, false, [C, C, W, W]),
        comp("repository_corridor_t", 15, false, [C, C, W, C]),
        comp("repository_corridor_cross", 10, false, [C, C, C, C]),
        comp("repository_dead_end", 12, false, [C, W, W, W]),
        comp("repository_sludge_corridor", 8, false, [C, W, C, W]),
        comp("repository_waste_depot", 7, false, [W, W, C, W]),
        comp("repository_sentinel_workshop", 6, false, [C, W, C, W]),
        comp("repository_spent_fuel_vault", 1, true, [C, W, W, W]),
        comp("repository_solid_rock", 30, false, [W, W, W, W]),
    ]
}

pub fn entrance() -> DungeonComponent {
    components().into_iter().find(|c| c.id == "repository_surface_access").unwrap()
}

#[cfg(test)]
mod millennial_repository_catalog_rules {
    use super::*;
    use crate::wfc::{SplitMix, WaveFunctionCollapseSolver};

    #[test]
    fn catalog_has_expected_component_count() {
        assert_eq!(components().len(), 14);
    }

    #[test]
    fn entrance_is_unique() {
        assert!(entrance().unique);
        assert_eq!(components().iter().filter(|c| c.id == "repository_surface_access").count(), 1);
    }

    #[test]
    fn solver_fills_the_whole_grid() {
        let solver = WaveFunctionCollapseSolver::new(4, 4, &components());
        let grid = solver.solve(&mut SplitMix(7), 20);
        assert_eq!(grid.len(), 4);
        assert!(grid.iter().all(|column| column.len() == 4));
    }
}
