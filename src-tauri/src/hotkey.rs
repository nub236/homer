use handy_keys::{Hotkey, HotkeyId, HotkeyManager, HotkeyState, Key, KeyboardListener};
#[cfg(target_os = "macos")]
use handy_keys::check_accessibility;
use serde::Serialize;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;
use tauri::{AppHandle, Emitter};

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HotkeyStatus {
    pub registered: bool,
    pub error: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct RecordedHotkey {
    pub hotkey: String,
}

struct HotkeyRuntime {
    manager: HotkeyManager,
    current: Option<(HotkeyId, Hotkey)>,
}

/// Owns the global shortcut listener and the "press a key" recorder.
pub struct HotkeyService {
    inner: Mutex<Option<HotkeyRuntime>>,
    error: Mutex<Option<String>>,
    recording: AtomicBool,
    cancel_record: Arc<AtomicBool>,
}

impl HotkeyService {
    pub fn new() -> Self {
        Self {
            inner: Mutex::new(None),
            error: Mutex::new(None),
            recording: AtomicBool::new(false),
            cancel_record: Arc::new(AtomicBool::new(false)),
        }
    }

    fn set_error(&self, error: Option<String>) {
        *self.error.lock().unwrap_or_else(|e| e.into_inner()) = error;
    }

    pub fn status(&self) -> HotkeyStatus {
        let registered = self
            .inner
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .as_ref()
            .and_then(|runtime| runtime.current.as_ref())
            .is_some();
        let error = self.error.lock().unwrap_or_else(|e| e.into_inner()).clone();
        HotkeyStatus { registered, error }
    }

    /// Starts the low-level listener the first time it is needed. The listener
    /// blocks the registered shortcut from reaching the focused app.
    fn ensure_manager(self: &Arc<Self>, app: &AppHandle) -> Result<(), String> {
        if self
            .inner
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .is_some()
        {
            return Ok(());
        }

        #[cfg(target_os = "macos")]
        if !check_accessibility() {
            let message = "Accessibility access is needed for the shortcut.".to_string();
            self.set_error(Some(message.clone()));
            return Err(message);
        }

        let manager = HotkeyManager::new_with_blocking()
            .or_else(|_| HotkeyManager::new())
            .map_err(|e| {
                let message = format!("Could not start the shortcut listener: {e}");
                self.set_error(Some(message.clone()));
                message
            })?;

        let mut guard = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        if guard.is_some() {
            return Ok(());
        }
        *guard = Some(HotkeyRuntime {
            manager,
            current: None,
        });
        drop(guard);

        let service = self.clone();
        let handle = app.clone();
        thread::Builder::new()
            .name("homer-hotkeys".to_string())
            .spawn(move || {
                // Auto-detect tap vs hold. A quick tap toggles dictation. Holding
                // the shortcut starts dictation, and releasing it stops dictation.
                const HOLD_MS: u64 = 350;
                let mut pressed_at: Option<std::time::Instant> = None;
                loop {
                    let event = {
                        let guard = service.inner.lock().unwrap_or_else(|e| e.into_inner());
                        match guard.as_ref() {
                            Some(runtime) => runtime.manager.try_recv(),
                            None => break,
                        }
                    };
                    match event {
                        Some(event) if !service.recording.load(Ordering::SeqCst) => {
                            match event.state {
                                HotkeyState::Pressed => {
                                    pressed_at = Some(std::time::Instant::now());
                                    let handle = handle.clone();
                                    tauri::async_runtime::spawn(async move {
                                        crate::dictation::toggle(handle).await;
                                    });
                                }
                                HotkeyState::Released => {
                                    if let Some(at) = pressed_at.take() {
                                        if at.elapsed().as_millis() as u64 >= HOLD_MS {
                                            crate::dictation::stop(&handle);
                                        }
                                    }
                                }
                            }
                        }
                        Some(_) => {}
                        None => thread::sleep(Duration::from_millis(6)),
                    }
                }
            })
            .map_err(|e| {
                let message = format!("Could not start the shortcut thread: {e}");
                self.set_error(Some(message.clone()));
                *self.inner.lock().unwrap_or_else(|e| e.into_inner()) = None;
                message
            })?;

        Ok(())
    }

    /// Parses, normalizes, registers, and returns the shortcut.
    pub fn set_hotkey(self: &Arc<Self>, app: &AppHandle, text: &str) -> Result<Hotkey, String> {
        let parsed: Hotkey = text
            .trim()
            .parse()
            .map_err(|_| "That shortcut is not valid.".to_string())?;
        let hotkey = normalize_hotkey(&parsed)?;

        self.ensure_manager(app)?;

        let mut guard = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        let runtime = guard
            .as_mut()
            .ok_or_else(|| "The shortcut listener is not running.".to_string())?;

        if runtime.current.map(|(_, current)| current) == Some(hotkey) {
            self.set_error(None);
            return Ok(hotkey);
        }

        let id = runtime.manager.register(hotkey).map_err(|e| {
            let message = format!("Could not register that shortcut: {e}");
            self.set_error(Some(message.clone()));
            message
        })?;

        if let Some((old_id, _)) = runtime.current.replace((id, hotkey)) {
            let _ = runtime.manager.unregister(old_id);
        }
        self.set_error(None);
        Ok(hotkey)
    }

    /// Tries again to register the shortcut, for example after the user grants
    /// Accessibility access.
    pub fn retry(self: &Arc<Self>, app: &AppHandle, text: &str) -> Result<Hotkey, String> {
        if self.status().registered {
            if let Ok(hotkey) = normalize_text(text) {
                return Ok(hotkey);
            }
        }
        self.set_error(None);
        self.set_hotkey(app, text)
    }

    /// Starts recording the next key combination with handy-keys.
    pub fn start_recording(self: &Arc<Self>, app: &AppHandle) -> Result<(), String> {
        #[cfg(target_os = "macos")]
        if !check_accessibility() {
            return Err("Allow Accessibility access first, then try again.".to_string());
        }

        if self.recording.swap(true, Ordering::SeqCst) {
            return Err("Finish the current shortcut recording first.".to_string());
        }
        self.cancel_record.store(false, Ordering::SeqCst);

        let service = self.clone();
        let handle = app.clone();
        let spawned = thread::Builder::new()
            .name("homer-hotkey-recorder".to_string())
            .spawn(move || {
                let listener = match KeyboardListener::new() {
                    Ok(listener) => listener,
                    Err(error) => {
                        let _ = handle.emit(
                            "hotkey-record-error",
                            format!("Could not listen for keys: {error}"),
                        );
                        service.recording.store(false, Ordering::SeqCst);
                        return;
                    }
                };

                // A modifier-only shortcut is saved when the last modifier is
                // released with no other key pressed. A regular key saves the
                // combination at once. The recorded modifiers keep their
                // left/right bits, so every side is a separate shortcut.
                let mut modifier_snapshot = None;
                loop {
                    if service.cancel_record.load(Ordering::SeqCst) {
                        let _ = handle.emit("hotkey-record-cancelled", ());
                        break;
                    }
                    match listener.recv_timeout(Duration::from_millis(25)) {
                        Ok(event) => {
                            if event.key == Some(Key::Escape) {
                                if event.is_key_down {
                                    let _ = handle.emit("hotkey-record-cancelled", ());
                                    break;
                                }
                                continue;
                            }
                            let Some(key) = event.key else {
                                if event.is_key_down {
                                    if !event.modifiers.is_empty() {
                                        modifier_snapshot = Some(event.modifiers);
                                        let _ = handle.emit(
                                            "hotkey-record-hint",
                                            "Release to use this modifier alone, or press a key to finish.",
                                        );
                                    }
                                } else if event.modifiers.is_empty() {
                                    if let Some(modifiers) = modifier_snapshot.take() {
                                        match Hotkey::new(modifiers, None) {
                                            Ok(hotkey) => {
                                                let _ = handle.emit(
                                                    "hotkey-recorded",
                                                    RecordedHotkey {
                                                        hotkey: hotkey.to_string(),
                                                    },
                                                );
                                                break;
                                            }
                                            Err(error) => {
                                                let _ = handle.emit(
                                                    "hotkey-record-error",
                                                    format!("That shortcut cannot be used: {error}"),
                                                );
                                                break;
                                            }
                                        }
                                    }
                                }
                                continue;
                            };
                            if !event.is_key_down {
                                continue;
                            }
                            if event.modifiers.is_empty() {
                                modifier_snapshot = None;
                                let _ = handle.emit(
                                    "hotkey-record-hint",
                                    "Hold a modifier, or press one modifier alone.",
                                );
                                continue;
                            }
                            match Hotkey::new(event.modifiers, key) {
                                Ok(hotkey) => {
                                    let _ = handle.emit(
                                        "hotkey-recorded",
                                        RecordedHotkey {
                                            hotkey: hotkey.to_string(),
                                        },
                                    );
                                    break;
                                }
                                Err(error) => {
                                    let _ = handle.emit(
                                        "hotkey-record-error",
                                        format!("That key cannot be used: {error}"),
                                    );
                                    break;
                                }
                            }
                        }
                        Err(handy_keys::Error::Timeout) => continue,
                        Err(error) => {
                            let _ = handle.emit(
                                "hotkey-record-error",
                                format!("The keyboard listener stopped: {error}"),
                            );
                            break;
                        }
                    }
                }
                service.recording.store(false, Ordering::SeqCst);
            });

        if spawned.is_err() {
            self.recording.store(false, Ordering::SeqCst);
            return Err("Could not start the shortcut recorder.".to_string());
        }
        Ok(())
    }

    pub fn cancel_recording(&self) {
        self.cancel_record.store(true, Ordering::SeqCst);
    }
}

fn normalize_hotkey(hotkey: &Hotkey) -> Result<Hotkey, String> {
    // Keep the side-specific modifier bits exactly as recorded or saved.
    // A modifier-only shortcut has key = None and is valid.
    if hotkey.modifiers.is_empty() {
        return Err("Hold a modifier, or add a modifier to your key.".to_string());
    }
    Hotkey::new(hotkey.modifiers, hotkey.key).map_err(|e| e.to_string())
}

fn normalize_text(text: &str) -> Result<Hotkey, String> {
    let parsed: Hotkey = text.parse().map_err(|_| "Invalid shortcut.".to_string())?;
    normalize_hotkey(&parsed)
}

#[cfg(test)]
mod tests {
    use super::*;
    use handy_keys::Modifiers;

    #[test]
    fn modifier_only_shortcut_is_allowed() {
        let parsed: Hotkey = "OptRight".parse().unwrap();
        let normalized = normalize_hotkey(&parsed).unwrap();
        assert!(normalized.key.is_none());
        assert_eq!(normalized.modifiers, Modifiers::OPT_RIGHT);
    }

    #[test]
    fn left_and_right_modifiers_stay_different() {
        let left = normalize_hotkey(&"ShiftLeft+Space".parse::<Hotkey>().unwrap()).unwrap();
        let right = normalize_hotkey(&"ShiftRight+Space".parse::<Hotkey>().unwrap()).unwrap();
        assert_ne!(left, right);
        assert_eq!(left.modifiers, Modifiers::SHIFT_LEFT);
        assert_eq!(right.modifiers, Modifiers::SHIFT_RIGHT);
    }

    #[test]
    fn key_shortcut_still_needs_a_modifier() {
        let parsed: Hotkey = "K".parse().unwrap();
        assert!(normalize_hotkey(&parsed).is_err());
    }
}
