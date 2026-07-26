use std::collections::BTreeMap;
use std::sync::Arc;

use egui::Ui;

use crate::types::HttpEntry;

#[derive(Default)]
pub struct SiteMapPanel {
    roots: Vec<String>,
    tree: BTreeMap<String, Vec<String>>,
    filter: String,
}

impl SiteMapPanel {
    pub fn update(&mut self, entries: &[Arc<HttpEntry>]) {
        self.tree.clear();
        self.roots.clear();

        for entry in entries {
            if let Some(host) = entry.request.url.host_str() {
                let path = entry.request.url.path().to_string();
                self.tree.entry(host.to_string()).or_default().push(path);
                if !self.roots.contains(&host.to_string()) {
                    self.roots.push(host.to_string());
                }
            }
        }

        for paths in self.tree.values_mut() {
            paths.sort();
            paths.dedup();
        }
        self.roots.sort();
    }

    pub fn ui(&mut self, ui: &mut Ui) {
        ui.heading("Site Map");
        ui.separator();

        ui.add(egui::TextEdit::singleline(&mut self.filter).hint_text("Filter..."));
        ui.separator();

        egui::ScrollArea::vertical().show(ui, |ui| {
            let filter_lower = self.filter.to_lowercase();

            for host in &self.roots {
                if !filter_lower.is_empty() && !host.to_lowercase().contains(&filter_lower) {
                    continue;
                }

                let collapsed_id = ui.make_persistent_id(format!("host_{}", host));
                let resp = egui::collapsing_header::CollapsingState::load_with_default_open(
                    ui.ctx(),
                    collapsed_id,
                    true,
                );

                resp.show_header(ui, |ui| {
                    ui.label(format!("▼ {}", host));
                })
                .body(|ui| {
                    if let Some(paths) = self.tree.get(host) {
                        for path in paths {
                            if !filter_lower.is_empty() && !path.to_lowercase().contains(&filter_lower) {
                                continue;
                            }

                            let indent = path.matches('/').count().saturating_sub(1);
                            let prefix = if indent == 0 {
                                "├── ".to_string()
                            } else {
                                format!("│{}└── ", "   ".repeat(indent))
                            };

                            let method_color = crate::theme::method_color(
                                if path.contains("/api") { "POST" } else { "GET" }
                            );
                            ui.colored_label(method_color, format!("{} {}", prefix, path));
                        }
                    }
                });
            }
        });
    }
}
