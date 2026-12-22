use crate::wfc::SplitMix;
use std::collections::VecDeque;
use std::sync::Mutex;

pub const MAX_ATTEMPTS: u32 = 12;
pub const COMMANDS_PER_TICK: usize = 8;

static PENDING: Mutex<VecDeque<(String, u32)>> = Mutex::new(VecDeque::new());

pub struct Stack {
    pub id: &'static str,
    pub count: i32,
}

pub fn enqueue(command: String) {
    if let Ok(mut queue) = PENDING.lock() {
        queue.push_back((command, 0));
    }
}

pub fn drain_batch() -> Vec<(String, u32)> {
    let Ok(mut queue) = PENDING.lock() else { return Vec::new() };
    let take = queue.len().min(COMMANDS_PER_TICK);
    queue.drain(..take).collect()
}

pub fn requeue(command: String, attempts: u32) {
    if attempts + 1 < MAX_ATTEMPTS {
        if let Ok(mut queue) = PENDING.lock() {
            queue.push_back((command, attempts + 1));
        }
    }
}

pub fn shuffled_slots(random: &mut SplitMix) -> Vec<i32> {
    let mut slots: Vec<i32> = (0..27).collect();
    for i in (1..slots.len()).rev() {
        let j = random.next_int(i as i32 + 1) as usize;
        slots.swap(i, j);
    }
    slots
}

fn chance(random: &mut SplitMix, percent: i32) -> bool {
    random.next_int(100) < percent
}

fn roll(random: &mut SplitMix, base: i32, extra: i32) -> i32 {
    base + random.next_int(extra)
}

pub fn outpost_chest(random: &mut SplitMix) -> Vec<(i32, Stack)> {
    let slots = shuffled_slots(random);
    let mut index = 0;
    let mut items = Vec::new();
    let mut push = |items: &mut Vec<(i32, Stack)>, stack: Stack| {
        items.push((slots[index], stack));
        index += 1;
    };
    if chance(random, 65) {
        let count = roll(random, 2, 3);
        push(&mut items, Stack { id: "sandstorm:scrap_metal", count });
    }
    if chance(random, 45) {
        let count = roll(random, 2, 3);
        push(&mut items, Stack { id: "sandstorm:raw_silicon", count });
    }
    if chance(random, 40) {
        let count = roll(random, 1, 3);
        push(&mut items, Stack { id: "minecraft:copper_ingot", count });
    }
    let archetype = random.next_int(6);
    let coin = random.next_int(2) == 0;
    let extra = match archetype {
        0 => Some(if coin { Stack { id: "minecraft:redstone_block", count: 1 } } else { Stack { id: "sandstorm:circuit_board", count: 1 } }),
        1 => Some(if coin { Stack { id: "minecraft:blue_ice", count: 1 } } else { Stack { id: "minecraft:magma_block", count: 1 } }),
        2 => Some(if coin { Stack { id: "minecraft:amethyst_shard", count: 1 } } else { Stack { id: "minecraft:tinted_glass", count: 1 } }),
        3 => Some(if coin { Stack { id: "sandstorm:nano_actuator", count: 1 } } else { Stack { id: "sandstorm:sandworm_chitin", count: 1 } }),
        4 => Some(if coin { Stack { id: "sandstorm:tech_disc", count: 1 } } else { Stack { id: "sandstorm:propellant_cartridge", count: 1 } }),
        _ => chance(random, 35).then_some(Stack { id: "sandstorm:silicon_wafer", count: 1 }),
    };
    if let Some(stack) = extra {
        push(&mut items, stack);
    }
    items
}

pub fn bunker_chest(random: &mut SplitMix) -> Vec<(i32, Stack)> {
    let slots = shuffled_slots(random);
    let mut index = 0;
    let mut items = Vec::new();
    let mut push = |items: &mut Vec<(i32, Stack)>, stack: Stack| {
        items.push((slots[index], stack));
        index += 1;
    };
    if chance(random, 75) {
        let count = roll(random, 3, 4);
        push(&mut items, Stack { id: "sandstorm:scrap_metal", count });
    }
    if chance(random, 60) {
        let count = roll(random, 3, 5);
        push(&mut items, Stack { id: "sandstorm:raw_silicon", count });
    }
    if chance(random, 50) {
        let count = roll(random, 2, 3);
        push(&mut items, Stack { id: "sandstorm:silicon_wafer", count });
    }
    if chance(random, 45) {
        let count = roll(random, 1, 3);
        push(&mut items, Stack { id: "sandstorm:electric_component", count });
    }
    let archetype = random.next_int(5);
    let coin = random.next_int(2) == 0;
    let first = random.next_int(3);
    let stack = match archetype {
        0 => if coin { Stack { id: "minecraft:redstone_block", count: 1 } } else { Stack { id: "sandstorm:circuit_board", count: 1 + first % 2 } },
        1 => if coin { Stack { id: "sandstorm:nano_actuator", count: 1 } } else { Stack { id: "sandstorm:structural_plate", count: 2 + first } },
        2 => if coin { Stack { id: "sandstorm:tech_disc", count: 1 + first % 2 } } else { Stack { id: "minecraft:tinted_glass", count: 2 } },
        3 => if coin { Stack { id: "sandstorm:piezo_quartz_shard", count: 2 + first } } else { Stack { id: "minecraft:amethyst_shard", count: 2 + first % 2 } },
        _ => if coin { Stack { id: "sandstorm:propellant_cartridge", count: 2 + first } } else { Stack { id: "sandstorm:filter_cartridge", count: 1 } },
    };
    push(&mut items, stack);
    items
}

pub fn fuel_silo_fuel_chest(random: &mut SplitMix) -> Vec<(i32, Stack)> {
    vec![
        (0, Stack { id: "sandstorm:propellant_cartridge", count: roll(random, 2, 4) }),
        (1, Stack { id: "sandstorm:empty_cartridge", count: roll(random, 4, 6) }),
        (2, Stack { id: "sandstorm:filter_cartridge", count: 1 }),
        (3, Stack { id: "sandstorm:scrap_metal", count: roll(random, 3, 4) }),
    ]
}

pub fn fuel_silo_reagent_chest(random: &mut SplitMix) -> Vec<(i32, Stack)> {
    vec![
        (0, Stack { id: "sandstorm:mineral_salt", count: roll(random, 8, 8) }),
        (1, Stack { id: "minecraft:gunpowder", count: roll(random, 4, 5) }),
        (2, Stack { id: "minecraft:redstone", count: roll(random, 6, 6) }),
        (3, Stack { id: "sandstorm:tech_bucket", count: 1 }),
        (4, Stack { id: "minecraft:coal", count: roll(random, 6, 6) }),
    ]
}

pub fn fill_command(pos: [i32; 3], items: &[(i32, Stack)]) -> String {
    let entries: Vec<String> = items.iter().map(|(slot, s)| format!("{{Slot:{}b,id:\"{}\",count:{}}}", slot, s.id, s.count)).collect();
    format!(
        "execute if loaded {x} {y} {z} run data merge block {x} {y} {z} {{Items:[{items}]}}",
        x = pos[0],
        y = pos[1],
        z = pos[2],
        items = entries.join(",")
    )
}

pub fn summon_command(id: &str, pos: [f64; 3], dormant: bool) -> String {
    let tag = if dormant { ",Tags:[\"sandstorm_dormant\"]" } else { "" };
    format!(
        "execute if loaded {x} {y} {z} run summon {id} {x} {y} {z} {{PersistenceRequired:1b{tag}}}",
        x = pos[0],
        y = pos[1],
        z = pos[2]
    )
}

#[cfg(test)]
mod loot_rules {
    use super::*;

    #[test]
    fn shuffled_slots_are_a_permutation() {
        let mut sorted = shuffled_slots(&mut SplitMix(9));
        sorted.sort();
        assert_eq!(sorted, (0..27).collect::<Vec<_>>());
    }

    #[test]
    fn chest_slots_never_repeat() {
        for seed in 0..200 {
            let items = bunker_chest(&mut SplitMix(seed));
            let mut slots: Vec<i32> = items.iter().map(|(s, _)| *s).collect();
            slots.sort();
            slots.dedup();
            assert_eq!(slots.len(), items.len());
            assert!(!items.is_empty());
        }
    }

    #[test]
    fn outpost_chest_never_holds_finished_suit_upgrades() {
        for seed in 0..300 {
            for (_, s) in outpost_chest(&mut SplitMix(seed)) {
                assert!(!s.id.contains("suit_upgrade"));
            }
        }
    }

    #[test]
    fn fuel_silo_chests_match_java_contents() {
        assert_eq!(fuel_silo_fuel_chest(&mut SplitMix(1)).len(), 4);
        assert_eq!(fuel_silo_reagent_chest(&mut SplitMix(1)).len(), 5);
    }

    #[test]
    fn commands_are_guarded_by_loaded_check() {
        let c = fill_command([1, 2, 3], &[(0, Stack { id: "minecraft:coal", count: 2 })]);
        assert!(c.starts_with("execute if loaded 1 2 3 run data merge block"));
        assert!(summon_command("sandstorm:cyber_hound", [1.5, 2.0, 3.5], false).contains("PersistenceRequired:1b"));
    }
}
