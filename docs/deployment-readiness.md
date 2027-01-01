# Deployment Readiness — Minimal Three-Language Service (Phase 4)

Scope: personal multi-device use of `es-ES`, `ca-ES`, `en-AU` behind private
Tailscale connectivity. No production cutover, firewall, Tailscale, browser or
production networking change was made in Phase 4; this document prepares the
approved deployment. Production Java (PID 829, port 8081) remains the rollback
target and was not touched.

## 1. Prepared artifacts

- `bin/lt-cli` — static AArch64 executable, SHA-256
  `40db21ae80bcfd717441ecbf29ab7f5522d81f633cf97741b405a04576e25303`
  (unchanged Phase 3 binary; Spanish rules are data-driven from
  `PerfectLingua/data/es/rules/local.xml`).
- `PerfectLingua/data/` — active minimal data (55 MB, 157 manifest files;
  unused language data archived at
  `/path/to/archive/unused-language-data/` with 916 files,
  hashes, provenance/licenses and `restore.py`).
- `deploy/perfectlingua.service` — user systemd unit:
  `ExecStart=/path/to/bin/lt-cli serve --addr 127.0.0.1:8082 --allow-origin '*'`
- `deploy/perfectlingua.env`:
  `LT_DATA_DIR=/path/to/PerfectLingua/data`,
  `TOKIO_WORKER_THREADS=2`, `LT_LANGUAGES=es-ES,ca-ES,en-AU`,
  `LT_MAX_ENGINES=3`, `RUST_BACKTRACE=0`.
- `deploy/README.md` — install/health/network/archive/rollback notes.
- `tools/probe_production_java.sh` and
  `tools/run_production_java_compare.sh` — read-only production-Java probe and
  later comparison wrappers.

## 2. Target architecture

```text
Desktop browser (official LanguageTool extension)
Laptop browser  (official LanguageTool extension)
        |
        |  private Tailscale tailnet (WireGuard; no public exposure)
        v
Oracle Ampere VPS (bench-host, 4 OCPU, 24 GB)
        |
        |  Tailscale Serve / private HTTPS reverse proxy
        |  (TLS certificate for <vps>.<tailnet>.ts.net; Funnel OFF)
        v
127.0.0.1:8082
        |
PerfectLingua minimal server (es-ES, ca-ES, en-AU)
```

Controls:

- Rust remains bound to loopback `127.0.0.1:8082` only.
- Tailscale provides WireGuard device authentication and private MagicDNS
  HTTPS; no public `0.0.0.0` listener and no `tailscale funnel`.
- Access is restricted to authorized devices/users in the tailnet ACLs
  (policy example below; review with the tailnet owner before applying).
- Existing production Java remains on its current host/port as rollback; the
  Rust service never binds port 8081.

## 3. VPS service deployment (prepare; execute only after approval)

```sh
cd /path/to
# Verify artifacts and hash:
sha256sum bin/lt-cli
# (Optional) verify active data manifest with the Rust test:
( cd PerfectLingua && cargo test -p lt-data )
# Install and start the user unit (linger is enabled on bench-host):
mkdir -p ~/.config/systemd/user
cp deploy/perfectlingua.service deploy/perfectlingua.env ~/.config/systemd/user/
systemctl --user daemon-reload
systemctl --user enable --now perfectlingua.service
```

Verification:

```sh
systemctl --user is-active perfectlingua.service
curl -fsS http://127.0.0.1:8082/v2/info
curl -fsS http://127.0.0.1:8082/v2/languages
# Must be exactly three entries: ca-ES, en-AU, es-ES
ss -ltnp | grep 8082          # must show 127.0.0.1:8082 only
journalctl --user -u perfectlingua.service -f
```

The unit was tested as a `systemctl --user` unit on bench-host in Phases 2–4 and
left stopped/inactive; do not enable it until the staged-cutover decision is
approved.

## 4. Private Tailscale HTTPS (requires approval; not executed)

Prerequisites: Tailscale is installed, logged into the intended personal
tailnet on the VPS, MagicDNS/HTTPS is enabled, and the VPS has the desired
tag (e.g. `tag:perfectlingua`). Do not enable Funnel.

After approval, start Tailscale Serve on the VPS (check
`tailscale serve --help` for the installed version's exact target syntax):

```sh
# Example for modern Tailscale: proxy tailnet HTTPS (443) to loopback 8082.
# It listens only on the Tailscale interface, not on the public Internet.
tailscale serve --bg http://127.0.0.1:8082
tailscale serve status
# Confirm Funnel is NOT enabled:
tailscale funnel status || true
```

If the installed version uses the port form, use `tailscale serve --bg 8082`
and verify with `tailscale serve status`; if a separate reverse proxy is
preferred, bind nginx/Caddy only to the Tailscale interface or loopback behind
Tailscale Serve, never `0.0.0.0`, and use a certificate trusted by the
extension (Tailscale-issued HTTPS certificate is simplest).

Restrict access in the tailnet policy (example; adjust names/tags to the
actual tailnet; no policy was modified):

```json
{
  "grants": [
    {
      "src": ["autogroup:member"],
      "dst": ["tag:perfectlingua"],
      "ip": ["443"]
    }
  ]
}
```

- Authorized devices are the user's own desktop/laptop/mobile devices in the
  tailnet; remove/deny unknown devices in the admin console.
- Do not grant `autogroup:internet` or enable Funnel.
- Verify from an authorized device: `curl -fsS https://<vps>.<tailnet>.ts.net/v2/info`.
- Verify from a non-tailnet/public network that `http://<vps-public-ip>:8082`
  and the Tailscale-only 443 endpoint are unreachable; confirm with the host
  firewall/default-deny policy and `ss -ltnp` showing no public Rust bind.
- No firewall, Tailscale, DNS or networking command was run in Phase 4.

## 5. Browser extension configuration (vanilla LanguageTool extension)

On each authorized device:

1. Install the official LanguageTool browser extension (not a custom build).
2. In extension settings set the custom server URL to
   `https://<vps>.<tailnet>.ts.net/v2` (loopback `http://127.0.0.1:8082/v2`
   only for local tests on the VPS).
3. Complete the extension privacy/terms acknowledgment
   (`acceptedTermsOfServiceVersion` storage) so remote checks are enabled.
4. In Advanced settings select English variant **English (Australian)** and
   Catalan variant **Catalan** (`ca-ES`); Spanish uses default `es-ES`.
5. Test a Spanish, Catalan and English paragraph; use the extension popup for
   suggestions, ignored rules, local personal dictionary and Picky mode.

**Static variant catalogue limitation:** the vanilla extension's UI still lists
unsupported variants (en-US, en-GB, other English variants, ca-ES-valencia,
etc.). Tests confirm the server does **not** fail requests when those appear
in `preferredVariants`: auto-detection requests with extension storage
`enVariant=en-US` or `caVariant=ca-ES-valencia` returned HTTP 200 with
`en-AU` / `ca-ES` respectively (server falls back to the supported variant).
Explicit API requests naming unsupported codes still return HTTP 400.
Configure en-AU/ca-ES in the extension to avoid ambiguity/confusing selection.

## 6. Browser validation status

- **Headed Chromium (normal window under Xvfb, official extension v11.5.0):**
  verified Spanish, Catalan and en-AU in three concurrent tabs; automatic
  detection; toolbar error badges; suggestions card; ignored rule
  (client-side filtering); local personal dictionary; Picky mode imperial unit
  rule; unsupported preferred-variant fallback. Evidence:
  `results/phase4/browser/headed_evidence.json` and screenshots
  `results/phase4/browser/headed_*.png`.
- **Headless Playwright Chromium:** full extension suite evidence from Phase 3
  (`results/phase3/browser/evidence.json`) and headed Phase 4 suite.
- **Firefox / system Chrome:** not available on this host (only Playwright
  Chromium under `$HOME/.cache/ms-playwright` and Xvfb). No manual GUI
  Chrome/Firefox pass was performed and no browser settings were changed.
  Reproduce the headed suite with:
  ```sh
  cd $HOME/lt-browser
  xvfb-run -a -s '-screen 0 1280x900x24' node phase4_browser_headed.mjs
  ```
  For Firefox, use a signed/enterprise-loaded official extension or temporary
  add-on in a normal Firefox profile after approval; check the same checklist.
- Local dictionary works client-side only; server `/v2/words*` is still
  unimplemented (POST 501, GET 405). `/v2/configinfo` remains reduced/requires
  language parameter.

## 7. Rollback

Nothing in production is changed until approval. Rollback steps for a staged
rollout:

```sh
# Stop/disable only the Rust unit:
systemctl --user disable --now perfectlingua.service 2>/dev/null || true
rm -f ~/.config/systemd/user/perfectlingua.service ~/.config/systemd/user/perfectlingua.env
systemctl --user daemon-reload
# If Tailscale Serve was enabled for this service (after approval):
#   tailscale serve reset        # review 'tailscale serve status' target carefully
# Restore any reverse-proxy upstream to production Java 127.0.0.1:8081 and reload.
# In each browser extension, restore the custom server URL to the production endpoint.
# Verify port 8082 closed and production Java remains healthy; do not delete Java.
```

To return to the full language set (only if scope changes): run
`python3 archive/unused-language-data/restore.py`, adjust/remove
`LT_LANGUAGES` (and use a full build without `minimal-languages`), then
restart the Rust unit. The full original source remains in Git history
(commit `98a8821` and later); no source modules were deleted.

## 8. Pre-cutover checklist

- [ ] Exact production Java JAR/config copied read-only and compared
  (`tools/probe_production_java.sh`, `tools/run_production_java_compare.sh`).
- [ ] `bin/lt-cli` hash matches
  `40db21ae80bcfd717441ecbf29ab7f5522d81f633cf97741b405a04576e25303`.
- [ ] Active data manifest test passes; archive hashes verified.
- [ ] Unit starts loopback-only on 127.0.0.1:8082; `/v2/languages` has exactly
  ca-ES, en-AU, es-ES; unsupported codes 400.
- [ ] Tailscale Serve private HTTPS verified from authorized devices; Funnel
  off; no public listener; ACL restricted.
- [ ] Extension configured with en-AU/ca-ES; privacy accepted; headed browser
  checks pass on desktop and laptop.
- [ ] Spanish, Catalan and en-AU smoke/Differential results accepted; rollback
  plan reviewed.
- [ ] Separate approval obtained before any production/Tailscale/browser
  cutover action.

## 9. Phase 7 addendum (2027-01-01)

Phase 7 adds the optimized Phase 6 candidate on `127.0.0.1:8083` and the Go
authentication gateway on `127.0.0.1:8090`; the Phase 5 service on
`127.0.0.1:8082` remains active as the immediate rollback. Public ingress is
now intended to be **Cloudflare Tunnel** (owner-operated) pointing only to
`http://127.0.0.1:8090`; do not install/configure Tailscale. The stock
extension uses per-device token URLs of the form
`https://example.com/api/<token>/v2`.

Current pre-cutover checklist for Phase 7:
- [ ] Phase 6 candidate hash `300a64a6...` active on 8083; gateway hash
  `6abb1127...` active on 8090 (user management + dark UI); Phase 5 8082 untouched.
- [ ] Target-language regression gates pass (Phase 7 evidence in
  `results/phase7/`).
- [ ] Production secure-cookie login/token/playground smoke passes.
- [x] Cloudflare Tunnel public hostname configured to `http://127.0.0.1:8090`
  in local `/etc/cloudflared/config.yml`; public HTTPS root 200 and invalid
  token 401 verified 2027-01-01 03:00 UTC
  (`results/phase7/public_https_verification.json`).
- [ ] Verify valid token/extension flow and non-exposed 8082/8083/8090 from an
  external network.
- [ ] Real desktop/laptop Chrome/Firefox manual validation.
- [ ] Exact production Java JAR comparison (still unavailable) and explicit
  cutover approval. See `docs/phase7-deployment.md` and
  `docs/cloudflare-tunnel.md`; Phase 5 Tailscale notes above are historical and
  superseded for this deployment.
