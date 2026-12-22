use crate::event_seismic::in_safe_zone;
use crate::event_world::{
    block_id, block_pos, center, chance, is_sandstorm_world, is_sheltered, is_solid, is_air, offset,
    overworld, rng, set_block, top_y, OVERWORLD,
};
use crate::weather::SandstormWeather;
use mod_api::{LevelRef, PlayerRef, ServerHost, SoundSource};
use std::sync::Mutex;

pub const GRACE_PERIOD_TICKS: i64 = 24000;
pub const STORM_PERIOD_TICKS: i64 = 14000;
pub const AUTO_DURATION_TICKS: i32 = 4000;
pub const AUTO_INTENSITY: f64 = 0.85;

struct Schedule {
    weather: Option<SandstormWeather>,
    next_storm: Option<i64>,
}

static SCHEDULE: Mutex<Schedule> = Mutex::new(Schedule { weather: None, next_storm: None });

fn with_schedule<T>(run: impl FnOnce(&mut SandstormWeather, &mut Option<i64>) -> T) -> Option<T> {
    let mut schedule = SCHEDULE.lock().ok()?;
    let Schedule { weather, next_storm } = &mut *schedule;
    Some(run(weather.get_or_insert_with(SandstormWeather::new), next_storm))
}

pub fn first_scheduled_storm(game_time: i64) -> i64 {
    if game_time <= GRACE_PERIOD_TICKS {
        return GRACE_PERIOD_TICKS;
    }
    let elapsed = game_time - GRACE_PERIOD_TICKS;
    GRACE_PERIOD_TICKS + (elapsed / STORM_PERIOD_TICKS + 1) * STORM_PERIOD_TICKS
}

pub fn intensity() -> f64 {
    with_schedule(|weather, _| weather.intensity()).unwrap_or(0.0)
}

pub fn is_active() -> bool {
    with_schedule(|weather, _| weather.is_active()).unwrap_or(false)
}

pub fn threat(active: bool, ticks_left: i64) -> (i32, i64) {
    let seconds = (ticks_left / 20).max(0);
    if active {
        (2, seconds)
    } else {
        (i32::from(ticks_left > 0 && ticks_left <= 1200), seconds)
    }
}

pub fn forecast(game_time: i64) -> (i32, i64) {
    with_schedule(|weather, next| {
        if weather.is_active() {
            threat(true, i64::from(weather.remaining_ticks()))
        } else {
            threat(false, next.unwrap_or_else(|| first_scheduled_storm(game_time)) - game_time)
        }
    })
    .unwrap_or((0, 0))
}

pub fn solar_efficiency() -> f64 {
    with_schedule(|weather, _| weather.solar_efficiency_multiplier()).unwrap_or(1.0)
}

pub fn vibration_damping() -> f64 {
    with_schedule(|weather, _| weather.vibration_damping_factor()).unwrap_or(1.0)
}

pub fn causes_sand_damage() -> bool {
    with_schedule(|weather, _| weather.can_cause_sand_damage()).unwrap_or(false)
}

pub fn trigger(duration_ticks: i32, intensity: f64) {
    with_schedule(|weather, _| weather.start_sandstorm(duration_ticks, intensity));
}

pub fn stop() {
    with_schedule(|weather, _| weather.stop_sandstorm());
}

pub fn reset() {
    with_schedule(|weather, next| {
        weather.reset();
        *next = None;
    });
}

pub fn wind_sound(intensity: f64, roll: f64) -> &'static str {
    if roll < 0.20 {
        "sandstorm:weather.sandstorm.wind.howl"
    } else if intensity < 0.35 {
        "sandstorm:weather.sandstorm.wind.light"
    } else if intensity < 0.70 {
        "sandstorm:weather.sandstorm.wind.medium"
    } else {
        "sandstorm:weather.sandstorm.wind.heavy"
    }
}

pub fn tick(host: &mut dyn ServerHost) {
    if !is_sandstorm_world(host) {
        return;
    }
    let Some(level) = overworld(host) else { return };
    let Some(game_time) = level.game_time(host) else { return };
    let Some((active, strength)) = with_schedule(|weather, next| {
        weather.tick();
        let due = *next.get_or_insert_with(|| first_scheduled_storm(game_time));
        if !weather.is_active() && game_time >= due {
            weather.start_sandstorm(AUTO_DURATION_TICKS, AUTO_INTENSITY);
            *next = Some(game_time + STORM_PERIOD_TICKS);
        }
        (weather.is_active(), weather.intensity())
    }) else {
        return;
    };
    if !active {
        return;
    }
    if game_time % 80 == 0 {
        play_wind(host, level, strength);
    }
    if strength >= 0.35 && game_time % 40 == 0 {
        deposit_sand(host, level);
    }
    if strength >= 0.75 && game_time % 30 == 0 {
        ion_discharges(host, level);
    }
}

fn exposed(host: &dyn ServerHost, level: LevelRef, player: PlayerRef) -> Option<[i32; 3]> {
    let pos = block_pos(player.entity().position(host)?);
    let open = level.can_see_sky(host, pos).unwrap_or(false) && !is_sheltered(host, level, pos);
    open.then_some(pos)
}

fn play_wind(host: &mut dyn ServerHost, level: LevelRef, strength: f64) {
    let mut random = rng(3);
    let sound = wind_sound(strength, f64::from(random.next_int(1000)) / 1000.0);
    let base = (0.15 + strength * 0.25).clamp(0.10, 0.40) as f32;
    let pitch = 0.9 + random.next_int(200) as f32 / 1000.0;
    for player in level.online_players(host).unwrap_or_default() {
        let Some(pos) = exposed(host, level, player) else { continue };
        let volume = if in_safe_zone(pos[0], pos[2]) { base * 0.35 } else { base };
        level.play_sound(host, sound, center(pos), SoundSource::Weather, volume, pitch);
    }
}

fn deposit_sand(host: &mut dyn ServerHost, level: LevelRef) {
    for player in level.online_players(host).unwrap_or_default() {
        let Some(pos) = exposed(host, level, player) else { continue };
        let mut random = rng(5);
        let x = pos[0] + random.next_int(25) - 12;
        let z = pos[2] + random.next_int(25) - 12;
        let Some(y) = top_y(host, OVERWORLD, x, z) else { continue };
        let top = [x, y, z];
        let spread = (x - pos[0]).pow(2) + (y - pos[1]).pow(2) + (z - pos[2]).pow(2);
        if spread < 16 || in_safe_zone(x, z) {
            continue;
        }
        if is_solid(host, level, offset(top, 0, -1, 0)) && is_air(host, level, top) {
            set_block(host, level, top, "minecraft:sand");
        }
    }
}

fn ion_discharges(host: &mut dyn ServerHost, level: LevelRef) {
    for player in level.online_players(host).unwrap_or_default() {
        let Some(pos) = exposed(host, level, player) else { continue };
        let mut random = rng(7);
        if !chance(&mut random, 0.35) {
            continue;
        }
        let dx = random.next_int(41) - 20;
        let dz = random.next_int(41) - 20;
        if dx * dx + dz * dz < 36 {
            continue;
        }
        let (x, z) = (pos[0] + dx, pos[2] + dz);
        let Some(y) = top_y(host, OVERWORLD, x, z) else { continue };
        if in_safe_zone(x, z) {
            continue;
        }
        let below = [x, y - 1, z];
        let ground = block_id(host, level, below);
        if matches!(ground.as_deref(), Some("minecraft:sand" | "minecraft:sandstone" | "minecraft:red_sand")) {
            level.strike_lightning(host, [f64::from(x) + 0.5, f64::from(y), f64::from(z) + 0.5], false);
            if ground.as_deref() == Some("minecraft:sand") && chance(&mut random, 0.35) {
                set_block(host, level, below, "minecraft:glass");
            }
        }
    }
}

#[cfg(test)]
mod event_weather_rules {
    use super::*;

    #[test]
    fn schedule_keeps_the_java_cadence() {
        assert_eq!(first_scheduled_storm(0), 24000);
        assert_eq!(first_scheduled_storm(24000), 24000);
        assert_eq!(first_scheduled_storm(24001), 38000);
        assert_eq!(first_scheduled_storm(38000), 52000);
    }

    #[test]
    fn wind_sound_follows_intensity_and_roll() {
        assert_eq!(wind_sound(0.9, 0.1), "sandstorm:weather.sandstorm.wind.howl");
        assert_eq!(wind_sound(0.2, 0.5), "sandstorm:weather.sandstorm.wind.light");
        assert_eq!(wind_sound(0.5, 0.5), "sandstorm:weather.sandstorm.wind.medium");
        assert_eq!(wind_sound(0.7, 0.5), "sandstorm:weather.sandstorm.wind.heavy");
    }
}
