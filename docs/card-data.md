# Card data, printed sources and formal wording

## Data owners

| Data | Purpose and maintenance owner |
| --- | --- |
| Postgres / [repo](../crates/repo/src/card.rs) | CardCore and language/printing localizations; the search index can be rebuilt from them |
| [storage/cards.jsonl](../storage/cards.jsonl) | Committed four-language authoring/test corpus and first-deployment import input, updated by card-sync's dump-cards rather than fetched on every build |
| [print_overrides.json](../crates/card-sync/data/print_overrides.json) | Formal reviewed corrections for site transcription/field errors, retaining sources, original/correct values and qualifications |
| [text-sources](../crates/engine-core/data/text-sources/README.md) | Current frozen corpus, corrections/translations and source qualifications; one current copy shared across consumers |
| [effect-text-bindings](../crates/engine-core/data/effect-text-bindings.json), [source-overrides](../crates/engine-core/data/effect-text-source-overrides.json) | Formal effect IDs, original card/field/byte ranges and reviewed source corrections |
| [card-text-sources](../crates/engine-core/data/card-text-sources.json) | Importer-generated effective wording and source qualifications shared by API/tests |
| [official-card-text-overrides](official-card-text-overrides.md), [card-text-notes](../crates/domain/data/card-text-notes.json) | Official revision scope, older printed wording and presentation notes, not a second gameplay implementation |
| [display_name](../crates/engine-core/src/internals/display_name/), [card-names](../web/src/lib/card-names.json) | Engine bracket terms and frontend card names, checked against the source card's four-language faces |

Retain formal data, frozen expectations and review qualifications still read by code/behavior tests. Completed research images, raw HTTP backups and process reports are no longer current acceptance dependencies. Formal data retains source URLs, language differences and correction reasons. Retrieve historical attachments from Git when needed; cleanup does not re-review or rewrite adopted rulings.

## Crawling, base prints and alternate art

English/Japanese/Traditional-Chinese official sites use HTML; simplified Chinese uses dtcgweb-api JSON. English primarily updates neutral fields; localizations remain per language/printing. Actual rules belong to the [HTML parser](../crates/card-sync/src/parser/mod.rs), [Chinese parser](../crates/card-sync/src/cn_api.rs) and [sync](../crates/card-sync/src/sync.rs).

Only positively unmarked faces define CardCore; unknown print identity is not a base print. Other-language base prints may INSERT a missing core, but existing neutral UPDATE is English-only. Tagged faces cannot create a missing neutral core. Collect all sets/pages for a language, compare raw parsed faces, then write unmarked-first so product-page order cannot decide neutral values. Scoped `--set`/`--limit` runs are not whole-pool audits.

**A write default is not proof of correctness.** Faces may omit fields, swap rows, rotate product batches or all share the same typo; no disagreement does not prove correctness. Compare before manual overrides, reporting differences without automatically ruling on them. Base/alternate identity controls service writes; current official errata/reprints independently govern rules. A base-print default does not mean newer official wording is always ignored. [ADR-0006](architecture.md#architecture-decisions)

- Read level, form and evolution-source level from their own fields; do not infer one from another. Empty cost is not free cost 0.
- When an Option trait appears in Attribute, move it into digi_types and deduplicate instead of merely clearing it. Not every Digi-Egg lacks an attribute: BT13-007/Appmon eggs have their own fields.
- Parse errata indexes by entry headings, not guessed card numbers from HTML IDs. Read each Before/After to establish the changed field. An Errata marker alone does not settle level, DP or colors.
- Chinese alternate-art parallel_id values follow per-card source order; the old claim that all alternates are P1 is not current. Different color ordering is not automatically a different color set.

Representative corrections include BT10-111 Lv.4, EX2-044 purple Lv.5 cost 3, EX3-038 DP 2000, LM-027–038 Option, BT18-086 DP 0, English BT12-057 P2/P3 and P-016 P2 types, and printing-specific wording. The JSON owns exact source/ruled/why/site_value values; do not duplicate them in an aging census. Earlier counts of 335 cards/547 rows describe historical research, not today's backlog or total pool. [Override catalog](../crates/card-sync/data/print_overrides.json)

## Override lifecycle and crawl results

`Unidentified` and `Unknown` are both valid attribute names; their presence alone cannot decide whether two columns are reversed. Preserve source ordering and use reviewed, printing-scoped corrections for known errors.

Each typed correction stores value, site_value, ruled, source and why. Localized corrections identify language; text corrections additionally specify parallel_ids. digi_types may specify parallel_ids, otherwise retaining all printings of that language. Normal correction requires the site still to match the recorded premise. An already-correct value is SiteAgreesNow; a third value is SiteMoved. Both need review. Never delete rationale or refresh hashes merely to pass a source guard.

The pipeline applies the ruled value and writes first, then reports results/applies full-run failure gates. **A nonzero exit does not imply an atomic rollback of the entire database batch.** Inspect reports and actual data; a corrected dump does not prove the official site fixed itself. [print_override](../crates/card-sync/src/print_override.rs), [sync](../crates/card-sync/src/sync.rs)

Full crawling has an anti-vacuity floor for recognized base prints, not a claim about current card-pool size. Neutral stale/unused decisions use full English runs; agreement in another language does not invalidate an English correction. Localized unused decisions follow judges_entry's language scope. Existing stale_overrides still uses the full-English gate; this documentation does not extend it to every localization's own full-language run.

Reuse an existing image file; image-enabled crawling fills missing images rather than redownloading present ones. skip-images preserves existing image_path values, though new localizations may lack images. Explicitly set STORAGE_DIR when worktrees share storage; do not assume a relative path points to the main checkout. [Images](../crates/card-sync/src/image.rs), [localization writes](../crates/repo/src/card.rs)

Battle Token artwork uses the [engine Token image map](../web/src/lib/token-images.json).
Place the matching [Bandai Token Card downloads](https://world.digimoncard.com/rule/)
in `STORAGE_DIR/cards/en/` using their official `token_NN.webp` filenames.
The same Token artwork can serve multiple effects that create the same Token.

## Wording, rules authority and comparison language

Rule names/traits/text tokens use Japanese. Neutral database information and multilingual presentation are separate responsibilities. Official revisions/direct Q&A apply only to their answered propositions; question templates cannot silently expand formal card wording. For old printings, preserve current meaning through [official wording revisions](official-card-text-overrides.md), not guesses from absent Rule markers. [Identity and text](rulings/identity-and-text.md)

Accumulated Rule Changes include semantic revisions to Rule conversion, draw/memory order, EX4-073 repetition and LM-020 self-exclusion. By.Then→By.After is wording. A page-header date is not every subsection's effective date, and a conversion list is not the universe of Rule cards. [Official revisions](https://world.digimoncard.com/rule/revised/)

Formal EffectText display is separate from gameplay execution. Binding registration/source hashes plus original card/field/range prevent stale generated text from being overwritten. Recheck source changes rather than blindly replacing reviewed wording. TextOrigin distinguishes official corrections from reviewed unofficial translations, retaining source language, grade and reference. Unofficial translations must not masquerade as official target-language printings.

Card details and matches share [handlers/card_text](../crates/api/src/handlers/card_text.rs), checking each source/target printing against common snapshots. Already-correct official printings keep their wording. Older boards/logs/replays retain game facts; invalid full text is disabled with a separate review notice. Text notices do not change board identity/nonce. Revision notes do not participate in rule calculations; full-text consumers share short labels and official source links.

## Maintenance commands and checks

After database sync, `cargo run -p card-sync --bin dump-cards` exports the corpus. Review source/registration and binding scope before running text/display-name tools. Do not mix dump changes, source re-review or translation updates into a file-movement-only task.

The runtime archive includes the committed corpus; synchronizing a local database
alone does not populate a new deployment. Image export and version-tag publication
check that each image maps to the exact card identity and language.
Validate the intended text snapshot and complete image catalog before uploading;
publication validates the actual archived snapshot again. Keep missing identities
visible and repair their formal data instead of filtering them out of the catalog.

The EX13 release corpus includes all 77 card identities and their four official
language faces. The November 17, 2026 reconciliation checked current
[English](https://world.digimoncard.com/cards/?search=true&category=522039),
[Japanese](https://digimoncard.com/cards/?search=true&category=503041),
[Traditional Chinese](https://hk.digimoncard.com/cardlist/?search=true&category=507041)
and [Simplified Chinese](https://www.digimoncard.cn/) data against the existing
reviewed snapshot. Neutral values agree. Chinese DUAL text retains the existing
normalization into `effect`. EX13-035's current English face explicitly names the
three permitted name groups when returning ten cards; its displayed text and
source ranges follow that wording. Japanese text, Q7315–Q7317 and the existing
effect implementation remain unchanged. The prior frozen snapshot is retained.

```bash
node tools/import-effect-text.mjs --self-test
node tools/import-effect-text.mjs --check
node tools/snapshot-card-text-notes.mjs
node tools/gen-card-names.mjs
```

Use `node tools/import-effect-text.mjs` for actual import. `tools/gen-display-names.py` maintains four-language bracket terms and per-card spellings. Prefer the referencing card's own wording for display; never turn rule comparison keys back into English to fix presentation. Tool sources define available options. Formal-data updates require the full [development acceptance](development.md) checks.

## Structured source corrections


The sync pipeline corrects P-009's verified simplified-Chinese base type from
哺乳类型 to the printed 爬虫类型. BT26-097–102 English unmarked card types are
corrected from Tamer to Option using the official Japanese entries; tagged faces
still cannot overwrite the shared core. Current print overrides apply these
changes before persistence, independently of engine definitions or old authoring
patches.

Rebuild the search index after updating the database. Battle displays retain their
existing cache lifecycle. Updating source code and the offline corpus does not
synchronize the operator's working database.
