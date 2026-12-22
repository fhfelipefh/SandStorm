use crate::ent2_models::{Model, animate, layer};
use crate::ent2_pose::State;
use crate::ent2_view::VIEW;
use crate::entity_rules::{ALL_SPECIES, Species};
use crate::entity_world::Memory;
use mod_api::{
    BlockEntityDrawContext, ClientHost, EntityRenderState, EntityRenderer, EntityRenderers, Holder, ModelPart,
};
use std::collections::{HashMap, HashSet};
use std::sync::{Arc, LazyLock, Mutex, MutexGuard, PoisonError};

const GOLEM_TIERS: [&str; 5] = ["iron", "copper", "gold", "netherite", "composite"];

#[derive(Default)]
struct Cache {
    views: HashMap<u32, Memory>,
    seen: HashSet<u32>,
    piloted: Option<u32>,
}

static CACHE: LazyLock<Mutex<Cache>> = LazyLock::new(Mutex::default);

fn cache() -> MutexGuard<'static, Cache> {
    CACHE.lock().unwrap_or_else(PoisonError::into_inner)
}

pub fn model_of(species: Species) -> Option<Model> {
    Some(match species {
        Species::Sandworm | Species::ApexSandworm => Model::Sandworm,
        Species::SeismicScorpion => Model::SeismicScorpion,
        Species::ScrapSentinel => Model::ScrapSentinel,
        Species::DefectiveSentinel => Model::DefectiveSentinel,
        Species::DerelictAutomaton => Model::DerelictAutomaton,
        Species::WardenAndroid => Model::WardenAndroid,
        Species::LaborerUnit => Model::LaborerUnit,
        Species::ScoutDrone => Model::ScoutDrone,
        Species::CrawlerDrone => Model::CrawlerDrone,
        Species::Fanghorn => Model::Fanghorn,
        Species::Frostclaw => Model::Frostclaw,
        Species::Glinthawk => Model::Glinthawk,
        Species::Vulture => Model::ScavengerVulture,
        Species::CyberSteed => Model::CyberSteed,
        Species::Megazord => Model::Megazord,
        Species::Excavator => Model::ExcavatorVehicle,
        Species::Waterwing => Model::Waterwing,
        Species::CyberHound => Model::CyberHound,
        Species::Golem => Model::CyberneticGolem,
        Species::CyberMole => Model::CyberMole,
        Species::NomadScavenger => Model::NomadScavenger,
        Species::AquiferBeetle => Model::AquiferBeetle,
        Species::Grazer => Model::Grazer,
        Species::CuratorSentinel => Model::CuratorSentinel,
        Species::CargoDrone => Model::CargoDrone,
        Species::BuilderDrone => Model::BuilderDrone,
        Species::CyborgExcavator | Species::CyborgBuilder | Species::CyborgHarvester | Species::MirageDecoy => Model::Cyborg,
        Species::Sandboard => Model::Sandboard,
        Species::RappelHarness => Model::RappelHarness,
    })
}

pub fn texture(species: Species, view: &Memory) -> String {
    let off = view.flag("deactivated");
    let tame = view.flag("tame");
    let pick = |folder: &str, name: &str| format!("sandstorm:entity/{folder}/{name}");
    let paired = |folder: &str| pick(folder, &if off { format!("{folder}_deactivated") } else { folder.to_string() });
    match species {
        Species::Sandworm | Species::ApexSandworm => pick("sandworm", "sandworm"),
        Species::SeismicScorpion => paired("seismic_scorpion"),
        Species::ScrapSentinel => {
            let mode = if off {
                "deactivated"
            } else if view.flag("dormant") {
                "dormant"
            } else {
                "active"
            };
            pick("scrap_sentinel", &format!("scrap_sentinel_{mode}"))
        }
        Species::DefectiveSentinel => pick("defective_sentinel", "defective_sentinel"),
        Species::DerelictAutomaton => paired("derelict_automaton"),
        Species::WardenAndroid => paired("warden_android"),
        Species::LaborerUnit => paired("laborer_unit"),
        Species::ScoutDrone => paired("scout_drone"),
        Species::CrawlerDrone => paired("crawler_drone"),
        Species::Fanghorn => paired("fanghorn"),
        Species::Frostclaw => paired("frostclaw"),
        Species::Glinthawk => paired("glinthawk"),
        Species::Vulture => paired("scavenger_vulture"),
        Species::Waterwing => paired("waterwing"),
        Species::CyberMole => paired("cyber_mole"),
        Species::Grazer => paired("grazer"),
        Species::CyberSteed | Species::CyberHound => {
            let folder = if species == Species::CyberSteed { "cyber_steed" } else { "cyber_hound" };
            let mode = if off {
                "deactivated"
            } else if tame {
                "tamed"
            } else {
                "wild"
            };
            pick(folder, &format!("{folder}_{mode}"))
        }
        Species::Megazord => {
            let name = match (view.flag("flight"), view.flag("submersible")) {
                (true, true) => "megazord_apex_dominator",
                (true, false) => "megazord_aero_striker",
                (false, true) => "megazord_abyssal_sub",
                (false, false) => "megazord",
            };
            pick("megazord", name)
        }
        Species::Excavator => pick("excavator_vehicle", "excavator_vehicle"),
        Species::Golem => {
            let tier = GOLEM_TIERS[view.int("tier").clamp(0, 4) as usize];
            pick("cybernetic_golem", &format!("cybernetic_golem_{tier}"))
        }
        Species::NomadScavenger => pick("nomad_scavenger", "nomad_scavenger"),
        Species::AquiferBeetle => {
            pick("aquifer_beetle", if view.flag("hibernating") { "aquifer_beetle_hibernating" } else { "aquifer_beetle" })
        }
        Species::CuratorSentinel => {
            pick("curator_sentinel", if view.flag("alarm") { "curator_sentinel_alert" } else { "curator_sentinel" })
        }
        Species::CargoDrone => pick("cargo_drone", "cargo_drone"),
        Species::BuilderDrone => pick("builder_drone", "builder_drone"),
        Species::CyborgExcavator => pick("cyborg", "cyborg_excavator"),
        Species::CyborgBuilder => pick("cyborg", "cyborg_builder"),
        Species::CyborgHarvester => pick("cyborg", "cyborg_harvester"),
        Species::MirageDecoy => pick("mirage_decoy", "mirage_decoy"),
        Species::Sandboard => pick("sandboard", "sandboard"),
        Species::RappelHarness => pick("rappel_harness", "rappel_harness"),
    }
}

pub fn state_of(species: Species, view: &Memory, frame: &EntityRenderState) -> State {
    let time = frame.age;
    let living = frame.living;
    let thousandth = |key: &str| view.int(key) as f32 / 1000.0;
    State {
        walk_animation_pos: living.map_or(0.0, |living| living.walk_animation_pos),
        walk_animation_speed: living.map_or(0.0, |living| living.walk_animation_speed),
        x_rot: living.map_or(0.0, |living| living.x_rot),
        y_rot: living.map_or(0.0, |living| living.y_rot),
        animation_ticks: time,
        age_in_ticks: time,
        attack_anim: view.int("attack_anim") as f32,
        attack_anim_ticks: view.int("attack_anim") as f32,
        heat: thousandth("heat"),
        vulture_state: view.int("state") as f32,
        drill_rotation: (time * 0.35) % std::f32::consts::TAU,
        rearing_progress: if view.flag("has_target") { 1.0 } else { 0.0 },
        target_distance: thousandth("target_distance"),
        target_relative_yaw: thousandth("target_yaw"),
        bite_progress: thousandth("bite_progress"),
        breach_progress: thousandth("breach_progress"),
        submerge_progress: thousandth("submerge_progress"),
        has_target: view.flag("has_target"),
        breaching: view.flag("breaching"),
        submerging: view.flag("submerging"),
        burrowed: view.flag("burrowed"),
        is_alarm_active: view.flag("alarm"),
        is_burrowed: view.flag("burrowed"),
        is_charging: view.flag("charging"),
        is_charging_horns: view.flag("charging_horns"),
        is_chest_sac_intact: !view.flag("chest_burst"),
        is_deactivated: view.flag("deactivated"),
        is_diving: species == Species::Waterwing && living.is_some_and(|living| living.x_rot > 35.0),
        is_dormant: view.flag("dormant"),
        is_first_person_pilot: false,
        is_fleeing: view.flag("fleeing"),
        is_flying: view.flag("flight"),
        is_hibernating: view.flag("hibernating"),
        is_overcharging: view.flag("overcharging"),
        is_overdrive: view.flag("overdrive"),
        is_recharging: view.flag("recharging"),
        is_ridden: view.flag("ridden"),
        is_sitting: view.flag("sitting"),
        is_slam_attacking: view.flag("slamming"),
        is_steam_attacking: view.flag("steaming"),
        is_tame: view.flag("tame"),
        is_vehicle: view.flag("ridden"),
        is_working: view.flag("working"),
        are_canisters_intact: !view.flag("canister_broken"),
        has_battery_pack: view.flag("battery"),
        has_cargo_panniers: view.flag("cargo"),
        has_flight_module: view.flag("flight"),
        has_overdrive_module: view.flag("overdrive"),
        has_sonic_turret: view.flag("turret"),
        has_speed_overdrive: view.flag("overdrive"),
        ..State::default()
    }
}

pub fn model_scale(species: Species, entity_scale: f32) -> f32 {
    match species {
        Species::Sandworm | Species::ApexSandworm => 7.5 * entity_scale * entity_scale,
        Species::Megazord => 1.35 * entity_scale,
        _ => entity_scale,
    }
}

struct Creature {
    species: Species,
    model: Model,
    root: ModelPart,
}

impl EntityRenderer for Creature {
    fn submit(&self, entity: &EntityRenderState, draw: &mut dyn BlockEntityDrawContext) -> Result<(), String> {
        let (view, piloted) = {
            let mut cache = cache();
            cache.seen.insert(entity.id);
            let view = Memory { values: cache.views.get(&entity.id).map(|view| view.values.clone()).unwrap_or_default() };
            (view, self.species == Species::Megazord && cache.piloted == Some(entity.id))
        };
        if piloted {
            return Ok(());
        }
        let Some(living) = entity.living else { return Ok(()) };
        let mut root = self.root.clone();
        animate(self.model, &mut root, &state_of(self.species, &view, entity));
        draw.push();
        draw.rotate_about([0.0, 1.0, 0.0], -living.body_rot, [0.0; 3]);
        if living.death_time > 0.0 {
            let fall = ((living.death_time - 1.0) / 20.0 * 1.6).max(0.0).sqrt().min(1.0);
            draw.rotate_about([0.0, 0.0, 1.0], -90.0 * fall, [0.0; 3]);
        }
        draw.scale([1.0, -1.0, -1.0]);
        let size = model_scale(self.species, living.scale);
        draw.scale([size, size, size]);
        draw.translate([0.0, -1.501, 0.0]);
        let tint = if living.has_red_overlay { 0xFF8080 } else { 0xFFFFFF };
        let drawn = draw.model_part(&root, &texture(self.species, &view), tint);
        if self.species == Species::Golem && view.int("heat") > 50 {
            draw.unlit(true);
            draw.model_part(&root, "sandstorm:entity/cybernetic_golem/cybernetic_golem_heat_glow", 0xFFFFFF);
            draw.unlit(false);
        }
        draw.pop();
        if drawn { Ok(()) } else { Err(format!("missing texture for {}", self.species.path())) }
    }
}

pub fn reset() {
    *cache() = Cache::default();
}

struct Unseen;

impl EntityRenderer for Unseen {
    fn submit(&self, _: &EntityRenderState, _: &mut dyn BlockEntityDrawContext) -> Result<(), String> {
        Ok(())
    }
}

pub fn register(renderers: &mut dyn EntityRenderers) {
    renderers.register("sandstorm:medbay_seat".to_string(), Arc::new(Unseen));
    for species in ALL_SPECIES {
        if let Some(model) = model_of(species) {
            let creature = Creature { species, model, root: layer(model).bake_root() };
            renderers.register(species.id(), Arc::new(creature));
        }
    }
}

pub fn on_client_tick(host: &mut dyn ClientHost) {
    let seen: Vec<u32> = cache().seen.drain().collect();
    let views: Vec<(u32, Memory)> = seen
        .into_iter()
        .filter_map(|id| {
            let values = VIEW.get_existing(host.attachments(), Holder::Entity(id)).ok().flatten()?;
            Some((id, Memory { values }))
        })
        .collect();
    let piloted = host
        .camera_type()
        .is_first_person()
        .then(|| host.local_player())
        .flatten()
        .and_then(|player| player.entity().vehicle(host))
        .map(|vehicle| vehicle.id());
    let mut cache = cache();
    if cache.views.len() > 2048 {
        cache.views.clear();
    }
    cache.views.extend(views);
    cache.piloted = piloted;
}

#[cfg(test)]
mod ent2_renderer_rules {
    use super::*;
    use crate::ent2_models::MODELS;

    fn assets() -> std::path::PathBuf {
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/sandstorm/textures")
    }

    #[test]
    fn every_species_has_a_model_and_every_texture_variant_exists() {
        let flags = ["deactivated", "tame", "dormant", "alarm", "hibernating", "flight", "submersible"];
        for species in ALL_SPECIES {
            assert!(model_of(species).is_some(), "{}", species.path());
            for mask in 0..1u32 << flags.len() {
                for tier in 0..5 {
                    let mut view = Memory::default();
                    for (bit, flag) in flags.iter().enumerate() {
                        view.set_flag(flag, mask & (1 << bit) != 0);
                    }
                    view.set("tier", tier);
                    let id = texture(species, &view);
                    let file = assets().join(format!("{}.png", id.trim_start_matches("sandstorm:")));
                    assert!(file.exists(), "{id}");
                }
            }
        }
    }

    #[test]
    fn every_model_bakes_and_animates_in_every_pose() {
        for model in MODELS {
            let baked = layer(model).bake_root();
            assert!(baked.part_count() > 1, "{model:?}");
            for set in [false, true] {
                for vulture_state in [0.0, 1.0, 2.0, 3.0, 4.0, 7.0] {
                    let state = State {
                        walk_animation_pos: 2.0,
                        walk_animation_speed: 0.5,
                        animation_ticks: 37.0,
                        age_in_ticks: 37.0,
                        vulture_state,
                        bite_progress: if set { 0.5 } else { 0.0 },
                        has_target: set,
                        breaching: set,
                        submerging: set,
                        is_alarm_active: set,
                        is_deactivated: set,
                        is_sitting: set,
                        is_working: set,
                        is_overdrive: set,
                        is_steam_attacking: set,
                        is_hibernating: set,
                        ..State::default()
                    };
                    let mut root = baked.clone();
                    animate(model, &mut root, &state);
                    let rest = State { is_deactivated: false, ..state };
                    animate(model, &mut root, &rest);
                }
            }
        }
    }

    #[test]
    fn the_worm_is_drawn_at_its_java_size() {
        assert_eq!(model_scale(Species::Sandworm, 1.0), 7.5);
        assert_eq!(model_scale(Species::CyberHound, 1.0), 1.0);
    }
}
