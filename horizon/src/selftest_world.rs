use crate::selftest_core::{
    Scenario, at, block_name, centre, data, entity_data, health, int, level, number, placed, same, spawn_natural,
    tagged_exists,
};
use mod_api::Tag;

const AT: [i32; 3] = [0, 0, 0];

const ENTITIES: [&str; 31] = [
    "sandworm", "cargo_drone", "excavator_vehicle", "megazord", "sandboard", "builder_drone", "cyborg_excavator",
    "cyborg_builder", "cyborg_harvester", "scrap_sentinel", "defective_sentinel", "curator_sentinel",
    "aquifer_beetle", "nomad_scavenger", "derelict_automaton", "cyber_hound", "cyber_mole", "cyber_steed",
    "laborer_unit", "scout_drone", "crawler_drone", "cybernetic_golem", "grazer", "fanghorn", "frostclaw",
    "glinthawk", "waterwing", "apex_sandworm", "warden_android", "seismic_scorpion", "scavenger_vulture",
];

const TRAPS: &[(&str, f64)] = &[
    ("kinetic_floor_spikes", 8.0),
    ("fiberglass_spikes", 2.0),
    ("neurotoxic_spikes", 3.5),
    ("electrified_spike_barrier", 4.0),
    ("titanium_spike_wall", 8.0),
    ("corrosive_chitin_spike_wall", 6.0),
    ("retractable_spike_wall", 10.0),
    ("serrated_jaw_trap", 9.0),
    ("piezo_shock_trap", 10.0),
    ("kinetic_ejector_trap", 4.0),
    ("thermal_vent_trap", 5.0),
    ("micro_singularity_trap", 8.0),
    ("nanite_quicksand", 2.0),
    ("seismic_decoy_trap", 6.0),
    ("cryo_freeze_mine", 8.0),
    ("nanite_web_snare", 4.0),
];

fn summon(scenario: &mut Scenario, kind: &str, pos: [i32; 3], tag: &str, extra: &str) {
    let [x, y, z] = centre(pos);
    scenario.run(format!("summon {kind} {x} {y} {z} {{Tags:[\"{tag}\"],PersistenceRequired:1b{extra}}}"));
}

fn cow(scenario: &mut Scenario, offset: [i32; 3], tag: &str) {
    let pos = scenario.pos(offset[0], offset[1], offset[2]);
    summon(
        scenario,
        "minecraft:cow",
        pos,
        tag,
        ",Health:40.0f,attributes:[{id:\"minecraft:max_health\",base:40.0d}]",
    );
}

fn pen(scenario: &mut Scenario) {
    for (dx, dz) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
        scenario.set([dx, 0, dz], "minecraft:glass").set([dx, 1, dz], "minecraft:glass");
    }
}

fn trap(index: usize, name: &str, damage: f64) -> Scenario {
    let mut scenario = placed(index, format!("trap_{name}"));
    pen(&mut scenario);
    let id = format!("sandstorm:{name}");
    scenario.set(AT, &id).expect_block(AT, &id);
    if name == "retractable_spike_wall" {
        scenario.set([0, -1, 0], "minecraft:redstone_block").wait(10).expect_prop(AT, "powered", "true");
    }
    let tag = format!("st_trap_{name}");
    cow(&mut scenario, [0, 1, 0], &tag);
    scenario.wait(match name {
        "retractable_spike_wall" => 15,
        "seismic_decoy_trap" => 90,
        _ => 40,
    });
    let probe = tag.clone();
    scenario.check(move |host| {
        let state: Vec<String> = ["charged", "active", "powered"]
            .iter()
            .filter_map(|key| {
                let value = level(host)?.block_property(host, pos_of(index), key)?;
                Some(format!("{key}={value}"))
            })
            .collect();
        match health(host, &probe) {
            Some(left) if left <= 40.0 - damage => Ok(()),
            Some(left) => Err(format!(
                "health after trap: at most {} vs {left} (cow at {}, block {state:?})",
                40.0 - damage,
                entity_data(host, &probe, "Pos").unwrap_or_default()
            )),
            None => Err(format!("health after trap: at most {} vs victim gone", 40.0 - damage)),
        }
    });
    scenario.run(format!("kill @e[tag={tag}]"));
    scenario
}

fn pos_of(index: usize) -> [i32; 3] {
    placed(index, "").at
}

fn piston(index: usize, name: &str, sticky: bool) -> Scenario {
    let mut scenario = placed(index, format!("piston_{name}"));
    let base = [0, 1, 0];
    let below = [0, 0, 0];
    let power = [-1, 1, 0];
    scenario
        .set(below, "sandstorm:solid_state_accumulator")
        .merge(below, "{mode:1,storedEnergy:5000}")
        .set(base, &format!("sandstorm:{name}[facing=east]"))
        .set([1, 1, 0], "minecraft:stone")
        .wait(30)
        .set(power, "minecraft:redstone_block")
        .wait(40)
        .expect_prop(base, "extended", "true")
        .expect_block([2, 1, 0], "minecraft:stone")
        .set(power, "minecraft:air")
        .wait(40)
        .expect_prop(base, "extended", "false")
        .expect_block([if sticky { 1 } else { 2 }, 1, 0], "minecraft:stone");
    scenario
}

fn spike_gate(index: usize) -> Scenario {
    let mut scenario = placed(index, "spike_gate_closes_on_signal_and_crushes_12");
    for (dx, dz) in [(-1, 0), (0, 1), (0, -1)] {
        scenario.set([dx, 0, dz], "minecraft:glass").set([dx, 1, dz], "minecraft:glass");
    }
    scenario
        .set([1, 0, 0], "minecraft:glass")
        .set(AT, "sandstorm:crushing_spike_gate[open=true]")
        .wait(20)
        .expect_prop(AT, "open", "true");
    cow(&mut scenario, AT, "st_gate");
    scenario.wait(10).set([1, 0, 0], "minecraft:redstone_block").wait(30).expect_prop(AT, "open", "false");
    scenario.check(|host| {
        let got = health(host, "st_gate").map_or_else(|| "victim gone".to_owned(), |v| v.to_string());
        same("health after crush", "28".to_owned(), got)
    });
    scenario.set([1, 0, 0], "minecraft:glass").wait(20).expect_prop(AT, "open", "true");
    scenario.run("kill @e[tag=st_gate]");
    let pos = scenario.pos(0, 0, 0);
    scenario.check(move |host| same("gate kept", "sandstorm:crushing_spike_gate".to_owned(), block_name(host, pos)));
    scenario
}

fn vault(index: usize) -> Scenario {
    let mut scenario = placed(index, "vault_door_redstone");
    scenario
        .set(AT, "sandstorm:vault_door_controller")
        .wait(5)
        .expect_prop(AT, "open", "false")
        .set([0, -1, 0], "minecraft:redstone_block")
        .wait(20)
        .expect_prop(AT, "open", "true")
        .set([0, -1, 0], "minecraft:smooth_stone")
        .wait(20)
        .expect_prop(AT, "open", "false");
    scenario
}

fn tank_amount(host: &dyn mod_api::ServerHost, pos: [i32; 3]) -> i64 {
    let Some(data) = data(host, pos) else { return -1 };
    match data.get(&"fluids".into()) {
        Some(Tag::List(tanks)) => match tanks.first() {
            Some(Tag::Compound(tank)) => number(tank.get(&"Amount".into())).unwrap_or(0),
            _ => 0,
        },
        _ => number(data.get(&"fluidAmount".into())).unwrap_or(0),
    }
}

fn xp_orb(scenario: &mut Scenario, offset: [i32; 3], value: u32) {
    let [x, y, z] = centre(scenario.pos(offset[0], offset[1], offset[2]));
    scenario.run(format!("summon minecraft:experience_orb {x} {} {z} {{Value:{value}}}", y + 1.0));
}

fn vacuum_chain(index: usize) -> Scenario {
    let mut scenario = placed(index, "xp_vacuum_fills_adjacent_condenser");
    scenario.set(AT, "sandstorm:xp_vacuum").set([1, 0, 0], "sandstorm:synaptic_condenser").wait(5);
    xp_orb(&mut scenario, AT, 100);
    scenario.wait(60);
    let condenser = scenario.pos(1, 0, 0);
    scenario.check(move |host| same("condenser fluid", "100".to_owned(), tank_amount(host, condenser).to_string()));
    scenario
}

fn pipe(index: usize, name: &str) -> Scenario {
    let mut scenario = placed(index, format!("pipe_{name}_moves_fluid"));
    scenario
        .set([1, 0, 0], &format!("sandstorm:{name}"))
        .set([0, 0, 0], "sandstorm:synaptic_condenser")
        .set([2, 0, 0], "sandstorm:synaptic_repairer")
        .set([-1, 0, 0], "sandstorm:xp_vacuum")
        .wait(5);
    xp_orb(&mut scenario, [-1, 0, 0], 100);
    scenario.wait(100);
    let far = scenario.pos(2, 0, 0);
    let source = scenario.pos(0, 0, 0);
    let middle = scenario.pos(1, 0, 0);
    scenario.check(move |host| {
        let got = tank_amount(host, far);
        let seen = format!("amount {got} (source {}, pipe {})", tank_amount(host, source), tank_amount(host, middle));
        same("fluid reached the repairer", "true".to_owned(), if got > 0 { "true".to_owned() } else { seen })
    });
    scenario
}

fn entity(index: usize, name: &str) -> Scenario {
    let mut scenario = placed(index, format!("entity_{name}_survives"));
    let tag = format!("st_ent_{name}");
    let pos = scenario.pos(0, 0, 0);
    summon(&mut scenario, &format!("sandstorm:{name}"), pos, &tag, "");
    let probe = tag.clone();
    scenario.wait(2).check(move |host| {
        same("present after 2 ticks", "true".to_owned(), tagged_exists(host, &probe).to_string())
    });
    scenario.wait(200);
    let probe = tag.clone();
    scenario.check(move |host| {
        same("present after 200 ticks", "true".to_owned(), tagged_exists(host, &probe).to_string())
    });
    scenario.run(format!("execute if entity @e[tag={tag}] run kill @e[tag={tag}]"));
    scenario
}

fn natural(index: usize, name: &str, kind: &'static str, ward: Option<&str>, expected: bool) -> Scenario {
    let mut scenario = placed(index, name);
    if let Some(block) = ward {
        scenario.set(AT, block).wait(120);
    }
    let pos = scenario.pos(5, 0, 0);
    scenario.check(move |host| {
        let entity = spawn_natural(host, kind, centre(pos));
        let alive = entity.is_some_and(|entity| entity.is_alive(host) == Some(true));
        if let Some(entity) = entity {
            entity.discard(host);
        }
        same(&format!("natural {kind} spawned"), expected.to_string(), alive.to_string())
    });
    scenario
}

fn ward_upkeep(index: usize, name: &str, upkeep: i64) -> Scenario {
    let mut scenario = placed(index, format!("ward_{name}_upkeep_{upkeep}"));
    let id = format!("sandstorm:{name}");
    scenario.set(AT, &id).wait(10).expect_delta(AT, "storedEnergy", 20, -20 * upkeep);
    let pos = scenario.at;
    scenario.check(move |host| {
        let got = int(host, pos, "storedEnergy").is_some_and(|value| value > 0);
        same(&format!("{} keeps a charge", at(pos)), "true".to_owned(), got.to_string())
    });
    scenario
}

fn summoned_zombie(index: usize) -> Scenario {
    let mut scenario = placed(index, "command_summoned_zombie_is_kept");
    let pos = scenario.pos(0, 0, 0);
    summon(&mut scenario, "minecraft:zombie", pos, "st_zombie", ",NoAI:1b");
    scenario
        .wait(10)
        .check(|host| same("summoned zombie exists", "true".to_owned(), tagged_exists(host, "st_zombie").to_string()));
    scenario.run("kill @e[tag=st_zombie]");
    scenario
}

fn ship(index: usize) -> Scenario {
    let mut scenario = placed(index, "no_hostiles_inside_ship");
    scenario.check(|host| {
        let Some(level) = level(host) else { return Err("overworld: present vs none".to_owned()) };
        let Some(_) = level.online_players(host).and_then(|players| players.first().copied()) else {
            return Err("player: online vs none".to_owned());
        };
        let found: Vec<String> = level
            .entities_in(host, [-12.0, -64.0, -32.0], [13.0, 320.0, 32.0])
            .unwrap_or_default()
            .into_iter()
            .filter_map(|entity| entity.kind(host).map(|key| key.id(host)))
            .filter(|id| {
                ["zombie", "skeleton", "creeper", "spider", "husk", "enderman", "slime", "witch", "drowned", "phantom"]
                    .iter()
                    .any(|name| id == &format!("minecraft:{name}"))
            })
            .collect();
        let got = if found.is_empty() { "none".to_owned() } else { found.join(",") };
        same("vanilla hostiles in ship footprint", "none".to_owned(), got)
    });
    scenario.check(|host| {
        let got = block_name(host, [0, -64, 0]);
        same("ship chunk loaded", "true".to_owned(), (got != "unloaded").to_string())
    });
    scenario
}

pub fn batches() -> Vec<Vec<Scenario>> {
    let mechanics = vec![
        piston(0, "heavy_kinetic_piston", false),
        piston(1, "heavy_sticky_kinetic_piston", true),
        piston(2, "tectonic_kinetic_piston", false),
        piston(3, "tectonic_sticky_kinetic_piston", true),
        piston(4, "compact_slab_piston", false),
        piston(5, "compact_sticky_slab_piston", true),
        spike_gate(6),
        vault(7),
        vacuum_chain(8),
        pipe(9, "fiberglass_chemical_pipe"),
        pipe(10, "smart_fluid_pipe"),
    ];
    let traps = TRAPS.iter().enumerate().map(|(index, (name, damage))| trap(index, name, *damage)).collect();
    let entities = ENTITIES.iter().enumerate().map(|(index, name)| entity(index, name)).collect();
    let zones = vec![
        natural(0, "vanilla_natural_zombie_suppressed", "minecraft:zombie", None, false),
        natural(1, "sandstorm_natural_spawn_allowed_without_ward", "sandstorm:seismic_scorpion", None, true),
        natural(2, "sandstorm_natural_spawn_blocked_by_exclusion_beacon", "sandstorm:seismic_scorpion", Some("sandstorm:exclusion_beacon"), false),
        summoned_zombie(3),
        ward_upkeep(4, "sonic_wall_emitter", 12),
        ward_upkeep(5, "exclusion_beacon", 8),
        ward_upkeep(6, "pressure_dome_emitter", 14),
        ward_upkeep(7, "salt_iron_fence_emitter", 6),
        ward_upkeep(8, "ionic_perimeter_post", 7),
        ward_upkeep(9, "emp_net_emitter", 16),
        ship(10),
    ];
    vec![mechanics, traps, entities, zones]
}
