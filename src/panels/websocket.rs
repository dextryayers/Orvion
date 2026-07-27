use std::sync::Arc;

use egui::{Color32, Ui};

use crate::storage::Storage;
use crate::types::{HttpEntry, WsDirection, WebSocketMessage};

#[derive(Default)]
pub struct WebSocketPanel {
    selected_entry: Option<Arc<HttpEntry>>,
    filter_text: String,
    show_sent: bool,
    show_received: bool,
}

impl WebSocketPanel {
    pub fn show(&mut self, entry: &Arc<HttpEntry>) {
        self.selected_entry = Some(entry.clone());
    }

    pub fn ui(&mut self, ui: &mut Ui, storage: &Storage) {
        ui.heading("WebSocket Messages");
        ui.separator();

        ui.horizontal(|ui| {
            ui.label("Filter:");
            ui.text_edit_singleline(&mut self.filter_text);
            ui.checkbox(&mut self.show_sent, "Sent");
            ui.checkbox(&mut self.show_received, "Received");
            if !self.show_sent && !self.show_received {
                self.show_sent = true;
                self.show_received = true;
            }
        });
        ui.separator();

        let all_entries = storage.history.all()
            .into_iter()
            .filter(|e| !e.websocket_messages.is_empty())
            .collect::<Vec<_>>();
        let ws_count = all_entries.len();

        if all_entries.is_empty() {
            ui.label("No WebSocket messages captured");
            return;
        }

        let entries: Vec<Arc<HttpEntry>> = if let Some(ref selected) = self.selected_entry {
            if selected.websocket_messages.is_empty() {
                all_entries
            } else {
                vec![selected.clone()]
            }
        } else {
            all_entries
        };
        for entry in &entries {
            let messages: Vec<&WebSocketMessage> = entry.websocket_messages.iter()
                .map(|m| m.as_ref())
                .filter(|m| match (m.direction.clone(), self.show_sent, self.show_received) {
                    (WsDirection::Sent, true, _) => true,
                    (WsDirection::Received, _, true) => true,
                    _ => false,
                })
                .filter(|m| {
                    self.filter_text.is_empty() ||
                    String::from_utf8_lossy(&m.payload).to_lowercase().contains(&self.filter_text.to_lowercase())
                })
                .collect();

            if messages.is_empty() {
                continue;
            }

            egui::CollapsingHeader::new(format!(
                "Entry #{} ({} messages)",
                entry.id,
                messages.len()
            ))
            .default_open(false)
            .show(ui, |ui| {
                egui::ScrollArea::vertical()
                    .id_salt("ws_messages_scroll")
                    .show(ui, |ui| {
                        let sent_color = Color32::from_rgb(0x56, 0xD3, 0x64);
                        let received_color = Color32::from_rgb(0x37, 0x94, 0xFF);

                        for msg in &messages {
                            ui.horizontal(|ui| {
                                let (label, color) = match msg.direction {
                                    WsDirection::Sent => ("SENT", sent_color),
                                    WsDirection::Received => ("RECV", received_color),
                                };
                                ui.colored_label(color, label);
                                ui.label(format!("[opcode={}]", msg.opcode));

                                let display = if msg.payload.len() > 500 {
                                    format!("{}... ({} bytes)", String::from_utf8_lossy(&msg.payload[..500]), msg.payload.len())
                                } else {
                                    String::from_utf8_lossy(&msg.payload).to_string()
                                };
                                ui.label(display);
                            });
                        }
                    });
            });
        }

        ui.separator();
        ui.label(format!("Total entries with WS messages: {}", ws_count));
    }
}
