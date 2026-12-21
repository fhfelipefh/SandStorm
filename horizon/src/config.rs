const MIN_RADIUS: i32 = 8;
const MAX_RADIUS: i32 = 512;
const MIN_ENERGY_COST: i64 = 0;
const MAX_ENERGY_COST: i64 = 100_000;
const MIN_INCUBATOR_TICKS: i32 = 20;
const MAX_INCUBATOR_TICKS: i32 = 72_000;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SandStormConfig {
    cryogenic_chiller_radius: i32,
    cryogenic_chiller_energy_cost_per_tick: i64,
    amniotic_incubator_cycle_duration_ticks: i32,
    amniotic_incubator_energy_cost_per_tick: i64,
    atmospheric_terraformer_radius: i32,
}

impl Default for SandStormConfig {
    fn default() -> Self {
        Self {
            cryogenic_chiller_radius: 64,
            cryogenic_chiller_energy_cost_per_tick: 50,
            amniotic_incubator_cycle_duration_ticks: 1200,
            amniotic_incubator_energy_cost_per_tick: 80,
            atmospheric_terraformer_radius: 64,
        }
    }
}

impl SandStormConfig {
    pub fn reset_defaults(&mut self) {
        *self = Self::default();
    }

    pub fn cryogenic_chiller_radius(&self) -> i32 {
        self.cryogenic_chiller_radius
    }

    pub fn set_cryogenic_chiller_radius(&mut self, radius: i32) {
        self.cryogenic_chiller_radius = radius.clamp(MIN_RADIUS, MAX_RADIUS);
    }

    pub fn cryogenic_chiller_energy_cost(&self) -> i64 {
        self.cryogenic_chiller_energy_cost_per_tick
    }

    pub fn set_cryogenic_chiller_energy_cost(&mut self, cost: i64) {
        self.cryogenic_chiller_energy_cost_per_tick = cost.clamp(MIN_ENERGY_COST, MAX_ENERGY_COST);
    }

    pub fn amniotic_incubator_cycle_ticks(&self) -> i32 {
        self.amniotic_incubator_cycle_duration_ticks
    }

    pub fn set_amniotic_incubator_cycle_ticks(&mut self, ticks: i32) {
        self.amniotic_incubator_cycle_duration_ticks = ticks.clamp(MIN_INCUBATOR_TICKS, MAX_INCUBATOR_TICKS);
    }

    pub fn amniotic_incubator_energy_cost(&self) -> i64 {
        self.amniotic_incubator_energy_cost_per_tick
    }

    pub fn set_amniotic_incubator_energy_cost(&mut self, cost: i64) {
        self.amniotic_incubator_energy_cost_per_tick = cost.clamp(MIN_ENERGY_COST, MAX_ENERGY_COST);
    }

    pub fn atmospheric_terraformer_radius(&self) -> i32 {
        self.atmospheric_terraformer_radius
    }

    pub fn set_atmospheric_terraformer_radius(&mut self, radius: i32) {
        self.atmospheric_terraformer_radius = radius.clamp(MIN_RADIUS, MAX_RADIUS);
    }

    pub fn save(&self) -> String {
        format!(
            "cryogenicChillerRadius={}\ncryogenicChillerEnergyCostPerTick={}\namnioticIncubatorCycleDurationTicks={}\namnioticIncubatorEnergyCostPerTick={}\natmosphericTerraformerRadius={}\n",
            self.cryogenic_chiller_radius,
            self.cryogenic_chiller_energy_cost_per_tick,
            self.amniotic_incubator_cycle_duration_ticks,
            self.amniotic_incubator_energy_cost_per_tick,
            self.atmospheric_terraformer_radius
        )
    }

    pub fn load(snapshot: &str) -> Self {
        let mut config = Self::default();
        for line in snapshot.lines() {
            let Some((key, value)) = line.split_once('=') else { continue };
            match key {
                "cryogenicChillerRadius" => value.parse().iter().for_each(|v| config.set_cryogenic_chiller_radius(*v)),
                "cryogenicChillerEnergyCostPerTick" => value.parse().iter().for_each(|v| config.set_cryogenic_chiller_energy_cost(*v)),
                "amnioticIncubatorCycleDurationTicks" => value.parse().iter().for_each(|v| config.set_amniotic_incubator_cycle_ticks(*v)),
                "amnioticIncubatorEnergyCostPerTick" => value.parse().iter().for_each(|v| config.set_amniotic_incubator_energy_cost(*v)),
                "atmosphericTerraformerRadius" => value.parse().iter().for_each(|v| config.set_atmospheric_terraformer_radius(*v)),
                _ => {}
            }
        }
        config
    }
}

#[cfg(test)]
mod sand_storm_config_test {
    use super::*;

    #[test]
    fn should_have_sensible_default_values() {
        let config = SandStormConfig::default();
        assert_eq!(config.cryogenic_chiller_radius(), 64);
        assert_eq!(config.cryogenic_chiller_energy_cost(), 50);
        assert_eq!(config.amniotic_incubator_cycle_ticks(), 1200);
        assert_eq!(config.amniotic_incubator_energy_cost(), 80);
        assert_eq!(config.atmospheric_terraformer_radius(), 64);
    }

    #[test]
    fn should_clamp_chiller_radius_within_safe_boundaries() {
        let mut config = SandStormConfig::default();
        config.set_cryogenic_chiller_radius(128);
        assert_eq!(config.cryogenic_chiller_radius(), 128);
        config.set_cryogenic_chiller_radius(2);
        assert_eq!(config.cryogenic_chiller_radius(), 8);
        config.set_cryogenic_chiller_radius(9999);
        assert_eq!(config.cryogenic_chiller_radius(), 512);
    }

    #[test]
    fn should_update_and_persist_config_values() {
        let mut config = SandStormConfig::default();
        config.set_cryogenic_chiller_radius(96);
        config.set_cryogenic_chiller_energy_cost(100);
        config.set_amniotic_incubator_cycle_ticks(600);
        config.set_amniotic_incubator_energy_cost(120);
        config.set_atmospheric_terraformer_radius(80);
        let loaded = SandStormConfig::load(&config.save());
        assert_eq!(loaded.cryogenic_chiller_radius(), 96);
        assert_eq!(loaded.cryogenic_chiller_energy_cost(), 100);
        assert_eq!(loaded.amniotic_incubator_cycle_ticks(), 600);
        assert_eq!(loaded.amniotic_incubator_energy_cost(), 120);
        assert_eq!(loaded.atmospheric_terraformer_radius(), 80);
    }

    #[test]
    fn should_reset_to_default_values() {
        let mut config = SandStormConfig::default();
        config.set_cryogenic_chiller_radius(150);
        assert!(config.cryogenic_chiller_radius() > 64);
        config.reset_defaults();
        assert_eq!(config.cryogenic_chiller_radius(), 64);
    }
}
