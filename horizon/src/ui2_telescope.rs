use crate::event_weather;
use crate::proc_common::{
    Machine, center, container, declare, level_in_place, read_int, read_int_or, write_int,
};
use crate::ui2_canvas::{CYAN, Canvas, LINE, MUTED, compact, panel_screen, tr, trf};
use crate::ui2_views::View;
use crate::ui_layout::{self, contains, join, split};
use mod_api::item::containers::ModBlockEntityFields as Fields;
use mod_api::{ClientHost, ParticleKey, ParticleOptions, Registrar, Screen, ServerHost, SoundSource};
use std::sync::OnceLock;

const NAME: &str = "spectral_survey_telescope";
pub const MAX_ENERGY: i32 = 50_000;
pub const SCAN_COST: i32 = 500;
const TARGETS: [&str; 5] = ["andromeda", "crab", "kepler", "cygnus", "solar"];
const BANDS: [&str; 3] = ["optical", "infrared", "radio"];
const CYCLE: [f32; 4] = [136.0, 20.0, 84.0, 14.0];
const FILTERS: [[f32; 4]; 3] = [[136.0, 37.0, 26.0, 12.0], [165.0, 37.0, 26.0, 12.0], [194.0, 37.0, 26.0, 12.0]];
const SCAN: [f32; 4] = [136.0, 52.0, 84.0, 13.0];
const GAUGE: [f32; 4] = [136.0, 68.0, 84.0, 5.0];
const VIEWPORT: [f32; 4] = [10.0, 18.0, 120.0, 90.0];
const WEATHER: [f32; 4] = [132.0, 108.0, 88.0, 12.0];
const DISK: [f32; 2] = [198.0, 88.0];
const SIZE: [f32; 2] = [230.0, 208.0];

static END_ROD: OnceLock<ParticleKey> = OnceLock::new();

struct State {
    energy: i64,
    filter: usize,
    target: usize,
    progress: i32,
    sky: bool,
    threat: i32,
    seconds: i64,
    time: i64,
}

fn state(data: &[i32]) -> State {
    let value = |index: usize| data.get(index).copied().unwrap_or(0);
    State {
        energy: join(data, 0),
        filter: value(2).clamp(0, 2) as usize,
        target: value(3).clamp(0, 4) as usize,
        progress: value(4).clamp(0, 100),
        sky: value(5) != 0,
        threat: value(6),
        seconds: join(data, 7),
        time: join(data, 9),
    }
}

pub fn button_at(at: [f32; 2]) -> Option<i32> {
    if contains(CYCLE, at) {
        return Some(0);
    }
    if let Some(index) = FILTERS.iter().position(|rect| contains(*rect, at)) {
        return Some(index as i32 + 1);
    }
    contains(SCAN, at).then_some(4)
}

struct Telescope;

impl Machine for Telescope {
    fn name(&self) -> &'static str {
        NAME
    }

    fn tick(&self, host: &mut dyn ServerHost, pos: [i32; 3], fields: &mut Fields) {
        let Some(level) = level_in_place(host) else { return };
        let now = level.game_time(host).unwrap_or(0);
        let sky = level.can_see_sky(host, [pos[0], pos[1] + 1, pos[2]]).unwrap_or(false);
        let mut energy = read_int_or(&fields.nbt, "storedEnergy", MAX_ENERGY);
        if sky {
            energy = MAX_ENERGY.min(energy + 50);
        }
        let mut progress = read_int(&fields.nbt, "scanProgress");
        if progress > 0 && progress < 100 && energy >= 10 && now % 10 == 0 {
            energy -= 10;
            progress += 1;
        }
        write_int(&mut fields.nbt, "storedEnergy", energy);
        write_int(&mut fields.nbt, "scanProgress", progress);
        if now % 40 == 0 {
            crate::energy_nbt::set_property(host, level, pos, "active", if sky { "true" } else { "false" });
        }
        let (threat, seconds) = event_weather::forecast(now);
        let energy = split(i64::from(energy));
        let seconds = split(seconds);
        let time = split(now % 72_000);
        fields.data = vec![
            energy[0],
            energy[1],
            read_int(&fields.nbt, "activeFilter"),
            read_int(&fields.nbt, "celestialTarget"),
            progress,
            i32::from(sky),
            threat,
            seconds[0],
            seconds[1],
            time[0],
            time[1],
        ];
    }

    fn press_by(&self, host: &mut dyn ServerHost, _: u128, pos: [i32; 3], button: usize, fields: &mut Fields) {
        let dimension = host.dimension();
        let Some(level) = host.level(dimension) else { return };
        let sound = |host: &mut dyn ServerHost, id: &str, pitch: f32| {
            level.play_sound(host, id, center(pos, 0.5), SoundSource::Blocks, 0.8, pitch);
        };
        match button {
            0 => {
                let next = (read_int(&fields.nbt, "celestialTarget") + 1).rem_euclid(5);
                write_int(&mut fields.nbt, "celestialTarget", next);
                write_int(&mut fields.nbt, "scanProgress", 0);
                sound(host, "minecraft:ui.button.click", 1.2);
            }
            1..=3 => {
                write_int(&mut fields.nbt, "activeFilter", button as i32 - 1);
                sound(host, "minecraft:ui.button.click", 1.0);
            }
            4 => {
                let energy = read_int_or(&fields.nbt, "storedEnergy", MAX_ENERGY);
                if energy < SCAN_COST || level.can_see_sky(host, [pos[0], pos[1] + 1, pos[2]]) != Some(true) {
                    return;
                }
                write_int(&mut fields.nbt, "storedEnergy", energy - SCAN_COST);
                let scanned = 100.min(read_int(&fields.nbt, "scanProgress") + 25);
                write_int(&mut fields.nbt, "scanProgress", scanned);
                sound(host, "minecraft:block.beacon.activate", 1.6);
                if let Some(key) = END_ROD.get() {
                    level.send_particles(host, &ParticleOptions::simple(*key), None, center(pos, 1.2), [0.2, 0.3, 0.2], 0.05, 8);
                }
            }
            _ => {}
        }
    }
}

fn dot(canvas: &mut Canvas<'_>, x: f32, y: f32, size: f32, color: u32) {
    let [left, top, width, height] = VIEWPORT;
    if x >= left + 2.0 && x < left + width - 2.0 && y >= top + 2.0 && y < top + height - 2.0 {
        canvas.fill([x.floor(), y.floor(), size, size], color);
    }
}

fn sky_object(canvas: &mut Canvas<'_>, state: &State) {
    let (primary, core) = match state.filter {
        1 => (0x00FF_6D00, 0xFFFF_AB40),
        2 => (0x00E0_40FB, 0xFF76_FF03),
        _ => (0x0000_E5FF, 0xFFFF_D54F),
    };
    let [cx, cy] = [70.0_f32, 63.0];
    let time = state.time as f32;
    for index in 0..36 {
        let angle = index as f32 * 0.35 + time * 0.005;
        let distance = (10 + (index * 7) % 46) as f32;
        dot(canvas, cx + angle.cos() * distance, cy + angle.sin() * distance * 0.65, 1.0, 0x99E0_F7FA);
    }
    match state.target {
        0 => {
            canvas.fill([cx - 3.0, cy - 2.0, 7.0, 5.0], core);
            for step in 0..30 {
                let radius = 4.0 + step as f32 * 0.9;
                let angle = step as f32 * 0.22 + time * 0.02;
                let color = ((0xEE - step * 6).max(0x33) as u32) << 24 | primary;
                for side in [1.0, -1.0] {
                    dot(canvas, cx + side * angle.cos() * radius, cy + side * angle.sin() * radius * 0.5, 1.0, color);
                }
            }
        }
        1 => {
            for index in 0..24 {
                let angle = index as f32 * std::f32::consts::PI / 12.0;
                let pulse = 14.0 + (time * 0.12 + index as f32).sin() * 4.0;
                let color = if index % 2 == 0 { 0xCC00_0000 | primary } else { core };
                dot(canvas, cx + angle.cos() * pulse, cy + angle.sin() * pulse * 0.8, 3.0, color);
            }
            canvas.fill([cx - 2.0, cy - 2.0, 5.0, 5.0], 0xFFFF_FFFF);
        }
        2 => {
            canvas.fill([cx - 6.0, cy - 6.0, 13.0, 13.0], 0xFF00_0000 | primary);
            canvas.fill([cx - 4.0, cy - 4.0, 9.0, 9.0], core);
            for offset in (-16_i32..=16).filter(|offset| offset.abs() > 6) {
                dot(canvas, cx + offset as f32, cy - offset as f32 * 0.25, 1.0, 0xFFE0_F7FA);
            }
        }
        3 => {
            let size = 2.0 + (time * 0.4).sin().abs() * 3.0;
            canvas.fill([cx - size, cy - size, size * 2.0 + 1.0, size * 2.0 + 1.0], 0xFFFF_FFFF);
            for step in (4..=28).step_by(2) {
                let color = ((255 - step * 8).max(0x22) as u32) << 24 | primary;
                canvas.fill([cx, cy - step as f32, 1.0, 1.0], color);
                canvas.fill([cx, cy + step as f32, 1.0, 1.0], color);
            }
        }
        _ => {
            let radius = 8.0 + (time * 0.15).sin() * 2.0;
            canvas.fill([cx - radius, cy - radius, radius * 2.0 + 1.0, radius * 2.0 + 1.0], core);
            for index in 0..8 {
                let angle = index as f32 * std::f32::consts::PI / 4.0 + time * 0.05;
                let reach = radius + 4.0;
                dot(canvas, cx + angle.cos() * reach, cy + angle.sin() * reach, 2.0, 0xFF00_0000 | primary);
            }
        }
    }
}

pub struct TelescopeView;

impl View for TelescopeView {
    fn screen(&self) -> Screen {
        panel_screen(SIZE[0], SIZE[1], Some([35.0, 122.0]), vec![Some(DISK), None, None, None, None])
    }

    fn draw(&self, host: &dyn ClientHost, canvas: &mut Canvas<'_>, data: &[i32]) {
        let state = state(data);
        let text = |name: &str| tr(host, &format!("gui.sandstorm.hz.telescope.{name}"));
        canvas.chassis(SIZE[0], SIZE[1]);
        canvas.fit(&tr(host, "block.sandstorm.spectral_survey_telescope"), [8.0, 5.0], 214.0, CYAN);
        canvas.fit(&tr(host, "container.inventory"), [35.0, 111.0], 90.0, MUTED);
        canvas.slot(DISK, LINE);
        canvas.inventory([35.0, 122.0]);
        canvas.fill(VIEWPORT, 0xFF02_040A);
        canvas.outline([9.0, 17.0, 122.0, 92.0], LINE);
        sky_object(canvas, &state);
        canvas.fit(&text(&format!("abbr_{}", TARGETS[state.target])), [86.0, 24.0], 40.0, 0xFFE0_F7FA);
        let (key, color) = if state.sky { ("sky_open", 0xFF00_E676) } else { ("sky_blocked", 0xFFFF_5252) };
        canvas.fit(&text(key), [16.0, 95.0], 70.0, color);
        canvas.fit(&format!("{}%", state.progress), [102.0, 95.0], 22.0, 0xFF76_FF03);
        canvas.fill([12.0, 104.0, 116.0, 2.0], 0xFF05_080E);
        canvas.fill([12.0, 104.0, ui_layout::filled(i64::from(state.progress), 100, 116.0), 2.0], CYAN);
        let target = text(&format!("target_{}", TARGETS[state.target]));
        canvas.button(CYCLE, &trf(host, "gui.sandstorm.hz.telescope.target", &[target]), LINE, 0xFF05_080E, 0xFFE0_F7FA);
        for (index, (rect, color)) in FILTERS.iter().zip([CYAN, 0xFFFF_6D00, 0xFFE0_40FB]).enumerate() {
            let on = state.filter == index;
            let (back, ink) = if on { (color, 0xFF07_0B14) } else { (0xFF05_080E, 0xFFB0_BEC5) };
            canvas.button(*rect, &text(&format!("short_{}", BANDS[index])), if on { color } else { LINE }, back, ink);
        }
        canvas.button(SCAN, &trf(host, "gui.sandstorm.hz.telescope.scan", &[SCAN_COST.to_string()]), LINE, 0xFF05_080E, CYAN);
        canvas.bar(GAUGE, state.energy, i64::from(MAX_ENERGY), CYAN);
        let energy = format!("{} / {} EU", compact(state.energy), compact(i64::from(MAX_ENERGY)));
        canvas.fit(&energy, [136.0, 75.0], 84.0, MUTED);
        canvas.fit(&text("disk"), [136.0, 91.0], 58.0, MUTED);
        let seconds = [state.seconds.to_string()];
        let (line, color) = match state.threat {
            2 => (trf(host, "gui.sandstorm.hz.telescope.storm", &seconds), 0xFFFF_5252),
            1 => (trf(host, "gui.sandstorm.hz.telescope.warning", &seconds), 0xFFFF_AB40),
            _ => (text("clear"), 0xFF80_DEEA),
        };
        canvas.fill([136.0, 114.0, 3.0, 3.0], color);
        canvas.fit(&line, [142.0, 111.0], 78.0, color);
    }

    fn click(&self, _: &[i32], at: [f32; 2]) -> Option<i32> {
        button_at(at)
    }

    fn tooltip(&self, host: &dyn ClientHost, data: &[i32], at: [f32; 2]) -> Vec<String> {
        let state = state(data);
        let text = |name: &str| tr(host, &format!("gui.sandstorm.hz.telescope.{name}"));
        let pair = |name: &str| vec![text(&format!("{name}_title")), text(&format!("{name}_body"))];
        if contains(VIEWPORT, at) {
            let target = text(&format!("target_{}", TARGETS[state.target]));
            let band = text(&format!("band_{}", BANDS[state.filter]));
            vec![
                text("view_title"),
                trf(host, "gui.sandstorm.hz.telescope.target", &[target]),
                trf(host, "gui.sandstorm.hz.telescope.band", &[band]),
                text(if state.sky { "sky_open" } else { "sky_blocked" }),
                trf(host, "gui.sandstorm.hz.telescope.progress", &[state.progress.to_string()]),
            ]
        } else if contains(CYCLE, at) {
            pair("cycle")
        } else if let Some(index) = FILTERS.iter().position(|rect| contains(*rect, at)) {
            pair(BANDS[index])
        } else if contains(SCAN, at) {
            pair("scan_tip")
        } else if contains([GAUGE[0], GAUGE[1], GAUGE[2], 16.0], at) {
            pair("energy")
        } else if contains(WEATHER, at) {
            pair("weather")
        } else {
            Vec::new()
        }
    }
}

pub fn register(r: &mut dyn Registrar) {
    let _ = END_ROD.set(r.particle_key("minecraft:end_rod"));
    container(r, NAME, 5, ui_layout::MACHINE5, &[0], &[0], &[0], &[0], &[0]);
    declare(r, Box::new(Telescope));
}

#[cfg(test)]
mod ui2_telescope_rules {
    use super::*;

    #[test]
    fn the_five_buttons_keep_the_java_ids() {
        assert_eq!(button_at([140.0, 25.0]), Some(0));
        assert_eq!(button_at([140.0, 40.0]), Some(1));
        assert_eq!(button_at([170.0, 40.0]), Some(2));
        assert_eq!(button_at([200.0, 40.0]), Some(3));
        assert_eq!(button_at([140.0, 55.0]), Some(4));
        assert_eq!(button_at([50.0, 50.0]), None);
    }
}
