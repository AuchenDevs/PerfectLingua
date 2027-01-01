//! Keyboard-aware spelling suggestion reranking.
//!
//! Candidate generation stays with Morfologik. When `LT_KEYBOARD_RERANK=1`, the
//! generated candidates are re-ordered with a weighted Damerau-Levenshtein
//! distance tuned to physical QWERTY geometry: adjacent-key substitutions and
//! adjacent transpositions are cheap, repeated-key slips and missing spaces are
//! cheaper than unrelated edits, and missing diacritics are cheaper still.

use std::sync::OnceLock;

fn enabled() -> bool {
    static FLAG: OnceLock<bool> = OnceLock::new();
    *FLAG.get_or_init(|| {
        matches!(
            std::env::var("LT_KEYBOARD_RERANK").as_deref(),
            Ok("1") | Ok("true") | Ok("yes")
        )
    })
}

const ROWS: [&str; 4] = ["1234567890-=", "qwertyuiop[]", "asdfghjkl;'", "zxcvbnm,./"];
const OFFSETS: [f32; 4] = [0.0, 0.35, 0.6, 1.1];

fn key_pos(c: char) -> Option<(f32, f32)> {
    let c = c.to_ascii_lowercase();
    for (row, text) in ROWS.iter().enumerate() {
        if let Some(index) = text.chars().position(|k| k == c) {
            return Some((OFFSETS[row] + index as f32, row as f32));
        }
    }
    None
}

fn fold_diacritic(c: char) -> char {
    match c {
        'á' | 'à' | 'ä' | 'â' | 'ã' | 'å' => 'a',
        'é' | 'è' | 'ë' | 'ê' => 'e',
        'í' | 'ì' | 'ï' | 'î' => 'i',
        'ó' | 'ò' | 'ö' | 'ô' | 'õ' => 'o',
        'ú' | 'ù' | 'ü' | 'û' => 'u',
        'ç' => 'c',
        'ñ' => 'n',
        'ý' | 'ÿ' => 'y',
        _ => c,
    }
}

fn is_adjacent(a: char, b: char) -> bool {
    let (Some(pa), Some(pb)) = (key_pos(fold_diacritic(a)), key_pos(fold_diacritic(b))) else {
        return false;
    };
    let d = ((pa.0 - pb.0).powi(2) + (pa.1 - pb.1).powi(2)).sqrt();
    d > 0.01 && d <= 1.45
}

fn subst_cost(a: char, b: char) -> f32 {
    if a == b {
        return 0.0;
    }
    let la = a.to_lowercase().next().unwrap_or(a);
    let lb = b.to_lowercase().next().unwrap_or(b);
    if la == lb {
        return 0.08;
    }
    let fa = fold_diacritic(la);
    let fb = fold_diacritic(lb);
    if fa == fb {
        return 0.18;
    }
    if is_adjacent(fa, fb) {
        return 0.35;
    }
    1.0
}

fn edit_char_cost(c: char, neighbour: Option<char>) -> f32 {
    let c = c.to_lowercase().next().unwrap_or(c);
    if c == ' ' {
        return 1.0;
    }
    if neighbour.is_some_and(|n| n.to_lowercase().next().unwrap_or(n) == c) {
        return 0.35;
    }
    0.9
}

/// Weighted Damerau-Levenshtein distance over physical QWERTY geometry.
pub fn keyboard_distance(input: &str, candidate: &str) -> f32 {
    let a: Vec<char> = input.chars().collect();
    let b: Vec<char> = candidate.chars().collect();
    let n = a.len();
    let m = b.len();
    let mut dp = vec![vec![0.0f32; m + 1]; n + 1];
    for i in 1..=n {
        dp[i][0] = dp[i - 1][0] + edit_char_cost(a[i - 1], i.checked_sub(2).map(|k| a[k]));
    }
    for j in 1..=m {
        dp[0][j] = dp[0][j - 1] + edit_char_cost(b[j - 1], j.checked_sub(2).map(|k| b[k]));
    }
    for i in 1..=n {
        for j in 1..=m {
            let del = dp[i - 1][j] + edit_char_cost(a[i - 1], i.checked_sub(2).map(|k| a[k]));
            let ins = dp[i][j - 1] + edit_char_cost(b[j - 1], j.checked_sub(2).map(|k| b[k]));
            let sub = dp[i - 1][j - 1] + subst_cost(a[i - 1], b[j - 1]);
            let mut best = del.min(ins).min(sub);
            if i > 1
                && j > 1
                && a[i - 1].to_lowercase().eq(b[j - 2].to_lowercase())
                && a[i - 2].to_lowercase().eq(b[j - 1].to_lowercase())
            {
                best = best.min(dp[i - 2][j - 2] + 0.35);
            }
            dp[i][j] = best;
        }
    }
    dp[n][m]
}

/// Reorder suggestions in place, keeping the original order as a small prior.
pub fn rerank_suggestions<T>(
    word: &str,
    items: &mut Vec<T>,
    get_value: impl for<'a> Fn(&'a T) -> &'a str,
) {
    if !enabled() || items.len() < 2 {
        return;
    }
    let current = std::mem::take(items);
    let mut scored: Vec<(f32, usize, T)> = current
        .into_iter()
        .enumerate()
        .map(|(index, item)| {
            let value = get_value(&item);
            let kb = keyboard_distance(word, value);
            // A weak rank prior preserves curated/frequency ordering unless the
            // keyboard edit distance provides clear evidence.
            let score = kb + 0.025 * index as f32;
            (score, index, item)
        })
        .collect();
    scored.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
    *items = scored.into_iter().map(|(_, _, item)| item).collect();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adjacent_key_is_cheaper_than_unrelated_substitution() {
        assert!(keyboard_distance("joches", "noches") < keyboard_distance("joches", "coches"));
        assert!(keyboard_distance("fuebo", "fuego") < keyboard_distance("fuebo", "nuevo"));
    }

    #[test]
    fn transposition_and_missing_diacritic_are_cheap() {
        assert!(keyboard_distance("teh", "the") < 0.5);
        assert!(keyboard_distance("facil", "fácil") < 0.25);
    }
}
