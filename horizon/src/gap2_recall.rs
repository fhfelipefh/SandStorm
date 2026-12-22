use crate::ent2_common::set_base;
use crate::ent2_companions::golem_tier;
use crate::entity_world::{self, kind_id};
use crate::event_world;
use mod_api::{
    ClientHost, EntityRef, HandlerThread, IPayloadContext, IPayloadHandler, KeyRegistration, PayloadBytes,
    PayloadDeclaration, PayloadDirection, PayloadHandleError, PayloadId, PayloadProtocol, PlayerRef, Registrar,
    ServerHost, SoundSource, Text,
};
use std::sync::{Arc, Mutex, PoisonError};

pub const CHANNEL: &str = "sandstorm:call_golem";
const KEY: &str = "call_golem";
const FAR_SQ: f64 = 256.0;

static CALLS: Mutex<Vec<u128>> = Mutex::new(Vec::new());

pub fn reset() {
    CALLS.lock().unwrap_or_else(PoisonError::into_inner).clear();
}

struct Receiver;

impl IPayloadHandler for Receiver {
    fn handle(&self, _: PayloadBytes, context: &mut dyn IPayloadContext) -> Result<(), PayloadHandleError> {
        if let Ok(player) = context.player() {
            CALLS.lock().unwrap_or_else(PoisonError::into_inner).push(player.uuid());
        }
        Ok(())
    }
}

pub fn register(r: &mut dyn Registrar) {
    let declaration = PayloadDeclaration::new(
        PayloadId(CHANNEL.to_string()),
        "1".to_string(),
        PayloadProtocol::Play,
        PayloadDirection::ToServer,
        true,
        HandlerThread::Main,
    );
    r.add_payload(declaration, Some(Arc::new(Receiver)), None);
    r.register_key_mapping(KeyRegistration::new(KEY, "key.keyboard.v").label("key.sandstorm.call_golem"));
}

pub fn client_tick(host: &mut dyn ClientHost) {
    if host.local_player().is_some() && host.consume_click("sandstorm", KEY) {
        let _ = host.send_payload_to_server(&PayloadId(CHANNEL.to_string()), PayloadBytes(Vec::new()));
    }
}

fn answer(host: &mut dyn ServerHost, golem: EntityRef, to: [f64; 3]) {
    let Some(mut memory) = entity_world::load(host, golem) else { return };
    let Some(at) = golem.position(host) else { return };
    memory.set_flag("sentinel", false);
    if let Some(mob) = host.mob(golem) {
        let machine = mob.target(host).is_some_and(|target| {
            crate::event_emp::is_android_or_automaton(&kind_id(host, target.entity()))
        });
        if !machine {
            mob.set_target(host, None);
        }
        let far: f64 = (0..3).map(|axis| (to[axis] - at[axis]).powi(2)).sum();
        if far > FAR_SQ && memory.int("heat") <= 50 {
            memory.set_flag("overdrive", true);
            memory.set("heat", 1000);
            set_base(host, golem, "minecraft:movement_speed", golem_tier(&memory).boost_speed);
        }
        mob.move_to(host, to, 1.4);
    }
    entity_world::store(host, golem, memory);
    if let Some(level) = golem.level(host) {
        let above = [at[0], at[1] + 2.4, at[2]];
        crate::proc_common::particles(host, level, "minecraft:electric_spark", above, [0.4, 0.5, 0.4], 0.1, 20);
        level.play_sound(host, "minecraft:block.beacon.activate", at, SoundSource::Neutral, 1.0, 1.8);
    }
}

fn owned(host: &mut dyn ServerHost, player: PlayerRef) -> Vec<EntityRef> {
    let Some(level) = player.level(host) else { return Vec::new() };
    let mut golems = Vec::new();
    for entity in level.all_entities(host).unwrap_or_default() {
        if kind_id(host, entity) == "sandstorm:cybernetic_golem"
            && entity_world::load(host, entity).and_then(|memory| memory.uuid("owner")) == Some(player.uuid())
        {
            golems.push(entity);
        }
    }
    golems
}

fn recall(host: &mut dyn ServerHost, player: PlayerRef) {
    let Some(at) = player.entity().position(host) else { return };
    let golems = owned(host, player);
    let (message, sound, pitch) = if golems.is_empty() {
        let message = Text::translate("message.sandstorm.no_golems_found", Vec::new());
        (message, "minecraft:block.dispenser.fail", 1.2)
    } else {
        for golem in &golems {
            answer(host, *golem, at);
        }
        let count = Text::literal(golems.len().to_string());
        (Text::translate("message.sandstorm.golem_called", vec![count]), "minecraft:block.note_block.bell", 1.6)
    };
    let _ = player.action_bar(host, message);
    if let Some(level) = player.level(host) {
        level.play_sound(host, sound, at, SoundSource::Players, 0.8, pitch);
    }
}

pub fn tick(host: &mut dyn ServerHost) {
    let calls = std::mem::take(&mut *CALLS.lock().unwrap_or_else(PoisonError::into_inner));
    for uuid in calls {
        if let Some(player) = event_world::players(host).into_iter().find(|player| player.uuid() == uuid) {
            recall(host, player);
        }
    }
}
