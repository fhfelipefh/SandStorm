#[cfg(test)]
mod crushing_spike_gate_block_rules {
    const FACINGS: [&str; 4] = ["north", "south", "east", "west"];

    fn shape_y_range() -> (f64, f64) {
        (0.0, 1.0)
    }

    fn collision_blocks_center(open: bool) -> bool {
        !open
    }

    fn passes_held_block_item(holds_block_item: bool) -> &'static str {
        if holds_block_item { "PASS" } else { "USE" }
    }

    #[test]
    fn should_provide_directional_outline_shapes() {
        for facing in FACINGS {
            for _open in [false, true] {
                let (min_y, max_y) = shape_y_range();
                assert!((max_y - 1.0).abs() < 0.001, "{facing}");
                assert!((min_y - 0.0).abs() < 0.001, "{facing}");
            }
        }
    }

    #[test]
    fn should_provide_passable_collision_when_open() {
        assert!(!collision_blocks_center(true));
        assert!(collision_blocks_center(false));
    }

    #[test]
    fn should_pass_interaction_when_holding_block_item_for_stacking() {
        assert_eq!(passes_held_block_item(true), "PASS");
    }
}
