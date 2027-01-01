# Spanish Rule Coverage (Phase 4)

Scope: `es-ES` only. Source of hand-authored Spanish rules:
`PerfectLingua/data/es/rules/local.xml` (manifest kind `hand-authored`);
upstream rules remain in `grammar.xml`, `style.xml` and the Morfologik speller.
Tests: `PerfectLingua/crates/lt/tests/spanish.rs` (29 tests passing on ARM64).

## 1. Hand-authored rules

### 1.1 `AGREEMENT_DEMONSTRATIVE_VERB` (category `AGREEMENT_DEMONSTRATIVE`)

Extended in Phase 4 to return complete grammatical corrections rather than
isolated verb substitutions, and to cover the symmetric adjective case.

| Subrule | Pattern (sentence-initial) | Span / suggestion | Example |
|---|---|---|---|
| 1 | plural demonstrative + singular verb + non-singular-adjective predicate | verb only -> inflected plural verb | `Estos es un problema.` -> `Estos son un problema.` |
| 2 | singular demonstrative + plural verb + plural predicate (determiner/noun/adjective/pronoun/participle, optional 0–2 adverbs) | demonstrative + verb -> plural demonstrative + verb | `Esa son las razones.` -> `Esas son las razones.` |
| 3 | singular demonstrative + plural verb + singular/neutral predicate (optional 0–2 adverbs) | verb only -> inflected singular verb | `Esta son muy buena.` -> `Esta es muy buena.` |
| 4 | `Este son` (noun-reading `son`) + singular/neutral predicate | `son` -> `es` | `Este son un problema.` -> `Este es un problema.` |
| 5 | `Este son` (noun-reading `son`) + plural predicate | `Este son` -> `Estos son` | `Este son los motivos.` -> `Estos son los motivos.` |
| 6 | plural demonstrative + singular verb + singular adjective/participle | demonstrative + verb -> singular demonstrative + verb | `Estas es muy buena.` -> `Esta es muy buena.`; `Estas está vacía.` -> `Esta está vacía.` |

Key behavior:

- Neuter `esto/eso/aquello` stay excluded: `Esto son los motivos.` and
  `Esto es un problema.` are accepted (RAE), and are regression negatives.
- `Este son es bonito.` and `Este son, un clásico, es bonito.` stay clean: a
  verb after `son` preserves the noun-phrase reading "this tune".
- All 11 Phase 3 true positives keep the same rule id; the two formerly wrong
  suggestions are fixed:
  `Esa son las razones.` -> `Esas son las razones.` and
  `Este son los motivos.` -> `Estos son los motivos.`
- All 11 examples and 13 additional variations are asserted in
  `spanish_demonstrative_verb_agreement`; tests apply each suggestion and
  verify the corrected sentence no longer triggers the rule.
- Interactive nuance: `Este son buenos.` yields our complete correction
  `Estos son buenos.` and also the upstream `AGREEMENT_POSTPONED_ADJ`
  suggestion `bueno` for the alternative noun-phrase reading; both analyses
  are linguistically valid and left to user choice.

### 1.2 `AGREEMENT_SUBJECT_VERB_LEXICAL` (category `AGREEMENT_SUBJECT_VERB_LOCAL`)

Phase 4 added two Indicative-only subject-verb agreement subrules for ordinary
lexical verbs, complementing upstream rules that only cover
`estar|ser|seguir|continuar|tener|parecer|mostrar|ofrecer|merecer` and
`haber` (+ participle):

| Subrule | Pattern | Suggestion | Example |
|---|---|---|---|
| 1 | `SENT_START` + singular determiner (`D...S.`) + singular noun (`N..S.*`) + 3p indicative verb | inflect verb to 3s (`postag_replace`) | `El niño juegan en el parque.` -> `El niño juega en el parque.` |
| 2 | `SENT_START` + plural determiner (`D...P.`) + plural noun (`N..P.*`) + 3s indicative verb | inflect verb to 3p | `Muchas personas trabaja aquí.` -> `Muchas personas trabajan aquí.` |

Precision guards (all tested):

- Excludes the nine upstream-covered verbs plus `haber`, so upstream rule ids
  stay unchanged for their examples (e.g. `Esta sopa han sido muy buena.`).
- Excludes common collective nouns (`gente, equipo, público, grupo, familia,
  gobierno, policía, pareja, jurado, comité, personal, multitud, mayoría,
  minoría, mitad, resto, conjunto, serie, docena, montón, cantidad, número,
  selección, administración, empresa, clase, tropa, ejército, pueblo, país,
  estado, organización, asociación, institución, entidad, sociedad, comunidad,
  prensa, audiencia, población, nación, iglesia, justicia, sanidad, educación,
  cultura, economía, política, ciencia, tecnología, industria, seguridad,
  salud, vida, naturaleza, especie, ropa, comida, mercancía, dinero,
  información, música, literatura, pintura, medicina`).
- Excludes temporal adverbial nouns at sentence start (`vez, día, noche,
  mañana, tarde, semana, mes, año, hora, momento, rato, temporada, siglo,
  década, weekdays, months, seasons`), so `Cada día llegan cartas.`,
  `Una vez citaron a Cristóbal Colón.`, `La semana pasada visitamos...` are
  clean.
- Proper nouns (`NP.*`) do not match the noun postags; `Los Estados Unidos es
  un país.`, `Las Palmas está en Canarias.`, `Los Ángeles es una ciudad...`
  stay clean.
- Only indicative verb readings are targeted (`V.I.3P.`/`V.I.3S.`), which
  prevents high-risk subjunctive homograph suggestions (e.g. `venden` also
  being a form of `vendar`); the valid target suggestion remains first-class
  in `m.suggestions`. Preterite, imperfect, future and conditional forms are
  covered (tests include cantó/cantaron, jugaba/jugaban, viajaría/viajarían,
  cantará/cantarán).
- Tests cover 19 base repairs plus variation set; every corrected sentence is
  re-checked and must no longer trigger the rule.

### 1.3 `SUBJUNTIVO_INDICATIVO` (category `SUBJUNTIVO_INDICATIVO`)

Four high-precision normative subrules, each with clean subjunctive
minimal-pair controls:

| Subrule | Trigger | Error -> correction | Examples |
|---|---|---|---|
| 1 | sentence-initial `Ojalá` + present indicative | indicative -> present subjunctive | `Ojalá llueve mañana.` -> `Ojalá llueva mañana.`; `Ojalá tenemos suerte.` -> `Ojalá tengamos suerte.` |
| 2 | `Espero/Esperamos que` + present indicative | indicative -> present subjunctive | `Espero que vienes a la fiesta.` -> `Espero que vengas a la fiesta.`; `Esperamos que gana el equipo.` -> `Esperamos que gane el equipo.` |
| 3 | `No creo/creemos/pienso/pensamos/opino/opinamos que` + present indicative | indicative -> present subjunctive | `No creo que tiene razón.` -> `No creo que tenga razón.`; `No pienso que es buena idea.` -> `No pienso que sea buena idea.` |
| 4 | `Si` + (0–3 preverbal clitics/pronouns/adverbs) + imperfect subjunctive + optional mid-clause material + comma + (0–3 clitics/pronouns/adverbs) + future indicative | future -> conditional | `Si tuviera dinero, compraré una casa.` -> `Si tuviera dinero, compraría una casa.`; `Si me lo pidieras, lo haré.` -> `Si me lo pidieras, lo haría.` |

Precision guards:

- Form ambiguity exception `venga|vengas|vengamos|vengáis|vengais|vengan`:
  those forms are also present indicative of `vengar`, so clean
  `Espero que venga.` / `Espero que vengas...` are not flagged.
- `hay` is excluded from subrule 3 so upstream `TE_HAY` keeps ownership of
  `No creo que hay llegado...`.
- `Ojalá no llueva.`, `Ojalá que llueva.`, `Creo que no tiene razón.`,
  `Si llueve, nos quedaremos en casa.`, `Si tengo tiempo, iré al cine.`
  are clean regression controls.
- Suggestions preserve person/number (e.g. `tenemos -> tengamos`,
  `visitaríamos`, `acompañarían`); tests apply each suggestion and verify the
  result no longer triggers the rule.

### 1.4 `A_TU_PREPOSICION` (category `PRONOMBRES_PREPOSICIONALES`)

- Pattern: preposition `a` + nominative `tú` (span covers both tokens).
- Suggestion: `a ti` / `A ti` preserving capitalization.
- Examples: `Te quiero a tú.` -> `Te quiero a ti.`; `A tú te lo dije.` ->
  `A ti te lo dije.`
- Clean controls: `Te quiero a ti.`, `A ti te lo dije.`,
  `Según tú, es mejor esperar.` (no flag).

## 2. Upstream Spanish coverage retained

The Phase 4 differential corpus (1,059 documents) exercises the upstream
rules alongside the local rules:

| Category | Docs | Mistake docs (Java / Rust) | Clean/regional docs flagged | Diffs vs Java |
|---|---:|---|---:|---|
| agreement | 297 | 118 mistakes (15 / 116) | 0 / 179 clean | 101 only-Rust |
| demonstratives | 128 | 55 (12 / 55) | 0 / 73 clean | 47 only-Rust |
| false_positives (clean) | 100 | — | 0 / 100 | 0 |
| gender_number | 76 | 32 (31 / 31) | 0 / 44 clean | 0 |
| prepositions | 42 | 18 (9 / 9) | 0 / 24 clean | 0 |
| punctuation | 58 | 29 (24 / 24) | 0 / 29 clean | 0 |
| regional_vocabulary | 59 | — | 0 / 59 regional | 0 |
| spelling_accents | 181 | 91 (88 / 89) | 0 / 90 clean | 1 only-Rust (`A_TU_PREPOSICION`) |
| suggestion_quality | 18 | 9 (9 / 9) | 0 / 9 clean | 0 |
| verb_conjugation | 100 | 38 (7 / 36) | 0 / 62 clean | 29 only-Rust |

Parity is separate from linguistic correctness: on shared matches Java and Rust
agree on rule id, offsets/lengths, messages, suggestions and categories
(0 field diffs); the 178 only-Rust entries are all deliberate hand-authored
detections, none on clean or regional controls.

## 3. Known conservative gaps (shared with Java unless noted)

Rust does not flag these 21 deliberate mistakes in the 1,059-doc corpus:

- 9 prepositional-regime errors added as future probes
  (`Pienso de ti...`, `Depende en ti.`, `Me acuerdo en ti.`,
  `Voy a ir en Madrid.`, `Estoy a casa.`, introductory-clause punctuation
  examples). They are shared misses; adding them requires careful lexical
  regime rules to avoid false positives with valid `pensar de` (opinion),
  locative `en`, and regional uses.
- 5 punctuation cases (double `??`, missing commas after discourse markers
  `Es decir`, `Por ejemplo`, `En fin`, `Por cierto`). Existing upstream
  comma rules miss these; future work should model clause boundaries rather
  than string substitution.
- 2 agreement cases whose subjects are conservative collective exceptions
  (`La música tocan...`, `La empresa vendieron...`); intentionally skipped
  to protect regional/collective uses. A context-aware collective rule could
  recover some if validated.
- 2 tense/adverb cases (`Ayer voy al cine.`, `Mañana fui al médico.`) left
  unflagged because historical/narrative present and future-context readings
  can be legitimate.
- 2 spelling cases (`La tienda cerro temprano.` — `cerro` is a valid noun;
  `El futbol es popular.` — accent variant accepted by the dictionary), and
  `Buen agua fresca.` (conservative adjective apocope judgment).

## 4. Reproduce

```sh
cd /path/to
# Engine tests (all Spanish tests):
( cd PerfectLingua && cargo test -p lt --test spanish )
# Differential Java pinned vs Rust on the 1,059-doc proofreading corpus:
/tmp/bench-host-venv/bin/python tools/es_proofreading_diff.py
# Full upstream Spanish example corpus:
LT_DATA_DIR=$PWD/PerfectLingua/data ./bin/lt-cli check -l es --lines --jobs 4 \
  --today 2026-12-31 --file PerfectLingua/docs/parity/golden/es-full.txt \
  > results/phase4/es_full_rust.tsv
python3 PerfectLingua/scripts/oracle/compare-checks.py \
  PerfectLingua/docs/parity/golden/es-full.java.tsv results/phase4/es_full_rust.tsv 100
```
