//! Text around the cursor and text insertion.
//!
//! On macOS, this uses the Accessibility API (AXUIElement) to read the focused
//! text field, find the selection, and insert text at the cursor. If an app
//! does not support AX insertion, Homer falls back to clipboard paste.
//! That fallback keeps the user's clipboard history clean in most apps.
//! Other platforms use clipboard paste.

use arboard::Clipboard;
use serde::{Deserialize, Serialize};
use std::time::Duration;

#[cfg(target_os = "macos")]
mod macos;

#[cfg(target_os = "macos")]
pub use macos::request_accessibility;

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CursorContext {
    pub before_cursor: Option<String>,
    pub after_cursor: Option<String>,
    pub app_name: Option<String>,
    pub page_title: Option<String>,
}

#[derive(Debug, Clone)]
pub struct InsertOutcome {
    /// True when the text was placed into the focused app.
    pub inserted: bool,
    /// Extra message for the user. Used when the text only reached the clipboard.
    pub notice: Option<String>,
}

pub fn read_context() -> CursorContext {
    #[cfg(target_os = "macos")]
    {
        macos::read_context()
    }
    #[cfg(not(target_os = "macos"))]
    {
        CursorContext::default()
    }
}

pub fn clipboard_only_notice() -> String {
    if cfg!(target_os = "macos") {
        "Copied to your clipboard. Press \u{2318}V to paste.".to_string()
    } else {
        "Copied to your clipboard. Press Ctrl+V to paste.".to_string()
    }
}

/// Inserts text directly on macOS with the Accessibility API. If that fails,
/// falls back to the clipboard and a paste shortcut, then restores the clipboard.
pub fn insert_text(text: &str) -> InsertOutcome {
    #[cfg(target_os = "macos")]
    {
        if macos::insert_text(text) {
            return InsertOutcome {
                inserted: true,
                notice: None,
            };
        }
    }
    clipboard_and_paste(text)
}

/// Copies the text to the clipboard and simulates a paste. If pasting is not
/// available, the text stays on the clipboard and the user is told to paste.
pub fn clipboard_and_paste(text: &str) -> InsertOutcome {
    let mut clipboard = match Clipboard::new() {
        Ok(clipboard) => clipboard,
        Err(_) => {
            return InsertOutcome {
                inserted: false,
                notice: Some("Could not reach the clipboard. Open History to copy the text.".to_string()),
            };
        }
    };
    let previous = clipboard.get_text().ok();
    if clipboard.set_text(text).is_err() {
        return InsertOutcome {
            inserted: false,
            notice: Some("Could not copy the text to the clipboard.".to_string()),
        };
    }

    if !can_simulate_paste() || !simulate_paste() {
        return InsertOutcome {
            inserted: false,
            notice: Some(clipboard_only_notice()),
        };
    }

    // Give the target app time to read the clipboard before restoring it.
    std::thread::sleep(Duration::from_millis(700));
    match previous {
        Some(old) => {
            let _ = clipboard.set_text(old);
        }
        None => {
            let _ = clipboard.clear();
        }
    }

    InsertOutcome {
        inserted: true,
        notice: None,
    }
}

#[cfg(target_os = "macos")]
fn can_simulate_paste() -> bool {
    handy_keys::check_accessibility()
}

#[cfg(not(target_os = "macos"))]
fn can_simulate_paste() -> bool {
    true
}

#[cfg(target_os = "macos")]
fn simulate_paste() -> bool {
    use std::ffi::c_void;

    #[link(name = "ApplicationServices", kind = "framework")]
    extern "C" {
        fn CGEventSourceCreate(state: i32) -> *mut c_void;
        fn CGEventCreateKeyboardEvent(source: *mut c_void, virtual_key: u16, key_down: bool) -> *mut c_void;
        fn CGEventSetFlags(event: *mut c_void, flags: u64);
        fn CGEventPost(tap: u32, event: *mut c_void);
        fn CFRelease(value: *const c_void);
    }

    const KEY_V: u16 = 9;
    const KEY_COMMAND: u16 = 55;
    const MASK_COMMAND: u64 = 1 << 20;
    const HID_EVENT_TAP: u32 = 0;
    const HID_SYSTEM_STATE: i32 = 1;

    unsafe fn post_key(
        source: *mut c_void,
        key: u16,
        down: bool,
        flags: u64,
    ) -> bool {
        let event = CGEventCreateKeyboardEvent(source, key, down);
        if event.is_null() {
            return false;
        }
        CGEventSetFlags(event, flags);
        CGEventPost(HID_EVENT_TAP, event);
        CFRelease(event);
        true
    }

    // Send a full Command key down, V down, V up, Command key up sequence.
    // Some apps, including terminals, ignore a bare flagged V event.
    unsafe {
        let source = CGEventSourceCreate(HID_SYSTEM_STATE);
        if source.is_null() {
            return false;
        }
        let mut sent = post_key(source, KEY_COMMAND, true, MASK_COMMAND);
        std::thread::sleep(Duration::from_millis(12));
        sent = sent && post_key(source, KEY_V, true, MASK_COMMAND);
        std::thread::sleep(Duration::from_millis(12));
        sent = sent && post_key(source, KEY_V, false, MASK_COMMAND);
        std::thread::sleep(Duration::from_millis(12));
        sent = sent && post_key(source, KEY_COMMAND, false, 0);
        CFRelease(source);
        sent
    }
}

#[cfg(target_os = "windows")]
fn simulate_paste() -> bool {
    use enigo::{Direction, Enigo, Key, Keyboard, Settings};
    let Ok(mut enigo) = Enigo::new(&Settings::default()) else {
        return false;
    };
    let result = (|| -> Result<(), enigo::InputError> {
        enigo.key(Key::Control, Direction::Press)?;
        enigo.key(Key::Unicode('v'), Direction::Click)?;
        enigo.key(Key::Control, Direction::Release)?;
        Ok(())
    })();
    result.is_ok()
}

#[cfg(not(any(target_os = "macos", target_os = "windows")))]
fn simulate_paste() -> bool {
    false
}
