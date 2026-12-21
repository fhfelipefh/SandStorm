pub const MAX_PROGRESS: i32 = 100;
pub const SALT_SLOT: usize = 0;
pub const FLUID_SLOT: usize = 1;
pub const CARTRIDGE_SLOT: usize = 2;
pub const BATTERY_SLOT: usize = 3;
pub const OUTPUT_SLOT: usize = 4;
pub const OUTPUT_ITEM: &str = "sandstorm:propellant_cartridge";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Held<'a> {
    pub item: &'a str,
    pub count: u32,
}

pub fn can_process(
    salt: Option<Held<'_>>,
    fluid: Option<Held<'_>>,
    cartridge: Option<Held<'_>>,
    output: Option<Held<'_>>,
    max_stack: impl Fn(&str) -> u32,
) -> bool {
    if salt.is_none_or(|s| s.item != "sandstorm:mineral_salt") {
        return false;
    }
    let fluid_ok = fluid.is_some_and(|f| {
        f.item == "sandstorm:potable_water_bottle" || f.item == "sandstorm:brackish_water_bottle"
    });
    if !fluid_ok {
        return false;
    }
    if cartridge.is_none_or(|c| c.item != "sandstorm:empty_cartridge") {
        return false;
    }
    match output {
        None => true,
        Some(out) => out.item == OUTPUT_ITEM && out.count < max_stack(out.item).max(16),
    }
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
    fn needs_salt_fluid_and_cartridge() {
        let salt = h("sandstorm:mineral_salt", 1);
        let cartridge = h("sandstorm:empty_cartridge", 1);
        for fluid in ["sandstorm:potable_water_bottle", "sandstorm:brackish_water_bottle"] {
            assert!(can_process(salt, h(fluid, 1), cartridge, None, limit));
        }
        let fluid = h("sandstorm:potable_water_bottle", 1);
        assert!(!can_process(None, fluid, cartridge, None, limit));
        assert!(!can_process(h("minecraft:sugar", 1), fluid, cartridge, None, limit));
        assert!(!can_process(salt, h("minecraft:water_bucket", 1), cartridge, None, limit));
        assert!(!can_process(salt, None, cartridge, None, limit));
        assert!(!can_process(salt, fluid, None, None, limit));
        assert!(!can_process(salt, fluid, h("minecraft:glass_bottle", 1), None, limit));
    }

    #[test]
    fn output_accepts_only_propellant_below_the_stack_limit() {
        let salt = h("sandstorm:mineral_salt", 1);
        let fluid = h("sandstorm:potable_water_bottle", 1);
        let cartridge = h("sandstorm:empty_cartridge", 1);
        assert!(can_process(salt, fluid, cartridge, h(OUTPUT_ITEM, 63), limit));
        assert!(!can_process(salt, fluid, cartridge, h(OUTPUT_ITEM, 64), limit));
        assert!(!can_process(salt, fluid, cartridge, h("minecraft:dirt", 1), limit));
        assert!(can_process(salt, fluid, cartridge, h(OUTPUT_ITEM, 15), |_| 1));
        assert!(!can_process(salt, fluid, cartridge, h(OUTPUT_ITEM, 16), |_| 1));
    }

    #[test]
    fn slot_layout_matches_java() {
        assert_eq!([SALT_SLOT, FLUID_SLOT, CARTRIDGE_SLOT, BATTERY_SLOT, OUTPUT_SLOT], [0, 1, 2, 3, 4]);
        assert_eq!(MAX_PROGRESS, 100);
    }
}
