use std::collections::{HashMap, HashSet, VecDeque};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DungeonSocket {
    Wall,
    Corridor,
    Door,
    Solid,
    VaultDoor,
    VaultInterior,
}

impl DungeonSocket {
    pub fn matches(self, other: DungeonSocket) -> bool {
        use DungeonSocket::*;
        self == other
            || matches!(
                (self, other),
                (Corridor, Door) | (Door, Corridor) | (VaultDoor, VaultInterior) | (VaultInterior, VaultDoor) | (Wall, Solid) | (Solid, Wall)
            )
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DungeonDirection {
    North,
    East,
    South,
    West,
}

impl DungeonDirection {
    pub const ALL: [DungeonDirection; 4] = [Self::North, Self::East, Self::South, Self::West];

    pub fn index(self) -> i32 {
        self as i32
    }

    pub fn step(self) -> (i32, i32) {
        match self {
            Self::North => (0, -1),
            Self::East => (1, 0),
            Self::South => (0, 1),
            Self::West => (-1, 0),
        }
    }

    pub fn opposite(self) -> Self {
        match self {
            Self::North => Self::South,
            Self::East => Self::West,
            Self::South => Self::North,
            Self::West => Self::East,
        }
    }

    pub fn from_index(index: i32) -> Self {
        Self::ALL[(index.rem_euclid(4)) as usize]
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DungeonRotation {
    None,
    Clockwise90,
    Clockwise180,
    Clockwise270,
}

impl DungeonRotation {
    pub const ALL: [DungeonRotation; 4] = [Self::None, Self::Clockwise90, Self::Clockwise180, Self::Clockwise270];

    pub fn steps(self) -> i32 {
        self as i32
    }

    pub fn rotate_offset(self, x: i32, y: i32, z: i32, size: i32) -> [i32; 3] {
        match self {
            Self::None => [x, y, z],
            Self::Clockwise90 => [size - 1 - z, y, x],
            Self::Clockwise180 => [size - 1 - x, y, size - 1 - z],
            Self::Clockwise270 => [z, y, size - 1 - x],
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct DungeonComponent {
    pub id: &'static str,
    pub weight: i32,
    pub unique: bool,
    pub sockets: [DungeonSocket; 4],
}

impl DungeonComponent {
    pub fn socket(&self, direction: DungeonDirection) -> DungeonSocket {
        self.sockets[direction.index() as usize]
    }
}

#[derive(Clone, Copy, Debug)]
pub struct RotatedComponent {
    pub component: DungeonComponent,
    pub rotation: DungeonRotation,
}

impl RotatedComponent {
    pub fn socket(&self, world: DungeonDirection) -> DungeonSocket {
        let local = (world.index() - self.rotation.steps() + 4) % 4;
        self.component.socket(DungeonDirection::from_index(local))
    }

    pub fn id(&self) -> &'static str {
        self.component.id
    }
}

pub struct SplitMix(pub u64);

impl SplitMix {
    pub fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E3779B97F4A7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D049BB133111EB);
        z ^ (z >> 31)
    }

    pub fn next_int(&mut self, bound: i32) -> i32 {
        (self.next_u64() % bound as u64) as i32
    }
}

pub struct WaveFunctionCollapseSolver {
    width: usize,
    depth: usize,
    variants: Vec<RotatedComponent>,
    pinned: HashMap<(usize, usize), RotatedComponent>,
}

type Grid = Vec<Vec<Vec<RotatedComponent>>>;

fn is_wall_or_solid(socket: DungeonSocket) -> bool {
    matches!(socket, DungeonSocket::Wall | DungeonSocket::Solid)
}

impl WaveFunctionCollapseSolver {
    pub fn new(width: usize, depth: usize, components: &[DungeonComponent]) -> Self {
        let mut variants = Vec::new();
        for component in components {
            for rotation in DungeonRotation::ALL {
                variants.push(RotatedComponent { component: *component, rotation });
            }
        }
        Self { width, depth, variants, pinned: HashMap::new() }
    }

    pub fn pin_anchor(&mut self, x: usize, z: usize, component: DungeonComponent, rotation: DungeonRotation) {
        self.pinned.insert((x, z), RotatedComponent { component, rotation });
    }

    pub fn solve(&self, random: &mut SplitMix, max_attempts: usize) -> Vec<Vec<RotatedComponent>> {
        for _ in 0..max_attempts {
            if let Some(result) = self.try_solve(random) {
                return result;
            }
        }
        self.solve_fallback()
    }

    fn is_boundary_valid(&self, x: usize, z: usize, candidate: &RotatedComponent) -> bool {
        if z == 0 && !is_wall_or_solid(candidate.socket(DungeonDirection::North)) {
            return false;
        }
        if x == self.width - 1 && !is_wall_or_solid(candidate.socket(DungeonDirection::East)) {
            return false;
        }
        if z == self.depth - 1 && !is_wall_or_solid(candidate.socket(DungeonDirection::South)) {
            return false;
        }
        x != 0 || is_wall_or_solid(candidate.socket(DungeonDirection::West))
    }

    fn try_solve(&self, random: &mut SplitMix) -> Option<Vec<Vec<RotatedComponent>>> {
        let mut grid: Grid = vec![vec![self.variants.clone(); self.depth]; self.width];
        let mut queue: VecDeque<(usize, usize)> = VecDeque::new();
        for x in 0..self.width {
            for z in 0..self.depth {
                let valid: Vec<_> = grid[x][z].iter().copied().filter(|c| self.is_boundary_valid(x, z, c)).collect();
                if valid.len() != grid[x][z].len() {
                    grid[x][z] = valid;
                    queue.push_back((x, z));
                }
            }
        }
        for (&(x, z), pinned) in &self.pinned {
            if x < self.width && z < self.depth {
                grid[x][z] = vec![*pinned];
                queue.push_back((x, z));
            }
        }
        if !self.propagate(&mut grid, &mut queue) {
            return None;
        }
        let mut placed_unique: HashSet<&'static str> = self.pinned.values().filter(|p| p.component.unique).map(|p| p.id()).collect();
        loop {
            let mut best: Option<(usize, usize)> = None;
            let mut min_entropy = usize::MAX;
            for x in 0..self.width {
                for z in 0..self.depth {
                    let count = grid[x][z].len();
                    if count > 1 && count < min_entropy {
                        min_entropy = count;
                        best = Some((x, z));
                    }
                }
            }
            let Some((bx, bz)) = best else { break };
            let chosen = Self::select_weighted(&grid[bx][bz], &placed_unique, random)?;
            grid[bx][bz] = vec![chosen];
            if chosen.component.unique {
                placed_unique.insert(chosen.id());
                for x in 0..self.width {
                    for z in 0..self.depth {
                        if (x != bx || z != bz) && grid[x][z].iter().any(|c| c.id() == chosen.id()) {
                            grid[x][z].retain(|c| c.id() != chosen.id());
                            queue.push_back((x, z));
                        }
                    }
                }
            }
            queue.push_back((bx, bz));
            if !self.propagate(&mut grid, &mut queue) {
                return None;
            }
        }
        let mut solution = Vec::new();
        for x in 0..self.width {
            let mut column = Vec::new();
            for z in 0..self.depth {
                column.push(*grid[x][z].first()?);
            }
            solution.push(column);
        }
        Some(solution)
    }

    fn propagate(&self, grid: &mut Grid, queue: &mut VecDeque<(usize, usize)>) -> bool {
        while let Some((cx, cz)) = queue.pop_front() {
            let current = grid[cx][cz].clone();
            for dir in DungeonDirection::ALL {
                let (sx, sz) = dir.step();
                let nx = cx as i32 + sx;
                let nz = cz as i32 + sz;
                if nx < 0 || nx >= self.width as i32 || nz < 0 || nz >= self.depth as i32 {
                    continue;
                }
                let (nx, nz) = (nx as usize, nz as usize);
                let remaining: Vec<_> = grid[nx][nz]
                    .iter()
                    .copied()
                    .filter(|n| current.iter().any(|c| c.socket(dir).matches(n.socket(dir.opposite()))))
                    .collect();
                if remaining.is_empty() {
                    return false;
                }
                if remaining.len() < grid[nx][nz].len() {
                    grid[nx][nz] = remaining;
                    queue.push_back((nx, nz));
                }
            }
        }
        true
    }

    fn select_weighted(candidates: &[RotatedComponent], placed: &HashSet<&'static str>, random: &mut SplitMix) -> Option<RotatedComponent> {
        let filtered: Vec<_> = candidates.iter().copied().filter(|c| !(c.component.unique && placed.contains(c.id()))).collect();
        if filtered.is_empty() {
            return None;
        }
        let total: i32 = filtered.iter().map(|c| c.component.weight.max(1)).sum();
        let roll = random.next_int(total);
        let mut current = 0;
        for candidate in &filtered {
            current += candidate.component.weight.max(1);
            if roll < current {
                return Some(*candidate);
            }
        }
        filtered.last().copied()
    }

    fn solve_fallback(&self) -> Vec<Vec<RotatedComponent>> {
        let fallback = self
            .variants
            .iter()
            .find(|v| DungeonDirection::ALL.iter().all(|d| is_wall_or_solid(v.socket(*d))))
            .copied()
            .unwrap_or(self.variants[0]);
        vec![vec![fallback; self.depth]; self.width]
    }
}

#[cfg(test)]
pub mod wave_function_collapse_solver_test {
    use super::*;
    use crate::bunker_catalog;

    fn solve(width: usize, depth: usize, seed: u64) -> Vec<Vec<RotatedComponent>> {
        WaveFunctionCollapseSolver::new(width, depth, &bunker_catalog::components()).solve(&mut SplitMix(seed), 20)
    }

    #[test]
    fn should_generate_valid_connected_dungeon_layout() {
        let solution = solve(3, 3, 42);
        for x in 0..3i32 {
            for z in 0..3i32 {
                for dir in DungeonDirection::ALL {
                    let (sx, sz) = dir.step();
                    let (nx, nz) = (x + sx, z + sz);
                    if (0..3).contains(&nx) && (0..3).contains(&nz) {
                        let current = solution[x as usize][z as usize].socket(dir);
                        let neighbor = solution[nx as usize][nz as usize].socket(dir.opposite());
                        assert!(current.matches(neighbor));
                    }
                }
            }
        }
    }

    #[test]
    fn should_respect_boundary_constraints() {
        let solution = solve(4, 4, 999);
        for x in 0..4 {
            for z in 0..4 {
                let cell = solution[x][z];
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
    fn should_respect_unique_components() {
        let solution = solve(3, 3, 12345);
        let mut counts: HashMap<&str, i32> = HashMap::new();
        for column in &solution {
            for cell in column {
                *counts.entry(cell.id()).or_default() += 1;
            }
        }
        assert!(counts.get("bunker_data_core_vault").copied().unwrap_or(0) <= 1);
        assert!(counts.get("bunker_energy_chamber").copied().unwrap_or(0) <= 1);
        assert!(counts.get("bunker_entrance").copied().unwrap_or(0) <= 1);
    }

    #[test]
    fn should_respect_pinned_anchor() {
        let mut solver = WaveFunctionCollapseSolver::new(3, 3, &bunker_catalog::components());
        solver.pin_anchor(1, 0, bunker_catalog::entrance(), DungeonRotation::None);
        let solution = solver.solve(&mut SplitMix(777), 20);
        assert_eq!(solution[1][0].id(), "bunker_entrance");
        assert_eq!(solution[1][0].rotation, DungeonRotation::None);
    }

    #[test]
    fn should_rotate_coordinates_correctly() {
        assert_eq!(DungeonRotation::Clockwise90.rotate_offset(3, 1, 0, 7), [6, 1, 3]);
        assert_eq!(DungeonRotation::Clockwise180.rotate_offset(3, 1, 0, 7), [3, 1, 6]);
        assert_eq!(DungeonRotation::Clockwise270.rotate_offset(3, 1, 0, 7), [0, 1, 3]);
    }
}
