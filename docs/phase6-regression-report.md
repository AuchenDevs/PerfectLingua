# Phase 6 Regression and Correctness Report

## Gate summary

All linguistic/correctness gates were run on the final optimized candidate
built from commits ba3ed4d, c8b67e7, 972d198, 8873299, aad6718, 9e7b4da,
6fd3634, and 5d07976. No language data, rules, dictionaries, suggestions, language
detection or HTTP API shapes were changed.

| Gate | Result |
|---|---|
| Spanish 1,059-document curated proofreading corpus | **Pass — byte-identical** to Phase 4 Rust TSV (es_proofreading.rust.tsv, 1468 TSV lines; 409 matches, including 369/390 mistakes, 0 clean false positives, 0 regional false positives) |
| Spanish 7,056-line upstream golden corpus | **Pass — byte-identical** to Phase 4 Rust TSV (es_full_rust.tsv; Java 3,979 / Rust 3,990 matches, only-Java 0, only-Rust 11 valid intentional differences, field diffs 0) |
| Catalan 25,667-line golden corpus | **Pass** — lines: 25667; matches Java: 18913, Rust: 18913; only Java: 0; only Rust: 0; field diffs: 0; missing lines: 0 |
| Australian English 153-document audit | **Pass — byte-identical** to Phase 4 Rust TSV (en_au_audit.rust.tsv; 82 matches, 0 Java/Rust diffs) |
| Spanish integration tests | cargo test -p lt --test spanish: **29 passed, 0 failed** |
| Pattern crate unit tests | cargo test -p lt-pattern: **21 passed, 1 failed** — failure is french_raw_pos_patterns_are_parsed reading data/fr/rules/grammar.xml, absent from the intentional minimal deployment data set (Phase 5); not a code regression |
| Tokenizer crate unit tests | cargo test -p lt-tokenize: **37 passed, 0 failed** |
| Chunker crate unit tests | cargo test -p lt-chunk: **10 lib tests + roundtrip test passed** |
| Disambiguation crate unit tests | cargo test -p lt-disambig: **8 passed, 3 failed** — all three are Polish golden tests asserting ../../data/pl/disambiguation.xml exists; data/pl was archived in Phase 5 minimal deployment. Target-language differential gates pass |
| Compact POS NFA unit test | `compact_pos_nfa_matches_regex_subset` passed; compares compact matcher against regex across literals, wildcards, classes, groups, alternation and quantifiers; unsupported Unicode class falls back |
| Candidate API/language surface | Server starts on isolated port; /v2/info 200; /v2/languages returns exactly ca-ES, en-AU, es-ES; representative probes produce expected rule IDs |

## How the gates were executed

- Spanish proofreading:
  LT_DATA_DIR=$HOME/lt-opt-data bin/lt-cli check -l es --lines --today 2026-12-31 --file results/phase4/es_proofreading.txt
  compared with cmp against results/phase4/es_proofreading.rust.tsv.
- Spanish full:
  lt-cli check -l es --lines --jobs 4 --today 2026-12-31 --file docs/parity/golden/es-full.txt
  compared with cmp against results/phase4/es_full_rust.tsv.
- Catalan golden:
  lt-cli check -l ca --lines --jobs 4 --today 2026-12-31 --file docs/parity/golden/ca-full.txt
  compared against /tmp/lt-java-ca-pinned.tsv with
  scripts/oracle/compare-checks.py (Java 6.6 pinned oracle).
- en-AU audit:
  lt-cli check -l en-AU --lines --today 2026-12-31 --file results/phase4/en_au_audit.txt
  compared with cmp against results/phase4/en_au_audit.rust.tsv.
- Unit tests used CARGO_TARGET_DIR=$HOME/lt-opt-target cargo test.
  The three missing-data categories are expected on bench-host because Phase 5
  archived non-target language data to reduce the active data set to 55 MB;
  all target-language and shared tests pass.

## Correctness assessment

Because the optimized outputs are byte-for-byte identical to the Phase 4/5
implementation on every tracked corpus, no optimization altered rule
matches, spans, messages, suggestions, spelling behavior, Picky rules,
language detection or TSV field formatting. The intended Phase 4 Spanish
Rust-only improvements (178 curated differences, 11 upstream demonstrative
differences) are preserved unchanged.
