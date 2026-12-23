//! Small floating pill that shows the microphone level while Homer dictates.

use tauri::{AppHandle, Manager, WebviewUrl, WebviewWindowBuilder};

const PILL_WIDTH: f64 = 112.0;
const PILL_HEIGHT: f64 = 64.0;

/// Makes the web view fully transparent so only the pill is visible.
#[cfg(target_os = "macos")]
unsafe fn clear_webview_background(view: *mut objc2::runtime::AnyObject, clear: *mut objc2::runtime::AnyObject) {
    use objc2::msg_send;
    use objc2::runtime::{AnyObject, Bool};
    if view.is_null() {
        return;
    }
    let responds_draws: Bool = msg_send![view, respondsToSelector: objc2::sel!(setDrawsBackground:)];
    if responds_draws.as_bool() {
        let _: () = msg_send![view, setDrawsBackground: Bool::NO];
        let _: () = msg_send![view, setOpaque: Bool::NO];
    }
    let responds_under: Bool =
        msg_send![view, respondsToSelector: objc2::sel!(setUnderPageBackgroundColor:)];
    if responds_under.as_bool() {
        let _: () = msg_send![view, setUnderPageBackgroundColor: clear];
    }
    let subviews: *mut AnyObject = msg_send![view, subviews];
    if !subviews.is_null() {
        let count: usize = msg_send![subviews, count];
        for index in 0..count {
            let sub: *mut AnyObject = msg_send![subviews, objectAtIndex: index];
            clear_webview_background(sub, clear);
        }
    }
}

/// Creates the hidden pill window at the bottom center of the main screen.
pub fn create(app: &AppHandle) {
    let mut x = 100.0;
    let mut y = 100.0;
    if let Ok(Some(monitor)) = app.primary_monitor() {
        let area = monitor.work_area();
        let scale = monitor.scale_factor();
        let width = area.size.width as f64 / scale;
        let height = area.size.height as f64 / scale;
        let left = area.position.x as f64 / scale;
        let top = area.position.y as f64 / scale;
        x = left + (width - PILL_WIDTH) / 2.0;
        y = top + height - PILL_HEIGHT - 22.0;
    }

    let built = WebviewWindowBuilder::new(
        app,
        "pill",
        WebviewUrl::App("index.html?view=pill".into()),
    )
    .title("Homer")
    .inner_size(PILL_WIDTH, PILL_HEIGHT)
    .position(x, y)
    .decorations(false)
    .transparent(true)
    .shadow(false)
    .always_on_top(true)
    .visible_on_all_workspaces(true)
    .skip_taskbar(true)
    .resizable(false)
    .maximizable(false)
    .minimizable(false)
    .focused(false)
    .focusable(false)
    .visible(false)
    .build();

    if let Ok(window) = built {
        #[cfg(target_os = "macos")]
        {
            let target = window.clone();
            let _ = window.run_on_main_thread(move || unsafe {
                use objc2::msg_send;
                use objc2::runtime::AnyObject;
                if let Ok(ptr) = target.ns_window() {
                    let ns = ptr as *mut AnyObject;
                    // Show over full-screen apps and on every Space.
                    let behavior: u64 = (1 << 0) | (1 << 4) | (1 << 8);
                    let _: () = msg_send![ns, setCollectionBehavior: behavior];
                    // Status-bar level keeps the pill above full-screen windows.
                    let _: () = msg_send![ns, setLevel: 25isize];
                    let _: () = msg_send![ns, setHasShadow: false];
                    let _: () = msg_send![ns, setIgnoresMouseEvents: true];
                    let _: () = msg_send![ns, setOpaque: objc2::runtime::Bool::NO];
                    let clear: *mut AnyObject = match objc2::runtime::AnyClass::get(c"NSColor") {
                        Some(cls) => {
                            let color: *mut AnyObject = msg_send![cls, clearColor];
                            let _: () = msg_send![ns, setBackgroundColor: color];
                            color
                        }
                        None => std::ptr::null_mut(),
                    };
                    let content: *mut AnyObject = msg_send![ns, contentView];
                    clear_webview_background(content, clear);
                }
            });
        }
    }
}

/// Shows the pill without taking focus from the current app.
pub fn show(app: &AppHandle) {
    let Some(window) = app.get_webview_window("pill") else {
        return;
    };
    #[cfg(target_os = "macos")]
    {
        let target = window.clone();
        let _ = window.run_on_main_thread(move || unsafe {
            use objc2::msg_send;
            use objc2::runtime::AnyObject;
            if let Ok(ptr) = target.ns_window() {
                let ns = ptr as *mut AnyObject;
                let _: () = msg_send![ns, orderFrontRegardless];
            }
        });
    }
    #[cfg(not(target_os = "macos"))]
    {
        let _ = window.show();
    }
}

/// Hides the pill.
pub fn hide(app: &AppHandle) {
    let Some(window) = app.get_webview_window("pill") else {
        return;
    };
    #[cfg(target_os = "macos")]
    {
        let target = window.clone();
        let _ = window.run_on_main_thread(move || unsafe {
            use objc2::msg_send;
            use objc2::runtime::AnyObject;
            if let Ok(ptr) = target.ns_window() {
                let ns = ptr as *mut AnyObject;
                let nil: *mut AnyObject = std::ptr::null_mut();
                let _: () = msg_send![ns, orderOut: nil];
            }
        });
    }
    #[cfg(not(target_os = "macos"))]
    {
        let _ = window.hide();
    }
}
