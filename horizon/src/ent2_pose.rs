use mod_api::ModelPart;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct State {
    pub walk_animation_pos: f32,
    pub walk_animation_speed: f32,
    pub x_rot: f32,
    pub y_rot: f32,
    pub animation_ticks: f32,
    pub age_in_ticks: f32,
    pub attack_anim: f32,
    pub attack_anim_ticks: f32,
    pub heat: f32,
    pub twitch_ticks: f32,
    pub vulture_state: f32,
    pub sting_progress: f32,
    pub drill_rotation: f32,
    pub rearing_progress: f32,
    pub target_distance: f32,
    pub target_relative_yaw: f32,
    pub ground_slope_pitch: f32,
    pub ground_slope_roll: f32,
    pub ground_sink: f32,
    pub bite_progress: f32,
    pub breach_progress: f32,
    pub submerge_progress: f32,
    pub has_target: bool,
    pub breaching: bool,
    pub submerging: bool,
    pub burrowed: bool,
    pub is_alarm_active: bool,
    pub is_ascending: bool,
    pub is_burrowed: bool,
    pub is_canister_exploded: bool,
    pub is_charging: bool,
    pub is_charging_horns: bool,
    pub is_chest_sac_intact: bool,
    pub is_deactivated: bool,
    pub is_descending: bool,
    pub is_diving: bool,
    pub is_dormant: bool,
    pub is_first_person_pilot: bool,
    pub is_fleeing: bool,
    pub is_flying: bool,
    pub is_hibernating: bool,
    pub is_overcharging: bool,
    pub is_overdrive: bool,
    pub is_recharging: bool,
    pub is_ridden: bool,
    pub is_sitting: bool,
    pub is_slam_attacking: bool,
    pub is_steam_attacking: bool,
    pub is_tame: bool,
    pub is_vehicle: bool,
    pub is_working: bool,
    pub are_canisters_intact: bool,
    pub has_battery_pack: bool,
    pub has_cargo_panniers: bool,
    pub has_flight_module: bool,
    pub has_overdrive_module: bool,
    pub has_sonic_turret: bool,
    pub has_speed_overdrive: bool,
}

pub fn bone<'a>(root: &'a mut ModelPart, path: &[&str]) -> &'a mut ModelPart {
    path.iter().fold(root, |part, name| part.get_child_mut(name).expect("model part named by the animation"))
}

pub fn cos(value: f32) -> f32 {
    value.cos()
}

pub fn sin(value: f32) -> f32 {
    value.sin()
}

pub fn abs(value: f32) -> f32 {
    value.abs()
}

pub fn max(a: f32, b: f32) -> f32 {
    a.max(b)
}

pub fn clamp(value: f32, low: f32, high: f32) -> f32 {
    value.clamp(low, high)
}

pub fn lerp(share: f32, start: f32, end: f32) -> f32 {
    start + share * (end - start)
}

pub fn triangle_wave(value: f32, period: f32) -> f32 {
    ((value % period - period * 0.5).abs() - period * 0.25) / (period * 0.25)
}
