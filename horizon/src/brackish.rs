pub struct FilterResult {
    pub potable_water_output_mb: i32,
    pub extracted_salt_grams: f64,
    pub residual_salinity: f64,
}

pub struct BrackishWater {
    salinity_percentage: f64,
    mineral_sediment_level: f64,
    volume_millibuckets: i32,
}

impl BrackishWater {
    pub fn new(salinity_percentage: f64, mineral_sediment_level: f64, volume_millibuckets: i32) -> Self {
        Self {
            salinity_percentage: salinity_percentage.clamp(0.0, 100.0),
            mineral_sediment_level: mineral_sediment_level.clamp(0.0, 1.0),
            volume_millibuckets: volume_millibuckets.max(0),
        }
    }

    pub fn is_safe_for_direct_consumption(&self) -> bool {
        self.salinity_percentage <= 0.5 && self.mineral_sediment_level <= 0.05
    }

    pub fn calculate_toxicity_duration_ticks(&self) -> i32 {
        if self.is_safe_for_direct_consumption() {
            return 0;
        }
        (self.salinity_percentage * 30.0 + self.mineral_sediment_level * 200.0).round() as i32
    }

    pub fn filter(&self, filter_efficiency: f64) -> FilterResult {
        let efficiency = filter_efficiency.clamp(0.0, 1.0);
        let volume = f64::from(self.volume_millibuckets);
        FilterResult {
            potable_water_output_mb: (volume * efficiency * 0.95).round() as i32,
            extracted_salt_grams: (volume / 1000.0) * self.salinity_percentage * 10.0 * efficiency,
            residual_salinity: (self.salinity_percentage * (1.0 - efficiency)).max(0.0),
        }
    }

    pub fn salinity_percentage(&self) -> f64 {
        self.salinity_percentage
    }

    pub fn mineral_sediment_level(&self) -> f64 {
        self.mineral_sediment_level
    }

    pub fn volume_millibuckets(&self) -> i32 {
        self.volume_millibuckets
    }
}

#[cfg(test)]
mod brackish_water_component_test {
    use super::*;

    fn near(a: f64, b: f64, eps: f64) {
        assert!((a - b).abs() < eps, "{a} != {b}");
    }

    fn raw_water() -> BrackishWater {
        BrackishWater::new(8.5, 0.45, 1000)
    }

    #[test]
    fn raw_aquifer_water_should_not_be_safe_for_direct_consumption() {
        let raw = raw_water();
        assert!(!raw.is_safe_for_direct_consumption());
        near(raw.salinity_percentage(), 8.5, 0.001);
        near(raw.mineral_sediment_level(), 0.45, 0.001);
        assert_eq!(raw.volume_millibuckets(), 1000);
    }

    #[test]
    fn clean_water_below_threshold_should_be_safe_for_consumption() {
        let potable = BrackishWater::new(0.2, 0.01, 1000);
        assert!(potable.is_safe_for_direct_consumption());
        assert_eq!(potable.calculate_toxicity_duration_ticks(), 0);
    }

    #[test]
    fn toxicity_duration_ticks_should_reflect_salinity_and_sediment() {
        assert_eq!(raw_water().calculate_toxicity_duration_ticks(), 345);
    }

    #[test]
    fn filtration_should_yield_potable_water_and_salt_byproduct() {
        let result = raw_water().filter(0.9);
        assert_eq!(result.potable_water_output_mb, 855);
        near(result.extracted_salt_grams, 76.5, 0.01);
        near(result.residual_salinity, 0.85, 0.01);
    }

    #[test]
    fn perfect_filtration_should_leave_zero_residual_salinity() {
        let result = raw_water().filter(1.0);
        assert_eq!(result.potable_water_output_mb, 950);
        near(result.extracted_salt_grams, 85.0, 0.01);
        near(result.residual_salinity, 0.0, 0.001);
    }
}
