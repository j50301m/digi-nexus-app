    bt23_088("BT23-088") {
        TRASH_GATE: PromptRef (
            "Trash 1 card with the [Undead], [Dark Animal] or [CS] trait from your hand to gain 1 memory?",
                "手札から特徴に[アンデッド型]/[魔獣型]/[CS]を持つカードを1枚破棄して、メモリー+1する？",
                "從手牌廢除 1張擁有「不死型」/「魔獸型」/「CS」特徵的卡片，使記憶體 +1？",
                "从手牌丢弃 1张拥有“不死型”/“魔兽型”/“CS”特征的卡牌，并使内存值+1？",
        ),
        TRASH_PICK: PromptRef (
            "Choose the card with the [Undead], [Dark Animal] or [CS] trait to trash from your hand",
                "手札から破棄する特徴に[アンデッド型]/[魔獣型]/[CS]を持つカードを選ぶ",
                "選擇要從手牌廢除的擁有「不死型」/「魔獸型」/「CS」特徵的卡片",
                "选择要从手牌丢弃的拥有“不死型”/“魔兽型”/“CS”特征的卡牌",
        ),
        DELETE_GATE: PromptRef (
            "Delete this Tamer so 1 of your Digimon may digivolve into a level 5 or lower Digimon card with the [Undead] or [Dark Animal] trait in the trash without paying the cost?",
                "このテイマーを消滅させ、自分のデジモン1体をトラッシュの特徴に[アンデッド型]/[魔獣型]を持つLv.5以下のデジモンカードにコストを支払わず進化できる？",
                "消滅此馴獸師，使我方 1 隻數碼寶貝可不需耗費消耗值進化成廢卡區中 擁有「不死型」/「魔獸型」特徵Lv.5以下的數碼寶貝卡？",
                "消灭此驯兽师，使我方 1 只数码宝贝可以不支付费用进化成废弃区中 拥有“不死型”/“魔兽型”特征且等级不高于Lv.5的数码宝贝卡牌？",
        ),
        INTO_PICK: PromptRef (
            "Choose the level 5 or lower Digimon card with the [Undead] or [Dark Animal] trait in your trash to digivolve into",
                "進化先となる、トラッシュの特徴に[アンデッド型]/[魔獣型]を持つLv.5以下のデジモンカードを選ぶ",
                "選擇要進化成的、廢卡區中 擁有「不死型」/「魔獸型」特徵Lv.5以下的數碼寶貝卡",
                "选择要进化成的、废弃区中 拥有“不死型”/“魔兽型”特征且等级不高于Lv.5的数码宝贝卡牌",
        ),
        SOURCE_PICK: PromptRef (
            "Choose 1 of your Digimon to digivolve",
                "進化させる自分のデジモンを1体選ぶ",
                "選擇要進化的我方數碼寶貝 1 隻",
                "选择要进化的我方数码宝贝 1 只",
        ),
    }
    bt23_089("BT23-089") {
        PREVENT_GATE: PromptRef (
            "Suspend this Tamer and trash 2 same-level digivolution cards from 1 of your Digimon with the [CS] trait so your Digimon with the [CS] trait don't leave the battle area?",
                "このテイマーをレストさせ、特徴に「CS」を持つ自分のデジモン1体の進化元からLv.の同じカード2枚を破棄することで、特徴に「CS」を持つ自分のデジモンをバトルエリアから離れなくする？",
                "使此馴獸師休息，並從我方 1 隻擁有「CS」特徵的數碼寶貝進化元中，廢除 2 張相同 Lv. 的卡片，使我方擁有「CS」特徵的數碼寶貝不離開戰鬥區？",
                "将此驯兽师转换为休息状态，并从我方 1 只拥有“CS”特征的数码宝贝进化源中，丢弃 2 张 Lv.数值相同的卡牌，使我方拥有“CS”特征的数码宝贝不会离开战斗区？",
        ),
        HOST_PICK: PromptRef (
            "Choose 1 of your Digimon with the [CS] trait to trash 2 same-level cards from its digivolution cards",
                "進化元からLv.の同じカード2枚を破棄する、特徴に「CS」を持つ自分のデジモン1体を選ぶ",
                "選擇我方 1 隻擁有「CS」特徵的數碼寶貝，從其進化元中廢除 2 張相同 Lv. 的卡片",
                "选择我方 1 只拥有“CS”特征的数码宝贝，从其进化源中丢弃 2 张 Lv.数值相同的卡牌",
        ),
        LEVEL_PICK: PromptRef (
            "Choose the level to trash",
                "破棄するカードのLv.を選ぶ",
                "選擇要廢除的卡片的 Lv.",
                "选择要丢弃的卡牌的 Lv.数值",
        ),
        PAIR_PICK: PromptRef (
            "Choose 2 same-level digivolution cards to trash",
                "破棄する同じLv.の進化元2枚を選ぶ",
                "選擇要廢除的 2 張相同 Lv. 的進化元卡",
                "选择要丢弃的 2 张 Lv.数值相同的进化源",
        ),
    }
    bt23_090("BT23-090") {
        COST_GATE: PromptRef (
            "Suspend this Tamer and return 1 of your Digimon with the [Hudie] trait to the hand to optionally play 1 Tamer card with the [CS] trait from your hand without paying the cost?",
                "このテイマーをレストさせ、特徴に「フーディエ」を持つ自分のデジモン1体を手札に戻して、自分の手札から特徴に「CS」を持つテイマーカード1枚をコストを支払わずに登場させてもよい？",
                "使此馴獸師休息並將我方1隻擁有「蝴蝶」特徵的數碼寶貝放回手牌，可從我方手牌中將1張擁有「CS」特徵的馴獸師卡不需耗費消耗值登場？",
                "将此驯兽师转换为休息状态，然后将我方1只拥有“Hudie”特征的数码宝贝放回到手牌中，并可以从我方的手牌中不支付费用登场1张拥有“CS”特征的驯兽师卡牌？",
        ),
        HUDIE_PICK: PromptRef (
            "Choose 1 of your [Hudie] trait Digimon to return to the hand",
                "手札に戻す、特徴に「フーディエ」を持つ自分のデジモン1体を選ぶ",
                "選擇要放回手牌的我方1隻擁有「蝴蝶」特徵的數碼寶貝",
                "选择要放回到手牌中的我方1只拥有“Hudie”特征的数码宝贝",
        ),
        TAMER_PICK: PromptRef (
            "Choose 1 Tamer card with the [CS] trait in your hand to play without paying the cost",
                "コストを支払わずに登場させる、手札の特徴に「CS」を持つテイマーカード1枚を選ぶ",
                "從我方手牌中選擇要不需耗費消耗值登場的1張擁有「CS」特徵的馴獸師卡",
                "从我方的手牌中选择要不支付费用登场的1张拥有“CS”特征的驯兽师卡牌",
        ),
    }
    bt23_091("BT23-091") {
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's lowest-DP Digimon to delete",
                "消滅させる相手の最もDPが低いデジモンを1体選ぶ",
                "選擇要消滅的 1 隻對方 DP值最低的數碼寶貝",
                "选择要消灭的 1 只对方 DP 最低的数码宝贝",
        ),
        DELAY_GATE: PromptRef (
            "Trash [Wolkenapalm] to delete 1 of your opponent's lowest-DP Digimon?",
                "「ヴォルケナパーム」を破棄して、最もDPの低い相手のデジモンを1体消滅させる？",
                "廢除「火山之掌」，消滅 1 隻對方 DP值最低的數碼寶貝？",
                "丢弃“云雾汽油弹”，消灭 1 只对方 DP 最低的数码宝贝？",
        ),
    }
    bt23_092("BT23-092") {
        DIGIMON_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to prevent from suspending",
                "レストできなくする相手のデジモンを1体選ぶ",
                "選擇對方 1 隻數碼寶貝，使其無法休息",
                "选择对方 1 只数码宝贝，使其无法转换为休息状态",
        ),
        TAMER_PICK: PromptRef (
            "Choose 1 of your opponent's Tamers to prevent from suspending",
                "レストできなくする相手のテイマーを1体選ぶ",
                "選擇對方 1 隻馴獸師，使其無法休息",
                "选择对方 1 张驯兽师，使其无法转换为休息状态",
        ),
        DELAY_GATE: PromptRef (
            "Trash [Ice Archery]? Until your opponent's turn ends, 1 of their Digimon and 1 of their Tamers can't suspend",
                "「アイスアーチェリー」を破棄する？相手のターン終了まで、相手のデジモンとテイマー1体ずつはレストできない",
                "廢除「寒冰弩箭」？直到對方回合結束，對方的數碼寶貝和馴獸師各 1 隻無法休息",
                "丢弃“寒冰之矢”？直到对方的回合结束为止，对方的 1 只数码宝贝和 1 张驯兽师无法转换为休息状态",
        ),
    }
    bt23_093("BT23-093") {
        DELAY_GATE: PromptRef (
            "Trash [Big Bang Punch!] to optionally link 1 Digimon card with the [Appmon] trait from your hand to 1 of your Digimon that suspended without paying the cost?",
                "「ドッカンパンチ！」を破棄して、自分の手札から特徴に「アプモン」を持つデジモンカード1枚を、そのレストしたデジモン1体にコストを支払わずにリンクさせてもよい？",
                "廢除「砰擊拳頭！」，可從我方手牌中將1張擁有「APP獸」特徵的數碼寶貝卡不需耗費消耗值與其中1隻在這次休息的數碼寶貝連線？",
                "丢弃“多卡拳!”，可以从我方的手牌中，不支付费用将1张拥有“应用兽”特征的数码宝贝卡牌与其中1只本次转换为休息状态的数码宝贝链接？",
        ),
        HOST_PICK: PromptRef (
            "Choose 1 of your Digimon with the [Appmon] trait that suspended to link a card to",
                "レストした、特徴に「アプモン」を持つ自分のデジモン1体を選び、リンクする。",
                "選擇這次休息的我方1隻擁有「APP獸」特徵的數碼寶貝作為連線對象。",
                "选择本次转换为休息状态的我方1只拥有“应用兽”特征的数码宝贝作为链接对象。",
        ),
        LINK_PICK: PromptRef (
            "Choose 1 Digimon card with the [Appmon] trait in your hand to link to that Digimon without paying the cost",
                "そのデジモンにコストを支払わずにリンクする、手札の特徴に「アプモン」を持つデジモンカード1枚を選ぶ",
                "從我方手牌中選擇要不需耗費消耗值與該數碼寶貝連線的1張擁有「APP獸」特徵的數碼寶貝卡",
                "从我方的手牌中选择要不支付费用与该数码宝贝链接的1张拥有“应用兽”特征的数码宝贝卡牌",
        ),
    }
    bt23_094("BT23-094") {
        TARGET_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon: ＜Security A. -1＞ and it can't activate [When Digivolving] or [When Attacking] effects",
                "≪Sアタック-1≫を与え、【進化時】/【アタック時】効果を発揮できなくする相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝：給予《S攻擊-1》，且其【進化時】/【攻擊時】效果無法發揮",
                "选择 1 只对方数码宝贝：给予《安防攻击-1》，且其不发动【进化时】/【攻击时】效果",
        ),
        DELAY_GATE: PromptRef (
            "Trash [Nanomachine Break]? Until your opponent's turn ends, give 1 of their Digimon ＜Security A. -1＞ and it can't activate [When Digivolving]/[When Attacking] effects",
                "「ナノマシンブレイク」を破棄する？相手のターン終了まで、相手のデジモン1体に≪Sアタック-1≫を与え、【進化時】/【アタック時】効果は発揮しない",
                "廢除「奈米機械破壞」？直到對方回合結束，給予 1 隻對方數碼寶貝《S攻擊-1》，且其【進化時】/【攻擊時】效果無法發揮",
                "丢弃「纳米机械破坏」？直到对方的回合结束，给予 1 只对方数码宝贝《安防攻击-1》，且其不发动【进化时】/【攻击时】效果",
        ),
    }
    bt23_095("BT23-095") {
        RETURN_PICK: PromptRef (
            "Choose 1 of your opponent's suspended Digimon to return to the bottom of the deck",
                "デッキの下に戻すレスト状態の相手のデジモンを1体選ぶ",
                "選擇要放回卡組下面的 1 隻休息狀態的對方數碼寶貝",
                "选择要放回到其卡组最下方的对方 1 只休息状态的数码宝贝",
        ),
        DELAY_GATE: PromptRef (
            "Trash [Crescent Leaf] to return 1 of your opponent's suspended Digimon to the bottom of the deck?",
                "「クレセントリーフ」を破棄して、レスト状態の相手のデジモン1体をデッキの下に戻す？",
                "廢除「新月之葉」，將 1 隻休息狀態的對方數碼寶貝放回卡組下面？",
                "丢弃“新月之叶”，将对方 1 只休息状态的数码宝贝放回到其卡组最下方？",
        ),
    }
    bt23_096("BT23-096") {
        DEDIGIVOLVE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to ＜De-Digivolve 4＞",
                "≪退化4≫する相手のデジモンを1体選ぶ",
                "選擇要《退化4》的 1 隻對方數碼寶貝",
                "选择要《退化4》的 1 只对方数码宝贝",
        ),
        DELAY_GATE: PromptRef (
            "Trash [Comet Hammer] to ＜De-Digivolve 4＞ 1 of your opponent's Digimon?",
                "「コメットハンマー」を破棄して、相手のデジモン1体を≪退化4≫する？",
                "廢除「彗星之錘」，將 1 隻對方數碼寶貝《退化4》？",
                "丢弃「彗星重锤」，将 1 只对方数码宝贝《退化4》？",
        ),
    }
    bt23_097("BT23-097") {
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with a level at or above your hand count to delete",
                "消滅させる自分の手札枚数以上のLv.の相手のデジモンを1体選ぶ",
                "選擇要消滅的 1 隻 Lv. 在我方手牌張數以上的對方數碼寶貝",
                "选择要消灭的 1 只 Lv. 数值为我方手牌张数或更高的对方数码宝贝",
        ),
        TRASH_GATE: PromptRef (
            "Return [Seventh Penetration] from your trash to the deck bottom to activate its [Main] effect?",
                "トラッシュの「セブンス・ペネトレート」をデッキの下に戻し、【メイン】効果を発揮する？",
                "將廢卡區的「第七穿透」放回卡組下面，發揮其【主要】效果？",
                "将废弃区的“七之穿透”放回到卡组最下方，并发动其【主要】效果？",
        ),
    }
    bt23_098("BT23-098") {
        PLAY_GATE: PromptRef (
            "Play 1 [Ghostmon] or [Violet Inboots] from your hand or trash without paying the cost?",
                "自分の手札かトラッシュから、「ゴースモン」か「ヴァイオレット・インブーツ」1枚をコストを支払わずに登場させる？",
                "從我方手牌或廢卡區中，不需耗費消耗值登場 1 張「幽靈獸」或「紫靴」？",
                "从我方手牌或废弃区中，不支付费用登场 1 张“幽灵兽”或“薇奥莱特·因卜兹”？",
        ),
        DELAY_GATE: PromptRef (
            "Trash [Unique Emblem: Soul Banquet] to allow 1 of your Digimon with the [Ghost] trait to digivolve into a Digimon card with both the [Ghost] and [LIBERATOR] traits in your hand with the digivolution cost reduced by 3?",
                "「ユニークエンブレム：霊魂の饗宴」を破棄して、特徴に「ゴースト型」を持つ自分のデジモン1体を手札の特徴に「ゴースト型」と「リベレイター」を持つデジモンカードに支払う進化コスト-3で進化できる？",
                "廢除「專屬徽章：靈魂的饗宴」，使我方 1 隻擁有「幽靈型」特徵的數碼寶貝可以耗費進化消耗值-3進化成我方手牌中擁有「幽靈型」和「界放者」特徵的數碼寶貝卡？",
                "丢弃“专属徽章:灵魂的飨宴”，使我方 1 只拥有“幽灵型”特征的数码宝贝可以以需支付的进化费用-3进化成我方手牌中拥有“幽灵型”和“界放者”特征的数码宝贝卡牌？",
        ),
        DELAY_TARGET: PromptRef (
            "Choose 1 Digimon card with both the [Ghost] and [LIBERATOR] traits from your hand to digivolve into",
                "手札から、進化先となる特徴に「ゴースト型」と「リベレイター」を持つデジモンカード1枚を選ぶ",
                "從我方手牌中，選擇要進化成的 1 張擁有「幽靈型」和「界放者」特徵的數碼寶貝卡",
                "从我方手牌中，选择要进化成的 1 张拥有“幽灵型”和“界放者”特征的数码宝贝卡牌",
        ),
        DELAY_SOURCE: PromptRef (
            "Choose 1 of your Digimon with the [Ghost] trait to digivolve",
                "進化させる、特徴に「ゴースト型」を持つ自分のデジモン1体を選ぶ",
                "選擇要進化的我方 1 隻擁有「幽靈型」特徵的數碼寶貝",
                "选择要进化的我方 1 只拥有“幽灵型”特征的数码宝贝",
        ),
    }
    bt23_099("BT23-099") {
        DELAY_GATE: PromptRef (
            "Trash [The Sistermon Sisters Training Gym] to play 1 card with [Sistermon] in its name from your hand or trash without paying the cost?",
                "「シスタモン姉妹のトレーニングジム」を破棄して、自分の手札かトラッシュから名称に「シスタモン」を含むカード1枚をコストを支払わずに登場させてもよい？",
                "廢除「修女獸姊妹的訓練館」，可從我方手牌或廢卡區中將1張名稱包含「修女獸」的卡片不需耗費消耗值登場？",
                "丢弃“修女兽姊妹的训练健身房”，可以从我方的手牌或废弃区中不支付费用登场1张名称中包含“修女兽”的卡牌？",
        ),
        SEC_GATE: PromptRef (
            "Play 1 card with [Sistermon] in its name from your hand or trash without paying the cost?",
                "自分の手札かトラッシュから名称に「シスタモン」を含むカード1枚をコストを支払わずに登場させる？",
                "從我方手牌或廢卡區中將1張名稱包含「修女獸」的卡片不需耗費消耗值登場？",
                "从我方的手牌或废弃区中不支付费用登场1张名称中包含“修女兽”的卡牌？",
        ),
    }
    bt23_100("BT23-100") {
        DELAY_TRASH_GATE: PromptRef (
            "Trash [Hudie Net Café] to activate its ＜Delay＞ (play 1 Tamer card with the [CS] trait from your hand without paying the cost)?",
                "「ネットカフェ・フーディエ」を破棄して、≪ディレイ≫を発揮する（手札から特徴に「CS」を持つテイマーカードを1枚コストを支払わず登場）？",
                "廢除「網咖・蝴蝶」，發揮其《延遲》（從我方手牌不需耗費消耗值登場 1 張擁有「CS」特徵的馴獸師卡）？",
                "丢弃“网咖・Hudie”，发动其《延迟》（从我方的手牌不支付费用登场 1 张拥有“CS”特征的驯兽师卡牌）？",
        ),
        SEC_GATE: PromptRef (
            "Play 1 level 3 Digimon card with the [CS] trait from your hand or trash without paying the cost?",
                "手札かトラッシュから特徴に「CS」を持つLv.3のデジモンカードを1枚コストを支払わず登場させる？",
                "從手牌或廢卡區不需耗費消耗值登場 1 張擁有「CS」特徵的 Lv.3 數碼寶貝卡？",
                "从手牌或废弃区不支付费用登场 1 张拥有“CS”特征的 Lv.3 数码宝贝卡牌？",
        ),
    }
    bt23_101("BT23-101") {
        PLAY_PICK: PromptRef (
            "Choose 1 play cost 5 or lower card with the [CS] trait from your hand to play without paying the cost",
                "自分の手札から、コストを支払わずに登場させる特徴に「CS」を持つ登場コスト5以下のカード1枚を選ぶ",
                "從我方手牌中，選擇要不需耗費消耗值登場的 1 張擁有「CS」特徵且登場消耗值 5 以下的卡片",
                "从我方手牌中，选择要不支付费用登场的 1 张拥有“CS”特征且登场费用不高于 5 的卡牌",
        ),
        DEBUFF_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to get -3000 DP for the turn for each of your Digimon with the [Hudie] trait",
                "ターン終了まで、特徴に「フーディエ」を持つ自分のデジモン1体ごとにDP-3000する相手のデジモン1体を選ぶ",
                "選擇對方 1 隻數碼寶貝，這個回合我方每有 1 隻擁有「蝴蝶」特徵的數碼寶貝，該數碼寶貝 DP值-3000",
                "选择对方 1 只数码宝贝，本回合我方每有 1 只拥有“Hudie”特征的数码宝贝，该数码宝贝 DP-3000",
        ),
        RETURN_GATE: PromptRef (
            "Return 1 of your [CS] trait Tamers to the hand to activate 1 of this Digimon's [On Play] effects?",
                "特徴に「CS」を持つ自分のテイマーを1体手札に戻し、このデジモンの【登場時】効果を1つ発揮する？",
                "將 1 隻擁有「CS」特徵的我方馴獸師放回手牌，發揮此數碼寶貝 1 項【登場時】效果？",
                "将 1 张拥有“CS”特征的我方驯兽师放回到手牌中，并发动此数码宝贝的 1 个【登场时】效果？",
        ),
        RETURN_PICK: PromptRef (
            "Choose 1 of your [CS] trait Tamers to return to the hand",
                "手札に戻す特徴に「CS」を持つ自分のテイマーを1体選ぶ",
                "選擇要放回手牌的 1 隻擁有「CS」特徵的我方馴獸師",
                "选择要放回到手牌的 1 张拥有“CS”特征的我方驯兽师",
        ),
    }
    bt23_102("BT23-102") {
        PLACE_GATE: PromptRef (
            "Place 1 Digimon face down as the bottom card of its owner's security stack?",
                "デジモン1体を持ち主のセキュリティの下に裏向きで置く？",
                "將1隻數碼寶貝背面朝上放置在其持有者的安全區下面？",
                "将1只数码宝贝正面朝下置于其持有者的安防区最下方？",
        ),
        PLACE_PICK: PromptRef (
            "Choose 1 Digimon (either player's) to place face down as the bottom card of its owner's security stack",
                "持ち主のセキュリティの下に裏向きで置くデジモン1体を選ぶ（お互いのデジモンから）",
                "選擇要背面朝上放置在其持有者的安全區下面的1隻數碼寶貝（雙方皆可）",
                "选择要正面朝下置于其持有者的安防区最下方的1只数码宝贝（双方皆可）",
        ),
    }
    bt24_001("BT24-001") {
        DELETE_GATE: PromptRef (
            "Delete 1 of your opponent's Digimon with 3000 DP or less?",
                "DP3000以下の相手のデジモン1体を消滅させる？",
                "消滅 1 隻 DP值3000以下的對方數碼寶貝？",
                "消灭 1 只 DP 不高于 3000 的对方数码宝贝？",
        ),
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with 3000 DP or less to delete",
                "消滅させるDP3000以下の相手のデジモンを1体選ぶ",
                "選擇要消滅的 DP值3000以下對方數碼寶貝 1 隻",
                "选择要消灭的 DP 不高于 3000 的对方数码宝贝 1 只",
        ),
    }
    bt24_002("BT24-002") {
        PAY_GATE: PromptRef (
            "Pay 1 cost to unsuspend this Digimon if it is blue and has the [TS] trait?",
                "1コスト支払うことで、このデジモンが青で特徴に「TS」を持つなら、アクティブにする？",
                "耗費消耗值 1，若此數碼寶貝為藍色且擁有「TS」特徵，將其置為活動狀態？",
                "支付 1 费用，若此数码宝贝颜色为蓝色且拥有“TS”特征，将其转换为活跃状态？",
        ),
    }
    bt24_003("BT24-003") {
        DIGIVOLVE_GATE: PromptRef (
            "Digivolve this Digimon into a [Shaman] trait Digimon card in your hand (digivolution cost −1)?",
                "このデジモンを手札の特徴に「神人型」を持つデジモンカードに支払う進化コスト-1で進化させる？",
                "以進化消耗值 -1 使此數碼寶貝進化成手牌中擁有「神人型」特徵的數碼寶貝卡？",
                "以需支付的进化费用 -1 将此数码宝贝进化成手牌中拥有“神人型”特征的数码宝贝卡牌？",
        ),
        DIGIVOLVE_PICK: PromptRef (
            "Choose the [Shaman] trait Digimon card in your hand to digivolve into",
                "進化先の手札の特徴に「神人型」を持つデジモンカードを選ぶ",
                "選擇要進化成的手牌中擁有「神人型」特徵的數碼寶貝卡",
                "选择要进化成的手牌中拥有“神人型”特征的数码宝贝卡牌",
        ),
    }
    bt24_007("BT24-007") {
        PLAY_GATE: PromptRef (
            "Play 1 of the just-trashed level 4 or higher Digimon cards with the [Demon] or [Titan] trait with its play cost reduced by 2?",
                "破棄された特徴に[鬼人型]か[タイタン族]を持つLv.4以上のデジモンカード1枚を、支払う登場コスト-2で登場させる？",
                "登場1張剛被廢除、擁有「鬼人型」或「泰坦族」特徵Lv.4以上的數碼寶貝卡，耗費的登場消耗值減少2？",
                "登场1张刚被丢弃、拥有“鬼人型”或“泰坦族”特征且Lv.4或更高等级的数码宝贝卡牌，需支付的登场费用减少2？",
        ),
        PLAY_PICK: PromptRef (
            "Choose 1 of the just-trashed level 4 or higher Digimon cards with the [Demon] or [Titan] trait to play (play cost reduced by 2)",
                "登場させる、破棄された特徴に[鬼人型]か[タイタン族]を持つLv.4以上のデジモンカード1枚を選ぶ（支払う登場コスト-2）",
                "選擇要登場的1張剛被廢除、擁有「鬼人型」或「泰坦族」特徵Lv.4以上的數碼寶貝卡（登場消耗值減少2）",
                "选择要登场的1张刚被丢弃、拥有“鬼人型”或“泰坦族”特征且Lv.4或更高等级的数码宝贝卡牌（登场费用减少2）",
        ),
    }
    bt24_008("BT24-008") {
        TRASH_GATE: PromptRef (
            "Trash 1 card with the [Reptile], [Dragonkin] or [LIBERATOR] trait from your hand to ＜Draw 2＞?",
                "自分の手札から、特徴に「爬虫類型」/「竜人型」/「リベレイター」を持つカード1枚を破棄することで、≪2ドロー≫する？",
                "從我方手牌中，廢除 1 張擁有「爬蟲類型」/「龍人型」/「界放者」特徵的卡片，並《2抽》？",
                "从我方手牌中，丢弃 1 张拥有“爬虫类型”/“龙人型”/“界放者”特征的卡牌，并《抽2张卡》？",
        ),
        TRASH_PICK: PromptRef (
            "Choose 1 card with the [Reptile], [Dragonkin] or [LIBERATOR] trait from your hand to trash",
                "自分の手札から、破棄する特徴に「爬虫類型」/「竜人型」/「リベレイター」を持つカード1枚を選ぶ",
                "從我方手牌中，選擇要廢除的 1 張擁有「爬蟲類型」/「龍人型」/「界放者」特徵的卡片",
                "从我方手牌中，选择要丢弃的 1 张拥有“爬虫类型”/“龙人型”/“界放者”特征的卡牌",
        ),
    }
    bt24_009("BT24-009") {
        TRASH_GATE: PromptRef (
            "Trash 1 card with the [Demon], [Shaman] or [Titan] trait from your hand to draw 2 cards?",
                "自分の手札から特徴に「鬼人型」/「神人型」/「タイタン族」を持つカード1枚を破棄して、カードを2枚引く？",
                "從我方手牌中廢除1張擁有「鬼人型」/「神人型」/「泰坦族」特徵的卡片，並《2抽》？",
                "从我方的手牌中丢弃1张拥有“鬼人型”/“神人型”/“泰坦族”特征的卡牌，并《抽2张卡》？",
        ),
        TRASH_PICK: PromptRef (
            "Choose 1 card with the [Demon], [Shaman] or [Titan] trait in your hand to trash",
                "破棄する、手札の特徴に「鬼人型」/「神人型」/「タイタン族」を持つカード1枚を選ぶ",
                "從我方手牌中選擇要廢除的1張擁有「鬼人型」/「神人型」/「泰坦族」特徵的卡片",
                "从我方的手牌中选择要丢弃的1张拥有“鬼人型”/“神人型”/“泰坦族”特征的卡牌",
        ),
        TITAN_TRASH_DIGIVOLVE_GATE: PromptRef (
            "Digivolve this Digimon with the [Demon] or [Titan] trait into [Titamon] or a Digimon card with the [Titan] trait in your trash with the digivolution cost reduced by 1?",
                "特徴に「鬼人型」/「タイタン族」を持つこのデジモンを、トラッシュの「タイタモン」か特徴に「タイタン族」を持つデジモンカードに支払う進化コスト-1で進化させる？",
                "使擁有「鬼人型」/「泰坦族」特徵的此數碼寶貝耗費進化消耗值-1，進化成我方廢卡區的「泰坦獸」或擁有「泰坦族」特徵的數碼寶貝卡？",
                "将拥有“鬼人型”/“泰坦族”特征的此数码宝贝以需支付的进化费用-1，进化成我方废弃区中的“泰坦兽”或拥有“泰坦族”特征的数码宝贝卡牌？",
        ),
        TITAN_TRASH_DIGIVOLVE_PICK: PromptRef (
            "Choose the [Titamon] or [Titan] trait Digimon card in your trash to digivolve into",
                "進化先となる、トラッシュの「タイタモン」か特徴に「タイタン族」を持つデジモンカードを選ぶ",
                "選擇要進化成的我方廢卡區的「泰坦獸」或擁有「泰坦族」特徵的數碼寶貝卡",
                "选择要进化成的我方废弃区中的“泰坦兽”或拥有“泰坦族”特征的数码宝贝卡牌",
        ),
    }
    bt24_010("BT24-010") {
        DEDIGI_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to ＜De-Digivolve 1＞",
                "≪退化1≫する相手のデジモンを1体選ぶ",
                "選擇要《退化1》的對方數碼寶貝 1 隻",
                "选择要《退化1》的对方数码宝贝 1 只",
        ),
    }
    bt24_012("BT24-012") {
        PREVENT_GATE: PromptRef (
            "Return this Digimon to the hand to prevent your other Digimon with the [Reptile] or [Dragonkin] trait from leaving the battle area by your opponent's effects?",
                "このデジモンを手札に戻し、特徴に「爬虫類型」/「竜人型」を持つ他の自分のデジモンが相手の効果でバトルエリアを離れないようにする？",
                "將此數碼寶貝放回手牌，使我方其他擁有「爬蟲類型」/「龍人型」特徵的數碼寶貝不會因對方的效果而離開戰鬥區？",
                "将此数码宝贝放回到手牌中，使我方其它拥有“爬虫类型”/“龙人型”特征的数码宝贝不会因对方效果而离开战斗区？",
        ),
    }
    bt24_013("BT24-013") {
        DELETE_GATE: PromptRef (
            "Trash 1 card in your hand to delete 1 of your opponent's Digimon with 6000 DP or less?",
                "手札を1枚破棄して、DP6000以下の相手のデジモン1体を消滅させる？",
                "廢除 1 張手牌，消滅 DP值6000以下的對方數碼寶貝 1 隻？",
                "丢弃 1 张手牌，消灭 DP不高于6000的对方数码宝贝 1 只？",
        ),
        TRASH_PICK: PromptRef (
            "Choose 1 card in your hand to trash",
                "破棄する手札を1枚選ぶ",
                "選擇要廢除的 1 張手牌",
                "选择要丢弃的 1 张手牌",
        ),
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with 6000 DP or less to delete",
                "消滅させるDP6000以下の相手のデジモンを1体選ぶ",
                "選擇要消滅的 DP值6000以下對方數碼寶貝 1 隻",
                "选择要消灭的 DP不高于6000的对方数码宝贝 1 只",
        ),
    }
    bt24_014("BT24-014") {
        DP_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to get -5000 DP for the turn",
                "このターン、DP-5000する相手のデジモンを1体選ぶ",
                "選擇對方 1 隻數碼寶貝，這個回合 DP值-5000",
                "选择对方 1 只数码宝贝，本回合 DP-5000",
        ),
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with 7000 DP or less to delete",
                "消滅させるDP7000以下の相手のデジモンを1体選ぶ",
                "選擇要消滅的對方 1 隻 DP值7000 以下的數碼寶貝",
                "选择要消灭的对方 1 只 DP不高于7000 的数码宝贝",
        ),
    }
    bt24_015("BT24-015") {
        LOWEST_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with the lowest DP to delete",
                "消滅させる最もDPの低い相手のデジモンを1体選ぶ",
                "選擇要消滅的對方1隻DP值最低的數碼寶貝",
                "选择要消灭的 DP 最低的对方数码宝贝 1 只",
        ),
        BLOCKER_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with ＜Blocker＞ to delete",
                "消滅させる≪ブロッカー≫を持つ相手のデジモンを1体選ぶ",
                "選擇要消滅的持有《格擋》的對方數碼寶貝 1 隻",
                "选择要消灭的拥有《阻挡者》的对方数码宝贝 1 只",
        ),
    }
    bt24_016("BT24-016") {
        PLACE_TRASH_PICK: PromptRef (
            "Choose the [Dimetromon] in your trash to place as your [Elizamon]'s bottom digivolution card",
                "「エリザモン」の一番下の進化元カードとして置く、トラッシュの「ディメトロモン」を選ぶ",
                "選擇要作為「褶襟蜥蜴獸」最下面進化元卡放置的、廢卡區中的「異齒龍獸」",
                "选择要作为“皇后襟蜥兽”最下方进化源卡放置的、废弃区中的“异齿长棘兽”",
        ),
        HAND_MAIN_GATE: PromptRef (
            "Place 1 [Dimetromon] from your trash as your [Elizamon]'s bottom digivolution card so it digivolves into this Lamiamon card for a digivolution cost of 3, ignoring digivolution requirements?",
                "トラッシュの「ディメトロモン」1枚を自分の「エリザモン」の進化元の下に置いて、そのデジモンをこの「ラミアモン」に進化条件を無視して進化コスト3で進化させる？",
                "從我方廢卡區將 1 張「異齒龍獸」放置在我方「褶襟蜥蜴獸」的進化元下面，使該數碼寶貝耗費進化消耗值3、無視進化條件進化成這張「拉米亞獸」？",
                "从我方废弃区将 1 张“异齿长棘兽”置于我方“皇后襟蜥兽”的进化源最下方，使该数码宝贝无视进化条件支付3费用进化成此“拉米亚兽”卡牌？",
        ),
        HOST_PICK: PromptRef (
            "Choose the [Elizamon] to digivolve into Lamiamon (cost 3, ignoring requirements)",
                "ラミアモンに進化させる「エリザモン」を選ぶ（コスト3、進化条件を無視）",
                "選擇要進化成拉米亞獸的「褶襟蜥蜴獸」（進化消耗值3，無視進化條件）",
                "选择要进化成拉米亚兽的“皇后襟蜥兽”（费用 3，无视进化条件）",
        ),
        OPP_PLACE_PROMPT: PromptRef (
            "Place 1 card from your hand as the bottom security card",
                "手札から1枚をセキュリティの一番下に置く",
                "從你的手牌將 1 張置於安全區下面",
                "从你的手牌将 1 张置于安防区最下方",
        ),
        PLAY_FROM_HAND_GATE: PromptRef (
            "Play 1 5000 DP or lower Digimon card with the [Reptile] or [Dragonkin] trait from your hand without paying the cost?",
                "手札から特徴に「爬虫類型」/「竜人型」を持つDP5000以下のデジモンカード1枚をコストを支払わずに登場させる？",
                "從我方手牌不需耗費消耗值登場1張擁有「爬蟲類型」或「龍人型」特徵、DP值5000以下的數碼寶貝卡？",
                "从我方手牌不支付费用登场1张拥有“爬虫类型”或“龙人型”特征且DP不高于5000的数码宝贝卡牌？",
        ),
    }
    bt24_017("BT24-017") {
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with the lowest DP to delete",
                "消滅させる最もDPの低い相手のデジモンを1体選ぶ",
                "選擇要消滅的對方 1 隻 DP值最低的數碼寶貝",
                "选择要消灭的 DP 最低的对方数码宝贝 1 只",
        ),
        RETURN_GATE: PromptRef (
            "Return 2 cards from your opponent's trash to the bottom of their deck so they play 2 [Petrification] Tokens, then this Digimon gets +2000 DP for each of your opponent's Digimon until their turn ends?",
                "相手のトラッシュからカード2枚をデッキの下に戻すことで、相手は「石化」トークン2体を登場させ、さらに、相手のターン終了まで、相手のデジモン1体ごとにこのデジモンをDP+2000する？",
                "從對方廢卡區中，將 2 張卡片放回其卡組下面，使對方 2 隻「石化」的指示物登場，而且在對方回合結束前，對方每有 1 隻數碼寶貝，此數碼寶貝 DP值+2000？",
                "从对方废弃区中，将 2 张卡牌放回到其卡组最下方，使对方登场 2 只“石化”的替代卡，接着直到对方的回合结束为止，对方每有 1 只数码宝贝，此数码宝贝 DP+2000？",
        ),
        RETURN_PICK: PromptRef (
            "Choose 2 cards in your opponent's trash to return to the bottom of their deck",
                "デッキの下に戻す相手のトラッシュのカードを2枚選ぶ",
                "選擇要放回對方卡組下面的對方廢卡區卡片 2 張",
                "选择要放回对方卡组最下方的对方废弃区卡牌 2 张",
        ),
    }
    bt24_018("BT24-018") {
        TRASH_SEC_POS: PromptRef (
            "Choose the position from the top of your opponent's security stack to trash (1 = top)",
                "破棄する相手のセキュリティの位置を上から選ぶ（1=一番上）",
                "選擇要廢除的對方安全區卡片位置（從上數，1 = 最上面）",
                "选择要丢弃的对方安防卡牌位置（从上数，1 = 最上方）",
        ),
        UNSUSPEND_GATE: PromptRef (
            "Unsuspend this Digimon?",
                "このデジモンをアクティブにする？",
                "將此數碼寶貝置為活動狀態？",
                "将此数码宝贝转换为活跃状态？",
        ),
        DELETE_GATE: PromptRef (
            "Delete 1 of your opponent's Digimon?",
                "相手のデジモン1体を消滅させる？",
                "消滅對方 1 隻數碼寶貝？",
                "消灭对方 1 只数码宝贝？",
        ),
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to delete",
                "消滅させる相手のデジモンを1体選ぶ",
                "選擇要消滅的對方數碼寶貝 1 隻",
                "选择要消灭的对方数码宝贝 1 只",
        ),
        LEAVE_GATE: PromptRef (
            "Delete 1 of your opponent's lowest DP Digimon to prevent your Digimon with the [Reptile] or [Dragonkin] trait from leaving the battle area?",
                "最もDPの低い相手のデジモン1体を消滅させ、特徴に「爬虫類型」/「竜人型」を持つ自分のデジモンがバトルエリアを離れないようにする？",
                "消滅對方1隻DP值最低的數碼寶貝，使我方擁有「爬蟲類型」/「龍人型」特徵的數碼寶貝不會離開戰鬥區？",
                "消灭对方1只DP最低的数码宝贝，使我方拥有“爬虫类型”/“龙人型”特征的数码宝贝不会离开战斗区？",
        ),
        LEAVE_COST_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with the lowest DP to delete",
                "消滅させる最もDPの低い相手のデジモンを1体選ぶ",
                "選擇要消滅的對方1隻DP值最低的數碼寶貝",
                "选择要消灭的 DP 最低的对方数码宝贝 1 只",
        ),
    }
    bt24_020("BT24-020") {
        GROUP_SEA_FAMILY: HeadingRef (
            "Digimon card with the [Sea Beast] or [Shaman] trait or [Aqua] or [Sea Animal] in any of its traits",
                "特徴に「水棲」を含むか特徴に「海獣型」/「神人型」を持つデジモンカード",
                "含有「水棲」特徵或擁有「海獸型」/「神人型」特徵的數碼寶貝卡",
                "特征中包含“水栖”或拥有“海兽型”/“神人型”特征的数码宝贝卡牌",
        ),
        GROUP_TS: HeadingRef (
            "card with the [TS] trait",
                "特徴に「TS」を持つカード",
                "擁有「TS」特徵的卡片",
                "拥有“TS”特征的卡牌",
        ),
        ADD_SEA: PromptRef (
            "Choose 1 revealed Digimon card with the [Sea Beast]/[Shaman] trait or [Aqua]/[Sea Animal] in any of its traits to add to your hand",
                "オープンしたカードから、特徴に「水棲」を含むか特徴に「海獣型」/「神人型」を持つデジモンカードを1枚手札に加える",
                "從翻開的卡片中選擇 1 張含有「水棲」特徵或擁有「海獸型」/「神人型」特徵的數碼寶貝卡加入手牌",
                "从翻开的卡牌中选择 1 张特征中包含“水栖”或拥有“海兽型”/“神人型”特征的数码宝贝卡牌加入手牌",
        ),
        ADD_TS: PromptRef (
            "Choose 1 revealed card with the [TS] trait to add to your hand",
                "オープンしたカードから、[TS]の特徴を持つカードを1枚手札に加える",
                "從翻開的卡片中選擇 1 張擁有「TS」特徵的卡片加入手牌",
                "从翻开的卡牌中选择 1 张拥有“TS”特征的卡牌加入手牌",
        ),
    }
    bt24_021("BT24-021") {
        GROUP_DEMON_SHAMAN: HeadingRef (
            "Digimon card with the [Demon] or [Shaman] trait",
                "特徴に「鬼人型」/「神人型」を持つデジモンカード",
                "擁有「鬼人型」/「神人型」特徵的數碼寶貝卡",
                "拥有“鬼人型”/“神人型”特征的数码宝贝卡牌",
        ),
        GROUP_TITAN: HeadingRef (
            "card with the [Titan] trait",
                "特徴に「タイタン族」を持つカード",
                "擁有「泰坦族」特徵的卡片",
                "拥有“泰坦族”特征的卡牌",
        ),
        REVEAL_PROMPT: PromptRef (
            "Add 1 Digimon card with the [Demon] or [Shaman] trait and 1 card with the [Titan] trait among the revealed cards to your hand",
                "オープンしたカードから、特徴に「鬼人型」/「神人型」を持つデジモンカード1枚と特徴に「タイタン族」を持つカード1枚を手札に加える",
                "從翻開的卡片中將1張擁有「鬼人型」/「神人型」特徵的數碼寶貝卡和1張擁有「泰坦族」特徵的卡片加入手牌",
                "从翻开的卡牌中将1张拥有“鬼人型”/“神人型”特征的数码宝贝卡牌和1张拥有“泰坦族”特征的卡牌加入手牌",
        ),
    }
    bt24_022("BT24-022") {
        TRASH_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to trash its top 2 digivolution cards",
                "進化元を上から2枚破棄する相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝，廢除其最上面2張進化元卡",
                "选择 1 只对方数码宝贝，丢弃其最上方2张进化源",
        ),
        NO_SUSPEND_PICK: PromptRef (
            "Choose 1 opponent's Digimon with as many or fewer digivolution cards as this Digimon — it can't suspend until their turn ends",
                "このデジモンの進化元枚数以下の進化元を持つ相手のデジモンを1体選ぶ（相手のターン終了まで、アクティブからレストできない）",
                "選擇 1 隻進化元卡張數少於等於此數碼寶貝的進化元卡張數的對方數碼寶貝，直到對方回合結束為止，該數碼寶貝無法休息",
                "选择 1 只进化源张数不多于此数码宝贝进化源张数的对方数码宝贝，直到对方的回合结束为止，该数码宝贝无法转换为休息状态",
        ),
    }
    bt24_023("BT24-023") {
        RETURN_PICK: PromptRef (
            "Choose 1 of your opponent's level 4 or lower Digimon to return to the bottom of the deck",
                "デッキの下に戻す相手のLv.4以下のデジモン1体を選ぶ",
                "選擇要放回卡組下面的對方 1 隻 Lv.4 以下的數碼寶貝",
                "选择要放回到其卡组最下方的对方 1 只等级不高于Lv.4的数码宝贝",
        ),
        NO_SUSPEND_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon or Tamers — it can't suspend until their turn ends",
                "相手のターン終了までレストできなくする相手のデジモンかテイマー1体を選ぶ",
                "選擇對方 1 隻數碼寶貝或馴獸師，在對方回合結束前，無法休息",
                "选择对方 1 只数码宝贝或驯兽师，直到对方的回合结束为止，无法转换为休息状态",
        ),
    }
    bt24_024("BT24-024") {
        PLAY_GATE: PromptRef (
            "Play 1 [TS] trait Tamer card from your hand with the play cost reduced by 2?",
                "手札から[TS]の特徴を持つテイマーカード1枚を、登場コストを-2して登場させる？",
                "從我方手牌中將1張擁有「TS」特徵的馴獸師卡耗費登場消耗值-2登場？",
                "从我方的手牌中以需支付的登场费用-2登场1张拥有“TS”特征的驯兽师卡牌？",
        ),
        PLAY_PICK: PromptRef (
            "Choose 1 Tamer card with the [TS] trait in your hand to play with the play cost reduced by 2",
                "支払う登場コスト-2で登場させる、手札の特徴に「TS」を持つテイマーカード1枚を選ぶ",
                "從我方手牌中選擇要耗費登場消耗值-2登場的1張擁有「TS」特徵的馴獸師卡",
                "从我方的手牌中选择要以需支付的登场费用-2登场的1张拥有“TS”特征的驯兽师卡牌",
        ),
    }
    bt24_025("BT24-025") {
        DIGIVOLVE_GATE: PromptRef (
            "Digivolve this Digimon into [Venusmon] in your hand, ignoring level?",
                "このデジモンを手札の[ウェヌスモン]にLv.を無視して進化させる？",
                "將此數碼寶貝無視Lv.進化成手牌中的「維納斯獸」？",
                "将此数码宝贝无视Lv.数值进化成手牌中的“维纳斯兽”？",
        ),
        VENUSMON_PICK: PromptRef (
            "Choose the [Venusmon] in your hand to digivolve into",
                "進化先にする手札の[ウェヌスモン]を1枚選ぶ",
                "選擇要進化成的手牌「維納斯獸」",
                "选择要进化成的手牌“维纳斯兽”",
        ),
        UNSUSPEND_GATE: PromptRef (
            "Unsuspend 1 of your other [TS] trait Digimon?",
                "他の自分の[TS]の特徴を持つデジモン1体をアクティブにする？",
                "將我方1隻其他擁有「TS」特徵的數碼寶貝置為活動狀態？",
                "将我方另1只拥有“TS”特征的数码宝贝转换为活跃状态？",
        ),
        UNSUSPEND_PICK: PromptRef (
            "Choose 1 of your other [TS] trait Digimon to unsuspend",
                "アクティブにする特徴に[TS]を持つ他の自分のデジモンを1体選ぶ",
                "選擇要置為活動狀態的我方1隻其他擁有「TS」特徵的數碼寶貝",
                "选择要转换为活跃状态的我方另1只拥有“TS”特征的数码宝贝",
        ),
    }
    bt24_026("BT24-026") {
        GRANT_GATE: PromptRef (
            "Trash 1 card in your hand to give 1 of your [Demon]/[Shaman]/[Titan] Digimon ＜Jamming＞ and ＜Blocker＞ until your opponent's turn ends?",
                "自分の手札1枚を破棄することで、相手のターン終了まで、特徴に「鬼人型」/「神人型」/「タイタン族」を持つ自分のデジモン1体に≪ジャミング≫と≪ブロッカー≫を与える？",
                "廢除我方手牌 1 張，在對方回合結束前，讓我方 1 隻擁有「鬼人型」/「神人型」/「泰坦族」特徵的數碼寶貝獲得《干擾》和《格擋》？",
                "丢弃我方 1 张手牌，直到对方的回合结束为止，让我方 1 只拥有“鬼人型”/“神人型”/“泰坦族”特征的数码宝贝获得《干扰》和《阻挡者》效果？",
        ),
        TRASH_PICK: PromptRef (
            "Choose 1 card in your hand to trash",
                "破棄する自分の手札1枚を選ぶ",
                "選擇要廢除的我方 1 張手牌",
                "选择要丢弃的我方 1 张手牌",
        ),
        GRANT_PICK: PromptRef (
            "Choose 1 of your [Demon]/[Shaman]/[Titan] Digimon to gain ＜Jamming＞ and ＜Blocker＞ until your opponent's turn ends",
                "相手のターン終了まで≪ジャミング≫と≪ブロッカー≫を得る、特徴に「鬼人型」/「神人型」/「タイタン族」を持つ自分のデジモンを1体選ぶ",
                "選擇 1 隻擁有「鬼人型」/「神人型」/「泰坦族」特徵的我方數碼寶貝，直到對方回合結束前得到《干擾》和《格擋》",
                "选择 1 只拥有“鬼人型”/“神人型”/“泰坦族”特征的我方数码宝贝，直到对方的回合结束前得到《干扰》和《阻挡者》",
        ),
    }
    bt24_027("BT24-027") {
        PLACE_GATE: PromptRef (
            "Place 1 level 4 or lower blue Digimon card with the [TS] trait from your hand as this Digimon's bottom digivolution card? (1 of your blue Digimon with the [TS] trait then can't be deleted in battle until your opponent's turn ends.)",
                "自分の手札から特徴に「TS」を持つ青のLv.4以下のデジモンカード1枚をこのデジモンの進化元の下に置く？（相手のターン終了まで、特徴に「TS」を持つ青の自分のデジモン1体はバトルで消滅しない）",
                "從我方手牌中，將1張擁有「TS」特徵、藍色Lv.4以下的數碼寶貝卡放置在此數碼寶貝的進化元下面？（在對方回合結束前，我方1隻擁有「TS」特徵、藍色的數碼寶貝不會在對戰中消滅）",
                "从我方的手牌中，将1张拥有“TS”特征且等级不高于Lv.4的蓝色数码宝贝卡牌置于此数码宝贝的进化源最下方？（直到对方的回合结束为止，我方1只拥有“TS”特征的蓝色数码宝贝不会因战斗而被消灭）",
        ),
        PLACE_PICK: PromptRef (
            "Choose 1 level 4 or lower blue Digimon card with the [TS] trait in your hand to place as this Digimon's bottom digivolution card",
                "このデジモンの進化元の下に置く、手札の特徴に「TS」を持つ青のLv.4以下のデジモンカード1枚を選ぶ",
                "從我方手牌中選擇要放置在此數碼寶貝進化元下面的1張擁有「TS」特徵、藍色Lv.4以下的數碼寶貝卡",
                "从我方的手牌中选择要置于此数码宝贝进化源最下方的1张拥有“TS”特征且等级不高于Lv.4的蓝色数码宝贝卡牌",
        ),
        IMMUNE_PICK: PromptRef (
            "Choose 1 of your blue Digimon with the [TS] trait — it can't be deleted in battle until your opponent's turn ends",
                "相手のターン終了までバトルで消滅しなくなる、特徴に「TS」を持つ青の自分のデジモン1体を選ぶ",
                "選擇我方1隻擁有「TS」特徵、藍色的數碼寶貝，在對方回合結束前不會在對戰中消滅",
                "选择我方1只拥有“TS”特征的蓝色数码宝贝，直到对方的回合结束为止不会因战斗而被消灭",
        ),
    }
    bt24_028("BT24-028") {
        PLACE_GATE: PromptRef (
            "Place 1 level 5 or lower blue [TS] Digimon card from your hand as this Digimon's bottom digivolution card? (This Digimon then can't be deleted in battle and gains ＜Blocker＞ until your opponent's turn ends.)",
                "手札からLv.5以下の特徴に[TS]を持つ青のデジモンカード1枚をこのデジモンの進化元の下に置く？（相手のターン終了まで、このデジモンはバトルで消滅せず≪ブロッカー≫を得る）",
                "從手牌將 1 張擁有「TS」特徵、藍色Lv.5以下的數碼寶貝卡置於此數碼寶貝進化元最下面？（直到對方回合結束為止，此數碼寶貝不會在對戰中消滅並獲得《格擋》）",
                "从手牌将 1 张拥有“TS”特征且等级不高于Lv.5的蓝色数码宝贝卡牌置于此数码宝贝进化源最下方？（直到对方的回合结束为止，此数码宝贝不会在战斗中被消灭并获得《阻挡者》）",
        ),
        PLACE_PICK: PromptRef (
            "Choose the level 5 or lower blue [TS] Digimon card in your hand to place under this Digimon",
                "このデジモンの下に置く手札のLv.5以下の特徴に[TS]を持つ青のデジモンカードを1枚選ぶ",
                "選擇要置於此數碼寶貝的進化元最下面的手牌擁有「TS」特徵、藍色Lv.5以下的數碼寶貝卡",
                "选择要置于此数码宝贝的进化源最下方的手牌拥有“TS”特征且等级不高于Lv.5的蓝色数码宝贝卡牌",
        ),
        BLAST_GATE: PromptRef (
            "Digivolve this Digimon into [Neptunemon] in your hand without paying the cost?",
                "このデジモンを手札の[ネプトゥーンモン]にコストを支払わず進化させる？",
                "將此數碼寶貝不需耗費消耗值進化為手牌中的「尼普頓獸」？",
                "将此数码宝贝不支付费用进化为手牌中的“尼普顿兽”？",
        ),
        NEPTUNE_PICK: PromptRef (
            "Choose the [Neptunemon] in your hand to digivolve into",
                "進化先にする手札の[ネプトゥーンモン]を1枚選ぶ",
                "選擇要進化成的手牌「尼普頓獸」",
                "选择要进化成的手牌“尼普顿兽”",
        ),
        PLAY_GATE: PromptRef (
            "Play 1 level 4 or lower blue [TS] Digimon card from this Digimon's digivolution cards without paying the cost?",
                "このデジモンの進化元からLv.4以下の特徴に[TS]を持つ青のデジモンカード1枚をコストを支払わず登場させる？",
                "從此數碼寶貝的進化元不需耗費消耗值登場 1 張擁有「TS」特徵、藍色Lv.4以下的數碼寶貝卡？",
                "从此数码宝贝的进化源不支付费用登场 1 张拥有“TS”特征且等级不高于Lv.4的蓝色数码宝贝卡牌？",
        ),
        PLAY_PICK: PromptRef (
            "Choose the level 4 or lower blue [TS] digivolution card to play",
                "登場させるLv.4以下の特徴に[TS]を持つ青の進化元カードを1枚選ぶ",
                "選擇要登場的擁有「TS」特徵、藍色Lv.4以下的進化元卡",
                "选择要登场的拥有“TS”特征且等级不高于Lv.4的蓝色进化源",
        ),
    }
    bt24_029("BT24-029") {
        PLACE_GATE: PromptRef (
            "Place 1 play cost 5 or lower card with the [Sea Beast] or [TS] trait or [Aqua] or [Sea Animal] in any of its traits from your hand as this Digimon's bottom digivolution card to prevent 1 of your opponent's Digimon or Tamers from suspending until their turn ends?",
                "自分の手札から、登場コスト5以下の、特徴に「水棲」を含むか特徴に「海獣型」/「TS」を持つカード1枚をこのデジモンの進化元の下に置くことで、相手のターン終了まで、相手のデジモン/テイマー1体をレストできなくする？",
                "從我方手牌中，將 1 張登場消耗值 5 以下、含有「水棲」特徵或擁有「海獸型」/「TS」特徵的卡片放置在此數碼寶貝的進化元下面，在對方回合結束前，使對方 1 隻數碼寶貝或馴獸師無法休息？",
                "从我方手牌中，将 1 张登场费用不高于 5，且特征中包含“水栖”或拥有“海兽型”/“TS”特征的卡牌置于此数码宝贝的进化源最下方，直到对方的回合结束为止，使对方 1 只数码宝贝或驯兽师无法转换为休息状态？",
        ),
        PLACE_PICK: PromptRef (
            "Choose 1 card from your hand to place as this Digimon's bottom digivolution card",
                "自分の手札から、このデジモンの進化元の下に置くカード1枚を選ぶ",
                "從我方手牌中，選擇要放置在此數碼寶貝進化元下面的 1 張卡片",
                "从我方手牌中，选择要置于此数码宝贝进化源最下方的 1 张卡牌",
        ),
        NO_SUSPEND_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon or Tamers — it can't suspend until their turn ends",
                "相手のターン終了までレストできなくする相手のデジモンかテイマー1体を選ぶ",
                "選擇對方 1 隻數碼寶貝或馴獸師，在對方回合結束前，無法休息",
                "选择对方 1 只数码宝贝或驯兽师，直到对方的回合结束为止，无法转换为休息状态",
        ),
        PLAY_UNDER_GATE: PromptRef (
            "Play 1 play cost 5 or lower card with the [TS] trait from this Digimon's digivolution cards without paying the cost?",
                "このデジモンの進化元から、特徴に「TS」を持つ登場コスト5以下のカード1枚をコストを支払わずに登場させる？",
                "從此數碼寶貝的進化元中，不需耗費消耗值登場 1 張擁有「TS」特徵且登場消耗值 5 以下的卡片？",
                "从此数码宝贝的进化源中，不支付费用登场 1 张拥有“TS”特征且登场费用不高于 5 的卡牌？",
        ),
        PLAY_UNDER_PICK: PromptRef (
            "Choose 1 play cost 5 or lower card with the [TS] trait from this Digimon's digivolution cards to play",
                "このデジモンの進化元から、登場させる特徴に「TS」を持つ登場コスト5以下のカード1枚を選ぶ",
                "從此數碼寶貝的進化元中，選擇要登場的 1 張擁有「TS」特徵且登場消耗值 5 以下的卡片",
                "从此数码宝贝的进化源中，选择要登场的 1 张拥有“TS”特征且登场费用不高于 5 的卡牌",
        ),
        PLAY_GATE: PromptRef (
            "Play 1 level 4 or lower blue Digimon card with the [TS] trait from this Digimon's digivolution cards without paying the cost?",
                "このデジモンの進化元から、特徴に「TS」を持つ青のLv.4以下のデジモンカード1枚をコストを支払わずに登場させる？",
                "從此數碼寶貝的進化元中，不需耗費消耗值登場 1 張擁有「TS」特徵的藍色 Lv.4 以下數碼寶貝卡？",
                "从此数码宝贝的进化源中，不支付费用登场 1 张拥有“TS”特征且等级不高于Lv.4的蓝色数码宝贝卡牌？",
        ),
        PLAY_PICK: PromptRef (
            "Choose 1 level 4 or lower blue Digimon card with the [TS] trait from this Digimon's digivolution cards to play",
                "このデジモンの進化元から、登場させる特徴に「TS」を持つ青のLv.4以下のデジモンカード1枚を選ぶ",
                "從此數碼寶貝的進化元中，選擇要登場的 1 張擁有「TS」特徵的藍色 Lv.4 以下數碼寶貝卡",
                "从此数码宝贝的进化源中，选择要登场的 1 张拥有“TS”特征且等级不高于Lv.4的蓝色数码宝贝卡牌",
        ),
    }
