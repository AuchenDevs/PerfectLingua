# Compatibility inventory and candidate assessment

## 1. Candidate implementations investigated

| Project | Form | Rule/data scope | Status on 2026-12-31 | Verdict |
|---|---|---|---|---|
| nlprule 0.6.4 (bminixhofer) | Rust library + Python wheels | en/de/experimental es; LT 5.2 data; no spellchecker; no HTTP server | Original repo stale since 2022/2023 | Not a server replacement; old rule base |
| nlprule fork Tear4Pixelation (slim) | Library + C FFI + WASM | Claims LT 6.9 (34 languages), spellcheckers, small packs | New (Dec 2026), not on crates.io/PyPI, no HTTP server, unverified externally | Watch item; would require building a server and reproducing claims |
| ltapiserv-rs 0.2.3 | Rust single binary HTTP server | en-US only; nlprule 0.6.4 + symspell | Last release 2024-08; GPL-3.0 | Rejected: 61% curated / 73% rule-example recall, en-US only, incomplete API, high CPU per check |
| PerfectLingua 0.2.8 | Rust engine + Axum v2/v3 HTTP + bindings | 38 languages + variants; LT 6.9-SNAPSHOT baseline 2026-09-27 | Active Oct 2026; pre-1.0; LGPL-2.1+ | Selected; only candidate preserving Catalan parity |
| LanguageRule (JohnJ255) | Rust service | Russian + US English; experimental | Dec 2026 | Not a drop-in (README says parity:false) |
| grammar-server + Harper | Go wrapper + Rust harper-ls | Harper rules, not LT's corpus | Active | Different engine; no LT parity evidence |
| Grammaria | Rust library/CLI | French only | crate 0.2.1 Nov 2026 | French-only; no LT HTTP API |
| languagetool-rust / languagetool-rs | Rust clients | Talk to LT server | Active | Not servers |

## 2. Linguistic feature inventory

| Feature | Java reference | PerfectLingua status (ca priority) | Evidence / gap |
|---|---|---|---|
| Sentence segmentation | SRX + Catalan rule group | Ported; ca_two SRX | Full ca golden exact; Catalan tokenizer tests |
| Word tokenization | CatalanWordTokenizer | Ported incl. apostrophes, hyphens, l•l, multi-token handling | Engine corpus exact; HTTP sentence text now normalizes observed tokenizer rewrites |
| Morphological tagging | CatalanTagger + Morfologik dictionaries | Ported (crates/lt-tagger/src/catalan.rs) | 41 integration tests + exact corpus |
| Disambiguation | CatalanHybridDisambiguator (chunkers + XML) | Ported order: spelling_global → multiwords → XML → multitoken | ca golden 0/0/0 |
| Pattern rules | PatternRule/RegexPatternRule | Ported; thousands of XML rules compiled | ca golden 0/0/0; 6 regexp rules; 805 filter rules |
| Java-backed rules/filters | 65 Catalan classes | Dedicated Rust ports (see catalan-parity.md) | ca golden 0/0/0; no Catalan entries in docs/differences.md |
| Spellchecking | Morfologik Catalan speller + multi-token speller + Hunspell lists | Ported with binary dictionaries and suggestion post-filters | ca golden; 62 live suggestion diffs are production-jar dictionary drift |
| Confusion sets / replace tables | confusion_pairs, replace*.txt, coherency | Data-driven ports | ca golden exact; Balearic coherency tested |
| Suggestion generation | Rule/filter synthesis + ordering | Ported | Offline exact; remaining live differences tracked |
| Language detection | fastText model in production | Embedded detector for language=auto | Not identical metadata; explicit language skips detection by design |
| Variants | ca-ES / ca-ES-valencia / ca-ES-balear + others | Three Catalan engine variants with rule toggles | Valencia 208/208; Balearic 224/226 (baseline default drift) |
| Ordering/suppression | Priority/overlap/picky/suppress filters | Ported | ca golden exact; picky API test |
| Enabled/disabled rules / categories | Server parameters | Ported | Probe: enabledOnly/disabledRules/categories work |
| User dictionaries | /v2/words* via DB/account | Missing (501) | API gap |
| Configinfo rule catalogue | /v2/configinfo | Reduced shape, no catalogue | API residue |
| Browser extension input shape | POST form data={...} | Supported; tested with extension request shape | Live extension automation not yet run |

## 3. Language parity gates

Existing CI gate: scripts/ci/parity.sh <lang> diffs Rust against committed
Java CheckDump goldens.

Fresh runs in this pass:

| Language | Lines | Result |
|---|---:|---|
| ca | 25,667 | 0 only-Java, 0 only-Rust, 0 field diffs, 0 missing; PARITY OK |
| en | 23,818 | 0/0/0, plus the single allowed ADVERB_VERB_ADVERB_REPETITION field diff; PARITY OK |
| es | 7,056 | 0/0/0, plus 11 allowed only-Rust AGREEMENT_DEMONSTRATIVE_VERB; PARITY OK |

The repository's AGENTS.md records the rest of the maintained matrix at the
same baseline: de, fr, it, pt, nl, ca, gl, ro, pl, sk, sl, el, da, sv, is, eo,
ast, br, tl, crh, be, ru, uk, sr, ar, fa, km, ml, ta, de-x-simple have
per-language gates; de/es/it/nl/ca/ro/sk/sl/el require 0/0/0; en has one
documented field diff; fr has documented divergences #3/#4/#5 and pt #6; gl,
pl, uk, ar, fa, km, ml, ta are at 0/0/0 after resolved fixes. Languages without
a legacy Java module (no, nrd, nn, gn) run tests-only gates; lt is also
tests-only because its legacy module throws on every check.

Only ca, en and es were freshly re-run in this pass. The other gates were
not re-run here; they remain as recorded in AGENTS.md and CI.

## 4. Live HTTP compatibility findings

1. **Pinned Catalan engine parity is exact; live production-era Catalan
   differs by upstream drift.** Production jar 2026-07-20 vs vendored
   2026-09-27 baseline: 212 only-Java / 280 only-Rust matched rules and 92
   field diffs on the CLI corpus. Main rule differences: production-only
   CARREGEN, CARREJAR_CARREGAR, TOM_TOMB; Rust-only 13 newer rules; and data
   changes in QUE_INICIAL*, MORFOLOGIK suggestions, MITJA_MITJANA, etc.
2. **HTTP serialization was less compatible than CLI golden suggested.** This
   pass fixed context ellipses, typography, sourceFile, shortMessage,
   issueType, sentence apostrophe/hyphen normalization, antipattern context
   estimate and group short-message inheritance. Those were invisible to the
   TSV oracle because CheckDump does not serialize context or messages in
   HTTP form.
3. **Variant defaults had a real engine bug reachable via HTTP.** Variant
   disabled rules were overwritten only in category_default_on while the
   default-options fast path still used precomputed active_at_default_level.
   Valencian "La meua" triggered EXIGEIX_POSSESSIUS_V; fixed and regression
   tested in engine and HTTP tests.
4. **Remaining gaps** are catalogued in docs/catalan-parity.md and
   docs/api-compatibility.md: configinfo catalogue, words endpoints, missing
   Java variant entries, a few built-in metadata/field differences, and
   production-vs-pinned drift.

## 5. Rule inventory classification (Catalan)

| Class | Count / scope | Status |
|---|---|---|
| XML pattern rules | 2,362 in grammar.xml (9,617 inventory entries incl. Valencia) | Fully implemented; exact corpus parity |
| XML regexp rules | 6 | Fully implemented; exact corpus parity |
| Filter-bearing XML rules | 805 | Filters exercised by corpus; exact parity |
| Java rule/filter classes | 65 classes | Behaviours exercised by corpus/tests; no known pinned divergence |
| Built-in generic rules invoked for Catalan | UppercaseSentenceStart, WordRepeat, Compound, WordCoherency, WrongWordInContext, Unpaired*, long sentence, etc. | Implemented; some HTTP metadata fields still differ |
| Catalan speller dictionaries | ca-ES.dict/synth, ca-ES_spelling, multi-token spelling | Vendored and loaded; exact pinned corpus; live suggestions differ only by newer dictionary |
| User/custom words | personal word lists | Missing (501) |
| Remote rules | CatalanRemoteRule | Present behind feature/config; not enabled in offline tests |

Machine-readable inventory: results/catalan_inventory.json.
