use crate::proc_common::{
    ItemSet, Machine, center, container, declare, fits, item_id, level_in_place, particles, put, read_int, read_tank,
    shrink, sound, write_int, write_tank,
};
use crate::ui2_canvas::{CYAN, Canvas, MUTED, compact, panel_screen, tr, trf};
use crate::ui2_views::View;
use crate::ui_layout::{self, contains};
use mod_api::item::containers::ModBlockEntityFields as Fields;
use mod_api::{ClientHost, ItemKey, ModFluidTanks, Registrar, Screen, ServerHost};

const NAME: &str = "cryo_revival_vat";
pub const MAX_PROGRESS: i32 = 100;
pub const MAX_FLUID: i32 = 4000;
pub const FLUID_PER_CRAFT: i32 = 250;
const WATER: &str = "minecraft:water";
const PERMAFROST: &str = "sandstorm:brittle_permafrost";
const ICE_SPIKE: &str = "sandstorm:subglacial_ice_spike";
const SALT: &str = "sandstorm:mineral_salt";
const AMBER: &str = "sandstorm:fossilized_amber";
const XENO: &str = "sandstorm:xeno_grass_seeds";
const SEEDS: [&str; 4] =
    ["minecraft:wheat_seeds", "minecraft:melon_seeds", "minecraft:pumpkin_seeds", "minecraft:beetroot_seeds"];
const SAMPLES: [&str; 7] = [
    AMBER, XENO, "minecraft:wheat_seeds", "minecraft:melon_seeds", "minecraft:pumpkin_seeds",
    "minecraft:beetroot_seeds", ICE_SPIKE,
];
const COOLANTS: [&str; 4] = [PERMAFROST, ICE_SPIKE, SALT, "minecraft:water_bucket"];
const SLOTS: [[f32; 2]; 3] = [[38.0, 35.0], [76.0, 55.0], [132.0, 35.0]];
const TANK: [f32; 4] = [12.0, 20.0, 16.0, 48.0];
const PROGRESS: [f32; 4] = [58.0, 36.0, 68.0, 14.0];

pub fn output(sample: &str) -> Option<(&'static str, u32)> {
    Some(match sample {
        AMBER => ("sandstorm:bio_neural_core", 1),
        XENO => ("sandstorm:cryo_trehalose_cell", 1),
        ICE_SPIKE => ("sandstorm:bio_coolant_canister", 1),
        seed if SEEDS.contains(&seed) => (XENO, 2),
        _ => return None,
    })
}

pub fn solid_cools(sample: &str, coolant: &str) -> bool {
    match sample {
        AMBER => coolant == PERMAFROST || coolant == ICE_SPIKE,
        ICE_SPIKE => coolant == SALT,
        sample if sample == XENO || SEEDS.contains(&sample) => coolant == PERMAFROST || coolant == SALT,
        _ => false,
    }
}

struct Vat {
    samples: ItemSet,
    coolants: ItemSet,
}

impl Machine for Vat {
    fn name(&self) -> &'static str {
        NAME
    }

    fn admits(&self, slot: usize, item: ItemKey) -> Option<bool> {
        Some(match slot {
            0 => self.samples.contains(item),
            1 => self.coolants.contains(item),
            _ => false,
        })
    }

    fn tick(&self, host: &mut dyn ServerHost, pos: [i32; 3], fields: &mut Fields) {
        if fields.items.len() < 3 {
            return;
        }
        let Some(level) = level_in_place(host) else { return };
        let now = level.game_time(host).unwrap_or(0);
        let mut fluid = read_tank(&fields.nbt).min(MAX_FLUID);
        if item_id(host, &fields.items[1]) == "minecraft:water_bucket" && fluid + 1000 <= MAX_FLUID {
            fluid += 1000;
            shrink(&mut fields.items[1]);
            put(host, &mut fields.items[1], "minecraft:bucket", 1);
        }
        let sample = item_id(host, &fields.items[0]);
        let coolant = item_id(host, &fields.items[1]);
        let liquid = fluid >= FLUID_PER_CRAFT;
        let cooled = liquid || solid_cools(&sample, &coolant);
        let product = output(&sample);
        let room = product.is_some_and(|(id, amount)| fits(host, &fields.items[2], id, amount));
        let mut progress = read_int(&fields.nbt, "progress");
        if let (Some((id, amount)), true, true) = (product, cooled, room) {
            progress += 1;
            if now % 10 == 0 {
                particles(host, level, "minecraft:snowflake", center(pos, 0.85), [0.2, 0.1, 0.2], 0.01, 2);
            }
            if progress >= MAX_PROGRESS {
                progress = 0;
                shrink(&mut fields.items[0]);
                if matches!(coolant.as_str(), PERMAFROST | ICE_SPIKE | SALT) {
                    shrink(&mut fields.items[1]);
                } else if liquid {
                    fluid -= FLUID_PER_CRAFT;
                }
                put(host, &mut fields.items[2], id, amount);
                sound(host, level, "minecraft:block.brewing_stand.brew", pos, 0.9, 1.2);
                sound(host, level, "minecraft:entity.experience_orb.pickup", pos, 0.7, 1.5);
                particles(host, level, "minecraft:happy_villager", center(pos, 0.9), [0.25, 0.15, 0.25], 0.05, 6);
            }
        } else {
            progress = 0;
        }
        let status = if progress > 0 {
            1
        } else if product.is_some() && !room {
            3
        } else if !sample.is_empty() && !cooled {
            2
        } else {
            0
        };
        let cold = fluid >= FLUID_PER_CRAFT || COOLANTS.contains(&item_id(host, &fields.items[1]).as_str());
        write_int(&mut fields.nbt, "progress", progress);
        write_tank(&mut fields.nbt, WATER, fluid);
        fields.data = vec![progress, fluid, status, if cold { -196 } else { 24 }];
    }
}

pub struct CryoView;

impl View for CryoView {
    fn screen(&self) -> Screen {
        let mut slots: Vec<Option<[f32; 2]>> = SLOTS.map(Some).to_vec();
        slots.resize(5, None);
        panel_screen(176.0, 166.0, Some([8.0, 84.0]), slots)
    }

    fn draw(&self, host: &dyn ClientHost, canvas: &mut Canvas<'_>, data: &[i32]) {
        let value = |index: usize| data.get(index).copied().unwrap_or(0);
        let [progress, fluid, status, temperature] = [value(0), value(1), value(2), value(3)];
        let key = |name: &str| format!("gui.sandstorm.cryo_revival_vat.{name}");
        canvas.chassis(176.0, 166.0);
        canvas.fit(&tr(host, "block.sandstorm.cryo_revival_vat"), [10.0, 6.0], 156.0, 0xFFBA_E6FD);
        canvas.fit(&tr(host, "container.inventory"), [8.0, 74.0], 30.0, MUTED);
        for at in SLOTS {
            canvas.slot(at, 0xFF02_84C7);
        }
        canvas.inventory([8.0, 84.0]);
        canvas.column(TANK, i64::from(fluid), i64::from(MAX_FLUID), 0xFF00_B0FF);
        canvas.bar(PROGRESS, i64::from(progress), i64::from(MAX_PROGRESS), CYAN);
        canvas.fit(&tr(host, "gui.sandstorm.hz.cryo.sample"), [34.0, 23.0], 28.0, 0xFF7D_D3FC);
        canvas.fit(&tr(host, "gui.sandstorm.hz.cryo.coolant"), [96.0, 59.0], 30.0, 0xFF38_BDF8);
        canvas.fit(&tr(host, "gui.sandstorm.hz.cryo.product"), [128.0, 23.0], 30.0, 0xFF34_D399);
        let percent = if progress > 0 { format!("{progress}%") } else { tr(host, "gui.sandstorm.hz.cryo.idle") };
        canvas.fit(&percent, [84.0, 24.0], 26.0, 0xFFBA_E6FD);
        let (text, color) = match status {
            1 => (trf(host, &key("status_incubating"), &[progress.to_string()]), 0xFF38_BDF8),
            2 => (tr(host, &key("status_need_coolant")), 0xFFF5_9E0B),
            3 => (tr(host, &key("status_ready")), 0xFF10_B981),
            _ => (tr(host, &key("status_idle")), 0xFF94_A3B8),
        };
        canvas.fit(&text, [42.0, 73.0], 126.0, color);
        let temperature = trf(host, &key("temp"), &[temperature.to_string()]);
        canvas.fit(&temperature, [8.0, 10.0 + TANK[3] + 12.0], 24.0, 0xFFE0_F2FE);
    }

    fn click(&self, _: &[i32], _: [f32; 2]) -> Option<i32> {
        None
    }

    fn tooltip(&self, host: &dyn ClientHost, data: &[i32], at: [f32; 2]) -> Vec<String> {
        let key = |name: &str| tr(host, &format!("gui.sandstorm.hz.cryo.{name}"));
        if contains(TANK, at) {
            let fluid = data.get(1).copied().unwrap_or(0);
            let args = [compact(i64::from(fluid)), compact(i64::from(MAX_FLUID))];
            vec![trf(host, "gui.sandstorm.cryo_revival_vat.coolant_tank", &args), key("pipes"), key("consumption")]
        } else if contains(PROGRESS, at) {
            ["chamber", "amber", "xeno", "seeds", "ice"].map(key).to_vec()
        } else {
            Vec::new()
        }
    }
}

pub fn register(r: &mut dyn Registrar) {
    container(r, NAME, 5, ui_layout::MACHINE5, &[2], &[0], &[0, 1], &[0, 1], &[2]);
    let block = r.block_key("sandstorm:cryo_revival_vat");
    let mut tanks = ModFluidTanks::default();
    tanks.tanks = vec![MAX_FLUID];
    tanks.faces = std::array::from_fn(|_| vec![0]);
    tanks.inputs = vec![0];
    tanks.outputs = Vec::new();
    tanks.filters = vec![vec![WATER.to_owned()]];
    r.block_fluids(&block, tanks);
    let vat = Vat { samples: ItemSet::new(r, &SAMPLES), coolants: ItemSet::new(r, &COOLANTS) };
    declare(r, Box::new(vat));
}

#[cfg(test)]
mod ui2_cryo_rules {
    use super::*;

    #[test]
    fn every_sample_has_a_product_and_coolants_follow_the_java_table() {
        for sample in SAMPLES {
            assert!(output(sample).is_some(), "{sample}");
        }
        assert_eq!(output("minecraft:stick"), None);
        assert!(solid_cools(AMBER, ICE_SPIKE) && !solid_cools(AMBER, SALT));
        assert!(solid_cools(XENO, SALT) && !solid_cools(ICE_SPIKE, PERMAFROST));
    }
}
