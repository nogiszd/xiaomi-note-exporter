use std::{
    collections::VecDeque,
    path::PathBuf,
    sync::{Arc, Mutex},
    time::Instant,
};

use crate::models::ScrapeResumePoint;

/// How many exported notes are remembered to find the position in the list again.
const RECENT_KEYS_LIMIT: usize = 20;

#[derive(Clone)]
pub struct AppState {
    pub db_path: PathBuf,
    pub settings_path: PathBuf,
    pub active_export: Arc<Mutex<Option<ActiveExportState>>>,
}

impl AppState {
    pub fn new(db_path: PathBuf, settings_path: PathBuf) -> Self {
        Self {
            db_path,
            settings_path,
            active_export: Arc::new(Mutex::new(None)),
        }
    }
}

#[derive(Debug, Clone)]
pub struct ActiveExportState {
    pub session_id: String,
    pub split: bool,
    pub name_by_title: bool,
    pub chrono_timestamp_format: String,
    pub chrono_created_date_format: String,
    pub export_images: bool,
    pub output_root: PathBuf,
    pub images_dir: PathBuf,
    pub total_notes: u32,
    pub notes_count: u32,
    pub images_count: u32,
    pub started_at: Option<Instant>,
    pub auth_window_label: String,
    /// List keys of the most recently exported notes, oldest first.
    pub recent_keys: VecDeque<String>,
    pub list_scroll_top: f64,
}

impl ActiveExportState {
    pub fn remember_list_position(&mut self, key: Option<String>, scroll_top: f64) {
        if let Some(key) = key {
            if self.recent_keys.len() == RECENT_KEYS_LIMIT {
                self.recent_keys.pop_front();
            }
            self.recent_keys.push_back(key);
        }
        self.list_scroll_top = scroll_top;
    }

    pub fn resume_point(&self) -> ScrapeResumePoint {
        ScrapeResumePoint {
            notes_count: self.notes_count,
            total_notes: self.total_notes,
            exported_keys: self.recent_keys.iter().cloned().collect(),
            scroll_top: self.list_scroll_top,
        }
    }
}
