use crate::types::*;
use crate::utils::patterns;

pub fn check(_req: &RequestData, resp: &ResponseData) -> Vec<Alert> {
    let mut alerts = Vec::new();

    let body_str = String::from_utf8_lossy(&resp.body);
    let body_lower = body_str.to_lowercase();

    for m in patterns::EMAIL_PATTERN.find_iter(&body_str) {
        let matched = m.as_str();
        alerts.push(Alert {
            id: 0,
            title: "Email Address Disclosure".to_string(),
            description: format!("Email address found in response body: '{}'", matched),
            severity: Severity::Low,
            confidence: Confidence::Certain,
            cwe_id: Some(200),
            wasc_id: None,
            endpoint: resp.content_type.clone().unwrap_or_default(),
            parameter: None,
            payload: Some(matched.to_string()),
            request_id: None,
            response_id: None,
            timestamp: 0,
            status: AlertStatus::Open,
            remediation: Some("Remove email addresses from public responses or obfuscate them.".to_string()),
            references: vec![],
            plugin_id: None,
            tags: vec!["passive".to_string(), "misc".to_string()],
        });
    }

    if body_lower.contains("root:x:") || body_str.contains("root:$") {
        alerts.push(Alert {
            id: 0,
            title: "Password/Shadow File Exposure".to_string(),
            description: "Response appears to contain /etc/passwd or /etc/shadow data.".to_string(),
            severity: Severity::Critical,
            confidence: Confidence::Certain,
            cwe_id: Some(200),
            wasc_id: None,
            endpoint: resp.content_type.clone().unwrap_or_default(),
            parameter: None,
            payload: None,
            request_id: None,
            response_id: None,
            timestamp: 0,
            status: AlertStatus::Open,
            remediation: Some("Restrict access to /etc/passwd and ensure proper file permissions.".to_string()),
            references: vec![],
            plugin_id: None,
            tags: vec!["passive".to_string(), "misc".to_string()],
        });
    }

    if body_lower.contains("phpinfo()") || body_str.contains("PHP Version") && body_str.contains("System") {
        alerts.push(Alert {
            id: 0,
            title: "phpinfo() Exposure".to_string(),
            description: "Response appears to be a phpinfo() page which exposes extensive server information.".to_string(),
            severity: Severity::High,
            confidence: Confidence::Certain,
            cwe_id: Some(200),
            wasc_id: None,
            endpoint: resp.content_type.clone().unwrap_or_default(),
            parameter: None,
            payload: None,
            request_id: None,
            response_id: None,
            timestamp: 0,
            status: AlertStatus::Open,
            remediation: Some("Remove phpinfo() files from production servers.".to_string()),
            references: vec![],
            plugin_id: None,
            tags: vec!["passive".to_string(), "misc".to_string()],
        });
    }

    alerts
}
