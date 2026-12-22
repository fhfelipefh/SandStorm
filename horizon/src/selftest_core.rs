use crate::event_world::{self, OVERWORLD};
use mod_api::{
    BlockEntityRef, Compound, EntityRef, Identifier, ItemStack, LevelRef, ServerHost, SpawnReason, Tag,
};
use std::sync::{Mutex, OnceLock};

pub const BASE: [i32; 3] = [3000, 200, 3000];
const SPACING: i32 = 96;
const COLUMNS: i32 = 9;
const SETTLE_AFTER_JOIN: u32 = 100;
const LOAD_TIMEOUT: u32 = 1200;
const COOLDOWN: u32 = 60;

pub type Probe = Box<dyn FnMut(&mut dyn ServerHost) -> Result<(), String> + Send>;

pub enum Step {
    Run(String),
    Wait(u32),
    Check(Probe),
}

pub struct Scenario {
    pub name: String,
    pub at: [i32; 3],
    steps: Vec<Step>,
    next: usize,
    wait: u32,
    failures: Vec<String>,
}

impl Scenario {
    pub fn new(name: impl Into<String>, at: [i32; 3]) -> Self {
        Self { name: name.into(), at, steps: Vec::new(), next: 0, wait: 0, failures: Vec::new() }
    }

    pub fn run(&mut self, line: impl Into<String>) -> &mut Self {
        self.steps.push(Step::Run(line.into()));
        self
    }

    pub fn wait(&mut self, ticks: u32) -> &mut Self {
        self.steps.push(Step::Wait(ticks));
        self
    }

    pub fn check(
        &mut self,
        probe: impl FnMut(&mut dyn ServerHost) -> Result<(), String> + Send + 'static,
    ) -> &mut Self {
        self.steps.push(Step::Check(Box::new(probe)));
        self
    }

    pub fn merge_entity_routine(&mut self, tag: &'static str) -> &mut Self {
        self.check(move |host| {
            let level = level(host).ok_or_else(|| "overworld: present vs none".to_owned())?;
            let entity = level
                .entities_in(host, [2900.0, 0.0, 2900.0], [4100.0, 320.0, 4100.0])
                .unwrap_or_default()
                .into_iter()
                .find(|entity| entity.tags(host).is_some_and(|tags| tags.iter().any(|found| found == tag)))
                .ok_or_else(|| format!("{tag}: present vs none"))?;
            let mut memory = crate::entity_world::load(host, entity).unwrap_or_default();
            memory.set("routine", 3);
            memory.set("energy", 100);
            crate::entity_world::store(host, entity, memory);
            Ok(())
        })
    }

    pub fn pos(&self, dx: i32, dy: i32, dz: i32) -> [i32; 3] {
        [self.at[0] + dx, self.at[1] + dy, self.at[2] + dz]
    }

    pub fn set(&mut self, offset: [i32; 3], block: &str) -> &mut Self {
        let pos = self.pos(offset[0], offset[1], offset[2]);
        self.run(format!("setblock {} {block}", at(pos)))
    }

    pub fn load(&mut self, offset: [i32; 3], slot: usize, item: &str, count: u32) -> &mut Self {
        let pos = self.pos(offset[0], offset[1], offset[2]);
        self.run(format!("item replace block {} container.{slot} with {item} {count}", at(pos)))
    }

    pub fn merge(&mut self, offset: [i32; 3], data: &str) -> &mut Self {
        let pos = self.pos(offset[0], offset[1], offset[2]);
        self.run(format!("data merge block {} {data}", at(pos)))
    }

    pub fn expect_item(&mut self, offset: [i32; 3], slot: u32, want: &str, count: u32) -> &mut Self {
        let pos = self.pos(offset[0], offset[1], offset[2]);
        let want = want.to_owned();
        self.check(move |host| {
            let got = item(host, pos, slot);
            let wanted = if count == 0 { "empty".to_owned() } else { format!("{want} x{count}") };
            same(&format!("slot {slot}"), wanted, got)
        })
    }

    pub fn expect_int(&mut self, offset: [i32; 3], key: &str, want: i64) -> &mut Self {
        let pos = self.pos(offset[0], offset[1], offset[2]);
        let key = key.to_owned();
        self.check(move |host| same(&key, want.to_string(), int_text(host, pos, &key)))
    }

    pub fn expect_delta(&mut self, offset: [i32; 3], key: &str, ticks: u32, want: i64) -> &mut Self {
        let pos = self.pos(offset[0], offset[1], offset[2]);
        let start = std::sync::Arc::new(Mutex::new(None));
        let seen = start.clone();
        let first = key.to_owned();
        let second = key.to_owned();
        self.check(move |host| {
            if let Ok(mut slot) = start.lock() {
                *slot = int(host, pos, &first);
            }
            Ok(())
        });
        self.wait(ticks);
        self.check(move |host| {
            let before = seen.lock().ok().and_then(|slot| *slot);
            let got = match (before, int(host, pos, &second)) {
                (Some(before), Some(after)) => (after - before).to_string(),
                _ => "no value".to_owned(),
            };
            same(&format!("{second} change over {ticks} ticks"), want.to_string(), got)
        })
    }

    pub fn expect_block(&mut self, offset: [i32; 3], want: &str) -> &mut Self {
        let pos = self.pos(offset[0], offset[1], offset[2]);
        let want = want.to_owned();
        self.check(move |host| same(&format!("block at {}", at(pos)), want.clone(), block_name(host, pos)))
    }

    pub fn expect_prop(&mut self, offset: [i32; 3], key: &str, want: &str) -> &mut Self {
        let pos = self.pos(offset[0], offset[1], offset[2]);
        let (key, want) = (key.to_owned(), want.to_owned());
        self.check(move |host| {
            let got = level(host)
                .and_then(|level| level.block_property(host, pos, &key))
                .unwrap_or_else(|| "none".to_owned());
            same(&format!("property {key}"), want.clone(), got)
        })
    }

    pub fn command(&mut self, line: impl Into<String>) -> &mut Self {
        let line = line.into();
        self.check(move |host| {
            let result = host.commands().run_command_with_output(&line);
            if result.success {
                Ok(())
            } else {
                Err(format!("command `{line}`: success vs failure {}", result.feedback.join(" | ")))
            }
        })
    }
}

pub fn same(label: &str, want: String, got: String) -> Result<(), String> {
    if want == got { Ok(()) } else { Err(format!("{label}: {want} vs {got}")) }
}

pub fn at(pos: [i32; 3]) -> String {
    format!("{} {} {}", pos[0], pos[1], pos[2])
}

pub fn centre(pos: [i32; 3]) -> [f64; 3] {
    [f64::from(pos[0]) + 0.5, f64::from(pos[1]), f64::from(pos[2]) + 0.5]
}

pub fn level(host: &dyn ServerHost) -> Option<LevelRef> {
    host.level(OVERWORLD)
}

pub fn block_name(host: &dyn ServerHost, pos: [i32; 3]) -> String {
    level(host)
        .and_then(|level| level.block(host, pos))
        .map_or_else(|| "unloaded".to_owned(), |key| key.id(host))
}

pub fn block_entity(host: &dyn ServerHost, pos: [i32; 3]) -> Option<BlockEntityRef> {
    host.block_entity(level(host)?, pos)
}

pub fn data(host: &dyn ServerHost, pos: [i32; 3]) -> Option<Compound> {
    block_entity(host, pos)?.data(host)
}

pub fn number(tag: Option<&Tag>) -> Option<i64> {
    match tag {
        Some(Tag::Byte(value)) => Some(i64::from(*value)),
        Some(Tag::Short(value)) => Some(i64::from(*value)),
        Some(Tag::Int(value)) => Some(i64::from(*value)),
        Some(Tag::Long(value)) => Some(*value),
        _ => None,
    }
}

pub fn int(host: &dyn ServerHost, pos: [i32; 3], key: &str) -> Option<i64> {
    number(data(host, pos)?.get(&key.into()))
}

pub fn int_text(host: &dyn ServerHost, pos: [i32; 3], key: &str) -> String {
    let Some(data) = data(host, pos) else { return "no block entity".to_owned() };
    number(data.get(&key.into())).map_or_else(|| format!("no `{key}` key"), |value| value.to_string())
}

pub fn stack_text(host: &dyn ServerHost, stack: &Option<ItemStack>) -> String {
    stack
        .as_ref()
        .map_or_else(|| "empty".to_owned(), |stack| format!("{} x{}", stack.item().id(host), stack.count()))
}

pub fn item(host: &dyn ServerHost, pos: [i32; 3], slot: u32) -> String {
    let Some(entity) = block_entity(host, pos) else { return "no block entity".to_owned() };
    match entity.item_slot(host, slot) {
        Ok(stack) => stack_text(host, &stack),
        Err(error) => format!("{error:?}"),
    }
}

pub fn new_stack(host: &dyn ServerHost, id: &str) -> Option<ItemStack> {
    let key = host.item_key(&Identifier::parse(id).ok()?)?;
    ItemStack::new(key, 1)
}

pub fn tagged_exists(host: &mut dyn ServerHost, tag: &str) -> bool {
    host.commands().run_command_with_output(&format!("execute if entity @e[tag={tag}]")).success
}

pub fn entity_data(host: &mut dyn ServerHost, tag: &str, path: &str) -> Option<String> {
    let result = host
        .commands()
        .run_command_with_output(&format!("data get entity @e[tag={tag},limit=1] {path}"));
    if !result.success {
        return None;
    }
    let line = result.feedback.join(" ");
    line.rsplit_once(": ").map(|(_, value)| value.to_owned())
}

pub fn health(host: &mut dyn ServerHost, tag: &str) -> Option<f64> {
    entity_data(host, tag, "Health")?.trim_end_matches('f').parse().ok()
}

pub fn spawn_natural(host: &mut dyn ServerHost, kind: &str, pos: [f64; 3]) -> Option<EntityRef> {
    level(host)?.spawn_mob(host, kind, pos, SpawnReason::Natural)
}

fn log(host: &mut dyn ServerHost, line: &str) {
    let line: Vec<char> = line.replace(['\n', '\r', '§', '@'], " ").chars().take(1400).collect();
    for (index, part) in line.chunks(220).enumerate() {
        let text: String = part.iter().collect();
        let prefix = if index == 0 { "" } else { "SELFTEST ... " };
        host.commands().run_command(&format!("say {prefix}{text}"));
    }
}

struct Suite {
    waited: u32,
    batches: Vec<Vec<Scenario>>,
    batch: usize,
    loading: Option<u32>,
    passed: u32,
    failed: u32,
    done: bool,
    cooldown: u32,
}

static SUITE: Mutex<Option<Suite>> = Mutex::new(None);
pub fn enabled() -> bool {
    static ENABLED: OnceLock<bool> = OnceLock::new();
    *ENABLED.get_or_init(|| std::env::var("SANDSTORM_SELFTEST").is_ok_and(|value| value == "1"))
}

pub fn reset() {
    if let Ok(mut guard) = SUITE.lock() {
        *guard = None;
    }
}

pub fn placed(index: usize, name: impl Into<String>) -> Scenario {
    let index = index as i32;
    let origin = [BASE[0] + (index % COLUMNS) * SPACING, BASE[1], BASE[2] + (index / COLUMNS) * SPACING];
    Scenario::new(name, origin)
}

pub fn tick(host: &mut dyn ServerHost) {
    if !enabled() || !event_world::is_sandstorm_world(host) {
        return;
    }
    let Ok(mut guard) = SUITE.try_lock() else { return };
    if guard.is_none() {
        if event_world::players(host).is_empty() {
            return;
        }
        *guard = Some(Suite {
            waited: 0,
            batches: Vec::new(),
            batch: 0,
            loading: None,
            passed: 0,
            failed: 0,
            done: false,
            cooldown: 0,
        });
    }
    let Some(suite) = guard.as_mut() else { return };
    if suite.done {
        return;
    }
    if suite.waited < SETTLE_AFTER_JOIN {
        suite.waited += 1;
        if suite.waited == SETTLE_AFTER_JOIN {
            suite.batches = batches();
            let total: usize = suite.batches.iter().map(Vec::len).sum();
            log(host, &format!("SELFTEST START scenarios={total}"));
        }
        return;
    }
    if suite.cooldown > 0 {
        suite.cooldown -= 1;
        return;
    }
    advance(host, suite);
}

fn batches() -> Vec<Vec<Scenario>> {
    let mut all = Vec::new();
    all.extend(crate::selftest_machines::batches());
    all.extend(crate::selftest_world::batches());
    all.extend(crate::selftest_content::batches());
    all
}

fn advance(host: &mut dyn ServerHost, suite: &mut Suite) {
    if suite.batch >= suite.batches.len() {
        suite.done = true;
        log(host, &format!("SELFTEST DONE passed={} failed={}", suite.passed, suite.failed));
        return;
    }
    let batch = &mut suite.batches[suite.batch];
    match suite.loading {
        None => {
            prepare(host, batch);
            suite.loading = Some(0);
        }
        Some(ticks) if ticks < LOAD_TIMEOUT && !batch.iter().all(|s| block_name(host, s.at) != "unloaded") => {
            suite.loading = Some(ticks + 1);
        }
        Some(ticks) if ticks != u32::MAX => {
            for scenario in batch.iter() {
                build_floor(host, scenario.at);
            }
            suite.loading = Some(u32::MAX);
        }
        Some(_) => {
            for scenario in batch.iter_mut() {
                if scenario.next <= scenario.steps.len() {
                    step(host, scenario, &mut suite.passed, &mut suite.failed);
                }
            }
            if batch.iter().all(|s| s.next > s.steps.len()) {
                for scenario in batch.iter() {
                    cleanup(host, scenario.at);
                }
                suite.batch += 1;
                suite.cooldown = COOLDOWN;
                suite.loading = None;
            }
        }
    }
}

fn area(at: [i32; 3], low: i32, high: i32) -> String {
    format!("{} {} {} {} {} {}", at[0] - 8, at[1] + low, at[2] - 8, at[0] + 12, at[1] + high, at[2] + 8)
}

fn prepare(host: &mut dyn ServerHost, batch: &[Scenario]) {
    for line in ["sandstorm weather stop", "weather clear", "time set day"] {
        host.commands().run_command(line);
    }
    host.commands().run_command("kill @e[type=!minecraft:player,x=2900,y=-64,z=2900,dx=1100,dy=500,dz=3000]");
    for scenario in batch {
        let [x, _, z] = scenario.at;
        host.commands().run_command(&format!("forceload add {} {} {} {}", x - 8, z - 8, x + 12, z + 8));
    }
}

fn build_floor(host: &mut dyn ServerHost, at: [i32; 3]) {
    host.commands().run_command(&format!("fill {} minecraft:air", area(at, 0, 12)));
    host.commands().run_command(&format!("fill {} minecraft:smooth_stone", area(at, -1, -1)));
    let [x, y, z] = at;
    host.commands().run_command(&format!("kill @e[type=!minecraft:player,x={x},y={y},z={z},distance=..40]"));
}

fn cleanup(host: &mut dyn ServerHost, origin: [i32; 3]) {
    for line in [
        format!("fill {} minecraft:air", area(origin, 0, 12)),
        format!("kill @e[type=!minecraft:player,x={},y={},z={},distance=..40]", origin[0], origin[1], origin[2]),
        format!("fill {} minecraft:air", area(origin, -1, -1)),
        format!("forceload remove {} {} {} {}", origin[0] - 8, origin[2] - 8, origin[0] + 12, origin[2] + 8),
    ] {
        host.commands().run_command(&line);
    }
}

fn step(host: &mut dyn ServerHost, scenario: &mut Scenario, passed: &mut u32, failed: &mut u32) {
    if scenario.wait > 0 {
        scenario.wait -= 1;
        if scenario.wait > 0 {
            return;
        }
    }
    while scenario.next < scenario.steps.len() {
        let index = scenario.next;
        scenario.next += 1;
        match &mut scenario.steps[index] {
            Step::Run(line) => {
                let result = host.commands().run_command_with_output(line);
                if !result.success {
                    let text = format!("setup `{line}`: success vs failure {}", result.feedback.join(" | "));
                    scenario.failures.push(text);
                }
            }
            Step::Wait(ticks) => {
                scenario.wait = *ticks;
                return;
            }
            Step::Check(probe) => {
                if let Err(failure) = probe(host) {
                    scenario.failures.push(failure);
                }
            }
        }
    }
    scenario.next = scenario.steps.len() + 1;
    if scenario.failures.is_empty() {
        *passed += 1;
        log(host, &format!("SELFTEST PASS {}", scenario.name));
    } else {
        *failed += 1;
        log(host, &format!("SELFTEST FAIL {}: {}", scenario.name, scenario.failures.join("; ")));
    }
}
