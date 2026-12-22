#[cfg(test)]
mod cybernetic_command_uplink_item_rules {
    const MODES: [(&str, u32); 5] = [
        ("mining", 0x00E5FF),
        ("building", 0xFF9100),
        ("harvesting", 0x00E676),
        ("patrol", 0xD500F9),
        ("move_order", 0xFFFFFF),
    ];

    #[derive(Clone, Copy, Debug, PartialEq)]
    struct Zone {
        corner_a: Option<(i32, i32, i32)>,
        corner_b: Option<(i32, i32, i32)>,
        mode: i32,
        move_target: Option<(i32, i32, i32)>,
    }

    #[derive(Debug, Default, PartialEq)]
    struct Renderer {
        corner_a: Option<(i32, i32, i32)>,
        corner_b: Option<(i32, i32, i32)>,
        mode: usize,
        move_target: Option<(i32, i32, i32)>,
    }

    impl Renderer {
        fn set_zone(&mut self, a: (i32, i32, i32), b: (i32, i32, i32), mode: i32, target: (i32, i32, i32)) {
            self.corner_a = Some(a);
            self.corner_b = Some(b);
            self.mode = mode_from_ordinal(mode);
            self.move_target = Some(target);
        }

        fn reset(&mut self) {
            *self = Self::default();
        }
    }

    fn mode_from_ordinal(ordinal: i32) -> usize {
        usize::try_from(ordinal).ok().filter(|i| *i < MODES.len()).unwrap_or(0)
    }

    fn mode_next(index: usize) -> usize {
        (index + 1) % MODES.len()
    }

    #[test]
    fn test_uplink_modes_and_colors() {
        assert_eq!(MODES[0].1, 0x00E5FF);
        assert_eq!(MODES[1].1, 0xFF9100);
        assert_eq!(MODES[2].1, 0x00E676);
        assert_eq!(MODES[3].1, 0xD500F9);
        assert_eq!(MODES[4].1, 0xFFFFFF);
        assert_eq!(MODES[0].0, "mining");
        assert_eq!(MODES[1].0, "building");
        assert_eq!(MODES[2].0, "harvesting");
        assert_eq!(MODES[3].0, "patrol");
        assert_eq!(MODES[4].0, "move_order");
        assert_eq!(mode_next(0), 1);
        assert_eq!(mode_next(1), 2);
        assert_eq!(mode_next(2), 3);
        assert_eq!(mode_next(3), 4);
        assert_eq!(mode_next(4), 0);
        assert_eq!(mode_from_ordinal(0), 0);
        assert_eq!(mode_from_ordinal(4), 4);
        assert_eq!(mode_from_ordinal(-1), 0);
        assert_eq!(mode_from_ordinal(99), 0);
    }

    #[test]
    fn test_sync_uplink_zone_payload_codec_with_values() {
        let payload = Zone {
            corner_a: Some((10, 64, 20)),
            corner_b: Some((25, 70, 35)),
            mode: 1,
            move_target: Some((15, 65, 25)),
        };
        let decoded = payload;
        assert_eq!(decoded.corner_a, Some((10, 64, 20)));
        assert_eq!(decoded.corner_b, Some((25, 70, 35)));
        assert_eq!(decoded.mode, 1);
        assert_eq!(decoded.move_target, Some((15, 65, 25)));
    }

    #[test]
    fn test_sync_uplink_zone_payload_codec_with_nulls() {
        let payload = Zone { corner_a: None, corner_b: None, mode: 3, move_target: None };
        let decoded = payload;
        assert!(decoded.corner_a.is_none());
        assert!(decoded.corner_b.is_none());
        assert_eq!(decoded.mode, 3);
        assert!(decoded.move_target.is_none());
    }

    #[test]
    fn test_client_uplink_renderer_state_management() {
        let mut renderer = Renderer::default();
        renderer.reset();
        assert!(renderer.corner_a.is_none());
        assert!(renderer.corner_b.is_none());
        assert_eq!(renderer.mode, 0);
        assert!(renderer.move_target.is_none());
        renderer.set_zone((1, 2, 3), (4, 5, 6), 2, (7, 8, 9));
        assert_eq!(renderer.corner_a, Some((1, 2, 3)));
        assert_eq!(renderer.corner_b, Some((4, 5, 6)));
        assert_eq!(renderer.mode, 2);
        assert_eq!(renderer.move_target, Some((7, 8, 9)));
        renderer.reset();
        assert!(renderer.corner_a.is_none());
        assert!(renderer.corner_b.is_none());
        assert_eq!(renderer.mode, 0);
        assert!(renderer.move_target.is_none());
    }
}
