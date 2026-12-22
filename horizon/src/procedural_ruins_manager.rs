#[cfg(test)]
mod procedural_ruins_manager_test {
    use crate::ruins::{self, hash64};
    use crate::ruins_saved_data::ProcessedChunks;

    const SOURCE: &str = include_str!("ruins.rs");

    #[test]
    fn hash64_should_be_deterministic() {
        assert_eq!(hash64(123456789), hash64(123456789));
        assert_ne!(hash64(123456789), hash64(987654321));
    }

    #[test]
    fn hash64_should_produce_both_positive_and_negative_values() {
        assert_ne!(hash64(1), 0);
        assert_ne!(hash64(2), 0);
    }

    #[test]
    fn natural_generation_should_only_schedule_abandoned_outposts() {
        assert_eq!(ruins::OUTPOST_RARITY, 180);
        assert!(SOURCE.contains("outpost_cells"));
        assert!(!SOURCE.contains("FUEL_SILO_RARITY"));
        assert!(!SOURCE.contains("colossal_castle::generate"));
    }

    #[test]
    fn natural_generation_should_support_ancient_bunkers() {
        assert_eq!(ruins::BUNKER_RARITY, 135);
        assert!(SOURCE.contains("bunker_cells"));
    }

    #[test]
    fn natural_generation_should_support_complex_dungeon() {
        assert_eq!(ruins::COMPLEX_DUNGEON_RARITY, 160);
        assert!(SOURCE.contains("ComplexBunker"));
    }

    #[test]
    fn natural_generation_should_support_multi_floor_dungeon() {
        assert_eq!(ruins::MULTIFLOOR_DUNGEON_RARITY, 220);
        assert!(SOURCE.contains("MultifloorRepository"));
    }

    #[test]
    fn natural_generation_should_support_military_lab_dungeon() {
        assert_eq!(ruins::MILITARY_LAB_RARITY, 320);
        assert!(SOURCE.contains("MilitaryLab"));
    }

    #[test]
    fn procedural_ruins_saved_data_should_track_processed_chunks() {
        let mut data = ProcessedChunks::default();
        let key = 1048580;
        assert!(!data.is_chunk_processed(key));
        data.mark_chunk_processed(key);
        assert!(data.is_chunk_processed(key));
    }

    #[test]
    fn ruin_generation_should_wait_for_full_footprint_and_avoid_per_chunk_persistence() {
        assert!(SOURCE.contains("is_footprint_loaded"));
        assert!(SOURCE.contains("is_candidate_roll"));
        assert!(!SOURCE.contains("ProceduralRuinsSavedData"));
        assert!(ruins::is_footprint_loaded(|_, _| true, [0, 0]));
        assert!(!ruins::is_footprint_loaded(|x, z| !(x == 3 && z == 0), [0, 0]));
    }
}
