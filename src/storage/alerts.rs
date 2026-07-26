use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;

use dashmap::DashMap;
use parking_lot::RwLock;

use crate::types::{Alert, AlertId, AlertStatus, Severity};

#[allow(dead_code)]
const ALERT_SLOTS: usize = 10_000;

pub struct AlertStore {
    by_id: DashMap<AlertId, Arc<RwLock<Alert>>>,
    by_severity: DashMap<Severity, Vec<AlertId>>,
    next_id: AtomicU64,
}

impl AlertStore {
    pub fn new() -> Self {
        Self {
            by_id: DashMap::new(),
            by_severity: DashMap::new(),
            next_id: AtomicU64::new(1),
        }
    }

    fn alert_key(alert: &Alert) -> String {
        format!("{}:{}:{:?}", alert.title, alert.endpoint, alert.parameter)
    }

    pub fn is_duplicate(&self, alert: &Alert) -> bool {
        let key = Self::alert_key(alert);
        self.by_id.iter().any(|e| {
            let a = e.read();
            format!("{}:{}:{:?}", a.title, a.endpoint, a.parameter) == key
        })
    }

    pub fn insert(&self, mut alert: Alert) -> AlertId {
        let id = self.next_id.fetch_add(1, Ordering::SeqCst);
        alert.id = id;
        let alert = Arc::new(RwLock::new(alert));
        self.by_id.insert(id, alert.clone());
        self.by_severity
            .entry(alert.read().severity.clone())
            .or_default()
            .push(id);
        id
    }

    pub fn get(&self, id: AlertId) -> Option<Arc<RwLock<Alert>>> {
        self.by_id.get(&id).map(|e| e.clone())
    }

    pub fn update_status(&self, id: AlertId, status: AlertStatus) {
        if let Some(alert) = self.by_id.get(&id) {
            alert.write().status = status;
        }
    }

    pub fn all(&self) -> Vec<Arc<RwLock<Alert>>> {
        self.by_id.iter().map(|e| e.clone()).collect()
    }

    pub fn by_severity(&self, severity: &Severity) -> Vec<Arc<RwLock<Alert>>> {
        self.by_severity
            .get(severity)
            .map(|ids| {
                ids.iter()
                    .filter_map(|id| self.by_id.get(id).map(|e| e.clone()))
                    .collect()
            })
            .unwrap_or_default()
    }

    pub fn len(&self) -> usize {
        self.by_id.len()
    }

    pub fn clear(&self) {
        self.by_id.clear();
        self.by_severity.clear();
        self.next_id.store(1, Ordering::SeqCst);
    }
}
