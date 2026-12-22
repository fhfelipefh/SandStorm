use mod_api::{EntityRef, ServerHost, SoundSource};
use std::collections::HashMap;
use std::sync::{LazyLock, Mutex};

pub struct Voice {
    pub ambient: Option<&'static str>,
    pub hurt: &'static str,
    pub death: &'static str,
}

#[derive(Clone, Copy)]
struct Heard {
    health: f32,
    quiet: u32,
}

const AMBIENT_INTERVAL: u32 = 160;

static HEARD: LazyLock<Mutex<HashMap<u32, Heard>>> = LazyLock::new(Mutex::default);

fn voice(ambient: Option<&'static str>, hurt: &'static str, death: &'static str) -> Option<Voice> {
    Some(Voice { ambient, hurt, death })
}

pub fn of(kind: &str, deactivated: bool) -> Option<Voice> {
    const HURT: &str = "minecraft:entity.iron_golem.hurt";
    const DEATH: &str = "minecraft:entity.iron_golem.death";
    const STEP: &str = "minecraft:entity.iron_golem.step";
    let path = kind.strip_prefix("sandstorm:")?;
    let machine = |ambient: Option<&'static str>, hurt: &'static str, death: &'static str| {
        if deactivated {
            voice(None, "minecraft:block.netherite_block.break", "minecraft:entity.item.break")
        } else {
            voice(ambient, hurt, death)
        }
    };
    match path {
        "aquifer_beetle" => voice(
            Some("minecraft:entity.turtle.ambient_land"),
            "minecraft:entity.shulker.hurt",
            "minecraft:entity.turtle.death",
        ),
        "crawler_drone" => machine(Some("minecraft:entity.spider.step"), HURT, DEATH),
        "cyber_hound" | "cyber_steed" | "derelict_automaton" | "scout_drone" => machine(None, HURT, DEATH),
        "laborer_unit" | "scrap_sentinel" => machine(Some(STEP), HURT, DEATH),
        "cybernetic_golem" => voice(None, "minecraft:entity.iron_golem.damage", DEATH),
        "grazer" => voice(Some(STEP), HURT, DEATH),
        "nomad_scavenger" => voice(Some(STEP), "minecraft:entity.villager.hurt", "minecraft:entity.villager.death"),
        "seismic_scorpion" => machine(
            Some("minecraft:entity.spider.ambient"),
            "minecraft:entity.spider.hurt",
            "minecraft:entity.spider.death",
        ),
        "fanghorn" => voice(
            Some("minecraft:entity.ravager.ambient"),
            "minecraft:entity.ravager.hurt",
            "minecraft:entity.ravager.death",
        ),
        "frostclaw" => voice(
            Some("minecraft:entity.polar_bear.ambient"),
            "minecraft:entity.polar_bear.hurt",
            "minecraft:entity.polar_bear.death",
        ),
        "glinthawk" => voice(
            Some("minecraft:entity.phantom.ambient"),
            "minecraft:entity.phantom.hurt",
            "minecraft:entity.phantom.death",
        ),
        "waterwing" => voice(
            Some("minecraft:entity.parrot.ambient"),
            "minecraft:entity.parrot.hurt",
            "minecraft:entity.parrot.death",
        ),
        "scavenger_vulture" => voice(
            None,
            "sandstorm:entity.scavenger_vulture.flee",
            "sandstorm:entity.scavenger_vulture.flee",
        ),
        "sandworm" | "apex_sandworm" => voice(
            Some("sandstorm:entity.sandworm.rumble"),
            "sandstorm:entity.sandworm.attack",
            "sandstorm:entity.sandworm.emerge",
        ),
        _ => None,
    }
}

fn play(host: &mut dyn ServerHost, entity: EntityRef, sound: &str) {
    if let (Some(level), Some(at)) = (entity.level(host), entity.position(host)) {
        level.play_sound(host, sound, at, SoundSource::Neutral, 1.0, 1.0);
    }
}

pub fn tick(host: &mut dyn ServerHost, kind: &str, id: u32, deactivated: bool) {
    let Some(voice) = of(kind, deactivated) else { return };
    let Some(entity) = host.entity(id) else { return };
    let Some(health) = host.living(entity).and_then(|living| living.health(host)) else { return };
    if entity.is_silent(host) == Some(false) {
        entity.set_silent(host, true);
    }
    let (hurt, ambient) = {
        let Ok(mut heard) = HEARD.lock() else { return };
        let state = heard.entry(id).or_insert(Heard { health, quiet: id % AMBIENT_INTERVAL });
        let hurt = health < state.health && health > 0.0;
        state.health = health;
        state.quiet = if hurt { 0 } else { state.quiet + 1 };
        let ambient = state.quiet >= AMBIENT_INTERVAL;
        if ambient {
            state.quiet = 0;
        }
        (hurt, ambient)
    };
    if hurt {
        play(host, entity, voice.hurt);
    } else if ambient && let Some(sound) = voice.ambient {
        play(host, entity, sound);
    }
}

pub fn death(host: &mut dyn ServerHost, kind: &str, entity: EntityRef, id: u32, deactivated: bool) {
    let Some(voice) = of(kind, deactivated) else { return };
    if let Ok(mut heard) = HEARD.lock() {
        heard.remove(&id);
    }
    play(host, entity, voice.death);
}

pub fn reset() {
    if let Ok(mut heard) = HEARD.lock() {
        heard.clear();
    }
}
