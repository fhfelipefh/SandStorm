use crate::electric_fence_pylon::{MAX_ENERGY as PYLON_MAX, Pylon};
use crate::energy_grid;
use crate::gap3_common::{self as common, frame, publish, value};
use crate::item_fx as fx;
use crate::machine::fuel_energy;
use crate::proc_common::{
    ItemSet, Machine, block_id, center, container, declare, item_id, level_in_place, particles, read_int, read_int_or,
    shrink, sound, write_int,
};
use crate::ui2_canvas::{CYAN, Canvas, LINE, MUTED, WHITE, compact, panel_screen, tr, trf};
use crate::ui2_views::View;
use crate::ui_layout::{self as layout, contains};
use mod_api::item::containers::ModBlockEntityFields as Fields;
use mod_api::{
    Compound, EntityRef, HostBlockStates, InteractionResult, ItemKey, LevelRef, LivingRef, Registrar, Screen, ServerHost,
    Tag, Text,
};
use std::collections::HashMap;
use std::sync::{LazyLock, Mutex, MutexGuard, PoisonError};

const RAILGUN: &str = "kinetic_railgun";
const PYLON: &str = "electric_fence_pylon";
const RAIL_ENERGY: i32 = 250_000;
const SHOT_COST: i32 = 5_000;
const COOLDOWN: i32 = 60;
const TARGET_RANGE: f64 = 64.0;
const FENCE_RANGE_SQ: i64 = 256;
const PRESENCE: i64 = 5;
const AMMO: [f32; 2] = [62.0, 18.0];
const RAIL_BAR: [f32; 4] = [8.0, 16.0, 48.0, 6.0];
const FENCE_BAR: [f32; 4] = [14.0, 20.0, 148.0, 10.0];
const FENCE_BUTTON: [f32; 4] = [14.0, 42.0, 54.0, 18.0];
const FENCE_SLOT: [f32; 2] = [80.0, 42.0];

#[derive(Default)]
struct Fence {
    armed: bool,
    seen: i64,
    links: Vec<[i32; 3]>,
}

type Fences = HashMap<(String, [i32; 3]), Fence>;

static FENCES: LazyLock<Mutex<Fences>> = LazyLock::new(Mutex::default);

fn fences() -> MutexGuard<'static, Fences> {
    FENCES.lock().unwrap_or_else(PoisonError::into_inner)
}

pub fn reset() {
    fences().clear();
}

fn ammo_positions() -> [[f32; 2]; 9] {
    std::array::from_fn(|index| [AMMO[0] + (index % 3) as f32 * 18.0, AMMO[1] + (index / 3) as f32 * 18.0])
}

fn target(host: &dyn ServerHost, level: LevelRef, pos: [i32; 3]) -> Option<(EntityRef, LivingRef)> {
    let (low, high) = common::around(pos, TARGET_RANGE);
    let living = common::living_in(host, level, low, high);
    living
        .iter()
        .find(|(entity, _)| fx::kind_id(host, *entity).contains("sandworm"))
        .or_else(|| {
            living.iter().find(|(entity, living)| living.player(host).is_none() && fx::is_hostile(host, *entity))
        })
        .copied()
}

fn fire(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3], victim: EntityRef) {
    fx::hurt(host, victim, "generic", 50.0, None);
    let from = center(pos, 0.5);
    let Some(at) = victim.position(host) else { return };
    let push = fx::scale(fx::normalize(fx::sub(at, from)), 1.5);
    fx::push(host, victim, [push[0], 0.35, push[2]]);
    let muzzle = center(pos, 0.8);
    let aim = fx::sub([at[0], at[1] + 0.9, at[2]], muzzle);
    let steps = ((fx::length(aim) * 2.0) as i32).max(1);
    for step in 0..=steps {
        let point = fx::add(muzzle, fx::scale(aim, f64::from(step) / f64::from(steps)));
        particles(host, level, "minecraft:electric_spark", point, [0.0; 3], 0.0, 1);
    }
    sound(host, level, "minecraft:entity.generic.explode", pos, 1.8, 1.6);
}

struct Railgun;

impl Machine for Railgun {
    fn name(&self) -> &'static str {
        RAILGUN
    }

    fn tick(&self, host: &mut dyn ServerHost, pos: [i32; 3], fields: &mut Fields) {
        let Some(level) = level_in_place(host) else { return };
        let mut energy = read_int_or(&fields.nbt, "storedEnergy", RAIL_ENERGY);
        let mut cooldown = (read_int(&fields.nbt, "cooldown") - 1).max(0);
        let mut shots = read_int(&fields.nbt, "totalShotsFired");
        let ready = fields.items.iter().any(Option::is_some) && energy >= SHOT_COST;
        if ready
            && cooldown <= 0
            && let Some((victim, _)) = target(host, level, pos)
        {
            if let Some(slot) = fields.items.iter_mut().find(|slot| slot.is_some()) {
                shrink(slot);
            }
            energy -= SHOT_COST;
            cooldown = COOLDOWN;
            shots += 1;
            fire(host, level, pos, victim);
        }
        let lit = if ready { "true" } else { "false" };
        if level.block_property(host, pos, "lit").is_some_and(|current| current != lit) {
            crate::block_interact::set_property(host, level, pos, "lit", lit);
        }
        write_int(&mut fields.nbt, "storedEnergy", energy);
        write_int(&mut fields.nbt, "cooldown", cooldown);
        write_int(&mut fields.nbt, "totalShotsFired", shots);
        fields.data = publish(&[energy, RAIL_ENERGY, cooldown, shots].map(i64::from));
    }
}

pub struct RailgunView;

impl View for RailgunView {
    fn screen(&self) -> Screen {
        panel_screen(176.0, 166.0, Some(common::INVENTORY), ammo_positions().map(Some).to_vec())
    }

    fn draw(&self, host: &dyn mod_api::ClientHost, canvas: &mut Canvas<'_>, data: &[i32]) {
        frame(canvas);
        canvas.fit(&tr(host, "container.sandstorm.kinetic_railgun"), [8.0, 5.0], 160.0, CYAN);
        canvas.bar(RAIL_BAR, value(data, 0), i64::from(RAIL_ENERGY), CYAN);
        common::slots(canvas, &ammo_positions().map(Some));
        let cooldown = value(data, 2);
        let (status, color) = if cooldown > 0 {
            (format!("RECARGA: {:.1}s", cooldown as f32 / 20.0), 0xFFFF_9100)
        } else {
            ("PRONTO".to_owned(), 0xFF00_E676)
        };
        canvas.fit(&status, [8.0, 26.0], 50.0, color);
        canvas.fit(&format!("DISPAROS: {}", value(data, 3)), [8.0, 38.0], 50.0, 0xFF94_A3B8);
        canvas.fit("MUNIÇÃO", [118.0, 26.0], 48.0, 0xFF64_748B);
        canvas.fit("GRADE 3x3", [118.0, 38.0], 48.0, 0xFF47_5569);
        canvas.fit(&tr(host, "container.inventory"), [8.0, 74.0], 160.0, MUTED);
        canvas.inventory(common::INVENTORY);
    }

    fn click(&self, _: &[i32], _: [f32; 2]) -> Option<i32> {
        None
    }

    fn tooltip(&self, _: &dyn mod_api::ClientHost, data: &[i32], at: [f32; 2]) -> Vec<String> {
        if !contains(RAIL_BAR, at) {
            return Vec::new();
        }
        vec![format!("Energia: {} / {} J", compact(value(data, 0)), compact(i64::from(RAIL_ENERGY)))]
    }
}

fn clear_sight(host: &dyn ServerHost, level: LevelRef, from: [i32; 3], to: [i32; 3]) -> bool {
    let delta: [i32; 3] = std::array::from_fn(|axis| to[axis] - from[axis]);
    let distance = delta.iter().map(|d| f64::from(d * d)).sum::<f64>().sqrt();
    if distance <= 1.0 {
        return true;
    }
    let steps = (distance * 2.0).ceil() as i32;
    (1..steps).all(|step| {
        let part = f64::from(step) / f64::from(steps);
        let at: [i32; 3] =
            std::array::from_fn(|axis| (f64::from(from[axis]) + 0.5 + f64::from(delta[axis]) * part).floor() as i32);
        at == from
            || at == to
            || level.block_state(host, at).is_none_or(|state| host.block_states().is_solid_render(state) != Some(true))
    })
}

pub fn within_fence_range(from: [i32; 3], to: [i32; 3]) -> bool {
    let [dx, dy, dz]: [i64; 3] = std::array::from_fn(|axis| i64::from(to[axis] - from[axis]));
    let flat = dx * dx + dz * dz;
    flat > 0 && flat <= FENCE_RANGE_SQ && dy.abs() <= 2
}

pub fn closest_on_segment(point: [f64; 3], start: [f64; 3], end: [f64; 3]) -> [f64; 3] {
    let segment = fx::sub(end, start);
    let length_sq: f64 = segment.iter().map(|axis| axis * axis).sum();
    if length_sq < 1e-6 {
        return start;
    }
    let offset = fx::sub(point, start);
    let along: f64 = (0..3).map(|axis| offset[axis] * segment[axis]).sum::<f64>() / length_sq;
    fx::add(start, fx::scale(segment, along.clamp(0.0, 1.0)))
}

fn beam(host: &mut dyn ServerHost, level: LevelRef, from: [i32; 3], to: [i32; 3]) {
    let (start, end) = (center(from, 0.5), center(to, 0.5));
    let low: [f64; 3] = std::array::from_fn(|axis| start[axis].min(end[axis]) - 0.5);
    let high: [f64; 3] = std::array::from_fn(|axis| start[axis].max(end[axis]) + 0.5);
    for (entity, living) in common::living_in(host, level, low, high) {
        let Some(at) = entity.position(host) else { continue };
        let closest = closest_on_segment(at, start, end);
        let gap = fx::sub(at, closest);
        if gap.iter().map(|axis| axis * axis).sum::<f64>() > 0.8 {
            continue;
        }
        let damage = if fx::suit_pieces(host, living) >= 4 { 2.0 } else { 8.0 };
        if fx::hurt(host, entity, "lightning_bolt", damage, None) {
            fx::effect(host, living, "slowness", 40, 2);
            let push = if fx::length(gap) < 1e-2 {
                [0.0, 0.25, 0.0]
            } else {
                fx::add(fx::scale(fx::normalize(gap), 0.4), [0.0, 0.15, 0.0])
            };
            fx::push(host, entity, push);
            particles(host, level, "minecraft:electric_spark", [at[0], at[1] + 0.9, at[2]], [0.25; 3], 0.15, 10);
            fx::sound(host, level, at, "minecraft:entity.lightning_bolt.impact", 0.6, 1.8);
        }
    }
    if level.game_time(host).unwrap_or(0) % 4 == 0 {
        let span = fx::sub(end, start);
        let count = ((fx::length(span) * 2.0).round() as i32).max(2);
        for index in 0..=count {
            let point = fx::add(start, fx::scale(span, f64::from(index) / f64::from(count)));
            particles(host, level, "minecraft:electric_spark", point, [0.1; 3], 0.0, 1);
        }
    }
}

fn load_pylon(nbt: &Compound) -> Pylon {
    let mut pylon = Pylon::default();
    pylon.set_energy(read_int(nbt, "energy"));
    pylon.set_mode(read_int(nbt, "mode"));
    pylon.set_redstone_powered(read_int(nbt, "redstonePowered") != 0);
    pylon
}

pub fn mode_name(mode: i32) -> &'static str {
    match mode {
        1 => "gui.sandstorm.electric_fence.mode_always_on",
        2 => "gui.sandstorm.electric_fence.mode_always_off",
        _ => "gui.sandstorm.electric_fence.mode_redstone",
    }
}

struct FencePylon {
    fuels: ItemSet,
}

impl Machine for FencePylon {
    fn name(&self) -> &'static str {
        PYLON
    }

    fn admits(&self, slot: usize, item: ItemKey) -> Option<bool> {
        Some(slot == 0 && self.fuels.contains(item))
    }

    fn buttons(&self) -> &'static [&'static str] {
        &["mode"]
    }

    fn press(&self, _: usize, fields: &mut Fields) {
        let mut pylon = load_pylon(&fields.nbt);
        pylon.cycle_mode();
        write_int(&mut fields.nbt, "mode", pylon.mode());
    }

    fn sneak_use(&self, host: &mut dyn ServerHost, player: u128, pos: [i32; 3]) -> Option<InteractionResult> {
        let level = level_in_place(host)?;
        let entity = host.block_entity(level, pos)?;
        let mut pylon = load_pylon(&entity.data(host)?);
        pylon.cycle_mode();
        let mut patch = Compound::new();
        patch.insert("mode".into(), Tag::Int(pylon.mode()));
        entity.merge_data(host, patch).ok()?;
        let name = Text::translate(mode_name(pylon.mode()), Vec::new());
        let line = Text::translate("gui.sandstorm.electric_fence.mode_switched", vec![name]);
        crate::sys_util::tell(host, player, line);
        Some(InteractionResult::Success)
    }

    fn tick(&self, host: &mut dyn ServerHost, pos: [i32; 3], fields: &mut Fields) {
        let Some(level) = level_in_place(host) else { return };
        let dim = host.dimension();
        let now = level.game_time(host).unwrap_or(0);
        let mut energy = read_int(&fields.nbt, "energy");
        if now % 20 == 0 && energy < PYLON_MAX {
            let grid = energy_grid::grid();
            let income = grid.wpt_charge(dim, pos, now) * 15 + grid.accumulator_charge(dim, pos, now);
            energy = (i64::from(energy) + income).min(i64::from(PYLON_MAX)) as i32;
        }
        if let Some(battery) = fields.items.first_mut() {
            let gain = fuel_energy(&item_id(host, battery));
            if gain > 0 && energy + gain <= PYLON_MAX {
                energy += gain;
                shrink(battery);
            }
        }
        write_int(&mut fields.nbt, "energy", energy);
        write_int(&mut fields.nbt, "redstonePowered", i32::from(level.has_neighbor_signal(host, pos)));
        let armed = load_pylon(&fields.nbt).is_armed();
        let key = (dim.to_owned(), pos);
        let cooldown = read_int(&fields.nbt, "checkCooldown");
        let mut links = fences().get(&key).map(|fence| fence.links.clone()).unwrap_or_default();
        if cooldown > 0 {
            write_int(&mut fields.nbt, "checkCooldown", cooldown - 1);
        } else {
            write_int(&mut fields.nbt, "checkCooldown", 10);
            links.clear();
            if armed {
                let near: Vec<[i32; 3]> = fences()
                    .iter()
                    .filter(|((d, at), fence)| {
                        d == dim && fence.armed && now - fence.seen <= PRESENCE && within_fence_range(pos, *at)
                    })
                    .map(|((_, at), _)| *at)
                    .collect();
                for other in near {
                    if block_id(host, level, other) == "sandstorm:electric_fence_pylon"
                        && clear_sight(host, level, pos, other)
                    {
                        links.push(other);
                    }
                }
            }
        }
        if !armed {
            links.clear();
        }
        if !links.is_empty() {
            energy = (energy - (1 + links.len() as i32 * 2)).max(0);
            write_int(&mut fields.nbt, "energy", energy);
            if energy <= 0 {
                links.clear();
            }
        }
        for other in &links {
            if (pos[0], pos[2], pos[1]) < (other[0], other[2], other[1]) {
                beam(host, level, pos, *other);
            }
        }
        let armed = armed && energy > 0;
        let connected = !links.is_empty();
        for (name, state) in [("lit", armed), ("connected", connected)] {
            let wanted = if state { "true" } else { "false" };
            if level.block_property(host, pos, name).is_some_and(|current| current != wanted) {
                crate::block_interact::set_property(host, level, pos, name, wanted);
            }
        }
        let count = links.len() as i64;
        fences().insert(key, Fence { armed, seen: now, links });
        fields.data = publish(&[
            i64::from(energy),
            i64::from(read_int(&fields.nbt, "mode")),
            i64::from(armed),
            i64::from(connected),
            count,
        ]);
    }
}

pub struct PylonView;

impl View for PylonView {
    fn screen(&self) -> Screen {
        panel_screen(176.0, 166.0, Some(common::INVENTORY), vec![Some(FENCE_SLOT)])
    }

    fn draw(&self, host: &dyn mod_api::ClientHost, canvas: &mut Canvas<'_>, data: &[i32]) {
        frame(canvas);
        canvas.fit(&tr(host, "container.sandstorm.electric_fence_pylon"), [8.0, 6.0], 160.0, CYAN);
        canvas.bar(FENCE_BAR, value(data, 0), i64::from(PYLON_MAX), CYAN);
        let mode = value(data, 1).clamp(0, 2);
        let (key, color) = [
            ("gui.sandstorm.electric_fence.btn_redstone", 0xFFFF_7043),
            ("gui.sandstorm.electric_fence.btn_on", CYAN),
            ("gui.sandstorm.electric_fence.btn_off", 0xFF78_909C),
        ][mode as usize];
        canvas.button(FENCE_BUTTON, &tr(host, key), LINE, 0xFF0F_172A, color);
        canvas.slot(FENCE_SLOT, 0xFF33_4155);
        let status = if value(data, 3) != 0 {
            trf(host, "gui.sandstorm.electric_fence.status_connected", &[value(data, 4).to_string()])
        } else if value(data, 2) != 0 {
            tr(host, "gui.sandstorm.electric_fence.status_armed")
        } else {
            tr(host, "gui.sandstorm.electric_fence.status_offline")
        };
        canvas.fit(&status, [104.0, 46.0], 64.0, WHITE);
        canvas.fit(&tr(host, "container.inventory"), [8.0, 74.0], 160.0, MUTED);
        canvas.inventory(common::INVENTORY);
    }

    fn click(&self, _: &[i32], at: [f32; 2]) -> Option<i32> {
        contains(FENCE_BUTTON, at).then_some(0)
    }

    fn tooltip(&self, host: &dyn mod_api::ClientHost, data: &[i32], at: [f32; 2]) -> Vec<String> {
        let key = |name: &str| tr(host, &format!("gui.sandstorm.electric_fence.{name}"));
        if contains(FENCE_BAR, at) {
            let stored = value(data, 0);
            let percent = stored * 100 / i64::from(PYLON_MAX);
            let args = [compact(stored), compact(i64::from(PYLON_MAX)), percent.to_string()];
            vec![trf(host, "gui.sandstorm.electric_fence.energy", &args)]
        } else if contains(FENCE_BUTTON, at) {
            match value(data, 1) {
                1 => vec![key("mode_on_title"), key("mode_on_desc")],
                2 => vec![key("mode_off_title"), key("mode_off_desc")],
                _ => vec![key("mode_redstone_title"), key("mode_redstone_desc1"), key("mode_redstone_desc2")],
            }
        } else {
            Vec::new()
        }
    }
}

pub fn register(r: &mut dyn Registrar) {
    let all: [usize; 9] = std::array::from_fn(|index| index);
    container(r, RAILGUN, 9, layout::MACHINE9, &all, &all, &all, &all, &all);
    declare(r, Box::new(Railgun));
    container(r, PYLON, 1, layout::CONSOLE, &[0], &[0], &[0], &[0], &[]);
    let fuels = ItemSet::new(r, &["minecraft:redstone", "minecraft:redstone_block"]);
    declare(r, Box::new(FencePylon { fuels }));
}

#[cfg(test)]
mod gap3_weapons_rules {
    use super::*;

    #[test]
    fn pylons_link_within_sixteen_blocks_and_two_levels() {
        assert!(within_fence_range([0, 0, 0], [16, 2, 0]));
        assert!(!within_fence_range([0, 0, 0], [17, 0, 0]));
        assert!(!within_fence_range([0, 0, 0], [4, 3, 0]));
        assert!(!within_fence_range([0, 0, 0], [0, 1, 0]));
    }

    #[test]
    fn closest_point_is_clamped_to_the_beam() {
        assert_eq!(closest_on_segment([5.0, 1.0, 0.0], [0.0; 3], [10.0, 0.0, 0.0]), [5.0, 0.0, 0.0]);
        assert_eq!(closest_on_segment([-5.0, 0.0, 0.0], [0.0; 3], [10.0, 0.0, 0.0]), [0.0; 3]);
    }

    #[test]
    fn every_mode_has_a_name() {
        assert!(mode_name(0).ends_with("redstone"));
        assert!(mode_name(2).ends_with("off"));
    }
}
