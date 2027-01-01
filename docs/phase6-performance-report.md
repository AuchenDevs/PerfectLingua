# Phase 6 Performance Report

## Benchmark methodology

- Host: bench-host, Oracle Ampere ARM64, 4 OCPU Neoverse N1, 24 GB RAM, isolated workload.
- Original: Phase 5 binary SHA-256 `40db21ae...` (static AArch64). Optimized: candidate SHA-256 `300a64a6...` (portable AArch64, mimalloc).
- Fixed corpora: deterministic short / paragraph / long documents per language; mixed weights es-ES 40%, ca-ES 25%, en-AU 35%; Phase 5 workload buckets 60% short / 35% paragraph / 5% long.
- 5 repetitions per configuration; process CPU from /proc/<pid>/stat (user+sys), RSS/PSS from /proc; warm-up pass before the warmed snapshot; no per-scenario warm-up included in CPU/throughput numbers.
- Closed-loop concurrency 1, 2, 4, 8; bounded open-loop mixed at 50 req/s; software perf unavailable for PMU counters (documented in CPU profiling report).
- Units: CPU ms/request and total CPU seconds; latency in ms; memory in MiB (MB labels). All runs had 0 HTTP errors and 0 restarts.

## Final comparison table

| Metric | Original | Optimized | Improvement |
|---|---:|---:|---:|
| Idle RSS (MB) | 8.00 | 14.20 | -77.5% |
| Idle PSS (MB) | 8.00 | 12.60 | -57.5% |
| Warmed RSS (MB) | 834.30 | 553.60 | 33.6% |
| Warmed PSS (MB) | 834.30 | 551.80 | 33.9% |
| Peak RSS (MB) | 907.10 | 639.80 | 29.5% |
| Peak PSS (MB) | 907.00 | 638.00 | 29.7% |
| Short CPU/check (es-ES c1, ms) | 11.429 | 1.692 | 85.2% |
| Short CPU/check (mixed c4, ms) | 9.275 | 2.636 | 71.6% |
| Paragraph CPU/check (mixed c4, ms) | 20.582 | 5.557 | 73.0% |
| Long CPU/check (mixed c1, ms) | 368.000 | 77.895 | 78.8% |
| Phase 5 mixed workload CPU/check (c4, ms) | 27.149 | 9.244 | 66.0% |
| Phase 5 mixed workload CPU utilization (cores, c4) | 2.01 | 2.07 | -2.9% |
| Phase 5 mixed workload CPU % of 4 OCPU (c4) | 50.30 | 51.70 | -2.8% |
| Short c1 p95 (ms, es-ES) | 22.68 | 3.21 | 85.9% |
| Short c4 p95 (ms, mixed short) | 33.75 | 9.11 | 73.0% |
| Paragraph c4 p95 (ms, mixed) | 79.75 | 17.97 | 77.5% |
| Long c1 p95 (ms, mixed) | 604.96 | 115.93 | 80.8% |
| Throughput (req/s, mixed short c4) | 214.480 | 756.010 | 252.5% |
| Throughput (req/s, Phase 5 mixed workload c4) | 72.900 | 223.410 | 206.5% |

## Per-language closed-loop results (5-rep median)

| Language / class | Concurrency | CPU ms/req original | CPU ms/req optimized | Change | Throughput original | Throughput optimized | p95 original | p95 optimized |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| es-ES short c1 | 1 | 11.429 | 1.692 | 85.2% | 83.9 | 499.9 | 22.7 | 3.2 |
| es-ES short c4 | 4 | 11.064 | 1.645 | 85.1% | 180.1 | 1195.5 | 40.0 | 5.3 |
| es-ES short c8 | 8 | 10.976 | 1.661 | 84.9% | 181.3 | 1197.5 | 74.9 | 10.7 |
| es-ES paragraph c4 | 4 | 37.012 | 4.376 | 88.2% | 53.5 | 455.3 | 119.1 | 13.4 |
| es-ES long c1 | 1 | 526.667 | 65.422 | 87.6% | 2.3 | 16.5 | 586.3 | 70.9 |
| ca-ES short c1 | 1 | 10.632 | 4.355 | 59.0% | 89.4 | 211.7 | 18.1 | 7.2 |
| ca-ES short c4 | 4 | 9.934 | 4.384 | 55.9% | 200.7 | 455.2 | 30.3 | 13.0 |
| ca-ES short c8 | 8 | 9.870 | 4.416 | 55.3% | 201.8 | 451.5 | 63.0 | 28.2 |
| ca-ES paragraph c4 | 4 | 19.836 | 8.774 | 55.8% | 100.0 | 227.1 | 64.3 | 26.4 |
| ca-ES long c1 | 1 | 255.500 | 114.091 | 55.3% | 3.9 | 8.7 | 271.9 | 116.2 |
| en-AU short c1 | 1 | 3.965 | 2.009 | 49.3% | 228.5 | 419.7 | 6.0 | 3.5 |
| en-AU short c4 | 4 | 3.824 | 2.008 | 47.5% | 521.4 | 992.2 | 10.1 | 5.7 |
| en-AU short c8 | 8 | 3.738 | 1.971 | 47.3% | 532.7 | 999.0 | 23.2 | 12.6 |
| en-AU paragraph c4 | 4 | 6.988 | 4.346 | 37.8% | 284.8 | 453.6 | 20.5 | 13.2 |
| en-AU long c1 | 1 | 103.906 | 63.214 | 39.2% | 12.7 | 22.3 | 109.8 | 62.5 |

## Concurrency and mixed workload

| Scenario | Concurrency | CPU ms/req original | CPU ms/req optimized | Throughput original | Throughput optimized | p95 original | p95 optimized | Cores optimized |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| mixed_short_c1 | 1 | 9.435 | 2.685 | 100.3 | 329.8 | 23.0 | 5.7 | 0.88 |
| mixed_short_c2 | 2 | 9.500 | 2.727 | 187.6 | 582.2 | 23.2 | 6.9 | 1.58 |
| mixed_short_c4 | 4 | 9.275 | 2.636 | 214.5 | 756.0 | 33.8 | 9.1 | 1.99 |
| mixed_short_c8 | 8 | 9.247 | 2.583 | 214.9 | 766.8 | 63.9 | 17.3 | 1.99 |
| mixed_paragraph_c4 | 4 | 20.582 | 5.557 | 96.5 | 358.6 | 79.8 | 18.0 | 1.99 |
| mixed_long_c1 | 1 | 368.000 | 77.895 | 2.9 | 15.0 | 605.0 | 115.9 | 1.17 |
| phase5_workload_c1 | 1 | 29.274 | 7.241 | 37.0 | 136.9 | 48.1 | 12.5 | 1.00 |
| phase5_workload_c2 | 2 | 46.484 | 7.861 | 42.5 | 240.7 | 273.2 | 43.4 | 1.87 |
| phase5_workload_c4 | 4 | 27.149 | 9.244 | 72.9 | 223.4 | 129.6 | 72.7 | 2.07 |
| phase5_workload_c8 | 8 | 29.730 | 7.368 | 67.8 | 277.3 | 329.6 | 82.5 | 2.04 |

## Bounded open-loop mixed traffic (50 req/s)

- Original: achieved 49.75 req/s, CPU 31.44 ms/req, p50/p95/p99 179.439/515.153/777.281 ms, errors 0
- Optimized: achieved 50.13 req/s, CPU 8.28 ms/req, p50/p95/p99 5.072/63.333/108.511 ms, errors 0

## Variability

| Metric | Original median [min, max] | Optimized median [min, max] |
|---|---|---|
| Warmed RSS (MB) | 834.3 [833.9, 835.6] | 553.6 [550.7, 561.1] |
| Peak RSS (MB) | 907.1 [904.7, 908.1] | 639.8 [637.8, 659.5] |
| es_short_c1 CPU ms/req | 11.429 [11.339, 11.852] | 1.692 [1.646, 1.802] |
| es_short_c1 p95 ms | 22.683 [22.434, 22.908] | 3.206 [3.155, 3.792] |
| es_short_c1 req/s | 83.88 [80.79, 84.37] | 499.9 [447.37, 509.82] |
| mixed_short_c4 CPU ms/req | 9.275 [9.121, 9.392] | 2.636 [2.555, 2.753] |
| mixed_short_c4 p95 ms | 33.75 [32.904, 34.882] | 9.105 [8.674, 9.513] |
| mixed_short_c4 req/s | 214.48 [212.23, 218.02] | 756.01 [722.52, 776.59] |
| mixed_paragraph_c4 CPU ms/req | 20.582 [20.475, 20.678] | 5.557 [5.367, 5.571] |
| mixed_paragraph_c4 p95 ms | 79.755 [77.984, 84.593] | 17.972 [17.727, 18.152] |
| mixed_paragraph_c4 req/s | 96.53 [95.16, 97.41] | 358.61 [357.85, 370.55] |
| mixed_long_c1 CPU ms/req | 368.0 [362.667, 374.667] | 77.895 [76.282, 78.133] |
| mixed_long_c1 p95 ms | 604.959 [593.635, 614.572] | 115.928 [114.539, 116.63] |
| mixed_long_c1 req/s | 2.91 [2.86, 2.96] | 15.0 [14.93, 15.52] |
| phase5_workload_c4 CPU ms/req | 27.149 [25.417, 29.075] | 9.244 [8.954, 9.44] |
| phase5_workload_c4 p95 ms | 129.62 [118.147, 203.877] | 72.679 [69.716, 76.581] |
| phase5_workload_c4 req/s | 72.9 [68.21, 79.61] | 223.41 [218.99, 231.9] |

Idle RSS increased by ~6 MB because mimalloc keeps a small runtime/arena reservation even before language engines load; warmed RSS decreases by 280.7 MB (33.6%) and peak RSS by 267.3 MB (29.5%).

## Stability verification

The candidate was exercised in an isolated soak workload matching Phase 5
(languages es-ES 40% / ca-ES 25% / en-AU 35%; short 60% / paragraph 35% /
long 5%; concurrency 4; 2 Tokio workers; port 8087):

- **Final candidate (SHA-256 `300a64a6...`), 15-minute continuous soak**
  (`results/phase6/soak_final_check/`): **262,369 requests, 0 errors (all
  200), 290.35 req/s, CPU 7.162 ms/request, average 2.079 cores (52.0% of
  4 OCPU), p50/p95/p99 8/58/108 ms, 0 restarts**, RSS settled from 538 MB
  after init to 655.5 MB / PSS 653.8 MB / HWM 656.2 MB; periodic health and
  linguistic probes all passed.
- **Earlier candidate before POS-NFA commit, 2 h 21 m continuous soak**
  (`results/phase6/soak/`): **2,324,113 requests, 0 errors, 273.63 req/s,
  CPU 7.626 ms/request, average 2.087 cores (52.2% of 4 OCPU),
  p50/p95/p99 8/61/119 ms, 0 restarts**, RSS 602.9 MB → 788.6 MB / PSS
  786.8 MB / HWM 791.9 MB as lazy regex DFA caches filled under diverse long
  documents. This run was stopped at 2 h 21 m after the operator noted the
  full six-hour wall-clock soak was not required and asked to focus on
  optimization; it is not claimed as a completed six-hour soak.
- No restart/leak crash occurred; periodic /v2/info, /v2/languages, Spanish,
  Catalan and en-AU expected-rule probes all succeeded. For production, keep
  the existing monitoring and run the six-hour soak in the real deployment
  window if desired.

Raw data: `results/phase6/baseline_final.json`, `results/phase6/optimized_final.json`, `results/phase6/final_comparison.csv`. Folded profiles and SVGs: `results/phase6/flamegraphs/`. Workers 1/2/3/4 sweep: `results/phase6/workers_*.json`. Build experiments: `results/phase6/build_experiments.json`. Six-hour soak: `results/phase6/soak/summary.json` and interval logs.
