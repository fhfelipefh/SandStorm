use crate::more_inventory;
use crate::tooltips_data::{Line, DESCRIPTIONS, SPECS};
use mod_api::{ClientHost, ItemPart, Registrar, Text, TooltipEvent};

const VIBRO_BLADE: &str = "energized_vibro_blade";
const SYNAPTIC: &str = "synaptic_cartridge";
const RULE: &str = "§8§m━━━━━━━━━━━━━━━━━━━━━━━━━━━━━";
const OWN: u32 = u32::MAX;
const GRAY: u32 = 0xFFAA_AAAA;
const DARK_GRAY: u32 = 0xFF55_5555;
const AQUA: u32 = 0xFF55_FFFF;
const GOLD: u32 = 0xFFFF_AA00;
const GREEN: u32 = 0xFF55_FF55;
const RED: u32 = 0xFFFF_5555;
const WHITE: u32 = 0xFFFF_FFFF;

fn key(key: &str) -> Text {
    Text::translate(key, Vec::new())
}

fn line(&(name, args, color): &Line) -> (Text, u32) {
    let args = args
        .iter()
        .map(|arg| match arg.strip_prefix('@') {
            Some(translated) => key(translated),
            None => Text::literal(*arg),
        })
        .collect();
    (Text::translate(name, args), color)
}

pub fn level_for_xp(xp: i32) -> i32 {
    let needed = |level: i32| -> i32 {
        let x = f64::from(level);
        match level {
            ..=16 => level * level + 6 * level,
            17..=31 => (2.5 * x * x - 40.5 * x + 360.0) as i32,
            _ => (4.5 * x * x - 162.5 * x + 2220.0) as i32,
        }
    };
    let mut level = 0;
    while xp > 0 && level < 20_000 && needed(level + 1) <= xp {
        level += 1;
    }
    level
}

struct Description(&'static [Line]);

#[mod_api::horizon_part]
impl ItemPart for Description {
    fn tooltip(&self, _: &dyn ClientHost, event: &mut TooltipEvent<'_>) {
        event.lines.extend(self.0.iter().map(line));
    }
}

const SUIT_MODULES: [&str; 9] = [
    "§a✔ §bJetpack §7(Propulsão Contínua)",
    "§a✔ §bBateria §7(Capacidade Aumentada)",
    "§a✔ §bFiltro Térmico §7(Proteção Clima)",
    "§a✔ §bVisor Tático §7(HUD Telemetria)",
    "§a✔ §bScanner Sísmico §7(Vibrações)",
    "§e✦ §6Chip Planador §7(Voo Planado)",
    "§e✦ §6Chip Expansor §7(Carga Dobrada)",
    "§e✦ §6Esquiva Tática §7(Teleporte)",
    "§b∞ §3Mugen §7(Barreira Assintótica)",
];

pub fn module_lines(modules: u16) -> Vec<&'static str> {
    SUIT_MODULES.iter().enumerate().filter(|(at, _)| modules & (1 << at) != 0).map(|(_, line)| *line).collect()
}

struct SuitModules;

#[mod_api::horizon_part]
impl ItemPart for SuitModules {
    fn tooltip(&self, _: &dyn ClientHost, event: &mut TooltipEvent<'_>) {
        let Some(modules) = crate::ui_sync::suit_modules() else { return };
        event.lines.push((key("tooltip.sandstorm.suit_modules_title"), GOLD));
        let installed = module_lines(modules);
        if installed.is_empty() {
            event.lines.push((key("tooltip.sandstorm.suit_no_modules"), DARK_GRAY));
        }
        event.lines.extend(installed.into_iter().map(|text| (Text::literal(text), OWN)));
    }
}

struct Technical(&'static [Line]);

#[mod_api::horizon_part]
impl ItemPart for Technical {
    fn tooltip(&self, host: &dyn ClientHost, event: &mut TooltipEvent<'_>) {
        if !host.modifiers().shift() {
            event.lines.push((key("tooltip.sandstorm.technical.hint"), DARK_GRAY));
            return;
        }
        event.lines.push((Text::literal(RULE), OWN));
        event.lines.push((key("tooltip.sandstorm.technical.header"), AQUA));
        event.lines.extend(self.0.iter().map(line));
        event.lines.push((Text::literal(RULE), OWN));
    }
}

struct VibroBlade;

#[mod_api::horizon_part]
impl ItemPart for VibroBlade {
    fn tooltip(&self, _: &dyn ClientHost, event: &mut TooltipEvent<'_>) {
        event.lines.push((key("tooltip.sandstorm.energized_vibro_blade.desc"), GRAY));
        let (state, color, damage, damage_color) = if more_inventory::flag(event.stack, "motor_active") {
            ("tooltip.sandstorm.energized_vibro_blade.active", AQUA, "Dano Total: 21.0 - 22.0", GOLD)
        } else {
            ("tooltip.sandstorm.energized_vibro_blade.inactive", DARK_GRAY, "Dano Base: 8.0", WHITE)
        };
        event.lines.push((key(state), color));
        event.lines.push((Text::literal(damage), damage_color));
    }
}

struct Synaptic;

#[mod_api::horizon_part]
impl ItemPart for Synaptic {
    fn tooltip(&self, _: &dyn ClientHost, event: &mut TooltipEvent<'_>) {
        let stored = more_inventory::int(event.stack, "stored_xp");
        event.lines.push((key("tooltip.sandstorm.synaptic_cartridge.desc"), GRAY));
        event.lines.push((key("tooltip.sandstorm.synaptic_cartridge.use"), AQUA));
        let text = format!("Armazenado: {stored} pts (~{} Níveis)", level_for_xp(stored));
        event.lines.push((Text::literal(text), GREEN));
    }
}

struct Cartridge {
    capacity: i64,
    max_types: usize,
}

#[mod_api::horizon_part]
impl ItemPart for Cartridge {
    fn tooltip(&self, _: &dyn ClientHost, event: &mut TooltipEvent<'_>) {
        let (stored, types) = crate::sys_storage::totals(event.stack);
        let percent = stored * 100 / self.capacity;
        let color = match percent {
            100.. => RED,
            80.. => GOLD,
            _ => AQUA,
        };
        let text = |value: String| Text::literal(value);
        let capacity = vec![text(stored.to_string()), text(self.capacity.to_string()), text(percent.to_string())];
        event.lines.push((Text::translate("tooltip.sandstorm.storage_cartridge.capacity", capacity), color));
        let kinds = vec![text(types.to_string()), text(self.max_types.to_string())];
        event.lines.push((Text::translate("tooltip.sandstorm.storage_cartridge.types", kinds), GRAY));
        let filled = (percent / 10).clamp(0, 10) as usize;
        let bar = format!("[{}{}] {percent}%", "█".repeat(filled), "░".repeat(10 - filled));
        event.lines.push((text(bar), color));
    }
}

pub fn register(r: &mut dyn Registrar) {
    for &(item, lines) in DESCRIPTIONS {
        let id = r.item_key(&format!("sandstorm:{item}"));
        r.item_part(id, Description(lines));
    }
    for (_, _, piece) in crate::event_suit::SUIT_PIECES {
        let id = r.item_key(piece);
        r.item_part(id, SuitModules);
    }
    let id = r.item_key(&format!("sandstorm:{VIBRO_BLADE}"));
    r.item_part(id, VibroBlade);
    let id = r.item_key(&format!("sandstorm:{SYNAPTIC}"));
    r.item_part(id, Synaptic);
    for (item, capacity, max_types) in crate::sys_storage::TIERS {
        let id = r.item_key(item);
        r.item_part(id, Cartridge { capacity, max_types });
    }
    for &(item, lines) in SPECS {
        let id = r.item_key(&format!("sandstorm:{item}"));
        r.item_part(id, Technical(lines));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn xp_levels_follow_vanilla() {
        assert_eq!(level_for_xp(0), 0);
        assert_eq!(level_for_xp(7), 1);
        assert_eq!(level_for_xp(352), 16);
        assert_eq!(level_for_xp(1628), 32);
    }
}
