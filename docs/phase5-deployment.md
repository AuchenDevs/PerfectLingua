# Phase 5 Deployment Report

Date: 2026-12-31 (UTC)  
Host: `bench-host` (Oracle Ampere, aarch64, 4 OCPU Neoverse-N1, 24 GB RAM)  
Deployed languages: `es-ES`, `ca-ES`, `en-AU` only.

## 1. Pre-deployment verification

| Check | Result |
|---|---|
| Binary `bin/lt-cli` SHA-256 | `40db21ae80bcfd717441ecbf29ab7f5522d81f633cf97741b405a04576e25303` (matches expected) |
| Binary size / type | 17,977,096 bytes, static AArch64 EXEC |
| Active data directory | 162 files, 55 MB on disk; 157 manifest entries |
| Active data tree digest | `55dcc65fe6d93e5ec71a60904fcfc601e8433a460fd5cc46c79c6ea41e505e96` |
| Active data manifest SHA-256 | `12bbd1478c8bb86d523744ead9b0179883610cfb9743f9fe785d475414e9e9a1` |
| Phase 4 `es/rules/local.xml` SHA-256 | `a0e3cc8784f33933ab1966b0f333709d6265117e7f6851962bb5704afbb2c817` (verified deployed, not just in repo) |
| Phase 4 rule IDs / span changes present in active data | `AGREEMENT_DEMONSTRATIVE_VERB` phrase spans, `AGREEMENT_SUBJECT_VERB_LEXICAL`, `SUBJUNTIVO_INDICATIVO`, `A_TU_PREPOSICION` all verified true |
| Archive integrity | 916 / 916 files SHA-256 verified, 345,779,135 bytes; `restore.py`, `README.md`, `provenance.json` present; restore syntax OK |
| `cargo test -p lt-data` (manifest verification) | 6 passed, 0 failed |
| `cargo test -p lt --test spanish` | 29 passed, 0 failed |
| Catalan golden regression (25,667 lines) | `lines: 25667; matches Java: 18913, Rust: 18913; only Java: 0; only Rust: 0; field diffs: 0; missing lines: 0` |
| Australian English regression (153 docs) | 0 Java/Rust diffs; 82 matches each |
| Phase 4 rule live data check | `El niño juegan...` -> `juega`; `Esa son las razones.` -> `Esas son`; `Ojalá llueve...` -> `llueva`; etc. via deployed CLI/service |

Deployment manifest created: `deploy/deployment-manifest.json` (hashes of binary,
service, env, README, every active data file, tree digest, data manifest,
archive manifest/restore/provenance, Phase 4 rule presence). Evidence files:
`results/phase5/binary.sha256`, `archive_verify.txt`, `lt_data_test.txt`,
`spanish_tests.txt`, `catalan_golden.txt`, `en_au_audit.txt`,
`phase4_rule_samples.tsv`, `deployment_manifest_summary.txt`.

Deployment config hashes from manifest:

- `deploy/perfectlingua.service`: `35a501aea596a8e3d41a516f860c5807f4090fff7dee01d66ea5aa0cdbe2c7db`
- `deploy/perfectlingua.env`: `2d451df958af17f2c5b1883b21fe581304fdf7ff391d06992cc849b3a54155fb`
- `deploy/README.md`: `9037a3a510b9b32b508a6cecc4248db18752cb237ca0ee55a461492c099b85d8`

## 2. Installed service (actual state)

Prepared systemd user unit installed under `~/.config/systemd/user/`:

```text
perfectlingua.service -> enabled; active (running)
UnitFileState=enabled
ActiveState=active; SubState=running
Restart=on-failure; RestartUSec=5s; TimeoutStopUSec=20s
User=ubuntu; WorkingDirectory=/path/to
ExecStart=/path/to/bin/lt-cli serve --addr 127.0.0.1:8082 --allow-origin '*'
EnvironmentFile=/path/to/deploy/perfectlingua.env
  LT_DATA_DIR=/path/to/PerfectLingua/data
  TOKIO_WORKER_THREADS=2
  LT_MAX_ENGINES=3
  LT_LANGUAGES=es-ES,ca-ES,en-AU
  RUST_BACKTRACE=0
Linger=yes for ubuntu (user manager starts after reboot)
default.target.wants symlink present (automatic startup enabled)
```

Final status snapshot: `results/phase5/final_systemd_status.txt` (last verified
PID 634191, active/enabled, 406 MB warm after browser checks; cold idle ~9.5 MB).
Systemd journal logs use `SyslogIdentifier=perfectlingua` and contain startup/shutdown
lifecycle lines only (`perfectlingua[PID]: listening on http://127.0.0.1:8082`).
Source inspection confirms the HTTP server has no request-body logging; a canary
privacy sentinel text was sent and was **not present** in the journal
(`privacy_sentinel.sentinel_found_in_journal = false`). No request bodies are
stored by the service.

### Runtime tests measured on the installed service

- `GET /v2/info` -> HTTP 200, PerfectLingua 0.2.8.
- `GET /v2/languages` -> exactly `ca-ES`, `en-AU`, `es-ES`.
- Checks: `es-ES` Spanish sample -> `MORFOLOGIK_RULE_ES`,
  `AGREEMENT_SUBJECT_VERB_LEXICAL`, `AGREEMENT_DEMONSTRATIVE_VERB`,
  `SUBJUNTIVO_INDICATIVO`; `ca-ES` -> `CONCORD_SUBJECTE_VERB`;
  `en-AU` -> grammar + `MORFOLOGIK_RULE_EN_AU`; Picky mode on
  `I just drank 3 pints.` -> `METRIC_UNITS_EN_IMPERIAL`.
- Aliases `es`, `ca`, `en` resolve to `es-ES`, `ca-ES`, `en-AU`.
- Unsupported explicit codes `en-US`, `en-GB`, `ca-ES-valencia`,
  `ca-ES-balear`, `es-AR` -> HTTP 400 with supported-code message.
- Listener: `127.0.0.1:8082` only (pid `lt-cli`); connection to
  `10.0.0.223:8082` refused; no listener on 443 or 8081; Java port 8081 is not
  present on this host and was not touched.
- Automatic restart test: `kill -9` main PID -> systemd restarted service in
  **5 s** (new PID, `NRestarts=1`, HTTP 200 after recovery).
- Graceful stop/start test: `systemctl --user stop` -> inactive, port 8082
  closed; start -> active, health 200.
- Rollback disable/re-enable test: `systemctl --user disable --now` -> inactive/
  disabled, symlink removed, port closed; `enable --now` -> active/enabled,
  symlink restored, health 200. Details: `results/phase5/rollback_verification.txt`.

Evidence: `results/phase5/service_checks.json`.

## 3. Canary traffic and resource usage

45-second mixed-language canary against the installed systemd service (fresh
restart, loopback only, concurrency 4, 60% short / 35% paragraph / 5% long
documents, no document content logged; `results/phase5/canary_metrics.json`):

| Metric | Result |
|---|---:|
| Duration / concurrency | 45 s / 4 |
| Requests / errors | 3,212 / 0 (all HTTP 200) |
| Requests by language | es-ES 1,266; ca-ES 816; en-AU 1,130 |
| Throughput / latency p50 / p95 / p99 / max | 71.32 rps / 31.11 / 214.54 / 580.01 / 669.32 ms |
| Per-language p95 | es-ES 451.65 ms; ca-ES 250.64 ms; en-AU 123.40 ms |
| First check after fresh start | es-ES 0.591 s; ca-ES 1.239 s; en-AU 1.296 s (all 200) |
| RSS idle / warmed / peak / end | 9.5 / 905.1 / 939.8 / 939.8 MB |
| PSS idle / warmed / peak / end | 9.5 / 905.1 / 939.8 / 939.8 MB |
| CPU / request; cores used (% of 4 OCPU) | 30.15 ms; 2.15 cores (53.8%) |
| Service restarts during canary | 0 (MainPID unchanged) |
| Privacy sentinel in journal | false |

Engine cache behavior: all three language engines initialized on first use and
remained resident with `LT_MAX_ENGINES=3`; no cache eviction/reload loop and no
unexpected language loading. RSS after 45 s settled at ~940 MB (higher than
Phase 3's 876 MB short/paragraph-only peak because this canary includes 5% long
documents); still small on the 24 GB VPS. `TOKIO_WORKER_THREADS=2`,
`LT_MAX_ENGINES=3` retained unchanged.

## 4. Exact production Java comparison status

Still **pending/unavailable**: production host credentials/route and Tailscale
CLI are absent on bench-host; `tools/probe_production_java.sh` (read-only) was tested
locally against public LT 6.6 and copies 139 JARs + config + GET metadata
successfully. Run on the Java production host by an authorized operator:

```sh
sudo ./tools/probe_production_java.sh 829 8081 /tmp/prod-java-artifact
tar czf /tmp/prod-java-artifact.tgz -C /tmp prod-java-artifact
# copy bundle to bench-host via approved admin path, then run:
PROD_JAVA_URL=http://PRODUCTION_HOST:8081 RUST_URL=http://127.0.0.1:8082 ./tools/run_production_java_compare.sh
```

Do not claim exact production-JAR parity until the bundle and comparison exist.
Private Rust canary is not blocked by this; see `docs/production-comparison.md`.

## 5. Remaining risks / blockers

1. **Tailscale is not installed on bench-host** (no binary, package, daemon, state
   dirs, listener, or tailnet DNS); private HTTPS endpoint is therefore not
   available yet. Exact blocker/commands: `docs/phase5-networking.md`.
2. **Real desktop/laptop browser validation** with the private HTTPS endpoint is
   pending; local headed Chromium evidence exists and user manual GUI checklist
   is in `docs/phase5-browser-validation.md`.
3. **Exact production Java JAR** comparison pending (section 4).
4. **Systemd user unit** remains a user service under `ubuntu`; linger is
   enabled. If security policy requires a system user/service, migrate unit to
   `/etc/systemd/system` with a dedicated user and adjust file ownership; no
   dedicated system user was created in this phase.
5. No public interface is listening on 8082/443; this must be rechecked after
   Tailscale setup.

## 6. Final verdict

**CONDITIONAL GO** — the three-language Rust service is persistently deployed,
enabled on boot, healthy, loopback-only, restart-safe, and validated on
loopback with the official extension and Spanish/Catalan/en-AU regressions.
The private multi-device canary is conditional on installing/authenticating
Tailscale and enabling MagicDNS HTTPS + a restricted Serve route (currently
absent), then completing the real-device Chrome/Firefox checklist; exact
production Java comparison also remains pending and does not block a private
Rust canary.
