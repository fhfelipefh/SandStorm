use crate::proc_common::{HudLine, hud_line};
use crate::proc_common::{
    ItemSet, Machine, center, fits, item_id, level_in_place, offset, particles, put, read_int, read_int_or,
    read_tank, set_state, shrink, sound, write_int, write_tank,
};
use crate::ui_layout::split;
use crate::ui2_canvas::{tr, trf};
use mod_api::item::containers::ModBlockEntityFields as Fields;
use mod_api::{ItemKey, LevelRef, ServerHost, SpawnReason, Tag};

pub const INCUBATOR_ENERGY_COST: i32 = 20;
pub const INCUBATOR_MAX_WATER: i32 = 10_000;
pub const INCUBATION_WATER: i32 = 1000;
pub const MAX_BIOMASS: i32 = 64;
pub const INCUBATION_TICKS: i32 = 3600;
pub const SPECIES: [&str; 6] = ["cow", "sheep", "wolf", "polar_bear", "frog", "rabbit"];

pub fn next_quota(current: i32) -> i32 {
    match current {
        2 => 4,
        4 => 6,
        6 => 8,
        8 => 12,
        12 => 16,
        _ => 2,
    }
}

pub fn biomass_value(item: &str) -> i32 {
    match item {
        "sandstorm:xeno_grass_seeds" | "sandstorm:ancient_seed" => 8,
        "minecraft:wheat" | "minecraft:carrot" | "minecraft:potato" | "minecraft:beetroot" | "minecraft:apple" => 4,
        "minecraft:wheat_seeds" | "minecraft:pumpkin_seeds" | "minecraft:melon_seeds" | "minecraft:beetroot_seeds" => 2,
        "minecraft:kelp" | "minecraft:seagrass" | "minecraft:dried_kelp" => 3,
        _ => 0,
    }
}

pub fn incubator_water(item: &str) -> Option<(i32, &'static str)> {
    match item {
        "minecraft:water_bucket" => Some((1000, "minecraft:bucket")),
        "sandstorm:potable_water_bottle" => Some((250, "minecraft:glass_bottle")),
        "sandstorm:brackish_water_bottle" => Some((150, "minecraft:glass_bottle")),
        _ => None,
    }
}

pub fn can_incubate(water: i32, biomass: i32, energy: i32) -> bool {
    water >= INCUBATION_WATER && biomass >= 1 && energy >= INCUBATOR_ENERGY_COST
}

pub fn facing_step(facing: &str) -> [i32; 3] {
    match facing {
        "south" => [0, 0, 1],
        "west" => [-1, 0, 0],
        "east" => [1, 0, 0],
        _ => [0, 0, -1],
    }
}

pub struct AmnioticIncubator {
    pub water_items: ItemSet,
    pub biomass_items: ItemSet,
}

fn population(host: &dyn mod_api::Host, level: LevelRef, pos: [i32; 3], species: &str) -> usize {
    let min = pos.map(|c| f64::from(c - 32));
    let max = pos.map(|c| f64::from(c + 33));
    let wanted = format!("minecraft:{species}");
    level
        .entities_in(host, min, max)
        .unwrap_or_default()
        .into_iter()
        .filter(|entity| entity.kind(host).is_some_and(|kind| kind.id(host) == wanted))
        .count()
}

fn hatch(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3], species: &str) {
    let facing = level.block_property(host, pos, "facing").unwrap_or_default();
    let spawn = offset(pos, facing_step(&facing));
    let at = [f64::from(spawn[0]) + 0.5, f64::from(spawn[1]), f64::from(spawn[2]) + 0.5];
    let kind = format!("minecraft:{species}");
    if let Some(entity) = level.spawn_mob(host, &kind, at, SpawnReason::Breeding) {
        let mut baby = mod_api::Compound::new();
        baby.insert("Age".into(), Tag::Int(-24_000));
        baby.insert("PersistenceRequired".into(), Tag::Byte(1));
        entity.merge_nbt(host, baby);
        sound(host, level, "minecraft:entity.chicken.egg", spawn, 1.0, 0.8);
        particles(host, level, "minecraft:happy_villager", center(spawn, 0.6), [0.4, 0.4, 0.4], 0.05, 12);
    }
}

impl Machine for AmnioticIncubator {
    fn name(&self) -> &'static str {
        "amniotic_incubator"
    }

    fn admits(&self, slot: usize, item: ItemKey) -> Option<bool> {
        match slot {
            0 => Some(self.water_items.contains(item)),
            2 => Some(self.biomass_items.contains(item)),
            _ => Some(false),
        }
    }

    fn hud(&self, data: &[i32]) -> Vec<HudLine> {
        let value = |index: usize| data.get(index).copied().unwrap_or(0);
        let species = SPECIES.get(value(4) as usize).copied().unwrap_or("cow");
        let mode = match (value(5) != 0, value(7) != 0) {
            (true, true) => "auto_on",
            (true, false) => "auto_off",
            (false, true) => "manual_on",
            (false, false) => "manual_off",
        };
        vec![
            hud_line("energy_k", vec![(value(0)).to_string()]),
            hud_line("water", vec![(value(1)).to_string()]),
            hud_line("biomass", vec![(value(2)).to_string()]),
            hud_line("cycle", vec![(value(3)).to_string()]),
            hud_line("species", vec![format!("@entity.minecraft.{species}"), value(6).to_string()]),
            hud_line(mode, Vec::new()),
        ]
    }

    fn buttons(&self) -> &'static [&'static str] {
        &["button_species", "button_auto", "button_quota", "button_incubate"]
    }

    fn button_label(&self, host: &dyn mod_api::ClientHost, button: usize, data: &[i32]) -> Option<String> {
        let value = |index: usize| data.get(index).copied().unwrap_or(0);
        let key = |name: &str| format!("gui.sandstorm.incubator.{name}");
        Some(match button {
            0 => {
                let species = SPECIES.get(value(4) as usize).copied().unwrap_or("cow");
                tr(host, &key(&format!("species_{species}")))
            }
            1 => tr(host, &key(if value(5) != 0 { "btn_auto_on" } else { "btn_auto_off" })),
            2 => trf(host, &key("btn_quota"), &[value(6).to_string()]),
            3 => tr(host, &key(if value(7) != 0 { "btn_pause" } else { "btn_start" })),
            _ => return None,
        })
    }

    fn press(&self, button: usize, fields: &mut Fields) {
        match button {
            0 => {
                let next = (read_int(&fields.nbt, "species") + 1) % SPECIES.len() as i32;
                write_int(&mut fields.nbt, "species", next);
            }
            1 => {
                let auto = read_int(&fields.nbt, "autoEcologicalMode") == 0;
                write_int(&mut fields.nbt, "autoEcologicalMode", i32::from(auto));
            }
            2 => {
                let quota = next_quota(read_int_or(&fields.nbt, "targetPopulationQuota", 4));
                write_int(&mut fields.nbt, "targetPopulationQuota", quota);
            }
            3 => {
                let active = read_int(&fields.nbt, "active") != 0;
                let ready = can_incubate(
                    read_tank(&fields.nbt),
                    read_int(&fields.nbt, "biomassUnits"),
                    read_int(&fields.nbt, "energy"),
                );
                write_int(&mut fields.nbt, "active", i32::from(!active && ready));
            }
            _ => {}
        }
    }

    fn tick(&self, host: &mut dyn ServerHost, pos: [i32; 3], fields: &mut Fields) {
        if fields.items.len() <= 2 {
            return;
        }
        let Some(level) = level_in_place(host) else {
            return;
        };
        let mut energy = read_int(&fields.nbt, "energy");
        let mut water = read_tank(&fields.nbt);
        let mut biomass = read_int(&fields.nbt, "biomassUnits");
        let mut progress = read_int(&fields.nbt, "progressTicks");
        let mut active = read_int(&fields.nbt, "active") != 0;
        let species_index = read_int(&fields.nbt, "species").rem_euclid(SPECIES.len() as i32);
        let species = SPECIES[species_index as usize];
        let auto = read_int(&fields.nbt, "autoEcologicalMode") != 0;
        let quota = read_int_or(&fields.nbt, "targetPopulationQuota", 4);

        if let Some((amount, empty)) = incubator_water(&item_id(host, &fields.items[0])) {
            if water + amount <= INCUBATOR_MAX_WATER && fits(host, &fields.items[1], empty, 1) {
                water += amount;
                shrink(&mut fields.items[0]);
                put(host, &mut fields.items[1], empty, 1);
            }
        }
        let gained = biomass_value(&item_id(host, &fields.items[2]));
        if gained > 0 && biomass < MAX_BIOMASS {
            shrink(&mut fields.items[2]);
            biomass = MAX_BIOMASS.min(biomass + gained);
        }
        let time = level.game_time(host).unwrap_or(0);
        if auto
            && !active
            && time % 100 == 0
            && can_incubate(water, biomass, energy)
            && (population(host, level, pos, species) as i32) < quota
        {
            active = true;
        }
        if active {
            if can_incubate(water, biomass, energy) {
                energy -= INCUBATOR_ENERGY_COST;
                progress += 1;
                if time % 15 == 0 {
                    particles(host, level, "minecraft:bubble_pop", center(pos, 1.2), [0.2, 0.3, 0.2], 0.02, 4);
                }
                if progress >= INCUBATION_TICKS {
                    water -= INCUBATION_WATER;
                    biomass -= 1;
                    progress = 0;
                    active = false;
                    hatch(host, level, pos, species);
                }
            } else {
                active = false;
            }
        }
        let lit = if active { "true" } else { "false" };
        if level.block_property(host, pos, "lit").as_deref() != Some(lit) {
            host.set_block_property(pos, "lit", lit);
        }
        write_int(&mut fields.nbt, "energy", energy);
        write_tank(&mut fields.nbt, "minecraft:water", water);
        write_int(&mut fields.nbt, "biomassUnits", biomass);
        write_int(&mut fields.nbt, "progressTicks", progress);
        write_int(&mut fields.nbt, "active", i32::from(active));
        fields.data = vec![
            energy / 1000,
            water,
            biomass,
            progress * 100 / INCUBATION_TICKS,
            species_index,
            i32::from(auto),
            quota,
            i32::from(active),
        ];
    }
}

pub const CHILLER_ENERGY_COST: i32 = 50;
pub const CHILLER_RADIUS: i32 = 64;
pub const CHILLER_MAX_ENERGY: i32 = 500_000;

pub struct CryogenicChiller;

impl Machine for CryogenicChiller {
    fn name(&self) -> &'static str {
        "cryogenic_atmospheric_chiller"
    }

    fn tick(&self, host: &mut dyn ServerHost, pos: [i32; 3], fields: &mut Fields) {
        let Some(level) = level_in_place(host) else {
            return;
        };
        let energy = read_int(&fields.nbt, "energy");
        let active = energy >= CHILLER_ENERGY_COST;
        let was_active = read_int(&fields.nbt, "active") != 0;
        let dimension = host.dimension();
        if !active {
            crate::gap_zones::remove(dimension, pos);
        }
        if active {
            write_int(&mut fields.nbt, "energy", energy - CHILLER_ENERGY_COST);
            let time = level.game_time(host).unwrap_or(0);
            let zone = crate::gap_zones::Zone::Chiller { radius: CHILLER_RADIUS };
            crate::gap_zones::publish(dimension, pos, zone, time);
            if time % 20 == 0 {
                particles(host, level, "minecraft:snowflake", center(pos, 1.2), [0.4, 0.4, 0.4], 0.02, 8);
                equilibrate(host, level, pos, time);
            }
        }
        if active != was_active {
            write_int(&mut fields.nbt, "active", i32::from(active));
            host.set_block_property(pos, "lit", if active { "true" } else { "false" });
        }
        let stored = i64::from(read_int(&fields.nbt, "energy"));
        let cost = i64::from(CHILLER_ENERGY_COST);
        fields.data = [split(stored), split(i64::from(CHILLER_MAX_ENERGY)), split(cost)].concat();
        fields.data.extend([CHILLER_RADIUS, i32::from(active)]);
    }

    fn admits(&self, _: usize, _: ItemKey) -> Option<bool> {
        Some(false)
    }
}

fn equilibrate(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3], time: i64) {
    let min = pos.map(|c| f64::from(c - CHILLER_RADIUS));
    let max = pos.map(|c| f64::from(c + CHILLER_RADIUS + 1));
    for entity in level.entities_in(host, min, max).unwrap_or_default() {
        let player = entity.kind(host).is_some_and(|kind| kind.id(host) == "minecraft:player");
        if player && entity.is_on_fire(host) == Some(true) {
            entity.clear_fire(host);
        }
    }
    let mut random = crate::proc_water::Mix(crate::proc_water::seed_of(time, pos));
    let scan = CHILLER_RADIUS.min(16);
    let span = (scan * 2 + 1) as u64;
    let target = offset(pos, [(random.next() % span) as i32 - scan, 0, (random.next() % span) as i32 - scan]);
    let water = level.is_loaded(host, target)
        && level.block(host, target).is_some_and(|block| block.id(host) == "minecraft:water");
    if water {
        set_state(host, level, target, "minecraft:ice");
    }
}

#[cfg(test)]
mod proc_life_rules {
    use super::*;

    #[test]
    fn incubator_tables_match_java() {
        assert_eq!(biomass_value("sandstorm:ancient_seed"), 8);
        assert_eq!(biomass_value("minecraft:kelp"), 3);
        assert_eq!(biomass_value("minecraft:stone"), 0);
        assert_eq!(incubator_water("sandstorm:brackish_water_bottle"), Some((150, "minecraft:glass_bottle")));
        assert!(can_incubate(1000, 1, 20));
        assert!(!can_incubate(999, 1, 20));
        assert!(!can_incubate(1000, 0, 20));
        assert!(!can_incubate(1000, 1, 19));
    }

    #[test]
    fn quota_cycles_and_facing_points_forward() {
        let mut quota = 2;
        let seen: Vec<i32> = (0..6)
            .map(|_| {
                quota = next_quota(quota);
                quota
            })
            .collect();
        assert_eq!(seen, vec![4, 6, 8, 12, 16, 2]);
        assert_eq!(facing_step("north"), [0, 0, -1]);
        assert_eq!(facing_step("east"), [1, 0, 0]);
    }
}
