use crate::item_fx as fx;
use crate::more_common as common;
use mod_api::{
    BlockKey, BlockPart, EntityInsideEvent, EntityRef, InteractionResult, LevelRandomHost, LevelRef, LevelWriteHost,
    LivingRef, NeighborChangedV2Event, OnPlaceEvent, Registrar, ServerHost, SetPlacedByEvent, SpawnReason,
    StateForPlacementEvent, TickBlockEvent, UseWithoutItemEvent,
};
use std::collections::HashSet;
use std::sync::Mutex;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Trap {
    Jaw,
    CryoMine,
    Ejector,
    Shock,
    Vent,
    Singularity,
    Mirage,
    Decoy,
    Snare,
    SpikeWall,
    Sprayer,
    Tripwire,
}

impl Trap {
    pub const ALL: [Trap; 12] = [
        Trap::Jaw,
        Trap::CryoMine,
        Trap::Ejector,
        Trap::Shock,
        Trap::Vent,
        Trap::Singularity,
        Trap::Mirage,
        Trap::Decoy,
        Trap::Snare,
        Trap::SpikeWall,
        Trap::Sprayer,
        Trap::Tripwire,
    ];

    pub fn block(self) -> &'static str {
        match self {
            Self::Jaw => "sandstorm:serrated_jaw_trap",
            Self::CryoMine => "sandstorm:cryo_freeze_mine",
            Self::Ejector => "sandstorm:kinetic_ejector_trap",
            Self::Shock => "sandstorm:piezo_shock_trap",
            Self::Vent => "sandstorm:thermal_vent_trap",
            Self::Singularity => "sandstorm:micro_singularity_trap",
            Self::Mirage => "sandstorm:mirage_hologram_trap",
            Self::Decoy => "sandstorm:seismic_decoy_trap",
            Self::Snare => "sandstorm:nanite_web_snare",
            Self::SpikeWall => "sandstorm:retractable_spike_wall",
            Self::Sprayer => "sandstorm:cryo_sprayer",
            Self::Tripwire => "sandstorm:holo_laser_tripwire",
        }
    }

    pub fn from_block(id: &str) -> Option<Trap> {
        Self::ALL.into_iter().find(|trap| trap.block() == id)
    }

    pub fn reset(self) -> Option<(&'static str, &'static str, &'static str, i32)> {
        match self {
            Self::CryoMine => Some(("active", "true", "false", 60)),
            Self::Ejector => Some(("charged", "false", "true", 60)),
            Self::Shock => Some(("charged", "false", "true", 100)),
            Self::Vent => Some(("active", "true", "false", 40)),
            Self::Singularity => Some(("active", "true", "false", 30)),
            Self::Mirage => Some(("active", "true", "false", 140)),
            Self::Decoy => Some(("active", "true", "false", 50)),
            _ => None,
        }
    }

    pub fn triggers_on_contact(self) -> bool {
        matches!(self, Self::Ejector | Self::Vent | Self::CryoMine | Self::Singularity | Self::Mirage)
    }

    pub fn contact_allowed(self, active: bool, companion: bool, decoy: bool) -> bool {
        match self {
            Self::Vent => !active,
            Self::Singularity => !companion,
            Self::Mirage => !companion && !decoy,
            _ => true,
        }
    }

    pub fn loop_interval(self) -> Option<i32> {
        match self {
            Self::Snare | Self::SpikeWall => Some(10),
            Self::Tripwire => Some(4),
            Self::Sprayer => Some(6),
            _ => None,
        }
    }

    pub fn faces_placer(self) -> Option<bool> {
        match self {
            Self::Jaw | Self::Ejector | Self::Tripwire => Some(true),
            Self::Sprayer => Some(false),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Cause {
    Step,
    Contact,
    Inside,
    Use,
    Signal,
    Expired,
    Loop,
}

struct Pending {
    dimension: String,
    pos: [i32; 3],
    cause: Cause,
    entity: Option<u32>,
}

const SNARE_HOLD: i64 = 100;
const DECOY: &str = "sandstorm:mirage_decoy";

static PENDING: Mutex<Vec<Pending>> = Mutex::new(Vec::new());
static SNARED: Mutex<Vec<(String, [i32; 3], i64)>> = Mutex::new(Vec::new());

pub fn reset() {
    common::lock(&PENDING).clear();
    common::lock(&SNARED).clear();
}

fn queue(dimension: &str, pos: [i32; 3], cause: Cause, entity: Option<u32>) {
    let mut pending = common::lock(&PENDING);
    if pending.len() < 4096 {
        pending.push(Pending { dimension: dimension.to_owned(), pos, cause, entity });
    }
}

pub fn stepped(dimension: &str, entity: i32, pos: [i32; 3]) {
    if let Ok(entity) = u32::try_from(entity) {
        queue(dimension, pos, Cause::Step, Some(entity));
    }
}

pub fn tick(host: &mut dyn ServerHost) {
    let pending = std::mem::take(&mut *common::lock(&PENDING));
    let mut seen = HashSet::new();
    for entry in pending {
        if !seen.insert((entry.dimension.clone(), entry.pos, entry.entity, entry.cause)) {
            continue;
        }
        let Some(level) = host.level(&entry.dimension) else {
            continue;
        };
        let Some(trap) = Trap::from_block(&common::block_id(host, level, entry.pos)) else {
            continue;
        };
        let entity = entry.entity.and_then(|id| host.entity(id));
        fire(host, level, entry.pos, trap, entry.cause, entity);
    }
}

fn living(host: &dyn ServerHost, entity: Option<EntityRef>) -> Option<(EntityRef, LivingRef)> {
    let entity = entity?;
    Some((entity, fx::living_of(host, entity)?))
}

fn victims(host: &dyn ServerHost, level: LevelRef, pos: [i32; 3], grow: [f64; 3]) -> Vec<(EntityRef, LivingRef)> {
    let low = [pos[0] as f64 - grow[0], pos[1] as f64 - grow[1], pos[2] as f64 - grow[2]];
    let high = [pos[0] as f64 + 1.0 + grow[0], pos[1] as f64 + 1.0 + grow[1], pos[2] as f64 + 1.0 + grow[2]];
    fx::living_around(host, level, low, high, None)
}

fn hostile_to(host: &dyn ServerHost, list: Vec<(EntityRef, LivingRef)>) -> Vec<(EntityRef, LivingRef)> {
    list.into_iter().filter(|(_, living)| !fx::is_companion(host, *living)).collect()
}

fn above(pos: [i32; 3], height: f64) -> [f64; 3] {
    [pos[0] as f64 + 0.5, pos[1] as f64 + height, pos[2] as f64 + 0.5]
}

fn flag(host: &dyn ServerHost, level: LevelRef, pos: [i32; 3], key: &str) -> bool {
    common::prop(host, level, pos, key) == "true"
}

pub fn fire(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: [i32; 3],
    trap: Trap,
    cause: Cause,
    entity: Option<EntityRef>,
) -> bool {
    let cause = if cause == Cause::Contact {
        let companion = living(host, entity).is_some_and(|(_, living)| fx::is_companion(host, living));
        let decoy = entity.is_some_and(|entity| fx::kind_id(host, entity) == DECOY);
        if !trap.contact_allowed(flag(host, level, pos, "active"), companion, decoy) {
            return false;
        }
        Cause::Step
    } else {
        cause
    };
    match trap {
        Trap::Jaw => jaw(host, level, pos, cause, entity),
        Trap::CryoMine => cryo_mine(host, level, pos, cause, entity),
        Trap::Ejector => ejector(host, level, pos, cause, entity),
        Trap::Shock => shock(host, level, pos, cause, entity),
        Trap::Vent => vent(host, level, pos, cause, entity),
        Trap::Singularity => singularity(host, level, pos, cause, entity),
        Trap::Mirage => mirage(host, level, pos, cause, entity),
        Trap::Decoy => decoy(host, level, pos, cause, entity),
        Trap::Snare => snare(host, level, pos, cause, entity),
        Trap::SpikeWall => spike_wall(host, level, pos, cause, entity),
        Trap::Sprayer => sprayer(host, level, pos, cause),
        Trap::Tripwire => tripwire(host, level, pos, cause),
    }
}

fn hold(host: &mut dyn ServerHost, entity: EntityRef, living: LivingRef, duration: i32) {
    let velocity = entity.velocity(host).unwrap_or_default();
    fx::accelerate(host, entity, [velocity[0] * 0.01, velocity[1].min(0.0) * 0.01, velocity[2] * 0.01]);
    fx::effect(host, living, "slowness", duration, 6);
}

fn jaw(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3], cause: Cause, entity: Option<EntityRef>) -> bool {
    let snapped = flag(host, level, pos, "snapped");
    let target = living(host, entity);
    if cause == Cause::Use && snapped {
        if entity.and_then(|entity| entity.is_shift_key_down(host)) != Some(true) {
            return false;
        }
        common::set(host, level, pos, "snapped", "false");
        common::sound(host, level, pos, "block.iron_trapdoor.open", 0.8, 1.2);
        return true;
    }
    if target.is_some_and(|(_, living)| fx::is_companion(host, living)) {
        return false;
    }
    if snapped {
        let Some((entity, living)) = target else {
            return false;
        };
        hold(host, entity, living, 20);
        return true;
    }
    common::set(host, level, pos, "snapped", "true");
    common::sound(host, level, pos, "block.iron_trapdoor.close", 1.0, 0.7);
    common::sound(host, level, pos, "block.anvil.land", 0.4, 1.8);
    common::particles(host, level, "crit", above(pos, 0.2), [0.2, 0.1, 0.2], 0.1, 12);
    if let Some((entity, living)) = target {
        fx::hurt(host, entity, "generic", 9.0, None);
        hold(host, entity, living, 80);
    }
    true
}

fn cryo_mine(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: [i32; 3],
    cause: Cause,
    entity: Option<EntityRef>,
) -> bool {
    if flag(host, level, pos, "active") || cause == Cause::Inside {
        return false;
    }
    if cause == Cause::Step && !living(host, entity).is_some_and(|(_, living)| !fx::is_companion(host, living)) {
        return false;
    }
    common::set(host, level, pos, "active", "true");
    common::sound(host, level, pos, "block.glass.break", 1.0, 1.6);
    common::sound(host, level, pos, "block.powder_snow.fall", 1.2, 0.8);
    common::particles(host, level, "snowflake", above(pos, 0.3), [0.4, 0.2, 0.4], 0.15, 30);
    common::particles(host, level, "poof", above(pos, 0.2), [0.2, 0.1, 0.2], 0.05, 10);
    let found = victims(host, level, pos, [4.5; 3]);
    for (entity, living) in hostile_to(host, found) {
        entity.set_ticks_frozen(host, 400);
        fx::hurt(host, entity, "freeze", 8.0, None);
        fx::effect(host, living, "slowness", 80, 4);
    }
    true
}

fn launch(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3], entity: EntityRef) {
    let step = common::offset(&common::prop(host, level, pos, "facing"));
    let velocity = entity.velocity(host).unwrap_or_default();
    let next = [velocity[0] + f64::from(step[0]) * 0.45, 1.35, velocity[2] + f64::from(step[2]) * 0.45];
    fx::accelerate(host, entity, next);
    fx::hurt(host, entity, "fly_into_wall", 4.0, None);
}

fn ejector(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: [i32; 3],
    cause: Cause,
    entity: Option<EntityRef>,
) -> bool {
    if !flag(host, level, pos, "charged") || cause == Cause::Inside {
        return false;
    }
    let targets = if cause == Cause::Step {
        let Some(target) = living(host, entity).filter(|(_, living)| !fx::is_companion(host, *living)) else {
            return false;
        };
        vec![target]
    } else {
        let found = victims(host, level, pos, [0.3, 1.2, 0.3]);
        hostile_to(host, found)
    };
    for (entity, _) in targets {
        launch(host, level, pos, entity);
    }
    common::particles(host, level, "poof", above(pos, 0.4), [0.25, 0.2, 0.25], 0.12, 14);
    common::particles(host, level, "crit", above(pos, 0.5), [0.2, 0.3, 0.2], 0.15, 8);
    common::sound(host, level, pos, "block.piston.extend", 1.3, 1.4);
    common::set(host, level, pos, "charged", "false");
    true
}

pub fn is_mechanical(kind: &str) -> bool {
    ["cyborg", "sentinel", "automaton", "drone", "hound", "laborer"].iter().any(|part| kind.contains(part))
}

fn shock(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3], cause: Cause, entity: Option<EntityRef>) -> bool {
    if !flag(host, level, pos, "charged") {
        return false;
    }
    let target = living(host, entity);
    if target.is_some_and(|(_, living)| fx::is_companion(host, living)) {
        return false;
    }
    if cause != Cause::Use && cause != Cause::Signal && target.is_none() {
        return false;
    }
    common::set(host, level, pos, "charged", "false");
    common::sound(host, level, pos, "entity.lightning_bolt.thunder", 0.8, 2.0);
    common::sound(host, level, pos, "item.trident.thunder", 0.8, 1.5);
    common::particles(host, level, "electric_spark", above(pos, 0.2), [0.4, 0.2, 0.4], 0.15, 30);
    let Some((entity, living)) = target else {
        return true;
    };
    let mechanical = is_mechanical(&fx::kind_id(host, entity));
    let duration = if mechanical { 100 } else { 60 };
    fx::hurt(host, entity, "lightning_bolt", if mechanical { 18.0 } else { 10.0 }, None);
    fx::effect(host, living, "slowness", duration, if mechanical { 4 } else { 2 });
    fx::effect(host, living, "weakness", duration, if mechanical { 3 } else { 1 });
    if mechanical && let Some(mob) = host.mob(entity) {
        mob.set_target(host, None);
        mob.stop(host);
    }
    let chained: Vec<_> = victims(host, level, pos, [5.0; 3])
        .into_iter()
        .filter(|(other, _)| other.id() != entity.id())
        .take(3)
        .collect();
    for (other, living) in chained {
        fx::hurt(host, other, "lightning_bolt", 6.0, None);
        fx::effect(host, living, "slowness", 40, 1);
        if let Some(at) = other.position(host) {
            common::particles(host, level, "electric_spark", [at[0], at[1] + 0.5, at[2]], [0.2; 3], 0.1, 10);
        }
    }
    true
}

fn scorch(host: &mut dyn ServerHost, entity: EntityRef, living: LivingRef) {
    entity.set_remaining_fire_ticks(host, 80);
    fx::hurt(host, entity, "hot_floor", 5.0, None);
    fx::effect(host, living, "blindness", 60, 0);
    fx::effect(host, living, "slowness", 60, 1);
}

fn vent(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3], cause: Cause, entity: Option<EntityRef>) -> bool {
    let active = flag(host, level, pos, "active");
    match cause {
        Cause::Step => {
            let Some((entity, living)) = living(host, entity).filter(|(_, living)| !fx::is_companion(host, *living))
            else {
                return false;
            };
            scorch(host, entity, living);
        }
        Cause::Use => {
            let found = victims(host, level, pos, [0.5, 1.5, 0.5]);
            for (entity, living) in hostile_to(host, found) {
                scorch(host, entity, living);
            }
        }
        Cause::Signal if !active => {
            let found = victims(host, level, pos, [0.5, 1.5, 0.5]);
            for (entity, living) in hostile_to(host, found) {
                scorch(host, entity, living);
            }
        }
        _ => return false,
    }
    common::particles(host, level, "campfire_cosy_smoke", above(pos, 0.2), [0.25, 0.6, 0.25], 0.08, 14);
    common::particles(host, level, "flame", above(pos, 0.1), [0.2, 0.3, 0.2], 0.05, 8);
    common::sound(host, level, pos, "block.lava.extinguish", 1.0, 1.3);
    common::set(host, level, pos, "active", "true");
    true
}

fn singularity(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: [i32; 3],
    cause: Cause,
    entity: Option<EntityRef>,
) -> bool {
    if cause == Cause::Expired {
        common::particles(host, level, "portal", above(pos, 0.5), [0.4; 3], 0.2, 30);
        common::particles(host, level, "reverse_portal", above(pos, 0.5), [0.3; 3], 0.1, 20);
        common::sound(host, level, pos, "entity.generic.explode", 1.0, 1.8);
        let found = victims(host, level, pos, [3.5; 3]);
        for (entity, _) in hostile_to(host, found) {
            fx::hurt(host, entity, "explosion", 8.0, None);
        }
        return true;
    }
    if flag(host, level, pos, "active") || cause == Cause::Inside {
        return false;
    }
    if cause == Cause::Step && living(host, entity).is_none() {
        return false;
    }
    common::set(host, level, pos, "active", "true");
    common::sound(host, level, pos, "block.end_portal.spawn", 0.8, 1.8);
    let center = above(pos, 0.6);
    for (entity, _) in victims(host, level, pos, [7.0; 3]) {
        let Some(at) = entity.position(host) else {
            continue;
        };
        let toward = fx::sub(center, at);
        let distance = fx::length(toward);
        if distance > 0.2 {
            let pull = fx::scale(fx::normalize(toward), (2.5 / (distance + 0.5)).min(0.65));
            fx::accelerate(host, entity, [pull[0], 0.28, pull[2]]);
        }
    }
    true
}

fn mirage(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3], cause: Cause, entity: Option<EntityRef>) -> bool {
    if cause == Cause::Expired {
        common::sound(host, level, pos, "block.beacon.deactivate", 0.7, 1.6);
        return true;
    }
    if flag(host, level, pos, "active") || cause == Cause::Inside {
        return false;
    }
    if cause == Cause::Step && living(host, entity).is_none() {
        return false;
    }
    common::set(host, level, pos, "active", "true");
    common::sound(host, level, pos, "block.beacon.activate", 1.0, 1.8);
    common::particles(host, level, "portal", above(pos, 0.5), [0.3, 0.4, 0.3], 0.1, 25);
    common::particles(host, level, "electric_spark", above(pos, 0.6), [0.2, 0.3, 0.2], 0.05, 15);
    let Some(decoy) = level.spawn_mob(host, DECOY, above(pos, 0.2), SpawnReason::Triggered) else {
        return true;
    };
    let target = host.living(decoy);
    for (entity, _) in victims(host, level, pos, [18.0; 3]) {
        if entity.id() != decoy.id()
            && let Some(mob) = host.mob(entity)
        {
            mob.set_target(host, target);
        }
    }
    true
}

fn decoy(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3], cause: Cause, entity: Option<EntityRef>) -> bool {
    if cause == Cause::Expired {
        common::particles(host, level, "sonic_boom", above(pos, 0.5), [0.0; 3], 0.0, 1);
        common::particles(host, level, "campfire_cosy_smoke", above(pos, 0.3), [0.3, 0.2, 0.3], 0.06, 12);
        for (entity, _) in victims(host, level, pos, [10.0; 3]) {
            fx::hurt(host, entity, "generic", 6.0, None);
        }
        let at = [pos[0] as f64 + 0.5, pos[1] as f64, pos[2] as f64 + 0.5];
        if let Some(worm) = level.spawn_mob(host, "sandstorm:sandworm", at, SpawnReason::Triggered) {
            worm.add_tag(host, "sandstorm.worm_size:1");
        }
        return true;
    }
    if flag(host, level, pos, "active") || cause == Cause::Inside {
        return false;
    }
    if cause == Cause::Step && living(host, entity).is_none() {
        return false;
    }
    common::set(host, level, pos, "active", "true");
    common::sound(host, level, pos, "block.anvil.land", 1.0, 0.6);
    common::sound(host, level, pos, "entity.warden.sonic_boom", 0.7, 1.5);
    true
}

fn snare(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3], cause: Cause, entity: Option<EntityRef>) -> bool {
    if flag(host, level, pos, "active") || cause == Cause::Expired || cause == Cause::Inside {
        return false;
    }
    let target = match cause {
        Cause::Loop => {
            let low = [pos[0] as f64 + 0.1, pos[1] as f64 - 5.0, pos[2] as f64 + 0.1];
            let high = [pos[0] as f64 + 0.9, pos[1] as f64, pos[2] as f64 + 0.9];
            let found = fx::living_around(host, level, low, high, None);
            let target = hostile_to(host, found).into_iter().next();
            if target.is_none() {
                return false;
            }
            target
        }
        Cause::Step => match living(host, entity) {
            Some(target) => Some(target),
            None => return false,
        },
        _ => None,
    };
    common::set(host, level, pos, "active", "true");
    if let Some(now) = level.game_time(host) {
        common::lock(&SNARED).push((level.dimension_id().to_owned(), pos, now + SNARE_HOLD));
    }
    common::sound(host, level, pos, "item.crossbow.shoot", 1.0, 1.6);
    for step in 0..9 {
        let at = above(pos, -0.2 - f64::from(step) * 0.5);
        common::particles(host, level, "white_ash", at, [0.1; 3], 0.02, 4);
        common::particles(host, level, "crit", at, [0.05; 3], 0.01, 2);
    }
    if let Some((entity, living)) = target {
        fx::effect(host, living, "levitation", 35, 1);
        fx::effect(host, living, "slowness", 100, 4);
        fx::hurt(host, entity, "stalagmite", 4.0, None);
    }
    true
}

fn pierce(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3], entity: EntityRef, living: LivingRef) {
    if fx::is_companion(host, living) || !fx::hurt(host, entity, "cactus", 10.0, None) {
        return;
    }
    let step = common::offset(&common::prop(host, level, pos, "facing"));
    let push = [f64::from(step[0]) * 0.4, f64::from(step[1]) * 0.4 + 0.1, f64::from(step[2]) * 0.4];
    fx::push(host, entity, push);
    if let Some(at) = entity.position(host) {
        common::particles(host, level, "crit", [at[0], at[1] + 0.9, at[2]], [0.25; 3], 0.1, 8);
    }
    common::sound(host, level, pos, "enchant.thorns.hit", 0.9, 1.1);
}

fn spike_wall(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: [i32; 3],
    cause: Cause,
    entity: Option<EntityRef>,
) -> bool {
    let powered = flag(host, level, pos, "powered");
    match cause {
        Cause::Signal => {
            let signal = level.has_neighbor_signal(host, pos);
            if signal == powered {
                return false;
            }
            common::set(host, level, pos, "powered", if signal { "true" } else { "false" });
            if !signal {
                common::sound(host, level, pos, "block.piston.contract", 0.6, 1.2);
                return true;
            }
            common::sound(host, level, pos, "block.piston.extend", 0.8, 1.3);
            let step = common::offset(&common::prop(host, level, pos, "facing"));
            let low = std::array::from_fn(|axis| pos[axis] as f64 + (f64::from(step[axis]) * 1.5).min(0.0));
            let high = std::array::from_fn(|axis| pos[axis] as f64 + 1.0 + (f64::from(step[axis]) * 1.5).max(0.0));
            for (entity, _) in fx::living_around(host, level, low, high, None) {
                fx::hurt(host, entity, "generic", 14.0, None);
                let push = [f64::from(step[0]) * 1.2, f64::from(step[1]) * 0.8 + 0.3, f64::from(step[2]) * 1.2];
                fx::push(host, entity, push);
                if let Some(at) = entity.position(host) {
                    common::particles(host, level, "crit", [at[0], at[1] + 0.5, at[2]], [0.3; 3], 0.2, 15);
                }
            }
            true
        }
        Cause::Loop if powered => {
            for (entity, living) in victims(host, level, pos, [0.2; 3]) {
                pierce(host, level, pos, entity, living);
            }
            true
        }
        Cause::Step | Cause::Inside if powered => match living(host, entity) {
            Some((entity, living)) => {
                pierce(host, level, pos, entity, living);
                true
            }
            None => false,
        },
        _ => false,
    }
}

fn spray(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3]) {
    common::sound(host, level, pos, "entity.snow_golem.shoot", 1.2, 1.6);
    let step = common::offset(&common::prop(host, level, pos, "facing"));
    for distance in 1..=5 {
        let target = common::along(pos, step, distance);
        let id = common::block_id(host, level, target);
        match id.as_str() {
            "minecraft:water" => {
                common::set_named(host, level, target, "minecraft:packed_ice");
            }
            "minecraft:lava" => {
                common::set_named(host, level, target, "minecraft:obsidian");
            }
            "minecraft:fire" | "minecraft:soul_fire" => {
                level.remove_block(host, target, false);
            }
            _ => {}
        }
        let center = fx::center(target);
        common::particles(host, level, "snowflake", center, [0.25; 3], 0.05, 6);
        for (entity, living) in victims(host, level, target, [0.2; 3]) {
            fx::hurt(host, entity, "freeze", 3.0, None);
            let frozen = entity.ticks_frozen(host).unwrap_or(0) + 100;
            entity.set_ticks_frozen(host, frozen.min(220));
            fx::effect(host, living, "slowness", 80, 1);
        }
        let liquid = id == "minecraft:water" || id == "minecraft:lava";
        let solid = level
            .block_state(host, target)
            .and_then(|state| mod_api::HostBlockStates::block_states(host).is_solid_render(state))
            == Some(true);
        if solid && !liquid {
            break;
        }
    }
}

fn sprayer(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3], cause: Cause) -> bool {
    let powered = flag(host, level, pos, "powered");
    match cause {
        Cause::Signal => {
            let signal = level.has_neighbor_signal(host, pos);
            if signal == powered {
                return false;
            }
            common::set(host, level, pos, "powered", if signal { "true" } else { "false" });
            if signal {
                spray(host, level, pos);
            }
            true
        }
        Cause::Loop if powered => {
            spray(host, level, pos);
            true
        }
        _ => false,
    }
}

fn tripwire(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3], cause: Cause) -> bool {
    if cause != Cause::Loop {
        return false;
    }
    let step = common::offset(&common::prop(host, level, pos, "facing"));
    let mut detected = false;
    for distance in 1..=12 {
        let target = common::along(pos, step, distance);
        let solid = level
            .block_state(host, target)
            .and_then(|state| mod_api::HostBlockStates::block_states(host).is_solid_render(state));
        if solid == Some(true) {
            break;
        }
        let low = std::array::from_fn(|axis| target[axis] as f64 + 0.3);
        let high = std::array::from_fn(|axis| target[axis] as f64 + 0.7);
        if !fx::living_around(host, level, low, high, None).is_empty() {
            detected = true;
            break;
        }
    }
    if detected == flag(host, level, pos, "powered") {
        return false;
    }
    common::set(host, level, pos, "powered", if detected { "true" } else { "false" });
    let click = if detected { "block.tripwire.click_on" } else { "block.tripwire.click_off" };
    common::sound(host, level, pos, click, 0.4, 1.4);
    true
}

pub struct TrapPart {
    trap: Trap,
    key: BlockKey,
}

#[mod_api::horizon_part]
impl BlockPart for TrapPart {
    fn use_without_item(&self, host: &mut dyn ServerHost, event: &mut UseWithoutItemEvent<'_>) -> Option<InteractionResult> {
        if matches!(self.trap, Trap::Snare | Trap::SpikeWall | Trap::Sprayer | Trap::Tripwire) {
            return None;
        }
        let player = host.player(event.click.player)?;
        let level = player.level(host)?;
        let used = fire(host, level, event.click.pos, self.trap, Cause::Use, Some(player.entity()));
        used.then_some(InteractionResult::Success)
    }

    fn entity_inside(&self, _: &mut dyn LevelRandomHost, event: &mut EntityInsideEvent<'_>) {
        let cause = if matches!(self.trap, Trap::Jaw | Trap::Shock | Trap::SpikeWall) {
            Cause::Inside
        } else if self.trap.triggers_on_contact() {
            Cause::Contact
        } else {
            return;
        };
        if let Ok(entity) = u32::try_from(event.entity) {
            let pos = [event.pos.x, event.pos.y, event.pos.z];
            queue(event.dimension, pos, cause, Some(entity));
        }
    }

    fn neighbor_changed_v2(&self, level: &mut dyn LevelWriteHost, event: &mut NeighborChangedV2Event) {
        let pos = [event.pos.x, event.pos.y, event.pos.z];
        let latched = matches!(self.trap, Trap::SpikeWall | Trap::Sprayer);
        if latched || level.has_neighbor_signal(pos) {
            queue(event.dimension.key().id(), pos, Cause::Signal, None);
        }
    }

    fn is_signal_source(&self, _: &dyn mod_api::LevelHost, event: &mut mod_api::IsSignalSourceEvent) {
        if self.trap == Trap::Tripwire {
            event.source = true;
        }
    }

    fn block_signal(&self, level: &dyn mod_api::LevelHost, event: &mut mod_api::BlockSignalEvent) {
        if self.trap == Trap::Tripwire && level.state_property(event.state, "powered") == Some("true") {
            event.signal = 15;
        }
    }

    fn on_place(&self, level: &mut dyn LevelWriteHost, event: &mut OnPlaceEvent) -> mod_api::Flow {
        let pos = [event.pos.x, event.pos.y, event.pos.z];
        let placed = level.state_block(event.old).map(str::to_owned) != level.state_block(event.state).map(str::to_owned);
        if placed && let Some(interval) = self.trap.loop_interval() {
            level.schedule_block_tick(pos, self.key, interval);
        }
        if let Some((property, active, _, delay)) = self.trap.reset() {
            let now = level.state_property(event.state, property) == Some(active);
            let before = !placed && level.state_property(event.old, property) == Some(active);
            if now && !before {
                level.schedule_block_tick(pos, self.key, delay);
            }
        }
        mod_api::Flow::Continue
    }

    fn tick_block(&self, level: &mut dyn LevelWriteHost, event: &mut TickBlockEvent) -> mod_api::Flow {
        let pos = [event.pos.x, event.pos.y, event.pos.z];
        let dimension = event.dimension.key().id();
        if let Some((property, active, idle, _)) = self.trap.reset()
            && level.state_property(event.state, property) == Some(active)
        {
            level.set_block_property(pos, property, idle, 3);
            queue(dimension, pos, Cause::Expired, None);
            if let Some(interval) = self.trap.loop_interval() {
                level.schedule_block_tick(pos, self.key, interval);
            }
            return mod_api::Flow::Continue;
        }
        if self.trap == Trap::Snare && level.state_property(event.state, "active") == Some("true") {
            let now = level.game_time().unwrap_or(i64::MAX);
            let mut snared = common::lock(&SNARED);
            snared.retain(|entry| entry.2 > now);
            if !snared.iter().any(|entry| entry.0 == dimension && entry.1 == pos) {
                level.set_block_property(pos, "active", "false", 3);
            }
        }
        if let Some(interval) = self.trap.loop_interval() {
            queue(dimension, pos, Cause::Loop, None);
            level.schedule_block_tick(pos, self.key, interval);
        }
        mod_api::Flow::Continue
    }

    fn set_placed_by(&self, host: &mut dyn ServerHost, event: &mut SetPlacedByEvent<'_>) {
        if let Some(horizontal) = self.trap.faces_placer() {
            common::face_placer(host, event, horizontal);
        }
    }

    fn state_for_placement(
        &self,
        level: &dyn mod_api::LevelHost,
        event: &mut StateForPlacementEvent<'_>,
    ) -> Option<Option<mod_api::BlockState>> {
        if self.trap != Trap::SpikeWall {
            return None;
        }
        let face = common::DIRS.iter().find(|entry| entry.2 == event.context.face)?.0;
        level.state_with_property(event.state, "facing", face).map(Some)
    }
}

pub fn register(r: &mut dyn Registrar) {
    for trap in Trap::ALL {
        let key = r.block_key(trap.block());
        r.block_part(key, TrapPart { trap, key });
    }
}

#[cfg(test)]
mod more_traps_rules {
    use super::*;

    #[test]
    fn every_trap_resolves_from_its_block() {
        for trap in Trap::ALL {
            assert_eq!(Trap::from_block(trap.block()), Some(trap));
        }
        assert_eq!(Trap::from_block("minecraft:sand"), None);
    }

    #[test]
    fn reset_delays_follow_the_java_scheduled_ticks() {
        let delays = [Trap::CryoMine, Trap::Ejector, Trap::Shock, Trap::Vent, Trap::Singularity, Trap::Mirage, Trap::Decoy]
            .map(|trap| trap.reset().map(|reset| reset.3));
        assert_eq!(delays, [60, 60, 100, 40, 30, 140, 50].map(Some));
        assert_eq!(Trap::Jaw.reset(), None);
    }

    #[test]
    fn contact_triggers_follow_the_java_entity_inside_overrides() {
        let contact: Vec<Trap> = Trap::ALL.into_iter().filter(|trap| trap.triggers_on_contact()).collect();
        assert_eq!(contact, vec![Trap::CryoMine, Trap::Ejector, Trap::Vent, Trap::Singularity, Trap::Mirage]);
        assert!(!Trap::Vent.contact_allowed(true, false, false));
        assert!(Trap::Vent.contact_allowed(false, false, false));
        assert!(!Trap::Singularity.contact_allowed(false, true, false));
        assert!(!Trap::Mirage.contact_allowed(false, true, false));
        assert!(!Trap::Mirage.contact_allowed(false, false, true));
        assert!(Trap::Mirage.contact_allowed(false, false, false));
        assert!(Trap::Singularity.contact_allowed(false, false, true));
    }

    #[test]
    fn mechanical_targets_are_recognised_by_their_kind() {
        assert!(is_mechanical("sandstorm:cyber_hound"));
        assert!(is_mechanical("sandstorm:derelict_automaton"));
        assert!(!is_mechanical("minecraft:zombie"));
    }
}
