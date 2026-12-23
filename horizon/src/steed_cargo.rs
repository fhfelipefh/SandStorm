use crate::entity_world::{DATA, Memory, item_stack, kind_id, load, tell};
use crate::sys_util as util;
use mod_api::{
    ClientHost, Compound, EntityRef, HandlerThread, Holder, IPayloadContext, IPayloadHandler, ItemStack,
    KeyMappingPreEvent, MenuClickedEvent, MenuClosedEvent, MenuReplace, PayloadBytes, PayloadDeclaration,
    PayloadDirection, PayloadHandleError, PayloadId, PayloadProtocol, PlayerRef, Registrar, ServerHost, Tag, Text,
};
use std::collections::HashMap;
use std::sync::{Arc, LazyLock, Mutex};

pub const CHANNEL: &str = "sandstorm:steed_cargo";
pub const STEED: &str = "sandstorm:cyber_steed";
pub const SLOTS: usize = 27;
const ROWS: u8 = 3;
const MODULE: &str = "cargo";
const ITEMS: &str = "cargo_items";

static CALLS: Mutex<Vec<u128>> = Mutex::new(Vec::new());
static OPEN: LazyLock<Mutex<HashMap<u128, (u32, i32)>>> = LazyLock::new(Mutex::default);

pub fn reset() {
    crate::more_common::lock(&CALLS).clear();
    crate::more_common::lock(&OPEN).clear();
}

pub fn entries(memory: &Memory) -> Vec<(usize, Compound)> {
    util::compounds(&memory.values, ITEMS)
        .into_iter()
        .filter_map(|entry| {
            let slot = util::int(entry, "slot") as usize;
            let item = util::child(entry, "item")?;
            (slot < SLOTS).then_some((slot, item))
        })
        .collect()
}

pub fn put_entries(memory: &mut Memory, entries: Vec<(usize, Compound)>) {
    if entries.is_empty() {
        memory.values.remove(&ITEMS.into());
        return;
    }
    let tags = entries.into_iter().map(|(slot, item)| {
        let mut entry = Compound::new();
        util::put_int(&mut entry, "slot", slot as i32);
        util::put(&mut entry, "item", Tag::Compound(item));
        entry
    });
    util::put_compounds(&mut memory.values, ITEMS, tags);
}

pub fn free_slot(entries: &[(usize, Compound)]) -> Option<usize> {
    (0..SLOTS).find(|slot| entries.iter().all(|(used, _)| used != slot))
}

fn save(host: &mut dyn ServerHost, entity: EntityRef, memory: &Memory) -> bool {
    DATA.set(host.attachments(), Holder::Entity(entity.id()), memory.values.clone()).is_ok()
}

pub fn spill(host: &mut dyn ServerHost, entity: EntityRef, memory: &mut Memory) {
    let mut kept = Vec::new();
    for (slot, item) in entries(memory) {
        let spawned = ItemStack::from_nbt(host, &item)
            .is_some_and(|stack| entity.spawn_at_location(host, stack, 0.5).is_ok());
        if !spawned {
            kept.push((slot, item));
        }
    }
    put_entries(memory, kept);
}

pub fn on_death(host: &mut dyn ServerHost, id: u32) {
    let Some(entity) = host.entity(id) else { return };
    if kind_id(host, entity) != STEED {
        return;
    }
    let Some(mut memory) = load(host, entity) else { return };
    if entries(&memory).is_empty() {
        return;
    }
    spill(host, entity, &mut memory);
    let _ = save(host, entity, &memory);
}

fn show(host: &mut dyn ServerHost, uuid: u128, entity: EntityRef, memory: &Memory, replace: MenuReplace) {
    let mut items: Vec<Option<ItemStack>> = vec![None; SLOTS];
    for (slot, item) in entries(memory) {
        items[slot] = ItemStack::from_nbt(host, &item);
    }
    let title = Text::translate("container.sandstorm.cyber_steed_cargo", Vec::new());
    if let Ok(Some(window)) = host.open_menu(uuid, ROWS, title, items, replace) {
        crate::more_common::lock(&OPEN).insert(uuid, (entity.id(), window));
    }
}

pub fn open(host: &mut dyn ServerHost, player: PlayerRef) {
    let Some(mount) = player.entity().vehicle(host) else { return };
    if kind_id(host, mount) != STEED {
        return;
    }
    let memory = load(host, mount).unwrap_or_default();
    if !memory.flag(MODULE) {
        tell(host, player, "message.sandstorm.cyber_steed_no_cargo");
        return;
    }
    show(host, player.uuid(), mount, &memory, MenuReplace::CloseFirst);
}

pub fn tick(host: &mut dyn ServerHost) {
    let calls = std::mem::take(&mut *crate::more_common::lock(&CALLS));
    for uuid in calls {
        if let Some(player) = host.player(uuid) {
            open(host, player);
        }
    }
}

fn take(host: &mut dyn ServerHost, player: PlayerRef, entity: EntityRef, memory: &mut Memory, slot: usize) -> bool {
    let before = memory.values.clone();
    let mut held = entries(memory);
    let Some(index) = held.iter().position(|(used, _)| *used == slot) else { return false };
    let Some(stack) = ItemStack::from_nbt(host, &held[index].1) else { return false };
    held.remove(index);
    put_entries(memory, held);
    if !save(host, entity, memory) {
        return false;
    }
    if player.give_stack(host, stack).is_err() {
        memory.values = before;
        let _ = save(host, entity, memory);
        return false;
    }
    true
}

fn insert(host: &mut dyn ServerHost, player: PlayerRef, entity: EntityRef, memory: &mut Memory, from: u32) -> bool {
    let Some((_, stack)) = player.inventory_slots(host).unwrap_or_default().into_iter().find(|(slot, _)| *slot == from)
    else {
        return false;
    };
    let mut held = entries(memory);
    let Some(free) = free_slot(&held) else { return false };
    let Some(item) = stack.to_nbt(host) else { return false };
    if player.set_inventory_slot(host, from, None).is_err() {
        return false;
    }
    held.push((free, item));
    put_entries(memory, held);
    if !save(host, entity, memory) {
        let _ = player.set_inventory_slot(host, from, Some(stack));
        return false;
    }
    true
}

pub fn clicked(host: &mut dyn ServerHost, event: &MenuClickedEvent) {
    let Some((id, window)) = crate::more_common::lock(&OPEN).get(&event.uuid).copied() else { return };
    if window != event.window {
        return;
    }
    let Some(player) = host.player(event.uuid) else { return };
    let usable = host.entity(id).filter(|entity| entity.is_alive(host) == Some(true));
    let Some((entity, mut memory)) = usable.and_then(|entity| Some((entity, load(host, entity)?))) else {
        host.close_menu(event.uuid);
        return;
    };
    if !memory.flag(MODULE) {
        host.close_menu(event.uuid);
        return;
    }
    let changed = match crate::more_capsule::classify(event.slot) {
        crate::more_capsule::Click::Stored(slot) => take(host, player, entity, &mut memory, slot),
        crate::more_capsule::Click::Carried(from) => insert(host, player, entity, &mut memory, from),
        crate::more_capsule::Click::Outside => false,
    };
    if changed {
        show(host, event.uuid, entity, &memory, MenuReplace::InPlace);
    }
}

pub fn closed(event: &MenuClosedEvent) {
    let mut open = crate::more_common::lock(&OPEN);
    if open.get(&event.uuid).is_some_and(|entry| entry.1 == event.window) {
        open.remove(&event.uuid);
    }
}

pub fn key_pressed(host: &mut dyn ClientHost, event: &KeyMappingPreEvent<'_>) -> bool {
    if event.mapping != "key.inventory" || !event.pressed {
        return false;
    }
    let riding = host
        .local_player()
        .and_then(|player| player.entity().vehicle(host))
        .and_then(|mount| mount.kind(host))
        .is_some_and(|kind| kind.id(host) == STEED);
    riding && host.send_payload_to_server(&PayloadId(CHANNEL.to_string()), PayloadBytes(Vec::new())).is_ok()
}

struct Receiver;

impl IPayloadHandler for Receiver {
    fn handle(&self, _: PayloadBytes, context: &mut dyn IPayloadContext) -> Result<(), PayloadHandleError> {
        if let Ok(player) = context.player() {
            crate::more_common::lock(&CALLS).push(player.uuid());
        }
        Ok(())
    }
}

pub fn register(r: &mut dyn Registrar) {
    let declaration = PayloadDeclaration::new(
        PayloadId(CHANNEL.to_string()),
        "1".to_string(),
        PayloadProtocol::Play,
        PayloadDirection::ToServer,
        true,
        HandlerThread::Main,
    );
    r.add_payload(declaration, Some(Arc::new(Receiver)), None);
}

pub fn selftest_fill(host: &mut dyn ServerHost, entity: EntityRef, id: &str, count: i32) -> bool {
    let Some(item) = item_stack(host, id, count).and_then(|stack| stack.to_nbt(host)) else { return false };
    let mut memory = load(host, entity).unwrap_or_default();
    memory.set_flag(MODULE, true);
    put_entries(&mut memory, vec![(0, item)]);
    save(host, entity, &memory)
}

#[cfg(test)]
mod steed_cargo_rules {
    use super::*;

    fn item(name: &str) -> Compound {
        let mut item = Compound::new();
        util::put_int(&mut item, name, 1);
        item
    }

    #[test]
    fn cargo_entries_survive_a_round_trip_through_the_saved_memory() {
        let mut memory = Memory::default();
        memory.set_flag(MODULE, true);
        let held = vec![(0, item("a")), (26, item("b"))];
        put_entries(&mut memory, held.clone());
        assert_eq!(entries(&memory), held);
        put_entries(&mut memory, Vec::new());
        assert!(entries(&memory).is_empty());
        assert!(memory.flag(MODULE));
    }

    #[test]
    fn a_full_hold_has_no_free_slot() {
        let held: Vec<(usize, Compound)> = (0..SLOTS).map(|slot| (slot, item("a"))).collect();
        assert_eq!(free_slot(&held), None);
        assert_eq!(free_slot(&held[1..]), Some(0));
        assert_eq!(free_slot(&[]), Some(0));
    }
}
