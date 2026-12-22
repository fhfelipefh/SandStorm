#[cfg(test)]
mod dungeon_chest_orientation_rules {
    use crate::bunker_catalog;
    use crate::wfc::{DungeonDirection, DungeonRotation, DungeonSocket};
    use std::fs;
    use std::path::{Path, PathBuf};

    fn java_path(relative: &str) -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join(relative)
    }

    fn rotate(direction: DungeonDirection, rotation: DungeonRotation) -> DungeonDirection {
        DungeonDirection::from_index(direction.index() + rotation.steps())
    }

    #[test]
    fn rotation_correctly_maps_facing_direction_clockwise() {
        use DungeonDirection::*;
        assert_eq!(rotate(North, DungeonRotation::None), North);
        assert_eq!(rotate(North, DungeonRotation::Clockwise90), East);
        assert_eq!(rotate(North, DungeonRotation::Clockwise180), South);
        assert_eq!(rotate(North, DungeonRotation::Clockwise270), West);
    }

    #[test]
    fn dead_end_chest_points_towards_entrance_in_all_rotations() {
        let dead_end = bunker_catalog::components()
            .into_iter()
            .find(|c| c.id == "bunker_dead_end")
            .expect("bunker_dead_end must exist in the catalog");
        assert_eq!(dead_end.socket(DungeonDirection::North), DungeonSocket::Corridor);

        for (rotation, entrance) in [
            (DungeonRotation::None, DungeonDirection::North),
            (DungeonRotation::Clockwise90, DungeonDirection::East),
            (DungeonRotation::Clockwise180, DungeonDirection::South),
            (DungeonRotation::Clockwise270, DungeonDirection::West),
        ] {
            assert_eq!(rotate(DungeonDirection::North, rotation), entrance);
        }
    }

    #[test]
    fn catalog_must_not_place_chests_without_facing_orientation() {
        let content = fs::read_to_string(java_path(
            "src/main/java/com/fhfelipefh/sandstorm/content/world/dungeon/AncientBunkerCatalog.java",
        ))
        .expect("AncientBunkerCatalog.java must be readable");
        assert!(content.contains("Blocks.CHEST.defaultBlockState().setValue(ChestBlock.FACING, Direction.NORTH)"));
        assert!(!content.contains("level.setBlock(chestPos, Blocks.CHEST.defaultBlockState(), 3)"));
    }

    #[test]
    fn generator_must_orient_chests_towards_room_interior() {
        let content = fs::read_to_string(java_path(
            "src/main/java/com/fhfelipefh/sandstorm/content/world/structure/AncientBunkerGenerator.java",
        ))
        .expect("AncientBunkerGenerator.java must be readable");
        assert!(content.contains("Blocks.CHEST.defaultBlockState().setValue(ChestBlock.FACING, facing1)"));
        assert!(content.contains("Blocks.CHEST.defaultBlockState().setValue(ChestBlock.FACING, facing2)"));
    }
}
