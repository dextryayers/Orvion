use std::sync::Arc;

use eframe::egui;
use egui::{CentralPanel, Panel};
use egui_dock::{DockArea, DockState, TabViewer};
use tokio::sync::mpsc;

use crate::event_bus::EventBus;
use crate::menus;
use crate::panels::{
    alerts::AlertsPanel, decoder::DecoderPanel, history::HistoryPanel,
    inspector::InspectorPanel, projects::ProjectsPanel, repeater::RepeaterPanel,
    request::RequestPanel, response::ResponsePanel, sitemap::SiteMapPanel,
    statusbar::StatusBarPanel, tasks::TasksPanel, websocket::WebSocketPanel,
};
use crate::scanner::active::{ActiveScanConfig, ActiveScanner};
use crate::scanner::passive::PassiveScanner;
use crate::storage::alerts::AlertStore;
use crate::storage::Storage;
use crate::types::*;

#[derive(Clone, PartialEq)]
enum Tab {
    Projects,
    SiteMap,
    RequestEditor,
    Inspector,
    ResponseViewer,
    History,
    Tasks,
    Alerts,
    Decoder,
    Repeater,
    WebSocket,
}

pub struct OrvionApp {
    dock_state: DockState<Tab>,
    projects: ProjectsPanel,
    sitemap: SiteMapPanel,
    request: RequestPanel,
    inspector: InspectorPanel,
    response: ResponsePanel,
    history: HistoryPanel,
    tasks: TasksPanel,
    alerts: AlertsPanel,
    decoder: DecoderPanel,
    repeater: RepeaterPanel,
    websocket: WebSocketPanel,
    statusbar: StatusBarPanel,
    storage: Arc<Storage>,
    alert_store: Arc<AlertStore>,
    event_bus: EventBus,
    runtime: tokio::runtime::Runtime,
    proxy_started: bool,
    active_task_count: u64,
    next_task_id: u64,
}

impl OrvionApp {
    pub fn new(_cc: &eframe::CreationContext<'_>) -> Self {
        let dock_state = DockState::new(vec![
            Tab::Projects,
            Tab::SiteMap,
            Tab::RequestEditor,
            Tab::Inspector,
            Tab::ResponseViewer,
            Tab::History,
            Tab::Tasks,
            Tab::Alerts,
            Tab::Decoder,
            Tab::Repeater,
            Tab::WebSocket,
        ]);

        let runtime = tokio::runtime::Runtime::new().expect("Failed to create tokio runtime");
        let event_bus = EventBus::new();

        let storage = Arc::new(Storage::default());
        let alert_store = storage.alerts.clone();

        let (passive_tx, passive_rx) = mpsc::channel::<HttpEntry>(5000);
        let (_active_tx, active_rx) = mpsc::channel::<ScanTask>(1024);

        {
            let s = storage.clone();
            let eb = event_bus.clone();
            let as_ = alert_store.clone();
            runtime.spawn(async move {
                let passive = PassiveScanner::new(passive_rx, s, eb, as_);
                passive.run().await;
            });
        }

        {
            let s = storage.clone();
            let eb = event_bus.clone();
            let config = ActiveScanConfig::default();
            runtime.spawn(async move {
                let active = ActiveScanner::new(active_rx, s, eb, config);
                active.run().await;
            });
        }

        {
            let eb = event_bus.clone();
            let mut rx = eb.subscribe();
            let _passive_tx = passive_tx.clone();
            runtime.spawn(async move {
                while let Ok(event) = rx.recv().await {
                    match event {
                        Event::NewHttpEntry(entry) => {
                            let _ = _passive_tx.send(entry).await;
                        }
                        _ => {}
                    }
                }
            });
        }

        Self {
            dock_state,
            projects: ProjectsPanel::default(),
            sitemap: SiteMapPanel::default(),
            request: RequestPanel::default(),
            inspector: InspectorPanel::default(),
            response: ResponsePanel::default(),
            history: HistoryPanel::default(),
            tasks: TasksPanel::default(),
            alerts: AlertsPanel::default(),
            decoder: DecoderPanel::default(),
            repeater: RepeaterPanel::default(),
            websocket: WebSocketPanel::default(),
            statusbar: StatusBarPanel::default(),
            storage,
            alert_store,
            event_bus,
            runtime,
            proxy_started: false,
            active_task_count: 0,
            next_task_id: 1,
        }
    }

    fn start_proxy(&mut self) {
        let s = self.storage.clone();
        let eb = self.event_bus.clone();
        let port = self.storage.config.proxy_port;
        let bind = self.storage.config.proxy_bind.clone();

        self.runtime.spawn(async move {
            let mut proxy = crate::proxy::server::ProxyServer::new(port, bind);
            if let Err(e) = proxy.start(s, eb).await {
                tracing::error!("Proxy error: {}", e);
            }
        });

        self.proxy_started = true;
        self.statusbar.proxy_running = true;
        self.statusbar.proxy_port = port;
    }

    fn stop_proxy(&mut self) {
        self.proxy_started = false;
        self.statusbar.proxy_running = false;
    }

    fn start_active_scan(&mut self, module: &str, target_url: &str) {
        if let Ok(url) = url::Url::parse(target_url) {
            let task_id = self.next_task_id;
            self.next_task_id += 1;
            self.active_task_count += 1;

            let task = ScanTask {
                id: task_id,
                module: module.to_string(),
                target_url: url,
                parameters: vec![],
                status: TaskStatus::Queued,
                progress: 0.0,
                requests_sent: 0,
                duration_secs: 0,
                alerts_found: 0,
            };

            self.tasks.update_task(task.clone());

            let eb = self.event_bus.clone();
            let s = self.storage.clone();
            let config = ActiveScanConfig::default();

            self.runtime.spawn(async move {
                let _ = crate::scanner::active::run_scan_module(&task, s, eb, &config).await;
            });
        }
    }

    fn process_events(&mut self) {
        let mut rx = self.event_bus.subscribe();
        while let Ok(event) = rx.try_recv() {
            match event {
                Event::NewHttpEntry(_) => {
                    let entries = self.storage.history.all();
                    self.history.update(entries.clone());
                    self.sitemap.update(&entries);
                    self.statusbar.history_count = entries.len();
                }
                Event::NewAlert(_) => {
                    self.statusbar.alert_count = self.alert_store.len();
                }
                Event::ScanTaskUpdate(task) => {
                    self.tasks.update_task(task);
                }
                Event::ScanTaskCompleted(_) => {
                    self.active_task_count = self.active_task_count.saturating_sub(1);
                }
                Event::ScanProgress(task_id, progress, requests, alerts_found) => {
                    let update = ScanTask {
                        id: task_id,
                        progress,
                        requests_sent: requests,
                        alerts_found,
                        ..ScanTask {
                            id: task_id,
                            module: String::new(),
                            target_url: url::Url::parse("http://localhost").unwrap(),
                            parameters: vec![],
                            status: TaskStatus::Running,
                            progress: 0.0,
                            requests_sent: 0,
                            duration_secs: 0,
                            alerts_found: 0,
                        }
                    };
                    self.tasks.update_task(update);
                }
                Event::ProxyStatusChanged(running, port) => {
                    self.statusbar.proxy_running = running;
                    self.statusbar.proxy_port = port;
                }
                Event::LogMessage(_level, msg) => {
                    self.statusbar.status_text = msg;
                }
                _ => {}
            }
        }
    }
}

struct OrvionTabViewer<'a> {
    projects: &'a mut ProjectsPanel,
    sitemap: &'a mut SiteMapPanel,
    request: &'a mut RequestPanel,
    inspector: &'a mut InspectorPanel,
    response: &'a mut ResponsePanel,
    history: &'a mut HistoryPanel,
    tasks: &'a mut TasksPanel,
    alerts: &'a mut AlertsPanel,
    decoder: &'a mut DecoderPanel,
    repeater: &'a mut RepeaterPanel,
    websocket: &'a mut WebSocketPanel,
    storage: &'a Arc<Storage>,
    alert_store: &'a Arc<AlertStore>,
}

impl TabViewer for OrvionTabViewer<'_> {
    type Tab = Tab;

    fn title(&mut self, tab: &mut Self::Tab) -> egui::WidgetText {
        match tab {
            Tab::Projects => "Projects".into(),
            Tab::SiteMap => "Site Map".into(),
            Tab::RequestEditor => "Request Editor".into(),
            Tab::Inspector => "Inspector".into(),
            Tab::ResponseViewer => "Response Viewer".into(),
            Tab::History => "HTTP History".into(),
            Tab::Tasks => "Active Tasks".into(),
            Tab::Alerts => "Alerts".into(),
            Tab::Decoder => "Decoder".into(),
            Tab::Repeater => "Repeater".into(),
            Tab::WebSocket => "WebSocket".into(),
        }
    }

    fn ui(&mut self, ui: &mut egui::Ui, tab: &mut Self::Tab) {
        match tab {
            Tab::Projects => {
                self.projects.refresh(self.storage);
                self.projects.ui(ui, self.storage);
            }
            Tab::SiteMap => self.sitemap.ui(ui),
            Tab::RequestEditor => self.request.ui(ui),
            Tab::Inspector => self.inspector.ui(ui),
            Tab::ResponseViewer => self.response.ui(ui),
            Tab::History => {
                if let Some(clicked) = self.history.ui(ui) {
                    self.request.show_request(&clicked);
                    self.response.show_response(&clicked);
                    self.inspector.inspect(&clicked);
                }
            }
            Tab::Tasks => self.tasks.ui(ui),
            Tab::Alerts => self.alerts.ui(ui, self.alert_store),
            Tab::Decoder => self.decoder.ui(ui),
            Tab::Repeater => self.repeater.ui(ui),
            Tab::WebSocket => self.websocket.ui(ui, self.storage),
        }
    }
}

impl eframe::App for OrvionApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.process_events();

        Panel::top("menu_bar").show(ui, |ui| menus::render_menu_bar(ui));

        Panel::top("toolbar").show(ui, |ui| {
            ui.horizontal(|ui| {
                if ui.button("▶ Start").clicked() && !self.proxy_started {
                    self.start_proxy();
                }
                if ui.button("⏸ Stop").clicked() && self.proxy_started {
                    self.stop_proxy();
                }
                ui.separator();
                if ui.button("⚡ SQLi").clicked() {
                    self.start_active_scan("sqli", "http://testphp.vulnweb.com/listproducts.php?cat=");
                }
                if ui.button("⚡ XSS").clicked() {
                    self.start_active_scan("xss", "http://testphp.vulnweb.com/search.php?searchFor=");
                }
                if ui.button("⚡ CMDi").clicked() {
                    self.start_active_scan("cmdi", "http://testphp.vulnweb.com/");
                }
                if ui.button("⚡ LFI").clicked() {
                    self.start_active_scan("lfi", "http://testphp.vulnweb.com/");
                }
                ui.separator();
                let _ = ui.button("📁 Open");
                let _ = ui.button("💾 Save");
                let _ = ui.button("⚙ Settings");
            });
        });

        CentralPanel::default().show(ui, |ui| {
            let mut tab_viewer = OrvionTabViewer {
                projects: &mut self.projects,
                sitemap: &mut self.sitemap,
                request: &mut self.request,
                inspector: &mut self.inspector,
                response: &mut self.response,
                history: &mut self.history,
                tasks: &mut self.tasks,
                alerts: &mut self.alerts,
                decoder: &mut self.decoder,
                repeater: &mut self.repeater,
                websocket: &mut self.websocket,
                storage: &self.storage,
                alert_store: &self.alert_store,
            };
            DockArea::new(&mut self.dock_state)
                .show_inside(ui, &mut tab_viewer);
        });

        Panel::bottom("status_bar").show(ui, |ui| {
            self.statusbar.history_count = self.storage.history.len();
            self.statusbar.alert_count = self.alert_store.len();
            self.statusbar.task_count = self.active_task_count as usize;
            self.statusbar.ui(ui);
        });

        ui.ctx().request_repaint();
    }
}
