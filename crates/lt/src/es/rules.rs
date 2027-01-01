//! Spanish sentence- and text-level Java rules that do not fit the shared
//! per-language modules (`SpanishWordRepeatRule`, `QuestionMarkRule`, …).

use lt_core::{AnalyzedSentence, AnalyzedTokenReadings, Match, Suggestion, TextRange};

use crate::wordutil::{eq_ignore_case, is_punctuation_mark, is_word};

// ---------------------------------------------------------------------------
// SpanishWordRepeatRule (`SPANISH_WORD_REPEAT_RULE`)
// ---------------------------------------------------------------------------

pub const WORD_REPEAT_RULE_ID: &str = "SPANISH_WORD_REPEAT_RULE";
pub const WORD_REPEAT_DESCRIPTION: &str = "Repetición de una palabra (p. ej. 'soy soy')";
pub const WORD_REPEAT_SHORT: &str = "Repetición de una palabra";
pub const WORD_REPEAT_MESSAGE: &str = "Posible error: repetición de una palabra";

/// `SpanishWordRepeatRule.ignore`: `_allow_repeat` on the token or its
/// predecessor, plus the base `WordRepeatRule` name list.
fn spanish_ignore(tokens: &[&AnalyzedTokenReadings], position: usize) -> bool {
    if position > 0
        && (tokens[position].has_pos_tag("_allow_repeat")
            || tokens[position - 1].has_pos_tag("_allow_repeat"))
    {
        return true;
    }
    // `WordRepeatRule.ignore`
    for name in [
        "Phi", "Li", "Xiao", "Duran", "Wagga", "Abdullah", "Nwe", "Pago", "Cao",
    ] {
        if position > 0
            && tokens[position - 1].surface() == name
            && tokens[position].surface() == name
        {
            return true;
        }
    }
    false
}

/// `SpanishWordRepeatRule.match` over one sentence.
pub fn word_repeat_sentence(
    tokens: &[AnalyzedTokenReadings],
    sentence_offset: usize,
) -> Vec<Match> {
    let mut rule_matches = Vec::new();
    let view: Vec<&AnalyzedTokenReadings> = tokens
        .iter()
        .filter(|t| !t.is_whitespace || t.is_sentence_start || t.is_sentence_end)
        .collect();
    let mut prev_token = String::new();
    for i in 1..view.len() {
        let token = view[i].surface().to_string();
        if view[i].is_immunized {
            prev_token.clear();
            continue;
        }
        if is_word(&token) && eq_ignore_case(&prev_token, &token) && !spanish_ignore(&view, i) {
            let prev_pos = view[i - 1].start_pos;
            let pos = view[i].start_pos;
            rule_matches.push(
                Match::new(
                    WORD_REPEAT_RULE_ID,
                    Option::<String>::None,
                    WORD_REPEAT_MESSAGE,
                    Some(WORD_REPEAT_SHORT.to_string()),
                    TextRange::new(
                        sentence_offset + prev_pos,
                        sentence_offset + pos + prev_token.len(),
                    ),
                    vec![Suggestion {
                        value: prev_token.clone(),
                        short_description: None,
                    }],
                    "MISC",
                    "Varios",
                )
                .with_metadata(WORD_REPEAT_DESCRIPTION, "duplication", 1),
            );
        }
        prev_token = token;
    }
    rule_matches
}

// ---------------------------------------------------------------------------
// QuestionMarkRule (`ES_QUESTION_MARK`, text level)
// ---------------------------------------------------------------------------

pub const QUESTION_MARK_RULE_ID: &str = "ES_QUESTION_MARK";

const ONSETS: &[&str] = &[
    "adónde", "adonde", "cómo", "como", "cuál", "cual", "cuáles", "cuales", "cuándo", "cuando",
    "cuánta", "cuanta", "cuántas", "cuantas", "cuánto", "cuanto", "cuántos", "cuantos", "cuán",
    "cuan", "dónde", "donde", "qué", "que", "quién", "quien", "quiénes", "quienes",
];

const LEAD_INS: &[&str] = &[
    "bueno", "disculpa", "disculpe", "eh", "hola", "oye", "oiga", "perdón", "perdon", "perdona",
    "perdone",
];

const MATRIX_LEMMAS: &[&str] = &[
    "saber",
    "preguntar",
    "decir",
    "ver",
    "recordar",
    "entender",
    "imaginar",
    "pensar",
    "creer",
    "conocer",
];

const MATRIX_SURFACES: &[&str] = &[
    "sé",
    "se",
    "sabe",
    "sabes",
    "sabemos",
    "saben",
    "sabía",
    "sabías",
    "sabían",
    "sabrá",
    "sabrán",
    "preguntó",
    "pregunto",
    "pregunta",
    "preguntar",
    "dijo",
    "dice",
    "decir",
    "recordé",
    "recuerda",
    "recordar",
    "vio",
    "vi",
    "ver",
    "entiendo",
    "entiende",
    "entender",
    "imagina",
    "imaginas",
    "imaginar",
    "pienso",
    "piensa",
    "pensar",
    "creo",
    "cree",
    "creer",
    "conozco",
    "conoce",
    "conocer",
];

#[inline]
fn eq_fold(surface: &str, lower_target: &str) -> bool {
    let mut a = surface.chars().flat_map(char::to_lowercase);
    let mut b = lower_target.chars();
    loop {
        match (a.next(), b.next()) {
            (None, None) => return true,
            (Some(x), Some(y)) if x == y => {}
            _ => return false,
        }
    }
}

#[inline]
fn is_onset(tok: &AnalyzedTokenReadings) -> bool {
    if tok.has_pos_tag_starting_with("PT") || tok.has_pos_tag_starting_with("DT") {
        return true;
    }
    let s = tok.surface();
    match s.as_bytes().first() {
        Some(b) if b.is_ascii_alphabetic() || *b >= 0xC3 => {}
        _ => return false,
    }
    ONSETS.iter().any(|w| eq_fold(s, w))
}

#[inline]
fn is_lead_in(tok: &AnalyzedTokenReadings) -> bool {
    LEAD_INS.iter().any(|w| eq_fold(tok.surface(), w))
}

#[inline]
fn is_matrix_verb(tok: &AnalyzedTokenReadings) -> bool {
    MATRIX_LEMMAS.iter().any(|l| tok.has_lemma(l))
        || MATRIX_SURFACES.iter().any(|w| eq_fold(tok.surface(), w))
}

#[inline]
fn is_vocative(tok: &AnalyzedTokenReadings) -> bool {
    if is_lead_in(tok) || is_punctuation_mark(tok.surface()) {
        return false;
    }
    tok.has_pos_tag_starting_with("NP")
        || tok.surface().chars().next().is_some_and(char::is_uppercase)
}

#[inline]
fn visible(tok: &AnalyzedTokenReadings) -> bool {
    !tok.is_whitespace || tok.is_sentence_start || tok.is_sentence_end
}

fn next_visible_index(tokens: &[AnalyzedTokenReadings], start: usize) -> Option<usize> {
    let mut i = start;
    while i < tokens.len() {
        if visible(&tokens[i]) {
            return Some(i);
        }
        i += 1;
    }
    None
}

/// `QuestionMarkRule.match` over all sentences (text-level rule).
///
/// Single forward pass over visible tokens per sentence; one bounded
/// look-ahead only at closing marks and comma-mediated re-anchor points.
/// No per-sentence Vec/String allocation unless a Match is emitted.
pub fn question_mark(sentences: &[AnalyzedSentence]) -> Vec<Match> {
    let mut matches = Vec::new();
    for sentence in sentences {
        let tokens = &sentence.tokens;
        let mut first_idx: Option<usize> = None;
        let mut close_q: Option<usize> = None;
        let mut close_e: Option<usize> = None;
        let mut open_q_idx = usize::MAX;
        let mut open_e_idx = usize::MAX;
        let mut prev: Option<usize> = None;
        let mut prev2: Option<usize> = None;
        let mut visible_count = 0usize;
        let mut subordinate_seen = false;

        for (i, tok) in tokens.iter().enumerate() {
            if !visible(tok) {
                continue;
            }
            visible_count += 1;
            let surface = tok.surface();
            let mut reset_anchor = false;

            match surface {
                "¿" => open_q_idx = open_q_idx.min(i),
                "¡" => open_e_idx = open_e_idx.min(i),
                "?" | "!" => {
                    let next_i = next_visible_index(tokens, i + 1);
                    let glued = next_i.is_some_and(|ni| {
                        let t = &tokens[ni];
                        !t.whitespace_before
                            && !is_punctuation_mark(t.surface())
                            && !t.is_whitespace
                    });
                    if !glued {
                        if surface == "?" {
                            close_q = Some(i);
                        } else {
                            close_e = Some(i);
                        }
                        // A mid-sentence close resets the anchor only when a
                        // new non-punctuation clause actually follows. Closing
                        // marks inside quotes (e.g. «cómo estás?» preguntó.)
                        // remain attached to the clause anchor already chosen.
                        let next_word =
                            next_i.is_some_and(|ni| !is_punctuation_mark(tokens[ni].surface()));
                        if !tok.is_sentence_end && next_word {
                            reset_anchor = true;
                        }
                    }
                }
                _ => {}
            }

            if reset_anchor {
                first_idx = None;
            }

            if first_idx.is_none() && !tok.is_sentence_start && !is_punctuation_mark(surface) {
                first_idx = Some(i);
            }

            if let Some(p) = prev {
                let prev_surface = tokens[p].surface();
                let boundary = matches!(prev_surface, "," | ";" | ":" | "—" | "–");
                if boundary {
                    if is_onset(tok) || matches!(surface, "no" | "sí" | "eh") {
                        first_idx = Some(i);
                    } else if tok.has_pos_tag("CC") || tok.has_pos_tag("SPS00") {
                        if let Some(next_i) = next_visible_index(tokens, i + 1) {
                            let next = &tokens[next_i];
                            let next_reanchor = is_onset(next)
                                || (tok.has_pos_tag("CC")
                                    && (next.has_pos_tag_starting_with("PT")
                                        || next.has_pos_tag_starting_with("DT")
                                        || next.has_pos_tag_starting_with("PP")
                                        || matches!(next.surface(), "no" | "sí" | "eh")));
                            if next_reanchor {
                                first_idx = Some(i);
                            }
                        }
                    } else if prev_surface == "," && tok.has_pos_tag_starting_with("V") {
                        if let Some(p2) = prev2 {
                            if is_vocative(&tokens[p2]) {
                                first_idx = Some(i);
                            }
                        }
                    }
                } else if first_idx == Some(p) && is_lead_in(&tokens[p]) && is_onset(tok) {
                    first_idx = Some(i);
                }

                if is_onset(tok) && is_matrix_verb(&tokens[p]) {
                    subordinate_seen = true;
                }
            }

            prev2 = prev;
            prev = Some(i);
        }

        let (Some(first), true) = (first_idx, visible_count > 2) else {
            continue;
        };
        if subordinate_seen && !tokens[first].has_pos_tag_starting_with("V") {
            continue;
        }
        let needs_q = close_q.is_some_and(|c| c > first && !(open_q_idx < c));
        let needs_e = close_e.is_some_and(|c| c > first && !(open_e_idx < c));
        if needs_q && needs_e {
            continue;
        }
        let s = if needs_q {
            "¿"
        } else if needs_e {
            "¡"
        } else {
            continue;
        };
        if tokens[first].has_pos_tag("_english_ignore_") {
            continue;
        }
        let start = sentence.offset + tokens[first].start_pos;
        let end = sentence.offset + tokens[first].end_pos();
        matches.push(
            Match::new(
                QUESTION_MARK_RULE_ID,
                Option::<String>::None,
                "Agrega un signo de puntuación.",
                Option::<String>::None,
                TextRange::new(start, end),
                vec![Suggestion {
                    value: format!("{s}{}", tokens[first].surface()),
                    short_description: None,
                }],
                "TYPOGRAPHY",
                "Tipografía",
            )
            .with_metadata("Falta un signo de puntuación", "typographical", 0),
        );
    }
    matches
}

// ---------------------------------------------------------------------------
// SpanishWordRepeatBeginningRule (`SPANISH_WORD_REPEAT_BEGINNING_RULE`)
// ---------------------------------------------------------------------------

pub const WORD_REPEAT_BEGINNING_RULE_ID: &str = "SPANISH_WORD_REPEAT_BEGINNING_RULE";
pub const WORD_REPEAT_BEGINNING_DESCRIPTION: &str =
    "Dos frases consecutivas comienzan con la misma palabra.";
const WRB_SHORT_ADV: &str = "Dos frases consecutivas comienzan con el mismo elemento.";
const WRB_SHORT_WORD: &str = "Tres frases consecutivas comienzan con la misma palabra.";
const WRB_THESAURUS: &str = "Considere reescribir la frase o usar un sinónimo.";

/// The Java sets iterate in `HashSet` bucket order (capacity 16); these
/// lists are that iteration order.
const ADD_ADVERBS: [&str; 5] = [
    "Adicionalmente",
    "También",
    "Asimismo",
    "Además",
    "Igualmente",
];
const CONTRAST_CONJ: [&str; 3] = ["Pero", "Empero", "Mas"];
const EMPHASIS_ADVERBS: [&str; 4] = [
    "Claramente",
    "Obviamente",
    "Definitivamente",
    "Absolutamente",
];
const EXPLAIN_ADVERBS: [&str; 4] = [
    "Específicamente",
    "Particularmente",
    "Concretamente",
    "Precisamente",
];
const PERSONAL_PRONOUNS: [&str; 12] = [
    "yo",
    "tú",
    "él",
    "ella",
    "nosostros",
    "nosotras",
    "vosotros",
    "vosotras",
    "ellos",
    "ellas",
    "usted",
    "ustedes",
];
const EXCEPCIONS_START: [&str; 12] = [
    "el",
    "la",
    "los",
    "las",
    "punto",
    "artículo",
    "módulo",
    "parte",
    "sesión",
    "unidad",
    "tema",
    "n",
];
const SENTENCE_EXCEPCIONS: [&str; 4] = ["por un", "por otro", "por otra", "por una"];

fn wrb_is_adverb(tr: &AnalyzedTokenReadings) -> bool {
    if tr.has_pos_tag("RG") || tr.has_pos_tag("LOC_ADV") {
        return true;
    }
    let tok = tr.surface();
    ADD_ADVERBS.contains(&tok)
        || CONTRAST_CONJ.contains(&tok)
        || EMPHASIS_ADVERBS.contains(&tok)
        || EXPLAIN_ADVERBS.contains(&tok)
}

fn wrb_is_exception(token: &str) -> bool {
    matches!(token, ":" | "–" | "-" | "✔️" | "➡️" | "—" | "⭐️" | "⚠️")
        || token.chars().next().is_some_and(|c| c.is_ascii_digit())
        || EXCEPCIONS_START.contains(&token.to_lowercase().as_str())
}

fn wrb_suggestions(tr: &AnalyzedTokenReadings) -> Vec<String> {
    let tok = tr.surface();
    let lower = tok.to_lowercase();
    if PERSONAL_PRONOUNS.contains(&lower.as_str()) {
        return vec![
            format!("Además, {lower}"),
            format!("Igualmente, {lower}"),
            format!("No solo eso, sino que {lower}"),
        ];
    }
    if ADD_ADVERBS.contains(&tok) {
        let mut out: Vec<String> = ADD_ADVERBS
            .iter()
            .filter(|a| **a != tok)
            .map(|a| (*a).to_string())
            .collect();
        out.push("Así mismo".to_string());
        return out;
    }
    if CONTRAST_CONJ.contains(&tok) {
        return vec![
            "Aun así".to_string(),
            "Por otra parte".to_string(),
            "Sin embargo".to_string(),
        ];
    }
    if EMPHASIS_ADVERBS.contains(&tok) {
        return EMPHASIS_ADVERBS
            .iter()
            .filter(|a| **a != tok)
            .map(|a| (*a).to_string())
            .collect();
    }
    if EXPLAIN_ADVERBS.contains(&tok) {
        return EXPLAIN_ADVERBS
            .iter()
            .filter(|a| **a != tok)
            .map(|a| (*a).to_string())
            .collect();
    }
    Vec::new()
}

/// `SpanishWordRepeatBeginningRule.match` over all sentences (text level,
/// `tags="picky"`).
pub fn word_repeat_beginning(sentences: &[AnalyzedSentence]) -> Vec<Match> {
    let mut rule_matches = Vec::new();
    let mut last_token = String::new();
    let mut before_last_token = String::new();
    let mut prev_sentence: Option<&AnalyzedSentence> = None;
    for sentence in sentences {
        if SENTENCE_EXCEPCIONS
            .iter()
            .any(|e| sentence.text.to_lowercase().starts_with(e))
        {
            prev_sentence = None;
            continue;
        }
        let tokens: Vec<&AnalyzedTokenReadings> = sentence
            .tokens
            .iter()
            .filter(|t| !t.is_whitespace || t.is_sentence_start || t.is_sentence_end)
            .collect();
        let mut token = String::new();
        if tokens.len() > 1 {
            token = tokens[1].surface().to_string();
            if tokens.len() > 3 {
                let mut is_word = true;
                if token.chars().count() == 1 {
                    is_word = token.chars().next().is_some_and(char::is_alphabetic);
                }
                if is_word
                    && last_token == token
                    && !wrb_is_exception(&token)
                    && !wrb_is_exception(tokens[2].surface())
                    && !wrb_is_exception(tokens[3].surface())
                    && prev_sentence.is_some_and(ends_like_sentence)
                {
                    let short_msg = if wrb_is_adverb(tokens[1]) {
                        Some(WRB_SHORT_ADV)
                    } else if before_last_token == token {
                        Some(WRB_SHORT_WORD)
                    } else {
                        None
                    };
                    if let Some(short_msg) = short_msg {
                        let msg = format!("{short_msg} {WRB_THESAURUS}");
                        let start_pos = tokens[1].start_pos;
                        let end_pos = start_pos + token.len();
                        rule_matches.push(
                            Match::new(
                                WORD_REPEAT_BEGINNING_RULE_ID,
                                Option::<String>::None,
                                msg,
                                Some(short_msg.to_string()),
                                TextRange::new(
                                    sentence.offset + start_pos,
                                    sentence.offset + end_pos,
                                ),
                                wrb_suggestions(tokens[1])
                                    .into_iter()
                                    .map(|value| Suggestion {
                                        value,
                                        short_description: None,
                                    })
                                    .collect(),
                                "REPETITIONS_STYLE",
                                "Repeticiones",
                            )
                            .with_metadata(WORD_REPEAT_BEGINNING_DESCRIPTION, "style", 0)
                            .with_picky(true),
                        );
                    }
                }
            }
        }
        before_last_token = last_token;
        last_token = token;
        prev_sentence = Some(sentence);
    }
    rule_matches
}

fn ends_like_sentence(sentence: &AnalyzedSentence) -> bool {
    let trimmed = sentence.text.trim();
    trimmed.len() > 1
        && trimmed
            .chars()
            .last()
            .is_some_and(|c| matches!(c, '.' | '?' | '!'))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mk(s: &str, pos: Option<&str>) -> AnalyzedTokenReadings {
        let mut tr = AnalyzedTokenReadings::new(vec![lt_core::AnalyzedToken::new(
            s,
            None::<String>,
            pos.map(str::to_string),
        )]);
        tr.raw_byte_len = s.len();
        tr
    }

    #[test]
    fn onsets_cover_rg_adverbs_and_interrogatives() {
        assert!(is_onset(&mk("cómo", Some("RG"))));
        assert!(is_onset(&mk("como", Some("RG"))));
        assert!(is_onset(&mk("qué", None)));
        assert!(is_onset(&mk("cuándo", Some("RG"))));
        assert!(!is_onset(&mk("estás", Some("VAIP2S0"))));
        assert!(!is_onset(&mk("hola", Some("I"))));
    }
}
