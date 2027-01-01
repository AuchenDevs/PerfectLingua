# HTTP API compatibility

Reference: LanguageTool 6.9-SNAPSHOT HTTP API (ApiV2 / V2TextChecker /
RuleMatchesAsJsonSerializer), probed live on the production-build copy at
127.0.0.1:8011 and on PerfectLingua 127.0.0.1:8876. Raw probe output:
results/compat_probe.json. v2 is the compatibility surface; v3 is native
(UTF-8 offsets).

## 1. Endpoint matrix after this pass

| Probe | Java 6.9 | ltapiserv-rs 0.2.3 | PerfectLingua after fixes |
|---|---|---|---|
| GET /v2/languages | 200, 60 entries | 404 | 200, 45 entries |
| GET /v2/info | 200 | 404 | 200 |
| GET /v2/maxtextlength | 200, 2147483647 | 404 | 200, 100000 |
| GET /v2/configinfo (no language) | 400 | 404 | 400 |
| GET /v2/configinfo?language=ca | 200, software+parameter+rules (9,624 entries) | 404 | 200 but reduced shape, no rule catalogue |
| POST /v2/check form body | 200 | 200 | 200 |
| POST /v2/check with URL query string, no body | 200 | 415 | 200 (fixed) |
| GET /v2/check?... | 200 | 405 | 200 (fixed) |
| POST /v2/check JSON body | 400 | 415 | 400 (same rejection) |
| en-US / en-GB / de-DE check | 200 / 200 / 200 | 200 / 400 / 400 | 200 / 200 / 200 |
| enabledRules / disabledRules / enabledOnly | honored | ignored | honored |
| level=picky | honored | accepted | honored (default/picky only) |
| language=auto | 200 + fastText metadata | 200, dummy en-US | 200 + embedded detector |
| POST /v2/words/add (no credentials) | 400 \"needs a user id\" | 404 | 501 not implemented |
| POST /v3/check form | 400 (v2-only build) | 404 | 200 (extra native API) |
| CORS | none in this launch | * | * when configured |

## 2. Catalan variant discovery and labels (fixed)

/v2/languages now advertises all three Catalan entries exactly as Java does:

| Name | code | longCode |
|---|---|---|
| Catalan | ca | ca-ES |
| Catalan (Valencian) | ca | ca-ES-valencia |
| Catalan (Balearic) | ca | ca-ES-balear |

Bare language=ca now resolves to ca-ES; /check responses report the variant's
official name and long code. Variant-disabled rules no longer leak through
the default-options path (regression found by the differential suite:
Valencian "La meua casa és gran." used to fire EXIGEIX_POSSESSIUS_V). The
same variant entries are also included for en-GB, de-AT, de-CH, Simple German
and pt-BR; remaining Java language-list entries are spelling variants that
PerfectLingua does not ship data for (see docs/architecture.md).

## 3. Request parameter handling (fixed)

Java LanguageToolHttpHandler.getRequestQuery merges form-body parameters with
URL query parameters (query overrides body for POST; GET uses query only).
PerfectLingua v2 now does the same for POST and GET /v2/check. v3 check stays
body-only. The browser extension's usual POST form with data={...} continues
to work, and query-string clients (including URL-parameter clients such as
languagetool-rust) now work on v2.

## 4. Response serialization changes

- **Offsets:** v2 uses UTF-16 code units with the same sentence/context bounds
  as Java; v3 uses UTF-8 bytes.
- **Context:** v2 now appends the "..." prefix/postfix when the ±40 UTF-16
  context window is clipped and reports the offset relative to the clipped
  context. Previously the markers were computed but not included, shifting
  context clips (40 mismatches on the English benchmark corpus).
- **Message typography:** v2 now ports Java RuleMatchesAsJsonSerializer
  .cleanSuggestion / Language.toAdvancedTypography. This matters for 5,082
  Catalan matches with <suggestion> tags, e.g. Java's
  "¿Volíeu dir «casualitat» (atzar)?" rather than the raw tag form. Catalan
  special quote/apostrophe rules, ASCII \b semantics for NBSP after
  "concordança. ", ellipsis, and non-Catalan quote styles (en/es/fr/de/nl/
  pt/ru/be etc.) are covered by unit tests. Raw engine/CLI messages remain
  unchanged for CheckDump parity.
- **shortMessage:** v2 always emits shortMessage; an absent engine value
  becomes "" like Java. (Previously the field was omitted, changing the match
  key count from 11 to 10.)
- **issueType:** engine-internal "Other" for unspecified XML issue types is
  serialized as "uncategorized" in v2, matching Java LocQualityIssueType.
- **sourceFile:** pattern matches now carry the basename of the XML source
  file (for example grammar.xml) and include rule.sourceFile, matching Java.
- **sentence:** v2 sentence text mirrors Java's token-rebuilt sentence: an
  apostrophe inside a word becomes ASCII ('), curly closing quotes are kept,
  l•l/l.l between vowels becomes l.l, and non-breaking hyphen U+2011 becomes
  "-". Context keeps the original annotated text, as Java does.
- **contextForSureMatch / ignoreForIncompleteSentence:** pattern rules now
  include antipattern length and skipNext terms like Java's PatternRule;
  regexp rules return -1; UppercaseSentenceStartRule returns -1.

English benchmark corpus after typography/context fixes: all 54 rule/span
matches were present on both sides before and after; content field agreement
rose from 9.3% to 87.0%. The 7 remaining field diffs are 6 shortMessage
wording/absence differences and 1 rule.category difference on built-in rules.
The raw result is results/en_live_http_diff.json.

## 5. Remaining API gaps

1. /v2/configinfo: PerfectLingua returns a reduced object
   ({apiVersion, allowOriginUrl, hiddenRules, hiddenFalseFriends, premium})
   instead of Java's {software, parameter.maxTextLength, rules[]}. The rule
   catalogue is the significant missing piece; the fixture test deliberately
   keeps this as a known residue (ALLOWED entry \"residue: /v2/configinfo has
   the wrong shape, no rule list\").
2. /v2/words, /v2/words/add, /v2/words/delete return 501. Java's standalone
   server routes these through DatabaseAccess/UserLimits (its add endpoint
   answers 400 \"This end point needs a user id\" without credentials); an
   account-free local word store is not implemented and needs a product
   decision (see docs/migration.md).
3. Missing variant catalogue entries: 45 served vs Java's 60. Missing are
   mostly spelling variants (en-AU, en-CA, en-NZ, en-ZA, fr-BE/CA/CH, nl-BE,
   es-AR, de-LU, pt-AO/MZ, and duplicate bare-code aliases), not new engines.
4. Some response metadata still differs for built-in rule classes: the
   CompoundRule family reports category COMPOUNDING rather than Java's MISC
   and context 0 vs Rust 1; a few built-in short messages/descriptions
   differ. Live Catalan differential remaining counts are in
   docs/catalan-parity.md.
5. Explicit language requests do not run language detection in PerfectLingua
   (intentional: detectedLanguage reports the checked language at confidence
   1.0/source null), while Java always runs fastText. This is an allowed
   fixture divergence.
6. Max text length is enforced at 100,000 characters and advertised as such;
   Java advertises Integer.MAX_VALUE and does not enforce it. This is an
   intentional safety divergence (documented in the fixture allowlist).
7. Browser extension validation in this pass was contract-level (API fixture
   tests + live probes matching its request shapes), not an automated
   Chromium/Firefox run with the real extension. That remains a rollout gate.
