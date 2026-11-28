# Card-authoring contract

[Engine overview](../engine-core.md) · [Mechanisms and timing](mechanisms.md) · [Rule evidence](../rulings/README.md)

## One definition per card and formal references

CardDef is an immutable flyweight. One file owns each card's printed/inherited/security/Link effects and requirements. build.rs registers cards automatically; editing a central table cannot hide a missing card. Bindings/source hashes generate formal wording, not a natural-language gameplay executor. [Cards](../../crates/engine-core/src/cards/), [build.rs](../../crates/engine-core/build.rs), [card data](../card-data.md)

Face-bound NameRef/TraitRef/TextRef, PromptRef/HeadingRef and EvolutionRef declarations are shared code/audit sources. TypeTrait seals printed trait types; CardNumber retains absence. Free string pools, raw numbers and display text cannot bypass formal queries. Prompt bracket terms use the referencing card's own four-language spellings; rule comparison keys remain Japanese.

Combined timings of one printed box share EffectBox/quota; the actual event branch supplies prompts/logs. Independent Effects with identical bodies do not thereby become one box. Initial ActivationCtx can open an activation gate; continuation Ctx cannot. Optional intermediate processing uses its own question rather than pretending to reactivate.

## Handles, values and information rights

Cards query only controlled Board/Ctx/PersistentCtx interfaces. They cannot obtain raw Game, restart a root modifier fold or manipulate the allocator. Current public capabilities are defined by [ctx](../../crates/engine-core/src/internals/ctx.rs), [CardFacts/FieldCard](../../crates/engine-core/src/internals/card_def/mod.rs) and [query declarations](../../crates/engine-core/src/internals/card_query.rs), not a historical method count.

- Read effective field names/colors/traits/play costs according to the rule's question; separate printed type from field identity.
- Loose cards still have physical identity/generation, without field Instance duration buffs/identity. RevealedCard provides identity during revelation; do not reduce it to bare CardDef.
- Never fill missing information with zero. Comparison, arithmetic, extrema, selected sums and sums of existing values retain distinct missing-value semantics. Free only skips payment.
- BattleMod applies only during battle comparison, not ordinary DP. SecurityMod concerns security Digimon without a field iid. Legal scalar callbacks do not authorize arbitrary production modifier vectors.
- PersistentApply uses sealed fixed/conditional/bounded-count grants. Reads share budget/memo/onset history; printed-value fallbacks or FULL queries cannot conceal unknown.

## Payment, actual outcomes and continuations

Express costs through CostClause/EffectStage::By and typed CostPart. Paid exists only after success; the shared executor produces Applied, which card code cannot forge. Read actual deleted/played/trashed/departed receipts rather than zone-count differences or predictions of the next op. Event-specific sampling follows its adopted rule; the BT14-030 discrepancy remains [to verify](../rules-questions.md).

Check fulfillability of optional fixed-N costs first, then still validate actual payment. Separate ordinary immune targets from unpayable cost candidates. Declared retains positional requirements; protected cards are not replaced from outside the declared set. Variable Digi-Burst benefits read actual trash counts. Emit the corresponding effect-used event only on real completion. Prevent with an empty cost means no cost is needed; an empty Paid cost is not free success.

Separate three composite-cost responsibilities: IndependentCosts admits only known independent resource pairings; InOrder finishes one part then reselects the next; Either chooses a whole plan once. Parts retain their full original quantities; moving cards from other zones cannot replenish them. Accepting CostOffer::Optional requires full payment; declining moves nothing and omits its benefit. Already-declared activation boxes and boxes used by another effect retain their own cost contexts rather than becoming universally mandatory. [Costs](../../crates/engine-core/src/internals/card_def/cost.rs)

After the first part of Then completes, read the board/Applied through a fresh Ctx. Ordinary conditions do not automatically carry forward; the portion covered by By remains payment-dependent. Effect continuation callbacks are not serialized. Engineering step limits fault rather than prove perpetual loops. Fallible work returns Result instead of panicking.

## Selection, under-cards and materials

SelectedUnderCard/SelectedBudgetCard retain actual copy, position and lifecycle. Existence checks differ from the player's choice; never answer with the first matching card number. Show true public stack positions without renumbering filtered candidates. The owner's right to inspect a face-down card does not authorize effects to read it.

Hand/public-trash/face-up-digivolution sum-cap choices share candidates/validation, retaining owner, source, host and real position. Re-find selected references by original physical identity/generation, never a replacement occupant. EX9-057's mixed trash/digivolution choice uses the shared path rather than remaining an old gap.

Show each material copy once with all eligible roles. Matching may reassign roles, but each copy fills at most one slot. Each authorized wildcard substitutes one slot; do not impose one global wildcard use or pretend identical copies have different card numbers. Two BT10-111 copies are an A− application of Q2040/2041. Partition first proves a complete distinct assignment, then lists only choices that can still complete it, avoiding greedy consumption of a dual-color card. [Materials](../../crates/engine-core/src/internals/decision/materials.rs)

Complete material search prunes interchangeable branches only at the same depth; later depths may still use another copy. Different eligibility, wildcard/limit or external-conflict behavior cannot be merged. Price/legality estimates share real preparation/payment models but revalidate after Would/board changes. A displayed quote is not a promise of final payment. Do not reimplement rules/candidates in the frontend.

Only actual play questions use declarations such as for_play for assembly_notes, explicitly identifying player/from/role. Distinguish mixed play/use, another player and same-number cards in different zones. Advisories are not ordinary-play rejection conditions; hidden candidates cannot receive premature public hints. Inspector likewise needs explicit own-hand context, not just a card number. [ctx](../../crates/engine-core/src/internals/ctx.rs)

## Revelation, face-down placement and acquired effects

RevealBatch owns its batch until closure; taking one card does not renumber remaining ordinals. Typed routes identify each use and remainder destination rather than returning ownerless CardId lists. Order every real destination before moving cards. Close even an empty deck/fully consumed batch without residual locks. BT12-080/BT14-056/ST13-16 require actual top/bottom-return questions; consolidating sequences must not lose ST12-15/BT21-097/BT25-098's later Option placement. [owned_reveal](../../crates/engine-core/src/internals/sim/owned_reveal.rs)

Face-down DeckTop/Hand/Trash/SecurityTop placement uses shared FacedownSource, including breeding hosts. Training suspends itself before placing the deck top face down. To activate the just-placed card's OnPlay, retain its exact slot rather than scanning the whole stack for the first eligible card. Assembly name differences and under-card color/distinct-color counts share existing readers.

Acquisition/absorption/granting separately retain donor, absorber, grant box and recipient qualification. Wording determines Upper/Main/AllTurns scope; possessing an effect differs from being able to activate it now. An acquired Digi-Burst uses that box's typed cost, not another box's icon. Security/Link/DUAL Option/Rule boxes are not Upper effects. Revalidate changed roles, departed donors and recipient eligibility. Never retroactively trigger events missed before acquisition or globally deduplicate independent copies by donor. [Acquisition](../../crates/engine-core/src/internals/card_def/acquisition.rs), [acquisition rules](../rulings/continuous-and-loops.md)

## Digivolution axes and per-face data

Effect digivolution obtains its mode through source-bound EvolutionRef, not by constructing sealed RequirementMode. Payment, conditions and LineScope are distinct: IgnoreLevel skips only level; SourceTreatedAs changes this match without mutating the board; ignore still checks ownership and prohibitions. Revalidate the original selected route after Would and before payment. line_cost_cap reads the route's original cost, not adjusted actual payment. Keep existing per-entry route scope; borrowing another effect's granted route remains unresolved. [Evolution rules](../rulings/evolution-and-movement.md)

SpiritEvolution uses TamerEvolutionMethod to distinguish Requirement/TreatAsDigimon, not the retired boolean shape. Swapping named DNA slots also swaps their conditions. DnaCardReq::InText uses sealed tokens. AssemblySlot::level's treated material level applies only to its specified result: EX9-062 is Lv.4 for Kimeramon but remains Lv.5 for other results.

DualSide stores the Option face's name/colors/use_cost. DUAL play_cost is None; never fill it from use_cost. Loose zone cards may read the Option face, while field FieldCard remains a Digimon under §4-6-3. OptionUseSource::UnderInstance is not Tamer-only. Counter/Main boxes, breeding authorization and actual use-color conditions are evaluated separately. Update source fields through the formal data flow, not guessed fallbacks in card code.

## Test guarantees

Behavior tests use public Engine operations and actual facts, failures and restoration. A card in the final zone does not prove an earlier step ran. Verify persistent effects through committed survival/deletion/blocking or chosen sacrifices: disabling the entry must fail the same assertion, not merely change a modifier read or trace.

Trace UNIV lists printed persistent entries; MOD records actual contributions in committed operations. Sibling entries, idle reads, probes and uncommitted drafts cannot claim coverage. Check handler/field/box/mod through the [coverage script](../../scripts/engine-coverage.py). Source and catalog validation still do not prove arbitrary card code perfectly matches wording; source qualification and rules review remain mandatory. [Development acceptance](../development.md)

### Prompt and query source fragments

[Prompt fragments](../../crates/engine-core/src/internals/decision/prompt_catalog/) and [query fragments](../../crates/engine-core/src/internals/card_query_catalog/) each have an `order.txt` listing `.inc` filenames line by line. The extension denotes included text, not another language. Each fragment holds one or more complete original per-card declarations in the existing Rust macro syntax. Search the card module/key to locate it. Modify the containing fragment for an existing card; update the list when adding one. List order also determines handle audit-slice order; never independently sort by filename or set.

The build reads both lists with the [same assembler](../../crates/engine-core/build_support/catalog.rs), concatenating raw source into one macro invocation each. Original module macros still construct static handles/audit records. Entry points, private constructors, four-language content, query bindings and player order remain unchanged. Reject empty/invalid names, symlinks, missing files, duplicates and unlisted fragments. Text must be UTF-8/LF with a trailing newline. These are source-format/syntax checks, not declaration reformatting; do not run rustfmt on incomplete `.inc` files. Expansion occurs in `OUT_DIR`, so avoid source-position-dependent `file!`/`line!`/`column!` and relative include paths. Design an explicit source if such information is needed.

The build first checks each complete declaration with the original macro matcher, directing syntax errors to its fragment. Later type/name errors may still point at generated `prompts_catalog_data.rs`/`queries_catalog_data.rs` in `OUT_DIR`; use the adjacent mapping from that same build:

```bash
python3 scripts/catalog-source.py /absolute/OUT_DIR/prompts_catalog_data.rs 123
```

Output identifies a repository-relative file and line. Generated files/`.sources.tsv` belong to that build only: do not edit or commit them, and use new error positions after rebuilding. Lists, directories and fragments all trigger rebuild tracking. [Assembly tests](../../scripts/test-catalog-assembly.py) check exact text, error location, missing-fragment rejection, real Cargo rebuilding and isolation.
