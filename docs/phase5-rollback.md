# Phase 5 Rollback Procedure and Verification

Current deployed state: `perfectlingua.service` (user unit) is enabled and
active on `127.0.0.1:8082`, using the minimal `es-ES`, `ca-ES`, `en-AU` data
and binary SHA-256
`40db21ae80bcfd717441ecbf29ab7f5522d81f633cf97741b405a04576e25303`.
Production Java (PID 829, port 8081, remote host) was not touched and remains
the rollback target. Tailscale is not installed on bench-host, so no Serve route
currently exists.

## 1. Verified rollback behavior on bench-host

Executed and recorded in `results/phase5/rollback_verification.txt`:

1. `systemctl --user disable --now perfectlingua.service`:
   - service became `inactive`, unit state `disabled`;
   - `default.target.wants/perfectlingua.service` symlink removed;
   - port 8082 closed (no `lt-cli` listener).
2. Re-enabled for current state with `systemctl --user enable --now perfectlingua.service`:
   - active/enabled, symlink restored, listener back on `127.0.0.1:8082`,
     `/v2/info` HTTP 200.
3. Graceful stop/start tested separately: stop -> inactive and port closed;
   start -> active and HTTP 200.
4. Unexpected-failure restart tested: SIGKILL main PID -> systemd restarted in
   5 s, new PID, `NRestarts=1`, HTTP 200; later manual restart reset counter.
5. Public/interface check: `ss -ltnp` shows only `127.0.0.1:8082`; connection
   to `10.0.0.223:8082` refuses; no 443 listener.

## 2. Rollback steps (if staged canary is cancelled)

### A. Stop and disable only PerfectLingua

```sh
systemctl --user disable --now perfectlingua.service
# Verify:
systemctl --user is-active perfectlingua.service || true   # inactive
systemctl --user is-enabled perfectlingua.service || true  # disabled
ss -ltnp 2>/dev/null | grep 8082 || echo 'port 8082 closed'
```

To remove only the unit files (optional; preserves binary/data/archive):

```sh
rm -f ~/.config/systemd/user/perfectlingua.service \
      ~/.config/systemd/user/perfectlingua.env
systemctl --user daemon-reload
```

Do not delete `/path/to/bin/lt-cli`,
`PerfectLingua/data/` or `archive/unused-language-data/` unless intentionally
decommissioning; the archive is needed for restoration and the Java baseline
remains untouched.

### B. Remove only the PerfectLingua Tailscale Serve route (after Tailscale setup)

No Serve configuration exists today (Tailscale not installed), so this section
is for the future approved deployment. **Inspect before changing; do not run
`tailscale serve reset` if other unrelated Serve routes exist.**

```sh
# 1. Inspect all routes (read-only):
tailscale serve status
tailscale serve status --json 2>/dev/null || true
# 2. Remove ONLY the mapping that targets http://127.0.0.1:8082, using the
#    removal syntax from the installed version's help:
tailscale serve --help
#    Example (verify subcommand/syntax for installed version before use):
#      tailscale serve clear 443
#    Only if the status shows this is the sole route on this host and no
#    unrelated config exists, the documented reset may be used:
#      tailscale serve reset
# 3. Re-run 'tailscale serve status' and confirm unrelated routes (if any)
#    remain and 8082 is no longer published.
```

Do not disable the whole Tailscale connection if unrelated services depend on
it; remove only the specific Serve route for 127.0.0.1:8082. Keep Funnel
disabled. The loopback Rust listener is unaffected by Serve route changes; the
service must also be stopped as in step A to close 8082.

### C. Restore browser custom server URL

In each browser extension (desktop and laptop), open extension settings and set
the custom server URL back to the previous production endpoint (the existing
Java service URL or the previously used endpoint); keep the official extension
and do not change unrelated browser settings. If the custom URL was only added
for the canary, disable custom server mode / restore prior extension settings.
This is a user/device action; Phase 5 did not modify any browser settings.

### D. Confirm production Java is healthy

On the production Java host (not bench-host; do not stop/restart/reconfigure Java):

```sh
curl -fsS http://127.0.0.1:8081/v2/info
curl -fsS http://127.0.0.1:8081/v2/languages
# Optional read-only process check:
ps -p 829 -o pid,etime,cmd
```

Production Java data/configuration must remain untouched.

### E. Confirm no public Rust listener remains

```sh
ss -ltnp 2>/dev/null | grep -E ':(8082|443)\b' || echo 'no Rust/443 listener'
curl -sS -m 3 http://<VPS_PRIVATE_IP>:8082/v2/info || true  # should refuse
# From an authorized tailnet device:
curl -sS -m 5 https://<vps-hostname>.<tailnet>.ts.net/v2/info || true # should fail after Serve removal
```

### F. Data/archive restoration (only if changing deployment scope)

Running `python3 archive/unused-language-data/restore.py` restores the 916
archived files and manifest entries; remove/adjust `LT_LANGUAGES` and use a
non-minimal build only if intentionally widening language support. Full source
remains in Git history (Phase 4 commit `f20fb95` and earlier).

## 3. Rollback readiness summary

| Capability | Status |
|---|---|
| Stop/disable only PerfectLingua | Verified on bench-host (`disable --now` -> inactive/disabled/port closed) |
| Re-enable persistent service | Verified (`enable --now` -> active/enabled/health 200) |
| Automatic restart after failure | Verified (SIGKILL -> restart 5 s, NRestarts=1) |
| Graceful stop/start | Verified (port closes/reopens; active) |
| Remove only Serve route without resetting unrelated config | Tailscale absent; procedure/commands documented; not executed |
| Restore browser custom URL | User checklist; no browser modified in Phase 5 |
| Confirm Java remains healthy | Java host remote/untouched; read-only commands documented |
| Confirm no public Rust listener | Verified loopback-only; no 443 listener; interface 10.0.0.223:8082 refused |

## 4. Phase 7 addendum — gateway/candidate rollback (2027-01-01)

The Phase 5 service on `127.0.0.1:8082` remains the immediate rollback and was
not modified. New Phase 7 components can be stopped independently:

```sh
systemctl --user disable --now perfectlingua-gateway.service
systemctl --user disable --now perfectlingua-phase6.service
ss -ltnp | grep -E ':(8082|8083|8090)\b'
```

Do not reset unrelated Cloudflare Tunnel routes; remove only the
`example.com` route to `http://127.0.0.1:8090`. Restore browser
extension custom server URL settings to the previous/rollback endpoint.
Preserve `deploy/`, `gateway/`, `bin/lt-cli*`, `bin/lt-gateway`, active data,
and the archive. Full details: `docs/phase7-deployment.md`.
