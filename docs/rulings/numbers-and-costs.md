# Numbers, comparisons and payment

[Evidence grades](README.md). Existing adoption dates mainly span 2026-08-23–09-28; official baseline: [Ver.4.3](../rules/comprehensive-rules-ja.txt).

## Absence is not zero

Missing play cost/DP/level is neither zero nor positive/negative infinity. It does not satisfy equality, ordering, extrema or selected-addend conditions for that information. An all-missing set has no extremum; actual zero remains distinct. **Adopted 2026-08-27:**

| Direct source | Supported proposition and boundary |
| --- | --- |
| [ST18-08 Q843](https://digimoncard.com/rule/?card_no=ST18-08), [ST19-08 Q856](https://digimoncard.com/rule/?card_no=ST19-08) | A costless Digi-Egg is not cost 4 or less; A. |
| [BT23-024 Q6025/6026](https://digimoncard.com/rule/?card_no=BT23-024), [EX11-011 Q5796](https://digimoncard.com/rule/?card_no=EX11-011) | No maximum when all costs are absent; A. Symmetric minimum application remains A−. |
| [BT17-051 Q2807](https://world.digimoncard.com/rule/?card_no=BT17-051) | A missing level cannot be a selected level-total addend; A. |
| [EX5-026 Q3589](https://digimoncard.com/rule/?card_no=EX5-026) | Two level-less cards are not the same level; A. |
| [EX6-058 Q3796](https://digimoncard.com/rule/?card_no=EX6-058) | A referenced card without a level cannot determine that many deck cards to trash; A. Extending this to other costless reductions is inference. |

§2-5-3 does not create absent DP through arithmetic. Excluding absent DP/level from extrema applies definitions; not every direction has a card-specific direct answer. Older examples involving Mother D-Reaper, Calumon, tokens and BT18-086 are not a current missing-value inventory. BT18-086 is corrected to actual DP 0, not absent DP.

[CardNumber](../../crates/engine-core/src/internals/card_def/number.rs) preserves missing-value comparisons/arithmetic. Every selected addend must exist; a board-wide sum of existing values explicitly excludes members without that information. A missing referenced cap yields no candidates, never implicit 0 or infinity.

## Four play-cost questions

| Question | Adopted read | Evidence |
| --- | --- | --- |
| One-card threshold, including evolution-source cost requirements | Current effective field cost | [EX10-033 Q5100](https://digimoncard.com/rule/?card_no=EX10-033) reduces 6 by 2 to 4, allowing EX10-028's cost-4-or-less deletion. A for that case; related applications A−. |
| Multi-card total budget | Each member's printed cost | [BT8-105 Q1785](https://world.digimoncard.com/rule/?card_no=BT8-105) is direct, originally A+; generalization is an adopted interpretation. |
| Highest/lowest cost | Current effective cost | Originally B+/derived A− on 2026-08-25. [BT23-024 Q5248](https://digimoncard.com/rule/?card_no=BT23-024) supports reevaluating the maximum without directly testing a cost modifier; [EX4-069 Q3512](https://digimoncard.com/rule/?card_no=EX4-069) only identifies the chooser. |
| What play actually costs/paid | Separate payment axis, without rewriting card cost information | [ST12-03 Q752](https://digimoncard.com/rule/?card_no=ST12-03), Q1785. |

[BT16-060 Q2647/2648](https://world.digimoncard.com/rule/?card_no=BT16-060) floors field cost modifiers at 0, without repricing unspecified zones. [BT13-075 Q2312](https://digimoncard.com/rule/?card_no=BT13-075) confirms crossing the ≥10 restriction after evolution; reverse removal is A−. BT20-101's special evolution-source ≥10 current read is an adopted 2026-08-25 inference, not directly answered by its Q4415/4416.

**BT11-107 qualification: B, awaiting official confirmation.** Hades Force main uses printed values for both budget source and selected cards, analogizing Q1785 while keeping one comparison scale. [Q2134–2137](https://world.digimoncard.com/rule/?card_no=BT11-107) do not directly answer cost modification. Its security box is a separate extrema question using current values. Implementation does not erase this qualification.

## Optional costs: precheck fulfillability, then validate payment

**A:** Ver.4.3 §15-7-3/4 prohibits partial execution of fixed optional process conditions and selection of known-unfulfillable ones. The early inferences allowing deliberately protected costs or attempts when all candidates are protected were withdrawn on 2026-09-28. Ordinary effects can select immune targets (§15-15-5-3); payment eligibility cannot borrow that permission.

Protected sources remain inspectable but cannot be selected as unpayable optional costs. With no known payable candidate, do not ask, attempt movement or invent failure events. Precheck affordability does not guarantee payment after redirection. Fixed N must actually be paid in full; short payment gives no covered benefit. Ordinary effects doing as much as possible differ from fixed By costs.

[BT9-109 Q1923](https://world.digimoncard.com/rule/?card_no=BT9-109) permits declaring eight in a positional “at least seven” window, skipping a protected bottom card and actually trashing seven. [EX2-055 Q3347](https://world.digimoncard.com/rule/?card_no=EX2-055) still requires seven actually payable cards. This is not precedent for paying seven of fixed eight or one of fixed Digi-Burst 2. Eligible face-down digivolution cards can pay costs that do not specify their contents; those costs still require full payment: [EX9-071 Q4833](https://digimoncard.com/rule/?card_no=EX9-071), [EX9-073 Q4842](https://digimoncard.com/rule/?card_no=EX9-073).

Exact(N), All and UpTo have separate meanings; 99 or min(N,available) cannot impersonate a fixed cost. Tactimon redirection may succeed while the original fixed cost remains unpaid. Actual movement is not magically rolled back. Incomplete fixed Digi-Burst emits no successful-use event; BT5-056 does not trigger and BT4-008 does not recover from the residual trash. Q1155/Q1567 plus general-rule application retain original A−, not direct answers for every partial-payment shape. [BT4-008](https://digimoncard.com/rule/?card_no=BT4-008), [BT7-039](https://digimoncard.com/rule/?card_no=BT7-039)

**Counter activation is separate.** Adopted behavior allows choosing Counter to record EffectActivated and consume OPT/the counter opportunity. Without payable cards, do not enter payment-content selection or invent failure events. New fulfillability rules do not imply hiding every unpayable Counter, nor restore actual attempts at unpayable content. Activation counts/opportunities follow §15-14-1-4 and §11-3/Q6850; payment selection separately follows §15-7-4. [Official Q&A](https://digimoncard.com/rule/)

## Costs, benefits, declarations and reductions

§15-7-5 permits paying a **payable** initial cost even if its benefit cannot occur, regardless of public/hidden information (2026-09-07, A). It does not relax the cost. [BT6-068 Q1462](https://digimoncard.com/rule/?card_no=BT6-068), [BT19-069 Q3131](https://digimoncard.com/rule/?card_no=BT19-070). An already-unsuspended entity cannot pay “unsuspend this” as a cost: an A− application of BT2-028/032 and [BT14-054 Q2422](https://digimoncard.com/rule/?card_no=BT14-054). Benefit targets alone do not determine payment legality.

Declarations under §1-3-11-1–4 must be executable/affordable. If an optional reduction cost is necessary for affordability, it cannot later be declined while still underpaying play. [EX8-074 Q4442/4443](https://digimoncard.com/rule/?card_no=EX8-074) permits paying the suspension cost despite a reduction prohibition when full price is affordable, but full price remains payable. Source allowances/material copies cannot count twice as payment. [Evolution/movement](evolution-and-movement.md)

Free means skipping payment, not changing cost information to 0 or removing legal immediate windows. [ST13-08 Q779/781](https://digimoncard.com/rule/?card_no=ST13-08), [BT8-071 Q1755](https://digimoncard.com/rule/?card_no=BT8-071), [BT17-074 Q2840](https://digimoncard.com/rule/?card_no=BT17-074). Free digivolution is neither reduction nor ignored requirements: [ST20-07 Q4451/4452](https://digimoncard.com/rule/?card_no=ST20-07), [BT8-059 Q1740](https://digimoncard.com/rule/?card_no=BT8-059), [BT14-006 Q2372](https://digimoncard.com/rule/?card_no=BT14-006). Tokens may be played under their rules without thereby having printed cost 0.

[EX9-011 Q4753](https://digimoncard.com/rule/?card_no=EX9-011) directly permits paying a discard reduction cost during free play while remaining free (A). Applying it to ST20-12/13 and ST21-12/13 suspension costs is adopted B from 2026-09-24, retaining the direct-precedent gap. Solarmon's play-cost-reduction prohibition does not also prohibit Option-use cost modifiers (A− application of Q752 and §7/9).

## Outcome reporting and engineering definitions

The memory gauge's maximum 10 is a rule. For a requested +3 that adds only 2, actual=2/complete=false is a B engineering definition adopted 2026-09-04, not a claim that §15-7-3 defines memory completeness. Missing candidates differ from prohibited play: [BT22-007 Q4859–4861](https://digimoncard.com/rule/?card_no=BT22-007) permits two when only two exist, not deliberately two when three exist. Prohibited is not nonexistent.

[Applied/resolution](resolution-and-effects.md) defines per-operation/member/destination/payment reports. Payment UX and omitted-question explanations must not invent rules failures. Universal extra logging whenever a question is omitted has not been established across all entry points; see [open coverage questions](../rules-questions.md).
