#[cfg(test)]
mod abandoned_military_lab_dungeon_test {
    use crate::military_lab_catalog::{components, entrance};
    use crate::wfc::{DungeonComponent, DungeonDirection, DungeonRotation, DungeonSocket, RotatedComponent, SplitMix, WaveFunctionCollapseSolver};

    const SIZE: usize = 5;

    fn component(id: &str) -> DungeonComponent {
        components().into_iter().find(|c| c.id == id).unwrap()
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
    fn should_provide_all_military_lab_components() {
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
    fn should_generate_valid_connected_floor_layout() {
        let comps = components();
        let solver = WaveFunctionCollapseSolver::new(SIZE, SIZE, &comps);
        let solution = solver.solve(&mut SplitMix(42), 20);
        assert_sockets_match(&solution);
    }

    #[test]
    fn should_respect_boundary_constraints_on_military_lab_floor() {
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
    fn should_pin_anchors_correctly() {
        let comps = components();
        let mut solver = WaveFunctionCollapseSolver::new(SIZE, SIZE, &comps);
        solver.pin_anchor(2, 0, entrance(), DungeonRotation::None);
        solver.pin_anchor(2, 2, component("military_lab_stairwell_down"), DungeonRotation::None);
        let solution = solver.solve(&mut SplitMix(12345), 20);
        assert_eq!(solution[2][0].id(), "military_lab_entrance");
        assert_eq!(solution[2][2].id(), "military_lab_stairwell_down");
    }

    #[test]
    fn should_filter_stairwells_per_floor() {
        let all = components();

        let floor0: Vec<DungeonComponent> = all.iter().copied().filter(|c| c.id != "military_lab_stairwell_up").collect();
        assert!(floor0.iter().all(|c| c.id != "military_lab_stairwell_up"));
        assert!(floor0.iter().any(|c| c.id == "military_lab_stairwell_down"));

        let bottom_floor: Vec<DungeonComponent> = all.iter().copied().filter(|c| c.id != "military_lab_stairwell_down").collect();
        assert!(bottom_floor.iter().all(|c| c.id != "military_lab_stairwell_down"));
        assert!(bottom_floor.iter().any(|c| c.id == "military_lab_stairwell_up"));
    }
}
