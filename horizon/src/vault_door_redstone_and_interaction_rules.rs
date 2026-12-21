#[cfg(test)]
mod vault_door_redstone_and_interaction_rules {
    use std::collections::HashSet;

    type Pos = (i32, i32, i32);

    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    enum Facing {
        North,
        South,
        East,
        West,
    }

    const FACINGS: [Facing; 4] = [Facing::North, Facing::South, Facing::East, Facing::West];

    impl Facing {
        fn offset(self) -> (i32, i32, i32) {
            match self {
                Facing::North => (0, 0, -1),
                Facing::South => (0, 0, 1),
                Facing::East => (1, 0, 0),
                Facing::West => (-1, 0, 0),
            }
        }

        fn clockwise(self) -> Facing {
            match self {
                Facing::North => Facing::East,
                Facing::East => Facing::South,
                Facing::South => Facing::West,
                Facing::West => Facing::North,
            }
        }

        fn counter_clockwise(self) -> Facing {
            match self {
                Facing::North => Facing::West,
                Facing::West => Facing::South,
                Facing::South => Facing::East,
                Facing::East => Facing::North,
            }
        }

        fn is_z_axis(self) -> bool {
            matches!(self, Facing::North | Facing::South)
        }
    }

    fn relative(pos: Pos, dir: Facing, dist: i32) -> Pos {
        let (dx, _, dz) = dir.offset();
        (pos.0 + dx * dist, pos.1, pos.2 + dz * dist)
    }

    fn get_relative_pos(controller: Pos, facing: Facing, col: i32, row: i32) -> Pos {
        let col_offset = col - 1;
        let dir = if col_offset < 0 {
            facing.counter_clockwise()
        } else {
            facing.clockwise()
        };
        let dist = col_offset.abs();
        let p = relative(controller, dir, dist);
        (p.0, p.1 + row, p.2)
    }

    fn get_controller_pos(dummy: Pos, facing: Facing, col: i32, row: i32) -> Pos {
        let col_offset = col - 1;
        let reverse = if col_offset < 0 {
            facing.clockwise()
        } else {
            facing.counter_clockwise()
        };
        let dist = col_offset.abs();
        let p = relative(dummy, reverse, dist);
        (p.0, p.1 - row, p.2)
    }

    const TOTAL_ANIMATION_TICKS: f32 = 60.0;

    struct Animation {
        progress: f32,
        prev_progress: f32,
    }

    impl Animation {
        fn new(open: bool) -> Self {
            let progress = if open { 1.0 } else { 0.0 };
            Self {
                progress,
                prev_progress: progress,
            }
        }

        fn tick(&mut self, open: bool) {
            self.prev_progress = self.progress;
            let step = 1.0 / TOTAL_ANIMATION_TICKS;
            if open && self.progress < 1.0 {
                self.progress = (self.progress + step).min(1.0);
            } else if !open && self.progress > 0.0 {
                self.progress = (self.progress - step).max(0.0);
            }
        }

        fn get_progress(&self, partial_tick: f32) -> f32 {
            let lerped = self.prev_progress + partial_tick * (self.progress - self.prev_progress);
            lerped.clamp(0.0, 1.0)
        }
    }

    fn near(actual: f32, expected: f32) {
        assert!(
            (actual - expected).abs() <= 0.001,
            "expected {expected}, got {actual}"
        );
    }

    #[test]
    fn should_verify_bijective_mapping_between_controller_and_all_dummy_positions() {
        let controller = (100, 64, -200);

        for facing in FACINGS {
            for col in 0..=2 {
                for row in 0..=2 {
                    let dummy = get_relative_pos(controller, facing, col, row);
                    assert_eq!(controller, get_controller_pos(dummy, facing, col, row));
                }
            }
        }
    }

    #[test]
    fn should_produce_nine_unique_coplanar_positions_per_facing() {
        let controller = (0, 10, 0);

        for facing in FACINGS {
            let mut unique: HashSet<Pos> = HashSet::new();
            for col in 0..=2 {
                for row in 0..=2 {
                    let pos = get_relative_pos(controller, facing, col, row);
                    unique.insert(pos);
                    assert_eq!(10 + row, pos.1);
                }
            }
            assert_eq!(9, unique.len());

            for p in &unique {
                if facing.is_z_axis() {
                    assert_eq!(controller.2, p.2);
                } else {
                    assert_eq!(controller.0, p.0);
                }
            }
        }
    }

    #[test]
    fn should_verify_controller_origin_identity_at_col_one_row_zero() {
        let controller = (42, 64, -77);

        for facing in FACINGS {
            assert_eq!(controller, get_relative_pos(controller, facing, 1, 0));
        }
    }

    #[test]
    fn should_advance_and_interpolate_animation_progress_correctly() {
        let mut entity = Animation::new(false);

        near(entity.get_progress(0.0), 0.0);
        near(entity.get_progress(1.0), 0.0);

        for tick in 1..=60 {
            entity.tick(true);
            let expected = tick as f32 / 60.0;
            near(entity.get_progress(1.0), expected);
        }

        near(entity.get_progress(1.0), 1.0);
        entity.tick(true);
        near(entity.get_progress(1.0), 1.0);

        for tick in 1..=60 {
            entity.tick(false);
            let expected = 1.0 - tick as f32 / 60.0;
            near(entity.get_progress(1.0), expected);
        }
        near(entity.get_progress(1.0), 0.0);
    }

    #[test]
    fn should_remain_bounded_under_repeated_state_toggles_without_flickering() {
        let mut entity = Animation::new(false);

        for i in 0..200 {
            entity.tick(i % 2 == 0);
            let progress = entity.get_progress(0.5);
            assert!(progress >= 0.0);
            assert!(progress <= 1.0);
        }
    }
}
