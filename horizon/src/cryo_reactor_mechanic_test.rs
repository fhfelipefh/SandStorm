#[cfg(test)]
mod cryo_reactor_mechanic_rules {
    #[derive(Default)]
    struct Reactors {
        reactors: Vec<((i32, i32, i32), bool)>,
        permafrost: Vec<(i32, i32, i32)>,
    }

    impl Reactors {
        fn register_reactor(&mut self, pos: (i32, i32, i32), operational: bool) {
            self.reactors.retain(|(p, _)| *p != pos);
            self.reactors.push((pos, operational));
        }

        fn set_operational(&mut self, pos: (i32, i32, i32), operational: bool) {
            for (p, state) in self.reactors.iter_mut() {
                if *p == pos {
                    *state = operational;
                }
            }
        }

        fn is_operational(&self, pos: (i32, i32, i32)) -> bool {
            self.reactors.iter().any(|(p, s)| *p == pos && *s)
        }

        fn has_broken(&self) -> bool {
            self.reactors.iter().any(|(_, s)| !*s)
        }

        fn unregister(&mut self, pos: (i32, i32, i32)) {
            self.reactors.retain(|(p, _)| *p != pos);
        }
    }

    const REACTOR: (i32, i32, i32) = (100, 60, 100);
    const PERMAFROST: (i32, i32, i32) = (105, 60, 100);

    #[test]
    fn should_register_and_track_operational_reactor() {
        let mut reactors = Reactors::default();
        reactors.register_reactor(REACTOR, true);
        assert!(reactors.is_operational(REACTOR));
        assert!(!reactors.has_broken());
    }

    #[test]
    fn should_detect_broken_reactor_when_damaged() {
        let mut reactors = Reactors::default();
        reactors.register_reactor(REACTOR, true);
        assert!(!reactors.has_broken());
        reactors.set_operational(REACTOR, false);
        assert!(!reactors.is_operational(REACTOR));
        assert!(reactors.has_broken());
    }

    #[test]
    fn should_restore_operational_state_when_cooled() {
        let mut reactors = Reactors::default();
        reactors.register_reactor(REACTOR, false);
        assert!(reactors.has_broken());
        reactors.set_operational(REACTOR, true);
        assert!(reactors.is_operational(REACTOR));
        assert!(!reactors.has_broken());
    }

    #[test]
    fn should_track_permafrost_positions_in_manager() {
        let mut reactors = Reactors::default();
        reactors.permafrost.push(PERMAFROST);
        assert!(reactors.permafrost.contains(&PERMAFROST));
        reactors.permafrost.retain(|p| *p != PERMAFROST);
        assert!(!reactors.permafrost.contains(&PERMAFROST));
    }

    #[test]
    fn should_unregister_reactor_when_destroyed_completely() {
        let mut reactors = Reactors::default();
        reactors.register_reactor(REACTOR, true);
        assert!(reactors.is_operational(REACTOR));
        reactors.unregister(REACTOR);
        assert!(!reactors.is_operational(REACTOR));
        assert_eq!(reactors.permafrost.len(), 0);
    }
}
