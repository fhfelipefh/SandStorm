pub struct Thermal {
    optimal: f64,
    max_tolerated: f64,
    min_tolerated: f64,
    current: f64,
}

impl Thermal {
    pub fn new(optimal: f64, min_tolerated: f64, max_tolerated: f64) -> Result<Self, &'static str> {
        if min_tolerated > optimal || optimal > max_tolerated {
            return Err("Temperature thresholds must satisfy: min <= optimal <= max");
        }
        Ok(Self { optimal, max_tolerated, min_tolerated, current: optimal })
    }

    pub fn adjust_temperature(&mut self, ambient: f64, insulation: f64) {
        let clamped = insulation.clamp(0.0, 1.0);
        self.current += (ambient - self.current) * (1.0 - clamped);
    }

    pub fn regulate_toward_optimal(&mut self, power: f64) -> f64 {
        let power = power.max(0.0);
        let delta = self.optimal - self.current;
        if delta.abs() <= power {
            self.current = self.optimal;
            return delta.abs();
        }
        let sign = if delta > 0.0 { 1.0 } else { -1.0 };
        self.current += sign * power;
        power
    }

    pub fn is_safe(&self) -> bool {
        self.current >= self.min_tolerated && self.current <= self.max_tolerated
    }

    pub fn is_overheating(&self) -> bool {
        self.current > self.max_tolerated
    }

    pub fn is_freezing(&self) -> bool {
        self.current < self.min_tolerated
    }

    pub fn current_temperature(&self) -> f64 {
        self.current
    }

    pub fn optimal_temperature(&self) -> f64 {
        self.optimal
    }

    pub fn set_current_temperature(&mut self, temperature: f64) {
        self.current = temperature;
    }
}

#[cfg(test)]
mod thermal_component_test {
    use super::*;

    fn near(a: f64, b: f64) {
        assert!((a - b).abs() < 0.001, "{a} != {b}");
    }

    #[test]
    fn should_initialize_at_optimal_temperature() {
        let thermal = Thermal::new(37.0, 10.0, 50.0).unwrap();
        near(thermal.current_temperature(), 37.0);
        assert!(thermal.is_safe());
        assert!(!thermal.is_overheating());
        assert!(!thermal.is_freezing());
    }

    #[test]
    fn should_throw_when_thresholds_are_inconsistent() {
        assert!(Thermal::new(60.0, 10.0, 50.0).is_err());
    }

    #[test]
    fn should_adjust_temperature_toward_ambient_with_insulation() {
        let mut thermal = Thermal::new(37.0, 0.0, 60.0).unwrap();
        thermal.adjust_temperature(57.0, 0.5);
        near(thermal.current_temperature(), 47.0);
    }

    #[test]
    fn should_regulate_toward_optimal_temperature() {
        let mut thermal = Thermal::new(37.0, 0.0, 60.0).unwrap();
        thermal.set_current_temperature(45.0);
        near(thermal.regulate_toward_optimal(5.0), 5.0);
        near(thermal.current_temperature(), 40.0);
        thermal.regulate_toward_optimal(10.0);
        near(thermal.current_temperature(), 37.0);
    }

    #[test]
    fn should_detect_overheating_and_freezing() {
        let mut thermal = Thermal::new(37.0, 15.0, 45.0).unwrap();
        thermal.set_current_temperature(50.0);
        assert!(thermal.is_overheating());
        assert!(!thermal.is_safe());
        thermal.set_current_temperature(10.0);
        assert!(thermal.is_freezing());
        assert!(!thermal.is_safe());
    }
}
