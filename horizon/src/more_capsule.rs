use crate::item_fx as fx;
use crate::more_common as common;
use crate::more_inventory;
use crate::sys_util as util;
use mod_api::{
    Compound, Hand, HostSide, InteractionResult, ItemPart, ItemStack, MenuClickedEvent, MenuClosedEvent, MenuReplace,
    PlayerRef, Registrar, ServerHost, Tag, Text, UseItemEvent, UseOnEvent,
};
use std::collections::HashMap;
use std::sync::{LazyLock, Mutex};

pub const CAPSULE: &str = "sandstorm:molecular_cargo_capsule";
pub const SLOTS: usize = 27;
const ITEMS: &str = "capsule_items";
const ROWS: u8 = 3;

static OPEN: LazyLock<Mutex<HashMap<u128, (Hand, i32)>>> = LazyLock::new(Mutex::default);

pub fn reset() {
    common::lock(&OPEN).clear();
}

#[derive(Debug, PartialEq, Eq)]
pub enum Click {
    Stored(usize),
    Carried(u32),
    Outside,
}

pub fn classify(slot: i32) -> Click {
    match usize::try_from(slot) {
        Ok(slot) if slot < SLOTS => Click::Stored(slot),
        Ok(slot) if slot < SLOTS + 27 => Click::Carried((slot - SLOTS + 9) as u32),
        Ok(slot) if slot < SLOTS + 36 => Click::Carried((slot - SLOTS - 27) as u32),
        _ => Click::Outside,
    }
}

pub fn fits_inside(item: &str) -> bool {
    item != CAPSULE && !item.ends_with("shulker_box")
}

fn contents(host: &dyn ServerHost, capsule: &ItemStack) -> Vec<Option<ItemStack>> {
    let mut slots: Vec<Option<ItemStack>> = vec![None; SLOTS];
    let data = more_inventory::data(capsule);
    for entry in util::compounds(&data, ITEMS) {
        let index = util::int(entry, "slot") as usize;
        if index < SLOTS {
            slots[index] = util::child(entry, "item").and_then(|item| ItemStack::from_nbt(host, &item));
        }
    }
    slots
}

fn write(host: &dyn ServerHost, capsule: &mut ItemStack, slots: &[Option<ItemStack>]) -> bool {
    let mut entries = Vec::new();
    for (index, stack) in slots.iter().enumerate() {
        let Some(stack) = stack else {
            continue;
        };
        let Some(item) = stack.to_nbt(host) else {
            return false;
        };
        let mut entry = Compound::new();
        util::put_int(&mut entry, "slot", index as i32);
        util::put(&mut entry, "item", Tag::Compound(item));
        entries.push(entry);
    }
    let mut data = more_inventory::data(capsule);
    util::put_compounds(&mut data, ITEMS, entries.into_iter());
    more_inventory::set_data(capsule, data)
}

fn held(host: &dyn ServerHost, player: PlayerRef, hand: Hand) -> Option<ItemStack> {
    let living = host.living(player.entity())?;
    living.hand_item(host, hand).filter(|stack| fx::item_id(host, stack) == CAPSULE)
}

fn show(host: &mut dyn ServerHost, uuid: u128, hand: Hand, capsule: &ItemStack, replace: MenuReplace) {
    let items = contents(host, capsule);
    let title = Text::translate("item.sandstorm.molecular_cargo_capsule", Vec::new());
    if let Ok(Some(window)) = host.open_menu(uuid, ROWS, title, items, replace) {
        common::lock(&OPEN).insert(uuid, (hand, window));
    }
}

fn open(host: &mut dyn ServerHost, uuid: u128, hand: Hand) -> Option<InteractionResult> {
    let player = host.player(uuid)?;
    let capsule = held(host, player, hand)?;
    show(host, uuid, hand, &capsule, MenuReplace::CloseFirst);
    if let (Some(level), Some(at)) = (player.level(host), player.entity().position(host)) {
        fx::sound(host, level, at, "minecraft:block.shulker_box.open", 0.8, 1.2);
    }
    Some(InteractionResult::Success)
}

fn take(host: &mut dyn ServerHost, player: PlayerRef, slots: &mut [Option<ItemStack>], index: usize) -> bool {
    let Some(stack) = slots[index].clone() else {
        return false;
    };
    if player.give_stack(host, stack).is_err() {
        return false;
    }
    slots[index] = None;
    true
}

fn put(host: &mut dyn ServerHost, player: PlayerRef, slots: &mut [Option<ItemStack>], from: u32) -> Option<bool> {
    let (_, stack) = player.inventory_slots(host)?.into_iter().find(|(slot, _)| *slot == from)?;
    if !fits_inside(&fx::item_id(host, &stack)) {
        return Some(false);
    }
    let free = slots.iter().position(Option::is_none)?;
    player.set_inventory_slot(host, from, None).ok()?;
    slots[free] = Some(stack);
    Some(true)
}

pub fn clicked(host: &mut dyn ServerHost, event: &MenuClickedEvent) {
    let Some((hand, window)) = common::lock(&OPEN).get(&event.uuid).copied() else {
        return;
    };
    if window != event.window {
        return;
    }
    let Some(player) = host.player(event.uuid) else {
        return;
    };
    let Some(mut capsule) = held(host, player, hand) else {
        return;
    };
    let mut slots = contents(host, &capsule);
    let changed = match classify(event.slot) {
        Click::Stored(index) => take(host, player, &mut slots, index),
        Click::Carried(from) => put(host, player, &mut slots, from) == Some(true),
        Click::Outside => false,
    };
    if !changed || !write(host, &mut capsule, &slots) {
        return;
    }
    let Some(living) = host.living(player.entity()) else {
        return;
    };
    let _ = living.set_hand_item(host, hand, Some(capsule.clone()));
    show(host, event.uuid, hand, &capsule, MenuReplace::InPlace);
}

pub fn closed(event: &MenuClosedEvent) {
    let mut open = common::lock(&OPEN);
    if open.get(&event.uuid).is_some_and(|entry| entry.1 == event.window) {
        open.remove(&event.uuid);
    }
}

pub struct CapsulePart;

#[mod_api::horizon_part]
impl ItemPart for CapsulePart {
    fn use_item(&self, host: HostSide, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        match host {
            HostSide::Server(host) => open(host, event.player, event.hand),
            _ => Some(InteractionResult::Success),
        }
    }

    fn use_on(&self, host: HostSide, event: &mut UseOnEvent<'_>) -> Option<InteractionResult> {
        match host {
            HostSide::Server(host) => open(host, event.player, event.hand),
            _ => Some(InteractionResult::Success),
        }
    }
}

pub fn register(r: &mut dyn Registrar) {
    let key = r.item_key(CAPSULE);
    r.item_part(key, CapsulePart);
}

#[cfg(test)]
mod more_capsule_rules {
    use super::*;

    #[test]
    fn menu_slots_map_to_the_capsule_and_the_player_inventory() {
        assert_eq!(classify(0), Click::Stored(0));
        assert_eq!(classify(27), Click::Carried(9));
        assert_eq!(classify(53), Click::Carried(35));
        assert_eq!(classify(54), Click::Carried(0));
        assert_eq!(classify(62), Click::Carried(8));
        assert_eq!(classify(-999), Click::Outside);
    }

    #[test]
    fn capsules_and_shulkers_stay_outside() {
        assert!(!fits_inside(CAPSULE));
        assert!(!fits_inside("minecraft:red_shulker_box"));
        assert!(fits_inside("minecraft:sand"));
    }
}
