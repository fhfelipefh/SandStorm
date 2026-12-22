#[cfg(test)]
mod atmospheric_terraformer_block_entity_rules {
    const SLOT_WATER_IN: usize = 0;
    const SLOT_WATER_OUT: usize = 1;
    const SLOT_MINERAL: usize = 2;
    const SLOT_SEEDS: usize = 3;
    const SLOT_SAPLINGS: usize = 4;
    const SLOT_FUEL: usize = 5;
    const SLOT_UPGRADE: usize = 6;
    const CONTAINER_SIZE: usize = 7;
    const DATA_COUNT: usize = 16;
    const DATA_TIER: usize = 11;
    const DATA_LIGHTNING: usize = 13;
    const DISSIPATION_DURATION: i32 = 300;
    const SLOTS_TOP: [usize; 5] = [SLOT_WATER_IN, SLOT_MINERAL, SLOT_SEEDS, SLOT_SAPLINGS, SLOT_FUEL];
    const SLOTS_BOTTOM: [usize; 1] = [SLOT_WATER_OUT];
    const SLOTS_SIDES: [usize; 5] = [SLOT_MINERAL, SLOT_SEEDS, SLOT_SAPLINGS, SLOT_FUEL, SLOT_UPGRADE];

    #[derive(Clone, Copy, PartialEq, Eq, Debug)]
    enum Face {
        Up,
        Down,
        North,
    }

    struct Terraformer {
        tier: i32,
        water: i32,
        minerals: i32,
        seeds: i32,
        energy: i64,
        lightning: bool,
        dissipating: i32,
        active: bool,
        slots: [Option<&'static str>; CONTAINER_SIZE],
    }

    impl Terraformer {
        fn new() -> Self {
            Self {
                tier: 1,
                water: 0,
                minerals: 0,
                seeds: 0,
                energy: 0,
                lightning: false,
                dissipating: 0,
                active: false,
                slots: [None; CONTAINER_SIZE],
            }
        }

        fn tier(&self) -> i32 {
            self.tier
        }

        fn set_tier(&mut self, tier: i32) {
            self.tier = tier.clamp(1, 3);
            if self.water > self.max_water() {
                self.water = self.max_water();
            }
        }

        fn cycle_tier(&mut self) {
            let next = (self.tier % 3) + 1;
            self.set_tier(next);
        }

        fn radius(&self) -> i32 {
            match self.tier {
                2 => 48,
                3 => 80,
                _ => 24,
            }
        }

        fn max_energy(&self) -> i64 {
            match self.tier {
                2 => 500_000,
                3 => 1_000_000,
                _ => 250_000,
            }
        }

        fn max_water(&self) -> i32 {
            match self.tier {
                2 => 100_000,
                3 => 200_000,
                _ => 50_000,
            }
        }

        fn energy_cost_per_tick(&self) -> i32 {
            match self.tier {
                2 => 100,
                3 => 250,
                _ => 40,
            }
        }

        fn water_cost_per_tick(&self) -> i32 {
            match self.tier {
                2 => 4,
                3 => 8,
                _ => 2,
            }
        }

        fn conversions_per_tick(&self) -> i32 {
            match self.tier {
                2 => 2,
                3 => 4,
                _ => 1,
            }
        }

        fn water_amount(&self) -> i32 {
            self.water
        }

        fn set_water_amount(&mut self, amount: i32) {
            self.water = amount.clamp(0, self.max_water());
        }

        fn add_water(&mut self, amount: i32) -> i32 {
            if amount <= 0 {
                return 0;
            }
            let space = self.max_water() - self.water;
            let accepted = amount.min(space);
            self.water += accepted;
            accepted
        }

        fn add_mineral_units(&mut self, units: i32) {
            if units > 0 {
                self.minerals += units;
            }
        }

        fn add_seed_units(&mut self, units: i32) {
            if units > 0 {
                self.seeds += units;
            }
        }

        fn is_active(&self) -> bool {
            self.active
        }

        fn is_lightning_enabled(&self) -> bool {
            self.lightning
        }

        fn set_lightning_enabled(&mut self, enabled: bool) {
            self.lightning = enabled;
        }

        fn toggle_lightning(&mut self) {
            self.set_lightning_enabled(!self.lightning);
        }

        fn is_dissipating(&self) -> bool {
            self.dissipating > 0
        }

        fn dissipating_ticks(&self) -> i32 {
            self.dissipating
        }

        fn set_dissipating_ticks(&mut self, ticks: i32) {
            self.dissipating = ticks;
        }

        fn slots_for_face(face: Face) -> &'static [usize] {
            match face {
                Face::Up => &SLOTS_TOP,
                Face::Down => &SLOTS_BOTTOM,
                Face::North => &SLOTS_SIDES,
            }
        }

        fn can_take_item_through_face(&self, slot: usize) -> bool {
            slot == SLOT_WATER_OUT
        }

        fn can_place_item_through_face(&self, slot: usize, stack: Option<&str>) -> bool {
            let Some(id) = stack else {
                return false;
            };
            match slot {
                SLOT_WATER_IN => is_water_input(id),
                SLOT_MINERAL => is_mineral(id),
                SLOT_SEEDS => is_seed(id),
                SLOT_SAPLINGS => is_sapling(id),
                SLOT_FUEL => is_fuel(id),
                SLOT_UPGRADE => is_upgrade(id),
                _ => false,
            }
        }

        fn setup_tier(&mut self, target: i32) {
            self.set_tier(target);
            self.energy = self.max_energy();
            self.water = self.max_water();
            self.minerals = 1024;
            self.seeds = 512;
            self.slots[SLOT_WATER_IN] = Some("minecraft:water_bucket");
            self.slots[SLOT_WATER_OUT] = None;
            self.slots[SLOT_MINERAL] = Some("sandstorm:mineral_salt");
            self.slots[SLOT_SEEDS] = Some("sandstorm:xeno_grass_seeds");
            self.slots[SLOT_SAPLINGS] = Some("minecraft:oak_sapling");
            self.slots[SLOT_FUEL] = Some("minecraft:redstone_block");
            self.slots[SLOT_UPGRADE] = if target >= 3 {
                Some("sandstorm:quantum_mind_matrix")
            } else if target >= 2 {
                Some("sandstorm:circuit_board")
            } else {
                None
            };
        }

        fn data_count(&self) -> usize {
            DATA_COUNT
        }

        fn data_get(&self, index: usize) -> i32 {
            match index {
                DATA_TIER => self.tier,
                DATA_LIGHTNING => self.lightning as i32,
                _ => 0,
            }
        }

        fn data_set(&mut self, index: usize, value: i32) {
            match index {
                DATA_TIER => self.set_tier(value),
                DATA_LIGHTNING => self.set_lightning_enabled(value == 1),
                _ => {}
            }
        }
    }

    fn is_water_input(id: &str) -> bool {
        matches!(
            id,
            "minecraft:water_bucket"
                | "sandstorm:potable_water_bottle"
                | "sandstorm:brackish_water_bottle"
                | "minecraft:potion"
        )
    }

    fn is_mineral(id: &str) -> bool {
        matches!(id, "sandstorm:mineral_salt" | "minecraft:bone_meal" | "sandstorm:raw_lithium_salts")
    }

    fn is_seed(id: &str) -> bool {
        matches!(
            id,
            "minecraft:wheat_seeds"
                | "minecraft:beetroot_seeds"
                | "minecraft:melon_seeds"
                | "minecraft:pumpkin_seeds"
                | "minecraft:torchflower_seeds"
                | "minecraft:pitcher_pod"
                | "sandstorm:xeno_grass_seeds"
                | "sandstorm:ancient_seed"
        )
    }

    fn is_sapling(id: &str) -> bool {
        matches!(
            id,
            "minecraft:mangrove_propagule"
                | "minecraft:oak_sapling"
                | "minecraft:spruce_sapling"
                | "minecraft:birch_sapling"
                | "minecraft:jungle_sapling"
                | "minecraft:acacia_sapling"
                | "minecraft:dark_oak_sapling"
                | "minecraft:cherry_sapling"
                | "minecraft:azalea"
                | "minecraft:flowering_azalea"
                | "minecraft:bamboo_sapling"
        )
    }

    fn is_fuel(id: &str) -> bool {
        matches!(id, "sandstorm:electric_component" | "minecraft:redstone" | "minecraft:redstone_block")
    }

    fn is_upgrade(id: &str) -> bool {
        matches!(
            id,
            "sandstorm:circuit_board"
                | "sandstorm:tech_disc"
                | "sandstorm:quantum_mind_matrix"
                | "sandstorm:superconductor_toroid"
        )
    }

    fn is_arid_block(id: &str) -> bool {
        matches!(
            id,
            "minecraft:sand"
                | "minecraft:red_sand"
                | "minecraft:sandstone"
                | "minecraft:smooth_sandstone"
                | "minecraft:cut_sandstone"
                | "minecraft:red_sandstone"
                | "minecraft:suspicious_sand"
                | "sandstorm:salinized_sand"
        )
    }

    fn is_dirt_block(id: &str) -> bool {
        matches!(id, "minecraft:dirt" | "minecraft:coarse_dirt" | "minecraft:rooted_dirt")
    }

    fn is_grass_block(id: &str) -> bool {
        id == "minecraft:grass_block"
    }

    #[test]
    fn should_initialize_with_default_tier1_specifications() {
        let terraformer = Terraformer::new();

        assert_eq!(terraformer.tier(), 1);
        assert_eq!(terraformer.radius(), 24);
        assert_eq!(terraformer.max_energy(), 250000);
        assert_eq!(terraformer.max_water(), 50000);
        assert_eq!(terraformer.energy_cost_per_tick(), 40);
        assert_eq!(terraformer.water_cost_per_tick(), 2);
        assert_eq!(terraformer.conversions_per_tick(), 1);
        assert_eq!(terraformer.slots.len(), 7);
        assert!(!terraformer.is_active());
    }

    #[test]
    fn should_update_specifications_across_tiers() {
        let mut terraformer = Terraformer::new();

        terraformer.set_tier(2);
        assert_eq!(terraformer.tier(), 2);
        assert_eq!(terraformer.radius(), 48);
        assert_eq!(terraformer.max_energy(), 500000);
        assert_eq!(terraformer.max_water(), 100000);
        assert_eq!(terraformer.energy_cost_per_tick(), 100);
        assert_eq!(terraformer.water_cost_per_tick(), 4);
        assert_eq!(terraformer.conversions_per_tick(), 2);

        terraformer.set_tier(3);
        assert_eq!(terraformer.tier(), 3);
        assert_eq!(terraformer.radius(), 80);
        assert_eq!(terraformer.max_energy(), 1000000);
        assert_eq!(terraformer.max_water(), 200000);
        assert_eq!(terraformer.energy_cost_per_tick(), 250);
        assert_eq!(terraformer.water_cost_per_tick(), 8);
        assert_eq!(terraformer.conversions_per_tick(), 4);

        terraformer.cycle_tier();
        assert_eq!(terraformer.tier(), 1);
    }

    #[test]
    fn should_manage_water_and_resource_buffers() {
        let mut terraformer = Terraformer::new();

        assert_eq!(terraformer.add_water(10000), 10000);
        assert_eq!(terraformer.water_amount(), 10000);

        assert_eq!(terraformer.add_water(100000), 40000);
        assert_eq!(terraformer.water_amount(), 50000);

        terraformer.set_water_amount(25000);
        assert_eq!(terraformer.water_amount(), 25000);

        terraformer.add_mineral_units(150);
        assert_eq!(terraformer.minerals, 150);

        terraformer.add_seed_units(75);
        assert_eq!(terraformer.seeds, 75);
    }

    #[test]
    fn should_configure_slots_and_automation_faces() {
        let terraformer = Terraformer::new();

        let top_slots = Terraformer::slots_for_face(Face::Up);
        assert_eq!(top_slots.len(), 5);
        assert_eq!(top_slots[0], SLOT_WATER_IN);

        let bottom_slots = Terraformer::slots_for_face(Face::Down);
        assert_eq!(bottom_slots.len(), 1);
        assert_eq!(bottom_slots[0], SLOT_WATER_OUT);

        let side_slots = Terraformer::slots_for_face(Face::North);
        assert_eq!(side_slots.len(), 5);

        assert!(terraformer.can_take_item_through_face(SLOT_WATER_OUT));
        assert!(!terraformer.can_take_item_through_face(SLOT_WATER_IN));
        assert!(!terraformer.can_place_item_through_face(SLOT_WATER_OUT, Some("minecraft:water_bucket")));
    }

    #[test]
    fn should_correctly_identify_arid_and_transformable_blocks() {
        assert!(is_arid_block("minecraft:sand"));
        assert!(is_arid_block("minecraft:red_sand"));
        assert!(is_arid_block("minecraft:suspicious_sand"));
        assert!(is_arid_block("minecraft:sandstone"));
        assert!(is_arid_block("minecraft:smooth_sandstone"));
        assert!(is_arid_block("minecraft:red_sandstone"));

        assert!(!is_arid_block("minecraft:dirt"));
        assert!(!is_arid_block("minecraft:grass_block"));
        assert!(!is_arid_block("minecraft:stone"));

        assert!(is_dirt_block("minecraft:dirt"));
        assert!(is_dirt_block("minecraft:coarse_dirt"));
        assert!(is_dirt_block("minecraft:rooted_dirt"));

        assert!(is_grass_block("minecraft:grass_block"));
    }

    #[test]
    fn should_recognize_valid_seeds_and_saplings() {
        assert!(is_seed("minecraft:wheat_seeds"));
        assert!(is_seed("minecraft:beetroot_seeds"));
        assert!(is_seed("minecraft:pumpkin_seeds"));
        assert!(!is_seed("minecraft:dirt"));

        assert!(is_sapling("minecraft:oak_sapling"));
        assert!(is_sapling("minecraft:acacia_sapling"));
        assert!(is_sapling("minecraft:mangrove_propagule"));
        assert!(!is_sapling("minecraft:stick"));
    }

    #[test]
    fn should_manage_lightning_and_dissipation() {
        let mut terraformer = Terraformer::new();

        assert!(!terraformer.is_lightning_enabled());
        terraformer.set_lightning_enabled(true);
        assert!(terraformer.is_lightning_enabled());
        terraformer.toggle_lightning();
        assert!(!terraformer.is_lightning_enabled());

        assert_eq!(DISSIPATION_DURATION, 300);
        assert!(!terraformer.is_dissipating());
        assert_eq!(terraformer.dissipating_ticks(), 0);

        terraformer.set_dissipating_ticks(150);
        assert!(terraformer.is_dissipating());
        assert_eq!(terraformer.dissipating_ticks(), 150);
    }

    #[test]
    fn should_validate_item_placement_rules_across_faces() {
        let terraformer = Terraformer::new();

        assert!(terraformer.can_place_item_through_face(SLOT_WATER_IN, Some("minecraft:water_bucket")));
        assert!(terraformer.can_place_item_through_face(SLOT_WATER_IN, Some("sandstorm:potable_water_bottle")));
        assert!(terraformer.can_place_item_through_face(SLOT_WATER_IN, Some("sandstorm:brackish_water_bottle")));
        assert!(terraformer.can_place_item_through_face(SLOT_WATER_IN, Some("minecraft:potion")));
        assert!(!terraformer.can_place_item_through_face(SLOT_WATER_IN, Some("minecraft:dirt")));

        assert!(terraformer.can_place_item_through_face(SLOT_MINERAL, Some("sandstorm:mineral_salt")));
        assert!(terraformer.can_place_item_through_face(SLOT_MINERAL, Some("minecraft:bone_meal")));
        assert!(terraformer.can_place_item_through_face(SLOT_MINERAL, Some("sandstorm:raw_lithium_salts")));
        assert!(!terraformer.can_place_item_through_face(SLOT_MINERAL, Some("minecraft:stick")));

        assert!(terraformer.can_place_item_through_face(SLOT_SEEDS, Some("minecraft:wheat_seeds")));
        assert!(!terraformer.can_place_item_through_face(SLOT_SEEDS, Some("minecraft:iron_ingot")));

        assert!(terraformer.can_place_item_through_face(SLOT_SAPLINGS, Some("minecraft:oak_sapling")));
        assert!(!terraformer.can_place_item_through_face(SLOT_SAPLINGS, Some("minecraft:diamond")));

        assert!(terraformer.can_place_item_through_face(SLOT_FUEL, Some("sandstorm:electric_component")));
        assert!(terraformer.can_place_item_through_face(SLOT_FUEL, Some("minecraft:redstone")));
        assert!(terraformer.can_place_item_through_face(SLOT_FUEL, Some("minecraft:redstone_block")));
        assert!(!terraformer.can_place_item_through_face(SLOT_FUEL, Some("minecraft:coal")));

        assert!(terraformer.can_place_item_through_face(SLOT_UPGRADE, Some("sandstorm:circuit_board")));
        assert!(terraformer.can_place_item_through_face(SLOT_UPGRADE, Some("sandstorm:tech_disc")));
        assert!(terraformer.can_place_item_through_face(SLOT_UPGRADE, Some("sandstorm:quantum_mind_matrix")));
        assert!(terraformer.can_place_item_through_face(SLOT_UPGRADE, Some("sandstorm:superconductor_toroid")));
        assert!(!terraformer.can_place_item_through_face(SLOT_UPGRADE, Some("minecraft:nether_star")));
    }

    #[test]
    fn should_sync_container_data_correctly() {
        let mut terraformer = Terraformer::new();

        assert_eq!(terraformer.data_count(), 16);

        assert_eq!(terraformer.data_get(11), 1);
        terraformer.data_set(11, 2);
        assert_eq!(terraformer.tier(), 2);
        assert_eq!(terraformer.data_get(11), 2);

        assert_eq!(terraformer.data_get(13), 0);
        terraformer.data_set(13, 1);
        assert!(terraformer.is_lightning_enabled());
        assert_eq!(terraformer.data_get(13), 1);
    }

    #[test]
    fn should_setup_tier_with_appropriate_resources() {
        let mut terraformer = Terraformer::new();

        terraformer.setup_tier(3);
        assert_eq!(terraformer.tier(), 3);
        assert_eq!(terraformer.energy, terraformer.max_energy());
        assert_eq!(terraformer.water_amount(), terraformer.max_water());
        assert_eq!(terraformer.minerals, 1024);
        assert_eq!(terraformer.seeds, 512);
        assert_eq!(terraformer.slots[SLOT_UPGRADE], Some("sandstorm:quantum_mind_matrix"));
        assert_eq!(terraformer.slots[SLOT_MINERAL], Some("sandstorm:mineral_salt"));
        assert_eq!(terraformer.slots[SLOT_SAPLINGS], Some("minecraft:oak_sapling"));
    }
}
