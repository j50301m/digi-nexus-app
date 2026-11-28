# Card identity, names and text

[Evidence grades](README.md). Existing verification/adoption dates span 2026-08-20–09-22; current clause numbers follow [Ver.4.3](../rules/comprehensive-rules-ja.txt). [Domain vocabulary](../domain-model.md) defines website/rules terminology.

## Printed type, field identity and copies

**A:** Digimon card in §2-2 is printed type; Digimon in §4-3/§15-12 is current rules identity. A Tamer treated as a Digimon remains a Tamer card, simultaneously has Digimon/Tamer identities and can receive inherited effects. These are not exclusive categories. [BT12-092 Q2227–2229, Q4546/4547](https://digimoncard.com/rule/?card_no=BT12-092)

Mind Link asks for a Digimon host but excludes Tamer cards underneath; one printed-type predicate cannot answer both. Burst's declaration reveals a Digimon card, while its end-of-turn check asks whether the host remains a Digimon (§8-3-3-1, §8-3-2-1). This distinction does not itself settle whether a particular Marcus grant survives evolution.

**A− adopted 2026-08-25:** One placement under a dual-identity host can satisfy both under-Tamer and digivolution-placement conditions. Observe both classifications with one physical movement. [BT12-083 Q2217/4996](https://world.digimoncard.com/rule/?card_no=BT12-083) concerns an ordinary Tamer without inherited effects, not a dual-identity counterexample. General CardFacts reads printed type; FieldCard reads field identity; CardAtEvent retains event-time facts. [ADR-0010](../architecture.md#architecture-decisions), [0011](../architecture.md#architecture-decisions)

Physical Cid, rules generation, whole-field-stack Iid and printed card number are distinct. A second same-number copy cannot substitute for the original source. [Events/pending](events-and-pending.md) covers cross-zone lifecycle and same-zone position mapping.

## Effect types and holders

**Originally A+, explicit text:** Inherited effects have Digimon classification under §15-3-2 regardless of the underneath card's printed type; “this card” still refers to that digivolution card under §15-3-4. Only Digimon/Tamer/Option effect types exist. A field Digi-Egg is treated as a Digimon and classifies its own effects accordingly; that question is no longer pending. A simultaneous Tamer identity adds classification. A DUAL Option face is exactly Option under Q6496/6498. [BT25-104](https://digimoncard.com/rule/?card_no=BT25-104), [ADR-0013](../architecture.md#architecture-decisions), [0014](../architecture.md#architecture-decisions)

Effect kind, printed-box source, granter and acting host have separate uses; do not compress them into a card number or single kind. [Sources/protection](protection-and-sources.md)

## Names, aliases and same-name identity

Rules names, traits and text tokens use Japanese printing, translated separately for display. English substrings cannot replace Japanese identity, as with KendoGarurumon/ガルムモン. [ADR-0015](../architecture.md#architecture-decisions)

- Exact-name and name-contains clauses differ (§2-3-1-2/3); ACE name treatment follows -4 rather than ordinary string equality.
- **A, checked 2026-09-19:** The [language standardization rules](https://digimoncard.com/rule/lang-standardization-rules/) and [containment table](https://digimoncard.com/rule/pdf/lang-standardization-01.pdf) exclude スターモン from ベルスターモン/ベルスターモンX抗体, チューモン from シーチューモン, and レアモン from フレアモン. The same ACE base names share exclusions; explicit Rule-treated containment takes precedence. Containment is not plain Japanese substring matching.
- **A:** The [exact-same-name rules](https://digimoncard.com/rule/pdf/lang-standardization-02.pdf) distinguish Appmon families only for the specified ハックモン/カリスモン collisions. A named reference carries its referencing card and matches that family; same/different-name comparisons use complete identity rather than arbitrarily narrowing by the questioner. This is not a pool-wide Appmon-only matching rule.
- **A− adopted 2026-09-19:** [BT17-102 Q2901–2903](https://digimoncard.com/rule/?card_no=BT17-102) acquires source main/Rule names. Same-name comparisons read complete identities on both sides; borrowed names retain family, allowing equal text in different families simultaneously. Host name acquisition does not rename every digivolution card.

**A:** [BT11-043 Q2080–2082](https://world.digimoncard.com/rule/?card_no=BT11-043) distinguishes rewriting original information from effect additions: renaming replaces original printed/Rule information but retains information added by other effects. Classify with current Rules, official conversion notices and explicit Q&A, never by assuming an old face without a Rule marker must be an effect. The official 2026 conversion list is not every Rule card. [Text revisions](../official-card-text-overrides.md)

**Adopted 2026-08-26; the final rename interaction remains inferred:** DigiXros aliases on BT11-015, BT19-012/035/038/051/061 and BT21-021/027 are procedure-scoped effect grants, not ordinary Rule aliases. BT19 classification was A; the rest A−. Applying Q2082 to retain them after renaming is inference, without direct paired Q&A for all eight. [BT19 product explanation](https://digimoncard.com/products/pack/ver19/index.php), [BT19-051 Q3105](https://digimoncard.com/rule/?card_no=BT19-051), [BT11-015](https://digimoncard.com/cards/?card_no=BT11-015&search=true), [BT21-021](https://digimoncard.com/cards/?card_no=BT21-021&search=true), [BT21-027](https://digimoncard.com/cards/?card_no=BT21-027&search=true).

## Colors, traits and Rule additions

**A:** [BT8-040 Q1728/1729](https://world.digimoncard.com/rule/?card_no=BT8-040) counts effect-added colors. “2-color” means exactly two, not three or more containing a specified pair: [BT12-090 Q2225/2226](https://world.digimoncard.com/rule/?card_no=BT12-090). Applying this to EX4 evolution requirements is adopted A−. [BT6-061 Q1455](https://digimoncard.com/rule/?card_no=BT6-061) supports effect-added colors for evolution; [P-122 Q4235](https://digimoncard.com/rule/?card_no=P-122) separately says two or more colors. Color order does not change the set: [BT13-101 Q2348](https://digimoncard.com/rule/?card_no=BT13-101).

Traits include form, attribute and type (§2-3-2), compared in Japanese. Exact X differs from a trait containing fragment X. [Q3377](https://digimoncard.com/rule/?card_no=EX3-014)'s 竜型/角竜型/恐竜型 family uses a fragment, not English enumeration. Appmon form can contain two tokens such as 超/アプモン; neither may be discarded.

The [official 2021-08-26 additions](https://digimoncard.com/rule/rule_change/) add X抗体 to BT7-005/049 and 四聖獣 to BT7-055 (A). Combined English/Chinese printing is not by itself corpus error. Sistermon Noir uses printed Virus plus Rule Data: [ST12-13 Q760](https://world.digimoncard.com/rule/?card_no=ST12-13), [BT6-084 Q1470](https://digimoncard.com/rule/?card_no=BT6-084), [BT7-083 Q1650](https://digimoncard.com/rule/?card_no=BT7-083). The latter two Japanese faces lack a Rule line; applying other official languages/Q&A retains the original A− qualification.

## Whose wording is referenced?

A card's text includes its own name, traits, upper/lower effects, Rule/security wording and digivolution/DNA/DigiXros/Burst/AppFusion/Link/Assembly lines, not just the upper box. A field Digimon reads its own top card; other digivolution cards/acquired effects are not that top card's printed text (§4-23-1/2/3). Renaming still reads the current name under Q2080; “printed” cannot ignore renaming. Explicit text on digivolution cards is another per-under-card query. [Q5846](https://digimoncard.com/rule/?card_no=EX11-033), [Q6379](https://digimoncard.com/rule/?card_no=BT25-078), [Q5822](https://digimoncard.com/rule/?card_no=EX11-027). Scope application retains A−; formal source records own exact card/question entry points.

**A− adopted 2026-09-18:** A complete Save icon in any of the card's own printed fields counts even when it cannot currently activate. Material Save is another icon; parenthetical reminders do not count (§4-23-4/5). Acquired Save is not printed Save, and a text query does not grant the ability. [card_text](../../crates/engine-core/src/internals/card_text.rs), [bound face queries](../../crates/engine-core/src/internals/card_query.rs)

## Copies, granted boxes and usage limits

**A:** §15-14-1 and [BT22-079 Q4943](https://digimoncard.com/rule/?card_no=BT22-079) track each physical card/effect. Two same-number inherited boxes have separate uses, not one number-shared limit. **B adopted 2026-09-03:** The same physical card retains usage when moving between stacks, without direct cross-stack precedent. Cross-zone/DNA lifecycle remains separate; retention is not universal.

**B adopted 2026-09-22:** The same BT10-011's main/inherited acquisition boxes count separately: switching boxes allows the other use; returning does not refresh the original. [Q1943](https://world.digimoncard.com/rule/?card_no=BT10-011), [継承 Q6935/6936](https://world.digimoncard.com/rule/), [P-143 Q4253](https://world.digimoncard.com/rule/?card_no=P-143), EX5-007 Q3528, EX5-016 Q3556 and general Q4989/4990 support adjacent principles, not the complete same-card two-grant-box switch. Do not upgrade it to A.

The top card does not supply its own inherited box, including in breeding; permission for its upper box does not authorize its lower one (§4-3-3, A). Unpossessed BT17-075/076 Tamer counts use both battle areas (adopted 2026-09-01, A−), not a universal rule for every noun without a possessive. [BT17-075](https://digimoncard.com/rule/?card_no=BT17-075), [BT12-043 Q2173](https://digimoncard.com/rule/?card_no=BT12-043).
