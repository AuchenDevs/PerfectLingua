# Phase 5 Networking Report — Private Tailscale HTTPS

Date: 2026-12-31 (UTC)  
Host: `bench-host` (`instance-20261124-2014`, private VCN address `10.0.0.223`).
No Tailscale, firewall, DNS, routing, or public networking change was made.

## 1. Actual Tailscale inspection on the VPS

Recorded evidence: `results/phase5/tailscale_inspection.txt`.

Findings:

- `command -v tailscale` -> no Tailscale binary on PATH; no
  `/usr/bin/tailscale`, `/usr/sbin/tailscale`, or
  `/usr/local/bin/tailscale`.
- `dpkg -l | grep tailscale` -> no package installed.
- No `tailscaled.service` or other Tailscale systemd unit.
- No `/var/lib/tailscale`, `/etc/tailscale`, or
  `/etc/default/tailscaled` state/config directories.
- No Tailscale/Tailscaled process running.
- No listener on TCP/UDP 443 or 41641.
- `/etc/resolv.conf`: `nameserver 127.0.0.53`, search domain
  `vcn11241746.oraclevcn.com` (Oracle VCN, not a Tailscale MagicDNS
  tailnet suffix).

Therefore **Tailscale is not installed/authenticated on bench-host**; MagicDNS,
HTTPS certificates, Serve configuration, and tailnet policies cannot be
inspected or configured from this host. No `tailscale serve --help` exists to
inspect; the CLI version is unknown. There is currently no Serve route, so no
unrelated Serve configuration is at risk on this host.

**Exact blocker:** Tailscale package/daemon and tailnet authentication are
missing; MagicDNS/HTTPS and ACL state are unobservable. Consequently the
private HTTPS endpoint cannot be created or tested from the user's desktop or
laptop yet, and outside-the-tailnet non-access cannot be tested through
Tailscale. The good news: the Rust service is already correctly loopback-only.

## 2. Confirmed listener state before Tailscale

- Service: `systemctl --user` `perfectlingua.service`, active/enabled,
  `ExecStart ... serve --addr 127.0.0.1:8082 --allow-origin '*'`.
- `ss -ltnp` shows **only** `127.0.0.1:8082` for `lt-cli`; no 443, no 8081.
  (Java production PID 829/8081 is remote and untouched.)
- Connecting to `10.0.0.223:8082` from the host fails (connection refused);
  the service is not bound to the VPC interface. No public interface is
  listening on 8082/443.
- Target architecture preserved:

```text
Desktop browser ─┐
                  ├─ private Tailscale tailnet (WireGuard)
Laptop browser ───┘          |
                             v
                     bench-host / Oracle VPS
                             |
                  Tailscale Serve HTTPS
                             |
                     127.0.0.1:8082
                             |
                        PerfectLingua
```

## 3. Exact commands needed (after approval; not executed)

These commands are the blocker-resolution steps. Install Tailscale using the
current official Debian/Ubuntu package for aarch64; verify the current
instructions/version rather than assuming an old CLI syntax.

1. **Install and start Tailscale daemon** (requires admin approval; network
   package installation):
   ```sh
   # Verify current official instructions at tailscale.com/download/linux;
   # for Ubuntu the official package/repository is installed via e.g.:
   #   curl -fsSL https://tailscale.com/install.sh | sh
   sudo systemctl enable --now tailscaled
   tailscale version
   sudo tailscale up --hostname=bench-host --accept-dns
   ```
   Complete the login URL printed by `tailscale up` in the Tailscale admin
   console. Verify:
   ```sh
   tailscale status
   sudo tailscale status --json | python3 -c "import sys,json; d=json.load(sys.stdin); print(d['Self']['DNSName'])"
   ```
   The output DNS name is the actual MagicDNS hostname; do not assume a
   hostname/tailnet name before this succeeds.

2. **Enable MagicDNS and HTTPS certificates** in the Tailscale admin console
   (DNS -> MagicDNS / HTTPS Certificates). Confirm tailnet name and that the
   VPS is authorized. Inspect existing ACLs **before** any modification:
   ```sh
   # Read-only inspection of local state/serve help (version-specific):
   tailscale serve --help
   tailscale serve status
   tailscale funnel status
   ```
   There is no existing Serve configuration on bench-host to preserve; if the host
   gains unrelated routes later, do not reset all Serve config.

3. **Enable Tailscale Serve only for the local Rust HTTP service** using the
   syntax shown by the installed `tailscale serve --help` (modern example;
   verify exact form before applying):
   ```sh
   # Modern Tailscale example: publish loopback 8082 over tailnet HTTPS 443.
   sudo tailscale serve --bg http://127.0.0.1:8082
   # Inspect the mapping and verify it targets only 127.0.0.1:8082:
   tailscale serve status
   ```
   Do not use `tailscale funnel`; keep Funnel disabled:
   ```sh
   tailscale funnel status || true   # must show no Funnel route
   ```
   Do not change the Rust listener from `127.0.0.1:8082`, and do not bind 443
   on a public interface.

4. **Restrict access to authorized devices/account** by reviewing the existing
   tailnet policy before proposing a minimal change. No policy file is
   accessible from bench-host without Tailscale. Proposed narrow grant (review and
   adapt tags/names to the actual tailnet; do not overwrite unrelated rules):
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
   Ensure no `autogroup:internet` grant; unauthorized devices/users must not
   have access. Do not modify unrelated ACL rules.

5. **Verify from an authorized tailnet client** (desktop/laptop with Tailscale
   connected and authorized):
   ```sh
   HOST="<vps-hostname>.<tailnet>.ts.net"
   curl -fsS -D- "https://$HOST/v2/info"
   curl -fsS "https://$HOST/v2/languages"
   # Check TLS certificate chain/trust and HTTP 200 from the extension too.
   ```
   Confirm `/v2/languages` has exactly `ca-ES`, `en-AU`, `es-ES`. The
   extension custom endpoint is `https://$HOST/v2`.

6. **Verify non-exposure from outside the tailnet** (a device without Tailscale
   or on cellular/public network): the Tailscale 443 endpoint must not resolve/
   connect, and the VPS public IP's 8082/443 must refuse/be blocked. On the VPS
   confirm `ss -ltnp` shows the Rust listener only `127.0.0.1:8082` and no
   public 443 listener. This check is **outstanding** because Tailscale is not
   installed here.

## 4. Expected endpoint and extension configuration

Once steps 1–5 complete, the official extension custom server URL is:

`https://<vps-hostname>.<tailnet>.ts.net/v2`

Use the actual DNSName from `tailscale status --json` (do not invent it). Local
loopback `http://127.0.0.1:8082/v2` remains for VPS-local checks only.
The extension should be configured with en-AU and ca-ES variants as described
in `docs/phase5-browser-validation.md`. Mixed-content/CORS/TLS checks on the
real device require the HTTPS endpoint and remain outstanding until Tailscale
is installed/authenticated.

## 5. Status

- **Tailscale / MagicDNS / Serve / private HTTPS: BLOCKED (not installed).**
- Rust service loopback deployment: complete and verified.
- No production Java, firewall, tailnet ACL, DNS or routing changes made.
