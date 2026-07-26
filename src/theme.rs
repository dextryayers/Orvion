use eframe::egui;

pub fn orvion_style() -> egui::Style {
    let mut style = egui::Style::default();
    style.spacing.item_spacing = egui::vec2(8.0, 4.0);
    style.spacing.button_padding = egui::vec2(8.0, 4.0);
    style.spacing.indent = 16.0;
    style.spacing.icon_width = 16.0;
    style.spacing.icon_width_inner = 12.0;

    let mut visuals = egui::Visuals::dark();

    visuals.override_text_color = Some(egui::Color32::from_rgb(0xCC, 0xCC, 0xCC));
    visuals.hyperlink_color = egui::Color32::from_rgb(0x37, 0x94, 0xFF);
    visuals.selection.stroke = egui::Stroke::new(1.0, egui::Color32::from_rgb(0x0E, 0x63, 0x94));
    visuals.selection.bg_fill = egui::Color32::from_rgba_premultiplied(0x0E, 0x63, 0x94, 80);

    visuals.widgets.noninteractive.bg_fill = egui::Color32::from_rgb(0x1E, 0x1E, 0x1E);
    visuals.widgets.noninteractive.weak_bg_fill = egui::Color32::from_rgb(0x25, 0x25, 0x25);
    visuals.widgets.noninteractive.bg_stroke = egui::Stroke::new(1.0, egui::Color32::from_rgb(0x3C, 0x3C, 0x3C));
    visuals.widgets.noninteractive.fg_stroke = egui::Stroke::new(1.0, egui::Color32::from_rgb(0xCC, 0xCC, 0xCC));

    visuals.widgets.inactive.bg_fill = egui::Color32::from_rgb(0x2D, 0x2D, 0x2D);
    visuals.widgets.hovered.bg_fill = egui::Color32::from_rgb(0x3C, 0x3C, 0x3C);
    visuals.widgets.active.bg_fill = egui::Color32::from_rgb(0x0E, 0x63, 0x94);

    visuals.window_fill = egui::Color32::from_rgb(0x1E, 0x1E, 0x1E);
    visuals.panel_fill = egui::Color32::from_rgb(0x25, 0x25, 0x25);
    visuals.faint_bg_color = egui::Color32::from_rgb(0x1A, 0x1A, 0x1A);
    visuals.extreme_bg_color = egui::Color32::from_rgb(0x15, 0x15, 0x15);
    visuals.code_bg_color = egui::Color32::from_rgb(0x1A, 0x1A, 0x1A);
    visuals.warn_fg_color = egui::Color32::from_rgb(0xFF, 0x8C, 0x00);
    visuals.error_fg_color = egui::Color32::from_rgb(0xE5, 0x14, 0x00);

    visuals.clip_rect_margin = 2.0;

    style.visuals = visuals;
    style
}

pub const SEVERITY_CRITICAL: egui::Color32 = egui::Color32::from_rgb(0xE5, 0x14, 0x00);
pub const SEVERITY_HIGH: egui::Color32 = egui::Color32::from_rgb(0xF1, 0x4C, 0x4C);
pub const SEVERITY_MEDIUM: egui::Color32 = egui::Color32::from_rgb(0xFF, 0x8C, 0x00);
pub const SEVERITY_LOW: egui::Color32 = egui::Color32::from_rgb(0xFF, 0xD7, 0x00);
pub const SEVERITY_INFO: egui::Color32 = egui::Color32::from_rgb(0x37, 0x94, 0xFF);

pub const METHOD_GET: egui::Color32 = egui::Color32::from_rgb(0x37, 0x94, 0xFF);
pub const METHOD_POST: egui::Color32 = egui::Color32::from_rgb(0x1B, 0xAB, 0x63);
pub const METHOD_PUT: egui::Color32 = egui::Color32::from_rgb(0xFF, 0x8C, 0x00);
pub const METHOD_DELETE: egui::Color32 = egui::Color32::from_rgb(0xF1, 0x4C, 0x4C);

pub const STATUS_2XX: egui::Color32 = egui::Color32::from_rgb(0x1B, 0xAB, 0x63);
pub const STATUS_3XX: egui::Color32 = egui::Color32::from_rgb(0xFF, 0x8C, 0x00);
pub const STATUS_4XX: egui::Color32 = egui::Color32::from_rgb(0xF1, 0x4C, 0x4C);
pub const STATUS_5XX: egui::Color32 = egui::Color32::from_rgb(0xE5, 0x14, 0x00);

pub fn severity_color(severity: &crate::types::Severity) -> egui::Color32 {
    match severity {
        crate::types::Severity::Critical => SEVERITY_CRITICAL,
        crate::types::Severity::High => SEVERITY_HIGH,
        crate::types::Severity::Medium => SEVERITY_MEDIUM,
        crate::types::Severity::Low => SEVERITY_LOW,
        crate::types::Severity::Informational => SEVERITY_INFO,
    }
}

pub fn method_color(method: &str) -> egui::Color32 {
    match method {
        "GET" => METHOD_GET,
        "POST" => METHOD_POST,
        "PUT" => METHOD_PUT,
        "DELETE" => METHOD_DELETE,
        "PATCH" => METHOD_POST,
        _ => egui::Color32::from_rgb(0xCC, 0xCC, 0xCC),
    }
}

pub fn status_color(status: u16) -> egui::Color32 {
    match status / 100 {
        2 => STATUS_2XX,
        3 => STATUS_3XX,
        4 => STATUS_4XX,
        5 => STATUS_5XX,
        _ => egui::Color32::from_rgb(0xCC, 0xCC, 0xCC),
    }
}
