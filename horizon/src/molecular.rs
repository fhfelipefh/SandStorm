pub const SLOT_TARGET: usize = 0;
pub const SLOT_MODULE_1: usize = 1;
pub const SLOT_MODULE_2: usize = 2;
pub const SLOT_MODULE_3: usize = 3;
pub const SLOT_NANOCOATING: usize = 4;
pub const SLOT_BATTERY: usize = 5;
pub const SLOT_OUTPUT: usize = 6;
pub const SLOT_COUNT: usize = 7;
pub const MAX_PROGRESS: i32 = 50;
pub const ENERGY_COST_PER_TICK: i64 = 10;
pub const MIN_ENERGY_TO_START: i64 = 500;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ModuleSlotType {
    Overclock,
    Nanocoating,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Category {
    Weapon,
    Tool,
    Armor,
    Boots,
    Universal,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct UpgradeType {
    pub id: &'static str,
    pub category: Category,
    pub slot_type: ModuleSlotType,
    pub enchantment: &'static str,
    pub level: i32,
}

const fn upgrade(id: &'static str, category: Category, slot_type: ModuleSlotType, enchantment: &'static str, level: i32) -> UpgradeType {
    UpgradeType { id, category, slot_type, enchantment, level }
}

pub const UPGRADES: [UpgradeType; 12] = [
    upgrade("vibro_resonator_module", Category::Weapon, ModuleSlotType::Overclock, "minecraft:sharpness", 3),
    upgrade("thermal_plasma_emitter", Category::Weapon, ModuleSlotType::Overclock, "minecraft:fire_aspect", 2),
    upgrade("kinetic_focus_module", Category::Weapon, ModuleSlotType::Overclock, "minecraft:knockback", 2),
    upgrade("cavitation_frequency_core", Category::Tool, ModuleSlotType::Overclock, "minecraft:efficiency", 4),
    upgrade("atomic_phase_disrupter", Category::Tool, ModuleSlotType::Overclock, "minecraft:silk_touch", 1),
    upgrade("spectrometric_sifter", Category::Tool, ModuleSlotType::Overclock, "minecraft:fortune", 3),
    upgrade("self_healing_nanite_matrix", Category::Universal, ModuleSlotType::Nanocoating, "minecraft:mending", 1),
    upgrade("titanium_lattice_coating", Category::Universal, ModuleSlotType::Nanocoating, "minecraft:unbreaking", 3),
    upgrade("ballistic_dampener_mesh", Category::Armor, ModuleSlotType::Overclock, "minecraft:protection", 4),
    upgrade("ablative_thermal_plating", Category::Armor, ModuleSlotType::Overclock, "minecraft:fire_protection", 4),
    upgrade("pneumatic_fall_dampers", Category::Boots, ModuleSlotType::Overclock, "minecraft:feather_falling", 4),
    upgrade("reactive_shock_plating", Category::Armor, ModuleSlotType::Overclock, "minecraft:thorns", 3),
];

pub fn upgrade_for_item(item: &str) -> Option<&'static UpgradeType> {
    let path = item.strip_prefix("sandstorm:")?;
    UPGRADES.iter().find(|upgrade| upgrade.id == path)
}

fn path_of(item: &str) -> &str {
    item.split_once(':').map_or(item, |(_, path)| path)
}

fn is_sandstorm_weapon(item: &str) -> bool {
    matches!(
        item,
        "sandstorm:vibro_crysknife" | "sandstorm:plasma_rifle" | "sandstorm:heavy_plasma_cannon" | "sandstorm:sonic_cannon"
    )
}

fn is_space_suit(item: &str) -> bool {
    item.starts_with("sandstorm:space_suit_")
}

fn is_sword(path: &str) -> bool {
    path.ends_with("_sword")
}

fn is_tool(path: &str) -> bool {
    ["_pickaxe", "_axe", "_shovel", "_hoe"].iter().any(|suffix| path.ends_with(suffix))
}

fn is_armor_piece(path: &str) -> bool {
    ["_helmet", "_chestplate", "_leggings", "_boots"].iter().any(|suffix| path.ends_with(suffix))
}

impl Category {
    pub fn is_applicable_to(self, item: Option<&str>, damageable: bool) -> bool {
        let Some(item) = item else { return false };
        let path = path_of(item);
        match self {
            Category::Weapon => is_sandstorm_weapon(item) || is_sword(path),
            Category::Tool => is_tool(path),
            Category::Armor => is_space_suit(item) || is_armor_piece(path),
            Category::Boots => item == "sandstorm:space_suit_boots" || path.ends_with("_boots"),
            Category::Universal => {
                damageable
                    || is_space_suit(item)
                    || is_sandstorm_weapon(item)
                    || is_sword(path)
                    || is_tool(path)
                    || is_armor_piece(path)
            }
        }
    }
}

pub fn can_place_through_face(slot: usize, item: &str, fuel_energy: i64) -> bool {
    match slot {
        SLOT_OUTPUT => false,
        SLOT_BATTERY => fuel_energy > 0,
        SLOT_MODULE_1..=SLOT_MODULE_3 => {
            upgrade_for_item(item).is_some_and(|upgrade| upgrade.slot_type == ModuleSlotType::Overclock)
        }
        SLOT_NANOCOATING => {
            upgrade_for_item(item).is_some_and(|upgrade| upgrade.slot_type == ModuleSlotType::Nanocoating)
        }
        _ => true,
    }
}

pub fn can_take_through_face(slot: usize) -> bool {
    slot == SLOT_OUTPUT
}

pub fn can_process(target: Option<&str>, damageable: bool, output_empty: bool, energy: i64, modules: &[Option<&str>; 4]) -> bool {
    if target.is_none() || !output_empty || energy < MIN_ENERGY_TO_START {
        return false;
    }
    modules.iter().flatten().any(|module| {
        upgrade_for_item(module).is_some_and(|upgrade| upgrade.category.is_applicable_to(target, damageable))
    })
}

pub fn applied_upgrades(target: Option<&str>, damageable: bool, modules: &[Option<&str>; 4]) -> Vec<(usize, &'static UpgradeType)> {
    modules
        .iter()
        .enumerate()
        .filter_map(|(offset, module)| {
            let upgrade = upgrade_for_item((*module)?)?;
            upgrade.category.is_applicable_to(target, damageable).then_some((SLOT_MODULE_1 + offset, upgrade))
        })
        .collect()
}

#[cfg(test)]
mod molecular_modifier_rules {
    use super::*;

    #[test]
    fn upgrade_table_matches_java() {
        assert_eq!(UPGRADES.len(), 12);
        let sharpness = upgrade_for_item("sandstorm:vibro_resonator_module").unwrap();
        assert_eq!((sharpness.category, sharpness.enchantment, sharpness.level), (Category::Weapon, "minecraft:sharpness", 3));
        let overclock = UPGRADES.iter().filter(|u| u.slot_type == ModuleSlotType::Overclock).count();
        assert_eq!(overclock, 10);
        assert!(upgrade_for_item("minecraft:stick").is_none());
    }

    #[test]
    fn categories_recognize_the_expected_items() {
        assert!(Category::Weapon.is_applicable_to(Some("minecraft:diamond_sword"), true));
        assert!(Category::Weapon.is_applicable_to(Some("sandstorm:plasma_rifle"), false));
        assert!(!Category::Weapon.is_applicable_to(Some("minecraft:diamond_pickaxe"), true));
        assert!(Category::Tool.is_applicable_to(Some("minecraft:iron_axe"), true));
        assert!(Category::Armor.is_applicable_to(Some("sandstorm:space_suit_helmet"), false));
        assert!(Category::Boots.is_applicable_to(Some("minecraft:iron_boots"), true));
        assert!(!Category::Boots.is_applicable_to(Some("minecraft:iron_helmet"), true));
        assert!(Category::Universal.is_applicable_to(Some("minecraft:bow"), true));
        assert!(!Category::Universal.is_applicable_to(Some("minecraft:dirt"), false));
        assert!(!Category::Universal.is_applicable_to(None, true));
    }

    #[test]
    fn face_rules_follow_the_slot_types() {
        assert!(!can_place_through_face(SLOT_OUTPUT, "minecraft:dirt", 0));
        assert!(can_place_through_face(SLOT_BATTERY, "minecraft:coal", 800));
        assert!(!can_place_through_face(SLOT_BATTERY, "minecraft:dirt", 0));
        assert!(can_place_through_face(SLOT_MODULE_2, "sandstorm:vibro_resonator_module", 0));
        assert!(!can_place_through_face(SLOT_MODULE_2, "sandstorm:titanium_lattice_coating", 0));
        assert!(can_place_through_face(SLOT_NANOCOATING, "sandstorm:titanium_lattice_coating", 0));
        assert!(!can_place_through_face(SLOT_NANOCOATING, "sandstorm:vibro_resonator_module", 0));
        assert!(can_place_through_face(SLOT_TARGET, "minecraft:dirt", 0));
        assert!(can_take_through_face(SLOT_OUTPUT));
        assert!(!can_take_through_face(SLOT_TARGET));
    }

    #[test]
    fn processing_needs_target_energy_empty_output_and_an_applicable_module() {
        let sharp = Some("sandstorm:vibro_resonator_module");
        let sword = Some("minecraft:iron_sword");
        let modules = [sharp, None, None, None];
        assert!(can_process(sword, true, true, 500, &modules));
        assert!(!can_process(sword, true, true, 499, &modules));
        assert!(!can_process(sword, true, false, 500, &modules));
        assert!(!can_process(None, true, true, 500, &modules));
        assert!(!can_process(Some("minecraft:iron_pickaxe"), true, true, 500, &modules));
        assert!(!can_process(sword, true, true, 500, &[None, None, None, None]));
    }

    #[test]
    fn only_applicable_modules_are_applied_and_consumed() {
        let modules = [
            Some("sandstorm:vibro_resonator_module"),
            Some("sandstorm:cavitation_frequency_core"),
            None,
            Some("sandstorm:titanium_lattice_coating"),
        ];
        let applied = applied_upgrades(Some("minecraft:iron_sword"), true, &modules);
        let slots: Vec<usize> = applied.iter().map(|(slot, _)| *slot).collect();
        assert_eq!(slots, vec![SLOT_MODULE_1, SLOT_NANOCOATING]);
    }
}
