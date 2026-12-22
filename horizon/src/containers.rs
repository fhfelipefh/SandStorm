use crate::recipe::recipes_for;
use mod_api::{ItemKey, ModContainer, Registrar};
use std::sync::OnceLock;

pub const MENU: &str = crate::ui_layout::MACHINE5;
pub const MENU_SLOTS: usize = 5;

const FUEL: [&str; 2] = ["minecraft:redstone", "minecraft:redstone_block"];
const GLASS: [&str; 2] = ["minecraft:glass", "minecraft:glass_pane"];
const SEEDS: [&str; 9] = [
    "minecraft:wheat_seeds",
    "minecraft:carrot",
    "minecraft:potato",
    "minecraft:beetroot_seeds",
    "minecraft:melon_seeds",
    "minecraft:pumpkin_seeds",
    "minecraft:nether_wart",
    "sandstorm:xeno_grass_seeds",
    "sandstorm:halophyte_plant",
];

pub const MACHINE_NAMES: [&str; 6] = [
    "printer_3d",
    "nanite_fabricator",
    "material_deconstructor",
    "chemical_refinery",
    "hydroponic_chamber",
    "desalination_filter",
];

pub struct Layout {
    pub down: &'static [usize],
    pub up: &'static [usize],
    pub side: &'static [usize],
    pub inputs: &'static [usize],
    pub outputs: &'static [usize],
}

pub fn layout(machine: &str) -> Option<Layout> {
    Some(match machine {
        "printer_3d" | "nanite_fabricator" => {
            Layout { down: &[2, 3], up: &[0, 1, 3], side: &[1, 0, 3, 2], inputs: &[0, 1, 3], outputs: &[2] }
        }
        "material_deconstructor" => Layout { down: &[1], up: &[0], side: &[0, 2], inputs: &[0, 2], outputs: &[1] },
        "chemical_refinery" => Layout {
            down: &[4, 3],
            up: &[0, 1, 2, 3],
            side: &[0, 1, 2, 3, 4],
            inputs: &[0, 1, 2, 3],
            outputs: &[4],
        },
        "hydroponic_chamber" => Layout {
            down: &[3, 4],
            up: &[0, 1, 2],
            side: &[0, 1, 2, 3, 4],
            inputs: &[0, 1, 2],
            outputs: &[3, 4],
        },
        "desalination_filter" => Layout {
            down: &[1, 2, 3],
            up: &[0, 3, 4],
            side: &[0, 3, 1, 2, 4],
            inputs: &[0, 3, 4],
            outputs: &[1, 2],
        },
        _ => return None,
    })
}

pub fn container(machine: &str) -> Option<ModContainer> {
    let layout = layout(machine)?;
    let side = layout.side.to_vec();
    Some(ModContainer {
        slots: MENU_SLOTS,
        faces: [layout.down.to_vec(), layout.up.to_vec(), side.clone(), side.clone(), side.clone(), side],
        inputs: layout.inputs.to_vec(),
        outputs: layout.outputs.to_vec(),
        menu: Some(MENU.to_owned()),
        facing: None,
    })
}

pub fn accepted_items(machine: &str, slot: usize) -> Vec<&'static str> {
    match (machine, slot) {
        ("printer_3d", 0) => [
            "sandstorm:silicon_wafer",
            "sandstorm:circuit_board",
            "sandstorm:raw_silicon",
            "sandstorm:scrap_metal",
            "sandstorm:titanium_chitin_composite",
        ]
        .iter()
        .chain(GLASS.iter())
        .copied()
        .collect(),
        ("printer_3d", 1) => [
            "sandstorm:raw_silicon",
            "sandstorm:scrap_metal",
            "sandstorm:nano_actuator",
            "sandstorm:pressure_seal",
            "sandstorm:silicon_wafer",
            "sandstorm:electric_component",
            "sandstorm:mineral_salt",
        ]
        .iter()
        .chain(GLASS.iter())
        .copied()
        .collect(),
        ("nanite_fabricator", 0) => {
            vec!["sandstorm:circuit_board", "sandstorm:sandworm_tooth", "sandstorm:sandworm_chitin"]
        }
        ("nanite_fabricator", 1) => {
            vec!["sandstorm:sandworm_chitin", "sandstorm:scrap_metal", "sandstorm:nano_actuator"]
        }
        ("material_deconstructor", 0) => {
            recipes_for("sandstorm:material_deconstructor").flat_map(|recipe| recipe.slot0.iter().map(|stack| stack.item)).collect()
        }
        ("chemical_refinery", 0) => vec!["sandstorm:mineral_salt"],
        ("chemical_refinery", 1) => vec!["sandstorm:potable_water_bottle", "sandstorm:brackish_water_bottle"],
        ("chemical_refinery", 2) => vec!["sandstorm:empty_cartridge"],
        ("hydroponic_chamber", 0) => SEEDS.to_vec(),
        ("hydroponic_chamber", 1) => {
            vec!["sandstorm:potable_water_bottle", "minecraft:potion", "minecraft:water_bucket"]
        }
        ("hydroponic_chamber", 2) => vec!["sandstorm:mineral_salt"],
        ("desalination_filter", 0) => vec!["sandstorm:brackish_water_bottle", "minecraft:water_bucket"],
        ("desalination_filter", 4) => vec!["sandstorm:filter_cartridge"],
        ("printer_3d" | "nanite_fabricator" | "chemical_refinery" | "desalination_filter", 3)
        | ("material_deconstructor", 2) => FUEL.to_vec(),
        _ => Vec::new(),
    }
}

static ALLOWED: OnceLock<Vec<(&'static str, usize, ItemKey)>> = OnceLock::new();

pub fn register(r: &mut dyn Registrar) {
    let mut allowed = Vec::new();
    for machine in MACHINE_NAMES {
        let block = r.block_key(&format!("sandstorm:{machine}"));
        let Some(container) = container(machine) else {
            continue;
        };
        for slot in &container.inputs {
            for item in accepted_items(machine, *slot) {
                allowed.push((machine, *slot, r.item_key(item)));
            }
        }
        r.block_container(&block, container);
    }
    let _ = ALLOWED.set(allowed);
}

pub fn allows(machine: &str, slot: usize, key: ItemKey) -> bool {
    ALLOWED
        .get()
        .is_some_and(|allowed| allowed.iter().any(|(name, index, item)| *name == machine && *index == slot && *item == key))
}

#[cfg(test)]
mod containers_rules {
    use super::*;

    #[test]
    fn every_native_machine_declares_slots_for_all_its_faces() {
        for machine in MACHINE_NAMES {
            let container = container(machine).expect(machine);
            let used = container.faces.iter().flatten().chain(&container.inputs).chain(&container.outputs);
            assert!(used.into_iter().all(|slot| *slot < container.slots), "{machine}");
            assert!(container.inputs.iter().all(|slot| !container.outputs.contains(slot)), "{machine}");
        }
    }

    #[test]
    fn every_input_slot_accepts_something() {
        for machine in MACHINE_NAMES {
            for slot in layout(machine).expect(machine).inputs {
                assert!(!accepted_items(machine, *slot).is_empty(), "{machine} slot {slot}");
            }
        }
    }

    #[test]
    fn output_slots_accept_nothing() {
        for machine in MACHINE_NAMES {
            for slot in layout(machine).expect(machine).outputs {
                assert!(accepted_items(machine, *slot).is_empty(), "{machine} slot {slot}");
            }
        }
    }
}
