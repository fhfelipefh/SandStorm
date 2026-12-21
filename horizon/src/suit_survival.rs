use crate::suit::SuitPower;
use std::collections::HashMap;

#[derive(Default)]
pub struct SuitSurvivalHandler {
    players: HashMap<u128, SuitPower>,
}

impl SuitSurvivalHandler {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn get_or_create_suit(&mut self, player: u128) -> &mut SuitPower {
        self.players.entry(player).or_insert_with(SuitPower::with_defaults)
    }

    pub fn remove_player(&mut self, player: u128) {
        self.players.remove(&player);
    }

    pub fn contains(&self, player: u128) -> bool {
        self.players.contains_key(&player)
    }
}

#[cfg(test)]
mod suit_survival_handler_test {
    use super::*;
    use crate::player_suit_saved_data::PlayerSuitSavedData;

    #[test]
    fn should_create_new_suit_component_for_new_player() {
        let mut handler = SuitSurvivalHandler::new();
        assert!(!handler.contains(1));
        handler.get_or_create_suit(1);
        assert!(handler.contains(1));
    }

    #[test]
    fn should_reuse_existing_suit_component_for_same_player() {
        let mut handler = SuitSurvivalHandler::new();
        handler.get_or_create_suit(1).energy_storage().set_stored_energy(1234);
        assert_eq!(handler.get_or_create_suit(1).energy_storage().stored_energy(), 1234);
    }

    #[test]
    fn should_remove_suit_component_on_player_removal() {
        let mut handler = SuitSurvivalHandler::new();
        handler.get_or_create_suit(1).energy_storage().set_stored_energy(1234);
        handler.remove_player(1);
        assert_eq!(handler.get_or_create_suit(1).energy_storage().stored_energy(), 0);
    }

    #[test]
    fn should_restore_full_battery_from_saved_data_on_player_return() {
        let mut saved = PlayerSuitSavedData::new();
        saved.set_suit_data(1, 100000, 42.0);
        let mut suit = SuitPower::with_defaults();
        let entry = saved.suit_data(1).unwrap();
        suit.energy_storage().set_stored_energy(entry.energy);
        suit.thermal().set_current_temperature(entry.temperature);
        assert_eq!(suit.energy_storage().stored_energy(), 100000);
        assert!((suit.energy_storage().energy_ratio() - 1.0).abs() < 0.001);
        assert!((suit.thermal().current_temperature() - 42.0).abs() < 0.001);
    }

    #[test]
    fn should_retain_full_battery_across_multiple_sessions() {
        let mut saved = PlayerSuitSavedData::new();
        saved.set_suit_data(1, 100000, 37.0);
        saved.set_suit_data(2, 75000, 45.0);
        assert_eq!(saved.suit_data(1).unwrap().energy, 100000);
        assert_eq!(saved.suit_data(2).unwrap().energy, 75000);
        saved.set_suit_data(1, 95000, 38.0);
        assert_eq!(saved.suit_data(1).unwrap().energy, 95000);
        assert!((saved.suit_data(1).unwrap().temperature - 38.0).abs() < 0.001);
        assert_eq!(saved.suit_data(2).unwrap().energy, 75000);
    }
}
