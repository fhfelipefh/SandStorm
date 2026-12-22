#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stage {
    AridDesert,
    CondensationInitiated,
    PrecipitationActive,
    LushBiosphere,
}

pub struct TerraformingIndex {
    progress: f64,
}

impl TerraformingIndex {
    pub fn new() -> Self {
        Self { progress: 0.0 }
    }

    pub fn with_progress(initial: f64) -> Self {
        Self { progress: initial.clamp(0.0, 100.0) }
    }

    pub fn progress(&self) -> f64 {
        self.progress
    }

    pub fn add_progress(&mut self, amount: f64) {
        if amount > 0.0 {
            self.progress = (self.progress + amount).clamp(0.0, 100.0);
        }
    }

    pub fn set_progress(&mut self, progress: f64) {
        self.progress = progress.clamp(0.0, 100.0);
    }

    pub fn stage(&self) -> Stage {
        match self.progress {
            p if p < 25.0 => Stage::AridDesert,
            p if p < 50.0 => Stage::CondensationInitiated,
            p if p < 75.0 => Stage::PrecipitationActive,
            _ => Stage::LushBiosphere,
        }
    }

    pub fn dome_radius(&self) -> i32 {
        match self.progress {
            p if p < 25.0 => 6,
            p if p < 50.0 => 10,
            p if p < 75.0 => 14,
            _ => 18,
        }
    }

    pub fn humidity(&self) -> f64 {
        5.0 + (self.progress / 100.0) * 80.0
    }

    pub fn temperature_celsius(&self) -> f64 {
        48.0 - (self.progress / 100.0) * 26.0
    }

    pub fn is_worm_dispersal_active(&self) -> bool {
        self.progress >= 50.0
    }

    pub fn is_complete(&self) -> bool {
        self.progress >= 100.0
    }
}

#[cfg(test)]
mod terraforming_index_component_test {
    use super::*;

    fn near(a: f64, b: f64) {
        assert!((a - b).abs() < 0.001, "{a} != {b}");
    }

    #[test]
    fn should_initialize_at_zero_progress() {
        let terraforming = TerraformingIndex::new();
        near(terraforming.progress(), 0.0);
        assert_eq!(terraforming.stage(), Stage::AridDesert);
        assert_eq!(terraforming.dome_radius(), 6);
        near(terraforming.humidity(), 5.0);
        near(terraforming.temperature_celsius(), 48.0);
        assert!(!terraforming.is_worm_dispersal_active());
        assert!(!terraforming.is_complete());
    }

    #[test]
    fn should_advance_stages_with_progress() {
        let mut terraforming = TerraformingIndex::new();
        terraforming.add_progress(30.0);
        near(terraforming.progress(), 30.0);
        assert_eq!(terraforming.stage(), Stage::CondensationInitiated);
        assert_eq!(terraforming.dome_radius(), 10);
        assert!(!terraforming.is_worm_dispersal_active());
        terraforming.add_progress(25.0);
        near(terraforming.progress(), 55.0);
        assert_eq!(terraforming.stage(), Stage::PrecipitationActive);
        assert_eq!(terraforming.dome_radius(), 14);
        assert!(terraforming.is_worm_dispersal_active());
        terraforming.add_progress(30.0);
        near(terraforming.progress(), 85.0);
        assert_eq!(terraforming.stage(), Stage::LushBiosphere);
        assert_eq!(terraforming.dome_radius(), 18);
        assert!(terraforming.is_worm_dispersal_active());
    }

    #[test]
    fn should_clamp_progress_at_one_hundred() {
        let mut terraforming = TerraformingIndex::new();
        terraforming.add_progress(150.0);
        near(terraforming.progress(), 100.0);
        near(terraforming.humidity(), 85.0);
        near(terraforming.temperature_celsius(), 22.0);
        assert!(terraforming.is_complete());
        assert!(terraforming.is_worm_dispersal_active());
    }

    #[test]
    fn should_ignore_negative_progress_increments() {
        let mut terraforming = TerraformingIndex::new();
        terraforming.add_progress(50.0);
        terraforming.add_progress(-20.0);
        near(terraforming.progress(), 50.0);
    }
}
