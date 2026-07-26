use serde::{Deserialize, Serialize};
use std::sync::Arc;
use url::Url;

pub type EntryId = u64;
pub type AlertId = u64;
pub type TaskId = u64;

#[derive(Clone, Debug)]
pub struct HttpEntry {
    pub id: EntryId,
    pub request: Arc<RequestData>,
    pub response: Option<Arc<ResponseData>>,
    pub websocket_messages: Vec<Arc<WebSocketMessage>>,
    pub timestamp: i64,
    pub timing_ms: u64,
    pub source: RequestSource,
    pub tls_info: Option<TlsInfo>,
    pub tags: Vec<String>,
    pub notes: Option<String>,
    pub in_scope: bool,
}

#[derive(Clone, Debug)]
pub struct RequestData {
    pub method: String,
    pub url: Url,
    pub http_version: String,
    pub headers: Vec<(String, String)>,
    pub body: Vec<u8>,
    pub content_type: Option<String>,
    pub content_length: Option<usize>,
}

#[derive(Clone, Debug)]
pub struct ResponseData {
    pub status_code: u16,
    pub http_version: String,
    pub headers: Vec<(String, String)>,
    pub body: Vec<u8>,
    pub content_type: Option<String>,
    pub content_length: Option<usize>,
}

#[derive(Clone, Debug)]
pub struct WebSocketMessage {
    pub direction: WsDirection,
    pub opcode: u8,
    pub payload: Vec<u8>,
    pub timestamp: i64,
}

#[derive(Clone, Debug, PartialEq)]
pub enum WsDirection {
    Sent,
    Received,
}

#[derive(Clone, Debug)]
pub enum RequestSource {
    Browser,
    Repeater,
    Scanner,
    Fuzzer,
    Import,
}

#[derive(Clone, Debug)]
pub struct TlsInfo {
    pub version: String,
    pub cipher_suite: String,
    pub sni: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Alert {
    pub id: AlertId,
    pub title: String,
    pub description: String,
    pub severity: Severity,
    pub confidence: Confidence,
    pub cwe_id: Option<u32>,
    pub wasc_id: Option<u32>,
    pub endpoint: String,
    pub parameter: Option<String>,
    pub payload: Option<String>,
    pub request_id: Option<EntryId>,
    pub response_id: Option<EntryId>,
    pub timestamp: i64,
    pub status: AlertStatus,
    pub remediation: Option<String>,
    pub references: Vec<String>,
    pub plugin_id: Option<String>,
    pub tags: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Severity {
    Informational = 0,
    Low = 1,
    Medium = 2,
    High = 3,
    Critical = 4,
}

impl Severity {
    pub fn as_str(&self) -> &'static str {
        match self {
            Severity::Informational => "Informational",
            Severity::Low => "Low",
            Severity::Medium => "Medium",
            Severity::High => "High",
            Severity::Critical => "Critical",
        }
    }

    pub fn from_str(s: &str) -> Self {
        match s.to_lowercase().as_str() {
            "critical" => Severity::Critical,
            "high" => Severity::High,
            "medium" => Severity::Medium,
            "low" => Severity::Low,
            _ => Severity::Informational,
        }
    }

    pub fn ordinal(&self) -> u8 {
        match self {
            Severity::Informational => 0,
            Severity::Low => 1,
            Severity::Medium => 2,
            Severity::High => 3,
            Severity::Critical => 4,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Confidence {
    Tentative = 1,
    Firm = 2,
    Certain = 3,
}

impl Confidence {
    pub fn as_str(&self) -> &'static str {
        match self {
            Confidence::Tentative => "Tentative",
            Confidence::Firm => "Firm",
            Confidence::Certain => "Certain",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum AlertStatus {
    Open,
    InProgress,
    Confirmed,
    FalsePositive,
    Accepted,
    Closed,
}

impl AlertStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            AlertStatus::Open => "Open",
            AlertStatus::InProgress => "In Progress",
            AlertStatus::Confirmed => "Confirmed",
            AlertStatus::FalsePositive => "False Positive",
            AlertStatus::Accepted => "Accepted",
            AlertStatus::Closed => "Closed",
        }
    }
}

#[derive(Clone, Debug)]
pub struct ScanTask {
    pub id: TaskId,
    pub module: String,
    pub target_url: Url,
    pub parameters: Vec<String>,
    pub status: TaskStatus,
    pub progress: f32,
    pub requests_sent: u64,
    pub duration_secs: u64,
    pub alerts_found: u64,
}

#[derive(Clone, Debug, PartialEq)]
pub enum TaskStatus {
    Queued,
    Running,
    Paused,
    Completed,
    Cancelled,
    Failed(String),
}

impl TaskStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            TaskStatus::Queued => "Queued",
            TaskStatus::Running => "Running",
            TaskStatus::Paused => "Paused",
            TaskStatus::Completed => "Completed",
            TaskStatus::Cancelled => "Cancelled",
            TaskStatus::Failed(_) => "Failed",
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Project {
    pub name: String,
    pub version: u32,
    pub created_at: i64,
    pub updated_at: i64,
    pub scope: ScopeDefinition,
    pub tags: Vec<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ScopeDefinition {
    pub include_patterns: Vec<String>,
    pub exclude_patterns: Vec<String>,
    pub include_paths: Vec<String>,
    pub exclude_paths: Vec<String>,
    pub max_depth: usize,
}

impl Default for ScopeDefinition {
    fn default() -> Self {
        Self {
            include_patterns: vec!["*".to_string()],
            exclude_patterns: vec![],
            include_paths: vec![],
            exclude_paths: vec![
                "*.css", "*.js", "*.png", "*.jpg", "*.jpeg",
                "*.gif", "*.svg", "*.ico", "*.woff", "*.woff2", "*.ttf",
            ].into_iter().map(|s| s.to_string()).collect(),
            max_depth: 10,
        }
    }
}

#[derive(Clone, Debug)]
pub enum Event {
    NewHttpEntry(HttpEntry),
    NewAlert(Alert),
    AlertStatusChanged(AlertId, AlertStatus),
    ScanTaskUpdate(ScanTask),
    ScanTaskCompleted(TaskId),
    ScanProgress(TaskId, f32, u64, u64),
    ProxyStatusChanged(bool, u16),
    ProjectLoaded(String),
    ProjectSaved(String),
    LogMessage(LogLevel, String),
}

#[derive(Clone, Debug)]
pub enum LogLevel {
    Debug,
    Info,
    Warning,
    Error,
}
