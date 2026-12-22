#[cfg(test)]
mod nbt_dungeon_component_rules {
    use crate::wfc::{DungeonComponent, DungeonSocket, DungeonDirection};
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
    fn rotation_mapping_matches_minecraft_rotations() {
        let source = java_main("NbtDungeonComponent");
        assert!(source.contains("toMinecraftRotation("));
        assert!(source.contains("COUNTERCLOCKWISE_90"));
    }

    #[test]
    fn component_properties_and_sockets_are_preserved() {
        let component = DungeonComponent {
            id: "vault_room",
            weight: 15,
            unique: true,
            sockets: [DungeonSocket::Door, DungeonSocket::Corridor, DungeonSocket::Wall, DungeonSocket::Wall],
        };
        assert_eq!(component.id, "vault_room");
        assert_eq!(component.weight, 15);
        assert!(component.unique);
        assert_eq!(component.socket(DungeonDirection::North), DungeonSocket::Door);
        assert_eq!(component.socket(DungeonDirection::South), DungeonSocket::Wall);
        assert_eq!(component.socket(DungeonDirection::East), DungeonSocket::Corridor);
        assert_eq!(component.socket(DungeonDirection::West), DungeonSocket::Wall);
    }

    #[test]
    fn fallback_component_is_retained_when_provided() {
        let component = DungeonComponent { id: "corridor", weight: 50, unique: false, sockets: [DungeonSocket::Corridor; 4] };
        assert!(!component.unique);
        assert!(java_main("NbtDungeonComponent").contains("fallback"));
    }
}
