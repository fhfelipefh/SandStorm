use crate::number_format::{compact, format_exact};
use crate::sys_storage;
use crate::sys_util as util;
use crate::ui_layout::contains;
use mod_api::{
    ClientHost, ContainerMouseInput, ContainerMouseInputPreEvent, IPayloadContext, IPayloadHandler, ItemResource,
    ItemStack, MenuButtonClickEvent, MenuPart, MenuReplace, MenuScreenDrawEvent, MenuScreenEvent, PayloadBytes,
    PayloadDeclaration, PayloadDirection, PayloadHandleError, PayloadId, PayloadProtocol, HandlerThread, Registrar,
    Screen, ScreenCharTypedPreEvent, ScreenKeyPressedPreEvent, ScreenMouseButtonPressedPreEvent,
    ScreenMouseScrolledPreEvent, ScreenRenderPostEvent, ScreenSlot, ServerHost, SoundPlay, Tag, Text, text::TextStyle,
    TooltipElement,
};
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

pub const MENU: &str = "sandstorm:quantum_terminal";
pub const CHANNEL: &str = "sandstorm:terminal_sync";
const PERIOD: u32 = 10;
const COLUMNS: usize = 9;
const ROWS: usize = 4;
const QUERY_LIMIT: usize = 32;

const WIDTH: f32 = 196.0;
const HEIGHT: f32 = 222.0;
const INVENTORY_Y: f32 = 138.0;
const SEARCH: [f32; 4] = [8.0, 18.0, 86.0, 14.0];
const SORT: [f32; 4] = [100.0, 18.0, 68.0, 14.0];
const GRID: [f32; 4] = [7.0, 36.0, 162.0, 72.0];

const CYAN: u32 = 0xFF00_E5FF;
const PANEL: u32 = 0xFF0E_141B;
const BAR: u32 = 0xFF15_222E;
const FRAME: u32 = 0xFF18_232C;
const WELL: u32 = 0xFF0B_1015;
const IDLE_THUMB: u32 = 0xFF2A_3B4D;
const LABEL: u32 = 0xFF90_A4AE;
const WHITE: u32 = 0xFFFF_FFFF;
const HOVER: u32 = 0x4000_E5FF;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    InsertHeld,
    ExtractStack,
    ExtractHalf,
    ShiftExtract,
    QuickInsert,
}

const ACTIONS: [Action; 5] =
    [Action::InsertHeld, Action::ExtractStack, Action::ExtractHalf, Action::ShiftExtract, Action::QuickInsert];

pub fn button(action: Action, index: usize, hash: u16) -> i32 {
    let code = ACTIONS.iter().position(|known| *known == action).unwrap_or(0) as i32 + 1;
    (code << 28) | ((index as i32 & 0xFFFF) << 12) | i32::from(hash & 0xFFF)
}

pub fn pressed(id: i32) -> Option<(Action, usize, u16)> {
    let action = *ACTIONS.get(usize::try_from((id >> 28) - 1).ok()?)?;
    Some((action, ((id >> 12) & 0xFFFF) as usize, (id & 0xFFF) as u16))
}

pub fn extract_limit(action: Action, max: u32, carried: Option<(bool, u32)>) -> u32 {
    let wanted = if action == Action::ExtractHalf { (max / 2).max(1) } else { max };
    match carried {
        _ if action == Action::ShiftExtract => max,
        None => wanted,
        Some((true, count)) => wanted.min(max.saturating_sub(count)),
        Some((false, _)) => 0,
    }
}

pub fn visible(entries: &[(String, i64)], query: &str, by_name: bool) -> Vec<usize> {
    let query = query.trim().to_lowercase();
    let mut shown: Vec<usize> = (0..entries.len())
        .filter(|index| query.is_empty() || entries[*index].0.to_lowercase().contains(&query))
        .collect();
    if by_name {
        shown.sort_by(|a, b| entries[*a].0.cmp(&entries[*b].0));
    } else {
        shown.sort_by_key(|index| std::cmp::Reverse(entries[*index].1));
    }
    shown
}

pub fn max_scroll(shown: usize) -> usize {
    shown.div_ceil(COLUMNS).max(1).saturating_sub(ROWS)
}

pub fn grid_cell(at: [f32; 2]) -> Option<usize> {
    contains(GRID, at).then(|| ((at[1] - GRID[1]) / 18.0) as usize * COLUMNS + ((at[0] - GRID[0]) / 18.0) as usize)
}

fn hash_of(tag: &Tag) -> u16 {
    let bytes = tag.to_network_bytes().unwrap_or_default();
    let hash = bytes.iter().fold(0x811C_9DC5_u32, |hash, byte| (hash ^ u32::from(*byte)).wrapping_mul(0x0100_0193));
    (hash & 0xFFF) as u16
}

pub fn hash_stack(host: &dyn ServerHost, stack: &ItemStack) -> Option<u16> {
    stack.to_nbt(host).map(|nbt| hash_of(&Tag::Compound(nbt)))
}

struct Session {
    pos: [i32; 3],
    window: i32,
    ticks: u32,
}

static SESSIONS: Mutex<BTreeMap<u128, Session>> = Mutex::new(BTreeMap::new());

fn sessions() -> MutexGuard<'static, BTreeMap<u128, Session>> {
    SESSIONS.lock().unwrap_or_else(PoisonError::into_inner)
}

pub fn reset() {
    sessions().clear();
}

pub fn closed(player: u128, window: i32) {
    let mut open = sessions();
    if open.get(&player).is_some_and(|session| session.window == window) {
        open.remove(&player);
    }
}

pub fn open(host: &mut dyn ServerHost, player: u128, pos: [i32; 3]) -> bool {
    let Some(key) = host.menu_keys().into_iter().find(|key| key.id(host) == MENU) else { return false };
    let Some(handle) = host.player(player) else { return false };
    let title = util::key("container.sandstorm.quantum_access_terminal");
    let opened = handle.open_mod_menu(host, key, title, Vec::new(), Some(pos), MenuReplace::CloseFirst);
    let Ok(Some(window)) = opened else { return false };
    sessions().insert(player, Session { pos, window, ticks: 0 });
    sync(host, player, pos, window);
    true
}

fn payload(host: &mut dyn ServerHost, player: u128, pos: [i32; 3], window: i32) -> Option<Vec<u8>> {
    let level = host.player(player)?.level(host)?;
    let snapshot = sys_storage::snapshot(host, level, pos)?;
    let items = snapshot.entries.iter().filter_map(|(stack, count)| {
        let mut entry = mod_api::Compound::new();
        util::put(&mut entry, "item_data", Tag::Compound(stack.to_nbt(host)?));
        util::put_long(&mut entry, "stored_count", *count);
        Some(entry)
    });
    let mut root = mod_api::Compound::new();
    util::put_compounds(&mut root, "items", items);
    util::put_int(&mut root, "window", window);
    util::put_long(&mut root, "stored", snapshot.stored);
    util::put_long(&mut root, "capacity", snapshot.capacity);
    Tag::Compound(root).to_network_bytes().ok()
}

fn sync(host: &mut dyn ServerHost, player: u128, pos: [i32; 3], window: i32) {
    let Some(bytes) = payload(host, player, pos, window) else { return };
    if let Some(handle) = host.player(player) {
        host.send_payload_to_players(&[handle], &PayloadId(CHANNEL.to_string()), PayloadBytes(bytes));
    }
}

pub fn server_tick(host: &mut dyn ServerHost) {
    let due: Vec<(u128, [i32; 3], i32)> = sessions()
        .iter_mut()
        .filter_map(|(player, session)| {
            session.ticks += 1;
            (session.ticks % PERIOD == 0).then_some((*player, session.pos, session.window))
        })
        .collect();
    for (player, pos, window) in due {
        sync(host, player, pos, window);
    }
}

fn player_slot(menu_slot: usize) -> Option<u32> {
    match menu_slot {
        1..=27 => Some(menu_slot as u32 + 8),
        28..=36 => Some(menu_slot as u32 - 28),
        _ => None,
    }
}

fn quick_insert(host: &mut dyn ServerHost, player: u128, pos: [i32; 3], menu_slot: usize) {
    let Some(slot) = player_slot(menu_slot) else { return };
    let mut slots: BTreeMap<u32, ItemStack> = util::inventory(host, player).into_iter().collect();
    let Some(held) = slots.get(&slot).cloned() else { return };
    let Some(level) = host.player(player).and_then(|player| player.level(host)) else { return };
    if !util::set_slot(host, player, slot, None) {
        return;
    }
    let accepted = sys_storage::store(host, level, pos, &held);
    if accepted > 0 {
        util::set_slot(host, player, slot, held.clone().shrink(accepted));
        return;
    }
    let target = if slot >= 9 { 0..9 } else { 9..36 };
    let mut rest = Some(held);
    for merge in [true, false] {
        for to in target.clone() {
            let Some(moving) = rest.clone() else { break };
            let limit = host.max_stack_size(moving.item()).unwrap_or(64);
            match slots.get(&to).cloned() {
                Some(mut there) if merge && there.is_stackable_with(&moving) && there.count() < limit => {
                    let moved = moving.count().min(limit - there.count());
                    if there.set_count(there.count() + moved).is_ok()
                        && util::set_slot(host, player, to, Some(there.clone()))
                    {
                        slots.insert(to, there);
                        rest = moving.clone().shrink(moved);
                    }
                }
                None if !merge && util::set_slot(host, player, to, Some(moving.clone())) => {
                    slots.insert(to, moving);
                    rest = None;
                }
                _ => {}
            }
        }
    }
    util::set_slot(host, player, slot, rest);
}

pub fn act(host: &mut dyn ServerHost, player: u128, pos: [i32; 3], id: i32, carried: &mut Option<ItemStack>) {
    let Some((action, index, hash)) = pressed(id) else { return };
    if action == Action::QuickInsert {
        quick_insert(host, player, pos, index);
        return;
    }
    let Some(level) = host.player(player).and_then(|player| player.level(host)) else { return };
    if action == Action::InsertHeld {
        let Some(held) = carried.clone() else { return };
        let accepted = sys_storage::store(host, level, pos, &held);
        if accepted > 0 {
            *carried = held.clone().shrink(accepted);
        }
        return;
    }
    let Some(snapshot) = sys_storage::snapshot(host, level, pos) else { return };
    let matches = |host: &dyn ServerHost, stack: &ItemStack| hash_stack(host, stack) == Some(hash);
    let wanted = snapshot
        .entries
        .get(index)
        .filter(|(stack, _)| matches(host, stack))
        .or_else(|| snapshot.entries.iter().find(|(stack, _)| matches(host, stack)))
        .map(|(stack, _)| stack.clone());
    let Some(wanted) = wanted else { return };
    let max = host.max_stack_size(wanted.item()).unwrap_or(64);
    let held = carried.as_ref().map(|held| (held.is_stackable_with(&wanted), held.count()));
    let limit = extract_limit(action, max, held);
    if limit == 0 {
        return;
    }
    let Some(mut taken) = sys_storage::take(host, level, pos, &wanted, limit) else { return };
    if action == Action::ShiftExtract {
        util::give(host, player, taken);
    } else if let Some(held) = carried.as_ref() {
        if taken.set_count(held.count() + taken.count()).is_ok() {
            *carried = Some(taken);
        }
    } else {
        *carried = Some(taken);
    }
}

struct Entry {
    stack: ItemStack,
    hash: u16,
}

struct View {
    pending: Option<Vec<u8>>,
    window: i32,
    stored: i64,
    capacity: i64,
    entries: Vec<Entry>,
    names: Vec<(String, i64)>,
    query: String,
    focused: bool,
    by_name: bool,
    scroll: usize,
    press: [f32; 2],
}

impl View {
    const EMPTY: View = View {
        pending: None,
        window: -1,
        stored: 0,
        capacity: 0,
        entries: Vec::new(),
        names: Vec::new(),
        query: String::new(),
        focused: false,
        by_name: false,
        scroll: 0,
        press: [-1.0, -1.0],
    };

    fn shown(&self) -> Vec<usize> {
        visible(&self.names, &self.query, self.by_name)
    }

    fn load(&mut self, host: &dyn ClientHost) {
        let Some(bytes) = self.pending.take() else { return };
        let Ok((Tag::Compound(root), _)) = Tag::from_network_bytes(&bytes, Some(u64::MAX)) else { return };
        let window = util::int(&root, "window");
        if window != self.window {
            let press = self.press;
            *self = View { window, press, ..View::EMPTY };
        }
        self.stored = util::long(&root, "stored");
        self.capacity = util::long(&root, "capacity");
        self.entries.clear();
        self.names.clear();
        for entry in util::compounds(&root, "items") {
            let Some(nbt) = util::child(entry, "item_data") else { continue };
            let Some(stack) = ItemStack::from_nbt(host, &nbt) else { continue };
            let name = stack.display_name(host).and_then(|text| host.text_string(&text).ok()).unwrap_or_default();
            self.names.push((name, util::long(entry, "stored_count")));
            self.entries.push(Entry { stack, hash: hash_of(&Tag::Compound(nbt)) });
        }
        self.scroll = self.scroll.min(max_scroll(self.shown().len()));
    }
}

static VIEW: Mutex<View> = Mutex::new(View::EMPTY);

fn view(host: &dyn ClientHost) -> MutexGuard<'static, View> {
    let mut view = VIEW.lock().unwrap_or_else(PoisonError::into_inner);
    view.load(host);
    view
}

fn translated(host: &dyn ClientHost, key: &str) -> String {
    host.translate(key).unwrap_or_else(|| key.to_owned())
}

fn adaptive(event: &mut MenuScreenDrawEvent<'_>, text: &str, at: [f32; 2], limit: f32, color: u32) {
    let width = event.draw.text_width(text);
    let scale = if width <= limit || limit <= 0.0 { 1.0 } else { limit / width };
    let [x, y] = event.origin;
    event.draw.text_scaled(text, [x + at[0], y + at[1] + (9.0 - 9.0 * scale) / 2.0], color, false, scale);
}

fn well(event: &mut MenuScreenDrawEvent<'_>, left: f32, top: f32) {
    let [x, y] = event.origin;
    event.draw.fill([x + left, y + top, 18.0, 18.0], FRAME);
    event.draw.fill([x + left + 1.0, y + top + 1.0, 16.0, 16.0], WELL);
}

fn draw_screen(host: &dyn ClientHost, event: &mut MenuScreenDrawEvent<'_>) {
    let view = view(host);
    let shown = view.shown();
    let [x, y] = event.origin;
    let at = |rect: [f32; 4]| [x + rect[0], y + rect[1], rect[2], rect[3]];
    event.draw.fill(at([0.0, 0.0, WIDTH, HEIGHT]), PANEL);
    event.draw.fill(at([1.0, 1.0, WIDTH - 2.0, 14.0]), BAR);
    event.draw.fill(at([1.0, 15.0, WIDTH - 2.0, 1.0]), CYAN);

    event.draw.fill(at(SEARCH), if view.focused { WHITE } else { 0xFFA0_A0A0 });
    event.draw.fill(at([SEARCH[0] + 1.0, SEARCH[1] + 1.0, SEARCH[2] - 2.0, SEARCH[3] - 2.0]), 0xFF00_0000);
    let (mut text, color) = if view.query.is_empty() && !view.focused {
        (translated(host, "gui.sandstorm.terminal.search_hint"), LABEL)
    } else {
        (format!("{}{}", view.query, if view.focused { "_" } else { "" }), CYAN)
    };
    while !text.is_empty() && event.draw.text_width(&text) > SEARCH[2] - 8.0 {
        text.remove(if color == LABEL { text.chars().count() - 1 } else { 0 }.min(text.len() - 1));
    }
    event.draw.text(&text, [x + SEARCH[0] + 4.0, y + SEARCH[1] + 3.0], color, true);

    event.draw.fill(at(SORT), FRAME);
    event.draw.fill(at([SORT[0] + 1.0, SORT[1] + 1.0, SORT[2] - 2.0, SORT[3] - 2.0]), WELL);
    let sort = if view.by_name { "gui.sandstorm.terminal.sort_name" } else { "gui.sandstorm.terminal.sort_count" };
    event.draw.text(&translated(host, sort), [x + SORT[0] + 6.0, y + SORT[1] + 3.0], CYAN, false);

    for index in 0..COLUMNS * ROWS {
        well(event, GRID[0] + (index % COLUMNS) as f32 * 18.0, GRID[1] + (index / COLUMNS) as f32 * 18.0);
    }
    event.draw.fill(at([173.0, 36.0, 12.0, 72.0]), BAR);
    let max = max_scroll(shown.len());
    if max > 0 {
        let rows = shown.len().div_ceil(COLUMNS).max(ROWS);
        let thumb = (ROWS as f64 / rows as f64 * 72.0).max(12.0).floor() as f32;
        let top = 36.0 + (view.scroll as f32 / max as f32 * (72.0 - thumb)).floor();
        event.draw.fill(at([174.0, top, 10.0, thumb]), CYAN);
    } else {
        event.draw.fill(at([175.0, 38.0, 8.0, 12.0]), IDLE_THUMB);
    }
    for (cell, index) in shown.iter().skip(view.scroll * COLUMNS).take(COLUMNS * ROWS).enumerate() {
        let left = x + GRID[0] + (cell % COLUMNS) as f32 * 18.0;
        let top = y + GRID[1] + (cell / COLUMNS) as f32 * 18.0;
        event.draw.item_stack(&view.entries[*index].stack, [left + 1.0, top + 1.0], 16.0);
        let count = compact(view.names[*index].1);
        let width = event.draw.text_width(&count);
        event.draw.text(&count, [left + 17.0 - width, top + 9.0], WHITE, true);
    }
    for row in 0..3 {
        for column in 0..COLUMNS {
            well(event, 7.0 + column as f32 * 18.0, 137.0 + row as f32 * 18.0);
        }
    }
    for column in 0..COLUMNS {
        well(event, 7.0 + column as f32 * 18.0, 195.0);
    }

    let capacity = if view.capacity > 0 { compact(view.capacity) } else { "∞".to_owned() };
    let stats = format!("{}/{capacity}", compact(view.stored));
    let stats_x = WIDTH - event.draw.text_width(&stats) - 8.0;
    event.draw.text(&stats, [x + stats_x, y + 5.0], CYAN, false);
    let title = translated(host, "container.sandstorm.quantum_access_terminal");
    adaptive(event, &title, [8.0, 5.0], (stats_x - 12.0).max(10.0), CYAN);
    let inventory = translated(host, "container.inventory");
    adaptive(event, &inventory, [8.0, 126.0], WIDTH - 16.0, LABEL);
}

fn colored(text: Text, color: u32) -> Text {
    if color == u32::MAX {
        return text;
    }
    let mut style = TextStyle::default();
    style.color = Some(format!("#{:06X}", color >> 8));
    text.with_style(style)
}

pub fn render_tooltip(host: &dyn ClientHost, event: &mut ScreenRenderPostEvent<'_>) {
    if event.screen.menu != Some(MENU) {
        return;
    }
    let [left, top, _, _] = event.screen.rect;
    let mouse = event.screen.mouse;
    let Some(cell) = grid_cell([mouse[0] - left, mouse[1] - top]) else { return };
    let view = view(host);
    let Some(index) = view.shown().get(view.scroll * COLUMNS + cell).copied() else { return };
    let corner = [left + GRID[0] + (cell % COLUMNS) as f32 * 18.0, top + GRID[1] + (cell / COLUMNS) as f32 * 18.0];
    event.draw.fill([corner[0] + 1.0, corner[1] + 1.0, 16.0, 16.0], HOVER);
    let mut lines: Vec<Text> = ItemResource::of(&view.entries[index].stack)
        .tooltip(host, false, false)
        .unwrap_or_default()
        .into_iter()
        .filter_map(|element| match element {
            TooltipElement::Text(text, color) => Some(colored(text, color)),
            TooltipElement::Image(_) => None,
        })
        .collect();
    let count = Text::literal(format_exact(view.names[index].1));
    lines.push(util::key_with("gui.sandstorm.terminal.stored_tooltip", vec![count]));
    let _ = event.draw.gui_tooltip(&lines, mouse);
}

pub fn mouse_pressed(event: &ScreenMouseButtonPressedPreEvent<'_>) {
    if event.screen.menu == Some(MENU)
        && let Ok(mut view) = VIEW.lock()
    {
        let [left, top, _, _] = event.screen.rect;
        view.press = [event.screen.mouse[0] - left, event.screen.mouse[1] - top];
    }
}

pub fn mouse_input(host: &mut dyn ClientHost, event: &ContainerMouseInputPreEvent) -> bool {
    let ContainerMouseInput::Button { button: pressed_button, pressed: down } = event.input else { return false };
    let menu = event.menu;
    if menu.kind(host).flatten().as_deref() != Some(MENU) {
        return false;
    }
    let (at, id, clicked) = {
        let mut view = view(host);
        let at = view.press;
        if !down {
            return grid_cell(at).is_some();
        }
        if contains(SORT, at) {
            view.by_name = !view.by_name;
            view.scroll = view.scroll.min(max_scroll(view.shown().len()));
            (at, None, true)
        } else if contains(SEARCH, at) {
            view.focused = true;
            return true;
        } else if let Some(cell) = grid_cell(at) {
            let carried = menu.carried(host).flatten().is_some();
            let id = if carried {
                Some(button(Action::InsertHeld, 0, 0))
            } else {
                view.shown().get(view.scroll * COLUMNS + cell).map(|index| {
                    let action = if event.modifiers & 1 != 0 {
                        Action::ShiftExtract
                    } else if pressed_button == 1 {
                        Action::ExtractHalf
                    } else {
                        Action::ExtractStack
                    };
                    button(action, *index, view.entries[*index].hash)
                })
            };
            (at, id, false)
        } else {
            (at, None, false)
        }
    };
    if clicked {
        host.play_local_sound(&SoundPlay::ui("minecraft:ui.button.click"), 0);
        return true;
    }
    if let Some(id) = id {
        menu.click_button(host, id);
    }
    if grid_cell(at).is_some() {
        return true;
    }
    let shift = event.modifiers & 1 != 0 && pressed_button < 2;
    let Some(slot) = menu.hovered_slot(host).filter(|slot| shift && player_slot(*slot).is_some()) else {
        return false;
    };
    if menu.slot(host, slot).flatten().is_none() {
        return false;
    }
    menu.click_button(host, button(Action::QuickInsert, slot, 0));
    true
}

pub fn mouse_scrolled(host: &dyn ClientHost, event: &ScreenMouseScrolledPreEvent<'_>) -> bool {
    if event.screen.menu != Some(MENU) {
        return false;
    }
    let [left, top, _, _] = event.screen.rect;
    let at = [event.screen.mouse[0] - left, event.screen.mouse[1] - top];
    if !(0.0..=WIDTH).contains(&at[0]) || !(18.0..=110.0).contains(&at[1]) {
        return false;
    }
    let mut view = view(host);
    let max = max_scroll(view.shown().len());
    if event.scroll[1] > 0.0 {
        view.scroll = view.scroll.saturating_sub(1);
    } else if event.scroll[1] < 0.0 {
        view.scroll = (view.scroll + 1).min(max);
    }
    true
}

fn edit(host: &dyn ClientHost, change: impl FnOnce(&mut String)) -> bool {
    let mut view = view(host);
    if !view.focused {
        return false;
    }
    change(&mut view.query);
    view.scroll = view.scroll.min(max_scroll(view.shown().len()));
    true
}

pub fn char_typed(host: &dyn ClientHost, event: &ScreenCharTypedPreEvent<'_>) -> bool {
    event.screen.menu == Some(MENU)
        && edit(host, |query| {
            if query.chars().count() < QUERY_LIMIT {
                query.push(event.c);
            }
        })
}

pub fn key_pressed(host: &dyn ClientHost, event: &ScreenKeyPressedPreEvent<'_>) -> bool {
    event.screen.menu == Some(MENU)
        && event.key == "key.keyboard.backspace"
        && edit(host, |query| {
            query.pop();
        })
}

struct Receiver;

impl IPayloadHandler for Receiver {
    fn handle(&self, payload: PayloadBytes, _: &mut dyn IPayloadContext) -> Result<(), PayloadHandleError> {
        if let Ok(mut view) = VIEW.lock() {
            view.pending = Some(payload.0);
        }
        Ok(())
    }
}

struct TerminalMenu;

#[mod_api::horizon_part]
impl MenuPart for TerminalMenu {
    fn menu_screen(&self, _: &dyn ClientHost, _: &mut MenuScreenEvent<'_>) -> Option<Screen> {
        Some(Screen {
            width: WIDTH,
            height: HEIGHT,
            slots: vec![Some(ScreenSlot { position: [-2000.0, -2000.0], no_item_icon: None })],
            inventory_y: INVENTORY_Y,
            inventory_x: 8.0,
            own_labels: true,
            own_background: true,
            ..Screen::default()
        })
    }

    fn menu_screen_draw(&self, host: &dyn ClientHost, event: &mut MenuScreenDrawEvent<'_>) {
        draw_screen(host, event);
    }

    fn menu_button_click(&self, host: &mut dyn ServerHost, event: &mut MenuButtonClickEvent<'_>) {
        let (player, Some(pos)) = (event.context.player, event.context.pos) else { return };
        act(host, player, pos, event.context.id, event.carried);
        let window = sessions().get(&player).map(|session| session.window);
        if let Some(window) = window {
            sync(host, player, pos, window);
        }
    }
}

pub fn register(r: &mut dyn Registrar) {
    r.menu_part(MENU, TerminalMenu);
    let declaration = PayloadDeclaration::new(
        PayloadId(CHANNEL.to_string()),
        "1".to_string(),
        PayloadProtocol::Play,
        PayloadDirection::ToClient,
        true,
        HandlerThread::Main,
    );
    r.add_payload(declaration, None, Some(Arc::new(Receiver)));
}

#[cfg(test)]
mod ui_terminal_rules {
    use super::*;

    #[test]
    fn button_ids_round_trip() {
        for (action, index, hash) in [(Action::InsertHeld, 0, 0), (Action::ShiftExtract, 4095, 0xFFF), (Action::QuickInsert, 36, 0)] {
            assert_eq!(pressed(button(action, index, hash)), Some((action, index, hash)));
        }
        assert_eq!(pressed(0), None);
        assert_eq!(pressed(-1), None);
    }

    #[test]
    fn extract_limits_follow_the_java_menu() {
        assert_eq!(extract_limit(Action::ExtractStack, 64, None), 64);
        assert_eq!(extract_limit(Action::ExtractHalf, 64, None), 32);
        assert_eq!(extract_limit(Action::ExtractHalf, 1, None), 1);
        assert_eq!(extract_limit(Action::ExtractStack, 64, Some((true, 60))), 4);
        assert_eq!(extract_limit(Action::ExtractHalf, 64, Some((true, 10))), 32);
        assert_eq!(extract_limit(Action::ExtractStack, 64, Some((false, 1))), 0);
        assert_eq!(extract_limit(Action::ShiftExtract, 16, Some((false, 1))), 16);
    }

    #[test]
    fn search_and_sort_match_the_java_screen() {
        let entries = vec![("Sand".to_owned(), 5), ("Glass".to_owned(), 90), ("Sandstone".to_owned(), 7)];
        assert_eq!(visible(&entries, "", false), vec![1, 2, 0]);
        assert_eq!(visible(&entries, "", true), vec![1, 0, 2]);
        assert_eq!(visible(&entries, " SAND ", false), vec![2, 0]);
        assert_eq!(max_scroll(0), 0);
        assert_eq!(max_scroll(36), 0);
        assert_eq!(max_scroll(37), 1);
        assert_eq!(grid_cell([8.0, 37.0]), Some(0));
        assert_eq!(grid_cell([7.0 + 8.0 * 18.0, 36.0 + 3.0 * 18.0]), Some(35));
        assert_eq!(grid_cell([170.0, 37.0]), None);
    }

    #[test]
    fn menu_slots_map_to_the_player_inventory() {
        assert_eq!(player_slot(0), None);
        assert_eq!(player_slot(1), Some(9));
        assert_eq!(player_slot(27), Some(35));
        assert_eq!(player_slot(28), Some(0));
        assert_eq!(player_slot(36), Some(8));
        assert_eq!(player_slot(37), None);
    }
}
