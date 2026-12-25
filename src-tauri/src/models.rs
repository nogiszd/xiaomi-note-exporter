use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Session {
    pub id: String,
    pub domain: String,
    pub started_at: String,
    pub completed_at: Option<String>,
    pub status: String,
    pub notes_count: u32,
    pub images_count: u32,
    pub split_mode: bool,
    pub name_by_title: bool,
    pub timestamp_format: String,
    pub images_enabled: bool,
    pub output_path: String,
    pub images_dir_name: Option<String>,
    pub error_message: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FileEntry {
    pub name: String,
    pub path: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExportProgressEvent {
    pub session_id: String,
    pub current: u32,
    pub total: u32,
    pub last_title: String,
    pub notes_count: u32,
    pub images_count: u32,
    pub log_line: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExportCompleteEvent {
    pub session_id: String,
    pub total: u32,
    pub elapsed_ms: u64,
    pub output_path: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExportErrorEvent {
    pub session_id: String,
    pub message: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScrapedImageInput {
    pub data_base64: String,
    pub position: usize,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScrapedNoteInput {
    pub title: String,
    pub content: String,
    #[serde(default)]
    pub content_html: String,
    pub created_string: String,
    #[serde(default)]
    pub note_id: Option<String>,
    #[serde(default)]
    pub cookie_header: Option<String>,
    pub unsupported: bool,
    #[serde(default)]
    pub images: Vec<ScrapedImageInput>,
    #[serde(default)]
    pub list_key: Option<String>,
    #[serde(default)]
    pub list_scroll_top: f64,
}

/// Tells the scraper where to continue after the Mi Cloud page was reloaded.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ScrapeResumePoint {
    pub notes_count: u32,
    pub total_notes: u32,
    pub exported_keys: Vec<String>,
    pub scroll_top: f64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NoteDto {
    pub id: String,
    pub content: String,
    pub creation_date: String,
    pub last_modified: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppSettings {
    pub default_export_dir: String,
    pub theme: String,
}
