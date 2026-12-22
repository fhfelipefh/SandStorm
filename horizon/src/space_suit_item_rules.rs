#[cfg(test)]
mod space_suit_item_rules {
    const BASE_DURABILITY_FACTOR: i32 = 25;

    #[derive(Clone, Copy, PartialEq, Eq, Debug)]
    enum Rarity {
        Common,
        Uncommon,
    }

    const SUIT_RARITY: Rarity = Rarity::Uncommon;

    #[derive(Clone, Copy)]
    enum ArmorType {
        Helmet,
        Chestplate,
        Leggings,
        Boots,
    }

    impl ArmorType {
        fn durability_multiplier(self) -> i32 {
            match self {
                ArmorType::Helmet => 11,
                ArmorType::Chestplate => 16,
                ArmorType::Leggings => 15,
                ArmorType::Boots => 13,
            }
        }

        fn get_durability(self, factor: i32) -> i32 {
            self.durability_multiplier() * factor
        }
    }

    #[test]
    fn should_define_space_suit_constants_and_durability() {
        assert_eq!(25, BASE_DURABILITY_FACTOR);
        assert_eq!(Rarity::Uncommon, SUIT_RARITY);

        let helmet_durability = ArmorType::Helmet.get_durability(BASE_DURABILITY_FACTOR);
        let chestplate_durability = ArmorType::Chestplate.get_durability(BASE_DURABILITY_FACTOR);
        let leggings_durability = ArmorType::Leggings.get_durability(BASE_DURABILITY_FACTOR);
        let boots_durability = ArmorType::Boots.get_durability(BASE_DURABILITY_FACTOR);

        assert!(chestplate_durability > helmet_durability);
        assert!(leggings_durability > boots_durability);
        assert!(helmet_durability > 0);
        assert!(boots_durability > 0);
    }
}
