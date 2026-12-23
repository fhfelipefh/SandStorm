use crate::entity_world::{sound, tell};
use crate::gap2_overlay::{self as overlay, Shape};
use crate::sys_util as util;
use crate::vec3::Vec3;
use mod_api::{ClipBlock, ClipFluid, LevelRef, ServerHost, Text};
use std::collections::HashMap;
use std::sync::{LazyLock, Mutex};

pub type Part = ([i32; 3], &'static str, u32);

pub struct Structure {
    pub id: &'static str,
    pub key: &'static str,
    pub parts: &'static [Part],
}

const DOOR: &str = "sandstorm:vault_door_dummy";
const SEAM: &str = "sandstorm:vault_wall_seam";
const PANEL: &str = "sandstorm:vault_wall_panel";
const PIEZO: &str = "sandstorm:piezo_quartz_block";
const LANTERN: &str = "minecraft:sea_lantern";
const CABLE: &str = "sandstorm:quantum_network_cable";
const ACCUMULATOR: &str = "sandstorm:solid_state_accumulator";

#[rustfmt::skip]
pub const STRUCTURES: &[Structure] = &[
    Structure { id: "wpt_relay_tower", key: "wpt_relay_tower", parts: &[
        ([0, 0, 0], ACCUMULATOR, 0x00B0FF), ([0, 1, 0], "sandstorm:wireless_solar_receiver_tier2", 0xFFD54F),
        ([0, 2, 0], "sandstorm:wpt_relay_tower", 0x00E5FF),
    ] },
    Structure { id: "vault_door_chamber", key: "vault_door_chamber", parts: &[
        ([0, 1, 0], "sandstorm:vault_door_controller", 0xFF6D00),
        ([-1, 1, 0], DOOR, 0xFFAB40), ([1, 1, 0], DOOR, 0xFFAB40), ([-1, 2, 0], DOOR, 0xFFAB40), ([0, 2, 0], DOOR, 0xFFAB40),
        ([1, 2, 0], DOOR, 0xFFAB40), ([-1, 3, 0], DOOR, 0xFFAB40), ([0, 3, 0], DOOR, 0xFFAB40), ([1, 3, 0], DOOR, 0xFFAB40),
        ([-2, 1, 0], SEAM, 0x78909C), ([-2, 2, 0], SEAM, 0x78909C), ([-2, 3, 0], SEAM, 0x78909C),
        ([2, 1, 0], SEAM, 0x78909C), ([2, 2, 0], SEAM, 0x78909C), ([2, 3, 0], SEAM, 0x78909C),
        ([-1, 4, 0], PANEL, 0x90A4AE), ([0, 4, 0], PANEL, 0x90A4AE), ([1, 4, 0], PANEL, 0x90A4AE),
    ] },
    Structure { id: "subspace_gateway", key: "subspace_gateway", parts: &[
        ([0, 0, 0], "sandstorm:subspace_gateway", 0xAB47BC),
        ([-2, 0, 0], PIEZO, 0xEA80FC), ([2, 0, 0], PIEZO, 0xEA80FC), ([0, 0, -2], PIEZO, 0xEA80FC), ([0, 0, 2], PIEZO, 0xEA80FC),
        ([-2, 1, 0], LANTERN, 0x80DEEA), ([2, 1, 0], LANTERN, 0x80DEEA), ([0, 1, -2], LANTERN, 0x80DEEA), ([0, 1, 2], LANTERN, 0x80DEEA),
        ([-2, 0, -2], ACCUMULATOR, 0x00B0FF),
    ] },
    Structure { id: "quantum_computer_cluster", key: "quantum_cluster", parts: &[
        ([0, 0, 0], "sandstorm:quantum_network_controller", 0x2979FF), ([1, 0, 0], CABLE, 0x00E5FF),
        ([2, 0, 0], "sandstorm:quantum_disk_drive", 0x651FFF), ([0, 0, 1], CABLE, 0x00E5FF),
        ([0, 0, 2], "sandstorm:quantum_access_terminal", 0x00E676),
    ] },
    Structure { id: "orbital_launch_complex", key: "orbital_launch", parts: &[
        ([0, 0, 0], "sandstorm:orbital_mass_driver", 0xFF5722), ([1, 0, 0], "sandstorm:orbital_ground_station", 0x00BCD4),
        ([-1, 0, 0], ACCUMULATOR, 0x0091EA), ([0, 0, 1], "sandstorm:spectral_survey_telescope", 0x9C27B0),
    ] },
    Structure { id: "super_piston_array", key: "super_piston", parts: &[
        ([-2, 0, 0], "sandstorm:compact_slab_piston", 0xFF7043), ([0, 0, 0], "sandstorm:heavy_kinetic_piston", 0xF4511E),
        ([2, 0, 0], "sandstorm:tectonic_kinetic_piston", 0xD84315),
    ] },
];

impl Structure {
    pub fn layers(&self) -> Vec<i32> {
        let mut layers: Vec<i32> = self.parts.iter().map(|part| part.0[1]).collect();
        layers.sort_unstable();
        layers.dedup();
        layers
    }

    pub fn materials(&self) -> Vec<(&'static str, usize)> {
        let mut counts: Vec<(&'static str, usize)> = Vec::new();
        for (_, block, _) in self.parts {
            match counts.iter_mut().find(|(found, _)| found == block) {
                Some(entry) => entry.1 += 1,
                None => counts.push((block, 1)),
            }
        }
        counts
    }
}

pub fn facing(yaw: f32) -> u8 {
    ((f64::from(yaw) / 90.0 + 0.5).floor() as i64 & 3) as u8
}

pub fn step(facing: u8) -> [i32; 3] {
    match facing {
        1 => [-1, 0, 0],
        2 => [0, 0, -1],
        3 => [1, 0, 0],
        _ => [0, 0, 1],
    }
}

pub fn rotate([x, y, z]: [i32; 3], facing: u8) -> [i32; 3] {
    match facing {
        1 => [z, y, -x],
        2 => [-x, y, -z],
        3 => [-z, y, x],
        _ => [x, y, z],
    }
}

#[derive(Clone, Copy)]
struct Hologram {
    structure: usize,
    anchor: [i32; 3],
    facing: u8,
    level: LevelRef,
}

static HOLOGRAMS: LazyLock<Mutex<HashMap<u128, Hologram>>> = LazyLock::new(Mutex::default);

pub fn reset() {
    crate::more_common::lock(&HOLOGRAMS).clear();
}

pub fn forget(player: u128) {
    crate::more_common::lock(&HOLOGRAMS).remove(&player);
}

pub fn active(player: u128) -> Option<usize> {
    crate::more_common::lock(&HOLOGRAMS).get(&player).map(|held| held.structure)
}

fn overlay_key(player: u128) -> u64 {
    (player as u64) ^ ((player >> 64) as u64) ^ 0x4D55_4C54_4942_4C4B
}

fn shapes(host: &mut dyn ServerHost, hologram: Hologram) -> Vec<Shape> {
    let structure = &STRUCTURES[hologram.structure];
    let mut shapes = Vec::new();
    let mut done = 0;
    let (mut low, mut high) = ([i32::MAX; 3], [i32::MIN; 3]);
    for (offset, block, color) in structure.parts {
        let turned = rotate(*offset, hologram.facing);
        let pos: [i32; 3] = std::array::from_fn(|axis| hologram.anchor[axis] + turned[axis]);
        for axis in 0..3 {
            low[axis] = low[axis].min(pos[axis]);
            high[axis] = high[axis].max(pos[axis] + 1);
        }
        let correct = util::block_id(host, hologram.level, pos).as_deref() == Some(*block);
        done += usize::from(correct);
        let argb = if correct { 0x8C00_E676 } else { 0xC800_0000 | color };
        shapes.push(Shape::Zone { low: pos.map(f64::from), high: pos.map(|axis| f64::from(axis + 1)), argb });
    }
    let total = structure.parts.len();
    let middle = |axis: usize| f64::from(low[axis] + high[axis]) * 0.5;
    let top = f64::from(high[1]) + 0.6;
    let lines = [title_text(structure), format!("{done} / {total} ({}%)", done * 100 / total)];
    for (index, text) in lines.into_iter().enumerate() {
        let at = [middle(0), top + 0.3 * (1 - index) as f64, middle(2)];
        let argb = if done == total { 0xFF00_E676 } else { 0xFFFF_D54F };
        shapes.push(Shape::Label { at, argb, text });
    }
    shapes
}

fn title_text(structure: &Structure) -> String {
    structure.id.replace('_', " ").to_uppercase()
}

fn send(host: &mut dyn ServerHost, uuid: u128, ticks: u32, shapes: &[Shape]) {
    if let Some(player) = host.player(uuid) {
        overlay::send(host, &[player], overlay_key(uuid), ticks, shapes);
    }
}

fn feedback(host: &mut dyn ServerHost, uuid: u128, sound_id: &str) {
    let Some(player) = host.player(uuid) else { return };
    let Some(level) = player.level(host) else { return };
    let Some([x, y, z]) = player.entity().position(host) else { return };
    sound(host, level, sound_id, Vec3::new(x, y, z), 1.0, 1.0);
}

pub fn project(host: &mut dyn ServerHost, uuid: u128, structure: usize) -> Option<()> {
    let known = STRUCTURES.get(structure)?;
    let player = host.player(uuid)?;
    let level = player.level(host)?;
    let entity = player.entity();
    let facing = facing(entity.rotation(host)?[0]);
    let eye = entity.eye_position(host)?;
    let look = entity.view_vector(host)?;
    let end = std::array::from_fn(|axis| eye[axis] + look[axis] * 4.5);
    let hit = level.clip(host, eye, end, ClipBlock::Outline, ClipFluid::None).filter(|hit| !hit.miss);
    let anchor = match hit {
        Some(hit) => [hit.block[0], hit.block[1] + 1, hit.block[2]],
        None => {
            let at = entity.position(host)?;
            std::array::from_fn(|axis| at[axis].floor() as i32 + step(facing)[axis] * 3)
        }
    };
    let hologram = Hologram { structure, anchor, facing, level };
    crate::more_common::lock(&HOLOGRAMS).insert(uuid, hologram);
    let shapes = shapes(host, hologram);
    send(host, uuid, 25, &shapes);
    feedback(host, uuid, "minecraft:block.beacon.activate");
    let name = Text::translate(format!("multiblock.sandstorm.{}.title", known.key), Vec::new());
    let line = Text::translate("gui.sandstorm.datapad.multiblock_projected", vec![name]);
    let _ = host.player(uuid)?.tell(host, line);
    Some(())
}

pub fn clear(host: &mut dyn ServerHost, uuid: u128) -> bool {
    if crate::more_common::lock(&HOLOGRAMS).remove(&uuid).is_none() {
        return false;
    }
    send(host, uuid, 1, &[]);
    feedback(host, uuid, "minecraft:block.beacon.deactivate");
    if let Some(player) = host.player(uuid) {
        tell(host, player, "gui.sandstorm.datapad.multiblock_cleared");
    }
    true
}

pub fn tick(host: &mut dyn ServerHost, now: i64) {
    if now % 10 != 0 {
        return;
    }
    let held: Vec<(u128, Hologram)> =
        crate::more_common::lock(&HOLOGRAMS).iter().map(|(uuid, held)| (*uuid, *held)).collect();
    for (uuid, hologram) in held {
        if host.player(uuid).and_then(|player| player.level(host)) != Some(hologram.level) {
            continue;
        }
        let shapes = shapes(host, hologram);
        send(host, uuid, 25, &shapes);
    }
}

#[cfg(test)]
mod datapad_blueprints_rules {
    use super::*;

    fn java() -> String {
        let path = format!(
            "{}/../src/main/java/com/fhfelipefh/sandstorm/content/multiblock/MultiblockRegistry.java",
            env!("CARGO_MANIFEST_DIR")
        );
        std::fs::read_to_string(path).unwrap()
    }

    #[test]
    fn structures_match_the_java_registry() {
        let mut ported = Vec::new();
        for structure in STRUCTURES {
            for ([x, y, z], block, color) in structure.parts {
                let constant = block.split(':').nth(1).unwrap().to_uppercase();
                ported.push(format!("{x}, {y}, {z} {constant} {color:06X}"));
            }
        }
        let declared: Vec<String> = java()
            .lines()
            .filter_map(|line| {
                let (_, rest) = line.split_once("new BlockPos(")?;
                let (offset, rest) = rest.split_once("), ")?;
                let (block, rest) = rest.split_once(", 0x")?;
                let constant = block.split('.').nth(1)?;
                Some(format!("{offset} {constant} {}", &rest[..6]))
            })
            .collect();
        assert_eq!(ported, declared);
    }

    #[test]
    fn rotation_and_facing_follow_the_java_directions() {
        assert_eq!([facing(0.0), facing(90.0), facing(180.0), facing(-90.0)], [0, 1, 2, 3]);
        assert_eq!(rotate([1, 2, 3], 0), [1, 2, 3]);
        assert_eq!(rotate([1, 2, 3], 2), [-1, 2, -3]);
        assert_eq!(rotate([1, 2, 3], 3), [-3, 2, 1]);
        assert_eq!(rotate([1, 2, 3], 1), [3, 2, -1]);
    }

    #[test]
    fn layers_and_materials_cover_every_part() {
        for structure in STRUCTURES {
            let total: usize = structure.materials().iter().map(|entry| entry.1).sum();
            assert_eq!(total, structure.parts.len(), "{}", structure.id);
            assert!(!structure.layers().is_empty());
        }
        assert_eq!(STRUCTURES[1].layers(), vec![1, 2, 3, 4]);
    }
}
