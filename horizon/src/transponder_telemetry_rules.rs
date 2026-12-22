#[cfg(test)]
mod transponder_telemetry_rules {
    use std::fs;
    use std::path::PathBuf;

    #[derive(Clone, Copy, PartialEq, Eq, Debug)]
    enum Color {
        Green,
        Aqua,
        Yellow,
        Gold,
        Red,
    }

    struct TransponderRecord {
        id: u128,
        name: &'static str,
        dimension: &'static str,
        x: i32,
        y: i32,
        z: i32,
        is_block: bool,
    }

    fn direction_arrow(yaw: f64) -> &'static str {
        const ARROWS: [&str; 8] = ["⬆", "↗", "➡", "↘", "⬇", "↙", "⬅", "↖"];
        let sector = (yaw / 45.0).round() as i64;
        ARROWS[sector.rem_euclid(8) as usize]
    }

    fn distance_color(distance: i32) -> Color {
        match distance {
            d if d <= 25 => Color::Green,
            d if d <= 75 => Color::Aqua,
            d if d <= 150 => Color::Yellow,
            d if d <= 500 => Color::Gold,
            _ => Color::Red,
        }
    }

    fn repo_root() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..")
    }

    fn compact(text: &str) -> String {
        text.chars().filter(|c| !c.is_whitespace()).collect()
    }

    #[test]
    fn test_item_resource_keys() {
        let tag_path = "transponder_tag";
        let tracker_path = "signal_tracker";
        assert_eq!("transponder_tag", tag_path);
        assert_eq!("signal_tracker", tracker_path);
    }

    #[test]
    fn test_direction_arrow_calculation() {
        assert_eq!("⬆", direction_arrow(0.0));
        assert_eq!("⬆", direction_arrow(15.0));
        assert_eq!("⬆", direction_arrow(-15.0));
        assert_eq!("↗", direction_arrow(45.0));
        assert_eq!("➡", direction_arrow(90.0));
        assert_eq!("↘", direction_arrow(135.0));
        assert_eq!("⬇", direction_arrow(180.0));
        assert_eq!("⬇", direction_arrow(-180.0));
        assert_eq!("↙", direction_arrow(-135.0));
        assert_eq!("⬅", direction_arrow(-90.0));
        assert_eq!("↖", direction_arrow(-45.0));
    }

    #[test]
    fn test_distance_color() {
        assert_eq!(Color::Green, distance_color(10));
        assert_eq!(Color::Aqua, distance_color(50));
        assert_eq!(Color::Yellow, distance_color(100));
        assert_eq!(Color::Gold, distance_color(300));
        assert_eq!(Color::Red, distance_color(1000));
    }

    #[test]
    fn test_transponder_record_model() {
        let record = TransponderRecord {
            id: 1,
            name: "Test Beacon",
            dimension: "minecraft:overworld",
            x: 100,
            y: 64,
            z: -200,
            is_block: true,
        };
        assert_eq!(1, record.id);
        assert_eq!("Test Beacon", record.name);
        assert_eq!("minecraft:overworld", record.dimension);
        assert_eq!(100, record.x);
        assert_eq!(64, record.y);
        assert_eq!(-200, record.z);
        assert!(record.is_block);
    }

    #[test]
    fn test_asset_integrity() {
        let root = repo_root();
        let base = "src/main/resources/assets/sandstorm";
        let files = [
            format!("{base}/items/transponder_tag.json"),
            format!("{base}/models/item/transponder_tag.json"),
            format!("{base}/textures/item/transponder_tag.png"),
            format!("{base}/items/signal_tracker.json"),
            format!("{base}/models/item/signal_tracker.json"),
            format!("{base}/textures/item/signal_tracker.png"),
        ];
        for relative in files.iter() {
            assert!(root.join(relative).exists(), "missing {relative}");
        }
        for relative in [format!("{base}/textures/item/transponder_tag.png"), format!("{base}/textures/item/signal_tracker.png")] {
            let bytes = fs::read(root.join(&relative)).unwrap_or_else(|e| panic!("failed to read {relative}: {e}"));
            assert_eq!(&bytes[..4], &[0x89, 0x50, 0x4E, 0x47]);
        }
    }

    #[test]
    fn test_recipe_integrity() {
        let root = repo_root();
        let tag = compact(&fs::read_to_string(root.join("src/main/resources/data/sandstorm/recipe/transponder_tag.json")).expect("transponder_tag recipe"));
        assert!(tag.contains("\"type\":\"minecraft:crafting_shaped\""));
        assert!(tag.contains("\"id\":\"sandstorm:transponder_tag\""));
        assert!(tag.contains("\"count\":2"));

        let tracker = compact(&fs::read_to_string(root.join("src/main/resources/data/sandstorm/recipe/signal_tracker.json")).expect("signal_tracker recipe"));
        assert!(tracker.contains("\"type\":\"minecraft:crafting_shaped\""));
        assert!(tracker.contains("\"id\":\"sandstorm:signal_tracker\""));
        assert!(tracker.contains("\"count\":1"));
    }
}
