pub const MAX_WATER: i32 = 4000;
pub const WATER_PER_CYCLE: i32 = 250;
pub const SOURCE_WATER_GAIN: i32 = 1000;
pub const DRIPSTONE_WATER_GAIN: i32 = 25;
pub const SOURCE_INTERVAL: u64 = 20;
pub const DRIPSTONE_INTERVAL: u64 = 40;
pub const BOTTLE_SLOT: usize = 0;
pub const WATER_OUTPUT_SLOT: usize = 1;
pub const SALT_OUTPUT_SLOT: usize = 2;
pub const BATTERY_SLOT: usize = 3;
pub const CARTRIDGE_SLOT: usize = 4;
pub const MAX_PROGRESS: i32 = 80;
pub const SALT_PER_CYCLE: u32 = 2;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Held<'a> {
    pub item: &'a str,
    pub count: u32,
}

#[derive(Default)]
pub struct Tanks {
    water_input: i32,
    water_output: i32,
}

impl Tanks {
    pub fn water_input(&self) -> i32 {
        self.water_input
    }

    pub fn water_output(&self) -> i32 {
        self.water_output
    }

    pub fn set_water_input(&mut self, value: i32) {
        self.water_input = value.clamp(0, MAX_WATER);
    }

    pub fn set_water_output(&mut self, value: i32) {
        self.water_output = value.clamp(0, MAX_WATER);
    }

    pub fn add_water_input(&mut self, amount: i32) {
        if amount <= 0 || self.water_input >= MAX_WATER {
            return;
        }
        self.water_input = MAX_WATER.min(self.water_input + amount);
    }

    pub fn drain_water_output(&mut self, amount: i32) -> i32 {
        if amount <= 0 || self.water_output <= 0 {
            return 0;
        }
        let drained = self.water_output.min(amount);
        self.water_output -= drained;
        drained
    }

    pub fn can_collect_source(&self, game_time: u64) -> bool {
        game_time % SOURCE_INTERVAL == 0 && self.water_input + SOURCE_WATER_GAIN <= MAX_WATER
    }

    pub fn can_collect_dripstone(&self, game_time: u64) -> bool {
        game_time % DRIPSTONE_INTERVAL == 0 && self.water_input + DRIPSTONE_WATER_GAIN <= MAX_WATER
    }

    pub fn can_process(
        &self,
        bottle: Option<Held<'_>>,
        water_out: Option<Held<'_>>,
        salt_out: Option<Held<'_>>,
        max_stack: impl Fn(&str) -> u32,
    ) -> bool {
        let has_water = self.water_input >= WATER_PER_CYCLE
            || bottle.is_some_and(|b| b.item == "sandstorm:brackish_water_bottle");
        if !has_water {
            return false;
        }
        if let Some(out) = water_out {
            if out.item != "sandstorm:potable_water_bottle" || out.count >= max_stack(out.item) {
                return false;
            }
        }
        if let Some(salt) = salt_out {
            if salt.item != "sandstorm:mineral_salt" || salt.count + SALT_PER_CYCLE > max_stack(salt.item) {
                return false;
            }
        }
        true
    }

    pub fn consume_for_cycle(&mut self) -> bool {
        if self.water_input >= WATER_PER_CYCLE {
            self.water_input -= WATER_PER_CYCLE;
            return false;
        }
        true
    }

    pub fn finish_cycle(&mut self) {
        self.water_output = MAX_WATER.min(self.water_output + WATER_PER_CYCLE);
    }

    pub fn remove_potable_bottles(&mut self, count: u32) {
        self.water_output = (self.water_output - WATER_PER_CYCLE * count as i32).max(0);
    }
}

pub fn has_filter_cartridge(slot: Option<Held<'_>>) -> bool {
    slot.is_some_and(|stack| stack.item == "sandstorm:filter_cartridge")
}

pub fn wear_cartridge(damage: i32, max_damage: i32) -> Option<i32> {
    let next = damage + 1;
    if next >= max_damage { None } else { Some(next) }
}

#[cfg(test)]
mod desalination_rules {
    use super::*;

    fn h(item: &str, count: u32) -> Option<Held<'_>> {
        Some(Held { item, count })
    }

    fn limit(_: &str) -> u32 {
        64
    }

    #[test]
    fn initial_state_matches_the_java_defaults() {
        let tanks = Tanks::default();
        assert_eq!(tanks.water_input(), 0);
        assert_eq!(tanks.water_output(), 0);
        assert_eq!(MAX_WATER, 4000);
        assert!(!has_filter_cartridge(None));
    }

    #[test]
    fn water_collection_respects_interval_and_capacity() {
        let mut tanks = Tanks::default();
        assert!(tanks.can_collect_source(20));
        assert!(!tanks.can_collect_source(21));
        assert!(tanks.can_collect_dripstone(40));
        assert!(!tanks.can_collect_dripstone(20));
        tanks.set_water_input(3500);
        assert!(!tanks.can_collect_source(20));
        assert!(tanks.can_collect_dripstone(40));
        tanks.add_water_input(1000);
        assert_eq!(tanks.water_input(), MAX_WATER);
    }

    #[test]
    fn processing_needs_water_and_free_output_slots() {
        let mut tanks = Tanks::default();
        assert!(!tanks.can_process(None, None, None, limit));
        assert!(tanks.can_process(h("sandstorm:brackish_water_bottle", 1), None, None, limit));
        tanks.set_water_input(250);
        assert!(tanks.can_process(None, None, None, limit));
        assert!(!tanks.can_process(None, h("minecraft:glass_bottle", 1), None, limit));
        assert!(!tanks.can_process(None, h("sandstorm:potable_water_bottle", 64), None, limit));
        assert!(!tanks.can_process(None, None, h("sandstorm:mineral_salt", 63), limit));
        assert!(tanks.can_process(None, None, h("sandstorm:mineral_salt", 62), limit));
    }

    #[test]
    fn a_cycle_spends_tank_water_before_bottles_and_fills_the_output_tank() {
        let mut tanks = Tanks::default();
        tanks.set_water_input(250);
        assert!(!tanks.consume_for_cycle());
        assert_eq!(tanks.water_input(), 0);
        assert!(tanks.consume_for_cycle());
        tanks.finish_cycle();
        assert_eq!(tanks.water_output(), 250);
        assert_eq!(tanks.drain_water_output(1000), 250);
        assert_eq!(tanks.water_output(), 0);
        tanks.set_water_output(1000);
        tanks.remove_potable_bottles(2);
        assert_eq!(tanks.water_output(), 500);
    }

    #[test]
    fn cartridge_wears_out_at_max_damage() {
        assert!(has_filter_cartridge(h("sandstorm:filter_cartridge", 1)));
        assert_eq!(wear_cartridge(0, 10), Some(1));
        assert_eq!(wear_cartridge(9, 10), None);
    }
}
