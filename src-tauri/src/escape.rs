//! Cancels an active dictation when the user presses Escape.
//!
//! On macOS, a low-level event tap watches for Escape only while a dictation
//! is running. When it sees a plain Escape press, it cancels the dictation
//! and swallows the key, so the focused app (for example a full-screen video)
//! never sees it. Escape with Command, Option, or Control passes through.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::OnceLock;
use std::thread;
use tauri::AppHandle;

static ACTIVE: AtomicBool = AtomicBool::new(false);
static TRIGGERED: AtomicBool = AtomicBool::new(false);

/// Turns Escape capture on at the start of a dictation and off when it ends.
pub fn set_active(active: bool) {
    TRIGGERED.store(false, Ordering::SeqCst);
    ACTIVE.store(active, Ordering::SeqCst);
}

#[cfg(target_os = "macos")]
mod imp {
    use super::*;
    use std::ffi::c_void;
    use std::ptr;
    use std::sync::atomic::AtomicPtr;

    const KEY_ESCAPE: i64 = 53;
    const EVENT_KEY_DOWN: u32 = 10;
    const EVENT_KEY_UP: u32 = 11;
    const EVENT_TAP_DISABLED_BY_TIMEOUT: u32 = 0xFFFF_FFFE;
    const EVENT_TAP_DISABLED_BY_USER_INPUT: u32 = 0xFFFF_FFFF;
    const FIELD_KEYCODE: u32 = 9;
    const MASK_COMMAND: u64 = 1 << 20;
    const MASK_ALTERNATE: u64 = 1 << 19;
    const MASK_CONTROL: u64 = 1 << 18;

    static APP: OnceLock<AppHandle> = OnceLock::new();
    static STARTED: AtomicBool = AtomicBool::new(false);
    static TAP: AtomicPtr<c_void> = AtomicPtr::new(ptr::null_mut());

    #[link(name = "ApplicationServices", kind = "framework")]
    extern "C" {
        fn CGEventTapCreate(
            tap: u32,
            place: u32,
            options: u32,
            events_of_interest: u64,
            callback: Option<
                unsafe extern "C" fn(*mut c_void, u32, *mut c_void, *mut c_void) -> *mut c_void,
            >,
            user_info: *mut c_void,
        ) -> *mut c_void;
        fn CGEventTapEnable(tap: *mut c_void, enable: bool);
        fn CGEventGetIntegerValueField(event: *mut c_void, field: u32) -> i64;
        fn CGEventGetFlags(event: *mut c_void) -> u64;
    }

    #[link(name = "CoreFoundation", kind = "framework")]
    extern "C" {
        fn CFMachPortCreateRunLoopSource(
            allocator: *const c_void,
            port: *mut c_void,
            order: isize,
        ) -> *mut c_void;
        fn CFRunLoopGetCurrent() -> *mut c_void;
        fn CFRunLoopAddSource(run_loop: *mut c_void, source: *mut c_void, mode: *const c_void);
        fn CFRunLoopRun();
        fn CFRelease(value: *const c_void);
        static kCFRunLoopCommonModes: *const c_void;
    }

    unsafe extern "C" fn callback(
        _proxy: *mut c_void,
        event_type: u32,
        event: *mut c_void,
        _user_info: *mut c_void,
    ) -> *mut c_void {
        if event_type == EVENT_TAP_DISABLED_BY_TIMEOUT
            || event_type == EVENT_TAP_DISABLED_BY_USER_INPUT
        {
            let tap = TAP.load(Ordering::SeqCst);
            if !tap.is_null() {
                CGEventTapEnable(tap, true);
            }
            return event;
        }

        if event.is_null() || !ACTIVE.load(Ordering::SeqCst) {
            return event;
        }
        if event_type != EVENT_KEY_DOWN && event_type != EVENT_KEY_UP {
            return event;
        }
        if CGEventGetIntegerValueField(event, FIELD_KEYCODE) != KEY_ESCAPE {
            return event;
        }

        // Leave shortcuts like Command-Option-Escape alone.
        let flags = CGEventGetFlags(event);
        if flags & (MASK_COMMAND | MASK_ALTERNATE | MASK_CONTROL) != 0 {
            return event;
        }

        if event_type == EVENT_KEY_DOWN && !TRIGGERED.swap(true, Ordering::SeqCst) {
            if let Some(app) = APP.get() {
                let handle = app.clone();
                tauri::async_runtime::spawn(async move {
                    crate::dictation::cancel(&handle);
                });
            }
        }
        ptr::null_mut()
    }

    pub fn start(app: &AppHandle) {
        if STARTED.swap(true, Ordering::SeqCst) {
            return;
        }
        let _ = APP.set(app.clone());
        let spawned = thread::Builder::new()
            .name("homer-escape".to_string())
            .spawn(move || unsafe {
                let mask: u64 = (1 << EVENT_KEY_DOWN) | (1 << EVENT_KEY_UP);
                let tap = CGEventTapCreate(
                    1, // kCGSessionEventTap
                    0, // kCGHeadInsertEventTap
                    0, // kCGEventTapOptionDefault (allows swallowing)
                    mask,
                    Some(callback),
                    ptr::null_mut(),
                );
                if tap.is_null() {
                    // Permission may not be granted yet. Try again later.
                    STARTED.store(false, Ordering::SeqCst);
                    return;
                }
                TAP.store(tap, Ordering::SeqCst);
                let source = CFMachPortCreateRunLoopSource(ptr::null(), tap, 0);
                if source.is_null() {
                    CFRelease(tap as *const c_void);
                    TAP.store(ptr::null_mut(), Ordering::SeqCst);
                    STARTED.store(false, Ordering::SeqCst);
                    return;
                }
                let run_loop = CFRunLoopGetCurrent();
                CFRunLoopAddSource(run_loop, source, kCFRunLoopCommonModes);
                CGEventTapEnable(tap, true);
                CFRunLoopRun();
            });
        if spawned.is_err() {
            STARTED.store(false, Ordering::SeqCst);
        }
    }
}

#[cfg(not(target_os = "macos"))]
mod imp {
    use super::*;

    pub fn start(_app: &AppHandle) {}
}

pub use imp::start;
