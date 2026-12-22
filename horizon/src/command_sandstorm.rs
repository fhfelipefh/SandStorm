use crate::event_world::{block_pos, offset, rng, set_block, OVERWORLD};
use crate::event_weather;
use mod_api::{
    Command, CommandArgumentValue, CommandInvocation, CommandSource, LevelRef, PlayerRef, ServerHost,
    SoundSource, SpawnReason, Text,
};

const DEFAULT_DURATION: i32 = 6000;
const DEFAULT_INTENSITY: f64 = 0.85;
const GAME_MASTER: u8 = 2;
#[derive(Clone, Copy)]
pub struct Species {
    pub substrate: &'static str,
    pub plant: &'static str,
    pub upper: Option<&'static str>,
}

const fn species(substrate: &'static str, plant: &'static str) -> Species {
    Species { substrate, plant, upper: None }
}

pub const SPECIES: [Species; 9] = [
    species("sandstorm:salinized_sand", "sandstorm:halophyte_plant[age=3]"),
    species("sandstorm:salinized_sand", "sandstorm:halophyte_succulent[age=3]"),
    species("minecraft:red_sand", "sandstorm:dune_ephedra[age=3]"),
    Species {
        substrate: "minecraft:sand",
        plant: "sandstorm:heavy_sap_cactus[sap_level=3,age=0]",
        upper: Some("sandstorm:heavy_sap_cactus[sap_level=3,age=0]"),
    },
    species("minecraft:mud", "sandstorm:ancient_reed_block[age=3]"),
    species("sandstorm:electrified_sand", "sandstorm:radiotrophic_mycelium[age=3]"),
    species("sandstorm:buried_tech_ruins", "sandstorm:chitinolytic_fungus[age=3]"),
    species("minecraft:smooth_sandstone", "sandstorm:cryo_xerophilic_lichen[age=3]"),
    species("minecraft:dirt", "sandstorm:xeno_grass_block"),
];

pub fn commands() -> Vec<Command> {
    let open = [
        "sandstorm claim",
        "sandstorm claim all",
        "sandstorm claim <quest:word>",
        "sandstorm_claim [quest:word]",
        "sandstorm_resgatar [quest:word]",
    ];
    let operator = [
        "sandstorm start [duration:integer] [intensity:number]",
        "sandstorm stop",
        "sandstorm toggle",
        "sandstorm weather start [duration:integer] [intensity:number]",
        "sandstorm weather stop",
        "sandstorm weather toggle",
        "sandstorm showcase [size:integer]",
        "sandstorm sandworm showcase [size:integer]",
        "sandstorm_sandworm_showcase [size:integer]",
        "sandstorm plants [count:integer] [pos:block_pos]",
        "sandstorm plants line [count:integer] [pos:block_pos]",
        "sandstorm plants strip [count:integer] [pos:block_pos]",
        "sandstorm plants rows [length:integer] [pos:block_pos]",
        "sandstorm plants field [length:integer] [pos:block_pos]",
        "sandstorm plant [pos:block_pos]",
        "sandstorm plant_field [length:integer] [pos:block_pos]",
        "sandstorm_plants [count:integer] [pos:block_pos]",
        "sandstorm_plantar [count:integer] [pos:block_pos]",
        "sandstorm_plantar campo [length:integer] [pos:block_pos]",
        "sandstorm_plant_field [length:integer] [pos:block_pos]",
        "sandstorm build clear_area [radius:integer]",
        "sandstorm debug weather start [intensity:number]",
        "sandstorm debug weather stop",
        "sandstorm debug seismic",
        "sandstorm debug suit refill",
        "sandstorm debug suit drain",
        "sandstorm debug spawn <kind:word>",
    ];
    open.iter()
        .map(|usage| Command::new(usage))
        .chain(operator.iter().map(|usage| Command::op(usage, GAME_MASTER)))
        .collect()
}

fn integer(command: &CommandInvocation, name: &str, fallback: i32, min: i32, max: i32) -> i32 {
    match command.argument(name) {
        Some(CommandArgumentValue::Integer(value)) => (*value).clamp(min, max),
        _ => fallback,
    }
}

fn number(command: &CommandInvocation, name: &str, fallback: f64) -> f64 {
    match command.argument(name) {
        Some(CommandArgumentValue::Number(value)) => value.clamp(0.05, 1.0),
        _ => fallback,
    }
}

fn word<'a>(command: &'a CommandInvocation, name: &str) -> Option<&'a str> {
    match command.argument(name) {
        Some(CommandArgumentValue::String(value)) => Some(value),
        _ => None,
    }
}

fn reply(host: &mut dyn ServerHost, text: String) {
    let _ = host.commands().feedback_broadcast(Text::literal(text));
}

fn fail(host: &mut dyn ServerHost, text: String) {
    let _ = host.commands().failure(Text::literal(text));
}

fn start_storm(host: &mut dyn ServerHost, duration: i32, intensity: f64) {
    event_weather::trigger(duration, intensity);
    reply(host, format!("§6[SandStorm]§r Tempestade de areia iniciada! (Duração: {duration} ticks, Intensidade: {intensity:.2})"));
}

fn stop_storm(host: &mut dyn ServerHost) {
    event_weather::stop();
    reply(host, "§6[SandStorm]§r Tempestade de areia interrompida.".to_owned());
}

pub fn facing_step(yaw: f32) -> [i32; 2] {
    match ((f64::from(yaw) / 90.0 + 0.5).floor() as i64).rem_euclid(4) {
        0 => [0, 1],
        1 => [-1, 0],
        2 => [0, -1],
        _ => [1, 0],
    }
}

pub fn clockwise(step: [i32; 2]) -> [i32; 2] {
    [-step[1], step[0]]
}

fn level_of(host: &dyn ServerHost, command: &CommandInvocation) -> Option<LevelRef> {
    command
        .player()
        .and_then(|player| player.level(host))
        .or_else(|| host.level(OVERWORLD))
}

fn source_player(source: &CommandSource, command: &CommandInvocation) -> Option<PlayerRef> {
    command.player().or(match source {
        CommandSource::Player { player, .. } => Some(*player),
        _ => None,
    })
}

fn target_and_facing(host: &dyn ServerHost, command: &CommandInvocation) -> ([i32; 3], [i32; 2]) {
    let player = command.player();
    let step = player
        .and_then(|player| player.entity().rotation(host))
        .map_or([0, 1], |rotation| facing_step(rotation[0]));
    let target = match command.argument("pos") {
        Some(CommandArgumentValue::BlockPos(pos)) => *pos,
        _ => {
            let here = block_pos(command.position);
            if player.is_some() { offset(here, step[0] * 2, 0, step[1] * 2) } else { here }
        }
    };
    (target, step)
}

struct Planter<'a> {
    host: &'a mut dyn ServerHost,
    level: LevelRef,
}

impl Planter<'_> {
    fn set(&mut self, pos: [i32; 3], block: &str) {
        set_block(self.host, self.level, pos, block);
    }

    fn clear(&mut self, pos: [i32; 3], height: i32) {
        for dy in (0..height).rev() {
            self.set(offset(pos, 0, dy, 0), "minecraft:air");
        }
    }

    fn slice(&mut self, bed: [i32; 3], right: [i32; 2], floor: &str, watered: bool, plant: Option<Species>) {
        let side = |steps: i32| offset(bed, right[0] * steps, 0, right[1] * steps);
        let (border_left, canal, walk, border_right) = (side(-2), side(-1), side(1), side(2));
        self.clear(border_left, 2);
        self.set(offset(border_left, 0, -1, 0), "minecraft:cut_sandstone");
        self.clear(canal, 2);
        if watered {
            self.set(offset(canal, 0, -2, 0), "minecraft:cut_sandstone");
            self.set(offset(canal, 0, -1, 0), "sandstorm:brackish_aquifer");
        } else {
            self.set(offset(canal, 0, -1, 0), "minecraft:cut_sandstone");
        }
        self.clear(bed, if plant.is_some() { 3 } else { 2 });
        match plant {
            Some(plant) => {
                self.set(offset(bed, 0, -1, 0), plant.substrate);
                self.set(bed, plant.plant);
                if let Some(upper) = plant.upper {
                    self.set(offset(bed, 0, 1, 0), upper);
                }
            }
            None => self.set(offset(bed, 0, -1, 0), floor),
        }
        self.clear(walk, 2);
        let walk_floor = if watered { "minecraft:smooth_sandstone" } else { "minecraft:cut_sandstone" };
        self.set(offset(walk, 0, -1, 0), walk_floor);
        self.clear(border_right, 2);
        self.set(offset(border_right, 0, -1, 0), "minecraft:cut_sandstone");
    }

    fn line(&mut self, start: [i32; 3], facing: [i32; 2], count: i32) -> i32 {
        let right = clockwise(facing);
        let at = |step: i32| offset(start, facing[0] * step, 0, facing[1] * step);
        let mut step = 0;
        self.slice(at(step), right, "minecraft:cut_sandstone", false, None);
        step += 1;
        for (index, plant) in SPECIES.iter().enumerate() {
            for _ in 0..count {
                self.slice(at(step), right, "minecraft:cut_sandstone", true, Some(*plant));
                step += 1;
            }
            if index + 1 < SPECIES.len() {
                self.slice(at(step), right, "minecraft:chiseled_sandstone", true, None);
                step += 1;
            }
        }
        self.slice(at(step), right, "minecraft:cut_sandstone", false, None);
        count * SPECIES.len() as i32
    }

    fn rows(&mut self, start: [i32; 3], facing: [i32; 2], length: i32) -> i32 {
        let right = clockwise(facing);
        let total = SPECIES.len() as i32 * 2 + 1;
        let at = |row: i32, column: i32| {
            offset(start, facing[0] * row + right[0] * column, 0, facing[1] * row + right[1] * column)
        };
        for row in 0..=total {
            for column in -2..length + 2 {
                self.clear(at(row, column), 3);
            }
        }
        for column in -2..length + 2 {
            self.set(offset(at(0, column), 0, -1, 0), "minecraft:cut_sandstone");
            self.set(offset(at(total, column), 0, -1, 0), "minecraft:cut_sandstone");
        }
        for row in 0..=total {
            self.set(offset(at(row, -2), 0, -1, 0), "minecraft:cut_sandstone");
            self.set(offset(at(row, -1), 0, -2, 0), "minecraft:cut_sandstone");
            self.set(offset(at(row, -1), 0, -1, 0), "sandstorm:brackish_aquifer");
            self.set(offset(at(row, length), 0, -1, 0), "minecraft:smooth_sandstone");
            self.set(offset(at(row, length + 1), 0, -1, 0), "minecraft:cut_sandstone");
        }
        let mut planted = 0;
        for (index, plant) in SPECIES.iter().enumerate() {
            let row = 1 + index as i32 * 2;
            for column in 0..length {
                let pos = at(row, column);
                self.set(offset(pos, 0, -1, 0), plant.substrate);
                self.set(pos, plant.plant);
                if let Some(upper) = plant.upper {
                    self.set(offset(pos, 0, 1, 0), upper);
                }
                planted += 1;
                if row + 1 < total {
                    self.set(offset(at(row + 1, column), 0, -1, 0), "minecraft:smooth_sandstone");
                }
            }
        }
        planted
    }
}

fn plant(host: &mut dyn ServerHost, command: &CommandInvocation, rows: bool) {
    let Some(level) = level_of(host, command) else { return };
    let (start, facing) = target_and_facing(host, command);
    let at = [f64::from(start[0]), f64::from(start[1]), f64::from(start[2])];
    let planted = {
        let mut planter = Planter { host: &mut *host, level };
        if rows {
            planter.rows(start, facing, integer(command, "length", 7, 2, 32))
        } else {
            planter.line(start, facing, integer(command, "count", 4, 1, 32))
        }
    };
    level.play_sound(host, "minecraft:block.composter.ready", at, SoundSource::Blocks, 1.0, 1.0);
    let message = if rows {
        format!("§6[SandStorm]§a Campo de cultivo linear gerado com sucesso! §f({} fileiras, {planted} espécimes)", SPECIES.len())
    } else {
        format!("§6[SandStorm]§a Plantação linear gerada com sucesso! §f({planted} espécimes de {} espécies)", SPECIES.len())
    };
    reply(host, message);
}

fn showcase(host: &mut dyn ServerHost, command: &CommandInvocation) {
    let Some(level) = level_of(host, command) else { return };
    let size = integer(command, "size", 2, 1, 4);
    match level.spawn_mob(host, "sandstorm:sandworm", command.position, SpawnReason::Command) {
        Some(worm) => {
            worm.add_tag(host, &format!("sandstorm.worm_size:{size}"));
            worm.add_tag(host, "sandstorm.showcase");
            reply(host, format!("§6[SandStorm]§r Sandworm Showcase iniciado (Tamanho {size})!"));
        }
        None => fail(host, "§c[SandStorm] Falha ao criar Sandworm Showcase.".to_owned()),
    }
}

fn clear_area(host: &mut dyn ServerHost, command: &CommandInvocation) {
    let Some(level) = level_of(host, command) else { return };
    let center = block_pos(command.position);
    let radius = integer(command, "radius", 16, 1, 64);
    let mut changed = 0;
    for dx in -radius..=radius {
        for dz in -radius..=radius {
            if dx * dx + dz * dz > radius * radius {
                continue;
            }
            let floor = offset(center, dx, -1, dz);
            if !level.is_loaded(host, floor) {
                continue;
            }
            if !crate::event_world::is_solid(host, level, floor)
                && set_block(host, level, floor, "minecraft:smooth_sandstone")
            {
                changed += 1;
            }
            for dy in 0..=25 {
                let pos = offset(center, dx, dy, dz);
                if !crate::event_world::is_air(host, level, pos) && set_block(host, level, pos, "minecraft:air") {
                    changed += 1;
                }
            }
        }
    }
    reply(
        host,
        format!(
            "§a[SandStorm]§r Área de raio {radius} limpa em [{}, {}, {}]! ({changed} blocos modificados)",
            center[0], center[1], center[2]
        ),
    );
}

fn claim(host: &mut dyn ServerHost, source: &CommandSource, command: &CommandInvocation) {
    let Some(player) = source_player(source, command) else {
        fail(host, "Only players can claim quests.".to_owned());
        return;
    };
    let uuid = player.uuid();
    match word(command, "quest") {
        Some(quest) if quest != "all" && quest != "tudo" => {
            if !crate::sys_quest::claim(host, uuid, quest) {
                fail(host, format!("Quest unavailable: {quest}"));
            }
        }
        _ => {
            let mut claimed = 0;
            for quest in crate::sys_quest::QUESTS {
                if crate::sys_quest::claim(host, uuid, quest.id) {
                    claimed += 1;
                }
            }
            let line = if claimed == 0 {
                Text::translate("command.sandstorm.claim.none", Vec::new())
            } else {
                Text::translate("command.sandstorm.claim.success", vec![Text::literal(claimed.to_string())])
            };
            let _ = host.commands().feedback(line);
        }
    }
}

fn suit(host: &mut dyn ServerHost, source: &CommandSource, command: &CommandInvocation, refill: bool) {
    let Some(player) = source_player(source, command) else {
        fail(host, "§c[SandStorm] Este comando deve ser executado por um jogador.".to_owned());
        return;
    };
    let entity = player.entity();
    let max_air = entity.max_air_supply(host).unwrap_or(300);
    if refill {
        crate::event_suit::set_charge(host, player, 50_000, 37.0);
        entity.set_air_supply(host, max_air);
        if let Some(living) = host.living(entity) {
            if let Some(max) = living.max_health(host) {
                living.set_health(host, max);
            }
        }
        player.set_food_level(host, 20);
        player.set_saturation(host, 20.0);
        reply(host, "§b[SandStorm] Traje Espacial 100% recarregado! (50.000 J, 37.0°C, Oxigênio e Saturação Plenos)".to_owned());
    } else {
        crate::event_suit::set_charge(host, player, 0, 48.0);
        entity.set_air_supply(host, max_air / 10);
        reply(host, "§c[SandStorm] Alerta Crítico! Traje drenado (0 J, 48.0°C de calor extremo e oxigênio em 10%).".to_owned());
    }
}

fn seismic(host: &mut dyn ServerHost, source: &CommandSource, command: &CommandInvocation) {
    if let Some(player) = source_player(source, command) {
        crate::event_seismic::spawn_worm_encounter(host, player);
        reply(host, "§c[SandStorm] Perturbação sísmica severa provocada! Verme de Areia emergindo!".to_owned());
    } else {
        let here = block_pos(command.position);
        crate::event_seismic::record_vibration(here[0] >> 4, here[2] >> 4, 120.0);
        reply(host, "§e[SandStorm] Vibração sísmica de 120.0 gravada no setor!".to_owned());
    }
}

fn spawn(host: &mut dyn ServerHost, command: &CommandInvocation) {
    let (Some(level), Some(kind)) = (level_of(host, command), word(command, "kind")) else { return };
    let id = format!("sandstorm:{}", kind.to_ascii_lowercase());
    let roll = f64::from(rng(29).next_int(100)) / 100.0;
    let [x, y, z] = command.position;
    match level.spawn_mob(host, &id, [x + roll - 0.5, y, z], SpawnReason::Command) {
        Some(_) => reply(host, format!("§a[SandStorm] {id} instanciado com sucesso!")),
        None => fail(host, format!("§c[SandStorm] Entidade desconhecida: {kind}")),
    }
}

pub fn run(host: &mut dyn ServerHost, source: &CommandSource, command: &CommandInvocation) -> bool {
    let words: Vec<&str> = command.literals.iter().map(String::as_str).collect();
    match words.as_slice() {
        ["sandstorm", "start"] | ["sandstorm", "weather", "start"] => {
            let duration = integer(command, "duration", DEFAULT_DURATION, 20, i32::MAX);
            start_storm(host, duration, number(command, "intensity", DEFAULT_INTENSITY));
        }
        ["sandstorm", "stop"] | ["sandstorm", "weather", "stop"] | ["sandstorm", "debug", "weather", "stop"] => {
            stop_storm(host);
        }
        ["sandstorm", "toggle"] | ["sandstorm", "weather", "toggle"] => {
            if event_weather::is_active() {
                stop_storm(host);
            } else {
                start_storm(host, DEFAULT_DURATION, DEFAULT_INTENSITY);
            }
        }
        ["sandstorm", "debug", "weather", "start"] => {
            start_storm(host, DEFAULT_DURATION, number(command, "intensity", DEFAULT_INTENSITY));
        }
        ["sandstorm", "showcase"] | ["sandstorm", "sandworm", "showcase"] | ["sandstorm_sandworm_showcase"] => {
            showcase(host, command);
        }
        ["sandstorm", "plants"]
        | ["sandstorm", "plants", "line" | "strip"]
        | ["sandstorm", "plant"]
        | ["sandstorm_plants"]
        | ["sandstorm_plantar"] => plant(host, command, false),
        ["sandstorm", "plants", "rows" | "field"]
        | ["sandstorm", "plant_field"]
        | ["sandstorm_plantar", "campo"]
        | ["sandstorm_plant_field"] => plant(host, command, true),
        ["sandstorm", "build", "clear_area"] => clear_area(host, command),
        ["sandstorm", "claim"]
        | ["sandstorm", "claim", "all"]
        | ["sandstorm_claim"]
        | ["sandstorm_resgatar"] => claim(host, source, command),
        ["sandstorm", "debug", "seismic"] => seismic(host, source, command),
        ["sandstorm", "debug", "suit", "refill"] => suit(host, source, command, true),
        ["sandstorm", "debug", "suit", "drain"] => suit(host, source, command, false),
        ["sandstorm", "debug", "spawn"] => spawn(host, command),
        _ => return false,
    }
    true
}

#[cfg(test)]
mod command_sandstorm_rules {
    use super::*;

    #[test]
    fn yaw_maps_to_the_vanilla_horizontal_directions() {
        assert_eq!(facing_step(0.0), [0, 1]);
        assert_eq!(facing_step(90.0), [-1, 0]);
        assert_eq!(facing_step(180.0), [0, -1]);
        assert_eq!(facing_step(-90.0), [1, 0]);
        assert_eq!(clockwise([0, 1]), [-1, 0]);
    }

    #[test]
    fn every_usage_starts_with_a_sandstorm_root() {
        assert!(commands().iter().all(|command| command.usage.starts_with("sandstorm")));
    }
}
