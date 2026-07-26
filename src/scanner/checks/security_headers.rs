use crate::types::*;

pub fn check(_req: &RequestData, resp: &ResponseData) -> Vec<Alert> {
    let mut alerts = Vec::new();
    let headers: Vec<String> = resp.headers.iter().map(|(k, _)| k.to_lowercase()).collect();

    let required_headers: Vec<(&str, &str, Severity, u32)> = vec![
        ("content-security-policy", "Missing Content-Security-Policy header. CSP helps prevent XSS attacks by controlling which resources can be loaded.", Severity::Medium, 693),
        ("strict-transport-security", "Missing Strict-Transport-Security header. HSTS ensures browsers always connect via HTTPS.", Severity::Medium, 319),
        ("x-frame-options", "Missing X-Frame-Options header. This helps prevent clickjacking attacks.", Severity::Medium, 1021),
        ("x-content-type-options", "Missing X-Content-Type-Options: nosniff header. This prevents MIME type sniffing.", Severity::Low, 693),
        ("referrer-policy", "Missing Referrer-Policy header. This controls how much referrer information is sent.", Severity::Low, 200),
    ];

    for (name, desc, sev, cwe) in required_headers {
        if !headers.contains(&name.to_string()) {
            alerts.push(Alert {
                id: 0,
                title: format!("Missing {} Header", name),
                description: desc.to_string(),
                severity: sev,
                confidence: Confidence::Certain,
                cwe_id: Some(cwe),
                wasc_id: None,
                endpoint: resp.content_type.clone().unwrap_or_default(),
                parameter: None,
                payload: None,
                request_id: None,
                response_id: None,
                timestamp: 0,
                status: AlertStatus::Open,
                remediation: Some(format!("Add the '{}' header to your response.", name)),
                references: vec![],
                plugin_id: None,
                tags: vec!["passive".to_string(), "headers".to_string()],
            });
        }
    }

    alerts
}
