//! Java HTTP message typography.
//!
//! The engine (and CheckDump / the oracle CLI) keeps the raw rule message with
//! <suggestion> tags. The official HTTP API applies
//! Language.toAdvancedTypography to message and shortMessage before
//! serialising them (RuleMatchesAsJsonSerializer.cleanSuggestion). This
//! module is the Rust port of that formatting, including Catalan's extra
//! apostrophe/quote rules.

use regex::Regex;
use std::sync::LazyLock;

#[derive(Clone, Copy)]
struct Profile {
    open_double: &'static str,
    close_double: &'static str,
    open_single: &'static str,
    close_single: &'static str,
    advanced: bool,
    catalan: bool,
}

fn profile(long_code: &str) -> Profile {
    let lower = long_code.to_ascii_lowercase();
    let base = lower.split('-').next().unwrap_or("");
    let default = Profile {
        open_double: "\"",
        close_double: "\"",
        open_single: "'",
        close_single: "'",
        advanced: false,
        catalan: false,
    };
    match (base, lower.as_str()) {
        ("ca", _) => Profile {
            open_double: "«",
            close_double: "»",
            open_single: "‘",
            close_single: "’",
            advanced: true,
            catalan: true,
        },
        ("en", _) => Profile {
            open_double: "“",
            close_double: "”",
            open_single: "‘",
            close_single: "’",
            advanced: true,
            catalan: false,
        },
        ("es", _) | ("fr", _) | ("ru", _) | ("be", _) => Profile {
            open_double: "«",
            close_double: "»",
            open_single: "‘",
            close_single: "’",
            advanced: true,
            catalan: false,
        },
        ("de", "de-ch") => Profile {
            open_double: "«",
            close_double: "»",
            advanced: false,
            ..default
        },
        ("de", _) => Profile {
            open_double: "„",
            close_double: "“",
            open_single: "‚",
            close_single: "‘",
            advanced: true,
            catalan: false,
        },
        ("pt", "pt-pt") => Profile {
            open_double: "«",
            close_double: "»",
            advanced: false,
            ..default
        },
        ("nl", _) | ("pt", _) => Profile {
            open_double: "“",
            close_double: "”",
            open_single: "‘",
            close_single: "’",
            advanced: true,
            catalan: false,
        },
        ("uk", _) => Profile {
            open_double: "«",
            close_double: "»",
            advanced: false,
            ..default
        },
        _ => default,
    }
}

static INSIDE_SUGGESTION: LazyLock<Regex> =
    LazyLock::new(|| Regex::new("<suggestion>(.+?)</suggestion>").unwrap());
// Java's \b is ASCII-based without UNICODE_CHARACTER_CLASS: in
// "concordança. " the boundary before the final a matches because ç is a
// non-word character to Java. Rust's default \b is Unicode, so use the
// ASCII boundary explicitly.
static NBSPACE1: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?-u:\b)([a-zA-Z]\.) ([a-zA-Z]\.)").unwrap());
static NBSPACE2: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?-u:\b)([a-zA-Z]\.) ").unwrap());
static APOSTROPHE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"([\p{L}\d-])'([\p{L}«])").unwrap());
static QUOTED_CHAR: LazyLock<Regex> = LazyLock::new(|| Regex::new(" '(.)'").unwrap());
static TYPO1: LazyLock<Regex> = LazyLock::new(|| Regex::new("([\u{202f}\u{00a0} «\"(])'").unwrap());
static TYPO2: LazyLock<Regex> =
    LazyLock::new(|| Regex::new("'([\u{202f}\u{00a0} !\\?,\\.;:\"\\)])").unwrap());
static TYPO3: LazyLock<Regex> = LazyLock::new(|| Regex::new("‘s(?-u:\\b)([^’])").unwrap());
static TYPO4: LazyLock<Regex> = LazyLock::new(|| Regex::new("([ \\(])\"").unwrap());
static TYPO5: LazyLock<Regex> =
    LazyLock::new(|| Regex::new("\"([\u{202f}\u{00a0} !\\?,\\.;:\\)])").unwrap());
static CA_APOSTROPHE_L: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"((?-u:\b)[lmnstdLMNSTD])'").unwrap());
static CA_APOSTROPHE_DQUOTE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"((?-u:\b)[lmnstdLMNSTD])’""#).unwrap());
static CA_APOSTROPHE_SQUOTE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"((?-u:\b)[lmnstdLMNSTD])’'").unwrap());

/// Format one rule message for the v2 HTTP response, matching Java's
/// RuleMatchesAsJsonSerializer.cleanSuggestion / Language.toAdvancedTypography.
pub fn format_message(message: &str, long_code: &str) -> String {
    let p = profile(long_code);
    if !p.advanced {
        return message
            .replace("<suggestion>", p.open_double)
            .replace("</suggestion>", p.close_double);
    }

    let mut output = message.to_string();
    let mut preserved: Vec<String> = Vec::new();
    while let Some(caps) = INSIDE_SUGGESTION.captures(&output) {
        let whole = caps.get(0).unwrap().as_str().to_string();
        let inner = caps.get(1).unwrap().as_str().to_string();
        let marker = format!("\\{}", preserved.len());
        output = output.replacen(&whole, &marker, 1);
        preserved.push(inner);
    }

    output = output.replace("...", "…");
    output = NBSPACE1
        .replace_all(&output, "${1}\u{00a0}${2}")
        .into_owned();
    output = NBSPACE2.replace_all(&output, "${1}\u{00a0}").into_owned();
    output = APOSTROPHE.replace_all(&output, "${1}’${2}").into_owned();

    if output.starts_with('\'') {
        output = format!("{}{}", p.open_single, &output[1..]);
    }
    if output.ends_with('\'') {
        output.truncate(output.len() - 1);
        output.push_str(p.close_single);
    }
    output = QUOTED_CHAR
        .replace_all(
            &output,
            format!(" {}${{1}}{}", p.open_single, p.close_single),
        )
        .into_owned();
    output = TYPO1
        .replace_all(&output, format!("${{1}}{}", p.open_single))
        .into_owned();
    output = TYPO2
        .replace_all(&output, format!("{}${{1}}", p.close_single))
        .into_owned();
    output = TYPO3.replace_all(&output, "’s${1}").into_owned();

    if output.starts_with('"') {
        output = format!("{}{}", p.open_double, &output[1..]);
    }
    if output.ends_with('"') {
        output.truncate(output.len() - 1);
        output.push_str(p.close_double);
    }
    output = TYPO4
        .replace_all(&output, format!("${{1}}{}", p.open_double))
        .into_owned();
    output = TYPO5
        .replace_all(&output, format!("{}${{1}}", p.close_double))
        .into_owned();

    for (i, inner) in preserved.iter().enumerate() {
        let marker = format!("\\{i}");
        let rendered = format!("{}{}{}", p.open_double, inner, p.close_double);
        output = output.replacen(&marker, &rendered, 1);
    }
    if p.catalan {
        output = CA_APOSTROPHE_L.replace_all(&output, "${1}’").into_owned();
        output = CA_APOSTROPHE_DQUOTE
            .replace_all(&output, "${1}’«")
            .into_owned();
        output = CA_APOSTROPHE_SQUOTE
            .replace_all(&output, "${1}’‘")
            .into_owned();
    }
    output
        .replace("<suggestion>", p.open_double)
        .replace("</suggestion>", p.close_double)
}

static GEMINADA_LOWER: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new("([aeiouàéèíóòúïü])l[.\u{2022}\u{22c5}\u{2219}\u{f0d7}]l([aeiouàéèíóòúïü])").unwrap()
});
static GEMINADA_UPPER: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new("([AEIOUÀÈÉÍÒÓÚÏÜ])L[.\u{2022}\u{22c5}\u{2219}\u{f0d7}]L([AEIOUÀÈÉÍÒÓÚÏÜ])").unwrap()
});

/// Java's sentence text is rebuilt from Catalan tokenizer tokens: a
/// typographic apostrophe becomes ASCII only inside a word (d’en -> d'en), a
/// curly closing quote is preserved, and `l•l`/`l.l` between vowels becomes
/// the canonical `l.l` (CatalanWordTokenizer.ELA_GEMINADA).
pub fn normalize_sentence_text(text: &str) -> String {
    // The Catalan tokenizer emits non-breaking hyphens as plain "-".
    let text = text.replace('\u{2011}', "-");
    let text = GEMINADA_LOWER.replace_all(&text, "${1}l.l${2}");
    let text = GEMINADA_UPPER.replace_all(&text, "${1}L.L${2}");
    let chars: Vec<char> = text.chars().collect();
    let mut out = String::with_capacity(text.len());
    for (i, &c) in chars.iter().enumerate() {
        let inside_word = i > 0
            && i + 1 < chars.len()
            && chars[i - 1].is_alphanumeric()
            && chars[i + 1].is_alphanumeric();
        if c == '’' && inside_word {
            out.push('\'');
        } else {
            out.push(c);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::format_message;

    #[test]
    fn catalan_suggestion_uses_guillemets() {
        assert_eq!(
            format_message(
                "¿Volíeu dir <suggestion>casualitat</suggestion> (atzar)?",
                "ca-ES"
            ),
            "¿Volíeu dir «casualitat» (atzar)?"
        );
    }

    #[test]
    fn english_suggestion_uses_curly_double_quotes() {
        assert_eq!(
            format_message("Did you mean <suggestion>these</suggestion>?", "en-US"),
            "Did you mean “these”?"
        );
    }

    #[test]
    fn catalan_apostrophes_and_ellipsis_follow_java_typography() {
        assert_eq!(
            format_message("No s'ha de fer... <suggestion>l'home</suggestion>", "ca-ES"),
            "No s’ha de fer… «l’home»"
        );
        assert_eq!(
            format_message("Esteu usant possessius amb 'v'.", "ca-ES"),
            "Esteu usant possessius amb ‘v’."
        );
        // Java's \b is ASCII: the space after "concordança." becomes NBSP,
        // which then blocks TYPO4 from turning the first straight quote into «.
        assert_eq!(
            format_message(
                "Possible error de concordança. \"Marroquí\" és la forma masculina i \"marroquina\" és la forma femenina.",
                "ca-ES"
            ),
            "Possible error de concordança.\u{a0}\"Marroquí» és la forma masculina i «marroquina» és la forma femenina."
        );
        assert_eq!(
            format_message(
                "Possible error de concordança. ¿Volíeu dir <suggestion>un poc</suggestion>?",
                "ca-ES"
            ),
            "Possible error de concordança.\u{a0}¿Volíeu dir «un poc»?"
        );
    }

    #[test]
    fn default_languages_use_ascii_quotes() {
        assert_eq!(
            format_message("Use <suggestion>questo</suggestion>", "it"),
            "Use \"questo\""
        );
    }
}
