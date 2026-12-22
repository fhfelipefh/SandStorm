use crate::geothermal::{borehole, exchanger, litho};
use crate::machine::fuel_energy;
use crate::wireless::WirelessCharger;

pub const ACCUMULATOR_CAPACITY: i64 = 500_000;
pub const ACCUMULATOR_CHARGE_PER_TICK: i64 = 250;
pub const ACCUMULATOR_DRAIN_PER_TICK: i64 = 50;
pub const TURBINE_CAPACITY: i64 = 25_000;
pub const TURBINE_MAX_RECEIVE: i64 = 0;
pub const TURBINE_MAX_EXTRACT: i64 = 250;
pub const TURBINE_BASE_GENERATION: i64 = 12;
pub const CRANK_CAPACITY: i64 = 5000;
pub const CRANK_MAX_RECEIVE: i64 = 0;
pub const CRANK_MAX_EXTRACT: i64 = 100;
pub const CRANK_ENERGY: i64 = 40;
pub const CRANK_TICKS: i64 = 40;
pub const CRANK_MAX_TICKS: i64 = 200;
pub const BASIC_MAX_RECEIVE: i64 = 0;
pub const BASIC_GENERATION: i64 = 16;
pub const THERMAL_CAPACITY: i64 = 100_000;
pub const THERMAL_MAX_TRANSFER: i64 = 500;
pub const THERMAL_GENERATION: i64 = 60;
pub const THERMAL_MAX_LAVA: i64 = 4000;
pub const REACTOR_CAPACITY: i64 = 100_000_000;
pub const REACTOR_GENERATION: i64 = 25_000;
pub const REACTOR_MAX_TRANSFER: i64 = 100_000;
pub const REACTOR_TICKS_PER_STAR: i64 = 72_000;
pub const MACHINE_DRAIN_PER_TICK: i64 = 500;
pub const MACHINE_WPT_FACTOR: i64 = 15;
pub const LENS_MINIMUM_WEATHER: f64 = 0.40;

pub fn solar_weather(sandstorm_intensity: f64, lens: bool) -> f64 {
    let weather = (1.0 - sandstorm_intensity * 0.85).clamp(0.15, 1.0);
    if lens { weather.max(LENS_MINIMUM_WEATHER) } else { weather }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SolarReading {
    pub radius: f64,
    pub rate: i64,
    pub drain: i64,
}

pub fn solar_broadcast(tier: i32, can_see_sky: bool, darken: i32, weather: f64, stored: i64) -> SolarReading {
    let charger = WirelessCharger::new(tier);
    let is_day = darken < 4;
    let rate = charger.calculate_transfer_rate(can_see_sky, is_day, darken, weather);
    if rate <= 0 && stored > 0 {
        let night = stored.min(charger.base_transfer_rate() / 2);
        return SolarReading { radius: charger.base_radius(), rate: night, drain: night };
    }
    let radius = charger.calculate_effective_radius(can_see_sky, is_day, darken, weather);
    SolarReading { radius, rate, drain: 0 }
}

pub fn turbine_generation(can_see_sky: bool, y: i32, thundering: bool, sandstorm_intensity: f64) -> i64 {
    if !can_see_sky {
        return 0;
    }
    let mut rate = TURBINE_BASE_GENERATION + i64::from(((y - 64) / 4).clamp(0, 18));
    if thundering {
        rate += 25;
    }
    if sandstorm_intensity > 0.001 {
        rate += 40 + (sandstorm_intensity * 50.0) as i64;
    }
    rate
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Accumulator {
    pub stored: i64,
    pub charging: bool,
    pub discharging: bool,
}

pub fn accumulator_step(stored: i64, capacity: i64, mode: i64, primary_charge: i64) -> Accumulator {
    let charges = mode == 0 || mode == 1;
    if charges && primary_charge > 0 && stored < capacity {
        let added = ACCUMULATOR_CHARGE_PER_TICK.min(primary_charge * 5).max(1);
        return Accumulator { stored: capacity.min(stored + added), charging: true, discharging: false };
    }
    let drains = (mode == 0 && primary_charge == 0) || mode == 2;
    if drains && stored > 0 {
        let stored = (stored - ACCUMULATOR_DRAIN_PER_TICK).max(0);
        return Accumulator { stored, charging: false, discharging: true };
    }
    Accumulator { stored, charging: false, discharging: false }
}

pub fn charge_level(stored: i64, capacity: i64) -> i64 {
    ((stored as f64 / capacity.max(1) as f64) * 4.0).round().clamp(0.0, 4.0) as i64
}

pub fn absorb_fuel_item(stored: i64, capacity: i64, item: &str) -> Option<i64> {
    let fuel = i64::from(fuel_energy(item));
    (fuel > 0 && stored + fuel <= capacity).then(|| stored + fuel)
}

pub fn absorb_broadcast(stored: i64, capacity: i64, charge: i64, factor: i64, limit: i64) -> i64 {
    if charge <= 0 || stored >= capacity {
        return stored;
    }
    capacity.min(stored + limit.min(charge * factor).max(1))
}

pub fn exchanger_rate(core: Option<&str>) -> i64 {
    match core {
        Some("sandstorm:superheated_lithium_capsule") => exchanger::LITHIUM_GEN_RATE,
        Some("sandstorm:thermal_radiator_fin") => exchanger::FIN_GEN_RATE,
        _ => exchanger::BASE_GEN_RATE,
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Exchange {
    pub stored: i64,
    pub water: i64,
    pub rate: i64,
    pub pressure: i64,
    pub operating: bool,
}

pub fn exchanger_step(stored: i64, water: i64, pressure: i64, core: Option<&str>) -> Exchange {
    if water > 0 && stored < exchanger::MAX_ENERGY {
        let rate = exchanger_rate(core);
        return Exchange {
            stored: exchanger::MAX_ENERGY.min(stored + rate),
            water: (water - 5).max(0),
            rate,
            pressure: (rate * 100 / exchanger::LITHIUM_GEN_RATE).min(100),
            operating: true,
        };
    }
    Exchange { stored, water, rate: 0, pressure: (pressure - 2).max(0), operating: false }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Drill {
    pub stored: i64,
    pub progress: i64,
    pub fluid: i64,
    pub temperature: i64,
    pub pressure: i64,
    pub operating: bool,
    pub cycle: bool,
}

#[derive(Clone, Copy, Debug)]
pub struct DrillInput {
    pub stored: i64,
    pub progress: i64,
    pub fluid: i64,
    pub temperature: i64,
    pub pressure: i64,
    pub y: i32,
    pub depth: i64,
}

pub fn borehole_step(input: DrillInput, has_bit: bool, has_room: bool) -> Drill {
    let DrillInput { mut stored, mut progress, mut fluid, mut temperature, mut pressure, y, depth } = input;
    let operating = has_bit && stored >= borehole::ENERGY_COST_PER_TICK && has_room;
    let mut cycle = false;
    if operating {
        stored -= borehole::ENERGY_COST_PER_TICK;
        progress += 1;
        if fluid >= 2 {
            fluid -= 2;
        }
        let dug = i64::from(y) - depth;
        if temperature < 1800 {
            temperature = (300 + dug * 15).min(1800);
        }
        pressure = (1 + dug / 10).min(12);
        if progress >= borehole::CYCLE_TICKS {
            progress = 0;
            cycle = true;
        }
    } else {
        progress = (progress - 1).max(0);
        if temperature > 300 {
            temperature = (temperature - 2).max(300);
        }
    }
    Drill { stored, progress, fluid, temperature, pressure, operating, cycle }
}

pub fn mantle_mineral(roll: i32, extra: i32) -> (&'static str, u32) {
    let extra = extra.max(0) as u32;
    match roll {
        ..45 => ("sandstorm:raw_lithium_salts", 2 + extra % 3),
        45..70 => ("sandstorm:piezo_quartz_shard", 1 + extra % 2),
        70..85 => ("sandstorm:raw_silicon", 2),
        85..95 => ("sandstorm:scrap_metal", 1 + extra % 2),
        _ => ("minecraft:diamond", 1),
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Extraction {
    pub stored: i64,
    pub progress: i64,
    pub concentration: i64,
    pub operating: bool,
    pub cycle: bool,
}

pub fn litho_step(stored: i64, progress: i64, concentration: i64, ready: bool) -> Extraction {
    if ready && stored >= litho::ENERGY_COST_PER_TICK {
        let next = progress + 1;
        let cycle = next >= litho::CYCLE_TICKS;
        return Extraction {
            stored: stored - litho::ENERGY_COST_PER_TICK,
            progress: if cycle { 0 } else { next },
            concentration: (next * 100 / litho::CYCLE_TICKS).min(100),
            operating: true,
            cycle,
        };
    }
    if progress > 0 {
        let next = progress - 1;
        let concentration = (next * 100 / litho::CYCLE_TICKS).max(0);
        return Extraction { stored, progress: next, concentration, operating: false, cycle: false };
    }
    Extraction { stored, progress, concentration, operating: false, cycle: false }
}

#[cfg(test)]
mod energy_machines_rules {
    use super::*;

    #[test]
    fn sandstorms_dim_solar_and_the_lens_keeps_a_floor() {
        assert_eq!(solar_weather(0.0, false), 1.0);
        assert!((solar_weather(1.0, false) - 0.15).abs() < 1e-9);
        assert_eq!(solar_weather(1.0, true), 0.40);
    }

    #[test]
    fn receivers_fall_back_to_their_buffer_at_night() {
        let day = solar_broadcast(1, true, 0, 1.0, 0);
        assert_eq!(day, SolarReading { radius: 24.0, rate: 50, drain: 0 });
        let night = solar_broadcast(2, true, 11, 1.0, 1000);
        assert_eq!(night, SolarReading { radius: 36.0, rate: 50, drain: 50 });
        assert_eq!(solar_broadcast(1, true, 11, 1.0, 7).drain, 7);
        assert_eq!(solar_broadcast(1, false, 0, 1.0, 0).rate, 0);
    }

    #[test]
    fn the_turbine_adds_altitude_thunder_and_storm_bonuses() {
        assert_eq!(turbine_generation(false, 200, true, 1.0), 0);
        assert_eq!(turbine_generation(true, 64, false, 0.0), 12);
        assert_eq!(turbine_generation(true, 300, false, 0.0), 30);
        assert_eq!(turbine_generation(true, 0, true, 0.0), 37);
        assert_eq!(turbine_generation(true, 64, false, 1.0), 102);
    }

    #[test]
    fn accumulator_modes_match_java() {
        assert_eq!(accumulator_step(0, 500_000, 0, 60).stored, 250);
        assert_eq!(accumulator_step(0, 500_000, 0, 16).stored, 80);
        assert_eq!(accumulator_step(100, 500_000, 0, 0), Accumulator { stored: 50, charging: false, discharging: true });
        assert_eq!(accumulator_step(100, 500_000, 1, 0).stored, 100);
        assert_eq!(accumulator_step(30, 500_000, 2, 60).stored, 0);
        assert_eq!(charge_level(250_000, 500_000), 2);
        assert_eq!(charge_level(500_000, 500_000), 4);
    }

    #[test]
    fn fuel_only_enters_when_it_fits() {
        assert_eq!(absorb_fuel_item(0, 1000, "minecraft:redstone"), Some(400));
        assert_eq!(absorb_fuel_item(700, 1000, "minecraft:redstone"), None);
        assert_eq!(absorb_fuel_item(0, 1000, "minecraft:dirt"), None);
        assert_eq!(absorb_broadcast(0, 10_000, 60, MACHINE_WPT_FACTOR, i64::MAX), 900);
        assert_eq!(absorb_broadcast(0, 500_000, 500, 10, 1000), 1000);
        assert_eq!(absorb_broadcast(10, 10, 60, 10, 1000), 10);
    }

    #[test]
    fn the_exchanger_burns_water_and_scales_with_its_core() {
        let base = exchanger_step(0, 8, 0, None);
        assert_eq!((base.stored, base.water, base.pressure), (2500, 3, 25));
        let lithium = exchanger_step(995_000, 3, 0, Some("sandstorm:superheated_lithium_capsule"));
        assert_eq!((lithium.stored, lithium.water, lithium.pressure), (1_000_000, 0, 100));
        let dry = exchanger_step(10, 0, 25, None);
        assert_eq!((dry.operating, dry.pressure, dry.rate), (false, 23, 0));
    }

    #[test]
    fn the_borehole_needs_a_bit_power_and_room() {
        let input = DrillInput { stored: 500_000, progress: 99, fluid: 10, temperature: 300, pressure: 1, y: 64, depth: 44 };
        let drill = borehole_step(input, true, true);
        assert_eq!((drill.stored, drill.progress, drill.fluid, drill.cycle), (499_750, 0, 8, true));
        assert_eq!((drill.temperature, drill.pressure), (600, 3));
        for (bit, room) in [(false, true), (true, false)] {
            assert!(!borehole_step(input, bit, room).operating);
        }
        assert!(!borehole_step(DrillInput { stored: 249, ..input }, true, true).operating);
    }

    #[test]
    fn mantle_rolls_cover_the_java_table() {
        assert_eq!(mantle_mineral(0, 2), ("sandstorm:raw_lithium_salts", 4));
        assert_eq!(mantle_mineral(45, 1), ("sandstorm:piezo_quartz_shard", 2));
        assert_eq!(mantle_mineral(84, 1), ("sandstorm:raw_silicon", 2));
        assert_eq!(mantle_mineral(94, 0), ("sandstorm:scrap_metal", 1));
        assert_eq!(mantle_mineral(99, 0), ("minecraft:diamond", 1));
    }

    #[test]
    fn litho_extraction_completes_and_decays() {
        let done = litho_step(1000, 119, 99, true);
        assert_eq!((done.stored, done.progress, done.concentration, done.cycle), (850, 0, 100, true));
        let idle = litho_step(1000, 60, 50, false);
        assert_eq!((idle.progress, idle.concentration, idle.operating), (59, 49, false));
        assert!(!litho_step(149, 0, 0, true).operating);
    }
}
