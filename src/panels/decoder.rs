use egui::Ui;

use crate::utils::decoder::{self, DecoderMode, DecoderType};

#[derive(Default)]
pub struct DecoderPanel {
    input: String,
    output: String,
    error: Option<String>,
    selected_type: DecoderType,
    selected_mode: DecoderMode,
    auto_detect: bool,
}

impl DecoderPanel {
    pub fn ui(&mut self, ui: &mut Ui) {
        ui.heading("Decoder");
        ui.separator();

        ui.horizontal(|ui| {
            ui.label("Type:");
            ui.selectable_value(&mut self.selected_type, DecoderType::Url, "URL");
            ui.selectable_value(&mut self.selected_type, DecoderType::Base64, "Base64");
            ui.selectable_value(&mut self.selected_type, DecoderType::Base64Url, "Base64 URL");
            ui.selectable_value(&mut self.selected_type, DecoderType::Hex, "Hex");
            ui.selectable_value(&mut self.selected_type, DecoderType::Jwt, "JWT");
            ui.selectable_value(&mut self.selected_type, DecoderType::HtmlEntities, "HTML");
        });

        ui.horizontal(|ui| {
            ui.label("Mode:");
            ui.selectable_value(&mut self.selected_mode, DecoderMode::Decode, "Decode");
            ui.selectable_value(&mut self.selected_mode, DecoderMode::Encode, "Encode");
            ui.checkbox(&mut self.auto_detect, "Auto-detect");
        });
        ui.separator();

        ui.label("Input:");
        egui::ScrollArea::vertical()
            .max_height(150.0)
            .show(ui, |ui| {
                egui::TextEdit::multiline(&mut self.input)
                    .desired_rows(6)
                    .font(egui::TextStyle::Monospace)
                    .hint_text("Paste input here...")
                    .show(ui);
            });

        ui.horizontal(|ui| {
            if ui.button("▶ Decode / Encode").clicked() {
                self.process();
            }
            if ui.button("↻ Swap I/O").clicked() {
                std::mem::swap(&mut self.input, &mut self.output);
                self.error = None;
            }
            if ui.button("Clear").clicked() {
                self.input.clear();
                self.output.clear();
                self.error = None;
            }
        });
        ui.separator();

        if let Some(ref err) = self.error {
            ui.colored_label(
                egui::Color32::from_rgb(0xE5, 0x14, 0x00),
                format!("Error: {err}"),
            );
            ui.separator();
        }

        ui.label("Output:");
        egui::ScrollArea::vertical()
            .max_height(300.0)
            .show(ui, |ui| {
                let mut output = self.output.clone();
                egui::TextEdit::multiline(&mut output)
                    .desired_rows(10)
                    .font(egui::TextStyle::Monospace)
                    .show(ui);
            });
    }

    fn process(&mut self) {
        if self.auto_detect && self.input.trim().len() > 2 {
            if let Some(detected) = decoder::auto_detect(&self.input) {
                self.selected_type = detected;
                self.selected_mode = DecoderMode::Decode;
            }
        }

        let result = decoder::process(self.selected_type, self.selected_mode, &self.input);
        self.output = result.output;
        self.error = result.error;
    }
}
