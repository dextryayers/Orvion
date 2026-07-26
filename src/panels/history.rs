use std::sync::Arc;

use egui::{Ui, Vec2};

use crate::types::HttpEntry;
use crate::utils::http;

#[derive(Default)]
pub struct HistoryPanel {
    entries: Vec<Arc<HttpEntry>>,
    selected_id: Option<u64>,
    search_text: String,
    show_scope_only: bool,
}

impl HistoryPanel {
    pub fn update(&mut self, entries: Vec<Arc<HttpEntry>>) {
        self.entries = entries;
    }

    pub fn selected_entry(&self) -> Option<Arc<HttpEntry>> {
        self.selected_id.and_then(|id| self.entries.iter().find(|e| e.id == id).cloned())
    }

    pub fn ui(&mut self, ui: &mut Ui) -> Option<Arc<HttpEntry>> {
        let mut clicked = None;

        ui.heading("HTTP History");
        ui.separator();

        ui.horizontal(|ui| {
            ui.add(egui::TextEdit::singleline(&mut self.search_text).hint_text("Search...").desired_width(150.0));
            ui.checkbox(&mut self.show_scope_only, "In Scope");
        });
        ui.separator();

        egui::ScrollArea::vertical().show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.strong("ID"); ui.separator();
                ui.strong("Method"); ui.separator();
                ui.strong("Status"); ui.separator();
                ui.strong("URL"); ui.separator();
                ui.strong("Time"); ui.separator();
                ui.strong("Size"); ui.separator();
                ui.strong("Source"); ui.separator();
            });
            ui.separator();

            let filtered: Vec<_> = self.entries.iter()
                .filter(|e| {
                    if self.show_scope_only && !e.in_scope { return false; }
                    if !self.search_text.is_empty() {
                        let q = self.search_text.to_lowercase();
                        if !e.request.url.as_str().to_lowercase().contains(&q)
                            && !e.request.method.to_lowercase().contains(&q)
                        {
                            return false;
                        }
                    }
                    true
                })
                .collect();

            let row_height = 20.0;
            for entry in &filtered {
                let selected = self.selected_id == Some(entry.id);

                let (id, row_rect) = ui.allocate_space(Vec2::new(ui.available_width(), row_height));

                if selected {
                    ui.painter().rect_filled(row_rect, 0.0, ui.visuals().selection.bg_fill);
                }

                let resp = ui.interact(row_rect, id, egui::Sense::click());

                ui.horizontal(|ui| {
                    ui.set_min_height(row_height);
                    ui.label(format!("{:04}", entry.id));
                    ui.colored_label(crate::theme::method_color(&entry.request.method), &entry.request.method);
                    if let Some(ref resp_data) = entry.response {
                        ui.colored_label(crate::theme::status_color(resp_data.status_code), resp_data.status_code.to_string());
                    } else {
                        ui.label("...");
                    }
                    let url_str = entry.request.url.as_str();
                    let display_url = if url_str.len() > 60 {
                        format!("{}...", &url_str[..57])
                    } else {
                        url_str.to_string()
                    };
                    ui.label(display_url);
                    ui.label(http::format_duration_ms(entry.timing_ms));
                    if let Some(ref resp_data) = entry.response {
                        ui.label(http::format_bytes_size(resp_data.body.len()));
                    } else {
                        ui.label("0 B");
                    }
                    ui.label(match entry.source {
                        crate::types::RequestSource::Browser => "Browser",
                        crate::types::RequestSource::Scanner => "Scanner",
                        crate::types::RequestSource::Repeater => "Repeater",
                        crate::types::RequestSource::Fuzzer => "Fuzzer",
                        crate::types::RequestSource::Import => "Import",
                    });
                });

                if resp.clicked() {
                    self.selected_id = Some(entry.id);
                    clicked = Some((*entry).clone());
                }
            }
        });

        clicked
    }
}
