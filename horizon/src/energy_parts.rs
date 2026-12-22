use crate::energy_grid::{
    self, CRANK_RADIUS, CRANK_RATE, EXCHANGER_MAX_TRANSFER, EXCHANGER_RADIUS, REACTOR_BROADCAST_RATE, RELAY_RATE,
    Source, THERMAL_RADIUS, THERMAL_RATE,
};
use crate::energy_suit;
use crate::event_weather;
use crate::proc_excavation::{DRILL_CAPACITY, QUARRY_CAPACITY};
use crate::energy_machines as rules;
use crate::energy_nbt::{self as nbt, ACCUMULATOR_ENERGY, ENERGY};
use crate::geothermal::{Face, borehole, exchanger, litho};
use crate::machine::{DEFAULT_MAX_ENERGY, fuel_energy};
use crate::thermal_generator::{
    BASIC_CAPACITY, BASIC_EFFECTIVE_RADIUS, BASIC_TRANSFER_RATE_PER_TICK, TICKS_PER_BUCKET,
};
use crate::wireless::WirelessCharger;
use crate::wireless_solar_receiver::capacity_for_tier;
use mod_api::{
    BlockEntityPart, BlockEntityTickEvent, BlockEntityTicksEvent, BlockKey, BlockPart, CanPlaceItemEvent, Compound,
    Host, ItemKey, ItemPlace, ItemResource, ItemStack, LevelRef, LogicalSide, ModContainer, ParticleKey,
    ParticleOptions, PreRemoveSideEffectsEvent, RandomSource, Registrar, ServerHost, SoundSource, Text,
    UseItemOnEvent, UseWithoutItemEvent, InteractionResult, HostTransaction, LevelRandomHost,
};

const MACHINE_BLOCKS: [&str; 6] = [
    "printer_3d",
    "nanite_fabricator",
    "material_deconstructor",
    "chemical_refinery",
    "hydroponic_chamber",
    "desalination_filter",
];

const RECEIVER_BLOCKS: [&str; 5] = [
    "wireless_solar_receiver",
    "wireless_solar_receiver_tier2",
    "wireless_solar_receiver_tier3",
    "wireless_solar_receiver_tier4",
    "wireless_solar_receiver_tier5",
];

const HOPPER: &str = crate::ui_layout::MACHINE5;
const DISPENSER: &str = crate::ui_layout::MACHINE9;
const DOUBLE_ROW: &str = crate::ui_layout::MACHINE18;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    Thermal,
    BasicThermal,
    Crank,
    Accumulator,
    Receiver,
    Turbine,
    Exchanger,
    Borehole,
    Litho,
    Relay,
    Reactor,
}

impl Kind {
    const ALL: [Kind; 11] = [
        Kind::Thermal,
        Kind::BasicThermal,
        Kind::Crank,
        Kind::Accumulator,
        Kind::Receiver,
        Kind::Turbine,
        Kind::Exchanger,
        Kind::Borehole,
        Kind::Litho,
        Kind::Relay,
        Kind::Reactor,
    ];

    fn name(self) -> &'static str {
        match self {
            Kind::Thermal => "thermal_generator",
            Kind::BasicThermal => "basic_thermal_generator",
            Kind::Crank => "hand_cranked_generator",
            Kind::Accumulator => "solid_state_accumulator",
            Kind::Receiver => "wireless_solar_receiver",
            Kind::Turbine => "storm_wind_turbine",
            Kind::Exchanger => "supercritical_heat_exchanger",
            Kind::Borehole => "deep_core_borehole",
            Kind::Litho => "litho_plasma_extractor",
            Kind::Relay => "wpt_relay_tower",
            Kind::Reactor => "stellar_singularity_reactor",
        }
    }

    fn blocks(self) -> Vec<&'static str> {
        match self {
            Kind::Receiver => RECEIVER_BLOCKS.to_vec(),
            _ => vec![self.name()],
        }
    }
}

fn faces(down: Vec<usize>, up: Vec<usize>, side: Vec<usize>) -> [Vec<usize>; 6] {
    [down, up, side.clone(), side.clone(), side.clone(), side]
}

fn container(kind: Kind) -> Option<ModContainer> {
    let (slots, menu, faces, inputs, outputs) = match kind {
        Kind::Thermal => (5, HOPPER, faces(vec![1], vec![0], vec![1]), vec![0], vec![1]),
        Kind::BasicThermal => (5, HOPPER, faces(vec![0], vec![0], vec![0]), vec![0], vec![]),
        Kind::Accumulator => (5, HOPPER, faces(vec![1], vec![0], vec![1]), vec![0], vec![1]),
        Kind::Reactor => (5, HOPPER, faces(vec![0], vec![0], vec![0]), vec![0], vec![]),
        Kind::Exchanger => (
            5,
            HOPPER,
            faces(
                exchanger::slots_for_face(Face::Down),
                exchanger::slots_for_face(Face::Up),
                exchanger::slots_for_face(Face::Side),
            ),
            vec![0, 2, 3],
            vec![1, 3],
        ),
        Kind::Borehole => (
            18,
            DOUBLE_ROW,
            faces(
                borehole::slots_for_face(Face::Down),
                borehole::slots_for_face(Face::Up),
                borehole::slots_for_face(Face::Side),
            ),
            vec![0, 1],
            (borehole::SLOT_COOLANT_OUT..borehole::CONTAINER_SIZE).collect(),
        ),
        Kind::Litho => (
            9,
            DISPENSER,
            faces(
                litho::slots_for_face(Face::Down),
                litho::slots_for_face(Face::Up),
                litho::slots_for_face(Face::Side),
            ),
            vec![0, 1, 2],
            vec![2, 3, 4, 5],
        ),
        _ => return None,
    };
    Some(ModContainer { slots, faces, inputs, outputs, menu: Some(menu.to_owned()), facing: None })
}

fn accepts(kind: Kind, slot: usize, item: &str) -> bool {
    let redstone = fuel_energy(item) > 0;
    match (kind, slot) {
        (Kind::Thermal, 0) => item == "minecraft:lava_bucket",
        (Kind::Accumulator, 0) => redstone,
        (Kind::Reactor, 0) => item == "minecraft:nether_star",
        (Kind::Exchanger, 0) | (Kind::Borehole, 1) => item == "minecraft:water_bucket",
        (Kind::Exchanger, 2) => {
            matches!(item, "sandstorm:thermal_radiator_fin" | "sandstorm:superheated_lithium_capsule")
        }
        (Kind::Exchanger, 3) | (Kind::Litho, 2) => redstone,
        (Kind::Borehole, 0) => item == "sandstorm:geothermal_core_drill_bit",
        (Kind::Litho, 0) => item == "sandstorm:raw_lithium_salts",
        (Kind::Litho, 1) => matches!(item, "sandstorm:bio_coolant_canister" | "sandstorm:empty_cartridge"),
        _ => false,
    }
}

#[derive(Clone, Copy)]
struct Keys {
    accumulator: BlockKey,
    buffers: [(BlockKey, i64, i64); 3],
    machines: [BlockKey; 6],
    receivers: [BlockKey; 5],
}

#[derive(Clone, Copy)]
struct Effects {
    cloud: ParticleKey,
    smoke: ParticleKey,
    spark: ParticleKey,
    campfire: ParticleKey,
    lava: ParticleKey,
    soul: ParticleKey,
}

struct Tick {
    dim: &'static str,
    level: LevelRef,
    pos: [i32; 3],
    now: i64,
}

fn context(host: &mut dyn ServerHost, pos: [i32; 3]) -> Option<Tick> {
    let dim = host.dimension();
    let level = host.level(dim)?;
    let now = level.game_time(host)?;
    Some(Tick { dim, level, pos, now })
}

impl Tick {
    fn publish(&self, source: Source) {
        energy_grid::grid().publish(self.dim, self.pos, source, self.now);
    }

    fn primary_charge(&self) -> i64 {
        energy_grid::grid().primary_charge(self.dim, self.pos, self.now)
    }

    fn wpt_charge(&self) -> i64 {
        energy_grid::grid().wpt_charge(self.dim, self.pos, self.now)
    }

    fn can_see_sky(&self, host: &mut dyn ServerHost) -> bool {
        let [x, y, z] = self.pos;
        self.level.can_see_sky(host, [x, y + 1, z]).unwrap_or(false)
    }

    fn sound(&self, host: &mut dyn ServerHost, sound: &str, volume: f32, pitch: f32) {
        let at = centre(self.pos, 0.5);
        self.level.play_sound(host, sound, at, SoundSource::Blocks, volume, pitch);
    }

    fn particles(&self, host: &mut dyn ServerHost, key: ParticleKey, height: f64, count: i32) {
        let at = centre(self.pos, height);
        self.level.send_particles(host, &ParticleOptions::simple(key), None, at, [0.15, 0.1, 0.15], 0.03, count);
    }

    fn charge_suits(&self, host: &mut dyn ServerHost, radius: f64, amount: i64) {
        if self.now % 20 == 0 {
            energy_suit::charge_nearby(host, self.level, self.pos, radius, |_| amount);
        }
    }

    fn roll(&self, host: &mut dyn ServerHost, bound: i32) -> i32 {
        self.level.with_random(host, |random| random.next_int_bound(bound).unwrap_or(0)).unwrap_or(0)
    }
}

fn centre(pos: [i32; 3], height: f64) -> [f64; 3] {
    [f64::from(pos[0]) + 0.5, f64::from(pos[1]) + height, f64::from(pos[2]) + 0.5]
}

fn lit(value: bool) -> &'static str {
    if value { "true" } else { "false" }
}

fn fill_bucket(host: &dyn ServerHost, items: &mut [Option<ItemStack>], input: usize, output: usize, full: &str) -> bool {
    if nbt::item_id(host, &items[input]).as_deref() != Some(full) {
        return false;
    }
    if !nbt::put(host, &mut items[output], "minecraft:bucket", 1) {
        return false;
    }
    nbt::take_one(&mut items[input]);
    true
}

struct EnergyPart {
    kind: Kind,
    keys: Keys,
    effects: Effects,
}

impl EnergyPart {
    fn thermal(&self, host: &mut dyn ServerHost, tick: &Tick, data: &mut Compound, items: &mut [Option<ItemStack>]) {
        let mut lava = nbt::read(data, "lava_amount", 0);
        let mut burn = nbt::read(data, "burn_time", 0);
        if lava + 1000 <= rules::THERMAL_MAX_LAVA && fill_bucket(host, items, 0, 1, "minecraft:lava_bucket") {
            lava += 1000;
        }
        if burn <= 0 && lava >= 1000 {
            lava -= 1000;
            burn = i64::from(TICKS_PER_BUCKET);
        }
        let mut energy = nbt::read(data, ENERGY, 0);
        if burn > 0 {
            burn -= 1;
            energy = nbt::receive(
                energy,
                rules::THERMAL_CAPACITY,
                rules::THERMAL_MAX_TRANSFER,
                rules::THERMAL_GENERATION,
            );
        }
        nbt::write(data, "lava_amount", lava);
        nbt::write(data, "burn_time", burn);
        nbt::write(data, ENERGY, energy);
        tick.publish(Source::Thermal { burning: burn > 0 });
        if burn > 0 {
            tick.charge_suits(host, THERMAL_RADIUS, THERMAL_RATE * 20);
        }
        nbt::set_property(host, tick.level, tick.pos, "lit", lit(burn > 0));
    }

    fn basic_thermal(&self, host: &mut dyn ServerHost, tick: &Tick, data: &mut Compound, items: &mut [Option<ItemStack>]) {
        let mut burn = nbt::read(data, "burn_time", 0);
        let mut energy = nbt::read(data, ENERGY, 0);
        if burn > 0 {
            burn -= 1;
            energy = nbt::receive(energy, BASIC_CAPACITY, rules::BASIC_MAX_RECEIVE, rules::BASIC_GENERATION);
        }
        if burn == 0 && energy < BASIC_CAPACITY {
            let duration = items[0].as_ref().and_then(|stack| host.item_burn_time(stack.item())).unwrap_or(0);
            if duration > 0 {
                burn = i64::from(duration);
                nbt::write(data, "max_burn_time", burn);
                let lava = nbt::item_id(host, &items[0]).as_deref() == Some("minecraft:lava_bucket");
                let single = items[0].as_ref().is_some_and(|stack| stack.count() == 1);
                nbt::take_one(&mut items[0]);
                if lava && single {
                    nbt::put(host, &mut items[0], "minecraft:bucket", 1);
                }
            }
        }
        nbt::write(data, "burn_time", burn);
        nbt::write(data, ENERGY, energy);
        tick.publish(Source::BasicThermal { burning: burn > 0 });
        if burn > 0 {
            tick.charge_suits(host, BASIC_EFFECTIVE_RADIUS, BASIC_TRANSFER_RATE_PER_TICK * 20);
        }
        nbt::set_property(host, tick.level, tick.pos, "lit", lit(burn > 0));
    }

    fn crank(&self, host: &mut dyn ServerHost, tick: &Tick, data: &mut Compound) {
        let mut active = nbt::read(data, "active_ticks", 0);
        if active <= 0 {
            tick.publish(Source::Crank { active: false });
            return;
        }
        active -= 1;
        let mut energy = nbt::read(data, ENERGY, 0);
        for pos in nbt::neighbors(tick.pos) {
            if energy <= 0 {
                break;
            }
            let Some(block) = tick.level.block(host, pos) else {
                continue;
            };
            if !self.keys.machines.contains(&block) {
                continue;
            }
            let Some(held) = nbt::neighbor_energy(host, tick.level, pos, ENERGY) else {
                continue;
            };
            let push = (i64::from(DEFAULT_MAX_ENERGY) - held).min(rules::CRANK_MAX_EXTRACT).min(energy);
            if push > 0 && nbt::set_neighbor_energy(host, tick.level, pos, ENERGY, held + push) {
                energy -= push;
            }
        }
        nbt::write(data, "active_ticks", active);
        nbt::write(data, ENERGY, energy);
        tick.publish(Source::Crank { active: active > 0 });
        if active > 0 {
            tick.charge_suits(host, CRANK_RADIUS, CRANK_RATE * 20);
        }
        if active == 0 {
            nbt::set_property(host, tick.level, tick.pos, "active", "false");
        }
    }

    fn accumulator(&self, host: &mut dyn ServerHost, tick: &Tick, data: &mut Compound, items: &mut [Option<ItemStack>]) {
        let capacity = rules::ACCUMULATOR_CAPACITY;
        let mut stored = nbt::read(data, ACCUMULATOR_ENERGY, 0);
        let mode = nbt::read(data, "mode", 0).rem_euclid(3);
        if let Some(item) = nbt::item_id(host, &items[0]) {
            if let Some(filled) = rules::absorb_fuel_item(stored, capacity, &item) {
                stored = filled;
                nbt::take_one(&mut items[0]);
            }
        }
        let step = rules::accumulator_step(stored, capacity, mode, tick.primary_charge());
        nbt::write(data, ACCUMULATOR_ENERGY, step.stored);
        nbt::write(data, "is_charging", i64::from(step.charging));
        nbt::write(data, "is_discharging", i64::from(step.discharging));
        tick.publish(Source::Accumulator { discharging: step.discharging, stored: step.stored });
        let level = rules::charge_level(step.stored, capacity).to_string();
        nbt::set_property(host, tick.level, tick.pos, "charge_level", &level);
        nbt::set_property(host, tick.level, tick.pos, "mode", &mode.to_string());
    }

    fn receiver(&self, host: &mut dyn ServerHost, tick: &Tick, data: &mut Compound) {
        let Some(block) = tick.level.block(host, tick.pos) else {
            return;
        };
        let Some(index) = self.keys.receivers.iter().position(|key| *key == block) else {
            return;
        };
        let tier = index as i32 + 1;
        let capacity = capacity_for_tier(tier);
        let lens = nbt::read(data, "refraction_lens", 0) != 0;
        let darken = tick.level.get_sky_darken(host).unwrap_or(15);
        let weather = rules::solar_weather(event_weather::intensity(), lens);
        let sky = tick.can_see_sky(host);
        let charger = WirelessCharger::new(tier);
        let generated = charger.calculate_transfer_rate(sky, darken < 4, darken, weather);
        let mut stored = nbt::read(data, ENERGY, 0);
        stored = nbt::receive(stored, capacity, charger.base_transfer_rate(), generated);
        let reading = rules::solar_broadcast(tier, sky, darken, weather, stored);
        if tick.now % 20 == 0 {
            stored = (stored - reading.drain).max(0);
        }
        nbt::write(data, ENERGY, stored);
        tick.publish(Source::Receiver { radius: reading.radius, rate: reading.rate });
        if tick.now % 20 == 0 && reading.radius > 0.0 && reading.rate > 0 {
            let boosted = charger.calculate_transfer_rate(sky, darken < 4, darken, rules::LENS_MINIMUM_WEATHER);
            energy_suit::charge_nearby(host, tick.level, tick.pos, reading.radius, |upgrades| {
                let rate = if upgrades("advanced_lens") { reading.rate.max(boosted) } else { reading.rate };
                rate * 20
            });
        }
    }

    fn turbine(&self, host: &mut dyn ServerHost, tick: &Tick, data: &mut Compound) {
        let thundering = tick.level.is_thundering(host).unwrap_or(false);
        let sky = tick.can_see_sky(host);
        let generated =
            rules::turbine_generation(sky, tick.pos[1], thundering, event_weather::intensity());
        let mut energy = nbt::read(data, ENERGY, 0);
        energy = nbt::receive(energy, rules::TURBINE_CAPACITY, rules::TURBINE_MAX_RECEIVE, generated);
        for pos in nbt::neighbors(tick.pos) {
            if energy <= 0 {
                break;
            }
            if tick.level.block(host, pos) != Some(self.keys.accumulator) {
                continue;
            }
            let Some(held) = nbt::neighbor_energy(host, tick.level, pos, ACCUMULATOR_ENERGY) else {
                continue;
            };
            let push = (rules::ACCUMULATOR_CAPACITY - held).min(energy).min(rules::TURBINE_MAX_EXTRACT);
            if push > 0 && nbt::set_neighbor_energy(host, tick.level, pos, ACCUMULATOR_ENERGY, held + push) {
                energy -= push;
            }
        }
        nbt::write(data, ENERGY, energy);
        nbt::write(data, "generation_rate", generated);
    }

    fn exchanger(&self, host: &mut dyn ServerHost, tick: &Tick, data: &mut Compound, items: &mut [Option<ItemStack>]) {
        let mut water = nbt::read(data, "water_amount", 0);
        if water + 1000 <= exchanger::MAX_WATER && fill_bucket(host, items, 0, 1, "minecraft:water_bucket") {
            water += 1000;
        }
        let mut stored = nbt::read(data, ENERGY, 0);
        if let Some(item) = nbt::item_id(host, &items[3]) {
            if let Some(filled) = rules::absorb_fuel_item(stored, exchanger::MAX_ENERGY, &item) {
                stored = filled;
                nbt::take_one(&mut items[3]);
            }
        }
        let core = nbt::item_id(host, &items[2]);
        let pressure = nbt::read(data, "steam_pressure", 0);
        let step = rules::exchanger_step(stored, water, pressure, core.as_deref());
        nbt::write(data, ENERGY, step.stored);
        nbt::write(data, "water_amount", step.water);
        nbt::write(data, "generation_rate", step.rate);
        nbt::write(data, "steam_pressure", step.pressure);
        tick.publish(Source::Exchanger { rate: step.rate });
        if step.operating {
            tick.charge_suits(host, EXCHANGER_RADIUS, (EXCHANGER_MAX_TRANSFER * 20).min(step.rate * 2));
            if tick.roll(host, 4) == 0 {
                tick.particles(host, self.effects.cloud, 1.1, 2);
                tick.particles(host, self.effects.smoke, 0.8, 1);
            }
            if tick.now % 40 == 0 {
                tick.sound(host, "minecraft:block.lava.extinguish", 0.6, 1.4);
            }
        }
        nbt::set_property(host, tick.level, tick.pos, "lit", lit(step.operating));
    }

    fn borehole(&self, host: &mut dyn ServerHost, tick: &Tick, data: &mut Compound, items: &mut [Option<ItemStack>]) {
        let y = tick.pos[1];
        let mut fluid = nbt::read(data, "fluid_amount", 0);
        if fluid + 1000 <= borehole::MAX_FLUID
            && fill_bucket(host, items, borehole::SLOT_COOLANT_IN, borehole::SLOT_COOLANT_OUT, "minecraft:water_bucket")
        {
            fluid += 1000;
        }
        let mut stored = nbt::read(data, ENERGY, borehole::MAX_ENERGY);
        stored = rules::absorb_broadcast(stored, borehole::MAX_ENERGY, tick.wpt_charge(), 10, 1000);
        let mut depth = nbt::read(data, "current_depth", i64::from(y));
        let outputs = borehole::OUTPUT_START..borehole::OUTPUT_START + borehole::OUTPUT_COUNT;
        let has_bit = nbt::item_id(host, &items[borehole::SLOT_DRILL_BIT]).as_deref()
            == Some("sandstorm:geothermal_core_drill_bit");
        let has_room = outputs.clone().any(|slot| {
            items[slot]
                .as_ref()
                .is_none_or(|stack| stack.count() < host.max_stack_size(stack.item()).unwrap_or(64))
        });
        let drill = rules::borehole_step(
            rules::DrillInput {
                stored,
                progress: nbt::read(data, "progress", 0),
                fluid,
                temperature: nbt::read(data, "temperature", 300),
                pressure: nbt::read(data, "pressure", 1),
                y,
                depth,
            },
            has_bit,
            has_room,
        );
        if drill.cycle {
            if depth > -64 {
                depth -= 1;
            }
            let roll = tick.roll(host, 100);
            let extra = tick.roll(host, 6);
            let (item, count) = rules::mantle_mineral(roll, extra);
            deposit(host, &mut items[outputs.clone()], item, count);
            if depth <= -40 && tick.roll(host, 5) == 0 {
                deposit(host, &mut items[outputs], "sandstorm:mantle_alloy_ingot", 1);
            }
            tick.sound(host, "minecraft:entity.warden.dig", 1.2, 0.7);
        }
        nbt::write(data, ENERGY, drill.stored);
        nbt::write(data, "progress", drill.progress);
        nbt::write(data, "fluid_amount", drill.fluid);
        nbt::write(data, "temperature", drill.temperature);
        nbt::write(data, "pressure", drill.pressure);
        nbt::write(data, "current_depth", depth);
        if drill.operating && tick.roll(host, 4) == 0 {
            tick.particles(host, self.effects.campfire, 1.1, 2);
            tick.particles(host, self.effects.lava, 0.2, 1);
        }
        nbt::set_property(host, tick.level, tick.pos, "lit", lit(drill.operating));
    }

    fn litho(&self, host: &mut dyn ServerHost, tick: &Tick, data: &mut Compound, items: &mut [Option<ItemStack>]) {
        let mut stored = nbt::read(data, ENERGY, litho::MAX_ENERGY);
        if let Some(item) = nbt::item_id(host, &items[2]) {
            if let Some(filled) = rules::absorb_fuel_item(stored, litho::MAX_ENERGY, &item) {
                stored = filled;
                nbt::take_one(&mut items[2]);
            }
        }
        stored = rules::absorb_broadcast(stored, litho::MAX_ENERGY, tick.wpt_charge(), 10, 500);
        let salt = nbt::item_id(host, &items[0]).as_deref() == Some("sandstorm:raw_lithium_salts")
            && items[0].as_ref().is_some_and(|stack| stack.count() >= 2);
        let canister = nbt::item_id(host, &items[1]).is_some_and(|item| accepts(Kind::Litho, 1, &item));
        let room = nbt::fits(host, &items[3], "sandstorm:superheated_lithium_capsule", 1);
        let step = rules::litho_step(
            stored,
            nbt::read(data, "progress", 0),
            nbt::read(data, "plasma_concentration", 0),
            salt && canister && room,
        );
        if step.cycle {
            nbt::take_one(&mut items[0]);
            nbt::take_one(&mut items[0]);
            nbt::take_one(&mut items[1]);
            nbt::put(host, &mut items[3], "sandstorm:superheated_lithium_capsule", 1);
            if tick.roll(host, 4) == 0 {
                nbt::put(host, &mut items[4], "sandstorm:mantle_alloy_ingot", 1);
            }
            if tick.roll(host, 5) < 2 {
                nbt::put(host, &mut items[5], "sandstorm:piezo_quartz_shard", 1);
            }
            tick.sound(host, "minecraft:block.beacon.activate", 1.2, 1.6);
            tick.sound(host, "minecraft:block.fire.extinguish", 0.8, 1.3);
            tick.particles(host, self.effects.spark, 0.8, 12);
            tick.particles(host, self.effects.campfire, 1.1, 6);
            tick.particles(host, self.effects.soul, 0.6, 6);
        } else if step.operating && tick.roll(host, 20) < 7 {
            tick.particles(host, self.effects.spark, 0.7, 2);
            tick.particles(host, self.effects.soul, 0.5, 1);
        }
        nbt::write(data, ENERGY, step.stored);
        nbt::write(data, "progress", step.progress);
        nbt::write(data, "plasma_concentration", step.concentration);
        nbt::set_property(host, tick.level, tick.pos, "lit", lit(step.operating));
    }

    fn relay(&self, host: &mut dyn ServerHost, tick: &Tick, data: &mut Compound) {
        let active = tick.primary_charge() > 0;
        if active {
            tick.publish(Source::Relay { rate: RELAY_RATE });
            if tick.now % 200 == 0 {
                tick.sound(host, "sandstorm:block.wpt_relay.hum", 0.15, 1.0);
            }
            if tick.now % 10 == 0 {
                tick.particles(host, self.effects.spark, 0.95, 2);
            }
        } else {
            energy_grid::grid().remove(tick.dim, tick.pos);
        }
        nbt::write(data, "active", i64::from(active));
        nbt::set_property(host, tick.level, tick.pos, "active", lit(active));
    }

    fn reactor(&self, host: &mut dyn ServerHost, tick: &Tick, data: &mut Compound, items: &mut [Option<ItemStack>]) {
        let mut burn = nbt::read(data, "burn_time", 0);
        if burn <= 0 && nbt::item_id(host, &items[0]).as_deref() == Some("minecraft:nether_star") {
            nbt::take_one(&mut items[0]);
            burn = rules::REACTOR_TICKS_PER_STAR;
        }
        let mut energy = nbt::read(data, ENERGY, 0);
        if burn > 0 {
            burn -= 1;
            energy = nbt::receive(
                energy,
                rules::REACTOR_CAPACITY,
                rules::REACTOR_MAX_TRANSFER,
                rules::REACTOR_GENERATION,
            );
        }
        if burn > 0 || energy > 0 {
            tick.publish(Source::Relay { rate: REACTOR_BROADCAST_RATE });
        } else {
            energy_grid::grid().remove(tick.dim, tick.pos);
        }
        for pos in nbt::neighbors(tick.pos) {
            if energy <= 0 {
                break;
            }
            let block = tick.level.block(host, pos);
            let Some((_, capacity, rate)) = self.keys.buffers.iter().find(|(key, ..)| Some(*key) == block) else {
                continue;
            };
            let Some(held) = nbt::neighbor_energy(host, tick.level, pos, ENERGY) else {
                continue;
            };
            let room = nbt::receive(
                held,
                *capacity,
                *rate,
                energy.min(rules::REACTOR_MAX_TRANSFER),
            );
            if room > held && nbt::set_neighbor_energy(host, tick.level, pos, ENERGY, room) {
                energy -= room - held;
            }
        }
        nbt::write(data, "burn_time", burn);
        nbt::write(data, ENERGY, energy);
        nbt::set_property(host, tick.level, tick.pos, "lit", lit(burn > 0));
    }

    fn turn_crank(&self, host: &mut dyn ServerHost, pos: [i32; 3], player: u128) {
        let Some(tick) = context(host, pos) else {
            return;
        };
        let stage = tick
            .level
            .block_property(host, pos, "stage")
            .and_then(|stage| stage.parse::<i32>().ok())
            .unwrap_or(0);
        let next = (stage + 1) % 4;
        host.set_block_property(pos, "stage", &next.to_string());
        host.set_block_property(pos, "active", "true");
        tick.sound(host, "minecraft:block.lever.click", 0.8, 0.95 + next as f32 * 0.1);
        tick.sound(host, "minecraft:block.copper_door.open", 0.35, 1.4 + next as f32 * 0.1);
        tick.particles(host, self.effects.spark, 0.85, 6);
        tick.particles(host, self.effects.smoke, 0.8, 2);
        if let Some(player) = host.player(player) {
            energy_suit::charge(host, player, rules::CRANK_ENERGY);
        }
        let Some(entity) = host.block_entity(tick.level, pos) else {
            return;
        };
        let mut data = entity.data(host).unwrap_or_default();
        let active = (nbt::read(&data, "active_ticks", 0) + rules::CRANK_TICKS).min(rules::CRANK_MAX_TICKS);
        let energy = nbt::receive(
            nbt::read(&data, ENERGY, 0),
            rules::CRANK_CAPACITY,
            rules::CRANK_MAX_RECEIVE,
            rules::CRANK_ENERGY,
        );
        data.clear();
        nbt::write(&mut data, "active_ticks", active);
        nbt::write(&mut data, ENERGY, energy);
        let _ = entity.merge_data(host, data);
    }

    fn report_receiver(&self, host: &mut dyn ServerHost, pos: [i32; 3], player: u128) {
        let Some(tick) = context(host, pos) else {
            return;
        };
        let Some(block) = tick.level.block(host, pos) else {
            return;
        };
        let Some(index) = self.keys.receivers.iter().position(|key| *key == block) else {
            return;
        };
        let Some(player) = host.player(player) else {
            return;
        };
        let tier = index as i32 + 1;
        let data = host.block_entity(tick.level, pos).and_then(|entity| entity.data(host)).unwrap_or_default();
        let darken = tick.level.get_sky_darken(host).unwrap_or(15);
        let lens = nbt::read(&data, "refraction_lens", 0) != 0;
        let weather = rules::solar_weather(event_weather::intensity(), lens);
        let sky = tick.can_see_sky(host);
        let charger = WirelessCharger::new(tier);
        let day = darken < 4;
        let status = if sky && day {
            "message.sandstorm.wireless_solar_receiver.active"
        } else {
            "message.sandstorm.wireless_solar_receiver.inactive"
        };
        let radius = charger.calculate_effective_radius(sky, day, darken, weather);
        let line = Text::translate(
            "message.sandstorm.wireless_solar_receiver.telemetry",
            vec![
                Text::literal(tier.to_string()),
                Text::translate(status, Vec::new()),
                Text::literal(format!("{radius:.1}")),
                Text::literal(charger.calculate_transfer_rate(sky, day, darken, weather).to_string()),
                Text::literal(nbt::read(&data, ENERGY, 0).to_string()),
                Text::literal(capacity_for_tier(tier).to_string()),
            ],
        );
        let _ = player.action_bar(host, line);
    }

    fn install_lens(&self, host: &mut dyn ServerHost, pos: [i32; 3], player: u128, hand: ItemPlace, lens: ItemKey) -> bool {
        let Some(tick) = context(host, pos) else {
            return false;
        };
        let Some(entity) = host.block_entity(tick.level, pos) else {
            return false;
        };
        if entity.data(host).is_some_and(|data| nbt::read(&data, "refraction_lens", 0) != 0) {
            return false;
        }
        let creative = host.player(player).and_then(|player| player.is_creative(host)).unwrap_or(false);
        if !creative {
            let Some(stack) = ItemStack::new(lens, 1) else {
                return false;
            };
            let resource = ItemResource::of(&stack);
            let taken = host.transaction(|host, tx| {
                if hand.extract(host, tx, &resource, 1) == 1 { Ok(()) } else { Err(()) }
            });
            if taken.is_err() {
                return false;
            }
        }
        let mut data = Compound::new();
        nbt::write(&mut data, "refraction_lens", 1);
        let _ = entity.merge_data(host, data);
        tick.sound(host, "minecraft:block.beacon.activate", 1.0, 1.3);
        if let Some(player) = host.player(player) {
            let line = Text::translate("message.sandstorm.advanced_lens_installed_receiver", Vec::new());
            let _ = player.action_bar(host, line);
        }
        true
    }

    fn pour_lava(&self, host: &mut dyn ServerHost, pos: [i32; 3], player: u128, hand: ItemPlace) -> bool {
        let Some(tick) = context(host, pos) else {
            return false;
        };
        let Some(entity) = host.block_entity(tick.level, pos) else {
            return false;
        };
        let lava = entity.data(host).map_or(0, |data| nbt::read(&data, "lava_amount", 0));
        let Some(player) = host.player(player) else {
            return false;
        };
        if lava + 1000 > rules::THERMAL_MAX_LAVA {
            let line = Text::translate("message.sandstorm.thermal_generator.tank_full", Vec::new());
            let _ = player.action_bar(host, line);
            return true;
        }
        if !player.is_creative(host).unwrap_or(false) {
            let Some(bucket) = nbt::item_key(host, "minecraft:bucket").and_then(|key| ItemStack::new(key, 1)) else {
                return false;
            };
            let resource = ItemResource::of(&bucket);
            let swapped = host.transaction(|host, tx| {
                if hand.exchange(host, tx, &resource, 1) == 1 { Ok(()) } else { Err(()) }
            });
            if swapped.is_err() {
                return false;
            }
        }
        let mut data = Compound::new();
        nbt::write(&mut data, "lava_amount", lava + 1000);
        let _ = entity.merge_data(host, data);
        tick.sound(host, "minecraft:item.bucket.empty_lava", 1.0, 1.0);
        let line = Text::translate(
            "message.sandstorm.thermal_generator.lava_added",
            vec![
                Text::literal((lava + 1000).to_string()),
                Text::literal(rules::THERMAL_MAX_LAVA.to_string()),
            ],
        );
        let _ = player.action_bar(host, line);
        true
    }
}

fn deposit(host: &dyn ServerHost, outputs: &mut [Option<ItemStack>], item: &str, count: u32) {
    for slot in outputs {
        if nbt::put(host, slot, item, count) {
            return;
        }
    }
}

#[mod_api::horizon_part]
impl BlockPart for EnergyPart {
    fn use_without_item(&self, host: &mut dyn ServerHost, event: &mut UseWithoutItemEvent<'_>) -> Option<InteractionResult> {
        let click = event.click;
        if !matches!(self.kind, Kind::Crank | Kind::Receiver) {
            return None;
        }
        if click.side == LogicalSide::Server {
            match self.kind {
                Kind::Crank => self.turn_crank(host, click.pos, click.player),
                _ => self.report_receiver(host, click.pos, click.player),
            }
        }
        Some(InteractionResult::Success)
    }

    fn use_item_on(&self, host: &mut dyn ServerHost, event: &mut UseItemOnEvent<'_>) -> Option<InteractionResult> {
        let click = event.click;
        let held = click.stack.map(|stack| (stack.item(), stack.item().id(host)));
        let hand = ItemPlace::PlayerHand { player: click.player, hand: click.hand };
        let server = click.side == LogicalSide::Server;
        match (self.kind, held) {
            (Kind::Thermal, Some((_, item))) if item == "minecraft:lava_bucket" => {
                if server && !self.pour_lava(host, click.pos, click.player, hand) {
                    return None;
                }
                Some(InteractionResult::Success)
            }
            (Kind::Receiver, Some((lens, item))) if item == "sandstorm:advanced_refraction_lens" => {
                if server && !self.install_lens(host, click.pos, click.player, hand, lens) {
                    return None;
                }
                Some(InteractionResult::Success)
            }
            (Kind::Crank, _) => {
                if server {
                    self.turn_crank(host, click.pos, click.player);
                }
                Some(InteractionResult::Success)
            }
            _ => None,
        }
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for EnergyPart {
    fn can_place_item(&self, event: &mut CanPlaceItemEvent<'_>) -> Option<bool> {
        container(self.kind)?;
        let slot = event.slot as usize;
        let item = ALLOWED.get().is_some_and(|allowed| {
            allowed.iter().any(|(kind, index, key)| *kind == self.kind && *index == slot && *key == event.stack.item())
        });
        Some(item)
    }

    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        let path = event.block.strip_prefix("sandstorm:");
        if path.is_some_and(|path| self.kind.blocks().contains(&path)) {
            event.ticks = true;
        }
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let Some(tick) = context(host, event.pos) else {
            return;
        };
        let fields = &mut *event.entity;
        let needed = container(self.kind).map_or(0, |container| container.slots);
        if fields.items.len() < needed {
            return;
        }
        let data = &mut fields.nbt;
        let items = &mut fields.items;
        match self.kind {
            Kind::Thermal => self.thermal(host, &tick, data, items),
            Kind::BasicThermal => self.basic_thermal(host, &tick, data, items),
            Kind::Crank => self.crank(host, &tick, data),
            Kind::Accumulator => self.accumulator(host, &tick, data, items),
            Kind::Receiver => self.receiver(host, &tick, data),
            Kind::Turbine => self.turbine(host, &tick, data),
            Kind::Exchanger => self.exchanger(host, &tick, data, items),
            Kind::Borehole => self.borehole(host, &tick, data, items),
            Kind::Litho => self.litho(host, &tick, data, items),
            Kind::Relay => self.relay(host, &tick, data),
            Kind::Reactor => self.reactor(host, &tick, data, items),
        }
    }

    fn pre_remove_side_effects(&self, _: &mut dyn LevelRandomHost, event: &mut PreRemoveSideEffectsEvent<'_>) {
        if self.kind == Kind::Receiver && nbt::read(&event.entity.nbt, "refraction_lens", 0) != 0 {
            if let Some(lens) = LENS.get().and_then(|key| ItemStack::new(*key, 1)) {
                event.drops.push(lens);
            }
        }
    }
}

const PROCESSING_MACHINES: [(&str, i32); 7] = [
    ("electric_arc_furnace", DEFAULT_MAX_ENERGY),
    ("auto_assembly_line", DEFAULT_MAX_ENERGY),
    ("bioreactor_vat", DEFAULT_MAX_ENERGY),
    ("atmospheric_carbon_extractor", DEFAULT_MAX_ENERGY),
    ("molecular_modifier", DEFAULT_MAX_ENERGY),
    ("sand_suction_quarry", QUARRY_CAPACITY),
    ("deep_core_drill", DRILL_CAPACITY),
];

struct MachinePowerPart {
    capacity: i32,
    accumulator: Option<BlockKey>,
}

#[mod_api::horizon_part]
impl BlockPart for MachinePowerPart {}

#[mod_api::horizon_part]
impl BlockEntityPart for MachinePowerPart {
    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let Some(tick) = context(host, event.pos) else {
            return;
        };
        let capacity = i64::from(self.capacity);
        let before = nbt::read(&event.entity.nbt, ENERGY, 0);
        let mut energy = rules::absorb_broadcast(before, capacity, tick.wpt_charge(), rules::MACHINE_WPT_FACTOR, i64::MAX);
        let drains = self.accumulator.map_or_else(Vec::new, |_| nbt::neighbors(tick.pos).to_vec());
        for pos in drains {
            if energy >= capacity {
                break;
            }
            if tick.level.block(host, pos) != self.accumulator {
                continue;
            }
            let Some(held) = nbt::neighbor_energy(host, tick.level, pos, ACCUMULATOR_ENERGY) else {
                continue;
            };
            let drain = (capacity - energy).min(rules::MACHINE_DRAIN_PER_TICK).min(held);
            if drain > 0 && nbt::set_neighbor_energy(host, tick.level, pos, ACCUMULATOR_ENERGY, held - drain) {
                energy += drain;
            }
        }
        if energy != before {
            nbt::write(&mut event.entity.nbt, ENERGY, energy);
        }
    }
}

static ALLOWED: std::sync::OnceLock<Vec<(Kind, usize, ItemKey)>> = std::sync::OnceLock::new();
static LENS: std::sync::OnceLock<ItemKey> = std::sync::OnceLock::new();

const SLOT_ITEMS: [&str; 11] = [
    "minecraft:lava_bucket",
    "minecraft:water_bucket",
    "minecraft:redstone",
    "minecraft:redstone_block",
    "minecraft:nether_star",
    "sandstorm:thermal_radiator_fin",
    "sandstorm:superheated_lithium_capsule",
    "sandstorm:geothermal_core_drill_bit",
    "sandstorm:raw_lithium_salts",
    "sandstorm:bio_coolant_canister",
    "sandstorm:empty_cartridge",
];

fn basic_fuels() -> [&'static str; 8] {
    [
        "minecraft:coal",
        "minecraft:charcoal",
        "minecraft:coal_block",
        "minecraft:stick",
        "minecraft:lava_bucket",
        "minecraft:oak_log",
        "minecraft:oak_planks",
        "minecraft:spruce_planks",
    ]
}

pub fn register(r: &mut dyn Registrar) {
    let block = |r: &mut dyn Registrar, name: &str| r.block_key(&format!("sandstorm:{name}"));
    let keys = Keys {
        accumulator: block(r, Kind::Accumulator.name()),
        buffers: [
            (block(r, Kind::Thermal.name()), rules::THERMAL_CAPACITY, rules::THERMAL_MAX_TRANSFER),
            (block(r, "amniotic_incubator"), 250_000, 2500),
            (block(r, "cryogenic_atmospheric_chiller"), 500_000, 5000),
        ],
        machines: MACHINE_BLOCKS.map(|name| block(r, name)),
        receivers: RECEIVER_BLOCKS.map(|name| block(r, name)),
    };
    let effects = Effects {
        cloud: r.particle_key("minecraft:cloud"),
        smoke: r.particle_key("minecraft:smoke"),
        spark: r.particle_key("minecraft:electric_spark"),
        campfire: r.particle_key("minecraft:campfire_cosy_smoke"),
        lava: r.particle_key("minecraft:lava"),
        soul: r.particle_key("minecraft:soul_fire_flame"),
    };
    let _ = LENS.set(r.item_key("sandstorm:advanced_refraction_lens"));
    let mut allowed = Vec::new();
    for kind in Kind::ALL {
        let blocks = kind.blocks();
        let entity = r.block_entity_type(kind.name()).blocks(&blocks).build();
        r.block_entity_part(&entity, EnergyPart { kind, keys, effects })
            .expect("native energy block entity");
        for name in blocks {
            let key = block(r, name);
            let Some(container) = container(kind) else {
                continue;
            };
            for slot in &container.inputs {
                if kind == Kind::BasicThermal {
                    for item in basic_fuels() {
                        allowed.push((kind, *slot, r.item_key(item)));
                    }
                }
                for item in SLOT_ITEMS.into_iter().filter(|item| accepts(kind, *slot, item)) {
                    allowed.push((kind, *slot, r.item_key(item)));
                }
            }
            r.block_container(&key, container);
        }
    }
    let _ = ALLOWED.set(allowed);
    let own = MACHINE_BLOCKS.map(|name| (name, DEFAULT_MAX_ENERGY, Some(keys.accumulator)));
    let processing = PROCESSING_MACHINES.map(|(name, capacity)| (name, capacity, None));
    for (name, capacity, accumulator) in own.into_iter().chain(processing) {
        let entity = r.block_entity_type_key(&format!("sandstorm:{name}"));
        r.block_entity_part(&entity, MachinePowerPart { capacity, accumulator })
            .expect("native machine power intake");
    }
}

#[cfg(test)]
mod energy_parts_rules {
    use super::*;

    #[test]
    fn every_energy_block_ships_a_block_definition() {
        for kind in Kind::ALL {
            for name in kind.blocks() {
                let path = format!("{}/data/sandstorm/horizon/block/{name}.json", env!("CARGO_MANIFEST_DIR"));
                assert!(std::path::Path::new(&path).is_file(), "{name}");
            }
        }
    }

    #[test]
    fn containers_keep_faces_and_slots_in_range() {
        for kind in Kind::ALL {
            let Some(container) = container(kind) else {
                continue;
            };
            let used = container.faces.iter().flatten().chain(&container.inputs).chain(&container.outputs);
            assert!(used.into_iter().all(|slot| *slot < container.slots), "{kind:?}");
        }
    }

    #[test]
    fn every_filtered_input_item_is_registered_for_hoppers() {
        for kind in Kind::ALL.into_iter().filter(|kind| *kind != Kind::BasicThermal) {
            let Some(container) = container(kind) else {
                continue;
            };
            for slot in container.inputs {
                assert!(SLOT_ITEMS.iter().any(|item| accepts(kind, slot, item)), "{kind:?} {slot}");
            }
        }
    }
}
