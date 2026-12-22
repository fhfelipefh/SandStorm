use crate::wfc::DungeonComponent;
use crate::wfc::DungeonSocket::{self, Corridor as C, Door as D, Solid as S, VaultDoor as VD, VaultInterior as VI, Wall as W};

const fn comp(id: &'static str, weight: i32, unique: bool, sockets: [DungeonSocket; 4]) -> DungeonComponent {
    DungeonComponent { id, weight, unique, sockets }
}

pub fn components() -> Vec<DungeonComponent> {
    let _ = (D, VD, VI);
    vec![
        comp("military_lab_entrance", 1, true, [W, W, C, W]),
        comp("military_lab_corridor_straight", 25, false, [C, W, C, W]),
        comp("military_lab_corridor_corner", 15, false, [C, C, W, W]),
        comp("military_lab_corridor_t_junction", 12, false, [C, C, C, W]),
        comp("military_lab_corridor_crossroad", 8, false, [C, C, C, C]),
        comp("military_lab_dead_end", 10, false, [W, W, C, W]),
        comp("military_lab_specimen_containment", 10, false, [W, W, C, W]),
        comp("military_lab_ballistics_testing", 10, false, [W, W, C, W]),
        comp("military_lab_tactical_command", 8, false, [W, W, C, W]),
        comp("military_lab_armory", 8, false, [W, W, C, W]),
        comp("military_lab_cryo_stasis", 10, false, [W, W, C, W]),
        comp("military_lab_power_substation", 8, false, [W, W, C, W]),
        comp("military_lab_stairwell_down", 1, true, [C, C, C, C]),
        comp("military_lab_stairwell_up", 1, true, [C, C, C, C]),
        comp("military_lab_classified_vault", 1, true, [W, W, C, W]),
        comp("military_lab_solid_rock", 5, false, [W, W, W, W]),
    ]
}

pub fn entrance() -> DungeonComponent {
    components().into_iter().find(|c| c.id == "military_lab_entrance").unwrap()
}

#[cfg(test)]
mod military_lab_catalog_rules {
    use super::*;
    use crate::wfc::{SplitMix, WaveFunctionCollapseSolver};

    #[test]
    fn catalog_has_expected_component_count() {
        assert_eq!(components().len(), 16);
    }

    #[test]
    fn entrance_is_unique() {
        assert!(entrance().unique);
        assert_eq!(components().iter().filter(|c| c.id == "military_lab_entrance").count(), 1);
    }

    #[test]
    fn solver_fills_the_whole_grid() {
        let solver = WaveFunctionCollapseSolver::new(4, 4, &components());
        let grid = solver.solve(&mut SplitMix(7), 20);
        assert_eq!(grid.len(), 4);
        assert!(grid.iter().all(|column| column.len() == 4));
    }
}
