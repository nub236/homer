//! Stores the Speechify API key in a private file in the app's settings folder.

use std::fs;
use std::path::{Path, PathBuf};

fn fallback_path(dir: &Path) -> PathBuf {
    dir.join("api_key")
}

fn file_get(dir: &Path) -> Option<String> {
    fs::read_to_string(fallback_path(dir))
        .ok()
        .map(|key| key.trim().to_string())
        .filter(|key| !key.is_empty())
}

fn file_set(dir: &Path, key: &str) -> Result<(), String> {
    fs::create_dir_all(dir).map_err(|e| format!("Could not create the settings folder: {e}"))?;
    let path = fallback_path(dir);
    fs::write(&path, key).map_err(|e| format!("Could not save the API key: {e}"))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = fs::set_permissions(&path, fs::Permissions::from_mode(0o600));
    }
    Ok(())
}

/// Saves the key in a private file.
pub fn save_api_key(dir: &Path, key: &str) -> Result<&'static str, String> {
    let key = key.trim();
    if key.is_empty() {
        return Err("Enter your Speechify API key.".to_string());
    }
    file_set(dir, key)?;
    Ok("file")
}

/// Reads the private file. Safe to call when the user is trying to dictate.
pub fn get_file_api_key(dir: &Path) -> Option<String> {
    file_get(dir)
}

pub fn get_api_key(dir: &Path) -> Option<String> {
    get_file_api_key(dir)
}

pub fn api_key_status(dir: &Path) -> (bool, String) {
    if file_get(dir).is_some() {
        (true, "file".to_string())
    } else {
        (false, "none".to_string())
    }
}
