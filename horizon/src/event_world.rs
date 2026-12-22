use crate::wfc::SplitMix;
use mod_api::HostBlockStates;
use mod_api::{
    ActiveEffect, BlockUpdateFlags, EntityRef, Heightmap, Host, LevelRef, PlayerRef, ServerHost, Text,
};
use std::sync::atomic::{AtomicU64, Ordering};

pub const OVERWORLD: &str = "minecraft:overworld";
pub const NETHER: &str = "minecraft:the_nether";
pub const END: &str = "minecraft:the_end";
pub const GENERATOR: &str = "sandstorm:desert_planet";

static SEED: AtomicU64 = AtomicU64::new(0x5A17);

pub fn rng(salt: u64) -> SplitMix {
    let step = SEED.fetch_add(0x9E37_79B9, Ordering::Relaxed);
    SplitMix(step ^ salt.wrapping_mul(0x2545_F491_4F6C_DD1D))
}

pub fn chance(random: &mut SplitMix, probability: f64) -> bool {
    f64::from(random.next_int(10_000)) < probability * 10_000.0
}

pub fn overworld(host: &dyn ServerHost) -> Option<LevelRef> {
    host.level(OVERWORLD)
}

pub fn is_sandstorm_world(host: &dyn ServerHost) -> bool {
    is_sandstorm_host(host)
}

pub fn is_sandstorm_host(host: &dyn Host) -> bool {
    host.level(OVERWORLD)
        .and_then(|level| level.generator_type(host))
        .is_some_and(|id| id.to_string() == GENERATOR)
}

pub fn players(host: &dyn ServerHost) -> Vec<PlayerRef> {
    let mut all = Vec::new();
    for dimension in [OVERWORLD, NETHER, END] {
        if let Some(found) = host.level(dimension).and_then(|level| level.online_players(host)) {
            all.extend(found);
        }
    }
    all
}

pub fn dimension_of(host: &dyn ServerHost, player: PlayerRef) -> String {
    player.dimension(host).map(|id| id.to_string()).unwrap_or_default()
}

pub fn is_exempt(host: &dyn ServerHost, player: PlayerRef) -> bool {
    player.is_creative(host).unwrap_or(false) || player.is_spectator(host).unwrap_or(false)
}

pub fn tell(host: &mut dyn ServerHost, player: PlayerRef, key: &str) {
    let _ = player.tell(host, Text::translate(key, Vec::new()));
}

pub fn overlay(host: &mut dyn ServerHost, player: PlayerRef, key: &str) {
    let _ = player.action_bar(host, Text::translate(key, Vec::new()));
}

pub fn block_pos(at: [f64; 3]) -> [i32; 3] {
    [at[0].floor() as i32, at[1].floor() as i32, at[2].floor() as i32]
}

pub fn center(pos: [i32; 3]) -> [f64; 3] {
    [f64::from(pos[0]) + 0.5, f64::from(pos[1]) + 0.5, f64::from(pos[2]) + 0.5]
}

pub fn offset(pos: [i32; 3], dx: i32, dy: i32, dz: i32) -> [i32; 3] {
    [pos[0] + dx, pos[1] + dy, pos[2] + dz]
}

pub fn distance_sq(a: [f64; 3], b: [f64; 3]) -> f64 {
    (a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)
}

pub fn block_id(host: &dyn ServerHost, level: LevelRef, pos: [i32; 3]) -> Option<String> {
    let key = level.block(host, pos)?;
    Some(key.id(host))
}

pub fn is_air(host: &dyn ServerHost, level: LevelRef, pos: [i32; 3]) -> bool {
    matches!(
        block_id(host, level, pos).as_deref(),
        Some("minecraft:air" | "minecraft:cave_air" | "minecraft:void_air")
    )
}

pub fn is_solid(host: &dyn ServerHost, level: LevelRef, pos: [i32; 3]) -> bool {
    level.block_state(host, pos).is_some_and(|state| {
        !host.block_states().is_air(state).unwrap_or(true)
            && !host.block_states().replaceable(state).unwrap_or(true)
    })
}

pub fn set_block(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3], name: &str) -> bool {
    let Some(state) = host.block_state_id(name) else { return false };
    level
        .set_block(host, pos, state, BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS)
        .unwrap_or(false)
}

pub fn top_y(host: &mut dyn ServerHost, dimension: &str, x: i32, z: i32) -> Option<i32> {
    host.surface_heights(dimension, &[(x, z)], Heightmap::MotionBlocking)
        .ok()
        .and_then(|columns| columns.first().copied().flatten())
}

pub fn is_sheltered(host: &dyn ServerHost, level: LevelRef, pos: [i32; 3]) -> bool {
    let sky = |at: [i32; 3]| level.can_see_sky(host, at).unwrap_or(true);
    if !sky(pos) || !sky(offset(pos, 0, 1, 0)) {
        return true;
    }
    if (1..=32).any(|dy| is_solid(host, level, offset(pos, 0, dy, 0))) {
        return true;
    }
    let walls = [(1, 0), (-1, 0), (0, 1), (0, -1)]
        .iter()
        .filter(|(dx, dz)| (1..=6).any(|step| is_solid(host, level, offset(pos, dx * step, 0, dz * step))))
        .count();
    walls >= 3 && (1..=48).any(|dy| !is_air(host, level, offset(pos, 0, dy, 0)))
}

pub fn effect(host: &mut dyn ServerHost, entity: EntityRef, id: &str, duration: i32, amplifier: i32, visible: bool) {
    let (Some(living), Some(key)) = (host.living(entity), host.effect_key(id)) else { return };
    living.add_effect(host, &ActiveEffect::new(key, duration, amplifier, false, visible, visible));
}

pub fn remove_effect(host: &mut dyn ServerHost, entity: EntityRef, id: &str) {
    let (Some(living), Some(key)) = (host.living(entity), host.effect_key(id)) else { return };
    living.remove_effect(host, key);
}

pub fn kind_of(host: &dyn ServerHost, entity: EntityRef) -> Option<String> {
    entity.kind(host).map(|key| key.id(host))
}

pub fn tags_of(host: &dyn ServerHost, entity: EntityRef) -> Vec<String> {
    entity.tags(host).unwrap_or_default()
}

pub fn set_prefixed_tag(host: &mut dyn ServerHost, entity: EntityRef, prefix: &str, value: &str) {
    for tag in tags_of(host, entity).into_iter().filter(|tag| tag.starts_with(prefix)) {
        entity.remove_tag(host, &tag);
    }
    entity.add_tag(host, &format!("{prefix}{value}"));
}

pub fn prefixed_value(tags: &[String], prefix: &str) -> Option<i64> {
    tags.iter().find_map(|tag| tag.strip_prefix(prefix)?.parse().ok())
}

pub fn item_in(host: &dyn ServerHost, stack: Option<&mod_api::ItemStack>) -> Option<String> {
    stack.map(|stack| stack.item().id(host))
}

#[cfg(test)]
mod event_world_rules {
    use super::*;

    #[test]
    fn block_positions_floor_negative_coordinates() {
        assert_eq!(block_pos([-0.5, 64.9, 3.0]), [-1, 64, 3]);
    }

    #[test]
    fn prefixed_tag_values_parse_the_suffix() {
        let tags = vec!["a".to_owned(), "sandstorm.suit_energy:1200".to_owned()];
        assert_eq!(prefixed_value(&tags, "sandstorm.suit_energy:"), Some(1200));
        assert_eq!(prefixed_value(&tags, "sandstorm.suit_temp:"), None);
    }

    #[test]
    fn chance_respects_the_bounds() {
        let mut random = rng(1);
        assert!(!chance(&mut random, 0.0));
        assert!(chance(&mut random, 1.0));
    }
}
