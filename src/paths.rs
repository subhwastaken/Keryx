//! Locations for Keryx personal data files.

use std::collections::{HashMap, HashSet};
use std::path::PathBuf;

/// Base data folder. Defaults to `~/.config/keryx`.
/// `KERYX_CONFIG_DIR` overrides it (useful for tests and portable installs).
pub fn config_dir() -> PathBuf {
    if let Ok(dir) = std::env::var("KERYX_CONFIG_DIR") {
        let dir = dir.trim();
        if !dir.is_empty() {
            return PathBuf::from(dir);
        }
    }
    dirs::home_dir()
        .map(|home| home.join(".config/keryx"))
        .unwrap_or_else(|| PathBuf::from(".keryx"))
}

pub fn env_path() -> PathBuf {
    config_dir().join(".env")
}

pub fn load_env_map() -> HashMap<String, String> {
    let mut map = HashMap::new();
    if let Ok(content) = std::fs::read_to_string(env_path()) {
        for line in content.lines() {
            let line = line.trim();
            if line.starts_with('#') || line.is_empty() {
                continue;
            }
            if let Some((k, v)) = line.split_once('=') {
                map.insert(k.trim().to_string(), v.trim().trim_matches('"').to_string());
            }
        }
    }
    map
}

pub fn save_env_file(updates: &HashMap<String, String>) -> Result<(), String> {
    let path = env_path();
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let mut lines = Vec::new();
    let mut seen_keys = HashSet::new();

    if let Ok(content) = std::fs::read_to_string(&path) {
        for line in content.lines() {
            let trimmed = line.trim();
            if !trimmed.starts_with('#') {
                if let Some((k, _)) = trimmed.split_once('=') {
                    let k = k.trim();
                    if let Some(new_val) = updates.get(k) {
                        lines.push(format!("{k}={new_val}"));
                        seen_keys.insert(k.to_string());
                        continue;
                    }
                }
            }
            lines.push(line.to_string());
        }
    }

    for (k, v) in updates {
        if !seen_keys.contains(k) {
            lines.push(format!("{k}={v}"));
        }
    }

    std::fs::write(&path, lines.join("\n") + "\n").map_err(|e| e.to_string())
}

pub fn dictionary_path() -> PathBuf {
    config_dir().join("dictionary.json")
}

pub fn snippets_path() -> PathBuf {
    config_dir().join("snippets.json")
}
