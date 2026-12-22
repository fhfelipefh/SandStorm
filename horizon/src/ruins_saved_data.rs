use std::collections::HashSet;

#[derive(Default)]
pub struct ProcessedChunks {
    keys: HashSet<u64>,
}

impl ProcessedChunks {
    pub fn is_chunk_processed(&self, key: u64) -> bool {
        self.keys.contains(&key)
    }

    pub fn mark_chunk_processed(&mut self, key: u64) {
        self.keys.insert(key);
    }
}
