use std::sync::Arc;

use egui::Ui;
use tokio::sync::{mpsc, Mutex};

use crate::utils::http_client::{HttpClient, RepeaterResponse};

#[derive(Clone)]
struct RepeaterTabData {
    id: u64,
    label: String,
    method: String,
    url: String,
    headers: String,
    body: String,
    response: Option<RepeaterResponse>,
    response_body_text: String,
    timing_ms: u64,
    send_count: u64,
    selected_tab: ResponseTab,
}

#[derive(Clone, PartialEq)]
enum ResponseTab {
    Body,
    Headers,
    Raw,
}

impl Default for RepeaterTabData {
    fn default() -> Self {
        Self {
            id: 1,
            label: "Request #1".to_string(),
            method: "GET".to_string(),
            url: String::new(),
            headers: "Host: example.com\nUser-Agent: Orvion/1.0".to_string(),
            body: String::new(),
            response: None,
            response_body_text: String::new(),
            timing_ms: 0,
            send_count: 0,
            selected_tab: ResponseTab::Body,
        }
    }
}

struct PendingSend {
    tab_id: u64,
    method: String,
    url: String,
    headers: Vec<(String, String)>,
    body: Vec<u8>,
}

pub struct RepeaterPanel {
    tabs: Vec<RepeaterTabData>,
    active_tab: usize,
    next_id: u64,
    sending: bool,
    _client: Arc<Mutex<HttpClient>>,
    pending_tx: mpsc::UnboundedSender<PendingSend>,
    response_rx: mpsc::UnboundedReceiver<(u64, Result<RepeaterResponse, String>)>,
    methods: [&'static str; 7],
}

impl Default for RepeaterPanel {
    fn default() -> Self {
        let (pending_tx, mut pending_rx) = mpsc::unbounded_channel::<PendingSend>();
        let (response_tx, response_rx) = mpsc::unbounded_channel();
        let client = Arc::new(Mutex::new(HttpClient::new()));

        let client_clone = client.clone();
        tokio::spawn(async move {
            while let Some(msg) = pending_rx.recv().await {
                let client = client_clone.lock().await;
                let result = client
                    .send_request(&msg.method, &msg.url, &msg.headers, &msg.body)
                    .await;
                let _ = response_tx.send((msg.tab_id, result));
            }
        });

        Self {
            tabs: vec![RepeaterTabData::default()],
            active_tab: 0,
            next_id: 2,
            sending: false,
            _client: client,
            pending_tx,
            response_rx,
            methods: ["GET", "POST", "PUT", "DELETE", "PATCH", "OPTIONS", "HEAD"],
        }
    }
}

impl RepeaterPanel {
    pub fn send_to_repeater(
        &mut self,
        method: &str,
        url: &str,
        headers: &[(String, String)],
        body: &[u8],
    ) {
        let id = self.next_id;
        self.next_id += 1;

        let header_str = headers
            .iter()
            .map(|(k, v)| format!("{k}: {v}"))
            .collect::<Vec<_>>()
            .join("\n");

        let body_str = String::from_utf8_lossy(body).to_string();

        let tab = RepeaterTabData {
            id,
            label: format!("Request #{id}"),
            method: method.to_string(),
            url: url.to_string(),
            headers: header_str,
            body: body_str,
            ..Default::default()
        };

        self.tabs.push(tab);
        self.active_tab = self.tabs.len() - 1;
    }

    fn drain_responses(&mut self) {
        while let Ok((tab_id, result)) = self.response_rx.try_recv() {
            if let Some(tab) = self.tabs.iter_mut().find(|t| t.id == tab_id) {
                match result {
                    Ok(resp) => {
                        tab.response_body_text = String::from_utf8_lossy(&resp.body).to_string();
                        tab.timing_ms = resp.timing_ms;
                        tab.send_count += 1;
                        tab.response = Some(resp);
                    }
                    Err(e) => {
                        tab.response_body_text = format!("Error: {e}");
                        tab.response = Some(RepeaterResponse {
                            status_code: 0,
                            headers: vec![],
                            body: e.into_bytes(),
                            timing_ms: 0,
                        });
                    }
                }
            }
            self.sending = false;
        }
    }

    pub fn ui(&mut self, ui: &mut Ui) {
        self.drain_responses();

        ui.heading("Repeater");
        ui.separator();

        if self.tabs.is_empty() {
            self.tabs.push(RepeaterTabData::default());
        }

        let active = self.active_tab.min(self.tabs.len().saturating_sub(1));

        ui.horizontal(|ui| {
            for (i, tab) in self.tabs.iter().enumerate() {
                let resp = ui.selectable_label(i == active, &tab.label);
                if resp.clicked() {
                    self.active_tab = i;
                }
                if i == active && self.tabs.len() > 1 {
                    if ui.button("✕").clicked() {
                        self.tabs.remove(i);
                        self.active_tab = self.active_tab.min(self.tabs.len().saturating_sub(1));
                        return;
                    }
                }
            }
            if ui.button("+").clicked() {
                let id = self.next_id;
                self.next_id += 1;
                self.tabs.push(RepeaterTabData {
                    id,
                    label: format!("Request #{id}"),
                    ..Default::default()
                });
                self.active_tab = self.tabs.len() - 1;
            }
        });

        ui.separator();

        let _tab_id = self.tabs[active].id;
        let tab = &mut self.tabs[active];

        egui::ScrollArea::vertical()
            .id_salt("repeater_request")
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label("Method:");
                    egui::ComboBox::from_id_salt("method")
                        .selected_text(&tab.method)
                        .show_ui(ui, |ui| {
                            for m in &self.methods {
                                ui.selectable_value(&mut tab.method, m.to_string(), *m);
                            }
                        });
                    ui.label("URL:");
                    ui.add(
                        egui::TextEdit::singleline(&mut tab.url)
                            .hint_text("https://example.com/path")
                            .desired_width(f32::INFINITY),
                    );
                });

                ui.label("Headers:");
                egui::ScrollArea::vertical()
                    .max_height(120.0)
                    .show(ui, |ui| {
                        egui::TextEdit::multiline(&mut tab.headers)
                            .desired_rows(5)
                            .font(egui::TextStyle::Monospace)
                            .show(ui);
                    });

                ui.label("Body:");
                egui::ScrollArea::vertical()
                    .max_height(150.0)
                    .show(ui, |ui| {
                        egui::TextEdit::multiline(&mut tab.body)
                            .desired_rows(6)
                            .font(egui::TextStyle::Monospace)
                            .show(ui);
                    });

                ui.horizontal(|ui| {
                    let can_send = !self.sending && !tab.url.is_empty();
                    if ui
                        .add_enabled(can_send, egui::Button::new("▶ Send"))
                        .clicked()
                    {
                        self.sending = true;
                        let headers = parse_headers(&tab.headers);
                        let body_bytes = tab.body.as_bytes().to_vec();
                        let _ = self.pending_tx.send(PendingSend {
                            tab_id: tab.id,
                            method: tab.method.clone(),
                            url: tab.url.clone(),
                            headers,
                            body: body_bytes,
                        });
                    }

                    if let Some(ref resp) = tab.response {
                        ui.label(format!(
                            "Status: {}  |  {} ms  |  {} bytes  |  Sent: {}",
                            resp.status_code,
                            tab.timing_ms,
                            resp.body.len(),
                            tab.send_count
                        ));
                    }
                });
            });

        ui.separator();

        if let Some(ref resp) = tab.response.clone() {
            ui.horizontal(|ui| {
                ui.selectable_value(&mut tab.selected_tab, ResponseTab::Body, "Body");
                ui.selectable_value(&mut tab.selected_tab, ResponseTab::Headers, "Headers");
                ui.selectable_value(&mut tab.selected_tab, ResponseTab::Raw, "Raw");
            });
            ui.separator();

            egui::ScrollArea::vertical()
                .id_salt("repeater_response")
                .show(ui, |ui| {
                    match tab.selected_tab {
                        ResponseTab::Body => {
                            let mut body = tab.response_body_text.clone();
                            egui::TextEdit::multiline(&mut body)
                                .desired_rows(15)
                                .font(egui::TextStyle::Monospace)
                                .show(ui);
                        }
                        ResponseTab::Headers => {
                            let mut header_text = resp
                                .headers
                                .iter()
                                .map(|(k, v)| format!("{k}: {v}"))
                                .collect::<Vec<_>>()
                                .join("\n");
                            egui::TextEdit::multiline(&mut header_text)
                                .desired_rows(10)
                                .font(egui::TextStyle::Monospace)
                                .show(ui);
                        }
                        ResponseTab::Raw => {
                            let status_line = format!(
                                "HTTP/1.1 {} {}\r\n",
                                resp.status_code,
                                status_reason(resp.status_code)
                            );
                            let header_text = resp
                                .headers
                                .iter()
                                .map(|(k, v)| format!("{k}: {v}"))
                                .collect::<Vec<_>>()
                                .join("\r\n");
                            let body_str = String::from_utf8_lossy(&resp.body);
                            let raw = format!("{status_line}{header_text}\r\n\r\n{body_str}");
                            let mut raw_clone = raw;
                            egui::TextEdit::multiline(&mut raw_clone)
                                .desired_rows(15)
                                .font(egui::TextStyle::Monospace)
                                .show(ui);
                        }
                    }
                });
        } else {
            ui.vertical_centered(|ui| {
                ui.add_space(40.0);
                ui.label("Enter a URL and click Send");
                ui.add_space(40.0);
            });
        }
    }
}

fn parse_headers(header_str: &str) -> Vec<(String, String)> {
    header_str
        .lines()
        .filter_map(|line| {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') || line.starts_with("//") {
                return None;
            }
            let colon_pos = line.find(':')?;
            let key = line[..colon_pos].trim().to_string();
            let value = line[colon_pos + 1..].trim().to_string();
            if key.is_empty() {
                return None;
            }
            Some((key, value))
        })
        .collect()
}

fn status_reason(code: u16) -> &'static str {
    match code {
        100 => "Continue",
        101 => "Switching Protocols",
        200 => "OK",
        201 => "Created",
        204 => "No Content",
        301 => "Moved Permanently",
        302 => "Found",
        304 => "Not Modified",
        400 => "Bad Request",
        401 => "Unauthorized",
        403 => "Forbidden",
        404 => "Not Found",
        405 => "Method Not Allowed",
        408 => "Request Timeout",
        429 => "Too Many Requests",
        500 => "Internal Server Error",
        502 => "Bad Gateway",
        503 => "Service Unavailable",
        _ => "Unknown",
    }
}
