use crate::proc_common::{level_in_place, read_int, write_int};
use crate::proc_furnace::{RESULT, SOLID_FURNACES};
use mod_api::{
    BlockPart, Compound, LevelRef, MenuSlotTakeEvent, OnDestroyedByPlayerEvent, Registrar, ServerHost,
};

pub const STORED_XP: &str = "stored_xp_milli";

pub fn milli(experience: f32) -> i32 {
    if experience.is_finite() && experience > 0.0 { (experience * 1000.0).round() as i32 } else { 0 }
}

pub fn payout(stored: i32, roll: i32) -> u32 {
    let stored = stored.max(0);
    let extra = i32::from(roll < stored % 1000);
    (stored / 1000 + extra) as u32
}

fn is_furnace(id: &str) -> bool {
    id.strip_prefix("sandstorm:").is_some_and(|name| SOLID_FURNACES.iter().any(|furnace| furnace.name == name))
}

fn release(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3]) {
    if !level.block(host, pos).is_some_and(|block| is_furnace(&block.id(host))) {
        return;
    }
    let Some(entity) = host.block_entity(level, pos) else { return };
    let Some(stored) = entity.data(host).map(|data| read_int(&data, STORED_XP)).filter(|stored| *stored > 0) else {
        return;
    };
    let mut patch = Compound::new();
    write_int(&mut patch, STORED_XP, 0);
    if entity.merge_data(host, patch).unwrap_or(false) {
        let roll = crate::event_world::rng(pos[0] as u64 ^ pos[2] as u64).next_int(1000);
        let [x, y, z] = crate::event_world::center(pos);
        level.award_experience(host, x, y, z, payout(stored, roll));
    }
}

pub fn result_taken(host: &mut dyn ServerHost, event: &MenuSlotTakeEvent<'_>) {
    let Some(pos) = event.pos else { return };
    if usize::try_from(event.slot) != Ok(RESULT) {
        return;
    }
    if let Some(level) = host.player(event.player).and_then(|player| player.level(host)) {
        release(host, level, pos);
    }
}

pub struct FurnaceBreak;

#[mod_api::horizon_part]
impl BlockPart for FurnaceBreak {
    fn on_destroyed_by_player(&self, host: &mut dyn ServerHost, event: &mut OnDestroyedByPlayerEvent<'_>) -> Option<bool> {
        let level = level_in_place(host)?;
        release(host, level, event.pos);
        None
    }
}

pub fn register(r: &mut dyn Registrar) {
    for furnace in SOLID_FURNACES {
        let block = r.block_key(&format!("sandstorm:{}", furnace.name));
        r.block_part(block, FurnaceBreak);
    }
}

#[cfg(test)]
mod gap_furnace_rules {
    use super::*;

    #[test]
    fn whole_points_are_paid_and_the_fraction_is_a_chance() {
        assert_eq!(milli(0.7), 700);
        assert_eq!(milli(-1.0), 0);
        assert_eq!(payout(2100, 99), 3);
        assert_eq!(payout(2100, 100), 2);
        assert_eq!(payout(700, 0), 1);
        assert_eq!(payout(700, 999), 0);
        assert_eq!(payout(0, 0), 0);
    }

    #[test]
    fn only_the_solid_fuel_furnaces_store_experience() {
        assert!(is_furnace("sandstorm:steel_furnace"));
        assert!(!is_furnace("sandstorm:electric_arc_furnace"));
        assert!(!is_furnace("minecraft:furnace"));
    }
}
