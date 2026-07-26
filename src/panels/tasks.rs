use std::collections::HashMap;

use egui::Ui;

use crate::types::{ScanTask, TaskStatus};

#[derive(Default)]
pub struct TasksPanel {
    tasks: HashMap<u64, ScanTask>,
}

impl TasksPanel {
    pub fn update_task(&mut self, task: ScanTask) {
        self.tasks.insert(task.id, task);
    }

    pub fn remove_task(&mut self, task_id: u64) {
        self.tasks.remove(&task_id);
    }

    pub fn ui(&mut self, ui: &mut Ui) {
        ui.heading("Active Tasks");
        ui.separator();

        if self.tasks.is_empty() {
            ui.label("No active tasks");
            return;
        }

        egui::ScrollArea::vertical().show(ui, |ui| {
            egui::Grid::new("tasks_grid")
                .striped(true)
                .min_col_width(80.0)
                .show(ui, |ui| {
                    ui.strong("Module");
                    ui.strong("Progress");
                    ui.strong("Requests");
                    ui.strong("Alerts");
                    ui.strong("Status");
                    ui.end_row();

                    let tasks: Vec<_> = self.tasks.values().cloned().collect();
                    for task in tasks {
                        ui.label(&task.module);

                        let progress_color = if task.progress < 30.0 {
                            egui::Color32::YELLOW
                        } else if task.progress < 70.0 {
                            egui::Color32::from_rgb(0xFF, 0x8C, 0x00)
                        } else {
                            egui::Color32::GREEN
                        };

                        ui.add(
                            egui::ProgressBar::new(task.progress / 100.0)
                                .desired_width(100.0)
                                .fill(progress_color)
                                .text(format!("{:.0}%", task.progress)),
                        );

                        ui.label(task.requests_sent.to_string());
                        ui.label(task.alerts_found.to_string());

                        let status_color = match task.status {
                            TaskStatus::Running => egui::Color32::GREEN,
                            TaskStatus::Completed => egui::Color32::from_rgb(0x1B, 0xAB, 0x63),
                            TaskStatus::Failed(_) => egui::Color32::RED,
                            TaskStatus::Queued => egui::Color32::YELLOW,
                            TaskStatus::Paused => egui::Color32::from_rgb(0xFF, 0x8C, 0x00),
                            TaskStatus::Cancelled => egui::Color32::GRAY,
                        };
                        ui.colored_label(status_color, task.status.as_str());
                        ui.end_row();
                    }
                });
        });
    }
}
