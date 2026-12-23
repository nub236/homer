mod accessibility;
mod config;
mod dictation;
mod escape;
mod history;
mod hotkey;
mod permissions;
mod pill;
mod secrets;
mod tray;

use config::{Config, Mapping, PublicConfig};
use history::HistoryEntry;
use hotkey::HotkeyService;
use serde::Serialize;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use tauri::{AppHandle, Manager, WindowEvent};
use tokio::sync::watch;

pub struct DictationControl {
    pub active: bool,
    pub phase: String,
    pub session_id: u64,
    pub stop_tx: Option<watch::Sender<bool>>,
    pub cancel_requested: bool,
    pub last_error: Option<String>,
    pub last_text: Option<String>,
}

pub struct AppState {
    pub config: Mutex<Config>,
    pub config_dir: PathBuf,
    pub dictation: Mutex<DictationControl>,
    pub hotkey: Arc<HotkeyService>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct RuntimeInfo {
    phase: String,
    active: bool,
    last_error: Option<String>,
    last_text: Option<String>,
    hotkey_registered: bool,
    hotkey_error: Option<String>,
    platform: String,
    text_context: bool,
}

fn public_config(app: &AppHandle) -> PublicConfig {
    let state = app.state::<AppState>();
    let config = state.config.lock().unwrap_or_else(|e| e.into_inner());
    config.public(&state.config_dir)
}

#[tauri::command]
fn get_config(app: AppHandle) -> PublicConfig {
    public_config(&app)
}

#[tauri::command]
fn get_runtime(app: AppHandle) -> RuntimeInfo {
    let state = app.state::<AppState>();
    let control = state.dictation.lock().unwrap_or_else(|e| e.into_inner());
    let hotkey = state.hotkey.status();
    RuntimeInfo {
        phase: control.phase.clone(),
        active: control.active,
        last_error: control.last_error.clone(),
        last_text: control.last_text.clone(),
        hotkey_registered: hotkey.registered,
        hotkey_error: hotkey.error,
        platform: std::env::consts::OS.to_string(),
        text_context: cfg!(target_os = "macos"),
    }
}

#[tauri::command]
async fn save_account(
    app: AppHandle,
    api_key: Option<String>,
    style: String,
) -> Result<PublicConfig, String> {
    let style = config::normalize_style(&style)?;
    let dir = app.state::<AppState>().config_dir.clone();

    if let Some(key) = api_key {
        let key = key.trim();
        if !key.is_empty() {
            let dir = dir.clone();
            let key = key.to_string();
            tauri::async_runtime::spawn_blocking(move || secrets::save_api_key(&dir, &key))
                .await
                .map_err(|e| e.to_string())??;
        }
    }

    // Do not let the user continue without a key.
    let dir_for_key = dir.clone();
    let has_key = tauri::async_runtime::spawn_blocking(move || {
        secrets::get_api_key(&dir_for_key).is_some()
    })
    .await
    .unwrap_or(false);
    if !has_key {
        return Err("Enter your Speechify API key.".to_string());
    }

    {
        let state = app.state::<AppState>();
        let mut config = state.config.lock().unwrap_or_else(|e| e.into_inner());
        config.style = style;
        config.save(&state.config_dir)?;
    }
    Ok(public_config(&app))
}

#[tauri::command]
fn save_dictionary(app: AppHandle, terms: Vec<String>) -> Result<PublicConfig, String> {
    let cleaned = config::clean_dictionary(terms)?;
    {
        let state = app.state::<AppState>();
        let mut config = state.config.lock().unwrap_or_else(|e| e.into_inner());
        config.dictionary = cleaned;
        config.save(&state.config_dir)?;
    }
    Ok(public_config(&app))
}

#[tauri::command]
fn save_mappings(app: AppHandle, mappings: Vec<Mapping>) -> Result<PublicConfig, String> {
    let cleaned = config::clean_mappings(mappings)?;
    {
        let state = app.state::<AppState>();
        let mut config = state.config.lock().unwrap_or_else(|e| e.into_inner());
        config.mappings = cleaned;
        config.save(&state.config_dir)?;
    }
    Ok(public_config(&app))
}

#[tauri::command]
async fn get_api_key(app: AppHandle) -> Option<String> {
    let dir = app.state::<AppState>().config_dir.clone();
    tauri::async_runtime::spawn_blocking(move || secrets::get_api_key(&dir))
        .await
        .ok()
        .flatten()
}

#[tauri::command]
async fn finish_setup(app: AppHandle) -> Result<PublicConfig, String> {
    let dir = app.state::<AppState>().config_dir.clone();
    let has_key = tauri::async_runtime::spawn_blocking(move || {
        secrets::get_api_key(&dir).is_some()
    })
    .await
    .unwrap_or(false);
    if !has_key {
        return Err("Add your Speechify API key on the API key & style page first.".to_string());
    }

    {
        let state = app.state::<AppState>();
        let mut config = state.config.lock().unwrap_or_else(|e| e.into_inner());
        config.onboarding_complete = true;
        config.save(&state.config_dir)?;
    }
    Ok(public_config(&app))
}

#[tauri::command]
async fn set_hotkey(app: AppHandle, hotkey: String) -> Result<PublicConfig, String> {
    let service = app.state::<AppState>().hotkey.clone();
    let parsed = service.set_hotkey(&app, &hotkey)?;
    {
        let state = app.state::<AppState>();
        let mut config = state.config.lock().unwrap_or_else(|e| e.into_inner());
        config.hotkey = parsed.to_string();
        config.save(&state.config_dir)?;
    }
    Ok(public_config(&app))
}

#[tauri::command]
async fn retry_hotkey(app: AppHandle) -> Result<PublicConfig, String> {
    let service = app.state::<AppState>().hotkey.clone();
    let current = app
        .state::<AppState>()
        .config
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .hotkey
        .clone();
    service.retry(&app, &current)?;
    Ok(public_config(&app))
}

#[tauri::command]
fn start_hotkey_recording(app: AppHandle) -> Result<(), String> {
    let service = app.state::<AppState>().hotkey.clone();
    service.start_recording(&app)
}

#[tauri::command]
fn cancel_hotkey_recording(app: AppHandle) {
    app.state::<AppState>().hotkey.cancel_recording();
}

#[tauri::command]
fn get_permissions() -> permissions::PermissionsStatus {
    permissions::check()
}

#[tauri::command]
async fn request_microphone_permission() -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(permissions::request_microphone)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn request_accessibility_permission() -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(permissions::request_accessibility)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn open_microphone_settings() {
    permissions::open_microphone_settings();
}

#[tauri::command]
fn get_history(app: AppHandle) -> Vec<HistoryEntry> {
    let dir = app.state::<AppState>().config_dir.clone();
    history::load(&dir)
}

#[tauri::command]
fn clear_history(app: AppHandle) -> Result<(), String> {
    let dir = app.state::<AppState>().config_dir.clone();
    history::clear(&dir)?;
    use tauri::Emitter;
    let _ = app.emit("history-updated", ());
    Ok(())
}

#[tauri::command]
fn delete_history(app: AppHandle, ids: Vec<String>) -> Result<Vec<HistoryEntry>, String> {
    let dir = app.state::<AppState>().config_dir.clone();
    let entries = history::delete(&dir, &ids)?;
    use tauri::Emitter;
    let _ = app.emit("history-updated", ());
    Ok(entries)
}

#[tauri::command]
async fn copy_text(text: String) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || {
        let mut clipboard = arboard::Clipboard::new().map_err(|e| e.to_string())?;
        clipboard.set_text(text).map_err(|e| e.to_string())
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn toggle_dictation(app: AppHandle) -> Result<(), String> {
    dictation::toggle(app).await;
    Ok(())
}

#[tauri::command]
fn hide_main_window(app: AppHandle) {
    tray::hide_main(&app);
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    // Use the ring crypto provider for the Speechify WebSocket connection.
    // Without this, rustls panics when it tries to open a TLS connection.
    #[allow(deprecated)]
    let _ = rustls::crypto::ring::default_provider().install_default();

    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            tray::show_main(app, None);
        }))
        .invoke_handler(tauri::generate_handler![
            get_config,
            get_runtime,
            save_account,
            get_api_key,
            save_dictionary,
            save_mappings,
            finish_setup,
            set_hotkey,
            retry_hotkey,
            start_hotkey_recording,
            cancel_hotkey_recording,
            get_permissions,
            request_microphone_permission,
            request_accessibility_permission,
            open_microphone_settings,
            get_history,
            clear_history,
            delete_history,
            copy_text,
            toggle_dictation,
            hide_main_window,
        ])
        .setup(|app| {
            let handle = app.handle().clone();

            #[cfg(target_os = "macos")]
            {
                use tauri::ActivationPolicy;
                let _ = app.set_activation_policy(ActivationPolicy::Accessory);
            }

            let config_dir = app.path().app_config_dir()?;
            let config = Config::load(&config_dir);
            let permission_status = permissions::check();
            let needs_permissions = permission_status.microphone != "granted"
                || (cfg!(target_os = "macos") && permission_status.accessibility != "granted");
            let show_on_launch = !config.onboarding_complete || needs_permissions;
            let initial_hotkey = config.hotkey.clone();

            let state = AppState {
                config: Mutex::new(config),
                config_dir,
                dictation: Mutex::new(DictationControl {
                    active: false,
                    phase: "idle".to_string(),
                    session_id: 0,
                    stop_tx: None,
                    cancel_requested: false,
                    last_error: None,
                    last_text: None,
                }),
                hotkey: Arc::new(HotkeyService::new()),
            };
            app.manage(state);

            tray::create(app)?;

            // Watch for Escape only while a dictation is running.
            escape::start(&handle);

            pill::create(&handle);

            // Register the saved shortcut, falling back to the default if it
            // cannot be registered (for example, another app took it).
            let service = app.state::<AppState>().hotkey.clone();
            let registered = service.set_hotkey(&handle, &initial_hotkey);
            if let Err(_error) = registered {
                let fallback = config::default_hotkey().to_string();
                if fallback != initial_hotkey {
                    if let Ok(parsed) = service.set_hotkey(&handle, &fallback) {
                        let state = app.state::<AppState>();
                        let mut config = state.config.lock().unwrap_or_else(|e| e.into_inner());
                        config.hotkey = parsed.to_string();
                        let _ = config.save(&state.config_dir);
                    }
                }
            }

            if show_on_launch {
                tray::show_main(&handle, None);
            }

            let _ = handle;
            Ok(())
        })
        .on_window_event(|window, event| {
            if let WindowEvent::CloseRequested { api, .. } = event {
                if window.label() == "main" {
                    api.prevent_close();
                    tray::hide_main(window.app_handle());
                }
            }
        })
        .run(tauri::generate_context!())
        .expect("error while running Homer");
}
