use crate::gap_defense::{SHIELD_MAX_ENERGY, SHIELD_UPKEEP};
use crate::gap_zones::SHIELD_RADIUS;
use crate::ui2_canvas::{CYAN, Canvas, LINE, MUTED, compact, panel_screen, tr, trf};
use crate::ui2_views::View;
use crate::ui_layout::{contains, join};
use mod_api::{ClientHost, Screen};

const ENERGY: [f32; 4] = [8.0, 15.0, 160.0, 4.0];
const TOGGLE: [f32; 4] = [62.0, 58.0, 76.0, 14.0];
const RADAR: [f32; 4] = [14.0, 24.0, 40.0, 40.0];
const BATTERY: [f32; 2] = [148.0, 40.0];

struct State {
    energy: i64,
    active: bool,
    deflections: i64,
    enabled: bool,
    wireless: bool,
}

fn state(data: &[i32]) -> State {
    let value = |index: usize| data.get(index).copied().unwrap_or(0);
    State {
        energy: join(data, 0),
        active: value(2) != 0,
        deflections: join(data, 3),
        enabled: value(5) != 0,
        wireless: value(6) != 0,
    }
}

pub struct ShieldView;

impl View for ShieldView {
    fn screen(&self) -> Screen {
        panel_screen(176.0, 166.0, Some([8.0, 84.0]), vec![Some(BATTERY), None, None, None, None])
    }

    fn draw(&self, host: &dyn ClientHost, canvas: &mut Canvas<'_>, data: &[i32]) {
        let state = state(data);
        let radius = [SHIELD_RADIUS.to_string()];
        canvas.chassis(176.0, 166.0);
        canvas.fit(&tr(host, "block.sandstorm.kinetic_shield_generator"), [10.0, 5.0], 156.0, CYAN);
        canvas.fit(&tr(host, "container.inventory"), [8.0, 74.0], 160.0, MUTED);
        canvas.bar(ENERGY, state.energy, i64::from(SHIELD_MAX_ENERGY), CYAN);
        canvas.slot(BATTERY, LINE);
        canvas.inventory([8.0, 84.0]);
        canvas.fill(RADAR, 0xFF05_0D18);
        canvas.outline(RADAR, LINE);
        let ring = if state.active { CYAN } else { 0xFF33_4155 };
        canvas.fill([16.0, 44.0, 36.0, 1.0], ring);
        canvas.fill([34.0, 26.0, 1.0, 36.0], ring);
        canvas.fill([33.0, 43.0, 3.0, 3.0], CYAN);
        let (status, color) = if !state.enabled {
            (tr(host, "gui.sandstorm.hz.shield.off"), 0xFFF5_9E0B)
        } else if state.energy < i64::from(SHIELD_UPKEEP) {
            (tr(host, "gui.sandstorm.hz.shield.no_energy"), 0xFFEF_4444)
        } else {
            (trf(host, "gui.sandstorm.hz.shield.active", &radius), 0xFF00_E676)
        };
        canvas.fit(&status, [62.0, 24.0], 76.0, color);
        let count = trf(host, "gui.sandstorm.hz.shield.deflections", &[state.deflections.to_string()]);
        canvas.fit(&count, [62.0, 35.0], 76.0, 0xFF94_A3B8);
        canvas.fit(&trf(host, "gui.sandstorm.hz.shield.barrier", &radius), [62.0, 46.0], 76.0, 0xFF38_BDF8);
        canvas.fit(&tr(host, "gui.sandstorm.hz.shield.battery"), [142.0, 26.0], 26.0, 0xFF64_748B);
        let (key, border, back) = if state.enabled {
            ("gui.sandstorm.hz.shield.disable", 0xFFEF_4444, 0xAA3B_0D0D)
        } else {
            ("gui.sandstorm.hz.shield.enable", 0xFF02_84C7, 0xAA08_1F30)
        };
        canvas.button(TOGGLE, &tr(host, key), border, back, 0xFFE2_E8F0);
    }

    fn click(&self, _: &[i32], at: [f32; 2]) -> Option<i32> {
        contains(TOGGLE, at).then_some(0)
    }

    fn tooltip(&self, host: &dyn ClientHost, data: &[i32], at: [f32; 2]) -> Vec<String> {
        let state = state(data);
        let key = |name: &str| tr(host, &format!("gui.sandstorm.kinetic_shield.{name}"));
        if contains(ENERGY, at) {
            let link = if state.wireless { "wpt_active_bracket" } else { "wpt_none_bracket" };
            let args = [compact(state.energy), compact(i64::from(SHIELD_MAX_ENERGY))];
            let line = trf(host, "gui.sandstorm.kinetic_shield.energy", &args);
            vec![line + &tr(host, &format!("gui.sandstorm.machine.{link}"))]
        } else if contains(RADAR, at) {
            ["desc1", "desc2", "desc3", "desc4"].map(key).to_vec()
        } else if contains([BATTERY[0] - 1.0, BATTERY[1] - 1.0, 18.0, 18.0], at) {
            vec![key("battery_slot")]
        } else {
            Vec::new()
        }
    }
}
