use std::collections::VecDeque;
use std::sync::Arc;

use parking_lot::RwLock;

use crate::types::{EntryId, HttpEntry};

const MAX_MEMORY_ENTRIES: usize = 50_000;

pub struct HistoryStore {
    ring: RwLock<VecDeque<Arc<HttpEntry>>>,
    next_id: RwLock<EntryId>,
}

impl HistoryStore {
    pub fn new() -> Self {
        Self {
            ring: RwLock::new(VecDeque::with_capacity(MAX_MEMORY_ENTRIES)),
            next_id: RwLock::new(1),
        }
    }

    pub fn push(&self, mut entry: HttpEntry) -> EntryId {
        let mut id_lock = self.next_id.write();
        entry.id = *id_lock;
        *id_lock += 1;
        let id = entry.id;
        let entry = Arc::new(entry);

        let mut ring = self.ring.write();
        if ring.len() >= MAX_MEMORY_ENTRIES {
            ring.pop_front();
        }
        ring.push_back(entry);
        id
    }

    pub fn get(&self, id: EntryId) -> Option<Arc<HttpEntry>> {
        let ring = self.ring.read();
        ring.iter().find(|e| e.id == id).cloned()
    }

    pub fn all(&self) -> Vec<Arc<HttpEntry>> {
        let ring = self.ring.read();
        ring.iter().rev().cloned().collect()
    }

    pub fn range(&self, offset: usize, limit: usize) -> Vec<Arc<HttpEntry>> {
        let ring = self.ring.read();
        let len = ring.len();
        let start = len.saturating_sub(offset + limit);
        let end = len.saturating_sub(offset);
        ring.range(start..end).rev().cloned().collect()
    }

    pub fn len(&self) -> usize {
        self.ring.read().len()
    }

    pub fn clear(&self) {
        self.ring.write().clear();
    }
}
