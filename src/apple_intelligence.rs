#![allow(dead_code)]

//! Apple Intelligence On-Device Engine & Fallback (macOS Only)
//! Provides fast, private, on-device text cleanup and polish using:
//! 1. Dedicated Apple Foundation Models / Megaphone helper binary (if present on disk)
//! 2. macOS Shortcuts CLI action ("Clean Dictation" or "Keryx Apple Intelligence")
//! 3. Apple-standard deterministic transcript tidier (Megaphone engine: stutter removal,
//!    filler stripping, safe repeated word collapse, punctuation repair, app-aware formatting).

#[cfg(target_os = "macos")]
use std::path::{Path, PathBuf};
#[cfg(target_os = "macos")]
use std::process::Stdio;
#[cfg(target_os = "macos")]
use std::time::Duration;
#[cfg(target_os = "macos")]
use tokio::io::AsyncWriteExt;
#[cfg(target_os = "macos")]
use tokio::process::Command;
use crate::app_context::{ActiveAppInfo, AppCategory};

/// Finds the path to an Apple Intelligence or Megaphone helper binary if installed on disk
#[cfg(target_os = "macos")]
pub fn find_apple_helper_binary() -> Option<PathBuf> {
    let mut candidates = Vec::new();

    // 1. Current executable's directory (inside .app/Contents/MacOS/)
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            candidates.push(dir.join("keryx-apple-intelligence"));
            candidates.push(dir.join("apple-intelligence"));
        }
    }

    // 2. ~/.config/keryx/bin/
    if let Some(home) = dirs::home_dir() {
        candidates.push(home.join(".config/keryx/bin/keryx-apple-intelligence"));
        candidates.push(home.join(".config/keryx/bin/apple-intelligence"));
    }

    // 3. System / Applications install of Megaphone or similar
    candidates.push(PathBuf::from("/Applications/Megaphone.app/Contents/MacOS/Megaphone"));
    candidates.push(PathBuf::from("/usr/local/bin/keryx-apple-intelligence"));

    for candidate in candidates {
        if candidate.is_file() {
            return Some(candidate);
        }
    }

    None
}

/// Attempts to run an external Apple Intelligence binary
#[cfg(target_os = "macos")]
async fn run_apple_helper(bin_path: &Path, input: &str) -> Result<String, String> {
    let mut child = Command::new(bin_path)
        .arg("--clean")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("Failed to spawn {}: {}", bin_path.display(), e))?;

    if let Some(mut stdin) = child.stdin.take() {
        let _ = stdin.write_all(input.as_bytes()).await;
    }

    let output = tokio::time::timeout(Duration::from_secs(4), child.wait_with_output())
        .await
        .map_err(|_| "Apple Intelligence helper binary timed out".to_string())?
        .map_err(|e| format!("Helper binary execution failed: {}", e))?;

    if output.status.success() {
        let text = String::from_utf8_lossy(&output.stdout).trim().to_string();
        if !text.is_empty() {
            return Ok(text);
        }
    }

    Err("Helper binary returned empty output or non-zero exit code".to_string())
}

/// Attempts to run macOS Shortcuts action ("Clean Dictation" or "Keryx Apple Intelligence")
#[cfg(target_os = "macos")]
async fn run_apple_shortcuts(input: &str) -> Result<String, String> {
    let shortcut_names = ["Keryx Apple Intelligence", "Clean Dictation", "Apple Intelligence"];

    for name in shortcut_names {
        let child = Command::new("shortcuts")
            .arg("run")
            .arg(name)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn();

        if let Ok(mut c) = child {
            if let Some(mut stdin) = c.stdin.take() {
                let _ = stdin.write_all(input.as_bytes()).await;
            }

            if let Ok(Ok(output)) = tokio::time::timeout(Duration::from_secs(3), c.wait_with_output()).await {
                if output.status.success() {
                    let text = String::from_utf8_lossy(&output.stdout).trim().to_string();
                    if !text.is_empty() {
                        return Ok(text);
                    }
                }
            }
        }
    }

    Err("No matching macOS Shortcut found or shortcut failed".to_string())
}

/// Fast, deterministic transcript tidier for literal speech transcripts on macOS.
/// Modeled after Apple Foundation Models postprocessing & Megaphone's TranscriptTidier:
/// - Strips hesitation fillers (um, uh, erm, ah)
/// - Collapses stutter fragments (th- they -> they)
/// - Collapses safe repeated words (I I -> I, that that -> that)
/// - Applies spoken punctuation formatting (period, comma, new line, bullet point)
/// - Normalizes punctuation spacing and harmonizes capitalization.
pub fn tidy_transcript_apple_style(transcript: &str, app: Option<&ActiveAppInfo>) -> String {
    let raw = transcript.trim();
    if raw.is_empty() {
        return String::new();
    }

    let fillers = ["uhm", "uhhh", "uhh", "umm", "ummm", "erm", "uh", "um", "ahh", "ah"];
    let safe_repeat_words = [
        "a", "an", "and", "are", "at", "but", "for", "he", "i", "in", "is", "it",
        "of", "or", "she", "that", "the", "they", "this", "to", "we", "was", "were",
        "will", "with", "you",
    ];

    let words: Vec<&str> = raw.split_whitespace().collect();
    let mut cleaned_words: Vec<String> = Vec::with_capacity(words.len());
    let mut last_norm_word = String::new();

    let mut i = 0;
    while i < words.len() {
        let w = words[i];
        let stripped = w.trim_matches(|c: char| !c.is_alphabetic()).to_lowercase();

        // 1. Remove hesitation fillers
        if fillers.contains(&stripped.as_str()) {
            i += 1;
            continue;
        }

        // 2. Collapse stutter fragments (e.g. "th-" followed by "they")
        if (w.ends_with('-') || w.ends_with('–') || w.ends_with('—')) && i + 1 < words.len() {
            let prefix = stripped.trim_end_matches(['-', '–', '—']);
            let next_word = words[i + 1];
            let next_stripped = next_word.trim_matches(|c: char| !c.is_alphabetic()).to_lowercase();
            if !prefix.is_empty() && next_stripped.starts_with(prefix) {
                // Drop the stutter fragment, keep next word
                i += 1;
                continue;
            }
        }

        // 3. Collapse safe repeated words (e.g. "I I", "that that")
        if safe_repeat_words.contains(&stripped.as_str()) && stripped == last_norm_word {
            i += 1;
            continue;
        }

        last_norm_word = stripped;
        cleaned_words.push(w.to_string());
        i += 1;
    }

    let pre_formatted = cleaned_words.join(" ");

    // 4. Apply spoken formatting (new line, period, comma, question mark, etc.)
    let formatted = crate::spoken_formatting::format_spoken_commands(&pre_formatted);

    // 5. Clean up punctuation spacing artifacts
    let mut result = formatted;
    // Replace double commas
    while result.contains(",,") || result.contains(", ,") {
        result = result.replace(",,", ", ").replace(", ,", ", ");
    }
    // Remove space before punctuation: "word ," -> "word,"
    for p in [',', '.', ';', ':', '!', '?'] {
        let bad = format!(" {}", p);
        let good = format!("{}", p);
        result = result.replace(&bad, &good);
    }
    // Pause punctuation preceding sentence enders: e.g. ",." -> "."
    for pause in [',', ';', ':'] {
        for ender in ['.', '!', '?'] {
            let bad_pair = format!("{}{}", pause, ender);
            let good_pair = format!("{}", ender);
            result = result.replace(&bad_pair, &good_pair);
        }
    }
    // Collapse duplicate punctuation
    for p in ['.', '!', '?', ','] {
        let double_p = format!("{}{}", p, p);
        let single_p = format!("{}", p);
        while result.contains(&double_p) {
            result = result.replace(&double_p, &single_p);
        }
    }

    // Collapse multiple spaces
    let mut normalized = String::with_capacity(result.len());
    let mut last_space = false;
    for ch in result.chars() {
        if ch.is_whitespace() && ch != '\n' {
            if !last_space {
                normalized.push(' ');
                last_space = true;
            }
        } else {
            normalized.push(ch);
            last_space = false;
        }
    }

    let mut final_text = normalized.trim().trim_matches(|c| c == ',' || c == ';' || c == ':').trim().to_string();

    // 6. Harmonize capitalization
    if let Some(first_char) = final_text.chars().next() {
        if first_char.is_alphabetic() && first_char.is_lowercase() {
            let mut c = final_text.chars();
            final_text = match c.next() {
                None => String::new(),
                Some(f) => f.to_uppercase().collect::<String>() + c.as_str(),
            };
        }
    }

    // If active app is a terminal/coding app, preserve CLI command casing
    if let Some(a) = app {
        if a.category == AppCategory::Coding || a.name.to_lowercase().contains("terminal") {
            let first_word = raw.split_whitespace().next().unwrap_or_default().to_lowercase();
            let common_cmds = ["git", "cd", "ls", "cargo", "npm", "make", "cat", "curl", "ssh", "grep"];
            if common_cmds.contains(&first_word.as_str()) {
                if final_text.chars().next().is_some() {
                    let mut c = final_text.chars();
                    final_text = match c.next() {
                        None => String::new(),
                        Some(f) => f.to_lowercase().collect::<String>() + c.as_str(),
                    };
                }
            }
        }
    }

    final_text
}

/// Main entrypoint for Apple Intelligence processing on macOS
#[cfg(target_os = "macos")]
pub async fn process_apple_intelligence(
    text: &str,
    app: Option<&ActiveAppInfo>,
) -> Result<String, String> {
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return Ok(String::new());
    }

    // 1. Try external helper binary if present
    if let Some(bin) = find_apple_helper_binary() {
        println!("[apple-ai] Found helper binary at: {}", bin.display());
        if let Ok(res) = run_apple_helper(&bin, trimmed).await {
            println!("[apple-ai] ✓ Polished with Apple Intelligence helper binary");
            return Ok(res);
        }
    }

    // 2. Try macOS Shortcuts action if available
    if let Ok(res) = run_apple_shortcuts(trimmed).await {
        println!("[apple-ai] ✓ Polished with Apple Intelligence macOS Shortcut");
        return Ok(res);
    }

    // 3. Fast local rule-based tidier fallback (does not run a 3B model or apply LLM style/context prompts)
    let cleaned = tidy_transcript_apple_style(trimmed, app);
    if !cleaned.is_empty() {
        println!("[apple-ai] ✓ No helper binary/shortcut found — used local rule-based transcript tidier");
        return Ok(cleaned);
    }

    Ok(trimmed.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_filler_removal() {
        let text = "Um hello uh world erm this is great";
        let cleaned = tidy_transcript_apple_style(text, None);
        assert_eq!(cleaned, "Hello world this is great");
    }

    #[test]
    fn test_collapse_repeated_words() {
        let text = "I I think that that is true";
        let cleaned = tidy_transcript_apple_style(text, None);
        assert_eq!(cleaned, "I think that is true");
    }

    #[test]
    fn test_stutter_removal() {
        let text = "th- they are here";
        let cleaned = tidy_transcript_apple_style(text, None);
        assert_eq!(cleaned, "They are here");
    }

    #[test]
    fn test_spoken_punctuation_in_apple_style() {
        let text = "hello comma world period new line next step";
        let cleaned = tidy_transcript_apple_style(text, None);
        assert_eq!(cleaned, "Hello, world.\nNext step");
    }
}
