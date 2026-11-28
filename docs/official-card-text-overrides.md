# Current official card text can differ from physical printings

**Source**: the official cumulative Rule Changes page <https://world.digimoncard.com/rule/revised/>, checked by the owner on 2026-08-26. Evidence grade **A**: the announcement lists before/after changes by card.

## Display inventory, 2026-10-04

The Japanese/English official revision pages were rechecked for the display inventory. The August 2026 corpus-gap descriptions below are historical. All 47 cards in the four original groups have four-language corpus entries, including P-072, P-073, P-101, RB1 and LM-020; corpus presence does not establish engine implementation. EX4-072 English/Japanese/Traditional Chinese and BT6-084 Simplified Chinese already contain Rule text and need no old-wording note for those versions.

The display layer retains original text and adds revision explanations to card details, battlefield inspection and corresponding decision-effect paragraphs. The single list and original-text snapshots are in `crates/domain/data/card-text-notes.json`; see [Card data](card-data.md) for maintenance. Wording-only Then/After changes are excluded. The crawler's `errata_marked` reports source differences; it is not a player-facing note. Individual sections of the official announcement have different effective dates; do not apply the page's 2026-04-17 update date to every revision.

## Source precedence for this document and all authoring

1. Latest official Errata / explicit ruling / Card Q&A
2. Current official **Japanese** Card List / Japanese rules
3. Other official language versions

When languages conflict, **Japanese takes priority**. This is stated by the official English Card List itself: *Japanese version card list takes priority* (checked by the owner on 2026-09-02; see [Rulings](rulings/README.md)). Known mandatory/optional differences are recorded below so they are not mistaken for newly discovered defects in a later review.

## Why the corpus alone is insufficient

`storage/cards.jsonl` is the offline authoring oracle for the text published by the four official sites. That text may still reproduce the physical printing. When official Rule Changes supersede older wording/rulings, the card-list database does not necessarily update with them.

The 2026-08-26 check followed a complete four-language recrawl on **2026-08-21** (see [Card data](card-data.md)), four months after the 2026-04-17 conversion announcement. Of 32 converted cards, only EX4-072 showed the new `〈ルール〉` in the corpus, and only in Japanese/English/Traditional Chinese; its Simplified Chinese entry still had the old sentence.

> **Recrawling or reading a printing more carefully cannot repair a source that still publishes superseded text.**

The official Rule Changes list is the governing source for these changes. The inventory below was transcribed when the original research environment could not reach that page; this historical access failure is not a claim about current connectivity.

### Non-negotiable boundaries

- A missing `<Rule>` marker on an old printing is **not** evidence that the text remains an effect. Classification based only on that appearance is invalid.
- Card `//!` headers should describe **current official text** with the relevant errata/Rule Changes source. For example, BT8_061.rs records `(Rule) Name: Also treated as [Mamemon].` with errata provenance. A stale corpus cannot arbitrate against newer official text.
- A subsystem comment cannot make claims about the whole application. The former claim that the engine does not enforce a four-copy cap was true of engine-core alone, not live-match.

## Semantic overrides superseding physical text

### ① Conversion to `(Rule)`: 32 cards

The official change converts confusing always-applied effects into **Rules, no longer effects**. **Rules apply in every zone and state**: text formerly inactive in breeding as an effect applies there after becoming a Rule.

| Category | Card numbers | Current implementation |
|---|---|---|
| Name/multiple-name Rule | BT8-061, BT8-062, BT10-061, BT10-111, BT11-009, BT11-018, BT11-030, BT11-063, BT11-071, EX2-012, EX3-064, EX4-026, EX4-028, EX4-033, EX4-062 | `also_named` |
| Name Rule | P-072, P-073 | `also_named`, with current Rule and Q4173/Q4175 sources |
| Sistermon name + trait | BT6-084, BT7-083 | `also_named` + `rule_traits`, citing Q759/Q1470 |
| Trait alias | P-101 | `rule_traits`, with current Rule and Q4186 sources |
| Card Number Rule (§2-3-4-5, also treated as another number) | RB1-004, RB1-006, RB1-007 | Implemented with `CardDef::also_card_numbers`: P-009, P-058 and P-010 respectively; the earlier statement that these cards/field were absent is obsolete |
| Name-contains-X Rule | BT9-051, BT9-068, BT11-054, EX4-030, EX4-048, EX4-072 | `also_having` |
| Deck-copy Rule (§2-3-4-6, up to 50 of the same number) | Converted cards: BT6-085, EX2-046, BT11-061 | Each has `deck_copy_limit: Some(50)`; these three are **not the complete set**, see below |

> **List scope**: these are cards converted from old effect-style wording to Rule, not every current Rule-alias card. Cards printed with `<Rule>` from the outset are absent. Use this list to check classification, and combine it with current card text/Q&A when establishing the complete set.

#### Complete deck-copy Rule inventory: six cards at the 2026-08-26 four-language check

| Card | Why included/excluded from the conversion list |
|---|---|
| BT6-085 Eosmon / EX2-046 ADR-02 Searcher / BT11-061 Vemmon | Converted from effect-style text to `(Rule)`; included |
| BT22-079 Eater (Species Form) / EX9-048 Eyesmon: Scatter Mode / EX11-027 Maquinamon | Printed with `(Rule)` from the outset; excluded |

All six specify N = 50 consistently across four languages. The initial implementation covered only the first three because it treated the conversion list as the entire work list. A list expressly intended to check existing classifications cannot enumerate every card printed with a Rule from the outset.

The `engine_core::cards::guard` test `a_card_printing_the_deck_copy_rule_declares_its_cap` compares official card-data copy rules with compiled registry `deck_copy_limit` values. N must agree on both sides; failing to find the six known cards fails the guard rather than silently passing.

### ② `gain 1 memory and <Draw 1>` → `<Draw 1> and gain 1 memory`: 13 cards

The official announcement standardizes **resolution order**, calling this *text and ruling changes*, not formatting. **§15-1-2** says “A single effect resolves in the **order written**” ([Rules reference](rules/comprehensive-rules-ja.txt)). This changes rules-level processing order, not merely word placement.

`BT6-087, BT6-088, BT8-028, BT8-092, BT9-092, BT11-092, BT11-095, BT13-102, BT17-052, EX1-069, EX2-017, EX2-045, RB1-032`. RB1-032 has corpus data but no engine card implementation; the other twelve are implemented.

**Before/after**: the owner checked the official 2026-04-17 revision on 2026-08-26 (A). It names each affected card and changes **only processing order**, preserving triggers and other clauses.

| Card | Before | After |
|---|---|---|
| BT6-087／BT6-088 | `[Your Turn] When … moves from the breeding area to the battle area, gain 1 memory and ＜Draw 1＞` | `… , ＜Draw 1＞ and gain 1 memory` |
| EX2-045 | `[Your Turn] When … digivolves, … gain 1 memory, ＜Draw 1＞, and … +3000 DP` | `… , ＜Draw 1＞, gain 1 memory, and … +3000 DP` |

Two formerly uncertain points are now confirmed by official material:

1. **BT6-087/088 retain their triggers.** New Japanese physical text directly verifies the after-form: 〖自分のターン〗…移動したとき、**≪1ドロー≫し、メモリー+1**. The trigger clause was not removed.
2. **EX2-045 keeps `+3000 DP` last.** Only memory/draw swap; the third operation stays in place.

The announcement does not reprint every complete English after-sentence, but explicitly standardizes `<Draw 1> and gain 1 memory`, establishing the scope. **Provenance is the official rule revision of 2026-04-17, not pattern inference.**

The twelve implemented cards place `Op::Draw` before `Op::GainMemory`, with current headers and four-language gate PromptText. Under §15-1-2, operation order is resolution order. The original analysis found no board-state branch between them: `When` had no memory-change trigger; draw-triggered `CardAddedToHand` pending effects drained after the operations; effect draws from an empty deck were no-ops (§1-2-3-2 deck-out applies only in the draw phase); §6-1-4 turn-end checks followed the whole action. Player-visible event order still mattered: `ClientEvent::Drew` / `MemoryChanged` drive logs and draw animation. Per-card `common::draw_memory_order` tests preserve that order. These observations explain the original migration, not a proof that future mechanisms cannot distinguish it.

### ③ EX4-073 Omnimon Alter-B: repeated activation revision, 2025-10-03

Old text read like one selection and could not sequentially delete targets with different costs under the old rule. The revision activates “delete one with the lowest play cost” once per card trashed, up to three repetitions.

Implemented according to Q3521/Q3523 as per-trash repetition with a fresh minimum-cost selection each time.

### ④ LM-020 Quantumon: immunity-text revision

Old text also blocked its own effects. The official addition, `other than this Digimon's effects`, explicitly allows its own immunity-granting effect and inherited effects to affect it.

LM-020 is implemented using Q4003's current correction and independently reviewed translations in three languages. Immunity excludes its own source and preserves its inherited effects, while other allied sources remain blocked. Original printings and reviewed snapshots are retained.

### ⑤ BT6-087/BT6-088: AD-01 reprint text, 2026-09-16

The [AD-01 official card list](https://digimoncard.com/cards/?category=503037&search=true) changes the later [Main] clause to “**この効果で進化したなら**、セキュリティを上から2枚破棄する。その後、…**進化したそのデジモン**を消滅させる”. It refers only to the Digimon successfully digivolved by this effect. Without digivolution there is no referent: no security trashing and no end-of-turn deletion. `storage/cards.jsonl` retains the BT6 original printing (“そうしたとき…そのデジモン”). Since 2026-09-16, BT6_087.rs/BT6_088.rs match the reprint: no digivolution means no trashing or scheduled deletion, covered by `a_failed_digivolution_trashes_nothing_and_schedules_nothing`.

### ⑥ Four Sistermon Noir cards: opposite printed Japanese/English attributes, 2026-09-19–20

Japanese prints **ウィルス種**, with the Rule additionally granting **データ種**. BT23-077 says “〈ルール〉名称:「シスタモン シエル」としても扱い、特徴:属性「データ種」を持つ。”; ST12-13 says “※名称:「シスタモン シエル」特徴:「データ種」としても扱う”. English reverses them: printed Data, Rule-granted [Virus]. The corpus `attribute` comes from the official English site's Data value.

Both readings yield {ウィルス種, データ種}; Q760 says “treated as having both … 3 traits in total”. Attribute-membership answers agree, but which half is printed differs. Japanese precedence gives `attribute: Attribute::Virus` + `rule_traits: ["Data"]`. The `digivolve_audit_tests::a_cards_attribute_cell_is_reachable_as_a_trait` guard uses the two `ATTRIBUTE_OVERRIDES` entries to check against Japanese, not to relax comparison.

**BT6-084/BT7-083, also シスタモン ノワール, use the same model by the owner's 2026-09-20 decision.** Their Japanese faces lack the Rule line, but Simplified Chinese prints it: BT6-084 “〈规则〉名称：也视为“修女兽天蓝”，特征“数据种”。” and BT7-083 “※此卡也视为拥有“数据种”特征的卡牌”. Since the Rule grants データ種, the printed half is ウィルス種, matching ST12-13/BT23-077. Q1470 (BT6-084)/Q1650 (BT7-083) establishes the Rule. Both use `Attribute::Virus` + `rule_traits: ["Data"]` and join `ATTRIBUTE_OVERRIDES`.

**A−**: the Japanese face lacks that line; the inference combines verbatim Simplified Chinese with “granted Data ⇒ printed Virus”, not a verbatim Japanese ruling. Promote to A only when direct Japanese physical-card evidence is obtained.

## Wording normalization without semantic change

`[By ~]. Then ~` → `[By ~]. After ~` (2026-04-17). The official notice says *solely a wording change; no rule changes*: the later clause waits until the By cost is processed. This is **not a semantic migration**. Code already respecting §15-7-2's full-payment requirement (`Outcome::paid`) does not need per-card changes.

## Mandatory/optional differences between language versions

The four current language versions occasionally disagree on mandatory versus optional processing. These are known differences, not missed defects to “fix” again in a later inventory.

| Card | Disagreement | Engine interpretation | Evidence |
|---|---|---|---|
| BT6-060 左輪獸 | English retains published and/or; JA “1枚ずつ”, zh-Hant “各1張”, zh-Hans specifies one of each | Take one available card of each type; absence of one does not prevent the other. Prompts clarify the obligation without rewriting official full text | Four-language text, §15-9/15-10 and [Q1453](https://digimoncard.com/rule/?card_no=BT6-060), directly confirming the missing-type case; complete quantities apply general rules, **A−** |
| BT3-071 鋼鐵豆豆獸 | EN “Return 1” omits may; current JA “手札に戻せる”, zh-Hant “可將”, zh-Hans “可以” are optional | On-digivolution recovery may be skipped; completed digivolution, payment and draw remain | [Current Japanese list](https://digimoncard.com/cards/?category=503003&search=true), §15-9-2, Japanese precedence; **A−**, checked 2026-10-18, not direct card Q&A |
| BT9-056 恐虎獸 | EN unsuspension omits may; JA “アクティブにできる”, zh-Hant “可置為活動狀態”, zh-Hans “可以” are optional | Self-unsuspension may be declined after triggering; opposing suspension when attacking remains mandatory | Four-language text and §15-9-2, Japanese precedence; **A−**, checked 2026-10-18, not direct card Q&A |
| BT13-077 顱骨獸 | EN “Choose 1 of your opponent's Digimon” versus JA “相手のデジモン1体を**選べる**”, zh-Hant “**可**選擇”, zh-Hans “**可以**選擇” | Optional (`min = 0`) | Japanese Q2317 / English Q2316 directly permit choosing none (“No, you don't have to choose”), **A**, owner-checked 2026-09-02; see [Rulings](rulings/README.md). The historical record did not retain both complete verbatim Q&As; retain IDs/qualification without turning missing historical quotations into a claim of current inaccessibility or no evidence |
| EX9-071 蛋白質 | EN “By trashing **1 of** your [DM] trait Digimon's **bottom 2** face-down digivolution cards” versus JA “裏向きの進化元を**下から2枚**破棄することで”, zh-Hant “從下面廢除…進化元卡**2張**”, zh-Hans “丢弃…**最下方的2张**…进化源” | Trash both: `Declared::Fixed(2)` semantics with two `Op::TrashBottomFacedownDigivolution`; host needs ≥2 face-down digivolution cards to declare, §15-8-4-4-1 | No direct Q&A; Japanese is the original and source-precedence item 2 governs, not majority voting. **A−**, rules-level precedence plus four-language alignment |
| EX9-026 天使獸 | EN “By placing 1 **Digimon** card in your hand face down” versus JA “自分の**手札1枚**を…裏向きで置くことで”, zh-Hant “將我方1張手牌”, zh-Hans “可将我方1张手牌” | Any hand card; cost candidates are not restricted by type | Japanese precedence; the other three omit English's extra Digimon. **A−**, no Q&A, like EX9-071 |
| BT19-084 賽奇游 | JA “このテイマーをレストさせることで、自分のデジモン1体を自分の表向きのセキュリティのデジモンカードに進化**させる**” versus EN “may digivolve”, zh-Hant “可以進化成”, zh-Hans “可将…进化成” | After paying suspension, digivolution is mandatory; choose only the host/target. The “この効果で進化したなら…置ける” clause stays optional | No direct Q&A (Q3146–Q3150 only concerns face-up security). Japanese precedence is not majority voting. **A−**, official Japanese list directly fetched 2026-09-15 to rule out local transcription omission |
| EX4-058 鴉神獸 / EX4-071 天之尾羽張 | JA “次の相手のターン終了時に自分のトラッシュから、「レイヴモン」1枚をコストを支払わずに登場**させる**” versus zh-Hant “不需耗費消耗值**即可**登場”, zh-Hans “**可以**…不支付费用登场” (read as optional); EN “play” | Mandatory when due, choosing which copy only if several are in trash. BT13-089 prints “登場**できる**” and remains optional | Japanese precedence; no direct Q&A, **A−** |

| EX13-043 芳香獸 | Traditional Chinese Assembly adds “皇家騎士”; Japanese/English/Simplified Chinese lists only Mammal/Beast/Beastkin | Each green Lv.5/4/3 material needs one of those traits; Royal Knight alone is insufficient | [Official Japanese Q7343](https://digimoncard.com/cards/?card_no=EX13-043&search=true) directly lists the three and requires each card to qualify, **A**. Preserve all official language originals; execute Japanese/Q&A, checked 2026-10-16 |

Apply the source precedence above: official Q&A outranks any one language's card face. Without Q&A, use Japanese as the original rules text, documenting the discrepancy and evidence in the card file.

## Earlier defects and current cross-layer behavior

### ① Deck-copy Rules and legal-deck acceptance

Historically, `live-match::engine_step::construction_violation` imposed four copies per number without exceptions. Both online service.rs and hotseat api/handlers/matches.rs called it, rejecting legal decks with five or more copies of the six cards officially allowed up to 50 under §2-3-4-6.

Their old comments said the engine did not enforce the cap, or called the Rule “display only”/“not modeled here”. That was true only of engine-core at the time, not the complete application after construction validation was added.

The cap is now declared by each card through `CardDef::deck_copy_limit: Option<u32>`. None means no printed override and uses §1-4-1-2's default four at the check point. `construction_violation` takes `&Registry` and queries each card; live-match has no card-number list. The misleading comments were corrected.

The initial fix covered only the three converted cards. Review added BT22-079/EX9-048/EX11-027, which printed Rules from the outset. This second omission came from treating a nonexhaustive conversion list as exhaustive. The guard described above prevents recurrence.

Frontend `web/src/lib/deck.ts` routes its former four hard-coded caps (`addCard`, `changeCountById`, `constructionIllegal`, `validate.overCopies`) through `copyLimit(number, metas)`. Data comes from `GET /v1/cards/{number}` (`CardDetail.deck_copy_limit`) and each `GET /v1/cards/search` hit, both sourced from the engine registry. The frontend has no card-number list and falls back to four before metadata loads (fail-closed). Main/Digi-Egg piles are counted separately under §1-4-1-2/§1-4-1-3, matching construction_violation. Pasted codes through DeckCodeInput resolve each card's type/cap before validation, catching §2-2-6 pile errors with an explanation instead of showing legal then receiving backend 400. The editor identifies the card and applicable cap, attributes the override to its own Rule and shows a “limit 50” chip for nondefault caps.
### ② Explaining official text revisions to players

The original 2026-08-26 display defect was a disagreement within one decision window: the DB effect box showed old printed order while the card-file prompt and execution used revised order. This historical finding is resolved by the revision-note/source mechanisms described at the top and in [Card data](card-data.md); it is not current missing functionality.

The original observations were that the effect box read old corpus wording, the prompt read revised card code and the post-answer log followed draw-before-memory. These observations explain why merely fixing the engine was insufficient.

The engine's order followed §15-1-2 and current official wording, but players needed attribution to understand why execution differed from the printed text. Otherwise an official revision looked like a simulator bug.

The historical scope included the 32 Rule conversions, EX4-073 and LM-020, not just the draw/memory cards. The 2026-08-26 source search found no API/frontend revision concept then; that zero-hit result must not be presented as the current state.

The adopted display contract retains official originals with revision explanations, rather than silently replacing every old printing. `card-text-notes.json` supplies notes, while reviewed text sources/bindings supply current quotations where applicable. The historical proposal to add this mechanism is no longer pending; maintenance belongs to [Card data](card-data.md).

## Guidance for P-series and RB1 authors

The 2026-08-26 corpus check found **243 P-series** and **36 RB1-series** records with four languages, including every P-072/P-073/P-101/RB1-004/006/007/032 listed above. The issue was misleading superseded wording, not missing corpus entries. These counts are dated, not current engine coverage.

| Card | Japanese corpus wording at the check | Pitfall |
|---|---|---|
| P-072/P-073 | 「このカード/デジモンの**名称は**「X」**としても扱う**。」 | Pre-conversion effect wording can misclassify a Rule alias as an effect |
| P-101 | 「このカード/デジモンは**特徴に**「サイボーグ型」を持つものとしても扱う。」 | The same issue for a trait alias |
| RB1-032 | 「**メモリー+1し、≪1ドロー≫**」 | Old order from group ② |
| RB1-004/006/007 | Card Number Rule present in all four languages, e.g. `※カードナンバー:「P-009」としても扱い…` | The historical gap was the engine alias field, not corpus data; `also_card_numbers` and these three cards are now implemented |

**Verbatim copying can copy officially superseded text.** Check the revision inventory before authoring these cards. If suspicious text is not covered, investigate official sources and defer a genuine unresolved choice rather than inventing a ruling.

> The first draft incorrectly reported zero P/RB1 records because a scan read `number` instead of `card_number`. Even after that script defect was fixed elsewhere, the original question had not been rerun. Findings from a broken data query must be revalidated, not retained because the document repeats them.

## Maintenance

This is a **manually maintained snapshot**, not an automatic sync. The original research environment's access failure is historical. Recheck the cumulative official Rule Changes page when adding entries, record the check and link the corresponding `docs/rulings/<topic>.md` conclusion here. Follow established source precedence; owner decisions are needed only for genuinely unresolved choices.

## EX2-053: return remaining revealed cards to the deck top, 2026-09-13

The official Japanese Card List says “残ったカードは好きな順番でデッキの上に戻す。” Local Traditional/Simplified Chinese also says 卡組上面/最上方, while English says bottom. Japanese precedence therefore requires top return; this is not a player ruling or engineering inference. **A**: current official Japanese text, https://digimoncard.com/cards/?category=503010&search=true (EX2-053, checked 2026-09-13).

That correction changed the actual destination only; it did not by itself prove a complete ordering UI. Shared ordering is now documented in [Zones and ordering](rulings/zones-and-visibility.md). The old EX2 preparation note saying bottom was wrong. Prompt trait names remain デ・リーパー / 數碼死神 / 数码死神 / D-Reaper.

## EX3-055: the name branch has no color restriction, 2026-09-13

Japanese Q3424 and Japanese/Traditional/Simplified corpus text agree: candidates are purple-or-red Free cards **or** names containing Imperialdramon; addition and trashing use the same set. English text/Q3424 applies purple/red to both branches. Japanese precedence permits non-purple/red Imperialdramon too; the old EX3 preparation color-filter description is superseded. **A**: [official Japanese Q3424](https://digimoncard.com/rule/?card_no=EX3-055), checked 2026-09-13.

## EX4-023: correcting a local Q&A misreading, 2026-09-13

[Official Japanese Q3463/Q3464/Q3465](https://digimoncard.com/rule/?card_no=EX4-023), checked 2026-09-13; Q&A updated 2022-12-16; **A**, direct rulings:

- Q3463: the card placed in security is the original card revealed from hand.
- Q3464: the effect may activate under Kongou; after revelation prevents security addition, rules trash the card.
- Q3465: cards without levels are not the same level even with the same number, so Calumon cannot be revealed to match an opposing played Calumon.

This corrects local headers/preparation, not new official errata or a project override. The old “keep it in hand when security addition is prohibited” and “None==None can match” conclusions are withdrawn. Distinguish the actual public-reveal cost, security arrival of that same card and rules trashing of an unplaced revealed card. Rules trashing is neither ordinary TrashFromHand nor HandTrashedByEffect.

## Missing Japanese type fields, 2026-09-22

`storage/cards.jsonl`'s `localizations.ja.digi_types` transcribes the Japanese site's type field. For the two cards below the site omitted it (empty arrays), while the physical cards print it. Engine traits follow Japanese type data (ADR-0015), with these image-backed overrides. `cards::guard::JA_TYPE_OVERRIDES` duplicates this content rather than parsing this document; update both together. **A**: official images at `digimoncard.com/images/cardlist/card/<card-number>.png`, read on 2026-09-22.

| Card | Corpus ja `digi_types` | Printed Japanese types | Corroboration |
|---|---|---|---|
| BT11-095 タイキ＆キリハ＆ネネ | `[]` | クロスハート／ブルーフレア／ジェネラル | All three appear in en/zh-Hant/zh-Hans |
| ST13-16 矛盾共闘 | `[]` | Legend-Arms | Present in en/zh-Hant; text says 特徴に「Legend-Arms」を持つ |

Three other cards in that check had an extra English/Simplified Chinese trait that was **an official ruling addition, not corpus error**. See [Identity and text](rulings/identity-and-text.md), and the 2021-08-26 announcement “ネクストアドベンチャー【BT-07】カードの特徴に関するお知らせ” (**A**): BT7-005 ドリモン and BT7-049 マメティラモン are “特徴に「X抗体」を持つカードとして扱う”; BT7-055 シェンウーモン is “特徴に「四聖獣」を持つカードとして扱う”. Their Japanese printed types are only レッサー型/突然変異型/聖獣型. Copy Japanese printed traits into `traits`, add announcement traits through `rule_traits` (the same path as 〈ルール〉 traits), and expose both via effective_traits for matching “特徴に「X抗体」を持つ”.

Two genuine English-corpus errors with correct Japanese text were confirmed by images: BT24-056 デジップモン prints the single term 圧縮解凍 (English splits Zip/Unzip); BT14-098 DCDボム prints D-ブリガード (English empty). Neither needs an override when traits are copied from Japanese. Do not use the incorrect English fields to undo that result.

## Japanese form and attribute labels absent from the corpus, 2026-09-22

Corpus `form`/`attribute` fields contain English only (`Variable`, `Stnd./Appmon`, etc.), not the Japanese site's 形態/属性 fields. Japanese labels for engine Form/Attribute variants were checked directly at `https://digimoncard.com/cards/?search=true&card_no=<card-number>` on 2026-09-22 (**A**):

| Engine variant | Verbatim official Japanese field | Cards checked |
|---|---|---|
| `Attribute::Variable` | 属性「ヴァリアブル種」 | BT7-036 シューツモン、BT4-013 ヴリトラモン |
| `Form::AppStandard` | 形態「並/アプモン」 | BT21-009 ガッチモン |
| `Form::AppSuper` | 形態「超/アプモン」 | BT21-018 ドガッチモン |
| `Form::AppUltimate` | 形態「極/アプモン」 | BT21-023 |
| `Form::AppGod` | 形態「神/アプモン」；属性「ゴッド」 | AD1-005 ガイアモンACE |

The engine separates “並/アプモン” into traits “並” and “アプモン”, because card text references the latter through “特徴に「アプモン」を持つ” and the former by grade.


## BT18-086 has DP 0, 2026-09-23

The [official image](https://digimoncard.com/images/cardlist/card/BT18-086.png) explicitly prints DP 0; official HTML omits DP and the corpus originally had null. `crates/card-sync/data/print_overrides.json` corrects `site_value: null → value: 0` with source-value verification. Engine and local corpus agree; subsequent crawls apply the same correction. Q6242 also confirms a security battle after its security effect.


## Full-effect-text source corrections, 2026-09-27

`crates/engine-core/data/effect-text-source-overrides.json` records original-field hashes, replacement sources and complete field text. `tools/import-effect-text.mjs` requires renewed review when the corpus changes.

- EX10-016 English: the [current official EX10 list](https://en.digimoncard.com/cardlist/?category=508033&search=true) gives the Link effect as suspending two opposing Digimon; old world corpus text incorrectly said DP −6000. Link conditions/DP also follow the current list.
- BT12-030 Japanese: the text field duplicates end-of-attack; use the on-digivolution effect on the [official image](https://digimoncard.com/images/cardlist/card/BT12-030.png).
- BT7-091 Traditional Chinese: restore missing brackets from official Hong Kong HTML, preserving the sentence.
- EX3-057 Traditional Chinese: Hong Kong HTML still says 【消滅時】, while the Japanese image says 【進化時】. Translate the correct effect from the [Japanese list](https://digimoncard.com/cards/?search=true&card_no=EX3-057), classified as an independently reviewed unofficial translation.
- BT2-104 Traditional Chinese: Hong Kong HTML combines Main/Security in the security field and mislabels Main timing. Translate separate fields from the [Japanese list](https://digimoncard.com/cards/?search=true&card_no=BT2-104), retaining original/translation hashes for each and marking both unofficial.
- BT7-090 Simplified Chinese: restore the missing security sentence from the [official Simplified Chinese image](https://digimoncard-1258002530.file.myqcloud.com/DTCG/ch_BT7-090.png).
- BT25-085 Traditional Chinese: its official alternate-art entry contains the complete Digimon effect; fill the omission, with source URL recorded in the correction data.

- Owner-approved Traditional Chinese corrections derived from Japanese: ST6-04 corrects On Play/optional/cost 1 or 7; BT17-100 adds two inherited effects; BT23-044/067 correct play-cost reductions. These are not official Traditional Chinese corrections. Source data explicitly records `source_language: ja`, `translation: true`; see [final values, sources and review qualifications](../crates/engine-core/data/effect-text-source-overrides.json).

The shared source catalog delivers these corrections/translations as complete fields and binding-selected quotations. Official corrections do not receive an unofficial label. When existing alternate-art raw text differs, `card-text-source-prints.json` retains per-print target/source review snapshots and generates `corpus_prints`/`source_corpus_prints`. LM-020 English/Simplified Chinese P1 has verified correct official text and directly uses raw text without a translation note; P0 retains the independently reviewed translation. Changes to originals, existing alternate prints or new official translations require review before data updates. When an official translation appears, verify it, remove the corresponding unofficial overlay and update bindings/generated data. Old translations must not silently override new official text, and changing hashes alone cannot bypass review. [Source maintenance](card-data.md), [Frozen-evidence qualifications](../crates/engine-core/data/text-sources/README.md).

## Duplicate official paragraphs and misplaced fields, 2026-09-30

Corrections in `crates/card-sync/data/print_overrides.json` apply after parsing and before DB writes by number/language/print. Changed source values still require review. This is not frontend deduplication or a game-rule change.

- BT9-109 Traditional Chinese original/P2: official HTML duplicates the complete inherited text; same-site P1 and printed effects contain it once. Correct only the two faulty versions; P1/P3 remain unchanged. [Official list](https://hk.digimoncard.com/cardlist/?search=true&card_no=BT9-109).
- BT9-109 English original: the lower security field mistakenly repeats inherited text. Clear that field while retaining the genuine security effect in the upper full text. [Official image](https://world.digimoncard.com/images/cardlist/card/BT9-109.png).
- BT25-061 Traditional Chinese original/P1: move the Link effect inserted inside “數碼寶貝）” back after the explanation, changing only original-text order. [Official list](https://hk.digimoncard.com/cardlist/index.php?search=true&card_no=BT25-061).

[Formal bindings](../crates/engine-core/data/effect-text-bindings.json) and the [import guard](../tools/import-effect-text.mjs) maintain current quotation ranges. Crossing independent-effect boundaries is rejected; valid nested Granted quotations remain. Duplicate sources cause errors rather than automatic sentence deletion.

Complete publication fields and single-effect quotations serve different purposes. Details retain combined Main/Link text; effect selection, sources and logs quote the relevant effect ID. Link DP, Link conditions and independent Link effects are outside Main quotations even if the official site combines them in one field. Check each card's sections before setting binding endpoints; do not delete full text, change effect IDs or auto-truncate with a string classifier. Current BT24 Simplified Chinese/BT25 Traditional Chinese boundaries were checked against [official Simplified Chinese data](https://dtcgweb-api.digimoncard.cn/gamecard/gamecardmanager/weblist?page=1&limit=20&model=BT24-038) and [Hong Kong upper/lower fields](https://hk.digimoncard.com/cardlist/?search=true&card_no=BT25-056). Japanese images attached by the Hong Kong site corroborate Japanese sections only. API cache hits still attach current registry quotations; old replays without effect IDs retain full-text fallback.

## DUAL D is not a numeric play cost, 2026-09-30

The [official DUAL explanation](https://digimoncard.com/rule/revised/) says “ただし、登場コストは持たず登場させることはできません。” (**A**). DUAL has no play cost; the lower number is its Option use cost. ST23-09 prints D above and 5 below; do not copy 5 into play_cost. Corpus `play_cost: null` is correct and needs no crawler fill. The old card comment claiming shared numeric costs was removed. Existing shared entries still enforce normal/effect-play prohibitions.


## BT26-017 optional On Deletion play, 2026-10-09

[Official Japanese](https://digimoncard.com/cardlist/?card_no=BT26-017&search=true) explicitly says “登場できる”; English/Simplified Chinese also says may/可以, while Traditional Chinese omits 可以. Under source precedence, On Deletion play is optional: choose one eligible card or skip, not mandatory play. Displays retain each official language's original. **A**, direct card text; no new project ruling.

## EX13-036 Traditional Chinese upper-field extraction, 2026-10-09

The [current Hong Kong list](https://hk.digimoncard.com/cardlist/?card_no=EX13-036&search=true) contains Security/On Play and two digivolution effects in full. Old corpus extraction moved the 【安全區】 segment into security_effect and truncated digivolution sentences. The corrected formal corpus uses the page's verbatim complete upper field and empty security_effect. Full-text import uses the new formal corpus without a special source-clearing API. This is neither translation nor a rule change.

## Latest reprints and turn durations, 2026-10-18

For old/new printings, Comprehensive Rules 4.3 §2-1 requires the latest information; language differences then follow Japanese precedence. These checks concern reprints/language versions, not claimed official Errata announcements.

- EX4-024: the April 2024 Japanese special-match reprint and May 2024 English Evolution Cup reprint both omit “next”; the retrieved Traditional/Simplified Chinese official text retains it. Duration follows latest Japanese. Aligned Chinese values are explicitly unofficial translations derived from Japanese, retaining original official text and newer sources rather than claiming official Chinese corrections. Traditional Chinese line breaks also follow official br tags.
- P-095: LM-05 Japanese/Traditional/Simplified Chinese has complete new text without next, suppressing 【進化時】 before reducing DP; the official Japanese product release date is 2025-03-15. Actual English LM-05 still lists DP first joined by and, without Then/After. Retain that official English and do not invent a timing ruling for and. Execution follows latest Japanese; existing Main duration and suppression-first processing were already correct, and Security remains for the current turn.

The [formal corrections](../crates/engine-core/data/effect-text-source-overrides.json) retain complete values/qualifications for eleven fields across both cards, including source URLs, print differences and review provenance. Two EX4-024 fields are unofficial translations; the other nine use actual official reprint sources. Images on both sites are Japanese and corroborate Japanese only, regardless of the hosting site's language.

The same duration migration preserved all 55,187 bytes of formal four-language EffectText for 24 other cards. Some English text omits next (EX2-031, EX3-017, EX3-032, BT12-105, ST13-11), and BT25-057's English DUAL duration also differs from Japanese. Execution follows each card's current Japanese without rewriting official English to justify code. Find current text/sources through [Card data](card-data.md). This section does not claim an entire-pool review or absence of other language differences.


## EX10-023 English card list omits the ACE footer, 2026-10-18

The [official English list](https://world.digimoncard.com/cards/?card_no=EX10-023&search=true) omits Overflow text; its [official English image](https://world.digimoncard.com/images/cardlist/card/EX10-023.png?260529) prints Overflow(-5) and the loss-of-5-memory explanation in the ACE footer. This is a webpage/image source omission, not evidence that the parser stripped existing webpage text or a separate official erratum.

The existing effect-text-source-overrides mechanism appends the official English image footer after the complete original effect field. Original corpus, three formal EffectText entries and source-range positions remain unchanged. Overflow is still a Rule, not a new inherited effect or formal effect box. [Formal source, corrected value and review qualifications](../crates/engine-core/data/effect-text-source-overrides.json) remain; historical images/pages and before/after projection acceptance are retrievable from Git, without requiring local attachments.