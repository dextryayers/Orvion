use std::sync::Arc;
use std::time::Duration;

use anyhow::Result;
use tracing::info;

use crate::event_bus::EventBus;
use crate::storage::Storage;
use crate::types::*;
use crate::utils::patterns;

use super::super::active::ActiveScanConfig;

pub async fn scan(
    task: &ScanTask,
    storage: Arc<Storage>,
    event_bus: EventBus,
    config: &ActiveScanConfig,
) -> Result<()> {
    info!("Command injection scan on {}", task.target_url);

    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(config.timeout_secs))
        .build()?;

    let mut alerts_found = 0u64;
    let total_payloads = patterns::CMDI_PAYLOADS.len();

    for (i, payload) in patterns::CMDI_PAYLOADS.iter().enumerate() {
        let progress = (i as f32 / total_payloads as f32) * 100.0;
        event_bus.publish(Event::ScanProgress(task.id, progress, i as u64, alerts_found));

        let encoded: String = url::form_urlencoded::byte_serialize(payload.as_bytes()).collect();
        let test_url = format!("{}?cmd={}", task.target_url, encoded);

        match client.get(&test_url).send().await {
            Ok(resp) => {
                let body = resp.text().await.unwrap_or_default();

                if body.contains("uid=") || body.contains("root:x:") || body.contains("bin/bash")
                    || body.contains("Microsoft Windows") || body.contains("Volume Serial Number")
                {
                    let alert = Alert {
                        id: 0,
                        title: "Command Injection Detected".to_string(),
                        description: format!("Potential command injection with payload: {}", payload),
                        severity: Severity::Critical,
                        confidence: Confidence::Firm,
                        cwe_id: Some(77),
                        wasc_id: None,
                        endpoint: task.target_url.to_string(),
                        parameter: Some("cmd".to_string()),
                        payload: Some(payload.to_string()),
                        request_id: None,
                        response_id: None,
                        timestamp: chrono::Utc::now().timestamp_millis(),
                        status: AlertStatus::Open,
                        remediation: Some("Avoid system command execution with user input.".to_string()),
                        references: vec!["https://owasp.org/www-community/attacks/Command_Injection".to_string()],
                        plugin_id: Some("cmdi".to_string()),
                        tags: vec!["active".to_string(), "cmdi".to_string(), "injection".to_string()],
                    };
                    if !storage.alerts.is_duplicate(&alert) {
                        storage.alerts.insert(alert.clone());
                        event_bus.publish(Event::NewAlert(alert));
                        alerts_found += 1;
                    }
                }
            }
            Err(_) => continue,
        }
    }

    let task_update = ScanTask {
        alerts_found,
        status: TaskStatus::Completed,
        progress: 100.0,
        ..task.clone()
    };
    event_bus.publish(Event::ScanTaskUpdate(task_update));
    event_bus.publish(Event::ScanTaskCompleted(task.id));

    Ok(())
}
