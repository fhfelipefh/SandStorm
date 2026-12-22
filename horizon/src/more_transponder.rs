use crate::item_fx as fx;
use crate::more_common as common;
use crate::more_inventory;
use crate::sys_util as util;
use mod_api::{
    AttachmentCodec, AttachmentType, Compound, EntityInteractEvent, EntityRef, EntityUuid, Hand, Holder, HostSide,
    InteractionResult, ItemPart, ItemStack, LevelRef, PlayerRef, Registrar, ServerHost, Text, UseItemEvent,
    UseOnEvent,
};

pub const TAG: &str = "sandstorm:transponder_tag";
pub const TRACKER: &str = "sandstorm:signal_tracker";
const RECORDS: &str = "records";

static NETWORK: AttachmentType<Compound> = AttachmentType {
    namespace: "sandstorm",
    name: "transponders",
    default: Compound::new,
    codec: Some(AttachmentCodec { encode: |value| Ok(value.clone()), decode: |value| Ok(value.clone()) }),
    copy_on_death: false,
    sync: false,
};

#[derive(Clone, Debug, PartialEq)]
pub struct Record {
    pub id: String,
    pub name: String,
    pub pos: [i32; 3],
    pub block: bool,
}

pub fn upsert(records: &mut Vec<Record>, record: Record) {
    match records.iter_mut().find(|held| held.id == record.id) {
        Some(held) => *held = record,
        None => records.push(record),
    }
}

pub fn arrow(relative: f64) -> &'static str {
    let index = ((relative + 22.5).rem_euclid(360.0) / 45.0) as usize % 8;
    ["⬆", "↗", "➡", "↘", "⬇", "↙", "⬅", "↖"][index]
}

pub fn colour(distance: i32) -> &'static str {
    match distance {
        ..25 => "§a",
        25..75 => "§b",
        75..200 => "§e",
        200..600 => "§6",
        _ => "§c",
    }
}

fn load(host: &mut dyn ServerHost) -> Vec<Record> {
    let data = NETWORK.get(host.attachments(), Holder::Level).unwrap_or_default();
    util::compounds(&data, RECORDS)
        .map(|entry| Record {
            id: util::text(entry, "id"),
            name: util::text(entry, "name"),
            pos: ["x", "y", "z"].map(|key| util::int(entry, key)),
            block: util::flag(entry, "block"),
        })
        .collect()
}

fn save(host: &mut dyn ServerHost, records: &[Record]) {
    let entries = records.iter().map(|record| {
        let mut entry = Compound::new();
        util::put_text(&mut entry, "id", &record.id);
        util::put_text(&mut entry, "name", &record.name);
        for (key, value) in ["x", "y", "z"].iter().zip(record.pos) {
            util::put_int(&mut entry, key, value);
        }
        util::put_flag(&mut entry, "block", record.block);
        entry
    });
    let mut data = Compound::new();
    util::put_compounds(&mut data, RECORDS, entries);
    let _ = NETWORK.set(host.attachments(), Holder::Level, data);
}

fn register_record(host: &mut dyn ServerHost, record: Record) {
    let mut records = load(host);
    upsert(&mut records, record);
    save(host, &records);
}

fn custom_name(host: &dyn ServerHost, stack: &ItemStack) -> Option<String> {
    let named = stack.components().is_some_and(|all| all.as_nbt().contains_key(&"minecraft:custom_name".into()));
    named.then(|| stack.display_name_plain(host)).flatten()
}

fn overlay(host: &mut dyn ServerHost, player: PlayerRef, key: &str, arguments: Vec<String>) {
    let arguments = arguments.into_iter().map(Text::literal).collect();
    let _ = player.action_bar(host, Text::translate(key, arguments));
}

pub fn interact(host: &mut dyn ServerHost, event: &EntityInteractEvent<'_>) -> Option<InteractionResult> {
    let stack = event.stack?;
    if fx::item_id(host, stack) != TAG {
        return None;
    }
    let entity: EntityRef = host.entity(u32::try_from(event.entity).ok()?)?;
    let living = host.living(entity)?;
    if living.player(host).is_some() {
        return None;
    }
    let player = host.acting_player()?;
    let name = custom_name(host, stack).or_else(|| entity.name(host))?;
    let _ = entity.set_custom_name(host, Some(Text::literal(name.clone())));
    if let Some(mob) = host.mob(entity) {
        mob.set_persistence_required(host);
    }
    let pos = fx::block_of(entity.position(host)?);
    let id = entity.uuid(host)?.to_string();
    register_record(host, Record { id, name: name.clone(), pos, block: false });
    if player.is_creative(host) != Some(true) {
        let holder = host.living(player.entity())?;
        fx::consume_held(host, holder, event.hand);
    }
    overlay(host, player, "message.sandstorm.transponder_tag.entity_tagged", vec![name]);
    Some(InteractionResult::Success)
}

pub struct TagPart;

#[mod_api::horizon_part]
impl ItemPart for TagPart {
    fn use_on(&self, host: HostSide, event: &mut UseOnEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };
        let player = host.player(event.player)?;
        if player.entity().is_shift_key_down(host) != Some(true) {
            return None;
        }
        let level = player.level(host)?;
        let block = common::block_id(host, level, event.pos);
        let fallback = block.split(':').nth(1).unwrap_or(&block).replace('_', " ");
        let name = custom_name(host, event.stack).unwrap_or(fallback);
        let [x, y, z] = event.pos;
        let id = format!("{}:{x},{y},{z}", level.dimension_id());
        register_record(host, Record { id, name: name.clone(), pos: event.pos, block: true });
        if player.is_creative(host) != Some(true) {
            let holder = host.living(player.entity())?;
            fx::consume_held(host, holder, event.hand);
        }
        overlay(host, player, "message.sandstorm.transponder_tag.block_tagged", vec![name]);
        Some(InteractionResult::Success)
    }
}

pub struct TrackerPart;

#[mod_api::horizon_part]
impl ItemPart for TrackerPart {
    fn use_item(&self, host: HostSide, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return Some(InteractionResult::Success);
        };
        let player = host.player(event.player)?;
        let records = load(host);
        if records.is_empty() {
            overlay(host, player, "message.sandstorm.signal_tracker.no_signals", Vec::new());
            return Some(InteractionResult::Success);
        }
        let living = host.living(player.entity())?;
        let mut stack = living.hand_item(host, event.hand)?;
        let index = (more_inventory::int(&stack, "target_index").max(0) as usize + 1) % records.len();
        let mut data = more_inventory::data(&stack);
        util::put_int(&mut data, "target_index", index as i32);
        util::put_text(&mut data, "target_uuid", &records[index].id);
        if more_inventory::set_data(&mut stack, data) {
            let _ = living.set_hand_item(host, event.hand, Some(stack));
        }
        let name = records[index].name.clone();
        overlay(host, player, "message.sandstorm.signal_tracker.target_selected", vec![name]);
        Some(InteractionResult::Success)
    }
}

fn refresh(host: &mut dyn ServerHost, level: LevelRef, records: &mut Vec<Record>) -> bool {
    let mut changed = false;
    records.retain_mut(|record| {
        if record.block {
            return true;
        }
        let Ok(uuid) = record.id.parse::<u128>() else {
            return true;
        };
        let Some(entity) = level.entity_by_uuid(host, EntityUuid(uuid)) else {
            return true;
        };
        if entity.is_alive(host) == Some(false) {
            changed = true;
            return false;
        }
        if let Some(pos) = entity.position(host).map(fx::block_of)
            && pos != record.pos
        {
            record.pos = pos;
            changed = true;
        }
        true
    });
    changed
}

fn held_tracker(host: &dyn ServerHost, player: PlayerRef) -> Option<ItemStack> {
    let living = host.living(player.entity())?;
    [Hand::Main, Hand::Off]
        .into_iter()
        .filter_map(|hand| living.hand_item(host, hand))
        .find(|stack| fx::item_id(host, stack) == TRACKER)
}

fn guide(host: &mut dyn ServerHost, player: PlayerRef, stack: &ItemStack, records: &[Record]) {
    let (Some(at), Some(rotation)) = (player.entity().position(host), player.entity().rotation(host)) else {
        return;
    };
    let flat = |record: &Record| {
        (f64::from(record.pos[0]) + 0.5 - at[0]).powi(2) + (f64::from(record.pos[2]) + 0.5 - at[2]).powi(2)
    };
    let selected = util::text(&more_inventory::data(stack), "target_uuid");
    let Some(here) = player.level(host).map(|level| level.dimension_id()) else {
        return;
    };
    let prefix = format!("{here}:");
    let record = records
        .iter()
        .find(|record| record.id == selected)
        .or_else(|| {
            records.iter().filter(|record| record.id.starts_with(&prefix)).min_by(|a, b| flat(a).total_cmp(&flat(b)))
        });
    let Some(record) = record else {
        return;
    };
    if !record.id.starts_with(&prefix) {
        let warning = Text::translate("message.sandstorm.signal_tracker.other_dimension", Vec::new());
        let line = Text::literal(format!("§3[TRACKER] §e\"{}\" §c", record.name)).append(warning);
        let _ = player.action_bar(host, line);
        return;
    }
    let dx = f64::from(record.pos[0]) + 0.5 - at[0];
    let dz = f64::from(record.pos[2]) + 0.5 - at[2];
    let distance = flat(record).sqrt().round() as i32;
    let relative = (-dx).atan2(dz).to_degrees() - f64::from(rotation[0]);
    let dy = record.pos[1] - at[1] as i32;
    let height = if dy > 4 { " ▲" } else if dy < -4 { " ▼" } else { "" };
    let line = format!(
        "§3[TRACKER] {}{} §f{distance}m§7{height} §e\"{}\"",
        colour(distance),
        arrow(relative),
        record.name
    );
    let _ = player.action_bar(host, Text::literal(line));
}

pub fn tick(host: &mut dyn ServerHost) {
    let dimension = host.dimension();
    let Some(level) = host.level(dimension) else {
        return;
    };
    if level.game_time(host).unwrap_or(0) % 10 != 0 {
        return;
    }
    for player in crate::event_world::players(host) {
        let Some(stack) = held_tracker(host, player) else {
            continue;
        };
        let mut records = load(host);
        if let Some(level) = player.level(host)
            && refresh(host, level, &mut records)
        {
            save(host, &records);
        }
        guide(host, player, &stack, &records);
    }
}

pub fn register(r: &mut dyn Registrar) {
    let tag = r.item_key(TAG);
    r.item_part(tag, TagPart);
    let tracker = r.item_key(TRACKER);
    r.item_part(tracker, TrackerPart);
}

#[cfg(test)]
mod more_transponder_rules {
    use super::*;

    #[test]
    fn records_are_replaced_by_identifier() {
        let mut records = Vec::new();
        let record = |name: &str| Record { id: "a".into(), name: name.into(), pos: [0; 3], block: false };
        upsert(&mut records, record("first"));
        upsert(&mut records, record("second"));
        assert_eq!(records, vec![record("second")]);
    }

    #[test]
    fn arrows_cover_the_eight_headings() {
        assert_eq!([0.0, 90.0, 180.0, -90.0, -45.0, 359.0].map(arrow), ["⬆", "➡", "⬇", "⬅", "↖", "⬆"]);
        assert_eq!([10, 30, 100, 300, 900].map(colour), ["§a", "§b", "§e", "§6", "§c"]);
    }
}
