pub mod history;
pub mod alerts;
pub mod projects;
pub mod config;

use anyhow::Result;
use std::sync::Arc;

#[derive(Clone)]
pub struct Storage {
    pub history: Arc<history::HistoryStore>,
    pub alerts: Arc<alerts::AlertStore>,
    pub projects: Arc<projects::ProjectStore>,
    pub config: config::OrvionConfig,
}

impl Storage {
    pub fn new() -> Result<Self> {
        let config = config::OrvionConfig::load()?;
        let history = Arc::new(history::HistoryStore::new());
        let alerts = Arc::new(alerts::AlertStore::new());
        let projects = Arc::new(projects::ProjectStore::new(&config)?);
        Ok(Self {
            history,
            alerts,
            projects,
            config,
        })
    }
}

impl Default for Storage {
    fn default() -> Self {
        Self::new().unwrap_or_else(|_| {
            let config = config::OrvionConfig::default();
            Storage {
                history: Arc::new(history::HistoryStore::new()),
                alerts: Arc::new(alerts::AlertStore::new()),
                projects: Arc::new(projects::ProjectStore::new(&config).unwrap()),
                config,
            }
        })
    }
}
