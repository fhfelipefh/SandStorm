use crate::sys_util as util;
use mod_api::{
    AttachmentCodec, AttachmentType, BlockEntityPart, BlockEntityTickEvent, BlockEntityTicksEvent, BlockPart, BlockUpdateFlags, CanPlaceItemEvent, Compound, Holder, Host, HostTransaction, InteractionResult, ItemKey, LevelRef,
    ModContainer, Registrar, ServerHost, SoundSource, Text, UseWithoutItemEvent,
};

pub const CONSTRUCTOR: &str = "sandstorm:megastructure_constructor";
pub const STORAGE_SLOTS: usize = 18;
pub const ENERGY_PER_TICK: i32 = 15;
pub const TICKS_PER_BLOCK: i64 = 10;
const MAX_ENERGY: i32 = 500_000;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Blueprint {
    BiosphereDome,
    PlanetaryCitadel,
    OrbitalLaunchSilo,
    DesertTechPyramid,
}

pub const BLUEPRINTS: [Blueprint; 4] = [
    Blueprint::BiosphereDome,
    Blueprint::PlanetaryCitadel,
    Blueprint::OrbitalLaunchSilo,
    Blueprint::DesertTechPyramid,
];

pub type Placement = ([i32; 3], &'static str);

impl Blueprint {
    pub fn id(self) -> &'static str {
        match self {
            Self::BiosphereDome => "biosphere_dome",
            Self::PlanetaryCitadel => "planetary_citadel",
            Self::OrbitalLaunchSilo => "orbital_launch_silo",
            Self::DesertTechPyramid => "desert_tech_pyramid",
        }
    }

    pub fn size(self) -> [i32; 3] {
        match self {
            Self::BiosphereDome => [25, 13, 25],
            Self::PlanetaryCitadel => [31, 18, 31],
            Self::OrbitalLaunchSilo => [19, 32, 19],
            Self::DesertTechPyramid => [29, 15, 29],
        }
    }

    pub fn placements(self) -> Vec<Placement> {
        let mut list = match self {
            Self::BiosphereDome => biosphere_dome(),
            Self::PlanetaryCitadel => planetary_citadel(),
            Self::OrbitalLaunchSilo => orbital_launch_silo(),
            Self::DesertTechPyramid => desert_tech_pyramid(),
        };
        list.sort_by_key(|(pos, _)| (pos[1], pos.iter().map(|axis| axis * axis).sum::<i32>()));
        list
    }
}

fn biosphere_dome() -> Vec<Placement> {
    let radius = 12;
    let mut list = Vec::new();
    for y in 0..=radius {
        for x in -radius..=radius {
            for z in -radius..=radius {
                let distance = f64::from(x * x + y * y + z * z).sqrt();
                if (distance - f64::from(radius)).abs() > 0.85 {
                    continue;
                }
                let block = if y == radius {
                    "minecraft:sea_lantern"
                } else if y == 0 || x % 4 == 0 || z % 4 == 0 {
                    "minecraft:iron_block"
                } else {
                    "minecraft:tinted_glass"
                };
                list.push(([x, y, z], block));
            }
        }
    }
    list
}

fn planetary_citadel() -> Vec<Placement> {
    let half: i32 = 15;
    let mut list = Vec::new();
    for x in -half..=half {
        for z in -half..=half {
            list.push(([x, 0, z], "minecraft:smooth_sandstone"));
        }
    }
    for y in 1..=6 {
        for x in -half..=half {
            for z in -half..=half {
                let wall = x.abs() == half || z.abs() == half;
                let gate = x == 0 && z.abs() == half && y <= 3;
                if wall && !gate {
                    list.push(([x, y, z], "minecraft:cut_sandstone"));
                }
            }
        }
    }
    let radius = 3;
    let corners = [-half + radius, half - radius];
    for cx in corners {
        for cz in corners {
            for y in 1..=10 {
                for x in cx - radius..=cx + radius {
                    for z in cz - radius..=cz + radius {
                        if x != cx - radius && x != cx + radius && z != cz - radius && z != cz + radius {
                            continue;
                        }
                        let block = if y == 10 {
                            "minecraft:iron_bars"
                        } else if y % 3 == 0 {
                            "minecraft:chiseled_sandstone"
                        } else {
                            "minecraft:iron_block"
                        };
                        list.push(([x, y, z], block));
                    }
                }
            }
        }
    }
    list
}

fn orbital_launch_silo() -> Vec<Placement> {
    let radius = 8;
    let mut list = Vec::new();
    for y in 0..=16 {
        for x in -radius..=radius {
            for z in -radius..=radius {
                let distance = f64::from(x * x + z * z).sqrt();
                if distance >= f64::from(radius - 1) && distance <= f64::from(radius) + 0.5 {
                    let block = if y % 4 == 0 { "minecraft:obsidian" } else { "minecraft:iron_block" };
                    list.push(([x, y, z], block));
                }
            }
        }
    }
    for y in 17..=31 {
        for (x, z) in [(-radius, -radius), (-radius, radius), (radius, -radius), (radius, radius)] {
            list.push(([x, y, z], "minecraft:raw_copper_block"));
        }
        if y % 3 == 0 {
            list.push(([0, y, radius], "minecraft:iron_bars"));
        }
    }
    list
}

fn desert_tech_pyramid() -> Vec<Placement> {
    let half: i32 = 14;
    let mut list = Vec::new();
    for y in 0..=half {
        let current = half - y;
        for x in -current..=current {
            for z in -current..=current {
                let border = x.abs() == current || z.abs() == current;
                let block = if y == half {
                    "minecraft:sea_lantern"
                } else if border && (x == 0 || z == 0) {
                    "minecraft:gold_block"
                } else if border {
                    "minecraft:cut_sandstone"
                } else if y == 0 {
                    "minecraft:chiseled_sandstone"
                } else {
                    continue;
                };
                list.push(([x, y, z], block));
            }
        }
    }
    list
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Build {
    pub blueprint: usize,
    pub next: usize,
    pub energy: i32,
}

impl Build {
    pub fn blueprint(&self) -> Blueprint {
        BLUEPRINTS[self.blueprint % BLUEPRINTS.len()]
    }

    pub fn cycle(&mut self) {
        self.blueprint = (self.blueprint + 1) % BLUEPRINTS.len();
        self.next = 0;
    }

    pub fn draw(&mut self) -> bool {
        if self.energy < ENERGY_PER_TICK {
            return false;
        }
        self.energy -= ENERGY_PER_TICK;
        true
    }
}

static BUILD: AttachmentType<Build> = AttachmentType {
    namespace: "sandstorm",
    name: "megastructure_build",
    default: Build::default,
    codec: Some(AttachmentCodec {
        encode: |value| {
            let mut tag = Compound::new();
            util::put_int(&mut tag, "blueprintIndex", value.blueprint as i32);
            util::put_int(&mut tag, "placementIndex", value.next as i32);
            util::put_int(&mut tag, "energy", value.energy);
            Ok(tag)
        },
        decode: |tag| {
            Ok(Build {
                blueprint: util::int(tag, "blueprintIndex").max(0) as usize,
                next: util::int(tag, "placementIndex").max(0) as usize,
                energy: util::int(tag, "energy"),
            })
        },
    }),
    copy_on_death: false,
    sync: false,
};

fn load(host: &mut dyn ServerHost, pos: [i32; 3]) -> Option<Build> {
    BUILD.get(host.attachments(), Holder::BlockEntity(pos)).ok()
}

fn store(host: &mut dyn ServerHost, pos: [i32; 3], value: Build) {
    let _ = BUILD.set(host.attachments(), Holder::BlockEntity(pos), value);
}

fn take_adjacent(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3], item: ItemKey) -> bool {
    for next in crate::sys_storage::neighbors(pos) {
        if util::block_id(host, level, next).as_deref() == Some(CONSTRUCTOR) {
            continue;
        }
        let Some(handler) = util::container(host, level, next) else { continue };
        for slot in 0..handler.size(host) {
            let Some(resource) = handler.resource(host, slot).filter(|resource| resource.item() == item) else {
                continue;
            };
            let taken = host.transaction(|host, tx| {
                if handler.extract(host, tx, slot, &resource, 1) == 1 { Ok(()) } else { Err(()) }
            });
            if taken.is_ok() {
                return true;
            }
        }
    }
    false
}

pub fn shield_radius(blueprint: Blueprint) -> i32 {
    let [x, _, z] = blueprint.size();
    x.max(z) / 2 + 4
}

pub fn finish(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3], chosen: Option<usize>) -> Option<(Blueprint, usize)> {
    let mut build = load(host, pos)?;
    if let Some(index) = chosen {
        build.blueprint = index % BLUEPRINTS.len();
        build.energy = MAX_ENERGY;
    }
    let blueprint = build.blueprint();
    let placements = blueprint.placements();
    let mut placed = 0;
    for (offset, block) in &placements {
        let target = [pos[0] + offset[0], pos[1] + offset[1], pos[2] + offset[2]];
        if target == pos || !level.is_loaded(host, target) {
            continue;
        }
        if util::block_id(host, level, target).as_deref() == Some(*block) {
            continue;
        }
        let Some(state) = host.block_state_id(block) else { continue };
        if level.set_block(host, target, state, BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS) == Ok(true) {
            placed += 1;
        }
    }
    build.next = placements.len();
    store(host, pos, build);
    util::sound(host, util::center(pos), "minecraft:ui.toast.challenge_complete", SoundSource::Blocks, 2.0, 1.0);
    Some((blueprint, placed))
}

pub fn cycle_blueprint(host: &mut dyn ServerHost, player: u128, pos: [i32; 3]) {
    let Some(mut build) = load(host, pos) else { return };
    build.cycle();
    store(host, pos, build);
    let blueprint = build.blueprint();
    let [x, y, z] = blueprint.size();
    let line = util::key_with(
        "megastructure.sandstorm.projection_selected",
        vec![
            util::key(&format!("megastructure.sandstorm.{}", blueprint.id())),
            Text::literal(format!("{x}x{y}x{z}")),
        ],
    );
    util::tell(host, player, line);
}

pub fn ui_data(host: &mut dyn ServerHost, pos: [i32; 3]) -> Option<Vec<i32>> {
    let build = load(host, pos)?;
    let total = build.blueprint().placements().len();
    let mut data = vec![
        (build.blueprint % BLUEPRINTS.len()) as i32,
        build.next as i32,
        i32::try_from(total).unwrap_or(i32::MAX),
    ];
    data.extend(crate::ui_layout::split(i64::from(build.energy)));
    Some(data)
}

pub struct ConstructorPart;

#[mod_api::horizon_part]
impl BlockPart for ConstructorPart {
    fn use_without_item(&self, host: &mut dyn ServerHost, event: &mut UseWithoutItemEvent<'_>) -> Option<InteractionResult> {
        let player = event.click.player;
        if !util::sneaking(host, player) {
            return None;
        }
        cycle_blueprint(host, player, event.click.pos);
        Some(InteractionResult::Success)
    }
}

pub struct ConstructorTicker;

#[mod_api::horizon_part]
impl BlockPart for ConstructorTicker {}

#[mod_api::horizon_part]
impl BlockEntityPart for ConstructorTicker {
    fn can_place_item(&self, event: &mut CanPlaceItemEvent<'_>) -> Option<bool> {
        Some((event.slot as usize) < STORAGE_SLOTS)
    }

    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        if event.block == CONSTRUCTOR {
            event.ticks = true;
        }
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let pos = event.pos;
        let dimension = host.dimension();
        let Some(level) = host.level(dimension) else { return };
        let Some(mut build) = load(host, pos) else { return };
        let placements = build.blueprint().placements();
        if build.next >= placements.len()
            && let Some(now) = level.game_time(host)
        {
            let zone = crate::gap_zones::Zone::Shield { radius: shield_radius(build.blueprint()) };
            crate::gap_zones::publish(dimension, pos, zone, now);
        }
        if !level.has_neighbor_signal(host, pos) {
            return;
        }
        let Some(&(offset, block)) = placements.get(build.next) else { return };
        let fields = &mut *event.entity;
        if build.energy < ENERGY_PER_TICK
            && let Some(Some(fuel)) = fields.items.first()
        {
            let value = crate::machine::fuel_energy(&util::item_id(host, fuel));
            if value > 0 {
                build.energy = build.energy.saturating_add(value).min(MAX_ENERGY);
                fields.items[0] = fields.items[0].take().and_then(|stack| stack.shrink(1));
            }
        }
        if !build.draw() {
            return;
        }
        if level.game_time(host).is_none_or(|now| now % TICKS_PER_BLOCK != 0) {
            store(host, pos, build);
            return;
        }
        let target = [pos[0] + offset[0], pos[1] + offset[1], pos[2] + offset[2]];
        if !level.is_loaded(host, target) {
            store(host, pos, build);
            return;
        }
        let present = util::block_id(host, level, target);
        if present.as_deref() != Some(block) {
            let Some(state) = host.block_state_id(block) else { return };
            let Some(item) = util::item_key(host, block) else { return };
            let own = fields
                .items
                .iter()
                .take(STORAGE_SLOTS)
                .position(|stack| stack.as_ref().is_some_and(|stack| stack.item() == item));
            match own {
                Some(slot) => fields.items[slot] = fields.items[slot].take().and_then(|stack| stack.shrink(1)),
                None if take_adjacent(host, level, pos, item) => {}
                None => {
                    store(host, pos, build);
                    return;
                }
            }
            let _ = level.set_block(host, target, state, BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS);
            crate::ent2_workers::builder_job(host, level, pos, target);
        }
        build.next += 1;
        store(host, pos, build);
        let at = util::center(pos);
        if build.next % 8 == 1 {
            util::sound(host, at, "sandstorm:block.megastructure_constructor.laser", SoundSource::Blocks, 0.6, 1.0);
        }
        if build.next == placements.len() {
            util::sound(host, at, "minecraft:ui.toast.challenge_complete", SoundSource::Blocks, 2.0, 1.0);
        } else if placements[build.next].0[1] > offset[1] {
            util::sound(host, at, "sandstorm:block.megastructure_constructor.layer_complete", SoundSource::Blocks, 1.5, 1.0);
        }
    }
}

pub fn container() -> ModContainer {
    let slots: Vec<usize> = (0..STORAGE_SLOTS).collect();
    ModContainer {
        slots: STORAGE_SLOTS,
        faces: [slots.clone(), slots.clone(), slots.clone(), slots.clone(), slots.clone(), slots.clone()],
        inputs: slots,
        outputs: Vec::new(),
        menu: Some(crate::ui_layout::MACHINE18.to_owned()),
        facing: None,
    }
}

pub fn register(r: &mut dyn Registrar) {
    let block = r.block_key(CONSTRUCTOR);
    r.block_container(&block, container());
    r.block_part(block, ConstructorPart);
    let kind = r.block_entity_type("megastructure_constructor").blocks(&["megastructure_constructor"]).build();
    r.block_entity_part(&kind, ConstructorTicker).expect("native megastructure constructor block entity");
}

#[cfg(test)]
mod sys_megastructure_rules {
    use super::*;

    #[test]
    fn blueprints_stay_inside_their_declared_size_and_build_bottom_up() {
        for blueprint in BLUEPRINTS {
            let placements = blueprint.placements();
            let [sx, sy, sz] = blueprint.size();
            assert!(!placements.is_empty(), "{}", blueprint.id());
            assert!(placements.iter().all(|(p, _)| p[0].abs() <= sx / 2 && p[2].abs() <= sz / 2 && (0..sy).contains(&p[1])));
            assert!(placements.windows(2).all(|pair| pair[0].0[1] <= pair[1].0[1]));
        }
    }

    #[test]
    fn pyramid_and_citadel_counts_follow_the_java_generator() {
        let pyramid = Blueprint::DesertTechPyramid.placements();
        assert_eq!(pyramid.len(), 29 * 29 + (1..=13).map(|half| 8 * half).sum::<usize>() + 1);
        assert!(pyramid.contains(&([0, 14, 0], "minecraft:sea_lantern")));
        let silo = Blueprint::OrbitalLaunchSilo.placements();
        assert!(silo.contains(&([-8, 31, -8], "minecraft:raw_copper_block")));
    }

    #[test]
    fn cycling_restarts_the_projection_and_building_needs_energy() {
        let mut build = Build { blueprint: 3, next: 40, energy: 20 };
        build.cycle();
        assert_eq!((build.blueprint(), build.next), (Blueprint::BiosphereDome, 0));
        assert!(build.draw());
        assert!(!build.draw());
    }
}
