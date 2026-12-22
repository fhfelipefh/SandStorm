use crate::struct_dungeon::Kind;
use mod_api::{Command, CommandArgumentValue, CommandInvocation, ServerHost, Text};

const OPERATOR_LEVEL: u8 = 2;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Structure {
    Castle,
    Bunker,
    Complex,
    Repository,
    MilitaryLab,
    Hive,
    CryoVault,
    Petra,
}

const NAMES: [(Structure, &[&str]); 8] = [
    (Structure::Castle, &["colossal_castle", "castle", "stone_castle", "castelo", "gigantic_castle", "blackstone_castle"]),
    (Structure::Bunker, &["ancient_bunker", "bunker"]),
    (Structure::Complex, &["procedural_dungeon", "dungeon", "ancient_complex", "complex"]),
    (Structure::Repository, &["multi_floor_dungeon", "multidungeon", "millennial_repository", "repository"]),
    (Structure::MilitaryLab, &["military_lab", "military_facility", "black_site"]),
    (Structure::Hive, &["excavation_hive", "hive", "ninho", "sandworm_hive"]),
    (Structure::CryoVault, &["cryo_vault", "cryovault", "vault_cryo", "subglacial_cryo_vault", "subglacial_vault"]),
    (Structure::Petra, &["petra", "petra_dungeon", "cliff_dungeon"]),
];

const PREFIXES: [&str; 4] = ["sandstorm build", "sandstorm build structure", "sandstorm_build", "sandstorm_build_structure"];

const SHORTCUTS: [(&str, &str); 8] = [
    ("sandstorm_build_castle", "castle"),
    ("sandstorm_build_colossal_castle", "castle"),
    ("sandstorm_build_castelo", "castle"),
    ("sandstorm_build_bunker", "bunker"),
    ("sandstorm_build_ancient_bunker", "bunker"),
    ("sandstorm_build_cryo_vault", "cryo_vault"),
    ("sandstorm_build_dungeon", "dungeon"),
    ("sandstorm_build_multidungeon", "multidungeon"),
];

pub fn structure_named(name: &str) -> Option<Structure> {
    NAMES.iter().find(|(_, known)| known.contains(&name)).map(|(structure, _)| *structure)
}

pub fn structure_for(literals: &[String]) -> Option<Structure> {
    let (name, root) = literals.split_last()?;
    let root = root.join(" ");
    if root.is_empty() {
        return SHORTCUTS.iter().find(|(shortcut, _)| shortcut == name).and_then(|(_, known)| structure_named(known));
    }
    PREFIXES.contains(&root.as_str()).then(|| structure_named(name)).flatten()
}

pub fn usages() -> Vec<Command> {
    PREFIXES
        .iter()
        .flat_map(|prefix| NAMES.iter().flat_map(move |(_, names)| names.iter().map(move |name| format!("{prefix} {name}"))))
        .chain(SHORTCUTS.iter().map(|(shortcut, _)| (*shortcut).to_string()))
        .flat_map(|usage| [Command::op(&usage, OPERATOR_LEVEL), Command::op(&format!("{usage} <pos:block_pos>"), OPERATOR_LEVEL)])
        .collect()
}

pub fn run(host: &mut dyn ServerHost, invocation: &CommandInvocation) -> bool {
    let Some(structure) = structure_for(&invocation.literals) else {
        return false;
    };
    let target = match invocation.argument("pos") {
        Some(CommandArgumentValue::BlockPos(pos)) => *pos,
        _ => invocation.position.map(|v| v.floor() as i32),
    };
    build(host, structure, target);
    true
}

pub fn entry_x(width: i32) -> i32 {
    width / 2 * crate::struct_rooms::SIZE + 3
}

fn announce(host: &mut dyn ServerHost, what: &str, target: [i32; 3]) {
    let [x, y, z] = target;
    let _ = host.commands().feedback_broadcast(Text::literal(format!("§a[SandStorm]§r Estrutura '{what}' construída em [{x}, {y}, {z}]!")));
}

fn build(host: &mut dyn ServerHost, structure: Structure, target: [i32; 3]) {
    let seed = crate::ruins::chunk_hash([target[0], target[2]], target[1] as i64);
    let what = NAMES.iter().find(|(known, _)| *known == structure).map_or("", |(_, names)| names[0]);
    let (kind, floors, width, depth) = match structure {
        Structure::Castle => {
            crate::colossal_castle::generate(host, target);
            announce(host, what, target);
            return;
        }
        Structure::Bunker => {
            let mut plan = crate::struct_plan::Plan::default();
            for cell in crate::ancient_bunker::bunker_cells() {
                plan.set([target[0] + cell.offset[0], target[1] + cell.offset[1], target[2] + cell.offset[2]], cell.block);
            }
            crate::struct_plan::place(host, plan.cells.iter());
            crate::ruins::enqueue_bunker_contents(target, seed);
            teleport(host, target, 8, [target[0] as f64 + 0.5, target[1] as f64 + 1.0, target[2] as f64 - 4.0]);
            announce(host, what, target);
            return;
        }
        Structure::Petra => {
            let mut surface = |x: i32, z: i32, host: &mut dyn ServerHost| {
                host.surface_heights("minecraft:overworld", &[(x, z)], mod_api::Heightmap::WorldSurface).ok()?.first().copied().flatten()
            };
            let plan = crate::struct_dungeon::petra(host, target, crate::petra_facade::Facing::South, seed, &mut surface);
            crate::struct_plan::place(host, plan.cells.iter());
            crate::struct_plan::queue_contents(&plan, |_| true);
            announce(host, what, target);
            return;
        }
        Structure::Complex => (Kind::Bunker, 1, 5, 5),
        Structure::Repository => (Kind::Repository, 3, 4, 4),
        Structure::MilitaryLab => (Kind::MilitaryLab, 3, 5, 5),
        Structure::Hive => (Kind::Hive, 3, 5, 5),
        Structure::CryoVault => (Kind::CryoVault, 3, 5, 5),
    };
    let plan = {
        let mut templates = crate::struct_dungeon::template_loader(host);
        crate::struct_dungeon::build(kind, target, floors, width, depth, seed, &mut templates)
    };
    crate::struct_plan::place(host, plan.cells.iter());
    crate::struct_plan::queue_contents(&plan, |_| true);
    let entrance = [(target[0] + entry_x(width as i32)) as f64 + 0.5, target[1] as f64 + 1.0, target[2] as f64 + 3.5];
    teleport(host, target, 16, entrance);
    announce(host, what, target);
}

fn teleport(host: &mut dyn ServerHost, center: [i32; 3], distance: i32, to: [f64; 3]) {
    let [x, y, z] = center;
    let [tx, ty, tz] = to;
    host.commands().run_command(&format!("tp @a[x={x},y={y},z={z},distance=..{distance}] {tx} {ty} {tz}"));
}

#[cfg(test)]
mod struct_commands_rules {
    use super::*;

    fn path(words: &[&str]) -> Vec<String> {
        words.iter().map(|w| w.to_string()).collect()
    }

    #[test]
    fn java_command_names_reach_their_structures() {
        assert_eq!(structure_for(&path(&["sandstorm", "build", "castelo"])), Some(Structure::Castle));
        assert_eq!(structure_for(&path(&["sandstorm_build_bunker"])), Some(Structure::Bunker));
        assert_eq!(structure_for(&path(&["sandstorm", "build", "structure", "colossal_castle"])), Some(Structure::Castle));
        assert_eq!(structure_for(&path(&["sandstorm", "build", "petra"])), Some(Structure::Petra));
        assert_eq!(structure_for(&path(&["sandstorm_build_structure", "black_site"])), Some(Structure::MilitaryLab));
        assert_eq!(structure_for(&path(&["sandstorm", "build", "clear_area"])), None);
        assert_eq!(structure_for(&path(&["sandstorm", "build", "biosphere_dome"])), None);
        assert_eq!(structure_for(&path(&["sandstorm", "claim"])), None);
    }

    #[test]
    fn every_usage_requires_operator_level() {
        assert!(usages().iter().all(|c| c.level == OPERATOR_LEVEL));
    }
}
