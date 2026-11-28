    ex3_069("EX3-069") {
        DELAY_GATE: PromptRef (
            "＜Delay＞: trash this card in your battle area to play 1 Digimon card with the [Four Great Dragons] trait from your hand without paying the cost? It can't digivolve to level 7 and is deleted at the end of your opponent's turn.",
                "≪ディレイ≫：バトルエリアのこのカードを破棄して、自分の手札から特徴に「四大竜」を持つデジモンカード1枚をコストを支払わずに登場させる？そのデジモンはLv.7に進化できず、次の相手のターン終了時に消滅する。",
                "《延遲》：廢除我方戰鬥區的此卡片，從我方手牌不需耗費消耗值登場1張擁有「四大龍」特徵的數碼寶貝卡片？該數碼寶貝無法進化到Lv.7，在下一個對方回合結束時消滅。",
                "《延迟》：丢弃我方战斗区的此卡牌，从我方手牌不支付费用登场1张拥有“四大龙”特征的数码宝贝卡牌？该数码宝贝无法进化成Lv.7，当下个对方的回合结束时消灭。",
        ),
        PLAY_PICK: PromptRef (
            "Choose 1 Digimon card with the [Four Great Dragons] trait from your hand to play without paying the cost",
                "自分の手札から、コストを支払わずに登場させる特徴に「四大竜」を持つデジモンカード1枚を選ぶ",
                "從我方手牌選擇1張擁有「四大龍」特徵的數碼寶貝卡片，不需耗費消耗值登場",
                "从我方手牌选择1张拥有“四大龙”特征的数码宝贝卡牌，不支付费用登场",
        ),
    }
    ex3_070("EX3-070") {
        MODE_PICK: PromptRef (
            "Choose 1: suspend 1 opponent Digimon and give 1 of your Digimon ＜Piercing＞ for the turn, or unsuspend 1 of your Digimon",
                "1つ選ぶ：相手のデジモン1体をレストさせ、このターンの間自分のデジモン1体に≪貫通≫を与える、または自分のデジモン1体をアクティブにする",
                "選擇 1 項：使對方 1 隻數碼寶貝休息，並使我方 1 隻數碼寶貝在這個回合獲得《貫通》，或將我方 1 隻數碼寶貝置為活動狀態",
                "选择1项：将对方1只数码宝贝转换为休息状态，并使我方1只数码宝贝在本回合获得《贯通》，或将我方1只数码宝贝转换为活跃状态",
        ),
        MODE_SUSPEND_PIERCE: PromptRef (
            "Suspend 1 opponent Digimon and give 1 of your Digimon ＜Piercing＞ for the turn",
                "相手のデジモン1体をレストさせ、このターンの間自分のデジモン1体に≪貫通≫を与える",
                "使對方 1 隻數碼寶貝休息，並使我方 1 隻數碼寶貝在這個回合獲得《貫通》",
                "将对方1只数码宝贝转换为休息状态，并使我方1只数码宝贝在本回合获得《贯通》",
        ),
        MODE_UNSUSPEND: PromptRef (
            "Unsuspend 1 of your Digimon",
                "自分のデジモン1体をアクティブにする",
                "將我方1隻數碼寶貝置為活動狀態",
                "将我方1只数码宝贝转换为活跃状态",
        ),
        SUSPEND_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to suspend",
                "レストさせる相手のデジモンを1体選ぶ",
                "選擇 1 隻要使其休息的對方數碼寶貝",
                "选择 1 只要转换为休息状态的对方数码宝贝",
        ),
        PIERCING_PICK: PromptRef (
            "Choose 1 of your Digimon to gain ＜Piercing＞ for the turn",
                "このターンの間≪貫通≫を得る自分のデジモンを1体選ぶ",
                "選擇我方 1 隻數碼寶貝在這個回合獲得《貫通》",
                "选择我方1只数码宝贝在本回合获得《贯通》",
        ),
        UNSUSPEND_PICK: PromptRef (
            "Choose 1 of your Digimon to unsuspend",
                "アクティブにする自分のデジモンを1体選ぶ",
                "選擇我方 1 隻數碼寶貝置為活動狀態",
                "选择我方1只数码宝贝转换为活跃状态",
        ),
    }
    ex3_071("EX3-071") {
        DEDIGI_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to ＜De-Digivolve 1＞",
                "≪退化1≫させる相手のデジモンを1体選ぶ",
                "選擇要《退化1》的對方數碼寶貝 1 隻",
                "选择要《退化1》的对方数码宝贝 1 只",
        ),
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with a play cost of 5 or less to delete",
                "消滅させる登場コスト5以下の相手のデジモンを1体選ぶ",
                "選擇要消滅的 1 隻登場消耗值5以下的對方數碼寶貝",
                "选择要消灭的 1 只登场费用不高于5的对方数码宝贝",
        ),
    }
    ex3_072("EX3-072") {
        SACRIFICE_PICK: PromptRef (
            "Choose 1 of your Digimon to delete (the cost)",
                "コストとして消滅させる自分のデジモンを1体選ぶ",
                "選擇要消滅作為代價的我方數碼寶貝 1 隻",
                "选择要消灭作为代价的我方数码宝贝 1 只",
        ),
        DELETE_LE6_PICK: PromptRef (
            "Choose 1 of your opponent's level 6 or lower Digimon to delete",
                "消滅させる相手のLv.6以下のデジモンを1体選ぶ",
                "選擇要消滅的對方Lv.6以下的數碼寶貝 1 隻",
                "选择要消灭的对方等级不高于Lv.6的数码宝贝 1 只",
        ),
        DELETE_LE4_PICK: PromptRef (
            "Choose 1 of your opponent's level 4 or lower Digimon to delete",
                "消滅させる相手のLv.4以下のデジモンを1体選ぶ",
                "選擇要消滅的對方Lv.4以下的數碼寶貝 1 隻",
                "选择要消灭的对方等级不高于Lv.4的数码宝贝 1 只",
        ),
        SECURITY_GATE: PromptRef (
            "Play 1 [Guilmon] from your trash without paying the cost?",
                "自分のトラッシュから「ギルモン」1枚をコストを支払わず登場させる？",
                "從我方廢卡區不需耗費消耗值登場1張「基爾獸」？",
                "从我方废弃区不支付费用登场1张「基尔兽」？",
        ),
    }
    ex3_073("EX3-073") {
        SUPPRESS_GATE: PromptRef (
            "Return 1 [Imperialdramon: Dragon Mode] from this Digimon's digivolution cards to the bottom of its owner's deck so none of your opponent's [Security] effects can activate this turn?",
                "このデジモンの進化元から「インペリアルドラモン：ドラゴンモード」を1枚デッキの下に戻して、このターン相手の【セキュリティ】効果全てを発揮させない？",
                "將此數碼寶貝進化元中 1 張「帝皇龍甲獸：龍型態」放回卡組下面，使這個回合對方的【安全區】效果全部不會發揮？",
                "将此数码宝贝进化源中 1 张“帝皇龙甲兽：龙形态”放回到卡组最下方，使本回合对方的所有【安防】效果不发动？",
        ),
        SUPPRESS_COST_PICK: PromptRef (
            "Choose 1 [Imperialdramon: Dragon Mode] from this Digimon's digivolution cards to return to the bottom of its owner's deck",
                "デッキの下に戻す、このデジモンの進化元の「インペリアルドラモン：ドラゴンモード」1枚を選ぶ",
                "選擇此數碼寶貝進化元中要放回卡組下面的 1 張「帝皇龍甲獸：龍型態」",
                "选择此数码宝贝进化源中要放回到卡组最下方的1张“帝皇龙甲兽：龙形态”",
        ),
        PLAY_WORMMON_GATE: PromptRef (
            "Play 1 [Wormmon] from your trash without paying the cost?",
                "自分のトラッシュから「ワームモン」を1枚コストを支払わずに登場させる？",
                "從我方廢卡區不需耗費消耗值登場 1 張「蟲蟲獸」？",
                "从我方废弃区不支付费用登场1张“虫虫兽”？",
        ),
        PLAY_VEEMON_GATE: PromptRef (
            "Play 1 [Veemon] from your trash without paying the cost?",
                "自分のトラッシュから「ブイモン」を1枚コストを支払わずに登場させる？",
                "從我方廢卡區不需耗費消耗值登場 1 張「V仔獸」？",
                "从我方废弃区不支付费用登场1张“V仔兽”？",
        ),
    }
    ex3_074("EX3-074") {
        PLACE_PICK: PromptRef (
            "Choose up to 1 green or blue Digimon card with [Dramon] in its name from your hand to place as this Digimon's bottom digivolution card",
                "このデジモンの進化元の下に置く、名称に「ドラモン」を含む緑か青のデジモンカードを自分の手札から1枚まで選ぶ",
                "從我方手牌中選擇至多 1 張名稱包含「龍獸」的綠色或藍色數碼寶貝卡，放置在此數碼寶貝的進化元最下面",
                "从我方的手牌中选择最多 1 张名称中包含“龙兽”的绿色或蓝色数码宝贝卡牌，置于此数码宝贝的进化源最下方",
        ),
        PLAY_PICK: PromptRef (
            "If this Digimon DNA digivolved, choose up to 1 green or blue Digimon card with [Dramon] in its name and 12000 DP or less from your hand to play without paying the cost",
                "ジョグレス進化していたとき、コストを支払わず登場させる、DP12000以下の名称に「ドラモン」を含む緑か青のデジモンカードを自分の手札から1枚まで選ぶ",
                "合體進化時，從我方手牌中選擇至多 1 張DP值12000以下、名稱包含「龍獸」的綠色或藍色數碼寶貝卡，不需耗費消耗值登場",
                "当进行了合步进化时，从我方的手牌中选择最多 1 张DP不高于12000、名称中包含“龙兽”的绿色或蓝色数码宝贝卡牌，不支付费用登场",
        ),
        SUSPEND_OPP_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to suspend",
                "レストさせる相手のデジモンを1体選ぶ",
                "選擇 1 隻要使其休息的對方數碼寶貝",
                "选择 1 只要转换为休息状态的对方数码宝贝",
        ),
    }
    ex4_008("EX4-008") {
        RETURN_PICK: PromptRef (
            "Choose 1 Guilmon or 1 card with [Growlmon] or [Gallantmon] in its name in your trash to return to your hand, or skip",
                "手札に戻す、自分のトラッシュの「ギルモン」か名称に「グラウモン」か「デュークモン」を含むカード1枚を選ぶ（戻さないこともできる）",
                "選擇我方廢卡區中要放回手牌的 1 張「基爾獸」或名稱包含「古拉獸」或「紅蓮騎士獸」的卡片，或略過",
                "选择我方废弃区中要放回到手牌的1张“基尔兽”或名称中包含“古拉兽”或“公爵兽”的卡牌，或跳过",
        ),
    }
    ex4_009("EX4-009") {
        DEBUFF_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to get -4000 DP for the turn",
                "このターン、DP-4000する相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝，在這個回合，DP值-4000",
                "选择 1 只对方的数码宝贝，本回合中，DP-4000",
        ),
    }
    ex4_010("EX4-010") {
        DELETE_PICK: PromptRef (
            "Choose any number of your opponent's Digimon whose DP total is within the limit to delete",
                "DP合計が上限以下になるように相手のデジモンを好きな数選んで消滅させる",
                "選擇任意數量的對方數碼寶貝（DP值合計不超過上限）消滅",
                "选择任意数量的对方数码宝贝（DP 合计不超过上限）消灭",
        ),
    }
    ex4_011("EX4-011") {
        PLAY_GATE: PromptRef (
            "Play this ChaosGallantmon card from your trash without paying the cost?",
                "自分のトラッシュの「カオスデュークモン」（このカード）をコストを支払わず登場させる？",
                "從我方廢卡區不需耗費消耗值登場混沌紅蓮騎士獸（此卡片）？",
                "从我方废弃区不支付费用登场混沌公爵兽（此卡牌）？",
        ),
        SACRIFICE_PICK: PromptRef (
            "Choose 1 of your Digimon with [Gallantmon] in its name and digivolution cards to delete as the cost",
                "消滅させる、進化元を持つ名称に「デュークモン」を含む自分のデジモン1体を選ぶ（代償）",
                "選擇要作為代價消滅的我方 1 隻持有進化元且名稱包含「紅蓮騎士獸」的數碼寶貝",
                "选择要作为代价消灭的我方1只拥有进化源且名称中包含“公爵兽”的数码宝贝",
        ),
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon within the DP limit to delete",
                "DP上限以下の相手のデジモンを1体消滅させる",
                "選擇要消滅的 1 隻 DP值在上限以下的對方數碼寶貝",
                "选择要消灭的 1 只 DP 上限以下的对方数码宝贝",
        ),
    }
    ex4_012("EX4-012") {
        DELETE_CAP_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to delete with 6000 DP or less, adding 2000 to this limit for each of your opponent's Digimon in play",
                "消滅させるDP6000以下の相手のデジモンを1体選ぶ。相手のデジモン1体ごとに、この上限+2000",
                "選擇要消滅的 1 隻DP值6000以下的對方數碼寶貝；對方每有1隻數碼寶貝，此上限+2000",
                "选择要消灭的 1 只DP不高于6000的对方数码宝贝；对方的场上每存在1只数码宝贝，此上限+2000",
        ),
        DELETE_HIGHEST_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with the highest DP to delete",
                "DPが最も高い相手のデジモンを1体消滅させる",
                "選擇要消滅的 1 隻DP值最高的對方數碼寶貝",
                "选择要消灭的 1 只 DP 最高的对方数码宝贝",
        ),
    }
    ex4_013("EX4-013") {
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with 6000 DP or less to delete",
                "DP6000以下の相手のデジモンを1体消滅させる",
                "選擇要消滅的 1 隻 DP值6000以下的對方數碼寶貝",
                "选择要消灭的 1 只 DP不高于6000的对方数码宝贝",
        ),
        SUSPEND_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to suspend (it won't unsuspend during your opponent's next unsuspend phase)",
                "レストさせる相手のデジモンを1体選ぶ（次の相手のアクティブフェイズでアクティブにならない）",
                "選擇要使其休息的 1 隻對方數碼寶貝（該數碼寶貝在對方下一個活動階段無法置為活動狀態）",
                "选择要转换为休息状态的 1 只对方数码宝贝（该数码宝贝在下个对方的激活阶段中无法转换为活跃状态）",
        ),
    }
    ex4_014("EX4-014") {
        RETURN_PICK: PromptRef (
            "Choose 1 Digimon card with DigiXros requirements in your trash to return to your hand",
                "手札に戻す、自分のトラッシュのデジクロス条件を持つデジモンカード1枚を選ぶ",
                "選擇我方廢卡區中要放回手牌的 1 張持有數碼合體條件的數碼寶貝卡",
                "选择我方废弃区中要放回到手牌的1张拥有数码合体条件的数码宝贝卡牌",
        ),
    }
    ex4_016("EX4-016") {
        GROUP_KIRIHA_AONUMA: HeadingRef (
            "[Kiriha Aonuma]",
                "「蒼沼キリハ」",
                "「蒼沼桐葉」",
                "“苍沼切羽”",
        ),
        GROUP_BLUE_BLACK_XROS: HeadingRef (
            "blue or black card with DigiXros requirements",
                "青か黒のデジクロス条件を持つカード",
                "持有數碼合體條件的藍色或黑色卡片",
                "蓝色或黑色且拥有数码合体条件的卡牌",
        ),
        KIRIHA_PICK: PromptRef (
            "Add the revealed [Kiriha Aonuma] to your hand",
                "オープンしたカードから「蒼沼キリハ」を手札に加える",
                "將翻開的「蒼沼桐葉」加入手牌",
                "将翻开的“苍沼切羽”加入手牌",
        ),
        XROS_PICK: PromptRef (
            "Add the revealed blue or black card with DigiXros requirements to your hand",
                "オープンしたカードから、デジクロス条件を持つ青か黒のカードを手札に加える",
                "將翻開的、擁有數碼合體條件的藍色或黑色卡片加入手牌",
                "将翻开的、拥有数码合体条件的蓝色或黑色卡牌加入手牌",
        ),
    }
    ex4_017("EX4-017") {
        RETURN_PICK: PromptRef (
            "Choose 1 of your opponent's level 3 Digimon to return to its owner's hand",
                "手札に戻す相手のLv.3のデジモンを1体選ぶ",
                "選擇要放回持有者手牌的對方 1 隻 Lv.3數碼寶貝",
                "选择要放回到其持有者手牌的对方1只Lv.3数码宝贝",
        ),
    }
    ex4_018("EX4-018") {
        GRANT_PICK: PromptRef (
            "Choose 1 of your opponent's lowest-level Digimon to gain [When Attacking] Lose 2 memory until the end of your opponent's next turn. Japanese text takes priority; the printed English omits next.",
                "次の相手のターン終了まで、「【アタック時】メモリー-2。」の効果を与える最もLv.の低い相手のデジモンを1体選ぶ",
                "選擇 1 隻對方Lv.最低的數碼寶貝，在下一個對方回合結束前，使其獲得「【攻擊時】記憶體-2。」的效果",
                "选择 1 只对方Lv.最低的数码宝贝，直到下个对方的回合结束为止，使其获得“【攻击时】内存值-2。”效果",
        ),
    }
    ex4_019("EX4-019") {
        BOUNCE_PICK: PromptRef (
            "Choose 1 of your opponent's level 4 or lower Digimon to return to the hand",
                "手札に戻すLv.4以下の相手のデジモンを1体選ぶ",
                "選擇要放回手牌的 1 隻Lv.4以下的對方數碼寶貝",
                "选择要放回到其手牌中的 1 只等级不高于Lv.4的对方数码宝贝",
        ),
    }
    ex4_020("EX4-020") {
        MAT_SAVE_GATE: PromptRef (
            "＜Material Save 2＞: this Digimon would be deleted — place the DigiXros requirement cards among its digivolution cards under 1 of your Tamers?",
                "≪マテリアルセーブ2≫：このデジモンが消滅するとき、このデジモンのデジクロス条件にある進化元のカードを自分のテイマー1体の下に置く？",
                "《儲存資料2》：此數碼寶貝將消滅時，要將在此數碼寶貝的數碼合體條件中的進化元卡放置在我方 1 隻馴獸師下面嗎？",
                "《素材保存2》：当此数码宝贝将要被消灭时，要将此数码宝贝的数码合体条件中的进化源卡牌置于我方 1 张驯兽师的下方吗？",
        ),
        MAT_SAVE_PROMPT: PromptRef (
            "＜Material Save 2＞: choose the DigiXros requirement cards among this Digimon's digivolution cards to place under 1 of your Tamers",
                "≪マテリアルセーブ2≫：自分のテイマー1体の下に置く、このデジモンのデジクロス条件にある進化元のカードを選ぶ",
                "《儲存資料2》：選擇此數碼寶貝數碼合體條件中的進化元卡，放置在我方 1 隻馴獸師下面",
                "《素材保存2》：选择此数码宝贝数码合体条件中的进化源卡牌，置于我方 1 张驯兽师的下方",
        ),
        TRASH_TARGET: PromptRef (
            "Choose 1 of your opponent's Digimon to lose up to 2 digivolution cards",
                "進化元を2枚まで失う相手のデジモンを1体選ぶ",
                "選擇對方 1 隻數碼寶貝，選擇並廢除其至多 2 張進化元卡",
                "选择对方1只数码宝贝，选择并丢弃其最多2张进化源",
        ),
        INH_RESTRICT: PromptRef (
            "Choose 1 of your opponent's Digimon with 3 or fewer digivolution cards: it can't attack until the end of your opponent's next turn",
                "次の相手のターン終了までアタックできない、進化元が3枚以下の相手のデジモンを1体選ぶ",
                "選擇對方 1 隻進化元卡在 3 張以下的數碼寶貝：在下一個對方回合結束前無法攻擊",
                "选择对方1只进化源不多于3张的数码宝贝：直到下个对方的回合结束为止无法攻击",
        ),
    }
    ex4_021("EX4-021") {
        PLAY_METAL_PICK: PromptRef (
            "Choose 1 [MetalGreymon] card from this Digimon's digivolution cards to play without paying the cost",
                "このデジモンの進化元から、コストを支払わずに登場させる「メタルグレイモン」1枚を選ぶ",
                "從此數碼寶貝的進化元中，選擇要不需耗費消耗值登場的1張「機械暴龍獸」",
                "从此数码宝贝的进化源中，选择要不支付费用登场的1张“机械暴龙兽”",
        ),
        PLAY_DARK_PICK: PromptRef (
            "Choose 1 [DarkKnightmon] card from this Digimon's digivolution cards to play without paying the cost",
                "このデジモンの進化元から、コストを支払わずに登場させる「ダークナイトモン」1枚を選ぶ",
                "從此數碼寶貝的進化元中，選擇要不需耗費消耗值登場的1張「黑暗騎士獸」",
                "从此数码宝贝的进化源中，选择要不支付费用登场的1张“黑暗骑士兽”",
        ),
        DEDIGI_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to ＜De-Digivolve 1＞. The attack restriction lasts until the end of your opponent's next turn. Japanese text takes priority; the printed English omits next.",
                "≪退化1≫する相手のデジモンを1体選ぶ",
                "選擇要進行《退化1》的 1 隻對方數碼寶貝",
                "选择要进行《退化1》的 1 只对方数码宝贝",
        ),
        PLAY_GATE: PromptRef (
            "Play 1 [MetalGreymon] and 1 [DarkKnightmon] from this Digimon's digivolution cards without paying the costs?",
                "このデジモンの進化元から、「メタルグレイモン」と「ダークナイトモン」1枚ずつをコストを支払わずに登場させる？",
                "從此數碼寶貝的進化元中，將「機械暴龍獸」和「黑暗騎士獸」各1張不需耗費消耗值登場？",
                "从此数码宝贝的进化源中，不支付费用登场1张“机械暴龙兽”和1张“黑暗骑士兽”？",
        ),
    }
    ex4_022("EX4-022") {
        BOUNCE_LV4: PromptRef (
            "Choose 1 of your opponent's level 4 or lower Digimon to return to the hand",
                "手札に戻すLv.4以下の相手のデジモンを1体選ぶ",
                "選擇要放回手牌的 1 隻Lv.4以下的對方數碼寶貝",
                "选择要放回到其手牌中的 1 只等级不高于Lv.4的对方数码宝贝",
        ),
        BOUNCE_LV6: PromptRef (
            "Choose 1 of your opponent's level 6 or higher Digimon to return to the hand",
                "手札に戻すLv.6以上の相手のデジモンを1体選ぶ",
                "選擇要放回手牌的 1 隻Lv.6以上的對方數碼寶貝",
                "选择要放回到其手牌中的 1 只Lv.6或更高等级的对方数码宝贝",
        ),
        BOUNCE_LV3: PromptRef (
            "Choose 1 of your opponent's level 3 Digimon to return to the hand",
                "手札に戻すLv.3の相手のデジモンを1体選ぶ",
                "選擇要放回手牌的 1 隻Lv.3 的對方數碼寶貝",
                "选择要放回到其手牌中的 1 只Lv.3 的对方数码宝贝",
        ),
    }
    ex4_023("EX4-023") {
        REVEAL_GATE: PromptRef (
            "Reveal 1 card from your hand with the same level as the opponent's played Digimon to place that card face down on top of your security stack?",
                "自分の手札から登場した相手のデジモンと同じLv.のカード1枚をオープンし、そのカードをセキュリティの上に裏向きで置く？",
                "從我方手牌公開 1 張與對方剛登場的數碼寶貝相同 Lv.的卡片，並將該卡片背面朝上放置在安全區上面？",
                "从我方手牌翻开1张与对方刚登场的数码宝贝Lv.相同的卡牌，并将该卡牌正面朝下置于安防区最上方？",
        ),
        REVEAL_PICK: PromptRef (
            "Choose 1 card from your hand with the same level as the opponent's played Digimon to reveal",
                "オープンする、自分の手札の登場した相手のデジモンと同じLv.のカード1枚を選ぶ",
                "選擇我方手牌中要公開的 1 張與對方剛登場的數碼寶貝相同 Lv.的卡片",
                "选择我方手牌中要翻开的1张与对方刚登场的数码宝贝Lv.相同的卡牌",
        ),
    }
    ex4_024("EX4-024") {
        RESTRICT_PICK: PromptRef (
            "Choose 2 of your opponent's Digimon with 4000 DP or less to prevent from attacking until the end of your opponent's turn",
                "相手のターン終了までアタックできなくするDP4000以下の相手のデジモンを2体選ぶ",
                "選擇2隻DP值4000以下的對方數碼寶貝，使其在對方回合結束前無法攻擊",
                "选择2只DP不高于4000的对方数码宝贝，使其直到对方的回合结束为止无法攻击",
        ),
    }
    ex4_025("EX4-025") {
        DEBUFF_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to get -2000 DP for the turn",
                "このターンの間、DP-2000する相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝，這個回合DP值-2000",
                "选择1只对方数码宝贝，本回合DP-2000",
        ),
    }
    ex4_026("EX4-026") {
        BLOCKER_PICK: PromptRef (
            "Choose 1 of your Digimon to gain ＜Blocker＞ until the end of your opponent's next turn",
                "次の相手のターン終了まで≪ブロッカー≫を得る自分のデジモンを1体選ぶ",
                "選擇我方 1 隻數碼寶貝，在下一個對方回合結束前獲得《格擋》",
                "选择我方1只数码宝贝，直到下个对方的回合结束为止获得《阻挡者》",
        ),
        DEBUFF_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to get -2000 DP for the turn",
                "このターンDP-2000する相手のデジモンを1体選ぶ",
                "選擇對方 1 隻數碼寶貝在這個回合 DP值-2000",
                "选择对方1只数码宝贝在本回合DP-2000",
        ),
    }
    ex4_027("EX4-027") {
        DEBUFF_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to get -2000 DP for the turn",
                "このターンの間、DP-2000する相手のデジモンを1体選ぶ",
                "選擇1隻對方數碼寶貝，在這個回合，DP值-2000",
                "选择1只对方的数码宝贝，本回合中，DP-2000",
        ),
        RESTRICT_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with 6000 DP or less: it can't attack or block until the end of your opponent's next turn",
                "次の相手のターン終了までアタックとブロックができなくするDP6000以下の相手のデジモンを1体選ぶ",
                "選擇1隻DP值6000以下的對方數碼寶貝，使其在下一個對方回合結束前無法攻擊或格擋",
                "选择1只DP不高于6000的对方数码宝贝，使其直到下个对方的回合结束为止无法攻击或阻挡",
        ),
    }
    ex4_028("EX4-028") {
        BOUNCE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with 6000 DP or less to return to the hand",
                "手札に戻すDP6000以下の相手のデジモンを1体選ぶ",
                "選擇要放回對方手牌的1隻DP值6000以下的對方數碼寶貝",
                "选择要放回到其手牌中的1只DP不高于6000的对方数码宝贝",
        ),
        DEBUFF_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to get -2000 DP for the turn",
                "このターンの間、DP-2000する相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝，這個回合DP值-2000",
                "选择1只对方数码宝贝，本回合DP-2000",
        ),
    }
    ex4_029("EX4-029") {
        DEBUFF_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to get -2000 DP for the turn",
                "このターンDP-2000する相手のデジモンを1体選ぶ",
                "選擇對方 1 隻數碼寶貝在這個回合 DP值-2000",
                "选择对方1只数码宝贝在本回合DP-2000",
        ),
    }
    ex4_030("EX4-030") {
        USE_OPTION_GATE: PromptRef (
            "Use an Option card with a cost of 5 or less in your hand without paying the cost?",
                "自分の手札から使用コスト5以下のオプションカード1枚を、コストを支払わずに使用する？",
                "從我方手牌中，不需耗費消耗值使用1張消耗值5以下的行動卡？",
                "从我方的手牌中，不支付费用使用1张费用不高于5的选项卡牌？",
        ),
        USE_OPTION_PICK: PromptRef (
            "Choose the Option card (cost 5 or less) in your hand to use without paying the cost",
                "自分の手札から、コストを支払わずに使用する使用コスト5以下のオプションカード1枚を選ぶ",
                "從我方手牌中，選擇要不需耗費消耗值使用的1張消耗值5以下的行動卡",
                "从我方的手牌中，选择要不支付费用使用的1张费用不高于5的选项卡牌",
        ),
        PLAY_GATE: PromptRef (
            "Play 1 [Taomon] or 1 level 4 or lower yellow or blue Digimon card from this Digimon's digivolution cards without paying the cost?",
                "このデジモンの進化元から[タオモン]1枚かLv.4以下の黄か青のデジモンカード1枚を、コストを支払わず登場させる？",
                "從此數碼寶貝的進化元中，不需耗費消耗值登場1張「祭師獸」或1張Lv.4以下的黃色或藍色數碼寶貝卡？",
                "从此数码宝贝的进化源中，不支付费用登场1张“道士兽”或1张等级不高于Lv.4的黄色或蓝色数码宝贝卡牌？",
        ),
        PLAY_PICK: PromptRef (
            "Choose 1 [Taomon] or 1 level 4 or lower yellow or blue Digimon card from this Digimon's digivolution cards to play without paying the cost",
                "このデジモンの進化元から、コストを支払わずに登場させる「タオモン」か黄か青のLv.4以下のデジモンカード1枚を選ぶ",
                "從此數碼寶貝的進化元中，選擇要不需耗費消耗值登場的1張「祭師獸」或黃色或藍色Lv.4以下的數碼寶貝卡",
                "从此数码宝贝的进化源中，选择要不支付费用登场的1张“道士兽”，或1张等级不高于Lv.4的黄色或蓝色数码宝贝卡牌",
        ),
    }
    ex4_031("EX4-031") {
        DEBUFF_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to get -3000 DP per your suspended Digimon for the turn",
                "このターンの間、レスト状態の自分のデジモン1体ごとにDP-3000する相手のデジモン1体を選ぶ",
                "選擇對方1隻數碼寶貝，這個回合，我方每有1隻休息狀態的數碼寶貝，使其DP值-3000",
                "选择对方1只数码宝贝，本回合，我方每存在1只处于休息状态的数码宝贝，使其DP-3000",
        ),
    }
    ex4_032("EX4-032") {
        GROUP_TWO_COLOR_GREEN: HeadingRef (
            "2-color green card",
                "緑を含む2色のカード",
                "含有綠色的2色卡片",
                "包含绿色的2色卡牌",
        ),
        GROUP_HENRY_WONG_TAMER: HeadingRef (
            "Tamer card with [Henry Wong] in its name",
                "名称に「李健良」を含むテイマーカード",
                "名稱包含「李健良」的馴獸師卡",
                "名称中包含“李健良”的驯兽师卡牌",
        ),
        REVEAL_PROMPT: PromptRef (
            "Add 1 revealed 2-color green card and 1 revealed Tamer card with [Henry Wong] in its name to your hand",
                "オープンしたカードから、緑を含む2色のカード1枚と名称に「李健良」を含むテイマーカード1枚を手札に加える",
                "將 1 張翻開的含有綠色的 2 色卡片與 1 張翻開的名稱包含「李健良」的馴獸師卡加入手牌",
                "将1张翻开的包含绿色的2色卡牌与1张翻开的名称中包含“李健良”的驯兽师卡牌加入手牌",
        ),
        M1_GATE: PromptRef (
            "Alliance suspended one of your Digimon: digivolve this Digimon into a 2-color green Digimon card in your hand with the digivolution cost reduced by 2?",
                "自分のデジモンが≪連携≫でレストした：このデジモンを自分の手札の緑を含む2色のデジモンカードに支払う進化コスト-2で進化させる？",
                "我方數碼寶貝因《聯手》效果而休息：讓此數碼寶貝耗費進化消耗值-2進化成我方手牌中含有綠色的 2 色數碼寶貝卡？",
                "我方数码宝贝因《联协》的效果转换为休息状态：将此数码宝贝以需支付的进化费用-2进化成我方手牌中包含绿色的2色数码宝贝卡牌？",
        ),
        M1_TARGET: PromptRef (
            "Choose 1 2-color green Digimon card in your hand to digivolve into",
                "進化先となる自分の手札の緑を含む2色のデジモンカード1枚を選ぶ",
                "選擇我方手牌中要進化成的 1 張含有綠色的 2 色數碼寶貝卡",
                "选择我方手牌中要进化成的1张包含绿色的2色数码宝贝卡牌",
        ),
    }
    ex4_033("EX4-033") {
        BUFF_PROMPT: PromptRef (
            "Choose 1 of your Digimon to get +4000 DP for the turn",
                "このターンDP+4000する自分のデジモンを1体選ぶ",
                "選擇1隻我方數碼寶貝，在這個回合，DP值+4000",
                "选择1只我方数码宝贝，本回合中，DP+4000",
        ),
        M1_GATE: PromptRef (
            "＜Alliance＞ suspended one of your Digimon: digivolve this Digimon into a 2-color green Digimon card in your hand, reducing the digivolution cost by 2?",
                "自分のデジモンが≪連携≫の効果でレストしたとき、このデジモンを自分の手札の緑を含む2色のデジモンカードに進化コスト-2で進化させる？",
                "我方數碼寶貝因《聯手》效果而休息時，讓此數碼寶貝以進化消耗值-2進化成我方手牌中含有綠色的2色數碼寶貝卡？",
                "当我方数码宝贝因《联协》的效果转换为休息状态时，让此数码宝贝以进化费用-2进化成手牌中包含绿色的2色数码宝贝卡牌？",
        ),
        M1_TARGET: PromptRef (
            "Choose the 2-color green Digimon card in your hand to digivolve into",
                "進化先となる手札の2色の緑のデジモンカードを1枚選ぶ",
                "選擇要進化成的手牌中的雙色（含綠）數碼寶貝卡",
                "选择要进化成的手牌中的双色（含绿）数码宝贝卡牌",
        ),
    }
    ex4_034("EX4-034") {
        GROUP_TWO_COLOR_GREEN: HeadingRef (
            "2-color green card",
                "緑を含む2色のカード",
                "含有綠色的2色卡片",
                "包含绿色的2色卡牌",
        ),
        GROUP_SHU_CHONG_WONG_TAMER: HeadingRef (
            "Tamer card with [Shu-Chong Wong] in its name",
                "名称に「李小春」を含むテイマーカード",
                "名稱包含「李小春」的馴獸師卡",
                "名称中包含“李小春”的驯兽师卡牌",
        ),
        REVEAL_PROMPT: PromptRef (
            "Add 1 2-color green card and 1 Tamer card with [Shu-Chong Wong] in its name to your hand",
                "緑を含む2色のカード1枚と名称に「李小春」を含むテイマーカード1枚を手札に加える",
                "將1張含有綠色的2色卡片與1張名稱包含「李小春」的馴獸師卡片加入手牌",
                "将1张包含绿色的2色卡牌与1张名称中包含“李小春”的驯兽师卡牌加入手牌",
        ),
        M1_GATE: PromptRef (
            "＜Alliance＞ suspended your Digimon: digivolve this Digimon into a 2-color green Digimon card in your hand with the digivolution cost reduced by 2?",
                "自分のデジモンが≪連携≫でレスト：このデジモンを自分の手札の緑を含む2色のデジモンカードに、支払う進化コストを2減らして進化させる？",
                "我方數碼寶貝因《聯手》效果而休息：讓此數碼寶貝進化成我方手牌中含有綠色的2色數碼寶貝卡片，耗費進化消耗值-2？",
                "我方数码宝贝因《联协》的效果转换为休息状态：让此数码宝贝进化成我方手牌中包含绿色的2色数码宝贝卡牌，需支付的进化费用-2？",
        ),
        M1_TARGET: PromptRef (
            "Choose 1 2-color green Digimon card in your hand to digivolve into",
                "進化先となる自分の手札の緑を含む2色のデジモンカード1枚を選ぶ",
                "選擇要進化成的我方手牌中1張含有綠色的2色數碼寶貝卡片",
                "选择要进化成的我方手牌中1张包含绿色的2色数码宝贝卡牌",
        ),
    }
    ex4_036("EX4-036") {
        DEDIGI_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to ＜De-Digivolve 1＞",
                "≪退化1≫する相手のデジモンを1体選ぶ",
                "選擇要進行《退化1》的 1 隻對方數碼寶貝",
                "选择要进行《退化1》的 1 只对方数码宝贝",
        ),
    }
    ex4_037("EX4-037") {
        GRANT_PICK: PromptRef (
            "Choose 2 of your green and/or black Digimon to gain ＜Blocker＞ and ＜Reboot＞ until the end of your opponent's turn",
                "次の相手のターン終了まで≪ブロッカー≫と≪再起動≫を得る、緑か黒の自分のデジモン2体を選ぶ",
                "選擇我方2隻綠色或黑色數碼寶貝，在下一個對方回合結束前獲得《格擋》和《再起動》",
                "选择我方2只绿色或黑色数码宝贝，直到下个对方的回合结束为止获得《阻挡者》和《重启》效果",
        ),
        UNSUSPEND_GATE: PromptRef (
            "Unsuspend this Digimon?",
                "このデジモンをアクティブにする？",
                "將此數碼寶貝置為活動狀態？",
                "将此数码宝贝转换为活跃状态？",
        ),
    }
    ex4_038("EX4-038") {
        GROUP_GREYMON: HeadingRef (
            "Digimon card with [Greymon] in its name",
                "名称に「グレイモン」を含むデジモンカード",
                "名稱包含「暴龍獸」的數碼寶貝卡",
                "名称中包含“暴龙兽”的数码宝贝卡牌",
        ),
        GROUP_GABU_GARU_OMNI: HeadingRef (
            "Digimon card with [Gabumon], [Garurumon], or [Omnimon] in its name",
                "名称に「ガブモン」か「ガルルモン」か「オメガモン」を含むデジモンカード",
                "名稱包含「加布獸」或「加魯魯獸」或「奧米加獸」的數碼寶貝卡",
                "名称中包含“加布兽”或“加鲁鲁兽”或“奥米加兽”的数码宝贝卡牌",
        ),
        REVEAL_PROMPT: PromptRef (
            "Add 1 Digimon card with [Greymon] in its name and 1 Digimon card with [Gabumon], [Garurumon], or [Omnimon] in its name among the revealed cards to your hand",
                "オープンしたカードから名称に「グレイモン」を含むデジモンカード1枚と名称に「ガブモン」か「ガルルモン」か「オメガモン」を含むデジモンカード1枚を手札に加える",
                "從翻開的卡片中將 1 張名稱包含「暴龍獸」的數碼寶貝卡和 1 張名稱包含「加布獸」或「加魯魯獸」或「奧米加獸」的數碼寶貝卡加入手牌",
                "从翻开的卡牌中将1张名称中包含“暴龙兽”的数码宝贝卡牌和1张名称中包含“加布兽”或“加鲁鲁兽”或“奥米加兽”的数码宝贝卡牌加入手牌",
        ),
    }
    ex4_039("EX4-039") {
        GROUP_GARURUMON: HeadingRef (
            "Digimon card with [Garurumon] in its name",
                "名称に「ガルルモン」を含むデジモンカード",
                "名稱包含「加魯魯獸」的數碼寶貝卡",
                "名称中包含“加鲁鲁兽”的数码宝贝卡牌",
        ),
        GROUP_AGU_GREY_OMNI: HeadingRef (
            "Digimon card with [Agumon], [Greymon], or [Omnimon] in its name",
                "名称に「アグモン」か「グレイモン」か「オメガモン」を含むデジモンカード",
                "名稱包含「亞古獸」或「暴龍獸」或「奧米加獸」的數碼寶貝卡",
                "名称中包含“亚古兽”或“暴龙兽”或“奥米加兽”的数码宝贝卡牌",
        ),
        REVEAL_PROMPT: PromptRef (
            "Add 1 Digimon card with [Garurumon] in its name and 1 Digimon card with [Agumon], [Greymon], or [Omnimon] in its name among the revealed cards to your hand",
                "オープンしたカードから名称に「ガルルモン」を含むデジモンカード1枚と名称に「アグモン」か「グレイモン」か「オメガモン」を含むデジモンカード1枚を手札に加える",
                "從翻開的卡片中，將1張名稱包含「加魯魯獸」的數碼寶貝卡和1張名稱包含「亞古獸」或「暴龍獸」或「奧米加獸」的數碼寶貝卡加入手牌",
                "从翻开的卡牌中，将1张名称中包含“加鲁鲁兽”的数码宝贝卡牌和1张名称中包含“亚古兽”或“暴龙兽”或“奥米加兽”的数码宝贝卡牌加入手牌",
        ),
    }
    ex4_040("EX4-040") {
        PLAY_GATE: PromptRef (
            "Play 1 [Nene Amano] from your hand without paying the cost?",
                "手札から「天野ネネ」を1枚コストを支払わずに登場させる？",
                "從我方手牌不需耗費消耗值登場 1 張「天野寧寧」？",
                "从我方手牌不支付费用登场 1 张“天野音音”？",
        ),
    }
    ex4_041("EX4-041") {
        TRASH_GATE: PromptRef (
            "Trash 1 card with the Blue Flare or Twilight trait in your hand to draw 2?",
                "自分の手札の特徴に「ブルーフレア」か「トワイライト」を持つカード1枚を破棄して≪2ドロー≫する？",
                "廢除我方手牌中 1 張擁有「Blue Flare」或「Twilight」特徵的卡片，並《2抽》？",
                "丢弃我方手牌中1张拥有“蓝色闪耀”或“黑军”特征的卡牌，并《抽2张卡》？",
        ),
        TRASH_PICK: PromptRef (
            "Choose 1 card with the Blue Flare or Twilight trait in your hand to trash",
                "破棄する自分の手札の特徴に「ブルーフレア」か「トワイライト」を持つカード1枚を選ぶ",
                "選擇我方手牌中要廢除的 1 張擁有「Blue Flare」或「Twilight」特徵的卡片",
                "选择我方手牌中要丢弃的1张拥有“蓝色闪耀”或“黑军”特征的卡牌",
        ),
    }
    ex4_043("EX4-043") {
        DIGIVOLVE_GATE: PromptRef (
            "Digivolve 1 of your other Digimon into a level 6 or lower Digimon card with [Greymon] in its name in your hand with the digivolution cost reduced by 2?",
                "他の自分のデジモン1体を、自分の手札の名称に「グレイモン」を含むLv.6以下のデジモンカードに、支払う進化コストを2減らして進化させる？",
                "讓我方1隻其他的數碼寶貝進化成我方手牌中名稱包含「暴龍獸」的Lv.6以下數碼寶貝卡片，耗費進化消耗值-2？",
                "让我方另1只数码宝贝进化成我方手牌中名称中包含“暴龙兽”且等级不高于Lv.6的数码宝贝卡牌，需支付的进化费用-2？",
        ),
        TARGET_PICK: PromptRef (
            "Choose 1 level 6 or lower Digimon card with [Greymon] in its name in your hand to digivolve into",
                "進化先にする、自分の手札の名称に「グレイモン」を含むLv.6以下のデジモンカード1枚を選ぶ",
                "選擇要進化成的我方手牌中1張名稱包含「暴龍獸」的Lv.6以下數碼寶貝卡片",
                "选择要进化成的我方手牌中1张名称中包含“暴龙兽”且等级不高于Lv.6的数码宝贝卡牌",
        ),
        SOURCE_PICK: PromptRef (
            "Choose 1 of your other Digimon to digivolve into that Digimon card with [Greymon] in its name",
                "その名称に「グレイモン」を含むデジモンカードに進化させる、他の自分のデジモン1体を選ぶ",
                "選擇要進化成該名稱包含「暴龍獸」的數碼寶貝卡片的我方1隻其他數碼寶貝",
                "选择要进化成该名称中包含“暴龙兽”的数码宝贝卡牌的我方另1只数码宝贝",
        ),
    }
    ex4_044("EX4-044") {
        DIGIVOLVE_GATE: PromptRef (
            "Digivolve 1 of your other Digimon into a level 6 or lower Digimon card with [Garurumon] in its name in your hand with the digivolution cost reduced by 2?",
                "他の自分のデジモン1体を、自分の手札の名称に「ガルルモン」を含むLv.6以下のデジモンカードに支払う進化コスト-2で進化させる？",
                "讓我方另 1 隻數碼寶貝耗費進化消耗值-2進化成我方手牌中名稱包含「加魯魯獸」且 Lv.6以下的數碼寶貝卡？",
                "将我方另1只数码宝贝以需支付的进化费用-2进化成我方手牌中名称中包含“加鲁鲁兽”且等级不高于Lv.6的数码宝贝卡牌？",
        ),
        TARGET_PICK: PromptRef (
            "Choose 1 level 6 or lower Digimon card with [Garurumon] in its name in your hand to digivolve into",
                "進化先にする、自分の手札の名称に「ガルルモン」を含むLv.6以下のデジモンカード1枚を選ぶ",
                "選擇我方手牌中要進化成的 1 張名稱包含「加魯魯獸」且 Lv.6以下的數碼寶貝卡",
                "选择我方手牌中要进化成的1张名称中包含“加鲁鲁兽”且等级不高于Lv.6的数码宝贝卡牌",
        ),
        SOURCE_PICK: PromptRef (
            "Choose 1 of your other Digimon to digivolve into the chosen card with [Garurumon] in its name",
                "選んだ名称に「ガルルモン」を含むカードに進化させる、他の自分のデジモン1体を選ぶ",
                "選擇要進化成該名稱包含「加魯魯獸」的卡片的我方另 1 隻數碼寶貝",
                "选择要进化成该名称中包含“加鲁鲁兽”的卡牌的我方另1只数码宝贝",
        ),
    }
    ex4_045("EX4-045") {
        DIGIVOLVE_GATE: PromptRef (
            "Digivolve 1 of your other Digimon into a level 6 or lower Digimon card with [Garurumon] in its name in your hand, reducing the digivolution cost by 2?",
                "他の自分のデジモン1体を手札の名称に「ガルルモン」を含むLv.6以下のデジモンカードに進化コスト-2で進化させる？",
                "讓我方1隻其他的數碼寶貝以進化消耗值-2進化成手牌中名稱包含「加魯魯獸」的Lv.6以下的數碼寶貝卡？",
                "让我方另1只数码宝贝以进化费用-2进化成手牌中名称中包含“加鲁鲁兽”且等级不高于Lv.6的数码宝贝卡牌？",
        ),
        TARGET_PICK: PromptRef (
            "Choose 1 level 6 or lower Digimon card with [Garurumon] in its name in your hand to digivolve into",
                "進化先にする手札の名称に「ガルルモン」を含むLv.6以下のデジモンカードを1枚選ぶ",
                "選擇要進化成的手牌中1張名稱包含「加魯魯獸」的Lv.6以下的數碼寶貝卡",
                "选择要进化成的手牌中1张名称中包含“加鲁鲁兽”且等级不高于Lv.6的数码宝贝卡牌",
        ),
        SOURCE_PICK: PromptRef (
            "Choose 1 of your other Digimon to digivolve into the selected card",
                "選んだカードに進化させる他の自分のデジモンを1体選ぶ",
                "選擇要進化成所選卡片的我方1隻其他的數碼寶貝",
                "选择要进化成所选卡牌的我方另1只数码宝贝",
        ),
    }
    ex4_046("EX4-046") {
        DIGIVOLVE_GATE: PromptRef (
            "Digivolve 1 of your other Digimon into a level 6 or lower Digimon card with [Greymon] in its name in your hand with the digivolution cost reduced by 2?",
                "他の自分のデジモン1体を、自分の手札の名称に「グレイモン」を含むLv.6以下のデジモンカードに、支払う進化コストを2減らして進化させる？",
                "讓我方1隻其他的數碼寶貝進化成我方手牌中名稱包含「暴龍獸」的Lv.6以下數碼寶貝卡片，耗費進化消耗值-2？",
                "让我方另1只数码宝贝进化成我方手牌中名称中包含“暴龙兽”且等级不高于Lv.6的数码宝贝卡牌，需支付的进化费用-2？",
        ),
        TARGET_PICK: PromptRef (
            "Choose 1 level 6 or lower Digimon card with [Greymon] in its name in your hand to digivolve into",
                "進化先にする、自分の手札の名称に「グレイモン」を含むLv.6以下のデジモンカード1枚を選ぶ",
                "選擇要進化成的我方手牌中1張名稱包含「暴龍獸」的Lv.6以下數碼寶貝卡片",
                "选择要进化成的我方手牌中1张名称中包含“暴龙兽”且等级不高于Lv.6的数码宝贝卡牌",
        ),
        SOURCE_PICK: PromptRef (
            "Choose 1 of your other Digimon to digivolve into that Digimon card with [Greymon] in its name",
                "その名称に「グレイモン」を含むデジモンカードに進化させる、他の自分のデジモン1体を選ぶ",
                "選擇要進化成該名稱包含「暴龍獸」的數碼寶貝卡片的我方1隻其他數碼寶貝",
                "选择要进化成该名称中包含“暴龙兽”的数码宝贝卡牌的我方另1只数码宝贝",
        ),
    }
    ex4_047("EX4-047") {
        BLOCKER_PICK: PromptRef (
            "Choose 1 of your Digimon to gain <Blocker> until the end of your opponent's next turn",
                "次の相手のターン終了まで≪ブロッカー≫を得る、自分のデジモンを1体選ぶ",
                "選擇我方 1 隻數碼寶貝，在下一個對方回合結束前獲得《格擋》",
                "选择我方1只数码宝贝，直到下个对方的回合结束为止获得《阻挡者》",
        ),
        DEDIGI_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to De-Digivolve 1",
                "≪退化1≫させる相手のデジモンを1体選ぶ",
                "選擇要進行《退化1》的 1 隻對方數碼寶貝",
                "选择要进行《退化1》的 1 只对方数码宝贝",
        ),
        SWITCH_GATE: PromptRef (
            "Switch the target of the attack to this Digimon?",
                "アタックの対象をこのデジモンに変更する？",
                "將攻擊對象變為此數碼寶貝？",
                "将攻击目标变更为此数码宝贝？",
        ),
    }
    ex4_048("EX4-048") {
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with play cost 13 or more to delete",
                "消滅させる、登場コスト13以上の相手のデジモンを1体選ぶ",
                "選擇要消滅的1隻登場消耗值13以上的對方數碼寶貝",
                "选择要消灭的1只登场费用为13或更高的对方数码宝贝",
        ),
        DIGIVOLVE_GATE: PromptRef (
            "Digivolve this Digimon into 1 card with [Gaiomon] in its name and a play cost of 13 or more in your hand, ignoring digivolution requirements and without paying the cost?",
                "このデジモンを手札の名称に「ガイオウモン」を含む登場コスト13以上のカード1枚に進化条件を無視してコストを支払わずに進化させる？",
                "讓此數碼寶貝無視進化條件，不需耗費消耗值進化成手牌中1張名稱包含「凱王獸」且登場消耗值13以上的卡片？",
                "让此数码宝贝无视进化条件且不支付费用，进化成手牌中1张名称中包含“凯王兽”且登场费用为13或更高的数码宝贝？",
        ),
        DIGIVOLVE_TARGET: PromptRef (
            "Choose 1 card with [Gaiomon] in its name and a play cost of 13 or more in your hand to digivolve into",
                "進化先にする手札の名称に「ガイオウモン」を含む登場コスト13以上のカードを1枚選ぶ",
                "選擇要進化成的手牌中1張名稱包含「凱王獸」且登場消耗值13以上的卡片",
                "选择要进化成的手牌中1张名称中包含“凯王兽”且登场费用为13或更高的数码宝贝",
        ),
    }
    ex4_049("EX4-049") {
        GROUP_THIS_DIGIMON: HeadingRef (
            "This Digimon", "このデジモン", "此數碼寶貝", "此数码宝贝",
        ),
        GROUP_OTHER_DIGIMON: HeadingRef (
            "one of your other Digimon",
                "他の自分のデジモン",
                "我方其他數碼寶貝",
                "我方另1只数码宝贝",
        ),
        MODE_PROMPT: PromptRef (
            "Choose which [When Digivolving] effect to activate",
                "発揮する【進化時】効果を選ぶ",
                "選擇要發揮的【進化時】效果",
                "选择要发动的【进化时】效果",
        ),
        MODE_A_LABEL: PromptRef (
            "Return opponent Digimon with total play cost up to 6 to the bottom of the deck",
                "登場コスト合計6まで相手のデジモンを選びデッキの下に戻す",
                "選擇對方的數碼寶貝全數合計在登場消耗值6以內，並將選擇的數碼寶貝全數放回卡組下面",
                "选择对方登场费用合计最多为6的数码宝贝，将所有被选中的数码宝贝放回到其卡组最下方",
        ),
        MODE_B_LABEL: PromptRef (
            "1 of your other Digimon digivolves into a level 6 or lower Digimon card with [Greymon] in its name in your hand without paying the cost",
                "他の自分のデジモン1体を手札の名称に「グレイモン」を含むLv.6以下のデジモンカードにコストを支払わずに進化させる",
                "我方1隻其他的數碼寶貝不需耗費消耗值即可進化成手牌中名稱包含「暴龍獸」Lv.6以下的數碼寶貝卡片",
                "不支付费用将我方另1只数码宝贝进化成手牌中的名称中包含“暴龙兽”且等级不高于Lv.6的数码宝贝卡牌",
        ),
        MODE_C_LABEL: PromptRef (
            "DNA digivolve this Digimon and 1 other into a Digimon card in your hand for the cost",
                "このデジモンと他の自分のデジモンで手札のデジモンカードにコストを支払ってジョグレス進化できる",
                "使用此數碼寶貝和我方其他數碼寶貝，耗費消耗值即可合體進化成手牌中的數碼寶貝卡片",
                "可以支付费用将此数码宝贝和我方另1只数码宝贝合步进化成手牌中的数码宝贝卡牌",
        ),
        MODE_A_PICK: PromptRef (
            "Choose opponent Digimon (total play cost up to 6) to return to the bottom of the deck",
                "デッキの下に戻す、登場コスト合計6までの相手のデジモンを選ぶ",
                "選擇要放回卡組下面、登場消耗值合計6以下的對方數碼寶貝",
                "选择要放回到其卡组最下方、登场费用合计最多为6的对方数码宝贝",
        ),
        MODE_B_TARGET: PromptRef (
            "Choose 1 level 6 or lower Digimon card with [Greymon] in its name in your hand to digivolve into without paying the cost",
                "コストを支払わずに進化する、自分の手札の名称に「グレイモン」を含むLv.6以下のデジモンカード1枚を選ぶ",
                "選擇要不需耗費消耗值進化成的我方手牌中1張名稱包含「暴龍獸」的Lv.6以下數碼寶貝卡片",
                "选择要不支付费用进化成的我方手牌中1张名称中包含“暴龙兽”且等级不高于Lv.6的数码宝贝卡牌",
        ),
        MODE_B_SOURCE: PromptRef (
            "Choose 1 of your other Digimon to digivolve into that Digimon card with [Greymon] in its name",
                "その名称に「グレイモン」を含むデジモンカードに進化させる、他の自分のデジモン1体を選ぶ",
                "選擇要進化成該名稱包含「暴龍獸」的數碼寶貝卡片的我方1隻其他數碼寶貝",
                "选择要进化成该名称中包含“暴龙兽”的数码宝贝卡牌的我方另1只数码宝贝",
        ),
        MODE_C_SET: PromptRef (
            "Choose the Digimon card in your hand to DNA digivolve into and your other Digimon to DNA digivolve with this Digimon",
                "ジョグレス進化先の手札のデジモンカードと、このデジモンと共にジョグレス進化させる自分の他のデジモンを選ぶ",
                "選擇要耗費消耗值合體進化成的我方手牌數碼寶貝卡片，以及與此數碼寶貝一起合體進化的我方1隻其他數碼寶貝",
                "选择要支付费用合步进化成的我方手牌数码宝贝卡牌，以及与此数码宝贝一起合步进化的我方另1只数码宝贝",
        ),
        INHERITED_RETURN: PromptRef (
            "Choose 1 of your opponent's level 5 or lower Digimon to return to the bottom of its owner's deck",
                "持ち主のデッキの下に戻す相手のLv.5以下のデジモンを1体選ぶ",
                "選擇要放回持有者卡組下面的 1 隻對方 Lv.5 以下數碼寶貝",
                "选择要放回到持有者卡组最下方的 1 只对方 等级不高于Lv.5的数码宝贝",
        ),
    }
    ex4_050("EX4-050") {
        DEDIGI_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to De-Digivolve 1",
                "≪退化1≫させる相手のデジモンを1体選ぶ",
                "選擇要進行《退化1》的 1 隻對方數碼寶貝",
                "选择要进行《退化1》的 1 只对方数码宝贝",
        ),
        DP_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to get -4000 DP for the turn for each card in your security stack",
                "このターンの間、自分のセキュリティ1枚ごとにDP-4000する相手のデジモン1体を選ぶ",
                "選擇對方 1 隻數碼寶貝在這個回合，我方安全區每有 1 張卡片，使其 DP值-4000",
                "选择对方1只数码宝贝在本回合，我方每持有1张安防卡牌，使其DP-4000",
        ),
    }
