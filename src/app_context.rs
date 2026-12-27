#![allow(dead_code)]

#[derive(Debug, Clone, PartialEq)]
pub enum AppCategory {
    Coding,
    Chat,
    Email,
    Notes,
    Browser,
    General,
}

#[derive(Debug, Clone)]
pub struct ActiveAppInfo {
    pub name: String,
    pub bundle_id: String,
    pub category: AppCategory,
}

/// Trims and limits nearby app text before it is used as spelling context.
pub fn sanitize_context_text(raw: &str, max_chars: usize) -> Option<String> {
    if max_chars == 0 {
        return None;
    }
    let cleaned: String = raw
        .chars()
        .map(|c| if c == '\0' { ' ' } else { c })
        .collect();
    let trimmed = cleaned.trim();
    if trimmed.is_empty() {
        return None;
    }
    let mut out: String = trimmed.chars().take(max_chars).collect();
    if trimmed.chars().count() > max_chars {
        out.push('…');
    }
    Some(out)
}

/// Trims and keeps the last `max_chars` characters of nearby app text (best for long notes).
pub fn sanitize_context_text_tail(raw: &str, max_chars: usize) -> Option<String> {
    if max_chars == 0 {
        return None;
    }
    let cleaned: String = raw
        .chars()
        .map(|c| if c == '\0' { ' ' } else { c })
        .collect();
    let trimmed = cleaned.trim();
    if trimmed.is_empty() {
        return None;
    }
    let chars: Vec<char> = trimmed.chars().collect();
    if chars.len() > max_chars {
        Some(chars[chars.len() - max_chars..].iter().collect())
    } else {
        Some(trimmed.to_string())
    }
}

#[cfg(target_os = "macos")]
mod focused_text {
    use super::{sanitize_context_text, sanitize_context_text_tail};
    use std::ffi::c_void;

    type CFTypeRef = *const c_void;
    type AXUIElementRef = *mut c_void;
    const K_CF_STRING_ENCODING_UTF8: u32 = 0x0800_0100;

    #[link(name = "ApplicationServices", kind = "framework")]
    extern "C" {
        fn AXUIElementCreateSystemWide() -> AXUIElementRef;
        fn AXUIElementCopyAttributeValue(
            element: AXUIElementRef,
            attribute: CFTypeRef,
            value: *mut CFTypeRef,
        ) -> i32;
        fn AXUIElementSetMessagingTimeout(element: AXUIElementRef, timeout: f32) -> i32;
    }

    #[link(name = "CoreFoundation", kind = "framework")]
    extern "C" {
        fn CFRelease(cf: CFTypeRef);
        fn CFGetTypeID(cf: CFTypeRef) -> usize;
        fn CFStringCreateWithCString(
            alloc: CFTypeRef,
            c_str: *const i8,
            encoding: u32,
        ) -> CFTypeRef;
        fn CFStringGetTypeID() -> usize;
        fn CFStringGetLength(string: CFTypeRef) -> isize;
        fn CFStringGetMaximumSizeForEncoding(length: isize, encoding: u32) -> isize;
        fn CFStringGetCString(
            string: CFTypeRef,
            buffer: *mut i8,
            buffer_size: isize,
            encoding: u32,
        ) -> bool;
    }

    fn attribute_name(name: &'static [u8]) -> CFTypeRef {
        // `name` must be NUL-terminated and valid UTF-8.
        unsafe { CFStringCreateWithCString(std::ptr::null(), name.as_ptr() as *const i8, K_CF_STRING_ENCODING_UTF8) }
    }

    /// Reads the text value of the focused UI element in the frontmost app.
    /// Returns `None` when Accessibility permission is missing or the field has no text.
    pub fn read(max_chars: usize, from_end: bool) -> Option<String> {
        if max_chars == 0 {
            return None;
        }
        unsafe {
            let system = AXUIElementCreateSystemWide();
            if system.is_null() {
                return None;
            }
            let _ = AXUIElementSetMessagingTimeout(system, 0.2);

            let focused_attr = attribute_name(b"AXFocusedUIElement\0");
            if focused_attr.is_null() {
                CFRelease(system);
                return None;
            }

            let mut focused: CFTypeRef = std::ptr::null();
            let status = AXUIElementCopyAttributeValue(system, focused_attr, &mut focused);
            CFRelease(focused_attr);
            if status != 0 || focused.is_null() {
                CFRelease(system);
                return None;
            }

            let value_attr = attribute_name(b"AXValue\0");
            if value_attr.is_null() {
                CFRelease(focused);
                CFRelease(system);
                return None;
            }
            let mut value: CFTypeRef = std::ptr::null();
            let status = AXUIElementCopyAttributeValue(
                focused as AXUIElementRef,
                value_attr,
                &mut value,
            );
            CFRelease(value_attr);
            CFRelease(focused);
            CFRelease(system);

            if status != 0 || value.is_null() {
                return None;
            }
            if CFGetTypeID(value) != CFStringGetTypeID() {
                CFRelease(value);
                return None;
            }

            let len = CFStringGetLength(value);
            let max_size = CFStringGetMaximumSizeForEncoding(len, K_CF_STRING_ENCODING_UTF8);
            if max_size <= 0 || max_size > 1_000_000 {
                CFRelease(value);
                return None;
            }
            let mut buf = vec![0i8; max_size as usize + 1];
            let ok = CFStringGetCString(
                value,
                buf.as_mut_ptr(),
                buf.len() as isize,
                K_CF_STRING_ENCODING_UTF8,
            );
            CFRelease(value);
            if !ok {
                return None;
            }

            let text = std::ffi::CStr::from_ptr(buf.as_ptr())
                .to_string_lossy()
                .to_string();
            if from_end {
                sanitize_context_text_tail(&text, max_chars)
            } else {
                sanitize_context_text(&text, max_chars)
            }
        }
    }
}

/// Reads nearby text from the focused field of the frontmost app for spelling context.
/// Only used when `CONTEXT_AWARENESS=true`. Returns `None` without permission or text.
#[cfg(target_os = "macos")]
pub fn get_focused_text(max_chars: usize) -> Option<String> {
    focused_text::read(max_chars, false)
}

/// Reads the trailing `max_chars` characters from the focused field so long notes
/// keep the most recently dictated text visible for auto-learn.
#[cfg(target_os = "macos")]
pub fn get_focused_text_tail(max_chars: usize) -> Option<String> {
    focused_text::read(max_chars, true)
}

#[cfg(not(target_os = "macos"))]
pub fn get_focused_text_tail(_max_chars: usize) -> Option<String> {
    None
}

#[cfg(not(target_os = "macos"))]
pub fn get_focused_text(_max_chars: usize) -> Option<String> {
    None
}

#[cfg(target_os = "macos")]
pub fn get_active_app() -> ActiveAppInfo {
    use cocoa::base::id;
    use objc::{class, msg_send, sel, sel_impl};

    unsafe {
        let workspace: id = msg_send![class!(NSWorkspace), sharedWorkspace];
        let front_app: id = msg_send![workspace, frontmostApplication];

        if front_app.is_null() {
            return ActiveAppInfo {
                name: "Unknown".to_string(),
                bundle_id: "unknown".to_string(),
                category: AppCategory::General,
            };
        }

        let name_ns: id = msg_send![front_app, localizedName];
        let bundle_ns: id = msg_send![front_app, bundleIdentifier];

        let name = if !name_ns.is_null() {
            let utf8: *const std::os::raw::c_char = msg_send![name_ns, UTF8String];
            if !utf8.is_null() {
                std::ffi::CStr::from_ptr(utf8).to_string_lossy().to_string()
            } else {
                "Unknown".to_string()
            }
        } else {
            "Unknown".to_string()
        };

        let bundle_id = if !bundle_ns.is_null() {
            let utf8: *const std::os::raw::c_char = msg_send![bundle_ns, UTF8String];
            if !utf8.is_null() {
                std::ffi::CStr::from_ptr(utf8).to_string_lossy().to_string()
            } else {
                "unknown".to_string()
            }
        } else {
            "unknown".to_string()
        };

        let category = categorize_app(&bundle_id, &name);

        ActiveAppInfo {
            name,
            bundle_id,
            category,
        }
    }
}

#[cfg(not(target_os = "macos"))]
pub fn get_active_app() -> ActiveAppInfo {
    ActiveAppInfo {
        name: "Desktop App".to_string(),
        bundle_id: "generic".to_string(),
        category: AppCategory::General,
    }
}

fn categorize_app(bundle_id: &str, name: &str) -> AppCategory {
    let bid = bundle_id.to_lowercase();
    let n = name.to_lowercase();

    if bid.contains("vscode")
        || bid.contains("cursor")
        || bid.contains("vscodium")
        || bid.contains("xcode")
        || bid.contains("intellij")
        || bid.contains("pycharm")
        || bid.contains("clion")
        || bid.contains("rustrover")
        || bid.contains("webstorm")
        || bid.contains("terminal")
        || bid.contains("iterm")
        || bid.contains("warp")
        || bid.contains("alacritty")
        || bid.contains("kitty")
        || bid.contains("zed")
        || n.contains("terminal")
        || n.contains("iterm")
    {
        AppCategory::Coding
    } else if bid.contains("slack")
        || bid.contains("telegram")
        || bid.contains("discord")
        || bid.contains("whatsapp")
        || bid.contains("messages")
        || bid.contains("teams")
        || bid.contains("mattermost")
    {
        AppCategory::Chat
    } else if bid.contains("mail")
        || bid.contains("outlook")
        || bid.contains("superhuman")
        || bid.contains("thunderbird")
        || bid.contains("gmail")
    {
        AppCategory::Email
    } else if bid.contains("notes")
        || bid.contains("notion")
        || bid.contains("obsidian")
        || bid.contains("bear")
        || bid.contains("craft")
        || bid.contains("logseq")
        || bid.contains("linear")
    {
        AppCategory::Notes
    } else if bid.contains("chrome")
        || bid.contains("safari")
        || bid.contains("brave")
        || bid.contains("firefox")
        || bid.contains("arc")
        || bid.contains("edge")
    {
        AppCategory::Browser
    } else {
        AppCategory::General
    }
}
