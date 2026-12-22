use mod_api::SpawnReason;
use std::cmp::Ordering as Order;
use std::collections::{HashMap, HashSet, VecDeque};
use std::sync::atomic::{AtomicI64, Ordering};
use std::sync::{LazyLock, Mutex, MutexGuard, PoisonError};

pub const LIFETIME: i64 = 40;
pub const SHIELD_RADIUS: i32 = 20;
pub const DAMPING_RADIUS: i32 = 32;
const MAX_FLAT_CELLS: usize = 1600;
const MAX_VOLUME_CELLS: usize = 3000;
const POST_LINK_SQ: i64 = 24 * 24;
const SALT_WALL_RATIO: f64 = 0.6;

const ENEMIES: [&str; 49] = [
    "minecraft:blaze", "minecraft:bogged", "minecraft:breeze", "minecraft:cave_spider", "minecraft:creaking",
    "minecraft:creeper", "minecraft:drowned", "minecraft:elder_guardian", "minecraft:ender_dragon",
    "minecraft:enderman", "minecraft:endermite", "minecraft:evoker", "minecraft:ghast", "minecraft:guardian",
    "minecraft:hoglin", "minecraft:husk", "minecraft:illusioner", "minecraft:magma_cube", "minecraft:phantom",
    "minecraft:piglin", "minecraft:piglin_brute", "minecraft:pillager", "minecraft:ravager", "minecraft:shulker",
    "minecraft:silverfish", "minecraft:skeleton", "minecraft:slime", "minecraft:spider", "minecraft:stray",
    "minecraft:vex", "minecraft:vindicator", "minecraft:warden", "minecraft:witch", "minecraft:wither",
    "minecraft:wither_skeleton", "minecraft:zoglin", "minecraft:zombie", "minecraft:zombie_villager",
    "minecraft:zombified_piglin", "minecraft:parched", "sandstorm:crawler_drone", "sandstorm:derelict_automaton",
    "sandstorm:fanghorn", "sandstorm:frostclaw", "sandstorm:glinthawk", "sandstorm:laborer_unit",
    "sandstorm:scout_drone", "sandstorm:scrap_sentinel", "sandstorm:warden_android",
];

const HOSTILE_FAUNA: [&str; 4] = [
    "sandstorm:sandworm", "sandstorm:apex_sandworm", "sandstorm:scavenger_vulture", "sandstorm:seismic_scorpion",
];

#[derive(Clone, Debug, PartialEq)]
pub enum Area {
    Sphere { radius: i32 },
    Flat { cells: HashSet<[i32; 2]>, min_y: i32, max_y: i32 },
    Volume { cells: HashSet<[i32; 3]> },
    Hull { polygon: Vec<[i32; 2]>, min_y: i32, max_y: i32 },
}

impl Area {
    pub fn contains(&self, center: [i32; 3], pos: [i32; 3]) -> bool {
        match self {
            Area::Sphere { radius } => distance_sq(center, pos) <= i64::from(*radius) * i64::from(*radius),
            Area::Flat { cells, min_y, max_y } => {
                (*min_y..=*max_y).contains(&pos[1]) && cells.contains(&[pos[0], pos[2]])
            }
            Area::Volume { cells } => cells.contains(&pos),
            Area::Hull { polygon, min_y, max_y } => {
                (*min_y..=*max_y).contains(&pos[1])
                    && polygon.len() >= 3
                    && (0..polygon.len()).all(|i| cross(polygon[i], polygon[(i + 1) % polygon.len()], [pos[0], pos[2]]) >= 0)
            }
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Zone {
    Shield { radius: i32 },
    Damping,
    Chiller { radius: i32 },
    Ward { area: Area, electronic_only: bool },
    IonicPost,
}

struct Entry {
    zone: Zone,
    seen: i64,
}

#[derive(Default)]
pub struct Zones {
    entries: HashMap<(String, [i32; 3]), Entry>,
}

pub fn distance_sq(a: [i32; 3], b: [i32; 3]) -> i64 {
    (0..3).map(|axis| (i64::from(a[axis]) - i64::from(b[axis])).pow(2)).sum()
}

fn alive(seen: i64, now: i64) -> bool {
    (0..=LIFETIME).contains(&(now - seen))
}

impl Zones {
    pub fn publish(&mut self, dim: &str, pos: [i32; 3], zone: Zone, now: i64) {
        self.entries.insert((dim.to_owned(), pos), Entry { zone, seen: now });
    }

    pub fn remove(&mut self, dim: &str, pos: [i32; 3]) {
        self.entries.remove(&(dim.to_owned(), pos));
    }

    pub fn touch(&mut self, dim: &str, pos: [i32; 3], now: i64) -> Option<bool> {
        let entry = self.entries.get_mut(&(dim.to_owned(), pos))?;
        entry.seen = now;
        Some(matches!(entry.zone, Zone::Ward { .. }))
    }

    pub fn prune(&mut self, now: i64) {
        self.entries.retain(|_, entry| alive(entry.seen, now));
    }

    fn any(&self, dim: &str, now: i64, test: impl Fn([i32; 3], &Zone) -> bool) -> bool {
        self.entries
            .iter()
            .any(|((d, center), entry)| d == dim && alive(entry.seen, now) && test(*center, &entry.zone))
    }

    pub fn shielded(&self, dim: &str, pos: [i32; 3], now: i64) -> bool {
        self.any(dim, now, |center, zone| match zone {
            Zone::Shield { radius } => Area::Sphere { radius: *radius }.contains(center, pos),
            _ => false,
        })
    }

    pub fn damped(&self, dim: &str, pos: [i32; 3], now: i64) -> bool {
        self.any(dim, now, |center, zone| {
            *zone == Zone::Damping && Area::Sphere { radius: DAMPING_RADIUS }.contains(center, pos)
        })
    }

    pub fn chilled(&self, dim: &str, pos: [i32; 3], now: i64) -> bool {
        self.any(dim, now, |center, zone| match zone {
            Zone::Chiller { radius } => Area::Sphere { radius: *radius }.contains(center, pos),
            _ => false,
        })
    }

    pub fn warded(&self, dim: &str, pos: [i32; 3], electronic: bool, now: i64) -> bool {
        self.any(dim, now, |center, zone| match zone {
            Zone::Ward { area, electronic_only } => (!electronic_only || electronic) && area.contains(center, pos),
            _ => false,
        })
    }

    pub fn ionic_posts(&self, dim: &str, now: i64) -> Vec<[i32; 3]> {
        self.entries
            .iter()
            .filter(|((d, _), entry)| {
                d == dim && alive(entry.seen, now) && matches!(entry.zone, Zone::IonicPost | Zone::Ward { area: Area::Hull { .. }, .. })
            })
            .map(|((_, pos), _)| *pos)
            .collect()
    }
}

static ZONES: LazyLock<Mutex<Zones>> = LazyLock::new(Mutex::default);
static NOW: AtomicI64 = AtomicI64::new(0);

fn zones() -> MutexGuard<'static, Zones> {
    ZONES.lock().unwrap_or_else(PoisonError::into_inner)
}

pub fn advance(now: i64) {
    NOW.store(now, Ordering::Relaxed);
    if now % 200 == 0 {
        zones().prune(now);
    }
}

fn now() -> i64 {
    NOW.load(Ordering::Relaxed)
}

pub fn publish(dim: &str, pos: [i32; 3], zone: Zone, time: i64) {
    NOW.store(time, Ordering::Relaxed);
    zones().publish(dim, pos, zone, time);
}

pub fn remove(dim: &str, pos: [i32; 3]) {
    zones().remove(dim, pos);
}

pub fn touch(dim: &str, pos: [i32; 3], time: i64) -> Option<bool> {
    NOW.store(time, Ordering::Relaxed);
    zones().touch(dim, pos, time)
}

pub fn reset() {
    zones().entries.clear();
    NOW.store(0, Ordering::Relaxed);
}

pub fn shielded(dim: &str, pos: [i32; 3]) -> bool {
    zones().shielded(dim, pos, now())
}

pub fn damped(dim: &str, pos: [i32; 3]) -> bool {
    zones().damped(dim, pos, now())
}

pub fn quiet(dim: &str, pos: [i32; 3]) -> bool {
    shielded(dim, pos) || damped(dim, pos)
}

pub fn chilled(dim: &str, pos: [i32; 3]) -> bool {
    zones().chilled(dim, pos, now())
}

pub fn warded(dim: &str, pos: [i32; 3], electronic: bool) -> bool {
    zones().warded(dim, pos, electronic, now())
}

pub fn ionic_posts(dim: &str) -> Vec<[i32; 3]> {
    zones().ionic_posts(dim, now())
}

pub fn is_blockable_reason(reason: SpawnReason) -> bool {
    matches!(
        reason,
        SpawnReason::Natural
            | SpawnReason::ChunkGeneration
            | SpawnReason::Spawner
            | SpawnReason::Patrol
            | SpawnReason::Reinforcement
            | SpawnReason::Jockey
            | SpawnReason::Event
            | SpawnReason::TrialSpawner
    )
}

pub fn ward_target(kind: &str) -> Option<bool> {
    if HOSTILE_FAUNA.contains(&kind) {
        return Some(false);
    }
    let electronic = crate::event_emp::is_android_or_automaton(kind) && kind.starts_with("sandstorm:");
    (electronic || ENEMIES.contains(&kind)).then_some(electronic)
}

pub fn blocks_natural_spawn(dim: &str, kind: &str, reason: SpawnReason, at: [f64; 3]) -> bool {
    let pos = [at[0].floor() as i32, at[1].floor() as i32, at[2].floor() as i32];
    is_blockable_reason(reason) && ward_target(kind).is_some_and(|electronic| warded(dim, pos, electronic))
}

pub fn flood_flat(
    origin: [i32; 3],
    range: i32,
    require_salt: bool,
    mut blocked: impl FnMut([i32; 3]) -> bool,
    mut salt: impl FnMut([i32; 3]) -> bool,
) -> Option<Area> {
    let [ox, y, oz] = origin;
    let steps = [[0, -1], [1, 0], [0, 1], [-1, 0]];
    let mut cells = HashSet::new();
    let mut walls = HashSet::new();
    let mut salt_walls = 0;
    let mut queue = VecDeque::new();
    for [dx, dz] in steps {
        let start = [ox + dx, y, oz + dz];
        if !blocked(start) && !blocked([start[0], y + 1, start[2]]) && cells.insert([start[0], start[2]]) {
            queue.push_back([start[0], start[2]]);
        }
    }
    while let Some([x, z]) = queue.pop_front() {
        for [dx, dz] in steps {
            let key = [x + dx, z + dz];
            if (key[0] - ox).abs() > range || (key[1] - oz).abs() > range {
                return None;
            }
            if cells.contains(&key) || walls.contains(&key) {
                continue;
            }
            let feet = [key[0], y, key[1]];
            let head = [key[0], y + 1, key[1]];
            if blocked(feet) || blocked(head) {
                walls.insert(key);
                if salt(feet) || salt(head) {
                    salt_walls += 1;
                }
                continue;
            }
            cells.insert(key);
            if cells.len() > MAX_FLAT_CELLS {
                return None;
            }
            queue.push_back(key);
        }
    }
    if cells.is_empty() || (require_salt && f64::from(salt_walls) < walls.len() as f64 * SALT_WALL_RATIO) {
        return None;
    }
    Some(Area::Flat { cells, min_y: y - 3, max_y: y + 8 })
}

pub fn flood_volume(origin: [i32; 3], range: i32, mut blocked: impl FnMut([i32; 3]) -> bool) -> Option<Area> {
    let steps = [[0, -1, 0], [0, 1, 0], [0, 0, -1], [0, 0, 1], [-1, 0, 0], [1, 0, 0]];
    let step = |at: [i32; 3], by: [i32; 3]| [at[0] + by[0], at[1] + by[1], at[2] + by[2]];
    let mut cells = HashSet::new();
    let mut queue = VecDeque::new();
    for by in steps {
        let start = step(origin, by);
        if !blocked(start) && cells.insert(start) {
            queue.push_back(start);
        }
    }
    while let Some(current) = queue.pop_front() {
        for by in steps {
            let next = step(current, by);
            if (0..3).any(|axis| (next[axis] - origin[axis]).abs() > range) {
                return None;
            }
            if cells.contains(&next) || blocked(next) {
                continue;
            }
            cells.insert(next);
            if cells.len() > MAX_VOLUME_CELLS {
                return None;
            }
            queue.push_back(next);
        }
    }
    (!cells.is_empty()).then_some(Area::Volume { cells })
}

fn cross(a: [i32; 2], b: [i32; 2], c: [i32; 2]) -> i64 {
    let delta = |to: i32, from: i32| i64::from(to) - i64::from(from);
    delta(b[0], a[0]) * delta(c[1], a[1]) - delta(b[1], a[1]) * delta(c[0], a[0])
}

pub fn convex_hull(points: &[[i32; 2]]) -> Vec<[i32; 2]> {
    let mut sorted = points.to_vec();
    sorted.sort_by(|a, b| match a[0].cmp(&b[0]) {
        Order::Equal => a[1].cmp(&b[1]),
        other => other,
    });
    let mut hull: Vec<[i32; 2]> = Vec::new();
    for _ in 0..2 {
        let start = hull.len();
        for &point in &sorted {
            while hull.len() >= start + 2 && cross(hull[hull.len() - 2], hull[hull.len() - 1], point) <= 0 {
                hull.pop();
            }
            hull.push(point);
        }
        hull.pop();
        sorted.reverse();
    }
    hull
}

pub fn ionic_hull(origin: [i32; 3], posts: &[[i32; 3]]) -> Option<Area> {
    let mut cluster = vec![origin];
    let mut index = 0;
    while index < cluster.len() {
        let current = cluster[index];
        for &post in posts {
            if !cluster.contains(&post) && distance_sq(current, post) <= POST_LINK_SQ {
                cluster.push(post);
            }
        }
        index += 1;
    }
    if cluster.len() < 3 {
        return None;
    }
    let points: Vec<[i32; 2]> = cluster.iter().map(|post| [post[0], post[2]]).collect();
    let polygon = convex_hull(&points);
    let min_y = cluster.iter().map(|post| post[1]).min()?;
    let max_y = cluster.iter().map(|post| post[1]).max()?;
    (polygon.len() >= 3).then_some(Area::Hull { polygon, min_y: min_y - 6, max_y: max_y + 12 })
}

#[cfg(test)]
mod gap_zones_rules {
    use super::*;

    #[test]
    fn zones_expire_and_stay_in_their_dimension() {
        let mut zones = Zones::default();
        zones.publish("a", [0, 0, 0], Zone::Shield { radius: SHIELD_RADIUS }, 100);
        assert!(zones.shielded("a", [20, 0, 0], 100));
        assert!(!zones.shielded("a", [21, 0, 0], 100));
        assert!(!zones.shielded("b", [0, 0, 0], 100));
        assert!(!zones.damped("a", [0, 0, 0], 100));
        assert!(zones.shielded("a", [0, 0, 0], 140));
        assert!(!zones.shielded("a", [0, 0, 0], 141));
        zones.publish("a", [0, 0, 0], Zone::Chiller { radius: 64 }, 200);
        assert!(zones.chilled("a", [64, 0, 0], 200));
        assert!(!zones.shielded("a", [0, 0, 0], 200));
        zones.remove("a", [0, 0, 0]);
        assert!(!zones.chilled("a", [0, 0, 0], 200));
    }

    #[test]
    fn electronic_only_wards_ignore_flesh() {
        let mut zones = Zones::default();
        let area = Area::Sphere { radius: 4 };
        zones.publish("a", [0, 0, 0], Zone::Ward { area, electronic_only: true }, 1);
        assert!(zones.warded("a", [1, 1, 1], true, 1));
        assert!(!zones.warded("a", [1, 1, 1], false, 1));
        assert_eq!(ward_target("sandstorm:scout_drone"), Some(true));
        assert_eq!(ward_target("minecraft:zombie"), Some(false));
        assert_eq!(ward_target("sandstorm:sandworm"), Some(false));
        assert_eq!(ward_target("minecraft:cow"), None);
        assert!(is_blockable_reason(SpawnReason::Natural));
        assert!(!is_blockable_reason(SpawnReason::Command));
    }

    fn room(half: i32) -> impl FnMut([i32; 3]) -> bool {
        move |at| at[0].abs() == half || at[2].abs() == half
    }

    #[test]
    fn flat_wards_need_a_closed_room() {
        let area = flood_flat([0, 5, 0], 12, false, room(4), |_| false).unwrap();
        assert!(area.contains([0, 5, 0], [3, 5, -3]));
        assert!(area.contains([0, 5, 0], [3, 13, 0]));
        assert!(!area.contains([0, 5, 0], [3, 14, 0]));
        assert!(!area.contains([0, 5, 0], [4, 5, 0]));
        assert_eq!(flood_flat([0, 5, 0], 12, false, |_| false, |_| false), None);
        assert_eq!(flood_flat([0, 5, 0], 12, true, room(4), |_| false), None);
        assert!(flood_flat([0, 5, 0], 12, true, room(4), |_| true).is_some());
    }

    #[test]
    fn domes_fill_only_sealed_volumes() {
        let shell = |at: [i32; 3]| at.iter().any(|axis| axis.abs() == 3);
        let area = flood_volume([0, 0, 0], 14, shell).unwrap();
        assert!(area.contains([0, 0, 0], [2, 2, 2]));
        assert!(!area.contains([0, 0, 0], [3, 0, 0]));
        assert_eq!(flood_volume([0, 0, 0], 14, |_| false), None);
    }

    #[test]
    fn three_linked_posts_make_a_hull() {
        let posts = [[0, 0, 0], [20, 0, 0], [0, 2, 20]];
        let area = ionic_hull(posts[0], &posts).unwrap();
        assert!(area.contains(posts[0], [5, 1, 5]));
        assert!(!area.contains(posts[0], [15, 1, 15]));
        assert!(!area.contains(posts[0], [5, 15, 5]));
        assert_eq!(ionic_hull(posts[0], &posts[..2]), None);
        assert_eq!(ionic_hull([0, 0, 0], &[[0, 0, 0], [40, 0, 0], [0, 0, 40]]), None);
    }
}
