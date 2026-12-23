use crate::energy_machines::ACCUMULATOR_CAPACITY;
use crate::energy_nbt as nbt;
use crate::geothermal::exchanger;
use crate::ui_layout::{self as layout, contains};
use crate::ui2_canvas::{Canvas, compact, tr, trf};
use mod_api::{ClientHost, Compound, ItemStack};

const INCUBATOR_ENERGY_K: i64 = 250;
const EXCHANGER_CORE_SLOT: usize = 2;
const EXCHANGER_BATTERY_SLOT: usize = 3;

pub const MODE_BUTTON: [f32; 4] = [62.0, 36.0, 34.0, 16.0];

const EXTRA: usize = 8;
const CYAN: u32 = 0xFF00_E5FF;
const GREEN: u32 = 0xFF1B_5E20;
const ORANGE: u32 = 0xFFB3_4700;
const RED: u32 = 0xFF9B_1C1C;
const BLUE: u32 = 0xFF01_4F86;
const GRAY: u32 = 0xFF45_5A64;
const PANEL: u32 = 0xEE08_0D16;

const EXCHANGER_WATER: [f32; 4] = [48.0, 20.0, 10.0, 44.0];
const EXCHANGER_STEAM: [f32; 4] = [64.0, 40.0, 46.0, 6.0];
const DESAL_IN: [f32; 4] = [52.0, 20.0, 10.0, 44.0];
const DESAL_OUT: [f32; 4] = [142.0, 20.0, 10.0, 44.0];
const INCUBATOR_ENERGY: [f32; 4] = [8.0, 18.0, 10.0, 54.0];
const INCUBATOR_WATER: [f32; 4] = [50.0, 36.0, 10.0, 36.0];
const INCUBATOR_BIOMASS: [f32; 4] = [64.0, 36.0, 10.0, 36.0];
const INCUBATOR_PROGRESS: [f32; 4] = [80.0, 62.0, 90.0, 5.0];
const CONDENSER_TANK: [f32; 4] = [48.0, 18.0, 16.0, 48.0];
const CONDENSER_MODULE: [f32; 4] = [76.0, 26.0, 28.0, 24.0];
const CONDENSER_OUTPUT: [f32; 4] = [68.0, 58.0, 104.0, 11.0];
const PUMP_WATER: [f32; 4] = [8.0, 20.0, 10.0, 48.0];
const PUMP_PANEL: [f32; 4] = [46.0, 20.0, 66.0, 48.0];
const PUMP_NUTRIENTS: [f32; 4] = [142.0, 20.0, 10.0, 22.0];
const PUMP_ENERGY: [f32; 4] = [142.0, 46.0, 10.0, 22.0];

fn empty_slots(items: &[Option<ItemStack>]) -> i32 {
    items.iter().take(8).enumerate().fold(0, |mask, (slot, stack)| mask | (i32::from(stack.is_none()) << slot))
}

pub fn extras(name: &str, data: &Compound, items: &[Option<ItemStack>]) -> Vec<i32> {
    let read = |key: &str| nbt::read(data, key, 0) as i32;
    match name {
        "solid_state_accumulator" => {
            vec![read("mode").rem_euclid(3), read("is_charging"), read("is_discharging")]
        }
        "supercritical_heat_exchanger" => {
            vec![read("water_amount"), read("generation_rate"), read("steam_pressure"), empty_slots(items)]
        }
        "desalination_filter" => vec![read("water_input"), read("water_output"), empty_slots(items)],
        _ => Vec::new(),
    }
}

fn value(data: &[i32], index: usize) -> i64 {
    i64::from(data.get(index).copied().unwrap_or(0))
}

fn extra(data: &[i32], index: usize) -> i64 {
    value(data, EXTRA + index)
}

fn accumulator_status(data: &[i32]) -> (&'static str, u32) {
    if extra(data, 1) != 0 {
        ("gui.sandstorm.accumulator.status_charging", GREEN)
    } else if extra(data, 2) != 0 {
        ("gui.sandstorm.accumulator.status_discharging", ORANGE)
    } else {
        ("gui.sandstorm.accumulator.status_stable", GRAY)
    }
}

fn exchanger_status(data: &[i32]) -> (&'static str, u32) {
    if extra(data, 1) > 0 {
        ("gui.sandstorm.heat_exchanger.status_operating", GREEN)
    } else if extra(data, 0) <= 0 {
        ("gui.sandstorm.heat_exchanger.status_no_water", RED)
    } else {
        ("gui.sandstorm.heat_exchanger.status_full", BLUE)
    }
}

fn condenser_status(status: i64) -> (&'static str, u32) {
    match status {
        0 => ("gui.sandstorm.dew_condenser.no_sky", 0xFFFF_5252),
        1 => ("gui.sandstorm.dew_condenser.waiting_night", 0xFFFF_D740),
        2 => ("gui.sandstorm.dew_condenser.condensing", CYAN),
        _ => ("gui.sandstorm.dew_condenser.full", 0xFF69_F0AE),
    }
}

fn condenser_percent(progress: i64) -> i64 {
    progress.clamp(0, i64::from(crate::dew_condenser::MAX_PROGRESS)) * 100
        / i64::from(crate::dew_condenser::MAX_PROGRESS)
}

pub fn draw(host: &dyn ClientHost, canvas: &mut Canvas<'_>, name: &str, data: &[i32]) {
    match name {
        "solid_state_accumulator" => {
            let mode = ["AUTO", "CHG", "DIS"][extra(data, 0).clamp(0, 2) as usize];
            canvas.button(MODE_BUTTON, mode, CYAN, PANEL, CYAN);
            let (key, color) = accumulator_status(data);
            canvas.centered(&tr(host, key), [88.0, 60.0], 150.0, color);
        }
        "supercritical_heat_exchanger" => {
            let (key, color) = exchanger_status(data);
            canvas.centered(&tr(host, key), [87.0, 24.0], 56.0, color);
            canvas.column(EXCHANGER_WATER, extra(data, 0), i64::from(exchanger::MAX_WATER), 0xFF02_84C7);
            canvas.bar(EXCHANGER_STEAM, extra(data, 2), 100, 0xFFFF_7043);
            canvas.fit("GERAÇÃO", [138.0, 20.0], 34.0, GRAY);
            canvas.fit(&format!("+{} J/t", compact(extra(data, 1))), [138.0, 31.0], 34.0, ORANGE);
            canvas.fit("VAPOR", [138.0, 44.0], 34.0, GRAY);
            canvas.fit(&format!("{}%", extra(data, 2)), [138.0, 55.0], 34.0, ORANGE);
        }
        "desalination_filter" => {
            let max = i64::from(crate::desalination::MAX_WATER);
            canvas.column(DESAL_IN, extra(data, 0), max, 0xFF00_97A7);
            canvas.column(DESAL_OUT, extra(data, 1), max, CYAN);
        }
        "amniotic_incubator" => {
            let active = value(data, 7) != 0;
            let (key, color) = if active {
                ("gui.sandstorm.incubator.status_incubating", GREEN)
            } else {
                ("gui.sandstorm.incubator.status_standby", GRAY)
            };
            canvas.fit(&tr(host, key), [48.0, 20.0], 62.0, color);
            canvas.column(INCUBATOR_ENERGY, value(data, 0), INCUBATOR_ENERGY_K, CYAN);
            let water = i64::from(crate::proc_life::INCUBATOR_MAX_WATER);
            canvas.column(INCUBATOR_WATER, value(data, 1), water, 0xFF02_84C7);
            let biomass = i64::from(crate::proc_life::MAX_BIOMASS);
            canvas.column(INCUBATOR_BIOMASS, value(data, 2), biomass, 0xFF66_BB6A);
            canvas.bar(INCUBATOR_PROGRESS, value(data, 3), 100, 0xFF10_B981);
        }
        "dew_condenser" => {
            canvas.column(CONDENSER_TANK, value(data, 0), i64::from(crate::dew_condenser::MAX_WATER), 0xFF00_B0FF);
            canvas.fill([88.0, 28.0, 4.0, 4.0], condenser_status(value(data, 2)).1);
            canvas.bar([76.0, 42.0, 28.0, 5.0], condenser_percent(value(data, 1)), 100, CYAN);
            canvas.button(CONDENSER_OUTPUT, &tr(host, "gui.sandstorm.dew_condenser.output_down"), CYAN, PANEL, CYAN);
        }
        "irrigation_pump" => {
            let water = i64::from(crate::proc_water::PUMP_MAX_WATER);
            let nutrients = i64::from(crate::proc_water::PUMP_MAX_NUTRIENTS);
            let energy = i64::from(crate::proc_water::PUMP_MAX_ENERGY);
            canvas.column(PUMP_WATER, value(data, 1), water, CYAN);
            canvas.column(PUMP_NUTRIENTS, value(data, 2), nutrients, 0xFF2E_CC71);
            canvas.column(PUMP_ENERGY, value(data, 0), energy, CYAN);
            canvas.fill(PUMP_PANEL, PANEL);
            let active = value(data, 5) != 0;
            let (status, color) = if active { ("● ATIVO", 0xFF00_E676) } else { ("○ STANDBY", CYAN) };
            canvas.centered(status, [79.0, 25.0], 60.0, color);
            let sprinklers = trf(host, "gui.sandstorm.irrigation_pump.sprinklers", &[value(data, 3).to_string()]);
            canvas.centered(&sprinklers, [79.0, 41.0], 60.0, 0xFF80_D8FF);
            let reach = trf(host, "gui.sandstorm.irrigation_pump.reach", &[value(data, 4).to_string()]);
            canvas.centered(&reach, [79.0, 54.0], 60.0, 0xFFA5_D6A7);
        }
        _ => {}
    }
}

fn keyed(host: &dyn ClientHost, keys: &[&str]) -> Vec<String> {
    keys.iter().map(|key| tr(host, key)).collect()
}

fn empty_hint(name: &str, data: &[i32], at: [f32; 2], slot: usize, mask: usize) -> bool {
    let Some(screen) = layout::machine_screen(name) else { return false };
    let Some(Some(place)) = screen.slots.get(slot) else { return false };
    let [x, y] = place.position;
    extra(data, mask) & (1 << slot) != 0 && contains([x, y, 16.0, 16.0], at)
}

pub fn tooltip(host: &dyn ClientHost, name: &str, data: &[i32], at: [f32; 2]) -> Vec<String> {
    match name {
        "solid_state_accumulator" if contains(MODE_BUTTON, at) => {
            let keys: &[&str] = match extra(data, 0) {
                1 => &["gui.sandstorm.accumulator.mode_charge_title", "gui.sandstorm.accumulator.mode_charge_desc"],
                2 => &[
                    "gui.sandstorm.accumulator.mode_discharge_title",
                    "gui.sandstorm.accumulator.mode_discharge_desc1",
                    "gui.sandstorm.accumulator.mode_discharge_desc2",
                ],
                _ => &[
                    "gui.sandstorm.accumulator.mode_auto_title",
                    "gui.sandstorm.accumulator.mode_auto_desc1",
                    "gui.sandstorm.accumulator.mode_auto_desc2",
                ],
            };
            keyed(host, keys)
        }
        "solid_state_accumulator" if contains(layout::ENERGY_BAR, at) => {
            let stored = layout::join(data, 0);
            let args = [
                compact(stored),
                compact(ACCUMULATOR_CAPACITY),
                (stored * 100 / ACCUMULATOR_CAPACITY.max(1)).to_string(),
            ];
            vec![trf(host, "gui.sandstorm.accumulator.energy", &args)]
        }
        "supercritical_heat_exchanger" => {
            if contains(EXCHANGER_WATER, at) {
                let mut lines = keyed(host, &["gui.sandstorm.heat_exchanger.water_title"]);
                lines.push(format!("{} / {} mB", extra(data, 0), exchanger::MAX_WATER));
                lines
            } else if contains(layout::ENERGY_BAR, at) {
                keyed(host, &["gui.sandstorm.heat_exchanger.energy_title"])
            } else if contains(EXCHANGER_STEAM, at) {
                let mut lines = keyed(host, &["gui.sandstorm.heat_exchanger.steam_title"]);
                lines.push(format!("{}%", extra(data, 2)));
                lines
            } else if empty_hint(name, data, at, EXCHANGER_CORE_SLOT, 3) {
                keyed(host, &[
                    "gui.sandstorm.heat_exchanger.core_slot_title",
                    "gui.sandstorm.heat_exchanger.core_slot_desc",
                ])
            } else if empty_hint(name, data, at, EXCHANGER_BATTERY_SLOT, 3) {
                keyed(host, &[
                    "gui.sandstorm.heat_exchanger.battery_slot_title",
                    "gui.sandstorm.heat_exchanger.battery_slot_desc",
                ])
            } else {
                Vec::new()
            }
        }
        "desalination_filter" => {
            let tank = |key: &str, amount: i64| {
                vec![tr(host, key), format!("{amount} / {} mB", crate::desalination::MAX_WATER)]
            };
            if contains(DESAL_IN, at) {
                return tank("gui.sandstorm.desal_filter.in_tank", extra(data, 0));
            }
            if contains(DESAL_OUT, at) {
                return tank("gui.sandstorm.desal_filter.out_tank", extra(data, 1));
            }
            [(0, "water_in"), (1, "water_out"), (2, "salt_out"), (4, "cartridge")]
                .into_iter()
                .find(|(slot, _)| empty_hint(name, data, at, *slot, 2))
                .map(|(_, key)| vec![tr(host, &format!("gui.sandstorm.desal_filter.{key}"))])
                .unwrap_or_default()
        }
        "amniotic_incubator" => {
            let titled = |title: &str, desc: &str, args: &[String]| {
                vec![tr(host, title), trf(host, desc, args)]
            };
            if contains(INCUBATOR_ENERGY, at) {
                let args = [compact(value(data, 0) * 1000), compact(INCUBATOR_ENERGY_K * 1000)];
                titled("gui.sandstorm.incubator.energy_title", "gui.sandstorm.incubator.energy_desc", &args)
            } else if contains(INCUBATOR_WATER, at) {
                let args = [value(data, 1).to_string(), crate::proc_life::INCUBATOR_MAX_WATER.to_string()];
                titled("gui.sandstorm.incubator.water_title", "gui.sandstorm.incubator.water_desc", &args)
            } else if contains(INCUBATOR_BIOMASS, at) {
                let args = [value(data, 2).to_string(), crate::proc_life::MAX_BIOMASS.to_string()];
                titled("gui.sandstorm.incubator.biomass_title", "gui.sandstorm.incubator.biomass_desc", &args)
            } else if contains(INCUBATOR_PROGRESS, at) {
                let args = [value(data, 3).to_string()];
                titled("gui.sandstorm.incubator.progress_title", "gui.sandstorm.incubator.progress_desc", &args)
            } else {
                Vec::new()
            }
        }
        "dew_condenser" => {
            if contains(CONDENSER_TANK, at) {
                let water = value(data, 0);
                vec![
                    tr(host, "gui.sandstorm.dew_condenser.reservoir"),
                    format!("{water} / {} mB", crate::dew_condenser::MAX_WATER),
                    trf(host, "gui.sandstorm.dew_condenser.bottles", &[(water / 250).to_string()]),
                ]
            } else if contains(CONDENSER_MODULE, at) {
                vec![
                    tr(host, condenser_status(value(data, 2)).0),
                    format!("{}%", condenser_percent(value(data, 1))),
                ]
            } else if contains(CONDENSER_OUTPUT, at) {
                keyed(host, &[
                    "gui.sandstorm.dew_condenser.output_down",
                    "gui.sandstorm.dew_condenser.output_down_desc",
                ])
            } else {
                Vec::new()
            }
        }
        "irrigation_pump" => {
            let titled = |title: &str, desc: &str, amount: i64, max: i32| {
                vec![tr(host, title), trf(host, desc, &[amount.to_string(), max.to_string()])]
            };
            if contains(PUMP_WATER, at) {
                titled(
                    "gui.sandstorm.irrigation_pump.water_tank",
                    "gui.sandstorm.irrigation_pump.water",
                    value(data, 1),
                    crate::proc_water::PUMP_MAX_WATER,
                )
            } else if contains(PUMP_NUTRIENTS, at) {
                titled(
                    "gui.sandstorm.irrigation_pump.nutrient_tank",
                    "gui.sandstorm.irrigation_pump.nutrients",
                    value(data, 2),
                    crate::proc_water::PUMP_MAX_NUTRIENTS,
                )
            } else if contains(PUMP_ENERGY, at) {
                let args = [compact(value(data, 0)), compact(i64::from(crate::proc_water::PUMP_MAX_ENERGY))];
                vec![trf(host, "gui.sandstorm.irrigation_pump.energy", &args)]
            } else if contains(PUMP_PANEL, at) {
                let status = if value(data, 5) != 0 { "Status: Ativo" } else { "Status: Em Espera" };
                vec![
                    "Monitor de Irrigação".to_owned(),
                    status.to_owned(),
                    trf(host, "gui.sandstorm.irrigation_pump.sprinklers", &[value(data, 3).to_string()]),
                    trf(host, "gui.sandstorm.irrigation_pump.reach", &[value(data, 4).to_string()]),
                ]
            } else {
                Vec::new()
            }
        }
        _ => Vec::new(),
    }
}

#[cfg(test)]
mod ui_labels_rules {
    use super::*;

    #[test]
    fn extras_follow_the_published_header() {
        let mut data = Compound::new();
        nbt::write(&mut data, "water_input", 750);
        assert_eq!(extras("desalination_filter", &data, &[None, None]), vec![750, 0, 3]);
        assert!(extras("printer_3d", &data, &[]).is_empty());
    }

    #[test]
    fn condenser_progress_is_a_percentage() {
        assert_eq!(condenser_percent(100), 50);
        assert_eq!(condenser_percent(999), 100);
    }
}
