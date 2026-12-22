use crate::sys_util as util;
use mod_api::{
    AttachmentCodec, AttachmentType, BlockEntityPart, BlockEntityTickEvent, BlockEntityTicksEvent, BlockPart,
    BlockUpdateFlags, CanPlaceItemEvent, Compound, Holder, Host, HostBlockStates, InteractionResult, ItemKey, ItemStack, LevelRef,
    ModContainer, OnDestroyedByPlayerEvent, Registrar, ServerHost, SoundSource, Tag, Text, UseWithoutItemEvent,
};

pub const CORE: &str = "sandstorm:morphing_matrix_core";
const FLUID: &str = "sandstorm:morphing_fluid_transition";
const ALLOY: &str = "sandstorm:morphing_alloy_block";
pub const MORPHING: [&str; 3] =
    [ALLOY, "sandstorm:morphing_alloy_door", "sandstorm:morphing_alloy_window"];
pub const FEED: [&str; 2] = ["sandstorm:nanite_gallium_composite", "sandstorm:gallium_ingot"];
pub const RADIUS: i32 = 32;
pub const MAX_RESERVE: i32 = 2048;
pub const BLOCKS_PER_TICK: usize = 16;
const CHECKS_PER_TICK: usize = 128;
pub const TRANSITION_TICKS: i32 = 20;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Phase {
    #[default]
    Solid,
    Liquefying,
    Liquid,
    Solidifying,
}

impl Phase {
    fn of(value: i32) -> Self {
        match value {
            1 => Self::Liquefying,
            2 => Self::Liquid,
            3 => Self::Solidifying,
            _ => Self::Solid,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Saved {
    pub offset: [i32; 3],
    pub state: Compound,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Transition {
    pub offset: [i32; 3],
    pub ticks: i32,
    pub target: Option<Compound>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Matrix {
    pub phase: Phase,
    pub powered: bool,
    pub reserve: i32,
    pub cursor: i32,
    pub regen: i32,
    pub saved: Vec<Saved>,
    pub transitions: Vec<Transition>,
}

pub fn stage(ticks: i32, solidifying: bool) -> i32 {
    let step = (ticks / 4).min(4);
    if solidifying { 4 - step } else { step }
}

impl Matrix {
    pub fn power(&mut self, powered: bool) {
        if powered == self.powered {
            return;
        }
        self.powered = powered;
        if self.saved.is_empty() {
            return;
        }
        if powered {
            self.phase = Phase::Liquefying;
            self.cursor = self.saved.len() as i32 - 1;
        } else {
            self.phase = Phase::Solidifying;
            self.cursor = 0;
        }
    }

    pub fn feed(&mut self) -> bool {
        if self.reserve >= MAX_RESERVE {
            return false;
        }
        self.reserve += 1;
        true
    }

    pub fn encode(&self) -> Compound {
        let mut tag = Compound::new();
        util::put_int(&mut tag, "state", self.phase as i32);
        util::put_flag(&mut tag, "powered", self.powered);
        util::put_int(&mut tag, "reserve", self.reserve);
        util::put_int(&mut tag, "cursor", self.cursor);
        util::put_int(&mut tag, "regen", self.regen);
        util::put_compounds(
            &mut tag,
            "saved",
            self.saved.iter().map(|saved| {
                let mut entry = offset_tag(saved.offset);
                util::put(&mut entry, "block", Tag::Compound(saved.state.clone()));
                entry
            }),
        );
        util::put_compounds(
            &mut tag,
            "transitions",
            self.transitions.iter().map(|transition| {
                let mut entry = offset_tag(transition.offset);
                util::put_int(&mut entry, "ticks", transition.ticks);
                if let Some(target) = &transition.target {
                    util::put(&mut entry, "block", Tag::Compound(target.clone()));
                }
                entry
            }),
        );
        tag
    }

    pub fn decode(tag: &Compound) -> Self {
        Self {
            phase: Phase::of(util::int(tag, "state")),
            powered: util::flag(tag, "powered"),
            reserve: util::int(tag, "reserve"),
            cursor: util::int(tag, "cursor"),
            regen: util::int(tag, "regen"),
            saved: util::compounds(tag, "saved")
                .filter_map(|entry| {
                    util::child(entry, "block").map(|state| Saved { offset: offset_of(entry), state })
                })
                .collect(),
            transitions: util::compounds(tag, "transitions")
                .map(|entry| Transition {
                    offset: offset_of(entry),
                    ticks: util::int(entry, "ticks"),
                    target: util::child(entry, "block"),
                })
                .collect(),
        }
    }
}

fn offset_tag(offset: [i32; 3]) -> Compound {
    let mut tag = Compound::new();
    util::put_int(&mut tag, "x", offset[0]);
    util::put_int(&mut tag, "y", offset[1]);
    util::put_int(&mut tag, "z", offset[2]);
    tag
}

fn offset_of(tag: &Compound) -> [i32; 3] {
    [util::int(tag, "x"), util::int(tag, "y"), util::int(tag, "z")]
}

static MATRIX: AttachmentType<Matrix> = AttachmentType {
    namespace: "sandstorm",
    name: "morphing_matrix",
    default: Matrix::default,
    codec: Some(AttachmentCodec { encode: |value| Ok(value.encode()), decode: |tag| Ok(Matrix::decode(tag)) }),
    copy_on_death: false,
    sync: false,
};

fn load(host: &mut dyn ServerHost, pos: [i32; 3]) -> Option<Matrix> {
    MATRIX.get(host.attachments(), Holder::BlockEntity(pos)).ok()
}

fn store(host: &mut dyn ServerHost, pos: [i32; 3], value: Matrix) {
    let _ = MATRIX.set(host.attachments(), Holder::BlockEntity(pos), value);
}

fn add(pos: [i32; 3], offset: [i32; 3]) -> [i32; 3] {
    [pos[0] + offset[0], pos[1] + offset[1], pos[2] + offset[2]]
}

fn flags() -> BlockUpdateFlags {
    BlockUpdateFlags::CLIENTS | BlockUpdateFlags::KNOWN_SHAPE
}

fn place_fluid(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3], stage: i32) -> bool {
    let Some(state) = host.block_state_id(FLUID) else { return false };
    if level.set_block(host, pos, state, flags()) != Ok(true) {
        return false;
    }
    host.set_block_property(pos, "stage", &stage.to_string());
    true
}

fn scan(host: &mut dyn ServerHost, level: LevelRef, core: [i32; 3]) -> Vec<Saved> {
    let mut found = Vec::new();
    for dy in -RADIUS..=RADIUS {
        for dx in -RADIUS..=RADIUS {
            for dz in -RADIUS..=RADIUS {
                let pos = add(core, [dx, dy, dz]);
                if !level.is_loaded(host, pos) {
                    continue;
                }
                if util::block_id(host, level, pos).is_some_and(|id| MORPHING.contains(&id.as_str()))
                    && let Some(state) = level.block_state(host, pos).and_then(|state| host.block_state_nbt(state))
                {
                    found.push(Saved { offset: [dx, dy, dz], state });
                }
            }
        }
    }
    found
}

fn liquefy(host: &mut dyn ServerHost, level: LevelRef, core: [i32; 3], matrix: &mut Matrix) {
    let mut processed = 0;
    let mut checked = 0;
    while matrix.cursor >= 0 && processed < BLOCKS_PER_TICK && checked < CHECKS_PER_TICK {
        checked += 1;
        if let Some(saved) = matrix.saved.get(matrix.cursor as usize) {
            let offset = saved.offset;
            let pos = add(core, offset);
            if level.is_loaded(host, pos)
                && util::block_id(host, level, pos).is_some_and(|id| MORPHING.contains(&id.as_str()))
                && place_fluid(host, level, pos, 0)
            {
                matrix.transitions.push(Transition { offset, ticks: 0, target: None });
                matrix.feed();
                processed += 1;
            }
        }
        matrix.cursor -= 1;
    }
    if matrix.cursor < 0 {
        matrix.phase = Phase::Liquid;
        util::sound(host, util::center(core), "minecraft:block.lava.extinguish", SoundSource::Blocks, 1.0, 0.8);
    }
}

fn replaceable(host: &dyn ServerHost, level: LevelRef, pos: [i32; 3]) -> bool {
    level.block_state(host, pos).and_then(|state| host.block_states().replaceable(state)) == Some(true)
}

fn rebuild(host: &mut dyn ServerHost, level: LevelRef, core: [i32; 3], matrix: &mut Matrix, index: usize) -> bool {
    let Some(saved) = matrix.saved.get(index).cloned() else { return false };
    let pos = add(core, saved.offset);
    if matrix.reserve <= 0 || !level.is_loaded(host, pos) || !replaceable(host, level, pos) {
        return false;
    }
    if !place_fluid(host, level, pos, 4) {
        return false;
    }
    matrix.reserve -= 1;
    matrix.transitions.push(Transition { offset: saved.offset, ticks: 0, target: Some(saved.state) });
    true
}

fn solidify(host: &mut dyn ServerHost, level: LevelRef, core: [i32; 3], matrix: &mut Matrix) {
    let mut processed = 0;
    let mut checked = 0;
    while (matrix.cursor as usize) < matrix.saved.len() && processed < BLOCKS_PER_TICK && checked < CHECKS_PER_TICK {
        checked += 1;
        if rebuild(host, level, core, matrix, matrix.cursor as usize) {
            processed += 1;
        }
        matrix.cursor += 1;
    }
    if matrix.cursor as usize >= matrix.saved.len() {
        matrix.phase = Phase::Solid;
        util::sound(host, util::center(core), "minecraft:block.anvil.use", SoundSource::Blocks, 1.0, 1.2);
    }
}

fn regenerate(host: &mut dyn ServerHost, level: LevelRef, core: [i32; 3], matrix: &mut Matrix) {
    let total = matrix.saved.len();
    for _ in 0..total.min(32) {
        if matrix.regen as usize >= total {
            matrix.regen = 0;
        }
        let index = matrix.regen as usize;
        matrix.regen += 1;
        let pending = matrix.saved[index].offset;
        if matrix.transitions.iter().any(|transition| transition.offset == pending) {
            continue;
        }
        if rebuild(host, level, core, matrix, index) {
            let at = util::center(add(core, pending));
            util::sound(host, at, "minecraft:entity.iron_golem.repair", SoundSource::Blocks, 0.5, 1.5);
            break;
        }
    }
}

fn animate(host: &mut dyn ServerHost, level: LevelRef, core: [i32; 3], matrix: &mut Matrix) {
    let pending = std::mem::take(&mut matrix.transitions);
    for mut transition in pending {
        let pos = add(core, transition.offset);
        if !level.is_loaded(host, pos) {
            matrix.transitions.push(transition);
            continue;
        }
        if util::block_id(host, level, pos).as_deref() != Some(FLUID) {
            continue;
        }
        transition.ticks += 1;
        if transition.ticks < TRANSITION_TICKS {
            let value = stage(transition.ticks, transition.target.is_some());
            host.set_block_property(pos, "stage", &value.to_string());
            matrix.transitions.push(transition);
            continue;
        }
        let state = match &transition.target {
            Some(target) => host.block_state_from_nbt(target),
            None => host.block_state_id("minecraft:air"),
        };
        if let Some(state) = state {
            let _ = level.set_block(host, pos, state, flags() | BlockUpdateFlags::NEIGHBORS);
        }
    }
}

pub fn save_blueprint(host: &mut dyn ServerHost, player: u128, pos: [i32; 3]) {
    let dimension = host.dimension();
    let Some(level) = host.level(dimension) else { return };
    let Some(mut matrix) = load(host, pos) else { return };
    if matrix.phase != Phase::Solid {
        util::action_bar(host, player, Text::literal("Matrix must be solid before scanning."));
        return;
    }
    matrix.saved = scan(host, level, pos);
    matrix.regen = 0;
    let line = format!("Blueprint saved: {} blocks, reserve {}", matrix.saved.len(), matrix.reserve);
    store(host, pos, matrix);
    util::tell(host, player, Text::literal(line));
}

pub fn ui_data(host: &mut dyn ServerHost, pos: [i32; 3]) -> Option<Vec<i32>> {
    let matrix = load(host, pos)?;
    Some(vec![matrix.phase as i32, i32::try_from(matrix.saved.len()).unwrap_or(i32::MAX), matrix.reserve])
}

pub struct CorePart;

#[mod_api::horizon_part]
impl BlockPart for CorePart {
    fn use_without_item(&self, host: &mut dyn ServerHost, event: &mut UseWithoutItemEvent<'_>) -> Option<InteractionResult> {
        let player = event.click.player;
        if !util::sneaking(host, player) {
            return None;
        }
        save_blueprint(host, player, event.click.pos);
        Some(InteractionResult::Success)
    }

    fn on_destroyed_by_player(&self, host: &mut dyn ServerHost, event: &mut OnDestroyedByPlayerEvent<'_>) -> Option<bool> {
        let dimension = host.dimension();
        let level = host.level(dimension)?;
        let mut matrix = load(host, event.pos)?;
        let mut left = matrix.reserve.max(0) as u32;
        matrix.reserve = 0;
        store(host, event.pos, matrix);
        while left > 0 {
            let count = left.min(64);
            let Some(stack) = util::stack_of(host, ALLOY, count) else { break };
            if level.pop_resource(host, event.pos, stack).is_err() {
                break;
            }
            left -= count;
        }
        None
    }
}

pub struct CoreTicker {
    feed: Vec<ItemKey>,
}

#[mod_api::horizon_part]
impl BlockPart for CoreTicker {}

#[mod_api::horizon_part]
impl BlockEntityPart for CoreTicker {
    fn can_place_item(&self, event: &mut CanPlaceItemEvent<'_>) -> Option<bool> {
        Some(event.slot == 0 && self.feed.contains(&event.stack.item()))
    }

    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        if event.block == CORE {
            event.ticks = true;
        }
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let pos = event.pos;
        let dimension = host.dimension();
        let Some(level) = host.level(dimension) else { return };
        let Some(before) = load(host, pos) else { return };
        let mut matrix = before.clone();
        let fields = &mut *event.entity;
        let fed = fields.items.first().is_some_and(|slot| {
            slot.as_ref().is_some_and(|stack: &ItemStack| self.feed.contains(&stack.item()))
        });
        if fed && matrix.feed() {
            fields.items[0] = fields.items[0].take().and_then(|stack| stack.shrink(1));
        }
        matrix.power(level.has_neighbor_signal(host, pos));
        animate(host, level, pos, &mut matrix);
        match matrix.phase {
            Phase::Liquefying => liquefy(host, level, pos, &mut matrix),
            Phase::Solidifying => solidify(host, level, pos, &mut matrix),
            Phase::Solid if level.game_time(host).is_some_and(|now| now % 20 == 0) => {
                regenerate(host, level, pos, &mut matrix);
            }
            _ => {}
        }
        if matrix != before {
            store(host, pos, matrix);
        }
    }
}

pub fn arm(host: &mut dyn ServerHost, level: LevelRef, core: [i32; 3]) -> usize {
    let Some(mut matrix) = load(host, core) else { return 0 };
    matrix.saved = scan(host, level, core);
    matrix.reserve = MAX_RESERVE;
    matrix.phase = Phase::Solid;
    matrix.regen = 0;
    let saved = matrix.saved.len();
    store(host, core, matrix);
    saved
}

pub fn container() -> ModContainer {
    ModContainer {
        slots: 5,
        faces: [vec![0], vec![0], vec![0], vec![0], vec![0], vec![0]],
        inputs: vec![0],
        outputs: Vec::new(),
        menu: Some(crate::ui_layout::MACHINE5.to_owned()),
        facing: None,
    }
}

pub fn register(r: &mut dyn Registrar) {
    let feed = MORPHING.iter().chain(FEED.iter()).map(|id| r.item_key(id)).collect();
    let block = r.block_key(CORE);
    r.block_container(&block, container());
    r.block_part(block, CorePart);
    let kind = r.block_entity_type("morphing_matrix_core").blocks(&["morphing_matrix_core"]).build();
    r.block_entity_part(&kind, CoreTicker { feed }).expect("native morphing matrix block entity");
}

#[cfg(test)]
mod sys_morphing_rules {
    use super::*;

    fn saved(y: i32) -> Saved {
        let mut state = Compound::new();
        util::put_text(&mut state, "Name", ALLOY);
        Saved { offset: [0, y, 0], state }
    }

    #[test]
    fn redstone_edges_liquefy_from_the_top_and_solidify_from_the_bottom() {
        let mut matrix = Matrix { saved: vec![saved(1), saved(2)], ..Matrix::default() };
        matrix.power(true);
        assert_eq!((matrix.phase, matrix.cursor), (Phase::Liquefying, 1));
        matrix.cursor = 0;
        matrix.power(true);
        assert_eq!(matrix.cursor, 0);
        matrix.power(false);
        assert_eq!((matrix.phase, matrix.cursor), (Phase::Solidifying, 0));
    }

    #[test]
    fn empty_blueprint_ignores_power_and_reserve_is_capped() {
        let mut matrix = Matrix { reserve: MAX_RESERVE - 1, ..Matrix::default() };
        matrix.power(true);
        assert_eq!(matrix.phase, Phase::Solid);
        assert!(matrix.feed());
        assert!(!matrix.feed());
    }

    #[test]
    fn stages_and_saved_state_follow_java() {
        assert_eq!((stage(0, false), stage(19, false)), (0, 4));
        assert_eq!((stage(0, true), stage(19, true)), (4, 0));
        let matrix = Matrix {
            phase: Phase::Liquid,
            powered: true,
            reserve: 3,
            saved: vec![saved(4)],
            transitions: vec![Transition { offset: [1, 0, 0], ticks: 7, target: None }],
            ..Matrix::default()
        };
        assert_eq!(Matrix::decode(&matrix.encode()), matrix);
    }
}
