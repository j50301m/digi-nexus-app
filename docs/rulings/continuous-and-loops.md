# Continuous effects and loops

[Evidence grades](README.md); primary local source: [Japanese Ver.4.3](../rules/comprehensive-rules-ja.txt), with the official [rules entry](https://digimoncard.com/rule/). Original verification/adoption dates: 2026-10-01 and 10-06–10-10.

## Onset order and information layers

**A:** §15-8-2-2/3 starts an effect when its condition holds and stops it when it does not; -4 permits overlapping continuous effects; -5 gives prohibitions precedence and otherwise prefers the later onset for contradictory continuous effects. §15-12-1/2 separates information addition/change and continuous-effect priority relative to other effects, not an arbitrary global ordering. Treating a lost-and-regained condition as a new onset is adopted **A−**.

[EX8-016 Q3878](https://digimoncard.com/rule/?card_no=EX8-016) and [EX11-011 Q5797](https://digimoncard.com/rule/?card_no=EX11-011) directly confirm that contrary permission cannot bypass attack restrictions. [BT25-104 Q6503/6506](https://digimoncard.com/rule/?card_no=BT25-104) and [BT13-020 Q5994](https://digimoncard.com/rule/?card_no=BT13-020) establish information layers/restoration after source loss; [BT22-007 Q4864/4865](https://digimoncard.com/rule/?card_no=BT22-007) separates original-DP rewriting from ordinary arithmetic. Q6506's question wording cannot expand BT25-104's formal Your Turn scope.

**A source beginning to apply differs from a recipient later entering its scope.** Q105 and Q4510/4511 support later entrants receiving global effects and immunity switches, not directly restarting source-overwrite history. Preserve real onset history rather than substituting card IDs, scan positions or later entry order.

Per-member internal intermediate states of a simultaneous batch do not restart sources. Payment and formal placement are separate rules boundaries (§3-1-3-3, §7-1-3-2/3, §8-1-3-2/3, §10-1-3-2/3; **A−** application). A declared revealed card counts toward its source-zone count but is not referable as a card there (§15-15-3-1, A). Keep these reads separate.

## Contradictory continuous effects with truly simultaneous onset

No direct official answer establishes a winner/chooser when two non-prohibition contradictory continuous effects truly start simultaneously. §15-4 orders triggers; continuous effects do not trigger under §15-8-2-1. §1-3-5 orders choices already required by rules, not permission to choose a continuous-effect winner.

The original synthetic example and differently named recipients of BT22-007/BT25-104 did not establish a legal real-card board with mutual overwrites on one recipient. This does not block implemented cases with clear chronology or turn compatibility order into an official ruling. Q83/106 concern summed DP changes; Q33/34/39 concern simultaneous trigger order. [Official general Q&A](https://digimoncard.com/rule/)

## Stable reads and history-dependent maintenance

**A, direct cases:** In [EX10-010 Q5202](https://digimoncard.com/rule/?card_no=EX10-010), both already-active BlackWarGreymon ACE stay at 15000 after an external 13000-DP supporter leaves. [EX10-007 Q5013/5026](https://digimoncard.com/rule/?card_no=EX10-007) respectively support post-onset maintenance and stopping when the last support disappears. Do not recompute from printed OFF every time or latch forever. An unsupported new position cannot activate from nothing.

Those concrete cases are settled and do not await renewed owner approval. They do not establish a generic greatest-fixed-point rule. Multiple stable outcomes without direct precedent still need case-by-case verification.

**B, project contract adopted 2026-10-10:** If a dependency required by an actual query has no stable result, EngineFault rolls back uncommitted operations/events/questions and retains the last legal board. Do not choose a six-round answer, one cycle state or a draw. Unrelated cycles do not block a determinable query; finite convergent chains still evaluate. The 5000-DP/Blocker/−2000 oscillation is a synthetic capability test, not claimed reachable by a formal deck.

Built-in DP conditions share budgets/history and preserve missing values. BT18-083/BT18-046 cover only their specified Digimon scopes. Numeric comparison alone cannot include ordinary Tamers; treated-as-Digimon status is evaluated separately. Direct wording: [BT18-083](https://digimoncard.com/cardlist/?card_no=BT18-083&search=true), [BT18-046](https://digimoncard.com/cardlist/?card_no=BT18-046&search=true).

## Acquisition is not unlimited copying

§15-3, §15-8-2 and §16-47 support legal acquisition and independent effects; Rules are not effects. The holder activates the acquired effect; its printed donor is not another field Digimon.

| Source | Direct support and limits |
| --- | --- |
| [BT10-011 Q1941–1943](https://digimoncard.com/rule/?card_no=BT10-011) | Two independent acquisition clauses supply two BT8-008 effects, not one clause repeatedly multiplying itself. |
| [BT12-072 Q2212–2214](https://digimoncard.com/rule/?card_no=BT12-072) | Acquiring subject, acquisition timing and activation by the acquirer after deletion. |
| [EX10-059 Q5166–5169](https://digimoncard.com/rule/?card_no=EX10-059) | The effect must already be held when the event occurs to trigger; acquired protection applies to the acquirer. |
| [継承 Q6934–6943, Q7197](https://digimoncard.com/rule/) | Eligible top source only, excluding lower/Link/Rule boxes. Acquired/native uses are separate; losing an acquired effect invalidates its pending activation. Acquired words do not become printed text. |
| [BT24-102 Q6029/6945](https://digimoncard.com/rule/?card_no=BT24-102) | Activate a genuinely held box with remaining uses, not unlimited newly created copies. |

These are A. Separating host-acquired names from printed under-card identity is an **A−** application of §4-7-7, §3-4-5, §15-13-2 and [BT17-102 Q2901–2903](https://digimoncard.com/rule/?card_no=BT17-102). A host becoming Gammamon does not rename every digivolution card Gammamon.

The finite corpus audit found no formal loop that legally revisits a generic acquisition clause and adds an effect every time. That cannot prove impossibility for all cards forever. Terminating technical A→B→A traversal, retaining legitimate independent copies instead of global deduplication, and proving a perpetual game loop from complete events are separate concerns. A repeated edge alone cannot declare a draw or prohibit a definition.

## Perpetual loops and engineering budgets

**A:** §18-3-1 concerns indefinitely continuing processing that prevents game progress. Under -2 a draw requires neither player being able to stop it. Under -3 capable players declare counts in turn-player/nonturn-player order; execute the smaller count and have that player legally stop. They cannot restart the same loop afterward.

**B, equal-count policy adopted 2026-10-10:** If both can stop and declare equal counts, execute that count, then let the turn player choose a legal stopping method without redeclaration. Decimal counts may have arbitrary length; leading zeros do not change values. This is not an official equal-count precedent, and §1-3-5 alone does not directly answer it.

Loop proofs check complete observable state, ordered facts, resources, RNG, usage caps, physical/lifecycle identity and outer payment/attack context. Equivalent identities correspond only through provable types/propagation; do not ignore growing memory or new cards. Restart-prohibition history cannot be bypassed by cut points, equivalent answers or source-list positions. Hidden player information cannot be used for advance choices.

Engineering iteration/depth/step budgets are not perpetual-loop evidence. A finite 513 repetitions can exceed a 512 cap. Incomplete proofs/budget exhaustion fault rather than committing partial resolution or claiming Draw. GameResult is authoritative; winner only projects a victor. These are separate from derived-information fixed points.

Related sources: [official Ver.4.3](https://digimoncard.com/rule/pdf/general_rule.pdf). [BT3-092 restriction notes](https://digimoncard.com/rule/restriction_card/) only support investigating repeated behavior, not complete deck-loop proof. Four-language results use 平手 / Draw / 引き分け / 平局; the simplified-Chinese general result term is not claimed as a loop-specific precedent.
