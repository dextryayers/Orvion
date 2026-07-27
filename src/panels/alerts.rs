use egui::Ui;

use crate::storage::alerts::AlertStore;
use crate::theme;
use crate::types::{AlertStatus, Severity};

pub struct AlertsPanel {
    filter_severity: Option<Severity>,
    _filter_status: Option<AlertStatus>,
    search_text: String,
}

impl Default for AlertsPanel {
    fn default() -> Self {
        Self {
            filter_severity: None,
            _filter_status: None,
            search_text: String::new(),
        }
    }
}

impl AlertsPanel {
    pub fn ui(&mut self, ui: &mut Ui, alert_store: &AlertStore) {
        ui.heading("Alerts");
        ui.separator();

        ui.horizontal(|ui| {
            ui.add(egui::TextEdit::singleline(&mut self.search_text).hint_text("Search...").desired_width(120.0));

            ui.label("Severity:");
            let severities = ["All", "Critical", "High", "Medium", "Low", "Info"];
            egui::ComboBox::from_id_salt("severity_filter")
                .selected_text(self.filter_severity.as_ref().map(|s| s.as_str()).unwrap_or("All"))
                .show_ui(ui, |ui| {
                    for s in &severities {
                        let selected = if *s == "All" {
                            self.filter_severity.is_none()
                        } else {
                            self.filter_severity.as_ref().map(|fs| fs.as_str() == *s).unwrap_or(false)
                        };
                        if ui.selectable_label(selected, *s).clicked() {
                            self.filter_severity = if *s == "All" { None } else { Some(Severity::from_str(s)) };
                        }
                    }
                });
        });
        ui.separator();

        let alerts = alert_store.all();
        if alerts.is_empty() {
            ui.label("No alerts generated yet");
            return;
        }

        egui::ScrollArea::vertical().show(ui, |ui| {
            egui::Grid::new("alerts_grid")
                .striped(true)
                .min_col_width(80.0)
                .show(ui, |ui| {
                    ui.strong("Severity");
                    ui.strong("Title");
                    ui.strong("Endpoint");
                    ui.strong("CWE");
                    ui.strong("Status");
                    ui.end_row();

                    for alert_ref in &alerts {
                        let alert = alert_ref.read();
                        let alert = &*alert;

                        if let Some(ref sev) = self.filter_severity {
                            if alert.severity != *sev { continue; }
                        }
                        if !self.search_text.is_empty() {
                            let q = self.search_text.to_lowercase();
                            if !alert.title.to_lowercase().contains(&q)
                                && !alert.endpoint.to_lowercase().contains(&q)
                            { continue; }
                        }

                        let sev_color = theme::severity_color(&alert.severity);
                        ui.colored_label(sev_color, alert.severity.as_str());

                        ui.label(&alert.title);

                        let endpoint_short = if alert.endpoint.len() > 40 {
                            format!("{}...", &alert.endpoint[..37])
                        } else {
                            alert.endpoint.clone()
                        };
                        ui.label(endpoint_short);

                        ui.label(alert.cwe_id.map(|c| format!("CWE-{}", c)).unwrap_or_default());

                        let status_color = match alert.status {
                            AlertStatus::Open => egui::Color32::YELLOW,
                            AlertStatus::Confirmed => egui::Color32::RED,
                            AlertStatus::FalsePositive => egui::Color32::GRAY,
                            AlertStatus::Closed => egui::Color32::GREEN,
                            _ => egui::Color32::WHITE,
                        };
                        ui.colored_label(status_color, alert.status.as_str());
                        ui.end_row();
                    }
                });
        });
    }
}
