use crate::ui2_canvas::{Canvas, tr, trf};
use crate::ui_labels;
use crate::ui_layout::{self as layout, Bars, CONSTRUCTOR, ENERGY_BAR, PROGRESS_BAR};
use crate::{chemical_refinery, desalination, energy_machines as rules, geothermal, hydroponic, thermal_generator};
use mod_api::{
    BlockEntityPart, BlockEntityTickEvent, BlockEntityTicksEvent, BlockPart, ClientHost, Compound, Host, MenuButtonEvent,
    Registrar, Screen, ScreenClickEvent, ScreenDrawEvent, ScreenEvent, ScreenTooltipEvent, ServerHost, Tag,
};
use std::sync::Mutex;

const CORE: &str = "morphing_matrix_core";
const ACCUMULATOR: &str = "solid_state_accumulator";
const BUTTON: [f32; 4] = [8.0, 58.0, 90.0, 14.0];
const CORE_BUTTON: [f32; 4] = [72.0, 18.0, 96.0, 14.0];
const PHASES: [&str; 4] = ["solid", "liquefying", "liquid", "solidifying"];

static PENDING: Mutex<Vec<([i32; 3], u128)>> = Mutex::new(Vec::new());

fn take_presses(pos: [i32; 3]) -> Vec<u128> {
    let Ok(mut pending) = PENDING.lock() else { return Vec::new() };
    let mut players = Vec::new();
    pending.retain(|(at, player)| {
        if *at == pos {
            players.push(*player);
        }
        *at != pos
    });
    players
}

pub fn reset() {
    if let Ok(mut pending) = PENDING.lock() {
        pending.clear();
    }
}

struct ScreenPart {
    name: &'static str,
    max_progress: i32,
}

fn read(nbt: &Compound, key: &str) -> i64 {
    match nbt.get(&key.into()) {
        Some(Tag::Int(value)) => i64::from(*value),
        _ => 0,
    }
}

pub fn capacity(name: &str) -> i64 {
    match name {
        "thermal_generator" => rules::THERMAL_CAPACITY,
        "basic_thermal_generator" => thermal_generator::BASIC_CAPACITY,
        "solid_state_accumulator" => rules::ACCUMULATOR_CAPACITY,
        "stellar_singularity_reactor" => rules::REACTOR_CAPACITY,
        "supercritical_heat_exchanger" => i64::from(geothermal::exchanger::MAX_ENERGY),
        "deep_core_borehole" => i64::from(geothermal::borehole::MAX_ENERGY),
        "litho_plasma_extractor" => i64::from(geothermal::litho::MAX_ENERGY),
        _ => i64::from(crate::machine::DEFAULT_MAX_ENERGY),
    }
}

fn max_progress(name: &str) -> i32 {
    match name {
        "chemical_refinery" => chemical_refinery::MAX_PROGRESS,
        "hydroponic_chamber" => hydroponic::MAX_PROGRESS,
        "desalination_filter" => desalination::MAX_PROGRESS,
        _ => crate::MACHINES.iter().find(|machine| machine.name == name).map_or(0, |machine| machine.max_progress),
    }
}

fn published(name: &str, max: i32, nbt: &Compound) -> Vec<i32> {
    let key = if name == "solid_state_accumulator" { "storedEnergy" } else { "energy" };
    let (progress, total) = match name {
        "basic_thermal_generator" => (read(nbt, "burn_time"), read(nbt, "max_burn_time")),
        _ => (read(nbt, "progress"), i64::from(max)),
    };
    let mut data = Vec::new();
    data.extend(layout::split(read(nbt, key)));
    data.extend(layout::split(capacity(name)));
    data.extend(layout::split(progress));
    data.extend(layout::split(total));
    data
}

fn values(kind: Bars, data: &[i32]) -> [i64; 4] {
    let plain = |index: usize| i64::from(data.get(index).copied().unwrap_or(0));
    match kind {
        Bars::Published => [0, 2, 4, 6].map(|index| layout::join(data, index)),
        _ => [0, 1, 2, 3].map(plain),
    }
}

fn button(name: &str) -> Option<([f32; 4], &'static str)> {
    match name {
        CONSTRUCTOR => Some((BUTTON, "gui.sandstorm.hz.constructor.next")),
        CORE => Some((CORE_BUTTON, "gui.sandstorm.hz.morphing.save")),
        ACCUMULATOR => Some((ui_labels::MODE_BUTTON, "")),
        _ => None,
    }
}

impl ScreenPart {
    fn owns(&self, block: &str) -> bool {
        block.strip_prefix("sandstorm:") == Some(self.name)
    }
}

#[mod_api::horizon_part]
impl BlockPart for ScreenPart {}

#[mod_api::horizon_part]
impl BlockEntityPart for ScreenPart {
    fn screen(&self, _: &dyn Host, event: &mut ScreenEvent<'_>) -> Option<Screen> {
        self.owns(event.block).then(|| layout::machine_screen(self.name)).flatten()
    }

    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        if self.owns(event.block) && (layout::bars(self.name) == Bars::Published || button(self.name).is_some()) {
            event.ticks = true;
        }
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let pos = event.pos;
        for player in take_presses(pos) {
            match self.name {
                CONSTRUCTOR => crate::sys_megastructure::cycle_blueprint(host, player, pos),
                CORE => crate::sys_morphing::save_blueprint(host, player, pos),
                ACCUMULATOR => {
                    let mode = crate::energy_nbt::read(&event.entity.nbt, "mode", 0);
                    crate::energy_nbt::write(&mut event.entity.nbt, "mode", (mode + 1).rem_euclid(3));
                }
                _ => {}
            }
        }
        let data = match self.name {
            CONSTRUCTOR => crate::sys_megastructure::ui_data(host, pos),
            CORE => crate::sys_morphing::ui_data(host, pos),
            _ if layout::bars(self.name) == Bars::Published => {
                let mut data = published(self.name, self.max_progress, &event.entity.nbt);
                data.extend(ui_labels::extras(self.name, &event.entity.nbt, &event.entity.items));
                Some(data)
            }
            _ => None,
        };
        if let Some(data) = data {
            event.entity.data = data;
        }
    }

    fn screen_draw(&self, host: &dyn ClientHost, event: &mut ScreenDrawEvent<'_>) {
        if !self.owns(event.block) {
            return;
        }
        let [x, y] = event.origin;
        let kind = layout::bars(self.name);
        if kind != Bars::None {
            let [energy, capacity, progress, total] = values(kind, event.data);
            let [left, top, width, height] = ENERGY_BAR;
            let full = layout::filled(energy, capacity, height);
            event.draw.fill([x + left - 1.0, y + top - 1.0, width + 2.0, height + 2.0], 0xFF20_2020);
            event.draw.fill([x + left, y + top + height - full, width, full], 0xFFE0_8A1E);
            if total > 0 {
                let [left, top, width, height] = PROGRESS_BAR;
                let done = layout::filled(progress, total, width);
                event.draw.fill([x + left - 1.0, y + top - 1.0, width + 2.0, height + 2.0], 0xFF20_2020);
                event.draw.fill([x + left, y + top, done, height], 0xFF3F_BF5F);
            }
        }
        let value = |index: usize| event.data.get(index).copied().unwrap_or(0);
        let lines = match self.name {
            CONSTRUCTOR => vec![
                trf(host, "gui.sandstorm.hz.constructor.blueprint", &[
                    (value(0) + 1).to_string(),
                    value(1).to_string(),
                    value(2).to_string(),
                ]),
                format!("FE {}", layout::join(event.data, 3)),
            ],
            CORE => vec![
                tr(host, &format!("gui.sandstorm.hz.morphing.{}", PHASES[value(0).clamp(0, 3) as usize])),
                trf(host, "gui.sandstorm.hz.morphing.saved", &[value(1).to_string()]),
                trf(host, "gui.sandstorm.hz.morphing.reserve", &[value(2).to_string()]),
            ],
            _ => Vec::new(),
        };
        let (left, top, line_height, scale) =
            if self.name == CORE { (72.0, 38.0, 10.0, 1.0) } else { (102.0, 58.0, 8.0, 0.66) };
        for (line, text) in lines.iter().enumerate() {
            event.draw.text_scaled(text, [x + left, y + top + line as f32 * line_height], 0xFF20_2020, false, scale);
        }
        let mut canvas = Canvas { draw: &mut *event.draw, origin: event.origin };
        ui_labels::draw(host, &mut canvas, self.name, event.data);
        if let Some(([left, top, width, height], label)) = button(self.name).filter(|_| self.name != ACCUMULATOR) {
            event.draw.fill([x + left, y + top, width, height], 0xFF30_3840);
            event.draw.text(&tr(host, label), [x + left + 4.0, y + top + 3.0], 0xFFFF_FFFF, false);
        }
    }

    fn screen_tooltip(&self, host: &dyn ClientHost, event: &mut ScreenTooltipEvent<'_>) {
        let kind = layout::bars(self.name);
        if !self.owns(event.block) {
            return;
        }
        let labels = ui_labels::tooltip(host, self.name, event.data, event.at);
        let replaced = self.name == ACCUMULATOR && !labels.is_empty();
        event.lines.extend(labels);
        if kind == Bars::None || replaced {
            return;
        }
        let [energy, capacity, progress, total] = values(kind, event.data);
        if layout::contains(ENERGY_BAR, event.at) {
            let args = [energy.to_string(), capacity.to_string()];
            event.lines.push(trf(host, "gui.sandstorm.hz.machine.energy", &args));
        } else if total > 0 && layout::contains(PROGRESS_BAR, event.at) {
            let percent = progress.clamp(0, total) * 100 / total;
            event.lines.push(trf(host, "gui.sandstorm.hz.machine.progress", &[percent.to_string()]));
        }
    }

    fn screen_click(&self, _: &dyn ClientHost, event: &mut ScreenClickEvent<'_>) -> Option<i32> {
        if !self.owns(event.block) || event.right {
            return None;
        }
        button(self.name).filter(|(rect, _)| layout::contains(*rect, event.at)).map(|_| 0)
    }

    fn menu_button(&self, host: &mut dyn ServerHost, event: &mut MenuButtonEvent<'_>) {
        if event.context.id != 0 {
            return;
        }
        let _ = host;
        if button(self.name).is_some()
            && let Ok(mut pending) = PENDING.lock()
        {
            pending.push((event.context.pos, event.context.player));
        }
    }
}

pub fn register(r: &mut dyn Registrar) {
    let names = layout::ENERGY_BLOCKS
        .iter()
        .chain(layout::PROCESSING_BLOCKS.iter())
        .map(|entry| entry.0)
        .chain(crate::containers::MACHINE_NAMES)
        .chain([CONSTRUCTOR]);
    for name in names {
        let kind = r.block_entity_type_key(&format!("sandstorm:{name}"));
        let part = ScreenPart { name, max_progress: max_progress(name) };
        r.block_entity_part(&kind, part).expect("native machine screen");
    }
}

#[cfg(test)]
mod ui_machines_rules {
    use super::*;

    #[test]
    fn published_data_round_trips_energy_and_progress() {
        let mut nbt = Compound::new();
        nbt.insert("storedEnergy".into(), Tag::Int(400_000));
        let data = published("solid_state_accumulator", 0, &nbt);
        assert_eq!(values(Bars::Published, &data), [400_000, rules::ACCUMULATOR_CAPACITY, 0, 0]);
    }

    #[test]
    fn native_machines_have_a_progress_total() {
        for name in crate::containers::MACHINE_NAMES {
            assert!(max_progress(name) > 0, "{name}");
        }
    }
}
