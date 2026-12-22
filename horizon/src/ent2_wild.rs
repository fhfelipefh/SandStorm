use crate::ent2_common::*;
use crate::entity_hostiles::{Actor, explode};
use crate::entity_rules::Species;
use crate::entity_world::*;
use crate::item_suit;
use crate::vec3::Vec3;
use mod_api::{EntityRef, ExplosionInteraction, Hand, PlayerRef, ServerHost, Text};
use std::collections::HashMap;
use std::sync::{LazyLock, Mutex, PoisonError};

const WATER: &str = "sandstorm:potable_water_bottle";
const PUMP: &str = "sandstorm:desalination_filter";
const ARTWORKS: [&str; 3] = ["sandstorm:sandstone_statue", "sandstorm:clay_urn", "sandstorm:terracotta_amphora"];

pub const TRADES: [(&str, u32, u32); 4] = [
    ("sandstorm:scrap_metal", 2, 1),
    ("sandstorm:circuit_board", 1, 2),
    ("sandstorm:electric_component", 1, 3),
    ("sandstorm:tech_disc", 1, 4),
];

static CANISTERS: LazyLock<Mutex<HashMap<u32, bool>>> = LazyLock::new(Mutex::default);

pub fn reset() {
    CANISTERS.lock().unwrap_or_else(PoisonError::into_inner).clear();
}

pub fn ruptures(damage_type: &str, roll: f64) -> bool {
    damage_type.contains("fire") || damage_type.contains("lava") || damage_type.contains("explosion") || roll < 0.15
}

pub fn rupture_on_hit(id: u32, damage_type: &str, roll: f64) {
    if ruptures(damage_type, roll)
        && let Some(intact) = CANISTERS.lock().unwrap_or_else(PoisonError::into_inner).get_mut(&id)
    {
        *intact = false;
    }
}

fn hurt_now(host: &dyn ServerHost, actor: &Actor) -> bool {
    actor.entity.hurt_time(host).unwrap_or(0) > 0
}

fn attacker(host: &dyn ServerHost, actor: &Actor) -> Option<EntityRef> {
    host.living(actor.entity)?.last_attacker(host)
}

fn nearest_player(host: &dyn ServerHost, actor: &Actor, range: f64) -> Option<Nearby> {
    living_in(host, actor.level, around(actor.pos, range, range, range), actor.entity)
        .into_iter()
        .filter(|other| other.kind == PLAYER && !untouchable(host, other.entity) && other.pos.distance_to(actor.pos) <= range)
        .min_by(|a, b| a.pos.distance_to(actor.pos).total_cmp(&b.pos.distance_to(actor.pos)))
}

fn flee(host: &mut dyn ServerHost, actor: &Actor, from: Vec3, speed: f64) {
    let away = Vec3::new(actor.pos.x - from.x, 0.0, actor.pos.z - from.z).normalize().scale(16.0);
    actor.mob.move_to(host, [actor.pos.x + away.x, actor.pos.y, actor.pos.z + away.z], speed);
}

fn magnetic_escape(host: &mut dyn ServerHost, actor: &Actor) {
    sound(host, actor.level, "minecraft:entity.splash_potion.break", actor.pos, 1.5, 0.8);
    sound(host, actor.level, "minecraft:entity.lightning_bolt.impact", actor.pos, 0.8, 1.8);
    particles(host, actor.level, "minecraft:electric_spark", above(actor.pos, 0.8), Vec3::new(0.8, 0.8, 0.8), 0.2, 50);
    particles(host, actor.level, "minecraft:campfire_cosy_smoke", above(actor.pos, 0.5), Vec3::new(0.5, 0.5, 0.5), 0.05, 30);
    particles(host, actor.level, "minecraft:poof", above(actor.pos, 0.2), Vec3::new(0.5, 0.3, 0.5), 0.05, 25);
    for player in living_in(host, actor.level, around(actor.pos, 16.0, 16.0, 16.0), actor.entity) {
        if player.kind == PLAYER {
            effect(host, player.entity, "minecraft:nausea", 140, 0);
            if let Some(living) = host.living(player.entity)
                && let Some(found) = living.player(host)
            {
                crate::ui_sync::interfere(found.uuid(), 140);
            }
        }
    }
    actor.entity.discard(host);
}

fn nomad(host: &mut dyn ServerHost, actor: &Actor, memory: &mut Memory) {
    if hurt_now(host, actor) && alive(host, actor.entity) {
        magnetic_escape(host, actor);
        return;
    }
    if memory.countdown("trading") > 0 {
        memory.set_flag("fleeing", false);
        actor.mob.stop(host);
        return;
    }
    if memory.int("tick") % 10 != 0 {
        return;
    }
    let threat = nearest_player(host, actor, 12.0)
        .filter(|player| player.entity.is_shift_key_down(host) != Some(true))
        .filter(|player| player.pos.distance_to(actor.pos) < 8.0 || player.entity.is_sprinting(host) == Some(true));
    memory.set_flag("fleeing", threat.is_some());
    if let Some(threat) = threat {
        flee(host, actor, threat.pos, 1.45);
    }
}

fn steam(host: &mut dyn ServerHost, actor: &Actor, memory: &mut Memory, target: EntityRef, at: Vec3) {
    actor.mob.stop(host);
    actor.mob.look_at(host, array(at));
    let ticks = memory.int("steam") + 1;
    memory.set("steam", ticks);
    let from = above(actor.pos, 0.4);
    let direction = above(at, 0.8).subtract(from).normalize();
    let nozzle = Vec3::new(from.x + direction.x * 0.7, from.y + direction.y * 0.7, from.z + direction.z * 0.7);
    if ticks <= 10 {
        particles(host, actor.level, "minecraft:poof", nozzle, Vec3::new(0.1, 0.1, 0.1), 0.02, 3);
        if ticks == 1 {
            sound(host, actor.level, "minecraft:block.lava.extinguish", nozzle, 0.6, 1.8);
        }
        return;
    }
    for step in 0..6 {
        let reach = f64::from(step) * 1.1;
        let point = Vec3::new(nozzle.x + direction.x * reach, nozzle.y + direction.y * reach, nozzle.z + direction.z * reach);
        particles(host, actor.level, "minecraft:campfire_cosy_smoke", point, Vec3::new(0.1, 0.1, 0.1), 0.02, 1);
    }
    if ticks % 5 == 0 {
        sound(host, actor.level, "minecraft:block.lava.extinguish", nozzle, 0.9, 0.8);
        if actor.pos.distance_to(at) <= 8.0 {
            match player_of(host, target) {
                Some(player) if !untouchable(host, target) => {
                    let stored = item_suit::charge(host, player).energy;
                    item_suit::consume(host, player, stored.min(5000));
                    tell(host, player, "message.sandstorm.beetle_scalding_steam");
                    effect(host, target, "minecraft:slowness", 60, 1);
                    hurt(host, target, "minecraft:on_fire", 1.0, Some(actor.entity));
                }
                Some(_) => {}
                None => {
                    hurt(host, target, "minecraft:dry_out", 1.0, Some(actor.entity));
                    effect(host, target, "minecraft:slowness", 60, 1);
                }
            }
        }
    }
    if ticks >= 40 {
        memory.set("steam", 0);
        memory.set("steam_cooldown", 90);
    }
}

fn awaken(host: &mut dyn ServerHost, actor: &Actor, memory: &mut Memory) {
    memory.set_flag("awake", true);
    particles(host, actor.level, "minecraft:campfire_cosy_smoke", above(actor.pos, 0.4), Vec3::new(0.4, 0.2, 0.4), 0.05, 20);
    sound(host, actor.level, "minecraft:entity.shulker.open", actor.pos, 1.0, 0.85);
    sound(host, actor.level, "minecraft:block.lava.extinguish", actor.pos, 0.8, 1.4);
}

fn find_block(host: &dyn ServerHost, actor: &Actor, radius: i32, height: i32, wanted: &[&str]) -> Option<[i32; 3]> {
    let base = cell(actor.pos);
    (-height..=height)
        .flat_map(|y| (-radius..=radius).flat_map(move |x| (-radius..=radius).map(move |z| [base[0] + x, base[1] + y, base[2] + z])))
        .find(|pos| wanted.contains(&block_id(host, actor.level, *pos).as_str()))
}

fn beetle(host: &mut dyn ServerHost, actor: &Actor, memory: &mut Memory) {
    let brusque = nearest_player(host, actor, 1.4).filter(|player| {
        let motion = velocity(host, player.entity);
        player.entity.is_sprinting(host) == Some(true) || motion.x * motion.x + motion.z * motion.z > 0.04
    });
    let struck = hurt_now(host, actor);
    let pump = if memory.int("tick") % 100 == 0 { find_block(host, actor, 8, 2, &[PUMP]) } else { None };
    let working = pump.filter(|pos| actor.level.has_neighbor_signal(host, *pos) || memory.flag("awake"));
    if !memory.flag("awake") {
        if struck || brusque.is_some() || working.is_some() {
            awaken(host, actor, memory);
        } else {
            actor.mob.stop(host);
            let fall = velocity(host, actor.entity).y.min(0.0);
            actor.entity.set_velocity(host, [0.0, fall, 0.0]);
            return;
        }
    }
    let provoker = brusque.map(|player| player.entity).or_else(|| if struck { attacker(host, actor) } else { None });
    if let Some(provoker) = provoker.filter(|entity| !untouchable(host, *entity)) {
        let living = host.living(provoker);
        actor.mob.set_target(host, living);
        memory.set("anger", 400);
    }
    if memory.countdown("anger") == 1 {
        drop_target(host, actor);
    }
    memory.countdown("steam_cooldown");
    if let Some(pos) = working {
        memory.set_point("pump", centre(pos));
    }
    let target = target_entity(host, actor).and_then(|target| Some((target, position(host, target)?)));
    if let Some((target, at)) = target {
        if memory.int("steam") > 0 || (memory.int("steam_cooldown") <= 0 && at.distance_to(actor.pos) <= 8.0) {
            steam(host, actor, memory, target, at);
            return;
        }
        if memory.int("tick") % 10 == 0 {
            actor.mob.move_to(host, array(at), 1.0);
        }
        return;
    }
    memory.set("steam", 0);
    if memory.int("tick") % 40 == 0
        && let Some(at) = memory.point("pump")
    {
        let angle = crate::item_fx::random_unit() * std::f64::consts::TAU;
        actor.mob.move_to(host, [at.x + angle.cos() * 3.0, at.y, at.z + angle.sin() * 3.0], 0.8);
    }
}

fn grazer(host: &mut dyn ServerHost, actor: &Actor, memory: &mut Memory) {
    let intact = !memory.flag("canister_broken");
    let still = {
        let mut canisters = CANISTERS.lock().unwrap_or_else(PoisonError::into_inner);
        *canisters.entry(actor.entity.id()).or_insert(intact)
    };
    if intact && !still {
        memory.set_flag("canister_broken", true);
        let tank = above(actor.pos, 1.0);
        explode(host, actor.level, Some(actor.entity), tank, 2.2, ExplosionInteraction::None);
        particles(host, actor.level, "minecraft:flame", above(actor.pos, 1.2), Vec3::new(0.4, 0.4, 0.4), 0.1, 12);
        particles(host, actor.level, "minecraft:campfire_cosy_smoke", tank, Vec3::new(0.3, 0.3, 0.3), 0.05, 8);
    }
    if !memory.flag("overridden") && hurt_now(host, actor) && memory.countdown("panic") <= 0 && memory.int("tick") % 10 == 0 {
        if let Some(from) = attacker(host, actor).and_then(|entity| position(host, entity)) {
            flee(host, actor, from, 1.4);
            memory.set("panic", 2);
        }
    }
}

fn curator(host: &mut dyn ServerHost, actor: &Actor, memory: &mut Memory) {
    let target = target_entity(host, actor);
    if hurt_now(host, actor) {
        memory.set("alarm", 300);
    } else if target.is_some_and(|target| kind_id(host, target) == PLAYER) && memory.int("alarm") <= 0 {
        memory.set("alarm", 400);
        sound(host, actor.level, "minecraft:entity.iron_golem.hurt", actor.pos, 1.5, 1.5);
    }
    memory.countdown("alarm");
    if target.is_some() {
        memory.set("alarm", memory.int("alarm").max(1));
        return;
    }
    if memory.int("alarm") > 0 {
        return;
    }
    if memory.countdown("inspect") > 0 {
        if let Some(artwork) = memory.point("artwork") {
            actor.mob.look_at(host, array(artwork));
        }
        return;
    }
    if memory.int("tick") % 100 == 0
        && crate::item_fx::random_unit() < 0.6
        && let Some(pos) = find_block(host, actor, 8, 2, &ARTWORKS)
    {
        let at = centre(pos);
        memory.set_point("artwork", at);
        memory.set("inspect", 100);
        actor.mob.move_to(host, array(at), 0.7);
    }
}

pub fn tick(host: &mut dyn ServerHost, actor: &Actor, memory: &mut Memory) {
    match actor.species {
        Species::NomadScavenger => nomad(host, actor, memory),
        Species::AquiferBeetle => beetle(host, actor, memory),
        Species::Grazer => grazer(host, actor, memory),
        Species::CuratorSentinel => curator(host, actor, memory),
        _ => {}
    }
}

fn barter(host: &mut dyn ServerHost, player: PlayerRef, hand: Hand, held: u32, memory: &mut Memory) -> bool {
    let (reward, count, cost) = TRADES[memory.int("trade").rem_euclid(4) as usize];
    let Some(living) = host.living(player.entity()) else { return false };
    let Some(water) = living.hand_item(host, hand) else { return false };
    if held < cost {
        return false;
    }
    let Some(goods) = item_stack(host, reward, count as i32) else { return false };
    if player.is_creative(host) != Some(true) {
        let _ = living.set_hand_item(host, hand, water.shrink(cost));
    }
    let _ = player.give_stack(host, goods);
    if let Some(bottles) = item_stack(host, "minecraft:glass_bottle", cost as i32) {
        let _ = player.give_stack(host, bottles);
    }
    true
}

fn offer(host: &mut dyn ServerHost, player: PlayerRef, memory: &Memory) {
    let (reward, count, cost) = TRADES[memory.int("trade").rem_euclid(4) as usize];
    let Some(goods) = item_stack(host, reward, count as i32) else { return };
    let name = goods.display_name(host).unwrap_or_else(|| Text::literal(reward.to_string()));
    let line = Text::translate("%sx water -> %sx %s".to_string(), vec![Text::literal(cost.to_string()), Text::literal(count.to_string()), name]);
    let _ = player.action_bar(host, line);
}

pub fn interact(host: &mut dyn ServerHost, action: &crate::ent2_companions::Use<'_>, memory: &mut Memory) -> bool {
    if action.species != Species::NomadScavenger {
        return false;
    }
    memory.set("trading", 100);
    memory.set_flag("fleeing", false);
    let held = host
        .living(action.player.entity())
        .and_then(|living| living.hand_item(host, action.hand))
        .filter(|_| action.item == WATER)
        .map(|stack| stack.count());
    match held {
        Some(count) if !action.sneaking => {
            if !barter(host, action.player, action.hand, count, memory) {
                offer(host, action.player, memory);
            }
        }
        _ => {
            if action.sneaking {
                memory.set("trade", (memory.int("trade") + 1).rem_euclid(4));
            }
            offer(host, action.player, memory);
        }
    }
    if let (Some(level), Some(pos)) = (action.entity.level(host), position(host, action.entity)) {
        sound(host, level, "minecraft:entity.villager.trade", pos, 1.0, 0.8);
    }
    true
}

#[cfg(test)]
mod ent2_wild_rules {
    use super::*;

    #[test]
    fn canisters_burst_from_heat_blasts_or_bad_luck() {
        assert!(ruptures("minecraft:in_fire", 0.9));
        assert!(ruptures("minecraft:player_explosion", 0.9));
        assert!(ruptures("minecraft:player_attack", 0.1));
        assert!(!ruptures("minecraft:player_attack", 0.5));
    }

    #[test]
    fn every_nomad_trade_names_a_declared_item() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("data/sandstorm/horizon/item");
        for (reward, _, cost) in TRADES {
            assert!(cost > 0);
            assert!(root.join(format!("{}.json", reward.trim_start_matches("sandstorm:"))).exists(), "{reward}");
        }
    }
}
