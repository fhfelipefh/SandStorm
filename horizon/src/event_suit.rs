use crate::chip::ExoSuitChip;
use crate::event_weather::{causes_sand_damage, solar_efficiency};
use crate::event_world::{
    block_id, block_pos, center, effect, is_exempt, is_sandstorm_world, is_sheltered, item_in, kind_of,
    offset, overlay, players, prefixed_value, set_prefixed_tag, tags_of, END, NETHER, OVERWORLD,
};
use crate::suit::SuitPower;
use mod_api::{EquipmentSlot, LevelRef, PlayerRef, ServerHost, SoundSource};
use std::collections::HashMap;
use std::sync::Mutex;

pub const ENERGY_TAG: &str = "sandstorm.suit_energy:";
pub const TEMP_TAG: &str = "sandstorm.suit_temp:";
pub const TIER_TAG: &str = "sandstorm.capacity_tier:";
pub const UPGRADE_TAG: &str = "sandstorm.upgrade.";
const CHIP_TAG: &str = "sandstorm.chip.";
const BATTERY_BONUS: i64 = 50_000;
const THERMAL_INTERVAL: u64 = 10;
const JETPACK_FUEL: i32 = 1200;
pub const SUIT_PIECES: [(EquipmentSlot, &str, &str); 4] = [
    (EquipmentSlot::Head, "armor.head", "sandstorm:space_suit_helmet"),
    (EquipmentSlot::Chest, "armor.chest", "sandstorm:space_suit_chestplate"),
    (EquipmentSlot::Legs, "armor.legs", "sandstorm:space_suit_leggings"),
    (EquipmentSlot::Feet, "armor.feet", "sandstorm:space_suit_boots"),
];

#[derive(Clone, Copy, Default)]
struct Surroundings {
    sheltered: bool,
    heat_bonus: f64,
    salt_room: bool,
}

#[derive(Default)]
struct SuitState {
    temperature: HashMap<u128, f64>,
    surroundings: HashMap<u128, Surroundings>,
    jetpack_fuel: HashMap<u128, i32>,
    ticks: u64,
}

static STATE: Mutex<Option<SuitState>> = Mutex::new(None);

fn with_state<T>(run: impl FnOnce(&mut SuitState) -> T) -> Option<T> {
    let mut state = STATE.lock().ok()?;
    Some(run(state.get_or_insert_with(SuitState::default)))
}

pub fn reset() {
    with_state(|state| *state = SuitState::default());
}

pub fn forget(player: u128) {
    with_state(|state| {
        state.temperature.remove(&player);
        state.surroundings.remove(&player);
        state.jetpack_fuel.remove(&player);
    });
}

pub fn set_charge(host: &mut dyn ServerHost, player: PlayerRef, energy: i64, temperature: f64) {
    with_state(|state| state.temperature.insert(player.uuid(), temperature));
    persist(host, player, energy, temperature);
}

fn persist(host: &mut dyn ServerHost, player: PlayerRef, energy: i64, temperature: f64) {
    let entity = player.entity();
    set_prefixed_tag(host, entity, ENERGY_TAG, &energy.to_string());
    set_prefixed_tag(host, entity, TEMP_TAG, &((temperature * 100.0).round() as i64).to_string());
}

pub fn chip_tag(chip: ExoSuitChip) -> String {
    let name = match chip {
        ExoSuitChip::SeismicSonar => "seismic_sonar",
        ExoSuitChip::JetbootThruster => "jetboot_thruster",
        ExoSuitChip::GravitationalMagnet => "gravitational_magnet",
        ExoSuitChip::OsmoticRecycler => "osmotic_recycler",
        ExoSuitChip::KineticDeflector => "kinetic_deflector",
        ExoSuitChip::GliderModule => "glider_module",
        ExoSuitChip::EvasiveReflexThruster => "evasive_reflex_thruster",
        ExoSuitChip::AsymptoticInfinityBarrier => "asymptotic_infinity_barrier",
    };
    format!("{CHIP_TAG}{name}")
}

pub fn suit_from_tags(tags: &[String]) -> SuitPower {
    let mut suit = SuitPower::with_defaults();
    let tier = prefixed_value(tags, TIER_TAG).unwrap_or(0);
    let battery = tags.iter().any(|tag| tag.strip_prefix(UPGRADE_TAG) == Some("battery"));
    if tier > 0 {
        suit.set_capacity_tier(tier as i32);
    } else if battery {
        suit.set_capacity(crate::suit::BASE_CAPACITY + BATTERY_BONUS);
    }
    if let Some(energy) = prefixed_value(tags, ENERGY_TAG) {
        suit.energy_storage().set_stored_energy(energy);
    }
    if let Some(temperature) = prefixed_value(tags, TEMP_TAG).filter(|value| *value > 0) {
        suit.thermal().set_current_temperature(temperature as f64 / 100.0);
    }
    for chip in ExoSuitChip::ALL {
        if tags.contains(&chip_tag(chip)) {
            suit.install_chip(chip);
        }
    }
    suit
}

pub fn equipped_pieces(host: &dyn ServerHost, player: PlayerRef) -> i32 {
    let Some(living) = host.living(player.entity()) else { return 0 };
    SUIT_PIECES
        .iter()
        .filter(|(slot, _, id)| item_in(host, living.equipment(host, *slot).as_ref()).as_deref() == Some(*id))
        .count() as i32
}

pub fn ambient_temperature(dimension: &str, y: i32, can_see_sky: bool, is_day: bool, tick: u64) -> f64 {
    let wave = tick as f64 * 0.05;
    if dimension == NETHER {
        48.0 + 0.3 * wave.sin()
    } else if dimension == END {
        5.0 + 0.2 * wave.cos()
    } else if y < 50 {
        (20.0 - f64::from(50 - y) * 0.25).max(2.0)
    } else if can_see_sky && is_day {
        48.0 + 0.3 * wave.sin()
    } else if can_see_sky {
        8.0 + 0.2 * wave.cos()
    } else if is_day {
        24.0 + 0.2 * wave.sin()
    } else {
        16.0
    }
}

pub fn missing_suit_poison_amplifier(missing: i32) -> i32 {
    (missing - 1).clamp(0, 3)
}

pub fn missing_suit_damage(missing: i32) -> f32 {
    if missing <= 0 { 0.0 } else { 0.5 * missing as f32 }
}

fn heat_bonus(host: &dyn ServerHost, level: LevelRef, at: [i32; 3]) -> f64 {
    let mut best = 0.0_f64;
    let mut torches = 0;
    for dx in -4..=4_i32 {
        for dy in -2..=2_i32 {
            for dz in -4..=4_i32 {
                let pos = offset(at, dx, dy, dz);
                let Some(id) = block_id(host, level, pos) else { continue };
                let Some(path) = id.split_once(':').map(|(_, path)| path) else { continue };
                let near = dx * dx + dy * dy + dz * dz;
                let tiered = |close: f64, middle: f64, far: f64| {
                    if near <= 4 { close } else if near <= 9 { middle } else { far }
                };
                let lit = || level.block_property(host, pos, "lit");
                match path {
                    "lava" | "lava_cauldron" => best = best.max(tiered(38.0, 26.0, 16.0)),
                    "campfire" | "soul_campfire" | "fire" | "soul_fire" => {
                        if lit().is_none_or(|value| value == "true") {
                            best = best.max(tiered(24.0, 16.0, 10.0));
                        }
                    }
                    "furnace" | "blast_furnace" | "smoker" | "sandstone_furnace" | "electric_arc_furnace" => {
                        if lit().is_some_and(|value| value == "true") {
                            best = best.max(tiered(20.0, 14.0, 8.0));
                        }
                    }
                    "torch" | "wall_torch" | "soul_torch" | "soul_wall_torch" | "lantern" | "soul_lantern" => {
                        torches += 1;
                    }
                    _ => {}
                }
            }
        }
    }
    if torches > 0 {
        best = best.max((f64::from(torches) * 3.5).min(14.0));
    }
    best.min(45.0)
}

fn salt_room(host: &dyn ServerHost, level: LevelRef, at: [i32; 3]) -> bool {
    let mut count = 0;
    for dx in -3..=3 {
        for dy in -1..=3 {
            for dz in -3..=3 {
                let id = block_id(host, level, offset(at, dx, dy, dz));
                if matches!(
                    id.as_deref(),
                    Some(
                        "sandstorm:salt_bricks"
                            | "sandstorm:salt_brick_stairs"
                            | "sandstorm:salt_brick_slab"
                            | "sandstorm:salt_brick_wall"
                    )
                ) {
                    count += 1;
                    if count >= 10 {
                        return true;
                    }
                }
            }
        }
    }
    false
}

pub fn tick(host: &mut dyn ServerHost) {
    if !is_sandstorm_world(host) {
        return;
    }
    let Some(tick) = with_state(|state| {
        state.ticks += 1;
        state.ticks
    }) else {
        return;
    };
    for player in players(host) {
        player_tick(host, player, tick);
    }
}

fn player_tick(host: &mut dyn ServerHost, player: PlayerRef, tick: u64) {
    let entity = player.entity();
    let (Some(level), Some(at)) = (player.level(host), entity.position(host)) else { return };
    let dimension = level.dimension_id().to_owned();
    let pos = block_pos(at);
    let uuid = player.uuid();
    let tags = tags_of(host, entity);
    let upgraded = |name: &str| tags.iter().any(|tag| tag.strip_prefix(UPGRADE_TAG) == Some(name));
    let armor = equipped_pieces(host, player);
    let creative = player.is_creative(host).unwrap_or(false);
    let exempt = is_exempt(host, player);

    if upgraded("jetpack") && !exempt {
        jetpack(host, level, player, pos);
    }

    let cached = with_state(|state| state.surroundings.get(&uuid).copied()).flatten();
    let around = match cached {
        Some(around) if tick % THERMAL_INTERVAL != 0 => around,
        _ => {
            let around = Surroundings {
                sheltered: is_sheltered(host, level, pos),
                heat_bonus: heat_bonus(host, level, pos),
                salt_room: salt_room(host, level, pos),
            };
            with_state(|state| state.surroundings.insert(uuid, around));
            around
        }
    };
    let overworld = dimension == OVERWORLD;
    let can_see_sky = !around.sheltered && level.can_see_sky(host, pos).unwrap_or(false);
    let is_day = level.get_sky_darken(host).unwrap_or(15) < 4;
    let sunlight = overworld && is_day && can_see_sky && pos[1] >= 50;
    let underground = (overworld && pos[1] < 50) || around.sheltered;
    let mut ambient = ambient_temperature(&dimension, pos[1], can_see_sky, is_day, tick);
    if around.heat_bonus > 0.0 {
        ambient = ambient.max((ambient + around.heat_bonus).min(48.0));
    }
    if upgraded("thermal") {
        ambient = 37.0 + (ambient - 37.0) * 0.5;
    }
    if around.salt_room {
        ambient = 22.0 + (ambient - 22.0) * 0.4;
    }
    if crate::gap_zones::chilled(&dimension, pos) {
        ambient = 16.0;
    }
    let mut solar = solar_efficiency();
    if upgraded("advanced_lens") {
        solar = solar.max(0.40);
    }
    let sprinting = entity.is_sprinting(host).unwrap_or(false);
    let mut suit = suit_from_tags(&tags);
    let exact = with_state(|state| state.temperature.get(&uuid).copied()).flatten();
    if let Some(temperature) = exact {
        suit.thermal().set_current_temperature(temperature);
    }
    let before = prefixed_value(&tags, ENERGY_TAG);
    suit.update_equipped_armor_count(armor);
    suit.set_infinite_energy(creative);
    suit.tick_with_efficiency(sunlight, ambient, underground, solar);
    let current = suit.thermal().current_temperature();
    if sprinting && current < 36.6 {
        suit.thermal().set_current_temperature((current + 0.06).min(36.6));
    }
    if around.salt_room && tick % 10 == 0 {
        suit.energy_storage().receive_energy(1);
    }
    crate::gap2_survival::suit_step(host, level, player, &mut suit, sunlight && !underground, solar, tick);
    chips(host, level, player, at, tick, &mut suit);
    let energy = suit.energy_storage().stored_energy();
    let capacity = suit.energy_storage().capacity();
    let temperature = suit.thermal().current_temperature();
    let overheating = suit.thermal().is_overheating();
    let freezing = suit.thermal().is_freezing();
    let heat_changed = prefixed_value(&tags, TEMP_TAG) != Some((temperature * 100.0).round() as i64);
    if before != Some(energy) || heat_changed {
        persist(host, player, energy, temperature);
    }
    with_state(|state| state.temperature.insert(uuid, temperature));

    if energy as f64 >= capacity as f64 * 0.6 && !tags.iter().any(|tag| tag == "sandstorm.battery_60") {
        entity.add_tag(host, "sandstorm.battery_60");
        crate::sys_quest::complete_condition(host, uuid, "sandstorm.battery_60");
    }
    if armor >= 4 {
        if energy > 0 && (energy as f64) < capacity as f64 * 0.15 && tick % 160 == 0 {
            level.play_sound(host, "sandstorm:suit.battery.low", center(pos), SoundSource::Players, 0.25, 1.0);
        }
        if sunlight && !underground && tick % 200 == 0 && (energy as f64) < capacity as f64 * 0.98 {
            level.play_sound(host, "sandstorm:suit.solar.charge", center(pos), SoundSource::Players, 0.10, 1.0);
        }
    }
    if exempt {
        return;
    }
    if overheating && tick % 30 == 0 {
        let damage = (1.0 + (temperature - 50.0) as f32 * 0.25).max(1.0);
        entity.hurt(host, "minecraft:dry_out", damage, None, None);
    } else if freezing && tick % 30 == 0 {
        let damage = (1.0 + (10.0 - temperature) as f32 * 0.25).max(1.0);
        entity.hurt(host, "minecraft:freeze", damage, None, None);
        let frozen = entity.ticks_frozen(host).unwrap_or(0);
        entity.set_ticks_frozen(host, (frozen + 40).min(140));
    }
    if overworld && causes_sand_damage() && can_see_sky && armor < 4 && tick % 40 == 0 {
        entity.hurt(host, "minecraft:dry_out", 1.0, None, None);
    }
    exposure(host, player, 4 - armor, tick);
}

fn exposure(host: &mut dyn ServerHost, player: PlayerRef, missing: i32, tick: u64) {
    if missing <= 0 {
        return;
    }
    let entity = player.entity();
    let amplifier = missing_suit_poison_amplifier(missing);
    let current = host
        .living(entity)
        .zip(host.effect_key("minecraft:poison"))
        .and_then(|(living, key)| living.effect(host, key));
    if current.is_none_or(|poison| poison.amplifier != amplifier || poison.duration <= 25) {
        effect(host, entity, "minecraft:poison", 60, amplifier, true);
    }
    let health = host.living(entity).and_then(|living| living.health(host));
    if tick % 30 == 0 && health.is_some_and(|health| health <= 1.0) {
        entity.hurt(host, "minecraft:magic", missing_suit_damage(missing), None, None);
    }
}

fn take_propellant(host: &mut dyn ServerHost, player: PlayerRef, consume: bool) -> bool {
    let slots = player.inventory_slots(host).unwrap_or_default();
    let Some((slot, mut stack)) = slots
        .into_iter()
        .find(|(_, stack)| stack.item().id(host) == "sandstorm:propellant_cartridge")
    else {
        return false;
    };
    if !consume {
        return true;
    }
    let count = stack.count();
    if count <= 1 {
        return player.set_inventory_slot(host, slot, None).is_ok();
    }
    stack.set_count(count - 1).is_ok() && player.set_inventory_slot(host, slot, Some(stack)).is_ok()
}

fn set_flight(host: &mut dyn ServerHost, player: PlayerRef, may_fly: bool) {
    let Some(mut abilities) = player.abilities(host) else { return };
    abilities.may_fly = may_fly;
    abilities.flying = abilities.flying && may_fly;
    player.set_abilities(host, abilities);
}

fn jetpack(host: &mut dyn ServerHost, level: LevelRef, player: PlayerRef, pos: [i32; 3]) {
    let uuid = player.uuid();
    let entity = player.entity();
    let Some(abilities) = player.abilities(host) else { return };
    let mut fuel = with_state(|state| state.jetpack_fuel.get(&uuid).copied()).flatten().unwrap_or(0);
    let cartridge = take_propellant(host, player, false);
    if (fuel > 0 || cartridge) && !abilities.may_fly {
        set_flight(host, player, true);
    }
    if !abilities.flying {
        if fuel <= 0 && !cartridge && abilities.may_fly {
            set_flight(host, player, false);
        }
        return;
    }
    if fuel <= 0 {
        if take_propellant(host, player, true) {
            fuel = JETPACK_FUEL;
            overlay(host, player, "message.sandstorm.jetpack_refueled");
            level.play_sound(host, "minecraft:item.firecharge.use", center(pos), SoundSource::Players, 0.8, 1.2);
        } else {
            set_flight(host, player, false);
            overlay(host, player, "message.sandstorm.jetpack_out_of_fuel");
            level.play_sound(host, "minecraft:block.lava.extinguish", center(pos), SoundSource::Players, 0.8, 1.0);
            effect(host, entity, "minecraft:slow_falling", 100, 0, true);
            with_state(|state| state.jetpack_fuel.insert(uuid, 0));
            return;
        }
    }
    fuel -= 1;
    entity.reset_fall_distance(host);
    if entity.is_sprinting(host).unwrap_or(false) {
        if let (Some(look), Some(motion)) = (entity.view_vector(host), entity.velocity(host)) {
            entity.set_velocity(host, [motion[0] + look[0] * 0.06, motion[1] + look[1] * 0.04, motion[2] + look[2] * 0.06]);
            fuel = (fuel - 1).max(0);
        }
    }
    if fuel == 200 {
        overlay(host, player, "message.sandstorm.jetpack_fuel_low");
        level.play_sound(host, "minecraft:block.note_block.bell", center(pos), SoundSource::Players, 0.8, 1.5);
    }
    with_state(|state| state.jetpack_fuel.insert(uuid, fuel));
}

fn chips(host: &mut dyn ServerHost, level: LevelRef, player: PlayerRef, at: [f64; 3], tick: u64, suit: &mut SuitPower) {
    let entity = player.entity();
    let installed = suit.installed_chips().clone();
    let energy = suit.energy_storage().stored_energy();
    let pos = block_pos(at);
    let boxed = |radius: f64| {
        (
            [at[0] - radius, at[1] - radius, at[2] - radius],
            [at[0] + radius, at[1] + radius + 1.8, at[2] + radius],
        )
    };
    if installed.contains(&ExoSuitChip::GravitationalMagnet) && energy >= 5 && tick % 10 == 0 {
        let (min, max) = boxed(8.0);
        for other in level.entities_in(host, min, max).unwrap_or_default() {
            let kind = kind_of(host, other);
            let strength = match kind.as_deref() {
                Some("minecraft:item") => 0.35,
                Some("minecraft:experience_orb") => 0.3,
                _ => continue,
            };
            let (Some(from), Some(motion)) = (other.position(host), other.velocity(host)) else { continue };
            let delta = [at[0] - from[0], at[1] + 0.8 - from[1], at[2] - from[2]];
            let length = delta.iter().map(|d| d * d).sum::<f64>().sqrt();
            if length > 1e-4 {
                other.set_velocity(host, [
                    motion[0] + delta[0] / length * strength,
                    motion[1] + delta[1] / length * strength,
                    motion[2] + delta[2] / length * strength,
                ]);
            }
        }
        suit.consume_energy(1);
    }
    if installed.contains(&ExoSuitChip::OsmoticRecycler)
        && energy >= 20
        && tick % 60 == 0
        && player.needs_food(host).unwrap_or(false)
    {
        player.feed(host, 1, 1.0);
        suit.consume_energy(10);
    }
    if installed.contains(&ExoSuitChip::SeismicSonar)
        && energy >= 10
        && tick % 40 == 0
        && (entity.is_crouching(host).unwrap_or(false) || at[1] < 50.0)
    {
        let (min, max) = boxed(16.0);
        for other in level.entities_in(host, min, max).unwrap_or_default() {
            if other.id() != entity.id() {
                effect(host, other, "minecraft:glowing", 35, 0, false);
            }
        }
        suit.consume_energy(5);
    }
    let fall = entity.fall_distance(host).unwrap_or(0.0);
    if installed.contains(&ExoSuitChip::KineticDeflector) && energy >= 15 && fall > 3.0 {
        entity.set_fall_distance(host, (fall - 2.5).max(0.0));
        suit.consume_energy(15);
    }
    if installed.contains(&ExoSuitChip::GliderModule)
        && energy >= 2
        && !entity.on_ground(host).unwrap_or(true)
        && !entity.is_in_water(host).unwrap_or(false)
        && !host.living(entity).and_then(|living| living.is_gliding(host)).unwrap_or(false)
    {
        let (Some(motion), Some(look)) = (entity.velocity(host), entity.view_vector(host)) else { return };
        if motion[1] >= -0.05 {
            return;
        }
        let mut lift = (motion[1] * 0.75).max(-0.08);
        if level.get_sky_darken(host).unwrap_or(15) < 4 && level.can_see_sky(host, pos).unwrap_or(false) {
            lift = lift.max(-0.02);
        }
        entity.set_velocity(host, [motion[0] * 0.98 + look[0] * 0.04, lift, motion[2] * 0.98 + look[2] * 0.04]);
        entity.reset_fall_distance(host);
        if tick % 20 == 0 {
            suit.consume_energy(1);
            level.play_sound(host, "sandstorm:suit.glider.whoosh", at, SoundSource::Players, 0.4, 1.0);
        }
    }
}

#[cfg(test)]
mod event_suit_rules {
    use super::*;

    #[test]
    fn ambient_temperature_follows_dimension_height_and_sky() {
        assert!((ambient_temperature(OVERWORLD, 70, true, true, 0) - 48.0).abs() < 1e-9);
        assert!((ambient_temperature(OVERWORLD, 70, true, false, 0) - 8.2).abs() < 1e-9);
        assert!((ambient_temperature(OVERWORLD, 30, false, true, 0) - 15.0).abs() < 1e-9);
        assert!((ambient_temperature(OVERWORLD, -64, false, true, 0) - 2.0).abs() < 1e-9);
        assert!((ambient_temperature(END, 70, true, true, 0) - 5.2).abs() < 1e-9);
    }

    #[test]
    fn missing_pieces_scale_poison_and_damage() {
        assert_eq!(missing_suit_poison_amplifier(1), 0);
        assert_eq!(missing_suit_poison_amplifier(4), 3);
        assert!((missing_suit_damage(3) - 1.5).abs() < 1e-6);
        assert!(missing_suit_damage(0).abs() < 1e-6);
    }

    #[test]
    fn tags_rebuild_the_suit_with_battery_chips_and_charge() {
        let tags = vec![
            "sandstorm.upgrade.battery".to_owned(),
            "sandstorm.suit_energy:120000".to_owned(),
            "sandstorm.suit_temp:4150".to_owned(),
            chip_tag(ExoSuitChip::GliderModule),
        ];
        let mut suit = suit_from_tags(&tags);
        assert_eq!(suit.energy_storage().capacity(), 150_000);
        assert_eq!(suit.energy_storage().stored_energy(), 120_000);
        assert!((suit.thermal().current_temperature() - 41.5).abs() < 1e-9);
        assert!(suit.has_chip(ExoSuitChip::GliderModule));
    }

    #[test]
    fn chip_tags_match_the_java_enum_names() {
        assert_eq!(chip_tag(ExoSuitChip::GliderModule), "sandstorm.chip.glider_module");
        assert_eq!(chip_tag(ExoSuitChip::SeismicSonar), "sandstorm.chip.seismic_sonar");
    }
}
