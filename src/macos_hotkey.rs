/// Production-grade macOS global hotkey listener using Cocoa NSEvent monitors.
#[cfg(target_os = "macos")]
#[allow(dead_code)]
pub mod cgeventtap {
    use cocoa::base::id;
    use objc::{class, msg_send, sel, sel_impl};
    use std::ffi::c_void;

    type CGKeyCode = u16;

    // macOS Virtual Key Codes
    pub const KVK_RIGHT_OPTION:  CGKeyCode = 61;
    pub const KVK_OPTION:        CGKeyCode = 58;
    pub const KVK_RIGHT_SHIFT:   CGKeyCode = 60;
    pub const KVK_SHIFT:         CGKeyCode = 56;
    pub const KVK_RIGHT_CONTROL: CGKeyCode = 62;
    pub const KVK_CONTROL:       CGKeyCode = 59;
    pub const KVK_FUNCTION:      CGKeyCode = 63;
    pub const KVK_CAPS_LOCK:     CGKeyCode = 57;
    pub const KVK_ESCAPE:        CGKeyCode = 53;

    type CFRunLoopRef = *mut c_void;

    #[link(name = "CoreFoundation", kind = "framework")]
    extern "C" {
        fn CFRunLoopGetMain() -> CFRunLoopRef;
        fn CFRunLoopWakeUp(rl: CFRunLoopRef);
    }

    #[link(name = "ApplicationServices", kind = "framework")]
    extern "C" {
        fn AXIsProcessTrusted() -> bool;
    }

    #[link(name = "System")]
    extern "C" {
        fn dispatch_async_f(
            queue: *mut c_void,
            context: *mut c_void,
            work: extern "C" fn(*mut c_void),
        );
        static _dispatch_main_q: c_void;
    }

    fn run_on_main_thread<F: FnOnce() + Send + 'static>(f: F) {
        extern "C" fn trampoline<F: FnOnce()>(context: *mut c_void) {
            unsafe {
                let b = Box::from_raw(context as *mut F);
                b();
            }
        }
        let boxed = Box::new(f);
        let raw = Box::into_raw(boxed) as *mut c_void;
        unsafe {
            let main_q = &_dispatch_main_q as *const _ as *mut c_void;
            dispatch_async_f(main_q, raw, trampoline::<F>);
            let rl = CFRunLoopGetMain();
            if !rl.is_null() {
                CFRunLoopWakeUp(rl);
            }
        }
    }

    pub fn keycode_to_name(keycode: u16) -> &'static str {
        match keycode {
            61 => "Right Option",
            58 => "Left Option",
            60 => "Right Shift",
            56 => "Left Shift",
            62 => "Right Control",
            59 => "Left Control",
            55 => "Left Command",
            54 => "Right Command",
            57 => "Caps Lock",
            63 => "Fn / Globe",
            49 => "Space",
            48 => "Tab",
            36 => "Return",
            53 => "Escape",
            51 => "Delete",
            50 => "` (Backtick)",
            122 => "F1",
            120 => "F2",
            99 => "F3",
            118 => "F4",
            96 => "F5",
            97 => "F6",
            98 => "F7",
            100 => "F8",
            101 => "F9",
            109 => "F10",
            103 => "F11",
            111 => "F12",
            0 => "A",
            1 => "S",
            2 => "D",
            3 => "F",
            4 => "H",
            5 => "G",
            6 => "Z",
            7 => "X",
            8 => "C",
            9 => "V",
            11 => "B",
            12 => "Q",
            13 => "W",
            14 => "E",
            15 => "R",
            16 => "Y",
            17 => "T",
            31 => "O",
            32 => "U",
            34 => "I",
            35 => "P",
            37 => "L",
            38 => "J",
            40 => "K",
            45 => "N",
            46 => "M",
            18 => "1",
            19 => "2",
            20 => "3",
            21 => "4",
            23 => "5",
            22 => "6",
            26 => "7",
            28 => "8",
            25 => "9",
            29 => "0",
            _ => "Custom Key",
        }
    }

    pub fn keycode_to_config_str(keycode: u16) -> String {
        match keycode {
            61 => "right_alt".to_string(),
            58 => "option".to_string(),
            60 => "right_shift".to_string(),
            56 => "shift".to_string(),
            62 => "right_control".to_string(),
            59 => "control".to_string(),
            55 => "command".to_string(),
            57 => "caps_lock".to_string(),
            63 => "fn".to_string(),
            49 => "space".to_string(),
            48 => "tab".to_string(),
            100 => "f8".to_string(),
            122 => "f1".to_string(),
            120 => "f2".to_string(),
            99 => "f3".to_string(),
            118 => "f4".to_string(),
            96 => "f5".to_string(),
            97 => "f6".to_string(),
            98 => "f7".to_string(),
            101 => "f9".to_string(),
            109 => "f10".to_string(),
            103 => "f11".to_string(),
            111 => "f12".to_string(),
            other => format!("keycode:{}", other),
        }
    }

    pub fn hotkey_str_to_keycodes(hotkey: &str) -> Vec<CGKeyCode> {
        let lower = hotkey.trim().to_lowercase();
        if lower.starts_with("keycode:") {
            if let Ok(kc) = lower[8..].trim().parse::<u16>() {
                return vec![kc];
            }
        }
        if let Ok(kc) = lower.parse::<u16>() {
            return vec![kc];
        }
        match lower.as_str() {
            "right_alt" | "right_option"                      => vec![KVK_RIGHT_OPTION, KVK_OPTION],
            "alt" | "option" | "left_alt" | "left_option"     => vec![KVK_OPTION, KVK_RIGHT_OPTION],
            "right_shift" | "shift_right"                     => vec![KVK_RIGHT_SHIFT, KVK_SHIFT],
            "left_shift"  | "shift_left" | "shift"            => vec![KVK_SHIFT, KVK_RIGHT_SHIFT],
            "right_ctrl"  | "right_control"                   => vec![KVK_RIGHT_CONTROL, KVK_CONTROL],
            "left_ctrl"   | "left_control" | "ctrl" | "control"=> vec![KVK_CONTROL, KVK_RIGHT_CONTROL],
            "cmd" | "command" | "left_cmd" | "right_cmd"      => vec![55, 54],
            "fn" | "function" | "globe"                        => vec![KVK_FUNCTION],
            "caps_lock" | "capslock"                           => vec![KVK_CAPS_LOCK],
            "space"                                            => vec![49],
            "tab"                                              => vec![48],
            "backtick" | "grave"                               => vec![50],
            "f1" => vec![122], "f2" => vec![120], "f3" => vec![99], "f4" => vec![118],
            "f5" => vec![96], "f6" => vec![97], "f7" => vec![98], "f8" => vec![100],
            "f9" => vec![101], "f10" => vec![109], "f11" => vec![103], "f12" => vec![111],
            "a" => vec![0], "s" => vec![1], "d" => vec![2], "f" => vec![3],
            "z" => vec![6], "x" => vec![7], "c" => vec![8], "v" => vec![9],
            "q" => vec![12], "w" => vec![13], "e" => vec![14], "r" => vec![15],
            "any" | "all" | "modifier"                         => vec![KVK_RIGHT_OPTION, KVK_OPTION, KVK_RIGHT_SHIFT, KVK_SHIFT, KVK_CAPS_LOCK, KVK_FUNCTION, KVK_RIGHT_CONTROL, KVK_CONTROL],
            _                                                  => vec![KVK_RIGHT_OPTION, KVK_OPTION],
        }
    }

    static TAP_STATE: std::sync::OnceLock<TapState> = std::sync::OnceLock::new();

    pub struct TapState {
        pub keycodes:     std::sync::Arc<parking_lot::RwLock<Vec<CGKeyCode>>>,
        pub tx_key:       std::sync::Arc<dyn Fn(crate::AppEvent) + Send + Sync>,
        pub key_held:     std::sync::Arc<parking_lot::Mutex<bool>>,
        pub last_release: std::sync::Arc<parking_lot::Mutex<Option<std::time::Instant>>>,
        pub double_tap_ms: u64,
    }

    /// Dynamically update the active hotkey keycodes without restarting
    pub fn update_hotkey_keycodes(new_keys: Vec<CGKeyCode>) {
        if let Some(s) = TAP_STATE.get() {
            let mut guard = s.keycodes.write();
            *guard = new_keys;
            println!("[hotkey] ✓ Live updated active keycodes to: {:?}", *guard);
        }
    }

    /// Dynamically update the active hotkey from a string name (e.g. "right_shift", "option")
    pub fn update_hotkey_str(hotkey_str: &str) {
        let keys = hotkey_str_to_keycodes(hotkey_str);
        update_hotkey_keycodes(keys);
    }

    unsafe fn handle_ns_event(event: id, state: &TapState) {
        if event.is_null() {
            return;
        }
        let etype: u64 = msg_send![event, type];
        let keycode: u16 = msg_send![event, keyCode];
        let flags: u64 = msg_send![event, modifierFlags];
        let keycodes_guard = state.keycodes.read();
        let is_hotkey = keycodes_guard.contains(&keycode);

        match etype {
            10 => { // NSKeyDown
                if keycode == 53 {
                    (state.tx_key)(crate::AppEvent::Cancel);
                } else if is_hotkey {
                    fire_press(state);
                }
            }
            11 => { // NSKeyUp
                if is_hotkey {
                    fire_release(state);
                }
            }
            12 => { // NSFlagsChanged
                let mut is_matched = false;
                let mut pressed = false;

                for &kc in keycodes_guard.iter() {
                    match kc {
                        KVK_RIGHT_OPTION | KVK_OPTION => {
                            if keycode == kc || keycode == KVK_RIGHT_OPTION || keycode == KVK_OPTION {
                                is_matched = true;
                                pressed = (flags & (1 << 19)) != 0; // NSEventModifierFlagOption
                            }
                        }
                        KVK_RIGHT_SHIFT | KVK_SHIFT => {
                            if keycode == kc || keycode == KVK_RIGHT_SHIFT || keycode == KVK_SHIFT {
                                is_matched = true;
                                pressed = (flags & (1 << 17)) != 0; // NSEventModifierFlagShift
                            }
                        }
                        KVK_RIGHT_CONTROL | KVK_CONTROL => {
                            if keycode == kc || keycode == KVK_RIGHT_CONTROL || keycode == KVK_CONTROL {
                                is_matched = true;
                                pressed = (flags & (1 << 18)) != 0; // NSEventModifierFlagControl
                            }
                        }
                        55 | 54 => {
                            if keycode == 55 || keycode == 54 {
                                is_matched = true;
                                pressed = (flags & (1 << 20)) != 0; // NSEventModifierFlagCommand
                            }
                        }
                        KVK_FUNCTION => {
                            if keycode == KVK_FUNCTION {
                                is_matched = true;
                                pressed = (flags & (1 << 23)) != 0; // NSEventModifierFlagFunction
                            }
                        }
                        KVK_CAPS_LOCK => {
                            if keycode == KVK_CAPS_LOCK {
                                is_matched = true;
                                pressed = (flags & (1 << 16)) != 0; // NSEventModifierFlagCapsLock
                            }
                        }
                        _ => {}
                    }
                    if is_matched {
                        break;
                    }
                }

                if is_matched {
                    if pressed {
                        fire_press(state);
                    } else {
                        fire_release(state);
                    }
                }
            }
            _ => {}
        }
    }

    fn fire_press(state: &TapState) {
        let mut held = state.key_held.lock();
        if *held {
            // Prevent repeated firing from keyboard auto-repeat on held non-modifier keys
            return;
        }
        *held = true;
        let double = {
            let last = state.last_release.lock();
            last.map(|t| t.elapsed() < std::time::Duration::from_millis(state.double_tap_ms))
                .unwrap_or(false)
        };
        if double {
            println!("[hotkey] Double-tap detected → hands-free toggle");
            (state.tx_key)(crate::AppEvent::DoubleTap);
        } else {
            println!("[hotkey] Press detected → hold-to-talk");
            (state.tx_key)(crate::AppEvent::HotkeyPress);
        }
    }

    fn fire_release(state: &TapState) {
        let mut held = state.key_held.lock();
        if !*held {
            return;
        }
        *held = false;
        *state.last_release.lock() = Some(std::time::Instant::now());
        println!("[hotkey] Release detected");
        (state.tx_key)(crate::AppEvent::HotkeyRelease);
    }

    /// Install global and local NSEvent monitors across macOS.
    /// This captures hotkey events both when other apps are focused and when Keryx is focused.
    pub fn install(state: TapState) {
        let _ = TAP_STATE.set(state);

        run_on_main_thread(move || unsafe {
            let mask: u64 = (1 << 10) | (1 << 11) | (1 << 12); // NSKeyDown | NSKeyUp | NSFlagsChanged
            let nsevent_cls = class!(NSEvent);

            // 1. Global Monitor for all other active macOS applications
            let global_block = block::ConcreteBlock::new(move |event: id| {
                if let Some(s) = TAP_STATE.get() {
                    handle_ns_event(event, s);
                }
            });
            let global_block = global_block.copy();
            let global_mon: id = msg_send![nsevent_cls, addGlobalMonitorForEventsMatchingMask: mask handler: &*global_block];

            // 2. Local Monitor for Keryx's own UI windows
            let local_block = block::ConcreteBlock::new(move |event: id| -> id {
                if let Some(s) = TAP_STATE.get() {
                    handle_ns_event(event, s);
                }
                event
            });
            let local_block = local_block.copy();
            let _local_mon: id = msg_send![nsevent_cls, addLocalMonitorForEventsMatchingMask: mask handler: &*local_block];

            if !global_mon.is_null() {
                println!("[hotkey] ✓ Global + Local NSEvent monitors active across all macOS apps!");
            } else {
                eprintln!("[hotkey] ⚠️ addGlobalMonitorForEventsMatchingMask returned null. Ensure Accessibility is granted.");
            }
        });
    }
}
