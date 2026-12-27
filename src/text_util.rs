//! Small text helpers shared by the personal dictionary and snippets.

fn is_word_char(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

/// Case-insensitive whole-word / whole-phrase replacement.
///
/// Matches only when the text before and after the match is not a word character,
/// so `cat` never rewrites `category`.
pub fn replace_whole_word_ci(text: &str, from: &str, to: &str) -> String {
    let needle: Vec<char> = from.trim().chars().collect();
    if needle.is_empty() || text.is_empty() {
        return text.to_string();
    }

    let hay: Vec<char> = text.chars().collect();
    let lowered: Vec<String> = hay.iter().map(|c| c.to_lowercase().collect()).collect();
    let needle_lower: Vec<String> = needle.iter().map(|c| c.to_lowercase().collect()).collect();
    let n = needle.len();

    let mut out = String::with_capacity(text.len() + 16);
    let mut i = 0;

    while i < hay.len() {
        let fits = i + n <= hay.len();
        let matches = fits
            && (0..n).all(|k| lowered[i + k] == needle_lower[k])
            && (i == 0 || !is_word_char(hay[i - 1]))
            && (i + n == hay.len() || !is_word_char(hay[i + n]));

        if matches {
            out.extend(to.chars());
            i += n;
        } else {
            out.push(hay[i]);
            i += 1;
        }
    }

    out
}

/// Normalizes a spoken cue: trims quotes and trailing punctuation, collapses spaces, lowercases.
pub fn normalize_cue(text: &str) -> String {
    let trimmed = text.trim().trim_matches(|c: char| {
        c.is_whitespace()
            || matches!(
                c,
                '"' | '\'' | '“' | '”' | '‘' | '’' | '.' | ',' | '!' | '?' | ';' | ':'
            )
    });
    trimmed
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase()
}

/// Strips a case-insensitive ASCII suffix and returns the remaining prefix.
pub fn strip_suffix_ci<'a>(text: &'a str, suffixes: &[&str]) -> Option<&'a str> {
    let lower = text.to_lowercase();
    for suffix in suffixes {
        if lower.ends_with(suffix) && text.len() >= suffix.len() {
            return Some(text[..text.len() - suffix.len()].trim());
        }
    }
    None
}

/// Strips a case-insensitive ASCII prefix and returns the remaining suffix.
pub fn strip_prefix_ci<'a>(text: &'a str, prefixes: &[&str]) -> Option<&'a str> {
    let lower = text.to_lowercase();
    for prefix in prefixes {
        if lower.starts_with(prefix) && text.len() >= prefix.len() {
            return Some(&text[prefix.len()..]);
        }
    }
    None
}

/// Finds the first case-insensitive occurrence of an ASCII separator and splits at it.
pub fn split_once_ci<'a>(text: &'a str, sep: &str) -> Option<(&'a str, &'a str)> {
    let lower = text.to_lowercase();
    let sep_lower = sep.to_lowercase();
    let idx = lower.find(&sep_lower)?;
    Some((&text[..idx], &text[idx + sep.len()..]))
}

/// Removes surrounding quotes from a term.
pub fn clean_term(text: &str) -> String {
    text.trim()
        .trim_matches(|c: char| matches!(c, '"' | '\'' | '“' | '”' | '‘' | '’'))
        .trim()
        .to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn replaces_only_whole_words_case_insensitively() {
        assert_eq!(
            replace_whole_word_ci("Deploy kerix to staging", "Kerix", "Keryx"),
            "Deploy Keryx to staging"
        );
        assert_eq!(
            replace_whole_word_ci("kerixd is not kerix", "kerix", "Keryx"),
            "kerixd is not Keryx"
        );
        assert_eq!(
            replace_whole_word_ci("my email and my email signature", "my email", "me"),
            "me and me signature"
        );
    }

    #[test]
    fn normalizes_cues() {
        assert_eq!(normalize_cue("  \"My Email Signature.\"  "), "my email signature");
        assert_eq!(normalize_cue("Thanks   a lot!"), "thanks a lot");
    }
}
