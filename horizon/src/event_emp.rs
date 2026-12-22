use crate::event_world::{effect, kind_of, remove_effect};
use mod_api::{EntityRef, ServerHost, SoundSource};
use std::sync::Mutex;

const PARTS: [&str; 15] = [
    "automaton", "drone", "hound", "laborer", "cyborg", "golem", "sentinel", "robot", "grazer",
    "fanghorn", "frostclaw", "glinthawk", "waterwing", "steed", "android",
];

struct Paralyzed {
    entity: EntityRef,
    remaining: i32,
}

static PARALYZED: Mutex<Vec<Paralyzed>> = Mutex::new(Vec::new());

pub fn reset() {
    if let Ok(mut list) = PARALYZED.lock() {
        list.clear();
    }
}

pub fn is_android_or_automaton(kind: &str) -> bool {
    let path = kind.split_once(':').map_or(kind, |(_, path)| path);
    path != "player" && PARTS.iter().any(|part| path.contains(part))
}

pub fn paralyze(host: &mut dyn ServerHost, entity: EntityRef, duration_ticks: i32) {
    if !entity.is_alive(host).unwrap_or(false)
        || !kind_of(host, entity).is_some_and(|kind| is_android_or_automaton(&kind))
    {
        return;
    }
    effect(host, entity, "minecraft:slowness", duration_ticks, 127, false);
    effect(host, entity, "minecraft:weakness", duration_ticks, 127, false);
    hold(host, entity);
    if let Ok(mut list) = PARALYZED.lock() {
        list.retain(|entry| entry.entity.id() != entity.id());
        list.push(Paralyzed { entity, remaining: duration_ticks });
    }
}

fn hold(host: &mut dyn ServerHost, entity: EntityRef) {
    if let Some(mob) = host.mob(entity) {
        mob.set_target(host, None);
        mob.stop(host);
    }
    let fall = entity.velocity(host).map_or(0.0, |velocity| velocity[1].min(0.0));
    entity.set_velocity(host, [0.0, fall, 0.0]);
}

pub fn tick(host: &mut dyn ServerHost) {
    let Ok(mut list) = PARALYZED.lock() else { return };
    list.retain_mut(|entry| {
        let entity = entry.entity;
        if !entity.is_alive(host).unwrap_or(false) {
            return false;
        }
        entry.remaining -= 1;
        let Some(at) = entity.position(host) else { return false };
        let Some(level) = entity.level(host) else { return false };
        if entry.remaining <= 0 {
            remove_effect(host, entity, "minecraft:slowness");
            remove_effect(host, entity, "minecraft:weakness");
            level.play_sound(host, "minecraft:block.beacon.activate", at, SoundSource::Neutral, 0.6, 1.8);
            return false;
        }
        hold(host, entity);
        if entry.remaining % 6 == 0 {
            let [x, y, z] = at;
            host.commands().run_command(&format!(
                "execute in {} run particle minecraft:electric_spark {x} {} {z} 0.2 0.4 0.2 0.03 2",
                level.dimension_id(),
                y + 0.8
            ));
        }
        if entry.remaining % 35 == 0 {
            level.play_sound(host, "minecraft:block.redstone_torch.burnout", at, SoundSource::Neutral, 0.3, 1.8);
        }
        true
    });
}

#[cfg(test)]
mod event_emp_rules {
    use super::*;

    #[test]
    fn machines_are_recognized_by_entity_path() {
        assert!(is_android_or_automaton("sandstorm:derelict_automaton"));
        assert!(is_android_or_automaton("sandstorm:cyber_steed"));
        assert!(!is_android_or_automaton("sandstorm:sandworm"));
        assert!(!is_android_or_automaton("minecraft:player"));
    }
}
