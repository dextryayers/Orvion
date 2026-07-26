use std::sync::Arc;

use crate::storage::alerts::AlertStore;
use crate::types::{Alert, AlertId, AlertStatus};

pub struct AlertManager {
    store: Arc<AlertStore>,
}

impl AlertManager {
    pub fn new(store: Arc<AlertStore>) -> Self {
        Self { store }
    }

    pub fn insert(&self, alert: Alert) -> AlertId {
        self.store.insert(alert)
    }

    pub fn update_status(&self, id: AlertId, status: AlertStatus) {
        self.store.update_status(id, status);
    }

    pub fn get(&self, id: AlertId) -> Option<Alert> {
        self.store.get(id).map(|a| a.read().clone())
    }

    pub fn all(&self) -> Vec<Alert> {
        self.store.all().iter().map(|a| a.read().clone()).collect()
    }

    pub fn len(&self) -> usize {
        self.store.len()
    }
}
