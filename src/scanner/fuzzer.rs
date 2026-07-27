// NOTE: Add "blocking" feature to reqwest in Cargo.toml: reqwest = { version = "0.12", features = ["rustls-tls", "blocking"] }

use std::time::Instant;

use reqwest::blocking::Client;
use reqwest::header::{HeaderMap, HeaderName, HeaderValue};

#[derive(Debug, Clone)]
pub enum FuzzPlacement {
    QueryParam(String),
    PostParam(String),
    Header(String, String),
    Cookie(String),
    PathSegment(usize),
}

#[derive(Debug, Clone)]
pub enum FuzzStrategy {
    Dictionary,
    Mutation,
    All,
}

#[derive(Debug, Clone)]
pub struct FuzzerConfig {
    pub url: String,
    pub method: String,
    pub headers: Vec<(String, String)>,
    pub body: String,
    pub placement: FuzzPlacement,
    pub strategy: FuzzStrategy,
    pub max_requests: usize,
    pub concurrency: usize,
}

#[derive(Debug, Clone)]
pub struct FuzzResult {
    pub index: usize,
    pub payload: String,
    pub status_code: u16,
    pub body_length: usize,
    pub timing_ms: u64,
    pub error: Option<String>,
}

pub struct FuzzerEngine;

impl FuzzerEngine {
    pub fn run(config: &FuzzerConfig, wordlist: &[String]) -> Vec<FuzzResult> {
        let client = Client::new();
        let mut results = Vec::new();
        let total = config.max_requests.min(wordlist.len());

        for (i, payload) in wordlist.iter().enumerate().take(total) {
            let start = Instant::now();

            let mut req_headers = HeaderMap::new();
            for (k, v) in &config.headers {
                if let (Ok(name), Ok(value)) = (
                    HeaderName::from_bytes(k.as_bytes()),
                    HeaderValue::from_str(v),
                ) {
                    req_headers.insert(name, value);
                }
            }

            let (req_url, req_body) = match &config.placement {
                FuzzPlacement::QueryParam(_) | FuzzPlacement::PathSegment(_) => {
                    let url = Self::apply_placement(&config.url, &config.placement, payload);
                    (url, config.body.clone())
                }
                FuzzPlacement::PostParam(_) => {
                    let body = Self::apply_placement(&config.body, &config.placement, payload);
                    (config.url.clone(), body)
                }
                FuzzPlacement::Header(name, _) => {
                    if let (Ok(hname), Ok(hvalue)) = (
                        HeaderName::from_bytes(name.as_bytes()),
                        HeaderValue::from_str(payload),
                    ) {
                        req_headers.insert(hname, hvalue);
                    }
                    (config.url.clone(), config.body.clone())
                }
                FuzzPlacement::Cookie(name) => {
                    let cookie_val = format!("{}={}", name, payload);
                    if let Ok(hvalue) = HeaderValue::from_str(&cookie_val) {
                        req_headers.insert(HeaderName::from_static("cookie"), hvalue);
                    }
                    (config.url.clone(), config.body.clone())
                }
            };

            let request_builder = match config.method.to_uppercase().as_str() {
                "GET" => client.get(&req_url).headers(req_headers),
                "POST" => client.post(&req_url).headers(req_headers).body(req_body.clone()),
                "PUT" => client.put(&req_url).headers(req_headers).body(req_body.clone()),
                "DELETE" => client.delete(&req_url).headers(req_headers),
                "PATCH" => client.patch(&req_url).headers(req_headers).body(req_body.clone()),
                "HEAD" => client.head(&req_url).headers(req_headers),
                _ => client.get(&req_url).headers(req_headers),
            };

            let result = match request_builder.send() {
                Ok(response) => {
                    let status_code = response.status().as_u16();
                    let body = response.text().unwrap_or_default();
                    let body_length = body.len();
                    let timing_ms = start.elapsed().as_millis() as u64;
                    FuzzResult {
                        index: i,
                        payload: payload.clone(),
                        status_code,
                        body_length,
                        timing_ms,
                        error: None,
                    }
                }
                Err(e) => {
                    let timing_ms = start.elapsed().as_millis() as u64;
                    FuzzResult {
                        index: i,
                        payload: payload.clone(),
                        status_code: 0,
                        body_length: 0,
                        timing_ms,
                        error: Some(e.to_string()),
                    }
                }
            };

            results.push(result);
        }

        results
    }

    pub fn apply_placement(input: &str, placement: &FuzzPlacement, payload: &str) -> String {
        match placement {
            FuzzPlacement::QueryParam(name) => {
                if input.contains('?') {
                    format!("{}&{}={}", input, name, payload)
                } else {
                    format!("{}?{}={}", input, name, payload)
                }
            }
            FuzzPlacement::PostParam(name) => {
                if input.is_empty() {
                    format!("{}={}", name, payload)
                } else {
                    format!("{}&{}={}", input, name, payload)
                }
            }
            FuzzPlacement::PathSegment(idx) => {
                let segments: Vec<&str> = input.split('/').collect();
                let mut out: Vec<String> = Vec::new();
                for (i, seg) in segments.iter().enumerate() {
                    if i == *idx {
                        out.push(payload.to_string());
                    } else {
                        out.push(seg.to_string());
                    }
                }
                out.join("/")
            }
            _ => input.to_string(),
        }
    }

    pub fn mutation_fuzz(input: &str) -> Vec<String> {
        let mut mutations = Vec::new();
        let bytes = input.as_bytes();

        for (i, &byte) in bytes.iter().enumerate() {
            for bit in 0..8 {
                let flipped = byte ^ (1 << bit);
                let mut mutated = bytes.to_vec();
                mutated[i] = flipped;
                if let Ok(s) = String::from_utf8(mutated) {
                    mutations.push(s);
                }
            }
        }

        let interesting: &[u8] = &[0, 255, 127, 1, 254, 0x27, 0x22, 0x3c, 0x3e, 0x26, 0x25, 0x2e, 0x2f, 0x5c];
        for (i, _) in bytes.iter().enumerate() {
            for &val in interesting {
                let mut mutated = bytes.to_vec();
                mutated[i] = val;
                if let Ok(s) = String::from_utf8(mutated) {
                    mutations.push(s);
                }
            }
        }

        if let Ok(num) = input.parse::<i64>() {
            for delta in &[-1i64, 1, -10, 10, -100, 100, -1000, 1000] {
                if let Some(next) = num.checked_add(*delta) {
                    mutations.push(next.to_string());
                }
            }
            mutations.push(i64::MAX.to_string());
            mutations.push(i64::MIN.to_string());
        }

        mutations.push(input.to_string() + &"A".repeat(1000));
        mutations.push(input.to_string() + &"A".repeat(10000));
        mutations.push(input.to_string() + &"<script>alert(1)</script>");
        mutations.push(input.to_string() + &"' OR '1'='1");
        mutations.push(input.to_string() + &"../../etc/passwd");

        mutations.sort();
        mutations.dedup();
        mutations
    }

    pub fn default_wordlist() -> Vec<String> {
        vec![
            "admin".into(),
            "login".into(),
            "register".into(),
            "api".into(),
            "v1".into(),
            "v2".into(),
            "config".into(),
            "backup".into(),
            "debug".into(),
            "test".into(),
            "dev".into(),
            "prod".into(),
            "staging".into(),
            "status".into(),
            "health".into(),
            "metrics".into(),
            "trace".into(),
            "env".into(),
            ".env".into(),
            "db".into(),
            "database".into(),
            "sql".into(),
            "phpmyadmin".into(),
            "wp-admin".into(),
            "administrator".into(),
            "dashboard".into(),
            "private".into(),
            "internal".into(),
            "hidden".into(),
            "secret".into(),
            "token".into(),
            "auth".into(),
            "oauth".into(),
            "callback".into(),
            "redirect".into(),
            "proxy".into(),
            "proxy.pac".into(),
            "crossdomain.xml".into(),
            "clientaccesspolicy.xml".into(),
            "sitemap.xml".into(),
            "robots.txt".into(),
            "README.md".into(),
            "CHANGELOG.md".into(),
            "package.json".into(),
            "Dockerfile".into(),
            "docker-compose.yml".into(),
            ".git/config".into(),
            ".git/HEAD".into(),
            ".svn/entries".into(),
            "WEB-INF/web.xml".into(),
            "id".into(),
            "page".into(),
            "file".into(),
            "filename".into(),
            "path".into(),
            "dir".into(),
            "q".into(),
            "query".into(),
            "search".into(),
            "term".into(),
            "name".into(),
            "user".into(),
            "username".into(),
            "pass".into(),
            "password".into(),
            "email".into(),
            "url".into(),
            "host".into(),
            "port".into(),
        ]
    }
}
