//! Cross-platform native desktop UI for Windows & Linux using `eframe` (`egui`).
//! Launched in a dedicated child process (`--settings`, `--dict-ui`, `--snippets-ui`,
//! or `--hud-linux`) so its event loop never conflicts with the system tray or hotkey listener.

#![cfg(not(target_os = "macos"))]

use crate::dictionary::Dictionary;
use crate::paths::{load_env_map, save_env_file};
use crate::snippets::Snippets;
use eframe::egui;
use std::collections::HashMap;

fn save_env_updates(updates: &[(&str, &str)]) -> Result<(), String> {
    let map: HashMap<String, String> = updates
        .iter()
        .map(|(k, v)| ((*k).to_string(), (*v).to_string()))
        .collect();
    save_env_file(&map)
}

fn is_light_theme(env: &HashMap<String, String>) -> bool {
    env.get("THEME")
        .map(|s| s.eq_ignore_ascii_case("light"))
        .unwrap_or(false)
}

fn apply_keryx_theme(ctx: &egui::Context, light: bool) {
    let mut visuals = if light {
        egui::Visuals::light()
    } else {
        egui::Visuals::dark()
    };
    if light {
        visuals.panel_fill = egui::Color32::from_rgb(255, 255, 235); // #FFFFEB ivory
        visuals.window_fill = egui::Color32::from_rgb(255, 253, 249); // #FFFDF9 paper
    } else {
        visuals.panel_fill = egui::Color32::from_rgb(13, 17, 23); // #0D1117 midnight
        visuals.window_fill = egui::Color32::from_rgb(20, 26, 36);
    }
    ctx.set_visuals(visuals);
}

fn keryx_heading_color(light: bool) -> egui::Color32 {
    if light {
        egui::Color32::from_rgb(217, 168, 247) // #D9A8F7 soft lilac (same hue as #F0D7FF)
    } else {
        egui::Color32::WHITE
    }
}

fn section_color(light: bool) -> egui::Color32 {
    if light {
        egui::Color32::from_rgb(3, 79, 70) // #034F46 forest
    } else {
        egui::Color32::from_rgb(115, 184, 255)
    }
}

// ── Settings Window ──────────────────────────────────────────────────────────

struct SettingsApp {
    light: bool,
    hotkey: String,
    processing_mode: String,
    stt_provider: String,
    llm_provider: String,
    nvidia_model: String,
    nvidia_key: String,
    groq_key: String,
    openai_key: String,
    status: String,
}

impl SettingsApp {
    fn new() -> Self {
        let env = load_env_map();
        let get = |k: &str, d: &str| env.get(k).cloned().unwrap_or_else(|| d.to_string());
        Self {
            light: is_light_theme(&env),
            hotkey: get("HOTKEY", "right_alt"),
            processing_mode: get("PROCESSING_MODE", "ai"),
            stt_provider: get("TRANSCRIPTION_PROVIDER", "groq"),
            llm_provider: get("LLM_PROVIDER", "nvidia"),
            nvidia_model: get("NVIDIA_LLM_MODEL", "nvidia/nemotron-3.5-lightning-30b-a3b"),
            nvidia_key: get("NVIDIA_API_KEY", ""),
            groq_key: get("GROQ_API_KEY", ""),
            openai_key: get("OPENAI_API_KEY", ""),
            status: String::new(),
        }
    }
}

impl eframe::App for SettingsApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.label(
                    egui::RichText::new("KERYX")
                        .size(22.0)
                        .strong()
                        .color(keryx_heading_color(self.light)),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let theme_label = if self.light { "Light" } else { "Dark" };
                    if ui.button(format!("Theme: {theme_label}")).clicked() {
                        self.light = !self.light;
                        apply_keryx_theme(ctx, self.light);
                        let val = if self.light { "light" } else { "dark" };
                        let _ = save_env_updates(&[("THEME", val)]);
                    }
                });
            });
            ui.label("Speech Intelligence & Dictation");
            ui.add_space(10.0);

            ui.label(egui::RichText::new("GENERAL").strong().color(section_color(self.light)));
            egui::Grid::new("general_grid").num_columns(2).spacing([12.0, 8.0]).show(ui, |ui| {
                ui.label("Activation Key:");
                egui::ComboBox::from_id_salt("hotkey")
                    .selected_text(&self.hotkey)
                    .show_ui(ui, |ui| {
                        for k in ["right_alt", "left_alt", "right_ctrl", "f9", "f10", "caps_lock"] {
                            ui.selectable_value(&mut self.hotkey, k.to_string(), k);
                        }
                    });
                ui.end_row();
            });

            ui.add_space(10.0);
            ui.label(egui::RichText::new("ENGINE & MODELS").strong().color(section_color(self.light)));
            egui::Grid::new("engine_grid").num_columns(2).spacing([12.0, 8.0]).show(ui, |ui| {
                ui.label("Processing Mode:");
                egui::ComboBox::from_id_salt("mode")
                    .selected_text(&self.processing_mode)
                    .show_ui(ui, |ui| {
                        ui.selectable_value(&mut self.processing_mode, "ai".into(), "AI Polish");
                        ui.selectable_value(&mut self.processing_mode, "verbatim".into(), "Raw Speech");
                    });
                ui.end_row();

                ui.label("Speech Engine:");
                egui::ComboBox::from_id_salt("stt")
                    .selected_text(&self.stt_provider)
                    .show_ui(ui, |ui| {
                        ui.selectable_value(&mut self.stt_provider, "local".into(), "Offline (whisper.cpp)");
                        ui.selectable_value(&mut self.stt_provider, "groq".into(), "Groq (Cloud)");
                        ui.selectable_value(&mut self.stt_provider, "nvidia".into(), "NVIDIA (Cloud)");
                        ui.selectable_value(&mut self.stt_provider, "openai".into(), "OpenAI (Cloud)");
                    });
                ui.end_row();

                ui.label("AI Provider:");
                egui::ComboBox::from_id_salt("llm")
                    .selected_text(&self.llm_provider)
                    .show_ui(ui, |ui| {
                        ui.selectable_value(&mut self.llm_provider, "nvidia".into(), "NVIDIA (Free tier)");
                        ui.selectable_value(&mut self.llm_provider, "groq".into(), "Groq (Fast)");
                        ui.selectable_value(&mut self.llm_provider, "openai".into(), "OpenAI");
                        ui.selectable_value(&mut self.llm_provider, "none".into(), "Off");
                    });
                ui.end_row();

                ui.label("AI Model:");
                ui.add(egui::TextEdit::singleline(&mut self.nvidia_model).desired_width(300.0));
                ui.end_row();
            });

            ui.add_space(10.0);
            ui.label(egui::RichText::new("CLOUD KEYS (OPTIONAL)").strong().color(section_color(self.light)));
            egui::Grid::new("keys_grid").num_columns(2).spacing([12.0, 8.0]).show(ui, |ui| {
                ui.label("NVIDIA Key:");
                ui.add(egui::TextEdit::singleline(&mut self.nvidia_key).hint_text("nvapi-...").desired_width(300.0));
                ui.end_row();
                ui.label("Groq Key:");
                ui.add(egui::TextEdit::singleline(&mut self.groq_key).hint_text("gsk_...").desired_width(300.0));
                ui.end_row();
                ui.label("OpenAI Key:");
                ui.add(egui::TextEdit::singleline(&mut self.openai_key).hint_text("sk-...").desired_width(300.0));
                ui.end_row();
            });

            ui.add_space(14.0);
            ui.horizontal(|ui| {
                if ui.button("Save & Apply").clicked() {
                    let theme_val = if self.light { "light" } else { "dark" };
                    match save_env_updates(&[
                        ("THEME", theme_val),
                        ("HOTKEY", self.hotkey.trim()),
                        ("PROCESSING_MODE", self.processing_mode.trim()),
                        ("TRANSCRIPTION_PROVIDER", self.stt_provider.trim()),
                        ("LLM_PROVIDER", self.llm_provider.trim()),
                        ("NVIDIA_LLM_MODEL", self.nvidia_model.trim()),
                        ("NVIDIA_API_KEY", self.nvidia_key.trim()),
                        ("GROQ_API_KEY", self.groq_key.trim()),
                        ("OPENAI_API_KEY", self.openai_key.trim()),
                    ]) {
                        Ok(()) => self.status = "✓ Saved — applies immediately.".into(),
                        Err(e) => self.status = format!("Error: {e}"),
                    }
                }
                ui.label(&self.status);
            });
        });
    }
}

pub fn run_settings_window() -> i32 {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Keryx Settings")
            .with_inner_size([480.0, 420.0]),
        ..Default::default()
    };
    match eframe::run_native(
        "Keryx Settings",
        options,
        Box::new(|cc| {
            let app = SettingsApp::new();
            apply_keryx_theme(&cc.egui_ctx, app.light);
            Ok(Box::new(app))
        }),
    ) {
        Ok(()) => 0,
        Err(e) => {
            eprintln!("[settings-ui] Failed to open window: {e}");
            1
        }
    }
}

// ── Shared 2-Column Table Window (Dictionary & Snippets) ─────────────────────

struct TableEditorApp {
    light: bool,
    col1_label: String,
    col1_hint: String,
    col2_label: String,
    col2_hint: String,
    add_c1: String,
    add_c2: String,
    rows: Vec<(String, String)>,
    status: String,
    on_save: Box<dyn Fn(&[(String, String)]) -> Result<String, String>>,
}

impl eframe::App for TableEditorApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new(&self.col1_label).strong().color(section_color(self.light)));
                ui.add_space(130.0);
                ui.label(egui::RichText::new(&self.col2_label).strong().color(section_color(self.light)));
            });
            ui.horizontal(|ui| {
                ui.add(egui::TextEdit::singleline(&mut self.add_c1).hint_text(&self.col1_hint).desired_width(180.0));
                ui.add(egui::TextEdit::singleline(&mut self.add_c2).hint_text(&self.col2_hint).desired_width(190.0));
                if ui.button("+ Add").clicked() && !self.add_c1.trim().is_empty() {
                    self.rows.push((self.add_c1.trim().into(), self.add_c2.trim().into()));
                    self.add_c1.clear();
                    self.add_c2.clear();
                    self.status = match (self.on_save)(&self.rows) {
                        Ok(msg) => msg,
                        Err(e) => format!("Error: {e}"),
                    };
                }
            });
            ui.add_space(8.0);
            ui.separator();

            let mut remove_idx: Option<usize> = None;
            egui::ScrollArea::vertical().max_height(260.0).show(ui, |ui| {
                if self.rows.is_empty() {
                    ui.label("No entries yet — add one above.");
                }
                for (idx, (c1, c2)) in self.rows.iter_mut().enumerate() {
                    ui.horizontal(|ui| {
                        ui.add(egui::TextEdit::singleline(c1).desired_width(180.0));
                        ui.add(egui::TextEdit::singleline(c2).desired_width(190.0));
                        if ui.button("×").clicked() {
                            remove_idx = Some(idx);
                        }
                    });
                }
            });
            if let Some(idx) = remove_idx {
                self.rows.remove(idx);
                self.status = match (self.on_save)(&self.rows) {
                    Ok(msg) => msg,
                    Err(e) => format!("Error: {e}"),
                };
            }

            ui.add_space(8.0);
            ui.horizontal(|ui| {
                ui.label(&self.status);
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button("Save").clicked() {
                        self.rows.retain(|(a, _)| !a.trim().is_empty());
                        self.status = match (self.on_save)(&self.rows) {
                            Ok(msg) => msg,
                            Err(e) => format!("Error: {e}"),
                        };
                    }
                });
            });
        });
    }
}

pub fn run_dictionary_window() -> i32 {
    let env = load_env_map();
    let dict = Dictionary::load_default();
    let mut rows: Vec<(String, String)> = Vec::new();
    for w in &dict.words {
        rows.push((w.clone(), String::new()));
    }
    for c in &dict.corrections {
        rows.push((c.from.clone(), c.to.clone()));
    }
    let light = is_light_theme(&env);
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Keryx Personal Dictionary")
            .with_inner_size([500.0, 400.0]),
        ..Default::default()
    };
    match eframe::run_native(
        "Keryx Personal Dictionary",
        options,
        Box::new(move |cc| {
            apply_keryx_theme(&cc.egui_ctx, light);
            Ok(Box::new(TableEditorApp {
                light,
                col1_label: "WORD / MISHEARD".into(),
                col1_hint: "e.g. Kubernetes or kerix".into(),
                col2_label: "CORRECTION (OPTIONAL)".into(),
                col2_hint: "e.g. Keryx".into(),
                add_c1: String::new(),
                add_c2: String::new(),
                rows,
                status: String::new(),
                on_save: Box::new(|entries| {
                    let mut next = Dictionary::default();
                    for (w, corr) in entries {
                        let c1 = w.trim();
                        let c2 = corr.trim();
                        if c1.is_empty() {
                            continue;
                        }
                        if c2.is_empty() {
                            next.add_word(c1);
                        } else {
                            next.add_correction(c1, c2);
                        }
                    }
                    next.save_default()?;
                    Ok(format!(
                        "✓ Saved {} words, {} corrections",
                        next.words.len(),
                        next.corrections.len()
                    ))
                }),
            }))
        }),
    ) {
        Ok(()) => 0,
        Err(e) => {
            eprintln!("[dict-ui] Failed to open window: {e}");
            1
        }
    }
}

pub fn run_snippets_window() -> i32 {
    let env = load_env_map();
    let snips = Snippets::load_default();
    let rows: Vec<(String, String)> = snips
        .snippets
        .iter()
        .map(|s| (s.trigger.clone(), s.expansion.replace('\n', "\\n")))
        .collect();
    let light = is_light_theme(&env);
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Keryx Voice Snippets")
            .with_inner_size([500.0, 400.0]),
        ..Default::default()
    };
    match eframe::run_native(
        "Keryx Voice Snippets",
        options,
        Box::new(move |cc| {
            apply_keryx_theme(&cc.egui_ctx, light);
            Ok(Box::new(TableEditorApp {
                light,
                col1_label: "SPOKEN CUE".into(),
                col1_hint: "e.g. my email".into(),
                col2_label: "TEXT TO PASTE".into(),
                col2_hint: "e.g. you@example.com".into(),
                add_c1: String::new(),
                add_c2: String::new(),
                rows,
                status: String::new(),
                on_save: Box::new(|entries| {
                    let mut next = Snippets::default();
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
                }),
            }))
        }),
    ) {
        Ok(()) => 0,
        Err(e) => {
            eprintln!("[snippets-ui] Failed to open window: {e}");
            1
        }
    }
}

// ── Linux Floating Pill HUD (`keryx --hud-linux`) ────────────────────────────

#[cfg(target_os = "linux")]
pub fn run_linux_hud() -> i32 {
    use parking_lot::Mutex;
    use std::io::BufRead;
    use std::sync::Arc;

    struct PillState {
        visible: bool,
        text: String,
        level: f32,
        quit: bool,
    }

    let state = Arc::new(Mutex::new(PillState {
        visible: false,
        text: "Listening...".into(),
        level: 0.15,
        quit: false,
    }));

    let reader_state = state.clone();
    std::thread::spawn(move || {
        let stdin = std::io::stdin();
        for line in stdin.lock().lines().map_while(Result::ok) {
            let mut s = reader_state.lock();
            if let Some(t) = line.strip_prefix("SHOW ") {
                s.text = t.to_string();
                s.visible = true;
            } else if let Some(t) = line.strip_prefix("TEXT ") {
                s.text = t.to_string();
            } else if let Some(v) = line.strip_prefix("LVL ") {
                if let Ok(lvl) = v.trim().parse::<f32>() {
                    s.level = lvl.clamp(0.05, 1.0);
                }
            } else if line == "HIDE" {
                s.visible = false;
            } else if line == "QUIT" {
                s.quit = true;
                break;
            }
        }
        reader_state.lock().quit = true;
    });

    struct PillApp {
        state: Arc<Mutex<PillState>>,
        light: bool,
    }

    impl eframe::App for PillApp {
        fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
            [0.0, 0.0, 0.0, 0.0]
        }

        fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
            let (visible, text, level, quit) = {
                let s = self.state.lock();
                (s.visible, s.text.clone(), s.level, s.quit)
            };
            if quit {
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                return;
            }
            ctx.send_viewport_cmd(egui::ViewportCommand::Visible(visible));
            if !visible {
                ctx.request_repaint_after(std::time::Duration::from_millis(80));
                return;
            }

            let frame = egui::Frame::none()
                .fill(egui::Color32::BLACK)
                .rounding(egui::Rounding::same(18.0))
                .inner_margin(egui::Margin::symmetric(14.0, 7.0));

            egui::CentralPanel::default().frame(frame).show(ctx, |ui| {
                if ui.interact(ui.max_rect(), ui.id().with("drag"), egui::Sense::drag()).dragged() {
                    ctx.send_viewport_cmd(egui::ViewportCommand::StartDrag);
                }
                ui.horizontal_centered(|ui| {
                    // 4 equalizer bars: blue in Dark mode, pink+ivory in Light mode
                    let colors = if self.light {
                        [
                            egui::Color32::from_rgb(155, 93, 229),  // #9B5DE5 rich lilac
                            egui::Color32::from_rgb(192, 132, 252), // #C084FC bright lilac
                            egui::Color32::from_rgb(224, 179, 255), // #E0B3FF pastel lilac
                            egui::Color32::from_rgb(245, 230, 255), // #F5E6FF soft highlight
                        ]
                    } else {
                        [
                            egui::Color32::from_rgb(37, 99, 235),
                            egui::Color32::from_rgb(59, 130, 246),
                            egui::Color32::from_rgb(96, 165, 250),
                            egui::Color32::from_rgb(147, 197, 253),
                        ]
                    };
                    let mults = [0.70_f32, 1.15, 1.0, 0.65];
                    for i in 0..4 {
                        let h = (4.0 + 12.0 * level * mults[i]).clamp(4.0, 16.0);
                        let (rect, _) = ui.allocate_exact_size(egui::vec2(3.0, 16.0), egui::Sense::hover());
                        let bar = egui::Rect::from_center_size(rect.center(), egui::vec2(3.0, h));
                        ui.painter().rect_filled(bar, egui::Rounding::same(1.5), colors[i]);
                    }
                    ui.add_space(6.0);
                    ui.label(egui::RichText::new(text).color(egui::Color32::WHITE).size(12.5));
                });
            });
            ctx.request_repaint_after(std::time::Duration::from_millis(33));
        }
    }

    let light = is_light_theme(&load_env_map());
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Keryx HUD")
            .with_inner_size([210.0, 36.0])
            .with_decorations(false)
            .with_transparent(true)
            .with_always_on_top()
            .with_visible(false)
            .with_taskbar(false),
        ..Default::default()
    };
    match eframe::run_native(
        "Keryx HUD",
        options,
        Box::new(move |_cc| Ok(Box::new(PillApp { state, light }))),
    ) {
        Ok(()) => 0,
        Err(e) => {
            eprintln!("[linux-hud] Unavailable (falling back to notifications): {e}");
            1
        }
    }
}
