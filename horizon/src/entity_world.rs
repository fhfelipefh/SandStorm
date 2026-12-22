use crate::entity_rules::Species;
use crate::vec3::{Aabb, Vec3};
use mod_api::{
    ActiveEffect, AttachmentCodec, AttachmentType, BlockState, Compound, EntityRef, Holder, Identifier, ItemStack, LevelRef, LivingRef,
    ParticleKey, ParticleOptions, PlayerRef, Registrar, ServerHost, SoundSource, Tag, Text,
};
use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};

pub const PARTICLES: [&str; 14] = [
    "minecraft:block",
    "minecraft:explosion",
    "minecraft:explosion_emitter",
    "minecraft:electric_spark",
    "minecraft:sonic_boom",
    "minecraft:poof",
    "minecraft:gust_emitter_large",
    "minecraft:crit",
    "minecraft:snowflake",
    "minecraft:campfire_cosy_smoke",
    "minecraft:happy_villager",
    "minecraft:smoke",
    "minecraft:flame",
    "minecraft:end_rod",
];

static PARTICLE_KEYS: OnceLock<HashMap<&'static str, ParticleKey>> = OnceLock::new();
static INPUTS: Mutex<Option<HashMap<u128, i32>>> = Mutex::new(None);

pub const DATA: AttachmentType<Compound> = AttachmentType {
    namespace: "sandstorm",
    name: "entity_brain",
    default: Compound::new,
    codec: Some(AttachmentCodec { encode: |value| Ok(value.clone()), decode: |value| Ok(value.clone()) }),
    copy_on_death: false,
    sync: false,
};

pub fn register(r: &mut dyn Registrar) {
    let mut keys = HashMap::new();
    for name in PARTICLES {
        keys.insert(name, r.particle_key(name));
    }
    let _ = PARTICLE_KEYS.set(keys);
}

pub fn set_input(player: u128, flags: i32) {
    if let Ok(mut inputs) = INPUTS.lock() {
        inputs.get_or_insert_with(HashMap::new).insert(player, flags);
    }
}

pub fn input(player: u128) -> i32 {
    INPUTS.lock().ok().and_then(|inputs| inputs.as_ref().and_then(|map| map.get(&player).copied())).unwrap_or(0)
}

#[derive(Default)]
pub struct Memory {
    pub values: Compound,
}

impl Memory {
    pub fn int(&self, key: &str) -> i64 {
        match self.values.get(&key.into()) {
            Some(Tag::Long(value)) => *value,
            _ => 0,
        }
    }

    pub fn has(&self, key: &str) -> bool {
        self.values.contains_key(&key.into())
    }

    pub fn set(&mut self, key: &str, value: i64) {
        self.values.insert(key.into(), Tag::Long(value));
    }

    pub fn flag(&self, key: &str) -> bool {
        self.int(key) != 0
    }

    pub fn set_flag(&mut self, key: &str, value: bool) {
        self.set(key, i64::from(value));
    }

    pub fn countdown(&mut self, key: &str) -> i64 {
        let value = self.int(key);
        if value > 0 {
            self.set(key, value - 1);
        }
        value
    }

    pub fn uuid(&self, key: &str) -> Option<u128> {
        let high = format!("{key}_hi");
        let low = format!("{key}_lo");
        if !self.has(&high) {
            return None;
        }
        let value = (u128::from(self.int(&high) as u64) << 64) | u128::from(self.int(&low) as u64);
        (value != 0).then_some(value)
    }

    pub fn set_uuid(&mut self, key: &str, value: u128) {
        self.set(&format!("{key}_hi"), (value >> 64) as u64 as i64);
        self.set(&format!("{key}_lo"), value as u64 as i64);
    }

    pub fn point(&self, key: &str) -> Option<Vec3> {
        if !self.has(&format!("{key}_x")) {
            return None;
        }
        let read = |axis: &str| self.int(&format!("{key}_{axis}")) as f64 / 1000.0;
        Some(Vec3::new(read("x"), read("y"), read("z")))
    }

    pub fn clear_point(&mut self, key: &str) {
        for axis in ["x", "y", "z"] {
            self.values.remove(&format!("{key}_{axis}").as_str().into());
        }
    }

    pub fn set_point(&mut self, key: &str, value: Vec3) {
        for (axis, component) in [("x", value.x), ("y", value.y), ("z", value.z)] {
            self.set(&format!("{key}_{axis}"), (component * 1000.0).round() as i64);
        }
    }
}

pub fn load(host: &mut dyn ServerHost, entity: EntityRef) -> Option<Memory> {
    DATA.get(host.attachments(), Holder::Entity(entity.id())).ok().map(|values| Memory { values })
}

pub fn store(host: &mut dyn ServerHost, entity: EntityRef, memory: Memory) {
    let _ = DATA.set(host.attachments(), Holder::Entity(entity.id()), memory.values);
}

pub fn array(value: Vec3) -> [f64; 3] {
    [value.x, value.y, value.z]
}

pub fn vector(value: [f64; 3]) -> Vec3 {
    Vec3::new(value[0], value[1], value[2])
}

pub fn position(host: &dyn ServerHost, entity: EntityRef) -> Option<Vec3> {
    entity.position(host).map(vector)
}

pub fn velocity(host: &dyn ServerHost, entity: EntityRef) -> Vec3 {
    entity.velocity(host).map(vector).unwrap_or(Vec3::ZERO)
}

pub fn kind_id(host: &dyn ServerHost, entity: EntityRef) -> String {
    entity.kind(host).map(|key| key.id(host)).unwrap_or_default()
}

pub fn species_of(host: &dyn ServerHost, entity: EntityRef) -> Option<Species> {
    Species::from_id(&kind_id(host, entity))
}

pub struct Nearby {
    pub entity: EntityRef,
    pub living: LivingRef,
    pub kind: String,
    pub pos: Vec3,
}

pub fn entities_in(host: &dyn ServerHost, level: LevelRef, bounds: Aabb) -> Vec<EntityRef> {
    level
        .entities_in(host, [bounds.min_x, bounds.min_y, bounds.min_z], [bounds.max_x, bounds.max_y, bounds.max_z])
        .unwrap_or_default()
}

pub fn living_in(host: &dyn ServerHost, level: LevelRef, bounds: Aabb, except: EntityRef) -> Vec<Nearby> {
    entities_in(host, level, bounds)
        .into_iter()
        .filter(|other| other.id() != except.id())
        .filter_map(|other| {
            let living = host.living(other)?;
            if living.health(host).unwrap_or(0.0) <= 0.0 {
                return None;
            }
            Some(Nearby { entity: other, living, kind: kind_id(host, other), pos: position(host, other)? })
        })
        .collect()
}

pub fn around(center: Vec3, x: f64, y: f64, z: f64) -> Aabb {
    Aabb::new(center.x - x, center.y - y, center.z - z, center.x + x, center.y + y, center.z + z)
}

pub fn player_of(host: &dyn ServerHost, entity: EntityRef) -> Option<PlayerRef> {
    host.living(entity).and_then(|living| living.player(host))
}

pub fn untouchable(host: &dyn ServerHost, entity: EntityRef) -> bool {
    player_of(host, entity).is_some_and(|player| {
        player.is_creative(host) == Some(true) || matches!(player.game_mode(host), Some(mod_api::GameMode::Spectator))
    })
}

pub fn effect(host: &mut dyn ServerHost, target: EntityRef, id: &str, duration: i32, amplifier: i32) {
    let Some(living) = host.living(target) else { return };
    let Some(key) = host.effect_key(id) else { return };
    living.add_effect(host, &ActiveEffect::new(key, duration, amplifier, false, true, true));
}

pub fn hurt(host: &mut dyn ServerHost, target: EntityRef, damage_type: &str, amount: f32, source: Option<EntityRef>) {
    if untouchable(host, target) {
        return;
    }
    target.hurt(host, damage_type, amount, source, source);
}

pub fn sound(host: &mut dyn ServerHost, level: LevelRef, id: &str, at: Vec3, volume: f32, pitch: f32) {
    level.play_sound(host, id, array(at), SoundSource::Hostile, volume, pitch);
}

pub fn particles(host: &mut dyn ServerHost, level: LevelRef, id: &str, at: Vec3, spread: Vec3, speed: f64, count: i32) {
    let Some(key) = PARTICLE_KEYS.get().and_then(|keys| keys.get(id).copied()) else { return };
    level.send_particles(host, &ParticleOptions::simple(key), None, array(at), array(spread), speed, count);
}

pub fn block_state_at(host: &dyn ServerHost, level: LevelRef, at: Vec3) -> Option<BlockState> {
    level.block_state(host, [at.x.floor() as i32, at.y.floor() as i32, at.z.floor() as i32])
}

pub fn sand_burst(host: &mut dyn ServerHost, level: LevelRef, at: Vec3, spread: Vec3, speed: f64, count: i32) {
    let Some(key) = PARTICLE_KEYS.get().and_then(|keys| keys.get("minecraft:block").copied()) else { return };
    let state = block_state_at(host, level, Vec3::new(at.x, at.y - 1.0, at.z));
    let Some(state) = state else { return };
    level.send_particles(host, &ParticleOptions::simple(key), Some(state), array(at), array(spread), speed, count);
}

pub fn block_id(host: &dyn ServerHost, level: LevelRef, pos: [i32; 3]) -> String {
    level.block(host, pos).map(|key| key.id(host)).unwrap_or_default()
}

pub fn item_stack(host: &dyn ServerHost, id: &str, count: i32) -> Option<ItemStack> {
    let key = host.item_key(&Identifier::parse(id).ok()?)?;
    ItemStack::new(key, u32::try_from(count).ok()?)
}

pub fn item_id(host: &dyn ServerHost, stack: Option<&ItemStack>) -> String {
    stack.map(|stack| stack.item().id(host)).unwrap_or_default()
}

pub fn tell(host: &mut dyn ServerHost, player: PlayerRef, key: &str) {
    let _ = player.action_bar(host, Text::translate(key.to_string(), Vec::new()));
}

#[cfg(test)]
mod entity_memory_rules {
    use super::*;

    #[test]
    fn memory_round_trips_counters_uuids_and_points() {
        let mut memory = Memory::default();
        assert_eq!(memory.uuid("owner"), None);
        memory.set_uuid("owner", u128::MAX - 7);
        assert_eq!(memory.uuid("owner"), Some(u128::MAX - 7));
        memory.set_point("home", Vec3::new(-12.5, 64.0, 3.25));
        assert_eq!(memory.point("home"), Some(Vec3::new(-12.5, 64.0, 3.25)));
        memory.set("cooldown", 2);
        assert_eq!(memory.countdown("cooldown"), 2);
        assert_eq!(memory.countdown("cooldown"), 1);
        assert_eq!(memory.countdown("cooldown"), 0);
        assert_eq!(memory.int("cooldown"), 0);
    }

    #[test]
    fn inputs_are_kept_per_player() {
        set_input(7, 5);
        set_input(8, 1);
        assert_eq!(input(7), 5);
        assert_eq!(input(9), 0);
    }
}
