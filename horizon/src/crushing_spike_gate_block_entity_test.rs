#[cfg(test)]
mod crushing_spike_gate_block_entity_rules {
    const STEP_PER_TICK: f32 = 0.1;

    struct Gate {
        progress: f32,
        open: bool,
    }

    impl Gate {
        fn new(open: bool) -> Self {
            Self { progress: if open { 0.0 } else { 1.0 }, open }
        }

        fn tick(&mut self) {
            let target = if self.open { 0.0 } else { 1.0 };
            if self.progress < target {
                self.progress = (self.progress + STEP_PER_TICK).min(target);
            } else {
                self.progress = (self.progress - STEP_PER_TICK).max(target);
            }
        }
    }

    #[test]
    fn should_animate_gradually_when_closing() {
        let mut gate = Gate::new(true);
        assert!(gate.progress.abs() < 0.01);
        gate.open = false;
        gate.tick();
        assert!(gate.progress > 0.0 && gate.progress < 1.0);
        for _ in 0..10 {
            gate.tick();
        }
        assert!((gate.progress - 1.0).abs() < 0.01);
    }

    #[test]
    fn should_animate_gradually_when_opening() {
        let mut gate = Gate::new(false);
        assert!((gate.progress - 1.0).abs() < 0.01);
        gate.open = true;
        gate.tick();
        assert!(gate.progress < 1.0 && gate.progress > 0.0);
        for _ in 0..15 {
            gate.tick();
        }
        assert!(gate.progress.abs() < 0.01);
    }
}
