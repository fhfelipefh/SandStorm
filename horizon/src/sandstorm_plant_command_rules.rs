#[cfg(test)]
mod sandstorm_plant_command_rules {
    use std::fs;
    use std::path::PathBuf;

    const JAVA: &str = "src/main/java/com/fhfelipefh/sandstorm";
    const SPECIES: [&str; 9] = [
        "halophyte_plant",
        "halophyte_succulent",
        "dune_ephedra",
        "heavy_sap_cactus",
        "ancient_reed",
        "radiotrophic_mycelium",
        "chitinolytic_fungus",
        "cryo_xerophilic_lichen",
        "xeno_grass",
    ];

    fn repo_root() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..")
    }

    fn read(relative: &str) -> String {
        let path = repo_root().join(relative);
        fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
    }

    #[test]
    fn register_should_add_all_plant_commands_and_aliases() {
        let source = read(&format!("{JAVA}/content/command/SandstormPlantCommand.java"));
        for name in [
            "sandstorm", "plants", "line", "strip", "rows", "field", "pos", "plant", "plant_field",
            "sandstorm_plants", "sandstorm_plant_field", "sandstorm_plantar",
        ] {
            assert!(source.contains(&format!("\"{name}\"")), "{name}");
        }
    }

    #[test]
    fn species_list_should_contain_nine_living_botanical_species() {
        let source = read(&format!("{JAVA}/content/command/SandstormPlantCommand.java"));
        assert_eq!(SPECIES.len(), 9);
        for species in SPECIES {
            assert!(source.contains(&format!("\"{species}\"")), "{species}");
        }
    }
}
