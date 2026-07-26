use std::sync::Arc;

use anyhow::Result;
use tokio::sync::{mpsc, Semaphore};
use tracing::info;

use crate::event_bus::EventBus;
use crate::storage::Storage;
use crate::types::*;

use super::modules;

#[derive(Clone)]
pub struct ActiveScanConfig {
    pub max_concurrent: usize,
    pub timeout_secs: u64,
    pub max_requests: u64,
}

impl Default for ActiveScanConfig {
    fn default() -> Self {
        Self {
            max_concurrent: 10,
            timeout_secs: 15,
            max_requests: 5000,
        }
    }
}

pub struct ActiveScanner {
    task_rx: mpsc::Receiver<ScanTask>,
    storage: Arc<Storage>,
    event_bus: EventBus,
    config: ActiveScanConfig,
}

impl ActiveScanner {
    pub fn new(
        task_rx: mpsc::Receiver<ScanTask>,
        storage: Arc<Storage>,
        event_bus: EventBus,
        config: ActiveScanConfig,
    ) -> Self {
        Self { task_rx, storage, event_bus, config }
    }

    pub async fn run(mut self) {
        info!("Active scanner started");
        let semaphore = Arc::new(Semaphore::new(self.config.max_concurrent));

        while let Some(task) = self.task_rx.recv().await {
            info!("Starting scan task: {} on {}", task.module, task.target_url);
            let storage = self.storage.clone();
            let event_bus = self.event_bus.clone();
            let config = self.config.clone();
            let permit = semaphore.clone().acquire_owned().await;

            tokio::spawn(async move {
                let _permit = permit;
                let result = run_scan_module(&task, storage, event_bus, &config).await;
                match result {
                    Ok(()) => info!("Scan task {} completed", task.id),
                    Err(e) => info!("Scan task {} failed: {}", task.id, e),
                }
            });
        }
        info!("Active scanner stopped");
    }
}

pub async fn run_scan_module(
    task: &ScanTask,
    storage: Arc<Storage>,
    event_bus: EventBus,
    config: &ActiveScanConfig,
) -> Result<()> {
    match task.module.to_lowercase().as_str() {
        "sqli" => modules::sqli::scan(task, storage, event_bus, config).await,
        "xss" => modules::xss::scan(task, storage, event_bus, config).await,
        "cmdi" => modules::cmdi::scan(task, storage, event_bus, config).await,
        "lfi" => modules::lfi::scan(task, storage, event_bus, config).await,
        _ => Ok(()),
    }
}
