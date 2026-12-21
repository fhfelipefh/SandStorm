use crate::vec3::Vec3;

pub const MODE_OFF: i32 = 0;
pub const MODE_LOW: i32 = 1;
pub const MODE_MEDIUM: i32 = 2;
pub const MODE_HIGH: i32 = 3;

pub const DEFAULT_CONE_HALF_ANGLE_DEGREES: f64 = 25.0;
pub const DEFAULT_MAX_RANGE: f64 = 28.0;
pub const MIN_LIGHT_LEVEL: i32 = 0;
pub const MAX_LIGHT_LEVEL: i32 = 15;

pub fn get_max_range_for_mode(mode: i32) -> f64 {
    match mode {
        MODE_LOW => 22.0,
        MODE_MEDIUM => 35.0,
        MODE_HIGH => 50.0,
        _ => DEFAULT_MAX_RANGE,
    }
}

pub fn get_cone_angle_for_mode(mode: i32) -> f64 {
    match mode {
        MODE_LOW => 22.0,
        MODE_MEDIUM => 30.0,
        MODE_HIGH => 38.0,
        _ => DEFAULT_CONE_HALF_ANGLE_DEGREES,
    }
}

pub fn is_inside_focal_cone(
    eye_pos: Option<&Vec3>,
    look_vec: Option<&Vec3>,
    target_pos: Option<&Vec3>,
    half_angle_degrees: f64,
    max_range: f64,
) -> bool {
    let (Some(eye), Some(look), Some(target)) = (eye_pos, look_vec, target_pos) else {
        return false;
    };
    let to_target = target.subtract(*eye);
    let distance = to_target.length();
    if distance <= 0.001 || distance > max_range {
        return false;
    }
    let dir_to_target = to_target.scale(1.0 / distance);
    let dot = look.normalize().dot(dir_to_target);
    dot >= half_angle_degrees.to_radians().cos()
}

pub fn calculate_focal_intensity(
    eye_pos: Option<&Vec3>,
    look_vec: Option<&Vec3>,
    target_pos: Option<&Vec3>,
    half_angle_degrees: f64,
    max_range: f64,
) -> f32 {
    let (Some(eye), Some(look), Some(target)) = (eye_pos, look_vec, target_pos) else {
        return 0.0;
    };
    if !is_inside_focal_cone(Some(eye), Some(look), Some(target), half_angle_degrees, max_range) {
        return 0.0;
    }
    let distance = target.distance_to(*eye);
    let dist_factor = (1.0 - distance / max_range).clamp(0.0, 1.0);
    let dir_to_target = target.subtract(*eye).scale(1.0 / distance);
    let dot = look.normalize().dot(dir_to_target);
    let cos_half_angle = half_angle_degrees.to_radians().cos();
    let angle_factor = ((dot - cos_half_angle) / (1.0 - cos_half_angle)).clamp(0.0, 1.0);
    (dist_factor * angle_factor) as f32
}

pub fn calculate_focal_light_level(intensity: f32) -> i32 {
    let rounded = (intensity * MAX_LIGHT_LEVEL as f32 + 0.5).floor() as i32;
    rounded.clamp(MIN_LIGHT_LEVEL, MAX_LIGHT_LEVEL)
}

pub fn calculate_focal_aperture_radius(hit_distance: f64, screen_width: i32, screen_height: i32) -> f32 {
    calculate_focal_aperture_radius_for_mode(hit_distance, screen_width, screen_height, MODE_OFF)
}

pub fn calculate_focal_aperture_radius_for_mode(
    hit_distance: f64,
    screen_width: i32,
    screen_height: i32,
    mode: i32,
) -> f32 {
    let min_dim = screen_width.min(screen_height) as f32;
    let max_range = get_max_range_for_mode(mode);
    let clamped_dist = hit_distance.clamp(2.0, max_range);
    let t = (clamped_dist - 2.0) / (max_range - 2.0).max(1.0);
    let base_scale = match mode {
        MODE_LOW => (0.24 + t * 0.14) as f32,
        MODE_MEDIUM => (0.32 + t * 0.20) as f32,
        MODE_HIGH => (0.40 + t * 0.26) as f32,
        _ => (0.28 + t * 0.18) as f32,
    };
    min_dim * base_scale
}

pub fn calculate_vignette_alpha(dist_from_center: f32, aperture_radius: f32) -> f32 {
    if dist_from_center <= aperture_radius * 0.70 {
        return 0.0;
    }
    if dist_from_center <= aperture_radius {
        let t = (dist_from_center - aperture_radius * 0.70) / (aperture_radius * 0.30);
        return (t * 0.45).clamp(0.0, 0.45);
    }
    let excess = (dist_from_center - aperture_radius) / aperture_radius.max(1.0);
    (0.45 + excess * 0.40).clamp(0.45, 0.85)
}
