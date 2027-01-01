# Phase 2 Production Validation Report — PerfectLingua on Oracle Ampere ARM64

Date: 2026-12-31 (UTC)  
Host: `bench-host` (`aarch64`, Oracle Ampere, 4 × Neoverse-N1, 24 GB RAM, no swap)  
Working copy: `/path/to`  
Production Java (PID 829, port 8081) is on a different host and was not touched.

## 1. Scope and safety constraints

Validated the Rust PerfectLingua server as a candidate replacement for the LanguageTool HTTP v2 surface for
Catalan (`ca-ES`, `ca-ES-valencia`, `ca-ES-balear`), Spanish (`es` / `es-ES`, plus `es-AR` probe) and
English (`en-GB`, `en-AU`; `en-US` used as control).

Constraints observed throughout:

- No stop/restart/reconfigure of production Java PID 829 or port 8081. Port 8081 was not present on this host.
- Rust server bound loopback only: `127.0.0.1:8082`. No public exposure, firewall, or Tailscale changes.
- No production cutover. No production data or configuration was changed.
- Temporary test servers/processes were stopped after validation; the six-hour soak ran alone.
- Measurements below are labelled **measured on ARM64** unless marked as prior evidence or assumption.

## 2. Deliverables and source changes

Deployment artifacts:

- `deploy/perfectlingua.service` — user/systemd unit, loopback-only `serve --addr 127.0.0.1:8082 --allow-origin '*'`
- `deploy/perfectlingua.env` — `LT_DATA_DIR`, `TOKIO_WORKER_THREADS=2`, `LT_MAX_ENGINES=6`, `RUST_BACKTRACE=0`
- `deploy/README.md` — install, health, network and rollback notes
- `bin/lt-cli` — final statically linked AArch64 executable
- `docs/phase2-report.md` — this report

Source changes committed in the PerfectLingua repository on this host:

1. `feat: add Australian English and expose es-ES` — en-AU speller over existing `en_AU.dict` /
   `spelling_en-AU.txt` with rule id `MORFOLOGIK_RULE_EN_AU`; no US/GB variant-replace rule for en-AU;
   `en-AU` listed by `/v2/languages`; bare `es` resolves to `es-ES`.
2. Imperial unit conversion support for en-GB/en-AU (`METRIC_UNITS_EN_IMPERIAL`) matching Java's
   `UnitConversionRuleImperial`: UK spelling and imperial pints/gallons/fluid ounces; US rule remains for en-US.
   Also exposed `es-ES` in default variants.

## 3. ARM64 compatibility and runtime

Measured on the target host:

- Kernel/architecture: `Linux 7.0.0-1015-oracle aarch64 GNU/Linux`
- CPU: 4 × `Neoverse-N1`, 1 thread/core, 4 cores; RAM 23,972 MB, 0 swap
- Toolchain: `rustc 1.98.1`, `cargo 1.98.1`, Node v26.15.1, Python 3.12.16, Temurin JDK 21.0.13.1+2
- Final binary: `bin/lt-cli`, 18 MB, static ELF executable, AArch64, no dynamic section / libc dependency,
  SHA-256 `00120e4e215951b4f4632f8900d9b97aa959dcc298d98a92e1fb4c91f21f2421` (rebuilt static after dynamic
  intermediate builds; see section 10 for which tests were rerun with the static binary).
- Server bind/ready time: 0.0103–0.0105 s across fresh starts.
- First check after process start (warm OS page cache): ca-ES 1.28 s, es 0.58 s, en-GB 1.27 s, en-AU 1.28 s.
  Earlier cold-page-cache starts in the thread-tuning run took 4.33–4.55 s for first Catalan check.
- Server threads with `TOKIO_WORKER_THREADS=2`: 3 OS threads (runtime + 2 workers).
- Memory plateau with all six priority engines loaded (`LT_MAX_ENGINES=6`): about 1.78 GB RSS (measured by
  repeatedly warming ca-ES, ca-ES-valencia, ca-ES-balear, es-ES, en-GB, en-AU); no unbounded growth observed.

## 4. Catalan parity

**Measured on ARM64, final Rust engine:**

- Full Catalan golden corpus `PerfectLingua/docs/parity/golden/ca-full.txt` (25,667 lines) run with
  `--lines --jobs 4 --today 2026-12-31`:
  - Rust (final static binary): rc 0, 71.92 s wall, 4m42.8s user CPU, 44,580 TSV lines
  - Java pinned snapshot golden `ca-full.java.tsv` verified byte-identical to the freshly built pinned Java
    `/tmp/lt-java-ca-pinned.tsv` (44,580 lines)
  - Comparison: **lines: 25667; matches Java: 18913, Rust: 18913; only Java: 0; only Rust: 0; field diffs: 0;
    missing lines: 0**
- Live per-line Java comparison on a 2,000-line Catalan sample (same sentence set, final static binary): Java pinned
  16.65 s vs Rust 6.93 s; both 1,357 matches, 0/0/0.
- Catalan variants on ARM64 HTTP smoke: `ca-ES-valencia` returns Valencian rules
  (`EXIGEIX_ACCENTUACIO_VALENCIANA`), `ca-ES-balear` is accepted and returns its variant language code;
  variant probes passed in the soak driver smoke run.
- Prior x86 HTTP differential evidence (copied results, not rerun on ARM): `ca-ES-valencia` 449 texts
  precision/recall 1.0; `ca-ES-balear` 449 texts 2 false negatives / 1 false positive (F1 0.9933).
  **Limitation:** full ARM HTTP differential for the two Catalan sub-variants was not rerun; only smoke tests
  and main `ca-ES` full golden parity were rerun on ARM.

## 5. Spanish parity

**Measured on ARM64:**

- `es-full.txt` (7,056 lines), Java pinned `es` vs Rust `es`:
  - Java 3,979 matches, Rust 3,990 matches
  - only Java: 0; only Rust: 11; field diffs: 0; missing lines: 0
  - All 11 Rust-only matches are `AGREEMENT_DEMONSTRATIVE_VERB` on genuine agreement errors that Java
    misses (e.g. `Estos es un problema.`, `Esos está muy buenos.`, `Este son los motivos.`). Per divergence
    policy this is **intentional: Rust more correct**; confirm product accepts these extra true positives.
  - Runtime same sample (final static binary): Java 24.58 s vs Rust 20.51 s.
- Priority Spanish probes: `es-ES` 10 cases 0 diffs; `es-AR` 1 case 0 diffs.
- Bare `es` resolves to `es-ES` in `/v2/languages` and HTTP checks.

## 6. English variants and Australian English

**Measured on ARM64:**

- `/v2/languages`: 46 entries; includes `en-AU` (`English (Australian)`), `en-GB`, `es-ES`, and Catalan variants.
- en-AU implementation uses `en_AU.dict` / `spelling_en-AU.txt`, rule id `MORFOLOGIK_RULE_EN_AU`, and no
  US/GB replacement rule. Clean Australian spellings `colour`, `neighbour`, `organised`, `realised`,
  `recognised` in context produce zero spelling matches; `recieve` / `teh` produce `MORFOLOGIK_RULE_EN_AU`
  with suggestions `receive`/`relieve` and `the`/`ten`.
- Per-line Java-vs-Rust corpus comparison on 1,000 English `en-examples` lines each:
  - en-GB: Java 804 / Rust 804; only Java 0; only Rust 0; field diffs 0; runtime 15.62 s vs 2.89 s
  - en-AU: Java 719 / Rust 719; only Java 0; only Rust 0; field diffs 0; runtime 16.02 s vs 2.88 s
  - en-US: Java 824 / Rust 824; only Java 0; only Rust 0; field diffs 0; runtime 14.61 s vs 2.85 s
- Picky unit conversion regression test (three variants × five sentences):
  - Java pinned vs Rust final static binary: 15 matches each, 0 only-Java, 0 only-Rust, byte-identical
    rule/offsets/message/suggestions. en-GB/en-AU use `METRIC_UNITS_EN_IMPERIAL` with litres/imperial pints
    (e.g. `3 pints (1.7 l)`); en-US uses `METRIC_UNITS_EN_US` (e.g. `3 pints (1.42 l)`).
- Priority HTTP compatibility probe:
  - `es-ES` 0 diffs; `es-AR` 0 diffs
  - `en-AU`: 1 case with diff (only shared grammar rules `THIS_NNS`/`PLURAL_VERB_AFTER_THIS` message
    punctuation: Java HTTP `<suggestion>...` vs Rust curly quotes); all spelling cases now match exactly
    (was 5 diff cases before en-AU implementation)
  - `en-GB`: 2 cases diff (same shared rule message punctuation plus `OXFORD_SPELLING_Z_NOT_S` message
    punctuation); suggestions and rule ids match
  - `en-US`: 1 case diff (same shared rule message punctuation)

## 7. Browser extension validation

Extension: official Chrome extension v11.5.0 unpacked, loaded in Playwright Chromium headless on ARM64.
Privacy gate was satisfied via `chrome.storage.sync` keys `apiServerUrl`, `allowRemoteCheck=true`,
`acceptedTermsOfServiceVersion`. Options UI showed and persisted `enVariant=en-AU` and
`caVariant=ca-ES-valencia`.

Measured evidence (`results/browser/evidence.json`, screenshots in `results/browser/`):

| Case | Request settings | Server result | UI result |
|---|---|---|---|
| Catalan | auto detection, level=picky | `ca-ES`, `CONCORD_SUBJECTE_VERB` suggestion `va` | errors badge 1 |
| Spanish | auto detection, level=picky | `es-ES`, `MORFOLOGIK_RULE_ES` on `mensage` | errors badge 1 |
| English GB | `preferredVariants=en-GB,...`, level=picky | `en-GB`, `THIS_NNS`, `PLURAL_VERB_AFTER_THIS`; `colour` clean | errors badge 2 |
| English AU | `preferredVariants=en-AU,...`, level=picky | `en-AU`, 2 grammar + 2 `MORFOLOGIK_RULE_EN_AU`; `colour` clean | errors badge 4 |
| en-AU details card | click error + toolbar | suggestions `These`, `is`, `receive`, `the` | "Suggestions" card shows grammar/spelling messages and suggestion buttons |
| Rule ignored | `ignoredRules=[THIS_NNS]` | response still contains both matches (extension allowlist sends only `OXFORD_SPELLING_Z_NOT_S` in `disabledRules`) | toolbar badge drops 2 → 1 (client-side ignored-rule filtering works) |
| Rule ignored server-side | `ignoredRules=[OXFORD_SPELLING_Z_NOT_S]` | request `disabledRules=WHITESPACE_RULE,OXFORD_SPELLING_Z_NOT_S`; response matches `[]` | no errors |
| Local dictionary | `dictionary=['testt']` | server still flags `MORFOLOGIK_RULE_EN_US` on `testt` | toolbar "no errors" (client-side dictionary filtering works) |

Limitations:

- Browser tests were headless Playwright Chromium, not a manual Chrome/Firefox GUI pass.
- Custom dictionary server API `/v2/words*` is not implemented (POST returns 501; GET returns 405). The
  extension's local `dictionary` setting works client-side only; server-side account dictionary is unsupported.
- `/v2/configinfo` remains a reduced shape (documented in prior x86 audit).
- Extension options expose Catalan and Valencian, not Balear; Balear is available through the server API.

## 8. Thread tuning and performance on ARM64

Tuning run (Catalan mixed workload, fresh server per thread count, same ARM64 host, `results/arm64/tuning/`):

| `TOKIO_WORKER_THREADS` | Ready (s) | First check (s) | Warmed RSS (MB) | Peak RSS (MB) | Mixed all c2 rps | Mixed all c2 p95 (ms) | Short c4 rps | Short c4 p95 (ms) | Long c4 rps | Long c4 p95 (ms) |
|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 1 | 0.0105 | 4.33 | 336.8 | 337.8 | 34.8 | 349.6 | 83.6 | 81.7 | 2.8 | 1846.8 |
| 2 | 0.0105 | 4.55 | 352.7 | 357.2 | **50.6** | **71.2** | **121.1** | **60.6** | **3.2** | 1942.1 |
| 4 | 0.0105 | 4.37 | 376.7 | 392.0 | 48.5 | 77.9 | 115.2 | 76.9 | 2.0 | 2744.9 |
| 8 | 0.0105 | 4.42 | 385.0 | 409.1 | 45.5 | 81.5 | 104.3 | 86.6 | 1.9 | 2881.6 |

Decision: `TOKIO_WORKER_THREADS=2`. It gives the best mixed-load throughput and better short/paragraph tails than
4/8 with lower CPU and RSS. N=8 only edged mixed c8 (52.9 vs 44.5 rps) while increasing RSS, CPU and p95 tail
(371.3 vs 330.9 ms); not worth it on a 4-OCPU host shared with the VPS workload.

Per-language measurements at N=2 (`TOKIO_WORKER_THREADS=2`, `results/arm64/per_language.json`):

| Language | First check (s) | Idle / warmed / peak RSS (MB) | Short c4 rps (p95 ms) | Paragraph c4 rps (p95 ms) | Long c1 rps (p95 ms) |
|---|---:|---|---:|---:|---:|
| ca-ES | 1.28 | 403.4 / 422.6 / 422.8 | 219.6 (28.8) | 103.6 (60.2) | 4.1 (266.8) |
| es | 0.58 | 146.7 / 176.0 / 178.2 | 180.6 (39.3) | 56.7 (115.1) | 2.0 (579.3) |
| en-GB | 1.27 | 413.7 / 448.2 / 452.1 | 537.3 (9.3) | 297.8 (19.8) | 15.4 (98.3) |
| en-AU | 1.28 | 414.7 / 451.6 / 452.7 | 541.0 (9.2) | 312.2 (19.0) | 15.3 (96.2) |

Engine-cache sizing: the server keeps one engine per language variant. With `LT_MAX_ENGINES=4`, loading the
three Catalan variants plus es-ES/en-GB/en-AU caused repeated engine reloads (about 1.1 s per variant probe)
while RSS plateaued near 1.78 GB. `LT_MAX_ENGINES=6` was selected so all six priority variants stay cached;
this is still well within the 24 GB host memory budget.

## 9. Six-hour soak test

A single Rust service instance was run for the full six-hour soak with the chosen production configuration:
`TOKIO_WORKER_THREADS=2`, `LT_MAX_ENGINES=6`, `LT_DATA_DIR=.../PerfectLingua/data`, loopback
`127.0.0.1:8082`, concurrency 4. Workload mix: ca-ES 40%, es-ES 25%, en-GB 17.5%, en-AU 17.5%;
short 55%, paragraph 35%, long 10%. Metrics sampled every 10 s, interval rollups every 60 s, health/rule probes
every 5 minutes; no other benchmark server ran and no manual requests were sent to the service during the soak.

| Metric | Result |
|---|---:|
| Start / end (UTC) | 2026-12-31T05:23:27Z / 11:23:29Z |
| Actual duration | 21,602 s (6 h 0 m 2 s) |
| Total requests | 1,175,016 |
| HTTP 200 / errors | 1,175,016 / 0 (error rate 0.0) |
| Per-language requests | ca-ES 470,261; es-ES 293,252; en-GB 205,771; en-AU 205,732 |
| Health/rule probes | 576 (72 per probe × 8 probe types), 0 failures |
| Service restarts | 0 |
| RSS after 5 min (steady) | min 1,670.3 MB, max 1,678.8 MB, end 1,678.8 MB |
| RSS overall (incl. startup) | min 9.8 MB, max 1,678.8 MB; p50 1,676.9, p95 1,678.6 MB |
| Threads | 3 steady; transient max 11 during initial engine loading |
| Journal panics / error lines | 0 / 0 (service produced no journal entries during soak) |

Interval latency (mixed short/paragraph/long workload, concurrency 4; averages of 60-second window percentiles):

| Language | Requests | Avg p50 (ms) | Avg p95 (ms) | Avg p99 (ms) | Max single (ms, steady >5 min) |
|---|---:|---:|---:|---:|---:|
| ca-ES | 470,261 | 36.0 | 277.3 | 397.9 | 1,083.9 |
| es-ES | 293,252 | 45.1 | 573.4 | 639.2 | 1,356.6 |
| en-GB | 205,771 | 26.6 | 176.5 | 329.1 | 758.6 |
| en-AU | 205,732 | 26.6 | 172.8 | 323.0 | 807.9 |

Notes: initial cold engine loads produced ~1.75–1.84 s single-request maxima in the first minutes; after warm-up
the worst single request was 1.36 s. The higher es-ES p95 reflects the 10% long-document share hitting the
Spanish pipeline under concurrency 4, not errors. Raw evidence:
`results/soak/{summary.json,metrics.jsonl,intervals.jsonl,probes.jsonl,analysis.json,journal.log}`.

## 10. Java baseline and compatibility notes

- Public stable LanguageTool 6.6 was installed/extracted; pinned upstream snapshot
  `622328535865050c077ccb64cabb5fad77038bc4` (6.9-SNAPSHOT) was built from source on ARM64 with Temurin
  JDK 21.0.13.1+2 and Maven 3.9.11. `CheckDump` was compiled against each classpath.
- The exact July production Java jar was **not available** on this host. Therefore all "Java vs Rust" claims
  above are against the pinned snapshot (plus 6.6 probes), not against the exact production artifact.
- Version drift is real: on a 2,000-line Catalan sample, LT 6.6 vs pinned 6.9-SNAPSHOT had 421 only-6.6,
  454 only-pinned and 28 field diffs, while Rust matched the pinned snapshot 0/0/0. Priority small corpus
  probes between 6.6 and pinned had 0 rule/span differences.
- ARM64 Java comparison was CLI `CheckDump` vs Rust CLI on identical inputs; no full ARM Java HTTP server
  load benchmark was run. Prior x86 performance comparisons remain in `results/` but are not ARM measurements.
- Final static deployment binary verification: the final static AArch64 binary (SHA-256
  `00120e4e215951b4f4632f8900d9b97aa959dcc298d98a92e1fb4c91f21f2421`) was rerun on the full Catalan golden
  (0/0/0), all five per-line Java comparison sets (tables above), the 15-match imperial/US unit-conversion
  oracle comparison (0 diffs), and the complete browser extension suite; the six-hour soak ran on this static
  binary.

## 11. Blockers and documented limitations

1. **Exact production Java jar unavailable.** Parity was proven against pinned 6.9-SNAPSHOT (and probed
   against 6.6), not the unknown July production build. Before cutover, run the same golden differential
   against the exact production jar; Catalan 6.6-vs-pinned drift shows this matters.
2. **Spanish intentional extra matches.** 11/7,056 lines have Rust-only `AGREEMENT_DEMONSTRATIVE_VERB`
   matches on genuine agreement errors; product must accept Rust being more correct than Java here.
3. **Catalan sub-variant HTTP coverage on ARM.** Main `ca-ES` full 25,667-line golden parity is 0/0/0 on ARM;
   `ca-ES-valencia` and `ca-ES-balear` were smoke-tested on ARM, while full 449-text HTTP differential results
   are prior x86 evidence (balear had 2 FN / 1 FP).
4. **HTTP message markup differences.** Some shared English grammar/Oxford rules differ in message markup
   (`<suggestion>` vs curly quotes) between Java HTTP and Rust HTTP; rule ids, ranges and suggestions match.
   Browser UI renders the Rust messages/suggestions correctly.
5. **Custom dictionary API and configinfo gap.** `/v2/words*` returns 501 for POST (405 for GET); only the
   extension's local client-side dictionary works. `/v2/configinfo` is reduced relative to Java.
6. **Browser testing scope.** Headless Playwright Chromium with unpacked official extension v11.5.0; no manual
   GUI pass in regular Chrome/Firefox.
7. **Out-of-scope variants.** First-class validation covers ca-ES/ca-ES-valencia/ca-ES-balear, es/es-ES/es-AR,
   en-GB/en-AU/en-US. Other English variants (en-CA/en-NZ/en-ZA) were not fully validated; en-CA/en-NZ unit
   conversion and en-ZA rule set are not claimed complete.

## 12. Deployment and rollback instructions

These files were tested as a `systemctl --user` unit on this host; the production cutover was **not** performed.
The unit binds `127.0.0.1:8082` only. Do not enable or point production traffic at it until the migration is
approved.

### Deploy (approved migration only)

1. Verify production Java is still healthy on its own host/port 8081; do not stop or reconfigure it.
2. Copy the release artifacts to the target directory (this validation used `/path/to`):
   `bin/lt-cli`, `PerfectLingua/data/`, `deploy/perfectlingua.service`, `deploy/perfectlingua.env`.
3. Verify the binary: `sha256sum bin/lt-cli` and confirm the AArch64 static build; confirm
   `LT_DATA_DIR` points at `.../PerfectLingua/data`.
4. Install the unit (user unit tested here; for system-wide install copy to `/etc/systemd/system/` and adjust
   `User`/`Group`):
   ```sh
   mkdir -p ~/.config/systemd/user
   cp deploy/perfectlingua.service deploy/perfectlingua.env ~/.config/systemd/user/
   systemctl --user daemon-reload
   systemctl --user start perfectlingua.service
   ```
5. Health checks:
   ```sh
   systemctl --user is-active perfectlingua.service
   curl -fsS http://127.0.0.1:8082/v2/info
   curl -fsS http://127.0.0.1:8082/v2/languages
   ss -ltnp | grep 8082   # must show 127.0.0.1:8082 only
   ```
6. Point the browser extension custom server URL at the Rust endpoint (or the approved Tailscale/reverse-proxy
   front that forwards to `127.0.0.1:8082`) only after approval; do not bind 0.0.0.0 without an authenticated
   private network front.
7. Watch `journalctl --user -u perfectlingua.service -f` and `/v2/info` during canary traffic.

### Rollback

Nothing in production was changed by validation. If the Rust unit was started for a rollout and must be
rolled back:

```sh
systemctl --user disable --now perfectlingua.service 2>/dev/null || true
rm -f ~/.config/systemd/user/perfectlingua.service ~/.config/systemd/user/perfectlingua.env
systemctl --user daemon-reload
# If a reverse proxy was switched, restore its upstream to production Java 127.0.0.1:8081 and reload it.
# Point the browser extension custom server URL back to the production endpoint.
```

Keep the production Java installation and its data untouched; it remains the rollback target. Verify port 8082
is closed after stopping the Rust unit.

## 13. Decision

The six-hour soak passed with 1,175,016 requests, zero errors and stable steady-state RSS, and the priority
language checks pass with documented limitations (section 11). Resolve the exact-production-jar differential
and accepted intentional/known gaps before cutting production traffic over.

READY WITH DOCUMENTED LIMITATIONS
