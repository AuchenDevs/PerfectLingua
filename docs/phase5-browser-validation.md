# Phase 5 Browser Validation Report

Extension: official vanilla LanguageTool extension v11.5.0 (not a custom
extension), tested against the installed systemd service
`perfectlingua.service` on `http://127.0.0.1:8082/v2` using headed Chromium
under Xvfb on bench-host. Actual desktop/laptop device validation through Tailscale
HTTPS remains pending because Tailscale is not installed yet.

## 1. Completed automated/headed browser validation

Evidence:

- `results/phase5/browser/headed_deployed_service_evidence.json` and
  `headed_*.png` (deployed systemd service)
- `results/phase5/browser/switch_restart_evidence.json`,
  `switch_en_AU.png`, `after_restart_ca.png`
- `results/phase5/browser/catalan_pronoms_febles_evidence.json`,
  `ca_pronoms_febles.png`
- Phase 4 evidence retained: `results/phase4/browser/headed_evidence.json`

| Checks | Result |
|---|---|
| Spanish grammar/spelling | HTTP 200, `es-ES`; `MORFOLOGIK_RULE_ES` (`mensage -> mensaje`), `DIACRITICS_01`; toolbar errors |
| Catalan grammar/agreement | HTTP 200, `ca-ES`; `CONCORD_SUBJECTE_VERB` on `El nen van anar a casa.` -> `va` |
| Catalan pronoms febles | HTTP 200, `ca-ES`; `Ten recordes? El nen van anar a casa.` -> `TEN_TE_N` (`Te'n`) and `CONCORD_SUBJECTE_VERB` (`va`); toolbar 2 errors |
| Australian English | HTTP 200, `en-AU`; `THIS_NNS`, `PLURAL_VERB_AFTER_THIS`, `MORFOLOGIK_RULE_EN_AU` on `This are a colour test. I recieve teh parcel.`; `colour` clean; suggestions `These`, `is`, `receive`, `the` |
| Auto language detection | Real payloads `language=auto`, `preferredVariants=en-AU,de-DE,pt-BR,ca-ES`, `level=picky`, `preferredLanguages=en`; resolved es-ES/ca-ES/en-AU correctly |
| Suggestions and detail cards | Clicking error/toolbar opened Suggestions card with grammar/spelling messages and suggestion buttons |
| Ignored rules | `ignoredRules=[THIS_NNS]` filtered client-side (badge 2 -> 1); server response still contains both matches; extension sends only OXFORD_SPELLING in `disabledRules` |
| Local personal dictionary | `dictionary=['testt']` filtered client-side; server flags `MORFOLOGIK_RULE_EN_AU`; toolbar no errors |
| Picky mode | `I just drank 3 pints.` returns `METRIC_UNITS_EN_IMPERIAL` with `3 pints (1.7 l)` suggestions; default mode has no match |
| Multiple simultaneous tabs | Three tabs (Spanish, Catalan, en-AU) all checked independently against the same deployed service; toolbar badges 2, 1 and 4 |
| Switching languages in one tab | Spanish -> Catalan -> Australian English in the same editor; each auto-detected and returned the correct rules |
| Browser restart/reconnection | Same persistent profile relaunched: `apiServerUrl`, `allowRemoteCheck`, `acceptedTermsOfServiceVersion`, `enVariant=en-AU`, `caVariant=ca-ES` persisted; Catalan check after restart returned HTTP 200 and `CONCORD_SUBJECTE_VERB` |
| Static variant catalogue fallback | Extension configured with en-US preferred -> server returns 200 `en-AU`; ca-ES-valencia preferred -> server returns 200 `ca-ES`; no failed request |
| CORS/privacy gate | Custom server URL + `allowRemoteCheck=true` + terms version required; extension successfully sent requests with CORS headers |

Static catalogue limitation: the vanilla extension's options UI still shows
en-US, en-GB, other English variants and ca-ES-valencia even though the server
supports only three languages. Tests confirm auto-detection requests with those
preferred variants do not fail (server falls back to en-AU/ca-ES), but users
should explicitly select **English (Australian)** and **Catalan (ca-ES)**.
Explicit API requests with excluded codes still return HTTP 400.
Local dictionary is client-side only; server `/v2/words*` remains unsupported
(POST 501, GET 405).

## 2. Not yet validated (blocked/pending)

- **Private HTTPS endpoint**: Tailscale is not installed on bench-host
  (`docs/phase5-networking.md`), so TLS certificate trust, HTTPS custom server
  URL, mixed-content behavior, CORS over the Tailscale HTTPS origin and
  outside-tailnet non-access are untested. Only loopback HTTP has been tested.
- **Real desktop/laptop browsers**: only Playwright Chromium (headed under Xvfb)
  is installed on bench-host. No system Chrome or Firefox GUI is available; no
  browser settings were modified. The user will perform final manual GUI
  verification on desktop and laptop after the private endpoint exists.

## 3. Manual validation checklist (desktop and laptop)

Use after Tailscale endpoint is provisioned. Keep production Java untouched.
Record Pass/Fail and notes for each browser.

Endpoint: `https://<vps-hostname>.<tailnet>.ts.net/v2` (from actual
`tailscale status --json` DNSName).

| # | Check | Chrome | Firefox |
|---|---|---|---|
| 1 | Official LanguageTool extension v11.5.0 installed/loaded from official source | ☐ Pass ☐ Fail ☐ N/A | ☐ Pass ☐ Fail ☐ N/A |
| 2 | Custom server URL set to private Tailscale HTTPS `.../v2` | ☐ | ☐ |
| 3 | Privacy/remote-check acknowledgement completed | ☐ | ☐ |
| 4 | Options: English variant = English (Australian) | ☐ | ☐ |
| 5 | Options: Catalan variant = Catalan (`ca-ES`) | ☐ | ☐ |
| 6 | Spanish grammar/spelling: `Recibí un mensage ayer. El niño juegan en el parque. Esa son las razones. Ojalá llueve mañana.` -> suggestions `mensaje`, `juega`, `Esas son`, `llueva` | ☐ | ☐ |
| 7 | Catalan grammar/agreement/pronoms febles: `Ten recordes? El nen van anar a casa. La seva germana va arribar després.` -> `Te'n`, `va` | ☐ | ☐ |
| 8 | Australian spelling: `This are a colour test. I recieve teh parcel.` -> `These`, `is`, `receive`, `the`; `colour/neighbour/organised` clean | ☐ | ☐ |
| 9 | Auto-detection across es/ca/en without manual language switch | ☐ | ☐ |
| 10 | Picky mode: `I just drank 3 pints.` -> imperial unit suggestion | ☐ | ☐ |
| 11 | Suggestions and detail card open/apply correctly | ☐ | ☐ |
| 12 | Ignored rule: ignore `THIS_NNS`; badge/display updates | ☐ | ☐ |
| 13 | Local personal dictionary: add `testt`; warning disappears | ☐ | ☐ |
| 14 | Multiple simultaneous tabs (Spanish, Catalan, English) | ☐ | ☐ |
| 15 | Switch languages in one tab; no mixed-content/privacy/CORS errors | ☐ | ☐ |
| 16 | Browser restart; extension reconnects using saved settings | ☐ | ☐ |
| 17 | HTTPS certificate trusted; no mixed-content/permission error | ☐ | ☐ |
| 18 | Unsupported variant selection does not fail requests (falls back to en-AU/ca-ES) | ☐ | ☐ |
| 19 | From non-tailnet network, endpoint and VPS ports 8082/443 unreachable | ☐ | ☐ |

Note: the current loopback endpoint uses `http://127.0.0.1:8082/v2`; the
real device checklist requires the Tailscale HTTPS endpoint and should not be
marked passed until that endpoint is verified.
