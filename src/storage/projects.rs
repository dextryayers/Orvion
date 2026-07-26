use std::path::PathBuf;

use anyhow::Result;
use parking_lot::RwLock;

use crate::types::Project;

pub struct ProjectStore {
    base_path: PathBuf,
    current: RwLock<Option<Project>>,
}

impl ProjectStore {
    pub fn new(config: &crate::storage::config::OrvionConfig) -> Result<Self> {
        let base_path = config.projects_dir.clone();
        std::fs::create_dir_all(&base_path)?;
        Ok(Self {
            base_path,
            current: RwLock::new(None),
        })
    }

    pub fn create(&self, name: &str) -> Result<Project> {
        let now = chrono::Utc::now().timestamp_millis();
        let project = Project {
            name: name.to_string(),
            version: 1,
            created_at: now,
            updated_at: now,
            scope: Default::default(),
            tags: vec![],
        };
        self.save(&project)?;
        *self.current.write() = Some(project.clone());
        Ok(project)
    }

    pub fn save(&self, project: &Project) -> Result<()> {
        let path = self.base_path.join(format!("{}.json", project.name));
        let json = serde_json::to_string_pretty(project)?;
        std::fs::write(&path, json)?;
        Ok(())
    }

    pub fn load(&self, name: &str) -> Result<Option<Project>> {
        let path = self.base_path.join(format!("{}.json", name));
        if !path.exists() {
            return Ok(None);
        }
        let json = std::fs::read_to_string(&path)?;
        let project: Project = serde_json::from_str(&json)?;
        *self.current.write() = Some(project.clone());
        Ok(Some(project))
    }

    pub fn list(&self) -> Result<Vec<String>> {
        let mut projects = vec![];
        for entry in std::fs::read_dir(&self.base_path)? {
            let entry = entry?;
            if let Some(name) = entry.file_name().to_str() {
                if name.ends_with(".json") {
                    projects.push(name.trim_end_matches(".json").to_string());
                }
            }
        }
        projects.sort();
        Ok(projects)
    }

    pub fn current(&self) -> Option<Project> {
        self.current.read().clone()
    }

    pub fn set_current(&self, project: Option<Project>) {
        *self.current.write() = project;
    }
}
