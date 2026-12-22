#[cfg(test)]
mod millennial_repository_dungeon_test {
    use crate::millennial_repository_catalog::components;
    use crate::wfc::{DungeonComponent, DungeonDirection, DungeonRotation, DungeonSocket, SplitMix, WaveFunctionCollapseSolver};
    use std::collections::HashMap;

    fn by_id(id: &str) -> DungeonComponent {
        components().into_iter().find(|component| component.id == id).unwrap()
    }

    fn is_wall_or_solid(socket: DungeonSocket) -> bool {
        matches!(socket, DungeonSocket::Wall | DungeonSocket::Solid)
    }

    #[test]
    fn should_provide_all_repository_components() {
        let all = components();
        assert!(!all.is_empty());
        for component in &all {
            assert!(!component.id.is_empty());
            assert!(component.weight > 0);
            for direction in DungeonDirection::ALL {
                let _: DungeonSocket = component.socket(direction);
            }
        }
    }

    #[test]
    fn should_generate_valid_connected_floor_layout() {
        let all = components();
        let solver = WaveFunctionCollapseSolver::new(4, 4, &all);
        let grid = solver.solve(&mut SplitMix(42), 20);
        assert_eq!(grid.len(), 4);
        for x in 0..4 {
            for z in 0..4 {
                let current = grid[x][z];
                for direction in DungeonDirection::ALL {
                    let (dx, dz) = direction.step();
                    let nx = x as i32 + dx;
                    let nz = z as i32 + dz;
                    if (0..4).contains(&nx) && (0..4).contains(&nz) {
                        let neighbor = grid[nx as usize][nz as usize];
                        assert!(current.socket(direction).matches(neighbor.socket(direction.opposite())));
                    }
                }
            }
        }
    }

    #[test]
    fn should_respect_boundary_constraints_on_repository_floor() {
        let all = components();
        let solver = WaveFunctionCollapseSolver::new(4, 4, &all);
        let grid = solver.solve(&mut SplitMix(999), 20);
        for x in 0..4 {
            for z in 0..4 {
                let cell = grid[x][z];
                if z == 0 {
                    assert!(is_wall_or_solid(cell.socket(DungeonDirection::North)));
                }
                if x == 3 {
                    assert!(is_wall_or_solid(cell.socket(DungeonDirection::East)));
                }
                if z == 3 {
                    assert!(is_wall_or_solid(cell.socket(DungeonDirection::South)));
                }
                if x == 0 {
                    assert!(is_wall_or_solid(cell.socket(DungeonDirection::West)));
                }
            }
        }
    }

    #[test]
    fn should_align_vertical_transitions_across_floors() {
        let all = components();
        let width: usize = 4;
        let depth: usize = 4;
        let floors = 3;
        let mut random = SplitMix(777);
        let mut previous: Option<(usize, usize)> = None;

        for floor in 0..floors {
            let mut solver = WaveFunctionCollapseSolver::new(width, depth, &all);
            if floor == 0 {
                solver.pin_anchor(width / 2, 0, by_id("repository_surface_access"), DungeonRotation::None);
                let down = (width - 1, depth - 1);
                solver.pin_anchor(down.0, down.1, by_id("repository_stairwell_down"), DungeonRotation::None);
                let grid = solver.solve(&mut random, 20);
                assert_eq!(grid[width / 2][0].id(), "repository_surface_access");
                assert_eq!(grid[down.0][down.1].id(), "repository_stairwell_down");
                previous = Some(down);
            } else if floor == floors - 1 {
                let up = previous.unwrap();
                solver.pin_anchor(up.0, up.1, by_id("repository_stairwell_up"), DungeonRotation::None);
                let vault = (if up.0 == 0 { width - 1 } else { 0 }, if up.1 == 0 { depth - 1 } else { 0 });
                solver.pin_anchor(vault.0, vault.1, by_id("repository_spent_fuel_vault"), DungeonRotation::None);
                let grid = solver.solve(&mut random, 20);
                assert_eq!(grid[up.0][up.1].id(), "repository_stairwell_up");
            } else {
                let up = previous.unwrap();
                solver.pin_anchor(up.0, up.1, by_id("repository_stairwell_up"), DungeonRotation::None);
                let down = (if up.0 == 0 { width - 1 } else { 0 }, if up.1 == 0 { depth - 1 } else { 0 });
                solver.pin_anchor(down.0, down.1, by_id("repository_cargo_hoist"), DungeonRotation::None);
                let grid = solver.solve(&mut random, 20);
                assert_eq!(grid[up.0][up.1].id(), "repository_stairwell_up");
                assert_eq!(grid[down.0][down.1].id(), "repository_cargo_hoist");
                previous = Some(down);
            }
        }
    }

    #[test]
    fn should_respect_unique_repository_components() {
        let all = components();
        let solver = WaveFunctionCollapseSolver::new(3, 3, &all);
        let grid = solver.solve(&mut SplitMix(12345), 20);
        let mut counts: HashMap<&str, usize> = HashMap::new();
        for x in 0..3 {
            for z in 0..3 {
                *counts.entry(grid[x][z].id()).or_insert(0) += 1;
            }
        }
        for id in ["repository_surface_access", "repository_spent_fuel_vault", "repository_workshop"] {
            assert!(counts.get(id).copied().unwrap_or(0) <= 1, "{id} is unique");
        }
    }
}
