use crate::energy_grid;
use crate::energy_machines as rules;
use crate::gap3_common::{self as common, frame};
use crate::proc_common::{Machine, NEIGHBORS, block_id, center, container, declare, level_in_place, offset, particles, read_int, write_int, write_tank, read_tank};
use crate::proc_synaptic::{FLUID, set_tank, tank_of};
use crate::ui2_canvas::{CYAN, Canvas, MUTED, compact, panel_screen, tr};
use crate::ui2_views::View;
use crate::ui_layout::{self as layout, contains};
use crate::wireless::WirelessCharger;
use mod_api::item::containers::ModBlockEntityFields as Fields;
use mod_api::{
    BlockEntityPart, BlockPart, ClientHost, Compound, ItemKey, LevelRef, ModFluidTanks, Registrar, Screen, ServerHost, Tag,
};

const DOOR: &str = "biosphere_door";
const CONSOLE_BLOCK: &str = "grid_monitor_console";
const OVERDRIVE: &str = "neural_overdrive_module";
const TERMINAL: &str = "quantum_access_terminal";
const DOOR_ENERGY: i64 = 20;
const DOOR_INTERVAL: i32 = 5;
pub const OVERDRIVE_CAPACITY: i32 = 8_000;
const BAR: [f32; 4] = [12.0, 61.0, 152.0, 6.0];
const STATUSES: [(&str, u32); 4] =
    [("ONLINE", 0xFF00_E676), ("SURPLUS", 0xFF00_E5FF), ("DEFICIT", 0xFFFF_9100), ("CRITICAL", 0xFFFF_1744)];

struct BiosphereDoor;

impl Machine for BiosphereDoor {
    fn name(&self) -> &'static str {
        DOOR
    }

    fn tick(&self, host: &mut dyn ServerHost, pos: [i32; 3], fields: &mut Fields) {
        let cooldown = read_int(&fields.nbt, "checkCooldown") - 1;
        if cooldown > 0 {
            write_int(&mut fields.nbt, "checkCooldown", cooldown);
            return;
        }
        write_int(&mut fields.nbt, "checkCooldown", DOOR_INTERVAL);
        let Some(level) = level_in_place(host) else { return };
        let (low, high) = common::around(pos, 4.0);
        let nearby = !common::players_in(host, level, low, high).is_empty();
        let open = level.block_property(host, pos, "open").is_some_and(|value| value == "true");
        if nearby == open {
            return;
        }
        let now = level.game_time(host).unwrap_or(0);
        if energy_grid::grid().wpt_charge(host.dimension(), pos, now) < DOOR_ENERGY {
            return;
        }
        crate::block_interact::set_property(host, level, pos, "open", if nearby { "true" } else { "false" });
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Telemetry {
    pub solar: i64,
    pub solar_rate: i64,
    pub thermal: i64,
    pub thermal_rate: i64,
    pub relays: i64,
    pub accumulators: i64,
    pub stored: i64,
    pub capacity: i64,
}

pub fn grid_status(generation: i64, stored: i64, capacity: i64, discharging: i64) -> i64 {
    if generation == 0 && (stored == 0 || discharging == 0) {
        3
    } else if generation == 0 {
        2
    } else if stored >= capacity && capacity > 0 {
        1
    } else {
        0
    }
}

fn solar_rate(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3]) -> i64 {
    let id = block_id(host, level, pos);
    let tier = if id.ends_with("tier2") { 2 } else { 1 };
    let sky = level.can_see_sky(host, [pos[0], pos[1] + 1, pos[2]]).unwrap_or(true);
    let darken = level.get_sky_darken(host).unwrap_or(15);
    let weather = rules::solar_weather(crate::event_weather::intensity(), false);
    WirelessCharger::new(tier).calculate_transfer_rate(sky, darken < 4, darken, weather)
}

struct GridConsole;

impl Machine for GridConsole {
    fn name(&self) -> &'static str {
        CONSOLE_BLOCK
    }

    fn admits(&self, _: usize, _: ItemKey) -> Option<bool> {
        Some(false)
    }

    fn tick(&self, host: &mut dyn ServerHost, pos: [i32; 3], fields: &mut Fields) {
        let Some(level) = level_in_place(host) else { return };
        let now = level.game_time(host).unwrap_or(0);
        if now % 20 == 0 {
            let dim = host.dimension();
            let census = energy_grid::grid().census(dim, now);
            let mut read = Telemetry {
                solar: census.receivers.len() as i64,
                thermal: census.thermal + census.exchangers,
                relays: census.relays,
                accumulators: census.accumulators,
                stored: census.stored.min(i64::from(i32::MAX)),
                capacity: (census.accumulators * rules::ACCUMULATOR_CAPACITY).min(i64::from(i32::MAX)),
                ..Telemetry::default()
            };
            for receiver in &census.receivers {
                read.solar_rate += solar_rate(host, level, *receiver);
            }
            read.thermal_rate = read.thermal * rules::THERMAL_GENERATION + census.exchanger_rate;
            let coverage = energy_grid::grid().wpt_charge(dim, pos, now).min(energy_grid::REACTOR_BROADCAST_RATE);
            let status = grid_status(read.solar_rate + read.thermal_rate, read.stored, read.capacity, census.discharging);
            for (key, number) in [
                ("solarCount", read.solar),
                ("solarGenRate", read.solar_rate),
                ("thermalCount", read.thermal),
                ("thermalGenRate", read.thermal_rate),
                ("relayCount", read.relays),
                ("accumulatorCount", read.accumulators),
                ("totalStoredEnergy", read.stored),
                ("totalCapacity", read.capacity),
                ("gridStatus", status),
                ("localCoverageCharge", coverage),
            ] {
                write_int(&mut fields.nbt, key, number.min(i64::from(i32::MAX)) as i32);
            }
        }
        let keys = ["solarCount", "solarGenRate", "thermalCount", "thermalGenRate", "relayCount", "accumulatorCount"];
        fields.data = keys.iter().map(|key| read_int(&fields.nbt, key)).collect();
        for key in ["totalStoredEnergy", "totalCapacity"] {
            fields.data.extend(layout::split(i64::from(read_int(&fields.nbt, key))));
        }
        fields.data.push(read_int(&fields.nbt, "gridStatus"));
        fields.data.push(read_int(&fields.nbt, "localCoverageCharge"));
    }
}

pub struct GridView;

impl View for GridView {
    fn screen(&self) -> Screen {
        panel_screen(176.0, 166.0, Some(common::INVENTORY), vec![None])
    }

    fn draw(&self, host: &dyn ClientHost, canvas: &mut Canvas<'_>, data: &[i32]) {
        let at = |index: usize| data.get(index).copied().unwrap_or(0);
        let stored = layout::join(data, 6);
        let capacity = layout::join(data, 8);
        let (status, color) = STATUSES[at(10).clamp(0, 3) as usize];
        frame(canvas);
        canvas.fit(&tr(host, "container.sandstorm.grid_monitor_console"), [8.0, 5.0], 104.0, CYAN);
        canvas.fit(status, [120.0, 5.0], 48.0, color);
        canvas.outline([8.0, 16.0, 160.0, 56.0], 0xFF1E_293B);
        let lines = [
            (format!("Solar: {} J/t ({})", at(1), at(0)), 0xFFFF_D54F),
            (format!("Thermal: {} J/t ({})", at(3), at(2)), 0xFFFF_7043),
            (format!("Torres WPT: {} | Local: {} J/t", at(4), at(11)), 0xFF4D_D0E1),
            (format!("Baterias: {} / {} J ({})", compact(stored), compact(capacity), at(5)), 0xFF81_C784),
        ];
        for (line, (text, color)) in lines.iter().enumerate() {
            canvas.fit(text, [12.0, 20.0 + line as f32 * 10.0], 152.0, *color);
        }
        canvas.bar(BAR, stored, capacity.max(1), color);
        canvas.fit(&tr(host, "container.inventory"), [8.0, 74.0], 160.0, MUTED);
        canvas.inventory(common::INVENTORY);
    }

    fn click(&self, _: &[i32], _: [f32; 2]) -> Option<i32> {
        None
    }

    fn tooltip(&self, _: &dyn ClientHost, data: &[i32], at: [f32; 2]) -> Vec<String> {
        if !contains(BAR, at) {
            return Vec::new();
        }
        let stored = layout::join(data, 6);
        let capacity = layout::join(data, 8);
        let percent = stored * 100 / capacity.max(1);
        vec![
            "§aArmazenamento Global".to_owned(),
            format!("§f{} / {} J ({percent}%)", compact(stored), compact(capacity)),
        ]
    }
}

fn boost(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3]) -> bool {
    let id = block_id(host, level, pos);
    let vanilla = matches!(id.as_str(), "minecraft:furnace" | "minecraft:blast_furnace" | "minecraft:smoker");
    let modded = id == "sandstorm:desalination_filter"
        || crate::proc_furnace::SOLID_FURNACES.iter().any(|furnace| id == format!("sandstorm:{}", furnace.name));
    if !vanilla && !modded {
        return false;
    }
    let Some(entity) = host.block_entity(level, pos) else { return false };
    let mut patch = Compound::new();
    if modded {
        patch.insert("overdrive".into(), Tag::Int(1));
    } else {
        let Some(data) = entity.data(host) else { return true };
        let number = |key: &str| match data.get(&key.into()) {
            Some(Tag::Short(value)) => i32::from(*value),
            Some(Tag::Int(value)) => *value,
            _ => 0,
        };
        let (lit, spent, total) = (number("lit_time_remaining"), number("cooking_time_spent"), number("cooking_total_time"));
        if lit <= 1 || spent <= 0 || spent + 1 >= total {
            return true;
        }
        patch.insert("cooking_time_spent".into(), Tag::Short((spent + 1) as i16));
        patch.insert("lit_time_remaining".into(), Tag::Short((lit - 1) as i16));
    }
    let _ = entity.merge_data(host, patch);
    true
}

struct Overdrive;

impl Machine for Overdrive {
    fn name(&self) -> &'static str {
        OVERDRIVE
    }

    fn tick(&self, host: &mut dyn ServerHost, pos: [i32; 3], fields: &mut Fields) {
        let Some(level) = level_in_place(host) else { return };
        let now = level.game_time(host).unwrap_or(0);
        let mut amount = read_tank(&fields.nbt);
        if amount < OVERDRIVE_CAPACITY && now % 10 == 0 {
            for (step, _) in NEIGHBORS {
                let neighbor = offset(pos, step);
                if block_id(host, level, neighbor) != "sandstorm:synaptic_condenser" {
                    continue;
                }
                let Some((entity, held)) = tank_of(host, level, neighbor) else { continue };
                let pulled = held.min(OVERDRIVE_CAPACITY - amount);
                if pulled > 0 {
                    set_tank(host, entity, held - pulled);
                    amount += pulled;
                    break;
                }
            }
        }
        let mut working = false;
        if amount > 0 {
            for (step, _) in NEIGHBORS {
                let neighbor = offset(pos, step);
                if !boost(host, level, neighbor) {
                    continue;
                }
                working = true;
                if now % 2 == 0 {
                    amount = (amount - 1).max(0);
                }
                if now % 6 == 0 {
                    particles(host, level, "minecraft:happy_villager", center(neighbor, 0.5), [0.1; 3], 0.02, 2);
                }
            }
        }
        write_tank(&mut fields.nbt, FLUID, amount);
        write_int(&mut fields.nbt, "active", i32::from(working));
    }
}

#[derive(Clone, Copy)]
struct TerminalEntity;

#[mod_api::horizon_part]
impl BlockPart for TerminalEntity {}

#[mod_api::horizon_part]
impl BlockEntityPart for TerminalEntity {}

pub fn register(r: &mut dyn Registrar) {
    declare(r, Box::new(BiosphereDoor));
    container(r, CONSOLE_BLOCK, 1, layout::CONSOLE, &[], &[], &[], &[], &[]);
    declare(r, Box::new(GridConsole));
    let block = r.block_key(&format!("sandstorm:{OVERDRIVE}"));
    let mut tanks = ModFluidTanks::default();
    tanks.tanks = vec![OVERDRIVE_CAPACITY];
    tanks.faces = std::array::from_fn(|_| vec![0]);
    tanks.inputs = vec![0];
    tanks.outputs = Vec::new();
    tanks.filters = vec![vec![FLUID.to_owned()]];
    r.block_fluids(&block, tanks);
    declare(r, Box::new(Overdrive));
    r.block_part(block, crate::proc_synaptic::ClickPart(crate::proc_synaptic::Click::Overdrive));
    let terminal = r.block_entity_type(TERMINAL).blocks(&[TERMINAL]).build();
    r.block_entity_part(&terminal, TerminalEntity).expect("quantum terminal block entity");
}

#[cfg(test)]
mod gap3_grid_rules {
    use super::*;

    #[test]
    fn grid_status_follows_the_java_console() {
        assert_eq!(grid_status(0, 0, 0, 0), 3);
        assert_eq!(grid_status(0, 10, 100, 0), 3);
        assert_eq!(grid_status(0, 10, 100, 1), 2);
        assert_eq!(grid_status(60, 100, 100, 0), 1);
        assert_eq!(grid_status(60, 10, 100, 0), 0);
    }
}
