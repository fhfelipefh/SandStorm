#[path = "ship_build.rs"]
mod ship_build;

use mod_api::{BlockState, ConfigPath, EntityJoinLevelEvent, EntityRef, GameRuleValue, Heightmap, LeashHolder, LevelDimension, LevelRef, PlayerRespawnPositionEvent, PlayerSpawnLocationEvent, ServerHost, SpawnReason, StructureMirror, StructureRotation, Tag};
use ship_build::{Ship, Site};
use std::collections::{BTreeMap, HashSet};
use std::sync::Mutex;

pub const OVERWORLD: &str = "minecraft:overworld";
pub const GENERATOR: &str = "sandstorm:desert_planet";
pub const TEMPLATE: &str = "sandstorm:spaceship_crash_site";
pub const CABIN_X: i32 = 0;
pub const CABIN_Z: i32 = 4;
pub const CHUNK_RADIUS: i32 = 3;
pub const INVITED_TAG: &str = "sandstorm.invited";
const SPAWN_REACH: f64 = 3.0;
const STATE_FILE: &str = "spaceship.txt";
const VANILLA_BONUS_LOOT: &str = "minecraft:chests/spawn_bonus_chest";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ShipState {
    pub surface_y: i32,
    pub version: i32,
    pub bonus: bool,
}

impl ShipState {
    pub fn encode(self) -> String {
        format!("{} {} {}", self.surface_y, self.version, u8::from(self.bonus))
    }

    pub fn decode(text: &str) -> Option<Self> {
        let mut parts = text.split_whitespace().map(|p| p.parse::<i32>().ok());
        Some(ShipState { surface_y: parts.next()??, version: parts.next()??, bonus: parts.next()?? == 1 })
    }
}

#[derive(Default)]
struct Session {
    ship: Option<ShipState>,
    ready: bool,
    online: HashSet<u128>,
    ticks: u64,
}

static SESSION: Mutex<Option<Session>> = Mutex::new(None);

fn session<T>(run: impl FnOnce(&mut Session) -> T) -> Option<T> {
    let mut guard = SESSION.lock().ok()?;
    Some(run(guard.get_or_insert_with(Session::default)))
}

fn known_state() -> Option<ShipState> {
    session(|s| s.ship).flatten()
}

fn known_surface() -> Option<i32> {
    known_state().map(|ship| ship.surface_y)
}

fn is_sandstorm_world(host: &mut dyn ServerHost) -> bool {
    let Some(level) = host.level(OVERWORLD) else { return false };
    level.generator_type(host).is_some_and(|id| id.to_string() == GENERATOR)
}

pub fn cabin_spawn(surface_y: i32) -> [i32; 3] {
    [CABIN_X, surface_y + 1, CABIN_Z]
}

pub fn cabin_position(surface_y: i32) -> [f64; 3] {
    let [x, y, z] = cabin_spawn(surface_y);
    [x as f64 + 0.5, y as f64, z as f64 + 0.5]
}

pub fn near_spawn(position: [f64; 3]) -> bool {
    (position[0] - (CABIN_X as f64 + 0.5)).abs() <= SPAWN_REACH && (position[2] - (CABIN_Z as f64 + 0.5)).abs() <= SPAWN_REACH
}

pub fn inside_footprint(dx: i32, dz: i32) -> bool {
    let hull = (-30..=30).contains(&dz) && dx.abs() <= ship_build::fuselage_half_width(dz);
    hull || ((-7..=7).contains(&dx) && (-8..=12).contains(&dz))
}

pub fn inside_ship(pos: [f64; 3], surface_y: Option<i32>) -> bool {
    let block = [pos[0].floor() as i32, pos[1].floor() as i32, pos[2].floor() as i32];
    let level = surface_y.is_none_or(|y| (-1..=10).contains(&(block[1] - cabin_spawn(y)[1])));
    level && inside_footprint(block[0] - CABIN_X, block[2] - CABIN_Z)
}

pub fn protected(pos: [f64; 3]) -> bool {
    inside_ship(pos, known_surface())
}

pub fn is_hostile(kind: &str) -> bool {
    kind.starts_with("minecraft:")
        || crate::event_fauna::is_artificial(kind)
        || matches!(
            kind,
            "sandstorm:sandworm" | "sandstorm:scavenger_vulture" | "sandstorm:seismic_scorpion" | "sandstorm:defective_sentinel"
        )
}

pub fn deliberate(reason: SpawnReason) -> bool {
    matches!(
        reason,
        SpawnReason::SpawnItemUse
            | SpawnReason::Command
            | SpawnReason::Dispenser
            | SpawnReason::Breeding
            | SpawnReason::Bucket
            | SpawnReason::Load
            | SpawnReason::DimensionTravel
            | SpawnReason::Conversion
    )
}

pub fn refuses_spawn(dimension: &str, kind: &str, reason: SpawnReason, pos: [f64; 3]) -> bool {
    dimension == OVERWORLD && !deliberate(reason) && is_hostile(kind) && protected(pos)
}

pub fn invites(reason: SpawnReason) -> bool {
    matches!(
        reason,
        SpawnReason::SpawnItemUse | SpawnReason::Command | SpawnReason::Dispenser | SpawnReason::Breeding | SpawnReason::Bucket
    )
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Ties {
    pub invited: bool,
    pub named: bool,
    pub tamed: bool,
    pub owned: bool,
    pub leashed: bool,
    pub ridden_by_player: bool,
}

impl Ties {
    pub fn keeps(self) -> bool {
        self.invited || self.named || self.tamed || self.owned || self.leashed || self.ridden_by_player
    }
}

pub fn evicts(kind: &str, pos: [f64; 3], surface_y: Option<i32>, ties: Ties) -> bool {
    is_hostile(kind) && !ties.keeps() && inside_ship(pos, surface_y)
}

fn ties(host: &mut dyn ServerHost, entity: EntityRef) -> Ties {
    let memory = crate::entity_world::load(host, entity);
    Ties {
        invited: entity.tags(host).unwrap_or_default().iter().any(|tag| tag == INVITED_TAG),
        named: entity.custom_name(host).is_ok_and(|name| name.is_some()),
        tamed: host.living(entity).and_then(|living| living.is_tamed(host)).unwrap_or(false),
        owned: memory.is_some_and(|memory| memory.uuid("owner").is_some() || memory.flag("overridden")),
        leashed: entity.leash_holder(host).is_some_and(|holder| !matches!(holder, LeashHolder::Unleashed)),
        ridden_by_player: entity
            .passengers(host)
            .unwrap_or_default()
            .into_iter()
            .any(|rider| crate::event_world::kind_of(host, rider).as_deref() == Some("minecraft:player")),
    }
}

fn intrudes(host: &mut dyn ServerHost, entity: EntityRef, kind: &str, pos: [f64; 3]) -> bool {
    let surface_y = known_surface();
    if surface_y.is_none() || !inside_ship(pos, surface_y) || !is_hostile(kind) || host.mob(entity).is_none() {
        return false;
    }
    let ties = ties(host, entity);
    evicts(kind, pos, surface_y, ties)
}

pub fn refuses_join(host: &mut dyn ServerHost, event: &EntityJoinLevelEvent<'_>) -> bool {
    if !event.loaded_from_disk || event.dimension != OVERWORLD || !protected(event.pos) || !is_sandstorm_world(host) {
        return false;
    }
    let Some(entity) = host.entity(event.entity) else { return false };
    intrudes(host, entity, event.kind, event.pos)
}

pub fn on_level_load(host: &mut dyn ServerHost, dimension: &str) {
    if dimension != OVERWORLD {
        return;
    }
    session(|s| *s = Session::default());
    if !is_sandstorm_world(host) {
        return;
    }
    if let Some(state) = load_state(host) {
        session(|s| s.ship = Some(state));
    }
    if let Some(level) = host.level(OVERWORLD) {
        level.set_game_rule(host, "minecraft:respawn_radius", GameRuleValue::Int(0));
    }
}

pub fn on_server_started(host: &mut dyn ServerHost) {
    if is_sandstorm_world(host) {
        ensure(host);
    }
}

pub fn tick(host: &mut dyn ServerHost) {
    let Some(ticks) = session(|s| {
        s.ticks += 1;
        s.ticks
    }) else {
        return;
    };
    if ticks % 10 != 1 || !is_sandstorm_world(host) {
        return;
    }
    let online: HashSet<u128> = host
        .level(OVERWORLD)
        .and_then(|level| level.online_players(host))
        .unwrap_or_default()
        .into_iter()
        .map(|player| player.uuid())
        .collect();
    let due = session(|s| {
        let joined = online.iter().any(|uuid| !s.online.contains(uuid));
        s.online = online;
        joined || !s.ready
    })
    .unwrap_or(false);
    if due {
        ensure(host);
    }
    if let Some(level) = host.level(OVERWORLD) {
        clear_intruders(host, level);
    }
}

fn state_path() -> Option<ConfigPath> {
    ConfigPath::new(STATE_FILE).ok()
}

fn load_state(host: &mut dyn ServerHost) -> Option<ShipState> {
    let bytes = host.world_data_files().read(&state_path()?).ok()?;
    ShipState::decode(std::str::from_utf8(&bytes).ok()?)
}

fn save_state(host: &mut dyn ServerHost, state: ShipState) {
    if let Some(path) = state_path() {
        let _ = host.world_data_files().write(&path, state.encode().as_bytes());
    }
    session(|s| {
        s.ship = Some(state);
        s.ready = true;
    });
}

fn load_chunks(host: &mut dyn ServerHost, level: LevelRef) -> bool {
    let mut loaded = true;
    for x in -CHUNK_RADIUS..=CHUNK_RADIUS {
        for z in -CHUNK_RADIUS..=CHUNK_RADIUS {
            loaded &= level.load_chunk(host, [(CABIN_X >> 4) + x, (CABIN_Z >> 4) + z]);
        }
    }
    loaded
}

fn template(host: &mut dyn ServerHost) -> Option<Vec<([i32; 3], &'static str)>> {
    let at = [CABIN_X, 64, CABIN_Z];
    let snapshot = host.structure_template(TEMPLATE, at, StructureRotation::None, StructureMirror::None)?;
    let blocks: Vec<([i32; 3], &'static str)> = snapshot
        .blocks
        .into_iter()
        .filter_map(|block| {
            let name = host.block_state_string(block.state)?;
            let offset = [block.pos[0] - at[0], block.pos[1] - at[1], block.pos[2] - at[2]];
            Some((offset, crate::struct_dungeon::intern(name)))
        })
        .collect();
    (!blocks.is_empty()).then_some(blocks)
}

fn reader(host: &dyn ServerHost, level: LevelRef) -> impl FnMut([i32; 3]) -> &'static str + '_ {
    let mut names: Vec<(BlockState, &'static str)> = Vec::new();
    move |pos| {
        let Some(state) = level.block_state(host, pos) else { return "minecraft:air" };
        if let Some((_, name)) = names.iter().find(|(known, _)| *known == state) {
            return name;
        }
        let name = host.block_state_string(state).map_or("minecraft:air", crate::struct_dungeon::intern);
        names.push((state, name));
        name
    }
}

fn vanilla_bonus_chest(host: &mut dyn ServerHost, level: LevelRef) -> Option<[i32; 3]> {
    let found = level.block_entities(host, [-32, -64, -32], [48, 320, 48])?;
    found.into_iter().filter(|entry| entry.id == "minecraft:chest").map(|entry| entry.pos).find(|pos| {
        let data = host.block_entity(level, *pos).and_then(|entity| entity.data(host));
        data.is_some_and(|data| matches!(data.get(&"LootTable".into()), Some(Tag::String(table)) if table.to_string_lossy() == VANILLA_BONUS_LOOT))
    })
}

fn adopt(host: &mut dyn ServerHost, level: LevelRef) -> Option<ShipState> {
    let [x, y, z] = level.respawn_data(host)?.pos;
    let below = level.block_state(host, [x, y - 1, z]).and_then(|state| host.block_state_string(state))?;
    ((x, z) == (CABIN_X, CABIN_Z) && crate::struct_plan::block_name(&below) == "minecraft:smooth_stone_slab")
        .then_some(ShipState { surface_y: y - 1, version: 0, bonus: false })
}

fn first_free(host: &mut dyn ServerHost) -> Option<Vec<i32>> {
    let heights = host.surface_heights(OVERWORLD, &ship_build::sample_columns(), Heightmap::WorldSurface).ok()?;
    heights.into_iter().collect()
}

enum Origin {
    Saved(ShipState),
    Damaged(ShipState),
    Untouched(Vec<i32>),
}

fn clear_vanilla_bonus(site: &mut Site, chest: [i32; 3]) {
    site.set(chest, "minecraft:air");
    for [dx, dz] in [[1, 0], [-1, 0], [0, 1], [0, -1]] {
        let torch = [chest[0] + dx, chest[1], chest[2] + dz];
        if crate::struct_plan::block_name(site.get(torch)).ends_with("torch") {
            site.set(torch, "minecraft:air");
        }
    }
}

struct Landing {
    changes: BTreeMap<[i32; 3], &'static str>,
    crate_loot: Option<[i32; 3]>,
    state: ShipState,
}

fn plan(site: &mut Site, origin: Origin, chest: Option<[i32; 3]>, template: &[([i32; 3], &'static str)]) -> ShipState {
    if let Some(chest) = chest {
        clear_vanilla_bonus(site, chest);
    }
    let state = match origin {
        Origin::Saved(state) => {
            ship_build::revisit(site, state.surface_y, state.bonus, state.version, template);
            state
        }
        Origin::Damaged(state) => {
            let bonus = chest.is_some();
            ship_build::land(site, state.surface_y, bonus, template);
            ShipState { bonus, ..state }
        }
        Origin::Untouched(heights) => {
            let bonus = chest.is_some();
            let surface_y = ship_build::choose_surface(site, &heights);
            ship_build::land(site, surface_y, bonus, template);
            ShipState { surface_y, version: ship_build::DESIGN_VERSION, bonus }
        }
    };
    let mut ship = Ship { site, cabin: cabin_spawn(state.surface_y), bonus: state.bonus };
    if !ship.standable() {
        ship.safe_pocket();
    }
    ShipState { version: ship_build::DESIGN_VERSION, ..state }
}

fn ensure(host: &mut dyn ServerHost) {
    let Some(level) = host.level(OVERWORLD) else { return };
    if !load_chunks(host, level) {
        return;
    }
    let Some(template) = template(host) else { return };
    let (origin, chest) = match known_state().or_else(|| load_state(host)) {
        Some(state) => (Origin::Saved(state), None),
        None => {
            let chest = vanilla_bonus_chest(host, level);
            match adopt(host, level) {
                Some(state) => (Origin::Damaged(state), chest),
                None => {
                    let Some(heights) = first_free(host) else { return };
                    (Origin::Untouched(heights), chest)
                }
            }
        }
    };
    let first = !matches!(origin, Origin::Saved(_));
    let landing = {
        let mut site = Site::new(reader(&*host, level));
        let state = plan(&mut site, origin, chest, &template);
        let crate_loot = site.crate_loot;
        Landing { changes: site.changes(), crate_loot, state }
    };
    commit(host, level, landing, first);
}

fn commit(host: &mut dyn ServerHost, level: LevelRef, landing: Landing, first: bool) {
    let Landing { changes, crate_loot, state } = landing;
    crate::struct_plan::place(host, changes.iter());
    save_state(host, state);
    let cabin = cabin_spawn(state.surface_y);
    level.set_respawn_data(host, cabin, 0.0, 0.0);
    let receiver = [cabin[0], cabin[1] + 6, cabin[2] + 1];
    crate::energy_nbt::set_neighbor_energy(host, level, receiver, crate::energy_nbt::ENERGY, i64::from(ship_build::STORED_ENERGY));
    if let Some([x, y, z]) = crate_loot {
        crate::loot::enqueue(format!("loot insert {x} {y} {z} loot sandstorm:chests/spawn_bonus_chest"));
    }
    if first || changes.len() > 64 {
        clear_intruders(host, level);
        move_to_cabin(host, level, state.surface_y);
    }
}

fn clear_intruders(host: &mut dyn ServerHost, level: LevelRef) {
    for entity in level.all_entities(host).unwrap_or_default() {
        let Some(pos) = entity.position(host).filter(|pos| protected(*pos)) else { continue };
        let Some(kind) = crate::event_world::kind_of(host, entity) else { continue };
        if intrudes(host, entity, &kind, pos) {
            entity.discard(host);
        }
    }
}

fn move_to_cabin(host: &mut dyn ServerHost, level: LevelRef, surface_y: i32) {
    for player in level.online_players(host).unwrap_or_default() {
        let entity = player.entity();
        if entity.position(host).is_some_and(|pos| near_spawn(pos) || protected(pos)) {
            entity.teleport_to(host, cabin_position(surface_y), None);
        }
    }
}

pub fn on_respawn_position(host: &mut dyn ServerHost, event: &mut PlayerRespawnPositionEvent<'_>) {
    if event.original_level != LevelDimension::Overworld || !near_spawn(event.original_position) || !is_sandstorm_world(host) {
        return;
    }
    let Some(surface_y) = known_surface() else { return };
    *event.level = LevelDimension::Overworld;
    *event.position = cabin_position(surface_y);
}

pub fn on_spawn_location(host: &mut dyn ServerHost, event: &mut PlayerSpawnLocationEvent<'_>) {
    if *event.level != LevelDimension::Overworld || !near_spawn(*event.position) || !is_sandstorm_world(host) {
        return;
    }
    let Some(surface_y) = known_surface() else { return };
    if (event.position[1] - cabin_position(surface_y)[1]).abs() >= 2.0 {
        *event.position = cabin_position(surface_y);
    }
}

#[cfg(test)]
mod spaceship_rules {
    use super::*;

    #[test]
    fn only_the_world_spawn_column_is_redirected_to_the_cabin() {
        assert!(near_spawn([0.5, 90.0, 4.5]));
        assert!(!near_spawn([300.0, 90.0, 4.5]));
        assert_eq!(cabin_position(70), [0.5, 71.0, 4.5]);
    }

    #[test]
    fn saved_state_round_trips() {
        let state = ShipState { surface_y: 79, version: 4, bonus: true };
        assert_eq!(ShipState::decode(&state.encode()), Some(state));
        assert_eq!(ShipState::decode("79"), None);
    }

    #[test]
    fn cabin_hull_and_corridors_count_as_inside() {
        for pos in [[0.5, 80.0, 4.5], [7.5, 80.0, 16.5], [0.5, 81.0, -20.5], [-6.5, 79.0, -3.5], [8.5, 90.0, 4.5]] {
            assert!(inside_ship(pos, Some(79)), "{pos:?}");
        }
        assert!(!inside_ship([20.5, 80.0, 4.5], Some(79)));
        assert!(!inside_ship([0.5, 40.0, 4.5], Some(79)));
        assert!(!inside_ship([0.5, 80.0, 60.5], Some(79)));
        assert!(inside_ship([0.5, 40.0, 4.5], None));
    }

    #[test]
    fn mobs_inside_the_ship_are_evicted_unless_a_player_owns_or_asked_for_them() {
        let surface = Some(79);
        for pos in [[-2.5, 82.0, 3.8], [3.8, 80.0, 11.5], [2.2, 80.0, -5.9]] {
            assert!(evicts("sandstorm:derelict_automaton", pos, surface, Ties::default()), "{pos:?}");
            assert!(evicts("sandstorm:laborer_unit", pos, surface, Ties::default()), "{pos:?}");
            assert!(evicts("minecraft:zombie", pos, surface, Ties::default()), "{pos:?}");
        }
        let inside = [0.5, 80.0, 4.5];
        for kept in [
            Ties { invited: true, ..Ties::default() },
            Ties { named: true, ..Ties::default() },
            Ties { tamed: true, ..Ties::default() },
            Ties { owned: true, ..Ties::default() },
            Ties { leashed: true, ..Ties::default() },
            Ties { ridden_by_player: true, ..Ties::default() },
        ] {
            assert!(!evicts("sandstorm:cyber_steed", inside, surface, kept), "{kept:?}");
        }
        assert!(!evicts("sandstorm:cybernetic_golem", inside, surface, Ties::default()));
        assert!(!evicts("sandstorm:derelict_automaton", [0.5, 91.0, 4.5], surface, Ties::default()));
        assert!(invites(SpawnReason::SpawnItemUse) && invites(SpawnReason::Command));
        assert!(!invites(SpawnReason::Natural) && !invites(SpawnReason::Load));
    }

    #[test]
    fn hostile_and_artificial_mobs_are_refused_unless_a_player_asked() {
        session(|s| s.ship = None);
        let cabin = [0.5, 80.0, 4.5];
        for kind in ["minecraft:zombie", "sandstorm:cyber_hound", "sandstorm:sandworm", "sandstorm:crawler_drone"] {
            assert!(refuses_spawn(OVERWORLD, kind, SpawnReason::Natural, cabin), "{kind}");
            assert!(refuses_spawn(OVERWORLD, kind, SpawnReason::Spawner, cabin), "{kind}");
            assert!(!refuses_spawn(OVERWORLD, kind, SpawnReason::SpawnItemUse, cabin), "{kind}");
            assert!(!refuses_spawn(OVERWORLD, kind, SpawnReason::Natural, [200.5, 80.0, 4.5]), "{kind}");
            assert!(!refuses_spawn("minecraft:the_nether", kind, SpawnReason::Natural, cabin), "{kind}");
        }
        assert!(!refuses_spawn(OVERWORLD, "sandstorm:mirage_decoy", SpawnReason::Triggered, cabin));
    }
}
