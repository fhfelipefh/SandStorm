use crate::energy_grid;
use crate::energy_machines::{MACHINE_DRAIN_PER_TICK, MACHINE_WPT_FACTOR, absorb_broadcast};
use crate::energy_nbt::{self as nbt, ACCUMULATOR_ENERGY, ENERGY};
use crate::gap_zones::{self as zones, Area, Zone};
use crate::machine::fuel_energy;
use crate::proc_common::{
    ItemSet, Machine, block_id, center, container, declare, item_id, level_in_place, particles, read_int, read_int_or,
    shrink, sound, write_int,
};
use mod_api::item::containers::ModBlockEntityFields as Fields;
use mod_api::{ItemKey, LevelRef, Registrar, ServerHost};

const ACCUMULATOR: &str = "sandstorm:solid_state_accumulator";
pub const WARD_MAX_ENERGY: i32 = 20_000;
pub const PYLON_MAX_ENERGY: i32 = 50_000;
pub const PYLON_UPKEEP: i32 = 10;
pub const SHIELD_MAX_ENERGY: i32 = 20_000;
pub const SHIELD_UPKEEP: i32 = 5;
pub const DEFLECTION_COST: i32 = 50;
const ZONE_REFRESH: i64 = 40;
const EMP_PULSE_COST: i32 = 40;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shape {
    Sphere,
    Wall,
    SaltFence,
    Dome,
    Ionic,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Ward {
    pub name: &'static str,
    pub shape: Shape,
    pub upkeep: i32,
    pub range: i32,
    pub electronic_only: bool,
}

const fn ward(name: &'static str, shape: Shape, upkeep: i32, range: i32, electronic_only: bool) -> Ward {
    Ward { name, shape, upkeep, range, electronic_only }
}

pub const WARDS: [Ward; 6] = [
    ward("sonic_wall_emitter", Shape::Wall, 12, 20, false),
    ward("exclusion_beacon", Shape::Sphere, 8, 16, false),
    ward("pressure_dome_emitter", Shape::Dome, 14, 12, false),
    ward("salt_iron_fence_emitter", Shape::SaltFence, 6, 28, false),
    ward("ionic_perimeter_post", Shape::Ionic, 7, 24, false),
    ward("emp_net_emitter", Shape::Sphere, 16, 14, true),
];

const PROJECTILES: [&str; 22] = [
    "minecraft:arrow", "minecraft:spectral_arrow", "minecraft:trident", "minecraft:snowball", "minecraft:egg",
    "minecraft:ender_pearl", "minecraft:fireball", "minecraft:small_fireball", "minecraft:dragon_fireball",
    "minecraft:wither_skull", "minecraft:shulker_bullet", "minecraft:llama_spit", "minecraft:splash_potion",
    "minecraft:lingering_potion", "minecraft:experience_bottle", "minecraft:firework_rocket",
    "minecraft:wind_charge", "minecraft:breeze_wind_charge", "minecraft:eye_of_ender", "minecraft:fishing_bobber",
    "minecraft:potion", "minecraft:evoker_fangs",
];

pub fn is_projectile(id: &str) -> bool {
    PROJECTILES.contains(&id)
}

pub fn is_salt(id: &str) -> bool {
    matches!(
        id,
        "sandstorm:salt_bricks"
            | "sandstorm:salt_brick_stairs"
            | "sandstorm:salt_brick_slab"
            | "sandstorm:salt_brick_wall"
    )
}

pub fn recharge_step(stored: i64, capacity: i64, charge: i64) -> i64 {
    absorb_broadcast(stored, capacity, charge.max(0), MACHINE_WPT_FACTOR, i64::MAX).max(stored).min(capacity)
}

pub fn recharge(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3], stored: i32, capacity: i32) -> i32 {
    if stored >= capacity {
        return stored;
    }
    let now = level.game_time(host).unwrap_or(0);
    let charge = energy_grid::grid().wpt_charge(host.dimension(), pos, now);
    let charge = if charge > 0 { charge.max(1) } else { 0 };
    let mut energy = recharge_step(i64::from(stored), i64::from(capacity), charge) as i32;
    for neighbor in nbt::neighbors(pos) {
        if energy >= capacity {
            break;
        }
        if block_id(host, level, neighbor) != ACCUMULATOR {
            continue;
        }
        let Some(held) = nbt::neighbor_energy(host, level, neighbor, ACCUMULATOR_ENERGY) else {
            continue;
        };
        let drain = i64::from(capacity - energy).min(MACHINE_DRAIN_PER_TICK).min(held);
        if drain > 0 && nbt::set_neighbor_energy(host, level, neighbor, ACCUMULATOR_ENERGY, held - drain) {
            energy += drain as i32;
        }
    }
    energy
}

fn lit(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3], value: bool) {
    nbt::set_property(host, level, pos, "lit", if value { "true" } else { "false" });
}

fn collides(host: &dyn ServerHost, level: LevelRef, at: [i32; 3]) -> bool {
    let low = at.map(|axis| f64::from(axis) + 0.01);
    let high = at.map(|axis| f64::from(axis) + 0.99);
    level
        .collision_boxes(host, [low[0], low[1], low[2], high[0], high[1], high[2]])
        .is_some_and(|boxes| !boxes.is_empty())
}

fn build_area(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3], ward: &Ward) -> Option<Area> {
    let dim = host.dimension();
    match ward.shape {
        Shape::Sphere => Some(Area::Sphere { radius: ward.range }),
        Shape::Wall | Shape::SaltFence => {
            let host: &dyn ServerHost = host;
            zones::flood_flat(
                pos,
                ward.range,
                ward.shape == Shape::SaltFence,
                |at| collides(host, level, at),
                |at| level.block(host, at).is_some_and(|block| is_salt(&block.id(host))),
            )
        }
        Shape::Dome => zones::flood_volume(pos, ward.range, |at| collides(host, level, at)),
        Shape::Ionic => zones::ionic_hull(pos, &zones::ionic_posts(dim)),
    }
}

fn pulse(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3], range: i32) -> bool {
    let min = pos.map(|axis| f64::from(axis - range));
    let max = pos.map(|axis| f64::from(axis + range + 1));
    let mut pulsed = false;
    for entity in level.entities_in(host, min, max).unwrap_or_default() {
        let electronic = entity.kind(host).is_some_and(|kind| crate::event_emp::is_android_or_automaton(&kind.id(host)));
        if electronic {
            crate::event_emp::paralyze(host, entity, 60);
            pulsed = true;
        }
    }
    pulsed
}

pub struct WardEmitter(pub Ward);

impl Machine for WardEmitter {
    fn name(&self) -> &'static str {
        self.0.name
    }

    fn tick(&self, host: &mut dyn ServerHost, pos: [i32; 3], fields: &mut Fields) {
        let Some(level) = level_in_place(host) else {
            return;
        };
        let ward = self.0;
        let dim = host.dimension();
        let now = level.game_time(host).unwrap_or(0);
        let stored = read_int_or(&fields.nbt, "storedEnergy", WARD_MAX_ENERGY);
        let mut energy = recharge(host, level, pos, stored, WARD_MAX_ENERGY);
        if energy < ward.upkeep {
            zones::remove(dim, pos);
            lit(host, level, pos, false);
            write_int(&mut fields.nbt, "storedEnergy", energy);
            return;
        }
        energy -= ward.upkeep;
        let known = zones::touch(dim, pos, now);
        let mut sealed = known == Some(true);
        if now % ZONE_REFRESH == 0 || (known.is_none() && now % 10 == 0) {
            match build_area(host, level, pos, &ward) {
                Some(area) => {
                    zones::publish(dim, pos, Zone::Ward { area, electronic_only: ward.electronic_only }, now);
                    sealed = true;
                }
                None => {
                    if ward.shape == Shape::Ionic {
                        zones::publish(dim, pos, Zone::IonicPost, now);
                    } else {
                        zones::remove(dim, pos);
                    }
                    sealed = false;
                }
            }
            lit(host, level, pos, sealed);
        }
        if sealed && now % 20 == 0 {
            particles(host, level, "minecraft:electric_spark", center(pos, 1.1), [0.3, 0.2, 0.3], 0.02, 4);
            if ward.electronic_only && energy >= EMP_PULSE_COST && pulse(host, level, pos, ward.range) {
                energy -= EMP_PULSE_COST;
                particles(host, level, "minecraft:electric_spark", center(pos, 1.0), [1.2, 0.6, 1.2], 0.3, 30);
            }
        }
        write_int(&mut fields.nbt, "storedEnergy", energy);
    }
}

pub struct DampeningPylon;

impl Machine for DampeningPylon {
    fn name(&self) -> &'static str {
        "acoustic_defense_pylon"
    }

    fn tick(&self, host: &mut dyn ServerHost, pos: [i32; 3], fields: &mut Fields) {
        let Some(level) = level_in_place(host) else {
            return;
        };
        let dim = host.dimension();
        let now = level.game_time(host).unwrap_or(0);
        let stored = read_int_or(&fields.nbt, "storedEnergy", PYLON_MAX_ENERGY);
        let mut energy = recharge(host, level, pos, stored, PYLON_MAX_ENERGY);
        let active = energy >= PYLON_UPKEEP;
        if active {
            energy -= PYLON_UPKEEP;
            zones::publish(dim, pos, Zone::Damping, now);
            if now % 20 == 0 {
                particles(host, level, "minecraft:electric_spark", center(pos, 0.2), [0.5, 0.1, 0.5], 0.02, 6);
            }
        } else {
            zones::remove(dim, pos);
        }
        if active != (read_int(&fields.nbt, "active") != 0) {
            write_int(&mut fields.nbt, "active", i32::from(active));
            lit(host, level, pos, active);
        }
        write_int(&mut fields.nbt, "storedEnergy", energy);
    }
}

pub struct KineticShield {
    pub fuels: ItemSet,
}

fn deflect(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3], energy: &mut i32) -> i32 {
    let reach = zones::SHIELD_RADIUS;
    let min = pos.map(|axis| f64::from(axis - reach));
    let max = pos.map(|axis| f64::from(axis + reach + 1));
    let middle = center(pos, 0.5);
    let mut count = 0;
    for entity in level.entities_in(host, min, max).unwrap_or_default() {
        let projectile = entity.kind(host).is_some_and(|kind| PROJECTILES.contains(&kind.id(host).as_str()));
        if !projectile {
            continue;
        }
        let Some(at) = entity.position(host) else { continue };
        let far: f64 = (0..3).map(|axis| (at[axis] - middle[axis]).powi(2)).sum();
        if far > f64::from(reach * reach) || !entity.discard(host) {
            continue;
        }
        if *energy >= DEFLECTION_COST {
            *energy -= DEFLECTION_COST;
        }
        count += 1;
        particles(host, level, "minecraft:electric_spark", at, [0.2, 0.2, 0.2], 0.05, 8);
        sound(host, level, "minecraft:item.shield.block", at.map(|axis| axis.floor() as i32), 1.0, 1.4);
    }
    count
}

impl Machine for KineticShield {
    fn name(&self) -> &'static str {
        "kinetic_shield_generator"
    }

    fn admits(&self, slot: usize, item: ItemKey) -> Option<bool> {
        Some(slot == 0 && self.fuels.contains(item))
    }

    fn press(&self, _: usize, fields: &mut Fields) {
        let off = read_int(&fields.nbt, "disabled") == 0;
        write_int(&mut fields.nbt, "disabled", i32::from(off));
    }

    fn tick(&self, host: &mut dyn ServerHost, pos: [i32; 3], fields: &mut Fields) {
        let Some(level) = level_in_place(host) else {
            return;
        };
        let dim = host.dimension();
        let now = level.game_time(host).unwrap_or(0);
        let mut energy = read_int(&fields.nbt, ENERGY);
        if let Some(slot) = fields.items.first_mut() {
            let gain = fuel_energy(&item_id(host, slot));
            if gain > 0 && energy + gain <= SHIELD_MAX_ENERGY {
                energy += gain;
                shrink(slot);
            }
        }
        energy = recharge(host, level, pos, energy, SHIELD_MAX_ENERGY);
        let mut deflections = read_int(&fields.nbt, "totalDeflections");
        let active = read_int(&fields.nbt, "disabled") == 0 && energy >= SHIELD_UPKEEP;
        if active {
            energy -= SHIELD_UPKEEP;
            zones::publish(dim, pos, Zone::Shield { radius: zones::SHIELD_RADIUS }, now);
            deflections += deflect(host, level, pos, &mut energy);
        } else {
            zones::remove(dim, pos);
        }
        write_int(&mut fields.nbt, ENERGY, energy);
        write_int(&mut fields.nbt, "totalDeflections", deflections);
        let stored = crate::ui_layout::split(i64::from(energy));
        let deflected = crate::ui_layout::split(i64::from(deflections));
        let enabled = read_int(&fields.nbt, "disabled") == 0;
        let wireless = energy_grid::grid().wpt_charge(dim, pos, now) > 0;
        fields.data = vec![
            stored[0],
            stored[1],
            i32::from(active),
            deflected[0],
            deflected[1],
            i32::from(enabled),
            i32::from(wireless),
        ];
    }
}

pub fn register(r: &mut dyn Registrar) {
    for ward in WARDS {
        declare(r, Box::new(WardEmitter(ward)));
    }
    declare(r, Box::new(DampeningPylon));
    container(r, "kinetic_shield_generator", 5, crate::ui_layout::MACHINE5, &[0], &[0], &[0], &[0], &[0]);
    let fuels = ItemSet::new(r, &["minecraft:redstone", "minecraft:redstone_block"]);
    declare(r, Box::new(KineticShield { fuels }));
}

#[cfg(test)]
mod gap_defense_rules {
    use super::*;

    #[test]
    fn ward_table_matches_the_java_enum() {
        let java = include_str!("../../src/main/java/com/fhfelipefh/sandstorm/content/defense/MobWardType.java");
        for ward in WARDS {
            let line = format!("(\"{}\", {}, {}, {})", ward.name, ward.upkeep, ward.range, ward.electronic_only);
            assert!(java.contains(&line), "{line}");
        }
    }

    #[test]
    fn broadcast_charge_never_drains_or_overfills() {
        assert_eq!(recharge_step(0, 20_000, 60), 900);
        assert_eq!(recharge_step(19_999, 20_000, 60), 20_000);
        assert_eq!(recharge_step(5, 20_000, 0), 5);
    }

    #[test]
    fn only_salt_masonry_counts_for_the_fence() {
        assert!(is_salt("sandstorm:salt_brick_wall"));
        assert!(!is_salt("sandstorm:wpc_planks"));
    }
}
