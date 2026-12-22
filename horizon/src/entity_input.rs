use crate::ent2_renderers;
use crate::entity_rules::{INPUT_BACKWARD, INPUT_FORWARD, INPUT_JUMP, INPUT_LEFT, INPUT_RIGHT, INPUT_SPRINT};
use crate::entity_world::set_input;
use mod_api::{
    ClientHost, HandlerThread, IPayloadContext, IPayloadHandler, PayloadBytes, PayloadDeclaration, PayloadDirection,
    PayloadHandleError, PayloadId, PayloadProtocol, Registrar,
};
use std::sync::Arc;
use std::sync::atomic::{AtomicI32, Ordering};

pub const CHANNEL: &str = "sandstorm:mount_input";

const KEYS: [(&str, i32); 6] = [
    ("key.forward", INPUT_FORWARD),
    ("key.back", INPUT_BACKWARD),
    ("key.left", INPUT_LEFT),
    ("key.right", INPUT_RIGHT),
    ("key.jump", INPUT_JUMP),
    ("key.sprint", INPUT_SPRINT),
];

static SENT: AtomicI32 = AtomicI32::new(0);

struct Receiver;

impl IPayloadHandler for Receiver {
    fn handle(&self, payload: PayloadBytes, context: &mut dyn IPayloadContext) -> Result<(), PayloadHandleError> {
        if let (Ok(player), Some(flags)) = (context.player(), payload.0.first()) {
            set_input(player.uuid(), i32::from(*flags));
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
}

pub fn pack(pressed: impl Fn(&str) -> bool) -> i32 {
    KEYS.iter().filter(|(key, _)| pressed(key)).fold(0, |flags, (_, bit)| flags | bit)
}

pub fn on_client_tick(host: &mut dyn ClientHost) {
    ent2_renderers::on_client_tick(host);
    let flags = pack(|key| host.playing() && matches!(host.mapping_physical_down(key), Ok(Some(true))));
    if SENT.swap(flags, Ordering::Relaxed) == flags {
        return;
    }
    let sent = host.send_payload_to_server(&PayloadId(CHANNEL.to_string()), PayloadBytes(vec![flags as u8]));
    if sent.is_err() {
        SENT.store(-1, Ordering::Relaxed);
    }
}

#[cfg(test)]
mod entity_input_rules {
    use super::*;

    #[test]
    fn held_keys_become_input_bits() {
        assert_eq!(pack(|key| key == "key.forward" || key == "key.jump"), INPUT_FORWARD | INPUT_JUMP);
        assert_eq!(pack(|_| false), 0);
        assert!(pack(|_| true) < 256);
    }
}
