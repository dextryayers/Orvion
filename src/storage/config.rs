use std::path::PathBuf;

use anyhow::Result;
use serde::{Deserialize, Serialize};

use crate::utils::crypto;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct OrvionConfig {
    pub proxy_port: u16,
    pub proxy_bind: String,
    pub max_history_entries: usize,
    pub autosave_interval_secs: u64,
    pub data_dir: PathBuf,
    pub projects_dir: PathBuf,
    pub dark_mode: bool,
    pub intercept_requests: bool,
    pub intercept_responses: bool,
    pub max_scan_requests: u64,
    pub scan_timeout_secs: u64,
    pub passive_scan_enabled: bool,
    pub active_scan_concurrent: usize,
}

impl Default for OrvionConfig {
    fn default() -> Self {
        let data_dir = crypto::orvion_data_dir();
        Self {
            proxy_port: 8080,
            proxy_bind: "127.0.0.1".to_string(),
            max_history_entries: 50_000,
            autosave_interval_secs: 30,
            projects_dir: data_dir.join("projects"),
            data_dir,
            dark_mode: true,
            intercept_requests: false,
            intercept_responses: false,
            max_scan_requests: 5000,
            scan_timeout_secs: 15,
            passive_scan_enabled: true,
            active_scan_concurrent: 10,
        }
    }
}

impl OrvionConfig {
    pub fn load() -> Result<Self> {
        let path = Self::config_path();
        if !path.exists() {
            let config = Self::default();
            config.save()?;
            return Ok(config);
        }
        let toml = std::fs::read_to_string(&path)?;
        let config = toml::from_str(&toml)?;
        Ok(config)
    }

    pub fn save(&self) -> Result<()> {
        if let Some(parent) = Self::config_path().parent() {
            std::fs::create_dir_all(parent)?;
        }
        let toml = toml::to_string_pretty(self)?;
        std::fs::write(Self::config_path(), toml)?;
        Ok(())
    }

    fn config_path() -> PathBuf {
        let data_dir = crypto::orvion_data_dir();
        data_dir.join("config.toml")
    }
}
