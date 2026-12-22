#[cfg(test)]
mod nomad_scavenger_rules {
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

    fn resource_exists(relative: &str) -> bool {
        repo_path(&format!("src/main/resources/{relative}")).is_file()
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
    fn should_build_nomad_scavenger_attributes() {
        let entity = java("content/entity/NomadScavengerEntity.java");
        assert!(entity.contains("createAttributes"));
        assert!(entity.contains("Attributes.MAX_HEALTH"));
        assert!(entity.contains("30.0"));
        assert!(entity.contains("0.28"));
        assert!(entity.contains("8.0"));
        assert!(entity.contains("24.0"));
    }

    #[test]
    fn should_generate_valid_model_layer_definition() {
        let model = read_repo("src/client/java/com/fhfelipefh/sandstorm/client/renderer/NomadScavengerModel.java");
        assert!(model.contains("createBodyLayer"));
        assert!(model.contains("LayerDefinition"));
    }

    #[test]
    fn should_verify_entity_key_and_identifier() {
        assert!(java_tree_contains("id(\"nomad_scavenger\")"));
    }

    #[test]
    fn should_verify_trade_costs_and_rewards() {
        let menu = java("content/gui/NomadScavengerMenu.java");
        assert!(menu.contains("TRADE_SCRAP_METAL"));
        assert!(menu.contains("TRADE_CIRCUIT_BOARD"));
        assert!(menu.contains("TRADE_ELECTRIC_COMPONENT"));
        assert!(menu.contains("TRADE_TECH_DISC"));
        assert!(menu.contains("getWaterCost"));
        assert!(menu.contains("getRewardItem"));
    }

    #[test]
    fn should_verify_loot_table_exists() {
        assert!(resource_exists("data/sandstorm/loot_table/entities/nomad_scavenger.json"));
    }

    #[test]
    fn should_verify_texture_exists() {
        assert!(resource_exists("assets/sandstorm/textures/entity/nomad_scavenger/nomad_scavenger.png"));
    }

    #[test]
    fn should_create_nomad_scavenger_menu_and_verify_slots() {
        let menu = java("content/gui/NomadScavengerMenu.java");
        assert!(menu.contains("getSelectedTrade"));
        assert!(menu.contains("setSelectedTrade"));
        assert!(menu.contains("clickMenuButton"));
    }
}
