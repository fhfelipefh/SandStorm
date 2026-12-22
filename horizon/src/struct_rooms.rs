use crate::loot::Stack;
use std::collections::HashMap;
use std::sync::OnceLock;

const DATA: &str = include_str!("struct_rooms.txt");
pub const SIZE: i32 = 7;

#[derive(Default)]
pub struct Variant {
    pub cells: Vec<([i32; 3], usize)>,
    pub chests: Vec<([i32; 3], Vec<(i32, Stack)>)>,
    pub mobs: Vec<(&'static str, [f64; 3])>,
}

pub struct Room {
    pub weight: i32,
    pub unique: bool,
    pub sockets: [&'static str; 4],
    pub template: Option<&'static str>,
    pub variants: Vec<Variant>,
}

pub struct Rooms {
    palette: Vec<[&'static str; 4]>,
    pub rooms: HashMap<&'static str, Room>,
}

impl Rooms {
    pub fn state(&self, index: usize, steps: i32) -> &'static str {
        self.palette[index][steps.rem_euclid(4) as usize]
    }
}

const FACINGS: [&str; 4] = ["north", "east", "south", "west"];

fn rotate_direction(name: &str, steps: usize) -> &str {
    FACINGS.iter().position(|f| *f == name).map_or(name, |i| FACINGS[(i + steps) % 4])
}

pub fn rotate_state(state: &str, steps: usize) -> String {
    let Some((block, rest)) = state.split_once('[') else {
        return state.to_string();
    };
    let mut properties: Vec<(String, String)> = rest
        .trim_end_matches(']')
        .split(',')
        .filter_map(|p| p.split_once('='))
        .map(|(k, v)| match k {
            "facing" => (k.to_string(), rotate_direction(v, steps).to_string()),
            _ => (rotate_direction(k, steps).to_string(), v.to_string()),
        })
        .collect();
    properties.sort();
    let joined: Vec<String> = properties.iter().map(|(k, v)| format!("{k}={v}")).collect();
    format!("{block}[{}]", joined.join(","))
}

fn base36(text: &str) -> usize {
    usize::from_str_radix(text, 36).unwrap_or(0)
}

fn position(parts: &mut std::str::Split<'static, char>) -> [i32; 3] {
    let mut next = || parts.next().and_then(|v| v.parse().ok()).unwrap_or(0);
    [next(), next(), next()]
}

fn decode_cells(body: &'static str) -> Vec<([i32; 3], usize)> {
    let mut cells = Vec::new();
    let mut at = 0;
    for run in body.split(' ') {
        let (value, length) = run.split_once(':').map_or((run, 1), |(v, n)| (v, base36(n)));
        for _ in 0..length {
            if value != "." {
                let y = at / (SIZE * SIZE) - 8;
                let z = (at / SIZE) % SIZE;
                cells.push(([at % SIZE, y, z], base36(value)));
            }
            at += 1;
        }
    }
    cells
}

fn parse() -> Rooms {
    let mut palette = Vec::new();
    let mut rooms: HashMap<&'static str, Room> = HashMap::new();
    let mut current = "";
    for line in DATA.lines() {
        let Some((tag, body)) = line.split_once(' ') else { continue };
        match tag {
            "P" => {
                palette = body
                    .split(' ')
                    .map(|state| std::array::from_fn(|steps| &*Box::leak(rotate_state(state, steps).into_boxed_str())))
                    .collect();
            }
            "C" => {
                let parts: Vec<&'static str> = body.split(' ').collect();
                current = parts[0];
                let room = Room {
                    weight: parts[1].parse().unwrap_or(1),
                    unique: parts[2] == "true",
                    sockets: [parts[3], parts[4], parts[5], parts[6]],
                    template: None,
                    variants: Vec::new(),
                };
                rooms.insert(current, room);
            }
            "T" => {
                if let Some(room) = rooms.get_mut(current) {
                    room.template = Some(body);
                }
            }
            "V" => {
                if let Some(room) = rooms.get_mut(current) {
                    room.variants.push(Variant { cells: decode_cells(body), ..Variant::default() });
                }
            }
            _ => {
                let Some(variant) = rooms.get_mut(current).and_then(|room| room.variants.last_mut()) else { continue };
                let mut parts = body.split(' ');
                if tag == "I" {
                    let pos = position(&mut parts);
                    let items = parts
                        .filter_map(|entry| {
                            let (slot, rest) = entry.split_once('=')?;
                            let (id, count) = rest.split_once('*')?;
                            Some((slot.parse().ok()?, Stack { id, count: count.parse().ok()? }))
                        })
                        .collect();
                    variant.chests.push((pos, items));
                } else if tag == "E" {
                    let id = parts.next().unwrap_or("");
                    let mut next = || parts.next().and_then(|v| v.parse().ok()).unwrap_or(0.0);
                    variant.mobs.push((id, [next(), next(), next()]));
                }
            }
        }
    }
    Rooms { palette, rooms }
}

pub fn rooms() -> &'static Rooms {
    static ROOMS: OnceLock<Rooms> = OnceLock::new();
    ROOMS.get_or_init(parse)
}

#[cfg(test)]
mod struct_rooms_rules {
    use super::*;
    use crate::wfc::{DungeonComponent, DungeonDirection, DungeonSocket};

    fn all_components() -> Vec<DungeonComponent> {
        let mut all = crate::bunker_catalog::components();
        all.extend(crate::military_lab_catalog::components());
        all.extend(crate::cryo_vault_catalog::components());
        all.extend(crate::excavation_hive_catalog::components());
        all.extend(crate::millennial_repository_catalog::components());
        all.extend(crate::petra_catalog::components());
        all
    }

    fn name(socket: DungeonSocket) -> &'static str {
        match socket {
            DungeonSocket::Wall => "WALL",
            DungeonSocket::Corridor => "CORRIDOR",
            DungeonSocket::Door => "DOOR",
            DungeonSocket::Solid => "SOLID",
            DungeonSocket::VaultDoor => "VAULT_DOOR",
            DungeonSocket::VaultInterior => "VAULT_INTERIOR",
        }
    }

    #[test]
    fn every_catalog_component_has_java_room_data_with_the_same_sockets() {
        for component in all_components() {
            let room = rooms().rooms.get(component.id).unwrap_or_else(|| panic!("missing {}", component.id));
            assert_eq!(room.weight, component.weight, "{}", component.id);
            assert_eq!(room.unique, component.unique, "{}", component.id);
            for direction in DungeonDirection::ALL {
                assert_eq!(room.sockets[direction.index() as usize], name(component.socket(direction)), "{}", component.id);
            }
            assert!(room.template.is_some() || !room.variants.is_empty(), "{}", component.id);
        }
    }

    #[test]
    fn template_rooms_ship_their_structure_files() {
        for room in rooms().rooms.values() {
            if let Some(template) = room.template {
                let path = template.trim_start_matches("sandstorm:");
                let file = format!("{}/data/sandstorm/structure/{path}.nbt", env!("CARGO_MANIFEST_DIR"));
                assert!(std::path::Path::new(&file).exists(), "{file}");
            }
        }
    }

    #[test]
    fn rooms_carry_furniture_and_loot() {
        let dead_end = &rooms().rooms["excavation_collapsed_dead_end"];
        assert!(dead_end.variants.iter().all(|v| !v.cells.is_empty()));
        let chests: usize = rooms().rooms.values().flat_map(|r| &r.variants).map(|v| v.chests.len()).sum();
        assert!(chests > 20);
    }

    #[test]
    fn rotation_turns_facing_and_connections() {
        assert_eq!(rotate_state("minecraft:chest[facing=north]", 1), "minecraft:chest[facing=east]");
        assert_eq!(rotate_state("a:b[east=false,north=true]", 1), "a:b[east=true,south=false]");
        assert_eq!(rotate_state("a:b[rust=2]", 3), "a:b[rust=2]");
    }
}
