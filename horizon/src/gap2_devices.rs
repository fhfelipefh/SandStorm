use crate::energy_grid;
use crate::energy_machines::MACHINE_DRAIN_PER_TICK;
use crate::energy_nbt::{self as nbt, ACCUMULATOR_ENERGY};
use crate::gap_zones::{self as zones, Zone};
use crate::proc_common::{
    Machine, block_id, center, container, declare, level_in_place, particles, read_int, read_int_or, sound, write_int,
};
use mod_api::item::containers::ModBlockEntityFields as Fields;
use mod_api::{Compound, InteractionResult, LevelRef, Registrar, ServerHost, Text};

pub const SHIELD_CAPACITY: i32 = 1_000_000;
pub const UPKEEP: i32 = 100;
pub const DEFLECTION: i32 = 100;
pub const REPEL: i32 = 250;
pub const SPIRE_CAPACITY: i32 = 100_000;
pub const ORDERS: [&str; 4] = ["Convergência", "Evacuação", "Coordenação", "Prontidão"];
const ACCUMULATOR: &str = "sandstorm:solid_state_accumulator";

pub fn next_radius(radius: i32) -> i32 {
    match radius {
        32 => 40,
        40 => 48,
        _ => 32,
    }
}

pub fn wpt_gain(charge: i64, room: i64) -> i64 {
    if charge <= 0 { 0 } else { charge.saturating_mul(20).max(50).min(room) }
}

fn recharge(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3], stored: i32) -> i32 {
    if stored >= SHIELD_CAPACITY {
        return stored;
    }
    let now = level.game_time(host).unwrap_or(0);
    let charge = energy_grid::grid().wpt_charge(host.dimension(), pos, now);
    let mut energy = stored + wpt_gain(charge, i64::from(SHIELD_CAPACITY - stored)) as i32;
    for neighbor in nbt::neighbors(pos) {
        if energy >= SHIELD_CAPACITY {
            break;
        }
        if block_id(host, level, neighbor) != ACCUMULATOR {
            continue;
        }
        let Some(held) = nbt::neighbor_energy(host, level, neighbor, ACCUMULATOR_ENERGY) else { continue };
        let drain = i64::from(SHIELD_CAPACITY - energy).min(MACHINE_DRAIN_PER_TICK).min(held);
        if drain > 0 && nbt::set_neighbor_energy(host, level, neighbor, ACCUMULATOR_ENERGY, held - drain) {
            energy += drain as i32;
        }
    }
    energy
}

fn sphere_bounds(pos: [i32; 3], radius: i32) -> ([f64; 3], [f64; 3]) {
    (pos.map(|axis| f64::from(axis - radius)), pos.map(|axis| f64::from(axis + radius + 1)))
}

fn outward(from: [f64; 3], to: [f64; 3]) -> [f64; 3] {
    let line: [f64; 3] = std::array::from_fn(|axis| to[axis] - from[axis]);
    let length = line.iter().map(|axis| axis * axis).sum::<f64>().sqrt();
    if length < 1.0e-4 { [0.0; 3] } else { line.map(|axis| axis / length * 0.8) }
}

fn defend(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3], radius: i32, energy: &mut i32, repel: bool) -> i32 {
    let (min, max) = sphere_bounds(pos, radius);
    let middle = center(pos, 0.5);
    let mut count = 0;
    for entity in level.entities_in(host, min, max).unwrap_or_default() {
        let Some(kind) = entity.kind(host).map(|key| key.id(host)) else { continue };
        let Some(at) = entity.position(host) else { continue };
        let far: f64 = (0..3).map(|axis| (at[axis] - middle[axis]).powi(2)).sum();
        if far > f64::from(radius) * f64::from(radius) {
            continue;
        }
        if crate::gap_defense::is_projectile(&kind) {
            if !entity.discard(host) {
                continue;
            }
            if *energy >= DEFLECTION {
                *energy -= DEFLECTION;
            }
            particles(host, level, "minecraft:electric_spark", at, [0.2; 3], 0.05, 8);
            sound(host, level, "minecraft:item.shield.block", at.map(|axis| axis.floor() as i32), 1.0, 1.4);
            count += 1;
            continue;
        }
        let threat = kind != "minecraft:player" && (kind.ends_with("sandworm") || host.entity_type_is_enemy(&kind));
        if !repel || !threat || host.living(entity).is_none() {
            continue;
        }
        if *energy >= REPEL {
            *energy -= REPEL;
        }
        entity.hurt(host, "minecraft:generic", 4.0, None, None);
        let push = outward(middle, at);
        entity.push(host, [push[0], 0.2, push[2]]);
        particles(host, level, "minecraft:electric_spark", [at[0], at[1] + 1.0, at[2]], [0.3; 3], 0.02, 6);
        count += 1;
    }
    count
}

pub struct PlasmaShield;

impl Machine for PlasmaShield {
    fn name(&self) -> &'static str {
        "plasma_shield_generator"
    }

    fn hud(&self, data: &[i32]) -> Vec<String> {
        let value = |index: usize| data.get(index).copied().unwrap_or(0);
        vec![
            format!("FE {}", value(0)),
            format!("Escudo {}", if value(1) != 0 { "ativo" } else { "parado" }),
            format!("Raio {}", value(2)),
            format!("Ameaças {}", value(3)),
        ]
    }

    fn buttons(&self) -> &'static [&'static str] {
        &["Ligar/Desligar", "Raio"]
    }

    fn press(&self, button: usize, fields: &mut Fields) {
        if button == 0 {
            let on = read_int(&fields.nbt, "shieldActive") != 0;
            write_int(&mut fields.nbt, "shieldActive", i32::from(!on));
        } else {
            let radius = read_int_or(&fields.nbt, "shieldRadius", 48);
            write_int(&mut fields.nbt, "shieldRadius", next_radius(radius));
        }
    }

    fn sneak_use(&self, host: &mut dyn ServerHost, player: u128, pos: [i32; 3]) -> Option<InteractionResult> {
        let level = host.player(player)?.level(host)?;
        let entity = host.block_entity(level, pos)?;
        let data = entity.data(host)?;
        let on = read_int(&data, "shieldActive") != 0;
        let mut patch = Compound::new();
        write_int(&mut patch, "shieldActive", i32::from(!on));
        entity.merge_data(host, patch).ok()?;
        let message = if on { "§b[Escudo de Plasma] §cDesativado!" } else { "§b[Escudo de Plasma] §aAtivado!" };
        crate::sys_util::action_bar(host, player, Text::literal(message));
        Some(InteractionResult::Success)
    }

    fn tick(&self, host: &mut dyn ServerHost, pos: [i32; 3], fields: &mut Fields) {
        let Some(level) = level_in_place(host) else {
            return;
        };
        let dim = host.dimension();
        let now = level.game_time(host).unwrap_or(0);
        let mut energy = read_int_or(&fields.nbt, "storedEnergy", SHIELD_CAPACITY);
        energy = recharge(host, level, pos, energy);
        let radius = read_int_or(&fields.nbt, "shieldRadius", 48);
        let mut active = read_int(&fields.nbt, "shieldActive") != 0;
        if !active && energy >= UPKEEP && level.has_neighbor_signal(host, pos) {
            active = true;
        }
        let mut threats = read_int(&fields.nbt, "threatCount");
        if active && energy >= UPKEEP {
            energy -= UPKEEP;
            zones::publish(dim, pos, Zone::Shield { radius }, now);
            if now % 5 == 0 {
                threats += defend(host, level, pos, radius, &mut energy, now % 10 == 0);
            }
        } else {
            active = false;
            zones::remove(dim, pos);
        }
        nbt::set_property(host, level, pos, "lit", if active { "true" } else { "false" });
        write_int(&mut fields.nbt, "storedEnergy", energy);
        write_int(&mut fields.nbt, "shieldActive", i32::from(active));
        write_int(&mut fields.nbt, "shieldRadius", radius);
        write_int(&mut fields.nbt, "threatCount", threats);
        fields.data = vec![energy, i32::from(active), radius, threats];
    }
}

pub struct HoloSpire;

impl Machine for HoloSpire {
    fn name(&self) -> &'static str {
        "holo_tactical_spire"
    }

    fn hud(&self, data: &[i32]) -> Vec<String> {
        let value = |index: usize| data.get(index).copied().unwrap_or(0);
        let order = ORDERS.get(value(0) as usize).copied().unwrap_or("-");
        vec![
            format!("Ordem {order}"),
            format!("Ciborgues {}", value(1)),
            format!("Abalo {}", if value(2) != 0 { "sim" } else { "não" }),
        ]
    }

    fn buttons(&self) -> &'static [&'static str] {
        &ORDERS
    }

    fn press(&self, button: usize, fields: &mut Fields) {
        let order = button.min(ORDERS.len() - 1) as i32;
        write_int(&mut fields.nbt, "activeTacticalOrder", order);
        crate::gap2_cyborg::set_order(order);
    }

    fn tick(&self, host: &mut dyn ServerHost, pos: [i32; 3], fields: &mut Fields) {
        let Some(level) = level_in_place(host) else {
            return;
        };
        let order = read_int(&fields.nbt, "activeTacticalOrder");
        let mut count = read_int(&fields.nbt, "connectedCyborgs");
        let mut threat = read_int(&fields.nbt, "seismicThreat");
        if level.game_time(host).unwrap_or(0) % 20 == 0 {
            let (min, max) = sphere_bounds(pos, 64);
            count = level
                .entities_in(host, min, max)
                .unwrap_or_default()
                .into_iter()
                .filter(|entity| {
                    entity.kind(host).is_some_and(|kind| crate::more_uplink::is_cyborg(&kind.id(host)))
                })
                .count() as i32;
            threat = i32::from(level.is_thundering(host) == Some(true));
            let powered = read_int_or(&fields.nbt, "storedEnergy", SPIRE_CAPACITY) > 0;
            nbt::set_property(host, level, pos, "active", if powered { "true" } else { "false" });
            write_int(&mut fields.nbt, "connectedCyborgs", count);
            write_int(&mut fields.nbt, "seismicThreat", threat);
        }
        fields.data = vec![order, count, threat];
    }
}

pub fn register(r: &mut dyn Registrar) {
    for name in ["plasma_shield_generator", "holo_tactical_spire"] {
        container(r, name, 1, "minecraft:hopper", &[0], &[0], &[0], &[0], &[0]);
    }
    declare(r, Box::new(PlasmaShield));
    declare(r, Box::new(HoloSpire));
}

#[cfg(test)]
mod gap2_device_rules {
    use super::*;

    const JAVA: &str = include_str!(
        "../../src/main/java/com/fhfelipefh/sandstorm/content/block/entity/PlasmaShieldGeneratorBlockEntity.java"
    );

    #[test]
    fn shield_numbers_match_the_java_generator() {
        for line in [
            format!("MAX_ENERGY = {SHIELD_CAPACITY};"),
            format!("UPKEEP_COST = {UPKEEP};"),
            format!("DEFLECTION_COST = {DEFLECTION};"),
            format!("REPEL_COST = {REPEL};"),
        ] {
            assert!(JAVA.contains(&line), "{line}");
        }
    }

    #[test]
    fn radius_cycles_and_wireless_charge_is_bounded() {
        assert_eq!([next_radius(32), next_radius(40), next_radius(48)], [40, 48, 32]);
        assert_eq!(wpt_gain(0, 500), 0);
        assert_eq!(wpt_gain(1, 500), 50);
        assert_eq!(wpt_gain(60, 500), 500);
    }
}
