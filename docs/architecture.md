# Architecture and compatibility audit

This document records the phase-1 audit of PerfectLingua (tag v0.2.8, commit
819dc35, 2026-10-06) and the official LanguageTool resources it is derived
from. The source tree lives in PerfectLingua/; the project-level docs and
machine-readable results live beside it.

## 1. Upstream baseline

| Item | Value |
|---|---|
| Upstream repository | https://github.com/languagetool-org/languagetool.git |
| PerfectLingua pin (upstream.json) | 622328535865050c077ccb64cabb5fad77038bc4 |
| Upstream pin date | 2026-09-27 |
| Reported LT version | 6.9-SNAPSHOT |
| Local production jar | 6.9-SNAPSHOT, build 2026-07-20, commit 4e94fd9 |
| PerfectLingua release used | v0.2.8, tag commit 819dc35, 2026-10-06 |
| Local working branch | lt-compat (from v0.2.8) |

The production Java service is older than the data PerfectLingua vendors. The
committed golden corpus (docs/parity/golden/ca-full.java.tsv) was recaptured
from the pinned 2026-09-27 baseline, which is why offline parity is exact while
a live diff against the local production-build copy shows upstream drift.

## 2. Crate map

| Crate | Responsibility |
|---|---|
| lt-core | Lang/Language metadata, offsets, Match/Suggestion/CheckResult types, language detection gate types |
| lt-data | Data directory and pack discovery, manifest/provenance verification; LT_DATA_DIR accepts a directory or .pack/.pack.gz |
| lt-tokenize | SRX sentence tokenizer and word tokenizers, including CatalanWordTokenizer |
| lt-tagger | Morfologik FSA tagger/synthesizer adapters, CatalanTagger/CatalanSynthesizer, other language taggers |
| lt-disambig | XML disambiguation rule interpreter, MultiWordChunker |
| lt-pattern | XML pattern grammar loader/compiler, pattern matcher, unification, filters, suggestion synthesis |
| lt-spell | Morfologik CFSA2 dictionaries, Hunspell-style spellers, compound/multi-token spelling, suggestion logic |
| lt-chunk | Chunkers and chunk assignment |
| lt | Engine facade, per-language pipelines, Java-rule ports, ordering/priority filters |
| lt-http | Axum v2/v3 HTTP API, UTF-16 v2 offsets, typography/message serialization, detection, engine LRU cache |
| lt-cli | check --lines oracle CLI, examples/inventory extraction, serve |
| lt-py / lt-node / lt-wasm | bindings; same engine, code-only packages with per-language data |

## 3. Check pipeline

1. Data discovery through lt-data. Engine construction loads the language
   module's tokenizer, tagger, synthesizer, grammar/style XML, dictionaries and
   disambiguator. Rule regexes are compiled in parallel (up to eight threads)
   during construction; engines are immutable afterwards and Send + Sync.
2. Sentence segmentation uses core/segment.srx. Catalan uses the ca_two rule
   group, matching Java's SRXSentenceTokenizer configuration.
3. Tokenization/tagging produces AnalyzedSentence token readings. Catalan uses
   CatalanTagger with ca-ES dictionaries, including the Valencian flag for
   ca-ES-valencia; multiword and spelling chunkers add readings.
4. Catalan disambiguation order (crates/lt/src/ca.rs): global
   spelling_global.txt chunker → ca/multiwords.txt MultiWordChunker
   (removePreviousTags) → XML disambiguation.xml → CatalanMultitokenDisambiguator
   for proper-name multiwords.
5. Pattern rules: compiled from XML with per-subrule ids, categories,
   descriptions, issueTypes, tags/picky, min_prev_matches, antipatterns and
   filter chains. Matches use UTF-8 byte ranges internally.
6. Java-backed rules and filters are ported as Rust built-ins (crates/lt/src/ca
   and shared modules) and run in the same stage. Catalan has 65 Java rule/
   filter classes upstream; the Rust tree has dedicated implementations for the
   filter families, simple-replace families, speller/multitoken speller, dates,
   diacritics, pronoun/verb filters, gender-number filters, que_inici, compound,
   coherency, wrong-word-in-context, repeated words, unpaired punctuation and
   long-sentence handling. The complete Catalan parity matrix is in
   docs/catalan-parity.md.
7. Ordering/suppression: per-language rule priorities, overlap filtering
   (including picky penalty), suppress-if-any-rule-matches filters and
   suppression of suggestions for misspelled tokens are applied before the
   result is returned.
8. HTTP: v2 serializes UTF-16 code-unit offsets and formats messages with the
   Java Language.toAdvancedTypography rules; v3 exposes UTF-8 byte offsets and
   omits some legacy-only shaping.

## 4. Catalan data inventory

data/ca contains 50 files (about 23 MB): grammar.xml (9.5 MB), Valencia
grammar.xml, disambiguation.xml (985 KB), ca-ES compiled tagger/synth
dictionaries, ca-ES spelling and multi-token spelling dictionaries, Hunspell
ignore/prohibit lists, replace/confusion/check-case/coherency tables and word
lists.

Vendored vs production-build Catalan resources:

- 50 vendored files; 31 mapped resource files are byte-identical, 16 mapped
  files differ, grammar.xml differs (newer), and the Valencia grammar file is
  byte-identical. verbs_classification.txt has no direct production resource
  mapping.
- Vendored grammar.xml: 2,362 rules, 26,676 examples, 804 filter elements,
  6 regexp rules, 58 categories.
- Production-build grammar.xml: 2,352 rules, 26,365 examples, 793 filter
  elements, 6 regexp rules, 58 categories.
- 13 rules exist only in the newer vendored grammar; 3 older rules exist only
  in the production grammar; many surviving rules have newer messages,
  suggestions, antipatterns or dictionary data.
- lt-cli inventory --lang ca reports 9,617 active-grammar rule entries, 25,593
  examples, 805 rules with filter, 6 regexp rules, 59 categories across the two
  rule files. Default ca-ES enables 9,383 compiled rules; ca-ES-valencia enables
  9,383 and ca-ES-balear 9,363 (variant-specific enable/disable tables).

## 5. Language variants

| Variant | Engine support | Rule selection | HTTP presentation |
|---|---|---|---|
| ca-ES (default; bare ca resolves here) | Yes | Central accentuation/possessives/verbs, general lexicon | official name Catalan, code ca-ES |
| ca-ES-valencia | Yes | Valencia grammar.xml + Valencian accent/possessive/verb rules, Valencian coherency table | official name Catalan (Valencian), code ca-ES-valencia |
| ca-ES-balear | Yes | Balearic variant enables/disables rules (e.g. CA_SIMPLE_REPLACE_BALEARIC disabled, Balearic verbs) | official name Catalan (Balearic), code ca-ES-balear |

The engine has resolved and tested these variants since earlier stages, but
the HTTP layer originally did not list them in /v2/languages, reported ca as
the longCode, and used the base name for variant responses. That HTTP
presentation gap was fixed in this pass (see docs/api-compatibility.md).

## 6. Spelling, confusion sets and suggestions

- Catalan spelling is not a frequency word list: data/ca/spelling carries the
  compiled Morfologik spelling dictionary and its multi-token companion, with
  info options; crates/lt/src/ca/spelling.rs ports the Catalan speller
  behaviour, weighted suggestions, case/accent handling, multiword matching
  and the suggestion post-filters.
- ca/words/multiwords.txt, compounds.txt, hyphenated_words.txt,
  added/removed/custom lists feed tagger, multiword speller and compounds.
- Confusion sets and replace tables are data-driven: replace*.txt,
  confusion_pairs.txt, coherency*.txt, check_case.txt, wrongWordInContext.txt.
- Suggestion generation follows Java rule ordering and the filter chain;
  suggestions are not post-hoc generic edit-distance replacements.

## 7. HTTP and storage architecture

- AppState lazily builds one Engine per canonical long code and keeps an LRU
  of at most eight engines (LT_MAX_ENGINES override; 0 disables caching). The
  cache key is language + variant, so request-specific options (enabled/
  disabled rules, picky, user dictionaries) are never baked into a cached
  result. No result cache is currently used.
- Engine construction is per-language single-flight: concurrent first
  requests for the same language wait for one builder (preventing duplicate
  engine allocations and the 1.3-1.6 GB RSS spike found under four
  simultaneous first Catalan requests), while different languages build in
  parallel. An engine stays alive while an in-flight request holds its Arc
  even if evicted from the cache.
- v2 request parsing now mirrors Java's parameter merge: form body first, URL
  query parameters override (POST), query only for GET. v3 keeps body-only.
- v2 responses carry UTF-16 offsets; v3 carries UTF-8 byte offsets. Internally
  everything is UTF-8 bytes (see AGENTS.md conventions).

## 8. Architectural gaps / constraints

- /v2/configinfo still has a reduced shape without the full rule catalogue
  (tracked as a residue in crates/lt-http/tests/api_fixtures.rs).
- /v2/words, /v2/words/add and /v2/words/delete return 501. The official
  standalone server's implementations depend on DatabaseAccess / user
  accounts; an account-free deployment gets a 400 "needs a user id" on
  /v2/words/add. A local user-dictionary design needs its own decision.
- PerfectLingua serves 45 entries (38 languages + 7 variants) after adding the
  Catalan variants, versus Java's 60 entries. Missing entries are mostly
  spelling variants of already-served languages (en-AU/CA/NZ/ZA, fr-BE/CA/CH,
  nl-BE, es-AR, de-LU, Portuguese African variants).
- No native ARM64 execution environment is attached to this host; an ARM64
  static build is produced and checked, but ARM64 timing is not measured on
  hardware. See docs/performance.md.
