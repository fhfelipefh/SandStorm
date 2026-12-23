use crate::datapad_blueprints::{self as blueprints, STRUCTURES};
use crate::sys_quest::{QUESTS, Quest, Status};
use crate::sys_util as util;
use crate::ui2_canvas::{Canvas, trf};
use crate::ui_layout::{self as layout, CONSOLE, contains, wrap};
use mod_api::{
    BlocklessMenuStillValidEvent, ClientHost, LoopContext, MenuButtonClickEvent, MenuPart, MenuReplace,
    MenuScreenClickEvent, MenuScreenDrawEvent, MenuScreenEvent, MenuScreenTooltipEvent, Registrar, Screen, ServerHost,
    Text,
};
use mod_api::{
    HandlerThread, IPayloadContext, IPayloadHandler, MenuClosedEvent, PayloadBytes, PayloadDeclaration,
    PayloadDirection, PayloadHandleError, PayloadId, PayloadProtocol, ScreenKeyPressedPreEvent,
};
use std::collections::HashMap;
use std::sync::{Arc, LazyLock, Mutex};

pub const ROWS: usize = 8;
pub const CHAPTERS: u8 = 5;
pub const BLUEPRINT_TAB: u8 = CHAPTERS + 1;
pub const KEYS_CHANNEL: &str = "sandstorm:datapad_key";
const REACH: f64 = 8.0;

const DARK: u32 = 0xFF20_2020;
const BUTTON: u32 = 0xFF30_3840;
const WHITE: u32 = 0xFFFF_FFFF;
const DANGER: u32 = 0xFF7A_1212;
const CLEAR: [f32; 4] = [132.0, 3.0, 116.0, 12.0];
const CELL: f32 = 15.0;
const GRID: [f32; 2] = [12.0, 46.0];
const BACK: [f32; 4] = [8.0, 139.0, 50.0, 14.0];
const LOWER: [f32; 4] = [62.0, 139.0, 50.0, 14.0];
const HIGHER: [f32; 4] = [116.0, 139.0, 50.0, 14.0];
const PROJECT: [f32; 4] = [186.0, 139.0, 62.0, 14.0];

static VIEWERS: LazyLock<Mutex<HashMap<u128, i32>>> = LazyLock::new(Mutex::default);
static PRESSED: Mutex<Vec<(u128, i32)>> = Mutex::new(Vec::new());
static TYPED: Mutex<Vec<i32>> = Mutex::new(Vec::new());

#[derive(Clone, Debug, PartialEq)]
pub enum View {
    Datapad { chapter: u8, page: usize, statuses: String, linked: bool, holo: Option<usize> },
    Blueprints { ponder: Option<(usize, usize)>, holo: Option<usize> },
    Station { count: i32, online: String, energy: i64 },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Press {
    Show { chapter: u8, page: usize },
    Claim { chapter: u8, page: usize, row: usize },
    Strike,
    Refresh,
    Ponder { structure: usize, layer: usize },
    Project(usize),
    Clear(u8),
}

impl Press {
    pub fn id(self) -> i32 {
        let number = |value: usize| i32::try_from(value.min(999)).unwrap_or(0);
        match self {
            Press::Show { chapter, page } => 1000 + i32::from(chapter) * 100 + number(page).min(99),
            Press::Claim { chapter, page, row } => {
                100_000 + (i32::from(chapter) * 100 + number(page).min(99)) * 100 + number(row).min(99)
            }
            Press::Strike => 4001,
            Press::Refresh => 4002,
            Press::Ponder { structure, layer } => 5000 + number(structure) * 100 + number(layer).min(99),
            Press::Project(structure) => 6000 + number(structure),
            Press::Clear(chapter) => 6900 + i32::from(chapter),
        }
    }

    pub fn from_id(id: i32) -> Option<Self> {
        let chapter = |value: i32| u8::try_from(value).ok().filter(|chapter| (1..=BLUEPRINT_TAB).contains(chapter));
        let number = |value: i32| usize::try_from(value).ok();
        Some(match id {
            1000..2000 => Press::Show { chapter: chapter((id - 1000) / 100)?, page: number((id - 1000) % 100)? },
            4001 => Press::Strike,
            4002 => Press::Refresh,
            5000..6000 => Press::Ponder { structure: number((id - 5000) / 100)?, layer: number((id - 5000) % 100)? },
            6000..6900 => Press::Project(number(id - 6000)?),
            6900..7000 => Press::Clear(chapter(id - 6900)?),
            100_000..200_000 => {
                let view = (id - 100_000) / 100;
                Press::Claim { chapter: chapter(view / 100)?, page: number(view % 100)?, row: number(id % 100)? }
            }
            _ => return None,
        })
    }
}

pub fn chapter_quests(chapter: u8) -> Vec<(usize, &'static Quest)> {
    QUESTS.iter().enumerate().filter(|(_, quest)| quest.chapter == chapter).collect()
}

pub fn pages(entries: usize, size: usize) -> usize {
    entries.div_ceil(size).max(1)
}

pub fn status_code(status: Status) -> char {
    match status {
        Status::Claimed => 'C',
        Status::Ready => 'R',
        Status::Open => 'O',
        Status::Locked => 'L',
    }
}

fn status_of(statuses: &str, index: usize) -> char {
    statuses.chars().nth(index).unwrap_or('L')
}

pub fn encode(view: &View) -> Vec<u8> {
    match view {
        View::Datapad { chapter, page, statuses, linked, holo } => {
            format!("D\t{chapter}\t{page}\t{statuses}\t{}\t{}", u8::from(*linked), optional(*holo))
        }
        View::Blueprints { ponder, holo } => {
            let (structure, layer) = ponder.map_or((None, 0), |(structure, layer)| (Some(structure), layer));
            format!("B\t{}\t{layer}\t{}", optional(structure), optional(*holo))
        }
        View::Station { count, online, energy } => format!("S\t{count}\t{online}\t{energy}"),
    }
    .into_bytes()
}

pub fn decode(bytes: &[u8]) -> Option<View> {
    let text = std::str::from_utf8(bytes).ok()?;
    let head: Vec<&str> = text.split('\t').collect();
    Some(match head.as_slice() {
        ["B", structure, layer, holo] => {
            let layer = layer.parse().ok()?;
            let ponder = structure.parse().ok().filter(|index| *index < STRUCTURES.len()).map(|index| (index, layer));
            View::Blueprints { ponder, holo: holo.parse().ok() }
        }
        ["D", chapter, page, statuses, linked, holo] => View::Datapad {
            chapter: chapter.parse().ok()?,
            page: page.parse().ok()?,
            statuses: (*statuses).to_owned(),
            linked: *linked == "1",
            holo: holo.parse().ok(),
        },
        ["S", count, online, energy] => View::Station {
            count: count.parse().ok()?,
            online: (*online).to_owned(),
            energy: energy.parse().ok()?,
        },
        _ => return None,
    })
}

fn optional(value: Option<usize>) -> String {
    value.map_or_else(|| "-".to_owned(), |value| value.to_string())
}

fn tab(index: u8) -> [f32; 4] {
    [8.0 + f32::from(index) * 40.0, 18.0, 39.0, 12.0]
}

fn card(index: usize) -> [f32; 4] {
    [8.0, 34.0 + index as f32 * 17.0, 240.0, 16.0]
}

fn ponder_button(index: usize) -> [f32; 4] {
    [146.0, 36.0 + index as f32 * 17.0, 44.0, 12.0]
}

fn project_button(index: usize) -> [f32; 4] {
    [192.0, 36.0 + index as f32 * 17.0, 54.0, 12.0]
}

fn tabs_hit(at: [f32; 2]) -> Option<Press> {
    let index = (0..BLUEPRINT_TAB).find(|index| contains(tab(*index), at))?;
    Some(Press::Show { chapter: index + 1, page: 0 })
}

pub fn cells(structure: usize, layer: usize) -> Vec<([f32; 4], &'static str, u32)> {
    let Some(known) = STRUCTURES.get(structure) else { return Vec::new() };
    let Some(height) = known.layers().get(layer).copied() else { return Vec::new() };
    let west = known.parts.iter().map(|part| part.0[0]).min().unwrap_or(0);
    let north = known.parts.iter().map(|part| part.0[2]).min().unwrap_or(0);
    known
        .parts
        .iter()
        .filter(|part| part.0[1] == height)
        .map(|([x, _, z], block, color)| {
            let left = GRID[0] + (x - west) as f32 * CELL;
            let top = GRID[1] + (z - north) as f32 * CELL;
            ([left, top, CELL - 1.0, CELL - 1.0], *block, 0xFF00_0000 | color)
        })
        .collect()
}

fn row(index: usize) -> [f32; 4] {
    [8.0, 34.0 + index as f32 * 13.0, 240.0, 12.0]
}

fn claim_button(index: usize) -> [f32; 4] {
    [206.0, 34.0 + index as f32 * 13.0, 42.0, 12.0]
}

const PREVIOUS: [f32; 4] = [188.0, 141.0, 28.0, 12.0];
const NEXT: [f32; 4] = [220.0, 141.0, 28.0, 12.0];
const LEFT: [f32; 4] = [8.0, 90.0, 116.0, 14.0];
const RIGHT: [f32; 4] = [132.0, 90.0, 116.0, 14.0];

fn turn(at: [f32; 2], page: usize, count: usize) -> Option<usize> {
    if contains(PREVIOUS, at) && page > 0 {
        return Some(page - 1);
    }
    (contains(NEXT, at) && page + 1 < count).then_some(page + 1)
}

pub fn hit(view: &View, at: [f32; 2]) -> Option<Press> {
    match view {
        View::Datapad { chapter, page, statuses, holo, .. } => {
            let (chapter, page) = (*chapter, *page);
            if holo.is_some() && contains(CLEAR, at) {
                return Some(Press::Clear(chapter));
            }
            if let Some(press) = tabs_hit(at) {
                return Some(press);
            }
            let quests = chapter_quests(chapter);
            if let Some(page) = turn(at, page, pages(quests.len(), ROWS)) {
                return Some(Press::Show { chapter, page });
            }
            quests
                .iter()
                .skip(page * ROWS)
                .take(ROWS)
                .enumerate()
                .find(|(line, (index, _))| contains(claim_button(*line), at) && status_of(statuses, *index) == 'R')
                .map(|(line, _)| Press::Claim { chapter, page, row: line })
        }
        View::Blueprints { ponder: None, holo } => {
            if holo.is_some() && contains(CLEAR, at) {
                return Some(Press::Clear(BLUEPRINT_TAB));
            }
            if let Some(press) = tabs_hit(at) {
                return Some(press);
            }
            (0..STRUCTURES.len()).find_map(|index| {
                if contains(ponder_button(index), at) {
                    Some(Press::Ponder { structure: index, layer: 0 })
                } else if contains(project_button(index), at) {
                    Some(if *holo == Some(index) { Press::Clear(BLUEPRINT_TAB) } else { Press::Project(index) })
                } else {
                    None
                }
            })
        }
        View::Blueprints { ponder: Some((structure, layer)), holo } => {
            let (structure, layer) = (*structure, *layer);
            let count = STRUCTURES.get(structure)?.layers().len();
            if holo.is_some() && contains(CLEAR, at) {
                Some(Press::Clear(BLUEPRINT_TAB))
            } else if contains(BACK, at) {
                Some(Press::Show { chapter: BLUEPRINT_TAB, page: 0 })
            } else if contains(LOWER, at) && layer > 0 {
                Some(Press::Ponder { structure, layer: layer - 1 })
            } else if contains(HIGHER, at) && layer + 1 < count {
                Some(Press::Ponder { structure, layer: layer + 1 })
            } else {
                contains(PROJECT, at).then_some(Press::Project(structure))
            }
        }
        View::Station { .. } => {
            if contains(LEFT, at) {
                Some(Press::Strike)
            } else {
                contains(RIGHT, at).then_some(Press::Refresh)
            }
        }
    }
}

fn translated(host: &dyn ClientHost, key: &str) -> String {
    host.translate(key).unwrap_or_else(|| key.to_owned())
}

fn item_label(host: &dyn ClientHost, id: &str) -> String {
    let dotted = id.replace(':', ".");
    host.translate(&format!("item.{dotted}"))
        .or_else(|| host.translate(&format!("block.{dotted}")))
        .unwrap_or_else(|| id.split(':').next_back().unwrap_or(id).replace('_', " "))
}

fn clipped(event: &MenuScreenDrawEvent<'_>, text: &str, width: f32) -> String {
    let mut shown = text.to_owned();
    while !shown.is_empty() && event.draw.text_width(&shown) > width {
        shown.pop();
    }
    shown
}

fn draw_button(event: &mut MenuScreenDrawEvent<'_>, rect: [f32; 4], label: &str, color: u32) {
    let [x, y] = event.origin;
    event.draw.fill([x + rect[0], y + rect[1], rect[2], rect[3]], color);
    event.draw.text(label, [x + rect[0] + 4.0, y + rect[1] + 2.0], WHITE, false);
}

fn draw_line(event: &mut MenuScreenDrawEvent<'_>, at: [f32; 2], text: &str) {
    let [x, y] = event.origin;
    event.draw.text(text, [x + at[0], y + at[1]], DARK, false);
}

fn draw_meter(event: &mut MenuScreenDrawEvent<'_>, top: f32, value: i64, max: i64, color: u32) {
    let [x, y] = event.origin;
    event.draw.fill([x + 7.0, y + top - 1.0, 242.0, 7.0], DARK);
    event.draw.fill([x + 8.0, y + top, layout::filled(value, max, 240.0), 5.0], color);
}

fn draw_pages(event: &mut MenuScreenDrawEvent<'_>, page: usize, count: usize) {
    if count > 1 {
        draw_button(event, PREVIOUS, "<", BUTTON);
        draw_button(event, NEXT, ">", BUTTON);
        draw_line(event, [150.0, 143.0], &format!("{}/{count}", page + 1));
    }
}

fn draw_datapad(host: &dyn ClientHost, event: &mut MenuScreenDrawEvent<'_>, chapter: u8, page: usize, statuses: &str) {
    draw_tabs(host, event, chapter);
    let quests = chapter_quests(chapter);
    for (line, (index, quest)) in quests.iter().skip(page * ROWS).take(ROWS).enumerate() {
        let status = status_of(statuses, *index);
        let (color, badge) = match status {
            'C' => (0xFF2E_6B3A, "completed"),
            'R' => (0xFF9A_7A10, "ready"),
            'O' => (0xFF2F_4F70, "in_progress"),
            _ => (0xFF55_5555, "locked"),
        };
        let [left, top, width, height] = row(line);
        let [x, y] = event.origin;
        event.draw.fill([x + left, y + top, width, height], color);
        let title = clipped(event, &translated(host, &quest.title_key()), 165.0);
        event.draw.text(&title, [x + left + 3.0, y + top + 2.0], WHITE, false);
        if status == 'R' {
            draw_button(event, claim_button(line), &translated(host, "gui.sandstorm.hz.datapad.claim"), 0xFF1E_8E3E);
        } else {
            let text = translated(host, &format!("gui.sandstorm.datapad.status.{badge}"));
            let mut canvas = Canvas { draw: &mut *event.draw, origin: event.origin };
            canvas.fit(&text, [left + 172.0, top + 2.0], 66.0, WHITE);
        }
    }
    let name = translated(host, &format!("gui.sandstorm.datapad.chapter.{chapter}"));
    let mut canvas = Canvas { draw: &mut *event.draw, origin: event.origin };
    canvas.fit(&name, [8.0, 138.0], 138.0, DARK);
    canvas.fit(&translated(host, "gui.sandstorm.datapad.shortcut_hint"), [8.0, 147.0], 138.0, DARK);
    draw_pages(event, page, pages(quests.len(), ROWS));
}

fn draw_tabs(host: &dyn ClientHost, event: &mut MenuScreenDrawEvent<'_>, chapter: u8) {
    for index in 0..BLUEPRINT_TAB {
        let color = if index + 1 == chapter { 0xFF8A_5A20 } else { BUTTON };
        let name = translated(host, &format!("gui.sandstorm.datapad.tab.{}", index + 1));
        let [left, top, width, _] = tab(index);
        let mut canvas = Canvas { draw: &mut *event.draw, origin: event.origin };
        canvas.fill(tab(index), color);
        canvas.centered(&name, [left + width / 2.0, top + 2.0], width - 2.0, WHITE);
    }
}

fn draw_fitted(event: &mut MenuScreenDrawEvent<'_>, rect: [f32; 4], label: &str, color: u32) {
    let mut canvas = Canvas { draw: &mut *event.draw, origin: event.origin };
    canvas.fill(rect, color);
    canvas.centered(label, [rect[0] + rect[2] / 2.0, rect[1] + 2.0], rect[2] - 4.0, WHITE);
}

fn draw_blueprints(host: &dyn ClientHost, event: &mut MenuScreenDrawEvent<'_>, holo: Option<usize>) {
    draw_tabs(host, event, BLUEPRINT_TAB);
    for (index, structure) in STRUCTURES.iter().enumerate() {
        let active = holo == Some(index);
        let [left, top, width, height] = card(index);
        let [x, y] = event.origin;
        event.draw.fill([x + left, y + top, width, height], if active { 0xFF0D_4A2C } else { 0xFF1B_3044 });
        let title = translated(host, &format!("multiblock.sandstorm.{}.title", structure.key));
        let mut canvas = Canvas { draw: &mut *event.draw, origin: event.origin };
        canvas.fit(&title, [left + 3.0, top + 4.0], 132.0, WHITE);
        let ponder = translated(host, "gui.sandstorm.datapad.multiblock.ponder_btn");
        draw_fitted(event, ponder_button(index), &ponder, 0xFF00_5B66);
        let key = if active { "clear_btn" } else { "project_btn" };
        let label = translated(host, &format!("gui.sandstorm.datapad.multiblock.{key}"));
        draw_fitted(event, project_button(index), &label, if active { DANGER } else { 0xFF1E_6E3E });
    }
    let name = translated(host, "gui.sandstorm.datapad.chapter.6");
    let mut canvas = Canvas { draw: &mut *event.draw, origin: event.origin };
    canvas.fit(&name, [8.0, 143.0], 240.0, DARK);
}

fn draw_ponder(host: &dyn ClientHost, event: &mut MenuScreenDrawEvent<'_>, structure: usize, layer: usize) {
    let Some(known) = STRUCTURES.get(structure) else { return };
    let title = translated(host, &format!("multiblock.sandstorm.{}.title", known.key));
    let count = known.layers().len();
    let mut canvas = Canvas { draw: &mut *event.draw, origin: event.origin };
    canvas.fit(&title, [8.0, 20.0], 190.0, DARK);
    canvas.fit(&format!("Y {}/{count}", layer + 1), [212.0, 20.0], 36.0, DARK);
    canvas.fit("N ^", [GRID[0], 34.0], 40.0, DARK);
    let parts = cells(structure, layer);
    let mut listed: Vec<(&str, u32, usize)> = Vec::new();
    for (rect, block, color) in &parts {
        canvas.fill(*rect, *color);
        match listed.iter_mut().find(|entry| entry.0 == *block) {
            Some(entry) => entry.2 += 1,
            None => listed.push((block, *color, 1)),
        }
    }
    for (line, (block, color, amount)) in listed.iter().enumerate() {
        let top = 46.0 + line as f32 * 12.0;
        canvas.fill([94.0, top, 8.0, 8.0], *color);
        let name = item_label(host, block);
        canvas.fit(&format!("{amount}x {name}"), [106.0, top], 142.0, DARK);
    }
    canvas.fit(&translated(host, "gui.sandstorm.datapad.multiblock.ponder_hint"), [8.0, 127.0], 240.0, DARK);
    for (rect, key) in [(BACK, "ponder_close"), (LOWER, "ponder_prev"), (HIGHER, "ponder_next"), (PROJECT, "ponder_project")]
    {
        let label = translated(host, &format!("gui.sandstorm.datapad.multiblock.{key}"));
        draw_fitted(event, rect, &label, BUTTON);
    }
}

fn draw_clear(host: &dyn ClientHost, event: &mut MenuScreenDrawEvent<'_>) {
    let label = translated(host, "gui.sandstorm.datapad.multiblock.clear_header_btn");
    draw_fitted(event, CLEAR, &label, DANGER);
}

fn draw_link(host: &dyn ClientHost, event: &mut MenuScreenDrawEvent<'_>, linked: bool) {
    let (key, color) = if linked {
        ("gui.sandstorm.datapad.status_online", 0xFF1B_5E20)
    } else {
        ("gui.sandstorm.datapad.status_offline", 0xFF8A_4B00)
    };
    let mut canvas = Canvas { draw: &mut *event.draw, origin: event.origin };
    canvas.fit(&translated(host, key), [132.0, 6.0], 116.0, color);
}

fn draw_view(host: &dyn ClientHost, event: &mut MenuScreenDrawEvent<'_>, view: &View) {
    match view {
        View::Datapad { chapter, page, statuses, linked, holo } => {
            if holo.is_some() {
                draw_clear(host, event);
            } else {
                draw_link(host, event, *linked);
            }
            draw_datapad(host, event, *chapter, *page, statuses);
        }
        View::Blueprints { ponder, holo } => {
            match ponder {
                Some((structure, layer)) => draw_ponder(host, event, *structure, *layer),
                None => draw_blueprints(host, event, *holo),
            }
            if holo.is_some() {
                draw_clear(host, event);
            }
        }
        View::Station { count, online, energy } => {
            draw_line(event, [8.0, 24.0], &trf(host, "gui.sandstorm.hz.station.satellites", &[count.to_string()]));
            for (line, text) in wrap(online, 40).iter().take(3).enumerate() {
                draw_line(event, [8.0, 36.0 + line as f32 * 10.0], text);
            }
            let max = crate::sys_satellite::STATION_PLANT.capacity;
            let args = [energy.to_string(), max.to_string()];
            draw_line(event, [8.0, 68.0], &trf(host, "gui.sandstorm.hz.station.energy", &args));
            draw_meter(event, 79.0, *energy, max, 0xFFE0_8A1E);
            draw_button(event, LEFT, &translated(host, "gui.sandstorm.hz.station.strike"), 0xFF8E_2A1E);
            draw_button(event, RIGHT, &translated(host, "gui.sandstorm.hz.station.refresh"), BUTTON);
        }
    }
}

pub fn blocker(quest: &Quest, status: char) -> Option<&'static str> {
    match status {
        'L' => Some("gui.sandstorm.datapad.tooltip.prereqs_missing"),
        'O' if quest.condition.is_some() => Some("gui.sandstorm.datapad.tooltip.condition_missing"),
        'O' => Some("gui.sandstorm.datapad.tooltip.item_missing"),
        _ => None,
    }
}

fn quest_tooltip(host: &dyn ClientHost, quest: &Quest, status: char) -> Vec<String> {
    let mut lines = wrap(&translated(host, &quest.title_key()), 50);
    lines.extend(wrap(&translated(host, &quest.task_key()), 50));
    lines.extend(wrap(&translated(host, &format!("quest.sandstorm.{}.note", quest.id)), 50));
    let args = [quest.count.to_string(), item_label(host, quest.reward)];
    lines.extend(wrap(&trf(host, "gui.sandstorm.hz.datapad.reward", &args), 50));
    if let Some(key) = blocker(quest, status) {
        lines.push(translated(host, key));
    }
    lines
}

fn structure_tooltip(host: &dyn ClientHost, index: usize) -> Vec<String> {
    let structure = &STRUCTURES[index];
    let mut lines = wrap(&translated(host, &format!("multiblock.sandstorm.{}.title", structure.key)), 50);
    lines.extend(wrap(&translated(host, &format!("multiblock.sandstorm.{}.desc", structure.key)), 50));
    for (block, amount) in structure.materials() {
        lines.extend(wrap(&format!("{amount}x {}", item_label(host, block)), 50));
    }
    lines
}

fn tooltip(host: &dyn ClientHost, view: &View, at: [f32; 2]) -> Vec<String> {
    match view {
        View::Datapad { chapter, page, statuses, .. } => chapter_quests(*chapter)
            .iter()
            .skip(page * ROWS)
            .take(ROWS)
            .enumerate()
            .find(|(line, _)| contains(row(*line), at))
            .map(|(_, (index, quest))| quest_tooltip(host, quest, status_of(statuses, *index)))
            .unwrap_or_default(),
        View::Blueprints { ponder: None, .. } => (0..STRUCTURES.len())
            .find(|index| contains(card(*index), at))
            .map(|index| structure_tooltip(host, index))
            .unwrap_or_default(),
        View::Blueprints { ponder: Some((structure, layer)), .. } => cells(*structure, *layer)
            .into_iter()
            .find(|(rect, _, _)| contains(*rect, at))
            .map(|(_, block, _)| wrap(&item_label(host, block), 50))
            .unwrap_or_default(),
        _ => Vec::new(),
    }
}

fn current(host: &dyn ClientHost) -> Option<View> {
    host.screen_extra_data().and_then(|bytes| decode(&bytes))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Console {
    Datapad { chapter: Option<u8>, page: usize },
    Blueprints { ponder: Option<(usize, usize)> },
    Station,
}

impl Console {
    fn block(self) -> Option<&'static str> {
        match self {
            Console::Datapad { .. } | Console::Blueprints { .. } => None,
            Console::Station => Some(crate::sys_satellite::GROUND_STATION),
        }
    }

    fn title(self) -> Text {
        match self.block() {
            Some(block) => util::key(&format!("block.{}", block.replace(':', "."))),
            None => Text::literal("I.A.T.I. // ARRAKIS-IX"),
        }
    }

    fn view(self, host: &mut dyn ServerHost, player: u128, pos: Option<[i32; 3]>) -> Option<View> {
        match self {
            Console::Datapad { chapter, page } => {
                let (statuses, focus) = crate::sys_quest::ui_statuses(host, player)?;
                let chapter = chapter.unwrap_or(focus);
                let page = page.min(pages(chapter_quests(chapter).len(), ROWS) - 1);
                let linked = crate::sys_satellite::linked(host);
                Some(View::Datapad { chapter, page, statuses, linked, holo: blueprints::active(player) })
            }
            Console::Blueprints { ponder } => Some(View::Blueprints { ponder, holo: blueprints::active(player) }),
            Console::Station => {
                let (count, online, energy) = crate::sys_satellite::ui_state(host, pos?);
                Some(View::Station { count, online, energy })
            }
        }
    }
}

fn menu_key(host: &dyn ServerHost) -> Option<mod_api::MenuKey> {
    host.menu_keys().into_iter().find(|key| key.id(host) == CONSOLE)
}

fn show(host: &mut dyn ServerHost, player: u128, console: Console, pos: Option<[i32; 3]>, replace: MenuReplace) -> bool {
    let Some(view) = console.view(host, player, pos) else { return false };
    let Some(key) = menu_key(host) else { return false };
    let Some(handle) = host.player(player) else { return false };
    let Ok(Some(window)) = handle.open_mod_menu(host, key, console.title(), encode(&view), pos, replace) else {
        return false;
    };
    if console.block().is_none() {
        crate::more_common::lock(&VIEWERS).insert(player, window);
    }
    true
}

pub fn open(host: &mut dyn ServerHost, player: u128, console: Console, pos: Option<[i32; 3]>) -> bool {
    show(host, player, console, pos, MenuReplace::CloseFirst)
}

fn block_at(host: &mut dyn ServerHost, pos: [i32; 3]) -> Option<String> {
    let dimension = host.dimension();
    let level = host.level(dimension)?;
    util::block_id(host, level, pos)
}

pub fn within_reach(eye: [f64; 3], pos: [i32; 3]) -> bool {
    let distance: f64 = (0..3).map(|axis| (eye[axis] - f64::from(pos[axis]) - 0.5).powi(2)).sum();
    distance <= REACH * REACH
}

fn pressed(host: &mut dyn ServerHost, player: u128, press: Press, pos: Option<[i32; 3]>) -> Option<Console> {
    match (press, pos) {
        (Press::Show { chapter: BLUEPRINT_TAB, .. }, None) => Some(Console::Blueprints { ponder: None }),
        (Press::Show { chapter, page }, None) => Some(Console::Datapad { chapter: Some(chapter), page }),
        (Press::Ponder { structure, layer }, None) => {
            let count = STRUCTURES.get(structure)?.layers().len();
            Some(Console::Blueprints { ponder: Some((structure, layer.min(count - 1))) })
        }
        (Press::Project(structure), None) => {
            blueprints::project(host, player, structure)?;
            host.close_menu(player);
            None
        }
        (Press::Clear(BLUEPRINT_TAB), None) => {
            blueprints::clear(host, player);
            Some(Console::Blueprints { ponder: None })
        }
        (Press::Clear(chapter), None) => {
            blueprints::clear(host, player);
            Some(Console::Datapad { chapter: Some(chapter), page: 0 })
        }
        (Press::Claim { chapter, page, row }, None) => {
            if let Some((_, quest)) = chapter_quests(chapter).get(page * ROWS + row) {
                crate::sys_quest::claim(host, player, quest.id);
            }
            Some(Console::Datapad { chapter: Some(chapter), page })
        }
        (_, Some(pos)) => {
            let found = block_at(host, pos)?;
            let console = match press {
                Press::Strike | Press::Refresh => Console::Station,
                _ => return None,
            };
            if console.block() != Some(found.as_str()) {
                return None;
            }
            match press {
                Press::Strike => crate::sys_satellite::strike(host, player, pos),
                _ => {}
            }
            Some(console)
        }
        _ => None,
    }
}

pub fn shortcut(view: &View, key: &str) -> Option<Press> {
    let (chapter, holo) = match view {
        View::Datapad { chapter, holo, .. } => (*chapter, *holo),
        View::Blueprints { holo, .. } => (BLUEPRINT_TAB, *holo),
        View::Station { .. } => return None,
    };
    if let Some(number) = key.strip_prefix("key.keyboard.").and_then(|name| name.parse::<u8>().ok())
        && (1..=BLUEPRINT_TAB).contains(&number)
    {
        return Some(Press::Show { chapter: number, page: 0 });
    }
    if key == "key.keyboard.h" {
        return holo.map(|_| Press::Clear(chapter));
    }
    match view {
        View::Datapad { statuses, .. }
            if matches!(key, "key.keyboard.r" | "key.keyboard.enter" | "key.keyboard.space") =>
        {
            std::iter::once(chapter).chain(1..=CHAPTERS).find_map(|chapter| {
                let at = chapter_quests(chapter).iter().position(|(index, _)| status_of(statuses, *index) == 'R')?;
                Some(Press::Claim { chapter, page: at / ROWS, row: at % ROWS })
            })
        }
        View::Blueprints { ponder: Some((structure, layer)), .. } => match key {
            "key.keyboard.escape" => Some(Press::Show { chapter: BLUEPRINT_TAB, page: 0 }),
            "key.keyboard.left" => Some(Press::Ponder { structure: *structure, layer: layer.saturating_sub(1) }),
            "key.keyboard.right" => Some(Press::Ponder { structure: *structure, layer: layer + 1 }),
            _ => None,
        },
        _ => None,
    }
}

pub fn key_pressed(host: &dyn ClientHost, event: &ScreenKeyPressedPreEvent<'_>) -> bool {
    if event.screen.menu != Some(CONSOLE) {
        return false;
    }
    let Some(press) = current(host).and_then(|view| shortcut(&view, event.key)) else { return false };
    if !event.repeat {
        crate::more_common::lock(&TYPED).push(press.id());
    }
    true
}

pub fn client_tick(host: &mut dyn ClientHost) {
    let typed = std::mem::take(&mut *crate::more_common::lock(&TYPED));
    for id in typed {
        let payload = PayloadBytes(id.to_le_bytes().to_vec());
        let _ = host.send_payload_to_server(&PayloadId(KEYS_CHANNEL.to_string()), payload);
    }
}

pub fn tick(host: &mut dyn ServerHost) {
    let pressed_keys = std::mem::take(&mut *crate::more_common::lock(&PRESSED));
    for (player, id) in pressed_keys {
        if !crate::more_common::lock(&VIEWERS).contains_key(&player) {
            continue;
        }
        let Some(press) = Press::from_id(id) else { continue };
        if let Some(console) = pressed(host, player, press, None) {
            show(host, player, console, None, MenuReplace::InPlace);
        }
    }
}

pub fn closed(event: &MenuClosedEvent) {
    let mut viewers = crate::more_common::lock(&VIEWERS);
    if viewers.get(&event.uuid) == Some(&event.window) {
        viewers.remove(&event.uuid);
    }
}

pub fn reset() {
    crate::more_common::lock(&VIEWERS).clear();
    crate::more_common::lock(&PRESSED).clear();
}

struct Receiver;

impl IPayloadHandler for Receiver {
    fn handle(&self, payload: PayloadBytes, context: &mut dyn IPayloadContext) -> Result<(), PayloadHandleError> {
        if let (Ok(player), Ok(bytes)) = (context.player(), <[u8; 4]>::try_from(payload.0.as_slice())) {
            crate::more_common::lock(&PRESSED).push((player.uuid(), i32::from_le_bytes(bytes)));
        }
        Ok(())
    }
}

struct ConsolePart;

#[mod_api::horizon_part]
impl MenuPart for ConsolePart {
    fn menu_screen(&self, _: &dyn ClientHost, _: &mut MenuScreenEvent<'_>) -> Option<Screen> {
        Some(layout::console_screen())
    }

    fn menu_screen_draw(&self, host: &dyn ClientHost, event: &mut MenuScreenDrawEvent<'_>) {
        if let Some(view) = current(host) {
            draw_view(host, event, &view);
        }
    }

    fn menu_screen_click(&self, host: &dyn ClientHost, event: &mut MenuScreenClickEvent<'_>) -> Option<i32> {
        if event.right {
            return None;
        }
        current(host).and_then(|view| hit(&view, event.at)).map(Press::id)
    }

    fn menu_screen_tooltip(&self, host: &dyn ClientHost, event: &mut MenuScreenTooltipEvent<'_>) {
        if let Some(view) = current(host) {
            event.lines.extend(tooltip(host, &view, event.at));
        }
    }

    fn menu_button_click(&self, host: &mut dyn ServerHost, event: &mut MenuButtonClickEvent<'_>) {
        let (player, pos) = (event.context.player, event.context.pos);
        let Some(press) = Press::from_id(event.context.id) else { return };
        if let Some(console) = pressed(host, player, press, pos) {
            show(host, player, console, pos, MenuReplace::InPlace);
        }
    }

    fn blockless_menu_still_valid(&self, _: &dyn LoopContext, event: &mut BlocklessMenuStillValidEvent<'_>) {
        if event.pos.is_some_and(|pos| !within_reach(event.eye, pos)) {
            event.valid = false;
        }
    }
}

pub fn register(r: &mut dyn Registrar) {
    r.menu_part(CONSOLE, ConsolePart);
    let declaration = PayloadDeclaration::new(
        PayloadId(KEYS_CHANNEL.to_string()),
        "1".to_string(),
        PayloadProtocol::Play,
        PayloadDirection::ToServer,
        true,
        HandlerThread::Main,
    );
    r.add_payload(declaration, Some(Arc::new(Receiver)), None);
}

#[cfg(test)]
mod ui_console_rules {
    use super::*;

    #[test]
    fn every_press_round_trips_through_its_button_id() {
        let presses = [
            Press::Show { chapter: 1, page: 0 },
            Press::Show { chapter: 5, page: 3 },
            Press::Claim { chapter: 5, page: 3, row: 7 },
            Press::Strike,
            Press::Refresh,
            Press::Show { chapter: BLUEPRINT_TAB, page: 0 },
            Press::Ponder { structure: 5, layer: 3 },
            Press::Project(5),
            Press::Clear(2),
            Press::Clear(BLUEPRINT_TAB),
        ];
        for press in presses {
            assert_eq!(Press::from_id(press.id()), Some(press));
        }
        assert_eq!(Press::from_id(0), None);
        assert_eq!(Press::from_id(1900), None);
        assert_eq!(Press::from_id(-5), None);
    }

    #[test]
    fn views_round_trip_through_the_menu_data() {
        let views = [
            View::Datapad { chapter: 2, page: 1, statuses: "CROL".to_owned(), linked: true, holo: Some(3) },
            View::Blueprints { ponder: Some((1, 2)), holo: None },
            View::Blueprints { ponder: None, holo: Some(0) },
            View::Station { count: 0, online: String::new(), energy: 20_000 },
        ];
        for view in views {
            assert_eq!(decode(&encode(&view)), Some(view));
        }
        assert_eq!(decode(b"?"), None);
    }

    #[test]
    fn only_ready_quests_offer_a_claim_and_every_quest_has_a_row() {
        let mut statuses = "L".repeat(QUESTS.len());
        let at = [claim_button(0)[0] + 1.0, claim_button(0)[1] + 1.0];
        let view = View::Datapad { chapter: 1, page: 0, statuses: statuses.clone(), linked: false, holo: None };
        assert_eq!(hit(&view, at), None);
        statuses.replace_range(0..1, "R");
        let view = View::Datapad { chapter: 1, page: 0, statuses, linked: false, holo: None };
        assert_eq!(hit(&view, at), Some(Press::Claim { chapter: 1, page: 0, row: 0 }));
        let listed: usize = (1..=CHAPTERS).map(|chapter| chapter_quests(chapter).len()).sum();
        assert_eq!(listed, QUESTS.len());
    }

    #[test]
    fn the_blueprint_tab_ponders_projects_and_dismisses() {
        let list = View::Blueprints { ponder: None, holo: Some(1) };
        let middle = |rect: [f32; 4]| [rect[0] + 1.0, rect[1] + 1.0];
        assert_eq!(hit(&list, middle(ponder_button(2))), Some(Press::Ponder { structure: 2, layer: 0 }));
        assert_eq!(hit(&list, middle(project_button(0))), Some(Press::Project(0)));
        assert_eq!(hit(&list, middle(project_button(1))), Some(Press::Clear(BLUEPRINT_TAB)));
        assert_eq!(hit(&list, middle(tab(0))), Some(Press::Show { chapter: 1, page: 0 }));
        for (structure, known) in STRUCTURES.iter().enumerate() {
            let shown: usize = (0..known.layers().len()).map(|layer| cells(structure, layer).len()).sum();
            assert_eq!(shown, known.parts.len());
            for layer in 0..known.layers().len() {
                for (rect, _, _) in cells(structure, layer) {
                    assert!(rect[0] + rect[2] < 94.0 && rect[1] + rect[3] < 127.0, "{}", known.id);
                }
            }
        }
    }

    #[test]
    fn keys_claim_switch_tabs_and_turn_layers() {
        let mut statuses = "L".repeat(QUESTS.len());
        statuses.replace_range(0..1, "R");
        let view = View::Datapad { chapter: 1, page: 0, statuses, linked: false, holo: None };
        assert_eq!(shortcut(&view, "key.keyboard.r"), Some(Press::Claim { chapter: 1, page: 0, row: 0 }));
        let View::Datapad { statuses, .. } = &view else { unreachable!() };
        let elsewhere = View::Datapad { chapter: 3, page: 0, statuses: statuses.clone(), linked: false, holo: None };
        assert_eq!(shortcut(&elsewhere, "key.keyboard.r"), Some(Press::Claim { chapter: 1, page: 0, row: 0 }));
        assert_eq!(shortcut(&view, "key.keyboard.6"), Some(Press::Show { chapter: 6, page: 0 }));
        assert_eq!(shortcut(&view, "key.keyboard.h"), None);
        assert_eq!(shortcut(&view, "key.keyboard.escape"), None);
        let ponder = View::Blueprints { ponder: Some((1, 1)), holo: Some(1) };
        assert_eq!(shortcut(&ponder, "key.keyboard.right"), Some(Press::Ponder { structure: 1, layer: 2 }));
        assert_eq!(shortcut(&ponder, "key.keyboard.h"), Some(Press::Clear(BLUEPRINT_TAB)));
        assert_eq!(shortcut(&ponder, "key.keyboard.escape"), Some(Press::Show { chapter: 6, page: 0 }));
    }

    #[test]
    fn distant_players_lose_block_consoles() {
        assert!(within_reach([0.5, 65.6, 0.5], [0, 64, 0]));
        assert!(!within_reach([20.0, 65.6, 0.5], [0, 64, 0]));
    }
}
