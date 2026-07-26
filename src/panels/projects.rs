use egui::Ui;

use crate::storage::Storage;
use crate::types::Project;

pub struct ProjectsPanel {
    project_list: Vec<String>,
    current_project: Option<Project>,
    new_project_name: String,
}

impl Default for ProjectsPanel {
    fn default() -> Self {
        Self {
            project_list: vec![],
            current_project: None,
            new_project_name: String::new(),
        }
    }
}

impl ProjectsPanel {
    pub fn refresh(&mut self, storage: &Storage) {
        if let Ok(projects) = storage.projects.list() {
            self.project_list = projects;
        }
        self.current_project = storage.projects.current();
    }

    pub fn ui(&mut self, ui: &mut Ui, storage: &Storage) {
        ui.heading("Projects");
        ui.separator();

        egui::ScrollArea::vertical().show(ui, |ui| {
            if let Some(ref project) = self.current_project {
                ui.colored_label(egui::Color32::from_rgb(0x37, 0x94, 0xFF), &project.name);
                ui.indent("project_detail", |ui| {
                    ui.label(format!("Scope patterns: {}", project.scope.include_patterns.len()));
                    ui.label(format!("Exclude paths: {}", project.scope.exclude_paths.len()));
                    ui.label(format!("Tags: {}", project.tags.join(", ")));
                });
            } else {
                ui.label("No project loaded");
            }

            ui.separator();
            ui.heading("Workspace");
            ui.label("✔ HTTPS");
            ui.label("✔ HTTP/2");

            ui.separator();
            ui.heading("Recent Projects");
            for proj in &self.project_list {
                if ui.button(proj).clicked() {
                    let _ = storage.projects.load(proj);
                    self.current_project = storage.projects.current();
                }
            }

            ui.separator();
            ui.horizontal(|ui| {
                ui.add(egui::TextEdit::singleline(&mut self.new_project_name).hint_text("Project name"));
                if ui.button("+").clicked() && !self.new_project_name.is_empty() {
                    let name = self.new_project_name.clone();
                    if let Ok(proj) = storage.projects.create(&name) {
                        self.current_project = Some(proj);
                        self.new_project_name.clear();
                        let _ = storage.projects.list().map(|p| self.project_list = p);
                    }
                }
            });
        });
    }
}
