use crate::clone_network_saved_data::{BlockPos, CloneNetworkSavedData};
use crate::sys_util as util;
use mod_api::{
    AttachmentCodec, AttachmentType, BlockEntityPart, BlockEntityTickEvent, BlockEntityTicksEvent, BlockPart, Compound,
    Holder, Host, InteractionResult, ItemStack, LevelDimension, LevelRef, OnDestroyedByPlayerEvent,
    PlayerRespawnPositionEvent, Registrar, ServerHost, SoundSource, Tag, Text, UseItemOnEvent, UseWithoutItemEvent,
};
use std::collections::BTreeMap;
use std::sync::Mutex;

pub const POD: &str = "sandstorm:quantum_sleeper_pod";
pub const MAX_ENERGY: i32 = 100_000;
pub const GESTATION_ENERGY: i32 = 5_000;
pub const GESTATION_NUTRIENTS: i32 = 20;
const RECHARGE_PER_TICK: i64 = 50;
const EQUIPMENT_SLOTS: u32 = 41;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Pod {
    pub pos: BlockPos,
    pub dimension: String,
    pub has_clone: bool,
    pub items: Vec<(u32, Compound)>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Pods(pub Vec<Pod>);

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Vitals {
    pub energy: i32,
    pub nutrients: i32,
    pub updated: i64,
}

impl Default for Vitals {
    fn default() -> Self {
        Self { energy: MAX_ENERGY, nutrients: 100, updated: 0 }
    }
}

impl Vitals {
    pub fn recharge(&mut self, now: i64) {
        let gained = (now - self.updated).max(0).saturating_mul(RECHARGE_PER_TICK);
        self.energy = i64::from(self.energy).saturating_add(gained).min(i64::from(MAX_ENERGY)) as i32;
        self.updated = now;
    }

    pub fn gestate(&mut self) -> bool {
        if self.energy < GESTATION_ENERGY || self.nutrients < GESTATION_NUTRIENTS {
            return false;
        }
        self.energy -= GESTATION_ENERGY;
        self.nutrients -= GESTATION_NUTRIENTS;
        true
    }

    pub fn heal(&mut self, nutrients: i32, energy: i32) -> bool {
        if self.nutrients < nutrients || self.energy < energy {
            return false;
        }
        self.nutrients -= nutrients;
        self.energy -= energy;
        true
    }
}

pub fn nutrient_value(item: &str) -> Option<i32> {
    match item {
        "sandstorm:chitosan_extract" | "sandstorm:trehalose_sugar" | "sandstorm:osmolyte_glycerol" => Some(25),
        "sandstorm:potable_water_bottle" => Some(15),
        _ => None,
    }
}

impl Pods {
    pub fn ensure(&mut self, pos: BlockPos, dimension: &str) -> &mut Pod {
        let index = match self.0.iter().position(|pod| pod.pos == pos && pod.dimension == dimension) {
            Some(index) => index,
            None => {
                self.0.push(Pod { pos, dimension: dimension.to_owned(), ..Pod::default() });
                self.0.len() - 1
            }
        };
        &mut self.0[index]
    }

    pub fn remove(&mut self, pos: BlockPos, dimension: &str) -> Option<Pod> {
        let index = self.0.iter().position(|pod| pod.pos == pos && pod.dimension == dimension)?;
        Some(self.0.remove(index))
    }

    pub fn transfer_target(&self, pos: BlockPos, dimension: &str) -> Option<(BlockPos, String)> {
        self.0
            .iter()
            .find(|pod| pod.has_clone && pod.dimension == dimension && pod.pos != pos)
            .map(|pod| (pod.pos, pod.dimension.clone()))
    }

    pub fn respawn_target(&self, owner: u128, death: BlockPos, dimension: &str) -> Option<(BlockPos, String)> {
        let mut network = CloneNetworkSavedData::new();
        for pod in &self.0 {
            network.register_pod(Some(owner), Some(pod.pos), Some(&pod.dimension), None, pod.has_clone, 0);
        }
        network
            .find_nearest_ready_pod(Some(owner), Some(death), Some(dimension))
            .map(|record| (record.pos, record.dimension_id.clone()))
            .or_else(|| self.0.iter().find(|pod| pod.has_clone).map(|pod| (pod.pos, pod.dimension.clone())))
    }

    pub fn encode(&self) -> Compound {
        let mut tag = Compound::new();
        util::put_compounds(
            &mut tag,
            "pods",
            self.0.iter().map(|pod| {
                let mut entry = Compound::new();
                util::put_int(&mut entry, "x", pod.pos.0);
                util::put_int(&mut entry, "y", pod.pos.1);
                util::put_int(&mut entry, "z", pod.pos.2);
                util::put_text(&mut entry, "dimension", &pod.dimension);
                util::put_flag(&mut entry, "has_clone", pod.has_clone);
                util::put_compounds(
                    &mut entry,
                    "items",
                    pod.items.iter().map(|(slot, item)| {
                        let mut stored = Compound::new();
                        util::put_int(&mut stored, "slot", *slot as i32);
                        util::put(&mut stored, "item", Tag::Compound(item.clone()));
                        stored
                    }),
                );
                entry
            }),
        );
        tag
    }

    pub fn decode(tag: &Compound) -> Self {
        Self(
            util::compounds(tag, "pods")
                .map(|entry| Pod {
                    pos: (util::int(entry, "x"), util::int(entry, "y"), util::int(entry, "z")),
                    dimension: util::text(entry, "dimension"),
                    has_clone: util::flag(entry, "has_clone"),
                    items: util::compounds(entry, "items")
                        .filter_map(|stored| {
                            util::child(stored, "item").map(|item| (util::int(stored, "slot") as u32, item))
                        })
                        .collect(),
                })
                .collect(),
        )
    }
}

static PODS: AttachmentType<Pods> = AttachmentType {
    namespace: "sandstorm",
    name: "clone_pods",
    default: Pods::default,
    codec: Some(AttachmentCodec { encode: |value| Ok(value.encode()), decode: |tag| Ok(Pods::decode(tag)) }),
    copy_on_death: true,
    sync: false,
};

static VITALS: AttachmentType<Vitals> = AttachmentType {
    namespace: "sandstorm",
    name: "pod_vitals",
    default: Vitals::default,
    codec: Some(AttachmentCodec {
        encode: |value| {
            let mut tag = Compound::new();
            util::put_int(&mut tag, "energy", value.energy);
            util::put_int(&mut tag, "nutrients", value.nutrients);
            util::put_long(&mut tag, "updated", value.updated);
            Ok(tag)
        },
        decode: |tag| {
            Ok(Vitals {
                energy: util::int(tag, "energy"),
                nutrients: util::int(tag, "nutrients"),
                updated: util::long(tag, "updated"),
            })
        },
    }),
    copy_on_death: false,
    sync: false,
};

static DEATHS: Mutex<BTreeMap<u128, (BlockPos, String)>> = Mutex::new(BTreeMap::new());
static ARRIVALS: Mutex<BTreeMap<u128, (BlockPos, String)>> = Mutex::new(BTreeMap::new());

fn tuple(pos: [i32; 3]) -> BlockPos {
    (pos[0], pos[1], pos[2])
}

fn array(pos: BlockPos) -> [i32; 3] {
    [pos.0, pos.1, pos.2]
}

fn level_of(host: &dyn ServerHost, dimension: &str) -> Option<LevelRef> {
    host.level(dimension)
}

fn pods(host: &mut dyn ServerHost, player: u128) -> Option<Pods> {
    PODS.get(host.attachments(), Holder::Player(player)).ok()
}

fn save(host: &mut dyn ServerHost, player: u128, value: Pods) {
    let _ = PODS.set(host.attachments(), Holder::Player(player), value);
}

fn vitals(host: &mut dyn ServerHost, pos: [i32; 3]) -> Option<Vitals> {
    let mut value = VITALS.get(host.attachments(), Holder::BlockEntity(pos)).ok()?;
    let dimension = host.dimension();
    let now = level_of(host, dimension).and_then(|level| level.game_time(host)).unwrap_or(value.updated);
    value.recharge(now);
    Some(value)
}

fn keep_vitals(host: &mut dyn ServerHost, pos: [i32; 3], value: Vitals) {
    let _ = VITALS.set(host.attachments(), Holder::BlockEntity(pos), value);
}

fn destroyed(host: &dyn ServerHost, pod: (BlockPos, &str)) -> bool {
    let Some(level) = level_of(host, pod.1) else { return false };
    let pos = array(pod.0);
    level.is_loaded(host, pos) && util::block_id(host, level, pos).as_deref() != Some(POD)
}

fn give_back(host: &mut dyn ServerHost, player: u128, items: &[(u32, Compound)]) {
    for (_, item) in items {
        if let Some(stack) = ItemStack::from_nbt(host, item) {
            util::give(host, player, stack);
        }
    }
}

fn prune(host: &mut dyn ServerHost, player: u128) -> Option<Pods> {
    let mut value = pods(host, player)?;
    let lost: Vec<(BlockPos, String)> = value
        .0
        .iter()
        .filter(|pod| destroyed(host, (pod.pos, &pod.dimension)))
        .map(|pod| (pod.pos, pod.dimension.clone()))
        .collect();
    for (pos, dimension) in &lost {
        if let Some(pod) = value.remove(*pos, dimension) {
            save(host, player, value.clone());
            give_back(host, player, &pod.items);
        }
    }
    Some(value)
}

fn take_inventory(host: &mut dyn ServerHost, player: u128) -> Vec<(u32, Compound)> {
    let mut taken = Vec::new();
    for (slot, stack) in util::inventory(host, player) {
        if slot >= EQUIPMENT_SLOTS {
            continue;
        }
        if let Some(tag) = stack.to_nbt(host)
            && util::set_slot(host, player, slot, None)
        {
            taken.push((slot, tag));
        }
    }
    taken
}

fn restore_inventory(host: &mut dyn ServerHost, player: u128, items: &[(u32, Compound)]) {
    let occupied: Vec<u32> = util::inventory(host, player).iter().map(|(slot, _)| *slot).collect();
    for (slot, item) in items {
        let Some(stack) = ItemStack::from_nbt(host, item) else { continue };
        if occupied.contains(slot) || !util::set_slot(host, player, *slot, Some(stack.clone())) {
            util::give(host, player, stack);
        }
    }
}

fn move_to(host: &mut dyn ServerHost, player: u128, pos: BlockPos, dimension: &str) {
    let Some(entity) = host.player(player).map(|player| player.entity()) else { return };
    let at = [f64::from(pos.0) + 0.5, f64::from(pos.1) + 1.0, f64::from(pos.2) + 0.5];
    entity.teleport_to_level(host, dimension, at, None);
}

fn status(host: &mut dyn ServerHost, player: u128, value: Vitals, ready: bool) {
    let line = format!(
        "Clone pod: energy {}/{}, nutrients {}/100, clone {}",
        value.energy,
        MAX_ENERGY,
        value.nutrients,
        if ready { "ready. Sneak + use another pod to transfer." } else { "absent." }
    );
    util::action_bar(host, player, Text::literal(line));
}

pub fn ui_state(host: &mut dyn ServerHost, player: u128, pos: [i32; 3]) -> Option<(i32, i32, bool)> {
    let dimension = host.dimension();
    let mut value = prune(host, player)?;
    let current = vitals(host, pos)?;
    let ready = value.ensure(tuple(pos), dimension).has_clone;
    Some((current.energy, current.nutrients, ready))
}

pub fn activate(host: &mut dyn ServerHost, player: u128, pos: [i32; 3]) {
    let dimension = host.dimension();
    let Some(mut value) = prune(host, player) else { return };
    let Some(mut current) = vitals(host, pos) else { return };
    let here = value.ensure(tuple(pos), dimension).has_clone;
    if !here && current.gestate() {
        value.ensure(tuple(pos), dimension).has_clone = true;
        util::sound(host, util::center(pos), "minecraft:block.beacon.activate", SoundSource::Blocks, 1.0, 1.2);
    }
    let ready = value.ensure(tuple(pos), dimension).has_clone;
    save(host, player, value);
    keep_vitals(host, pos, current);
    status(host, player, current, ready);
}

pub fn seed(host: &mut dyn ServerHost, player: u128, pos: [i32; 3], ready: bool) {
    let dimension = host.dimension();
    let Some(mut value) = prune(host, player) else { return };
    value.ensure(tuple(pos), dimension).has_clone = ready;
    save(host, player, value);
    let updated = level_of(host, dimension).and_then(|level| level.game_time(host)).unwrap_or(0);
    keep_vitals(host, pos, Vitals { updated, ..Vitals::default() });
}

pub fn transfer(host: &mut dyn ServerHost, player: u128, pos: [i32; 3]) {
    let dimension = host.dimension();
    let Some(mut value) = prune(host, player) else { return };
    let source = tuple(pos);
    let Some((target, target_dimension)) = value.transfer_target(source, dimension) else {
        util::action_bar(host, player, Text::literal("No other pod with a ready clone in this dimension."));
        return;
    };
    let body = take_inventory(host, player);
    let mut leftovers = Vec::new();
    {
        let pod = value.ensure(source, dimension);
        leftovers.append(&mut pod.items);
        pod.items = body;
        pod.has_clone = true;
    }
    let stored = {
        let pod = value.ensure(target, &target_dimension);
        pod.has_clone = false;
        std::mem::take(&mut pod.items)
    };
    save(host, player, value);
    move_to(host, player, target, &target_dimension);
    restore_inventory(host, player, &stored);
    give_back(host, player, &leftovers);
    util::sound(host, util::center(array(target)), "minecraft:entity.player.teleport", SoundSource::Players, 1.0, 1.2);
    util::action_bar(host, player, util::key("message.sandstorm.consciousness_transferred"));
}

pub fn player_died(host: &mut dyn ServerHost, player: u128) {
    let Some(position) = util::position(host, player) else { return };
    let dimension = host.dimension().to_owned();
    if let Ok(mut deaths) = DEATHS.lock() {
        deaths.insert(player, (tuple(util::block_of(position)), dimension));
    }
}

fn dimension_of(id: &str) -> Option<LevelDimension> {
    match id {
        "minecraft:overworld" => Some(LevelDimension::Overworld),
        "minecraft:the_nether" => Some(LevelDimension::Nether),
        "minecraft:the_end" => Some(LevelDimension::End),
        _ => None,
    }
}

pub fn respawn_position(host: &mut dyn ServerHost, event: &mut PlayerRespawnPositionEvent<'_>) {
    let player = event.player.uuid();
    let Some((death, dimension)) = DEATHS.lock().ok().and_then(|mut deaths| deaths.remove(&player)) else { return };
    let Some(value) = prune(host, player) else { return };
    let Some((pos, pod_dimension)) = value.respawn_target(player, death, &dimension) else { return };
    let Some(level) = dimension_of(&pod_dimension) else { return };
    *event.level = level;
    *event.position = [f64::from(pos.0) + 0.5, f64::from(pos.1) + 1.0, f64::from(pos.2) + 0.5];
    if let Ok(mut arrivals) = ARRIVALS.lock() {
        arrivals.insert(player, (pos, pod_dimension));
    }
}

pub fn player_respawned(host: &mut dyn ServerHost, player: u128) {
    let Some((pos, dimension)) = ARRIVALS.lock().ok().and_then(|mut arrivals| arrivals.remove(&player)) else {
        return;
    };
    let Some(mut value) = pods(host, player) else { return };
    let pod = value.ensure(pos, &dimension);
    pod.has_clone = false;
    let stored = std::mem::take(&mut pod.items);
    save(host, player, value);
    restore_inventory(host, player, &stored);
    util::sound(host, util::center(array(pos)), "minecraft:block.beacon.activate", SoundSource::Blocks, 1.0, 1.5);
    util::tell(
        host,
        player,
        util::key_with("message.sandstorm.clone_respawned", vec![Text::literal("Sleeper Pod")]),
    );
}

pub struct PodPart;

#[mod_api::horizon_part]
impl BlockPart for PodPart {
    fn use_without_item(&self, host: &mut dyn ServerHost, event: &mut UseWithoutItemEvent<'_>) -> Option<InteractionResult> {
        let player = event.click.player;
        if util::sneaking(host, player) {
            transfer(host, player, event.click.pos);
        } else {
            activate(host, player, event.click.pos);
            crate::ui_console::open(host, player, crate::ui_console::Console::Pod, Some(event.click.pos));
        }
        Some(InteractionResult::Success)
    }

    fn use_item_on(&self, host: &mut dyn ServerHost, event: &mut UseItemOnEvent<'_>) -> Option<InteractionResult> {
        let stack = event.click.stack?;
        let item = util::item_id(host, stack);
        let gain = nutrient_value(&item)?;
        let player = event.click.player;
        let pos = event.click.pos;
        let mut current = vitals(host, pos)?;
        if current.nutrients >= 100 {
            return None;
        }
        let selected = host.player(player).and_then(|player| player.selected_slot(host))?;
        let slot = if event.click.hand == mod_api::Hand::Main { selected as u32 } else { 40 };
        let remaining = stack.clone().shrink(1);
        if !util::set_slot(host, player, slot, remaining) {
            return None;
        }
        current.nutrients = (current.nutrients + gain).min(100);
        keep_vitals(host, pos, current);
        if item == "sandstorm:potable_water_bottle"
            && let Some(bottle) = util::stack_of(host, "minecraft:glass_bottle", 1)
        {
            util::give(host, player, bottle);
        }
        Some(InteractionResult::Success)
    }

    fn on_destroyed_by_player(&self, host: &mut dyn ServerHost, event: &mut OnDestroyedByPlayerEvent<'_>) -> Option<bool> {
        let dimension = host.dimension();
        if let Some(mut value) = pods(host, event.player)
            && let Some(pod) = value.remove(tuple(event.pos), dimension)
        {
            save(host, event.player, value);
            give_back(host, event.player, &pod.items);
        }
        None
    }
}

pub struct PodTicker;

#[mod_api::horizon_part]
impl BlockPart for PodTicker {}

#[mod_api::horizon_part]
impl BlockEntityPart for PodTicker {
    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        if event.block == POD {
            event.ticks = true;
        }
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let pos = event.pos;
        let dimension = host.dimension();
        let Some(level) = level_of(host, dimension) else { return };
        let Some(now) = level.game_time(host) else { return };
        if now % 10 != 0 {
            return;
        }
        for player in level.online_players(host).unwrap_or_default() {
            let Some(at) = player.entity().position(host) else { continue };
            let inside = util::block_of(at);
            if inside[0] != pos[0] || inside[2] != pos[2] || inside[1] < pos[1] || inside[1] > pos[1] + 1 {
                continue;
            }
            let Some(living) = host.living(player.entity()) else { continue };
            let Some(mut current) = vitals(host, pos) else { return };
            let mut cured = false;
            let ailments: Vec<_> = ["minecraft:poison", "minecraft:wither"]
                .into_iter()
                .filter_map(|id| host.effect_key(id))
                .filter(|key| living.effects(host).unwrap_or_default().iter().any(|effect| effect.id == *key))
                .collect();
            if !ailments.is_empty() && current.heal(3, 500) {
                for effect in ailments {
                    living.remove_effect(host, effect);
                }
                cured = true;
            }
            let healed = living.health(host).is_some_and(|health| health < 20.0)
                && current.heal(1, 250)
                && living.heal(host, 1.0);
            keep_vitals(host, pos, current);
            if cured {
                util::action_bar(host, player.uuid(), util::key("message.sandstorm.pod_bio_cleansed"));
            } else if healed {
                util::action_bar(host, player.uuid(), util::key("message.sandstorm.pod_bio_healing"));
            }
        }
    }
}

pub fn register(r: &mut dyn Registrar) {
    let block = r.block_key(POD);
    r.block_part(block, PodPart);
    let kind = r.block_entity_type("quantum_sleeper_pod").blocks(&["quantum_sleeper_pod"]).build();
    r.block_entity_part(&kind, PodTicker).expect("native quantum sleeper pod block entity");
}

#[cfg(test)]
mod sys_clone_rules {
    use super::*;

    const OVERWORLD: &str = "minecraft:overworld";

    fn pod(x: i32, dimension: &str, has_clone: bool) -> Pod {
        Pod { pos: (x, 64, 0), dimension: dimension.to_owned(), has_clone, items: Vec::new() }
    }

    #[test]
    fn respawn_prefers_nearest_ready_pod_in_death_dimension_then_any() {
        let pods = Pods(vec![
            pod(100, OVERWORLD, true),
            pod(10, OVERWORLD, true),
            pod(1, OVERWORLD, false),
            pod(0, "minecraft:the_nether", true),
        ]);
        assert_eq!(pods.respawn_target(7, (0, 64, 0), OVERWORLD).unwrap().0, (10, 64, 0));
        assert!(pods.respawn_target(7, (0, 64, 0), "minecraft:the_end").is_some());
        assert!(Pods(vec![pod(1, OVERWORLD, false)]).respawn_target(7, (0, 64, 0), OVERWORLD).is_none());
    }

    #[test]
    fn transfer_needs_another_ready_pod_in_the_same_dimension() {
        let pods = Pods(vec![pod(0, OVERWORLD, true), pod(5, "minecraft:the_nether", true)]);
        assert!(pods.transfer_target((0, 64, 0), OVERWORLD).is_none());
        assert_eq!(pods.transfer_target((9, 64, 0), OVERWORLD).unwrap().0, (0, 64, 0));
    }

    #[test]
    fn gestation_and_recharge_follow_java_costs() {
        let mut vitals = Vitals { energy: 4_000, nutrients: 100, updated: 0 };
        assert!(!vitals.gestate());
        vitals.recharge(20);
        assert_eq!(vitals.energy, 5_000);
        assert!(vitals.gestate());
        assert_eq!((vitals.energy, vitals.nutrients), (0, 80));
        vitals.recharge(1_000_000);
        assert_eq!(vitals.energy, MAX_ENERGY);
    }

    #[test]
    fn saved_pods_round_trip_with_their_inventory() {
        let mut item = Compound::new();
        util::put_text(&mut item, "id", "minecraft:stick");
        let mut stored = pod(3, OVERWORLD, true);
        stored.items.push((39, item));
        let pods = Pods(vec![stored]);
        assert_eq!(Pods::decode(&pods.encode()), pods);
    }
}
