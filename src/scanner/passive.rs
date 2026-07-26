use std::sync::Arc;

use tokio::sync::mpsc;
use tracing::info;

use crate::event_bus::EventBus;
use crate::storage::alerts::AlertStore;
use crate::storage::Storage;
use crate::types::{Alert, Event, HttpEntry};

use super::checks;

pub struct PassiveScanner {
    rx: mpsc::Receiver<HttpEntry>,
    _storage: Arc<Storage>,
    event_bus: EventBus,
    alert_store: Arc<AlertStore>,
}

impl PassiveScanner {
    pub fn new(
        rx: mpsc::Receiver<HttpEntry>,
        storage: Arc<Storage>,
        event_bus: EventBus,
        alert_store: Arc<AlertStore>,
    ) -> Self {
        Self { rx, _storage: storage, event_bus, alert_store }
    }

    pub async fn run(mut self) {
        info!("Passive scanner started");
        while let Some(entry) = self.rx.recv().await {
            self.scan_entry(&entry);
        }
        info!("Passive scanner stopped");
    }

    fn scan_entry(&self, entry: &HttpEntry) {
        if let Some(ref response) = entry.response {
            let mut alerts: Vec<Alert> = Vec::new();

            alerts.extend(checks::security_headers::check(&entry.request, response));
            alerts.extend(checks::cookie_checks::check(&entry.request, response));
            alerts.extend(checks::info_disclosure::check(&entry.request, response));
            alerts.extend(checks::cors_checks::check(&entry.request, response));
            alerts.extend(checks::content_checks::check(&entry.request, response));
            alerts.extend(checks::jwt_checks::check(&entry.request, response));
            alerts.extend(checks::ssl_tls_checks::check(&entry.request, response));
            alerts.extend(checks::misc_checks::check(&entry.request, response));

            for mut alert in alerts {
                let is_dup = self.alert_store.is_duplicate(&alert);
                if !is_dup {
                    alert.request_id = Some(entry.id);
                    alert.response_id = entry.response.as_ref().map(|_| entry.id);
                    alert.timestamp = chrono::Utc::now().timestamp_millis();
                    let alert_id = self.alert_store.insert(alert.clone());
                    alert.id = alert_id;
                    self.event_bus.publish(Event::NewAlert(alert));
                }
            }
        }
    }
}
