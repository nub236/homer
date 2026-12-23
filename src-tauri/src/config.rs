use crate::secrets;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;

pub const MAX_DICTIONARY: usize = 200;
pub const MAX_MAPPINGS: usize = 100;
pub const MAX_TERM_CHARS: usize = 80;
pub const MAX_PHRASE_CHARS: usize = 300;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Mapping {
    pub phrase: String,
    pub mapping: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Config {
    pub onboarding_complete: bool,
    pub style: String,
    pub hotkey: String,
    pub dictionary: Vec<String>,
    pub mappings: Vec<Mapping>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            onboarding_complete: false,
            style: "formal".to_string(),
            hotkey: default_hotkey().to_string(),
            dictionary: Vec::new(),
            mappings: Vec::new(),
        }
    }
}

pub fn default_hotkey() -> &'static str {
    // Right Option on macOS, Right Alt on Windows and Linux.
    "OptRight"
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PublicConfig {
    pub onboarding_complete: bool,
    pub style: String,
    pub hotkey: String,
    pub dictionary: Vec<String>,
    pub mappings: Vec<Mapping>,
    pub has_api_key: bool,
    pub key_storage: String,
    pub default_hotkey: String,
}

impl Config {
    pub fn load(dir: &Path) -> Self {
        let mut config = fs::read_to_string(dir.join("config.json"))
            .ok()
            .and_then(|text| serde_json::from_str::<Config>(&text).ok())
            .unwrap_or_default();
        config.normalize();
        config
    }

    pub fn save(&self, dir: &Path) -> Result<(), String> {
        fs::create_dir_all(dir).map_err(|e| format!("Could not create the settings folder: {e}"))?;
        let text = serde_json::to_string_pretty(self).map_err(|e| e.to_string())?;
        let temp = dir.join("config.json.tmp");
        fs::write(&temp, text).map_err(|e| format!("Could not save settings: {e}"))?;
        fs::rename(&temp, dir.join("config.json")).map_err(|e| format!("Could not save settings: {e}"))
    }

    pub fn normalize(&mut self) {
        if normalize_style(&self.style).is_err() {
            self.style = "formal".to_string();
        }
        if self.hotkey.trim().is_empty() {
            self.hotkey = default_hotkey().to_string();
        }
        self.dictionary.truncate(MAX_DICTIONARY);
        self.mappings.truncate(MAX_MAPPINGS);
    }

    pub fn public(&self, dir: &Path) -> PublicConfig {
        let (has_api_key, key_storage) = secrets::api_key_status(dir);
        PublicConfig {
            onboarding_complete: self.onboarding_complete,
            style: self.style.clone(),
            hotkey: self.hotkey.clone(),
            dictionary: self.dictionary.clone(),
            mappings: self.mappings.clone(),
            has_api_key,
            key_storage,
            default_hotkey: default_hotkey().to_string(),
        }
    }
}

pub fn normalize_style(style: &str) -> Result<String, String> {
    match style {
        "formal" | "casual" | "very_casual" => Ok(style.to_string()),
        _ => Err("Pick one of the three writing styles.".to_string()),
    }
}

pub fn clean_dictionary(terms: Vec<String>) -> Result<Vec<String>, String> {
    let mut cleaned: Vec<String> = Vec::new();
    for raw in terms {
        let term = raw.trim();
        if term.is_empty() {
            continue;
        }
        if term.chars().count() > MAX_TERM_CHARS {
            return Err(format!(
                "Each dictionary term must be {MAX_TERM_CHARS} characters or fewer."
            ));
        }
        if !cleaned.iter().any(|existing| existing.eq_ignore_ascii_case(term)) {
            cleaned.push(term.to_string());
        }
    }
    if cleaned.len() > MAX_DICTIONARY {
        return Err(format!("The dictionary can hold up to {MAX_DICTIONARY} terms."));
    }
    Ok(cleaned)
}

pub fn clean_mappings(entries: Vec<Mapping>) -> Result<Vec<Mapping>, String> {
    let mut cleaned: Vec<Mapping> = Vec::new();
    for raw in entries {
        let phrase = raw.phrase.trim();
        let mapping = raw.mapping.trim();
        if phrase.is_empty() || mapping.is_empty() {
            continue;
        }
        if phrase.chars().count() > MAX_PHRASE_CHARS {
            return Err(format!(
                "Each phrase must be {MAX_PHRASE_CHARS} characters or fewer."
            ));
        }
        if let Some(existing) = cleaned
            .iter_mut()
            .find(|existing| existing.phrase.eq_ignore_ascii_case(phrase))
        {
            existing.mapping = mapping.to_string();
        } else {
            cleaned.push(Mapping {
                phrase: phrase.to_string(),
                mapping: mapping.to_string(),
            });
        }
    }
    if cleaned.len() > MAX_MAPPINGS {
        return Err(format!("Mappings can hold up to {MAX_MAPPINGS} phrases."));
    }
    Ok(cleaned)
}
