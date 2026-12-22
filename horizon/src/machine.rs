pub const DEFAULT_MAX_ENERGY: i32 = 10_000;
pub const DEFAULT_ENERGY_COST_PER_TICK: i32 = 10;
pub const IDLE_PROGRESS_DECAY: i32 = 2;

pub fn fuel_energy(item: &str) -> i32 {
    match item {
        "minecraft:redstone" => 400,
        "minecraft:redstone_block" => 3600,
        _ => 0,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TickOutcome {
    Idle,
    Working,
    Completed,
    Decaying,
    Starved,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MachineState {
    pub energy: i32,
    pub max_energy: i32,
    pub progress: i32,
    pub max_progress: i32,
    pub energy_cost_per_tick: i32,
}

impl MachineState {
    pub fn new(max_progress: i32) -> Self {
        Self {
            energy: 0,
            max_energy: DEFAULT_MAX_ENERGY,
            progress: 0,
            max_progress,
            energy_cost_per_tick: DEFAULT_ENERGY_COST_PER_TICK,
        }
    }

    pub fn is_processing(&self) -> bool {
        self.progress > 0
    }

    pub fn set_energy(&mut self, energy: i32) {
        self.energy = energy.clamp(0, self.max_energy);
    }

    pub fn absorb_fuel(&mut self, fuel_value: i32) -> bool {
        if fuel_value > 0 && self.energy + fuel_value <= self.max_energy {
            self.energy += fuel_value;
            return true;
        }
        false
    }

    pub fn absorb_wireless_charge(&mut self, charge: f32) -> bool {
        if charge > 0.0 && self.energy < self.max_energy {
            let to_add = (charge * 15.0).round() as i32;
            self.energy = self.max_energy.min(self.energy + to_add.max(1));
            return true;
        }
        false
    }

    pub fn absorb_accumulator(&mut self, accumulator_energy: i32) -> i32 {
        if self.energy >= self.max_energy || accumulator_energy <= 0 {
            return 0;
        }
        let needed = self.max_energy - self.energy;
        let drain = needed.min(500.min(accumulator_energy));
        self.energy += drain;
        drain
    }

    pub fn tick(&mut self, can_process: bool, progress_per_tick: i32) -> TickOutcome {
        if can_process {
            if self.energy >= self.energy_cost_per_tick {
                self.energy -= self.energy_cost_per_tick;
                self.progress += progress_per_tick;
                if self.progress >= self.max_progress {
                    self.progress = 0;
                    return TickOutcome::Completed;
                }
                return TickOutcome::Working;
            }
            return TickOutcome::Starved;
        }
        if self.progress > 0 {
            self.progress = (self.progress - IDLE_PROGRESS_DECAY).max(0);
            return TickOutcome::Decaying;
        }
        TickOutcome::Idle
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn powered(max_progress: i32, energy: i32) -> MachineState {
        let mut s = MachineState::new(max_progress);
        s.energy = energy;
        s
    }

    #[test]
    fn fuel_table_matches_java() {
        assert_eq!(fuel_energy("minecraft:redstone"), 400);
        assert_eq!(fuel_energy("minecraft:redstone_block"), 3600);
        assert_eq!(fuel_energy("minecraft:coal"), 0);
    }

    #[test]
    fn processing_costs_energy_and_completes_after_max_progress_ticks() {
        let mut s = powered(5, 1000);
        for _ in 0..4 {
            assert_eq!(s.tick(true, 1), TickOutcome::Working);
        }
        assert_eq!(s.tick(true, 1), TickOutcome::Completed);
        assert_eq!(s.progress, 0);
        assert_eq!(s.energy, 1000 - 5 * DEFAULT_ENERGY_COST_PER_TICK);
    }

    #[test]
    fn a_machine_without_energy_does_not_progress() {
        let mut s = powered(5, 9);
        assert_eq!(s.tick(true, 1), TickOutcome::Starved);
        assert_eq!(s.progress, 0);
        assert_eq!(s.energy, 9);
    }

    #[test]
    fn progress_decays_two_per_tick_when_work_stops() {
        let mut s = powered(100, 1000);
        s.progress = 5;
        assert_eq!(s.tick(false, 1), TickOutcome::Decaying);
        assert_eq!(s.progress, 3);
        s.tick(false, 1);
        s.tick(false, 1);
        assert_eq!(s.progress, 0);
        assert_eq!(s.tick(false, 1), TickOutcome::Idle);
    }

    #[test]
    fn progress_per_tick_accelerates_completion() {
        let mut s = powered(10, 1000);
        s.tick(true, 5);
        assert_eq!(s.tick(true, 5), TickOutcome::Completed);
    }

    #[test]
    fn fuel_is_only_absorbed_when_it_fits() {
        let mut s = powered(10, 9700);
        assert!(!s.absorb_fuel(400));
        assert_eq!(s.energy, 9700);
        s.energy = 9600;
        assert!(s.absorb_fuel(400));
        assert_eq!(s.energy, 10_000);
        assert!(!s.absorb_fuel(0));
    }

    #[test]
    fn wireless_charge_adds_at_least_one_and_caps_at_max() {
        let mut s = powered(10, 0);
        assert!(s.absorb_wireless_charge(0.01));
        assert_eq!(s.energy, 1);
        assert!(s.absorb_wireless_charge(1.0));
        assert_eq!(s.energy, 16);
        s.energy = s.max_energy - 3;
        assert!(s.absorb_wireless_charge(1.0));
        assert_eq!(s.energy, s.max_energy);
        assert!(!s.absorb_wireless_charge(1.0));
        assert!(!powered(10, 0).absorb_wireless_charge(0.0));
    }

    #[test]
    fn accumulator_drain_is_capped_at_five_hundred_per_tick() {
        let mut s = powered(10, 0);
        assert_eq!(s.absorb_accumulator(10_000), 500);
        assert_eq!(s.energy, 500);
        s.energy = s.max_energy - 100;
        assert_eq!(s.absorb_accumulator(10_000), 100);
        assert_eq!(s.absorb_accumulator(10_000), 0);
        assert_eq!(powered(10, 0).absorb_accumulator(0), 0);
    }

    #[test]
    fn set_energy_is_clamped() {
        let mut s = powered(10, 0);
        s.set_energy(99_999);
        assert_eq!(s.energy, s.max_energy);
        s.set_energy(-4);
        assert_eq!(s.energy, 0);
    }
}
