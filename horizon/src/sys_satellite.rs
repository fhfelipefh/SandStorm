use crate::sys_util as util;
use mod_api::{
    AttachmentCodec, AttachmentType, BlockEntityPart, BlockPart, Compound, Hand, Holder, HostSide, InteractionResult,
    ItemPart, ItemStack, LightLayer, Registrar, ServerHost, SoundSource, Text, UseItemEvent, UseItemOnEvent,
    UseWithoutItemEvent,
};

pub const ACTIVE_TAG: &str = "sandstorm.satellite_active";
pub const MASS_DRIVER: &str = "sandstorm:orbital_mass_driver";
pub const GROUND_STATION: &str = "sandstorm:orbital_ground_station";
const STRIKE_RADIUS: f64 = 16.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Kind {
    Survey,
    WeatherRecon,
    SolarReflector,
    SarGeological,
    KineticLance,
}

pub const KINDS: [Kind; 5] =
    [Kind::Survey, Kind::WeatherRecon, Kind::SolarReflector, Kind::SarGeological, Kind::KineticLance];

impl Kind {
    pub fn id(self) -> &'static str {
        match self {
            Self::Survey => "survey",
            Self::WeatherRecon => "weather_recon",
            Self::SolarReflector => "solar_reflector",
            Self::SarGeological => "sar_geological",
            Self::KineticLance => "kinetic_lance",
        }
    }

    pub fn item(self) -> &'static str {
        match self {
            Self::Survey => "sandstorm:orbital_survey_satellite",
            Self::WeatherRecon => "sandstorm:weather_recon_satellite",
            Self::SolarReflector => "sandstorm:orbital_solar_reflector_satellite",
            Self::SarGeological => "sandstorm:sar_geological_satellite",
            Self::KineticLance => "sandstorm:orbital_kinetic_lance_satellite",
        }
    }

    pub fn of_item(item: &str) -> Option<Self> {
        KINDS.into_iter().find(|kind| kind.item() == item)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Network {
    pub count: i32,
    pub launch_time: i64,
    pub flags: [bool; 5],
}

impl Network {
    pub fn launch(&mut self, kind: Kind, now: i64) {
        self.count += 1;
        self.launch_time = now;
        self.flags[kind as usize] = true;
    }

    pub fn has(&self, kind: Kind) -> bool {
        self.flags[kind as usize]
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Reserve {
    pub energy: i64,
    pub updated: i64,
    pub ready_at: i64,
}

#[derive(Clone, Copy)]
pub struct Plant {
    pub capacity: i64,
    pub per_tick: i64,
    pub cost: i64,
    pub cooldown: i64,
}

pub const DRIVER_PLANT: Plant = Plant { capacity: 500_000, per_tick: 500, cost: 250_000, cooldown: 100 };
pub const STATION_PLANT: Plant = Plant { capacity: 100_000, per_tick: 100, cost: 20_000, cooldown: 0 };

impl Reserve {
    pub fn full(plant: Plant) -> Self {
        Self { energy: plant.capacity, updated: 0, ready_at: 0 }
    }

    pub fn recharge(&mut self, plant: Plant, now: i64) {
        let gained = (now - self.updated).max(0).saturating_mul(plant.per_tick);
        self.energy = self.energy.saturating_add(gained).min(plant.capacity);
        self.updated = now;
    }

    pub fn spend(&mut self, plant: Plant, now: i64) -> bool {
        self.recharge(plant, now);
        if self.energy < plant.cost || now < self.ready_at {
            return false;
        }
        self.energy -= plant.cost;
        self.ready_at = now + plant.cooldown;
        true
    }

    fn encode(&self) -> Compound {
        let mut tag = Compound::new();
        util::put_long(&mut tag, "energy", self.energy);
        util::put_long(&mut tag, "updated", self.updated);
        util::put_long(&mut tag, "ready_at", self.ready_at);
        tag
    }

    fn decode(tag: &Compound) -> Self {
        Self {
            energy: util::long(tag, "energy"),
            updated: util::long(tag, "updated"),
            ready_at: util::long(tag, "ready_at"),
        }
    }
}

static NETWORK: AttachmentType<Network> = AttachmentType {
    namespace: "sandstorm",
    name: "satellite_network",
    default: Network::default,
    codec: Some(AttachmentCodec {
        encode: |value| {
            let mut tag = Compound::new();
            util::put_int(&mut tag, "satellite_count", value.count);
            util::put_long(&mut tag, "launch_game_time", value.launch_time);
            for kind in KINDS {
                util::put_flag(&mut tag, kind.id(), value.has(kind));
            }
            Ok(tag)
        },
        decode: |tag| {
            Ok(Network {
                count: util::int(tag, "satellite_count"),
                launch_time: util::long(tag, "launch_game_time"),
                flags: KINDS.map(|kind| util::flag(tag, kind.id())),
            })
        },
    }),
    copy_on_death: false,
    sync: false,
};

pub static DRIVER: AttachmentType<Reserve> = AttachmentType {
    namespace: "sandstorm",
    name: "mass_driver",
    default: || Reserve::full(DRIVER_PLANT),
    codec: Some(AttachmentCodec { encode: |value| Ok(value.encode()), decode: |tag| Ok(Reserve::decode(tag)) }),
    copy_on_death: false,
    sync: false,
};

static STATION: AttachmentType<Reserve> = AttachmentType {
    namespace: "sandstorm",
    name: "ground_station",
    default: || Reserve::full(STATION_PLANT),
    codec: Some(AttachmentCodec { encode: |value| Ok(value.encode()), decode: |tag| Ok(Reserve::decode(tag)) }),
    copy_on_death: false,
    sync: false,
};

fn now(host: &dyn ServerHost) -> i64 {
    host.level(host.dimension()).and_then(|level| level.game_time(host)).unwrap_or(0)
}

pub fn network(host: &mut dyn ServerHost) -> Network {
    NETWORK.get(host.attachments(), Holder::Level).unwrap_or_default()
}

pub fn sees_sky(host: &dyn ServerHost, above: [i32; 3]) -> bool {
    host.level(host.dimension()).and_then(|level| level.brightness(host, LightLayer::Sky, above)) == Some(15)
}

fn blocked(host: &mut dyn ServerHost, player: u128) {
    util::action_bar(host, player, util::key("telemetry.sandstorm.satellite_launch_blocked"));
}

pub fn launch(host: &mut dyn ServerHost, player: u128, kind: Kind, at: [f64; 3]) {
    let mut value = network(host);
    value.launch(kind, now(host));
    let _ = NETWORK.set(host.attachments(), Holder::Level, value);
    util::tell(host, player, util::key(&format!("telemetry.sandstorm.satellite_deployed_{}", kind.id())));
    util::sound(host, at, "minecraft:entity.firework_rocket.launch", SoundSource::Players, 1.5, 0.6);
    util::sound(host, at, "minecraft:block.beacon.activate", SoundSource::Players, 1.2, 1.5);
    crate::sys_quest::complete_condition(host, player, ACTIVE_TAG);
}

fn consume_held(host: &mut dyn ServerHost, player: u128, hand: Hand, stack: &ItemStack) {
    let Some(handle) = host.player(player) else { return };
    if handle.is_creative(host) == Some(true) {
        return;
    }
    let slot = match hand {
        Hand::Main => handle.selected_slot(host).map(|slot| slot as u32),
        _ => Some(40),
    };
    if let Some(slot) = slot {
        util::set_slot(host, player, slot, stack.clone().shrink(1));
    }
}

pub struct SatelliteItem(Kind);

#[mod_api::horizon_part]
impl ItemPart for SatelliteItem {
    fn use_item(&self, host: HostSide<'_>, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else { return Some(InteractionResult::Success) };
        let player = event.player;
        let at = util::position(host, player)?;
        let mut above = util::block_of(at);
        above[1] += 1;
        if !sees_sky(host, above) {
            blocked(host, player);
            return Some(InteractionResult::Fail);
        }
        launch(host, player, self.0, at);
        consume_held(host, player, event.hand, event.stack);
        Some(InteractionResult::Success)
    }
}

pub struct MassDriverPart;

#[mod_api::horizon_part]
impl BlockPart for MassDriverPart {
    fn use_item_on(&self, host: &mut dyn ServerHost, event: &mut UseItemOnEvent<'_>) -> Option<InteractionResult> {
        let stack = event.click.stack?;
        let kind = Kind::of_item(&util::item_id(host, stack))?;
        let player = event.click.player;
        let pos = event.click.pos;
        if !sees_sky(host, [pos[0], pos[1] + 1, pos[2]]) {
            blocked(host, player);
            return Some(InteractionResult::Fail);
        }
        let time = now(host);
        let mut reserve = DRIVER.get(host.attachments(), Holder::BlockEntity(pos)).ok()?;
        let fired = reserve.spend(DRIVER_PLANT, time);
        let energy = reserve.energy;
        let _ = DRIVER.set(host.attachments(), Holder::BlockEntity(pos), reserve);
        if !fired {
            let line = format!("Mass driver charging: {energy}/{}", DRIVER_PLANT.cost);
            util::action_bar(host, player, Text::literal(line));
            return Some(InteractionResult::Fail);
        }
        consume_held(host, player, event.click.hand, stack);
        launch(host, player, kind, util::center(pos));
        let name = util::key(&format!("item.{}", kind.item().replace(':', ".")));
        util::tell(host, player, util::key_with("telemetry.sandstorm.mass_driver_launch_success", vec![name]));
        Some(InteractionResult::Success)
    }
}

pub fn linked(host: &mut dyn ServerHost) -> bool {
    network(host).count > 0
}

pub fn ui_state(host: &mut dyn ServerHost, pos: [i32; 3]) -> (i32, String, i64) {
    let value = network(host);
    let online: Vec<&str> = KINDS.into_iter().filter(|kind| value.has(*kind)).map(Kind::id).collect();
    let time = now(host);
    let mut reserve = STATION.get(host.attachments(), Holder::BlockEntity(pos)).unwrap_or_else(|_| Reserve::full(STATION_PLANT));
    reserve.recharge(STATION_PLANT, time);
    (value.count, online.join(", "), reserve.energy)
}

pub fn strike(host: &mut dyn ServerHost, player: u128, pos: [i32; 3]) {
    if !network(host).has(Kind::KineticLance) {
        util::action_bar(host, player, Text::literal("No kinetic lance satellite in orbit."));
        return;
    }
    let Some(target) = util::position(host, player) else { return };
    let time = now(host);
    let Ok(mut reserve) = STATION.get(host.attachments(), Holder::BlockEntity(pos)) else { return };
    let fired = reserve.spend(STATION_PLANT, time);
    let _ = STATION.set(host.attachments(), Holder::BlockEntity(pos), reserve);
    if !fired {
        util::action_bar(host, player, Text::literal("Ground station is charging."));
        return;
    }
    let block = util::block_of(target);
    let min = block.map(|axis| f64::from(axis) - STRIKE_RADIUS);
    let max = block.map(|axis| f64::from(axis) + 1.0 + STRIKE_RADIUS);
    let dimension = host.dimension();
    let Some(level) = host.level(dimension) else { return };
    let caller = host.player(player).map(|player| player.entity());
    let mut hits = 0;
    for entity in level.entities_in(host, min, max).unwrap_or_default() {
        if Some(entity) == caller || host.living(entity).is_none() {
            continue;
        }
        if entity.hurt(host, "minecraft:out_of_world", 100.0, None, None) == Some(true) {
            hits += 1;
        }
    }
    util::sound(host, target, "minecraft:entity.generic.explode", SoundSource::Weather, 3.0, 0.9);
    let arguments = [block[0], block[1], block[2], hits].map(|value| Text::literal(value.to_string()));
    util::tell(host, player, util::key_with("telemetry.sandstorm.kinetic_strike_impact", arguments.to_vec()));
}

pub struct GroundStationPart;

#[mod_api::horizon_part]
impl BlockPart for GroundStationPart {
    fn use_without_item(&self, host: &mut dyn ServerHost, event: &mut UseWithoutItemEvent<'_>) -> Option<InteractionResult> {
        let player = event.click.player;
        if util::sneaking(host, player) {
            strike(host, player, event.click.pos);
            return Some(InteractionResult::Success);
        }
        if crate::ui_console::open(host, player, crate::ui_console::Console::Station, Some(event.click.pos)) {
            return Some(InteractionResult::Success);
        }
        let value = network(host);
        let online: Vec<&str> = KINDS.into_iter().filter(|kind| value.has(*kind)).map(Kind::id).collect();
        let line = format!("Satellites in orbit: {} [{}]", value.count, online.join(", "));
        util::tell(host, player, Text::literal(line));
        Some(InteractionResult::Success)
    }
}

pub struct OrbitalEntity;

#[mod_api::horizon_part]
impl BlockPart for OrbitalEntity {}

#[mod_api::horizon_part]
impl BlockEntityPart for OrbitalEntity {}

pub fn register(r: &mut dyn Registrar) {
    for kind in KINDS {
        let item = r.item_key(kind.item());
        r.item_part(item, SatelliteItem(kind));
    }
    let driver = r.block_key(MASS_DRIVER);
    r.block_part(driver, MassDriverPart);
    let station = r.block_key(GROUND_STATION);
    r.block_part(station, GroundStationPart);
    for name in ["orbital_ground_station"] {
        let kind = r.block_entity_type(name).blocks(&[name]).build();
        r.block_entity_part(&kind, OrbitalEntity).expect("native orbital block entity");
    }
}

#[cfg(test)]
mod sys_satellite_rules {
    use super::*;

    #[test]
    fn launches_accumulate_and_flag_only_their_kind() {
        let mut network = Network::default();
        network.launch(Kind::Survey, 5);
        network.launch(Kind::KineticLance, 9);
        assert_eq!((network.count, network.launch_time), (2, 9));
        assert!(network.has(Kind::KineticLance) && !network.has(Kind::WeatherRecon));
    }

    #[test]
    fn mass_driver_needs_energy_and_cooldown() {
        let mut reserve = Reserve::full(DRIVER_PLANT);
        assert!(reserve.spend(DRIVER_PLANT, 0));
        assert!(!reserve.spend(DRIVER_PLANT, 50));
        assert!(reserve.spend(DRIVER_PLANT, 100));
        assert!(!reserve.spend(DRIVER_PLANT, 200));
        assert!(reserve.spend(DRIVER_PLANT, 700));
        assert_eq!(Reserve::decode(&reserve.encode()), reserve);
    }

    #[test]
    fn every_satellite_item_maps_back_to_its_kind() {
        for kind in KINDS {
            assert_eq!(Kind::of_item(kind.item()), Some(kind));
        }
        assert_eq!(Kind::of_item("minecraft:stick"), None);
    }
}
