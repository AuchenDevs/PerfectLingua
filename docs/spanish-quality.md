# Spanish Quality Report (Phase 4)

Language under test: `es-ES`. Primary artifact
`results/phase4/es_proofreading_summary.json` and
`results/phase4/spanish_quality_summary.json`; validation table
`results/phase4/es_11_rust_only_validation.json`.

This report keeps **Java differential parity** separate from **human-validated
linguistic correctness**. Java (pinned commit
`622328535865050c077ccb64cabb5fad77038bc4`) is the reference implementation,
not an infallible grammar authority. The exact July production JAR was not
available (see `docs/production-comparison.md`).

## 1. Phase 4 changes

`data/es/rules/local.xml` (hand-authored, loaded alongside upstream
`grammar.xml`/`style.xml`):

1. Fixed both known demonstrative suggestion errors by matching grammatical
   phrases:
   - `Esa son las razones.` now matches span `Esa son` (0–7) -> `Esas son`,
     producing **Esas son las razones.**
   - `Este son los motivos.` now matches span `Este son` (0–8) -> `Estos son`,
     producing **Estos son los motivos.**
2. Generalized demonstrative agreement for symmetric/other contexts (plural
   demonstrative + singular adjective/participle now yields singular
   demonstrative + verb; singular demonstrative + plural predicate yields
   plural demonstrative + plural verb; noun-reading `Este son` split into
   singular/plural predicate paths). See `docs/spanish-rule-coverage.md`.
3. Added lexical indicative subject-verb agreement rules
   (`AGREEMENT_SUBJECT_VERB_LEXICAL`, 2 subrules), subjunctive/indicative
   selection rules (`SUBJUNTIVO_INDICATIVO`, 4 subrules), and
   `A_TU_PREPOSICION` (1 rule), each with positive, negative, minimal-pair
   and correction-round-trip tests.
4. Expanded the curated corpus from 537 to **1,059 documents**:
   **390 deliberate mistakes**, **610 clean controls**, **59 regional /
   Latin-American vocabulary controls**, across 10 categories.

All changes are data-only rule XML; the static AArch64 binary SHA-256 remains
`40db21ae80bcfd717441ecbf29ab7f5522d81f633cf97741b405a04576e25303`.

## 2. Corpus composition

Generator: `tools/build_es_proofreading_corpus.py` ->
`corpus_es_proofreading.json`.

| Category | Docs | Labels |
|---|---:|---|
| agreement | 297 | 118 mistakes, 179 clean |
| demonstratives | 128 | 55 mistakes, 73 clean |
| false_positives (clean only) | 100 | 100 clean |
| gender_number | 76 | 32 mistakes, 44 clean |
| prepositions | 42 | 18 mistakes, 24 clean |
| punctuation | 58 | 29 mistakes, 29 clean |
| regional_vocabulary | 59 | 59 regional |
| spelling_accents | 181 | 91 mistakes, 90 clean |
| suggestion_quality | 18 | 9 mistakes, 9 clean |
| verb_conjugation | 100 | 38 mistakes, 62 clean |
| **Total** | **1,059** | **390 mistakes, 610 clean, 59 regional** |

The corpus contains minimal pairs, multiple persons/numbers/tenses, potential
collective/temporal/proper-name pitfalls, valid Latin-American vocabulary
(`carro, computadora, celular, jugo, departamento, tenis, chavo, cuate,
platicar, ahorita, acá`, voseo `vos tenés`, `ustedes`), and clean
subjunctive/conditional counterparts.

## 3. Java parity vs human validation (1059-doc corpus)

### 3.1 Differential parity

Run via `tools/es_proofreading_diff.py` against pinned Java `CheckDump`:

- Java matches: **231**; Rust matches: **409**
- Only-Java matches: **0**
- Only-Rust matches: **178** (all intentional local-rule true positives)
- Field differences on shared matches (message/suggestions/category/type):
  **0**
- Java runtime 6.74 s; Rust runtime 11.26 s for the mixed corpus.

The 178 only-Rust entries break down as:

- `AGREEMENT_DEMONSTRATIVE_VERB`: 47 (updated/expanded local rule; all 11
  original Phase 3 items plus 36 additional phrases)
- `AGREEMENT_SUBJECT_VERB_LEXICAL`: 101 (38 subrule 1 singular-subject
  repairs; 63 subrule 2 plural-subject repairs)
- `SUBJUNTIVO_INDICATIVO`: 29 (7 Ojalá, 6 Esperar que, 6 negated opinion que,
  10 Si imperfect/future)
- `A_TU_PREPOSICION`: 1

Per-category differential summary:

| Category | Java docs with match | Rust docs with match | Only Java | Only Rust | Field diffs |
|---|---:|---:|---:|---:|---:|
| agreement | 15 | 116 | 0 | 101 | 0 |
| demonstratives | 12 | 55 | 0 | 47 | 0 |
| false_positives | 0 | 0 | 0 | 0 | 0 |
| gender_number | 31 | 31 | 0 | 0 | 0 |
| prepositions | 9 | 9 | 0 | 0 | 0 |
| punctuation | 24 | 24 | 0 | 0 | 0 |
| regional_vocabulary | 0 | 0 | 0 | 0 | 0 |
| spelling_accents | 88 | 89 | 0 | 1 | 0 |
| suggestion_quality | 9 | 9 | 0 | 0 | 0 |
| verb_conjugation | 7 | 36 | 0 | 29 | 0 |

### 3.2 Human-validated correctness

- **Mistake detection:** Rust flags **369 / 390 (94.6%)** deliberate mistakes;
  Java flags **195 / 390 (50.0%)** on the same corpus. The gap is dominated by
  the newly added agreement-in-number and subjunctive/conditional rules.
- **Clean controls:** **0 / 610** flagged by either engine.
- **Regional/Latin-American controls:** **0 / 59** flagged by either engine;
  valid regional vocabulary and constructions are not penalized.
- **Precision:** no new local rule fires on any clean or regional control;
  all 178 extra matches occur on documents labeled deliberate mistakes.
- **Full upstream Spanish corpus** (`es-full.txt`, 7,056 lines): Rust 3,990
  matches vs Java 3,979; 0 only-Java, 11 only-Rust (unchanged set of 11
  validated demonstrative errors), 0 field diffs, 0 missing lines. No new
  local rule introduced a match or false positive on the upstream corpus.
- All **11** upstream differences remain; the two previously imperfect
  suggestions are now complete phrase corrections.

### 3.3 The 11 Rust-only `AGREEMENT_DEMONSTRATIVE_VERB` cases

Independent validation: every one is a genuine number-disagreement error under
standard Spanish grammar (singular/plural demonstrative subject vs verb;
neuter `esto/eso/aquello` remains excluded because RAE accepts `Esto son los
motivos`). Details in `results/phase4/es_11_rust_only_validation.json`:

- 9 cases keep single-verb suggestions (`son, están, tienen, es, está,
  tiene`), all grammatical.
- 2 cases now use phrase spans: **Esa son las razones** -> **Esas son las
  razones**; **Este son los motivos** -> **Estos son los motivos**.
- Phase 4 result: **11/11 matches justified; 11/11 suggested corrections fully
  grammatical** (up from 9/11).

Additional demonstrative variations validated in tests/corpus include
`Estas es muy buena -> Esta es muy buena`, `Estas está vacía -> Esta está
vacía`, `Esos está cansado -> Ese está cansado`, `Esta son muy buenas ->
Estas son muy buenas`, `Esa son mis amigas -> Esas son mis amigas`,
`Este son profesores -> Estos son profesores`, and clean controls
`Esto son los motivos`, `Este son es bonito`, `Este son, un clásico, es
bonito`.

## 4. Linguistic review of new rules

- **Subject-verb lexical agreement:** only sentence-initial determiner + noun
  + 3rd-person indicative verb, with explicit exclusions for upstream-covered
  verbs, `haber`, collectives, temporal adverbial nouns, proper nouns and
  non-indicative homographs. Suggestions inflect the verb preserving tense
  and person. The homograph `venden` (vender/vendar) keeps `vende` in its
  suggestions alongside the alternative subjunctive `venda`; tests require
  the correct form.
- **Subjunctive/indicative:** normative triggers `Ojalá`, `esperar que`,
  negated opinion verbs + `que`; excludes `vengar` homographs and `hay`
  (owned by upstream `TE_HAY`). Clean subjunctive minimal pairs remain
  untouched. Conditional-apodosis rule `Si + imperfect subjunctive + ... +
  future` flags future indicative and suggests the conditional; clean
  present-condition/future sentences and correct conditionals are regression
  tests.
- **Prepositional pronoun:** `a tú` -> `a ti` with capitalization preserved;
  `según tú` and `a ti` clean.
- **Conservative misses:** 21 deliberate mistakes remain unflagged by both
  engines (9 prepositional-regime/clause-comma cases, 5 punctuation cases,
  2 collective-subject cases, 2 tense/adverb cases, 2 spelling cases, 1
  adjective apocope case). These are documented in
  `docs/spanish-rule-coverage.md`; they were left unflagged rather than
  adding risky string substitutions that could harm precision. Valid regional
  uses remain a hard constraint.

## 5. Suggestion quality and interaction checks

- For shared matches, Java and Rust remain byte-identical on suggestion lists
  (0 field diffs), and Rust suggestions on new rules are generated through the
  Spanish synthesizer/postag replacement rather than static word lists.
- Tests assert that applying each suggested correction yields a sentence that
  no longer triggers that local rule, and negative examples remain clean.
- Interaction checks cover upstream `AGREEMENT_SER_ADJ_SG`
  (`Las noches es largas`), `AGREEMENT_SUBJECT_VERB_SG_PL`
  (`Esta sopa han sido muy buena`), `TE_HAY`, `AGREEMENT_POSTPONED_ADJ`,
  and `enabledOnly` category selection.
- Known suggestion caveat: ambiguous homographs can add a second valid-reading
  suggestion (e.g. `Su vecina venden flores.` -> `venda|vende`); the
  intended indicative form is present and tested, and regression tests assert
  `contains` the correct form.

## 6. Reproduce

```sh
cd /path/to
/tmp/bench-host-venv/bin/python tools/es_proofreading_diff.py
( cd PerfectLingua && cargo test -p lt --test spanish )
python3 - <<'PY'
import json
s=json.load(open('results/phase4/es_proofreading_summary.json'))
print(s['docs'], s['java_match_total'], s['rust_match_total'])
PY
```

Artifacts: `results/phase4/es_proofreading_summary.json`,
`es_proofreading.java.tsv`, `es_proofreading.rust.tsv`,
`es_11_rust_only_validation.json`, `spanish_quality_summary.json`,
`es_full_diff.txt`.
