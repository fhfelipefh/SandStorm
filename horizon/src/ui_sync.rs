use crate::event_suit::{self, UPGRADE_TAG};
use crate::event_world::{OVERWORLD, block_pos, effect, is_sandstorm_world, is_sheltered, players, remove_effect, tags_of};
use crate::ui2_canvas::{fill_template, tr};
use crate::{event_weather, item_consumables, sys_util as util};
use crate::chip::ExoSuitChip;
use mod_api::{
    ClientHost, ComputeFogColorEvent, GuiLayer, GuiLayerDrawEvent, GuiLayerPlacement, HandlerThread, IPayloadContext,
    IPayloadHandler, KeyRegistration, PayloadBytes, PayloadDeclaration, PayloadDirection, PayloadHandleError, PayloadId,
    PayloadProtocol, PlayerRef, Registrar, RenderFogEvent, ServerHost,
};
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

pub const HUD_CHANNEL: &str = "sandstorm:hud_sync";
pub const LAMP_CHANNEL: &str = "sandstorm:flashlight_toggle";
pub const HUD_LAYER: &str = "sandstorm:survival_hud";
const PERIOD: u64 = 10;
const SIZE: usize = 26;
const MODULE_UPGRADES: [&str; 5] = ["jetpack", "battery", "thermal", "visor", "seismic"];
const DUST: [f32; 3] = [0.74, 0.57, 0.41];
const LAMP_EFFECT_TICKS: i32 = 300;
const WARNING: &str = "hud.sandstorm.hz.magnetic_interference";

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Sync {
    pub storm: u16,
    pub exposed: bool,
    pub armor: u8,
    pub lamp: u8,
    pub energy: i64,
    pub capacity: i64,
    pub temperature: i32,
    pub mugen: bool,
    pub interference: u16,
    pub injector: u8,
    pub stims: u16,
    pub modules: u16,
}

impl Sync {
    pub fn encode(self) -> Vec<u8> {
        let mut bytes = Vec::with_capacity(SIZE);
        bytes.extend(self.storm.to_be_bytes());
        bytes.extend([u8::from(self.exposed), self.armor, self.lamp, u8::from(self.mugen), self.injector, 0]);
        bytes.extend((self.energy.clamp(0, i64::from(u32::MAX)) as u32).to_be_bytes());
        bytes.extend((self.capacity.clamp(0, i64::from(u32::MAX)) as u32).to_be_bytes());
        bytes.extend(self.temperature.to_be_bytes());
        bytes.extend(self.interference.to_be_bytes());
        bytes.extend(self.stims.to_be_bytes());
        bytes.extend(self.modules.to_be_bytes());
        bytes.resize(SIZE, 0);
        bytes
    }

    pub fn decode(bytes: &[u8]) -> Option<Self> {
        if bytes.len() != SIZE {
            return None;
        }
        let word = |at: usize| Some(u32::from_be_bytes(bytes.get(at..at + 4)?.try_into().ok()?));
        Some(Self {
            storm: u16::from_be_bytes([bytes[0], bytes[1]]),
            exposed: bytes[2] != 0,
            armor: bytes[3],
            lamp: bytes[4],
            energy: i64::from(word(8)?),
            capacity: i64::from(word(12)?),
            temperature: word(16)? as i32,
            mugen: bytes[5] != 0,
            injector: bytes[6],
            interference: u16::from_be_bytes([bytes[20], bytes[21]]),
            stims: u16::from_be_bytes([bytes[22], bytes[23]]),
            modules: u16::from_be_bytes([bytes[24], bytes[25]]),
        })
    }

    pub fn intensity(self) -> f32 {
        f32::from(self.storm.min(1000)) / 1000.0
    }
}

pub fn exposure_step(current: f32, target: f32) -> f32 {
    let next = (current + (target - current) * 0.08).clamp(0.0, 1.0);
    if (next - target).abs() < 0.005 { target } else { next }
}

pub fn tinted(rgb: [f32; 3], factor: f32) -> [f32; 3] {
    std::array::from_fn(|channel| rgb[channel] + (DUST[channel] - rgb[channel]) * factor.clamp(0.0, 1.0))
}

pub fn storm_fog(vanilla: [f32; 2], intensity: f32, exposure: f32) -> [f32; 2] {
    let start = 4.0 + (1.0 - intensity) * 8.0;
    let end = 24.0 + (1.0 - intensity) * 44.0;
    let mix = |from: f32, to: f32| from.min(from + (to - from) * exposure);
    [mix(vanilla[0], start), mix(vanilla[1], end)]
}

pub fn lamp_drain(mode: u8, visor: bool) -> i64 {
    let base = if visor { 1 } else { 2 };
    base * match mode {
        0 => 0,
        2 => 2,
        3 => 4,
        _ => 1,
    }
}

pub fn lamp_message(mode: u8) -> &'static str {
    match mode {
        1 => "message.sandstorm.flashlight.low",
        2 => "message.sandstorm.flashlight.medium",
        3 => "message.sandstorm.flashlight.high",
        _ => "message.sandstorm.flashlight.off",
    }
}

struct Server {
    ticks: u64,
    lamps: BTreeMap<u128, u8>,
    toggles: Vec<u128>,
    interference: BTreeMap<u128, u16>,
}

static SERVER: Mutex<Server> =
    Mutex::new(Server { ticks: 0, lamps: BTreeMap::new(), toggles: Vec::new(), interference: BTreeMap::new() });

#[derive(Clone, Copy)]
struct Client {
    sync: Sync,
    exposure: f32,
    ticks: u32,
}

const IDLE: Client = Client {
    sync: Sync {
        storm: 0,
        exposed: false,
        armor: 0,
        lamp: 0,
        energy: 0,
        capacity: 0,
        temperature: 0,
        mugen: false,
        interference: 0,
        injector: 0,
        stims: 0,
        modules: 0,
    },
    exposure: 0.0,
    ticks: 0,
};

static CLIENT: Mutex<Client> = Mutex::new(IDLE);

fn client() -> Client {
    CLIENT.lock().map_or(IDLE, |state| *state)
}

pub fn module_bits(tags: &[String]) -> u16 {
    let has = |wanted: &str| tags.iter().any(|tag| tag == wanted);
    let upgrades = MODULE_UPGRADES.map(|name| has(&format!("{UPGRADE_TAG}{name}")));
    let expanded =
        tags.iter().any(|tag| tag.strip_prefix(event_suit::TIER_TAG).is_some_and(|tier| tier != "0"));
    let chips = [
        has(&event_suit::chip_tag(ExoSuitChip::GliderModule)),
        expanded,
        has(&event_suit::chip_tag(ExoSuitChip::EvasiveReflexThruster)),
        has(&event_suit::chip_tag(ExoSuitChip::AsymptoticInfinityBarrier)),
    ];
    upgrades.into_iter().chain(chips).enumerate().fold(0, |bits, (at, on)| bits | (u16::from(on) << at))
}

pub fn suit_modules() -> Option<u16> {
    let sync = client().sync;
    (sync.capacity > 0).then(|| sync.modules | (u16::from(sync.mugen) << 8))
}

pub fn reset() {
    if let Ok(mut server) = SERVER.lock() {
        server.ticks = 0;
        server.lamps.clear();
        server.toggles.clear();
        server.interference.clear();
    }
}

pub fn interfere(player: u128, ticks: u16) {
    if let Ok(mut server) = SERVER.lock() {
        let held = server.interference.entry(player).or_insert(0);
        *held = (*held).max(ticks);
    }
}

fn take_interference(player: u128) -> u16 {
    let Ok(mut server) = SERVER.lock() else { return 0 };
    let left = server.interference.get(&player).copied().unwrap_or(0);
    if left > PERIOD as u16 {
        server.interference.insert(player, left - PERIOD as u16);
    } else {
        server.interference.remove(&player);
    }
    left
}

pub fn injector_code(readout: Option<(Option<usize>, u32)>) -> (u8, u16) {
    match readout {
        None => (0, 0),
        Some((chosen, total)) => {
            let code = chosen.and_then(|index| u8::try_from(index + 2).ok()).unwrap_or(1);
            (code, u16::try_from(total).unwrap_or(u16::MAX))
        }
    }
}

fn set_lamp(player: u128, mode: u8) {
    if let Ok(mut server) = SERVER.lock() {
        if mode == 0 {
            server.lamps.remove(&player);
        } else {
            server.lamps.insert(player, mode);
        }
    }
}

fn lamp_of(player: u128) -> u8 {
    SERVER.lock().ok().and_then(|server| server.lamps.get(&player).copied()).unwrap_or(0)
}

fn wears_helmet(host: &dyn ServerHost, player: PlayerRef) -> bool {
    let (slot, _, helmet) = event_suit::SUIT_PIECES[0];
    host.living(player.entity())
        .and_then(|living| living.equipment(host, slot))
        .is_some_and(|stack| util::item_id(host, &stack) == helmet)
}

fn switch_off(host: &mut dyn ServerHost, player: PlayerRef) {
    set_lamp(player.uuid(), 0);
    remove_effect(host, player.entity(), "minecraft:night_vision");
}

fn toggle(host: &mut dyn ServerHost, player: PlayerRef) {
    let uuid = player.uuid();
    if !wears_helmet(host, player) {
        util::action_bar(host, uuid, util::key("message.sandstorm.flashlight.require_helmet"));
        return;
    }
    let mode = (lamp_of(uuid) + 1) % 4;
    if mode == 0 {
        switch_off(host, player);
    } else {
        set_lamp(uuid, mode);
        effect(host, player.entity(), "minecraft:night_vision", LAMP_EFFECT_TICKS, 0, false);
    }
    util::action_bar(host, uuid, util::key(lamp_message(mode)));
}

fn player_sync(host: &mut dyn ServerHost, player: PlayerRef, sandstorm: bool) {
    let entity = player.entity();
    let tags = tags_of(host, entity);
    let mut suit = event_suit::suit_from_tags(&tags);
    let armor = event_suit::equipped_pieces(host, player);
    let mut energy = suit.energy_storage().stored_energy();
    let capacity = suit.energy_storage().capacity();
    let temperature = suit.thermal().current_temperature();
    let uuid = player.uuid();
    let mut lamp = lamp_of(uuid);
    if lamp > 0 && !wears_helmet(host, player) {
        switch_off(host, player);
        lamp = 0;
    }
    if lamp > 0 {
        effect(host, entity, "minecraft:night_vision", LAMP_EFFECT_TICKS, 0, false);
        if armor == 4 && !player.is_creative(host).unwrap_or(false) {
            let visor = tags.iter().any(|tag| tag.strip_prefix(UPGRADE_TAG) == Some("visor"));
            let left = (energy - lamp_drain(lamp, visor) * PERIOD as i64).max(0);
            if left != energy {
                event_suit::set_charge(host, player, left, temperature);
            }
            if left == 0 && energy > 0 {
                switch_off(host, player);
                lamp = 0;
            }
            energy = left;
        }
    }
    let creative = player.is_creative(host).unwrap_or(false);
    let spectator = player.is_spectator(host).unwrap_or(false);
    let barrier = armor == 4 && suit.has_chip(ExoSuitChip::AsymptoticInfinityBarrier);
    let (injector, stims) = injector_code(item_consumables::injector_readout(host, player));
    let mut sync = Sync {
        mugen: barrier && (creative || spectator || energy > 0),
        interference: take_interference(uuid),
        injector,
        stims,
        modules: module_bits(&tags),
        armor: u8::try_from(armor).unwrap_or(0),
        lamp,
        energy,
        capacity,
        temperature: (temperature * 100.0).round() as i32,
        ..Sync::default()
    };
    if sandstorm
        && event_weather::is_active()
        && let Some(level) = player.level(host)
        && level.dimension_id() == OVERWORLD
        && let Some(at) = entity.position(host)
    {
        sync.storm = (event_weather::intensity().clamp(0.0, 1.0) * 1000.0).round() as u16;
        sync.exposed = !is_sheltered(host, level, block_pos(at));
    }
    host.send_payload_to_players(&[player], &PayloadId(HUD_CHANNEL.to_string()), PayloadBytes(sync.encode()));
}

pub fn server_tick(host: &mut dyn ServerHost) {
    let Ok((ticks, toggles)) = SERVER.lock().map(|mut server| {
        server.ticks += 1;
        (server.ticks, std::mem::take(&mut server.toggles))
    }) else {
        return;
    };
    for uuid in toggles {
        if let Some(player) = host.player(uuid) {
            toggle(host, player);
        }
    }
    if ticks % PERIOD != 0 {
        return;
    }
    let sandstorm = is_sandstorm_world(host);
    for player in players(host) {
        player_sync(host, player, sandstorm);
    }
}

struct HudReceiver;

impl IPayloadHandler for HudReceiver {
    fn handle(&self, payload: PayloadBytes, _: &mut dyn IPayloadContext) -> Result<(), PayloadHandleError> {
        if let Some(sync) = Sync::decode(&payload.0)
            && let Ok(mut state) = CLIENT.lock()
        {
            state.sync = sync;
        }
        Ok(())
    }
}

struct LampReceiver;

impl IPayloadHandler for LampReceiver {
    fn handle(&self, _: PayloadBytes, context: &mut dyn IPayloadContext) -> Result<(), PayloadHandleError> {
        if let Ok(player) = context.player()
            && let Ok(mut server) = SERVER.lock()
        {
            server.toggles.push(player.uuid());
        }
        Ok(())
    }
}

fn declaration(channel: &str, direction: PayloadDirection) -> PayloadDeclaration {
    PayloadDeclaration::new(
        PayloadId(channel.to_string()),
        "1".to_string(),
        PayloadProtocol::Play,
        direction,
        true,
        HandlerThread::Main,
    )
}

pub fn register(r: &mut dyn Registrar) {
    r.add_payload(declaration(HUD_CHANNEL, PayloadDirection::ToClient), None, Some(Arc::new(HudReceiver)));
    r.add_payload(declaration(LAMP_CHANNEL, PayloadDirection::ToServer), Some(Arc::new(LampReceiver)), None);
    r.register_key_mapping(KeyRegistration::new("flashlight", "key.keyboard.g").label("key.sandstorm.flashlight"));
}

pub fn client_tick(host: &mut dyn ClientHost) {
    if host.local_player().is_none() {
        if let Ok(mut state) = CLIENT.lock() {
            *state = IDLE;
        }
        return;
    }
    if let Ok(mut state) = CLIENT.lock() {
        let target = if state.sync.exposed && state.sync.storm > 0 { 1.0 } else { 0.0 };
        state.exposure = exposure_step(state.exposure, target);
        state.ticks = state.ticks.wrapping_add(1);
    }
    let state = client();
    let intensity = f64::from(state.sync.intensity());
    crate::ui2_storm::client_tick(host, intensity, f64::from(state.exposure));
    if host.consume_click("sandstorm", "flashlight") {
        let _ = host.send_payload_to_server(&PayloadId(LAMP_CHANNEL.to_string()), PayloadBytes(Vec::new()));
    }
}

pub fn gui_layers(layers: &mut Vec<GuiLayer>) {
    layers.push(GuiLayer {
        id: HUD_LAYER.to_string(),
        placement: GuiLayerPlacement::Above("minecraft:hotbar".to_string()),
    });
}

pub fn battery_color(percent: f64) -> u32 {
    if percent > 30.0 {
        0xFF55_FF55
    } else if percent > 15.0 {
        0xFFFF_A500
    } else {
        0xFFFF_3333
    }
}

pub fn temperature_color(temperature: f64) -> u32 {
    if temperature >= 45.0 {
        0xFFFF_2222
    } else if temperature >= 38.0 {
        0xFFFF_A500
    } else if temperature >= 24.0 {
        0xFF55_FF55
    } else if temperature >= 10.0 {
        0xFF00_E5FF
    } else {
        0xFF29_79FF
    }
}

pub fn telemetry(sync: Sync, translate: &dyn Fn(&str) -> String) -> Vec<(String, u32)> {
    let mut lines = Vec::new();
    let glitch = sync.interference > 0;
    if sync.armor > 0 {
        let percent = if sync.capacity > 0 { sync.energy as f64 * 100.0 / sync.capacity as f64 } else { 0.0 };
        let temperature = f64::from(sync.temperature) / 100.0;
        if glitch {
            lines.push((format!("BAT: ERR_#{}%", sync.interference % 99), 0xFFFF_1744));
            lines.push(("TEMP: ???.?? °C".to_owned(), 0xFFFF_9100));
        } else {
            lines.push((format!("BAT: {percent:.2}%"), battery_color(percent)));
            lines.push((format!("TEMP: {temperature:.2} °C"), temperature_color(temperature)));
        }
    }
    let lamp = match sync.lamp {
        1 => Some(("hud.sandstorm.hz.lamp.low", 0xFF00_E676)),
        2 => Some(("hud.sandstorm.hz.lamp.medium", 0xFFFF_D600)),
        3 => Some(("hud.sandstorm.hz.lamp.high", 0xFF00_E5FF)),
        _ => None,
    };
    if let Some((key, color)) = lamp {
        lines.push((translate(key), color));
    }
    if sync.mugen {
        lines.push((translate("hud.sandstorm.mugen_active"), 0xFF80_F4FF));
    }
    if sync.injector == 1 {
        lines.push((translate("hud.sandstorm.hz.hypo.empty"), 0xFFFF_5252));
    } else if let Some(entry) = usize::from(sync.injector)
        .checked_sub(2)
        .and_then(|index| item_consumables::CONSUMABLES.get(index))
    {
        let name = translate(&format!("item.{}", entry.item.replace(':', "."))).to_uppercase();
        let text = fill_template(&translate("hud.sandstorm.hz.hypo.loaded"), &[name, sync.stims.to_string()]);
        lines.push((text, 0xFF00_E5FF));
    }
    lines
}

pub fn grain(index: u32, tick: u32, width: i64, height: i64) -> [i64; 3] {
    let seed = i64::from((index * 37) ^ 0x5DEE_CE66);
    let length = 4 + seed % 14;
    let start = (seed + i64::from(tick) * (8 + seed % 14)) % (width + length + 40) - length;
    let y = (seed * 31 + i64::from(index) * 17).rem_euclid(height.max(1));
    [width - start, y, length]
}

pub fn draw_hud(host: &dyn ClientHost, event: &mut GuiLayerDrawEvent<'_>) {
    if event.layer != HUD_LAYER {
        return;
    }
    let state = client();
    let [width, height] = event.draw.size();
    let intensity = state.sync.intensity();
    if intensity > 0.02 {
        let alpha = (intensity * 25.0).clamp(0.0, 32.0) as u32;
        event.draw.fill([0.0, 0.0, width, height], (alpha << 24) | 0x00C2_9B62);
        let count = (6.0 + intensity * 14.0) as u32;
        for index in 0..count {
            let [x, y, length] = grain(index, state.ticks, width as i64, height as i64);
            let alpha = (intensity * 45.0).clamp(15.0, 60.0) as u32;
            let color = [0x00D8_B880, 0x00C2_9B62, 0x00E0_C896, 0x00A8_8048][index as usize % 4];
            event.draw.fill([x as f32, y as f32, length as f32, 1.0], (alpha << 24) | color);
        }
    }
    if state.sync.mugen {
        let border = 0x1200_E5FF;
        event.draw.fill([0.0, 0.0, width, 2.0], border);
        event.draw.fill([0.0, height - 2.0, width, 2.0], border);
        event.draw.fill([0.0, 0.0, 2.0, height], border);
        event.draw.fill([width - 2.0, 0.0, 2.0, height], border);
    }
    let translate = |key: &str| tr(host, key);
    if state.sync.interference > 0 {
        let glitch = if state.ticks % 4 < 2 { 0x55FF_1744 } else { 0x5500_E5FF };
        event.draw.fill([0.0, 0.0, width, 3.0], glitch);
        event.draw.fill([0.0, height - 3.0, width, 3.0], glitch);
        if state.ticks % 6 < 3 {
            let line = (state.ticks.wrapping_mul(17) % height.max(1.0) as u32) as f32;
            event.draw.fill([0.0, line, width, 1.0], 0x4400_E5FF);
        }
        let warning = translate(WARNING);
        let left = (width - event.draw.text_width(&warning)) / 2.0;
        event.draw.text(&warning, [left, 8.0], 0xFFFF_1744, true);
    }
    let lines = telemetry(state.sync, &translate);
    if lines.is_empty() {
        return;
    }
    let widest = lines.iter().map(|(text, _)| event.draw.text_width(text)).fold(0.0, f32::max);
    let left = (width - widest - 8.0).max(8.0);
    let top = if left < width / 2.0 + 95.0 && height > 160.0 { height - 54.0 } else { height - 34.0 };
    let top = top.min(height - 11.0 * lines.len() as f32 - 2.0);
    for (line, (text, color)) in lines.iter().enumerate() {
        event.draw.text(text, [left, top + line as f32 * 11.0], *color, true);
    }
}

pub fn fog_color(event: &mut ComputeFogColorEvent<'_>) {
    let state = client();
    let factor = state.sync.intensity() * state.exposure;
    if factor > 0.0 {
        *event.rgb = tinted(*event.rgb, factor);
    }
}

pub fn fog_distance(event: &mut RenderFogEvent<'_>) {
    let state = client();
    let intensity = state.sync.intensity();
    if intensity <= 0.02 || state.exposure <= 0.005 {
        return;
    }
    let fog = &mut *event.fog;
    let [start, end] = storm_fog([fog.render_distance_start, fog.render_distance_end], intensity, state.exposure);
    fog.render_distance_start = start;
    fog.render_distance_end = end;
    fog.environmental_start = fog.environmental_start.min(start);
    fog.environmental_end = fog.environmental_end.min(end);
    fog.sky_end = fog.sky_end.min(end * 1.15);
    fog.cloud_end = fog.cloud_end.min(end * 1.15);
}

#[cfg(test)]
mod ui_sync_rules {
    use super::*;

    #[test]
    fn the_sync_packet_round_trips() {
        let sync = Sync {
            storm: 850,
            exposed: true,
            armor: 4,
            lamp: 2,
            energy: 120_000,
            capacity: 150_000,
            temperature: -350,
            mugen: true,
            interference: 140,
            injector: 3,
            stims: 12,
            modules: 0x0105,
        };
        assert_eq!(Sync::decode(&sync.encode()), Some(sync));
        assert_eq!(Sync::decode(&[1, 2, 3]), None);
    }

    #[test]
    fn exposure_reaches_its_target_and_fog_closes_in_only_when_exposed() {
        let mut exposure = 0.0;
        for _ in 0..200 {
            exposure = exposure_step(exposure, 1.0);
        }
        assert_eq!(exposure, 1.0);
        assert_eq!(storm_fog([100.0, 200.0], 1.0, 0.0), [100.0, 200.0]);
        assert_eq!(storm_fog([100.0, 200.0], 1.0, 1.0), [4.0, 24.0]);
        assert_eq!(tinted([0.0, 0.0, 0.0], 1.0), DUST);
    }

    #[test]
    fn lamp_drain_follows_the_java_multipliers() {
        assert_eq!([0, 1, 2, 3].map(|mode| lamp_drain(mode, false)), [0, 2, 4, 8]);
        assert_eq!(lamp_drain(3, true), 4);
    }

    #[test]
    fn telemetry_shows_only_what_the_player_has() {
        let same = |key: &str| key.to_owned();
        assert!(telemetry(Sync::default(), &same).is_empty());
        let lines = telemetry(Sync { armor: 1, energy: 50, capacity: 200, temperature: 3660, ..Sync::default() }, &same);
        assert_eq!(lines[0].0, "BAT: 25.00%");
        assert_eq!(lines[1].0, "TEMP: 36.60 °C");
        assert!(grain(3, 100, 320, 240)[1] < 240);
    }
}
