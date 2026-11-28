    bt17_080("BT17-080") {
        MAIN_GATE: PromptRef (
            "Place this Tamer and 1 [Growlmon] and 1 [WarGrowlmon] from your trash as 1 of your [Guilmon]'s bottom digivolution cards (that Digimon may then digivolve into [Gallantmon] in your hand, ignoring digivolution requirements and without paying the cost)?",
                "このテイマーと自分のトラッシュの「グラウモン」と「メガログラウモン」1枚ずつを自分の「ギルモン」1体の進化元の下に置く（そのデジモンを手札の「デュークモン」に進化条件を無視してコストを支払わずに進化できる）？",
                "將此馴獸師和我方廢卡區的「古拉獸」和「大古拉獸」各 1 張放置在我方 1 隻「基爾獸」的進化元下面（該數碼寶貝可無視進化條件，不需耗費消耗值進化成手牌中的「紅蓮騎士獸」）？",
                "将此驯兽师和我方废弃区中的 1 张“古拉兽”和 1 张“大古拉兽”置于我方 1 只“基尔兽”的进化源最下方（该数码宝贝可无视进化条件不支付费用进化成手牌中的“公爵兽”）？",
        ),
        GUILMON_PICK: PromptRef (
            "Choose 1 of your [Guilmon] to receive the placed cards as its bottom digivolution cards",
                "カードを進化元の下に置く自分の「ギルモン」1体を選ぶ",
                "選擇要將卡片放置在其進化元下面的我方 1 隻「基爾獸」",
                "选择要将卡牌置于其进化源最下方的我方 1 只“基尔兽”",
        ),
        GALLANTMON_PICK: PromptRef (
            "Choose the [Gallantmon] in your hand to digivolve into",
                "進化先となる手札の[デュークモン]を選ぶ",
                "選擇要進化成的手牌中的「紅蓮騎士獸」",
                "选择要进化成的手牌中的「公爵兽」",
        ),
    }
    bt17_081("BT17-081") {
        SUSPEND_GATE: PromptRef (
            "Suspend this Tamer to gain 1 memory if you have a Digimon with [Greymon] in its name, and gain 1 memory if you have a Digimon with [Garurumon] in its name?",
                "このテイマーをレストさせ、名称に[グレイモン]を含む自分のデジモンがいるならメモリー+1、名称に[ガルルモン]を含む自分のデジモンがいるならメモリー+1する？",
                "使此馴獸師休息，若場上存在我方名稱包含「暴龍獸」的數碼寶貝，記憶體+1；若場上存在我方名稱包含「加魯魯獸」的數碼寶貝，記憶體+1？",
                "将此驯兽师转换为休息状态，若我方场上存在名称中包含“暴龙兽”的数码宝贝，则内存值+1；若我方场上存在名称中包含“加鲁鲁兽”的数码宝贝，则内存值+1？",
        ),
        ATTACK_PICK: PromptRef (
            "Choose 1 of your Digimon with [Omnimon] in its name to attack a player",
                "プレイヤーにアタックする、名称に[オメガモン]を含む自分のデジモンを1体選ぶ",
                "選擇我方 1 隻名稱包含「奧米加獸」的數碼寶貝攻擊玩家",
                "选择我方 1 只名称中包含“奥米加兽”的数码宝贝攻击玩家",
        ),
    }
    bt17_082("BT17-082") {
        PLAY_GATE: PromptRef (
            "Play 1 [Labramon] or [Seasarmon] from your hand or 1 of your Digimon's digivolution cards without paying the cost?",
                "手札か自分のデジモンの進化元から[ラブラモン]か[シーサモン]を1枚コストを支払わず登場させる？",
                "從我方手牌或我方數碼寶貝的進化元不需耗費消耗值登場1張「拉布拉獸」或「石獅獸」？",
                "从我方手牌或我方数码宝贝的进化源不支付费用登场1张“拉布拉兽”或“风狮兽”？",
        ),
        PLAY_PICK: PromptRef (
            "Choose a [Labramon] or [Seasarmon] to play without paying the cost",
                "登場させる[ラブラモン]か[シーサモン]を1枚選ぶ",
                "選擇要不需耗費消耗值登場的「拉布拉獸」或「石獅獸」",
                "选择要不支付费用登场的“拉布拉兽”或“风狮兽”",
        ),
        SUSPEND_GATE: PromptRef (
            "Suspend this Tamer to give 1 of your blue Digimon ＜Rush＞ for the turn?",
                "このテイマーをレストさせ、ターン終了まで自分の青のデジモン1体に≪速攻≫を与える？",
                "使此馴獸師休息，使我方1隻藍色數碼寶貝這個回合獲得《速攻》？",
                "将此驯兽师转换为休息状态，使我方1只蓝色数码宝贝本回合获得《速攻》？",
        ),
        RUSH_PICK: PromptRef (
            "Choose 1 of your blue Digimon to gain ＜Rush＞ for the turn",
                "ターン終了まで≪速攻≫を与える自分の青のデジモンを1体選ぶ",
                "選擇1隻我方藍色數碼寶貝，這個回合獲得《速攻》",
                "选择1只我方蓝色数码宝贝，本回合获得《速攻》",
        ),
    }
    bt17_084("BT17-084") {
        SUSPEND_GATE: PromptRef (
            "Suspend this Tamer to play 1 level 4 or lower Digimon card from that Digimon's digivolution cards without paying the cost?",
                "このテイマーをレストさせ、そのデジモンの進化元からLv.4以下のデジモンカードを1枚コストを支払わずに登場させる？",
                "使此馴獸師休息，從該數碼寶貝的進化元，不需耗費消耗值登場 1 張 Lv.4以下數碼寶貝卡？",
                "将此驯兽师转换为休息状态，从该数码宝贝的进化源，不支付费用登场 1 张等级不高于Lv.4的数码宝贝卡牌？",
        ),
        PLAY_PICK: PromptRef (
            "Choose a level 4 or lower Digimon card from that Digimon's digivolution cards to play without paying the cost",
                "そのデジモンの進化元から登場させるLv.4以下のデジモンカードを1枚選ぶ",
                "選擇要從該數碼寶貝進化元，不需耗費消耗值登場的 Lv.4以下數碼寶貝卡",
                "选择要从该数码宝贝进化源，不支付费用登场的等级不高于Lv.4的数码宝贝卡牌",
        ),
        ATTACK_PICK: PromptRef (
            "Choose 1 of your [Free] trait Digimon to attack an opponent's Digimon",
                "相手のデジモンにアタックする、特徴に[フリー]を持つ自分のデジモンを1体選ぶ",
                "選擇我方 1 隻擁有「自由種」特徵的數碼寶貝攻擊對方數碼寶貝",
                "选择我方 1 只拥有“自由”特征的数码宝贝攻击对方数码宝贝",
        ),
        HOST_PICK: PromptRef (
            "Choose 1 of your level 5 or higher Digimon with the [Free] trait being deleted in this battle to play a digivolution card from",
                            "進化元から登場させる、このバトルで消滅する特徴に「フリー」を持つLv.5以上の自分のデジモンを選ぶ",
                            "選擇此次對戰即將消滅的我方擁有「自由種」特徵 Lv.5以上的數碼寶貝，從其進化元登場卡片",
                            "选择此次战斗将要被消灭的我方拥有“自由”特征且 Lv.5或更高等级的数码宝贝，从其进化源登场卡牌",
        ),
    }
    bt17_085("BT17-085") {
        MAIN_GATE: PromptRef (
            "Place this Tamer and 1 [Kyubimon] and 1 [Taomon] from your trash as 1 of your [Renamon]'s bottom digivolution cards (then it may digivolve into [Sakuyamon] in your hand for a digivolution cost of 4, ignoring its digivolution requirements)?",
                "このテイマーと自分のトラッシュの[キュウビモン]と[タオモン]を1枚ずつ自分の[レナモン]1体の進化元の下に置く（その後、手札の[サクヤモン]に進化条件を無視して進化コスト4で進化できる）？",
                "將此馴獸師和我方廢卡區的「九尾狐獸」和「祭師獸」各1張放置在我方1隻「妖狐獸」的進化元最下面（之後可無視進化條件，耗費進化消耗值4進化成手牌中的「沙古牙獸」）？",
                "将此驯兽师和我方废弃区中的1张“九尾兽”和1张“道士兽”置于我方1只“狐狸兽”的进化源最下方（之后可以无视进化条件，支付4费用进化成手牌中的“咲耶兽”）？",
        ),
        RENAMON_PICK: PromptRef (
            "Choose 1 of your [Renamon] to receive the placed cards",
                "カードを置く対象の自分の[レナモン]を1体選ぶ",
                "選擇要放置卡片的我方「妖狐獸」1 隻",
                "选择要放置卡牌的我方“狐狸兽”1 只",
        ),
        SAKUYAMON_PICK: PromptRef (
            "Choose the [Sakuyamon] in your hand to digivolve into",
                "進化先となる手札の[サクヤモン]を選ぶ",
                "選擇要進化成的手牌中的「沙古牙獸」",
                "选择要进化成的手牌中的“咲耶兽”",
        ),
        RETURN_PICK: PromptRef (
            "Choose 1 Option card in your trash to return to the hand",
                "手札に戻すトラッシュのオプションカードを1枚選ぶ",
                "選擇要放回手牌的廢卡區行動卡 1 張",
                "选择要放回手牌的废弃区选项卡牌 1 张",
        ),
    }
    bt17_086("BT17-086") {
        LINK_PICK: PromptRef (
            "Choose 1 of your Digimon with [Pulsemon] in its text and no Tamer cards in its digivolution cards to ＜Mind Link＞ this Tamer as its bottom digivolution card",
                "このテイマーを≪マインドリンク≫で進化元の下に置く、「パルスモン」の記述があり進化元にテイマーカードが無い自分のデジモン1体を選ぶ",
                "選擇我方 1 隻有記載「脈衝獸」且進化元中沒有馴獸師卡的數碼寶貝，以《意識連結》將此馴獸師放置在其進化元下面",
                "选择我方 1 只记述有“脉冲兽”且进化源中没有驯兽师卡牌的数码宝贝，以《意识链接》将此驯兽师置于其进化源最下方",
        ),
        UNLINK_GATE: PromptRef (
            "Play 1 [Leon Alexander] from this Digimon's digivolution cards without paying the cost?",
                "このデジモンの進化元から「レオン アレクサンダー」1枚をコストを支払わずに登場させる？",
                "從此數碼寶貝的進化元中不需耗費消耗值登場 1 張「列昂・亞歷山大」？",
                "从此数码宝贝的进化源中不支付费用登场 1 张“列昂·亚历山大”？",
        ),
        UNLINK_PICK: PromptRef (
            "Choose 1 [Leon Alexander] from this Digimon's digivolution cards to play without paying the cost",
                "このデジモンの進化元から、コストを支払わずに登場させる「レオン アレクサンダー」1枚を選ぶ",
                "選擇此數碼寶貝的進化元中要不需耗費消耗值登場的 1 張「列昂・亞歷山大」",
                "选择此数码宝贝的进化源中要不支付费用登场的 1 张“列昂·亚历山大”",
        ),
    }
    bt17_087("BT17-087") {
        TREAT_PICK: PromptRef (
            "Choose 1 of your [Marcus Damon]s to also treat as a 3000 DP Digimon until the end of your opponent's turn (can't digivolve, gains ＜Blocker＞)",
                "相手のターン終了までデジモン・DP3000としても扱う（進化不可・≪ブロッカー≫）自分の[大門大]を1体選ぶ",
                "選擇我方 1 隻「大門大」，在對方回合結束前也可視為數碼寶貝・DP3000（無法進化、獲得《格擋》）",
                "选择我方 1 张“大门大”，直到对方的回合结束为止也视为数码宝贝·DP3000（无法进化、获得《阻挡者》）",
        ),
        DP_PICK: PromptRef (
            "Choose 1 of your Digimon to get +3000 DP for the turn",
                "このターンDP+3000する自分のデジモンを1体選ぶ",
                "選擇這個回合使其 DP值+3000 的我方數碼寶貝 1 隻",
                "选择本回合使其 DP+3000 的我方数码宝贝 1 只",
        ),
    }
    bt17_088("BT17-088") {
        DP_PICK: PromptRef (
            "Choose 1 of your green Digimon to get +2000 DP until the end of your opponent's turn",
                "相手のターン終了時までDP+2000する自分の緑のデジモンを1体選ぶ",
                "選擇 1 隻我方綠色數碼寶貝，使其DP值+2000直到對方回合結束",
                "选择 1 只我方绿色数码宝贝，使其DP+2000直到对方的回合结束",
        ),
        SUSPEND_GATE: PromptRef (
            "Suspend this Tamer to have 1 of your Digimon with [Terriermon] or [Lopmon] in its name digivolve into a Digimon card in your hand with the digivolution cost reduced by 2?",
                "このテイマーをレストさせ、名称に[テリアモン]/[ロップモン]を含む自分のデジモン1体を手札のデジモンカードに支払う進化コスト-2で進化させることができる？",
                "使此馴獸師休息，我方1隻名稱包含「大耳獸」/「黑大耳獸」的數碼寶貝可耗費進化消耗值-2進化成手牌中的數碼寶貝卡？",
                "将此驯兽师转换为休息状态，可以将我方1只名称中包含“梗犬兽”/“垂耳兔兽”的数码宝贝以需支付的进化费用-2进化成手牌中的数码宝贝卡牌？",
        ),
        DV_SOURCE_PICK: PromptRef (
            "Choose 1 of your Digimon with [Terriermon] or [Lopmon] in its name to digivolve",
                "進化させる名称に[テリアモン]/[ロップモン]を含む自分のデジモンを1体選ぶ",
                "選擇要進化的我方1隻名稱包含「大耳獸」/「黑大耳獸」的數碼寶貝",
                "选择要进化的我方1只名称中包含“梗犬兽”/“垂耳兔兽”的数码宝贝",
        ),
        DV_TARGET_PICK: PromptRef (
            "Choose the Digimon card in your hand to digivolve into",
                "進化先となる手札のデジモンを1枚選ぶ",
                "選擇進化成的手牌中數碼寶貝",
                "选择进化成的手牌中数码宝贝",
        ),
    }
    bt17_089("BT17-089") {
        SELF_SUSPEND_GATE: PromptRef (
            "An effect suspended one of your Digimon — suspend this Tamer?",
                "効果で自分のデジモンがレストした——このテイマーをレストする？",
                "我方數碼寶貝因效果而休息時，使此馴獸師休息？",
                "我方数码宝贝因效果而转换为休息状态时，将此驯兽师转换为休息状态？",
        ),
    }
    bt17_090("BT17-090") {
        SUSPEND_COST: PromptRef (
            "Suspend this Tamer to gain 1 memory?",
                "このテイマーをレストさせて、メモリー+1する？",
                "使此馴獸師休息，記憶體+1？",
                "将此驯兽师转换为休息状态，内存值+1？",
        ),
        EOOT_GATE: PromptRef (
            "Digivolve 1 of your Digimon with a Tamer card in its digivolution cards into a Digimon card with [Dex] or [DeathX] in its name in your trash without paying the cost?",
                "進化元にテイマーカードがある自分のデジモン1体を、自分のトラッシュの名称に「デクス」を含むデジモンカードにコストを支払わずに進化させる？",
                "讓進化元中有馴獸師卡的我方數碼寶貝 1 隻，不需耗費消耗值進化成我方廢卡區中名稱包含「死X(死亡)」的數碼寶貝卡？",
                "让进化源中存在驯兽师卡牌的我方数码宝贝 1 只，不支付费用进化成我方废弃区中名称中包含“死X”的数码宝贝卡牌？",
        ),
        EOOT_SOURCE: PromptRef (
            "Choose 1 of your Digimon with a Tamer card in its digivolution cards to digivolve",
                "進化させる、進化元にテイマーカードを持つ自分のデジモンを選ぶ",
                "選擇要進化的、進化元中有馴獸師卡的我方數碼寶貝",
                "选择要进化的、进化源中有驯兽师卡牌的我方数码宝贝",
        ),
        EOOT_PICK: PromptRef (
            "Choose the Digimon card with [Dex] or [DeathX] in its name in your trash to digivolve into",
                "進化先となる、自分のトラッシュの名称に「デクス」を含むデジモンカードを選ぶ",
                "選擇要進化成的、我方廢卡區中名稱包含「死X(死亡)」的數碼寶貝卡",
                "选择要进化成的、我方废弃区中名称中包含“死X”的数码宝贝卡牌",
        ),
    }
    bt17_091("BT17-091") {
        LINK_PICK: PromptRef (
            "Choose 1 of your Digimon with the [Dark Animal] or [SoC] trait to ＜Mind Link＞ this Tamer under",
                "≪マインドリンク≫でこのテイマーを置く、特徴に[魔獣型]/[SoC]を持つ自分のデジモンを選ぶ",
                "選擇 1 隻擁有「魔獸型」或「SoC」特徵的我方數碼寶貝以 《意識連結》 將此馴獸師置於其下",
                "选择 1 只拥有“魔兽型”或“SoC”特征的我方数码宝贝以 《意识链接》 将此驯兽师置于其下",
        ),
        UNLINK_GATE: PromptRef (
            "Play [Eiji Nagasumi] from this Digimon's digivolution cards without paying the cost?",
                "このデジモンの進化元から「永住瑛士」をコストを支払わず登場させる？",
                "從此數碼寶貝的進化元不需耗費消耗值登場「永住瑛士」？",
                "从此数码宝贝的进化源不支付费用登场“永住瑛士”？",
        ),
        UNLINK_PICK: PromptRef (
            "Choose the [Eiji Nagasumi] digivolution card to play",
                "登場させる進化元の「永住瑛士」を1枚選ぶ",
                "選擇要登場的進化元「永住瑛士」",
                "选择要登场的进化源“永住瑛士”",
        ),
    }
    bt17_092("BT17-092") {
        ONPLAY_GATE: PromptRef (
            "Trash 1 [Morphomon] or [Eosmon] in your hand to ＜Draw 2＞?",
                "手札の[モルフォモン]/[エオスモン]を1枚破棄して≪2ドロー≫する？",
                "廢除我方手牌中的 1 張「閃蝶獸」或「厄俄斯獸」以 《2抽》？",
                "丢弃我方手牌中的 1 张「闪蝶兽」或「厄俄斯兽」以 《抽2张卡》？",
        ),
        ONPLAY_PICK: PromptRef (
            "Choose the [Morphomon] or [Eosmon] in your hand to trash",
                "破棄する手札の[モルフォモン]/[エオスモン]を1枚選ぶ",
                "選擇我方手牌中要廢除的 1 張「閃蝶獸」或「厄俄斯獸」",
                "选择我方手牌中要丢弃的 1 张“闪蝶兽”或“厄俄斯兽”",
        ),
        LEAVE_GATE: PromptRef (
            "Delete 1 of your other [Eosmon] to prevent this [Eosmon] from leaving?",
                "自分の他の[エオスモン]を1体消滅させて、この[エオスモン]が離れるのを防ぐ？",
                "消滅我方 1 隻其他的「厄俄斯獸」，使此「厄俄斯獸」不會離開戰鬥區？",
                "消灭我方另 1 只“厄俄斯兽”，使此“厄俄斯兽”不会离开战斗区？",
        ),
        LEAVE_PICK: PromptRef (
            "Choose 1 of your other [Eosmon] to delete (cost)",
                "コストとして消滅させる自分の他の[エオスモン]を1体選ぶ",
                "選擇要消滅作為代價的我方 1 隻其他的「厄俄斯獸」",
                "选择要消灭作为代价的我方另 1 只“厄俄斯兽”",
        ),
    }
    bt17_093("BT17-093") {
        HATCH_GATE: PromptRef (
            "Suspend this Tamer to gain 1 memory?",
                "このテイマーをレストさせることで、メモリー+1？",
                "讓此馴獸師休息，記憶體+1？",
                "让此驯兽师转换为休息状态，内存值+1？",
        ),
        RETURN_GATE: PromptRef (
            "Return this Tamer to the bottom of the deck to ＜Draw 1＞?",
                "このテイマーをデッキの下に戻して≪1ドロー≫する？",
                "將此馴獸師放回卡組下面，並《1抽》？",
                "将此驯兽师放回到卡组最下方，并《抽1张卡》？",
        ),
    }
    bt17_094("BT17-094") {
        RETURN_PICK: PromptRef (
            "Choose the Digimon card with the [Hybrid] or [Ten Warriors] trait in your trash to return to the hand",
                "手札に戻すトラッシュの特徴に[ハイブリッド体]/[十闘士]を持つデジモンカードを1枚選ぶ",
                "選擇要放回手牌的我方廢卡區中擁有「混合體」或「十鬥士」特徵的數碼寶貝卡",
                "选择要放回手牌的我方废弃区中拥有“混合体”或“十斗士”特征的数码宝贝卡牌",
        ),
        PLAY_GATE: PromptRef (
            "Play 1 Digimon card with the [Ten Warriors] trait or 1 Tamer card with inherited effects from your hand with the cost reduced by 4?",
                "手札から特徴に[十闘士]を持つデジモン1枚、または進化元効果を持つテイマー1枚を、支払う登場コスト-4で登場させる？",
                "從我方手牌中，耗費登場消耗值-4登場1張擁有「十鬥士」特徵的數碼寶貝卡或1張持有進化元效果的馴獸師卡？",
                "从我方手牌中，以需支付的登场费用-4登场1张拥有“十斗士”特征的数码宝贝卡牌或1张拥有进化源效果的驯兽师卡牌？",
        ),
    }
    bt17_095("BT17-095") {
        GROUP_THAT_DIGIMON: HeadingRef (
            "That Digimon", "そのデジモン", "該數碼寶貝", "该数码宝贝",
        ),
        GROUP_HAND_CARD: HeadingRef (
            "a card in the hand",
                "手札のカード",
                "手牌中的卡片",
                "手牌中的卡牌",
        ),
        MAIN_GATE: PromptRef (
            "Play 1 [Agumon] or [Gabumon] from your hand or trash without paying the cost?",
                "自分の手札またはトラッシュから「アグモン」か「ガブモン」1枚をコストを支払わずに登場させる？",
                "從我方手牌或廢卡區不需耗費消耗值登場 1 張「亞古獸」或「加布獸」？",
                "从我方手牌或废弃区不支付费用登场 1 张“亚古兽”或“加布兽”？",
        ),
        DELAY_GATE: PromptRef (
            "Trash [Miraculous Mega Knight] to optionally DNA digivolve the leaving Digimon and a card in your hand into a Digimon card with [Omnimon] in its name in your hand?",
                "「奇跡の究極騎士」を破棄する（そのデジモンと手札のカードで、手札の名称に「オメガモン」を含むデジモンカードにジョグレス進化できる）？",
                "廢除「奇蹟的究極騎士」（可將該數碼寶貝和手牌中的卡片合體進化成手牌中名稱包含「奧米加獸」的數碼寶貝卡）？",
                "丢弃“奇迹的究极骑士”（可将该数码宝贝和手牌中的卡牌合步进化成手牌中名称中包含“奥米加兽”的数码宝贝卡牌）？",
        ),
        DELAY_SET_PROMPT: PromptRef (
            "Choose the Digimon card with [Omnimon] in its name in your hand to DNA digivolve into and the hand card that joins the leaving Digimon as the 2nd source",
                "ジョグレス進化先となる手札の名称に「オメガモン」を含むデジモンカードと、そのデジモンと共に素材となる手札のカードを選ぶ",
                "選擇要合體進化成的手牌中名稱包含「奧米加獸」的數碼寶貝卡，以及與離場數碼寶貝一起作為素材的手牌卡片",
                "选择要合步进化成的手牌中名称中包含“奥米加兽”的数码宝贝卡牌，以及与离场数码宝贝一起作为素材的手牌卡牌",
        ),
        SEC_GATE: PromptRef (
            "Play 1 card with [Tai Kamiya] or [Matt Ishida] in its name from your hand or trash without paying the cost?",
                "自分の手札またはトラッシュから名称に「八神太一」か「石田ヤマト」を含むカード1枚をコストを支払わずに登場させる？",
                "從我方手牌或廢卡區不需耗費消耗值登場 1 張名稱包含「八神太一」或「石田大和」的卡片？",
                "从我方手牌或废弃区不支付费用登场 1 张名称中包含“八神太一”或“石田大和”的卡牌？",
        ),
    }
    bt17_096("BT17-096") {
        MAIN_GATE: PromptRef (
            "Play 1 [Guilmon] or [Takato Matsuki] from your hand or trash without paying the cost?",
                "手札またはトラッシュから[ギルモン]/[松田啓人]を1枚コストを支払わずに登場させる？",
                "從我方手牌或廢卡區，不需耗費消耗值登場 1 張「基爾獸」或「松田啟人」？",
                "从手牌或废弃区不支付费用登场 1 张「基尔兽」或「松田启人」？",
        ),
        DELAY_GATE: PromptRef (
            "Trash [Crimson Savior] to digivolve 1 of your Digimon into a Digimon card with [Gallantmon] in its name in your hand without paying the cost?",
                "「紅蓮の救世主」を破棄して、自分のデジモン1体を手札の名称に[デュークモン]を含むデジモンカードへコストを支払わずに進化させる？",
                "廢除「紅蓮的救世主」，讓我方 1 隻數碼寶貝不需耗費消耗值進化成手牌中名稱包含「紅蓮騎士獸」的數碼寶貝卡？",
                "丢弃“红莲救世主”，让我方 1 只数码宝贝不支付费用进化成手牌中名称中包含“公爵兽”的数码宝贝卡牌？",
        ),
        DELAY_SOURCE_PICK: PromptRef (
            "Choose 1 of your Digimon to digivolve into a Digimon card with [Gallantmon] in its name",
                "名称に[デュークモン]を含むデジモンカードへ進化させる自分のデジモンを1体選ぶ",
                "選擇要進化成名稱包含「紅蓮騎士獸」的數碼寶貝卡的我方 1 隻數碼寶貝",
                "选择要进化成名称中包含“公爵兽”的数码宝贝卡牌的我方 1 只数码宝贝",
        ),
        DELAY_TARGET_PICK: PromptRef (
            "Choose the Digimon card with [Gallantmon] in its name in your hand to digivolve into",
                "進化先となる手札の名称に[デュークモン]を含むデジモンカードを選ぶ",
                "選擇要進化成的手牌中名稱包含「紅蓮騎士獸」的數碼寶貝卡",
                "选择要进化成的手牌中名称中包含“公爵兽”的数码宝贝卡牌",
        ),
    }
    bt17_097("BT17-097") {
        LEAVING_PICK: PromptRef (
            "Choose the Digimon that would be deleted to digivolve",
                "進化させる、消滅するデジモンを選ぶ",
                "選擇要進化的即將消滅的數碼寶貝",
                "选择要进化的将要被消灭的数码宝贝",
        ),
        MAIN_GATE: PromptRef (
            "Have 1 of your Digimon digivolve into a level 5 or higher Digimon card with the [Free] trait in your hand with the digivolution cost reduced by 4?",
                "自分のデジモン1体を、手札の特徴に[フリー]を持つLv.5以上のデジモンに支払う進化コスト-4で進化させる？",
                "讓我方1隻數碼寶貝耗費進化消耗值-4 進化成手牌中擁有「自由種」特徵的 Lv.5 以上數碼寶貝？",
                "让我方1只数码宝贝以需支付的进化费用-4 进化成手牌中拥有“自由”特征且Lv.5或更高等级的数码宝贝？",
        ),
        MAIN_SOURCE: PromptRef (
            "Choose 1 of your Digimon to digivolve",
                "進化させる自分のデジモンを1体選ぶ",
                "選擇要進化的我方數碼寶貝",
                "选择要进化的我方数码宝贝",
        ),
        MAIN_TARGET: PromptRef (
            "Choose the level 5 or higher Digimon card with the [Free] trait in your hand to digivolve into",
                "進化先となる、手札の特徴に[フリー]を持つLv.5以上のデジモンを選ぶ",
                "選擇要進化成的、手牌中擁有「自由種」特徵的 Lv.5 以上數碼寶貝",
                "选择要进化成的、手牌中拥有“自由”特征且Lv.5或更高等级的数码宝贝",
        ),
        DELAY_GATE: PromptRef (
            "Trash [Return to the Primogenitor] to digivolve that Digimon with the [Free] trait into a Digimon card with [Imperialdramon] in its name in your hand without paying the cost and prevent its deletion?",
                "「始祖への回帰」を破棄し、特徴に[フリー]を持つそのデジモンを手札の名称に[インペリアルドラモン]を含むデジモンカードにコストを支払わず進化させ、消滅させない？",
                "廢除「朝向始祖的回歸」，讓該擁有「自由種」特徵的數碼寶貝不需耗費消耗值進化成手牌中名稱包含「帝皇龍甲獸」的數碼寶貝，防止其消滅？",
                "丢弃“回归始祖”，让该拥有“自由”特征的数码宝贝不支付费用进化成手牌中名称中包含“帝皇龙甲兽”的数码宝贝，防止其消灭？",
        ),
        DIGIVOLVE_COST_GATE: PromptRef (
            "Digivolve that Digimon into a Digimon card with [Imperialdramon] in its name in your hand without paying the cost to prevent its deletion?",
                "そのデジモンを手札の名称に[インペリアルドラモン]を含むデジモンカードにコストを支払わず進化させることで、その消滅を防ぐ？",
                "不需耗費消耗值，將該數碼寶貝進化成手牌中名稱包含「帝皇龍甲獸」的數碼寶貝卡，以防止其消滅？",
                "不支付费用，将该数码宝贝进化成手牌中名称中包含“帝皇龙甲兽”的数码宝贝卡牌，以防止其消灭？",
        ),
        DELAY_PICK: PromptRef (
            "Choose the Digimon card with [Imperialdramon] in its name in your hand to digivolve into",
                "進化先となる、手札の名称に[インペリアルドラモン]を含むデジモンカードを選ぶ",
                "選擇要進化成的、手牌中名稱包含「帝皇龍甲獸」的數碼寶貝",
                "选择要进化成的、手牌中名称中包含“帝皇龙甲兽”的数码宝贝",
        ),
        SEC_PICK: PromptRef (
            "Choose 1 Tamer card with [Davis Motomiya] or [Ken Ichijoji] in its name to play without paying the cost",
                "コストを支払わず登場させる、名称に[本宮大輔]/[一乗寺賢]を含むテイマーカード1枚を選ぶ",
                "選擇要不需耗費消耗值登場的1張名稱包含「本宮大輔」或「一乘寺賢」的馴獸師卡",
                "选择要不支付费用登场的1张名称中包含“本宫大辅”或“一乘寺贤”的驯兽师卡牌",
        ),
    }
    bt17_098("BT17-098") {
        ADD_PULSEMON: PromptRef (
            "Add 1 revealed card with [Pulsemon] in its text to your hand",
                "オープンしたカードから、「パルスモン」の記述があるカードを1枚手札に加える",
                "從翻開的卡片中選擇 1 張有記載「脈衝獸」的卡片加入手牌",
                "从翻开的卡牌中选择 1 张记述有“脉冲兽”的卡牌加入手牌",
        ),
        DELAY_GATE: PromptRef (
            "Trash this Option to activate Delay?",
                "このオプションを破棄してディレイを発揮する？",
                "廢除這張行動卡以發動《延遲》？",
                "丢弃此选项卡牌以发动《延迟》？",
        ),
        PLACEMENT_GATE: PromptRef (
            "Place the top card of 1 of your level 4 or higher Digimon with [Pulsemon] in its text on top of your security stack to gain 2 memory?",
                "「パルスモン」の記述があるLv.4以上の自分のデジモン1体に重ねられているカードを上から1枚自分のセキュリティの上に置いて、メモリー+2する？",
                "將疊放在我方 1 隻有記載「脈衝獸」Lv.4 以上數碼寶貝最上面的 1 張卡片放置在我方安全區上面，記憶體+2？",
                "将重叠在我方 1 只记述有“脉冲兽”的 Lv.4 或更高等级数码宝贝最上方的 1 张卡牌置于我方安防区最上方，内存值+2？",
        ),
        DELAY_PICK: PromptRef (
            "Choose 1 of your level 4 or higher Digimon with [Pulsemon] in its text whose top card goes on top of your security stack",
                "重ねられているカードを上から1枚自分のセキュリティの上に置く、「パルスモン」の記述があるLv.4以上の自分のデジモン1体を選ぶ",
                "選擇我方 1 隻有記載「脈衝獸」Lv.4 以上數碼寶貝，將疊放在其最上面的 1 張卡片放置在我方安全區上面",
                "选择我方 1 只记述有“脉冲兽”的 Lv.4 或更高等级数码宝贝，将重叠在其最上方的 1 张卡牌置于我方安防区最上方",
        ),
    }
    bt17_099("BT17-099") {
        MAIN_GATE: PromptRef (
            "Play 1 [Marcus Damon] or [Rhythm] from your hand or trash without paying the cost?",
                "手札またはトラッシュから[大門大]/[リズム]を1枚コストを支払わずに登場させる？",
                "從我方手牌或廢卡區，不需耗費消耗值登場 1 張「大門大」或「莉茲姆」？",
                "从手牌或废弃区不支付费用登场 1 张「大门大」或「莉兹姆」？",
        ),
        DELAY_GATE: PromptRef (
            "Trash [Awakening of the Sun] to digivolve 1 of your Digimon into a Digimon card with [ShineGreymon] in its name in your hand without paying the cost?",
                "「日輪の覚醒」を破棄して、自分のデジモン1体を手札の名称に[シャイングレイモン]を含むデジモンカードへコストを支払わずに進化させる？",
                "廢除「太陽的覺醒」，讓我方 1 隻數碼寶貝不需耗費消耗值進化成手牌中名稱包含「閃光暴龍獸」的數碼寶貝卡？",
                "丢弃“日轮的觉醒”，让我方 1 只数码宝贝不支付费用进化成手牌中名称中包含“闪光暴龙兽”的数码宝贝卡牌？",
        ),
        DELAY_SOURCE_PICK: PromptRef (
            "Choose 1 of your Digimon to digivolve into a Digimon card with [ShineGreymon] in its name",
                "名称に[シャイングレイモン]を含むデジモンカードへ進化させる自分のデジモンを1体選ぶ",
                "選擇要進化成名稱包含「閃光暴龍獸」的數碼寶貝卡的我方 1 隻數碼寶貝",
                "选择要进化成名称中包含“闪光暴龙兽”的数码宝贝卡牌的我方 1 只数码宝贝",
        ),
        DELAY_TARGET_PICK: PromptRef (
            "Choose the Digimon card with [ShineGreymon] in its name in your hand to digivolve into",
                "進化先となる手札の名称に[シャイングレイモン]を含むデジモンカードを選ぶ",
                "選擇要進化成的手牌中名稱包含「閃光暴龍獸」的數碼寶貝卡",
                "选择要进化成的手牌中名称中包含“闪光暴龙兽”的数码宝贝卡牌",
        ),
        SEC_GATE: PromptRef (
            "Play 1 card with [Marcus Damon] or [Rhythm] in its name from your hand or trash without paying the cost?",
                "自分の手札またはトラッシュから名称に[大門大]/[リズム]を含むカードを1枚コストを支払わずに登場させる？",
                "從我方手牌或廢卡區，不需耗費消耗值登場 1 張名稱包含「大門大」或「莉茲姆」的卡片？",
                "从我方手牌或废弃区，不支付费用登场 1 张名称中包含“大门大”或“莉兹姆”的卡牌？",
        ),
    }
    bt17_100("BT17-100") {
        MAIN_HOST: PromptRef (
            "Choose 1 of your Digimon with [Diaboromon] in its name and without [Doomsday Clock] in its digivolution cards to place this card as its bottom digivolution card",
                "このカードを進化元の下に置く、進化元に[終末のトケイ]がない名称に[ディアボロモン]を含む自分のデジモン1体を選ぶ",
                "選擇要將此卡片置於其進化元最下面的我方1隻進化元中沒有「終末之鐘」且名稱包含「超惡魔獸」的數碼寶貝",
                "选择要将此卡牌置于其进化源最下方的我方1只进化源中没有“末日之钟”且名称中包含“超恶魔兽”的数码宝贝",
        ),
        LEAVE_GATE: PromptRef (
            "Delete 1 of your other [Diaboromon] to prevent this Digimon from leaving?",
                "他の自分の[ディアボロモン]を1体消滅させ、このデジモンを離れさせない？",
                "消滅 1 隻其他我方「超惡魔獸」，防止此數碼寶貝離開戰鬥區？",
                "消灭 1 只其他我方“超恶魔兽”，防止此数码宝贝离开战斗区？",
        ),
        PLACE_CLOCK: PromptRef (
            "Choose 1 [Doomsday Clock] in this Digimon's digivolution cards to place in the battle area",
                "バトルエリアに置く、このデジモンの進化元の[終末のトケイ]を1枚選ぶ",
                "選擇要放置到戰鬥區的、此數碼寶貝進化元中的「終末之鐘」 1 張",
                "选择要放置到战斗区的、此数码宝贝进化源中的“末日之钟” 1 张",
        ),
        LEAVE_PICK: PromptRef (
            "Choose 1 of your other [Diaboromon] to delete",
                "消滅させる他の自分の[ディアボロモン]を1体選ぶ",
                "選擇要消滅的其他我方「超惡魔獸」 1 隻",
                "选择要消灭的其他我方“超恶魔兽” 1 只",
        ),
    }
    bt17_101("BT17-101") {
        GROUP_FENRILOOGAMON: HeadingRef (
            "[Fenriloogamon]",
                "「フェンリルガモン」",
                "「芬里爾狼獸」",
                "“芬里尔魔狼兽”",
        ),
        GROUP_KAZUCHIMON: HeadingRef (
            "[Kazuchimon]",
                "「カヅチモン」",
                "「建御雷獸」",
                "“建御雷兽”",
        ),
        DNA_GATE: PromptRef (
            "DNA digivolve 2 of your Digimon ([Fenriloogamon] + [Kazuchimon]) into this card in the trash?",
                "自分のデジモン2体（[フェンリルガモン]＋[カヅチモン]）を、トラッシュのこのカードにジョグレス進化させる？",
                "將我方 2 隻數碼寶貝（「芬里爾狼獸」＋「建御雷獸」）合體進化成廢卡區的這張卡片？",
                "将我方 2 只数码宝贝（「芬里尔魔狼兽」＋「建御雷兽」）合步进化成废弃区的此卡牌？",
        ),
        DNA_SET_PROMPT: PromptRef (
            "Choose your [Fenriloogamon] and [Kazuchimon] as the DNA digivolution sources for this card in the trash",
                "トラッシュのこのカードのジョグレス進化元となる自分の[フェンリルガモン]と[カヅチモン]を選ぶ",
                "選擇作為廢卡區這張卡片合體進化元的我方「芬里爾狼獸」與「建御雷獸」",
                "选择作为废弃区此卡牌合步进化源的我方「芬里尔魔狼兽」与「建御雷兽」",
        ),
        DP_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to give -16000 DP for the turn",
                "ターンの間DP-16000する相手のデジモンを1体選ぶ",
                "選擇對方 1 隻數碼寶貝在這個回合 DP值-16000",
                "选择对方 1 只数码宝贝在本回合 DP-16000",
        ),
        SET_MEM_GATE: PromptRef (
            "Set the memory to 3 on your opponent's side?",
                "メモリーを相手側の3にする？",
                "將記憶體設為對方側 3？",
                "将内存值移动到对方的 3？",
        ),
        ATK_GATE: PromptRef (
            "Trash the top card of your security stack to trash the top card of your opponent's security stack?",
                "自分のセキュリティの一番上を破棄し、相手のセキュリティの一番上を破棄する？",
                "從我方安全區最上面廢除 1 張卡片，並從對方安全區最上面廢除 1 張卡片？",
                "丢弃我方安防区最上方的 1 张卡牌，并丢弃对方安防区最上方的 1 张卡牌？",
        ),
    }
    bt17_102("BT17-102") {
        MODE_PLAY_TAMER: PromptRef (
            "Play 1 Tamer card with [Tai Kamiya] or [Kari Kamiya] in its name without paying the cost",
                "名称に「八神太一」/「八神ヒカリ」を含むテイマーカードをコストを支払わずに登場",
                "不需耗費消耗值登場 1 張名稱包含「八神太一」/「八神嘉兒」的馴獸師卡",
                "不支付费用登场 1 张名称中包含“八神太一”/“八神光”的驯兽师卡牌",
        ),
        MODE_HATCH: PromptRef (
            "Hatch in your breeding area",
                "育成エリアに孵化する",
                "在育成區孵化",
                "在养成区孵化",
        ),
        MODE_DECLINE: PromptRef (
            "Do nothing", "何もしない", "不執行", "不执行",
        ),
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with DP equal to or less than this Digimon's DP to delete",
                "このデジモンのDP以下の相手のデジモンを1体消滅させる",
                "選擇要消滅的、DP值低於等於此數碼寶貝 DP值的對方數碼寶貝 1 隻",
                "选择要消灭的、DP不高于此数码宝贝 DP的对方数码宝贝 1 只",
        ),
        ONDEL_GATE: PromptRef (
            "Play 1 Tamer card with [Tai Kamiya] or [Kari Kamiya] in its name without paying the cost, or hatch in your breeding area?",
                "手札の名称に[八神太一]/[八神ヒカリ]を含むテイマーカード1枚をコストを支払わずに登場させる、または自分の育成エリアで孵化する？",
                "不需耗費消耗值登場 1 張名稱包含「八神太一」/「八神嘉兒」的馴獸師卡，或在育成區孵化？",
                "从我方手牌，不支付费用登场 1 张名称中包含“八神太一”/“八神光”的驯兽师卡牌，或在我方养成区孵化？",
        ),
        ONDEL_PLAY_PICK: PromptRef (
            "Choose the Tamer card with [Tai Kamiya] or [Kari Kamiya] in its name in your hand to play without paying the cost",
                "登場させる手札の名称に[八神太一]/[八神ヒカリ]を含むテイマーカードを選ぶ",
                "選擇要不需耗費消耗值登場的、手牌中名稱包含「八神太一」或「八神嘉兒」的馴獸師卡",
                "选择要不支付费用登场的、手牌中名称中包含“八神太一”或“八神光”的驯兽师卡牌",
        ),
    }
    bt18_001("BT18-001") {
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with 3000 DP or less to delete",
                "消滅させる相手のDP3000以下のデジモンを1体選ぶ",
                "選擇要消滅的 DP值3000以下的對方數碼寶貝",
                "选择要消灭的 DP不高于3000的对方数码宝贝",
        ),
    }
    bt18_003("BT18-003") {
        DEBUFF_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to get -2000 DP for the turn",
                "ターン終了までDPを-2000する相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝，這個回合 DP值-2000",
                "选择 1 只对方数码宝贝，本回合 DP-2000",
        ),
    }
    bt18_004("BT18-004") {
        PLACE_GATE: PromptRef (
            "Place 1 Digimon card with the [Royal Base] trait from your hand face up as the bottom security card to add your top security card to your hand?",
                "自分の手札の特徴に[ローヤルベース]を持つデジモンカード1枚をセキュリティの下に表向きで置き、自分のセキュリティを上から1枚手札に加える？",
                "將我方手牌中1張擁有「皇家基地」特徵的數碼寶貝卡正面朝上置於安全區下面，並將我方安全區最上面的1張卡片加入手牌？",
                "将我方手牌中1张拥有“皇家基地”特征的数码宝贝卡牌正面朝上置于安防区最下方，并将我方安防区最上方的1张卡牌加入手牌？",
        ),
        PLACE_PICK: PromptRef (
            "Choose 1 Digimon card with the [Royal Base] trait from your hand to place face up as the bottom security card",
                "下のセキュリティに表向きで置く、特徴に[ローヤルベース]を持つ手札のデジモンカードを1枚選ぶ",
                "選擇 1 張手牌中擁有「皇家基地」特徵的數碼寶貝卡，正面朝上置於安全區下面",
                "选择 1 张手牌中拥有“皇家基地”特征的数码宝贝卡牌，正面朝上置于安防区最下方",
        ),
    }
    bt18_007("BT18-007") {
        GROUP_MILLENNIUMMON_NAME: HeadingRef (
            "card with [Millenniummon] in its name",
                "名称に「ミレニアモン」を含むカード",
                "名稱包含「千年獸」的卡片",
                "名称中包含“千年兽”的卡牌",
        ),
        GROUP_COMPOSITE_OR_WICKED_GOD: HeadingRef (
            "card with the [Composite] or [Wicked God] trait",
                "特徴に「合成型」/「邪神型」を持つカード",
                "擁有「合成型」/「邪神型」特徵的卡片",
                "拥有“合成型”/“邪神型”特征的卡牌",
        ),
        ADD_MILLENNIUMMON: PromptRef (
            "Add 1 revealed card with [Millenniummon] in its name to your hand",
                "オープンしたカードから、名称に[ミレニアモン]を含むカードを1枚手札に加える",
                "從翻開的卡片中將 1 張名稱包含「千年獸」的卡片加入手牌",
                "从翻开的卡牌中将1张名称中包含“千年兽”的卡牌加入手牌",
        ),
        ADD_COMPOSITE: PromptRef (
            "Add 1 revealed card with the [Composite] or [Wicked God] trait to your hand",
                "オープンしたカードから、特徴に[合成型]か[邪神型]を持つカードを1枚手札に加える",
                "從翻開的卡片中將 1 張擁有「合成型」或「邪神型」特徵的卡片加入手牌",
                "从翻开的卡牌中将1张拥有“合成型”或“邪神型”特征的卡牌加入手牌",
        ),
    }
    bt18_008("BT18-008") {
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with 2000 DP or less to delete",
                "消滅させる相手のDP2000以下のデジモンを1体選ぶ",
                "選擇要消滅的對方 1 隻 DP值2000 以下的數碼寶貝",
                "选择要消灭的对方 1 只 DP不高于2000 的数码宝贝",
        ),
    }
    bt18_010("BT18-010") {
        GROUP_HYBRID_OR_TEN_WARRIORS: HeadingRef (
            "card with the [Hybrid] or [Ten Warriors] trait",
                "特徴に「ハイブリッド体」/「十闘士」を持つカード",
                "擁有「混合體」/「十鬥士」特徵的卡片",
                "拥有“混合体”/“十斗士”特征的卡牌",
        ),
        GROUP_RED_TAMER_WITH_INHERITED: HeadingRef (
            "red Tamer card with inherited effects",
                "進化元効果を持つ赤のテイマーカード",
                "持有進化元效果的紅色馴獸師卡",
                "拥有进化源效果的红色驯兽师卡牌",
        ),
        ADD_HYBRID: PromptRef (
            "Add 1 revealed card with the [Hybrid] or [Ten Warriors] trait to your hand",
                "オープンしたカードから、特徴に[ハイブリッド体]か[十闘士]を持つカードを1枚手札に加える",
                "從翻開的卡片中將 1 張擁有「混合體」或「十鬥士」特徵的卡片加入手牌",
                "从翻开的卡牌中将1张拥有“混合体”或“十斗士”特征的卡牌加入手牌",
        ),
        ADD_TAMER: PromptRef (
            "Add 1 revealed red Tamer card with inherited effects to your hand",
                "オープンしたカードから、進化元効果を持つ赤のテイマーカードを1枚手札に加える",
                "從翻開的卡片中將 1 張持有進化元效果的紅色馴獸師卡加入手牌",
                "从翻开的卡牌中将1张拥有进化源效果的红色驯兽师卡牌加入手牌",
        ),
    }
    bt18_011("BT18-011") {
        RETURN_GATE: PromptRef (
            "Return 1 card with the [Hybrid] or [Ten Warriors] trait or 1 Tamer card with inherited effects from your trash to the hand?",
                "自分のトラッシュから、特徴に「ハイブリッド体」か「十闘士」を持つカードか進化元効果を持つテイマーカード1枚を手札に戻す？",
                "從我方廢卡區將 1 張擁有「混合體」或「十鬥士」特徵的卡片，或 1 張持有進化元效果的馴獸師卡放回手牌？",
                "从我方废弃区将 1 张拥有“混合体”或“十斗士”特征的卡牌，或 1 张拥有进化源效果的驯兽师卡牌放回到手牌中？",
        ),
        RETURN_PICK: PromptRef (
            "Choose 1 card with the [Hybrid] or [Ten Warriors] trait or 1 Tamer card with inherited effects from your trash to return to the hand",
                "自分のトラッシュから、手札に戻す特徴に「ハイブリッド体」か「十闘士」を持つカードか進化元効果を持つテイマーカード1枚を選ぶ",
                "選擇我方廢卡區中要放回手牌的 1 張擁有「混合體」或「十鬥士」特徵的卡片，或 1 張持有進化元效果的馴獸師卡",
                "选择我方废弃区中要放回到手牌中的 1 张拥有“混合体”或“十斗士”特征的卡牌，或 1 张拥有进化源效果的驯兽师卡牌",
        ),
    }
    bt18_012("BT18-012") {
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with 3000 DP or less to delete",
                "消滅させるDP3000以下の相手のデジモンを1体選ぶ",
                "選擇要消滅的 DP值3000以下的對方數碼寶貝",
                "选择要消灭的 DP不高于3000的对方数码宝贝",
        ),
    }
    bt18_013("BT18-013") {
        COST_GATE: PromptRef (
            "Trash 1 card from your hand to return 1 card with the [Composite] or [Wicked God] trait from your trash to the hand?",
                "手札を1枚破棄し、トラッシュから特徴に[合成型]/[邪神型]を持つカードを1枚手札に戻す？",
                "廢除 1 張手牌，將廢卡區中 1 張擁有「合成型」/「邪神型」特徵的卡片放回手牌？",
                "丢弃 1 张手牌，将废弃区中 1 张拥有“合成型”/“邪神型”特征的卡牌放回手牌？",
        ),
        COST_TRASH: PromptRef (
            "Choose 1 card in your hand to trash",
                "破棄する手札を1枚選ぶ",
                "選擇 1 張手牌廢除",
                "选择 1 张手牌丢弃",
        ),
        RETURN_PICK: PromptRef (
            "Choose 1 card with the [Composite] or [Wicked God] trait from your trash to return to the hand",
                "手札に戻す、特徴に[合成型]/[邪神型]を持つカードをトラッシュから1枚選ぶ",
                "選擇廢卡區中 1 張擁有「合成型」/「邪神型」特徵的卡片放回手牌",
                "选择废弃区中 1 张拥有“合成型”/“邪神型”特征的卡牌放回手牌",
        ),
    }
    bt18_014("BT18-014") {
        RUSH_PICK: PromptRef (
            "Choose 1 of your Digimon to gain ＜Rush＞ for the turn",
                "このターンの間、≪速攻≫を得る自分のデジモンを1体選ぶ",
                "選擇我方 1 隻數碼寶貝，在這個回合獲得《速攻》",
                "选择 1 只我方数码宝贝，本回合获得《速攻》",
        ),
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with 3000 DP or less to delete",
                "消滅する相手のDP3000以下のデジモンを1体選ぶ",
                "選擇要消滅的對方 1 隻 DP值3000 以下的數碼寶貝",
                "选择要消灭的对方 1 只 DP不高于3000 的数码宝贝",
        ),
    }
    bt18_015("BT18-015") {
        GROUP_YOUR_MACHINEDRAMON: HeadingRef (
            "1 of your [Machinedramon]",
                "自分の「ムゲンドラモン」1体",
                "我方1隻「機械邪龍獸」",
                "我方1只“无限龙兽”",
        ),
        GROUP_TRASH_KIMERAMON: HeadingRef (
            "1 [Kimeramon] in the trash",
                "トラッシュの「キメラモン」1枚",
                "1張廢卡區中的「基米拉獸」",
                "废弃区中1张“奇美拉兽”",
        ),
        SAC_GATE: PromptRef (
            "Delete 1 of your Digimon to delete 1 of your opponent's Digimon with the lowest DP?",
                "自分のデジモンを1体消滅させ、相手のDPが最も低いデジモンを1体消滅させる？",
                "消滅我方 1 隻數碼寶貝，消滅對方 1 隻 DP值最低的數碼寶貝？",
                "消灭 1 只我方数码宝贝，消灭 1 只对方 DP 最低的数码宝贝？",
        ),
        SAC_PICK: PromptRef (
            "Choose 1 of your Digimon to delete as the cost",
                "コストとして消滅させる自分のデジモンを1体選ぶ",
                "選擇要作為費用消滅的我方數碼寶貝 1 隻",
                "选择要作为费用消灭的我方数码宝贝 1 只",
        ),
        DELETE_LOWEST_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with the lowest DP to delete",
                "消滅させる相手のDPが最も低いデジモンを1体選ぶ",
                "選擇要消滅的對方 DP值最低的數碼寶貝 1 隻",
                "选择要消灭的对方 DP 最低的数码宝贝 1 只",
        ),
        DNA_GATE: PromptRef (
            "DNA digivolve 1 of your battle-area [Machinedramon] and 1 [Kimeramon] in your trash into [Millenniummon] in your hand?",
                "手札の「ミレニアモン」に自分の「ムゲンドラモン」1体と自分のトラッシュの「キメラモン」1枚でジョグレス進化させる？",
                "讓我方場上 1 隻「機械邪龍獸」與我方廢卡區的 1 張「基米拉獸」合體進化成手牌的「千年獸」？",
                "让我方场上 1 只“无限龙兽”与我方废弃区的 1 张“奇美拉兽”合步进化成手牌的“千年兽”？",
        ),
        DNA_SET_PROMPT: PromptRef (
            "Choose the [Millenniummon] in your hand to DNA digivolve into, your battle-area [Machinedramon], and a [Kimeramon] in your trash as its sources",
                "ジョグレス進化先となる手札の[ミレニアモン]と、進化元となるバトルエリアの[ムゲンドラモン]とトラッシュの[キメラモン]を選ぶ",
                "選擇要 合體進化成的手牌「千年獸」，以及作為進化元的戰鬥區「機械邪龍獸」與廢卡區「基米拉獸」",
                "选择要 合步进化成的手牌「千年兽」，以及作为进化源的战斗区「无限龙兽」与废弃区「奇美拉兽」",
        ),
    }
    bt18_017("BT18-017") {
        SALVAGE_GATE: PromptRef (
            "Return to the hand or play without paying the cost 1 level 4 or lower red Digimon card from this Digimon's digivolution cards?",
                "このデジモンの進化元から、赤のLv.4以下のデジモンカード1枚を手札に戻すかコストを支払わずに登場させる？",
                "從此數碼寶貝的進化元中將 1 張紅色 Lv.4 以下的數碼寶貝卡放回手牌，或不需耗費消耗值登場？",
                "从此数码宝贝的进化源中将 1 张等级不高于 Lv.4 的红色数码宝贝卡牌放回到手牌中，或不支付费用登场？",
        ),
        SALVAGE_PICK: PromptRef (
            "Choose 1 level 4 or lower red Digimon card from this Digimon's digivolution cards",
                "このデジモンの進化元から赤のLv.4以下のデジモンカード1枚を選ぶ",
                "從此數碼寶貝的進化元中選擇 1 張紅色 Lv.4 以下的數碼寶貝卡",
                "从此数码宝贝的进化源中选择 1 张等级不高于 Lv.4 的红色数码宝贝卡牌",
        ),
        SALVAGE_MODE: PromptRef (
            "Return the card to the hand, or play it without paying the cost?",
                "そのカードを手札に戻す、それともコストを支払わず登場させる？",
                "將該張卡片放回手牌，或不需耗費消耗值登場？",
                "将该卡牌放回到手牌中，或不支付费用登场？",
        ),
        MODE_RETURN_TO_HAND: PromptRef (
            "Return to hand", "手札に戻す", "放回手牌", "放回手牌",
        ),
        MODE_PLAY_FREE: PromptRef (
            "Play without paying the cost",
                "コストを支払わずに登場する",
                "不需耗費消耗值登場",
                "不支付费用登场",
        ),
    }
    bt18_018("BT18-018") {
        TRASH_PICK: PromptRef (
            "Choose 1 digivolution card from an opponent's Digimon to trash",
                "破棄する相手のデジモンの進化元を1枚選ぶ",
                "選擇要廢除的對方數碼寶貝的 1 張進化元",
                "选择要丢弃的对方数码宝贝的 1 张进化源",
        ),
        SUSPEND_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to suspend",
                "レストさせる相手のデジモンを1体選ぶ",
                "選擇要使其休息的對方數碼寶貝 1 隻",
                "选择要转换为休息状态的对方数码宝贝 1 只",
        ),
    }
    bt18_019("BT18-019") {
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to delete",
                "消滅する相手のデジモンを1体選ぶ",
                "選擇要消滅的對方數碼寶貝 1 隻",
                "选择要消灭的对方数码宝贝 1 只",
        ),
        RETURN_GATE: PromptRef (
            "Return 1 Digimon card of each distinct level from your opponent's trash to the top of their deck to gain 1 memory for each returned card?",
                "相手のトラッシュからLv.の異なるデジモンカードを1枚ずつデッキの上に戻し、戻した1枚ごとにメモリー+1？",
                "將對方廢卡區中Lv.不同的數碼寶貝卡各1張放回卡組上面，每放回1張記憶體+1？",
                "将对方废弃区中Lv.数值不同的数码宝贝卡牌各1张放回到其卡组最上方，每放回1张内存值+1？",
        ),
        RETURN_PICK: PromptRef (
            "Choose 1 Digimon card of each distinct level from your opponent's trash to return to the top of the deck",
                "デッキの上に戻す、相手のトラッシュのLv.の異なるデジモンカードを1枚ずつ選ぶ",
                "選擇要置於卡組上面的、對方廢卡區中Lv.不同的數碼寶貝卡各1張",
                "选择要置于卡组最上方的、对方废弃区中Lv.数值不同的数码宝贝卡牌各1张",
        ),
        REPLAY_GATE: PromptRef (
            "Return 1 [Kimeramon] and 1 [Machinedramon] from your trash to the deck bottom to play 1 [Millenniummon] from your trash without paying the cost?",
                "トラッシュから[キメラモン]と[ムゲンドラモン]を1枚ずつデッキの下に戻し、トラッシュの[ミレニアモン]を1枚コストを支払わず登場させる？",
                "從我方廢卡區將「基米拉獸」與「機械邪龍獸」各1張放回卡組下面，可不需耗費消耗值登場我方廢卡區的1張「千年獸」？",
                "从我方废弃区将1张“奇美拉兽”和1张“无限龙兽”放回到卡组最下方，可以从我方废弃区不支付费用登场1张“千年兽”？",
        ),
        REPLAY_PICK: PromptRef (
            "Choose the [Millenniummon] in your trash to play without paying the cost",
                "コストを支払わず登場させるトラッシュの[ミレニアモン]を選ぶ",
                "選擇要不需耗費消耗值登場的我方廢卡區中的「千年獸」",
                "选择要不支付费用登场的我方废弃区中的“千年兽”",
        ),
        REPLAY_COST_PICK: PromptRef (
            "Choose the card to return to the bottom of the deck", "デッキの下に戻すカードを選ぶ", "選擇要放回卡組下面的卡片", "选择要放回卡组最下方的卡牌",
        ),
    }
