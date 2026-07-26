use crate::types::*;
use crate::utils::patterns;

pub fn check(_req: &RequestData, resp: &ResponseData) -> Vec<Alert> {
    let mut alerts = Vec::new();

    let body_str = String::from_utf8_lossy(&resp.body);

    if patterns::DIRECTORY_PATTERNS.is_match(&body_str) {
        alerts.push(Alert {
            id: 0,
            title: "Directory Listing Enabled".to_string(),
            description: "Response indicates directory listing is enabled, which exposes file structure.".to_string(),
            severity: Severity::Medium,
            confidence: Confidence::Certain,
            cwe_id: Some(548),
            wasc_id: None,
            endpoint: resp.content_type.clone().unwrap_or_default(),
            parameter: None,
            payload: None,
            request_id: None,
            response_id: None,
            timestamp: 0,
            status: AlertStatus::Open,
            remediation: Some("Disable directory listing on the web server.".to_string()),
            references: vec![],
            plugin_id: None,
            tags: vec!["passive".to_string(), "content".to_string()],
        });
    }

    let has_cache_control = resp.headers.iter().any(|(k, _)| k.eq_ignore_ascii_case("cache-control"));
    if !has_cache_control && resp.body.len() > 0 {
        let content_type = resp.content_type.as_deref().unwrap_or("");
        if content_type.contains("html") || content_type.contains("json") || content_type.contains("xml") {
            alerts.push(Alert {
                id: 0,
                title: "Cacheable HTTPS Response".to_string(),
                description: "Response contains sensitive data without Cache-Control header, may be cached by browser/proxy.".to_string(),
                severity: Severity::Low,
                confidence: Confidence::Firm,
                cwe_id: Some(524),
                wasc_id: None,
                endpoint: resp.content_type.clone().unwrap_or_default(),
                parameter: None,
                payload: None,
                request_id: None,
                response_id: None,
                timestamp: 0,
                status: AlertStatus::Open,
                remediation: Some("Add 'Cache-Control: no-store, no-cache, must-revalidate' header.".to_string()),
                references: vec![],
                plugin_id: None,
                tags: vec!["passive".to_string(), "content".to_string()],
            });
        }
    }

    let has_xcto = resp.headers.iter().any(|(k, v)| {
        k.eq_ignore_ascii_case("x-content-type-options") && v.to_lowercase() == "nosniff"
    });
    if !has_xcto {
        alerts.push(Alert {
            id: 0,
            title: "Missing X-Content-Type-Options: nosniff".to_string(),
            description: "Without X-Content-Type-Options: nosniff, browsers may MIME-sniff responses leading to security issues.".to_string(),
            severity: Severity::Low,
            confidence: Confidence::Certain,
            cwe_id: Some(693),
            wasc_id: None,
            endpoint: resp.content_type.clone().unwrap_or_default(),
            parameter: None,
            payload: None,
            request_id: None,
            response_id: None,
            timestamp: 0,
            status: AlertStatus::Open,
            remediation: Some("Add 'X-Content-Type-Options: nosniff' header.".to_string()),
            references: vec![],
            plugin_id: None,
            tags: vec!["passive".to_string(), "content".to_string()],
        });
    }

    alerts
}
