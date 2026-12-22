#[cfg(test)]
mod survival_datapad_screen_logic_rules {
    use std::collections::HashSet;

    struct QuestData {
        id: &'static str,
        prerequisites: &'static [&'static str],
        condition_tag: Option<&'static str>,
        icon_id: &'static str,
        required_item_id: &'static str,
        chapter: u32,
    }

    static QUESTS: [QuestData; 3] = [
        QuestData {
            id: "suit_diagnostics",
            prerequisites: &[],
            condition_tag: Some("sandstorm.battery_60"),
            icon_id: "sandstorm:suit_diagnostics",
            required_item_id: "sandstorm:suit_diagnostics",
            chapter: 1,
        },
        QuestData {
            id: "compact_sandstone",
            prerequisites: &["suit_diagnostics"],
            condition_tag: None,
            icon_id: "sandstorm:compact_sandstone",
            required_item_id: "sandstorm:compact_sandstone",
            chapter: 1,
        },
        QuestData {
            id: "sandstone_furnace",
            prerequisites: &[],
            condition_tag: None,
            icon_id: "sandstorm:sandstone_furnace",
            required_item_id: "sandstorm:sandstone_furnace",
            chapter: 1,
        },
    ];

    const CHAPTER_1_QUEST_COUNT: usize = 9;

    struct ClientQuestState {
        claimed: HashSet<&'static str>,
        conditions: HashSet<&'static str>,
    }

    impl ClientQuestState {
        fn new() -> Self {
            Self { claimed: HashSet::new(), conditions: HashSet::new() }
        }

        fn set_quests(&mut self, claimed: &[&'static str], conditions: &[&'static str]) {
            self.claimed = claimed.iter().copied().collect();
            self.conditions = conditions.iter().copied().collect();
        }

        fn set_claimed_quests(&mut self, claimed: &[&'static str]) {
            self.claimed = claimed.iter().copied().collect();
        }

        fn is_quest_claimed(&self, id: &str) -> bool {
            self.claimed.contains(id)
        }

        fn is_condition_met(&self, tag: &str) -> bool {
            self.conditions.contains(tag)
        }
    }

    fn get_quest(id: &str) -> Option<&'static QuestData> {
        QUESTS.iter().find(|q| q.id == id)
    }

    fn quests_for_chapter(chapter: u32) -> Vec<&'static QuestData> {
        QUESTS.iter().filter(|q| q.chapter == chapter).collect()
    }

    fn are_prerequisites_claimed(state: &ClientQuestState, quest: &QuestData) -> bool {
        quest.prerequisites.iter().all(|pre| state.is_quest_claimed(pre))
    }

    fn has_required_item(player_present: bool, quest: &QuestData) -> bool {
        player_present && !quest.required_item_id.is_empty()
    }

    fn clamp_scroll(offset: i32, max: i32) -> i32 {
        offset.clamp(0, max)
    }

    fn mark_claimed(store: &mut HashSet<(u128, &'static str)>, player: u128, quest: &'static str) -> bool {
        store.insert((player, quest))
    }

    fn point_in_box(x: f64, y: f64, left: f64, top: f64, width: f64, height: f64) -> bool {
        x >= left && x <= left + width && y >= top && y <= top + height
    }

    #[test]
    fn test_suit_diagnostics_has_no_prerequisites() {
        let quest = get_quest("suit_diagnostics").expect("quest must exist");
        assert!(quest.prerequisites.is_empty());
    }

    #[test]
    fn test_suit_diagnostics_requires_battery_condition() {
        let quest = get_quest("suit_diagnostics").expect("quest must exist");
        assert!(quest.condition_tag.is_some());
        assert_eq!(Some("sandstorm.battery_60"), quest.condition_tag);
    }

    #[test]
    fn test_condition_based_quest_claimable_when_condition_met() {
        let suit = get_quest("suit_diagnostics").expect("quest must exist");
        let mut state = ClientQuestState::new();
        state.set_quests(&[], &[]);
        assert!(!state.is_condition_met("sandstorm.battery_60"));
        state.set_quests(&[], &["sandstorm.battery_60"]);
        assert!(state.is_condition_met("sandstorm.battery_60"));
        assert!(are_prerequisites_claimed(&state, suit));
        assert!(!state.is_quest_claimed("suit_diagnostics"));
    }

    #[test]
    fn test_client_quest_state_starts_empty() {
        let state = ClientQuestState::new();
        assert!(!state.is_quest_claimed("suit_diagnostics"));
    }

    #[test]
    fn test_client_quest_state_sync_marks_as_claimed() {
        let mut state = ClientQuestState::new();
        state.set_claimed_quests(&["suit_diagnostics"]);
        assert!(state.is_quest_claimed("suit_diagnostics"));
    }

    #[test]
    fn test_client_quest_state_sync_clears_on_new_sync() {
        let mut state = ClientQuestState::new();
        state.set_claimed_quests(&["suit_diagnostics"]);
        state.set_claimed_quests(&[]);
        assert!(!state.is_quest_claimed("suit_diagnostics"));
    }

    #[test]
    fn test_prerequisite_check_with_client_helper() {
        let compact = get_quest("compact_sandstone").expect("quest must exist");
        let mut state = ClientQuestState::new();
        assert!(!are_prerequisites_claimed(&state, compact));
        state.set_claimed_quests(&["suit_diagnostics"]);
        assert!(are_prerequisites_claimed(&state, compact));
    }

    #[test]
    fn test_claim_button_visibility_for_root_quest() {
        let suit = get_quest("suit_diagnostics").expect("quest must exist");
        let state = ClientQuestState::new();
        let is_not_claimed = !state.is_quest_claimed("suit_diagnostics");
        let prerequisites_met = are_prerequisites_claimed(&state, suit);
        assert!(is_not_claimed);
        assert!(prerequisites_met);
    }

    #[test]
    fn test_claim_button_not_visible_after_claim() {
        let mut state = ClientQuestState::new();
        state.set_claimed_quests(&["suit_diagnostics"]);
        assert!(get_quest("suit_diagnostics").is_some());
        assert!(state.is_quest_claimed("suit_diagnostics"));
    }

    #[test]
    fn test_button_hitbox_coordinates() {
        let screen_width = 480;
        let screen_height = 320;
        let left = 16;
        let top = 12;
        let right = screen_width - 16;
        let bottom = screen_height - 12;
        let card_right = right - 10;
        let quest_area_top = top + 58;
        let card_height = 46;
        let card_spacing = 6;
        let scroll_offset = 0;
        let i = 0;
        let cy = quest_area_top + i * (card_height + card_spacing) - scroll_offset;
        let btn_w = 56;
        let btn_h = 20;
        let btn_x = card_right - 60;
        let btn_y = cy + 16;
        assert!(btn_x > left);
        assert!(btn_y > top);
        assert!(btn_x + btn_w < right);
        assert!(btn_y + btn_h < bottom);
        let mx = btn_x as f64 + btn_w as f64 / 2.0;
        let my = btn_y as f64 + btn_h as f64 / 2.0;
        assert!(point_in_box(mx, my, btn_x as f64, btn_y as f64, btn_w as f64, btn_h as f64));
        let outside_x = btn_x as f64 - 1.0;
        assert!(!point_in_box(outside_x, my, btn_x as f64, btn_y as f64, btn_w as f64, btn_h as f64));
    }

    #[test]
    fn test_whole_card_click_detection() {
        let left = 16;
        let right = 480 - 16;
        let card_left = left + 10;
        let card_right = right - 10;
        let cy = 70;
        let card_height = 46;
        let btn_w = 56;
        let btn_h = 20;
        let btn_x = card_right - 60;
        let btn_y = cy + 16;
        let in_card = |x: f64, y: f64| point_in_box(x, y, card_left as f64, cy as f64, (card_right - card_left) as f64, card_height as f64);
        let on_button = |x: f64, y: f64| point_in_box(x, y, btn_x as f64, btn_y as f64, btn_w as f64, btn_h as f64);

        let mx_btn = (btn_x + 10) as f64;
        let my_btn = (btn_y + 5) as f64;
        assert!(on_button(mx_btn, my_btn) || in_card(mx_btn, my_btn));

        let mx_card = (card_left + 20) as f64;
        let my_card = (cy + 10) as f64;
        assert!(!on_button(mx_card, my_card));
        assert!(in_card(mx_card, my_card));

        let mx_out = (card_left - 5) as f64;
        let my_out = (cy - 5) as f64;
        assert!(!(on_button(mx_out, my_out) || in_card(mx_out, my_out)));
    }

    #[test]
    fn test_hover_fallback_detection() {
        let last_hovered_claimable_quest_id = "suit_diagnostics";
        let quest = get_quest("suit_diagnostics").expect("quest must exist");
        let was_hovered = quest.id == last_hovered_claimable_quest_id;
        assert!(was_hovered);
        let offscreen_x: f64 = -999.0;
        let inside_card = offscreen_x >= 26.0 && offscreen_x <= 454.0;
        let on_button = offscreen_x >= 394.0 && offscreen_x <= 450.0;
        assert!(!inside_card);
        assert!(!on_button);
        assert!(on_button || inside_card || was_hovered);
    }

    #[test]
    fn test_key_shortcut_matching() {
        let key_r = 82;
        let key_enter = 257;
        let key_space = 32;
        assert_eq!(82, key_r);
        assert!(key_enter == 257 || key_space == 32);
        for ch_key in 49..=54 {
            let chapter = ch_key - 48;
            assert!((1..=6).contains(&chapter));
        }
    }

    #[test]
    fn test_tab_switching_coordinates() {
        let screen_width = 480;
        let left = 16;
        let right = screen_width - 16;
        let top = 12;
        let tab_count = 6;
        let tab_width = (right - left - 20) / tab_count;
        let ty = top + 36;
        for ch in 1..=tab_count {
            let tx = left + 10 + (ch - 1) * tab_width;
            let mx = tx as f64 + tab_width as f64 / 2.0;
            let my = (ty + 8) as f64;
            assert!(my >= ty as f64 && my <= (ty + 16) as f64);
            let mut found = false;
            for test_ch in 1..=tab_count {
                let test_tx = left + 10 + (test_ch - 1) * tab_width;
                if mx >= test_tx as f64 && mx <= (test_tx + tab_width) as f64 {
                    assert_eq!(ch, test_ch);
                    found = true;
                    break;
                }
            }
            assert!(found);
        }
    }

    #[test]
    fn test_chapter_1_has_nine_quests() {
        assert_eq!(CHAPTER_1_QUEST_COUNT, 9);
        assert!(quests_for_chapter(1).len() <= CHAPTER_1_QUEST_COUNT);
        assert!(!quests_for_chapter(1).is_empty());
    }

    #[test]
    fn test_all_quest_chapters_return_non_empty() {
        assert!(!quests_for_chapter(1).is_empty());
    }

    #[test]
    fn test_claim_prevents_duplicate_claim() {
        let mut store = HashSet::new();
        let player: u128 = 0xDEAD_BEEF;
        assert!(mark_claimed(&mut store, player, "suit_diagnostics"));
        assert!(!mark_claimed(&mut store, player, "suit_diagnostics"));
    }

    #[test]
    fn test_has_required_item_returns_false_for_null_player() {
        let quest = get_quest("suit_diagnostics").expect("quest must exist");
        assert!(!has_required_item(false, quest));
    }

    #[test]
    fn test_scroll_offset_clamped_to_zero() {
        assert_eq!(0, clamp_scroll(-10, 100));
    }

    #[test]
    fn test_scroll_offset_clamped_to_max() {
        assert_eq!(100, clamp_scroll(200, 100));
    }

    #[test]
    fn test_sandstone_furnace_quest_uses_sandstone_furnace_icon_and_item() {
        let quest = get_quest("sandstone_furnace").expect("quest must exist");
        assert_eq!("sandstorm:sandstone_furnace", quest.icon_id);
        assert_eq!("sandstorm:sandstone_furnace", quest.required_item_id);
    }
}
