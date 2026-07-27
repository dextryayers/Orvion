use std::sync::Arc;

use egui::{Color32, Ui};

use crate::types::HttpEntry;

#[derive(Default)]
pub struct RequestPanel {
    selected_entry: Option<Arc<HttpEntry>>,
    pub edited_body: String,
    pub edited_headers: String,
    show_param_table: bool,
}

impl RequestPanel {
    pub fn show_request(&mut self, entry: &Arc<HttpEntry>) {
        self.selected_entry = Some(entry.clone());
        self.edited_body = String::from_utf8_lossy(&entry.request.body).to_string();
        self.edited_headers = entry.request.headers.iter()
            .map(|(k, v)| format!("{}: {}", k, v))
            .collect::<Vec<_>>()
            .join("\n");
    }

    pub fn ui(&mut self, ui: &mut Ui) {
        ui.heading("Request Editor");
        ui.separator();

        if let Some(ref entry) = self.selected_entry {
            let req = &entry.request;

            ui.horizontal(|ui| {
                let method_color = crate::theme::method_color(&req.method);
                ui.colored_label(method_color, &req.method);
                ui.colored_label(Color32::from_rgb(0xCE, 0xCE, 0xCE), req.url.as_str());
                ui.label(&req.http_version);

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button("Send to Repeater").clicked() {
                        // handled by app.rs if present
                    }
                    ui.checkbox(&mut self.show_param_table, "Params");
                });
            });
            ui.separator();

            if self.show_param_table {
                ui.label("Parameters:");
                let params = parse_query_params(req.url.query().unwrap_or(""));
                egui::Grid::new("req_params").striped(true).show(ui, |ui| {
                    ui.colored_label(Color32::GOLD, "Key");
                    ui.colored_label(Color32::GOLD, "Value");
                    ui.end_row();
                    for (k, v) in &params {
                        let mut key = k.clone();
                        let mut val = v.clone();
                        ui.add(egui::TextEdit::singleline(&mut key).desired_width(120.0));
                        ui.add(egui::TextEdit::singleline(&mut val).desired_width(300.0));
                        ui.end_row();
                    }
                });
                ui.separator();
            }

            egui::ScrollArea::vertical().show(ui, |ui| {
                ui.label("Headers:");
                egui::Frame::dark_canvas(ui.style()).show(ui, |ui| {
                let _resp = egui::TextEdit::multiline(&mut self.edited_headers)
                    .desired_rows(6)
                    .font(egui::TextStyle::Monospace)
                    .show(ui);
                });

                ui.separator();
                ui.label("Body:");
                egui::Frame::dark_canvas(ui.style()).show(ui, |ui| {
                    ui.add_sized(
                        ui.available_size(),
                        egui::TextEdit::multiline(&mut self.edited_body)
                            .desired_rows(12)
                            .font(egui::TextStyle::Monospace),
                    );
                });
            });
        } else {
            ui.label("Select a request from History or Site Map");
        }
    }
}

fn parse_query_params(query: &str) -> Vec<(String, String)> {
    url::form_urlencoded::parse(query.as_bytes())
        .map(|(k, v)| (k.to_string(), v.to_string()))
        .collect()
}
