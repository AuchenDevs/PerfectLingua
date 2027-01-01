# Phase 7 Report — Final Validation, Gateway, Cloudflare Readiness & Historical Comparison

Date: 2027-01-01 (UTC)  
Host: bench-host (Oracle Ampere ARM64, 4 OCPU Neoverse N1, 24 GB RAM).  
No Tailscale was installed/configured. No six-hour soak was run in Phase 7;
Phase 6 final-candidate 15-minute soak evidence is reused.

## 1. Final verdict

**CONDITIONALLY READY.**

- Phase 6 candidate validated, deployed persistently on loopback `127.0.0.1:8083`,
  and verified against all target-language differential gates.
- Go authentication gateway implemented, tested, and deployed persistently on
  loopback `127.0.0.1:8090`; local end-to-end validation passed including the
  stock official LanguageTool extension v11.5.0 accepting the tokenized URL.
- Phase 5 service on `127.0.0.1:8082` remains active/enabled with the original
  binary and is the immediate rollback. Production Java remains untouched.
- Public endpoint verified live on 2027-01-01 03:00 UTC: `https://example.com/`
  returns `200` through Cloudflare (`example.com` → locally
  managed tunnel `languagetools` → `http://127.0.0.1:8090`), and invalid API
  token returns `401` (`results/phase7/public_https_verification.json`).
- Conditions remaining: real desktop/laptop Chrome/Firefox manual validation
  against the public HTTPS URL is pending; exact production Java JAR remains
  unavailable.

## 2. Current service state and ports

| Component | Unit | State | Bind | Notes |
|---|---|---|---|---|
| Phase 5 rollback | `perfectlingua.service` (user) | active/enabled (unchanged) | `127.0.0.1:8082` | Phase 5 binary 40db21ae...; never restarted/replaced in Phase 7 |
| Phase 6 candidate | `perfectlingua-phase6.service` (user) | active/enabled | `127.0.0.1:8083` | final candidate 300a64a6... |
| Go gateway | `perfectlingua-gateway.service` (user) | active/enabled | `127.0.0.1:8090` | gateway binary 6abb1127... (includes user management + dark UI); public-origin config |
| Production Java | remote PID 829 | untouched | 8081 (separate host) | ultimate rollback; never contacted/reconfigured |

No public interface listeners or Tailscale listeners exist. `ss -ltnp` shows
only loopback 8082, 8083 and 8090. Linger is enabled so new user units start
at boot. The gateway points only to fixed loopback upstream
`http://127.0.0.1:8083`; it rejects non-loopback listen/upstream addresses.

## 3. Phase 6 candidate validation (port 8083)

- Source: `lt-compat` at commit `fdb43f9` (Phase 6 code through `5d07976`,
  docs through `fdb43f9`); base Phase 5 commit `d1f4a70`.
- Binary: `/path/to/bin/lt-cli-phase6`, 18,411,136 bytes,
  SHA-256 `300a64a6c364daccb419692dec7a10f1886ecbb4a196818e0544ebd1a31b2fe1`.
- Format: ELF64 AArch64 PIE, dynamically linked against glibc/libgcc/libm
  (mimalloc embedded; release profile thin LTO, codegen-units=1; portable
  generic AArch64; no CPU-specific instructions).
- Data: active tree intact — 162 files, 56,237,216 bytes, tree digest
  `55dcc65fe6d93e5ec71a60904fcfc601e8433a460fd5cc46c79c6ea41e505e96`,
  manifest SHA-256 `12bbd1478c8bb86d523744ead9b0179883610cfb9743f9fe785d475414e9e9a1`,
  `es/rules/local.xml` SHA-256 `a0e3cc8784f33933ab1966b0f333709d6265117e7f6851962bb5704afbb2c817`.
- API probes (results/phase7/candidate_validation.json): `/v2/info` 200
  (PerfectLingua 0.2.8); `/v2/languages` exactly ca-ES, en-AU, es-ES;
  checks for es-ES/ca-ES/en-AU and bare aliases es/ca/en succeed;
  `language=auto` resolves to es-ES/ca-ES/en-AU; excluded codes en-US,
  en-GB, ca-ES-valencia, ca-ES-balear, es-AR return 400; OPTIONS check 204.
- Regression gates (results/phase7/regression_checks.txt):
  - Spanish 1,059-doc curated corpus: **byte-identical** to Phase 4 Rust TSV
    (409 matches; 369/390 mistakes; 0 clean/regional false positives; 178
    validated only-Rust differences; 0 only-Java/field diffs).
  - Spanish 7,056-line upstream corpus: **byte-identical** to Phase 4 Rust
    TSV (3,990 matches; 11 intentional validated demonstrative differences;
    0 only-Java/field diffs).
  - Catalan 25,667-line golden: 18,913 Java / 18,913 Rust; only-Java 0,
    only-Rust 0, field diffs 0, missing 0.
  - en-AU 153-document audit: **byte-identical** to Phase 4 Rust TSV
    (82 matches each; 0 diffs).
- Tests (results/phase7/unit_tests.txt and prior Phase 6 logs):
  - Spanish integration tests: **29 passed**.
  - `lt-tokenize`: **37 passed**; `lt-chunk`: **10 lib + roundtrip passed**;
    `lt-data`: 0 failed (manifest verification passed in Phase 5/6).
  - `lt-pattern`: **22 passed, 1 expected failure** —
    `french_raw_pos_patterns_are_parsed` needs archived `data/fr` absent in
    the intentional minimal data set.
  - `lt-disambig`: **8 passed, 3 expected failures** — Polish golden tests
    require archived `data/pl`; not code regressions.
  - Compact POS NFA unit test `compact_pos_nfa_matches_regex_subset`: passed.
- Final-candidate stability evidence (reused, not rerun): Phase 6 15-minute
  soak: 262,369 requests, 0 errors, 0 restarts, 290.35 req/s, 7.162 ms
  CPU/request, 2.079 cores average, p50/p95/p99 8/58/108 ms, HWM 656.2 MB.
  The earlier 2h21m pre-final-candidate run is not attributed to this binary.

## 4. Go authentication gateway

Location: `/path/to/PerfectLingua-Gateway` (separate Git repository,
revision `b59a001c0bbf5f96fcd3cc3cdee176c4141bb713`).  
Build: Go 1.26.8, `CGO_ENABLED=0 go build -trimpath -buildvcs=false
-ldflags "-s -w"`, dependency `golang.org/x/crypto v0.62.0` (Argon2id).
A clean rebuild is byte-identical to the deployed binary
(`results/phase7/gateway_build_reproducibility.txt`).  
Deployed binary: `/path/to/bin/lt-gateway`, 8,650,914
bytes, SHA-256 `6abb11275d9c0a75c6803e4c2871995cc0c5b6d4cb995d956033a108800ef1a2`.
Post-Phase-7 update: added persisted user administration (admin-only
create/edit/delete; Argon2id hashes in the 0600 state file; only
`GATEWAY_ADMINS` accounts are admins, so `craciu25yt` is the sole admin;
tokens are owner-scoped and deleted users have their tokens revoked), renamed
production admin to `craciu25yt`, switched the entire UI to the dark Rose Pine
palette from `~/.config/noctalia/palettes/xd.json`, and split the UI into an
authenticated Markdown editor at `/` (default after login; toolbar +
VS Code-style line shortcuts, live safe preview, auto-check, severity-colored
inline underlines with click popover suggestions), dashboard (own tokens, setup, stats/chart), debug
playground `/debug`, danger zone `/danger` (password + detailed-stats
privacy toggle), and admin `/admin` (all users with activity, all tokens with
owner, global stats/chart). Daily stats are aggregated per UTC day and never
store submitted text; basic mode keeps totals/daily counts only. Evidence:
`results/phase7/production_ui_smoke.json` and
`results/phase7/browser/full_ui_evidence.json`.
Earlier user-role evidence: `results/phase7/production_roles_tokens_smoke.json`
and `results/phase7/browser/users_dark_roles_ui.json`.

Implemented:
- Clean login page (no registration), credentials only from environment/config
  as Argon2id PHC hashes; no plaintext passwords in source/config/state/logs.
- Login rate limiting/lockout, POST-only credentials, HttpOnly + Secure +
  SameSite=Lax session cookies, server-side session expiry, logout, login CSRF
  cookie, dashboard CSRF validation, generic login errors.
- Device tokens: 256-bit random URL-safe secrets via crypto/rand, only SHA-256
  hashes persisted in atomic 0600 JSON state; configurable 1..3650-day expiry
  (default 90); labels; creation/expiry/last-used/status display; immediate
  revocation; replacement creates new token and revokes old; token URL shown
  once with copy button.
- Dashboard validation playground: textarea, es-ES/ca-ES/en-AU/auto selector,
  sample sentences, status + elapsed time, matches with message/rule ID/offset/
  length/suggestions, textContent-only rendering (no untrusted HTML), text not
  persisted/logged; session + CSRF auth, no device token needed.
- Connection instructions with exact copyable tokenized base URL and secret
  warning.
- API proxy: fixed loopback upstream, strict path/method allowlist
  (`/api/<token>/v2/check|languages|info`), strips token prefix, preserves
  query/form/JSON response shape, CORS `*` without credentials for extension
  compatibility, OPTIONS preflight (token checked), 2 MiB body limit, 30 s
  upstream timeout, 16-request concurrency cap, per-token 300 req/min burst 60
  token bucket, no caching (`Cache-Control: no-store`), no session-cookie
  fallback, no arbitrary upstream, redacted request logs (no token, query,
  body, password or text), no request-body logging.
- Trusts `CF-Connecting-IP` only when direct peer is loopback; ignores
  `X-Forwarded-For`; `X-Content-Type-Options`, CSP, frame deny, no-referrer on
  pages.

Configuration: production env `$HOME/.config/perfectlingua-gateway/gateway.env`
(mode 0600; `GATEWAY_PUBLIC_ORIGIN=https://example.com`,
`GATEWAY_COOKIE_SECURE=true`, listen 127.0.0.1:8090, upstream 127.0.0.1:8083);
initial admin password file mode 0600 at
`$HOME/.config/perfectlingua-gateway/initial-admin-password.txt`
(owner-only; rotate via `-hash-password`). Production state was reset after
validation and is clean.

### Gateway tests passed

- Go unit/integration tests (results/phase7/go_tests.txt): 8/8 passed —
  Argon2id hash/verify, store token lifecycle/expiry/revocation/replacement/
  permissions/no-plaintext persistence, token bucket, CF header trust/redaction,
  dashboard + CSRF + token API-proxy + playground + immediate revocation +
  expired token rejection + upstream header stripping, secure cookie flags,
  login CSRF and rate limit, log redaction.
- Live local gateway (8091, results/phase7/gateway_local_tests.json):
  login page/login/dashboard/playground ES+CA; token create/display once/URL
  shape/copy buttons; API info/languages/check; invalid token 401; OPTIONS;
  replace/revoke immediate 401; logout; CSRF rejection; no token/password/
  query/text in logs.
- Production-configured gateway (8090, results/phase7/gateway_production_smoke.json):
  login 303, secure session cookie flags, dashboard, token URL public-origin
  shape, API info/languages/check, revoke 401, playground, invalid token 401,
  logout; `journalctl` check found no raw token paths, password, query strings
  or test text.
- Rate/body tests (results/phase7/rate_body_tests.json): 60 allowed then 429
  with Retry-After, 405 method rejection, 404 unsupported path, 413 >2 MiB
  body, normal check still 200.
- Browser automated headed Chromium evidence
  (results/phase7/browser/phase7_browser_evidence.json + screenshots):
  login page, dashboard, playground ES/CA, token generation, copy-to-clipboard
  (both buttons copied exact URL), revoke UI, multi-tab ES/CA/en-AU,
  language switching, ignored rules, local personal dictionary, suggestions
  card, browser restart/reconnection, and revoked token 401/failed toolbar.
- Expired token live test: gateway state token expiry set in past, gateway
  restarted; API returned 401 (results/phase7/expired_token_test.json) and stock
  extension received 401 with failed toolbar (results/phase7/browser/
  expired_token_extension.json).
- Browser test caveat: local HTTP gateway test on 8091 used isolated dev
  overrides `GATEWAY_PUBLIC_ORIGIN=http://127.0.0.1:8091` and
  `GATEWAY_COOKIE_SECURE=false` because plain HTTP localhost automation cannot
  carry Secure cookies. Production service 8090 has `COOKIE_SECURE=true` and
  `https://example.com` origin; production secure-cookie behavior
  was verified through headers/Go tests and manual-cookie smoke.

### Stock extension URL compatibility gate

The stock official LanguageTool extension v11.5.0 was tested unchanged with
custom server URL base `http://127.0.0.1:8091/api/<token>/v2` (local test
instance). The extension appends `/check` and query parameters, requesting:

`POST /api/<token>/v2/check?c=1&instanceId=<uuid>&v=11.5.0`

with form fields `language=auto`, `text=...`, etc. Gateway path-token format
works with the real extension; it is not a basic-auth or query-param
implementation. Spanish/Catalan/en-AU checks, auto detection, suggestions,
ignoredRules, local dictionary, multi-tab, switching and restart all passed.
Real desktop/laptop Chrome/Firefox manual validation remains pending owner
HTTPS endpoint.

## 5. Cloudflare Tunnel status

**Live and verified** on 2027-01-01 03:00 UTC. Tunnel `languagetools`
(`6a07977a-e64f-4bca-8055-ee03c497d42f`) is locally managed; ingress is in
`/etc/cloudflared/config.yml` (`example.com` →
`http://127.0.0.1:8090`, fallback `http_status:404`), loaded by the systemd unit.
Public Cloudflare DoH resolution works (A `172.67.221.9` / `104.21.24.238`,
AAAA Cloudflare addresses), public HTTPS root returned `200` with the gateway
login page and `Secure; HttpOnly; SameSite=Lax` cookie, and invalid token API
returned `401` JSON. Evidence: `results/phase7/public_https_verification.json`.
At check time bench-host's Oracle VCN resolver still had a stale NXDOMAIN while public
DoH worked; this is a host resolver cache issue, not tunnel/Gateway failure.
Real desktop/laptop extension validation and valid-token public extension smoke
remain pending. Full route, port privacy and security checklist:
`docs/cloudflare-tunnel.md`.

## 6. Browser extension fork decision

Do not fork the official extension in this phase. Investigation confirms:
- Old public repository `languagetool-org/languagetool-browser-addon` is
  explicitly marked **OUTDATED** (other/legacy license; not current v11.5.0
  source).
- Current official extension is published by LanguageTooler GmbH; forum
  statements from the maintainer state the rewritten extension is proprietary
  closed-source (historical public code was LGPL 2.1-era, current is All Rights
  Reserved/closed; the old repo is not a source grant for the current version).
  The installed manifest homepage is languagetool.org and update_url is Chrome
  Web Store; local unpacked extension has no visible open-source license file.
- Forking the current extension would require authorized source/legal
  permission; do not assume the old repository license covers v11.5.0.
  References: https://github.com/languagetool-org/languagetool-browser-addon
  (archived/outdated legacy add-on, license listed as Other) and
  https://github.com/languagetool-org/languagetool/issues/4342 (project
  discussion of extension source availability); current manifest
  homepage_url is https://languagetool.org/ and update_url is the Chrome Web
  Store. Legal review is required before reusing any extension code.
- Future custom-extension path (not implemented): obtain/authorize source,
  store API token in extension storage, send `Authorization: Bearer <token>`
  instead of URL embedding, add login/token-refresh/revocation UX, and custom
  UI/language controls. The gateway already issues revocation/expiry-capable
  tokens that can support that future path.

## 7. Exact production Java comparison

Still **unavailable**. Check recorded in
`results/phase7/production_java_check.txt`: no SSH config/route to the
production host; only public LanguageTool 6.6 and pinned 9-SNAPSHOT source
`622328535865050c077ccb64cabb5fad77038bc4` are present locally. Neither is the
exact production JAR; no parity/performance claim against exact production
Java is made. Read-only probe script `tools/probe_production_java.sh` remains
ready for the owner/authorized host run.

## 8. Historical comparison

See `docs/performance-comparison.md` for the full four-way historical
comparison (vanilla Java, upstream PerfectLingua v0.2.8, pre-Phase-6 minimal
Rust, Phase 6 optimized), phase-by-phase timeline, linguistic quality tables,
and final interpretation.

## 9. Deliverables and pending items

Delivered:
- `docs/phase7-report.md`, `docs/performance-comparison.md`,
  `docs/cloudflare-tunnel.md`, `docs/phase7-deployment.md`.
- `gateway/` Go source, tests, templates, static assets, README, env example,
  systemd unit; built `bin/lt-gateway`.
- Isolated Phase 6 candidate service on 8083; gateway on 8090; Phase 5 on 8082
  untouched; production Java untouched.
- `results/phase7/` validation/regression/gateway/browser/expired/rate/body/
  production-smoke artifacts and hashes.

Pending owner/real-device:
- Public DNS/tunnel/root/unauthorized rejection are verified; still complete
  valid-token and full extension flow over the public HTTPS URL.
- Real desktop/laptop Chrome/Firefox manual GUI validation against HTTPS URL.
- Exact production Java JAR acquisition/comparison via authorized read-only path.
- Optional future: custom extension with Authorization header (requires
  authorized source/licensing); optional longer production soak under real
  traffic. No Tailscale, no six-hour Phase 7 soak, no production cutover.
