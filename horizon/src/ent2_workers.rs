use crate::ent2_common::*;
use crate::entity_hostiles::Actor;
use crate::entity_rules::Species;
use crate::entity_world::*;
use crate::item_fx as fx;
use crate::sys_util as util;
use crate::vec3::Vec3;
use mod_api::{
    Capability, Compound, EntityRef, Hand, HostTransaction, ItemResource, ItemStack, ITEMS, LevelRef, PlayerRef, ResourceHandler,
    ServerHost, Tag, Text,
};
use std::collections::{HashMap, HashSet};
use std::sync::{LazyLock, Mutex, PoisonError};

pub const BAG_SLOTS: usize = 18;
pub const MAX_ENERGY: i64 = 50_000;
pub const ROUTINES: [&str; 5] = ["autonomous_work", "follow_operator", "patrol_perimeter", "return_to_dock", "standby"];
const DOCK: &str = "sandstorm:cyborg_docking_station";
const DRONE_CAPACITY: i64 = 10_000;
const SCAN_LIMIT: i64 = 4096;
const UPGRADES: [(&str, i64); 5] = [
    ("sandstorm:acid_chitin_plating", 1),
    ("sandstorm:cryo_trehalose_cell", 2),
    ("sandstorm:long_range_lidar_lens", 4),
    ("sandstorm:piezo_hover_thruster", 8),
    ("sandstorm:subdermal_tremor_sensor", 16),
];

type Handler = Capability<dyn ResourceHandler<ItemResource>>;

static RESERVED: LazyLock<Mutex<HashMap<[i32; 3], u32>>> = LazyLock::new(Mutex::default);
static PLATED: LazyLock<Mutex<HashSet<u32>>> = LazyLock::new(Mutex::default);

pub fn reset() {
    RESERVED.lock().unwrap_or_else(PoisonError::into_inner).clear();
    PLATED.lock().unwrap_or_else(PoisonError::into_inner).clear();
}

pub fn is_cyborg(species: Species) -> bool {
    matches!(species, Species::CyborgExcavator | Species::CyborgBuilder | Species::CyborgHarvester)
}

pub fn upgrade_bit(item: &str) -> Option<i64> {
    UPGRADES.iter().find(|(id, _)| *id == item).map(|(_, bit)| *bit)
}

pub fn max_energy(upgrades: i64) -> i64 {
    if upgrades & 2 != 0 { MAX_ENERGY * 3 } else { MAX_ENERGY }
}

pub fn plated(id: u32) -> bool {
    PLATED.lock().unwrap_or_else(PoisonError::into_inner).contains(&id)
}

pub fn crop_max_age(id: &str) -> Option<i32> {
    match id {
        "minecraft:wheat" | "minecraft:carrots" | "minecraft:potatoes" | "sandstorm:xeno_wheat_crop" => Some(7),
        "minecraft:beetroots" | "minecraft:nether_wart" => Some(3),
        _ => None,
    }
}

pub fn zone_cells(a: [i32; 3], b: [i32; 3], top_down: bool) -> Vec<[i32; 3]> {
    let low: [i32; 3] = std::array::from_fn(|axis| a[axis].min(b[axis]));
    let high: [i32; 3] = std::array::from_fn(|axis| a[axis].max(b[axis]));
    let mut layers: Vec<i32> = (low[1]..=high[1]).collect();
    if top_down {
        layers.reverse();
    }
    layers
        .into_iter()
        .flat_map(|y| (low[0]..=high[0]).flat_map(move |x| (low[2]..=high[2]).map(move |z| [x, y, z])))
        .take(SCAN_LIMIT as usize)
        .collect()
}

pub fn zone(memory: &Memory) -> Option<([i32; 3], [i32; 3])> {
    if !memory.has("zone_a_x") || !memory.has("zone_b_x") {
        return None;
    }
    let corner = |name: &str| ["x", "y", "z"].map(|axis| memory.int(&format!("{name}_{axis}")) as i32);
    Some((corner("zone_a"), corner("zone_b")))
}

fn bag(host: &dyn ServerHost, memory: &Memory) -> Vec<ItemStack> {
    util::compounds(&memory.values, "bag").filter_map(|tag| ItemStack::from_nbt(host, tag)).collect()
}

fn keep_bag(host: &dyn ServerHost, memory: &mut Memory, stacks: &[ItemStack]) {
    let entries: Vec<Compound> = stacks.iter().filter_map(|stack| stack.to_nbt(host)).collect();
    memory.values.insert("bag".into(), Tag::List(entries.into_iter().map(Tag::Compound).collect()));
}

fn stow(host: &dyn ServerHost, bag: &mut Vec<ItemStack>, stack: ItemStack) -> u32 {
    let limit = host.max_stack_size(stack.item()).unwrap_or(64);
    let mut left = stack.count();
    for slot in bag.iter_mut() {
        if left > 0 && slot.is_stackable_with(&stack) {
            let added = limit.saturating_sub(slot.count()).min(left);
            if added > 0 && slot.grow(added).is_ok() {
                left -= added;
            }
        }
    }
    let mut rest = stack;
    if left > 0 && bag.len() < BAG_SLOTS && rest.set_count(left).is_ok() {
        bag.push(rest);
        left = 0;
    }
    left
}

fn collect(host: &mut dyn ServerHost, actor: &Actor, memory: &mut Memory, centre_at: Vec3, reach: f64) {
    let drops = actor.level.item_entities(host).unwrap_or_default();
    let mut held = bag(host, memory);
    for (entity, stack) in drops {
        if position(host, entity).is_none_or(|at| at.distance_to(centre_at) > reach) {
            continue;
        }
        let count = stack.count();
        let left = stow(host, &mut held, stack.clone());
        if left == 0 {
            entity.discard(host);
        } else if left < count {
            let mut rest = stack;
            if rest.set_count(left).is_ok()
                && let Some(item) = host.item_entity(entity)
            {
                let _ = item.set_stack(host, rest);
            }
        }
    }
    keep_bag(host, memory, &held);
}

fn container_at(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3]) -> Option<Handler> {
    if level.has_item_capability(host, pos, None) != Some(true) {
        return None;
    }
    level.capability(host, &ITEMS, pos, None)
}

fn unload_into(host: &mut dyn ServerHost, level: LevelRef, dock: [i32; 3], memory: &mut Memory) {
    let neighbors = crate::sys_storage::neighbors(dock);
    let mut held = bag(host, memory);
    let Some(target) = neighbors.into_iter().find_map(|pos| container_at(host, level, pos)) else { return };
    held.retain_mut(|stack| {
        let resource = ItemResource::of(stack);
        let count = stack.count();
        let moved = host.transaction(|host, tx| {
            let mut moved = 0;
            for slot in 0..target.size(host) {
                if moved == count {
                    break;
                }
                moved += target.insert(host, tx, slot, &resource, count - moved);
            }
            Ok::<u32, ()>(moved)
        });
        let left = count - moved.unwrap_or(0).min(count);
        left > 0 && stack.set_count(left).is_ok()
    });
    keep_bag(host, memory, &held);
}

fn find_dock(host: &dyn ServerHost, actor: &Actor, radius: i32) -> Option<[i32; 3]> {
    let base = cell(actor.pos);
    let mut found: Option<([i32; 3], i32)> = None;
    for x in -radius..=radius {
        for y in -3..=3 {
            for z in -radius..=radius {
                let distance = x * x + y * y + z * z;
                if found.is_some_and(|(_, best)| best <= distance) {
                    continue;
                }
                let pos = [base[0] + x, base[1] + y, base[2] + z];
                if block_id(host, actor.level, pos) == DOCK {
                    found = Some((pos, distance));
                }
            }
        }
    }
    found.map(|(pos, _)| pos)
}

fn return_to_dock(host: &mut dyn ServerHost, actor: &Actor, memory: &mut Memory) {
    if memory.int("tick") % 20 == 0 {
        match find_dock(host, actor, 16) {
            Some(dock) => memory.set_point("dock", centre(dock)),
            None => memory.clear_point("dock"),
        }
    }
    let Some(dock) = memory.point("dock") else {
        actor.mob.stop(host);
        return;
    };
    if actor.pos.distance_to(dock) > 1.8 {
        if memory.int("tick") % 10 == 0 {
            actor.mob.move_to(host, array(dock), 1.15);
        }
        return;
    }
    actor.mob.stop(host);
    let energy = (memory.int("energy") + 500).min(max_energy(memory.int("upgrades")));
    memory.set("energy", energy);
    if let Some(living) = host.living(actor.entity) {
        living.heal(host, 1.0);
    }
    if memory.int("tick") % 20 == 0 {
        unload_into(host, actor.level, cell(dock), memory);
        particles(host, actor.level, "minecraft:electric_spark", dock, Vec3::new(0.2, 0.1, 0.2), 0.05, 3);
    }
}

fn reserve(pos: [i32; 3], id: u32) -> bool {
    *RESERVED.lock().unwrap_or_else(PoisonError::into_inner).entry(pos).or_insert(id) == id
}

pub fn release(id: u32) {
    RESERVED.lock().unwrap_or_else(PoisonError::into_inner).retain(|_, holder| *holder != id);
}

fn mineable(host: &dyn ServerHost, level: LevelRef, pos: [i32; 3]) -> bool {
    let id = block_id(host, level, pos);
    !id.is_empty()
        && !id.ends_with("air")
        && !matches!(id.as_str(), "minecraft:water" | "minecraft:lava" | "minecraft:bedrock" | "minecraft:barrier" | "minecraft:reinforced_deepslate" | "minecraft:end_portal_frame" | DOCK)
}

fn mature(host: &dyn ServerHost, level: LevelRef, pos: [i32; 3]) -> bool {
    let id = block_id(host, level, pos);
    crop_max_age(&id).is_some_and(|age| level.block_property(host, pos, "age").and_then(|value| value.parse::<i32>().ok()) == Some(age))
}

fn open_spot(host: &dyn ServerHost, level: LevelRef, pos: [i32; 3]) -> bool {
    let air = |pos| {
        let id = block_id(host, level, pos);
        id.is_empty() || id.ends_with("air")
    };
    air(pos) && !air([pos[0], pos[1] - 1, pos[2]])
}

fn around_cells(base: [i32; 3], layers: &[i32]) -> Vec<[i32; 3]> {
    layers
        .iter()
        .flat_map(|dy| (-8..=8).flat_map(move |dx| (-8..=8).map(move |dz| [base[0] + dx, base[1] + dy, base[2] + dz])))
        .collect()
}

fn next_job(host: &dyn ServerHost, actor: &Actor, memory: &Memory) -> Option<[i32; 3]> {
    let base = cell(actor.pos);
    let cells = match (actor.species, zone(memory)) {
        (Species::CyborgExcavator, Some((a, b))) => zone_cells(a, b, true),
        (_, Some((a, b))) => zone_cells(a, b, false),
        (Species::CyborgExcavator, None) => around_cells(base, &[2, 1, 0, -1, -2, -3]),
        (Species::CyborgHarvester, None) => around_cells(base, &[-1, 0, 1, 2]),
        _ => return None,
    };
    let fits = |pos: [i32; 3]| match actor.species {
        Species::CyborgExcavator => mineable(host, actor.level, pos),
        Species::CyborgHarvester => mature(host, actor.level, pos),
        _ => open_spot(host, actor.level, pos),
    };
    cells.into_iter().find(|pos| fits(*pos) && reserve(*pos, actor.entity.id()))
}

fn material(host: &dyn ServerHost, stack: &ItemStack) -> Option<String> {
    host.item_block(stack.item()).map(|block| block.id(host))
}

fn restock(host: &mut dyn ServerHost, actor: &Actor, memory: &mut Memory) {
    let base = cell(actor.pos);
    let mut held = bag(host, memory);
    for dx in -8..=8 {
        for dy in -2..=2 {
            for dz in -8..=8 {
                let Some(source) = container_at(host, actor.level, [base[0] + dx, base[1] + dy, base[2] + dz]) else { continue };
                for slot in 0..source.size(host) {
                    let amount = source.amount(host, slot).min(16);
                    let Some(resource) = source.resource(host, slot) else { continue };
                    if amount == 0 || host.item_block(resource.item()).is_none() {
                        continue;
                    }
                    let taken = host.transaction(|host, tx| Ok::<u32, ()>(source.extract(host, tx, slot, &resource, amount))).unwrap_or(0);
                    if let Some(stack) = resource.to_stack(taken) {
                        let _ = stow(host, &mut held, stack);
                        keep_bag(host, memory, &held);
                        return;
                    }
                }
            }
        }
    }
}

fn perform(host: &mut dyn ServerHost, actor: &Actor, memory: &mut Memory, job: [i32; 3]) {
    match actor.species {
        Species::CyborgExcavator => {
            let _ = actor.level.destroy_block(host, job, true, None, false);
            collect(host, actor, memory, centre(job), 2.5);
            memory.set("energy", (memory.int("energy") - 25).max(0));
        }
        Species::CyborgHarvester => {
            let id = block_id(host, actor.level, job);
            let _ = actor.level.destroy_block(host, job, true, None, false);
            if let Some(state) = host.block_state_id(&format!("{id}[age=0]")) {
                fx::set_block(host, actor.level, job, state);
            }
            memory.set("energy", (memory.int("energy") - 15).max(0));
        }
        _ => {
            let mut held = bag(host, memory);
            let Some(index) = held.iter().position(|stack| material(host, stack).is_some()) else { return };
            let Some(state) = material(host, &held[index]).and_then(|id| host.block_state_id(&id)) else { return };
            if !fx::set_block(host, actor.level, job, state) {
                return;
            }
            match held[index].clone().shrink(1) {
                Some(rest) => held[index] = rest,
                None => {
                    held.remove(index);
                }
            }
            keep_bag(host, memory, &held);
            memory.set("energy", (memory.int("energy") - 20).max(0));
            sound(host, actor.level, "minecraft:block.stone.place", centre(job), 1.0, 1.0);
            particles(host, actor.level, "minecraft:electric_spark", centre(job), Vec3::new(0.3, 0.3, 0.3), 0.05, 8);
        }
    }
}

fn work(host: &mut dyn ServerHost, actor: &Actor, memory: &mut Memory) {
    let tick = memory.int("tick");
    if actor.species == Species::CyborgHarvester {
        if bag(host, memory).len() >= BAG_SLOTS {
            return_to_dock(host, actor, memory);
            return;
        }
        if tick % 20 == 0 {
            collect(host, actor, memory, actor.pos, 2.0);
        }
    }
    if actor.species == Species::CyborgBuilder && tick % 40 == 0 && !bag(host, memory).iter().any(|stack| material(host, stack).is_some()) {
        restock(host, actor, memory);
    }
    let valid = memory.point("job").map(cell).filter(|job| match actor.species {
        Species::CyborgExcavator => mineable(host, actor.level, *job),
        Species::CyborgHarvester => mature(host, actor.level, *job),
        _ => open_spot(host, actor.level, *job),
    });
    let Some(job) = valid else {
        release(actor.entity.id());
        memory.clear_point("job");
        memory.set("effort", 0);
        let armed = actor.species != Species::CyborgBuilder || bag(host, memory).iter().any(|stack| material(host, stack).is_some());
        if armed && tick % 20 == 0
            && let Some(job) = next_job(host, actor, memory)
        {
            memory.set_point("job", centre(job));
        }
        return;
    };
    let at = centre(job);
    let reach = if actor.species == Species::CyborgBuilder { 6.0 } else { 3.5 };
    if actor.pos.distance_to(at) > reach {
        if tick % 10 == 0 {
            actor.mob.move_to(host, array(at), 1.0);
        }
        return;
    }
    actor.mob.stop(host);
    actor.mob.look_at(host, array(at));
    let effort = memory.int("effort") + 1;
    memory.set("effort", effort);
    if effort % 3 == 0 {
        let particle = if actor.species == Species::CyborgHarvester { "minecraft:happy_villager" } else { "minecraft:crit" };
        particles(host, actor.level, particle, at, Vec3::new(0.2, 0.2, 0.2), 0.05, 3);
    }
    if effort >= if actor.species == Species::CyborgExcavator { 35 } else { 25 } {
        perform(host, actor, memory, job);
        release(actor.entity.id());
        memory.clear_point("job");
        memory.set("effort", 0);
    }
}

fn follow(host: &mut dyn ServerHost, actor: &Actor, memory: &Memory) {
    let Some((owner, at)) = owner_of(host, memory) else {
        actor.mob.stop(host);
        return;
    };
    let gap = at.distance_to(actor.pos);
    if gap > 48.0 {
        actor.entity.teleport_to(host, array(at), None);
    } else if gap > 4.0 {
        if memory.int("tick") % 10 == 0 {
            actor.mob.move_to(host, array(at), 1.25);
        }
    } else if gap < 2.45 {
        actor.mob.stop(host);
    }
    if let Some(attacker) = host.living(owner).and_then(|living| living.last_attacker(host))
        && position(host, attacker).is_some_and(|point| point.distance_to(actor.pos) < 12.0)
    {
        attack_target(host, actor, attacker);
    }
}

fn patrol(host: &mut dyn ServerHost, actor: &Actor, memory: &mut Memory) {
    if memory.int("tick") % 20 == 0 && target_entity(host, actor).is_none() {
        let threat = living_in(host, actor.level, around(actor.pos, 16.0, 16.0, 16.0), actor.entity)
            .into_iter()
            .find(|other| host.entity_type_is_enemy(&other.kind));
        if let Some(threat) = threat {
            attack_target(host, actor, threat.entity);
        }
    }
    let Some((a, b)) = zone(memory) else { return };
    if target_entity(host, actor).is_some() {
        return;
    }
    let low: [i32; 3] = std::array::from_fn(|axis| a[axis].min(b[axis]));
    let high: [i32; 3] = std::array::from_fn(|axis| a[axis].max(b[axis]));
    let corners = [[low[0], low[1], low[2]], [high[0], low[1], low[2]], [high[0], low[1], high[2]], [low[0], low[1], high[2]]];
    let index = memory.int("waypoint").rem_euclid(4) as usize;
    let to = centre(corners[index]);
    if Vec3::new(to.x - actor.pos.x, 0.0, to.z - actor.pos.z).length() < 2.0 {
        memory.set("waypoint", (index as i64 + 1) % 4);
    } else if memory.int("tick") % 10 == 0 {
        actor.mob.move_to(host, array(to), 1.0);
    }
}

fn cyborg(host: &mut dyn ServerHost, actor: &Actor, memory: &mut Memory) {
    let upgrades = memory.int("upgrades");
    {
        let mut set = PLATED.lock().unwrap_or_else(PoisonError::into_inner);
        if upgrades & 1 != 0 {
            set.insert(actor.entity.id());
        } else {
            set.remove(&actor.entity.id());
        }
    }
    if !memory.has("energy") {
        memory.set("energy", max_energy(upgrades));
    }
    let energy = memory.int("energy");
    if energy <= 0 {
        actor.mob.stop(host);
        memory.set_flag("working", false);
        return;
    }
    if memory.int("tick") % 60 == 0 {
        memory.set("energy", energy - 1);
    }
    let routine = memory.int("routine");
    memory.set_flag("working", routine == 0);
    match routine {
        0 if energy < 4000 => return_to_dock(host, actor, memory),
        0 => work(host, actor, memory),
        1 => follow(host, actor, memory),
        2 => patrol(host, actor, memory),
        3 => return_to_dock(host, actor, memory),
        _ => {
            actor.mob.stop(host);
        }
    }
}

fn hover(host: &mut dyn ServerHost, actor: &Actor) {
    actor.entity.set_no_gravity(host, true);
    let motion = velocity(host, actor.entity);
    actor.entity.set_velocity(host, [motion.x * 0.9, motion.y * 0.8, motion.z * 0.9]);
}

fn cargo_drone(host: &mut dyn ServerHost, actor: &Actor, memory: &mut Memory) {
    actor.entity.set_no_gravity(host, true);
    if !memory.has("energy") {
        memory.set("energy", DRONE_CAPACITY);
    }
    if memory.int("energy") > 0 {
        memory.set("energy", memory.int("energy") - 1);
    }
}

fn fly(host: &mut dyn ServerHost, actor: &Actor, to: Vec3) {
    let line = to.subtract(actor.pos);
    let distance = line.length();
    if distance > 0.1 {
        let step = line.normalize().scale((distance * 0.15).min(0.35));
        actor.entity.set_velocity(host, array(step));
    }
}

fn builder_drone(host: &mut dyn ServerHost, actor: &Actor, memory: &mut Memory) {
    actor.entity.set_no_gravity(host, true);
    let Some(home) = memory.point("constructor") else {
        hover(host, actor);
        return;
    };
    if block_id(host, actor.level, cell(home)) != crate::sys_megastructure::CONSTRUCTOR {
        actor.entity.discard(host);
        return;
    }
    let busy = memory.countdown("busy") > 0;
    let Some(target) = memory.point("target").filter(|_| busy) else {
        memory.set_flag("welding", false);
        fly(host, actor, above(home, 2.0));
        return;
    };
    let station = above(target, 1.8);
    if actor.pos.distance_to(station) > 1.6 {
        memory.set_flag("welding", false);
        fly(host, actor, station);
        return;
    }
    hover(host, actor);
    memory.set_flag("welding", true);
    if memory.int("tick") % 3 == 0 {
        particles(host, actor.level, "minecraft:electric_spark", above(target, 0.5), Vec3::new(0.2, 0.05, 0.2), 0.02, 2);
        let line = target.subtract(above(actor.pos, 0.2));
        for step in 1..8 {
            let point = above(actor.pos, 0.2);
            let share = f64::from(step) / 8.0;
            let at = Vec3::new(point.x + line.x * share, point.y + line.y * share, point.z + line.z * share);
            particles(host, actor.level, "minecraft:flame", at, Vec3::ZERO, 0.0, 1);
        }
    }
    for other in living_in(host, actor.level, around(target, 0.75, 1.0, 0.75), actor.entity) {
        hurt(host, other.entity, "minecraft:in_fire", 0.8, None);
        other.entity.set_remaining_fire_ticks(host, 40);
    }
}

pub fn builder_job(host: &mut dyn ServerHost, level: LevelRef, constructor: [i32; 3], target: [i32; 3]) {
    let home = centre(constructor);
    let drone = entities_in(host, level, around(home, 32.0, 32.0, 32.0)).into_iter().find(|entity| {
        species_of(host, *entity) == Some(Species::BuilderDrone)
            && load(host, *entity).and_then(|memory| memory.point("constructor")) == Some(home)
    });
    let entity = drone.or_else(|| {
        let dimension = host.dimension();
        let id = host.summon(dimension, "sandstorm:builder_drone", array(above(home, 1.3)), Default::default())?;
        host.entity(id)
    });
    let Some(entity) = entity else { return };
    let mut memory = load(host, entity).unwrap_or_default();
    memory.set_point("constructor", home);
    memory.set_point("target", centre(target));
    memory.set("busy", 60);
    store(host, entity, memory);
}

pub fn tick(host: &mut dyn ServerHost, actor: &Actor, memory: &mut Memory) {
    match actor.species {
        Species::CargoDrone => cargo_drone(host, actor, memory),
        Species::BuilderDrone => builder_drone(host, actor, memory),
        species if is_cyborg(species) => cyborg(host, actor, memory),
        _ => {}
    }
}

fn say(host: &mut dyn ServerHost, player: PlayerRef, key: &str, arguments: Vec<Text>) {
    let _ = player.action_bar(host, Text::translate(key.to_string(), arguments));
}

fn chime(host: &mut dyn ServerHost, entity: EntityRef, id: &str) {
    let (Some(level), Some(pos)) = (entity.level(host), position(host, entity)) else { return };
    sound(host, level, id, pos, 1.0, 1.2);
}

fn use_drone(host: &mut dyn ServerHost, entity: EntityRef, player: PlayerRef, hand: Hand, memory: &mut Memory) -> bool {
    let Some(living) = host.living(player.entity()) else { return false };
    let held = living.hand_item(host, hand);
    let mut cargo = bag(host, memory);
    match (held, cargo.pop()) {
        (Some(stack), None) => {
            let mut one = stack.clone();
            if one.set_count(1).is_err() {
                return false;
            }
            let name = one.display_name(host).unwrap_or_else(|| Text::literal(fx::item_id(host, &one)));
            keep_bag(host, memory, std::slice::from_ref(&one));
            let _ = living.set_hand_item(host, hand, stack.shrink(1));
            say(host, player, "telemetry.sandstorm.drone_loaded", vec![name]);
            chime(host, entity, "minecraft:item.bundle.insert");
        }
        (None, Some(stack)) => {
            let _ = player.give_stack(host, stack);
            keep_bag(host, memory, &cargo);
            say(host, player, "telemetry.sandstorm.drone_unloaded", Vec::new());
            chime(host, entity, "minecraft:item.bundle.remove_one");
        }
        (None, None) => {
            let energy = Text::literal(memory.int("energy").to_string());
            say(host, player, "telemetry.sandstorm.drone_status", vec![energy, Text::literal(DRONE_CAPACITY.to_string())]);
            chime(host, entity, "minecraft:block.amethyst_block.chime");
        }
        (Some(_), Some(_)) => return false,
    }
    true
}

fn use_cyborg(host: &mut dyn ServerHost, entity: EntityRef, player: PlayerRef, hand: Hand, item: &str, sneaking: bool, memory: &mut Memory) -> bool {
    if let Some(bit) = upgrade_bit(item) {
        let upgrades = memory.int("upgrades");
        if upgrades & bit != 0 {
            return false;
        }
        memory.set("upgrades", upgrades | bit);
        let Some(living) = host.living(player.entity()) else { return false };
        let stack = living.hand_item(host, hand);
        if let Some(stack) = stack {
            let name = stack.display_name(host).unwrap_or_else(|| Text::literal(item.to_string()));
            say(host, player, "message.sandstorm.cyborg_upgrade_installed", vec![name]);
            if player.is_creative(host) != Some(true) {
                let _ = living.set_hand_item(host, hand, stack.shrink(1));
            }
        }
        chime(host, entity, "minecraft:item.armor.equip_netherite");
        return true;
    }
    if !item.is_empty() {
        return false;
    }
    let owner = memory.uuid("owner");
    if owner.is_some_and(|owner| owner != player.uuid()) {
        return false;
    }
    memory.set_uuid("owner", player.uuid());
    if sneaking {
        for stack in bag(host, memory) {
            let _ = player.give_stack(host, stack);
        }
        keep_bag(host, memory, &[]);
        chime(host, entity, "minecraft:item.bundle.remove_one");
    } else {
        let routine = (memory.int("routine") + 1).rem_euclid(5);
        memory.set("routine", routine);
        let name = Text::translate(format!("routine.sandstorm.{}", ROUTINES[routine as usize]), Vec::new());
        let energy = memory.int("energy") * 100 / max_energy(memory.int("upgrades"));
        say(host, player, "%s | %s%%", vec![name, Text::literal(energy.to_string())]);
        chime(host, entity, "minecraft:block.note_block.pling");
    }
    true
}

pub fn interact(host: &mut dyn ServerHost, action: &crate::ent2_companions::Use<'_>, memory: &mut Memory) -> bool {
    match action.species {
        Species::CargoDrone => use_drone(host, action.entity, action.player, action.hand, memory),
        species if is_cyborg(species) => use_cyborg(host, action.entity, action.player, action.hand, action.item, action.sneaking, memory),
        _ => false,
    }
}

pub fn drops(host: &dyn ServerHost, species: Species, memory: &Memory) -> Vec<ItemStack> {
    if is_cyborg(species) { bag(host, memory) } else { Vec::new() }
}

#[cfg(test)]
mod ent2_worker_rules {
    use super::*;

    #[test]
    fn zones_are_walked_in_layers_and_capped() {
        let cells = zone_cells([1, 2, 1], [0, 1, 0], true);
        assert_eq!(cells.len(), 8);
        assert_eq!(cells[0][1], 2);
        assert_eq!(zone_cells([0; 3], [99; 3], false).len(), SCAN_LIMIT as usize);
    }

    #[test]
    fn upgrade_modules_are_distinct_bits_and_the_cell_triples_capacity() {
        let bits: i64 = UPGRADES.iter().map(|(id, _)| upgrade_bit(id).unwrap()).sum();
        assert_eq!(bits, 31);
        assert_eq!(max_energy(0), MAX_ENERGY);
        assert_eq!(max_energy(2), MAX_ENERGY * 3);
        assert_eq!(upgrade_bit("minecraft:stick"), None);
    }

    #[test]
    fn a_reserved_block_belongs_to_one_cyborg_until_released() {
        assert!(reserve([7, 7, 7], 1));
        assert!(!reserve([7, 7, 7], 2));
        release(1);
        assert!(reserve([7, 7, 7], 2));
        release(2);
    }
}
