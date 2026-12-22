use crate::energy_grid;
use crate::event_world::{set_block, top_y};
use crate::proc_common::{
    ItemSet, Machine, block_id, center, container, count, declare, fits, item_id, level_in_place, offset, put, read_int,
    read_int_or, read_tank, shrink, sound, write_int, write_tank,
};
use crate::wfc::SplitMix;
use mod_api::item::containers::ModBlockEntityFields as Fields;
use mod_api::{
    BlockPart, Compound, Hand, Host, HostTransaction, InteractionResult, ItemKey, ItemStack, LevelRef, ModFluidTanks,
    OnDestroyedByPlayerEvent, ParticleKey, ParticleOptions, PlayerRef, Registrar, ServerHost, Tag, UseItemOnEvent,
};
use std::sync::OnceLock;

pub const BLOCK: &str = "sandstorm:atmospheric_terraformer";
pub const SLOT_WATER_IN: usize = 0;
pub const SLOT_WATER_OUT: usize = 1;
pub const SLOT_MINERAL: usize = 2;
pub const SLOT_SEEDS: usize = 3;
pub const SLOT_SAPLINGS: usize = 4;
pub const SLOT_FUEL: usize = 5;
pub const SLOT_UPGRADE: usize = 6;
pub const DISSIPATION_DURATION: i32 = 300;
const ENERGY: &str = "storedEnergy";
const WATER: &str = "minecraft:water";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Tier {
    pub tier: i32,
    pub radius: i32,
    pub capacity: i32,
    pub water: i32,
    pub energy_cost: i32,
    pub water_cost: i32,
    pub conversions: i32,
}

pub fn tier(value: i32) -> Tier {
    let (tier, radius, capacity, water, energy_cost, water_cost, conversions) = match value.clamp(1, 3) {
        2 => (2, 48, 500_000, 100_000, 100, 4, 2),
        3 => (3, 80, 1_000_000, 200_000, 250, 8, 4),
        _ => (1, 24, 250_000, 50_000, 40, 2, 1),
    };
    Tier { tier, radius, capacity, water, energy_cost, water_cost, conversions }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Biosphere {
    Plains,
    Forest,
    Jungle,
    Cryo,
    Fungal,
    Magnetic,
    Oasis,
}

pub fn biosphere(upgrade: &str) -> Biosphere {
    match upgrade.strip_prefix("sandstorm:biosphere_cartridge_") {
        Some("plains") => Biosphere::Plains,
        Some("forest") => Biosphere::Forest,
        Some("jungle") => Biosphere::Jungle,
        Some("cryo") => Biosphere::Cryo,
        Some("fungal") => Biosphere::Fungal,
        Some("magnetic") => Biosphere::Magnetic,
        _ => Biosphere::Oasis,
    }
}

pub fn upgrade_tier(item: &str) -> Option<i32> {
    match item {
        "sandstorm:quantum_mind_matrix" | "sandstorm:superconductor_toroid" => Some(3),
        "sandstorm:circuit_board" | "sandstorm:tech_disc" => Some(2),
        _ => None,
    }
}

pub fn water_input(item: &str) -> Option<(i32, &'static str)> {
    match item {
        "minecraft:water_bucket" => Some((1000, "minecraft:bucket")),
        "sandstorm:potable_water_bottle" | "minecraft:potion" => Some((250, "minecraft:glass_bottle")),
        "sandstorm:brackish_water_bottle" => Some((150, "minecraft:glass_bottle")),
        _ => None,
    }
}

pub fn mineral_value(item: &str) -> i32 {
    match item {
        "sandstorm:mineral_salt" => 16,
        "minecraft:bone_meal" => 8,
        "sandstorm:raw_lithium_salts" => 24,
        _ => 0,
    }
}

pub fn fuel_value(item: &str) -> i32 {
    match item {
        "sandstorm:electric_component" => 50_000,
        "minecraft:redstone" => 1000,
        "minecraft:redstone_block" => 9000,
        _ => 0,
    }
}

const SEEDS: [&str; 8] = [
    "minecraft:wheat_seeds", "minecraft:beetroot_seeds", "minecraft:melon_seeds", "minecraft:pumpkin_seeds",
    "minecraft:torchflower_seeds", "minecraft:pitcher_pod", "sandstorm:xeno_grass_seeds", "sandstorm:ancient_seed",
];

const SAPLINGS: [&str; 11] = [
    "minecraft:oak_sapling", "minecraft:spruce_sapling", "minecraft:birch_sapling", "minecraft:jungle_sapling",
    "minecraft:acacia_sapling", "minecraft:dark_oak_sapling", "minecraft:cherry_sapling", "minecraft:pale_oak_sapling",
    "minecraft:mangrove_propagule", "minecraft:azalea", "minecraft:flowering_azalea",
];

pub fn is_seed(item: &str) -> bool {
    SEEDS.contains(&item)
}

pub fn is_sapling(item: &str) -> bool {
    SAPLINGS.contains(&item)
}

pub fn is_arid(block: &str) -> bool {
    matches!(
        block,
        "minecraft:sand"
            | "minecraft:red_sand"
            | "minecraft:sandstone"
            | "minecraft:smooth_sandstone"
            | "minecraft:cut_sandstone"
            | "minecraft:red_sandstone"
            | "minecraft:suspicious_sand"
            | "sandstorm:salinized_sand"
    )
}

fn is_dirt(block: &str) -> bool {
    matches!(block, "minecraft:dirt" | "minecraft:coarse_dirt" | "minecraft:rooted_dirt")
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cost {
    Free,
    Mineral,
    Seed,
}

pub fn ground_change(biome: Biosphere, block: &str, roll: i32) -> Option<(Cost, &'static str)> {
    let grass = block == "minecraft:grass_block";
    if biome == Biosphere::Cryo && block == WATER {
        return Some((Cost::Free, "minecraft:ice"));
    }
    if is_arid(block) {
        let result = match biome {
            Biosphere::Cryo if roll < 30 => "minecraft:packed_ice",
            Biosphere::Cryo => "minecraft:snow_block",
            Biosphere::Fungal => "minecraft:podzol",
            Biosphere::Magnetic => "minecraft:smooth_basalt",
            Biosphere::Forest if roll < 50 => "minecraft:rooted_dirt",
            Biosphere::Forest => "minecraft:coarse_dirt",
            Biosphere::Jungle => "minecraft:mud",
            Biosphere::Plains | Biosphere::Oasis => "minecraft:dirt",
        };
        return Some((Cost::Mineral, result));
    }
    match biome {
        Biosphere::Cryo if is_dirt(block) || grass => Some((Cost::Mineral, "minecraft:snow_block")),
        Biosphere::Magnetic if is_dirt(block) || grass => Some((Cost::Mineral, "minecraft:polished_basalt")),
        Biosphere::Fungal if is_dirt(block) || grass => Some((Cost::Seed, "minecraft:mycelium")),
        Biosphere::Jungle if is_dirt(block) => {
            Some((Cost::Seed, if roll < 50 { "minecraft:moss_block" } else { "minecraft:grass_block" }))
        }
        Biosphere::Plains | Biosphere::Forest | Biosphere::Oasis if is_dirt(block) => {
            Some((Cost::Seed, "minecraft:grass_block"))
        }
        _ => None,
    }
}

pub fn can_grow_on(biome: Biosphere, block: &str) -> bool {
    match biome {
        Biosphere::Cryo => matches!(block, "minecraft:snow_block" | "minecraft:packed_ice"),
        Biosphere::Fungal => matches!(block, "minecraft:mycelium" | "minecraft:podzol"),
        Biosphere::Magnetic => matches!(block, "minecraft:smooth_basalt" | "minecraft:polished_basalt"),
        Biosphere::Jungle => matches!(block, "minecraft:grass_block" | "minecraft:moss_block"),
        Biosphere::Plains | Biosphere::Forest | Biosphere::Oasis => block == "minecraft:grass_block",
    }
}

pub fn flora(biome: Biosphere, roll: i32) -> &'static str {
    let pick = |table: &[(i32, &'static str)]| {
        table.iter().find(|(bound, _)| roll < *bound).map_or("minecraft:short_grass", |(_, block)| block)
    };
    match biome {
        Biosphere::Plains => pick(&[
            (60, "minecraft:short_grass"),
            (80, "minecraft:dandelion"),
            (90, "minecraft:poppy"),
            (100, "minecraft:azure_bluet"),
        ]),
        Biosphere::Forest => pick(&[
            (50, "minecraft:short_grass"),
            (75, "minecraft:fern"),
            (100, "minecraft:lily_of_the_valley"),
        ]),
        Biosphere::Jungle => pick(&[(40, "minecraft:bamboo"), (70, "minecraft:fern"), (100, "minecraft:melon")]),
        Biosphere::Cryo => pick(&[(50, "minecraft:fern"), (100, "minecraft:lily_of_the_valley")]),
        Biosphere::Fungal => pick(&[
            (25, "minecraft:brown_mushroom"),
            (50, "minecraft:red_mushroom"),
            (75, "minecraft:warped_fungus"),
            (100, "minecraft:crimson_fungus"),
        ]),
        Biosphere::Magnetic => pick(&[
            (40, "minecraft:amethyst_cluster"),
            (70, "minecraft:small_amethyst_bud"),
            (100, "minecraft:iron_bars"),
        ]),
        Biosphere::Oasis => pick(&[
            (60, "minecraft:short_grass"),
            (75, "minecraft:fern"),
            (85, "minecraft:dandelion"),
            (95, "minecraft:poppy"),
            (100, "minecraft:cornflower"),
        ]),
    }
}

struct Stock<'a> {
    fields: &'a mut Fields,
    minerals: i32,
    seeds: i32,
}

impl Stock<'_> {
    fn refill_minerals(&mut self, host: &dyn ServerHost) {
        let gain = mineral_value(&item_id(host, &self.fields.items[SLOT_MINERAL]));
        if self.minerals < 64 && gain > 0 {
            shrink(&mut self.fields.items[SLOT_MINERAL]);
            self.minerals += gain;
        }
    }

    fn refill_seeds(&mut self, host: &dyn ServerHost) {
        if self.seeds < 32 && is_seed(&item_id(host, &self.fields.items[SLOT_SEEDS])) {
            shrink(&mut self.fields.items[SLOT_SEEDS]);
            self.seeds += 8;
        }
    }

    fn pay(&mut self, host: &dyn ServerHost, cost: Cost) -> bool {
        let units = match cost {
            Cost::Free => return true,
            Cost::Mineral => {
                if self.minerals == 0 {
                    self.refill_minerals(host);
                }
                &mut self.minerals
            }
            Cost::Seed => {
                if self.seeds == 0 {
                    self.refill_seeds(host);
                }
                &mut self.seeds
            }
        };
        if *units > 0 {
            *units -= 1;
            true
        } else {
            false
        }
    }
}

const PARTICLE_IDS: [&str; 10] = [
    "falling_water", "rain", "snowflake", "warped_spore", "mycelium", "electric_spark", "glow", "composter",
    "happy_villager", "spore_blossom_air",
];

static PARTICLES: OnceLock<Vec<(&'static str, ParticleKey)>> = OnceLock::new();

fn particles(host: &mut dyn ServerHost, level: LevelRef, name: &str, at: [f64; 3], spread: [f64; 3], count: i32) {
    let found = PARTICLES.get().and_then(|keys| keys.iter().find(|(id, _)| *id == name));
    if let Some((_, key)) = found {
        level.send_particles(host, &ParticleOptions::simple(*key), None, at, spread, 0.03, count);
    }
}

fn accent(biome: Biosphere) -> &'static str {
    match biome {
        Biosphere::Cryo => "snowflake",
        Biosphere::Fungal => "mycelium",
        Biosphere::Magnetic => "electric_spark",
        Biosphere::Plains | Biosphere::Forest | Biosphere::Jungle | Biosphere::Oasis => "happy_villager",
    }
}

fn column(host: &mut dyn ServerHost, random: &mut SplitMix, pos: [i32; 3], radius: i32) -> Option<[i32; 3]> {
    let span = radius * 2 + 1;
    let dx = random.next_int(span) - radius;
    let dz = random.next_int(span) - radius;
    if dx * dx + dz * dz > radius * radius {
        return None;
    }
    let (x, z) = (pos[0] + dx, pos[2] + dz);
    let dimension = host.dimension();
    let y = top_y(host, dimension, x, z)?;
    Some([x, y, z])
}

fn survives(host: &dyn ServerHost, level: LevelRef, pos: [i32; 3], block: &str) -> bool {
    host.block_state_id(block)
        .is_some_and(|state| level.can_survive(host, pos, state).unwrap_or(false))
}

fn grow(
    host: &mut dyn ServerHost,
    level: LevelRef,
    above: [i32; 3],
    biome: Biosphere,
    stock: &mut Stock<'_>,
    random: &mut SplitMix,
) -> bool {
    let sapling = item_id(host, &stock.fields.items[SLOT_SAPLINGS]);
    if biome != Biosphere::Magnetic && is_sapling(&sapling) {
        let plant = match biome {
            Biosphere::Fungal if random.next_int(2) == 0 => "minecraft:red_mushroom_block",
            Biosphere::Fungal => "minecraft:brown_mushroom_block",
            _ => sapling.as_str(),
        };
        if survives(host, level, above, plant) {
            shrink(&mut stock.fields.items[SLOT_SAPLINGS]);
            return set_block(host, level, above, plant);
        }
        return biome == Biosphere::Cryo
            && survives(host, level, above, "minecraft:snow")
            && set_block(host, level, above, "minecraft:snow");
    }
    let plant = flora(biome, random.next_int(100));
    if survives(host, level, above, plant) && stock.pay(host, Cost::Seed) {
        return set_block(host, level, above, plant);
    }
    biome == Biosphere::Cryo
        && survives(host, level, above, "minecraft:snow")
        && set_block(host, level, above, "minecraft:snow")
}

fn convert(
    host: &mut dyn ServerHost,
    level: LevelRef,
    target: [i32; 3],
    biome: Biosphere,
    stock: &mut Stock<'_>,
    random: &mut SplitMix,
) {
    if !level.is_loaded(host, target) {
        return;
    }
    let block = block_id(host, level, target);
    let above = offset(target, [0, 1, 0]);
    let changed = if let Some((cost, result)) = ground_change(biome, &block, random.next_int(100)) {
        stock.pay(host, cost) && set_block(host, level, target, result)
    } else if can_grow_on(biome, &block) && block_id(host, level, above) == "minecraft:air" {
        grow(host, level, above, biome, stock, random)
    } else {
        false
    };
    if changed {
        particles(host, level, accent(biome), center(target, 1.1), [0.3, 0.1, 0.3], 6);
        sound(host, level, "minecraft:block.grass.place", target, 0.25, 1.0);
    }
}

fn atmosphere(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: [i32; 3],
    radius: i32,
    biome: Biosphere,
    random: &mut SplitMix,
) {
    let crown = match biome {
        Biosphere::Cryo => "snowflake",
        Biosphere::Fungal => "warped_spore",
        _ => "electric_spark",
    };
    particles(host, level, crown, center(pos, 1.2), [0.2, 0.4, 0.2], 3);
    particles(host, level, "glow", center(pos, 1.6), [0.1, 0.3, 0.1], 2);
    for _ in 0..3 {
        let Some(at) = column(host, random, pos, radius) else { continue };
        match biome {
            Biosphere::Cryo => particles(host, level, "snowflake", center(at, 1.5), [0.3, 0.5, 0.3], 2),
            Biosphere::Fungal => particles(host, level, "warped_spore", center(at, 1.2), [0.3, 0.3, 0.3], 2),
            Biosphere::Magnetic => particles(host, level, "electric_spark", center(at, 1.0), [0.2, 0.3, 0.2], 2),
            _ => {
                particles(host, level, "falling_water", center(at, 3.0), [0.4, 0.8, 0.4], 2);
                particles(host, level, "rain", center(at, 3.5), [0.4, 0.8, 0.4], 2);
            }
        }
    }
}

fn buffs(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3], radius: i32, biome: Biosphere) {
    let min = pos.map(|axis| f64::from(axis - radius));
    let max = pos.map(|axis| f64::from(axis + radius + 1));
    let regeneration = host.effect_key("minecraft:regeneration");
    for player in level.online_players(host).unwrap_or_default() {
        let entity = player.entity();
        let inside = entity
            .position(host)
            .is_some_and(|at| (0..3).all(|axis| at[axis] >= min[axis] && at[axis] <= max[axis]));
        if !inside {
            continue;
        }
        if biome == Biosphere::Cryo && entity.is_on_fire(host) == Some(true) {
            entity.clear_fire(host);
        }
        if matches!(biome, Biosphere::Oasis | Biosphere::Jungle)
            && let Some(living) = host.living(entity)
            && let Some(effect) = regeneration
            && living.health(host) < living.max_health(host)
        {
            living.add_effect(host, &mod_api::ActiveEffect::new(effect, 60, 0, true, false, false));
        }
    }
}

fn weather(host: &mut dyn ServerHost, level: LevelRef, ticks: i32, thunder: bool) {
    level.set_weather(host, 0, ticks, true, thunder);
}

pub struct Terraformer {
    water_items: ItemSet,
    mineral_items: ItemSet,
    seed_items: ItemSet,
    sapling_items: ItemSet,
    fuel_items: ItemSet,
    upgrade_items: ItemSet,
}

impl Machine for Terraformer {
    fn name(&self) -> &'static str {
        "atmospheric_terraformer"
    }

    fn admits(&self, slot: usize, item: ItemKey) -> Option<bool> {
        let set = match slot {
            SLOT_WATER_IN => &self.water_items,
            SLOT_MINERAL => &self.mineral_items,
            SLOT_SEEDS => &self.seed_items,
            SLOT_SAPLINGS => &self.sapling_items,
            SLOT_FUEL => &self.fuel_items,
            SLOT_UPGRADE => &self.upgrade_items,
            _ => return Some(false),
        };
        Some(set.contains(item))
    }

    fn hud(&self, data: &[i32]) -> Vec<String> {
        let value = |index: usize| data.get(index).copied().unwrap_or(0);
        let current = tier(value(4));
        vec![
            format!("Tier {} raio {}", current.tier, current.radius),
            format!("FE {}k/{}k", value(0), current.capacity / 1000),
            format!("Agua {}/{}", value(1), current.water),
            format!("Min {} Sem {}", value(2), value(3)),
            format!("{} raios {}", if value(5) != 0 { "Ativo" } else { "Parado" }, if value(6) != 0 { "on" } else { "off" }),
        ]
    }

    fn buttons(&self) -> &'static [&'static str] {
        &["Raios", "Tier"]
    }

    fn press(&self, button: usize, fields: &mut Fields) {
        match button {
            0 => {
                let enabled = read_int(&fields.nbt, "lightningEnabled") == 0;
                write_int(&mut fields.nbt, "lightningEnabled", i32::from(enabled));
            }
            1 => {
                let next = tier(read_int_or(&fields.nbt, "tier", 1)).tier % 3 + 1;
                write_int(&mut fields.nbt, "tier", next);
            }
            _ => {}
        }
    }

    fn tick(&self, host: &mut dyn ServerHost, pos: [i32; 3], fields: &mut Fields) {
        if fields.items.len() <= SLOT_UPGRADE {
            return;
        }
        let Some(level) = level_in_place(host) else {
            return;
        };
        let now = level.game_time(host).unwrap_or(0);
        let upgrade = item_id(host, &fields.items[SLOT_UPGRADE]);
        let mut current = tier(read_int_or(&fields.nbt, "tier", 1));
        if let Some(raised) = upgrade_tier(&upgrade) {
            current = tier(raised.max(current.tier));
        }
        let mut water = read_tank(&fields.nbt).min(current.water);
        let mut energy = read_int(&fields.nbt, ENERGY).min(current.capacity);

        if let Some((amount, empty)) = water_input(&item_id(host, &fields.items[SLOT_WATER_IN]))
            && water + amount <= current.water
            && fits(host, &fields.items[SLOT_WATER_OUT], empty, 1)
        {
            water += amount;
            shrink(&mut fields.items[SLOT_WATER_IN]);
            put(host, &mut fields.items[SLOT_WATER_OUT], empty, 1);
        }
        let fuel = fuel_value(&item_id(host, &fields.items[SLOT_FUEL]));
        if fuel > 0 && energy < current.capacity && count(&fields.items[SLOT_FUEL]) > 0 {
            energy = current.capacity.min(energy + fuel);
            shrink(&mut fields.items[SLOT_FUEL]);
        }
        if now % 20 == 0 && energy < current.capacity {
            let charge = energy_grid::grid().primary_charge(host.dimension(), pos, now);
            if charge > 0 {
                energy = i64::from(current.capacity).min(i64::from(energy) + charge * 15) as i32;
            }
        }

        let minerals = read_int(&fields.nbt, "mineralUnits");
        let seeds = read_int(&fields.nbt, "seedUnits");
        let lightning = read_int(&fields.nbt, "lightningEnabled") != 0;
        let mut active = read_int(&fields.nbt, "active") != 0;
        let mut dissipating = read_int(&fields.nbt, "dissipatingTicks");
        let mut stock = Stock { fields, minerals, seeds };
        stock.refill_minerals(host);
        stock.refill_seeds(host);

        let supplied = energy >= current.energy_cost && water > 0 && stock.minerals > 0;
        if supplied {
            dissipating = 0;
            energy -= current.energy_cost;
            water = (water - current.water_cost).max(0);
            active = true;
            let biome = biosphere(&upgrade);
            let mut random = crate::event_world::rng(pos[0] as u64 ^ (pos[2] as u64) << 24);
            if now % 60 == 0 {
                weather(host, level, 160, lightning);
                buffs(host, level, pos, current.radius, biome);
            }
            atmosphere(host, level, pos, current.radius, biome, &mut random);
            for _ in 0..current.conversions {
                if let Some(surface) = column(host, &mut random, pos, current.radius) {
                    convert(host, level, offset(surface, [0, -1, 0]), biome, &mut stock, &mut random);
                }
            }
            if lightning
                && random.next_int(100) == 0
                && let Some(strike) = column(host, &mut random, pos, current.radius)
                && level.is_loaded(host, strike)
            {
                let dimension = host.dimension();
                let [x, y, z] = strike;
                host.commands()
                    .run_command(&format!("execute in {dimension} run summon minecraft:lightning_bolt {x} {y} {z}"));
            }
            if now % 40 == 0 {
                sound(host, level, "sandstorm:block.atmospheric_terraformer.hum", pos, 0.35, 1.0);
                sound(host, level, "minecraft:weather.rain", pos, 0.45, 1.0);
            }
        } else {
            if active {
                active = false;
                dissipating = DISSIPATION_DURATION;
            }
            if dissipating > 0 {
                dissipating -= 1;
                weather(host, level, dissipating, false);
            }
        }

        let (minerals, seeds) = (stock.minerals, stock.seeds);
        let fields = stock.fields;
        write_int(&mut fields.nbt, "tier", current.tier);
        write_int(&mut fields.nbt, ENERGY, energy);
        write_tank(&mut fields.nbt, WATER, water);
        write_int(&mut fields.nbt, "mineralUnits", minerals);
        write_int(&mut fields.nbt, "seedUnits", seeds);
        write_int(&mut fields.nbt, "active", i32::from(active));
        write_int(&mut fields.nbt, "dissipatingTicks", dissipating);
        fields.data = vec![energy / 1000, water, minerals, seeds, current.tier, i32::from(active), i32::from(lightning)];
    }
}

fn data_of(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3]) -> Option<Compound> {
    host.block_entity(level, pos)?.data(host)
}

fn merge(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3], patch: Compound) -> bool {
    host.block_entity(level, pos).is_some_and(|entity| entity.merge_data(host, patch).unwrap_or(false))
}

fn set_slot(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3], slot: usize, stack: Option<ItemStack>) -> bool {
    let Some(entity) = host.block_entity(level, pos) else {
        return false;
    };
    host.transaction(|host, tx| match entity.set_item_slot(host, tx, slot as _, stack.clone()) {
        Ok(true) => Ok(()),
        _ => Err(()),
    })
    .is_ok()
}

fn stack_of(host: &dyn ServerHost, id: &str, amount: u32) -> Option<ItemStack> {
    crate::proc_common::key_of(host, id).and_then(|key| ItemStack::new(key, amount))
}

pub fn setup(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3], target: i32, lightning: bool) -> bool {
    let current = tier(target);
    let mut patch = Compound::new();
    write_int(&mut patch, "tier", current.tier);
    write_int(&mut patch, ENERGY, current.capacity);
    write_tank(&mut patch, WATER, current.water);
    write_int(&mut patch, "mineralUnits", 1024);
    write_int(&mut patch, "seedUnits", 512);
    write_int(&mut patch, "lightningEnabled", i32::from(lightning));
    if !merge(host, level, pos, patch) {
        return false;
    }
    let upgrade = match current.tier {
        3 => Some("sandstorm:quantum_mind_matrix"),
        2 => Some("sandstorm:circuit_board"),
        _ => None,
    };
    for (slot, id, amount) in [
        (SLOT_WATER_IN, Some("minecraft:water_bucket"), 1),
        (SLOT_WATER_OUT, None, 0),
        (SLOT_MINERAL, Some("sandstorm:mineral_salt"), 64),
        (SLOT_SEEDS, Some("sandstorm:xeno_grass_seeds"), 64),
        (SLOT_SAPLINGS, Some("minecraft:oak_sapling"), 64),
        (SLOT_FUEL, Some("minecraft:redstone_block"), 64),
        (SLOT_UPGRADE, upgrade, 1),
    ] {
        let stack = id.and_then(|id| stack_of(host, id, amount));
        set_slot(host, level, pos, slot, stack);
    }
    true
}

pub fn set_lightning(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3], enabled: bool) -> bool {
    let mut patch = Compound::new();
    patch.insert("lightningEnabled".into(), Tag::Int(i32::from(enabled)));
    merge(host, level, pos, patch)
}

fn held_slot(host: &dyn Host, player: PlayerRef, hand: Hand) -> Option<u32> {
    match hand {
        Hand::Main => player.selected_slot(host).map(|slot| slot as u32),
        Hand::Off => Some(40),
    }
}

fn consume(host: &mut dyn ServerHost, player: PlayerRef, hand: Hand, stack: &ItemStack, remainder: Option<&str>) {
    if player.is_creative(host) == Some(true) {
        return;
    }
    let Some(slot) = held_slot(host, player, hand) else {
        return;
    };
    if player.set_inventory_slot(host, slot, stack.clone().shrink(1)).is_err() {
        return;
    }
    if let Some(remainder) = remainder.and_then(|id| stack_of(host, id, 1)) {
        let _ = player.give_stack(host, remainder);
    }
}

pub struct TerraformerClick;

#[mod_api::horizon_part]
impl BlockPart for TerraformerClick {
    fn use_item_on(&self, host: &mut dyn ServerHost, event: &mut UseItemOnEvent<'_>) -> Option<InteractionResult> {
        let click = event.click;
        let stack = click.stack?;
        let held = stack.item().id(host).to_string();
        let player = host.player(click.player)?;
        let level = level_in_place(host)?;
        let data = data_of(host, level, click.pos)?;
        let current = tier(read_int_or(&data, "tier", 1));
        let mut patch = Compound::new();
        let mut remainder = None;
        let noise;
        if let Some((amount, empty)) = water_input(&held) {
            let water = read_tank(&data);
            if water >= current.water {
                return None;
            }
            write_tank(&mut patch, WATER, current.water.min(water + amount));
            remainder = Some(empty);
            noise = "minecraft:item.bucket.empty";
        } else if mineral_value(&held) > 0 {
            write_int(&mut patch, "mineralUnits", read_int(&data, "mineralUnits") + mineral_value(&held));
            noise = "minecraft:block.composter.fill";
        } else if is_seed(&held) {
            write_int(&mut patch, "seedUnits", read_int(&data, "seedUnits") + 8);
            noise = "minecraft:block.grass.place";
        } else if fuel_value(&held) > 0 {
            let energy = read_int(&data, ENERGY);
            write_int(&mut patch, ENERGY, current.capacity.min(energy + fuel_value(&held)));
            noise = "minecraft:entity.experience_orb.pickup";
        } else if is_sapling(&held) {
            let entity = host.block_entity(level, click.pos)?;
            let existing = entity.item_slot(host, SLOT_SAPLINGS as _).ok().flatten();
            let amount = match &existing {
                None => 1,
                Some(present) if present.is_stackable_with(stack) && present.count() < 64 => present.count() + 1,
                Some(_) => return None,
            };
            let mut single = stack.clone();
            single.set_count(amount).ok()?;
            if !set_slot(host, level, click.pos, SLOT_SAPLINGS, Some(single)) {
                return None;
            }
            noise = "minecraft:block.cherry_sapling.place";
        } else {
            return None;
        }
        if !patch.is_empty() {
            merge(host, level, click.pos, patch);
        }
        consume(host, player, click.hand, stack, remainder);
        sound(host, level, noise, click.pos, 1.0, 1.0);
        Some(InteractionResult::SuccessServer)
    }

    fn on_destroyed_by_player(&self, host: &mut dyn ServerHost, event: &mut OnDestroyedByPlayerEvent<'_>) -> Option<bool> {
        let level = level_in_place(host)?;
        let data = data_of(host, level, event.pos)?;
        if read_int(&data, "active") != 0 || read_int(&data, "dissipatingTicks") > 0 {
            weather(host, level, DISSIPATION_DURATION, false);
        }
        None
    }
}

pub fn register(r: &mut dyn Registrar) {
    let keys = PARTICLE_IDS.iter().map(|id| (*id, r.particle_key(&format!("minecraft:{id}")))).collect();
    let _ = PARTICLES.set(keys);
    let slots = [SLOT_WATER_IN, SLOT_WATER_OUT, SLOT_MINERAL, SLOT_SEEDS, SLOT_SAPLINGS, SLOT_FUEL, SLOT_UPGRADE];
    container(
        r,
        "atmospheric_terraformer",
        9,
        "minecraft:generic_3x3",
        &[SLOT_WATER_OUT],
        &[SLOT_WATER_IN, SLOT_MINERAL, SLOT_SEEDS, SLOT_SAPLINGS, SLOT_FUEL],
        &[SLOT_MINERAL, SLOT_SEEDS, SLOT_SAPLINGS, SLOT_FUEL, SLOT_UPGRADE],
        &slots,
        &[SLOT_WATER_OUT],
    );
    let block = r.block_key(BLOCK);
    let mut tanks = ModFluidTanks::default();
    tanks.tanks = vec![tier(3).water];
    tanks.faces = std::array::from_fn(|_| vec![0]);
    tanks.inputs = vec![0];
    tanks.outputs = Vec::new();
    tanks.filters = vec![vec![WATER.to_owned()]];
    r.block_fluids(&block, tanks);
    let terraformer = Terraformer {
        water_items: ItemSet::new(
            r,
            &[
                "minecraft:water_bucket",
                "minecraft:potion",
                "sandstorm:potable_water_bottle",
                "sandstorm:brackish_water_bottle",
            ],
        ),
        mineral_items: ItemSet::new(
            r,
            &["sandstorm:mineral_salt", "minecraft:bone_meal", "sandstorm:raw_lithium_salts"],
        ),
        seed_items: ItemSet::new(r, &SEEDS),
        sapling_items: ItemSet::new(r, &SAPLINGS),
        fuel_items: ItemSet::new(
            r,
            &["sandstorm:electric_component", "minecraft:redstone", "minecraft:redstone_block"],
        ),
        upgrade_items: ItemSet::new(
            r,
            &[
                "sandstorm:biosphere_cartridge_plains",
                "sandstorm:biosphere_cartridge_forest",
                "sandstorm:biosphere_cartridge_jungle",
                "sandstorm:biosphere_cartridge_cryo",
                "sandstorm:biosphere_cartridge_fungal",
                "sandstorm:biosphere_cartridge_magnetic",
                "sandstorm:biosphere_cartridge_oasis",
                "sandstorm:circuit_board",
                "sandstorm:tech_disc",
                "sandstorm:quantum_mind_matrix",
                "sandstorm:superconductor_toroid",
            ],
        ),
    };
    declare(r, Box::new(terraformer));
    r.block_part(block, TerraformerClick);
}

#[cfg(test)]
mod gap_terraformer_rules {
    use super::*;

    const JAVA: &str = include_str!(
        "../../src/main/java/com/fhfelipefh/sandstorm/content/block/entity/AtmosphericTerraformerBlockEntity.java"
    );

    #[test]
    fn tiers_match_the_java_constants() {
        for value in 1..=3 {
            let current = tier(value);
            for (name, number) in [
                ("RADIUS", current.radius),
                ("CAPACITY", current.capacity),
                ("WATER_CAPACITY", current.water),
                ("ENERGY_COST", current.energy_cost),
                ("WATER_COST", current.water_cost),
            ] {
                let suffix = if name == "CAPACITY" { "L" } else { "" };
                let line = format!("TIER{value}_{name} = {number}{suffix};");
                assert!(JAVA.contains(&line), "{line}");
            }
        }
        assert_eq!(tier(9), tier(3));
        assert_eq!(tier(-1), tier(1));
    }

    #[test]
    fn each_biosphere_walks_from_sand_to_growth() {
        for biome in [Biosphere::Plains, Biosphere::Forest, Biosphere::Jungle, Biosphere::Oasis] {
            let (cost, soil) = ground_change(biome, "minecraft:sand", 99).unwrap();
            assert_eq!(cost, Cost::Mineral);
            if !can_grow_on(biome, soil) && biome != Biosphere::Jungle {
                let (cost, grass) = ground_change(biome, soil, 99).unwrap();
                assert_eq!((cost, grass), (Cost::Seed, "minecraft:grass_block"));
                assert!(can_grow_on(biome, grass));
            }
        }
        assert_eq!(ground_change(Biosphere::Cryo, WATER, 0), Some((Cost::Free, "minecraft:ice")));
        assert_eq!(ground_change(Biosphere::Cryo, "minecraft:sand", 29).unwrap().1, "minecraft:packed_ice");
        assert_eq!(ground_change(Biosphere::Magnetic, "minecraft:dirt", 0).unwrap().1, "minecraft:polished_basalt");
        assert_eq!(ground_change(Biosphere::Oasis, "minecraft:stone", 0), None);
    }

    #[test]
    fn inputs_and_cartridges_are_recognised() {
        assert_eq!(biosphere("sandstorm:biosphere_cartridge_cryo"), Biosphere::Cryo);
        assert_eq!(biosphere("sandstorm:circuit_board"), Biosphere::Oasis);
        assert_eq!(upgrade_tier("sandstorm:tech_disc"), Some(2));
        assert_eq!(water_input("minecraft:water_bucket"), Some((1000, "minecraft:bucket")));
        assert_eq!(mineral_value("sandstorm:raw_lithium_salts"), 24);
        assert!(is_sapling("minecraft:oak_sapling") && !is_sapling("minecraft:wheat_seeds"));
        assert_eq!(flora(Biosphere::Oasis, 99), "minecraft:cornflower");
        assert_eq!(flora(Biosphere::Plains, 0), "minecraft:short_grass");
    }
}
