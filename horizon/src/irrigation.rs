pub const HOSE_DIRECTIONS: [&str; 5] = ["north", "south", "east", "west", "up"];
pub const PUMP_FACINGS: [&str; 4] = ["north", "south", "east", "west"];
pub const ACTIVE_VALUES: [bool; 2] = [true, false];
pub const BASE_REACH: f64 = 15.0;
pub const MIN_REACH: i64 = 3;

pub fn compute_reach(count: u32) -> i64 {
    MIN_REACH.max((BASE_REACH / (count as f64).sqrt()).round() as i64)
}

pub fn is_biosphere_barrier(block: &str) -> bool {
    matches!(
        block,
        "minecraft:tinted_glass"
            | "minecraft:iron_block"
            | "minecraft:glass"
            | "sandstorm:fulgurite_glass"
            | "sandstorm:morphing_alloy_window"
            | "sandstorm:biosphere_door"
            | "sandstorm:biosphere_fence"
            | "sandstorm:biosphere_fence_gate"
    )
}

pub fn is_obstacle(block: &str) -> bool {
    if matches!(block, "minecraft:air" | "minecraft:cave_air" | "minecraft:void_air") {
        return false;
    }
    if matches!(block, "sandstorm:irrigation_hose" | "sandstorm:irrigation_sprinkler") {
        return false;
    }
    if is_biosphere_barrier(block) {
        return true;
    }
    !matches!(block, "minecraft:water" | "minecraft:short_grass" | "minecraft:tall_grass" | "minecraft:fern")
}

pub fn is_arid_block(block: &str) -> bool {
    matches!(
        block,
        "minecraft:sand"
            | "minecraft:red_sand"
            | "minecraft:sandstone"
            | "minecraft:smooth_sandstone"
            | "minecraft:cut_sandstone"
            | "minecraft:red_sandstone"
            | "minecraft:suspicious_sand"
            | "sandstorm:salinized_sand"
    )
}

pub fn is_dirt_block(block: &str) -> bool {
    matches!(block, "minecraft:dirt" | "minecraft:coarse_dirt" | "minecraft:rooted_dirt")
}

pub fn is_grass_block(block: &str) -> bool {
    block == "minecraft:grass_block"
}

#[cfg(test)]
mod irrigation_system_test {
    use super::*;

    #[test]
    fn should_validate_hose_block_properties() {
        assert_eq!(HOSE_DIRECTIONS.len(), 5);
        assert_eq!(HOSE_DIRECTIONS[0], "north");
        assert_eq!(HOSE_DIRECTIONS[4], "up");
    }

    #[test]
    fn should_validate_sprinkler_block_properties() {
        assert_eq!(ACTIVE_VALUES.len(), 2);
        assert!(ACTIVE_VALUES.contains(&true));
        assert!(ACTIVE_VALUES.contains(&false));
    }

    #[test]
    fn should_validate_pump_block_properties() {
        assert_eq!(PUMP_FACINGS.len(), 4);
        assert_eq!(ACTIVE_VALUES.len(), 2);
        for facing in ["north", "south", "east", "west"] {
            assert!(PUMP_FACINGS.contains(&facing));
        }
    }

    #[test]
    fn should_create_valid_menu_key_for_irrigation_pump() {
        let key = "sandstorm:irrigation_pump_menu";
        assert_eq!(key.split_once(':'), Some(("sandstorm", "irrigation_pump_menu")));
    }

    #[test]
    fn test_pressure_radius_scaling_with_sprinkler_count() {
        let expected = [(1, 15), (2, 11), (3, 9), (4, 8), (9, 5), (16, 4), (25, 3), (100, 3)];
        for (count, reach) in expected {
            assert_eq!(compute_reach(count), reach, "count {count}");
        }
    }

    #[test]
    fn test_biosphere_barriers_blocked() {
        assert!(is_biosphere_barrier("minecraft:tinted_glass"));
        assert!(is_biosphere_barrier("minecraft:iron_block"));
        assert!(is_biosphere_barrier("minecraft:glass"));
        assert!(!is_biosphere_barrier("minecraft:sand"));
        assert!(!is_biosphere_barrier("minecraft:air"));
    }

    #[test]
    fn test_obstacle_detection() {
        assert!(!is_obstacle("minecraft:air"));
        assert!(!is_obstacle("minecraft:water"));
        assert!(!is_obstacle("minecraft:short_grass"));
        assert!(is_obstacle("minecraft:cobblestone"));
        assert!(is_obstacle("minecraft:stone_bricks"));
        assert!(is_obstacle("minecraft:tinted_glass"));
        assert!(is_obstacle("minecraft:glass"));
        assert!(is_obstacle("minecraft:iron_block"));
    }

    #[test]
    fn test_arid_block_identification() {
        for block in ["sand", "red_sand", "sandstone", "smooth_sandstone"] {
            assert!(is_arid_block(&format!("minecraft:{block}")));
        }
        for block in ["dirt", "grass_block", "stone", "water"] {
            assert!(!is_arid_block(&format!("minecraft:{block}")));
        }
    }

    #[test]
    fn test_dirt_and_grass_block_identification() {
        assert!(is_dirt_block("minecraft:dirt"));
        assert!(is_dirt_block("minecraft:coarse_dirt"));
        assert!(is_dirt_block("minecraft:rooted_dirt"));
        assert!(!is_dirt_block("minecraft:sand"));
        assert!(is_grass_block("minecraft:grass_block"));
        assert!(!is_grass_block("minecraft:dirt"));
    }
}
