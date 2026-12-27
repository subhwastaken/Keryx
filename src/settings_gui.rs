#![allow(unexpected_cfgs)]
#![allow(dead_code)]

#[cfg(target_os = "macos")]
use cocoa::appkit::{NSApp, NSBackingStoreBuffered, NSColor, NSScreen, NSWindow, NSWindowStyleMask};
#[cfg(target_os = "macos")]
use cocoa::base::{id, nil, NO, YES};
#[cfg(target_os = "macos")]
use cocoa::foundation::{NSPoint, NSRect, NSSize, NSString};
#[cfg(target_os = "macos")]
use objc::{class, msg_send, sel, sel_impl};
use parking_lot::Mutex;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

#[cfg(target_os = "macos")]
#[derive(Copy, Clone, Debug)]
struct SendPtr(usize);
#[cfg(target_os = "macos")]
unsafe impl Send for SendPtr {}
#[cfg(target_os = "macos")]
unsafe impl Sync for SendPtr {}

#[cfg(target_os = "macos")]
impl SendPtr {
    fn from_id(ptr: id) -> Self {
        SendPtr(ptr as usize)
    }
    fn to_id(self) -> id {
        self.0 as id
    }
}

#[cfg(target_os = "macos")]
static CURRENT_WINDOW: Mutex<Option<SendPtr>> = Mutex::new(None);
#[cfg(target_os = "macos")]
static CURRENT_MONITOR: Mutex<Option<SendPtr>> = Mutex::new(None);
#[cfg(not(target_os = "macos"))]
static CURRENT_WINDOW: Mutex<Option<usize>> = Mutex::new(None);
#[cfg(not(target_os = "macos"))]
static CURRENT_MONITOR: Mutex<Option<usize>> = Mutex::new(None);
static SETTINGS_OPENING: AtomicBool = AtomicBool::new(false);

type CallbackMap = HashMap<usize, Box<dyn FnMut() + Send>>;

#[cfg(target_os = "macos")]
fn run_on_main_thread<F: FnOnce() + Send + 'static>(f: F) {
    #[link(name = "System")]
    extern "C" {
        fn dispatch_async_f(
            queue: *mut std::ffi::c_void,
            context: *mut std::ffi::c_void,
            work: extern "C" fn(*mut std::ffi::c_void),
        );
        static _dispatch_main_q: std::ffi::c_void;
    }
    #[link(name = "CoreFoundation", kind = "framework")]
    extern "C" {
        fn CFRunLoopGetMain() -> *mut std::ffi::c_void;
        fn CFRunLoopWakeUp(rl: *mut std::ffi::c_void);
    }

    extern "C" fn trampoline<F: FnOnce()>(context: *mut std::ffi::c_void) {
        unsafe {
            let b = Box::from_raw(context as *mut F);
            b();
        }
    }

    let boxed = Box::new(f);
    let raw = Box::into_raw(boxed) as *mut std::ffi::c_void;
    unsafe {
        let main_q = &_dispatch_main_q as *const _ as *mut std::ffi::c_void;
        dispatch_async_f(main_q, raw, trampoline::<F>);
        let rl = CFRunLoopGetMain();
        if !rl.is_null() {
            CFRunLoopWakeUp(rl);
        }
    }
}

fn get_config_path() -> PathBuf {
    if let Some(home) = dirs::home_dir() {
        let dir = home.join(".config/keryx");
        let _ = std::fs::create_dir_all(&dir);
        let path = dir.join(".env");
        if !path.exists() {
            let legacy = home.join(".config/wisprflow/.env");
            if legacy.exists() {
                let _ = std::fs::copy(&legacy, &path);
            } else {
                let default_content = include_str!("../config/.env.example");
                let _ = std::fs::write(&path, default_content);
            }
        }
        path
    } else {
        PathBuf::from(".env")
    }
}

fn read_env_file() -> HashMap<String, String> {
    let mut map = HashMap::new();
    let path = get_config_path();
    if let Ok(content) = std::fs::read_to_string(&path) {
        for line in content.lines() {
            let line = line.trim();
            if line.starts_with('#') || line.is_empty() {
                continue;
            }
            if let Some((k, v)) = line.split_once('=') {
                map.insert(k.trim().to_string(), v.trim().to_string());
            }
        }
    }
    map
}

pub fn save_env_file(updates: &HashMap<String, String>) -> Result<(), String> {
    crate::paths::save_env_file(updates)
}

// ── Dropdown Item Definitions & Value Mapping ────────────────────────────────

const HOTKEY_OPTIONS: &[(&str, &str)] = &[
    ("Right Option (Recommended)", "right_alt"),
    ("Left Option", "option"),
    ("Right Control", "right_control"),
    ("Left Control", "control"),
    ("Right Shift", "right_shift"),
    ("Left Shift", "shift"),
    ("Caps Lock", "caps_lock"),
    ("Fn / Globe", "fn"),
    ("Space", "space"),
    ("F1", "f1"),
    ("F2", "f2"),
    ("F3", "f3"),
    ("F4", "f4"),
    ("F5", "f5"),
    ("F6", "f6"),
    ("F7", "f7"),
    ("F8", "f8"),
    ("F9", "f9"),
    ("F10", "f10"),
    ("F11", "f11"),
    ("F12", "f12"),
    ("Key D", "d"),
    ("Key A", "a"),
];

const MODE_OPTIONS: &[(&str, bool)] = &[
    ("AI Polish (Format, Punctuate & Remove Fillers)", true),
    ("Instant STT (0ms Latency, Direct Paste)", false),
];

const STT_OPTIONS: &[(&str, &str)] = &[
    ("Auto (Offline first, cloud fallback)", "auto"),
    ("Offline (On this device)", "local"),
    ("NVIDIA (Fast cloud)", "nvidia"),
    ("Groq (Fast cloud)", "groq"),
    ("OpenAI (Cloud)", "openai"),
];

#[cfg(target_os = "macos")]
const LLM_PROV_OPTIONS: &[(&str, &str)] = &[
    ("Built-in (No key needed)", "apple"),
    ("NVIDIA (Free tier)", "nvidia"),
    ("Groq (Fast)", "groq"),
    ("OpenAI", "openai"),
    ("Off (Raw speech only)", "none"),
];

#[cfg(not(target_os = "macos"))]
const LLM_PROV_OPTIONS: &[(&str, &str)] = &[
    ("NVIDIA (Free tier)", "nvidia"),
    ("Groq (Fast)", "groq"),
    ("OpenAI", "openai"),
    ("Off (Raw speech only)", "none"),
];

fn get_models_for_provider(provider: &str) -> &'static [(&'static str, &'static str)] {
    match provider {
        "apple" => &[
            ("Built-in local tidy", "apple-fm-3b"),
        ],
        "groq" => &[
            ("Llama 3.3 70B Versatile (Groq)", "llama-3.3-70b-versatile"),
            ("Llama 3.1 8B Instant (Groq Ultra-Fast)", "llama-3.1-8b-instant"),
        ],
        "openai" => &[
            ("GPT-4o Mini (OpenAI)", "gpt-4o-mini"),
            ("GPT-4o (OpenAI High Accuracy)", "gpt-4o"),
        ],
        "none" => &[
            ("None (AI Post-Processing Disabled)", "none"),
        ],
        _ => &[
            ("Nemotron 3.5 Lightning 30B (Fastest Live)", "nvidia/nemotron-3.5-lightning-30b-a3b"),
            ("Laguna XS 2.1 (Poolside)", "poolside/laguna-xs-2.1"),
            ("Llama 3.1 8B Instruct", "meta/llama-3.1-8b-instruct"),
        ],
    }
}

#[cfg(target_os = "macos")]
unsafe fn populate_model_popup(popup: cocoa::base::id, provider_val: &str, current_model: &str) {
    let () = msg_send![popup, removeAllItems];
    let models = get_models_for_provider(provider_val);

    for &(title, _) in models {
        let ns_str = NSString::alloc(cocoa::base::nil).init_str(title);
        let () = msg_send![popup, addItemWithTitle: ns_str];
    }

    let selected_title = models
        .iter()
        .find(|(_, val)| *val == current_model)
        .map(|(t, _)| *t)
        .unwrap_or(models[0].0);

    let sel_ns = NSString::alloc(cocoa::base::nil).init_str(selected_title);
    let () = msg_send![popup, selectItemWithTitle: sel_ns];

    let is_interactive = provider_val != "apple" && provider_val != "none";
    let () = msg_send![popup, setEnabled: if is_interactive { cocoa::base::YES } else { cocoa::base::NO }];
}

/// Helper to get friendly display name for a hotkey string
fn get_hotkey_display_name(hotkey_str: &str) -> String {
    #[cfg(target_os = "macos")]
    {
        let keycodes = crate::macos_hotkey::cgeventtap::hotkey_str_to_keycodes(hotkey_str);
        if let Some(&kc) = keycodes.first() {
            return crate::macos_hotkey::cgeventtap::keycode_to_name(kc).to_string();
        }
    }
    hotkey_str.replace('_', " ").to_uppercase()
}

/// Opens the clean, native macOS Settings Window styled in #2563EB -> #3B82F6 -> #60A5FA
pub fn open_settings_window() {
    #[cfg(target_os = "macos")]
    {
        if SETTINGS_OPENING.compare_exchange(false, true, Ordering::SeqCst, Ordering::SeqCst).is_err() {
            println!("[settings] Already opening, ignoring duplicate request");
            return;
        }

        run_on_main_thread(move || unsafe {
            SETTINGS_OPENING.store(false, Ordering::SeqCst);

            let mut guard = CURRENT_WINDOW.lock();
            if let Some(existing) = *guard {
                let win = existing.to_id();
                let is_visible: bool = msg_send![win, isVisible];
                if is_visible {
                    let () = msg_send![win, makeKeyAndOrderFront: nil];
                    let () = msg_send![NSApp(), activateIgnoringOtherApps: YES];
                    return;
                }
            }

            let env = read_env_file();
            let raw_hotkey = env.get("HOTKEY").cloned().unwrap_or_else(|| "right_alt".into());
            let raw_stt = env.get("TRANSCRIPTION_PROVIDER").cloned().unwrap_or_else(|| "auto".into());
            let raw_llm_prov = env.get("LLM_PROVIDER").cloned().unwrap_or_else(|| "nvidia".into());
            let raw_model = env.get("NVIDIA_LLM_MODEL").cloned().unwrap_or_else(|| "nvidia/nemotron-3.5-lightning-30b-a3b".into());
            let raw_theme = env.get("THEME").cloned().unwrap_or_else(|| "dark".into());
            let is_web_theme = raw_theme.eq_ignore_ascii_case("light") || raw_theme.eq_ignore_ascii_case("website");
            let raw_whisper_model = env.get("WHISPER_MODEL").cloned().unwrap_or_else(|| "ggml-small.en.bin".into());
            let raw_nv_key = env.get("NVIDIA_API_KEY").cloned().unwrap_or_default();
            let raw_gq_key = env.get("GROQ_API_KEY").cloned().unwrap_or_default();
            let raw_oa_key = env.get("OPENAI_API_KEY").cloned().unwrap_or_default();

            let initial_ai_post = match env.get("AI_POSTPROCESSING").map(|s| s.to_lowercase()).as_deref() {
                Some("false") | Some("0") | Some("no") | Some("off") => false,
                Some("true") | Some("1") | Some("yes") | Some("on") => true,
                _ => raw_llm_prov.to_lowercase() != "none",
            };

            // Window geometry (Generous 796pt height for balanced card spacing)
            let win_width = 540.0;
            let win_height = 796.0;

            let rect = NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(win_width, win_height));
            let style_mask = NSWindowStyleMask::NSTitledWindowMask
                | NSWindowStyleMask::NSClosableWindowMask
                | NSWindowStyleMask::NSMiniaturizableWindowMask;

            let win: id = msg_send![class!(NSWindow), alloc];
            let win = win.initWithContentRect_styleMask_backing_defer_(
                rect,
                style_mask,
                NSBackingStoreBuffered,
                NO,
            );
            let () = msg_send![win, setReleasedWhenClosed: NO];

            let title = NSString::alloc(nil).init_str("Keryx Settings");
            let () = msg_send![win, setTitle: title];
            let () = msg_send![win, center];

            // Appearance & Theme (Dark midnight vs Website ivory/coral/violet/mint)
            let app_cls = class!(NSAppearance);
            let appearance_name = if is_web_theme {
                "NSAppearanceNameAqua"
            } else {
                "NSAppearanceNameDarkAqua"
            };
            let appearance: id = msg_send![app_cls, appearanceNamed: NSString::alloc(nil).init_str(appearance_name)];
            let () = msg_send![win, setAppearance: appearance];

            let bg_color = if is_web_theme {
                NSColor::colorWithCalibratedRed_green_blue_alpha_(nil, 1.000, 1.000, 0.922, 1.0) // #FFFFEB ivory
            } else {
                NSColor::colorWithCalibratedRed_green_blue_alpha_(nil, 0.051, 0.067, 0.090, 1.0) // #0D1117 midnight
            };
            let () = msg_send![win, setBackgroundColor: bg_color];

            let content_view: id = msg_send![win, contentView];

            // ── Header: KERYX Title (pink in Light mode only, white in Dark mode) ─────
            let header_logo = create_label("KERYX", 22.0, true, 20.0, 738.0, 200.0, 28.0);
            let title_color = if is_web_theme {
                NSColor::colorWithCalibratedRed_green_blue_alpha_(nil, 0.851, 0.659, 0.969, 1.0) // #D9A8F7 soft lilac (same hue as #F0D7FF)
            } else {
                NSColor::colorWithCalibratedRed_green_blue_alpha_(nil, 1.0, 1.0, 1.0, 1.0) // pure white
            };
            let () = msg_send![header_logo, setTextColor: title_color];
            let () = msg_send![content_view, addSubview: header_logo];

            let theme_titles = ["Dark", "Light"];
            let selected_theme_title = if is_web_theme { theme_titles[1] } else { theme_titles[0] };
            let popup_theme = create_popup_button(&theme_titles, selected_theme_title, 410.0, 738.0, 110.0, 26.0);
            let () = msg_send![content_view, addSubview: popup_theme];

            let sub_title = create_label("High-Performance Speech Intelligence & Dictation", 11.5, false, 20.0, 718.0, 500.0, 16.0);
            let ice_blue_sub = if is_web_theme {
                NSColor::colorWithCalibratedRed_green_blue_alpha_(nil, 0.443, 0.443, 0.431, 1.0) // #71716E graphite
            } else {
                NSColor::colorWithCalibratedRed_green_blue_alpha_(nil, 0.576, 0.773, 0.992, 1.0) // #93C5FD ice blue
            };
            let () = msg_send![sub_title, setTextColor: ice_blue_sub];
            let () = msg_send![content_view, addSubview: sub_title];

            // ── Card 1: GENERAL & HOTKEY (y: 600.0, h: 104.0) ─────────────────
            let card1 = create_card_view(20.0, 600.0, 500.0, 104.0);
            let () = msg_send![content_view, addSubview: card1];

            let sec1_title = create_section_header("GENERAL", 16.0, 76.0);
            let () = msg_send![card1, addSubview: sec1_title];

            let lbl_hk = create_field_label("Activation Key:", 16.0, 38.0, 120.0);
            let () = msg_send![card1, addSubview: lbl_hk];

            let mut hotkey_titles: Vec<String> = HOTKEY_OPTIONS.iter().map(|(t, _)| t.to_string()).collect();
            let current_hk_val_arc = Arc::new(Mutex::new(raw_hotkey.clone()));

            let selected_hk_title = HOTKEY_OPTIONS
                .iter()
                .find(|(_, val)| *val == raw_hotkey.as_str())
                .map(|(t, _)| t.to_string())
                .unwrap_or_else(|| {
                    let custom_title = format!("Custom ({})", get_hotkey_display_name(&raw_hotkey));
                    hotkey_titles.push(custom_title.clone());
                    custom_title
                });

            let hk_title_refs: Vec<&str> = hotkey_titles.iter().map(|s| s.as_str()).collect();
            let popup_hotkey = create_popup_button(&hk_title_refs, &selected_hk_title, 140.0, 34.0, 210.0, 28.0);
            let () = msg_send![card1, addSubview: popup_hotkey];

            // Interactive Record Button
            let btn_record: id = msg_send![class!(NSButton), alloc];
            let rec_frame = NSRect::new(NSPoint::new(358.0, 34.0), NSSize::new(126.0, 28.0));
            let btn_record: id = msg_send![btn_record, initWithFrame: rec_frame];
            let () = msg_send![btn_record, setTitle: NSString::alloc(nil).init_str("Capture Key...")];
            let () = msg_send![btn_record, setBezelStyle: 1];
            let () = msg_send![card1, addSubview: btn_record];

            let hk_hint = create_label("Hold key to talk • Double-tap for continuous hands-free", 10.5, false, 16.0, 10.0, 460.0, 16.0);
            let muted = NSColor::colorWithCalibratedRed_green_blue_alpha_(nil, 0.45, 0.55, 0.70, 1.0);
            let () = msg_send![hk_hint, setTextColor: muted];
            let () = msg_send![card1, addSubview: hk_hint];

            // ── Card 2: ENGINE & MODELS (y: 258.0, h: 328.0) ─────────────────
            let card2 = create_card_view(20.0, 258.0, 500.0, 328.0);
            let () = msg_send![content_view, addSubview: card2];

            let sec2_title = create_section_header("ENGINE & MODELS", 16.0, 298.0);
            let () = msg_send![card2, addSubview: sec2_title];

            // Row 1: Processing Mode
            let lbl_mode = create_field_label("Processing Mode:", 16.0, 262.0, 130.0);
            let () = msg_send![card2, addSubview: lbl_mode];

            let mode_titles: Vec<&str> = MODE_OPTIONS.iter().map(|(t, _)| *t).collect();
            let selected_mode_title = if initial_ai_post {
                MODE_OPTIONS[0].0
            } else {
                MODE_OPTIONS[1].0
            };
            let popup_mode = create_popup_button(&mode_titles, selected_mode_title, 140.0, 258.0, 344.0, 28.0);
            let () = msg_send![card2, addSubview: popup_mode];

            // Row 2: STT Engine
            let lbl_stt = create_field_label("Speech Engine:", 16.0, 220.0, 130.0);
            let () = msg_send![card2, addSubview: lbl_stt];

            let stt_titles: Vec<&str> = STT_OPTIONS.iter().map(|(t, _)| *t).collect();
            let selected_stt_title = STT_OPTIONS
                .iter()
                .find(|(_, val)| *val == raw_stt.to_lowercase().as_str())
                .map(|(t, _)| *t)
                .unwrap_or(STT_OPTIONS[0].0);
            let popup_stt = create_popup_button(&stt_titles, selected_stt_title, 140.0, 216.0, 344.0, 28.0);
            let () = msg_send![card2, addSubview: popup_stt];

            // Row 3: Local Whisper Model + In-App Auto Downloader
            let lbl_lm = create_field_label("Local Model:", 16.0, 178.0, 130.0);
            let () = msg_send![card2, addSubview: lbl_lm];

            let local_model_titles: Vec<&str> = crate::model_downloader::WHISPER_MODELS
                .iter()
                .map(|m| m.name)
                .collect();

            let active_whisper_info = crate::model_downloader::find_model_info(&raw_whisper_model)
                .unwrap_or(&crate::model_downloader::WHISPER_MODELS[0]);

            let popup_local_model = create_popup_button(&local_model_titles, active_whisper_info.name, 140.0, 174.0, 220.0, 28.0);
            let () = msg_send![card2, addSubview: popup_local_model];

            // Download Model Button
            let btn_download_model: id = msg_send![class!(NSButton), alloc];
            let dl_frame = NSRect::new(NSPoint::new(366.0, 174.0), NSSize::new(118.0, 28.0));
            let btn_download_model: id = msg_send![btn_download_model, initWithFrame: dl_frame];
            let is_installed_init = crate::model_downloader::is_model_installed(active_whisper_info.filename);
            let init_dl_title = if is_installed_init { "Installed" } else { "Download" };
            let () = msg_send![btn_download_model, setTitle: NSString::alloc(nil).init_str(init_dl_title)];
            let () = msg_send![btn_download_model, setBezelStyle: 1];
            let () = msg_send![btn_download_model, setEnabled: if is_installed_init { NO } else { YES }];
            let () = msg_send![card2, addSubview: btn_download_model];

            // Progress Bar (NSProgressIndicator)
            let pb_frame = NSRect::new(NSPoint::new(140.0, 152.0), NSSize::new(220.0, 12.0));
            let progress_bar: id = msg_send![class!(NSProgressIndicator), alloc];
            let progress_bar: id = msg_send![progress_bar, initWithFrame: pb_frame];
            let () = msg_send![progress_bar, setIndeterminate: NO];
            let () = msg_send![progress_bar, setMinValue: 0.0f64];
            let () = msg_send![progress_bar, setMaxValue: 100.0f64];
            let () = msg_send![progress_bar, setDoubleValue: 0.0f64];
            let () = msg_send![progress_bar, setHidden: YES];
            let () = msg_send![card2, addSubview: progress_bar];

            // Model Status / Progress Text Label
            let init_status_text = if is_installed_init {
                "✓ Model ready on disk"
            } else {
                "⚠️ Model not downloaded on disk"
            };
            let lbl_model_status = create_label(init_status_text, 10.5, false, 140.0, 148.0, 344.0, 18.0);
            let sky_blue = NSColor::colorWithCalibratedRed_green_blue_alpha_(nil, 0.376, 0.647, 0.980, 1.0);
            let () = msg_send![lbl_model_status, setTextColor: if is_installed_init { sky_blue } else { ice_blue_sub }];
            let () = msg_send![card2, addSubview: lbl_model_status];

            // Step 2 sub-header: clarifies Voice->Text (above) vs optional Cloud Cleanup & Translate (below)
            let step2_hdr = create_section_header("2. CLEANUP & TRANSLATE (OPTIONAL)", 16.0, 120.0);
            let () = msg_send![card2, addSubview: step2_hdr];

            // Row 4: AI Provider
            let lbl_lp = create_field_label("AI Provider:", 16.0, 90.0, 130.0);
            let () = msg_send![card2, addSubview: lbl_lp];

            let lp_titles: Vec<&str> = LLM_PROV_OPTIONS.iter().map(|(t, _)| *t).collect();
            let selected_lp_title = LLM_PROV_OPTIONS
                .iter()
                .find(|(_, val)| *val == raw_llm_prov.to_lowercase().as_str())
                .map(|(t, _)| *t)
                .unwrap_or(LLM_PROV_OPTIONS[0].0);
            let popup_lp = create_popup_button(&lp_titles, selected_lp_title, 140.0, 86.0, 344.0, 28.0);
            let () = msg_send![card2, addSubview: popup_lp];

            // Row 5: LLM Model
            let lbl_m = create_field_label("AI Model:", 16.0, 48.0, 130.0);
            let () = msg_send![card2, addSubview: lbl_m];

            let popup_model = create_popup_button(&[], "", 140.0, 44.0, 246.0, 28.0);
            let raw_lp_val = LLM_PROV_OPTIONS
                .iter()
                .find(|(_, val)| *val == raw_llm_prov.to_lowercase().as_str())
                .map(|(_, val)| *val)
                .unwrap_or(LLM_PROV_OPTIONS[0].1);
            populate_model_popup(popup_model, raw_lp_val, &raw_model);
            let () = msg_send![card2, addSubview: popup_model];

            // Live Refresh & Find Fastest buttons (work for whichever provider is selected, no Terminal needed)
            let refresh_btn: id = msg_send![class!(NSButton), alloc];
            let refresh_frame = NSRect::new(NSPoint::new(394.0, 44.0), NSSize::new(90.0, 28.0));
            let refresh_btn: id = msg_send![refresh_btn, initWithFrame: refresh_frame];
            let () = msg_send![refresh_btn, setTitle: NSString::alloc(nil).init_str("↻ Refresh")];
            let () = msg_send![refresh_btn, setBezelStyle: 1];
            let () = msg_send![card2, addSubview: refresh_btn];

            let fastest_btn: id = msg_send![class!(NSButton), alloc];
            let fastest_frame = NSRect::new(NSPoint::new(140.0, 14.0), NSSize::new(160.0, 24.0));
            let fastest_btn: id = msg_send![fastest_btn, initWithFrame: fastest_frame];
            let () = msg_send![fastest_btn, setTitle: NSString::alloc(nil).init_str("Use Fastest Model")];
            let () = msg_send![fastest_btn, setBezelStyle: 1];
            let () = msg_send![card2, addSubview: fastest_btn];

            // ── Card 3: API CREDENTIALS (y: 58.0, h: 186.0) ───────────────────
            let card3 = create_card_view(20.0, 58.0, 500.0, 186.0);
            let () = msg_send![content_view, addSubview: card3];

            let sec3_title = create_section_header("CLOUD KEYS (OPTIONAL)", 16.0, 156.0);
            let () = msg_send![card3, addSubview: sec3_title];

            // Row 1: NVIDIA Key
            let lbl_nv = create_field_label("NVIDIA Key:", 16.0, 122.0, 120.0);
            let () = msg_send![card3, addSubview: lbl_nv];
            let input_nv = create_text_field(&raw_nv_key, "nvapi-...", 140.0, 120.0, 344.0, 24.0);
            let () = msg_send![card3, addSubview: input_nv];

            // Row 2: Groq Key
            let lbl_gq = create_field_label("Groq Key:", 16.0, 80.0, 120.0);
            let () = msg_send![card3, addSubview: lbl_gq];
            let input_gq = create_text_field(&raw_gq_key, "gsk_...", 140.0, 78.0, 344.0, 24.0);
            let () = msg_send![card3, addSubview: input_gq];

            // Row 3: OpenAI Key
            let lbl_oa = create_field_label("OpenAI Key:", 16.0, 38.0, 120.0);
            let () = msg_send![card3, addSubview: lbl_oa];
            let input_oa = create_text_field(&raw_oa_key, "sk-...", 140.0, 36.0, 344.0, 24.0);
            let () = msg_send![card3, addSubview: input_oa];

            // Friendly privacy note (no technical file paths or CLI commands)
            let cred_note = create_label("Keys stay stored locally on your device.", 10.5, false, 16.0, 10.0, 468.0, 16.0);
            let () = msg_send![cred_note, setTextColor: muted];
            let () = msg_send![card3, addSubview: cred_note];

            // ── Footer: Status & Action Buttons (y: 14.0) ───────────────────
            let status_lbl = create_label("", 11.5, false, 24.0, 18.0, 280.0, 20.0);
            let () = msg_send![status_lbl, setTextColor: sky_blue];
            let () = msg_send![content_view, addSubview: status_lbl];

            // Cancel Button
            let cancel_btn: id = msg_send![class!(NSButton), alloc];
            let cancel_frame = NSRect::new(NSPoint::new(310.0, 14.0), NSSize::new(90.0, 32.0));
            let cancel_btn: id = msg_send![cancel_btn, initWithFrame: cancel_frame];
            let () = msg_send![cancel_btn, setTitle: NSString::alloc(nil).init_str("Cancel")];
            let () = msg_send![cancel_btn, setBezelStyle: 1];
            let () = msg_send![content_view, addSubview: cancel_btn];

            // Save & Apply Button
            let save_btn: id = msg_send![class!(NSButton), alloc];
            let save_frame = NSRect::new(NSPoint::new(410.0, 14.0), NSSize::new(110.0, 32.0));
            let save_btn: id = msg_send![save_btn, initWithFrame: save_frame];
            let () = msg_send![save_btn, setTitle: NSString::alloc(nil).init_str("Save & Apply")];
            let () = msg_send![save_btn, setBezelStyle: 1];
            let () = msg_send![save_btn, setKeyEquivalent: NSString::alloc(nil).init_str("\r")];
            let () = msg_send![content_view, addSubview: save_btn];

            // Pointers for action closures
            let popup_hk_p = SendPtr::from_id(popup_hotkey);
            let mode_p = SendPtr::from_id(popup_mode);
            let stt_p = SendPtr::from_id(popup_stt);
            let lp_p = SendPtr::from_id(popup_lp);
            let model_p = SendPtr::from_id(popup_model);
            let nv_p = SendPtr::from_id(input_nv);
            let gq_p = SendPtr::from_id(input_gq);
            let oa_p = SendPtr::from_id(input_oa);
            let status_p = SendPtr::from_id(status_lbl);
            let win_p = SendPtr::from_id(win);
            let rec_btn_p = SendPtr::from_id(btn_record);

            let dl_btn_p = SendPtr::from_id(btn_download_model);
            let pb_p = SendPtr::from_id(progress_bar);
            let model_status_p = SendPtr::from_id(lbl_model_status);
            let local_model_p = SendPtr::from_id(popup_local_model);

            // Track last valid installed model name for automatic rollback if uninstalled selection is cancelled
            let last_valid_model_name = Arc::new(Mutex::new(active_whisper_info.name.to_string()));

            // ── In-App Automatic Whisper Model Downloader Logic ──────────────
            let cancel_dl_flag = Arc::new(AtomicBool::new(false));

            let start_model_download = {
                let pb_p = pb_p.clone();
                let model_status_p = model_status_p.clone();
                let dl_btn_p = dl_btn_p.clone();
                let cancel_dl_flag = cancel_dl_flag.clone();
                let last_valid_model_name = last_valid_model_name.clone();

                Arc::new(move |model_info: crate::model_downloader::WhisperModelInfo| {
                    let pb = pb_p.to_id();
                    let status = model_status_p.to_id();
                    let btn = dl_btn_p.to_id();

                    let () = msg_send![btn, setEnabled: NO];
                    let () = msg_send![btn, setTitle: NSString::alloc(nil).init_str("Downloading...")];
                    let () = msg_send![pb, setHidden: NO];
                    let () = msg_send![pb, setDoubleValue: 0.0f64];
                    let ice = NSColor::colorWithCalibratedRed_green_blue_alpha_(nil, 0.576, 0.773, 0.992, 1.0);
                    let () = msg_send![status, setTextColor: ice];
                    set_text(status, "Connecting to download server...");

                    let pb_ptr = pb_p.clone();
                    let status_ptr = model_status_p.clone();
                    let btn_ptr = dl_btn_p.clone();
                    let flag = cancel_dl_flag.clone();
                    let last_valid_clone = last_valid_model_name.clone();
                    let model_title_saved = model_info.name.to_string();

                    tokio::spawn(async move {
                        let pb_inner = pb_ptr.clone();
                        let status_inner = status_ptr.clone();

                        let res = crate::model_downloader::download_model_streaming(
                            &model_info,
                            flag,
                            move |frac, downloaded, total| {
                                let p = pb_inner.clone();
                                let s = status_inner.clone();
                                run_on_main_thread(move || {
                                    let _: () = msg_send![p.to_id(), setDoubleValue: frac * 100.0];
                                    let mb_down = downloaded as f64 / (1024.0 * 1024.0);
                                    let mb_total = total as f64 / (1024.0 * 1024.0);
                                    let text = format!("Downloading... {:.0}% ({:.1} MB / {:.1} MB)", frac * 100.0, mb_down, mb_total);
                                    set_text(s.to_id(), &text);
                                });
                            },
                        ).await;

                        run_on_main_thread(move || {
                            let pb = pb_ptr.to_id();
                            let status = status_ptr.to_id();
                            let btn = btn_ptr.to_id();

                            let () = msg_send![pb, setHidden: YES];

                            match res {
                                Ok(path) => {
                                    *last_valid_clone.lock() = model_title_saved;
                                    let () = msg_send![btn, setTitle: NSString::alloc(nil).init_str("Installed")];
                                    let () = msg_send![btn, setEnabled: NO];
                                    let fname = path.file_name().and_then(|f| f.to_str()).unwrap_or("model");
                                    let msg = format!("✓ {} active & ready!", fname);
                                    set_text(status, &msg);
                                    let sky = NSColor::colorWithCalibratedRed_green_blue_alpha_(nil, 0.376, 0.647, 0.980, 1.0);
                                    let () = msg_send![status, setTextColor: sky];
                                }
                                Err(e) => {
                                    let () = msg_send![btn, setTitle: NSString::alloc(nil).init_str("Retry")];
                                    let () = msg_send![btn, setEnabled: YES];
                                    let coral = NSColor::colorWithCalibratedRed_green_blue_alpha_(nil, 0.98, 0.45, 0.45, 1.0);
                                    let () = msg_send![status, setTextColor: coral];
                                    set_text(status, &format!("Download failed: {}", e));
                                }
                            }
                        });
                    });
                })
            };

            // ── Download Button Direct Click ─────────────────────────────────
            let dl_fn_for_btn = start_model_download.clone();
            let local_model_p_for_btn = local_model_p.clone();
            register_button_action(btn_download_model, move || {
                let selected_title = get_popup_selected_title(local_model_p_for_btn.to_id());
                let model_info = crate::model_downloader::find_model_info(&selected_title)
                    .cloned()
                    .unwrap_or_else(|| crate::model_downloader::WHISPER_MODELS[0].clone());
                dl_fn_for_btn(model_info);
            });

            // ── Interactive Local Model Dropdown Selection Handler ───────────
            let dl_fn_for_popup = start_model_download.clone();
            let local_model_p_for_popup = local_model_p.clone();
            let btn_p_for_popup = dl_btn_p.clone();
            let pb_p_for_popup = pb_p.clone();
            let status_p_for_popup = model_status_p.clone();
            let last_valid_for_popup = last_valid_model_name.clone();

            register_button_action(popup_local_model, move || {
                let popup = local_model_p_for_popup.to_id();
                let btn = btn_p_for_popup.to_id();
                let pb = pb_p_for_popup.to_id();
                let status = status_p_for_popup.to_id();

                let selected_title = get_popup_selected_title(popup);
                let model_info = match crate::model_downloader::find_model_info(&selected_title) {
                    Some(m) => m.clone(),
                    None => return,
                };

                let is_installed = crate::model_downloader::is_model_installed(model_info.filename);
                let () = msg_send![pb, setHidden: YES];

                if is_installed {
                    *last_valid_for_popup.lock() = model_info.name.to_string();
                    let () = msg_send![btn, setTitle: NSString::alloc(nil).init_str("Installed")];
                    let () = msg_send![btn, setEnabled: NO];
                    set_text(status, "✓ Model ready on disk");
                    let sky = NSColor::colorWithCalibratedRed_green_blue_alpha_(nil, 0.376, 0.647, 0.980, 1.0);
                    let () = msg_send![status, setTextColor: sky];
                } else {
                    // Alert Modal: Ask user to download automatically
                    let alert: id = msg_send![class!(NSAlert), alloc];
                    let alert: id = msg_send![alert, init];
                    let () = msg_send![alert, setMessageText: NSString::alloc(nil).init_str("Model Not Downloaded")];
                    let info_text = format!(
                        "'{}' (~{} MB) is not on disk yet.\n\nWould you like to download and set it up automatically now?",
                        model_info.name, model_info.size_mb
                    );
                    let () = msg_send![alert, setInformativeText: NSString::alloc(nil).init_str(&info_text)];
                    let () = msg_send![alert, addButtonWithTitle: NSString::alloc(nil).init_str("Download & Setup")];
                    let () = msg_send![alert, addButtonWithTitle: NSString::alloc(nil).init_str("Cancel")];
                    let () = msg_send![alert, setAlertStyle: 1]; // NSAlertStyleInformational

                    let resp: i64 = msg_send![alert, runModal];
                    if resp == 1000 {
                        // 1000 = Download & Setup
                        dl_fn_for_popup(model_info);
                    } else {
                        // 1001 = Cancel -> Revert selection back to previous installed model!
                        let prev_title = last_valid_for_popup.lock().clone();
                        let prev_ns = NSString::alloc(nil).init_str(&prev_title);
                        let () = msg_send![popup, selectItemWithTitle: prev_ns];

                        let () = msg_send![btn, setTitle: NSString::alloc(nil).init_str("Installed")];
                        let () = msg_send![btn, setEnabled: NO];
                        let revert_msg = format!("Reverted to '{}'.", prev_title);
                        set_text(status, &revert_msg);
                        let ice = NSColor::colorWithCalibratedRed_green_blue_alpha_(nil, 0.576, 0.773, 0.992, 1.0);
                        let () = msg_send![status, setTextColor: ice];
                    }
                }
            });

            // ── Interactive Processing Mode Dropdown Selection Handler ───────
            let mode_p_for_action = mode_p.clone();
            let lp_p_for_mode = lp_p.clone();
            let model_p_for_mode = model_p.clone();
            register_button_action(popup_mode, move || {
                let mode_popup = mode_p_for_action.to_id();
                let lp_popup = lp_p_for_mode.to_id();
                let model_popup = model_p_for_mode.to_id();

                let selected_mode = get_popup_selected_title(mode_popup);
                let is_ai = selected_mode.contains("AI Polish");

                let () = msg_send![lp_popup, setEnabled: if is_ai { cocoa::base::YES } else { cocoa::base::NO }];
                if is_ai {
                    let selected_lp = get_popup_selected_title(lp_popup);
                    let prov_val = LLM_PROV_OPTIONS
                        .iter()
                        .find(|(t, _)| *t == selected_lp)
                        .map(|(_, val)| *val)
                        .unwrap_or("apple");
                    populate_model_popup(model_popup, prov_val, "");
                } else {
                    let () = msg_send![model_popup, setEnabled: cocoa::base::NO];
                }
            });

            // ── Interactive Speech Engine Dropdown Selection Handler ─────────
            let stt_p_for_action = stt_p.clone();
            let local_model_p_for_stt = local_model_p.clone();
            let dl_btn_p_for_stt = dl_btn_p.clone();
            let model_status_p_for_stt = model_status_p.clone();
            register_button_action(popup_stt, move || {
                let stt_popup = stt_p_for_action.to_id();
                let local_popup = local_model_p_for_stt.to_id();
                let dl_btn = dl_btn_p_for_stt.to_id();
                let status_lbl = model_status_p_for_stt.to_id();

                let selected_stt = get_popup_selected_title(stt_popup);
                let stt_val = STT_OPTIONS
                    .iter()
                    .find(|(t, _)| *t == selected_stt)
                    .map(|(_, val)| *val)
                    .unwrap_or("auto");

                if stt_val == "local" || stt_val == "auto" {
                    let () = msg_send![local_popup, setEnabled: cocoa::base::YES];
                    let selected_lm = get_popup_selected_title(local_popup);
                    if let Some(m_info) = crate::model_downloader::find_model_info(&selected_lm) {
                        let is_inst = crate::model_downloader::is_model_installed(m_info.filename);
                        let () = msg_send![dl_btn, setEnabled: if is_inst { cocoa::base::NO } else { cocoa::base::YES }];
                        let () = msg_send![dl_btn, setTitle: NSString::alloc(cocoa::base::nil).init_str(if is_inst { "Installed" } else { "Download" })];
                        let msg = if is_inst { "✓ Model ready on disk" } else { "⚠️ Model not downloaded on disk" };
                        set_text(status_lbl, msg);
                    }
                } else {
                    let () = msg_send![local_popup, setEnabled: cocoa::base::NO];
                    let () = msg_send![dl_btn, setEnabled: cocoa::base::NO];
                    set_text(status_lbl, "✓ Cloud STT active (No local model required)");
                }
            });

            // ── Interactive LLM Provider Dropdown Selection Handler ──────────
            let lp_p_for_action = lp_p.clone();
            let model_p_for_action = model_p.clone();
            register_button_action(popup_lp, move || {
                let lp_popup = lp_p_for_action.to_id();
                let model_popup = model_p_for_action.to_id();
                let selected_lp_title = get_popup_selected_title(lp_popup);
                let prov_val = LLM_PROV_OPTIONS
                    .iter()
                    .find(|(t, _)| *t == selected_lp_title)
                    .map(|(_, val)| *val)
                    .unwrap_or("apple");

                populate_model_popup(model_popup, prov_val, "");
            });

            // ── Interactive "Capture Key..." Click Handler ───────────────────
            let hk_arc_for_record = current_hk_val_arc.clone();
            register_button_action(btn_record, move || {
                let rec_btn = rec_btn_p.to_id();
                let status = status_p.to_id();
                let popup = popup_hk_p.to_id();
                let hk_val_arc = hk_arc_for_record.clone();

                let mut mon_guard = CURRENT_MONITOR.lock();
                if let Some(m) = mon_guard.take() {
                    let () = msg_send![class!(NSEvent), removeMonitor: m.to_id()];
                }

                let () = msg_send![rec_btn, setTitle: NSString::alloc(nil).init_str("Press any key...")];
                let () = msg_send![status, setStringValue: NSString::alloc(nil).init_str("Listening: press any key on keyboard (Esc to cancel)")];

                let block = block::ConcreteBlock::new(move |event: id| -> id {
                    let keycode: u16 = msg_send![event, keyCode];
                    if keycode == 53 {
                        // Esc: cancel
                        let () = msg_send![rec_btn, setTitle: NSString::alloc(nil).init_str("Capture Key...")];
                        let () = msg_send![status, setStringValue: NSString::alloc(nil).init_str("Key capture cancelled.")];
                    } else {
                        let name = crate::macos_hotkey::cgeventtap::keycode_to_name(keycode);
                        let cfg_str = crate::macos_hotkey::cgeventtap::keycode_to_config_str(keycode);
                        *hk_val_arc.lock() = cfg_str.clone();

                        let item_title = format!("Custom ({})", name);
                        let ns_title = NSString::alloc(nil).init_str(&item_title);

                        let () = msg_send![popup, addItemWithTitle: ns_title];
                        let () = msg_send![popup, selectItemWithTitle: ns_title];

                        let () = msg_send![rec_btn, setTitle: NSString::alloc(nil).init_str("Capture Key...")];
                        let status_str = format!("✓ Captured '{}'. Click Save & Apply.", name);
                        let () = msg_send![status, setStringValue: NSString::alloc(nil).init_str(&status_str)];
                    }

                    let mut mon_guard = CURRENT_MONITOR.lock();
                    if let Some(m) = mon_guard.take() {
                        let () = msg_send![class!(NSEvent), removeMonitor: m.to_id()];
                    }

                    nil
                });

                let block = block.copy();
                let mask: u64 = (1 << 10) | (1 << 12); // NSKeyDownMask | NSFlagsChangedMask
                let monitor: id = msg_send![class!(NSEvent), addLocalMonitorForEventsMatchingMask: mask handler: &*block];
                *mon_guard = Some(SendPtr::from_id(monitor));
            });

            // Cancel Action
            let cancel_flag_on_close = cancel_dl_flag.clone();
            register_button_action(cancel_btn, move || {
                cancel_flag_on_close.store(true, Ordering::SeqCst);
                let mut mon_guard = CURRENT_MONITOR.lock();
                if let Some(m) = mon_guard.take() {
                    let () = msg_send![class!(NSEvent), removeMonitor: m.to_id()];
                }
                let () = msg_send![win_p.to_id(), close];
                *CURRENT_WINDOW.lock() = None;
            });

            // Live Refresh Models Action
            let lp_p_ref = SendPtr::from_id(popup_lp);
            let model_p_ref = SendPtr::from_id(popup_model);
            let nv_p_ref = SendPtr::from_id(input_nv);
            let gq_p_ref = SendPtr::from_id(input_gq);
            let oa_p_ref = SendPtr::from_id(input_oa);
            let status_p_ref = SendPtr::from_id(status_lbl);
            register_button_action(refresh_btn, move || {
                let selected_lp_title = get_popup_selected_title(lp_p_ref.to_id());
                let lp_val = LLM_PROV_OPTIONS
                    .iter()
                    .find(|(t, _)| *t == selected_lp_title)
                    .map(|(_, val)| *val)
                    .unwrap_or("nvidia")
                    .to_string();
                let api_key = match lp_val.as_str() {
                    "nvidia" => get_text(nv_p_ref.to_id()),
                    "groq" => get_text(gq_p_ref.to_id()),
                    "openai" => get_text(oa_p_ref.to_id()),
                    _ => String::new(),
                };
                set_text(status_p_ref.to_id(), &format!("Fetching live {lp_val} models..."));
                std::thread::spawn(move || {
                    let result = tokio::runtime::Builder::new_current_thread()
                        .enable_all()
                        .build()
                        .map_err(|e| e.to_string())
                        .and_then(|rt| rt.block_on(crate::llm::fetch_live_model_ids(&lp_val, &api_key)));
                    run_on_main_thread(move || {
                        match result {
                            Ok(ids) if !ids.is_empty() => {
                                let popup = model_p_ref.to_id();
                                let () = msg_send![popup, removeAllItems];
                                for id_str in &ids {
                                    let ns = NSString::alloc(nil).init_str(id_str);
                                    let () = msg_send![popup, addItemWithTitle: ns];
                                }
                                let () = msg_send![popup, setEnabled: YES];
                                set_text(status_p_ref.to_id(), &format!("✓ Loaded {} live models. Pick one & Save.", ids.len()));
                            }
                            Ok(_) => set_text(status_p_ref.to_id(), "No chat models returned."),
                            Err(e) => set_text(status_p_ref.to_id(), &format!("Refresh failed: {e}")),
                        }
                    });
                });
            });

            // "Use Fastest Model" Action (benchmarks the selected provider's live models & auto-selects fastest)
            let lp_p_fast = SendPtr::from_id(popup_lp);
            let model_p_fast = SendPtr::from_id(popup_model);
            let nv_p_fast = SendPtr::from_id(input_nv);
            let gq_p_fast = SendPtr::from_id(input_gq);
            let oa_p_fast = SendPtr::from_id(input_oa);
            let status_p_fast = SendPtr::from_id(status_lbl);
            register_button_action(fastest_btn, move || {
                let selected_lp_title = get_popup_selected_title(lp_p_fast.to_id());
                let lp_val = LLM_PROV_OPTIONS
                    .iter()
                    .find(|(t, _)| *t == selected_lp_title)
                    .map(|(_, val)| *val)
                    .unwrap_or("none")
                    .to_string();
                let api_key = match lp_val.as_str() {
                    "nvidia" => get_text(nv_p_fast.to_id()),
                    "groq" => get_text(gq_p_fast.to_id()),
                    "openai" => get_text(oa_p_fast.to_id()),
                    _ => String::new(),
                };
                if api_key.trim().is_empty() {
                    set_text(status_p_fast.to_id(), &format!("Add a {lp_val} key first."));
                    return;
                }
                set_text(status_p_fast.to_id(), &format!("Testing live {lp_val} models..."));
                std::thread::spawn(move || {
                    let result = tokio::runtime::Builder::new_current_thread()
                        .enable_all()
                        .build()
                        .map_err(|e| e.to_string())
                        .and_then(|rt| rt.block_on(crate::llm::benchmark_provider_models(&lp_val, &api_key)));
                    run_on_main_thread(move || match result {
                        Ok(ranked) => {
                            let popup = model_p_fast.to_id();
                            let () = msg_send![popup, removeAllItems];
                            for (_, id_str, _) in &ranked {
                                let ns = NSString::alloc(nil).init_str(id_str);
                                let () = msg_send![popup, addItemWithTitle: ns];
                            }
                            let (best_ms, best_id, _) = &ranked[0];
                            let sel_ns = NSString::alloc(nil).init_str(best_id);
                            let () = msg_send![popup, selectItemWithTitle: sel_ns];
                            let () = msg_send![popup, setEnabled: YES];
                            set_text(
                                status_p_fast.to_id(),
                                &format!("✓ Fastest: {best_id} ({best_ms} ms) — click Save."),
                            );
                        }
                        Err(e) => set_text(status_p_fast.to_id(), &format!("Benchmark failed: {e}")),
                    });
                });
            });

            // Live theme switch: immediately saves and re-renders the Settings window without reopening manually
            let theme_p_live = SendPtr::from_id(popup_theme);
            let win_p_theme = SendPtr::from_id(win);
            register_button_action(popup_theme, move || {
                let selected = get_popup_selected_title(theme_p_live.to_id());
                let theme_val = if selected == "Light" { "light" } else { "dark" };
                let mut m = HashMap::new();
                m.insert("THEME".to_string(), theme_val.to_string());
                let _ = save_env_file(&m);
                let w = win_p_theme.to_id();
                let () = msg_send![w, orderOut: nil];
                *CURRENT_WINDOW.lock() = None;
                run_on_main_thread(|| open_settings_window());
            });

            // Save & Apply Action
            let theme_p = SendPtr::from_id(popup_theme);
            let hk_arc_for_save = current_hk_val_arc.clone();
            register_button_action(save_btn, move || {
                let mut mon_guard = CURRENT_MONITOR.lock();
                if let Some(m) = mon_guard.take() {
                    let () = msg_send![class!(NSEvent), removeMonitor: m.to_id()];
                }

                let selected_hk_title = get_popup_selected_title(popup_hk_p.to_id());
                let hotkey_val = if selected_hk_title.starts_with("Custom (") {
                    hk_arc_for_save.lock().clone()
                } else {
                    HOTKEY_OPTIONS
                        .iter()
                        .find(|(t, _)| *t == selected_hk_title)
                        .map(|(_, val)| val.to_string())
                        .unwrap_or_else(|| hk_arc_for_save.lock().clone())
                };

                let selected_mode_title = get_popup_selected_title(mode_p.to_id());
                let selected_stt_title = get_popup_selected_title(stt_p.to_id());
                let selected_local_model_title = get_popup_selected_title(local_model_p.to_id());
                let selected_lp_title = get_popup_selected_title(lp_p.to_id());
                let selected_model_title = get_popup_selected_title(model_p.to_id());

                let ai_postprocessing_val = MODE_OPTIONS
                    .iter()
                    .find(|(t, _)| *t == selected_mode_title)
                    .map(|(_, val)| *val)
                    .unwrap_or(true);

                let stt_val = STT_OPTIONS
                    .iter()
                    .find(|(t, _)| *t == selected_stt_title)
                    .map(|(_, val)| *val)
                    .unwrap_or("auto");

                let whisper_model_val = crate::model_downloader::find_model_info(&selected_local_model_title)
                    .map(|m| crate::model_downloader::get_model_path(m.filename).to_string_lossy().to_string())
                    .unwrap_or_else(|| selected_local_model_title.clone());

                let lp_val = LLM_PROV_OPTIONS
                    .iter()
                    .find(|(t, _)| *t == selected_lp_title)
                    .map(|(_, val)| *val)
                    .unwrap_or_else(|| {
                        if !get_text(gq_p.to_id()).is_empty() {
                            "groq"
                        } else if !get_text(nv_p.to_id()).is_empty() {
                            "nvidia"
                        } else if !get_text(oa_p.to_id()).is_empty() {
                            "openai"
                        } else {
                            "none"
                        }
                    });

                if stt_val == "local" {
                    if let Some(m_info) = crate::model_downloader::find_model_info(&selected_local_model_title) {
                        if !crate::model_downloader::is_model_installed(m_info.filename) {
                            let warn_str = format!("⚠️ Local offline requires '{}'. Click [Download] first or use Auto.", m_info.name);
                            set_text(status_p.to_id(), &warn_str);
                            let coral = NSColor::colorWithCalibratedRed_green_blue_alpha_(nil, 0.98, 0.45, 0.45, 1.0);
                            let () = msg_send![status_p.to_id(), setTextColor: coral];
                            return;
                        }
                    }
                }

                let selected_models = get_models_for_provider(lp_val);
                let model_val = selected_models
                    .iter()
                    .find(|(t, _)| *t == selected_model_title)
                    .map(|(_, val)| *val)
                    .unwrap_or(selected_model_title.as_str());

                let mut updates = HashMap::new();
                let hotkey_saved = hotkey_val.clone();
                updates.insert("HOTKEY".to_string(), hotkey_val);
                updates.insert("AI_POSTPROCESSING".to_string(), ai_postprocessing_val.to_string());
                updates.insert("TRANSCRIPTION_PROVIDER".to_string(), stt_val.to_string());
                updates.insert("WHISPER_MODEL".to_string(), whisper_model_val);
                updates.insert("LLM_PROVIDER".to_string(), lp_val.to_string());
                updates.insert("NVIDIA_LLM_MODEL".to_string(), model_val.to_string());
                let selected_theme = get_popup_selected_title(theme_p.to_id());
                let theme_val = if selected_theme == "Light" {
                    "light"
                } else {
                    "dark"
                };
                updates.insert("THEME".to_string(), theme_val.to_string());
                updates.insert("NVIDIA_API_KEY".to_string(), get_text(nv_p.to_id()));
                updates.insert("GROQ_API_KEY".to_string(), get_text(gq_p.to_id()));
                updates.insert("OPENAI_API_KEY".to_string(), get_text(oa_p.to_id()));

                if let Err(e) = save_env_file(&updates) {
                    set_text(status_p.to_id(), &format!("Error: {}", e));
                } else {
                    #[cfg(target_os = "macos")]
                    crate::macos_hotkey::cgeventtap::update_hotkey_str(&hotkey_saved);
                    set_text(status_p.to_id(), "✓ Saved & hotkey updated!");
                    let () = msg_send![win_p.to_id(), close];
                    *CURRENT_WINDOW.lock() = None;
                }
            });

            let () = msg_send![win, makeKeyAndOrderFront: nil];
            let () = msg_send![NSApp(), activateIgnoringOtherApps: YES];

            *guard = Some(SendPtr::from_id(win));
        });
    }
}

// ── Native macOS Cocoa UI Helpers ───────────────────────────────────────────

#[cfg(target_os = "macos")]
unsafe fn create_gradient_brand_logo(x: f64, y: f64, w: f64, h: f64) -> id {
    let view: id = msg_send![class!(NSView), alloc];
    let frame = NSRect::new(NSPoint::new(x, y), NSSize::new(w, h));
    let view: id = msg_send![view, initWithFrame: frame];
    let () = msg_send![view, setWantsLayer: YES];
    let layer: id = msg_send![view, layer];

    // User-specified exact gradient: #8B5CF6 -> #6366F1 -> #60A5FA
    let grad_layer: id = msg_send![class!(CAGradientLayer), alloc];
    let grad_layer: id = msg_send![grad_layer, init];
    let grad_frame = NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(w, h));
    let () = msg_send![grad_layer, setFrame: grad_frame];

    let c1 = NSColor::colorWithCalibratedRed_green_blue_alpha_(nil, 0.545, 0.361, 0.965, 1.0); // #8B5CF6 (Violet)
    let c2 = NSColor::colorWithCalibratedRed_green_blue_alpha_(nil, 0.388, 0.400, 0.945, 1.0); // #6366F1 (Indigo)
    let c3 = NSColor::colorWithCalibratedRed_green_blue_alpha_(nil, 0.376, 0.647, 0.980, 1.0); // #60A5FA (Sky Blue)

    let cg_c1: id = msg_send![c1, CGColor];
    let cg_c2: id = msg_send![c2, CGColor];
    let cg_c3: id = msg_send![c3, CGColor];

    let array_cls = class!(NSArray);
    let objects = [cg_c1, cg_c2, cg_c3];
    let colors: id = msg_send![array_cls, arrayWithObjects: objects.as_ptr() count: 3usize];
    let () = msg_send![grad_layer, setColors: colors];

    // Horizontal linear gradient
    let () = msg_send![grad_layer, setStartPoint: NSPoint::new(0.0, 0.5)];
    let () = msg_send![grad_layer, setEndPoint: NSPoint::new(1.0, 0.5)];

    // Text mask layer
    let text_layer: id = msg_send![class!(CATextLayer), alloc];
    let text_layer: id = msg_send![text_layer, init];
    let () = msg_send![text_layer, setFrame: grad_frame];
    let ns_str = NSString::alloc(nil).init_str("KERYX");
    let () = msg_send![text_layer, setString: ns_str];

    let font_cls = class!(NSFont);
    let font: id = msg_send![font_cls, boldSystemFontOfSize: 22.0];
    let () = msg_send![text_layer, setFont: font];
    let () = msg_send![text_layer, setFontSize: 22.0];

    let screen = NSScreen::mainScreen(nil);
    let scale: f64 = if !screen.is_null() { msg_send![screen, backingScaleFactor] } else { 2.0 };
    let () = msg_send![text_layer, setContentsScale: scale];
    let () = msg_send![grad_layer, setContentsScale: scale];

    let () = msg_send![grad_layer, setMask: text_layer];
    let () = msg_send![layer, addSublayer: grad_layer];

    view
}

#[cfg(target_os = "macos")]
fn is_website_theme() -> bool {
    let mut is_light = false;
    if let Some(home) = dirs::home_dir() {
        let p = home.join(".config/keryx/.env");
        if let Ok(content) = std::fs::read_to_string(p) {
            for line in content.lines() {
                if let Some(val) = line.trim().strip_prefix("THEME=") {
                    let v = val.trim().to_lowercase();
                    is_light = v == "light" || v == "website";
                }
            }
        }
    }
    is_light
}

#[cfg(target_os = "macos")]
unsafe fn create_card_view(x: f64, y: f64, w: f64, h: f64) -> id {
    let view: id = msg_send![class!(NSView), alloc];
    let frame = NSRect::new(NSPoint::new(x, y), NSSize::new(w, h));
    let view: id = msg_send![view, initWithFrame: frame];
    let () = msg_send![view, setWantsLayer: YES];

    let layer: id = msg_send![view, layer];
    let (card_bg, border_color) = if is_website_theme() {
        // Website Paper #FFFDF9 + subtle ink border #1A1A1A
        (
            NSColor::colorWithCalibratedRed_green_blue_alpha_(nil, 1.000, 0.992, 0.976, 1.0),
            NSColor::colorWithCalibratedRed_green_blue_alpha_(nil, 0.102, 0.102, 0.102, 0.16),
        )
    } else {
        // Deep Slate Card #131823 + Slate Blue Border #1E293B
        (
            NSColor::colorWithCalibratedRed_green_blue_alpha_(nil, 0.075, 0.094, 0.137, 1.0),
            NSColor::colorWithCalibratedRed_green_blue_alpha_(nil, 0.118, 0.161, 0.231, 0.85),
        )
    };
    let cg_color: id = msg_send![card_bg, CGColor];
    let () = msg_send![layer, setBackgroundColor: cg_color];
    let () = msg_send![layer, setCornerRadius: 10.0];

    let cg_border: id = msg_send![border_color, CGColor];
    let () = msg_send![layer, setBorderColor: cg_border];
    let () = msg_send![layer, setBorderWidth: 1.0];

    view
}

#[cfg(target_os = "macos")]
unsafe fn create_section_header(text: &str, x: f64, y: f64) -> id {
    let lbl = create_label(text, 10.5, true, x, y, 280.0, 16.0);
    let accent = if is_website_theme() {
        // Website Forest accent (#034F46) for Light mode section headers
        NSColor::colorWithCalibratedRed_green_blue_alpha_(nil, 0.012, 0.310, 0.275, 1.0)
    } else {
        // Original Royal Blue (#3B82F6) for Dark mode section headers
        NSColor::colorWithCalibratedRed_green_blue_alpha_(nil, 0.231, 0.510, 0.965, 1.0)
    };
    let () = msg_send![lbl, setTextColor: accent];
    lbl
}

#[cfg(target_os = "macos")]
unsafe fn create_field_label(text: &str, x: f64, y: f64, w: f64) -> id {
    let lbl = create_label(text, 12.0, false, x, y, w, 20.0);
    let text_color = if is_website_theme() {
        // Website Ink #1A1A1A
        NSColor::colorWithCalibratedRed_green_blue_alpha_(nil, 0.102, 0.102, 0.102, 1.0)
    } else {
        // Cool Soft White #F1F5F9
        NSColor::colorWithCalibratedRed_green_blue_alpha_(nil, 0.940, 0.960, 0.980, 1.0)
    };
    let () = msg_send![lbl, setTextColor: text_color];
    lbl
}

#[cfg(target_os = "macos")]
unsafe fn create_label(
    text: &str,
    size: f64,
    bold: bool,
    x: f64,
    y: f64,
    w: f64,
    h: f64,
) -> id {
    let lbl: id = msg_send![class!(NSTextField), alloc];
    let frame = NSRect::new(NSPoint::new(x, y), NSSize::new(w, h));
    let lbl: id = msg_send![lbl, initWithFrame: frame];
    let ns_str = NSString::alloc(nil).init_str(text);
    let () = msg_send![lbl, setStringValue: ns_str];
    let () = msg_send![lbl, setBezeled: NO];
    let () = msg_send![lbl, setDrawsBackground: NO];
    let () = msg_send![lbl, setEditable: NO];
    let () = msg_send![lbl, setSelectable: NO];

    let font_cls = class!(NSFont);
    let font: id = if bold {
        msg_send![font_cls, boldSystemFontOfSize: size]
    } else {
        msg_send![font_cls, systemFontOfSize: size]
    };
    let () = msg_send![lbl, setFont: font];

    let white = NSColor::colorWithCalibratedRed_green_blue_alpha_(nil, 0.95, 0.95, 0.98, 1.0);
    let () = msg_send![lbl, setTextColor: white];
    lbl
}

#[cfg(target_os = "macos")]
unsafe fn create_popup_button(
    items: &[&str],
    selected: &str,
    x: f64,
    y: f64,
    w: f64,
    h: f64,
) -> id {
    let popup: id = msg_send![class!(NSPopUpButton), alloc];
    let frame = NSRect::new(NSPoint::new(x, y), NSSize::new(w, h));
    let popup: id = msg_send![popup, initWithFrame: frame pullsDown: NO];
    let () = msg_send![popup, setBezelStyle: 1]; // NSRoundedBezelStyle

    let () = msg_send![popup, removeAllItems];
    for &item in items {
        let ns_str = NSString::alloc(nil).init_str(item);
        let () = msg_send![popup, addItemWithTitle: ns_str];
    }

    let sel_str = NSString::alloc(nil).init_str(selected);
    let () = msg_send![popup, selectItemWithTitle: sel_str];

    let font_cls = class!(NSFont);
    let font: id = msg_send![font_cls, systemFontOfSize: 12.0];
    let () = msg_send![popup, setFont: font];

    popup
}

#[cfg(target_os = "macos")]
unsafe fn get_popup_selected_title(popup: id) -> String {
    let val: id = msg_send![popup, titleOfSelectedItem];
    if val.is_null() {
        return String::new();
    }
    let utf8: *const std::os::raw::c_char = msg_send![val, UTF8String];
    if utf8.is_null() {
        return String::new();
    }
    std::ffi::CStr::from_ptr(utf8)
        .to_string_lossy()
        .trim()
        .to_string()
}

#[cfg(target_os = "macos")]
unsafe fn create_text_field(initial: &str, placeholder: &str, x: f64, y: f64, w: f64, h: f64) -> id {
    let tf: id = msg_send![class!(NSTextField), alloc];
    let frame = NSRect::new(NSPoint::new(x, y), NSSize::new(w, h));
    let tf: id = msg_send![tf, initWithFrame: frame];
    let ns_str = NSString::alloc(nil).init_str(initial);
    let () = msg_send![tf, setStringValue: ns_str];
    let () = msg_send![tf, setEditable: YES];
    let () = msg_send![tf, setSelectable: YES];
    let () = msg_send![tf, setBezeled: YES];
    let () = msg_send![tf, setBezelStyle: 1]; // NSTextFieldRoundedBezel

    let ph_str = NSString::alloc(nil).init_str(placeholder);
    let () = msg_send![tf, setPlaceholderString: ph_str];

    // Keep long API keys cleanly scrollable on a single line instead of clipping
    let cell: id = msg_send![tf, cell];
    let () = msg_send![cell, setUsesSingleLineMode: YES];
    let () = msg_send![cell, setScrollable: YES];
    let () = msg_send![cell, setWraps: NO];

    let font_cls = class!(NSFont);
    let font: id = msg_send![font_cls, systemFontOfSize: 11.5];
    let () = msg_send![tf, setFont: font];
    tf
}

#[cfg(target_os = "macos")]
unsafe fn get_text(tf: id) -> String {
    let val: id = msg_send![tf, stringValue];
    if val.is_null() {
        return String::new();
    }
    let utf8: *const std::os::raw::c_char = msg_send![val, UTF8String];
    if utf8.is_null() {
        return String::new();
    }
    std::ffi::CStr::from_ptr(utf8)
        .to_string_lossy()
        .trim()
        .to_string()
}

#[cfg(target_os = "macos")]
unsafe fn set_text(tf: id, text: &str) {
    let ns_str = NSString::alloc(nil).init_str(text);
    let () = msg_send![tf, setStringValue: ns_str];
}

#[cfg(target_os = "macos")]
fn register_button_action<F: FnMut() + Send + 'static>(btn: id, callback: F) {
    use objc::declare::ClassDecl;
    use objc::runtime::{Object, Sel};
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::Once;

    static INIT: Once = Once::new();
    static CALLBACKS: Mutex<Option<CallbackMap>> = Mutex::new(None);
    static NEXT_ID: AtomicUsize = AtomicUsize::new(1);

    INIT.call_once(|| {
        let mut map_guard = CALLBACKS.lock();
        *map_guard = Some(HashMap::new());

        let superclass = class!(NSObject);
        let mut decl = ClassDecl::new("KeryxButtonActionTarget", superclass).unwrap();

        extern "C" fn perform_action(this: &Object, _cmd: Sel, _sender: id) {
            unsafe {
                let id_val: usize = *this.get_ivar("action_id");
                if id_val != 0 {
                    let mut map_guard = CALLBACKS.lock();
                    if let Some(map) = map_guard.as_mut() {
                        if let Some(closure) = map.get_mut(&id_val) {
                            closure();
                        }
                    }
                }
            }
        }

        decl.add_ivar::<usize>("action_id");
        unsafe {
            decl.add_method(
                sel!(trigger:),
                perform_action as extern "C" fn(&Object, Sel, id),
            );
        }
        decl.register();
    });

    let action_id = NEXT_ID.fetch_add(1, Ordering::SeqCst);
    {
        let mut map_guard = CALLBACKS.lock();
        if let Some(map) = map_guard.as_mut() {
            map.insert(action_id, Box::new(callback));
        }
    }

    unsafe {
        let cls = class!(KeryxButtonActionTarget);
        let target: id = msg_send![cls, alloc];
        let target: id = msg_send![target, init];
        (*target).set_ivar("action_id", action_id);

        let () = msg_send![btn, setTarget: target];
        let () = msg_send![btn, setAction: sel!(trigger:)];
    }
}

#[cfg(target_os = "macos")]
#[derive(Copy, Clone)]
struct ObjPtr(usize);
#[cfg(target_os = "macos")]
unsafe impl Send for ObjPtr {}
#[cfg(target_os = "macos")]
unsafe impl Sync for ObjPtr {}

/// Shared 2-column table editor window for Personal Dictionary and Voice Snippets.
#[cfg(target_os = "macos")]
fn open_table_editor_window(
    title: &str,
    col1_label: &str,
    col1_placeholder: &str,
    col2_label: &str,
    col2_placeholder: &str,
    initial_rows: Vec<(String, String)>,
    on_save: impl Fn(&[(String, String)]) -> Result<String, String> + Send + Sync + 'static,
) {
    use std::sync::Arc;

    let title = title.to_string();
    let col1_label = col1_label.to_string();
    let col1_placeholder = col1_placeholder.to_string();
    let col2_label = col2_label.to_string();
    let col2_placeholder = col2_placeholder.to_string();
    let on_save = Arc::new(on_save);

    run_on_main_thread(move || unsafe {
        let win_w = 500.0f64;
        let win_h = 400.0f64;
        let rect = NSRect::new(NSPoint::new(300.0, 260.0), NSSize::new(win_w, win_h));
        let style = NSWindowStyleMask::NSTitledWindowMask
            | NSWindowStyleMask::NSClosableWindowMask
            | NSWindowStyleMask::NSMiniaturizableWindowMask;
        let window: id = msg_send![class!(NSWindow), alloc];
        let window = window.initWithContentRect_styleMask_backing_defer_(
            rect,
            style,
            NSBackingStoreBuffered,
            NO,
        );
        let () = msg_send![window, setTitle: NSString::alloc(nil).init_str(&title)];
        let () = msg_send![window, setReleasedWhenClosed: NO];
        let () = msg_send![window, center];

        let is_light = is_website_theme();
        let app_cls = class!(NSAppearance);
        let appearance_name = if is_light {
            "NSAppearanceNameAqua"
        } else {
            "NSAppearanceNameDarkAqua"
        };
        let appearance: id = msg_send![app_cls, appearanceNamed: NSString::alloc(nil).init_str(appearance_name)];
        let () = msg_send![window, setAppearance: appearance];

        let bg = if is_light {
            NSColor::colorWithCalibratedRed_green_blue_alpha_(nil, 1.000, 1.000, 0.922, 1.0) // #FFFFEB ivory
        } else {
            NSColor::colorWithCalibratedRed_green_blue_alpha_(nil, 0.051, 0.067, 0.090, 1.0) // #0D1117 midnight
        };
        let () = msg_send![window, setBackgroundColor: bg];
        let content: id = window.contentView();

        let muted = if is_light {
            NSColor::colorWithCalibratedRed_green_blue_alpha_(nil, 0.443, 0.443, 0.431, 1.0) // #71716E graphite
        } else {
            NSColor::colorWithCalibratedRed_green_blue_alpha_(nil, 0.62, 0.65, 0.72, 1.0)
        };
        let sky = if is_light {
            NSColor::colorWithCalibratedRed_green_blue_alpha_(nil, 0.012, 0.310, 0.275, 1.0) // #034F46 forest
        } else {
            NSColor::colorWithCalibratedRed_green_blue_alpha_(nil, 0.45, 0.72, 1.0, 1.0)
        };

        // Column dimensions
        let pad = 18.0f64;
        let gap = 10.0f64;
        let btn_w = 68.0f64;
        let col1_w = 180.0f64;
        let col2_x = pad + col1_w + gap;
        let col2_w = win_w - pad - btn_w - gap - col2_x;
        let btn_x = win_w - pad - btn_w;

        // Top column headers
        let h1 = create_label(&col1_label, 10.5, true, pad, win_h - 30.0, col1_w, 16.0);
        let () = msg_send![h1, setTextColor: muted];
        let () = msg_send![content, addSubview: h1];

        let h2 = create_label(&col2_label, 10.5, true, col2_x, win_h - 30.0, col2_w, 16.0);
        let () = msg_send![h2, setTextColor: muted];
        let () = msg_send![content, addSubview: h2];

        // Add-row input card at top
        let add_card = create_card_view(pad - 6.0, win_h - 74.0, win_w - (pad - 6.0) * 2.0, 42.0);
        let () = msg_send![content, addSubview: add_card];

        let add_col1 = create_text_field("", &col1_placeholder, 6.0, 8.0, col1_w, 26.0);
        let () = msg_send![add_card, addSubview: add_col1];

        let add_col2 = create_text_field("", &col2_placeholder, col1_w + gap + 6.0, 8.0, col2_w, 26.0);
        let () = msg_send![add_card, addSubview: add_col2];

        let add_btn: id = msg_send![class!(NSButton), alloc];
        let add_btn: id = msg_send![
            add_btn,
            initWithFrame: NSRect::new(NSPoint::new(btn_x - pad + 6.0, 6.0), NSSize::new(btn_w, 30.0))
        ];
        let () = msg_send![add_btn, setTitle: NSString::alloc(nil).init_str("+ Add")];
        let () = msg_send![add_btn, setBezelStyle: 1isize];
        let () = msg_send![add_card, addSubview: add_btn];

        // Scrollable table area
        let table_card = create_card_view(pad - 6.0, 56.0, win_w - (pad - 6.0) * 2.0, win_h - 142.0);
        let () = msg_send![content, addSubview: table_card];

        let scroll_w = win_w - (pad - 6.0) * 2.0 - 12.0;
        let scroll_h = win_h - 154.0;
        let scroll: id = msg_send![class!(NSScrollView), alloc];
        let scroll: id = msg_send![scroll, initWithFrame: NSRect::new(NSPoint::new(6.0, 6.0), NSSize::new(scroll_w, scroll_h))];
        let () = msg_send![scroll, setHasVerticalScroller: YES];
        let () = msg_send![scroll, setDrawsBackground: NO];
        let () = msg_send![scroll, setBorderType: 0isize];

        let doc_view: id = msg_send![class!(NSView), alloc];
        let doc_view: id = msg_send![doc_view, initWithFrame: NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(scroll_w, scroll_h))];
        let () = msg_send![scroll, setDocumentView: doc_view];
        let () = msg_send![table_card, addSubview: scroll];

        // Footer status + Save button
        let status_lbl = create_label("", 11.5, false, pad, 18.0, win_w - 150.0, 20.0);
        let () = msg_send![status_lbl, setTextColor: sky];
        let () = msg_send![content, addSubview: status_lbl];

        let save_btn: id = msg_send![class!(NSButton), alloc];
        let save_btn: id = msg_send![
            save_btn,
            initWithFrame: NSRect::new(NSPoint::new(win_w - pad - 96.0, 14.0), NSSize::new(96.0, 30.0))
        ];
        let () = msg_send![save_btn, setTitle: NSString::alloc(nil).init_str("Save")];
        let () = msg_send![save_btn, setBezelStyle: 1isize];
        let () = msg_send![content, addSubview: save_btn];

        // Shared live table state
        let rows_data: Arc<Mutex<Vec<(String, String)>>> = Arc::new(Mutex::new(initial_rows));
        let row_fields: Arc<Mutex<Vec<(ObjPtr, ObjPtr)>>> = Arc::new(Mutex::new(Vec::new()));
        let doc_ptr = ObjPtr(doc_view as usize);
        let status_ptr = ObjPtr(status_lbl as usize);
        let add1_ptr = ObjPtr(add_col1 as usize);
        let add2_ptr = ObjPtr(add_col2 as usize);

        let muted_ptr = ObjPtr(muted as usize);
        let rebuild_fn: Arc<dyn Fn() + Send + Sync> = {
            let rows_data = rows_data.clone();
            let row_fields = row_fields.clone();
            let on_save = on_save.clone();
            let holder: Arc<Mutex<Option<Arc<dyn Fn() + Send + Sync>>>> = Arc::new(Mutex::new(None));
            let holder_clone = holder.clone();
            let f: Arc<dyn Fn() + Send + Sync> = Arc::new(move || {
                let doc = doc_ptr.0 as id;
                // Remove old subviews (reverse order works whether `subviews` is a snapshot or live array)
                let subviews: id = msg_send![doc, subviews];
                let count: usize = msg_send![subviews, count];
                for idx in (0..count).rev() {
                    let child: id = msg_send![subviews, objectAtIndex: idx];
                    let () = msg_send![child, removeFromSuperview];
                }
                let data = rows_data.lock().clone();
                let row_h = 34.0f64;
                let total_h = ((data.len() as f64) * row_h + 12.0).max(scroll_h);
                let () = msg_send![doc, setFrame: NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(scroll_w, total_h))];

                let mut fields = Vec::with_capacity(data.len());
                if data.is_empty() {
                    let empty = create_label("No entries yet — add one above.", 12.0, false, 12.0, total_h - 42.0, scroll_w - 24.0, 22.0);
                    let () = msg_send![empty, setTextColor: muted_ptr.0 as id];
                    let () = msg_send![doc, addSubview: empty];
                }
                for (i, (c1, c2)) in data.iter().enumerate() {
                    let y = total_h - ((i + 1) as f64) * row_h - 4.0;
                    let f1 = create_text_field(c1, "", 0.0, y + 4.0, col1_w, 25.0);
                    let () = msg_send![doc, addSubview: f1];

                    let f2 = create_text_field(c2, "", col1_w + gap, y + 4.0, col2_w, 25.0);
                    let () = msg_send![doc, addSubview: f2];

                    let del_btn: id = msg_send![class!(NSButton), alloc];
                    let del_btn: id = msg_send![
                        del_btn,
                        initWithFrame: NSRect::new(NSPoint::new(col1_w + gap + col2_w + gap, y + 3.0), NSSize::new(36.0, 27.0))
                    ];
                    let () = msg_send![del_btn, setTitle: NSString::alloc(nil).init_str("×")];
                    let () = msg_send![del_btn, setBezelStyle: 1isize];
                    let () = msg_send![doc, addSubview: del_btn];

                    let rows_d = rows_data.clone();
                    let on_s = on_save.clone();
                    let holder_d = holder_clone.clone();
                    let row_idx = i;
                    register_button_action(del_btn, move || {
                        let snapshot = {
                            let mut guard = rows_d.lock();
                            if row_idx < guard.len() {
                                guard.remove(row_idx);
                            }
                            guard.clone()
                        };
                        let msg = match on_s(&snapshot) {
                            Ok(ok) => ok,
                            Err(e) => format!("Error: {e}"),
                        };
                        set_text(status_ptr.0 as id, &msg);
                        if let Some(rf) = holder_d.lock().clone() {
                            run_on_main_thread(move || rf());
                        }
                    });

                    fields.push((ObjPtr(f1 as usize), ObjPtr(f2 as usize)));
                }
                *row_fields.lock() = fields;
            });
            *holder.lock() = Some(f.clone());
            f
        };

        // Initial render
        rebuild_fn();

        // + Add button
        {
            let rows_a = rows_data.clone();
            let fields_a = row_fields.clone();
            let on_s = on_save.clone();
            let rebuild_a = rebuild_fn.clone();
            register_button_action(add_btn, move || {
                let c1 = get_text(add1_ptr.0 as id);
                let c2 = get_text(add2_ptr.0 as id);
                if c1.is_empty() {
                    set_text(status_ptr.0 as id, "Enter a value in the first column.");
                    return;
                }
                // Sync inline edits first
                let mut current: Vec<(String, String)> = fields_a
                    .lock()
                    .iter()
                    .map(|(p1, p2)| (get_text(p1.0 as id), get_text(p2.0 as id)))
                    .filter(|(a, _)| !a.is_empty())
                    .collect();
                current.push((c1, c2));
                match on_s(&current) {
                    Ok(ok) => {
                        *rows_a.lock() = current;
                        set_text(add1_ptr.0 as id, "");
                        set_text(add2_ptr.0 as id, "");
                        set_text(status_ptr.0 as id, &ok);
                        let rb = rebuild_a.clone();
                        run_on_main_thread(move || rb());
                    }
                    Err(e) => set_text(status_ptr.0 as id, &format!("Error: {e}")),
                }
            });
        }

        // Save button (commits inline edits to existing rows)
        {
            let rows_sv = rows_data.clone();
            let fields_sv = row_fields.clone();
            let on_s = on_save.clone();
            let rebuild_sv = rebuild_fn.clone();
            register_button_action(save_btn, move || {
                let updated: Vec<(String, String)> = fields_sv
                    .lock()
                    .iter()
                    .map(|(p1, p2)| (get_text(p1.0 as id), get_text(p2.0 as id)))
                    .filter(|(a, _)| !a.is_empty())
                    .collect();
                match on_s(&updated) {
                    Ok(ok) => {
                        let count_changed = rows_sv.lock().len() != updated.len();
                        *rows_sv.lock() = updated;
                        set_text(status_ptr.0 as id, &ok);
                        if count_changed {
                            let rb = rebuild_sv.clone();
                            run_on_main_thread(move || rb());
                        }
                    }
                    Err(e) => set_text(status_ptr.0 as id, &format!("Error: {e}")),
                }
            });
        }

        let () = msg_send![window, makeKeyAndOrderFront: nil];
        let app = NSApp();
        let () = msg_send![app, activateIgnoringOtherApps: YES];
    });
}

/// Opens a native 2-column table editor for ~/.config/keryx/dictionary.json
#[cfg(target_os = "macos")]
pub fn open_dictionary_window() {
    let dict = crate::dictionary::Dictionary::load_default();
    let mut rows: Vec<(String, String)> = dict
        .words
        .into_iter()
        .map(|w| (w, String::new()))
        .collect();
    for c in dict.corrections {
        rows.push((c.from, c.to));
    }
    open_table_editor_window(
        "Keryx Personal Dictionary",
        "WORD / MISHEARD",
        "e.g. Kubernetes or kerix",
        "CORRECTION (OPTIONAL)",
        "e.g. Keryx",
        rows,
        |entries| {
            let mut next = crate::dictionary::Dictionary::default();
            for (c1, c2) in entries {
                let a = c1.trim();
                let b = c2.trim();
                if a.is_empty() {
                    continue;
                }
                if b.is_empty() {
                    next.add_word(a);
                } else {
                    next.add_correction(a, b);
                }
            }
            next.save_default()?;
            Ok(format!(
                "✓ Saved {} words, {} corrections",
                next.words.len(),
                next.corrections.len()
            ))
        },
    );
}

/// Opens a native 2-column table editor for ~/.config/keryx/snippets.json
#[cfg(target_os = "macos")]
pub fn open_snippets_window() {
    let snippets = crate::snippets::Snippets::load_default();
    let rows: Vec<(String, String)> = snippets
        .snippets
        .into_iter()
        .map(|s| (s.trigger, s.expansion.replace('\n', "\\n")))
        .collect();
    open_table_editor_window(
        "Keryx Voice Snippets",
        "SPOKEN CUE",
        "e.g. my email",
        "TEXT TO PASTE",
        "e.g. you@example.com",
        rows,
        |entries| {
            let mut next = crate::snippets::Snippets::default();
            for (cue, text) in entries {
                let c = cue.trim();
                let t = text.trim().replace("\\n", "\n");
                if c.is_empty() {
                    continue;
                }
                next.add(c, &t)?;
            }
            next.save_default()?;
            Ok(format!("✓ Saved {} snippets", next.snippets.len()))
        },
    );
}
