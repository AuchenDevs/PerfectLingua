# Phase 4 Report — Spanish Quality & Final Migration Readiness

Date: 2026-12-31 (UTC)  
Host: `bench-host` (Oracle Ampere, aarch64, 4 × Neoverse-N1, 24 GB RAM)  
Production scope: `es-ES`, `ca-ES`, `en-AU` only. Production Java (PID 829,
port 8081) untouched; no cutover, firewall, Tailscale, browser or networking
changes performed.

## 1. Verdict

**CONDITIONAL GO** — the minimal three-language service is technically ready
for a staged personal multi-device rollout after the conditions in section 8
are met: copy and compare the exact production Java artifact when access is
available, approve/apply private Tailscale HTTPS with ACL restrictions, and
complete a normal-browser pass in Chrome/Firefox available on the user's
devices. No production cutover was performed.

## 2. Deliverables

- `docs/phase4-report.md` — this report
- `docs/spanish-quality.md` — Spanish corpus, human validation vs Java parity
- `docs/spanish-rule-coverage.md` — rules, examples, exceptions, gaps
- `docs/production-comparison.md` — artifact acquisition, resource comparison
- `docs/deployment-readiness.md` — systemd + private Tailscale HTTPS + browser setup
- Updated `PerfectLingua/data/es/rules/local.xml` and
  `PerfectLingua/crates/lt/tests/spanish.rs`
- `tools/probe_production_java.sh`, `tools/run_production_java_compare.sh`
- `tools/build_es_proofreading_corpus.py`, `tools/es_proofreading_diff.py`,
  `tools/bench_java_vs_rust_phase4.py`, browser headed suite
  `$HOME/lt-browser/phase4_browser_headed.mjs`
- `results/phase4/` (differentials, summaries, resource comparison, browser evidence)

## 3. Spanish linguistic quality

### 3.1 Fixed demonstrative suggestions and extended coverage

The two known bad suggestions now use phrase spans and produce complete
corrections:

- `Esa son las razones.` — match `Esa son` (0–7) -> `Esas son` =>
  **Esas son las razones.**
- `Este son los motivos.` — match `Este son` (0–8) -> `Estos son` =>
  **Estos son los motivos.**

The symmetric problem was also fixed: plural demonstrative + singular verb +
singular adjective/participle now matches the phrase and suggests the singular
demonstrative + verb (`Estas es muy buena.` -> `Esta es muy buena.`,
`Estas está vacía.` -> `Esta está vacía.`). Singular demonstrative + plural
verb + plural predicate similarly changes the demonstrative; all 11 original
true positives and multiple variations are covered by regression tests.

### 3.2 New high-value rules

Added in `es/rules/local.xml` (data only; binary hash unchanged):

- `AGREEMENT_SUBJECT_VERB_LEXICAL` — 2 subrules for sentence-initial
  determiner + noun + indicative third-person verb mismatches
  (`El niño juegan...` -> `juega`, `Muchas personas trabaja...` ->
  `trabajan`), with collective/temporal/proper-name/upstream-verb exclusions.
- `SUBJUNTIVO_INDICATIVO` — 4 subrules:
  `Ojalá` + indicative -> subjunctive; `Espero/Esperamos que` + indicative
  -> subjunctive; negated opinion verb + `que` + indicative -> subjunctive;
  `Si` + imperfect subjunctive + comma + future -> conditional (handles
  preverbal/post-comma clitics and short clauses).
- `A_TU_PREPOSICION` — `a tú` -> `a ti` with capitalization preservation.

All new rules have positive examples, clean negatives, minimal pairs, person/
number/tense variations, suggestion round-trip assertions and interaction
checks. All 29 Spanish tests pass (`cargo test -p lt --test spanish`).
Precision was prioritized: collective/regional/ambiguous forms remain
unflagged rather than generating false positives.

### 3.3 Corpus and results

Curated corpus expanded from 537 to **1,059 documents**: 390 deliberate
mistakes, 610 clean controls, 59 regional/Latin-American controls across 10
categories.

| Metric | Java pinned | Rust |
|---|---:|---:|
| Deliberate mistakes detected (of 390) | 195 (50.0%) | **369 (94.6%)** |
| Clean controls flagged (of 610) | 0 | 0 |
| Regional controls flagged (of 59) | 0 | 0 |
| Curated corpus total matches | 231 | 409 |
| Only-Java / only-Rust / field diffs | — | 0 / 178 / 0 |
| Full upstream corpus (7,056 lines) | 3,979 matches | 3,990 matches |

The 178 only-Rust matches are exactly the intentional local-rule true positives
(101 lexical agreement, 47 demonstrative, 29 subjunctive/conditional, 1
prepositional pronoun). On the full upstream Spanish corpus only the original
11 validated demonstrative matches remain Rust-only; 0 only-Java, 0 field diffs.
**All 11 demonstrative matches are now verified with 11/11 complete, grammatical
suggestions** (`results/phase4/es_11_rust_only_validation.json`).

Known conservative gaps: 21 deliberate mistakes remain unflagged by both
engines (lexical preposition regimes, discourse-marker commas, two conservative
collective exceptions, two narrative-tense cases, two dictionary-accepted
spellings and one adjective apocope case); they are documented rather than
papered over with risky substitutions. See `docs/spanish-rule-coverage.md`.

## 4. Differential validation and regression protection

- **Pinned Java comparison:** separate parity report vs human validation in
  `docs/spanish-quality.md`. Java is the reference implementation, not
  linguistic ground truth; new local rules are justified by grammar and tests.
- **Catalan regression:** full 25,667-line golden corpus on the final static
  binary with pruned data: **lines 25667; matches Java 18913, Rust 18913;
  only-Java 0; only-Rust 0; field diffs 0; missing 0**
  (`results/phase4/catalan_regression.txt`). Valencia/Balear remain excluded
  and rejected (400).
- **Australian English regression:** 153-document audit against pinned Java:
  **0 diffs**; 82 matches each; 47/47 misspellings flagged; 28/33 US-form
  probes flagged with Australian suggestions; valid Australian spelling clean
  except two shared official flags (`programme`, `cafe`); picky
  `METRIC_UNITS_EN_IMPERIAL` matches Java. Evidence:
  `results/phase4/en_au_audit_run.txt`, `en_au_audit_summary.json`.
  No Catalan/English rules were modified.
- **Deployment scope:** `LT_LANGUAGES=es-ES,ca-ES,en-AU`,
  `TOKIO_WORKER_THREADS=2`, `LT_MAX_ENGINES=3`; binary SHA-256
  `40db21ae80bcfd717441ecbf29ab7f5522d81f633cf97741b405a04576e25303`.

## 5. Production Java artifact and resource comparison

### 5.1 Exact production JAR

Still **unavailable on bench-host**: no production-host credentials/SSH config or
Tailscale CLI exist here, and only public LT 6.6 and pinned source
`622328535865050c077ccb64cabb5fad77038bc4` are present. Production-era docs
name `4e94fd9` (6.9-SNAPSHOT, 2026-07-20) but no such JAR was found; its
checksum/runtime/enabled rules/fastText/dictionaries/custom rules remain
unrecorded. A read-only acquisition script and later comparison wrapper are
provided:
`tools/probe_production_java.sh` (reads /proc, copies JAR/config outside the
service tree, GET metadata only; never signals/restarts/reconfigures) and
`tools/run_production_java_compare.sh`. Details and commands:
`docs/production-comparison.md`.

### 5.2 Same-host resource comparison

Measured sequentially on bench-host: public LT 6.6 HTTPServer
(`maxCheckThreads=2`, JDK 21, G1, Xmx1g) vs Rust minimal
(`TOKIO_WORKER_THREADS=2`, `LT_MAX_ENGINES=3`). Raw:
`results/phase4/production_resource_comparison.json`.

| Metric | Java 6.6 | Rust minimal |
|---|---:|---:|
| Idle RSS / PSS | 317.0 / 315.1 MB | **10.1 / 10.1 MB** |
| Warmed RSS / PSS | **666.0 / 664.1 MB** | 836.1 / 836.1 MB |
| Peak RSS / PSS | **792.3 / 790.4 MB** | 891.5 / 891.5 MB |
| Short c1 rps / p95 | 14.15 / 99.0 ms | **107.77 / 21.9 ms** |
| Short c4 rps / p95 | 57.44 / 92.0 ms | **231.71 / 30.4 ms** |
| Paragraph c4 rps / p95 | 50.34 / 116.7 ms | **96.14 / 77.9 ms** |
| Long c1 rps / p95 | **5.47 / 332.8 ms** | 3.84 / 577.6 ms |
| Short c4 CPU ms/req / cores | 67.00 / 2.84 | **11.48 / 1.97** |
| Long c1 CPU ms/req | 421.36 | **395.48** |

Rust uses far less idle memory and CPU/runtime on everyday short/paragraph
texts; Java 6.6 has lower warmed/peak RSS and is faster on the long-document
single-stream workload in this baseline. These are same-machine measurements
against LT 6.6 (not the exact production JAR, and without production fastText);
they do not justify changing the selected three-engine cache.

## 6. Browser integration

- Official LanguageTool extension v11.5.0 tested in **headed Chromium** under
  Xvfb (normal browser window, not only headless) with three concurrent tabs:
  Spanish (`es-ES`), Catalan (`ca-ES`), Australian English (`en-AU`),
  automatic detection, suggestions card, ignored rule (client-side),
  local personal dictionary (client-side), Picky mode
  (`METRIC_UNITS_EN_IMPERIAL`), and unsupported preferred-variant fallback.
  Evidence: `results/phase4/browser/headed_evidence.json` + screenshots.
- Extension static catalogue still lists excluded variants; server auto mode
  falls back safely (`en-US` preferred -> `en-AU`; `ca-ES-valencia`
  preferred -> `ca-ES`), both HTTP 200; explicit unsupported codes still
  return 400. Users should select en-AU and ca-ES in extension options.
- No system Chrome or Firefox is installed on bench-host; Firefox/system-Chrome
  manual GUI validation and the real device pass remain on the pre-cutover
  checklist (`docs/deployment-readiness.md`). No browser settings were
  modified.

## 7. Deployment/networking readiness

Prepared (not applied): systemd user unit on `127.0.0.1:8082` with env
`LT_LANGUAGES=es-ES,ca-ES,en-AU`, `TOKIO_WORKER_THREADS=2`,
`LT_MAX_ENGINES=3`; Tailscale Serve private HTTPS front (no Funnel, tailnet
ACL restricted to authorized devices); vanilla extension custom server URL
configuration; rollback and archive restoration. See
`docs/deployment-readiness.md` for exact commands and verification. No
Tailscale/firewall/browser/production networking changes were made.

## 8. Conditions for staged cutover

1. Copy the exact production Java JAR/config read-only using
   `tools/probe_production_java.sh` (when authorized access is available),
   record checksum/version/runtime/rules/fastText/dictionaries/custom rules,
   and run `tools/run_production_java_compare.sh` against the shadow Rust
   service; review any production-JAR-only differences.
2. Approve and apply private Tailscale Serve HTTPS + restricted ACL; verify
   loopback-only Rust bind, no Funnel, and public unreachability.
3. Complete a normal-browser pass in the user's actual Chrome and Firefox
   (where available) on desktop/laptop; extension configured en-AU/ca-ES.
4. Accept documented Spanish intentional differences and limitations:
   11 validated demonstrative true positives, new local rules, 21 shared
   conservative misses, two imperfect homograph extra suggestions, client-side
   dictionary only (`/v2/words*` 501/405), static extension variant catalogue.
5. Keep production Java as rollback; cut over in stages with rollback tested.

**CONDITIONAL GO**
