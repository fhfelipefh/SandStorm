#[cfg(test)]
mod sand_storm_jei_plugin_rules {
    fn repo_path(relative: &str) -> std::path::PathBuf {
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join(relative)
    }

    fn read_repo(relative: &str) -> String {
        let path = repo_path(relative);
        std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("cannot read {}: {error}", path.display()))
    }

    fn java_tree_contains(needle: &str) -> bool {
        fn walk(dir: &std::path::Path, needle: &str) -> bool {
            std::fs::read_dir(dir).map(|entries| {
                entries.flatten().any(|entry| {
                    let path = entry.path();
                    if path.is_dir() {
                        walk(&path, needle)
                    } else {
                        std::fs::read_to_string(&path).map(|text| text.contains(needle)).unwrap_or(false)
                    }
                })
            }).unwrap_or(false)
        }
        walk(&repo_path("src/main/java"), needle) || walk(&repo_path("src/client/java"), needle)
    }

    #[test]
    fn fabric_mod_json_must_register_jei_plugin_entrypoint() {
        let manifest = read_repo("src/main/resources/fabric.mod.json");
        assert!(manifest.contains("\"entrypoints\""));
        assert!(manifest.contains("\"jei_mod_plugin\""));
        assert!(manifest.contains("SandStormJeiPlugin"));
    }

    #[test]
    fn all_machine_categories_must_have_populated_recipes() {
        assert!(java_tree_contains("List<MachineRecipe> getRecipes("));
        for machine in [
            "printer_3d",
            "nanite_fabricator",
            "molecular_modifier",
            "desalination_filter",
            "atmospheric_carbon_extractor",
            "megastructure_constructor",
            "chemical_refinery",
            "hydroponic_chamber",
            "dew_condenser",
            "material_deconstructor",
        ] {
            assert!(java_tree_contains(&format!("\"{machine}\"")), "missing machine {machine}");
        }
        assert!(java_tree_contains("getEnergyCost()"));
        assert!(java_tree_contains("getProcessTicks()"));
    }

    #[test]
    fn plugin_uid_must_match_sand_storm_namespace() {
        assert!(java_tree_contains("SandStormMod.MOD_ID + \":jei_plugin\""));
    }

    #[test]
    fn brackish_extraction_recipe_type_must_use_sand_storm_namespace() {
        assert!(java_tree_contains("BRACKISH_EXTRACTION"));
        assert!(java_tree_contains("\"brackish_extraction\""));
    }
}
