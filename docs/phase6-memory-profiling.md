# Phase 6 Memory Profiling Report

## Measurement method

- RSS/PSS: `/proc/<pid>/status` (`VmRSS`, `VmHWM`) and
  `/proc/<pid>/smaps_rollup` (`Pss`, including shared file pages), sampled
  at 25–30 ms during benchmarks and every 10 s during the six-hour soak.
- Heap attribution: Valgrind Massif 3.26
  (`--pages-as-heap=no --stacks=no --detailed-freq=1`, byte time unit)
  on an isolated probe that builds one engine, runs a check and exits without
  dropping the engine, giving the live engine heap tree.
- Allocator comparison: system glibc, mimalloc (default and
  `MIMALLOC_PURGE_DELAY=0`) and jemalloc (default and
  `_RJEM_MALLOC_CONF=dirty_decay_ms:0,muzzy_decay_ms:0`), same optimized
  source and isolated data.
- Baseline artifact: Phase 5 binary `40db21ae...` (static AArch64) and its
  Phase 5 canary (3,212 requests, 45 s, c4). Optimized candidate:
  `bin/lt-cli` built from branch `opt/phase6` with mimalloc.

## Phase 5 baseline memory (original binary)

- Idle RSS ~8–10 MB before any language engine is built.
- Per-language engine initialization on bench-host:
  - es-ES: 147–148 MB RSS.
  - +ca-ES: 539 MB cumulative (~+391 MB).
  - +en-AU: 835–848 MB cumulative (~+298 MB).
- Phase 5 canary: warmed RSS 905.1 MB, peak 939.8 MB (longer sustained
  traffic grew lazy regex caches).
- Phase 4 same-host Java 6.6 comparison: Java warmed 666 MB, Rust 836 MB.

### Baseline Massif heap tree (Catalan engine, before optimization)

Peak during build: ~390 MB total heap (327.9 MB useful + 62.2 MB allocator
overhead) at snapshot 54 of the baseline check run. The live engine after
build/check retained ~262.5 MB useful heap (snapshot 73 with an
`exit(0)` probe). Main categories (approximate, overlapping tree totals):

| Category | Live size (ca) |
|---|---:|
| `Vec<CompiledToken>` over-capacity growth | 44.6 MB |
| Thompson NFA / meta regex programs / dense DFA | ~60 MB combined |
| `HashMap`/hashbrown tables (multiword chunker, regex value sets, spellers) | ~28 MB |
| `CompiledRule`/pattern/hint builder allocations | ~25 MB |
| Tagger automaton `Cfsa2` | 11.2 MB |
| Mourfologik spelling trie | 4.7 MB |
| Suggestion/message string clones | ~15 MB |
| Allocations below 1% threshold in 854 stack sites | 51.6 MB |
| Allocator `extra-heap` overhead | 57.6 MB |

## Optimizations that changed memory

1. **Hot regex caching (commit `ba3ed4d`)** removed repeated compilation
   and allocation in checks; steady-state allocations became stable.
2. **Compiled pattern compaction (commit `c8b67e7`)**:
   - exact-capacity `Vec<CompiledToken>` construction cut the dominant
     token-vector allocation from 44.6 MB to 22.5 MB in the Catalan Massif
     snapshot;
   - boxed cold `CompiledMatchRef` / unification fields reduced the
     per-token struct size;
   - small value sets use sorted inline vectors instead of a hash table per
     token.
3. **Hint indexes (commits `972d198`, `aad6718`)** trade a small index
   (mandatory token keys per engine) for avoiding per-sentence rule scans.
4. **English chunker changes (commit `9e7b4da`)** remove per-token clones
   and vectors, lowering English engine memory and allocation pressure.
5. **Allocator (commit `6fd3634`)** replaces glibc with mimalloc and
   configures immediate page purge (`mi_option_purge_delay = 0`), releasing
   build-time parser/compiler pages once rule definitions are dropped.

### Allocator comparison (same source, bench-host)

| Allocator/configuration | Warmed RSS / PSS | Peak RSS (quick bench) | Init (es/ca/en) |
|---|---:|---:|---:|
| glibc system | 836.7 / 835.0 MB | 893–909 MB | 0.61 / 1.27 / 1.22 s |
| glibc `ARENA_MAX=1 + TRIM=0 + MMAP=131K` | 803.5 / 801.8 MB | — | 0.83 / 2.51 / 2.26 s |
| mimalloc default | 814.1 / 812.3 MB | — | 0.46 / 0.93 / 0.95 s |
| **mimalloc `PURGE_DELAY=0`** | **701.5 / 701.7 MB** | 831 MB (pre-later fixes) | 0.60 / 1.28 / 1.22 s |
| jemalloc default | 684.2 / 682.5 MB | — | 0.54 / 1.10 / 1.10 s |
| jemalloc `dirty/muzzy_decay_ms=0` | 601.7 / 600.0 MB | — | 0.65 / 1.37 / 1.30 s |

Mimalloc with immediate purge was selected: after later source optimizations
it yields ~604 MB warmed RSS / ~602 MB PSS and ~742 MB peak RSS, while
jemalloc decay-0 was only ~4 MB lower on the same layout and slightly slower
on English microbenchmarks. Init CPU matters for first-use latency, and
mimalloc's default init was the fastest measured allocator configuration.

## Final optimized candidate memory

Measured with `tools/phase6_mem_probe.py` and the final benchmark matrix
(`results/phase6/mem_optH.json`, `results/phase6/final_quick.json`,
`results/phase6/mem_current.json`):

- Idle (before engines): ~14 MB RSS (mimalloc runtime overhead included).
- After es-ES: ~141 MB RSS / ~139 MB PSS.
- After ca-ES: ~375–377 MB RSS / ~373–375 MB PSS.
- After en-AU (before POS NFA compaction): ~604–606 MB RSS / ~602–604 MB PSS.
- After the compact POS NFA matcher (final candidate, `5d07976`):
  ~540 MB RSS / ~538 MB PSS immediately after engine init; final 5-rep
  benchmark warmed median 553.6 MB RSS / 551.8 MB PSS, peak 639.8 MB RSS /
  638.0 MB PSS (see `docs/phase6-performance-report.md`).
- Massif optimized Catalan live engine heap: **231.6 MB useful vs 262.5 MB
  baseline (−11.8%)**, plus mimalloc's lower overhead and prompt page purge;
  the largest tree item was regex NFA/meta programs (~60 MB combined).
  Commit `5d07976` then replaces common ASCII POS-tag regexes with a compact
  u128-bitset Thompson NFA (<=128 states, fallback to the regex cache for
  unsupported/fancy patterns and lazy fallback for non-ASCII tags), removing
  another ~64 MB of warmed RSS (604 → 540 MB in the per-engine probe).

Remaining memory is predominantly immutable compiled rule regexes,
compiled pattern tokens, FSA dictionary/spelling data and chunker maps.
These are all three required language engines retained in the engine cache
(`LT_MAX_ENGINES=3`); no language data or engine was removed.
