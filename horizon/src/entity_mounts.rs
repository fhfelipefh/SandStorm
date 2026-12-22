use crate::entity_hostiles::Actor;
use crate::entity_rules::*;
use crate::entity_world::*;
use crate::event_seismic::record_vibration;
use crate::vec3::Vec3;
use mod_api::{EntityRef, PlayerRef, ServerHost};

const EXCAVATOR_BATTERY: i64 = 50_000;
const UNBREAKABLE: [&str; 9] = [
    "minecraft:bedrock",
    "minecraft:obsidian",
    "minecraft:crying_obsidian",
    "minecraft:barrier",
    "minecraft:reinforced_deepslate",
    "minecraft:ancient_debris",
    "minecraft:netherite_block",
    "minecraft:ender_chest",
    "minecraft:respawn_anchor",
];

struct Rider {
    player: PlayerRef,
    entity: EntityRef,
    flags: i32,
    yaw: f32,
    pitch: f32,
    jumping: bool,
}

fn rider(host: &dyn ServerHost, mount: EntityRef) -> Option<Rider> {
    let entity = mount.passengers(host)?.into_iter().next()?;
    let player = player_of(host, entity)?;
    let flags = input(player.uuid());
    let rotation = entity.rotation(host)?;
    let jumping = flags & INPUT_JUMP != 0 || host.living(entity).and_then(|living| living.is_jumping(host)) == Some(true);
    Some(Rider { player, entity, flags, yaw: rotation[0], pitch: rotation[1], jumping })
}

fn align(host: &mut dyn ServerHost, mount: EntityRef, yaw: f32) {
    mount.set_rotation(host, yaw, 0.0);
    mount.set_head_yaw(host, yaw);
    let _ = mount.set_body_yaw(host, yaw);
}

fn drive(host: &mut dyn ServerHost, actor: &Actor, rider: &Rider, speed: f64, back: f64, strafe: f64, jump: Option<f64>) -> bool {
    let (forward, side) = input_axes(rider.flags, back, strafe);
    actor.mob.stop(host);
    align(host, actor.entity, rider.yaw);
    let motion = velocity(host, actor.entity);
    let grounded = actor.entity.on_ground(host) == Some(true);
    let (vx, vz) = ground_velocity(rider.yaw, forward, side, speed);
    let mut vy = motion.y;
    if let Some(power) = jump.filter(|_| rider.jumping && grounded) {
        vy = power;
    }
    let moving = forward != 0.0 || side != 0.0;
    if moving || vy != motion.y {
        actor.entity.set_velocity(host, [vx, vy, vz]);
    }
    moving
}

fn on_sand(host: &dyn ServerHost, actor: &Actor) -> bool {
    let below = [actor.pos.x.floor() as i32, (actor.pos.y - 0.2).floor() as i32, actor.pos.z.floor() as i32];
    let id = block_id(host, actor.level, below);
    id == "minecraft:sand" || id == "minecraft:red_sand" || id == "minecraft:suspicious_sand"
}

fn sonic_turret(host: &mut dyn ServerHost, actor: &Actor, memory: &mut Memory) {
    if !memory.flag("turret") || memory.countdown("turret_cooldown") > 0 {
        return;
    }
    memory.set("turret_cooldown", 40);
    let target = living_in(host, actor.level, around(actor.pos, 12.0, 12.0, 12.0), actor.entity)
        .into_iter()
        .filter(|candidate| host.entity_type_is_enemy(&candidate.kind))
        .filter(|candidate| !matches!(species_of(host, candidate.entity), Some(species) if !species.brawl().hunts_players && !matches!(species, Species::Sandworm | Species::ApexSandworm)))
        .min_by(|a, b| a.pos.distance_to(actor.pos).total_cmp(&b.pos.distance_to(actor.pos)));
    let Some(target) = target else { return };
    let start = Vec3::new(actor.pos.x, actor.pos.y + 1.4, actor.pos.z);
    let end = Vec3::new(target.pos.x, target.pos.y + 0.8, target.pos.z);
    let line = end.subtract(start);
    sound(host, actor.level, "minecraft:entity.warden.sonic_boom", actor.pos, 0.85, 1.75);
    for step in 1..=10 {
        let share = f64::from(step) * 0.1;
        let point = Vec3::new(start.x + line.x * share, start.y + line.y * share, start.z + line.z * share);
        particles(host, actor.level, "minecraft:sonic_boom", point, Vec3::ZERO, 0.0, 1);
    }
    hurt(host, target.entity, "minecraft:sonic_boom", 8.0, Some(actor.entity));
    let direction = line.normalize();
    target.entity.push(host, [-direction.x * 0.8, 0.25, -direction.z * 0.8]);
}

fn steed(host: &mut dyn ServerHost, actor: &Actor, memory: &mut Memory) {
    if memory.flag("deactivated") {
        actor.mob.stop(host);
        return;
    }
    sonic_turret(host, actor, memory);
    let Some(rider) = rider(host, actor.entity) else {
        follow_owner(host, actor, memory, 10.0, 1.15);
        return;
    };
    let overdrive = memory.flag("overdrive");
    let jump = if overdrive { 0.78 } else { 0.62 };
    let grounded = actor.entity.on_ground(host) == Some(true);
    let leaping = rider.jumping && grounded;
    let speed = steed_speed(overdrive, on_sand(host, actor));
    drive(host, actor, &rider, speed, 0.35, 0.5, Some(jump));
    if leaping {
        sound(host, actor.level, "minecraft:entity.iron_golem.attack", actor.pos, 0.9, 1.4);
        particles(host, actor.level, "minecraft:electric_spark", actor.pos, Vec3::new(0.25, 0.15, 0.25), 0.05, 10);
    }
}

pub fn follow_owner(host: &mut dyn ServerHost, actor: &Actor, memory: &Memory, distance: f64, speed: f64) {
    if memory.flag("sitting") {
        actor.mob.stop(host);
        return;
    }
    if memory.int("tick") % 10 != 0 || actor.mob.target(host).is_some() {
        return;
    }
    let Some(player) = memory.uuid("owner").and_then(|uuid| host.player(uuid)) else { return };
    let Some(at) = position(host, player.entity()) else { return };
    let gap = at.distance_to(actor.pos);
    if gap > 24.0 {
        actor.entity.teleport_to(host, array(at), None);
    } else if gap > distance {
        actor.mob.move_to(host, array(at), speed);
    } else if gap < 3.0 {
        actor.mob.stop(host);
    }
}

fn tremor(actor: &Actor, amount: f64, memory: &Memory) {
    if memory.int("tick") % 20 == 0 {
        record_vibration((actor.pos.x.floor() as i32) >> 4, (actor.pos.z.floor() as i32) >> 4, amount);
    }
}

fn megazord(host: &mut dyn ServerHost, actor: &Actor, memory: &mut Memory) {
    let overdrive = memory.flag("overdrive");
    if !memory.has("energy") {
        memory.set("energy", megazord_capacity(overdrive));
    }
    memory.countdown("shockwave_cooldown");
    let Some(rider) = rider(host, actor.entity) else {
        actor.mob.stop(host);
        actor.entity.set_no_gravity(host, false);
        return;
    };
    let water = actor.entity.is_in_water(host) == Some(true);
    let grounded = actor.entity.on_ground(host) == Some(true);
    let mut energy = memory.int("energy");
    let thrusting = (water && memory.flag("submersible")) || (!water && memory.flag("flight") && energy >= 6 && (!grounded || rider.jumping));
    actor.entity.set_no_gravity(host, thrusting);
    if water && memory.flag("submersible") && memory.int("tick") % 10 == 0 {
        effect(host, rider.entity, "minecraft:water_breathing", 40, 0);
        effect(host, rider.entity, "minecraft:conduit_power", 40, 0);
    }
    if thrusting {
        let speed = match (water, overdrive) {
            (true, true) => 0.38,
            (true, false) => 0.28,
            (false, true) => 0.42,
            (false, false) => 0.32,
        };
        let (forward, strafe) = input_axes(rider.flags, 1.0, 1.0);
        let drag = if water { 0.85 } else { 0.88 };
        let mut next = thrust_velocity(velocity(host, actor.entity), look_vector(rider.yaw, rider.pitch), forward, strafe, speed, drag);
        if rider.jumping {
            next.y = next.y.max(speed);
        }
        align(host, actor.entity, rider.yaw);
        actor.entity.set_velocity(host, array(next));
        if forward != 0.0 || strafe != 0.0 {
            energy -= if water { 4 } else { 6 };
        }
    } else {
        let airborne = memory.flag("flight") && !grounded;
        let jumping = rider.jumping && grounded && energy >= 20;
        let jump = (energy >= 20).then_some(if overdrive { 1.25 } else { 1.05 });
        if drive(host, actor, &rider, megazord_speed(overdrive, airborne) * 0.55, 0.35, 0.6, jump) {
            energy -= 2;
            tremor(actor, if overdrive { 8.5 } else { 6.0 }, memory);
            if grounded && memory.int("tick") % 14 == 0 {
                sound(host, actor.level, "sandstorm:entity.megazord.step", actor.pos, 1.0, 0.85);
            }
        }
        if jumping {
            energy -= 20;
        }
    }
    let cost = if overdrive { 1500 } else { 2000 };
    if rider.flags & INPUT_SPRINT != 0 && memory.int("shockwave_cooldown") <= 0 && energy >= cost {
        energy -= cost;
        memory.set("shockwave_cooldown", 60);
        shockwave(host, actor, overdrive);
    }
    memory.set("energy", energy.max(0));
}

fn shockwave(host: &mut dyn ServerHost, actor: &Actor, overdrive: bool) {
    let radius = if overdrive { 24.0 } else { 16.0 };
    let damage = if overdrive { 45.0 } else { 25.0 };
    let strength = if overdrive { 2.5 } else { 1.8 };
    for target in living_in(host, actor.level, around(actor.pos, radius, radius, radius), actor.entity) {
        if target.kind == "minecraft:player" || !host.entity_type_is_enemy(&target.kind) {
            continue;
        }
        hurt(host, target.entity, "minecraft:sonic_boom", damage, Some(actor.entity));
        let push = target.pos.subtract(actor.pos).normalize().scale(strength);
        target.entity.set_velocity(host, [push.x, 0.6, push.z]);
    }
    particles(host, actor.level, "minecraft:sonic_boom", Vec3::new(actor.pos.x, actor.pos.y + 2.0, actor.pos.z), Vec3::new(3.0, 1.0, 3.0), 0.0, 12);
    sound(host, actor.level, "sandstorm:entity.megazord.shockwave", actor.pos, 1.5, if overdrive { 1.25 } else { 1.0 });
}

fn excavate(host: &mut dyn ServerHost, actor: &Actor, yaw: f32, energy: &mut i64) {
    let look = look_vector(yaw, 0.0);
    let base = [(actor.pos.x + look.x * 2.0).floor() as i32, (actor.pos.y + 0.5).floor() as i32, (actor.pos.z + look.z * 2.0).floor() as i32];
    for dy in 0..=1 {
        if *energy < 10 {
            return;
        }
        let target = [base[0], base[1] + dy, base[2]];
        let id = block_id(host, actor.level, target);
        let holds_data = actor.level.block_entities(host, target, target).is_none_or(|found| !found.is_empty());
        if holds_data || id.is_empty() || id.ends_with("air") || id == "minecraft:water" || id == "minecraft:lava" || UNBREAKABLE.contains(&id.as_str()) {
            continue;
        }
        if actor.level.destroy_block(host, target, true, None, false).is_ok() {
            *energy -= 10;
            sound(host, actor.level, "sandstorm:entity.excavator.engine", actor.pos, 0.6, 1.3);
        }
    }
}

fn excavator(host: &mut dyn ServerHost, actor: &Actor, memory: &mut Memory) {
    if !memory.has("energy") {
        memory.set("energy", EXCAVATOR_BATTERY);
    }
    let Some(rider) = rider(host, actor.entity) else {
        actor.mob.stop(host);
        return;
    };
    let mut energy = memory.int("energy");
    let speed = if energy >= 1 { 0.28 } else { 0.07 };
    if drive(host, actor, &rider, speed, 0.45, 0.65, None) {
        energy = (energy - 1).max(0);
        tremor(actor, 4.5, memory);
        if memory.int("tick") % 4 == 0 {
            excavate(host, actor, rider.yaw, &mut energy);
        }
    }
    memory.set("energy", energy);
}

fn glider(host: &mut dyn ServerHost, actor: &Actor) {
    let Some(rider) = rider(host, actor.entity) else { return };
    let (forward, strafe) = input_axes(rider.flags, 1.0, 1.0);
    let look = look_vector(rider.yaw, rider.pitch);
    let side = look_vector(rider.yaw - 90.0, 0.0);
    let motion = velocity(host, actor.entity);
    let vy = if rider.jumping {
        0.35
    } else if forward > 0.0 {
        look.y * 0.35
    } else {
        motion.y * 0.8
    };
    align(host, actor.entity, rider.yaw);
    actor.entity.set_no_gravity(host, true);
    actor.entity.set_velocity(host, [(look.x * forward + side.x * strafe) * 0.45, vy, (look.z * forward + side.z * strafe) * 0.45]);
    actor.entity.reset_fall_distance(host);
    rider.entity.reset_fall_distance(host);
}

fn charger(host: &mut dyn ServerHost, actor: &Actor) {
    let Some(rider) = rider(host, actor.entity) else { return };
    drive(host, actor, &rider, 0.29 * 1.25, 0.35, 0.5, Some(0.6));
    let motion = velocity(host, actor.entity);
    if motion.x * motion.x + motion.z * motion.z <= 0.05 {
        return;
    }
    for victim in living_in(host, actor.level, around(actor.pos, 1.6, 1.5, 1.6), actor.entity) {
        if victim.entity.id() != rider.entity.id() {
            hurt(host, victim.entity, "minecraft:mob_attack", 8.0, Some(actor.entity));
            victim.entity.push(host, [motion.x * 1.5, 0.2, motion.z * 1.5]);
        }
    }
}

fn swimmer(host: &mut dyn ServerHost, actor: &Actor, memory: &mut Memory) {
    let Some(rider) = rider(host, actor.entity) else {
        follow_owner(host, actor, memory, 10.0, 1.1);
        return;
    };
    let speed = if actor.entity.is_in_water(host) == Some(true) { 0.55 } else { 0.30 };
    drive(host, actor, &rider, speed, 0.35, 0.5, Some(0.55));
    let _ = rider.player;
}

fn grazer(host: &mut dyn ServerHost, actor: &Actor) {
    let Some(rider) = rider(host, actor.entity) else { return };
    let pace = if on_sand(host, actor) { 1.35 } else { 1.15 };
    drive(host, actor, &rider, 0.28 * pace, 0.35, 0.5, Some(0.55));
}

fn sandboard(host: &mut dyn ServerHost, actor: &Actor) {
    let Some(rider) = rider(host, actor.entity) else { return };
    let sand = on_sand(host, actor);
    drive(host, actor, &rider, if sand { 0.55 } else { 0.12 }, 0.3, 0.4, Some(0.42));
}

pub fn tick(host: &mut dyn ServerHost, actor: &Actor, memory: &mut Memory) {
    match actor.species {
        Species::CyberSteed => steed(host, actor, memory),
        Species::Megazord => megazord(host, actor, memory),
        Species::Excavator => excavator(host, actor, memory),
        Species::Glinthawk => glider(host, actor),
        Species::Fanghorn => charger(host, actor),
        Species::Waterwing => swimmer(host, actor, memory),
        Species::Sandboard => sandboard(host, actor),
        Species::Grazer => grazer(host, actor),
        _ => {}
    }
}
