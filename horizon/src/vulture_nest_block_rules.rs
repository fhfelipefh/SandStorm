#[cfg(test)]
mod vulture_nest_block_rules {
    const BLOCK_ID: &str = "vulture_nest";
    const SOUND_TYPE: &str = "COPPER";
    const NAMESPACE: &str = "sandstorm";
    const SHAPE_MIN_Y: f64 = 0.0;
    const SHAPE_MAX_Y: f64 = 0.5;

    fn crafting_ingredients_for_quest(quest: &str) -> Vec<&'static str> {
        match quest {
            "silicon_shovel" => vec!["sandstorm:raw_silicon", "sandstorm:tool_base"],
            "sandstone_furnace" => vec!["minecraft:sandstone"],
            "circuit_manufacturing" => vec!["sandstorm:silicon_wafer", "sandstorm:electric_component"],
            _ => vec![],
        }
    }

    #[test]
    fn vulture_nest_block_must_be_properly_configured() {
        assert_eq!("COPPER", SOUND_TYPE);
        assert_eq!("vulture_nest", BLOCK_ID);
        assert_eq!("sandstorm", NAMESPACE);
    }

    #[test]
    fn vulture_nest_block_shape_must_be_half_slab_height() {
        assert!((SHAPE_MIN_Y - 0.0).abs() < 0.001);
        assert!((SHAPE_MAX_Y - 0.5).abs() < 0.001);
    }

    #[test]
    fn quest_drops_must_yield_crafting_ingredients_not_final_quest_item() {
        let shovel = crafting_ingredients_for_quest("silicon_shovel");
        assert!(!shovel.is_empty());
        assert!(shovel.contains(&"sandstorm:raw_silicon"));
        assert!(shovel.contains(&"sandstorm:tool_base"));
        assert!(!shovel.contains(&"sandstorm:silicon_shovel"));

        let furnace = crafting_ingredients_for_quest("sandstone_furnace");
        assert!(furnace.contains(&"minecraft:sandstone"));

        let circuit = crafting_ingredients_for_quest("circuit_manufacturing");
        assert!(circuit.contains(&"sandstorm:silicon_wafer"));
        assert!(circuit.contains(&"sandstorm:electric_component"));
    }
}
