use super::*;

#[path = "ship_java_dump.rs"]
mod dump;

fn height(scenario: i32, x: i32, z: i32) -> i32 {
    match scenario {
        1 => 72 + (x.rem_euclid(24) - 12).abs() / 2 + (z.rem_euclid(18) - 9).abs() / 2,
        2 if (10..=30).contains(&x) && (-30..=0).contains(&z) => 95,
        2 => 75,
        _ => 79,
    }
}

fn terrain(scenario: i32, pos: [i32; 3]) -> &'static str {
    let [x, y, z] = pos;
    let top = height(scenario, x, z);
    if scenario == 3 {
        if pos == [1, 73, 5] {
            return "minecraft:chest";
        }
        if pos == [1, 74, 6] {
            return "minecraft:torch";
        }
        if pos == [-3, 78, -2] {
            return "minecraft:trapped_chest";
        }
        if (70..=75).contains(&y) && (-5..=5).contains(&x) && (-6..=8).contains(&z) {
            return "minecraft:air";
        }
        if y == top + 1 && (x * 7 + z).rem_euclid(11) == 0 {
            return "minecraft:dead_bush";
        }
    }
    if y > top {
        "minecraft:air"
    } else if y > top - 4 {
        if scenario == 2 { "minecraft:stone" } else { "minecraft:sand" }
    } else if y > top - 12 {
        "minecraft:sandstone"
    } else {
        "minecraft:stone"
    }
}

fn canonical(state: &str) -> String {
    let Some((name, rest)) = state.split_once('[') else { return state.to_string() };
    let kept: Vec<&str> = rest
        .trim_end_matches(']')
        .split(',')
        .filter(|p| !matches!(*p, "axis=y" | "type=bottom" | "waterlogged=false" | "lit=false"))
        .collect();
    if kept.is_empty() { name.to_string() } else { format!("{name}[{}]", kept.join(",")) }
}

fn template() -> Vec<([i32; 3], &'static str)> {
    dump::TEMPLATE_DATA
        .lines()
        .filter(|line| !line.is_empty())
        .map(|line| {
            let mut parts = line.splitn(4, ' ');
            let mut next = || parts.next().unwrap();
            let pos = [next().parse().unwrap(), next().parse().unwrap(), next().parse().unwrap()];
            (pos, next())
        })
        .collect()
}

#[derive(Default)]
struct Recorded {
    scenario: i32,
    surface_y: i32,
    bonus: bool,
    blocks: BTreeMap<[i32; 3], String>,
    loot: Vec<[i32; 3]>,
    energy: Vec<([i32; 3], i32)>,
}

fn recorded() -> Vec<Recorded> {
    let mut all: Vec<Recorded> = Vec::new();
    for line in dump::JAVA_DUMP.lines().filter(|line| !line.is_empty()) {
        let p: Vec<&str> = line.split(' ').collect();
        let n = |i: usize| p[i].parse::<i32>().unwrap();
        if p[0] == "S" {
            all.push(Recorded { scenario: n(1), surface_y: n(2), bonus: n(3) == 1, ..Recorded::default() });
            continue;
        }
        let entry = all.last_mut().unwrap();
        let pos = [n(1), n(2), n(3)];
        match p[0] {
            "B" => {
                for dx in 0..n(4) {
                    entry.blocks.insert([pos[0] + dx, pos[1], pos[2]], canonical(p[5]));
                }
            }
            "L" => entry.loot.push(pos),
            "E" => entry.energy.push((pos, n(4))),
            other => panic!("unknown record {other}"),
        }
    }
    all
}

fn first_free(scenario: i32) -> Vec<i32> {
    sample_columns()
        .into_iter()
        .map(|(x, z)| (MIN_Y..200).rev().find(|y| !is_air(terrain(scenario, [x, *y, z]))).unwrap() + 1)
        .collect()
}

fn difference(expected: &BTreeMap<[i32; 3], String>, actual: &BTreeMap<[i32; 3], String>) -> Vec<String> {
    let mut found: Vec<String> = expected
        .iter()
        .filter(|(pos, state)| actual.get(*pos) != Some(*state))
        .map(|(pos, state)| format!("{pos:?} java={state} rust={:?}", actual.get(pos)))
        .collect();
    found.extend(actual.iter().filter(|(pos, _)| !expected.contains_key(*pos)).map(|(pos, state)| format!("{pos:?} extra={state}")));
    found
}

#[test]
fn rust_places_exactly_what_java_places() {
    let template = template();
    let all = recorded();
    assert_eq!(all.len(), 4);
    for java in all {
        let scenario = java.scenario;
        let mut site = Site::new(move |pos| terrain(scenario, pos));
        let surface_y = choose_surface(&mut site, &first_free(scenario));
        assert_eq!(surface_y, java.surface_y, "scenario {scenario}");
        land(&mut site, surface_y, java.bonus, &template);
        revisit(&mut site, surface_y, java.bonus, DESIGN_VERSION, &template);
        Ship { site: &mut site, cabin: [0, surface_y + 1, 4], bonus: java.bonus }.safe_pocket();
        assert_eq!(site.crate_loot.into_iter().collect::<Vec<_>>(), java.loot, "scenario {scenario}");
        assert_eq!(java.energy, vec![([0, surface_y + 7, 5], STORED_ENERGY)], "scenario {scenario}");
        let actual: BTreeMap<[i32; 3], String> = site
            .changes()
            .into_iter()
            .filter(|(pos, state)| canonical(state) != canonical(terrain(scenario, *pos)))
            .map(|(pos, state)| (pos, canonical(state)))
            .collect();
        let found = difference(&java.blocks, &actual);
        assert!(found.is_empty(), "scenario {scenario}: {} differences, first {:?}", found.len(), &found[..found.len().min(10)]);
    }
}

#[test]
fn rebuilding_an_intact_ship_changes_nothing() {
    let template = template();
    let mut site = Site::new(|pos| terrain(0, pos));
    land(&mut site, 79, false, &template);
    let built = site.changes();
    let mut again = Site::new(|pos| built.get(&pos).copied().unwrap_or_else(|| terrain(0, pos)));
    revisit(&mut again, 79, false, DESIGN_VERSION, &template);
    assert_eq!(again.changes().keys().collect::<Vec<_>>(), Vec::<&[i32; 3]>::new());
}

#[test]
fn a_placed_block_with_extra_properties_is_left_alone() {
    assert!(satisfies("sandstorm:sandstone_furnace[facing=west,lit=true]", "sandstorm:sandstone_furnace[facing=west]"));
    assert!(!satisfies("sandstorm:sandstone_furnace[facing=east,lit=false]", "sandstorm:sandstone_furnace[facing=west]"));
    assert!(!satisfies("minecraft:sand", "minecraft:air"));
}

#[test]
fn a_ship_with_missing_chunks_is_repaired() {
    let template = template();
    let mut site = Site::new(|pos| terrain(0, pos));
    land(&mut site, 79, false, &template);
    let built = site.changes();
    let holes = |pos: [i32; 3]| pos[0] < 0 || pos[2] < 0;
    let damaged = |pos: [i32; 3]| built.get(&pos).copied().filter(|_| !holes(pos)).unwrap_or_else(|| terrain(0, pos));
    let mut again = Site::new(damaged);
    revisit(&mut again, 79, false, 0, &template);
    let repairs = again.changes();
    let wrong = built
        .iter()
        .filter(|(pos, state)| holes(**pos) && repairs.get(*pos).copied().unwrap_or_else(|| damaged(**pos)) != **state)
        .count();
    assert!(wrong * 100 < built.len(), "{wrong} of {} still differ", built.len());
}
