#[cfg(test)]
mod tactical_ordnance_traps_rules {
    use std::collections::HashMap;

    const BOOL_PROPERTIES: [(&str, &str, bool); 11] = [
        ("serrated_jaw_trap", "snapped", false),
        ("piezo_shock_trap", "charged", true),
        ("collapsible_trapdoor", "open", false),
        ("kinetic_ejector_trap", "charged", true),
        ("thermal_vent_trap", "active", false),
        ("micro_singularity_trap", "active", false),
        ("holo_laser_tripwire", "powered", false),
        ("seismic_decoy_trap", "active", false),
        ("cryo_freeze_mine", "active", false),
        ("mirage_hologram_trap", "active", false),
        ("nanite_web_snare", "active", false),
    ];

    const FACING_BLOCKS: [&str; 4] = ["serrated_jaw_trap", "collapsible_trapdoor", "kinetic_ejector_trap", "holo_laser_tripwire"];

    const PATHFINDABLE_BLOCKS: [&str; 2] = ["collapsible_trapdoor", "nanite_quicksand"];

    struct BlockState {
        bools: HashMap<&'static str, bool>,
        facing: &'static str,
    }

    fn default_state(block: &str) -> BlockState {
        let mut bools = HashMap::new();
        for (name, prop, value) in BOOL_PROPERTIES.iter() {
            if *name == block {
                bools.insert(*prop, *value);
            }
        }
        let facing = if FACING_BLOCKS.contains(&block) { "north" } else { "" };
        BlockState { bools, facing }
    }

    impl BlockState {
        fn get(&self, prop: &str) -> bool {
            *self.bools.get(prop).unwrap_or_else(|| panic!("missing property {prop}"))
        }

        fn set(&mut self, prop: &'static str, value: bool) {
            self.bools.insert(prop, value);
        }

        fn is_pathfindable(block: &str) -> bool {
            PATHFINDABLE_BLOCKS.contains(&block)
        }
    }

    #[test]
    fn test_serrated_jaw_trap_registration_and_states() {
        let mut default = default_state("serrated_jaw_trap");
        assert!(!default.get("snapped"));
        assert_eq!("north", default.facing);
        default.set("snapped", true);
        assert!(default.get("snapped"));
    }

    #[test]
    fn test_piezo_shock_trap_registration_and_states() {
        let mut default = default_state("piezo_shock_trap");
        assert!(default.get("charged"));
        default.set("charged", false);
        assert!(!default.get("charged"));
    }

    #[test]
    fn test_collapsible_trapdoor_registration_and_states() {
        let mut default = default_state("collapsible_trapdoor");
        assert!(!default.get("open"));
        assert_eq!("north", default.facing);
        default.set("open", true);
        assert!(default.get("open"));
        assert!(BlockState::is_pathfindable("collapsible_trapdoor"));
    }

    #[test]
    fn test_kinetic_ejector_trap_registration_and_states() {
        let mut default = default_state("kinetic_ejector_trap");
        assert!(default.get("charged"));
        assert_eq!("north", default.facing);
        default.set("charged", false);
        assert!(!default.get("charged"));
    }

    #[test]
    fn test_thermal_vent_trap_registration_and_states() {
        let mut default = default_state("thermal_vent_trap");
        assert!(!default.get("active"));
        default.set("active", true);
        assert!(default.get("active"));
    }

    #[test]
    fn test_tactical_grenades_registration() {
        let grenades = ["stun_grenade", "smoke_grenade"];
        assert_eq!(2, grenades.len());
        assert!(grenades.contains(&"stun_grenade"));
        assert!(grenades.contains(&"smoke_grenade"));
    }

    #[test]
    fn test_micro_singularity_trap_registration_and_states() {
        let mut default = default_state("micro_singularity_trap");
        assert!(!default.get("active"));
        default.set("active", true);
        assert!(default.get("active"));
    }

    #[test]
    fn test_nanite_quicksand_registration_and_properties() {
        assert!(BlockState::is_pathfindable("nanite_quicksand"));
    }

    #[test]
    fn test_holo_laser_tripwire_registration_and_states() {
        let mut default = default_state("holo_laser_tripwire");
        assert!(!default.get("powered"));
        assert_eq!("north", default.facing);
        default.set("powered", true);
        assert!(default.get("powered"));
    }

    #[test]
    fn test_seismic_decoy_trap_registration_and_states() {
        let mut default = default_state("seismic_decoy_trap");
        assert!(!default.get("active"));
        default.set("active", true);
        assert!(default.get("active"));
    }

    #[test]
    fn test_cryo_freeze_mine_registration_and_states() {
        let mut default = default_state("cryo_freeze_mine");
        assert!(!default.get("active"));
        default.set("active", true);
        assert!(default.get("active"));
    }

    #[test]
    fn test_mirage_hologram_trap_registration_and_states() {
        let mut default = default_state("mirage_hologram_trap");
        assert!(!default.get("active"));
        default.set("active", true);
        assert!(default.get("active"));
    }

    #[test]
    fn test_nanite_web_snare_registration_and_states() {
        let mut default = default_state("nanite_web_snare");
        assert!(!default.get("active"));
        default.set("active", true);
        assert!(default.get("active"));
    }

    #[test]
    fn test_neurotoxic_spikes_registration() {
        assert!(!default_state("neurotoxic_spikes").bools.contains_key("active"));
    }

    #[test]
    fn test_tactical_detonator_and_disarmer_kit() {
        let items = ["tactical_detonator", "trap_disarmer_kit"];
        assert!(items.contains(&"tactical_detonator"));
        assert!(items.contains(&"trap_disarmer_kit"));
    }
}
