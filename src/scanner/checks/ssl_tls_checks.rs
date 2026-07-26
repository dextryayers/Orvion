use crate::types::*;

pub fn check(_req: &RequestData, resp: &ResponseData) -> Vec<Alert> {
    let mut alerts = Vec::new();

    for (k, _v) in &resp.headers {
        if k.eq_ignore_ascii_case("strict-transport-security") {
            // HSTS present, check for includeSubDomains
            let val = resp.headers.iter()
                .find(|(hk, _)| hk.eq_ignore_ascii_case("strict-transport-security"))
                .map(|(_, v)| v.to_lowercase());

            if let Some(v) = val {
                if !v.contains("includesubdomains") {
                    alerts.push(Alert {
                        id: 0,
                        title: "HSTS Missing includeSubDomains Directive".to_string(),
                        description: "Strict-Transport-Security header does not include 'includeSubDomains', leaving subdomains unprotected.".to_string(),
                        severity: Severity::Low,
                        confidence: Confidence::Firm,
                        cwe_id: Some(319),
                        wasc_id: None,
                        endpoint: resp.content_type.clone().unwrap_or_default(),
                        parameter: None,
                        payload: None,
                        request_id: None,
                        response_id: None,
                        timestamp: 0,
                        status: AlertStatus::Open,
                        remediation: Some("Add 'includeSubDomains' to the HSTS header.".to_string()),
                        references: vec![],
                        plugin_id: None,
                        tags: vec!["passive".to_string(), "ssl".to_string()],
                    });
                }
            }
        }
    }

    let tls_version = resp.http_version.clone();
    if tls_version.contains("1.0") || tls_version.contains("1.1") {
        alerts.push(Alert {
            id: 0,
            title: "Obsolete TLS Version Detected".to_string(),
            description: format!("Connection uses {} which is deprecated and insecure.", tls_version),
            severity: Severity::High,
            confidence: Confidence::Certain,
            cwe_id: Some(326),
            wasc_id: None,
            endpoint: resp.content_type.clone().unwrap_or_default(),
            parameter: None,
            payload: None,
            request_id: None,
            response_id: None,
            timestamp: 0,
            status: AlertStatus::Open,
            remediation: Some("Disable TLS 1.0/1.1. Use TLS 1.2 or 1.3.".to_string()),
            references: vec![],
            plugin_id: None,
            tags: vec!["passive".to_string(), "ssl".to_string()],
        });
    }

    alerts
}
