use crate::thermal_generator::{BASIC_EFFECTIVE_RADIUS, BASIC_TRANSFER_RATE_PER_TICK};
use std::collections::HashMap;
use std::sync::{LazyLock, Mutex, MutexGuard};

pub const THERMAL_RADIUS: f64 = 32.0;
pub const THERMAL_RATE: i64 = 60;
pub const CRANK_RADIUS: f64 = 8.0;
pub const CRANK_RATE: i64 = 20;
pub const ACCUMULATOR_RADIUS: f64 = 48.0;
pub const ACCUMULATOR_RATE: i64 = 120;
pub const EXCHANGER_RADIUS: f64 = 64.0;
pub const EXCHANGER_MAX_TRANSFER: i64 = 500;
pub const RELAY_RADIUS: f64 = 128.0;
pub const RELAY_RATE: i64 = 100;
pub const REACTOR_BROADCAST_RATE: i64 = 10_000;
pub const ENTRY_LIFETIME: i64 = 40;
const PRUNE_INTERVAL: i64 = 200;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Source {
    Thermal { burning: bool },
    BasicThermal { burning: bool },
    Crank { active: bool },
    Accumulator { discharging: bool, stored: i64 },
    Exchanger { rate: i64 },
    Receiver { radius: f64, rate: i64 },
    Relay { rate: i64 },
}

impl Source {
    pub fn reach(self) -> Option<(f64, i64)> {
        match self {
            Source::Thermal { burning: true } => Some((THERMAL_RADIUS, THERMAL_RATE)),
            Source::BasicThermal { burning: true } => Some((BASIC_EFFECTIVE_RADIUS, BASIC_TRANSFER_RATE_PER_TICK)),
            Source::Crank { active: true } => Some((CRANK_RADIUS, CRANK_RATE)),
            Source::Accumulator { discharging: true, stored, .. } if stored > 0 => {
                Some((ACCUMULATOR_RADIUS, ACCUMULATOR_RATE))
            }
            Source::Exchanger { rate } if rate > 0 => {
                Some((EXCHANGER_RADIUS, EXCHANGER_MAX_TRANSFER.min(rate / 10)))
            }
            Source::Receiver { radius, rate } if radius > 0.0 && rate > 0 => Some((radius, rate)),
            Source::Relay { rate } if rate > 0 => Some((RELAY_RADIUS, rate)),
            _ => None,
        }
    }

    pub fn is_relay(self) -> bool {
        matches!(self, Source::Relay { .. })
    }
}

#[derive(Debug, Default, PartialEq)]
pub struct Census {
    pub receivers: Vec<[i32; 3]>,
    pub thermal: i64,
    pub exchangers: i64,
    pub exchanger_rate: i64,
    pub relays: i64,
    pub accumulators: i64,
    pub discharging: i64,
    pub stored: i64,
}

struct Entry {
    source: Source,
    seen: i64,
}

#[derive(Default)]
pub struct Grid {
    entries: HashMap<(String, [i32; 3]), Entry>,
}

fn distance_sq(a: [i32; 3], b: [i32; 3]) -> f64 {
    (0..3).map(|axis| f64::from(a[axis] - b[axis]).powi(2)).sum()
}

impl Grid {
    pub fn publish(&mut self, dim: &str, pos: [i32; 3], source: Source, now: i64) {
        if now % PRUNE_INTERVAL == 0 {
            self.prune(now);
        }
        self.entries.insert((dim.to_owned(), pos), Entry { source, seen: now });
    }

    pub fn remove(&mut self, dim: &str, pos: [i32; 3]) {
        self.entries.remove(&(dim.to_owned(), pos));
    }

    fn prune(&mut self, now: i64) {
        self.entries.retain(|_, entry| alive(entry.seen, now));
    }

    fn charge(&self, dim: &str, pos: [i32; 3], now: i64, relays: bool) -> i64 {
        self.entries
            .iter()
            .filter(|((d, _), entry)| d == dim && alive(entry.seen, now) && (relays || !entry.source.is_relay()))
            .filter_map(|((_, at), entry)| {
                entry.source.reach().filter(|(radius, _)| distance_sq(pos, *at) <= radius * radius)
            })
            .map(|(_, rate)| rate)
            .max()
            .unwrap_or(0)
    }

    pub fn census(&self, dim: &str, now: i64) -> Census {
        let mut census = Census::default();
        for ((d, pos), entry) in &self.entries {
            if d != dim || !alive(entry.seen, now) {
                continue;
            }
            match entry.source {
                Source::Thermal { burning } => census.thermal += i64::from(burning),
                Source::Exchanger { rate } if rate > 0 => {
                    census.exchangers += 1;
                    census.exchanger_rate += rate;
                }
                Source::Receiver { .. } => census.receivers.push(*pos),
                Source::Relay { .. } => census.relays += 1,
                Source::Accumulator { discharging, stored } => {
                    census.accumulators += 1;
                    census.discharging += i64::from(discharging);
                    census.stored += stored;
                }
                _ => {}
            }
        }
        census
    }

    pub fn accumulator_charge(&self, dim: &str, pos: [i32; 3], now: i64) -> i64 {
        let reaches = self.entries.iter().any(|((d, at), entry)| {
            d == dim
                && alive(entry.seen, now)
                && matches!(entry.source, Source::Accumulator { .. })
                && entry.source.reach().is_some_and(|(radius, _)| distance_sq(pos, *at) <= radius * radius)
        });
        if reaches { ACCUMULATOR_RATE } else { 0 }
    }

    pub fn primary_charge(&self, dim: &str, pos: [i32; 3], now: i64) -> i64 {
        self.charge(dim, pos, now, false)
    }

    pub fn wpt_charge(&self, dim: &str, pos: [i32; 3], now: i64) -> i64 {
        self.charge(dim, pos, now, true)
    }
}

fn alive(seen: i64, now: i64) -> bool {
    (0..=ENTRY_LIFETIME).contains(&(now - seen))
}

static GRID: LazyLock<Mutex<Grid>> = LazyLock::new(Mutex::default);
pub fn grid() -> MutexGuard<'static, Grid> {
    GRID.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
}

#[cfg(test)]
mod energy_grid_rules {
    use super::*;

    const DIM: &str = "minecraft:overworld";

    #[test]
    fn each_source_covers_exactly_its_java_radius() {
        let cases = [
            (Source::Thermal { burning: true }, 32, 60),
            (Source::BasicThermal { burning: true }, 4, 16),
            (Source::Crank { active: true }, 8, 20),
            (Source::Accumulator { discharging: true, stored: 1 }, 48, 120),
            (Source::Exchanger { rate: 2500 }, 64, 250),
            (Source::Exchanger { rate: 10_000 }, 64, 500),
            (Source::Relay { rate: RELAY_RATE }, 128, 100),
        ];
        for (source, radius, rate) in cases {
            let mut grid = Grid::default();
            grid.publish(DIM, [0, 64, 0], source, 100);
            assert_eq!(grid.wpt_charge(DIM, [radius, 64, 0], 100), rate, "{source:?}");
            assert_eq!(grid.wpt_charge(DIM, [radius + 1, 64, 0], 100), 0, "{source:?}");
            assert_eq!(grid.wpt_charge("minecraft:the_nether", [0, 64, 0], 100), 0);
        }
    }

    #[test]
    fn idle_sources_give_nothing() {
        for source in [
            Source::Thermal { burning: false },
            Source::Crank { active: false },
            Source::Accumulator { discharging: true, stored: 0 },
            Source::Accumulator { discharging: false, stored: 9 },
            Source::Exchanger { rate: 0 },
            Source::Receiver { radius: 24.0, rate: 0 },
        ] {
            assert_eq!(source.reach(), None, "{source:?}");
        }
    }

    #[test]
    fn relays_extend_machines_but_not_primary_coverage() {
        let mut grid = Grid::default();
        grid.publish(DIM, [0, 64, 0], Source::Relay { rate: RELAY_RATE }, 5);
        assert_eq!(grid.primary_charge(DIM, [1, 64, 0], 5), 0);
        assert_eq!(grid.wpt_charge(DIM, [1, 64, 0], 5), 100);
    }

    #[test]
    fn the_strongest_source_wins_and_stale_ones_expire() {
        let mut grid = Grid::default();
        grid.publish(DIM, [0, 64, 0], Source::Crank { active: true }, 10);
        grid.publish(DIM, [1, 64, 0], Source::Thermal { burning: true }, 10);
        assert_eq!(grid.wpt_charge(DIM, [0, 64, 0], 10 + ENTRY_LIFETIME), 60);
        assert_eq!(grid.wpt_charge(DIM, [0, 64, 0], 11 + ENTRY_LIFETIME), 0);
        assert_eq!(grid.wpt_charge(DIM, [0, 64, 0], 0), 0);
        grid.remove(DIM, [1, 64, 0]);
        assert_eq!(grid.wpt_charge(DIM, [0, 64, 0], 10), 20);
    }

    #[test]
    fn expired_entries_are_dropped_from_memory() {
        let mut grid = Grid::default();
        grid.publish(DIM, [0, 0, 0], Source::Crank { active: true }, 1);
        grid.publish(DIM, [9, 0, 0], Source::Crank { active: true }, PRUNE_INTERVAL);
        assert_eq!(grid.entries.len(), 1);
    }
}
