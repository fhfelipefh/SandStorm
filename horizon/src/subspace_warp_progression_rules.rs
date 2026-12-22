#[cfg(test)]
mod subspace_warp_progression_rules {
    use std::fs;
    use std::path::PathBuf;

    const ITEMS_SOURCE: &str = "src/main/java/com/fhfelipefh/sandstorm/content/item/SandStormItems.java";
    const SUBSPACE_GATEWAY_RECIPE: &str = "src/main/resources/data/sandstorm/recipe/subspace_gateway.json";
    const QUANTUM_CARTRIDGE_RECIPE: &str = "src/main/resources/data/sandstorm/recipe/quantum_storage_cartridge_dimensional.json";
    const BIO_NEURAL_CORE_RECIPE: &str = "src/main/resources/data/sandstorm/recipe/bio_neural_core.json";
    const ORBITAL_LANCE_RECIPE: &str = "src/main/resources/data/sandstorm/recipe/orbital_kinetic_lance_satellite.json";
    const MILITARY_LAB_CATALOG: &str = "src/main/java/com/fhfelipefh/sandstorm/content/world/dungeon/MilitaryLabCatalog.java";
    const MILLENNIAL_REPOSITORY_CATALOG: &str = "src/main/java/com/fhfelipefh/sandstorm/content/world/dungeon/MillennialRepositoryCatalog.java";
    const ANCIENT_BUNKER_CATALOG: &str = "src/main/java/com/fhfelipefh/sandstorm/content/world/dungeon/AncientBunkerCatalog.java";

    fn repo_root() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..")
    }

    fn read_repo_file(relative: &str) -> String {
        let path = repo_root().join(relative);
        fs::read_to_string(&path).unwrap_or_else(|e| panic!("failed to read {}: {e}", path.display()))
    }

    fn repo_file_exists(relative: &str) -> bool {
        repo_root().join(relative).exists()
    }

    #[test]
    fn subspace_warp_core_must_be_epic_rarity() {
        assert!(repo_file_exists(ITEMS_SOURCE));
        let code = read_repo_file(ITEMS_SOURCE);
        assert!(code.contains(
            r#"SUBSPACE_WARP_CORE = register("subspace_warp_core", new Item(properties("subspace_warp_core").stacksTo(16).rarity(Rarity.EPIC)));"#
        ));
    }

    #[test]
    fn subspace_gateway_recipe_must_require_subspace_warp_core() {
        assert!(repo_file_exists(SUBSPACE_GATEWAY_RECIPE));
        let json = read_repo_file(SUBSPACE_GATEWAY_RECIPE);
        assert!(json.contains("sandstorm:subspace_warp_core"));
    }

    #[test]
    fn dimensional_storage_cartridge_recipe_must_require_subspace_warp_core() {
        assert!(repo_file_exists(QUANTUM_CARTRIDGE_RECIPE));
        let json = read_repo_file(QUANTUM_CARTRIDGE_RECIPE);
        assert!(json.contains("sandstorm:subspace_warp_core"));
    }

    #[test]
    fn bio_neural_core_recipe_must_require_tech_disc() {
        assert!(repo_file_exists(BIO_NEURAL_CORE_RECIPE));
        let json = read_repo_file(BIO_NEURAL_CORE_RECIPE);
        assert!(json.contains("sandstorm:tech_disc"));
    }

    #[test]
    fn orbital_kinetic_lance_recipe_must_require_tech_disc() {
        assert!(repo_file_exists(ORBITAL_LANCE_RECIPE));
        let json = read_repo_file(ORBITAL_LANCE_RECIPE);
        assert!(json.contains("sandstorm:tech_disc"));
    }

    #[test]
    fn dungeon_catalogs_must_distribute_subspace_warp_core_in_vaults() {
        assert!(repo_file_exists(MILITARY_LAB_CATALOG));
        assert!(repo_file_exists(MILLENNIAL_REPOSITORY_CATALOG));
        assert!(repo_file_exists(ANCIENT_BUNKER_CATALOG));
        assert!(read_repo_file(MILITARY_LAB_CATALOG).contains("SUBSPACE_WARP_CORE"));
        assert!(read_repo_file(MILLENNIAL_REPOSITORY_CATALOG).contains("SUBSPACE_WARP_CORE"));
        assert!(read_repo_file(ANCIENT_BUNKER_CATALOG).contains("SUBSPACE_WARP_CORE"));
    }
}
