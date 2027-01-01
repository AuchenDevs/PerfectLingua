# PerfectLingua

[![CI](https://github.com/AuchenDevs/PerfectLingua/actions/workflows/ci.yml/badge.svg)](https://github.com/AuchenDevs/PerfectLingua/actions/workflows/ci.yml)
[![License](https://img.shields.io/badge/License-LGPL--2.1--or--later-blue.svg)](LICENSE)

> [!IMPORTANT]
> **PerfectLingua is an independent fork of [LingoTweaker](https://github.com/fiduswriter/LingoTweaker)**, which is itself a Rust port of [LanguageTool](https://languagetool.org).
> PerfectLingua is not affiliated with or endorsed by LanguageTool. Upstream licenses and attribution are kept.

**A fast, precision-focused language server for `es-ES`, `ca-ES`, and `en-AU`.**

PerfectLingua combines a Rust LanguageTool-compatible engine with targeted Spanish, Catalan, and Australian English rule overlays, keyboard-aware spelling suggestions, and a drop-in `/v2/*` HTTP API.

> [!TIP]
> **Primary targets:** `es-ES` · `ca-ES` (central Catalan, non-Valencian) · `en-AU`.
> `LT_LANGUAGES=es-ES,ca-ES,en-AU` restricts the deployed server to these three variants.

## Index

- [Why PerfectLingua?](#why-perfectlingua)
- [Highlights](#highlights)
- [Precision benchmarks](#precision-benchmarks)
- [Performance benchmarks](#performance-benchmarks)
- [Quick start](#quick-start)
- [API example](#api-example)
- [Testing](#testing)
- [Repository layout](#repository-layout)
- [Contributing, issues & security](#contributing-issues--security)
- [License & credits](#license--credits)

## Why PerfectLingua?

LingoTweaker already gives a fast Rust engine and strong LanguageTool compatibility. PerfectLingua adds a focused quality pass on top:

- **More Spanish coverage** — 56 targeted `es-ES` rules, including agreement, dequeísmo/queísmo, typography, and picky style rules.
- **Better Australian English** — `en_AU.dict` / `MORFOLOGIK_RULE_EN_AU`, Australian spellings, decimal time, single quotes, and a local accepted-word list.
- **Central Catalan accuracy** — updated Catalan dictionaries (3.4), 30 targeted calque rules, and `EVITA_PRONOMS_VALENCIANS` enabled for `ca-ES` only.
- **Fast by default** — picky rules are pre-gated by tier and do not tax the default checking path.
- **Portable** — Rust library, CLI, HTTP server, and Node.js/Python bindings.

## Highlights

- **Drop-in API** — same `/v2/*` endpoints, parameters, and JSON shape as LanguageTool.
- **Offline data** — vendored rules, dictionaries, and models with per-file SHA-256 provenance in `data/manifest.json`.
- **Picky tier** — `level=picky` enables style/preference rules; `level=default` stays focused on correctness.
- **Deterministic regression gates** — engine examples, audit corpora, and language tests run in CI.
- **Clean local setup** — `.env.example` included; copy it to `.env` and run.

## Precision benchmarks

**Corpora:** Spanish proofreading (1,059 docs), en-AU audit (153 docs), and the PerfectLingua audit regression corpus (594 rows, including clean controls). Higher detection is better; lower false positives is better.

| Corpus / metric | LanguageTool 6.8 | Original LingoTweaker 0.2.8 | PerfectLingua |
|---|---:|---:|---:|
| Spanish proofreading — deliberate mistakes caught (of 390) | 195 (50.0%) | 236 (60.5%) | **369 (94.6%)** |
| Spanish proofreading — clean + regional false positives (of 669) | 0 | 0 | **0** |
| en-AU audit — US forms flagged with AU spelling (of 33) | 28 | 0 (uses US speller) | **31** |
| en-AU audit — misspellings flagged (of 47) | 47 | 47 | **47** |
| en-AU audit — clean controls flagged (of 71) | 3 | 55 | **1** (shared `cafe` rule) |
| New audit regression corpus — expected outcomes (594 rows) | — | — | **594 / 594** |

PerfectLingua keeps the upstream engine's core strength while adding targeted Spanish/Catalan/en-AU rules and guardrails. The audit corpus covers 270 Spanish, 164 Catalan, and 160 en-AU rows plus 561 isolated rule examples — all passing.

## Performance benchmarks

**Hardware:** 4 vCPU ARM Neoverse-N1 (aarch64), 24 GB RAM. Local loopback server, 2 worker threads, 4 concurrent clients, 3-second closed-loop runs, 3-run medians, 0 errors. LanguageTool 6.8 figures come from the same-host 26-scenario benchmark; original LingoTweaker and PerfectLingua were measured with the same script.

| Workload / metric | LanguageTool 6.8 | Original LingoTweaker 0.2.8 | PerfectLingua |
|---|---:|---:|---:|
| `es_short` — req/s · p95 latency | 64.0 · 86.6 ms | 174.3 · 40.7 ms | **1,194 · 5.28 ms** |
| `ca_short` — req/s · p95 latency | 53.8 · 92.5 ms | 202.3 · 29.7 ms | **466 · 12.85 ms** |
| `en_short` — req/s · p95 latency | 64.2 · 92.5 ms | 528.3 · 10.1 ms | **996 · 5.80 ms** |
| `mixed_short` — req/s · p95 latency | 76.4 · 100.0 ms | 223.6 · 32.2 ms | **765 · 8.78 ms** |
| CPU per mixed request | 30.7 ms | 8.86 ms | **2.58 ms** |
| Idle RSS / warmed RSS / peak RSS | 317 / 745 / 1,179 MB | 9.8 / 837 / 863 MB | **14.1 / 552 / 623 MB** |

> [!NOTE]
> Original LingoTweaker is the upstream 0.2.8 baseline. PerfectLingua is the rebranded branch with the performance optimizations and precision overlays. Full 2,000-line CLI sweeps show default-path latency within ±1.7% and RSS within ±5 MB versus the pre-audit optimized build.

## Quick start

Requirements: Rust **1.89+** (stable toolchain), `git`. Run from the repository root.

```sh
git clone https://github.com/AuchenDevs/PerfectLingua.git
cd PerfectLingua

cp .env.example .env
set -a; . ./.env; set +a

# Build and start the compatible language server
cargo run --release -p lt-cli -- serve --addr 127.0.0.1:8081
```

`.env` is ignored by git. It sets `LT_DATA_DIR=./data`, the served languages, and the fast default-path options. For a persistent service, use your process manager with the same environment variables.

Prefer the sibling authentication/dashboard layer? See the **PerfectLingua-Gateway** repository.

## API example

```sh
curl -s http://127.0.0.1:8081/v2/languages

curl -s -X POST http://127.0.0.1:8081/v2/check \
  --data-urlencode 'language=es-ES' \
  --data-urlencode 'text=hola, cómo estás?'
```

Expected Spanish match: `ES_QUESTION_MARK` on `cómo` with replacement `¿cómo`.

For `level=picky`, add `--data-urlencode 'level=picky'` to enable style/preference rules.

## Testing

```sh
# Focused target-language gates
cargo test -p lt --test audit_rules --test spanish --test catalan

# Engine/unit suite
cargo test -p lt --lib

# HTTP contract tests
cargo test -p lt-http --lib
```

Some upstream-language unit tests require dictionaries not vendored in this three-language checkout; the target-language and shared tests are the release gate.

## Repository layout

| Path | Purpose |
|---|---|
| `crates/lt` | Core engine, language rules, pipeline |
| `crates/lt-http` | LanguageTool-compatible HTTP API |
| `crates/lt-cli` | CLI, batch checks, parity tools |
| `crates/lt-pattern` / `lt-disambig` | XML rule and disambiguation engines |
| `crates/lt-tagger` / `lt-spell` | Morphological tagging and spelling |
| `crates/lt-data` | Vendored-data packing and discovery |
| `crates/lt-py` / `lt-node` | Python and Node.js bindings |
| `crates/perfectlingua` | Publishable Rust facade (`use lt::Engine`) |
| `data/` | Vendored rules, dictionaries, models, manifest |
| `scripts/` | CI, parity, data sync, release tooling |
| `docs/` | Architecture, compatibility, parity notes |

## Contributing, issues & security

- Read [`CONTRIBUTING.md`](CONTRIBUTING.md) for local setup, test requirements, and the PR checklist.
- Use the GitHub issue templates for bug reports and feature requests.
- Please report security issues privately as described in [`SECURITY.md`](SECURITY.md).
- Never commit `.env`, credentials, tokens, local databases, or runtime state.

## License & credits

- Port, glue, and local overlay code: **LGPL-2.1-or-later** — see [`LICENSE`](LICENSE).
- Vendored LanguageTool rules, dictionaries, and models keep their upstream licenses; see [`THIRD_PARTY_NOTICES.md`](THIRD_PARTY_NOTICES.md), [`licenses/README.md`](licenses/README.md), and per-file `data/manifest.json`.
- Forked from [LingoTweaker](https://github.com/fiduswriter/LingoTweaker); LanguageTool is a project of its respective authors.

Maintained by [@craciu25yt](https://github.com/craciu25yt).
