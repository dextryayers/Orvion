use std::sync::Arc;

use egui::Ui;

use crate::types::HttpEntry;

#[derive(Default)]
pub struct InspectorPanel {
    selected_entry: Option<Arc<HttpEntry>>,
}

impl InspectorPanel {
    pub fn inspect(&mut self, entry: &Arc<HttpEntry>) {
        self.selected_entry = Some(entry.clone());
    }

    pub fn ui(&mut self, ui: &mut Ui) {
        ui.heading("Inspector");
        ui.separator();

        if let Some(ref entry) = self.selected_entry {
            let req = &entry.request;
            egui::Grid::new("inspector_grid")
                .striped(true)
                .min_col_width(80.0)
                .show(ui, |ui| {
                    ui.label("URL:");
                    ui.label(req.url.as_str());
                    ui.end_row();

                    ui.label("Method:");
                    let method_color = crate::theme::method_color(&req.method);
                    ui.colored_label(method_color, &req.method);
                    ui.end_row();

                    if let Some(ref resp) = entry.response {
                        ui.label("Status:");
                        let status_color = crate::theme::status_color(resp.status_code);
                        ui.colored_label(status_color, resp.status_code.to_string());
                        ui.end_row();

                        ui.label("Size:");
                        ui.label(crate::utils::http::format_bytes_size(resp.body.len()));
                        ui.end_row();

                        ui.label("Time:");
                        ui.label(crate::utils::http::format_duration_ms(entry.timing_ms));
                        ui.end_row();
                    }

                    ui.label("Host:");
                    ui.label(req.url.host_str().unwrap_or("unknown"));
                    ui.end_row();

                    ui.label("Path:");
                    ui.label(req.url.path());
                    ui.end_row();

                    ui.label("Content-Type:");
                    ui.label(req.content_type.as_deref().unwrap_or("N/A"));
                    ui.end_row();
                });

            ui.separator();
            ui.heading("Summary");
            ui.label(format!("Headers: {}", req.headers.len()));
            ui.label(format!("Body: {}", crate::utils::http::format_bytes_size(req.body.len())));
            if let Some(ref resp) = entry.response {
                ui.label(format!("Response Headers: {}", resp.headers.len()));
                ui.label(format!("Response Body: {}", crate::utils::http::format_bytes_size(resp.body.len())));
            }

            ui.separator();
            ui.heading("Tags");
            for tag in &entry.tags {
                ui.label(format!("#{}", tag));
            }
        } else {
            ui.label("Select a request to inspect");
        }
    }
}
