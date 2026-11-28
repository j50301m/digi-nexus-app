p_129("P-129") {
MODE: PromptRef("Choose 1 effect to activate.", "発揮する効果を1つ選ぶ。", "選擇要發揮的1種效果。", "选择要发动的1个效果。"),
MODE_PLAY: PromptRef("Play 1 [Patamon] from your hand without paying the cost", "自分の手札から「パタモン」1枚をコストを支払わずに登場させる", "從我方手牌不需耗費消耗值登場1張「巴達獸」", "从我方手牌不支付费用登场1张“巴达兽”"),
MODE_EVOLVE: PromptRef("Digivolve 1 of your Digimon into [Angemon] in your hand without paying the cost", "自分のデジモン1体を自分の手札の「エンジェモン」にコストを支払わずに進化させる", "將我方1隻數碼寶貝不需耗費消耗值進化成我方手牌中的「天使獸」", "将我方1只数码宝贝不支付费用进化成我方手牌中的“天使兽”"),
EVOLVE_PICK: PromptRef("Choose 1 of your Digimon and 1 [Angemon] in your hand to digivolve without paying the cost, or skip", "コストを支払わずに進化する自分のデジモン1体と自分の手札の「エンジェモン」1枚を選ぶ（スキップ可）", "選擇我方1隻數碼寶貝和我方手牌1張「天使獸」，不需耗費消耗值進化，也可以略過", "选择我方1只数码宝贝和我方手牌中的1张“天使兽”，不支付费用进行进化，也可以跳过"),
SOURCE_PICK: PromptRef("Choose 1 of your Digimon to digivolve.", "進化させる自分のデジモン1体を選ぶ。", "選擇要進化的我方1隻數碼寶貝。", "选择要进化的我方1只数码宝贝。"),
}

p_121("P-121") {
FIRST: PromptRef("Choose 1 matching card with 2 or more colors to add to hand.", "手札に加える対象の2色以上のカード1枚を選ぶ。", "選擇加入手牌的1張符合條件的2色以上卡片。", "选择加入手牌的1张符合条件且颜色为2种或更多的卡牌。"),
SECOND: PromptRef("Choose 1 matching Tamer card to add to hand.", "手札に加える対象のテイマーカード1枚を選ぶ。", "選擇加入手牌的1張符合名稱條件的馴獸師卡。", "选择加入手牌的1张符合名称条件的驯兽师卡牌。"),
GROUP_FIRST: HeadingRef("black or yellow card with 2 or more colors", "黒/黄を含む2色以上のカード", "含有黑色/黃色的2色以上卡片", "颜色为2种或更多且包含黑色/黄色的卡牌"),
GROUP_SECOND: HeadingRef("Tamer card with [Cody Hida] in its name", "名称に「火田伊織」を含むテイマーカード", "名稱包含「火田伊織」的馴獸師卡", "名称中包含“火田伊织”的驯兽师卡牌"),
}

p_122("P-122") {
ADD_GATE: PromptRef("Add 1 yellow or black card with 2 or more colors from your security stack to your hand? If added, ＜Recovery +1 (Deck)＞; then shuffle your security stack", "自分のセキュリティから黄/黒を含む2色以上のカード1枚を手札に加える？加えたなら、≪リカバリー＋1《デッキ》≫。その後、自分のセキュリティをシャッフルする", "將我方安全區中1張含有黃色/黑色的2色以上卡片加入手牌？若有加入手牌，《復活+1《卡組》》。之後，將我方安全區卡片洗牌", "将我方安防区中1张颜色为2种或更多且包含黄色/黑色的卡牌加入手牌？若加入手牌，则《恢复+1〈卡组〉》。此后，将我方的安防卡牌进行洗牌"),
ADD_PICK: PromptRef("Choose 1 yellow or black card with 2 or more colors from your security stack to add to your hand.", "手札に加える自分のセキュリティの黄/黒を含む2色以上のカード1枚を選ぶ。", "選擇我方安全區1張含有黃色/黑色的2色以上卡片加入手牌。", "选择我方安防区1张颜色为2种或更多且包含黄色/黑色的卡牌加入手牌。"),
}

p_123("P-123") {
HATCH: PromptRef("Hatch in your breeding area?", "自分の育成エリアに孵化する？", "在我方育成區進行孵化？", "在我方养成区中孵化？"),
}

p_130("P-130") {
MOVE: PromptRef("Move 1 of your level 3 or higher Digimon from the breeding area to the battle area?", "育成エリアのLv.3以上の自分のデジモン1体をバトルエリアに移動する？", "將育成區我方1隻Lv.3以上數碼寶貝移動到戰鬥區？", "将养成区中我方1只Lv.3或更高等级的数码宝贝移动到战斗区？"),
SUSPEND: PromptRef("Suspend this Tamer to gain 1 memory?", "このテイマーをレストさせ、メモリー+1する？", "使此馴獸師休息，記憶體+1？", "将此驯兽师转换为休息状态，内存值+1？"),
}

p_131("P-131") {
TARGET: PromptRef("Choose 1 opposing Digimon to suspend.", "レストさせる相手のデジモン1体を選ぶ。", "選擇要休息的對方1隻數碼寶貝。", "选择要转换为休息状态的对方1只数码宝贝。"),
}

p_134("P-134") {
TARGET: PromptRef("Choose 1 opposing Digimon to gain Security A. -1 until the end of their turn.", "相手のターン終了までSアタック-1を与える相手のデジモン1体を選ぶ。", "選擇對方1隻數碼寶貝，在對方回合結束前獲得S攻擊-1。", "选择对方1只数码宝贝，直到对方的回合结束为止获得安防攻击-1。"),
DEBUFF: PromptRef("Choose 1 opposing Digimon to get -2000 DP for the turn.", "ターン終了までDP-2000する相手のデジモン1体を選ぶ。", "選擇對方1隻數碼寶貝，在回合結束前DP值-2000。", "选择对方1只数码宝贝，直到回合结束为止DP-2000。"),
}

p_132("P-132") {
SUSPEND_GATE: PromptRef("Suspend 1 Digimon to give this Digimon +2000 DP until the end of your opponent's turn?", "デジモン1体をレストさせ、相手のターン終了までこのデジモンをDP+2000する？", "使1隻數碼寶貝休息，在對方回合結束前此數碼寶貝DP值+2000？", "将1只数码宝贝转换为休息状态，直到对方的回合结束为止此数码宝贝DP+2000？"),
SUSPEND_PICK: PromptRef("Choose 1 Digimon to suspend for the effect.", "効果のためにレストさせるデジモン1体を選ぶ。", "選擇要作為代價使其休息的1隻數碼寶貝。", "选择要作为代价转换为休息状态的1只数码宝贝。"),
}

p_135("P-135") {
TARGET: PromptRef("Choose 1 opposing Digimon to gain Security A. -1 and be unable to attack Digimon until the end of their turn.", "相手のターン終了までSアタック-1を与え、自分のデジモンにアタックできなくする相手のデジモン1体を選ぶ。", "選擇對方1隻數碼寶貝，在對方回合結束前獲得S攻擊-1，並且不能攻擊我方數碼寶貝。", "选择对方1只数码宝贝，直到对方的回合结束为止获得安防攻击-1，且不能攻击我方数码宝贝。"),
DEBUFF: PromptRef("Choose 1 opposing Digimon to get -2000 DP for the turn.", "ターン終了までDP-2000する相手のデジモン1体を選ぶ。", "選擇對方1隻數碼寶貝，在回合結束前DP值-2000。", "选择对方1只数码宝贝，直到回合结束为止DP-2000。"),
}

p_133("P-133") {
PLAY: PromptRef("Play 1 [Pteromon] from your hand without paying the cost?", "自分の手札の「プテロモン」1枚をコストを支払わずに登場させる？", "使我方手牌中1張「翼角獸」不需耗費消耗值登場？", "不支付费用登场我方手牌中的1张“飞翼兽”？"),
SUSPEND: PromptRef("Suspend this Tamer to gain 1 memory?", "このテイマーをレストさせ、メモリー+1する？", "使此馴獸師休息，記憶體+1？", "将此驯兽师转换为休息状态，内存值+1？"),
}

p_136("P-136") {
PLAY: PromptRef("Play 1 [Shoemon] from your hand without paying the cost?", "自分の手札の「シューモン」1枚をコストを支払わずに登場させる？", "使我方手牌中1張「鞋子獸」不需耗費消耗值登場？", "不支付费用登场我方手牌中的1张“鞋鞋兽”？"),
SUSPEND: PromptRef("Suspend this Tamer to gain 1 memory?", "このテイマーをレストさせ、メモリー+1する？", "使此馴獸師休息，記憶體+1？", "将此驯兽师转换为休息状态，内存值+1？"),
}

p_138("P-138") {
FIRST: PromptRef("Choose 1 matching Digimon card to add to hand.", "手札に加える対象のデジモンカード1枚を選ぶ。", "選擇加入手牌的1張符合名稱條件的數碼寶貝卡片。", "选择加入手牌的1张符合名称条件的数码宝贝卡牌。"),
SECOND: PromptRef("Choose 1 blue Tamer card to add to hand.", "手札に加える青のテイマーカード1枚を選ぶ。", "選擇加入手牌的1張藍色馴獸師卡。", "选择加入手牌的1张蓝色驯兽师卡牌。"),
GROUP_FIRST: HeadingRef("Digimon card with [Veedramon] in its name", "名称に「ブイドラモン」を含むデジモンカード", "名稱包含「V龍獸」的數碼寶貝卡", "名称中包含“V龙兽”的数码宝贝卡牌"),
GROUP_SECOND: HeadingRef("blue Tamer card", "青のテイマーカード", "藍色馴獸師卡", "蓝色驯兽师卡牌"),
}

p_139("P-139") {
TARGET: PromptRef("Choose 1 opposing Digimon to get -3000 DP for the turn.", "ターン終了までDP-3000する相手のデジモン1体を選ぶ。", "選擇對方1隻數碼寶貝，在回合結束前DP值-3000。", "选择对方1只数码宝贝，直到回合结束为止DP-3000。"),
}

p_161("P-161") {
LOCK: PromptRef("Choose 1 of your opponent's Digimon or Tamers to prevent it from suspending until the end of their turn.", "相手のデジモンかテイマー1体を選び、相手のターン終了までレストできなくする。", "選擇對方1隻數碼寶貝或馴獸師，使其在對方回合結束前無法休息。", "选择对方1只数码宝贝或驯兽师，使其直到对方的回合结束为止无法转换为休息状态。"),
BOTTOM: PromptRef("Choose 1 opposing level 5 or lower Digimon to return to the bottom of the deck.", "デッキの下に戻すLv.5以下の相手のデジモン1体を選ぶ。", "選擇放回卡組下面的對方1隻Lv.5以下數碼寶貝。", "选择对方1只等级不高于Lv.5的数码宝贝，放回到其卡组最下方。"),
}

p_162("P-162") {
PROTECT: PromptRef("Choose 1 of your Digimon with the [DS] trait that can't have its DP reduced by your opponent's effects and isn't affected by ＜De-Digivolve＞ effects until their turn ends", "相手のターン終了まで相手の効果でDPをマイナスされず、≪退化≫の効果を受けない、特徴に「DS」を持つ自分のデジモン1体を選ぶ", "選擇我方1隻擁有「DS」特徵的數碼寶貝，使其在對方回合結束前不會因對方效果減少DP值，也不受《退化》效果影響", "选择我方1只拥有“DS”特征的数码宝贝，使其直到对方的回合结束为止不会因对方效果减少DP，也不受到《退化》效果影响"),
}

p_163("P-163") {
SUSPEND: PromptRef("Choose 1 opposing Digimon to suspend.", "レストさせる相手のデジモン1体を選ぶ。", "選擇休息的對方1隻數碼寶貝。", "选择转换为休息状态的对方1只数码宝贝。"),
}

p_164("P-164") {
STORE_GATE: PromptRef("Place 1 level 5 or lower Digimon card with [Aqua] or [Sea Animal] in any of its traits from your hand as this Digimon's bottom digivolution card to ＜Draw 1＞?", "自分の手札から特徴に「水棲」を含むLv.5以下のデジモンカード1枚をこのデジモンの進化元の下に置き、≪1ドロー≫する？", "從我方手牌中，將1張含有「水棲」特徵Lv.5以下的數碼寶貝卡放置在此數碼寶貝的進化元下面，並《1抽》？", "从我方手牌中，将1张特征中包含“水栖”且等级不高于Lv.5的数码宝贝卡牌置于此数码宝贝的进化源最下方，并《抽1张卡》？"),
CARD_PICK: PromptRef("Choose 1 level 5 or lower Digimon card with [Aqua] or [Sea Animal] in any of its traits from your hand to place as this Digimon's bottom digivolution card.", "このデジモンの進化元の下に置く、手札の特徴に「水棲」を含むLv.5以下のデジモンカード1枚を選ぶ。", "選擇我方手牌中1張含有「水棲」特徵Lv.5以下的數碼寶貝卡，放置在此數碼寶貝的進化元下面。", "选择我方手牌中1张特征中包含“水栖”且等级不高于Lv.5的数码宝贝卡牌，置于此数码宝贝的进化源最下方。"),
}

p_173("P-173") {
DE_DIGIVOLVE: PromptRef("Choose 1 opposing Digimon to De-Digivolve 4.", "退化4する相手のデジモン1体を選ぶ。", "選擇《退化4》的對方1隻數碼寶貝。", "选择《退化4》的对方1只数码宝贝。"),
READY: PromptRef("Unsuspend this Digimon?", "このデジモンをアクティブにする？", "將此數碼寶貝置為活動狀態？", "将此数码宝贝转换为活跃状态？"),
}

p_177("P-177") {
RETURN: PromptRef("Choose 1 card with [Growlmon] or [Gallantmon] in its name from your trash to return to your hand", "自分のトラッシュから、手札に戻す、名称に「グラウモン」か「デュークモン」を含むカード1枚を選ぶ", "從我方廢卡區，選擇要放回手牌的1張名稱包含「古拉獸」或「紅蓮騎士獸」的卡片", "从我方废弃区，选择要放回到手牌中的1张名称中包含“古拉兽”或“公爵兽”的卡牌"),
}

p_178("P-178") {
REDUCE: PromptRef("Choose 1 opposing Digimon to get -3000 DP for the turn.", "ターン終了までDP-3000する相手のデジモン1体を選ぶ。", "選擇對方1隻數碼寶貝，在回合結束前DP值-3000。", "选择对方1只数码宝贝，直到回合结束为止DP-3000。"),
DELETE: PromptRef("Choose 1 opposing Digimon with 4000 DP or less to delete.", "消滅させるDP4000以下の相手のデジモン1体を選ぶ。", "選擇要消滅的對方1隻DP值4000以下數碼寶貝。", "选择要消灭的对方1只DP不高于4000的数码宝贝。"),
}

p_171("P-171") {
DELETE: PromptRef("Choose 1 of your opponent's Digimon with no digivolution cards to delete", "消滅させる、進化元を持たない相手のデジモン1体を選ぶ", "選擇要消滅的對方1隻未持有進化元的數碼寶貝", "选择要消灭的对方1只没有进化源的数码宝贝"),
}

p_172("P-172") {
DELETE: PromptRef("Choose 1 opposing Digimon with 5000 DP or less to delete.", "消滅させるDP5000以下の相手のデジモン1体を選ぶ。", "選擇要消滅的對方1隻DP值5000以下數碼寶貝。", "选择要消灭的对方1只DP不高于5000的数码宝贝。"),
REDUCE: PromptRef("Choose 1 opposing Digimon to get -5000 DP for the turn.", "ターン終了までDP-5000する相手のデジモン1体を選ぶ。", "選擇對方1隻數碼寶貝，在回合結束前DP值-5000。", "选择对方1只数码宝贝，直到回合结束为止DP-5000。"),
}

p_174("P-174") {
DELETE: PromptRef("Choose 1 of your opponent's level 4 or lower Digimon to delete", "消滅させるLv.4以下の相手のデジモン1体を選ぶ", "選擇要消滅的對方1隻Lv.4以下的數碼寶貝", "选择要消灭的对方1只等级不高于Lv.4的数码宝贝"),
DE_DIGIVOLVE: PromptRef("Choose 1 opposing Digimon to De-Digivolve 1.", "退化1する相手のデジモン1体を選ぶ。", "選擇《退化1》的對方1隻數碼寶貝。", "选择《退化1》的对方1只数码宝贝。"),
}

p_167("P-167") {
COST: PromptRef("Trash 1 card with the [Mineral] or [Rock] trait from any of your Digimon's digivolution cards to reveal the top 3 cards of your deck?", "自分のデジモンの進化元から特徴に「鉱物型」/「鉱石型」を持つカード1枚を破棄して、自分のデッキの上から3枚オープンする？", "從我方數碼寶貝的進化元中，廢除1張擁有「礦物型」/「礦石型」特徵的卡片，並從我方卡組最上面翻開3張卡片？", "从我方数码宝贝的进化源中，丢弃1张拥有“矿物型”/“矿石型”特征的卡牌，并翻开我方卡组最上方的3张卡牌？"),
COST_PICK: PromptRef("Choose 1 card with the [Mineral] or [Rock] trait from any of your Digimon's digivolution cards to trash.", "破棄する自分のデジモンの進化元の特徴に「鉱物型」/「鉱石型」を持つカード1枚を選ぶ。", "選擇我方數碼寶貝進化元中1張擁有「礦物型」/「礦石型」特徵的卡片廢除。", "选择我方数码宝贝进化源中1张拥有“矿物型”/“矿石型”特征的卡牌丢弃。"),
CARD_PICK: PromptRef("Choose 1 revealed card with the [Mineral] or [Rock] trait to add to your hand or place as this Digimon's bottom digivolution card.", "手札に加えるかこのデジモンの進化元の下に置く、オープンした特徴に「鉱物型」/「鉱石型」を持つカード1枚を選ぶ。", "選擇翻開卡片中1張擁有「礦物型」/「礦石型」特徵的卡片，加入手牌或放置在此數碼寶貝的進化元下面。", "选择翻开卡牌中1张拥有“矿物型”/“矿石型”特征的卡牌，加入手牌或置于此数码宝贝进化源的最下方。"),
TO_HAND: PromptRef("Add to the hand.", "手札に加える。", "加入手牌。", "加入手牌。"),
UNDER: PromptRef("Place as this Digimon's bottom digivolution card.", "このデジモンの進化元の下に置く。", "放置在此數碼寶貝的進化元下面。", "置于此数码宝贝进化源最下方。"),
DESTINATION: PromptRef("Choose where to place the selected card.", "選んだカードの置き先を選ぶ。", "選擇已選卡片的放置位置。", "选择已选卡牌的放置位置。"),
DE_DIGIVOLVE: PromptRef("Choose 1 opposing Digimon to De-Digivolve 1.", "退化1する相手のデジモン1体を選ぶ。", "選擇《退化1》的對方1隻數碼寶貝。", "选择《退化1》的对方1只数码宝贝。"),
}

p_168("P-168") {
COST: PromptRef("Suspend this Tamer? Then, that Digimon may digivolve into a Digimon card with [Aqua] or [Sea Animal] in any of its traits in your hand with the digivolution cost reduced by 1.", "このテイマーをレストさせる？その後、そのデジモンを自分の手札の特徴に「水棲」を含むデジモンカードに支払う進化コスト-1で進化できる。", "使此馴獸師休息？之後，該數碼寶貝可耗費進化消耗值-1進化成我方手牌中含有「水棲」特徵的數碼寶貝卡片。", "将此驯兽师转换为休息状态？此后，可以将该数码宝贝以需支付的进化费用-1进化成我方手牌中特征中包含“水栖”的数码宝贝卡牌。"),
EVOLVE: PromptRef("Choose 1 Digimon card with [Aqua] or [Sea Animal] in any of its traits in your hand for that Digimon to digivolve into with the digivolution cost reduced by 1", "自分の手札から、そのデジモンが支払う進化コスト-1で進化する、特徴に「水棲」を含むデジモンカード1枚を選ぶ", "從我方手牌，選擇該數碼寶貝要耗費進化消耗值-1進化成的1張含有「水棲」特徵的數碼寶貝卡片", "从我方手牌，选择该数码宝贝要以需支付的进化费用-1进化成的1张特征中包含“水栖”的数码宝贝卡牌"),
}

p_169("P-169") {
COST: PromptRef("Suspend this Tamer to resolve its effect?", "このテイマーをレストさせて効果を発揮する？", "使此馴獸師休息並發揮效果？", "将此驯兽师转换为休息状态并发动效果？"),
CARD_PICK: PromptRef("Choose 1 card with the [Mineral] or [Rock] trait in your trash to place as the bottom digivolution card.", "進化元の下に置く、自分のトラッシュの特徴に「鉱物型」/「鉱石型」を持つカード1枚を選ぶ。", "選擇要放置在進化元下面的我方廢卡區中1張擁有「礦物型」/「礦石型」特徵的卡片。", "选择要置于进化源最下方的我方废弃区中1张拥有“矿物型”/“矿石型”特征的卡牌。"),
HOST_PICK: PromptRef("Choose 1 of your [Mineral] or [Rock] trait Digimon whose digivolution cards were trashed by effects to receive the card.", "進化元が効果で破棄された、特徴に「鉱物型」/「鉱石型」を持つ自分のデジモン1体を選ぶ。", "選擇要接受卡片的我方1隻進化元因效果被廢除、擁有「礦物型」/「礦石型」特徵的數碼寶貝。", "选择要接受卡牌的我方1只进化源因效果被丢弃、拥有“矿物型”/“矿石型”特征的数码宝贝。"),
}

p_170("P-170") {
COST: PromptRef("Return 3 cards with [Three Musketeers] in their texts from your trash to the bottom of your deck to reduce the play cost by 6?", "自分のトラッシュの「三銃士」の記述があるカード3枚をデッキの下に戻して支払う登場コスト-6にする？", "將我方廢卡區3張有記載「三槍手」的卡片放回卡組下面，耗費登場消耗值-6？", "将我方废弃区3张记述有“三枪手”的卡牌放回到卡组最下方，并使需支付的登场费用-6？"),
COST_PICK: PromptRef("Choose exactly 3 cards with [Three Musketeers] in their texts from your trash to return to the bottom of your deck.", "デッキの下に戻す、自分のトラッシュの「三銃士」の記述があるカード3枚を選ぶ。", "選擇我方廢卡區3張有記載「三槍手」的卡片，放回卡組下面。", "选择我方废弃区3张记述有“三枪手”的卡牌，放回到卡组最下方。"),
PLAY: PromptRef("You may play 1 Digimon card with the [Three Musketeers] trait and a play cost of 12 or less from your hand or trash without paying the cost.", "自分の手札かトラッシュから特徴に「三銃士」を持つ登場コスト12以下のデジモンカード1枚をコストを支払わずに登場できる。", "從我方手牌或廢卡區中，1張擁有「三槍手」特徵登場消耗值12以下的數碼寶貝卡可不需耗費消耗值登場。", "可以从我方手牌或废弃区中，不支付费用登场1张拥有“三枪手”特征且登场费用不高于12的数码宝贝卡牌。"),
}

p_175("P-175") {
COST: PromptRef("Suspend this Tamer to digivolve one of your Digimon?", "このテイマーをレストさせて自分のデジモンを進化させる？", "使此馴獸師休息並進化我方數碼寶貝？", "将此驯兽师转换为休息状态并进化我方数码宝贝？"),
HOST: PromptRef("Choose 1 of your level 4 or higher Digimon to digivolve.", "進化するLv.4以上の自分のデジモン1体を選ぶ。", "選擇進化的我方1隻Lv.4以上數碼寶貝。", "选择进化的我方1只Lv.4或更高等级数码宝贝。"),
EVOLVE: PromptRef("Choose 1 Digimon card in your hand with the [Rock Dragon], [Earth Dragon], [Machine Dragon] or [Sky Dragon] trait to digivolve into with the cost reduced by 2.", "進化コスト-2で進化する、自分の手札の特徴に「岩竜型」/「地竜型」/「機竜型」/「天竜型」を持つデジモンカード1枚を選ぶ。", "選擇要耗費進化消耗值-2進化成的我方手牌中1張擁有「岩龍型」/「地龍型」/「機龍型」/「天龍型」特徵的數碼寶貝卡。", "选择要以需支付的进化费用-2进化成的我方手牌中1张拥有“岩龙型”/“地龙型”/“机龙型”/“天龙型”特征的数码宝贝卡牌。"),
}

p_176("P-176") {
GATE: PromptRef("Digivolve this Digimon into a Digimon card with the [Chronicle] trait in your hand?", "このデジモンを手札の特徴に「クロニクル」を持つデジモンカードに進化させる？", "將此數碼寶貝進化成手牌中擁有「編年史」特徵的數碼寶貝卡？", "将此数码宝贝进化成手牌中拥有“Chronicle”特征的数码宝贝卡牌？"),
EVOLVE: PromptRef("Choose 1 Digimon card with the [Chronicle] trait in your hand to digivolve into.", "進化する手札の特徴に「クロニクル」を持つデジモンカード1枚を選ぶ。", "選擇手牌中1張擁有「編年史」特徵的數碼寶貝卡進化。", "选择手牌中1张拥有“Chronicle”特征的数码宝贝卡牌进化。"),
}

p_179("P-179") {
PLACE_GATE: PromptRef("Place 1 Option card with the [Device] trait from your hand or trash in the battle area to give this Digimon +3000 DP until your opponent's turn ends?", "自分の手札かトラッシュの特徴に「デヴァイス」を持つオプションカード1枚をバトルエリアに置き、相手のターン終了まで、このデジモンをDP+3000する？", "從我方手牌或廢卡區中，將1張擁有「裝置」特徵的行動卡放置在戰鬥區，在對方回合結束前，此數碼寶貝的DP值+3000？", "从我方手牌或废弃区中，将1张拥有“装置”特征的选项卡牌置于战斗区，直到对方的回合结束为止，此数码宝贝的DP+3000？"),
DEVICE_PICK: PromptRef("Choose 1 Option card with the [Device] trait from your hand or trash to place in the battle area.", "バトルエリアに置く自分の手札かトラッシュの特徴に「デヴァイス」を持つオプションカード1枚を選ぶ。", "選擇我方手牌或廢卡區中1張擁有「裝置」特徵的行動卡，放置在戰鬥區。", "选择我方手牌或废弃区中1张拥有“装置”特征的选项卡牌，置于战斗区。"),
TRASH_GATE: PromptRef("Trash 1 of your battle-area Option cards to delete 1 of your opponent's Digimon with a play cost of 9 or less?", "バトルエリアの自分のオプションカード1枚を破棄して登場コスト9以下の相手のデジモン1体を消滅させる？", "廢除我方1張戰鬥區的行動卡，消滅對方1隻登場消耗值9以下的數碼寶貝？", "丢弃我方战斗区1张选项卡牌，并消灭对方1只登场费用不高于9的数码宝贝？"),
OPTION_PICK: PromptRef("Choose 1 of your battle-area Option cards to trash.", "破棄するバトルエリアの自分のオプションカード1枚を選ぶ。", "選擇廢除的我方1張戰鬥區行動卡。", "选择丢弃的我方战斗区中的1张选项卡牌。"),
DELETE: PromptRef("Choose 1 opposing Digimon with play cost 9 or less to delete.", "消滅させる登場コスト9以下の相手のデジモン1体を選ぶ。", "選擇消滅的對方1隻登場消耗值9以下數碼寶貝。", "选择消灭的对方1只登场费用不高于9的数码宝贝。"),
}

p_180("P-180") {
DELETE: PromptRef("Choose 1 of your opponent's Digimon with 7000 DP or less to delete", "消滅させるDP7000以下の相手のデジモン1体を選ぶ", "選擇要消滅的對方1隻DP值7000以下的數碼寶貝", "选择要消灭的对方1只DP不高于7000的数码宝贝"),
HOST: PromptRef("Choose 1 of your Digimon with the [Three Musketeers] trait to place this card under as its bottom digivolution card", "このカードを進化元の下に置く、特徴に「三銃士」を持つ自分のデジモン1体を選ぶ", "選擇我方1隻擁有「三槍手」特徵的數碼寶貝，將此卡片放置在其進化元最下面", "选择我方1只拥有“三枪手”特征的数码宝贝，将此卡牌置于其进化源最下方"),
SECURITY: PromptRef("Choose 1 opposing Digimon with the highest DP to delete.", "消滅させる最もDPの高い相手のデジモン1体を選ぶ。", "選擇消滅的對方1隻DP值最高數碼寶貝。", "选择消灭的对方1只DP最高的数码宝贝。"),
}

p_076("P-076") {
DELETE_PICK: PromptRef("Choose opposing Digimon with 3000 DP or less to delete, 1 for each of this Digimon's colors.", "このデジモンの色1色ごとに消滅させる、DP3000以下の相手のデジモン1体を選ぶ。", "此數碼寶貝每種顏色，選擇要消滅的對方1隻DP值3000以下數碼寶貝。", "此数码宝贝每种颜色，选择要消灭的对方1只DP不高于3000的数码宝贝。"),
}

p_074("P-074") {
TRASH_GATE: PromptRef("Trash up to 3 cards from the top of your security stack to reduce the digivolution cost by 1 per card?", "自分のセキュリティを上から3枚まで破棄し、1枚ごとに支払う進化コスト-1にする？", "從我方安全區最上面廢除至多3張卡片，以此效果每廢除1張卡片，耗費進化消耗值-1？", "丢弃我方安防区最上方最多3张卡牌，通过此效果每丢弃1张卡牌，需支付的进化费用-1？"),
TRASH_COUNT: PromptRef("Choose how many top security cards to trash; reduce the digivolution cost by that many.", "破棄する自分のセキュリティの枚数を選ぶ。その枚数だけ支払う進化コストを減らす。", "選擇要從我方安全區最上面廢除的張數，減少相同數量的進化消耗值。", "选择要从我方安防区最上方丢弃的卡牌张数，减少相同数量的进化费用。"),
}

p_077("P-077") {
RETURN_GATE: PromptRef("Reveal 1 purple card in your hand and return it to the top of your deck?", "手札の紫のカード1枚をオープンし、デッキの上に戻す？", "翻開我方手牌中1張紫色卡片，並放回卡組上面？", "翻开手牌中的1张紫色卡牌，并放回到卡组最上方？"),
RETURN_PICK: PromptRef("Choose 1 purple card in your hand to reveal and return to the top of your deck.", "オープンしてデッキの上に戻す手札の紫のカード1枚を選ぶ。", "選擇我方手牌中要翻開並放回卡組上面的1張紫色卡片。", "选择手牌中要翻开并放回卡组最上方的1张紫色卡牌。"),
}

p_073("P-073") {
PREVENT_GATE: PromptRef("Trash 2 same-level digivolution cards to prevent this Digimon from being deleted in battle?", "同じLv.の進化元2枚を破棄し、このデジモンがバトルで消滅するのを防ぐ？", "廢除此數碼寶貝2張相同Lv.的進化元，使其不會因戰鬥而消滅？", "丢弃此数码宝贝的2张Lv.相同的进化源，使其不会因战斗而消灭？"),
LEVEL_PICK: PromptRef("Choose the shared level of the 2 digivolution cards to trash.", "破棄する進化元2枚の共通Lv.を選ぶ。", "選擇要廢除的2張進化元的共同Lv.。", "选择要丢弃的2张进化源的共同Lv.。"),
PAIR_PICK: PromptRef("Choose 2 same-level digivolution cards to trash.", "破棄する同じLv.の進化元2枚を選ぶ。", "選擇要廢除的2張相同Lv.的進化元。", "选择要丢弃的2张Lv.相同的进化源。"),
BOUNCE_PICK: PromptRef("Choose 2 opposing level 3 Digimon to return to hand, or as many as are available.", "手札に戻すLv.3の相手のデジモン2体を選ぶ。2体未満なら可能な限り選ぶ。", "選擇要放回手牌的對方2隻Lv.3數碼寶貝；不足2隻則盡量選擇。", "选择要放回手牌的对方2只Lv.3数码宝贝；不足2只则尽可能选择。"),
}

p_072("P-072") {
PREVENT_GATE: PromptRef("Trash 2 same-level digivolution cards to prevent this Digimon from leaving?", "同じLv.の進化元2枚を破棄し、このデジモンを離れさせない？", "廢除此數碼寶貝2張相同Lv.的進化元，使其不會離場？", "丢弃此数码宝贝的2张Lv.相同的进化源，使其不会离开战斗区？"),
LEVEL_PICK: PromptRef("Choose the shared level of the 2 digivolution cards to trash.", "破棄する進化元2枚の共通Lv.を選ぶ。", "選擇要廢除的2張進化元的共同Lv.。", "选择要丢弃的2张进化源的共同Lv.。"),
PAIR_PICK: PromptRef("Choose 2 same-level digivolution cards to trash.", "破棄する同じLv.の進化元2枚を選ぶ。", "選擇要廢除的2張相同Lv.的進化元。", "选择要丢弃的2张Lv.相同的进化源。"),
DELETE_PICK: PromptRef("Choose 1 opposing Digimon with 5000 DP or less to delete.", "消滅させるDP5000以下の相手のデジモン1体を選ぶ。", "選擇要消滅的對方1隻DP值5000以下的數碼寶貝。", "选择要消灭的对方1只DP不高于5000的数码宝贝。"),
}

p_102("P-102") {
DELETE_GATE: PromptRef("Delete 1 of your Digimon to delete 2 opposing Digimon with 5000 DP or less?", "自分のデジモン1体を消滅させ、DP5000以下の相手のデジモン2体を消滅させる？", "消滅我方1隻數碼寶貝，並消滅對方2隻DP值5000以下的數碼寶貝？", "消灭我方的1只数码宝贝，并消灭对方2只DP不高于5000的数码宝贝？"),
COST_PICK: PromptRef("Choose 1 of your Digimon to delete for the effect. This Digimon may be chosen.", "効果のために消滅させる自分のデジモン1体を選ぶ。このデジモンも選べる。", "選擇為此效果消滅的我方1隻數碼寶貝，也可以選擇此數碼寶貝。", "选择为此效果消灭的我方1只数码宝贝，也可以选择此数码宝贝。"),
TARGET_PICK: PromptRef("Choose 2 opposing Digimon with 5000 DP or less to delete, or as many as are available.", "消滅させるDP5000以下の相手のデジモン2体を選ぶ。2体未満なら可能な限り選ぶ。", "選擇要消滅的對方2隻DP值5000以下數碼寶貝；不足2隻則盡量選擇。", "选择要消灭的对方2只DP不高于5000的数码宝贝；不足2只则尽可能选择。"),
PLAY_GATE: PromptRef("Play 1 purple or red level 3 Digimon card from your trash without paying the cost?", "自分のトラッシュから紫か赤のLv.3デジモンカード1枚をコストを支払わずに登場させる？", "從我方廢卡區使1張紫色或紅色Lv.3數碼寶貝卡片不需耗費消耗值登場？", "从我方废弃区中不支付费用登场1张紫色或红色Lv.3的数码宝贝卡牌？"),
}

p_098("P-098") {
PROTECT_PICK: PromptRef("Choose 1 of your blue Digimon to prevent it from being deleted in battle until the end of your opponent's next turn.", "青の自分のデジモン1体を選び、次の相手のターン終了までバトルで消滅しなくする。", "選擇我方1隻藍色數碼寶貝，使其在下一個對方回合結束前對戰不會消滅。", "选择我方1只蓝色数码宝贝，使其直到下个对方的回合结束为止在战斗中不会被消灭。"),
RUSH_PICK: PromptRef("Choose 1 of your blue Digimon to gain Rush for the turn.", "このターン≪速攻≫を得る青の自分のデジモン1体を選ぶ。", "選擇我方1隻藍色數碼寶貝，使其在這個回合獲得《速攻》。", "选择我方1只蓝色数码宝贝，使其本回合中获得≪速攻≫。"),
}

p_085("P-085") {
EVOLVE_GATE: PromptRef("Digivolve this Digimon into a Dark Animal or Undead Digimon card in your trash by paying the digivolution cost?", "このデジモンを自分のトラッシュの魔獣型かアンデッド型のデジモンカードに進化コストを支払って進化させる？", "耗費進化消耗值，使此數碼寶貝進化成我方廢卡區的魔獸型或不死型數碼寶貝卡？", "支付进化费用，将此数码宝贝进化成我方废弃区中的魔兽型或不死型数码宝贝卡牌？"),
EVOLVE_PICK: PromptRef("Choose a Dark Animal or Undead Digimon card in your trash that can digivolve from this Digimon.", "このデジモンから進化できる自分のトラッシュの魔獣型かアンデッド型のデジモンカード1枚を選ぶ。", "選擇我方廢卡區可由此數碼寶貝進化的1張魔獸型或不死型數碼寶貝卡。", "选择我方废弃区中可由此数码宝贝进化的1张魔兽型或不死型数码宝贝卡牌。"),
}

p_119("P-119") {
    COLOR_PICK: PromptRef("Choose 1 red or yellow card with 2 or more colors to add to your hand.", "手札に加える赤/黄を含む2色以上のカード1枚を選ぶ。", "選擇加入手牌的1張含有紅色/黃色的2色以上卡片。", "选择加入手牌的1张颜色为2种或更多且包含红色/黄色的卡牌。"),
    TAMER_PICK: PromptRef("Choose 1 Tamer card with [Yolei Inoue] in its name to add to your hand.", "手札に加える名称に「井ノ上京」を含むテイマーカード1枚を選ぶ。", "選擇加入手牌的1張名稱包含「井上京」的馴獸師卡。", "选择加入手牌的1张名称中包含“井上京”的驯兽师卡牌。"),
    GROUP_COLOR: HeadingRef("red or yellow card with 2 or more colors", "赤/黄を含む2色以上のカード", "含有紅色/黃色的2色以上卡片", "颜色为2种或更多且包含红色/黄色的卡牌"),
    GROUP_TAMER: HeadingRef("Tamer card with [Yolei Inoue] in its name", "名称に「井ノ上京」を含むテイマーカード", "名稱包含「井上京」的馴獸師卡", "名称中包含“井上京”的驯兽师卡牌"),
}

p_118("P-118") {
    COLOR_PICK: PromptRef("Choose 1 matching card with 2 or more colors to add to your hand.", "手札に加える対象の2色以上のカード1枚を選ぶ。", "選擇加入手牌的1張符合條件的2色以上卡片。", "选择加入手牌的1张符合条件且颜色为2种或更多的卡牌。"),
    TAMER_PICK: PromptRef("Choose 1 matching Tamer card to add to your hand.", "手札に加える対象のテイマーカード1枚を選ぶ。", "選擇加入手牌的1張符合名稱條件的馴獸師卡。", "选择加入手牌的1张符合名称条件的驯兽师卡牌。"),
    GROUP_COLOR: HeadingRef("green or blue card with 2 or more colors", "緑/青を含む2色以上のカード", "含有綠色/藍色的2色以上卡片", "颜色为2种或更多且包含绿色/蓝色的卡牌"),
    GROUP_TAMER: HeadingRef("Tamer card with [Ken Ichijoji] in its name", "名称に「一乗寺賢」を含むテイマーカード", "名稱包含「一乘寺賢」的馴獸師卡", "名称中包含“一乘寺贤”的驯兽师卡牌"),
}

p_115("P-115") {
    PLAY: PromptRef("Play 1 Tamer card with [Nene Amano] or [Yuu Amano] in its name from your hand or trash without paying the cost?", "自分の手札かトラッシュから名称に「天野ネネ」/「天野ユウ」を含むテイマーカード1枚をコストを支払わずに登場させる？", "從我方手牌或廢卡區，使1張名稱包含「天野寧寧」/「天野悠」的馴獸師卡不需耗費消耗值登場？", "从我方手牌或废弃区中，不支付费用登场1张名称中包含“天野音音”/“天野悠”的驯兽师卡牌？"),
}

p_114("P-114") {
    TOKEN_GATE: PromptRef("Play 1 [Diaboromon] Token without paying the cost?", "「ディアボロモン」のトークン1体をコストを支払わずに登場させる？", "使1隻「超惡魔獸」的指示物不需耗費消耗值登場？", "不支付费用登场1只“超恶魔兽”的替代卡？"),
    DELETE_GATE: PromptRef("Delete 1 of your opponent's Digimon with a play cost of 3 or less, adding 2 to the maximum for each of your [Diaboromon]?", "登場コスト3以下（自分の「ディアボロモン」1体ごとに上限+2）の相手のデジモン1体を消滅させる？", "消滅對方1隻登場消耗值3以下的數碼寶貝（我方每有1隻「超惡魔獸」，上限+2）？", "消灭对方1只登场费用不高于3的数码宝贝（我方场上每存在1只“超恶魔兽”，上限+2）？"),
    DELETE_PICK: PromptRef("Choose 1 of your opponent's Digimon with a play cost of 3 or less to delete, adding 2 to the maximum for each of your [Diaboromon]", "消滅させる、登場コスト3以下（自分の「ディアボロモン」1体ごとに上限+2）の相手のデジモン1体を選ぶ", "選擇要消滅的對方1隻登場消耗值3以下的數碼寶貝（我方每有1隻「超惡魔獸」，上限+2）", "选择要消灭的对方1只登场费用不高于3的数码宝贝（我方场上每存在1只“超恶魔兽”，上限+2）"),
}

p_112("P-112") {
    EOS_PICK: PromptRef("Choose 1 [Eosmon] to add to your hand.", "手札に加える「エオスモン」1枚を選ぶ。", "選擇加入手牌的1張「厄俄斯獸」。", "选择加入手牌的1张“厄俄斯兽”。"),
    MENOA_PICK: PromptRef("Choose 1 [Menoa Bellucci] to add to your hand.", "手札に加える「メノア・ベルッチ」1枚を選ぶ。", "選擇加入手牌的1張「梅諾雅・貝魯奇」。", "选择加入手牌的1张“梅诺瓦·贝卢奇”。"),
    PLACE: PromptRef("Place this Digimon as 1 of your [Eosmon]'s bottom digivolution card to play 1 [Menoa Bellucci] from your hand without paying the cost?", "このデジモンを自分の「エオスモン」1体の進化元の下に置き、自分の手札から「メノア・ベルッチ」1枚をコストを支払わずに登場させる？", "將此數碼寶貝放置到我方1隻「厄俄斯獸」的進化元下面，使我方手牌中1張「梅諾雅・貝魯奇」不需耗費消耗值登場？", "将此数码宝贝置于我方1只“厄俄斯兽”的进化源最下方，不支付费用登场我方手牌中的1张“梅诺瓦·贝卢奇”？"),
    HOST: PromptRef("Choose 1 of your [Eosmon] to receive this Digimon as its bottom digivolution card.", "このデジモンを進化元の下に置く自分の「エオスモン」1体を選ぶ。", "選擇接受此數碼寶貝放置在進化元下面的我方1隻「厄俄斯獸」。", "选择接受此数码宝贝置于进化源最下方的我方1只“厄俄斯兽”。"),
    EVOLVE: PromptRef("Digivolve this Digimon into an [Eosmon] in your hand with the cost reduced by 3?", "このデジモンを自分の手札の「エオスモン」に進化コスト-3で進化させる？", "將此數碼寶貝以進化消耗值-3進化成我方手牌的「厄俄斯獸」？", "以进化费用-3将此数码宝贝进化成我方手牌中的“厄俄斯兽”？"),
    EVOLVE_CARD: PromptRef("Choose the [Eosmon] card in your hand to digivolve into.", "進化先の自分の手札の「エオスモン」1枚を選ぶ。", "選擇要進化成的我方手牌中1張「厄俄斯獸」。", "选择要进化成的我方手牌中1张“厄俄斯兽”。"),
    GROUP_EOS: HeadingRef("[Eosmon]", "「エオスモン」", "「厄俄斯獸」", "“厄俄斯兽”"),
    GROUP_MENOA: HeadingRef("[Menoa Bellucci]", "「メノア・ベルッチ」", "「梅諾雅・貝魯奇」", "“梅诺瓦·贝卢奇”"),
}

p_111("P-111") {
    TARGET: PromptRef("Choose 1 opposing Digimon to get -3000 DP for each of your Digimon this turn.", "このターン自分のデジモン1体ごとにDP-3000する相手のデジモン1体を選ぶ。", "選擇此回合我方每有1隻數碼寶貝DP值-3000的對方1隻數碼寶貝。", "选择本回合我方每存在1只数码宝贝DP-3000的对方1只数码宝贝。"),
    PLAY: PromptRef("Play 1 yellow or black level 3 Digimon card from your hand without paying the cost?", "自分の手札から黄/黒のLv.3のデジモンカード1枚をコストを支払わずに登場させる？", "從我方手牌中，使1張黃色/黑色Lv.3的數碼寶貝卡片不需耗費消耗值登場？", "从我方手牌中，不支付费用登场1张黄色/黑色Lv.3的数码宝贝卡牌？"),
}

p_110("P-110") {
    PLAY_TRASH: PromptRef("Play 1 [Veemon] or [Wormmon] from your trash suspended without paying the cost?", "自分のトラッシュから「ブイモン」/「ワームモン」1枚をコストを支払わずにレスト状態で登場させる？", "從我方廢卡區中，1張「V仔獸」/「蟲蟲獸」可不需耗費消耗值以休息狀態登場？", "从我方废弃区中，不支付费用以休息状态登场1张“V仔兽”/“虫虫兽”？"),
    PLAY_HAND: PromptRef("Play 1 [Veemon] or [Wormmon] from your hand suspended without paying the cost?", "自分の手札から「ブイモン」/「ワームモン」1枚をコストを支払わずにレスト状態で登場させる？", "從我方手牌中，1張「V仔獸」/「蟲蟲獸」可不需耗費消耗值以休息狀態登場？", "从我方手牌中，不支付费用以休息状态登场1张“V仔兽”/“虫虫兽”？"),
}

p_109("P-109") {
    SUSPEND: PromptRef("Choose 1 Digimon to suspend.", "レストさせるデジモン1体を選ぶ。", "選擇休息的1隻數碼寶貝。", "选择转换为休息状态的1只数码宝贝。"),
    UNSUSPEND: PromptRef("Choose 1 Digimon to unsuspend.", "アクティブにするデジモン1体を選ぶ。", "選擇置為活動狀態的1隻數碼寶貝。", "选择转换为活跃状态的1只数码宝贝。"),
    PLAY: PromptRef("Play 1 Tamer card or 1 Digimon card with 4000 DP or less from your hand without paying the cost?", "自分の手札からテイマーカードかDP4000以下のデジモンカード1枚をコストを支払わずに登場させる？", "從我方手牌中，使1張馴獸師卡或DP值4000以下的數碼寶貝卡不需耗費消耗值登場？", "从我方手牌中，不支付费用登场1张驯兽师卡牌或DP不高于4000的数码宝贝卡牌？"),
}

p_097("P-097") {
    RETURN_DESTINATION: PromptRef("Return all revealed cards to the top or to the bottom of the deck?","オープンしたカード全てをデッキの上と下のどちらに戻す？","將翻開的卡片全數放回卡組上面或下面？","将翻开的卡牌全部放回卡组最上方还是最下方？"),
    TOP: PromptRef("Return all to the top","全てデッキの上に戻す","全數放回卡組上面","全部放回卡组最上方"),
    BOTTOM: PromptRef("Return all to the bottom","全てデッキの下に戻す","全數放回卡組下面","全部放回卡组最下方"),
}

p_095("P-095") {
    TARGET: PromptRef("Choose 1 of your opponent's Digimon: its [When Digivolving] effects don't activate and it gets -6000 DP until the end of your opponent's turn.","相手のターン終了まで【進化時】効果を発揮せず、DP-6000する相手のデジモン1体を選ぶ。","選擇對方1隻數碼寶貝，在對方回合結束前不發揮【進化時】效果、DP值-6000。","选择对方1只数码宝贝，直到对方的回合结束为止不发动【进化时】效果，且DP-6000。"),
    SECURITY_TARGET: PromptRef("Choose 1 opposing Digimon to get -6000 DP for this turn.","このターンDP-6000する相手のデジモン1体を選ぶ。","選擇此回合DP值-6000的對方1隻數碼寶貝。","选择本回合DP-6000的对方1只数码宝贝。"),
}

p_108("P-108") {
        REVEAL_PICK: PromptRef("Choose 1 purple card to add to your hand.", "手札に加える紫のカード1枚を選ぶ。", "選擇加入手牌的1張紫色卡片。", "选择加入手牌的1张紫色卡牌。"),
        DELAY_GATE: PromptRef("Trash this Option? Then, 1 of your Digimon may digivolve into a purple Digimon card in your hand with the digivolution cost reduced by 2.", "このオプションを破棄する？その後、自分のデジモン1体を自分の手札の紫のデジモンカードに支払う進化コスト-2で進化できる。", "廢除此行動卡？之後，我方1隻數碼寶貝可耗費進化消耗值-2進化成我方手牌中的紫色數碼寶貝卡片。", "丢弃此选项卡牌？此后，可以将我方1只数码宝贝以需支付的进化费用-2进化成我方手牌中的紫色数码宝贝卡牌。"),
        EVOLVE_TARGET: PromptRef("Choose 1 of your Digimon to digivolve, or skip.", "進化する自分のデジモン1体を選ぶか、スキップする。", "選擇進化的我方1隻數碼寶貝，或略過。", "选择要进化的我方1只数码宝贝，或跳过。"),
        EVOLVE_CARD: PromptRef("Choose 1 purple Digimon card in your hand to digivolve into with the digivolution cost reduced by 2", "自分の手札から、支払う進化コスト-2で進化する紫のデジモンカード1枚を選ぶ", "從我方手牌，選擇要耗費進化消耗值-2進化成的1張紫色數碼寶貝卡片", "从我方手牌，选择要以需支付的进化费用-2进化成的1张紫色数码宝贝卡牌"),
    }

p_107("P-107") {
        REVEAL_PICK: PromptRef("Choose 1 black card to add to your hand.", "手札に加える黒のカード1枚を選ぶ。", "選擇加入手牌的1張黑色卡片。", "选择加入手牌的1张黑色卡牌。"),
        DELAY_GATE: PromptRef("Trash this Option to digivolve 1 of your Digimon into a black Digimon card in your hand with the digivolution cost reduced by 2?", "このオプションを破棄し、自分のデジモン1体を手札の黒のデジモンカードに支払う進化コスト-2で進化させる？", "廢除此行動卡，將我方1隻數碼寶貝以耗費進化消耗值-2進化成手牌中的黑色數碼寶貝卡？", "丢弃此选项卡牌，以需支付的进化费用-2将我方1只数码宝贝进化成手牌中的黑色数码宝贝卡牌？"),
        EVOLVE_TARGET: PromptRef("Choose 1 of your Digimon to digivolve, or skip.", "進化する自分のデジモン1体を選ぶか、スキップする。", "選擇進化的我方1隻數碼寶貝，或略過。", "选择要进化的我方1只数码宝贝，或跳过。"),
        EVOLVE_CARD: PromptRef("Choose the black Digimon card in your hand to digivolve into.", "進化先の手札の黒のデジモンカード1枚を選ぶ。", "選擇進化成的手牌中1張黑色數碼寶貝卡。", "选择要进化成的手牌中1张黑色数码宝贝卡牌。"),
    }

p_094("P-094") {
DELETE_PICK: PromptRef("Choose opponent Digimon and Tamers within this effect's combined play cost limit to delete.", "この効果の登場コスト合計の上限以下になるように、消滅させる相手のデジモンとテイマーを選ぶ。", "依此效果的登場消耗值合計上限，選擇要消滅的對方數碼寶貝和馴獸師。", "按此效果的登场费用合计上限，选择要消灭的对方数码宝贝和驯兽师。"),
SWITCH_GATE: PromptRef("Return 2 [Vemmon] from 1 of your [Galacticmon]'s digivolution cards to the bottom of the deck to switch the attack target to this Digimon?", "自分の「ラグナモン」1体の進化元の「ベムモン」2枚をデッキの下に戻し、アタックの対象をこのデジモンに変更する？", "將我方1隻「末日浩劫獸」的進化元2張「異眼獸」放回卡組下面，讓攻擊對象變為此數碼寶貝？", "将我方1只“诸神黄昏兽”进化源中的2张“贝姆兽”放回卡组最下方，将攻击对象变更为此数码宝贝？"),
GALACTIC_PICK: PromptRef("Choose 1 of your [Galacticmon] to return digivolution cards from.", "進化元を戻す自分の「ラグナモン」1体を選ぶ。", "選擇要放回進化元的我方1隻「末日浩劫獸」。", "选择要放回进化源的我方1只“诸神黄昏兽”。"),
VEMMON_PICK: PromptRef("Choose 2 [Vemmon] digivolution cards to return to the bottom of the deck in your chosen order.", "好きな順番でデッキの下に戻す、進化元の「ベムモン」2枚を選ぶ。", "依選擇的順序，選擇放回卡組下面的2張進化元「異眼獸」。", "按选择的顺序，选择要放回卡组最下方的2张进化源“贝姆兽”。"),
}

p_092("P-092") {
EVOLVE_MAIN_GATE: PromptRef("Digivolve this Digimon into [Wingdramon] in your hand for cost 3, ignoring digivolution requirements?", "このデジモンを手札の「ウイングドラモン」に進化条件を無視して進化コスト3で進化する？", "使此數碼寶貝無視進化條件，以進化消耗值3進化成手牌中的「翼龍獸」？", "无视进化条件，支付3进化费用将此数码宝贝进化成手牌中的“翼龙兽”？"),
EVOLVE_INHERITED_GATE: PromptRef("Digivolve this Digimon into [Wingdramon] in your hand without paying the cost?", "このデジモンを手札の「ウイングドラモン」にコストを支払わずに進化する？", "使此數碼寶貝不需耗費消耗值進化成手牌中的「翼龍獸」？", "不支付费用将此数码宝贝进化成手牌中的“翼龙兽”？"),
EVOLVE_PICK: PromptRef("Choose the [Wingdramon] in your hand to digivolve into.", "進化する手札の「ウイングドラモン」1枚を選ぶ。", "選擇要進化成的手牌「翼龍獸」1張。", "选择要进化成的手牌中1张“翼龙兽”。"),
}

p_089("P-089") {
HAND_PICK: PromptRef("You may trash up to 3 blue cards in your hand.", "手札の青のカード3枚までを破棄できる。", "可廢除手牌至多3張藍色卡片。", "可以丢弃手牌中的最多3张蓝色卡牌。"),
UNDER_PICK: PromptRef("You may choose 1 card under an opponent's Digimon or Tamer to trash.", "相手のデジモンかテイマーの下からカード1枚を選んで破棄できる。", "可選擇並廢除對方數碼寶貝或馴獸師下面的卡片1張。", "可以选择并丢弃对方数码宝贝或驯兽师下方的1张卡牌。"),
LOCK_PICK: PromptRef("Choose 1 of your opponent's Digimon or Tamers without cards under it to prevent it from suspending until the end of your opponent's next turn.", "相手の下にカードが無いデジモンかテイマー1体を選び、次の相手のターン終了までレストできなくする。", "選擇對方1隻下面沒有卡片的數碼寶貝或馴獸師，使其在下一個對方回合結束前無法休息。", "选择对方1只下方没有卡牌的数码宝贝或驯兽师，使其直到下个对方的回合结束为止无法转换为休息状态。"),
RECYCLE_GATE: PromptRef("Return 3 cards with [Jellymon] in their texts from your trash to the bottom of the deck to end the attack?", "自分のトラッシュの「ジェリーモン」の記述があるカード3枚をデッキの下に戻して、そのアタックを終了する？", "將我方廢卡區3張有記載「海蜇獸」的卡片放回卡組下面，結束該攻擊？", "将我方废弃区中3张记述有“洁莉兽”的卡牌放回到卡组最下方，结束该次攻击？"),
RECYCLE_PICK: PromptRef("Choose 3 cards with [Jellymon] in their texts from your trash to return to the bottom of the deck in any order.", "好きな順番でデッキの下に戻す、自分のトラッシュの「ジェリーモン」の記述があるカード3枚を選ぶ。", "選擇我方廢卡區3張有記載「海蜇獸」的卡片，依任意順序放回卡組下面。", "选择我方废弃区中3张记述有“洁莉兽”的卡牌，自选顺序放回到卡组最下方。"),
}

p_093("P-093") { SUSPEND_PICK: PromptRef("Choose 1 opponent Digimon to suspend.", "レストさせる相手のデジモン1体を選ぶ。", "選擇要使其休息的對方1隻數碼寶貝。", "选择要转换为休息状态的对方1只数码宝贝。"), }

p_091("P-091") { RETURN_PICK: PromptRef("Choose 1 red or purple Digimon card from your trash to return to the hand.", "手札に戻す、自分のトラッシュの赤か紫のデジモンカード1枚を選ぶ。", "選擇放回手牌的我方廢卡區1張紅色或紫色數碼寶貝卡。", "选择要放回手牌的我方废弃区中1张红色或紫色数码宝贝卡牌。"), }

p_090("P-090") {
SUSPEND_PICK: PromptRef("Choose 2 opponent Digimon to suspend, or as many as possible.", "レストさせる相手のデジモン2体を、可能な限り選ぶ。", "盡可能選擇要使其休息的對方2隻數碼寶貝。", "尽可能选择要转换为休息状态的对方2只数码宝贝。"),
UNSUSPEND_PICK: PromptRef("Choose 1 of your Digimon to unsuspend.", "アクティブにする自分のデジモン1体を選ぶ。", "選擇要置為活動狀態的我方1隻數碼寶貝。", "选择要转换为活跃状态的我方1只数码宝贝。"),
}

p_088("P-088") {
PLACE_GATE: PromptRef("Place 1 card with [Gammamon] in its name from your hand as this Digimon's bottom digivolution card to give it +2000 DP for the turn?", "自分の手札の名称に「ガンマモン」を含むカード1枚をこのデジモンの進化元の下に置き、このターンの間DP+2000する？", "將我方手牌1張名稱包含「伽馬獸」的卡片放置在此數碼寶貝的進化元下面，使其在這個回合DP值+2000？", "将我方手牌中1张名称中包含“伽马兽”的卡牌置于此数码宝贝的进化源最下方，使其在本回合DP+2000？"),
PLACE_PICK: PromptRef("Choose the card with [Gammamon] in its name in your hand to place as the bottom digivolution card.", "進化元の下に置く、名称に「ガンマモン」を含む自分の手札のカード1枚を選ぶ。", "選擇要放置在進化元下面的我方手牌1張名稱包含「伽馬獸」的卡片。", "选择要置于进化源最下方的我方手牌中1张名称中包含“伽马兽”的卡牌。"),
DELETE_PICK: PromptRef("Choose the specified number of opponent Digimon with 6000 DP or less to delete.", "消滅させるDP6000以下の相手のデジモンを指定された体数選ぶ。", "依指定數量選擇要消滅的對方DP值6000以下數碼寶貝。", "按指定数量选择要消灭的对方DP不高于6000的数码宝贝。"),
}

p_087("P-087") { SUSPEND_GATE: PromptRef("Suspend this Tamer to draw 1 if you have 3 or more security cards and gain 1 memory if you have 3 or less?", "このテイマーをレストさせ、自分のセキュリティが3枚以上なら1枚引き、3枚以下ならメモリー+1する？", "使此馴獸師休息，我方安全區有3張以上時抽1張、3張以下時記憶體+1？", "将此驯兽师转换为休息状态，我方持有3张或更多安防卡牌时抽1张卡、持有不多于3张时内存值+1？"), }

p_071("P-071") { PLAY_PICK: PromptRef("You may play 1 purple level 3 Digimon card from your trash without paying the cost.", "自分のトラッシュの紫のLv.3のデジモンカード1枚をコストを支払わずに登場できる。", "可讓我方廢卡區1張紫色Lv.3的數碼寶貝卡不需耗費消耗值登場。", "可以不支付费用登场我方废弃区中1张紫色Lv.3的数码宝贝卡牌。"), }

p_070("P-070") { PLAY_PICK: PromptRef("You may play the revealed black Digimon card with a play cost of 4 or less without paying the cost.", "オープンした黒の登場コスト4以下のデジモンカードをコストを支払わずに登場できる。", "可讓翻開的黑色登場消耗值4以下數碼寶貝卡不需耗費消耗值登場。", "可以不支付费用登场翻开的黑色登场费用不高于4的数码宝贝卡牌。"), }

p_069("P-069") { PICK: PromptRef("Choose 1 opponent Digimon to suspend.", "レストさせる相手のデジモン1体を選ぶ。", "選擇要使其休息的對方1隻數碼寶貝。", "选择要转换为休息状态的对方1只数码宝贝。"), }

p_068("P-068") { PICK: PromptRef("Choose 1 opponent Digimon to give Security Attack -1 for the turn.", "このターンの間≪セキュリティアタック-1≫を与える相手のデジモン1体を選ぶ。", "選擇對方1隻數碼寶貝，使其在這個回合獲得《安全區攻擊-1》。", "选择对方1只数码宝贝，使其本回合中获得《安防攻击-1》。"), }

p_066("P-066") { DELETE_PICK: PromptRef("Choose 1 opponent Digimon with 4000 DP or less to delete.", "消滅させるDP4000以下の相手のデジモン1体を選ぶ。", "選擇要消滅的對方1隻DP值4000以下的數碼寶貝。", "选择要消灭的对方1只DP不高于4000的数码宝贝。"), }

p_065("P-065") { DELETE_PICK: PromptRef("Choose 1 of your opponent's Digimon whose DP is at or below this effect's DP deletion maximum (base 2000 DP) to delete.", "この効果のDP上限（基本DP2000）以下の相手のデジモン1体を選び、消滅させる。", "選擇對方1隻DP值在此效果DP值上限（基本為2000）以下的數碼寶貝並消滅。", "选择对方1只DP不高于此效果DP上限（基础为2000）的数码宝贝并消灭。"), }

p_083("P-083") { PICK: PromptRef("Choose 1 of your opponent's Digimon to prevent it from unsuspending until the end of their next turn.", "相手のデジモン1体を選び、次の相手のターン終了までアクティブにならなくする。", "選擇對方1隻數碼寶貝，使其在下一個對方回合結束前無法置為活動狀態。", "选择对方1只数码宝贝，使其直到下个对方的回合结束为止无法转换为活跃状态。"), }
p_084("P-084") { PICK: PromptRef("Choose 1 opposing Digimon to gain Security Attack -1 until the end of their turn.", "次の相手のターン終了までセキュリティアタック-1を与える相手のデジモン1体を選ぶ。", "選擇直到下一個對方回合結束前獲得安全區攻擊-1的對方1隻數碼寶貝。", "选择直到下个对方的回合结束为止获得安防攻击-1的对方1只数码宝贝。"), }
p_086("P-086") { PICK: PromptRef("Choose 1 of your Digimon to prevent it from being attacked until the end of your opponent's next turn.", "自分のデジモン1体を選び、次の相手のターン終了までアタックされなくする。", "選擇我方1隻數碼寶貝，使其在下一個對方回合結束前不會遭到攻擊。", "选择我方1只数码宝贝，使其直到下个对方的回合结束为止不会被攻击。"), }
p_099("P-099") {
DE_DIGIVOLVE: PromptRef("Choose 1 opposing Digimon to De-Digivolve 1.", "≪退化1≫する相手のデジモン1体を選ぶ。", "選擇要《退化1》的對方1隻數碼寶貝。", "选择要《退化1》的对方1只数码宝贝。"),
PLAY_GATE: PromptRef("Play 1 yellow or black Digimon card with play cost 3 or less from your hand without paying the cost?", "自分の手札から黄か黒の登場コスト3以下のデジモンカード1枚をコストを支払わずに登場させる？", "從我方手牌使1張登場消耗值3以下的黃色或黑色數碼寶貝卡片不需耗費消耗值登場？", "从我方手牌中不支付费用登场1张登场费用不高于3的黄色或黑色数码宝贝卡牌？"),
}
p_100("P-100") {
LOCK: PromptRef("Choose 1 opposing Digimon or Tamer that cannot unsuspend until the end of their next turn.", "次の相手のターン終了までアクティブにならない相手のデジモンかテイマー1体を選ぶ。", "選擇直到下一個對方回合結束前無法活動的對方1隻數碼寶貝或馴獸師。", "选择直到下个对方的回合结束前无法恢复为活跃状态的对方1只数码宝贝或1张驯兽师。"),
}
p_101("P-101") {
DRAW_GATE: PromptRef("Trash 1 card in your hand to Draw 2?", "手札を1枚破棄し、≪2ドロー≫する？", "廢除手牌1張，並《2抽》？", "丢弃手牌中的1张卡牌，并《抽2张卡》？"),
TRASH_PICK: PromptRef("Choose 1 card in your hand to trash for the effect.", "効果のために破棄する手札1枚を選ぶ。", "選擇為此效果廢除的1張手牌。", "选择为此效果丢弃的1张手牌。"),
DELETE_GATE: PromptRef("Trash 1 card in your hand to delete 1 opposing level 3 Digimon?", "手札を1枚破棄し、Lv.3の相手のデジモン1体を消滅させる？", "廢除手牌1張，並消滅對方1隻Lv.3的數碼寶貝？", "丢弃手牌中的1张卡牌，并消灭对方1只Lv.3的数码宝贝？"),
DELETE_PICK: PromptRef("Choose 1 opposing level 3 Digimon to delete.", "消滅させるLv.3の相手のデジモン1体を選ぶ。", "選擇要消滅的對方1隻Lv.3的數碼寶貝。", "选择要消灭的对方1只Lv.3的数码宝贝。"),
}

p_062("P-062") { SUSPEND_GATE: PromptRef("Suspend this Tamer to give the attacking Digimon Security Attack +1 for the turn?", "このテイマーをレストさせ、アタックしたデジモンにこのターンの間≪セキュリティアタック+1≫を与える？", "使此馴獸師休息，讓攻擊的數碼寶貝在這個回合獲得《安全區攻擊+1》？", "将此驯兽师转换为休息状态，使攻击的数码宝贝本回合中获得《安防攻击+1》？"), }
p_063("P-063") { SUSPEND_GATE: PromptRef("Suspend this Tamer to give the attacking Digimon +3000 DP for the turn?", "このテイマーをレストさせ、アタックしたデジモンをこのターンの間DP+3000する？", "使此馴獸師休息，讓攻擊的數碼寶貝在這個回合DP值+3000？", "将此驯兽师转换为休息状态，使攻击的数码宝贝直到回合结束为止DP+3000？"), }
