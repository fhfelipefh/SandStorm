use crate::ent2_workers;
use crate::entity_world::{load, species_of, store};
use crate::gap3_common::{self as common, frame, publish, value};
use crate::gap_defense::recharge;
use crate::machine::fuel_energy;
use crate::proc_common::{
    ItemSet, Machine, NEIGHBORS, center, container, declare, item_id, level_in_place, offset, particles,
    read_int, read_int_or, read_tank, shrink, sound, write_int, write_tank,
};
use crate::ui2_canvas::{CYAN, Canvas, LINE, MUTED, WHITE, compact, panel_screen, tr, trf};
use crate::ui2_views::View;
use crate::ui_layout::{self as layout, contains};
use mod_api::item::containers::ModBlockEntityFields as Fields;
use mod_api::{
    ClientHost, Direction, ITEMS, ItemKey, ItemResource, ItemStack, LevelRef, ModFluidTanks, Registrar,
    HostTransaction, Screen, ServerHost, Tag,
};

const POD: &str = "bio_regeneration_pod";
const VAT: &str = "cyborg_incubator_vat";
const DOCK: &str = "cyborg_docking_station";
const WATER: &str = "minecraft:water";
const POD_ENERGY: i32 = 10_000;
const POD_COST: i32 = 20;
const POD_FLUID: i32 = 4_000;
const VAT_ENERGY: i32 = 25_000;
const VAT_COST: i32 = 25;
const VAT_FLUID: i32 = 8_000;
const VAT_PROGRESS: i32 = 200;
const DOCK_ENERGY: i32 = 50_000;

const POD_SLOTS: [[f32; 2]; 4] = [[26.0, 35.0], [50.0, 35.0], [8.0, 53.0], [134.0, 35.0]];
const VAT_SLOTS: [[f32; 2]; 6] = [[52.0, 24.0], [52.0, 46.0], [72.0, 24.0], [72.0, 46.0], [26.0, 35.0], [150.0, 35.0]];
const POD_MONITOR: [f32; 4] = [72.0, 24.0, 56.0, 34.0];
const POD_TANK: [f32; 4] = [154.0, 17.0, 14.0, 52.0];
const VAT_TANK: [f32; 4] = [10.0, 20.0, 12.0, 48.0];
const VAT_CHAMBER: [f32; 4] = [96.0, 20.0, 46.0, 48.0];
const DOCK_BAR: [f32; 4] = [8.0, 21.0, 160.0, 10.0];
const DOCK_CYBORG: [f32; 4] = [12.0, 50.0, 92.0, 10.0];
const DOCK_INTEGRITY: [f32; 4] = [12.0, 63.0, 92.0, 10.0];
const DOCK_BUTTON: [f32; 4] = [108.0, 50.0, 56.0, 24.0];

fn take_energy(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3], fields: &mut Fields, slot: usize, capacity: i32) -> i32 {
    let mut energy = recharge(host, level, pos, read_int(&fields.nbt, "energy"), capacity);
    if let Some(battery) = fields.items.get_mut(slot) {
        let gain = fuel_energy(&item_id(host, battery));
        if gain > 0 && energy + gain <= capacity {
            energy += gain;
            shrink(battery);
        }
    }
    energy
}

fn make(host: &dyn ServerHost, id: &str) -> Option<ItemStack> {
    crate::sys_util::stack_of(host, id, 1)
}

pub fn heal_amount(stabilizer: &str) -> Option<f32> {
    match stabilizer {
        "sandstorm:chitosan_extract" | "sandstorm:biofoam_cartridge" => Some(5.0),
        "sandstorm:trehalose_sugar" | "sandstorm:radioprotective_melanin" => Some(4.0),
        _ => None,
    }
}

fn refill(host: &dyn ServerHost, fields: &mut Fields, fluid: &mut i32) {
    if *fluid >= POD_FLUID || fields.items.len() < 4 {
        return;
    }
    let water = item_id(host, &fields.items[0]);
    let returned = match water.as_str() {
        "minecraft:water_bucket" => "minecraft:bucket",
        "sandstorm:potable_water_bottle" | "sandstorm:brackish_water_bottle" | "minecraft:potion" => "minecraft:glass_bottle",
        _ => return,
    };
    let Some(mut bottle) = make(host, returned) else { return };
    match &fields.items[3] {
        None => {}
        Some(held) if held.is_stackable_with(&bottle) && held.count() < host.max_stack_size(held.item()).unwrap_or(64) => {
            bottle = held.clone();
            if bottle.grow(1).is_err() {
                return;
            }
        }
        Some(_) => return,
    }
    shrink(&mut fields.items[0]);
    fields.items[3] = Some(bottle);
    *fluid = (*fluid + 1000).min(POD_FLUID);
}

struct Pod {
    water: ItemSet,
    fuels: ItemSet,
}

impl Machine for Pod {
    fn name(&self) -> &'static str {
        POD
    }

    fn admits(&self, slot: usize, item: ItemKey) -> Option<bool> {
        match slot {
            0 => Some(self.water.contains(item)),
            2 => Some(self.fuels.contains(item)),
            3 => Some(false),
            _ => None,
        }
    }

    fn tick(&self, host: &mut dyn ServerHost, pos: [i32; 3], fields: &mut Fields) {
        if fields.items.len() < 4 {
            return;
        }
        let Some(level) = level_in_place(host) else { return };
        let mut energy = take_energy(host, level, pos, fields, 2, POD_ENERGY);
        let mut fluid = read_tank(&fields.nbt);
        let mut progress = read_int(&fields.nbt, "progress");
        let occupied_before = common::flag(&fields.nbt, "Occupied");
        if occupied_before || (fluid < POD_FLUID && fields.items[0].is_some()) {
            if energy >= POD_COST {
                energy -= POD_COST;
                progress += 1;
                if progress >= 100 {
                    progress = 0;
                    refill(host, fields, &mut fluid);
                }
            }
        } else {
            progress = (progress - 2).max(0);
        }
        refill(host, fields, &mut fluid);

        let (low, high) = common::around(pos, 0.6);
        let (inner_low, inner_high) = common::around(pos, 0.0);
        let inside: Vec<u32> =
            common::players_in(host, level, inner_low, inner_high).iter().map(|found| found.0.id()).collect();
        let patient = common::players_in(host, level, low, high)
            .into_iter()
            .find(|(entity, _, _)| entity.vehicle(host).is_some() || inside.contains(&entity.id()));
        let occupied = patient.is_some();
        if occupied != occupied_before {
            write_int(&mut fields.nbt, "Occupied", i32::from(occupied));
            crate::block_interact::set_property(host, level, pos, "occupied", if occupied { "true" } else { "false" });
        }
        let (mut percent, mut rate, mut timer) = (100, 72, 0);
        if let Some((entity, living, player)) = patient {
            let health = living.health(host).unwrap_or(0.0);
            let ratio = health / living.max_health(host).unwrap_or(20.0).max(1.0);
            percent = ((ratio * 100.0) as i32).max(1);
            rate = 60 + ((1.0 - ratio) * 50.0) as i32;
            timer = read_int(&fields.nbt, "healTimer") + 1;
            if timer >= 10 {
                timer = 0;
                if energy >= POD_COST {
                    energy -= POD_COST;
                    let held = item_id(host, &fields.items[1]);
                    let amount = heal_amount(&held);
                    if amount.is_some() {
                        shrink(&mut fields.items[1]);
                    }
                    living.heal(host, amount.unwrap_or(2.5));
                    entity.clear_fire(host);
                    let air = entity.max_air_supply(host).unwrap_or(300);
                    entity.set_air_supply(host, air);
                    for effect in ["poison", "wither", "slowness", "nausea", "blindness", "hunger", "weakness"] {
                        crate::event_world::remove_effect(host, entity, &format!("minecraft:{effect}"));
                    }
                    if player.needs_food(host) == Some(true) {
                        crate::item_fx::effect(host, living, "saturation", 1, 0);
                    }
                    crate::event_suit::set_charge(host, player, 50_000, 37.0);
                    fluid = (fluid - 20).max(0);
                    if level.game_time(host).unwrap_or(0) % 3 == 0 {
                        sound(host, level, "minecraft:block.brewing_stand.brew", pos, 0.5, 1.2);
                    }
                }
            }
        }
        write_int(&mut fields.nbt, "healTimer", timer);
        write_int(&mut fields.nbt, "healthPercent", percent);
        write_int(&mut fields.nbt, "heartRate", rate);
        write_int(&mut fields.nbt, "energy", energy);
        write_int(&mut fields.nbt, "progress", progress);
        write_tank(&mut fields.nbt, WATER, fluid);
        fields.data = publish(&[i64::from(energy), i64::from(fluid), i64::from(occupied), i64::from(rate), i64::from(percent)]);
    }
}

pub struct PodView;

impl View for PodView {
    fn screen(&self) -> Screen {
        panel_screen(176.0, 166.0, Some(common::INVENTORY), POD_SLOTS.map(Some).to_vec())
    }

    fn draw(&self, host: &dyn ClientHost, canvas: &mut Canvas<'_>, data: &[i32]) {
        let occupied = value(data, 2) != 0;
        frame(canvas);
        canvas.fit(&tr(host, "container.sandstorm.bio_regeneration_pod"), [8.0, 5.0], 140.0, CYAN);
        common::slots(canvas, &POD_SLOTS.map(Some));
        canvas.fill(POD_MONITOR, 0xF003_120A);
        canvas.outline(POD_MONITOR, 0xFF00_E676);
        let top = if occupied { format!("{}%", value(data, 4)) } else { "LIVRE".to_owned() };
        canvas.centered(&top, [100.0, 26.0], 52.0, 0xFF00_E676);
        canvas.centered(&format!("{} BPM", value(data, 3)), [100.0, 47.0], 52.0, 0xFF00_E676);
        canvas.column(POD_TANK, value(data, 1), i64::from(POD_FLUID), 0xFF00_B0FF);
        canvas.fit(&tr(host, "container.inventory"), [8.0, 74.0], 140.0, MUTED);
        canvas.inventory(common::INVENTORY);
    }

    fn click(&self, _: &[i32], _: [f32; 2]) -> Option<i32> {
        None
    }

    fn tooltip(&self, host: &dyn ClientHost, data: &[i32], at: [f32; 2]) -> Vec<String> {
        if !contains(POD_TANK, at) {
            return Vec::new();
        }
        let args = [value(data, 1).to_string(), POD_FLUID.to_string()];
        vec![trf(host, "tooltip.sandstorm.fluid_tank_storage", &args)]
    }
}

pub fn gestation_stage(chassis: &str, myomer: &str, neural: &str, coolant: &str) -> i32 {
    let parts = [
        chassis == "sandstorm:biomechanical_chassis_frame",
        myomer == "sandstorm:synthetic_myomer_bundle",
        neural == "sandstorm:bio_neural_core",
        matches!(coolant, "sandstorm:bio_coolant_canister" | "sandstorm:osmolyte_glycerol"),
    ];
    parts.iter().take_while(|present| **present).count() as i32
}

struct Vat {
    chassis: ItemSet,
    myomer: ItemSet,
    neural: ItemSet,
    coolant: ItemSet,
    fuels: ItemSet,
}

fn stage_of(host: &dyn ServerHost, fields: &Fields) -> i32 {
    let ids: [String; 4] = std::array::from_fn(|slot| item_id(host, &fields.items[slot]));
    gestation_stage(&ids[0], &ids[1], &ids[2], &ids[3])
}

fn can_gestate(host: &dyn ServerHost, fields: &Fields, fluid: i32, energy: i32) -> bool {
    stage_of(host, fields) >= 4
        && fluid >= 1000
        && energy >= VAT_COST
        && fields.items[5].as_ref().is_none_or(|held| {
            item_id(host, &fields.items[5]) == "sandstorm:assembled_cyborg_frame"
                && held.count() < host.max_stack_size(held.item()).unwrap_or(64)
        })
}

impl Machine for Vat {
    fn name(&self) -> &'static str {
        VAT
    }

    fn admits(&self, slot: usize, item: ItemKey) -> Option<bool> {
        match slot {
            0 => Some(self.chassis.contains(item)),
            1 => Some(self.myomer.contains(item)),
            2 => Some(self.neural.contains(item)),
            3 => Some(self.coolant.contains(item)),
            4 => Some(self.fuels.contains(item)),
            _ => Some(false),
        }
    }

    fn tick(&self, host: &mut dyn ServerHost, pos: [i32; 3], fields: &mut Fields) {
        if fields.items.len() < 6 {
            return;
        }
        let Some(level) = level_in_place(host) else { return };
        let mut fluid = read_tank(&fields.nbt);
        let (gain, returned) = match item_id(host, &fields.items[3]).as_str() {
            "minecraft:water_bucket" => (1000, "minecraft:bucket"),
            "sandstorm:potable_water_bottle" => (250, "minecraft:glass_bottle"),
            _ => (0, ""),
        };
        if gain > 0 && fluid + gain <= VAT_FLUID {
            fluid += gain;
            fields.items[3] = make(host, returned);
        }
        let mut energy = take_energy(host, level, pos, fields, 4, VAT_ENERGY);
        let mut progress = read_int(&fields.nbt, "progress");
        if can_gestate(host, fields, fluid, energy) {
            energy -= VAT_COST;
            progress += 1;
            if progress >= VAT_PROGRESS {
                progress = 0;
                if can_gestate(host, fields, fluid, energy) {
                    for slot in 0..4 {
                        shrink(&mut fields.items[slot]);
                    }
                    fluid = (fluid - 1000).max(0);
                    match &mut fields.items[5] {
                        Some(held) => {
                            let _ = held.grow(1);
                        }
                        None => fields.items[5] = make(host, "sandstorm:assembled_cyborg_frame"),
                    }
                }
                sound(host, level, "minecraft:block.beacon.activate", pos, 1.0, 1.2);
                sound(host, level, "minecraft:entity.iron_golem.repair", pos, 0.8, 1.1);
                particles(host, level, "minecraft:electric_spark", center(pos, 1.0), [0.3, 0.25, 0.3], 0.05, 15);
                particles(host, level, "minecraft:happy_villager", center(pos, 0.9), [0.25, 0.2, 0.25], 0.02, 8);
            }
        } else {
            progress = (progress - 2).max(0);
        }
        let stage = stage_of(host, fields);
        let active = can_gestate(host, fields, fluid, energy);
        let sync = if active {
            95 + (f64::from(progress) / f64::from(VAT_PROGRESS) * 5.0) as i32
        } else if stage > 0 {
            90 + stage
        } else {
            0
        };
        for (key, wanted) in [("powered", active.to_string()), ("stage", stage.to_string())] {
            if level.block_property(host, pos, key).is_some_and(|current| current != wanted) {
                crate::block_interact::set_property(host, level, pos, key, &wanted);
            }
        }
        write_int(&mut fields.nbt, "CurrentStage", stage);
        write_int(&mut fields.nbt, "TissueCompatibility", sync);
        write_int(&mut fields.nbt, "energy", energy);
        write_int(&mut fields.nbt, "progress", progress);
        write_tank(&mut fields.nbt, WATER, fluid);
        fields.data = publish(&[progress, energy, fluid, stage, sync].map(i64::from));
    }
}

pub struct VatView;

impl View for VatView {
    fn screen(&self) -> Screen {
        panel_screen(176.0, 166.0, Some(common::INVENTORY), VAT_SLOTS.map(Some).to_vec())
    }

    fn draw(&self, host: &dyn ClientHost, canvas: &mut Canvas<'_>, data: &[i32]) {
        frame(canvas);
        canvas.fit(&tr(host, "container.sandstorm.cyborg_incubator_vat"), [24.0, 5.0], 140.0, CYAN);
        common::slots(canvas, &VAT_SLOTS.map(Some));
        canvas.column(VAT_TANK, value(data, 2), i64::from(VAT_FLUID), 0xFF00_B4D8);
        canvas.fill(VAT_CHAMBER, 0xF003_111A);
        canvas.outline(VAT_CHAMBER, 0xFF00_B4D8);
        canvas.centered(&format!("{}/4", value(data, 3)), [119.0, 22.0], 42.0, CYAN);
        canvas.centered(&format!("{}%", value(data, 4)), [119.0, 56.0], 42.0, WHITE);
        canvas.bar([98.0, 64.0, 42.0, 2.0], value(data, 0), i64::from(VAT_PROGRESS), CYAN);
        canvas.fit(&tr(host, "container.inventory"), [8.0, 74.0], 140.0, MUTED);
        canvas.inventory(common::INVENTORY);
    }

    fn click(&self, _: &[i32], _: [f32; 2]) -> Option<i32> {
        None
    }

    fn tooltip(&self, host: &dyn ClientHost, data: &[i32], at: [f32; 2]) -> Vec<String> {
        if contains(VAT_TANK, at) {
            let args = [value(data, 2).to_string(), VAT_FLUID.to_string()];
            vec![trf(host, "tooltip.sandstorm.fluid_tank_storage", &args)]
        } else if contains(VAT_CHAMBER, at) {
            vec![
                tr(host, &format!("tooltip.sandstorm.cyborg_incubator.stage_{}", value(data, 3).clamp(0, 4))),
                trf(host, "tooltip.sandstorm.cyborg_incubator.sync", &[value(data, 4).to_string()]),
            ]
        } else {
            Vec::new()
        }
    }
}

fn unload(host: &mut dyn ServerHost, level: LevelRef, dock: [i32; 3], entity: mod_api::EntityRef) {
    let Some(mut memory) = load(host, entity) else { return };
    let mut held = ent2_workers::bag(host, &memory);
    if held.is_empty() {
        return;
    }
    for (step, direction) in NEIGHBORS {
        if direction == Direction::Up {
            continue;
        }
        let pos = offset(dock, step);
        if level.has_item_capability(host, pos, None) != Some(true) {
            continue;
        }
        let Some(target) = level.capability(host, &ITEMS, pos, None) else { continue };
        held.retain_mut(|stack| {
            let resource = ItemResource::of(stack);
            let count = stack.count();
            let moved = host.transaction(|host, tx| {
                let mut moved = 0;
                for slot in 0..target.size(host) {
                    if moved == count {
                        break;
                    }
                    moved += target.insert(host, tx, slot, &resource, count - moved);
                }
                Ok::<u32, ()>(moved)
            });
            let left = count - moved.unwrap_or(0).min(count);
            left > 0 && stack.set_count(left).is_ok()
        });
    }
    ent2_workers::keep_bag(host, &mut memory, &held);
    store(host, entity, memory);
}

struct Dock;

impl Dock {
    fn occupy(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3], occupied: bool) {
        let state = if occupied { "true" } else { "false" };
        crate::block_interact::set_property(host, level, pos, "occupied", state);
        crate::block_interact::set_property(host, level, pos, "charging", state);
    }

    fn release(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3], fields: &mut Fields) {
        fields.nbt.insert("dockedUUID".into(), Tag::String("".into()));
        Self::occupy(host, level, pos, false);
    }
}

impl Machine for Dock {
    fn name(&self) -> &'static str {
        DOCK
    }

    fn admits(&self, _: usize, _: ItemKey) -> Option<bool> {
        Some(false)
    }

    fn buttons(&self) -> &'static [&'static str] {
        &["undock"]
    }

    fn press(&self, _: usize, fields: &mut Fields) {
        write_int(&mut fields.nbt, "forceUndock", 1);
    }

    fn tick(&self, host: &mut dyn ServerHost, pos: [i32; 3], fields: &mut Fields) {
        let Some(level) = level_in_place(host) else { return };
        let ticks = read_int(&fields.nbt, "tickCounter").wrapping_add(1);
        write_int(&mut fields.nbt, "tickCounter", ticks);
        let mut reserve = (read_int_or(&fields.nbt, "dockEnergy", DOCK_ENERGY) + 25).min(DOCK_ENERGY);
        let docked = common::text_of(&fields.nbt, "dockedUUID").parse::<u128>().ok();
        let mut shown = [0_i64; 4];
        if let Some(uuid) = docked {
            let (low, high) = common::around(pos, 4.0);
            let found = common::living_in(host, level, low, high)
                .into_iter()
                .map(|(entity, _)| entity)
                .find(|entity| entity.uuid(host) == Some(uuid));
            let force = common::flag(&fields.nbt, "forceUndock");
            match found {
                Some(entity) if !force => {
                    shown[0] = 1;
                    let home = [f64::from(pos[0]) + 0.5, f64::from(pos[1]) + 0.25, f64::from(pos[2]) + 0.5];
                    entity.teleport_to(host, home, None);
                    entity.set_velocity(host, [0.0; 3]);
                    if let Some(mob) = host.mob(entity) {
                        mob.stop(host);
                    }
                    let mut memory = load(host, entity).unwrap_or_default();
                    crate::gap2_cyborg::ensure_vitals(&mut memory);
                    let max = ent2_workers::max_energy(memory.int("upgrades"));
                    let mut energy = if memory.has("energy") { memory.int("energy") } else { max };
                    let transfer = 500.min(i64::from(reserve)).min(max - energy).max(0);
                    energy += transfer;
                    reserve -= transfer as i32;
                    memory.set("energy", energy);
                    if ticks % 2 == 0 {
                        let integrity = (memory.int("integrity") + 1).min(crate::gap2_cyborg::MAX_INTEGRITY);
                        memory.set("integrity", integrity);
                    }
                    let integrity = memory.int("integrity");
                    store(host, entity, memory);
                    if ticks % 4 == 0 {
                        unload(host, level, pos, entity);
                    }
                    shown[1] = energy;
                    shown[2] = max;
                    shown[3] = integrity;
                    let empty = load(host, entity).is_none_or(|memory| ent2_workers::bag(host, &memory).is_empty());
                    if energy >= max && integrity >= crate::gap2_cyborg::MAX_INTEGRITY && empty {
                        if let Some(mut memory) = load(host, entity) {
                            memory.set("routine", 0);
                            store(host, entity, memory);
                        }
                        Self::release(host, level, pos, fields);
                    }
                }
                _ => Self::release(host, level, pos, fields),
            }
        } else if ticks % 10 == 0 {
            let low = [f64::from(pos[0]) - 0.2, f64::from(pos[1]), f64::from(pos[2]) - 0.2];
            let high = [f64::from(pos[0]) + 1.2, f64::from(pos[1]) + 1.8, f64::from(pos[2]) + 1.2];
            for (entity, _) in common::living_in(host, level, low, high) {
                if !species_of(host, entity).is_some_and(ent2_workers::is_cyborg) {
                    continue;
                }
                let needy = load(host, entity).is_some_and(|memory| {
                    let max = ent2_workers::max_energy(memory.int("upgrades"));
                    memory.int("routine") == 3
                        || (memory.has("energy") && memory.int("energy") < max)
                        || (memory.has("integrity") && memory.int("integrity") < crate::gap2_cyborg::MAX_INTEGRITY)
                        || !ent2_workers::bag(host, &memory).is_empty()
                });
                if needy && let Some(uuid) = entity.uuid(host) {
                    fields.nbt.insert("dockedUUID".into(), Tag::String(uuid.to_string().as_str().into()));
                    Self::occupy(host, level, pos, true);
                    break;
                }
            }
        }
        write_int(&mut fields.nbt, "forceUndock", 0);
        write_int(&mut fields.nbt, "dockEnergy", reserve);
        fields.data = publish(&[shown[0], i64::from(reserve), shown[1], shown[2], shown[3]]);
    }
}

pub struct DockView;

impl View for DockView {
    fn screen(&self) -> Screen {
        panel_screen(176.0, 166.0, Some(common::INVENTORY), vec![None])
    }

    fn draw(&self, host: &dyn ClientHost, canvas: &mut Canvas<'_>, data: &[i32]) {
        frame(canvas);
        canvas.fit(&tr(host, "container.sandstorm.cyborg_docking_station"), [8.0, 7.0], 160.0, CYAN);
        canvas.bar(DOCK_BAR, value(data, 1), i64::from(DOCK_ENERGY), CYAN);
        let reserve = format!("Capacitor: {} / {} J", compact(value(data, 1)), compact(i64::from(DOCK_ENERGY)));
        canvas.fit(&reserve, [12.0, 22.0], 150.0, WHITE);
        canvas.outline([8.0, 34.0, 160.0, 46.0], LINE);
        if value(data, 0) != 0 {
            canvas.fit(&tr(host, "gui.sandstorm.cyborg_dock.coupled"), [12.0, 36.0], 150.0, 0xFF76_FF03);
            canvas.bar(DOCK_CYBORG, value(data, 2), value(data, 3).max(1), CYAN);
            canvas.fit(&format!("{} J", compact(value(data, 2))), [14.0, 51.0], 88.0, WHITE);
            canvas.bar(DOCK_INTEGRITY, value(data, 4), 100, 0xFF76_FF03);
            canvas.fit(&format!("Miômeros: {}%", value(data, 4)), [14.0, 64.0], 88.0, WHITE);
            canvas.button(DOCK_BUTTON, "DESACOPLAR", 0xFFEF_4444, 0xAA3B_0D0D, WHITE);
        } else {
            canvas.fit("§e○ ESPERA: AGUARDANDO", [12.0, 36.0], 150.0, 0xFFFF_D600);
            canvas.fit("§7Nenhum ciborgue acoplado.", [14.0, 54.0], 148.0, 0xFF90_A4AE);
            canvas.fit("§8Recarga e reparos automáticos.", [14.0, 66.0], 148.0, 0xFF60_7D8B);
        }
    }

    fn click(&self, data: &[i32], at: [f32; 2]) -> Option<i32> {
        (value(data, 0) != 0 && contains(DOCK_BUTTON, at)).then_some(0)
    }

    fn tooltip(&self, _: &dyn ClientHost, data: &[i32], at: [f32; 2]) -> Vec<String> {
        if contains(DOCK_BAR, at) {
            vec![format!("Capacitor WPT Doca: {} / {DOCK_ENERGY} J", value(data, 1))]
        } else if value(data, 0) != 0 && contains(DOCK_CYBORG, at) {
            vec![format!("Bateria Ciborgue: {} / {} J", value(data, 2), value(data, 3))]
        } else if value(data, 0) != 0 && contains(DOCK_INTEGRITY, at) {
            vec![format!("Integridade Miomérica: {}%", value(data, 4))]
        } else if value(data, 0) != 0 && contains(DOCK_BUTTON, at) {
            vec!["§cForçar Desacoplamento".to_owned(), "§7Desconecta o ciborgue imediatamente.".to_owned()]
        } else {
            Vec::new()
        }
    }
}

fn water_tank(r: &mut dyn Registrar, name: &str, capacity: i32) {
    let block = r.block_key(&format!("sandstorm:{name}"));
    let mut tanks = ModFluidTanks::default();
    tanks.tanks = vec![capacity];
    tanks.faces = std::array::from_fn(|_| vec![0]);
    tanks.inputs = vec![0];
    tanks.outputs = Vec::new();
    tanks.filters = vec![vec![WATER.to_owned()]];
    r.block_fluids(&block, tanks);
}

pub fn register(r: &mut dyn Registrar) {
    const REDSTONE: &[&str] = &["minecraft:redstone", "minecraft:redstone_block"];
    container(r, POD, 4, layout::MACHINE4, &[3, 2], &[0, 1], &[0, 1, 2], &[0, 1, 2], &[3]);
    water_tank(r, POD, POD_FLUID);
    let pod = Pod {
        water: ItemSet::new(
            r,
            &[
                "sandstorm:potable_water_bottle",
                "sandstorm:brackish_water_bottle",
                "minecraft:water_bucket",
                "minecraft:potion",
            ],
        ),
        fuels: ItemSet::new(r, REDSTONE),
    };
    declare(r, Box::new(pod));
    container(r, VAT, 6, layout::MACHINE6, &[5, 4], &[0, 1, 2, 3], &[0, 1, 2, 3, 4], &[0, 1, 2, 3, 4], &[5, 4]);
    water_tank(r, VAT, VAT_FLUID);
    let vat = Vat {
        chassis: ItemSet::new(r, &["sandstorm:biomechanical_chassis_frame"]),
        myomer: ItemSet::new(r, &["sandstorm:synthetic_myomer_bundle"]),
        neural: ItemSet::new(r, &["sandstorm:bio_neural_core"]),
        coolant: ItemSet::new(
            r,
            &[
                "sandstorm:bio_coolant_canister",
                "sandstorm:osmolyte_glycerol",
                "minecraft:water_bucket",
                "sandstorm:potable_water_bottle",
            ],
        ),
        fuels: ItemSet::new(r, REDSTONE),
    };
    declare(r, Box::new(vat));
    container(r, DOCK, 1, layout::CONSOLE, &[], &[], &[], &[], &[]);
    declare(r, Box::new(Dock));
}

#[cfg(test)]
mod gap3_cyber_rules {
    use super::*;

    #[test]
    fn stabilizers_raise_the_healing_dose() {
        assert_eq!(heal_amount("sandstorm:chitosan_extract"), Some(5.0));
        assert_eq!(heal_amount("sandstorm:trehalose_sugar"), Some(4.0));
        assert_eq!(heal_amount("minecraft:dirt"), None);
    }

    #[test]
    fn gestation_stages_stop_at_the_first_missing_part() {
        let chassis = "sandstorm:biomechanical_chassis_frame";
        let myomer = "sandstorm:synthetic_myomer_bundle";
        let core = "sandstorm:bio_neural_core";
        assert_eq!(gestation_stage(chassis, myomer, core, "sandstorm:osmolyte_glycerol"), 4);
        assert_eq!(gestation_stage(chassis, "", core, ""), 1);
        assert_eq!(gestation_stage("", myomer, core, ""), 0);
    }
}
