use crate::entity_hostiles::Actor;
use crate::entity_world::*;
use crate::vec3::Vec3;
use mod_api::{EntityRef, ServerHost};

pub const PLAYER: &str = "minecraft:player";

pub fn owner_of(host: &dyn ServerHost, memory: &Memory) -> Option<(EntityRef, Vec3)> {
    let player = host.player(memory.uuid("owner")?)?;
    Some((player.entity(), position(host, player.entity())?))
}

pub fn alive(host: &dyn ServerHost, entity: EntityRef) -> bool {
    host.living(entity).and_then(|living| living.health(host)).unwrap_or(0.0) > 0.0
}

pub fn target_entity(host: &dyn ServerHost, actor: &Actor) -> Option<EntityRef> {
    let entity = actor.mob.target(host)?.entity();
    alive(host, entity).then_some(entity)
}

pub fn attack_target(host: &mut dyn ServerHost, actor: &Actor, victim: EntityRef) -> bool {
    if victim.id() == actor.entity.id() || !alive(host, victim) || kind_id(host, victim) == PLAYER {
        return false;
    }
    if species_of(host, victim) == Some(actor.species) {
        return false;
    }
    let living = host.living(victim);
    actor.mob.set_target(host, living)
}

pub fn defend_owner(host: &mut dyn ServerHost, actor: &Actor, memory: &Memory) {
    if memory.int("tick") % 10 != 0 || memory.flag("sitting") || target_entity(host, actor).is_some() {
        return;
    }
    let Some((owner, at)) = owner_of(host, memory) else { return };
    let Some(living) = host.living(owner) else { return };
    let threats = [living.last_attacker(host), living.last_hurt_mob(host).map(|(victim, _)| victim)];
    for threat in threats.into_iter().flatten() {
        if position(host, threat).is_some_and(|point| point.distance_to(at) < 24.0) && attack_target(host, actor, threat) {
            return;
        }
    }
}

pub fn drop_target(host: &mut dyn ServerHost, actor: &Actor) {
    if actor.mob.target(host).is_some() {
        actor.mob.set_target(host, None);
    }
}

pub fn cell(pos: Vec3) -> [i32; 3] {
    [pos.x.floor() as i32, pos.y.floor() as i32, pos.z.floor() as i32]
}

pub fn centre(pos: [i32; 3]) -> Vec3 {
    Vec3::new(f64::from(pos[0]) + 0.5, f64::from(pos[1]) + 0.5, f64::from(pos[2]) + 0.5)
}

pub fn above(pos: Vec3, height: f64) -> Vec3 {
    Vec3::new(pos.x, pos.y + height, pos.z)
}

pub fn set_base(host: &mut dyn ServerHost, entity: EntityRef, attribute: &str, value: f64) {
    if let Some(living) = host.living(entity) {
        living.set_attribute_base(host, attribute, value);
    }
}
