use crate::wfc::DungeonComponent;
use crate::wfc::DungeonSocket::{self, Corridor as C, Solid, VaultDoor, VaultInterior, Wall as W};

const fn comp(id: &'static str, weight: i32, unique: bool, sockets: [DungeonSocket; 4]) -> DungeonComponent {
    DungeonComponent { id, weight, unique, sockets }
}

pub fn entrance() -> DungeonComponent {
    comp("bunker_entrance", 1, true, [W, W, C, W])
}

pub fn components() -> Vec<DungeonComponent> {
    vec![
        entrance(),
        comp("bunker_corridor_straight", 25, false, [C, W, C, W]),
        comp("bunker_corridor_corner", 18, false, [C, C, W, W]),
        comp("bunker_corridor_t_junction", 14, false, [C, C, W, C]),
        comp("bunker_corridor_crossroad", 8, false, [C, C, C, C]),
        comp("bunker_dead_end", 12, false, [C, W, W, W]),
        comp("bunker_data_core_vault", 4, true, [C, W, W, W]),
        comp("bunker_energy_chamber", 4, true, [C, W, W, W]),
        comp("bunker_server_archive", 8, false, [C, W, C, W]),
        comp("bunker_sludge_corridor", 12, false, [C, W, C, W]),
        comp("bunker_waste_storage_depot", 5, false, [C, W, W, W]),
        comp("bunker_sentinel_workshop", 5, false, [C, W, W, W]),
        comp("bunker_vault_gate_corridor", 3, true, [C, W, VaultDoor, W]),
        comp("bunker_armored_vault_chamber", 3, true, [VaultInterior, W, W, W]),
        comp("bunker_solid_rock", 5, false, [Solid, Solid, Solid, Solid]),
    ]
}

#[cfg(test)]
mod ancient_bunker_catalog_rules {
    use super::*;

    #[test]
    fn catalog_has_fifteen_components_and_one_entrance() {
        let all = components();
        assert_eq!(all.len(), 15);
        assert_eq!(all.iter().filter(|c| c.id == "bunker_entrance").count(), 1);
    }

    #[test]
    fn unique_components_are_the_rare_ones() {
        let unique: Vec<_> = components().into_iter().filter(|c| c.unique).map(|c| c.id).collect();
        assert!(unique.contains(&"bunker_data_core_vault"));
        assert!(!unique.contains(&"bunker_corridor_straight"));
    }
}
