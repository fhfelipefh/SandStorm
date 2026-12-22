use crate::petra_facade::Facing;

pub const NO_CHUNK: i32 = i32::MIN;

fn relative(origin: [i32; 3], lateral: Facing, lat: i32, front: Facing, forward: i32) -> [i32; 2] {
    let l = lateral.step();
    let f = front.step();
    [origin[0] + l[0] * lat + f[0] * forward, origin[2] + l[1] * lat + f[1] * forward]
}

pub fn validate_encasement(
    sampler: &dyn Fn(i32, i32) -> i32,
    entrance: [i32; 3],
    outward: Facing,
    width: i32,
    height: i32,
    depth: i32,
    min_overburden: i32,
) -> bool {
    let inward = outward.opposite();
    let lateral = outward.clockwise();
    let half = width / 2;
    let required_ceiling = entrance[1] + height + min_overburden;
    let mut open_front = 0;
    let mut total_front = 0;
    let mut lat = -half;
    while lat <= half {
        for front_offset in 1..=4 {
            let [x, z] = relative(entrance, lateral, lat, outward, front_offset);
            total_front += 1;
            let h = sampler(x, z);
            if h == NO_CHUNK {
                return false;
            }
            if h <= entrance[1] + 4 {
                open_front += 1;
            }
        }
        lat += (width / 4).max(1);
    }
    if total_front > 0 && (open_front as f64 / total_front as f64) < 0.70 {
        return false;
    }
    let mut lat = -half;
    while lat <= half {
        let mut dep = 2;
        while dep <= depth {
            let [x, z] = relative(entrance, lateral, lat, inward, dep);
            let h = sampler(x, z);
            if h == NO_CHUNK || h < required_ceiling {
                return false;
            }
            dep += (depth / 6).max(1);
        }
        lat += (width / 6).max(1);
    }
    let mut lat = -half;
    while lat <= half {
        let [x, z] = relative(entrance, lateral, lat, inward, depth);
        let h = sampler(x, z);
        if h == NO_CHUNK || h < required_ceiling {
            return false;
        }
        lat += (width / 4).max(1);
    }
    let mut dep = 2;
    while dep <= depth {
        let [lx, lz] = relative(entrance, lateral, -half, inward, dep);
        let [rx, rz] = relative(entrance, lateral, half, inward, dep);
        let left = sampler(lx, lz);
        let right = sampler(rx, rz);
        if left == NO_CHUNK || left < required_ceiling || right == NO_CHUNK || right < required_ceiling {
            return false;
        }
        dep += (depth / 4).max(1);
    }
    true
}

#[cfg(test)]
mod mountain_cliff_detector_test {
    use super::*;

    const ENTRANCE: [i32; 3] = [100, 65, 100];

    fn check(sampler: &dyn Fn(i32, i32) -> i32) -> bool {
        validate_encasement(sampler, ENTRANCE, Facing::South, 28, 24, 35, 5)
    }

    #[test]
    fn should_accept_ideal_mountain_slope_with_full_encasement() {
        assert!(check(&|_, z| if z > 100 { 65 } else { 115 }));
    }

    #[test]
    fn should_reject_when_mountain_drops_into_valley_behind() {
        assert!(!check(&|_, z| if z > 100 { 65 } else if z < 80 { 70 } else { 115 }));
    }

    #[test]
    fn should_reject_when_ceiling_overburden_is_too_low() {
        assert!(!check(&|_, z| if z > 100 { 65 } else { 75 }));
    }

    #[test]
    fn should_reject_when_lateral_side_drops_off_cliff() {
        assert!(!check(&|x, z| if z > 100 { 65 } else if x > 110 { 65 } else { 115 }));
    }

    #[test]
    fn should_reject_when_front_canyon_is_obstructed() {
        assert!(!check(&|_, _| 120));
    }
}
