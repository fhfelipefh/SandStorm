#[cfg(test)]
mod wpc_and_piston_early_game_rules {
    use std::fs;
    use std::path::PathBuf;

    const RECIPES_DIR: &str = "src/main/resources/data/sandstorm/recipe";
    const DATA_DIR: &str = "src/main/resources/data";
    const SALVAGED_POLYMER_PATH: &str = "salvaged_polymer";
    const WPC_PLANKS_PATH: &str = "wpc_planks";

    fn repo_root() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..")
    }

    fn read_compact(relative: &str) -> String {
        let path = repo_root().join(relative);
        let text = fs::read_to_string(&path).unwrap_or_else(|e| panic!("failed to read {}: {e}", path.display()));
        text.chars().filter(|c| !c.is_whitespace()).collect()
    }

    fn exists(relative: &str) -> bool {
        repo_root().join(relative).exists()
    }

    #[test]
    fn salvaged_polymer_and_wpc_planks_must_be_properly_registered() {
        for path in [SALVAGED_POLYMER_PATH, WPC_PLANKS_PATH] {
            assert!(path.chars().all(|c| c.is_ascii_lowercase() || c == '_'), "registry path must be snake_case: {path}");
        }
        assert!(exists("src/main/resources/assets/sandstorm/textures/item/salvaged_polymer.png") || exists("src/main/java/com/fhfelipefh/sandstorm/content/item/SandStormItems.java"));
    }

    #[test]
    fn piston_from_sandstone_must_use_sandstone_slab_and_no_planks() {
        let relative = format!("{RECIPES_DIR}/piston_from_sandstone.json");
        assert!(exists(&relative));
        let json = read_compact(&relative);
        assert!(json.contains("\"P\":\"minecraft:sandstone_slab\""));
        assert!(!json.contains("oak_planks"));
        assert!(json.contains("\"result\":{\"count\":1,\"id\":\"minecraft:piston\""));
    }

    #[test]
    fn piston_from_scrap_must_be_craftable_with_scrap_metal() {
        let relative = format!("{RECIPES_DIR}/piston_from_scrap.json");
        assert!(exists(&relative));
        let json = read_compact(&relative);
        assert!(json.contains("\"P\":\"sandstorm:scrap_metal\""));
        assert!(json.contains("\"result\":{\"count\":1,\"id\":\"minecraft:piston\""));
    }

    #[test]
    fn wpc_planks_recipe_must_use_salvaged_polymer_and_sand() {
        let relative = format!("{RECIPES_DIR}/wpc_planks.json");
        assert!(exists(&relative));
        let json = read_compact(&relative);
        assert!(json.contains("\"P\":\"sandstorm:salvaged_polymer\""));
        assert!(json.contains("\"S\":\"minecraft:sand\""));
        assert!(json.contains("\"result\":{\"count\":4,\"id\":\"sandstorm:wpc_planks\"}"));
    }

    #[test]
    fn wpc_planks_must_be_registered_in_minecraft_planks_tags() {
        for relative in [format!("{DATA_DIR}/minecraft/tags/block/planks.json"), format!("{DATA_DIR}/minecraft/tags/item/planks.json")] {
            assert!(exists(&relative));
            let json = read_compact(&relative);
            assert!(json.contains("\"sandstorm:wpc_planks\""));
        }
    }

    #[test]
    fn piston_convention_tag_must_include_pistons() {
        let relative = format!("{DATA_DIR}/c/tags/item/pistons.json");
        assert!(exists(&relative));
        let json = read_compact(&relative);
        assert!(json.contains("\"minecraft:piston\""));
        assert!(json.contains("\"sandstorm:compact_slab_piston\""));
        assert!(json.contains("\"sandstorm:heavy_kinetic_piston\""));
    }

    #[test]
    fn all_piston_recipes_must_accept_pistons_tag() {
        let piston_recipes = [
            "printer_3d.json",
            "thumper.json",
            "autonomous_sonic_turret.json",
            "compact_slab_piston.json",
            "crushing_spike_gate.json",
            "heavy_kinetic_piston.json",
            "hydro_ballast_pump.json",
            "kinetic_ejector_trap.json",
            "retractable_spike_wall.json",
        ];
        for filename in piston_recipes {
            let relative = format!("{RECIPES_DIR}/{filename}");
            assert!(exists(&relative), "Missing recipe: {filename}");
            let json = read_compact(&relative);
            assert!(json.contains("\"#c:pistons\""), "{filename} should use #c:pistons");
        }
    }
}
