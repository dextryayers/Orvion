use std::time::Duration;

pub struct HttpClient {
    client: reqwest::Client,
}

#[derive(Clone, Debug)]
pub struct RepeaterResponse {
    pub status_code: u16,
    pub headers: Vec<(String, String)>,
    pub body: Vec<u8>,
    pub timing_ms: u64,
}

impl HttpClient {
    pub fn new() -> Self {
        let client = reqwest::Client::builder()
            .danger_accept_invalid_certs(true)
            .timeout(Duration::from_secs(30))
            .build()
            .unwrap_or_default();
        Self { client }
    }

    pub async fn send_request(
        &self,
        method: &str,
        url: &str,
        headers: &[(String, String)],
        body: &[u8],
    ) -> Result<RepeaterResponse, String> {
        let start = std::time::Instant::now();

        let req_method = match method.to_uppercase().as_str() {
            "GET" => reqwest::Method::GET,
            "POST" => reqwest::Method::POST,
            "PUT" => reqwest::Method::PUT,
            "DELETE" => reqwest::Method::DELETE,
            "PATCH" => reqwest::Method::PATCH,
            "OPTIONS" => reqwest::Method::OPTIONS,
            "HEAD" => reqwest::Method::HEAD,
            _ => return Err(format!("Unsupported method: {method}")),
        };

        let mut req = self.client.request(req_method, url);

        for (k, v) in headers {
            if !k.to_lowercase().starts_with(':') {
                if let (Ok(name), Ok(val)) = (
                    reqwest::header::HeaderName::from_bytes(k.as_bytes()),
                    reqwest::header::HeaderValue::from_str(v),
                ) {
                    req = req.header(name, val);
                }
            }
        }

        if !body.is_empty() {
            req = req.body(body.to_vec());
        }

        let resp = req.send().await.map_err(|e| format!("Request failed: {e}"))?;

        let status_code = resp.status().as_u16();
        let headers: Vec<(String, String)> = resp
            .headers()
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_str().unwrap_or("").to_string()))
            .collect();
        let body = resp.bytes().await.unwrap_or_default().to_vec();
        let timing_ms = start.elapsed().as_millis() as u64;

        Ok(RepeaterResponse {
            status_code,
            headers,
            body,
            timing_ms,
        })
    }
}

impl Default for HttpClient {
    fn default() -> Self {
        Self::new()
    }
}
