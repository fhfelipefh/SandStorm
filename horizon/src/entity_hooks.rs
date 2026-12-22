use crate::{ent2_companions, ent2_renderers, ent2_wild, ent2_workers, entity_input, entity_mobs, entity_projectiles, entity_world};
use mod_api::{Registrar, ServerHost};

pub fn reset() {
    ent2_companions::reset();
    ent2_wild::reset();
    ent2_workers::reset();
    ent2_renderers::reset();
}

pub fn register(r: &mut dyn Registrar) {
    entity_world::register(r);
    entity_projectiles::register(r);
    entity_input::register(r);
    ent2_companions::register(r);
}

pub fn on_tick(host: &mut dyn ServerHost, kind: &str, id: u32) {
    if kind.starts_with("sandstorm:") {
        entity_mobs::on_tick(host, kind, id);
        entity_projectiles::on_tick(host, kind, id);
    }
}
