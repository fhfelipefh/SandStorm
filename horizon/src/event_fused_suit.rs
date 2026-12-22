use crate::event_suit::{self, SUIT_PIECES};
use crate::event_world::{
    block_pos, dimension_of, is_exempt, is_sandstorm_world, is_solid, item_in, overworld, tags_of, OVERWORLD,
};
use mod_api::{ItemStack, PlayerRef, ServerHost};
use std::collections::{HashMap, HashSet};
use std::sync::Mutex;

pub const FUSED_TAG: &str = "sandstorm.fused_suit";
const SUIT_COMPONENTS: &str = "[unbreakable={},enchantments={\"minecraft:vanishing_curse\":1},enchantment_glint_override=false,tooltip_display={hidden_components:[\"minecraft:enchantments\",\"minecraft:unbreakable\"]}]";
const ENFORCE_INTERVAL: u64 = 20;

#[derive(Default)]
struct Pending {
    joins: HashSet<u128>,
    cabin: HashSet<u128>,
    death_tags: HashMap<u128, Vec<String>>,
    ticks: u64,
}

static PENDING: Mutex<Option<Pending>> = Mutex::new(None);

fn with_pending<T>(run: impl FnOnce(&mut Pending) -> T) -> Option<T> {
    let mut pending = PENDING.lock().ok()?;
    Some(run(pending.get_or_insert_with(Pending::default)))
}

pub fn reset() {
    with_pending(|pending| *pending = Pending::default());
}

pub fn logged_in(uuid: u128) {
    with_pending(|pending| pending.joins.insert(uuid));
}

pub fn logged_out(uuid: u128) {
    with_pending(|pending| {
        pending.joins.remove(&uuid);
        pending.cabin.remove(&uuid);
    });
    event_suit::forget(uuid);
}

pub fn send_to_cabin(uuid: u128) {
    with_pending(|pending| pending.cabin.insert(uuid));
}

pub fn died(host: &mut dyn ServerHost, uuid: u128) {
    let Some(player) = host.player(uuid) else { return };
    let tags = tags_of(host, player.entity());
    with_pending(|pending| pending.death_tags.insert(uuid, tags));
}

pub fn respawned(host: &mut dyn ServerHost, uuid: u128) {
    let tags = with_pending(|pending| pending.death_tags.remove(&uuid)).flatten();
    let Some(player) = host.player(uuid) else { return };
    for tag in tags.unwrap_or_default() {
        player.entity().add_tag(host, &tag);
    }
    logged_in(uuid);
}

pub fn equip_command(name: &str, slot: &str, item: &str) -> String {
    format!("item replace entity {name} {slot} with {item}{SUIT_COMPONENTS}")
}

fn equip(host: &mut dyn ServerHost, player: PlayerRef) {
    let Some(name) = player.name(host) else { return };
    let Some(living) = host.living(player.entity()) else { return };
    for (slot, slot_name, item) in SUIT_PIECES {
        if item_in(host, living.equipment(host, slot).as_ref()).as_deref() != Some(item) {
            host.commands().run_command(&equip_command(&name, slot_name, item));
        }
    }
}

fn give(host: &mut dyn ServerHost, player: PlayerRef, id: &str, count: u32) {
    let Some(key) = mod_api::Identifier::parse(id).ok().and_then(|id| host.item_key(&id)) else { return };
    if let Some(stack) = ItemStack::new(key, count) {
        let _ = player.give_stack(host, stack);
    }
}

fn teleport_to_cabin(host: &mut dyn ServerHost, player: PlayerRef) -> bool {
    let Some(respawn) = overworld(host).and_then(|level| level.respawn_data(host)) else { return false };
    let [x, y, z] = respawn.pos;
    let entity = player.entity();
    let target = [f64::from(x) + 0.5, f64::from(y), f64::from(z) + 0.5];
    let moved = if dimension_of(host, player) == OVERWORLD {
        entity.teleport_to(host, target, None)
    } else {
        entity.teleport_to_level(host, OVERWORLD, target, None)
    };
    if moved {
        entity.reset_fall_distance(host);
        entity.clear_fire(host);
    }
    moved
}

fn join(host: &mut dyn ServerHost, player: PlayerRef) {
    let entity = player.entity();
    let tags = tags_of(host, entity);
    if !tags.iter().any(|tag| tag == FUSED_TAG) {
        entity.add_tag(host, FUSED_TAG);
        equip(host, player);
        give(host, player, "sandstorm:survival_datapad", 1);
        give(host, player, "sandstorm:space_ration", 3);
        give(host, player, "minecraft:glass_bottle", 3);
        event_suit::set_charge(host, player, 50_000, 37.0);
        if dimension_of(host, player) == OVERWORLD {
            send_to_cabin(player.uuid());
        }
    } else {
        if dimension_of(host, player) == OVERWORLD && !stands_safely(host, player) {
            send_to_cabin(player.uuid());
        }
        if !is_exempt(host, player) {
            equip(host, player);
        }
    }
}

fn stands_safely(host: &mut dyn ServerHost, player: PlayerRef) -> bool {
    let (Some(level), Some(at)) = (overworld(host), player.entity().position(host)) else { return true };
    let [x, y, z] = block_pos(at);
    level.load_chunk(host, [x >> 4, z >> 4]);
    !is_solid(host, level, [x, y, z]) && !is_solid(host, level, [x, y + 1, z]) && is_solid(host, level, [x, y - 1, z])
}

pub fn tick(host: &mut dyn ServerHost) {
    let Some((ticks, joins, cabin)) = with_pending(|pending| {
        pending.ticks += 1;
        (
            pending.ticks,
            pending.joins.iter().copied().collect::<Vec<_>>(),
            pending.cabin.iter().copied().collect::<Vec<_>>(),
        )
    }) else {
        return;
    };
    if !is_sandstorm_world(host) {
        return;
    }
    for uuid in joins {
        let Some(player) = host.player(uuid) else { continue };
        if player.entity().position(host).is_none() {
            continue;
        }
        join(host, player);
        with_pending(|pending| pending.joins.remove(&uuid));
    }
    for uuid in cabin {
        let Some(player) = host.player(uuid) else { continue };
        if teleport_to_cabin(host, player) {
            with_pending(|pending| pending.cabin.remove(&uuid));
        }
    }
    if ticks % ENFORCE_INTERVAL == 0 {
        for player in crate::event_world::players(host) {
            let alive = player.entity().is_alive(host).unwrap_or(false);
            let fused = tags_of(host, player.entity()).iter().any(|tag| tag == FUSED_TAG);
            let below_world = player
                .entity()
                .position(host)
                .is_some_and(|at| block_pos(at)[1] <= -54);
            if alive && fused && !is_exempt(host, player) {
                equip(host, player);
                if below_world && dimension_of(host, player) == OVERWORLD {
                    send_to_cabin(player.uuid());
                }
            }
        }
    }
}

#[cfg(test)]
mod event_fused_suit_rules {
    use super::*;

    #[test]
    fn equip_command_hides_curse_and_unbreakable() {
        let command = equip_command("Alex", "armor.head", "sandstorm:space_suit_helmet");
        assert!(command.starts_with("item replace entity Alex armor.head with sandstorm:space_suit_helmet["));
        assert!(command.contains("minecraft:vanishing_curse"));
        assert!(command.contains("hidden_components"));
    }
}
