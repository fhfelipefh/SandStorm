use crate::suit_upgrade::SuitEntry;
use std::collections::HashMap;

#[derive(Default)]
pub struct PlayerSuitSavedData {
    suit_map: HashMap<u128, SuitEntry>,
    order: Vec<u128>,
    singleplayer_entry: Option<SuitEntry>,
}

impl PlayerSuitSavedData {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn from_entries(entries: Vec<SuitEntry>) -> Self {
        let mut data = Self::new();
        let last = entries.last().cloned();
        for entry in entries {
            data.insert(entry);
        }
        data.singleplayer_entry = last;
        data
    }

    fn insert(&mut self, entry: SuitEntry) {
        if !self.suit_map.contains_key(&entry.uuid) {
            self.order.push(entry.uuid);
        }
        self.suit_map.insert(entry.uuid, entry);
    }

    pub fn entries(&self) -> Vec<SuitEntry> {
        self.order.iter().filter_map(|uuid| self.suit_map.get(uuid).cloned()).collect()
    }

    pub fn all_suit_data(&self) -> &HashMap<u128, SuitEntry> {
        &self.suit_map
    }

    pub fn suit_data(&self, player: u128) -> Option<&SuitEntry> {
        self.suit_map.get(&player).or(self.singleplayer_entry.as_ref())
    }

    pub fn set_suit_data(&mut self, player: u128, energy: i64, temperature: f64) {
        let existing = self.suit_map.get(&player).or(self.singleplayer_entry.as_ref());
        let upgrades = existing.map(|entry| entry.upgrades.clone()).unwrap_or_default();
        let unchanged = existing.is_some_and(|entry| entry.energy == energy && (entry.temperature - temperature).abs() < 0.05);
        if !unchanged {
            let entry = SuitEntry::with_upgrades(player, energy, temperature, upgrades);
            self.insert(entry.clone());
            self.singleplayer_entry = Some(entry);
        }
    }

    pub fn remove_suit_data(&mut self, player: u128) {
        if self.singleplayer_entry.as_ref().is_some_and(|entry| entry.uuid == player) {
            self.singleplayer_entry = None;
        }
        if self.suit_map.remove(&player).is_some() {
            self.order.retain(|uuid| *uuid != player);
        }
    }
}

#[cfg(test)]
mod player_suit_saved_data_test {
    use super::*;

    fn near(a: f64, b: f64) {
        assert!((a - b).abs() < 0.001, "{a} != {b}");
    }

    #[test]
    fn should_store_and_retrieve_player_suit_data() {
        let mut data = PlayerSuitSavedData::new();
        data.set_suit_data(1, 100000, 37.0);
        let entry = data.suit_data(1).unwrap();
        assert_eq!(entry.uuid, 1);
        assert_eq!(entry.energy, 100000);
        near(entry.temperature, 37.0);
    }

    #[test]
    fn should_persist_full_battery_state() {
        let mut data = PlayerSuitSavedData::new();
        data.set_suit_data(1, 100000, 48.5);
        let entry = data.suit_data(1).unwrap();
        assert_eq!(entry.energy, 100000);
        near(entry.temperature, 48.5);
    }

    #[test]
    fn should_handle_multiple_players_independently() {
        let mut data = PlayerSuitSavedData::new();
        data.set_suit_data(1, 100000, 37.0);
        data.set_suit_data(2, 0, 20.0);
        data.set_suit_data(3, 75000, 50.0);
        assert_eq!(data.suit_data(1).unwrap().energy, 100000);
        assert_eq!(data.suit_data(2).unwrap().energy, 0);
        assert_eq!(data.suit_data(3).unwrap().energy, 75000);
        assert_eq!(data.entries().len(), 3);
        assert_eq!(data.all_suit_data().len(), 3);
    }

    #[test]
    fn should_remove_player_suit_data() {
        let mut data = PlayerSuitSavedData::new();
        data.set_suit_data(1, 100000, 37.0);
        assert!(data.suit_data(1).is_some());
        data.remove_suit_data(1);
        assert!(data.suit_data(1).is_none());
        assert!(data.entries().is_empty());
    }

    #[test]
    fn should_convert_from_and_to_entries() {
        let entries = vec![SuitEntry::new(1, 100000, 36.5), SuitEntry::new(2, 25000, 15.0)];
        let data = PlayerSuitSavedData::from_entries(entries);
        assert_eq!(data.entries().len(), 2);
        assert_eq!(data.suit_data(1).unwrap().energy, 100000);
        assert_eq!(data.suit_data(2).unwrap().energy, 25000);
    }

    #[test]
    fn should_fallback_to_singleplayer_entry_when_uuid_is_different() {
        let mut data = PlayerSuitSavedData::new();
        data.set_suit_data(1, 85000, 36.8);
        let fallback = data.suit_data(2).unwrap();
        assert_eq!(fallback.energy, 85000);
        near(fallback.temperature, 36.8);
    }
}
