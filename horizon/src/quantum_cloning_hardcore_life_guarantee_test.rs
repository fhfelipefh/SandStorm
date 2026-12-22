#[cfg(test)]
mod quantum_cloning_hardcore_life_guarantee_rules {
    use crate::clone_network_saved_data::{CloneNetworkSavedData, ClonePodRecord, UNASSIGNED_OWNER};

    const OVERWORLD: &str = "minecraft:overworld";
    const NETHER: &str = "minecraft:the_nether";
    const PLAYER: u128 = 0x1000;
    const OTHER_PLAYER: u128 = 0x2000;
    const DYING_PLAYER: u128 = 0x3000;

    fn repo_path(relative: &str) -> std::path::PathBuf {
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join(relative)
    }

    fn read_repo(relative: &str) -> String {
        let path = repo_path(relative);
        std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("cannot read {}: {error}", path.display()))
    }

    fn find_any_ready_pod(data: &CloneNetworkSavedData, owner: u128) -> Option<ClonePodRecord> {
        data.get_pods_for_player(Some(owner))
            .iter()
            .find(|record| record.has_clone)
            .cloned()
            .or_else(|| data.get_entries().into_iter().flat_map(|entry| entry.pods).find(|record| record.has_clone))
    }

    #[test]
    fn should_guarantee_multiple_lives_progression_through_cloning_pods() {
        let mut data = CloneNetworkSavedData::new();
        let pod1 = (100, 64, 100);
        let pod2 = (200, 64, 200);
        let pod3 = (300, 64, 300);
        let pod4 = (400, 64, 400);
        data.register_pod(Some(PLAYER), Some(pod1), Some(OVERWORLD), Some("Pod 1 - Alpha"), true, 1000);
        data.register_pod(Some(PLAYER), Some(pod2), Some(OVERWORLD), Some("Pod 2 - Beta"), true, 1000);
        data.register_pod(Some(PLAYER), Some(pod3), Some(OVERWORLD), Some("Pod 3 - Gamma"), true, 1000);
        data.register_pod(Some(PLAYER), Some(pod4), Some(OVERWORLD), Some("Pod 4 - Delta"), true, 1000);
        let death = Some((105, 64, 105));

        let nearest = |data: &CloneNetworkSavedData| data.find_nearest_ready_pod(Some(PLAYER), death, Some(OVERWORLD)).map(|r| r.pos);

        assert_eq!(nearest(&data), Some(pod1));
        data.update_clone_status(Some(PLAYER), Some(pod1), Some(OVERWORLD), false, 1100);
        assert_eq!(nearest(&data), Some(pod2));
        data.update_clone_status(Some(PLAYER), Some(pod2), Some(OVERWORLD), false, 1200);
        assert_eq!(nearest(&data), Some(pod3));
        data.update_clone_status(Some(PLAYER), Some(pod3), Some(OVERWORLD), false, 1300);
        assert_eq!(nearest(&data), Some(pod4));
        data.update_clone_status(Some(PLAYER), Some(pod4), Some(OVERWORLD), false, 1400);
        assert_eq!(nearest(&data), None);
        data.update_clone_status(Some(PLAYER), Some(pod1), Some(OVERWORLD), true, 1500);
        assert_eq!(nearest(&data), Some(pod1));
    }

    #[test]
    fn should_fallback_to_ready_pod_across_dimensions_in_hardcore() {
        let mut data = CloneNetworkSavedData::new();
        let overworld_pod = (50, 70, 50);
        data.register_pod(Some(PLAYER), Some(overworld_pod), Some(OVERWORLD), Some("Overworld Safehouse"), true, 500);

        let nether_death = Some((1000, 30, 1000));
        let cross_dim = data.find_nearest_ready_pod(Some(PLAYER), nether_death, Some(NETHER)).cloned();
        let chosen = cross_dim.or_else(|| find_any_ready_pod(&data, PLAYER));

        let chosen = chosen.expect("cross dimension fallback must find a ready pod");
        assert_eq!(chosen.pos, overworld_pod);
        assert_eq!(chosen.dimension_id, OVERWORLD);
    }

    #[test]
    fn should_prefer_local_dimension_pod_over_cross_dimension_pod() {
        let mut data = CloneNetworkSavedData::new();
        let overworld_pod = (50, 70, 50);
        let nether_pod = (20, 40, 20);
        data.register_pod(Some(PLAYER), Some(overworld_pod), Some(OVERWORLD), Some("Overworld Safehouse"), true, 500);
        data.register_pod(Some(PLAYER), Some(nether_pod), Some(NETHER), Some("Nether Bunker"), true, 600);

        let chosen = data.find_nearest_ready_pod(Some(PLAYER), Some((25, 40, 25)), Some(NETHER)).expect("local pod");
        assert_eq!(chosen.pos, nether_pod);
        assert_eq!(chosen.dimension_id, NETHER);
    }

    #[test]
    fn should_rescue_player_using_unassigned_pod_without_prior_binding() {
        let mut data = CloneNetworkSavedData::new();
        let pod_pos = (88, 160, 44);
        data.register_pod(Some(UNASSIGNED_OWNER), Some(pod_pos), Some(OVERWORLD), Some("Showcase Pod"), true, 1000);

        let found = data.find_nearest_ready_pod(Some(DYING_PLAYER), Some((0, 160, 0)), Some(OVERWORLD));
        assert_eq!(found.map(|r| r.pos), Some(pod_pos));
        assert_eq!(find_any_ready_pod(&data, DYING_PLAYER).map(|r| r.pos), Some(pod_pos));
    }

    #[test]
    fn should_rescue_player_using_other_players_ready_pod_as_fallback() {
        let mut data = CloneNetworkSavedData::new();
        let pod_pos = (150, 64, -200);
        data.register_pod(Some(OTHER_PLAYER), Some(pod_pos), Some(OVERWORLD), Some("Player A Chamber"), true, 2000);

        let nearest = data.find_nearest_ready_pod(Some(DYING_PLAYER), Some((140, 64, -190)), Some(OVERWORLD));
        assert_eq!(nearest.map(|r| r.pos), Some(pod_pos));
        assert_eq!(find_any_ready_pod(&data, DYING_PLAYER).map(|r| r.pos), Some(pod_pos));
    }

    #[test]
    fn should_verify_quantum_sleeper_pod_block_entity_consumes_clone_state() {
        let block_entity = read_repo("src/main/java/com/fhfelipefh/sandstorm/content/block/entity/QuantumSleeperPodBlockEntity.java");
        assert!(block_entity.contains("setHasClone"));
        assert!(block_entity.contains("hasClone()"));
    }

    #[test]
    fn should_verify_hardcore_map_preservation_architecture_in_source() {
        let handler = read_repo("src/main/java/com/fhfelipefh/sandstorm/content/survival/FusedSpaceSuitHandler.java");
        assert!(handler.contains("ServerLivingEntityEvents.ALLOW_DEATH"));
        assert!(handler.contains("tryActivateQuantumClone"));
        assert!(handler.contains("newPlayer.setGameMode(GameType.SURVIVAL)"));
        assert!(handler.contains("return false;"));
        let method_index = handler.find("boolean tryActivateQuantumClone").expect("method must exist");
        let end_index = handler[method_index..].find("public static void dropNonSuitInventory").map(|offset| method_index + offset).expect("method end must exist");
        assert!(!handler[method_index..end_index].contains("isSandStormWorld"));
    }
}
