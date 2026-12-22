#[cfg(test)]
mod fase18_spike_fortifications_rules {
    use std::fs;
    use std::path::{Path, PathBuf};

    const SPIKE_BLOCKS: [&str; 6] = [
        "titanium_spike_wall",
        "retractable_spike_wall",
        "electrified_spike_barrier",
        "corrosive_chitin_spike_wall",
        "kinetic_floor_spikes",
        "crushing_spike_gate",
    ];
    const PNG_SIGNATURE: [u8; 8] = [0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A];

    fn horizon_path(relative: &str) -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join(relative)
    }

    #[test]
    #[ignore = "no crate counterpart: ResourceKey.create needs the Minecraft registry runtime"]
    fn should_register_phase18_block_keys() {}

    #[test]
    #[ignore = "no crate counterpart: block state properties (FACING, POWERED, TRIGGERED, OPEN) need Minecraft runtime"]
    fn should_define_correct_block_properties() {}

    #[test]
    fn should_have_complete_assets_for_phase18() {
        for block in SPIKE_BLOCKS {
            for asset in [
                format!("assets/sandstorm/blockstates/{block}.json"),
                format!("assets/sandstorm/models/block/{block}.json"),
                format!("assets/sandstorm/models/item/{block}.json"),
                format!("assets/sandstorm/items/{block}.json"),
                format!("assets/sandstorm/textures/block/{block}.png"),
            ] {
                assert!(horizon_path(&asset).exists(), "missing: {asset}");
            }
            let bytes = fs::read(horizon_path(&format!("assets/sandstorm/textures/block/{block}.png"))).unwrap();
            assert!(bytes.len() >= 8, "PNG file too small: {block}");
            assert_eq!(&bytes[..8], &PNG_SIGNATURE, "invalid PNG header signature: {block}");
        }
    }

    #[test]
    fn should_have_valid_loot_tables_for_phase18() {
        for block in SPIKE_BLOCKS {
            let path = horizon_path(&format!("data/sandstorm/loot_table/blocks/{block}.json"));
            assert!(path.exists(), "missing loot table: {block}");
            let content = fs::read_to_string(&path).unwrap();
            assert!(content.contains("\"type\""));
            assert!(content.contains("\"pools\""));
        }
    }

    #[test]
    fn should_have_valid_recipes_for_phase18() {
        for block in SPIKE_BLOCKS {
            let path = horizon_path(&format!("data/sandstorm/recipe/{block}.json"));
            assert!(path.exists(), "missing recipe: {block}");
            let content = fs::read_to_string(&path).unwrap();
            assert!(content.contains("\"type\""));
            assert!(content.contains("\"result\""));
        }
    }

    #[test]
    fn should_have_lang_entries_across_all_supported_languages() {
        for lang in ["pt_br.json", "en_us.json", "es_es.json"] {
            let content = fs::read_to_string(horizon_path(&format!("assets/sandstorm/lang/{lang}")))
                .unwrap_or_else(|_| panic!("missing lang file: {lang}"));
            for block in SPIKE_BLOCKS {
                for key in [
                    format!("block.sandstorm.{block}"),
                    format!("item.sandstorm.{block}"),
                    format!("tooltip.sandstorm.{block}_desc"),
                ] {
                    assert!(content.contains(&format!("\"{key}\"")), "missing {key} in {lang}");
                }
            }
        }
    }
}
