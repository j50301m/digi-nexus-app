# engine-core — architecture and state contracts

This is the current engine maintenance entry, not the complete official rules or a guarantee that every interaction is defect-free. See [rulings](rulings/README.md) for rule evidence and [card data](card-data.md) for formal wording/corpora.

| Task | Entry point |
| --- | --- |
| Author cards, select capabilities, pay, digivolve and test | [Card authoring](engine/authoring.md) |
| Find phase, attack, play, zone, duration and event entry points | [Execution mechanisms](engine/mechanisms.md) |
| Find subsystem/HTTP/WS/replay ownership | [Architecture](architecture.md) |
| Find unresolved rules | [Rules questions](rules-questions.md) |

## Execution, pauses and saves

[Engine](../crates/engine-core/src/internals/engine.rs) is a pausable replay machine. Each act/resume runs on a draft of committed Game, replaying the in-flight action and answer sequence through [Sim](../crates/engine-core/src/internals/sim/mod.rs). It pauses for the next missing answer and commits only a complete step. Effects read restricted context and return Outcome/Op without directly mutating the board. Game/Continuation store no function pointers; RNG state travels with Game.

Continuation stores committed Game, the in-flight Action, answers and required opening state. Ordinary pauses are not engine faults. Invalid answers retain the original question and truncate the unconsumed tail for correction. Automatic answers use shared validation without consuming player answers. [Decision gateway](../crates/engine-core/src/internals/decision/gateway.rs)

Game.result is the sole terminal result: None ongoing, Win victory, Draw draw. winner only projects a winner and cannot determine whether the game ended. Budget exhaustion or inability to complete required reads returns EngineFault, discarding unfinished work while preserving the last legal committed board. A resource limit is neither a perpetual-loop proof nor permission to commit partial resolution. [Continuous effects and loops](rulings/continuous-and-loops.md)

Same-version snapshot/restore/replay preserves exact copies/state. Drain active games before an engine-version cutover; universal migration of live continuations/unfinished tapes is not provided. Local serde compatibility does not prove different rule programs or event cursors can resume the same match. Old aggregate OPT cannot identify which copy used its effect, so never guess by clearing it. Completed replays freeze materialized data rather than rerunning later card code to rewrite history. [live-match replay](../crates/live-match/src/replay.rs)

## Card and state ownership

Registry holds immutable static CardDef values; per-game state belongs to Game/Instance, without cloning/mutating definitions. CardId is the printed number, Cid identifies the physical card, CardRefId adds rules generation, and Iid identifies a whole field stack. Ordinary within-zone reordering preserves identity; cross-zone/DNA movement follows its own lifecycle rules. The same printed number does not revive an old reference. [card_instance](../crates/engine-core/src/internals/card_instance.rs)

state/game privately owns card containers. Field stacks contain ordered StackCard values with face_down, not a parallel list of face-down digivolution cards. Movement, reordering, arrivals and pending anchors use shared ownership rather than another freely mutable container. A face-down field card is not a maintainable settled entity state; breeding/battle rule cleanup remains distinct under the rules.

Controlled entry points create CardPlay, CardPlacement, successful-payment and selection references. Card code cannot forge, rewrite or independently deserialize success receipts. Only complete Game restore restores corresponding event history. Buff installation consumes PreparedBuff; maintenance can update duration/remove only through established operations. [Play entry](../crates/engine-core/src/internals/sim/play/entry.rs), [buffs](../crates/engine-core/src/internals/sim/buffs.rs)

Card code uses sealed identity interfaces and cannot make gameplay decisions from internal numeric IDs. External numbers and existing serialized representations retain their own compatibility contracts. Cycle certificates establish equivalence only through provable reference/birth propagation. Display metadata is not an implicit rules input to card code.

## Controlled reads, probes and completed prefixes

A card receives a read-only effect context. Deck and Digi-Egg queries expose
counts. A private inspection or Security effect can act on its exact source
copy in the current processing. The engine checks that the permission and card
lifetime still apply before moving it. Choice previews respect the answering
player's knowledge, and returns of face-down digivolution cards expose their
movement without a printed name.

Board/Reader/FieldCard share budgets, memoization and observers. Card code cannot obtain raw Game or rebuild FULL reads to bypass limits. Continuous effects evaluate in the same controlled fold; production PersistentApply uses sealed fixed/conditional/counted grants. Fixture callbacks returning arbitrary modifier vectors are not production interfaces. Legal BattleMod/SecurityMod scalar callbacks serve a separate purpose. [Persistent effects](../crates/engine-core/src/internals/card_def/persistent.rs)

Unknown is not false, legal or immune. Execution must consume stop signals before using a result. Nested reads retain observations; changing observer clears memoization, and unknown is never cached as a definite answer. Each actual candidate uses a fresh observer; advisory probes retain one observation lifetime. Only proven Dead may be skipped/marked under that question's contract. Unknown preserves choice but does not replace actual activation, usage-limit or payment legality. [effect_probe](../crates/engine-core/src/internals/sim/effect_probe.rs)

Probe rollback boundaries follow completion, not a query function privately choosing an owner:

- Ordinary capture/read reports the query; the caller owns the apply frame. Passing an observer alone does not prove the stop was checked.
- atomic_step wraps mutations without synchronous child effects. Choices, payment children and Would windows complete first. Unknown rolls back only unfinished work, preserving earlier completed prefixes and legally delivered information.
- A completed non-Option entry or DNA merge cannot be undone because a later read is unknown. Unfinished Link payment/attachment can roll back within its frame. Xros assembly snapshots occur after Would and cannot undo completed Would processing.
- Multiple tokens within one op roll back board, allocator and events together, without losing memory from a previous op. Security-effect trashing may execute synchronous children, so the whole leaf is not one freely reversible region.
- A real NeedDecision is not a hidden stop. Source reservations stay in flight across real pauses. Return only sources newly reserved by this question's probe and interrupted by unknown. Sources retain an owner throughout preparation rather than disappearing in local variables.

These are software/probe contracts. Synthetic counterexamples are not proof of a leak reachable by a formal deck or safety for the whole pool. Sources: [Sim readers](../crates/engine-core/src/internals/sim/mod.rs), [reservations](../crates/engine-core/src/internals/sim/zone_exit.rs).

## Events, eligibility and sources

CardAtEvent preserves event-time facts. Separate AtTrigger from AtActivation; source, granter, printed donor, acting host, effect type and Cause have different roles. Deletion, departure, suspension, placement and Option use capture at their own timings, never uniformly rereading printed data from the final card number. Keyword/end-of-turn/scheduled sources survive their required interval; departed sources do not create ghost triggers. [Events](rulings/events-and-pending.md)

Declare simultaneous batches as complete sets, capturing facts/moving at the correct shared boundary. Actual results retain each member's success/failure. One trigger for simultaneous satisfaction differs from each card's own trigger. EffectBox shares usage across timings. used_once records exact EffectOrigin/printed-source/box identity, including Card/Absorbed/Granted/BoardGrant; do not regress to a mixed iid/card-number/index model.

Activated and pending effects have different lifecycles. RunSite locates the original copy; departure inherited effects attach to the original top card. Within-zone reorder remaps anchors; cross-zone movement does not reconnect them. Security sources still require a face-up card with the effect. Physical location alone does not authorize activation. [ADR-0009](architecture.md#architecture-decisions)

## Visibility, presentation and replays

player_view/legal_actions are shared board-read projections. Opponent hands/decks/security/face-down under-cards expose only authorized data. Omniscient projection is limited to completed-replay materialization, not a live full-information bypass. EventLog stores public facts and typed PrivateEvent values, projecting ClientEvent from Seat/Public/FinishedReplay viewpoints. Unauthorized viewers see counts while retaining consistent event slots. [event_log](../crates/engine-core/src/internals/event_log.rs)

`PlayerSideView.hand_count` records the physical hand total, including reserved declarations and owned hand reveals. `hand.Owned` contains only selectable slots; UI action indices, hand sorting and arrival indices still address that list. Public `declared_cards` retain disclosed identities and source-zone labels through pauses, storage and reconnects, with display metadata collected for both seats. Reservation does not itself disclose an identity. Placement or return removes the reservation through the existing zone lifecycle.

`trash_count` likewise retains the original-zone total during a declaration; `trash` still contains only referenceable slots. An empty selectable trash list is not an inspection target, even when its reserved card still contributes to the badge. The public declaration has its own card-inspection control.

`CardDeclared` records the public card name and original area before placement, including declarations later cancelled by reactions. It uses the same disclosure permission as the snapshot; private reservations emit nothing. Log enrichment retains the name after the declaration disappears. This informational event adds no movement/spotlight cue and does not turn an otherwise ineffective BOT action into processing progress.

Older frozen views omit these fields: readers use their recorded hand representation for the count and leave declarations absent, preserving the serialized board and its hash. Old two-element reservation receipts remain readable without guessing a card identity. New receipts include disclosure data; an older binary cannot read those extended receipts. This is local data compatibility, not permission to resume active matches under arbitrary engine versions.

Server LogEntry/bus records are not sent directly to players. HTTP, bot, socket and reconnect flows first project VisibleLogEntry, then enrich authorized card data. Pending intent is hidden even from nonchoosers; simultaneous mulligan has its own shared-visibility contract. Private inspection differs from public revelation; the chooser receives the full inspection scope. Historical public card numbers do not authorize access to current hidden copies.

Each action replay rebuilds known slots from legal disclosure. Shared movement forwards that copy's KnownIdentity; shuffling clears positional knowledge. This is not a separate arbitrary cross-action knowledge store. New legal information invalidates only that recipient's unfinished batch declines. Event output itself is not authorized disclosure. [Information](../crates/engine-core/src/internals/decision/information.rs)

Presented and authoritative boards are separate. Stable BoardFrame points provide within-step boards rather than a snapshot for every event. in_flight_events retains authorized pending history for seat changes/reconnects; events remains incremental animation. Hotseat caches are viewer-specific. Bot presentation uses sequential steps then a final snapshot; concession/disconnect losses clear pending presentation. [ADR-0001](architecture.md#architecture-decisions)

## Coverage

Formal registry/card files and source manifests own the frozen included population. Delivering every card in one batch does not prove every new official card or all interactions. [engine-coverage](../scripts/engine-coverage.py) checks handler/field/box/persistent execution dimensions. Traces prove execution/reads, not board-behavior assertions.

## Development data and TSV consumers


`data/` contains active card-text inputs and their validation metadata; see the
[current input contract](../crates/engine-core/data/text-sources/README.md).
Historical raw captures and process reports are not needed by the current checks.

The engine's temporary exception lists are retired. The [coverage gate](../scripts/engine-coverage.py)
requires every registered handler, engine-read field, printed effect box and
persistent entry to be exercised. There is no exception-file reader or waiver
argument; a missing dimension fails normal acceptance. `--census` is explicitly
report-only and is not used by the acceptance command.

The [prompt guards](../crates/engine-core/src/cards/mod.rs) validate all authored
prompts without per-card exemptions. Tokens use their existing verified creator
text bindings. Alternate self-name punctuation must appear verbatim on that
card's printed face. An explicit `[name] trait` phrase is distinguished from a
self-name reference. All of these rules have positive and negative controls.

Generated source maps:

- Generated `*.sources.tsv` under Cargo output: [catalog assembly](../crates/engine-core/build_support/catalog.rs)
  emits source-line mappings; [catalog-source.py](../scripts/catalog-source.py)
  reads them to locate errors, and [assembly tests](../scripts/test-catalog-assembly.py)
  validate them. They are build output, not tracked source data.
- `trace.tsv` in [coverage-tool tests](../scripts/test-engine-coverage.py)
  are temporary fixtures created and removed by the test harness.
