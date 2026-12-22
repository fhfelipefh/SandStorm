use crate::event_world::{OVERWORLD, block_id, block_pos, offset, set_block};
use crate::gap_builders::{self as builders, FACILITIES};
use crate::sys_megastructure::{BLUEPRINTS, CONSTRUCTOR};
use crate::sys_quest::{self, QUESTS, Quest};
use mod_api::{
    Command, CommandArgumentValue, CommandInvocation, CommandSource, LevelRef, PlayerRef, ServerHost, SpawnReason,
    Text,
};
use std::collections::{BTreeMap, HashMap};
use std::sync::{Mutex, MutexGuard, PoisonError};

const LEVEL: u8 = 2;
const AUTO_INTERVAL: i64 = 5;
const WALL_HEIGHT: i32 = 10;
const TOWER_HEIGHT: i32 = 15;
const CASTLE_HALF: i32 = 12;
const ALLOY: &str = "sandstorm:morphing_alloy_block";
const WINDOW: &str = "sandstorm:morphing_alloy_window";

const MEGA_SHORTCUTS: [(&str, usize); 4] = [("dome", 0), ("citadel", 1), ("silo", 2), ("pyramid", 3)];
const ALIASES: [(&str, usize); 8] = [
    ("biosphere_dome", 0),
    ("dome", 0),
    ("planetary_citadel", 1),
    ("citadel", 1),
    ("orbital_launch_silo", 2),
    ("silo", 2),
    ("desert_tech_pyramid", 3),
    ("pyramid", 3),
];
const VAULTS: [&str; 3] = ["armored_vault", "vault", "cofre"];
const BUILD_PREFIXES: [&str; 4] =
    ["sandstorm build", "sandstorm build structure", "sandstorm_build", "sandstorm_build_structure"];
const INSTANT: [&str; 4] =
    ["sandstorm instant_build", "sandstorm finish_build", "sandstorm_finish", "sandstorm_instant"];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Target {
    Facility(builders::Facility),
    Blueprint(usize),
    Vault,
}

pub fn build_target(name: &str) -> Option<Target> {
    if let Some((facility, ..)) = FACILITIES.iter().find(|(_, names, _)| names.contains(&name)) {
        return Some(Target::Facility(*facility));
    }
    if VAULTS.contains(&name) {
        return Some(Target::Vault);
    }
    ALIASES.iter().find(|(alias, _)| *alias == name).map(|(_, index)| Target::Blueprint(*index))
}

pub fn requested(literals: &[&str]) -> Option<Target> {
    match literals {
        [root] => {
            let name = root.strip_prefix("sandstorm_build_")?;
            FACILITIES
                .iter()
                .find(|(_, _, short)| *short == name)
                .map(|(facility, ..)| Target::Facility(*facility))
                .or_else(|| {
                    MEGA_SHORTCUTS.iter().find(|(short, _)| *short == name).map(|(_, at)| Target::Blueprint(*at))
                })
        }
        [root @ .., name] => BUILD_PREFIXES.contains(&root.join(" ").as_str()).then(|| build_target(name))?,
        [] => None,
    }
}

fn build_usages() -> Vec<String> {
    let names = FACILITIES
        .iter()
        .flat_map(|(_, names, _)| names.iter().copied())
        .chain(ALIASES.iter().map(|(alias, _)| *alias))
        .chain(VAULTS);
    let mut usages: Vec<String> = names
        .flat_map(|name| BUILD_PREFIXES.iter().map(move |prefix| format!("{prefix} {name}")))
        .collect();
    let shorts = FACILITIES.iter().map(|(_, _, short)| *short).chain(MEGA_SHORTCUTS.iter().map(|(short, _)| *short));
    usages.extend(shorts.map(|short| format!("sandstorm_build_{short}")));
    usages
}

pub fn commands() -> Vec<Command> {
    let mut usages: Vec<String> = Vec::new();
    for usage in build_usages() {
        usages.push(format!("{usage} <pos:block_pos>"));
        usages.push(usage);
    }
    for root in ["sandstorm terraformer", "sandstorm_terraformer"] {
        for tier in 1..=3 {
            usages.push(format!("{root} tier{tier}"));
            usages.push(format!("{root} tier{tier} lightning"));
        }
        usages.push(format!("{root} lightning <enabled:word>"));
        usages.push(format!("{root} thunder <enabled:word>"));
    }
    usages.extend(INSTANT.map(str::to_owned));
    let fixed = [
        "sandstorm morphing",
        "sandstorm morphing castle",
        "sandstorm clear_area [radius:integer]",
        "sandstorm_clear [radius:integer]",
        "sandstorm debug setup <facility:word>",
        "sandstorm_debug setup <facility:word>",
        "sandstorm debug structure <facility:word>",
        "sandstorm_debug structure <facility:word>",
        "sandstorm debug swarm status",
        "sandstorm_debug swarm status",
        "sandstorm debug swarm reset",
        "sandstorm_debug swarm reset",
        "sandstorm debug swarm order <order:integer>",
        "sandstorm_debug swarm order <order:integer>",
        "sandstorm debug list",
        "sandstorm_debug list",
        "sandstorm debug phase <phase:word>",
        "sandstorm_debug phase <phase:word>",
        "sandstorm debug robot <kind:word>",
        "sandstorm_debug robot <kind:word>",
        "sandstorm_debug spawn <kind:word>",
        "sandstorm_debug suit refill",
        "sandstorm_debug suit drain",
        "sandstorm_debug weather start [intensity:number]",
        "sandstorm_debug weather stop",
        "sandstorm_debug seismic",
        "sandstorm debug golem [tier:word]",
        "sandstorm_debug golem [tier:word]",
        "sandstorm_golem [tier:word]",
        "sandstorm debug megazord_collection",
        "sandstorm_debug megazord_collection",
        "sandstorm_megazord_collection",
        "sandstorm auto start [mode:word]",
        "sandstorm auto stop",
        "sandstorm auto status",
    ];
    usages.extend(fixed.map(str::to_owned));
    usages.iter().map(|usage| Command::op(usage, LEVEL)).collect()
}

fn word<'a>(command: &'a CommandInvocation, name: &str) -> Option<&'a str> {
    match command.argument(name) {
        Some(CommandArgumentValue::String(value)) => Some(value),
        _ => None,
    }
}

fn say(host: &mut dyn ServerHost, text: String) {
    let _ = host.commands().feedback_broadcast(Text::literal(text));
}

fn fail(host: &mut dyn ServerHost, text: &str) {
    let _ = host.commands().failure(Text::literal(text));
}

fn level_of(host: &dyn ServerHost, command: &CommandInvocation) -> Option<LevelRef> {
    command.player().and_then(|player| player.level(host)).or_else(|| host.level(OVERWORLD))
}

fn player_of(source: &CommandSource, command: &CommandInvocation) -> Option<PlayerRef> {
    command.player().or(match source {
        CommandSource::Player { player, .. } => Some(*player),
        _ => None,
    })
}

fn build(host: &mut dyn ServerHost, command: &CommandInvocation, target: Target) {
    let Some(level) = level_of(host, command) else { return };
    let origin = match command.argument("pos") {
        Some(CommandArgumentValue::BlockPos(pos)) => *pos,
        _ => block_pos(command.position),
    };
    let placed = match target {
        Target::Facility(facility) => builders::build(host, level, origin, facility),
        Target::Vault => {
            let mut plan = crate::gap2_facilities::Plan::default();
            crate::gap2_facilities::vault(&mut plan);
            crate::gap2_facilities::build(host, level, origin, command.player(), &plan)
        }
        Target::Blueprint(index) => {
            set_block(host, level, origin, CONSTRUCTOR);
            match crate::sys_megastructure::finish(host, level, origin, Some(index % BLUEPRINTS.len())) {
                Some((_, placed)) => placed,
                None => {
                    fail(host, "§c[SandStorm] Falha ao criar o construtor.");
                    return;
                }
            }
        }
    };
    let [x, y, z] = origin;
    say(host, format!("§a[SandStorm]§r Estrutura construída em [{x}, {y}, {z}]! ({placed} blocos)"));
}

fn instant(host: &mut dyn ServerHost, command: &CommandInvocation) {
    let Some(level) = level_of(host, command) else { return };
    let here = block_pos(command.position);
    let low = offset(here, -16, -8, -16);
    let high = offset(here, 16, 8, 16);
    let nearest = level
        .block_entities(host, low, high)
        .unwrap_or_default()
        .into_iter()
        .map(|entity| entity.pos)
        .filter(|pos| block_id(host, level, *pos).as_deref() == Some(CONSTRUCTOR))
        .min_by_key(|pos| crate::gap_zones::distance_sq(*pos, here));
    let Some(pos) = nearest else {
        fail(host, "§c[SandStorm]§r Nenhum construtor a até 16 blocos.");
        return;
    };
    if let Some((blueprint, placed)) = crate::sys_megastructure::finish(host, level, pos, None) {
        say(host, format!("§a[SandStorm]§r '{}' finalizado! ({placed} blocos)", blueprint.id()));
    }
}

fn terraformer_tier(host: &mut dyn ServerHost, command: &CommandInvocation, tier: i32, lightning: bool) {
    let Some(level) = level_of(host, command) else { return };
    let origin = block_pos(command.position);
    let receiver = "sandstorm:wireless_solar_receiver_tier2";
    set_block(host, level, offset(origin, 1, 0, 0), receiver);
    set_block(host, level, offset(origin, -1, 0, 0), receiver);
    set_block(host, level, origin, crate::gap_terraformer::BLOCK);
    if !crate::gap_terraformer::setup(host, level, origin, tier, lightning) {
        fail(host, "§c[Terraformer] Falha ao configurar a máquina.");
        return;
    }
    let radius = crate::gap_terraformer::tier(tier).radius;
    say(host, format!("§a[Terraformer] Máquina Tier {tier} configurada!"));
    say(host, format!("§bRaio: {radius}m | Recursos e energia a 100%!"));
    let storm = if lightning { "§eTempestade Elétrica (Raios ATIVADOS)!" } else { "§7Chuva mineral suave iniciada." };
    say(host, storm.to_owned());
}

fn terraformer_lightning(host: &mut dyn ServerHost, command: &CommandInvocation) {
    let enabled = match word(command, "enabled") {
        Some("true") => true,
        Some("false") => false,
        _ => {
            fail(host, "Use true ou false.");
            return;
        }
    };
    let Some(level) = level_of(host, command) else { return };
    let origin = block_pos(command.position);
    let found = (-5..=5)
        .flat_map(|x| (-3..=3).flat_map(move |y| (-5..=5).map(move |z| offset(origin, x, y, z))))
        .find(|pos| block_id(host, level, *pos).as_deref() == Some(crate::gap_terraformer::BLOCK));
    match found {
        Some(pos) if crate::gap_terraformer::set_lightning(host, level, pos, enabled) => {
            let state = if enabled { "§b[Terraformer] Raios HABILITADOS!" } else { "§e[Terraformer] Raios DESABILITADOS!" };
            say(host, state.to_owned());
        }
        _ => fail(host, "§cNenhum Terraformador Atmosférico próximo!"),
    }
}

fn castle_floor_and_walls(plan: &mut HashMap<[i32; 3], &'static str>) {
    let half = CASTLE_HALF;
    for x in -half..=half {
        for z in -half..=half {
            plan.insert([x, 0, z], ALLOY);
        }
    }
    let window = |y: i32, along: i32| (y == 4 || y == 5) && along.abs() % 4 == 0 && along.abs() < half - 2;
    for y in 1..WALL_HEIGHT {
        for x in -half..=half {
            let block = if window(y, x) { WINDOW } else { ALLOY };
            plan.insert([x, y, -half], block);
            plan.insert([x, y, half], block);
        }
        for z in -half + 1..half {
            let block = if window(y, z) { WINDOW } else { ALLOY };
            plan.insert([-half, y, z], block);
            plan.insert([half, y, z], block);
        }
    }
    for along in (-half..=half).step_by(3) {
        for at in [[along, -half], [along, half], [-half, along], [half, along]] {
            plan.insert([at[0], WALL_HEIGHT, at[1]], ALLOY);
        }
    }
}

fn castle_towers(plan: &mut HashMap<[i32; 3], &'static str>) {
    let half = CASTLE_HALF;
    for [dx, dz] in [[-half, -half], [half, -half], [-half, half], [half, half]] {
        for y in 1..TOWER_HEIGHT {
            for x in -3i32..=3 {
                for z in -3i32..=3 {
                    let wall = x.abs() == 3 || z.abs() == 3;
                    let battlement = y == TOWER_HEIGHT - 1 && (x.abs() + z.abs()) % 2 == 0;
                    if wall || battlement {
                        let window = (y == 6 || y == 10) && ((x.abs() == 3 && z == 0) || (z.abs() == 3 && x == 0));
                        plan.insert([dx + x, y, dz + z], if window { WINDOW } else { ALLOY });
                    }
                }
            }
        }
    }
}

pub fn castle() -> HashMap<[i32; 3], &'static str> {
    let half = CASTLE_HALF;
    let mut plan = HashMap::new();
    castle_floor_and_walls(&mut plan);
    castle_towers(&mut plan);
    for y in 1..5 {
        for x in -2..=2 {
            plan.remove(&[x, y, -half]);
        }
    }
    for x in [-1, 1] {
        plan.insert([x, 1, -half], "sandstorm:morphing_alloy_door[half=lower,facing=south]");
        plan.insert([x, 2, -half], "sandstorm:morphing_alloy_door[half=upper,facing=south]");
    }
    for y in 5..=WALL_HEIGHT + 2 {
        for x in [-3, -2, 2, 3] {
            plan.insert([x, y, -half], ALLOY);
        }
    }
    for x in -2..=2 {
        plan.insert([x, 5, -half], ALLOY);
    }
    let room = 5i32;
    for y in 1..7 {
        for x in -room..=room {
            for z in -room..=room {
                if x.abs() == room || z.abs() == room || y == 6 {
                    let window = z == room && (y == 3 || y == 4) && x.abs() <= 2;
                    plan.insert([x, y, z], if window { WINDOW } else { ALLOY });
                }
            }
        }
    }
    for step in 0..3 {
        let size = room - step - 1;
        for x in -size..=size {
            plan.insert([x, step + 1, size + 1], ALLOY);
        }
    }
    plan
}

fn morphing_castle(host: &mut dyn ServerHost, command: &CommandInvocation) {
    let Some(level) = level_of(host, command) else { return };
    let origin = block_pos(command.position);
    let core = offset(origin, 0, WALL_HEIGHT + 1, 0);
    let mut blocks: Vec<_> = castle().into_iter().collect();
    blocks.sort_by_key(|(at, _)| (at[1], at[0], at[2]));
    for (at, block) in &blocks {
        set_block(host, level, offset(origin, at[0], at[1], at[2]), block);
    }
    set_block(host, level, core, crate::sys_morphing::CORE);
    set_block(host, level, offset(core, 0, 1, 0), "minecraft:lever[face=floor,facing=north]");
    let saved = crate::sys_morphing::arm(host, level, core);
    let [x, y, z] = core;
    say(host, format!("§6[SandStorm]§r §bCastelo Morfogenético §fconstruído! §7({} blocos)", blocks.len()));
    say(host, format!("§aNúcleo da Matriz em §f{x} {y} {z}§a, {saved} blocos gravados."));
    say(host, "§7Use um §fSinal de Redstone §7para liquefazer e remontar.".to_owned());
}

fn kit(host: &mut dyn ServerHost, player: PlayerRef, phase: &str) -> bool {
    let items = crate::gap_debug_kits::phase_items(phase);
    if items.is_empty() {
        return false;
    }
    if phase == "all" || phase == "1" {
        crate::event_suit::set_charge(host, player, 50_000, 37.0);
        let entity = player.entity();
        let air = entity.max_air_supply(host).unwrap_or(300);
        entity.set_air_supply(host, air);
        if let Some(living) = host.living(entity)
            && let Some(max) = living.max_health(host)
        {
            living.set_health(host, max);
        }
    }
    let uuid = player.uuid();
    for (item, count) in items {
        if let Some(stack) = crate::sys_util::stack_of(host, item, count) {
            crate::sys_util::give(host, uuid, stack);
        }
    }
    true
}

fn phase(host: &mut dyn ServerHost, source: &CommandSource, command: &CommandInvocation) {
    let Some(player) = player_of(source, command) else {
        fail(host, "§c[SandStorm] Este comando deve ser executado por um jogador.");
        return;
    };
    let phase = word(command, "phase").unwrap_or_default().to_ascii_lowercase();
    if kit(host, player, &phase) {
        say(host, format!("§6[SandStorm]§r Kit da §bFase {phase}§r entregue!"));
    } else {
        fail(host, "§c[SandStorm] Fase desconhecida.");
    }
}

fn spawn_at(host: &mut dyn ServerHost, level: LevelRef, id: &str, at: [f64; 3], modules: &[&str]) -> bool {
    let Some(entity) = level.spawn_mob(host, id, at, SpawnReason::Command) else { return false };
    if let Some(mut memory) = crate::entity_world::load(host, entity) {
        for module in modules {
            memory.set_flag(module, true);
        }
        if id == "sandstorm:megazord" {
            memory.set("energy", crate::entity_rules::megazord_capacity(modules.contains(&"overdrive")));
        }
        crate::entity_world::store(host, entity, memory);
    }
    true
}

pub fn spawn_variant(kind: &str) -> (String, &'static [&'static str]) {
    let (base, modules): (&str, &'static [&'static str]) = match kind {
        "megazord_flight" => ("megazord", &["flight"]),
        "megazord_sub" => ("megazord", &["submersible"]),
        "megazord_apex" => ("megazord", &["flight", "submersible", "overdrive"]),
        "scrap_sentinel_dormant" => ("scrap_sentinel", &[]),
        "aquifer_beetle_hibernating" => ("aquifer_beetle", &[]),
        other => (other, &[]),
    };
    (format!("sandstorm:{base}"), modules)
}

fn robot(host: &mut dyn ServerHost, command: &CommandInvocation) {
    let (Some(level), Some(kind)) = (level_of(host, command), word(command, "kind")) else { return };
    let (id, modules) = spawn_variant(&kind.to_ascii_lowercase());
    if spawn_at(host, level, &id, command.position, modules) {
        say(host, format!("§a[SandStorm] {id} instanciado com sucesso!"));
    } else {
        fail(host, "§c[SandStorm] Entidade desconhecida.");
    }
}

fn golem(host: &mut dyn ServerHost, source: &CommandSource, command: &CommandInvocation) {
    let tier = word(command, "tier").unwrap_or("iron").to_ascii_lowercase();
    if tier == "kit" {
        let Some(player) = player_of(source, command) else {
            fail(host, "§c[SandStorm] O comando kit exige um jogador.");
            return;
        };
        let uuid = player.uuid();
        for (item, count) in [
            ("sandstorm:cybernetic_golem_head", 5),
            ("minecraft:iron_block", 4),
            ("minecraft:raw_copper_block", 4),
            ("minecraft:gold_block", 4),
            ("minecraft:netherite_block", 4),
            ("minecraft:heavy_core", 4),
        ] {
            if let Some(stack) = crate::sys_util::stack_of(host, item, count) {
                crate::sys_util::give(host, uuid, stack);
            }
        }
        say(host, "§6[SandStorm]§r Kit de autômatos entregue!".to_owned());
        return;
    }
    let Some(level) = level_of(host, command) else { return };
    if spawn_at(host, level, "sandstorm:cybernetic_golem", command.position, &[]) {
        say(host, "§6[SandStorm]§r Golem Cibernético instanciado (sem variantes de metal).".to_owned());
    }
}

fn megazords(host: &mut dyn ServerHost, source: &CommandSource, command: &CommandInvocation) {
    let Some(player) = player_of(source, command) else {
        fail(host, "A coleção de Megazords exige um jogador no mundo.");
        return;
    };
    let Some(level) = level_of(host, command) else { return };
    kit(host, player, "32");
    let [x, y, z] = command.position;
    for (shift, kind) in [(-5.0, "megazord"), (-1.7, "megazord_flight"), (1.7, "megazord_sub"), (5.0, "megazord_apex")] {
        let (id, modules) = spawn_variant(kind);
        spawn_at(host, level, &id, [x + shift, y, z], modules);
    }
    say(host, "§a[SandStorm] Coleção de Megazords gerada: Standard, Aero, Abissal e Apex.".to_owned());
}

fn setup(host: &mut dyn ServerHost, source: &CommandSource, command: &CommandInvocation) {
    let name = word(command, "facility").unwrap_or_default().to_ascii_lowercase();
    let Some(level) = level_of(host, command) else { return };
    let origin = block_pos(command.position);
    if matches!(name.as_str(), "colossal_castle" | "castle" | "castelo") {
        let mut rewritten = command.clone();
        rewritten.literals = ["sandstorm", "build", "colossal_castle"].map(str::to_owned).to_vec();
        if !crate::struct_commands::run(host, &rewritten) {
            fail(host, "§c[SandStorm] Falha ao gerar o castelo.");
        }
        return;
    }
    let Some((plan, message)) = crate::gap2_facilities::facility(&name) else {
        let options = crate::gap2_facilities::FACILITIES.join(", ");
        fail(host, &format!("§c[SandStorm] Instalação desconhecida. Opções: {options}"));
        return;
    };
    crate::gap2_facilities::build(host, level, origin, player_of(source, command), &plan);
    say(host, format!("§a[SandStorm] {message}"));
}

fn swarm(host: &mut dyn ServerHost, command: &CommandInvocation, action: &str) {
    match action {
        "status" => {
            let order = crate::gap2_cyborg::order();
            let name = crate::gap2_cyborg::order_name(order);
            say(host, format!("§6[SandStorm Swarm]§r Ordem Ativa: §b{order} ({name})§r | Mutex Ativo: §eOperacional"));
        }
        "reset" => {
            crate::ent2_workers::release_all();
            say(host, "§a[SandStorm Swarm] Todas as travas de Voxel Mutex e reservas espaciais foram liberadas!".to_owned());
        }
        _ => {
            let order = match command.argument("order") {
                Some(CommandArgumentValue::Integer(value)) => i64::from(*value),
                _ => -1,
            };
            if !(0..=4).contains(&order) {
                fail(host, "§c[SandStorm Swarm] Use uma ordem de 0 a 4.");
                return;
            }
            let order = order as i32;
            crate::gap2_cyborg::set_order(order);
            let name = crate::gap2_cyborg::order_name(order);
            say(host, format!("§6[SandStorm Swarm]§r Nova diretriz tática global transmitida: §b{order} ({name})§r!"));
        }
    }
}

fn list(host: &mut dyn ServerHost) {
    for line in [
        "§6=== SandStorm Debug Suite ===",
        "§b/sandstorm debug phase <1..33|all>",
        "§b/sandstorm debug spawn|robot <entidade>",
        "§b/sandstorm debug setup|structure <instalação>",
        "§b/sandstorm debug swarm status|reset|order <0..4>",
        "§b/sandstorm debug suit refill|drain",
        "§b/sandstorm debug weather start|stop",
        "§b/sandstorm debug seismic",
        "§b/sandstorm debug megazord_collection",
        "§b/sandstorm_golem [kit]",
    ] {
        say(host, line.to_owned());
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    Fast,
    Strict,
}

static AUTO: Mutex<BTreeMap<u128, Mode>> = Mutex::new(BTreeMap::new());

fn auto() -> MutexGuard<'static, BTreeMap<u128, Mode>> {
    AUTO.lock().unwrap_or_else(PoisonError::into_inner)
}

pub fn reset() {
    auto().clear();
}

fn tell(host: &mut dyn ServerHost, player: u128, line: String) {
    crate::sys_util::tell(host, player, Text::literal(line));
}

pub fn next_quest(progress: &sys_quest::Progress) -> Option<&'static Quest> {
    QUESTS.iter().find(|quest| !progress.claimed.contains(quest.id) && quest.prerequisites_met(progress))
}

fn advance(host: &mut dyn ServerHost, player: u128, mode: Mode) -> bool {
    let Some(progress) = sys_quest::progress_of(host, player) else { return false };
    let Some(quest) = next_quest(&progress) else {
        let done = progress.claimed.len() >= QUESTS.len();
        let line = if done { "[AUTO] progressão concluída." } else { "[AUTO] bloqueado: nenhuma quest elegível." };
        tell(host, player, line.to_owned());
        return false;
    };
    match quest.condition {
        Some(condition) => {
            let tags = host.player(player).and_then(|found| found.entity().tags(host)).unwrap_or_default();
            if mode == Mode::Strict && !quest.satisfied(&progress, &tags, &[]) {
                return true;
            }
            sys_quest::complete_condition(host, player, condition);
        }
        None => sys_quest::force_ready(host, player, quest.id),
    }
    if sys_quest::claim(host, player, quest.id) {
        tell(host, player, format!("[AUTO] concluída: {}", quest.id));
    }
    true
}

pub fn tick(host: &mut dyn ServerHost) {
    let active: Vec<(u128, Mode)> = auto().iter().map(|(player, mode)| (*player, *mode)).collect();
    if active.is_empty() {
        return;
    }
    let now = host.level(OVERWORLD).and_then(|level| level.game_time(host)).unwrap_or(0);
    if now % AUTO_INTERVAL != 0 {
        return;
    }
    for (player, mode) in active {
        if host.player(player).is_none() || !advance(host, player, mode) {
            auto().remove(&player);
        }
    }
}

fn auto_command(host: &mut dyn ServerHost, source: &CommandSource, command: &CommandInvocation, action: &str) {
    let Some(player) = player_of(source, command) else {
        fail(host, "[AUTO] este comando só pode ser usado por um jogador.");
        return;
    };
    let uuid = player.uuid();
    match action {
        "start" => {
            let strict = word(command, "mode").is_some_and(|mode| mode.eq_ignore_ascii_case("strict"));
            let mode = if strict { Mode::Strict } else { Mode::Fast };
            let fresh = !auto().contains_key(&uuid);
            if fresh {
                auto().insert(uuid, mode);
                let name = if strict { "strict" } else { "fast" };
                tell(host, uuid, format!("[AUTO] iniciado no modo {name}"));
            } else {
                fail(host, "[AUTO] já está ativo.");
            }
        }
        "stop" => {
            if auto().remove(&uuid).is_some() {
                tell(host, uuid, "[AUTO] interrompido.".to_owned());
            } else {
                fail(host, "[AUTO] não está ativo.");
            }
        }
        _ => {
            let mode = auto().get(&uuid).copied();
            let progress = sys_quest::progress_of(host, uuid).unwrap_or_default();
            let quest = mode.and_then(|_| next_quest(&progress)).map_or("-", |quest| quest.id);
            let name = match mode {
                Some(Mode::Fast) => "ativo | modo: fast",
                Some(Mode::Strict) => "ativo | modo: strict",
                None => "inativo",
            };
            say(host, format!("[AUTO] {name} | {}/{} | quest: {quest}", progress.claimed.len(), QUESTS.len()));
        }
    }
}

fn alias(host: &mut dyn ServerHost, source: &CommandSource, command: &CommandInvocation, literals: &[&str]) -> bool {
    let mut rewritten = command.clone();
    rewritten.literals = literals.iter().map(|literal| (*literal).to_owned()).collect();
    crate::command_sandstorm::run(host, source, &rewritten)
}

pub fn run(host: &mut dyn ServerHost, source: &CommandSource, command: &CommandInvocation) -> bool {
    let words: Vec<&str> = command.literals.iter().map(String::as_str).collect();
    let debug: &[&str] = match words.as_slice() {
        ["sandstorm", "debug", rest @ ..] | ["sandstorm_debug", rest @ ..] => rest,
        _ => &[],
    };
    match debug {
        ["list"] => list(host),
        ["phase"] => phase(host, source, command),
        ["setup" | "structure"] => setup(host, source, command),
        ["swarm", action] => swarm(host, command, action),
        ["robot"] | ["spawn"] => robot(host, command),
        ["golem"] => golem(host, source, command),
        ["megazord_collection"] => megazords(host, source, command),
        ["suit", action] => return alias(host, source, command, &["sandstorm", "debug", "suit", action]),
        ["weather", action] => return alias(host, source, command, &["sandstorm", "debug", "weather", action]),
        ["seismic"] => return alias(host, source, command, &["sandstorm", "debug", "seismic"]),
        _ => match words.as_slice() {
            ["sandstorm_golem"] => golem(host, source, command),
            ["sandstorm_megazord_collection"] => megazords(host, source, command),
            ["sandstorm", "terraformer", rest @ ..] | ["sandstorm_terraformer", rest @ ..] => {
                match rest {
                    ["lightning" | "thunder"] => terraformer_lightning(host, command),
                    [tier, extra @ ..] => {
                        let Some(tier) = tier.strip_prefix("tier").and_then(|tier| tier.parse().ok()) else {
                            return false;
                        };
                        terraformer_tier(host, command, tier, extra == ["lightning"]);
                    }
                    [] => return false,
                }
            }
            ["sandstorm", "morphing"] | ["sandstorm", "morphing", "castle"] => morphing_castle(host, command),
            ["sandstorm", "clear_area"] | ["sandstorm_clear"] => {
                return alias(host, source, command, &["sandstorm", "build", "clear_area"]);
            }
            ["sandstorm", "instant_build" | "finish_build"] | ["sandstorm_finish"] | ["sandstorm_instant"] => {
                instant(host, command);
            }
            ["sandstorm", "auto", action] => auto_command(host, source, command, action),
            other => match requested(other) {
                Some(target) => build(host, command, target),
                None => return false,
            },
        },
    }
    true
}

#[cfg(test)]
mod gap_commands_rules {
    use super::*;

    #[test]
    fn every_build_usage_reaches_a_target() {
        for usage in build_usages() {
            let words: Vec<&str> = usage.split(' ').collect();
            assert!(requested(&words).is_some(), "{usage}");
        }
        assert_eq!(requested(&["sandstorm", "build", "castle"]), None);
        assert_eq!(requested(&["sandstorm_build_bunker"]), None);
        assert_eq!(requested(&["sandstorm", "build", "silo"]), Some(Target::Blueprint(2)));
    }

    #[test]
    fn usages_are_unique_across_command_modules() {
        let mine: Vec<String> = commands().into_iter().map(|command| command.usage).collect();
        let mut others = crate::command_sandstorm::commands();
        others.extend(crate::struct_commands::usages());
        for (index, usage) in mine.iter().enumerate() {
            assert!(!mine[index + 1..].contains(usage), "{usage}");
            assert!(others.iter().all(|command| &command.usage != usage), "{usage}");
        }
    }

    #[test]
    fn the_castle_has_a_gate_and_only_morphing_blocks() {
        let plan = castle();
        assert_eq!(plan.get(&[0, 1, -12]), None);
        assert!(plan[&[1, 1, -12]].contains("half=lower"));
        assert_eq!(plan[&[0, 0, 0]], ALLOY);
        assert!(plan.values().all(|block| block.starts_with("sandstorm:morphing_alloy_")));
        assert!(plan.len() < usize::try_from(crate::sys_morphing::MAX_RESERVE).unwrap() * 3);
    }

    #[test]
    fn spawn_variants_carry_their_modules() {
        assert_eq!(spawn_variant("megazord_apex").1, ["flight", "submersible", "overdrive"]);
        assert_eq!(spawn_variant("cargo_drone").0, "sandstorm:cargo_drone");
    }

    #[test]
    fn auto_mode_starts_at_the_first_open_quest() {
        let mut progress = sys_quest::Progress::default();
        let first = next_quest(&progress).unwrap();
        assert!(first.prerequisites.is_empty());
        progress.claimed.insert(first.id.to_owned());
        assert_ne!(next_quest(&progress).unwrap().id, first.id);
        progress.claimed.extend(QUESTS.iter().map(|quest| quest.id.to_owned()));
        assert!(next_quest(&progress).is_none());
    }
}
