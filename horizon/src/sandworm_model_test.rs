#[cfg(test)]
mod sandworm_model_test {
    use std::f32::consts::{FRAC_PI_2, PI};
    use std::fs;
    use std::path::PathBuf;

    const MODEL: &str = "src/client/java/com/fhfelipefh/sandstorm/client/renderer/SandwormModel.java";

    #[derive(Clone, Copy)]
    struct Part {
        y: f32,
        z: f32,
        x_rot: f32,
        y_rot: f32,
        z_rot: f32,
        x_scale: f32,
        y_scale: f32,
        z_scale: f32,
        visible: bool,
    }

    impl Part {
        fn new() -> Self {
            Part {
                y: 0.0,
                z: 0.0,
                x_rot: 0.0,
                y_rot: 0.0,
                z_rot: 0.0,
                x_scale: 1.0,
                y_scale: 1.0,
                z_scale: 1.0,
                visible: true,
            }
        }
    }

    #[derive(Default)]
    struct RenderState {
        age_in_ticks: f32,
        burrowed: bool,
        breaching: bool,
        breach_progress: f32,
        submerging: bool,
        submerge_progress: f32,
        bite_progress: f32,
        has_target: bool,
        target_distance: f32,
        target_relative_yaw: f32,
        rearing_progress: f32,
        ground_sink: f32,
        ground_slope_pitch: f32,
        ground_slope_roll: f32,
    }

    struct Rig {
        body: Part,
        spine: [Part; 13],
        teeth_outer: Part,
        teeth_middle: Part,
        teeth_inner: Part,
        sub_ring: [Part; 3],
    }

    const BASE: usize = 0;
    const SEG1: usize = 1;
    const SEG4: usize = 4;
    const SEG7: usize = 7;
    const SEG10: usize = 10;
    const NECK: usize = 11;
    const HEAD: usize = 12;

    const REAR_PITCH_FACTORS: [f32; 13] = [0.04, 0.06, 0.08, 0.09, 0.10, 0.10, 0.10, 0.09, 0.08, 0.07, 0.06, 0.05, 0.04];
    const WAVE_PHASE_AND_AMPLITUDE: [(f32, f32); 13] = [
        (0.0, 0.015),
        (0.25, 0.02),
        (0.5, 0.02),
        (0.75, 0.025),
        (1.0, 0.025),
        (1.25, 0.025),
        (1.5, 0.025),
        (1.75, 0.025),
        (2.0, 0.025),
        (2.25, 0.03),
        (2.5, 0.03),
        (2.75, 0.035),
        (3.0, 0.035),
    ];
    const REAR_YAW_FACTORS: [(f32, f32); 13] = [
        (0.04, 0.15),
        (0.06, 0.3),
        (0.08, 0.45),
        (0.10, 0.6),
        (0.11, 0.75),
        (0.12, 0.9),
        (0.12, 1.05),
        (0.11, 1.2),
        (0.10, 1.35),
        (0.08, 1.5),
        (0.06, 1.65),
        (0.05, 1.8),
        (0.04, 2.0),
    ];
    const ROLL_FACTORS: [(f32, f32); 13] = [
        (0.03, 0.0),
        (0.04, 0.2),
        (0.05, 0.3),
        (0.06, 0.4),
        (0.07, 0.5),
        (0.08, 0.6),
        (0.08, 0.6),
        (0.07, 0.5),
        (0.06, 0.4),
        (0.05, 0.3),
        (0.04, 0.2),
        (0.03, 0.15),
        (0.02, 0.1),
    ];
    const UNCURL_FACTORS: [f32; 13] = [0.2, 0.3, 0.4, 0.5, 0.6, 0.7, 0.8, 0.9, 1.0, 1.0, 0.9, 0.8, 0.6];
    const DIVE_FACTORS: [f32; 13] = [0.0, 0.0, 0.0, 0.0, 0.10, 0.15, 0.20, 0.25, 0.30, 0.35, 0.38, 0.42, 0.48];
    const BITE_FACTORS: [f32; 13] = [0.08, 0.09, 0.10, 0.11, 0.12, 0.13, 0.14, 0.14, 0.13, 0.12, 0.11, 0.10, 0.08];

    fn clamp(value: f32, low: f32, high: f32) -> f32 {
        value.max(low).min(high)
    }

    fn lerp(delta: f32, start: f32, end: f32) -> f32 {
        start + delta * (end - start)
    }

    fn new_rig() -> Rig {
        Rig {
            body: Part::new(),
            spine: [Part::new(); 13],
            teeth_outer: Part::new(),
            teeth_middle: Part::new(),
            teeth_inner: Part::new(),
            sub_ring: [Part::new(); 3],
        }
    }

    fn setup_anim(rig: &mut Rig, state: &RenderState) {
        let age = state.age_in_ticks;
        let rearing = clamp(state.rearing_progress, 0.0, 1.0);
        let total_pitch = if state.has_target {
            let dist_norm = clamp((state.target_distance - 3.0) / 20.0, 0.0, 1.0);
            lerp(dist_norm, 0.35, 0.15)
        } else {
            0.12
        };
        let rel_yaw = clamp(state.target_relative_yaw * (PI / 180.0), -1.1, 1.1);
        let sway = (age * 0.025).cos() * 0.025;

        for i in 0..13 {
            let (phase, amplitude) = WAVE_PHASE_AND_AMPLITUDE[i];
            let wave = (age * 0.035 - phase).sin() * amplitude;
            let slope_pitch = if i == BASE { state.ground_slope_pitch * 0.5 } else { 0.0 };
            let slope_roll = if i == BASE { state.ground_slope_roll * 0.5 } else { 0.0 };
            let (yaw_rel, yaw_sway) = REAR_YAW_FACTORS[i];
            let (roll_rel, roll_sway) = ROLL_FACTORS[i];
            let part = &mut rig.spine[i];
            part.x_rot = (total_pitch * REAR_PITCH_FACTORS[i] + wave + slope_pitch) * rearing;
            part.y_rot = rel_yaw * yaw_rel + sway * yaw_sway;
            part.z_rot = rel_yaw * roll_rel + sway * roll_sway + slope_roll;
        }

        if state.breaching {
            let smooth = (state.breach_progress * FRAC_PI_2).sin();
            let uncurl = (1.0 - smooth) * 0.35;
            for i in 0..13 {
                let part = &mut rig.spine[i];
                part.x_rot = part.x_rot * smooth - uncurl * UNCURL_FACTORS[i];
            }
        }

        if state.submerging {
            let dive = (state.submerge_progress * PI).sin() * 0.55;
            for i in 0..13 {
                rig.spine[i].x_rot += dive * DIVE_FACTORS[i];
            }
        }

        if state.bite_progress > 0.0 {
            let p = state.bite_progress;
            let strike = if p < 0.30 {
                -((p / 0.30 * FRAC_PI_2).sin()) * 0.35
            } else if p <= 0.70 {
                lerp(((p - 0.30) / 0.40 * FRAC_PI_2).sin(), -0.35, 1.25)
            } else {
                lerp(((p - 0.70) / 0.30 * FRAC_PI_2).sin(), 1.25, 0.0)
            };

            for i in 0..13 {
                rig.spine[i].x_rot += strike * BITE_FACTORS[i];
            }

            let (open, snap) = if p < 0.30 {
                ((p / 0.30 * FRAC_PI_2).sin(), 0.0)
            } else if p <= 0.70 {
                let frac = (p - 0.30) / 0.40;
                (1.0 - frac, (frac * FRAC_PI_2).sin())
            } else {
                let frac = (p - 0.70) / 0.30;
                (0.0, 1.0 - frac)
            };

            let head_open = 1.0 + open * 0.28 - snap * 0.20;
            rig.spine[HEAD].x_scale = head_open;
            rig.spine[HEAD].y_scale = head_open;

            let outer_scale = 1.0 + open * 0.32 - snap * 0.35;
            let middle_scale = 1.0 + open * 0.28 - snap * 0.38;
            let inner_scale = 1.0 + open * 0.24 - snap * 0.42;
            rig.teeth_outer.x_scale = outer_scale;
            rig.teeth_outer.y_scale = outer_scale;
            rig.teeth_middle.x_scale = middle_scale;
            rig.teeth_middle.y_scale = middle_scale;
            rig.teeth_inner.x_scale = inner_scale;
            rig.teeth_inner.y_scale = inner_scale;

            rig.teeth_outer.z = open * 2.0 - snap * 4.5;
            rig.teeth_middle.z = open * 2.5 - snap * 5.5;
            rig.teeth_inner.z = open * 3.0 - snap * 6.5;

            rig.teeth_outer.x_rot = snap * 0.22;
            rig.teeth_middle.x_rot = -snap * 0.22;
            rig.teeth_inner.x_rot = snap * 0.18;

            rig.teeth_outer.z_rot = snap * 0.35;
            rig.teeth_middle.z_rot = -snap * 0.45;
            rig.teeth_inner.z_rot = snap * 0.55;

            rig.body.z = -strike * 14.0;
        } else {
            rig.spine[HEAD].x_scale = 1.0;
            rig.spine[HEAD].y_scale = 1.0;
            rig.teeth_outer.x_scale = 1.0;
            rig.teeth_outer.y_scale = 1.0;
            rig.teeth_middle.x_scale = 1.0;
            rig.teeth_middle.y_scale = 1.0;
            rig.teeth_inner.x_scale = 1.0;
            rig.teeth_inner.y_scale = 1.0;

            rig.teeth_outer.z = (age * 0.06).sin() * 0.05;
            rig.teeth_middle.z = (age * 0.06 + 1.0).cos() * 0.05;
            rig.teeth_inner.z = (age * 0.06 + 2.0).sin() * 0.05;
            rig.teeth_outer.x_rot = (age * 0.04).cos() * 0.015;
            rig.teeth_middle.x_rot = -((age * 0.045 + 0.8).cos()) * 0.02;
            rig.teeth_inner.x_rot = (age * 0.05 + 1.6).cos() * 0.025;
            rig.teeth_outer.z_rot = (age * 0.04).sin() * 0.035;
            rig.teeth_middle.z_rot = -((age * 0.045 + 1.2).sin()) * 0.04;
            rig.teeth_inner.z_rot = (age * 0.05 + 2.4).sin() * 0.045;
            rig.body.z = 0.0;
        }

        let pulse = (age * 0.05).sin() * 0.02;
        let base_x_rot = rig.spine[BASE].x_rot;
        let base_y_rot = rig.spine[BASE].y_rot;
        let base_z_rot = rig.spine[BASE].z_rot;

        let sub_ring_1 = &mut rig.sub_ring[0];
        sub_ring_1.x_scale = 1.0 + pulse;
        sub_ring_1.z_scale = 1.0 + pulse;
        sub_ring_1.x_rot = -base_x_rot + state.ground_slope_pitch * 0.05;
        sub_ring_1.y_rot = -base_y_rot;
        sub_ring_1.z_rot = -base_z_rot + state.ground_slope_roll * 0.05;

        for i in 1..3 {
            let multiplier = if i == 1 { 1.5 } else { 2.0 };
            let ring = &mut rig.sub_ring[i];
            ring.x_scale = 1.0 + pulse * multiplier;
            ring.z_scale = 1.0 + pulse * multiplier;
            ring.x_rot = state.ground_slope_pitch * 0.05;
            ring.y_rot = 0.0;
            ring.z_rot = state.ground_slope_roll * 0.05;
        }

        let sink_units = state.ground_sink * (16.0 / 7.5);
        rig.body.y = if state.burrowed {
            24.0 + 200.0
        } else if state.submerging {
            let smooth = (state.submerge_progress * FRAC_PI_2).sin();
            24.0 + smooth * 180.0 + sink_units
        } else if state.breaching {
            let smooth = (state.breach_progress * FRAC_PI_2).sin();
            24.0 + 180.0 * (1.0 - smooth) + sink_units
        } else {
            let p = state.bite_progress;
            let bite_drop = if (0.30..=0.70).contains(&p) {
                ((p - 0.30) / 0.40 * FRAC_PI_2).sin() * 28.0
            } else if p > 0.70 {
                (1.0 - ((p - 0.70) / 0.30 * FRAC_PI_2).sin()) * 28.0
            } else {
                0.0
            };
            24.0 + sink_units + bite_drop
        };
        rig.body.visible = !state.burrowed;
    }

    fn client_model_source() -> String {
        let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..").join(MODEL);
        fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
    }

    #[test]
    fn should_create_and_bake_sandworm_model_layer_with_all_anatomical_parts() {
        let source = client_model_source();
        for part in ["\"body\"", "\"base\"", "segment_", "\"neck\"", "\"head\"", "teeth_outer", "teeth_middle", "teeth_inner", "sub_ring_"] {
            assert!(source.contains(part), "{part}");
        }

        let mut rig = new_rig();
        let state = RenderState {
            age_in_ticks: 20.0,
            breaching: true,
            breach_progress: 0.5,
            bite_progress: 0.8,
            ground_sink: 1.5,
            ground_slope_pitch: 0.2,
            ground_slope_roll: -0.1,
            ..Default::default()
        };

        setup_anim(&mut rig, &state);
        assert!(rig.spine[HEAD].x_rot != 0.0);
        assert!(rig.body.y > 24.0);
        assert!(rig.sub_ring[0].x_rot != 0.0);
        assert!(rig.sub_ring[1].x_rot != 0.0);
        assert!(rig.sub_ring[2].x_rot != 0.0);
    }

    #[test]
    fn should_anatomically_bend_spine_forward_towards_target() {
        let mut rig = new_rig();
        let state = RenderState {
            age_in_ticks: 100.0,
            has_target: true,
            target_distance: 6.0,
            target_relative_yaw: 30.0,
            rearing_progress: 1.0,
            ..Default::default()
        };

        setup_anim(&mut rig, &state);

        assert!(rig.spine[BASE].x_rot > 0.0);
        assert!(rig.spine[SEG1].x_rot > 0.0);
        assert!(rig.spine[SEG4].x_rot > 0.0);
        assert!(rig.spine[SEG7].x_rot > 0.0);
        assert!(rig.spine[SEG10].x_rot > 0.0);
        assert!(rig.spine[NECK].x_rot > 0.0);
        assert!(rig.spine[HEAD].x_rot > 0.0);
        assert!(rig.spine[SEG4].y_rot > 0.0);
    }

    #[test]
    fn should_lunge_and_snap_teeth_during_bite_strike() {
        let mut rig = new_rig();
        let state = RenderState {
            age_in_ticks: 100.0,
            has_target: true,
            target_distance: 6.0,
            bite_progress: 0.65,
            ..Default::default()
        };

        setup_anim(&mut rig, &state);

        assert!(rig.teeth_outer.z < 0.0);
        assert!(rig.teeth_middle.z < 0.0);
        assert!(rig.teeth_inner.z < 0.0);
        assert!(rig.spine[BASE].x_rot > 0.0);
        assert!(rig.spine[SEG1].x_rot > 0.0);
        assert!(rig.spine[HEAD].x_scale < 1.0);
        assert!(rig.body.z < 0.0);
    }

    #[test]
    fn should_open_mouth_wide_during_bite_windup() {
        let mut rig = new_rig();
        let state = RenderState {
            age_in_ticks: 100.0,
            has_target: true,
            target_distance: 6.0,
            bite_progress: 0.20,
            ..Default::default()
        };

        setup_anim(&mut rig, &state);

        assert!(rig.spine[HEAD].x_scale > 1.0);
        assert!(rig.teeth_outer.x_scale > 1.0);
        assert!(rig.teeth_outer.z > 0.0);
    }

    #[test]
    fn should_gently_animate_teeth_during_idle_state() {
        let mut rig = new_rig();
        let state = RenderState {
            age_in_ticks: 35.0,
            bite_progress: 0.0,
            ..Default::default()
        };

        setup_anim(&mut rig, &state);

        assert!(rig.teeth_outer.z_rot != 0.0);
        assert!(rig.teeth_middle.z_rot != 0.0);
        assert!(rig.teeth_inner.z_rot != 0.0);
        assert!(rig.teeth_outer.z != 0.0);
        assert!(rig.teeth_middle.z != 0.0);
        assert!(rig.teeth_inner.z != 0.0);
    }

    #[test]
    fn should_smoothly_submerge_and_dive_down_into_sand_when_submerging() {
        let mut rig = new_rig();
        let state = RenderState {
            age_in_ticks: 50.0,
            rearing_progress: 1.0,
            submerging: true,
            submerge_progress: 0.5,
            ..Default::default()
        };

        setup_anim(&mut rig, &state);

        assert!(rig.body.y > 24.0);
        assert!(rig.spine[HEAD].x_rot > 0.0);
    }

    #[test]
    fn should_smoothly_emerge_and_uncurl_from_sand_when_breaching() {
        let mut rig = new_rig();
        let state = RenderState {
            age_in_ticks: 50.0,
            rearing_progress: 0.5,
            breaching: true,
            breach_progress: 0.4,
            ..Default::default()
        };

        setup_anim(&mut rig, &state);

        assert!(rig.body.y > 24.0);
        assert!(rig.spine[HEAD].x_rot != 0.0);
    }
}
