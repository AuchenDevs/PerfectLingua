# Cloudflare Tunnel Integration — PerfectLingua Gateway

**Status:** **live and verified** through the owner-operated locally managed
Cloudflare Tunnel on 2027-01-01 at 03:00 UTC. Public DNS resolves through
Cloudflare (`172.67.221.9`, `104.21.24.238`), the HTTPS root returns `200` with
the gateway login page, and `/api/not-a-token/v2/info` returns `401` JSON.
Evidence: `results/phase7/public_https_verification.json`.

Tunnel `languagetools` (`6a07977a-e64f-4bca-8055-ee03c497d42f`) is
locally managed, so ingress routes live in `/etc/cloudflared/config.yml` and
the systemd unit runs `cloudflared --no-autoupdate tunnel --config
/etc/cloudflared/config.yml run`. The dashboard cannot edit routes for this
tunnel. No Tailscale or firewall changes were made.

## Exact origin target

Configured local config (`/etc/cloudflared/config.yml`, validated with
`cloudflared tunnel --config ... ingress validate`):

- Public hostname: `example.com`
- Service / local origin: `http://127.0.0.1:8090`
- Protocol: HTTP on loopback (TLS terminates at Cloudflare edge).

The origin is the Go authentication gateway, **never** the Rust engine.

```yaml
tunnel: 6a07977a-e64f-4bca-8055-ee03c497d42f
credentials-file: $HOME/.cloudflared/6a07977a-e64f-4bca-8055-ee03c497d42f.json

ingress:
  - hostname: example.com
    service: http://127.0.0.1:8090
  - service: http_status:404
```

Root-owned credentials/token files remain outside this repository: tunnel token
at `/etc/cloudflared/token` (`0600`) and tunnel credentials JSON at
`$HOME/.cloudflared/6a07977a-e64f-4bca-8055-ee03c497d42f.json` (`0400`).
Do not commit their contents. Do not add a second route pointing to
`127.0.0.1:8083`, `127.0.0.1:8082`, or the production Java port `8081`.

## Ports that must remain private

| Service | Bind | Exposure |
|---|---|---|
| Go gateway | `127.0.0.1:8090` | Cloudflare Tunnel origin only |
| Phase 6 PerfectLingua candidate | `127.0.0.1:8083` | loopback only; gateway only |
| Phase 5 rollback | `127.0.0.1:8082` | loopback only; untouched |
| Production Java | remote host `8081` | untouched final rollback |

Ports 8081, 8082, 8083 and 8090 must not be published on the public
interface or via Cloudflare DNS/tunnel. The gateway rejects a non-loopback
listen address and a non-loopback upstream at startup.

## Authentication boundary

- Gateway login/session and per-device API tokens protect the application.
- Do not assume Cloudflare Tunnel performs application authentication.
- Do not require Cloudflare Access for `/api/*` unless compatibility with the
  stock extension is proven later. The initial design uses the gateway's own
  URL bearer token (`/api/<token>/v2/...`).
- Cloudflare WAF/rate limiting is optional defence in depth, not a substitute
  for gateway authentication.
- Tunnel logs/proxies should not be configured to log query strings or request
  bodies if avoidable; the gateway itself logs no tokens, query strings,
  passwords or text.
- The gateway trusts `CF-Connecting-IP` only when the connection arrives from
  a loopback peer (the local tunnel process). It never trusts
  `X-Forwarded-For` or arbitrary client headers.

## Verification checklist (after owner configures tunnel)

Run from an external network/client (not only from bench-host):

1. **Hostname reaches gateway**
   ```sh
   curl -i https://example.com/
   ```
   Expect HTTP 200 login page with `/static/style.css`, no directory listing,
   and no Rust engine headers. On bench-host confirm the tunnel connects from
   loopback to `127.0.0.1:8090`.

2. **Unauthenticated API rejected**
   ```sh
   curl -i https://example.com/api/not-a-token/v2/info
   ```
   Expect HTTP 401, JSON `{"error":"unauthorized"}`, and
   `Cache-Control: no-store`.

3. **Invalid / expired / revoked tokens rejected**
   - Invalid/short token: expect 401.
   - Expired token: create one with short expiry in a controlled test state or
     use the unit/live expiry test evidence; expect 401.
   - Revoked token: revoke it in the dashboard, immediately repeat a request
     using its old URL; expect 401 with no upstream request.

4. **Valid token works**
   - Log in, create a device token, copy the exact URL displayed once:
     `https://example.com/api/<token>/v2`.
   - Test `GET .../v2/info`, `GET .../v2/languages`, and
     `POST .../v2/check` with form fields `language=es-ES` and `text=...`.
   - Expect gateway-proxied PerfectLingua JSON, `Cache-Control: no-store`,
     and no direct Rust service exposure.

5. **Extension flow**
   - Install the official LanguageTool extension, set custom server URL to
     the exact tokenized base URL `https://example.com/api/<token>/v2`.
   - The extension requests `.../v2/check?c=1&instanceId=...&v=11.5.0` with
     POST form data and `language=auto`; confirm Spanish, Catalan and en-AU
     checks, suggestions, ignored rules, personal dictionary and multi-tab
     behavior.
   - Confirm a revoked/expired token stops working and the extension shows an
     error state.

6. **Rust service is never directly exposed**
   ```sh
   # On bench-host
   ss -ltnp | grep -E ':(8081|8082|8083|8090)\b'
   ```
   Only loopback listeners should exist (8082, 8083, 8090). From outside bench-host,
   connecting to the VPS public IP on 8082/8083/8090 must fail; only Cloudflare
   hostname over HTTPS is reachable.

7. **Cloudflare routing/security**
   - Ensure the tunnel has only the `example.com` → `127.0.0.1:8090`
     route for this application.
   - Keep Funnel/public direct ports disabled; do not add Access in front of
     `/api` without extension testing.
   - Check `CF-Connecting-IP` appears in gateway logs (only when loopback
     peer) and never raw Authorization/token/query/body values.

## Local pre-tunnel evidence

The gateway was verified locally on an isolated loopback test instance
(`127.0.0.1:8091`) with stock extension v11.5.0, and the production-configured
service is active on `127.0.0.1:8090` with public-origin
`https://example.com`. Production `Set-Cookie` responses include
`Secure; HttpOnly; SameSite=Lax`; production-origin token URLs have the
expected `https://example.com/api/<43-char-token>/v2` shape.
Public verification is recorded in `results/phase7/public_https_verification.json`:
Cloudflare DoH returns A/AAAA records; HTTPS root `200` through Cloudflare edge
with `Server: cloudflare`, `Cache-Control: no-store`, and the gateway's
`Secure; HttpOnly; SameSite=Lax` login cookie; invalid API token returns `401`.
At verification time this host's Oracle VCN resolver (`169.254.169.254`) still
returned a stale NXDOMAIN; public resolvers and Cloudflare DoH resolved
correctly. Use DoH/public DNS or wait for negative-cache expiry when testing
from bench-host itself. Real desktop/laptop extension validation remains pending.
