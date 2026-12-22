use crate::sys_quest::{QUESTS, Quest, Status};
use crate::sys_util as util;
use crate::ui2_canvas::trf;
use crate::ui_layout::{self as layout, CONSOLE, contains, wrap};
use mod_api::{
    BlocklessMenuStillValidEvent, ClientHost, Identifier, LoopContext, MenuButtonClickEvent, MenuPart, MenuReplace,
    MenuScreenClickEvent, MenuScreenDrawEvent, MenuScreenEvent, MenuScreenTooltipEvent, Registrar, Screen, ServerHost,
    Text,
};

pub const ROWS: usize = 8;
pub const COLUMNS: usize = 9;
pub const PAGE: usize = 45;
pub const CHAPTERS: u8 = 5;
const REACH: f64 = 8.0;

const DARK: u32 = 0xFF20_2020;
const BUTTON: u32 = 0xFF30_3840;
const WHITE: u32 = 0xFFFF_FFFF;

#[derive(Clone, Debug, PartialEq)]
pub enum View {
    Datapad { chapter: u8, page: usize, statuses: String },
    Terminal { page: usize, total: usize, entries: Vec<(String, i64)> },
    Pod { energy: i32, nutrients: i32, ready: bool },
    Station { count: i32, online: String, energy: i64 },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Press {
    Show { chapter: u8, page: usize },
    Claim { chapter: u8, page: usize, row: usize },
    Page(usize),
    Take(usize),
    Activate,
    Transfer,
    Strike,
    Refresh,
}

impl Press {
    pub fn id(self) -> i32 {
        let number = |value: usize| i32::try_from(value.min(999)).unwrap_or(0);
        match self {
            Press::Show { chapter, page } => 1000 + i32::from(chapter) * 100 + number(page).min(99),
            Press::Claim { chapter, page, row } => {
                100_000 + (i32::from(chapter) * 100 + number(page).min(99)) * 100 + number(row).min(99)
            }
            Press::Page(page) => 2000 + number(page),
            Press::Take(index) => 200_000 + i32::try_from(index).unwrap_or(0),
            Press::Activate => 3001,
            Press::Transfer => 3002,
            Press::Strike => 4001,
            Press::Refresh => 4002,
        }
    }

    pub fn from_id(id: i32) -> Option<Self> {
        let chapter = |value: i32| u8::try_from(value).ok().filter(|chapter| (1..=CHAPTERS).contains(chapter));
        let number = |value: i32| usize::try_from(value).ok();
        Some(match id {
            1000..2000 => Press::Show { chapter: chapter((id - 1000) / 100)?, page: number((id - 1000) % 100)? },
            2000..=3000 => Press::Page(number(id - 2000)?),
            3001 => Press::Activate,
            3002 => Press::Transfer,
            4001 => Press::Strike,
            4002 => Press::Refresh,
            100_000..200_000 => {
                let view = (id - 100_000) / 100;
                Press::Claim { chapter: chapter(view / 100)?, page: number(view % 100)?, row: number(id % 100)? }
            }
            200_000.. => Press::Take(number(id - 200_000)?),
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
        View::Datapad { chapter, page, statuses } => format!("D\t{chapter}\t{page}\t{statuses}"),
        View::Terminal { page, total, entries } => {
            let mut text = format!("T\t{page}\t{total}");
            for (item, count) in entries {
                text.push_str(&format!("\n{item}\t{count}"));
            }
            text
        }
        View::Pod { energy, nutrients, ready } => format!("P\t{energy}\t{nutrients}\t{}", u8::from(*ready)),
        View::Station { count, online, energy } => format!("S\t{count}\t{online}\t{energy}"),
    }
    .into_bytes()
}

pub fn decode(bytes: &[u8]) -> Option<View> {
    let text = std::str::from_utf8(bytes).ok()?;
    let mut lines = text.split('\n');
    let head: Vec<&str> = lines.next()?.split('\t').collect();
    Some(match head.as_slice() {
        ["D", chapter, page, statuses] => View::Datapad {
            chapter: chapter.parse().ok()?,
            page: page.parse().ok()?,
            statuses: (*statuses).to_owned(),
        },
        ["T", page, total] => View::Terminal {
            page: page.parse().ok()?,
            total: total.parse().ok()?,
            entries: lines
                .filter_map(|line| {
                    let (item, count) = line.split_once('\t')?;
                    Some((item.to_owned(), count.parse().ok()?))
                })
                .collect(),
        },
        ["P", energy, nutrients, ready] => View::Pod {
            energy: energy.parse().ok()?,
            nutrients: nutrients.parse().ok()?,
            ready: *ready == "1",
        },
        ["S", count, online, energy] => View::Station {
            count: count.parse().ok()?,
            online: (*online).to_owned(),
            energy: energy.parse().ok()?,
        },
        _ => return None,
    })
}

fn tab(index: u8) -> [f32; 4] {
    [8.0 + f32::from(index) * 30.0, 18.0, 28.0, 12.0]
}

fn row(index: usize) -> [f32; 4] {
    [8.0, 34.0 + index as f32 * 13.0, 240.0, 12.0]
}

fn claim_button(index: usize) -> [f32; 4] {
    [206.0, 34.0 + index as f32 * 13.0, 42.0, 12.0]
}

fn cell(index: usize) -> [f32; 4] {
    [47.0 + (index % COLUMNS) as f32 * 18.0, 20.0 + (index / COLUMNS) as f32 * 18.0, 18.0, 18.0]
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
        View::Datapad { chapter, page, statuses } => {
            let (chapter, page) = (*chapter, *page);
            if let Some(index) = (0..CHAPTERS).find(|index| contains(tab(*index), at)) {
                return Some(Press::Show { chapter: index + 1, page: 0 });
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
        View::Terminal { page, total, entries } => turn(at, *page, pages(*total, PAGE)).map(Press::Page).or_else(|| {
            (0..entries.len()).find(|index| contains(cell(*index), at)).map(|index| Press::Take(page * PAGE + index))
        }),
        View::Pod { .. } => {
            if contains(LEFT, at) {
                Some(Press::Activate)
            } else {
                contains(RIGHT, at).then_some(Press::Transfer)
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

pub fn short_count(count: i64) -> String {
    match count {
        ..1000 => count.to_string(),
        1000..1_000_000 => format!("{}K", count / 1000),
        _ => format!("{}M", count / 1_000_000),
    }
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
    for index in 0..CHAPTERS {
        let color = if index + 1 == chapter { 0xFF8A_5A20 } else { BUTTON };
        let name = trf(host, "gui.sandstorm.hz.datapad.chapter", &[(index + 1).to_string()]);
        draw_button(event, tab(index), &name, color);
    }
    let quests = chapter_quests(chapter);
    for (line, (index, quest)) in quests.iter().skip(page * ROWS).take(ROWS).enumerate() {
        let status = status_of(statuses, *index);
        let color = match status {
            'C' => 0xFF2E_6B3A,
            'R' => 0xFF9A_7A10,
            'O' => 0xFF2F_4F70,
            _ => 0xFF55_5555,
        };
        let [left, top, width, height] = row(line);
        let [x, y] = event.origin;
        event.draw.fill([x + left, y + top, width, height], color);
        let title = clipped(event, &translated(host, &quest.title_key()), 190.0);
        event.draw.text(&title, [x + left + 3.0, y + top + 2.0], WHITE, false);
        match status {
            'R' => draw_button(event, claim_button(line), &translated(host, "gui.sandstorm.hz.datapad.claim"), 0xFF1E_8E3E),
            'C' => event.draw.text(&translated(host, "gui.sandstorm.hz.datapad.done"), [x + 214.0, y + top + 2.0], WHITE, false),
            'L' => event.draw.text(&translated(host, "gui.sandstorm.hz.datapad.locked"), [x + 210.0, y + top + 2.0], WHITE, false),
            _ => {}
        }
    }
    draw_pages(event, page, pages(quests.len(), ROWS));
}

fn draw_view(host: &dyn ClientHost, event: &mut MenuScreenDrawEvent<'_>, view: &View) {
    match view {
        View::Datapad { chapter, page, statuses } => draw_datapad(host, event, *chapter, *page, statuses),
        View::Terminal { page, total, entries } => {
            let [x, y] = event.origin;
            for index in 0..PAGE {
                let [left, top, _, _] = cell(index);
                event.draw.fill([x + left, y + top, 17.0, 17.0], 0xFF8B_8B8B);
            }
            for (index, (item, count)) in entries.iter().enumerate() {
                let [left, top, _, _] = cell(index);
                if let Some(key) = Identifier::parse(item).ok().and_then(|id| host.item_key(&id)) {
                    event.draw.item(key, [x + left, y + top], 16.0);
                }
                let text = short_count(*count);
                event.draw.text_scaled(&text, [x + left + 1.0, y + top + 11.0], WHITE, true, 0.5);
            }
            draw_line(event, [8.0, 118.0], &trf(host, "gui.sandstorm.hz.terminal.types", &[total.to_string()]));
            draw_line(event, [8.0, 130.0], &translated(host, "gui.sandstorm.hz.terminal.hint"));
            draw_pages(event, *page, pages(*total, PAGE));
        }
        View::Pod { energy, nutrients, ready } => {
            draw_line(event, [8.0, 24.0], &trf(host, "gui.sandstorm.hz.pod.energy", &[energy.to_string()]));
            draw_meter(event, 35.0, i64::from(*energy), i64::from(crate::sys_clone::MAX_ENERGY), 0xFFE0_8A1E);
            draw_line(event, [8.0, 46.0], &trf(host, "gui.sandstorm.hz.pod.nutrients", &[nutrients.to_string()]));
            draw_meter(event, 57.0, i64::from(*nutrients), 100, 0xFF3F_BF5F);
            let state = if *ready { "gui.sandstorm.hz.pod.ready" } else { "gui.sandstorm.hz.pod.empty" };
            draw_line(event, [8.0, 70.0], &translated(host, state));
            draw_button(event, LEFT, &translated(host, "gui.sandstorm.hz.pod.grow"), BUTTON);
            draw_button(event, RIGHT, &translated(host, "gui.sandstorm.hz.pod.transfer"), BUTTON);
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

fn quest_tooltip(host: &dyn ClientHost, quest: &Quest) -> Vec<String> {
    let mut lines = wrap(&translated(host, &quest.title_key()), 50);
    lines.extend(wrap(&translated(host, &quest.task_key()), 50));
    let args = [quest.count.to_string(), item_label(host, quest.reward)];
    lines.extend(wrap(&trf(host, "gui.sandstorm.hz.datapad.reward", &args), 50));
    lines
}

fn tooltip(host: &dyn ClientHost, view: &View, at: [f32; 2]) -> Vec<String> {
    match view {
        View::Datapad { chapter, page, .. } => chapter_quests(*chapter)
            .iter()
            .skip(page * ROWS)
            .take(ROWS)
            .enumerate()
            .find(|(line, _)| contains(row(*line), at))
            .map(|(_, (_, quest))| quest_tooltip(host, quest))
            .unwrap_or_default(),
        View::Terminal { entries, .. } => entries
            .iter()
            .enumerate()
            .find(|(index, _)| contains(cell(*index), at))
            .map(|(_, (item, count))| {
                vec![item_label(host, item), trf(host, "gui.sandstorm.hz.terminal.stored", &[count.to_string()])]
            })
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
    Terminal { page: usize },
    Pod,
    Station,
}

impl Console {
    fn block(self) -> Option<&'static str> {
        match self {
            Console::Datapad { .. } => None,
            Console::Terminal { .. } => Some(crate::sys_storage::TERMINAL),
            Console::Pod => Some(crate::sys_clone::POD),
            Console::Station => Some(crate::sys_satellite::GROUND_STATION),
        }
    }

    fn title(self) -> Text {
        match self.block() {
            Some(block) => util::key(&format!("block.{}", block.replace(':', "."))),
            None => util::key("gui.sandstorm.datapad.title"),
        }
    }

    fn view(self, host: &mut dyn ServerHost, player: u128, pos: Option<[i32; 3]>) -> Option<View> {
        match self {
            Console::Datapad { chapter, page } => {
                let (statuses, focus) = crate::sys_quest::ui_statuses(host, player)?;
                let chapter = chapter.unwrap_or(focus);
                let page = page.min(pages(chapter_quests(chapter).len(), ROWS) - 1);
                Some(View::Datapad { chapter, page, statuses })
            }
            Console::Terminal { page } => {
                let all = crate::sys_storage::ui_entries(host, player, pos?)?;
                let page = page.min(pages(all.len(), PAGE) - 1);
                let total = all.len();
                let entries = all.into_iter().skip(page * PAGE).take(PAGE).collect();
                Some(View::Terminal { page, total, entries })
            }
            Console::Pod => {
                let (energy, nutrients, ready) = crate::sys_clone::ui_state(host, player, pos?)?;
                Some(View::Pod { energy, nutrients, ready })
            }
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
    matches!(handle.open_mod_menu(host, key, console.title(), encode(&view), pos, replace), Ok(Some(_)))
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
        (Press::Show { chapter, page }, None) => Some(Console::Datapad { chapter: Some(chapter), page }),
        (Press::Claim { chapter, page, row }, None) => {
            if let Some((_, quest)) = chapter_quests(chapter).get(page * ROWS + row) {
                crate::sys_quest::claim(host, player, quest.id);
            }
            Some(Console::Datapad { chapter: Some(chapter), page })
        }
        (_, Some(pos)) => {
            let found = block_at(host, pos)?;
            let console = match press {
                Press::Page(_) | Press::Take(_) => Console::Terminal { page: 0 },
                Press::Activate | Press::Transfer => Console::Pod,
                Press::Strike | Press::Refresh => Console::Station,
                _ => return None,
            };
            if console.block() != Some(found.as_str()) {
                return None;
            }
            match press {
                Press::Page(page) => return Some(Console::Terminal { page }),
                Press::Take(index) => {
                    crate::sys_storage::ui_withdraw(host, player, pos, index);
                    return Some(Console::Terminal { page: index / PAGE });
                }
                Press::Activate => crate::sys_clone::activate(host, player, pos),
                Press::Transfer => {
                    crate::sys_clone::transfer(host, player, pos);
                    return None;
                }
                Press::Strike => crate::sys_satellite::strike(host, player, pos),
                _ => {}
            }
            Some(console)
        }
        _ => None,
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
            Press::Page(12),
            Press::Take(511),
            Press::Activate,
            Press::Transfer,
            Press::Strike,
            Press::Refresh,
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
            View::Datapad { chapter: 2, page: 1, statuses: "CROL".to_owned() },
            View::Terminal { page: 0, total: 1, entries: vec![("minecraft:sand".to_owned(), 70_000)] },
            View::Pod { energy: 90_000, nutrients: 40, ready: true },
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
        let view = View::Datapad { chapter: 1, page: 0, statuses: statuses.clone() };
        assert_eq!(hit(&view, at), None);
        statuses.replace_range(0..1, "R");
        let view = View::Datapad { chapter: 1, page: 0, statuses };
        assert_eq!(hit(&view, at), Some(Press::Claim { chapter: 1, page: 0, row: 0 }));
        let listed: usize = (1..=CHAPTERS).map(|chapter| chapter_quests(chapter).len()).sum();
        assert_eq!(listed, QUESTS.len());
    }

    #[test]
    fn terminal_cells_and_pages_map_to_absolute_entries() {
        let entries = vec![("minecraft:sand".to_owned(), 1); 45];
        let view = View::Terminal { page: 1, total: 100, entries };
        let at = [cell(10)[0] + 1.0, cell(10)[1] + 1.0];
        assert_eq!(hit(&view, at), Some(Press::Take(55)));
        assert_eq!(hit(&view, [NEXT[0] + 1.0, NEXT[1] + 1.0]), Some(Press::Page(2)));
        assert_eq!(hit(&view, [PREVIOUS[0] + 1.0, PREVIOUS[1] + 1.0]), Some(Press::Page(0)));
        assert!(cell(PAGE - 1)[1] + 18.0 <= PREVIOUS[1]);
        assert_eq!(short_count(70_000), "70K");
    }

    #[test]
    fn distant_players_lose_block_consoles() {
        assert!(within_reach([0.5, 65.6, 0.5], [0, 64, 0]));
        assert!(!within_reach([20.0, 65.6, 0.5], [0, 64, 0]));
    }
}
