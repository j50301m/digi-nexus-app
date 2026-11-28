# Official four-language terminology: authoring reference

Use each language's official card text/glossary for general terms. Verify card names, traits and quotations against that card's own text in that language; a corpus majority cannot override it. For conflicting sources, use this order: latest official corrections/explicit rulings/Card Q&A, then current Japanese text/rules, then other official languages. The en/hk/ja glossary PDFs (v230821) cover only through BT14; Simplified Chinese follows digimoncard.cn card faces. Check this table whenever UI text/PromptText uses game terms; research missing terms before inventing translations.

## Look up official usage

`node tools/count-official-terms.mjs LANGUAGE TERM [--regex]` reads only official corpus `storage/cards.jsonl`, using literal case-sensitive matching by default; `--regex` explicitly enables regex. It reports distinct card numbers/occurrences in the three effect fields, counts names separately and includes corpus hash, language coverage and examples. Missing/empty/malformed data or absent language data fails; `--self-test` checks counting contracts. It does not read card code, perform a per-card audit or join commit checks.

Examples: `node tools/count-official-terms.mjs zh-Hans '或更高等级'` and `node tools/count-official-terms.mjs ja 'アタック対象'`.

**Zero matches are a research clue, not automatic proof of an error.** Read the same card's four languages, current processing and official corrections; distinguish verbs, zone names, proper names and UI instructions. Simplified Chinese 安全 has zero effect-term occurrences, yet BT16-096's official name “警视厅公共安全部网络犯罪科第11搜查队数码宝贝犯罪对策小组” is valid. EX11-062's Japanese アタック対象 is valid without adding の. Traditional Chinese 刪除 may appear in official names; do not rename them to 消滅.

Dated counts and engine inventories below are historical snapshots, not current inventory or acceptance results. Only the current per-card reading record establishes full-pool wording coverage; literal searches or zero residual matches do not.

## Keywords (＜＞ / 《》 / ≪≫)

| engine tag | en | ja | zh-Hant | zh-Hans |
|---|---|---|---|---|
| Alliance | Alliance | 連携 | 聯手 | 联协 |
| ArmorPurge | Armor Purge | アーマー解除 | 解除裝甲 | 装甲解除 |
| ArtsDigivolve | Arts Digivolve | アーツ進化 | 技藝進化 | 技艺进化 |
| Ascension | Ascension | 天昇 | 昇天 | 升天 |
| Barrier | Barrier | 防壁 | 壁壘 | 屏障 |
| BlastDigivolve | Blast Digivolve | ブラスト進化 | BLAST進化 | 突风进化 |
| Blitz | Blitz | 進撃 | 進擊 | 进击 |
| Blocker | Blocker | ブロッカー | 格擋 | 阻挡者 |
| Collision | Collision | 衝突 | 衝突 | 冲突 |
| Decode | Decode | デコード | 解碼 | 解码 |
| Decoy | Decoy | デコイ | 誘餌 | 诱饵 |
| DigiBurst | Digi-Burst x | デジバースト x | 數碼爆裂 x | 数码爆裂 x |
| Digisorption | Digisorption -x | 吸収進化 -x | 吸收進化 -x | 吸收进化 -x |
| Engage | Engage | 急襲 | 突襲 | 急袭 |
| Evade | Evade | 回避 | 回避 | 回避 |
| Execute | Execute | エグゼキュート | 執行 | 处决 |
| Fortitude | Fortitude | 不屈 | 不屈 | 不屈 |
| Fragment | Fragment «x» | フラグメント «x» | 破碎 «x» | 碎片 <x> |
| Guard | Guard | 守護 | 守護 | 守护 |
| Iceclad | Iceclad | 氷装 | 冰裝 | 冰装 |
| Jamming | Jamming | ジャミング | 干擾 | 干扰 |
| LinkPlus | Link +x | リンク+x | 連線+x | 链接+x |
| MaterialSave | Material Save x | マテリアルセーブ x | 儲存資料 x | 素材保存 x |
| MindLink | Mind Link | マインドリンク | 意識連結 | 意识链接 |
| Overclock | Overclock | オーバークロック | 超頻 | 超频 |
| Overflow | Overflow «-x» | オーバーフロー «-x» | 數據溢位 «-x» | 溢出 <-x> |
| Partition | Partition | パーティション | 分裂 | 分裂 |
| Piercing | Piercing | 貫通 | 貫通 | 贯通 |
| Progress | Progress | プログレス | 提升 | 进程 |
| Raid | Raid | 突進 | 突進 | 突进 |
| Reboot | Reboot | 再起動 | 再起動 | 重启 |
| Recovery | Recovery +x ⟨Deck⟩ | リカバリー+x | 復活+x | 恢复+x〈卡组〉 |
| Retaliation | Retaliation | 道連れ | 同行 | 同归于尽 |
| Rush | Rush | 速攻 | 速攻 | 速攻 |
| Save | Save | セーブ | 儲存 | 保存 |
| Scapegoat | Scapegoat | スケープゴート | 替身 | 替罪 |
| SecurityAttack | Security A. +x | Sアタック+x | S攻擊+x | 安防攻击+x |
| Training | Training | トレーニング | 鍛鍊 | 训练 |
| Vortex | Vortex | ヴォルテクス | 渦旋 | 旋风 |
| Delay | Delay | ディレイ | 延遲 | 延迟 |
| DeDigivolve | De-Digivolve x | 退化x | 退化x | 退化x |
| Draw | Draw x | xドロー | x抽 | 抽x张卡 |
| UseReq | Use Req. | 使用条件 | 使用條件 | 使用条件 |
| Assembly (play mechanic) | Assembly -x | アセンブリ-x | 集結-x | 组装-x |

**SecurityAttack has official long/short forms across languages, except zh-Hans, which uses only 安防攻击.** §16-4 itself says `<Security A.>` (formerly `<Security Attack>`). Earlier printings used ＜Security Attack +x＞ / ≪セキュリティアタック+x≫ / 《安全區攻擊+x》; later ones use the table's abbreviations. Historical long/short counts are roughly split: en 154/181, ja 151/182, zh-Hant 153/181. **Prompts follow the specific card's printing**, not a majority abbreviation.

**Historical mistranslations: verify meaning before replacing a term.**
- 突進 was wrongly assigned to Rush; official Rush is 速攻, while Raid is 突進.
- 襲擊/襲撃/袭击 was an invented Raid translation.
- 同行 was wrongly assigned to Alliance; official Alliance is 聯手, while Retaliation is 同行.
- 反擊 was wrongly used for Retaliation; 反擊/反击 is valid for Counter timing only.
- 交戰/エンゲージ was invented for Engage; official forms are 突襲/急襲/急袭.
- Japanese ガード for Guard was guessed during table creation; official faces use ≪守護≫, verified on EX12-056/072 and corrected in 2026-07.

## Card types

Card types are common prompt nouns and a frequent source of divergence when Traditional/Simplified Chinese are translated independently from English. Use each official form.

| Concept | en | ja | zh-Hant | zh-Hans |
|---|---|---|---|---|
| Digimon card | Digimon card | デジモンカード | 數碼寶貝卡 | 数码宝贝卡牌 |
| Tamer card | Tamer card | テイマーカード | 馴獸師卡 | 驯兽师卡牌 |
| Option card | Option card | オプションカード | **行動卡** | 选项卡牌 |
| Digi-Egg card | Digi-Egg card | デジタマカード | 數碼蛋卡 | 数码蛋卡牌 |

Corpus counts: 4,399 cards in `storage/cards.jsonl`, across `effect`, `inherited_effect` and `security_effect`. **Card count means distinct card numbers**, recalculated on 2026-08-27. Earlier values counted (card, field) matches, double-counting a card that used the term in two fields; occurrence counts were already correct.

| Term | Occurrences | Cards (distinct numbers) |
|---|---|---|
| en Digimon card / Tamer card / Option card / Digi-Egg card | 1338 / 229 / 168 / 18 | 1123 / 210 / 129 / 18 |
| ja デジモンカード / テイマーカード / オプションカード / デジタマカード | 1338 / 229 / 170 / 18 | 1124 / 210 / 130 / 18 |
| zh-Hant 數碼寶貝卡 / 馴獸師卡 / **行動卡** / 數碼蛋卡 | 1332 / 229 / **170** / 30 | 1115 / 210 / **131** / 28 |
| zh-Hant **選項卡** | **0** | **0** |
| zh-Hans 数码宝贝卡牌 / 驯兽师卡牌 / 选项卡牌 / 数码蛋卡牌 | 1335 / 231 / 171 / 17 | 1113 / 211 / **130** / 17 |
| zh-Hans **行动卡** | **0** | **0** |

**Option uses different roots: Traditional Chinese 行動卡, Simplified Chinese 选项卡牌.** Official counts for zh-Hant 選項卡 and zh-Hans 行动卡 are both zero. On 2026-08-26, review found 127 invented 選項卡 occurrences in engine cards and three in `web/src/locales/zh-Hant.json`, alongside 26 correct 行動卡 occurrences. BT13-102 showed 行動卡 in its DB effect box and 選項卡 in the prompt of the same decision window; BT9-092's own official face explicitly prints 行動卡.

**Simplified Chinese card-type names end in 卡牌; Traditional Chinese generally uses 卡.** Simplified 选项卡/数码宝贝卡/驯兽师卡 without 牌 had zero official examples: all 171/171, 1335/1335 and 231/231 occurrences include it. Traditional counts were 行動卡 166 versus 行動卡片 4, 數碼寶貝卡 1327 versus 數碼寶貝卡片 5, and 馴獸師卡片 zero. The 2026-08-27 engine correction covered 129 选项卡 prompts (including 13 选项卡片), 556 数码宝贝卡, 82 驯兽师卡 and eight 数码蛋卡. `a_prompt_writes_the_official_term_for_its_language` uses `unless_followed_by` to prevent regressions, with a named exception for the different term 数码蛋卡组. The closing scan caught four additional misses: BT10-036 选项卡片, BT1-010 驯兽师卡, BT12-011 数码宝贝卡 and BT16-083 数码蛋卡. The resulting dated inventory was 152 选项卡牌 / 677 数码宝贝卡牌 / 98 驯兽师卡牌 / 13 数码蛋卡牌, with zero missing 牌. Three frontend zh-Hans entries were corrected that day, plus `play.act.useOption` from 使用选项 to 使用选项卡牌; `web/src/locales/official-terms.test.ts` guards them.

## Zones, states and verbs

| Concept | en | ja | zh-Hant | zh-Hans |
|---|---|---|---|---|
| Battle area | battle area | バトルエリア | 戰鬥區 | 战斗区 |
| Security stack | security stack | セキュリティ | 安全區 | 安防区 |
| Breeding area (Simplified uses 养成区, not 育成区) | breeding area | 育成エリア | 育成區 | **养成区** |
| Trash zone | trash | トラッシュ | 廢卡區 | 废弃区 |
| Deck | deck | デッキ | 卡組 | 卡组 |
| Digi-Egg deck (not 育成卡組) | Digi-Egg deck | デジタマデッキ | 數碼蛋卡組 | 数码蛋卡组 |
| Play/digivolution cost (language-specific terms below) | Play / Digivolution Cost | 登場／進化コスト | 登場消耗值／進化消耗值 | 登场费用／进化费用 |
| Hand | hand | 手札 | 手牌 | 手牌 |
| Memory (adjustment phrases below) | memory | メモリー | 記憶體 | **内存值** (all 1023/1023 内存 occurrences continue with 值) |
| Digivolution cards | digivolution cards | 進化元 | 進化元 | 进化源 |
| Inherited effect (not 繼承效果; Succession is a separate keyword) | inherited effect | 進化元効果 | 進化元效果 | 进化源效果 |
| Token (different Chinese forms) | Token | トークン | 指示物 | **替代卡** |
| Suspend (action) | suspend | レスト | 休息 (使…休息 / 置為休息) | 转换为休息状态 |
| Unsuspend | unsuspend | アクティブ | 置為活動狀態 | 转换为活跃状态 |
| Unsuspended | unsuspended | アクティブ | 活動狀態 | 活跃状态 |
| Suspended | suspended | レスト | 休息狀態 | 休息状态 |
| Trash (action) | trash | 破棄 | 廢除 | 丢弃 |
| Delete | delete | 消滅 | 消滅 | 消灭 |
| Battle | battle | バトル | 對戰 | 对战 |
| Attack target | attack target | アタックの対象／アタック対象 | 攻擊對象 | 攻击对象／攻击目标 |
| Blocking timing | blocking timing | ブロックタイミング | 格擋時間 | 阻挡时间 |
| Counter timing | Counter timing | カウンタータイミング | 反擊時間 | 反击时间 |
| Look at (distinct from §13 security check; adopted UI wording below) | Look at (§13 security check = check/checks) | 確認 (all 22 are look-at; §13 check = チェック) | Official: 確認 (22 look-at occurrences; 244 others mean §13 check); **project UI: 查看**, adopted below | Official: 确认 (all 25 are look-at); **project UI: 查看**, adopted below |

Official Traditional Chinese uses 休息, not 橫置 (zero examples), and the trashing verb 廢除, not 廢棄. Simplified Chinese uses 丢弃.

Attack targets also require independent language checks. On 2026-10-17, Simplified Chinese 攻击目标 appeared on 95 cards/96 times and 攻击对象 on 110 cards/118 times; both are valid. Zero Traditional Chinese 攻擊目標 examples does not ban Simplified 目标. EX11-062 directly supports Japanese アタック対象 without の.

**Memory and cost are different fields.** Memory is the shared gauge (historical zh-Hant 記憶體 964 / zh-Hans 内存值 1053 occurrences); cost is a card's printed play/digivolution/use cost (消耗值 4051 / 费用 4016). **Traditional Chinese and Japanese** do not combine these into one compound term; the following table applies only to those languages.

**English `memory cost` is official**: 347 occurrences/299 cards in `localizations.en`, including BT1-044 “without paying its memory cost”. Do not apply the following replacements to English.

| Former invented phrase | Language with zero official examples | Official form |
|---|---|---|
| 記憶體費用／記憶體消耗 | zh-Hant | 消耗值／進化消耗值 |
| 支付 N 記憶體 | zh-Hant | 記憶體-N (move the gauge)／耗費 N 消耗值 (pay a card cost) |
| メモリーコスト | ja | 登場コスト 524／進化コスト 333／使用コスト 76 |

**繼承效果 is invented and collides with another concept.** Official inherited-effect counts are `inherited effect` 29 / 進化元効果 30 / 進化元效果 30 / 进化源效果 30. 繼承效果/继承效果/インヘリット/下段 each had zero. 繼承/继承/継承 does exist as the BT26 Succession keyword on BT26-032/060/080/103, making the invented phrase misleading as well as unofficial.

**Cost terms differ between Chinese variants; the project once reversed both (corrected 2026-08-27).** Historical corpus counts:

| Term | zh-Hant | zh-Hans |
|---|---|---|
| 消耗值 | **4051**（登場消耗值 525／進化消耗值 340） | **0** |
| 費用／费用 | **1** (one in the entire corpus) | **4016**（登场费用 504／进化费用 262） |
| 花費／花费 | **0** | **0** |

Frontend `filter.cost`/`detail.cost` once reversed the languages (Traditional 費用, Simplified 消耗值). `play.memCost`/`play.mode.cost` used unsupported 消耗 in both, and `play.intent.DigivolveCost` used unsupported 花費/花费. Numeric play/digivolution/use costs use the appropriate official term. General processing costs such as suspension/trashing need semantic wording rather than blanket replacement with memory or numeric cost.

**Breeding: Traditional 育成區, Simplified 养成区.** Both occurred 99 times on the same 87 cards; Simplified 育成 had zero. Japanese 育成エリア occurred 119 times, so the 育成 root belongs to Japanese/Traditional Chinese only. Historically, 61 engine prompts and five frontend keys wrongly used 育成区 in Simplified Chinese.

**Phase names follow the official Hong Kong glossary's ■階段相關**: 活動階段/抽卡階段/育成階段/主要階段. 解疲勞, 孵育 and 抽牌 are invented (疲勞 had zero corpus examples). Simplified Chinese lacks that glossary; use its card-face roots, including 活跃 (658 examples) and 养成.

**The 的 in turn phrases reverses between Chinese variants.** Simplified Chinese always includes it: 方的回合 3409 / 方回合 zero. Traditional Chinese omits it: 方回合 3408 / 方的回合 zero. One needle covers all three pronouns without matching the opposite form. Historical engine errors were 275 missing 的 in Simplified and five extra 的 in Traditional; seven frontend zh-Hans keys (`play.timing.*`, `play.oppTurn`, `play.memTurnOpp`) had the same problem. A timing chip could say 对方回合结束时 next to the same card's official 【对方的回合结束时】.

**For a possibly missing 的, check each language's source and reread the card's context when counts are zero.** This is a language-specific convention, not stylistic preference. Before editing `(我方|對方|雙方)(的)?<noun>`, count both forms in the corresponding corpus language. If one is absent, distinguish matching semantics, proper names and official exceptions. Count the shortest noun unit (two characters); a longer string such as 對方的效果影響 may simply not occur. Count each language independently: 我方效果 has 72 Traditional examples and 对方效果 20 Simplified examples, both valid; Traditional 對方效果 had zero.

The same check applies to pronouns and word order. 己方 had zero in both languages, versus official 我方 at 8032 Traditional/8049 Simplified occurrences. 自己 had zero Simplified and only six Traditional occurrences, all 自己的<zone>. “Opponent's next turn” is 下一個對方回合 / 下个对方的回合 (181 each), not 對方下個回合/对方下个回合 (zero each); the pronoun follows “next”.

### Semantic distinctions to check while reading each card

Read the complete production implementation, all four prompts and each language's card text together. Searching one spelling and reporting zero remnants previously missed other forms. Current full-pool review does not substitute source-code searches/scripts for reading. Corpus lookup supplies clues; human per-card reading records establish coverage.

| Pattern | Shape | Examples (official counts) |
|---|---|---|
| Missing/extra 的 | `(我方\|對方\|雙方)(的)?<two-character noun>` | Traditional 方回合 3408 / 方的回合 0; Simplified reverses this |
| Word order | Same characters in different positions | Traditional 下一個 224 / 下個 **0**; Simplified 下个 224 / 下一个 **0** |
| Fixing only one Chinese variant | One corrected, one retaining the other language's form | 安全區 ↔ 安防区, 育成區 ↔ 养成区, 下面 ↔ 下方 |
| Verb choice | Correct noun, invented verb | Traditional 無法為活動狀態 93 / 變成活動狀態 **0**; 起立/豎起/打出 zero in both languages |
| Mixed pronouns | UI second-person voice mixed with card text | 你方/己方 zero in both; official text uses 我方. UI 你的 is a separate register |

**Term guards also check test PromptText inside src.** Card-file `#[cfg(test)]` blocks and `*_tests.rs` were once excluded because fixtures were not player text, but later cards copied their wording. Adding fixtures to TERM_RULES on 2026-09-01 caught Traditional 安防區 in grouped_role_decisions_tests.rs and Simplified 驯兽师卡 missing 牌 in deferred_leave_and_placement_tests.rs. Whether a name exists on a real card is separate: `a_shared_prompt_names_only_what_some_card_prints` still excludes fixtures.

**Waiving payment is different from a zero cost.** Use the official 不需耗費消耗值 / 不支付费用 forms rather than claiming the cost becomes zero. Preserve explicit zero-setting effects such as EX2-055. Keep general processing costs separate from numeric costs.

**Security wording differs by Chinese variant.** Historical effect-term counts: Traditional 安全區 2332 / 安防 zero; Simplified 安防 2553 / 安全 zero. Proper names are checked separately: BT16-096's Simplified name includes 公共安全. ST3-15 once used 安全攻擊/安全攻击 in both prompt columns (zero official examples), while its own faces print 《安全區攻擊-3》/《安防攻击-3》.

**Look-at verb: owner decision 2026-08-24; count split corrected 2026-08-25.** Official Traditional Chinese uses 確認, but of 266 occurrences only **22 on 22 cards** mean look-at; the other **244 mean §13 security check**. Look-at examples include “確認我方安全區卡片全部的內容”, “確認對方全數手牌” and “確認我方卡組最上面的卡片” on BT1-087/BT11-042/BT11-088/BT13-012/BT5-060/BT22-007/BT9-034. Check examples include “進行確認安全區的張數±1”, “確認過的行動卡” and “此數碼寶貝確認對方的安全區時”; English uses check/checks and Japanese チェック (242 occurrences/230 cards). The 22 look-at cards exactly match Japanese 確認's 22-card set. Simplified 确认 appears 25 times on 25 cards, all look-at: those 22 affirmative cases plus BT14-075/EX10-059/EX6-059's negative “不确认手牌内容”. Simplified 查看 occurs once, negatively; all four Traditional 查看 occurrences are negative 不查看 on BT13-033/BT14-075/EX10-059/EX6-059. **The project's Chinese UI deliberately uses 查看** because 確認 already labels confirmation buttons, including EX6-011's “不選素材直接確認＝放棄” precedent. Japanese/English retain 確認/Look at. Existing BT13-012/BT13-092/EX3-029/BT18-037/BT11-088 PromptText consistently uses 查看. To reproduce the historical classification, scan the three effect fields per language; Traditional contexts matching 確認安全區/進行確認/確認過的/確認的張數, or the nine check-trigger cards BT12-088/BT16-033/BT20-005/BT20-052/BT20-055/BT22-080/EX11-041/EX11-043/EX5-053, yield 244 checks, leaving 22 look-at cases. Compare those individually with the Japanese 確認 set.

### Memory and DP adjustment phrases

Card text usually uses adjustment phrases rather than bare nouns. The character 值 attaches to opposite nouns in Traditional and Simplified Chinese.

| Concept | en | ja | zh-Hant | zh-Hans |
|---|---|---|---|---|
| Memory +N | gain N memory | メモリー+N (some cards use メモリーを+N / メモリーを-N; **no gain-verb form**, 得る has zero examples) | 記憶體+N | 内存值+N |
| DP +N | +N DP | DP+N | DP值+N | DP+N |

Corpus counts: 4,399 cards, the three effect fields; **cards means distinct card numbers**, recalculated 2026-08-27:

| Term | Occurrences | Cards (distinct numbers) | Notes |
|---|---|---|---|
| zh-Hant 記憶體+ | 643 | 613 | Adjustment forms among 934 記憶體 occurrences |
| zh-Hant **點記憶體** | **0** | **0** | Official text does not use the classifier 點 |
| zh-Hant 記憶 (without 體) | 1 | 1 | Sole exception; do not copy as a default |
| zh-Hant DP值+ | 666 | 635 | Correct in-sentence adjustment |
| zh-Hant DP+ (bare) | 57 | 57 | Almost all are 〈連線〉 labels “[連線狀態] DP+N”, not in-sentence wording |
| zh-Hans 内存值+ | 643 | 613 | Mirrors Traditional's 643. Earlier 1053/911 counted 内存 including name, not adjustments; under this table's three-field definition that term is 1023/881 |
| zh-Hans **点内存** | **0** | **0** | Official text does not use the classifier 点 |
| zh-Hans DP+ | 722 | 689 | |
| zh-Hans **DP值+** | **0** | **0** | Simplified 值 attaches to memory, not DP |

**Official adjustment phrases do not use 點/点.** 獲得 1 點記憶體 and 获得 1 点内存 are invented (zero each), as are 記憶體點/内存点 and 記憶體值. Traditional 值 belongs with DP, not memory. All four patterns are guarded by `a_prompt_writes_the_official_term_for_its_language`'s TERM_RULES.

**Japanese uses symbols, not a gain verb.** メモリーを1得る, メモリーも1得る and 1メモリー獲得 each had zero examples; 獲得 appeared zero times on 4,399 Japanese faces. Official メモリー+N had 508 examples, with some older メモリーを+N する and payment メモリーを-N することで. All 167 メモリーを occurrences were followed by +, -, プラス or 相手側, never a number. On 2026-08-27, BT3-094/096 showed the same defect in Traditional 點記憶體, Simplified 点内存 and Japanese メモリーを1得る, after an earlier pass fixed only Chinese. TERM_RULES now covers メモリーを/メモリーも/メモリー獲得. Payment likewise uses Nコスト支払うことで or メモリーを-Nすることで, not メモリーをN支払って.

**値/值 placement must be checked per language.** Traditional: DP值+3000 and 記憶體+1. Simplified: DP+3000 and 内存值+1. Copying the neighboring language reverses both.

**English uses +3000 DP, not DP +3000**, as in “get +3000 DP for the turn”; Japanese uses DP+3000.

**Historical engine correction, 2026-08-27**: 24 N 點記憶體, 24 N 点内存, five 記憶體值 and two 記憶體點/内存点 prompts became official adjustment forms, guarded against recurrence. The same round corrected 81 Japanese phrases: 51 メモリーを N 得る/得て, 16 メモリーを N つ得る, one メモリーも 1 得る, two メモリー獲得, two メモリーを N 失う and nine payment variants メモリーを N 支払って/減らして/まで支払う.

**Phrase corrections on 2026-08-27** also covered 72 Traditional 獲得 N 記憶體, 111 Simplified 内存 without 值 and six frontend keys in the play.memory/play.event.memoryChanged family. Because 記憶體 itself is official, TermRule gained `require_before`: a match counts only when immediately preceding text, excluding an optional numeric amount, ends in the specified verb. This catches 記憶體 directly after 獲得 without flagging 613 valid 記憶體+1 phrases. A wider window would falsely flag “使其獲得「【消滅時】記憶體+2」的效果”. Of the 111 Simplified cases, 33 were not 获得 N 内存: 内存费用/内存消耗 became 费用 (official 不支付费用/可以支付3费用); 支付 N 内存 became 费用 for BT12-092 or 内存值-N for BT3-086/087's 可将内存值-3; 失去 N 内存 became 内存值-N; 将内存设为对方侧 3 became 将内存值移动到对方的 3 for BT17-101. Match the operation, not just the verb.

### Under a card

Ordinary under-card placement uses Traditional 下面 and Simplified 下方. This is distinct from the deck/security top-bottom tables and deserves its own entries.

| Concept | en | ja | zh-Hant | zh-Hans |
|---|---|---|---|---|
| Under this Tamer | under this Tamer | このテイマーの下に | 放置在此馴獸師**下面** | 置于此驯兽师**的下方** |
| As its bottom digivolution card | as its bottom digivolution card | 進化元の一番下に | 進化元**最下面** | 进化源**最下方** |

Corpus counts: 4,399 cards, three effect fields; **cards means distinct numbers**, recalculated 2026-08-27:

| Term | Occurrences | Cards (distinct numbers) |
|---|---|---|
| zh-Hant 下面 (all) | 1557 | 1207 |
| zh-Hant **下方** (all) | **2** | **2** |
| zh-Hant 馴獸師下面 | 241 | 187 |
| zh-Hant 進化元最下面 | 31 | 30 |
| zh-Hans 下方 (all) | 1516 | 1188 |
| zh-Hans **下面** (all) | **0** | **0** |

**The convention and guards are bidirectional.** Traditional 下方 and Simplified 下面/上面 have mirrored deny rules. Simplified counts were 上方 1471 / 下方 1516 versus 上面/下面 zero. Fixing only Traditional left ten Simplified uses of Traditional 上面/下面 when only the first guard existed. The deck-position table covers the Simplified forms; the added count here is 上方 1471 / 上面 zero.

**Traditional 下方 had two official exceptions**, BT5-094/EX2-028's 進化元最下方; 31 other cards use 進化元最下面. General location prompts follow the table, but quotations retain those cards' own words. Neither erase minority examples nor rewrite quotations by majority vote.

**Historical engine correction, 2026-08-27**: 465 Traditional prompts (486 occurrences) became 下面 and are protected by the term guard. Two needed semantic changes: EX8-028's 置為最下方安全區卡 describes a destination and became 放置在安全區下面; EX12-077's location menu follows its own 進化元上面/下面 wording. Ten Simplified 上面/下面 occurrences in BT18-022/023, BT23-018, ST24-06/10/11, common.rs and under_cards.rs became 上方/下方, with both mirror rules added. Three frontend keys (`play.zone.underTamer`, `play.zone.under`, `play.group.glowingDawnUnderTamer`) were corrected and guarded that day. `online.guard.verifyBody`'s 下方按鈕 describes UI position, not a game term; its named frontend exemption must match exactly once and fails when stale.

**Always identify the language column in engine counts.** A historical backlog claimed 464 Traditional-context lines containing 下方, but an unsegmented line count included correct Simplified text. Recounting 7,300 PromptText slots found 下方: Traditional 0 / Simplified 854; 下面: Traditional 851 / Simplified 0. The inaccurate count misdirected an entire follow-up task.

Traditional 上方 also had zero official examples; the dated slot recount found 56 engine prompts. Corrections require individual deck/security context, not blanket substitution. This is historical inventory, not current backlog.

### Deck top and bottom

**Traditional Chinese is not a symmetric top/bottom pair: wording depends on taking versus returning cards.** Use the table instead of inferring symmetry.

| Concept | en | ja | zh-Hant | zh-Hans |
|---|---|---|---|---|
| Deck top: taking/revealing/looking | the top N card(s) of your deck | デッキの上から | 卡組**最**上面 | 卡组**最**上方 |
| Deck top: destination | (to) the top of the deck | デッキの上に | 卡組上面 (**without 最**)  | 卡组**最**上方 |
| Deck bottom: destination | (to) the bottom of the deck | デッキの下に | 卡組下面 (**without 最**)  | 卡组**最**下方 |

The corpus had no official Traditional 從…卡組下面 for taking cards from the deck bottom. Before writing such a prompt, verify that the actual rules operation exists.

**Historical counts**: three effect fields in `storage/cards.jsonl`, from the 4,289-card corpus on 2026-08-06. The 2026-08-21 recrawl expanded it to 4,399. Counts below were not recalculated, but each zero-occurrence/never-used finding was individually rechecked against that newer corpus and still held.

| Term | Occurrences | Cards | Usage |
|---|---|---|---|
| zh-Hant 卡組**最**上面 | **562** | 536 | Taking 561 (“從我方卡組最上面翻開N張卡片”) + looking 1; **returning 0** |
| zh-Hant 卡組上面 | **91** | 86 | Returning 57; 從卡組上面…背面朝上放置 31; Digi-Egg deck 2; draw 1 |
| zh-Hant 卡組下面 | **532** | 500 | All returning; **taking 0** |
| zh-Hant 卡組最下面 | **0** | 0 | Not used officially in the checked corpus |
| zh-Hans 卡组**最**上方 | **653** | 590 | Taking 596 + returning 57; same phrase for both |
| zh-Hans 卡组上方 | **203** | 199 | **203/203 are draws** |
| zh-Hans 卡组**最**下方 | **518** | 489 | All returning |
| zh-Hans 卡组下方 | **1** | 1 | ST23-09 only, an official wording inconsistency |
| ja デッキの上 | 646 | 581 | Taking/returning share it; neither adds 最 |
| ja デッキの下 | 535 | 503 | Same distinction |

English has no single fixed phrase, and possessives differ between taking and returning. Taking uses `the top N card(s) of your deck`: 450 `top N cards of your deck` and 69 `top card of your deck`, versus zero `of the deck`. Bare `top of your deck`/`top of the deck` had 34/23 examples. Returning more often uses `the bottom of the deck` (358) than `of your deck` (155); paired wording is `to the top or bottom of the deck` (17).

**Traditional asymmetry:** taking from the top uses 最, but deck-bottom return does not. 卡組最下面 had zero official occurrences; invented symmetry is wrong. Simplified uses 最 on both sides, 最上方/最下方. Do not infer one language from the other.

**Traditional taking and returning also differ at the top.** All 562 卡組最上面 examples were taking, with zero returns. Top return uses 放回卡組上面 (57), including 22 paired 只放回卡組上面或下面. A top/bottom return prompt should say **放回卡組上面或下面**, not 放回卡組最上面或下面.

**Simplified 卡组上方 is not interchangeable with 卡组最上方.** All 203 occurrences were draws, mostly keyword reminder text “（从我方的卡组上方抽取1张卡牌）”. The same Traditional/Japanese sentences omit direction: “（從我方的卡組中抽取1張卡片）” / “（自分のデッキからカードを1枚引く）”, explaining the single Traditional example in that context. Do not add a directional term to Traditional draw text.

**Substring trap: Digi-Egg decks.** 數碼蛋卡組上面/下面 and 数码蛋卡组最上方/最下方 match literal deck searches (six Traditional/five Simplified examples) but refer to the Digi-Egg deck. Check the prefix before replacing anything.

**Official exception: ST23-09.** Its Simplified DUAL text says “放回到其卡组下方”, the only such example; Traditional has 卡組下面, Japanese デッキの下に戻す, and the other 518 Simplified examples use 卡组最下方. General prompts use 卡组最下方; quotations preserve ST23-09's own sentence.

**Historical prompt/location mapping**, not a current residual list. Identify the actual zone and operation before applying semantic wording. Read the whole card to confirm usage.

| Historical invented wording | Corpus occurrences | Replacement |
|---|---|---|
| 卡組頂／卡組頂端／卡組頂部 | 0 | Taking: 卡組最上面; returning: 卡組上面 |
| 卡組底部 | 0 | 卡組下面 |
| 卡组顶／卡组顶端／卡组顶部 | 0 | 卡组最上方 |
| 卡组底部 | 0 | 卡组最下方 |

### Security top and bottom

Traditional Chinese again uses 最 when taking, not at a destination, but **security has taking and destination forms on both sides**. Do not copy the deck table's bottom row, which covered only return. Taking from the bottom of security requires 安全區最下面, not 安全區下面.

| Concept | en | ja | zh-Hant | zh-Hans |
|---|---|---|---|---|
| Security top: taking/trashing/adding/turning over | your (opponent's) top security card ／ the top card of your security stack | セキュリティを上から | 安全區**最**上面 | 安防区**最**上方 |
| Security top: destination | on top of your security stack ／ as the/your top security card | セキュリティの上に | 安全區上面 (**without 最**) | 安防区**最**上方 (destination also 安防区的最上方) |
| Security bottom: taking/trashing/adding | your bottom security card | セキュリティを下から | 安全區**最**下面 | 安防区**最**下方 |
| Security bottom: destination | at the bottom of your security stack ／ as the/your bottom security card | セキュリティの下に | 安全區下面 (**without 最**) | 安防区**最**下方 (destination also 安防区的最下方) |
| Top or bottom: taking (paired) | the top or bottom card of your security stack ／ your top or bottom security card | セキュリティを上か下から | 安全區上面或下面 (**neither side includes 最**) | 安防区最上方或最下方 |
| Top or bottom: destination (paired) | at the top or bottom of your security stack | セキュリティの上か下に | 安全區（的）上面或下面 | 安防区最上方或最下方 |

**Historical counts**: three effect fields in the 4,289-card corpus of 2026-08-06. The 2026-08-21 recrawl expanded it to 4,399; counts were not recalculated, but each zero-occurrence/never-used finding was individually rechecked and retained.

| Term | Occurrences | Cards | Usage |
|---|---|---|---|
| zh-Hant 安全區**最**上面 | **287** | 264 | All taking (trash/add to hand/turn face up); **destination 0** |
| zh-Hant 安全區上面 | **58** | 54 | Destination 42, paired-taking 上面或下面 11, single-sided taking 5 (official omission of 最, below) |
| zh-Hant 安全區的上面 | 8 | 7 | All paired destinations 放置在…的上面或下面 |
| zh-Hant 安全區上 (bare) | 58 | 54 | All destinations: old Recovery reminder 取N張卡片放在安全區上 40; 背面朝上放置在…安全區上 18 |
| zh-Hant 安全區**最**下面 | **18** | 18 | All taking (trash/add to hand); **destination 0** |
| zh-Hant 安全區下面 | **71** | 68 | All destinations 放置在…下面; **taking 0** |
| zh-Hant 安全區下 (bare) | 2 | 2 | Destinations P-023/RB1-019 背面朝上放置在…安全區下; rare variant, not a default |
| zh-Hant 最上方／上方／最下方／下方／頂端／頂部／底部 | **0** | 0 | Not used officially in this context |
| zh-Hans 安防区**最**上方 | **396** | 344 | Taking 304 + destination 92; same phrase |
| zh-Hans 安防区的最上方 | 18 | 17 | All destinations |
| zh-Hans 安防区**最**下方 | **64** | 58 | Taking 18 + destination 46; same phrase |
| zh-Hans 安防区的最下方 | 27 | 27 | All destinations |
| zh-Hans 上方／下方 (without 最), 顶端／顶部／底部 | **0** | 0 | Not used officially here; zone name is 安防区, with 安全区 zero |
| ja セキュリティを上から | 290 | 266 | Taking; six further interrupted variants still use を…上から, e.g. BT16-100 セキュリティを3枚になるまで上から破棄 |
| ja セキュリティの上に | 98 | 93 | Destination |
| ja セキュリティを下から | 18 | 18 | Taking |
| ja セキュリティの下に | 73 | 70 | Destination |
| ja セキュリティを上か下から | 11 | 11 | Paired taking |
| ja セキュリティの上か下に | 10 | 9 | Paired destination |
| ja 一番上／一番下 | **0** | 0 | Zero in security text, but the official Japanese glossary uses them outside security: ≪アーマー解除≫ “進化元の**一番上**にあったカード” (`docs/glossary/glossary-ja.txt:598`), ≪セーブ≫ “そのカードをテイマーの**一番下**に置く” (`:606-607`). Valid for digivolution/Tamer-under stacks and their inspection hints, not security wording |

Japanese grammar distinguishes taking **を…から** from destination **の…に**, with no extra directional superlative. Cross-language counts corroborate each other: bottom-taking hant 18 = hans 18 = ja 18; bottom-destination hant 71+2 = hans 46+27 = ja 73; top-destination hant 42+8+58 = ja 98+10 = 108.

English mainly uses attributive top/bottom security card: `top security card(s)` 188 (26 destination `as the/your top security card`, others trash/add), `the top (N) card(s) of X security stack` 116 and `from the top of X security stack` six. Top destinations also use `on (the) top of X security stack` 71, often Recovery reminder text. Bottom destinations use `as the/your bottom security card` 54 or `at/to the bottom of X security stack` 19; taking uses `trash/add your bottom security card` 21. Paired forms: `the top or bottom card of X security stack` eight, `your top or bottom security card` eight, `at the top or bottom of X security stack` five. Unlike decks, possessives almost always use your/their/its owner's; `of the security stack` occurred only once, P-146. Do not copy deck-bottom English's usual `of the deck`.

**安全區最下面 and 安全區下面 are not free variants:** taking uses 最下面 (18/18), destinations 下面 (71/71). BT21-095 demonstrates both: “從我方**安全區最下面**將1張卡片加入手牌。之後，將這張卡片正面朝上放置在**安全區下面**。” Japanese matches: “セキュリティ**を下から**1枚手札に加える。その後、このカードをセキュリティ**の下に**表向きで置く”. Other taking examples: BT18-082 “從我方安全區最下面廢除1張卡片，即不會離開”, EX9-072 “從我方安全區最下面將1張卡片加入手牌”. Destinations: BT14-038 “將這張卡片放置在我方安全區下面”, EX4-060 “將此數碼寶貝背面朝上放置在安全區下面”.

**Differences from the deck table:**

1. Traditional security uses 面, not 方. 安全區最上方 and similar 方 forms had zero official examples; 方 belongs to Simplified 安防区最上方/最下方. The engine once had 73 invented 安全區最上方 occurrences.
2. Bottom-taking exists for security (18 examples), always with 最. The deck table's lack of bottom-taking does not permit dropping it here.
3. Paired 上面或下面 omits 最 even for taking: eleven taking and ten destination examples. Japanese distinguishes を上か下から / の上か下に.
4. Simplified uses 最上方/最下方 for both taking and destination; 安防区上方/下方 without 最 had zero. The 的 variants 安防区的最上方/最下方 (45) occur only as destinations.
5. Old Recovery reminder text used bare 放在安全區上 (40), later 放置在安全區上面. New engine prompts use the latter rather than spreading bare 安全區上/下.

**Five official Traditional one-sided taking examples omit 最:** BT16-100, BT23-043 twice, BT23-045 and EX11-031 say 從我方安全區上面…. Matching Japanese セキュリティを上から1枚… corresponds to 安全區最上面 on BT20-050/052/055/086 and EX11-037/041/043/064; all five Simplified counterparts use 最上方. General prompts follow the taking/destination table; quotations keep each card's own wording instead of majority-normalizing it.

**Historical engine-to-official mapping**, measured on 2026-08-06 across engine-core/src and web/src; all occurrences were in the engine and web had zero. These counts explain the old correction, not current residual work:

| Historical invented wording | Sites | Official occurrences | Replacement |
|---|---|---|---|
| 安全區最上方 | 73 | 0 | Taking → **安全區最上面**; destination → **安全區上面** |
| 安全區頂端 | 24 | 0 | Same; inspect each context |
| 安全區頂部 | 15 | 0 | Same |
| 安全區上方 | 7 | 0 | Same; omitted from the original background table |
| 安全區頂 (bare, e.g. 安全區頂張/安全區頂卡) | 3 | 0 | Same, restructuring the sentence: 安全區頂張 → 安全區最上面1張卡片; previously omitted |
| 安全區底部 | 13 | 0 | Taking → **安全區最下面**; destination → **安全區下面** |
| 安全區最下方 | 20 | 0 | Same; previously omitted, including destination misuse such as BT23_045.rs 放到安全區最下方 → 安全區下面 |
| 安防区顶端 | 24 | 0 | **安防区最上方**, taking and destination alike |
| 安防区顶部 | 14 | 0 | 安防区最上方 |
| 安防区顶 (bare) | 3 | 0 | 安防区最上方; previously omitted |
| 安防区底部 | 12 | 0 | **安防区最下方** |

Traditional context rule: **taking a card out of security or turning it over uses 最; placing a card into security does not.**

- Taking verbs: 廢除, 加入手牌, 翻開, 確認, 翻成正面/背面朝上; form 從…安全區最上面/最下面….
- Destination verbs: 放置在, 放到, 置於; form 放置在…安全區上面/下面.
- Paired top/bottom: 從安全區上面或下面廢除… and 放置在安全區（的）上面或下面 both omit 最.
- Even correctly spelled historical sites (安全區最上面 27 / 上面 six / 最下面 seven / 下面 five) require context checks.

The historical 113 Simplified 安防区最上方 and 33 安防区最下方 occurrences already used official forms and were retained. The initial count of 111 preceded two additional sites.

### Levels, bounds and deletion

Exact levels, upper bounds and lower bounds are not interchangeable. Use each language's forms; Traditional/Japanese 以下/以上 cannot be copied mechanically into Simplified Chinese.

| Concept | en | ja | zh-Hant | zh-Hans |
|---|---|---|---|---|
| Exactly Lv.N | level N | Lv.N | Lv.N | Lv.N |
| Lv.N or lower | level N or lower | Lv.N以下 | Lv.N以下 | 等级不高于Lv.N |
| Lv.N or higher | level N or higher | Lv.N以上 | Lv.N以上 | Lv.N或更高等级 |
| Delete | delete | 消滅させる and appropriate conjugations | 消滅 | 消灭 |

Literal three-effect-field counts on 2026-10-17: Simplified 等级不高于Lv. appeared on 430 cards/490 times, 或更高等级 on 77/80, and 等级不低于 on 0/0. BT9-082 says Lv.4或更高等级; do not invent 不低于 for symmetry. English level 3 or lower appeared on 13/13. Japanese 削除, Traditional 刪除 and Simplified 删除 each had zero as effect verbs; their deletion families covered 1,551/1,552/1,551 cards. Name matches do not count as effect terminology.

等级 is not banned: preserve Simplified BT6-088 无视等级要求, BT7-029 等级相同 and variable upper bounds on BT8-042/BT13-109. Traditional P-204 quotes the name 等級獸 in an effect; do not rewrite it as a level phrase. Names can appear inside effect fields, so field identity alone does not decide semantics.

English Lv.N remains valid in identifiers such as printed digivolution requirements, DigiXros materials and Partition conditions. Ordinary effect narration/questions use level N. Do not blanket-rewrite data fields, legitimate names, complete official text or verbatim HeadingRef quotations. ST14-02 asks to delete an opposing Digimon exactly level 3/Lv.3, not level 3 or lower.

### Ordering and arbitrary quantities

Traditional 任意順序 and Simplified 自选顺序 describe ordering. Do not replace ordinary selection's 任意數量/任意数量 with ordering terms. Quantities follow actual min/max, decline eligibility and the card's own text; UI instructions need not pretend to be verbatim quotations.

### Revealing cards

| Concept | en | ja | zh-Hant | zh-Hans |
|---|---|---|---|---|
| Reveal (deck/security/hand) | reveal | オープン | 翻開 | 翻开 |

**Whole-corpus counts in `storage/cards.jsonl`, 2026-08-01:**

| | Official reveal family | Official 公開 family |
|---|---|---|
| ja | **オープン 440 cards** | **公開 0 cards** |
| zh-Hans | **翻开 440 cards** | **公开 0 cards** |
| zh-Hant | **翻開 437 cards** | 公開 3 cards（BT12-048／BT13-046／EX4-023） |

At that corpus check, Japanese/Simplified Chinese faces never used 公開/公开: deck, security and hand all used オープン/翻开.

**Traditional exceptions are per card, not per zone.** An old plan incorrectly inferred deck/security = 翻開 and hand = 公開. BT7-043 says “從我方手牌中，可以**翻開**1張綠色數碼寶貝卡”; BT7-045/P-077 also use 翻開 for hand. Traditional hand cases were four 翻開 versus three 公開: official translations themselves vary. Follow the individual card. Even languages on one card can differ: BT12-048 uses Traditional 公開 but Simplified 翻开.

When writing PromptText, use that card's wording in the corresponding corpus language. If no card sentence covers an engine-step instruction, use the table's default.

### Also treated as

| Concept | en | ja | zh-Hant | zh-Hans |
|---|---|---|---|---|
| Additional identity | also treated as | としても扱う | 也可視為 | 也视为 |
| While revealed from the deck | while revealed from the deck | デッキからオープンされている間 | 從卡組翻開時 | 从卡组被翻开的期间 |

Traditional says 也**可**視為; Simplified says 也视为. Do not normalize away that difference.

Verbatim sources: BT17-068 梅菲斯獸, “在這張卡片從卡組翻開時，這張卡片**也可視為**Lv.6” / “このカードがデッキから**オープンされている間**、このカードはLv.6**としても扱う**”; BT15-060 奧米卡獸, “這張卡片的名稱**也可視為**「奧米加獸」”.

**This adds identity rather than replacing it**: original level/name remains simultaneously valid. See CONTEXT.md's identity-while-revealed contract.

### Text mentions

| Concept | en | ja | zh-Hant | zh-Hans |
|---|---|---|---|---|
| Mentions X in text | with [X] in its text / w/[X] in text | 「X」の記述がある | 有記載「X」 | 记述有"X" |

**Scope under Q6379/Q5822:** all printed name/traits/effects/inherited effects/Rule/security text, not only effect boxes. A card with the relevant trait also counts as mentioning it (Q6051), even if the word is not printed.

Whether a card has a text mention is the same in every zone; see CONTEXT.md. Implementation: `crates/engine-core/src/internals/card_text.rs`.

Additional adopted wording: Simplified memory is 内存值; Traditional affirmative unsuspension is 置為活動狀態 (negative forms follow each official card); Simplified unsuspend phase is 激活阶段.

## Keywords added in Ver.4.2

Comprehensive Rules Ver.4.2 (2026/08/18) added two keywords. Japanese names are in §16-46/§16-47; all four official forms can be checked against BT26-010/BT26-032 in `storage/cards.jsonl`.

| engine tag | en | ja | zh-Hant | zh-Hans |
|---|---|---|---|---|
| Detach | Detach | 分離 | 分離 | 分离 |
| Succession | Succession | 継承 | 繼承 | 继承 |

## Banned and restricted cards: tournament terms

| Concept | en | ja | zh-Hant | zh-Hans |
|---|---|---|---|---|
| Banned card | Banned Card | 禁止カード | 禁止卡 | 禁止卡 |
| Restricted card (one copy) | Restricted Card | 制限カード（１） | 限制卡 | 限制卡 |
| Banned combination | — (descriptive sentence) | 禁止ペア | — (descriptive sentence) | — (descriptive sentence) |

- These terms come from official page titles/notices, not card-face corpus. The Hong Kong rules link says “關於**禁止・限制卡**的通知”; its dedicated page redirected to unified-language rules content in 2026-07, providing no finer terminology.
- No official English/Chinese coined equivalent for 禁止ペア was found. Use a descriptive sentence such as “A 與 B 不可放入同一副卡組”, not an invented 禁止配對 label.
- The authoritative list for this project is the Japanese digimoncard.com/rule/restriction_card/ section “現在適用されているカード一覧”. Snapshot: `crates/restriction/data/restriction_list.json`, regenerated by `cargo run -p card-sync --bin restriction-sync`.

## Mandatory and optional processing: §15-4-3 picker labels

| Concept | en | ja | zh-Hant | zh-Hans |
|---|---|---|---|---|
| Mandatory activation, §15-9-1 | Mandatory | 強制処理 | 強制發動 | 强制发动 |
| Optional activation, §15-9-2 | Optional | 任意処理 | 可選擇發動 | 可选择发动 |
| Decline the optional section, activation under §15-4-1 | Don't activate | 発動しない | 不發動效果 | 不发动效果 |

- These labels derive from rulebook terminology, not card-face corpus. English Mandatory comes from keyword entries in §16, such as §16-27 Fortitude. Japanese uses §15-9-1 強制処理 and §16-27-3 “≪不屈≫は**強制処理**です。” (official Japanese PDF checked 2026-08-25).
- **Chinese labels are the owner's 2026-08-25 decision.** There is no official Chinese comprehensive rulebook, the through-BT14 glossary lacks this pair, and the corpus has no 強制 in this sense. Original decision: 「我想使用"強制發動"，因為這是沒辦法拒絕的發動的 使用強制比較有感覺」. The labels build on official 發動/发动. 可選擇發動/可选择发动 came from the approved two-section mock's lower heading that day and is also an owner decision. Japanese 任意処理 is verbatim §15-9-2/§16-43-3; English Optional is §16-43.
- **Don't-activate label, original owner decision:** 「“跳過此區 ”文案可以改為“不發動效果”嗎？因為有一個按鈕是讓引擎自己排順序，“跳過此區”過於中性，不知道是讓引擎選還是不發動，直接寫“不發動效果”最清楚」. The Chinese labels follow that decision. English/Japanese derive from the official activation verb: activate in §15-4-1, and 発動 in §15-4-1/§15-9. Card-face 発揮しない means a card's effect does not apply, a different subject/meaning, so it is not used here. Historical English corpus counts were **372 cards** using activate and **33** using can't activate. Earlier 175/36 values were wrong: 175 counted lowercase only, missing sentence-initial Activate; 36 was unreproducible. **Do not add all/どれも**: this button controls only the lower section. The whole-menu decline button `play.decision.reactionDecline` intentionally differs: Activate none / どれも発動しない / 都不發動 / 都不发动.
- Reproduce the dated count against the three English effect fields in `storage/cards.jsonl` with the following command; current corpus results may differ:

  ```bash
  python3 - <<'EOF'
  import json, re
  n = c2 = 0
  for line in open('storage/cards.jsonl'):
      en = (json.loads(line)['localizations'].get('en') or {})
      t = " ".join(str(en.get(k) or "") for k in ('effect','inherited_effect','security_effect'))
      n += bool(re.search(r'activate', t, re.I)); c2 += bool(re.search(r"can'?t activate", t, re.I))
  print(n, c2)   # -> 372 33
  EOF
  ```
- **Parenthesized headings, original owner decision:** 「甲 "強制發動（只能選先後）" 這樣好了 我覺得用連結線 很像中文的 "一"」. CJK em-dash lines were rejected in this label family because they resemble 一. Upper headings: 強制發動（只能選先後） / 强制发动（只能选先后） (verbatim decision), Mandatory (order only) / 強制処理（順番のみ選択） (official headword plus UI qualifier, not a rules term). Lower headings use only 可選擇發動 / 可选择发动 / Optional / 任意処理; the button below already explains itself.
- Consumers are the two §15-4-3 picker section headings and decline button. `web/src/features/battle/pickerSections.test.ts` fixes four locale keys including `play.decision.pendingMandatorySection` and rejects any U+2014/U+2015/U+FF0D/U+2500 long line. The guard evolved from paired —— to single em/horizontal bars, then fullwidth hyphen/box-drawing line. Engine `triggers.rs::the_picker_title_carries_no_cjk_em_dash` checks the same set for the dialog title. `PendingEffectView.mandatory` determines sections and the section-scoped decline boundary.
