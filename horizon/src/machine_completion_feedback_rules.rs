#[cfg(test)]
mod machine_completion_feedback_rules {
    use std::fs;
    use std::path::{Path, PathBuf};

    fn repo_root() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..")
    }

    fn find_file(dir: &Path, file_name: &str) -> Option<PathBuf> {
        for entry in fs::read_dir(dir).ok()?.flatten() {
            let path = entry.path();
            if path.is_dir() {
                if let Some(found) = find_file(&path, file_name) {
                    return Some(found);
                }
            } else if path.file_name().and_then(|name| name.to_str()) == Some(file_name) {
                return Some(path);
            }
        }
        None
    }

    fn java_main(simple_name: &str) -> String {
        let file_name = format!("{simple_name}.java");
        for set in ["main", "client", "test"] {
            if let Some(path) = find_file(&repo_root().join("src").join(set).join("java"), &file_name) {
                return fs::read_to_string(path).unwrap();
            }
        }
        panic!("missing {file_name}");
    }

    #[test]
    fn test_base_machine_defines_completion_template_methods() {
        let base = java_main("BaseMachineBlockEntity");
        for method in ["onProcessCompleted(", "getProcessSoundVolume(", "getProcessSoundPitch(", "spawnProcessCompletedParticles("] {
            assert!(base.contains(method), "{method} declared");
        }
    }

    #[test]
    fn test_all_key_machines_override_process_completion_feedback() {
        let machines = [
            "Printer3DBlockEntity",
            "NaniteFabricatorBlockEntity",
            "ChemicalRefineryBlockEntity",
            "MolecularModifierBlockEntity",
            "AutoAssemblyLineBlockEntity",
            "BioreactorVatBlockEntity",
            "DesalinationFilterBlockEntity",
            "CyborgIncubatorVatBlockEntity",
            "DeepCoreDrillBlockEntity",
            "HydroponicChamberBlockEntity",
        ];
        for machine in machines {
            assert!(java_main(machine).contains("onProcessCompleted("), "{machine} overrides onProcessCompleted");
        }
    }

    #[test]
    fn test_litho_plasma_extractor_declares_centrifuge_extraction_with_feedback() {
        assert!(java_main("LithoPlasmaExtractorBlockEntity").contains("processCentrifugeExtraction("));
    }
}
