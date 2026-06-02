use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct StorageData {
    pub tracked_apps: Vec<String>,
    /// 날짜(YYYY-MM-DD) → 앱 이름 → 누적 초
    pub records: HashMap<String, HashMap<String, u64>>,
}

impl StorageData {
    pub fn load(path: &PathBuf) -> Self {
        fs::read_to_string(path)
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default()
    }

    pub fn save(&self, path: &PathBuf) {
        if let Some(parent) = path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        if let Ok(json) = serde_json::to_string_pretty(self) {
            let _ = fs::write(path, json);
        }
    }

    pub fn add_time(&mut self, date: &str, app: &str, seconds: u64) {
        *self
            .records
            .entry(date.to_string())
            .or_default()
            .entry(app.to_string())
            .or_insert(0) += seconds;
    }

    pub fn get_today(&self, date: &str, app: &str) -> u64 {
        self.records
            .get(date)
            .and_then(|d| d.get(app))
            .copied()
            .unwrap_or(0)
    }

    pub fn get_total(&self, app: &str) -> u64 {
        self.records.values().filter_map(|d| d.get(app)).sum()
    }
}
