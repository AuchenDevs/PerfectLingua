# Production Java Comparison and Resource Report (Phase 4)

Host: `bench-host`, aarch64, 4 × Neoverse-N1 (4 OCPU), 24 GB RAM, Linux
7.0.0-1015-oracle. All measurements below were made on this same host;
measurements from other machines are never treated as equivalent. Production
PID 829 / port 8081 was not present on this host and was never touched.

## 1. Exact production Java artifact: status and investigation

**Status: exact production JAR/config was NOT available on `bench-host` in Phase 4.**
Investigations performed:

- Checked `~/.ssh` (only `authorized_keys`, no config/private keys/host
  aliases), `/etc/hosts`, environment and `tailscale` availability (no
  `tailscale` CLI on bench-host).
- Searched `$HOME/lt-java` and filesystem for jars matching the
  production-era build (`4e94fd9`, 2026-07-20): none present. Only public
  stable LanguageTool 6.6 and the pinned source snapshot
  `622328535865050c077ccb64cabb5fad77038bc4` exist locally.
- The production host address/credentials/read access are not exposed to this
  session; the production host was deliberately not contacted or modified.
- Prior docs record the production-era artifact as 6.9-SNAPSHOT, build
  2026-07-20, commit `4e94fd9` (`docs/architecture.md`,
  `docs/catalan-parity.md`), but that is historical documentation, not an
  inspected artifact. Its checksum, runtime, enabled rules, fastText model,
  dictionaries and custom rules remain **unrecorded**.

Therefore no claim of exact production-JAR parity is made.

### What is recorded now for the available Java baselines

| Baseline | Version/build | Identity | Runtime | Notes |
|---|---|---|---|---|
| Public stable Java 6.6 server (same host) | `/v2/info`: `version=6.6`, `buildDate=2025-03-27 20:50:25 +0100`, `commit=f3e8d91` | `languagetool-server.jar` SHA-256 `f5279d946d901c90c0bb09cddaa6fdea8b26db9c548145d09041e8d1ac2d2b45` (whole distribution also present) | Temurin JDK 21.0.13.1+2 | Invoked with `-Xms256m -Xmx1g -XX:+UseG1GC -XX:+UseStringDeduplication`, `maxCheckThreads=2`, no fastText model configured (server warned detection performance degraded); explicit-language checks only; default bundled rules/dictionaries; no custom rules/dictionaries |
| Pinned Java snapshot used for parity | 6.9-SNAPSHOT source commit `622328535865050c077ccb64cabb5fad77038bc4` | Built from source on bench-host; compiled `CheckDump` oracle classes | Temurin JDK 21.0.13.1+2 + Maven 3.9.11 | Used for CLI/HTTP forced-match differentials; not production build `4e94fd9`; drift vs LT 6.6 is documented in Phase 2/3 |

### Read-only acquisition procedure (for later approved use)

Reproducible script: `tools/probe_production_java.sh`. It reads `/proc`,
copies JARs/config **only to an output directory**, and uses read-only GET
requests; it never signals, stops, restarts or reconfigures the service.

Run on the production host (or via an authorized admin session, with approval):

```sh
# Read-only probe; writes only to /tmp/prod-java-artifact:
sudo ./tools/probe_production_java.sh 829 8081 /tmp/prod-java-artifact
# Copy the bundle to bench-host via the approved admin path (read-only w.r.t. service):
tar czf /tmp/prod-java-artifact.tgz -C /tmp prod-java-artifact
# scp /tmp/prod-java-artifact.tgz bench-host:/path/to/results/phase4/
```

Recorded fields in the bundle: process/PID details; exact JAR list and SHA-256
(`jar-sha256.txt`); Java executable/version; cmdline/cwd; selected safe env
keys; copied config properties and resolved `rulesFile`/`fasttextModel`/
`fasttextBinary`/`languageModel` references; HTTP GET `/v2/info`,
`/v2/languages`, `/v2/configinfo?language=es-ES|ca-ES|en-AU`. The operator
must review before sharing; no secrets are deliberately collected (cmdline may
contain local paths only).

Later comparison script (reproducible; uses only `POST /v2/check` in an
approved low-load window and writes JSON under `results/phase4/`):

```sh
PROD_JAVA_URL=http://PRODUCTION_HOST:8081 \
RUST_URL=http://127.0.0.1:8082 \
./tools/run_production_java_compare.sh
```

It compares the 1,059-document Spanish proofreading corpus, the 153-document
en-AU audit corpus and the 25,667-line Catalan golden corpus through
`tools/diff/diff_http.py` (rule id, subId, offsets/lengths, messages,
suggestions, context, categories, per-language stats). The exact production
JAR can also be run in a shadow copy on bench-host once copied, then checked with
`tools/arm_java_compare.py` / `CheckDump` (no production service impact).

## 2. Same-host ARM64 resource comparison (Java 6.6 vs Rust minimal)

Software/config: Java public LT 6.6 HTTPServer with `maxCheckThreads=2` (JDK
21, G1, Xmx1g) vs Rust minimal static binary with
`TOKIO_WORKER_THREADS=2`, `LT_MAX_ENGINES=3`, `LT_LANGUAGES=es-ES,ca-ES,en-AU`.
Sequential runs on bench-host; identical deterministic workload across the three
languages using short/paragraph/long documents from the benchmark corpora;
RSS/PSS sampled every 50 ms via `/proc` and `smaps_rollup`; CPU from
`/proc/<pid>/stat`. Raw: `results/phase4/production_resource_comparison.json`.

| Metric | Java 6.6 | Rust minimal |
|---|---:|---:|
| Ready to HTTP (measured from launch) | 1.806 s | 0.101 s |
| Idle RSS / PSS | 317.0 / 315.1 MB | 10.1 / 10.1 MB |
| Warmed RSS / PSS (all 3 languages loaded) | 666.0 / 664.1 MB | 836.1 / 836.1 MB |
| Peak RSS / PSS (whole run) | 792.3 / 790.4 MB | 891.5 / 891.5 MB |
| Short c1: rps / p50 / p95 / p99 | 14.15 / 67.9 / 99.0 / 215.0 ms | **107.77 / 7.8 / 21.9 / 34.5 ms** |
| Short c1: CPU ms/request / cores used | 145.06 / 1.524 | **11.65 / 0.933** |
| Short c4: rps / p50 / p95 / p99 | 57.44 / 67.1 / 92.0 / 105.4 ms | **231.71 / 16.2 / 30.4 / 41.5 ms** |
| Short c4: CPU ms/request / cores used | 67.00 / 2.836 | **11.48 / 1.971** |
| Paragraph c4: rps / p50 / p95 / p99 | 50.34 / 73.1 / 116.7 / 165.0 ms | **96.14 / 38.8 / 77.9 / 97.5 ms** |
| Paragraph c4: CPU ms/request / cores used | 83.53 / 2.927 | **27.63 / 1.975** |
| Long c1: rps / p50 / p95 / p99 | **5.47 / 192.4 / 332.8 / 337.4 ms** | 3.84 / 250.6 / 577.6 / 580.6 ms |
| Long c1: CPU ms/request / cores used | 421.36 / 1.818 | **395.48 / 1.206** |

Interpretation (measured same machine, not extrapolated from other hardware):

- Rust idle footprint is dramatically lower (10 MB vs 317 MB), but Java 6.6
  holds compiled rule state more compactly once three languages are warmed
  (666 MB vs 836 MB) and has a lower peak (792 vs 892 MB) in this run.
- Rust is roughly 4–8× faster and consumes 5–8× less CPU per request on short
  and paragraph documents and uses about 2 of 4 OCPU at c4 (49%) vs Java's
  ~2.8–2.9 cores (71–73%).
- For long documents Rust uses less CPU per request (395 vs 421 ms) but has
  lower single-stream throughput and higher tail latency than Java 6.6 in this
  comparison. No optimization was made solely for the long-doc benchmark.
- The three-engine cache remains selected (`LT_MAX_ENGINES=3`); the Phase 3
  cache benchmark showed cap 1/2 thrash and cap 4 no benefit. Java 6.6 is not
  the exact production artifact and lacks configured fastText; these numbers
  are a same-machine reference, not a production-JAR guarantee.

## 3. Differential parity summary (Phase 4, pinned Java)

| Differential | Result |
|---|---|
| Spanish full upstream corpus (7,056 lines) | Java 3,979, Rust 3,990; 0 only-Java; 11 only-Rust (validated demonstrative true positives); 0 field diffs |
| Spanish curated proofreading corpus (1,059 docs) | Java 231, Rust 409; 0 only-Java; 178 only-Rust (all intentional local rules); 0 field diffs; 0 false positives on 610 clean + 59 regional controls |
| Catalan golden (25,667 lines) | 18,913 matches each; 0/0/0; full regression after data prune and Spanish changes |
| en-AU audit (153 docs) | 82 matches each; 0 Java/Rust diffs; 47/47 misspellings, 28/33 US-form probes, valid Australian forms clean except shared official flags |

Java is a reference implementation, not linguistic ground truth: the 11
Rust-only demonstratives and new local rules are justified by Spanish grammar
and human review (`docs/spanish-quality.md`), while shared misses and
conservative gaps are listed in `docs/spanish-rule-coverage.md`.
