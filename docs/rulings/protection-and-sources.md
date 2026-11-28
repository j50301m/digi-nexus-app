# Effect sources and protection

[Evidence grades](README.md). Originally checked on 2026-10-01 and 10-08–10-09; the general baseline is [Ver.4.3 §15-15-5](https://digimoncard.com/rule/pdf/general_rule.pdf). Ordinary target selection and optional-cost eligibility are separate; see [Numbers and costs](numbers-and-costs.md).

## Retention, application and activation are separate

**A**: [BT25-019 Q6274–6277](https://world.digimoncard.com/cards/?card_no=BT25-019&search=true) permits granting an effect during immunity, but the recipient is not treated as having it. Later immunity suppresses an existing grant, which resumes when immunity ends. An effect not held at the trigger time does not trigger. Do not record a suppressed application as successful or pause its duration during immunity.

Protection itself can be suppressed by immunity to its source. The [LM-020 official revision](https://digimoncard.com/rule/revised/) adds the self-exclusion (「自己以外」) precisely to prevent its immunity from blocking itself. Neither “immunity never becomes dormant” nor “only DP modifiers become dormant, while return protection from the same source remains active” is a valid assumption.

**B: a combination of general rules, not a direct Q&A for the entire interaction.** When LM-020 declares Digimon, both the +3000 DP and hand/deck return protection granted by BT19-051 are suppressed, allowing an opposing Option to return the whole Digimon to hand. [BT19-051](https://digimoncard.com/cards/?card_no=BT19-051&search=true), [LM-020 Q4011](https://digimoncard.com/rule/?card_no=LM-020). ST20-11's Blast can create a real-card setup by granting further source immunity to an already immune LM, but both protections expire together; this example cannot demonstrate a visible difference after immunity ends.

## Source types, self and the acting host

Effect types are only Digimon, Tamer and Option. Inherited effects include the Digimon type regardless of the printed type of the digivolution card; a Tamer with dual identity can have both effect types. A DUAL Option half is exactly Option under Q6496/6498, not a union with Digimon. [Identity and text](identity-and-text.md)

Keep the grantor, acting host, printed donor and affected object separate rather than collapsing them into one source. LM's self-exclusion means the host activating the effect, including its inherited effects, not every copy of the same printed card number. Explicit “this card” in a digivolution card instead refers to that card under §15-3-4.

| Direct source | Supported scope |
| --- | --- |
| [LM-020 Q4003–4007, 4011](https://digimoncard.com/rule/?card_no=LM-020) | Self-exclusion, the host's own inherited effects remain effective, other allied sources of the declared type are blocked, and a Security Digimon's effect is a Digimon effect |
| [EX10-008 Q5014/5015](https://digimoncard.com/rule/?card_no=EX10-008), [EX10-058 Q5159](https://digimoncard.com/rule/?card_no=EX10-058) | Immunity can block the grant; once the recipient activates a granted effect, it is the recipient's effect |
| [BT13-108 Q2362](https://digimoncard.com/rule/?card_no=BT13-108) | A deletion effect granted by an Option is a Digimon effect when the Digimon activates it; the grantor's card type does not decide this |
| [BT25-104 Q6498/6501/6505](https://digimoncard.com/rule/?card_no=BT25-104) | The Option-half exception and dual Tamer/Digimon classification |

These are A. Applying self-reference in acquired/Succession effects to the effective host remains a general-rule application; there is no direct LM×Succession pairing Q&A. Retaining the original acting host for a lasting effect's self-exclusion, without replacing a departed source with another copy of the same number, is an adopted engineering/rules inference. The precise source-type snapshot timing remains in [Open questions](../rules-questions.md).

## Which object is protected

| Operation | Conclusion and qualification |
| --- | --- |
| Place a card in an immune Digimon's digivolution cards | Blocked by the receiving host's immunity. **A**: [EX10-056 Q5144](https://digimoncard.com/rule/?card_no=EX10-056), [EX10-059 Q5163](https://digimoncard.com/rule/?card_no=EX10-059), [BT11-088 Q5207](https://digimoncard.com/rule/?card_no=BT11-088) |
| Directly trash, return to hand/deck or play a digivolution card from an immune host | Check the original host's immunity. **B**: §4-7-7 + §15-15-5. It becomes a new card only after successfully leaving; do not exempt it in advance. BT7-097's security effect playing a card from under LM is a concrete combination of general rules, not a direct paired ruling |
| Directly trash or play a separate linked card by an effect | It does not automatically share the host's general immunity. **B**: §4-9-1/2/4 + §15-10/11; a linked card is not part of the stack. Losing its Link DP/effect is a rules consequence |
| Move a linked card into the same immune host's digivolution cards | Apply receiving-host immunity as for placement under a host. **B**; no direct paired Q&A for a linked-card source |
| Normal digivolution/Link | Rules actions; effect immunity does not also prohibit them. **A**: §8-1-1, §10-1-1 |
| Another card's effect makes the host digivolve or link | Check the source and the actual affected object; completing a rules procedure does not provide blanket exemption. **B**: §16-26, §15-10/11, §15-15-5 |

Concrete B examples: when LM-020 successfully declares Digimon, BT17-077's Blast from hand directly makes LM digivolve. Its source is the Digimon in hand, so it cannot borrow the future host's self-exclusion and is blocked; normal main-phase digivolution is separate. When LM declares Option, ST22-05 invoking ST22-08's Main effect to link to LM is also blocked; ST22-08 is the actual Main-effect source. BT25-085 directly trashing LM's linked ST22-08 does not share LM's immunity. Trashing an Option among LM's digivolution cards targets a different object and is blocked.

Sources: [BT17-077](https://digimoncard.com/rule/?card_no=BT17-077), [ST22-05](https://digimoncard.com/cards/?card_no=ST22-05&search=true), [ST22-08](https://digimoncard.com/cards/?card_no=ST22-08&search=true), [BT25-085](https://digimoncard.com/cards/?card_no=BT25-085&search=true), [BT7-097](https://digimoncard.com/cards/?card_no=BT7-097&search=true), [Link Q4491–4493](https://digimoncard.com/rule/). The earlier limited inventory found only BT22-075/EX11-033/EX11-042 playing themselves from Link. A hypothetical other card playing a linked card from LM is not a verified real-card combination.

Mother D-Reaper is immune only to the opponent. EX2-055 trashing its controller's Mother's digivolution cards does not prove exemption from general immunity; Q1923/3288/3347 instead require skipping an untrashable X Antibody. [BT9-109](https://digimoncard.com/rule/?card_no=BT9-109), [EX2-007](https://digimoncard.com/rule/?card_no=EX2-007), [EX2-055](https://digimoncard.com/rule/?card_no=EX2-055)

## Whole Digimon, top cards, cards underneath and Link

BT26-029's prohibition on trashing stacked cards covers both De-Digivolve peeling the top and trashing digivolution cards. Protection against returning stacked cards to hand/deck does not prevent returning the whole Digimon. Linked cards are not stacked cards and do not receive this protection. **A**: [Q6995/7195](https://digimoncard.com/rule/?card_no=BT26-029), [BT21-060 Q4563](https://digimoncard.com/rule/?card_no=BT21-060). Replacing excess linked cards or trashing them when the host becomes a new card are rules actions under §4-9-5/6. Q5006/5088/5124/5172/5184/5188 illustrate effect-driven Link leading to rules cleanup, not effect trashing.

Do not infer the converse automatically. BT13-107 returns only the top card and BT20-084 places only the top card in security; the cards below remain the same field entity (**A−** application of §3-4-5 and §4-7-8). **B interpretation adopted on 2026-10-01**: restrictions on returning/leaving as a whole Digimon do not block moving only its top card. General effect immunity and specific stacked-card restrictions still apply. Q7195 does not directly answer this direction.

Direct analogues: [BT13-107 Q2359/2360](https://digimoncard.com/rule/?card_no=BT13-107) confirms a single card rather than a stack, with rules cleanup when only Lv.2 remains; [BT11-111 Q2138–2140](https://digimoncard.com/rule/?card_no=BT11-111) distinguishes De-Digivolve from a whole Digimon leaving; [Armor Purge Q230–232/240](https://digimoncard.com/rule/) supports continuity of entity, attack and duration state. [BT26-060 Q7079–7083](https://digimoncard.com/rule/?card_no=BT26-060), [BT9-044 Q1840](https://digimoncard.com/rule/?card_no=BT9-044) and [BT24-093 Q5694/5695](https://digimoncard.com/rule/?card_no=BT24-093) further define top-card movement. General immunity still blocks De-Digivolve: [BT18-052 Q2982](https://digimoncard.com/rule/?card_no=BT18-052). Do not exempt all top-card actions.

## Players, rules and effect sources

[BT25-020 Q6279](https://digimoncard.com/rule/?card_no=BT25-020) allows effect-driven battles to compare DP under the rules; [BT22-062 Q4919](https://digimoncard.com/rule/?card_no=BT22-062) instructs a player to attack with an immune Digimon; [Collision Q319](https://digimoncard.com/rule/) distinguishes a blocked Blocker grant from instructing an existing Blocker to block. Each is A for its particular affected object, not a blanket exemption for effect-driven digivolution/Link. EX7-049 Q3853 concerns immunity blocking an opponent's digivolution prohibition, not another effect actively making the Digimon digivolve.

## Dependency boundaries

Ordinary allied grants do not mutually block through immunity that affects only opposing sources. LM can suppress grants from other allied Digimon, but its self-exclusion prevents reverse suppression. No direct ordering ruling or real-card combination has been established for a synthetic enemy Option/Digimon pair granting mutually blocking source immunities. Lack of evidence does not justify a permanent rule or limitation. Q5202 provides a real-card example of board-wide DP/immunity feedback; a limited inventory cannot establish that real cards never loop. See [Continuous effects and loops](continuous-and-loops.md).

## Original DP, negative modifiers and duration

Original-DP rewrites and ordinary additions/subtractions occupy separate layers; do not fold modifiers into the original value. A later rewrite supersedes an earlier one. [BT18-039 Q2962/2963](https://digimoncard.com/rule/?card_no=BT18-039), [BT1-105 Q974](https://digimoncard.com/rule/?card_no=BT1-105) and [BT11-043 Q2080](https://digimoncard.com/rule/?card_no=BT11-043) directly support this separation.

**B adopted on 2026-09-24**: DP-specific “DP cannot be reduced” suppresses negative modifiers but does not block an information rewrite that lowers original DP; general effect immunity can still block that rewrite. [BT19-089 Q3158](https://digimoncard.com/rule/?card_no=BT19-089) and [BT10-068 Q1990](https://digimoncard.com/rule/?card_no=BT10-068) directly show DP recovering after gaining DP immunity. Retaining sources/durations of negative modifiers applied before or during immunity, resuming unexpired ones afterward and never pausing their durations remains the owner's adopted B interpretation. Neither general §15-15-5-2 nor those two Q&As directly answers the complete DP-specific interaction. Retaining timed name/color/original-DP rewrites during general immunity is an A− general-rule application.

## Tactimon's replacement instruction and costs

[BT10-084 Q2002–2008](https://digimoncard.com/rule/?card_no=BT10-084) preserves the original top/bottom/selection/All instruction and requested N, not the remaining trashable count after protection. Replacing “trash the top 3 of each” with Tactimon's top 3 is one replacement, not a new prompt per host. Empty/short stacks can qualify; Q2005 separately identifies the chooser when selection is required. Replacement when every card is protected and actual trashing is zero remains the original A− strong analogy, not a verbatim direct answer.

Tactimon applies to effect trashing of its controller's other Digimon's cards regardless of face orientation, including costs paid for other effects. Applying it to a face-down bottom card was adopted as A− on 2026-08-21. [EX9-031 Q4785](https://digimoncard.com/rule/?card_no=EX9-031) specifies only the bottommost face-down card; it does not define filtering for every ordinary top/bottom-N instruction.

§18-2-4 prevents a new replacement from interrupting an existing replacement, so Tactimon cannot reopen inside its own replacement. It does not prevent Tactimon from replacing the By cost still being paid for another prevention effect. Q2006/2008 explicitly allows replacement trashing within the official scope to satisfy the original cost. Successful replacement and full payment of a fixed cost remain separate: an ordinary trash-3 redirected to a two-card stack trashes as much as possible, but paying only four for a fixed By-5 cost grants no reward. Do not make all immediate effects mutually exclusive or treat every redirect as failed payment.
