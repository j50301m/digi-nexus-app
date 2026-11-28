p_242("P-242") {
COST: PromptRef("Carry out the cost described by this effect to resolve it?", "記載された条件を実行して効果を発揮する？", "執行此效果記載的代價並發揮效果？", "执行此效果记述的代价并发动效果？"),
HOST: PromptRef("Choose 1 of your Digimon to link the selected card to with the link cost reduced by 1.", "選んだカードを支払うコスト-1でリンクする自分のデジモン1体を選ぶ。", "選擇要讓所選卡片耗費消耗值-1連線的我方1隻數碼寶貝。", "选择要让所选卡牌以需支付的费用-1链接的我方1只数码宝贝。"),
EVOLVE: PromptRef("Choose the eligible card to digivolve into.", "進化する対象のカード1枚を選ぶ。", "選擇要進化的符合條件卡片。", "选择要进化的符合条件卡牌。"),
PICK: PromptRef("Choose 1 card with the [System], [Life] or [Transmutation] trait specified by this effect.", "この効果が指定する特徴「システム」/「ライフ」/「変化」を持つカード1枚を選ぶ。", "選擇此效果指定的1張擁有「系統」/「生活」/「變化」特徵的卡片。", "选择此效果指定的1张拥有“系统”/“生活”/“变化”特征的卡牌。"),
DELETE: PromptRef("Choose 1 eligible opposing Digimon to delete.", "消滅させる対象の相手のデジモン1体を選ぶ。", "選擇要消滅的對方1隻符合條件數碼寶貝。", "选择要消灭的对方1只符合条件数码宝贝。"),
GATE: PromptRef("Activate this optional effect?", "この任意効果を発揮する？", "發揮此可選擇效果？", "发动此可选择效果？"),
}

p_243("P-243") {
COST: PromptRef("Carry out this effect's cost? [Main]: trash 1 card in your hand to ＜Draw 2＞; ＜Delay＞: return 1 [DM] trait Digimon card from your trash to the top of the deck to optionally play 1 [DM] trait card with a play cost of 3 or less from your trash without paying the cost", "この効果の条件を実行する？【メイン】は自分の手札1枚を破棄して≪2ドロー≫、≪ディレイ≫は自分のトラッシュの特徴「DM」を持つデジモンカード1枚をデッキの上に戻し、トラッシュの特徴「DM」を持つ登場コスト3以下のカード1枚をコストを支払わず登場できる", "執行此效果的代價？【主要】廢除我方手牌1張並《2抽》；《延遲》將我方廢卡區1張擁有「DM」特徵的數碼寶貝卡放回卡組上面，再可從我方廢卡區中，將1張擁有「DM」特徵登場消耗值3以下的卡片不需耗費消耗值登場", "执行此效果的代价？【主要】丢弃我方1张手牌并《抽2张卡》；《延迟》将我方废弃区1张拥有“DM”特征的数码宝贝卡牌放回到卡组最上方，再可以从我方废弃区中，不支付费用登场1张拥有“DM”特征且登场费用不高于3的卡牌"),
HOST: PromptRef("Choose 1 of your eligible Digimon for this effect.", "この効果の対象の自分のデジモン1体を選ぶ。", "選擇此效果的我方1隻符合條件數碼寶貝。", "选择此效果的我方1只符合条件数码宝贝。"),
EVOLVE: PromptRef("Choose the eligible card to digivolve into.", "進化する対象のカード1枚を選ぶ。", "選擇要進化的符合條件卡片。", "选择要进化的符合条件卡牌。"),
PICK: PromptRef("Choose 1 card for this effect's cost: [Main] a card in your hand to trash; ＜Delay＞ a [DM] trait Digimon card from your trash to return to the top of the deck.", "この効果の条件に使うカード1枚を選ぶ。【メイン】は破棄する自分の手札、≪ディレイ≫はデッキの上に戻す自分のトラッシュの特徴「DM」を持つデジモンカード。", "選擇用作此效果代價的1張卡片：【主要】為要廢除的我方手牌；《延遲》為要放回卡組上面的我方廢卡區擁有「DM」特徵的數碼寶貝卡。", "选择用作此效果代价的1张卡牌：【主要】为要丢弃的我方手牌；《延迟》为要放回到卡组最上方的我方废弃区中拥有“DM”特征的数码宝贝卡牌。"),
DELETE: PromptRef("Choose 1 eligible opposing Digimon to delete.", "消滅させる対象の相手のデジモン1体を選ぶ。", "選擇要消滅的對方1隻符合條件數碼寶貝。", "选择要消灭的对方1只符合条件数码宝贝。"),
DELAY: PromptRef("Trash this Option in the battle area to activate its Delay effect?", "バトルエリアのこのオプションを破棄してディレイ効果を発揮する？", "廢除戰鬥區的此行動卡並發揮《延遲》效果？", "丢弃战斗区的此选项卡牌并发动《延迟》效果？"),
GATE: PromptRef("You may play 1 card with the [DM] trait and a play cost of 3 or less from your hand or trash without paying the cost.", "自分の手札かトラッシュから特徴「DM」を持つ登場コスト3以下のカード1枚をコストを支払わず登場できる。", "從我方手牌或廢卡區中，1張擁有「DM」特徵登場消耗值3以下的卡片可不需耗費消耗值登場。", "可以从我方手牌或废弃区中，不支付费用登场1张拥有“DM”特征且登场费用不高于3的卡牌。"),
}

p_240("P-240") {
COST: PromptRef("Place 2 cards with [Gammamon] in their texts or the [VB] trait from your trash as this Digimon's bottom digivolution cards to give 1 of your opponent's Digimon \"[Start of Your Main Phase] This Digimon attacks.\" until their turn ends?", "自分のトラッシュから「ガンマモン」の記述があるか特徴「VB」を持つカード2枚をこのデジモンの進化元の下に置き、相手のターン終了まで、相手のデジモン1体に「【自分のメインフェイズ開始時】このデジモンでアタックする。」の効果を与える？", "從我方廢卡區中，將2張有記載「伽馬獸」或擁有「VB」特徵的卡片放置在此數碼寶貝的進化元下面，在對方回合結束前，給予對方1隻數碼寶貝「【我方主要階段開始時】使用此數碼寶貝進行攻擊。」的效果？", "从我方废弃区中，将2张记述有“伽马兽”或拥有“VB”特征的卡牌置于此数码宝贝进化源最下方，直到对方的回合结束为止，给与对方1只数码宝贝“【我方的主要阶段开始时】用此数码宝贝攻击。”效果？"),
HOST: PromptRef("Choose 1 of your opponent's Digimon to give \"[Start of Your Main Phase] This Digimon attacks.\" until their turn ends.", "相手のターン終了まで「【自分のメインフェイズ開始時】このデジモンでアタックする。」の効果を与える相手のデジモン1体を選ぶ。", "選擇對方1隻數碼寶貝，在對方回合結束前給予其「【我方主要階段開始時】使用此數碼寶貝進行攻擊。」的效果。", "选择对方1只数码宝贝，直到对方的回合结束为止给与其“【我方的主要阶段开始时】用此数码宝贝攻击。”效果。"),
EVOLVE: PromptRef("Choose the eligible card to digivolve into.", "進化する対象のカード1枚を選ぶ。", "選擇要進化的符合條件卡片。", "选择要进化的符合条件卡牌。"),
PICK: PromptRef("Choose 2 cards with [Gammamon] in their texts or the [VB] trait from your trash to place as this Digimon's bottom digivolution cards.", "このデジモンの進化元の下に置く、自分のトラッシュの「ガンマモン」の記述があるか特徴「VB」を持つカード2枚を選ぶ。", "選擇我方廢卡區2張有記載「伽馬獸」或擁有「VB」特徵的卡片，放置在此數碼寶貝的進化元下面。", "选择我方废弃区2张记述有“伽马兽”或拥有“VB”特征的卡牌，置于此数码宝贝进化源最下方。"),
DE_DIGIVOLVE: PromptRef("Choose 1 opposing Digimon for ＜De-Digivolve 3＞.", "≪退化3≫させる相手のデジモン1体を選ぶ。", "選擇要《退化3》的對方1隻數碼寶貝。", "选择要《退化3》的对方1只数码宝贝。"),
GATE: PromptRef("Activate this optional effect?", "この任意効果を発揮する？", "發揮此可選擇效果？", "发动此可选择效果？"),
}

p_204("P-204"){
GATE: PromptRef("Trash 1 card with the [X Antibody] or [Chronicle] trait from your hand to ＜Draw 2＞, then place this card in the battle area?", "自分の手札から特徴に「X抗体」か「クロニクル」を持つカード1枚を破棄して≪2ドロー≫し、その後、このカードをバトルエリアに置く？", "從我方手牌廢除1張擁有「X抗體」或「編年史」特徵的卡片，《2抽》，之後將此卡片放置在戰鬥區？", "从我方手牌丢弃1张拥有“X抗体”或“Chronicle”特征的卡牌，并《抽2张卡》，此后将此卡牌置于战斗区？"),
COST: PromptRef("Choose 1 card with the [X Antibody] or [Chronicle] trait in your hand to trash as the cost", "コストとして破棄する、自分の手札の特徴に「X抗体」か「クロニクル」を持つカード1枚を選ぶ", "選擇要作為代價廢除的我方手牌1張擁有「X抗體」或「編年史」特徵的卡片", "选择要作为代价丢弃的我方手牌1张拥有“X抗体”或“Chronicle”特征的卡牌"),
TARGET: PromptRef("Choose 1 of your [Grademon] or 1 of your Digimon with the [Chronicle] trait to digivolve, or skip", "進化させる自分の「グレイドモン」1体か特徴に「クロニクル」を持つ自分のデジモン1体を選ぶ（スキップ可）", "選擇要進化的我方1隻「等級獸」或我方1隻擁有「編年史」特徵的數碼寶貝，或略過", "选择要进化的我方1只“等级兽”或我方1只拥有“Chronicle”特征的数码宝贝，或跳过"),
EVOLVE: PromptRef("Choose 1 [Alphamon] or 1 level 6 or lower Digimon card with the [Chronicle] trait in your hand to digivolve into without paying the cost", "自分の手札から、コストを支払わずに進化する「アルファモン」か特徴に「クロニクル」を持つLv.6以下のデジモンカード1枚を選ぶ", "從我方手牌，選擇要不需耗費消耗值進化成的1張「阿爾法獸」或擁有「編年史」特徵Lv.6以下的數碼寶貝卡片", "从我方手牌，选择要不支付费用进化成的1张“阿尔法兽”或拥有“Chronicle”特征且等级不高于Lv.6的数码宝贝卡牌"),
DELAY: PromptRef("Trash this Option to activate its Delay effect?", "このオプションを破棄し、ディレイ効果を発揮する？", "廢除此行動卡，發揮延遲效果？", "丢弃此选项卡牌，发动延迟效果？"),
}

p_205("P-205"){
GATE: PromptRef("Delete 1 of your Digimon with a play cost of 7 or less to play 1 Digimon card with [Kimeramon] or [Millenniummon] in its name from your trash with the play cost reduced by 3?", "登場コスト7以下の自分のデジモン1体を消滅させ、自分のトラッシュから名称に「キメラモン」/「ミレニアモン」を含むデジモンカード1枚を支払う登場コスト-3で登場させる？", "消滅我方1隻登場消耗值7以下的數碼寶貝，使我方廢卡區中1張名稱包含「基米拉獸」/「千年獸」的數碼寶貝卡耗費登場消耗值-3登場？", "消灭我方1只登场费用不高于7的数码宝贝，并从我方废弃区中，以需支付的登场费用-3登场1张名称中包含“奇美拉兽”/“千年兽”的数码宝贝卡牌？"),
COST: PromptRef("Choose 2 cards in your hand to trash, or as many as are available.", "破棄する自分の手札2枚を選ぶ。2枚未満なら可能な限り選ぶ。", "選擇要廢除的我方手牌2張；不足2張則盡量選擇。", "选择要丢弃的我方2张手牌；不足2张则尽可能选择。"),
TARGET: PromptRef("Choose 1 of your Digimon with a play cost of 7 or less to delete.", "消滅させる登場コスト7以下の自分のデジモン1体を選ぶ。", "選擇要消滅的我方1隻登場消耗值7以下數碼寶貝。", "选择要消灭的我方1只登场费用不高于7的数码宝贝。"),
PLAY: PromptRef("Choose 1 Digimon card with [Kimeramon] or [Millenniummon] in its name from your trash to play with the play cost reduced by 3.", "支払う登場コスト-3で登場させる、自分のトラッシュの名称に「キメラモン」/「ミレニアモン」を含むデジモンカード1枚を選ぶ。", "選擇要耗費登場消耗值-3登場的我方廢卡區中1張名稱包含「基米拉獸」/「千年獸」的數碼寶貝卡。", "选择要以需支付的登场费用-3登场的我方废弃区中1张名称中包含“奇美拉兽”/“千年兽”的数码宝贝卡牌。"),
DELAY: PromptRef("Trash this Option to activate its Delay effect?", "このオプションを破棄し、ディレイ効果を発揮する？", "廢除此行動卡，發揮延遲效果？", "丢弃此选项卡牌，发动延迟效果？"),
}

p_206("P-206"){
PLAY: PromptRef("You may play 1 Tamer card from your hand that shares a color with any of your Digimon in the battle or breeding area, with its play cost reduced by 4.", "自分の手札から、バトルエリアか育成エリアの自分のデジモンと同じ色を持つテイマーカード1枚を支払う登場コスト-4で登場できる。", "從我方手牌中，1張和我方戰鬥區或育成區的數碼寶貝有相同顏色的馴獸師卡可耗費登場消耗值-4登場。", "可以从我方手牌中，以需支付的登场费用-4登场1张与我方战斗区或养成区中的数码宝贝持有相同颜色的驯兽师卡牌。"),
DELAY: PromptRef("Trash this Option to activate its Delay effect?", "このオプションを破棄し、ディレイ効果を発揮する？", "廢除此行動卡，發揮延遲效果？", "丢弃此选项卡牌，发动延迟效果？"),
REVEAL: PromptRef("Choose 1 Digimon card and 1 Tamer card among the revealed cards to add to your hand.", "オープンしたカードの中から手札に加えるデジモンカード1枚とテイマーカード1枚を選ぶ。", "從翻開卡片中，選擇1張數碼寶貝卡和1張馴獸師卡加入手牌。", "从翻开卡牌中，选择1张数码宝贝卡牌和1张驯兽师卡牌加入手牌。"),
DIGIMON_GROUP: HeadingRef("Digimon card", "デジモンカード", "數碼寶貝卡", "数码宝贝卡牌"),
TAMER_GROUP: HeadingRef("Tamer card", "テイマーカード", "馴獸師卡", "驯兽师卡牌"),
}

p_207("P-207"){
GATE: PromptRef("Play 1 level 4 or lower Digimon card with [Avian], [Bird], [Beast], [Animal] or [Sovereign], other than [Sea Animal], in any of its traits or the [TS] trait without paying the cost, from your hand for [On Play]/[When Digivolving] or from your trash for [When Attacking]?", "Lv.4以下の、特徴に「鳥」か「獣」を含むか特徴に「TS」を持つデジモンカード1枚を、【登場時】【進化時】なら自分の手札から、【アタック時】なら自分のトラッシュから、コストを支払わずに登場させる？", "將1張Lv.4以下、含有「鳥」或「獸」特徵或擁有「TS」特徵的數碼寶貝卡片不需耗費消耗值登場（【登場時】【進化時】從我方手牌；【攻擊時】從我方廢卡區）？", "不支付费用登场1张等级不高于Lv.4，且特征中包含“鸟”或“兽”或拥有“TS”特征的数码宝贝卡牌（【登场时】【进化时】从我方手牌；【攻击时】从我方废弃区）？"),
}

p_208("P-208"){
GATE: PromptRef("Play 1 level 4 or lower Digimon card from your trash with [Avian], [Bird], [Beast], [Animal] or [Sovereign], other than [Sea Animal], in any of its traits or the [TS] trait without paying the cost?", "自分のトラッシュから、Lv.4以下の、特徴に「鳥」/「獣」を含むか特徴に「TS」を持つデジモンカード1枚をコストを支払わずに登場させる？", "從我方廢卡區中，使1張Lv.4以下、含有「鳥」/「獸」特徵或擁有「TS」特徵的數碼寶貝卡不需耗費消耗值登場？", "从我方废弃区中，不支付费用登场1张等级不高于Lv.4，且特征中包含“鸟”/“兽”或拥有“TS”特征的数码宝贝卡牌？"),
TARGET: PromptRef("Choose 1 opposing suspended Digimon to return to the bottom of the deck.", "デッキの下に戻すレスト状態の相手のデジモン1体を選ぶ。", "選擇要放回卡組下面的對方1隻休息狀態數碼寶貝。", "选择要放回卡组最下方的对方1只休息状态数码宝贝。"),
}

p_209("P-209"){
GATE: PromptRef("Activate this effect?", "この効果を発揮する？", "發揮此效果？", "发动此效果？"),
COST: PromptRef("Choose 1 card in your hand to trash.", "破棄する自分の手札1枚を選ぶ。", "選擇我方1張手牌廢除。", "选择我方1张手牌丢弃。"),
SUSPEND: PromptRef("Choose 1 opposing Digimon or Tamer to suspend.", "レストさせる相手のデジモン/テイマー1体を選ぶ。", "選擇要休息的對方1隻數碼寶貝/馴獸師。", "选择要转换为休息状态的对方1只数码宝贝/驯兽师。"),
LOCK: PromptRef("Choose 1 of your opponent's Digimon or Tamers to prevent it from unsuspending until their turn ends.", "相手のデジモン/テイマー1体を選び、相手のターン終了までアクティブにならなくする。", "選擇對方1隻數碼寶貝或馴獸師，使其在對方回合結束前無法置為活動狀態。", "选择对方1只数码宝贝或驯兽师，使其直到对方的回合结束为止无法转换为活跃状态。"),
}

p_210("P-210"){
RETURN: PromptRef("Choose 1 Digimon card with the [TS] trait from your trash to return to your hand", "自分のトラッシュから、手札に戻す、特徴に「TS」を持つデジモンカード1枚を選ぶ", "從我方廢卡區選擇要放回手牌的1張擁有「TS」特徵的數碼寶貝卡片", "从我方废弃区选择要放回到手牌中的1张拥有“TS”特征的数码宝贝卡牌"),
GATE: PromptRef("Return 1 Digimon card with the [TS] trait from your trash to your hand?", "自分のトラッシュから特徴に「TS」を持つデジモンカード1枚を手札に戻す？", "從我方廢卡區將1張擁有「TS」特徵的數碼寶貝卡片放回手牌？", "从我方废弃区将1张拥有“TS”特征的数码宝贝卡牌放回到手牌中？"),
}

p_211("P-211"){
TARGET: PromptRef("Choose 1 opposing Digimon that can't attack players until your opponent's turn ends.", "相手のターン終了までプレイヤーにアタックできなくする相手のデジモン1体を選ぶ。", "選擇要在對方回合結束前無法攻擊玩家的對方1隻數碼寶貝。", "选择要直到对方的回合结束为止无法攻击玩家的对方1只数码宝贝。"),
}

p_212("P-212"){
COST: PromptRef("Choose 1 card in your hand to trash.", "破棄する自分の手札1枚を選ぶ。", "選擇我方1張手牌廢除。", "选择我方1张手牌丢弃。"),
TARGET: PromptRef("Choose 1 of your opponent's level 3 Digimon to delete.", "消滅させるLv.3の相手のデジモン1体を選ぶ。", "選擇對方1隻Lv.3的數碼寶貝並消滅。", "选择对方1只Lv.3的数码宝贝并消灭。"),
}

p_213("P-213"){
ATTACK: PromptRef("Attack with this Digimon?", "このデジモンでアタックする？", "以此數碼寶貝攻擊？", "用此数码宝贝攻击？"),
}

p_214("P-214"){
GATE: PromptRef("Place this Digimon as the bottom digivolution card of another of your Digimon with [Seadramon] in its text to return 1 opposing Digimon with a level no higher than 1 of your Digimon with [Seadramon] in its text to the bottom of the deck?", "このデジモンを「シードラモン」の記述がある他の自分のデジモンの進化元の下に置き、「シードラモン」の記述がある自分のデジモン1体のLv.以下の相手のデジモン1体をデッキの下に戻す？", "將此數碼寶貝放置在我方其他有記載「海龍獸」的數碼寶貝進化元下面，將對方1隻Lv.低於等於我方1隻有記載「海龍獸」數碼寶貝的數碼寶貝放回卡組下面？", "将此数码宝贝置于我方其它记述有“海龙兽”的数码宝贝进化源最下方，并将对方1只Lv.数值不高于我方1只记述有“海龙兽”的数码宝贝Lv.数值的数码宝贝放回卡组最下方？"),
COST: PromptRef("Choose 2 same-level digivolution cards to trash.", "破棄する、Lv.の同じ進化元カード2枚を選ぶ。", "選擇要廢除的2張相同Lv.的進化元卡。", "选择要丢弃的2张Lv.数值相同的进化源卡牌。"),
TARGET: PromptRef("Choose 1 opposing Digimon with a level no higher than your chosen Digimon with [Seadramon] in its text to return to the bottom of the deck.", "選んだ「シードラモン」の記述がある自分のデジモンのLv.以下の、デッキの下に戻す相手のデジモン1体を選ぶ。", "選擇要放回卡組下面的對方1隻Lv.低於等於所選我方有記載「海龍獸」數碼寶貝的數碼寶貝。", "选择要放回卡组最下方的对方1只Lv.数值不高于所选我方记述有“海龙兽”的数码宝贝Lv.数值的数码宝贝。"),
HOST: PromptRef("Choose another of your Digimon with [Seadramon] in its text to receive this Digimon as its bottom digivolution card.", "このデジモンを進化元の下に置く「シードラモン」の記述がある他の自分のデジモンを選ぶ。", "選擇要將此數碼寶貝放置在進化元下面的我方其他有記載「海龍獸」的數碼寶貝。", "选择要将此数码宝贝置于进化源最下方的我方其它记述有“海龙兽”的数码宝贝。"),
LEVEL_HOST: PromptRef("Choose 1 of your Digimon with [Seadramon] in its text whose level sets the return limit.", "戻す相手のデジモンのLv.上限となる「シードラモン」の記述がある自分のデジモン1体を選ぶ。", "選擇要決定放回卡組下面的對方數碼寶貝Lv.上限的我方1隻有記載「海龍獸」的數碼寶貝。", "选择要决定放回卡组最下方的对方数码宝贝等级上限的我方1只记述有“海龙兽”的数码宝贝。"),
KEEP_GATE: PromptRef("Trash 2 same-level digivolution cards from this Digimon to prevent it from leaving?", "このデジモンの進化元からLv.の同じカード2枚を破棄し、このデジモンを離れさせない？", "廢除此數碼寶貝進化元中2張相同Lv.的卡片，使其不會離場？", "丢弃此数码宝贝进化源中2张Lv.数值相同的卡牌，使其不会离开？"),
LEVEL: PromptRef("Choose the level of the 2 digivolution cards to trash.", "破棄する進化元2枚のLv.を選ぶ。", "選擇要廢除的2張進化元卡的Lv.。", "选择要丢弃的2张进化源卡牌的等级。"),
}

p_215("P-215"){
GATE: PromptRef("Place 1 level 4 or lower card with the [Ice-Snow], [Mineral] or [Rock] trait from your hand or trash as this Digimon's bottom digivolution card to protect 1 of your Digimon with one of those traits from your opponent's return-to-hand, return-to-deck and ＜De-Digivolve＞ effects until their turn ends?", "自分の手札かトラッシュから特徴に「氷雪型」/「鉱物型」/「鉱石型」を持つLv.4以下のカード1枚をこのデジモンの進化元の下に置き、相手のターン終了まで、それらの特徴を持つ自分のデジモン1体を相手の効果による手札/デッキへの戻しと≪退化≫から守る？", "從我方手牌或廢卡區中，將1張擁有「冰雪型」/「礦物型」/「礦石型」特徵Lv.4以下的卡片放置在此數碼寶貝的進化元下面，使我方1隻擁有其中一種特徵的數碼寶貝在對方回合結束前不會因對方效果而放回手牌/卡組、不受對方《退化》效果影響？", "从我方手牌或废弃区中，将1张拥有“冰雪型”/“矿物型”/“矿石型”特征且等级不高于Lv.4的卡牌置于此数码宝贝的进化源最下方，使我方1只拥有其中一种特征的数码宝贝直到对方的回合结束为止不会因对方效果而放回到手牌/卡组，且不受到对方《退化》效果的影响？"),
COST: PromptRef("Choose 1 level 4 or lower card with the [Ice-Snow], [Mineral] or [Rock] trait from your hand or trash to place as this Digimon's bottom digivolution card.", "このデジモンの進化元の下に置く、自分の手札かトラッシュの特徴に「氷雪型」/「鉱物型」/「鉱石型」を持つLv.4以下のカード1枚を選ぶ。", "選擇我方手牌或廢卡區中1張擁有「冰雪型」/「礦物型」/「礦石型」特徵Lv.4以下的卡片，放置在此數碼寶貝的進化元下面。", "选择我方手牌或废弃区中1张拥有“冰雪型”/“矿物型”/“矿石型”特征且等级不高于Lv.4的卡牌，置于此数码宝贝的进化源最下方。"),
TARGET: PromptRef("Choose 1 of your Digimon with the [Ice-Snow], [Mineral] or [Rock] trait to protect from your opponent's return-to-hand, return-to-deck and ＜De-Digivolve＞ effects until their turn ends.", "相手のターン終了まで相手の効果で手札/デッキに戻らず≪退化≫の効果を受けなくなる、特徴に「氷雪型」/「鉱物型」/「鉱石型」を持つ自分のデジモン1体を選ぶ。", "選擇我方1隻擁有「冰雪型」/「礦物型」/「礦石型」特徵的數碼寶貝，使其在對方回合結束前不會因對方效果而放回手牌/卡組、不受對方《退化》效果影響。", "选择我方1只拥有“冰雪型”/“矿物型”/“矿石型”特征的数码宝贝，使其直到对方的回合结束为止不会因对方效果而放回到手牌/卡组，且不受到对方《退化》效果的影响。"),
}

p_216("P-216"){
GATE: PromptRef("Play 1 Digimon card with the [Dark Masters] trait without paying the cost, from your hand for [On Play] or face-up from your security stack for [On Deletion]?", "特徴に「ダークマスターズ」を持つデジモンカード1枚を、【登場時】なら自分の手札から、【消滅時】なら自分のセキュリティの表向きのカードから、コストを支払わずに登場させる？", "將1張擁有「黑暗四天王」特徵的數碼寶貝卡片不需耗費消耗值登場（【登場時】從我方手牌；【消滅時】從我方安全區正面朝上的卡片中）？", "不支付费用登场1张拥有“黑暗四天王”特征的数码宝贝卡牌（【登场时】从我方手牌；【消灭时】从我方安防区正面朝上的卡牌中）？"),
PLAY: PromptRef("Choose 1 face-up Digimon card with the [Dark Masters] trait from your security stack to play without paying the cost", "自分のセキュリティから、コストを支払わずに登場させる、特徴に「ダークマスターズ」を持つ表向きのデジモンカード1枚を選ぶ", "從我方安全區，選擇要不需耗費消耗值登場的1張擁有「黑暗四天王」特徵且正面朝上的數碼寶貝卡片", "从我方安防区，选择要不支付费用登场的1张拥有“黑暗四天王”特征且正面朝上的数码宝贝卡牌"),
}

p_217("P-217"){
GATE: PromptRef("Suspend this Tamer to gain 1 memory?", "このテイマーをレストさせ、メモリー+1する？", "使此馴獸師休息，記憶體+1？", "将此驯兽师转换为休息状态，内存值+1？"),
REVEAL: PromptRef("Choose the revealed cards to add to your hand.", "手札に加えるオープンしたカードを選ぶ。", "選擇要加入手牌的翻開卡片。", "选择要加入手牌的翻开卡牌。"),
PRIMARY_GROUP: HeadingRef("[Social] trait card", "特徴に「ソーシャル」を持つカード", "擁有「社交」特徵的卡片", "拥有“社交”特征的卡牌"),
SECOND_GROUP: HeadingRef("[Creation], [Navi] or [Tool] trait card", "特徴に「創造」/「ナビ」/「ツール」を持つカード", "擁有「創造」/「導航」/「工具」特徵的卡片", "拥有“创造”/“导航”/“工具”特征的卡牌"),
}

p_218("P-218"){
GATE: PromptRef("Suspend this Tamer to gain 1 memory?", "このテイマーをレストさせてメモリー+1にする？", "使此馴獸師休息，記憶體+1？", "将此驯兽师转换为休息状态，并使内存值+1？"),
REVEAL: PromptRef("Choose 1 [Entertainment] trait card and 1 [Awakening], [Tool] or [Navi] trait card among the revealed cards to add to your hand.", "オープンしたカードの中から特徴に「エンタメ」を持つカード1枚と特徴に「覚醒」/「ツール」/「ナビ」を持つカード1枚を選び、手札に加える。", "從翻開卡片中，選擇1張擁有「娛樂」特徵的卡片和1張擁有「覺醒」/「工具」/「導航」特徵的卡片加入手牌。", "从翻开卡牌中，选择1张拥有“娱乐”特征的卡牌和1张拥有“觉醒”/“工具”/“导航”特征的卡牌加入手牌。"),
PRIMARY_GROUP: HeadingRef("[Entertainment] trait card", "特徴に「エンタメ」を持つカード", "擁有「娛樂」特徵的卡片", "拥有“娱乐”特征的卡牌"),
SECOND_GROUP: HeadingRef("[Awakening], [Tool] or [Navi] trait card", "特徴に「覚醒」/「ツール」/「ナビ」を持つカード", "擁有「覺醒」/「工具」/「導航」特徵的卡片", "拥有“觉醒”/“工具”/“导航”特征的卡牌"),
}

p_219("P-219"){
GATE: PromptRef("Delete 1 of your Digimon with the [Evil] or [Fallen Angel] trait? Then, you may play 1 [Creepymon] from your trash without paying the cost, and it gains ＜Rush＞ and ＜Blocker＞ until your opponent's turn ends.", "特徴に「小悪魔型」か「堕天使型」を持つ自分のデジモン1体を消滅させる？その後、自分のトラッシュから「デーモン」1枚をコストを支払わずに登場でき、そのデジモンは相手のターン終了まで≪速攻≫と≪ブロッカー≫を得る。", "消滅我方1隻擁有「小惡魔型」或「墮天使型」特徵的數碼寶貝？之後，可從我方廢卡區不需耗費消耗值登場1張「究極魔獸」，並使其在對方回合結束前獲得《速攻》和《格擋》。", "消灭我方1只拥有“小恶魔型”或“堕天使型”特征的数码宝贝？此后，可以从我方废弃区不支付费用登场1张“究极魔兽”，并使其直到对方的回合结束为止获得《速攻》和《阻挡者》效果。"),
COST: PromptRef("Choose 1 of your Digimon with the [Evil] or [Fallen Angel] trait to delete as the cost", "コストとして消滅させる、特徴に「小悪魔型」か「堕天使型」を持つ自分のデジモン1体を選ぶ", "選擇要作為代價消滅的我方1隻擁有「小惡魔型」或「墮天使型」特徵的數碼寶貝", "选择要作为代价消灭的我方1只拥有“小恶魔型”或“堕天使型”特征的数码宝贝"),
TARGET: PromptRef("Choose 1 of your opponent's level 6 or lower Digimon to delete", "消滅させるLv.6以下の相手のデジモン1体を選ぶ", "選擇要消滅的對方1隻Lv.6以下的數碼寶貝", "选择要消灭的对方1只等级不高于Lv.6的数码宝贝"),
}

p_220("P-220"){
GATE: PromptRef("Return 3 cards with the [Composite], [Wicked God] or [DM] trait from your trash to the bottom of the deck to play 2 level 6 or lower Digimon cards with the [Composite], [Ver.3] or [Ver.5] trait and different levels from your trash without paying the costs?", "自分のトラッシュの特徴に「合成型」/「邪神型」/「DM」を持つカード3枚をデッキの下に戻し、自分のトラッシュから特徴に「合成型」/「Ver.3」/「Ver.5」を持つLv.6以下のLv.が異なるデジモンカード2枚をコストを支払わずに登場させる？", "將我方廢卡區中3張擁有「合成型」/「邪神型」/「DM」特徵的卡片放回卡組下面，使我方廢卡區中2張擁有「合成型」/「Ver.3」/「Ver.5」特徵Lv.6以下且Lv.不同的數碼寶貝卡不需耗費消耗值登場？", "将我方废弃区中3张拥有“合成型”/“邪神型”/“DM”特征的卡牌放回卡组最下方，并从我方废弃区中，不支付费用登场2张拥有“合成型”/“Ver.3”/“Ver.5”特征且等级不高于Lv.6、Lv.数值不同的数码宝贝卡牌？"),
COST: PromptRef("Choose 3 cards with the [Composite], [Wicked God] or [DM] trait from your trash to return to the bottom of the deck.", "デッキの下に戻す、自分のトラッシュの特徴に「合成型」/「邪神型」/「DM」を持つカード3枚を選ぶ。", "選擇要放回卡組下面的我方廢卡區中3張擁有「合成型」/「邪神型」/「DM」特徵的卡片。", "选择要放回卡组最下方的我方废弃区中3张拥有“合成型”/“邪神型”/“DM”特征的卡牌。"),
TARGET: PromptRef("Choose 1 Digimon to delete, or skip.", "消滅させるデジモン1体を選ぶか、スキップする。", "選擇要消滅的1隻數碼寶貝，或略過。", "选择要消灭的1只数码宝贝，或跳过。"),
PLAY: PromptRef("Choose 2 level 6 or lower Digimon cards with the [Composite], [Ver.3] or [Ver.5] trait and different levels from your trash to play without paying the costs, or as many as are available. You may decline.", "コストを支払わずに登場させる、自分のトラッシュの特徴に「合成型」/「Ver.3」/「Ver.5」を持つLv.6以下のLv.が異なるデジモンカード2枚を選ぶ。2枚未満なら可能な限り選ぶ。登場させないこともできる。", "選擇要不需耗費消耗值登場的我方廢卡區中2張擁有「合成型」/「Ver.3」/「Ver.5」特徵Lv.6以下且Lv.不同的數碼寶貝卡；不足2張則盡量選擇。也可以不登場。", "选择要不支付费用登场的我方废弃区中2张拥有“合成型”/“Ver.3”/“Ver.5”特征且等级不高于Lv.6、Lv.数值不同的数码宝贝卡牌；不足2张则尽可能选择。也可以不登场。"),
DE_DIGIVOLVE: PromptRef("Choose 1 opposing Digimon to De-Digivolve 2.", "退化2させる相手のデジモン1体を選ぶ。", "選擇要退化2的對方1隻數碼寶貝。", "选择要退化2的对方1只数码宝贝。"),
}

p_221("P-221"){
TARGET: PromptRef("Choose 1 of your opponent's Digimon to get -10000 DP until their turn ends.", "相手のターン終了までDP-10000する相手のデジモン1体を選ぶ。", "選擇對方1隻數碼寶貝，使其在對方回合結束前DP值-10000。", "选择对方1只数码宝贝，使其直到对方的回合结束为止DP-10000。"),
}

p_222("P-222"){
GATE: PromptRef("Suspend 1 Digimon?", "デジモン1体をレストさせる？", "使1隻數碼寶貝休息？", "将1只数码宝贝转换为休息状态？"),
SUSPEND: PromptRef("Choose 1 Digimon to suspend.", "レストさせるデジモン1体を選ぶ。", "選擇要使其休息的1隻數碼寶貝。", "选择要转换为休息状态的1只数码宝贝。"),
DELETE_GATE: PromptRef("Delete 1 opposing Digimon with the lowest DP?", "最もDPの低い相手のデジモン1体を消滅させる？", "消滅對方1隻DP值最低的數碼寶貝？", "消灭对方1只DP最低的数码宝贝？"),
DELETE: PromptRef("Choose 1 opposing Digimon with the lowest DP to delete.", "消滅させる最もDPの低い相手のデジモン1体を選ぶ。", "選擇要消滅的對方1隻DP值最低數碼寶貝。", "选择要消灭的对方1只DP最低数码宝贝。"),
}

p_223("P-223"){
GATE: PromptRef("Use 1 Option card with the [Onmyōjutsu] or [Plug-In] trait from your hand or trash without paying the cost?", "自分の手札かトラッシュから特徴に「陰陽術」/「プラグイン」を持つオプションカード1枚をコストを支払わずに使用する？", "從我方手牌或廢卡區中，不需耗費消耗值使用1張擁有「陰陽術」/「外掛程式」特徵的行動卡？", "从我方手牌或废弃区中，不支付费用使用1张拥有“阴阳术”/“插件”特征的选项卡牌？"),
USE: PromptRef("Choose 1 Option card with the [Onmyōjutsu] or [Plug-In] trait from your hand or trash to use without paying the cost.", "コストを支払わずに使用する、自分の手札かトラッシュの特徴に「陰陽術」/「プラグイン」を持つオプションカード1枚を選ぶ。", "選擇要不需耗費消耗值使用的我方手牌或廢卡區中1張擁有「陰陽術」/「外掛程式」特徵的行動卡。", "选择要不支付费用使用的我方手牌或废弃区中1张拥有“阴阳术”/“插件”特征的选项卡牌。"),
TOKEN: PromptRef("Play 1 Pipe Fox Token?", "管狐トークン1体を登場させる？", "使1隻管狐指示物登場？", "登场1只管狐替代卡？"),
}

p_224("P-224"){
GATE: PromptRef("Activate this effect?", "この効果を発揮する？", "發揮此效果？", "发动此效果？"),
COST: PromptRef("Choose 1 Digimon card with the [Xros Heart] or [Twilight] trait from your hand or trash to place under this Tamer.", "このテイマーの下に置く、自分の手札かトラッシュの特徴に「クロスハート」/「トワイライト」を持つデジモンカード1枚を選ぶ。", "選擇我方手牌或廢卡區中1張擁有「Xros Heart」/「Twilight」特徵的數碼寶貝卡，放置在此馴獸師下面。", "选择我方手牌或废弃区中1张拥有“Xros Heart”/“黑军”特征的数码宝贝卡牌，置于此驯兽师下方。"),
PLAY: PromptRef("Choose 1 level 5 or higher Digimon card with the [Xros Heart] trait under the selected Tamer to play with its play cost reduced by 1.", "選んだテイマーの下の特徴に「クロスハート」を持つLv.5以上のデジモンカード1枚を選び、支払う登場コスト-1で登場させる。", "選擇所選馴獸師下面1張擁有「Xros Heart」特徵Lv.5以上的數碼寶貝卡，耗費登場消耗值-1登場。", "选择所选驯兽师下方1张拥有“Xros Heart”特征且Lv.5或更高等级的数码宝贝卡牌，以需支付的登场费用-1登场。"),
HOST: PromptRef("Choose 1 of your Tamers holding a level 5 or higher Digimon card with the [Xros Heart] trait to play, or skip.", "登場させる特徴に「クロスハート」を持つLv.5以上のデジモンカードが下にある自分のテイマー1体を選ぶか、スキップする。", "選擇我方1隻下面有擁有「Xros Heart」特徵Lv.5以上數碼寶貝卡的馴獸師，以登場該卡片，或略過。", "选择我方1张下方有拥有“Xros Heart”特征且Lv.5或更高等级数码宝贝卡牌的驯兽师，以登场该卡牌，或跳过。"),
}

p_225("P-225"){
GATE: PromptRef("Place the top stacked card of 1 of your level 4 or higher Digimon with the [CS] trait as that Digimon's bottom digivolution card to gain 2 memory?", "特徴に「CS」を持つLv.4以上の自分のデジモン1体に重ねられているカードを上から1枚そのデジモンの進化元の下に置き、メモリー+2する？", "將我方1隻擁有「CS」特徵Lv.4以上的數碼寶貝最上面的1張卡片放置在該數碼寶貝進化元最下面，記憶體+2？", "将我方1只拥有“CS”特征且Lv.4或更高等级的数码宝贝最上方的1张卡牌置于该数码宝贝进化源最下方，并使内存值+2？"),
TARGET: PromptRef("Choose 1 of your level 4 or higher Digimon with the [CS] trait to place its top stacked card as its bottom digivolution card", "重ねられているカードを上から1枚進化元の下に置く、特徴に「CS」を持つLv.4以上の自分のデジモン1体を選ぶ", "選擇我方1隻擁有「CS」特徵Lv.4以上的數碼寶貝，將其最上面的1張卡片放置在其進化元最下面", "选择我方1只拥有“CS”特征且Lv.4或更高等级的数码宝贝，将其最上方的1张卡牌置于其进化源最下方"),
DELAY: PromptRef("Trash this Option to activate its Delay effect?", "このオプションを破棄し、ディレイ効果を発揮する？", "廢除此行動卡，發揮延遲效果？", "丢弃此选项卡牌，发动延迟效果？"),
}

p_227("P-227"){
TARGET: PromptRef("Choose 1 of your Digimon to digivolve, or skip.", "進化させる自分のデジモン1体を選ぶか、スキップする。", "選擇要進化的我方1隻數碼寶貝，或略過。", "选择要进化的我方1只数码宝贝，或跳过。"),
EVOLVE: PromptRef("Choose 1 level 6 or lower card with the [LIBERATOR] trait in your hand to digivolve into with the digivolution cost reduced by 3.", "進化コスト-3で進化する、自分の手札の特徴に「リベレイター」を持つLv.6以下のカード1枚を選ぶ。", "選擇要耗費進化消耗值-3進化成的我方手牌中1張擁有「界放者」特徵Lv.6以下的卡片。", "选择要以需支付的进化费用-3进化成的我方手牌中1张拥有“界放者”特征且等级不高于Lv.6的卡牌。"),
DELAY: PromptRef("Trash this Option to activate its Delay effect?", "このオプションを破棄し、ディレイ効果を発揮する？", "廢除此行動卡，發揮延遲效果？", "丢弃此选项卡牌，发动延迟效果？"),
REVEAL: PromptRef("Choose 1 revealed Digimon card with [Tyrannomon] in its name or the [Reptile] or [Dinosaur] trait and 1 revealed card with the [LIBERATOR] trait to add to your hand.", "手札に加える、オープンした名称に「ティラノモン」を含むか特徴に「爬虫類型」/「恐竜型」を持つデジモンカード1枚と特徴に「リベレイター」を持つカード1枚を選ぶ。", "選擇要加入手牌的翻開卡片中1張名稱包含「巨龍獸」或擁有「爬蟲類型」/「恐龍型」特徵的數碼寶貝卡和1張擁有「界放者」特徵的卡片。", "选择要加入手牌的翻开卡牌中1张名称中包含“巨龙兽”或拥有“爬虫类型”/“恐龙型”特征的数码宝贝卡牌和1张拥有“界放者”特征的卡牌。"),
DIGIMON_GROUP: HeadingRef("Digimon card", "デジモンカード", "數碼寶貝卡", "数码宝贝卡牌"),
LIBERATOR_GROUP: HeadingRef("[LIBERATOR] trait card", "特徴に「リベレイター」を持つカード", "擁有「界放者」特徵的卡片", "拥有“界放者”特征的卡牌"),
}
