use crate::types::*;
use crate::utils::patterns;

pub fn check(_req: &RequestData, resp: &ResponseData) -> Vec<Alert> {
    let mut alerts = Vec::new();

    for (k, v) in &resp.headers {
        if k.eq_ignore_ascii_case("server") {
            alerts.push(Alert {
                id: 0,
                title: "Server Header Information Disclosure".to_string(),
                description: format!("Server header exposes version information: '{}'. This helps attackers identify vulnerable software.", v),
                severity: Severity::Low,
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
                remediation: Some("Remove or obfuscate the Server header to avoid revealing software versions.".to_string()),
                references: vec![],
                plugin_id: None,
                tags: vec!["passive".to_string(), "disclosure".to_string()],
            });
        }
        if k.eq_ignore_ascii_case("x-powered-by") {
            alerts.push(Alert {
                id: 0,
                title: "X-Powered-By Information Disclosure".to_string(),
                description: format!("X-Powered-By header exposes technology stack: '{}'.", v),
                severity: Severity::Low,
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
                remediation: Some("Remove the X-Powered-By header.".to_string()),
                references: vec![],
                plugin_id: None,
                tags: vec!["passive".to_string(), "disclosure".to_string()],
            });
        }
    }

    let body_str = String::from_utf8_lossy(&resp.body);

    if patterns::SQL_ERROR_PATTERNS.is_match(&body_str) {
        alerts.push(Alert {
            id: 0,
            title: "SQL Error Message Disclosure".to_string(),
            description: "Response contains SQL error messages that may reveal database structure.".to_string(),
            severity: Severity::Medium,
            confidence: Confidence::Firm,
            cwe_id: Some(209),
            wasc_id: None,
            endpoint: resp.content_type.clone().unwrap_or_default(),
            parameter: None,
            payload: None,
            request_id: None,
            response_id: None,
            timestamp: 0,
            status: AlertStatus::Open,
            remediation: Some("Disable detailed error messages in production. Use custom error pages.".to_string()),
            references: vec![],
            plugin_id: None,
            tags: vec!["passive".to_string(), "disclosure".to_string()],
        });
    }

    if body_str.contains("stack trace") || body_str.contains("Stack trace") {
        alerts.push(Alert {
            id: 0,
            title: "Stack Trace Disclosure".to_string(),
            description: "Response contains stack trace information that reveals internal application structure.".to_string(),
            severity: Severity::Medium,
            confidence: Confidence::Firm,
            cwe_id: Some(209),
            wasc_id: None,
            endpoint: resp.content_type.clone().unwrap_or_default(),
            parameter: None,
            payload: None,
            request_id: None,
            response_id: None,
            timestamp: 0,
            status: AlertStatus::Open,
            remediation: Some("Disable debug mode and stack traces in production.".to_string()),
            references: vec![],
            plugin_id: None,
            tags: vec!["passive".to_string(), "disclosure".to_string()],
        });
    }

    for m in patterns::SENSITIVE_COMMENTS.find_iter(&body_str) {
        let matched = m.as_str();
        alerts.push(Alert {
            id: 0,
            title: "Sensitive Comment in Response".to_string(),
            description: format!("Response contains a sensitive comment: '{}'", matched),
            severity: Severity::Low,
            confidence: Confidence::Certain,
            cwe_id: Some(615),
            wasc_id: None,
            endpoint: resp.content_type.clone().unwrap_or_default(),
            parameter: None,
            payload: Some(matched.to_string()),
            request_id: None,
            response_id: None,
            timestamp: 0,
            status: AlertStatus::Open,
            remediation: Some("Remove development comments from production code.".to_string()),
            references: vec![],
            plugin_id: None,
            tags: vec!["passive".to_string(), "disclosure".to_string()],
        });
    }

    alerts
}
