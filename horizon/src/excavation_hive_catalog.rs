use crate::wfc::DungeonComponent;
use crate::wfc::DungeonSocket::{self, Corridor as C, Door as D, Solid as S, VaultDoor as VD, VaultInterior as VI, Wall as W};

const fn comp(id: &'static str, weight: i32, unique: bool, sockets: [DungeonSocket; 4]) -> DungeonComponent {
    DungeonComponent { id, weight, unique, sockets }
}

pub fn components() -> Vec<DungeonComponent> {
    let _ = (D, VD, VI);
    vec![
        comp("excavation_entrance_shaft", 1, true, [W, W, C, W]),
        comp("excavation_stairwell_down", 1, true, [C, C, C, C]),
        comp("excavation_stairwell_up", 1, true, [C, C, C, C]),
        comp("excavation_corridor_straight", 12, false, [C, W, C, W]),
        comp("excavation_corridor_corner", 8, false, [C, C, W, W]),
        comp("excavation_corridor_t_junction", 6, false, [C, C, C, W]),
        comp("excavation_corridor_crossroad", 4, false, [C, C, C, C]),
        comp("excavation_collapsed_dead_end", 5, false, [W, W, C, W]),
        comp("excavation_worm_burrow_straight", 10, false, [C, W, C, W]),
        comp("excavation_worm_burrow_turn", 7, false, [C, C, W, W]),
        comp("excavation_industrial_breach_chamber", 6, false, [C, W, C, W]),
        comp("excavation_sandworm_incubation_nursery", 4, false, [C, W, W, W]),
        comp("excavation_piezo_geode_chamber", 4, false, [W, C, C, W]),
        comp("excavation_collapsing_gallery", 5, false, [C, C, C, W]),
        comp("macro_drill_quadrant_nw", 1, true, [W, C, C, W]),
        comp("macro_drill_quadrant_ne", 1, true, [W, C, C, C]),
        comp("macro_drill_quadrant_sw", 1, true, [C, C, W, C]),
        comp("macro_drill_quadrant_se", 1, true, [C, W, C, C]),
        comp("excavation_queens_reliquary_vault", 1, true, [W, W, C, W]),
        comp("excavation_solid_rock", 2, false, [S, S, S, S]),
    ]
}

pub fn entrance() -> DungeonComponent {
    components().into_iter().find(|c| c.id == "excavation_entrance_shaft").unwrap()
}

#[cfg(test)]
mod excavation_hive_catalog_rules {
    use super::*;
    use crate::wfc::{SplitMix, WaveFunctionCollapseSolver};

    #[test]
    fn catalog_has_expected_component_count() {
        assert_eq!(components().len(), 20);
    }

    #[test]
    fn entrance_is_unique() {
        assert!(entrance().unique);
        assert_eq!(components().iter().filter(|c| c.id == "excavation_entrance_shaft").count(), 1);
    }

    #[test]
    fn solver_fills_the_whole_grid() {
        let solver = WaveFunctionCollapseSolver::new(4, 4, &components());
        let grid = solver.solve(&mut SplitMix(7), 20);
        assert_eq!(grid.len(), 4);
        assert!(grid.iter().all(|column| column.len() == 4));
    }
}
