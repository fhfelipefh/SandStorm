#[cfg(test)]
mod abandoned_excavation_hive_dungeon_test {
    use crate::excavation_hive_catalog::components;
    use crate::wfc::{DungeonComponent, DungeonDirection, DungeonRotation, DungeonSocket, RotatedComponent, SplitMix, WaveFunctionCollapseSolver};

    const SIZE: usize = 5;

    fn component(id: &str) -> DungeonComponent {
        components().into_iter().find(|c| c.id == id).unwrap()
    }

    fn without(ids: &[&str]) -> Vec<DungeonComponent> {
        components().into_iter().filter(|c| !ids.contains(&c.id)).collect()
    }

    fn assert_sockets_match(solution: &[Vec<RotatedComponent>]) {
        assert_eq!(solution.len(), SIZE);
        for x in 0..SIZE {
            for z in 0..SIZE {
                let current = &solution[x][z];
                for dir in DungeonDirection::ALL {
                    let (dx, dz) = dir.step();
                    let nx = x as i32 + dx;
                    let nz = z as i32 + dz;
                    if nx >= 0 && nx < SIZE as i32 && nz >= 0 && nz < SIZE as i32 {
                        let neighbor = &solution[nx as usize][nz as usize];
                        assert!(current.socket(dir).matches(neighbor.socket(dir.opposite())));
                    }
                }
            }
        }
    }

    #[test]
    fn should_provide_all_excavation_hive_components() {
        let all = components();
        assert!(!all.is_empty());
        for component in &all {
            assert!(!component.id.is_empty());
            assert!(component.weight > 0);
            for dir in DungeonDirection::ALL {
                let _ = component.socket(dir);
            }
        }
    }

    #[test]
    fn should_provide_valid_macro_drill_quadrants() {
        let nw = component("macro_drill_quadrant_nw");
        let ne = component("macro_drill_quadrant_ne");
        let sw = component("macro_drill_quadrant_sw");
        let se = component("macro_drill_quadrant_se");
        assert!(nw.socket(DungeonDirection::East).matches(ne.socket(DungeonDirection::West)));
        assert!(nw.socket(DungeonDirection::South).matches(sw.socket(DungeonDirection::North)));
        assert!(ne.socket(DungeonDirection::South).matches(se.socket(DungeonDirection::North)));
        assert!(sw.socket(DungeonDirection::East).matches(se.socket(DungeonDirection::West)));
    }

    #[test]
    fn should_generate_valid_connected_floor_layout() {
        let comps = components();
        let solver = WaveFunctionCollapseSolver::new(SIZE, SIZE, &comps);
        let solution = solver.solve(&mut SplitMix(42), 20);
        assert_sockets_match(&solution);
    }

    #[test]
    fn should_respect_boundary_constraints_on_excavation_floor() {
        let comps = components();
        let solver = WaveFunctionCollapseSolver::new(SIZE, SIZE, &comps);
        let solution = solver.solve(&mut SplitMix(999), 20);
        assert_eq!(solution.len(), SIZE);
        for x in 0..SIZE {
            for z in 0..SIZE {
                let cell = &solution[x][z];
                if z == 0 {
                    assert!(matches!(cell.socket(DungeonDirection::North), DungeonSocket::Wall | DungeonSocket::Solid));
                }
                if x == SIZE - 1 {
                    assert!(matches!(cell.socket(DungeonDirection::East), DungeonSocket::Wall | DungeonSocket::Solid));
                }
                if z == SIZE - 1 {
                    assert!(matches!(cell.socket(DungeonDirection::South), DungeonSocket::Wall | DungeonSocket::Solid));
                }
                if x == 0 {
                    assert!(matches!(cell.socket(DungeonDirection::West), DungeonSocket::Wall | DungeonSocket::Solid));
                }
            }
        }
    }

    #[test]
    fn should_solve_middle_floor_with_macro_drill2x2() {
        let comps = without(&["excavation_entrance_shaft", "excavation_queens_reliquary_vault"]);
        let mut solver = WaveFunctionCollapseSolver::new(SIZE, SIZE, &comps);
        solver.pin_anchor(3, 1, component("excavation_stairwell_up"), DungeonRotation::None);
        solver.pin_anchor(3, 3, component("excavation_stairwell_down"), DungeonRotation::None);
        solver.pin_anchor(1, 1, component("macro_drill_quadrant_nw"), DungeonRotation::None);
        solver.pin_anchor(2, 1, component("macro_drill_quadrant_ne"), DungeonRotation::None);
        solver.pin_anchor(1, 2, component("macro_drill_quadrant_sw"), DungeonRotation::None);
        solver.pin_anchor(2, 2, component("macro_drill_quadrant_se"), DungeonRotation::None);
        let solution = solver.solve(&mut SplitMix(5555), 30);
        assert_sockets_match(&solution);
    }

    #[test]
    fn should_solve_bottom_floor_with_queens_vault() {
        let comps = without(&["excavation_stairwell_down", "excavation_entrance_shaft"]);
        let mut solver = WaveFunctionCollapseSolver::new(SIZE, SIZE, &comps);
        solver.pin_anchor(3, 3, component("excavation_stairwell_up"), DungeonRotation::None);
        solver.pin_anchor(1, 1, component("excavation_queens_reliquary_vault"), DungeonRotation::None);
        let solution = solver.solve(&mut SplitMix(7777), 30);
        assert_sockets_match(&solution);
    }
}
