pub const MAX_PROGRESS: i32 = 120;
pub const SEED_SLOT: usize = 0;
pub const WATER_SLOT: usize = 1;
pub const NUTRIENT_SLOT: usize = 2;
pub const HARVEST_SLOT: usize = 3;
pub const BYPRODUCT_SLOT: usize = 4;
pub const DOME_PROGRESS_BONUS: i32 = 2;
pub const DOME_CHECK_INTERVAL: u64 = 40;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Held<'a> {
    pub item: &'a str,
    pub count: u32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Produced {
    pub item: &'static str,
    pub count: u32,
}

pub fn is_valid_seed(item: &str) -> bool {
    matches!(
        item,
        "minecraft:wheat_seeds"
            | "minecraft:carrot"
            | "minecraft:potato"
            | "minecraft:beetroot_seeds"
            | "minecraft:melon_seeds"
            | "minecraft:pumpkin_seeds"
            | "minecraft:nether_wart"
            | "sandstorm:xeno_grass_seeds"
            | "sandstorm:halophyte_plant"
    )
}

pub fn is_valid_hydration(item: &str) -> bool {
    matches!(item, "sandstorm:potable_water_bottle" | "minecraft:potion" | "minecraft:water_bucket")
}

pub fn byproduct(water: &str) -> Produced {
    if water == "minecraft:water_bucket" {
        Produced { item: "minecraft:bucket", count: 1 }
    } else {
        Produced { item: "minecraft:glass_bottle", count: 1 }
    }
}

pub fn harvest(seed: &str, inside_dome: bool) -> Option<Produced> {
    let bonus = u32::from(inside_dome);
    let (item, base) = match seed {
        "minecraft:wheat_seeds" => ("minecraft:wheat", 2),
        "minecraft:carrot" => ("minecraft:carrot", 3),
        "minecraft:potato" => ("minecraft:potato", 3),
        "minecraft:beetroot_seeds" => ("minecraft:beetroot", 2),
        "minecraft:melon_seeds" => ("minecraft:melon_slice", 4),
        "minecraft:pumpkin_seeds" => ("minecraft:pumpkin", 1),
        "minecraft:nether_wart" => ("minecraft:nether_wart", 3),
        "sandstorm:xeno_grass_seeds" => ("sandstorm:xeno_grass_seeds", 3),
        "sandstorm:halophyte_plant" => ("sandstorm:halophyte_plant", 2),
        _ => return None,
    };
    Some(Produced { item, count: base + bonus })
}

fn fits(current: Option<Held<'_>>, target: &Produced, max_stack: &impl Fn(&str) -> u32) -> bool {
    match current {
        None => true,
        Some(held) => held.item == target.item && held.count + target.count <= max_stack(held.item),
    }
}

pub fn can_process(
    seed: Option<Held<'_>>,
    water: Option<Held<'_>>,
    nutrient: Option<Held<'_>>,
    harvest_slot: Option<Held<'_>>,
    byproduct_slot: Option<Held<'_>>,
    inside_dome: bool,
    max_stack: impl Fn(&str) -> u32,
) -> bool {
    let Some(seed) = seed else { return false };
    if !is_valid_seed(seed.item) {
        return false;
    }
    let Some(water) = water else { return false };
    if !is_valid_hydration(water.item) {
        return false;
    }
    if nutrient.is_none_or(|n| n.item != "sandstorm:mineral_salt") {
        return false;
    }
    let Some(target) = harvest(seed.item, inside_dome) else { return false };
    if !fits(harvest_slot, &target, &max_stack) {
        return false;
    }
    fits(byproduct_slot, &byproduct(water.item), &max_stack)
}

pub fn effective_progress_step(processing: bool, inside_dome: bool, progress: i32, max_progress: i32) -> i32 {
    if processing && inside_dome {
        return max_progress.min(progress + DOME_PROGRESS_BONUS);
    }
    progress
}

#[cfg(test)]
mod tests {
    use super::*;

    fn h(item: &str, count: u32) -> Option<Held<'_>> {
        Some(Held { item, count })
    }

    fn limit(_: &str) -> u32 {
        64
    }

    #[test]
    fn harvest_table_matches_java_with_and_without_dome() {
        let table = [
            ("minecraft:wheat_seeds", "minecraft:wheat", 2),
            ("minecraft:carrot", "minecraft:carrot", 3),
            ("minecraft:potato", "minecraft:potato", 3),
            ("minecraft:beetroot_seeds", "minecraft:beetroot", 2),
            ("minecraft:melon_seeds", "minecraft:melon_slice", 4),
            ("minecraft:pumpkin_seeds", "minecraft:pumpkin", 1),
            ("minecraft:nether_wart", "minecraft:nether_wart", 3),
            ("sandstorm:xeno_grass_seeds", "sandstorm:xeno_grass_seeds", 3),
            ("sandstorm:halophyte_plant", "sandstorm:halophyte_plant", 2),
        ];
        for (seed, item, count) in table {
            assert_eq!(harvest(seed, false), Some(Produced { item, count }), "{seed}");
            assert_eq!(harvest(seed, true), Some(Produced { item, count: count + 1 }), "{seed} dome");
            assert!(is_valid_seed(seed));
        }
        assert_eq!(harvest("minecraft:dirt", false), None);
        assert!(!is_valid_seed("minecraft:dirt"));
    }

    #[test]
    fn hydration_items_and_byproducts() {
        assert!(is_valid_hydration("sandstorm:potable_water_bottle"));
        assert!(is_valid_hydration("minecraft:potion"));
        assert!(is_valid_hydration("minecraft:water_bucket"));
        assert!(!is_valid_hydration("minecraft:water_bottle"));
        assert_eq!(byproduct("minecraft:water_bucket").item, "minecraft:bucket");
        assert_eq!(byproduct("minecraft:potion").item, "minecraft:glass_bottle");
    }

    #[test]
    fn processing_needs_seed_water_and_salt() {
        let ok = |seed, water, salt| {
            can_process(seed, water, salt, None, None, false, limit)
        };
        let salt = h("sandstorm:mineral_salt", 1);
        let water = h("sandstorm:potable_water_bottle", 1);
        assert!(ok(h("minecraft:wheat_seeds", 1), water, salt));
        assert!(!ok(None, water, salt));
        assert!(!ok(h("minecraft:dirt", 1), water, salt));
        assert!(!ok(h("minecraft:wheat_seeds", 1), None, salt));
        assert!(!ok(h("minecraft:wheat_seeds", 1), h("minecraft:stick", 1), salt));
        assert!(!ok(h("minecraft:wheat_seeds", 1), water, None));
        assert!(!ok(h("minecraft:wheat_seeds", 1), water, h("minecraft:sugar", 1)));
    }

    #[test]
    fn outputs_must_stack_with_existing_contents() {
        let seed = h("minecraft:wheat_seeds", 1);
        let water = h("sandstorm:potable_water_bottle", 1);
        let salt = h("sandstorm:mineral_salt", 1);
        assert!(!can_process(seed, water, salt, h("minecraft:carrot", 1), None, false, limit));
        assert!(can_process(seed, water, salt, h("minecraft:wheat", 62), None, false, limit));
        assert!(!can_process(seed, water, salt, h("minecraft:wheat", 63), None, false, limit));
        assert!(!can_process(seed, water, salt, None, h("minecraft:bucket", 1), false, limit));
        assert!(can_process(seed, water, salt, None, h("minecraft:glass_bottle", 1), false, limit));
        assert!(!can_process(seed, water, salt, None, h("minecraft:glass_bottle", 64), false, limit));
    }

    #[test]
    fn dome_adds_two_progress_capped_at_max() {
        assert_eq!(effective_progress_step(true, true, 10, 120), 12);
        assert_eq!(effective_progress_step(true, true, 119, 120), 120);
        assert_eq!(effective_progress_step(true, false, 10, 120), 10);
        assert_eq!(effective_progress_step(false, true, 10, 120), 10);
    }
}
