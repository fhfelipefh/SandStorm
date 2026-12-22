#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Material {
    Air,
    Plain,
    Slime,
    Honey,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reaction {
    Free,
    Never,
    Popped,
    PushOnly,
    Obsidian,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cell {
    pub material: Material,
    pub reaction: Reaction,
}

pub const AIR: Cell = Cell { material: Material::Air, reaction: Reaction::Free };

impl Cell {
    fn sticky(self) -> bool {
        matches!(self.material, Material::Slime | Material::Honey)
    }
}

pub fn sticks(a: Cell, b: Cell) -> bool {
    let mixed = matches!(
        (a.material, b.material),
        (Material::Slime, Material::Honey) | (Material::Honey, Material::Slime)
    );
    !mixed && (a.sticky() || b.sticky())
}

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Plan {
    pub push: Vec<[i32; 3]>,
    pub destroy: Vec<[i32; 3]>,
}

fn along(pos: [i32; 3], step: [i32; 3], count: i32) -> [i32; 3] {
    [pos[0] + step[0] * count, pos[1] + step[1] * count, pos[2] + step[2] * count]
}

fn reverse(step: [i32; 3]) -> [i32; 3] {
    [-step[0], -step[1], -step[2]]
}

pub struct Resolver<F: Fn([i32; 3]) -> Cell> {
    cell: F,
    piston: [i32; 3],
    facing: [i32; 3],
    push: [i32; 3],
    extending: bool,
    depth: usize,
    obsidian: bool,
    plan: Plan,
}

impl<F: Fn([i32; 3]) -> Cell> Resolver<F> {
    pub fn new(cell: F, piston: [i32; 3], facing: [i32; 3], extending: bool, depth: usize, obsidian: bool) -> Self {
        let push = if extending { facing } else { reverse(facing) };
        Resolver { cell, piston, facing, push, extending, depth, obsidian, plan: Plan::default() }
    }

    pub fn pushable(&self, cell: Cell, allow_destroy: bool, from: [i32; 3]) -> bool {
        if cell.material == Material::Air {
            return true;
        }
        match cell.reaction {
            Reaction::Free => true,
            Reaction::Never => false,
            Reaction::Popped => allow_destroy,
            Reaction::PushOnly => self.push == from,
            Reaction::Obsidian => self.obsidian,
        }
    }

    pub fn resolve(mut self) -> Option<Plan> {
        let start = along(self.piston, self.facing, if self.extending { 1 } else { 2 });
        let first = (self.cell)(start);
        if !self.pushable(first, false, self.facing) {
            if self.extending && first.reaction == Reaction::Popped {
                self.plan.destroy.push(start);
                return Some(self.plan);
            }
            return None;
        }
        if !self.line(start, self.push) {
            return None;
        }
        let mut index = 0;
        while index < self.plan.push.len() {
            let pos = self.plan.push[index];
            if (self.cell)(pos).sticky() && !self.branches(pos) {
                return None;
            }
            index += 1;
        }
        Some(self.plan)
    }

    fn line(&mut self, origin: [i32; 3], from: [i32; 3]) -> bool {
        let mut state = (self.cell)(origin);
        if state.material == Material::Air
            || !self.pushable(state, false, from)
            || origin == self.piston
            || self.plan.push.contains(&origin)
        {
            return true;
        }
        let back = reverse(self.push);
        let mut count = 1;
        if count + self.plan.push.len() > self.depth {
            return false;
        }
        while state.sticky() {
            let next = along(origin, back, count as i32);
            let previous = state;
            state = (self.cell)(next);
            if state.material == Material::Air
                || !sticks(previous, state)
                || !self.pushable(state, false, back)
                || next == self.piston
            {
                break;
            }
            count += 1;
            if count + self.plan.push.len() > self.depth {
                return false;
            }
        }
        for index in (0..count).rev() {
            self.plan.push.push(along(origin, back, index as i32));
        }
        let mut added = count;
        let mut forward = 1;
        loop {
            let pos = along(origin, self.push, forward);
            if let Some(collision) = self.plan.push.iter().position(|held| *held == pos) {
                self.reorder(added, collision);
                for index in 0..=collision + added {
                    let Some(held) = self.plan.push.get(index).copied() else {
                        break;
                    };
                    if (self.cell)(held).sticky() && !self.branches(held) {
                        return false;
                    }
                }
                return true;
            }
            state = (self.cell)(pos);
            if state.material == Material::Air {
                return true;
            }
            if !self.pushable(state, true, self.push) || pos == self.piston {
                return false;
            }
            if state.reaction == Reaction::Popped {
                self.plan.destroy.push(pos);
                return true;
            }
            if self.plan.push.len() >= self.depth {
                return false;
            }
            self.plan.push.push(pos);
            added += 1;
            forward += 1;
        }
    }

    fn reorder(&mut self, count: usize, collision: usize) {
        let tail = self.plan.push.split_off(self.plan.push.len() - count);
        let middle = self.plan.push.split_off(collision);
        self.plan.push.extend(tail);
        self.plan.push.extend(middle);
    }

    fn branches(&mut self, pos: [i32; 3]) -> bool {
        let state = (self.cell)(pos);
        let axis = self.push.iter().position(|part| *part != 0);
        for (_, step, _) in crate::more_common::DIRS {
            if step.iter().position(|part| *part != 0) == axis {
                continue;
            }
            let neighbor = along(pos, step, 1);
            if sticks((self.cell)(neighbor), state) && !self.line(neighbor, step) {
                return false;
            }
        }
        true
    }
}

#[cfg(test)]
mod more_piston_structure_rules {
    use super::*;
    use std::collections::HashMap;

    const STONE: Cell = Cell { material: Material::Plain, reaction: Reaction::Free };
    const BEDROCK: Cell = Cell { material: Material::Plain, reaction: Reaction::Never };
    const TORCH: Cell = Cell { material: Material::Plain, reaction: Reaction::Popped };
    const SLIME: Cell = Cell { material: Material::Slime, reaction: Reaction::Free };
    const HONEY: Cell = Cell { material: Material::Honey, reaction: Reaction::Free };
    const OBSIDIAN: Cell = Cell { material: Material::Plain, reaction: Reaction::Obsidian };

    fn plan(blocks: &[([i32; 3], Cell)], extending: bool, depth: usize, obsidian: bool) -> Option<Plan> {
        let world: HashMap<[i32; 3], Cell> = blocks.iter().copied().collect();
        let cell = move |pos| world.get(&pos).copied().unwrap_or(AIR);
        Resolver::new(cell, [0, 0, 0], [1, 0, 0], extending, depth, obsidian).resolve()
    }

    fn row(length: i32) -> Vec<([i32; 3], Cell)> {
        (1..=length).map(|x| ([x, 0, 0], STONE)).collect()
    }

    #[test]
    fn a_line_is_pushed_up_to_the_depth_of_the_piston() {
        assert_eq!(plan(&row(7), true, 7, false).map(|found| found.push.len()), Some(7));
        assert_eq!(plan(&row(8), true, 7, false), None);
        assert_eq!(plan(&row(24), true, 24, false).map(|found| found.push.len()), Some(24));
    }

    #[test]
    fn bedrock_blocks_and_fragile_blocks_pop() {
        assert_eq!(plan(&[([1, 0, 0], STONE), ([2, 0, 0], BEDROCK)], true, 24, false), None);
        let popped = plan(&[([1, 0, 0], STONE), ([2, 0, 0], TORCH)], true, 24, false).unwrap();
        assert_eq!((popped.push.len(), popped.destroy), (1, vec![[2, 0, 0]]));
    }

    #[test]
    fn only_the_tectonic_piston_moves_obsidian() {
        assert_eq!(plan(&[([1, 0, 0], OBSIDIAN)], true, 48, false), None);
        assert_eq!(plan(&[([1, 0, 0], OBSIDIAN)], true, 48, true).map(|found| found.push.len()), Some(1));
    }

    #[test]
    fn slime_drags_its_neighbours_but_not_honey() {
        let dragged = plan(&[([1, 0, 0], SLIME), ([1, 1, 0], STONE)], true, 24, false).unwrap();
        assert!(dragged.push.contains(&[1, 1, 0]));
        let apart = plan(&[([1, 0, 0], SLIME), ([1, 1, 0], HONEY)], true, 24, false).unwrap();
        assert_eq!(apart.push, vec![[1, 0, 0]]);
    }

    #[test]
    fn a_sticky_head_pulls_the_block_two_ahead() {
        let pulled = plan(&[([2, 0, 0], STONE)], false, 24, false).unwrap();
        assert_eq!(pulled.push, vec![[2, 0, 0]]);
    }
}
