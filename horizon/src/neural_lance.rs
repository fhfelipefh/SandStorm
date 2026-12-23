use crate::item_fx::hand_slot;
use mod_api::{
    EntityRef, Hand, Host, HostSide, ItemPart, OnUseTickEvent, Registrar, ServerHost, SoundSource, UseAnimation,
    UseAnimationV2Event, UseDurationEvent,
};
use std::collections::HashMap;
use std::sync::{LazyLock, Mutex};

const LANCE: &str = "sandstorm:neural_override_lance";
const HOLD: i32 = 72_000;
const OVERRIDE_TICKS: i32 = 35;
const REACH: f64 = 6.0;
const AIM_RADIUS: f64 = 1.2;

#[derive(Clone, Copy)]
struct Link {
    target: u32,
    hand: Hand,
}

static LINKS: LazyLock<Mutex<HashMap<u32, Link>>> = LazyLock::new(Mutex::default);

pub fn aims_at(eye: [f64; 3], view: [f64; 3], target: [f64; 3]) -> bool {
    let offset = [target[0] - eye[0], target[1] - eye[1], target[2] - eye[2]];
    let along = (offset[0] * view[0] + offset[1] * view[1] + offset[2] * view[2]).clamp(0.0, REACH);
    let miss: f64 = (0..3).map(|axis| (offset[axis] - view[axis] * along).powi(2)).sum();
    miss.sqrt() <= AIM_RADIUS
}

fn center(host: &dyn ServerHost, target: EntityRef) -> Option<[f64; 3]> {
    target.position(host).map(|at| [at[0], at[1] + 0.8, at[2]])
}

fn play(host: &mut dyn ServerHost, at: EntityRef, sound: &str, volume: f32, pitch: f32) {
    if let (Some(level), Some(pos)) = (at.level(host), at.position(host)) {
        level.play_sound(host, sound, pos, SoundSource::Players, volume, pitch);
    }
}

pub fn begin(host: &mut dyn ServerHost, player: EntityRef, target: EntityRef, hand: Hand) {
    let Some(living) = host.living(player) else { return };
    if !living.start_using_item(host, hand) {
        return;
    }
    if let Ok(mut links) = LINKS.lock() {
        links.insert(player.id(), Link { target: target.id(), hand });
    }
    play(host, player, "minecraft:block.beacon.activate", 1.0, 1.5);
}

pub fn reset() {
    if let Ok(mut links) = LINKS.lock() {
        links.clear();
    }
}

fn unlink(player: u32) {
    if let Ok(mut links) = LINKS.lock() {
        links.remove(&player);
    }
}

fn channel(host: &mut dyn ServerHost, player: EntityRef, used: i32) -> Option<bool> {
    let link = LINKS.lock().ok()?.get(&player.id()).copied()?;
    let target = host.entity(link.target)?;
    let aimed = aims_at(player.eye_position(host)?, player.view_vector(host)?, center(host, target)?);
    if !aimed || host.living(target).and_then(|living| living.health(host)).is_none_or(|health| health <= 0.0) {
        return None;
    }
    if used % 4 == 0 {
        let (from, to) = (player.eye_position(host)?, center(host, target)?);
        let level = player.level(host)?;
        for step in 1..6 {
            let along = f64::from(step) / 6.0;
            let at = crate::vec3::Vec3::new(
                from[0] + (to[0] - from[0]) * along,
                from[1] + (to[1] - from[1]) * along,
                from[2] + (to[2] - from[2]) * along,
            );
            let spread = crate::vec3::Vec3::new(0.05, 0.05, 0.05);
            crate::entity_world::particles(host, level, "minecraft:electric_spark", at, spread, 0.0, 1);
        }
    }
    if used % 8 == 0 {
        let pitch = 1.0 + used as f32 / OVERRIDE_TICKS as f32;
        play(host, target, "minecraft:block.note_block.bell", 0.8, pitch);
    }
    if used < OVERRIDE_TICKS {
        return Some(false);
    }
    let uuid = player.uuid(host)?;
    let user = host.player(uuid)?;
    crate::entity_interact::finish_override(host, target, user, link.hand);
    play(host, target, "minecraft:ui.toast.challenge_complete", 1.2, 1.4);
    if let Some(living) = host.living(player) {
        living.hurt_and_break(host, hand_slot(link.hand), 1);
    }
    Some(true)
}

struct Lance;

#[mod_api::horizon_part]
impl ItemPart for Lance {
    fn use_duration(&self, _: &dyn Host, event: &mut UseDurationEvent<'_>) {
        event.duration = HOLD;
    }

    fn use_animation_v2(&self, _: &dyn Host, event: &mut UseAnimationV2Event<'_>) {
        *event.animation = UseAnimation::Spear;
    }

    fn on_use_tick(&self, side: HostSide, event: &mut OnUseTickEvent<'_>) {
        let HostSide::Server(host) = side else { return };
        let Some(player) = event.entity.and_then(|id| host.entity(u32::try_from(id).ok()?)) else { return };
        if channel(host, player, HOLD - event.remaining) == Some(false) {
            return;
        }
        unlink(player.id());
        if let Some(living) = host.living(player) {
            living.release_using_item(host);
        }
    }
}

pub fn register(r: &mut dyn Registrar) {
    let key = r.item_key(LANCE);
    r.item_part(key, Lance);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_beam_needs_the_target_in_front_and_in_reach() {
        let (eye, view) = ([0.0, 0.0, 0.0], [0.0, 0.0, 1.0]);
        assert!(aims_at(eye, view, [0.5, 0.0, 4.0]));
        assert!(!aims_at(eye, view, [3.0, 0.0, 4.0]));
        assert!(!aims_at(eye, view, [0.0, 0.0, 9.0]));
        assert!(!aims_at(eye, view, [0.0, 0.0, -3.0]));
    }
}
