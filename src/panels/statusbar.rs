use egui::Ui;

#[derive(Default)]
pub struct StatusBarPanel {
    pub proxy_running: bool,
    pub proxy_port: u16,
    pub history_count: usize,
    pub alert_count: usize,
    pub task_count: usize,
    pub status_text: String,
}

impl StatusBarPanel {
    pub fn ui(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            ui.label("OUTPUT");
            ui.separator();
            ui.label("CONSOLE");
            ui.separator();
            ui.label("LOGS");
            ui.separator();
            ui.label("EVENTS");

            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if self.proxy_running {
                    ui.colored_label(egui::Color32::GREEN, format!("● Proxy :{}", self.proxy_port));
                } else {
                    ui.colored_label(egui::Color32::RED, "● Proxy Stopped");
                }
                ui.separator();
                ui.label(format!("{} alerts", self.alert_count));
                ui.separator();
                ui.label(format!("{} tasks", self.task_count));
                ui.separator();
                ui.label(format!("{} reqs", self.history_count));
                ui.separator();
                ui.label(&self.status_text);
            });
        });
    }
}
