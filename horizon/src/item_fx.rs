use mod_api::{
    ActiveEffect, BlockState, EntityRef, EquipmentSlot, Hand, Identifier, ItemStack, LevelRef, LivingRef, ParticleKey,
    ParticleOptions, PlayerRef, Registrar, ServerHost, SoundSource, Text,
};
use std::collections::HashMap;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicU64, Ordering};

pub const PARTICLES: [&str; 18] = [
    "snowflake",
    "item_snowball",
    "electric_spark",
    "sonic_boom",
    "crit",
    "item_slime",
    "campfire_cosy_smoke",
    "poof",
    "explosion_emitter",
    "explosion",
    "soul_fire_flame",
    "reverse_portal",
    "end_rod",
    "flame",
    "witch",
    "dust",
    "glow",
    "cloud",
];

const SPACE_SUIT: [(EquipmentSlot, &str); 4] = [
    (EquipmentSlot::Head, "sandstorm:space_suit_helmet"),
    (EquipmentSlot::Chest, "sandstorm:space_suit_chestplate"),
    (EquipmentSlot::Legs, "sandstorm:space_suit_leggings"),
    (EquipmentSlot::Feet, "sandstorm:space_suit_boots"),
];

static PARTICLE_KEYS: OnceLock<HashMap<&'static str, ParticleKey>> = OnceLock::new();
static SEED: AtomicU64 = AtomicU64::new(0x9E37_79B9_7F4A_7C15);

pub fn register(r: &mut dyn Registrar) {
    let keys = PARTICLES.iter().map(|name| (*name, r.particle_key(&format!("minecraft:{name}")))).collect();
    let _ = PARTICLE_KEYS.set(keys);
}

pub fn random_unit() -> f64 {
    let mut value = SEED.fetch_add(0x9E37_79B9_7F4A_7C15, Ordering::Relaxed);
    value = (value ^ (value >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    value = (value ^ (value >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    ((value ^ (value >> 31)) >> 11) as f64 / (1u64 << 53) as f64
}

pub fn add(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

pub fn sub(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

pub fn scale(a: [f64; 3], factor: f64) -> [f64; 3] {
    [a[0] * factor, a[1] * factor, a[2] * factor]
}

pub fn length(a: [f64; 3]) -> f64 {
    (a[0] * a[0] + a[1] * a[1] + a[2] * a[2]).sqrt()
}

pub fn normalize(a: [f64; 3]) -> [f64; 3] {
    let size = length(a);
    if size < 1.0e-6 { [0.0, 0.0, 0.0] } else { scale(a, 1.0 / size) }
}

pub fn block_of(pos: [f64; 3]) -> [i32; 3] {
    [pos[0].floor() as i32, pos[1].floor() as i32, pos[2].floor() as i32]
}

pub fn center(pos: [i32; 3]) -> [f64; 3] {
    [pos[0] as f64 + 0.5, pos[1] as f64 + 0.5, pos[2] as f64 + 0.5]
}

pub fn segment_hits_box(from: [f64; 3], to: [f64; 3], bounds: [[f64; 3]; 2], grow: f64) -> Option<f64> {
    let delta = sub(to, from);
    let mut enter = 0.0_f64;
    let mut exit = 1.0_f64;
    for axis in 0..3 {
        let low = bounds[0][axis] - grow;
        let high = bounds[1][axis] + grow;
        if delta[axis].abs() < 1.0e-9 {
            if from[axis] < low || from[axis] > high {
                return None;
            }
            continue;
        }
        let a = (low - from[axis]) / delta[axis];
        let b = (high - from[axis]) / delta[axis];
        enter = enter.max(a.min(b));
        exit = exit.min(a.max(b));
        if enter > exit {
            return None;
        }
    }
    Some(enter)
}

pub fn sound(host: &mut dyn ServerHost, level: LevelRef, at: [f64; 3], id: &str, volume: f32, pitch: f32) {
    level.play_sound(host, id, at, SoundSource::Players, volume, pitch);
}

pub fn block_sound(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3], id: &str, volume: f32, pitch: f32) {
    level.play_sound(host, id, center(pos), SoundSource::Blocks, volume, pitch);
}

pub fn particles(
    host: &mut dyn ServerHost,
    level: LevelRef,
    name: &str,
    at: [f64; 3],
    spread: [f64; 3],
    speed: f64,
    count: i32,
) {
    if let Some(key) = PARTICLE_KEYS.get().and_then(|keys| keys.get(name)) {
        level.send_particles(host, &ParticleOptions::simple(*key), None, at, spread, speed, count);
    }
}

pub fn dust(host: &mut dyn ServerHost, level: LevelRef, rgb: u32, size: f32, at: [f64; 3], spread: f64, count: i32) {
    if let Some(key) = PARTICLE_KEYS.get().and_then(|keys| keys.get("dust")) {
        let mut options = ParticleOptions::simple(*key);
        options.color = [
            ((rgb >> 16) & 0xFF) as f32 / 255.0,
            ((rgb >> 8) & 0xFF) as f32 / 255.0,
            (rgb & 0xFF) as f32 / 255.0,
            1.0,
        ];
        options.scale = size;
        level.send_particles(host, &options, None, at, [spread; 3], 0.02, count);
    }
}

pub fn living_of(host: &dyn ServerHost, entity: EntityRef) -> Option<LivingRef> {
    if entity.is_alive(host) != Some(true) {
        return None;
    }
    host.living(entity)
}

pub fn player_living(host: &dyn ServerHost, player_entity_id: i32) -> Option<(EntityRef, LivingRef)> {
    let entity = host.entity(u32::try_from(player_entity_id).ok()?)?;
    Some((entity, host.living(entity)?))
}

pub fn kind_id(host: &dyn ServerHost, entity: EntityRef) -> String {
    entity.kind(host).map(|kind| kind.id(host)).unwrap_or_default()
}

pub fn is_hostile(host: &dyn ServerHost, entity: EntityRef) -> bool {
    let id = kind_id(host, entity);
    id.contains("sandworm") || host.entity_type_is_enemy(&id)
}

pub const OVERRIDDEN_TAG: &str = "sandstorm.overridden";

pub fn is_companion(host: &dyn ServerHost, living: LivingRef) -> bool {
    living.is_tamed(host) == Some(true)
        || living.entity().tags(host).is_some_and(|tags| tags.iter().any(|tag| tag == OVERRIDDEN_TAG))
}

pub fn living_around(
    host: &dyn ServerHost,
    level: LevelRef,
    min: [f64; 3],
    max: [f64; 3],
    skip: Option<EntityRef>,
) -> Vec<(EntityRef, LivingRef)> {
    level
        .entities_in(host, min, max)
        .unwrap_or_default()
        .into_iter()
        .filter(|entity| Some(entity.id()) != skip.map(EntityRef::id))
        .filter_map(|entity| living_of(host, entity).map(|living| (entity, living)))
        .collect()
}

pub fn around(
    host: &dyn ServerHost,
    level: LevelRef,
    at: [f64; 3],
    radius: f64,
    skip: Option<EntityRef>,
) -> Vec<(EntityRef, LivingRef)> {
    living_around(host, level, sub(at, [radius; 3]), add(at, [radius; 3]), skip)
}

pub fn hurt(host: &mut dyn ServerHost, target: EntityRef, kind: &str, amount: f32, attacker: Option<EntityRef>) -> bool {
    target.hurt(host, &format!("minecraft:{kind}"), amount, attacker, attacker) == Some(true)
}

pub fn effect(host: &mut dyn ServerHost, living: LivingRef, name: &str, duration: i32, amplifier: i32) {
    if let Some(key) = host.effect_key(&format!("minecraft:{name}")) {
        living.add_effect(host, &ActiveEffect::new(key, duration, amplifier, false, true, true));
    }
}

pub fn accelerate(host: &mut dyn ServerHost, entity: EntityRef, velocity: [f64; 3]) {
    if crate::gap2_survival::shields(host, entity) {
        return;
    }
    let player = host.living(entity).and_then(|living| living.player(host));
    match player {
        Some(player) => {
            player.set_velocity(host, velocity);
        }
        None => {
            entity.set_velocity(host, velocity);
        }
    }
}

pub fn push(host: &mut dyn ServerHost, entity: EntityRef, delta: [f64; 3]) {
    let current = entity.velocity(host).unwrap_or_default();
    accelerate(host, entity, add(current, delta));
}

pub fn item_id(host: &dyn ServerHost, stack: &ItemStack) -> String {
    stack.item().id(host)
}

pub fn new_stack(host: &dyn ServerHost, id: &str, count: u32) -> Option<ItemStack> {
    let key = host.item_key(&Identifier::parse(id).ok()?)?;
    ItemStack::new(key, count)
}

pub fn wears(host: &dyn ServerHost, living: LivingRef, slot: EquipmentSlot) -> bool {
    SPACE_SUIT
        .iter()
        .find(|(candidate, _)| *candidate == slot)
        .is_some_and(|(_, id)| living.equipment(host, slot).is_some_and(|stack| item_id(host, &stack) == *id))
}

pub fn suit_pieces(host: &dyn ServerHost, living: LivingRef) -> usize {
    SPACE_SUIT.iter().filter(|(slot, _)| wears(host, living, *slot)).count()
}

pub fn consume_held(host: &mut dyn ServerHost, living: LivingRef, hand: Hand) {
    let Some(stack) = living.hand_item(host, hand) else {
        return;
    };
    let _ = living.set_hand_item(host, hand, stack.shrink(1));
}

pub fn hand_slot(hand: Hand) -> EquipmentSlot {
    match hand {
        Hand::Main => EquipmentSlot::MainHand,
        Hand::Off => EquipmentSlot::OffHand,
    }
}

pub fn give_or_drop(host: &mut dyn ServerHost, player: PlayerRef, id: &str) {
    if let Some(stack) = new_stack(host, id, 1) {
        let _ = player.give_stack(host, stack);
    }
}

pub fn notify(host: &mut dyn ServerHost, player: PlayerRef, key: &str, arguments: Vec<Text>) {
    let _ = player.action_bar(host, Text::translate(key, arguments));
}

pub fn chat(host: &mut dyn ServerHost, player: PlayerRef, key: &str, arguments: Vec<Text>) {
    let _ = player.tell(host, Text::translate(key, arguments));
}

pub fn set_block(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3], state: BlockState) -> bool {
    level.set_block(host, pos, state, mod_api::BlockUpdateFlags::NEIGHBORS | mod_api::BlockUpdateFlags::CLIENTS)
        == Ok(true)
}

pub fn state_of(host: &dyn ServerHost, name: &str) -> Option<BlockState> {
    host.block_state_id(name)
}

#[cfg(test)]
mod item_fx_rules {
    use super::*;

    #[test]
    fn segment_reaches_a_box_in_front_and_misses_one_aside() {
        let bounds = [[4.0, 0.0, -0.5], [5.0, 2.0, 0.5]];
        let hit = segment_hits_box([0.0, 1.0, 0.0], [10.0, 1.0, 0.0], bounds, 0.0);
        assert_eq!(hit, Some(0.4));
        assert!(segment_hits_box([0.0, 1.0, 3.0], [10.0, 1.0, 3.0], bounds, 0.3).is_none());
        assert!(segment_hits_box([0.0, 1.0, 0.0], [3.0, 1.0, 0.0], bounds, 0.0).is_none());
    }

    #[test]
    fn random_values_stay_in_the_unit_range() {
        assert!((0..1000).map(|_| random_unit()).all(|value| (0.0..1.0).contains(&value)));
    }
}
