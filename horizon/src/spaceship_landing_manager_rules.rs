#[cfg(test)]
mod spaceship_landing_manager_rules {
    use std::sync::Mutex;

    type Pos = (i32, i32, i32);

    const DEFAULT_CABIN_SPAWN: Pos = (0, 64, 0);
    const NEAR_SHIP_RADIUS: i32 = 128;

    static CACHED_CABIN_SPAWN: Mutex<Option<Pos>> = Mutex::new(None);

    fn initialize() {}

    fn get_cabin_spawn_pos() -> Pos {
        CACHED_CABIN_SPAWN.lock().unwrap().unwrap_or(DEFAULT_CABIN_SPAWN)
    }

    fn set_cached_cabin_spawn_pos(pos: Pos) {
        *CACHED_CABIN_SPAWN.lock().unwrap() = Some(pos);
    }

    fn offset(pos: Pos, dx: i32, dy: i32, dz: i32) -> Pos {
        (pos.0 + dx, pos.1 + dy, pos.2 + dz)
    }

    fn is_near_spaceship(pos: Pos) -> bool {
        let cabin = get_cabin_spawn_pos();
        let dx = (pos.0 - cabin.0) as i64;
        let dz = (pos.2 - cabin.2) as i64;
        dx * dx + dz * dz <= (NEAR_SHIP_RADIUS as i64) * (NEAR_SHIP_RADIUS as i64)
    }

    fn get_bonus_chest_pos(cabin: Pos) -> Pos {
        offset(cabin, 2, 0, 3)
    }

    #[test]
    fn should_initialize_without_exception() {
        initialize();
    }

    #[test]
    fn should_manage_cached_cabin_spawn_pos() {
        assert!(get_cabin_spawn_pos().1 >= 64);
        let custom_pos: Pos = (0, 80, 0);
        set_cached_cabin_spawn_pos(custom_pos);
        assert_eq!(custom_pos, get_cabin_spawn_pos());
        *CACHED_CABIN_SPAWN.lock().unwrap() = None;
    }

    #[test]
    fn should_have_default_spawn_pos_at_safe_surface_level() {
        let pos = DEFAULT_CABIN_SPAWN;
        assert!(pos.1 >= 64);
    }

    #[test]
    fn should_check_distance_to_spaceship() {
        let cabin = DEFAULT_CABIN_SPAWN;
        assert!(is_near_spaceship(cabin));
        assert!(is_near_spaceship(offset(cabin, 50, 0, 50)));
        assert!(!is_near_spaceship(offset(cabin, 300, 0, 300)));
    }

    #[test]
    fn should_calculate_bonus_chest_position_inside_cabin() {
        let cabin: Pos = (0, 75, 4);
        let bonus = get_bonus_chest_pos(cabin);
        assert_eq!((2, 75, 7), bonus);
        assert!(is_near_spaceship(bonus));
    }
}
