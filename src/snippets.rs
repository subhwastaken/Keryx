//! Voice snippets: speak a short cue to paste saved text.
//!
//! Stored as JSON at `~/.config/keryx/snippets.json`.

use crate::paths;
use crate::text_util::{normalize_cue, replace_whole_word_ci};
use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Snippet {
    pub trigger: String,
    pub expansion: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
pub struct Snippets {
    #[serde(default)]
    pub snippets: Vec<Snippet>,
}

impl Snippets {
    pub fn load(path: &Path) -> Self {
        match std::fs::read_to_string(path) {
            Ok(content) => match serde_json::from_str::<Snippets>(&content) {
                Ok(snippets) => snippets,
                Err(e) => {
                    eprintln!(
                        "[snippets] Could not parse {} ({e}). Using an empty list.",
                        path.display()
                    );
                    Snippets::default()
                }
            },
            Err(_) => Snippets::default(),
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
        Self::load(&paths::snippets_path())
    }

    pub fn save_default(&self) -> Result<(), String> {
        self.save(&paths::snippets_path())
    }

    pub fn is_empty(&self) -> bool {
        self.snippets.is_empty()
    }

    /// Adds a snippet. Updates the expansion when the trigger already exists.
    /// Returns `true` for a new snippet, `false` when an existing one was updated.
    pub fn add(&mut self, trigger: &str, expansion: &str) -> Result<bool, String> {
        let cue = normalize_cue(trigger);
        let expansion = expansion.trim().to_string();
        if cue.is_empty() {
            return Err("Snippet trigger cannot be empty".to_string());
        }
        if expansion.is_empty() {
            return Err("Snippet text cannot be empty".to_string());
        }

        if let Some(existing) = self
            .snippets
            .iter_mut()
            .find(|s| normalize_cue(&s.trigger) == cue)
        {
            existing.expansion = expansion;
            return Ok(false);
        }

        self.snippets.push(Snippet {
            trigger: cue,
            expansion,
        });
        Ok(true)
    }

    /// Removes a snippet by trigger (case-insensitive).
    pub fn remove(&mut self, trigger: &str) -> bool {
        let cue = normalize_cue(trigger);
        let before = self.snippets.len();
        self.snippets.retain(|s| normalize_cue(&s.trigger) != cue);
        before != self.snippets.len()
    }

    /// Returns the expansion when the whole utterance is exactly a snippet cue.
    pub fn exact_match(&self, text: &str) -> Option<&str> {
        let cue = normalize_cue(text);
        if cue.is_empty() {
            return None;
        }
        self.snippets
            .iter()
            .find(|s| normalize_cue(&s.trigger) == cue)
            .map(|s| s.expansion.as_str())
    }

    /// Replaces every snippet cue found inside finished text.
    /// Longer triggers are replaced first, so "my email signature" wins over "my email".
    pub fn expand_inline(&self, text: &str) -> String {
        if self.snippets.is_empty() || text.is_empty() {
            return text.to_string();
        }
        let mut ordered: Vec<&Snippet> = self.snippets.iter().collect();
        ordered.sort_by(|a, b| b.trigger.chars().count().cmp(&a.trigger.chars().count()));

        let mut out = text.to_string();
        for snippet in ordered {
            out = replace_whole_word_ci(&out, &snippet.trigger, &snippet.expansion);
        }
        out
    }

    /// Prompt fragment that tells the cleanup model to keep snippet cues intact.
    pub fn prompt_fragment(&self) -> Option<String> {
        if self.snippets.is_empty() {
            return None;
        }
        let cues: Vec<&str> = self
            .snippets
            .iter()
            .take(60)
            .map(|s| s.trigger.as_str())
            .collect();
        Some(format!(
            "Keep these exact snippet cue phrases unchanged when dictated: {}.",
            cues.join("; ")
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_path() -> (tempfile::TempDir, std::path::PathBuf) {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("config").join("snippets.json");
        (dir, path)
    }

    #[test]
    fn adds_persists_and_updates_snippets() {
        let (_dir, path) = temp_path();
        let mut snippets = Snippets::default();
        assert!(snippets.add("my email signature", "Best regards,\nAlex").unwrap());
        assert!(!snippets.add("My Email Signature", "Cheers, Alex").unwrap());
        assert_eq!(snippets.snippets.len(), 1);
        assert_eq!(snippets.snippets[0].expansion, "Cheers, Alex");
        assert!(snippets.add("scheduling link", "https://cal.example.com/alex").unwrap());
        assert!(snippets.add("", "nope").is_err());
        assert!(snippets.add("empty", "   ").is_err());
        snippets.save(&path).unwrap();

        let loaded = Snippets::load(&path);
        assert_eq!(loaded, snippets);
        assert_eq!(loaded.snippets.len(), 2);
    }

    #[test]
    fn exact_match_handles_punctuation_and_case() {
        let mut snippets = Snippets::default();
        snippets.add("my email signature", "Best,\nAlex").unwrap();
        assert_eq!(snippets.exact_match("My email signature."), Some("Best,\nAlex"));
        assert_eq!(snippets.exact_match("please use my email signature"), None);
    }

    #[test]
    fn inline_expansion_prefers_longest_trigger() {
        let mut snippets = Snippets::default();
        snippets.add("my email", "alex@example.com").unwrap();
        snippets.add("my email signature", "Best regards,\nAlex").unwrap();
        assert_eq!(
            snippets.expand_inline("Send my email signature and my email to her."),
            "Send Best regards,\nAlex and alex@example.com to her."
        );
        assert_eq!(
            snippets.expand_inline("My email is private"),
            "alex@example.com is private"
        );
    }

    #[test]
    fn remove_and_prompt_fragment() {
        let mut snippets = Snippets::default();
        assert!(snippets.prompt_fragment().is_none());
        snippets.add("faq", "Frequently asked questions").unwrap();
        assert!(snippets
            .prompt_fragment()
            .unwrap()
            .contains("faq"));
        assert!(snippets.remove("FAQ"));
        assert!(snippets.is_empty());
        assert!(!snippets.remove("faq"));
    }
}
