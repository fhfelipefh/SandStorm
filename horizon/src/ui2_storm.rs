use mod_api::{ClientHost, ParticleKey, ParticleOptions, Registrar};
use std::sync::OnceLock;
use std::sync::atomic::{AtomicU64, Ordering};

const SAND: [([f32; 3], f32); 4] = [
    ([0.769, 0.608, 0.392], 0.45),
    ([0.549, 0.396, 0.220], 0.40),
    ([0.886, 0.769, 0.557], 0.50),
    ([0.353, 0.243, 0.122], 0.35),
];
const ION: [f32; 3] = [0.0, 0.898, 1.0];

static KEYS: OnceLock<[ParticleKey; 2]> = OnceLock::new();
static SEED: AtomicU64 = AtomicU64::new(0x5DEE_CE66D);

fn roll() -> f64 {
    let mut value = SEED.fetch_add(0x9E37_79B9_7F4A_7C15, Ordering::Relaxed);
    value = (value ^ (value >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    value = (value ^ (value >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    ((value ^ (value >> 31)) >> 11) as f64 / (1_u64 << 53) as f64
}

pub fn wind(intensity: f64) -> [f64; 2] {
    [-1.2 - intensity * 0.6, -0.6 - intensity * 0.3]
}

pub fn grain_count(intensity: f64, exposure: f64) -> usize {
    if intensity <= 0.05 || exposure <= 0.02 {
        return 0;
    }
    (((3.0 + intensity * 6.0) * exposure).round() as usize).max(1)
}

pub fn ion_count(intensity: f64) -> usize {
    if intensity < 0.75 { 0 } else { ((intensity - 0.75) * 20.0) as usize + 2 }
}

fn open(host: &dyn ClientHost, at: [f64; 3]) -> bool {
    let Some(level) = host.level("minecraft:overworld") else { return false };
    let pos = at.map(|value| value.floor() as i32);
    level.block(host, pos).is_some_and(|block| block.id(host) == "minecraft:air")
        && level.can_see_sky(host, pos) == Some(true)
}

pub fn client_tick(host: &mut dyn ClientHost, intensity: f64, exposure: f64) {
    let count = grain_count(intensity, exposure);
    if count == 0 {
        return;
    }
    let Some([sand, spark]) = KEYS.get().copied() else { return };
    let Some(player) = host.local_player() else { return };
    let Some([x, y, z]) = player.entity().position(host) else { return };
    let [wind_x, wind_z] = wind(intensity);
    let wind_y = -0.02 - roll() * 0.02;
    for _ in 0..count {
        let angle = roll() * std::f64::consts::TAU;
        let distance = 4.0 + roll() * 18.0;
        let at = [
            x - wind_x * 2.0 + angle.cos() * distance,
            y + (roll() - 0.25) * 5.0,
            z - wind_z * 2.0 + angle.sin() * distance,
        ];
        if !open(host, at) {
            continue;
        }
        let pick = roll();
        let index = if pick < 0.4 { 0 } else if pick < 0.7 { 1 } else if pick < 0.9 { 2 } else { 3 };
        let (color, scale) = SAND[index];
        host.add_particle(&ParticleOptions::dust(sand, color, scale), at, [wind_x, wind_y, wind_z]);
    }
    for _ in 0..ion_count(intensity) {
        let at = [x + (roll() - 0.5) * 18.0, y + roll() * 4.0, z + (roll() - 0.5) * 18.0];
        if !open(host, at) {
            continue;
        }
        let jitter = [(roll() - 0.5) * 0.8, (roll() - 0.5) * 0.4, (roll() - 0.5) * 0.8];
        host.add_particle(&ParticleOptions::simple(spark), at, jitter);
        if roll() < 0.35 {
            let velocity = [wind_x * 1.4, wind_y, wind_z * 1.4];
            host.add_particle(&ParticleOptions::dust(sand, ION, 0.65), at, velocity);
        }
    }
}

pub fn register(r: &mut dyn Registrar) {
    let _ = KEYS.set([r.particle_key("minecraft:dust"), r.particle_key("minecraft:electric_spark")]);
}

#[cfg(test)]
mod ui2_storm_rules {
    use super::*;

    #[test]
    fn particle_counts_follow_the_java_formulas() {
        assert_eq!(grain_count(1.0, 1.0), 9);
        assert_eq!(grain_count(0.04, 1.0), 0);
        assert_eq!(grain_count(1.0, 0.0), 0);
        assert_eq!(ion_count(0.5), 0);
        assert_eq!(ion_count(1.0), 7);
        assert!((0..100).all(|_| (0.0..1.0).contains(&roll())));
    }
}
