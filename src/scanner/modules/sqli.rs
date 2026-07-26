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
    info!("SQLi scan on {}", task.target_url);

    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(config.timeout_secs))
        .build()?;

    let mut alerts_found = 0u64;
    let total_payloads = patterns::SQLI_PAYLOADS.len();

    for (i, payload) in patterns::SQLI_PAYLOADS.iter().enumerate() {
        let progress = (i as f32 / total_payloads as f32) * 100.0;
        event_bus.publish(Event::ScanProgress(task.id, progress, i as u64, alerts_found));

        let encoded: String = url::form_urlencoded::byte_serialize(payload.as_bytes()).collect();
        let test_url = format!("{}?q={}", task.target_url, encoded);

        match client.get(&test_url).send().await {
            Ok(resp) => {
                let status = resp.status().as_u16();
                let body = resp.text().await.unwrap_or_default();

                if patterns::SQL_ERROR_PATTERNS.is_match(&body) {
                    let alert = Alert {
                        id: 0,
                        title: "SQL Injection Detected".to_string(),
                        description: format!("Potential SQL injection via payload: {}", payload),
                        severity: Severity::High,
                        confidence: Confidence::Firm,
                        cwe_id: Some(89),
                        wasc_id: None,
                        endpoint: task.target_url.to_string(),
                        parameter: Some("q".to_string()),
                        payload: Some(payload.to_string()),
                        request_id: None,
                        response_id: None,
                        timestamp: chrono::Utc::now().timestamp_millis(),
                        status: AlertStatus::Open,
                        remediation: Some("Use parameterized queries / prepared statements.".to_string()),
                        references: vec!["https://owasp.org/www-community/attacks/SQL_Injection".to_string()],
                        plugin_id: Some("sqli".to_string()),
                        tags: vec!["active".to_string(), "sqli".to_string(), "injection".to_string()],
                    };
                    if !storage.alerts.is_duplicate(&alert) {
                        storage.alerts.insert(alert.clone());
                        event_bus.publish(Event::NewAlert(alert));
                        alerts_found += 1;
                    }
                }

                if status == 500 {
                    let alert = Alert {
                        id: 0,
                        title: "SQL Injection - Internal Server Error".to_string(),
                        description: format!("Payload '{}' caused a 500 error, possible SQL injection.", payload),
                        severity: Severity::Medium,
                        confidence: Confidence::Tentative,
                        cwe_id: Some(89),
                        wasc_id: None,
                        endpoint: task.target_url.to_string(),
                        parameter: Some("q".to_string()),
                        payload: Some(payload.to_string()),
                        request_id: None,
                        response_id: None,
                        timestamp: chrono::Utc::now().timestamp_millis(),
                        status: AlertStatus::Open,
                        remediation: Some("Use parameterized queries / prepared statements.".to_string()),
                        references: vec![],
                        plugin_id: Some("sqli".to_string()),
                        tags: vec!["active".to_string(), "sqli".to_string(), "error-based".to_string()],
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
