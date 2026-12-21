use mod_api::{BlockKey, ChunkAccess, ChunkGenerator, VanillaStages};

pub const BASE_HEIGHT: i32 = 70;
pub const SAND_DEPTH: i32 = 4;
pub const SANDSTONE_DEPTH: i32 = 8;
pub const BEDROCK_LAYERS: i32 = 5;
pub const DEEPSLATE_TOP: i32 = 0;

fn lattice(seed: i64, x: i32, z: i32) -> f64 {
    let mut h = (seed as u64) ^ ((x as u32 as u64) << 32 | z as u32 as u64);
    h ^= h >> 33;
    h = h.wrapping_mul(0xff51afd7ed558ccd);
    h ^= h >> 33;
    h = h.wrapping_mul(0xc4ceb9fe1a85ec53);
    h ^= h >> 33;
    (h >> 11) as f64 / (1u64 << 53) as f64
}

fn smooth(t: f64) -> f64 {
    t * t * (3.0 - 2.0 * t)
}

pub fn value_noise(seed: i64, x: f64, z: f64) -> f64 {
    let (x0, z0) = (x.floor() as i32, z.floor() as i32);
    let (fx, fz) = (smooth(x - x0 as f64), smooth(z - z0 as f64));
    let a = lattice(seed, x0, z0);
    let b = lattice(seed, x0 + 1, z0);
    let c = lattice(seed, x0, z0 + 1);
    let d = lattice(seed, x0 + 1, z0 + 1);
    let top = a + (b - a) * fx;
    let bottom = c + (d - c) * fx;
    top + (bottom - top) * fz
}

pub fn dune_height(seed: i64, x: i32, z: i32) -> i32 {
    let (fx, fz) = (x as f64, z as f64);
    let broad = value_noise(seed, fx / 96.0, fz / 96.0) * 22.0;
    let dunes = value_noise(seed ^ 0x51, fx / 34.0, fz / 22.0) * 9.0;
    let ripples = value_noise(seed ^ 0xA3, fx / 11.0, fz / 9.0) * 3.0;
    BASE_HEIGHT - 12 + (broad + dunes + ripples) as i32
}

pub struct DesertPlanet {
    pub sand: BlockKey,
    pub sandstone: BlockKey,
    pub stone: BlockKey,
    pub deepslate: BlockKey,
    pub bedrock: BlockKey,
}

pub fn layer_for(y: i32, surface: i32, min_y: i32) -> Layer {
    if y < min_y + BEDROCK_LAYERS && (y - min_y) < (BEDROCK_LAYERS - 1) {
        Layer::Bedrock
    } else if y > surface - SAND_DEPTH {
        Layer::Sand
    } else if y > surface - SAND_DEPTH - SANDSTONE_DEPTH {
        Layer::Sandstone
    } else if y < DEEPSLATE_TOP {
        Layer::Deepslate
    } else {
        Layer::Stone
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Layer {
    Sand,
    Sandstone,
    Stone,
    Deepslate,
    Bedrock,
}

impl ChunkGenerator for DesertPlanet {
    fn build_terrain(&self, chunk: &mut dyn ChunkAccess) {
        let pos = chunk.pos();
        let seed = chunk.seed();
        let min_y = chunk.min_y();
        let top = min_y + chunk.height() - 1;
        let states = [
            chunk.state(self.sand),
            chunk.state(self.sandstone),
            chunk.state(self.stone),
            chunk.state(self.deepslate),
            chunk.state(self.bedrock),
        ];
        for dx in 0..16 {
            for dz in 0..16 {
                let (x, z) = (pos.x * 16 + dx, pos.z * 16 + dz);
                let surface = dune_height(seed, x, z).min(top);
                for y in min_y..=surface {
                    let state = match layer_for(y, surface, min_y) {
                        Layer::Sand => states[0],
                        Layer::Sandstone => states[1],
                        Layer::Stone => states[2],
                        Layer::Deepslate => states[3],
                        Layer::Bedrock => states[4],
                    };
                    chunk.set_block([x, y, z], state);
                }
            }
        }
    }

    fn vanilla_stages(&self) -> VanillaStages {
        VanillaStages { surface: false, carvers: true, structures: false, features: true }
    }
}

#[cfg(test)]
mod desert_planet_rules {
    use super::*;

    #[test]
    fn height_is_deterministic_per_seed_and_column() {
        assert_eq!(dune_height(5, 100, -40), dune_height(5, 100, -40));
        assert_ne!((0..64).map(|i| dune_height(5, i * 7, i * 3)).collect::<std::collections::HashSet<_>>().len(), 1);
    }

    #[test]
    fn height_stays_in_a_plausible_band() {
        for i in -200..200 {
            let h = dune_height(42, i * 13, i * 29);
            assert!((55..=95).contains(&h), "{h}");
        }
    }

    #[test]
    fn layers_run_sand_sandstone_stone_deepslate_bedrock() {
        assert_eq!(layer_for(80, 80, -64), Layer::Sand);
        assert_eq!(layer_for(74, 80, -64), Layer::Sandstone);
        assert_eq!(layer_for(40, 80, -64), Layer::Stone);
        assert_eq!(layer_for(-20, 80, -64), Layer::Deepslate);
        assert_eq!(layer_for(-64, 80, -64), Layer::Bedrock);
    }
}
