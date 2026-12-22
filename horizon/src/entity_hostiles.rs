use crate::entity_rules::{Species, orbit_point, over_density, steer, yaw_towards};
use crate::entity_sandworm::update_boss_bar;
use crate::entity_world::*;
use crate::item_suit;
use crate::vec3::Vec3;
use mod_api::{
    EntityRef, ExplosionInteraction, ExplosionSettings, LevelRef, MobRef, PlayerRef, ServerHost,
};

pub struct Actor {
    pub species: Species,
    pub entity: EntityRef,
    pub mob: MobRef,
    pub level: LevelRef,
    pub pos: Vec3,
}

pub struct Foe {
    pub entity: EntityRef,
    pub pos: Vec3,
}

pub fn foe(host: &dyn ServerHost, actor: &Actor) -> Option<Foe> {
    let living = actor.mob.target(host)?;
    let entity = living.entity();
    if living.health(host).unwrap_or(0.0) <= 0.0 || untouchable(host, entity) {
        return None;
    }
    Some(Foe { entity, pos: position(host, entity)? })
}

fn sees(host: &dyn ServerHost, actor: &Actor, target: EntityRef) -> bool {
    host.living(actor.entity).and_then(|living| living.has_line_of_sight(host, target)).unwrap_or(false)
}

fn look(host: &mut dyn ServerHost, actor: &Actor, at: Vec3) {
    actor.mob.look_at(host, [at.x, at.y + 1.0, at.z]);
}

pub fn explode(host: &mut dyn ServerHost, level: LevelRef, source: Option<EntityRef>, at: Vec3, radius: f32, interaction: ExplosionInteraction) {
    let _ = level.explode(host, source, array(at), radius, false, interaction, ExplosionSettings::default());
}

pub fn melee_hit(host: &mut dyn ServerHost, actor: &Actor, memory: &mut Memory) -> Option<EntityRef> {
    let (victim, stamp) = host.living(actor.entity)?.last_hurt_mob(host)?;
    let stamp = i64::from(stamp);
    if memory.int("lasthit") == stamp {
        return None;
    }
    memory.set("lasthit", stamp);
    Some(victim)
}

fn melee_effects(host: &mut dyn ServerHost, actor: &Actor, victim: EntityRef) {
    let Some(at) = position(host, victim) else { return };
    let above = Vec3::new(at.x, at.y + 1.0, at.z);
    match actor.species {
        Species::SeismicScorpion => {
            if matches!(species_of(host, victim), Some(Species::Sandworm | Species::ApexSandworm)) {
                effect(host, victim, "minecraft:slowness", 200, 4);
                effect(host, victim, "minecraft:weakness", 200, 2);
                sound(host, actor.level, "minecraft:entity.lightning_bolt.impact", actor.pos, 1.0, 1.8);
                particles(host, actor.level, "minecraft:electric_spark", above, Vec3::new(0.6, 0.6, 0.6), 0.15, 25);
                particles(host, actor.level, "minecraft:sonic_boom", above, Vec3::ZERO, 0.0, 1);
            } else {
                effect(host, victim, "minecraft:poison", 120, 1);
                effect(host, victim, "minecraft:slowness", 100, 1);
            }
        }
        Species::ScrapSentinel => {
            effect(host, victim, "minecraft:slowness", 60, 1);
            particles(host, actor.level, "minecraft:electric_spark", above, Vec3::new(0.4, 0.4, 0.4), 0.15, 25);
            sound(host, actor.level, "minecraft:entity.lightning_bolt.impact", actor.pos, 0.7, 2.0);
        }
        Species::DefectiveSentinel => {
            effect(host, victim, "minecraft:slowness", 60, 1);
            effect(host, victim, "minecraft:weakness", 60, 0);
            sound(host, actor.level, "minecraft:entity.lightning_bolt.impact", at, 0.5, 2.0);
        }
        Species::LaborerUnit => {
            effect(host, victim, "minecraft:slowness", 60, 1);
            particles(host, actor.level, "minecraft:crit", above, Vec3::new(0.2, 0.2, 0.2), 0.1, 10);
            sound(host, actor.level, "minecraft:block.anvil.land", actor.pos, 0.8, 0.8);
        }
        Species::CrawlerDrone => {
            particles(host, actor.level, "minecraft:electric_spark", at, Vec3::new(0.2, 0.2, 0.2), 0.1, 8);
            sound(host, actor.level, "minecraft:block.grindstone.use", actor.pos, 0.9, 1.6);
        }
        _ => {}
    }
}

fn drain(host: &mut dyn ServerHost, player: PlayerRef, amount: i64) {
    let stored = item_suit::charge(host, player).energy;
    item_suit::consume(host, player, amount.min(stored));
}

fn density_cap(host: &mut dyn ServerHost, actor: &Actor) -> bool {
    let rank = |radius: f64| {
        entities_in(host, actor.level, around(actor.pos, radius, radius, radius))
            .into_iter()
            .filter(|other| other.id() < actor.entity.id() && species_of(host, *other) == Some(actor.species))
            .count()
    };
    if over_density(rank(8.0), rank(16.0)) {
        actor.entity.discard(host);
        return true;
    }
    false
}

fn area_strike(host: &mut dyn ServerHost, actor: &Actor, x: f64, y: f64, damage_type: &str, damage: f32) -> Vec<EntityRef> {
    let mut struck = Vec::new();
    for victim in living_in(host, actor.level, around(actor.pos, x, y, x), actor.entity) {
        if Species::from_id(&victim.kind) == Some(actor.species) || untouchable(host, victim.entity) {
            continue;
        }
        hurt(host, victim.entity, damage_type, damage, Some(actor.entity));
        struck.push(victim.entity);
    }
    struck
}

fn sentinel_emp(host: &mut dyn ServerHost, actor: &Actor, memory: &mut Memory) {
    memory.countdown("cooldown");
    if memory.int("warmup") > 0 {
        memory.countdown("warmup");
        actor.mob.stop(host);
        particles(host, actor.level, "minecraft:electric_spark", Vec3::new(actor.pos.x, actor.pos.y + 1.2, actor.pos.z), Vec3::new(0.2, 0.2, 0.2), 0.05, 4);
        if memory.int("warmup") == 0 {
            memory.set("cooldown", 260);
            particles(host, actor.level, "minecraft:electric_spark", actor.pos, Vec3::new(1.8, 0.5, 1.8), 0.2, 60);
            sound(host, actor.level, "minecraft:entity.warden.sonic_boom", actor.pos, 1.0, 1.8);
            for player in living_in(host, actor.level, around(actor.pos, 6.0, 3.0, 6.0), actor.entity) {
                if player.kind == "minecraft:player" && !untouchable(host, player.entity) && sees(host, actor, player.entity) {
                    hurt(host, player.entity, "minecraft:mob_attack", 2.0, Some(actor.entity));
                    effect(host, player.entity, "minecraft:slowness", 60, 1);
                    if let Some(handle) = player_of(host, player.entity) {
                        drain(host, handle, 1800);
                        tell(host, handle, "message.sandstorm.sentinel_emp_drain");
                    }
                }
            }
        }
        return;
    }
    if memory.int("cooldown") <= 0 && foe(host, actor).is_some_and(|foe| foe.pos.distance_to(actor.pos) <= 6.0 && sees(host, actor, foe.entity)) {
        memory.set("warmup", 30);
        sound(host, actor.level, "minecraft:block.beacon.power_select", actor.pos, 1.2, 0.5);
    }
}

fn discharge(host: &mut dyn ServerHost, actor: &Actor, memory: &mut Memory) {
    memory.countdown("cooldown");
    let target = foe(host, actor).filter(|foe| foe.pos.distance_to(actor.pos) <= 6.0 && sees(host, actor, foe.entity));
    if memory.int("warmup") > 0 {
        memory.countdown("warmup");
        actor.mob.stop(host);
        if memory.int("warmup") == 0 {
            memory.set("cooldown", 90);
            sound(host, actor.level, "minecraft:entity.lightning_bolt.thunder", actor.pos, 0.8, 1.8);
            particles(host, actor.level, "minecraft:electric_spark", actor.pos, Vec3::new(2.5, 1.0, 2.5), 0.2, 40);
            for victim in area_strike(host, actor, 5.0, 5.0, "minecraft:magic", 5.0) {
                effect(host, victim, "minecraft:nausea", 80, 0);
                effect(host, victim, "minecraft:slowness", 60, 1);
            }
        }
    } else if memory.int("cooldown") <= 0 && target.is_some() {
        memory.set("warmup", 20);
    }
}

fn overcharge(host: &mut dyn ServerHost, actor: &Actor, memory: &mut Memory) {
    let armed = memory.flag("armed");
    let reach = if armed { 5.0 } else { 3.5 };
    let close = foe(host, actor).filter(|foe| foe.pos.distance_to(actor.pos) <= reach);
    memory.set_flag("armed", close.is_some());
    let Some(target) = close else {
        memory.countdown("fuse");
        return;
    };
    actor.mob.stop(host);
    look(host, actor, target.pos);
    let fuse = memory.int("fuse") + 1;
    memory.set("fuse", fuse);
    particles(host, actor.level, "minecraft:electric_spark", actor.pos, Vec3::new(0.3, 0.8, 0.3), 0.1, 3);
    if fuse % 5 == 0 {
        sound(host, actor.level, "minecraft:entity.creeper.primed", actor.pos, 1.0, 1.0 + fuse as f32 / 30.0);
    }
    if fuse < 30 {
        return;
    }
    particles(host, actor.level, "minecraft:explosion_emitter", actor.pos, Vec3::ZERO, 0.0, 1);
    for player in living_in(host, actor.level, around(actor.pos, 6.0, 4.0, 6.0), actor.entity) {
        if player.kind == "minecraft:player" && !untouchable(host, player.entity) {
            effect(host, player.entity, "minecraft:slowness", 80, 1);
            if let Some(handle) = player_of(host, player.entity) {
                drain(host, handle, 6000);
                tell(host, handle, "message.sandstorm.automaton_emp_drain");
            }
        }
    }
    explode(host, actor.level, Some(actor.entity), actor.pos, 2.6, ExplosionInteraction::Mob);
    let count = 1 + (actor.entity.id() % 3) as i32;
    if let Some(stack) = item_stack(host, "sandstorm:scrap_metal", count) {
        let _ = actor.entity.spawn_at_location(host, stack, 0.5);
    }
    actor.entity.discard(host);
}

fn warden(host: &mut dyn ServerHost, actor: &Actor, memory: &mut Memory) {
    let Some(living) = host.living(actor.entity) else { return };
    let share = living.health(host).unwrap_or(500.0) / 500.0;
    let berserk = share <= 0.35;
    if memory.int("tick") % 10 == 0 {
        update_boss_bar(host, actor.entity, actor.level, actor.pos, "entity.sandstorm.warden_android", 500.0);
    }
    if !memory.has("sonic") {
        memory.set("sonic", 80);
        memory.set("stomp", 120);
        memory.set("emp", 160);
    }
    for _ in 0..if berserk { 2 } else { 1 } {
        memory.countdown("sonic");
        memory.countdown("stomp");
    }
    memory.countdown("emp");
    let Some(target) = foe(host, actor) else { return };
    let distance = target.pos.distance_to(actor.pos);
    let chest = Vec3::new(actor.pos.x, actor.pos.y + 2.4, actor.pos.z);
    if distance <= 8.0 && memory.int("stomp") <= 0 {
        memory.set("stomp", 140);
        sound(host, actor.level, "minecraft:entity.warden.roar", actor.pos, 2.5, 0.9);
        sound(host, actor.level, "minecraft:entity.warden.attack_impact", actor.pos, 2.5, 0.7);
        particles(host, actor.level, "minecraft:campfire_cosy_smoke", actor.pos, Vec3::new(2.0, 0.2, 2.0), 0.1, 30);
        for victim in area_strike(host, actor, 8.0, 3.0, "minecraft:mob_attack", 16.0) {
            victim.push(host, [0.0, 0.7, 0.0]);
            effect(host, victim, "minecraft:slowness", 80, 2);
            effect(host, victim, "minecraft:weakness", 80, 1);
        }
    } else if (6.0..=32.0).contains(&distance) && memory.int("sonic") <= 0 {
        memory.set("sonic", 90);
        sound(host, actor.level, "minecraft:entity.warden.sonic_boom", actor.pos, 3.0, 0.85);
        let direction = Vec3::new(target.pos.x - chest.x, target.pos.y + 1.0 - chest.y, target.pos.z - chest.z).normalize();
        for step in 1..=distance.min(32.0) as i32 {
            let point = Vec3::new(chest.x + direction.x * f64::from(step), chest.y + direction.y * f64::from(step), chest.z + direction.z * f64::from(step));
            particles(host, actor.level, "minecraft:sonic_boom", point, Vec3::ZERO, 0.0, 1);
        }
        hurt(host, target.entity, "minecraft:sonic_boom", 20.0, Some(actor.entity));
        target.entity.push(host, [direction.x * 1.5, 0.5, direction.z * 1.5]);
    }
    if memory.int("emp") <= 0 {
        memory.set("emp", 360);
        sound(host, actor.level, "minecraft:entity.lightning_bolt.thunder", actor.pos, 2.0, 1.2);
        particles(host, actor.level, "minecraft:electric_spark", chest, Vec3::new(3.0, 1.5, 3.0), 0.2, 40);
        for player in living_in(host, actor.level, around(actor.pos, 12.0, 12.0, 12.0), actor.entity) {
            if player.kind == "minecraft:player" && sees(host, actor, player.entity) {
                effect(host, player.entity, "minecraft:glowing", 60, 0);
                if let Some(handle) = player_of(host, player.entity) {
                    drain(host, handle, 5000);
                }
            }
        }
    }
}

fn scout(host: &mut dyn ServerHost, actor: &Actor, memory: &mut Memory) {
    if memory.int("recharge") > 0 {
        memory.countdown("recharge");
        actor.mob.stop(host);
        if memory.int("recharge") % 20 == 0 {
            sound(host, actor.level, "minecraft:block.sand.step", actor.pos, 0.8, 0.6);
        }
        if memory.int("recharge") == 0 {
            memory.set("shots", 0);
            sound(host, actor.level, "minecraft:block.dispenser.fail", actor.pos, 1.0, 1.6);
        }
        return;
    }
    memory.countdown("cooldown");
    let Some(target) = foe(host, actor) else { return };
    let distance = target.pos.distance_to(actor.pos);
    if distance > 10.0 {
        if memory.int("tick") % 10 == 0 {
            actor.mob.move_to(host, array(target.pos), 1.0);
        }
        return;
    }
    if !sees(host, actor, target.entity) {
        return;
    }
    actor.mob.stop(host);
    look(host, actor, target.pos);
    if memory.int("cooldown") > 0 {
        return;
    }
    memory.set("cooldown", 50 + memory.int("tick") % 26);
    let eye = Vec3::new(actor.pos.x, actor.pos.y + 1.7, actor.pos.z);
    let line = Vec3::new(target.pos.x, target.pos.y + 1.4, target.pos.z).subtract(eye);
    let steps = (line.length() * 2.5).max(4.0) as i32;
    for step in 0..=steps {
        let share = f64::from(step) / f64::from(steps);
        let point = Vec3::new(eye.x + line.x * share, eye.y + line.y * share, eye.z + line.z * share);
        particles(host, actor.level, "minecraft:crit", point, Vec3::ZERO, 0.0, 1);
    }
    sound(host, actor.level, "minecraft:block.sand.break", actor.pos, 1.2, 1.5);
    hurt(host, target.entity, "minecraft:mob_attack", 1.5, Some(actor.entity));
    let shots = memory.int("shots") + 1;
    memory.set("shots", shots);
    if shots >= 5 {
        memory.set("recharge", 100);
        sound(host, actor.level, "minecraft:block.respawn_anchor.deplete", actor.pos, 0.8, 1.4);
    }
}

fn fanghorn(host: &mut dyn ServerHost, actor: &Actor, memory: &mut Memory) {
    memory.countdown("cooldown");
    if actor.entity.is_vehicle(host) == Some(true) {
        return;
    }
    let Some(target) = foe(host, actor) else { return };
    let distance = target.pos.distance_to(actor.pos);
    if memory.int("cooldown") > 0 || !(3.0..=16.0).contains(&distance) || !sees(host, actor, target.entity) {
        return;
    }
    memory.set("cooldown", 60);
    let direction = target.pos.subtract(actor.pos).normalize();
    actor.entity.set_velocity(host, [direction.x * 1.2, 0.2, direction.z * 1.2]);
    particles(host, actor.level, "minecraft:electric_spark", Vec3::new(actor.pos.x, actor.pos.y + 1.2, actor.pos.z), Vec3::new(0.3, 0.3, 0.3), 0.1, 16);
    sound(host, actor.level, "minecraft:entity.lightning_bolt.thunder", actor.pos, 0.8, 2.0);
    hurt(host, target.entity, "minecraft:mob_attack", 7.0, Some(actor.entity));
}

fn frostclaw(host: &mut dyn ServerHost, actor: &Actor, memory: &mut Memory) {
    memory.countdown("cooldown");
    if memory.flag("overridden") && memory.int("tick") % 20 == 0 {
        let owner = memory.uuid("owner");
        for player in living_in(host, actor.level, around(actor.pos, 8.0, 8.0, 8.0), actor.entity) {
            if player.kind == "minecraft:player" && player_of(host, player.entity).map(|handle| handle.uuid()) == owner {
                effect(host, player.entity, "minecraft:fire_resistance", 60, 0);
            }
        }
        particles(host, actor.level, "minecraft:snowflake", Vec3::new(actor.pos.x, actor.pos.y + 1.5, actor.pos.z), Vec3::new(2.0, 0.5, 2.0), 0.02, 8);
    }
    let struck = actor.entity.hurt_time(host).unwrap_or(0);
    let fresh = i64::from(struck) > memory.int("pain");
    memory.set("pain", struck.into());
    if fresh && !memory.flag("burst") {
        let distant = host
            .living(actor.entity)
            .and_then(|living| living.last_attacker(host))
            .and_then(|attacker| position(host, attacker))
            .is_some_and(|at| at.distance_to(actor.pos) > 4.0);
        if distant && (memory.int("tick") + i64::from(actor.entity.id())) % 4 == 0 {
            memory.set_flag("burst", true);
            let sac = Vec3::new(actor.pos.x, actor.pos.y + 2.0, actor.pos.z);
            explode(host, actor.level, Some(actor.entity), sac, 3.5, ExplosionInteraction::None);
            particles(host, actor.level, "minecraft:snowflake", sac, Vec3::new(1.5, 1.5, 1.5), 0.25, 60);
            for victim in living_in(host, actor.level, around(actor.pos, 6.0, 6.0, 6.0), actor.entity) {
                effect(host, victim.entity, "minecraft:slowness", 200, 4);
            }
        }
    }
    let close = foe(host, actor).is_some_and(|foe| foe.pos.distance_to(actor.pos) < 4.0);
    if close && memory.int("cooldown") <= 0 {
        memory.set("cooldown", 120);
        particles(host, actor.level, "minecraft:snowflake", actor.pos, Vec3::new(2.0, 0.2, 2.0), 0.15, 40);
        sound(host, actor.level, "minecraft:entity.polar_bear.warning", actor.pos, 1.4, 0.7);
        let owner = memory.uuid("owner");
        for victim in living_in(host, actor.level, around(actor.pos, 4.0, 1.0, 4.0), actor.entity) {
            let allied = owner.is_some() && player_of(host, victim.entity).map(|handle| handle.uuid()) == owner;
            if allied || untouchable(host, victim.entity) {
                continue;
            }
            hurt(host, victim.entity, "minecraft:mob_attack", 14.0, Some(actor.entity));
            effect(host, victim.entity, "minecraft:slowness", 100, 2);
            victim.entity.push(host, [0.0, 0.45, 0.0]);
        }
    }
}

fn fly_to(host: &mut dyn ServerHost, actor: &Actor, to: Vec3, speed: f64) {
    let next = steer(velocity(host, actor.entity), actor.pos, to, speed * 0.05, 0.93);
    actor.entity.set_velocity(host, array(next));
    let yaw = yaw_towards(Vec3::ZERO, next);
    actor.entity.set_rotation(host, yaw, 0.0);
    let _ = actor.entity.set_body_yaw(host, yaw);
}

fn glinthawk(host: &mut dyn ServerHost, actor: &Actor, memory: &mut Memory) {
    actor.entity.set_no_gravity(host, true);
    memory.countdown("cooldown");
    if actor.entity.is_vehicle(host) == Some(true) {
        return;
    }
    if let Some(target) = foe(host, actor).filter(|_| memory.int("cooldown") <= 0) {
        fly_to(host, actor, Vec3::new(target.pos.x, target.pos.y + 1.2, target.pos.z), 1.4);
        if actor.pos.distance_to(target.pos) < 2.0 {
            let _ = actor.mob.do_hurt_target(host, target.entity);
            effect(host, target.entity, "minecraft:slowness", 60, 1);
            memory.set("cooldown", 80);
            actor.entity.push(host, [0.0, 0.45, 0.0]);
            particles(host, actor.level, "minecraft:crit", actor.pos, Vec3::new(0.3, 0.3, 0.3), 0.1, 10);
        }
        return;
    }
    let reached = memory.point("wander").is_none_or(|point| point.distance_to(actor.pos) < 2.0);
    if reached || memory.int("tick") % 120 == 0 {
        let seed = memory.int("tick") + i64::from(actor.entity.id()) * 31;
        let offset = Vec3::new((seed % 24 - 12) as f64, (seed % 7 - 3) as f64, (seed / 24 % 24 - 12) as f64);
        let home = memory.point("home").unwrap_or(actor.pos);
        memory.set_point("wander", Vec3::new(home.x + offset.x, home.y + 6.0 + offset.y, home.z + offset.z));
    }
    if let Some(point) = memory.point("wander") {
        fly_to(host, actor, point, 0.8);
    }
}

fn owner_position(host: &dyn ServerHost, memory: &Memory) -> Option<(EntityRef, Vec3)> {
    let player = host.player(memory.uuid("owner")?)?;
    Some((player.entity(), position(host, player.entity())?))
}

fn ground_below(host: &dyn ServerHost, actor: &Actor) -> Vec3 {
    let (x, z) = (actor.pos.x.floor() as i32, actor.pos.z.floor() as i32);
    let start = actor.pos.y.floor() as i32;
    (start - 64..=start)
        .rev()
        .find(|y| {
            let id = block_id(host, actor.level, [x, *y, z]);
            !id.is_empty() && !id.ends_with("air")
        })
        .map_or(actor.pos, |y| Vec3::new(actor.pos.x, f64::from(y) + 1.0, actor.pos.z))
}

fn vulture(host: &mut dyn ServerHost, actor: &Actor, memory: &mut Memory) {
    actor.entity.set_no_gravity(host, true);
    memory.countdown("cooldown");
    if !memory.flag("grounded") {
        memory.set_flag("grounded", true);
        memory.set_point("home", ground_below(host, actor));
    }
    let home = memory.point("home").unwrap_or(actor.pos);
    let angle = memory.int("tick") as f64 * 0.035;
    if memory.flag("overridden") {
        if memory.flag("sitting") {
            actor.entity.set_velocity(host, [0.0, -0.05, 0.0]);
            if memory.int("tick") % 15 == 0 {
                particles(host, actor.level, "minecraft:electric_spark", Vec3::new(actor.pos.x, actor.pos.y + 0.9, actor.pos.z), Vec3::new(0.2, 0.6, 0.2), 0.08, 6);
            }
            return;
        }
        let Some((owner, at)) = owner_position(host, memory) else { return };
        let threat = host
            .living(owner)
            .and_then(|living| living.last_attacker(host))
            .filter(|attacker| attacker.id() != actor.entity.id())
            .and_then(|attacker| Some((host.living(attacker)?, attacker, position(host, attacker)?)))
            .filter(|(living, _, point)| living.health(host).unwrap_or(0.0) > 0.0 && point.distance_to(at) < 24.0);
        if let Some((_, attacker, point)) = threat {
            fly_to(host, actor, Vec3::new(point.x, point.y + 1.4, point.z), 1.8);
            if actor.pos.distance_to(point) <= 2.5 && memory.int("cooldown") <= 0 {
                let _ = actor.mob.do_hurt_target(host, attacker);
                effect(host, attacker, "minecraft:slowness", 40, 0);
                memory.set("cooldown", 18);
                actor.entity.set_velocity(host, [0.0, 0.45, 0.0]);
                sound(host, actor.level, "sandstorm:entity.scavenger_vulture.screech", actor.pos, 1.2, 1.2);
            }
        } else if actor.pos.distance_to(at) > 48.0 {
            actor.entity.teleport_to(host, [at.x, at.y + 10.0, at.z], None);
        } else if actor.pos.distance_to(at) > 12.0 {
            fly_to(host, actor, Vec3::new(at.x, at.y + 10.0, at.z), 1.4);
        } else {
            fly_to(host, actor, orbit_point(at, angle, 9.0, 10.0), 1.0);
        }
        return;
    }
    let struck = actor.entity.hurt_time(host).unwrap_or(0) > 0;
    let mut state = memory.int("state");
    if struck && state != 3 {
        state = 3;
        memory.set("timer", 0);
        sound(host, actor.level, "sandstorm:entity.scavenger_vulture.flee", actor.pos, 1.0, 1.1);
    }
    let timer = memory.int("timer") + 1;
    memory.set("timer", timer);
    match state {
        1 => {
            fly_to(host, actor, Vec3::new(home.x, home.y + 0.2, home.z), 1.6);
            if actor.pos.distance_to(home) < 2.5 {
                state = 2;
                memory.set("timer", 0);
            }
        }
        2 => {
            actor.entity.set_velocity(host, [0.0, -0.05, 0.0]);
            if timer % 5 == 0 {
                particles(host, actor.level, "minecraft:electric_spark", home, Vec3::new(0.3, 0.2, 0.3), 0.05, 6);
            }
            if timer % 30 == 0 {
                sound(host, actor.level, "sandstorm:entity.scavenger_vulture.tear", actor.pos, 0.9, 1.1);
            }
            if timer >= 900 {
                state = 3;
                memory.set("timer", 0);
            }
        }
        3 => {
            let motion = velocity(host, actor.entity);
            actor.entity.set_velocity(host, [motion.x * 1.02, (motion.y + 0.035).min(0.65), motion.z * 1.02]);
            if timer > 160 || actor.pos.y > 300.0 {
                actor.entity.discard(host);
            }
        }
        _ => {
            fly_to(host, actor, orbit_point(home, angle, 28.0, 36.0), 1.0);
            if timer % 160 == 0 {
                sound(host, actor.level, "sandstorm:entity.scavenger_vulture.screech", actor.pos, 1.2, 1.0);
            }
            if timer >= 1800 {
                state = 1;
                memory.set("timer", 0);
            }
        }
    }
    memory.set("state", state);
}

pub fn tick(host: &mut dyn ServerHost, actor: &Actor, memory: &mut Memory) {
    if let Some(victim) = melee_hit(host, actor, memory) {
        melee_effects(host, actor, victim);
        crate::ent2_companions::melee(host, actor, memory, victim);
    }
    let sentinel = matches!(actor.species, Species::ScrapSentinel | Species::DefectiveSentinel);
    if sentinel && memory.int("tick") % 60 == 59 && density_cap(host, actor) {
        return;
    }
    match actor.species {
        Species::ScrapSentinel => {
            if memory.flag("dormant") {
                if actor.entity.hurt_time(host).unwrap_or(0) > 0 {
                    memory.set_flag("dormant", false);
                    actor.mob.set_no_ai(host, false);
                    particles(host, actor.level, "minecraft:electric_spark", actor.pos, Vec3::new(0.5, 0.5, 0.5), 0.15, 30);
                    sound(host, actor.level, "minecraft:entity.iron_golem.repair", actor.pos, 1.0, 0.5);
                    sound(host, actor.level, "minecraft:block.beacon.activate", actor.pos, 0.9, 1.6);
                }
                return;
            }
            sentinel_emp(host, actor, memory);
        }
        Species::DefectiveSentinel => {
            if (memory.int("tick") + i64::from(actor.entity.id())) % 60 == 0 {
                sound(host, actor.level, "minecraft:block.redstone_torch.burnout", actor.pos, 0.6, 1.5);
                particles(host, actor.level, "minecraft:electric_spark", actor.pos, Vec3::new(0.4, 0.6, 0.4), 0.05, 6);
            }
            discharge(host, actor, memory);
        }
        Species::DerelictAutomaton => overcharge(host, actor, memory),
        Species::WardenAndroid => warden(host, actor, memory),
        Species::ScoutDrone => scout(host, actor, memory),
        Species::CrawlerDrone => {
            if actor.entity.horizontal_collision(host) == Some(true) {
                let motion = velocity(host, actor.entity);
                actor.entity.set_velocity(host, [motion.x, 0.2, motion.z]);
            }
        }
        Species::Fanghorn => fanghorn(host, actor, memory),
        Species::Frostclaw => frostclaw(host, actor, memory),
        Species::Glinthawk => glinthawk(host, actor, memory),
        Species::Vulture => vulture(host, actor, memory),
        _ => {}
    }
}
