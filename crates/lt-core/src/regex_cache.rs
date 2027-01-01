//! Shared caches for compiled regexes used on the hot checking path.
//!
//! Several ports originally compiled the same pattern on every call. The
//! caches are keyed by the pattern source and hold negative results too, so
//! invalid rule patterns do not retry compilation on every request.

use std::collections::HashMap;
use std::sync::{Arc, OnceLock, RwLock};

type RegexCache = RwLock<HashMap<String, Option<Arc<regex::Regex>>>>;
type FancyCache = RwLock<HashMap<String, Option<Arc<fancy_regex::Regex>>>>;

/// Full-match (`^(?:pattern)$`) `regex::Regex`, cached globally.
pub fn full_match_regex(pattern: &str) -> Option<Arc<regex::Regex>> {
    static CACHE: OnceLock<RegexCache> = OnceLock::new();
    let cache = CACHE.get_or_init(|| RwLock::new(HashMap::new()));
    if let Some(found) = cache
        .read()
        .unwrap_or_else(|e| e.into_inner())
        .get(pattern)
    {
        return found.clone();
    }
    let compiled = regex::Regex::new(&format!("^(?:{pattern})$"))
        .ok()
        .map(Arc::new);
    cache
        .write()
        .unwrap_or_else(|e| e.into_inner())
        .insert(pattern.to_string(), compiled.clone());
    compiled
}

/// Full-match (`^(?:pattern)$`) `fancy_regex::Regex`, cached globally.
pub fn full_match_fancy_regex(pattern: &str) -> Option<Arc<fancy_regex::Regex>> {
    static CACHE: OnceLock<FancyCache> = OnceLock::new();
    let cache = CACHE.get_or_init(|| RwLock::new(HashMap::new()));
    if let Some(found) = cache
        .read()
        .unwrap_or_else(|e| e.into_inner())
        .get(pattern)
    {
        return found.clone();
    }
    let compiled = fancy_regex::Regex::new(&format!("^(?:{pattern})$"))
        .ok()
        .map(Arc::new);
    cache
        .write()
        .unwrap_or_else(|e| e.into_inner())
        .insert(pattern.to_string(), compiled.clone());
    compiled
}
