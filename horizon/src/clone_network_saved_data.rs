use std::collections::HashMap;

pub type BlockPos = (i32, i32, i32);

pub const UNASSIGNED_OWNER: u128 = 0;
const DEFAULT_POD_NAME: &str = "Sleeper Pod";

#[derive(Clone, Debug, PartialEq)]
pub struct ClonePodRecord {
    pub pos: BlockPos,
    pub dimension_id: String,
    pub name: String,
    pub has_clone: bool,
    pub last_seen: i64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct PlayerEntry {
    pub uuid: u128,
    pub pods: Vec<ClonePodRecord>,
}

#[derive(Default)]
pub struct CloneNetworkSavedData {
    player_pods: HashMap<u128, Vec<ClonePodRecord>>,
}

impl CloneNetworkSavedData {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn from_entries(entries: Vec<PlayerEntry>) -> Self {
        let mut data = Self::new();
        for entry in entries {
            data.player_pods.insert(entry.uuid, entry.pods);
        }
        data
    }

    pub fn get_entries(&self) -> Vec<PlayerEntry> {
        self.player_pods
            .iter()
            .map(|(uuid, pods)| PlayerEntry { uuid: *uuid, pods: pods.clone() })
            .collect()
    }

    pub fn register_pod(
        &mut self,
        owner: Option<u128>,
        pos: Option<BlockPos>,
        dimension_id: Option<&str>,
        name: Option<&str>,
        has_clone: bool,
        game_time: i64,
    ) {
        let (Some(owner), Some(pos), Some(dimension_id)) = (owner, pos, dimension_id) else {
            return;
        };
        for records in self.player_pods.values_mut() {
            records.retain(|r| !(r.pos == pos && r.dimension_id == dimension_id));
        }
        let name = match name {
            Some(n) if !n.trim().is_empty() => n.to_owned(),
            _ => DEFAULT_POD_NAME.to_owned(),
        };
        self.player_pods.entry(owner).or_default().push(ClonePodRecord {
            pos,
            dimension_id: dimension_id.to_owned(),
            name,
            has_clone,
            last_seen: game_time,
        });
    }

    pub fn unregister_pod(&mut self, pos: Option<BlockPos>, dimension_id: Option<&str>) {
        let (Some(pos), Some(dimension_id)) = (pos, dimension_id) else {
            return;
        };
        for records in self.player_pods.values_mut() {
            records.retain(|r| !(r.pos == pos && r.dimension_id == dimension_id));
        }
    }

    pub fn update_clone_status(
        &mut self,
        _owner: Option<u128>,
        pos: Option<BlockPos>,
        dimension_id: Option<&str>,
        has_clone: bool,
        game_time: i64,
    ) {
        let (Some(pos), Some(dimension_id)) = (pos, dimension_id) else {
            return;
        };
        for record in self.player_pods.values_mut().flatten() {
            if record.pos == pos && record.dimension_id == dimension_id {
                record.has_clone = has_clone;
                record.last_seen = game_time;
            }
        }
    }

    pub fn get_pods_for_player(&self, owner: Option<u128>) -> &[ClonePodRecord] {
        match owner.and_then(|o| self.player_pods.get(&o)) {
            Some(pods) => pods.as_slice(),
            None => &[],
        }
    }

    pub fn find_nearest_ready_pod(
        &self,
        owner: Option<u128>,
        reference_pos: Option<BlockPos>,
        dimension_id: Option<&str>,
    ) -> Option<&ClonePodRecord> {
        let (Some(reference_pos), Some(dimension_id)) = (reference_pos, dimension_id) else {
            return None;
        };
        if let Some(owner) = owner {
            if let Some(pod) = nearest_ready_in(self.player_pods.get(&owner), reference_pos, dimension_id) {
                return Some(pod);
            }
        }
        if let Some(pod) = nearest_ready_in(self.player_pods.get(&UNASSIGNED_OWNER), reference_pos, dimension_id) {
            return Some(pod);
        }
        let mut best: Option<&ClonePodRecord> = None;
        let mut best_dist = i64::MAX;
        for (uuid, records) in &self.player_pods {
            if Some(*uuid) == owner || *uuid == UNASSIGNED_OWNER {
                continue;
            }
            for record in records.iter().filter(|r| r.has_clone && r.dimension_id == dimension_id) {
                let dist = dist_sq(reference_pos, record.pos);
                if dist < best_dist {
                    best_dist = dist;
                    best = Some(record);
                }
            }
        }
        best
    }
}

fn nearest_ready_in<'a>(
    records: Option<&'a Vec<ClonePodRecord>>,
    reference_pos: BlockPos,
    dimension_id: &str,
) -> Option<&'a ClonePodRecord> {
    let mut best: Option<&ClonePodRecord> = None;
    let mut best_dist = i64::MAX;
    for record in records?.iter().filter(|r| r.has_clone && r.dimension_id == dimension_id) {
        let dist = dist_sq(reference_pos, record.pos);
        if dist < best_dist {
            best_dist = dist;
            best = Some(record);
        }
    }
    best
}

fn dist_sq(a: BlockPos, b: BlockPos) -> i64 {
    let dx = i64::from(a.0) - i64::from(b.0);
    let dy = i64::from(a.1) - i64::from(b.1);
    let dz = i64::from(a.2) - i64::from(b.2);
    dx * dx + dy * dy + dz * dz
}

#[cfg(test)]
mod clone_network_saved_data_test {
    use super::*;

    const OVERWORLD: &str = "minecraft:overworld";
    const NETHER: &str = "minecraft:the_nether";

    #[test]
    fn should_construct_and_expose_clone_pod_record_properties() {
        let record = ClonePodRecord {
            pos: (120, 64, -250),
            dimension_id: OVERWORLD.to_owned(),
            name: "Alpha Sanctuary".to_owned(),
            has_clone: true,
            last_seen: 5000,
        };

        assert_eq!(record.pos, (120, 64, -250));
        assert_eq!(record.dimension_id, OVERWORLD);
        assert_eq!(record.name, "Alpha Sanctuary");
        assert!(record.has_clone);
        assert_eq!(record.last_seen, 5000);
    }

    #[test]
    fn should_construct_player_entry_and_expose_codec() {
        let record = ClonePodRecord {
            pos: (10, 64, 10),
            dimension_id: OVERWORLD.to_owned(),
            name: "Base 1".to_owned(),
            has_clone: true,
            last_seen: 100,
        };
        let entry = PlayerEntry { uuid: 42, pods: vec![record] };

        assert_eq!(entry.uuid, 42);
        assert_eq!(entry.pods.len(), 1);
        assert_eq!(entry.pods[0].name, "Base 1");
    }

    #[test]
    fn should_handle_entries_round_trip_serialization() {
        let mut original = CloneNetworkSavedData::new();
        let player1 = 1;
        let player2 = 2;

        original.register_pod(Some(player1), Some((0, 64, 0)), Some(OVERWORLD), Some("Central Hub"), true, 1000);
        original.register_pod(Some(player1), Some((100, 64, 100)), Some(NETHER), Some("Nether Outpost"), false, 1200);
        original.register_pod(Some(player2), Some((500, 70, 500)), Some(OVERWORLD), Some("Mining Station"), true, 2000);

        let entries = original.get_entries();
        assert_eq!(entries.len(), 2);

        let restored = CloneNetworkSavedData::from_entries(entries);
        assert_eq!(restored.get_entries().len(), 2);

        let nearest1 = restored.find_nearest_ready_pod(Some(player1), Some((10, 64, 10)), Some(OVERWORLD));
        assert_eq!(nearest1.unwrap().name, "Central Hub");

        let nearest2 = restored.find_nearest_ready_pod(Some(player2), Some((510, 70, 510)), Some(OVERWORLD));
        assert_eq!(nearest2.unwrap().name, "Mining Station");
    }

    #[test]
    fn should_ignore_null_inputs_gracefully() {
        let mut data = CloneNetworkSavedData::new();
        let owner = 7;
        let pos = Some((10, 64, 10));

        data.register_pod(None, pos, Some(OVERWORLD), Some("Test"), true, 100);
        data.register_pod(Some(owner), None, Some(OVERWORLD), Some("Test"), true, 100);
        data.register_pod(Some(owner), pos, None, Some("Test"), true, 100);

        assert!(data.get_entries().is_empty());
        assert!(data.get_pods_for_player(None).is_empty());
        assert!(data.get_pods_for_player(Some(owner)).is_empty());
        assert!(data.find_nearest_ready_pod(None, pos, Some(OVERWORLD)).is_none());
        assert!(data.find_nearest_ready_pod(Some(owner), None, Some(OVERWORLD)).is_none());
        assert!(data.find_nearest_ready_pod(Some(owner), pos, None).is_none());

        data.update_clone_status(None, pos, Some(OVERWORLD), true, 200);
        data.update_clone_status(Some(owner), None, Some(OVERWORLD), true, 200);
        data.update_clone_status(Some(owner), pos, None, true, 200);
        data.unregister_pod(None, Some(OVERWORLD));
        data.unregister_pod(pos, None);
    }

    #[test]
    fn should_replace_existing_pod_when_registering_at_same_position_and_dimension() {
        let mut data = CloneNetworkSavedData::new();
        let owner = 3;
        let pos = Some((50, 64, 50));

        data.register_pod(Some(owner), pos, Some(OVERWORLD), Some("Initial Pod"), false, 1000);
        data.register_pod(Some(owner), pos, Some(OVERWORLD), Some("Upgraded Pod"), true, 2000);

        let entries = data.get_entries();
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].pods.len(), 1);

        let record = &entries[0].pods[0];
        assert_eq!(record.name, "Upgraded Pod");
        assert!(record.has_clone);
        assert_eq!(record.last_seen, 2000);
        assert_eq!(data.get_pods_for_player(Some(owner)).len(), 1);
    }

    #[test]
    fn should_update_clone_status_correctly() {
        let mut data = CloneNetworkSavedData::new();
        let owner = 4;
        let pos = Some((30, 64, 30));

        data.register_pod(Some(owner), pos, Some(OVERWORLD), Some("Standby Pod"), false, 100);
        assert!(data.find_nearest_ready_pod(Some(owner), Some((30, 64, 30)), Some(OVERWORLD)).is_none());

        data.update_clone_status(Some(owner), pos, Some(OVERWORLD), true, 500);
        let ready = data.find_nearest_ready_pod(Some(owner), Some((30, 64, 30)), Some(OVERWORLD));
        let ready = ready.unwrap();
        assert!(ready.has_clone);
        assert_eq!(ready.last_seen, 500);
    }

    #[test]
    fn should_unregister_pod_across_dimensions() {
        let mut data = CloneNetworkSavedData::new();
        let owner = 5;
        let pos = (40, 64, 40);

        data.register_pod(Some(owner), Some(pos), Some(OVERWORLD), Some("Overworld Pod"), true, 100);
        data.register_pod(Some(owner), Some(pos), Some(NETHER), Some("Nether Pod"), true, 100);

        data.unregister_pod(Some(pos), Some(OVERWORLD));
        assert!(data.find_nearest_ready_pod(Some(owner), Some(pos), Some(OVERWORLD)).is_none());
        assert!(data.find_nearest_ready_pod(Some(owner), Some(pos), Some(NETHER)).is_some());
    }
}
