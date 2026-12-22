use std::collections::HashMap;

pub struct SeismicTracker {
    center_x: i32,
    center_z: i32,
    radius: f64,
    radius_sq: f64,
    chunk_vibration: HashMap<i64, f64>,
}

pub fn pack_chunk_pos(chunk_x: i32, chunk_z: i32) -> i64 {
    (i64::from(chunk_x) << 32) | i64::from(chunk_z as u32)
}

impl SeismicTracker {
    pub fn new(center_x: i32, center_z: i32, radius: f64) -> Self {
        let radius = radius.max(0.0);
        Self { center_x, center_z, radius, radius_sq: radius * radius, chunk_vibration: HashMap::new() }
    }

    pub fn with_defaults() -> Self {
        Self::new(0, 0, 96.0)
    }

    pub fn is_inside_safe_zone(&self, block_x: i32, block_z: i32) -> bool {
        let dx = f64::from(block_x - self.center_x);
        let dz = f64::from(block_z - self.center_z);
        dx * dx + dz * dz <= self.radius_sq
    }

    pub fn add_vibration(&mut self, chunk_x: i32, chunk_z: i32, amount: f64) {
        if amount <= 0.0 {
            return;
        }
        *self.chunk_vibration.entry(pack_chunk_pos(chunk_x, chunk_z)).or_insert(0.0) += amount;
    }

    pub fn vibration(&self, chunk_x: i32, chunk_z: i32) -> f64 {
        self.chunk_vibration.get(&pack_chunk_pos(chunk_x, chunk_z)).copied().unwrap_or(0.0)
    }

    pub fn decay_all(&mut self, decay_amount: f64) {
        if decay_amount <= 0.0 {
            return;
        }
        self.chunk_vibration.retain(|_, value| {
            let updated = *value - decay_amount;
            if updated <= 0.001 {
                return false;
            }
            *value = updated;
            true
        });
    }

    pub fn is_worm_attack_triggered(&self, chunk_x: i32, chunk_z: i32, threshold: f64) -> bool {
        if self.is_inside_safe_zone((chunk_x << 4) + 8, (chunk_z << 4) + 8) {
            return false;
        }
        self.vibration(chunk_x, chunk_z) >= threshold
    }

    pub fn clear_chunk_vibration(&mut self, chunk_x: i32, chunk_z: i32) {
        self.chunk_vibration.remove(&pack_chunk_pos(chunk_x, chunk_z));
    }

    pub fn reset(&mut self) {
        self.chunk_vibration.clear();
    }

    pub fn active_vibrations(&self) -> &HashMap<i64, f64> {
        &self.chunk_vibration
    }

    pub fn safe_zone_radius_blocks(&self) -> f64 {
        self.radius
    }
}

#[cfg(test)]
mod seismic_tracker_component_test {
    use super::*;

    fn near(a: f64, b: f64) {
        assert!((a - b).abs() < 0.001, "{a} != {b}");
    }

    fn tracker() -> SeismicTracker {
        SeismicTracker::new(0, 0, 96.0)
    }

    #[test]
    fn should_recognize_safe_zone_boundaries() {
        let tracker = tracker();
        assert!(tracker.is_inside_safe_zone(0, 0));
        assert!(tracker.is_inside_safe_zone(50, 50));
        assert!(tracker.is_inside_safe_zone(96, 0));
        assert!(!tracker.is_inside_safe_zone(97, 0));
        assert!(!tracker.is_inside_safe_zone(100, 100));
    }

    #[test]
    fn should_accumulate_and_retrieve_vibrations_by_chunk() {
        let mut tracker = tracker();
        tracker.add_vibration(10, 10, 25.0);
        tracker.add_vibration(10, 10, 35.0);
        near(tracker.vibration(10, 10), 60.0);
        near(tracker.vibration(5, 5), 0.0);
    }

    #[test]
    fn should_decay_vibrations_and_remove_zero_values() {
        let mut tracker = tracker();
        tracker.add_vibration(10, 10, 10.0);
        tracker.decay_all(4.0);
        near(tracker.vibration(10, 10), 6.0);
        tracker.decay_all(7.0);
        near(tracker.vibration(10, 10), 0.0);
        assert!(tracker.active_vibrations().is_empty());
    }

    #[test]
    fn should_trigger_worm_attack_outside_safe_zone_when_threshold_exceeded() {
        let mut tracker = tracker();
        tracker.add_vibration(20, 20, 100.0);
        assert!(tracker.is_worm_attack_triggered(20, 20, 80.0));
        assert!(!tracker.is_worm_attack_triggered(20, 20, 120.0));
    }

    #[test]
    fn should_not_trigger_worm_attack_inside_safe_zone_even_with_high_vibration() {
        let mut tracker = tracker();
        tracker.add_vibration(0, 0, 500.0);
        assert!(!tracker.is_worm_attack_triggered(0, 0, 50.0));
    }

    #[test]
    fn should_clear_and_reset_vibrations() {
        let mut tracker = tracker();
        tracker.add_vibration(15, 15, 50.0);
        tracker.clear_chunk_vibration(15, 15);
        near(tracker.vibration(15, 15), 0.0);
        tracker.add_vibration(20, 20, 50.0);
        tracker.reset();
        near(tracker.vibration(20, 20), 0.0);
    }
}
