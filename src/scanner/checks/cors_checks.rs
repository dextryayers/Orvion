use crate::types::*;

pub fn check(_req: &RequestData, resp: &ResponseData) -> Vec<Alert> {
    let mut alerts = Vec::new();

    for (k, v) in &resp.headers {
        if k.eq_ignore_ascii_case("access-control-allow-origin") {
            if v == "*" {
                alerts.push(Alert {
                    id: 0,
                    title: "CORS Wildcard Origin with Credentials".to_string(),
                    description: "Access-Control-Allow-Origin is set to '*' which allows any origin to access the resource.".to_string(),
                    severity: Severity::Medium,
                    confidence: Confidence::Certain,
                    cwe_id: Some(942),
                    wasc_id: None,
                    endpoint: resp.content_type.clone().unwrap_or_default(),
                    parameter: None,
                    payload: None,
                    request_id: None,
                    response_id: None,
                    timestamp: 0,
                    status: AlertStatus::Open,
                    remediation: Some("Specify allowed origins explicitly instead of using '*'.".to_string()),
                    references: vec!["https://owasp.org/www-project-web-security-testing-guide/latest/4-Web_Application_Security_Testing/11-Client_Side_Testing/07-Testing_for_CORS".to_string()],
                    plugin_id: None,
                    tags: vec!["passive".to_string(), "cors".to_string()],
                });
            }
        }

        if k.eq_ignore_ascii_case("access-control-allow-credentials") && v == "true" {
            let has_wildcard = resp.headers.iter().any(|(hk, hv)| {
                hk.eq_ignore_ascii_case("access-control-allow-origin") && hv == "*"
            });
            if has_wildcard {
                alerts.push(Alert {
                    id: 0,
                    title: "CORS Wildcard + Credentials Misconfiguration".to_string(),
                    description: "Access-Control-Allow-Origin: * combined with Access-Control-Allow-Credentials: true allows any website to read sensitive data.".to_string(),
                    severity: Severity::High,
                    confidence: Confidence::Certain,
                    cwe_id: Some(942),
                    wasc_id: None,
                    endpoint: resp.content_type.clone().unwrap_or_default(),
                    parameter: None,
                    payload: None,
                    request_id: None,
                    response_id: None,
                    timestamp: 0,
                    status: AlertStatus::Open,
                    remediation: Some("Do not use '*' with credentials. Specify exact origins.".to_string()),
                    references: vec![],
                    plugin_id: None,
                    tags: vec!["passive".to_string(), "cors".to_string()],
                });
            }
        }
    }

    alerts
}
