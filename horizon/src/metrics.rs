#[derive(Default)]
pub struct GameMetricsTracker {
    total_energy_generated: i64,
    total_energy_consumed: i64,
    total_water_filtered_millibuckets: i64,
    total_sand_blocks_terraformed: i64,
    worm_attacks_encountered: i64,
    ancient_ruins_discovered: i64,
    drones_dispatched: i64,
    sonic_shockwaves_triggered: i64,
}

impl GameMetricsTracker {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn record_energy_generated(&mut self, amount: i64) {
        if amount > 0 {
            self.total_energy_generated += amount;
        }
    }

    pub fn record_energy_consumed(&mut self, amount: i64) {
        if amount > 0 {
            self.total_energy_consumed += amount;
        }
    }

    pub fn record_water_filtered(&mut self, millibuckets: i64) {
        if millibuckets > 0 {
            self.total_water_filtered_millibuckets += millibuckets;
        }
    }

    pub fn record_terraformed_block(&mut self) {
        self.total_sand_blocks_terraformed += 1;
    }

    pub fn record_worm_attack(&mut self) {
        self.worm_attacks_encountered += 1;
    }

    pub fn record_ruin_discovered(&mut self) {
        self.ancient_ruins_discovered += 1;
    }

    pub fn record_drone_dispatched(&mut self) {
        self.drones_dispatched += 1;
    }

    pub fn record_sonic_shockwave(&mut self) {
        self.sonic_shockwaves_triggered += 1;
    }

    pub fn calculate_energy_efficiency_ratio(&self) -> f64 {
        if self.total_energy_generated == 0 {
            return 0.0;
        }
        self.total_energy_consumed as f64 / self.total_energy_generated as f64
    }

    pub fn calculate_terraforming_progress(&self, target_blocks: i64) -> f64 {
        if target_blocks <= 0 {
            return 0.0;
        }
        (self.total_sand_blocks_terraformed as f64 / target_blocks as f64).min(1.0)
    }

    pub fn total_energy_generated(&self) -> i64 {
        self.total_energy_generated
    }

    pub fn total_energy_consumed(&self) -> i64 {
        self.total_energy_consumed
    }

    pub fn total_water_filtered_millibuckets(&self) -> i64 {
        self.total_water_filtered_millibuckets
    }

    pub fn total_sand_blocks_terraformed(&self) -> i64 {
        self.total_sand_blocks_terraformed
    }

    pub fn worm_attacks_encountered(&self) -> i64 {
        self.worm_attacks_encountered
    }

    pub fn ancient_ruins_discovered(&self) -> i64 {
        self.ancient_ruins_discovered
    }

    pub fn drones_dispatched(&self) -> i64 {
        self.drones_dispatched
    }

    pub fn sonic_shockwaves_triggered(&self) -> i64 {
        self.sonic_shockwaves_triggered
    }

    pub fn reset(&mut self) {
        *self = Self::default();
    }
}

#[cfg(test)]
mod game_metrics_tracker_test {
    use super::*;

    #[test]
    fn should_track_energy_generation_and_consumption() {
        let mut tracker = GameMetricsTracker::new();
        tracker.record_energy_generated(1000);
        tracker.record_energy_consumed(400);
        assert_eq!(tracker.total_energy_generated(), 1000);
        assert_eq!(tracker.total_energy_consumed(), 400);
        assert!((tracker.calculate_energy_efficiency_ratio() - 0.4).abs() < 0.001);
    }

    #[test]
    fn should_track_water_filtering() {
        let mut tracker = GameMetricsTracker::new();
        tracker.record_water_filtered(2500);
        assert_eq!(tracker.total_water_filtered_millibuckets(), 2500);
    }

    #[test]
    fn should_calculate_terraforming_progress() {
        let mut tracker = GameMetricsTracker::new();
        tracker.record_terraformed_block();
        tracker.record_terraformed_block();
        assert_eq!(tracker.total_sand_blocks_terraformed(), 2);
        assert!((tracker.calculate_terraforming_progress(10) - 0.2).abs() < 0.001);
    }

    #[test]
    fn should_track_worm_attacks_and_ruins() {
        let mut tracker = GameMetricsTracker::new();
        tracker.record_worm_attack();
        tracker.record_ruin_discovered();
        assert_eq!(tracker.worm_attacks_encountered(), 1);
        assert_eq!(tracker.ancient_ruins_discovered(), 1);
    }

    #[test]
    fn should_track_drones_and_shockwaves_and_reset() {
        let mut tracker = GameMetricsTracker::new();
        tracker.record_drone_dispatched();
        tracker.record_drone_dispatched();
        tracker.record_sonic_shockwave();
        assert_eq!(tracker.drones_dispatched(), 2);
        assert_eq!(tracker.sonic_shockwaves_triggered(), 1);
        tracker.reset();
        assert_eq!(tracker.drones_dispatched(), 0);
        assert_eq!(tracker.sonic_shockwaves_triggered(), 0);
        assert_eq!(tracker.total_energy_generated(), 0);
    }
}
