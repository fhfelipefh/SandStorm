use crate::energy::EnergyStorage;

pub struct RecipeProcessor {
    total_operation_ticks: i32,
    current_progress_ticks: i32,
    energy_cost_per_tick: i64,
    processing: bool,
}

impl RecipeProcessor {
    pub fn new(default_operation_ticks: i32, energy_cost_per_tick: i64) -> Self {
        Self {
            total_operation_ticks: default_operation_ticks.max(1),
            current_progress_ticks: 0,
            energy_cost_per_tick: energy_cost_per_tick.max(0),
            processing: false,
        }
    }

    pub fn start_operation(&mut self, total_ticks: i32, energy_per_tick: i64) {
        self.total_operation_ticks = total_ticks.max(1);
        self.energy_cost_per_tick = energy_per_tick.max(0);
        self.current_progress_ticks = 0;
        self.processing = true;
    }

    pub fn can_process(&self, energy: &EnergyStorage) -> bool {
        self.processing && energy.has_energy(self.energy_cost_per_tick)
    }

    pub fn tick(&mut self, energy: &mut EnergyStorage) {
        if !self.can_process(energy) {
            return;
        }
        energy.extract_energy(self.energy_cost_per_tick);
        self.current_progress_ticks += 1;
        if self.current_progress_ticks >= self.total_operation_ticks {
            self.processing = false;
        }
    }

    pub fn is_complete(&self) -> bool {
        !self.processing && self.current_progress_ticks >= self.total_operation_ticks
    }

    pub fn progress_percentage(&self) -> f64 {
        if self.total_operation_ticks <= 0 {
            return 0.0;
        }
        (f64::from(self.current_progress_ticks) / f64::from(self.total_operation_ticks) * 100.0).clamp(0.0, 100.0)
    }

    pub fn reset(&mut self) {
        self.current_progress_ticks = 0;
        self.processing = false;
    }

    pub fn is_processing(&self) -> bool {
        self.processing
    }

    pub fn current_progress_ticks(&self) -> i32 {
        self.current_progress_ticks
    }

    pub fn total_operation_ticks(&self) -> i32 {
        self.total_operation_ticks
    }

    pub fn energy_cost_per_tick(&self) -> i64 {
        self.energy_cost_per_tick
    }
}

#[cfg(test)]
mod recipe_processor_component_test {
    use super::*;

    fn set_up() -> (RecipeProcessor, EnergyStorage) {
        let processor = RecipeProcessor::new(20, 5);
        let mut energy = EnergyStorage::new(1000, 500, 100).unwrap();
        energy.receive_energy(500);
        (processor, energy)
    }

    #[test]
    fn initial_state_should_be_idle() {
        let (processor, _) = set_up();
        assert!(!processor.is_processing());
        assert!(!processor.is_complete());
        assert_eq!(processor.current_progress_ticks(), 0);
        assert!(processor.progress_percentage().abs() < 0.001);
    }

    #[test]
    fn start_operation_should_set_ticks_and_energy() {
        let (mut processor, _) = set_up();
        processor.start_operation(40, 8);
        assert!(processor.is_processing());
        assert_eq!(processor.total_operation_ticks(), 40);
        assert_eq!(processor.energy_cost_per_tick(), 8);
    }

    #[test]
    fn can_process_requires_active_operation_and_sufficient_energy() {
        let (mut processor, energy) = set_up();
        assert!(!processor.can_process(&energy));
        processor.start_operation(10, 5);
        assert!(processor.can_process(&energy));
        let empty = EnergyStorage::new(1000, 100, 100).unwrap();
        assert!(!processor.can_process(&empty));
    }

    #[test]
    fn tick_should_consume_energy_and_advance_progress() {
        let (mut processor, mut energy) = set_up();
        processor.start_operation(10, 5);
        processor.tick(&mut energy);
        assert_eq!(energy.stored_energy(), 495);
        assert_eq!(processor.current_progress_ticks(), 1);
        assert!((processor.progress_percentage() - 10.0).abs() < 0.001);
    }

    #[test]
    fn progress_should_complete_when_duration_reached() {
        let (mut processor, mut energy) = set_up();
        processor.start_operation(3, 5);
        processor.tick(&mut energy);
        processor.tick(&mut energy);
        processor.tick(&mut energy);
        assert!(!processor.is_processing());
        assert!(processor.is_complete());
        assert!((processor.progress_percentage() - 100.0).abs() < 0.001);
    }

    #[test]
    fn reset_should_clear_progress_and_state() {
        let (mut processor, mut energy) = set_up();
        processor.start_operation(10, 5);
        processor.tick(&mut energy);
        processor.reset();
        assert!(!processor.is_processing());
        assert!(!processor.is_complete());
        assert_eq!(processor.current_progress_ticks(), 0);
    }
}
