use crate::energy_nbt::ENERGY;
use crate::proc_common::{
    Machine, block_id, center, container, declare, item_id, level_in_place, read_int, read_int_or, shrink, write_int,
};
use crate::ui2_canvas::{CYAN, Canvas, MUTED, WHITE, label, panel_screen, tr, trf};
use crate::ui2_views::View;
use crate::ui_layout::{self, contains};
use mod_api::item::containers::ModBlockEntityFields as Fields;
use mod_api::{ClientHost, Compound, EntityRef, LevelRef, Registrar, Screen, ServerHost, SoundSource, Tag};

const NAME: &str = "autonomous_sonic_turret";
pub const MAX_ENERGY: i32 = 10_000;
pub const PER_SHOT: i32 = 400;
pub const DAMAGE: f32 = 16.0;
pub const COOLDOWN: i32 = 20;
pub const RANGE: f64 = 20.0;
pub const PAGE: usize = 8;
const TOGGLE: i32 = 10;
const SIZE: [f32; 2] = [320.0, 220.0];
const MODE: [f32; 4] = [10.0, 30.0, 104.0, 16.0];
const FOCUS: [f32; 4] = [118.0, 30.0, 104.0, 16.0];
const HOSTILES: [f32; 4] = [226.0, 30.0, 42.0, 16.0];
const CLEAR: [f32; 4] = [272.0, 30.0, 38.0, 16.0];
const PREVIOUS: [f32; 4] = [246.0, 198.0, 28.0, 14.0];
const NEXT: [f32; 4] = [282.0, 198.0, 28.0, 14.0];

pub const CATALOG: [&str; 70] = [
    "minecraft:allay", "minecraft:armadillo", "minecraft:axolotl", "minecraft:bat", "minecraft:bee",
    "minecraft:blaze", "minecraft:bogged", "minecraft:breeze", "minecraft:camel", "minecraft:cat",
    "minecraft:cave_spider", "minecraft:chicken", "minecraft:cow", "minecraft:creaking", "minecraft:creeper",
    "minecraft:dolphin", "minecraft:drowned", "minecraft:elder_guardian", "minecraft:enderman",
    "minecraft:endermite", "minecraft:evoker", "minecraft:fox", "minecraft:frog", "minecraft:ghast",
    "minecraft:goat", "minecraft:guardian", "minecraft:hoglin", "minecraft:husk", "minecraft:magma_cube",
    "minecraft:parched", "minecraft:phantom", "minecraft:pig", "minecraft:piglin", "minecraft:piglin_brute",
    "minecraft:pillager", "minecraft:player", "minecraft:rabbit", "minecraft:ravager", "minecraft:sheep",
    "minecraft:shulker", "minecraft:silverfish", "minecraft:skeleton", "minecraft:slime", "minecraft:spider",
    "minecraft:stray", "minecraft:vex", "minecraft:villager", "minecraft:vindicator", "minecraft:wandering_trader",
    "minecraft:warden", "minecraft:witch", "minecraft:wither", "minecraft:wither_skeleton", "minecraft:wolf",
    "minecraft:zoglin", "minecraft:zombie", "minecraft:zombie_villager", "minecraft:zombified_piglin",
    "sandstorm:aquifer_beetle", "sandstorm:apex_sandworm", "sandstorm:curator_sentinel",
    "sandstorm:defective_sentinel", "sandstorm:derelict_automaton", "sandstorm:frostclaw",
    "sandstorm:nomad_scavenger", "sandstorm:sandworm", "sandstorm:scavenger_vulture",
    "sandstorm:scrap_sentinel", "sandstorm:seismic_scorpion", "sandstorm:warden_android",
];

const DEFAULTS: [&str; 23] = [
    "minecraft:zombie", "minecraft:skeleton", "minecraft:creeper", "minecraft:spider", "minecraft:cave_spider",
    "minecraft:enderman", "minecraft:witch", "minecraft:slime", "minecraft:magma_cube", "minecraft:phantom",
    "minecraft:drowned", "minecraft:husk", "minecraft:stray", "minecraft:silverfish", "minecraft:blaze",
    "minecraft:ghast", "minecraft:pillager", "minecraft:ravager", "minecraft:vindicator", "minecraft:evoker",
    "minecraft:vex", "minecraft:warden", "sandstorm:sandworm",
];

pub fn pages() -> usize {
    CATALOG.len().div_ceil(PAGE)
}

pub fn row(index: usize) -> [f32; 4] {
    [10.0 + (index % 2) as f32 * 152.0, 52.0 + (index / 2) as f32 * 34.0, 148.0, 30.0]
}

pub fn press_at(page: usize, at: [f32; 2]) -> Option<i32> {
    for (id, rect) in [(0, MODE), (1, FOCUS), (2, HOSTILES), (3, CLEAR), (4, PREVIOUS), (5, NEXT)] {
        if contains(rect, at) {
            return Some(id);
        }
    }
    (0..PAGE)
        .find(|index| contains(row(*index), at) && page * PAGE + index < CATALOG.len())
        .map(|index| TOGGLE + (page * PAGE + index) as i32)
}

pub fn toggled(list: &str, id: &str) -> String {
    let mut ids: Vec<&str> = list.split(';').filter(|entry| !entry.is_empty()).collect();
    match ids.iter().position(|entry| *entry == id) {
        Some(index) => {
            ids.remove(index);
        }
        None => ids.push(id),
    }
    ids.join(";")
}

pub fn listed(list: &str, id: &str) -> bool {
    list.split(';').any(|entry| entry == id)
}

fn targets(nbt: &Compound) -> String {
    match nbt.get(&"target_list".into()) {
        Some(Tag::String(list)) => list.to_string_lossy().to_string(),
        _ => DEFAULTS.join(";"),
    }
}

fn keep_targets(nbt: &mut Compound, list: String) {
    nbt.insert("target_list".into(), Tag::String(list.as_str().into()));
}

fn clear_shot(host: &dyn ServerHost, level: LevelRef, from: [f64; 3], to: [f64; 3], own: [i32; 3]) -> bool {
    let line: [f64; 3] = std::array::from_fn(|axis| to[axis] - from[axis]);
    let length = line.iter().map(|value| value * value).sum::<f64>().sqrt();
    let steps = (length * 4.0) as i32;
    (1..steps).all(|step| {
        let share = f64::from(step) / f64::from(steps);
        let at: [f64; 3] = std::array::from_fn(|axis| from[axis] + line[axis] * share);
        if at.map(|value| value.floor() as i32) == own {
            return true;
        }
        let low = at.map(|value| value - 0.02);
        let high = at.map(|value| value + 0.02);
        level
            .collision_boxes(host, [low[0], low[1], low[2], high[0], high[1], high[2]])
            .is_none_or(|boxes| boxes.is_empty())
    })
}

struct Candidate {
    entity: EntityRef,
    at: [f64; 3],
    score: f64,
}

fn find_target(host: &dyn ServerHost, level: LevelRef, pos: [i32; 3], nbt: &Compound) -> Option<Candidate> {
    let list = targets(nbt);
    let blacklist = read_int(nbt, "filter_mode") != 0;
    let strategy = read_int(nbt, "strategy");
    let middle = center(pos, 0.5);
    let min = middle.map(|value| value - RANGE);
    let max = middle.map(|value| value + RANGE);
    let mut found: Vec<Candidate> = Vec::new();
    for entity in level.entities_in(host, min, max).unwrap_or_default() {
        let Some(living) = host.living(entity) else { continue };
        let Some(kind) = entity.kind(host).map(|kind| kind.id(host).to_string()) else { continue };
        if entity.is_alive(host) != Some(true) || listed(&list, &kind) == blacklist {
            continue;
        }
        if kind == "minecraft:player" && !listed(&list, &kind) {
            continue;
        }
        let protected = level.online_players(host).unwrap_or_default().into_iter().any(|player| {
            player.entity() == entity
                && (player.is_creative(host) == Some(true) || player.is_spectator(host) == Some(true))
        });
        if protected {
            continue;
        }
        let Some(feet) = entity.position(host) else { continue };
        let at = [feet[0], feet[1] + 1.0, feet[2]];
        let distance: f64 = (0..3).map(|axis| (at[axis] - middle[axis]).powi(2)).sum();
        if distance > RANGE * RANGE || !clear_shot(host, level, center(pos, 1.0), at, pos) {
            continue;
        }
        let score = match strategy {
            1 => f64::from(living.health(host).unwrap_or(0.0)),
            2 => -f64::from(living.max_health(host).unwrap_or(0.0)),
            _ => distance,
        };
        found.push(Candidate { entity, at, score });
    }
    found.into_iter().min_by(|a, b| a.score.total_cmp(&b.score))
}

fn fire(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3], target: &Candidate) {
    let muzzle = center(pos, 0.75);
    let line: [f64; 3] = std::array::from_fn(|axis| target.at[axis] - muzzle[axis]);
    let length = line.iter().map(|value| value * value).sum::<f64>().sqrt().max(0.001);
    for step in 1..=length as i32 {
        let share = f64::from(step) / length;
        let at: [f64; 3] = std::array::from_fn(|axis| muzzle[axis] + line[axis] * share);
        crate::proc_common::particles(host, level, "minecraft:poof", at, [0.0; 3], 0.0, 1);
    }
    level.play_sound(host, "sandstorm:item.sonic_cannon.blast", muzzle, SoundSource::Blocks, 1.2, 1.0);
    target.entity.hurt(host, "minecraft:magic", DAMAGE, None, None);
    let push = [line[0] / length * 1.1, 0.35, line[2] / length * 1.1];
    target.entity.set_velocity(host, push);
}

struct Turret;

impl Machine for Turret {
    fn name(&self) -> &'static str {
        NAME
    }

    fn tick(&self, host: &mut dyn ServerHost, pos: [i32; 3], fields: &mut Fields) {
        let Some(level) = level_in_place(host) else { return };
        if block_id(host, level, pos) != "sandstorm:autonomous_sonic_turret" {
            return;
        }
        let now = level.game_time(host).unwrap_or(0);
        let mut energy = read_int(&fields.nbt, ENERGY).min(MAX_ENERGY);
        if let Some(slot) = fields.items.first_mut() {
            let gain = crate::machine::fuel_energy(&item_id(host, slot));
            if gain > 0 && energy + gain <= MAX_ENERGY {
                energy += gain;
                shrink(slot);
            }
        }
        let before = energy;
        energy = crate::gap_defense::recharge(host, level, pos, energy, MAX_ENERGY);
        let wireless = energy > before || crate::energy_grid::grid().wpt_charge(host.dimension(), pos, now) > 0;
        let mut cooldown = (read_int(&fields.nbt, "cooldown") - 1).max(0);
        if cooldown == 0 && energy >= PER_SHOT && now % 4 == 0
            && let Some(target) = find_target(host, level, pos, &fields.nbt)
        {
            fire(host, level, pos, &target);
            energy -= PER_SHOT;
            cooldown = COOLDOWN;
        }
        write_int(&mut fields.nbt, ENERGY, energy);
        write_int(&mut fields.nbt, "cooldown", cooldown);
        let list = targets(&fields.nbt);
        let page = (read_int_or(&fields.nbt, "page", 0).max(0) as usize).min(pages() - 1);
        let mask = CATALOG
            .iter()
            .skip(page * PAGE)
            .take(PAGE)
            .enumerate()
            .filter(|(_, id)| listed(&list, id))
            .fold(0, |mask, (index, _)| mask | 1 << index);
        fields.data = vec![
            energy,
            i32::from(wireless),
            read_int(&fields.nbt, "filter_mode"),
            read_int(&fields.nbt, "strategy"),
            page as i32,
            list.split(';').filter(|entry| !entry.is_empty()).count() as i32,
            mask,
        ];
    }

    fn press_by(&self, host: &mut dyn ServerHost, _: u128, _: [i32; 3], button: usize, fields: &mut Fields) {
        let page = read_int(&fields.nbt, "page").max(0) as usize;
        match button {
            0 => {
                let next = i32::from(read_int(&fields.nbt, "filter_mode") == 0);
                write_int(&mut fields.nbt, "filter_mode", next);
            }
            1 => {
                let next = (read_int(&fields.nbt, "strategy") + 1).rem_euclid(3);
                write_int(&mut fields.nbt, "strategy", next);
            }
            2 => {
                let hostile: Vec<&str> =
                    CATALOG.into_iter().filter(|id| host.entity_type_is_enemy(id)).collect();
                keep_targets(&mut fields.nbt, hostile.join(";"));
            }
            3 => keep_targets(&mut fields.nbt, String::new()),
            4 => write_int(&mut fields.nbt, "page", page.saturating_sub(1) as i32),
            5 => write_int(&mut fields.nbt, "page", (page + 1).min(pages() - 1) as i32),
            _ => {
                if let Some(id) = button.checked_sub(TOGGLE as usize).and_then(|index| CATALOG.get(index)) {
                    let list = toggled(&targets(&fields.nbt), id);
                    keep_targets(&mut fields.nbt, list);
                }
            }
        }
    }
}

pub struct TurretView;

impl View for TurretView {
    fn screen(&self) -> Screen {
        panel_screen(SIZE[0], SIZE[1], None, vec![None; 5])
    }

    fn draw(&self, host: &dyn ClientHost, canvas: &mut Canvas<'_>, data: &[i32]) {
        let value = |index: usize| data.get(index).copied().unwrap_or(0);
        let [energy, wireless, mode, strategy, page, count, mask] = std::array::from_fn(value);
        let key = |name: &str| tr(host, &format!("gui.sandstorm.sonic_turret.{name}"));
        canvas.chassis(SIZE[0], SIZE[1]);
        canvas.fit(&tr(host, "gui.sandstorm.hz.turret.title"), [10.0, 8.0], 180.0, CYAN);
        canvas.fit(&format!("{energy} / {MAX_ENERGY} J"), [196.0, 8.0], 70.0, CYAN);
        let (link, color) = if wireless != 0 { ("wpt_online", 0xFF76_FF03) } else { ("wpt_offline", 0xFFFF_9100) };
        canvas.fit(&tr(host, &format!("gui.sandstorm.machine.{link}")), [270.0, 8.0], 40.0, color);
        let (name, color) = if mode == 0 { ("mode_whitelist", CYAN) } else { ("mode_blacklist", 0xFFFF_AB40) };
        canvas.button(MODE, &key(name), color, 0x4400_0000, color);
        let focus = match strategy {
            1 => "focus_lowest_health",
            2 => "focus_highest_threat",
            _ => "focus_closest",
        };
        canvas.button(FOCUS, &key(focus), 0xFF81_D4FA, 0x4400_0000, 0xFF81_D4FA);
        canvas.button(HOSTILES, &key("monsters"), 0xFFFF_7043, 0x4400_0000, 0xFFFF_7043);
        canvas.button(CLEAR, &key("clear"), 0xFFB0_BEC5, 0x4400_0000, 0xFFB0_BEC5);
        let first = page.max(0) as usize * PAGE;
        for (index, id) in CATALOG.iter().skip(first).take(PAGE).enumerate() {
            let rect = row(index);
            let [x, y, width, _] = rect;
            let selected = mask & (1 << index) != 0;
            canvas.fill(rect, 0xEE14_1C28);
            canvas.outline(rect, if selected { CYAN } else { 0xFF2A_394D });
            let category = if host.entity_type_is_enemy(id) { 0xFFFF_5252 } else { 0xFF69_F0AE };
            canvas.fill([x + 3.0, y + 4.0, 2.0, 22.0], category);
            canvas.fit(&label(host, "entity", id), [x + 9.0, y + 5.0], width - 56.0, WHITE);
            canvas.fit(id, [x + 9.0, y + 18.0], width - 56.0, MUTED);
            let (badge, color) = if selected { ("target", CYAN) } else { ("ignore", MUTED) };
            let badge = tr(host, &format!("gui.sandstorm.hz.turret.{badge}"));
            canvas.button([x + width - 44.0, y + 8.0, 40.0, 14.0], &badge, color, 0x2200_0000, color);
        }
        let stats = trf(host, "gui.sandstorm.hz.turret.targets", &[count.to_string(), CATALOG.len().to_string()]);
        canvas.fit(&stats, [10.0, 192.0], 110.0, 0xFF90_A4AE);
        let range = [(RANGE as i32).to_string(), PER_SHOT.to_string()];
        canvas.fit(&trf(host, "gui.sandstorm.hz.turret.range", &range), [10.0, 205.0], 140.0, CYAN);
        canvas.centered(&format!("{}/{}", page + 1, pages()), [278.0, 188.0], 40.0, MUTED);
        canvas.button(PREVIOUS, "<", CYAN, 0x4400_0000, WHITE);
        canvas.button(NEXT, ">", CYAN, 0x4400_0000, WHITE);
    }

    fn click(&self, data: &[i32], at: [f32; 2]) -> Option<i32> {
        press_at(data.get(4).copied().unwrap_or(0).max(0) as usize, at)
    }

    fn tooltip(&self, _: &dyn ClientHost, _: &[i32], _: [f32; 2]) -> Vec<String> {
        Vec::new()
    }
}

pub fn register(r: &mut dyn Registrar) {
    container(r, NAME, 5, ui_layout::MACHINE5, &[0], &[0], &[0], &[0], &[0]);
    declare(r, Box::new(Turret));
}

#[cfg(test)]
mod ui2_turret_rules {
    use super::*;

    #[test]
    fn toggling_adds_and_removes_and_every_entry_is_reachable() {
        assert_eq!(toggled("a;b", "c"), "a;b;c");
        assert_eq!(toggled("a;b", "a"), "b");
        let last = CATALOG.len() - 1;
        let [x, y, _, _] = row(last % PAGE);
        assert_eq!(press_at(last / PAGE, [x + 1.0, y + 1.0]), Some(TOGGLE + last as i32));
        assert!(row(PAGE - 1)[1] + 30.0 < 188.0);
    }

    #[test]
    fn defaults_are_in_the_catalog() {
        for id in DEFAULTS {
            assert!(CATALOG.contains(&id), "{id}");
        }
    }
}
