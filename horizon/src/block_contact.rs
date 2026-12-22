use crate::item_fx as fx;
use mod_api::{
    BlockKey, BlockPart, EntityInsideEvent, EntityRef, EquipmentSlot, FallOnEvent, LevelRandomHost, LevelRef,
    LevelWriteHost, LivingRef, OnPlaceEvent, Registrar, ServerHost, TickBlockEvent,
};
use std::collections::HashSet;
use std::sync::{Mutex, PoisonError};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hazard {
    TitaniumWall,
    ChitinWall,
    ShockBarrier,
    FloorSpikes,
    FiberglassSpikes,
    NeurotoxicSpikes,
    IceSpike,
    ElectrifiedSand,
    ThermalSpring,
    Quicksand,
    MaglevRail,
    MaglevConveyor,
    PiezoQuartz,
    Permafrost,
    Trapdoor,
}

impl Hazard {
    pub const ALL: [Hazard; 15] = [
        Hazard::TitaniumWall,
        Hazard::ChitinWall,
        Hazard::ShockBarrier,
        Hazard::FloorSpikes,
        Hazard::FiberglassSpikes,
        Hazard::NeurotoxicSpikes,
        Hazard::IceSpike,
        Hazard::ElectrifiedSand,
        Hazard::ThermalSpring,
        Hazard::Quicksand,
        Hazard::MaglevRail,
        Hazard::MaglevConveyor,
        Hazard::PiezoQuartz,
        Hazard::Permafrost,
        Hazard::Trapdoor,
    ];

    pub fn block(self) -> &'static str {
        match self {
            Self::TitaniumWall => "sandstorm:titanium_spike_wall",
            Self::ChitinWall => "sandstorm:corrosive_chitin_spike_wall",
            Self::ShockBarrier => "sandstorm:electrified_spike_barrier",
            Self::FloorSpikes => "sandstorm:kinetic_floor_spikes",
            Self::FiberglassSpikes => "sandstorm:fiberglass_spikes",
            Self::NeurotoxicSpikes => "sandstorm:neurotoxic_spikes",
            Self::IceSpike => "sandstorm:subglacial_ice_spike",
            Self::ElectrifiedSand => "sandstorm:electrified_sand",
            Self::ThermalSpring => "sandstorm:thermal_spring_stone",
            Self::Quicksand => "sandstorm:nanite_quicksand",
            Self::MaglevRail => "sandstorm:sand_maglev_rail",
            Self::MaglevConveyor => "sandstorm:maglev_conveyor",
            Self::PiezoQuartz => "sandstorm:piezo_quartz_block",
            Self::Permafrost => "sandstorm:brittle_permafrost",
            Self::Trapdoor => "sandstorm:collapsible_trapdoor",
        }
    }

    pub fn from_block(id: &str) -> Option<Hazard> {
        Self::ALL.into_iter().find(|hazard| hazard.block() == id)
    }

    pub fn scans_neighbours(self) -> bool {
        matches!(self, Self::TitaniumWall | Self::ChitinWall | Self::ShockBarrier)
    }
}

enum Contact {
    Touch { dimension: String, entity: u32, pos: [i32; 3] },
    Fall { dimension: String, entity: u32, pos: [i32; 3], distance: f64 },
    Scan { dimension: &'static str, pos: [i32; 3] },
}

#[derive(Clone, Copy)]
enum Later {
    Break,
    RaiseSpikes,
    CloseTrapdoor,
}

struct Delayed {
    dimension: &'static str,
    pos: [i32; 3],
    ticks: u32,
    action: Later,
}

static CONTACTS: Mutex<Vec<Contact>> = Mutex::new(Vec::new());
static DELAYED: Mutex<Vec<Delayed>> = Mutex::new(Vec::new());

fn push(contact: Contact) {
    let mut contacts = CONTACTS.lock().unwrap_or_else(PoisonError::into_inner);
    if contacts.len() < 4096 {
        contacts.push(contact);
    }
}

pub fn reset() {
    CONTACTS.lock().unwrap_or_else(PoisonError::into_inner).clear();
    DELAYED.lock().unwrap_or_else(PoisonError::into_inner).clear();
}

pub fn stepped(dimension: &str, entity: i32, pos: [i32; 3]) {
    if let Ok(entity) = u32::try_from(entity) {
        push(Contact::Touch { dimension: dimension.to_owned(), entity, pos });
    }
}

fn delay(level: LevelRef, pos: [i32; 3], ticks: u32, action: Later) -> bool {
    let mut delayed = DELAYED.lock().unwrap_or_else(PoisonError::into_inner);
    let dimension = level.dimension_id();
    if delayed.iter().any(|entry| entry.pos == pos && entry.dimension == dimension) {
        return false;
    }
    delayed.push(Delayed { dimension, pos, ticks, action });
    true
}

pub struct HazardPart {
    hazard: Hazard,
    key: BlockKey,
}

#[mod_api::horizon_part]
impl BlockPart for HazardPart {
    fn entity_inside(&self, _: &mut dyn LevelRandomHost, event: &mut EntityInsideEvent<'_>) {
        stepped(event.dimension, event.entity, [event.pos.x, event.pos.y, event.pos.z]);
    }

    fn fall_on(&self, _: &mut dyn LevelRandomHost, event: &mut FallOnEvent<'_>) {
        if let Ok(entity) = u32::try_from(event.entity) {
            push(Contact::Fall {
                dimension: event.dimension.to_owned(),
                entity,
                pos: [event.pos.x, event.pos.y, event.pos.z],
                distance: event.distance,
            });
        }
    }

    fn on_place(&self, level: &mut dyn LevelWriteHost, event: &mut OnPlaceEvent) -> mod_api::Flow {
        if self.hazard.scans_neighbours() {
            level.schedule_block_tick([event.pos.x, event.pos.y, event.pos.z], self.key, 10);
        }
        mod_api::Flow::Continue
    }

    fn tick_block(&self, level: &mut dyn LevelWriteHost, event: &mut TickBlockEvent) -> mod_api::Flow {
        if self.hazard.scans_neighbours() {
            let pos = [event.pos.x, event.pos.y, event.pos.z];
            push(Contact::Scan { dimension: event.dimension.key().id(), pos });
            level.schedule_block_tick(pos, self.key, 10);
        }
        mod_api::Flow::Continue
    }
}

pub fn tick(host: &mut dyn ServerHost) {
    let contacts = std::mem::take(&mut *CONTACTS.lock().unwrap_or_else(PoisonError::into_inner));
    let mut seen = HashSet::new();
    for contact in contacts {
        match contact {
            Contact::Touch { dimension, entity, pos } => {
                if seen.insert((entity, pos)) {
                    touch(host, &dimension, entity, pos);
                }
            }
            Contact::Fall { dimension, entity, pos, distance } => fell(host, &dimension, entity, pos, distance),
            Contact::Scan { dimension, pos } => scan(host, dimension, pos, &mut seen),
        }
    }
    delayed(host);
}

fn hazard_at(host: &dyn ServerHost, level: LevelRef, pos: [i32; 3]) -> Option<Hazard> {
    Hazard::from_block(&level.block(host, pos)?.id(host))
}

fn scan(host: &mut dyn ServerHost, dimension: &str, pos: [i32; 3], seen: &mut HashSet<(u32, [i32; 3])>) {
    let Some(level) = host.level(dimension) else {
        return;
    };
    if hazard_at(host, level, pos).is_none() {
        return;
    }
    let low = [pos[0] as f64 - 0.15, pos[1] as f64 - 0.15, pos[2] as f64 - 0.15];
    let high = fx::add(low, [1.3; 3]);
    for (entity, _) in fx::living_around(host, level, low, high, None) {
        if seen.insert((entity.id(), pos)) {
            touch(host, dimension, entity.id(), pos);
        }
    }
}

fn resolve(host: &dyn ServerHost, dimension: &str, entity: u32) -> Option<(LevelRef, EntityRef)> {
    Some((host.level(dimension)?, host.entity(entity)?))
}

fn knock(host: &mut dyn ServerHost, entity: EntityRef, pos: [i32; 3], strength: f64, lift: f64) {
    if let Some(at) = entity.position(host) {
        let away = fx::normalize(fx::sub(at, fx::center(pos)));
        fx::push(host, entity, [away[0] * strength, lift, away[2] * strength]);
    }
}

fn corrode(host: &mut dyn ServerHost, living: LivingRef) {
    let slots = [EquipmentSlot::Feet, EquipmentSlot::Legs, EquipmentSlot::Chest, EquipmentSlot::Head];
    let slot = slots[(fx::random_unit() * 4.0) as usize % 4];
    if living.equipment(host, slot).is_some_and(|stack| host.max_damage(stack.item()).unwrap_or(0) > 0) {
        living.hurt_and_break(host, slot, 2);
    }
}

pub fn maglev_speed(current: f64) -> f64 {
    (current * 1.45).clamp(0.75, 1.25)
}

fn touch(host: &mut dyn ServerHost, dimension: &str, id: u32, pos: [i32; 3]) {
    let Some((level, entity)) = resolve(host, dimension, id) else {
        return;
    };
    let Some(hazard) = hazard_at(host, level, pos) else {
        return;
    };
    let Some(at) = entity.position(host) else {
        return;
    };
    let living = fx::living_of(host, entity);
    let player = living.and_then(|living| living.player(host));
    let second = level.game_time(host).unwrap_or(0) % 20 == 0;
    match hazard {
        Hazard::MaglevRail => {
            let velocity = entity.velocity(host).unwrap_or_default();
            let speed = velocity[0].hypot(velocity[2]);
            if speed * speed > 0.00005 {
                let factor = maglev_speed(speed) / speed;
                fx::accelerate(host, entity, [velocity[0] * factor, velocity[1], velocity[2] * factor]);
            }
        }
        Hazard::MaglevConveyor => {
            let velocity = entity.velocity(host).unwrap_or_default();
            let boost = if living.is_none() { 0.28 } else { 0.38 };
            let next = match level.block_property(host, pos, "facing").as_deref() {
                Some("north") => [velocity[0] * 0.8, velocity[1], -boost],
                Some("south") => [velocity[0] * 0.8, velocity[1], boost],
                Some("west") => [-boost, velocity[1], velocity[2] * 0.8],
                Some("east") => [boost, velocity[1], velocity[2] * 0.8],
                _ => return,
            };
            fx::accelerate(host, entity, next);
        }
        Hazard::PiezoQuartz => {
            if player.is_some() && fx::random_unit() < 0.25 {
                let pitch = 1.4 + fx::random_unit() as f32 * 0.4;
                fx::block_sound(host, level, pos, "minecraft:block.amethyst_block.resonate", 1.0, pitch);
                fx::particles(host, level, "electric_spark", fx::center(pos), [0.3; 3], 0.05, 6);
            }
        }
        Hazard::Permafrost => {
            let heavy = player.is_none() || entity.is_sprinting(host) == Some(true);
            if entity.is_crouching(host) != Some(true) && heavy && delay(level, pos, 6, Later::Break) {
                fx::block_sound(host, level, pos, "minecraft:block.glass.break", 0.9, 1.8);
            }
        }
        Hazard::Trapdoor => {
            if living.is_some() && level.block_property(host, pos, "open").as_deref() == Some("false") {
                crate::block_interact::set_property(host, level, pos, "open", "true");
                fx::block_sound(host, level, pos, "minecraft:block.iron_trapdoor.open", 1.0, 1.2);
                delay(level, pos, 50, Later::CloseTrapdoor);
            }
        }
        _ => {
            let Some(living) = living else {
                return;
            };
            if !fx::is_companion(host, living) {
                wound(host, hazard, Wounded { level, entity, living, pos, at, second, player: player.is_some() });
            }
        }
    }
}

struct Wounded {
    level: LevelRef,
    entity: EntityRef,
    living: LivingRef,
    pos: [i32; 3],
    at: [f64; 3],
    second: bool,
    player: bool,
}

fn wound(host: &mut dyn ServerHost, hazard: Hazard, victim: Wounded) {
    let Wounded { level, entity, living, pos, at, second, player } = victim;
    let middle = [at[0], at[1] + 0.9, at[2]];
    match hazard {
        Hazard::TitaniumWall => {
            if fx::hurt(host, entity, "cactus", 8.0, None) {
                fx::effect(host, living, "slowness", 40, 1);
                knock(host, entity, pos, 0.35, 0.15);
                fx::particles(host, level, "crit", middle, [0.25; 3], 0.15, 8);
                fx::block_sound(host, level, pos, "minecraft:enchant.thorns.hit", 1.0, 0.9);
                fx::block_sound(host, level, pos, "minecraft:block.anvil.land", 0.4, 1.8);
            }
        }
        Hazard::ChitinWall => {
            if fx::hurt(host, entity, "cactus", 6.0, None) {
                fx::effect(host, living, "poison", 100, 1);
                knock(host, entity, pos, 0.3, 0.1);
                corrode(host, living);
                fx::particles(host, level, "item_slime", middle, [0.3; 3], 0.1, 10);
                fx::block_sound(host, level, pos, "minecraft:block.slime_block.hit", 0.8, 1.2);
                fx::block_sound(host, level, pos, "minecraft:entity.generic.splash", 0.6, 1.5);
            }
        }
        Hazard::ShockBarrier => {
            let damage = if fx::suit_pieces(host, living) == 4 { 2.0 } else { 10.0 };
            if fx::hurt(host, entity, "lightning_bolt", damage, None) {
                fx::effect(host, living, "slowness", 80, 2);
                knock(host, entity, pos, 0.5, 0.2);
                fx::particles(host, level, "electric_spark", middle, [0.35; 3], 0.15, 12);
                fx::block_sound(host, level, pos, "minecraft:entity.lightning_bolt.impact", 0.7, 1.7);
                fx::block_sound(host, level, pos, "minecraft:item.shield.block", 0.8, 1.4);
            }
        }
        Hazard::FloorSpikes => {
            if level.block_property(host, pos, "triggered").as_deref() != Some("false") {
                return;
            }
            crate::block_interact::set_property(host, level, pos, "triggered", "true");
            delay(level, pos, 40, Later::RaiseSpikes);
            fx::block_sound(host, level, pos, "minecraft:block.iron_trapdoor.open", 0.7, 1.4);
            if !fx::wears(host, living, EquipmentSlot::Feet) {
                fx::hurt(host, entity, "generic", 8.0, None);
                fx::effect(host, living, "slowness", 60, 2);
            }
        }
        Hazard::FiberglassSpikes => {
            if player && entity.is_shift_key_down(host) == Some(true) {
                return;
            }
            fx::effect(host, living, "slowness", 40, 2);
            if fx::hurt(host, entity, "cactus", 2.0, None) {
                let above = [pos[0] as f64 + 0.5, pos[1] as f64 + 0.2, pos[2] as f64 + 0.5];
                fx::particles(host, level, "crit", above, [0.15, 0.1, 0.15], 0.05, 4);
                fx::block_sound(host, level, pos, "minecraft:block.glass.hit", 0.8, 1.4);
            }
        }
        Hazard::NeurotoxicSpikes => {
            if second {
                fx::hurt(host, entity, "cactus", 3.5, None);
                fx::effect(host, living, "poison", 140, 1);
                fx::effect(host, living, "weakness", 160, 0);
                fx::effect(host, living, "slowness", 80, 1);
                fx::particles(host, level, "item_slime", fx::center(pos), [0.2, 0.1, 0.2], 0.05, 5);
                fx::block_sound(host, level, pos, "minecraft:enchant.thorns.hit", 0.8, 1.4);
            }
        }
        Hazard::Quicksand => {
            if !player {
                let velocity = entity.velocity(host).unwrap_or_default();
                entity.set_velocity(host, [velocity[0] * 0.4, -0.06, velocity[2] * 0.4]);
            }
            if second {
                fx::hurt(host, entity, "in_wall", 2.0, None);
                fx::effect(host, living, "slowness", 40, 2);
                fx::effect(host, living, "weakness", 40, 1);
            }
        }
        Hazard::IceSpike => {
            fx::hurt(host, entity, "freeze", 2.5, None);
            let frozen = entity.ticks_frozen(host).unwrap_or(0) + 80;
            entity.set_ticks_frozen(host, frozen.min(200));
            fx::effect(host, living, "slowness", 60, 1);
        }
        Hazard::ElectrifiedSand => {
            if !fx::wears(host, living, EquipmentSlot::Feet) && fx::hurt(host, entity, "lightning_bolt", 1.5, None) {
                fx::effect(host, living, "slowness", 30, 0);
                fx::particles(host, level, "electric_spark", [at[0], at[1] + 0.5, at[2]], [0.2; 3], 0.05, 6);
                fx::block_sound(host, level, pos, "minecraft:entity.lightning_bolt.impact", 0.4, 1.8);
            }
        }
        Hazard::ThermalSpring => {
            entity.set_ticks_frozen(host, 0);
        }
        _ => {}
    }
}

fn fell(host: &mut dyn ServerHost, dimension: &str, id: u32, pos: [i32; 3], distance: f64) {
    let Some((level, entity)) = resolve(host, dimension, id) else {
        return;
    };
    match hazard_at(host, level, pos) {
        Some(Hazard::IceSpike) => {
            let Some(living) = fx::living_of(host, entity) else {
                return;
            };
            if !fx::is_companion(host, living) {
                fx::hurt(host, entity, "stalagmite", (distance * 2.5) as f32, None);
                entity.set_ticks_frozen(host, 240);
            }
        }
        Some(Hazard::Permafrost) => {
            if distance > 0.4 && delay(level, pos, 2, Later::Break) {
                fx::block_sound(host, level, pos, "minecraft:block.glass.break", 1.0, 1.6);
            }
        }
        _ => {}
    }
}

fn delayed(host: &mut dyn ServerHost) {
    let mut due = Vec::new();
    DELAYED.lock().unwrap_or_else(PoisonError::into_inner).retain_mut(|entry| {
        entry.ticks = entry.ticks.saturating_sub(1);
        if entry.ticks == 0 {
            due.push((entry.dimension, entry.pos, entry.action));
        }
        entry.ticks > 0
    });
    for (dimension, pos, action) in due {
        let Some(level) = host.level(dimension) else {
            continue;
        };
        let hazard = hazard_at(host, level, pos);
        match action {
            Later::Break => {
                if hazard == Some(Hazard::Permafrost) {
                    let _ = level.destroy_block(host, pos, false, None, false);
                }
            }
            Later::RaiseSpikes => {
                if hazard == Some(Hazard::FloorSpikes) {
                    crate::block_interact::set_property(host, level, pos, "triggered", "false");
                    fx::block_sound(host, level, pos, "minecraft:block.iron_trapdoor.close", 0.5, 1.2);
                }
            }
            Later::CloseTrapdoor => {
                if hazard == Some(Hazard::Trapdoor) && level.block_property(host, pos, "open").as_deref() == Some("true") {
                    crate::block_interact::set_property(host, level, pos, "open", "false");
                    fx::block_sound(host, level, pos, "minecraft:block.iron_trapdoor.close", 1.0, 1.0);
                }
            }
        }
    }
}

pub fn close_trapdoor_later(level: LevelRef, pos: [i32; 3]) {
    delay(level, pos, 50, Later::CloseTrapdoor);
}

pub fn register(r: &mut dyn Registrar) {
    for hazard in Hazard::ALL {
        let key = r.block_key(hazard.block());
        r.block_part(key, HazardPart { hazard, key });
    }
}

#[cfg(test)]
mod block_contact_rules {
    use super::*;

    #[test]
    fn every_hazard_resolves_from_its_block() {
        for hazard in Hazard::ALL {
            assert_eq!(Hazard::from_block(hazard.block()), Some(hazard));
        }
        assert_eq!(Hazard::from_block("minecraft:sand"), None);
    }

    #[test]
    fn maglev_speed_stays_inside_the_rail_limits() {
        assert_eq!(maglev_speed(0.1), 0.75);
        assert!((maglev_speed(0.6) - 0.87).abs() < 1.0e-9);
        assert_eq!(maglev_speed(3.0), 1.25);
    }
}
