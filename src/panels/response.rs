use std::sync::Arc;

use egui::{Color32, Ui};

use crate::types::HttpEntry;

#[derive(Default)]
pub struct ResponsePanel {
    selected_entry: Option<Arc<HttpEntry>>,
    active_tab: ResponseTab,
}

#[derive(PartialEq)]
enum ResponseTab {
    Headers,
    Body,
    Raw,
    Json,
    Hex,
    Preview,
}

impl Default for ResponseTab {
    fn default() -> Self {
        Self::Headers
    }
}

impl ResponsePanel {
    pub fn show_response(&mut self, entry: &Arc<HttpEntry>) {
        self.selected_entry = Some(entry.clone());
    }

    pub fn ui(&mut self, ui: &mut Ui) {
        ui.heading("Response Viewer");
        ui.separator();

        if let Some(ref entry) = self.selected_entry {
            if let Some(ref resp) = entry.response {
                ui.horizontal(|ui| {
                    let tabs = ["Headers", "Body", "Raw", "JSON", "Hex", "Preview"];
                    for tab_text in &tabs {
                        let tab = match *tab_text {
                            "Headers" => ResponseTab::Headers,
                            "Body" => ResponseTab::Body,
                            "Raw" => ResponseTab::Raw,
                            "JSON" => ResponseTab::Json,
                            "Hex" => ResponseTab::Hex,
                            "Preview" => ResponseTab::Preview,
                            _ => ResponseTab::Body,
                        };
                        if ui.selectable_label(self.active_tab == tab, *tab_text).clicked() {
                            self.active_tab = tab;
                        }
                    }
                });
                ui.separator();

                let status_color = crate::theme::status_color(resp.status_code);
                ui.colored_label(status_color, format!("{} {} {}", resp.status_code, status_reason(resp.status_code), resp.http_version));

                egui::ScrollArea::vertical().show(ui, |ui| {
                    match self.active_tab {
                        ResponseTab::Headers => {
                            egui::Grid::new("resp_headers").striped(true).show(ui, |ui| {
                                for (k, v) in &resp.headers {
                                    ui.colored_label(Color32::from_rgb(0x37, 0x94, 0xFF), k);
                                    ui.label(v);
                                    ui.end_row();
                                }
                            });
                        }
                        ResponseTab::Body => {
                            egui::Frame::dark_canvas(ui.style()).show(ui, |ui| {
                                let mut body_text = String::from_utf8_lossy(&resp.body).to_string();
                                let _resp = egui::TextEdit::multiline(&mut body_text)
                                    .desired_rows(20)
                                    .font(egui::TextStyle::Monospace)
                                    .show(ui);
                            });
                        }
                        ResponseTab::Raw => {
                            egui::Frame::dark_canvas(ui.style()).show(ui, |ui| {
                                let status_line = format!("{} {} {}\r\n", resp.http_version, resp.status_code, status_reason(resp.status_code));
                                let header_text = resp.headers.iter()
                                    .map(|(k, v)| format!("{}: {}", k, v))
                                    .collect::<Vec<_>>()
                                    .join("\r\n");
                                let raw = format!("{}{}\r\n\r\n{}",
                                    status_line, header_text,
                                    String::from_utf8_lossy(&resp.body)
                                );
                                let mut raw_clone = raw;
                                ui.add_sized(
                                    ui.available_size(),
                                    egui::TextEdit::multiline(&mut raw_clone)
                                        .desired_rows(20)
                                        .font(egui::TextStyle::Monospace),
                                );
                            });
                        }
                        ResponseTab::Json => {
                            let body_str = String::from_utf8_lossy(&resp.body);
                            egui::Frame::dark_canvas(ui.style()).show(ui, |ui| {
                                match serde_json::from_str::<serde_json::Value>(&body_str) {
                                    Ok(val) => {
                                        render_json_tree(ui, &val, 0);
                                    }
                                    Err(_) => {
                                        let mut body_clone = body_str.to_string();
                                        ui.add_sized(
                                            ui.available_size(),
                                            egui::TextEdit::multiline(&mut body_clone)
                                                .desired_rows(20)
                                                .font(egui::TextStyle::Monospace),
                                        );
                                    }
                                }
                            });
                        }
                        ResponseTab::Hex => {
                            egui::Frame::dark_canvas(ui.style()).show(ui, |ui| {
                                let hex = hex_dump(&resp.body, 16);
                                let mut hex_clone = hex;
                                ui.add_sized(
                                    ui.available_size(),
                                    egui::TextEdit::multiline(&mut hex_clone)
                                        .desired_rows(20)
                                        .font(egui::TextStyle::Monospace),
                                );
                            });
                        }
                        ResponseTab::Preview => {
                            let body_str = String::from_utf8_lossy(&resp.body);
                            egui::Frame::dark_canvas(ui.style()).show(ui, |ui| {
                                let is_html = resp.headers.iter()
                                    .any(|(k, v)| k.to_lowercase() == "content-type" && v.contains("text/html"));
                                if is_html {
                                    ui.label("HTML Preview (text-only):");
                                    ui.separator();
                                    let text = strip_html_tags(&body_str);
                                    let mut text_clone = text;
                                    ui.add_sized(
                                        ui.available_size(),
                                        egui::TextEdit::multiline(&mut text_clone)
                                            .desired_rows(20)
                                            .font(egui::TextStyle::Monospace),
                                    );
                                } else if resp.headers.iter()
                                    .any(|(k, v)| k.to_lowercase() == "content-type" && v.contains("image"))
                                {
                                    ui.label(format!("Image response ({} bytes)", resp.body.len()));
                                } else {
                                    let mut text_clone = body_str.to_string();
                                    ui.add_sized(
                                        ui.available_size(),
                                        egui::TextEdit::multiline(&mut text_clone)
                                            .desired_rows(20)
                                            .font(egui::TextStyle::Monospace),
                                    );
                                }
                            });
                        }
                    }
                });
            } else {
                ui.label("No response data available");
            }
        } else {
            ui.label("Select an entry from History to view response");
        }
    }
}

fn render_json_tree(ui: &mut Ui, val: &serde_json::Value, depth: usize) {
    if depth > 20 {
        ui.label("... (max depth)");
        return;
    }
    match val {
        serde_json::Value::Null => {
            ui.colored_label(Color32::GRAY, "null");
        }
        serde_json::Value::Bool(b) => {
            ui.colored_label(Color32::from_rgb(0x56, 0xD3, 0x64), b.to_string());
        }
        serde_json::Value::Number(n) => {
            ui.colored_label(Color32::from_rgb(0x6C, 0x99, 0xBB), n.to_string());
        }
        serde_json::Value::String(s) => {
            ui.colored_label(Color32::from_rgb(0xCE, 0x91, 0x78), format!("\"{}\"", s));
        }
        serde_json::Value::Array(arr) => {
            if arr.is_empty() {
                ui.label("[]");
            } else {
                ui.label("[");
                for item in arr {
                    ui.horizontal(|ui| {
                        ui.label("  ");
                        render_json_tree(ui, item, depth + 1);
                    });
                }
                ui.label("]");
            }
        }
        serde_json::Value::Object(obj) => {
            if obj.is_empty() {
                ui.label("{}");
            } else {
                ui.label("{");
                for (key, value) in obj {
                    ui.horizontal(|ui| {
                        ui.colored_label(Color32::from_rgb(0x37, 0x94, 0xFF), format!("\"{}\": ", key));
                        render_json_tree(ui, value, depth + 1);
                    });
                }
                ui.label("}");
            }
        }
    }
}

fn hex_dump(data: &[u8], width: usize) -> String {
    let mut out = String::new();
    for (i, chunk) in data.chunks(width).enumerate() {
        out.push_str(&format!("{:08x}  ", i * width));
        for (j, byte) in chunk.iter().enumerate() {
            if j == 8 {
                out.push(' ');
            }
            out.push_str(&format!("{:02x} ", byte));
        }
        if chunk.len() < width {
            for _ in 0..(width - chunk.len()) {
                out.push_str("   ");
            }
        }
        out.push_str(" |");
        for byte in chunk {
            if byte.is_ascii_graphic() || *byte == b' ' {
                out.push(*byte as char);
            } else {
                out.push('.');
            }
        }
        out.push_str("|\n");
    }
    out
}

fn strip_html_tags(html: &str) -> String {
    let mut result = String::new();
    let mut in_tag = false;
    for c in html.chars() {
        match c {
            '<' => in_tag = true,
            '>' => in_tag = false,
            _ if !in_tag => result.push(c),
            _ => {}
        }
    }
    result
}

fn status_reason(code: u16) -> &'static str {
    match code {
        200 => "OK", 201 => "Created", 202 => "Accepted", 204 => "No Content",
        301 => "Moved Permanently", 302 => "Found", 303 => "See Other",
        304 => "Not Modified", 307 => "Temporary Redirect", 308 => "Permanent Redirect",
        400 => "Bad Request", 401 => "Unauthorized", 402 => "Payment Required",
        403 => "Forbidden", 404 => "Not Found", 405 => "Method Not Allowed",
        406 => "Not Acceptable", 407 => "Proxy Auth Required", 408 => "Request Timeout",
        409 => "Conflict", 410 => "Gone", 411 => "Length Required", 412 => "Precondition Failed",
        413 => "Payload Too Large", 414 => "URI Too Long", 415 => "Unsupported Media Type",
        416 => "Range Not Satisfiable", 417 => "Expectation Failed",
        418 => "I'm a Teapot",
        422 => "Unprocessable Entity", 425 => "Too Early", 426 => "Upgrade Required",
        429 => "Too Many Requests",
        431 => "Request Header Fields Too Large",
        500 => "Internal Server Error", 501 => "Not Implemented", 502 => "Bad Gateway",
        503 => "Service Unavailable", 504 => "Gateway Timeout", 505 => "HTTP Version Not Supported",
        _ => "Unknown",
    }
}
