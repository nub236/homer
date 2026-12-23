use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

pub const MAX_HISTORY: usize = 200;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HistoryEntry {
    pub id: String,
    pub text: String,
    pub created_at: i64,
    pub duration_ms: u64,
    pub audio_duration_ms: u64,
    pub style: String,
    pub app_name: Option<String>,
    pub inserted: bool,
}

fn history_path(dir: &Path) -> std::path::PathBuf {
    dir.join("history.json")
}

pub fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

pub fn load(dir: &Path) -> Vec<HistoryEntry> {
    fs::read_to_string(history_path(dir))
        .ok()
        .and_then(|text| serde_json::from_str::<Vec<HistoryEntry>>(&text).ok())
        .unwrap_or_default()
}

fn save(dir: &Path, entries: &[HistoryEntry]) -> Result<(), String> {
    fs::create_dir_all(dir).map_err(|e| format!("Could not create the settings folder: {e}"))?;
    let text = serde_json::to_string_pretty(entries).map_err(|e| e.to_string())?;
    let temp = dir.join("history.json.tmp");
    fs::write(&temp, text).map_err(|e| format!("Could not save history: {e}"))?;
    fs::rename(&temp, history_path(dir)).map_err(|e| format!("Could not save history: {e}"))
}

pub fn append(dir: &Path, entry: HistoryEntry) -> Result<Vec<HistoryEntry>, String> {
    let mut entries = load(dir);
    entries.insert(0, entry);
    entries.truncate(MAX_HISTORY);
    save(dir, &entries)?;
    Ok(entries)
}

pub fn clear(dir: &Path) -> Result<(), String> {
    save(dir, &[])
}

pub fn delete(dir: &Path, ids: &[String]) -> Result<Vec<HistoryEntry>, String> {
    let entries: Vec<HistoryEntry> = load(dir)
        .into_iter()
        .filter(|entry| !ids.iter().any(|id| id == &entry.id))
        .collect();
    save(dir, &entries)?;
    Ok(entries)
}
