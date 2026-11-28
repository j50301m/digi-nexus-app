    bt16_090("BT16-090") {
        MAIN_GATE: PromptRef (
            "Delete 1 of your [Ukkomon] and trash 1 of your breeding-area Digimon to be able to play 1 [BigUkkomon] from your hand to an empty space in your breeding area for a play cost of 3?",
                "自分の[ウッコモン]を1体消滅させ、育成エリアの自分のデジモンを1体破棄して、手札の[ビッグウッコモン]1枚を空いている自分の育成エリアに登場コスト3で登場できるようにする？",
                "消滅我方 1 隻「烏科獸」並廢除我方育成區 1 隻數碼寶貝，之後可耗費登場消耗值3將我方手牌中的 1 張「大烏科獸」在我方育成區空位登場？",
                "消灭我方 1 只“乌科兽”并丢弃我方养成区中的 1 只数码宝贝，之后可以登场费用3将我方手牌中的 1 张“巨乌科兽”登场到我方空闲的养成区中？",
        ),
        UKKOMON_PICK: PromptRef (
            "Choose 1 of your [Ukkomon] to delete (cost)",
                "消滅させる自分の[ウッコモン]を1体選ぶ（コスト）",
                "選擇要消滅的我方「烏科獸」1 隻（費用）",
                "选择要消灭的我方“乌科兽”1 只（费用）",
        ),
        BREEDING_PICK: PromptRef (
            "Choose 1 of your breeding-area Digimon to trash (cost)",
                "破棄する育成エリアの自分のデジモンを1体選ぶ（コスト）",
                "選擇要廢除的我方育成區數碼寶貝 1 隻（費用）",
                "选择要丢弃的我方养成区数码宝贝 1 只（费用）",
        ),
        PLAY_GATE: PromptRef (
            "Play 1 [BigUkkomon] from your hand into the breeding area for a play cost of 3?",
                "自分の手札から[ビッグウッコモン]を1枚、空いている自分の育成エリアに登場コスト3で登場させる？",
                "耗費登場消耗值3，將我方手牌中的 1 張「大烏科獸」在我方育成區空位登場？",
                "以登场费用3将我方手牌中的 1 张“巨乌科兽”登场到我方空闲的养成区中？",
        ),
    }
    bt16_091("BT16-091") {
        SEC_PLAY_GATE: PromptRef (
            "Play 1 [Hawkmon] or [Salamon] from your hand or trash without paying the cost?",
                "手札かトラッシュから[ホークモン]か[プロットモン]を1枚、コストを支払わずに登場させる？",
                "從手牌或廢卡區不需耗費消耗值登場 1 張「麻鷹獸」或「小狗獸」？",
                "从手牌或废弃区不支付费用登场 1 张“麻鹰兽”或“小狗兽”？",
        ),
        GAIN_ATTACK_GATE: PromptRef (
            "Give the DNA digivolved Digimon ＜Security A. +1＞ for the turn AND attack a player with it?",
                "この効果でジョグレス進化したデジモンにターン終了まで≪Sアタック+1≫を与え、そのデジモンで相手プレイヤーにアタックする？",
                "使以此效果合體進化的數碼寶貝這個回合獲得《S攻擊+1》並攻擊對方玩家？",
                "使通过此效果合步进化的数码宝贝本回合获得《安防攻击+1》并攻击对方玩家？",
        ),
        DNA_SET_PROMPT: PromptRef (
            "Choose the Digimon card in your hand to DNA digivolve into and 2 of your Digimon as its sources",
                "ジョグレス進化先の手札のデジモンカードと、素材にする自分のデジモン2体を選ぶ",
                "選擇 合體進化成的手牌數碼寶貝卡，以及作為素材的 2 隻我方數碼寶貝",
                "选择 合步进化成的手牌数码宝贝卡牌，以及作为素材的 2 只我方数码宝贝",
        ),
        PLAY_PICK: PromptRef (
            "Choose 1 [Aquilamon] or [Gatomon] in your hand to play for free",
                "登場させる手札の[アクィラモン]か[テイルモン]を1枚選ぶ",
                "選擇要不需耗費消耗值登場的手牌「亞古拉獸」或「迪路獸」",
                "选择要不支付费用登场的手牌“天鹰兽”或“迪路兽”",
        ),
    }
    bt16_092("BT16-092") {
        SEC_PLAY_GATE: PromptRef (
            "Play 1 [Veemon] or [Wormmon] from your hand or trash without paying the cost?",
                "自分の手札かトラッシュから「ブイモン」か「ワームモン」1枚をコストを支払わずに登場させる？",
                "從我方手牌或廢卡區不需耗費消耗值登場 1 張「V仔獸」或「蟲蟲獸」？",
                "从我方手牌或废弃区不支付费用登场 1 张“V仔兽”或“虫虫兽”？",
        ),
        DNA_SET_PROMPT: PromptRef (
            "Choose the Digimon card in your hand to DNA digivolve into and 2 of your Digimon as its sources (it can't be deleted in battle and gains ＜Blocker＞ until the end of your opponent's turn)",
                "ジョグレス進化先の手札のデジモンカードと、素材にする自分のデジモン2体を選ぶ（相手のターン終了まで、この効果でジョグレス進化したデジモンはバトルでは消滅せず、≪ブロッカー≫を得る）",
                "選擇要合體進化成的手牌數碼寶貝卡，以及作為素材的我方 2 隻數碼寶貝（在對方回合結束前，以此效果合體進化的數碼寶貝在對戰中不會消滅，並獲得《格擋》）",
                "选择要合步进化成的手牌数码宝贝卡牌，以及作为素材的我方 2 只数码宝贝（直到对方的回合结束为止，通过此效果合步进化成的数码宝贝在战斗中不会被消灭，获得《阻挡者》效果）",
        ),
        PLAY_PICK: PromptRef (
            "Choose 1 [ExVeemon] or [Stingmon] in your hand to play without paying the cost",
                "自分の手札から、コストを支払わずに登場させる「エクスブイモン」か「スティングモン」1枚を選ぶ",
                "選擇我方手牌中要不需耗費消耗值登場的 1 張「V仔獸EX」或「飛蟲獸」",
                "选择我方手牌中要不支付费用登场的 1 张“XV兽”或“飞虫兽”",
        ),
    }
    bt16_093("BT16-093") {
        DIGIVOLVE_GATE: PromptRef (
            "Digivolve 1 of your Digimon with [Gargomon] or [Rapidmon] in its name into a card with [Rapidmon] in its name in your hand, ignoring digivolution requirements and without paying the cost?",
                "名称に[ガルゴモン]/[ラピッドモン]を含む自分のデジモン1体を、手札の名称に[ラピッドモン]を含むカードに進化条件を無視してコストを支払わずに進化させる？",
                "將我方 1 隻名稱包含「加魯哥獸」/「拉比獸」的數碼寶貝，無視進化條件，不需耗費消耗值進化成手牌中名稱包含「拉比獸」的卡片？",
                "将我方 1 只名称中包含“加鲁哥兽”/“拉比兽”的数码宝贝，无视进化条件且不支付费用进化成手牌中名称中包含“拉比兽”的卡牌？",
        ),
        SOURCE_PICK: PromptRef (
            "Choose 1 of your Digimon with [Gargomon] or [Rapidmon] in its name to digivolve",
                "進化させる、名称に[ガルゴモン]/[ラピッドモン]を含む自分のデジモンを1体選ぶ",
                "選擇要進化的我方 1 隻名稱包含「加魯哥獸」或「拉比獸」的數碼寶貝",
                "选择要进化的我方 1 只名称中包含“加鲁哥兽”或“拉比兽”的数码宝贝",
        ),
        HAND_PICK: PromptRef (
            "Choose a card with [Rapidmon] in its name in your hand to digivolve into",
                "進化先の手札の名称に[ラピッドモン]を含むカードを1枚選ぶ",
                "選擇進化成的手牌中名稱包含「拉比獸」的卡片",
                "选择进化成的手牌中名称中包含“拉比兽”的卡牌",
        ),
        SEC_PLAY_GATE: PromptRef (
            "Play 1 level 3 Digimon card with [Terriermon] in its name from your hand or trash without paying the cost?",
                "自分の手札かトラッシュから名称に[テリアモン]を含むLv.3のデジモンカードを1枚、コストを支払わずに登場させる？",
                "從我方手牌或廢卡區，不需耗費消耗值登場 1 張名稱包含「大耳獸」的 Lv.3數碼寶貝卡？",
                "从我方手牌或废弃区，不支付费用登场 1 张名称中包含“梗犬兽”的 Lv.3数码宝贝卡牌？",
        ),
    }
    bt16_094("BT16-094") {
        ADD_PICK: PromptRef (
            "Choose 1 revealed card with the [Four Great Dragons] trait or yellow card to add to your hand",
                "オープンしたカードから手札に加える特徴に[四大竜]を持つカードか黄のカードを1枚選ぶ",
                "從翻開的卡片中選 1 張擁有「四大龍」特徵的卡片或黃色卡片加入手牌",
                "从翻开的卡牌中选 1 张拥有“四大龙”特征的卡牌或黄色卡牌加入手牌",
        ),
        DELAY_GATE: PromptRef (
            "Trash this card to activate its Delay effect?",
                "このカードを破棄して≪ディレイ≫効果を発揮する？",
                "廢除此卡以發揮《延遲》效果？",
                "丢弃此卡牌以发动《延迟》效果？",
        ),
        DELAY_TRASH_PICK: PromptRef (
            "Choose up to 1 [Trial of the Four Great Dragons] to place or card with the [Four Great Dragons] trait to trash from your hand",
                "バトルエリアに置く手札の[四大竜の試練]か、破棄する特徴に[四大竜]を持つ手札1枚までを選ぶ",
                "至多選擇手牌 1 張「四大龍的試煉」置於戰鬥區，或擁有「四大龍」特徵的卡片廢除",
                "最多选择手牌 1 张“四大龙的试炼”置于战斗区，或拥有“四大龙”特征的卡牌丢弃",
        ),
        PLACE_MODE: PromptRef (
            "Place in the battle area",
                "バトルエリアに置く",
                "置於戰鬥區",
                "置于战斗区",
        ),
        TRASH_MODE: PromptRef (
            "Trash the hand card",
                "手札を破棄する",
                "廢除手牌",
                "丢弃手牌",
        ),
        DP_DOWN_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to get -7000 DP for the turn",
                "ターン終了までDP-7000する相手のデジモンを1体選ぶ",
                "選擇1隻對方數碼寶貝，使其這個回合DP值-7000",
                "选择1只对方数码宝贝，使其本回合DP-7000",
        ),
    }
    bt16_095("BT16-095") {
        SUSPEND_PICK: PromptRef (
            "Choose 2 of your opponent's Digimon to suspend",
                "レストさせる相手のデジモンを2体選ぶ",
                "選擇 2 隻對方數碼寶貝休息",
                "选择 2 只对方数码宝贝转换为休息状态",
        ),
    }
    bt16_096("BT16-096") {
        ADD_PICK: PromptRef (
            "Choose 1 revealed card with the [D-Brigade] or [DigiPolice] trait to add to your hand",
                "オープンしたカードから手札に加える、特徴に[D-ブリガード]/[デジ対]を持つカードを1枚選ぶ",
                "從翻開的卡片中選 1 張擁有「D-旅團」/「數對」特徵的卡片加入手牌",
                "从翻开的卡牌中选 1 张拥有“D-旅团”/“数码部队”特征的卡牌加入手牌",
        ),
        DELAY_GATE: PromptRef (
            "Trash this card to reveal the top 3 cards of your deck and play 1 card with the [D-Brigade] or [DigiPolice] trait and a play cost of 4 or less among them without paying the cost?",
                "このカードを破棄し、自分のデッキの上から3枚をオープンし、特徴に[D-ブリガード]/[デジ対]を持つ登場コスト4以下のカードを1枚コストを支払わずに登場させる？",
                "廢除此卡片，從我方卡組最上面翻開 3 張卡片，不需耗費消耗值登場其中 1 張擁有「D-旅團」/「數對」特徵登場消耗值4以下的卡片？",
                "丢弃此卡牌，翻开我方卡组最上方的 3 张卡牌，不支付费用登场其中 1 张拥有“D-旅团”/“数码部队”特征且登场费用不高于4的卡牌？",
        ),
        DELAY_PLAY_PICK: PromptRef (
            "Choose a revealed card with the [D-Brigade] or [DigiPolice] trait and a play cost of 4 or less to play without paying the cost",
                "オープンしたカードから登場させる、特徴に[D-ブリガード]/[デジ対]を持つ登場コスト4以下のカードを1枚選ぶ",
                "從翻開的卡片中選 1 張擁有「D-旅團」/「數對」特徵登場消耗值4以下的卡片，不需耗費消耗值登場",
                "从翻开的卡牌中选 1 张拥有“D-旅团”/“数码部队”特征且登场费用不高于4的卡牌，不支付费用登场",
        ),
    }
    bt16_097("BT16-097") {
        SEC_PLAY_GATE: PromptRef (
            "Play 1 [Armadillomon] or [Patamon] from your hand or trash without paying the cost?",
                "手札かトラッシュから[アルマジモン]か[パタモン]を1枚、コストを支払わずに登場させる？",
                "從手牌或廢卡區不需耗費消耗值登場 1 張「穿山獸」或「巴達獸」？",
                "从手牌或废弃区不支付费用登场 1 张“犰狳兽”或“巴达兽”？",
        ),
        DNA_SET_PROMPT: PromptRef (
            "Choose the Digimon card in your hand to DNA digivolve into and 2 of your Digimon as its sources",
                "ジョグレス進化先の手札のデジモンカードと、素材にする自分のデジモン2体を選ぶ",
                "選擇 合體進化成的手牌數碼寶貝卡，以及作為素材的 2 隻我方數碼寶貝",
                "选择 合步进化成的手牌数码宝贝卡牌，以及作为素材的 2 只我方数码宝贝",
        ),
        PLAY_GATE: PromptRef (
            "Play 1 [Ankylomon] or [Angemon] from your hand without paying the cost?",
                "手札から[アンキロモン]か[エンジェモン]を1枚、コストを支払わずに登場させる？",
                "從手牌不需耗費消耗值登場 1 張「戰甲獸」或「天使獸」？",
                "从手牌不支付费用登场 1 张“甲龙兽”或“天使兽”？",
        ),
        PLAY_PICK: PromptRef (
            "Choose 1 [Ankylomon] or [Angemon] in your hand to play for free",
                "登場させる手札の[アンキロモン]か[エンジェモン]を1枚選ぶ",
                "選擇要不需耗費消耗值登場的手牌「戰甲獸」或「天使獸」",
                "选择要不支付费用登场的手牌“甲龙兽”或“天使兽”",
        ),
    }
    bt16_098("BT16-098") {
        FIRST_DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon or Tamers with a play cost of 4 or less to delete",
                "消滅させる登場コスト4以下の相手のデジモンかテイマーを1体選ぶ",
                "選擇要消滅的對方 1 隻登場消耗值 4 以下的數碼寶貝或馴獸師",
                "选择要消灭的对方 1 只登场费用不高于 4 的数码宝贝或驯兽师",
        ),
    }
    bt16_099("BT16-099") {
        ADD_PICK: PromptRef (
            "Choose 1 revealed card with the [SoC] trait to add to your hand",
                "オープンしたカードから手札に加える、特徴に[SoC]を持つカードを1枚選ぶ",
                "從翻開的卡片中選 1 張擁有「SoC」特徵的卡片加入手牌",
                "从翻开的卡牌中选 1 张拥有“SoC”特征的卡牌加入手牌",
        ),
        TRASH_HAND_PICK: PromptRef (
            "Choose 1 card in your hand to trash (because a card was added)",
                "手札を1枚破棄する（カードを加えたため）",
                "選擇 1 張手牌廢除（因加入了卡片）",
                "选择 1 张手牌丢弃（因加入了卡牌）",
        ),
        DELAY_GATE: PromptRef (
            "Trash this card to play 1 card with the [SoC] trait from your trash with the play cost reduced by 2?",
                "このカードを破棄し、自分のトラッシュから特徴に[SoC]を持つカードを1枚、登場コスト-2で登場させる？",
                "廢除此卡片，從我方廢卡區以登場消耗值-2登場 1 張擁有「SoC」特徵的卡片？",
                "丢弃此卡牌，从我方废弃区以登场费用-2登场 1 张拥有“SoC”特征的卡牌？",
        ),
        DELAY_PLAY_PICK: PromptRef (
            "Choose a card with the [SoC] trait in your trash to play (play cost reduced by 2)",
                "登場させる、自分のトラッシュの特徴に[SoC]を持つカードを1枚選ぶ（登場コスト-2）",
                "選擇要登場的我方廢卡區中擁有「SoC」特徵的卡片（登場消耗值-2）",
                "选择要登场的我方废弃区中拥有“SoC”特征的卡牌（登场费用-2）",
        ),
    }
    bt16_100("BT16-100") {
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's level 5 or lower Digimon to delete",
                "消滅させる相手のLv.5以下のデジモンを1体選ぶ",
                "選擇要消滅的 1 隻對方 Lv.5 以下數碼寶貝",
                "选择要消灭的 1 只对方 等级不高于 Lv.5 的数码宝贝",
        ),
        SEC_DP_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to get -15000 DP for the turn",
                "ターン終了までDP-15000する相手のデジモンを1体選ぶ",
                "選擇1隻對方數碼寶貝，使其這個回合DP值-15000",
                "选择1只对方数码宝贝，使其本回合DP-15000",
        ),
        WOULD_USE_TRASH: PromptRef (
            "Choose how many of your top security cards to trash (each reduces the cost by 2; down to 3 left)",
                "上から破棄する自分のセキュリティの枚数を選ぶ（1枚につきコスト-2、3枚残るまで）",
                "選擇要從我方安全區最上面廢除的張數（每廢除1張使使用消耗值-2，至少保留 3 張）",
                "选择要从我方安防区最上方丢弃的张数（每张使费用 -2，至少保留 3 张）",
        ),
    }
    bt16_102("BT16-102") {
        ACTIVATE_GATE: PromptRef (
            "A card left a security stack — activate 1 of this Digimon's [When Digivolving] effects?",
                "セキュリティからカードが離れた——このデジモンの【進化時】効果を1つ発動する？",
                "有卡片離開安全區，發動此數碼寶貝 1 項【進化時】效果？",
                "有卡牌离开安防区，发动此数码宝贝 1 个【进化时】效果？",
        ),
    }
    bt17_001("BT17-001") {
        COST_GATE: PromptRef (
            "Pay 1 cost to delete 1 of your opponent's Digimon with 3000 DP or less?",
                "1コスト支払って、DP3000以下の相手のデジモンを1体消滅させる？",
                "耗費消耗值1以消滅 1 隻 DP值3000 以下的對方數碼寶貝？",
                "支付1费用以消灭 1 只 DP不高于3000 的对方数码宝贝？",
        ),
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with 3000 DP or less to delete",
                "消滅させるDP3000以下の相手のデジモンを1体選ぶ",
                "選擇要消滅的 DP值3000 以下的對方數碼寶貝",
                "选择要消灭的 DP不高于3000 的对方数码宝贝",
        ),
    }
    bt17_006("BT17-006") {
        DIGIVOLVE_GATE: PromptRef (
            "Digivolve this Digimon into a Digimon card with the [SoC] trait in your trash (paying its digivolution cost)?",
                "このデジモンを自分のトラッシュの特徴に「SoC」を持つデジモンカードに（その進化コストで）進化させる？",
                "讓此數碼寶貝進化成我方廢卡區中擁有「SoC」特徵的數碼寶貝卡（耗費其進化消耗值）？",
                "让此数码宝贝进化成我方废弃区中拥有“SoC”特征的数码宝贝卡牌（支付其进化费用）？",
        ),
        DIGIVOLVE_PICK: PromptRef (
            "Choose the Digimon card with the [SoC] trait in your trash to digivolve into",
                "進化先となる、トラッシュの特徴に「SoC」を持つデジモンカードを選ぶ",
                "選擇要進化成的、我方廢卡區中擁有「SoC」特徵的數碼寶貝卡",
                "选择要进化成的、我方废弃区中拥有“SoC”特征的数码宝贝卡牌",
        ),
    }
    bt17_007("BT17-007") {
        RETURN_PICK: PromptRef (
            "Choose 1 [Garurumon]/[Greymon]/[Omnimon]-name card in your trash to return to the hand",
                "手札に戻す、トラッシュの名称に「ガルルモン」「グレイモン」「オメガモン」のいずれかを含むカードを1枚選ぶ",
                "選擇1張廢卡區中名稱包含「加魯魯獸」「暴龍獸」或「奧米加獸」的卡片放回手牌",
                "选择1张废弃区中名称中包含“加鲁鲁兽”“暴龙兽”或“奥米加兽”的卡牌放回到手牌",
        ),
    }
    bt17_008("BT17-008") {
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with 3000 DP or less to delete (else gain 1 memory)",
                "消滅させるDP3000以下の相手のデジモンを1体選ぶ（消滅しなければメモリー+1）",
                "選擇要消滅的對方 1 隻 DP值3000 以下的數碼寶貝（未消滅則記憶體+1）",
                "选择要消灭的对方 1 只 DP不高于3000 的数码宝贝（未消灭则内存值+1）",
        ),
    }
    bt17_009("BT17-009") {
        GROUP_HYBRID_OR_TEN_WARRIORS: HeadingRef (
            "card with the [Hybrid] or [Ten Warriors] trait",
                "特徴に「ハイブリッド体」/「十闘士」を持つカード",
                "擁有「混合體」/「十鬥士」特徵的卡片",
                "拥有“混合体”/“十斗士”特征的卡牌",
        ),
        GROUP_TAMER_WITH_INHERITED: HeadingRef (
            "Tamer card with inherited effects",
                "進化元効果を持つテイマーカード",
                "持有進化元效果的馴獸師卡",
                "拥有进化源效果的驯兽师卡牌",
        ),
        ADD_HYBRID: PromptRef (
            "Add 1 revealed card with the [Hybrid] or [Ten Warriors] trait to your hand",
                "オープンしたカードから、特徴に[ハイブリッド体]か[十闘士]を持つカードを1枚手札に加える",
                "從翻開的卡片中將 1 張擁有「混合體」或「十鬥士」特徵的卡片加入手牌",
                "从翻开的卡牌中将 1 张拥有“混合体”或“十斗士”特征的卡牌加入手牌",
        ),
        ADD_TAMER: PromptRef (
            "Add 1 revealed Tamer card with inherited effects to your hand",
                "オープンしたカードから、進化元効果を持つテイマーカードを1枚手札に加える",
                "從翻開的卡片中將 1 張持有進化元效果的馴獸師卡加入手牌",
                "从翻开的卡牌中将 1 张拥有进化源效果的驯兽师卡牌加入手牌",
        ),
        PLAY_GATE: PromptRef (
            "Play 1 Tamer card with inherited effects from your hand without paying the cost?",
                "進化元効果を持つテイマーカードを、手札からコストを支払わず1枚登場させる？",
                "從我方手牌，不需耗費消耗值登場 1 張持有進化元效果的馴獸師卡？",
                "从我方手牌，不支付费用登场 1 张拥有进化源效果的驯兽师卡牌？",
        ),
    }
    bt17_010("BT17-010") {
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with 4000 DP or less to delete (if this effect did not delete, this Digimon gets +3000 DP for the turn)",
                "消滅させるDP4000以下の相手のデジモンを1体選ぶ（この効果で消滅しなければターン終了までこのデジモンをDP+3000）",
                "選擇要消滅的 1 隻 DP值4000 以下的對方數碼寶貝（若以此效果沒有消滅，則此數碼寶貝這個回合DP值+3000）",
                "选择要消灭的 1 只 DP不高于4000 的对方数码宝贝（若通过此效果没有消灭，则此数码宝贝本回合DP+3000）",
        ),
    }
    bt17_011("BT17-011") {
        JUMP_GATE: PromptRef (
            "Digivolve this Digimon into [AncientGreymon] in your hand for a digivolution cost of 3, ignoring its digivolution requirements (delete it at the end of this turn)?",
                "このデジモンを手札の「エンシェントグレイモン」に進化条件を無視して進化コスト3で進化させる（このターン終了時、このデジモンを消滅させる）？",
                "將此數碼寶貝無視進化條件耗費進化消耗值 3 進化成手牌中的「古代暴龍獸」（在這個回合結束時消滅）？",
                "将此数码宝贝无视进化条件支付 3 费用进化成手牌中的“古代暴龙兽”（本回合结束时消灭）？",
        ),
        JUMP_PICK: PromptRef (
            "Choose the [AncientGreymon] in your hand to digivolve into",
                "進化先の手札の[エンシェントグレイモン]を選ぶ",
                "選擇要進化成的手牌中的「古代暴龍獸」",
                "选择要进化成的手牌中的「古代暴龙兽」",
        ),
    }
    bt17_012("BT17-012") {
        DIGIVOLVE_GATE: PromptRef (
            "Digivolve this Digimon into a Digimon card with the [Hybrid] trait in your hand (digivolution cost reduced by 1)?",
                "このデジモンを手札の特徴に[ハイブリッド体]を持つデジモンカードに進化コスト-1で進化させる？",
                "讓此數碼寶貝以進化消耗值-1進化成手牌中擁有「混合體」特徵的數碼寶貝卡？",
                "让此数码宝贝以进化费用-1进化成手牌中拥有“混合体”特征的数码宝贝卡牌？",
        ),
        DIGIVOLVE_PICK: PromptRef (
            "Choose the Digimon card with the [Hybrid] trait in your hand to digivolve into",
                "進化先の手札の特徴に[ハイブリッド体]を持つデジモンカードを選ぶ",
                "選擇要進化成的手牌中擁有「混合體」特徵的數碼寶貝卡",
                "选择要进化成的手牌中拥有“混合体”特征的数码宝贝卡牌",
        ),
    }
    bt17_013("BT17-013") {
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with 6000 DP or less to delete (if this effect did not delete, this Digimon gains ＜Security A. +1＞ for the turn)",
                "消滅させるDP6000以下の相手のデジモンを1体選ぶ（この効果で消滅しなければターン終了までこのデジモンが≪Sアタック+1≫を得る）",
                "選擇要消滅的 1 隻 DP值6000 以下的對方數碼寶貝（若以此效果沒有消滅，則此數碼寶貝這個回合獲得《S攻擊+1》）",
                "选择要消灭的 1 只 DP不高于6000 的对方数码宝贝（若通过此效果没有消灭，则此数码宝贝本回合获得《安防攻击+1》）",
        ),
        UNSUSPEND_GATE: PromptRef (
            "Unsuspend this Digimon with [Gallantmon] in its name?",
                "名称に[デュークモン]を含むこのデジモンをアクティブにする？",
                "讓此名稱包含「紅蓮騎士獸」的數碼寶貝置為活動狀態？",
                "让此名称中包含“公爵兽”的数码宝贝转换为活跃状态？",
        ),
    }
    bt17_014("BT17-014") {
        HAND_MAIN_GATE: PromptRef (
            "Place 1 [Agunimon] and 1 [BurningGreymon] from your trash under 1 of your [Takuya Kanbara]s to digivolve it into this card as if that card is a level 4 red Digimon for a digivolution cost of 3?",
                "自分のトラッシュの「アグニモン」1枚と「ヴリトラモン」1枚を自分の「神原拓也」1体の下に置いて、そのテイマーを赤のLv.4のデジモンとして扱いこのカードに進化コスト3で進化させる？",
                "將我方廢卡區的 1 張「火神獸」與 1 張「炎龍獸」置於我方 1 隻「神原拓也」下面，使該馴獸師作為紅色Lv.4數碼寶貝耗費進化消耗值3進化成這張卡片？",
                "将我方废弃区的 1 张“火神兽”与 1 张“炎龙兽”置于我方 1 张“神原拓也”下方，并将该驯兽师视为Lv.4的红色数码宝贝，支付3费用进化成此卡牌？",
        ),
        HOST_PICK: PromptRef (
            "Choose 1 of your [Takuya Kanbara]s to place [Agunimon] and [BurningGreymon] under and digivolve",
                "[アグニモン]と[ヴリトラモン]を下に置いて進化させる、自分の[神原拓也]を1体選ぶ",
                "選擇要將「火神獸」與「炎龍獸」置於其下並進化的我方 1 隻「神原拓也」",
                "选择要将“火神兽”与“炎龙兽”置于其下并进化的我方 1 张“神原拓也”",
        ),
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with 6000 DP or less to delete",
                "消滅させる相手のDP6000以下のデジモンを1体選ぶ",
                "選擇要消滅的對方 1 隻 DP值6000 以下的數碼寶貝",
                "选择要消灭的对方 1 只 DP不高于6000 的数码宝贝",
        ),
    }
    bt17_015("BT17-015") {
        MODE_PROMPT: PromptRef (
            "Activate 1 of WarGreymon's effects",
                "ウォーグレイモンの効果を1つ発動する",
                "發動「戰鬥暴龍獸」的其中 1 項效果",
                "发动“战斗暴龙兽”的其中 1 个效果",
        ),
        MODE_DELETE: PromptRef (
            "Delete 1 of your opponent's Digimon with 8000 DP or less",
                "DP8000以下の相手のデジモン1体を消滅させる",
                "消滅對方1隻DP值8000以下的數碼寶貝",
                "消灭对方1只DP不高于8000的数码宝贝",
        ),
        MODE_GABUMON_JUMP: PromptRef (
            "1 of your [Gabumon] may digivolve into [MetalGarurumon] in the hand, ignoring digivolution requirements and without paying the cost",
                "自分の「ガブモン」1体を手札の「メタルガルルモン」に進化条件を無視してコストを支払わずに進化できる",
                "我方1隻「加布獸」可無視進化條件，不需耗費消耗值即可進化成手牌中的「鋼鐵加魯魯獸」",
                "可以将我方1只「加布兽」无视进化条件且不支付费用进化成手牌中的「钢铁加鲁鲁兽」",
        ),
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with 8000 DP or less to delete",
                "消滅させるDP8000以下の相手のデジモンを1体選ぶ",
                "選擇要消滅的 1 隻 DP值8000以下的對方數碼寶貝",
                "选择要消灭的 1 只 DP不高于8000的对方数码宝贝",
        ),
        GABUMON_PICK: PromptRef (
            "Choose 1 of your [Gabumon] to digivolve into [MetalGarurumon] in the hand, ignoring digivolution requirements and without paying the cost",
                "手札の[メタルガルルモン]に進化条件を無視してコストを支払わずに進化させる、自分の[ガブモン]を1体選ぶ",
                "選擇我方 1 隻「加布獸」，無視進化條件且不需耗費消耗值進化成手牌中的「鋼鐵加魯魯獸」",
                "选择我方 1 只“加布兽”，无视进化条件且不支付费用进化成手牌中的“钢铁加鲁鲁兽”",
        ),
        METALGARURUMON_PICK: PromptRef (
            "Choose the [MetalGarurumon] in your hand to digivolve into",
                "進化先の手札の[メタルガルルモン]を選ぶ",
                "選擇要進化成的手牌中的「鋼鐵加魯魯獸」",
                "选择要进化成的手牌中的「钢铁加鲁鲁兽」",
        ),
    }
    bt17_016("BT17-016") {
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with 8000 DP or less to delete (if this effect did not delete, this Digimon gets +3000 DP and gains ＜Blocker＞ until the end of your opponent's turn)",
                "消滅させるDP8000以下の相手のデジモンを1体選ぶ（この効果で消滅しなければ相手のターン終了までこのデジモンをDP+3000し、≪ブロッカー≫を得る）",
                "選擇要消滅的 1 隻 DP值8000 以下的對方數碼寶貝（若以此效果沒有消滅，則在對方回合結束前此數碼寶貝DP值+3000並獲得《格擋》）",
                "选择要消灭的 1 只 DP不高于8000 的对方数码宝贝（若通过此效果没有消灭，则直到对方的回合结束为止此数码宝贝DP+3000并获得《阻挡者》）",
        ),
    }
    bt17_017("BT17-017") {
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with DP equal to or less than this Digimon's to delete",
                "消滅させる、このデジモン以下のDPの相手のデジモンを1体選ぶ",
                "選擇要消滅的對方 1 隻 DP值低於等於此數碼寶貝 DP值的數碼寶貝",
                "选择要消灭的对方 1 只 DP不高于此数码宝贝 DP的数码宝贝",
        ),
        RETURN_TAMER_PICK: PromptRef (
            "Choose 1 Tamer card in your trash to return to the hand",
                "自分のトラッシュから、手札に戻すテイマーカード1枚を選ぶ",
                "選擇我方廢卡區中要放回手牌的 1 張馴獸師卡",
                "选择我方废弃区中要放回到手牌中的 1 张驯兽师卡牌",
        ),
        RETURN_HYBRID_PICK: PromptRef (
            "Choose 1 [Hybrid]-trait Digimon card in your trash to return to the hand",
                "自分のトラッシュから、手札に戻す特徴に「ハイブリッド体」を持つデジモンカード1枚を選ぶ",
                "選擇我方廢卡區中要放回手牌的 1 張擁有「混合體」特徵的數碼寶貝卡",
                "选择我方废弃区中要放回到手牌中的 1 张拥有“混合体”特征的数码宝贝卡牌",
        ),
    }
    bt17_018("BT17-018") {
        DELETE_PICK: PromptRef (
            "Choose your opponent's Digimon to delete (up to 15000 DP total)",
                "消滅させる相手のデジモンを選ぶ（合計DP15000まで）",
                "選擇要消滅的對方數碼寶貝（DP值合計至多15000）",
                "选择要消灭的对方数码宝贝（DP合计最高为15000）",
        ),
    }
    bt17_020("BT17-020") {
        GROUP_HYBRID_OR_TEN_WARRIORS: HeadingRef (
            "card with the [Hybrid] or [Ten Warriors] trait",
                "特徴に「ハイブリッド体」/「十闘士」を持つカード",
                "擁有「混合體」/「十鬥士」特徵的卡片",
                "拥有“混合体”/“十斗士”特征的卡牌",
        ),
        GROUP_TAMER_WITH_INHERITED: HeadingRef (
            "Tamer card with inherited effects",
                "進化元効果を持つテイマーカード",
                "持有進化元效果的馴獸師卡",
                "拥有进化源效果的驯兽师卡牌",
        ),
        ADD_HYBRID: PromptRef (
            "Add 1 revealed card with the [Hybrid] or [Ten Warriors] trait to your hand",
                "オープンしたカードから、特徴に[ハイブリッド体]か[十闘士]を持つカードを1枚手札に加える",
                "從翻開的卡片中將 1 張擁有「混合體」或「十鬥士」特徵的卡片加入手牌",
                "从翻开的卡牌中将 1 张拥有“混合体”或“十斗士”特征的卡牌加入手牌",
        ),
        ADD_TAMER: PromptRef (
            "Add 1 revealed Tamer card with inherited effects to your hand",
                "オープンしたカードから、進化元効果を持つテイマーカードを1枚手札に加える",
                "從翻開的卡片中將 1 張具有進化元效果的馴獸師卡加入手牌",
                "从翻开的卡牌中将 1 张拥有进化源效果的驯兽师卡牌加入手牌",
        ),
        PLAY_GATE: PromptRef (
            "Play 1 Tamer card with inherited effects from your hand with the play cost reduced by 2?",
                "自分の手札から、進化元効果を持つテイマーカード1枚を支払う登場コスト-2で登場させる？",
                "從我方手牌中，以耗費登場消耗值 -2 登場 1 張持有進化元效果的馴獸師卡？",
                "从我方手牌中，以需支付的登场费用 -2 登场 1 张拥有进化源效果的驯兽师卡牌？",
        ),
        PLAY_PICK: PromptRef (
            "Choose 1 Tamer card with inherited effects in your hand to play (play cost reduced by 2)",
                "自分の手札から、登場させる進化元効果を持つテイマーカード1枚を選ぶ（支払う登場コスト-2）",
                "選擇我方手牌中要登場的 1 張持有進化元效果的馴獸師卡（耗費登場消耗值 -2）",
                "选择我方手牌中要登场的 1 张拥有进化源效果的驯兽师卡牌（需支付的登场费用 -2）",
        ),
    }
    bt17_021("BT17-021") {
        COST_GATE: PromptRef (
            "Place 1 [Seasarmon] or level 3 blue Digimon card from your hand as this Digimon's bottom digivolution card to ＜Draw 1＞?",
                "自分の手札から[シーサモン]か青のLv.3のデジモンカードを1枚、このデジモンの進化元の下に置いて、≪1ドロー≫する？",
                "將我方手牌1張「石獅獸」或藍色Lv.3數碼寶貝卡放置在此數碼寶貝的進化元下面，並《1抽》？",
                "将我方手牌1张“风狮兽”或Lv.3的蓝色数码宝贝卡牌置于此数码宝贝的进化源最下方，并《抽1张卡》？",
        ),
        PLACE_PICK: PromptRef (
            "Choose 1 [Seasarmon] or level 3 blue Digimon card in your hand to place as this Digimon's bottom digivolution card",
                "このデジモンの進化元の下に置く、自分の手札の[シーサモン]または青のLv.3のデジモンカードを1枚選ぶ",
                "選擇要放置在此數碼寶貝進化元下面的我方 1 張手牌「石獅獸」或藍色 Lv.3數碼寶貝卡",
                "选择要置于此数码宝贝进化源最下方的我方 1 张手牌“风狮兽”或 Lv.3的蓝色数码宝贝卡牌",
        ),
    }
    bt17_022("BT17-022") {
        JUMP_GATE: PromptRef (
            "Digivolve this Digimon into [AncientGarurumon] in your hand for a digivolution cost of 3, ignoring its digivolution requirements (it will be deleted at end of turn)?",
                "このデジモンを手札の[エンシェントガルルモン]に進化条件を無視して進化コスト3で進化させる（このターンの終わりに消滅）？",
                "讓此數碼寶貝無視進化條件、耗費進化消耗值3進化成手牌中的「古代加魯魯獸」（這個回合結束時消滅）？",
                "让此数码宝贝无视进化条件、支付进化费用3进化成手牌中的“古代加鲁鲁兽”（本回合结束时消灭）？",
        ),
        JUMP_PICK: PromptRef (
            "Choose the [AncientGarurumon] in your hand to digivolve into",
                "進化先の手札の[エンシェントガルルモン]を選ぶ",
                "選擇要進化成的手牌中的「古代加魯魯獸」",
                "选择要进化成的手牌中的“古代加鲁鲁兽”",
        ),
    }
    bt17_023("BT17-023") {
        DIGIVOLVE_GATE: PromptRef (
            "Digivolve this Digimon into a Digimon card with the [Hybrid] trait in your hand (digivolution cost reduced by 1)?",
                "このデジモンを手札の特徴に「ハイブリッド体」を持つデジモンカードに支払う進化コスト-1で進化させる？",
                "將此數碼寶貝以耗費進化消耗值 -1 進化成手牌中擁有「混合體」特徵的數碼寶貝卡？",
                "将此数码宝贝以需支付的进化费用 -1 进化成手牌中拥有“混合体”特征的数码宝贝卡牌？",
        ),
        DIGIVOLVE_PICK: PromptRef (
            "Choose the Digimon card with the [Hybrid] trait in your hand to digivolve into",
                "進化先の手札の特徴に「ハイブリッド体」を持つデジモンカードを選ぶ",
                "選擇要進化成的手牌中擁有「混合體」特徵的數碼寶貝卡",
                "选择要进化成的手牌中拥有“混合体”特征的数码宝贝卡牌",
        ),
    }
    bt17_024("BT17-024") {
        COST_GATE: PromptRef (
            "Place 1 level 3 blue Digimon card from your hand as this Digimon's bottom digivolution card to give 1 of your Digimon ＜Jamming＞ for the turn?",
                "自分の手札から青のLv.3のデジモンカードを1枚、このデジモンの進化元の下に置いて、このターン自分のデジモン1体に≪ジャミング≫を与える？",
                "將我方手牌1張藍色Lv.3數碼寶貝卡放置在此數碼寶貝的進化元下面，使我方1隻數碼寶貝這個回合獲得《干擾》？",
                "将我方手牌1张Lv.3的蓝色数码宝贝卡牌置于此数码宝贝的进化源最下方，使我方1只数码宝贝本回合获得《干扰》？",
        ),
        PLACE_PICK: PromptRef (
            "Choose 1 level 3 blue Digimon card in your hand to place as this Digimon's bottom digivolution card",
                "このデジモンの進化元の下に置く、自分の手札の青のLv.3のデジモンカードを1枚選ぶ",
                "選擇要放置在此數碼寶貝進化元下面的我方 1 張手牌藍色 Lv.3數碼寶貝卡",
                "选择要置于此数码宝贝进化源最下方的我方 1 张手牌 Lv.3的蓝色数码宝贝卡牌",
        ),
        JAMMING_PICK: PromptRef (
            "Choose 1 of your Digimon to gain ＜Jamming＞ for the turn",
                "このターン≪ジャミング≫を得る自分のデジモンを1体選ぶ",
                "選擇我方 1 隻數碼寶貝，這個回合獲得《干擾》",
                "选择我方 1 只数码宝贝，本回合获得《干扰》",
        ),
    }
    bt17_025("BT17-025") {
        PLAY_GATE: PromptRef (
            "Play 1 level 3 blue or purple Digimon card from your trash or 1 of your Digimon's digivolution cards without paying the cost, then return that Digimon to the hand at the end of your opponent's next turn?",
                "自分のトラッシュか自分のデジモンの進化元から、青か紫のLv.3デジモンカードを1枚コストを支払わず登場させ、次の相手のターン終了時にそのデジモンを手札に戻す？",
                "從我方廢卡區或我方數碼寶貝的進化元中，不需耗費消耗值登場1張藍色或紫色Lv.3的數碼寶貝卡，在下一個對方回合結束時將該數碼寶貝放回手牌？",
                "从我方废弃区或我方数码宝贝的进化源中，不支付费用登场1张Lv.3的蓝色或紫色数码宝贝卡牌，当下个对方的回合结束时将该数码宝贝放回到手牌中？",
        ),
        PLAY_PICK: PromptRef (
            "Choose a level 3 blue or purple Digimon to play for free",
                "登場させる青か紫のLv.3デジモンを1枚選ぶ",
                "選擇要不需耗費消耗值登場的 1 隻藍色或紫色 Lv.3 數碼寶貝",
                "选择要不支付费用登场的 1 只蓝色或紫色 Lv.3 数码宝贝",
        ),
        BOUNCE_PICK: PromptRef (
            "Choose 1 of your opponent's level 3 Digimon to return to the hand",
                "手札に戻す相手のLv.3のデジモンを1体選ぶ",
                "選擇要放回手牌的 1 隻對方 Lv.3 數碼寶貝",
                "选择要放回手牌的 1 只对方 Lv.3 数码宝贝",
        ),
    }
    bt17_026("BT17-026") {
        HAND_MAIN_GATE: PromptRef (
            "Place 1 [Lobomon] and 1 [KendoGarurumon] from your trash under 1 of your [Koji Minamoto]s to digivolve it into this card as if that card is a level 4 blue Digimon for a digivolution cost of 3?",
                "自分のトラッシュから、「ヴォルフモン」と「ガルムモン」1枚ずつを自分の「源輝二」1体の下に置いて、そのテイマーを青のLv.4のデジモンとして扱いこのカードに進化コスト3で進化させる？",
                "從我方廢卡區中，將「野狼獸」和「銀狼獸」各1張放置在我方1隻「源輝二」的下面，使該馴獸師作為藍色Lv.4數碼寶貝耗費進化消耗值3進化成這張卡片？",
                "从我方的废弃区中，将1张“野狼兽”和1张“加鲁姆兽”置于我方1张“源辉二”的下方，并将该驯兽师视为Lv.4的蓝色数码宝贝，支付3费用进化成此卡牌？",
        ),
        HOST_PICK: PromptRef (
            "Choose 1 of your [Koji Minamoto]s to place [Lobomon] and [KendoGarurumon] under and digivolve",
                "[ヴォルフモン]と[ガルムモン]を下に置いて進化させる、自分の[源輝二]を1体選ぶ",
                "選擇要將「野狼獸」與「銀狼獸」置於其下並進化的我方 1 隻「源輝二」",
                "选择要将“野狼兽”与“加鲁姆兽”置于其下并进化的我方 1 张“源辉二”",
        ),
        RETURN_GATE: PromptRef (
            "Return 1 card with the [Hybrid] trait from this Digimon's digivolution cards to the hand to prevent 1 of your opponent's Digimon or Tamers from suspending until the end of their turn?",
                "このデジモンの進化元から特徴に「ハイブリッド体」を持つカード1枚を手札に戻して、相手のターン終了まで相手のデジモン/テイマー1体をレストできなくする？",
                "從此數碼寶貝的進化元中將 1 張擁有「混合體」特徵的卡片放回手牌，使對方 1 隻數碼寶貝或馴獸師在對方回合結束前無法休息？",
                "从此数码宝贝的进化源中将 1 张拥有“混合体”特征的卡牌放回到手牌中，使对方 1 只数码宝贝或驯兽师直到对方的回合结束为止无法转换为休息状态？",
        ),
        RETURN_PICK: PromptRef (
            "Choose 1 card with the [Hybrid] trait from this Digimon's digivolution cards to return to the hand",
                "このデジモンの進化元から、手札に戻す特徴に「ハイブリッド体」を持つカード1枚を選ぶ",
                "選擇此數碼寶貝的進化元中要放回手牌的 1 張擁有「混合體」特徵的卡片",
                "选择此数码宝贝的进化源中要放回到手牌中的 1 张拥有“混合体”特征的卡牌",
        ),
        RESTRICT_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon or Tamers that can't suspend until the end of their turn",
                "相手のターン終了まで、レストできなくする相手のデジモン/テイマー1体を選ぶ",
                "選擇 1 隻對方的數碼寶貝或馴獸師，直到對方回合結束無法休息",
                "选择 1 只对方的数码宝贝或驯兽师，直到对方的回合结束无法转换为休息状态",
        ),
        BOUNCE_PICK: PromptRef (
            "Choose 1 of your opponent's level 4 or lower Digimon to return to the hand",
                "手札に戻す相手のLv.4以下のデジモンを1体選ぶ",
                "選擇要放回手牌的對方 1 隻 Lv.4 以下的數碼寶貝",
                "选择要放回到其手牌中的对方 1 只等级不高于 Lv.4 的数码宝贝",
        ),
    }
    bt17_027("BT17-027") {
        MODE_PROMPT: PromptRef (
            "Activate which effect?",
                "どちらの効果を発揮する？",
                "發動哪一個效果？",
                "发动哪一个效果？",
        ),
        MODE_CANT_SUSPEND: PromptRef (
            "1 of your opponent's Digimon or Tamers can't suspend until the end of their turn",
                "相手のターン終了まで、相手のデジモン/テイマー1体はレストできない",
                "在對方回合結束前，對方1隻數碼寶貝/馴獸師無法休息",
                "直到对方的回合结束为止，对方的1只数码宝贝/驯兽师无法转换为休息状态",
        ),
        MODE_AGUMON_TO_WARGREYMON: PromptRef (
            "1 of your [Agumon] may digivolve into [WarGreymon] in the hand, ignoring digivolution requirements and without paying the cost",
                "自分の「アグモン」1体を手札の「ウォーグレイモン」に進化条件を無視してコストを支払わずに進化できる",
                "我方1隻「亞古獸」可無視進化條件，不需耗費消耗值即可進化成手牌中的「戰鬥暴龍獸」",
                "可以将我方1只「亚古兽」无视进化条件且不支付费用进化成手牌中的「战斗暴龙兽」",
        ),
        CANT_SUSPEND_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon or Tamers to prevent it from suspending until the end of their turn",
                "相手のデジモンかテイマーを1体選び、相手のターン終了までレストできなくする",
                "選擇 1 隻對方數碼寶貝或馴獸師，使其在對方回合結束前無法休息",
                "选择 1 只对方数码宝贝或驯兽师，使其直到对方的回合结束为止无法转换为休息状态",
        ),
        AGUMON_SOURCE_PICK: PromptRef (
            "Choose 1 of your [Agumon] to digivolve into [WarGreymon] in your hand (ignoring digivolution requirements and without paying the cost)",
                "手札の[ウォーグレイモン]に、進化条件を無視しコストを支払わずに進化させる自分の[アグモン]を1体選ぶ",
                "選擇我方 1 隻「亞古獸」，無視進化條件且不需耗費消耗值進化成手牌的「戰鬥暴龍獸」",
                "选择我方 1 只“亚古兽”，无视进化条件且不支付费用进化成手牌的“战斗暴龙兽”",
        ),
        WARGREYMON_PICK: PromptRef (
            "Choose the [WarGreymon] in your hand to digivolve into",
                "進化先となる手札の[ウォーグレイモン]を選ぶ",
                "選擇要進化成的手牌「戰鬥暴龍獸」",
                "选择要进化成的手牌「战斗暴龙兽」",
        ),
    }
    bt17_028("BT17-028") {
        BOUNCE_LOWEST: PromptRef (
            "Choose 1 of your opponent's lowest-level Digimon to return to the hand",
                "手札に戻す、最もLv.の低い相手のデジモンを1体選ぶ",
                "選擇要放回手牌的、Lv.最低的對方數碼寶貝 1 隻",
                "选择要放回手牌的、Lv.最低的对方数码宝贝 1 只",
        ),
        RETURN_GATE: PromptRef (
            "Return 1 Tamer card and 1 [Hybrid] trait Digimon card from your trash to the hand?",
                "トラッシュからテイマーカード1枚と特徴に「ハイブリッド体」を持つデジモンカード1枚を手札に戻す？",
                "從廢卡區將 1 張馴獸師卡與 1 張擁有「混合體」特徵的數碼寶貝卡放回手牌？",
                "从废弃区将 1 张驯兽师卡牌与 1 张拥有“混合体”特征的数码宝贝卡牌放回手牌？",
        ),
        GROUP_TAMER: HeadingRef (
            "Tamer card", "テイマーカード", "馴獸師卡", "驯兽师卡牌",
        ),
        GROUP_HYBRID: HeadingRef (
            "Hybrid", "ハイブリッド体", "混合體", "混合体",
        ),
        PLAY_TAMER_PICK: PromptRef (
            "Choose the Tamer card in your hand to play for free",
                "コストを支払わず登場させるテイマーカードを選ぶ",
                "選擇要不需耗費消耗值登場的馴獸師卡",
                "选择要不支付费用登场的驯兽师卡牌",
        ),
    }
    bt17_029("BT17-029") {
        COST_GATE: PromptRef (
            "Suspend 1 of your yellow Tamers to draw 1?",
                "自分の黄色のテイマー1体をレストさせて、1枚引く？",
                "使我方 1 隻黃色馴獸師休息，並抽取 1 張卡片？",
                "将我方 1 张黄色驯兽师转换为休息状态，并抽取 1 张卡牌？",
        ),
        SUSPEND_TAMER: PromptRef (
            "Choose 1 of your yellow Tamers to suspend (cost) to draw 1 card",
                "1枚引くため、コストとしてレストさせる自分の黄色のテイマー1体を選ぶ",
                "選擇我方 1 隻黃色馴獸師休息作為代價，並抽取 1 張卡片",
                "选择我方 1 张黄色驯兽师转换为休息状态作为代价，并抽取 1 张卡牌",
        ),
    }
    bt17_030("BT17-030") {
        PLACE_LEON_GATE: PromptRef (
            "Place 1 [Leon Alexander] from your hand as this Digimon's bottom digivolution card (then gain 1 memory if you have 3 or more security cards, or ＜Recovery +1 (Deck)＞ if you have 2 or fewer)?",
                "自分の手札の[レオン アレクサンダー]1枚をこのデジモンの進化元の下に置く（自分のセキュリティが3枚以上ならメモリー+1、2枚以下なら≪リカバリー+1《デッキ》≫）？",
                "將我方手牌中 1 張「列昂・亞歷山大」放置在此數碼寶貝進化元下面（若我方安全區卡片有3張以上，記憶體+1；2張以下則《復活+1《卡組》》）？",
                "将我方手牌中 1 张“列昂·亚历山大”置于此数码宝贝进化源最下方（若我方持有3张或更多安防卡牌，内存值+1；不多于2张则《恢复+1〈卡组〉》）？",
        ),
        PLACE_LEON_PICK: PromptRef (
            "Choose the [Leon Alexander] in your hand to place as this Digimon's bottom digivolution card",
                "このデジモンの進化元の下に置く、自分の手札の[レオン アレクサンダー]を選ぶ",
                "選擇要放置在此數碼寶貝進化元下面的手牌「列昂・亞歷山大」",
                "选择要置于此数码宝贝进化源最下方的手牌“列昂·亚历山大”",
        ),
    }
    bt17_031("BT17-031") {
        GROUP_NAMED_DIGIMON: HeadingRef (
            "Digimon card with [Kyubimon], [Taomon] or [Sakuyamon] in its name",
                "名称に「キュウビモン」/「タオモン」/「サクヤモン」を含むデジモンカード",
                "名稱包含「九尾狐獸」/「祭師獸」/「沙古牙獸」的數碼寶貝卡",
                "名称中包含“九尾兽”/“道士兽”/“咲耶兽”的数码宝贝卡牌",
        ),
        GROUP_RIKA_OR_OPTION: HeadingRef (
            "[Rika Nonaka] or 1 Option card with a cost of 2 or more",
                "「牧野留姫」か使用コスト2以上のオプションカード",
                "「牧野留姬」或消耗值2以上的行動卡",
                "“牧野留姫”或费用为2或更高的选项卡牌",
        ),
        ADD_NAMED: PromptRef (
            "Add 1 revealed Digimon card with [Kyubimon], [Taomon] or [Sakuyamon] in its name to your hand",
                "オープンしたカードから、名称に「キュウビモン」「タオモン」「サクヤモン」を含むデジモンカードを1枚手札に加える",
                "從翻開的卡片中將 1 張名稱包含「九尾狐獸」「祭師獸」「沙古牙獸」的數碼寶貝卡加入手牌",
                "从翻开的卡牌中将 1 张名称中包含“九尾兽”“道士兽”“咲耶兽”的数码宝贝卡牌加入手牌",
        ),
        ADD_RIKA_OR_OPTION: PromptRef (
            "Add 1 revealed [Rika Nonaka], or 1 Option card with a cost of 2 or more, to your hand",
                "オープンしたカードから、「牧野留姫」1枚か使用コスト2以上のオプションカード1枚を手札に加える",
                "從翻開的卡片中將 1 張「牧野留姬」或 1 張消耗值2以上的行動卡加入手牌",
                "从翻开的卡牌中将 1 张“牧野留姫”或1张费用为2或更高的选项卡牌加入手牌",
        ),
        SECA_MINUS: PromptRef (
            "Choose 1 of your opponent's Digimon to gain ＜Security A. -1＞ until the end of their turn",
                "相手のターン終了まで≪Sアタック-1≫を得る相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝，獲得《S攻擊-1》直到對方回合結束",
                "选择 1 只对方数码宝贝，获得《安防攻击-1》直到对方的回合结束",
        ),
    }
    bt17_032("BT17-032") {
        PLAY_RIKA_GATE: PromptRef (
            "Play 1 [Rika Nonaka] from your hand without paying the cost?",
                "コストを支払わず、自分の手札の「牧野留姫」1枚を登場させる？",
                "不需耗費消耗值，從我方手牌登場 1 張「牧野留姬」？",
                "不支付费用，从我方手牌登场 1 张“牧野留姫”？",
        ),
        PLAY_RIKA_PICK: PromptRef (
            "Choose 1 [Rika Nonaka] in your hand to play without paying the cost",
                "自分の手札から、コストを支払わずに登場させる「牧野留姫」1枚を選ぶ",
                "選擇我方手牌中要不需耗費消耗值登場的 1 張「牧野留姬」",
                "选择我方手牌中要不支付费用登场的 1 张“牧野留姫”",
        ),
    }
    bt17_033("BT17-033") {
        COST_GATE: PromptRef (
            "Suspend 1 of your yellow Tamers to give this Digimon +3000 DP for the turn?",
                "自分の黄色のテイマー1体をレストさせて、このデジモンをこのターンDP+3000する？",
                "使我方1隻黃色馴獸師休息，使此數碼寶貝這個回合DP值+3000？",
                "将我方1张黄色驯兽师转换为休息状态，使此数码宝贝本回合DP+3000？",
        ),
        SUSPEND_TAMER: PromptRef (
            "Choose 1 of your yellow Tamers to suspend (cost) so this Digimon gets +3000 DP for the turn",
                "このターン、このデジモンをDP+3000するため、コストとしてレストさせる自分の黄のテイマーを1体選ぶ",
                "選擇要作為費用使其休息的我方 1 隻黃色馴獸師，使此數碼寶貝這個回合 DP值+3000",
                "选择要作为费用转换为休息状态的我方 1 张黄色驯兽师，使此数码宝贝本回合 DP+3000",
        ),
    }
    bt17_034("BT17-034") {
        DEBUFF_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to get -3000 DP for the turn",
                "このターンDP-3000する相手のデジモンを1体選ぶ",
                "選擇這個回合DP值-3000的對方數碼寶貝1隻",
                "选择本回合DP-3000的对方数码宝贝1只",
        ),
        SUSPEND_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to suspend",
                "レストさせる相手のデジモンを1体選ぶ",
                "選擇要使其休息的 1 隻對方數碼寶貝",
                "选择要转换为休息状态的 1 只对方数码宝贝",
        ),
    }
    bt17_035("BT17-035") {
        USE_GATE: PromptRef (
            "Use 1 Option card with [Plug-In] in its name or that is yellow, from your hand, with the cost reduced by 2?",
                "自分の手札から、名称に「プラグイン」を含むか黄のオプションカード1枚を支払う使用コスト-2で使用する？",
                "從我方手牌中，以耗費消耗值 -2 使用 1 張名稱包含「外掛程式」或黃色的行動卡？",
                "从我方手牌中，以需支付的费用 -2 使用 1 张名称中包含“插件”或黄色的选项卡牌？",
        ),
        USE_PICK: PromptRef (
            "Choose 1 Option card with [Plug-In] in its name or that is yellow from your hand to use (cost reduced by 2)",
                "自分の手札から、支払う使用コスト-2で使用する名称に「プラグイン」を含むか黄のオプションカード1枚を選ぶ",
                "選擇我方手牌中要使用的 1 張名稱包含「外掛程式」或黃色的行動卡（耗費消耗值 -2）",
                "选择我方手牌中要使用的 1 张名称中包含“插件”或黄色的选项卡牌（需支付的费用 -2）",
        ),
    }
