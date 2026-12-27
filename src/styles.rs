//! Writing styles: change the tone of cleaned dictation by the active app.
//!
//! Auto mode matches Wispr Flow's defaults: formal in docs/notes, casual in chat,
//! enthusiastic in email, plus a technical style for code editors and terminals.

use crate::app_context::AppCategory;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum WritingStyle {
    #[default]
    Neutral,
    Formal,
    Casual,
    Enthusiastic,
    Concise,
    Technical,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum StyleMode {
    #[default]
    Auto,
    Fixed(WritingStyle),
}

impl WritingStyle {
    pub fn label(self) -> &'static str {
        match self {
            WritingStyle::Neutral => "neutral",
            WritingStyle::Formal => "formal",
            WritingStyle::Casual => "casual",
            WritingStyle::Enthusiastic => "enthusiastic",
            WritingStyle::Concise => "concise",
            WritingStyle::Technical => "technical",
        }
    }

    /// Instruction appended to the cleanup prompt. Neutral adds no extra constraint.
    pub fn prompt_fragment(self) -> Option<&'static str> {
        match self {
            WritingStyle::Neutral => None,
            WritingStyle::Formal => Some(
                "WRITING STYLE: Formal (documents). Use complete sentences, polished professional language and clear structure. Avoid slang and contractions unless the speaker dictated them as exact terms.",
            ),
            WritingStyle::Casual => Some(
                "WRITING STYLE: Casual (chat). Keep the natural conversational tone and contractions. Use short, friendly sentences that sound like the speaker.",
            ),
            WritingStyle::Enthusiastic => Some(
                "WRITING STYLE: Enthusiastic (email). Keep the tone warm, positive and energetic. Keep professional structure, and use natural exclamation marks where the speaker's intent is clearly positive. Do not add new claims.",
            ),
            WritingStyle::Concise => Some(
                "WRITING STYLE: Concise. Use short, direct sentences. When the speaker lists items, format them as clean bullet points.",
            ),
            WritingStyle::Technical => Some(
                "WRITING STYLE: Technical (code editor or terminal). Preserve exact identifiers, file names, flags, casing and syntax. Do not add prose or explanations.",
            ),
        }
    }
}

impl StyleMode {
    /// Parses `STYLE` values: `auto`, `neutral`, `formal`, `casual`, `enthusiastic`,
    /// `concise`, `technical` (with a few common aliases).
    pub fn parse(value: &str) -> Option<Self> {
        match value.trim().to_lowercase().as_str() {
            "" | "auto" => Some(StyleMode::Auto),
            "neutral" | "default" => Some(StyleMode::Fixed(WritingStyle::Neutral)),
            "formal" | "professional" => Some(StyleMode::Fixed(WritingStyle::Formal)),
            "casual" | "friendly" => Some(StyleMode::Fixed(WritingStyle::Casual)),
            "enthusiastic" | "excited" | "positive" => {
                Some(StyleMode::Fixed(WritingStyle::Enthusiastic))
            }
            "concise" | "short" | "brief" => Some(StyleMode::Fixed(WritingStyle::Concise)),
            "technical" | "code" => Some(StyleMode::Fixed(WritingStyle::Technical)),
            _ => None,
        }
    }

    pub fn resolve(self, category: &AppCategory) -> WritingStyle {
        match self {
            StyleMode::Fixed(style) => style,
            StyleMode::Auto => match category {
                AppCategory::Coding => WritingStyle::Technical,
                AppCategory::Chat => WritingStyle::Casual,
                AppCategory::Email => WritingStyle::Enthusiastic,
                AppCategory::Notes => WritingStyle::Formal,
                AppCategory::Browser => WritingStyle::Neutral,
                AppCategory::General => WritingStyle::Neutral,
            },
        }
    }

    pub fn label(self) -> String {
        match self {
            StyleMode::Auto => "auto".to_string(),
            StyleMode::Fixed(style) => style.label().to_string(),
        }
    }
}

/// Human-readable table used by `keryx --style`.
pub fn describe_styles(mode: StyleMode) -> String {
    let categories = [
        ("Documents / notes", AppCategory::Notes),
        ("Chat apps", AppCategory::Chat),
        ("Email apps", AppCategory::Email),
        ("Code editors / terminals", AppCategory::Coding),
        ("Browsers / general", AppCategory::Browser),
    ];
    let mut lines = vec![format!("STYLE={} ({} mode)", mode.label(), match mode {
        StyleMode::Auto => "per-app",
        StyleMode::Fixed(_) => "fixed",
    })];
    for (label, category) in categories {
        lines.push(format!("  {label:<26} -> {}", mode.resolve(&category).label()));
    }
    lines.join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_style_modes() {
        assert_eq!(StyleMode::parse("auto"), Some(StyleMode::Auto));
        assert_eq!(StyleMode::parse(""), Some(StyleMode::Auto));
        assert_eq!(
            StyleMode::parse("formal"),
            Some(StyleMode::Fixed(WritingStyle::Formal))
        );
        assert_eq!(
            StyleMode::parse("professional"),
            Some(StyleMode::Fixed(WritingStyle::Formal))
        );
        assert_eq!(
            StyleMode::parse("enthusiastic"),
            Some(StyleMode::Fixed(WritingStyle::Enthusiastic))
        );
        assert_eq!(
            StyleMode::parse("concise"),
            Some(StyleMode::Fixed(WritingStyle::Concise))
        );
        assert_eq!(StyleMode::parse("klingon"), None);
    }

    #[test]
    fn auto_style_maps_by_app() {
        let auto = StyleMode::Auto;
        assert_eq!(auto.resolve(&AppCategory::Notes), WritingStyle::Formal);
        assert_eq!(auto.resolve(&AppCategory::Chat), WritingStyle::Casual);
        assert_eq!(auto.resolve(&AppCategory::Email), WritingStyle::Enthusiastic);
        assert_eq!(auto.resolve(&AppCategory::Coding), WritingStyle::Technical);
        assert_eq!(auto.resolve(&AppCategory::Browser), WritingStyle::Neutral);
        assert_eq!(auto.resolve(&AppCategory::General), WritingStyle::Neutral);
    }

    #[test]
    fn fixed_style_overrides_app_mapping() {
        let fixed = StyleMode::Fixed(WritingStyle::Concise);
        assert_eq!(fixed.resolve(&AppCategory::Email), WritingStyle::Concise);
        assert_eq!(fixed.resolve(&AppCategory::Chat), WritingStyle::Concise);
    }

    #[test]
    fn style_prompts_have_expected_content() {
        assert!(WritingStyle::Neutral.prompt_fragment().is_none());
        assert!(WritingStyle::Formal
            .prompt_fragment()
            .unwrap()
            .contains("Formal"));
        assert!(WritingStyle::Casual
            .prompt_fragment()
            .unwrap()
            .contains("Casual"));
        assert!(WritingStyle::Enthusiastic
            .prompt_fragment()
            .unwrap()
            .contains("Enthusiastic"));
        assert!(WritingStyle::Technical
            .prompt_fragment()
            .unwrap()
            .contains("Technical"));
        assert!(describe_styles(StyleMode::Auto).contains("Documents / notes"));
    }
}
