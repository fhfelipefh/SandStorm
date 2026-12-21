pub struct VibrationEmitter {
    base_frequency: f64,
    max_intensity: f64,
    current_intensity: f64,
}

impl VibrationEmitter {
    pub fn new(base_frequency: f64, max_intensity: f64) -> Result<Self, &'static str> {
        if base_frequency < 0.0 || max_intensity < 0.0 {
            return Err("Frequency and intensity must be non-negative");
        }
        Ok(Self { base_frequency, max_intensity, current_intensity: 0.0 })
    }

    pub fn emit_vibration(&mut self, amount: f64) {
        if amount <= 0.0 {
            return;
        }
        self.current_intensity = self.max_intensity.min(self.current_intensity + amount);
    }

    pub fn decay(&mut self, decay_rate: f64) {
        self.current_intensity = (self.current_intensity - decay_rate.max(0.0)).max(0.0);
    }

    pub fn calculate_effective_vibration(&self, dampening: f64) -> f64 {
        self.current_intensity * (1.0 - dampening.clamp(0.0, 1.0))
    }

    pub fn exceeds_threshold(&self, threshold: f64, dampening: f64) -> bool {
        self.calculate_effective_vibration(dampening) >= threshold
    }

    pub fn base_frequency(&self) -> f64 {
        self.base_frequency
    }

    pub fn max_intensity(&self) -> f64 {
        self.max_intensity
    }

    pub fn current_intensity(&self) -> f64 {
        self.current_intensity
    }

    pub fn reset(&mut self) {
        self.current_intensity = 0.0;
    }
}

#[cfg(test)]
mod vibration_emitter_component_test {
    use super::*;

    fn near(a: f64, b: f64) {
        assert!((a - b).abs() < 0.001, "{a} != {b}");
    }

    #[test]
    fn should_initialize_with_zero_intensity() {
        let emitter = VibrationEmitter::new(40.0, 100.0).unwrap();
        near(emitter.base_frequency(), 40.0);
        near(emitter.max_intensity(), 100.0);
        near(emitter.current_intensity(), 0.0);
    }

    #[test]
    fn should_throw_when_negative_frequency_or_intensity() {
        assert!(VibrationEmitter::new(-5.0, 100.0).is_err());
        assert!(VibrationEmitter::new(40.0, -10.0).is_err());
    }

    #[test]
    fn should_emit_and_cap_at_max_intensity() {
        let mut emitter = VibrationEmitter::new(40.0, 50.0).unwrap();
        emitter.emit_vibration(30.0);
        near(emitter.current_intensity(), 30.0);
        emitter.emit_vibration(30.0);
        near(emitter.current_intensity(), 50.0);
    }

    #[test]
    fn should_decay_intensity() {
        let mut emitter = VibrationEmitter::new(40.0, 50.0).unwrap();
        emitter.emit_vibration(40.0);
        emitter.decay(15.0);
        near(emitter.current_intensity(), 25.0);
        emitter.decay(30.0);
        near(emitter.current_intensity(), 0.0);
    }

    #[test]
    fn should_calculate_effective_vibration_with_dampening() {
        let mut emitter = VibrationEmitter::new(40.0, 100.0).unwrap();
        emitter.emit_vibration(80.0);
        near(emitter.calculate_effective_vibration(0.5), 40.0);
        assert!(emitter.exceeds_threshold(35.0, 0.5));
        assert!(!emitter.exceeds_threshold(45.0, 0.5));
    }
}
