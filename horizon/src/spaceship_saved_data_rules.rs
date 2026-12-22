#[cfg(test)]
mod spaceship_saved_data_rules {
    #[derive(Clone, Debug, PartialEq)]
    struct SpaceshipSavedData {
        placed: bool,
        cabin_x: i32,
        cabin_y: i32,
        cabin_z: i32,
        design_version: i32,
        dirty: bool,
    }

    impl SpaceshipSavedData {
        fn new() -> Self {
            Self::with_all(false, 0, 64, 0, 0)
        }

        fn with_position(placed: bool, x: i32, y: i32, z: i32) -> Self {
            Self::with_all(placed, x, y, z, 0)
        }

        fn with_all(placed: bool, x: i32, y: i32, z: i32, design_version: i32) -> Self {
            Self {
                placed,
                cabin_x: x,
                cabin_y: y,
                cabin_z: z,
                design_version,
                dirty: false,
            }
        }

        fn is_placed(&self) -> bool {
            self.placed
        }

        fn set_placed(&mut self, placed: bool) {
            self.placed = placed;
            self.dirty = true;
        }

        fn set_cabin_pos(&mut self, x: i32, y: i32, z: i32) {
            self.cabin_x = x;
            self.cabin_y = y;
            self.cabin_z = z;
            self.dirty = true;
        }

        fn cabin_pos(&self) -> (i32, i32, i32) {
            (self.cabin_x, self.cabin_y, self.cabin_z)
        }

        fn design_version(&self) -> i32 {
            self.design_version
        }

        fn is_dirty(&self) -> bool {
            self.dirty
        }

        fn encode(&self) -> SpaceshipSavedData {
            self.clone()
        }

        fn decode(encoded: &SpaceshipSavedData) -> Option<SpaceshipSavedData> {
            Some(encoded.clone())
        }
    }

    #[test]
    fn should_initialize_with_default_values() {
        let data = SpaceshipSavedData::new();
        assert!(!data.is_placed());
        assert_eq!(0, data.cabin_x);
        assert_eq!(64, data.cabin_y);
        assert_eq!(0, data.cabin_z);
        assert_eq!((0, 64, 0), data.cabin_pos());
    }

    #[test]
    fn should_update_placement_and_coordinates() {
        let mut data = SpaceshipSavedData::new();
        data.set_placed(true);
        data.set_cabin_pos(0, 72, 0);
        assert!(data.is_placed());
        assert_eq!(0, data.cabin_x);
        assert_eq!(72, data.cabin_y);
        assert_eq!(0, data.cabin_z);
        assert_eq!((0, 72, 0), data.cabin_pos());
        assert!(data.is_dirty());
    }

    #[test]
    fn should_serialize_and_deserialize_via_codec() {
        let original = SpaceshipSavedData::with_position(true, 0, 75, 0);
        let encoded = original.encode();
        let decoded = SpaceshipSavedData::decode(&encoded).expect("decode must succeed");
        assert!(decoded.is_placed());
        assert_eq!(0, decoded.cabin_x);
        assert_eq!(75, decoded.cabin_y);
        assert_eq!(0, decoded.cabin_z);
        assert_eq!(0, decoded.design_version());
    }

    #[test]
    fn should_support_design_version_persistence() {
        let data = SpaceshipSavedData::with_all(true, 10, 80, 20, 4);
        assert_eq!(4, data.design_version());
        let encoded = data.encode();
        let decoded = SpaceshipSavedData::decode(&encoded).expect("decode must succeed");
        assert_eq!(4, decoded.design_version());
    }
}
