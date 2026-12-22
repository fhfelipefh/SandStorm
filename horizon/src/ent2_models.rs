use crate::ent2_pose::{State, abs, clamp, cos, lerp, max, bone, sin, triangle_wave};
use mod_api::{CubeDeformation, CubeListBuilder, LayerDefinition, MeshDefinition, ModelPart, PartPose};
use std::f32::consts::PI;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Model {
    AquiferBeetle,
    BuilderDrone,
    CargoDrone,
    CrawlerDrone,
    CuratorSentinel,
    CyberHound,
    CyberMole,
    CyberSteed,
    CyberneticGolem,
    Cyborg,
    DefectiveSentinel,
    DerelictAutomaton,
    ExcavatorVehicle,
    Fanghorn,
    Frostclaw,
    Glinthawk,
    Grazer,
    LaborerUnit,
    Megazord,
    NomadScavenger,
    RappelHarness,
    Sandboard,
    Sandworm,
    ScavengerVulture,
    ScoutDrone,
    ScrapSentinel,
    SeismicScorpion,
    WardenAndroid,
    Waterwing,
}

#[cfg(test)]
pub const MODELS: [Model; 29] = [
    Model::AquiferBeetle,
    Model::BuilderDrone,
    Model::CargoDrone,
    Model::CrawlerDrone,
    Model::CuratorSentinel,
    Model::CyberHound,
    Model::CyberMole,
    Model::CyberSteed,
    Model::CyberneticGolem,
    Model::Cyborg,
    Model::DefectiveSentinel,
    Model::DerelictAutomaton,
    Model::ExcavatorVehicle,
    Model::Fanghorn,
    Model::Frostclaw,
    Model::Glinthawk,
    Model::Grazer,
    Model::LaborerUnit,
    Model::Megazord,
    Model::NomadScavenger,
    Model::RappelHarness,
    Model::Sandboard,
    Model::Sandworm,
    Model::ScavengerVulture,
    Model::ScoutDrone,
    Model::ScrapSentinel,
    Model::SeismicScorpion,
    Model::WardenAndroid,
    Model::Waterwing,
];

pub fn layer(model: Model) -> LayerDefinition {
    match model {
        Model::AquiferBeetle => layer_aquifer_beetle(),
        Model::BuilderDrone => layer_builder_drone(),
        Model::CargoDrone => layer_cargo_drone(),
        Model::CrawlerDrone => layer_crawler_drone(),
        Model::CuratorSentinel => layer_curator_sentinel(),
        Model::CyberHound => layer_cyber_hound(),
        Model::CyberMole => layer_cyber_mole(),
        Model::CyberSteed => layer_cyber_steed(),
        Model::CyberneticGolem => layer_cybernetic_golem(),
        Model::Cyborg => layer_cyborg(),
        Model::DefectiveSentinel => layer_defective_sentinel(),
        Model::DerelictAutomaton => layer_derelict_automaton(),
        Model::ExcavatorVehicle => layer_excavator_vehicle(),
        Model::Fanghorn => layer_fanghorn(),
        Model::Frostclaw => layer_frostclaw(),
        Model::Glinthawk => layer_glinthawk(),
        Model::Grazer => layer_grazer(),
        Model::LaborerUnit => layer_laborer_unit(),
        Model::Megazord => layer_megazord(),
        Model::NomadScavenger => layer_nomad_scavenger(),
        Model::RappelHarness => layer_rappel_harness(),
        Model::Sandboard => layer_sandboard(),
        Model::Sandworm => layer_sandworm(),
        Model::ScavengerVulture => layer_scavenger_vulture(),
        Model::ScoutDrone => layer_scout_drone(),
        Model::ScrapSentinel => layer_scrap_sentinel(),
        Model::SeismicScorpion => layer_seismic_scorpion(),
        Model::WardenAndroid => layer_warden_android(),
        Model::Waterwing => layer_waterwing(),
    }
}

pub fn animate(model: Model, root: &mut ModelPart, state: &State) {
    match model {
        Model::AquiferBeetle => anim_aquifer_beetle(root, state),
        Model::BuilderDrone => anim_builder_drone(root, state),
        Model::CargoDrone => anim_cargo_drone(root, state),
        Model::CrawlerDrone => anim_crawler_drone(root, state),
        Model::CuratorSentinel => anim_curator_sentinel(root, state),
        Model::CyberHound => anim_cyber_hound(root, state),
        Model::CyberMole => anim_cyber_mole(root, state),
        Model::CyberSteed => anim_cyber_steed(root, state),
        Model::CyberneticGolem => anim_cybernetic_golem(root, state),
        Model::Cyborg => anim_cyborg(root, state),
        Model::DefectiveSentinel => anim_defective_sentinel(root, state),
        Model::DerelictAutomaton => anim_derelict_automaton(root, state),
        Model::ExcavatorVehicle => anim_excavator_vehicle(root, state),
        Model::Fanghorn => anim_fanghorn(root, state),
        Model::Frostclaw => anim_frostclaw(root, state),
        Model::Glinthawk => anim_glinthawk(root, state),
        Model::Grazer => anim_grazer(root, state),
        Model::LaborerUnit => anim_laborer_unit(root, state),
        Model::Megazord => anim_megazord(root, state),
        Model::NomadScavenger => anim_nomad_scavenger(root, state),
        Model::RappelHarness => anim_rappel_harness(root, state),
        Model::Sandboard => anim_sandboard(root, state),
        Model::Sandworm => anim_sandworm(root, state),
        Model::ScavengerVulture => anim_scavenger_vulture(root, state),
        Model::ScoutDrone => anim_scout_drone(root, state),
        Model::ScrapSentinel => anim_scrap_sentinel(root, state),
        Model::SeismicScorpion => anim_seismic_scorpion(root, state),
        Model::WardenAndroid => anim_warden_android(root, state),
        Model::Waterwing => anim_waterwing(root, state),
    }
}

fn layer_aquifer_beetle() -> LayerDefinition {
    let mut mesh = MeshDefinition::new();
    let root = mesh.root();
    mesh.add_or_replace_child(root, "carapace", CubeListBuilder::create().tex_offs(0, 0).add_box([-8.0, -6.0, -10.0], [16.0, 6.0, 20.0]).tex_offs(0, 26).add_box([-6.0, -8.0, -8.0], [12.0, 2.0, 16.0]).tex_offs(0, 44).add_box([8.0, -4.0, -6.0], [2.0, 3.0, 12.0]).tex_offs(0, 44).add_box([-10.0, -4.0, -6.0], [2.0, 3.0, 12.0]), PartPose::offset(0.0, 18.0, 0.0));
    mesh.add_or_replace_child(root, "head", CubeListBuilder::create().tex_offs(0, 48).add_box([-4.0, -3.0, -6.0], [8.0, 5.0, 6.0]).tex_offs(28, 48).add_box([-2.5, -1.0, -8.0], [5.0, 3.0, 2.0]).tex_offs(42, 48).add_box([2.5, -2.0, -11.0], [1.0, 1.0, 5.0]).tex_offs(42, 48).add_box([-3.5, -2.0, -11.0], [1.0, 1.0, 5.0]), PartPose::offset(0.0, 19.0, -10.0));
    mesh.add_or_replace_child(root, "front_left_leg", CubeListBuilder::create().tex_offs(36, 0).add_box([0.0, -1.0, -1.0], [5.0, 2.0, 2.0]).tex_offs(36, 4).add_box([4.0, 1.0, -1.0], [2.0, 5.0, 2.0]), PartPose::offset(8.0, 18.0, -6.0));
    mesh.add_or_replace_child(root, "front_right_leg", CubeListBuilder::create().tex_offs(36, 0).add_box([-5.0, -1.0, -1.0], [5.0, 2.0, 2.0]).tex_offs(36, 4).add_box([-6.0, 1.0, -1.0], [2.0, 5.0, 2.0]), PartPose::offset(-8.0, 18.0, -6.0));
    mesh.add_or_replace_child(root, "mid_left_leg", CubeListBuilder::create().tex_offs(36, 0).add_box([0.0, -1.0, -1.0], [5.0, 2.0, 2.0]).tex_offs(36, 4).add_box([4.0, 1.0, -1.0], [2.0, 5.0, 2.0]), PartPose::offset(8.0, 18.0, 0.0));
    mesh.add_or_replace_child(root, "mid_right_leg", CubeListBuilder::create().tex_offs(36, 0).add_box([-5.0, -1.0, -1.0], [5.0, 2.0, 2.0]).tex_offs(36, 4).add_box([-6.0, 1.0, -1.0], [2.0, 5.0, 2.0]), PartPose::offset(-8.0, 18.0, 0.0));
    mesh.add_or_replace_child(root, "back_left_leg", CubeListBuilder::create().tex_offs(36, 0).add_box([0.0, -1.0, -1.0], [5.0, 2.0, 2.0]).tex_offs(36, 4).add_box([4.0, 1.0, -1.0], [2.0, 5.0, 2.0]), PartPose::offset(8.0, 18.0, 6.0));
    mesh.add_or_replace_child(root, "back_right_leg", CubeListBuilder::create().tex_offs(36, 0).add_box([-5.0, -1.0, -1.0], [5.0, 2.0, 2.0]).tex_offs(36, 4).add_box([-6.0, 1.0, -1.0], [2.0, 5.0, 2.0]), PartPose::offset(-8.0, 18.0, 6.0));
    LayerDefinition::create(mesh, 64, 64)
}

fn anim_aquifer_beetle(root: &mut ModelPart, s: &State) {
    if s.is_hibernating {
        bone(root, &["carapace"]).y = 22.0;
        bone(root, &["carapace"]).x_rot = 0.0;
        bone(root, &["carapace"]).y_rot = 0.0;
        bone(root, &["head"]).y = 22.0;
        bone(root, &["head"]).z = -7.0;
        bone(root, &["head"]).x_rot = 0.4;
        bone(root, &["head"]).y_rot = 0.0;
        bone(root, &["front_left_leg"]).y = 23.0;
        bone(root, &["front_left_leg"]).z_rot = -1.2;
        bone(root, &["front_left_leg"]).x_rot = 0.5;
        bone(root, &["front_right_leg"]).y = 23.0;
        bone(root, &["front_right_leg"]).z_rot = 1.2;
        bone(root, &["front_right_leg"]).x_rot = 0.5;
        bone(root, &["mid_left_leg"]).y = 23.0;
        bone(root, &["mid_left_leg"]).z_rot = -1.3;
        bone(root, &["mid_left_leg"]).x_rot = 0.0;
        bone(root, &["mid_right_leg"]).y = 23.0;
        bone(root, &["mid_right_leg"]).z_rot = 1.3;
        bone(root, &["mid_right_leg"]).x_rot = 0.0;
        bone(root, &["back_left_leg"]).y = 23.0;
        bone(root, &["back_left_leg"]).z_rot = -1.2;
        bone(root, &["back_left_leg"]).x_rot = -0.5;
        bone(root, &["back_right_leg"]).y = 23.0;
        bone(root, &["back_right_leg"]).z_rot = 1.2;
        bone(root, &["back_right_leg"]).x_rot = -0.5;
        return;
    }
    bone(root, &["carapace"]).y = 18.0;
    bone(root, &["head"]).y = 19.0;
    bone(root, &["head"]).z = -10.0;
    bone(root, &["front_left_leg"]).y = 18.0;
    bone(root, &["front_right_leg"]).y = 18.0;
    bone(root, &["mid_left_leg"]).y = 18.0;
    bone(root, &["mid_right_leg"]).y = 18.0;
    bone(root, &["back_left_leg"]).y = 18.0;
    bone(root, &["back_right_leg"]).y = 18.0;
    bone(root, &["front_left_leg"]).z_rot = 0.0;
    bone(root, &["front_right_leg"]).z_rot = 0.0;
    bone(root, &["mid_left_leg"]).z_rot = 0.0;
    bone(root, &["mid_right_leg"]).z_rot = 0.0;
    bone(root, &["back_left_leg"]).z_rot = 0.0;
    bone(root, &["back_right_leg"]).z_rot = 0.0;
    let walk_pos = s.walk_animation_pos;
    let walk_speed = s.walk_animation_speed;
    let leg_swing_a = cos(walk_pos * 0.7) * 0.8 * walk_speed;
    let leg_swing_b = cos(walk_pos * 0.7 + PI) * 0.8 * walk_speed;
    bone(root, &["front_left_leg"]).x_rot = leg_swing_a;
    bone(root, &["front_right_leg"]).x_rot = leg_swing_b;
    bone(root, &["mid_left_leg"]).x_rot = leg_swing_b;
    bone(root, &["mid_right_leg"]).x_rot = leg_swing_a;
    bone(root, &["back_left_leg"]).x_rot = leg_swing_a;
    bone(root, &["back_right_leg"]).x_rot = leg_swing_b;
    bone(root, &["head"]).y_rot = sin(s.animation_ticks * 0.12) * 0.15;
    if s.is_steam_attacking {
        bone(root, &["carapace"]).x_rot = -0.3;
        bone(root, &["head"]).x_rot = -0.4;
        bone(root, &["head"]).y_rot = sin(s.animation_ticks * 1.5) * 0.08;
        bone(root, &["front_left_leg"]).x_rot = -0.5;
        bone(root, &["front_right_leg"]).x_rot = -0.5;
    } else {
        bone(root, &["carapace"]).x_rot = 0.0;
        bone(root, &["head"]).x_rot = 0.0;
    }
}

fn layer_builder_drone() -> LayerDefinition {
    let mut mesh = MeshDefinition::new();
    let root = mesh.root();
    let part_body = mesh.add_or_replace_child(root, "body", CubeListBuilder::create().tex_offs(0, 0).add_box([-3.0, -2.0, -3.0], [6.0, 4.0, 6.0]).tex_offs(0, 10).add_box([-1.5, 2.0, -1.5], [3.0, 2.0, 3.0]).tex_offs(0, 15).add_box([3.0, -1.0, 3.0], [3.0, 1.0, 1.0]).tex_offs(0, 15).add_box([-6.0, -1.0, 3.0], [3.0, 1.0, 1.0]).tex_offs(0, 15).add_box([3.0, -1.0, -4.0], [3.0, 1.0, 1.0]).tex_offs(0, 15).add_box([-6.0, -1.0, -4.0], [3.0, 1.0, 1.0]), PartPose::offset(0.0, 18.0, 0.0));
    mesh.add_or_replace_child(part_body, "rotor1", CubeListBuilder::create().tex_offs(16, 10).add_box([-3.0, -0.5, -0.5], [6.0, 1.0, 1.0]), PartPose::offset(4.5, -1.5, 3.5));
    mesh.add_or_replace_child(part_body, "rotor2", CubeListBuilder::create().tex_offs(16, 10).add_box([-3.0, -0.5, -0.5], [6.0, 1.0, 1.0]), PartPose::offset(-4.5, -1.5, 3.5));
    mesh.add_or_replace_child(part_body, "rotor3", CubeListBuilder::create().tex_offs(16, 10).add_box([-3.0, -0.5, -0.5], [6.0, 1.0, 1.0]), PartPose::offset(4.5, -1.5, -3.5));
    mesh.add_or_replace_child(part_body, "rotor4", CubeListBuilder::create().tex_offs(16, 10).add_box([-3.0, -0.5, -0.5], [6.0, 1.0, 1.0]), PartPose::offset(-4.5, -1.5, -3.5));
    LayerDefinition::create(mesh, 32, 32)
}

fn anim_builder_drone(root: &mut ModelPart, s: &State) {
    let spin = s.animation_ticks * 1.8;
    bone(root, &["body", "rotor1"]).y_rot = spin;
    bone(root, &["body", "rotor2"]).y_rot = -spin;
    bone(root, &["body", "rotor3"]).y_rot = -spin;
    bone(root, &["body", "rotor4"]).y_rot = spin;
}

fn layer_cargo_drone() -> LayerDefinition {
    let mut mesh = MeshDefinition::new();
    let root = mesh.root();
    let part_body = mesh.add_or_replace_child(root, "body", CubeListBuilder::create().tex_offs(0, 0).add_box([-4.0, -2.0, -4.0], [8.0, 4.0, 8.0]).tex_offs(0, 12).add_box([-2.0, 2.0, -2.0], [4.0, 2.0, 4.0]).tex_offs(0, 18).add_box([4.0, -1.0, 4.0], [3.0, 1.0, 1.0]).tex_offs(0, 18).add_box([-7.0, -1.0, 4.0], [3.0, 1.0, 1.0]).tex_offs(0, 18).add_box([4.0, -1.0, -5.0], [3.0, 1.0, 1.0]).tex_offs(0, 18).add_box([-7.0, -1.0, -5.0], [3.0, 1.0, 1.0]), PartPose::offset(0.0, 18.0, 0.0));
    mesh.add_or_replace_child(part_body, "rotor1", CubeListBuilder::create().tex_offs(16, 12).add_box([-3.5, -0.5, -0.5], [7.0, 1.0, 1.0]), PartPose::offset(5.5, -1.5, 4.5));
    mesh.add_or_replace_child(part_body, "rotor2", CubeListBuilder::create().tex_offs(16, 12).add_box([-3.5, -0.5, -0.5], [7.0, 1.0, 1.0]), PartPose::offset(-5.5, -1.5, 4.5));
    mesh.add_or_replace_child(part_body, "rotor3", CubeListBuilder::create().tex_offs(16, 12).add_box([-3.5, -0.5, -0.5], [7.0, 1.0, 1.0]), PartPose::offset(5.5, -1.5, -4.5));
    mesh.add_or_replace_child(part_body, "rotor4", CubeListBuilder::create().tex_offs(16, 12).add_box([-3.5, -0.5, -0.5], [7.0, 1.0, 1.0]), PartPose::offset(-5.5, -1.5, -4.5));
    mesh.add_or_replace_child(part_body, "cargoClaw", CubeListBuilder::create().tex_offs(0, 20).add_box([-2.5, 4.0, -2.5], [5.0, 2.0, 5.0]), PartPose::ZERO);
    LayerDefinition::create(mesh, 32, 32)
}

fn anim_cargo_drone(root: &mut ModelPart, s: &State) {
    let spin = s.animation_ticks * 2.0;
    bone(root, &["body", "rotor1"]).y_rot = spin;
    bone(root, &["body", "rotor2"]).y_rot = -spin;
    bone(root, &["body", "rotor3"]).y_rot = -spin;
    bone(root, &["body", "rotor4"]).y_rot = spin;
}

fn layer_crawler_drone() -> LayerDefinition {
    let mut mesh = MeshDefinition::new();
    let root = mesh.root();
    mesh.add_or_replace_child(root, "head", CubeListBuilder::create().tex_offs(32, 4).add_box([-4.0, -4.0, -8.0], [8.0, 8.0, 8.0]), PartPose::offset(0.0, 15.0, -3.0));
    mesh.add_or_replace_child(root, "body0", CubeListBuilder::create().tex_offs(0, 0).add_box([-3.0, -3.0, -3.0], [6.0, 6.0, 6.0]), PartPose::offset(0.0, 15.0, 0.0));
    mesh.add_or_replace_child(root, "body1", CubeListBuilder::create().tex_offs(0, 12).add_box([-5.0, -4.0, -6.0], [10.0, 8.0, 12.0]), PartPose::offset(0.0, 15.0, 9.0));
    let right_leg_builder = CubeListBuilder::create().tex_offs(18, 0).add_box([-15.0, -1.0, -1.0], [16.0, 2.0, 2.0]);
    let left_leg_builder = CubeListBuilder::create().tex_offs(18, 0).mirror().add_box([-1.0, -1.0, -1.0], [16.0, 2.0, 2.0]);
    mesh.add_or_replace_child(root, "right_hind_leg", right_leg_builder.clone(), PartPose::offset(-4.0, 15.0, 2.0));
    mesh.add_or_replace_child(root, "left_hind_leg", left_leg_builder.clone(), PartPose::offset(4.0, 15.0, 2.0));
    mesh.add_or_replace_child(root, "right_middle_hind_leg", right_leg_builder.clone(), PartPose::offset(-4.0, 15.0, 1.0));
    mesh.add_or_replace_child(root, "left_middle_hind_leg", left_leg_builder.clone(), PartPose::offset(4.0, 15.0, 1.0));
    mesh.add_or_replace_child(root, "right_middle_front_leg", right_leg_builder.clone(), PartPose::offset(-4.0, 15.0, 0.0));
    mesh.add_or_replace_child(root, "left_middle_front_leg", left_leg_builder.clone(), PartPose::offset(4.0, 15.0, 0.0));
    mesh.add_or_replace_child(root, "right_front_leg", right_leg_builder.clone(), PartPose::offset(-4.0, 15.0, -1.0));
    mesh.add_or_replace_child(root, "left_front_leg", left_leg_builder.clone(), PartPose::offset(4.0, 15.0, -1.0));
    LayerDefinition::create(mesh, 64, 32)
}

fn anim_crawler_drone(root: &mut ModelPart, s: &State) {
    if s.is_deactivated {
        bone(root, &["head"]).x_rot = 0.5;
        bone(root, &["head"]).y_rot = -0.25;
        bone(root, &["head"]).z_rot = 0.35;
        bone(root, &["right_hind_leg"]).z_rot = -0.1;
        bone(root, &["left_hind_leg"]).z_rot = 0.15;
        bone(root, &["right_middle_hind_leg"]).z_rot = -0.05;
        bone(root, &["left_middle_hind_leg"]).z_rot = 0.2;
        bone(root, &["right_middle_front_leg"]).z_rot = -0.2;
        bone(root, &["left_middle_front_leg"]).z_rot = 0.05;
        bone(root, &["right_front_leg"]).z_rot = -0.3;
        bone(root, &["left_front_leg"]).z_rot = 0.1;
        bone(root, &["right_hind_leg"]).y_rot = 0.8;
        bone(root, &["left_hind_leg"]).y_rot = -0.6;
        bone(root, &["right_middle_hind_leg"]).y_rot = 0.3;
        bone(root, &["left_middle_hind_leg"]).y_rot = -0.2;
        bone(root, &["right_middle_front_leg"]).y_rot = -0.5;
        bone(root, &["left_middle_front_leg"]).y_rot = 0.7;
        bone(root, &["right_front_leg"]).y_rot = -0.9;
        bone(root, &["left_front_leg"]).y_rot = 0.6;
        return;
    }
    bone(root, &["head"]).z_rot = 0.0;
    bone(root, &["head"]).y_rot = s.y_rot * (PI / 180.0);
    bone(root, &["head"]).x_rot = s.x_rot * (PI / 180.0);
    let leg_spread_z = PI / 4.0;
    bone(root, &["right_hind_leg"]).z_rot = -leg_spread_z * 0.74;
    bone(root, &["left_hind_leg"]).z_rot = leg_spread_z * 0.74;
    bone(root, &["right_middle_hind_leg"]).z_rot = -leg_spread_z * 0.58;
    bone(root, &["left_middle_hind_leg"]).z_rot = leg_spread_z * 0.58;
    bone(root, &["right_middle_front_leg"]).z_rot = -leg_spread_z * 0.58;
    bone(root, &["left_middle_front_leg"]).z_rot = leg_spread_z * 0.58;
    bone(root, &["right_front_leg"]).z_rot = -leg_spread_z * 0.74;
    bone(root, &["left_front_leg"]).z_rot = leg_spread_z * 0.74;
    bone(root, &["right_hind_leg"]).y_rot = PI / 4.0;
    bone(root, &["left_hind_leg"]).y_rot = -(PI / 4.0);
    bone(root, &["right_middle_hind_leg"]).y_rot = PI / 8.0;
    bone(root, &["left_middle_hind_leg"]).y_rot = -(PI / 8.0);
    bone(root, &["right_middle_front_leg"]).y_rot = -(PI / 8.0);
    bone(root, &["left_middle_front_leg"]).y_rot = PI / 8.0;
    bone(root, &["right_front_leg"]).y_rot = -(PI / 4.0);
    bone(root, &["left_front_leg"]).y_rot = PI / 4.0;
    let walk_pos = s.walk_animation_pos;
    let walk_speed = s.walk_animation_speed;
    let speed_factor = walk_pos * 0.6662;
    let swing1 = -(cos(speed_factor * 2.0) * 0.4) * walk_speed;
    let swing2 = -(cos(speed_factor * 2.0 + PI) * 0.4) * walk_speed;
    let lift1 = max(0.0, sin(speed_factor * 2.0)) * 0.35 * walk_speed;
    let lift2 = max(0.0, sin(speed_factor * 2.0 + PI)) * 0.35 * walk_speed;
    bone(root, &["right_hind_leg"]).y_rot += swing1;
    bone(root, &["left_hind_leg"]).y_rot += -swing1;
    bone(root, &["right_middle_hind_leg"]).y_rot += swing2;
    bone(root, &["left_middle_hind_leg"]).y_rot += -swing2;
    bone(root, &["right_middle_front_leg"]).y_rot += swing1;
    bone(root, &["left_middle_front_leg"]).y_rot += -swing1;
    bone(root, &["right_front_leg"]).y_rot += swing2;
    bone(root, &["left_front_leg"]).y_rot += -swing2;
    bone(root, &["right_hind_leg"]).z_rot += lift1;
    bone(root, &["left_hind_leg"]).z_rot -= lift2;
    bone(root, &["right_middle_hind_leg"]).z_rot += lift2;
    bone(root, &["left_middle_hind_leg"]).z_rot -= lift1;
    bone(root, &["right_middle_front_leg"]).z_rot += lift1;
    bone(root, &["left_middle_front_leg"]).z_rot -= lift2;
    bone(root, &["right_front_leg"]).z_rot += lift2;
    bone(root, &["left_front_leg"]).z_rot -= lift1;
}

fn layer_curator_sentinel() -> LayerDefinition {
    let mut mesh = MeshDefinition::new();
    let root = mesh.root();
    let part_body = mesh.add_or_replace_child(root, "body", CubeListBuilder::create().tex_offs(0, 16).add_box([-4.0, -12.0, -2.5], [8.0, 12.0, 5.0]).tex_offs(26, 16).add_box([-3.0, -10.0, -3.5], [6.0, 8.0, 1.0]).tex_offs(40, 16).add_box([-2.5, -11.0, 2.5], [5.0, 9.0, 2.0]), PartPose::offset(0.0, 12.0, 0.0));
    let part_head = mesh.add_or_replace_child(part_body, "head", CubeListBuilder::create().tex_offs(0, 0).add_box([-3.5, -7.0, -3.5], [7.0, 7.0, 7.0]).tex_offs(28, 0).add_box([-2.5, -9.0, -2.5], [5.0, 2.0, 5.0]), PartPose::offset(0.0, -12.0, 0.0));
    mesh.add_or_replace_child(part_head, "sensor", CubeListBuilder::create().tex_offs(48, 0).add_box([-2.0, -4.5, -4.5], [4.0, 2.0, 1.0]), PartPose::offset(0.0, 0.0, 0.0));
    mesh.add_or_replace_child(part_body, "left_arm", CubeListBuilder::create().tex_offs(26, 26).add_box([0.0, -1.0, -1.5], [3.0, 12.0, 3.0]), PartPose::offset(4.0, -11.0, 0.0));
    mesh.add_or_replace_child(part_body, "right_arm", CubeListBuilder::create().tex_offs(38, 26).add_box([-3.0, -1.0, -1.5], [3.0, 12.0, 3.0]), PartPose::offset(-4.0, -11.0, 0.0));
    mesh.add_or_replace_child(root, "left_leg", CubeListBuilder::create().tex_offs(0, 33).add_box([-1.5, 0.0, -1.5], [3.0, 12.0, 3.0]), PartPose::offset(2.0, 12.0, 0.0));
    mesh.add_or_replace_child(root, "right_leg", CubeListBuilder::create().tex_offs(12, 33).add_box([-1.5, 0.0, -1.5], [3.0, 12.0, 3.0]), PartPose::offset(-2.0, 12.0, 0.0));
    LayerDefinition::create(mesh, 64, 64)
}

fn anim_curator_sentinel(root: &mut ModelPart, s: &State) {
    let walk_pos = s.walk_animation_pos;
    let walk_speed = s.walk_animation_speed;
    bone(root, &["body", "head"]).y_rot = s.y_rot * (PI / 180.0);
    bone(root, &["body", "head"]).x_rot = s.x_rot * (PI / 180.0);
    bone(root, &["left_leg"]).x_rot = cos(walk_pos * 0.6662) * 1.2 * walk_speed;
    bone(root, &["right_leg"]).x_rot = cos(walk_pos * 0.6662 + PI) * 1.2 * walk_speed;
    bone(root, &["left_leg"]).y_rot = 0.0;
    bone(root, &["right_leg"]).y_rot = 0.0;
    bone(root, &["left_leg"]).z_rot = 0.0;
    bone(root, &["right_leg"]).z_rot = 0.0;
    if s.is_alarm_active {
        let alert_jitter = sin(s.animation_ticks * 20.0) * 0.08;
        bone(root, &["body"]).x_rot = 0.15 + alert_jitter;
        bone(root, &["body", "left_arm"]).x_rot = -1.2 + alert_jitter;
        bone(root, &["body", "right_arm"]).x_rot = -1.2 - alert_jitter;
        bone(root, &["body", "left_arm"]).z_rot = 0.3;
        bone(root, &["body", "right_arm"]).z_rot = -0.3;
        bone(root, &["body", "head", "sensor"]).x_rot = alert_jitter * 2.0;
    } else {
        bone(root, &["body"]).x_rot = 0.0;
        bone(root, &["body", "left_arm"]).x_rot = cos(walk_pos * 0.6662 + PI) * 0.6 * walk_speed;
        bone(root, &["body", "right_arm"]).x_rot = cos(walk_pos * 0.6662) * 0.6 * walk_speed;
        bone(root, &["body", "left_arm"]).z_rot = 0.0;
        bone(root, &["body", "right_arm"]).z_rot = 0.0;
        let idle_scan = sin(s.animation_ticks * 0.04) * 0.2;
        bone(root, &["body", "head"]).y_rot += idle_scan;
        bone(root, &["body", "head", "sensor"]).x_rot = 0.0;
    }
}

fn layer_cyber_hound() -> LayerDefinition {
    let mut mesh = MeshDefinition::new();
    let root = mesh.root();
    mesh.add_or_replace_child(root, "head", CubeListBuilder::create().tex_offs(0, 0).add_box([-3.0, -3.0, -2.0], [6.0, 6.0, 4.0]).tex_offs(0, 10).add_box([-1.5, -0.02, -5.0], [3.0, 3.0, 4.0]).tex_offs(16, 14).add_box([-3.0, -5.0, 0.0], [2.0, 2.0, 1.0]).tex_offs(16, 14).add_box([1.0, -5.0, 0.0], [2.0, 2.0, 1.0]).tex_offs(52, 0).add_box([-0.5, -6.0, -2.0], [1.0, 3.0, 1.0]), PartPose::offset(-1.0, 13.5, -7.0));
    mesh.add_or_replace_child(root, "body", CubeListBuilder::create().tex_offs(18, 14).add_box([-3.0, -2.0, -3.0], [6.0, 9.0, 6.0]).tex_offs(42, 14).add_box([-2.0, -3.0, -2.0], [4.0, 1.0, 4.0]), PartPose::offset_and_rotation(0.0, 14.0, 2.0, PI / 2.0, 0.0, 0.0));
    mesh.add_or_replace_child(root, "upper_body", CubeListBuilder::create().tex_offs(21, 0).add_box([-4.0, -3.0, -3.0], [8.0, 6.0, 7.0]), PartPose::offset_and_rotation(-1.0, 14.0, -3.0, PI / 2.0, 0.0, 0.0));
    mesh.add_or_replace_child(root, "right_hind_leg", CubeListBuilder::create().tex_offs(0, 18).add_box([0.0, 0.0, -1.0], [2.0, 8.0, 2.0]), PartPose::offset(-2.5, 16.0, 7.0));
    mesh.add_or_replace_child(root, "left_hind_leg", CubeListBuilder::create().tex_offs(0, 18).add_box([0.0, 0.0, -1.0], [2.0, 8.0, 2.0]), PartPose::offset(0.5, 16.0, 7.0));
    mesh.add_or_replace_child(root, "right_front_leg", CubeListBuilder::create().tex_offs(0, 18).add_box([0.0, 0.0, -1.0], [2.0, 8.0, 2.0]), PartPose::offset(-2.5, 16.0, -4.0));
    mesh.add_or_replace_child(root, "left_front_leg", CubeListBuilder::create().tex_offs(0, 18).add_box([0.0, 0.0, -1.0], [2.0, 8.0, 2.0]), PartPose::offset(0.5, 16.0, -4.0));
    mesh.add_or_replace_child(root, "tail", CubeListBuilder::create().tex_offs(9, 18).add_box([-0.5, 0.0, -0.5], [1.0, 8.0, 1.0]), PartPose::offset_and_rotation(-1.0, 12.0, 8.0, 0.62831855, 0.0, 0.0));
    LayerDefinition::create(mesh, 64, 64)
}

fn anim_cyber_hound(root: &mut ModelPart, s: &State) {
    if s.is_deactivated {
        bone(root, &["body"]).set_pos(0.0, 19.0, 2.0);
        bone(root, &["body"]).x_rot = PI / 2.0;
        bone(root, &["body"]).z_rot = 0.2;
        bone(root, &["upper_body"]).set_pos(-1.0, 19.0, -3.0);
        bone(root, &["upper_body"]).x_rot = PI / 2.0;
        bone(root, &["upper_body"]).z_rot = 0.2;
        bone(root, &["head"]).set_pos(-1.0, 19.5, -7.0);
        bone(root, &["head"]).x_rot = 0.6;
        bone(root, &["head"]).y_rot = -0.4;
        bone(root, &["head"]).z_rot = 0.3;
        bone(root, &["right_hind_leg"]).set_pos(-2.5, 22.0, 7.0);
        bone(root, &["right_hind_leg"]).x_rot = 1.2;
        bone(root, &["right_hind_leg"]).z_rot = -0.6;
        bone(root, &["left_hind_leg"]).set_pos(0.5, 22.0, 7.0);
        bone(root, &["left_hind_leg"]).x_rot = -0.8;
        bone(root, &["left_hind_leg"]).z_rot = 0.5;
        bone(root, &["right_front_leg"]).set_pos(-2.5, 22.0, -4.0);
        bone(root, &["right_front_leg"]).x_rot = -1.1;
        bone(root, &["right_front_leg"]).z_rot = -0.5;
        bone(root, &["left_front_leg"]).set_pos(0.5, 22.0, -4.0);
        bone(root, &["left_front_leg"]).x_rot = 0.9;
        bone(root, &["left_front_leg"]).z_rot = 0.6;
        bone(root, &["tail"]).set_pos(-1.0, 18.0, 8.0);
        bone(root, &["tail"]).x_rot = 0.1;
        bone(root, &["tail"]).y_rot = 0.3;
        return;
    }
    bone(root, &["body"]).z_rot = 0.0;
    bone(root, &["upper_body"]).z_rot = 0.0;
    bone(root, &["head"]).z_rot = 0.0;
    bone(root, &["right_hind_leg"]).z_rot = 0.0;
    bone(root, &["left_hind_leg"]).z_rot = 0.0;
    bone(root, &["right_front_leg"]).z_rot = 0.0;
    bone(root, &["left_front_leg"]).z_rot = 0.0;
    bone(root, &["head"]).x_rot = s.x_rot * (PI / 180.0);
    bone(root, &["head"]).y_rot = s.y_rot * (PI / 180.0);
    if s.is_sitting {
        bone(root, &["body"]).set_pos(0.0, 18.0, 0.0);
        bone(root, &["body"]).x_rot = PI / 4.0;
        bone(root, &["upper_body"]).set_pos(-1.0, 16.0, -2.0);
        bone(root, &["upper_body"]).x_rot = PI / 3.0;
        bone(root, &["head"]).set_pos(-1.0, 14.0, -4.0);
        bone(root, &["right_hind_leg"]).set_pos(-2.5, 22.0, 4.0);
        bone(root, &["right_hind_leg"]).x_rot = -(PI / 2.0);
        bone(root, &["left_hind_leg"]).set_pos(0.5, 22.0, 4.0);
        bone(root, &["left_hind_leg"]).x_rot = -(PI / 2.0);
        bone(root, &["right_front_leg"]).set_pos(-2.5, 17.0, -4.0);
        bone(root, &["right_front_leg"]).x_rot = 0.0;
        bone(root, &["left_front_leg"]).set_pos(0.5, 17.0, -4.0);
        bone(root, &["left_front_leg"]).x_rot = 0.0;
        bone(root, &["tail"]).set_pos(-1.0, 21.0, 6.0);
        bone(root, &["tail"]).x_rot = -0.3;
        bone(root, &["tail"]).y_rot = 0.0;
    } else {
        bone(root, &["body"]).set_pos(0.0, 14.0, 2.0);
        bone(root, &["body"]).x_rot = PI / 2.0;
        bone(root, &["upper_body"]).set_pos(-1.0, 14.0, -3.0);
        bone(root, &["upper_body"]).x_rot = PI / 2.0;
        bone(root, &["head"]).set_pos(-1.0, 13.5, -7.0);
        bone(root, &["right_hind_leg"]).set_pos(-2.5, 16.0, 7.0);
        bone(root, &["left_hind_leg"]).set_pos(0.5, 16.0, 7.0);
        bone(root, &["right_front_leg"]).set_pos(-2.5, 16.0, -4.0);
        bone(root, &["left_front_leg"]).set_pos(0.5, 16.0, -4.0);
        let walk_pos = s.walk_animation_pos;
        let walk_speed = s.walk_animation_speed;
        bone(root, &["body"]).y = 14.0 + abs(sin(walk_pos * 0.6662)) * 1.0 * walk_speed;
        bone(root, &["upper_body"]).y = 14.0 + abs(sin(walk_pos * 0.6662)) * 0.8 * walk_speed;
        bone(root, &["right_hind_leg"]).x_rot = cos(walk_pos * 0.6662) * 1.4 * walk_speed;
        bone(root, &["left_hind_leg"]).x_rot = cos(walk_pos * 0.6662 + PI) * 1.4 * walk_speed;
        bone(root, &["right_front_leg"]).x_rot = cos(walk_pos * 0.6662 + PI) * 1.4 * walk_speed;
        bone(root, &["left_front_leg"]).x_rot = cos(walk_pos * 0.6662) * 1.4 * walk_speed;
        bone(root, &["tail"]).set_pos(-1.0, 12.0, 8.0);
        bone(root, &["tail"]).x_rot = 0.62831855;
        bone(root, &["tail"]).y_rot = (if s.is_tame { cos(s.animation_ticks * 0.6) * 0.45 } else { 0.0 }) + cos(walk_pos * 0.6662) * 0.30 * walk_speed;
    }
}

fn layer_cyber_mole() -> LayerDefinition {
    let mut mesh = MeshDefinition::new();
    let root = mesh.root();
    let part_body = mesh.add_or_replace_child(root, "body", CubeListBuilder::create().tex_offs(0, 0).add_box([-4.0, -3.0, -6.0], [8.0, 6.0, 12.0]).tex_offs(0, 19).add_box([-5.0, -4.5, -6.5], [10.0, 3.0, 4.0]).tex_offs(0, 27).add_box([-4.5, -4.2, -2.5], [9.0, 3.0, 4.0]).tex_offs(0, 35).add_box([-4.0, -3.8, 1.5], [8.0, 2.0, 4.0]).tex_offs(0, 42).add_box([4.0, -1.0, -4.5], [2.0, 3.0, 9.0]).tex_offs(0, 55).add_box([-6.0, -1.0, -4.5], [2.0, 3.0, 9.0]).tex_offs(0, 68).add_box([-3.0, 2.8, -5.0], [6.0, 1.0, 10.0]), PartPose::offset(0.0, 18.0, 0.0));
    let part_head = mesh.add_or_replace_child(part_body, "head", CubeListBuilder::create().tex_offs(42, 0).add_box([-2.5, -2.0, -5.0], [5.0, 4.0, 5.0]).tex_offs(42, 10).add_box([-3.0, -2.8, -4.6], [6.0, 2.0, 4.0]).tex_offs(42, 17).add_box([-2.0, -1.2, -5.4], [4.0, 1.0, 1.0]).tex_offs(42, 20).add_box([-2.0, -2.0, -6.4], [4.0, 4.0, 2.0]), PartPose::offset(0.0, -0.5, -6.0));
    mesh.add_or_replace_child(part_head, "drill", CubeListBuilder::create().tex_offs(64, 0).add_box([-1.5, -1.5, -2.5], [3.0, 3.0, 3.0]).tex_offs(64, 7).add_box([-1.0, -1.0, -5.0], [2.0, 2.0, 3.0]).tex_offs(64, 13).add_box([-1.0, -1.0, -7.0], [2.0, 2.0, 2.0]).tex_offs(64, 18).add_box([-0.5, -0.5, -8.5], [1.0, 1.0, 2.0]), PartPose::offset(0.0, 0.0, -6.4));
    mesh.add_or_replace_child(part_body, "left_front_claw", CubeListBuilder::create().tex_offs(78, 0).add_box([-0.5, -1.5, -1.5], [3.0, 4.0, 4.0]).tex_offs(78, 9).add_box([0.4, -2.4, -1.2], [1.0, 1.0, 3.0]).tex_offs(78, 14).add_box([0.2, 1.5, -4.5], [4.0, 3.0, 5.0]).tex_offs(78, 23).add_box([0.4, 2.5, -7.2], [1.0, 1.0, 3.0]).tex_offs(78, 28).add_box([1.6, 2.4, -8.0], [1.0, 1.0, 4.0]).tex_offs(78, 34).add_box([2.8, 2.5, -7.2], [1.0, 1.0, 3.0]), PartPose::offset(4.8, 1.0, -3.5));
    mesh.add_or_replace_child(part_body, "right_front_claw", CubeListBuilder::create().tex_offs(98, 0).add_box([-2.5, -1.5, -1.5], [3.0, 4.0, 4.0]).tex_offs(98, 9).add_box([-1.4, -2.4, -1.2], [1.0, 1.0, 3.0]).tex_offs(98, 14).add_box([-4.2, 1.5, -4.5], [4.0, 3.0, 5.0]).tex_offs(98, 23).add_box([-1.4, 2.5, -7.2], [1.0, 1.0, 3.0]).tex_offs(98, 28).add_box([-2.6, 2.4, -8.0], [1.0, 1.0, 4.0]).tex_offs(98, 34).add_box([-3.8, 2.5, -7.2], [1.0, 1.0, 3.0]), PartPose::offset(-4.8, 1.0, -3.5));
    mesh.add_or_replace_child(part_body, "left_hind_leg", CubeListBuilder::create().tex_offs(36, 42).add_box([-0.5, -1.0, -1.5], [3.0, 3.0, 3.0]).tex_offs(36, 49).add_box([-0.5, 1.8, -2.5], [3.0, 2.0, 4.0]), PartPose::offset(4.5, 2.0, 4.0));
    mesh.add_or_replace_child(part_body, "right_hind_leg", CubeListBuilder::create().tex_offs(52, 42).add_box([-2.5, -1.0, -1.5], [3.0, 3.0, 3.0]).tex_offs(52, 49).add_box([-2.5, 1.8, -2.5], [3.0, 2.0, 4.0]), PartPose::offset(-4.5, 2.0, 4.0));
    mesh.add_or_replace_child(part_body, "exhaust", CubeListBuilder::create().tex_offs(68, 42).add_box([-2.0, -1.0, 0.0], [4.0, 2.0, 3.0]).tex_offs(68, 48).add_box([0.8, -2.0, 0.8], [1.0, 1.0, 2.0]).tex_offs(68, 52).add_box([-1.8, -2.0, 0.8], [1.0, 1.0, 2.0]).tex_offs(68, 56).add_box([-0.5, 0.0, 2.2], [1.0, 1.0, 3.0]), PartPose::offset(0.0, -1.0, 6.0));
    LayerDefinition::create(mesh, 128, 128)
}

fn anim_cyber_mole(root: &mut ModelPart, s: &State) {
    bone(root, &["body"]).x_rot = 0.0;
    bone(root, &["body"]).y_rot = 0.0;
    bone(root, &["body", "head"]).x_rot = s.x_rot * 0.017453292;
    bone(root, &["body", "head"]).y_rot = s.y_rot * 0.017453292;
    if s.is_deactivated {
        bone(root, &["body"]).y = 19.5;
        bone(root, &["body", "head"]).x_rot = 0.45;
        bone(root, &["body", "left_front_claw"]).x_rot = 0.2;
        bone(root, &["body", "right_front_claw"]).x_rot = 0.2;
        bone(root, &["body", "left_hind_leg"]).x_rot = 0.0;
        bone(root, &["body", "right_hind_leg"]).x_rot = 0.0;
        bone(root, &["body", "head", "drill"]).z_rot = 0.0;
        return;
    }
    if s.is_burrowed {
        bone(root, &["body"]).y = 22.5;
        bone(root, &["body", "head"]).x_rot = -0.15;
        bone(root, &["body", "head", "drill"]).z_rot = s.animation_ticks * 0.8;
        let dig_cycle = sin(s.animation_ticks * 0.5) * 0.45;
        bone(root, &["body", "left_front_claw"]).x_rot = 0.6 + dig_cycle;
        bone(root, &["body", "right_front_claw"]).x_rot = 0.6 - dig_cycle;
        bone(root, &["body", "left_hind_leg"]).x_rot = -0.2;
        bone(root, &["body", "right_hind_leg"]).x_rot = -0.2;
        return;
    }
    if s.is_sitting {
        bone(root, &["body"]).y = 19.5;
        bone(root, &["body", "head"]).x_rot = 0.1;
        bone(root, &["body", "left_front_claw"]).x_rot = -0.3;
        bone(root, &["body", "right_front_claw"]).x_rot = -0.3;
        bone(root, &["body", "left_hind_leg"]).x_rot = 0.5;
        bone(root, &["body", "right_hind_leg"]).x_rot = 0.5;
        bone(root, &["body", "head", "drill"]).z_rot = 0.0;
        return;
    }
    bone(root, &["body"]).y = 18.0;
    bone(root, &["body", "head", "drill"]).z_rot = s.drill_rotation;
    let walk_speed = s.walk_animation_speed;
    let walk_pos = s.walk_animation_pos;
    bone(root, &["body", "left_front_claw"]).x_rot = cos(walk_pos * 0.6662) * 1.2 * walk_speed;
    bone(root, &["body", "right_front_claw"]).x_rot = cos(walk_pos * 0.6662 + 3.1415927) * 1.2 * walk_speed;
    bone(root, &["body", "left_hind_leg"]).x_rot = cos(walk_pos * 0.6662 + 3.1415927) * 1.2 * walk_speed;
    bone(root, &["body", "right_hind_leg"]).x_rot = cos(walk_pos * 0.6662) * 1.2 * walk_speed;
}

fn layer_cyber_steed() -> LayerDefinition {
    let mut mesh = MeshDefinition::new();
    let root = mesh.root();
    mesh.add_or_replace_child(root, "body", CubeListBuilder::create().tex_offs(0, 32).add_box([-5.0, -5.0, -8.0], [10.0, 10.0, 16.0]).tex_offs(0, 58).add_box([-4.0, -6.85, -5.5], [8.0, 2.0, 5.0]).tex_offs(32, 58).add_box([-3.5, 4.85, -6.0], [7.0, 2.0, 12.0]), PartPose::offset(0.0, 11.0, -1.0));
    mesh.add_or_replace_child(root, "fuel_canister", CubeListBuilder::create().tex_offs(52, 32).add_box([-3.0, -8.2, 2.0], [6.0, 4.0, 7.0]).tex_offs(52, 43).add_box([-2.0, -6.65, 9.0], [4.0, 2.0, 2.0]).tex_offs(52, 47).add_box([-2.0, -6.65, 0.0], [4.0, 2.0, 2.0]), PartPose::offset(0.0, 11.0, -1.0));
    mesh.add_or_replace_child(root, "sonic_turret", CubeListBuilder::create().tex_offs(0, 112).add_box([-2.0, -8.85, -7.5], [4.0, 2.0, 2.0]).tex_offs(12, 112).add_box([-2.5, -9.85, -9.5], [1.5, 1.5, 3.0]).tex_offs(12, 112).add_box([1.0, -9.85, -9.5], [1.5, 1.5, 3.0]), PartPose::offset(0.0, 11.0, -1.0));
    mesh.add_or_replace_child(root, "battery_pack", CubeListBuilder::create().tex_offs(24, 112).add_box([3.5, -8.0, 1.5], [2.0, 4.0, 6.0]).tex_offs(24, 112).add_box([-5.5, -8.0, 1.5], [2.0, 4.0, 6.0]).tex_offs(40, 112).add_box([3.2, -7.0, 2.0], [0.5, 2.2, 5.0]).tex_offs(40, 112).add_box([-3.7, -7.0, 2.0], [0.5, 2.2, 5.0]), PartPose::offset(0.0, 11.0, -1.0));
    mesh.add_or_replace_child(root, "speed_overdrive", CubeListBuilder::create().tex_offs(52, 112).add_box([3.5, -3.5, 6.5], [2.0, 3.0, 4.0]).tex_offs(52, 112).add_box([-5.5, -3.5, 6.5], [2.0, 3.0, 4.0]).tex_offs(64, 112).add_box([3.8, -3.0, 10.5], [1.4, 2.0, 1.5]).tex_offs(64, 112).add_box([-5.2, -3.0, 10.5], [1.4, 2.0, 1.5]), PartPose::offset(0.0, 11.0, -1.0));
    mesh.add_or_replace_child(root, "cargo_panniers", CubeListBuilder::create().tex_offs(76, 112).add_box([5.2, -4.5, -4.5], [2.5, 6.0, 8.0]).tex_offs(76, 112).add_box([-7.7, -4.5, -4.5], [2.5, 6.0, 8.0]).tex_offs(98, 112).add_box([5.5, -3.0, -3.0], [2.4, 3.0, 5.0]).tex_offs(98, 112).add_box([-7.9, -3.0, -3.0], [2.4, 3.0, 5.0]), PartPose::offset(0.0, 11.0, -1.0));
    mesh.add_or_replace_child(root, "neck", CubeListBuilder::create().tex_offs(0, 68).add_box([-2.5, -9.0, -4.0], [5.0, 11.0, 5.0]).tex_offs(20, 68).add_box([-1.5, -8.0, 1.0], [3.0, 9.0, 2.0]), PartPose::offset(0.0, 8.0, -7.0));
    mesh.add_or_replace_child(root, "head", CubeListBuilder::create().tex_offs(0, 0).add_box([-3.5, -3.5, -4.0], [7.0, 7.0, 8.0]).tex_offs(30, 0).add_box([-2.5, -1.5, -10.0], [5.0, 5.0, 6.0]).tex_offs(52, 0).add_box([-3.0, -2.5, -6.15], [6.0, 2.0, 2.0]).tex_offs(0, 15).add_box([-4.5, -6.5, -2.0], [2.0, 4.0, 8.0]).tex_offs(20, 15).add_box([2.5, -6.5, -2.0], [2.0, 4.0, 8.0]).tex_offs(40, 15).add_box([-2.0, -4.5, -7.0], [4.0, 2.0, 5.0]), PartPose::offset(0.0, 0.0, -11.0));
    mesh.add_or_replace_child(root, "right_front_leg", CubeListBuilder::create().tex_offs(64, 68).add_box([-2.0, -1.0, -2.0], [4.0, 7.0, 4.0]).tex_offs(64, 79).add_box([-1.5, 6.0, -1.5], [3.0, 5.0, 3.0]).tex_offs(64, 87).add_box([-2.0, 11.0, -2.5], [4.0, 2.0, 5.0]), PartPose::offset(-4.0, 11.0, -6.0));
    mesh.add_or_replace_child(root, "left_front_leg", CubeListBuilder::create().tex_offs(80, 68).add_box([-2.0, -1.0, -2.0], [4.0, 7.0, 4.0]).tex_offs(80, 79).add_box([-1.5, 6.0, -1.5], [3.0, 5.0, 3.0]).tex_offs(80, 87).add_box([-2.0, 11.0, -2.5], [4.0, 2.0, 5.0]), PartPose::offset(4.0, 11.0, -6.0));
    mesh.add_or_replace_child(root, "right_hind_leg", CubeListBuilder::create().tex_offs(96, 68).add_box([-2.5, -1.0, -2.5], [5.0, 7.0, 5.0]).tex_offs(96, 80).add_box([-1.5, 6.0, -1.5], [3.0, 5.0, 3.0]).tex_offs(96, 88).add_box([-2.0, 11.0, -2.5], [4.0, 2.0, 5.0]), PartPose::offset(-4.0, 11.0, 5.0));
    mesh.add_or_replace_child(root, "left_hind_leg", CubeListBuilder::create().tex_offs(112, 68).add_box([-2.5, -1.0, -2.5], [5.0, 7.0, 5.0]).tex_offs(112, 80).add_box([-1.5, 6.0, -1.5], [3.0, 5.0, 3.0]).tex_offs(112, 88).add_box([-2.0, 11.0, -2.5], [4.0, 2.0, 5.0]), PartPose::offset(4.0, 11.0, 5.0));
    mesh.add_or_replace_child(root, "tail", CubeListBuilder::create().tex_offs(0, 96).add_box([-1.0, 0.0, 0.0], [2.0, 9.0, 2.0]).tex_offs(8, 96).add_box([-1.5, 9.0, -0.5], [3.0, 4.0, 3.0]), PartPose::offset(0.0, 9.0, 7.0));
    LayerDefinition::create(mesh, 128, 128)
}

fn anim_cyber_steed(root: &mut ModelPart, s: &State) {
    bone(root, &["fuel_canister"]).visible = !s.is_canister_exploded;
    bone(root, &["sonic_turret"]).visible = s.has_sonic_turret && !s.is_deactivated;
    bone(root, &["battery_pack"]).visible = s.has_battery_pack && !s.is_deactivated;
    bone(root, &["speed_overdrive"]).visible = s.has_speed_overdrive && !s.is_deactivated;
    bone(root, &["cargo_panniers"]).visible = s.has_cargo_panniers && !s.is_deactivated;
    if s.is_deactivated {
        bone(root, &["body"]).set_pos(0.0, 20.0, -1.0);
        bone(root, &["body"]).x_rot = 0.05;
        bone(root, &["body"]).z_rot = 0.15;
        bone(root, &["fuel_canister"]).set_pos(0.0, 20.0, -1.0);
        bone(root, &["fuel_canister"]).x_rot = 0.05;
        bone(root, &["fuel_canister"]).z_rot = 0.15;
        bone(root, &["sonic_turret"]).set_pos(0.0, 20.0, -1.0);
        bone(root, &["sonic_turret"]).x_rot = 0.05;
        bone(root, &["sonic_turret"]).z_rot = 0.15;
        bone(root, &["battery_pack"]).set_pos(0.0, 20.0, -1.0);
        bone(root, &["battery_pack"]).x_rot = 0.05;
        bone(root, &["battery_pack"]).z_rot = 0.15;
        bone(root, &["speed_overdrive"]).set_pos(0.0, 20.0, -1.0);
        bone(root, &["speed_overdrive"]).x_rot = 0.05;
        bone(root, &["speed_overdrive"]).z_rot = 0.15;
        bone(root, &["cargo_panniers"]).set_pos(0.0, 20.0, -1.0);
        bone(root, &["cargo_panniers"]).x_rot = 0.05;
        bone(root, &["cargo_panniers"]).z_rot = 0.15;
        bone(root, &["neck"]).set_pos(0.0, 19.0, -7.0);
        bone(root, &["neck"]).x_rot = 0.8;
        bone(root, &["neck"]).z_rot = 0.2;
        bone(root, &["head"]).set_pos(0.0, 21.0, -13.0);
        bone(root, &["head"]).x_rot = 0.2;
        bone(root, &["head"]).y_rot = -0.3;
        bone(root, &["head"]).z_rot = 0.2;
        bone(root, &["right_front_leg"]).set_pos(-4.0, 22.0, -6.0);
        bone(root, &["right_front_leg"]).x_rot = 1.3;
        bone(root, &["right_front_leg"]).z_rot = -0.5;
        bone(root, &["left_front_leg"]).set_pos(4.0, 22.0, -6.0);
        bone(root, &["left_front_leg"]).x_rot = 1.1;
        bone(root, &["left_front_leg"]).z_rot = 0.4;
        bone(root, &["right_hind_leg"]).set_pos(-4.0, 22.0, 5.0);
        bone(root, &["right_hind_leg"]).x_rot = -1.2;
        bone(root, &["right_hind_leg"]).z_rot = -0.6;
        bone(root, &["left_hind_leg"]).set_pos(4.0, 22.0, 5.0);
        bone(root, &["left_hind_leg"]).x_rot = -1.0;
        bone(root, &["left_hind_leg"]).z_rot = 0.5;
        bone(root, &["tail"]).set_pos(0.0, 20.0, 7.0);
        bone(root, &["tail"]).x_rot = 0.2;
        return;
    }
    if s.is_sitting {
        bone(root, &["body"]).set_pos(0.0, 16.0, -1.0);
        bone(root, &["body"]).x_rot = 0.0;
        bone(root, &["body"]).z_rot = 0.0;
        bone(root, &["fuel_canister"]).set_pos(0.0, 16.0, -1.0);
        bone(root, &["fuel_canister"]).x_rot = 0.0;
        bone(root, &["fuel_canister"]).z_rot = 0.0;
        bone(root, &["sonic_turret"]).set_pos(0.0, 16.0, -1.0);
        bone(root, &["sonic_turret"]).x_rot = 0.0;
        bone(root, &["sonic_turret"]).z_rot = 0.0;
        bone(root, &["battery_pack"]).set_pos(0.0, 16.0, -1.0);
        bone(root, &["battery_pack"]).x_rot = 0.0;
        bone(root, &["battery_pack"]).z_rot = 0.0;
        bone(root, &["speed_overdrive"]).set_pos(0.0, 16.0, -1.0);
        bone(root, &["speed_overdrive"]).x_rot = 0.0;
        bone(root, &["speed_overdrive"]).z_rot = 0.0;
        bone(root, &["cargo_panniers"]).set_pos(0.0, 16.0, -1.0);
        bone(root, &["cargo_panniers"]).x_rot = 0.0;
        bone(root, &["cargo_panniers"]).z_rot = 0.0;
        bone(root, &["neck"]).set_pos(0.0, 13.0, -7.0);
        bone(root, &["neck"]).x_rot = 0.3;
        bone(root, &["neck"]).z_rot = 0.0;
        bone(root, &["head"]).set_pos(0.0, 7.0, -11.0);
        bone(root, &["head"]).x_rot = 0.1;
        bone(root, &["head"]).y_rot = 0.0;
        bone(root, &["head"]).z_rot = 0.0;
        bone(root, &["right_front_leg"]).set_pos(-4.0, 18.0, -6.0);
        bone(root, &["right_front_leg"]).x_rot = 1.0;
        bone(root, &["right_front_leg"]).z_rot = -0.1;
        bone(root, &["left_front_leg"]).set_pos(4.0, 18.0, -6.0);
        bone(root, &["left_front_leg"]).x_rot = 1.0;
        bone(root, &["left_front_leg"]).z_rot = 0.1;
        bone(root, &["right_hind_leg"]).set_pos(-4.0, 18.0, 5.0);
        bone(root, &["right_hind_leg"]).x_rot = -1.0;
        bone(root, &["right_hind_leg"]).z_rot = -0.1;
        bone(root, &["left_hind_leg"]).set_pos(4.0, 18.0, 5.0);
        bone(root, &["left_hind_leg"]).x_rot = -1.0;
        bone(root, &["left_hind_leg"]).z_rot = 0.1;
        bone(root, &["tail"]).set_pos(0.0, 14.0, 7.0);
        bone(root, &["tail"]).x_rot = 0.2;
        return;
    }
    bone(root, &["body"]).set_pos(0.0, 11.0, -1.0);
    bone(root, &["body"]).x_rot = 0.0;
    bone(root, &["body"]).z_rot = 0.0;
    bone(root, &["fuel_canister"]).set_pos(0.0, 11.0, -1.0);
    bone(root, &["fuel_canister"]).x_rot = 0.0;
    bone(root, &["fuel_canister"]).z_rot = 0.0;
    bone(root, &["sonic_turret"]).set_pos(0.0, 11.0, -1.0);
    bone(root, &["sonic_turret"]).x_rot = 0.0;
    bone(root, &["sonic_turret"]).z_rot = 0.0;
    bone(root, &["battery_pack"]).set_pos(0.0, 11.0, -1.0);
    bone(root, &["battery_pack"]).x_rot = 0.0;
    bone(root, &["battery_pack"]).z_rot = 0.0;
    bone(root, &["speed_overdrive"]).set_pos(0.0, 11.0, -1.0);
    bone(root, &["speed_overdrive"]).x_rot = 0.0;
    bone(root, &["speed_overdrive"]).z_rot = 0.0;
    bone(root, &["cargo_panniers"]).set_pos(0.0, 11.0, -1.0);
    bone(root, &["cargo_panniers"]).x_rot = 0.0;
    bone(root, &["cargo_panniers"]).z_rot = 0.0;
    bone(root, &["neck"]).set_pos(0.0, 8.0, -7.0);
    bone(root, &["neck"]).x_rot = 0.2;
    bone(root, &["neck"]).z_rot = 0.0;
    bone(root, &["head"]).set_pos(0.0, 0.0, -11.0);
    bone(root, &["head"]).x_rot = 0.1;
    bone(root, &["head"]).y_rot = 0.0;
    bone(root, &["head"]).z_rot = 0.0;
    bone(root, &["right_front_leg"]).set_pos(-4.0, 11.0, -6.0);
    bone(root, &["left_front_leg"]).set_pos(4.0, 11.0, -6.0);
    bone(root, &["right_hind_leg"]).set_pos(-4.0, 11.0, 5.0);
    bone(root, &["left_hind_leg"]).set_pos(4.0, 11.0, 5.0);
    bone(root, &["tail"]).set_pos(0.0, 9.0, 7.0);
    let limb_swing = s.walk_animation_pos;
    let limb_swing_amount = s.walk_animation_speed;
    bone(root, &["right_front_leg"]).x_rot = cos(limb_swing * 0.6662 + PI) * 1.0 * limb_swing_amount;
    bone(root, &["left_front_leg"]).x_rot = cos(limb_swing * 0.6662) * 1.0 * limb_swing_amount;
    bone(root, &["right_hind_leg"]).x_rot = cos(limb_swing * 0.6662) * 1.0 * limb_swing_amount;
    bone(root, &["left_hind_leg"]).x_rot = cos(limb_swing * 0.6662 + PI) * 1.0 * limb_swing_amount;
    bone(root, &["tail"]).z_rot = cos(s.animation_ticks * 0.15) * 0.1;
    bone(root, &["tail"]).x_rot = 0.35 + sin(s.animation_ticks * 0.1) * 0.05;
    bone(root, &["neck"]).x_rot = 0.2 + sin(limb_swing * 0.6662) * 0.1 * limb_swing_amount;
    bone(root, &["head"]).x_rot = 0.1 - sin(limb_swing * 0.6662) * 0.08 * limb_swing_amount;
}

fn layer_cybernetic_golem() -> LayerDefinition {
    let mut mesh = MeshDefinition::new();
    let root = mesh.root();
    mesh.add_or_replace_child(root, "head", CubeListBuilder::create().tex_offs(0, 0).add_box([-4.0, -12.0, -5.5], [8.0, 10.0, 8.0]).tex_offs(24, 0).add_box([-1.0, -5.0, -7.5], [2.0, 4.0, 2.0]), PartPose::offset(0.0, -7.0, -2.0));
    mesh.add_or_replace_child(root, "body", CubeListBuilder::create().tex_offs(0, 40).add_box([-9.0, -2.0, -6.0], [18.0, 12.0, 11.0]).tex_offs(0, 70).add_box_with([-4.5, 10.0, -3.0], [9.0, 5.0, 6.0], CubeDeformation::new(0.5)), PartPose::offset(0.0, -7.0, 0.0));
    mesh.add_or_replace_child(root, "right_arm", CubeListBuilder::create().tex_offs(60, 21).add_box([-13.0, -2.5, -3.0], [4.0, 30.0, 6.0]), PartPose::offset(0.0, -7.0, 0.0));
    mesh.add_or_replace_child(root, "left_arm", CubeListBuilder::create().tex_offs(60, 58).add_box([9.0, -2.5, -3.0], [4.0, 30.0, 6.0]), PartPose::offset(0.0, -7.0, 0.0));
    mesh.add_or_replace_child(root, "right_leg", CubeListBuilder::create().tex_offs(37, 0).add_box([-3.5, -3.0, -3.0], [6.0, 16.0, 5.0]), PartPose::offset(-4.0, 11.0, 0.0));
    mesh.add_or_replace_child(root, "left_leg", CubeListBuilder::create().tex_offs(60, 0).mirror().add_box([-3.5, -3.0, -3.0], [6.0, 16.0, 5.0]), PartPose::offset(5.0, 11.0, 0.0));
    LayerDefinition::create(mesh, 128, 128)
}

fn anim_cybernetic_golem(root: &mut ModelPart, s: &State) {
    let walk_pos = s.walk_animation_pos;
    let walk_speed = s.walk_animation_speed;
    bone(root, &["head"]).y_rot = s.y_rot * (PI / 180.0);
    bone(root, &["head"]).x_rot = s.x_rot * (PI / 180.0);
    bone(root, &["right_leg"]).x_rot = -1.5 * triangle_wave(walk_pos, 13.0) * walk_speed;
    bone(root, &["left_leg"]).x_rot = 1.5 * triangle_wave(walk_pos, 13.0) * walk_speed;
    bone(root, &["right_leg"]).y_rot = 0.0;
    bone(root, &["left_leg"]).y_rot = 0.0;
    bone(root, &["right_arm"]).x_rot = (-0.2 + 1.5 * triangle_wave(walk_pos, 13.0)) * walk_speed;
    bone(root, &["left_arm"]).x_rot = (-0.2 - 1.5 * triangle_wave(walk_pos, 13.0)) * walk_speed;
    bone(root, &["right_arm"]).z_rot = 0.0;
    bone(root, &["left_arm"]).z_rot = 0.0;
    bone(root, &["body"]).x_rot = 0.0;
    bone(root, &["body"]).z_rot = 0.0;
    let idle_ticks = s.animation_ticks;
    let idle_wave = sin(idle_ticks * 0.05) * 0.025;
    bone(root, &["body"]).x_rot += idle_wave;
    bone(root, &["right_arm"]).x_rot += idle_wave * 0.5;
    bone(root, &["left_arm"]).x_rot += idle_wave * 0.5;
    bone(root, &["head"]).x_rot += idle_wave * 0.8;
    if s.attack_anim_ticks > 0.0 {
        let progress = (10.0 - s.attack_anim_ticks) / 10.0;
        bone(root, &["right_arm"]).x_rot = -2.0 + sin(progress * PI) * 1.8;
    }
    if s.is_overdrive {
        bone(root, &["body"]).x_rot = 0.25;
        bone(root, &["head"]).x_rot += 0.20;
        let sprint_speed = walk_speed * 1.5;
        bone(root, &["right_arm"]).x_rot = (-0.3 + 2.0 * triangle_wave(walk_pos * 1.8, 13.0)) * sprint_speed;
        bone(root, &["left_arm"]).x_rot = (-0.3 - 2.0 * triangle_wave(walk_pos * 1.8, 13.0)) * sprint_speed;
        let jitter = sin(s.animation_ticks * 24.0) * 0.04;
        bone(root, &["body"]).z_rot = jitter;
        bone(root, &["right_arm"]).z_rot = 0.15 + jitter;
        bone(root, &["left_arm"]).z_rot = -0.15 - jitter;
    } else if s.heat > 0.05 {
        let breath = sin(s.animation_ticks * 0.15) * 0.03 * s.heat;
        bone(root, &["body"]).x_rot = breath;
    }
}

fn layer_cyborg() -> LayerDefinition {
    let mut mesh = MeshDefinition::new();
    let root = mesh.root();
    let part_head = mesh.add_or_replace_child(root, "head", CubeListBuilder::create().tex_offs(0, 0).add_box([-4.0, -8.0, -4.0], [8.0, 8.0, 8.0]), PartPose::offset(0.0, 0.0, 0.0));
    mesh.add_or_replace_child(part_head, "visor", CubeListBuilder::create().tex_offs(32, 0).add_box([-4.0, -6.0, -4.2], [8.0, 3.0, 1.0]), PartPose::offset(0.0, 0.0, 0.0));
    mesh.add_or_replace_child(root, "body", CubeListBuilder::create().tex_offs(16, 16).add_box([-4.0, 0.0, -2.0], [8.0, 12.0, 4.0]).tex_offs(16, 32).add_box_with([-4.0, 0.0, -2.0], [8.0, 12.0, 4.0], CubeDeformation::new(0.25)).tex_offs(0, 32).add_box([-2.0, 2.0, 2.0], [4.0, 8.0, 2.0]), PartPose::offset(0.0, 0.0, 0.0));
    mesh.add_or_replace_child(root, "right_arm", CubeListBuilder::create().tex_offs(40, 16).add_box([-3.0, -2.0, -2.0], [4.0, 12.0, 4.0]).tex_offs(40, 32).add_box_with([-3.0, -2.0, -2.0], [4.0, 12.0, 4.0], CubeDeformation::new(0.25)), PartPose::offset(-5.0, 2.0, 0.0));
    mesh.add_or_replace_child(root, "left_arm", CubeListBuilder::create().tex_offs(32, 48).add_box([-1.0, -2.0, -2.0], [4.0, 12.0, 4.0]).tex_offs(48, 48).add_box_with([-1.0, -2.0, -2.0], [4.0, 12.0, 4.0], CubeDeformation::new(0.25)), PartPose::offset(5.0, 2.0, 0.0));
    mesh.add_or_replace_child(root, "right_leg", CubeListBuilder::create().tex_offs(0, 16).add_box([-2.0, 0.0, -2.0], [4.0, 12.0, 4.0]), PartPose::offset(-1.9, 12.0, 0.0));
    mesh.add_or_replace_child(root, "left_leg", CubeListBuilder::create().tex_offs(16, 48).add_box([-2.0, 0.0, -2.0], [4.0, 12.0, 4.0]), PartPose::offset(1.9, 12.0, 0.0));
    LayerDefinition::create(mesh, 64, 64)
}

fn anim_cyborg(root: &mut ModelPart, s: &State) {
    let walk_pos = s.walk_animation_pos;
    let walk_speed = s.walk_animation_speed;
    bone(root, &["head"]).y_rot = s.y_rot * (PI / 180.0);
    bone(root, &["head"]).x_rot = s.x_rot * (PI / 180.0);
    bone(root, &["right_leg"]).x_rot = cos(walk_pos * 0.6662) * 1.4 * walk_speed;
    bone(root, &["left_leg"]).x_rot = cos(walk_pos * 0.6662 + PI) * 1.4 * walk_speed;
    bone(root, &["right_leg"]).y_rot = 0.0;
    bone(root, &["left_leg"]).y_rot = 0.0;
    if s.is_working {
        bone(root, &["right_arm"]).x_rot = -1.2 + sin(s.animation_ticks * 0.8) * 0.35;
        bone(root, &["right_arm"]).y_rot = -0.2;
        bone(root, &["left_arm"]).x_rot = -0.8 + cos(s.animation_ticks * 0.8) * 0.15;
        bone(root, &["left_arm"]).y_rot = 0.2;
    } else {
        bone(root, &["right_arm"]).x_rot = cos(walk_pos * 0.6662 + PI) * 2.0 * walk_speed * 0.5;
        bone(root, &["right_arm"]).y_rot = 0.0;
        bone(root, &["right_arm"]).z_rot = 0.0;
        bone(root, &["left_arm"]).x_rot = cos(walk_pos * 0.6662) * 2.0 * walk_speed * 0.5;
        bone(root, &["left_arm"]).y_rot = 0.0;
        bone(root, &["left_arm"]).z_rot = 0.0;
    }
    let breathe = sin(s.animation_ticks * 0.05) * 0.02;
    bone(root, &["body"]).y_rot = breathe;
    bone(root, &["head", "visor"]).visible = true;
}

fn layer_defective_sentinel() -> LayerDefinition {
    let mut mesh = MeshDefinition::new();
    let root = mesh.root();
    let part_body = mesh.add_or_replace_child(root, "body", CubeListBuilder::create().tex_offs(0, 0).add_box([-5.0, -12.0, -4.0], [10.0, 12.0, 8.0]).tex_offs(0, 20).add_box([-4.0, -11.0, -5.0], [8.0, 7.0, 1.0]).tex_offs(20, 20).add_box([-2.0, -9.0, -5.5], [4.0, 3.0, 1.0]).tex_offs(36, 0).add_box([-3.5, -10.0, 4.0], [7.0, 8.0, 3.0]).tex_offs(56, 0).add_box([5.0, -14.0, -1.0], [1.0, 4.0, 2.0]).tex_offs(56, 0).add_box([-6.0, -14.0, -1.0], [1.0, 4.0, 2.0]), PartPose::offset(0.0, 12.0, 0.0));
    mesh.add_or_replace_child(part_body, "crest", CubeListBuilder::create().tex_offs(0, 28).add_box([-4.5, -2.0, -3.0], [9.0, 4.0, 5.0]), PartPose::offset(0.0, -12.0, -2.0));
    mesh.add_or_replace_child(part_body, "left_arm", CubeListBuilder::create().tex_offs(32, 20).add_box([0.0, -1.0, -2.0], [3.0, 6.0, 4.0]).tex_offs(48, 20).add_box([0.0, 5.0, -2.0], [3.0, 6.0, 4.0]).tex_offs(0, 38).add_box([0.5, 11.0, -1.5], [2.0, 3.0, 3.0]), PartPose::offset(5.5, -9.0, 0.0));
    mesh.add_or_replace_child(part_body, "right_arm", CubeListBuilder::create().tex_offs(12, 38).add_box([-3.0, -1.0, -2.0], [3.0, 6.0, 4.0]).tex_offs(28, 38).add_box([-3.5, 5.0, -2.5], [4.0, 8.0, 5.0]), PartPose::offset(-5.5, -9.0, 0.0));
    mesh.add_or_replace_child(root, "left_leg", CubeListBuilder::create().tex_offs(48, 32).add_box([-1.5, 0.0, -1.5], [3.0, 6.0, 3.0]).tex_offs(0, 48).add_box([-2.0, 6.0, -3.0], [4.0, 6.0, 5.0]), PartPose::offset(2.5, 12.0, 0.0));
    mesh.add_or_replace_child(root, "right_leg", CubeListBuilder::create().tex_offs(48, 42).add_box([-1.5, 0.0, -1.5], [3.0, 6.0, 3.0]).tex_offs(20, 48).add_box([-2.0, 6.0, -3.0], [4.0, 6.0, 5.0]), PartPose::offset(-2.5, 12.0, 0.0));
    LayerDefinition::create(mesh, 64, 64)
}

fn anim_defective_sentinel(root: &mut ModelPart, s: &State) {
    let walk_pos = s.walk_animation_pos;
    let walk_speed = s.walk_animation_speed;
    bone(root, &["body"]).y = 12.0;
    bone(root, &["body"]).y_rot = s.y_rot * (PI / 180.0) * 0.25;
    bone(root, &["body", "crest"]).x_rot = -0.2 + (s.x_rot * (PI / 180.0) * 0.4);
    bone(root, &["left_leg"]).y = 12.0;
    bone(root, &["right_leg"]).y = 12.0;
    bone(root, &["left_leg"]).x_rot = cos(walk_pos * 0.6662) * 1.3 * walk_speed;
    bone(root, &["right_leg"]).x_rot = cos(walk_pos * 0.6662 + PI) * 1.3 * walk_speed;
    bone(root, &["left_leg"]).y_rot = 0.0;
    bone(root, &["right_leg"]).y_rot = 0.0;
    bone(root, &["body", "left_arm"]).z_rot = 0.0;
    bone(root, &["body", "right_arm"]).z_rot = 0.0;
    bone(root, &["body", "left_arm"]).y_rot = 0.0;
    bone(root, &["body", "right_arm"]).y_rot = 0.0;
    bone(root, &["body", "left_arm"]).x_rot = cos(walk_pos * 0.6662 + PI) * 0.8 * walk_speed;
    bone(root, &["body", "right_arm"]).x_rot = cos(walk_pos * 0.6662) * 0.8 * walk_speed;
    if s.twitch_ticks > 0.0 {
        let twitch = sin(s.animation_ticks * 12.0) * 0.3;
        bone(root, &["body"]).z_rot = twitch;
        bone(root, &["body", "crest"]).z_rot = -twitch * 1.5;
        bone(root, &["body", "right_arm"]).x_rot += twitch * 2.0;
        bone(root, &["body", "left_arm"]).z_rot += abs(twitch);
    } else {
        bone(root, &["body"]).z_rot = 0.0;
        bone(root, &["body", "crest"]).z_rot = 0.0;
    }
    if s.is_charging {
        let jitter = sin(s.animation_ticks * 8.0) * 0.15;
        bone(root, &["body", "left_arm"]).x_rot = -1.4 + jitter;
        bone(root, &["body", "left_arm"]).z_rot = 0.4;
        bone(root, &["body", "right_arm"]).x_rot = -1.4 - jitter;
        bone(root, &["body", "right_arm"]).z_rot = -0.4;
        bone(root, &["body", "crest"]).x_rot = -0.5;
    }
}

fn layer_derelict_automaton() -> LayerDefinition {
    let mut mesh = MeshDefinition::new();
    let root = mesh.root();
    let part_body = mesh.add_or_replace_child(root, "body", CubeListBuilder::create().tex_offs(0, 16).add_box([-4.0, -12.0, -3.0], [8.0, 12.0, 6.0]).tex_offs(28, 16).add_box([-2.0, -8.0, -3.5], [4.0, 5.0, 1.0]).tex_offs(38, 16).add_box([-3.0, -11.0, 3.0], [6.0, 8.0, 2.0]), PartPose::offset(0.0, 12.0, 0.0));
    mesh.add_or_replace_child(part_body, "head", CubeListBuilder::create().tex_offs(0, 0).add_box([-4.0, -8.0, -4.0], [8.0, 8.0, 8.0]).tex_offs(32, 0).add_box([-3.0, -5.0, -4.5], [6.0, 2.0, 1.0]).tex_offs(46, 0).add_box([2.0, -12.0, -1.0], [1.0, 4.0, 1.0]), PartPose::offset(0.0, -12.0, 0.0));
    mesh.add_or_replace_child(part_body, "left_arm", CubeListBuilder::create().tex_offs(28, 26).add_box([0.0, -1.0, -1.5], [2.0, 6.0, 3.0]).tex_offs(38, 26).add_box([0.5, 5.0, -1.0], [1.0, 7.0, 2.0]), PartPose::offset(4.5, -10.0, 0.0));
    mesh.add_or_replace_child(part_body, "right_arm", CubeListBuilder::create().tex_offs(44, 26).add_box([-2.0, -1.0, -1.5], [2.0, 4.0, 3.0]).tex_offs(54, 26).add_box([-1.5, 3.0, -0.5], [1.0, 4.0, 1.0]), PartPose::offset(-4.5, -10.0, 0.0));
    mesh.add_or_replace_child(root, "left_leg", CubeListBuilder::create().tex_offs(0, 36).add_box([-1.5, 0.0, -1.5], [3.0, 8.0, 3.0]).tex_offs(12, 36).add_box([-2.0, 8.0, -3.0], [4.0, 4.0, 5.0]), PartPose::offset(2.0, 12.0, 0.0));
    mesh.add_or_replace_child(root, "right_leg", CubeListBuilder::create().tex_offs(0, 47).add_box([-1.5, 0.0, -1.5], [3.0, 8.0, 3.0]).tex_offs(12, 47).add_box([-2.0, 8.0, -3.0], [4.0, 4.0, 5.0]), PartPose::offset(-2.0, 12.0, 0.0));
    LayerDefinition::create(mesh, 64, 64)
}

fn anim_derelict_automaton(root: &mut ModelPart, s: &State) {
    if s.is_deactivated {
        bone(root, &["body"]).x_rot = 0.35;
        bone(root, &["body"]).z_rot = -0.1;
        bone(root, &["body", "head"]).x_rot = 0.6;
        bone(root, &["body", "head"]).y_rot = -0.3;
        bone(root, &["body", "head"]).z_rot = 0.2;
        bone(root, &["left_leg"]).x_rot = 0.1;
        bone(root, &["left_leg"]).y_rot = 0.0;
        bone(root, &["left_leg"]).z_rot = 0.1;
        bone(root, &["right_leg"]).x_rot = -0.1;
        bone(root, &["right_leg"]).y_rot = 0.0;
        bone(root, &["right_leg"]).z_rot = -0.1;
        bone(root, &["body", "left_arm"]).x_rot = -0.1;
        bone(root, &["body", "left_arm"]).z_rot = 0.2;
        bone(root, &["body", "right_arm"]).x_rot = 0.2;
        bone(root, &["body", "right_arm"]).z_rot = -0.15;
        return;
    }
    bone(root, &["body"]).z_rot = 0.0;
    bone(root, &["body", "head"]).z_rot = 0.0;
    bone(root, &["left_leg"]).z_rot = 0.0;
    bone(root, &["right_leg"]).z_rot = 0.0;
    let walk_pos = s.walk_animation_pos;
    let walk_speed = s.walk_animation_speed;
    bone(root, &["body", "head"]).y_rot = s.y_rot * (PI / 180.0);
    bone(root, &["body", "head"]).x_rot = s.x_rot * (PI / 180.0);
    bone(root, &["left_leg"]).x_rot = cos(walk_pos * 0.6662) * 1.4 * walk_speed;
    bone(root, &["right_leg"]).x_rot = cos(walk_pos * 0.6662 + PI) * 1.4 * walk_speed;
    bone(root, &["left_leg"]).y_rot = 0.0;
    bone(root, &["right_leg"]).y_rot = 0.0;
    bone(root, &["body", "left_arm"]).x_rot = cos(walk_pos * 0.6662 + PI) * 0.8 * walk_speed;
    bone(root, &["body", "left_arm"]).z_rot = 0.0;
    bone(root, &["body", "right_arm"]).x_rot = cos(walk_pos * 0.6662) * 0.5 * walk_speed;
    bone(root, &["body", "right_arm"]).z_rot = 0.0;
    bone(root, &["body"]).x_rot = 0.0;
    let idle_breathing = sin(s.animation_ticks * 0.08) * 0.03;
    let idle_scan = cos(s.animation_ticks * 0.04) * 0.05;
    bone(root, &["body", "head"]).x_rot += idle_breathing;
    bone(root, &["body", "head"]).y_rot += idle_scan;
    bone(root, &["body"]).x_rot = idle_breathing * 0.5;
    bone(root, &["body", "left_arm"]).x_rot += sin(s.animation_ticks * 0.06) * 0.04;
    bone(root, &["body", "right_arm"]).x_rot += cos(s.animation_ticks * 0.06) * 0.04;
    if s.is_overcharging {
        let jitter = sin(s.animation_ticks * 15.0) * 0.12;
        bone(root, &["body"]).x_rot = jitter;
        bone(root, &["body", "head"]).x_rot = -0.3 + jitter;
        bone(root, &["body", "left_arm"]).z_rot = 0.45 + jitter;
        bone(root, &["body", "right_arm"]).z_rot = -0.45 - jitter;
    }
}

fn layer_excavator_vehicle() -> LayerDefinition {
    let mut mesh = MeshDefinition::new();
    let root = mesh.root();
    let part_chassis = mesh.add_or_replace_child(root, "chassis", CubeListBuilder::create().tex_offs(0, 0).add_box([-12.0, -8.0, -14.0], [24.0, 6.0, 28.0]).tex_offs(106, 0).add_box([-11.0, -6.0, 14.0], [22.0, 5.0, 3.0]).tex_offs(106, 10).add_box([-8.0, -12.0, -15.0], [16.0, 8.0, 2.0]).tex_offs(144, 10).add_box([-9.0, -18.0, -14.0], [2.0, 10.0, 2.0]).tex_offs(144, 10).add_box([7.0, -18.0, -14.0], [2.0, 10.0, 2.0]).tex_offs(0, 36).add_box([-17.0, -4.0, -16.0], [5.0, 7.0, 32.0]).tex_offs(0, 36).add_box([12.0, -4.0, -16.0], [5.0, 7.0, 32.0]).tex_offs(76, 36).add_box([-18.0, -6.0, -16.0], [6.0, 2.0, 32.0]).tex_offs(76, 36).add_box([12.0, -6.0, -16.0], [6.0, 2.0, 32.0]).tex_offs(0, 77).add_box([-8.0, -18.0, -8.0], [16.0, 10.0, 16.0]).tex_offs(66, 77).add_box([-9.0, -20.0, -9.0], [18.0, 2.0, 18.0]).tex_offs(0, 105).add_box([-4.0, -12.0, -4.0], [8.0, 3.0, 8.0]).tex_offs(34, 105).add_box([-4.0, -18.0, -4.0], [8.0, 6.0, 2.0]).tex_offs(56, 105).add_box([-7.0, -23.0, 7.0], [4.0, 3.0, 3.0]).tex_offs(56, 105).add_box([3.0, -23.0, 7.0], [4.0, 3.0, 3.0]).tex_offs(72, 105).add_box([-4.0, -9.0, 14.0], [8.0, 6.0, 6.0]).tex_offs(102, 105).add_box([-3.0, -8.0, 20.0], [6.0, 5.0, 10.0]).tex_offs(136, 105).add_box([-5.0, -7.0, 16.0], [2.0, 3.0, 10.0]).tex_offs(136, 105).add_box([3.0, -7.0, 16.0], [2.0, 3.0, 10.0]), PartPose::offset_and_rotation(0.0, 22.0, 0.0, 0.0, PI, 0.0));
    mesh.add_or_replace_child(part_chassis, "drillHead", CubeListBuilder::create().tex_offs(0, 122).add_box([-5.0, -5.0, 0.0], [10.0, 10.0, 8.0]).tex_offs(38, 122).add_box([-3.5, -3.5, 8.0], [7.0, 7.0, 6.0]).tex_offs(66, 122).add_box([-2.0, -2.0, 14.0], [4.0, 4.0, 6.0]).tex_offs(88, 122).add_box([-1.0, -7.0, 2.0], [2.0, 2.0, 4.0]).tex_offs(88, 122).add_box([-1.0, 5.0, 2.0], [2.0, 2.0, 4.0]).tex_offs(88, 122).add_box([-7.0, -1.0, 4.0], [2.0, 2.0, 4.0]).tex_offs(88, 122).add_box([5.0, -1.0, 4.0], [2.0, 2.0, 4.0]), PartPose::offset(0.0, -5.5, 30.0));
    LayerDefinition::create(mesh, 256, 256)
}

fn anim_excavator_vehicle(root: &mut ModelPart, s: &State) {
    let spin_rate = if s.is_vehicle { 0.85 } else { 0.25 };
    bone(root, &["chassis", "drillHead"]).z_rot = s.animation_ticks * spin_rate;
}

fn layer_fanghorn() -> LayerDefinition {
    let mut mesh = MeshDefinition::new();
    let root = mesh.root();
    mesh.add_or_replace_child(root, "body", CubeListBuilder::create().tex_offs(0, 32).add_box([-5.5, -5.0, -8.0], [11.0, 10.0, 16.0]).tex_offs(0, 60).add_box([-6.5, -6.5, -7.0], [13.0, 5.0, 8.0]).tex_offs(44, 60).add_box([-6.5, -3.0, 2.0], [2.0, 4.0, 5.0]).tex_offs(44, 60).add_box([4.5, -3.0, 2.0], [2.0, 4.0, 5.0]), PartPose::offset(0.0, 10.0, 0.0));
    let part_neck = mesh.add_or_replace_child(root, "neck", CubeListBuilder::create().tex_offs(0, 75).add_box([-3.0, -7.0, -5.0], [6.0, 9.0, 6.0]).tex_offs(26, 75).add_box([-3.5, -8.0, -6.0], [7.0, 4.0, 4.0]), PartPose::offset(0.0, 8.0, -7.0));
    let part_head = mesh.add_or_replace_child(part_neck, "head", CubeListBuilder::create().tex_offs(0, 0).add_box([-4.0, -3.5, -5.0], [8.0, 7.0, 7.0]).tex_offs(32, 0).add_box([-2.5, -1.0, -10.0], [5.0, 4.0, 5.0]).tex_offs(0, 16).add_box([-3.0, -2.0, -5.2], [6.0, 2.0, 1.0]), PartPose::offset(0.0, -6.0, -3.5));
    mesh.add_or_replace_child(part_head, "horns", CubeListBuilder::create().tex_offs(54, 0).add_box([3.5, -4.5, -4.0], [2.8, 3.0, 4.0]).tex_offs(54, 9).add_box([4.5, -8.5, -6.0], [2.0, 4.2, 3.0]).tex_offs(54, 19).add_box([4.0, -9.5, -12.0], [2.0, 3.0, 7.0]).tex_offs(54, 0).add_box([-6.3, -4.5, -4.0], [2.8, 3.0, 4.0]).tex_offs(54, 9).add_box([-6.5, -8.5, -6.0], [2.0, 4.2, 3.0]).tex_offs(54, 19).add_box([-6.0, -9.5, -12.0], [2.0, 3.0, 7.0]), PartPose::offset(0.0, 0.0, 0.0));
    mesh.add_or_replace_child(root, "right_front_leg", CubeListBuilder::create().tex_offs(0, 92).add_box([-2.0, 0.0, -2.0], [4.0, 6.0, 4.0]).tex_offs(18, 92).add_box([-1.5, 6.0, -1.5], [3.0, 7.0, 3.0]), PartPose::offset(-4.0, 11.0, -5.0));
    mesh.add_or_replace_child(root, "left_front_leg", CubeListBuilder::create().tex_offs(0, 92).add_box([-2.0, 0.0, -2.0], [4.0, 6.0, 4.0]).tex_offs(18, 92).add_box([-1.5, 6.0, -1.5], [3.0, 7.0, 3.0]), PartPose::offset(4.0, 11.0, -5.0));
    mesh.add_or_replace_child(root, "right_hind_leg", CubeListBuilder::create().tex_offs(32, 92).add_box([-2.0, 0.0, -2.5], [4.0, 7.0, 5.0]).tex_offs(52, 92).add_box([-1.5, 7.0, -1.5], [3.0, 6.0, 3.0]), PartPose::offset(-4.0, 11.0, 5.0));
    mesh.add_or_replace_child(root, "left_hind_leg", CubeListBuilder::create().tex_offs(32, 92).add_box([-2.0, 0.0, -2.5], [4.0, 7.0, 5.0]).tex_offs(52, 92).add_box([-1.5, 7.0, -1.5], [3.0, 6.0, 3.0]), PartPose::offset(4.0, 11.0, 5.0));
    mesh.add_or_replace_child(root, "tail", CubeListBuilder::create().tex_offs(66, 92).add_box([-1.0, 0.0, 0.0], [2.0, 6.0, 2.0]), PartPose::offset(0.0, 7.0, 8.0));
    LayerDefinition::create(mesh, 128, 128)
}

fn anim_fanghorn(root: &mut ModelPart, s: &State) {
    let walk_pos = s.walk_animation_pos;
    let walk_speed = s.walk_animation_speed;
    if s.is_deactivated {
        bone(root, &["body"]).set_pos(0.0, 17.0, 0.0);
        bone(root, &["neck"]).set_pos(0.0, 16.0, -7.0);
        bone(root, &["neck"]).x_rot = 0.6;
        bone(root, &["neck", "head"]).x_rot = 0.3;
        bone(root, &["neck", "head"]).y_rot = 0.0;
        bone(root, &["right_front_leg"]).set_pos(-4.0, 21.0, -5.0);
        bone(root, &["right_front_leg"]).x_rot = -1.3;
        bone(root, &["left_front_leg"]).set_pos(4.0, 21.0, -5.0);
        bone(root, &["left_front_leg"]).x_rot = -1.3;
        bone(root, &["right_hind_leg"]).set_pos(-4.0, 21.0, 5.0);
        bone(root, &["right_hind_leg"]).x_rot = 1.3;
        bone(root, &["left_hind_leg"]).set_pos(4.0, 21.0, 5.0);
        bone(root, &["left_hind_leg"]).x_rot = 1.3;
        return;
    }
    bone(root, &["body"]).set_pos(0.0, 10.0, 0.0);
    bone(root, &["neck"]).set_pos(0.0, 8.0, -7.0);
    bone(root, &["neck"]).x_rot = -0.1 + cos(walk_pos * 0.3331) * 0.08 * walk_speed;
    bone(root, &["neck", "head"]).y_rot = s.y_rot * (PI / 180.0);
    bone(root, &["neck", "head"]).x_rot = s.x_rot * (PI / 180.0);
    if s.is_charging_horns {
        bone(root, &["neck"]).x_rot = 0.35;
        bone(root, &["neck", "head"]).x_rot = 0.45;
    }
    bone(root, &["right_front_leg"]).set_pos(-4.0, 11.0, -5.0);
    bone(root, &["left_front_leg"]).set_pos(4.0, 11.0, -5.0);
    bone(root, &["right_hind_leg"]).set_pos(-4.0, 11.0, 5.0);
    bone(root, &["left_hind_leg"]).set_pos(4.0, 11.0, 5.0);
    bone(root, &["right_front_leg"]).x_rot = cos(walk_pos * 0.6662) * 1.4 * walk_speed;
    bone(root, &["left_front_leg"]).x_rot = cos(walk_pos * 0.6662 + PI) * 1.4 * walk_speed;
    bone(root, &["right_hind_leg"]).x_rot = cos(walk_pos * 0.6662 + PI) * 1.4 * walk_speed;
    bone(root, &["left_hind_leg"]).x_rot = cos(walk_pos * 0.6662) * 1.4 * walk_speed;
    bone(root, &["tail"]).z_rot = cos(s.animation_ticks * 0.2) * 0.15;
}

fn layer_frostclaw() -> LayerDefinition {
    let mut mesh = MeshDefinition::new();
    let root = mesh.root();
    mesh.add_or_replace_child(root, "head", CubeListBuilder::create().tex_offs(0, 0).add_box([-4.0, -4.5, -6.0], [8.0, 8.0, 8.0]).tex_offs(34, 0).add_box([-3.0, -1.5, -11.0], [6.0, 5.0, 5.0]).tex_offs(0, 18).add_box([-3.5, -3.0, -6.2], [7.0, 2.0, 1.0]).tex_offs(18, 18).add_box([2.5, -6.5, -2.0], [2.0, 2.0, 1.0]).tex_offs(18, 18).add_box([-4.5, -6.5, -2.0], [2.0, 2.0, 1.0]), PartPose::offset(0.0, 5.0, -11.0));
    let part_body = mesh.add_or_replace_child(root, "body", CubeListBuilder::create().tex_offs(0, 32).add_box([-8.0, -7.0, -9.0], [16.0, 14.0, 18.0]).tex_offs(0, 66).add_box([-9.5, -9.0, -8.0], [19.0, 4.0, 8.0]).tex_offs(56, 66).add_box([-3.0, -9.5, -2.0], [6.0, 3.0, 8.0]), PartPose::offset(0.0, 7.0, 0.0));
    mesh.add_or_replace_child(part_body, "chest_sac", CubeListBuilder::create().tex_offs(70, 0).add_box([-5.0, -2.0, -11.5], [10.0, 9.0, 3.0]).tex_offs(70, 14).add_box([-5.5, -2.5, -12.0], [11.0, 10.0, 1.0]), PartPose::offset(0.0, 0.0, 0.0));
    mesh.add_or_replace_child(root, "right_front_arm", CubeListBuilder::create().tex_offs(0, 80).add_box([-2.5, 0.0, -3.0], [5.0, 8.0, 6.0]).tex_offs(24, 80).add_box([-3.0, 8.0, -3.5], [6.0, 8.0, 7.0]).tex_offs(0, 97).add_box([-3.5, 16.0, -5.0], [7.0, 3.0, 8.0]).tex_offs(32, 97).add_box([-3.0, 17.0, -8.0], [6.0, 2.0, 3.0]), PartPose::offset(-9.5, 4.0, -7.0));
    mesh.add_or_replace_child(root, "left_front_arm", CubeListBuilder::create().tex_offs(0, 80).add_box([-2.5, 0.0, -3.0], [5.0, 8.0, 6.0]).tex_offs(24, 80).add_box([-3.0, 8.0, -3.5], [6.0, 8.0, 7.0]).tex_offs(0, 97).add_box([-3.5, 16.0, -5.0], [7.0, 3.0, 8.0]).tex_offs(32, 97).add_box([-3.0, 17.0, -8.0], [6.0, 2.0, 3.0]), PartPose::offset(9.5, 4.0, -7.0));
    mesh.add_or_replace_child(root, "right_hind_leg", CubeListBuilder::create().tex_offs(52, 80).add_box([-3.0, 0.0, -3.5], [6.0, 8.0, 7.0]).tex_offs(80, 80).add_box([-2.5, 8.0, -3.0], [5.0, 9.0, 6.0]), PartPose::offset(-7.0, 7.0, 7.0));
    mesh.add_or_replace_child(root, "left_hind_leg", CubeListBuilder::create().tex_offs(52, 80).add_box([-3.0, 0.0, -3.5], [6.0, 8.0, 7.0]).tex_offs(80, 80).add_box([-2.5, 8.0, -3.0], [5.0, 9.0, 6.0]), PartPose::offset(7.0, 7.0, 7.0));
    LayerDefinition::create(mesh, 128, 128)
}

fn anim_frostclaw(root: &mut ModelPart, s: &State) {
    let walk_pos = s.walk_animation_pos;
    let walk_speed = s.walk_animation_speed;
    bone(root, &["head"]).y_rot = s.y_rot * (PI / 180.0);
    bone(root, &["head"]).x_rot = s.x_rot * (PI / 180.0);
    bone(root, &["body", "chest_sac"]).visible = s.is_chest_sac_intact;
    if s.is_deactivated {
        bone(root, &["body"]).set_pos(0.0, 16.0, 0.0);
        bone(root, &["body"]).x_rot = 0.0;
        bone(root, &["head"]).set_pos(0.0, 14.0, -11.0);
        bone(root, &["head"]).x_rot = 0.4;
        bone(root, &["right_front_arm"]).set_pos(-9.5, 15.0, -7.0);
        bone(root, &["right_front_arm"]).x_rot = -1.2;
        bone(root, &["left_front_arm"]).set_pos(9.5, 15.0, -7.0);
        bone(root, &["left_front_arm"]).x_rot = -1.2;
        bone(root, &["right_hind_leg"]).set_pos(-7.0, 17.0, 7.0);
        bone(root, &["right_hind_leg"]).x_rot = 1.2;
        bone(root, &["left_hind_leg"]).set_pos(7.0, 17.0, 7.0);
        bone(root, &["left_hind_leg"]).x_rot = 1.2;
        return;
    }
    bone(root, &["body"]).set_pos(0.0, 7.0, 0.0);
    bone(root, &["head"]).set_pos(0.0, 5.0, -11.0);
    bone(root, &["right_front_arm"]).set_pos(-9.5, 4.0, -7.0);
    bone(root, &["left_front_arm"]).set_pos(9.5, 4.0, -7.0);
    bone(root, &["right_hind_leg"]).set_pos(-7.0, 7.0, 7.0);
    bone(root, &["left_hind_leg"]).set_pos(7.0, 7.0, 7.0);
    if s.is_slam_attacking {
        bone(root, &["body"]).x_rot = -0.5;
        bone(root, &["head"]).x_rot = -0.3;
        bone(root, &["right_front_arm"]).x_rot = -1.8;
        bone(root, &["left_front_arm"]).x_rot = -1.8;
        return;
    } else {
        bone(root, &["body"]).x_rot = 0.0;
    }
    bone(root, &["right_front_arm"]).x_rot = cos(walk_pos * 0.5) * 1.1 * walk_speed;
    bone(root, &["left_front_arm"]).x_rot = cos(walk_pos * 0.5 + PI) * 1.1 * walk_speed;
    bone(root, &["right_hind_leg"]).x_rot = cos(walk_pos * 0.5 + PI) * 1.1 * walk_speed;
    bone(root, &["left_hind_leg"]).x_rot = cos(walk_pos * 0.5) * 1.1 * walk_speed;
}

fn layer_glinthawk() -> LayerDefinition {
    let mut mesh = MeshDefinition::new();
    let root = mesh.root();
    let part_body = mesh.add_or_replace_child(root, "body", CubeListBuilder::create().tex_offs(0, 32).add_box([-3.5, -3.0, -6.0], [7.0, 6.0, 12.0]).tex_offs(0, 52).add_box([-2.5, 2.5, -4.0], [5.0, 3.0, 7.0]).tex_offs(26, 52).add_box([-2.0, -5.0, 1.0], [4.0, 2.0, 5.0]), PartPose::offset(0.0, 14.0, 0.0));
    mesh.add_or_replace_child(part_body, "head", CubeListBuilder::create().tex_offs(0, 0).add_box([-2.5, -3.0, -5.0], [5.0, 5.0, 5.0]).tex_offs(22, 0).add_box([-1.5, -1.0, -10.0], [3.0, 3.0, 5.0]).tex_offs(0, 12).add_box([-1.0, -5.0, -4.0], [2.0, 2.0, 4.0]).tex_offs(14, 12).add_box([-2.0, -2.0, -5.15], [4.0, 2.0, 1.0]), PartPose::offset(0.0, -1.0, -6.0));
    mesh.add_or_replace_child(part_body, "tail", CubeListBuilder::create().tex_offs(0, 64).add_box([-3.0, -0.5, 0.0], [6.0, 1.0, 9.0]), PartPose::offset(0.0, -1.0, 6.0));
    mesh.add_or_replace_child(part_body, "right_wing", CubeListBuilder::create().tex_offs(40, 0).add_box([-8.0, -0.5, -4.0], [8.0, 1.0, 8.0]).tex_offs(40, 11).add_box([-20.0, -0.5, -3.0], [12.0, 1.0, 6.0]).tex_offs(40, 20).add_box([-24.0, -0.5, -2.0], [4.0, 1.0, 4.0]), PartPose::offset(-3.5, -1.0, -2.0));
    mesh.add_or_replace_child(part_body, "left_wing", CubeListBuilder::create().tex_offs(74, 0).add_box([0.0, -0.5, -4.0], [8.0, 1.0, 8.0]).tex_offs(74, 11).add_box([8.0, -0.5, -3.0], [12.0, 1.0, 6.0]).tex_offs(74, 20).add_box([20.0, -0.5, -2.0], [4.0, 1.0, 4.0]), PartPose::offset(3.5, -1.0, -2.0));
    mesh.add_or_replace_child(root, "right_leg", CubeListBuilder::create().tex_offs(0, 76).add_box([-1.0, 0.0, -1.0], [2.0, 6.0, 2.0]).tex_offs(10, 76).add_box([-1.5, 5.0, -3.5], [3.0, 1.0, 5.0]), PartPose::offset(-2.5, 17.0, 2.0));
    mesh.add_or_replace_child(root, "left_leg", CubeListBuilder::create().tex_offs(0, 76).add_box([-1.0, 0.0, -1.0], [2.0, 6.0, 2.0]).tex_offs(10, 76).add_box([-1.5, 5.0, -3.5], [3.0, 1.0, 5.0]), PartPose::offset(2.5, 17.0, 2.0));
    LayerDefinition::create(mesh, 128, 128)
}

fn anim_glinthawk(root: &mut ModelPart, s: &State) {
    bone(root, &["body", "head"]).y_rot = s.y_rot * (PI / 180.0);
    bone(root, &["body", "head"]).x_rot = s.x_rot * (PI / 180.0);
    if s.is_deactivated {
        bone(root, &["body", "right_wing"]).z_rot = 0.85;
        bone(root, &["body", "left_wing"]).z_rot = -0.85;
        bone(root, &["body", "right_wing"]).x_rot = 0.3;
        bone(root, &["body", "left_wing"]).x_rot = 0.3;
        bone(root, &["body", "head"]).x_rot = 0.6;
        bone(root, &["body"]).x_rot = 0.25;
        bone(root, &["right_leg"]).x_rot = 0.1;
        bone(root, &["left_leg"]).x_rot = 0.1;
        return;
    }
    let flap = sin(s.animation_ticks * 0.45) * 0.45;
    bone(root, &["body", "right_wing"]).z_rot = flap;
    bone(root, &["body", "left_wing"]).z_rot = -flap;
    bone(root, &["body", "right_wing"]).x_rot = cos(s.animation_ticks * 0.45) * 0.1;
    bone(root, &["body", "left_wing"]).x_rot = cos(s.animation_ticks * 0.45) * 0.1;
    bone(root, &["body", "tail"]).x_rot = -0.1 + cos(s.animation_ticks * 0.2) * 0.08;
    bone(root, &["right_leg"]).x_rot = 0.35;
    bone(root, &["left_leg"]).x_rot = 0.35;
}

fn layer_grazer() -> LayerDefinition {
    let mut mesh = MeshDefinition::new();
    let root = mesh.root();
    let part_body = mesh.add_or_replace_child(root, "body", CubeListBuilder::create().tex_offs(0, 32).add_box([-4.5, -4.0, -8.0], [9.0, 8.0, 16.0]).tex_offs(0, 58).add_box([-4.0, -5.5, -6.0], [8.0, 2.0, 12.0]).tex_offs(42, 58).add_box([-3.5, 3.5, -5.0], [7.0, 2.0, 10.0]), PartPose::offset(0.0, 11.0, 0.0));
    mesh.add_or_replace_child(part_body, "canisters", CubeListBuilder::create().tex_offs(52, 32).add_box([-4.0, -5.0, -1.0], [8.0, 2.0, 9.0]).tex_offs(52, 44).add_box([-3.5, -8.5, 0.0], [3.0, 5.0, 3.0]).tex_offs(52, 44).add_box([0.5, -8.5, 0.0], [3.0, 5.0, 3.0]).tex_offs(66, 44).add_box([-3.5, -8.5, 4.0], [3.0, 5.0, 3.0]).tex_offs(66, 44).add_box([0.5, -8.5, 4.0], [3.0, 5.0, 3.0]), PartPose::offset(0.0, 0.0, 0.0));
    let part_neck = mesh.add_or_replace_child(root, "neck", CubeListBuilder::create().tex_offs(0, 74).add_box([-2.0, -8.0, -3.0], [4.0, 10.0, 4.0]).tex_offs(18, 74).add_box([-2.5, -7.0, -4.5], [5.0, 8.0, 2.0]), PartPose::offset(0.0, 9.0, -7.0));
    let part_head = mesh.add_or_replace_child(part_neck, "head", CubeListBuilder::create().tex_offs(0, 0).add_box([-3.0, -3.0, -5.0], [6.0, 6.0, 6.0]).tex_offs(26, 0).add_box([-2.0, -1.0, -10.0], [4.0, 3.0, 5.0]).tex_offs(0, 14).add_box([-2.5, -2.0, -5.2], [5.0, 2.0, 1.0]).tex_offs(14, 14).add_box([2.5, -5.0, -2.0], [1.0, 3.0, 2.0]).tex_offs(14, 14).add_box([-3.5, -5.0, -2.0], [1.0, 3.0, 2.0]), PartPose::offset(0.0, -7.0, -2.5));
    mesh.add_or_replace_child(part_head, "antlers", CubeListBuilder::create().tex_offs(46, 0).add_box([-1.0, -5.0, -4.0], [2.0, 3.0, 2.0]).tex_offs(46, 7).add_box([1.0, -9.0, -3.0], [2.0, 6.0, 2.0]).tex_offs(56, 7).add_box([2.0, -13.0, -1.0], [2.0, 5.0, 2.0]).tex_offs(66, 7).add_box([1.5, -10.0, 1.0], [1.0, 3.0, 3.0]).tex_offs(46, 7).add_box([-3.0, -9.0, -3.0], [2.0, 6.0, 2.0]).tex_offs(56, 7).add_box([-4.0, -13.0, -1.0], [2.0, 5.0, 2.0]).tex_offs(66, 7).add_box([-2.5, -10.0, 1.0], [1.0, 3.0, 3.0]), PartPose::offset(0.0, 0.0, 0.0));
    mesh.add_or_replace_child(root, "right_front_leg", CubeListBuilder::create().tex_offs(0, 92).add_box([-1.5, 0.0, -2.0], [3.0, 6.0, 4.0]).tex_offs(16, 92).add_box([-1.0, 6.0, -1.5], [2.0, 7.0, 3.0]), PartPose::offset(-3.5, 11.0, -5.5));
    mesh.add_or_replace_child(root, "left_front_leg", CubeListBuilder::create().tex_offs(0, 92).add_box([-1.5, 0.0, -2.0], [3.0, 6.0, 4.0]).tex_offs(16, 92).add_box([-1.0, 6.0, -1.5], [2.0, 7.0, 3.0]), PartPose::offset(3.5, 11.0, -5.5));
    mesh.add_or_replace_child(root, "right_hind_leg", CubeListBuilder::create().tex_offs(28, 92).add_box([-2.0, 0.0, -2.5], [4.0, 7.0, 5.0]).tex_offs(48, 92).add_box([-1.0, 7.0, -1.5], [2.0, 6.0, 3.0]), PartPose::offset(-3.5, 11.0, 5.5));
    mesh.add_or_replace_child(root, "left_hind_leg", CubeListBuilder::create().tex_offs(28, 92).add_box([-2.0, 0.0, -2.5], [4.0, 7.0, 5.0]).tex_offs(48, 92).add_box([-1.0, 7.0, -1.5], [2.0, 6.0, 3.0]), PartPose::offset(3.5, 11.0, 5.5));
    mesh.add_or_replace_child(root, "tail", CubeListBuilder::create().tex_offs(60, 92).add_box([-1.0, 0.0, 0.0], [2.0, 5.0, 2.0]), PartPose::offset(0.0, 8.0, 8.0));
    LayerDefinition::create(mesh, 128, 128)
}

fn anim_grazer(root: &mut ModelPart, s: &State) {
    let walk_pos = s.walk_animation_pos;
    let walk_speed = s.walk_animation_speed;
    bone(root, &["body", "canisters"]).visible = s.are_canisters_intact;
    if s.is_deactivated {
        bone(root, &["body"]).set_pos(0.0, 18.0, 0.0);
        bone(root, &["neck"]).set_pos(0.0, 17.0, -7.0);
        bone(root, &["neck"]).x_rot = 0.5;
        bone(root, &["neck", "head"]).x_rot = 0.3;
        bone(root, &["neck", "head"]).y_rot = 0.0;
        bone(root, &["right_front_leg"]).set_pos(-3.5, 21.0, -5.5);
        bone(root, &["right_front_leg"]).x_rot = -1.3;
        bone(root, &["left_front_leg"]).set_pos(3.5, 21.0, -5.5);
        bone(root, &["left_front_leg"]).x_rot = -1.3;
        bone(root, &["right_hind_leg"]).set_pos(-3.5, 21.0, 5.5);
        bone(root, &["right_hind_leg"]).x_rot = 1.3;
        bone(root, &["left_hind_leg"]).set_pos(3.5, 21.0, 5.5);
        bone(root, &["left_hind_leg"]).x_rot = 1.3;
        return;
    }
    bone(root, &["body"]).set_pos(0.0, 11.0, 0.0);
    bone(root, &["neck"]).set_pos(0.0, 9.0, -7.0);
    bone(root, &["neck"]).x_rot = -0.1 + cos(walk_pos * 0.3331) * 0.08 * walk_speed;
    bone(root, &["neck", "head"]).y_rot = s.y_rot * (PI / 180.0);
    bone(root, &["neck", "head"]).x_rot = s.x_rot * (PI / 180.0);
    bone(root, &["right_front_leg"]).set_pos(-3.5, 11.0, -5.5);
    bone(root, &["left_front_leg"]).set_pos(3.5, 11.0, -5.5);
    bone(root, &["right_hind_leg"]).set_pos(-3.5, 11.0, 5.5);
    bone(root, &["left_hind_leg"]).set_pos(3.5, 11.0, 5.5);
    bone(root, &["right_front_leg"]).x_rot = cos(walk_pos * 0.6662) * 1.4 * walk_speed;
    bone(root, &["left_front_leg"]).x_rot = cos(walk_pos * 0.6662 + PI) * 1.4 * walk_speed;
    bone(root, &["right_hind_leg"]).x_rot = cos(walk_pos * 0.6662 + PI) * 1.4 * walk_speed;
    bone(root, &["left_hind_leg"]).x_rot = cos(walk_pos * 0.6662) * 1.4 * walk_speed;
    bone(root, &["tail"]).z_rot = cos(s.animation_ticks * 0.2) * 0.15;
}

fn layer_laborer_unit() -> LayerDefinition {
    let mut mesh = MeshDefinition::new();
    let root = mesh.root();
    let part_body = mesh.add_or_replace_child(root, "body", CubeListBuilder::create().tex_offs(0, 16).add_box([-5.0, -12.0, -4.0], [10.0, 12.0, 8.0]).tex_offs(36, 16).add_box([-4.0, -10.0, 4.0], [8.0, 8.0, 2.0]), PartPose::offset(0.0, 10.0, 0.0));
    mesh.add_or_replace_child(part_body, "head", CubeListBuilder::create().tex_offs(0, 0).add_box([-4.0, -8.0, -4.0], [8.0, 8.0, 8.0]).tex_offs(32, 0).add_box([-3.0, -5.0, -5.0], [6.0, 2.0, 1.0]), PartPose::offset(0.0, -12.0, 0.0));
    mesh.add_or_replace_child(part_body, "right_arm", CubeListBuilder::create().tex_offs(36, 26).add_box([-3.0, -2.0, -2.5], [5.0, 14.0, 5.0]), PartPose::offset(-6.0, -10.0, 0.0));
    mesh.add_or_replace_child(part_body, "left_arm", CubeListBuilder::create().tex_offs(20, 26).add_box([-1.0, -2.0, -2.0], [4.0, 12.0, 4.0]), PartPose::offset(6.0, -10.0, 0.0));
    mesh.add_or_replace_child(root, "right_leg", CubeListBuilder::create().tex_offs(0, 36).add_box([-2.5, 0.0, -2.5], [5.0, 14.0, 5.0]), PartPose::offset(-2.5, 10.0, 0.0));
    mesh.add_or_replace_child(root, "left_leg", CubeListBuilder::create().tex_offs(0, 36).add_box([-2.5, 0.0, -2.5], [5.0, 14.0, 5.0]), PartPose::offset(2.5, 10.0, 0.0));
    LayerDefinition::create(mesh, 64, 64)
}

fn anim_laborer_unit(root: &mut ModelPart, s: &State) {
    if s.is_deactivated {
        bone(root, &["body"]).x_rot = 0.25;
        bone(root, &["body", "head"]).x_rot = 0.75;
        bone(root, &["body", "head"]).y_rot = -0.1;
        bone(root, &["body", "head"]).z_rot = 0.15;
        bone(root, &["right_leg"]).x_rot = 0.0;
        bone(root, &["left_leg"]).x_rot = 0.0;
        bone(root, &["body", "left_arm"]).x_rot = 0.1;
        bone(root, &["body", "left_arm"]).z_rot = 0.1;
        bone(root, &["body", "right_arm"]).x_rot = 0.15;
        bone(root, &["body", "right_arm"]).z_rot = -0.1;
        return;
    }
    bone(root, &["body"]).x_rot = 0.0;
    bone(root, &["body", "head"]).z_rot = 0.0;
    bone(root, &["body", "left_arm"]).z_rot = 0.0;
    bone(root, &["body", "right_arm"]).z_rot = 0.0;
    let walk_pos = s.walk_animation_pos;
    let walk_speed = s.walk_animation_speed;
    bone(root, &["body", "head"]).x_rot = s.x_rot * (PI / 180.0);
    bone(root, &["body", "head"]).y_rot = s.y_rot * (PI / 180.0);
    bone(root, &["right_leg"]).x_rot = cos(walk_pos * 0.6662) * 1.2 * walk_speed;
    bone(root, &["left_leg"]).x_rot = cos(walk_pos * 0.6662 + PI) * 1.2 * walk_speed;
    bone(root, &["body", "left_arm"]).x_rot = -0.7 + cos(walk_pos * 0.6662 + PI) * 0.4 * walk_speed;
    bone(root, &["body", "right_arm"]).x_rot = -0.7 + cos(walk_pos * 0.6662) * 0.4 * walk_speed;
}

fn layer_megazord() -> LayerDefinition {
    let mut mesh = MeshDefinition::new();
    let root = mesh.root();
    let part_body = mesh.add_or_replace_child(root, "body", CubeListBuilder::create().tex_offs(0, 0).add_box([-8.0, -28.0, -5.0], [16.0, 16.0, 10.0]).tex_offs(54, 0).add_box([-5.0, -26.0, -8.0], [10.0, 10.0, 3.0]).tex_offs(82, 0).add_box([-3.5, -24.5, -8.5], [7.0, 6.0, 1.0]).tex_offs(100, 0).add_box([-4.0, -15.0, -7.0], [8.0, 4.0, 2.0]).tex_offs(122, 0).add_box([-6.0, -29.0, -5.5], [12.0, 2.0, 11.0]).tex_offs(170, 0).add_box([-6.0, -27.0, 5.0], [12.0, 14.0, 2.0]), PartPose::offset(0.0, 6.0, 0.0));
    mesh.add_or_replace_child(part_body, "lowerFrame", CubeListBuilder::create().tex_offs(170, 0).add_box([-5.0, -12.05, 5.0], [10.0, 3.0, 2.0]), PartPose::ZERO);
    mesh.add_or_replace_child(part_body, "leftThigh", CubeListBuilder::create().tex_offs(142, 45).add_box([1.0, -12.05, -3.5], [7.0, 12.1, 7.0]).tex_offs(172, 45).add_box([1.5, -5.0, -4.5], [6.0, 3.0, 2.0]), PartPose::ZERO);
    mesh.add_or_replace_child(part_body, "rightThigh", CubeListBuilder::create().tex_offs(142, 45).add_box([-8.0, -12.05, -3.5], [7.0, 12.1, 7.0]).tex_offs(172, 45).add_box([-7.5, -5.0, -4.5], [6.0, 3.0, 2.0]), PartPose::ZERO);
    mesh.add_or_replace_child(part_body, "head", CubeListBuilder::create().tex_offs(200, 0).add_box([-4.0, -8.0, -4.0], [8.0, 8.0, 8.0]).tex_offs(234, 0).add_box([-3.5, -6.0, -4.5], [7.0, 3.0, 1.0]).tex_offs(0, 28).add_box([-2.0, -11.0, -5.0], [4.0, 4.0, 1.0]).tex_offs(12, 28).add_box([3.0, -13.0, -2.0], [1.0, 6.0, 3.0]).tex_offs(22, 28).add_box([-4.0, -13.0, -2.0], [1.0, 6.0, 3.0]).tex_offs(32, 28).add_box([-2.5, -2.0, -4.8], [5.0, 2.0, 2.0]), PartPose::offset(0.0, -28.0, 0.0));
    mesh.add_or_replace_child(part_body, "flightWings", CubeListBuilder::create().tex_offs(42, 63).add_box([-22.0, -25.0, 2.0], [14.0, 2.0, 12.0]).tex_offs(70, 63).add_box([8.0, -25.0, 2.0], [14.0, 2.0, 12.0]).tex_offs(98, 63).add_box([-21.0, -23.0, 8.0], [12.0, 1.0, 4.0]).tex_offs(122, 63).add_box([9.0, -23.0, 8.0], [12.0, 1.0, 4.0]).tex_offs(146, 63).add_box([-23.0, -29.0, 11.0], [3.0, 6.0, 2.0]).tex_offs(156, 63).add_box([20.0, -29.0, 11.0], [3.0, 6.0, 2.0]), PartPose::ZERO);
    mesh.add_or_replace_child(part_body, "overdriveBoosters", CubeListBuilder::create().tex_offs(164, 63).add_box([3.0, -26.0, 6.0], [6.0, 14.0, 6.0]).tex_offs(190, 63).add_box([-9.0, -26.0, 6.0], [6.0, 14.0, 6.0]).tex_offs(216, 63).add_box([4.0, -12.0, 7.0], [4.0, 3.0, 4.0]).tex_offs(234, 63).add_box([-8.0, -12.0, 7.0], [4.0, 3.0, 4.0]), PartPose::ZERO);
    mesh.add_or_replace_child(part_body, "leftArm", CubeListBuilder::create().tex_offs(48, 28).add_box([-1.0, -5.0, -4.0], [9.0, 5.0, 8.0]).tex_offs(84, 28).add_box([0.0, 0.0, -2.5], [5.0, 6.0, 5.0]).tex_offs(106, 28).add_box([-0.5, 6.0, -3.5], [7.0, 8.0, 7.0]).tex_offs(136, 28).add_box([1.0, 14.0, -2.0], [4.0, 3.0, 4.0]), PartPose::offset(8.0, -24.0, 0.0));
    mesh.add_or_replace_child(part_body, "rightArm", CubeListBuilder::create().tex_offs(154, 28).add_box([-8.0, -5.0, -4.0], [9.0, 5.0, 8.0]).tex_offs(190, 28).add_box([-5.0, 0.0, -2.5], [5.0, 6.0, 5.0]).tex_offs(212, 28).add_box([-6.5, 6.0, -3.5], [7.0, 8.0, 7.0]).tex_offs(0, 45).add_box([-5.0, 14.0, -2.0], [4.0, 3.0, 4.0]), PartPose::offset(-8.0, -24.0, 0.0));
    mesh.add_or_replace_child(root, "leftLeg", CubeListBuilder::create().tex_offs(18, 45).add_box([-3.5, 0.0, -3.5], [7.0, 8.0, 7.0]).tex_offs(18, 45).add_box([-3.5, 6.5, -3.5], [7.0, 5.0, 7.0]).tex_offs(172, 45).add_box([-3.0, 7.0, -4.5], [6.0, 3.0, 2.0]).tex_offs(66, 45).add_box([-4.0, 8.0, -4.0], [8.0, 8.0, 8.0]).tex_offs(100, 45).add_box([-4.5, 15.0, -6.5], [9.0, 3.0, 11.0]), PartPose::offset(4.5, 6.0, 0.0));
    mesh.add_or_replace_child(root, "rightLeg", CubeListBuilder::create().tex_offs(142, 45).add_box([-3.5, 0.0, -3.5], [7.0, 8.0, 7.0]).tex_offs(142, 45).add_box([-3.5, 6.5, -3.5], [7.0, 5.0, 7.0]).tex_offs(172, 45).add_box([-3.0, 7.0, -4.5], [6.0, 3.0, 2.0]).tex_offs(190, 45).add_box([-4.0, 8.0, -4.0], [8.0, 8.0, 8.0]).tex_offs(0, 63).add_box([-4.5, 15.0, -6.5], [9.0, 3.0, 11.0]), PartPose::offset(-4.5, 6.0, 0.0));
    LayerDefinition::create(mesh, 256, 256)
}

fn anim_megazord(root: &mut ModelPart, s: &State) {
    root.visible = !s.is_first_person_pilot;
    bone(root, &["body", "flightWings"]).visible = s.has_flight_module;
    bone(root, &["body", "overdriveBoosters"]).visible = s.has_overdrive_module;
    let leg_swing = cos(s.walk_animation_pos * 0.4) * 0.8 * s.walk_animation_speed;
    bone(root, &["leftLeg"]).x_rot = leg_swing;
    bone(root, &["rightLeg"]).x_rot = -leg_swing;
    bone(root, &["body", "leftArm"]).x_rot = -leg_swing * 0.7;
    bone(root, &["body", "rightArm"]).x_rot = leg_swing * 0.7;
    if s.has_flight_module && s.is_flying {
        bone(root, &["leftLeg"]).x_rot = 0.35;
        bone(root, &["rightLeg"]).x_rot = 0.35;
    }
    bone(root, &["body", "flightWings"]).x_rot = 0.0;
    if s.has_overdrive_module {
        let pulse = sin(s.animation_ticks * 0.6) * 0.03;
        bone(root, &["body", "overdriveBoosters"]).z_rot = pulse;
    } else {
        bone(root, &["body", "overdriveBoosters"]).z_rot = 0.0;
    }
}

fn layer_nomad_scavenger() -> LayerDefinition {
    let mut mesh = MeshDefinition::new();
    let root = mesh.root();
    let part_body = mesh.add_or_replace_child(root, "body", CubeListBuilder::create().tex_offs(16, 16).add_box([-4.0, 0.0, -2.0], [8.0, 12.0, 4.0]).tex_offs(16, 32).add_box([-4.5, 0.0, -2.5], [9.0, 14.0, 5.0]), PartPose::offset(0.0, 2.0, 1.0));
    mesh.add_or_replace_child(part_body, "head", CubeListBuilder::create().tex_offs(0, 0).add_box([-4.0, -8.0, -4.0], [8.0, 8.0, 8.0]).tex_offs(32, 0).add_box([-4.5, -8.5, -4.5], [9.0, 9.0, 9.0]).tex_offs(0, 16).add_box([-2.5, -3.5, -5.5], [5.0, 3.0, 2.0]).tex_offs(24, 0).add_box([1.5, -6.5, -5.0], [2.0, 2.0, 1.0]), PartPose::offset(0.0, 0.0, -1.0));
    mesh.add_or_replace_child(part_body, "backpack", CubeListBuilder::create().tex_offs(32, 18).add_box([-4.0, 2.0, 2.5], [8.0, 10.0, 5.0]).tex_offs(58, 0).add_box([2.0, -4.0, 5.0], [1.0, 6.0, 1.0]), PartPose::ZERO);
    mesh.add_or_replace_child(part_body, "right_arm", CubeListBuilder::create().tex_offs(40, 33).add_box([-2.0, -2.0, -2.0], [3.0, 12.0, 3.0]).tex_offs(52, 33).add_box([-2.5, 7.0, -2.5], [4.0, 4.0, 4.0]), PartPose::offset(-5.0, 2.0, 0.0));
    mesh.add_or_replace_child(part_body, "left_arm", CubeListBuilder::create().tex_offs(40, 48).add_box([-1.0, -2.0, -2.0], [4.0, 12.0, 4.0]), PartPose::offset(5.0, 2.0, 0.0));
    mesh.add_or_replace_child(root, "right_leg", CubeListBuilder::create().tex_offs(0, 32).add_box([-2.0, 0.0, -2.0], [4.0, 10.0, 4.0]), PartPose::offset(-2.0, 14.0, 1.0));
    mesh.add_or_replace_child(root, "left_leg", CubeListBuilder::create().tex_offs(0, 46).add_box([-2.0, 0.0, -2.0], [4.0, 10.0, 4.0]), PartPose::offset(2.0, 14.0, 1.0));
    LayerDefinition::create(mesh, 64, 64)
}

fn anim_nomad_scavenger(root: &mut ModelPart, s: &State) {
    bone(root, &["body"]).x_rot = if s.is_fleeing { 0.38 } else { 0.22 };
    bone(root, &["body", "head"]).x_rot = -0.15 + (s.x_rot * (PI / 180.0));
    bone(root, &["body", "head"]).y_rot = s.y_rot * (PI / 180.0);
    let limb_swing = s.walk_animation_pos;
    let limb_swing_amount = s.walk_animation_speed;
    let swing_speed = if s.is_fleeing { 1.2 } else { 0.6662 };
    bone(root, &["right_leg"]).x_rot = cos(limb_swing * swing_speed) * 1.4 * limb_swing_amount;
    bone(root, &["left_leg"]).x_rot = cos(limb_swing * swing_speed + PI) * 1.4 * limb_swing_amount;
    bone(root, &["right_leg"]).y_rot = 0.0;
    bone(root, &["left_leg"]).y_rot = 0.0;
    if s.is_fleeing {
        bone(root, &["body", "right_arm"]).x_rot = -0.8 + sin(limb_swing * 1.2) * 0.8 * limb_swing_amount;
        bone(root, &["body", "left_arm"]).x_rot = -0.8 + sin(limb_swing * 1.2 + PI) * 0.8 * limb_swing_amount;
        bone(root, &["body", "right_arm"]).z_rot = 0.3;
        bone(root, &["body", "left_arm"]).z_rot = -0.3;
    } else {
        bone(root, &["body", "right_arm"]).x_rot = cos(limb_swing * 0.6662 + PI) * 1.0 * limb_swing_amount * 0.5;
        bone(root, &["body", "left_arm"]).x_rot = cos(limb_swing * 0.6662) * 1.0 * limb_swing_amount * 0.5;
        bone(root, &["body", "right_arm"]).z_rot = 0.05;
        bone(root, &["body", "left_arm"]).z_rot = -0.05;
    }
    let breath = sin(s.animation_ticks * 0.08) * 0.03;
    bone(root, &["body"]).x_rot += breath;
}

fn layer_rappel_harness() -> LayerDefinition {
    let mut mesh = MeshDefinition::new();
    let root = mesh.root();
    let part_clamp = mesh.add_or_replace_child(root, "clamp", CubeListBuilder::create().tex_offs(0, 0).add_box([-3.0, -4.0, -3.0], [6.0, 8.0, 6.0]).tex_offs(0, 14).add_box([-2.0, 1.0, 3.0], [4.0, 2.0, 3.0]), PartPose::offset(0.0, 18.0, 0.0));
    mesh.add_or_replace_child(part_clamp, "roller_left", CubeListBuilder::create().tex_offs(0, 20).add_box([-1.5, -2.0, -1.5], [2.0, 4.0, 3.0]), PartPose::offset(-3.0, 0.0, 0.0));
    mesh.add_or_replace_child(part_clamp, "roller_right", CubeListBuilder::create().tex_offs(12, 20).add_box([-0.5, -2.0, -1.5], [2.0, 4.0, 3.0]), PartPose::offset(3.0, 0.0, 0.0));
    LayerDefinition::create(mesh, 32, 32)
}

fn anim_rappel_harness(root: &mut ModelPart, s: &State) {
    if s.is_ascending {
        let rot = s.animation_ticks * 0.8;
        bone(root, &["clamp", "roller_left"]).x_rot = rot;
        bone(root, &["clamp", "roller_right"]).x_rot = -rot;
    } else if s.is_descending {
        let rot = -s.animation_ticks * 0.8;
        bone(root, &["clamp", "roller_left"]).x_rot = rot;
        bone(root, &["clamp", "roller_right"]).x_rot = -rot;
    } else {
        bone(root, &["clamp", "roller_left"]).x_rot = 0.0;
        bone(root, &["clamp", "roller_right"]).x_rot = 0.0;
    }
}

fn layer_sandboard() -> LayerDefinition {
    let mut mesh = MeshDefinition::new();
    let root = mesh.root();
    mesh.add_or_replace_child(root, "board", CubeListBuilder::create().tex_offs(0, 0).add_box([-4.0, -0.5, -10.0], [8.0, 1.0, 20.0]).tex_offs(0, 22).add_box([-3.5, -1.0, 10.0], [7.0, 1.0, 4.0]).tex_offs(24, 22).add_box([-3.5, -1.0, -14.0], [7.0, 1.0, 4.0]).tex_offs(0, 28).add_box([-3.0, -1.5, 3.0], [6.0, 1.0, 2.0]).tex_offs(18, 28).add_box([-3.0, -1.5, -5.0], [6.0, 1.0, 2.0]).tex_offs(0, 32).add_box([-3.5, 0.5, -9.0], [1.0, 1.0, 18.0]).tex_offs(0, 32).add_box([2.5, 0.5, -9.0], [1.0, 1.0, 18.0]).tex_offs(36, 28).add_box([-2.0, -0.5, -15.0], [4.0, 1.0, 1.0]), PartPose::offset(0.0, 23.5, 0.0));
    LayerDefinition::create(mesh, 64, 64)
}

fn anim_sandboard(root: &mut ModelPart, s: &State) {
    if s.is_ridden {
        let hover_bob = sin(s.animation_ticks * 0.2) * 0.5;
        bone(root, &["board"]).y = 23.0 + hover_bob;
        bone(root, &["board"]).z_rot = sin(s.animation_ticks * 0.15) * 0.04;
    } else {
        bone(root, &["board"]).y = 23.5;
        bone(root, &["board"]).z_rot = 0.0;
    }
}

fn layer_sandworm() -> LayerDefinition {
    let mut mesh = MeshDefinition::new();
    let root = mesh.root();
    let part_body = mesh.add_or_replace_child(root, "body", CubeListBuilder::create(), PartPose::offset(0.0, 24.0, 0.0));
    let part_base = mesh.add_or_replace_child(part_body, "base", CubeListBuilder::create().tex_offs(0, 0).add_box([-12.0, -12.0, -12.0], [24.0, 15.0, 24.0]).tex_offs(98, 0).add_box([-13.0, -12.0, -13.0], [26.0, 13.0, 26.0]).tex_offs(204, 0).add_box([-4.0, -13.0, -14.0], [8.0, 13.0, 6.0]).tex_offs(0, 0).add_box([-11.0, -22.0, -11.0], [22.0, 14.0, 22.0]).tex_offs(210, 30).add_box([-14.2, -10.0, -6.0], [1.5, 8.0, 12.0]).tex_offs(210, 30).add_box([12.7, -10.0, -6.0], [1.5, 8.0, 12.0]), PartPose::offset(0.0, 0.0, 0.0));
    let part_sub_ring1 = mesh.add_or_replace_child(part_base, "sub_ring_1", CubeListBuilder::create().tex_offs(0, 0).add_box([-12.5, -1.0, -12.5], [25.0, 14.0, 25.0]).tex_offs(98, 0).add_box([-13.5, 0.0, -13.5], [27.0, 12.0, 27.0]).tex_offs(204, 0).add_box([-4.0, 0.0, -14.5], [8.0, 13.0, 6.0]), PartPose::offset(0.0, 0.0, 0.0));
    let part_sub_ring2 = mesh.add_or_replace_child(part_sub_ring1, "sub_ring_2", CubeListBuilder::create().tex_offs(0, 0).add_box([-13.0, 11.0, -13.0], [26.0, 14.0, 26.0]).tex_offs(98, 0).add_box([-14.0, 12.0, -14.0], [28.0, 12.0, 28.0]).tex_offs(204, 0).add_box([-4.5, 12.0, -15.0], [9.0, 13.0, 6.0]), PartPose::offset(0.0, 0.0, 0.0));
    mesh.add_or_replace_child(part_sub_ring2, "sub_ring_3", CubeListBuilder::create().tex_offs(0, 0).add_box([-13.5, 23.0, -13.5], [27.0, 16.0, 27.0]).tex_offs(98, 0).add_box([-14.5, 24.0, -14.5], [29.0, 14.0, 29.0]).tex_offs(204, 0).add_box([-5.0, 24.0, -15.5], [10.0, 15.0, 6.0]), PartPose::offset(0.0, 0.0, 0.0));
    let part_seg1 = mesh.add_or_replace_child(part_base, "segment_1", CubeListBuilder::create().tex_offs(0, 20).add_box([-11.5, -12.0, -11.5], [23.0, 15.0, 23.0]).tex_offs(96, 20).add_box([-12.5, -12.0, -12.5], [25.0, 13.0, 25.0]).tex_offs(200, 20).add_box([-3.8, -13.0, -13.5], [7.6, 13.0, 5.5]).tex_offs(0, 20).add_box([-10.5, -22.0, -10.5], [21.0, 14.0, 21.0]).tex_offs(210, 30).add_box([-13.7, -10.0, -5.8], [1.4, 8.0, 11.6]).tex_offs(210, 30).add_box([12.3, -10.0, -5.8], [1.4, 8.0, 11.6]), PartPose::offset(0.0, -12.0, -0.8));
    let part_seg2 = mesh.add_or_replace_child(part_seg1, "segment_2", CubeListBuilder::create().tex_offs(0, 40).add_box([-11.0, -12.0, -11.0], [22.0, 15.0, 22.0]).tex_offs(90, 40).add_box([-12.0, -12.0, -12.0], [24.0, 13.0, 24.0]).tex_offs(188, 40).add_box([-3.5, -13.0, -13.0], [7.0, 13.0, 5.0]).tex_offs(0, 40).add_box([-10.0, -22.0, -10.0], [20.0, 14.0, 20.0]).tex_offs(210, 30).add_box([-13.2, -10.0, -5.5], [1.4, 8.0, 11.0]).tex_offs(210, 30).add_box([11.8, -10.0, -5.5], [1.4, 8.0, 11.0]), PartPose::offset(0.0, -12.0, -0.8));
    let part_seg3 = mesh.add_or_replace_child(part_seg2, "segment_3", CubeListBuilder::create().tex_offs(0, 60).add_box([-10.5, -12.0, -10.5], [21.0, 15.0, 21.0]).tex_offs(86, 60).add_box([-11.5, -12.0, -11.5], [23.0, 13.0, 23.0]).tex_offs(180, 60).add_box([-3.2, -13.0, -12.5], [6.4, 13.0, 5.0]).tex_offs(0, 60).add_box([-9.5, -22.0, -9.5], [19.0, 14.0, 19.0]).tex_offs(210, 30).add_box([-12.7, -10.0, -5.2], [1.3, 8.0, 10.4]).tex_offs(210, 30).add_box([11.4, -10.0, -5.2], [1.3, 8.0, 10.4]), PartPose::offset(0.0, -12.0, -0.9));
    let part_seg4 = mesh.add_or_replace_child(part_seg3, "segment_4", CubeListBuilder::create().tex_offs(0, 80).add_box([-10.0, -12.0, -10.0], [20.0, 15.0, 20.0]).tex_offs(82, 80).add_box([-11.0, -12.0, -11.0], [22.0, 13.0, 22.0]).tex_offs(172, 80).add_box([-3.0, -13.0, -12.0], [6.0, 13.0, 5.0]).tex_offs(0, 80).add_box([-9.0, -22.0, -9.0], [18.0, 14.0, 18.0]).tex_offs(210, 30).add_box([-12.2, -10.0, -5.0], [1.3, 8.0, 10.0]).tex_offs(210, 30).add_box([10.9, -10.0, -5.0], [1.3, 8.0, 10.0]), PartPose::offset(0.0, -12.0, -0.9));
    let part_seg5 = mesh.add_or_replace_child(part_seg4, "segment_5", CubeListBuilder::create().tex_offs(0, 100).add_box([-9.5, -12.0, -9.5], [19.0, 15.0, 19.0]).tex_offs(78, 100).add_box([-10.5, -12.0, -10.5], [21.0, 13.0, 21.0]).tex_offs(164, 100).add_box([-2.8, -13.0, -11.5], [5.6, 13.0, 4.5]).tex_offs(0, 100).add_box([-8.5, -22.0, -8.5], [17.0, 14.0, 17.0]).tex_offs(210, 30).add_box([-11.6, -10.0, -4.8], [1.2, 8.0, 9.6]).tex_offs(210, 30).add_box([10.4, -10.0, -4.8], [1.2, 8.0, 9.6]), PartPose::offset(0.0, -12.0, -1.0));
    let part_seg6 = mesh.add_or_replace_child(part_seg5, "segment_6", CubeListBuilder::create().tex_offs(0, 120).add_box([-9.0, -12.0, -9.0], [18.0, 15.0, 18.0]).tex_offs(74, 120).add_box([-10.0, -12.0, -10.0], [20.0, 13.0, 20.0]).tex_offs(156, 120).add_box([-2.5, -13.0, -11.0], [5.0, 13.0, 4.0]).tex_offs(0, 120).add_box([-8.0, -22.0, -8.0], [16.0, 14.0, 16.0]).tex_offs(210, 30).add_box([-11.1, -10.0, -4.5], [1.2, 8.0, 9.0]).tex_offs(210, 30).add_box([9.9, -10.0, -4.5], [1.2, 8.0, 9.0]), PartPose::offset(0.0, -12.0, -1.0));
    let part_seg7 = mesh.add_or_replace_child(part_seg6, "segment_7", CubeListBuilder::create().tex_offs(0, 140).add_box([-8.8, -12.0, -8.8], [17.6, 15.0, 17.6]).tex_offs(70, 140).add_box([-9.8, -12.0, -9.8], [19.6, 13.0, 19.6]).tex_offs(148, 140).add_box([-2.4, -13.0, -10.8], [4.8, 13.0, 4.0]).tex_offs(0, 140).add_box([-7.8, -22.0, -7.8], [15.6, 14.0, 15.6]).tex_offs(210, 30).add_box([-10.8, -10.0, -4.4], [1.2, 8.0, 8.8]).tex_offs(210, 30).add_box([9.6, -10.0, -4.4], [1.2, 8.0, 8.8]), PartPose::offset(0.0, -12.0, -1.0));
    let part_seg8 = mesh.add_or_replace_child(part_seg7, "segment_8", CubeListBuilder::create().tex_offs(0, 140).add_box([-8.5, -12.0, -8.5], [17.0, 15.0, 17.0]).tex_offs(70, 140).add_box([-9.5, -12.0, -9.5], [19.0, 13.0, 19.0]).tex_offs(148, 140).add_box([-2.2, -13.0, -10.5], [4.4, 13.0, 4.0]).tex_offs(0, 140).add_box([-7.5, -22.0, -7.5], [15.0, 14.0, 15.0]).tex_offs(210, 30).add_box([-10.5, -10.0, -4.2], [1.1, 8.0, 8.4]).tex_offs(210, 30).add_box([9.4, -10.0, -4.2], [1.1, 8.0, 8.4]), PartPose::offset(0.0, -12.0, -1.1));
    let part_seg9 = mesh.add_or_replace_child(part_seg8, "segment_9", CubeListBuilder::create().tex_offs(0, 160).add_box([-8.2, -12.0, -8.2], [16.4, 15.0, 16.4]).tex_offs(66, 160).add_box([-9.2, -12.0, -9.2], [18.4, 13.0, 18.4]).tex_offs(140, 160).add_box([-2.1, -13.0, -10.2], [4.2, 13.0, 4.0]).tex_offs(0, 160).add_box([-7.2, -22.0, -7.2], [14.4, 14.0, 14.4]).tex_offs(210, 30).add_box([-10.2, -10.0, -4.0], [1.1, 8.0, 8.0]).tex_offs(210, 30).add_box([9.1, -10.0, -4.0], [1.1, 8.0, 8.0]), PartPose::offset(0.0, -12.0, -1.1));
    let part_seg10 = mesh.add_or_replace_child(part_seg9, "segment_10", CubeListBuilder::create().tex_offs(0, 160).add_box([-8.0, -12.0, -8.0], [16.0, 15.0, 16.0]).tex_offs(66, 160).add_box([-9.0, -12.0, -9.0], [18.0, 13.0, 18.0]).tex_offs(140, 160).add_box([-2.0, -13.0, -10.0], [4.0, 13.0, 4.0]).tex_offs(0, 160).add_box([-7.0, -22.0, -7.0], [14.0, 14.0, 14.0]).tex_offs(210, 30).add_box([-9.9, -10.0, -3.8], [1.0, 8.0, 7.6]).tex_offs(210, 30).add_box([8.9, -10.0, -3.8], [1.0, 8.0, 7.6]), PartPose::offset(0.0, -12.0, -1.2));
    let part_neck = mesh.add_or_replace_child(part_seg10, "neck", CubeListBuilder::create().tex_offs(0, 160).add_box([-7.5, -12.0, -7.5], [15.0, 15.0, 15.0]).tex_offs(66, 160).add_box([-8.5, -12.0, -8.5], [17.0, 13.0, 17.0]).tex_offs(140, 160).add_box([-1.8, -13.0, -9.5], [3.6, 13.0, 3.8]).tex_offs(0, 160).add_box([-6.5, -20.0, -6.5], [13.0, 10.0, 13.0]), PartPose::offset(0.0, -12.0, -1.2));
    let part_head = mesh.add_or_replace_child(part_neck, "head", CubeListBuilder::create().tex_offs(0, 198).add_box([-7.0, -10.0, -10.0], [14.0, 4.0, 6.0]).tex_offs(42, 198).add_box([-7.0, 6.0, -10.0], [14.0, 4.0, 6.0]).tex_offs(84, 198).add_box([-10.0, -7.0, -10.0], [4.0, 14.0, 6.0]).tex_offs(126, 198).add_box([6.0, -7.0, -10.0], [4.0, 14.0, 6.0]).tex_offs(0, 210).add_box([-6.0, -6.0, -5.0], [12.0, 12.0, 1.0]).tex_offs(0, 210).add_box([-5.5, -5.5, -4.0], [11.0, 11.0, 1.0]).tex_offs(0, 210).add_box([-5.0, -5.0, -3.0], [10.0, 10.0, 1.0]).tex_offs(0, 210).add_box([-4.5, -4.5, -2.0], [9.0, 9.0, 1.0]).tex_offs(0, 210).add_box([-4.0, -4.0, -1.0], [8.0, 8.0, 1.0]).tex_offs(0, 210).add_box([-3.5, -3.5, 0.0], [7.0, 7.0, 1.0]), PartPose::offset(0.0, -12.0, -1.5));
    mesh.add_or_replace_child(part_head, "teeth_outer", CubeListBuilder::create().tex_offs(180, 198).add_box([-1.5, -6.8, -9.2], [3.0, 2.5, 1.5]).tex_offs(190, 198).add_box([-1.5, 4.3, -9.2], [3.0, 2.5, 1.5]).tex_offs(200, 198).add_box([-6.8, -1.5, -9.2], [2.5, 3.0, 1.5]).tex_offs(210, 198).add_box([4.3, -1.5, -9.2], [2.5, 3.0, 1.5]).tex_offs(220, 198).add_box([-5.5, -5.5, -9.2], [2.0, 2.0, 1.5]).tex_offs(228, 198).add_box([3.5, -5.5, -9.2], [2.0, 2.0, 1.5]).tex_offs(236, 198).add_box([-5.5, 3.5, -9.2], [2.0, 2.0, 1.5]).tex_offs(244, 198).add_box([3.5, 3.5, -9.2], [2.0, 2.0, 1.5]), PartPose::ZERO);
    mesh.add_or_replace_child(part_head, "teeth_middle", CubeListBuilder::create().tex_offs(180, 204).add_box([-1.0, -4.8, -6.6], [2.0, 2.0, 1.2]).tex_offs(188, 204).add_box([-1.0, 2.8, -6.6], [2.0, 2.0, 1.2]).tex_offs(196, 204).add_box([-4.8, -1.0, -6.6], [2.0, 2.0, 1.2]).tex_offs(204, 204).add_box([2.8, -1.0, -6.6], [2.0, 2.0, 1.2]).tex_offs(212, 204).add_box([-3.8, -3.8, -6.6], [1.8, 1.8, 1.2]).tex_offs(220, 204).add_box([2.0, -3.8, -6.6], [1.8, 1.8, 1.2]).tex_offs(228, 204).add_box([-3.8, 2.0, -6.6], [1.8, 1.8, 1.2]).tex_offs(236, 204).add_box([2.0, 2.0, -6.6], [1.8, 1.8, 1.2]), PartPose::ZERO);
    mesh.add_or_replace_child(part_head, "teeth_inner", CubeListBuilder::create().tex_offs(180, 210).add_box([-0.75, -3.2, -4.2], [1.5, 1.5, 1.0]).tex_offs(188, 210).add_box([-0.75, 1.7, -4.2], [1.5, 1.5, 1.0]).tex_offs(196, 210).add_box([-3.2, -0.75, -4.2], [1.5, 1.5, 1.0]).tex_offs(204, 210).add_box([1.7, -0.75, -4.2], [1.5, 1.5, 1.0]).tex_offs(212, 210).add_box([-2.5, -2.5, -4.2], [1.2, 1.2, 1.0]).tex_offs(220, 210).add_box([1.3, -2.5, -4.2], [1.2, 1.2, 1.0]).tex_offs(228, 210).add_box([-2.5, 1.3, -4.2], [1.2, 1.2, 1.0]).tex_offs(236, 210).add_box([1.3, 1.3, -4.2], [1.2, 1.2, 1.0]), PartPose::ZERO);
    LayerDefinition::create(mesh, 256, 256)
}

fn anim_sandworm(root: &mut ModelPart, s: &State) {
    let age = s.age_in_ticks;
    let rearing = clamp(s.rearing_progress, 0.0, 1.0);
    let total_pitch;
    if s.has_target {
        let dist_norm = clamp((s.target_distance - 3.0) / 20.0, 0.0, 1.0);
        total_pitch = lerp(dist_norm, 0.35, 0.15);
    } else {
        total_pitch = 0.12;
    }
    let w0 = sin(age * 0.035) * 0.015;
    let w1 = sin(age * 0.035 - 0.25) * 0.02;
    let w2 = sin(age * 0.035 - 0.50) * 0.02;
    let w3 = sin(age * 0.035 - 0.75) * 0.025;
    let w4 = sin(age * 0.035 - 1.00) * 0.025;
    let w5 = sin(age * 0.035 - 1.25) * 0.025;
    let w6 = sin(age * 0.035 - 1.50) * 0.025;
    let w7 = sin(age * 0.035 - 1.75) * 0.025;
    let w8 = sin(age * 0.035 - 2.00) * 0.025;
    let w9 = sin(age * 0.035 - 2.25) * 0.03;
    let w10 = sin(age * 0.035 - 2.50) * 0.03;
    let w11 = sin(age * 0.035 - 2.75) * 0.035;
    let w12 = sin(age * 0.035 - 3.00) * 0.035;
    let rel_yaw_rad = clamp(s.target_relative_yaw * (PI / 180.0), -1.1, 1.1);
    let sway = cos(age * 0.025) * 0.025;
    let rear_base_pitch = (total_pitch * 0.04) + w0 + s.ground_slope_pitch * 0.5;
    let rear_seg1_pitch = (total_pitch * 0.06) + w1;
    let rear_seg2_pitch = (total_pitch * 0.08) + w2;
    let rear_seg3_pitch = (total_pitch * 0.09) + w3;
    let rear_seg4_pitch = (total_pitch * 0.10) + w4;
    let rear_seg5_pitch = (total_pitch * 0.10) + w5;
    let rear_seg6_pitch = (total_pitch * 0.10) + w6;
    let rear_seg7_pitch = (total_pitch * 0.09) + w7;
    let rear_seg8_pitch = (total_pitch * 0.08) + w8;
    let rear_seg9_pitch = (total_pitch * 0.07) + w9;
    let rear_seg10_pitch = (total_pitch * 0.06) + w10;
    let rear_neck_pitch = (total_pitch * 0.05) + w11;
    let rear_head_pitch = (total_pitch * 0.04) + w12;
    let rear_base_yaw = (rel_yaw_rad * 0.04) + sway * 0.15;
    let rear_seg1_yaw = (rel_yaw_rad * 0.06) + sway * 0.3;
    let rear_seg2_yaw = (rel_yaw_rad * 0.08) + sway * 0.45;
    let rear_seg3_yaw = (rel_yaw_rad * 0.10) + sway * 0.6;
    let rear_seg4_yaw = (rel_yaw_rad * 0.11) + sway * 0.75;
    let rear_seg5_yaw = (rel_yaw_rad * 0.12) + sway * 0.9;
    let rear_seg6_yaw = (rel_yaw_rad * 0.12) + sway * 1.05;
    let rear_seg7_yaw = (rel_yaw_rad * 0.11) + sway * 1.2;
    let rear_seg8_yaw = (rel_yaw_rad * 0.10) + sway * 1.35;
    let rear_seg9_yaw = (rel_yaw_rad * 0.08) + sway * 1.5;
    let rear_seg10_yaw = (rel_yaw_rad * 0.06) + sway * 1.65;
    let rear_neck_yaw = (rel_yaw_rad * 0.05) + sway * 1.8;
    let rear_head_yaw = (rel_yaw_rad * 0.04) + sway * 2.0;
    let roll_base = (rel_yaw_rad * 0.03) + s.ground_slope_roll * 0.5;
    let roll_seg1 = (rel_yaw_rad * 0.04) + sway * 0.2;
    let roll_seg2 = (rel_yaw_rad * 0.05) + sway * 0.3;
    let roll_seg3 = (rel_yaw_rad * 0.06) + sway * 0.4;
    let roll_seg4 = (rel_yaw_rad * 0.07) + sway * 0.5;
    let roll_seg5 = (rel_yaw_rad * 0.08) + sway * 0.6;
    let roll_seg6 = (rel_yaw_rad * 0.08) + sway * 0.6;
    let roll_seg7 = (rel_yaw_rad * 0.07) + sway * 0.5;
    let roll_seg8 = (rel_yaw_rad * 0.06) + sway * 0.4;
    let roll_seg9 = (rel_yaw_rad * 0.05) + sway * 0.3;
    let roll_seg10 = (rel_yaw_rad * 0.04) + sway * 0.2;
    let roll_neck = (rel_yaw_rad * 0.03) + sway * 0.15;
    let roll_head = (rel_yaw_rad * 0.02) + sway * 0.1;
    bone(root, &["body", "base"]).x_rot = rear_base_pitch * rearing;
    bone(root, &["body", "base"]).y_rot = rear_base_yaw;
    bone(root, &["body", "base"]).z_rot = roll_base;
    bone(root, &["body", "base", "segment_1"]).x_rot = rear_seg1_pitch * rearing;
    bone(root, &["body", "base", "segment_1"]).y_rot = rear_seg1_yaw;
    bone(root, &["body", "base", "segment_1"]).z_rot = roll_seg1;
    bone(root, &["body", "base", "segment_1", "segment_2"]).x_rot = rear_seg2_pitch * rearing;
    bone(root, &["body", "base", "segment_1", "segment_2"]).y_rot = rear_seg2_yaw;
    bone(root, &["body", "base", "segment_1", "segment_2"]).z_rot = roll_seg2;
    bone(root, &["body", "base", "segment_1", "segment_2", "segment_3"]).x_rot = rear_seg3_pitch * rearing;
    bone(root, &["body", "base", "segment_1", "segment_2", "segment_3"]).y_rot = rear_seg3_yaw;
    bone(root, &["body", "base", "segment_1", "segment_2", "segment_3"]).z_rot = roll_seg3;
    bone(root, &["body", "base", "segment_1", "segment_2", "segment_3", "segment_4"]).x_rot = rear_seg4_pitch * rearing;
    bone(root, &["body", "base", "segment_1", "segment_2", "segment_3", "segment_4"]).y_rot = rear_seg4_yaw;
    bone(root, &["body", "base", "segment_1", "segment_2", "segment_3", "segment_4"]).z_rot = roll_seg4;
    bone(root, &["body", "base", "segment_1", "segment_2", "segment_3", "segment_4", "segment_5"]).x_rot = rear_seg5_pitch * rearing;
    bone(root, &["body", "base", "segment_1", "segment_2", "segment_3", "segment_4", "segment_5"]).y_rot = rear_seg5_yaw;
    bone(root, &["body", "base", "segment_1", "segment_2", "segment_3", "segment_4", "segment_5"]).z_rot = roll_seg5;
    bone(root, &["body", "base", "segment_1", "segment_2", "segment_3", "segment_4", "segment_5", "segment_6"]).x_rot = rear_seg6_pitch * rearing;
    bone(root, &["body", "base", "segment_1", "segment_2", "segment_3", "segment_4", "segment_5", "segment_6"]).y_rot = rear_seg6_yaw;
    bone(root, &["body", "base", "segment_1", "segment_2", "segment_3", "segment_4", "segment_5", "segment_6"]).z_rot = roll_seg6;
    bone(root, &["body", "base", "segment_1", "segment_2", "segment_3", "segment_4", "segment_5", "segment_6", "segment_7"]).x_rot = rear_seg7_pitch * rearing;
    bone(root, &["body", "base", "segment_1", "segment_2", "segment_3", "segment_4", "segment_5", "segment_6", "segment_7"]).y_rot = rear_seg7_yaw;
    bone(root, &["body", "base", "segment_1", "segment_2", "segment_3", "segment_4", "segment_5", "segment_6", "segment_7"]).z_rot = roll_seg7;
    bone(root, &["body", "base", "segment_1", "segment_2", "segment_3", "segment_4", "segment_5", "segment_6", "segment_7", "segment_8"]).x_rot = rear_seg8_pitch * rearing;
    bone(root, &["body", "base", "segment_1", "segment_2", "segment_3", "segment_4", "segment_5", "segment_6", "segment_7", "segment_8"]).y_rot = rear_seg8_yaw;
    bone(root, &["body", "base", "segment_1", "segment_2", "segment_3", "segment_4", "segment_5", "segment_6", "segment_7", "segment_8"]).z_rot = roll_seg8;
    bone(root, &["body", "base", "segment_1", "segment_2", "segment_3", "segment_4", "segment_5", "segment_6", "segment_7", "segment_8", "segment_9"]).x_rot = rear_seg9_pitch * rearing;
    bone(root, &["body", "base", "segment_1", "segment_2", "segment_3", "segment_4", "segment_5", "segment_6", "segment_7", "segment_8", "segment_9"]).y_rot = rear_seg9_yaw;
    bone(root, &["body", "base", "segment_1", "segment_2", "segment_3", "segment_4", "segment_5", "segment_6", "segment_7", "segment_8", "segment_9"]).z_rot = roll_seg9;
    bone(root, &["body", "base", "segment_1", "segment_2", "segment_3", "segment_4", "segment_5", "segment_6", "segment_7", "segment_8", "segment_9", "segment_10"]).x_rot = rear_seg10_pitch * rearing;
    bone(root, &["body", "base", "segment_1", "segment_2", "segment_3", "segment_4", "segment_5", "segment_6", "segment_7", "segment_8", "segment_9", "segment_10"]).y_rot = rear_seg10_yaw;
    bone(root, &["body", "base", "segment_1", "segment_2", "segment_3", "segment_4", "segment_5", "segment_6", "segment_7", "segment_8", "segment_9", "segment_10"]).z_rot = roll_seg10;
    bone(root, &["body", "base", "segment_1", "segment_2", "segment_3", "segment_4", "segment_5", "segment_6", "segment_7", "segment_8", "segment_9", "segment_10", "neck"]).x_rot = rear_neck_pitch * rearing;
    bone(root, &["body", "base", "segment_1", "segment_2", "segment_3", "segment_4", "segment_5", "segment_6", "segment_7", "segment_8", "segment_9", "segment_10", "neck"]).y_rot = rear_neck_yaw;
    bone(root, &["body", "base", "segment_1", "segment_2", "segment_3", "segment_4", "segment_5", "segment_6", "segment_7", "segment_8", "segment_9", "segment_10", "neck"]).z_rot = roll_neck;
    bone(root, &["body", "base", "segment_1", "segment_2", "segment_3", "segment_4", "segment_5", "segment_6", "segment_7", "segment_8", "segment_9", "segment_10", "neck", "head"]).x_rot = rear_head_pitch * rearing;
    bone(root, &["body", "base", "segment_1", "segment_2", "segment_3", "segment_4", "segment_5", "segment_6", "segment_7", "segment_8", "segment_9", "segment_10", "neck", "head"]).y_rot = rear_head_yaw;
    bone(root, &["body", "base", "segment_1", "segment_2", "segment_3", "segment_4", "segment_5", "segment_6", "segment_7", "segment_8", "segment_9", "segment_10", "neck", "head"]).z_rot = roll_head;
    if s.breaching {
        let bp = s.breach_progress;
        let smooth_breach = sin(bp * (PI * 0.5));
        let uncurl_wave = (1.0 - smooth_breach) * 0.35;
        bone(root, &["body", "base"]).x_rot = bone(root, &["body", "base"]).x_rot * smooth_breach - uncurl_wave * 0.2;
        bone(root, &["body", "base", "segment_1"]).x_rot = bone(root, &["body", "base", "segment_1"]).x_rot * smooth_breach - uncurl_wave * 0.3;
        bone(root, &["body", "base", "segment_1", "segment_2"]).x_rot = bone(root, &["body", "base", "segment_1", "segment_2"]).x_rot * smooth_breach - uncurl_wave * 0.4;
        bone(root, &["body", "base", "segment_1", "segment_2", "segment_3"]).x_rot = bone(root, &["body", "base", "segment_1", "segment_2", "segment_3"]).x_rot * smooth_breach - uncurl_wave * 0.5;
        bone(root, &["body", "base", "segment_1", "segment_2", "segment_3", "segment_4"]).x_rot = bone(root, &["body", "base", "segment_1", "segment_2", "segment_3", "segment_4"]).x_rot * smooth_breach - uncurl_wave * 0.6;
        bone(root, &["body", "base", "segment_1", "segment_2", "segment_3", "segment_4", "segment_5"]).x_rot = bone(root, &["body", "base", "segment_1", "segment_2", "segment_3", "segment_4", "segment_5"]).x_rot * smooth_breach - uncurl_wave * 0.7;
        bone(root, &["body", "base", "segment_1", "segment_2", "segment_3", "segment_4", "segment_5", "segment_6"]).x_rot = bone(root, &["body", "base", "segment_1", "segment_2", "segment_3", "segment_4", "segment_5", "segment_6"]).x_rot * smooth_breach - uncurl_wave * 0.8;
        bone(root, &["body", "base", "segment_1", "segment_2", "segment_3", "segment_4", "segment_5", "segment_6", "segment_7"]).x_rot = bone(root, &["body", "base", "segment_1", "segment_2", "segment_3", "segment_4", "segment_5", "segment_6", "segment_7"]).x_rot * smooth_breach - uncurl_wave * 0.9;
        bone(root, &["body", "base", "segment_1", "segment_2", "segment_3", "segment_4", "segment_5", "segment_6", "segment_7", "segment_8"]).x_rot = bone(root, &["body", "base", "segment_1", "segment_2", "segment_3", "segment_4", "segment_5", "segment_6", "segment_7", "segment_8"]).x_rot * smooth_breach - uncurl_wave * 1.0;
        bone(root, &["body", "base", "segment_1", "segment_2", "segment_3", "segment_4", "segment_5", "segment_6", "segment_7", "segment_8", "segment_9"]).x_rot = bone(root, &["body", "base", "segment_1", "segment_2", "segment_3", "segment_4", "segment_5", "segment_6", "segment_7", "segment_8", "segment_9"]).x_rot * smooth_breach - uncurl_wave * 1.0;
        bone(root, &["body", "base", "segment_1", "segment_2", "segment_3", "segment_4", "segment_5", "segment_6", "segment_7", "segment_8", "segment_9", "segment_10"]).x_rot = bone(root, &["body", "base", "segment_1", "segment_2", "segment_3", "segment_4", "segment_5", "segment_6", "segment_7", "segment_8", "segment_9", "segment_10"]).x_rot * smooth_breach - uncurl_wave * 0.9;
        bone(root, &["body", "base", "segment_1", "segment_2", "segment_3", "segment_4", "segment_5", "segment_6", "segment_7", "segment_8", "segment_9", "segment_10", "neck"]).x_rot = bone(root, &["body", "base", "segment_1", "segment_2", "segment_3", "segment_4", "segment_5", "segment_6", "segment_7", "segment_8", "segment_9", "segment_10", "neck"]).x_rot * smooth_breach - uncurl_wave * 0.8;
        bone(root, &["body", "base", "segment_1", "segment_2", "segment_3", "segment_4", "segment_5", "segment_6", "segment_7", "segment_8", "segment_9", "segment_10", "neck", "head"]).x_rot = bone(root, &["body", "base", "segment_1", "segment_2", "segment_3", "segment_4", "segment_5", "segment_6", "segment_7", "segment_8", "segment_9", "segment_10", "neck", "head"]).x_rot * smooth_breach - uncurl_wave * 0.6;
    }
    if s.submerging {
        let sp = s.submerge_progress;
        let dive_curve = sin(sp * PI) * 0.55;
        bone(root, &["body", "base", "segment_1", "segment_2", "segment_3", "segment_4"]).x_rot += dive_curve * 0.10;
        bone(root, &["body", "base", "segment_1", "segment_2", "segment_3", "segment_4", "segment_5"]).x_rot += dive_curve * 0.15;
        bone(root, &["body", "base", "segment_1", "segment_2", "segment_3", "segment_4", "segment_5", "segment_6"]).x_rot += dive_curve * 0.20;
        bone(root, &["body", "base", "segment_1", "segment_2", "segment_3", "segment_4", "segment_5", "segment_6", "segment_7"]).x_rot += dive_curve * 0.25;
        bone(root, &["body", "base", "segment_1", "segment_2", "segment_3", "segment_4", "segment_5", "segment_6", "segment_7", "segment_8"]).x_rot += dive_curve * 0.30;
        bone(root, &["body", "base", "segment_1", "segment_2", "segment_3", "segment_4", "segment_5", "segment_6", "segment_7", "segment_8", "segment_9"]).x_rot += dive_curve * 0.35;
        bone(root, &["body", "base", "segment_1", "segment_2", "segment_3", "segment_4", "segment_5", "segment_6", "segment_7", "segment_8", "segment_9", "segment_10"]).x_rot += dive_curve * 0.38;
        bone(root, &["body", "base", "segment_1", "segment_2", "segment_3", "segment_4", "segment_5", "segment_6", "segment_7", "segment_8", "segment_9", "segment_10", "neck"]).x_rot += dive_curve * 0.42;
        bone(root, &["body", "base", "segment_1", "segment_2", "segment_3", "segment_4", "segment_5", "segment_6", "segment_7", "segment_8", "segment_9", "segment_10", "neck", "head"]).x_rot += dive_curve * 0.48;
    }
    if s.bite_progress > 0.0 {
        let p = s.bite_progress;
        let strike_curve;
        if p < 0.30 {
            let windup = sin(p / 0.30 * (PI * 0.5));
            strike_curve = -windup * 0.35;
        } else if p <= 0.70 {
            let lunge = sin((p - 0.30) / 0.40 * (PI * 0.5));
            strike_curve = lerp(lunge, -0.35, 1.25);
        } else {
            let recover = sin((p - 0.70) / 0.30 * (PI * 0.5));
            strike_curve = lerp(recover, 1.25, 0.0);
        }
        bone(root, &["body", "base"]).x_rot += strike_curve * 0.08;
        bone(root, &["body", "base", "segment_1"]).x_rot += strike_curve * 0.09;
        bone(root, &["body", "base", "segment_1", "segment_2"]).x_rot += strike_curve * 0.10;
        bone(root, &["body", "base", "segment_1", "segment_2", "segment_3"]).x_rot += strike_curve * 0.11;
        bone(root, &["body", "base", "segment_1", "segment_2", "segment_3", "segment_4"]).x_rot += strike_curve * 0.12;
        bone(root, &["body", "base", "segment_1", "segment_2", "segment_3", "segment_4", "segment_5"]).x_rot += strike_curve * 0.13;
        bone(root, &["body", "base", "segment_1", "segment_2", "segment_3", "segment_4", "segment_5", "segment_6"]).x_rot += strike_curve * 0.14;
        bone(root, &["body", "base", "segment_1", "segment_2", "segment_3", "segment_4", "segment_5", "segment_6", "segment_7"]).x_rot += strike_curve * 0.14;
        bone(root, &["body", "base", "segment_1", "segment_2", "segment_3", "segment_4", "segment_5", "segment_6", "segment_7", "segment_8"]).x_rot += strike_curve * 0.13;
        bone(root, &["body", "base", "segment_1", "segment_2", "segment_3", "segment_4", "segment_5", "segment_6", "segment_7", "segment_8", "segment_9"]).x_rot += strike_curve * 0.12;
        bone(root, &["body", "base", "segment_1", "segment_2", "segment_3", "segment_4", "segment_5", "segment_6", "segment_7", "segment_8", "segment_9", "segment_10"]).x_rot += strike_curve * 0.11;
        bone(root, &["body", "base", "segment_1", "segment_2", "segment_3", "segment_4", "segment_5", "segment_6", "segment_7", "segment_8", "segment_9", "segment_10", "neck"]).x_rot += strike_curve * 0.10;
        bone(root, &["body", "base", "segment_1", "segment_2", "segment_3", "segment_4", "segment_5", "segment_6", "segment_7", "segment_8", "segment_9", "segment_10", "neck", "head"]).x_rot += strike_curve * 0.08;
        let open_progress;
        let snap_progress;
        if p < 0.30 {
            open_progress = sin(p / 0.30 * (PI * 0.5));
            snap_progress = 0.0;
        } else if p <= 0.70 {
            let frac = (p - 0.30) / 0.40;
            open_progress = 1.0 - frac;
            snap_progress = sin(frac * (PI * 0.5));
        } else {
            let frac = (p - 0.70) / 0.30;
            open_progress = 0.0;
            snap_progress = 1.0 - frac;
        }
        let head_open = 1.0 + (open_progress * 0.28) - (snap_progress * 0.20);
        bone(root, &["body", "base", "segment_1", "segment_2", "segment_3", "segment_4", "segment_5", "segment_6", "segment_7", "segment_8", "segment_9", "segment_10", "neck", "head"]).x_scale = head_open;
        bone(root, &["body", "base", "segment_1", "segment_2", "segment_3", "segment_4", "segment_5", "segment_6", "segment_7", "segment_8", "segment_9", "segment_10", "neck", "head"]).y_scale = head_open;
        bone(root, &["body", "base", "segment_1", "segment_2", "segment_3", "segment_4", "segment_5", "segment_6", "segment_7", "segment_8", "segment_9", "segment_10", "neck", "head", "teeth_outer"]).x_scale = 1.0 + (open_progress * 0.32) - (snap_progress * 0.35);
        bone(root, &["body", "base", "segment_1", "segment_2", "segment_3", "segment_4", "segment_5", "segment_6", "segment_7", "segment_8", "segment_9", "segment_10", "neck", "head", "teeth_outer"]).y_scale = bone(root, &["body", "base", "segment_1", "segment_2", "segment_3", "segment_4", "segment_5", "segment_6", "segment_7", "segment_8", "segment_9", "segment_10", "neck", "head", "teeth_outer"]).x_scale;
        bone(root, &["body", "base", "segment_1", "segment_2", "segment_3", "segment_4", "segment_5", "segment_6", "segment_7", "segment_8", "segment_9", "segment_10", "neck", "head", "teeth_middle"]).x_scale = 1.0 + (open_progress * 0.28) - (snap_progress * 0.38);
        bone(root, &["body", "base", "segment_1", "segment_2", "segment_3", "segment_4", "segment_5", "segment_6", "segment_7", "segment_8", "segment_9", "segment_10", "neck", "head", "teeth_middle"]).y_scale = bone(root, &["body", "base", "segment_1", "segment_2", "segment_3", "segment_4", "segment_5", "segment_6", "segment_7", "segment_8", "segment_9", "segment_10", "neck", "head", "teeth_middle"]).x_scale;
        bone(root, &["body", "base", "segment_1", "segment_2", "segment_3", "segment_4", "segment_5", "segment_6", "segment_7", "segment_8", "segment_9", "segment_10", "neck", "head", "teeth_inner"]).x_scale = 1.0 + (open_progress * 0.24) - (snap_progress * 0.42);
        bone(root, &["body", "base", "segment_1", "segment_2", "segment_3", "segment_4", "segment_5", "segment_6", "segment_7", "segment_8", "segment_9", "segment_10", "neck", "head", "teeth_inner"]).y_scale = bone(root, &["body", "base", "segment_1", "segment_2", "segment_3", "segment_4", "segment_5", "segment_6", "segment_7", "segment_8", "segment_9", "segment_10", "neck", "head", "teeth_inner"]).x_scale;
        bone(root, &["body", "base", "segment_1", "segment_2", "segment_3", "segment_4", "segment_5", "segment_6", "segment_7", "segment_8", "segment_9", "segment_10", "neck", "head", "teeth_outer"]).z = (open_progress * 2.0) - (snap_progress * 4.5);
        bone(root, &["body", "base", "segment_1", "segment_2", "segment_3", "segment_4", "segment_5", "segment_6", "segment_7", "segment_8", "segment_9", "segment_10", "neck", "head", "teeth_middle"]).z = (open_progress * 2.5) - (snap_progress * 5.5);
        bone(root, &["body", "base", "segment_1", "segment_2", "segment_3", "segment_4", "segment_5", "segment_6", "segment_7", "segment_8", "segment_9", "segment_10", "neck", "head", "teeth_inner"]).z = (open_progress * 3.0) - (snap_progress * 6.5);
        bone(root, &["body", "base", "segment_1", "segment_2", "segment_3", "segment_4", "segment_5", "segment_6", "segment_7", "segment_8", "segment_9", "segment_10", "neck", "head", "teeth_outer"]).x_rot = snap_progress * 0.22;
        bone(root, &["body", "base", "segment_1", "segment_2", "segment_3", "segment_4", "segment_5", "segment_6", "segment_7", "segment_8", "segment_9", "segment_10", "neck", "head", "teeth_middle"]).x_rot = -snap_progress * 0.22;
        bone(root, &["body", "base", "segment_1", "segment_2", "segment_3", "segment_4", "segment_5", "segment_6", "segment_7", "segment_8", "segment_9", "segment_10", "neck", "head", "teeth_inner"]).x_rot = snap_progress * 0.18;
        bone(root, &["body", "base", "segment_1", "segment_2", "segment_3", "segment_4", "segment_5", "segment_6", "segment_7", "segment_8", "segment_9", "segment_10", "neck", "head", "teeth_outer"]).z_rot = snap_progress * 0.35;
        bone(root, &["body", "base", "segment_1", "segment_2", "segment_3", "segment_4", "segment_5", "segment_6", "segment_7", "segment_8", "segment_9", "segment_10", "neck", "head", "teeth_middle"]).z_rot = -snap_progress * 0.45;
        bone(root, &["body", "base", "segment_1", "segment_2", "segment_3", "segment_4", "segment_5", "segment_6", "segment_7", "segment_8", "segment_9", "segment_10", "neck", "head", "teeth_inner"]).z_rot = snap_progress * 0.55;
        bone(root, &["body"]).z = -strike_curve * 14.0;
    } else {
        bone(root, &["body", "base", "segment_1", "segment_2", "segment_3", "segment_4", "segment_5", "segment_6", "segment_7", "segment_8", "segment_9", "segment_10", "neck", "head"]).x_scale = 1.0;
        bone(root, &["body", "base", "segment_1", "segment_2", "segment_3", "segment_4", "segment_5", "segment_6", "segment_7", "segment_8", "segment_9", "segment_10", "neck", "head"]).y_scale = 1.0;
        bone(root, &["body", "base", "segment_1", "segment_2", "segment_3", "segment_4", "segment_5", "segment_6", "segment_7", "segment_8", "segment_9", "segment_10", "neck", "head", "teeth_outer"]).x_scale = 1.0;
        bone(root, &["body", "base", "segment_1", "segment_2", "segment_3", "segment_4", "segment_5", "segment_6", "segment_7", "segment_8", "segment_9", "segment_10", "neck", "head", "teeth_outer"]).y_scale = 1.0;
        bone(root, &["body", "base", "segment_1", "segment_2", "segment_3", "segment_4", "segment_5", "segment_6", "segment_7", "segment_8", "segment_9", "segment_10", "neck", "head", "teeth_middle"]).x_scale = 1.0;
        bone(root, &["body", "base", "segment_1", "segment_2", "segment_3", "segment_4", "segment_5", "segment_6", "segment_7", "segment_8", "segment_9", "segment_10", "neck", "head", "teeth_middle"]).y_scale = 1.0;
        bone(root, &["body", "base", "segment_1", "segment_2", "segment_3", "segment_4", "segment_5", "segment_6", "segment_7", "segment_8", "segment_9", "segment_10", "neck", "head", "teeth_inner"]).x_scale = 1.0;
        bone(root, &["body", "base", "segment_1", "segment_2", "segment_3", "segment_4", "segment_5", "segment_6", "segment_7", "segment_8", "segment_9", "segment_10", "neck", "head", "teeth_inner"]).y_scale = 1.0;
        bone(root, &["body", "base", "segment_1", "segment_2", "segment_3", "segment_4", "segment_5", "segment_6", "segment_7", "segment_8", "segment_9", "segment_10", "neck", "head", "teeth_outer"]).z = sin(age * 0.06) * 0.05;
        bone(root, &["body", "base", "segment_1", "segment_2", "segment_3", "segment_4", "segment_5", "segment_6", "segment_7", "segment_8", "segment_9", "segment_10", "neck", "head", "teeth_middle"]).z = cos(age * 0.06 + 1.0) * 0.05;
        bone(root, &["body", "base", "segment_1", "segment_2", "segment_3", "segment_4", "segment_5", "segment_6", "segment_7", "segment_8", "segment_9", "segment_10", "neck", "head", "teeth_inner"]).z = sin(age * 0.06 + 2.0) * 0.05;
        bone(root, &["body", "base", "segment_1", "segment_2", "segment_3", "segment_4", "segment_5", "segment_6", "segment_7", "segment_8", "segment_9", "segment_10", "neck", "head", "teeth_outer"]).x_rot = cos(age * 0.04) * 0.015;
        bone(root, &["body", "base", "segment_1", "segment_2", "segment_3", "segment_4", "segment_5", "segment_6", "segment_7", "segment_8", "segment_9", "segment_10", "neck", "head", "teeth_middle"]).x_rot = -cos(age * 0.045 + 0.8) * 0.02;
        bone(root, &["body", "base", "segment_1", "segment_2", "segment_3", "segment_4", "segment_5", "segment_6", "segment_7", "segment_8", "segment_9", "segment_10", "neck", "head", "teeth_inner"]).x_rot = cos(age * 0.05 + 1.6) * 0.025;
        bone(root, &["body", "base", "segment_1", "segment_2", "segment_3", "segment_4", "segment_5", "segment_6", "segment_7", "segment_8", "segment_9", "segment_10", "neck", "head", "teeth_outer"]).z_rot = sin(age * 0.04) * 0.035;
        bone(root, &["body", "base", "segment_1", "segment_2", "segment_3", "segment_4", "segment_5", "segment_6", "segment_7", "segment_8", "segment_9", "segment_10", "neck", "head", "teeth_middle"]).z_rot = -sin(age * 0.045 + 1.2) * 0.04;
        bone(root, &["body", "base", "segment_1", "segment_2", "segment_3", "segment_4", "segment_5", "segment_6", "segment_7", "segment_8", "segment_9", "segment_10", "neck", "head", "teeth_inner"]).z_rot = sin(age * 0.05 + 2.4) * 0.045;
        bone(root, &["body"]).z = 0.0;
    }
    let pulse = sin(age * 0.05) * 0.02;
    bone(root, &["body", "base", "sub_ring_1"]).x_scale = 1.0 + pulse;
    bone(root, &["body", "base", "sub_ring_1"]).z_scale = 1.0 + pulse;
    bone(root, &["body", "base", "sub_ring_1"]).x_rot = -bone(root, &["body", "base"]).x_rot + (s.ground_slope_pitch * 0.05);
    bone(root, &["body", "base", "sub_ring_1"]).y_rot = -bone(root, &["body", "base"]).y_rot;
    bone(root, &["body", "base", "sub_ring_1"]).z_rot = -bone(root, &["body", "base"]).z_rot + (s.ground_slope_roll * 0.05);
    bone(root, &["body", "base", "sub_ring_1", "sub_ring_2"]).x_scale = 1.0 + pulse * 1.5;
    bone(root, &["body", "base", "sub_ring_1", "sub_ring_2"]).z_scale = 1.0 + pulse * 1.5;
    bone(root, &["body", "base", "sub_ring_1", "sub_ring_2"]).x_rot = s.ground_slope_pitch * 0.05;
    bone(root, &["body", "base", "sub_ring_1", "sub_ring_2"]).y_rot = 0.0;
    bone(root, &["body", "base", "sub_ring_1", "sub_ring_2"]).z_rot = s.ground_slope_roll * 0.05;
    bone(root, &["body", "base", "sub_ring_1", "sub_ring_2", "sub_ring_3"]).x_scale = 1.0 + pulse * 2.0;
    bone(root, &["body", "base", "sub_ring_1", "sub_ring_2", "sub_ring_3"]).z_scale = 1.0 + pulse * 2.0;
    bone(root, &["body", "base", "sub_ring_1", "sub_ring_2", "sub_ring_3"]).x_rot = s.ground_slope_pitch * 0.05;
    bone(root, &["body", "base", "sub_ring_1", "sub_ring_2", "sub_ring_3"]).y_rot = 0.0;
    bone(root, &["body", "base", "sub_ring_1", "sub_ring_2", "sub_ring_3"]).z_rot = s.ground_slope_roll * 0.05;
    let sink_model_units = s.ground_sink * (16.0 / 7.5);
    if s.burrowed {
        bone(root, &["body"]).y = 24.0 + 200.0;
    } else if s.submerging {
        let sp = s.submerge_progress;
        let smooth_sub = sin(sp * (PI * 0.5));
        bone(root, &["body"]).y = 24.0 + (smooth_sub * 180.0) + sink_model_units;
    } else if s.breaching {
        let bp = s.breach_progress;
        let smooth_breach = sin(bp * (PI * 0.5));
        bone(root, &["body"]).y = 24.0 + 180.0 * (1.0 - smooth_breach) + sink_model_units;
    } else {
        let mut bite_drop = 0.0;
        if s.bite_progress > 0.0 {
            let p = s.bite_progress;
            if p >= 0.30 && p <= 0.70 {
                let lunge = sin((p - 0.30) / 0.40 * (PI * 0.5));
                bite_drop = lunge * 28.0;
            } else if p > 0.70 {
                let recover = sin((p - 0.70) / 0.30 * (PI * 0.5));
                bite_drop = (1.0 - recover) * 28.0;
            }
        }
        bone(root, &["body"]).y = 24.0 + sink_model_units + bite_drop;
    }
    bone(root, &["body"]).visible = !s.burrowed;
}

fn layer_scavenger_vulture() -> LayerDefinition {
    let mut mesh = MeshDefinition::new();
    let root = mesh.root();
    let part_body = mesh.add_or_replace_child(root, "body", CubeListBuilder::create().tex_offs(0, 32).add_box([-4.0, -3.5, -6.0], [8.0, 7.0, 13.0]).tex_offs(0, 54).add_box([-3.0, -5.5, -2.0], [6.0, 2.0, 8.0]), PartPose::offset(0.0, 13.0, 0.0));
    let part_neck = mesh.add_or_replace_child(part_body, "neck", CubeListBuilder::create().tex_offs(44, 32).add_box([-2.0, -6.0, -3.0], [4.0, 7.0, 4.0]), PartPose::offset(0.0, -1.0, -6.0));
    mesh.add_or_replace_child(part_neck, "head", CubeListBuilder::create().tex_offs(0, 0).add_box([-2.5, -2.5, -5.0], [5.0, 5.0, 5.0]).tex_offs(22, 0).add_box([-1.5, -1.0, -9.0], [3.0, 3.0, 4.0]).tex_offs(36, 0).add_box([-1.0, 1.0, -10.0], [2.0, 2.0, 2.0]).tex_offs(0, 12).add_box([-1.0, -3.5, -4.0], [2.0, 2.0, 3.0]), PartPose::offset(0.0, -5.0, -1.0));
    mesh.add_or_replace_child(part_body, "tail", CubeListBuilder::create().tex_offs(0, 66).add_box([-3.5, -0.5, 0.0], [7.0, 1.0, 10.0]), PartPose::offset(0.0, -1.0, 7.0));
    mesh.add_or_replace_child(part_body, "right_wing", CubeListBuilder::create().tex_offs(44, 0).add_box([-10.0, -0.5, -4.0], [10.0, 1.0, 8.0]).tex_offs(44, 11).add_box([-22.0, -0.5, -3.0], [12.0, 1.0, 7.0]).tex_offs(44, 21).add_box([-28.0, -0.5, -2.0], [6.0, 1.0, 5.0]), PartPose::offset(-4.0, -1.5, -2.0));
    mesh.add_or_replace_child(part_body, "left_wing", CubeListBuilder::create().tex_offs(84, 0).add_box([0.0, -0.5, -4.0], [10.0, 1.0, 8.0]).tex_offs(84, 11).add_box([10.0, -0.5, -3.0], [12.0, 1.0, 7.0]).tex_offs(84, 21).add_box([22.0, -0.5, -2.0], [6.0, 1.0, 5.0]), PartPose::offset(4.0, -1.5, -2.0));
    mesh.add_or_replace_child(root, "right_leg", CubeListBuilder::create().tex_offs(0, 80).add_box([-1.0, 0.0, -1.0], [2.0, 7.0, 2.0]).tex_offs(10, 80).add_box([-1.5, 6.0, -4.0], [3.0, 1.0, 5.0]), PartPose::offset(-2.5, 16.5, 2.0));
    mesh.add_or_replace_child(root, "left_leg", CubeListBuilder::create().tex_offs(0, 80).add_box([-1.0, 0.0, -1.0], [2.0, 7.0, 2.0]).tex_offs(10, 80).add_box([-1.5, 6.0, -4.0], [3.0, 1.0, 5.0]), PartPose::offset(2.5, 16.5, 2.0));
    LayerDefinition::create(mesh, 128, 128)
}

fn anim_scavenger_vulture(root: &mut ModelPart, s: &State) {
    bone(root, &["body", "neck", "head"]).y_rot = s.y_rot * (PI / 180.0);
    bone(root, &["body", "neck", "head"]).x_rot = s.x_rot * (PI / 180.0);
    if s.is_deactivated {
        bone(root, &["body", "right_wing"]).z_rot = 0.95;
        bone(root, &["body", "left_wing"]).z_rot = -0.95;
        bone(root, &["body", "right_wing"]).x_rot = 0.35;
        bone(root, &["body", "left_wing"]).x_rot = 0.35;
        bone(root, &["body", "neck"]).x_rot = 0.4;
        bone(root, &["body", "neck", "head"]).x_rot = 0.7;
        bone(root, &["body"]).x_rot = 0.3;
        bone(root, &["right_leg"]).x_rot = 0.15;
        bone(root, &["left_leg"]).x_rot = 0.15;
        return;
    }
    if s.vulture_state == 2.0 {
        bone(root, &["body"]).x_rot = 0.15;
        bone(root, &["body", "neck"]).x_rot = 0.35 + sin(s.animation_ticks * 0.8) * 0.25;
        bone(root, &["body", "neck", "head"]).x_rot = 0.2 + sin(s.animation_ticks * 0.8) * 0.3;
        bone(root, &["body", "right_wing"]).z_rot = 0.82 + sin(s.animation_ticks * 0.4) * 0.05;
        bone(root, &["body", "left_wing"]).z_rot = -0.82 - sin(s.animation_ticks * 0.4) * 0.05;
        bone(root, &["body", "right_wing"]).x_rot = 0.2;
        bone(root, &["body", "left_wing"]).x_rot = 0.2;
        bone(root, &["right_leg"]).x_rot = 0.0;
        bone(root, &["left_leg"]).x_rot = 0.0;
        return;
    }
    if s.vulture_state == 7.0 {
        bone(root, &["body"]).x_rot = 0.05;
        bone(root, &["body", "neck"]).x_rot = 0.1 + sin(s.animation_ticks * 0.15) * 0.08;
        bone(root, &["body", "neck", "head"]).x_rot = -0.1 + cos(s.animation_ticks * 0.15) * 0.1;
        bone(root, &["body", "right_wing"]).z_rot = 0.82;
        bone(root, &["body", "left_wing"]).z_rot = -0.82;
        bone(root, &["body", "right_wing"]).x_rot = 0.15;
        bone(root, &["body", "left_wing"]).x_rot = 0.15;
        bone(root, &["right_leg"]).x_rot = 0.0;
        bone(root, &["left_leg"]).x_rot = 0.0;
        return;
    }
    if s.vulture_state == 1.0 || s.vulture_state == 4.0 || s.vulture_state == 6.0 {
        bone(root, &["body"]).x_rot = 0.65;
        bone(root, &["body", "neck"]).x_rot = -0.3;
        bone(root, &["body", "right_wing"]).z_rot = 0.35;
        bone(root, &["body", "left_wing"]).z_rot = -0.35;
        bone(root, &["body", "right_wing"]).x_rot = 0.55;
        bone(root, &["body", "left_wing"]).x_rot = 0.55;
        bone(root, &["right_leg"]).x_rot = if s.vulture_state == 4.0 { 0.75 } else { 0.55 };
        bone(root, &["left_leg"]).x_rot = if s.vulture_state == 4.0 { 0.75 } else { 0.55 };
        return;
    }
    if s.vulture_state == 3.0 {
        let panic_flap = sin(s.animation_ticks * 0.85) * 0.65;
        bone(root, &["body"]).x_rot = -0.1;
        bone(root, &["body", "right_wing"]).z_rot = panic_flap;
        bone(root, &["body", "left_wing"]).z_rot = -panic_flap;
        bone(root, &["body", "right_wing"]).x_rot = cos(s.animation_ticks * 0.85) * 0.18;
        bone(root, &["body", "left_wing"]).x_rot = cos(s.animation_ticks * 0.85) * 0.18;
        bone(root, &["body", "tail"]).x_rot = -0.2;
        bone(root, &["right_leg"]).x_rot = 0.4;
        bone(root, &["left_leg"]).x_rot = 0.4;
        return;
    }
    let flap = sin(s.animation_ticks * 0.38) * 0.38;
    bone(root, &["body"]).x_rot = 0.0;
    bone(root, &["body", "neck"]).x_rot = 0.0;
    bone(root, &["body", "right_wing"]).z_rot = flap;
    bone(root, &["body", "left_wing"]).z_rot = -flap;
    bone(root, &["body", "right_wing"]).x_rot = cos(s.animation_ticks * 0.38) * 0.08;
    bone(root, &["body", "left_wing"]).x_rot = cos(s.animation_ticks * 0.38) * 0.08;
    bone(root, &["body", "tail"]).x_rot = -0.1 + cos(s.animation_ticks * 0.2) * 0.08;
    bone(root, &["right_leg"]).x_rot = 0.35;
    bone(root, &["left_leg"]).x_rot = 0.35;
}

fn layer_scout_drone() -> LayerDefinition {
    let mut mesh = MeshDefinition::new();
    let root = mesh.root();
    let part_body = mesh.add_or_replace_child(root, "body", CubeListBuilder::create().tex_offs(16, 16).add_box([-4.0, 0.0, -2.0], [8.0, 12.0, 4.0]), PartPose::offset(0.0, 0.0, 0.0));
    mesh.add_or_replace_child(part_body, "head", CubeListBuilder::create().tex_offs(0, 0).add_box([-4.0, -8.0, -4.0], [8.0, 8.0, 8.0]).tex_offs(32, 0).add_box([-1.0, -12.0, -1.0], [2.0, 4.0, 2.0]), PartPose::offset(0.0, 0.0, 0.0));
    mesh.add_or_replace_child(part_body, "right_arm", CubeListBuilder::create().tex_offs(40, 16).add_box([-1.0, -2.0, -1.0], [2.0, 12.0, 2.0]).tex_offs(0, 32).add_box([-1.5, 6.0, -2.0], [3.0, 8.0, 3.0]).tex_offs(24, 32).add_box([-0.5, 14.0, -1.0], [1.0, 4.0, 1.0]).tex_offs(30, 32).add_box([-0.5, 8.0, -3.0], [1.0, 3.0, 2.0]), PartPose::offset(-5.0, 2.0, 0.0));
    mesh.add_or_replace_child(part_body, "left_arm", CubeListBuilder::create().tex_offs(40, 16).mirror().add_box([-1.0, -2.0, -1.0], [2.0, 12.0, 2.0]), PartPose::offset(5.0, 2.0, 0.0));
    mesh.add_or_replace_child(root, "right_leg", CubeListBuilder::create().tex_offs(0, 16).add_box([-1.0, 0.0, -1.0], [2.0, 12.0, 2.0]), PartPose::offset(-2.0, 12.0, 0.0));
    mesh.add_or_replace_child(root, "left_leg", CubeListBuilder::create().tex_offs(0, 16).mirror().add_box([-1.0, 0.0, -1.0], [2.0, 12.0, 2.0]), PartPose::offset(2.0, 12.0, 0.0));
    LayerDefinition::create(mesh, 64, 64)
}

fn anim_scout_drone(root: &mut ModelPart, s: &State) {
    if s.is_deactivated {
        bone(root, &["body", "head"]).x_rot = 0.5;
        bone(root, &["body", "head"]).y_rot = 0.3;
        bone(root, &["body", "head"]).z_rot = 0.4;
        bone(root, &["body", "right_arm"]).x_rot = 0.2;
        bone(root, &["body", "right_arm"]).y_rot = 0.0;
        bone(root, &["body", "right_arm"]).z_rot = -0.1;
        bone(root, &["body", "left_arm"]).x_rot = 0.1;
        bone(root, &["body", "left_arm"]).y_rot = 0.0;
        bone(root, &["body", "left_arm"]).z_rot = 0.15;
        bone(root, &["right_leg"]).x_rot = 0.0;
        bone(root, &["left_leg"]).x_rot = 0.0;
        return;
    }
    if s.is_recharging {
        let jitter = sin(s.animation_ticks * 0.8) * 0.04;
        bone(root, &["body", "head"]).x_rot = 0.55 + jitter;
        bone(root, &["body", "head"]).y_rot = 0.0;
        bone(root, &["body", "head"]).z_rot = 0.0;
        bone(root, &["body", "right_arm"]).x_rot = 0.65 + jitter;
        bone(root, &["body", "right_arm"]).y_rot = -0.15;
        bone(root, &["body", "right_arm"]).z_rot = 0.1;
        bone(root, &["body", "left_arm"]).x_rot = 0.45 - jitter;
        bone(root, &["body", "left_arm"]).y_rot = 0.15;
        bone(root, &["body", "left_arm"]).z_rot = -0.1;
        bone(root, &["right_leg"]).x_rot = 0.0;
        bone(root, &["left_leg"]).x_rot = 0.0;
        return;
    }
    bone(root, &["body", "head"]).z_rot = 0.0;
    bone(root, &["body", "right_arm"]).z_rot = 0.0;
    bone(root, &["body", "left_arm"]).z_rot = 0.0;
    let walk_pos = s.walk_animation_pos;
    let walk_speed = s.walk_animation_speed;
    bone(root, &["body", "head"]).x_rot = s.x_rot * (PI / 180.0);
    bone(root, &["body", "head"]).y_rot = s.y_rot * (PI / 180.0);
    bone(root, &["right_leg"]).x_rot = cos(walk_pos * 0.6662) * 1.4 * walk_speed;
    bone(root, &["left_leg"]).x_rot = cos(walk_pos * 0.6662 + PI) * 1.4 * walk_speed;
    bone(root, &["body", "right_arm"]).x_rot = -(PI / 2.0) + (bone(root, &["body", "head"]).x_rot * 0.5);
    bone(root, &["body", "right_arm"]).y_rot = bone(root, &["body", "head"]).y_rot * 0.5;
    bone(root, &["body", "left_arm"]).x_rot = cos(walk_pos * 0.6662) * 0.6 * walk_speed;
    bone(root, &["body", "left_arm"]).y_rot = 0.0;
}

fn layer_scrap_sentinel() -> LayerDefinition {
    let mut mesh = MeshDefinition::new();
    let root = mesh.root();
    let part_body = mesh.add_or_replace_child(root, "body", CubeListBuilder::create().tex_offs(0, 0).add_box([-5.0, -12.0, -4.0], [10.0, 12.0, 8.0]).tex_offs(0, 20).add_box([-4.0, -11.0, -5.0], [8.0, 7.0, 1.0]).tex_offs(20, 20).add_box([-2.0, -9.0, -5.5], [4.0, 3.0, 1.0]).tex_offs(36, 0).add_box([-3.5, -10.0, 4.0], [7.0, 8.0, 3.0]).tex_offs(56, 0).add_box([5.0, -14.0, -1.0], [1.0, 4.0, 2.0]).tex_offs(56, 0).add_box([-6.0, -14.0, -1.0], [1.0, 4.0, 2.0]), PartPose::offset(0.0, 12.0, 0.0));
    mesh.add_or_replace_child(part_body, "crest", CubeListBuilder::create().tex_offs(0, 28).add_box([-4.5, -2.0, -3.0], [9.0, 4.0, 5.0]), PartPose::offset(0.0, -12.0, -2.0));
    mesh.add_or_replace_child(part_body, "left_arm", CubeListBuilder::create().tex_offs(32, 20).add_box([0.0, -1.0, -2.0], [3.0, 6.0, 4.0]).tex_offs(48, 20).add_box([0.0, 5.0, -2.0], [3.0, 6.0, 4.0]).tex_offs(0, 38).add_box([0.5, 11.0, -1.5], [2.0, 3.0, 3.0]), PartPose::offset(5.5, -9.0, 0.0));
    mesh.add_or_replace_child(part_body, "right_arm", CubeListBuilder::create().tex_offs(12, 38).add_box([-3.0, -1.0, -2.0], [3.0, 6.0, 4.0]).tex_offs(28, 38).add_box([-3.5, 5.0, -2.5], [4.0, 8.0, 5.0]), PartPose::offset(-5.5, -9.0, 0.0));
    mesh.add_or_replace_child(root, "left_leg", CubeListBuilder::create().tex_offs(48, 32).add_box([-1.5, 0.0, -1.5], [3.0, 6.0, 3.0]).tex_offs(0, 48).add_box([-2.0, 6.0, -3.0], [4.0, 6.0, 5.0]), PartPose::offset(2.5, 12.0, 0.0));
    mesh.add_or_replace_child(root, "right_leg", CubeListBuilder::create().tex_offs(48, 42).add_box([-1.5, 0.0, -1.5], [3.0, 6.0, 3.0]).tex_offs(20, 48).add_box([-2.0, 6.0, -3.0], [4.0, 6.0, 5.0]), PartPose::offset(-2.5, 12.0, 0.0));
    LayerDefinition::create(mesh, 64, 64)
}

fn anim_scrap_sentinel(root: &mut ModelPart, s: &State) {
    if s.is_deactivated {
        bone(root, &["body"]).y = 17.0;
        bone(root, &["body"]).y_rot = -0.2;
        bone(root, &["body"]).x_rot = 0.3;
        bone(root, &["body", "crest"]).x_rot = 0.9;
        bone(root, &["body", "left_arm"]).x_rot = 0.4;
        bone(root, &["body", "left_arm"]).y_rot = 0.2;
        bone(root, &["body", "left_arm"]).z_rot = 0.3;
        bone(root, &["body", "right_arm"]).x_rot = 0.1;
        bone(root, &["body", "right_arm"]).y_rot = -0.3;
        bone(root, &["body", "right_arm"]).z_rot = -0.6;
        bone(root, &["left_leg"]).y = 16.0;
        bone(root, &["left_leg"]).x_rot = -1.2;
        bone(root, &["left_leg"]).y_rot = 0.2;
        bone(root, &["right_leg"]).y = 16.0;
        bone(root, &["right_leg"]).x_rot = -0.8;
        bone(root, &["right_leg"]).y_rot = -0.3;
        return;
    }
    bone(root, &["body"]).x_rot = 0.0;
    if s.is_dormant {
        bone(root, &["body"]).y = 16.0;
        bone(root, &["body"]).y_rot = 0.0;
        bone(root, &["body", "crest"]).x_rot = 0.85;
        bone(root, &["body", "left_arm"]).x_rot = 0.75;
        bone(root, &["body", "left_arm"]).y_rot = 0.0;
        bone(root, &["body", "left_arm"]).z_rot = 0.5;
        bone(root, &["body", "right_arm"]).x_rot = 0.75;
        bone(root, &["body", "right_arm"]).y_rot = 0.0;
        bone(root, &["body", "right_arm"]).z_rot = -0.5;
        bone(root, &["left_leg"]).y = 17.0;
        bone(root, &["left_leg"]).x_rot = -1.35;
        bone(root, &["left_leg"]).y_rot = 0.0;
        bone(root, &["right_leg"]).y = 17.0;
        bone(root, &["right_leg"]).x_rot = -1.35;
        bone(root, &["right_leg"]).y_rot = 0.0;
        return;
    }
    let walk_pos = s.walk_animation_pos;
    let walk_speed = s.walk_animation_speed;
    bone(root, &["body"]).y = 12.0;
    bone(root, &["body"]).y_rot = s.y_rot * (PI / 180.0) * 0.25;
    bone(root, &["body", "crest"]).x_rot = -0.2 + (s.x_rot * (PI / 180.0) * 0.4);
    bone(root, &["left_leg"]).y = 12.0;
    bone(root, &["right_leg"]).y = 12.0;
    bone(root, &["left_leg"]).x_rot = cos(walk_pos * 0.6662) * 1.3 * walk_speed;
    bone(root, &["right_leg"]).x_rot = cos(walk_pos * 0.6662 + PI) * 1.3 * walk_speed;
    bone(root, &["left_leg"]).y_rot = 0.0;
    bone(root, &["right_leg"]).y_rot = 0.0;
    bone(root, &["body", "left_arm"]).z_rot = 0.0;
    bone(root, &["body", "right_arm"]).z_rot = 0.0;
    bone(root, &["body", "left_arm"]).y_rot = 0.0;
    bone(root, &["body", "right_arm"]).y_rot = 0.0;
    bone(root, &["body", "left_arm"]).x_rot = cos(walk_pos * 0.6662 + PI) * 0.8 * walk_speed;
    bone(root, &["body", "right_arm"]).x_rot = cos(walk_pos * 0.6662) * 0.8 * walk_speed;
    if s.attack_anim > 0.0 {
        let jitter = sin(s.animation_ticks * 4.0) * 0.12;
        bone(root, &["body", "left_arm"]).x_rot = -1.35 + jitter;
        bone(root, &["body", "left_arm"]).z_rot = 0.35;
        bone(root, &["body", "right_arm"]).x_rot = -1.35 - jitter;
        bone(root, &["body", "right_arm"]).z_rot = -0.35;
    }
}

fn layer_seismic_scorpion() -> LayerDefinition {
    let mut mesh = MeshDefinition::new();
    let root = mesh.root();
    let part_prosoma = mesh.add_or_replace_child(root, "prosoma", CubeListBuilder::create().tex_offs(0, 0).add_box([-4.0, -3.0, -5.0], [8.0, 4.0, 10.0]).tex_offs(0, 14).add_box([-2.5, -2.5, -5.3], [5.0, 2.0, 1.0]), PartPose::offset(0.0, 19.0, -3.0));
    mesh.add_or_replace_child(part_prosoma, "left_arm", CubeListBuilder::create().tex_offs(0, 31).add_box([0.0, -1.0, -6.0], [2.0, 2.0, 6.0]).tex_offs(16, 31).add_box([-0.5, -1.0, -10.5], [3.0, 2.0, 5.0]), PartPose::offset(4.0, 0.0, -4.0));
    mesh.add_or_replace_child(part_prosoma, "right_arm", CubeListBuilder::create().tex_offs(0, 39).add_box([-2.0, -1.0, -6.0], [2.0, 2.0, 6.0]).tex_offs(16, 39).add_box([-2.5, -1.0, -10.5], [3.0, 2.0, 5.0]), PartPose::offset(-4.0, 0.0, -4.0));
    mesh.add_or_replace_child(part_prosoma, "leg1_left", CubeListBuilder::create().tex_offs(0, 48).add_box([0.0, -1.0, -1.0], [6.0, 2.0, 2.0]).tex_offs(16, 48).add_box([5.0, 1.0, -1.0], [2.0, 5.0, 2.0]), PartPose::offset(4.0, 1.0, -3.0));
    mesh.add_or_replace_child(part_prosoma, "leg2_left", CubeListBuilder::create().tex_offs(0, 48).add_box([0.0, -1.0, -1.0], [6.0, 2.0, 2.0]).tex_offs(16, 48).add_box([5.0, 1.0, -1.0], [2.0, 5.0, 2.0]), PartPose::offset(4.0, 1.0, -1.0));
    mesh.add_or_replace_child(part_prosoma, "leg3_left", CubeListBuilder::create().tex_offs(0, 48).add_box([0.0, -1.0, -1.0], [6.0, 2.0, 2.0]).tex_offs(16, 48).add_box([5.0, 1.0, -1.0], [2.0, 5.0, 2.0]), PartPose::offset(4.0, 1.0, 1.0));
    mesh.add_or_replace_child(part_prosoma, "leg4_left", CubeListBuilder::create().tex_offs(0, 48).add_box([0.0, -1.0, -1.0], [6.0, 2.0, 2.0]).tex_offs(16, 48).add_box([5.0, 1.0, -1.0], [2.0, 5.0, 2.0]), PartPose::offset(4.0, 1.0, 3.0));
    mesh.add_or_replace_child(part_prosoma, "leg1_right", CubeListBuilder::create().tex_offs(0, 53).add_box([-6.0, -1.0, -1.0], [6.0, 2.0, 2.0]).tex_offs(16, 53).add_box([-7.0, 1.0, -1.0], [2.0, 5.0, 2.0]), PartPose::offset(-4.0, 1.0, -3.0));
    mesh.add_or_replace_child(part_prosoma, "leg2_right", CubeListBuilder::create().tex_offs(0, 53).add_box([-6.0, -1.0, -1.0], [6.0, 2.0, 2.0]).tex_offs(16, 53).add_box([-7.0, 1.0, -1.0], [2.0, 5.0, 2.0]), PartPose::offset(-4.0, 1.0, -1.0));
    mesh.add_or_replace_child(part_prosoma, "leg3_right", CubeListBuilder::create().tex_offs(0, 53).add_box([-6.0, -1.0, -1.0], [6.0, 2.0, 2.0]).tex_offs(16, 53).add_box([-7.0, 1.0, -1.0], [2.0, 5.0, 2.0]), PartPose::offset(-4.0, 1.0, 1.0));
    mesh.add_or_replace_child(part_prosoma, "leg4_right", CubeListBuilder::create().tex_offs(0, 53).add_box([-6.0, -1.0, -1.0], [6.0, 2.0, 2.0]).tex_offs(16, 53).add_box([-7.0, 1.0, -1.0], [2.0, 5.0, 2.0]), PartPose::offset(-4.0, 1.0, 3.0));
    let part_mesosoma = mesh.add_or_replace_child(root, "mesosoma", CubeListBuilder::create().tex_offs(0, 18).add_box([-3.5, -2.5, 0.0], [7.0, 4.0, 8.0]), PartPose::offset(0.0, 19.0, 2.0));
    let part_tail1 = mesh.add_or_replace_child(part_mesosoma, "tail1", CubeListBuilder::create().tex_offs(24, 18).add_box([-2.0, -2.0, 0.0], [4.0, 3.0, 5.0]), PartPose::offset_and_rotation(0.0, -1.0, 7.0, -0.4, 0.0, 0.0));
    let part_tail2 = mesh.add_or_replace_child(part_tail1, "tail2", CubeListBuilder::create().tex_offs(30, 26).add_box([-1.5, -4.5, -0.5], [3.0, 5.0, 3.0]), PartPose::offset_and_rotation(0.0, -1.0, 4.5, -0.6, 0.0, 0.0));
    let part_tail3 = mesh.add_or_replace_child(part_tail2, "tail3", CubeListBuilder::create().tex_offs(42, 26).add_box([-1.2, -4.0, -1.0], [2.4, 4.0, 2.6]), PartPose::offset_and_rotation(0.0, -4.2, 1.0, -0.8, 0.0, 0.0));
    let part_tail4 = mesh.add_or_replace_child(part_tail3, "tail4", CubeListBuilder::create().tex_offs(30, 34).add_box([-1.0, -1.0, -4.0], [2.0, 2.6, 4.0]), PartPose::offset_and_rotation(0.0, -3.8, 0.0, -0.8, 0.0, 0.0));
    mesh.add_or_replace_child(part_tail4, "stinger", CubeListBuilder::create().tex_offs(42, 34).add_box([-1.4, -0.5, -2.5], [2.8, 2.5, 3.0]).tex_offs(54, 34).add_box([-0.5, 1.8, -2.0], [1.0, 2.0, 1.0]), PartPose::offset_and_rotation(0.0, 0.5, -3.8, -0.2, 0.0, 0.0));
    LayerDefinition::create(mesh, 64, 64)
}

fn anim_seismic_scorpion(root: &mut ModelPart, s: &State) {
    root.reset_pose();
    bone(root, &["prosoma"]).reset_pose();
    bone(root, &["mesosoma"]).reset_pose();
    bone(root, &["mesosoma", "tail1"]).reset_pose();
    bone(root, &["mesosoma", "tail1", "tail2"]).reset_pose();
    bone(root, &["mesosoma", "tail1", "tail2", "tail3"]).reset_pose();
    bone(root, &["mesosoma", "tail1", "tail2", "tail3", "tail4"]).reset_pose();
    bone(root, &["mesosoma", "tail1", "tail2", "tail3", "tail4", "stinger"]).reset_pose();
    bone(root, &["prosoma", "left_arm"]).reset_pose();
    bone(root, &["prosoma", "right_arm"]).reset_pose();
    bone(root, &["prosoma", "leg1_left"]).reset_pose();
    bone(root, &["prosoma", "leg2_left"]).reset_pose();
    bone(root, &["prosoma", "leg3_left"]).reset_pose();
    bone(root, &["prosoma", "leg4_left"]).reset_pose();
    bone(root, &["prosoma", "leg1_right"]).reset_pose();
    bone(root, &["prosoma", "leg2_right"]).reset_pose();
    bone(root, &["prosoma", "leg3_right"]).reset_pose();
    bone(root, &["prosoma", "leg4_right"]).reset_pose();
    if s.is_deactivated {
        bone(root, &["mesosoma", "tail1"]).x_rot = 0.5;
        bone(root, &["mesosoma", "tail1", "tail2"]).x_rot = 0.4;
        bone(root, &["mesosoma", "tail1", "tail2", "tail3"]).x_rot = 0.3;
        bone(root, &["mesosoma", "tail1", "tail2", "tail3", "tail4"]).x_rot = 0.2;
        bone(root, &["prosoma", "left_arm"]).y_rot = 0.4;
        bone(root, &["prosoma", "right_arm"]).y_rot = -0.4;
        bone(root, &["prosoma", "left_arm"]).x_rot = 0.3;
        bone(root, &["prosoma", "right_arm"]).x_rot = 0.3;
        return;
    }
    let walk_pos = s.walk_animation_pos;
    let walk_speed = s.walk_animation_speed;
    let leg_swing1 = cos(walk_pos * 0.8) * 0.6 * walk_speed;
    let leg_swing2 = cos(walk_pos * 0.8 + PI) * 0.6 * walk_speed;
    bone(root, &["prosoma", "leg1_left"]).y_rot += leg_swing1;
    bone(root, &["prosoma", "leg3_left"]).y_rot += leg_swing1;
    bone(root, &["prosoma", "leg2_right"]).y_rot += leg_swing1;
    bone(root, &["prosoma", "leg4_right"]).y_rot += leg_swing1;
    bone(root, &["prosoma", "leg2_left"]).y_rot += leg_swing2;
    bone(root, &["prosoma", "leg4_left"]).y_rot += leg_swing2;
    bone(root, &["prosoma", "leg1_right"]).y_rot += leg_swing2;
    bone(root, &["prosoma", "leg3_right"]).y_rot += leg_swing2;
    let idle = sin(s.animation_ticks * 0.08) * 0.06;
    bone(root, &["mesosoma", "tail1", "tail2"]).x_rot += idle;
    bone(root, &["mesosoma", "tail1", "tail2", "tail3"]).x_rot += idle * 0.8;
    bone(root, &["prosoma", "left_arm"]).y_rot += cos(s.animation_ticks * 0.06) * 0.04;
    bone(root, &["prosoma", "right_arm"]).y_rot -= cos(s.animation_ticks * 0.06) * 0.04;
    if s.sting_progress > 0.0 {
        let sting = sin(s.sting_progress * PI);
        bone(root, &["mesosoma", "tail1"]).x_rot -= sting * 0.5;
        bone(root, &["mesosoma", "tail1", "tail2"]).x_rot -= sting * 0.8;
        bone(root, &["mesosoma", "tail1", "tail2", "tail3"]).x_rot -= sting * 0.9;
        bone(root, &["mesosoma", "tail1", "tail2", "tail3", "tail4"]).x_rot -= sting * 0.7;
        bone(root, &["prosoma", "left_arm"]).y_rot -= sting * 0.3;
        bone(root, &["prosoma", "right_arm"]).y_rot += sting * 0.3;
    }
}

fn layer_warden_android() -> LayerDefinition {
    let mut mesh = MeshDefinition::new();
    let root = mesh.root();
    let part_body = mesh.add_or_replace_child(root, "body", CubeListBuilder::create().tex_offs(0, 0).add_box([-9.0, -14.0, -5.0], [18.0, 14.0, 10.0]), PartPose::offset(0.0, 8.0, 0.0));
    mesh.add_or_replace_child(part_body, "chest_core", CubeListBuilder::create().tex_offs(0, 24).add_box([-4.0, -11.0, -6.0], [8.0, 8.0, 2.0]), PartPose::offset(0.0, 0.0, 0.0));
    let part_head = mesh.add_or_replace_child(part_body, "head", CubeListBuilder::create().tex_offs(0, 34).add_box([-8.0, -16.0, -5.0], [16.0, 16.0, 10.0]), PartPose::offset(0.0, -14.0, 0.0));
    mesh.add_or_replace_child(part_head, "left_antenna", CubeListBuilder::create().tex_offs(56, 0).add_box([8.0, -24.0, -0.5], [8.0, 10.0, 1.0]), PartPose::offset(0.0, 0.0, 0.0));
    mesh.add_or_replace_child(part_head, "right_antenna", CubeListBuilder::create().tex_offs(56, 10).add_box([-16.0, -24.0, -0.5], [8.0, 10.0, 1.0]), PartPose::offset(0.0, 0.0, 0.0));
    mesh.add_or_replace_child(part_body, "left_arm", CubeListBuilder::create().tex_offs(64, 0).add_box([-2.0, 0.0, -4.0], [8.0, 24.0, 8.0]), PartPose::offset(11.0, -13.0, 0.0));
    mesh.add_or_replace_child(part_body, "right_arm", CubeListBuilder::create().tex_offs(64, 32).add_box([-6.0, 0.0, -4.0], [8.0, 24.0, 8.0]), PartPose::offset(-11.0, -13.0, 0.0));
    mesh.add_or_replace_child(root, "left_leg", CubeListBuilder::create().tex_offs(0, 60).add_box([-3.0, 0.0, -3.0], [6.0, 16.0, 6.0]), PartPose::offset(5.5, 8.0, 0.0));
    mesh.add_or_replace_child(root, "right_leg", CubeListBuilder::create().tex_offs(24, 60).add_box([-3.0, 0.0, -3.0], [6.0, 16.0, 6.0]), PartPose::offset(-5.5, 8.0, 0.0));
    LayerDefinition::create(mesh, 128, 128)
}

fn anim_warden_android(root: &mut ModelPart, s: &State) {
    if s.is_deactivated {
        bone(root, &["body", "head"]).x_rot = 0.5;
        bone(root, &["body", "head"]).y_rot = 0.0;
        bone(root, &["body", "left_arm"]).x_rot = 0.2;
        bone(root, &["body", "right_arm"]).x_rot = 0.2;
        bone(root, &["left_leg"]).x_rot = 0.0;
        bone(root, &["right_leg"]).x_rot = 0.0;
        bone(root, &["body", "head", "left_antenna"]).z_rot = 0.0;
        bone(root, &["body", "head", "right_antenna"]).z_rot = 0.0;
        return;
    }
    bone(root, &["body", "head"]).x_rot = s.x_rot * (PI / 180.0);
    bone(root, &["body", "head"]).y_rot = s.y_rot * (PI / 180.0);
    bone(root, &["left_leg"]).x_rot = cos(s.walk_animation_pos * 0.6662) * 1.4 * s.walk_animation_speed;
    bone(root, &["right_leg"]).x_rot = cos(s.walk_animation_pos * 0.6662 + PI) * 1.4 * s.walk_animation_speed;
    bone(root, &["body", "left_arm"]).x_rot = cos(s.walk_animation_pos * 0.6662 + PI) * 1.0 * s.walk_animation_speed;
    bone(root, &["body", "right_arm"]).x_rot = cos(s.walk_animation_pos * 0.6662) * 1.0 * s.walk_animation_speed;
    let twitch = sin(s.animation_ticks * 0.12) * 0.15;
    bone(root, &["body", "head", "left_antenna"]).z_rot = twitch;
    bone(root, &["body", "head", "right_antenna"]).z_rot = -twitch;
    if s.attack_anim > 0.0 {
        bone(root, &["body", "left_arm"]).x_rot = -1.6;
        bone(root, &["body", "right_arm"]).x_rot = -1.6;
    }
}

fn layer_waterwing() -> LayerDefinition {
    let mut mesh = MeshDefinition::new();
    let root = mesh.root();
    let part_body = mesh.add_or_replace_child(root, "body", CubeListBuilder::create().tex_offs(0, 32).add_box([-4.5, -4.0, -8.0], [9.0, 8.0, 16.0]).tex_offs(0, 58).add_box([-3.5, 4.0, -5.0], [7.0, 2.0, 10.0]).tex_offs(36, 58).add_box([2.0, -1.0, 7.5], [2.0, 3.0, 3.0]).tex_offs(36, 58).add_box([-4.0, -1.0, 7.5], [2.0, 3.0, 3.0]), PartPose::offset(0.0, 12.0, 0.0));
    mesh.add_or_replace_child(part_body, "throat_reservoir", CubeListBuilder::create().tex_offs(28, 18).add_box([-2.5, 2.0, -12.0], [5.0, 5.0, 8.0]), PartPose::offset(0.0, 0.0, 0.0));
    let part_head = mesh.add_or_replace_child(part_body, "head", CubeListBuilder::create().tex_offs(0, 0).add_box([-2.5, -3.0, -6.0], [5.0, 5.0, 6.0]).tex_offs(24, 0).add_box([-1.0, -6.0, -4.0], [2.0, 3.0, 5.0]).tex_offs(0, 13).add_box([-2.0, -2.0, -6.15], [4.0, 2.0, 1.0]), PartPose::offset(0.0, -2.0, -8.0));
    mesh.add_or_replace_child(part_head, "beak", CubeListBuilder::create().tex_offs(0, 18).add_box([-1.5, -0.5, -16.0], [3.0, 3.0, 10.0]), PartPose::offset(0.0, 0.0, 0.0));
    mesh.add_or_replace_child(part_body, "tail", CubeListBuilder::create().tex_offs(0, 72).add_box([-3.0, -0.5, 0.0], [6.0, 1.0, 11.0]), PartPose::offset(0.0, -1.0, 8.0));
    mesh.add_or_replace_child(part_body, "right_wing", CubeListBuilder::create().tex_offs(56, 0).add_box([-10.0, -0.5, -5.0], [10.0, 1.0, 10.0]).tex_offs(56, 13).add_box([-22.0, -0.5, -4.0], [12.0, 1.0, 8.0]), PartPose::offset(-4.5, 0.0, -3.0));
    mesh.add_or_replace_child(part_body, "left_wing", CubeListBuilder::create().tex_offs(56, 24).add_box([0.0, -0.5, -5.0], [10.0, 1.0, 10.0]).tex_offs(56, 37).add_box([10.0, -0.5, -4.0], [12.0, 1.0, 8.0]), PartPose::offset(4.5, 0.0, -3.0));
    mesh.add_or_replace_child(root, "right_leg", CubeListBuilder::create().tex_offs(0, 86).add_box([-1.0, 0.0, -1.0], [2.0, 7.0, 2.0]).tex_offs(10, 86).add_box([-2.0, 6.5, -4.0], [4.0, 1.0, 6.0]), PartPose::offset(-3.5, 15.0, 3.0));
    mesh.add_or_replace_child(root, "left_leg", CubeListBuilder::create().tex_offs(0, 86).add_box([-1.0, 0.0, -1.0], [2.0, 7.0, 2.0]).tex_offs(10, 86).add_box([-2.0, 6.5, -4.0], [4.0, 1.0, 6.0]), PartPose::offset(3.5, 15.0, 3.0));
    LayerDefinition::create(mesh, 128, 128)
}

fn anim_waterwing(root: &mut ModelPart, s: &State) {
    bone(root, &["body", "head"]).y_rot = s.y_rot * (PI / 180.0);
    bone(root, &["body", "head"]).x_rot = s.x_rot * (PI / 180.0);
    bone(root, &["body"]).x_rot = 0.0;
    bone(root, &["body"]).y_rot = 0.0;
    bone(root, &["body", "tail"]).y_rot = 0.0;
    if s.is_deactivated {
        bone(root, &["body", "right_wing"]).z_rot = 0.95;
        bone(root, &["body", "left_wing"]).z_rot = -0.95;
        bone(root, &["body", "right_wing"]).x_rot = 0.2;
        bone(root, &["body", "left_wing"]).x_rot = 0.2;
        bone(root, &["body", "head"]).x_rot = 0.65;
        bone(root, &["body"]).x_rot = 0.15;
        bone(root, &["right_leg"]).x_rot = 0.2;
        bone(root, &["left_leg"]).x_rot = 0.2;
        bone(root, &["body", "throat_reservoir"]).x_rot = 0.0;
        bone(root, &["body", "head", "beak"]).x_rot = 0.0;
        return;
    }
    if s.is_diving {
        bone(root, &["body"]).x_rot = 0.55;
        bone(root, &["body", "right_wing"]).z_rot = 1.25;
        bone(root, &["body", "left_wing"]).z_rot = -1.25;
        bone(root, &["body", "right_wing"]).x_rot = 0.1;
        bone(root, &["body", "left_wing"]).x_rot = 0.1;
        bone(root, &["right_leg"]).x_rot = 1.35;
        bone(root, &["left_leg"]).x_rot = 1.35;
        bone(root, &["body", "tail"]).y_rot = sin(s.animation_ticks * 0.4) * 0.25;
        bone(root, &["body", "throat_reservoir"]).x_rot = -0.1;
        bone(root, &["body", "head", "beak"]).x_rot = -0.05;
        return;
    }
    if s.is_sitting {
        bone(root, &["body"]).x_rot = 0.1;
        bone(root, &["body", "right_wing"]).z_rot = 0.4;
        bone(root, &["body", "left_wing"]).z_rot = -0.4;
        bone(root, &["body", "right_wing"]).x_rot = 0.2;
        bone(root, &["body", "left_wing"]).x_rot = 0.2;
        bone(root, &["right_leg"]).x_rot = -1.2;
        bone(root, &["left_leg"]).x_rot = -1.2;
        bone(root, &["body", "tail"]).x_rot = -0.3;
        bone(root, &["body", "throat_reservoir"]).x_rot = 0.0;
        bone(root, &["body", "head", "beak"]).x_rot = 0.0;
        return;
    }
    let flap = sin(s.animation_ticks * 0.4) * 0.42;
    bone(root, &["body", "right_wing"]).z_rot = flap;
    bone(root, &["body", "left_wing"]).z_rot = -flap;
    bone(root, &["body", "right_wing"]).x_rot = cos(s.animation_ticks * 0.4) * 0.08;
    bone(root, &["body", "left_wing"]).x_rot = cos(s.animation_ticks * 0.4) * 0.08;
    bone(root, &["body", "tail"]).x_rot = -0.1 + cos(s.animation_ticks * 0.2) * 0.06;
    bone(root, &["right_leg"]).x_rot = 0.4;
    bone(root, &["left_leg"]).x_rot = 0.4;
    bone(root, &["body", "throat_reservoir"]).x_rot = 0.0;
    bone(root, &["body", "head", "beak"]).x_rot = 0.0;
}
