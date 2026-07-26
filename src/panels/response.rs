use std::sync::Arc;

use egui::Ui;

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
                    let tabs = ["Headers", "Body", "Raw"];
                    for tab_text in &tabs {
                        let tab = match *tab_text {
                            "Headers" => ResponseTab::Headers,
                            "Body" => ResponseTab::Body,
                            "Raw" => ResponseTab::Raw,
                            _ => ResponseTab::Json,
                        };
                        if ui.selectable_label(self.active_tab == tab, *tab_text).clicked() {
                            self.active_tab = tab;
                        }
                    }
                });
                ui.separator();

                let status_color = crate::theme::status_color(resp.status_code);
                ui.colored_label(status_color, format!("{} {}", resp.status_code, resp.http_version));

                egui::ScrollArea::vertical().show(ui, |ui| {
                    match self.active_tab {
                        ResponseTab::Headers => {
                            egui::Grid::new("resp_headers").striped(true).show(ui, |ui| {
                                for (k, v) in &resp.headers {
                                    ui.colored_label(egui::Color32::from_rgb(0x37, 0x94, 0xFF), k);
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
                            // JSON tab -- handled by json viewer
                            let body_str = String::from_utf8_lossy(&resp.body);
                            egui::Frame::dark_canvas(ui.style()).show(ui, |ui| {
                                let mut body_clone = body_str.to_string();
                                ui.add_sized(
                                    ui.available_size(),
                                    egui::TextEdit::multiline(&mut body_clone)
                                        .desired_rows(20)
                                        .font(egui::TextStyle::Monospace),
                                );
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

fn status_reason(code: u16) -> &'static str {
    match code {
        200 => "OK", 201 => "Created", 204 => "No Content",
        301 => "Moved Permanently", 302 => "Found", 304 => "Not Modified",
        400 => "Bad Request", 401 => "Unauthorized", 403 => "Forbidden",
        404 => "Not Found", 405 => "Method Not Allowed", 408 => "Request Timeout",
        429 => "Too Many Requests",
        500 => "Internal Server Error", 502 => "Bad Gateway",
        503 => "Service Unavailable", 504 => "Gateway Timeout",
        _ => "Unknown",
    }
}
