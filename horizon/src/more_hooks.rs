use mod_api::{
    BreakBlockEvent, EntityInteractEvent, InteractionResult, ProjectileImpactEvent, Registrar, ServerHost,
};

pub fn register(r: &mut dyn Registrar) {
    crate::more_common::register(r);
    crate::more_pistons::register(r);
    crate::more_gateway::register(r);
    crate::more_pipes::register(r);
    crate::more_traps::register(r);
    crate::more_trap_tools::register(r);
    crate::more_plants::register(r);
    crate::more_vault::register(r);
    crate::more_devices::register(r);
    crate::more_transponder::register(r);
    crate::more_capsule::register(r);
    crate::more_weapons::register(r);
    crate::more_uplink::register(r);
}

pub fn tick(host: &mut dyn ServerHost) {
    crate::more_pipes::tick(host);
    crate::more_pistons::tick(host);
    crate::more_gateway::tick(host);
    crate::more_traps::tick(host);
    crate::more_plants::tick(host);
    crate::more_vault::tick(host);
    crate::more_devices::tick(host);
    crate::more_transponder::tick(host);
    crate::more_weapons::tick(host);
}

pub fn reset() {
    crate::more_pipes::reset();
    crate::more_pistons::reset();
    crate::more_gateway::reset();
    crate::more_traps::reset();
    crate::more_trap_tools::reset();
    crate::more_plants::reset();
    crate::more_vault::reset();
    crate::more_capsule::reset();
    crate::more_uplink::reset();
}

pub fn stepped(dimension: &str, entity: i32, pos: [i32; 3]) {
    crate::more_traps::stepped(dimension, entity, pos);
    crate::more_gateway::stepped(dimension, entity);
}

pub fn broke(host: &mut dyn ServerHost, event: &BreakBlockEvent<'_>) {
    let Some(player) = host.acting_player() else {
        return;
    };
    let Some(state) = mod_api::prelude::BlockStatesHost::block_state_string(host, event.state) else {
        return;
    };
    let name = state.split('[').next().unwrap_or_default().trim_start_matches("Block{").trim_end_matches('}');
    crate::more_pistons::broke(host, player, event.pos, name);
    crate::more_vault::broke(host, player, event.pos, name);
    crate::more_plants::broke(host, player, event.pos, name);
}

pub fn entity_interact(host: &mut dyn ServerHost, event: &EntityInteractEvent<'_>) -> Option<InteractionResult> {
    crate::more_transponder::interact(host, event).or_else(|| crate::more_uplink::interact(host, event))
}

pub fn projectile_impact(host: &mut dyn ServerHost, event: &ProjectileImpactEvent<'_>) {
    crate::more_plants::projectile(host, event);
}
