use mod_api::{BlockEdit, BlockRun, BlockState, ChunkLoadEvent, Heightmap, ServerHost, StructureMirror, StructureRotation};
use std::sync::atomic::{AtomicI32, Ordering};

pub const OVERWORLD: &str = "minecraft:overworld";
pub const TEMPLATE: &str = "sandstorm:spaceship_crash_site";
pub const CABIN_X: i32 = 0;
pub const CABIN_Z: i32 = 4;
pub const ORIGIN_OFFSET_X: i32 = -6;
pub const ORIGIN_OFFSET_Z: i32 = -8;
pub const CHUNK_RADIUS: i32 = 3;
const UNSET: i32 = i32::MIN;

static SURFACE_Y: AtomicI32 = AtomicI32::new(UNSET);

pub fn in_ship_area(chunk: [i32; 2]) -> bool {
    let origin_chunk_x = CABIN_X >> 4;
    let origin_chunk_z = CABIN_Z >> 4;
    (chunk[0] - origin_chunk_x).abs() <= CHUNK_RADIUS && (chunk[1] - origin_chunk_z).abs() <= CHUNK_RADIUS
}

pub fn origin_for(surface_y: i32) -> [i32; 3] {
    [CABIN_X + ORIGIN_OFFSET_X, surface_y, CABIN_Z + ORIGIN_OFFSET_Z]
}

pub fn chunk_contains(chunk: [i32; 2], pos: [i32; 3]) -> bool {
    (pos[0] >> 4) == chunk[0] && (pos[2] >> 4) == chunk[1]
}

pub fn on_chunk_load(host: &mut dyn ServerHost, event: &mut ChunkLoadEvent<'_>) {
    if event.dimension != OVERWORLD || !event.new || !in_ship_area(event.chunk) {
        return;
    }
    let mut surface_y = SURFACE_Y.load(Ordering::Relaxed);
    if surface_y == UNSET {
        let heights = host.surface_heights(OVERWORLD, &[(CABIN_X, CABIN_Z)], Heightmap::WorldSurface);
        let Some(height) = heights.ok().and_then(|columns| columns.first().copied().flatten()) else {
            return;
        };
        surface_y = height - 1;
        SURFACE_Y.store(surface_y, Ordering::Relaxed);
    }
    let origin = origin_for(surface_y);
    let Some(snapshot) = host.structure_template(TEMPLATE, origin, StructureRotation::None, StructureMirror::None) else {
        return;
    };
    let mut palette: Vec<BlockState> = Vec::new();
    let mut runs: Vec<BlockRun> = Vec::new();
    for block in snapshot.blocks.iter().filter(|block| chunk_contains(event.chunk, block.pos)) {
        let index = match palette.iter().position(|state| *state == block.state) {
            Some(index) => index,
            None => {
                palette.push(block.state.clone());
                palette.len() - 1
            }
        };
        runs.push(BlockRun {
            x: block.pos[0],
            z: block.pos[2],
            y: block.pos[1],
            height: 1,
            surface: None,
            block: index as u32,
            only: None,
        });
    }
    if runs.is_empty() {
        return;
    }
    let _ = host.edit_blocks(OVERWORLD, &BlockEdit { palette, filters: Vec::new(), runs });
}

#[cfg(test)]
mod spaceship_rules {
    use super::*;

    #[test]
    fn ship_area_covers_spawn_chunks() {
        assert!(in_ship_area([0, 0]));
        assert!(in_ship_area([-3, 3]));
        assert!(!in_ship_area([5, 0]));
    }

    #[test]
    fn origin_matches_java_offsets() {
        assert_eq!(origin_for(70), [-6, 70, -4]);
    }

    #[test]
    fn chunk_membership_uses_block_columns() {
        assert!(chunk_contains([0, 0], [15, 80, 3]));
        assert!(chunk_contains([-1, 0], [-1, 80, 3]));
        assert!(!chunk_contains([0, 0], [16, 80, 3]));
    }
}
