# Performance and resource report

## 1. Reference benchmark (previous pass, English, 12 threads)

Host: AMD Ryzen 5 7600X (12 logical CPUs), 30 GB RAM. Java LanguageTool
6.9-SNAPSHOT vs PerfectLingua v0.2.8, en-US corpus (29 docs), 12 s per
scenario after 25 s mixed warm-up.

| Metric | Java | PerfectLingua |
|---|---:|---:|
| Warmed RSS | 1,029.7 MB | 508.5 MB (-50.6%) |
| Peak RSS | 1,207.9 MB | 512.0 MB (-57.6%) |
| Short check CPU (1 worker) | 12.34 ms | 1.00 ms |
| Paragraph CPU | 20.22 ms | 8.06 ms |
| Long check CPU | 72.89 ms | 47.62 ms |
| Cold start to first result | 2.073 s | 0.503 s |

Raw data and the full 27-scenario matrix are in the project-level results/
directory and the earlier benchmark report (report.md). Those are reference
numbers, not ARM64 claims.

## 2. Catalan 4-CPU proxy benchmark (this pass, x86_64)

Environment: same Ryzen host, but the server process (and Java's fastText
child) is pinned to CPUs 0-3 with taskset; the load generator is pinned to
CPUs 8-11 so client CPU does not consume server quota. This is a 4-CPU
affinity proxy for the 4-OCPU Ampere VPS, not an ARM64 measurement.

Corpus: corpus_ca_bench.json, ca-ES.
- short: 80 official Catalan example sentences, avg 5.3 words (1-14)
- paragraph: 60 examples, avg 19.6 words (16-39)
- long: 8 documents, avg 320.6 words (281-346), assembled from 16 paragraph
  examples each (10-15 sentence terminators)

Protocol: first check in Catalan (so only the Catalan engine is loaded),
12 s warm-up at 4 workers, 8 s per scenario, 1/2/4 workers, language data
from the vendored repo. Peak RSS sampled every 50 ms. Raw output:
results/ca_4cpu_bench.json.

### Memory and start

| Metric | Java | PerfectLingua | Saving |
|---|---:|---:|---:|
| Idle RSS after first check | 688.0 MB | 405.8 MB | -59.0% |
| Warmed RSS | 1,030.9 MB | 468.5 MB | -54.6% |
| Peak RSS | 1,273.7 MB | 468.8 MB | -63.2% |
| Start to listen | 0.605 s | 0.020 s | |
| Cold first check | 1.595 s | 0.560 s | |

PerfectLingua's Catalan working set is flat (405.8 -> 468.5 MB) while Java's
warmed state grows by ~343 MB and its peak to 1.27 GB. Only the Catalan
engine is loaded; if other languages are used, each cached engine adds its
own working set until the LRU cap of 8 engines (LT_MAX_ENGINES).

### Throughput (requests/second)

| Class | Workers | Java | PerfectLingua | Lingo x Java |
|---|---:|---:|---:|---:|
| short | 1 | 100.7 | 387.3 | 3.85x |
| short | 2 | 225.5 | 767.6 | 3.40x |
| short | 4 | 337.4 | 1,471.2 | 4.36x |
| paragraph | 1 | 88.6 | 152.7 | 1.72x |
| paragraph | 2 | 177.8 | 311.8 | 1.75x |
| paragraph | 4 | 276.6 | 608.5 | 2.20x |
| long | 1 | 10.0 | 12.0 | 1.20x |
| long | 2 | 20.1 | 23.1 | 1.15x |
| long | 4 | 37.4 | 47.2 | 1.26x |

### Latency p50 / p95 / p99 (ms)

| Class | Workers | Java | PerfectLingua |
|---|---:|---|---|
| short | 1 | 9.23 / 15.11 / 17.69 | 2.06 / 5.49 / 6.78 |
| short | 2 | 7.95 / 14.68 / 18.94 | 2.05 / 5.48 / 7.00 |
| short | 4 | 10.40 / 21.15 / 27.95 | 2.13 / 5.66 / 7.19 |
| paragraph | 1 | 10.37 / 16.73 / 22.74 | 6.15 / 12.28 / 15.96 |
| paragraph | 2 | 9.99 / 19.35 / 23.40 | 5.92 / 12.62 / 15.89 |
| paragraph | 4 | 12.99 / 25.18 / 33.83 | 6.09 / 12.46 / 15.96 |
| long | 1 | 100.00 / 112.82 / 115.99 | 83.37 / 96.25 / 105.90 |
| long | 2 | 97.92 / 111.97 / 113.99 | 83.22 / 95.74 / 179.51 |
| long | 4 | 104.97 / 125.97 / 142.03 | 82.02 / 98.76 / 142.27 |

The PerfectLingua long/2-workers p99 (179.5 ms) is one tail outlier above
Java's 114 ms; p50 and p95 are lower. Throughput/latency under 4 CPUs are
much closer for long documents than the 12-thread reference because these
10-15 sentence Catalan documents stay on one thread (the internal sentence
fan-out starts at 16 sentences).

### CPU time per request and cores used

| Class | Workers | Java | PerfectLingua |
|---|---:|---|---|
| short | 1 | 21.50 ms (2.16 cores) | 2.52 ms (0.98 cores) |
| short | 2 | 12.37 ms (2.79 cores) | 2.47 ms (1.90 cores) |
| short | 4 | 11.05 ms (3.73 cores) | 2.52 ms (3.70 cores) |
| paragraph | 1 | 18.66 ms (1.65 cores) | 6.47 ms (0.99 cores) |
| paragraph | 2 | 15.99 ms (2.84 cores) | 6.12 ms (1.91 cores) |
| paragraph | 4 | 13.48 ms (3.73 cores) | 6.15 ms (3.74 cores) |
| long | 1 | 93.21 ms (0.93 cores) | 82.81 ms (0.99 cores) |
| long | 2 | 75.56 ms (1.52 cores) | 80.70 ms (1.87 cores) |
| long | 4 | 77.69 ms (2.91 cores) | 80.60 ms (3.80 cores) |

- Short/paragraph CPU per check is 54-88% lower, and both servers use the
  4-CPU budget efficiently at 4 workers.
- For these long documents, PerfectLingua's CPU per check is only ~11% lower
  at 1 worker and ~4-7% higher at 2-4 workers, while still 14-26% faster in
  throughput. Do not assume Linux/Rust gives a long-document CPU win on a
  4-CPU quota; it is workload-dependent. Long-document CPU remains ~80 ms.
- A separate 12-thread run with longer, >16-sentence documents showed
  PerfectLingua fanning a long check across 3.5-6 cores per request. Under a
  4-OCPU VPS this fan-out can oversubscribe when several long requests run
  concurrently. The fan-out is controlled by PARALLEL_MIN_SENTENCES = 16 and
  PARALLEL_MAX_THREADS = 8 in crates/lt/src/pipeline.rs; tuning them for the
  VPS should be benchmarked with real long Catalan traffic before changing
  defaults.

## 3. Engine cache and concurrency fix

During this pass a real memory spike was found under concurrent first use:
AppState::engine built outside any per-language lock, so several concurrent
first requests for the same language each constructed a full engine
(~400 MB). Four simultaneous first Catalan requests pushed peak RSS to
1.3-1.6 GB even though only one engine was cached.

Fix: AppState now has one build lock per canonical long code. Different
languages still build in parallel; same-language concurrent first requests
wait for the single builder and reuse its cached engine (build failures are
now also cached in the negative cache). After the fix, three fresh-server
runs with four concurrent first Catalan requests stayed at 478-515 MB RSS
instead of 1.3-1.6 GB. The final 4-CPU benchmark above peaks at 468.8 MB.

Allocator note: in an ad-hoc pinned run, MALLOC_ARENA_MAX=2 reduced warmed
RSS from about 468 MB to 420 MB for the same workload. It is not enabled by
default in this pass; it is a candidate deployment environment setting to
test on the VPS.

There is no result cache: every request runs the engine with its own
enabled/disabled rules, categories, picky flag and language variant, so
request-specific settings cannot leak. Only immutable engine instances are
shared (per language+variant, LRU cap 8).

## 4. ARM64 build verification

Target: aarch64-unknown-linux-musl (static musl, suitable for aarch64 VPS).

    rustup target add aarch64-unknown-linux-musl
    RLLD=$(rustc --print sysroot)/lib/rustlib/x86_64-unknown-linux-gnu/bin/rust-lld
    CARGO_TARGET_AARCH64_UNKNOWN_LINUX_MUSL_LINKER=$RLLD \
      cargo build --release --target aarch64-unknown-linux-musl -p lt-cli

Result: target/aarch64-unknown-linux-musl/release/lt-cli

    ELF 64-bit LSB executable, ARM aarch64, version 1 (SYSV), statically linked
    size: 17 MB
    sha256: 8b7036f1dc116feab6eb862938ef64ec18b0451fabcd98322660eca15ca5a76d

The default host cc/ld cannot link Windows-targeted aarch64 flags; rust-lld
from the pinned Rust sysroot succeeds. The resulting binary is a static
aarch64 executable, not an x86 binary with a different name.

**Not done:** execution and timing on ARM64 hardware. This host is x86_64,
has no qemu-aarch64, and no Ampere VPS access. ARM64 performance, ARM64 RSS
and 4-OCPU behaviour must be measured on the target VPS before capacity
sign-off. The 4-CPU x86 results above are a quota proxy only and should not
be quoted as ARM64 measurements.

## 5. Performance acceptance status

| Criterion | Status |
|---|---|
| Native ARM64 build | Static aarch64 binary built and inspected; no ARM64 runtime test yet |
| Lower warmed and peak RAM than Java | Yes on both x86 reference and 4-CPU proxy (warmed -54.6%, peak -63.2% Catalan 4-CPU) |
| Lower CPU per representative check | Yes for short/paragraph (-54 to -88%); long docs mixed (-11% at 1 worker, +4 to +7% at 2-4) |
| Stable under 4-OCPU limit | Proxy run stable, no errors after fixes; true ARM64/cgroup soak pending |
| Multi-hour soak / memory growth | Not done; short runs flat after warm-up |
