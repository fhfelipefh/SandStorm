use crate::item_fx as fx;
use crate::item_suit;
use crate::more_common as common;
use crate::more_inventory;
use crate::radar::{self, AnomalyTarget};
use mod_api::{
    Hand, HostSide, InteractionResult, ItemPart, ItemStack, LevelRef, PlayerRef, Registrar, ServerHost, Text,
    UseItemEvent, UseOnEvent,
};

pub const RADAR: &str = "sandstorm:anomaly_radar";
pub const ANALYZER: &str = "sandstorm:atmospheric_analyzer";
pub const PROBE: &str = "sandstorm:sand_depth_probe";
pub const DRONE: &str = "sandstorm:geological_surveyor_drone";
pub const TREMOR: &str = "sandstorm:subdermal_tremor_sensor";
pub const COOLER: &str = "sandstorm:cryo_cell_cooler";
pub const CARTRIDGE: &str = "sandstorm:synaptic_cartridge";

const RADAR_RADIUS: i32 = 96;
const PROBE_DEPTH: i32 = 5;
const DRONE_DEPTH: i32 = 48;
const WORM_RADIUS: f64 = 64.0;
const COOLER_DAMAGE_LIMIT: u32 = 600;
const STORED_XP: &str = "stored_xp";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Device {
    Radar,
    Analyzer,
    Probe,
    Drone,
    Tremor,
    Cooler,
    Cartridge,
}

impl Device {
    pub const ALL: [Device; 7] = [
        Device::Radar,
        Device::Analyzer,
        Device::Probe,
        Device::Drone,
        Device::Tremor,
        Device::Cooler,
        Device::Cartridge,
    ];

    pub fn item(self) -> &'static str {
        match self {
            Self::Radar => RADAR,
            Self::Analyzer => ANALYZER,
            Self::Probe => PROBE,
            Self::Drone => DRONE,
            Self::Tremor => TREMOR,
            Self::Cooler => COOLER,
            Self::Cartridge => CARTRIDGE,
        }
    }
}

pub fn xp_to_next(level: i32) -> i32 {
    if level >= 30 {
        112 + (level - 30) * 9
    } else if level >= 15 {
        37 + (level - 15) * 5
    } else {
        7 + level * 2
    }
}

pub fn xp_for_level(level: i32) -> i64 {
    let n = i64::from(level.max(0));
    if n <= 16 {
        n * n + 6 * n
    } else if n <= 31 {
        (2.5 * (n * n) as f64 - 40.5 * n as f64 + 360.0) as i64
    } else {
        (4.5 * (n * n) as f64 - 162.5 * n as f64 + 2220.0) as i64
    }
}

pub fn level_for_xp(xp: i64) -> i32 {
    let mut level = 0;
    while level < 10_000 && xp_for_level(level + 1) <= xp {
        level += 1;
    }
    level
}

pub fn drained(level: i32, points: i32, amount: i32) -> (i32, i32) {
    let mut level = level;
    let mut points = points - amount;
    while points < 0 && level > 0 {
        level -= 1;
        points += xp_to_next(level);
    }
    (level, points.max(0))
}

pub fn radar_kind(block: &str) -> Option<&'static str> {
    match block {
        "sandstorm:chemical_refinery" | "sandstorm:radioactive_waste_barrel" => Some("fuel_silo"),
        "sandstorm:vault_door_controller"
        | "sandstorm:cryostasis_pod"
        | "sandstorm:cryo_revival_vat"
        | "sandstorm:seismic_resonance_catalyst" => Some("seismic_vault"),
        "sandstorm:buried_tech_ruins" => Some("buried_ruins"),
        "sandstorm:ancient_data_core" | "sandstorm:tactical_radar_console" | "sandstorm:broken_radar_console" => {
            Some("outpost_terminal")
        }
        _ => None,
    }
}

fn say(host: &mut dyn ServerHost, player: PlayerRef, key: &str, arguments: Vec<String>) {
    let arguments = arguments.into_iter().map(Text::literal).collect();
    let _ = player.tell(host, Text::translate(key, arguments));
}

fn overlay(host: &mut dyn ServerHost, player: PlayerRef, key: &str, arguments: Vec<String>) {
    let arguments = arguments.into_iter().map(Text::literal).collect();
    let _ = player.action_bar(host, Text::translate(key, arguments));
}

fn player_sound(host: &mut dyn ServerHost, level: LevelRef, at: [f64; 3], id: &str, volume: f32, pitch: f32) {
    let id = if id.contains(':') { id.to_owned() } else { format!("minecraft:{id}") };
    fx::sound(host, level, at, &id, volume, pitch);
}

struct User {
    player: PlayerRef,
    level: LevelRef,
    at: [f64; 3],
}

fn user(host: &dyn ServerHost, uuid: u128) -> Option<User> {
    let player = host.player(uuid)?;
    Some(User { player, level: player.level(host)?, at: player.entity().position(host)? })
}

fn scan_radar(host: &mut dyn ServerHost, user: &User) {
    let level = user.level;
    let center = fx::block_of(user.at);
    let mut found: Vec<AnomalyTarget> = Vec::new();
    let mut add = |pos: [i32; 3], kind: &str| {
        let near = found.iter().any(|ping| {
            let square = (ping.x - pos[0]).pow(2) + (ping.y - pos[1]).pow(2) + (ping.z - pos[2]).pow(2);
            ping.anomaly_type == kind && square < 256
        });
        if !near {
            found.push(AnomalyTarget { x: pos[0], y: pos[1], z: pos[2], anomaly_type: kind.to_owned() });
        }
    };
    let low = [center[0] - RADAR_RADIUS, center[1] - 32, center[2] - RADAR_RADIUS];
    let high = [center[0] + RADAR_RADIUS, center[1] + 32, center[2] + RADAR_RADIUS];
    for entity in level.block_entities(host, low, high).unwrap_or_default() {
        if let Some(kind) = radar_kind(&common::block_id(host, level, entity.pos)) {
            add(entity.pos, kind);
        }
    }
    for x in (low[0]..=high[0]).step_by(4) {
        for z in (low[2]..=high[2]).step_by(4) {
            if !level.is_loaded(host, [x, center[1], z]) {
                continue;
            }
            for y in (low[1]..=high[1]).step_by(2) {
                if let Some(kind) = radar_kind(&common::block_id(host, level, [x, y, z])) {
                    add([x, y, z], kind);
                    break;
                }
            }
        }
    }
    let closest =
        radar::find_closest_anomaly(center[0], center[1], center[2], Some(&found), f64::from(RADAR_RADIUS));
    let storm = crate::event_weather::is_active() && crate::event_weather::intensity() >= 0.70;
    crate::ui2_radar::open(host, user.player.uuid(), center, storm, &found);
    if storm {
        overlay(host, user.player, "telemetry.sandstorm.radar_interference", Vec::new());
        player_sound(host, level, user.at, "block.redstone_torch.burnout", 0.9, 0.6);
        player_sound(host, level, user.at, "entity.item.break", 0.7, 1.4);
        if let Some(result) = closest {
            let distance = ((result.horizontal_distance * (0.6 + fx::random_unit() * 0.8)) as i32).max(5);
            let noise = ["???", "ERR", "!#$", "~~~", "NaN"][(fx::random_unit() * 5.0) as usize % 5];
            let arguments = vec![distance.to_string(), noise.to_owned()];
            say(host, user.player, "telemetry.sandstorm.radar_signal_corrupted", arguments);
        }
    } else if let Some(result) = closest {
        let arguments = vec![(result.horizontal_distance as i32).to_string(), result.cardinal_direction.to_owned()];
        overlay(host, user.player, "telemetry.sandstorm.radar_signal", arguments);
        player_sound(host, level, user.at, "sandstorm:item.anomaly_radar.ping", 0.9, 1.8);
    } else {
        overlay(host, user.player, "telemetry.sandstorm.radar_none", Vec::new());
        player_sound(host, level, user.at, "ui.button.click", 0.6, 0.8);
    }
}

fn analyze(host: &mut dyn ServerHost, user: &User) {
    let level = user.level;
    let center = fx::block_of(user.at);
    let found = (-16..=16).any(|dy| {
        (-32..=32).any(|dx| {
            (-32..=32).any(|dz| {
                let pos = [center[0] + dx, center[1] + dy, center[2] + dz];
                common::block_id(host, level, pos) == "sandstorm:atmospheric_terraformer"
            })
        })
    });
    if found {
        overlay(host, user.player, "telemetry.sandstorm.analyzer_active_signal", vec!["64".to_owned()]);
        player_sound(host, level, user.at, "sandstorm:item.atmospheric_analyzer.scan", 1.0, 1.5);
    } else {
        overlay(host, user.player, "telemetry.sandstorm.analyzer_no_signal", Vec::new());
        player_sound(host, level, user.at, "ui.button.click", 0.6, 0.8);
    }
}

pub fn cavity_depth(air_and_solid: impl Fn(i32) -> (bool, bool)) -> Option<i32> {
    let mut passed = false;
    for depth in 1..=PROBE_DEPTH {
        let (air, solid) = air_and_solid(depth);
        if solid {
            passed = true;
        } else if air && passed {
            return Some(depth);
        }
    }
    None
}

fn probe(host: &dyn ServerHost, level: LevelRef, start: [i32; 3]) -> Option<i32> {
    cavity_depth(|depth| {
        let id = common::block_id(host, level, [start[0], start[1] - depth, start[2]]);
        let air = matches!(id.as_str(), "minecraft:air" | "minecraft:cave_air");
        (air, !air && id != "minecraft:water" && id != "minecraft:lava")
    })
}

fn survey(host: &mut dyn ServerHost, user: &User) {
    let level = user.level;
    let [x, y, z] = fx::block_of(user.at);
    let bottom = level.height(host).map_or(-64, |(low, _)| low).max(y - DRONE_DEPTH);
    player_sound(host, level, user.at, "block.beacon.activate", 1.0, 1.6);
    let above = [user.at[0], user.at[1] + 0.2, user.at[2]];
    common::particles(host, level, "sonic_boom", above, [0.0; 3], 0.0, 1);
    let mut cryo = None;
    let mut cavity = None;
    let mut minerals = 0;
    for level_y in (bottom..=y - 3).rev() {
        for dx in -2..=2 {
            for dz in -2..=2 {
                let pos = [x + dx, level_y, z + dz];
                match common::block_id(host, level, pos).as_str() {
                    "sandstorm:cryo_reactor_core"
                    | "sandstorm:cryostasis_pod"
                    | "sandstorm:brittle_permafrost"
                    | "sandstorm:subglacial_ice_spike" => {
                        cryo.get_or_insert(y - level_y);
                    }
                    "sandstorm:piezo_quartz_block"
                    | "sandstorm:budding_piezo_quartz"
                    | "sandstorm:fossilized_amber"
                    | "sandstorm:deep_core_borehole"
                    | "sandstorm:litho_plasma_extractor"
                    | "sandstorm:ancient_data_core"
                    | "sandstorm:buried_tech_ruins"
                    | "minecraft:diamond_ore"
                    | "minecraft:deepslate_diamond_ore"
                    | "minecraft:ancient_debris" => minerals += 1,
                    "minecraft:air" | "minecraft:cave_air" if cavity.is_none() && level_y < y - 6 => {
                        let ceiling = common::block_id(host, level, [pos[0], level_y + 3, pos[2]]);
                        if !matches!(ceiling.as_str(), "minecraft:air" | "minecraft:cave_air") {
                            cavity = Some(level_y);
                        }
                    }
                    _ => {}
                }
            }
        }
    }
    if let Some(depth) = cryo {
        say(host, user.player, "hud.sandstorm.surveyor_drone.cryo_signature", vec![depth.to_string()]);
    } else if let Some(found) = cavity {
        let arguments = vec![found.to_string(), (y - found).to_string()];
        say(host, user.player, "hud.sandstorm.surveyor_drone.cavity_found", arguments);
    }
    if minerals > 0 {
        say(host, user.player, "hud.sandstorm.surveyor_drone.minerals_found", vec![minerals.to_string()]);
    }
    if cryo.is_none() && cavity.is_none() && minerals == 0 {
        say(host, user.player, "hud.sandstorm.surveyor_drone.no_anomalies", Vec::new());
    }
}

fn worms(host: &dyn ServerHost, level: LevelRef, at: [f64; 3]) -> Vec<[f64; 3]> {
    fx::around(host, level, at, WORM_RADIUS, None)
        .into_iter()
        .filter(|(entity, _)| fx::kind_id(host, *entity).ends_with("sandworm"))
        .filter_map(|(entity, _)| entity.position(host))
        .collect()
}

pub fn compass(from: [f64; 3], to: [f64; 3]) -> &'static str {
    let angle = ((to[2] - from[2]).atan2(to[0] - from[0]).to_degrees() - 90.0).rem_euclid(360.0);
    ["S", "SW", "W", "NW", "N", "NE", "E", "SE"][(((angle + 22.5) / 45.0) as usize) % 8]
}

fn absorb(host: &mut dyn ServerHost, user: &User, hand: Hand) {
    let Some(living) = host.living(user.player.entity()) else {
        return;
    };
    let Some(mut stack) = living.hand_item(host, hand) else {
        return;
    };
    let stored = more_inventory::int(&stack, STORED_XP);
    let Some(experience) = user.player.experience(host) else {
        return;
    };
    let points = (experience.progress * xp_to_next(experience.level) as f32) as i32;
    let mut held = stored;
    if user.player.entity().is_shift_key_down(host) == Some(true) {
        if stored > 0 {
            let amount = stored.min(xp_to_next(experience.level));
            user.player.give_experience_points(host, amount as u32);
            held = stored - amount;
        }
    } else {
        let amount = if experience.level > 0 { xp_to_next(experience.level - 1) } else { points };
        if amount > 0 {
            let (level, rest) = drained(experience.level, points, amount);
            user.player.set_experience_levels(host, level);
            user.player.set_experience_points(host, rest);
            held = stored.saturating_add(amount);
        }
    }
    if held != stored && more_inventory::set_int(&mut stack, STORED_XP, held) {
        let _ = living.set_hand_item(host, hand, Some(stack));
        let name = if held > stored { "glow" } else { "sculk_soul" };
        let above = [user.at[0], user.at[1] + 1.0, user.at[2]];
        common::particles(host, user.level, name, above, [0.2; 3], 0.02, 8);
    }
    let line = format!(
        "§3[CARTUCHO SINÁPTICO] §b{held} pts §a(~Nvl {})",
        level_for_xp(i64::from(held))
    );
    let _ = user.player.action_bar(host, Text::literal(line));
}

fn chill(host: &mut dyn ServerHost, user: &User, hand: Hand) -> Option<InteractionResult> {
    let living = host.living(user.player.entity())?;
    let stack = living.hand_item(host, hand)?;
    if stack.damage() + 10 >= COOLER_DAMAGE_LIMIT {
        return Some(InteractionResult::Fail);
    }
    user.player.set_item_cooldown(host, COOLER, 60);
    item_suit::set_temperature(host, user.player, 37.0);
    user.player.entity().clear_fire(host);
    fx::effect(host, living, "fire_resistance", 200, 0);
    if user.player.is_creative(host) != Some(true) {
        living.hurt_and_break(host, fx::hand_slot(hand), 30);
    }
    let above = [user.at[0], user.at[1] + 1.0, user.at[2]];
    common::particles(host, user.level, "snowflake", above, [0.4, 0.5, 0.4], 0.08, 25);
    player_sound(host, user.level, user.at, "entity.player.hurt_freeze", 1.2, 1.2);
    Some(InteractionResult::Success)
}

#[derive(Clone, Copy)]
pub struct DevicePart(pub Device);

#[mod_api::horizon_part]
impl ItemPart for DevicePart {
    fn use_item(&self, host: HostSide, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return Some(InteractionResult::Success);
        };
        let user = user(host, event.player)?;
        match self.0 {
            Device::Radar => {
                user.player.set_item_cooldown(host, RADAR, 20);
                scan_radar(host, &user);
            }
            Device::Analyzer => {
                user.player.set_item_cooldown(host, ANALYZER, 20);
                analyze(host, &user);
            }
            Device::Probe => {
                if probe(host, user.level, fx::block_of(user.at)).is_some() {
                    overlay(host, user.player, "message.sandstorm.sand_depth_probe.cavity", Vec::new());
                    player_sound(host, user.level, user.at, "block.note_block.bell", 0.8, 1.8);
                } else {
                    overlay(host, user.player, "message.sandstorm.sand_depth_probe.solid", Vec::new());
                    player_sound(host, user.level, user.at, "ui.button.click", 0.5, 1.2);
                }
                if user.player.is_creative(host) != Some(true) {
                    let living = host.living(user.player.entity())?;
                    living.hurt_and_break(host, fx::hand_slot(event.hand), 1);
                }
            }
            Device::Drone => {
                user.player.set_item_cooldown(host, DRONE, 60);
                if user.player.is_creative(host) != Some(true) {
                    let living = host.living(user.player.entity())?;
                    living.hurt_and_break(host, fx::hand_slot(event.hand), 1);
                }
                survey(host, &user);
            }
            Device::Tremor => {
                user.player.set_item_cooldown(host, TREMOR, 40);
                player_sound(host, user.level, user.at, "block.beacon.activate", 0.8, 1.9);
                let count = worms(host, user.level, user.at).len();
                if count == 0 {
                    say(host, user.player, "hud.sandstorm.tremor_sensor.all_clear", Vec::new());
                } else {
                    say(host, user.player, "hud.sandstorm.tremor_sensor.threat_count", vec![count.to_string()]);
                }
            }
            Device::Cooler => return chill(host, &user, event.hand),
            Device::Cartridge => absorb(host, &user, event.hand),
        }
        Some(InteractionResult::Success)
    }

    fn use_on(&self, host: HostSide, event: &mut UseOnEvent<'_>) -> Option<InteractionResult> {
        if self.0 != Device::Cooler || event.stack.damage() == 0 {
            return None;
        }
        let HostSide::Server(host) = host else {
            return None;
        };
        let user = user(host, event.player)?;
        let block = common::block_id(host, user.level, event.pos);
        if !matches!(
            block.as_str(),
            "sandstorm:cryo_reactor_core"
                | "sandstorm:cryo_sprayer"
                | "sandstorm:brittle_permafrost"
                | "sandstorm:subglacial_ice_spike"
                | "minecraft:blue_ice"
                | "minecraft:packed_ice"
        ) {
            return None;
        }
        let living = host.living(user.player.entity())?;
        let mut stack = living.hand_item(host, event.hand)?;
        stack.set_damage(0);
        let _ = living.set_hand_item(host, event.hand, Some(stack));
        common::sound(host, user.level, event.pos, "block.brewing_stand.brew", 1.0, 1.5);
        let above = [event.pos[0] as f64 + 0.5, event.pos[1] as f64 + 1.0, event.pos[2] as f64 + 0.5];
        common::particles(host, user.level, "snowflake", above, [0.3; 3], 0.05, 15);
        say(host, user.player, "hud.sandstorm.cryo_cell_cooler.recharged", Vec::new());
        Some(InteractionResult::Success)
    }
}

fn holds(host: &dyn ServerHost, player: PlayerRef, id: &str) -> bool {
    host.living(player.entity()).is_some_and(|living| {
        [Hand::Main, Hand::Off]
            .into_iter()
            .any(|hand| living.hand_item(host, hand).is_some_and(|stack| fx::item_id(host, &stack) == id))
    })
}

fn carried(host: &dyn ServerHost, player: PlayerRef, id: &str) -> Option<(u32, ItemStack)> {
    player.inventory_slots(host)?.into_iter().find(|(_, stack)| fx::item_id(host, stack) == id)
}

fn cool_passively(host: &mut dyn ServerHost, player: PlayerRef) {
    let Some((slot, mut stack)) = carried(host, player, COOLER) else {
        return;
    };
    let temperature = item_suit::charge(host, player).temperature;
    if temperature <= 37.5 {
        return;
    }
    item_suit::set_temperature(host, player, (temperature - 1.2).max(37.0));
    if player.is_creative(host) != Some(true) {
        let damage = stack.damage() + 1;
        stack.set_damage(damage);
        let _ = player.set_inventory_slot(host, slot, (damage < COOLER_DAMAGE_LIMIT).then_some(stack));
    }
    if let (Some(level), Some(at)) = (player.level(host), player.entity().position(host)) {
        common::particles(host, level, "snowflake", [at[0], at[1] + 1.0, at[2]], [0.2; 3], 0.02, 3);
    }
}

fn sense_worms(host: &mut dyn ServerHost, player: PlayerRef) {
    if carried(host, player, TREMOR).is_none() {
        return;
    }
    let (Some(level), Some(at)) = (player.level(host), player.entity().position(host)) else {
        return;
    };
    let square = |pos: &[f64; 3]| (0..3).map(|axis| (pos[axis] - at[axis]).powi(2)).sum::<f64>();
    let closest = worms(host, level, at).into_iter().min_by(|a, b| square(a).total_cmp(&square(b)));
    if let Some(worm) = closest {
        let arguments = vec![(square(&worm).sqrt() as i32).to_string(), compass(at, worm).to_owned()];
        overlay(host, player, "hud.sandstorm.tremor_sensor.worm_detected", arguments);
        player_sound(host, level, at, "entity.experience_orb.pickup", 0.5, 1.8);
    }
}

pub fn tick(host: &mut dyn ServerHost) {
    let dimension = host.dimension();
    let Some(now) = host.level(dimension).and_then(|level| level.game_time(host)) else {
        return;
    };
    if now % 20 != 0 {
        return;
    }
    for player in crate::event_world::players(host) {
        cool_passively(host, player);
        sense_worms(host, player);
        if holds(host, player, PROBE)
            && let (Some(level), Some(at)) = (player.level(host), player.entity().position(host))
            && probe(host, level, fx::block_of(at)).is_some()
        {
            overlay(host, player, "message.sandstorm.sand_depth_probe.cavity", Vec::new());
            player_sound(host, level, at, "ui.button.click", 0.35, 1.8);
        }
    }
}

pub fn register(r: &mut dyn Registrar) {
    for device in Device::ALL {
        let key = r.item_key(device.item());
        r.item_part(key, DevicePart(device));
    }
}

#[cfg(test)]
mod more_devices_rules {
    use super::*;

    #[test]
    fn experience_tables_agree_with_each_other() {
        for level in 0..40 {
            assert_eq!(xp_for_level(level + 1) - xp_for_level(level), i64::from(xp_to_next(level)));
        }
        assert_eq!(level_for_xp(xp_for_level(30)), 30);
    }

    #[test]
    fn draining_one_level_keeps_the_partial_progress() {
        assert_eq!(drained(5, 3, xp_to_next(4)), (4, 3));
        assert_eq!(drained(0, 4, 4), (0, 0));
    }

    #[test]
    fn a_cavity_needs_solid_ground_above_it() {
        assert_eq!(cavity_depth(|depth| (depth == 3, depth < 3)), Some(3));
        assert_eq!(cavity_depth(|_| (true, false)), None);
        assert_eq!(cavity_depth(|_| (false, true)), None);
    }

    #[test]
    fn compass_names_the_worm_direction() {
        assert_eq!(compass([0.0; 3], [0.0, 0.0, 10.0]), "S");
        assert_eq!(compass([0.0; 3], [10.0, 0.0, 0.0]), "E");
        assert_eq!(compass([0.0; 3], [-10.0, 0.0, -10.0]), "NW");
    }
}
