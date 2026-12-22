use crate::radar::AnomalyTarget;
use crate::sys_util as util;
use crate::ui2_canvas::{CYAN, Canvas, fill_template, panel_screen, tr};
use crate::ui_layout::contains;
use mod_api::{
    ClientHost, MenuButtonClickEvent, MenuPart, MenuReplace, MenuScreenClickEvent, MenuScreenDrawEvent, MenuScreenEvent,
    MenuScreenTooltipEvent, Registrar, Screen, ServerHost,
};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

pub const MENU: &str = "sandstorm:ui2_radar";
const SIZE: [f32; 2] = [320.0, 220.0];
const CENTER: [f32; 2] = [209.0, 110.0];
const RADIUS: f32 = 84.0;
const SCAN: f64 = 96.0;
const CLOSE: [f32; 4] = [8.0, 198.0, 84.0, 14.0];
const FILTERS: [(&str, &str, u32); 5] = [
    ("", "btn_all", 0xFFFF_FFFF),
    ("buried_ruins", "btn_ruins", 0xFFFF_B300),
    ("outpost_terminal", "btn_data", 0xFF00_E5FF),
    ("fuel_silo", "btn_fuel", 0xFFFF_6D00),
    ("seismic_vault", "btn_vault", 0xFFE0_40FB),
];

static FILTER: AtomicUsize = AtomicUsize::new(0);

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sweep {
    pub at: [i32; 3],
    pub yaw: f32,
    pub noisy: bool,
    pub pings: Vec<([i32; 3], String)>,
}

pub fn encode(sweep: &Sweep) -> Vec<u8> {
    let [x, y, z] = sweep.at;
    let mut text = format!("{x}\t{y}\t{z}\t{}\t{}", sweep.yaw, u8::from(sweep.noisy));
    for ([x, y, z], kind) in &sweep.pings {
        text.push_str(&format!("\n{x}\t{y}\t{z}\t{kind}"));
    }
    text.into_bytes()
}

pub fn decode(bytes: &[u8]) -> Option<Sweep> {
    let mut lines = std::str::from_utf8(bytes).ok()?.split('\n');
    let head: Vec<&str> = lines.next()?.split('\t').collect();
    let [x, y, z, yaw, noisy] = head.as_slice() else { return None };
    let pings = lines
        .filter_map(|line| {
            let mut parts = line.split('\t');
            let at = [parts.next()?.parse().ok()?, parts.next()?.parse().ok()?, parts.next()?.parse().ok()?];
            Some((at, parts.next()?.to_owned()))
        })
        .collect();
    Some(Sweep {
        at: [x.parse().ok()?, y.parse().ok()?, z.parse().ok()?],
        yaw: yaw.parse().ok()?,
        noisy: *noisy == "1",
        pings,
    })
}

fn color_of(kind: &str) -> u32 {
    FILTERS.iter().skip(1).find(|entry| entry.0 == kind).map_or(0xFFFF_FFFF, |entry| entry.2)
}

fn filter_row(index: usize) -> [f32; 4] {
    [8.0, 30.0 + index as f32 * 20.0, 84.0, 16.0]
}

fn shown(filter: usize, kind: &str) -> bool {
    FILTERS.get(filter).is_none_or(|entry| entry.0.is_empty() || entry.0 == kind)
}

pub fn blip(sweep: &Sweep, at: [i32; 3]) -> Option<([f32; 2], i32)> {
    let dx = f64::from(at[0] - sweep.at[0]);
    let dz = f64::from(at[2] - sweep.at[2]);
    let distance = (dx * dx + dz * dz).sqrt();
    (distance <= SCAN).then(|| {
        let scale = f64::from(RADIUS) / SCAN;
        ([CENTER[0] + (dx * scale) as f32, CENTER[1] + (dz * scale) as f32], distance as i32)
    })
}

fn millis() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |time| time.as_millis() as u64)
}

fn current(host: &dyn ClientHost) -> Option<Sweep> {
    host.screen_extra_data().and_then(|bytes| decode(&bytes))
}

fn draw(host: &dyn ClientHost, canvas: &mut Canvas<'_>, sweep: &Sweep) {
    let key = |name: &str| tr(host, &format!("gui.sandstorm.radar.{name}"));
    let filter = FILTER.load(Ordering::Relaxed);
    canvas.chassis(SIZE[0], SIZE[1]);
    canvas.fit(&key("title"), [12.0, 10.0], 84.0, CYAN);
    canvas.fill([8.0, 24.0, 90.0, 1.0], 0x4400_E5FF);
    canvas.fill([98.0, 8.0, 1.0, SIZE[1] - 16.0], 0x3300_E5FF);
    for (index, (_, name, color)) in FILTERS.iter().enumerate() {
        let rect = filter_row(index);
        let selected = index == filter;
        canvas.fill(rect, if selected { 0xFF00_5B66 } else { 0x4414_1E28 });
        canvas.outline(rect, if selected { CYAN } else { 0x4426_3238 });
        canvas.fill([13.0, rect[1] + 5.0, 6.0, 6.0], *color);
        canvas.fit(&key(name), [24.0, rect[1] + 4.0], 64.0, if selected { 0xFFFF_FFFF } else { 0xFFB0_BEC5 });
    }
    let count = sweep.pings.iter().filter(|(_, kind)| shown(filter, kind)).count();
    let detected = fill_template(&tr(host, "gui.sandstorm.hz.radar.detected"), &[count.to_string()]);
    canvas.fit(&detected, [12.0, 140.0], 84.0, 0xFFB0_BEC5);
    canvas.fit(&key("range"), [12.0, 152.0], 84.0, 0xFF81_C784);
    canvas.fit(&format!("Y: {}", sweep.at[1]), [12.0, 164.0], 84.0, 0xFFFF_D54F);
    canvas.button(CLOSE, &key("close"), 0xFF78_909C, 0x4437_474F, 0xFFEC_EFF1);
    let [cx, cy] = CENTER;
    for radius in [21.0_f32, 42.0, 63.0, RADIUS] {
        for degrees in (0..360).step_by(10) {
            let angle = (degrees as f32).to_radians();
            canvas.fill([cx + (angle.cos() * radius).trunc(), cy + (angle.sin() * radius).trunc(), 1.0, 1.0], 0x4400_E5FF);
        }
    }
    canvas.fill([cx - RADIUS, cy, RADIUS * 2.0, 1.0], 0x3300_E5FF);
    canvas.fill([cx, cy - RADIUS, 1.0, RADIUS * 2.0], 0x3300_E5FF);
    canvas.text("N", [cx - 3.0, cy - RADIUS - 10.0], CYAN);
    canvas.text("S", [cx - 3.0, cy + RADIUS + 3.0], CYAN);
    canvas.text("W", [cx - RADIUS - 10.0, cy - 4.0], CYAN);
    canvas.text("E", [cx + RADIUS + 4.0, cy - 4.0], CYAN);
    let time = millis();
    let angle = (time % 3000) as f32 / 3000.0 * std::f32::consts::TAU;
    for step in (0..RADIUS as i32).step_by(2) {
        let reach = step as f32;
        canvas.fill([cx + (angle.cos() * reach).trunc(), cy + (angle.sin() * reach).trunc(), 1.0, 1.0], 0x6600_E5FF);
    }
    for (at, kind) in sweep.pings.iter().filter(|(_, kind)| shown(filter, kind)) {
        let Some(([mut x, mut y], _)) = blip(sweep, *at) else { continue };
        if sweep.noisy {
            let phase = (time % 628_318) as f32 / 100.0;
            x += (phase + at[0] as f32).sin() * 3.0;
            y += (phase + at[2] as f32).cos() * 3.0;
        }
        canvas.fill([x - 2.0, y - 2.0, 5.0, 5.0], color_of(kind));
        canvas.fill([x - 1.0, y - 1.0, 3.0, 3.0], 0xFFFF_FFFF);
    }
    canvas.fill([cx - 2.0, cy - 2.0, 5.0, 5.0], 0xFF00_E676);
    let heading = (sweep.yaw + 90.0).to_radians();
    canvas.fill([cx + heading.cos() * 7.0 - 1.0, cy + heading.sin() * 7.0 - 1.0, 3.0, 3.0], 0xFF76_FF03);
    if sweep.noisy {
        canvas.fit(&key("ion_interference"), [cx - 72.0, cy - RADIUS + 4.0], 144.0, 0xFFFF_5252);
        let span = (RADIUS * 2.0) as u64;
        for index in 1..=8 {
            let x = cx - RADIUS + (time.wrapping_mul(index * 37) % span) as f32;
            let y = cy - RADIUS + (time.wrapping_mul(index * 67) % span) as f32;
            canvas.fill([x, y, 6.0, 1.0], 0x88FF_1744);
        }
    }
}

struct RadarPart;

#[mod_api::horizon_part]
impl MenuPart for RadarPart {
    fn menu_screen(&self, _: &dyn ClientHost, _: &mut MenuScreenEvent<'_>) -> Option<Screen> {
        Some(panel_screen(SIZE[0], SIZE[1], None, vec![None]))
    }

    fn menu_screen_draw(&self, host: &dyn ClientHost, event: &mut MenuScreenDrawEvent<'_>) {
        if let Some(sweep) = current(host) {
            let mut canvas = Canvas { origin: event.origin, draw: &mut *event.draw };
            draw(host, &mut canvas, &sweep);
        }
    }

    fn menu_screen_click(&self, _: &dyn ClientHost, event: &mut MenuScreenClickEvent<'_>) -> Option<i32> {
        if let Some(index) = (0..FILTERS.len()).find(|index| contains(filter_row(*index), event.at)) {
            FILTER.store(index, Ordering::Relaxed);
        }
        contains(CLOSE, event.at).then_some(0)
    }

    fn menu_screen_tooltip(&self, host: &dyn ClientHost, event: &mut MenuScreenTooltipEvent<'_>) {
        let Some(sweep) = current(host) else { return };
        let filter = FILTER.load(Ordering::Relaxed);
        let hovered = sweep.pings.iter().filter(|(_, kind)| shown(filter, kind)).find_map(|(at, kind)| {
            let (point, distance) = blip(&sweep, *at)?;
            let near = (event.at[0] - point[0]).abs() <= 4.0 && (event.at[1] - point[1]).abs() <= 4.0;
            near.then_some((*at, kind, distance))
        });
        if let Some(([x, y, z], kind, distance)) = hovered {
            let name = if FILTERS.iter().any(|entry| entry.0 == kind) { kind.as_str() } else { "unknown" };
            event.lines.push(tr(host, &format!("gui.sandstorm.radar.ping_{name}")));
            let where_to = [distance.to_string(), y.to_string()];
            event.lines.push(fill_template(&tr(host, "gui.sandstorm.hz.radar.distance"), &where_to));
            event.lines.push(format!("§7Pos: §e[{x}, {y}, {z}]"));
        }
    }

    fn menu_button_click(&self, host: &mut dyn ServerHost, event: &mut MenuButtonClickEvent<'_>) {
        if let Some(player) = host.player(event.context.player)
            && let Some(menu) = player.container_menu(host)
        {
            menu.close_container(host);
        }
    }
}

pub fn open(host: &mut dyn ServerHost, player: u128, at: [i32; 3], noisy: bool, found: &[AnomalyTarget]) {
    let Some(key) = host.menu_keys().into_iter().find(|key| key.id(host) == MENU) else { return };
    let Some(handle) = host.player(player) else { return };
    let yaw = handle.entity().rotation(host).map_or(0.0, |rotation| rotation[0]);
    let pings = found.iter().map(|ping| ([ping.x, ping.y, ping.z], ping.anomaly_type.clone())).collect();
    let data = encode(&Sweep { at, yaw, noisy, pings });
    let title = util::key("gui.sandstorm.radar.title");
    let _ = handle.open_mod_menu(host, key, title, data, None, MenuReplace::CloseFirst);
}

pub fn register(r: &mut dyn Registrar) {
    r.menu_part(MENU, RadarPart);
}

#[cfg(test)]
mod ui2_radar_rules {
    use super::*;

    #[test]
    fn sweeps_round_trip_and_only_near_pings_are_plotted() {
        let sweep = Sweep { at: [0, 64, 0], yaw: 90.0, noisy: true, pings: vec![([96, 10, 0], "fuel_silo".to_owned())] };
        assert_eq!(decode(&encode(&sweep)), Some(sweep.clone()));
        assert_eq!(blip(&sweep, [96, 10, 0]), Some(([CENTER[0] + RADIUS, CENTER[1]], 96)));
        assert_eq!(blip(&sweep, [97, 10, 0]), None);
        assert_eq!(decode(b"x"), None);
    }
}
