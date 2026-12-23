use super::CursorContext;
use accessibility_sys::*;
use core_foundation::base::{CFRange, CFType, TCFType};
use core_foundation::string::CFString;
use std::ffi::c_void;
use std::ptr;

const MAX_CONTEXT_CHARS: usize = 2000;
const MESSAGING_TIMEOUT_SECONDS: f32 = 0.5;

/// Owns the Core Foundation value that backs an AXUIElementRef.
struct AxElement {
    owner: CFType,
}

impl AxElement {
    fn from_attr(element: AXUIElementRef, attribute: &str) -> Option<Self> {
        let name = CFString::from(attribute);
        let mut value = ptr::null();
        let error = unsafe {
            AXUIElementCopyAttributeValue(element, name.as_concrete_TypeRef(), &mut value)
        };
        if error == kAXErrorSuccess && !value.is_null() {
            let owner = unsafe { CFType::wrap_under_create_rule(value) };
            Some(Self { owner })
        } else {
            None
        }
    }

    fn raw(&self) -> AXUIElementRef {
        self.owner.as_CFTypeRef() as AXUIElementRef
    }

    fn string_attr(&self, attribute: &str) -> Option<String> {
        let value = copy_attr(self.raw(), attribute)?;
        value.downcast::<CFString>().map(|s| s.to_string())
    }
}

fn copy_attr(element: AXUIElementRef, attribute: &str) -> Option<CFType> {
    let name = CFString::from(attribute);
    let mut value = ptr::null();
    let error =
        unsafe { AXUIElementCopyAttributeValue(element, name.as_concrete_TypeRef(), &mut value) };
    if error == kAXErrorSuccess && !value.is_null() {
        Some(unsafe { CFType::wrap_under_create_rule(value) })
    } else {
        None
    }
}

fn system_wide() -> Option<AxElement> {
    let raw = unsafe { AXUIElementCreateSystemWide() };
    if raw.is_null() {
        return None;
    }
    // Take ownership of the created system-wide element.
    let owner = unsafe { CFType::wrap_under_create_rule(raw as *const c_void) };
    unsafe {
        AXUIElementSetMessagingTimeout(raw, MESSAGING_TIMEOUT_SECONDS);
    }
    Some(AxElement { owner })
}

/// Truncates to at most `max` characters from the end (the part nearest the cursor).
fn tail_chars(text: &str, max: usize) -> String {
    let count = text.chars().count();
    if count <= max {
        return text.to_string();
    }
    text.chars().skip(count - max).collect()
}

/// Truncates to at most `max` characters from the start.
fn head_chars(text: &str, max: usize) -> String {
    text.chars().take(max).collect()
}

pub fn read_context() -> CursorContext {
    let Some(system) = system_wide() else {
        return CursorContext::default();
    };

    let mut context = CursorContext::default();

    if let Some(app) = AxElement::from_attr(system.raw(), kAXFocusedApplicationAttribute) {
        unsafe {
            AXUIElementSetMessagingTimeout(app.raw(), MESSAGING_TIMEOUT_SECONDS);
        }
        context.app_name = app.string_attr(kAXTitleAttribute);
        if let Some(window) = AxElement::from_attr(app.raw(), kAXFocusedWindowAttribute) {
            unsafe {
                AXUIElementSetMessagingTimeout(window.raw(), MESSAGING_TIMEOUT_SECONDS);
            }
            context.page_title = window.string_attr(kAXTitleAttribute);
        }
    }

    let Some(element) = AxElement::from_attr(system.raw(), kAXFocusedUIElementAttribute) else {
        return context;
    };
    unsafe {
        AXUIElementSetMessagingTimeout(element.raw(), MESSAGING_TIMEOUT_SECONDS);
    }

    let mut pid: pid_t = 0;
    if unsafe { AXUIElementGetPid(element.raw(), &mut pid) } == kAXErrorSuccess
        && pid == std::process::id() as pid_t
    {
        // The user's cursor is in Homer, not in another app.
        return CursorContext::default();
    }

    let Some(value) = copy_attr(element.raw(), kAXValueAttribute) else {
        return context;
    };
    let Some(value) = value.downcast::<CFString>() else {
        return context;
    };
    let text = value.to_string();

    let Some(range_value) = copy_attr(element.raw(), kAXSelectedTextRangeAttribute) else {
        return context;
    };
    let range_ref = range_value.as_CFTypeRef() as AXValueRef;
    let mut range = CFRange {
        location: 0,
        length: 0,
    };
    let ok = unsafe {
        AXValueGetValue(
            range_ref,
            kAXValueTypeCFRange,
            &mut range as *mut CFRange as *mut c_void,
        )
    };
    if !ok {
        return context;
    }

    // AX ranges are measured in UTF-16 code units.
    let units: Vec<u16> = text.encode_utf16().collect();
    let total = units.len();
    let location = (range.location.max(0) as usize).min(total);
    let length = (range.length.max(0) as usize).min(total - location);
    let end = location + length;

    let before = String::from_utf16_lossy(&units[..location]);
    let after = String::from_utf16_lossy(&units[end..]);

    context.before_cursor = Some(tail_chars(&before, MAX_CONTEXT_CHARS));
    context.after_cursor = Some(head_chars(&after, MAX_CONTEXT_CHARS));
    context
}

/// Asks macOS to show the Accessibility permission prompt for this app.
/// Returns "granted" or "denied".
pub fn request_accessibility() -> String {
    use core_foundation_sys::dictionary::CFDictionaryRef;

    #[link(name = "CoreFoundation", kind = "framework")]
    extern "C" {
        fn CFDictionaryCreate(
            allocator: *const c_void,
            keys: *const *const c_void,
            values: *const *const c_void,
            num_values: isize,
            key_callbacks: *const c_void,
            value_callbacks: *const c_void,
        ) -> *const c_void;
        fn CFRelease(value: *const c_void);
        static kCFTypeDictionaryKeyCallBacks: c_void;
        static kCFTypeDictionaryValueCallBacks: c_void;
        static kCFBooleanTrue: *const c_void;
    }

    if unsafe { AXIsProcessTrusted() } {
        return "granted".to_string();
    }

    unsafe {
        let keys = [kAXTrustedCheckOptionPrompt as *const c_void];
        let values = [kCFBooleanTrue];
        let dictionary = CFDictionaryCreate(
            ptr::null(),
            keys.as_ptr(),
            values.as_ptr(),
            1,
            &kCFTypeDictionaryKeyCallBacks as *const c_void,
            &kCFTypeDictionaryValueCallBacks as *const c_void,
        );
        let trusted = if dictionary.is_null() {
            false
        } else {
            let result = AXIsProcessTrustedWithOptions(dictionary as CFDictionaryRef);
            CFRelease(dictionary);
            result
        };
        if trusted {
            return "granted".to_string();
        }
    }

    // Open the exact Privacy pane so the user can flip the switch.
    let _ = handy_keys::open_accessibility_settings();
    "denied".to_string()
}
