use crate::entity_hostiles::Actor;
use crate::entity_world::{Memory, around, living_in};
use mod_api::ServerHost;
use std::sync::atomic::{AtomicI32, Ordering};

pub const MAX_COOLANT: i64 = 4000;
pub const MAX_INTEGRITY: i64 = 100;
pub const ORDER_RETURN: i32 = 1;
pub const ORDER_STANDBY: i32 = 3;
const ALERT_RANGE: f64 = 48.0;

static ORDER: AtomicI32 = AtomicI32::new(0);

pub fn reset() {
    ORDER.store(0, Ordering::Relaxed);
}

pub fn set_order(order: i32) {
    ORDER.store(order, Ordering::Relaxed);
}

pub fn order() -> i32 {
    ORDER.load(Ordering::Relaxed)
}

pub fn order_name(order: i32) -> &'static str {
    match order {
        0 => "CONVERGE_AT_TARGET",
        1 => "OPTIMAL_COORDINATED_WORK",
        2 => "PATROL_PERIMETER",
        3 => "SEISMIC_ALERT_EVACUATE",
        4 => "STANDBY_HOLD_POSITION",
        _ => "UNKNOWN",
    }
}

pub fn ensure_vitals(memory: &mut Memory) {
    if !memory.has("coolant") {
        memory.set("coolant", MAX_COOLANT);
        memory.set("integrity", MAX_INTEGRITY);
    }
}

pub fn dock_service(memory: &mut Memory) {
    ensure_vitals(memory);
    memory.set("integrity", (memory.int("integrity") + 1).min(MAX_INTEGRITY));
    memory.set("coolant", (memory.int("coolant") + 50).min(MAX_COOLANT));
}

pub fn alert(host: &mut dyn ServerHost, actor: &Actor, memory: &Memory) {
    if memory.int("tick") % 10 != 0 {
        return;
    }
    let Some(attacker) = host.living(actor.entity).and_then(|living| living.last_attacker(host)) else { return };
    let Some(victim) = host.living(attacker) else { return };
    let owner = memory.uuid("owner");
    if victim.player(host).is_some_and(|player| Some(player.uuid()) == owner) {
        return;
    }
    let area = around(actor.pos, ALERT_RANGE, ALERT_RANGE, ALERT_RANGE);
    for ally in living_in(host, actor.level, area, actor.entity) {
        if !crate::more_uplink::is_cyborg(&ally.kind) || ally.entity.id() == attacker.id() {
            continue;
        }
        if let Some(mob) = host.mob(ally.entity)
            && mob.target(host).is_none()
        {
            let target = host.living(attacker);
            mob.set_target(host, target);
        }
    }
}

#[cfg(test)]
mod gap2_cyborg_rules {
    use super::*;

    #[test]
    fn a_dock_tops_up_coolant_and_integrity() {
        let mut memory = Memory::default();
        ensure_vitals(&mut memory);
        memory.set("integrity", 40);
        memory.set("coolant", 3990);
        dock_service(&mut memory);
        assert_eq!((memory.int("integrity"), memory.int("coolant")), (41, MAX_COOLANT));
    }
}
