use std::sync::Arc;

use egui::Ui;

use crate::types::HttpEntry;

#[derive(Default)]
pub struct RequestPanel {
    selected_entry: Option<Arc<HttpEntry>>,
    edited_body: String,
    edited_headers: String,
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
                ui.label(req.url.as_str());
                ui.label(&req.http_version);
            });
            ui.separator();

            egui::ScrollArea::vertical().show(ui, |ui| {
                ui.label("Headers:");
                egui::Frame::dark_canvas(ui.style()).show(ui, |ui| {
                    ui.add_sized(
                        ui.available_size(),
                        egui::TextEdit::multiline(&mut self.edited_headers)
                            .desired_rows(8)
                            .font(egui::TextStyle::Monospace),
                    );
                });

                ui.separator();
                ui.label("Body:");
                egui::Frame::dark_canvas(ui.style()).show(ui, |ui| {
                    let mut body_text = String::from_utf8_lossy(&req.body).to_string();
                    ui.add_sized(
                        ui.available_size(),
                        egui::TextEdit::multiline(&mut body_text)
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
