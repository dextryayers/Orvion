use crate::types::*;
use base64::Engine;

pub fn check(_req: &RequestData, resp: &ResponseData) -> Vec<Alert> {
    let mut alerts = Vec::new();

    let body_str = String::from_utf8_lossy(&resp.body);
    let jwt_patterns = find_jwt_tokens(&body_str);

    for jwt in jwt_patterns {
        alerts.push(Alert {
            id: 0,
            title: "JWT Token Found in Response".to_string(),
            description: format!("JWT token detected: '{}...' — check for weak algorithms or sensitive data.", &jwt[..jwt.len().min(50)]),
            severity: Severity::Informational,
            confidence: Confidence::Certain,
            cwe_id: Some(347),
            wasc_id: None,
            endpoint: resp.content_type.clone().unwrap_or_default(),
            parameter: None,
            payload: Some(jwt.clone()),
            request_id: None,
            response_id: None,
            timestamp: 0,
            status: AlertStatus::Open,
            remediation: Some("Ensure JWT uses strong algorithms (RS256/ES256), short expiration, and no sensitive data in payload.".to_string()),
            references: vec!["https://owasp.org/www-project-web-security-testing-guide/latest/4-Web_Application_Security_Testing/06-Session_Management_Testing/10-Testing_JSON_Web_Tokens".to_string()],
            plugin_id: None,
            tags: vec!["passive".to_string(), "jwt".to_string()],
        });

        if let Some(header) = decode_jwt_header(&jwt) {
            if header.to_lowercase().contains("\"alg\":\"none\"") {
                alerts.push(Alert {
                    id: 0,
                    title: "JWT Algorithm Confusion: alg=none".to_string(),
                    description: "JWT uses 'none' algorithm, allowing signature bypass.".to_string(),
                    severity: Severity::High,
                    confidence: Confidence::Certain,
                    cwe_id: Some(347),
                    wasc_id: None,
                    endpoint: resp.content_type.clone().unwrap_or_default(),
                    parameter: None,
                    payload: Some(jwt.clone()),
                    request_id: None,
                    response_id: None,
                    timestamp: 0,
                    status: AlertStatus::Open,
                    remediation: Some("Reject tokens with 'alg: none'. Use RS256 or ES256.".to_string()),
                    references: vec![],
                    plugin_id: None,
                    tags: vec!["passive".to_string(), "jwt".to_string()],
                });
            }
        }
    }

    alerts
}

fn find_jwt_tokens(text: &str) -> Vec<String> {
    let mut tokens = Vec::new();
    for word in text.split_whitespace() {
        let clean = word.trim_matches(|c: char| !c.is_ascii_alphanumeric() && c != '.' && c != '-' && c != '_');
        let parts: Vec<&str> = clean.split('.').collect();
        if parts.len() == 3 && parts[0].len() > 10 && parts[1].len() > 10 && parts[2].len() > 10 {
            tokens.push(clean.to_string());
        }
    }
    tokens
}

fn decode_jwt_header(jwt: &str) -> Option<String> {
    let parts: Vec<&str> = jwt.split('.').collect();
    if parts.len() != 3 { return None; }
    base64::engine::general_purpose::URL_SAFE_NO_PAD
        .decode(parts[0])
        .ok()
        .and_then(|b| String::from_utf8(b).ok())
}
