# Phase 6 Optimization Decisions

## Scope and isolation

- Optimization branch/worktree: `$HOME/lt-opt` on branch `opt/phase6`,
  based on Phase 5 commit `d1f4a70`.
- Isolated data copy: `$HOME/lt-opt-data` (55 MB active data).
- Isolated build directory: `$HOME/lt-opt-target`.
- Benchmark ports: `127.0.0.1:8083` (closed/open-loop benchmarks) and
  `127.0.0.1:8087` (six-hour soak). The existing production candidate on
  `127.0.0.1:8082` was never stopped, rebuilt, reconfigured or replaced.
- Baseline binary preserved as `$HOME/lt-opt-baseline-lt-cli` (static
  AArch64, SHA-256 `40db21ae80bcfd717441ecbf29ab7f5522d81f633cf97741b405a04576e25303`).
- Current optimized candidate: see `docs/phase6-deployment.md` for final
  SHA-256 and build configuration.

## Profiling environment

- ARM64 host (`bench-host`, Oracle Cloud Ampere, 4 OCPU, Neoverse N1, 24 GB RAM).
- `perf` was present but `kernel.perf_event_paranoid=4` blocked events.
  Profiling was run as root by temporarily setting the sysctl to `1`;
  the original value `4` was restored after every profiling run.
- `cargo flamegraph` and `flamegraph.pl` were not installed; folded stacks
  from `perf script` were converted to flamegraph inputs/SVGs with the
  repository's profiling helper. No additional heavyweight profiler was
  needed for CPU evidence.
- Allocation profiling: `heaptrack` was tested but the Phase 5 baseline
  binary is static and cannot be preloaded; a dynamic candidate run produced
  unusable/incomplete data under the large engine build. Valgrind Massif
  (`valgrind 3.26`) was used for deterministic heap trees, including
  final live engine snapshots; `/proc/pid/status`, `smaps_rollup` and cgroup
  CPU/memory accounting supplied RSS/PSS/HWM.
- `perf` software event `cpu-clock` with call graphs was used for baseline
  and optimized profiles of: initialization, Spanish short/paragraph/long,
  Catalan short/paragraph, Australian English short/paragraph and mixed
  concurrent traffic.

## Decisions

### 1. Cache and precompile hot regexes (KEEP) — commit `ba3ed4d`

Profiles showed regex compilation in the checking hot path, not just engine
initialization:

- Catalan `PostponedAdjectiveConcordanceFilter` rebuilt ~50 regexes per
  invocation; Spanish did the same.
- Spanish tagger `prefixed_verb`/`hyphen_prefix` built a regex per word.
- Spanish/Catalan synthesizers compiled a `fancy_regex` per synthesizer call
  and scanned every possible tag.
- Dynamic filters (`matches_pos_tag_regex`, `reading_with_tag_regex`,
  `pos_tag_regex`, diacritics, small filters) compiled regexes per call.
- `lt_pattern` matcher cache allocated a key `String` even on cache hits.

Changes:
- Added `lt-core/src/regex_cache.rs` with process-global caches for full-match
  `regex::Regex` and `fancy_regex::Regex` (invalid patterns cached too).
- Made constant filter pattern tables `LazyLock` statics; replaced per-word
  tagger regex compilation with `LazyLock` constants.
- Added per-synthesizer cache of pattern → matching `possible_tags` indices,
  so synthesizer calls no longer rescan/compile tags repeatedly.
- Removed key allocation on `lt_pattern` regex cache hits with nested
  `(case_sensitive, anchored)` maps.
- Short-circuited 250-char checks using byte length before char counting and
  made untagged-token detection lazy.

Measured effect (1 rep quick mixed suite, glibc, 2 workers):
short CPU/check 9.99 → 6.21 ms; paragraph 26.14 → 12.33 ms; long 473.8 →
171.5 ms; mixed throughput 71.2 → 152.5 req/s. Correctness: all differential
outputs identical (Spanish proofreading/full, Catalan golden, en-AU audit).

### 2. Compact compiled pattern structures and remove per-attempt allocations (KEEP) — commit `c8b67e7`

Massif showed `Vec<CompiledToken>` capacity growth and per-attempt scratch
Vec allocations dominated both retained memory and allocator CPU.

Changes:
- `compile_sequence` reserves the exact token count.
- Boxed rarely-present `CompiledMatchRef` and `unification` maps.
- Replaced per-token `HashSet<String>` value sets with a compact sorted small
  vector (≤16 values) and a hash set only for larger sets.
- Refactored `try_from` to use mutable scratch vectors instead of allocating
  and growing position/start/unification vectors on every recursive step;
  removed the per-element candidate `Vec`; removed boxed iterator allocation
  in `find_matches_with_unify`.
- Removed per-attempt allocations for patterns without unification entries.

Measured with isolated per-language microbenchmarks vs the pre-change build:
Spanish short −9%, Catalan short −7%, English short −13%, English paragraph
−25%; memory per engine dropped (Catalan live heap 262 → 232 MB per Massif).
Correctness: all differential outputs identical.

### 3. Index compiled rule hints by mandatory token (KEEP) — commit `972d198`

Each sentence previously scanned all 1.7k (es) / 6.4k (en) / 9.6k (ca) rules
with hash lookups even when no hint could occur. Added a conservative
inverted index over each rule's first mandatory hint (built once per engine
on first check), preserving rule order and keeping the full per-rule hint
check in the main loop. Candidate sets are sorted/deduplicated.

### 4. Fast regex path for SRX sentence splitting (KEEP) — commit `8873299`

SRX before/after patterns are mostly simple; compiling them with
`fancy_regex` forced VM overhead. Added `CompiledRegex { Fast(regex::Regex),
Fancy(FancyRegex) }`, preferring the fast engine and falling back on fancy
features. Also guarded byte-position seek for non-UTF-8 boundary and
past-end positions. Full Catalan golden comparison remained 0/0/0.

### 5. Disambiguation rule indexing and view cleanup (KEEP) — commit `aad6718`

- Added a conservative first-non-inflected-hint index for
  `XmlDisambiguator::apply`, rebuilding candidates only when an action marks
  the sentence maps dirty (so surface-changing actions cannot hide later
  rules).
- Skip materializing token views for rules whose anchor hints cannot match.
- Reuse compact `TextRegex` POS matcher cache for disambiguation actions
  (falling back to fancy only where replace/lookaround features are needed).

### 6. English chunker allocation reductions and Fx hashing (KEEP) — commit `9e7b4da`

- `TokenTag` now borrows token/tag strings instead of cloning every token.
- Flattened chunker static feature IDs into one buffer + offsets.
- `ChunkTaggedToken` no longer retains an unused token clone; chunk filtering
  runs in place and moves end tags instead of cloning vectors.
- Switched high-frequency model predicate index and POS tag-dictionary maps
  from SipHash to `FxHashMap`.

### 7. Allocator selection: mimalloc with immediate purge (KEEP) — commit `6fd3634`

Measured on the same optimized code:

| Allocator | Warmed RSS/PSS | Peak RSS | Init (es/ca/en) | CPU outcome |
|---|---:|---:|---:|---|
| glibc system (Phase 5 style) | ~836 / 835 MB | ~893 MB | 0.61 / 1.27 / 1.25 s | baseline allocator CPU |
| mimalloc default | ~814 / 812 MB | — | 0.46 / 0.93 / 0.95 s | fastest init; memory lower than glibc but higher than purge0 |
| mimalloc `purge_delay=0` | ~702 / 701 MB | ~831 MB | 0.60 / 1.28 / 1.22 s | **best overall** |
| jemalloc decay=0 (later optimized layout) | ~602 / 600 MB | — | 0.65 / 1.37 / 1.30 s | slightly faster ca, slightly slower en; only ~4 MB better than final mimalloc |
| jemalloc default | ~684 / 683 MB | — | 0.54 / 1.10 / 1.10 s | worse memory |

Mimalloc with purge delay 0 was selected and embedded in `lt-cli` main
(`mi_option_purge_delay = 0`), so the supplied environment cannot regress
RSS retention. Jemalloc decay 0 saved only ~4 MB on the final layout while
adding a heavier C build and slightly slower English microbenchmarks.

### 8. Experiments evaluated and not adopted

- **`LT_FAST_REGEX_DFA_LIMIT`**: 0 saved ~14–17 MB warmed RSS but cost
  ~8% CPU/check (short 4.70 → 5.11 ms; long 130.5 → 144.6 ms). 8192 saved only
  ~4–8 MB at ~2–4% CPU cost. Reverted to default `regex` builder settings.
- **POS regex Unicode mode disabled**: only ~4 MB peak change and no
  repeatable CPU gain; reverted to default Unicode mode to avoid edge-case
  semantic risk for non-ASCII tags/patterns.
- **Glibc environment tuning** (`MALLOC_ARENA_MAX=1`,
  `MALLOC_TRIM_THRESHOLD_=0`, `MALLOC_MMAP_THRESHOLD_=131072`): best combo
  reduced warmed RSS only to ~803 MB (vs 837) and arena=1 doubled init time;
  inferior to allocator replacement.
- **Response caching**: not introduced (private user text; request rules,
  dictionaries, language and options would all need cache isolation).

### 9. Compact NFA for common POS-tag regex patterns (KEEP) — commit `5d07976`

POS-tag conditions were a large part of the remaining regex engine cost and
memory (thousands of unique anchored ASCII patterns such as `V.N.*`,
`V.[SI].*`, `NN(:UN?)?`, `RG|LOC_ADV`). Added `lt-pattern/src/pos_match.rs`:
a small parser for the common Java regex subset (literals, escapes, `.`,
character classes and ranges/negation, grouping, alternation, `?`/`*`/`+`)
compiled into a Thompson NFA of at most 128 states and matched with
`u128` bitsets. Patterns outside the subset (Unicode classes, `{m,n}`,
lookarounds, backrefs, anchors mid-pattern, etc.) and non-ASCII tags fall
back to the normal shared regex cache; thus semantics are preserved.
The matcher is cached globally by pattern string and shared by pattern rules
and disambiguation actions.

Measured effect (isolated micro, same final code before/after):
- Warmed RSS after all 3 engines: ~604 MB → ~540 MB (−64 MB); init times
  es/ca/en 0.61/1.29/1.23 s → 0.49/1.06/1.14 s.
- CPU/check: Spanish short 2.37 → 2.24 ms (−5.5%), Spanish paragraph
  2.79 → 2.56 ms (−8.3%), Catalan short 5.33 → 4.67 ms (−12.4%), Catalan
  paragraph 20.00 → 19.09 ms (−4.6%), English short 1.23 → 1.15 ms (−6.5%).
- Correctness: unit test compares compact NFA vs `regex` on all supported
  pattern forms; full Spanish (1,059 + 7,056), Catalan 25,667-line golden and
  en-AU 153-doc differential outputs remain byte-identical / 0 diffs.

## Build/compiler configuration investigated

- Release profile baseline: Rust 1.98.1, `lto = "thin"`, `codegen-units = 1`.
- AArch64 target CPU / LTO experiments are recorded in
  `docs/phase6-deployment.md`; the portable default AArch64 build remains
  available and no unsupported instructions are required for deployment.

## Correctness policy

Every performance change was run against the Phase 4 differential gates:
Spanish 1,059-doc proofreading + 7,056-line upstream corpus, Catalan 25,667-line
golden corpus, en-AU 153-document audit, plus crate unit tests. No linguistic
rule, dictionary, suggestion, tokenization or API compatibility data was
modified.
