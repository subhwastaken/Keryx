#![allow(unexpected_cfgs)]

#[cfg(target_os = "macos")]
use cocoa::appkit::{
    NSColor, NSScreen, NSWindow,
};
#[cfg(target_os = "macos")]
use cocoa::base::{id, nil, NO, YES};
#[cfg(target_os = "macos")]
use cocoa::foundation::{NSRect, NSString};
#[cfg(target_os = "macos")]
use objc::{class, msg_send, sel, sel_impl};
use parking_lot::Mutex;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;

fn is_light_theme() -> bool {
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

#[cfg(target_os = "windows")]
mod win_hud {
    use parking_lot::Mutex;
    use std::ffi::c_void;
    use std::sync::{Arc, OnceLock};

    const PILL_W: i32 = 210;
    const PILL_H: i32 = 34;
    const BOTTOM_MARGIN: i32 = 20;

    const WS_POPUP: u32 = 0x8000_0000;
    const WS_EX_TOPMOST: u32 = 0x0000_0008;
    const WS_EX_TOOLWINDOW: u32 = 0x0000_0080;
    const WS_EX_NOACTIVATE: u32 = 0x0800_0000;
    const SW_HIDE: i32 = 0;
    const SW_SHOWNOACTIVATE: i32 = 4;
    const SWP_NOSIZE: u32 = 0x0001;
    const SWP_NOZORDER: u32 = 0x0004;
    const SWP_NOACTIVATE: u32 = 0x0010;
    const SPI_GETWORKAREA: u32 = 0x0030;

    const WM_DESTROY: u32 = 0x0002;
    const WM_PAINT: u32 = 0x000F;
    const WM_NCHITTEST: u32 = 0x0084;
    const WM_APP_SHOW: u32 = 0x8001;
    const WM_APP_HIDE: u32 = 0x8002;
    const WM_APP_REFRESH: u32 = 0x8003;
    const HTCAPTION: isize = 2;
    const TRANSPARENT: i32 = 1;
    const DT_SINGLELINE: u32 = 0x0020;
    const DT_VCENTER: u32 = 0x0004;
    const DT_LEFT: u32 = 0x0000;
    const DT_END_ELLIPSIS: u32 = 0x8000;

    type HWND = isize;
    type HINSTANCE = isize;
    type HMODULE = isize;
    type HDC = isize;
    type HBRUSH = isize;
    type HRGN = isize;
    type HGDIOBJ = isize;
    type WNDPROC = Option<unsafe extern "system" fn(HWND, u32, usize, isize) -> isize>;

    #[repr(C)]
    #[derive(Clone, Copy, Default)]
    struct RECT {
        left: i32,
        top: i32,
        right: i32,
        bottom: i32,
    }

    #[repr(C)]
    struct POINT {
        x: i32,
        y: i32,
    }

    #[repr(C)]
    struct MSG {
        hwnd: HWND,
        message: u32,
        w_param: usize,
        l_param: isize,
        time: u32,
        pt: POINT,
    }

    #[repr(C)]
    struct WNDCLASSW {
        style: u32,
        lpfn_wnd_proc: WNDPROC,
        cb_cls_extra: i32,
        cb_wnd_extra: i32,
        h_instance: HINSTANCE,
        h_icon: isize,
        h_cursor: isize,
        h_br_background: HBRUSH,
        lpsz_menu_name: *const u16,
        lpsz_class_name: *const u16,
    }

    #[repr(C)]
    struct PAINTSTRUCT {
        hdc: HDC,
        f_erase: i32,
        rc_paint: RECT,
        f_restore: i32,
        f_inc_update: i32,
        rgb_reserved: [u8; 32],
    }

    #[link(name = "kernel32")]
    extern "system" {
        fn GetModuleHandleW(lp_module_name: *const u16) -> HMODULE;
    }

    #[link(name = "user32")]
    extern "system" {
        fn RegisterClassW(lp_wnd_class: *const WNDCLASSW) -> u16;
        fn CreateWindowExW(
            dw_ex_style: u32,
            lp_class_name: *const u16,
            lp_window_name: *const u16,
            dw_style: u32,
            x: i32,
            y: i32,
            n_width: i32,
            n_height: i32,
            h_wnd_parent: HWND,
            h_menu: isize,
            h_instance: HINSTANCE,
            lp_param: *mut c_void,
        ) -> HWND;
        fn DefWindowProcW(h_wnd: HWND, msg: u32, w_param: usize, l_param: isize) -> isize;
        fn GetMessageW(lp_msg: *mut MSG, h_wnd: HWND, min: u32, max: u32) -> i32;
        fn TranslateMessage(lp_msg: *const MSG) -> i32;
        fn DispatchMessageW(lp_msg: *const MSG) -> isize;
        fn PostMessageW(h_wnd: HWND, msg: u32, w_param: usize, l_param: isize) -> i32;
        fn PostQuitMessage(n_exit_code: i32);
        fn ShowWindow(h_wnd: HWND, n_cmd_show: i32) -> i32;
        fn SetWindowPos(
            h_wnd: HWND,
            h_wnd_insert_after: HWND,
            x: i32,
            y: i32,
            cx: i32,
            cy: i32,
            u_flags: u32,
        ) -> i32;
        fn InvalidateRect(h_wnd: HWND, lp_rect: *const RECT, b_erase: i32) -> i32;
        fn BeginPaint(h_wnd: HWND, lp_paint: *mut PAINTSTRUCT) -> HDC;
        fn EndPaint(h_wnd: HWND, lp_paint: *const PAINTSTRUCT) -> i32;
        fn FillRect(hdc: HDC, lprc: *const RECT, hbr: HBRUSH) -> i32;
        fn SetWindowRgn(h_wnd: HWND, h_rgn: HRGN, b_redraw: i32) -> i32;
        fn SystemParametersInfoW(ui_action: u32, ui_param: u32, pv_param: *mut c_void, f_win_ini: u32) -> i32;
        fn DrawTextW(hdc: HDC, lpch_text: *const u16, cch_text: i32, lprc: *mut RECT, format: u32) -> i32;
    }

    #[link(name = "gdi32")]
    extern "system" {
        fn CreateSolidBrush(color: u32) -> HBRUSH;
        fn CreateRoundRectRgn(x1: i32, y1: i32, x2: i32, y2: i32, cx: i32, cy: i32) -> HRGN;
        fn DeleteObject(ho: HGDIOBJ) -> i32;
        fn SetBkMode(hdc: HDC, mode: i32) -> i32;
        fn SetTextColor(hdc: HDC, color: u32) -> u32;
        fn SelectObject(hdc: HDC, h: HGDIOBJ) -> HGDIOBJ;
        fn CreateFontW(
            c_height: i32,
            c_width: i32,
            c_escapement: i32,
            c_orientation: i32,
            c_weight: i32,
            b_italic: u32,
            b_underline: u32,
            b_strike_out: u32,
            i_char_set: u32,
            i_out_precision: u32,
            i_clip_precision: u32,
            i_quality: u32,
            i_pitch_and_family: u32,
            psz_face_name: *const u16,
        ) -> HGDIOBJ;
    }

    struct HudState {
        text: String,
        level: f32,
        hwnd: HWND,
    }

    static HUD_STATE: OnceLock<Arc<Mutex<HudState>>> = OnceLock::new();

    fn state() -> &'static Arc<Mutex<HudState>> {
        HUD_STATE.get_or_init(|| {
            Arc::new(Mutex::new(HudState {
                text: "Ready".to_string(),
                level: 0.1,
                hwnd: 0,
            }))
        })
    }

    fn to_wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(std::iter::once(0)).collect()
    }

    fn colorref(r: u8, g: u8, b: u8) -> u32 {
        (r as u32) | ((g as u32) << 8) | ((b as u32) << 16)
    }

    unsafe extern "system" fn wnd_proc(hwnd: HWND, msg: u32, w_param: usize, l_param: isize) -> isize {
        match msg {
            // Allow dragging the floating pill anywhere on screen
            WM_NCHITTEST => HTCAPTION,
            WM_APP_SHOW => {
                let _ = ShowWindow(hwnd, SW_SHOWNOACTIVATE);
                let _ = InvalidateRect(hwnd, std::ptr::null(), 1);
                0
            }
            WM_APP_HIDE => {
                let _ = ShowWindow(hwnd, SW_HIDE);
                0
            }
            WM_APP_REFRESH => {
                let _ = InvalidateRect(hwnd, std::ptr::null(), 1);
                0
            }
            WM_PAINT => {
                let mut ps = PAINTSTRUCT {
                    hdc: 0,
                    f_erase: 0,
                    rc_paint: RECT::default(),
                    f_restore: 0,
                    f_inc_update: 0,
                    rgb_reserved: [0; 32],
                };
                let hdc = BeginPaint(hwnd, &mut ps);

                // Dark pill background
                let bg = CreateSolidBrush(colorref(13, 13, 16));
                let full = RECT {
                    left: 0,
                    top: 0,
                    right: PILL_W,
                    bottom: PILL_H,
                };
                FillRect(hdc, &full, bg);
                DeleteObject(bg);

                let (text, level) = {
                    let s = state().lock();
                    (s.text.clone(), s.level.clamp(0.05, 1.0))
                };

                // 4 animated blue equalizer bars
                let bar_colors = [
                    colorref(37, 99, 235),   // #2563EB
                    colorref(59, 130, 246),  // #3B82F6
                    colorref(96, 165, 250),  // #60A5FA
                    colorref(147, 197, 253), // #93C5FD
                ];
                let multipliers = [0.70f32, 1.15, 1.0, 0.65];
                let bar_w = 4;
                let bar_gap = 3;
                let start_x = 16;
                let center_y = PILL_H / 2;

                for i in 0..4 {
                    let h = ((6.0 + 16.0 * level * multipliers[i]).clamp(4.0, 20.0)) as i32;
                    let x = start_x + (i as i32) * (bar_w + bar_gap);
                    let r = RECT {
                        left: x,
                        top: center_y - h / 2,
                        right: x + bar_w,
                        bottom: center_y + h / 2,
                    };
                    let br = CreateSolidBrush(bar_colors[i]);
                    FillRect(hdc, &r, br);
                    DeleteObject(br);
                }

                // Status text
                SetBkMode(hdc, TRANSPARENT);
                SetTextColor(hdc, colorref(242, 242, 247));
                let font_name = to_wide("Segoe UI");
                let font = CreateFontW(-13, 0, 0, 0, 600, 0, 0, 0, 1, 0, 0, 0, 0, font_name.as_ptr());
                let old_font = SelectObject(hdc, font);

                let mut text_rect = RECT {
                    left: start_x + 4 * (bar_w + bar_gap) + 10,
                    top: 0,
                    right: PILL_W - 14,
                    bottom: PILL_H,
                };
                let wide_text = to_wide(&text);
                DrawTextW(
                    hdc,
                    wide_text.as_ptr(),
                    -1,
                    &mut text_rect,
                    DT_SINGLELINE | DT_VCENTER | DT_LEFT | DT_END_ELLIPSIS,
                );

                SelectObject(hdc, old_font);
                DeleteObject(font);
                EndPaint(hwnd, &ps);
                0
            }
            WM_DESTROY => {
                PostQuitMessage(0);
                0
            }
            _ => DefWindowProcW(hwnd, msg, w_param, l_param),
        }
    }

    pub fn ensure_started() {
        let mut s = state().lock();
        if s.hwnd != 0 {
            return;
        }
        drop(s);

        static STARTED: OnceLock<()> = OnceLock::new();
        STARTED.get_or_init(|| {
            std::thread::spawn(|| unsafe {
                let h_instance = GetModuleHandleW(std::ptr::null());
                let class_name = to_wide("KeryxHudPillWindow");
                let wc = WNDCLASSW {
                    style: 0,
                    lpfn_wnd_proc: Some(wnd_proc),
                    cb_cls_extra: 0,
                    cb_wnd_extra: 0,
                    h_instance,
                    h_icon: 0,
                    h_cursor: 0,
                    h_br_background: 0,
                    lpsz_menu_name: std::ptr::null(),
                    lpsz_class_name: class_name.as_ptr(),
                };
                RegisterClassW(&wc);

                // Default position: bottom-center of the work area (above taskbar)
                let mut work = RECT {
                    left: 0,
                    top: 0,
                    right: 1920,
                    bottom: 1040,
                };
                SystemParametersInfoW(SPI_GETWORKAREA, 0, &mut work as *mut _ as *mut c_void, 0);
                let x = work.left + ((work.right - work.left) - PILL_W) / 2;
                let y = work.bottom - PILL_H - BOTTOM_MARGIN;

                let title = to_wide("Keryx");
                let hwnd = CreateWindowExW(
                    WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
                    class_name.as_ptr(),
                    title.as_ptr(),
                    WS_POPUP,
                    x,
                    y,
                    PILL_W,
                    PILL_H,
                    0,
                    0,
                    h_instance,
                    std::ptr::null_mut(),
                );
                if hwnd == 0 {
                    return;
                }

                // Rounded pill region
                let rgn = CreateRoundRectRgn(0, 0, PILL_W + 1, PILL_H + 1, PILL_H, PILL_H);
                SetWindowRgn(hwnd, rgn, 1);
                // Keep window above everything without stealing focus
                SetWindowPos(hwnd, -1, x, y, PILL_W, PILL_H, SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE);

                state().lock().hwnd = hwnd;

                let mut msg = std::mem::zeroed::<MSG>();
                while GetMessageW(&mut msg, 0, 0, 0) > 0 {
                    TranslateMessage(&msg);
                    DispatchMessageW(&msg);
                }
            });
        });
    }

    pub fn show(text: &str) {
        ensure_started();
        let hwnd = {
            let mut s = state().lock();
            s.text = text.to_string();
            s.hwnd
        };
        if hwnd != 0 {
            unsafe { PostMessageW(hwnd, WM_APP_SHOW, 0, 0); }
        }
    }

    pub fn update_text(text: &str) {
        let hwnd = {
            let mut s = state().lock();
            s.text = text.to_string();
            s.hwnd
        };
        if hwnd != 0 {
            unsafe { PostMessageW(hwnd, WM_APP_REFRESH, 0, 0); }
        }
    }

    pub fn update_audio_level(level: f32) {
        let hwnd = {
            let mut s = state().lock();
            s.level = level;
            s.hwnd
        };
        if hwnd != 0 {
            unsafe { PostMessageW(hwnd, WM_APP_REFRESH, 0, 0); }
        }
    }

    pub fn hide() {
        let hwnd = state().lock().hwnd;
        if hwnd != 0 {
            unsafe { PostMessageW(hwnd, WM_APP_HIDE, 0, 0); }
        }
    }
}

pub struct HudOverlay {
    #[cfg(target_os = "macos")]
    window: Arc<Mutex<Option<SendPtr>>>,
    #[cfg(target_os = "macos")]
    label: Arc<Mutex<Option<SendPtr>>>,
    #[cfg(target_os = "macos")]
    bars: Arc<Mutex<Vec<SendPtr>>>,
    generation: Arc<AtomicU64>,
}

unsafe impl Send for HudOverlay {}
unsafe impl Sync for HudOverlay {}

#[cfg(target_os = "linux")]
mod linux_hud {
    use parking_lot::Mutex;
    use std::io::Write;
    use std::process::{ChildStdin, Command, Stdio};

    static STDIN: Mutex<Option<ChildStdin>> = Mutex::new(None);
    static FAILED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

    fn send(line: &str) -> bool {
        if FAILED.load(std::sync::atomic::Ordering::Relaxed) {
            return false;
        }
        let mut guard = STDIN.lock();
        if guard.is_none() {
            let Ok(exe) = std::env::current_exe() else {
                FAILED.store(true, std::sync::atomic::Ordering::Relaxed);
                return false;
            };
            match Command::new(exe)
                .arg("--hud-linux")
                .stdin(Stdio::piped())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn()
            {
                Ok(mut child) => *guard = child.stdin.take(),
                Err(_) => {
                    FAILED.store(true, std::sync::atomic::Ordering::Relaxed);
                    return false;
                }
            }
        }
        if let Some(stdin) = guard.as_mut() {
            if writeln!(stdin, "{line}").is_ok() && stdin.flush().is_ok() {
                return true;
            }
        }
        *guard = None;
        false
    }

    pub fn show(text: &str) {
        if !send(&format!("SHOW {}", text.replace('\n', " "))) {
            let _ = notify_rust::Notification::new()
                .summary("Keryx")
                .body(text)
                .show();
        }
    }
    pub fn update_text(text: &str) {
        let _ = send(&format!("TEXT {}", text.replace('\n', " ")));
    }
    pub fn update_audio_level(level: f32) {
        let _ = send(&format!("LVL {level:.3}"));
    }
    pub fn hide() {
        let _ = send("HIDE");
    }
}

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

impl Default for HudOverlay {
    fn default() -> Self {
        Self::new()
    }
}

impl HudOverlay {
    pub fn new() -> Self {
        #[cfg(target_os = "macos")]
        {
            HudOverlay {
                window: Arc::new(Mutex::new(None)),
                label: Arc::new(Mutex::new(None)),
                bars: Arc::new(Mutex::new(Vec::new())),
                generation: Arc::new(AtomicU64::new(0)),
            }
        }
        #[cfg(not(target_os = "macos"))]
        {
            HudOverlay {
                generation: Arc::new(AtomicU64::new(0)),
            }
        }
    }

    /// Shows the floating pill HUD (top-center on macOS, draggable bottom-center on Windows)
    pub fn show(&self, initial_text: &str) {
        let text = initial_text.to_string();
        #[cfg(target_os = "windows")]
        win_hud::show(&text);
        #[cfg(target_os = "linux")]
        linux_hud::show(&text);
        #[cfg(target_os = "macos")]
        {
            self.generation.fetch_add(1, Ordering::SeqCst);
            let win_arc = self.window.clone();
            let lbl_arc = self.label.clone();
            let bars_arc = self.bars.clone();

            run_on_main_thread(move || unsafe {
                let mut win_guard = win_arc.lock();
                let mut lbl_guard = lbl_arc.lock();
                let mut bars_guard = bars_arc.lock();

                let screen = NSScreen::mainScreen(nil);
                let frame: NSRect = if !screen.is_null() {
                    msg_send![screen, frame]
                } else {
                    NSRect::new(
                        cocoa::foundation::NSPoint::new(0.0, 0.0),
                        cocoa::foundation::NSSize::new(1440.0, 900.0),
                    )
                };

                let width = 175.0;
                let height = 24.0;
                let x = frame.origin.x + (frame.size.width - width) / 2.0;
                // Position flush at the very top center of the screen
                let y = frame.origin.y + frame.size.height - height;

                let rect = NSRect::new(
                    cocoa::foundation::NSPoint::new(x, y),
                    cocoa::foundation::NSSize::new(width, height),
                );

                if win_guard.is_none() {
                    let window: id = msg_send![class!(NSPanel), alloc];
                    // NSWindowStyleMaskBorderless (0) | NSWindowStyleMaskNonactivatingPanel (1 << 7) = 128
                    let window = window.initWithContentRect_styleMask_backing_defer_(
                        rect,
                        cocoa::appkit::NSWindowStyleMask::from_bits_truncate(128),
                        cocoa::appkit::NSBackingStoreBuffered,
                        NO,
                    );

                    window.setLevel_(102); // kCGOverlayWindowLevelKey (above all apps, full screens & menu bar)
                    window.setBackgroundColor_(NSColor::clearColor(nil));
                    window.setOpaque_(NO);
                    window.setHasShadow_(YES);
                    window.setIgnoresMouseEvents_(YES);
                    let _: () = msg_send![window, setHidesOnDeactivate: NO];
                    let _: () = msg_send![window, setCanHide: NO];

                    // 1 (CanJoinAllSpaces) | 16 (Stationary) | 64 (IgnoresCycle) | 256 (FullScreenAuxiliary)
                    let behavior = cocoa::appkit::NSWindowCollectionBehavior::from_bits_truncate(1 | 16 | 64 | 256);
                    window.setCollectionBehavior_(behavior);

                    // Jet black container (updated dynamically on show() based on THEME)
                    let content_view: id = window.contentView();
                    let _: () = msg_send![content_view, setWantsLayer: YES];
                    let layer: id = msg_send![content_view, layer];
                    let _: () = msg_send![layer, setCornerRadius: 12.0];
                    let _: () = msg_send![layer, setMasksToBounds: YES];
                    let _: () = msg_send![layer, setBorderWidth: 0.75f64];

                    // Create 4 animated waveform equalizer sticks
                    bars_guard.clear();
                    let bar_count = 4;
                    let bar_w = 2.5;
                    let bar_gap = 2.0;
                    let start_x = 10.0;
                    let center_y = height / 2.0;

                    for i in 0..bar_count {
                        let bx = start_x + (i as f64) * (bar_w + bar_gap);
                        let bh = 5.0 + (i as f64 % 2.0) * 2.5;
                        let by = center_y - (bh / 2.0);

                        let bar_rect = NSRect::new(
                            cocoa::foundation::NSPoint::new(bx, by),
                            cocoa::foundation::NSSize::new(bar_w, bh),
                        );
                        let bar_view: id = msg_send![class!(NSView), alloc];
                        let bar_view: id = msg_send![bar_view, initWithFrame: bar_rect];
                        let _: () = msg_send![bar_view, setWantsLayer: YES];
                        let blayer: id = msg_send![bar_view, layer];
                        let _: () = msg_send![blayer, setCornerRadius: 1.25];

                        let _: () = msg_send![content_view, addSubview: bar_view];
                        bars_guard.push(SendPtr::from_id(bar_view));
                    }

                    // Create status text label vertically centered with the equalizer bars
                    let label_x = start_x + (bar_count as f64) * (bar_w + bar_gap) + 8.0;
                    let label_h = 17.0;
                    let label_y = 1.5; // Visually aligns text baseline and cap-height with the bar center
                    let lbl_rect = NSRect::new(
                        cocoa::foundation::NSPoint::new(label_x, label_y),
                        cocoa::foundation::NSSize::new(width - label_x - 6.0, label_h),
                    );
                    let label: id = msg_send![class!(NSTextField), alloc];
                    let label: id = msg_send![label, initWithFrame: lbl_rect];

                    let _: () = msg_send![label, setBezeled: NO];
                    let _: () = msg_send![label, setDrawsBackground: NO];
                    let _: () = msg_send![label, setEditable: NO];
                    let _: () = msg_send![label, setSelectable: NO];
                    let _: () = msg_send![label, setAlignment: 0];

                    let cell: id = msg_send![label, cell];
                    let _: () = msg_send![cell, setUsesSingleLineMode: YES];
                    let _: () = msg_send![cell, setWraps: NO];

                    let ns_str = NSString::alloc(nil).init_str(&text);
                    let _: () = msg_send![label, setStringValue: ns_str];

                    let txt_color = NSColor::colorWithCalibratedRed_green_blue_alpha_(
                        nil, 0.94, 0.94, 0.96, 1.0,
                    );
                    let _: () = msg_send![label, setTextColor: txt_color];

                    // SF Pro font size 11.5
                    let font: id = msg_send![class!(NSFont), systemFontOfSize: 11.5f64];
                    let _: () = msg_send![label, setFont: font];

                    let _: () = msg_send![content_view, addSubview: label];

                    *win_guard = Some(SendPtr::from_id(window));
                    *lbl_guard = Some(SendPtr::from_id(label));
                }

                // Pill always stays sleek black; Light mode uses a Pink + Ivory wave palette
                let bar_rgb = if is_light_theme() {
                    [
                        (0.608f64, 0.365f64, 0.898f64), // #9B5DE5 rich lilac
                        (0.753f64, 0.518f64, 0.988f64), // #C084FC bright lilac
                        (0.878f64, 0.702f64, 1.000f64), // #E0B3FF pastel lilac
                        (0.961f64, 0.902f64, 1.000f64), // #F5E6FF soft highlight
                    ]
                } else {
                    [
                        (0.145f64, 0.388f64, 0.922f64), // #2563EB
                        (0.231f64, 0.510f64, 0.965f64), // #3B82F6
                        (0.376f64, 0.647f64, 0.980f64), // #60A5FA
                        (0.576f64, 0.773f64, 0.992f64), // #93C5FD
                    ]
                };

                if let Some(win_ptr) = *win_guard {
                    let win = win_ptr.to_id();
                    let content_view: id = win.contentView();
                    let layer: id = msg_send![content_view, layer];
                    let bg_color = NSColor::colorWithCalibratedRed_green_blue_alpha_(
                        nil, 0.0, 0.0, 0.0, 0.98,
                    );
                    let cg_bg: id = msg_send![bg_color, CGColor];
                    let _: () = msg_send![layer, setBackgroundColor: cg_bg];
                    let border_color = NSColor::colorWithCalibratedRed_green_blue_alpha_(
                        nil, 1.0, 1.0, 1.0, 0.12,
                    );
                    let cg_border: id = msg_send![border_color, CGColor];
                    let _: () = msg_send![layer, setBorderColor: cg_border];
                }
                for (i, bar_ptr) in bars_guard.iter().enumerate() {
                    let blayer: id = msg_send![bar_ptr.to_id(), layer];
                    let (r, g, b) = bar_rgb[i % bar_rgb.len()];
                    let bar_color = NSColor::colorWithCalibratedRed_green_blue_alpha_(nil, r, g, b, 0.95);
                    let cg_bar: id = msg_send![bar_color, CGColor];
                    let _: () = msg_send![blayer, setBackgroundColor: cg_bar];
                }

                if let Some(win_ptr) = *win_guard {
                    let win = win_ptr.to_id();
                    let cur_alpha: f64 = msg_send![win, alphaValue];
                    let _: () = msg_send![win, setFrame: rect display: YES];

                    if cur_alpha < 0.5 {
                        // Smoothly fade in in place
                        let _: () = msg_send![win, setAlphaValue: 0.0f64];
                        let _: () = msg_send![win, orderFrontRegardless];

                        let _: () = msg_send![class!(NSAnimationContext), beginGrouping];
                        let ctx: id = msg_send![class!(NSAnimationContext), currentContext];
                        let _: () = msg_send![ctx, setDuration: 0.16f64];
                        let _: () = msg_send![ctx, setAllowsImplicitAnimation: YES];

                        let animator: id = msg_send![win, animator];
                        let _: () = msg_send![animator, setAlphaValue: 1.0f64];

                        let _: () = msg_send![class!(NSAnimationContext), endGrouping];
                    } else {
                        let _: () = msg_send![win, setAlphaValue: 1.0f64];
                        let _: () = msg_send![win, orderFrontRegardless];
                    }
                }
                if let Some(lbl_ptr) = *lbl_guard {
                    let lbl = lbl_ptr.to_id();
                    let txt_color = NSColor::colorWithCalibratedRed_green_blue_alpha_(
                        nil, 0.94, 0.94, 0.96, 1.0,
                    );
                    let _: () = msg_send![lbl, setTextColor: txt_color];
                    let ns_str = NSString::alloc(nil).init_str(&text);
                    let _: () = msg_send![lbl, setStringValue: ns_str];
                }
            });
        }
    }

    /// Updates live waveform sticks height based on audio amplitude level (0.0 to 1.0)
    pub fn update_audio_level(&self, level: f32) {
        #[cfg(target_os = "windows")]
        win_hud::update_audio_level(level);
        #[cfg(target_os = "linux")]
        linux_hud::update_audio_level(level);
        #[cfg(target_os = "macos")]
        {
            let bars_arc = self.bars.clone();
            run_on_main_thread(move || unsafe {
                let bars_guard = bars_arc.lock();
                let bar_count = bars_guard.len();
                if bar_count == 0 {
                    return;
                }

                let clamped = level.clamp(0.05, 1.0);
                let max_h = 13.0;
                let min_h = 3.0;
                let height = 24.0;
                let center_y = height / 2.0;

                // Stagger heights across equalizer sticks for organic wave look
                let multipliers = [0.70, 1.15, 1.0, 0.65];

                for (i, bar_ptr) in bars_guard.iter().enumerate() {
                    let bar_view = bar_ptr.to_id();
                    let mult = multipliers.get(i).copied().unwrap_or(1.0);
                    let bh = (min_h + (max_h - min_h) * clamped as f64 * mult).clamp(min_h, max_h);
                    let by = center_y - (bh / 2.0);

                    let frame: NSRect = msg_send![bar_view, frame];
                    let new_frame = NSRect::new(
                        cocoa::foundation::NSPoint::new(frame.origin.x, by),
                        cocoa::foundation::NSSize::new(frame.size.width, bh),
                    );
                    let _: () = msg_send![bar_view, setFrame: new_frame];
                }
            });
        }
    }

    /// Updates live text displayed on the Dynamic Notch pill
    pub fn update_text(&self, text: &str) {
        let text = text.to_string();
        #[cfg(target_os = "windows")]
        win_hud::update_text(&text);
        #[cfg(target_os = "linux")]
        linux_hud::update_text(&text);
        #[cfg(target_os = "macos")]
        {
            let lbl_arc = self.label.clone();
            run_on_main_thread(move || unsafe {
                if let Some(lbl_ptr) = *lbl_arc.lock() {
                    let lbl = lbl_ptr.to_id();
                    let ns_str = NSString::alloc(nil).init_str(&text);
                    let _: () = msg_send![lbl, setStringValue: ns_str];
                }
            });
        }
    }

    /// Hides the Dynamic Notch HUD with a clean in-place minimalist fade out
    pub fn hide(&self) {
        #[cfg(target_os = "windows")]
        win_hud::hide();
        #[cfg(target_os = "linux")]
        linux_hud::hide();
        #[cfg(target_os = "macos")]
        {
            let current_gen = self.generation.fetch_add(1, Ordering::SeqCst) + 1;
            let win_arc = self.window.clone();
            run_on_main_thread(move || unsafe {
                if let Some(win_ptr) = *win_arc.lock() {
                    let win = win_ptr.to_id();

                    let _: () = msg_send![class!(NSAnimationContext), beginGrouping];
                    let ctx: id = msg_send![class!(NSAnimationContext), currentContext];
                    let _: () = msg_send![ctx, setDuration: 0.18f64];
                    let _: () = msg_send![ctx, setAllowsImplicitAnimation: YES];

                    let animator: id = msg_send![win, animator];
                    let _: () = msg_send![animator, setAlphaValue: 0.0f64];

                    let _: () = msg_send![class!(NSAnimationContext), endGrouping];
                }
            });

            let win_arc_delayed = self.window.clone();
            let gen_arc = self.generation.clone();
            std::thread::spawn(move || {
                std::thread::sleep(std::time::Duration::from_millis(200));
                run_on_main_thread(move || unsafe {
                    // Only order out if no new show() was triggered during the 200ms animation
                    if gen_arc.load(Ordering::SeqCst) == current_gen {
                        if let Some(win_ptr) = *win_arc_delayed.lock() {
                            let win = win_ptr.to_id();
                            let alpha: f64 = msg_send![win, alphaValue];
                            if alpha <= 0.05 {
                                let _: () = msg_send![win, orderOut: nil];
                            }
                        }
                    }
                });
            });
        }
    }
}

