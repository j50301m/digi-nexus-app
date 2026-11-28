# Frontend design and verification

[Architecture](architecture.md) · [Acceptance checks](development.md#acceptance-scope)

## HUD and a single styling source

Usability/readability precede creativity. The Digital World HUD uses dark consoles, a subtle grid, teal accents, monospaced numbers and small sharp corners. Light mode preserves the same identity. Reserve neon for interaction/emphasis; large surfaces use dark backgrounds and near-white high-contrast text. Muted text is not body text.

`web/src/index.css` owns semantic tokens, base styles and shared classes, importing extracted style partials. Components use meanings such as bg/surface/border/fg/accent/danger/warning rather than copied hex colors, slate scales or another CSS-module token system. Card colors and player/opponent colors have tokens, accompanied by text/icons/shapes rather than color alone.

Use sans for primary UI and mono/tabular-nums for DP, cost, card number, level and memory. Body text is at least 14px and interactive targets at least 40px by 40px; 12px is for short labels/metadata. Use Tailwind spacing, rounded-lg panels/cards and rounded-md controls. Dark mode uses borders/inset glows; soft shadows belong in light mode. Provide hover/active/focus feedback and respect reduced motion.

Static styles are not inline. Supply necessary runtime widths, image URLs and transforms through CSS variables consumed by named classes. Extract styles repeated in three places, complex gradients/grids/animations and semantic structures into shared classes. Prefer semantic/block__element names. Button variants are composable classes, not accidental behavior of `@apply` on custom classes.

Themes use html `data-theme` and localStorage, initially following the system. `useTheme` and the header `SettingsMenu` own switching; do not add page-specific theme controls. Switching changes data-theme only; components do not define their own dark variants.

## Components and usability

Saved decks come only from the current member's database-backed API. The builder
and match pickers share the same read path; no browser deck list, ID map, automatic
upload or offline fallback remains. Query responses and unsaved editor drafts are
memory-only. Guest edits can be exported but are not saved across reloads or login.

One account-scoped provider serializes automatic saves across route changes.
Pending edits survive in-app navigation until saved or retried; account changes
discard that lifetime and prevent subsequent writes with its credentials. A
request already sent can still complete for its original account. Successful
mutations invalidate saved-deck queries. A missing row is never recreated, and an
uncertain create is not automatically repeated: export edits and reload to inspect
the database. Failed reads show retry rather than a browser fallback. Existing
browser-only data and duplicate database rows are not deleted automatically.

Automatic De-Digivolve count and placement order are enabled by default. Their
switches use positive automatic preferences: on selects the maximum legal count
or prefers selection order; off opens the existing manual picker. Legacy manual
preferences are replaced by the automatic defaults as approved by the owner;
subsequent explicit off values persist. Hover details, theme and language remain
unchanged. Presentation locks, text review and rejected/failed automatic answers
still retain their existing manual safeguards.

The card-order switch is labeled “Automatically confirm card order”: enabling it
skips the card-placement ordering question; disabling it allows manual adjustment.
It does not choose the activation order of pending effects. The four-language
label and hint live in the shared locale files.

The header keeps all navigation labels visible. Below 48rem, navigation occupies
a second row while brand and account controls share the first. Long names remain
truncated with their full value in a native title; account-status text wraps
without displacing the brand. Narrow Settings/account popovers anchor to the
whole header, while desktop popovers keep their trigger anchors. The shared
popover hook bounds height using the actual space below the panel on opening,
translated renders and resize, so wrapped status text does not require a fixed
header-height assumption. Resizing keeps an already focused popover control in
view without moving focus outside the panel. Escape restores opener focus;
outside clicks retain their clicked focus. No global overflow mask conceals
off-screen controls.


`components/ui` contains business-independent primitives; `components` contains shared components with cross-feature meaning; `features` owns domain-local components/hooks/types; `lib` contains React-free functions; `hooks` contains cross-domain hooks; pages handle routes/composition only. Reuse TanStack Query, react-router and react-i18next. One locale drives both UI and card display.

Active-match exit actions live in the header Settings menu. Local/AI matches retain
Concede and End battle where eligible; online matches retain Concede only. Replays
and finished matches show neither. Confirmation steps, player-seat selection
and pending/synchronization locks remain owned by the match flow.

Attack-target mode windows use the engine's explicit target mapping and uniform
system labels. Render player and Digimon targets with clear attack actions,
viewer-relative field positions/status and public live DP; never print an instance
id as a requirement or infer one from an authored mode label. Preserve original
answer indices, optional refusal, warnings, inspection and non-attack mode wording.
Attack decisions reuse the ordinary effect-picker shell, instruction, source-card
panel, horizontal option cards and selection-progress/action row. Keep the exact
attack instruction and effect context visible. Player targets use the same option
card primitive with a decorative player symbol. No separate attack layout system
is maintained. For an engine-owned attack window with no explicit effect reference,
the source panel may annotate a recognized keyword explicitly leading the prompt
with the shared glossary reminder. Exact effect references and text-review guards
keep precedence; other prose or printed keywords are not a source identity.
Security-battle context names inspect both participants. The attacker opens its
live instance when available; the revealed security card opens that explicit card
face, never a same-number instance elsewhere. Keep the pending draft and return
focus when closing inspection.

Body contrast is at least 4.5:1, large/bold text 3:1, and hit targets at least 40×40. Use semantic HTML, visible focus, keyboard access, labels, card-name alt text and modal focus trapping. Loading/empty/error states must be understandable, with retry on errors. Align table values in mono, emphasize currently legal actions and de-emphasize secondary information.

Pending-effect and departure-response options identify their actual source iid's viewer-relative zone, lane position and suspension state. Never infer the host from a shared card number or treat a raw iid as a position. If the source is missing/departed, omit its location while retaining wording, source notes and under-card copy coordinates. Selection still sends the original option index; presentation never reorders or merges identically named boxes.

“View battle” preserves unsent selections, repetition counts, groups and order for the same question. It temporarily hides/disables the picker without submitting an answer or paying. Restore the draft and focus on return. Release the focus trap and clear card hover while viewing; keep the return button available. An unfinished long press must not open details or trap focus after its control becomes hidden, inert or removed. The existing ordering component still owns manual/automatic-order preference.

Drafts belong only to the current question/player. [MatchView](../web/src/features/battle/MatchView.tsx) unmounts or rebuilds decisions when a new board object is not yet presented, the viewer is not the chooser, or the question/candidates/constraints/delivery identity changes. Local viewing of the same question preserves the component. Keep the decision wrapper outside the battle column's flex layout so showing or hiding it preserves the available board height. Check chooser authorization before private viewing; hidden markup is not authorization, and no draft cache spans questions or matches.

[groupedPickPolicy](../web/src/lib/groupedPickPolicy.ts) centralizes ChooseGrouped's pure policy. The renderer creates/memoizes it from server constraints; `transition` returns the next assignment and `evaluate` returns progress, option state, reason keys and confirmation eligibility. Prepare matching/combo data only at construction. Matching measures satisfiable demand without reallocating player picks. Answers retain original indices and click order; min_total is a minimum, not a selection cap.

[DecisionModal](../web/src/features/battle/DecisionModal.tsx) still owns drafts, initialization, the Optional shell, translations and card details. Forced preselection initializes only on mount; optional, declinable or explicitly ordered placement remains manual. Declining with null and accepting an empty set are different answers. Policy performs existing UI prechecks only; the engine still approves legality/payment. Do not apply it to other pickers. Pair pure-policy tests with actual renderer/draft-lifecycle tests; helper-derived expected values cannot replace the existing behavioral baseline.

BattleTable, HandFan and MoveLayer jointly handle hand dragging. Actions/costs follow server `legal_actions`/`action_costs`; visual order does not alter engine indices. Distinguish disabled board input from an in-flight resolving request. Local sorting remains possible while presentation catches up; only a real pending request locks sorting. Becoming disabled mid-drag must also prevent action submission.

New declared-card histories retain the frozen card identity rather than resolving a past hand index against the current board. Direct early results can label the action; nested processing stays in the event feed. Only the exact event described by a headline is folded. Public declaration buttons open the existing read-only card inspector, which survives the pending-to-committed log transition; if its original button disappears, closing returns focus to the log header.

Destination pins last until a new state object or request completion. The final release bound is `MATCH_POST_TIMEOUT_MS`, not a short animation duration or a new WebSocket-reply guarantee. Clear pins/timers in layout on a new state, not only a changed nonce. Preserve viewport origin for one consumption by the next applicable ghost; rejection/cancellation clears it and unmount clears timers. Coordinate conversion uses the drag-time scale, read before releasing viewport-resize freezing.

[Drag/drop lifecycle controls](../web/src/features/battle/handDrop.lifecycle.test.tsx) use real sensors, hand components and renderers, replacing only measurements JSDOM lacks. DOM/CSS values after act are not before-paint or pixel evidence; measure position, opacity and native animationend in a browser. Separate full MatchView acceptance from directly supplied table data: successful flight in the latter does not prove the former has no gap. Arrival geometry comes from the verified board queue matching the current move cue and viewer. Blank measurement lanes are invisible, inert and contain no card faces/interactions; they are not another board owner. Arrival anchors read live positions, while source anchors retain departure snapshots. The next move waits for the prior move's released intermediate board. Normal play, security play and breeding movement share this path; never guess a destination without a trusted projection. [Full-screen regressions](../web/src/features/battle/arrival.lifecycle.test.tsx) cover arrivals, retained sources, consecutive departures, seat boundaries and resync.

## Presentation stage ownership

The planner assigns verified resolution stages separately from the board each cue
releases. The runner admits one stage at a time, allowing independent channels
within that stage. Inserted announcements inherit their insertion stage rather
than moving later facts ahead of an opening draw. This ordering spans deliveries.

[Motion facts](../web/src/features/battle/motionState.ts) derive ownership and hand
arrivals from the current cue's verified before/after boards. Only a proven
surviving hand segment receives faces and canonical slot indices; ambiguous gains
retain card backs and the held hand. Sorting does not transfer an airborne mask to
another card. A completed departure stays hidden, and a landed arrival remains
represented, until its stage releases the board. Completed peel facts likewise
persist until release; board tiles, hover and inspection share the same full
instance projection. Unverified intermediate instances are not fabricated.

One attack-line renderer owns the visible path and continuously measures its live
anchors. Pending decisions take over without reviving a superseded transient line.
An effect summary uses provable source/cause relationships; ambiguous same-card
activations retain ordinary logs without an invented per-effect deletion summary.

Local deliveries use Query success revisions, not wall-clock milliseconds.
Operations capture their match/language/account lifetime; queued sends, replies,
bot steps and log continuations cannot update an ended lifetime. Metadata-only
adoption requires unchanged board, stage proof, events and choice constraints,
then refreshes the delivery endpoint without replaying completed work.

Replay keeps canonical recorded boards and hashes. Requested orientation applies
at a stage boundary to the board, motion, cues, verdict, hover and inspection,
without resetting the remaining timeline. Pause finishes the current stage and
holds the next one; an intentional pause is not a watchdog failure. Reduced motion
finishes current visuals without clearing paused future stages. Seek/new replay
invalidates old autoplay waits. Only online controllers opt into backlog catch-up;
normal local/AI and replay playback preserve the full sequence.

Replay player, history and finished-match panels omit repeated sharing notices.
The [deletion and replay policy](development.md#account-deletion-and-recovery-journal)
describes replay access and disclosure.

The owner accepted the integrated presentation lifecycle on 2026-11-26.
Delivery evidence includes the full project and final frontend gates, three
independent reviews, actual local/AI, WebSocket and replay flows, and installed
Chrome checks. Safari Responsive Design Mode remained owner-operated. The
closure records the owner's acceptance, with no separate Safari result recorded.

## Verifying presentation and authoritative state

Inventory callers before changing shared components/tokens/routes/hooks. Operate new and old flows, then complete automated builds, all frontend tests and independent review. Use available browser tools; do not claim operation through a nonexistent Claude-specific Chrome tool. For dragging, verify the actual Action. Completed presentation does not prove materials, stacking or memory are correct; separately inspect authoritative API state.

Compare readable animation sequences before/after: flight size, computed opacity, landing point and contemporaneous target coordinates, target visibility and ghost creation/removal order, per-entity visibility and active/pending cues. Node count does not show what players can see. Background `document.hidden` and timer throttling may suppress animationend; regular long delays may simply be watchdog expiry. Check visibility and renderer behavior before treating a safety timeout as a normal animation measurement. Restore temporary instrumentation/adjustments precisely; never use checkout to erase uncommitted work.

Derive new wait bounds from the awaited renderer's existing safety timeout; a shorter bound must not cut cues off prematurely. New actions need both primary interaction and named fallback, with the primary route verified on an actual board. New `ClientEvent`/`ModifierView` data needs understandable reasons, named cards and four-language copy, exposing hidden information only through legal viewpoints.

## Online synchronization status

An open socket does not imply input eligibility. Reconnecting, synchronizing and synchronization-failure states exist in all four languages. Room/match submissions stay disabled until complete synchronization. Failures use bounded backoff and allow manual retry, including keyboard focus inside open decision/room dialogs. Return to the lobby when synchronization confirms a room no longer exists; keep terminal games on the match page for inspection.

Full snapshots do not animate missed events or wait for old presentation watchdogs. Preserve valid drafts only for the same match, viewer, nonce and question; recreate decisions when questions/candidates/constraints/seats/matches change. Normal deltas retain presentation/board-stream ordering. Do not resend attempted mulligan or automatic-order answers; if the full snapshot still asks the same question, restore manual input. Preserve the second seat's unsent mulligan buffer and submit it once only after synchronization completes and that seat's formal question opens.
