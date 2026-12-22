use crate::wfc::DungeonComponent;
use crate::wfc::DungeonSocket::{self, Corridor as C, Door as D, Solid as S, VaultDoor as VD, VaultInterior as VI, Wall as W};

const fn comp(id: &'static str, weight: i32, unique: bool, sockets: [DungeonSocket; 4]) -> DungeonComponent {
    DungeonComponent { id, weight, unique, sockets }
}

pub fn components() -> Vec<DungeonComponent> {
    let _ = (D, VD, VI);
    vec![
        comp("cryo_vault_entrance", 1, true, [W, W, C, W]),
        comp("cryo_vault_stairwell_down", 1, true, [C, C, C, C]),
        comp("cryo_vault_stairwell_up", 1, true, [C, C, C, C]),
        comp("cryo_vault_subzero_seed_vault", 1, true, [W, W, C, W]),
        comp("cryo_vault_stasis_bay", 2, false, [C, W, C, W]),
        comp("cryo_vault_nitrogen_compressor", 2, false, [W, C, C, C]),
        comp("cryo_vault_permafrost_chasm", 2, false, [C, W, C, W]),
        comp("cryo_vault_corridor_straight", 4, false, [C, W, C, W]),
        comp("cryo_vault_corridor_corner", 3, false, [C, C, W, W]),
        comp("cryo_vault_corridor_t_junction", 2, false, [C, C, W, C]),
        comp("cryo_vault_corridor_crossroad", 2, false, [C, C, C, C]),
        comp("cryo_vault_dead_end", 1, false, [W, W, C, W]),
        comp("cryo_vault_solid_rock", 1, false, [W, W, W, W]),
    ]
}

pub fn entrance() -> DungeonComponent {
    components().into_iter().find(|c| c.id == "cryo_vault_entrance").unwrap()
}

#[cfg(test)]
mod cryo_vault_catalog_rules {
    use super::*;
    use crate::wfc::{SplitMix, WaveFunctionCollapseSolver};

    #[test]
    fn catalog_has_expected_component_count() {
        assert_eq!(components().len(), 13);
    }

    #[test]
    fn entrance_is_unique() {
        assert!(entrance().unique);
        assert_eq!(components().iter().filter(|c| c.id == "cryo_vault_entrance").count(), 1);
    }

    #[test]
    fn solver_fills_the_whole_grid() {
        let solver = WaveFunctionCollapseSolver::new(4, 4, &components());
        let grid = solver.solve(&mut SplitMix(7), 20);
        assert_eq!(grid.len(), 4);
        assert!(grid.iter().all(|column| column.len() == 4));
    }
}
