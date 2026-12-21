pub const MAX_WATER: i32 = 3000;
pub const MAX_PROGRESS: i32 = 200;
pub const WATER_PER_CYCLE: i32 = 250;
pub const BUCKET_WATER: i32 = 1000;
pub const PUSH_INTERVAL: u64 = 10;
pub const NIGHT_SKY_DARKEN: i32 = 4;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Held<'a> {
    pub item: &'a str,
    pub count: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fill {
    PotableBottle,
    WaterBucket,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Face {
    Up,
    Down,
    Side,
}

pub const CONTAINER_SIZE: usize = 2;

pub fn can_place_item(slot: usize, item: &str) -> bool {
    slot == 0 && matches!(item, "minecraft:glass_bottle" | "minecraft:bucket")
}

pub fn can_take_item(slot: usize) -> bool {
    slot == 1
}

pub fn slots_for_face(face: Face) -> Vec<usize> {
    match face {
        Face::Up => vec![0],
        Face::Down => vec![1],
        Face::Side => vec![],
    }
}

pub fn fluid_exposure(face: Face) -> (bool, bool) {
    (face == Face::Down, false)
}

pub fn percentage(value: i32, max: i32) -> f32 {
    if max <= 0 { 0.0 } else { value as f32 / max as f32 }
}

#[derive(Default)]
pub struct DewCondenser {
    water: i32,
    progress: i32,
}

impl DewCondenser {
    pub fn new(water: i32, progress: i32) -> Self {
        Self { water: water.clamp(0, MAX_WATER), progress: progress.max(0) }
    }

    pub fn water(&self) -> i32 {
        self.water
    }

    pub fn progress(&self) -> i32 {
        self.progress
    }

    pub fn status(&self, can_see_sky: bool, sky_darken: i32) -> i32 {
        if self.water >= MAX_WATER {
            return 3;
        }
        if !can_see_sky {
            return 0;
        }
        if sky_darken >= NIGHT_SKY_DARKEN { 2 } else { 1 }
    }

    pub fn water_level(&self) -> i32 {
        match self.water {
            w if w <= 0 => 0,
            w if w < 1000 => 1,
            w if w < 2500 => 2,
            _ => 3,
        }
    }

    pub fn tick(&mut self, can_see_sky: bool, sky_darken: i32) -> bool {
        let is_full = self.water >= MAX_WATER;
        let is_night = sky_darken >= NIGHT_SKY_DARKEN;
        if !is_full && can_see_sky && is_night {
            self.progress += 1;
            if self.progress >= MAX_PROGRESS {
                self.progress = 0;
                self.water = MAX_WATER.min(self.water + WATER_PER_CYCLE);
                return true;
            }
        } else if self.progress > 0 && (!can_see_sky || !is_night) {
            self.progress = (self.progress - 1).max(0);
        }
        false
    }

    pub fn try_fill(
        &mut self,
        input: Option<Held<'_>>,
        output: Option<Held<'_>>,
        max_stack: impl Fn(&str) -> u32,
    ) -> Option<Fill> {
        let input = input?;
        if input.item == "minecraft:glass_bottle" && self.water >= WATER_PER_CYCLE {
            let fits = match output {
                None => true,
                Some(out) => out.item == "sandstorm:potable_water_bottle" && out.count < max_stack(out.item),
            };
            if fits {
                self.water -= WATER_PER_CYCLE;
                return Some(Fill::PotableBottle);
            }
        } else if input.item == "minecraft:bucket" && self.water >= BUCKET_WATER && output.is_none() {
            self.water -= BUCKET_WATER;
            return Some(Fill::WaterBucket);
        }
        None
    }

    pub fn should_push_down(&self, game_time: u64) -> bool {
        self.water > 0 && game_time % PUSH_INTERVAL == 0
    }

    pub fn drain(&mut self, amount: i32) -> i32 {
        if amount <= 0 {
            return 0;
        }
        let drained = self.water.min(amount);
        self.water -= drained;
        drained
    }
}

#[cfg(test)]
mod dew_condenser_rules {
    use super::*;

    fn h(item: &str, count: u32) -> Option<Held<'_>> {
        Some(Held { item, count })
    }

    fn limit(_: &str) -> u32 {
        64
    }

    #[test]
    fn water_level_thresholds_match_java() {
        let level = |water| DewCondenser::new(water, 0).water_level();
        assert_eq!([level(0), level(1), level(999), level(1000), level(2499), level(2500), level(3000)], [0, 1, 1, 2, 2, 3, 3]);
    }

    #[test]
    fn status_reports_full_blocked_day_and_night() {
        let empty = DewCondenser::default();
        assert_eq!(empty.status(false, 0), 0);
        assert_eq!(empty.status(true, 3), 1);
        assert_eq!(empty.status(true, 4), 2);
        assert_eq!(DewCondenser::new(MAX_WATER, 0).status(false, 0), 3);
    }

    #[test]
    fn condenses_only_at_night_under_open_sky_and_decays_otherwise() {
        let mut condenser = DewCondenser::default();
        for _ in 0..(MAX_PROGRESS - 1) {
            assert!(!condenser.tick(true, 4));
        }
        assert!(condenser.tick(true, 4));
        assert_eq!(condenser.water(), 250);
        assert_eq!(condenser.progress(), 0);
        let mut idle = DewCondenser::new(0, 5);
        idle.tick(true, 0);
        assert_eq!(idle.progress(), 4);
        idle.tick(false, 4);
        assert_eq!(idle.progress(), 3);
        let mut full = DewCondenser::new(MAX_WATER, 0);
        assert!(!full.tick(true, 4));
        assert_eq!(full.progress(), 0);
    }

    #[test]
    fn fills_bottles_and_buckets_respecting_output_slot() {
        let mut condenser = DewCondenser::new(1250, 0);
        assert_eq!(condenser.try_fill(h("minecraft:glass_bottle", 1), None, limit), Some(Fill::PotableBottle));
        assert_eq!(condenser.water(), 1000);
        assert_eq!(condenser.try_fill(h("minecraft:glass_bottle", 1), h("minecraft:dirt", 1), limit), None);
        assert_eq!(condenser.try_fill(h("minecraft:glass_bottle", 1), h("sandstorm:potable_water_bottle", 64), limit), None);
        assert_eq!(condenser.try_fill(h("minecraft:bucket", 1), h("minecraft:water_bucket", 1), limit), None);
        assert_eq!(condenser.try_fill(h("minecraft:bucket", 1), None, limit), Some(Fill::WaterBucket));
        assert_eq!(condenser.water(), 0);
        assert_eq!(condenser.try_fill(h("minecraft:bucket", 1), None, limit), None);
        assert_eq!(condenser.try_fill(None, None, limit), None);
    }

    #[test]
    fn pushes_down_every_ten_ticks_and_drains() {
        let mut condenser = DewCondenser::new(300, 0);
        assert!(condenser.should_push_down(10));
        assert!(!condenser.should_push_down(11));
        assert_eq!(condenser.drain(250), 250);
        assert_eq!(condenser.drain(250), 50);
        assert!(!condenser.should_push_down(10));
    }
}
