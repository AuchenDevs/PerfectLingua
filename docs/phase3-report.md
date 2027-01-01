# Phase 3 — Minimal Language Deployment Report

Date: 2026-12-31 (UTC)  
Host: `bench-host` (Oracle Ampere, `aarch64`, 4 × Neoverse-N1, 24 GB RAM, no swap)  
Working copy: `/path/to`  
Production Java (PID 829, port 8081) is on a different host and was NOT touched; no production cutover, firewall,
DNS, or Tailscale changes were made.

## 1. Outcome and recommendation

The minimal service supports only **Spanish (Spain) `es-ES`**, **Catalan (Spain, standard) `ca-ES`**, and
**Australian English `en-AU`**. It was rebuilt as a statically linked AArch64 binary, its runtime data was pruned
from 388 MB to 55 MB, unused data was archived with hashes/provenance/licensing/restoration, the three-language
cache was tuned, Spanish proofreading coverage was expanded, Catalan golden parity was re-verified on ARM, and the
vanilla LanguageTool browser extension was tested against the minimal service.

**Production readiness recommendation: READY WITH DOCUMENTED LIMITATIONS** — the minimal service is operational
and validated for the three languages on ARM64, subject to the limitations in section 11 (notably the unavailable
exact July production Java jar and the intentional Spanish extra matches). Do not cut over or modify production
networking without separate approval.

## 2. Minimal language dependency map

### 2.1 API contract (measured on final binary)

`GET /v2/languages` returns exactly:

```json
[
  {"code":"ca","longCode":"ca-ES","name":"Catalan"},
  {"code":"en","longCode":"en-AU","name":"English (Australian)"},
  {"code":"es","longCode":"es-ES","name":"Spanish"}
]
```

- Aliases preserved/resolved: `es` -> `es-ES`, `ca` -> `ca-ES`, `en` -> `en-AU`; canonical codes work.
- Explicit excluded codes return HTTP 400 with the supported-codes message: `en-US`, `en-GB`,
  `ca-ES-valencia`, `ca-ES-balear`, `es-AR` (tested).
- `language=auto` detection is restricted to the three allowed base languages; measured results:
  Spanish text -> `es-ES` (confidence 0.987, source `ngram`), Catalan text -> `ca-ES` (0.912, `ngram`),
  English text -> `en-AU` (0.791, `ngram`), including requests without `preferredVariants`.
- Browser extension payloads with `preferredVariants` containing unsupported entries (e.g. `de-DE`, `pt-BR`,
  or a stale `en-US` in Catalan/Spanish tests) are accepted and resolved to the three supported variants.
- `en-AU` picky mode: default check of `I just drank 3 pints.` returns no match; `level=picky` returns
  `METRIC_UNITS_EN_IMPERIAL` with `3 pints (1.7 l)` / `3 pints (1.7 litres)` suggestions (matches Java en-AU
  5/5 exact in the unit oracle comparison, `results/phase3/unit_conversion_final.json`).
- Evidence: `results/phase3/api_checks.json`.

### 2.2 Active runtime data per language

Active manifest after archiving: **157 files, 53.52 MiB manifest bytes**; on-disk data directory **55 MB**; 162
on-disk files include README/manifest/release metadata and compile-time markers.

| Area | Active files | Manifest size | Key runtime resources |
|---|---:|---:|---|
| `ca/` | 48 | 22.50 MiB | `ca-ES.dict/.info`, `ca-ES_synth`, `ca/spelling/ca-ES_spelling*`, `ca/rules/grammar.xml` and common rules (incl. `replace_balearic.txt` required by standard ca-ES), `ca/disambiguation.xml`, `ca/words/*`, `ca/hunspell/*` |
| `en/` | 60 | 22.42 MiB | `en_AU.dict/.info`, `spelling_en-AU.txt`, common English hunspell lists, `en_US.dict/.info` (P1.6 filter environment), `english.dict/synth`, `en/models/*`, `en/rules/grammar.xml + en-AU/grammar.xml` and common rules, `en/words/*` incl. `en-US-GB.txt` |
| `es/` | 37 | 7.78 MiB | `es-ES.dict/.info`, `es-ES_synth`, `es/rules/grammar.xml + local.xml + style.xml` and common tables, `es/disambiguation.xml`, `es/words/*`, `es/hunspell/*` |
| `core/` | 4 | 0.71 MiB | `segment.srx`, `spelling_global.txt`, `disambiguation-global.xml`, `Roman.sor` (shared) |
| `messages/` | 4 | 0.06 MiB | base + `en`, `es`, `ca` bundles only |
| `schemas/` | 4 | 0.04 MiB | shared rule/pattern XSDs |

Additional active non-manifest files: `README.md`, `manifest.json`, `pypi-version(s).json`, and
`nrd/detection/markers.txt` (compile-time `include_str!` in `lt-http`/`lt-wasm`; kept even though Nordum is not
served). Machine-readable map: `results/phase3/minimal_dependency_map.json`.

**Important Catalan finding:** `ca/rules/replace_balearic.txt` is **required by standard `ca-ES` parity**.
Java's standard Catalan rule set includes `CA_SIMPLE_REPLACE_BALEARIC_*`; removing this file caused 14
only-Java/14 only-Rust mismatches on the 25,667-line golden. It was restored to active data; only actual variant
data (`ca/rules/ca-ES-valencia/**`, `ca/rules/coherency-valencia.txt`) is archived. With the file retained,
standard `ca-ES` is back to 0/0/0 and the Valencia/Balear HTTP variants are rejected (400).

### 2.3 Source dependency graph and compiled vs dynamic resources

`cargo tree -p lt-cli`:

- `lt-cli` -> `lt-http`, `lt`, `lt-core`, `lt-data`, `lt-pattern`, `lt-disambig`, `lt-tokenize`, plus tokio/serde/clap.
- `lt` -> `lt-core`, `lt-tokenize`, `lt-tagger`, `lt-spell`, `lt-chunk`, `lt-disambig`, `lt-data`,
  `lt-lindera`, `lt-pattern`, regex/fancy-regex, aho-corasick, rustc-hash, unicode-normalization, fasttext-pure-rs.
- `lt-http` -> axum/tokio/serde/regex + `lt`/`lt-core`; embeds the fastText detection model in `crates/lt/assets`
  and the Nordum markers via compile-time include.

**Statically compiled:** all language Rust modules in `crates/lt/src/lib.rs` (`mod` declarations for all 38
`Lang` values), the monolithic `pipeline.rs` (~636 KB) with all language constructors/branches, shared grammar,
matcher, tokenizer, tagger, speller and detection crates, and language checks/filters. The workspace has **no
per-language Cargo feature flags**; every language module is compiled into every binary.

**Dynamically loaded:** per-language data from `LT_DATA_DIR` (rules, dictionaries, taggers, models, word lists,
messages, disambiguation) at engine build time; engines are built lazily on first check for a canonical long code
and kept in an LRU cache (`LT_MAX_ENGINES`). Unused language data in the data directory is never loaded.

**Language-local vs shared:** `es/`, `ca/`, `en/` data and their Rust modules are language-local; `core/`,
`messages/` base bundles, shared crates (`lt-*/`), `lt-pattern`, `lt-tokenize`, `lt-tagger`, `lt-spell`,
`lt-disambig`, `lt-chunk`, detection models and the shared `Pipeline` are shared infrastructure.

## 3. Archived resources and restoration

Archive location (outside active runtime directory):
`/path/to/archive/unused-language-data/`

- Archived files: **916**, **345,779,135 bytes (329.76 MiB)**; archive directory 334 MB on disk.
- Original manifest before pruning: 1,039 files / 376.54 MiB; disk 388 MB.
- Active manifest after pruning: 157 files / 53.52 MiB; disk 55 MB.
- Layout: `files/<original relative path>` preserves original filenames and directory structure.
- `manifest.json`: original path, archive path, SHA-256, size, upstream path/coords, license fields,
  `license_verified`, `license_source`, and archive reason for every archived file.
- `provenance.json`: flat license/provenance index for all 916 archived files.
- `restore.py`: verifies every archived SHA-256, copies files back to `PerfectLingua/data`, merges manifest entries,
  updates `file_count`.
- `README.md`: archive contents, licenses/provenance pointers, restoration procedure.

All **916/916 archived SHA-256 hashes verified**; `restore.py` passes syntax check. Archived categories: all
out-of-scope language modules (`ar`, `ast`, `be`, `br`, `crh`, `da`, `de`, `el`, `eo`, `fa`, `fr`, `gl`, `gn`,
`is`, `it`, `ja`, `km`, `lt`, `ml`, `nl`, `nn`, `no`, `pl`, `pt`, `ro`, `ru`, `sk`, `sl`, `sr`, `sv`, `ta`,
`tl`, `uk`, `zh`), most of `nrd`, `data/detection/**` training corpus, unused message bundles, excluded
English variant dictionaries/rules/L2 files, and Valencia variant files. Shared `core/`, `schemas/`, and all
resources required by the three active languages remained active.

Restoration (only when widening scope; update `LT_LANGUAGES` and use a full build):

```sh
python3 /path/to/archive/unused-language-data/restore.py
```

or manually copy `archive/unused-language-data/files/.` into `PerfectLingua/data/` and merge archived `files`
entries from archive `manifest.json`. Original full source and data also remain recoverable from Git history.

## 4. Minimal build / source-module pruning experiment

Two statically linked AArch64 release binaries were built from the same source with clean target directories:

| Build | Size (bytes) | Clean build time | Ready to listen | Idle RSS | RSS after 3 engines | Peak RSS (probe) | First check es / ca / en-AU |
|---|---:|---:|---:|---:|---:|---:|---|
| Full build (no feature) | 17,976,928 | 226 s | 0.0118 s | 7.7 MB | 834.8 MB | 834.8 MB | 0.604 / 1.226 / 1.219 s |
| `--features minimal-languages` | 17,977,096 | 228 s | 0.0157 s | 7.8 MB | 834.1 MB | 834.1 MB | 0.596 / 1.207 / 1.210 s |

The minimal feature only changes the compile-time default allowlist when `LT_LANGUAGES` is unset; it does **not**
remove compiled language modules. SHA-256 of final deployed minimal static binary:
`40db21ae80bcfd717441ecbf29ab7f5522d81f633cf97741b405a04576e25303` (18 MB on disk, static EXEC AArch64).
The full build source comparison is preserved in `results/phase3/minimal_build_compare.json`.

**Symbol-size audit of final binary (nm -S, stripped/inlined approximation; `results/phase3/binary_symbols.json`):**
text/symbol total ~13.7 MB. Largest language-specific symbol groups: German ~1.31 MB, Catalan ~0.45 MB,
Ukrainian ~0.43 MB, French ~0.17 MB, then smaller modules; `lt::pipeline` ~0.77 MB; shared deps/runtime/std/regex
dominate. There is no existing feature flag to exclude these modules, and the shared `Pipeline` references them
through runtime language branches.

**Decision:** do **not** archive or delete source modules. A true source-pruned build would require refactoring the
monolithic `Pipeline` and every language branch/struct field; the experiment shows compile-time language
configuration yields **no binary-size, build-time, startup, or RAM benefit**, and unused languages are already
dynamically unloaded/not loaded at runtime. Full source remains intact and recoverable in Git history.

## 5. Memory before and after data pruning

Measured with final minimal binary, `TOKIO_WORKER_THREADS=2`, `LT_MAX_ENGINES=3`, all three engines loaded
(`results/phase3/pruning_memory_compare.json`):

| Data tree | Ready | Idle RSS | RSS after all 3 loaded | Peak RSS | First checks es / ca / en-AU |
|---|---:|---:|---:|---:|---|
| Full data before pruning (387 MB) | 0.0053 s | 10.1 MB | 835.3 MB | 848.0 MB | 0.569 / 1.191 / 1.212 s |
| Pruned active data (55 MB) | 0.0015 s | 9.5 MB | 834.7 MB | 834.7 MB | 0.577 / 1.200 / 1.204 s |

Memory and startup are effectively unchanged (within sampling noise); pruning reduces disk footprint by 333 MB
and removes unused attack surface/data, while RAM is determined by which engines are loaded, not by unused files.
Under load in the cache benchmark, cap-3 peak RSS was 875.8 MB.

## 6. Cache-size comparison (`LT_MAX_ENGINES`, final minimal binary)

Configuration: `TOKIO_WORKER_THREADS=2`, concurrency 4 (4 browser tabs/workers), short+paragraph documents from
the three benchmark corpora, 8 s measured window after 2 s pattern warm-up. All requests succeeded (0 errors).
`results/phase3/cache_bench.json`.

| Cap | RSS after loading 3 seq. | Peak RSS | es-heavy rps / p95 | ca-heavy rps / p95 | switch es/ca rps / p95 | switch en/others rps / p95 | multi-tab rps / p95 |
|---:|---:|---:|---:|---:|---:|---:|---:|
| 1 | 748.2 MB | 1,556.8 MB | 7.1 / 2,325.7 ms | 8.0 / 2,334.4 ms | 5.5 / 1,053.9 ms | 4.5 / 1,270.8 ms | 2.4 / 3,338.6 ms |
| 2 | 829.3 MB | 1,499.9 MB | 27.4 / 1,132.7 ms | 29.9 / 870.8 ms | 116.8 / 72.8 ms | 10.0 / 1,063.7 ms | 22.5 / 1,238.6 ms |
| **3** | **835.6 MB** | **875.8 MB** | **115.5 / 86.8 ms** | **138.6 / 60.4 ms** | **124.5 / 70.4 ms** | **167.6 / 65.7 ms** | **146.0 / 58.2 ms** |
| 4 | 834.9 MB | 876.1 MB | 114.4 / 97.1 ms | 136.5 / 59.7 ms | 123.2 / 71.9 ms | 160.8 / 69.7 ms | 145.1 / 56.6 ms |

Cap 1 and cap 2 thrash: every missing language rebuild takes ~0.5–1.2 s, collapsing throughput and inflating p95
(and allocator/rebuild churn pushes peak RSS to ~1.5 GB). Cap 3 holds all three required engines simultaneously and
is the smallest stable cap; cap 4 is statistically identical with no benefit. **Selected `LT_MAX_ENGINES=3`.**

## 7. Spanish proofreading results (`es-ES`)

### 7.1 Expanded differential testing

1. **Full upstream example corpus** `es-full.txt` (7,056 lines) against pinned Java golden on final binary:
   Java 3,979 matches, Rust 3,990; only-Java 0; only-Rust 11; field diffs 0; missing lines 0. Rust 20.27 s.
2. **New curated proofreading corpus** `corpus_es_proofreading.json` (537 records, generator
   `tools/build_es_proofreading_corpus.py`): 191 deliberate mistakes, 321 clean controls, 25 regional probes across
   agreement (126), demonstratives (52), false positives (54), gender/number (38), prepositions (30), punctuation
   (43), regional vocabulary (25), spelling/accents (106), suggestion quality (18), verb conjugation (45).
   Differential on final binary: Java 150 matches, Rust 161; **all 11 differences are the intentional
   `AGREEMENT_DEMONSTRATIVE_VERB` true positives**; 0 only-Java, 0 field diffs on shared matches, 0 diffs in
   spelling/agreement/prepositions/punctuation/gender/verb categories.
3. **Label-based quality on the curated corpus:** 321 clean controls -> **0 flagged by either engine**;
   25 regional/dialect probes -> **0 flagged by either engine** (Spain `coche/ordenador/móvil/zumo/piso` and
   Latin-American `carro/computadora/celular/jugo/departamento` all accepted); 191 deliberate mistakes -> Java
   detects 121 (63.4%), Rust detects 132 (69.1%) thanks to the 11 extra true positives; the remaining errors are
   shared misses (false negatives) in both engines, e.g. simple number agreement like `El niño juegan...`,
   `Muchas personas trabaja...`, and several subjunctive/tense errors. These are candidates for future
   Spanish-specific rules, not Rust regressions.
4. **Suggestion quality:** for all shared matches, Rust and Java suggestions are byte-identical (field diffs 0);
   spelling probes returned the expected corrections (`mensage -> mensaje`, accents, `haber/a ver`, etc.).
   Formal suggestion delta is 0 on the differential sets; human suggestion limitation noted below for two
   demonstrative cases.

### 7.2 The 11 Rust-only `AGREEMENT_DEMONSTRATIVE_VERB` matches

Source: hand-authored `es/rules/local.xml` (documented in `docs/differences.md` #8). Pinned Java reports none
because its subject-verb rule requires a following full noun phrase; Rust flags sentence-initial demonstrative
subject + mismatched verb. Independent linguistic validation of all 11
(`results/phase3/es_11_rust_only_validation.json`):

| ID in proofreading corpus | Sentence | Error type | Verdict | Suggested correction |
|---|---|---|---|---|
| es_0001 | Estos es un problema. | plural demonstrative + singular verb | ungrammatical | son (correct) |
| es_0003 | Estas es muy buenas. | plural + singular | ungrammatical | son (correct) |
| es_0005 | Esos está muy buenos. | plural + singular | ungrammatical | están (correct) |
| es_0007 | Aquellos tiene sed. | plural + singular | ungrammatical | tienen (correct) |
| es_0009 | Esta son muy buena. | singular + plural | ungrammatical | es (correct) |
| es_0011 | Ese son un problema. | singular + plural | ungrammatical | es (correct) |
| es_0013 | Esa son las razones. | singular demonstrative + plural verb/predicate | ungrammatical | suggested `es` -> *Esa es las razones* is still wrong; **suggestion-quality limitation** (correct: *Esas son las razones*) |
| es_0015 | Este están muy bueno. | singular + plural | ungrammatical | está (correct) |
| es_0017 | Esta tienen sed. | singular + plural | ungrammatical | tiene (correct) |
| es_0019 | Este son un problema. | singular + plural | ungrammatical | es (correct) |
| es_0021 | Este son los motivos. | singular + plural predicate | ungrammatical | suggested `es` -> *Este es los motivos* is still wrong; **suggestion-quality limitation** (correct: *Estos son los motivos*) |

All 11 matches are valid true positives and are retained as justified improvements. 9/11 suggestions are fully
correct; the 2 imperfect suggestions occur when the predicate is a plural noun phrase and the marker only covers the
verb — a clear follow-up for Spanish suggestion generation, not a reason to drop the matches. Regional vocabulary
and false-positive controls showed no false positives.

## 8. Catalan regression (standard `ca-ES`)

- Full golden on final minimal static binary with pruned data: **25,667 lines; Java 18,913 matches, Rust 18,913;
  only-Java 0; only-Rust 0; field diffs 0; missing lines 0** (`results/phase3/catalan_regression.txt`).
  Runtime 72.83 s wall, 4m45.6 s user CPU (`--lines --jobs 4`).
- Valencia/Balear HTTP variants: 400 (excluded from API and archived); no extra Catalan-variant work performed.
- `ca/rules/replace_balearic.txt` retained because standard `ca-ES` parity depends on it; removing Valencia-only
  files does not affect standard Catalan after retaining that required rule. `ca-ES` engine initializes and runs
  the full golden with the pruned data tree.

## 9. Australian English (`en-AU`) compatibility audit

Official Java source audit (`AustralianEnglish.java`, `English.java`, `MorfologikAustralianSpellerRule.java`,
`UnitConversionRuleImperial.java`):

- `AustralianEnglish` extends `English`, overrides the default speller to
  `MorfologikAustralianSpellerRule` (`/en/hunspell/en_AU.dict`, plain-text `en/hunspell/spelling_en-AU.txt`,
  US-English map `en/en-US-GB.txt`) and adds `UnitConversionRuleImperial` in `getRelevantRules`.
- It adds **no Australian variant replace rule** (unlike `BritishEnglish`'s `BritishReplaceRule` or
  `AmericanEnglish`'s US replace rule); it inherits common English simple-replace rules. Rust's
  `simple_replace.rs` `Some("en-AU") => {}` matches this official behavior; the earlier Phase 2 note is
  therefore a non-gap, verified against Java source and runtime.

Measured differential on `corpus_en_au_audit.json` (153 docs: 62 clean Australian forms, 9 grammar context,
2 grammar controls, 47 deliberate misspellings, 33 US-form probes) on final binary:

- **0 Java-vs-Rust diffs**; 82 matches each; Java 6.57 s vs Rust 1.93 s.
- 47/47 misspellings flagged identically with correct suggestions (e.g. `recieve -> receive`, `seperate ->
  separate`, `definately -> definitely`, `accomodate -> accommodate`, `goverment -> government`).
- 28/33 US forms flagged identically by both with Australian suggestions: `color -> colour`,
  `neighbor -> neighbour`, `organize -> organise`, `realize -> realise`, `recognize -> recognise`,
  `center -> centre`, `theater -> theatre`, `favorite -> favourite`, `behavior -> behaviour`, `analyze ->
  analyse`, `traveling -> travelling`, `canceled -> cancelled`, etc. Five probes (`license`, `program`,
  `gray`, `tire`, `curb`) are accepted by both (valid AU forms / dictionary behavior).
- Valid Australian forms `colour, colours, coloured, neighbour(s), neighbourhood, organise, organised,
  organisation, realise, realised, recognise, recognised, centre, litre, theatre, favourite, behaviour, honour,
  labour, flavour, harbour, humour, analyse, defence, offence, licence, practise, travelling, travelled, cancelled,
  modelling, jewellery, cheque, grey, tyre, kerb, mum, mobile, petrol, lift, flats, biscuits, lorry, queue,
  holiday` are clean.
- Two shared flags on clean-assumption strings are official Java behavior, identical in Rust: `programme` is
  flagged by the en-AU speller as a spelling mistake (suggestions `programmed/programmer/program me`), and
  `cafe` triggers `CAFE_DIACRITIC -> café`. They are documented parity quirks, not Rust-specific regressions.
- Picky unit conversion on `en-AU` matches Java exactly (5/5 on the unit oracle; browser check returns
  `METRIC_UNITS_EN_IMPERIAL`). No claim of complete native Java parity beyond tested corpora is made.

## 10. Browser extension compatibility (vanilla LanguageTool extension)

Extension: official unpacked Chrome extension v11.5.0 in Playwright Chromium on ARM64, against the final minimal
service on `127.0.0.1:8082`. Evidence/screenshots: `results/phase3/browser/evidence.json` and PNGs.

| Case | Request | Server result | UI result |
|---|---|---|---|
| Options UI | select en-AU / ca-ES in extension options | storage `enVariant=en-AU`, `caVariant=ca-ES` | persisted |
| Catalan | `language=auto`, `level=picky`, preferredVariants includes ca-ES | `ca-ES`, `CONCORD_SUBJECTE_VERB`, suggestion `va` | errors badge |
| Spanish | `language=auto`, `level=picky` | `es-ES`, `MORFOLOGIK_RULE_ES`, suggestion `mensaje` | errors badge |
| Australian English | `enVariant=en-AU`; auto detection | `en-AU`; grammar errors + `MORFOLOGIK_RULE_EN_AU` on `recieve`/`teh`; `colour` clean | errors badge 4 |
| Australian suggestions | click error + toolbar | suggestions `These`, `is`, `receive`, `the` | "Suggestions" card with grammar/spelling messages and suggestion buttons |
| Picky mode | `level=picky` | `METRIC_UNITS_EN_IMPERIAL` on `I just drank 3 pints.` with 1.7 l suggestions | errors badge |
| Ignored rules | `ignoredRules=[THIS_NNS]` | server returns THIS_NNS + PLURAL_VERB_AFTER_THIS; extension allowlist sends only `OXFORD_SPELLING_Z_NOT_S` in `disabledRules` | client-side ignored rule filtered: badge 2 -> 1 |
| Local personal dictionary | `dictionary=['testt']` | server flags `MORFOLOGIK_RULE_EN_AU` | client-side dictionary filters it; toolbar "no errors" |
| Language detection | auto detection for ca/es/en text | ca-ES/es-ES/en-AU | correct language/selection |

Request evidence from the real extension: `language=auto`, `level=picky`, `preferredVariants=en-AU,de-DE,pt-BR,ca-ES`
(or the extension default with `en-US` until options are set), `preferredLanguages=en`, `disabledRules=WHITESPACE_RULE`.
The minimal server ignores unsupported preferred variants and resolves supported detections correctly. No custom
extension was introduced.

Limitations: vanilla extension options still statically display excluded variants (en-US, en-GB, other English
variants, ca-ES-valencia); production configuration must select `en-AU` and `ca-ES` (unsupported explicit codes
server-side return 400). Client-side ignored rules/local dictionary work; the server's `/v2/words*` API remains
unimplemented (POST 501, GET 405), so account/server-side dictionaries are not supported. Headless Playwright
Chromium was used, not a manual Chrome/Firefox GUI pass.

## 11. Limitations and open items

1. **Exact July production Java jar unavailable on this host** (Phase 2 limitation persists): parity is proven
   against pinned upstream snapshot `622328535865050c077ccb64cabb5fad77038bc4` (6.9-SNAPSHOT) and probed against
   public LT 6.6; version drift matters. Run the same differential against the exact production jar before approved
   cutover.
2. **Spanish intentional extras:** 11 Rust-only `AGREEMENT_DEMONSTRATIVE_VERB` true positives (validated above);
   need product acceptance of Rust being more correct; 2 of 11 have imperfect single-token verb suggestions when
   the predicate is plural.
3. **Shared Spanish misses:** 121/191 deliberate mistakes detected by both engines; missing patterns (simple
   subject-verb number, subjunctive/tense) are future Spanish rule work, not regressions.
4. **Data/source pruning:** data footprint reduced to 55 MB; source modules are not pruned because no measurable
   binary/RAM benefit from build configuration, and true removal requires risky monolith refactoring. Full source
   is recoverable in Git; archived data requires `restore.py` to widen scope.
5. **Vanilla extension catalogue:** static options still list excluded variants; configure en-AU/ca-ES. Custom
   dictionary API and `/v2/configinfo` gap remain (configinfo requires a language parameter / reduced shape).
6. **HTTP message markup:** Phase 2 observed some shared-rule message differences (`<suggestion>` vs curly quotes)
   between Java HTTP and Rust HTTP; rule IDs, ranges and suggestions match, and browser rendering is correct.
7. **No cutover:** production Java, port 8081, networking, firewall and Tailscale were untouched.

## 12. Deployment and rollback

Artifacts in repo/workspace:
- `bin/lt-cli` — final static minimal AArch64 binary (SHA-256 `40db21ae80bcfd717441ecbf29ab7f5522d81f633cf97741b405a04576e25303`).
- `deploy/perfectlingua.service` and `deploy/perfectlingua.env` — user systemd unit on loopback `127.0.0.1:8082`,
  env: `LT_DATA_DIR=.../PerfectLingua/data`, `LT_LANGUAGES=es-ES,ca-ES,en-AU`, `TOKIO_WORKER_THREADS=2`,
  `LT_MAX_ENGINES=3`.
- `deploy/README.md` — install/health/network/archive/browser/rollback notes.
- `archive/unused-language-data/` — archived resources + restore script.
- `docs/phase3-report.md` — this report.

Deploy (only after approval; do not stop production Java):
1. Copy `bin/lt-cli`, active `PerfectLingua/data/`, and `deploy/` files to target path; verify binary hash and
   `LT_LANGUAGES`/data.
2. Install user unit as tested:
   `mkdir -p ~/.config/systemd/user && cp deploy/perfectlingua.service deploy/perfectlingua.env ~/.config/systemd/user/ && systemctl --user daemon-reload && systemctl --user start perfectlingua.service`.
3. Verify health: `curl -fsS http://127.0.0.1:8082/v2/info`; `curl -fsS http://127.0.0.1:8082/v2/languages` must
   show exactly `ca-ES`, `en-AU`, `es-ES`; `ss -ltnp | grep 8082` must show `127.0.0.1:8082` only.
4. Configure extension custom server URL (or approved Tailscale private proxy front) and select en-AU / ca-ES.
5. Do not bind publicly or change networking/Tailscale without approval.

Rollback:
```sh
systemctl --user disable --now perfectlingua.service 2>/dev/null || true
rm -f ~/.config/systemd/user/perfectlingua.service ~/.config/systemd/user/perfectlingua.env
systemctl --user daemon-reload
# restore proxy upstream to production Java 127.0.0.1:8081 if changed, reload proxy
# restore browser extension custom server URL to production endpoint
```
To restore full data after rollback of the minimal deployment: run
`python3 /path/to/archive/unused-language-data/restore.py` (and adjust/remove `LT_LANGUAGES`).

## 13. Final recommendation

**READY WITH DOCUMENTED LIMITATIONS** — minimal three-language service (`es-ES`, `ca-ES`, `en-AU`) is validated
on ARM64 for the stated scope; resolve the exact-production-jar differential and accept/document the intentional
Spanish changes and extension/API limitations before any approved production cutover.
