# Catalan parity report

Priority language: Catalan (ca). This report records the pinned baseline,
inventory, engine-level parity, live-HTTP differential results, variant checks
and remaining differences.

## 1. Reference and baseline drift

PerfectLingua is pinned to LanguageTool commit
622328535865050c077ccb64cabb5fad77038bc4 (2026-09-27, 6.9-SNAPSHOT). The
local production jar is an older build of the same version string:
2026-07-20, commit 4e94fd9.

Vendored data/ca versus the local production-build resources:

- 50 vendored files. 31 mapped resource files are byte-identical; 16 mapped
  files differ; grammar.xml differs and is newer; the Valencia grammar.xml is
  byte-identical.
- Vendored grammar: 2,362 rules, 26,676 examples, 804 filter elements,
  6 regexp rules, 58 categories.
- Production-build grammar: 2,352 rules, 26,365 examples, 793 filter
  elements, 6 regexp rules, 58 categories.
- 13 rule IDs exist only in the newer vendored grammar: A_NET_EN_NET,
  CONTRA_L_ESPASA_I_LA_PARET, DESCANSAR_EN_PAU, DONAR_EL_BRAC_A_TORCER,
  ENTRA_ENTRE, EVIDENCIA_ARQUEOLOGICA, FER_RUNNING, LS_LA, LS_LES, PIC_PUC,
  QUI_L_ENCERTA_COMA, SEN_SHAN, TOTA_TOTS_TENIM.
- 3 older rule IDs exist only in production: CARREGEN, CARREJAR_CARREGAR,
  TOM_TOMB.

This explains the live-Java-vs-Rust match-set drift while the committed golden
remains exact: the Rust side matches the newer pinned baseline, while the
production copy is older. It is not a Rust rule-port omission.

## 2. Inventory

lt-cli inventory --lang ca (default variant):

| Metric | Value |
|---|---:|
| Rule files | 2 (grammar.xml + Valencia grammar.xml) |
| Rule entries | 9,617 |
| Examples | 25,593 |
| Rules with filter | 805 |
| Regexp rules | 6 |
| Categories | 59 |

Compiled active rule counts (catalan.rs test):
ca-ES 9,383; ca-ES-valencia 9,383; ca-ES-balear 9,363. Disambiguation rules:
1,999.

The upstream Catalan module has 65 Java rule/filter classes. All behaviours
those classes add to the check path are covered by the parity corpus and/or
the Catalan integration tests; docs/differences.md contains no Catalan
entry (no known intentional/remaining divergence against the pinned Java
baseline). The ported classes cover:

- tokenizer/tagger/synthesizer and multi-token disambiguation;
- filters: AdjustPronouns, AdjustVerbSuggestions, AdvancedSynthesizer,
  AnarA, Apostrophation, CatalanNumberInWord, CatalanNumberSpeller,
  CatalanSuppressMisspelledSuggestions, ConvertToGenderAndNumber,
  DateCheck, DiacriticsCheck, DonarseliBe, DonarTemps, EnNoInfinitiu,
  FindSuggestions, IgnoreProperNouns, OblidarseSuggestions,
  PortarGerundi/Temps, PossessiusRedundants, PostponedAdjectiveConcordance,
  QueInici, RemoveSuggestions, ReplaceOperationNames,
  SynthesizeWithAnyDeterminer, SynthesizeWithDA, TextToNumber;
- rules: CatalanPhraseRepeat, CatalanRepeatedWords, CatalanSplitLongSentence,
  CatalanUnpairedBrackets/Exclamation/Question, CatalanWordRepeat,
  CatalanWordRepeatBeginning, CatalanWrongWordInContext, CheckCase, Compound,
  WordCoherency, CatalanWordCoherencyValencian, PronomFebleDuplicate,
  MorfologikCatalanSpeller, CatalanMultitokenSpeller, SimpleReplace* family,
  DNV rules, and remote-rule support (disabled without remote config).

## 3. Offline exact parity

Command: scripts/ci/parity.sh ca

    lines: 25667; matches Java: 18913, Rust: 18913
    only Java: 0; only Rust: 0; field diffs: 0; missing lines: 0
    PARITY OK (ca)

This covers the full extracted Catalan rule/example corpus, both positive and
negative examples, including the six Valencia-grammar examples (inactive in
default ca-ES on both implementations). Message, suggestion and type fields
are compared as well as rule id and UTF-16 span.

Catalan integration suite: cargo test -p lt --test catalan -> 42 passed,
0 failed. It covers filters, tagger heuristics, variant defaults, pronominal
verbs, diacritics, que_inici, compound rule, built-ins, speller, synthesis,
punctuation and recent edge cases.

## 4. Live HTTP differential (production-era Java vs current Rust)

Tool: tools/diff/diff_http.py, exact style POST /v2/check, same text and
language, strict match key = (rule.id, rule.subId, offset, length), Java HTTP
as reference. Input: all 25,667 lines of docs/parity/golden/ca-full.txt
(ca-ES), 8 workers. Output: results/ca_live_http_diff.json.

Final run numbers: precision 0.985142, recall 0.988697, F1 0.986917 on
18,632 TP / 213 FN / 281 FP, with 197 content field-diff matches out of
18,632 (field agreement 0.989427). The raw field counts are:
contextForSureMatch 64, replacements 62, rule.category 44, message 30,
ignoreForIncompleteSentence 25, rule.description 15, shortMessage 8,
sentence 4 (overlapping across matches). The remaining 4 sentence diffs are
edge-case tokenizer/abbreviation differences (for example
"La Dra. Ma. Antònia.", "anys 50’s" and "d’O’Higgins"); the match spans
and rules themselves agree. Non-breaking hyphens were fixed in this pass.

Curated Catalan corpus (corpus_ca_curated.json, 61 docs across ca-ES,
ca-ES-valencia and ca-ES-balear):

| Language | Texts | TP | FN | FP | Precision | Recall | F1 |
|---|---:|---:|---:|---:|---:|---:|---:|
| ca-ES | 51 | 17 | 0 | 0 | 1.000 | 1.000 | 1.000 |
| ca-ES-valencia | 6 | 2 | 0 | 0 | 1.000 | 1.000 | 1.000 |
| ca-ES-balear | 4 | 1 | 1 | 0 | 1.000 | 0.500 | 0.667 |

The single balear miss is CA_SIMPLE_REPLACE_BALEARIC_ARTICUL on
"L'articul és nou.": the newer pinned Rust baseline disables that rule for
ca-ES-balear, while the older production Java still fires it. The Rust
behaviour is intentional per the pinned baseline and the existing test
catalan_variant_default_rules_match_java; this is upstream drift, not a
checking-quality regression against the pin.

Curated field differences (same rule/span, different metadata/suggestions):
MORFOLOGIK_RULE_CA_ES has fewer suggestions for "El agua" (Java adds "Agoe",
Rust has "egua"); COMMA_PARENTHESIS_WHITESPACE has a shortMessage in Rust
where production Java has an empty one; CATALAN_WORD_REPEAT_RULE description
is shorter in Rust. These are metadata/dictionary drift, not missed errors.

## 5. Variant differential

Variant corpus: corpus_ca_variants.json, 449 docs assembled from every
Catalan example whose rule/category concerns Valencian/Balearic/regional
variation (plus curated variant probes). Run under both variants.

| Variant | Texts | TP | FN | FP | Precision | Recall | F1 | Field agreement |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| ca-ES-valencia | 449 | 208 | 0 | 0 | 1.000 | 1.000 | 1.000 | 1.000 |
| ca-ES-balear | 449 | 224 | 2 | 1 | 0.9956 | 0.9912 | 0.9933 | 1.000 |

Both balear differences concern CA_SIMPLE_REPLACE_BALEARIC (the older
production Java reports CA_SIMPLE_REPLACE_BALEARIC_PROCÈS/ARTICUL where the
pinned Rust has that rule variant-disabled, producing a spelling match on one
case). Everything else, including Valencian accentuation, possessives, verb
morphology, Valencian coherency and Balearic verb rules, matched exactly.

## 6. Fixes made in this pass

- HTTP typography now ports Java cleanSuggestion/toAdvancedTypography,
  including Catalan guillemets, apostrophes, ellipsis and Java's ASCII \b
  boundary semantics (for example "concordança. " NBSP behavior).
- v2 response now includes sourceFile and always emits shortMessage
  (empty string when Java would), normalizes sentence apostrophes like the
  Catalan tokenizer, and maps rule issueType "Other" to JSON
  "uncategorized".
- contextForSureMatch now includes antipattern length/skip terms;
  regexp rules and TextLevelRule uppercase return -1.
- group-level <short> messages are inherited by nested rules (for example
  CALOR).
- Variant-disabled rules no longer leak through the HTTP default-options fast
  path (found by this audit: Valencian "La meua" triggered
  EXIGEIX_POSSESSIUS_V; fixed and covered by regression tests).
- /v2/languages now lists Catalan, Catalan (Valencian) and Catalan (Balearic)
  with Java's code/longCode/name and bare ca resolves to ca-ES.
- Fixed a panic in the Catalan gender/number proposal filter on run-on
  multi-sentence text (pos_word_start returned tokens.len() past the last
  word token, crashing the worker and failing long-document HTTP checks).
  Guarded in ca/verb_filters.rs and covered by the
  catalan_run_on_long_text_does_not_panic regression test.
- Fixed concurrent-first-request duplicate engine builds (per-language build
  lock in AppState::engine). Four simultaneous first Catalan requests could
  each build a full engine and push RSS to 0.8-1.6 GB; after the fix three
  runs stayed at 478-515 MB. This was found by the 4-CPU benchmark.

## 7. Remaining Catalan incompatibilities

1. HTTP live difference against production is dominated by the older
   production jar's rule/dictionary drift (see section 1 and
   results/ca_upstream_drift.json). The pinned baseline is exact.
2. Built-in rule metadata still differs in a few places: CompoundRule
   specific matches report category COMPOUNDING instead of MISC and context
   estimate 1 instead of 0; COMMA_PARENTHESIS_WHITESPACE shortMessage differs;
   some TextLevel/repeated-word rules still carry estimate 0 where Java uses
   -1/1. These affect metadata fields, not match spans/rules.
3. The balearic CA_SIMPLE_REPLACE_BALEARIC default differs from the older
   production jar by design of the pinned baseline; decide whether to match
   production or keep the newer baseline before cutover.
4. HTTP-level token typography not covered by engine CheckDump (bullet
   l•l and curly apostrophes) is now handled for the observed cases; other
   rare tokenizer normalizations should be compared on real traffic.
5. Custom words and configinfo rule catalogue are global API gaps, not
   Catalan rule gaps (docs/api-compatibility.md).

## 8. Acceptance status (Catalan)

| Criterion | Status |
|---|---|
| Comprehensive differential testing against Java | Done: exact offline golden + live HTTP (25,667 lines) + variants; framework reusable |
| No unexplained systematic missing-rule behavior | Pinned baseline: none. Production live: explained by 13/3 rule-ID and data drift |
| High precision/recall | Pinned baseline 1.000/1.000; production-era live approx 0.985 precision / 0.989 recall |
| Correct suggestions and offsets | Exact in offline golden; remaining live differences tracked by field |
| Variant behavior validated | Valencia 208/208 exact; Balearic only CA_SIMPLE_REPLACE_BALEARIC baseline difference |
| Human-validated examples | Not yet maintained separately; corpus labels are intent annotations, Java is the differential reference |
