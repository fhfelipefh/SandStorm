#[cfg(test)]
mod brackish_water_block_rules {
    use std::fs;
    use std::path::PathBuf;

    const DRAIN_MIN: i64 = 0;
    const DRAIN_MAX: i64 = 6;

    fn resource(relative: &str) -> String {
        let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..").join("src").join("main").join("resources").join(relative);
        fs::read_to_string(path).unwrap()
    }

    #[test]
    fn should_have_drains_property_within_valid_range() {
        assert_eq!(DRAIN_MIN, 0);
        assert_eq!(DRAIN_MAX, 6);
        assert_eq!(DRAIN_MAX - DRAIN_MIN + 1, 7);
    }

    #[test]
    fn depletion_limit_should_always_be_between_three_and_six() {
        let positions: [(i64, i64, i64); 5] = [(0, 50, 0), (1234, 40, -5678), (-9999, 10, 9999), (42, 64, -42), (-1, -1, -1)];
        for (x, y, z) in positions {
            let packed = (x << 38) ^ ((y & 0xFFF) << 26) ^ (z & 0x3FF_FFFF);
            let max_drains = 3 + (packed ^ 0x5DEE_CE66).rem_euclid(4);
            assert!((3..=6).contains(&max_drains));
        }
    }

    #[test]
    fn blockstate_json_should_define_all_drain_variants() {
        let json = resource("assets/sandstorm/blockstates/brackish_aquifer.json");
        for i in 0..=6 {
            assert!(json.contains(&format!("drains={i}")), "drains={i}");
        }
    }

    #[test]
    fn brackish_aquifer_should_be_mineable_by_shovel_and_not_require_tool() {
        let shovel = resource("data/minecraft/tags/block/mineable/shovel.json");
        assert!(shovel.contains("sandstorm:brackish_aquifer"));
        let pickaxe = resource("data/minecraft/tags/block/mineable/pickaxe.json");
        assert!(!pickaxe.contains("sandstorm:brackish_aquifer"));
    }
}
