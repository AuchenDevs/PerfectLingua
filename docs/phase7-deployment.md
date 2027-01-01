# Phase 7 Deployment and Rollback Readiness

Date: 2027-01-01 (UTC)  
Host: `bench-host` (Oracle Ampere ARM64, 4 OCPU, 24 GB RAM).  
Production Java (PID 829, port 8081, separate host) remains untouched and is
the ultimate rollback. No Tailscale or six-hour soak was performed.

## Final service state

| Service | Unit | State | Bind | Binary |
|---|---|---|---|---|
| Phase 5 rollback | `perfectlingua.service` (user, pre-existing) | active/enabled, untouched | `127.0.0.1:8082` | `/path/to/bin/lt-cli` |
| Phase 6 candidate | `perfectlingua-phase6.service` (user) | active/enabled | `127.0.0.1:8083` | `/path/to/bin/lt-cli-phase6` |
| Go gateway | `perfectlingua-gateway.service` (user) | active/enabled | `127.0.0.1:8090` | `/path/to/bin/lt-gateway` |

Linger is enabled for user `ubuntu` (inherited from Phase 5), so the two new
user units start at boot. `ss -ltnp` shows only loopback listeners:
`127.0.0.1:8082` (older lt-cli), `127.0.0.1:8083` (lt-cli-phase6),
`127.0.0.1:8090` (lt-gateway). No 443/Tailscale listener exists.

## Exact hashes and revisions

| Artifact | SHA-256 / revision |
|---|---|
| Phase 5 rollback binary | `40db21ae80bcfd717441ecbf29ab7f5522d81f633cf97741b405a04576e25303` (unchanged) |
| Phase 6 candidate binary | `300a64a6c364daccb419692dec7a10f1886ecbb4a196818e0544ebd1a31b2fe1` |
| Go gateway binary | `6abb11275d9c0a75c6803e4c2871995cc0c5b6d4cb995d956033a108800ef1a2` |
| Gateway source revision | git commit `b59a001c0bbf5f96fcd3cc3cdee176c4141bb713` in `/path/to/PerfectLingua-Gateway` |
| Go toolchain | `go1.26.8 linux/arm64`; dependency `golang.org/x/crypto v0.62.0` |
| Active data tree | 162 files, 56,237,216 bytes; tree digest `55dcc65fe6d93e5ec71a60904fcfc601e8433a460fd5cc46c79c6ea41e505e96` |
| Data manifest | `12bbd1478c8bb86d523744ead9b0179883610cfb9743f9fe785d475414e9e9a1` |
| Spanish Phase 4 local.xml | `a0e3cc8784f33933ab1966b0f333709d6265117e7f6851962bb5704afbb2c817` |

The Phase 6 candidate source is `lt-compat` at `fdb43f9` (includes Phase 6
code commits through `5d07976`, docs through `fdb43f9`). The new source in
`/path/to/PerfectLingua-Gateway` is a separate Git repository; the
compiled binary matches its committed source. A clean rebuild with
`CGO_ENABLED=0 go build -trimpath -buildvcs=false -ldflags "-s -w"` is
byte-identical to `bin/lt-gateway` (evidence:
`results/phase7/gateway_build_reproducibility.txt`).

## Gateway configuration

Production environment file (mode 0600, directory 0700, not committed):

`$HOME/.config/perfectlingua-gateway/gateway.env`

Key values:
- `GATEWAY_LISTEN_ADDR=127.0.0.1:8090`
- `GATEWAY_UPSTREAM=http://127.0.0.1:8083`
- `GATEWAY_PUBLIC_ORIGIN=https://example.com`
- `GATEWAY_STATE_FILE=$HOME/.local/state/perfectlingua-gateway/state.json`
- `GATEWAY_ADMINS=craciu25yt:<argon2id PHC hash>` (bootstrap admin; hash generated locally, no plaintext in env; subsequent users are persisted in state.json)
- `GATEWAY_COOKIE_SECURE=true`
- `GATEWAY_TOKEN_DEFAULT_DAYS=90`
- `GATEWAY_TOKEN_RATE_PER_MIN=300`, `GATEWAY_TOKEN_BURST=60`
- `GATEWAY_MAX_BODY_BYTES=2097152`, `GATEWAY_MAX_PLAYGROUND_TEXT_BYTES=20000`
- `GATEWAY_UPSTREAM_TIMEOUT=30s`, `GATEWAY_SESSION_TTL=8h`
- `GATEWAY_LOGIN_MAX_FAILS=5`, `GATEWAY_LOGIN_WINDOW=15m`
- `GATEWAY_CONCURRENCY=16`
- `GATEWAY_TRUST_CF_HEADERS=true` (only honored when peer is loopback)

The initial administrator password is stored separately at
`$HOME/.config/perfectlingua-gateway/initial-admin-password.txt` (0600,
owner-only); rotate it with the documented `-hash-password` command and update
`GATEWAY_ADMINS`, then restart the gateway. Do not place it in source/docs/logs.

State file: `$HOME/.local/state/perfectlingua-gateway/state.json` mode
0600, directory 0700, atomic temporary-file + fsync + rename writes; contains
only token IDs, labels, SHA-256 hashes, timestamps and revocation metadata,
never raw token secrets. Production state was reset after validation and is
empty initially.

## Systemd units and files

- `$HOME/.config/systemd/user/perfectlingua-phase6.service` and
  `perfectlingua-phase6.env` (source copies in `deploy/`)
- `$HOME/.config/systemd/user/perfectlingua-gateway.service` (source copy
  in `gateway/`)
- `$HOME/.config/perfectlingua-gateway/gateway.env`
- Existing `perfectlingua.service`/`perfectlingua.env` for Phase 5 were not
  modified.

## Validation status

- Candidate 8083: direct and gateway-routed `/v2/info`, `/v2/languages`,
  `/v2/check`, aliases, unsupported-code rejection (400), auto-detection;
  full corpus regression gates byte-identical / 0 diffs.
- Gateway 8090 production config: login page, secure cookie flags
  (`HttpOnly; Secure; SameSite=Lax`), session dashboard, token creation with
  public URL shape, API token proxy, playground, logout, invalid/revoked token
  rejection, body limit 413, rate limit 429, method/path rejection,
  redacted logs, 0600 state file.
- Local isolated gateway 8091 with local HTTP dev override: stock official
  extension v11.5.0 accepted `/api/<token>/v2` and sent
  `/api/<token>/v2/check?c=1&instanceId=...&v=11.5.0`; login/dashboard/
  playground/tokens/copy/revoke/ignored-rule/dictionary/multi-tab/language
  switch/browser restart/revoked token/expired token tests passed.
- Public hostname `example.com` verified live on 2027-01-01
  03:00 UTC via locally managed Cloudflare tunnel `languagetools`
  (`/etc/cloudflared/config.yml` → `http://127.0.0.1:8090`): public HTTPS root
  `200`, invalid token `401`; evidence
  `results/phase7/public_https_verification.json`. Arm2's Oracle VCN resolver
  had a stale NXDOMAIN while public DoH resolved correctly. Real
  desktop/laptop Chrome/Firefox manual validation remains pending.

## Rollback procedure

### Stop only the gateway

```sh
systemctl --user disable --now perfectlingua-gateway.service
# verify port 8090 closed:
ss -ltnp | grep ':8090\b' || echo 'gateway stopped'
```

Optionally remove the Cloudflare Tunnel public-hostname route pointing to
`http://127.0.0.1:8090` (do not delete unrelated tunnel routes). Keep the
gateway unit/binary/state for diagnosis unless intentionally decommissioning.

### Stop the Phase 6 candidate

```sh
systemctl --user disable --now perfectlingua-phase6.service
ss -ltnp | grep -E ':8083\b' || echo 'phase6 stopped'
```

The Phase 5 service on `127.0.0.1:8082` is never changed and remains the
immediate rollback reference. Restore any browser extension custom URL to its
previous endpoint; do not leave a gateway token URL in place.

### Restore gateway state / rotate credentials

- Revoke tokens in the dashboard before disabling; revoke is immediate in
  memory and persisted.
- To rotate administrator credentials: generate a new PHC hash via
  `printf '%s' "$NEW_PASSWORD" | bin/lt-gateway -hash-password`, update
  `GATEWAY_ADMINS` in the 0600 env file, restart only the gateway.
- To reset state: stop gateway, remove/replace
  `$HOME/.local/state/perfectlingua-gateway/state.json` (0600), start
  gateway. Do not delete the Phase 5 deployment data/manifest/archive.

### Ultimate rollback

Production Java remains untouched and was never contacted or reconfigured.
Restore Cloudflare DNS/tunnel routing to the production Java endpoint and
restore browser settings as documented in Phase 5; keep the Phase 5 service
files, Phase 6 candidate files, gateway source/tests, and the 916-file data
archive intact for audit and eventual cleanup.

## Files preserved

- `/path/to/bin/lt-cli` (Phase 5 binary, unchanged)
- `/path/to/bin/lt-cli-phase6` (candidate)
- `/path/to/bin/lt-gateway` (gateway)
- `/path/to/deploy/` (Phase 5 artifacts preserved; new
  phase6 service/env added)
- `/path/to/PerfectLingua-Gateway/` (source, tests, templates, README,
  env example, systemd unit)
- `/path/to/archive/unused-language-data/` (916 files,
  manifest/provenance/restore preserved)
- `results/phase7/` (validation, gateway, browser, expired-token, rate/body,
  production-smoke evidence)
