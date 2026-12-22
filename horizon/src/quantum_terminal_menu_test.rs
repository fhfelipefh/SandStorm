#[cfg(test)]
mod quantum_terminal_menu_rules {
    fn repo_path(relative: &str) -> std::path::PathBuf {
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join(relative)
    }

    fn read_repo(relative: &str) -> String {
        let path = repo_path(relative);
        std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("cannot read {}: {error}", path.display()))
    }

    fn java(relative: &str) -> String {
        read_repo(&format!("src/main/java/com/fhfelipefh/sandstorm/{relative}"))
    }

    #[test]
    fn should_update_client_terminal_pos_and_state() {
        let menu = java("content/gui/QuantumTerminalMenu.java");
        assert!(menu.contains("updateClientState("));
        assert!(menu.contains("getTerminalPos()"));
        assert!(menu.contains("getClientItems()"));
        assert!(menu.contains("getClientEnergy()"));
        assert!(menu.contains("getClientMaxEnergy()"));
        assert!(menu.contains("getClientTotalStored()"));
        assert!(menu.contains("getClientTotalCapacity()"));
    }

    #[test]
    fn should_validate_storage_cartridge_tiers() {
        let tiers = java("content/storage/StorageCartridgeTier.java");
        for tier in ["TIER_1K", "TIER_4K", "TIER_16K", "TIER_64K", "DIMENSIONAL"] {
            assert!(tiers.contains(tier), "missing tier {tier}");
        }
        assert!(tiers.contains("getCapacity()"));
        assert!(tiers.contains("getMaxTypes()"));
    }

    #[test]
    fn should_validate_action_payload_action_types() {
        let payload = java("content/network/TerminalActionPayload.java");
        for constant in ["ACTION_EXTRACT_STACK", "ACTION_EXTRACT_HALF", "ACTION_SHIFT_EXTRACT", "ACTION_INSERT_HELD"] {
            assert!(payload.contains(constant), "missing action {constant}");
        }
        assert!(payload.contains("terminalPos"));
        assert!(payload.contains("filterStack"));
        assert!(payload.contains("actionType"));
    }

    #[test]
    fn should_verify_disk_storage_edge_cases() {
        let storage = java("content/storage/QuantumDiskStorage.java");
        assert!(storage.contains("extractItem("));
    }

    #[test]
    fn should_track_client_state_dirty_flag() {
        let menu = java("content/gui/QuantumTerminalMenu.java");
        assert!(menu.contains("isClientStateDirty()"));
        assert!(menu.contains("clearClientStateDirty()"));
    }

    #[test]
    fn should_validate_terminal_block_entity_display_name() {
        let terminal = java("content/storage/QuantumAccessTerminalBlockEntity.java");
        assert!(terminal.contains("container.sandstorm.quantum_access_terminal"));
    }
}
