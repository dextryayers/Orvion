use eframe::egui;

pub fn render_menu_bar(ui: &mut egui::Ui) {
    ui.horizontal(|ui| {
        let menus = [
            ("File", &["New Project", "Open Project", "Save Project", "Save As...", "---", "Exit"] as &[_]),
            ("Edit", &["Undo", "Redo", "---", "Cut", "Copy", "Paste", "---", "Find", "Replace", "---", "Preferences"]),
            ("View", &["Toggle Toolbar", "Toggle Status Bar", "---", "Reset Layout", "---", "Zoom In", "Zoom Out"]),
            ("Proxy", &["Start", "Stop", "---", "Intercept On", "Intercept Off", "---", "Match && Replace...", "Options..."]),
            ("Scanner", &["Active Scan...", "Passive Scan Config...", "Exclude from Scan...", "Scan Policy Manager..."]),
            ("Project", &["Scope Manager...", "Session Tokens...", "Tags...", "Export Project"]),
            ("Extensions", &["Plugin Manager...", "Marketplace..."]),
            ("Reports", &["Generate Report...", "Export Alerts...", "Export History..."]),
            ("Help", &["About Orvion", "Documentation", "Check for Updates"]),
        ];

        for (name, items) in &menus {
            ui.menu_button(*name, |ui| {
                for item in *items {
                    if *item == "---" {
                        ui.separator();
                    } else {
                        if ui.button(*item).clicked() {
                            // TODO: implement menu actions
                            ui.close();
                        }
                    }
                }
            });
        }
    });
}
