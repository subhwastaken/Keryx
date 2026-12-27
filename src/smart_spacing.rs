#![allow(dead_code)]

//! Context-Aware Smart Spacing Engine
//! Prevents glued words ("helloworld") while keeping punctuation tightly bound ("hello, world").

/// Adjusts leading and trailing spacing based on surrounding text context
pub fn apply_smart_spacing(new_text: &str, preceding_char: Option<char>) -> String {
    let trimmed = new_text.trim();
    if trimmed.is_empty() {
        return String::new();
    }

    let first_char = trimmed.chars().next().unwrap();

    // 1. If new text starts with punctuation, attach tightly without space
    let is_punct = matches!(first_char, '.' | ',' | '!' | '?' | ':' | ';' | ')' | ']' | '}' | '%' | '\'');
    if is_punct {
        return trimmed.to_string();
    }

    // 2. Check preceding context (if known)
    match preceding_char {
        Some(prev) => {
            // If preceding is alphanumeric or word-ending, insert space
            if prev.is_alphanumeric() || matches!(prev, '.' | ',' | '!' | '?' | ':' | ';' | ')' | ']' | '}') {
                format!(" {}", trimmed)
            } else if prev.is_whitespace() || matches!(prev, '(' | '[' | '{' | '"' | '\'') {
                // Preceding is space, newline, or open delimiter -> no extra space
                trimmed.to_string()
            } else {
                format!(" {}", trimmed)
            }
        }
        None => {
            // Default safe mode: if string already starts with whitespace, preserve single space
            if new_text.starts_with(char::is_whitespace) {
                format!(" {}", trimmed)
            } else {
                trimmed.to_string()
            }
        }
    }
}

/// Normalizes paste text to ensure proper comma spacing without regex
pub fn normalize_paste_text(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + 8);
    let chars: Vec<char> = text.trim().chars().collect();

    for i in 0..chars.len() {
        out.push(chars[i]);
        if chars[i] == ',' && i + 1 < chars.len() && !chars[i + 1].is_whitespace() && chars[i + 1].is_alphanumeric() {
            out.push(' ');
        }
    }

    out
}

/// Deduplicates consecutive repetitive phrases, repeating sentence blocks, and hallucinated repeating loops common in Whisper output
pub fn deduplicate_repeated_phrases(text: &str) -> String {
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return String::new();
    }

    // Step 1: Normalize missing spaces after sentence punctuation (. ! ?) followed by uppercase letter
    // e.g. "check it out.Okay" -> "check it out. Okay"
    let mut normalized_spacing = String::with_capacity(trimmed.len() + 8);
    let chars: Vec<char> = trimmed.chars().collect();
    for i in 0..chars.len() {
        normalized_spacing.push(chars[i]);
        if (chars[i] == '.' || chars[i] == '!' || chars[i] == '?')
            && i + 1 < chars.len()
            && chars[i + 1].is_uppercase()
        {
            normalized_spacing.push(' ');
        }
    }

    // Step 2: Full-string repeat check (e.g. whole text repeated verbatim)
    let mut current_text = normalized_spacing;
    let len = current_text.len();
    if len > 8 {
        for split_point in (len / 2).saturating_sub(4)..=(len / 2 + 4).min(len) {
            if split_point > 0 && split_point < len {
                let (first, second) = current_text.split_at(split_point);
                let f = first.trim().trim_end_matches(['.', '!', '?', ',']);
                let s = second.trim().trim_end_matches(['.', '!', '?', ',']);
                if !f.is_empty() && f.eq_ignore_ascii_case(s) {
                    current_text = first.trim().to_string();
                    break;
                }
            }
        }
    }

    // Step 3: Sentence-level block deduplication (e.g. [S1, S2, S1, S2] or [S1, S1, S1])
    // Only split on sentence punctuation followed by whitespace or end-of-text so emails/URLs (gmail.com) stay intact.
    let mut sentences: Vec<String> = Vec::new();
    let mut cur_sentence = String::new();
    let cur_chars: Vec<char> = current_text.chars().collect();
    for (idx, &ch) in cur_chars.iter().enumerate() {
        cur_sentence.push(ch);
        let at_boundary = idx + 1 >= cur_chars.len() || cur_chars[idx + 1].is_whitespace();
        if (ch == '.' || ch == '!' || ch == '?') && at_boundary {
            let s_trim = cur_sentence.trim().to_string();
            if !s_trim.is_empty() {
                sentences.push(s_trim);
            }
            cur_sentence.clear();
        }
    }
    if !cur_sentence.trim().is_empty() {
        sentences.push(cur_sentence.trim().to_string());
    }

    if sentences.len() >= 2 {
        let mut changed = true;
        while changed {
            changed = false;
            let m = sentences.len();
            if m < 2 {
                break;
            }
            'outer: for k in (1..=m / 2).rev() {
                for i in 0..=m - 2 * k {
                    let block1 = &sentences[i..i + k];
                    let block2 = &sentences[i + k..i + 2 * k];

                    let b1_norm: Vec<String> = block1
                        .iter()
                        .map(|s| s.trim_end_matches(['.', '!', '?', ',', ' ']).to_lowercase())
                        .collect();
                    let b2_norm: Vec<String> = block2
                        .iter()
                        .map(|s| s.trim_end_matches(['.', '!', '?', ',', ' ']).to_lowercase())
                        .collect();

                    if b1_norm == b2_norm && !b1_norm.iter().all(|s| s.is_empty()) {
                        let mut repeat_count = 2;
                        while i + (repeat_count + 1) * k <= sentences.len() {
                            let next_block = &sentences[i + repeat_count * k..i + (repeat_count + 1) * k];
                            let next_norm: Vec<String> = next_block
                                .iter()
                                .map(|s| s.trim_end_matches(['.', '!', '?', ',', ' ']).to_lowercase())
                                .collect();
                            if next_norm == b1_norm {
                                repeat_count += 1;
                            } else {
                                break;
                            }
                        }
                        let remove_start = i + k;
                        let remove_end = i + repeat_count * k;
                        sentences.drain(remove_start..remove_end);
                        changed = true;
                        break 'outer;
                    }
                }
            }
        }
        current_text = sentences.join(" ");
    }

    // Step 4: Word-level n-gram deduplication (collapsing repeating phrases or words within sentences)
    let words: Vec<&str> = current_text.split_whitespace().collect();
    if words.len() >= 2 {
        let mut word_list: Vec<String> = words.into_iter().map(|w| w.to_string()).collect();
        let mut changed = true;
        let mut passes = 0;
        while changed && passes < 10 {
            changed = false;
            passes += 1;
            let n_words = word_list.len();
            if n_words < 2 {
                break;
            }
            let max_k = (n_words / 2).min(20);
            'word_loop: for k in (1..=max_k).rev() {
                for i in 0..=n_words - 2 * k {
                    let c1_norm: Vec<String> = word_list[i..i + k]
                        .iter()
                        .map(|w| w.trim_matches(|c: char| !c.is_alphanumeric()).to_lowercase())
                        .collect();
                    let c2_norm: Vec<String> = word_list[i + k..i + 2 * k]
                        .iter()
                        .map(|w| w.trim_matches(|c: char| !c.is_alphanumeric()).to_lowercase())
                        .collect();

                    if c1_norm == c2_norm && !c1_norm.iter().all(|s| s.is_empty()) {
                        if k == 1 && c1_norm[0].len() <= 2 {
                            let is_three_times = i + 3 <= word_list.len() && {
                                let c3_norm = word_list[i + 2].trim_matches(|c: char| !c.is_alphanumeric()).to_lowercase();
                                c3_norm == c1_norm[0]
                            };
                            if !is_three_times {
                                continue;
                            }
                        }

                        let mut repeat_count = 2;
                        while i + (repeat_count + 1) * k <= word_list.len() {
                            let next_norm: Vec<String> = word_list[i + repeat_count * k..i + (repeat_count + 1) * k]
                                .iter()
                                .map(|w| w.trim_matches(|c: char| !c.is_alphanumeric()).to_lowercase())
                                .collect();
                            if next_norm == c1_norm {
                                repeat_count += 1;
                            } else {
                                break;
                            }
                        }

                        let remove_start = i + k;
                        let remove_end = i + repeat_count * k;
                        word_list.drain(remove_start..remove_end);
                        changed = true;
                        break 'word_loop;
                    }
                }
            }
        }
        current_text = word_list.join(" ");
    }

    current_text
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_punctuation_tight_attachment() {
        let result = apply_smart_spacing(" , world", Some('o'));
        assert_eq!(result, ", world");

        let result2 = apply_smart_spacing("? That's great", Some('y'));
        assert_eq!(result2, "? That's great");
    }

    #[test]
    fn test_word_separation() {
        let result = apply_smart_spacing("world", Some('o'));
        assert_eq!(result, " world");

        let result_space = apply_smart_spacing("world", Some(' '));
        assert_eq!(result_space, "world");

        let result_newline = apply_smart_spacing("world", Some('\n'));
        assert_eq!(result_newline, "world");
    }

    #[test]
    fn test_open_brackets() {
        let result = apply_smart_spacing("world", Some('('));
        assert_eq!(result, "world");
    }

    #[test]
    fn test_deduplicate_repeated_phrases() {
        let input = "Okay, I guess it's actually working right now. Let's check it out.Okay, I guess it's actually working right now. Let's check it out. Yes, it's working. Yes, it's working. Yes, it's working. Yes, it's working.";
        let result = deduplicate_repeated_phrases(input);
        assert_eq!(result, "Okay, I guess it's actually working right now. Let's check it out. Yes, it's working.");
    }

    #[test]
    fn test_deduplicate_repeated_sentences() {
        let input = "Thank you very much. Thank you very much. Have a great day.";
        let result = deduplicate_repeated_phrases(input);
        assert_eq!(result, "Thank you very much. Have a great day.");
    }

    #[test]
    fn test_deduplicate_repeated_words_and_phrases() {
        let input = "I am going to test this I am going to test this right now";
        let result = deduplicate_repeated_phrases(input);
        assert_eq!(result, "I am going to test this right now");

        let input2 = "testing testing testing one two three";
        let result2 = deduplicate_repeated_phrases(input2);
        assert_eq!(result2, "testing one two three");
    }

    #[test]
    fn test_deduplicate_preserves_normal_text() {
        let input = "The quick brown fox jumps over the lazy dog.";
        let result = deduplicate_repeated_phrases(input);
        assert_eq!(result, "The quick brown fox jumps over the lazy dog.");
    }

    #[test]
    fn test_worth() {
        let input = "Worth two plus two.Worth two plus two. What is What is";
        let result = deduplicate_repeated_phrases(input);
        println!("RESULT OF WORTH: {:?}", result);
        assert_eq!(result, "Worth two plus two. What is");
    }
}
