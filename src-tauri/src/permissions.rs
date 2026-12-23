use handy_recorder::Permission;
use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PermissionsStatus {
    pub microphone: String,
    pub accessibility: String,
    pub text_context: bool,
    pub platform: String,
    pub microphone_prompt_available: bool,
    pub accessibility_prompt_available: bool,
}

pub fn mic_status_string() -> String {
    match handy_recorder::permission_status() {
        Permission::Granted => "granted",
        Permission::Denied => "denied",
        Permission::NotDetermined => "not_determined",
        _ => "unknown",
    }
    .to_string()
}

pub fn accessibility_status_string() -> String {
    #[cfg(target_os = "macos")]
    {
        if handy_keys::check_accessibility() {
            "granted".to_string()
        } else {
            "denied".to_string()
        }
    }
    #[cfg(not(target_os = "macos"))]
    {
        "not_applicable".to_string()
    }
}

pub fn check() -> PermissionsStatus {
    PermissionsStatus {
        microphone: mic_status_string(),
        accessibility: accessibility_status_string(),
        text_context: cfg!(target_os = "macos"),
        platform: std::env::consts::OS.to_string(),
        microphone_prompt_available: true,
        accessibility_prompt_available: cfg!(target_os = "macos"),
    }
}

#[cfg(target_os = "macos")]
pub fn request_microphone() -> String {
    use block2::RcBlock;
    use objc2::msg_send;
    use objc2::runtime::{AnyClass, AnyObject, Bool};
    use std::sync::mpsc;
    use std::time::Duration;

    #[link(name = "AVFoundation", kind = "framework")]
    extern "C" {
        static AVMediaTypeAudio: *const AnyObject;
    }

    let Some(class) = AnyClass::get(c"AVCaptureDevice") else {
        return mic_status_string();
    };
    let media = unsafe { AVMediaTypeAudio };
    let status: isize = unsafe { msg_send![class, authorizationStatusForMediaType: media] };
    match status {
        3 => return "granted".to_string(),
        2 | 1 => return "denied".to_string(),
        _ => {}
    }

    let (tx, rx) = mpsc::channel();
    let block = RcBlock::new(move |granted: Bool| {
        let _ = tx.send(granted.as_bool());
    });
    let _: () = unsafe {
        msg_send![class, requestAccessForMediaType: media, completionHandler: &*block]
    };
    match rx.recv_timeout(Duration::from_secs(90)) {
        Ok(true) => "granted".to_string(),
        Ok(false) => "denied".to_string(),
        Err(_) => mic_status_string(),
    }
}

#[cfg(not(target_os = "macos"))]
pub fn request_microphone() -> String {
    mic_status_string()
}

pub fn open_microphone_settings() {
    #[cfg(target_os = "macos")]
    {
        let opened = std::process::Command::new("open")
            .arg("x-apple.systempreferences:com.apple.settings.PrivacySecurity.extension?Privacy_Microphone")
            .status()
            .map(|status| status.success())
            .unwrap_or(false);
        if !opened {
            let _ = std::process::Command::new("open")
                .arg("x-apple.systempreferences:com.apple.preference.security?Privacy_Microphone")
                .spawn();
        }
    }
    #[cfg(target_os = "windows")]
    {
        let _ = std::process::Command::new("cmd")
            .args(["/C", "start", "", "ms-settings:privacy-microphone"])
            .spawn();
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        // Most Linux desktops do not have a standard microphone privacy pane.
        // The audio server handles access.
    }
}

pub fn request_accessibility() -> String {
    #[cfg(target_os = "macos")]
    {
        super::accessibility::request_accessibility()
    }
    #[cfg(not(target_os = "macos"))]
    {
        "granted".to_string()
    }
}
