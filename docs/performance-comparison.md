# Historical Performance and Linguistic Comparison

Date: 2027-01-01 (UTC)  
Project: /path/to (PerfectLingua lt-compat).  
This report separates historical, same-host, and cross-host measurements and
does not treat public LanguageTool 6.6 or the pinned 6.9-SNAPSHOT source as the
exact production Java implementation.

## 0. What is being compared

| Label | What it actually is | Host / scope | Artifacts |
|---|---|---|---|
| Vanilla LanguageTool Java (Phase 1) | Local Java jar identifying as LanguageTool 6.9-SNAPSHOT, OpenJDK 25, default en-US rules | x86_64 AMD Ryzen 5 7600X, 12 logical CPUs, 30 GB RAM; 29 en-US docs | report.md, results/analysis.json |
| Vanilla/upstream PerfectLingua | Upstream PerfectLingua v0.2.8, commit 819dc35, cargo build --release -p lt-cli, en-US | Same x86_64 host as Phase 1; 29 en-US docs | report.md, results/analysis.json |
| Public LanguageTool Java 6.6 | Public LanguageTool 6.6 server on bench-host, JDK 21, -Xms256m -Xmx1g G1 | bench-host ARM64 (4 OCPU Neoverse N1, 24 GB); es-ES/ca-ES/en-AU | results/phase4/production_resource_comparison.json |
| Pre-Phase-6 PerfectLingua (minimal) | Phase 5 deployment binary, static AArch64 SHA-256 40db21ae..., minimal data 55 MB, three languages | bench-host ARM64; final 5-repetition Phase 6 baseline run | results/phase6/baseline_final.json, results/phase5/canary_metrics.json |
| Phase 6 PerfectLingua (optimized) | Final candidate AArch64 SHA-256 300a64a6..., mimalloc, POS NFA, three languages | bench-host ARM64; final 5-repetition Phase 6 run | results/phase6/optimized_final.json |
| Exact production Java | Production Java on its own host (PID 829, port 8081) | Not accessible in this workspace | unavailable |

**Important:** Phase 4/5 Rust is the **pre-Phase-6 minimal implementation**
(binary 40db21ae...), not pristine upstream PerfectLingua. Pristine/upstream
PerfectLingua only appears in the Phase 1 x86_64 en-US investigation
(v0.2.8, commit 819dc35). The exact production Java JAR still cannot be
recovered through any authorized read-only path in this workspace
(results/phase7/production_java_check.txt); it is not public LT 6.6 or the
pinned 6.9-SNAPSHOT commit 6223285.

## 1. Same-host Java 6.6 versus pre-Phase-6 Rust

Host: bench-host ARM64; Java 6.6 HTTPServer with G1, Xmx1g; Rust minimal binary
40db21ae... with TOKIO_WORKER_THREADS=2, LT_MAX_ENGINES=3, active data 55 MB.
This is a same-host public LanguageTool 6.6 comparison, **not** the exact
production JAR.

| Metric | Java 6.6 | Pre-Phase-6 Rust |
|---|---:|---:|
| Idle RSS | 317.0 MB | 10.1 MB |
| Idle PSS | 315.1 MB | 10.1 MB |
| Warmed RSS | 666.0 MB | 836.1 MB |
| Warmed PSS | 664.1 MB | 836.1 MB |
| Peak RSS | 792.3 MB | 891.5 MB |
| Peak PSS | 790.4 MB | 891.5 MB |
| Short c1 throughput / p95 | 14.15 req/s / 98.95 ms | 107.77 req/s / 21.91 ms |
| Short c4 throughput / p95 | 57.44 req/s / 92.01 ms | 231.71 req/s / 30.43 ms |
| Paragraph c4 throughput / p95 | 50.34 req/s / 116.68 ms | 96.14 req/s / 77.93 ms |
| Long c1 throughput / p95 | 5.47 req/s / 332.80 ms | 3.84 req/s / 577.56 ms |
| Short c4 CPU/request | 67.00 ms | 11.48 ms |
| Paragraph c4 CPU/request | 83.53 ms | 27.63 ms |
| Long c1 CPU/request | 421.36 ms | 395.48 ms |

Interpretation:
- Java used substantially less warmed and peak RAM than pre-Phase-6 Rust in
  this comparison (666/792 MB vs 836/891 MB), while Rust idle was far lower
  (10 MB vs 317 MB).
- Rust performed substantially better on short and paragraph requests:
  short c4 throughput 4.0x Java, paragraph c4 1.9x, with much lower p95 and
  CPU per request.
- On the tested long-document single-stream workload Java was faster: long c1
  throughput 5.47 req/s vs 3.84 req/s and p95 332.8 vs 577.6 ms, although Rust
  used slightly less CPU per request because it did not spend Java's extra
  parallel core time.
- Exact-production-Java caveat: the production server was not available; this
  table cannot be presented as a production cutover proof.

## 2. Phase 6 before/after (raw 5-repetition medians)

Source: results/phase6/baseline_final.json (Phase 5 binary) and
results/phase6/optimized_final.json (final candidate), same host, same
corpora, same benchmark script, 5 repetitions each, 0 errors and 0 restarts
in all runs. Values were verified from raw JSON.

| Metric | Phase 5 original | Phase 6 optimized | Change |
|---|---:|---:|---:|
| Idle RSS | 8.0 MB | 14.2 MB | +6.2 MB (mimalloc reservation) |
| Warmed RSS | 834.3 MB | 553.6 MB | -33.6% |
| Peak RSS | 907.1 MB | 639.8 MB | -29.5% |
| Spanish short CPU/check, c1 | 11.429 ms | 1.692 ms | -85.2% |
| Mixed short CPU/check, c4 | 9.275 ms | 2.636 ms | -71.6% |
| Mixed paragraph CPU/check, c4 | 20.582 ms | 5.557 ms | -73.0% |
| Mixed long CPU/check, c1 | 368.000 ms | 77.895 ms | -78.8% |
| Phase 5 workload CPU/check, c4 | 27.149 ms | 9.244 ms | -66.0% |
| Phase 5 workload throughput, c4 | 72.9 req/s | 223.41 req/s | +206.5% |
| Phase 5 workload p95, c4 | 129.6 ms | 72.7 ms | -43.9% |
| Mixed short throughput, c4 | 214.5 req/s | 756.0 req/s | +252.5% |
| Mixed paragraph throughput, c4 | 96.5 req/s | 358.6 req/s | +271.6% |
| Mixed long throughput, c1 | 2.9 req/s | 15.0 req/s | +417% |

Per-language CPU/check highlights (median, 5 repetitions):

| Workload | Original | Optimized | Change |
|---|---:|---:|---:|
| es-ES short c4 | 11.064 ms | 1.790 ms | -83.8% |
| es-ES paragraph c4 | 37.012 ms | 4.376 ms | -88.2% |
| es-ES long c1 | 526.667 ms | 65.422 ms | -87.6% |
| ca-ES short c4 | 9.934 ms | 4.355 ms | -56.2% |
| ca-ES paragraph c4 | 19.836 ms | 8.774 ms | -55.8% |
| ca-ES long c1 | 255.500 ms | 114.091 ms | -55.3% |
| en-AU short c4 | 3.824 ms | 2.009 ms | -47.5% |
| en-AU paragraph c4 | 6.988 ms | 4.346 ms | -37.8% |
| en-AU long c1 | 103.906 ms | 63.214 ms | -39.2% |

Interpretation:
- Throughput increased about 3.1x on the Phase 5 mixed workload and ~3.5x on
  mixed short text, while aggregate CPU usage stayed around two cores
  (2.01 → 2.07 cores for the Phase 5 workload c4). The gain is much lower CPU
  cost per request and much higher capacity, not fewer total cores while
  serving three times as many requests.
- Warmed RSS fell 280.7 MB and peak RSS 267.3 MB. Idle RSS rose 6.2 MB because
  mimalloc keeps a small runtime reservation before engines load.
- Final-candidate soak evidence is the 15-minute continuous run:
  262,369 requests, 0 errors, 0 restarts, 290.35 req/s, 7.162 ms CPU/request,
  p50/p95/p99 8/58/108 ms, HWM 656.2 MB. The earlier 2h21m run was on a
  pre-final candidate before the POS-NFA commit and is not attributed to the
  final candidate.
- Phase 6 optimization stack: hot regex/tag-synthesis caching; compiled-token
  compaction and matcher scratch reuse; mandatory-token rule/disambiguation
  hint indexes; fast SRX patterns; chunker allocation/FxHash improvements;
  mimalloc immediate purge; compact u128 Thompson NFA for common POS-tag
  regexes with regex fallback.

## 3. Phase-by-phase progression

| Phase | Main goal | Key changes / evidence | Performance / memory | Linguistic quality | Deployment state | Carried forward |
|---|---|---|---|---|---|---|
| Phase 1 — Feasibility | Choose a Rust drop-in candidate | Benchmarked nlprule, ltapiserv-rs, PerfectLingua v0.2.8 (commit 819dc35), other servers; x86_64 29 en-US docs; official Java 6.9-SNAPSHOT local jar | Vanilla PerfectLingua warmed RSS 508.5 MB vs Java 1,029.7 MB; peak 512.0 vs 1,207.9 MB; idle 412.6 vs 677.5 MB; short c1 CPU 1.00 vs 12.34 ms; paragraph c1 8.06 vs 20.22 ms; long c1 47.62 vs 72.89 ms; cold first result 0.503 vs 2.073 s | Curated 54/54 Java matches; 482 official example matches + documented minor differences; clearly not target-language validation | Production Java untouched; no deployment | PerfectLingua selected; x86 results treated as early en-US evidence only |
| Phase 2 — ARM64 validation | Validate on target Ampere and target languages | Static AArch64 build 00120e4e...; exposed es-ES/ca-ES/en-AU variants; thread tuning; 6h soak; Java pinned snapshot parity | N=2 selected; ca-ES warmed 422.6 MB, es 176.0 MB, en-AU 451.6 MB single-engine; 6h soak at LT_MAX_ENGINES=6: 1,175,016 req, 0 errors, 0 restarts, steady RSS ~1,678.8 MB, avg p95 172.8–573.4 ms | Catalan 25,667 golden 0/0/0; es 7,056 corpus 11 intentional Rust-only; en-GB/en-AU/en-US example comparisons 0/0/0 | Loopback service tested as user unit; no cutover; exact production jar unavailable | ARM64 static build, thread setting, target language list, soak/rigor; broad 6-engine memory cost exposed |
| Phase 3 — Scope reduction | Cut deployment to es-ES/ca-ES/en-AU | Archived 916 files (345,779,135 bytes) with manifest/restore/provenance; active data 388 MB → 55 MB (162 files); LT_MAX_ENGINES=3; minimal binary 40db21ae... (17,977,096 B) | Memory unchanged by data pruning (~835 MB after 3 engines); cache cap 3 peak 875.8 MB vs cap 4 ~876 MB; caps 1/2 thrashed; data disk saved 333 MB; minimal-feature build gave no binary/RAM benefit | Spanish 1,059-doc corpus added; Catalan 0/0/0; en-AU audit; API contract three languages | Data archived; rollback/source preserved; service deployment documented | Minimal scope, 55 MB data, cap 3, 40db binary, three-language baselines |
| Phase 4 — Linguistic improvements | Improve Spanish local proofreading without hurting parity | Spanish local rules/phrase suggestions; 1,059-doc corpus; Catalan/en-AU gates; Java 6.6 same-host comparison | Java 6.6 warmed 666 MB vs Rust minimal 836.1 MB; Rust short c4 231.7 vs 57.4 req/s; long c1 3.84 vs 5.47 req/s (Java faster long); Rust short c4 CPU 11.48 vs 67 ms | Spanish curated 390 mistakes/610 clean/59 regional: Rust detects 369/390 vs Java 195/390; 409 vs 231 total matches; 178 validated Rust-only true positives, 0 only-Java, 0 field diffs; clean/regional 0 FP; upstream 11/11 validated | Pre-Phase-6 minimal service still candidate; no cutover | Spanish language improvements; quality gate structure; known Java 6.6 comparison; long-doc caveat |
| Phase 5 — Deployment | Persistent loopback deployment, canary, rollback, browser validation | systemd user unit perfectlingua.service on 127.0.0.1:8082; lane env; binary 40db; Tailscale inspected absent; headed Chromium official extension tests | Phase 5 canary 45 s: 3,212 req, 0 errors, 71.32 req/s, p50/p95/p99 31.1/214.5/580.0 ms, warmed 905.1/peak 939.8 MB, CPU 30.15 ms/req, 2.15 cores; idle 9.5 MB | Catalan 0/0/0; Spanish and en-AU unchanged; browser validation passed local Spanish/Catalan/en-AU, suggestions, ignored rules, dictionary, Picky, switch/restart | Service active/enabled on 8082; rollback verified; Tailscale/private HTTPS blocked; production Java untouched | Persistent loopback service as rollback reference; canary workload; deployment/rollback docs |
| Phase 6 — Performance engineering | Reduce CPU/check, total CPU, RSS, allocations without changing behavior | Profiling; regex/synthesis caches; compiled-token compaction; hint indexes; SRX fast path; chunker changes; mimalloc; compact POS NFA; 8 optimization commits | Final 5-rep medians above: warmed 834.3→553.6 MB (-33.6%), peak 907.1→639.8 MB (-29.5%), Phase 5 workload c4 CPU 27.15→9.24 ms (-66.0%), throughput 72.9→223.4 req/s (+206.5%); final 15-min soak 0 errors/restarts | All target gates remain byte-identical / 0 diffs; unit/compact-POS tests pass | Phase 6 source merged into lt-compat; final candidate staged on 8083; Phase 5 8082 untouched | Final candidate 300a64a6...; gateway/Phase 7 validation; historical baseline |

### Phase 1 early evidence verification (lead vs verified)

The Phase 1 lead values (warmed RSS ~508.5 MB vs Java ~1,029.7 MB, peak ~512
vs ~1,207.9 MB) were verified in report.md section 3.1 and its raw JSON. They
come from the upstream PerfectLingua v0.2.8 build on a 12-logical-CPU x86_64
host with English (US) only and a 29-document corpus. They are **not**
comparable one-to-one with ARM64 three-language Phase 2-6 numbers and are
not used as the pre-Phase-6 baseline.

### Unavailable historical numbers

- Exact production Java JAR checksum/version/JVM/config/rules/perf: unavailable.
- Full ARM64 HTTP benchmarks for all Phase 2 six-variant scope: partial; Phase
  2 used CLI parity plus targeted HTTP and a 6h soak; Phase 3 narrowed scope.
- Phase 2/4/5 numbers should not be mixed with Phase 6 final medians without
  noting different configurations (engine cache cap, corpus, runtime binary).

## 4. Linguistic quality comparison

Performance was not allowed to change proofreading results. Final Phase 6
outputs were byte-identical to the Phase 4/5 Rust baseline on every tracked
target-language corpus.

### Spanish

| Metric | Value |
|---|---:|
| Curated corpus documents | 1,059 (390 deliberate mistakes, 610 clean controls, 59 regional controls) |
| Java matches / Rust matches | 231 / 409 |
| Only-Java / only-Rust / shared field diffs | 0 / 178 / 0 |
| Deliberate mistakes detected | Java 195/390 (50.0%); Rust 369/390 (94.6%) |
| Clean controls flagged | 0/610 Java, 0/610 Rust |
| Regional controls flagged | 0/59 Java, 0/59 Rust |
| Upstream golden corpus | 7,056 lines: Java 3,979 / Rust 3,990 matches; only-Java 0; only-Rust 11; field diffs 0 |
| 11 upstream Rust-only cases | All 11 independently validated as genuine demonstrative/verb agreement errors; 11/11 corrections grammatical after Phase 4 suggestion fix |
| 178 curated Rust-only matches | Human-validated intentional true positives: 47 demostrativo-verbo, 101 subject-verb lexical, 29 subjunctive/indicative, 1 preposition; all on deliberate-mistake docs |

Known conservative misses: 21 deliberate mistakes remain unflagged by both
engines (lexical preposition regimes, discourse-marker commas, some
conservative collective/narrative/accent/apocope cases) and are documented in
docs/spanish-rule-coverage.md. Java is a reference implementation, not
linguistic ground truth; Rust intentionally exceeds Java where Java is less
correct.

### Catalan

- Full 25,667-line golden corpus against pinned Java oracle: 18,913 Java
  matches and 18,913 Rust matches; 0 only-Java, 0 only-Rust, 0 shared-field
  differences, 0 missing lines. Preserved in Phase 6 final candidate and
  Phase 7 validation.
- Catalan pronoms febles and agreement examples pass (e.g., TEN_TE_N and
  CONCORD_SUBJECTE_VERB); exact full-corpus parity remains the gate.

### Australian English

- 153-document audit: 82 matches each Java and Rust; 0 Java/Rust differences;
  Australian spelling clean controls, 47/47 misspellings, US-vs-AU probes and
  picky imperial unit conversion preserved.
- Phase 6 and Phase 7 outputs byte-identical to Phase 4 Rust TSV.

### Java vs Rust honesty

Java and Rust agree on shared matches, but Rust has 178 intentional Spanish
local-rule matches and 11 upstream demonstrative matches Java misses.
Conversely, Java has lower warmed/peak memory on the same ARM host and faster
pre-Phase-6 long-document throughput. The exact production Java JAR could
differ; all parity claims are against pinned Java snapshots/public LT 6.6, plus
independent human validation of Spanish local-rule additions.

## 5. Final interpretation

- **Best idle memory:** Pre-Phase-6 Rust minimal (8.0 MB before engines; 10.1 MB
  in Phase 4). Phase 6 pays +6.2 MB at idle for mimalloc (14.2 MB), still far
  below Java (317 MB Phase 4 / 677.5 MB Phase 1 idle after init).
- **Best warmed memory:** In like-for-like ARM64 three-language runs, Phase 6
  optimized is best at 553.6 MB RSS / 551.8 MB PSS, below Java 6.6 (666 MB)
  and pre-Phase-6 Rust (834.3 MB). The historical upstream Phase 1 x86_64
  en-US run had 508.5 MB warmed, but different host, scope and upstream code;
  it is not a like-for-like winner.
- **Best peak memory:** Phase 6 ARM64 three-language peak 639.8 MB, below
  Java 6.6 (792.3 MB) and pre-Phase-6 Rust (907.1 MB); upstream Phase 1 x86
  en-US peak 512 MB is not directly comparable.
- **Best short-document performance:** Phase 6 is clearly best on the target
  ARM64 deployment: Spanish short c1 CPU 1.692 ms and mixed short c4 756 req/s
  (p95 9.1 ms), versus pre-Phase-6 Spanish short c1 11.429 ms and mixed short
  c4 214.5 req/s. Phase 1 upstream x86_64 en-US showed ~1 ms short c1 CPU and
  969 req/s on a different 12-thread host; use only as historical context.
- **Best paragraph performance:** Phase 6 on ARM64: mixed paragraph c4 358.6
  req/s, 5.557 ms CPU/check, p95 18.0 ms (pre-Phase-6 96.5 req/s, 20.582 ms;
  Java 6.6 50.3 req/s, 116.7 ms p95 in its separate same-host run).
- **Best long-document performance:** Phase 6 improved the pre-Phase-6 ARM64
  long path dramatically: mixed long c1 368.0 → 77.9 ms CPU/check (-78.8%),
  throughput 2.9 → 15.0 req/s, p95 605 → 116 ms; es-ES long c1 526.7 → 65.4
  ms. This addresses the pre-Phase-6 long-document weakness relative to Java
  6.6 (where Java was faster long: 5.47 vs 3.84 req/s). There is no same-run
  exact-production-Java-vs-Phase-6 long benchmark, so no production-long
  parity claim is made.
- **Lowest CPU cost per request:** Phase 6 on the target ARM64 deployment;
  mixed short 2.636 ms, mixed paragraph 5.557 ms, mixed long 77.895 ms, Phase 5
  workload 9.244 ms (all much below Java 6.6 67/83.53/421.36 ms in the separate
  same-host Phase 4 comparison).
- **Phase 6 capacity gain:** Phase 5 mixed workload c4 went from 72.9 to 223.41
  req/s (+206.5%, ~3.1x) and mixed short c4 214.5 to 756.0 req/s (+252.5%)
  while aggregate CPU stayed around two cores; this is capacity from lower
  per-request CPU, not reduced aggregate CPU at constant offered load.
- **Remaining API compatibility gaps:** only es-ES, ca-ES and en-AU are
  served (unsupported variants rejected 400); /v2/words* is not implemented
  (POST 501/GET 405; local dictionary is client-side); /v2/configinfo is
  reduced; some shared English messages differ in markup (curly quotes vs
  <suggestion> tags); private public ingress requires the new gateway and
  Cloudflare Tunnel; exact production Java JAR remains unavailable; real
  desktop/laptop Chrome/Firefox validation remains pending.
- **Replacement judgment:** Phase 6 is a sensible replacement candidate for
  the deployed es-ES/ca-ES/en-AU target workload on measured evidence:
  substantially lower CPU per check, higher capacity, lower warmed/peak RAM
  than Java 6.6 in the available ARM comparison, and identical target-language
  linguistic outputs. It should not be called exact-production-Java parity
  until the production JAR and real-device/HTTPS gateway validation are
  completed. Keep Phase 5 8082 as immediate rollback and production Java as
  ultimate rollback until those gates and owner Cloudflare Tunnel verification
  pass.
