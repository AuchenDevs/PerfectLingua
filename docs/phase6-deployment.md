# Phase 6 Deployment and Candidate Build Report

## Isolation and production safety

- Existing production candidate remains installed/enabled/running on
  127.0.0.1:8082 (positive check before Phase 6: active/enabled,
  binary SHA-256 40db21ae80bcfd717441ecbf29ab7f5522d81f633cf97741b405a04576e25303,
  unit perfectlingua.service). Phase 6 never stopped, reconfigured, replaced or
  rebuilt it.
- All optimization work was done in a separate Git worktree/branch
  ($HOME/lt-opt, branch opt/phase6), with isolated data copy
  ($HOME/lt-opt-data), isolated build directory
  ($HOME/lt-opt-target), isolated benchmark ports 127.0.0.1:8083,
  127.0.0.1:8085/8086 and soak port 127.0.0.1:8087.
- Active language data (/path/to/PerfectLingua/data) was
  not modified. Tailscale, firewall, browser settings and production Java
  were untouched.

## Final candidate

- Source branch: opt/phase6
- Commits (newest first):
  - 5d07976 perf: use compact NFA matcher for common POS-tag patterns
  - 6fd3634 perf: use mimalloc with immediate page purge
  - 9e7b4da perf: reduce English chunker allocations and use Fx hashing
  - aad6718 perf: index disambiguation hints and skip non-matching rule work
  - 8873299 perf: use fast regex engine for simple SRX patterns
  - 972d198 perf: index compiled rule hints by mandatory token
  - c8b67e7 perf: compact compiled pattern tokens and avoid per-attempt matcher allocations
  - ba3ed4d perf: cache hot regex compilation and synthesizer tag matches
- Base Phase 5 commit: d1f4a70
- Final binary path: $HOME/lt-opt-target/release/lt-cli
- Final binary SHA-256: 300a64a6c364daccb419692dec7a10f1886ecbb4a196818e0544ebd1a31b2fe1\n  (also in /path/to/results/phase6/final_binary.sha256)
- Build command:
  CARGO_TARGET_DIR=$HOME/lt-opt-target cargo build --release -p lt-cli

### Recommended runtime configuration (staged candidate)

Environment:
- LT_LANGUAGES=es-ES,ca-ES,en-AU
- TOKIO_WORKER_THREADS=2
- LT_MAX_ENGINES=3
- LT_DATA_DIR=/path/to/PerfectLingua/data (unchanged
  active 55 MB minimal data; isolated tests used identical copy)
- Mimalloc page purge is configured inside the binary
  (mi_option_purge_delay = 0); setting MIMALLOC_PURGE_DELAY=0 externally is
  harmless and equivalent.

Binding: only 127.0.0.1:8083 for a staged canary or 127.0.0.1:8087 for the
soak. Do not bind publicly; Tailscale Serve remains a separate Phase 5
blocker. Do not replace the 8082 unit without explicit approval and a
separate deployment step.

## Compiler and allocation configuration

- Rust 1.98.1 / LLVM 22.1.8, target aarch64-unknown-linux-gnu.
- Workspace release profile: lto = "thin", codegen-units = 1.
- Allocator: mimalloc 3.7.3 (MiMalloc) with immediate purge.
- ARM64 build experiments (results/phase6/build_experiments.json):

| Build configuration | Binary size | Microbenchmark result | Decision |
|---|---:|---|---|
| Portable default: thin LTO, generic AArch64, codegen-units=1 | 18,411,136 B | reference | **selected** |
| `-C target-cpu=neoverse-n1` + thin LTO | 18,240,592 B (-0.9%) | within 2-5% run noise; some ca measurements -2..-10%, others equal/slower | not adopted; generic AArch64 avoids CPU-specific instructions |
| Fat LTO | 17,466,936 B (-5.1%) | no repeatable CPU improvement; build 5m24 vs ~3m | not adopted |
| PGO (profile-generate mixed workload → llvm-profdata merge → profile-use) | 16,365,912 B (-11.1%) | no repeatable CPU improvement; several es/en paragraph cases 3-10% slower | not adopted |
| codegen-units / LTO thin | already codegen-units=1, lto=thin | retained | retained |

The selected build remains portable AArch64 and does not require Neoverse-N1
instructions. `target-cpu=neoverse-n1` was verified accepted by the installed
Rust 1.98.1/LLVM 22 toolchain, and PGO tooling came from the matching rustup
`llvm-tools-preview` component; neither produced a defensible repeatable gain
on this allocation/matching-dominated workload.

## Thread/worker sweep (candidate, 5 selected scenarios, 1 rep)

| TOKIO_WORKER_THREADS | es short c4 CPU ms | ca short c4 CPU ms | en short c4 CPU ms | mixed short c4 | phase5 workload c4 | phase5 workload c4 cores |
|---:|---:|---:|---:|---:|---:|---:|
| 1 | 1.90 | 4.89 | 2.19 | 325 req/s | 100 req/s | 1.07 |
| 2 (selected) | 2.02 | 5.24 | 2.32 | 603 req/s | 180 req/s | 1.99 |
| 3 | 2.02 | 5.27 | 2.24 | 780 req/s | 268 req/s | 2.67 |
| 4 | 2.11 | 5.45 | 2.32 | 801 req/s | 310 req/s | 3.09 |

One worker serializes CPU-bound checks onto one core; two workers double
throughput while leaving roughly half of the 4 OCPUs available for other
services. Three/four workers improve throughput further but consume more cores
and slightly increase CPU/check on several scenarios. Recommended staged
configuration remains TOKIO_WORKER_THREADS=2, LT_MAX_ENGINES=3, LT_LANGUAGES=
es-ES,ca-ES,en-AU. Raw: results/phase6/workers_1.json .. workers_4.json.

## Acceptance criteria before any replacement

1. Correctness gates pass (Spanish 1,059/7,056, Catalan 25,667 golden,
   en-AU 153 audit, crate tests).
2. Isolated soak at Phase 5 workload (3 languages, c4, 60% short / 35%
   paragraph / 5% long): final candidate passed 15-minute soak (262,369
   requests, 0 errors, 290 req/s, peak 656 MB); prior candidate passed
   2h21m soak (2.32M requests, 0 errors, peak 792 MB). The full six-hour run
   was waived by the operator in favour of focusing on optimization and
   monitoring real production usage.
3. Candidate performance and memory compare favorably to Phase 5 baseline
   (see docs/phase6-performance-report.md).
4. Explicit operator approval for cutover; keep Phase 5 service unchanged
   until then.
5. Rollback plan: stop/disable only the staged candidate, restore the
   existing 8082 service (never modified), revert browser endpoint if used.

## Production deployment steps after approval (not executed)

1. Backup/retain the Phase 5 binary and deployment manifest.
2. Create a new systemd user unit/environment pointing at the candidate
   binary and loopback port (e.g. 8083) and test via /v2/info, /v2/languages,
   representative Spanish/Catalan/en-AU checks and the regression gates.
3. After validation, switch the Tailscale Serve target from the old loopback
   port to the new one without touching unrelated Serve rules (see
   docs/phase5-rollback.md), or replace the existing unit only with explicit
   approval.
4. Monitor RSS/PSS, CPU-seconds/request, p95 latency, errors and engine cache
   for 24 hours.
