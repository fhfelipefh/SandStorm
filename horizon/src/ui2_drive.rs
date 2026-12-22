use crate::sys_storage::DRIVE_SLOTS;
use crate::ui2_canvas::{CYAN, Canvas, panel_screen, tr, trf};
use crate::ui2_views::View;
use crate::ui_layout::join;
use mod_api::{ClientHost, Screen};

const SLOT_FRAME: u32 = 0xFF18_232C;

fn slot_at(index: usize) -> [f32; 2] {
    [53.0 + (index % 4) as f32 * 18.0, 20.0 + (index / 4) as f32 * 18.0]
}

fn grouped(value: i64) -> String {
    let digits = value.max(0).to_string();
    let mut out = String::new();
    for (index, digit) in digits.chars().enumerate() {
        if index > 0 && (digits.len() - index) % 3 == 0 {
            out.push(',');
        }
        out.push(digit);
    }
    out
}

pub struct DriveView;

impl View for DriveView {
    fn screen(&self) -> Screen {
        let slots = (0..DRIVE_SLOTS).map(|index| Some(slot_at(index))).collect();
        panel_screen(176.0, 166.0, Some([8.0, 84.0]), slots)
    }

    fn draw(&self, host: &dyn ClientHost, canvas: &mut Canvas<'_>, data: &[i32]) {
        canvas.fill([0.0, 0.0, 176.0, 166.0], 0xFF0E_141B);
        canvas.fill([1.0, 1.0, 174.0, 13.0], 0xFF15_222E);
        canvas.fill([1.0, 14.0, 174.0, 1.0], CYAN);
        for index in 0..DRIVE_SLOTS {
            let [x, y] = slot_at(index);
            canvas.slot([x, y], SLOT_FRAME);
            let Some(&percent) = data.get(index).filter(|percent| **percent >= 0) else { continue };
            let color = match percent {
                100.. => 0xFFFF_1744,
                80.. => 0xFFFF_B300,
                _ => CYAN,
            };
            let height = (percent.min(100) * 14 / 100) as f32;
            canvas.fill([x + 14.0, y + 15.0 - height, 2.0, height], color);
        }
        for row in 0..4 {
            let y = if row == 3 { 142.0 } else { 84.0 + row as f32 * 18.0 };
            for column in 0..9 {
                canvas.slot([8.0 + column as f32 * 18.0, y], SLOT_FRAME);
            }
        }
        let stored = grouped(join(data, DRIVE_SLOTS));
        let capacity = grouped(join(data, DRIVE_SLOTS + 2));
        let total = trf(host, "gui.sandstorm.hz.drive.total", &[stored, capacity]);
        canvas.centered(&total, [88.0, 60.0], 160.0, CYAN);
        canvas.fit(&tr(host, "container.sandstorm.quantum_disk_drive"), [8.0, 4.0], 160.0, CYAN);
        canvas.fit(&tr(host, "container.inventory"), [8.0, 72.0], 160.0, 0xFF90_A4AE);
    }

    fn click(&self, _: &[i32], _: [f32; 2]) -> Option<i32> {
        None
    }

    fn tooltip(&self, _: &dyn ClientHost, _: &[i32], _: [f32; 2]) -> Vec<String> {
        Vec::new()
    }
}

#[cfg(test)]
mod ui2_drive_rules {
    use super::*;

    #[test]
    fn totals_group_thousands_and_slots_stay_in_two_rows_of_four() {
        assert_eq!(grouped(0), "0");
        assert_eq!(grouped(256_000), "256,000");
        assert_eq!(slot_at(7), [107.0, 38.0]);
        assert_eq!(crate::sys_storage::drive_data(&[None, Some((500, 1_000))])[..2], [-1, 50]);
    }
}
