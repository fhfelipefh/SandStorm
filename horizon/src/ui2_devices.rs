use crate::gap2_devices::{SHIELD_CAPACITY, SPIRE_CAPACITY};
use crate::ui2_canvas::{CYAN, Canvas, LINE, MUTED, compact, panel_screen, tr, trf};
use crate::ui2_views::View;
use crate::ui_layout::{contains, join};
use mod_api::{ClientHost, Screen};

const PANEL: [f32; 4] = [0.0, 0.0, 176.0, 166.0];
const CHILLER_ENERGY: [f32; 4] = [10.0, 17.0, 156.0, 5.0];
const SHIELD_ENERGY: [f32; 4] = [8.0, 16.0, 160.0, 6.0];
const TOGGLE: [f32; 4] = [16.0, 44.0, 60.0, 14.0];
const RADIUS: [f32; 4] = [82.0, 44.0, 60.0, 14.0];
const TOROID: [f32; 2] = [152.0, 40.0];
const SPIRE_ENERGY: [f32; 4] = [8.0, 17.0, 160.0, 6.0];
const RADAR: [f32; 4] = [8.0, 25.0, 56.0, 58.0];
const PROBE: [f32; 2] = [152.0, 46.0];
const ORDERS: [(&str, u32); 4] = [
    ("CONVERGÊNCIA", 0xFF00_E5FF),
    ("EVACUAÇÃO", 0xFFFF_1744),
    ("COORDENAÇÃO", 0xFF00_E676),
    ("PRONTIDÃO", 0xFFFF_B300),
];
const ORDER_TIPS: [[&str; 3]; 4] = [
    ["§bConvergência", "§7Todos os ciborgues livres", "§7convergem ao local."],
    ["§cEvacuação", "§7Força retorno imediato de", "§7todo o enxame às docas."],
    ["§aCoordenação", "§7Otimização equilibrada", "§7de tarefas sem bloqueios."],
    ["§eModo Standby", "§7Pausa imediata de rotinas", "§7e economia de energia WPT."],
];

fn value(data: &[i32], index: usize) -> i32 {
    data.get(index).copied().unwrap_or(0)
}

fn order_button(index: usize) -> [f32; 4] {
    [68.0, 26.0 + index as f32 * 14.0, 78.0, 12.0]
}

pub struct ChillerView;

impl View for ChillerView {
    fn screen(&self) -> Screen {
        panel_screen(176.0, 166.0, Some([8.0, 84.0]), vec![None])
    }

    fn draw(&self, host: &dyn ClientHost, canvas: &mut Canvas<'_>, data: &[i32]) {
        let (energy, max) = (join(data, 0), join(data, 2));
        let active = value(data, 7) == 1;
        canvas.fill(PANEL, 0xFA07_111B);
        canvas.outline(PANEL, 0xFF38_BDF8);
        canvas.bar(CHILLER_ENERGY, energy, max, 0xFF38_BDF8);
        canvas.inventory([8.0, 84.0]);
        canvas.fit(&tr(host, "block.sandstorm.cryogenic_atmospheric_chiller"), [10.0, 5.0], 156.0, 0xFFBA_E6FD);
        canvas.fit(&tr(host, "container.inventory"), [8.0, 74.0], 160.0, MUTED);
        let line = trf(host, "gui.sandstorm.chiller.energy", &[compact(energy), compact(max)]);
        canvas.fit(&line, [10.0, 29.0], 156.0, 0xFFE0_F2FE);
        let line = trf(host, "gui.sandstorm.chiller.consumption", &[compact(join(data, 4))]);
        canvas.fit(&line, [10.0, 40.0], 156.0, 0xFFFD_E68A);
        let line = trf(host, "gui.sandstorm.chiller.range", &[value(data, 6).to_string()]);
        canvas.fit(&line, [10.0, 51.0], 92.0, 0xFFBA_E6FD);
        let (key, color) = if active {
            ("gui.sandstorm.chiller.status_active", 0xFF67_E8F9)
        } else {
            ("gui.sandstorm.chiller.status_standby", 0xFF94_A3B8)
        };
        canvas.fit(&tr(host, key), [104.0, 51.0], 62.0, color);
    }

    fn click(&self, _: &[i32], _: [f32; 2]) -> Option<i32> {
        None
    }

    fn tooltip(&self, _: &dyn ClientHost, _: &[i32], _: [f32; 2]) -> Vec<String> {
        Vec::new()
    }
}

pub struct PlasmaView;

impl View for PlasmaView {
    fn screen(&self) -> Screen {
        panel_screen(176.0, 166.0, Some([8.0, 84.0]), vec![Some(TOROID)])
    }

    fn draw(&self, host: &dyn ClientHost, canvas: &mut Canvas<'_>, data: &[i32]) {
        let key = |name: &str| format!("gui.sandstorm.plasma_shield.{name}");
        let active = value(data, 2) == 1;
        canvas.chassis(176.0, 166.0);
        canvas.bar(SHIELD_ENERGY, join(data, 0), i64::from(SHIELD_CAPACITY), CYAN);
        canvas.slot(TOROID, LINE);
        canvas.inventory([8.0, 84.0]);
        canvas.fit(&tr(host, "block.sandstorm.plasma_shield_generator"), [8.0, 5.0], 160.0, CYAN);
        canvas.fit(&tr(host, "container.inventory"), [8.0, 72.0], 160.0, MUTED);
        let (status, color) = if active { ("status_online", CYAN) } else { ("status_offline", 0xFF64_748B) };
        canvas.fit(&tr(host, &key(status)), [16.0, 26.0], 60.0, color);
        let radius = trf(host, &key("radius"), &[value(data, 3).to_string()]);
        canvas.fit(&radius, [16.0, 35.0], 60.0, 0xFF94_A3B8);
        let threats = trf(host, &key("threats"), &[value(data, 4).to_string()]);
        canvas.fit(&threats, [82.0, 35.0], 60.0, 0xFFFF_B300);
        let toggle = if active { "deactivate" } else { "activate" };
        canvas.button(TOGGLE, &tr(host, &key(toggle)), LINE, 0xFF0F_172A, 0xFFFF_FFFF);
        canvas.button(RADIUS, &tr(host, &key("radius_toggle")), LINE, 0xFF0F_172A, 0xFFFF_FFFF);
    }

    fn click(&self, _: &[i32], at: [f32; 2]) -> Option<i32> {
        if contains(TOGGLE, at) { Some(0) } else { contains(RADIUS, at).then_some(1) }
    }

    fn tooltip(&self, host: &dyn ClientHost, data: &[i32], at: [f32; 2]) -> Vec<String> {
        if !contains(SHIELD_ENERGY, at) {
            return Vec::new();
        }
        let args = [compact(join(data, 0)), compact(i64::from(SHIELD_CAPACITY))];
        vec![trf(host, "gui.sandstorm.plasma_shield.energy", &args)]
    }
}

pub struct SpireView;

impl View for SpireView {
    fn screen(&self) -> Screen {
        panel_screen(176.0, 180.0, Some([8.0, 98.0]), vec![Some(PROBE)])
    }

    fn draw(&self, host: &dyn ClientHost, canvas: &mut Canvas<'_>, data: &[i32]) {
        let (order, count, threat) = (value(data, 2), value(data, 3), value(data, 4) == 1);
        canvas.chassis(176.0, 180.0);
        canvas.fill([4.0, 4.0, 168.0, 11.0], 0xDD0D_1522);
        canvas.fill([4.0, 15.0, 168.0, 1.0], 0x8800_E5FF);
        canvas.bar(SPIRE_ENERGY, join(data, 0), i64::from(SPIRE_CAPACITY), CYAN);
        canvas.slot(PROBE, LINE);
        canvas.inventory([8.0, 98.0]);
        canvas.fit(&tr(host, "block.sandstorm.holo_tactical_spire"), [8.0, 5.0], 160.0, CYAN);
        canvas.fit(&tr(host, "container.inventory"), [8.0, 87.0], 160.0, MUTED);
        canvas.fill(RADAR, 0xFF04_0A10);
        canvas.outline([7.0, 24.0, 58.0, 60.0], LINE);
        canvas.fill([10.0, 54.0, 52.0, 1.0], 0x4400_E5FF);
        canvas.fill([36.0, 27.0, 1.0, 54.0], 0x4400_E5FF);
        canvas.outline([24.0, 42.0, 25.0, 25.0], 0x3300_E5FF);
        canvas.outline([12.0, 30.0, 49.0, 49.0], 0x2200_E5FF);
        canvas.fill([35.0, 53.0, 3.0, 3.0], CYAN);
        for node in 0..count.clamp(0, 8) {
            let angle = node as f32 * 0.785;
            let distance = (14 + (node * 3) % 12) as f32;
            let at = [36.0 + (angle.cos() * distance).trunc(), 54.0 + (angle.sin() * distance).trunc()];
            let color = if node % 2 == 0 { 0xFF00_E676 } else { 0xFFFF_B300 };
            canvas.fill([at[0] - 1.0, at[1] - 1.0, 2.0, 2.0], color);
        }
        canvas.fit(&format!("CIBORGUES: {count}"), [11.0, 27.0], 52.0, 0xFF76_FF03);
        for (index, (name, accent)) in ORDERS.iter().enumerate() {
            let selected = i32::try_from(index) == Ok(order);
            let rect = order_button(index);
            let (border, back, color) = if selected {
                (*accent, 0xDD1E_293B, *accent)
            } else {
                (0xFF37_474F, 0x5508_0C14, 0xFF90_A4AE)
            };
            canvas.fill(rect, back);
            canvas.outline(rect, border);
            let text = if selected { format!("▶ {name}") } else { (*name).to_owned() };
            canvas.fit(&text, [rect[0] + 4.0, rect[1] + 2.0], rect[2] - 8.0, color);
        }
        let (status, color) = if threat {
            ("§c⚠ ALERTA SÍSMICO", 0xFFFF_1744)
        } else {
            ("§a● SÍSMICO: SEGURO", 0xFF76_FF03)
        };
        canvas.fit(status, [68.0, 84.0], 100.0, color);
    }

    fn click(&self, _: &[i32], at: [f32; 2]) -> Option<i32> {
        (0..ORDERS.len()).find(|index| contains(order_button(*index), at)).map(|index| index as i32)
    }

    fn tooltip(&self, _: &dyn ClientHost, data: &[i32], at: [f32; 2]) -> Vec<String> {
        if contains(SPIRE_ENERGY, at) {
            let stored = compact(join(data, 0));
            let max = compact(i64::from(SPIRE_CAPACITY));
            vec![format!("Capacitor WPT Torre: {stored} / {max} J")]
        } else if contains(RADAR, at) {
            ["§bRadar Holo-Tático (Raio: 64m)", "§7Detecta telemetria de ciborgues", "§7e anomalias sísmicas."]
                .map(str::to_owned)
                .to_vec()
        } else {
            self.click(data, at)
                .and_then(|index| ORDER_TIPS.get(index as usize))
                .map_or_else(Vec::new, |lines| lines.map(str::to_owned).to_vec())
        }
    }
}
