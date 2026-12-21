pub struct SandstormWeather {
    active: bool,
    intensity: f64,
    target_intensity: f64,
    remaining_ticks: i32,
}

impl SandstormWeather {
    pub fn new() -> Self {
        Self { active: false, intensity: 0.0, target_intensity: 0.0, remaining_ticks: 0 }
    }

    pub fn start_sandstorm(&mut self, duration_ticks: i32, target_intensity: f64) {
        self.active = true;
        self.remaining_ticks = duration_ticks.max(0);
        self.target_intensity = target_intensity.clamp(0.0, 1.0);
    }

    pub fn stop_sandstorm(&mut self) {
        self.active = false;
        self.target_intensity = 0.0;
        self.remaining_ticks = 0;
    }

    pub fn reset(&mut self) {
        *self = Self::new();
    }

    pub fn tick(&mut self) {
        if self.active {
            if self.remaining_ticks > 0 {
                self.remaining_ticks -= 1;
            } else {
                self.active = false;
                self.target_intensity = 0.0;
            }
        }
        if self.intensity < self.target_intensity {
            self.intensity = self.target_intensity.min(self.intensity + 0.02);
        } else if self.intensity > self.target_intensity {
            self.intensity = self.target_intensity.max(self.intensity - 0.02);
        }
    }

    pub fn is_active(&self) -> bool {
        self.active || self.intensity > 0.001
    }

    pub fn is_at_peak(&self) -> bool {
        self.active && (self.intensity - self.target_intensity).abs() < 0.01 && self.target_intensity > 0.5
    }

    pub fn intensity(&self) -> f64 {
        self.intensity
    }

    pub fn target_intensity(&self) -> f64 {
        self.target_intensity
    }

    pub fn remaining_ticks(&self) -> i32 {
        self.remaining_ticks
    }

    pub fn solar_efficiency_multiplier(&self) -> f64 {
        (1.0 - self.intensity * 0.85).clamp(0.15, 1.0)
    }

    pub fn fog_distance_multiplier(&self) -> f64 {
        (1.0 - self.intensity * 0.80).clamp(0.20, 1.0)
    }

    pub fn vibration_damping_factor(&self) -> f64 {
        (1.0 - self.intensity * 0.50).clamp(0.50, 1.0)
    }

    pub fn external_audio_damping_factor(&self) -> f64 {
        (1.0 - self.intensity * 0.40).clamp(0.60, 1.0)
    }

    pub fn can_cause_sand_damage(&self) -> bool {
        self.intensity >= 0.75
    }
}

#[cfg(test)]
mod sandstorm_weather_component_test {
    use super::*;

    fn near(a: f64, b: f64) {
        assert!((a - b).abs() < 0.001, "{a} != {b}");
    }

    fn peak_storm() -> SandstormWeather {
        let mut weather = SandstormWeather::new();
        weather.start_sandstorm(100, 1.0);
        for _ in 0..50 {
            weather.tick();
        }
        weather
    }

    #[test]
    fn initial_state_should_be_inactive() {
        let weather = SandstormWeather::new();
        assert!(!weather.is_active());
        near(weather.intensity(), 0.0);
        near(weather.solar_efficiency_multiplier(), 1.0);
        near(weather.fog_distance_multiplier(), 1.0);
        near(weather.vibration_damping_factor(), 1.0);
    }

    #[test]
    fn start_sandstorm_should_activate_and_set_remaining_ticks() {
        let mut weather = SandstormWeather::new();
        weather.start_sandstorm(100, 0.8);
        assert!(weather.is_active());
        assert_eq!(weather.remaining_ticks(), 100);
        near(weather.target_intensity(), 0.8);
    }

    #[test]
    fn tick_should_gradually_interpolate_intensity_towards_target() {
        let mut weather = SandstormWeather::new();
        weather.start_sandstorm(50, 0.1);
        near(weather.intensity(), 0.0);
        weather.tick();
        near(weather.intensity(), 0.02);
        weather.tick();
        near(weather.intensity(), 0.04);
    }

    #[test]
    fn solar_efficiency_multiplier_should_decrease_with_intensity() {
        let weather = peak_storm();
        near(weather.intensity(), 1.0);
        near(weather.solar_efficiency_multiplier(), 0.15);
    }

    #[test]
    fn fog_distance_multiplier_should_decrease_with_intensity() {
        near(peak_storm().fog_distance_multiplier(), 0.20);
    }

    #[test]
    fn vibration_damping_factor_should_reflect_muffled_vibrations() {
        near(peak_storm().vibration_damping_factor(), 0.50);
    }

    #[test]
    fn external_audio_damping_factor_should_reflect_muffled_audio() {
        near(peak_storm().external_audio_damping_factor(), 0.60);
    }

    #[test]
    fn sand_damage_should_trigger_at_or_above75_percent_intensity() {
        let mut weather = SandstormWeather::new();
        weather.start_sandstorm(100, 0.7);
        for _ in 0..40 {
            weather.tick();
        }
        assert!(!weather.can_cause_sand_damage());
        weather.start_sandstorm(100, 0.8);
        for _ in 0..40 {
            weather.tick();
        }
        assert!(weather.can_cause_sand_damage());
    }

    #[test]
    fn stop_sandstorm_should_reset_target_and_fade_out() {
        let mut weather = SandstormWeather::new();
        weather.start_sandstorm(100, 0.5);
        for _ in 0..25 {
            weather.tick();
        }
        near(weather.intensity(), 0.5);
        weather.stop_sandstorm();
        assert_eq!(weather.remaining_ticks(), 0);
        near(weather.target_intensity(), 0.0);
        weather.tick();
        near(weather.intensity(), 0.48);
    }

    #[test]
    fn expiration_should_transition_active_to_false() {
        let mut weather = SandstormWeather::new();
        weather.start_sandstorm(2, 0.5);
        weather.tick();
        weather.tick();
        weather.tick();
        assert_eq!(weather.remaining_ticks(), 0);
        near(weather.target_intensity(), 0.0);
    }
}
