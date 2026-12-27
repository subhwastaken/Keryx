//! Integration tests for the personalization features:
//! personal dictionary, snippets, writing styles, context awareness and whisper mode.

use keryx::app_context::{sanitize_context_text, ActiveAppInfo, AppCategory};
use keryx::config::Config;
use keryx::dictionary::{parse_voice_command, Dictionary, VoiceDictionaryCommand};
use keryx::llm::{build_context_system_prompt, build_context_system_prompt_with, DictationExtras};
use keryx::recorder::{enhance_whisper_audio, high_pass_filter, Recorder};
use keryx::snippets::Snippets;
use keryx::styles::{StyleMode, WritingStyle};
use keryx::vad::compute_rms;

#[test]
fn new_config_defaults_are_safe() {
    let config = Config::default();
    assert_eq!(config.style, StyleMode::Auto);
    assert!(!config.whisper_mode);
    assert!(config.context_awareness);
}

#[test]
fn dictionary_and_snippets_run_after_cleanup() {
    let mut dictionary = Dictionary::default();
    dictionary.add_word("Keryx");
    dictionary.add_correction("kerix", "Keryx");

    let mut snippets = Snippets::default();
    snippets
        .add("my signature", "Best regards,\nAlex")
        .unwrap();

    let cleaned = "Please deploy kerix today and add my signature";
    let after_dictionary = dictionary.apply(cleaned);
    let final_text = snippets.expand_inline(&after_dictionary);

    assert_eq!(
        final_text,
        "Please deploy Keryx today and add Best regards,\nAlex"
    );
}

#[test]
fn prompt_includes_style_dictionary_snippets_and_surrounding_text() {
    let app = ActiveAppInfo {
        name: "Mail".to_string(),
        bundle_id: "com.apple.mail".to_string(),
        category: AppCategory::Email,
    };

    let mut dictionary = Dictionary::default();
    dictionary.add_word("Keryx");
    dictionary.add_correction("kerix", "Keryx");

    let mut snippets = Snippets::default();
    snippets
        .add("my signature", "Best regards, Alex")
        .unwrap();

    let extras = DictationExtras {
        style: StyleMode::Auto.resolve(&app.category),
        dictionary_prompt: dictionary.prompt_fragment(),
        snippet_cues: snippets.prompt_fragment(),
        focused_text: Some("Hi Keryx team, the Kubernetes review is at 3 PM.".to_string()),
    };

    let prompt = build_context_system_prompt_with(&app, &extras);

    assert!(prompt.contains("MINIMUM EDIT DISTANCE"));
    assert!(prompt.contains("WRITING STYLE: Enthusiastic"));
    assert!(prompt.contains("USER DICTIONARY"));
    assert!(prompt.contains("kerix -> Keryx"));
    assert!(prompt.contains("my signature"));
    assert!(prompt.contains("SURROUNDING TEXT"));
    assert!(prompt.contains("Kubernetes review"));

    // Defaults keep the old behavior (no extra sections).
    let plain = build_context_system_prompt_with(&app, &DictationExtras::default());
    assert!(!plain.contains("WRITING STYLE"));
    assert!(!plain.contains("USER DICTIONARY"));
    assert!(!plain.contains("SURROUNDING TEXT"));

    // Backwards-compatible helper still builds the base prompt.
    let legacy = build_context_system_prompt(&app);
    assert!(legacy.contains("MINIMUM EDIT DISTANCE"));
    assert!(legacy.contains("Email Client"));
}

#[test]
fn auto_style_tracks_the_active_app() {
    assert_eq!(
        StyleMode::Auto.resolve(&AppCategory::Notes),
        WritingStyle::Formal
    );
    assert_eq!(
        StyleMode::Auto.resolve(&AppCategory::Chat),
        WritingStyle::Casual
    );
    assert_eq!(
        StyleMode::Auto.resolve(&AppCategory::Email),
        WritingStyle::Enthusiastic
    );

    // A fixed style overrides the per-app choice.
    let fixed = StyleMode::parse("concise").unwrap();
    assert_eq!(fixed.resolve(&AppCategory::Email), WritingStyle::Concise);
}

#[test]
fn dictionary_voice_commands_are_strict_and_actionable() {
    assert_eq!(
        parse_voice_command("remember the word Keryx"),
        Some(VoiceDictionaryCommand::AddWord("Keryx".to_string()))
    );
    assert_eq!(
        parse_voice_command("add Kubernetes to my dictionary"),
        Some(VoiceDictionaryCommand::AddWord("Kubernetes".to_string()))
    );
    assert_eq!(
        parse_voice_command("correct kerix to Keryx in my dictionary"),
        Some(VoiceDictionaryCommand::AddCorrection {
            wrong: "kerix".to_string(),
            right: "Keryx".to_string()
        })
    );
    assert_eq!(
        parse_voice_command("forget the word Keryx"),
        Some(VoiceDictionaryCommand::RemoveWord("Keryx".to_string()))
    );
    assert!(parse_voice_command("remember to buy milk").is_none());
    assert!(parse_voice_command("add milk to the list").is_none());
}

#[test]
fn context_text_is_trimmed_and_limited() {
    assert_eq!(sanitize_context_text("  Hello world  \n", 100).as_deref(), Some("Hello world"));
    assert_eq!(
        sanitize_context_text("abcdefghij", 5).as_deref(),
        Some("abcde…")
    );
    assert_eq!(
        sanitize_context_text("a\0b", 10).as_deref(),
        Some("a b")
    );
    assert!(sanitize_context_text("   \n\t ", 100).is_none());
    assert!(sanitize_context_text("text", 0).is_none());
}

fn sine_wave(freq: f32, amplitude: f32, sample_rate: u32, seconds: f32) -> Vec<f32> {
    let count = (sample_rate as f32 * seconds) as usize;
    (0..count)
        .map(|i| {
            let t = i as f32 / sample_rate as f32;
            (2.0 * std::f32::consts::PI * freq * t).sin() * amplitude
        })
        .collect()
}

#[test]
fn whisper_mode_builder_flag() {
    assert!(!Recorder::new().whisper_mode);
    assert!(Recorder::new().with_whisper_mode(true).whisper_mode);
}

#[test]
fn whisper_mode_boosts_quiet_speech() {
    let sample_rate = 16000;
    let mut quiet = sine_wave(440.0, 0.02, sample_rate, 1.0);
    let before = compute_rms(&quiet);

    enhance_whisper_audio(&mut quiet, sample_rate);

    let after = compute_rms(&quiet);
    let peak = quiet.iter().fold(0.0f32, |max, s| max.max(s.abs()));
    assert!(before < 0.02, "input should be quiet, rms={before}");
    assert!(after > 0.05, "quiet speech should be lifted, rms={after}");
    assert!(after > before * 3.0);
    assert!(peak <= 1.0, "boosted audio must not clip, peak={peak}");
}

#[test]
fn whisper_mode_keeps_loud_speech_and_silence_safe() {
    let sample_rate = 16000;

    let mut loud = sine_wave(440.0, 0.8, sample_rate, 1.0);
    let before = compute_rms(&loud);
    enhance_whisper_audio(&mut loud, sample_rate);
    let after = compute_rms(&loud);
    assert!(
        after >= before * 0.9,
        "loud speech should not be reduced: before={before}, after={after}"
    );
    let peak = loud.iter().fold(0.0f32, |max, s| max.max(s.abs()));
    assert!(peak <= 1.0);

    let mut silence = vec![0.0f32; sample_rate as usize];
    enhance_whisper_audio(&mut silence, sample_rate);
    assert!(compute_rms(&silence) < 1e-6, "silence must stay silent");
}

#[test]
fn high_pass_filter_removes_rumble_but_keeps_speech_band() {
    let sample_rate = 16000;

    let mut low = sine_wave(40.0, 0.5, sample_rate, 1.0);
    let low_before = compute_rms(&low);
    high_pass_filter(&mut low, sample_rate, 120.0);
    let low_after = compute_rms(&low);
    assert!(
        low_after < low_before * 0.5,
        "40 Hz rumble should be reduced: before={low_before}, after={low_after}"
    );

    let mut voice = sine_wave(440.0, 0.5, sample_rate, 1.0);
    let voice_before = compute_rms(&voice);
    high_pass_filter(&mut voice, sample_rate, 120.0);
    let voice_after = compute_rms(&voice);
    assert!(
        voice_after > voice_before * 0.7,
        "440 Hz speech band should pass: before={voice_before}, after={voice_after}"
    );
}
