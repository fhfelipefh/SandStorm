use crate::proc_common::{Machine, container, declare, level_in_place};
use crate::sys_satellite::{self as satellite, DRIVER, DRIVER_PLANT, Kind};
use crate::sys_util as util;
use crate::ui2_canvas::{CYAN, Canvas, LINE, MUTED, compact, panel_screen, tr, trf};
use crate::ui2_views::View;
use crate::ui_layout::{self, contains, join, split};
use mod_api::item::containers::ModBlockEntityFields as Fields;
use mod_api::{ClientHost, Holder, Registrar, Screen, ServerHost};

const NAME: &str = "orbital_mass_driver";
const LAUNCH: [f32; 4] = [58.0, 55.0, 60.0, 14.0];
const PAYLOAD: [f32; 2] = [80.0, 35.0];
const ENERGY: [f32; 4] = [8.0, 16.0, 160.0, 6.0];

struct State {
    energy: i64,
    cooldown: i32,
    loaded: bool,
    sky: bool,
}

fn state(data: &[i32]) -> State {
    let value = |index: usize| data.get(index).copied().unwrap_or(0);
    State { energy: join(data, 0), cooldown: value(2), loaded: value(3) != 0, sky: value(4) != 0 }
}

fn ready(state: &State) -> bool {
    state.cooldown == 0 && state.energy >= DRIVER_PLANT.cost && state.loaded && state.sky
}

struct Driver;

impl Machine for Driver {
    fn name(&self) -> &'static str {
        NAME
    }

    fn tick(&self, host: &mut dyn ServerHost, pos: [i32; 3], fields: &mut Fields) {
        let Some(level) = level_in_place(host) else { return };
        let now = level.game_time(host).unwrap_or(0);
        let Ok(mut reserve) = DRIVER.get(host.attachments(), Holder::BlockEntity(pos)) else { return };
        reserve.recharge(DRIVER_PLANT, now);
        let loaded = fields.items.first().is_some_and(|slot| {
            slot.as_ref().is_some_and(|stack| Kind::of_item(&util::item_id(host, stack)).is_some())
        });
        let sky = satellite::sees_sky(host, [pos[0], pos[1] + 1, pos[2]]);
        let energy = split(reserve.energy);
        let cooldown = (reserve.ready_at - now).clamp(0, DRIVER_PLANT.cooldown) as i32;
        fields.data = vec![energy[0], energy[1], cooldown, i32::from(loaded), i32::from(sky)];
    }

    fn press_by(&self, host: &mut dyn ServerHost, player: u128, pos: [i32; 3], button: usize, fields: &mut Fields) {
        if button != 0 || !satellite::sees_sky(host, [pos[0], pos[1] + 1, pos[2]]) {
            return;
        }
        let Some(slot) = fields.items.first_mut() else { return };
        let Some(stack) = slot.clone() else { return };
        let Some(kind) = Kind::of_item(&util::item_id(host, &stack)) else { return };
        let now = host.level(host.dimension()).and_then(|level| level.game_time(host)).unwrap_or(0);
        let Ok(mut reserve) = DRIVER.get(host.attachments(), Holder::BlockEntity(pos)) else { return };
        let fired = reserve.spend(DRIVER_PLANT, now);
        let _ = DRIVER.set(host.attachments(), Holder::BlockEntity(pos), reserve);
        if !fired {
            return;
        }
        *slot = stack.shrink(1);
        satellite::launch(host, player, kind, util::center(pos));
        let name = util::key(&format!("item.{}", kind.item().replace(':', ".")));
        util::tell(host, player, util::key_with("telemetry.sandstorm.mass_driver_launch_success", vec![name]));
    }
}

pub struct DriverView;

impl View for DriverView {
    fn screen(&self) -> Screen {
        panel_screen(176.0, 166.0, Some([8.0, 84.0]), vec![Some(PAYLOAD), None, None, None, None])
    }

    fn draw(&self, host: &dyn ClientHost, canvas: &mut Canvas<'_>, data: &[i32]) {
        let state = state(data);
        canvas.chassis(176.0, 166.0);
        canvas.fit(&tr(host, "block.sandstorm.orbital_mass_driver"), [8.0, 5.0], 160.0, CYAN);
        canvas.fit(&tr(host, "container.inventory"), [8.0, 72.0], 160.0, MUTED);
        canvas.bar(ENERGY, state.energy, DRIVER_PLANT.capacity, CYAN);
        canvas.slot(PAYLOAD, CYAN);
        canvas.inventory([8.0, 84.0]);
        let (status, color) = if state.cooldown > 0 {
            let seconds = format!("{:.1}", f64::from(state.cooldown) / 20.0);
            (trf(host, "gui.sandstorm.hz.driver.cooling", &[seconds]), 0xFFF5_9E0B)
        } else if state.energy < DRIVER_PLANT.cost {
            (tr(host, "gui.sandstorm.hz.driver.no_energy"), 0xFFEF_4444)
        } else if !ready(&state) {
            (tr(host, "gui.sandstorm.hz.driver.waiting"), 0xFF94_A3B8)
        } else {
            (tr(host, "gui.sandstorm.hz.driver.ready"), 0xFF10_B981)
        };
        canvas.fit(&status, [8.0, 24.0], 160.0, color);
        let (border, back, text) =
            if ready(&state) { (0xFF02_88D1, 0xFF08_1C2B, CYAN) } else { (LINE, 0xFF0D_131A, 0xFF64_748B) };
        canvas.button(LAUNCH, &tr(host, "gui.sandstorm.hz.driver.launch"), border, back, text);
    }

    fn click(&self, _: &[i32], at: [f32; 2]) -> Option<i32> {
        contains(LAUNCH, at).then_some(0)
    }

    fn tooltip(&self, host: &dyn ClientHost, data: &[i32], at: [f32; 2]) -> Vec<String> {
        if !contains(ENERGY, at) {
            return Vec::new();
        }
        let args = [compact(state(data).energy), compact(DRIVER_PLANT.capacity)];
        vec![trf(host, "gui.sandstorm.kinetic_shield.energy", &args)]
    }
}

pub fn register(r: &mut dyn Registrar) {
    container(r, NAME, 5, ui_layout::MACHINE5, &[0], &[0], &[0], &[0], &[0]);
    declare(r, Box::new(Driver));
}
