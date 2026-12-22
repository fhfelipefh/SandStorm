use crate::ent2_workers::{BAG_SLOTS, ROUTINES, bag, keep_bag, max_energy};
use crate::entity_rules::Species;
use crate::entity_world::{load, species_of, store};
use crate::gap2_cyborg::{MAX_COOLANT, MAX_INTEGRITY};
use crate::sys_util as util;
use crate::ui2_canvas::{CYAN, Canvas, LINE, MUTED, compact, item_name, panel_screen, tr, trf};
use crate::ui_layout::contains;
use mod_api::{
    ClientHost, EntityRef, MenuButtonClickEvent, MenuPart, MenuReplace, MenuScreenClickEvent, MenuScreenDrawEvent,
    MenuScreenEvent, MenuScreenTooltipEvent, PlayerRef, Registrar, Screen, ServerHost,
};
use std::collections::BTreeMap;
use std::sync::{Mutex, PoisonError};

pub const MENU: &str = "sandstorm:ui2_cyborg";
const SIZE: [f32; 2] = [252.0, 132.0];
const DUMP: [f32; 4] = [132.0, 112.0, 54.0, 14.0];
const CLEAR: [f32; 4] = [190.0, 112.0, 54.0, 14.0];
const REACH: f64 = 8.0;
const BADGES: [&str; 5] = ["AC", "CR", "LR", "PZ", "SS"];
const UPGRADE_KEYS: [&str; 5] = ["acid", "cryo", "lidar", "hover", "tremor"];

static VIEWERS: Mutex<BTreeMap<u128, u32>> = Mutex::new(BTreeMap::new());

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Telemetry {
    pub energy: i64,
    pub capacity: i64,
    pub coolant: i64,
    pub integrity: i64,
    pub routine: usize,
    pub upgrades: i64,
    pub specialty: String,
    pub cargo: Vec<(String, u32)>,
}

pub fn encode(view: &Telemetry) -> Vec<u8> {
    let mut text = format!(
        "{}\t{}\t{}\t{}\t{}\t{}\t{}",
        view.energy, view.capacity, view.coolant, view.integrity, view.routine, view.upgrades, view.specialty
    );
    for (item, count) in &view.cargo {
        text.push_str(&format!("\n{item}\t{count}"));
    }
    text.into_bytes()
}

pub fn decode(bytes: &[u8]) -> Option<Telemetry> {
    let mut lines = std::str::from_utf8(bytes).ok()?.split('\n');
    let head: Vec<&str> = lines.next()?.split('\t').collect();
    let [energy, capacity, coolant, integrity, routine, upgrades, specialty] = head.as_slice() else { return None };
    Some(Telemetry {
        energy: energy.parse().ok()?,
        capacity: capacity.parse().ok()?,
        coolant: coolant.parse().ok()?,
        integrity: integrity.parse().ok()?,
        routine: routine.parse().ok()?,
        upgrades: upgrades.parse().ok()?,
        specialty: (*specialty).to_owned(),
        cargo: lines
            .filter_map(|line| {
                let (item, count) = line.split_once('\t')?;
                Some((item.to_owned(), count.parse().ok()?))
            })
            .collect(),
    })
}

fn routine_rect(index: usize) -> [f32; 4] {
    [8.0 + index as f32 * 47.6, 38.0, 45.0, 17.0]
}

fn cell(index: usize) -> [f32; 2] {
    [46.0 + (index % 9) as f32 * 18.0, 72.0 + (index / 9) as f32 * 18.0]
}

fn cell_at(at: [f32; 2]) -> Option<usize> {
    (0..BAG_SLOTS).find(|index| contains([cell(*index)[0], cell(*index)[1], 18.0, 18.0], at))
}

pub fn press_at(at: [f32; 2]) -> Option<i32> {
    if let Some(index) = (0..ROUTINES.len()).find(|index| contains(routine_rect(*index), at)) {
        return Some(index as i32);
    }
    if contains(DUMP, at) {
        return Some(5);
    }
    if contains(CLEAR, at) {
        return Some(6);
    }
    cell_at(at).map(|index| 100 + index as i32)
}

fn specialty(species: Species) -> &'static str {
    match species {
        Species::CyborgExcavator => "excavator",
        Species::CyborgBuilder => "builder",
        _ => "harvester",
    }
}

fn telemetry(host: &mut dyn ServerHost, entity: EntityRef) -> Option<Telemetry> {
    let species = species_of(host, entity)?;
    let memory = load(host, entity)?;
    let upgrades = memory.int("upgrades");
    let capacity = max_energy(upgrades);
    let cargo = bag(host, &memory).iter().map(|stack| (util::item_id(host, stack), stack.count())).collect();
    let vital = |name: &str, full: i64| if memory.has("coolant") { memory.int(name) } else { full };
    Some(Telemetry {
        energy: if memory.has("energy") { memory.int("energy") } else { capacity },
        capacity,
        coolant: vital("coolant", MAX_COOLANT),
        integrity: vital("integrity", MAX_INTEGRITY),
        routine: memory.int("routine").clamp(0, 4) as usize,
        upgrades,
        specialty: specialty(species).to_owned(),
        cargo,
    })
}

fn show(host: &mut dyn ServerHost, player: PlayerRef, entity: EntityRef, replace: MenuReplace) {
    let Some(view) = telemetry(host, entity) else { return };
    let Some(key) = host.menu_keys().into_iter().find(|key| key.id(host) == MENU) else { return };
    let title = util::key("gui.sandstorm.cyborg_telemetry.title");
    if matches!(player.open_mod_menu(host, key, title, encode(&view), None, replace), Ok(Some(_))) {
        VIEWERS.lock().unwrap_or_else(PoisonError::into_inner).insert(player.uuid(), entity.id());
    }
}

pub fn open(host: &mut dyn ServerHost, player: PlayerRef, entity: EntityRef) {
    show(host, player, entity, MenuReplace::CloseFirst);
}

fn nearby(host: &dyn ServerHost, player: PlayerRef, entity: EntityRef) -> bool {
    let (Some(a), Some(b)) = (player.entity().position(host), entity.position(host)) else { return false };
    (0..3).map(|axis| (a[axis] - b[axis]).powi(2)).sum::<f64>() <= REACH * REACH
}

fn pressed(host: &mut dyn ServerHost, player: PlayerRef, entity: EntityRef, button: i32) {
    let Some(mut memory) = load(host, entity) else { return };
    match button {
        0..=4 => memory.set("routine", i64::from(button)),
        5 => {
            for stack in bag(host, &memory) {
                let _ = player.give_stack(host, stack);
            }
            keep_bag(host, &mut memory, &[]);
        }
        6 => {
            memory.clear_point("zone_a");
            memory.clear_point("zone_b");
        }
        _ => {
            let mut held = bag(host, &memory);
            let Some(index) = usize::try_from(button - 100).ok().filter(|index| *index < held.len()) else { return };
            let stack = held.remove(index);
            let _ = player.give_stack(host, stack);
            keep_bag(host, &mut memory, &held);
        }
    }
    store(host, entity, memory);
}

fn current(host: &dyn ClientHost) -> Option<Telemetry> {
    host.screen_extra_data().and_then(|bytes| decode(&bytes))
}

fn draw(host: &dyn ClientHost, canvas: &mut Canvas<'_>, view: &Telemetry) {
    let key = |name: &str| tr(host, &format!("gui.sandstorm.cyborg_telemetry.{name}"));
    let extra = |name: &str| tr(host, &format!("gui.sandstorm.hz.cyborg.{name}"));
    canvas.chassis(SIZE[0], SIZE[1]);
    canvas.fit(&key("title"), [10.0, 7.0], SIZE[0] - 20.0, CYAN);
    let gauges = [
        (8.0, 56.0, view.energy, view.capacity, format!("{} J", compact(view.energy)), 0xFF00_838F),
        (70.0, 56.0, view.coolant, MAX_COOLANT, format!("{} mB", view.coolant), 0xFF02_77BD),
        (132.0, 44.0, view.integrity, MAX_INTEGRITY, format!("{}%", view.integrity), 0xFF2E_7D32),
    ];
    for (left, width, value, max, text, color) in gauges {
        canvas.bar([left, 20.0, width, 14.0], value, max, color);
        canvas.centered(&text, [left + width / 2.0, 23.0], width - 2.0, 0xFFE0_F7FA);
    }
    canvas.button([182.0, 20.0, 62.0, 14.0], &extra(&view.specialty), 0xFF2E_7D32, 0xFF0D_2818, 0xFF76_FF03);
    for (index, routine) in ROUTINES.iter().enumerate() {
        let on = view.routine == index;
        let (border, back, ink) = if on { (CYAN, 0xFF0E_3348, CYAN) } else { (0xFF33_4155, 0xFF0A_0F18, 0xFF94_A3B8) };
        canvas.button(routine_rect(index), &extra(&format!("short_{routine}")), border, back, ink);
    }
    canvas.fit(&key("storage"), [46.0, 60.0], 80.0, MUTED);
    for index in 0..BAG_SLOTS {
        canvas.slot(cell(index), LINE);
    }
    for (index, (item, count)) in view.cargo.iter().take(BAG_SLOTS).enumerate() {
        let [x, y] = cell(index);
        canvas.item(host, item, [x, y]);
        if *count > 1 {
            let [left, top] = canvas.origin;
            canvas.draw.text_scaled(&count.to_string(), [left + x + 6.0, top + y + 11.0], 0xFFFF_FFFF, true, 0.6);
        }
    }
    for (index, badge) in BADGES.iter().enumerate() {
        let rect = [8.0 + index as f32 * 22.0, 112.0, 20.0, 14.0];
        let installed = view.upgrades & (1 << index) != 0;
        let color = if installed { CYAN } else { 0xFF47_5569 };
        canvas.button(rect, badge, color, 0xFF08_0C14, color);
    }
    canvas.button(DUMP, &key("dump"), 0xFF2B_5B75, 0xFF0C_1D2A, 0xFF80_CBC4);
    canvas.button(CLEAR, &key("clear"), 0xFF7F_2B33, 0xFF26_1014, 0xFFEF_5350);
}

fn tooltip(host: &dyn ClientHost, view: &Telemetry, at: [f32; 2]) -> Vec<String> {
    let extra = |name: &str| tr(host, &format!("gui.sandstorm.hz.cyborg.{name}"));
    if let Some((item, count)) = cell_at(at).and_then(|index| view.cargo.get(index)) {
        return vec![item_name(host, item), trf(host, "gui.sandstorm.hz.cyborg.amount", &[count.to_string()])];
    }
    if let Some(routine) = ROUTINES.iter().enumerate().find(|(index, _)| contains(routine_rect(*index), at)) {
        return vec![tr(host, &format!("routine.sandstorm.{}", routine.1))];
    }
    if let Some(index) = (0..BADGES.len()).find(|index| contains([8.0 + *index as f32 * 22.0, 112.0, 20.0, 14.0], at)) {
        let state = if view.upgrades & (1 << index) != 0 { "installed" } else { "empty" };
        return vec![extra(state), extra(UPGRADE_KEYS[index])];
    }
    Vec::new()
}

struct CyborgPart;

#[mod_api::horizon_part]
impl MenuPart for CyborgPart {
    fn menu_screen(&self, _: &dyn ClientHost, _: &mut MenuScreenEvent<'_>) -> Option<Screen> {
        Some(panel_screen(SIZE[0], SIZE[1], None, vec![None]))
    }

    fn menu_screen_draw(&self, host: &dyn ClientHost, event: &mut MenuScreenDrawEvent<'_>) {
        if let Some(view) = current(host) {
            let mut canvas = Canvas { origin: event.origin, draw: &mut *event.draw };
            draw(host, &mut canvas, &view);
        }
    }

    fn menu_screen_click(&self, _: &dyn ClientHost, event: &mut MenuScreenClickEvent<'_>) -> Option<i32> {
        if event.right { None } else { press_at(event.at) }
    }

    fn menu_screen_tooltip(&self, host: &dyn ClientHost, event: &mut MenuScreenTooltipEvent<'_>) {
        if let Some(view) = current(host) {
            event.lines.extend(tooltip(host, &view, event.at));
        }
    }

    fn menu_button_click(&self, host: &mut dyn ServerHost, event: &mut MenuButtonClickEvent<'_>) {
        let uuid = event.context.player;
        let Some(id) = VIEWERS.lock().unwrap_or_else(PoisonError::into_inner).get(&uuid).copied() else { return };
        let (Some(player), Some(entity)) = (host.player(uuid), host.entity(id)) else { return };
        if !nearby(host, player, entity) {
            if let Some(menu) = player.container_menu(host) {
                menu.close_container(host);
            }
            return;
        }
        pressed(host, player, entity, event.context.id);
        show(host, player, entity, MenuReplace::InPlace);
    }
}

pub fn register(r: &mut dyn Registrar) {
    r.menu_part(MENU, CyborgPart);
}

#[cfg(test)]
mod ui2_cyborg_rules {
    use super::*;

    #[test]
    fn telemetry_round_trips_and_every_control_has_its_button() {
        let view = Telemetry {
            energy: 120,
            capacity: 50_000,
            coolant: 4000,
            integrity: 90,
            routine: 2,
            upgrades: 5,
            specialty: "builder".to_owned(),
            cargo: vec![("minecraft:sand".to_owned(), 64)],
        };
        assert_eq!(decode(&encode(&view)), Some(view));
        assert_eq!(press_at([9.0, 39.0]), Some(0));
        assert_eq!(press_at([routine_rect(4)[0] + 1.0, 39.0]), Some(4));
        assert_eq!(press_at([cell(17)[0] + 1.0, cell(17)[1] + 1.0]), Some(117));
        assert_eq!(press_at([DUMP[0] + 1.0, DUMP[1] + 1.0]), Some(5));
        assert!(routine_rect(4)[0] + 45.0 <= SIZE[0] && cell(17)[1] + 18.0 <= DUMP[1]);
    }
}
