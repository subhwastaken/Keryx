//! Personal dictionary: custom words, learned corrections and voice commands.
//!
//! Stored as JSON at `~/.config/keryx/dictionary.json`.

use crate::paths;
use crate::text_util::{
    clean_term, normalize_cue, replace_whole_word_ci, split_once_ci, strip_prefix_ci,
    strip_suffix_ci,
};
use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Correction {
    pub from: String,
    pub to: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
pub struct Dictionary {
    #[serde(default)]
    pub words: Vec<String>,
    #[serde(default)]
    pub corrections: Vec<Correction>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VoiceDictionaryCommand {
    AddWord(String),
    RemoveWord(String),
    AddCorrection { wrong: String, right: String },
}

impl Dictionary {
    pub fn load(path: &Path) -> Self {
        match std::fs::read_to_string(path) {
            Ok(content) => match serde_json::from_str::<Dictionary>(&content) {
                Ok(dict) => dict,
                Err(e) => {
                    eprintln!(
                        "[dictionary] Could not parse {} ({e}). Using an empty dictionary.",
                        path.display()
                    );
                    Dictionary::default()
                }
            },
            Err(_) => Dictionary::default(),
        }
    }

    pub fn save(&self, path: &Path) -> Result<(), String> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)
                .map_err(|e| format!("Failed to create {}: {e}", parent.display()))?;
        }
        let json = serde_json::to_string_pretty(self).map_err(|e| e.to_string())?;
        std::fs::write(path, format!("{json}\n"))
            .map_err(|e| format!("Failed to write {}: {e}", path.display()))
    }

    pub fn load_default() -> Self {
        Self::load(&paths::dictionary_path())
    }

    pub fn save_default(&self) -> Result<(), String> {
        self.save(&paths::dictionary_path())
    }

    pub fn is_empty(&self) -> bool {
        self.words.is_empty() && self.corrections.is_empty()
    }

    /// Adds a word. Returns `false` when it already exists (case-insensitive).
    pub fn add_word(&mut self, word: &str) -> bool {
        let word = clean_term(word);
        if word.is_empty() {
            return false;
        }
        if self
            .words
            .iter()
            .any(|existing| existing.to_lowercase() == word.to_lowercase())
        {
            return false;
        }
        self.words.push(word);
        true
    }

    /// Removes a dictionary word and any corrections that point to it.
    /// Returns `true` when something was removed.
    pub fn remove_word(&mut self, word: &str) -> bool {
        let target = normalize_cue(word);
        if target.is_empty() {
            return false;
        }
        let before = self.words.len() + self.corrections.len();
        self.words
            .retain(|existing| existing.to_lowercase() != target);
        self.corrections
            .retain(|c| c.to.to_lowercase() != target && c.from.to_lowercase() != target);
        before != self.words.len() + self.corrections.len()
    }

    /// Saves a correction (what was misheard -> what should be written).
    /// Also stores the right-hand side as a dictionary word so the LLM keeps it.
    /// Returns `false` for empty or identical terms.
    pub fn add_correction(&mut self, wrong: &str, right: &str) -> bool {
        let wrong = clean_term(wrong);
        let right = clean_term(right);
        if wrong.is_empty() || right.is_empty() || wrong.to_lowercase() == right.to_lowercase() {
            return false;
        }

        if let Some(existing) = self
            .corrections
            .iter_mut()
            .find(|c| c.from.to_lowercase() == wrong.to_lowercase())
        {
            existing.to = right.clone();
        } else {
            self.corrections.push(Correction {
                from: wrong,
                to: right.clone(),
            });
        }
        self.add_word(&right);
        true
    }

    /// Applies saved corrections and generic phonetic/fuzzy matching for dictionary words.
    pub fn apply(&self, text: &str) -> String {
        let mut out = text.to_string();

        // 1. Exact whole-word corrections (longest first)
        if !self.corrections.is_empty() {
            let mut corrections: Vec<&Correction> = self.corrections.iter().collect();
            corrections.sort_by(|a, b| b.from.chars().count().cmp(&a.from.chars().count()));
            for correction in corrections {
                out = replace_whole_word_ci(&out, &correction.from, &correction.to);
            }
        }

        // 2. Generic phonetic/fuzzy matching for single-token dictionary words (4+ ASCII letters)
        let fuzzy_words: Vec<&str> = self
            .words
            .iter()
            .map(String::as_str)
            .filter(|w| !w.contains(' ') && w.chars().count() >= 4 && w.chars().all(|c| c.is_ascii_alphabetic()))
            .collect();
        if !fuzzy_words.is_empty() {
            out = apply_fuzzy_words(&out, &fuzzy_words);
        }

        out
    }

    /// Prompt fragment that tells the cleanup model which words to keep exact.
    pub fn prompt_fragment(&self) -> Option<String> {
        let mut parts: Vec<String> = Vec::new();
        if !self.words.is_empty() {
            let words: Vec<&str> = self.words.iter().take(80).map(String::as_str).collect();
            parts.push(format!(
                "Always spell these user dictionary terms exactly as written: {}.",
                words.join(", ")
            ));
        }
        if !self.corrections.is_empty() {
            let pairs: Vec<String> = self
                .corrections
                .iter()
                .take(40)
                .map(|c| format!("{} -> {}", c.from, c.to))
                .collect();
            parts.push(format!(
                "Replace these commonly misheard terms: {}.",
                pairs.join("; ")
            ));
        }
        if parts.is_empty() {
            None
        } else {
            Some(parts.join(" "))
        }
    }
}

/// Parses explicit spoken dictionary commands.
///
/// The phrases are intentionally strict so normal dictation ("remember to call mom")
/// is never swallowed as a command.
pub fn parse_voice_command(input: &str) -> Option<VoiceDictionaryCommand> {
    let cleaned = input
        .trim()
        .trim_end_matches(|c: char| matches!(c, '.' | '!' | '?' | ',' | ';' | ':'))
        .trim();
    if cleaned.is_empty() {
        return None;
    }

    let dictionary_suffixes = [
        " in my dictionary",
        " in the dictionary",
        " in dictionary",
    ];
    let add_suffixes = [
        " to my dictionary",
        " to the dictionary",
        " to dictionary",
    ];
    let remove_suffixes = [
        " from my dictionary",
        " from the dictionary",
        " from dictionary",
    ];
    let term_prefixes = [
        "the word ",
        "the name ",
        "the term ",
        "the spelling ",
    ];

    // "add <term> to my dictionary" (also matches common Whisper mishearings like "I had <term> to my dictionary")
    if let Some(prefix) = strip_prefix_ci(cleaned, &["add ", "save ", "i had ", "had ", "i add ", "at ", "put "]) {
        let term = strip_suffix_ci(prefix, &add_suffixes)?;
        let term = strip_prefix_ci(term, &term_prefixes).unwrap_or(term);
        let term = clean_term(term);
        return (!term.is_empty()).then_some(VoiceDictionaryCommand::AddWord(term));
    }

    // "remember the word <term>"
    if let Some(rest) = strip_prefix_ci(cleaned, &["remember "]) {
        let term = strip_prefix_ci(rest, &term_prefixes)?;
        let term = clean_term(term);
        return (!term.is_empty()).then_some(VoiceDictionaryCommand::AddWord(term));
    }

    // "remove <term> from my dictionary"
    if let Some(prefix) = strip_prefix_ci(cleaned, &["remove ", "delete "]) {
        let term = strip_suffix_ci(prefix, &remove_suffixes)?;
        let term = strip_prefix_ci(term, &term_prefixes).unwrap_or(term);
        let term = clean_term(term);
        return (!term.is_empty()).then_some(VoiceDictionaryCommand::RemoveWord(term));
    }

    // "forget the word <term>"
    if let Some(rest) = strip_prefix_ci(cleaned, &["forget "]) {
        let term = strip_prefix_ci(rest, &term_prefixes)?;
        let term = clean_term(term);
        return (!term.is_empty()).then_some(VoiceDictionaryCommand::RemoveWord(term));
    }

    // "correct <wrong> to <right> [in my dictionary]"
    // "change <wrong> to <right> [in my dictionary]"
    // "replace <wrong> with <right> [in my dictionary]"
    if let Some(rest) = strip_prefix_ci(cleaned, &["correct ", "change ", "replace "]) {
        let without_suffix =
            strip_suffix_ci(rest, &dictionary_suffixes).unwrap_or(rest);
        let body = strip_prefix_ci(without_suffix, &term_prefixes).unwrap_or(without_suffix);

        let separator = if cleaned.to_lowercase().starts_with("replace ") {
            " with "
        } else {
            " to "
        };
        let (wrong, right) = split_once_ci(body, separator)?;
        let wrong = clean_term(wrong);
        let right = clean_term(right);
        if wrong.is_empty() || right.is_empty() || wrong.to_lowercase() == right.to_lowercase() {
            return None;
        }
        return Some(VoiceDictionaryCommand::AddCorrection { wrong, right });
    }

    None
}

/// Detects a single-word manual correction made by the user shortly after Keryx pasted text.
/// Strict by design: only triggers when the surrounding words match verbatim and exactly one
/// non-trivial word (>= 3 letters, reasonably close in spelling/sound) changed.
pub fn detect_single_word_correction(pasted: &str, current_field: &str) -> Option<(String, String)> {
    fn strip_punct(w: &str) -> &str {
        w.trim_matches(|c: char| !c.is_alphanumeric())
    }
    let pasted_words: Vec<&str> = pasted.split_whitespace().collect();
    let field_words: Vec<&str> = current_field.split_whitespace().collect();

    if pasted_words.len() < 2 || field_words.len() < pasted_words.len() {
        return None;
    }

    for start in 0..=(field_words.len() - pasted_words.len()) {
        let mut diffs = Vec::new();
        for (idx, &pw) in pasted_words.iter().enumerate() {
            let fw = field_words[start + idx];
            if strip_punct(pw).to_lowercase() != strip_punct(fw).to_lowercase() {
                diffs.push((strip_punct(pw), strip_punct(fw)));
                if diffs.len() > 1 {
                    break;
                }
            }
        }
        if diffs.len() == 1 {
            let (wrong, right) = diffs[0];
            let wrong_ok = wrong.len() >= 3 && wrong.chars().all(|c| c.is_ascii_alphabetic());
            let right_ok = right.len() >= 3 && right.chars().all(|c| c.is_ascii_alphabetic());
            if !wrong_ok || !right_ok {
                continue;
            }
            const STOPWORDS: &[&str] = &[
                "the", "and", "for", "are", "but", "not", "you", "all", "can", "had",
                "her", "was", "one", "our", "out", "has", "his", "how", "its", "may",
                "new", "now", "old", "see", "two", "way", "who", "did", "get", "let",
                "put", "say", "she", "too", "use", "this", "that", "with", "from", "have",
            ];
            let wl = wrong.to_lowercase();
            let rl = right.to_lowercase();
            if wl == rl || STOPWORDS.contains(&wl.as_str()) || STOPWORDS.contains(&rl.as_str()) {
                continue;
            }
            let dist = edit_distance(&wl, &rl);
            let max_allowed = right.len().max(wrong.len()).min(5).max(3);
            if dist <= max_allowed {
                return Some((wrong.to_string(), right.to_string()));
            }
        }
    }

    None
}

/// Generic consonant sound skeleton so misheard words match any dictionary entry without hardcoding.
fn phonetic_key(word: &str) -> String {
    let mut s = word.to_lowercase();
    for (from, to) in [
        ("ph", "f"),
        ("sh", "s"),
        ("ch", "s"),
        ("bh", "b"),
        ("kh", "k"),
        ("gh", "g"),
        ("th", "t"),
        ("dh", "d"),
        ("x", "ks"),
        ("qu", "k"),
    ] {
        s = s.replace(from, to);
    }

    let mut out = String::with_capacity(s.len());
    let mut last: Option<char> = None;
    for ch in s.chars() {
        let mapped = match ch {
            'a' | 'e' | 'i' | 'o' | 'u' | 'y' | 'h' | 'w' => continue,
            'c' | 'q' | 'g' => 'k',
            'v' => 'b',
            'z' => 's',
            'p' | 'f' => 'p',
            c if c.is_ascii_alphabetic() => c,
            _ => continue,
        };
        if last != Some(mapped) {
            out.push(mapped);
            last = Some(mapped);
        }
    }
    out
}

fn edit_distance(a: &str, b: &str) -> usize {
    let a: Vec<char> = a.chars().collect();
    let b: Vec<char> = b.chars().collect();
    let mut dp: Vec<usize> = (0..=b.len()).collect();
    for (i, &ca) in a.iter().enumerate() {
        let mut prev = dp[0];
        dp[0] = i + 1;
        for (j, &cb) in b.iter().enumerate() {
            let temp = dp[j + 1];
            let cost = if ca == cb { 0 } else { 1 };
            dp[j + 1] = (dp[j + 1] + 1).min(dp[j] + 1).min(prev + cost);
            prev = temp;
        }
    }
    dp[b.len()]
}

fn apply_fuzzy_words(text: &str, words: &[&str]) -> String {
    let prepared: Vec<(&str, String, String, usize)> = words
        .iter()
        .map(|&w| {
            let lower = w.to_lowercase();
            let key = phonetic_key(&lower);
            let len = lower.chars().count();
            (w, lower, key, len)
        })
        .collect();

    let mut out = String::with_capacity(text.len());
    let chars: Vec<char> = text.chars().collect();
    let mut i = 0;

    while i < chars.len() {
        if !chars[i].is_ascii_alphabetic() {
            out.push(chars[i]);
            i += 1;
            continue;
        }

        let start = i;
        while i < chars.len() && chars[i].is_ascii_alphabetic() {
            i += 1;
        }
        // Skip tokens inside emails, URLs, file paths, or snake_case identifiers
        let prev_is_ident = start > 0 && matches!(chars[start - 1], '@' | '/' | '_' | '.' | ':');
        let next_is_ident = i < chars.len() && matches!(chars[i], '@' | '/' | '_' | ':');
        let token: String = chars[start..i].iter().collect();

        if prev_is_ident || next_is_ident || token.len() < 4 {
            out.push_str(&token);
            continue;
        }

        let token_lower = token.to_lowercase();
        let token_key = phonetic_key(&token_lower);
        let token_len = token_lower.chars().count();

        let mut best: Option<(&str, usize)> = None;
        for &(orig, ref w_lower, ref w_key, w_len) in &prepared {
            if token_lower == *w_lower {
                best = Some((orig, 0));
                break;
            }
            if token_len.abs_diff(w_len) > 2 {
                continue;
            }
            let tok_first = token_key.chars().next();
            let w_first = w_key.chars().next();
            if tok_first.is_some() && w_first.is_some() && tok_first != w_first {
                continue;
            }

            let dist = edit_distance(&token_lower, w_lower);
            let max_dist = match w_len {
                0..=5 => 1,
                6..=8 => 2,
                _ => 3,
            };
            let key_dist = edit_distance(&token_key, w_key);
            let exact_key_match = !token_key.is_empty() && token_key == *w_key && dist <= max_dist + 1;
            // Generic rule: allow 1 consonant difference when both skeletons have 3+ consonants
            // (handles dropped/swapped middle sounds like w/bh/h in any user's word).
            let close_key_match = !token_key.is_empty()
                && w_key.len() >= 3
                && token_key.len() >= 3
                && key_dist <= 1
                && dist <= max_dist + 3;

            if dist <= max_dist || exact_key_match || close_key_match {
                let is_better = match best {
                    None => true,
                    Some((_, best_d)) => dist < best_d,
                };
                if is_better {
                    best = Some((orig, dist));
                }
            }
        }

        if let Some((replacement, _)) = best {
            out.push_str(replacement);
        } else {
            out.push_str(&token);
        }
    }

    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    fn temp_dict_path() -> (tempfile::TempDir, std::path::PathBuf) {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("nested").join("dictionary.json");
        (dir, path)
    }

    #[test]
    fn adds_and_persists_words_and_corrections() {
        let (_dir, path) = temp_dict_path();
        let mut dict = Dictionary::default();
        assert!(dict.add_word("Keryx"));
        assert!(!dict.add_word("keryx"));
        assert!(dict.add_correction("kerix", "Keryx"));
        assert!(dict.add_correction("cuber netties", "Kubernetes"));
        assert!(!dict.add_correction("same", "SAME"));
        dict.save(&path).unwrap();

        let loaded = Dictionary::load(&path);
        assert_eq!(loaded, dict);
        assert!(loaded.words.contains(&"Keryx".to_string()));
        assert!(loaded.words.contains(&"Kubernetes".to_string()));
        assert_eq!(loaded.corrections.len(), 2);
    }

    #[test]
    fn apply_uses_longest_whole_word_corrections() {
        let mut dict = Dictionary::default();
        dict.add_correction("cuber netties", "Kubernetes");
        dict.add_correction("kerix", "Keryx");
        assert_eq!(
            dict.apply("Deploy kerix and cuber netties today"),
            "Deploy Keryx and Kubernetes today"
        );
        assert_eq!(dict.apply("kerixfoo stays untouched"), "kerixfoo stays untouched");
    }

    #[test]
    fn fuzzy_dictionary_matches_generically_without_false_positives() {
        let mut dict = Dictionary::default();
        dict.add_word("Subharup");
        dict.add_word("Keryx");
        dict.add_word("Kubernetes");

        assert_eq!(dict.apply("My name is Shavaru."), "My name is Subharup.");
        assert_eq!(dict.apply("My name is Shabaru."), "My name is Subharup.");
        assert_eq!(dict.apply("My name is Shabaro."), "My name is Subharup.");
        assert_eq!(dict.apply("My name is Swarup."), "My name is Subharup.");
        assert_eq!(dict.apply("My name is subarup"), "My name is Subharup");
        assert_eq!(dict.apply("Open Garyx please"), "Open Keryx please");
        assert_eq!(dict.apply("Delete carex now"), "Delete Keryx now");
        assert_eq!(dict.apply("Deploy Kubernetis cluster"), "Deploy Kubernetes cluster");

        // Must NOT touch unrelated words or emails/URLs
        assert_eq!(dict.apply("character."), "character.");
        assert_eq!(dict.apply("I went to school yesterday"), "I went to school yesterday");
        assert_eq!(dict.apply("share the link"), "share the link");
        assert_eq!(dict.apply("mail shabaru@gmail.com"), "mail shabaru@gmail.com");
    }

    #[test]
    fn detects_only_single_word_manual_corrections() {
        assert_eq!(
            detect_single_word_correction(
                "My name is Shabaro.",
                "Hello. My name is Subharup. Nice to meet you."
            ),
            Some(("Shabaro".into(), "Subharup".into()))
        );
        // Two words changed -> must NOT learn
        assert!(detect_single_word_correction(
            "My name is Shabaro today",
            "My name is Subharup tomorrow"
        )
        .is_none());
        // Completely unrelated word -> must NOT learn
        assert!(detect_single_word_correction(
            "We should ship monday",
            "We should ship elephant"
        )
        .is_none());
        // Stopwords / tiny words -> must NOT learn
        assert!(detect_single_word_correction(
            "Open the file",
            "Open and file"
        )
        .is_none());
        // No change -> must NOT learn
        assert!(detect_single_word_correction(
            "My name is Subharup",
            "My name is Subharup"
        )
        .is_none());
        // Multi-word split -> intentionally ignored (single-word-only)
        assert!(detect_single_word_correction(
            "Let's take La Menia Mall today.",
            "Let's take Lamine Yamal today."
        )
        .is_none());
    }

    #[test]
    fn remove_word_removes_related_corrections() {
        let mut dict = Dictionary::default();
        dict.add_correction("kerix", "Keryx");
        assert!(dict.remove_word("keryx"));
        assert!(dict.is_empty());
        assert!(!dict.remove_word("keryx"));
    }

    #[test]
    fn prompt_fragment_lists_words_and_corrections() {
        let mut dict = Dictionary::default();
        assert!(dict.prompt_fragment().is_none());
        dict.add_word("Keryx");
        dict.add_correction("kerix", "Keryx");
        let fragment = dict.prompt_fragment().unwrap();
        assert!(fragment.contains("Keryx"));
        assert!(fragment.contains("kerix -> Keryx"));
    }

    #[test]
    fn parses_strict_voice_commands() {
        assert_eq!(
            parse_voice_command("Remember the word Keryx."),
            Some(VoiceDictionaryCommand::AddWord("Keryx".into()))
        );
        assert_eq!(
            parse_voice_command("add Kubernetes to my dictionary"),
            Some(VoiceDictionaryCommand::AddWord("Kubernetes".into()))
        );
        assert_eq!(
            parse_voice_command("I had Kubernetes to my dictionary."),
            Some(VoiceDictionaryCommand::AddWord("Kubernetes".into()))
        );
        assert_eq!(
            parse_voice_command("correct cuber netties to Kubernetes in my dictionary"),
            Some(VoiceDictionaryCommand::AddCorrection {
                wrong: "cuber netties".into(),
                right: "Kubernetes".into()
            })
        );
        assert_eq!(
            parse_voice_command("Replace my email with me@example.com in my dictionary."),
            Some(VoiceDictionaryCommand::AddCorrection {
                wrong: "my email".into(),
                right: "me@example.com".into()
            })
        );
        assert_eq!(
            parse_voice_command("forget the word Keryx"),
            Some(VoiceDictionaryCommand::RemoveWord("Keryx".into()))
        );
        assert_eq!(
            parse_voice_command("remove Keryx from my dictionary"),
            Some(VoiceDictionaryCommand::RemoveWord("Keryx".into()))
        );
    }

    #[test]
    fn normal_dictation_is_not_a_voice_command() {
        assert!(parse_voice_command("remember to buy milk on the way home").is_none());
        assert!(parse_voice_command("correct me if I am wrong").is_none());
        assert!(parse_voice_command("add milk to the shopping list").is_none());
        assert!(parse_voice_command("forget it").is_none());
    }

    #[test]
    fn invalid_json_falls_back_to_empty_dictionary() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("dictionary.json");
        let mut f = std::fs::File::create(&path).unwrap();
        write!(f, "not json").unwrap();
        assert_eq!(Dictionary::load(&path), Dictionary::default());
    }
}
