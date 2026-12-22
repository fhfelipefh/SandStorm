use crate::gap_terraformer::tier;
use crate::ui2_canvas::{CYAN, Canvas, LINE, MUTED, compact, panel_screen, tr, trf};
use crate::ui2_views::View;
use crate::ui_layout::{contains, join};
use mod_api::{ClientHost, Screen};

const SLOTS: [[f32; 2]; 7] =
    [[24.0, 25.0], [24.0, 53.0], [48.0, 25.0], [68.0, 25.0], [88.0, 25.0], [48.0, 53.0], [68.0, 53.0]];
const ENERGY: [f32; 4] = [10.0, 16.0, 156.0, 5.0];
const WATER: [f32; 4] = [10.0, 25.0, 10.0, 44.0];
const LIGHTNING: [f32; 4] = [106.0, 25.0, 62.0, 20.0];
const TIER: [f32; 4] = [106.0, 49.0, 62.0, 20.0];

struct State {
    energy: i64,
    water: i64,
    tier: i32,
    active: bool,
    lightning: bool,
    dissipating: bool,
}

fn state(data: &[i32]) -> State {
    let value = |index: usize| data.get(index).copied().unwrap_or(0);
    State {
        energy: join(data, 0),
        water: join(data, 2),
        tier: value(4),
        active: value(5) != 0,
        lightning: value(6) != 0,
        dissipating: value(7) != 0,
    }
}

pub struct TerraformerView;

impl View for TerraformerView {
    fn screen(&self) -> Screen {
        let mut slots: Vec<Option<[f32; 2]>> = SLOTS.map(Some).to_vec();
        slots.resize(9, None);
        panel_screen(176.0, 166.0, Some([8.0, 84.0]), slots)
    }

    fn draw(&self, host: &dyn ClientHost, canvas: &mut Canvas<'_>, data: &[i32]) {
        let state = state(data);
        let current = tier(state.tier);
        canvas.chassis(176.0, 166.0);
        canvas.fit(&tr(host, "block.sandstorm.atmospheric_terraformer"), [10.0, 5.0], 95.0, CYAN);
        canvas.fit(&tr(host, "container.inventory"), [8.0, 74.0], 160.0, MUTED);
        canvas.bar(ENERGY, state.energy, i64::from(current.capacity), CYAN);
        canvas.column(WATER, state.water, i64::from(current.water), 0xFF02_84C7);
        for at in SLOTS {
            canvas.slot(at, LINE);
        }
        canvas.inventory([8.0, 84.0]);
        let (key, color) = if state.active {
            ("gui.sandstorm.terraformer.status_active", 0xFF22_C55E)
        } else if state.dissipating {
            ("gui.sandstorm.terraformer.status_dissipating", 0xFFEA_B308)
        } else {
            ("gui.sandstorm.terraformer.status_waiting", 0xFF94_A3B8)
        };
        canvas.fit(&tr(host, key), [108.0, 5.0], 58.0, color);
        let (key, border, back, text) = if state.lightning {
            ("gui.sandstorm.terraformer.lightning_on", CYAN, 0xFF15_5E75, 0xFFE0_F2FE)
        } else {
            ("gui.sandstorm.terraformer.lightning_off", 0xFF47_5569, LINE, 0xFF94_A3B8)
        };
        canvas.button(LIGHTNING, &tr(host, key), border, back, text);
        let label = trf(host, "gui.sandstorm.terraformer.tier", &[current.tier.to_string()]);
        canvas.button(TIER, &label, 0xFFF5_9E0B, LINE, 0xFFFD_E68A);
    }

    fn click(&self, _: &[i32], at: [f32; 2]) -> Option<i32> {
        if contains(LIGHTNING, at) { Some(0) } else { contains(TIER, at).then_some(1) }
    }

    fn tooltip(&self, host: &dyn ClientHost, data: &[i32], at: [f32; 2]) -> Vec<String> {
        let state = state(data);
        let current = tier(state.tier);
        let key = |name: &str| tr(host, &format!("gui.sandstorm.terraformer.{name}"));
        if contains(ENERGY, at) {
            let args = [compact(state.energy), compact(i64::from(current.capacity))];
            vec![trf(host, "gui.sandstorm.terraformer.energy", &args)]
        } else if contains(WATER, at) {
            let args = [state.water.to_string(), current.water.to_string()];
            vec![key("water_title"), trf(host, "gui.sandstorm.terraformer.water_amount", &args)]
        } else if contains(LIGHTNING, at) {
            let detail = if state.lightning { "lightning_desc_enabled" } else { "lightning_desc_disabled" };
            vec![key("lightning_title"), key(detail), key("click_toggle")]
        } else if contains(TIER, at) {
            let args = [current.radius.to_string()];
            vec![key("range_title"), trf(host, "gui.sandstorm.terraformer.range_desc", &args), key("tier_click")]
        } else {
            Vec::new()
        }
    }
}

#[cfg(test)]
mod ui2_terraformer_rules {
    use super::*;

    #[test]
    fn both_buttons_answer_with_the_server_ids_and_slots_match_the_menu() {
        assert_eq!(TerraformerView.click(&[], [107.0, 26.0]), Some(0));
        assert_eq!(TerraformerView.click(&[], [107.0, 50.0]), Some(1));
        assert_eq!(TerraformerView.click(&[], [5.0, 5.0]), None);
        assert_eq!(TerraformerView.screen().slots.len(), 9);
    }
}
