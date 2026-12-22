use crate::sys_clone::{NUTRIENT_SLOT, POD_SLOTS};
use crate::ui2_canvas::{CYAN, Canvas, LINE, MUTED, compact, panel_screen, tr, trf};
use crate::ui2_views::View;
use crate::ui_layout::{contains, join};
use mod_api::{ClientHost, Screen};

const PANEL: [f32; 4] = [0.0, 0.0, 216.0, 220.0];
const BUTTON: [f32; 4] = [58.0, 68.0, 84.0, 22.0];
const ENERGY: [f32; 4] = [168.0, 21.0, 38.0, 12.0];
const NUTRIENTS: [f32; 4] = [168.0, 41.0, 38.0, 12.0];
const ENERGY_TIP: [f32; 4] = [152.0, 19.0, 56.0, 16.0];
const NUTRIENT_TIP: [f32; 4] = [152.0, 39.0, 56.0, 16.0];
const FEEDER: [f32; 2] = [176.0, 62.0];
const SUPPLIES: [f32; 4] = [25.0, 100.0, 166.0, 20.0];
const GEAR: [[f32; 2]; 5] = [[12.0, 80.0], [12.0, 60.0], [12.0, 40.0], [12.0, 20.0], [32.0, 50.0]];
const GHOSTS: [&[[f32; 4]]; 5] = [
    &[[4.0, 4.0, 3.0, 6.0], [9.0, 4.0, 3.0, 6.0], [3.0, 10.0, 4.0, 2.0], [9.0, 10.0, 4.0, 2.0]],
    &[[4.0, 3.0, 8.0, 3.0], [4.0, 6.0, 3.0, 7.0], [9.0, 6.0, 3.0, 7.0]],
    &[[3.0, 3.0, 10.0, 3.0], [4.0, 6.0, 8.0, 6.0], [5.0, 12.0, 6.0, 1.0]],
    &[[4.0, 3.0, 8.0, 2.0], [3.0, 5.0, 10.0, 6.0], [5.0, 11.0, 6.0, 2.0]],
    &[[4.0, 3.0, 8.0, 2.0], [3.0, 5.0, 10.0, 5.0], [5.0, 10.0, 6.0, 2.0], [7.0, 12.0, 2.0, 1.0]],
];

fn slot_at(index: usize) -> Option<[f32; 2]> {
    match index {
        0..9 => Some([27.0 + index as f32 * 18.0, 102.0]),
        36..NUTRIENT_SLOT => Some(GEAR[index - 36]),
        NUTRIENT_SLOT => Some(FEEDER),
        _ => None,
    }
}

fn value(data: &[i32], index: usize) -> i32 {
    data.get(index).copied().unwrap_or(0)
}

fn vial(canvas: &mut Canvas<'_>, [x, y]: [f32; 2]) {
    let green = 0xFF00_E676;
    canvas.fill([x + 2.0, y, 4.0, 1.0], green);
    canvas.fill([x + 3.0, y + 1.0, 2.0, 3.0], green);
    canvas.fill([x + 2.0, y + 4.0, 4.0, 1.0], green);
    canvas.fill([x + 1.0, y + 5.0, 6.0, 4.0], green);
    canvas.fill([x + 2.0, y + 7.0, 2.0, 1.0], 0xFFFF_FFFF);
    canvas.fill([x + 2.0, y + 9.0, 4.0, 1.0], green);
}

fn lightning(canvas: &mut Canvas<'_>, [x, y]: [f32; 2]) {
    let white = 0xFFFF_FFFF;
    canvas.fill([x + 4.0, y, 2.0, 2.0], white);
    canvas.fill([x + 3.0, y + 2.0, 2.0, 2.0], CYAN);
    canvas.fill([x + 2.0, y + 4.0, 2.0, 1.0], CYAN);
    canvas.fill([x + 1.0, y + 5.0, 6.0, 1.0], white);
    canvas.fill([x + 3.0, y + 6.0, 2.0, 2.0], CYAN);
    canvas.fill([x + 2.0, y + 8.0, 2.0, 2.0], CYAN);
    canvas.fill([x + 1.0, y + 10.0, 1.0, 2.0], white);
}

fn monitor(canvas: &mut Canvas<'_>, clone: bool, state: &str) {
    canvas.fill([54.0, 19.0, 92.0, 77.0], 0xEE08_0D14);
    canvas.outline([53.0, 18.0, 94.0, 79.0], LINE);
    canvas.fill([58.0, 23.0, 84.0, 22.0], 0xF003_120A);
    canvas.outline([57.0, 22.0, 86.0, 24.0], 0x8800_E676);
    canvas.fill([58.0, 30.0, 84.0, 1.0], 0x3000_E676);
    canvas.fill([58.0, 37.0, 84.0, 1.0], 0x3000_E676);
    for step in 0..84 {
        let phase = step % if clone { 24 } else { 32 };
        let offset = match (clone, phase) {
            (true, 6 | 15) => -2.0,
            (true, 8) => 2.0,
            (true, 10) => -8.0,
            (true, 12) => 5.0,
            (false, 16) => -2.0,
            (false, 18) => 2.0,
            _ => 0.0,
        };
        let color = if clone { 0xFF00_FF88 } else { 0xFF00_B0FF };
        canvas.fill([58.0 + step as f32, 34.0 + offset, 1.0, 1.0], color);
    }
    let led = if clone { 0xFF00_E676 } else { 0xFFFF_B300 };
    canvas.fill([62.0, 53.0, 4.0, 4.0], led);
    canvas.fill([63.0, 54.0, 2.0, 2.0], 0xFFFF_FFFF);
    canvas.text(state, [70.0, 51.0], led);
}

fn meter(canvas: &mut Canvas<'_>, rect: [f32; 4], filled: (i64, i64), color: u32, label: &str) {
    canvas.bar(rect, filled.0, filled.1, color);
    canvas.centered(label, [rect[0] + rect[2] / 2.0, rect[1] + 2.0], rect[2], 0xFFFF_FFFF);
}

pub struct SleeperView;

impl View for SleeperView {
    fn screen(&self) -> Screen {
        panel_screen(216.0, 220.0, Some([27.0, 136.0]), (0..POD_SLOTS).map(slot_at).collect())
    }

    fn draw(&self, host: &dyn ClientHost, canvas: &mut Canvas<'_>, data: &[i32]) {
        let (energy, max) = (join(data, 0), join(data, 2));
        let (nutrients, clone, fed) = (value(data, 4), value(data, 5) == 1, value(data, 7) == 1);
        canvas.fill(PANEL, 0xFA0A_0E17);
        canvas.outline(PANEL, CYAN);
        canvas.fill([4.0, 4.0, 208.0, 12.0], 0xDD10_1824);
        canvas.fill([4.0, 16.0, 208.0, 1.0], 0x8800_E5FF);
        for at in (0..NUTRIENT_SLOT).filter_map(slot_at) {
            canvas.slot(at, LINE);
        }
        canvas.slot(FEEDER, 0xFF00_E676);
        for (at, shapes) in GEAR.iter().zip(GHOSTS) {
            for [x, y, width, height] in shapes {
                canvas.fill([at[0] + x, at[1] + y, *width, *height], 0x4400_E5FF);
            }
        }
        if !fed {
            vial(canvas, [180.0, 65.0]);
        }
        canvas.inventory([27.0, 136.0]);
        canvas.fill([25.0, 99.0, 166.0, 1.0], 0x4400_E5FF);
        canvas.fit(&tr(host, "container.sandstorm.quantum_sleeper_pod"), [8.0, 5.0], 200.0, CYAN);
        canvas.fit(&tr(host, "container.inventory"), [27.0, 124.0], 162.0, MUTED);
        let ready = clone;
        let state = if ready { "clone_ready" } else { "available" };
        monitor(canvas, ready, &tr(host, &format!("gui.sandstorm.hz.sleeper.{state}")));
        let (key, border, back) = if clone {
            ("gui.sandstorm.quantum_sleeper.ego_cast", CYAN, 0xDD00_4D40)
        } else {
            ("gui.sandstorm.quantum_sleeper.synthesize", 0xFF00_E676, 0xDD1B_5E20)
        };
        canvas.button(BUTTON, &tr(host, key), border, back, 0xFFFF_FFFF);
        lightning(canvas, [154.0, 21.0]);
        meter(canvas, ENERGY, (energy, max), CYAN, &format!("{}J", compact(energy)));
        vial(canvas, [154.0, 41.0]);
        meter(canvas, NUTRIENTS, (i64::from(nutrients), 100), 0xFF00_E676, &format!("{nutrients}%"));
    }

    fn click(&self, data: &[i32], at: [f32; 2]) -> Option<i32> {
        contains(BUTTON, at).then_some(i32::from(value(data, 5) == 1))
    }

    fn tooltip(&self, host: &dyn ClientHost, data: &[i32], at: [f32; 2]) -> Vec<String> {
        let key = |name: &str| format!("gui.sandstorm.quantum_sleeper.{name}");
        let feeder = [FEEDER[0], FEEDER[1], 16.0, 16.0];
        if contains(BUTTON, at) {
            if value(data, 5) == 1 {
                let pods = [value(data, 6).to_string()];
                vec![tr(host, &key("transfer_title")), trf(host, &key("transfer_desc"), &pods)]
            } else {
                vec![tr(host, &key("synthesize_title")), tr(host, &key("synthesize_desc"))]
            }
        } else if contains(ENERGY_TIP, at) {
            vec![trf(host, &key("energy"), &[compact(join(data, 0)), compact(join(data, 2))])]
        } else if contains(NUTRIENT_TIP, at) || (contains(feeder, at) && value(data, 7) != 1) {
            vec![
                trf(host, &key("nutrients_title"), &[value(data, 4).to_string()]),
                tr(host, &key("nutrients_desc1")),
                tr(host, &key("nutrients_desc2")),
            ]
        } else if contains(SUPPLIES, at) {
            vec![tr(host, "gui.sandstorm.hz.sleeper.supplies")]
        } else {
            Vec::new()
        }
    }
}
