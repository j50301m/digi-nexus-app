p_189("P-189") {
PLAY: PromptRef("Play 1 card with the [LIBERATOR] trait and a play cost of 4 or less from your hand or trash without paying the cost?", "自分の手札かトラッシュから、特徴に「リベレイター」を持つ登場コスト4以下のカード1枚をコストを支払わずに登場させる？", "從我方手牌或廢卡區，將1張擁有「界放者」特徵、登場消耗值4以下的卡片不需耗費消耗值登場？", "从我方手牌或废弃区，不支付费用登场1张拥有“界放者”特征且登场费用不高于4的卡牌？"),
}

p_191("P-191") {
DP_REDUCE: PromptRef("Choose 1 of your opponent's Digimon to get -4000 DP for each of your Digimon with the [Olympos XII] trait, for the turn.", "ターン終了まで、特徴に「オリンポス十二神」を持つ自分のデジモン1体ごとにDP-4000する相手のデジモン1体を選ぶ。", "選擇對方1隻數碼寶貝，在回合結束前，我方每有1隻擁有「奧林匹斯十二神族」特徵的數碼寶貝，使其DP值-4000。", "选择对方1只数码宝贝，直到回合结束为止，我方场上每存在1只拥有“奥林匹斯十二神族”特征的数码宝贝，使其DP-4000。"),
DELETE: PromptRef("Choose your opponent's Digimon whose combined DP is at or below this effect's DP deletion maximum (base 7000 DP) to delete.", "この効果のDP上限（基本DP7000）までのDP合計になるように相手のデジモンを選び、消滅させる。", "選擇對方數碼寶貝並消滅，其合計DP值須在此效果DP值上限（基本為7000）以內。", "选择对方数码宝贝并消灭，其DP合计不高于此效果DP上限（基础为7000）。"),
ATTACK: PromptRef("Choose 1 of your Digimon to attack, or decline.", "アタックする自分のデジモンを選ぶか、発揮しない。", "選擇要攻擊的我方1隻數碼寶貝，或不發揮。", "选择要攻击的我方1只数码宝贝，或不发动。"),
DNA: PromptRef("Choose [GraceNovamon] in your hand and 2 of your qualifying Digimon for DNA digivolution, or decline.", "手札の「グレイスノヴァモン」とジョグレス進化する自分のデジモン2体を選ぶか、発揮しない。", "選擇手牌中的「優雅新星獸」和我方2隻可合體進化的數碼寶貝，或不發揮。", "选择手牌中的“优雅新星兽”及我方2只可合步进化的数码宝贝，或不发动。"),
}

p_192("P-192") {
HAND: PromptRef("Choose 1 card in your hand to trash", "破棄する自分の手札1枚を選ぶ", "選擇要廢除的我方手牌1張", "选择要丢弃的我方1张手牌"),
TRASH: PromptRef("Trash 1 card in your hand to delete 1 of your opponent's level 4 or lower Digimon?", "自分の手札1枚を破棄し、Lv.4以下の相手のデジモン1体を消滅させる？", "廢除我方手牌1張，消滅對方1隻Lv.4以下的數碼寶貝？", "丢弃我方的1张手牌，消灭对方1只等级不高于Lv.4的数码宝贝？"),
TARGET: PromptRef("Choose 1 of your opponent's level 4 or lower Digimon to delete", "消滅させるLv.4以下の相手のデジモン1体を選ぶ", "選擇要消滅的對方1隻Lv.4以下的數碼寶貝", "选择要消灭的对方1只等级不高于Lv.4的数码宝贝"),
}

p_193("P-193") {
HAND: PromptRef("Choose 1 card with the [Composite] or [Wicked God] trait from your hand to trash.", "破棄する自分の手札の特徴に「合成型」/「邪神型」を持つカード1枚を選ぶ。", "選擇要廢除的我方手牌中1張擁有「合成型」/「邪神型」特徵的卡片。", "选择要丢弃的我方手牌中1张拥有“合成型”/“邪神型”特征的卡牌。"),
TRASH: PromptRef("Trash 1 card with the [Composite] or [Wicked God] trait from your hand to draw 2, then place this card in the battle area?", "自分の手札の特徴に「合成型」/「邪神型」を持つカード1枚を破棄し、2ドローした後、このカードをバトルエリアに置く？", "廢除我方手牌中1張擁有「合成型」/「邪神型」特徵的卡片，2抽後將此卡片放置在戰鬥區？", "丢弃我方手牌中1张拥有“合成型”/“邪神型”特征的卡牌，抽2张卡后将此卡牌置于战斗区？"),
DELETE: PromptRef("Delete 1 of your [Millenniummon] to play 1 Digimon card with the [Wicked God] trait from your hand or trash without paying the cost?", "自分の「ミレニアモン」1体を消滅させ、自分の手札かトラッシュから特徴に「邪神型」を持つデジモンカード1枚をコストを支払わずに登場させる？", "消滅我方1隻「千年獸」，使我方手牌或廢卡區中1張擁有「邪神型」特徵的數碼寶貝卡不需耗費消耗值登場？", "消灭我方1只“千年兽”，并从我方手牌或废弃区中，不支付费用登场1张拥有“邪神型”特征的数码宝贝卡牌？"),
TARGET: PromptRef("Choose 1 of your Millenniummon to delete.", "消滅させる自分のミレニアモン1体を選ぶ。", "選擇要消滅的我方1隻千年獸。", "选择要消灭的我方1只千年兽。"),
PLAY: PromptRef("Choose 1 Digimon card with the [Wicked God] trait from your hand or trash to play without paying the cost.", "コストを支払わずに登場させる、自分の手札かトラッシュの特徴に「邪神型」を持つデジモンカード1枚を選ぶ。", "選擇要不需耗費消耗值登場的我方手牌或廢卡區中1張擁有「邪神型」特徵的數碼寶貝卡。", "选择要不支付费用登场的我方手牌或废弃区中1张拥有“邪神型”特征的数码宝贝卡牌。"),
DELAY_PROMPT: PromptRef("Trash this Option to activate Delay?", "このオプションを破棄してディレイを発揮する？", "廢除這張行動卡以發揮延遲？", "丢弃此选项卡牌以发动延迟？"),
}

p_195("P-195") {
PLAY: PromptRef("Play 1 [Elecmon] from your hand without paying the cost?", "自分の手札から「エレキモン」1枚をコストを支払わずに登場させる？", "從我方手牌將1張「艾力獸」不需耗費消耗值登場？", "从我方手牌不支付费用登场1只“艾力兽”？"),
HOST: PromptRef("Choose 1 of your Digimon to digivolve into [Aegiomon] in your hand without paying the cost, or decline", "自分の手札の「アイギオモン」にコストを支払わずに進化する自分のデジモン1体を選ぶ（発揮しないこともできる）", "選擇要不需耗費消耗值進化成我方手牌中「埃癸奧獸」的我方1隻數碼寶貝，或不發揮", "选择要不支付费用进化成我方手牌中“埃奎奥兽”的我方1只数码宝贝，或不发动"),
EVOLUTION_CARD: PromptRef("Choose 1 [Aegiomon] in your hand", "自分の手札の「アイギオモン」1枚を選ぶ", "選擇我方手牌中的1張「埃癸奧獸」", "选择我方手牌中的1张“埃奎奥兽”"),
MODE: PromptRef("Choose 1 effect to activate.", "発揮する効果1つを選ぶ。", "選擇要發揮的1種效果。", "选择要发动的1个效果。"),
MODE_PLAY: PromptRef("Play [Elecmon]", "「エレキモン」を登場", "「艾力獸」登場", "“艾力兽”登场"),
MODE_EVOLVE: PromptRef("Digivolve into [Aegiomon]", "「アイギオモン」に進化", "進化成「埃癸奧獸」", "进化成“埃奎奥兽”"),
}

p_196("P-196") {
EVOLVE: PromptRef("Digivolve this Digimon into a Digimon card with the [Sea Beast] or [TS] trait in your hand without paying the cost?", "このデジモンを自分の手札の特徴に「海獣型」/「TS」を持つデジモンカードにコストを支払わずに進化させる？", "將此數碼寶貝不需耗費消耗值進化成我方手牌中擁有「海獸型」/「TS」特徵的數碼寶貝卡？", "不支付费用将此数码宝贝进化成我方手牌中拥有“海兽型”/“TS”特征的数码宝贝卡牌？"),
EVOLUTION_CARD: PromptRef("Choose 1 Digimon card with the [Sea Beast] or [TS] trait in your hand to digivolve into.", "進化先の自分の手札の特徴に「海獣型」/「TS」を持つデジモンカード1枚を選ぶ。", "選擇要進化成的我方手牌中1張擁有「海獸型」/「TS」特徵的數碼寶貝卡。", "选择要进化成的我方手牌中1张拥有“海兽型”/“TS”特征的数码宝贝卡牌。"),
}

p_197("P-197") {
EVOLVE: PromptRef("Digivolve this Digimon into a Digimon card with the [Angel] or [TS] trait in your hand without paying the cost?", "このデジモンを手札の特徴に「天使型」/「TS」を持つデジモンカードにコストを支払わずに進化する？", "將此數碼寶貝不需耗費消耗值進化成手牌中擁有「天使型」/「TS」特徵的數碼寶貝卡？", "不支付费用将此数码宝贝进化成手牌中拥有“天使型”/“TS”特征的数码宝贝卡牌？"),
EVOLUTION_CARD: PromptRef("Choose 1 Digimon card with the [Angel] or [TS] trait in your hand to digivolve into.", "手札の特徴に「天使型」/「TS」を持つデジモンカード1枚を選ぶ。", "選擇手牌中1張擁有「天使型」/「TS」特徵的數碼寶貝卡。", "选择手牌中1张拥有“天使型”/“TS”特征的数码宝贝卡牌。"),
TARGET: PromptRef("Choose 1 opposing Digimon to give -2000 DP for the turn.", "ターン終了までDP-2000する相手のデジモン1体を選ぶ。", "選擇要在回合結束前DP值-2000的對方1隻數碼寶貝。", "选择要直到回合结束为止DP-2000的对方1只数码宝贝。"),
}

p_198("P-198") {
EVOLVE: PromptRef("Digivolve this Digimon into a Digimon card with the [Fallen Angel] or [TS] trait in your hand without paying the cost?", "このデジモンを自分の手札の特徴に「堕天使型」か「TS」を持つデジモンカードにコストを支払わずに進化させる？", "將此數碼寶貝不需耗費消耗值進化成我方手牌中擁有「墮天使型」或「TS」特徵的數碼寶貝卡片？", "不支付费用将此数码宝贝进化成我方手牌中拥有“堕天使型”或“TS”特征的数码宝贝卡牌？"),
EVOLUTION_CARD: PromptRef("Choose 1 Digimon card with the [Fallen Angel] or [TS] trait in your hand", "自分の手札の特徴に「堕天使型」か「TS」を持つデジモンカード1枚を選ぶ", "選擇我方手牌中1張擁有「墮天使型」或「TS」特徵的數碼寶貝卡片", "选择我方手牌中1张拥有“堕天使型”或“TS”特征的数码宝贝卡牌"),
}

p_199("P-199") {
TARGET: PromptRef("Choose 1 of your Digimon to give +3000 DP for the turn.", "ターン終了までDP+3000する自分のデジモン1体を選ぶ。", "選擇要在回合結束前DP值+3000的我方1隻數碼寶貝。", "选择要直到回合结束为止DP+3000的我方1只数码宝贝。"),
SUSPEND: PromptRef("Suspend this Tamer to reduce the play cost by 1?", "このテイマーをレストさせ、支払う登場コストを1減らす？", "使此馴獸師休息，耗費登場消耗值-1？", "将此驯兽师转换为休息状态，并使需支付的登场费用-1？"),
}

p_200("P-200") {
TARGET: PromptRef("Choose 1 opposing Digimon to suspend.", "レストさせる相手のデジモン1体を選ぶ。", "選擇要休息的對方1隻數碼寶貝。", "选择要转换为休息状态的对方1只数码宝贝。"),
SUSPEND: PromptRef("Suspend this Tamer to reduce the digivolution cost by 1?", "このテイマーをレストさせ、支払う進化コスト-1にする？", "使此馴獸師休息，耗費進化消耗值-1？", "将此驯兽师转换为休息状态，并使需支付的进化费用-1？"),
}

p_201("P-201") {
ADD: PromptRef("Choose 1 revealed card with [Belphemon] or [Gizmon] in its text to add to the hand", "手札に加える「ベルフェモン」か「ギズモン」の記述がある、オープンしたカード1枚を選ぶ", "從翻開的卡片中，選擇要加入手牌的1張有記載「貝爾菲獸」或「基茲獸」的卡片", "从翻开的卡牌中，选择要加入手牌的1张记述有“贝尔菲兽”或“基兹兽”的卡牌"),
HAND: PromptRef("Choose 1 hand card to trash.", "破棄する自分の手札1枚を選ぶ。", "選擇要廢除的我方手牌1張。", "选择要丢弃的我方1张手牌。"),
TRASH: PromptRef("Trash 1 card in your hand to suspend 1 of your opponent's Digimon?", "自分の手札1枚を破棄し、相手のデジモン1体をレストさせる？", "廢除我方手牌1張，使對方1隻數碼寶貝休息？", "丢弃我方的1张手牌，将对方1只数码宝贝转换为休息状态？"),
TARGET: PromptRef("Choose 1 opposing Digimon to suspend.", "レストさせる相手のデジモン1体を選ぶ。", "選擇要使其休息的對方1隻數碼寶貝。", "选择要转换为休息状态的对方1只数码宝贝。"),
}

p_203("P-203") {
TRASH: PromptRef("Trash 1 Option card in either battle area to give this Digimon ＜Piercing＞ and ＜Security A. +1＞ for the turn?", "バトルエリアのオプションカード1枚を破棄し、ターン終了まで、このデジモンは≪貫通≫と≪Sアタック+1≫を得る？", "廢除任一戰鬥區1張行動卡，在回合結束前，此數碼寶貝獲得《貫通》和《S攻擊+1》？", "丢弃任一战斗区1张选项卡牌，直到回合结束为止，此数码宝贝获得《贯通》和《安防攻击+1》效果？"),
OPTION: PromptRef("Choose 1 Option in either battle area to trash.", "破棄するバトルエリアのオプション1枚を選ぶ。", "選擇要廢除的任一戰鬥區1張行動卡。", "选择要丢弃的任一战斗区1张选项卡牌。"),
DEGENERATE: PromptRef("Choose 1 opposing Digimon to De-Digivolve 1.", "退化1する相手のデジモン1体を選ぶ。", "選擇要退化1的對方1隻數碼寶貝。", "选择要退化1的对方1只数码宝贝。"),
TARGET: PromptRef("Choose 1 of your opponent's Digimon to prevent it from digivolving or attacking players until their turn ends.", "相手のデジモン1体を選び、相手のターン終了まで進化できずプレイヤーにアタックできなくする。", "選擇對方1隻數碼寶貝，使其在對方回合結束前無法進化、無法攻擊玩家。", "选择对方1只数码宝贝，使其直到对方的回合结束为止无法进化且无法攻击玩家。"),
}

p_228("P-228") {
COST: PromptRef("Pay the printed cost to resolve this effect?", "記載された条件を実行して効果を発揮する？", "支付卡面所述費用並發揮效果？", "支付此效果的费用并发动效果？"),
HOST: PromptRef("Choose 1 of your Digimon to digivolve into a level 6 or lower [LIBERATOR] trait card in your hand with the digivolution cost reduced by 3, or skip.", "手札の特徴に「リベレイター」を持つLv.6以下のカードに支払う進化コスト-3で進化させる自分のデジモン1体を選ぶか、スキップする。", "選擇我方1隻數碼寶貝，以耗費進化消耗值-3進化成手牌中擁有「界放者」特徵Lv.6以下的卡片，或略過。", "选择我方1只数码宝贝，以需支付的进化费用-3进化成手牌中拥有“界放者”特征且等级不高于Lv.6的卡牌，或跳过。"),
EVOLVE: PromptRef("Choose 1 level 6 or lower card with the [LIBERATOR] trait in your hand to digivolve into with the digivolution cost reduced by 3.", "支払う進化コスト-3で進化する、手札の特徴に「リベレイター」を持つLv.6以下のカード1枚を選ぶ。", "選擇手牌中1張擁有「界放者」特徵Lv.6以下的卡片，以耗費進化消耗值-3進化。", "选择手牌中1张拥有“界放者”特征且等级不高于Lv.6的卡牌，以需支付的进化费用-3进化。"),
PICK: PromptRef("Choose the card specified by this effect.", "この効果が指定するカードを選ぶ。", "選擇此效果指定的卡片。", "选择此效果指定的卡牌。"),
DELETE: PromptRef("Choose 1 eligible opposing Digimon to delete.", "消滅させる対象の相手のデジモン1体を選ぶ。", "選擇要消滅的對方1隻符合條件數碼寶貝。", "选择要消灭的对方1只符合条件数码宝贝。"),
DELAY: PromptRef("Trash this Option in the battle area to activate its Delay effect?", "バトルエリアのこのオプションを破棄してディレイ効果を発揮する？", "廢除戰鬥區的此行動卡並發揮《延遲》效果？", "丢弃战斗区的此选项卡牌并发动《延迟》效果？"),
GATE: PromptRef("Activate this optional effect?", "この任意効果を発揮する？", "發揮此可選擇效果？", "发动此可选择效果？"),
FIRST: PromptRef("Choose 1 revealed Digimon card with the [Ice-Snow] trait to add to your hand.", "手札に加える、オープンした特徴に「氷雪型」を持つデジモンカード1枚を選ぶ。", "選擇翻開卡片中1張擁有「冰雪型」特徵的數碼寶貝卡加入手牌。", "选择翻开卡牌中1张拥有“冰雪型”特征的数码宝贝卡牌加入手牌。"),
SECOND: PromptRef("Choose 1 revealed card with the [LIBERATOR] trait to add to your hand.", "手札に加える、オープンした特徴に「リベレイター」を持つカード1枚を選ぶ。", "選擇翻開卡片中1張擁有「界放者」特徵的卡片加入手牌。", "选择翻开卡牌中1张拥有“界放者”特征的卡牌加入手牌。"),
GROUP_FIRST: HeadingRef("[Ice-Snow] trait Digimon card", "特徴に「氷雪型」を持つデジモンカード", "擁有「冰雪型」特徵的數碼寶貝卡", "拥有“冰雪型”特征的数码宝贝卡牌"),
GROUP_SECOND: HeadingRef("[LIBERATOR] trait card", "特徴に「リベレイター」を持つカード", "擁有「界放者」特徵的卡片", "拥有“界放者”特征的卡牌"),
WINDOW: PromptRef("Choose the revealed cards to add to your hand.", "手札に加えるオープンしたカードを選ぶ。", "選擇加入手牌的翻開卡片。", "选择加入手牌的翻开卡牌。"),
}

p_229("P-229") {
COST: PromptRef("Pay the printed cost to resolve this effect?", "記載された条件を実行して効果を発揮する？", "支付卡面所述費用並發揮效果？", "支付此效果的费用并发动效果？"),
HOST: PromptRef("Choose 1 of your Digimon to digivolve, or skip", "進化させる自分のデジモン1体を選ぶ（スキップ可）", "選擇要進化的我方1隻數碼寶貝，或略過", "选择要进化的我方1只数码宝贝，或跳过"),
EVOLVE: PromptRef("Choose 1 level 6 or lower card with the [LIBERATOR] trait in your hand to digivolve into with the digivolution cost reduced by 3", "自分の手札から、支払う進化コスト-3で進化する、特徴に「リベレイター」を持つLv.6以下のカード1枚を選ぶ", "從我方手牌，選擇要耗費進化消耗值-3進化成的1張擁有「界放者」特徵Lv.6以下的卡片", "从我方手牌，选择要以需支付的进化费用-3进化成的1张拥有“界放者”特征且等级不高于Lv.6的卡牌"),
PICK: PromptRef("Choose the card specified by this effect.", "この効果が指定するカードを選ぶ。", "選擇此效果指定的卡片。", "选择此效果指定的卡牌。"),
DELETE: PromptRef("Choose 1 eligible opposing Digimon to delete.", "消滅させる対象の相手のデジモン1体を選ぶ。", "選擇要消滅的對方1隻符合條件數碼寶貝。", "选择要消灭的对方1只符合条件数码宝贝。"),
DELAY: PromptRef("Trash this Option in the battle area to activate its Delay effect?", "バトルエリアのこのオプションを破棄してディレイ効果を発揮する？", "廢除戰鬥區的此行動卡並發揮《延遲》效果？", "丢弃战斗区的此选项卡牌并发动《延迟》效果？"),
GATE: PromptRef("Activate this optional effect?", "この任意効果を発揮する？", "發揮此可選擇效果？", "发动此可选择效果？"),
FIRST: PromptRef("Choose 1 revealed Digimon card with the [Puppet] trait to add to your hand", "オープンしたカードから、手札に加える特徴に「パペット型」を持つデジモンカード1枚を選ぶ", "從翻開的卡片中選擇1張擁有「玩偶型」特徵的數碼寶貝卡片加入手牌", "从翻开的卡牌中选择1张拥有“玩偶型”特征的数码宝贝卡牌加入手牌"),
SECOND: PromptRef("Choose 1 revealed card with the [LIBERATOR] trait to add to your hand", "オープンしたカードから、手札に加える特徴に「リベレイター」を持つカード1枚を選ぶ", "從翻開的卡片中選擇1張擁有「界放者」特徵的卡片加入手牌", "从翻开的卡牌中选择1张拥有“界放者”特征的卡牌加入手牌"),
GROUP_FIRST: HeadingRef("[Puppet] trait Digimon card", "特徴に「パペット型」を持つデジモンカード", "擁有「玩偶型」特徵的數碼寶貝卡", "拥有“玩偶型”特征的数码宝贝卡牌"),
GROUP_SECOND: HeadingRef("[LIBERATOR] trait card", "特徴に「リベレイター」を持つカード", "擁有「界放者」特徵的卡片", "拥有“界放者”特征的卡牌"),
WINDOW: PromptRef("Choose the revealed cards to add to your hand.", "手札に加えるオープンしたカードを選ぶ。", "選擇加入手牌的翻開卡片。", "选择加入手牌的翻开卡牌。"),
}

p_230("P-230") {
COST: PromptRef("Pay the printed cost to resolve this effect?", "記載された条件を実行して効果を発揮する？", "支付卡面所述費用並發揮效果？", "支付此效果的费用并发动效果？"),
HOST: PromptRef("Choose 1 of your Digimon to digivolve, or skip.", "進化させる自分のデジモン1体を選ぶか、スキップする。", "選擇要進化的我方1隻數碼寶貝，或略過。", "选择要进化的我方1只数码宝贝，或跳过。"),
EVOLVE: PromptRef("Choose 1 level 6 or lower card with the [LIBERATOR] trait in your hand to digivolve into with the digivolution cost reduced by 3.", "進化コスト-3で進化する、自分の手札の特徴に「リベレイター」を持つLv.6以下のカード1枚を選ぶ。", "選擇要耗費進化消耗值-3進化成的我方手牌中1張擁有「界放者」特徵Lv.6以下的卡片。", "选择要以需支付的进化费用-3进化成的我方手牌中1张拥有“界放者”特征且等级不高于Lv.6的卡牌。"),
PICK: PromptRef("Choose the card specified by this effect.", "この効果が指定するカードを選ぶ。", "選擇此效果指定的卡片。", "选择此效果指定的卡牌。"),
DELETE: PromptRef("Choose 1 eligible opposing Digimon to delete.", "消滅させる対象の相手のデジモン1体を選ぶ。", "選擇要消滅的對方1隻符合條件數碼寶貝。", "选择要消灭的对方1只符合条件数码宝贝。"),
DELAY: PromptRef("Trash this Option in the battle area to activate its Delay effect?", "バトルエリアのこのオプションを破棄してディレイ効果を発揮する？", "廢除戰鬥區的此行動卡並發揮《延遲》效果？", "丢弃战斗区的此选项卡牌并发动《延迟》效果？"),
GATE: PromptRef("Activate this optional effect?", "この任意効果を発揮する？", "發揮此可選擇效果？", "发动此可选择效果？"),
FIRST: PromptRef("Choose the first matching revealed card.", "1組目の対象のオープンしたカードを選ぶ。", "選擇第一組符合條件的翻開卡片。", "选择第一组符合条件的翻开卡牌。"),
SECOND: PromptRef("Choose 1 card with the [LIBERATOR] trait to add to your hand.", "手札に加える特徴に「リベレイター」を持つカード1枚を選ぶ。", "選擇要加入手牌的1張擁有「界放者」特徵的卡片。", "选择要加入手牌的1张拥有“界放者”特征的卡牌。"),
GROUP_FIRST: HeadingRef("card with [Royal Base] in its text", "「ローヤルベース」の記述があるカード", "有記載「皇家基地」的卡片", "记述有“皇家基地”的卡牌"),
GROUP_SECOND: HeadingRef("[LIBERATOR] trait card", "特徴に「リベレイター」を持つカード", "擁有「界放者」特徵的卡片", "拥有“界放者”特征的卡牌"),
WINDOW: PromptRef("Choose the revealed cards to add to your hand.", "手札に加えるオープンしたカードを選ぶ。", "選擇加入手牌的翻開卡片。", "选择加入手牌的翻开卡牌。"),
}

p_231("P-231") {
COST: PromptRef("Pay the printed cost to resolve this effect?", "記載された条件を実行して効果を発揮する？", "支付卡面所述費用並發揮效果？", "支付此效果的费用并发动效果？"),
HOST: PromptRef("Choose 1 of your Digimon to digivolve into a level 6 or lower [LIBERATOR] trait card in your hand with the digivolution cost reduced by 3, or skip.", "手札の特徴に「リベレイター」を持つLv.6以下のカードに支払う進化コスト-3で進化させる自分のデジモン1体を選ぶか、スキップする。", "選擇我方1隻數碼寶貝，以耗費進化消耗值-3進化成手牌中擁有「界放者」特徵Lv.6以下的卡片，或略過。", "选择我方1只数码宝贝，以需支付的进化费用-3进化成手牌中拥有“界放者”特征且等级不高于Lv.6的卡牌，或跳过。"),
EVOLVE: PromptRef("Choose 1 level 6 or lower card with the [LIBERATOR] trait in your hand to digivolve into with the digivolution cost reduced by 3.", "支払う進化コスト-3で進化する、手札の特徴に「リベレイター」を持つLv.6以下のカード1枚を選ぶ。", "選擇手牌中1張擁有「界放者」特徵Lv.6以下的卡片，以耗費進化消耗值-3進化。", "选择手牌中1张拥有“界放者”特征且等级不高于Lv.6的卡牌，以需支付的进化费用-3进化。"),
PICK: PromptRef("Choose the card specified by this effect.", "この効果が指定するカードを選ぶ。", "選擇此效果指定的卡片。", "选择此效果指定的卡牌。"),
DELETE: PromptRef("Choose 1 eligible opposing Digimon to delete.", "消滅させる対象の相手のデジモン1体を選ぶ。", "選擇要消滅的對方1隻符合條件數碼寶貝。", "选择要消灭的对方1只符合条件数码宝贝。"),
DELAY: PromptRef("Trash this Option in the battle area to activate its Delay effect?", "バトルエリアのこのオプションを破棄してディレイ効果を発揮する？", "廢除戰鬥區的此行動卡並發揮《延遲》效果？", "丢弃战斗区的此选项卡牌并发动《延迟》效果？"),
GATE: PromptRef("Activate this optional effect?", "この任意効果を発揮する？", "發揮此可選擇效果？", "发动此可选择效果？"),
FIRST: PromptRef("Choose 1 revealed Digimon card with the [Cyborg] or [Machine] trait to add to your hand.", "手札に加える、オープンした特徴に「サイボーグ型」/「マシーン型」を持つデジモンカード1枚を選ぶ。", "選擇翻開卡片中1張擁有「生化型」/「機械型」特徵的數碼寶貝卡加入手牌。", "选择翻开卡牌中1张拥有“改造型”/“机械型”特征的数码宝贝卡牌加入手牌。"),
SECOND: PromptRef("Choose 1 revealed card with the [LIBERATOR] trait to add to your hand.", "手札に加える、オープンした特徴に「リベレイター」を持つカード1枚を選ぶ。", "選擇翻開卡片中1張擁有「界放者」特徵的卡片加入手牌。", "选择翻开卡牌中1张拥有“界放者”特征的卡牌加入手牌。"),
GROUP_FIRST: HeadingRef("[Cyborg] or [Machine] trait Digimon card", "特徴に「サイボーグ型」/「マシーン型」を持つデジモンカード", "擁有「生化型」/「機械型」特徵的數碼寶貝卡", "拥有“改造型”/“机械型”特征的数码宝贝卡牌"),
GROUP_SECOND: HeadingRef("[LIBERATOR] trait card", "特徴に「リベレイター」を持つカード", "擁有「界放者」特徵的卡片", "拥有“界放者”特征的卡牌"),
WINDOW: PromptRef("Choose the revealed cards to add to your hand.", "手札に加えるオープンしたカードを選ぶ。", "選擇加入手牌的翻開卡片。", "选择加入手牌的翻开卡牌。"),
}

p_232("P-232") {
COST: PromptRef("Pay the printed cost to resolve this effect?", "記載された条件を実行して効果を発揮する？", "支付卡面所述費用並發揮效果？", "支付此效果的费用并发动效果？"),
HOST: PromptRef("Choose 1 of your Digimon to digivolve, or skip", "進化させる自分のデジモン1体を選ぶ（スキップ可）", "選擇要進化的我方1隻數碼寶貝，或略過", "选择要进化的我方1只数码宝贝，或跳过"),
EVOLVE: PromptRef("Choose 1 level 6 or lower card with the [LIBERATOR] trait in your hand or trash to digivolve into with the digivolution cost reduced by 3", "自分の手札かトラッシュから、支払う進化コスト-3で進化する、特徴に「リベレイター」を持つLv.6以下のカード1枚を選ぶ", "從我方手牌或廢卡區，選擇要耗費進化消耗值-3進化成的1張擁有「界放者」特徵Lv.6以下的卡片", "从我方手牌或废弃区，选择要以需支付的进化费用-3进化成的1张拥有“界放者”特征且等级不高于Lv.6的卡牌"),
PICK: PromptRef("Choose the card specified by this effect.", "この効果が指定するカードを選ぶ。", "選擇此效果指定的卡片。", "选择此效果指定的卡牌。"),
DELETE: PromptRef("Choose 1 eligible opposing Digimon to delete.", "消滅させる対象の相手のデジモン1体を選ぶ。", "選擇要消滅的對方1隻符合條件數碼寶貝。", "选择要消灭的对方1只符合条件数码宝贝。"),
DELAY: PromptRef("Trash this Option in the battle area to activate its Delay effect?", "バトルエリアのこのオプションを破棄してディレイ効果を発揮する？", "廢除戰鬥區的此行動卡並發揮《延遲》效果？", "丢弃战斗区的此选项卡牌并发动《延迟》效果？"),
GATE: PromptRef("Activate this optional effect?", "この任意効果を発揮する？", "發揮此可選擇效果？", "发动此可选择效果？"),
FIRST: PromptRef("Choose 1 revealed Digimon card with the [Evil], [Dark Dragon] or [Evil Dragon] trait to add to your hand", "オープンしたカードから、手札に加える特徴に「小悪魔型」か「魔竜型」か「邪竜型」を持つデジモンカード1枚を選ぶ", "從翻開的卡片中選擇1張擁有「小惡魔型」或「魔龍型」或「邪龍型」特徵的數碼寶貝卡片加入手牌", "从翻开的卡牌中选择1张拥有“小恶魔型”或“魔龙型”或“邪龙型”特征的数码宝贝卡牌加入手牌"),
SECOND: PromptRef("Choose 1 revealed card with the [LIBERATOR] trait to add to your hand", "オープンしたカードから、手札に加える特徴に「リベレイター」を持つカード1枚を選ぶ", "從翻開的卡片中選擇1張擁有「界放者」特徵的卡片加入手牌", "从翻开的卡牌中选择1张拥有“界放者”特征的卡牌加入手牌"),
GROUP_FIRST: HeadingRef("[Evil], [Dark Dragon] or [Evil Dragon] trait Digimon card", "特徴に「小悪魔型」/「魔竜型」/「邪竜型」を持つデジモンカード", "擁有「小惡魔型」/「魔龍型」/「邪龍型」特徵的數碼寶貝卡", "拥有“小恶魔型”/“魔龙型”/“邪龙型”特征的数码宝贝卡牌"),
GROUP_SECOND: HeadingRef("[LIBERATOR] trait card", "特徴に「リベレイター」を持つカード", "擁有「界放者」特徵的卡片", "拥有“界放者”特征的卡牌"),
WINDOW: PromptRef("Choose the revealed cards to add to your hand.", "手札に加えるオープンしたカードを選ぶ。", "選擇加入手牌的翻開卡片。", "选择加入手牌的翻开卡牌。"),
}

p_236("P-236") {
COST: PromptRef("Pay the printed cost to resolve this effect?", "記載された条件を実行して効果を発揮する？", "支付卡面所述費用並發揮效果？", "支付此效果的费用并发动效果？"),
HOST: PromptRef("Choose 1 of your eligible Digimon for this effect.", "この効果の対象の自分のデジモン1体を選ぶ。", "選擇此效果的我方1隻符合條件數碼寶貝。", "选择此效果的我方1只符合条件数码宝贝。"),
EVOLVE: PromptRef("Choose the eligible card to digivolve into.", "進化する対象のカード1枚を選ぶ。", "選擇要進化的符合條件卡片。", "选择要进化的符合条件卡牌。"),
PICK: PromptRef("Choose 1 revealed card with the [Glowing Dawn] trait to add to your hand.", "手札に加えるオープンした特徴「グローイングドーン」を持つカード1枚を選ぶ。", "選擇要加入手牌的翻開卡片中1張擁有「灼熱黎明」特徵的卡片。", "选择要加入手牌的翻开卡牌中1张拥有“光辉黎明”特征的卡牌。"),
DELETE: PromptRef("Choose 1 eligible opposing Digimon to delete.", "消滅させる対象の相手のデジモン1体を選ぶ。", "選擇要消滅的對方1隻符合條件數碼寶貝。", "选择要消灭的对方1只符合条件数码宝贝。"),
DELAY: PromptRef("Trash this Option in the battle area to activate its Delay effect?", "バトルエリアのこのオプションを破棄してディレイ効果を発揮する？", "廢除戰鬥區的此行動卡並發揮《延遲》效果？", "丢弃战斗区的此选项卡牌并发动≪延迟≫效果？"),
GATE: PromptRef("Activate this optional effect?", "この任意効果を発揮する？", "發揮此可選擇效果？", "发动此可选择效果？"),
}

p_237("P-237") {
COST: PromptRef("Pay the printed cost to resolve this effect?", "記載された条件を実行して効果を発揮する？", "支付卡面所述費用並發揮效果？", "支付此效果的费用并发动效果？"),
HOST: PromptRef("Choose 1 of your Digimon to digivolve without paying the cost into a level 6 or lower Digimon card with [Maquinamon] in its text in your hand, or skip.", "手札の「マキナモン」の記述があるLv.6以下のデジモンカードにコストを支払わず進化させる自分のデジモン1体を選ぶか、スキップする。", "選擇我方1隻數碼寶貝，不需耗費消耗值進化成手牌中有記載「瑪奇納獸」Lv.6以下的數碼寶貝卡，或略過。", "选择我方1只数码宝贝，不支付费用进化成手牌中记述有“玛机那兽”且等级不高于Lv.6的数码宝贝卡牌，或跳过。"),
EVOLVE: PromptRef("Choose 1 level 6 or lower Digimon card with [Maquinamon] in its text in your hand to digivolve into without paying the cost.", "コストを支払わず進化する、手札の「マキナモン」の記述があるLv.6以下のデジモンカード1枚を選ぶ。", "選擇手牌中1張有記載「瑪奇納獸」Lv.6以下的數碼寶貝卡，不需耗費消耗值進化。", "选择手牌中1张记述有“玛机那兽”且等级不高于Lv.6的数码宝贝卡牌，不支付费用进化。"),
PICK: PromptRef("Choose the card specified by this effect.", "この効果が指定するカードを選ぶ。", "選擇此效果指定的卡片。", "选择此效果指定的卡牌。"),
DELETE: PromptRef("Choose 1 eligible opposing Digimon to delete.", "消滅させる対象の相手のデジモン1体を選ぶ。", "選擇要消滅的對方1隻符合條件數碼寶貝。", "选择要消灭的对方1只符合条件数码宝贝。"),
DELAY: PromptRef("Trash this Option in the battle area to activate its Delay effect?", "バトルエリアのこのオプションを破棄してディレイ効果を発揮する？", "廢除戰鬥區的此行動卡並發揮《延遲》效果？", "丢弃战斗区的此选项卡牌并发动≪延迟≫效果？"),
GATE: PromptRef("Activate this optional effect?", "この任意効果を発揮する？", "發揮此可選擇效果？", "发动此可选择效果？"),
}

p_244("P-244") {
COST: PromptRef("Pay the printed cost to resolve this effect?", "記載された条件を実行して効果を発揮する？", "支付卡面所述費用並發揮效果？", "支付此效果的费用并发动效果？"),
HOST: PromptRef("Choose 1 of your Digimon with [Vemmon] in its text to digivolve, or skip", "進化させる「ベムモン」の記述がある自分のデジモン1体を選ぶ（スキップ可）", "選擇要進化的我方1隻有記載「異眼獸」的數碼寶貝，或略過", "选择要进化的我方1只记述有“贝姆兽”的数码宝贝，或跳过"),
EVOLVE: PromptRef("Choose 1 Digimon card with [Vemmon] in its text from your hand or trash to digivolve into with the cost reduced by 3", "自分の手札かトラッシュから、支払うコスト-3で進化する「ベムモン」の記述があるデジモンカード1枚を選ぶ", "從我方手牌或廢卡區，選擇要耗費消耗值-3進化成的1張有記載「異眼獸」的數碼寶貝卡片", "从我方手牌或废弃区，选择要以需支付的费用-3进化成的1张记述有“贝姆兽”的数码宝贝卡牌"),
PICK: PromptRef("Choose the card specified by this effect.", "この効果が指定するカードを選ぶ。", "選擇此效果指定的卡片。", "选择此效果指定的卡牌。"),
DELETE: PromptRef("Choose 1 eligible opposing Digimon to delete.", "消滅させる対象の相手のデジモン1体を選ぶ。", "選擇要消滅的對方1隻符合條件數碼寶貝。", "选择要消灭的对方1只符合条件数码宝贝。"),
DELAY: PromptRef("Trash this Option in the battle area to activate its Delay effect?", "バトルエリアのこのオプションを破棄してディレイ効果を発揮する？", "廢除戰鬥區的此行動卡並發揮《延遲》效果？", "丢弃战斗区的此选项卡牌并发动《延迟》效果？"),
GATE: PromptRef("Activate this optional effect?", "この任意効果を発揮する？", "發揮此可選擇效果？", "发动此可选择效果？"),
}

p_238("P-238") {
COST: PromptRef("Pay the printed cost to resolve this effect?", "記載された条件を実行して効果を発揮する？", "支付卡面所述費用並發揮效果？", "支付此效果的费用并发动效果？"),
HOST: PromptRef("Choose 1 of your eligible Digimon for this effect.", "この効果の対象の自分のデジモン1体を選ぶ。", "選擇此效果的我方1隻符合條件數碼寶貝。", "选择此效果的我方1只符合条件数码宝贝。"),
EVOLVE: PromptRef("Choose the eligible card to digivolve into.", "進化する対象のカード1枚を選ぶ。", "選擇要進化的符合條件卡片。", "选择要进化的符合条件卡牌。"),
PICK: PromptRef("Choose the card specified by this effect.", "この効果が指定するカードを選ぶ。", "選擇此效果指定的卡片。", "选择此效果指定的卡牌。"),
DELETE: PromptRef("Choose 1 of your opponent's level 6 or lower Digimon to delete", "消滅させるLv.6以下の相手のデジモン1体を選ぶ", "選擇要消滅的對方1隻Lv.6以下的數碼寶貝", "选择要消灭的对方1只等级不高于Lv.6的数码宝贝"),
DELAY: PromptRef("Trash this Option in the battle area to activate its Delay effect?", "バトルエリアのこのオプションを破棄してディレイ効果を発揮する？", "廢除戰鬥區的此行動卡並發揮《延遲》效果？", "丢弃战斗区的此选项卡牌并发动≪延迟≫效果？"),
GATE: PromptRef("Activate this optional effect?", "この任意効果を発揮する？", "發揮此可選擇效果？", "发动此可选择效果？"),
}

p_247("P-247") {
COST: PromptRef("Trash 1 card with the [Dark Animal], [Shaman], [Undead] or [TS] trait from your hand to delete 1 of your opponent's unsuspended level 4 or lower Digimon?", "自分の手札から、特徴「魔獣型」か「神人型」か「アンデッド型」か「TS」を持つカード1枚を破棄し、Lv.4以下のアクティブ状態の相手のデジモン1体を消滅させる？", "從我方手牌廢除1張擁有「魔獸型」或「神人型」或「不死型」或「TS」特徵的卡片，消滅對方1隻Lv.4以下活動狀態的數碼寶貝？", "从我方手牌丢弃1张拥有“魔兽型”或“神人型”或“不死型”或“TS”特征的卡牌，消灭对方1只等级不高于Lv.4的活跃状态数码宝贝？"),
HOST: PromptRef("Choose 1 of your eligible Digimon for this effect.", "この効果の対象の自分のデジモン1体を選ぶ。", "選擇此效果的我方1隻符合條件數碼寶貝。", "选择此效果的我方1只符合条件数码宝贝。"),
EVOLVE: PromptRef("Choose the eligible card to digivolve into.", "進化する対象のカード1枚を選ぶ。", "選擇要進化的符合條件卡片。", "选择要进化的符合条件卡牌。"),
PICK: PromptRef("Choose 1 card with the [Dark Animal], [Shaman], [Undead] or [TS] trait in your hand to trash as the cost", "コストとして破棄する、自分の手札の特徴「魔獣型」か「神人型」か「アンデッド型」か「TS」を持つカード1枚を選ぶ", "選擇要作為代價廢除的我方手牌1張擁有「魔獸型」或「神人型」或「不死型」或「TS」特徵的卡片", "选择要作为代价丢弃的我方手牌1张拥有“魔兽型”或“神人型”或“不死型”或“TS”特征的卡牌"),
DELETE: PromptRef("Choose 1 of your opponent's unsuspended level 4 or lower Digimon to delete", "消滅させるLv.4以下のアクティブ状態の相手のデジモン1体を選ぶ", "選擇要消滅的對方1隻Lv.4以下活動狀態的數碼寶貝", "选择要消灭的对方1只等级不高于Lv.4的活跃状态数码宝贝"),
GATE: PromptRef("Activate this optional effect?", "この任意効果を発揮する？", "發揮此可選擇效果？", "发动此可选择效果？"),
}

p_248("P-248") {
COST: PromptRef("Trash 1 card with [Veedramon] in its text or the [Armor Form] or [Free] trait from your hand to draw 1 and gain 1 memory?", "自分の手札の「ブイドラモン」の記述があるか特徴「アーマー体」/「フリー」を持つカード1枚を破棄し、1ドロー、メモリー+1する？", "廢除我方手牌中1張有記載「V龍獸」或擁有「裝甲體」/「自由種」特徵的卡片，1抽、記憶體+1？", "丢弃我方手牌中1张记述有“V龙兽”或拥有“装甲体”/“自由”特征的卡牌，抽1张卡、内存值+1？"),
HOST: PromptRef("Choose 1 of your eligible Digimon for this effect.", "この効果の対象の自分のデジモン1体を選ぶ。", "選擇此效果的我方1隻符合條件數碼寶貝。", "选择此效果的我方1只符合条件数码宝贝。"),
EVOLVE: PromptRef("Choose the eligible card to digivolve into.", "進化する対象のカード1枚を選ぶ。", "選擇要進化的符合條件卡片。", "选择要进化的符合条件卡牌。"),
PICK: PromptRef("Choose 1 card with [Veedramon] in its text or the [Armor Form] or [Free] trait from your hand to trash.", "破棄する自分の手札の「ブイドラモン」の記述があるか特徴「アーマー体」/「フリー」を持つカード1枚を選ぶ。", "選擇要廢除的我方手牌中1張有記載「V龍獸」或擁有「裝甲體」/「自由種」特徵的卡片。", "选择要丢弃的我方手牌中1张记述有“V龙兽”或拥有“装甲体”/“自由”特征的卡牌。"),
DELETE: PromptRef("Choose 1 eligible opposing Digimon to delete.", "消滅させる対象の相手のデジモン1体を選ぶ。", "選擇要消滅的對方1隻符合條件數碼寶貝。", "选择要消灭的对方1只符合条件数码宝贝。"),
GATE: PromptRef("Activate this optional effect?", "この任意効果を発揮する？", "發揮此可選擇效果？", "发动此可选择效果？"),
}

p_250("P-250") {
COST: PromptRef("Trash 1 card in your hand to give 1 of your Digimon with the [Demon], [Shaman] or [Undead] trait ＜Blocker＞ and ＜Retaliation＞ until your opponent's turn ends?", "自分の手札1枚を破棄し、相手のターン終了まで特徴「鬼人型」か「神人型」か「アンデッド型」を持つ自分のデジモン1体に≪ブロッカー≫と≪道連れ≫を与える？", "廢除我方手牌1張，使我方1隻擁有「鬼人型」或「神人型」或「不死型」特徵的數碼寶貝在對方回合結束前獲得《格擋》和《同行》？", "丢弃我方的1张手牌，使我方1只拥有“鬼人型”或“神人型”或“不死型”特征的数码宝贝直到对方的回合结束为止获得《阻挡者》和《同归于尽》效果？"),
HOST: PromptRef("Choose 1 of your eligible Digimon for this effect.", "この効果の対象の自分のデジモン1体を選ぶ。", "選擇此效果的我方1隻符合條件數碼寶貝。", "选择此效果的我方1只符合条件数码宝贝。"),
EVOLVE: PromptRef("Choose the eligible card to digivolve into.", "進化する対象のカード1枚を選ぶ。", "選擇要進化的符合條件卡片。", "选择要进化的符合条件卡牌。"),
PICK: PromptRef("Choose 1 card in your hand to trash as the cost", "コストとして破棄する自分の手札1枚を選ぶ", "選擇要作為代價廢除的我方手牌1張", "选择要作为代价丢弃的我方1张手牌"),
DELETE: PromptRef("Choose 1 of your opponent's Digimon with a play cost of 6 or less to delete", "消滅させる登場コスト6以下の相手のデジモン1体を選ぶ", "選擇要消滅的對方1隻登場消耗值6以下的數碼寶貝", "选择要消灭的对方1只登场费用不高于6的数码宝贝"),
GATE: PromptRef("Digivolve 1 of your Digimon with the [Demon] trait into this card in your trash?", "特徴「鬼人型」を持つ自分のデジモン1体を自分のトラッシュのこのカードに進化させる？", "將我方1隻擁有「鬼人型」特徵的數碼寶貝進化成我方廢卡區中的此卡片？", "将我方1只拥有“鬼人型”特征的数码宝贝进化成我方废弃区中的此卡牌？"),
}

p_245("P-245") {
COST: PromptRef("Suspend 1 of your black Digimon with Blocker to draw 1 if your hand has 7 or fewer cards?", "≪ブロッカー≫を持つ黒の自分のデジモン1体をレストさせ、自分の手札が7枚以下なら1ドローする？", "使我方1隻持有《格擋》的黑色數碼寶貝休息，若我方手牌在7張以下，1抽？", "将我方1只拥有《阻挡者》效果的黑色数码宝贝转换为休息状态，若我方手牌不多于7张，则抽1张卡？"),
HOST: PromptRef("Choose 1 of your black Digimon with Blocker to suspend.", "レストさせる≪ブロッカー≫を持つ黒の自分のデジモン1体を選ぶ。", "選擇要休息的我方1隻持有《格擋》的黑色數碼寶貝。", "选择要转换为休息状态的我方1只拥有《阻挡者》效果的黑色数码宝贝。"),
EVOLVE: PromptRef("Choose the eligible card to digivolve into.", "進化する対象のカード1枚を選ぶ。", "選擇要進化的符合條件卡片。", "选择要进化的符合条件卡牌。"),
PICK: PromptRef("Choose the card specified by this effect.", "この効果が指定するカードを選ぶ。", "選擇此效果指定的卡片。", "选择此效果指定的卡牌。"),
DELETE: PromptRef("Choose 1 eligible opposing Digimon to delete.", "消滅させる対象の相手のデジモン1体を選ぶ。", "選擇要消滅的對方1隻符合條件數碼寶貝。", "选择要消灭的对方1只符合条件数码宝贝。"),
GATE: PromptRef("Activate this optional effect?", "この任意効果を発揮する？", "發揮此可選擇效果？", "发动此可选择效果？"),
}

p_239("P-239") {
COST: PromptRef("Carry out the cost described by this effect to resolve it?", "記載された条件を実行して効果を発揮する？", "執行此效果記載的代價並發揮效果？", "执行此效果记述的代价并发动效果？"),
HOST: PromptRef("Choose 1 of your Digimon with [Myotismon] in its text to receive this card as its bottom digivolution card.", "このカードを進化元の下に置く「ヴァンデモン」の記述がある自分のデジモン1体を選ぶ。", "選擇要將此卡片放置在進化元下面的我方1隻有記載「吸血魔獸」的數碼寶貝。", "选择要将此卡牌置于进化源最下方的我方1只记述有“吸血魔兽”的数码宝贝。"),
EVOLVE: PromptRef("Choose 1 Digimon card with [Myotismon] in its name in your hand to digivolve into without paying the cost, or skip.", "コストを支払わずに進化する、自分の手札の名称に「ヴァンデモン」を含むデジモンカード1枚を選ぶか、スキップする。", "選擇要不需耗費消耗值進化成的我方手牌中1張名稱包含「吸血魔獸」的數碼寶貝卡，或略過。", "选择要不支付费用进化成的我方手牌中1张名称中包含“吸血魔兽”的数码宝贝卡牌，或跳过。"),
PICK: PromptRef("Choose 1 card in your hand to trash.", "破棄する自分の手札1枚を選ぶ。", "選擇要廢除的我方手牌1張。", "选择要丢弃的我方1张手牌。"),
DELETE: PromptRef("Choose 1 opposing level 4 or lower Digimon to delete.", "消滅させるLv.4以下の相手のデジモン1体を選ぶ。", "選擇要消滅的對方1隻Lv.4以下數碼寶貝。", "选择要消灭的对方1只等级不高于Lv.4的数码宝贝。"),
GATE: PromptRef("Activate this optional effect?", "この任意効果を発揮する？", "發揮此可選擇效果？", "发动此可选择效果？"),
}

p_249("P-249") {
COST: PromptRef("Place 1 [Hybrid] trait card from your hand or trash as this Digimon's bottom digivolution card or under 1 of your Tamers with inherited effects? Then that Digimon or Tamer may digivolve into a [Hybrid] trait card in your hand with the cost reduced by 2", "自分の手札かトラッシュから特徴「ハイブリッド体」を持つカード1枚をこのデジモンの進化元の下か進化元効果を持つ自分のテイマー1体の下に置く？その後、そのデジモン/テイマーを手札の特徴「ハイブリッド体」を持つカードに支払うコスト-2で進化できる", "從我方手牌或廢卡區中，將1張擁有「混合體」特徵的卡片放置在此數碼寶貝的進化元下面或我方1隻持有進化元效果的馴獸師下面？之後，該數碼寶貝或馴獸師可以耗費消耗值-2進化成手牌中擁有「混合體」特徵的卡片", "从我方手牌或废弃区中，将1张拥有“混合体”特征的卡牌置于此数码宝贝进化源最下方或我方1只拥有进化源效果的驯兽师最下方？此后，可以将该数码宝贝或驯兽师以需支付的费用-2进化成手牌中拥有“混合体”特征的卡牌"),
HOST: PromptRef("Choose this Digimon or 1 of your Tamers with inherited effects to place the chosen [Hybrid] trait card under.", "選んだ「ハイブリッド体」のカードを下に置く、このデジモンか進化元効果を持つ自分のテイマー1体を選ぶ。", "選擇此數碼寶貝或我方1隻持有進化元效果的馴獸師，將已選的「混合體」特徵卡片放置在其下面。", "选择此数码宝贝或我方1只拥有进化源效果的驯兽师，将已选的“混合体”特征卡牌置于其下方。"),
EVOLVE: PromptRef("You may choose 1 [Hybrid] trait card in your hand for the Digimon or Tamer that received the placed card to digivolve into with the cost reduced by 2.", "カードを下に置いたデジモン/テイマーを、手札の特徴「ハイブリッド体」を持つカード1枚に支払うコスト-2で進化できる。", "可選擇手牌中1張擁有「混合體」特徵的卡片，使收到放置卡片的該數碼寶貝或馴獸師以耗費消耗值-2進化。", "可以选择手牌中1张拥有“混合体”特征的卡牌，使收到放置卡牌的该数码宝贝或驯兽师以需支付的费用-2进化。"),
PICK: PromptRef("Choose 1 [Hybrid] trait card from your hand or trash to place under the chosen Digimon or Tamer.", "デジモンかテイマーの下に置く、自分の手札かトラッシュの特徴「ハイブリッド体」を持つカード1枚を選ぶ。", "選擇要放置在數碼寶貝或馴獸師下面的我方手牌或廢卡區1張擁有「混合體」特徵的卡片。", "选择要置于数码宝贝或驯兽师下方的我方手牌或废弃区1张拥有“混合体”特征的卡牌。"),
DELETE: PromptRef("Choose 1 eligible opposing Digimon to delete.", "消滅させる対象の相手のデジモン1体を選ぶ。", "選擇要消滅的對方1隻符合條件數碼寶貝。", "选择要消灭的对方1只符合条件数码宝贝。"),
GATE: PromptRef("You may play 1 Tamer card with inherited effects from your hand without paying the cost.", "自分の手札から進化元効果を持つテイマーカード1枚をコストを支払わず登場できる。", "從我方手牌中，1張持有進化元效果的馴獸師卡可不需耗費消耗值登場。", "可以从我方手牌中，不支付费用登场1张拥有进化源效果的驯兽师卡牌。"),
}

p_246("P-246") {
COST: PromptRef("Pay the printed cost to resolve this effect?", "記載された条件を実行して効果を発揮する？", "支付卡面所述費用並發揮效果？", "支付此效果的费用并发动效果？"),
HOST: PromptRef("Choose 1 of your eligible Digimon for this effect.", "この効果の対象の自分のデジモン1体を選ぶ。", "選擇此效果的我方1隻符合條件數碼寶貝。", "选择此效果的我方1只符合条件数码宝贝。"),
EVOLVE: PromptRef("Choose 1 Digimon card with [Sukamon], [Etemon] or [Mamemon] in its name in your hand to digivolve into with the cost reduced by 2.", "支払うコスト-2で進化する、手札の名称に「スカモン」/「エテモン」/「マメモン」を含むデジモンカード1枚を選ぶ。", "選擇手牌中1張名稱包含「大便獸」/「悟空獸」/「豆豆獸」的數碼寶貝卡，以耗費消耗值-2進化。", "选择手牌中1张名称中包含“大便兽”/“猿猴兽”/“豆豆兽”的数码宝贝卡牌，以需支付的费用-2进化。"),
PICK: PromptRef("Choose the card specified by this effect.", "この効果が指定するカードを選ぶ。", "選擇此效果指定的卡片。", "选择此效果指定的卡牌。"),
DELETE: PromptRef("Choose 1 eligible opposing Digimon to delete.", "消滅させる対象の相手のデジモン1体を選ぶ。", "選擇要消滅的對方1隻符合條件數碼寶貝。", "选择要消灭的对方1只符合条件数码宝贝。"),
GATE: PromptRef("Digivolve this Digimon into a Digimon card with [Sukamon], [Etemon] or [Mamemon] in its name in your hand with the cost reduced by 2?", "このデジモンを手札の名称に「スカモン」/「エテモン」/「マメモン」を含むデジモンカードに支払うコスト-2で進化する？", "將此數碼寶貝以耗費消耗值-2進化成手牌中名稱包含「大便獸」/「悟空獸」/「豆豆獸」的數碼寶貝卡？", "将此数码宝贝以需支付的费用-2进化成手牌中名称中包含“大便兽”/“猿猴兽”/“豆豆兽”的数码宝贝卡牌？"),
}

p_233("P-233") {
COST: PromptRef("Suspend this Tamer to gain 1 memory?", "このテイマーをレストさせ、メモリー+1する？", "使此馴獸師休息，記憶體+1？", "将此驯兽师转换为休息状态，内存值+1？"),
HOST: PromptRef("Choose 1 of your eligible Digimon for this effect.", "この効果の対象の自分のデジモン1体を選ぶ。", "選擇此效果的我方1隻符合條件數碼寶貝。", "选择此效果的我方1只符合条件数码宝贝。"),
EVOLVE: PromptRef("Choose the eligible card to digivolve into.", "進化する対象のカード1枚を選ぶ。", "選擇要進化的符合條件卡片。", "选择要进化的符合条件卡牌。"),
PICK: PromptRef("Choose the card specified by this effect.", "この効果が指定するカードを選ぶ。", "選擇此效果指定的卡片。", "选择此效果指定的卡牌。"),
DELETE: PromptRef("Choose 1 eligible opposing Digimon to delete.", "消滅させる対象の相手のデジモン1体を選ぶ。", "選擇要消滅的對方1隻符合條件數碼寶貝。", "选择要消灭的对方1只符合条件数码宝贝。"),
GATE: PromptRef("Activate this optional effect?", "この任意効果を発揮する？", "發揮此可選擇效果？", "发动此可选择效果？"),
FIRST: PromptRef("Choose 1 revealed card with the [Game] trait to add to your hand.", "手札に加えるオープンした特徴「ゲーム」を持つカード1枚を選ぶ。", "選擇要加入手牌的翻開卡片中1張擁有「遊戲」特徵的卡片。", "选择要加入手牌的翻开卡牌中1张拥有“游戏”特征的卡牌。"),
SECOND: PromptRef("Choose the other matching revealed card.", "もう1組の対象のオープンしたカードを選ぶ。", "選擇另一組符合條件的翻開卡片。", "选择另一组符合条件的翻开卡牌。"),
GROUP_FIRST: HeadingRef("[Game] trait card", "特徴「ゲーム」を持つカード", "擁有「遊戲」特徵的卡片", "拥有“游戏”特征的卡牌"),
GROUP_SECOND: HeadingRef("[Invincible], [Life] or [Entertainment] trait card", "特徴「無敵」/「ライフ」/「エンタメ」を持つカード", "擁有「無敵」/「生活」/「娛樂」特徵的卡片", "拥有“无敌”/“生活”/“娱乐”特征的卡牌"),
WINDOW: PromptRef("Choose revealed cards to add to your hand.", "手札に加えるオープンしたカードを選ぶ。", "選擇加入手牌的翻開卡片。", "选择加入手牌的翻开卡牌。"),
}

p_234("P-234") {
COST: PromptRef("Suspend this Tamer? Then you may link 1 [System], [Navi], [Tool] or [Leviathan] trait card from your hand to 1 of your Digimon with the cost reduced by 2", "このテイマーをレストさせる？その後、自分の手札から特徴に「システム」/「ナビ」/「ツール」/「リヴァイアサン」を持つカード1枚を自分のデジモン1体に支払うコスト-2でリンクできる", "使此馴獸師休息？之後，從我方手牌中，1張擁有「系統」/「導航」/「工具」/「利維坦」特徵的卡片可耗費消耗值-2與我方1隻數碼寶貝連線", "将此驯兽师转换为休息状态？此后，可以从我方手牌中，以需支付的费用-2将1张拥有“系统”/“导航”/“工具”/“利维坦”特征的卡牌与我方1只数码宝贝链接"),
HOST: PromptRef("Choose 1 of your Digimon to link the chosen card to.", "選んだカードをリンクする自分のデジモン1体を選ぶ。", "選擇我方1隻數碼寶貝，使所選卡片與其連線。", "选择我方1只数码宝贝，使所选卡牌与其链接。"),
EVOLVE: PromptRef("Choose the eligible card to digivolve into.", "進化する対象のカード1枚を選ぶ。", "選擇要進化的符合條件卡片。", "选择要进化的符合条件卡牌。"),
PICK: PromptRef("Choose 1 card with the [System], [Navi], [Tool] or [Leviathan] trait.", "特徴に「システム」/「ナビ」/「ツール」/「リヴァイアサン」を持つカード1枚を選ぶ。", "選擇1張擁有「系統」/「導航」/「工具」/「利維坦」特徵的卡片。", "选择1张拥有“系统”/“导航”/“工具”/“利维坦”特征的卡牌。"),
DELETE: PromptRef("Choose 1 eligible opposing Digimon to delete.", "消滅させる対象の相手のデジモン1体を選ぶ。", "選擇要消滅的對方1隻符合條件數碼寶貝。", "选择要消灭的对方1只符合条件数码宝贝。"),
GATE: PromptRef("Activate this optional effect?", "この任意効果を発揮する？", "發揮此可選擇效果？", "发动此可选择效果？"),
}

p_241("P-241") {
COST: PromptRef("Suspend this Tamer to give 1 of your Digimon with the [Appmon] trait ＜Vortex＞ and +3000 DP for the turn? Then, 1 of your Digimon may app fuse into a Digimon card in your hand.", "このテイマーをレストさせ、ターン終了まで特徴「アプモン」を持つ自分のデジモン1体に≪ヴォルテクス≫を与えDP+3000する？その後、自分のデジモン1体を自分の手札のデジモンカードにアプ合体できる。", "使此馴獸師休息，使我方1隻擁有「APP獸」特徵的數碼寶貝這個回合獲得《渦旋》、DP值+3000？之後，我方1隻數碼寶貝可以APP合體我方手牌中的數碼寶貝卡片。", "将此驯兽师转换为休息状态，使我方1只拥有“应用兽”特征的数码宝贝本回合获得《旋风》效果，且DP+3000？此后，可以将我方1只数码宝贝应用合体成我方手牌中的数码宝贝卡牌。"),
HOST: PromptRef("Choose 1 of your Digimon with the [Appmon] trait to gain ＜Vortex＞ and +3000 DP for the turn", "ターン終了まで≪ヴォルテクス≫を得てDP+3000する、特徴「アプモン」を持つ自分のデジモン1体を選ぶ", "選擇我方1隻擁有「APP獸」特徵的數碼寶貝，使其這個回合獲得《渦旋》、DP值+3000", "选择我方1只拥有“应用兽”特征的数码宝贝，使其本回合获得《旋风》效果，且DP+3000"),
EVOLVE: PromptRef("Choose 1 Digimon card in your hand to app fuse into, or skip", "自分の手札から、アプ合体するデジモンカード1枚を選ぶ（スキップ可）", "從我方手牌選擇要APP合體成的1張數碼寶貝卡片，或略過", "从我方手牌选择要应用合体成的1张数码宝贝卡牌，或跳过"),
PICK: PromptRef("Choose the card specified by this effect.", "この効果が指定するカードを選ぶ。", "選擇此效果指定的卡片。", "选择此效果指定的卡牌。"),
DELETE: PromptRef("Choose 1 eligible opposing Digimon to delete.", "消滅させる対象の相手のデジモン1体を選ぶ。", "選擇要消滅的對方1隻符合條件數碼寶貝。", "选择要消灭的对方1只符合条件数码宝贝。"),
GATE: PromptRef("Activate this optional effect?", "この任意効果を発揮する？", "發揮此可選擇效果？", "发动此可选择效果？"),
FUSE_TARGET: PromptRef("Choose 1 of your Digimon to app fuse into the selected card", "選んだカードにアプ合体する自分のデジモン1体を選ぶ", "選擇我方1隻數碼寶貝，APP合體成已選卡片", "选择我方1只数码宝贝，应用合体成已选卡牌"),
FUSE_LINK: PromptRef("Choose 1 of your Digimon whose linked card will be used for the app fusion", "アプ合体で使うリンクカードを持つ自分のデジモン1体を選ぶ", "選擇我方1隻提供APP合體連線卡片的數碼寶貝", "选择我方1只提供应用合体链接卡牌的数码宝贝"),

}

