use crate::types::*;

pub fn check(_req: &RequestData, resp: &ResponseData) -> Vec<Alert> {
    let mut alerts = Vec::new();

    for (k, v) in &resp.headers {
        if k.eq_ignore_ascii_case("set-cookie") {
            let cookie_lower = v.to_lowercase();
            if !cookie_lower.contains("httponly") {
                alerts.push(Alert {
                    id: 0,
                    title: "Cookie Missing HttpOnly Flag".to_string(),
                    description: "Cookie set without HttpOnly flag. This allows client-side scripts to access the cookie.".to_string(),
                    severity: Severity::Medium,
                    confidence: Confidence::Certain,
                    cwe_id: Some(1004),
                    wasc_id: None,
                    endpoint: resp.content_type.clone().unwrap_or_default(),
                    parameter: Some(v.clone()),
                    payload: None,
                    request_id: None,
                    response_id: None,
                    timestamp: 0,
                    status: AlertStatus::Open,
                    remediation: Some("Add the 'HttpOnly' attribute to all cookies.".to_string()),
                    references: vec!["https://owasp.org/www-community/HttpOnly".to_string()],
                    plugin_id: None,
                    tags: vec!["passive".to_string(), "cookies".to_string()],
                });
            }
            if !cookie_lower.contains("secure") {
                alerts.push(Alert {
                    id: 0,
                    title: "Cookie Missing Secure Flag".to_string(),
                    description: "Cookie set without Secure flag. Cookie may be transmitted over unencrypted connections.".to_string(),
                    severity: Severity::Medium,
                    confidence: Confidence::Certain,
                    cwe_id: Some(614),
                    wasc_id: None,
                    endpoint: resp.content_type.clone().unwrap_or_default(),
                    parameter: Some(v.clone()),
                    payload: None,
                    request_id: None,
                    response_id: None,
                    timestamp: 0,
                    status: AlertStatus::Open,
                    remediation: Some("Add the 'Secure' attribute to all cookies.".to_string()),
                    references: vec!["https://owasp.org/www-community/controls/SecureFlag".to_string()],
                    plugin_id: None,
                    tags: vec!["passive".to_string(), "cookies".to_string()],
                });
            }
            if !cookie_lower.contains("samesite") {
                alerts.push(Alert {
                    id: 0,
                    title: "Cookie Missing SameSite Attribute".to_string(),
                    description: "Cookie set without SameSite attribute. This may allow CSRF attacks.".to_string(),
                    severity: Severity::Low,
                    confidence: Confidence::Firm,
                    cwe_id: Some(1275),
                    wasc_id: None,
                    endpoint: resp.content_type.clone().unwrap_or_default(),
                    parameter: Some(v.clone()),
                    payload: None,
                    request_id: None,
                    response_id: None,
                    timestamp: 0,
                    status: AlertStatus::Open,
                    remediation: Some("Add the 'SameSite' attribute to all cookies (Lax or Strict).".to_string()),
                    references: vec!["https://owasp.org/www-community/SameSite".to_string()],
                    plugin_id: None,
                    tags: vec!["passive".to_string(), "cookies".to_string()],
                });
            }
        }
    }

    alerts
}
