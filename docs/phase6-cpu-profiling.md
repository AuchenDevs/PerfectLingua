# Phase 6 CPU Profiling Report

## Environment and tooling

- Host: Oracle Cloud Ampere ARM64 (`bench-host`), 4 OCPU Neoverse N1, 24 GB RAM,
  Rust 1.98.1 / LLVM 22.1.8, Linux.
- Installed profiling tools inspected before use: `perf` (available),
  `valgrind`/Massif (installed for heap profiling), no `cargo-flamegraph`
  or `heaptrack` initially. Heaptrack was tested for allocation profiling
  but did not work on the static Phase 5 baseline binary and produced
  incomplete data on the dynamic candidate; Massif and `/proc` were used.
- `/proc/sys/kernel/perf_event_paranoid` was `4` (perf events blocked).
  Each profile run temporarily set it to `1` as root and restored `4`
  immediately in a `finally` path. Verified final value: `4`.
- `perf record -e cpu-clock -F 199 -g` was used with call graphs on the
  isolated benchmark server (`127.0.0.1:8083`). Samples are software
  `cpu-clock` samples (ARM PMU counters unavailable in the guest).
- Workloads were generated from fixed corpora with deterministic seeded
  selection: Spanish short/paragraph/long, Catalan short/paragraph, Australian
  English short/paragraph, mixed concurrent traffic, and initialization.
- Raw artifacts: `results/phase6/profiles/` (before) and
  `results/phase6/profiles_opt3/` (after first optimization rounds), each
  containing `.data`, `.report.txt`, `.script.txt` and `.flat.txt`.
  Folded stacks and SVGs: `results/phase6/flamegraphs/`.

## Baseline profile findings (Phase 5 binary, SHA-256 `40db21ae...`)

Hot-path regex compilation was the dominant avoidable cost, and was not only
an initialization issue:

- Spanish long check: 600 of 1,567 samples in regex compilation; top callers
  `lt_tagger::spanish::SpanishTagger::tag_word` /
  `lt_tagger::spanish::prefixed_verb`, `lt::es::filters::re` inside
  `PostponedAdjectiveConcordanceFilter`, and
  `SpanishSynthesizer::synthesize` recompiling a fancy regex.
- Spanish short: 313 / 1,035 samples in compilation; `prefixed_verb` ~70,
  `PostponedAdjectiveConcordanceFilter` ~82, synthesizer ~44.
- Catalan short: 103 / 1,028 samples in compilation; `ca::postponed::re`
  ~75, `ca::diacritics::matches_pos_tag_regex` ~15.
- Catalan paragraph: 139 / 1,049 samples in compilation; `ca::postponed::re`
  ~79.
- Mixed: 816 / 3,051 samples in compilation; Spanish prefixed verbs/synth,
  Spanish/Catalan postponed filters and synthesis dominated.
- `init_mixed`: 148 / 741 samples in rule-regex compilation
  (`compile_patterns` / `compile_token`), with the remainder in XML loading,
  folding/compilation, dictionaries and spelling structures.

Non-regex baseline hot spots after first caching round:
`XmlDisambiguator::apply` (7.1% mixed; 12.8% Spanish short),
`Pipeline::check_analyzed_sentence` (5.6% mixed; 26.9% English short before
rule-hint indexing), matcher `try_from`/token matching (~10–15%), regex
lookup/search (`TextRegex::is_match`, dense/hybrid DFA search), SRX
`fancy_regex::find_from_pos` (~8–10% of English/Catalan), tagger FSA
traversal (~14% Spanish short), English chunker model/allocations (~15%
English short), and allocator malloc/free/realloc (~10–15%).

## After hot-regex caching (profiles_opt3, commit `ba3ed4d`)

Regex compilation disappeared from steady-state checks (only first-use lazy
statics/rare reference resolution remained). New top sample shares (mixed):

| Symbol/hotspot | Share |
|---|---:|
| `XmlDisambiguator::apply` | 7.1% |
| `mi_wmalloc_small` (allocator) | 6.6% |
| `Pipeline::check_analyzed_sentence` | 5.6% |
| `TextRegex::is_match` | 4.5% |
| matcher `try_from` (two symbols) | 7.3% |
| regex dense/hybrid search | 5.7% |
| tagger Automaton | 4.4% |
| spelling Morfologik search | 1.6% |
| English chunker | ~3% |

Per-language profiles matched the microbenchmark changes: Spanish short
still spent ~13% in disambiguation, ~14% in tagger FSA traversal, ~8% in
matcher/synthesis; English short spent ~15% in the chunker and ~8% in
disambiguation; Catalan paragraph spent most time in pattern matching and
rule execution over its 9.6k-rule grammar.

## Final compact-POS optimization

The final benchmark candidate adds commit `5d07976` (compact u128 Thompson
NFA for common POS-tag patterns with regex fallback), which removes the
general regex engine and its internal pools from most POS-tag comparisons.
Per-language microbenchmarks show a further 5–12% CPU reduction and ~64 MB
less warmed RSS. The stored flamegraph pairs compare the Phase 5 baseline
profile against the optimized profile before this final POS-NFA step; the
final benchmark numbers in `docs/phase6-performance-report.md` reflect
`5d07976`.

## Profiling conclusions applied

1. Precompile/cache every per-check regex; synthesize tag matches once per
   POS pattern instead of scanning the tag list every call.
2. Remove per-attempt Vec allocations and excess capacity in the pattern
   matcher (scratch buffers, exact token capacity, compact value sets).
3. Add conservative hint indexes for compiled pattern rules and
   disambiguation rules so the per-sentence loop does not scan thousands of
   impossible rules.
4. Prefer the fast regex engine for simple SRX patterns.
5. Use Fx hashing for chunker model predicates/tag dictionaries and remove
   string/vector cloning in the English chunker.
6. Choose mimalloc (with immediate page purge) after measuring system and
   jemalloc alternatives; allocator CPU and retained-memory costs were both
   significant.
