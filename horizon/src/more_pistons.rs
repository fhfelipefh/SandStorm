use crate::energy_grid;
use crate::energy_nbt as nbt;
use crate::item_fx as fx;
use crate::more_common as common;
use crate::more_piston_structure::{AIR, Cell, Material, Plan, Reaction, Resolver};
use mod_api::HostBlockStates;
use mod_api::{
    BlockEntityPart, BlockEntityTickEvent, BlockEntityTicksEvent, BlockPart, BlockState, Host, InteractionResult,
    LevelRef, LevelWriteHost, NeighborChangedEvent, OnPlaceEvent, PlayerRef, PushReaction, Registrar, ServerHost,
    SetPlacedByEvent, Text, UseItemOnEvent, UseWithoutItemEvent,
};
use std::collections::HashSet;
use std::sync::Mutex;

const ACCUMULATOR: &str = "sandstorm:solid_state_accumulator";
const TOP_SLAB_DROP: &str = "minecraft:smooth_stone_slab";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tier {
    Heavy,
    Tectonic,
    Compact,
}

impl Tier {
    pub fn head(self) -> &'static str {
        match self {
            Self::Heavy => "sandstorm:heavy_kinetic_piston_head",
            Self::Tectonic => "sandstorm:tectonic_kinetic_piston_head",
            Self::Compact => "sandstorm:compact_slab_piston_head",
        }
    }

    pub fn depth(self) -> usize {
        match self {
            Self::Heavy => 24,
            Self::Tectonic => 48,
            Self::Compact => 7,
        }
    }

    pub fn cost(self) -> i64 {
        match self {
            Self::Heavy => 100,
            Self::Tectonic => 250,
            Self::Compact => 35,
        }
    }

    pub fn capacity(self) -> i64 {
        match self {
            Self::Heavy => 5000,
            Self::Tectonic => 20000,
            Self::Compact => 2000,
        }
    }

    pub fn wpt_factor(self) -> i64 {
        match self {
            Self::Heavy => 20,
            Self::Tectonic => 25,
            Self::Compact => 10,
        }
    }

    pub fn charge_value(self, item: &str) -> Option<i64> {
        match (self, item) {
            (Self::Heavy | Self::Tectonic, "minecraft:redstone") => Some(400),
            (Self::Heavy, "minecraft:redstone_block") => Some(3600),
            (Self::Compact, "minecraft:redstone") => Some(200),
            _ => None,
        }
    }

    fn pitch(self) -> (f32, f32) {
        match self {
            Self::Heavy => (0.6, 0.7),
            Self::Tectonic => (0.8, 0.5),
            Self::Compact => (0.5, 1.2),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Piston {
    pub tier: Tier,
    pub sticky: bool,
}

pub const PISTONS: [(&str, Piston); 6] = [
    ("heavy_kinetic_piston", Piston { tier: Tier::Heavy, sticky: false }),
    ("heavy_sticky_kinetic_piston", Piston { tier: Tier::Heavy, sticky: true }),
    ("tectonic_kinetic_piston", Piston { tier: Tier::Tectonic, sticky: false }),
    ("tectonic_sticky_kinetic_piston", Piston { tier: Tier::Tectonic, sticky: true }),
    ("compact_slab_piston", Piston { tier: Tier::Compact, sticky: false }),
    ("compact_sticky_slab_piston", Piston { tier: Tier::Compact, sticky: true }),
];

pub fn from_block(id: &str) -> Option<Piston> {
    let path = id.strip_prefix("sandstorm:")?;
    PISTONS.iter().find(|entry| entry.0 == path).map(|entry| entry.1)
}

static CHECKS: Mutex<Vec<(String, [i32; 3])>> = Mutex::new(Vec::new());

pub fn reset() {
    common::lock(&CHECKS).clear();
}

fn queue(dimension: &str, pos: [i32; 3]) {
    let mut checks = common::lock(&CHECKS);
    if checks.len() < 4096 {
        checks.push((dimension.to_owned(), pos));
    }
}

pub fn tick(host: &mut dyn ServerHost) {
    let checks = std::mem::take(&mut *common::lock(&CHECKS));
    let mut seen = HashSet::new();
    for (dimension, pos) in checks {
        if !seen.insert((dimension.clone(), pos)) {
            continue;
        }
        if let Some(level) = host.level(&dimension) {
            check(host, level, pos);
        }
    }
}

fn signalled(host: &dyn ServerHost, level: LevelRef, pos: [i32; 3], facing: &str) -> bool {
    let powers = |at: [i32; 3], direction| level.signal(host, at, direction).unwrap_or(0) > 0;
    let above = [pos[0], pos[1] + 1, pos[2]];
    common::DIRS.iter().any(|(name, step, direction)| {
        (*name != facing && powers(common::along(pos, *step, 1), *direction))
            || (*name != "down" && powers(common::along(above, *step, 1), *direction))
    }) || powers(pos, mod_api::Direction::Down)
}

fn cell(host: &dyn ServerHost, level: LevelRef, pos: [i32; 3]) -> Cell {
    let never = Cell { material: Material::Plain, reaction: Reaction::Never };
    if !level.is_loaded(host, pos) {
        return never;
    }
    let Some(state) = level.block_state(host, pos) else {
        return never;
    };
    let id = common::block_id(host, level, pos);
    let material = match id.as_str() {
        "minecraft:air" | "minecraft:cave_air" | "minecraft:void_air" => return AIR,
        "minecraft:slime_block" => Material::Slime,
        "minecraft:honey_block" => Material::Honey,
        _ => Material::Plain,
    };
    let states = host.block_states();
    let block_entity = states.has_block_entity(state) == Some(true);
    let reaction = match id.as_str() {
        "minecraft:barrier" | "minecraft:bedrock" | "minecraft:reinforced_deepslate" => Reaction::Never,
        "minecraft:obsidian" | "minecraft:crying_obsidian" | "minecraft:respawn_anchor" => Reaction::Obsidian,
        _ if id.ends_with("piston_head") => Reaction::Never,
        _ => match level.block_property(host, pos, "extended").as_deref() {
            Some("true") => Reaction::Never,
            Some(_) => Reaction::Free,
            None if states.destroy_speed(state) == Some(-1.0) => Reaction::Never,
            None => match states.push_reaction(state) {
                Some(PushReaction::Immoveable) => Reaction::Never,
                Some(PushReaction::Popped) => Reaction::Popped,
                Some(PushReaction::Push) => Reaction::PushOnly,
                _ => Reaction::Free,
            },
        },
    };
    let reaction = if block_entity && reaction != Reaction::Popped { Reaction::Never } else { reaction };
    Cell { material, reaction }
}

fn plan(
    host: &dyn ServerHost,
    level: LevelRef,
    pos: [i32; 3],
    facing: [i32; 3],
    piston: Piston,
    extending: bool,
) -> Option<Plan> {
    let read = |at| cell(host, level, at);
    let tectonic = piston.tier == Tier::Tectonic;
    Resolver::new(read, pos, facing, extending, piston.tier.depth(), tectonic).resolve()
}

fn shove(host: &mut dyn ServerHost, level: LevelRef, filled: &[[i32; 3]], step: [i32; 3]) {
    let mut moved = HashSet::new();
    for pos in filled {
        let low = std::array::from_fn(|axis| pos[axis] as f64);
        let high = fx::add(low, [1.0; 3]);
        for (entity, _) in fx::living_around(host, level, low, high, None) {
            if moved.insert(entity.id()) {
                let push = std::array::from_fn(|axis| f64::from(step[axis]) * if axis == 1 { 0.6 } else { 0.5 });
                fx::push(host, entity, push);
            }
        }
    }
}

fn carry(
    host: &mut dyn ServerHost,
    level: LevelRef,
    plan: &Plan,
    step: [i32; 3],
    head: Option<[i32; 3]>,
) -> Vec<[i32; 3]> {
    for pos in plan.destroy.iter().rev() {
        let _ = level.destroy_block(host, *pos, true, None, false);
    }
    let states: Vec<Option<BlockState>> = plan.push.iter().map(|pos| level.block_state(host, *pos)).collect();
    let targets: Vec<[i32; 3]> = plan.push.iter().map(|pos| common::along(*pos, step, 1)).collect();
    for (target, state) in targets.iter().zip(&states).rev() {
        if let Some(state) = state {
            fx::set_block(host, level, *target, *state);
        }
    }
    for pos in &plan.push {
        if !targets.contains(pos) && Some(*pos) != head {
            level.remove_block(host, *pos, true);
        }
    }
    targets
}

fn place_head(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3], piston: Piston, facing: &str) {
    if common::set_named(host, level, pos, piston.tier.head()) {
        common::set(host, level, pos, "facing", facing);
        common::set(host, level, pos, "type", if piston.sticky { "sticky" } else { "normal" });
    }
}

fn check(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3]) {
    let Some(piston) = from_block(&common::block_id(host, level, pos)) else {
        return;
    };
    let facing = common::prop(host, level, pos, "facing");
    let step = common::offset(&facing);
    let extended = common::prop(host, level, pos, "extended") == "true";
    let signal = signalled(host, level, pos, &facing);
    let head = common::along(pos, step, 1);
    let (volume, pitch) = piston.tier.pitch();
    if signal && !extended {
        let energy = stored(host, level, pos);
        if energy >= piston.tier.cost() {
            store(host, level, pos, energy - piston.tier.cost());
        }
        let Some(found) = plan(host, level, pos, step, piston, true) else {
            return;
        };
        let mut filled = carry(host, level, &found, step, Some(head));
        place_head(host, level, head, piston, &facing);
        common::set(host, level, pos, "extended", "true");
        filled.push(head);
        shove(host, level, &filled, step);
        common::sound(host, level, pos, "block.piston.extend", volume, pitch);
    } else if !signal && extended {
        common::set(host, level, pos, "extended", "false");
        if common::block_id(host, level, head) == piston.tier.head() {
            level.remove_block(host, head, false);
        }
        if piston.sticky
            && common::block_id(host, level, common::along(pos, step, 2)) != "minecraft:air"
            && let Some(found) = plan(host, level, pos, step, piston, false)
        {
            let back = [-step[0], -step[1], -step[2]];
            carry(host, level, &found, back, None);
        }
        common::sound(host, level, pos, "block.piston.contract", volume, pitch);
    }
}

fn stored(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3]) -> i64 {
    nbt::neighbor_energy(host, level, pos, nbt::ENERGY).unwrap_or(0)
}

fn store(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3], energy: i64) {
    nbt::set_neighbor_energy(host, level, pos, nbt::ENERGY, energy);
}

pub fn broke(host: &mut dyn ServerHost, player: PlayerRef, pos: [i32; 3], id: &str) {
    let Some(level) = player.level(host) else {
        return;
    };
    if let Some(piston) = from_block(id) {
        if common::prop(host, level, pos, "extended") == "true" {
            let head = common::along(pos, common::offset(&common::prop(host, level, pos, "facing")), 1);
            if common::block_id(host, level, head) == piston.tier.head() {
                level.remove_block(host, head, false);
            }
        }
        if common::prop(host, level, pos, "top_slab") == "true"
            && let Some(slab) = fx::new_stack(host, TOP_SLAB_DROP, 1)
        {
            let _ = level.pop_resource(host, pos, slab);
        }
        return;
    }
    if !id.ends_with("piston_head") {
        return;
    }
    let facing = common::prop(host, level, pos, "facing");
    let base = common::along(pos, common::offset(&facing), -1);
    let fits = from_block(&common::block_id(host, level, base)).is_some_and(|piston| piston.tier.head() == id);
    if fits && common::prop(host, level, base, "extended") == "true" {
        let drop = player.is_creative(host) != Some(true);
        let _ = level.destroy_block(host, base, drop, None, false);
    }
}

fn status(piston: Piston, energy: i64, slab: bool) -> String {
    let capacity = piston.tier.capacity();
    match piston.tier {
        Tier::Heavy => format!("§b⚡ Pistão Cinético: §f{energy} / {capacity} FE §7| §eEmpuxo: §f24 blocos"),
        Tier::Tectonic => {
            format!("§6🌋 Pistão Tectônico: §f{energy} / {capacity} FE §7| §eEmpuxo: §f48 blocos (Move Obsidiana)")
        }
        Tier::Compact => {
            let coupled = if slab { "§aAcoplada" } else { "§7Livre" };
            format!("§e⚡ Pistão Meia-Laje: §f{energy} / {capacity} FE §7| §bEmpuxo: §f7 blocos §7| §6Laje: {coupled}")
        }
    }
}

fn overlay(host: &mut dyn ServerHost, player: PlayerRef, line: String) {
    let _ = player.action_bar(host, Text::literal(line));
}

#[derive(Clone, Copy)]
pub struct PistonPart(pub Piston);

#[mod_api::horizon_part]
impl BlockPart for PistonPart {
    fn neighbor_changed(&self, _: &mut dyn LevelWriteHost, event: &mut NeighborChangedEvent) {
        queue(event.dimension.key().id(), [event.pos.x, event.pos.y, event.pos.z]);
    }

    fn on_place(&self, level: &mut dyn LevelWriteHost, event: &mut OnPlaceEvent) -> mod_api::Flow {
        if level.state_block(event.old).map(str::to_owned) != level.state_block(event.state).map(str::to_owned) {
            queue(event.dimension.key().id(), [event.pos.x, event.pos.y, event.pos.z]);
        }
        mod_api::Flow::Continue
    }

    fn set_placed_by(&self, host: &mut dyn ServerHost, event: &mut SetPlacedByEvent<'_>) {
        common::face_placer(host, event, false);
        queue(event.level.dimension_id(), event.pos);
    }

    fn use_without_item(&self, host: &mut dyn ServerHost, event: &mut UseWithoutItemEvent<'_>) -> Option<InteractionResult> {
        let player = host.player(event.click.player)?;
        let level = player.level(host)?;
        let pos = event.click.pos;
        let slab = common::prop(host, level, pos, "top_slab") == "true";
        if slab && player.entity().is_shift_key_down(host) == Some(true) {
            common::set(host, level, pos, "top_slab", "false");
            if let Some(stack) = fx::new_stack(host, TOP_SLAB_DROP, 1) {
                let _ = level.pop_resource(host, pos, stack);
            }
            common::sound(host, level, pos, "block.stone.break", 1.0, 1.0);
        } else {
            let energy = stored(host, level, pos);
            overlay(host, player, status(self.0, energy, slab));
        }
        Some(InteractionResult::Success)
    }

    fn use_item_on(&self, host: &mut dyn ServerHost, event: &mut UseItemOnEvent<'_>) -> Option<InteractionResult> {
        let player = host.player(event.click.player)?;
        let level = player.level(host)?;
        let pos = event.click.pos;
        let held = event.click.stack?;
        let id = fx::item_id(host, held);
        let creative = player.is_creative(host) == Some(true);
        let living = host.living(player.entity())?;
        let is_slab = id.ends_with("_slab") && host.item_block(held.item()).is_some();
        if self.0.tier == Tier::Compact && is_slab && common::prop(host, level, pos, "top_slab") != "true" {
            common::set(host, level, pos, "top_slab", "true");
            if !creative {
                fx::consume_held(host, living, event.click.hand);
            }
            common::sound(host, level, pos, "block.stone.place", 1.0, 1.0);
            overlay(host, player, "§aLaje acoplada com sucesso sobre o pistão!".to_owned());
            return Some(InteractionResult::Success);
        }
        let value = self.0.tier.charge_value(&id)?;
        let energy = stored(host, level, pos);
        let capacity = self.0.tier.capacity();
        if energy >= capacity {
            return Some(InteractionResult::Consume);
        }
        let next = (energy + value).min(capacity);
        store(host, level, pos, next);
        fx::consume_held(host, living, event.click.hand);
        common::sound(host, level, pos, "entity.experience_orb.pickup", 0.5, 1.2);
        overlay(host, player, format!("§a+{value} FE §7(§b{next} / {capacity} FE§7)"));
        queue(level.dimension_id(), pos);
        Some(InteractionResult::Success)
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for PistonPart {
    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        if from_block(event.block) == Some(self.0) {
            event.ticks = true;
        }
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let dimension = host.dimension();
        let pos = event.pos;
        let Some(level) = host.level(dimension) else {
            return;
        };
        let now = level.game_time(host).unwrap_or(0);
        let tier = self.0.tier;
        let capacity = tier.capacity();
        let before = nbt::read(&event.entity.nbt, nbt::ENERGY, 0);
        let charge = energy_grid::grid().wpt_charge(dimension, pos, now);
        let mut energy = before;
        if charge > 0 && energy < capacity {
            energy = (energy + charge * tier.wpt_factor()).min(capacity);
        }
        if tier == Tier::Heavy && energy < capacity {
            for at in nbt::neighbors(pos) {
                if common::block_id(host, level, at) != ACCUMULATOR {
                    continue;
                }
                let held = nbt::neighbor_energy(host, level, at, nbt::ACCUMULATOR_ENERGY).unwrap_or(0);
                let drain = (capacity - energy).min(100).min(held);
                if drain > 0 && nbt::set_neighbor_energy(host, level, at, nbt::ACCUMULATOR_ENERGY, held - drain) {
                    energy += drain;
                }
            }
        }
        if energy != before {
            nbt::write(&mut event.entity.nbt, nbt::ENERGY, energy);
        }
        if tier == Tier::Heavy && now % 4 == 0 && energy >= tier.cost() {
            queue(dimension, pos);
        }
    }
}

pub fn register(r: &mut dyn Registrar) {
    for (name, piston) in PISTONS {
        let key = r.block_key(&format!("sandstorm:{name}"));
        r.block_part(key, PistonPart(piston));
        let kind = r.block_entity_type(name).blocks(&[name]).build();
        r.block_entity_part(&kind, PistonPart(piston)).expect("native piston block entity");
    }
}

#[cfg(test)]
mod more_pistons_rules {
    use super::*;

    #[test]
    fn each_tier_follows_the_java_limits() {
        assert_eq!([Tier::Heavy, Tier::Tectonic, Tier::Compact].map(Tier::depth), [24, 48, 7]);
        assert_eq!([Tier::Heavy, Tier::Tectonic, Tier::Compact].map(Tier::cost), [100, 250, 35]);
        assert_eq!(Tier::Heavy.charge_value("minecraft:redstone_block"), Some(3600));
        assert_eq!(Tier::Tectonic.charge_value("minecraft:redstone_block"), None);
        assert_eq!(Tier::Compact.charge_value("minecraft:redstone"), Some(200));
    }

    #[test]
    fn heads_are_not_pistons_and_every_piston_resolves() {
        for (name, piston) in PISTONS {
            assert_eq!(from_block(&format!("sandstorm:{name}")), Some(piston));
            assert_eq!(from_block(piston.tier.head()), None);
        }
    }
}
