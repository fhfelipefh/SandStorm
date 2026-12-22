use crate::item_fx as fx;
use crate::more_common as common;
use mod_api::{
    BlockPart, CanSurviveEvent, EntityInsideEvent, FallOnEvent, InteractionResult, IsBonemealSuccessEvent,
    IsValidBonemealTargetEvent, ItemPart, HostSide, LandingWrite, LevelHost, LevelRandomHost, LevelRef, LevelSide,
    LevelWriteHost, PerformBonemealEvent, PlayerRef, ProjectileImpactEvent, RandomTickEvent, Registrar, ServerHost,
    SetPlacedByEvent, UpdateShapeEvent, UseItemOnEvent, UseOnEvent, UseWithoutItemEvent,
};
use std::sync::Mutex;
use std::sync::atomic::{AtomicI32, Ordering};

pub const CROP: &str = "sandstorm:xeno_wheat_crop";
pub const SEEDS: &str = "sandstorm:xeno_wheat_seeds";
pub const CACTUS: &str = "sandstorm:heavy_sap_cactus";
pub const THUMPER: &str = "sandstorm:thumper";
pub const SHEET: &str = "sandstorm:fiberglass_corrugated_sheet";
pub const URNS: [&str; 2] = ["sandstorm:clay_urn", "sandstorm:terracotta_amphora"];
const TRAY: &str = "sandstorm:hydroponic_tray";

static SKY_DARKEN: AtomicI32 = AtomicI32::new(0);
static PRICKED: Mutex<Vec<(String, u32)>> = Mutex::new(Vec::new());

#[derive(Debug, PartialEq)]
pub struct Plant {
    pub block: &'static str,
    pub soil: &'static [&'static str],
    pub fruit: &'static str,
    pub extra: Option<&'static str>,
    pub keeps_self: bool,
    pub sound: &'static str,
    pub pitch: f32,
}

macro_rules! sands {
    ($($extra:literal),*) => {
        &["minecraft:sand", "minecraft:red_sand", $($extra),*]
    };
}

pub const PLANTS: [Plant; 7] = [
    Plant {
        block: "sandstorm:ancient_reed_block",
        soil: sands!("sandstorm:salinized_sand", "minecraft:dirt", "minecraft:mud", "sandstorm:thermal_spring_stone"),
        fruit: "sandstorm:ancient_reed",
        extra: Some("sandstorm:ancient_seed"),
        keeps_self: false,
        sound: "block.sweet_berry_bush.pick_berries",
        pitch: 1.0,
    },
    Plant {
        block: "sandstorm:halophyte_plant",
        soil: sands!("sandstorm:salinized_sand", "minecraft:dirt"),
        fruit: "sandstorm:mineral_salt",
        extra: None,
        keeps_self: true,
        sound: "block.sweet_berry_bush.pick_berries",
        pitch: 1.0,
    },
    Plant {
        block: "sandstorm:halophyte_succulent",
        soil: sands!("sandstorm:salinized_sand", "minecraft:dirt"),
        fruit: "sandstorm:osmolyte_glycerol",
        extra: None,
        keeps_self: true,
        sound: "block.sweet_berry_bush.pick_berries",
        pitch: 1.0,
    },
    Plant {
        block: "sandstorm:dune_ephedra",
        soil: sands!("minecraft:sandstone", "minecraft:smooth_sandstone"),
        fruit: "sandstorm:neuroactive_alkaloids",
        extra: None,
        keeps_self: true,
        sound: "block.grass.break",
        pitch: 1.0,
    },
    Plant {
        block: "sandstorm:cryo_xerophilic_lichen",
        soil: &[
            "minecraft:sandstone",
            "minecraft:smooth_sandstone",
            "minecraft:stone",
            "minecraft:terracotta",
            "sandstorm:fulgurite_glass",
        ],
        fruit: "sandstorm:trehalose_sugar",
        extra: None,
        keeps_self: true,
        sound: "block.moss_carpet.break",
        pitch: 1.0,
    },
    Plant {
        block: "sandstorm:chitinolytic_fungus",
        soil: &[
            "minecraft:stone",
            "minecraft:deepslate",
            "minecraft:sandstone",
            "sandstorm:buried_tech_ruins",
            "sandstorm:ancient_data_core",
        ],
        fruit: "sandstorm:chitosan_extract",
        extra: None,
        keeps_self: true,
        sound: "block.fungus.break",
        pitch: 1.0,
    },
    Plant {
        block: "sandstorm:radiotrophic_mycelium",
        soil: &[
            "minecraft:stone",
            "minecraft:deepslate",
            "minecraft:sandstone",
            "sandstorm:electrified_sand",
            "sandstorm:fulgurite_glass",
            "sandstorm:thermal_spring_stone",
        ],
        fruit: "sandstorm:radioprotective_melanin",
        extra: None,
        keeps_self: true,
        sound: "block.slime_block.place",
        pitch: 1.2,
    },
];

pub fn plant_of(block: &str) -> Option<&'static Plant> {
    PLANTS.iter().find(|plant| plant.block == block)
}

pub fn grows(plant: &Plant, light: i32, below: &str, roll: f64) -> bool {
    match plant.block {
        "sandstorm:ancient_reed_block" => light >= 7,
        "sandstorm:halophyte_plant" => light >= 8,
        "sandstorm:dune_ephedra" => roll < 0.22,
        "sandstorm:cryo_xerophilic_lichen" => roll < 0.28,
        "sandstorm:radiotrophic_mycelium" => {
            matches!(below, "sandstorm:electrified_sand" | "sandstorm:fulgurite_glass") || light <= 7 || roll < 0.35
        }
        _ => roll < 0.25,
    }
}

pub fn crop_chance(below: &str, moist: bool) -> f64 {
    let speed: f64 = match below {
        "minecraft:farmland" if moist => 4.0,
        "minecraft:farmland" => 2.0,
        _ => 1.0,
    };
    1.0 / ((25.0 / speed).floor() + 1.0)
}

pub fn sheet_damage(damage: f32, distance: f64) -> f32 {
    damage.min((distance * 0.5 - 3.0).ceil().max(0.0) as f32)
}

pub fn reset() {
    common::lock(&PRICKED).clear();
}

fn name_at<H: LevelHost + ?Sized>(level: &H, pos: [i32; 3]) -> String {
    level.block_state(pos).and_then(|state| level.state_block(state)).unwrap_or_default().to_owned()
}

fn under(pos: [i32; 3]) -> [i32; 3] {
    [pos[0], pos[1] - 1, pos[2]]
}

fn over(pos: [i32; 3]) -> [i32; 3] {
    [pos[0], pos[1] + 1, pos[2]]
}

fn age_of<H: LevelHost + ?Sized>(level: &H, state: mod_api::BlockState, key: &str) -> i32 {
    level.state_property(state, key).and_then(|value| value.parse().ok()).unwrap_or(0)
}

#[derive(Clone, Copy)]
pub enum Growth {
    Plant(&'static Plant),
    Crop,
    Cactus,
}

pub struct GrowthPart(pub Growth);

impl GrowthPart {
    fn survives<H: LevelHost + ?Sized>(&self, level: &H, pos: [i32; 3]) -> bool {
        let below = name_at(level, under(pos));
        match self.0 {
            Growth::Plant(plant) => plant.soil.contains(&below.as_str()),
            Growth::Crop => below == "minecraft:farmland" || below == TRAY,
            Growth::Cactus => matches!(
                below.as_str(),
                "minecraft:sand" | "minecraft:red_sand" | "sandstorm:salinized_sand" | CACTUS
            ),
        }
    }
}

fn harvest(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3], plant: &Plant) {
    let count = 1 + (fx::random_unit() * 2.0) as u32;
    let second = if plant.keeps_self { Some(plant.block) } else { plant.extra };
    for (item, count) in [(Some(plant.fruit), count), (second, 1)] {
        if let Some(stack) = item.and_then(|item| fx::new_stack(host, item, count)) {
            let _ = level.pop_resource(host, pos, stack);
        }
    }
    common::set(host, level, pos, "age", "1");
    common::sound(host, level, pos, plant.sound, 1.0, plant.pitch);
}

fn bottle_sap(
    host: &mut dyn ServerHost,
    player: PlayerRef,
    level: LevelRef,
    pos: [i32; 3],
    held: &str,
    hand: mod_api::Hand,
) -> Option<InteractionResult> {
    if common::prop(host, level, pos, "sap_level") != "3" {
        return None;
    }
    let living = host.living(player.entity())?;
    let syringe = held == "sandstorm:sampling_syringe";
    if !syringe && held != "minecraft:glass_bottle" {
        return None;
    }
    common::set(host, level, pos, "sap_level", "0");
    common::sound(host, level, pos, "item.bottle.fill", 1.0, 1.0);
    let bottle = fx::new_stack(host, "sandstorm:heavy_sap_bottle", 1)?;
    if syringe {
        let _ = level.pop_resource(host, pos, bottle);
        if fx::random_unit() < 0.5
            && let Some(polymer) = fx::new_stack(host, "sandstorm:flexible_biopolymer", 1)
        {
            let _ = level.pop_resource(host, pos, polymer);
        }
        living.hurt_and_break(host, fx::hand_slot(hand), 1);
    } else {
        fx::consume_held(host, living, hand);
        if living.hand_item(host, hand).is_none() {
            let _ = living.set_hand_item(host, hand, Some(bottle));
        } else {
            let _ = player.give_stack(host, bottle);
        }
    }
    Some(InteractionResult::Success)
}

#[mod_api::horizon_part]
impl BlockPart for GrowthPart {
    fn can_survive(&self, level: &dyn LevelHost, event: &mut CanSurviveEvent) -> Option<bool> {
        Some(self.survives(level, [event.pos.x, event.pos.y, event.pos.z]))
    }

    fn update_shape(&self, level: &mut dyn mod_api::LevelTicksHost, event: &mut UpdateShapeEvent) -> Option<mod_api::BlockState> {
        if !matches!(self.0, Growth::Crop) || self.survives(level, [event.pos.x, event.pos.y, event.pos.z]) {
            return None;
        }
        level.block_state_id("minecraft:air")
    }

    fn random_tick(&self, level: &mut dyn LevelWriteHost, event: &mut RandomTickEvent) -> mod_api::Flow {
        let pos = [event.pos.x, event.pos.y, event.pos.z];
        let sky_darken = SKY_DARKEN.load(Ordering::Relaxed);
        let below = name_at(level, under(pos));
        match self.0 {
            Growth::Plant(plant) => {
                let age = age_of(level, event.state, "age");
                if age < 3 && grows(plant, level.raw_brightness(pos, sky_darken), &below, fx::random_unit()) {
                    level.set_block_property(pos, "age", &(age + 1).to_string(), 3);
                    if age == 2
                        && plant.block == "sandstorm:halophyte_plant"
                        && below == "sandstorm:salinized_sand"
                        && let Some(sand) = level.block_state_id("minecraft:sand")
                    {
                        level.set_block(under(pos), sand, mod_api::BlockUpdateFlags::NEIGHBORS | mod_api::BlockUpdateFlags::CLIENTS);
                    }
                }
            }
            Growth::Crop => {
                let age = age_of(level, event.state, "age");
                let moist = level.block_state(under(pos)).is_some_and(|state| age_of(level, state, "moisture") > 0);
                let lit = level.raw_brightness(pos, sky_darken) >= 9;
                if age < 7 && lit && fx::random_unit() < crop_chance(&below, moist) {
                    level.set_block_property(pos, "age", &(age + 1).to_string(), 3);
                }
            }
            Growth::Cactus => {
                let sap = age_of(level, event.state, "sap_level");
                if sap < 3 && sky_darken < 4 && level.can_see_sky(over(pos)) == Some(true) {
                    level.set_block_property(pos, "sap_level", &(sap + 1).to_string(), 3);
                }
                if name_at(level, over(pos)) == "minecraft:air" {
                    let mut height = 1;
                    while height < 3 && name_at(level, [pos[0], pos[1] - height, pos[2]]) == CACTUS {
                        height += 1;
                    }
                    if height < 3 {
                        let age = age_of(level, event.state, "age");
                        if age >= 15 {
                            if let Some(cactus) = level.block_state_id(CACTUS) {
                                let flags = mod_api::BlockUpdateFlags::NEIGHBORS | mod_api::BlockUpdateFlags::CLIENTS;
                                level.set_block(over(pos), cactus, flags);
                                level.set_block_property(pos, "age", "0", 3);
                            }
                        } else {
                            level.set_block_property(pos, "age", &(age + 1).to_string(), 3);
                        }
                    }
                }
            }
        }
        mod_api::Flow::Continue
    }

    fn is_valid_bonemeal_target(&self, level: LevelSide, event: &mut IsValidBonemealTargetEvent) -> Option<bool> {
        let _ = level;
        let _ = event;
        matches!(self.0, Growth::Crop).then_some(true)
    }

    fn is_bonemeal_success(&self, _: &mut dyn LevelRandomHost, event: &mut IsBonemealSuccessEvent) {
        event.success = matches!(self.0, Growth::Crop);
    }

    fn perform_bonemeal(&self, level: &mut dyn LevelWriteHost, event: &mut PerformBonemealEvent) {
        if matches!(self.0, Growth::Crop) {
            let age = age_of(level, event.state, "age");
            let next = (age + 2 + (fx::random_unit() * 4.0) as i32).min(7);
            level.set_block_property([event.pos.x, event.pos.y, event.pos.z], "age", &next.to_string(), 3);
        }
    }

    fn entity_inside(&self, _: &mut dyn LevelRandomHost, event: &mut EntityInsideEvent<'_>) {
        if matches!(self.0, Growth::Cactus)
            && let Ok(entity) = u32::try_from(event.entity)
        {
            let mut pricked = common::lock(&PRICKED);
            if pricked.len() < 1024 && !pricked.iter().any(|entry| entry.1 == entity) {
                pricked.push((event.dimension.to_owned(), entity));
            }
        }
    }

    fn use_item_on(&self, host: &mut dyn ServerHost, event: &mut UseItemOnEvent<'_>) -> Option<InteractionResult> {
        let player = host.player(event.click.player)?;
        let level = player.level(host)?;
        let pos = event.click.pos;
        let held = event.click.stack.map(|stack| fx::item_id(host, stack)).unwrap_or_default();
        match self.0 {
            Growth::Cactus => bottle_sap(host, player, level, pos, &held, event.click.hand),
            Growth::Crop => None,
            Growth::Plant(plant) => {
                let age: i32 = common::prop(host, level, pos, "age").parse().unwrap_or(0);
                if plant.block == "sandstorm:chitinolytic_fungus" && held == "sandstorm:sandworm_chitin" && age < 3 {
                    let living = host.living(player.entity())?;
                    if player.is_creative(host) != Some(true) {
                        fx::consume_held(host, living, event.click.hand);
                    }
                    common::set(host, level, pos, "age", &(age + 1).to_string());
                    common::sound(host, level, pos, "item.bone_meal.use", 1.0, 1.0);
                    common::particles(host, level, "happy_villager", fx::center(pos), [0.25; 3], 0.05, 6);
                    return Some(InteractionResult::Success);
                }
                if age != 3 {
                    return None;
                }
                harvest(host, level, pos, plant);
                Some(InteractionResult::Success)
            }
        }
    }

    fn use_without_item(&self, host: &mut dyn ServerHost, event: &mut UseWithoutItemEvent<'_>) -> Option<InteractionResult> {
        let Growth::Plant(plant) = self.0 else {
            return None;
        };
        let player = host.player(event.click.player)?;
        let level = player.level(host)?;
        if common::prop(host, level, event.click.pos, "age") != "3" {
            return None;
        }
        harvest(host, level, event.click.pos, plant);
        Some(InteractionResult::Success)
    }
}

pub struct SeedPart;

#[mod_api::horizon_part]
impl ItemPart for SeedPart {
    fn use_on(&self, host: HostSide, event: &mut UseOnEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };
        if event.face != [0, 1, 0] {
            return None;
        }
        let player = host.player(event.player)?;
        let level = player.level(host)?;
        let soil = common::block_id(host, level, event.pos);
        let target = over(event.pos);
        if (soil != "minecraft:farmland" && soil != TRAY)
            || common::block_id(host, level, target) != "minecraft:air"
            || !common::set_named(host, level, target, CROP)
        {
            return None;
        }
        if player.is_creative(host) != Some(true) {
            let living = host.living(player.entity())?;
            fx::consume_held(host, living, event.hand);
        }
        common::sound(host, level, target, "item.crop.plant", 1.0, 1.0);
        Some(InteractionResult::Success)
    }
}

pub struct ThumperPart;

#[mod_api::horizon_part]
impl BlockPart for ThumperPart {
    fn use_without_item(&self, host: &mut dyn ServerHost, event: &mut UseWithoutItemEvent<'_>) -> Option<InteractionResult> {
        let player = host.player(event.click.player)?;
        let level = player.level(host)?;
        let pos = event.click.pos;
        let next = common::prop(host, level, pos, "powered") != "true";
        common::set(host, level, pos, "powered", if next { "true" } else { "false" });
        if next {
            crate::event_seismic::record_vibration(pos[0] >> 4, pos[2] >> 4, 25.0);
            player.entity().add_tag(host, crate::sys_quest::THUMPER);
        }
        let at = fx::center(pos);
        level.play_sound(host, "sandstorm:block.thumper.thump", at, mod_api::SoundSource::Blocks, 0.35, 0.6);
        Some(InteractionResult::Success)
    }
}

pub struct SheetPart;

#[mod_api::horizon_part]
impl BlockPart for SheetPart {
    fn fall_on(&self, _: &mut dyn LevelRandomHost, event: &mut FallOnEvent<'_>) {
        event.damage = sheet_damage(event.damage, event.distance);
    }
}

pub struct UrnPart;

#[mod_api::horizon_part]
impl BlockPart for UrnPart {
    fn fall_on(&self, _: &mut dyn LevelRandomHost, event: &mut FallOnEvent<'_>) {
        if event.distance > 0.75 {
            event.request(LandingWrite::DestroyBlock { drop: true });
        }
    }

    fn set_placed_by(&self, host: &mut dyn ServerHost, event: &mut SetPlacedByEvent<'_>) {
        common::face_placer(host, event, true);
    }
}

fn alert_curators(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3], player: PlayerRef) {
    let Some(target) = host.living(player.entity()) else {
        return;
    };
    if player.is_creative(host) == Some(true) {
        return;
    }
    let center = fx::center(pos);
    for (entity, _) in fx::around(host, level, center, 24.0, None) {
        if fx::kind_id(host, entity) == "sandstorm:curator_sentinel"
            && let Some(mob) = host.mob(entity)
        {
            mob.set_target(host, Some(target));
        }
    }
}

pub fn projectile(host: &mut dyn ServerHost, event: &ProjectileImpactEvent<'_>) {
    if event.entity.is_some() {
        return;
    }
    let Some(level) = host.level(event.dimension) else {
        return;
    };
    if !URNS.contains(&common::block_id(host, level, event.block).as_str()) {
        return;
    }
    if let Some(player) = host.entity(event.owner).and_then(|owner| host.living(owner)).and_then(|living| living.player(host)) {
        alert_curators(host, level, event.block, player);
    }
    let _ = level.destroy_block(host, event.block, true, None, false);
}

pub fn broke(host: &mut dyn ServerHost, player: PlayerRef, pos: [i32; 3], block: &str) {
    let Some(level) = player.level(host) else {
        return;
    };
    if block == "sandstorm:xeno_grass_block" && player.is_creative(host) != Some(true) {
        let count = 1 + level.game_time(host).unwrap_or(0).rem_euclid(2) as u32;
        if let Some(stack) = fx::new_stack(host, "sandstorm:xeno_grass_seeds", count as _) {
            let _ = level.pop_resource(host, pos, stack);
        }
    }
    if URNS.contains(&block) {
        alert_curators(host, level, pos, player);
        return;
    }
    let Some(plant) = plant_of(block) else {
        return;
    };
    if player.is_creative(host) == Some(true) {
        return;
    }
    let mature = common::prop(host, level, pos, "age") == "3";
    let first = if plant.keeps_self { Some(plant.block) } else { plant.extra };
    for item in [first, mature.then_some(plant.fruit)].into_iter().flatten() {
        if let Some(stack) = fx::new_stack(host, item, 1) {
            let _ = level.pop_resource(host, pos, stack);
        }
    }
}

pub fn tick(host: &mut dyn ServerHost) {
    let darken = host.level("minecraft:overworld").and_then(|level| level.get_sky_darken(host));
    SKY_DARKEN.store(darken.unwrap_or(0), Ordering::Relaxed);
    let pricked = std::mem::take(&mut *common::lock(&PRICKED));
    for (_, entity) in pricked {
        if let Some(entity) = host.entity(entity) {
            fx::hurt(host, entity, "cactus", 1.0, None);
        }
    }
}

pub fn register(r: &mut dyn Registrar) {
    for plant in &PLANTS {
        let key = r.block_key(plant.block);
        r.block_part(key, GrowthPart(Growth::Plant(plant)));
    }
    for (block, growth) in [(CROP, Growth::Crop), (CACTUS, Growth::Cactus)] {
        let key = r.block_key(block);
        r.block_part(key, GrowthPart(growth));
    }
    let seeds = r.item_key(SEEDS);
    r.item_part(seeds, SeedPart);
    let thumper = r.block_key(THUMPER);
    r.block_part(thumper, ThumperPart);
    let sheet = r.block_key(SHEET);
    r.block_part(sheet, SheetPart);
    for half in ["sandstorm:fiberglass_corrugated_slab", "sandstorm:fiberglass_corrugated_pane"] {
        let key = r.block_key(half);
        r.block_part(key, SheetPart);
    }
    for urn in URNS {
        let key = r.block_key(urn);
        r.block_part(key, UrnPart);
    }
}

#[cfg(test)]
mod more_plants_rules {
    use super::*;

    #[test]
    fn growth_follows_each_java_condition() {
        let reed = plant_of("sandstorm:ancient_reed_block").unwrap();
        let halophyte = plant_of("sandstorm:halophyte_plant").unwrap();
        let mycelium = plant_of("sandstorm:radiotrophic_mycelium").unwrap();
        assert!(grows(reed, 7, "minecraft:mud", 0.99));
        assert!(!grows(halophyte, 7, "minecraft:sand", 0.0));
        assert!(grows(mycelium, 15, "sandstorm:fulgurite_glass", 0.99));
        assert!(!grows(mycelium, 15, "minecraft:stone", 0.99));
    }

    #[test]
    fn wheat_grows_fastest_on_moist_farmland() {
        assert!(crop_chance("minecraft:farmland", true) > crop_chance("minecraft:farmland", false));
        assert!(crop_chance("minecraft:farmland", false) > crop_chance(TRAY, false));
    }

    #[test]
    fn fiberglass_halves_the_fall_without_adding_damage() {
        assert_eq!(sheet_damage(17.0, 20.0), 7.0);
        assert_eq!(sheet_damage(3.0, 6.0), 0.0);
        assert_eq!(sheet_damage(0.0, 40.0), 0.0);
    }
}
