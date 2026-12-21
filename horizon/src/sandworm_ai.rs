use crate::vec3::{Aabb, Vec3};

pub const SHOCKWAVE_PUSH_STRENGTH: f64 = 1.2;

pub fn crowd_priority_score(crowd_noise: f64, crowd_count: i32, distance_sqr: f64) -> f64 {
    crowd_noise * 1500.0 + crowd_count as f64 * 500.0 - distance_sqr
}

pub fn bite_progress(initial_bite_ticks: i32, apex_remaining_ticks: i32) -> f32 {
    (initial_bite_ticks - apex_remaining_ticks) as f32 / initial_bite_ticks as f32
}

pub fn telegraphed_impact_bounds(center: Vec3) -> Aabb {
    Aabb::new(
        center.x - 4.5,
        center.y - 2.5,
        center.z - 4.5,
        center.x + 4.5,
        center.y + 3.5,
        center.z + 4.5,
    )
}

pub fn breach_shockwave_area(worm_box: Aabb) -> Aabb {
    worm_box.inflate(6.0, 3.0, 6.0)
}

pub fn shockwave_push(worm_pos: Vec3, victim_pos: Vec3) -> Vec3 {
    victim_pos.subtract(worm_pos).normalize().scale(SHOCKWAVE_PUSH_STRENGTH)
}
