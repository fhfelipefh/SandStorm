use crate::item_fx as fx;
use crate::item_suit;
use crate::more_common as common;
use crate::more_inventory;
use mod_api::{
    ArrowPickup, ClipBlock, ClipFluid, Hand, Host, HostSide, HurtEnemyEvent, Identifier, InteractionResult, ItemPart,
    LevelRef, LivingRef, PlayerRef, Registrar, ReleaseUsingEvent, ServerHost, Text, UseAnimation, UseAnimationV2Event,
    UseDurationEvent, UseItemEvent,
};

pub const BLASTER: &str = "sandstorm:pneumatic_sand_blaster";
pub const BOW: &str = "sandstorm:composite_recurve_bow";
pub const VIBRO_BLADE: &str = "sandstorm:energized_vibro_blade";
pub const CRYSKNIFE: &str = "sandstorm:vibro_crysknife";

const HOLD: i32 = 72000;
const MIN_CHARGE: i32 = 6;
const FULL_CHARGE: i32 = 14;
const BLAST_RANGE: f64 = 24.0;
const MOTOR: &str = "motor_active";
const ARROWS: [&str; 3] = ["minecraft:arrow", "minecraft:spectral_arrow", "minecraft:tipped_arrow"];

pub fn blast_damage(distance: f64, charge: f32) -> f32 {
    let base = if distance <= 4.0 {
        10.0
    } else if distance <= 12.0 {
        6.5
    } else if distance <= 24.0 {
        3.5
    } else {
        0.0
    };
    base * charge
}

pub fn bow_power(charge: i32) -> f32 {
    let ratio = charge as f32 / 15.0;
    ((ratio * ratio + ratio * 2.0) / 3.0).min(1.0)
}

fn granular(block: &str) -> bool {
    matches!(
        block,
        "minecraft:sand"
            | "minecraft:red_sand"
            | "minecraft:sandstone"
            | "minecraft:red_sandstone"
            | "minecraft:gravel"
            | "minecraft:suspicious_sand"
            | "minecraft:suspicious_gravel"
    )
}

fn sand_available(host: &dyn ServerHost, player: PlayerRef, level: LevelRef, at: [f64; 3]) -> bool {
    let carried = player.inventory_slots(host).unwrap_or_default().iter().any(|(_, stack)| {
        matches!(fx::item_id(host, stack).as_str(), "minecraft:sand" | "minecraft:red_sand")
    });
    let center = fx::block_of(at);
    let desert = level
        .biome_at(host, center)
        .is_some_and(|biome| ["desert", "badlands", "dune"].iter().any(|part| biome.contains(part)));
    carried
        || desert
        || (-3..=3).any(|x| {
            (-2..=1).any(|y| {
                (-3..=3).any(|z| {
                    let pos = [center[0] + x, center[1] + y, center[2] + z];
                    granular(&common::block_id(host, level, pos))
                })
            })
        })
}

struct Holder {
    player: PlayerRef,
    living: LivingRef,
    level: LevelRef,
    hand: Hand,
    creative: bool,
}

fn holder(host: &dyn ServerHost, entity: Option<i32>, item: &str) -> Option<Holder> {
    let (_, living) = fx::player_living(host, entity?)?;
    let player = living.player(host)?;
    let hand = [Hand::Main, Hand::Off]
        .into_iter()
        .find(|hand| living.hand_item(host, *hand).is_some_and(|stack| fx::item_id(host, &stack) == item))?;
    Some(Holder { player, living, level: player.level(host)?, hand, creative: player.is_creative(host) == Some(true) })
}

fn blast(host: &mut dyn ServerHost, holder: &Holder, charge: i32) -> bool {
    let entity = holder.player.entity();
    let level = holder.level;
    let (Some(at), Some(eye), Some(view)) = (entity.position(host), entity.eye_position(host), entity.view_vector(host))
    else {
        return false;
    };
    if !sand_available(host, holder.player, level, at) {
        fx::sound(host, level, at, "minecraft:block.dispenser.fail", 1.0, 1.6);
        fx::notify(host, holder.player, "message.sandstorm.pneumatic_sand_blaster.no_sand", Vec::new());
        return false;
    }
    let fraction = (charge as f32 / FULL_CHARGE as f32).min(1.0);
    let look = fx::normalize(view);
    let end = fx::add(eye, fx::scale(look, BLAST_RANGE * f64::from(fraction)));
    let mut impact = match level.clip(host, eye, end, ClipBlock::Collider, ClipFluid::None) {
        Some(hit) if !hit.miss => hit.location,
        _ => end,
    };
    let low = std::array::from_fn(|axis| eye[axis].min(impact[axis]) - 1.2);
    let high = std::array::from_fn(|axis| eye[axis].max(impact[axis]) + 1.2);
    let target = fx::living_around(host, level, low, high, Some(entity))
        .into_iter()
        .filter_map(|(entity, living)| {
            let bounds = entity.bounding_box(host)?;
            fx::segment_hits_box(eye, impact, bounds, 0.3).map(|at| (at, entity, living, bounds))
        })
        .min_by(|left, right| left.0.total_cmp(&right.0));
    if let Some((_, target, living, bounds)) = target {
        impact = fx::scale(fx::add(bounds[0], bounds[1]), 0.5);
        let distance = fx::length(fx::sub(impact, eye));
        let damage = blast_damage(distance, fraction);
        if damage > 0.0 {
            fx::hurt(host, target, "player_attack", damage, Some(entity));
            let power = if distance <= 4.0 { 1.2 } else if distance <= 12.0 { 0.6 } else { 0.3 };
            let push = fx::scale(look, power * f64::from(fraction));
            fx::push(host, target, [push[0], 0.15, push[2]]);
            if distance <= 4.0 {
                fx::effect(host, living, "blindness", 30, 0);
            } else if distance > 12.0 {
                fx::effect(host, living, "slowness", 40, 0);
            }
        }
    }
    let path = fx::sub(impact, eye);
    let steps = (fx::length(path) * 3.0).max(6.0) as i32;
    for step in 0..=steps {
        let point = fx::add(eye, fx::scale(path, f64::from(step) / f64::from(steps)));
        common::dust_particles(host, level, "minecraft:sand", point, 0.04, 2);
        if step % 3 == 0 {
            common::particles(host, level, "crit", point, [0.01; 3], 0.01, 1);
        }
    }
    common::dust_particles(host, level, "minecraft:sand", impact, 0.2, 16);
    common::particles(host, level, "poof", impact, [0.1; 3], 0.02, 4);
    fx::sound(host, level, at, "minecraft:block.sand.break", 1.2, 1.6);
    fx::sound(host, level, at, "minecraft:entity.wind_charge.wind_burst", 0.8, 1.7);
    fx::sound(host, level, at, "minecraft:block.dispenser.launch", 0.9, 1.2);
    true
}

fn shoot(host: &mut dyn ServerHost, holder: &Holder, charge: i32) -> bool {
    let power = bow_power(charge);
    if power < 0.1 {
        return false;
    }
    let is_arrow = |host: &dyn ServerHost, id: u32| {
        holder.player.inventory_slots(host)?.into_iter().find(|(slot, stack)| {
            (id == u32::MAX || *slot == id) && ARROWS.contains(&fx::item_id(host, stack).as_str())
        })
    };
    let found = is_arrow(host, u32::MAX);
    let (slot, stack) = match found {
        Some((slot, stack)) => (Some(slot), stack),
        None if holder.creative => match fx::new_stack(host, "minecraft:arrow", 1) {
            Some(stack) => (None, stack),
            None => return false,
        },
        None => return false,
    };
    let id = fx::item_id(host, &stack);
    let kind = if id == "minecraft:spectral_arrow" { "minecraft:spectral_arrow" } else { "minecraft:arrow" };
    let Ok(kind) = Identifier::parse(kind) else {
        return false;
    };
    let Some(arrow) =
        host.spawn_projectile_from_rotation(holder.living, &kind, &stack, 0.0, power * 3.8, 0.4)
    else {
        return false;
    };
    if power >= 1.0 {
        arrow.set_critical(host, true);
    }
    arrow.set_pickup(host, if holder.creative { ArrowPickup::CreativeOnly } else { ArrowPickup::Allowed });
    if !holder.creative {
        if let Some(slot) = slot {
            let _ = holder.player.set_inventory_slot(host, slot, stack.shrink(1));
        }
        holder.living.hurt_and_break(host, fx::hand_slot(holder.hand), 1);
    }
    if let Some(at) = holder.player.entity().position(host) {
        let pitch = 1.0 / (fx::random_unit() as f32 * 0.4 + 1.2) + power * 0.5;
        fx::sound(host, holder.level, at, "minecraft:entity.arrow.shoot", 1.0, pitch);
    }
    true
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Charged {
    Blaster,
    Bow,
}

pub struct ChargePart(pub Charged);

#[mod_api::horizon_part]
impl ItemPart for ChargePart {
    fn use_duration(&self, _: &dyn Host, event: &mut UseDurationEvent<'_>) {
        event.duration = HOLD;
    }

    fn use_animation_v2(&self, _: &dyn Host, event: &mut UseAnimationV2Event<'_>) {
        *event.animation = match self.0 {
            Charged::Blaster => UseAnimation::Crossbow,
            Charged::Bow => UseAnimation::Bow,
        };
    }

    fn release_using(&self, host: HostSide, event: &mut ReleaseUsingEvent<'_>) {
        let HostSide::Server(host) = host else {
            return;
        };
        let item = match self.0 {
            Charged::Blaster => BLASTER,
            Charged::Bow => BOW,
        };
        let Some(holder) = holder(host, event.entity, item) else {
            return;
        };
        let charge = HOLD - event.time_left;
        event.used = match self.0 {
            Charged::Blaster => {
                let fired = charge >= MIN_CHARGE && blast(host, &holder, charge);
                if fired {
                    holder.living.hurt_and_break(host, fx::hand_slot(holder.hand), 1);
                    holder.player.set_item_cooldown(host, BLASTER, 12);
                }
                fired
            }
            Charged::Bow => shoot(host, &holder, charge),
        };
    }
}

fn toggle_motor(host: &mut dyn ServerHost, uuid: u128, hand: Hand) -> Option<InteractionResult> {
    let player = host.player(uuid)?;
    let level = player.level(host)?;
    let at = player.entity().position(host)?;
    let living = host.living(player.entity())?;
    let mut stack = living.hand_item(host, hand)?;
    let next = !more_inventory::flag(&stack, MOTOR);
    if next && !item_suit::consume(host, player, 15) {
        let _ = player.action_bar(host, Text::translate("tooltip.sandstorm.weapon.no_power", Vec::new()));
        fx::sound(host, level, at, "sandstorm:suit.battery.low", 1.0, 1.0);
        return Some(InteractionResult::Fail);
    }
    more_inventory::set_flag(&mut stack, MOTOR, next);
    stack.set_glint_override(host, next.then_some(true));
    let _ = living.set_hand_item(host, hand, Some(stack));
    let (sound, pitch) = if next {
        ("minecraft:block.beacon.activate", 1.8)
    } else {
        ("minecraft:block.beacon.deactivate", 1.4)
    };
    fx::sound(host, level, at, sound, 0.9, pitch);
    Some(InteractionResult::Success)
}

#[derive(Clone, Copy)]
pub enum Blade {
    Vibro,
    Crysknife,
}

pub struct BladePart(pub Blade);

#[mod_api::horizon_part]
impl ItemPart for BladePart {
    fn use_item(&self, host: HostSide, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return Some(InteractionResult::Success);
        };
        match self.0 {
            Blade::Vibro => toggle_motor(host, event.player, event.hand),
            Blade::Crysknife => {
                let player = host.player(event.player)?;
                let level = player.level(host)?;
                let at = player.entity().position(host)?;
                fx::sound(host, level, at, "sandstorm:item.vibro_crysknife.swing", 0.8, 1.6);
                Some(InteractionResult::Success)
            }
        }
    }

    fn hurt_enemy(&self, host: &mut dyn ServerHost, event: &mut HurtEnemyEvent<'_>) {
        let Some(player) = host.acting_player() else {
            return;
        };
        let (Some(level), Some(target)) = (player.level(host), host.entity(event.entity)) else {
            return;
        };
        let Some(at) = target.position(host) else {
            return;
        };
        let middle = [at[0], at[1] + 0.9, at[2]];
        match self.0 {
            Blade::Vibro => {
                if !more_inventory::flag(event.stack, MOTOR) || !item_suit::consume(host, player, 15) {
                    return;
                }
                fx::hurt(host, target, "player_attack", 13.0, Some(player.entity()));
                common::particles(host, level, "electric_spark", middle, [0.25; 3], 0.08, 14);
                common::particles(host, level, "crit", middle, [0.2; 3], 0.05, 8);
                fx::sound(host, level, at, "minecraft:entity.player.attack.crit", 1.1, 1.7);
                if event.kind.ends_with("sandworm")
                    && let Some(living) = host.living(target)
                {
                    fx::effect(host, living, "slowness", 60, 2);
                    fx::sound(host, level, at, "minecraft:entity.lightning_bolt.thunder", 0.4, 2.0);
                }
            }
            Blade::Crysknife => {
                if !item_suit::consume(host, player, 200) {
                    return;
                }
                fx::hurt(host, target, "magic", 4.5, Some(player.entity()));
                common::particles(host, level, "electric_spark", middle, [0.2; 3], 0.05, 8);
                fx::sound(host, level, at, "sandstorm:item.vibro_crysknife.hit", 1.0, 1.5);
            }
        }
    }
}

fn idle_motors(host: &mut dyn ServerHost, player: PlayerRef) {
    for (slot, mut stack) in player.inventory_slots(host).unwrap_or_default() {
        if fx::item_id(host, &stack) != VIBRO_BLADE || !more_inventory::flag(&stack, MOTOR) {
            continue;
        }
        if item_suit::consume(host, player, 2) {
            continue;
        }
        more_inventory::set_flag(&mut stack, MOTOR, false);
        stack.set_glint_override(host, None);
        let _ = player.set_inventory_slot(host, slot, Some(stack));
        if let (Some(level), Some(at)) = (player.level(host), player.entity().position(host)) {
            fx::sound(host, level, at, "sandstorm:suit.battery.low", 1.0, 1.0);
        }
    }
}

pub fn tick(host: &mut dyn ServerHost) {
    let dimension = host.dimension();
    let Some(now) = host.level(dimension).and_then(|level| level.game_time(host)) else {
        return;
    };
    if now % 6 != 0 && now % 20 != 0 {
        return;
    }
    for player in crate::event_world::players(host) {
        if now % 20 == 0 {
            idle_motors(host, player);
        }
        if now % 6 != 0 {
            continue;
        }
        let running = host
            .living(player.entity())
            .and_then(|living| living.hand_item(host, Hand::Main))
            .is_some_and(|stack| fx::item_id(host, &stack) == VIBRO_BLADE && more_inventory::flag(&stack, MOTOR));
        if running && let (Some(level), Some(at)) = (player.level(host), player.entity().position(host)) {
            common::particles(host, level, "electric_spark", [at[0], at[1] + 1.2, at[2]], [0.15; 3], 0.02, 2);
        }
    }
}

pub fn register(r: &mut dyn Registrar) {
    for (item, charged) in [(BLASTER, Charged::Blaster), (BOW, Charged::Bow)] {
        let key = r.item_key(item);
        r.item_part(key, ChargePart(charged));
    }
    for (item, blade) in [(VIBRO_BLADE, Blade::Vibro), (CRYSKNIFE, Blade::Crysknife)] {
        let key = r.item_key(item);
        r.item_part(key, BladePart(blade));
    }
}

#[cfg(test)]
mod more_weapons_rules {
    use super::*;

    #[test]
    fn blast_damage_falls_off_in_three_bands() {
        assert_eq!([3.0, 10.0, 20.0, 30.0].map(|distance| blast_damage(distance, 1.0)), [10.0, 6.5, 3.5, 0.0]);
        assert_eq!(blast_damage(3.0, 0.5), 5.0);
    }

    #[test]
    fn the_recurve_bow_reaches_full_power_in_fifteen_ticks() {
        assert_eq!(bow_power(15), 1.0);
        assert_eq!(bow_power(40), 1.0);
        assert!(bow_power(1) < 0.1);
    }
}
