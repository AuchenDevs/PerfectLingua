# Migration plan and production-readiness assessment

## Current decision

Do not replace the production Java service yet. Use PerfectLingua v0.2.8 on a
separate port as a shadow/pilot for Catalan, while keeping the production
service on 8081 completely untouched.

This is a conservative but practical reading of the acceptance criteria:

- Catalan linguistic parity is strong (full corpus golden 0/0/0; live HTTP
  match-set F1 against the older production build is 0.987, with the
  difference attributable to upstream data drift and explicitly listed below).
- API parity for the browser extension's core POST /v2/check flow is close.
  This pass fixed query/GET parameter handling, HTTP message typography,
  response fields/context markers, and Catalan variant listing/labels.
- Full API parity is not yet complete: /v2/configinfo still lacks the rule
  catalogue; custom dictionary endpoints remain 501; some response metadata
  and built-in rule fields still differ; only 45 of Java's 60 language/variant
  entries are served.

## What is already safe

- PerfectLingua runs without Java or a fastText child process.
- Engine construction is lazy and LRU-bounded (8 engines by default); no
  request result cache exists, so enabling/disabling rules, picky mode and
  variants cannot leak across requests.
- Catalan variants are real engine variants (rule enable/disable tables and
  variant-specific tables), not aliases with merged dictionaries.
- The full Catalan golden corpus is checked in and runs offline without Docker.

## Phase plan (incremental)

1. **Architecture/compatibility audit** - completed in docs/architecture.md,
   docs/compatibility.md, docs/catalan-parity.md, docs/performance.md,
   docs/api-compatibility.md.
2. **Catalan data/rule inventory** - completed counts and drift inventory in
   docs/catalan-parity.md; machine-readable outputs under results/.
3. **Differential test framework** - tools/diff/diff_http.py sends identical
   HTTP requests to Java and Rust and records precision/recall/F1, rule/span
   agreement, suggestion/message/context agreement, per-rule and per-language
   breakdowns. The existing CLI oracle (CheckDump vs lt-cli --lines) remains
   the exact gold gate.
4. **Catalan engine parity** - existing engine passes full golden and Catalan
   integration tests. This pass fixed HTTP-side issues that did not show up in
   CheckDump: context ellipsis markers and offsets, contextForSureMatch
   antipattern terms, group-level short messages, RegexPatternRule estimate,
   TextLevelRule estimate for uppercase, sourceFile metadata, and Java's
   typography conversion.
5. **Spelling/dictionary parity** - existing dictionaries are Morfologik binary
   dictionaries and compiled spelling data, not word-frequency lists; Catalan
   speller tests and full golden parity pass. Remaining live-diff spelling
   suggestion differences are due to the production jar being older than the
   vendored 2026-09-27 dictionary.
6. **API compatibility** - partially completed: GET/query-string checks,
   message typography, shortMessage presence, sourceFile metadata, Catalan
   variant discovery/names. Remaining: configinfo rule catalogue, words
   endpoints decision, remaining metadata differences, complete variant
   catalogue.
7. **ARM64/resource optimization** - cross-build and 4-CPU proxy benchmark are
   documented in docs/performance.md. ARM64 hardware timing is not available
   on this host and must be measured on the Oracle Cloud Ampere VPS before
   capacity sign-off.
8. **Extended language support** - Catalan, English and Spanish gates exist;
   full language matrix status is summarised in docs/compatibility.md. Missing
   Java variants remain a multi-language project.
9. **Production readiness** - requires multi-hour soak, memory-growth check,
   graceful restart test and browser-extension traffic capture on the target
   VPS. Not yet completed.

## Recommended rollout

1. Pin PerfectLingua commit/v0.2.8 and its data manifest. Build the release
   binary (cargo build --release -p lt-cli) and deploy on a secondary port
   under systemd with LT_DATA_DIR pointing at the pinned data pack/directory.
2. Mirror real requests (same language, text, rules and parameters) to both
   servers. Score with tools/diff/diff_http.py using the live Java URL and the
   Rust URL. Keep production on Java for any non-ca language until its own
   differential run passes.
3. For the official browser extension, validate on a test profile: POST
   /v2/check form body, GET /v2/languages (now including the three Catalan
   entries), GET /v2/info and /v2/configinfo discovery calls. Confirm the
   extension's language picker shows Valencian and Balearic and that message
   display matches the HTTP-typography output tested against Java.
4. Open a decision for custom words: either implement a local persisted
   dictionary keyed by user/account and wire it through /v2/words*, or record
   that the official standalone server cannot add words without its database
   and retire the feature for this deployment.
5. Run a multi-hour soak with representative Catalan traffic on a 4-OCPU
   cgroup and the real ARM64 VPS. Watch RSS drift, p99 latency and CPU time
   per check. Only then cut over, initially behind a fallback that routes to
   Java on 5xx/unsupported language.

## Rollback

The Java service remains installed and listening on 8081. Rust runs on a
separate port; rollback is a client/proxy URL change. No production data or
configuration is modified by the benchmark tooling.
