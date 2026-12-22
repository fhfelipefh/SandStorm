use crate::vec3::{Aabb, Vec3};
use crate::wfc::SplitMix;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Species {
    Sandworm,
    ApexSandworm,
    SeismicScorpion,
    ScrapSentinel,
    DefectiveSentinel,
    DerelictAutomaton,
    WardenAndroid,
    LaborerUnit,
    ScoutDrone,
    CrawlerDrone,
    Fanghorn,
    Frostclaw,
    Glinthawk,
    Vulture,
    CyberSteed,
    Megazord,
    Excavator,
    Waterwing,
    CyberHound,
    Golem,
    CyberMole,
    NomadScavenger,
    AquiferBeetle,
    Grazer,
    CuratorSentinel,
    CargoDrone,
    BuilderDrone,
    CyborgExcavator,
    CyborgBuilder,
    CyborgHarvester,
    MirageDecoy,
    Sandboard,
    RappelHarness,
}

pub const ALL_SPECIES: [Species; 33] = [
    Species::Sandworm,
    Species::ApexSandworm,
    Species::SeismicScorpion,
    Species::ScrapSentinel,
    Species::DefectiveSentinel,
    Species::DerelictAutomaton,
    Species::WardenAndroid,
    Species::LaborerUnit,
    Species::ScoutDrone,
    Species::CrawlerDrone,
    Species::Fanghorn,
    Species::Frostclaw,
    Species::Glinthawk,
    Species::Vulture,
    Species::CyberSteed,
    Species::Megazord,
    Species::Excavator,
    Species::Waterwing,
    Species::CyberHound,
    Species::Golem,
    Species::CyberMole,
    Species::NomadScavenger,
    Species::AquiferBeetle,
    Species::Grazer,
    Species::CuratorSentinel,
    Species::CargoDrone,
    Species::BuilderDrone,
    Species::CyborgExcavator,
    Species::CyborgBuilder,
    Species::CyborgHarvester,
    Species::MirageDecoy,
    Species::Sandboard,
    Species::RappelHarness,
];

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stats {
    pub health: f64,
    pub speed: f64,
    pub attack: f64,
    pub armor: f64,
    pub toughness: f64,
    pub knockback_resistance: f64,
    pub follow_range: f64,
    pub step_height: f64,
}

#[allow(clippy::too_many_arguments)]
const fn stats(health: f64, speed: f64, attack: f64, armor: f64, toughness: f64, knockback_resistance: f64, follow_range: f64, step_height: f64) -> Stats {
    Stats { health, speed, attack, armor, toughness, knockback_resistance, follow_range, step_height }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Brawl {
    pub melee: Option<(f64, bool)>,
    pub stroll: Option<f64>,
    pub hunts_players: bool,
    pub hunts_worms: bool,
    pub retaliates: bool,
    pub look_range: Option<f32>,
}

const fn brawl(melee: Option<(f64, bool)>, stroll: Option<f64>, hunts_players: bool, retaliates: bool, look_range: f32) -> Brawl {
    Brawl { melee, stroll, hunts_players, hunts_worms: false, retaliates, look_range: Some(look_range) }
}

const fn inert() -> Brawl {
    Brawl { melee: None, stroll: None, hunts_players: false, hunts_worms: false, retaliates: false, look_range: None }
}

impl Species {
    pub const fn path(self) -> &'static str {
        match self {
            Self::Sandworm => "sandworm",
            Self::ApexSandworm => "apex_sandworm",
            Self::SeismicScorpion => "seismic_scorpion",
            Self::ScrapSentinel => "scrap_sentinel",
            Self::DefectiveSentinel => "defective_sentinel",
            Self::DerelictAutomaton => "derelict_automaton",
            Self::WardenAndroid => "warden_android",
            Self::LaborerUnit => "laborer_unit",
            Self::ScoutDrone => "scout_drone",
            Self::CrawlerDrone => "crawler_drone",
            Self::Fanghorn => "fanghorn",
            Self::Frostclaw => "frostclaw",
            Self::Glinthawk => "glinthawk",
            Self::Vulture => "scavenger_vulture",
            Self::CyberSteed => "cyber_steed",
            Self::Megazord => "megazord",
            Self::Excavator => "excavator_vehicle",
            Self::Waterwing => "waterwing",
            Self::CyberHound => "cyber_hound",
            Self::Golem => "cybernetic_golem",
            Self::CyberMole => "cyber_mole",
            Self::NomadScavenger => "nomad_scavenger",
            Self::AquiferBeetle => "aquifer_beetle",
            Self::Grazer => "grazer",
            Self::CuratorSentinel => "curator_sentinel",
            Self::CargoDrone => "cargo_drone",
            Self::BuilderDrone => "builder_drone",
            Self::CyborgExcavator => "cyborg_excavator",
            Self::CyborgBuilder => "cyborg_builder",
            Self::CyborgHarvester => "cyborg_harvester",
            Self::MirageDecoy => "mirage_decoy",
            Self::Sandboard => "sandboard",
            Self::RappelHarness => "rappel_harness",
        }
    }

    pub fn id(self) -> String {
        format!("sandstorm:{}", self.path())
    }

    pub fn from_id(id: &str) -> Option<Self> {
        let path = id.strip_prefix("sandstorm:")?;
        ALL_SPECIES.into_iter().find(|species| species.path() == path)
    }

    pub const fn stats(self) -> Stats {
        match self {
            Self::Sandworm => stats(300.0, 0.32, 18.0, 12.0, 0.0, 1.0, 64.0, 2.0),
            Self::ApexSandworm => stats(600.0, 0.26, 36.0, 20.0, 0.0, 1.0, 64.0, 2.0),
            Self::SeismicScorpion => stats(60.0, 0.28, 9.0, 12.0, 0.0, 0.5, 36.0, 1.0),
            Self::ScrapSentinel => stats(28.0, 0.25, 3.0, 8.0, 0.0, 0.6, 24.0, 0.6),
            Self::DefectiveSentinel => stats(24.0, 0.22, 4.0, 6.0, 0.0, 0.5, 20.0, 0.6),
            Self::DerelictAutomaton => stats(22.0, 0.24, 2.0, 6.0, 0.0, 0.4, 64.0, 0.6),
            Self::WardenAndroid => stats(500.0, 0.30, 24.0, 20.0, 12.0, 1.0, 48.0, 0.6),
            Self::LaborerUnit => stats(36.0, 0.19, 7.0, 10.0, 0.0, 0.8, 64.0, 0.6),
            Self::ScoutDrone => stats(6.0, 0.22, 0.0, 0.0, 0.0, 0.0, 20.0, 0.6),
            Self::CrawlerDrone => stats(24.0, 0.32, 4.5, 6.0, 0.0, 0.4, 64.0, 0.6),
            Self::Fanghorn => stats(45.0, 0.29, 7.0, 6.0, 0.0, 0.0, 32.0, 0.6),
            Self::Frostclaw => stats(150.0, 0.25, 12.0, 12.0, 0.0, 0.85, 36.0, 0.6),
            Self::Glinthawk => stats(28.0, 0.32, 6.0, 4.0, 0.0, 0.0, 40.0, 0.6),
            Self::Vulture => stats(24.0, 0.28, 3.5, 2.0, 0.0, 0.0, 48.0, 0.6),
            Self::CyberSteed => stats(50.0, 0.32, 6.0, 10.0, 0.0, 0.6, 48.0, 1.25),
            Self::Megazord => stats(500.0, 0.26, 30.0, 25.0, 0.0, 1.0, 48.0, 2.0),
            Self::Excavator => stats(150.0, 0.28, 0.0, 20.0, 0.0, 0.9, 16.0, 1.25),
            Self::Waterwing => stats(55.0, 0.30, 7.0, 6.0, 0.0, 0.0, 36.0, 0.6),
            Self::CyberHound => stats(30.0, 0.30, 5.0, 8.0, 0.0, 0.4, 64.0, 0.6),
            Self::Golem => stats(100.0, 0.25, 15.0, 10.0, 2.0, 0.6, 128.0, 1.0),
            Self::CyberMole => stats(45.0, 0.28, 16.0, 14.0, 0.0, 0.8, 32.0, 1.0),
            Self::NomadScavenger => stats(30.0, 0.28, 0.0, 8.0, 0.0, 0.0, 24.0, 0.6),
            Self::AquiferBeetle => stats(40.0, 0.22, 0.0, 14.0, 4.0, 0.85, 24.0, 1.0),
            Self::Grazer => stats(35.0, 0.28, 5.0, 4.0, 0.0, 0.0, 24.0, 0.6),
            Self::CuratorSentinel => stats(32.0, 0.24, 5.0, 8.0, 0.0, 0.4, 24.0, 0.6),
            Self::CargoDrone => stats(40.0, 0.28, 0.0, 8.0, 0.0, 0.0, 32.0, 0.6),
            Self::BuilderDrone => stats(30.0, 0.35, 0.0, 0.0, 0.0, 0.0, 48.0, 0.6),
            Self::CyborgExcavator => stats(80.0, 0.25, 8.0, 12.0, 0.0, 0.0, 32.0, 0.6),
            Self::CyborgBuilder => stats(60.0, 0.26, 6.0, 10.0, 0.0, 0.0, 32.0, 0.6),
            Self::CyborgHarvester => stats(50.0, 0.28, 5.0, 8.0, 0.0, 0.0, 32.0, 0.6),
            Self::MirageDecoy => stats(20.0, 0.38, 0.0, 0.0, 0.0, 0.0, 32.0, 0.6),
            Self::Sandboard => stats(20.0, 0.35, 0.0, 2.0, 0.0, 0.0, 16.0, 0.6),
            Self::RappelHarness => stats(20.0, 0.0, 0.0, 0.0, 0.0, 1.0, 16.0, 0.6),
        }
    }

    pub const fn brawl(self) -> Brawl {
        match self {
            Self::Sandworm | Self::ApexSandworm => Brawl { retaliates: true, ..inert() },
            Self::SeismicScorpion => Brawl { hunts_worms: true, ..brawl(Some((1.25, true)), Some(0.85), true, true, 8.0) },
            Self::ScrapSentinel => brawl(Some((1.25, false)), Some(0.8), true, true, 8.0),
            Self::DefectiveSentinel => brawl(Some((1.2, false)), Some(0.8), true, true, 8.0),
            Self::DerelictAutomaton => brawl(Some((1.15, false)), Some(0.95), true, true, 8.0),
            Self::WardenAndroid => brawl(Some((1.25, false)), Some(0.8), true, true, 16.0),
            Self::LaborerUnit => brawl(Some((1.1, false)), Some(0.85), true, true, 8.0),
            Self::ScoutDrone => brawl(None, Some(0.95), true, true, 8.0),
            Self::CrawlerDrone => brawl(Some((1.25, true)), Some(1.0), true, true, 8.0),
            Self::Fanghorn => brawl(Some((1.3, false)), Some(1.0), true, true, 8.0),
            Self::Frostclaw => brawl(Some((1.25, false)), Some(0.85), true, true, 10.0),
            Self::Glinthawk => Brawl { hunts_players: true, retaliates: true, ..inert() },
            Self::Vulture => Brawl { retaliates: true, ..inert() },
            Self::CyberSteed => brawl(Some((1.2, true)), Some(1.0), false, true, 8.0),
            Self::Waterwing => brawl(Some((1.2, true)), Some(1.0), false, true, 8.0),
            Self::CyberHound => brawl(Some((1.2, true)), Some(1.0), false, true, 8.0),
            Self::Golem => brawl(Some((1.2, true)), None, false, true, 8.0),
            Self::CuratorSentinel => brawl(Some((1.2, false)), Some(0.8), false, true, 8.0),
            Self::Grazer => brawl(Some((1.2, false)), Some(0.9), false, true, 8.0),
            Self::CyberMole => brawl(Some((1.2, true)), Some(1.0), false, true, 8.0),
            Self::CyborgExcavator | Self::CyborgBuilder | Self::CyborgHarvester => brawl(Some((1.15, true)), Some(0.7), false, false, 8.0),
            Self::NomadScavenger | Self::AquiferBeetle => brawl(None, Some(0.8), false, false, 8.0),
            _ => inert(),
        }
    }

    pub const fn is_mount(self) -> bool {
        matches!(self, Self::CyberSteed | Self::Megazord | Self::Excavator | Self::Fanghorn | Self::Glinthawk | Self::Waterwing | Self::Sandboard | Self::Grazer)
    }
}

pub fn prey_noise(sprinting: bool, riding: bool, sneaking: bool, moving: bool, is_player: bool, chunk_vibration: f64, hurt: bool) -> f64 {
    let mut noise = 1.0;
    if sprinting {
        noise += 2.0;
    }
    if riding {
        noise += 2.0;
    }
    if is_player {
        if chunk_vibration >= 20.0 {
            noise += 2.5;
        }
        if sneaking {
            noise *= 0.2;
        } else if moving {
            noise += 1.0;
        }
    } else if moving {
        noise += 1.0;
    }
    if hurt {
        noise += 1.5;
    }
    f64::max(noise, 0.1)
}

pub fn detection_range(sprinting: bool, riding: bool, sneaking: bool, moving: bool, is_player: bool, chunk_vibration: f64) -> f64 {
    if riding || sprinting {
        return 64.0;
    }
    if is_player && chunk_vibration >= 20.0 {
        return 64.0;
    }
    if is_player && sneaking {
        return 8.0;
    }
    if moving { 36.0 } else { 8.0 }
}

pub fn yaw_towards(from: Vec3, to: Vec3) -> f32 {
    ((to.z - from.z).atan2(to.x - from.x).to_degrees() - 90.0) as f32
}

pub fn wrap_degrees(value: f32) -> f32 {
    let mut wrapped = value % 360.0;
    if wrapped >= 180.0 {
        wrapped -= 360.0;
    }
    if wrapped < -180.0 {
        wrapped += 360.0;
    }
    wrapped
}

pub fn turn_towards(current: f32, target: f32, max_step: f32) -> f32 {
    current + wrap_degrees(target - current).clamp(-max_step, max_step)
}

pub fn bite_bounds(center: Vec3, scale: f64) -> Aabb {
    Aabb::new(
        center.x - 4.5 * scale,
        center.y - 2.5 * scale,
        center.z - 4.5 * scale,
        center.x + 4.5 * scale,
        center.y + 3.5 * scale,
        center.z + 4.5 * scale,
    )
}

pub fn bite_launch(impact: Vec3, victim: Vec3, heavy: bool, scale: f64, yaw: f32) -> Vec3 {
    let mut push = victim.subtract(impact);
    if push.x * push.x + push.z * push.z < 0.001 {
        let radians = f64::from(yaw).to_radians();
        push = Vec3::new(-radians.sin(), 0.35, radians.cos());
    } else {
        push = push.normalize();
    }
    let lift = scale.min(1.4);
    if heavy {
        Vec3::new(push.x * 1.8 * scale, 2.2 * lift, push.z * 1.8 * scale)
    } else {
        Vec3::new(push.x * 1.5 * scale, 0.55 * lift, push.z * 1.5 * scale)
    }
}

pub fn apex_phase(health: f32, max_health: f32) -> u8 {
    let share = health / max_health.max(1.0);
    if share <= 0.33 {
        3
    } else if share <= 0.66 {
        2
    } else {
        1
    }
}

pub fn apex_cooldown(phase: u8) -> i32 {
    match phase {
        3 => 100,
        2 => 120,
        _ => 160,
    }
}

pub fn over_density(rank_tight: usize, rank_wide: usize) -> bool {
    rank_tight >= 2 || rank_wide >= 3
}

pub fn radial_falloff(distance: f64, radius: f64) -> f64 {
    if distance > radius { 0.0 } else { 1.0 - distance / radius }
}

pub fn orbit_point(center: Vec3, angle: f64, radius: f64, height: f64) -> Vec3 {
    Vec3::new(center.x + angle.cos() * radius, center.y + height, center.z + angle.sin() * radius)
}

pub fn steer(velocity: Vec3, from: Vec3, to: Vec3, acceleration: f64, drag: f64) -> Vec3 {
    let direction = to.subtract(from);
    let length = direction.length();
    if length < 0.6 {
        return velocity.scale(0.6);
    }
    let added = direction.scale(acceleration / length);
    Vec3::new((velocity.x + added.x) * drag, (velocity.y + added.y) * drag, (velocity.z + added.z) * drag)
}

pub const INPUT_FORWARD: i32 = 1;
pub const INPUT_BACKWARD: i32 = 2;
pub const INPUT_LEFT: i32 = 4;
pub const INPUT_RIGHT: i32 = 8;
pub const INPUT_JUMP: i32 = 16;
pub const INPUT_SPRINT: i32 = 64;

pub fn input_axes(flags: i32, back_factor: f64, strafe_factor: f64) -> (f64, f64) {
    let pressed = |bit: i32| if flags & bit != 0 { 1.0 } else { 0.0 };
    let forward = pressed(INPUT_FORWARD) - pressed(INPUT_BACKWARD) * back_factor;
    let strafe = (pressed(INPUT_LEFT) - pressed(INPUT_RIGHT)) * strafe_factor;
    (forward, strafe)
}

pub fn ground_velocity(yaw: f32, forward: f64, strafe: f64, attribute_speed: f64) -> (f64, f64) {
    let radians = f64::from(yaw).to_radians();
    let blocks_per_tick = attribute_speed * 2.16;
    let length = (forward * forward + strafe * strafe).sqrt().max(1.0);
    let forward = forward / length;
    let strafe = strafe / length;
    (
        (-radians.sin() * forward + radians.cos() * strafe) * blocks_per_tick,
        (radians.cos() * forward + radians.sin() * strafe) * blocks_per_tick,
    )
}

pub fn look_vector(yaw: f32, pitch: f32) -> Vec3 {
    let yaw = f64::from(yaw).to_radians();
    let pitch = f64::from(pitch).to_radians();
    Vec3::new(-yaw.sin() * pitch.cos(), -pitch.sin(), yaw.cos() * pitch.cos())
}

pub fn thrust_velocity(velocity: Vec3, look: Vec3, forward: f64, strafe: f64, speed: f64, drag: f64) -> Vec3 {
    let mut next = velocity.scale(drag);
    if forward > 0.0 {
        next = Vec3::new(next.x + look.x * speed * 0.35, next.y + look.y * speed * 0.35, next.z + look.z * speed * 0.35);
    } else if forward < 0.0 {
        next = Vec3::new(next.x - look.x * speed * 0.15, next.y - look.y * speed * 0.15, next.z - look.z * speed * 0.15);
    }
    if strafe != 0.0 {
        let side = Vec3::new(look.z, 0.0, -look.x).normalize();
        next = Vec3::new(next.x + side.x * strafe * speed * 0.2, next.y, next.z + side.z * strafe * speed * 0.2);
    }
    next
}

pub fn steed_speed(overdrive: bool, on_sand: bool) -> f64 {
    let mut speed = 0.36;
    if overdrive {
        speed += 0.12;
    }
    if on_sand {
        speed += 0.06;
    }
    speed
}

pub fn megazord_speed(overdrive: bool, airborne_flight: bool) -> f64 {
    let mut speed = 0.26 * 1.85;
    if overdrive {
        speed *= 1.35;
    }
    if airborne_flight {
        speed *= 1.5;
    }
    speed
}

pub fn megazord_capacity(overdrive: bool) -> i64 {
    if overdrive { 250_000 } else { 100_000 }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Drop {
    pub item: &'static str,
    pub base: i32,
    pub extra: i32,
    pub percent: i32,
}

const fn drop(item: &'static str, base: i32, extra: i32, percent: i32) -> Drop {
    Drop { item, base, extra, percent }
}

pub fn drop_table(species: Species) -> &'static [Drop] {
    const SANDWORM: &[Drop] = &[drop("sandstorm:sandworm_chitin", 3, 3, 100), drop("sandstorm:sandworm_tooth", 1, 2, 100)];
    const APEX: &[Drop] = &[
        drop("sandstorm:sandworm_chitin", 6, 6, 100),
        drop("sandstorm:sandworm_tooth", 6, 4, 100),
        drop("sandstorm:apex_heart_matrix", 1, 1, 100),
        drop("sandstorm:apex_railgun_harpoon", 1, 1, 100),
        drop("sandstorm:titanium_chitin_composite", 8, 6, 100),
    ];
    const SCORPION: &[Drop] = &[
        drop("sandstorm:scorpion_chitin_plate", 1, 3, 100),
        drop("sandstorm:seismic_scorpion_stinger", 1, 1, 70),
        drop("sandstorm:scrap_metal", 1, 2, 100),
        drop("sandstorm:titanium_chitin_composite", 1, 1, 25),
    ];
    const DEFECTIVE: &[Drop] = &[
        drop("sandstorm:silicon_wafer", 1, 2, 100),
        drop("minecraft:redstone", 2, 4, 100),
        drop("sandstorm:piezo_quartz_shard", 1, 1, 33),
    ];
    const DERELICT: &[Drop] = &[
        drop("sandstorm:scrap_metal", 1, 2, 100),
        drop("sandstorm:salvaged_polymer", 1, 3, 100),
        drop("sandstorm:circuit_board", 1, 1, 35),
    ];
    const WARDEN: &[Drop] = &[
        drop("minecraft:nether_star", 1, 3, 100),
        drop("sandstorm:warden_singularity_core", 1, 1, 100),
        drop("sandstorm:titanium_chitin_composite", 6, 7, 100),
        drop("sandstorm:nano_actuator", 3, 4, 100),
        drop("sandstorm:circuit_board", 3, 4, 100),
    ];
    const LABORER: &[Drop] = &[
        drop("sandstorm:scrap_metal", 2, 3, 100),
        drop("sandstorm:loose_wires", 1, 2, 100),
        drop("sandstorm:raw_silicon", 1, 1, 40),
    ];
    const SCOUT: &[Drop] = &[
        drop("sandstorm:scrap_metal", 1, 2, 100),
        drop("sandstorm:loose_wires", 1, 2, 100),
        drop("sandstorm:salvaged_polymer", 1, 2, 75),
        drop("sandstorm:circuit_board", 1, 1, 25),
    ];
    const CRAWLER: &[Drop] = &[
        drop("sandstorm:scrap_metal", 2, 2, 100),
        drop("sandstorm:loose_wires", 1, 2, 100),
        drop("sandstorm:salvaged_polymer", 1, 2, 75),
        drop("sandstorm:silicon_wafer", 1, 1, 25),
    ];
    const FANGHORN: &[Drop] = &[
        drop("sandstorm:titanium_chitin_composite", 2, 1, 100),
        drop("minecraft:copper_ingot", 2, 1, 100),
        drop("minecraft:iron_ingot", 2, 3, 100),
        drop("sandstorm:electric_component", 1, 1, 40),
    ];
    const FROSTCLAW: &[Drop] = &[
        drop("sandstorm:titanium_chitin_composite", 4, 3, 100),
        drop("minecraft:blue_ice", 2, 3, 100),
        drop("sandstorm:cryo_cell_cooler", 1, 1, 100),
        drop("sandstorm:electric_component", 2, 1, 50),
    ];
    const GLINTHAWK: &[Drop] = &[
        drop("sandstorm:titanium_chitin_composite", 1, 2, 100),
        drop("minecraft:feather", 3, 3, 100),
        drop("sandstorm:advanced_refraction_lens", 1, 1, 100),
        drop("sandstorm:electric_component", 1, 1, 35),
    ];
    const VULTURE: &[Drop] = &[
        drop("sandstorm:carbon_fiber_servo_feather", 1, 3, 100),
        drop("sandstorm:avionics_optical_sensor", 1, 1, 60),
        drop("sandstorm:titanium_chitin_composite", 1, 1, 40),
    ];
    const STEED: &[Drop] = &[
        drop("sandstorm:scrap_metal", 2, 3, 100),
        drop("sandstorm:loose_wires", 1, 2, 100),
        drop("sandstorm:circuit_board", 1, 1, 100),
    ];
    match species {
        Species::Sandworm => SANDWORM,
        Species::ApexSandworm => APEX,
        Species::SeismicScorpion => SCORPION,
        Species::DefectiveSentinel => DEFECTIVE,
        Species::DerelictAutomaton => DERELICT,
        Species::WardenAndroid => WARDEN,
        Species::LaborerUnit => LABORER,
        Species::ScoutDrone => SCOUT,
        Species::CrawlerDrone => CRAWLER,
        Species::Fanghorn => FANGHORN,
        Species::Frostclaw => FROSTCLAW,
        Species::Glinthawk => GLINTHAWK,
        Species::Vulture => VULTURE,
        Species::CyberSteed => STEED,
        _ => &[],
    }
}

pub fn roll_drops(species: Species, random: &mut SplitMix) -> Vec<(&'static str, i32)> {
    drop_table(species)
        .iter()
        .filter_map(|entry| {
            if random.next_int(100) >= entry.percent {
                return None;
            }
            Some((entry.item, entry.base + random.next_int(entry.extra.max(1))))
        })
        .collect()
}

#[cfg(test)]
mod entity_behaviour_rules {
    use super::*;

    fn item_declared(id: &str) -> bool {
        let Some(path) = id.strip_prefix("sandstorm:") else { return true };
        std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("data/sandstorm/horizon/item")
            .join(format!("{path}.json"))
            .exists()
    }

    #[test]
    fn every_species_is_a_declared_entity_type() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("data/sandstorm/horizon/entity_type");
        for species in ALL_SPECIES {
            assert!(dir.join(format!("{}.json", species.path())).exists(), "{}", species.path());
            assert_eq!(Species::from_id(&species.id()), Some(species));
        }
    }

    #[test]
    fn every_loot_item_is_a_declared_item() {
        for species in ALL_SPECIES {
            for entry in drop_table(species) {
                assert!(item_declared(entry.item), "{}", entry.item);
            }
        }
    }

    #[test]
    fn worm_loot_stays_inside_java_ranges() {
        for seed in 0..200 {
            let drops = roll_drops(Species::Sandworm, &mut SplitMix(seed));
            assert!((3..=5).contains(&drops[0].1));
            assert!((1..=2).contains(&drops[1].1));
        }
    }

    #[test]
    fn only_hostiles_hunt_players() {
        for species in [Species::CyberSteed, Species::Megazord, Species::CargoDrone, Species::NomadScavenger, Species::CyborgBuilder] {
            assert!(!species.brawl().hunts_players, "{}", species.path());
        }
        assert!(Species::SeismicScorpion.brawl().hunts_worms);
    }

    #[test]
    fn sneaking_hides_from_the_sandworm() {
        assert_eq!(detection_range(false, false, true, true, true, 0.0), 8.0);
        assert_eq!(detection_range(false, false, false, true, true, 0.0), 36.0);
        assert_eq!(detection_range(false, false, true, false, true, 25.0), 64.0);
        assert!(prey_noise(false, false, true, true, true, 0.0, false) < 1.0);
        assert!(prey_noise(true, false, false, true, true, 0.0, false) > 3.0);
    }

    #[test]
    fn heavy_victims_are_launched_higher_by_the_bite() {
        let light = bite_launch(Vec3::ZERO, Vec3::new(2.0, 0.0, 0.0), false, 1.0, 0.0);
        let heavy = bite_launch(Vec3::ZERO, Vec3::new(2.0, 0.0, 0.0), true, 1.0, 0.0);
        assert!(heavy.y > light.y && heavy.x > light.x);
    }

    #[test]
    fn apex_phases_follow_health_thirds() {
        assert_eq!(apex_phase(600.0, 600.0), 1);
        assert_eq!(apex_phase(396.0, 600.0), 2);
        assert_eq!(apex_phase(198.0, 600.0), 3);
    }

    #[test]
    fn forward_input_moves_along_the_look_yaw() {
        let (forward, strafe) = input_axes(INPUT_FORWARD, 0.35, 0.5);
        let (vx, vz) = ground_velocity(0.0, forward, strafe, 0.36);
        assert!(vx.abs() < 1.0e-9 && vz > 0.7);
        let (forward, strafe) = input_axes(INPUT_BACKWARD, 0.35, 0.5);
        assert!(ground_velocity(0.0, forward, strafe, 0.36).1 < 0.0);
    }

    #[test]
    fn left_input_strafes_to_the_left_of_the_view() {
        let (forward, strafe) = input_axes(INPUT_LEFT, 0.35, 0.5);
        let (vx, _) = ground_velocity(0.0, forward, strafe, 0.36);
        assert!(vx > 0.0);
    }

    #[test]
    fn turning_is_limited_per_tick() {
        assert_eq!(turn_towards(0.0, 90.0, 3.5), 3.5);
        assert_eq!(turn_towards(170.0, -170.0, 30.0), 190.0);
    }

    #[test]
    fn sentinel_density_keeps_two_close_and_three_wide() {
        assert!(!over_density(1, 2));
        assert!(over_density(2, 0));
        assert!(over_density(0, 3));
    }
}
