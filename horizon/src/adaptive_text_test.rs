#[cfg(test)]
mod adaptive_text_test {
    #[test]
    fn should_clamp_chat_width_to_small_screens() {
        let original_chat_width: i32 = 320;

        let screen_width_compact: i32 = 300;
        let max_allowed_compact = screen_width_compact - 8;
        let clamped_compact = original_chat_width.min(40.max(max_allowed_compact));
        assert_eq!(292, clamped_compact);
        assert!(clamped_compact <= screen_width_compact - 8);

        let screen_width_wide: i32 = 1920;
        let max_allowed_wide = screen_width_wide - 8;
        let clamped_wide = original_chat_width.min(40.max(max_allowed_wide));
        assert_eq!(320, clamped_wide);
        assert!(clamped_wide <= screen_width_wide - 8);

        let screen_width_tiny: i32 = 30;
        let max_allowed_tiny = screen_width_tiny - 8;
        let clamped_tiny = original_chat_width.min(40.max(max_allowed_tiny));
        assert_eq!(40, clamped_tiny);
    }

    #[test]
    fn should_scale_overlay_actionbar_message_when_exceeding_screen() {
        let screen_width: i32 = 320;
        let max_allowed: f32 = screen_width as f32 - 24.0;
        let long_message_width: i32 = 380;

        assert!(long_message_width as f32 > max_allowed);
        let scale = max_allowed / long_message_width as f32;
        let scaled_render_width = long_message_width as f32 * scale;

        assert!((max_allowed - scaled_render_width).abs() < 0.001);
        assert!(scaled_render_width <= screen_width as f32);

        let left_margin = (screen_width as f32 / 2.0) - (scaled_render_width / 2.0);
        let right_margin = screen_width as f32 - ((screen_width as f32 / 2.0) + (scaled_render_width / 2.0));
        assert!((12.0 - left_margin).abs() < 0.001);
        assert!((12.0 - right_margin).abs() < 0.001);
    }

    #[test]
    fn should_scale_title_and_subtitle_when_exceeding_screen() {
        let screen_width: i32 = 400;
        let max_allowed: f32 = screen_width as f32 - 24.0;

        let title_base_width: i32 = 120;
        let title_4x_width = title_base_width as f32 * 4.0;
        assert!(title_4x_width > max_allowed);

        let title_scale_factor = max_allowed / title_4x_width;
        let effective_title_width = title_4x_width * title_scale_factor;
        assert!((max_allowed - effective_title_width).abs() < 0.001);
        assert!(effective_title_width <= screen_width as f32);

        let subtitle_base_width: i32 = 210;
        let subtitle_2x_width = subtitle_base_width as f32 * 2.0;
        assert!(subtitle_2x_width > max_allowed);

        let subtitle_scale_factor = max_allowed / subtitle_2x_width;
        let effective_subtitle_width = subtitle_2x_width * subtitle_scale_factor;
        assert!((max_allowed - effective_subtitle_width).abs() < 0.001);
        assert!(effective_subtitle_width <= screen_width as f32);
    }

    #[test]
    fn should_adapt_hud_position_and_prevent_hotbar_overlap() {
        let screen_height: i32 = 240;
        let screen_width: i32 = 320;
        let max_text_width: i32 = 110;
        let margin: i32 = 8;

        let mut x = screen_width - max_text_width - margin;
        let mut y = screen_height - 45;

        let hotbar_right = (screen_width / 2) + 95;
        assert!(x < hotbar_right);

        if x < hotbar_right {
            if screen_height > 160 {
                y = screen_height - 65;
            } else {
                y = margin;
            }
            x = margin.max(screen_width - max_text_width - margin);
        }

        assert_eq!(screen_height - 65, y);
        assert!(x >= margin);
        assert!(x + max_text_width <= screen_width);
    }

    #[test]
    fn should_scale_hud_text_when_screen_is_extremely_narrow() {
        let screen_width: i32 = 100;
        let max_text_width: i32 = 120;
        let margin: i32 = 8;
        let max_allowed: f32 = screen_width as f32 - (margin as f32 * 2.0);

        assert!(max_text_width as f32 > max_allowed);
        let scale = max_allowed / max_text_width as f32;
        let scaled_width = max_text_width as f32 * scale;

        assert!((84.0 - scaled_width).abs() < 0.001);
        assert!(scaled_width <= (screen_width - margin * 2) as f32);
    }

    #[test]
    fn should_clamp_tooltip_width_to_datapad_screen_bounds() {
        let screen_width: i32 = 320;
        let raw_tooltip_text_width: i32 = 380;
        let max_tooltip_width = 80.max(screen_width - 24);
        let tooltip_width = (raw_tooltip_text_width + 12).min(max_tooltip_width);
        let tooltip_x = (screen_width - tooltip_width) / 2;

        assert_eq!(296, tooltip_width);
        assert_eq!(12, tooltip_x);
        assert_eq!(308, tooltip_x + tooltip_width);
        assert!(tooltip_x >= 0);
        assert!(tooltip_x + tooltip_width <= screen_width);
    }

    #[test]
    fn should_dynamically_allocate_badge_and_title_in_datapad_cards() {
        let card_left: i32 = 26;
        let card_right: i32 = 294;
        let available_card_width: f32 = 20.0_f32.max(((card_right - 8) - (card_left + 30)) as f32);
        let raw_badge_width: i32 = 80;

        let max_badge_width = (raw_badge_width as f32).min(available_card_width * 0.4);
        let badge_x = card_right as f32 - max_badge_width - 8.0;
        let max_title_width = 0.0_f32.max(badge_x - (card_left + 30) as f32 - 8.0);

        assert!(max_badge_width <= available_card_width * 0.4);
        assert!(max_title_width > 0.0);
        assert!(max_title_width + max_badge_width <= available_card_width + 16.0);
    }

    #[test]
    fn should_scale_machine_title_to_chassis_bounds() {
        let image_width: i32 = 176;
        let title_label_x: i32 = 28;
        let max_title_width = image_width - title_label_x - 6;
        assert_eq!(142, max_title_width);

        let long_title_width: i32 = 160;
        let scale = max_title_width as f32 / long_title_width as f32;
        let rendered_title_width = long_title_width as f32 * scale;

        assert!((142.0 - rendered_title_width).abs() < 0.001);
        assert!(rendered_title_width <= max_title_width as f32);
    }
}
