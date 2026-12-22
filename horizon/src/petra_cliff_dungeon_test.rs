#[cfg(test)]
mod petra_cliff_dungeon_test {
    use crate::petra_catalog;
    use crate::wfc::{DungeonComponent, DungeonDirection, DungeonRotation, DungeonSocket, RotatedComponent, SplitMix, WaveFunctionCollapseSolver};

    fn find_unique(id: &str) -> DungeonComponent {
        petra_catalog::components().into_iter().find(|c| c.id == id).expect("petra component must exist")
    }

    fn solve_grid(seed: u64, pinned: bool) -> Vec<Vec<RotatedComponent>> {
        let components = petra_catalog::components();
        let mut solver = WaveFunctionCollapseSolver::new(5, 5, &components);
        if pinned {
            solver.pin_anchor(2, 0, petra_catalog::entrance(), DungeonRotation::None);
            solver.pin_anchor(2, 4, find_unique("petra_royal_crypt"), DungeonRotation::None);
        }
        solver.solve(&mut SplitMix(seed), 30)
    }

    #[test]
    fn should_provide_all_petra_dungeon_components() {
        let components = petra_catalog::components();
        assert!(!components.is_empty());
        for component in &components {
            assert!(!component.id.is_empty());
            assert!(component.weight > 0);
            for dir in DungeonDirection::ALL {
                let _socket: DungeonSocket = component.socket(dir);
            }
        }
    }

    #[test]
    fn should_provide_entrance_vestibule_and_vaults() {
        let entrance = petra_catalog::entrance();
        let crypt = find_unique("petra_royal_crypt");
        let altar = find_unique("petra_sun_altar_vault");

        assert!(entrance.unique);
        assert!(crypt.unique);
        assert!(altar.unique);
    }

    #[test]
    fn should_generate_valid_connected_floor_layout() {
        let solution = solve_grid(12345, true);
        assert_eq!(solution.len(), 5);

        for x in 0..5i32 {
            for z in 0..5i32 {
                let current = solution[x as usize][z as usize];
                for dir in DungeonDirection::ALL {
                    let (sx, sz) = dir.step();
                    let (nx, nz) = (x + sx, z + sz);
                    if (0..5).contains(&nx) && (0..5).contains(&nz) {
                        let neighbor = solution[nx as usize][nz as usize];
                        assert!(current.socket(dir).matches(neighbor.socket(dir.opposite())));
                    }
                }
            }
        }
    }

    #[test]
    fn should_respect_boundary_constraints_on_petra_floor() {
        let solution = solve_grid(98765, false);
        let is_closed = |socket: DungeonSocket| matches!(socket, DungeonSocket::Wall | DungeonSocket::Solid);

        for x in 0..5usize {
            for z in 0..5usize {
                let cell = solution[x][z];
                if z == 0 {
                    assert!(is_closed(cell.socket(DungeonDirection::North)));
                }
                if x == 4 {
                    assert!(is_closed(cell.socket(DungeonDirection::East)));
                }
                if z == 4 {
                    assert!(is_closed(cell.socket(DungeonDirection::South)));
                }
                if x == 0 {
                    assert!(is_closed(cell.socket(DungeonDirection::West)));
                }
            }
        }
    }
}
