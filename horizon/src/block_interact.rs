use crate::item_fx as fx;
use mod_api::{
    BlockKey, BlockPart, BlockState, Hand, InteractionResult, LevelRef, LevelWriteHost, NeighborChangedEvent,
    OnPlaceEvent, PlayerRef, Registrar, ServerHost, UseItemOnEvent, UseWithoutItemEvent,
};
use std::collections::HashSet;
use std::sync::{Mutex, PoisonError};

const GATE: &str = "sandstorm:crushing_spike_gate";
const TRAPDOOR: &str = "sandstorm:collapsible_trapdoor";
const DOOR: &str = "sandstorm:biosphere_door";
const AQUIFER: &str = "sandstorm:brackish_aquifer";
const ANCHORS: [&str; 2] = ["sandstorm:rappel_anchor", "sandstorm:glowing_rappel_anchor"];
const ROPES: [&str; 2] = ["sandstorm:rappel_rope", "sandstorm:glowing_rappel_rope"];
const MAX_ROPE: i32 = 128;

struct Crush {
    level: LevelRef,
    pos: [i32; 3],
    ticks: u32,
}

struct Rope {
    level: LevelRef,
    anchor: [i32; 3],
    depth: i32,
    glowing: bool,
    retracting: bool,
    ticks: u32,
}

static CRUSHES: Mutex<Vec<Crush>> = Mutex::new(Vec::new());
static GATE_CHANGES: Mutex<Vec<(&'static str, [i32; 3])>> = Mutex::new(Vec::new());
static OPEN_DOORS: Mutex<Vec<(LevelRef, [i32; 3])>> = Mutex::new(Vec::new());
static ROPE_JOBS: Mutex<Vec<Rope>> = Mutex::new(Vec::new());

pub fn reset() {
    CRUSHES.lock().unwrap_or_else(PoisonError::into_inner).clear();
    GATE_CHANGES.lock().unwrap_or_else(PoisonError::into_inner).clear();
    OPEN_DOORS.lock().unwrap_or_else(PoisonError::into_inner).clear();
    ROPE_JOBS.lock().unwrap_or_else(PoisonError::into_inner).clear();
}

pub fn with_property(state: &str, key: &str, value: &str) -> Option<String> {
    let (name, rest) = state.split_once('[')?;
    let mut found = false;
    let properties: Vec<String> = rest
        .strip_suffix(']')?
        .split(',')
        .map(|pair| match pair.split_once('=') {
            Some((candidate, _)) if candidate == key => {
                found = true;
                format!("{key}={value}")
            }
            _ => pair.to_owned(),
        })
        .collect();
    let name = name.trim_start_matches("Block{").trim_end_matches('}');
    found.then(|| format!("{name}[{}]", properties.join(",")))
}

fn changed_state(host: &dyn ServerHost, state: BlockState, key: &str, value: &str) -> Option<BlockState> {
    let next = with_property(&host.block_state_string(state)?, key, value)?;
    host.block_state_id(&next)
}

pub fn set_property(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3], key: &str, value: &str) -> bool {
    let Some(state) = level.block_state(host, pos).and_then(|state| changed_state(host, state, key, value)) else {
        return false;
    };
    fx::set_block(host, level, pos, state)
}

fn block_at(host: &dyn ServerHost, level: LevelRef, pos: [i32; 3]) -> String {
    level.block(host, pos).map(|block| block.id(host)).unwrap_or_default()
}

fn is_open(host: &dyn ServerHost, level: LevelRef, pos: [i32; 3]) -> bool {
    level.block_property(host, pos, "open").as_deref() == Some("true")
}

fn toggle(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3]) -> bool {
    let open = !is_open(host, level, pos);
    set_property(host, level, pos, "open", if open { "true" } else { "false" });
    open
}

fn toggle_gate(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3]) {
    if toggle(host, level, pos) {
        fx::block_sound(host, level, pos, "minecraft:block.iron_trapdoor.open", 1.0, 0.9);
    } else {
        CRUSHES.lock().unwrap_or_else(PoisonError::into_inner).push(Crush { level, pos, ticks: 3 });
    }
}

pub fn drains_before_exhaustion(pos: [i32; 3]) -> i32 {
    let packed = ((i64::from(pos[0]) & 0x3FF_FFFF) << 38)
        | ((i64::from(pos[2]) & 0x3FF_FFFF) << 12)
        | (i64::from(pos[1]) & 0xFFF);
    3 + ((packed ^ 0x5_DEEC_E66D) as i32).wrapping_abs() % 4
}

fn fill_bottle(host: &mut dyn ServerHost, player: PlayerRef, level: LevelRef, pos: [i32; 3], hand: Hand) {
    let Some(living) = host.living(player.entity()) else {
        return;
    };
    fx::consume_held(host, living, hand);
    if let Some(bottle) = fx::new_stack(host, "sandstorm:brackish_water_bottle", 1) {
        if living.hand_item(host, hand).is_none() {
            let _ = living.set_hand_item(host, hand, Some(bottle));
        } else {
            let _ = player.give_stack(host, bottle);
        }
    }
    fx::block_sound(host, level, pos, "minecraft:item.bottle.fill", 1.0, 1.0);
    let drains = level.block_property(host, pos, "drains").and_then(|value| value.parse::<i32>().ok()).unwrap_or(0) + 1;
    if drains >= drains_before_exhaustion(pos) {
        if let Some(salt) = fx::new_stack(host, "sandstorm:mineral_salt", 2 + (fx::random_unit() * 3.0) as u32) {
            let _ = level.pop_resource(host, pos, salt);
        }
        let _ = level.destroy_block(host, pos, false, None, false);
    } else {
        set_property(host, level, pos, "drains", &drains.to_string());
    }
}

pub fn deploy_rope(level: LevelRef, anchor: [i32; 3], glowing: bool) {
    let mut jobs = ROPE_JOBS.lock().unwrap_or_else(PoisonError::into_inner);
    jobs.retain(|job| job.anchor != anchor);
    jobs.push(Rope { level, anchor, depth: 0, glowing, retracting: false, ticks: 0 });
}

pub fn find_anchor(host: &dyn ServerHost, level: LevelRef, mut pos: [i32; 3]) -> Option<[i32; 3]> {
    for _ in 0..=MAX_ROPE + 1 {
        let id = block_at(host, level, pos);
        if ANCHORS.contains(&id.as_str()) {
            return Some(pos);
        }
        if !ROPES.contains(&id.as_str()) {
            return None;
        }
        pos[1] += 1;
    }
    None
}

fn retract(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3]) {
    let Some(anchor) = find_anchor(host, level, pos) else {
        return;
    };
    let glowing = block_at(host, level, anchor) == ANCHORS[1];
    let mut depth = 0;
    while depth < MAX_ROPE && ROPES.contains(&block_at(host, level, [anchor[0], anchor[1] - depth - 1, anchor[2]]).as_str()) {
        depth += 1;
    }
    fx::block_sound(host, level, anchor, "minecraft:item.armor.equip_chain", 1.0, 1.2);
    let mut jobs = ROPE_JOBS.lock().unwrap_or_else(PoisonError::into_inner);
    jobs.retain(|job| job.anchor != anchor);
    jobs.push(Rope { level, anchor, depth, glowing, retracting: true, ticks: 0 });
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Fixture {
    Gate,
    Trapdoor,
    Aquifer,
    Anchor,
    Rope,
}

pub struct FixturePart(pub Fixture);

impl FixturePart {
    fn activate(
        &self,
        host: &mut dyn ServerHost,
        player: PlayerRef,
        level: LevelRef,
        pos: [i32; 3],
    ) -> Option<InteractionResult> {
        match self.0 {
            Fixture::Gate => toggle_gate(host, level, pos),
            Fixture::Trapdoor => {
                let open = toggle(host, level, pos);
                let sound =
                    if open { "minecraft:block.iron_trapdoor.open" } else { "minecraft:block.iron_trapdoor.close" };
                fx::block_sound(host, level, pos, sound, 1.0, 1.0);
                if open {
                    crate::block_contact::close_trapdoor_later(level, pos);
                }
            }
            Fixture::Anchor | Fixture::Rope => {
                if player.entity().is_shift_key_down(host) == Some(true) {
                    retract(host, level, pos);
                } else {
                    let anchor = find_anchor(host, level, pos)?;
                    crate::gap2_rappel::attach(host, player, level, anchor);
                }
            }
            Fixture::Aquifer => return None,
        }
        Some(InteractionResult::Success)
    }
}

#[mod_api::horizon_part]
impl BlockPart for FixturePart {
    fn use_without_item(&self, host: &mut dyn ServerHost, event: &mut UseWithoutItemEvent<'_>) -> Option<InteractionResult> {
        let player = host.player(event.click.player)?;
        let level = player.level(host)?;
        self.activate(host, player, level, event.click.pos)
    }

    fn use_item_on(&self, host: &mut dyn ServerHost, event: &mut UseItemOnEvent<'_>) -> Option<InteractionResult> {
        let player = host.player(event.click.player)?;
        let level = player.level(host)?;
        match self.0 {
            Fixture::Aquifer => {
                if fx::item_id(host, event.click.stack?) != "minecraft:glass_bottle" {
                    return None;
                }
                fill_bottle(host, player, level, event.click.pos, event.click.hand);
                Some(InteractionResult::Success)
            }
            Fixture::Gate => {
                if event.click.stack.and_then(|stack| host.item_block(stack.item())).is_some() {
                    return None;
                }
                self.activate(host, player, level, event.click.pos)
            }
            Fixture::Anchor | Fixture::Rope => self.activate(host, player, level, event.click.pos),
            Fixture::Trapdoor => None,
        }
    }

    fn neighbor_changed(&self, level: &mut dyn LevelWriteHost, event: &mut NeighborChangedEvent) {
        if self.0 == Fixture::Gate {
            let pos = [event.pos.x, event.pos.y, event.pos.z];
            gate_signal(level, event.dimension.key().id(), pos, event.state);
        }
    }

    fn on_place(&self, level: &mut dyn LevelWriteHost, event: &mut OnPlaceEvent) -> mod_api::Flow {
        if self.0 == Fixture::Gate && level.state_block(event.old) != level.state_block(event.state) {
            let pos = [event.pos.x, event.pos.y, event.pos.z];
            gate_signal(level, event.dimension.key().id(), pos, event.state);
        }
        mod_api::Flow::Continue
    }
}

fn gate_signal(level: &mut dyn LevelWriteHost, dimension: &'static str, pos: [i32; 3], state: BlockState) {
    let signal = level.has_neighbor_signal(pos);
    let open = level.state_property(state, "open").is_some_and(|value| value == "true");
    if signal == open {
        GATE_CHANGES.lock().unwrap_or_else(PoisonError::into_inner).push((dimension, pos));
    }
}

pub fn tick(host: &mut dyn ServerHost) {
    let changes = std::mem::take(&mut *GATE_CHANGES.lock().unwrap_or_else(PoisonError::into_inner));
    let mut seen = HashSet::new();
    for (dimension, pos) in changes {
        let Some(level) = host.level(dimension) else {
            continue;
        };
        if seen.insert(pos) && block_at(host, level, pos) == GATE {
            toggle_gate(host, level, pos);
        }
    }
    crushes(host);
    ropes(host);
    doors(host);
}

fn crushes(host: &mut dyn ServerHost) {
    let mut due = Vec::new();
    CRUSHES.lock().unwrap_or_else(PoisonError::into_inner).retain_mut(|crush| {
        crush.ticks = crush.ticks.saturating_sub(1);
        if crush.ticks == 0 {
            due.push((crush.level, crush.pos));
        }
        crush.ticks > 0
    });
    for (level, pos) in due {
        if block_at(host, level, pos) != GATE || is_open(host, level, pos) {
            continue;
        }
        fx::block_sound(host, level, pos, "minecraft:block.anvil.land", 0.7, 1.2);
        let low = [pos[0] as f64, pos[1] as f64, pos[2] as f64];
        for (entity, living) in fx::living_around(host, level, low, fx::add(low, [1.0; 3]), None) {
            if !fx::is_companion(host, living) {
                fx::hurt(host, entity, "generic", 12.0, None);
            }
        }
    }
}

fn ropes(host: &mut dyn ServerHost) {
    let mut jobs = std::mem::take(&mut *ROPE_JOBS.lock().unwrap_or_else(PoisonError::into_inner));
    jobs.retain_mut(|job| rope_step(host, job));
    ROPE_JOBS.lock().unwrap_or_else(PoisonError::into_inner).append(&mut jobs);
}

fn rope_step(host: &mut dyn ServerHost, job: &mut Rope) -> bool {
    job.ticks += 1;
    let level = job.level;
    let anchor = job.anchor;
    if !level.is_loaded(host, anchor) {
        return true;
    }
    let below = |depth: i32| [anchor[0], anchor[1] - depth, anchor[2]];
    if job.retracting {
        if job.depth > 0 {
            if ROPES.contains(&block_at(host, level, below(job.depth)).as_str()) {
                level.remove_block(host, below(job.depth), false);
            }
            job.depth -= 1;
            return true;
        }
        if ANCHORS.contains(&block_at(host, level, anchor).as_str()) {
            level.remove_block(host, anchor, false);
            let winch = if job.glowing { "sandstorm:glowing_rappel_winch" } else { "sandstorm:rappel_winch" };
            if let Some(stack) = fx::new_stack(host, winch, 1) {
                let _ = level.pop_resource(host, anchor, stack);
            }
            fx::block_sound(host, level, anchor, "minecraft:entity.item.pickup", 1.0, 1.0);
        }
        return false;
    }
    if job.ticks % 2 != 0 {
        return true;
    }
    if !ANCHORS.contains(&block_at(host, level, anchor).as_str()) {
        return false;
    }
    let next = below(job.depth + 1);
    let free = matches!(block_at(host, level, next).as_str(), "minecraft:air" | "minecraft:cave_air");
    let rope = fx::state_of(host, ROPES[usize::from(job.glowing)]);
    match rope.filter(|_| free && job.depth < MAX_ROPE) {
        Some(state) => {
            fx::set_block(host, level, next, state);
            job.depth += 1;
            let name = if job.glowing { "glow" } else { "crit" };
            fx::particles(host, level, name, fx::center(next), [0.1; 3], 0.02, 2);
            true
        }
        None => {
            fx::block_sound(host, level, below(job.depth), "minecraft:block.anvil.land", 0.8, 1.5);
            false
        }
    }
}

fn doors(host: &mut dyn ServerHost) {
    let players = crate::event_world::players(host);
    let Some(first) = players.first().and_then(|player| player.level(host)) else {
        return;
    };
    if first.game_time(host).unwrap_or(0) % 5 != 0 {
        return;
    }
    let mut wanted = Vec::new();
    for player in players {
        let (Some(level), Some(at)) = (player.level(host), player.entity().position(host)) else {
            continue;
        };
        let origin = fx::block_of(at);
        for x in -4..=4 {
            for y in -4..=4 {
                for z in -4..=4 {
                    let pos = [origin[0] + x, origin[1] + y, origin[2] + z];
                    if block_at(host, level, pos) == DOOR && !wanted.contains(&(level, pos)) {
                        wanted.push((level, pos));
                    }
                }
            }
        }
    }
    let previous = std::mem::take(&mut *OPEN_DOORS.lock().unwrap_or_else(PoisonError::into_inner));
    for (level, pos) in &wanted {
        if !is_open(host, *level, *pos) {
            set_property(host, *level, *pos, "open", "true");
        }
    }
    for (level, pos) in previous {
        if !wanted.contains(&(level, pos)) && block_at(host, level, pos) == DOOR {
            set_property(host, level, pos, "open", "false");
        }
    }
    *OPEN_DOORS.lock().unwrap_or_else(PoisonError::into_inner) = wanted;
}

fn attach(r: &mut dyn Registrar, block: &str, fixture: Fixture) -> BlockKey {
    let key = r.block_key(block);
    r.block_part(key, FixturePart(fixture));
    key
}

pub fn register(r: &mut dyn Registrar) {
    attach(r, GATE, Fixture::Gate);
    attach(r, TRAPDOOR, Fixture::Trapdoor);
    attach(r, AQUIFER, Fixture::Aquifer);
    for anchor in ANCHORS {
        attach(r, anchor, Fixture::Anchor);
    }
    for rope in ROPES {
        attach(r, rope, Fixture::Rope);
    }
}

#[cfg(test)]
mod block_interact_rules {
    use super::*;

    #[test]
    fn a_property_is_rewritten_inside_the_state_text() {
        let state = "sandstorm:crushing_spike_gate[facing=north,open=false]";
        let expected = Some("sandstorm:crushing_spike_gate[facing=north,open=true]");
        assert_eq!(with_property(state, "open", "true").as_deref(), expected);
        let vanilla = "Block{sandstorm:crushing_spike_gate}[facing=north,open=false]";
        assert_eq!(with_property(vanilla, "open", "true").as_deref(), expected);
        assert_eq!(with_property(state, "powered", "true"), None);
        assert_eq!(with_property("minecraft:sand", "open", "true"), None);
    }

    #[test]
    fn aquifers_give_between_three_and_six_bottles() {
        for x in -20..20 {
            assert!((3..=6).contains(&drains_before_exhaustion([x, 64, -x * 7])));
        }
    }
}
