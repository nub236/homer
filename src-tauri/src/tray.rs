use tauri::image::Image;
use tauri::menu::{Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::TrayIconBuilder;
use tauri::{App, AppHandle, Emitter, Manager};

pub fn create(app: &mut App) -> tauri::Result<()> {
    let model = MenuItem::with_id(app, "account", "Model", true, None::<&str>)?;
    let dictionary = MenuItem::with_id(app, "dictionary", "Dictionary", true, None::<&str>)?;
    let mappings = MenuItem::with_id(app, "mappings", "Mappings", true, None::<&str>)?;
    let history = MenuItem::with_id(app, "history", "History", true, None::<&str>)?;
    let home = MenuItem::with_id(app, "settings", "Open Homer", true, None::<&str>)?;
    let quit = MenuItem::with_id(app, "quit", "Quit Homer", true, None::<&str>)?;
    let separator = PredefinedMenuItem::separator(app)?;
    let separator2 = PredefinedMenuItem::separator(app)?;

    let menu = Menu::with_items(
        app,
        &[
            &model,
            &dictionary,
            &mappings,
            &history,
            &separator,
            &home,
            &separator2,
            &quit,
        ],
    )?;

    let mut builder = TrayIconBuilder::with_id("homer-tray")
        .tooltip("Homer")
        .menu(&menu)
        .show_menu_on_left_click(true);

    #[cfg(target_os = "macos")]
    {
        builder = builder.icon_templated(Image::from_bytes(include_bytes!("../icons/tray.png"))?);
    }
    #[cfg(not(target_os = "macos"))]
    {
        builder = builder.icon(Image::from_bytes(include_bytes!("../icons/32x32.png"))?);
    }

    builder
        .on_menu_event(|app, event| match event.id.as_ref() {
            "quit" => app.exit(0),
            "account" => show_main(app, Some("account")),
            "history" => show_main(app, Some("history")),
            "dictionary" => show_main(app, Some("dictionary")),
            "mappings" => show_main(app, Some("mappings")),
            "settings" => show_main(app, Some("settings")),
            _ => {}
        })
        .build(app)?;

    Ok(())
}

/// Shows the main window and, when a page is given, asks the frontend to show it.
pub fn show_main(app: &AppHandle, page: Option<&str>) {
    set_dock_visible(app, true);
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.unminimize();
        let _ = window.show();
        let _ = window.set_focus();
    }
    if let Some(page) = page {
        let _ = app.emit("navigate", page);
    }
}

/// Hides the main window and returns Homer to a menu-bar-only app.
pub fn hide_main(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.hide();
    }
    set_dock_visible(app, false);
}

#[cfg(target_os = "macos")]
pub fn set_dock_visible(app: &AppHandle, visible: bool) {
    use tauri::ActivationPolicy;
    let policy = if visible {
        ActivationPolicy::Regular
    } else {
        ActivationPolicy::Accessory
    };
    let _ = app.set_activation_policy(policy);
}

#[cfg(not(target_os = "macos"))]
pub fn set_dock_visible(_app: &AppHandle, _visible: bool) {}
