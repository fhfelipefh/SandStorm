use crate::sys_util as util;
use mod_api::{
    AttachmentCodec, AttachmentType, BlockEntityPart, BlockEntityTickEvent, BlockEntityTicksEvent, BlockPart, CanPlaceItemEvent, Compound, Holder, Host, HostTransaction, InteractionResult, ItemKey, ItemResource, ItemStack,
    LevelRef, LightLayer, ModContainer, Registrar, ServerHost, SoundSource, Tag, Text, UseItemOnEvent,
    UseWithoutItemEvent,
};
use std::collections::{BTreeMap, HashSet, VecDeque};
use std::sync::Mutex;

pub const CONTROLLER: &str = "sandstorm:quantum_network_controller";
pub const DRIVE: &str = "sandstorm:quantum_disk_drive";
pub const CABLE: &str = "sandstorm:quantum_network_cable";
pub const TERMINAL: &str = "sandstorm:quantum_access_terminal";
pub const DRIVE_SLOTS: usize = 8;
const MENU_SLOTS: usize = 9;
const MAX_NODES: usize = 256;
pub const CONTROLLER_CAPACITY: i32 = 100_000;
const STORED_ITEMS: &str = "StoredItems";
const CUSTOM_DATA: &str = "minecraft:custom_data";

pub const TIERS: [(&str, i64, usize); 5] = [
    ("sandstorm:quantum_storage_cartridge_1k", 1_000, 64),
    ("sandstorm:quantum_storage_cartridge_4k", 4_000, 128),
    ("sandstorm:quantum_storage_cartridge_16k", 16_000, 256),
    ("sandstorm:quantum_storage_cartridge_64k", 64_000, 512),
    ("sandstorm:quantum_storage_cartridge_dimensional", 256_000, 1024),
];

pub fn tier(item: &str) -> Option<(i64, usize)> {
    TIERS.iter().find(|tier| tier.0 == item).map(|tier| (tier.1, tier.2))
}

pub fn insert_counts<T>(
    entries: &mut Vec<(T, i64)>,
    item: T,
    offered: i64,
    capacity: i64,
    max_types: usize,
    same: impl Fn(&T, &T) -> bool,
) -> i64 {
    let total: i64 = entries.iter().map(|entry| entry.1).sum();
    let accepted = offered.min(capacity - total);
    if accepted <= 0 {
        return 0;
    }
    match entries.iter().position(|entry| same(&entry.0, &item)) {
        Some(index) => entries[index].1 += accepted,
        None if entries.len() >= max_types => return 0,
        None => entries.push((item, accepted)),
    }
    accepted
}

pub fn extract_counts<T>(entries: &mut Vec<(T, i64)>, index: usize, wanted: i64) -> i64 {
    let Some(entry) = entries.get_mut(index) else { return 0 };
    let taken = wanted.min(entry.1).max(0);
    entry.1 -= taken;
    if entry.1 == 0 {
        entries.remove(index);
    }
    taken
}

pub fn controller_drain(drives: usize, nodes: usize) -> i32 {
    (1 + drives * 2 + nodes / 4) as i32
}

fn custom_data(cartridge: &ItemStack) -> Option<Compound> {
    cartridge.components().and_then(|all| util::child(all.as_nbt(), CUSTOM_DATA))
}

fn stored(host: &dyn ServerHost, cartridge: &ItemStack) -> Vec<(ItemStack, i64)> {
    let Some(data) = custom_data(cartridge) else { return Vec::new() };
    util::compounds(&data, STORED_ITEMS)
        .filter_map(|entry| {
            let template = ItemStack::from_nbt(host, &util::child(entry, "item_data")?)?;
            let count = util::long(entry, "stored_count");
            (count > 0).then_some((template, count))
        })
        .collect()
}

fn write_stored(host: &dyn ServerHost, cartridge: &mut ItemStack, entries: &[(ItemStack, i64)]) -> bool {
    let mut data = custom_data(cartridge).unwrap_or_else(Compound::new);
    let mut encoded = Vec::with_capacity(entries.len());
    for (template, count) in entries {
        let Some(item) = template.to_nbt(host) else { return false };
        let mut entry = Compound::new();
        util::put(&mut entry, "item_data", Tag::Compound(item));
        util::put_long(&mut entry, "stored_count", *count);
        encoded.push(entry);
    }
    util::put_compounds(&mut data, STORED_ITEMS, encoded.into_iter());
    let mut patch = Compound::new();
    util::put(&mut patch, CUSTOM_DATA, Tag::Compound(data));
    cartridge.apply_components(&patch).is_ok()
}

pub fn filled_cartridge(host: &dyn ServerHost, id: &str, entries: &[(&str, i64)]) -> Option<ItemStack> {
    let mut cartridge = util::stack_of(host, id, 1)?;
    let stored: Vec<(ItemStack, i64)> = entries
        .iter()
        .filter_map(|(item, count)| Some((util::stack_of(host, item, 1)?, *count)))
        .collect();
    if !stored.is_empty() && !write_stored(host, &mut cartridge, &stored) {
        return None;
    }
    Some(cartridge)
}

#[derive(Default)]
struct Cluster {
    controller: Option<[i32; 3]>,
    drives: Vec<[i32; 3]>,
    nodes: usize,
}

pub fn neighbors(pos: [i32; 3]) -> [[i32; 3]; 6] {
    let [x, y, z] = pos;
    [[x - 1, y, z], [x + 1, y, z], [x, y - 1, z], [x, y + 1, z], [x, y, z - 1], [x, y, z + 1]]
}

fn scan(host: &dyn ServerHost, level: LevelRef, start: [i32; 3]) -> Cluster {
    let mut cluster = Cluster::default();
    let mut visited = HashSet::from([start]);
    let mut queue = VecDeque::from([start]);
    while let Some(pos) = queue.pop_front() {
        match util::block_id(host, level, pos).as_deref() {
            Some(CONTROLLER) => {
                cluster.controller.get_or_insert(pos);
            }
            Some(DRIVE) => cluster.drives.push(pos),
            _ => {}
        }
        for next in neighbors(pos) {
            if visited.len() > MAX_NODES || visited.contains(&next) || !level.is_loaded(host, next) {
                continue;
            }
            if matches!(util::block_id(host, level, next).as_deref(), Some(CONTROLLER | DRIVE | CABLE | TERMINAL)) {
                visited.insert(next);
                queue.push_back(next);
            }
        }
    }
    cluster.nodes = visited.len();
    cluster
}

static ENERGY: AttachmentType<i32> = AttachmentType {
    namespace: "sandstorm",
    name: "network_energy",
    default: || CONTROLLER_CAPACITY,
    codec: Some(AttachmentCodec {
        encode: |value| {
            let mut tag = Compound::new();
            util::put_int(&mut tag, "energy", *value);
            Ok(tag)
        },
        decode: |tag| Ok(util::int(tag, "energy")),
    }),
    copy_on_death: false,
    sync: false,
};

fn energy(host: &mut dyn ServerHost, pos: [i32; 3]) -> i32 {
    ENERGY.get(host.attachments(), Holder::BlockEntity(pos)).unwrap_or(0)
}

fn set_energy(host: &mut dyn ServerHost, pos: [i32; 3], value: i32) {
    let _ = ENERGY.set(host.attachments(), Holder::BlockEntity(pos), value);
}

fn online(host: &mut dyn ServerHost, cluster: &Cluster) -> bool {
    match cluster.controller {
        Some(pos) => energy(host, pos) > 0,
        None => !cluster.drives.is_empty(),
    }
}

fn drain(host: &mut dyn ServerHost, cluster: &Cluster) {
    if let Some(pos) = cluster.controller {
        let left = energy(host, pos);
        set_energy(host, pos, (left - 1).max(0));
    }
}

fn replace_cartridge(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3], slot: usize, updated: &ItemStack) -> bool {
    let Some(handler) = util::container(host, level, pos) else { return false };
    let Some(old) = handler.resource(host, slot) else { return false };
    let resource = ItemResource::of(updated);
    host.transaction(|host, tx| {
        if handler.extract(host, tx, slot, &old, 1) == 1 && handler.insert(host, tx, slot, &resource, 1) == 1 {
            Ok(())
        } else {
            Err(())
        }
    })
    .is_ok()
}

struct Cartridge {
    pos: [i32; 3],
    slot: usize,
    stack: ItemStack,
    capacity: i64,
    types: usize,
}

fn cartridges(host: &mut dyn ServerHost, level: LevelRef, cluster: &Cluster) -> Vec<Cartridge> {
    let mut found = Vec::new();
    for pos in &cluster.drives {
        for (slot, stack) in util::contents(host, level, *pos, DRIVE_SLOTS) {
            if let Some((capacity, types)) = tier(&util::item_id(host, &stack)) {
                found.push(Cartridge { pos: *pos, slot, stack, capacity, types });
            }
        }
    }
    found
}

fn aggregate(host: &mut dyn ServerHost, level: LevelRef, cluster: &Cluster) -> Vec<(ItemStack, i64)> {
    let mut total: Vec<(ItemStack, i64)> = Vec::new();
    for cartridge in cartridges(host, level, cluster) {
        for (item, count) in stored(host, &cartridge.stack) {
            match total.iter_mut().find(|entry| entry.0.is_stackable_with(&item)) {
                Some(entry) => entry.1 += count,
                None => total.push((item, count)),
            }
        }
    }
    total
}

fn insert(host: &mut dyn ServerHost, level: LevelRef, cluster: &Cluster, offered: &ItemStack) -> u32 {
    let mut template = offered.clone();
    if template.set_count(1).is_err() {
        return 0;
    }
    let mut remaining = i64::from(offered.count());
    for mut cartridge in cartridges(host, level, cluster) {
        if remaining == 0 {
            break;
        }
        let mut entries = stored(host, &cartridge.stack);
        let accepted = insert_counts(
            &mut entries,
            template.clone(),
            remaining,
            cartridge.capacity,
            cartridge.types,
            |a, b| a.is_stackable_with(b),
        );
        if accepted > 0
            && write_stored(host, &mut cartridge.stack, &entries)
            && replace_cartridge(host, level, cartridge.pos, cartridge.slot, &cartridge.stack)
        {
            remaining -= accepted;
        }
    }
    offered.count() - remaining as u32
}

fn extract(host: &mut dyn ServerHost, level: LevelRef, cluster: &Cluster, wanted: &ItemStack) -> Option<ItemStack> {
    let limit = i64::from(host.max_stack_size(wanted.item()).unwrap_or(64));
    let mut needed = limit;
    for mut cartridge in cartridges(host, level, cluster) {
        if needed == 0 {
            break;
        }
        let mut entries = stored(host, &cartridge.stack);
        let Some(index) = entries.iter().position(|entry| entry.0.is_stackable_with(wanted)) else { continue };
        let taken = extract_counts(&mut entries, index, needed);
        if write_stored(host, &mut cartridge.stack, &entries)
            && replace_cartridge(host, level, cartridge.pos, cartridge.slot, &cartridge.stack)
        {
            needed -= taken;
        }
    }
    let mut result = wanted.clone();
    result.set_count(u32::try_from(limit - needed).ok().filter(|count| *count > 0)?).ok()?;
    Some(result)
}

static SELECTED: Mutex<BTreeMap<u128, usize>> = Mutex::new(BTreeMap::new());

fn item_name(host: &dyn ServerHost, stack: &ItemStack) -> Text {
    stack.display_name(host).unwrap_or_else(|| Text::literal(util::item_id(host, stack)))
}

fn network_at(host: &mut dyn ServerHost, player: u128, pos: [i32; 3]) -> Option<(LevelRef, Cluster)> {
    let dimension = host.dimension();
    let level = host.level(dimension)?;
    let cluster = scan(host, level, pos);
    if !online(host, &cluster) {
        util::action_bar(host, player, util::key("gui.sandstorm.datapad.status_offline"));
        return None;
    }
    Some((level, cluster))
}

pub fn ui_entries(host: &mut dyn ServerHost, player: u128, pos: [i32; 3]) -> Option<Vec<(String, i64)>> {
    let (level, cluster) = network_at(host, player, pos)?;
    let entries = aggregate(host, level, &cluster);
    Some(entries.iter().map(|(stack, count)| (util::item_id(host, stack), *count)).collect())
}

pub fn ui_withdraw(host: &mut dyn ServerHost, player: u128, pos: [i32; 3], index: usize) {
    let Some((level, cluster)) = network_at(host, player, pos) else { return };
    let entries = aggregate(host, level, &cluster);
    let Some((wanted, _)) = entries.get(index) else { return };
    if let Ok(mut selected) = SELECTED.lock() {
        selected.insert(player, index);
    }
    if let Some(stack) = extract(host, level, &cluster, wanted) {
        drain(host, &cluster);
        util::give(host, player, stack);
        util::sound(host, util::center(pos), "minecraft:entity.item.pickup", SoundSource::Blocks, 0.8, 1.2);
    }
}

pub struct TerminalPart;

#[mod_api::horizon_part]
impl BlockPart for TerminalPart {
    fn use_item_on(&self, host: &mut dyn ServerHost, event: &mut UseItemOnEvent<'_>) -> Option<InteractionResult> {
        let offered = event.click.stack?;
        let player = event.click.player;
        let Some((level, cluster)) = network_at(host, player, event.click.pos) else {
            return Some(InteractionResult::Fail);
        };
        let selected = host.player(player).and_then(|player| player.selected_slot(host))?;
        let slot = if event.click.hand == mod_api::Hand::Main { selected as u32 } else { 40 };
        if !util::set_slot(host, player, slot, None) {
            return Some(InteractionResult::Fail);
        }
        let accepted = insert(host, level, &cluster, offered);
        util::set_slot(host, player, slot, offered.clone().shrink(accepted));
        if accepted > 0 {
            drain(host, &cluster);
        }
        util::action_bar(host, player, Text::literal(format!("Stored {accepted} of {}", offered.count())));
        Some(InteractionResult::Success)
    }

    fn use_without_item(&self, host: &mut dyn ServerHost, event: &mut UseWithoutItemEvent<'_>) -> Option<InteractionResult> {
        let player = event.click.player;
        let Some((level, cluster)) = network_at(host, player, event.click.pos) else {
            return Some(InteractionResult::Fail);
        };
        let entries = aggregate(host, level, &cluster);
        if entries.is_empty() {
            util::action_bar(host, player, Text::literal("Network is empty."));
            return Some(InteractionResult::Success);
        }
        let previous = SELECTED.lock().ok().and_then(|selected| selected.get(&player).copied());
        if util::sneaking(host, player) {
            let index = previous.unwrap_or(0).min(entries.len() - 1);
            if let Some(stack) = extract(host, level, &cluster, &entries[index].0) {
                drain(host, &cluster);
                util::give(host, player, stack);
                let at = util::center(event.click.pos);
                util::sound(host, at, "minecraft:entity.item.pickup", SoundSource::Blocks, 0.8, 1.2);
            }
        } else {
            let console = crate::ui_console::Console::Terminal { page: 0 };
            if crate::ui_console::open(host, player, console, Some(event.click.pos)) {
                return Some(InteractionResult::Success);
            }
            let index = previous.map_or(0, |index| (index + 1) % entries.len());
            if let Ok(mut selected) = SELECTED.lock() {
                selected.insert(player, index);
            }
            let (item, count) = &entries[index];
            let line = Text::literal(format!("[{}/{}] {count} x ", index + 1, entries.len()))
                .append(item_name(host, item))
                .append(Text::literal(" (sneak to withdraw)"));
            util::action_bar(host, player, line);
        }
        Some(InteractionResult::Success)
    }
}

pub struct ControllerPart;

#[mod_api::horizon_part]
impl BlockPart for ControllerPart {
    fn use_without_item(&self, host: &mut dyn ServerHost, event: &mut UseWithoutItemEvent<'_>) -> Option<InteractionResult> {
        let dimension = host.dimension();
        let level = host.level(dimension)?;
        let cluster = scan(host, level, event.click.pos);
        let left = energy(host, event.click.pos);
        let line = format!(
            "Quantum network: {left}/{CONTROLLER_CAPACITY} energy, {} nodes, {} drives, {}/t",
            cluster.nodes,
            cluster.drives.len(),
            controller_drain(cluster.drives.len(), cluster.nodes)
        );
        util::tell(host, event.click.player, Text::literal(line));
        Some(InteractionResult::Success)
    }
}

pub struct ControllerTicker;

#[mod_api::horizon_part]
impl BlockPart for ControllerTicker {}

#[mod_api::horizon_part]
impl BlockEntityPart for ControllerTicker {
    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        if event.block == CONTROLLER {
            event.ticks = true;
        }
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let pos = event.pos;
        let dimension = host.dimension();
        let Some(level) = host.level(dimension) else { return };
        let Some(now) = level.game_time(host) else { return };
        if now % 20 != 0 {
            return;
        }
        let cluster = scan(host, level, pos);
        let above = [pos[0], pos[1] + 1, pos[2]];
        let daylight = level.day_time(host).is_some_and(|time| time.rem_euclid(24_000) < 12_000)
            && level.brightness(host, LightLayer::Sky, above) == Some(15);
        let gained = if daylight { 40 } else { 0 };
        let spent = controller_drain(cluster.drives.len(), cluster.nodes) * 20;
        let value = (energy(host, pos) + gained - spent).clamp(0, CONTROLLER_CAPACITY);
        set_energy(host, pos, value);
    }
}

pub struct DrivePart {
    cartridges: Vec<ItemKey>,
}

#[mod_api::horizon_part]
impl BlockPart for DrivePart {}

#[mod_api::horizon_part]
impl BlockEntityPart for DrivePart {
    fn can_place_item(&self, event: &mut CanPlaceItemEvent<'_>) -> Option<bool> {
        Some((event.slot as usize) < DRIVE_SLOTS && self.cartridges.contains(&event.stack.item()))
    }
}

pub fn drive_container() -> ModContainer {
    let slots: Vec<usize> = (0..DRIVE_SLOTS).collect();
    ModContainer {
        slots: MENU_SLOTS,
        faces: [slots.clone(), slots.clone(), slots.clone(), slots.clone(), slots.clone(), slots.clone()],
        inputs: slots,
        outputs: Vec::new(),
        menu: Some("minecraft:generic_9x1".to_owned()),
        facing: None,
    }
}

pub fn register(r: &mut dyn Registrar) {
    let cartridges = TIERS.iter().map(|tier| r.item_key(tier.0)).collect();
    let drive = r.block_key(DRIVE);
    r.block_container(&drive, drive_container());
    let drive_kind = r.block_entity_type("quantum_disk_drive").blocks(&["quantum_disk_drive"]).build();
    r.block_entity_part(&drive_kind, DrivePart { cartridges }).expect("native quantum disk drive block entity");
    let controller = r.block_key(CONTROLLER);
    r.block_part(controller, ControllerPart);
    let controller_kind =
        r.block_entity_type("quantum_network_controller").blocks(&["quantum_network_controller"]).build();
    r.block_entity_part(&controller_kind, ControllerTicker).expect("native quantum controller block entity");
    let terminal = r.block_key(TERMINAL);
    r.block_part(terminal, TerminalPart);
}

#[cfg(test)]
mod sys_storage_rules {
    use super::*;

    #[test]
    fn insertion_respects_capacity_and_type_limit() {
        let mut entries = Vec::new();
        let same = |a: &&str, b: &&str| a == b;
        assert_eq!(insert_counts(&mut entries, "sand", 700, 1_000, 2, same), 700);
        assert_eq!(insert_counts(&mut entries, "glass", 700, 1_000, 2, same), 300);
        assert_eq!(insert_counts(&mut entries, "sand", 1, 1_000, 2, same), 0);
        assert_eq!(extract_counts(&mut entries, 1, 1_000), 300);
        assert_eq!(insert_counts(&mut entries, "iron", 5, 1_000, 1, same), 0);
        assert_eq!(entries, vec![("sand", 700)]);
    }

    #[test]
    fn tiers_match_the_java_cartridges() {
        let java = include_str!("../../src/main/java/com/fhfelipefh/sandstorm/content/storage/StorageCartridgeTier.java");
        for (item, capacity, types) in TIERS {
            let id = item.rsplit('_').next().unwrap();
            assert!(java.contains(&format!("({capacity}, {types}, \"{id}\")")), "{item}");
        }
    }

    #[test]
    fn controller_consumption_matches_java_formula() {
        assert_eq!(controller_drain(0, 1), 1);
        assert_eq!(controller_drain(2, 9), 7);
    }

    #[test]
    fn drive_container_reaches_only_cartridge_slots() {
        let container = drive_container();
        assert!(container.faces.iter().flatten().all(|slot| *slot < DRIVE_SLOTS));
        assert!(container.slots >= DRIVE_SLOTS);
    }
}
