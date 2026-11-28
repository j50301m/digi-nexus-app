# Effect processing and actual outcomes

[Evidence grades](README.md). Primary local source: [Ver.4.3 section 15](../rules/comprehensive-rules-ja.txt); original adoption period 2026-08-31–09-28.

## Then and cost scope

Resolve A before choosing B's targets/checking its conditions against the actual remaining board. Do not add an undrawn deck top to hand candidates, a predicted trashed card to trash candidates, or a predicted De-Digivolved top in place of a real result. [ST10-15 Q749](https://world.digimoncard.com/rule/?card_no=ST10-15) permits recovering the card actually trashed here; [BT9-002 Q1795](https://world.digimoncard.com/rule/?card_no=BT9-002) and [BT6-006 Q1401](https://world.digimoncard.com/rule/?card_no=BT6-006) draw before discarding. Timing is A; prohibition of preassembled future candidates is A−.

An ordinary Then does not automatically require prior success or inherit a prior ordinary condition (§15-6-2, [BT17-075 Q2843](https://digimoncard.com/rule/?card_no=BT17-075)). But a By condition covers its dependent part under §15-7-2, which does not happen without payment. Then is not categorically unrelated to preceding work. The official By.Then→By.After example change is wording, not reversal of this rule. [Official revisions](https://digimoncard.com/rule/revised/)

Cards just trashed as cost can become recovery candidates (BT5-079/ST6-13; analogous Q3663 and supporting Q1567, A−). Source DP after placement/Link and lowest DP after De-Digivolve read the actual execution-time board. [RB1-010 Q4085](https://digimoncard.com/rule/?card_no=RB1-010) and [RB1-036 Q4112](https://digimoncard.com/rule/?card_no=RB1-036) directly cover closely matching wording; AD1-007/005 and EX12-017 are adopted applications. [EX5-062 Q3663](https://world.digimoncard.com/rule/?card_no=EX5-062). Event-specific reference timing remains separate; this is not a universal live-read rule.

Current continuations read [Applied](../../crates/engine-core/src/internals/card_def/applied.rs); payment uses typed CostClause/Paid. Ordinary Sequence is ordered, not simultaneous; domain Simultaneous handles simultaneous targets. Empty Prevent cost means no payment needed; empty Paid cost is not free successful payment. Effect continuations do not enter Game; saves retain actions/answers. Engineering step exhaustion faults rather than proving perpetual loops. [Engine](../engine-core.md)

## Optional scope and questions

“May do N” permits declining the entire segment. Acceptance does min(N,legal candidates), without intentionally doing fewer when N exist. Only up to permits free quantity choice. Q2111/general Q31/32 directly support this (A). In “for every two X, may do Y once,” optionality is per processing unit. BT20-101's 0/1/2 choices are an adopted A− application of Q4871 + Q1818, not its own direct answer. [BT11-086](https://digimoncard.com/rule/?card_no=BT11-086), [BT22-015](https://digimoncard.com/rule/?card_no=BT22-015), [BT9-018](https://digimoncard.com/rule/?card_no=BT9-018)

A mandatory trigger may express optional internal processing in one “none = decline / select fully” window. An independent gate still retains its refusal scope. Declining midway does not undo the already-activated whole effect and is not a new activation question. Copy follows actual activation/processing roles, not Bool, zero answers or target existence. [BT16-024 Q2620](https://digimoncard.com/rule/?card_no=BT16-024), §15-1-6, §15-4-1, §15-9-2.

## Suspension and selection eligibility

Ver.4.3 §1-3-3 explicitly permits selecting an already-suspended Digimon for “suspend one,” without counting another suspension. Eligibility differs from actual state transition. Filter by unsuspended only when the wording requires it. Selecting as many as possible under §15-10-2-1 means legal card quantity, not maximizing suspension transitions. [Original Japanese rules](https://digimoncard.com/rule/pdf/general_rule.pdf), [fixed Ver.4.3 sources](../rules/comprehensive-rules-ja.txt)

BT15-054 independently applies its unsuspend prohibition to the selected Digimon/Tamer even if already suspended, rather than requiring Suspend success. This is an **A− application** of §1-3-2/§1-3-3/§15-11-1-3 and complete wording, not direct Q&A for that card. Q2538 only directly confirms selecting as many as possible for each category. Recheck immunity at each operation; immunity gained after suspension can reject the later restriction. [BT15-054](https://digimoncard.com/rule/?card_no=BT15-054), [BT15-049 Q2527](https://digimoncard.com/rule/?card_no=BT15-049)

The same review checked four-language wording/Q&A for BT14-047, BT15-048, BT15-054, BT20-042, BT23-047, BT25-050 and EX5-041. Ordinary suspension questions retain suspended candidates; later processing follows each original clause's independent selection, condition or global restriction. Q4358 directly permits different before/after targets for BT20-042; Q6322 permits either player's Digimon for BT25-050; Q2416 retains BT14-047's DP check at the designated unsuspend phase. These answers do not establish success conditions for unrelated clauses. [BT20-042](https://digimoncard.com/rule/?card_no=BT20-042), [BT25-050](https://digimoncard.com/rule/?card_no=BT25-050), [BT14-047](https://digimoncard.com/rule/?card_no=BT14-047)

Suspension as an optional process-condition cost must still be payable (§15-7-4); an already-suspended card cannot pay it. Explicit “cards suspended by this effect” means actual transitions, unlike BT15-054's selected Digimon/Tamer. BT8-102 Q1782 retains that success scope. BT16-025's When Attacking explicitly requires an unsuspended target. These corrections remove neither cost/success checks nor introduce a save format. [BT8-102](https://digimoncard.com/rule/?card_no=BT8-102), [BT16-025](https://digimoncard.com/rule/?card_no=BT16-025)

## Repetition, fixed targets and quantities

Independent processing rereads the board each time. [BT18-052 Q2982](https://digimoncard.com/rule/?card_no=BT18-052) distinguishes two De-Digivolve 1 operations from one De-Digivolve 2. [EX4-073 Q3521/3522](https://digimoncard.com/rule/?card_no=EX4-073) reselects lowest cost each time, permitting the same still-legal target after successful prevention. §15-10-2-3's ban on duplicate simultaneous selections does not ban repeated single selections.

When wording fixes one target before repeated De-Digivolve, do not change targets in the loop: BT21-060, [BT19-073 Q3134](https://digimoncard.com/rule/?card_no=BT19-073), [BT24-041 Q5628](https://digimoncard.com/rule/?card_no=BT24-041). Processing may continue after a type change; newly acquired immunity between independent repetitions still blocks effects.

Processing according to quantity is not repeated effect activation. Under §4-27-1/3/4, do total A before total B: [EX11-073 Q5947](https://digimoncard.com/rule/?card_no=EX11-073), [BT12-043 Q2173](https://digimoncard.com/rule/?card_no=BT12-043). Explicit 「以下效果を発揮する」 instead selects and fully executes each repetition under §15-15-7-2, as in BT12-041's A− application and [BT8-043 Q1730/1731](https://world.digimoncard.com/rule/?card_no=BT8-043)'s A. Do not prematurely drain ordinary pending effects between them.

## Activating another box inside the current effect

Under §15-15-7-1, finish the child box and its questions before the parent's later portion. BT10-112's placed-card evolution box must not be postponed until after Blitz. When explicitly used as this card's effect, -3 makes this card the acting subject; direct exceptions such as a DUAL Option face retain their own precedents.

**Ver.4.3 §15-15-7-4 and Q5331 (A):** A mandatory outer effect still permits declining an inner optional process condition. The 09-11 old-version interpretation forcing inner payment from outer mandatory status is no longer applicable, not pending. [BT23-060 Q5331](https://world.digimoncard.com/rule/?card_no=BT23-060), [effect_box](../../crates/engine-core/src/internals/sim/effect_box.rs)

## Representative card-specific boundaries

| Card/source | Preserved meaning |
| --- | --- |
| [EX4-060](https://digimoncard.com/rule/?card_no=EX4-060), with Q6031/6032/4296/3501 analogies | Prohibited play still permits the independent Then self-placement in security. Play is not a replacement By cost; A−. |
| [BT19-008 Q3062/3063](https://digimoncard.com/rule/?card_no=BT19-008) | Do not ignore evolution requirements. Save can place under the just-played Tamer. |
| [BT19-062 Q3121–3123](https://digimoncard.com/rule/?card_no=BT19-062) | Trash an eligible field Option mandatorily and attack if able. A second end-of-turn effect may resolve before Counter, but cannot newly declare another attack during an attack. |
| [BT19-077 Q3136](https://digimoncard.com/rule/?card_no=BT19-077) | Do not merge another evolution effect. The current evolution is −2, not a generic next-use discount. Declining a post-payment may remains A− application. |
| [BT19-078](https://digimoncard.com/cards/?card_no=BT19-078&search=true) | Reduce one enemy's DP based on one Mother's source count. Q3137 does not directly answer this DP sentence. |
| [BT19-080 Q3141](https://digimoncard.com/rule/?card_no=BT19-080) | After paying to grant Raid, attack as much as possible without a second refusal. |
| [BT20-077](https://digimoncard.com/cards/?card_no=BT20-077&search=true) | Japanese plays for free with a DP cap based on cards actually trashed by this effect. English omission of without paying does not make it paid play. |
| [BT20-102 Q4417/4418/4725/6018](https://digimoncard.com/rule/?card_no=BT20-102) | May decline the outer effect; acceptance grants Rush then attacks without suspending if possible, even if already suspended. No current attack target does not hide Rush recipients; later inability to attack does not revoke Rush. Independent return does not require prior success. |

Direct wording/Q&A is A; explicitly applied interpretations retain their grades. Do not generalize these cases into mandatory end-of-turn attacks everywhere.
