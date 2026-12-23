pub struct EnergyStorage {
    capacity: i64,
    max_receive_rate: i64,
    max_extract_rate: i64,
    stored_energy: i64,
}

impl EnergyStorage {
    pub fn new(capacity: i64, max_receive_rate: i64, max_extract_rate: i64) -> Result<Self, &'static str> {
        if capacity < 0 {
            return Err("Capacity must be non-negative");
        }
        Ok(Self {
            capacity,
            max_receive_rate: max_receive_rate.max(0),
            max_extract_rate: max_extract_rate.max(0),
            stored_energy: 0,
        })
    }

    pub fn with_transfer_rate(capacity: i64, max_transfer_rate: i64) -> Result<Self, &'static str> {
        Self::new(capacity, max_transfer_rate, max_transfer_rate)
    }

    pub fn set_capacity(&mut self, capacity: i64) -> Result<(), &'static str> {
        if capacity < 0 {
            return Err("Capacity must be non-negative");
        }
        self.capacity = capacity;
        if self.stored_energy > capacity {
            self.stored_energy = capacity;
        }
        Ok(())
    }

    pub fn receive_energy(&mut self, amount: i64) -> i64 {
        if amount <= 0 {
            return 0;
        }
        let accepted = amount.min(self.max_receive_rate);
        let space = self.capacity - self.stored_energy;
        let inserted = accepted.min(space);
        self.stored_energy += inserted;
        inserted
    }

    pub fn generate_energy(&mut self, amount: i64) -> i64 {
        if amount <= 0 {
            return 0;
        }
        let generated = amount.min(self.capacity - self.stored_energy);
        self.stored_energy += generated;
        generated
    }

    pub fn extract_energy(&mut self, amount: i64) -> i64 {
        if amount <= 0 {
            return 0;
        }
        let requested = amount.min(self.max_extract_rate);
        let extracted = requested.min(self.stored_energy);
        self.stored_energy -= extracted;
        extracted
    }

    pub fn transfer_to(&mut self, target: &mut EnergyStorage, max_transfer: i64) -> i64 {
        if max_transfer <= 0 {
            return 0;
        }
        let potential = max_transfer.min(self.max_extract_rate.min(self.stored_energy));
        let accepted = target.receive_energy(potential);
        self.stored_energy -= accepted;
        accepted
    }

    pub fn stored_energy(&self) -> i64 {
        self.stored_energy
    }

    pub fn capacity(&self) -> i64 {
        self.capacity
    }

    pub fn energy_ratio(&self) -> f64 {
        if self.capacity == 0 {
            return 0.0;
        }
        self.stored_energy as f64 / self.capacity as f64
    }

    pub fn has_energy(&self, amount: i64) -> bool {
        self.stored_energy >= amount
    }

    pub fn is_full(&self) -> bool {
        self.stored_energy >= self.capacity
    }

    pub fn is_empty(&self) -> bool {
        self.stored_energy <= 0
    }

    pub fn set_stored_energy(&mut self, amount: i64) {
        self.stored_energy = amount.clamp(0, self.capacity);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn storage(capacity: i64, receive: i64, extract: i64) -> EnergyStorage {
        EnergyStorage::new(capacity, receive, extract).unwrap()
    }

    #[test]
    fn negative_capacity_is_rejected() {
        assert!(EnergyStorage::new(-1, 10, 10).is_err());
        assert!(storage(10, 1, 1).set_capacity(-5).is_err());
    }

    #[test]
    fn negative_rates_are_clamped_to_zero() {
        let mut s = storage(100, -5, -5);
        assert_eq!(s.receive_energy(50), 0);
        s.set_stored_energy(50);
        assert_eq!(s.extract_energy(50), 0);
    }

    #[test]
    fn receive_is_limited_by_rate_and_free_space() {
        let mut s = storage(100, 30, 30);
        assert_eq!(s.receive_energy(50), 30);
        assert_eq!(s.receive_energy(50), 30);
        assert_eq!(s.receive_energy(50), 30);
        assert_eq!(s.receive_energy(50), 10);
        assert_eq!(s.stored_energy(), 100);
        assert!(s.is_full());
        assert_eq!(s.receive_energy(1), 0);
    }

    #[test]
    fn receive_and_extract_ignore_non_positive_amounts() {
        let mut s = storage(100, 100, 100);
        assert_eq!(s.receive_energy(0), 0);
        assert_eq!(s.receive_energy(-4), 0);
        assert_eq!(s.extract_energy(0), 0);
        assert_eq!(s.extract_energy(-4), 0);
        assert!(s.is_empty());
    }

    #[test]
    fn extract_is_limited_by_rate_and_stored_energy() {
        let mut s = storage(100, 100, 40);
        s.set_stored_energy(70);
        assert_eq!(s.extract_energy(100), 40);
        assert_eq!(s.extract_energy(100), 30);
        assert_eq!(s.extract_energy(100), 0);
    }

    #[test]
    fn transfer_only_removes_what_the_target_accepted() {
        let mut source = storage(100, 100, 100);
        let mut target = storage(50, 20, 20);
        source.set_stored_energy(80);
        assert_eq!(source.transfer_to(&mut target, 60), 20);
        assert_eq!(source.stored_energy(), 60);
        assert_eq!(target.stored_energy(), 20);
        assert_eq!(source.transfer_to(&mut target, 0), 0);
    }

    #[test]
    fn shrinking_capacity_clamps_stored_energy() {
        let mut s = storage(100, 100, 100);
        s.set_stored_energy(90);
        s.set_capacity(40).unwrap();
        assert_eq!(s.stored_energy(), 40);
        assert_eq!(s.capacity(), 40);
    }

    #[test]
    fn ratio_handles_zero_capacity() {
        let s = storage(0, 1, 1);
        assert_eq!(s.energy_ratio(), 0.0);
        let mut half = storage(200, 1, 1);
        half.set_stored_energy(100);
        assert_eq!(half.energy_ratio(), 0.5);
        assert!(half.has_energy(100));
        assert!(!half.has_energy(101));
    }

    #[test]
    fn set_stored_energy_is_clamped_to_capacity() {
        let mut s = storage(10, 1, 1);
        s.set_stored_energy(99);
        assert_eq!(s.stored_energy(), 10);
        s.set_stored_energy(-3);
        assert_eq!(s.stored_energy(), 0);
    }

    #[test]
    fn symmetric_constructor_uses_one_rate_for_both_directions() {
        let mut s = EnergyStorage::with_transfer_rate(100, 25).unwrap();
        assert_eq!(s.receive_energy(100), 25);
        assert_eq!(s.extract_energy(100), 25);
    }
}

#[cfg(test)]
mod energy_storage_component_test {
    use super::*;

    #[test]
    fn generator_stores_own_energy_but_refuses_external_charge() {
        let mut generator = EnergyStorage::new(100, 0, 50).unwrap();
        assert_eq!(generator.receive_energy(40), 0);
        assert_eq!(generator.generate_energy(40), 40);
        assert_eq!(generator.generate_energy(500), 60);
        assert_eq!(generator.stored_energy(), 100);
    }

    #[test]
    fn should_initialize_with_zero_stored_energy() {
        let storage = EnergyStorage::with_transfer_rate(1000, 50).unwrap();
        assert_eq!(storage.capacity(), 1000);
        assert_eq!(storage.stored_energy(), 0);
        assert!(storage.is_empty());
        assert!(!storage.is_full());
    }

    #[test]
    fn should_throw_when_capacity_is_negative() {
        assert!(EnergyStorage::with_transfer_rate(-10, 50).is_err());
    }

    #[test]
    fn should_receive_energy_within_rate_and_capacity() {
        let mut storage = EnergyStorage::with_transfer_rate(100, 20).unwrap();
        assert_eq!(storage.receive_energy(15), 15);
        assert_eq!(storage.stored_energy(), 15);
        assert_eq!(storage.receive_energy(30), 20);
        assert_eq!(storage.stored_energy(), 35);
    }

    #[test]
    fn should_not_exceed_capacity_on_receive() {
        let mut storage = EnergyStorage::with_transfer_rate(50, 100).unwrap();
        assert_eq!(storage.receive_energy(80), 50);
        assert_eq!(storage.stored_energy(), 50);
        assert!(storage.is_full());
    }

    #[test]
    fn should_extract_energy_within_rate_and_available() {
        let mut storage = EnergyStorage::with_transfer_rate(100, 50).unwrap();
        storage.set_stored_energy(50);
        assert_eq!(storage.extract_energy(20), 20);
        assert_eq!(storage.stored_energy(), 30);
        assert_eq!(storage.extract_energy(60), 30);
        assert_eq!(storage.stored_energy(), 0);
        assert!(storage.is_empty());
    }

    #[test]
    fn should_transfer_energy_between_storages() {
        let mut source = EnergyStorage::with_transfer_rate(100, 50).unwrap();
        let mut target = EnergyStorage::with_transfer_rate(100, 50).unwrap();
        source.set_stored_energy(80);
        assert_eq!(source.transfer_to(&mut target, 40), 40);
        assert_eq!(source.stored_energy(), 40);
        assert_eq!(target.stored_energy(), 40);
    }

    #[test]
    fn should_calculate_energy_ratio_correctly() {
        let mut storage = EnergyStorage::with_transfer_rate(200, 100).unwrap();
        storage.set_stored_energy(100);
        assert!((storage.energy_ratio() - 0.5).abs() < 0.001);
    }
}
