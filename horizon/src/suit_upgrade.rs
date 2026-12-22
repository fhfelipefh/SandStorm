#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SuitUpgradeType {
    Battery,
    Thermal,
    Seismic,
    Visor,
    Jetpack,
}

impl SuitUpgradeType {
    pub fn id(self) -> &'static str {
        match self {
            Self::Battery => "battery",
            Self::Thermal => "thermal",
            Self::Seismic => "seismic",
            Self::Visor => "visor",
            Self::Jetpack => "jetpack",
        }
    }

    pub fn translation_key(self) -> String {
        format!("item.sandstorm.suit_upgrade_{}", self.id())
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SuitEntry {
    pub uuid: u128,
    pub energy: i64,
    pub temperature: f64,
    pub upgrades: Vec<String>,
}

impl SuitEntry {
    pub fn new(uuid: u128, energy: i64, temperature: f64) -> Self {
        Self { uuid, energy, temperature, upgrades: Vec::new() }
    }

    pub fn with_upgrades(uuid: u128, energy: i64, temperature: f64, upgrades: Vec<String>) -> Self {
        Self { uuid, energy, temperature, upgrades }
    }
}

#[cfg(test)]
mod suit_upgrade_test {
    use super::*;
    use crate::energy::EnergyStorage;
    use crate::suit::SuitPower;

    #[test]
    fn should_define_all_upgrade_types_correctly() {
        let expected = [
            (SuitUpgradeType::Battery, "battery"),
            (SuitUpgradeType::Thermal, "thermal"),
            (SuitUpgradeType::Seismic, "seismic"),
            (SuitUpgradeType::Visor, "visor"),
            (SuitUpgradeType::Jetpack, "jetpack"),
        ];
        for (kind, id) in expected {
            assert_eq!(kind.id(), id);
            assert_eq!(kind.translation_key(), format!("item.sandstorm.suit_upgrade_{id}"));
        }
    }

    #[test]
    fn should_support_upgrades_in_suit_data_entry() {
        let empty = SuitEntry::new(7, 50000, 37.0);
        assert!(empty.upgrades.is_empty());
        let upgraded = SuitEntry::with_upgrades(7, 150000, 37.0, vec!["battery".into(), "seismic".into()]);
        assert_eq!(upgraded.upgrades.len(), 2);
        assert!(upgraded.upgrades.contains(&"battery".to_owned()));
        assert!(upgraded.upgrades.contains(&"seismic".to_owned()));
        assert!(!upgraded.upgrades.contains(&"thermal".to_owned()));
    }

    #[test]
    fn should_allow_capacity_expansion_on_energy_components() {
        let mut storage = EnergyStorage::new(100000, 500, 500).unwrap();
        assert_eq!(storage.capacity(), 100000);
        storage.set_capacity(150000).unwrap();
        assert_eq!(storage.capacity(), 150000);
        let mut suit = SuitPower::with_defaults();
        assert_eq!(suit.energy_storage().capacity(), 100000);
        suit.set_capacity(150000);
        assert_eq!(suit.energy_storage().capacity(), 150000);
    }
}
