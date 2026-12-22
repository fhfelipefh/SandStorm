use mod_api::{Screen, ScreenSlot};

pub const MACHINE4: &str = "sandstorm:machine4";
pub const MACHINE5: &str = "sandstorm:machine5";
pub const MACHINE6: &str = "sandstorm:machine6";
pub const MACHINE9: &str = "sandstorm:machine9";
pub const MACHINE18: &str = "sandstorm:machine18";
pub const CONSOLE: &str = "sandstorm:console";

pub const WIDTH: f32 = 176.0;
pub const PROC_WIDTH: f32 = 264.0;
pub const HEIGHT: f32 = 166.0;
pub const INVENTORY_Y: f32 = 84.0;
pub const ENERGY_BAR: [f32; 4] = [8.0, 18.0, 10.0, 54.0];
pub const PROGRESS_BAR: [f32; 4] = [72.0, 40.0, 34.0, 5.0];

pub const CONSOLE_WIDTH: f32 = 256.0;
pub const CONSOLE_HEIGHT: f32 = 240.0;
pub const CONSOLE_INVENTORY_Y: f32 = 158.0;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Bars {
    None,
    Published,
    Processing,
}

pub const ENERGY_BLOCKS: [(&str, usize, &[usize], &[usize]); 7] = [
    ("thermal_generator", 5, &[0], &[1]),
    ("basic_thermal_generator", 5, &[0], &[]),
    ("solid_state_accumulator", 5, &[0], &[1]),
    ("stellar_singularity_reactor", 5, &[0], &[]),
    ("supercritical_heat_exchanger", 5, &[0, 2], &[1, 3]),
    ("deep_core_borehole", 18, &[0, 1], &[2, 3, 4, 5, 6, 7, 8, 9, 10, 11]),
    ("litho_plasma_extractor", 9, &[0, 1], &[2, 3, 4, 5]),
];

pub const PROCESSING_BLOCKS: [(&str, usize, &[usize], &[usize]); 11] = [
    ("electric_arc_furnace", 5, &[0, 2], &[1]),
    ("auto_assembly_line", 5, &[0, 2], &[1]),
    ("bioreactor_vat", 5, &[0, 1, 2], &[3]),
    ("atmospheric_carbon_extractor", 5, &[0, 2], &[1]),
    ("molecular_modifier", 9, &[0, 1, 2, 3, 4, 5], &[6]),
    ("dew_condenser", 5, &[0], &[1]),
    ("irrigation_pump", 5, &[0, 2, 3], &[1]),
    ("amniotic_incubator", 5, &[0, 2], &[1]),
    ("sand_suction_quarry", 9, &[], &[0, 1, 2, 3, 4, 5, 6, 7, 8]),
    ("deep_core_drill", 9, &[0], &[1, 2, 3, 4, 5, 6, 7]),
    ("morphing_matrix_core", 5, &[0], &[]),
];

const POWER_DATA: [&str; 5] = [
    "electric_arc_furnace",
    "auto_assembly_line",
    "bioreactor_vat",
    "atmospheric_carbon_extractor",
    "molecular_modifier",
];

pub const CONSTRUCTOR: &str = "megastructure_constructor";

pub fn bars(name: &str) -> Bars {
    if POWER_DATA.contains(&name) {
        Bars::Processing
    } else if ENERGY_BLOCKS.iter().any(|entry| entry.0 == name) || crate::containers::MACHINE_NAMES.contains(&name) {
        Bars::Published
    } else {
        Bars::None
    }
}

#[cfg(test)]
pub fn menu_for(slots: usize) -> &'static str {
    match slots {
        18 => MACHINE18,
        9 => MACHINE9,
        _ => MACHINE5,
    }
}

fn column(index: usize, left: f32) -> [f32; 2] {
    [left + (index / 3) as f32 * 18.0, 18.0 + (index % 3) as f32 * 18.0]
}

pub fn positions(slots: usize, inputs: &[usize], outputs: &[usize]) -> Vec<Option<[f32; 2]>> {
    let mut placed = vec![None; slots];
    let mut taken = 0;
    for slot in outputs {
        if *slot < slots {
            placed[*slot] = Some(column(taken, 116.0));
            taken += 1;
        }
    }
    taken = 0;
    for slot in inputs {
        if *slot < slots && placed[*slot].is_none() {
            placed[*slot] = Some(column(taken, 26.0));
            taken += 1;
        }
    }
    placed
}

fn screen(width: f32, height: f32, inventory_y: f32, positions: Vec<Option<[f32; 2]>>) -> Screen {
    Screen {
        width,
        height,
        slots: positions
            .into_iter()
            .map(|at| at.map(|position| ScreenSlot { position, no_item_icon: None }))
            .collect(),
        inventory_y,
        inventory_x: 8.0,
        ..Screen::default()
    }
}

pub fn machine_screen(name: &str) -> Option<Screen> {
    if name == CONSTRUCTOR {
        let grid = (0..18).map(|index| Some([8.0 + (index % 9) as f32 * 18.0, 18.0 + (index / 9) as f32 * 18.0]));
        return Some(screen(WIDTH, HEIGHT, INVENTORY_Y, grid.collect()));
    }
    let listed = ENERGY_BLOCKS.iter().map(|entry| (entry, WIDTH));
    let processing = PROCESSING_BLOCKS.iter().map(|entry| (entry, PROC_WIDTH));
    if let Some((&(_, slots, inputs, outputs), width)) = listed.chain(processing).find(|(entry, _)| entry.0 == name) {
        let placed = positions(slots, inputs, outputs);
        let right = placed.iter().flatten().map(|at| at[0] + 24.0).fold(width, f32::max);
        let width = if name == "morphing_matrix_core" { WIDTH } else { right };
        return Some(screen(width, HEIGHT, INVENTORY_Y, placed));
    }
    let layout = crate::containers::layout(name)?;
    let placed = positions(crate::containers::MENU_SLOTS, layout.inputs, layout.outputs);
    Some(screen(WIDTH, HEIGHT, INVENTORY_Y, placed))
}

pub fn console_screen() -> Screen {
    screen(CONSOLE_WIDTH, CONSOLE_HEIGHT, CONSOLE_INVENTORY_Y, vec![Some([232.0, 180.0])])
}

pub fn split(value: i64) -> [i32; 2] {
    let value = value.clamp(0, i64::from(i32::MAX)) as i32;
    [i32::from(value as u16 as i16), value >> 16]
}

pub fn join(data: &[i32], index: usize) -> i64 {
    let part = |at: usize| data.get(at).copied().unwrap_or(0) as u16;
    i64::from(part(index)) | (i64::from(part(index + 1)) << 16)
}

pub fn filled(value: i64, max: i64, length: f32) -> f32 {
    if max <= 0 {
        return 0.0;
    }
    (value.clamp(0, max) as f64 / max as f64 * f64::from(length)).floor() as f32
}

pub fn contains(rect: [f32; 4], at: [f32; 2]) -> bool {
    at[0] >= rect[0] && at[0] < rect[0] + rect[2] && at[1] >= rect[1] && at[1] < rect[1] + rect[3]
}

pub fn wrap(text: &str, limit: usize) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    for word in text.split_whitespace() {
        match lines.last_mut() {
            Some(line) if line.chars().count() + word.chars().count() < limit => {
                line.push(' ');
                line.push_str(word);
            }
            _ => lines.push(word.to_owned()),
        }
    }
    lines
}

#[cfg(test)]
mod ui_layout_rules {
    use super::*;

    fn every_block() -> Vec<&'static str> {
        ENERGY_BLOCKS
            .iter()
            .chain(PROCESSING_BLOCKS.iter())
            .map(|entry| entry.0)
            .chain(crate::containers::MACHINE_NAMES)
            .chain([CONSTRUCTOR])
            .collect()
    }

    #[test]
    fn menu_files_declare_the_slot_counts_the_screens_use() {
        for (menu, slots) in [(MACHINE5, 5), (MACHINE9, 9), (MACHINE18, 18), (CONSOLE, 1)] {
            let name = menu.strip_prefix("sandstorm:").unwrap();
            let path = format!("{}/data/sandstorm/horizon/menu/{name}.json", env!("CARGO_MANIFEST_DIR"));
            let text = std::fs::read_to_string(path).expect(menu);
            let declared = text.split("\"slots\":").nth(1).expect(menu);
            let number: String = declared.trim().chars().take_while(char::is_ascii_digit).collect();
            assert_eq!(number.parse::<usize>().unwrap(), slots, "{menu}");
        }
        for name in every_block() {
            let slots = machine_screen(name).expect(name).slots.len();
            let menu = menu_for(slots);
            assert!(menu.ends_with(&slots.to_string()), "{name} {slots}");
        }
    }

    #[test]
    fn slots_stay_inside_the_panel_without_overlapping_bars_or_inventory() {
        for name in every_block() {
            let screen = machine_screen(name).expect(name);
            let at: Vec<[f32; 2]> = screen.slots.iter().flatten().map(|slot| slot.position).collect();
            assert!(!at.is_empty(), "{name}");
            for (index, a) in at.iter().enumerate() {
                assert!(a[0] + 16.0 <= screen.width && a[1] + 16.0 < screen.inventory_y, "{name} {a:?}");
                assert!(at[index + 1..].iter().all(|b| (a[0] - b[0]).abs() >= 16.0 || (a[1] - b[1]).abs() >= 16.0));
                if name != CONSTRUCTOR {
                    assert!(a[0] >= ENERGY_BAR[0] + ENERGY_BAR[2], "{name}");
                }
            }
        }
    }

    #[test]
    fn large_values_survive_the_sixteen_bit_wire() {
        for value in [0, 1, 32_767, 32_768, 65_535, 65_536, 100_000, 100_000_000] {
            let data: Vec<i32> = split(value).iter().map(|part| i32::from(*part as i16)).collect();
            assert_eq!(join(&data, 0), value);
        }
        assert_eq!(join(&[], 0), 0);
    }

    #[test]
    fn bars_clamp_and_text_wraps_within_the_limit() {
        assert_eq!(filled(50, 100, 54.0), 27.0);
        assert_eq!(filled(500, 100, 54.0), 54.0);
        assert_eq!(filled(1, 0, 54.0), 0.0);
        let lines = wrap(&"palavra ".repeat(20), 40);
        assert!(lines.len() > 1 && lines.iter().all(|line| line.chars().count() <= 40));
    }
}
