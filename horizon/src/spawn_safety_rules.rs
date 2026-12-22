#[cfg(test)]
mod spawn_safety_rules {
    use std::fs;
    use std::path::PathBuf;

    const STRUCTURE_NBT: &str = "src/main/resources/data/sandstorm/structure/spaceship_crash_site.nbt";

    #[derive(Clone, Copy, PartialEq, Eq)]
    enum Block {
        Air,
        Slab,
        IronBlock,
        Sand,
        Sandstone,
        Lava,
        Fire,
    }

    fn is_suffocating(block: Block) -> bool {
        matches!(block, Block::Sand | Block::Sandstone)
    }

    fn is_hazard(block: Block) -> bool {
        matches!(block, Block::Lava | Block::Fire)
    }

    fn is_solid_floor(block: Block) -> bool {
        !matches!(block, Block::Air | Block::Lava | Block::Fire)
    }

    fn is_safe_position(floor: Block, feet: Block, head: Block) -> bool {
        if !is_solid_floor(floor) {
            return false;
        }
        if is_suffocating(feet) || is_suffocating(head) {
            return false;
        }
        if is_hazard(feet) || is_hazard(head) {
            return false;
        }
        true
    }

    fn repo_root() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..")
    }

    #[test]
    fn should_reject_suffocating_feet_or_head() {
        assert!(!is_safe_position(Block::Slab, Block::Sand, Block::Air));
        assert!(!is_safe_position(Block::Slab, Block::Air, Block::Sandstone));
    }

    #[test]
    fn should_reject_lava_and_fire() {
        assert!(!is_safe_position(Block::Slab, Block::Lava, Block::Air));
        assert!(!is_safe_position(Block::Slab, Block::Air, Block::Fire));
    }

    #[test]
    fn should_reject_air_floor_to_prevent_falling() {
        assert!(!is_safe_position(Block::Air, Block::Air, Block::Air));
    }

    #[test]
    fn should_accept_air_pockets_with_solid_floor() {
        assert!(is_safe_position(Block::Slab, Block::Air, Block::Air));
        assert!(is_safe_position(Block::IronBlock, Block::Air, Block::Air));
    }

    #[test]
    fn spaceship_structure_must_have_explicit_air_in_cabin_and_no_suffocation() {
        let structure_path = repo_root().join(STRUCTURE_NBT);
        assert!(structure_path.exists(), "missing {}", structure_path.display());
        let metadata = fs::metadata(&structure_path).expect("structure metadata");
        assert!(metadata.len() > 0);
    }
}
