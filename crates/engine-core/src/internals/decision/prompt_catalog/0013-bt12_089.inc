    bt12_089("BT12-089") {
        MAIN_GATE: PromptRef (
            "Place this Tamer and 1 [Growlmon] and 1 [WarGrowlmon] from your trash as the bottom digivolution cards of one of your [Guilmon], so it may digivolve into [Gallantmon] in your hand for the cost, ignoring its level?",
                "このテイマーと自分のトラッシュの「グラウモン」と「メガログラウモン」1枚ずつを自分の「ギルモン」の進化元の下に置き、手札の「デュークモン」にLv.を無視してコストを支払って進化できるようにする？",
                "將此馴獸師和我方廢卡區中的「古拉獸」和「大古拉獸」各1張放置在我方「基爾獸」的進化元下面，使其可無視Lv.耗費消耗值進化成手牌中的「紅蓮騎士獸」？",
                "将此驯兽师和我方废弃区中的1张“古拉兽”和1张“大古拉兽”置于我方“基尔兽”的进化源最下方，使其可以支付费用、无视Lv.条件进化成手牌中的“公爵兽”？",
        ),
        GUILMON_PICK: PromptRef (
            "Choose 1 of your [Guilmon] to receive the placed cards",
                "カードを進化元の下に置く自分の「ギルモン」を1体選ぶ",
                "選擇我方1隻「基爾獸」，將卡片放置在其進化元下面",
                "选择我方1只“基尔兽”，将卡牌置于其进化源最下方",
        ),
        GALLANTMON_PICK: PromptRef (
            "Choose the [Gallantmon] in your hand to digivolve into",
                "進化先となる手札の[デュークモン]を選ぶ",
                "選擇要進化成的手牌中的「紅蓮騎士獸」",
                "选择要进化成的手牌中的「公爵兽」",
        ),
    }
    bt12_090("BT12-090") {
        DIGIVOLVE_GATE: PromptRef (
            "Suspend this Tamer so the attacking Digimon may digivolve into a Digimon card with [Imperialdramon] in its name in your hand for the cost?",
                "このテイマーをレストさせ、アタック中のデジモンを手札の名称に[インペリアルドラモン]を含むデジモンカードにコストを支払って進化させる？",
                "使此馴獸師休息，使攻擊中的數碼寶貝耗費消耗值進化成手牌中名稱包含「帝皇龍甲獸」的卡？",
                "将此驯兽师转换为休息状态，使攻击中的数码宝贝支付费用进化成手牌中名称中包含“帝皇龙甲兽”的卡？",
        ),
        DIGIVOLVE_TARGET: PromptRef (
            "Choose the [Imperialdramon]-name card in your hand to digivolve into",
                "進化先となる、手札の名称に[インペリアルドラモン]を含むカードを選ぶ",
                "選擇要進化成的、手牌中名稱包含「帝皇龍甲獸」的卡",
                "选择要进化成的、手牌中名称中包含“帝皇龙甲兽”的卡",
        ),
    }
    bt12_091("BT12-091") {
        STORE_GATE: PromptRef (
            "Place 1 Digimon card with ＜Save＞ in its text from your hand under this Tamer to give an opponent's Digimon -2000 DP for the turn?",
                "自分の手札から≪セーブ≫の記述があるデジモンカード1枚をこのテイマーの下に置き、このターンの間、相手のデジモン1体をDP-2000する？",
                "從我方手牌中將 1 張有記載《儲存》的數碼寶貝卡放置在此馴獸師下面，這個回合使 1 隻對方數碼寶貝DP值-2000？",
                "从我方的手牌中将 1 张记述有《保存》的数码宝贝卡牌置于此驯兽师的下方，本回合使 1 只对方数码宝贝DP-2000？",
        ),
        STORE_PICK: PromptRef (
            "Choose 1 Digimon card with ＜Save＞ in its text in your hand to place under this Tamer",
                "このテイマーの下に置く、自分の手札の≪セーブ≫の記述があるデジモンカードを1枚選ぶ",
                "選擇要放置在此馴獸師下面的我方手牌中有記載《儲存》的數碼寶貝卡 1 張",
                "选择要置于此驯兽师下方的我方手牌中记述有《保存》的数码宝贝卡牌 1 张",
        ),
        DEBUFF_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to get -2000 DP for the turn",
                "このターンの間、DP-2000する相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝，這個回合DP值-2000",
                "选择 1 只对方数码宝贝，本回合DP-2000",
        ),
        REDUCE_GATE: PromptRef (
            "Suspend this Tamer and place 1 card from under your Tamers as the bottom digivolution card of the Digimon being digivolved to reduce the digivolution cost by 1?",
                "このテイマーをレストさせ、自分のテイマーの下のカード1枚をそのデジモンの進化元の下に置いて、支払う進化コスト-1？",
                "使此馴獸師休息，並將我方馴獸師下面的 1 張卡片放置在該數碼寶貝的進化元下面，使耗費進化消耗值-1？",
                "将此驯兽师转换为休息状态，然后将我方驯兽师下方的 1 张卡牌置于该数码宝贝的进化源最下方，使需支付的进化费用-1？",
        ),
        REDUCE_PICK: PromptRef (
            "Choose 1 card from under your Tamers to place as the bottom digivolution card of the Digimon being digivolved",
                "そのデジモンの進化元の下に置く、自分のテイマーの下のカードを1枚選ぶ",
                "選擇我方馴獸師下面的 1 張卡片放置在該數碼寶貝的進化元下面",
                "选择我方驯兽师下方的 1 张卡牌置于该数码宝贝的进化源最下方",
        ),
    }
    bt12_092("BT12-092") {
        TREAT_GATE: PromptRef (
            "Pay 1 memory so this Tamer is also treated as a 3000 DP Digimon (that can't digivolve) for the turn?",
                "1コスト支払うことで、ターン終了までこのテイマーを3000DPの進化できないデジモンとしても扱う？",
                "耗費 1 消耗值，在這個回合此馴獸師即可視為數碼寶貝・DP3000，無法進化？",
                "支付 1 费用，使此驯兽师本回合也被视为 3000 DP（无法进化）的数码宝贝？",
        ),
        DIGIVOLVE_GATE: PromptRef (
            "Digivolve 1 of your Digimon into a yellow [Greymon]-name card in your hand without paying the cost?",
                "自分のデジモン1体を、手札の名称に「グレイモン」を含む黄のカードにコストを支払わずに進化させる？",
                "將我方1隻數碼寶貝不需耗費消耗值進化成手牌中名稱包含「暴龍獸」的黃色卡片？",
                "将我方1只数码宝贝不支付费用进化成手牌中名称中包含“暴龙兽”的黄色卡牌？",
        ),
        DIGIVOLVE_SOURCE: PromptRef (
            "Choose 1 of your Digimon to digivolve",
                "進化させる自分のデジモンを1体選ぶ",
                "選擇要進化的我方1隻數碼寶貝",
                "选择要进化的我方1只数码宝贝",
        ),
        DIGIVOLVE_TARGET: PromptRef (
            "Choose the yellow [Greymon]-name card in your hand to digivolve into",
                "進化先となる、手札の名称に「グレイモン」を含む黄のカードを選ぶ",
                "選擇要進化成的手牌中名稱包含「暴龍獸」的黃色卡片",
                "选择要进化成的手牌中名称中包含“暴龙兽”的黄色卡牌",
        ),
    }
    bt12_093("BT12-093") {
        STORE_GATE: PromptRef (
            "Place 1 Digimon with ＜Save＞ in its text from your hand under this Tamer to give 1 of your Digimon +2000 DP for the turn?",
                "手札から≪セーブ≫の記述があるデジモン1枚をこのテイマーの下に置き、このターンの間、自分のデジモン1体をDP+2000する？",
                "從手牌將 1 張有記載《儲存》的數碼寶貝放置到此馴獸師下面，使我方 1 隻數碼寶貝這個回合 DP值+2000？",
                "从手牌将 1 张记述有《保存》的数码宝贝放置到此驯兽师下方，使我方 1 只数码宝贝本回合 DP+2000？",
        ),
        STORE_PICK: PromptRef (
            "Choose 1 Digimon with ＜Save＞ in its text to place under this Tamer",
                "このテイマーの下に置く、≪セーブ≫の記述があるデジモンを1枚選ぶ",
                "選擇要放置到此馴獸師下面、有記載《儲存》的數碼寶貝 1 張",
                "选择要放置到此驯兽师下方、记述有《保存》的数码宝贝 1 张",
        ),
        BUFF_PICK: PromptRef (
            "Choose 1 of your Digimon to get +2000 DP for the turn",
                "ターン終了までDP+2000する自分のデジモンを1体選ぶ",
                "選擇 1 隻我方數碼寶貝，這個回合 DP值+2000",
                "选择 1 只我方数码宝贝，本回合 DP+2000",
        ),
        REDUCE_GATE: PromptRef (
            "Suspend this Tamer and place 1 card from under one of your Tamers as the bottom digivolution card of the Digimon that would digivolve to reduce the digivolution cost by 1?",
                "このテイマーをレストさせ、自分のテイマーの下のカード1枚を進化するそのデジモンの進化元の一番下に置いて、進化コストを1減らす？",
                "使此馴獸師休息，將我方馴獸師下面的1張卡片放置在將進化的該數碼寶貝的進化元最下面，使進化消耗值減少1？",
                "将此驯兽师转换为休息状态，然后将我方驯兽师下方的1张卡牌置于将要进化的该数码宝贝的进化源最下方，使进化费用减少1？",
        ),
        REDUCE_PICK: PromptRef (
            "Choose 1 card from under your Tamers to place as the bottom digivolution card",
                "進化元の一番下に置く、自分のテイマーの下のカードを1枚選ぶ",
                "選擇 1 張我方馴獸師下面的卡片作為最下面的進化元",
                "选择 1 张我方驯兽师下方的卡牌作为最下方的进化源",
        ),
    }
    bt12_094("BT12-094") {
        STORE_GATE: PromptRef (
            "Place 1 Digimon card with ＜Save＞ in its text from your hand under this Tamer to gain 1 memory?",
                "自分の手札から≪セーブ≫の記述があるデジモンカード1枚をこのテイマーの下に置き、メモリー+1？",
                "從我方手牌中將 1 張有記載《儲存》的數碼寶貝卡放置在此馴獸師下面，記憶體+1？",
                "从我方的手牌中将 1 张记述有《保存》的数码宝贝卡牌置于此驯兽师的下方，内存值+1？",
        ),
        STORE_PICK: PromptRef (
            "Choose 1 Digimon card with ＜Save＞ in its text in your hand to place under this Tamer",
                "このテイマーの下に置く、自分の手札の≪セーブ≫の記述があるデジモンカードを1枚選ぶ",
                "選擇要放置在此馴獸師下面的我方手牌中有記載《儲存》的數碼寶貝卡 1 張",
                "选择要置于此驯兽师下方的我方手牌中记述有《保存》的数码宝贝卡牌 1 张",
        ),
        REDUCE_GATE: PromptRef (
            "Suspend this Tamer and place 1 card from under your Tamers as the bottom digivolution card of the Digimon being digivolved to reduce the digivolution cost by 1?",
                "このテイマーをレストさせ、自分のテイマーの下のカード1枚をそのデジモンの進化元の下に置いて、支払う進化コスト-1？",
                "使此馴獸師休息，並將我方馴獸師下面的 1 張卡片放置在該數碼寶貝的進化元下面，使耗費進化消耗值-1？",
                "将此驯兽师转换为休息状态，然后将我方驯兽师下方的 1 张卡牌置于该数码宝贝的进化源最下方，使需支付的进化费用-1？",
        ),
        REDUCE_PICK: PromptRef (
            "Choose 1 card from under your Tamers to place as the bottom digivolution card of the Digimon being digivolved",
                "そのデジモンの進化元の下に置く、自分のテイマーの下のカードを1枚選ぶ",
                "選擇我方馴獸師下面的 1 張卡片放置在該數碼寶貝的進化元下面",
                "选择我方驯兽师下方的 1 张卡牌置于该数码宝贝的进化源最下方",
        ),
    }
    bt12_095("BT12-095") {
        GRANT_PICK: PromptRef (
            "Choose 1 of your Digimon with [Agumon] or [Greymon] in its name to get +1000 DP and ＜Blocker＞ until the end of your opponent’s next turn",
                "次の相手のターン終了までDP+1000し、≪ブロッカー≫を得る、名称に「アグモン」か「グレイモン」を含む自分のデジモンを1体選ぶ",
                "選擇我方1隻名稱包含「亞古獸」或「暴龍獸」的數碼寶貝，在下一個對方回合結束前，DP值+1000並獲得《格擋》",
                "选择我方1只名称中包含“亚古兽”或“暴龙兽”的数码宝贝，直到下个对方的回合结束为止，DP+1000并获得《阻挡者》",
        ),
        SUSPEND_GATE: PromptRef (
            "Suspend this Tamer to gain 1 memory?",
                "このテイマーをレストさせることで、メモリー+1？",
                "讓此馴獸師休息，記憶體+1？",
                "将此驯兽师转换为休息状态，内存值+1？",
        ),
    }
    bt12_096("BT12-096") {
        REDUCE_GATE: PromptRef (
            "Suspend this Tamer and place 1 card from under one of your Tamers as the bottom digivolution card of the Digimon that would digivolve to reduce the digivolution cost by 1?",
                "このテイマーをレストさせ、自分のテイマーの下のカード1枚を進化するそのデジモンの進化元の一番下に置いて、進化コストを1減らす？",
                "使此馴獸師休息，將我方馴獸師下面的1張卡片放置在將進化的該數碼寶貝的進化元最下面，使進化消耗值減少1？",
                "将此驯兽师转换为休息状态，然后将我方驯兽师下方的1张卡牌置于将要进化的该数码宝贝的进化源最下方，使进化费用减少1？",
        ),
        REDUCE_PICK: PromptRef (
            "Choose 1 card from under your Tamers to place as the bottom digivolution card",
                "進化元の一番下に置く、自分のテイマーの下のカードを1枚選ぶ",
                "選擇 1 張我方馴獸師下面的卡片作為最下面的進化元",
                "选择 1 张我方驯兽师下方的卡牌作为最下方的进化源",
        ),
    }
    bt12_097("BT12-097") {
        PLACE_GATE: PromptRef (
            "Place 1 Digimon card with ＜Save＞ in its text from your trash under this Tamer?",
                "自分のトラッシュから≪セーブ≫の記述があるデジモンカード1枚をこのテイマーの下に置く？",
                "從我方廢卡區中將 1 張有記載《儲存》的數碼寶貝卡放置在此馴獸師下面？",
                "从我方的废弃区中将 1 张记述有《保存》的数码宝贝卡牌置于此驯兽师的下方？",
        ),
        PLACE_PICK: PromptRef (
            "Choose 1 Digimon card with ＜Save＞ in its text from your trash to place under this Tamer",
                "このテイマーの下に置く、自分のトラッシュの≪セーブ≫の記述があるデジモンカードを1枚選ぶ",
                "選擇我方廢卡區中 1 張有記載《儲存》的數碼寶貝卡放置在此馴獸師下面",
                "选择我方废弃区中 1 张记述有《保存》的数码宝贝卡牌置于此驯兽师的下方",
        ),
        REDUCE_GATE: PromptRef (
            "Suspend this Tamer and place 1 card from under your Tamers as the bottom digivolution card of the Digimon being digivolved to reduce the digivolution cost by 1?",
                "このテイマーをレストさせ、自分のテイマーの下のカード1枚をそのデジモンの進化元の下に置いて、支払う進化コスト-1？",
                "使此馴獸師休息，並將我方馴獸師下面的 1 張卡片放置在該數碼寶貝的進化元下面，使耗費進化消耗值-1？",
                "将此驯兽师转换为休息状态，然后将我方驯兽师下方的 1 张卡牌置于该数码宝贝的进化源最下方，使需支付的进化费用-1？",
        ),
        REDUCE_PICK: PromptRef (
            "Choose 1 card from under your Tamers to place as the bottom digivolution card of the Digimon being digivolved",
                "そのデジモンの進化元の下に置く、自分のテイマーの下のカードを1枚選ぶ",
                "選擇我方馴獸師下面的 1 張卡片放置在該數碼寶貝的進化元下面",
                "选择我方驯兽师下方的 1 张卡牌置于该数码宝贝的进化源最下方",
        ),
    }
    bt12_098("BT12-098") {
        GROUP_SAVE_DIGIMON: HeadingRef (
            "Digimon card with ＜Save＞ in its text",
                "≪セーブ≫の記述があるデジモンカード",
                "有記載《儲存》的數碼寶貝卡",
                "记述有《保存》的数码宝贝卡牌",
        ),
        GROUP_HUNTER_CARD: HeadingRef (
            "card with the [Hunter] trait",
                "特徴に「ハンター」を持つカード",
                "擁有「狩獵者」特徵的卡片",
                "拥有“猎人”特征的卡牌",
        ),
        REVEAL_SAVE_PICK: PromptRef (
            "Choose 1 Digimon card with ＜Save＞ in its text among the revealed cards to add to your hand",
                "オープンしたカードから、手札に加える≪セーブ≫の記述があるデジモンカードを1枚選ぶ",
                "從翻開的卡片中選擇 1 張有記載《儲存》的數碼寶貝卡加入手牌",
                "从翻开的卡牌中选择1张记述有《保存》的数码宝贝卡牌加入手牌",
        ),
        REVEAL_HUNTER_PICK: PromptRef (
            "Choose 1 card with the [Hunter] trait among the revealed cards to add to your hand",
                "オープンしたカードから、手札に加える特徴に[ハンター]を持つカードを1枚選ぶ",
                "從翻開的卡片中選擇1張擁有「狩獵者」特徵的卡片加入手牌",
                "从翻开的卡牌中选择1张拥有“猎人”特征的卡牌加入手牌",
        ),
        SECA_GATE: PromptRef (
            "Suspend this Tamer so 1 of your Digimon with ＜Save＞ in its text gains ＜Security Attack +1＞ for the turn?",
                "このテイマーをレストさせることで、このターンの間、≪セーブ≫の記述がある自分のデジモン1体に≪セキュリティアタック+1≫を与える？",
                "使此馴獸師休息，在這個回合，使我方1隻有記載《儲存》的數碼寶貝獲得《安全區攻擊+1》？",
                "将此驯兽师转换为休息状态，本回合中，使我方1只记述有《保存》的数码宝贝获得《安防攻击+1》？",
        ),
        SECA_PICK: PromptRef (
            "Choose 1 of your Digimon with ＜Save＞ in its text to gain ＜Security Attack +1＞ for the turn",
                "≪セキュリティアタック+1≫を得る、≪セーブ≫の記述がある自分のデジモンを1体選ぶ",
                "選擇我方1隻有記載《儲存》的數碼寶貝，這個回合獲得《安全區攻擊+1》",
                "选择我方1只记述有《保存》的数码宝贝，本回合获得《安防攻击+1》",
        ),
    }
    bt12_099("BT12-099") {
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with 6000 DP or less to delete",
                "消滅させるDP6000以下の相手のデジモンを1体選ぶ",
                "選擇要消滅的 1 隻 DP值6000 以下的對方數碼寶貝",
                "选择要消灭的 1 只 DP不高于6000 的对方数码宝贝",
        ),
        ATTACKER_PICK: PromptRef (
            "Choose 1 of your Digimon with the [Hybrid] trait to gain +3000 DP for the turn and attack your opponent",
                "このターンの間DP+3000して相手プレイヤーにアタックする、特徴に[ハイブリッド体]を持つ自分のデジモンを1体選ぶ",
                "選擇 1 隻擁有「混合體」特徵的我方數碼寶貝，這個回合 DP值+3000 並攻擊對方玩家",
                "选择 1 只拥有“混合体”特征的我方数码宝贝，本回合 DP+3000 并攻击对方玩家",
        ),
    }
    bt12_100("BT12-100") {
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to delete",
                "消滅させる相手のデジモンを1体選ぶ",
                "選擇要消滅的 1 隻對方數碼寶貝",
                "选择要消灭的 1 只对方数码宝贝",
        ),
        ATTACKER_PICK: PromptRef (
            "Choose 1 of your [Shoutmon X7: Superior Mode]s to unsuspend and attack your opponent",
                "アクティブにして相手プレイヤーにアタックできる自分の「シャウトモンX7：スペリオルモード」を1体選ぶ",
                "選擇我方 1 隻「咆哮獸X7：卓越型態」置為活動狀態並可使用其攻擊對方玩家",
                "选择我方 1 只“高吼兽X7：卓越形态”转换为活跃状态并可用其攻击对方玩家",
        ),
    }
    bt12_101("BT12-101") {
        TRASH_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to trash its top 3 digivolution cards",
                "進化元を上から3枚破棄する相手のデジモンを1体選ぶ",
                "選擇1隻對方數碼寶貝，廢除其最上面3張進化元卡",
                "选择1只对方数码宝贝，丢弃其最上方3张进化源",
        ),
    }
    bt12_102("BT12-102") {
        BOUNCE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to return to the bottom of its owner's deck",
                "持ち主のデッキの下に戻す相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝放回其持有者卡組下面",
                "选择 1 只对方数码宝贝放回其持有者卡组最下方",
        ),
        WOULD_USE_GATE: PromptRef (
            "Place 1 of your blue Digimon as the bottom digivolution card of another of your blue Digimon to reduce the use cost by 3?",
                "青の自分のデジモンを1体、別の青の自分のデジモンの一番下の進化元として置き、使用コストを3減らす？",
                "將 1 隻我方藍色數碼寶貝放置為另 1 隻我方藍色數碼寶貝的最下面的進化元，以減少使用消耗值 3？",
                "将 1 只我方蓝色数码宝贝放置为另 1 只我方蓝色数码宝贝的最下方的进化源，以减少使用费用 3？",
        ),
        WOULD_USE_SOURCE: PromptRef (
            "Choose 1 of your blue Digimon to place as a bottom digivolution card",
                "一番下の進化元として置く、自分の青のデジモンを1体選ぶ",
                "選擇要放置為最下面的進化元的、我方 1 隻藍色數碼寶貝",
                "选择要放置为最下方的进化源的、我方 1 只蓝色数码宝贝",
        ),
        WOULD_USE_HOST: PromptRef (
            "Choose another of your blue Digimon to place the chosen Digimon under",
                "選んだデジモンを下に置く、別の自分の青のデジモンを選ぶ",
                "選擇要將所選數碼寶貝放置於其下的、另 1 隻我方藍色數碼寶貝",
                "选择要将所选数码宝贝放置于其下的、另 1 只我方蓝色数码宝贝",
        ),
    }
    bt12_103("BT12-103") {
        DP_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to get -4000 DP for the turn",
                "このターンの間、DP-4000する相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝，這個回合DP值-4000",
                "选择 1 只对方数码宝贝，本回合DP-4000",
        ),
        SEC_ATTACK_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to gain ＜Security Attack -1＞ for the turn",
                "このターンの間≪セキュリティアタック-1≫を与える相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝這個回合獲得《安全區攻擊-1》",
                "选择 1 只对方数码宝贝本回合获得《安防攻击-1》",
        ),
    }
    bt12_104("BT12-104") {
        DP_PICK: PromptRef (
            "Choose 3 of your opponent's Digimon to get -2000 DP for the turn per yellow and/or red Tamer you have in play",
                "このターンの間、黄か赤の自分のテイマー1体ごとにDP-2000する相手のデジモンを3体選ぶ",
                "選擇 3 隻對方數碼寶貝，在這個回合，我方每有 1 隻黃色或紅色馴獸師使其 DP 值 -2000",
                "选择 3 只对方数码宝贝，本回合中，我方的场上每存在 1 张黄色或红色驯兽师使其 DP -2000",
        ),
    }
    bt12_105("BT12-105") {
        GRANT_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to gain [On Deletion] Trash the top card of its owner's security stack until the end of your opponent's next turn. Japanese text takes priority; the printed English omits next.",
                "次の相手のターン終了まで、「【消滅時】自分のセキュリティを上から1枚破棄する。」の効果を与える相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝，在下一個對方回合結束前，獲得「【消滅時】從我方安全區最上面廢除1張卡片。」的效果（「我方」指此數碼寶貝的控制者）",
                "选择 1 只对方数码宝贝，直到下个对方的回合结束为止，获得“【消灭时】丢弃我方安防区最上方的1张卡牌。”效果（“我方”指此数码宝贝的控制者）",
        ),
    }
    bt12_107("BT12-107") {
        GRANT_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to gain [Start of Your Main Phase] This Digimon attacks",
                "「【自分のメインフェイズ開始時】このデジモンでアタックする。」の効果を与える相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝獲得「【我方主要階段開始時】使用此數碼寶貝進行攻擊。」的效果",
                "选择 1 只对方数码宝贝获得“【我方的主要阶段开始时】用此数码宝贝进行攻击。”效果",
        ),
    }
    bt12_108("BT12-108") {
        SELF_PICK: PromptRef (
            "Choose 1 of your [Machine]/[Cyborg] Digimon to delete (and an opponent Digimon with DP ≤ its DP)",
                "消滅させる、特徴に[マシーン型]か[サイボーグ型]を持つ自分のデジモンを1体選ぶ",
                "選擇要消滅的 1 隻擁有「機械型」或「生化型」特徵的我方數碼寶貝",
                "选择要消灭的 1 只拥有“机械型”或“改造型”特征的我方数码宝贝",
        ),
        OPP_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with DP less than or equal to that Digimon's DP to delete",
                "選んだデジモンのDP以下の相手のデジモンを1体選んで消滅させる",
                "選擇要消滅的 1 隻 DP值在所選數碼寶貝的DP值以下的對方數碼寶貝",
                "选择要消灭的 1 只 DP不高于所选数码宝贝的DP的对方数码宝贝",
        ),
        SEC_COST_GATE: PromptRef (
            "Trash a [Cyborg]/[Machine] card from your hand to delete an opponent's Digimon?",
                "手札の特徴に[サイボーグ型]か[マシーン型]を持つカードを破棄して相手のデジモンを消滅させる？",
                "廢除手牌中擁有「生化型」或「機械型」特徵的卡片來消滅對方數碼寶貝？",
                "丢弃手牌中拥有“改造型”或“机械型”特征的卡牌来消灭对方数码宝贝？",
        ),
        SEC_TRASH_PICK: PromptRef (
            "Choose a [Cyborg]/[Machine] card in your hand to trash",
                "破棄する特徴に[サイボーグ型]か[マシーン型]を持つ手札のカードを1枚選ぶ",
                "選擇 1 張擁有「生化型」或「機械型」特徵的手牌廢除",
                "选择 1 张拥有“改造型”或“机械型”特征的手牌丢弃",
        ),
        SEC_DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with play cost ≤ the trashed card's play cost to delete",
                "破棄したカードの登場コスト以下の相手のデジモンを1体選んで消滅させる",
                "選擇要消滅的 1 隻登場消耗值在廢除卡片的登場消耗值以下的對方數碼寶貝",
                "选择要消灭的 1 只登场费用不高于被丢弃卡牌的登场费用的对方数码宝贝",
        ),
    }
    bt12_109("BT12-109") {
        SOURCE_PICK: PromptRef (
            "Choose 1 of your Digimon to digivolve into a Digimon card with ＜Save＞ in its text under one of your Tamers",
                "自分のテイマーの下の≪セーブ≫の記述があるデジモンカードに進化させる、自分のデジモンを1体選ぶ",
                "選擇 1 隻我方數碼寶貝，進化成我方馴獸師下面有記載《儲存》的數碼寶貝卡",
                "选择 1 只我方数码宝贝，进化成我方驯兽师下方记述有《保存》的数码宝贝卡牌",
        ),
        INTO_PICK: PromptRef (
            "Choose the Digimon card with ＜Save＞ in its text under your Tamer to digivolve into (for its digivolution cost)",
                "進化先となる、自分のテイマーの下の≪セーブ≫の記述があるデジモンカードを1枚選ぶ（進化コストを支払う）",
                "選擇要進化成的我方馴獸師下面有記載《儲存》的數碼寶貝卡（耗費其進化消耗值）",
                "选择要进化成的我方驯兽师下方记述有《保存》的数码宝贝卡牌（支付其进化费用）",
        ),
    }
    bt12_110("BT12-110") {
        MAIN_DELETE: PromptRef (
            "Choose 1 of your opponent's lowest level Digimon to delete",
                "消滅させるLv.が最も低い相手のデジモンを1体選ぶ",
                "選擇要消滅的1隻Lv.最低的對方數碼寶貝",
                "选择要消灭的1只Lv.最低的对方数码宝贝",
        ),
        TRASH_COST_GATE: PromptRef (
            "Return this card from your trash to your deck bottom to delete a lowest-level opponent's Digimon?",
                "このカードをトラッシュからデッキの下に戻し、最もLv.の低い相手のデジモン1体を消滅させる？",
                "將廢卡區的此卡片放回卡組下面，消滅對方1隻Lv.最低的數碼寶貝？",
                "将废弃区的此卡牌放回到卡组最下方，消灭对方1只Lv.最低的数码宝贝？",
        ),
        TRASH_DELETE: PromptRef (
            "[Trash] By returning this card to your deck bottom, delete 1 of your opponent's lowest level Digimon",
                "[トラッシュ]このカードをデッキの下に戻し、Lv.が最も低い相手のデジモンを1体消滅させる",
                "[廢卡區]將此卡片放回卡組下面，消滅1隻Lv.最低的對方數碼寶貝",
                "[废弃区]将此卡牌放回到卡组最下方，消灭1只Lv.最低的对方数码宝贝",
        ),
    }
    bt12_111("BT12-111") {
        PLACE_BAGRA: PromptRef (
            "Place up to 5 [Bagra Army] Digimon cards from your trash as this Digimon's digivolution cards",
                "トラッシュから特徴に[バグラ軍]を持つデジモンカードを5枚までこのデジモンの進化元に置く",
                "從廢卡區將至多 5 張擁有「巴古拉軍」特徵的數碼寶貝卡置於此數碼寶貝的進化元",
                "从废弃区将最多 5 张拥有“巴格拉军”特征的数码宝贝卡牌置于此数码宝贝的进化源",
        ),
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to delete",
                "消滅させる相手のデジモンを1体選ぶ",
                "選擇要消滅的 1 隻對方數碼寶貝",
                "选择要消灭的 1 只对方数码宝贝",
        ),
        RETURN_TAMERS_GATE: PromptRef (
            "Trash 5 of this Digimon's digivolution cards to return all Tamers to their owners' hands?",
                "このデジモンの進化元を5枚破棄して、すべてのテイマーを持ち主の手札に戻す？",
                "廢除此數碼寶貝 5 張進化元，將全數馴獸師放回持有者手牌？",
                "丢弃此数码宝贝 5 张进化源，将所有驯兽师放回持有者手牌？",
        ),
    }
    bt12_112("BT12-112") {
        ON_PLAY_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to return all its digivolution cards to the bottom of its owner's deck in any order, then return that Digimon to the bottom of its owner's deck",
                "進化元全てを好きな順番でデッキの下に戻し、そのデジモンをデッキの下に戻す相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝，將其進化元全數依任意順序放回卡組下面，再將該數碼寶貝放回卡組下面",
                "选择 1 只对方数码宝贝，将其所有进化源自选顺序放回到其卡组最下方，并将该数码宝贝放回到其卡组最下方",
        ),
        WOULD_PLAY_GATE: PromptRef (
            "Place 1 of your [Shoutmon] from the battle area as this Digimon's digivolution card to reduce the play cost by 1 and allow cards from your trash for this DigiXros?",
                "バトルエリアの自分の「シャウトモン」を1体、このデジモンの進化元に置き、支払う登場コスト-1し、自分のトラッシュのカードもデジクロスで進化元に置けるようにする？",
                "將戰鬥區的我方 1 隻「咆哮獸」放置在此數碼寶貝的進化元，使耗費登場消耗值-1，並允許我方廢卡區的卡片透過數碼合體放置在進化元？",
                "将战斗区的我方 1 只“高吼兽”置于此数码宝贝的进化源中，使需支付的登场费用-1，并允许我方废弃区中的卡牌通过数码合体置于进化源中？",
        ),
        WOULD_PLAY_SOURCE: PromptRef (
            "Choose 1 of your [Shoutmon] in the battle area to place as this Digimon's digivolution card",
                "このデジモンの進化元に置く、バトルエリアの自分の「シャウトモン」を1体選ぶ",
                "選擇要放置在此數碼寶貝進化元的戰鬥區中我方 1 隻「咆哮獸」",
                "选择要置于此数码宝贝进化源中的战斗区中我方 1 只“高吼兽”",
        ),
    }
    bt13_001("BT13-001") {
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with 2000 DP or less to delete",
                "DP2000以下の相手のデジモンを1体選んで消滅させる",
                "選擇1隻DP值2000以下的對方數碼寶貝消滅",
                "选择1只DP不高于2000的对方数码宝贝消灭",
        ),
    }
    bt13_003("BT13-003") {
        GRANT_PICK: PromptRef (
            "Choose 1 of your Digimon to gain ＜Jamming＞ for the turn",
                "このターン、≪ジャミング≫を得る自分のデジモンを1体選ぶ",
                "選擇 1 隻我方數碼寶貝，這個回合獲得《干擾》",
                "选择 1 只我方数码宝贝，本回合获得《干扰》",
        ),
    }
    bt13_006("BT13-006") {
        PAY_GATE: PromptRef (
            "Trash 1 card from your hand to delete 1 of your opponent's level 3 Digimon?",
                "自分の手札を1枚破棄して、相手のLv.3のデジモンを1体消滅させる？",
                "廢除我方手牌 1 張，以消滅 1 隻對方的Lv.3 數碼寶貝？",
                "丢弃我方手牌 1 张，以消灭 1 只对方的Lv.3 数码宝贝？",
        ),
        TRASH_PICK: PromptRef (
            "Choose 1 card in your hand to trash",
                "破棄する自分の手札を1枚選ぶ",
                "選擇要廢除的我方 1 張手牌",
                "选择要丢弃的我方 1 张手牌",
        ),
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's level 3 Digimon to delete",
                "消滅させる相手のLv.3のデジモンを1体選ぶ",
                "選擇要消滅的 1 隻對方Lv.3 數碼寶貝",
                "选择要消灭的 1 只对方Lv.3 数码宝贝",
        ),
    }
    bt13_007("BT13-007") {
        REDUCE_GATE: PromptRef (
            "Reduce the play cost of this Digimon card with the [Royal Knight] trait (by 4 + 1 per King Drasil's digivolution card)?",
                "特徴に「ロイヤルナイツ」を持つこのデジモンカードの登場コストを減らす（4＋イグドラシル_7D6の進化元1枚につき1）？",
                "降低此擁有「皇家騎士」特徵的數碼寶貝卡的登場消耗值（4＋「世界樹＿7D6」每有1張進化元卡再降低1）？",
                "降低此拥有“皇家骑士”特征的数码宝贝卡牌的登场费用（4＋“世界树_7D6”每持有1张进化源再降低1）？",
        ),
    }
    bt13_008("BT13-008") {
        TREAT_PICK: PromptRef (
            "Choose 1 of your [Marcus Damon]s to also treat as a 3000 DP Digimon (that can't digivolve) for the turn",
                "ターン終了までDP3000の進化できないデジモンとしても扱う、自分の[大門大]を1体選ぶ",
                "選擇這個回合也被視為 DP值3000（無法進化）數碼寶貝的我方 1 隻「大門大」",
                "选择本回合也被视为 DP3000（无法进化）数码宝贝的我方 1 张“大门大”",
        ),
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with 3000 DP or less to delete",
                "DP3000以下の相手のデジモンを1体選んで消滅させる",
                "選擇 1 隻 DP值 3000 以下的對方數碼寶貝消滅",
                "选择 1 只 DP不高于 3000 的对方数码宝贝消灭",
        ),
        DELETE_GATE: PromptRef (
            "Delete 1 of your opponent's Digimon with 3000 DP or less?",
                "DP3000以下の相手のデジモンを1体消滅させる？",
                "消滅 1 隻 DP值 3000 以下的對方數碼寶貝？",
                "消灭 1 只 DP不高于 3000 的对方数码宝贝？",
        ),
    }
    bt13_009("BT13-009") {
        DIGIVOLVE_GATE: PromptRef (
            "Digivolve this Huckmon into [BaoHuckmon] in your hand without paying the cost?",
                "このハックモンを手札の[バオハックモン]にコストを支払わずに進化させる？",
                "讓此「哈克獸」不需耗費消耗值進化成手牌中的「刃王哈克獸」？",
                "让此“哈克兽”不支付费用进化成手牌中的「刃王哈克兽」？",
        ),
        TARGET_PICK: PromptRef (
            "Choose the [BaoHuckmon] in your hand to digivolve into",
                "進化先となる手札の[バオハックモン]を選ぶ",
                "選擇要進化成的手牌中的「刃王哈克獸」",
                "选择要进化成的手牌中的「刃王哈克兽」",
        ),
    }
    bt13_010("BT13-010") {
        RETURN_GATE: PromptRef (
            "Return 1 of your [Kristy Damon]s to the hand so this Digimon may digivolve into [Garudamon] in hand, ignoring digivolution requirements and without paying the cost?",
                "自分の「大門知香」1体を手札に戻し、このデジモンを手札の「ガルダモン」に進化条件を無視してコストを支払わずに進化できるようにする？",
                "將我方1隻「大門知香」放回手牌，使此數碼寶貝可無視進化條件、不需耗費消耗值進化成手牌中的「伽樓達獸」？",
                "将我方1张“大门知香”放回到手牌中，使此数码宝贝可以不支付费用、无视进化条件进化成手牌中的“伽楼达兽”？",
        ),
        RETURN_PICK: PromptRef (
            "Choose 1 of your [Kristy Damon]s to return to the hand",
                "手札に戻す自分の「大門知香」を1体選ぶ",
                "選擇我方1隻要放回手牌的「大門知香」",
                "选择我方1张要放回到手牌中的“大门知香”",
        ),
        TARGET_PICK: PromptRef (
            "Choose the [Garudamon] in your hand to digivolve into",
                "進化先となる手札の[ガルダモン]を選ぶ",
                "選擇要進化成的手牌中的「伽樓達獸」",
                "选择要进化成的手牌中的「伽楼达兽」",
        ),
    }
    bt13_011("BT13-011") {
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with 3000 DP or less to delete",
                "DP3000以下の相手のデジモンを1体選んで消滅させる",
                "選擇 1 隻 DP值 3000 以下的對方數碼寶貝消滅",
                "选择 1 只 DP不高于 3000 的对方数码宝贝消灭",
        ),
    }
    bt13_012("BT13-012") {
        SEARCH_GATE: PromptRef (
            "Play 1 red or yellow Tamer card from your security stack without paying the cost?",
                "自分のセキュリティの中の赤か黄のテイマーカードを1枚コストを支払わず登場させる？",
                "從我方安全區中不需耗費消耗值登場 1 張紅色或黃色馴獸師卡？",
                "从我方安防区中不支付费用登场 1 张红色或黄色驯兽师卡牌？",
        ),
        PLAY_PICK: PromptRef (
            "Choose 1 red or yellow Tamer card in your security stack to play without paying the cost",
                "自分のセキュリティからコストを支払わずに登場させる赤か黄のテイマーカードを1枚選ぶ",
                "選擇 1 張要從我方安全區不需耗費消耗值登場的紅色或黃色馴獸師卡",
                "选择 1 张要从我方安防区不支付费用登场的红色或黄色驯兽师卡牌",
        ),
        DELETE_GATE: PromptRef (
            "Delete 1 of your opponent's Digimon with 3000 DP or less?",
                "DP3000以下の相手のデジモンを1体消滅させる？",
                "消滅 1 隻DP值3000以下的對方數碼寶貝？",
                "消灭 1 只DP不高于3000的对方数码宝贝？",
        ),
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with 3000 DP or less to delete",
                "DP3000以下の相手のデジモンを1体選んで消滅させる",
                "選擇 1 隻DP值3000以下的對方數碼寶貝消滅",
                "选择 1 只DP不高于3000的对方数码宝贝消灭",
        ),
    }
    bt13_013("BT13-013") {
        DIGIVOLVE_GATE: PromptRef (
            "Digivolve this BaoHuckmon into [SaviorHuckmon] in your hand for its digivolution cost -2?",
                "このバオハックモンを手札の[セイバーハックモン]へ、進化コスト-2で進化させる？",
                "讓此「刃王哈克獸」以進化消耗值-2進化成手牌中的「救星哈克獸」？",
                "让此“刃王哈克兽”以进化费用 -2 进化成手牌中的「救星哈克兽」？",
        ),
        TARGET_PICK: PromptRef (
            "Choose the [SaviorHuckmon] in your hand to digivolve into",
                "進化先となる手札の[セイバーハックモン]を選ぶ",
                "選擇要進化成的手牌中的「救星哈克獸」",
                "选择要进化成的手牌中的「救星哈克兽」",
        ),
    }
    bt13_014("BT13-014") {
        PLAY_GATE: PromptRef (
            "Play 1 red Tamer (play cost 3 or less) from your hand without paying the cost?",
                "コストを支払わず、手札の登場コスト3以下の赤のテイマーを1枚登場させる？",
                "不需耗費消耗值，從手牌登場 1 張登場消耗值 3 以下的紅色馴獸師？",
                "不支付费用，从手牌登场 1 张登场费用不高于 3的红色驯兽师？",
        ),
        PLAY_PICK: PromptRef (
            "Choose the red Tamer (play cost 3 or less) to play for free",
                "コストを支払わず登場させる赤のテイマーを選ぶ",
                "選擇要不需耗費消耗值登場的紅色馴獸師",
                "选择要不支付费用登场的红色驯兽师",
        ),
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with 6000 DP or less to delete",
                "DP6000以下の相手のデジモンを1体選んで消滅させる",
                "選擇 1 隻 DP值 6000 以下的對方數碼寶貝消滅",
                "选择 1 只 DP不高于 6000 的对方数码宝贝消灭",
        ),
    }
    bt13_015("BT13-015") {
        PLAY_MARCUS_GATE: PromptRef (
            "Play 1 [Marcus Damon] from your hand without paying the cost?",
                "コストを支払わずに自分の手札の「大門大」を1枚登場させる？",
                "不需耗費消耗值，從我方手牌中登場 1 張「大門大」？",
                "不支付费用，从我方的手牌中登场 1 张“大门大”？",
        ),
        PLAY_MARCUS_PICK: PromptRef (
            "Choose the [Marcus Damon] in your hand to play without paying the cost",
                "コストを支払わずに登場させる自分の手札の「大門大」を選ぶ",
                "選擇要不需耗費消耗值登場的我方手牌中的「大門大」",
                "选择要不支付费用登场的我方手牌中的“大门大”",
        ),
        PLACE_SEC_PICK: PromptRef (
            "Choose 1 [Marcus Damon] in your trash to place face down on top of your security stack",
                "自分のセキュリティの一番上に裏向きで置く、自分のトラッシュの「大門大」を1枚選ぶ",
                "選擇我方廢卡區中 1 張要背面朝上放置在我方安全區上面的「大門大」",
                "选择我方废弃区中 1 张要正面朝下置于我方安防区最上方的“大门大”",
        ),
    }
    bt13_016("BT13-016") {
        DIGIVOLVE_GATE: PromptRef (
            "Digivolve this SaviorHuckmon into a Digimon card with [Jesmon] in its name in your hand for its digivolution cost -2?",
                "このセイバーハックモンを手札の名称に「ジエスモン」を含むデジモンカードへ、進化コスト-2で進化させる？",
                "讓此「救星哈克獸」以進化消耗值-2進化成手牌中名稱包含「傑斯獸」的數碼寶貝卡？",
                "让此“救星哈克兽”以进化费用-2进化成手牌中名称中包含“杰斯兽”的数码宝贝卡牌？",
        ),
        TARGET_PICK: PromptRef (
            "Choose the Digimon card with [Jesmon] in its name in your hand to digivolve into",
                "進化先となる、手札の名称に「ジエスモン」を含むデジモンカードを選ぶ",
                "選擇要進化成的手牌中名稱包含「傑斯獸」的數碼寶貝卡",
                "选择要进化成的手牌中名称中包含“杰斯兽”的数码宝贝卡牌",
        ),
        PLAY_GATE: PromptRef (
            "Play 1 Digimon card with [Sistermon] in its name from your hand or trash without paying the cost?",
                "自分の手札かトラッシュから、名称に「シスタモン」を含むデジモンカード1枚をコストを支払わずに登場させる？",
                "從我方手牌或廢卡區中，將1張名稱包含「修女獸」的數碼寶貝卡不需耗費消耗值登場？",
                "从我方手牌或废弃区中，不支付费用登场1张名称中包含“修女兽”的数码宝贝卡牌？",
        ),
        PLAY_PICK: PromptRef (
            "Choose the Digimon card with [Sistermon] in its name to play without paying the cost",
                "コストを支払わず登場させる、名称に「シスタモン」を含むデジモンカードを選ぶ",
                "選擇要不需耗費消耗值登場的名稱包含「修女獸」的數碼寶貝卡",
                "选择要不支付费用登场的名称中包含“修女兽”的数码宝贝卡牌",
        ),
    }
    bt13_017("BT13-017") {
        DELETE_PICK: PromptRef (
            "Choose any number of your opponent's Digimon to delete (total DP up to the cap)",
                "DP合計が上限以下になるよう、消滅させる相手のデジモンを好きな数選ぶ",
                "選擇任意數量對方數碼寶貝消滅（DP值合計在上限以下）",
                "选择任意数量对方数码宝贝消灭（DP合计不高于上限）",
        ),
    }
    bt13_018("BT13-018") {
        TREAT_PICK: PromptRef (
            "Choose 1 of your [Marcus Damon]s to also treat as a 3000 DP Digimon that can't digivolve and gains ＜Blocker＞ until the end of your opponent's next turn",
                "次の相手のターン終了までデジモン・DP3000としても扱い、進化できず、≪ブロッカー≫を得る自分の「大門大」を1体選ぶ",
                "選擇我方 1 隻「大門大」，在下一個對方回合結束前也視為數碼寶貝・DP3000，無法進化並獲得《格擋》",
                "选择我方 1 张“大门大”，直到下个对方的回合结束为止也视为数码宝贝·DP3000，无法进化并获得《阻挡者》效果",
        ),
        MINUS_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to get -6000 DP for the turn",
                "このターンの間、DP-6000する相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝，這個回合DP值-6000",
                "选择 1 只对方数码宝贝，本回合DP-6000",
        ),
    }
    bt13_019("BT13-019") {
        PLAY_GATE: PromptRef (
            "Play 1 Digimon card without paying the cost (with [Sistermon] in its name from your trash, or with the [Royal Knight] trait from your breeding Digimon's digivolution cards; except [Omnimon] or [Gankoomon])?",
                "コストを支払わずデジモンカード1枚を登場させる（自分のトラッシュの名称に「シスタモン」を含むカード、または育成エリアの自分のデジモンの進化元の特徴に「ロイヤルナイツ」を持つカード。「オメガモン」と「ガンクゥモン」を除く）？",
                "不需耗費消耗值登場1張數碼寶貝卡（我方廢卡區中名稱包含「修女獸」的卡片，或我方育成區數碼寶貝進化元中擁有「皇家騎士」特徵的卡片。「奧米加獸」和「頑固獸」除外）？",
                "不支付费用登场1张数码宝贝卡牌（我方废弃区中名称中包含“修女兽”的卡牌，或我方养成区数码宝贝进化源中拥有“皇家骑士”特征的卡牌。“奥米加兽”和“顽固兽”除外）？",
        ),
        PLAY_PICK: PromptRef (
            "Choose the Digimon card to play without paying the cost",
                "コストを支払わず登場させるデジモンカードを選ぶ",
                "選擇要不需耗費消耗值登場的數碼寶貝卡",
                "选择要不支付费用登场的数码宝贝卡牌",
        ),
    }
    bt13_020("BT13-020") {
        PLAY_GATE: PromptRef (
            "Play 1 [Marcus Damon] from your hand without paying the cost (also treated as a 12000 DP ＜Rush＞ Digimon that can't digivolve for the turn)?",
                "手札の[大門大]を1枚コストを支払わず登場させる（このターンの間、DP12000の進化できない≪速攻≫デジモンとしても扱う）？",
                "不需耗費消耗值從手牌登場 1 張「大門大」（這個回合也視為 DP值12000 且無法進化、獲得《速攻》的數碼寶貝）？",
                "不支付费用从手牌登场 1 张“大门大”（本回合也视为 DP12000 且无法进化、获得《速攻》的数码宝贝）？",
        ),
        PLAY_PICK: PromptRef (
            "Choose the [Marcus Damon] to play from your hand for free",
                "コストを支払わず登場させる手札の[大門大]を選ぶ",
                "選擇要不需耗費消耗值從手牌登場的「大門大」",
                "选择要不支付费用从手牌登场的“大门大”",
        ),
    }
    bt13_023("BT13-023") {
        TRASH_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to trash its bottom digivolution card",
                "進化元の一番下を破棄する相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝，廢除其最下面進化元",
                "选择 1 只对方数码宝贝，丢弃其最下方进化源",
        ),
    }
    bt13_025("BT13-025") {
        PLAY_GATE: PromptRef (
            "Play 1 [Thomas H. Norstein] from your hand without paying the cost?",
                "手札の[トーマ・H・ノルシュタイン]を1枚コストを支払わず登場させる？",
                "從我方手牌中，將1張「托馬・H・諾史丁」不需耗費消耗值登場？",
                "从我方手牌中，不支付费用登场1张“托马・H・诺尔修坦”？",
        ),
    }
    bt13_026("BT13-026") {
        TRASH_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to trash its bottom digivolution card",
                "進化元の一番下を破棄する相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝，廢除其最下面進化元",
                "选择 1 只对方数码宝贝，丢弃其最下方进化源",
        ),
    }
    bt13_027("BT13-027") {
        PLAY_GATE: PromptRef (
            "Play 1 level 4 or lower Digimon card from this Digimon's digivolution cards without paying the cost?",
                "このデジモンの進化元からLv.4以下のデジモンカードを1枚コストを支払わずに登場させる？",
                "從此數碼寶貝的進化元中，不需耗費消耗值登場 1 張Lv.4以下的數碼寶貝卡？",
                "从此数码宝贝的进化源中，不支付费用登场 1 张等级不高于Lv.4的数码宝贝卡牌？",
        ),
        PLAY_PICK: PromptRef (
            "Choose the level 4 or lower Digimon card in this Digimon's digivolution cards to play without paying the cost",
                "コストを支払わずに登場させる、このデジモンの進化元のLv.4以下のデジモンカードを選ぶ",
                "選擇要不需耗費消耗值登場的此數碼寶貝進化元中Lv.4以下的數碼寶貝卡",
                "选择要不支付费用登场的此数码宝贝进化源中等级不高于Lv.4的数码宝贝卡牌",
        ),
    }
    bt13_028("BT13-028") {
        PLACE_GATE: PromptRef (
            "Place 1 [TeslaJellymon] from your hand under 1 of your [Jellymon] as its bottom digivolution card and digivolve it into this Thetismon for a digivolution cost of 3, ignoring digivolution requirements?",
                "自分の手札の「テスラジェリーモン」1枚を自分の「ジェリーモン」1体の進化元の下に置き、このテティスモンへ進化条件を無視して進化コスト3で進化させる？",
                "將我方手牌中的1張「特斯拉海蜇獸」放置在我方1隻「海蜇獸」的進化元下面，並無視進化條件，以進化消耗值3進化成此「忒提斯獸」？",
                "将我方手牌中的1张“特斯拉洁莉兽”置于我方1只“洁莉兽”的进化源最下方，并无视进化条件，支付3进化费用进化成此“忒提丝兽”？",
        ),
        PLACE_TESLA_PICK: PromptRef (
            "Choose the [TeslaJellymon] from your hand to place under 1 of your [Jellymon] as its bottom digivolution card",
                "自分の「ジェリーモン」の進化元の下に置く、手札の「テスラジェリーモン」を1枚選ぶ",
                "選擇要放置在我方「海蜇獸」進化元下面的我方手牌「特斯拉海蜇獸」",
                "选择要置于我方“洁莉兽”进化源最下方的我方手牌“特斯拉洁莉兽”",
        ),
        HOST_PICK: PromptRef (
            "Choose your [Jellymon] to digivolve into this Thetismon",
                "このテティスモンへ進化させる自分の[ジェリーモン]を選ぶ",
                "選擇要進化成此「忒提斯獸」的我方「海蜇獸」",
                "选择要进化成此“忒提丝兽”的我方“洁莉兽”",
        ),
        RETURN_GATE: PromptRef (
            "Return 3 cards with [Jellymon] in their text from your trash to the bottom of your deck to unsuspend this Digimon?",
                "自分のトラッシュの「ジェリーモン」の記述があるカード3枚をデッキの下に戻して、このデジモンをアクティブにする？",
                "將我方廢卡區3張有記載「海蜇獸」的卡片放回卡組下面，使此數碼寶貝置為活動狀態？",
                "将我方废弃区3张记述有“洁莉兽”的卡牌放回到卡组最下方，使此数码宝贝转换为活跃状态？",
        ),
        RETURN_PICK: PromptRef (
            "Choose 3 cards with [Jellymon] in their text in your trash to return to the bottom of your deck",
                "デッキの下に戻す、自分のトラッシュの「ジェリーモン」の記述があるカードを3枚選ぶ",
                "選擇我方廢卡區3張有記載「海蜇獸」的卡片放回卡組下面",
                "选择我方废弃区3张记述有“洁莉兽”的卡牌放回到卡组最下方",
        ),
    }
    bt13_030("BT13-030") {
        TRASH_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to trash its top 2 digivolution cards for each of your Digimon with the [Royal Knight] trait and each of your blue Tamers",
                "特徴に「ロイヤルナイツ」を持つ自分のデジモンか青の自分のテイマー1体ごとに、進化元を上から2枚破棄する相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝，我方每有1隻擁有「皇家騎士」特徵的數碼寶貝或藍色馴獸師，從最上面廢除其進化元卡2張",
                "选择 1 只对方数码宝贝，我方场上每存在1只拥有“皇家骑士”特征的数码宝贝或1张蓝色驯兽师，丢弃其最上方的2张进化源",
        ),
        RETURN_GATE: PromptRef (
            "Return 1 of your opponent's Digimon with no digivolution cards to the hand?",
                "進化元のない相手のデジモンを1体手札に戻す？",
                "將 1 隻沒有進化元的對方數碼寶貝放回手牌？",
                "将 1 只没有进化源的对方数码宝贝放回到其手牌中？",
        ),
        RETURN_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with no digivolution cards to return to the hand",
                "手札に戻す、進化元のない相手のデジモンを1体選ぶ",
                "選擇 1 隻要放回手牌、沒有進化元的對方數碼寶貝",
                "选择 1 只要放回到其手牌中、没有进化源的对方数码宝贝",
        ),
    }
    bt13_031("BT13-031") {
        RETURN_PICK: PromptRef (
            "Choose 1 of your opponent's Tamers to return to the hand",
                "手札に戻す相手のテイマーを1体選ぶ",
                "選擇1隻要放回手牌的對方馴獸師",
                "选择1张要放回到其手牌中的对方驯兽师",
        ),
        PLAY_GATE: PromptRef (
            "Play 1 [Thomas H. Norstein] from your hand without paying the cost?",
                "手札の[トーマ・H・ノルシュタイン]を1枚コストを支払わず登場させる？",
                "從我方手牌中，將1張「托馬・H・諾史丁」不需耗費消耗值登場？",
                "从我方手牌中，不支付费用登场1张“托马・H・诺尔修坦”？",
        ),
    }
    bt13_032("BT13-032") {
        PLAY_GATE: PromptRef (
            "Play 1 level 5 or lower Digimon card from this Digimon's digivolution cards without paying the cost?",
                "このデジモンの進化元からLv.5以下のデジモンカードを1枚コストを支払わず登場させる？",
                "從此數碼寶貝的進化元中，不需耗費消耗值登場 1 張Lv.5 以下的數碼寶貝卡？",
                "从此数码宝贝的进化源中，不支付费用登场 1 张等级不高于 Lv.5 的数码宝贝卡牌？",
        ),
        PLAY_PICK: PromptRef (
            "Choose the level 5 or lower digivolution card to play as a new Digimon for free",
                "新しいデジモンとしてコストを支払わず登場させるLv.5以下の進化元を選ぶ",
                "選擇要不需耗費消耗值登場為新數碼寶貝的Lv.5 以下進化元",
                "选择要不支付费用登场为新数码宝贝的等级不高于 Lv.5 的进化源",
        ),
    }
