# Mechanisms and execution boundaries

[Engine architecture](../engine-core.md) · [Card authoring](authoring.md) · [Rules and evidence](../rulings/README.md)

Find owners here by responsibility rather than maintaining a per-change caller census. [op.rs](../../crates/engine-core/src/internals/op.rs), [decision](../../crates/engine-core/src/internals/decision/mod.rs) and [Sim](../../crates/engine-core/src/internals/sim/mod.rs) define complete types/payloads. Ruling manuals own rule propositions and the qualifications of project inferences.

## Phases, actions and rules checks

One state machine drives Unsuspend→Draw→Breeding→Main→EndOfTurn. Ordinary actions, DigiXros/Assembly, digivolution/DNA/Burst/AppFusion, Option/Link, main effects, attacks and Pass/phase advancement have legal declaration entry points. Terminal GameResult provides no later legal actions or automatic new turns.

Then/By within an effect does not insert rules checks. Process rules after the effect completes and before the next pending effect. Handle this pass's violations together and leave newly created violations for the next pass. An engineering safeguard cannot declare Draw. If memory returns to the turn player and delays turn end, do not clear durations and then restore them. Expiry/retained processing is separate from actual handover. [Turn](../../crates/engine-core/src/internals/sim/turn.rs), [pending_processing](../../crates/engine-core/src/internals/sim/pending_processing.rs), [timing](../rulings/events-and-pending.md)

Counter, Blocker and pending-effect answers all pass through the shared legality gateway. An invalid answer does not advance the question. The question declaration defines optional decline values and required answers; zero/false does not imply the whole effect may be skipped.

## Attacks, blocking and security battles

Separate attack declaration, counter, blocking, successful-attack confirmation, security checks and end timing. Multiple attacks cannot reuse stale target indices. Prohibitions override additional attack permission. Target redirection still checks locks and that the attacker remains in the battle area. Independent operations may see prior results, but a single batch must not introduce continuous-effect/rules boundaries midway.

End-of-turn Blitz/Engage/Overclock retain the played-this-turn restriction; only Vortex has an explicit exception. Engage currently uses END_OF_TURN, not Vortex's unrestricted combination. An already-suspended Digimon can attack through Overclock. A preceding cost may be paid when legally fulfillable, followed by another attack-legality check. Alliance/Raid share pending sets with other attack-declaration triggers, preserving each copy's source; later acquisition does not retroactively trigger.

Piercing first becomes pending with attack identity and rechecks the ability before activation. Once it activates, established security checks are not canceled by losing Piercing afterward; security-attack count remains a current read (EX8-045 Q3931/3932). Security checks occur individually; one effect trashing N security cards is one batch. Do not merge their event semantics.

Battle DP bonuses apply only during comparison. Security Digimon DP uses SecurityMod/duration modifiers rather than a field iid. Missing DP differs from 0. ClientEvent::DpChanged.to may be null, meaning no DP, not zero. Shared sources: [attack](../../crates/engine-core/src/internals/sim/attack.rs), [state](../../crates/engine-core/src/internals/state.rs).

## Effects, protection and simultaneous batches

| Processing family | Distinctions to preserve |
| --- | --- |
| Draw/GainMemory/data rewrites/modifiers | Actual quantities and absence; additions, rewrites and arithmetic are distinct. A request is not proof of success. |
| Delete/Return/place under another card/whole-stack movement | Shared Would, protection, actual departure and original-under-card rule cleanup; low-level physical take is not departure semantics. |
| Suspend/Unsuspend | Apply the entire batch's orientation changes before capturing effective facts. Rules unsuspending in the unsuspend phase does not apply effect immunity. |
| DeDigivolve/top-bottom digivolution positions/selected under-cards/MoveStackTop | Top peeling, positional windows, selected under-cards and moving one top card differ. Card protection, whole-host immunity and redirection follow actual objects. |
| Hand/Deck/Trash/Security/Under/Link movement | Actual copy/source rights; requested destination, rule redirection and a zone increase are different facts. |
| GrantEffect/buff/timed aura/field restriction | Sources, recipient scope, immunity dormancy, expiry and later arrivals. Successful installation does not prove current effect. |
| EffectPlay/EffectDigivolve/OptionUse | Share preparation/payment/entry with normal declarations; separately assess printed types, per-face data and rules actions. |
| Reveal/Inspect/routing/return | Temporary ownership versus actual zone crossing, public versus private access, batch closure, original ordinals and complete remainder destinations. |

protection::plan classifies all cases; checkpoint yields executable work or rejection. Shared funnels own checks also needed outside the dispatcher. Do not reimplement conditional protection per card. Ordinary immune effect targets remain selectable; optional costs separately require fulfillability. [Protection](../../crates/engine-core/src/internals/sim/protection.rs), [rule boundaries](../rulings/protection-and-sources.md)

Simultaneous declares the complete domain set, processes immediate effects together, captures facts at the correct time and publishes actual successful members. Applied.members distinguishes success/failure; partial results cannot satisfy a fixed batch cost. Each copy's own trigger differs from one observation of a shared condition. Replacement does not insert replacement; the original cause's single immediate opportunity and no retroactive triggering for new sources follow shared cause lifecycle, not rescanning to a budget limit.

## Play, materials and price

PlayOrigin fixes Normal/Effect/Decode and source before preparation. The sole controlled writer creates successful CardPlay with actual entered facts/material fulfillment counts. Borrowed OnPlay is not actual play; failure/IID exhaustion cannot create success events. Nested Would retains its own source/materials. For a batch, all members exist before common fact capture/observer scanning; a new member's lock cannot retroactively forbid an already-permitted member of that batch.

Breeding effect play shares preparation/payment/entry/cause but does not emit ordinary Played/CardsPlayed/OnPlay observation. Do not fall back to a second entry implementation. Assembly requires a complete combination and may be explicitly unused; insufficiency creates no empty picker and does not block otherwise legal normal play. Materials moved by another Would cannot silently leave a half-paid set.

Separate assigned prices, free play, ordinary discounts, reduction prohibitions and special prices. Estimates/actual payment share a model but reread after timing changes. Fulfillment counts actual completed placement, not simply the number left underneath; a token leaving the game by rule can still have completed placement. Synthetic registry controls cover this interaction without claiming a direct real-card precedent for every combination. [Play](../../crates/engine-core/src/internals/sim/play/), [assembly](../../crates/engine-core/src/internals/sim/assembly.rs), [material contract](authoring.md)

## Card ordering and owned reveal

Complete source-copy, actual-destination and all-ordering choices before batch movement. Different players/zones do not turn the batch into independent timings. Invalid, prevented or out-of-game cards do not create sortable entities. Same-zone reordering preserves generation, facing, known information and anchors rather than simulating departure/return.

A revealed batch owns copies until routing/remainders finish; empty batches also close. Original ordinals remain fixed. Role exclusivity and grouped refusal rights follow real legality: total min=0 or a single candidate does not alone authorize automatic answers. A mandatory grouped choice is wholly skippable only if every group admits empty selection. ST17-11 Q837 still requires adding as many eligible cards as possible.

Short wording retains source/owner/destination/payment role, conditions and refusal rights. Disabled reasons are visible and sources appear in accessible names. Final legal placement differs from original reveal order. Manual ordering is on by default; automatic ordering still uses answers/replay rather than unrecorded engine answers. [placement_order](../../crates/engine-core/src/internals/sim/placement_order.rs), [owned_reveal](../../crates/engine-core/src/internals/sim/owned_reveal.rs), [zones](../rulings/zones-and-visibility.md)

## Breeding-area effective information and execution

`find_instance`/`live_top` remain battle-area-only. Explicit breeding workflows use `find_field_instance`/`live_field_top` to read the same `FieldCard`. Continuous evaluation filters source `ActiveAt` and recipient zone; breeding self-effects may apply, while ordinary battle auras cannot cross that boundary.
Breeding digivolution shares `emit_digivolved` facts but queues only breeding-specific self effects. `MoveBreedingInstanceToBattle` names an instance and shares breeding-phase legality/movement. Movement requires DP, including 0, preserves orientation/permanent identity and ends old pending effects.
Breeding effect deletion and trashing are distinct, both checking self-protection/actual results. Rules trashing of non-Digimon in breeding retains the effect-placement exception. Breeding DP 0 is not battle-area DP-0 deletion. Display shares effective DP/modifiers; the frontend identifies breeding cards by their zone.

## Digivolution cards as choices and costs

`Board::digivolution_trash_positions` shares the current modifier-read budget and returns actual trashable positions. Payment prechecks and resolution protection use the same judgment. Optional payment choices cannot include protected cards (current §15-7-4); ordinary trash effects may select them and then fail (§15-15-5). Pickers mark unpayable candidates with `untrashable_options`, and the server rejects that answer too. Positional costs declare a window over the whole stack without replenishment from outside. Validate `Declared` using actual payment after replacement.

`pick_budget_cards_prompt` combines own hand, public trash and face-up digivolution cards into a printed-play-cost/count choice. `ChooseCardsSumCapped` retains each card's owner, source, host/real position and shared bounds. The picker issues `SelectedBudgetCard`; play re-finds original identity/lifecycle without substituting another same-number card. Single-zone choices and `choose_under_cards_sum_capped_play_cost_prompt` share candidates/validation. BT26-081, BT24-078, EX8-064 and EX8-029 use this path; EX9-057 retains mixed trash/digivolution return-to-egg handling.

## Global duration restrictions and field effects

`TimedAura` reads current level, digivolution cards, traits, colors, keywords and suspension. Later arrivals qualify and ineligible recipients stop receiving it. DP/keyword/restriction grants and granted triggers share complete recipient conditions; `requires_keyword` is also read during trigger collection/pending revalidation. Keyword dependencies use existing `ReadDepth` at the next layer; the static layer does not activate keyword-dependent auras. There is no increased depth or second evaluator. Tamers treated as Digimon share qualification during evolution (EX3-053 Q3422); immunity still follows effect sources. `TimedFieldRestriction` covers global restrictions including Tamers. `FieldRecipient` distinguishes all Digimon/Tamers from Tamers only, reading current identity, side and immunity, including later arrivals; LM-010 is a formal Tamer-scope consumer. `NextUnsuspendPhaseLock` targets the next unsuspend phase, not a whole-turn prohibition. Immediate opening handover consumes it; delayed turn end retains it until that original phase executes.

`PlayerView.field_effects` projects existing duration state: affected side, conditions, contents, source-effect references and expiry. It does not depend on current recipients or historical logs. Delivery also collects source/grant cards. The top-right field-effects view and battle log share a floating window with toggled expansion.

## Entity-specific lasting effects and scheduled processing

`InstanceView.lasting_effects` directly projects Buff, Installed, targeted recipient restrictions and scheduled/pending state, distinguishing active, inactive and awaiting processing. Modifier attribution follows the exact source contribution from the same fold; immunity/dormancy cannot be inferred from equal-valued effects or logs. A one-shot schedule remains inspectable after entering pending. Pair repeated schedules and already-queued items individually to avoid duplicate display.

At application, retain wording source, actual effect user, controller, formal box and grant history. Acquisition/Link/inherited roles remain explicit; a departing source does not retarget the current top card. Display metadata is not given to CardProgram or cycle proofs. Old records missing a source/controller retain unknown values. Details, hover and decision Inspectors share sources and authoritative deadlines. Scheduled work says when it resolves; duration restrictions say until when they last. [Source projection](../../crates/engine-core/src/internals/view.rs)

## Attack declaration and redirection

`AttackUnsuspendedScope::{Any, NoDigivolutionCards, LevelAtMost(u8)}` reads current target state through the same `may_attack_unsuspended`. EX1-061's source name is checked by `PersistentCtx`; matching friendly keywords use `Scope::YourMatching`.

`OnlyAttackSuspended` makes `attack_legal` reject both players and unsuspended Digimon, taking precedence over declaration permissions including Execute and retaining source/immunity filtering. EX8-016/EX11-011 Q3878–Q3880/Q5797–Q5799 permit Raid redirection after declaration. Every redirection still uses `attack_target_locked`: a target lock or an attacker that left the battle area (§11-2-7-4) prevents it.

## Blitz processing and declaration source

`Op::Blitz` checks at resolution that the opponent has at least 1 memory, then uses the ordinary optional-attack target/resolution flow. `AttackFlags.by_blitz` is explicit in candidates/declaration. BT5-017's `BlitzAttackUnsuspended` applies only to that declaration; attack prohibitions and suspended-only restrictions still take precedence. Returning memory to 0 after declaration does not cancel the attack. Possessing Blitz neither delays the turn nor creates an ordinary attack window.

`CardDef.blitz_effects` identifies registrations containing Blitz. Possession checks share printed, inherited, granted, copied and dormant-effect handling, separately from whether Blitz can execute. Declaration `by_blitz` defaults false for old records. Four-language prompts/logs identify Blitz and retain existing skip entry points. Conditional permission does not add a separate persistent-view label.

## DUAL costs and persistent-effect coverage

DUAL `play_cost` is `None`; `DualSide::use_cost` is only for Option use. Play-cost comparisons must not treat DUAL as zero or its use cost. Play prohibitions still use `cant_be_played_to_the_field`.

Normal declaration and effect use share Option payment preparation. Declaration affordability/required reductions under §1-3-11 use existing payment exploration. Under §9-1-8, inability to pay returns the declared card while retaining already-executed processing. A card's own would-be-used effect declares `incoming_option_use`/`staged_incoming_option_use`; only explicitly hand-scoped effects use `HandTiming::WouldBeUsed`, without inference from raw text. `OptionUseFacts` captures card cost after Would and before payment/Main. Board changes during Main do not rewrite the use event. DUAL in security is also subject to Option-category effect blocking but still conducts security battle; its security effect source remains Digimon. P-116, BT26-097 and existing cost-comparison reads use this shared contract.

Trace `UNIV card#pN` lists every `CardDef::persistent[N]`; `MOD card#pN` records a modifier contributed by that entry's fold during committed Engine operations. Full coverage checks every printed box and persistent entry without exemptions, including cards with handlers. A handler, sibling entry, idle read, uncommitted draft or option probe cannot substitute. Coverage proves a contribution was read, not rules correctness of a board result.

Card tests share `persistent_test_support`, verifying contributions through committed Option use, attacks, security checks, deletion and similar outcomes. DP tests use survival at 1/0 boundaries; keywords use actual blocking, recovery and battle results; substitutes must leave an effect-deletion event for the designated sacrifice. Disable an entry and require the same behavior assertion to fail, rather than substituting trace/static-modifier reads.

Collision's Blocker grants use shared `has_keyword`; cards declare the capability without duplicate aura registrations. `InstanceView` uses the same judgment to show granted Blocker, excluding printed abilities/existing modifiers while respecting Digimon identity and effect immunity.

## Per-face data and restricted material requirements

- `DualSide::{name, colors, use_cost}` stores printed Option-face information. `CardFacts::is_option_card` accepts DUAL in zones; `option_has_color`/`option_color_count`/`option_name_is`/`option_name_contains` use that face. Field `FieldCard` does not expose the DUAL Option face and remains Digimon under §4-6-3. Normal/free effect use shares `option_color_ok`.
- `CardDef::use_requirement` reads FieldCard name/trait/text conditions. `option_color_ok` enumerates own breeding/battle top cards, restricted to Digimon/Tamers (§16-42-3, §3-4-6). Current reads respect zones; battle auras do not contaminate breeding. Ordinary colors and other `color_waiver` conditions remain distinct. Equivalent older area wording uses the same declaration; explicitly Digimon-only cards still need narrower predicates.
- `AssemblySlot::level` and `matches(material, into)` scope a material's `assembly_treat_as` to the designated Assembly result. EX9-062 is additionally Lv.4 for Kimeramon, but Lv.5 for other uses.
- `DnaCardReq::InText` shares `has_in_text`'s sealed token table. `dna_req_ok` swaps both slots and conditions across normal/trash/Blast DNA. BT20-081's right slot requires yellow Lv.6 mentioning Pulsemon.
- Rules-added attributes use `rule_traits`; BT16-102 simultaneously has Vaccine and Free without replacing its printed attribute.

## Link requirements, limits and presentation

`Reader::link_req_for` shares host identity/current-condition checks. Manual `link_plan` is battle-area-only; explicit effects may reach breeding. Rules checks in both zones revalidate identity, level, name and traits. §17-1-3-2-7 restricts the specified host (Digimon), not the Link card's printed type. A Tamer losing its treated-as-Digimon identity trashes its Links but retains itself. A breeding Digimon without DP can still host a legal Link ([Q6480](https://digimoncard.com/rule/)).

The limit defaults to 1, summing effective Link+ abilities through `keyword_abilities`. Ordinary breeding effects and top-card icons buried in digivolution cards do not apply. `LinkReq` describes conditions/cost, not capacity. When linking would exceed capacity under §4-9-5, the owner chooses among existing Links, trashes the incoming-card count simultaneously, then links/emits events. Later invalid conditions/reduced limits under §17 first remove illegal Links, then let the owner select remaining excess. [Link entry](../../crates/engine-core/src/internals/sim/xros_link.rs), [rules cleanup/link_limit](../../crates/engine-core/src/internals/sim/deletion.rs)

`Instance::links` stores linked cards. The table shows a count badge on the main card; clicking opens the list/effects in `CardInspector`, without expanding Link images on the table. [Table](../../web/src/features/battle/InstanceCard.tsx), [Inspector](../../web/src/features/battle/CardInspector.tsx)

## Detach and Link-card payment

`Property::Detach` binds printed trait conditions and enters the shared departure-response window. The host's own effect does not trigger it; battle and other qualifying departure causes can. The player selects and confirms a specific Link card or declines activation; one candidate still permits declining. The common executor trashes that card and prevents departure only after actual complete payment. Link DP/effects, trash observation and pause replay use existing flows.

Detach payment does not guarantee later survival: losing the Link loses its DP/effects, and subsequent rules checks/effects still resolve normally.

## Event causes and placement sources

`SecurityRemoved` retains one player-set notification within a step, with distinct causes for security checks, direct effect trashing and other effect reduction. Later trashing of a checked card is no longer security trashing. Trashing after revelation is only reduction under Q2010. For play from security, Q6240 collects reduction observers after the new card enters.

`UnderPlaced` retains the effect source/controller/type causing placement and actual top-card facts for a card moved from the field. Inherited, granted and DUAL Option sources use shared effect classification without guessing again after source departure or pending-save restore. An original digivolution, hand or trash card cannot impersonate a field top card.

## Shared zone-placement notifications

Game's shared arrival entry creates placement records. Operations, deletion, security effects and retained processing dispatch `Event::CardsPlaced` at their explicit cause boundaries. Simultaneous movement dispatches the full member set once; source is not inferred from final zone length. Normal actions, rules and effect/deletion causes remain distinct. Lifecycle alone creates `CardPlacement`; only complete Game restore may restore it. Card files cannot forge it through deserialization.

Card code can read `from()`/`to()`/`deemed()`/`by_effect()`, `returned_from_trash(player)` and `increases_deck_by(controller)`. Reading card facts requires the original Board/CardReader, respecting known identity, observation budgets and face-down lack of information. Deck increases count actual arrivals from other zones, retaining effect controller for either player's deck. Reveal-pool returns/reordering do not count; draw-then-return does not disappear because net count is zero.

Under §15-1-9/10, a token leaving the game still retains deemed placement at its requested destination, without a recoverable entity or zone-increase trigger. Digi-Egg redirection retains actual egg-deck arrival and deemed original placement. `UnderTamerTrashed`/`AnyUnderTamerTrashed` dispatch self/global observation from the same receipts, covering top, inherited, Link, acquired/granted and eligible off-zone boxes. OR conditions in one box collect once. Residual rules trashing under a departed Tamer is not effect trashing. P-048 is fully implemented: its separate trash-to-deck box observes any card's return to the controller's deck. Its three-card recycling cost and once-per-turn memory gain are separate.

## Whole-stack movement between breeding and battle

`MoveBreedingInstanceToBattle` and `MoveBattleInstanceToBreeding` share field-entity movement/arrival contracts. Preserve iid, physical-card identity, digivolution/stacked cards, Links, orientation, usage history, lasting modifiers and grants. This is not play/digivolution or departure from the entire area, so it does not process Overflow. Reverse movement checks breeding vacancy, Digimon DP presence and restrictions on the actor, rechecking after WouldLeave. Ordinary effects still respect immunity.

Under §4-17 and P-143 Q4250–4258, movement cancels the Digimon's pending activations; grants/modifiers become dormant in breeding and expire normally. Independent scheduled end-of-turn work is not deleted by source movement. A designated entity still in breeding is unaffected by ordinary return/deletion effects. Work retains its schedule before timing, but once due is not postponed until the entity leaves breeding. The unsuspend phase unsuspends breeding cards. An original battle-area skip-unsuspend marker consumes at its designated timing without affecting breeding unsuspension.

## Composite-payment contract

`IndependentCosts::new` accepts only known independent pairings of sealed resource classes. Check all original costs before activation. `CostPlan::InOrder` reselects the next step after actual payment; each part retains its full quantity without replenishment from other movement. `CostPlan::Either` chooses a complete plan in one window, including multiple stored cards and hand-plus-host choices. Both players' trash shares exact-count semantics while battle/Link/trash retain distinct sources. Blind movement from security top does not reveal the face.

`CostOffer::Optional` can wrap existing choices for fixed-count optional payments in triggered effects. Acceptance pays the original full quantity; refusal moves nothing and omits the benefit. Accepting an empty selection cannot replace refusal. Already-declared activation effects still pay conditions under §15-8-4; optional conditions activated by another effect follow §15-15-7-4, rather than making every selected branch mandatory. Both ST16-11 attack boxes, ST16-12's attack box, ST12-12's On Play box and EX5-046's deletion box use this path. Assess other Required entries against their existing zero-selection/refusal or declared-activation contexts. [Costs and activation scope](../rulings/numbers-and-costs.md)

## Arts Digivolve completion and draw facts

Arts Digivolve's replacement destination uses existing `do_digivolve_stack`: stack, draw the rules-sourced digivolution bonus, then queue digivolution triggers. The outer Option completes its destination and queues `OptionUsed` before existing pending processing. Acceptance, refusal and an empty deck share the flow. The bonus is not an effect addition to hand; When Digivolving can select the newly drawn card. Draw records use actual `OpReport` quantities: zero does not claim a draw, and partial draws do not report the requested quantity. Cards use shared Arts Digivolve rather than another draw-source mechanism.

## Effect DNA candidates and physical positions

Normal and effect DNA from hand/trash/mixed sources share complete combinations and execution eligibility, retaining printed extra restrictions, cancellation, printed source-stack order and later revalidation. Field materials identify actual copies through PickLocation, not merely same-number partner labels. Candidates are not guarantees of success at execution. Shared entries: [digivolve](../../crates/engine-core/src/internals/sim/digivolve.rs), [common](../../crates/engine-core/src/cards/common.rs).
