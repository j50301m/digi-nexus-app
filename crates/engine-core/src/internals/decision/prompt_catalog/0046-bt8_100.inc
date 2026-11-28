    bt8_100("BT8-100") {
        DEBUFF_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to weaken (-DP for the turn)",
                "DPを下げる相手のデジモンを1体選ぶ",
                "選擇要降低 DP值（這個回合）的 1 隻對方數碼寶貝",
                "选择要降低 DP（本回合）的 1 只对方数码宝贝",
        ),
    }
    bt8_101("BT8-101") {
        DEBUFF_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to get -4000 DP for the turn",
                "このターンDP-4000する相手のデジモンを1体選ぶ",
                "選擇這個回合DP值-4000的 1 隻對方數碼寶貝",
                "选择本回合DP-4000的 1 只对方数码宝贝",
        ),
    }
    bt8_102("BT8-102") {
        SELF_SUSPEND_GATE: PromptRef (
            "Suspend 1 of your Digimon to suspend an opponent's Digimon or Tamer?",
                "自分のデジモンを1体レストさせて、相手のデジモン／テイマーをレストさせる？",
                "是否使我方 1 隻數碼寶貝休息，並使對方數碼寶貝或馴獸師休息？",
                "是否将我方的 1 只数码宝贝转换为休息状态，并将对方数码宝贝或驯兽师转换为休息状态？",
        ),
        SELF_SUSPEND_PICK: PromptRef (
            "Choose 1 of your Digimon to suspend (the cost)",
                "コストとしてレストさせる自分のデジモンを1体選ぶ",
                "選擇要休息的 1 隻我方數碼寶貝（作為消費）",
                "选择要转换为休息状态的 1 只我方的数码宝贝（作为消费）",
        ),
        OPP_SUSPEND_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon or Tamers to suspend (it won't unsuspend next turn)",
                "レストさせる相手のデジモン／テイマーを1体選ぶ（次の相手のターン終了時までアクティブにならない）",
                "選擇 1 隻要休息的對方數碼寶貝或馴獸師（到下一個對方回合結束前無法為活動狀態）",
                "选择 1 只要转换为休息状态的对方数码宝贝或驯兽师（到下个对方的回合结束前无法转换为活跃状态）",
        ),
        SEC_SUSPEND_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon or Tamers to suspend",
                "レストさせる相手のデジモン／テイマーを1体選ぶ",
                "選擇 1 隻要休息的對方數碼寶貝或馴獸師",
                "选择 1 只要转换为休息状态的对方数码宝贝或驯兽师",
        ),
    }
    bt8_103("BT8-103") {
        BUFF_PICK: PromptRef (
            "Choose 1 of your Digimon with 2 or more colors to get +2000 DP and ＜Piercing＞ this turn",
                "このターンDP+2000し、≪貫通≫を得る、2色以上の自分のデジモンを1体選ぶ",
                "選擇 1 隻 2 色以上、這個回合 DP值+2000 並獲得《貫通》的我方數碼寶貝",
                "选择 1 只 颜色为 2 种或更多、本回合 DP+2000 并获得《贯通》的我方数码宝贝",
        ),
        SEC_SUSPEND_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to suspend",
                "レストさせる相手のデジモンを1体選ぶ",
                "選擇 1 隻要使其休息的對方數碼寶貝",
                "选择 1 只要转换为休息状态的对方数码宝贝",
        ),
    }
    bt8_104("BT8-104") {
        DEDIGI_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to ＜De-Digivolve 1＞",
                "≪退化1≫する相手のデジモンを1体選ぶ",
                "選擇要進行《退化1》的 1 隻對方數碼寶貝",
                "选择要进行《退化1》的 1 只对方数码宝贝",
        ),
        PLACE_GATE: PromptRef (
            "Place a card with [X-Antibody] in its traits from your hand under 1 of your black Digimon with [X-Antibody] in its traits to delete an opponent's play-cost-4-or-less Digimon?",
                "手札の特徴に「X抗体」を持つカードを特徴に「X抗体」を持つ黒の自分のデジモンの下に置いて、登場コスト4以下の相手のデジモンを消滅させる？",
                "是否將手牌中擁有「X抗體」特徵的卡片置於我方擁有「X抗體」特徵的黑色數碼寶貝下面，以消滅登場消耗值4以下的對方數碼寶貝？",
                "是否将手牌中拥有“X抗体”特征的卡牌置于我方拥有“X抗体”特征的黑色数码宝贝下方，以消灭登场费用不高于4的对方数码宝贝？",
        ),
        HOST_PICK: PromptRef (
            "Choose your black Digimon with [X-Antibody] in its traits to place the card under",
                "カードを下に置く特徴に「X抗体」を持つ黒の自分のデジモンを1体選ぶ",
                "選擇要在其下面放置卡片的我方擁有「X抗體」特徵的黑色數碼寶貝",
                "选择要在其下方放置卡牌的我方拥有“X抗体”特征的黑色数码宝贝",
        ),
        HAND_CARD_PICK: PromptRef (
            "Choose the card with [X-Antibody] in its traits in your hand to place as the bottom digivolution card",
                "一番下の進化元として置く手札の特徴に「X抗体」を持つカードを1枚選ぶ",
                "選擇要放置在進化元最下面的手牌中擁有「X抗體」特徵的卡片",
                "选择要置于进化源最下方的手牌中拥有“X抗体”特征的卡牌",
        ),
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with a play cost of 4 or less to delete",
                "登場コスト4以下の相手のデジモンを1体消滅させる",
                "選擇要消滅的 1 隻登場消耗值4以下的對方數碼寶貝",
                "选择要消灭的 1 只登场费用不高于4的对方数码宝贝",
        ),
    }
    bt8_105("BT8-105") {
        MAIN_PICK: PromptRef (
            "Choose any number of your opponent's Digimon whose play costs add up to 15 or less to delete",
                "登場コストの合計が15以下になる相手のデジモンを好きな数選んで消滅させる",
                "選擇任意數量、登場消耗值合計 15 以下的對方數碼寶貝消滅",
                "选择任意数量、登场费用合计最多 15的对方数码宝贝消灭",
        ),
        SECURITY_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with a play cost of 15 or less to delete",
                "登場コスト15以下の相手のデジモンを1体消滅させる",
                "選擇要消滅的 1 隻登場消耗值 15 以下的對方數碼寶貝",
                "选择要消灭的 1 只登场费用不高于 15的对方数码宝贝",
        ),
    }
    bt8_106("BT8-106") {
        PLAY_PICK: PromptRef (
            "Choose any number of revealed [Mamemon] Digimon (play costs ≤ 15 total) to play without paying their costs",
                "オープンした[マメモン]のデジモン（登場コスト合計15以下）を好きな数、コストを支払わず登場させる",
                "選擇任意數量翻開的「豆豆獸」數碼寶貝（登場消耗值合計 15 以下）不需耗費消耗值登場",
                "选择任意数量翻开的“豆豆兽”数码宝贝（登场费用合计最多 15）不支付费用登场",
        ),
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with a play cost of 6 or less to delete",
                "登場コスト6以下の相手のデジモンを1体消滅させる",
                "選擇要消滅的 1 隻登場消耗值 6 以下的對方數碼寶貝",
                "选择要消灭的 1 只登场费用不高于 6的对方数码宝贝",
        ),
    }
    bt8_107("BT8-107") {
        SELF_DELETE_GATE: PromptRef (
            "Delete 1 of your Digimon to delete an opponent's unsuspended Digimon of equal or lower level?",
                "自分のデジモンを1体消滅させて、消滅したデジモンのLv.以下のアクティブ状態の相手のデジモンを消滅させる？",
                "是否消滅我方 1 隻數碼寶貝，以消滅對方Lv.在被消滅數碼寶貝的Lv.以下且處於活動狀態的數碼寶貝？",
                "是否消灭我方的 1 只数码宝贝，以消灭对方等级不高于被消灭数码宝贝的Lv.且处于活跃状态的数码宝贝？",
        ),
        SELF_DELETE_PICK: PromptRef (
            "Choose 1 of your Digimon to delete (the cost)",
                "コストとして消滅させる自分のデジモンを1体選ぶ",
                "選擇要消滅的我方 1 隻數碼寶貝（作為代價）",
                "选择要消灭的我方的 1 只数码宝贝（作为代价）",
        ),
        OPP_DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's unsuspended Digimon (level ≤ the deleted Digimon's level) to delete",
                "消滅させる相手のアクティブ状態のデジモン（消滅したデジモンのLv.以下）を1体選ぶ",
                "選擇要消滅的 1 隻對方處於活動狀態數碼寶貝（Lv.在被消滅數碼寶貝的Lv.以下）",
                "选择要消灭的 1 只对方处于活跃状态数码宝贝（等级不高于被消灭数码宝贝的Lv.）",
        ),
        SEC_DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's unsuspended Digimon to delete",
                "消滅させる相手のアクティブ状態のデジモンを1体選ぶ",
                "選擇要消滅的 1 隻對方處於活動狀態數碼寶貝",
                "选择要消灭的 1 只对方处于活跃状态数码宝贝",
        ),
    }
    bt8_108("BT8-108") {
        DELAY_GATE: PromptRef (
            "Trash [Mist Memory Boost!] in your battle area to gain 2 memory?",
                "バトルエリアの「ミスト・メモリーブースト！！」を破棄して、メモリー+2する？",
                "廢除戰鬥區的「煙霧・記憶體提升‼」，記憶體+2？",
                "丢弃战斗区的“薄雾·内存值推进！！”，内存值+2？",
        ),
    }
    bt8_109("BT8-109") {
        DEBUFF_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to get -6000 DP for the turn",
                "このターンDP-6000する相手のデジモンを1体選ぶ",
                "選擇這個回合 DP值-6000 的 1 隻對方數碼寶貝",
                "选择本回合 DP-6000 的 1 只对方数码宝贝",
        ),
    }
    bt8_110("BT8-110") {
        TRASH_PICK: PromptRef (
            "Choose your Digimon with [Armor Form] in its traits to trash its top card",
                "重ねられているカードを上から1枚破棄する特徴に「アーマー体」を持つ自分のデジモンを1体選ぶ",
                "選擇要廢除其最上面卡片的我方擁有「裝甲體」特徵的數碼寶貝",
                "选择要丢弃其最上方卡牌的我方拥有“装甲体”特征的数码宝贝",
        ),
        SOURCE_PICK: PromptRef (
            "Choose your Digimon to digivolve into a card with [Armor Form] in its traits in your hand (it will unsuspend)",
                "手札の特徴に「アーマー体」を持つカードに進化させる自分のデジモンを1体選ぶ（アクティブになる）",
                "選擇要進化成手牌中擁有「裝甲體」特徵卡片的我方數碼寶貝（將置為活動狀態）",
                "选择要进化成手牌中拥有“装甲体”特征卡牌的我方数码宝贝（将转换为活跃状态）",
        ),
        TARGET_PICK: PromptRef (
            "Choose the Digimon card with [Armor Form] in its traits in your hand to digivolve into",
                "進化先となる手札の特徴に「アーマー体」を持つデジモンカードを1枚選ぶ",
                "選擇要進化成的手牌中擁有「裝甲體」特徵的數碼寶貝卡",
                "选择要进化成的手牌中拥有“装甲体”特征的数码宝贝卡牌",
        ),
        SEC_PLAY_GATE: PromptRef (
            "Play 1 level 3 Digimon card with [Free] in its traits from your hand or trash without paying its cost?",
                "手札かトラッシュから特徴に「フリー」を持つLv.3のデジモンカードを1枚、コストを支払わず登場させる？",
                "是否從手牌或廢卡區不需耗費消耗值登場 1 張擁有「自由種」特徵的Lv.3數碼寶貝卡？",
                "是否从手牌或废弃区不支付费用登场 1 张拥有“自由”特征的Lv.3数码宝贝卡牌？",
        ),
    }
    bt8_111("BT8-111") {
        PLAY_PICK: PromptRef (
            "Choose the level 5 or lower purple Digimon card in your trash to play",
                "登場させるトラッシュの紫のLv.5以下のデジモンカードを選ぶ",
                "選擇要登場的廢卡區紫色Lv.5 以下數碼寶貝卡",
                "选择要登场的废弃区紫色等级不高于Lv.5的数码宝贝卡牌",
        ),
    }
    bt8_112("BT8-112") {
        REDUCE_GATE: PromptRef (
            "Return 1 white level 7 Digimon card from your trash to the bottom of your deck to reduce the digivolution cost by 4?",
                "トラッシュの白のLv.7のデジモンカードを1枚デッキの下に戻して、進化コストを-4する？",
                "將 1 張廢卡區中的白色 Lv.7 數碼寶貝卡置於卡組下面，使進化消耗值 -4？",
                "将 1 张废弃区中的白色 Lv.7 数码宝贝卡牌置于卡组最下方，使进化费用 -4？",
        ),
        REDUCE_PICK: PromptRef (
            "Choose a white level 7 Digimon card in your trash to return to the bottom of your deck",
                "デッキの下に戻すトラッシュの白のLv.7のデジモンカードを1枚選ぶ",
                "選擇 1 張廢卡區中的白色 Lv.7 數碼寶貝卡置於卡組下面",
                "选择 1 张废弃区中的白色 Lv.7 数码宝贝卡牌置于卡组最下方",
        ),
        RETURN_UNDER_GATE: PromptRef (
            "Return 1 2-color card from this Digimon's digivolution cards to the bottom of your deck to trash all digivolution cards of 1 opponent's Digimon?",
                "このデジモンの進化元から2色のカードを1枚デッキの下に戻して、相手のデジモン1体の進化元をすべて破棄する？",
                "將此數碼寶貝進化元中 1 張2色卡置於卡組下面，廢除 1 隻對方數碼寶貝的全部進化元？",
                "将此数码宝贝进化源中 1 张2色卡牌置于卡组最下方，丢弃 1 只对方数码宝贝的全部进化源？",
        ),
        RETURN_UNDER_PICK: PromptRef (
            "Choose a 2-color card from this Digimon's digivolution cards to return to the bottom of your deck",
                "デッキの下に戻すこのデジモンの進化元の2色のカードを1枚選ぶ",
                "選擇此數碼寶貝進化元中要置於卡組下面的 1 張2色卡",
                "选择此数码宝贝进化源中要置于卡组最下方的 1 张2色卡牌",
        ),
        TRASH_TARGET_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to trash all of its digivolution cards",
                "進化元をすべて破棄する相手のデジモンを1体選ぶ",
                "選擇要廢除全部進化元的 1 隻對方數碼寶貝",
                "选择要丢弃全部进化源的 1 只对方数码宝贝",
        ),
    }
    bt9_003("BT9-003") {
        DEBUFF_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to give -1000 DP for the turn",
                "ターン終了までDP-1000にする相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝，這個回合 DP值-1000",
                "选择 1 只对方数码宝贝，本回合 DP-1000",
        ),
    }
    bt9_006("BT9-006") {
        TRASH_GATE: PromptRef (
            "Trash 1 card in your hand to give this Digimon +1000 DP for the turn?",
                "手札を1枚破棄して、このデジモンにこのターンDP+1000を与える？",
                "廢除 1 張手牌，使此數碼寶貝這個回合 DP值+1000？",
                "丢弃 1 张手牌，使此数码宝贝本回合 DP+1000？",
        ),
        TRASH_PICK: PromptRef (
            "Choose 1 card in your hand to trash",
                "破棄する手札を1枚選ぶ",
                "選擇 1 張手牌廢除",
                "选择 1 张手牌丢弃",
        ),
    }
    bt9_008("BT9-008") {
        GROUP_GREYMON_OMNIMON_NAME: HeadingRef (
            "card with [Greymon] or [Omnimon] in its name",
                "名称に「グレイモン」か「オメガモン」を含むカード",
                "名稱包含「暴龍獸」或「奧米加獸」的卡片",
                "名称中包含“暴龙兽”或“奥米加兽”的卡牌",
        ),
        GROUP_X_ANTIBODY: HeadingRef (
            "[X Antibody]", "「X抗体」", "「X抗體」", "“X抗体”",
        ),
        NAME_PICK: PromptRef (
            "Add 1 revealed card with [Greymon] or [Omnimon] in its name to your hand",
                "オープンしたカードから、名称に「グレイモン」か「オメガモン」を含むカードを1枚手札に加える",
                "從翻開的卡片中選擇 1 張名稱包含「暴龍獸」或「奧米加獸」的卡片加入手牌",
                "从翻开的卡牌中选择 1 张名称中包含“暴龙兽”或“奥米加兽”的卡牌加入手牌",
        ),
        XAB_PICK: PromptRef (
            "Add 1 revealed card named [X Antibody] to your hand",
                "オープンしたカードから、名称が「X抗体」のカードを1枚手札に加える",
                "從翻開的卡片中選擇 1 張名稱為「X抗體」的卡片加入手牌",
                "从翻开的卡牌中选择 1 张名称为“X抗体”的卡牌加入手牌",
        ),
    }
    bt9_009("BT9-009") {
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with 3000 DP or less to delete",
                "消滅させるDP3000以下の相手のデジモンを1体選ぶ",
                "選擇要消滅的 1 隻 DP 值 3000 以下的對方數碼寶貝",
                "选择要消灭的 1 只 DP 不高于 3000 的对方数码宝贝",
        ),
    }
    bt9_012("BT9-012") {
        PREVENT_GATE: PromptRef (
            "Trash 2 same-level digivolution cards to prevent this Digimon from leaving play?",
                "同じLv.の進化元カード2枚を破棄して、このデジモンが場を離れるのを防ぐ？",
                "廢除 2 張相同Lv.的進化元卡，防止此數碼寶貝離場？",
                "丢弃 2 张Lv.相同的进化源卡，防止此数码宝贝离场？",
        ),
        LEVEL_PICK: PromptRef (
            "Choose the level to trash",
                "破棄するLv.を選ぶ",
                "選擇要廢除的Lv.",
                "选择要丢弃的Lv.",
        ),
        PAIR_PICK: PromptRef (
            "Choose 2 same-level digivolution cards to trash",
                "破棄する同じLv.の進化元カード2枚を選ぶ",
                "選擇要廢除的 2 張相同Lv.進化元卡",
                "选择要丢弃的 2 张Lv.相同的进化源卡",
        ),
    }
    bt9_014("BT9-014") {
        GRANT_PICK: PromptRef (
            "Choose 2 of your opponent's Digimon to gain \"[On Deletion] Lose 1 memory\" until the end of their next turn",
                "次の相手のターン終了まで「【消滅時】メモリー-1。」の効果を得る相手のデジモンを2体選ぶ",
                "選擇 2 隻對方數碼寶貝，直到下一個對方回合結束前造成「【消滅時】記憶體-1」的效果",
                "选择 2 只对方数码宝贝，直到下个对方的回合结束为止给与“【消灭时】内存值-1”效果",
        ),
        DELETE_PICK: PromptRef (
            "Choose any number of your opponent's Digimon whose total DP is 6000 or less to delete",
                "合計DP6000以下になるように相手のデジモンを好きな数選んで消滅させる",
                "選擇任意數量的對方數碼寶貝（DP值合計 6000 以下）將其消滅",
                "选择任意数量的对方数码宝贝（DP合计不高于 6000）将其消灭",
        ),
    }
    bt9_016("BT9-016") {
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with DP at or below this Digimon's DP to delete",
                "このデジモンのDP以下の相手のデジモンを1体選んで消滅させる",
                "選擇要消滅的 1 隻 DP值低於等於此數碼寶貝的DP值 的對方數碼寶貝",
                "选择要消灭的 1 只 DP不高于此数码宝贝DP 的对方数码宝贝",
        ),
    }
    bt9_017("BT9-017") {
        DELETE_LOWEST: PromptRef (
            "Choose 1 of your opponent's lowest DP Digimon to delete",
                "消滅させるDPが最も低い相手のデジモンを1体選ぶ",
                "選擇要消滅的 1 隻 DP值 最低的對方數碼寶貝",
                "选择要消灭的 1 只 DP 最低的对方数码宝贝",
        ),
    }
    bt9_018("BT9-018") {
        SUSPEND_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to suspend",
                "レストさせる相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝使其休息",
                "选择 1 只对方数码宝贝将其转换为休息状态",
        ),
        DELETE_GATE: PromptRef (
            "Delete the suspended opponent's Digimon (6000 DP or less)?",
                "レストした相手のデジモン（DP6000以下）を消滅させる？",
                "消滅這次休息的對方數碼寶貝（DP 值 6000 以下）？",
                "消灭本次转换为休息状态的对方数码宝贝（DP 不高于 6000）？",
        ),
    }
    bt9_020("BT9-020") {
        GROUP_GARURUMON_OR_OMNIMON: HeadingRef (
            "card with [Garurumon] or [Omnimon] in its name",
                "名称に「ガルルモン」か「オメガモン」を含むカード",
                "名稱包含「加魯魯獸」或「奧米加獸」的卡片",
                "名称中包含“加鲁鲁兽”或“奥米加兽”的卡牌",
        ),
        GROUP_X_ANTIBODY: HeadingRef (
            "[X Antibody]", "「X抗体」", "「X抗體」", "“X抗体”",
        ),
        REVEAL_NAME_PROMPT: PromptRef (
            "Choose 1 card with [Garurumon] or [Omnimon] in its name among the revealed cards to add to your hand",
                "オープンしたカードから、名称に「ガルルモン」/「オメガモン」を含むカードを1枚手札に加える",
                "從翻開的卡片中選擇 1 張名稱包含「加魯魯獸」或「奧米加獸」的卡片加入手牌",
                "从翻开的卡牌中选择 1 张名称中包含“加鲁鲁兽”或“奥米加兽”的卡牌加入手牌",
        ),
        REVEAL_X_PROMPT: PromptRef (
            "Choose 1 card named [X Antibody] among the revealed cards to add to your hand",
                "オープンしたカードから、名称が「X抗体」のカードを1枚手札に加える",
                "從翻開的卡片中選擇 1 張名稱為「X抗體」的卡片加入手牌",
                "从翻开的卡牌中选择 1 张名称为“X抗体”的卡牌加入手牌",
        ),
    }
    bt9_021("BT9-021") {
        RETURN_PICK: PromptRef (
            "Choose 1 of your opponent's level 3 Digimon to return to its owner's hand",
                "持ち主の手札に戻す、Lv.3の相手のデジモンを1体選ぶ",
                "選擇 1 隻Lv.3 的對方數碼寶貝放回其持有者手牌",
                "选择 1 只Lv.3 的对方数码宝贝放回其持有者手牌",
        ),
    }
    bt9_024("BT9-024") {
        PREVENT_GATE: PromptRef (
            "Trash 2 same-level digivolution cards to prevent this Digimon from being deleted in battle?",
                "進化元から同じLv.のカードを2枚破棄して、このデジモンがバトルで消滅するのを防ぐ？",
                "從進化元廢除 2 張相同Lv.的卡片，以防止此數碼寶貝在對戰中被消滅？",
                "从进化源丢弃 2 张Lv.相同的卡牌，以防止此数码宝贝在战斗中被消灭？",
        ),
        LEVEL_PICK: PromptRef (
            "Choose which level of digivolution cards to trash a pair of",
                "破棄する同Lv.の進化元のLv.を選ぶ",
                "選擇要廢除成對的進化元Lv.",
                "选择要丢弃成对的进化源Lv.",
        ),
        PAIR_PICK: PromptRef (
            "Choose 2 digivolution cards of that level to trash",
                "そのLv.の進化元を2枚選んで破棄する",
                "選擇該Lv.的 2 張進化元廢除",
                "选择该Lv.的 2 张进化源丢弃",
        ),
    }
    bt9_025("BT9-025") {
        UNSUSPEND_GATE: PromptRef (
            "Trash 2 cards in your hand to unsuspend this Digimon?",
                "手札を2枚破棄して、このデジモンをアクティブにする？",
                "廢除手牌 2 張，使此數碼寶貝置為活動狀態？",
                "丢弃手牌 2 张，使此数码宝贝转换为活跃状态？",
        ),
        TRASH_PICK: PromptRef (
            "Choose 2 cards in your hand to trash",
                "破棄する手札を2枚選ぶ",
                "選擇要廢除的 2 張手牌",
                "选择要丢弃的 2 张手牌",
        ),
    }
    bt9_028("BT9-028") {
        RETURN_PICK: PromptRef (
            "Choose 1 of your opponent's level 4 or lower Digimon to return to its owner's hand",
                "持ち主の手札に戻す、Lv.4以下の相手のデジモンを1体選ぶ",
                "選擇 1 隻Lv.4以下的對方數碼寶貝放回其持有者手牌",
                "选择 1 只等级不高于Lv.4的对方数码宝贝放回其持有者手牌",
        ),
    }
    bt9_029("BT9-029") {
        PLACE_GATE: PromptRef (
            "Pay 1 memory to place this Suijinmon under your Digimon with [Justimon]/[Raidenmon] in its name as its bottom digivolution card?",
                "1コスト支払うことで、このスイジンモンを名称に「ジャスティモン」か「ライデンモン」を含む自分のデジモンの一番下の進化元として置く？",
                "耗費 1 消耗值，將此水神獸放置為我方名稱包含「裁決獸」或「雷電獸」數碼寶貝的進化元下面？",
                "支付 1 费用，将此水神兽放置为我方名称中包含“正义兽”或“雷电兽”数码宝贝的进化源最下方？",
        ),
        PLACE_HOST_PICK: PromptRef (
            "Choose your Digimon with [Justimon]/[Raidenmon] in its name to place this card under",
                "このカードを下に置く、名称に「ジャスティモン」か「ライデンモン」を含む自分のデジモンを1体選ぶ",
                "選擇要將此卡片放置在其下面、名稱包含「裁決獸」或「雷電獸」的數碼寶貝",
                "选择要将此卡片放置在其下方、名称中包含“正义兽”或“雷电兽”的数码宝贝",
        ),
        TRASH_GATE: PromptRef (
            "Trash 1 card with the [Machine] or [Cyborg] trait from your hand to place 1 of your opponent's level 4 or lower Digimon at the bottom of its owner's deck?",
                "自分の手札から、特徴に「マシーン型」/「サイボーグ型」を持つカード1枚を破棄して、Lv.4以下の相手のデジモン1体を持ち主のデッキの下に置く？",
                "從我方手牌中，廢除1張擁有「機械型」/「生化型」特徵的卡片，將1隻Lv.4以下的對方數碼寶貝置於其持有者卡組下面？",
                "从我方的手牌中，丢弃1张拥有“机械型”/“改造型”特征的卡牌，将1只等级不高于Lv.4的对方数码宝贝置于其持有者卡组最下方？",
        ),
        TRASH_PICK: PromptRef (
            "Choose 1 card with the [Machine] or [Cyborg] trait in your hand to trash",
                "自分の手札から、破棄する特徴に「マシーン型」/「サイボーグ型」を持つカードを1枚選ぶ",
                "從我方手牌中，選擇要廢除的1張擁有「機械型」/「生化型」特徵的卡片",
                "从我方的手牌中，选择要丢弃的1张拥有“机械型”/“改造型”特征的卡牌",
        ),
        DECK_PICK: PromptRef (
            "Choose 1 of your opponent's level 4 or lower Digimon to place at the bottom of its owner's deck",
                "持ち主のデッキの下に置く、Lv.4以下の相手のデジモンを1体選ぶ",
                "選擇 1 隻Lv.4 以下的對方數碼寶貝置於其持有者卡組下面",
                "选择 1 只等级不高于Lv.4的对方数码宝贝置于其持有者卡组最下方",
        ),
        RETURN_PICK: PromptRef (
            "Choose 1 of your opponent's level 4 or lower Digimon to return to its owner's hand",
                "持ち主の手札に戻す、Lv.4以下の相手のデジモンを1体選ぶ",
                "選擇 1 隻Lv.4 以下的對方數碼寶貝放回其持有者手牌",
                "选择 1 只等级不高于Lv.4的对方数码宝贝放回到其持有者手牌",
        ),
    }
    bt9_030("BT9-030") {
        PLAY_GATE: PromptRef (
            "Play 1 [Piranimon] Digimon from this Digimon's digivolution cards without paying its cost?",
                "このデジモンの進化元から、名称に「ピラニモン」を含むデジモンを1枚コストを支払わず登場させる？",
                "從此數碼寶貝的進化元中，不需耗費消耗值登場 1 張名稱包含「食人魚獸」的數碼寶貝？",
                "从此数码宝贝的进化源中，不支付费用登场 1 张名称中包含“水虎鱼兽”的数码宝贝？",
        ),
        PLAY_PICK: PromptRef (
            "Choose a [Piranimon] digivolution card to play as a new Digimon for free",
                "コストを支払わず登場させる「ピラニモン」の進化元を1枚選ぶ",
                "選擇 1 張要不需耗費消耗值登場的「食人魚獸」進化元",
                "选择 1 张要不支付费用登场的“水虎鱼兽”进化源",
        ),
    }
    bt9_034("BT9-034") {
        ADD_GATE: PromptRef (
            "Add the top card of your security stack to your hand (then ＜Recovery +1 (Deck)＞)?",
                "セキュリティを上から1枚手札に加える（その後≪リカバリー+1《デッキ》≫）？",
                "將安全區最上面 1 張卡片加入手牌（隨後《復活+1《卡組》》）？",
                "将安防区最上方 1 张卡牌加入手牌（随后《恢复+1〈卡组〉》）？",
        ),
        LOOK: PromptRef (
            "Look at the top card of your security stack",
                "セキュリティを上から1枚確認する",
                "查看安全區最上面 1 張卡片",
                "查看安防区最上方 1 张卡牌",
        ),
    }
    bt9_036("BT9-036") {
        DEBUFF_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to get -2000 DP for the turn",
                "ターン終了まで DP-2000 する相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝，直到回合結束 DP值-2000",
                "选择 1 只对方数码宝贝，直到回合结束 DP -2000",
        ),
    }
    bt9_037("BT9-037") {
        DEBUFF_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to get -2000 DP for the turn",
                "ターン終了まで DP-2000 する相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝，直到回合結束DP值-2000",
                "选择 1 只对方数码宝贝，直到回合结束DP-2000",
        ),
    }
    bt9_038("BT9-038") {
        GRANT_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to gain ＜Security Attack -1＞ until the end of your opponent's next turn",
                "次の相手のターン終了まで≪セキュリティアタック-1≫を得る相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝獲得《安全區攻擊-1》，直到下一個對方回合結束",
                "选择 1 只对方数码宝贝获得《安防攻击-1》，直到下个对方的回合结束",
        ),
    }
    bt9_040("BT9-040") {
        GRANT_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to gain ＜Security Attack -1＞ until the end of your opponent's turn",
                "相手のターン終了まで≪セキュリティアタック-1≫を得る相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝獲得《安全區攻擊-1》，直到對方回合結束",
                "选择 1 只对方数码宝贝获得《安防攻击-1》，直到对方的回合结束",
        ),
    }
    bt9_041("BT9-041") {
        DEBUFF_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to get -2000 DP per yellow/red Tamer you have in play",
                "自分の黄か赤のテイマー1体ごとに DP-2000 する相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝，我方每有 1 隻黃色或紅色馴獸師，DP值-2000",
                "选择 1 只对方数码宝贝，我方的场上每存在 1 张黄色或红色驯兽师，DP-2000",
        ),
    }
    bt9_042("BT9-042") {
        PLACE_GATE: PromptRef (
            "Pay 1 memory to place this Raijinmon under your [Justimon]/[Raidenmon] Digimon as its bottom digivolution card?",
                "1コスト支払うことで、このライジンモンを名称に「ジャスティモン」か「ライデンモン」を含む自分のデジモンの一番下の進化元として置く？",
                "耗費 1 消耗值，將此雷神獸放置為我方名稱包含「裁決獸」或「雷電獸」數碼寶貝的最下面進化元？",
                "支付 1 费用，将此雷神兽放置为我方名称中包含“正义兽”或“雷电兽”数码宝贝的最下方进化源？",
        ),
        PLACE_HOST_PICK: PromptRef (
            "Choose your [Justimon]/[Raidenmon] Digimon to place this card under",
                "このカードを下に置く、名称に「ジャスティモン」か「ライデンモン」を含む自分のデジモンを1体選ぶ",
                "選擇要將此卡片放置在其下面、名稱包含「裁決獸」或「雷電獸」的我方數碼寶貝",
                "选择要将此卡片放置在其下方、名称中包含“正义兽”或“雷电兽”的我方数码宝贝",
        ),
        TRASH_GATE: PromptRef (
            "Trash 1 [Machine]/[Cyborg] trait Digimon card from your hand to give 1 of your opponent's Digimon -4000 DP for the turn?",
                "手札の特徴に「マシーン型」か「サイボーグ型」を持つデジモンカードを1枚破棄して、相手のデジモン1体を DP-4000 する？",
                "從手牌廢除 1 張帶「機械型」或「生化型」特徵的數碼寶貝卡，使對方 1 隻數碼寶貝這個回合 DP值-4000？",
                "从手牌丢弃 1 张带“机械型”或“改造型”特征的数码宝贝卡牌，使对方 1 只数码宝贝本回合 DP -4000？",
        ),
        TRASH_CARD_PICK: PromptRef (
            "Choose a [Machine]/[Cyborg] trait Digimon card to trash from your hand",
                "手札から破棄する、特徴に「マシーン型」か「サイボーグ型」を持つデジモンカードを1枚選ぶ",
                "選擇 1 張要從手牌廢除、帶「機械型」或「生化型」特徵的數碼寶貝卡",
                "选择 1 张要从手牌丢弃、带“机械型”或“改造型”特征的数码宝贝卡牌",
        ),
        DEBUFF_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to get -4000 DP for the turn",
                "ターン終了まで DP-4000 する相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝，直到回合結束 DP值-4000",
                "选择 1 只对方数码宝贝，直到回合结束 DP -4000",
        ),
    }
    bt9_043("BT9-043") {
        UNSUSPEND_GATE: PromptRef (
            "Add the top card of your security stack to your hand to unsuspend this Digimon?",
                "セキュリティを上から1枚手札に加えて、このデジモンをアクティブにする？",
                "將安全區最上面 1 張卡片加入手牌，將此數碼寶貝置為活動狀態？",
                "将安防区最上方 1 张卡牌加入手牌，将此数码宝贝转换为活跃状态？",
        ),
    }
    bt9_044("BT9-044") {
        SWITCH_GATE: PromptRef (
            "Switch the target of the attack to this Magnamon?",
                "アタックの対象をこのマグナモンに変更する？",
                "將攻擊對象切換為此金甲龍獸？",
                "将攻击目标切换为此金甲龙兽？",
        ),
        PREVENT_GATE: PromptRef (
            "Place the top card of this Digimon on top of your security stack face down to prevent the deletion?",
                "このデジモンの一番上のカードをセキュリティの上に裏向きで置いて、この消滅を無効にする？",
                "將此數碼寶貝最上面卡片背面朝上放置在安全區上面，以阻止此消滅？",
                "将此数码宝贝最上方卡牌正面朝下放置在安防区最上方，以阻止此消灭？",
        ),
    }
    bt9_046("BT9-046") {
        GROUP_INSECTOID_OR_MACHINE: HeadingRef (
            "card with [Insectoid] or [Machine] in its traits",
                "特徴に「昆虫型」か「マシーン型」を持つカード",
                "擁有「昆蟲型」或「機械型」特徵的卡片",
                "拥有“昆虫型”或“机械型”特征的卡牌",
        ),
        GROUP_X_ANTIBODY: HeadingRef (
            "[X Antibody]", "「X抗体」", "「X抗體」", "“X抗体”",
        ),
        REVEAL_PROMPT: PromptRef (
            "Add 1 revealed card with [Insectoid] or [Machine] in its traits and 1 [X Antibody] to your hand",
                "オープンしたカードから特徴に「昆虫型」か「マシーン型」を持つカード1枚と名称が「X抗体」のカード1枚を手札に加える",
                "從翻開的卡片中將 1 張擁有「昆蟲型」或「機械型」特徵的卡片和 1 張[X抗體]加入手牌",
                "从翻开的卡牌中将 1 张拥有“昆虫型”或“机械型”特征的卡牌和 1 张[X抗体]加入手牌",
        ),
    }
    bt9_050("BT9-050") {
        PLAY_GATE: PromptRef (
            "Play 1 [Leomon] from this Digimon's digivolution cards without paying its cost?",
                "このデジモンの進化元から[レオモン]を1枚コストを支払わず登場させる？",
                "從此數碼寶貝的進化元不需耗費消耗值登場 1 張[獅子獸]？",
                "从此数码宝贝的进化源不支付费用登场 1 张“狮子兽”？",
        ),
        PLAY_PICK: PromptRef (
            "Choose 1 [Leomon] digivolution card to play",
                "登場させる進化元の[レオモン]を1枚選ぶ",
                "選擇要登場的 1 張[獅子獸]進化元",
                "选择要登场的1张“狮子兽”进化源",
        ),
    }
    bt9_051("BT9-051") {
        PLAY_GATE: PromptRef (
            "Play 1 [Leomon] from this Digimon's digivolution cards without paying its cost?",
                "このデジモンの進化元から[レオモン]を1枚コストを支払わず登場させる？",
                "從此數碼寶貝的進化元不需耗費消耗值登場 1 張[獅子獸]？",
                "从此数码宝贝的进化源不支付费用登场 1 张[狮子兽]？",
        ),
        PLAY_PICK: PromptRef (
            "Choose 1 [Leomon] digivolution card to play",
                "登場させる進化元の[レオモン]を1枚選ぶ",
                "選擇要登場的 1 張[獅子獸]進化元",
                "选择要登场的1张[狮子兽]进化源",
        ),
    }
    bt9_052("BT9-052") {
        SUSPEND_PROMPT: PromptRef (
            "Choose 1 of your opponent's Digimon to suspend",
                "レストさせる相手のデジモンを1体選ぶ",
                "選擇要使其休息的 1 隻對方數碼寶貝",
                "选择要转换为休息状态的 1 只对方数码宝贝",
        ),
        SWITCH_PICK: PromptRef (
            "Choose the opponent's suspended Digimon to switch the attack onto",
                "アタックの対象を変更するレスト状態の相手のデジモンを選ぶ",
                "選擇要將攻擊對象變為的對方休息狀態數碼寶貝",
                "选择要将攻击对象变更为的对方休息状态数码宝贝",
        ),
    }
    bt9_054("BT9-054") {
        PLACE_GATE: PromptRef (
            "Pay 1 memory to place this Fujinmon under your [Justimon]/[Raidenmon] Digimon as its bottom digivolution card?",
                "1コスト支払うことで、このフウジンモンを名称に「ジャスティモン」か「ライデンモン」を含む自分のデジモンの一番下の進化元として置く？",
                "耗費 1 消耗值，將此風神獸放置為我方名稱包含「裁決獸」或「雷電獸」數碼寶貝的最下面進化元？",
                "支付 1 费用，将此风神兽放置为我方名称中包含“正义兽”或“雷电兽”数码宝贝的最下方进化源？",
        ),
        PLACE_HOST_PICK: PromptRef (
            "Choose your [Justimon]/[Raidenmon] Digimon to place this card under",
                "このカードを下に置く、名称に「ジャスティモン」か「ライデンモン」を含む自分のデジモンを1体選ぶ",
                "選擇要將此卡片放置在其下面、名稱包含「裁決獸」或「雷電獸」的我方數碼寶貝",
                "选择要将此卡片放置在其下方、名称中包含“正义兽”或“雷电兽”的我方数码宝贝",
        ),
        TRASH_GATE: PromptRef (
            "Trash 1 [Machine]/[Cyborg] trait Digimon card from your hand to suspend 1 of your opponent's Digimon?",
                "手札の特徴に「マシーン型」か「サイボーグ型」を持つデジモンカードを1枚破棄して、相手のデジモンを1体レストさせる？",
                "從手牌廢除 1 張帶「機械型」或「生化型」特徵的數碼寶貝卡，使對方 1 隻數碼寶貝休息？",
                "从手牌丢弃 1 张带“机械型”或“改造型”特征的数码宝贝卡牌，将对方 1 只数码宝贝转换为休息状态？",
        ),
        TRASH_CARD_PICK: PromptRef (
            "Choose a [Machine]/[Cyborg] trait Digimon card to trash from your hand",
                "手札から破棄する、特徴に「マシーン型」か「サイボーグ型」を持つデジモンカードを1枚選ぶ",
                "選擇 1 張要從手牌廢除、帶「機械型」或「生化型」特徵的數碼寶貝卡",
                "选择 1 张要从手牌丢弃、带“机械型”或“改造型”特征的数码宝贝卡牌",
        ),
        SUSPEND_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to suspend",
                "レストさせる相手のデジモンを1体選ぶ",
                "選擇要使其休息的 1 隻對方數碼寶貝",
                "选择要转换为休息状态的 1 只对方数码宝贝",
        ),
        INH_SUSPEND_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with 5000 DP or less to suspend",
                "レストさせる、DP5000以下の相手のデジモンを1体選ぶ",
                "選擇要使其休息的 1 隻 DP 值 5000 以下的對方數碼寶貝",
                "选择要转换为休息状态的 1 只 DP 不高于 5000 的对方数码宝贝",
        ),
    }
    bt9_055("BT9-055") {
        SUSPEND_DV: PromptRef (
            "Choose 1 of your opponent's Digimon to suspend",
                "レストさせる相手のデジモンを1体選ぶ",
                "選擇要使其休息的 1 隻對方數碼寶貝",
                "选择要转换为休息状态的 1 只对方数码宝贝",
        ),
        SWITCH_PICK: PromptRef (
            "Choose the opponent's suspended Digimon to switch the attack onto",
                "アタックの対象を変更するレスト状態の相手のデジモンを選ぶ",
                "選擇要將攻擊對象變為的對方休息狀態數碼寶貝",
                "选择要将攻击对象变更为的对方休息状态数码宝贝",
        ),
        SUSPEND_EOA: PromptRef (
            "Choose 1 of your opponent's Digimon to suspend",
                "レストさせる相手のデジモンを1体選ぶ",
                "選擇要使其休息的 1 隻對方數碼寶貝",
                "选择要转换为休息状态的 1 只对方数码宝贝",
        ),
    }
    bt9_056("BT9-056") {
        UNSUSPEND_SELF: PromptRef (
            "Unsuspend this Digimon?",
            "このデジモンをアクティブにする？",
            "要將此數碼寶貝置為活動狀態嗎？",
            "是否将此数码宝贝转换为活跃状态？",
        ),
        SUSPEND_PROMPT: PromptRef (
            "Choose 1 of your opponent's Digimon or Tamers to suspend",
                "レストさせる相手のデジモンかテイマーを1体選ぶ",
                "選擇要使其休息的 1 隻對方數碼寶貝或馴獸師",
                "选择要转换为休息状态的对方 1 只数码宝贝或 1 张驯兽师",
        ),
    }
    bt9_058("BT9-058") {
        TRASH_GATE: PromptRef (
            "Trash 1 [X Antibody]-trait card from your hand to draw 2 cards?",
                "手札から特徴に「X抗体」を持つカードを1枚破棄して2枚ドローする？",
                "是否從手牌廢除 1 張擁有「X抗體」特徵的卡片來抽 2 張卡片？",
                "是否从手牌丢弃 1 张拥有“X抗体”特征的卡牌来抽 2 张卡牌？",
        ),
        TRASH_PICK: PromptRef (
            "Choose 1 [X Antibody]-trait card in your hand to trash (then draw 2)",
                "破棄する特徴に「X抗体」を持つ手札を1枚選ぶ（その後2枚ドロー）",
                "選擇要廢除的 1 張擁有「X抗體」特徵的手牌（之後抽 2 張）",
                "选择要丢弃的 1 张拥有“X抗体”特征的手牌（之后抽 2 张）",
        ),
    }
    bt9_062("BT9-062") {
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with play cost 5 or less to delete",
                "消滅させる登場コスト5以下の相手のデジモンを1体選ぶ",
                "選擇要消滅的 1 隻登場消耗值 5 以下的對方數碼寶貝",
                "选择要消灭的 1 只登场费用不高于 5 的的对方数码宝贝",
        ),
    }
    bt9_064("BT9-064") {
        GROUP_ALPHAMON_NAME: HeadingRef (
            "card with [Alphamon] in its name",
                "名称に「アルファモン」を含むカード",
                "名稱包含「阿爾法獸」的卡片",
                "名称中包含“阿尔法兽”的卡牌",
        ),
        GROUP_X_ANTIBODY_UNDER: HeadingRef (
            "card with [X Antibody] in its traits",
                "特徴に「X抗体」を持つカード",
                "擁有「X抗體」特徵的卡片",
                "拥有“X抗体”特征的卡牌",
        ),
        NAME_PICK: PromptRef (
            "Add 1 revealed card with [Alphamon] in its name to your hand",
                "オープンしたカードから、名称に「アルファモン」を含むカードを1枚手札に加える",
                "從翻開的卡片中選擇 1 張名稱包含「阿爾法獸」的卡片加入手牌",
                "从翻开的卡牌中选择 1 张名称中包含「阿尔法兽」的卡牌加入手牌",
        ),
        XAB_PICK: PromptRef (
            "Place 1 revealed [X Antibody]-trait card under this Digimon as its bottom digivolution card",
                "オープンした特徴に「X抗体」を持つカードを1枚このデジモンの進化元の一番下に置く",
                "將翻開的 1 張擁有「X抗體」特徵的卡片置於此數碼寶貝的進化元下面",
                "将翻开的 1 张拥有“X抗体”特征的卡牌置于此数码宝贝的进化源最下方",
        ),
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with play cost 5 or less to delete",
                "消滅させる登場コスト5以下の相手のデジモンを1体選ぶ",
                "選擇要消滅的 1 隻登場消耗值5以下的對方數碼寶貝",
                "选择要消灭的 1 只登场费用不高于5的对方数码宝贝",
        ),
    }
    bt9_065("BT9-065") {
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon or Tamers with play cost 3 or less to delete",
                "消滅させる登場コスト3以下の相手のデジモンかテイマーを1体選ぶ",
                "選擇要消滅的 1 隻登場消耗值 3 以下的對方數碼寶貝或馴獸師",
                "选择要消灭的对方 1 只登场费用不高于 3 的数码宝贝或 1 张登场费用不高于 3 的驯兽师",
        ),
    }
    bt9_066("BT9-066") {
        PLACE_PICK: PromptRef (
            "Choose 1 [X Antibody]-trait card in your trash to place under this Digimon (bottom)",
                "このデジモンの進化元の一番下に置く特徴に「X抗体」を持つトラッシュのカードを1枚選ぶ",
                "選擇 1 張廢卡區中擁有「X抗體」特徵的卡，置於此數碼寶貝進化元最下面",
                "选择 1 张废弃区中拥有“X抗体”特征的卡，置于此数码宝贝进化源最下方",
        ),
        DEDIGIVOLVE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to ＜De-Digivolve 1＞",
                "≪退化1≫させる相手のデジモンを1体選ぶ",
                "選擇要進行《退化1》的對方數碼寶貝 1 隻",
                "选择要进行《退化1》的对方数码宝贝 1 只",
        ),
    }
    bt9_067("BT9-067") {
        DEDIGIVOLVE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to ＜De-Digivolve 1＞",
                "≪退化1≫させる相手のデジモンを1体選ぶ",
                "選擇要進行《退化1》的對方數碼寶貝 1 隻",
                "选择要进行《退化1》的对方数码宝贝 1 只",
        ),
    }
    bt9_068("BT9-068") {
        DEDIGIVOLVE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to ＜De-Digivolve 1＞",
                "≪退化1≫させる相手のデジモンを1体選ぶ",
                "選擇要進行《退化1》的對方數碼寶貝 1 隻",
                "选择要进行《退化1》的对方数码宝贝 1 只",
        ),
    }
    bt9_069("BT9-069") {
        UNSUSPEND_PICK: PromptRef (
            "Choose up to 2 Digimon and/or Tamers (yours or your opponent's) to unsuspend",
                "アクティブにする最大2体のデジモンやテイマー（自分か相手）を選ぶ",
                "選擇至多 2 隻要置為活動狀態的數碼寶貝或馴獸師（我方或對方）",
                "选择最多 2 只要转换为活跃状态的数码宝贝或驯兽师（我方或对方）",
        ),
    }
    bt9_071("BT9-071") {
        GROUP_ADD_UNDEAD_DARK_ANIMAL: HeadingRef (
            "card with [Undead] or [Dark Animal] in one of its traits",
                "特徴に「アンデッド型」か「魔獣型」を含むカード",
                "擁有「不死型」或「魔獸型」特徵的卡片",
                "特征中包含“不死型”或“魔兽型”的卡牌",
        ),
        GROUP_TRASH_UNDEAD_DARK_ANIMAL: HeadingRef (
            "card with [Undead] or [Dark Animal] in one of its traits",
                "特徴に「アンデッド型」か「魔獣型」を含むカード",
                "擁有「不死型」或「魔獸型」特徵的卡片",
                "特征中包含“不死型”或“魔兽型”的卡牌",
        ),
        ADD_PICK: PromptRef (
            "Add 1 revealed card with [Undead] or [Dark Animal] in one of its traits to your hand",
                "オープンした特徴に「アンデッド型」/「魔獣型」を含むカードを1枚手札に加える",
                "將翻開的擁有「不死型」/「魔獸型」特徵的卡片 1 張加入手牌",
                "将翻开的特征中包含“不死型”/“魔兽型”的卡牌 1 张加入手牌",
        ),
        TRASH_PICK: PromptRef (
            "Trash 1 revealed card with [Undead] or [Dark Animal] in one of its traits",
                "オープンした特徴に「アンデッド型」/「魔獣型」を含むカードを1枚破棄する",
                "廢除翻開的擁有「不死型」/「魔獸型」特徵的卡片 1 張",
                "丢弃翻开的特征中包含“不死型”/“魔兽型”的卡牌 1 张",
        ),
        DIGIVOLVE_PICK: PromptRef (
            "Choose the [Undead]/[Dark Animal]-trait Digimon card in your trash to digivolve into",
                "進化先となる、トラッシュの特徴に「アンデッド型」/「魔獣型」を持つデジモンカードを選ぶ",
                "選擇要進化成的、廢卡區中擁有「不死型」/「魔獸型」特徵的數碼寶貝卡",
                "选择要进化成的、废弃区中拥有“不死型”/“魔兽型”特征的数码宝贝卡牌",
        ),
    }
    bt9_072("BT9-072") {
        GROUP_TWO_COLOR_PURPLE: HeadingRef (
            "2-color purple card",
                "紫を含む2色のカード",
                "含有紫色的2色卡片",
                "包含紫色的2色卡牌",
        ),
        ADD_PICK: PromptRef (
            "Add 1 revealed 2-color card that includes purple to your hand",
                "オープンした、紫を含む2色のカードを1枚手札に加える",
                "將翻開的、含有紫色的2色卡片 1 張加入手牌",
                "将翻开的、包含紫色的2色卡牌 1 张加入手牌",
        ),
    }
    bt9_073("BT9-073") {
        DIGIVOLVE_PICK: PromptRef (
            "Choose the [Undead]/[Dark Animal]-trait Digimon card in your trash to digivolve into",
                "進化先となる、トラッシュの特徴に「アンデッド型」/「魔獣型」を持つデジモンカードを選ぶ",
                "選擇要進化成的、廢卡區中擁有「不死型」/「魔獸型」特徵的數碼寶貝卡",
                "选择要进化成的、废弃区中拥有“不死型”/“魔兽型”特征的数码宝贝卡牌",
        ),
    }
    bt9_075("BT9-075") {
        TRASH_GATE: PromptRef (
            "Trash 1 [Dex]/[DeathX]-name or [X Antibody]-trait card from your hand to gain 1 memory?",
                "手札の名称に「デクス」を含むか特徴に「X抗体」を持つカードを1枚破棄して、メモリー+1？",
                "廢除手牌 1 張名稱包含「死X(死亡)」或擁有「X抗體」特徵的卡片，記憶體+1？",
                "丢弃手牌 1 张名称中包含“死X”或拥有“X抗体”特征的卡牌，内存值+1？",
        ),
        TRASH_PICK: PromptRef (
            "Choose a [Dex]/[DeathX]-name or [X Antibody]-trait card in your hand to trash",
                "破棄する、手札の名称に「デクス」を含むか特徴に「X抗体」を持つカードを1枚選ぶ",
                "選擇要廢除的、手牌中名稱包含「死X(死亡)」或擁有「X抗體」特徵的卡片",
                "选择要丢弃的、手牌中名称中包含“死X”或拥有“X抗体”特征的卡牌",
        ),
        GRANT_PICK: PromptRef (
            "Choose 1 of your Digimon to gain ＜Blocker＞ and ＜Retaliation＞ until the end of your opponent's next turn",
                "次の相手のターン終了まで≪ブロッカー≫と≪道連れ≫を得る、自分のデジモンを1体選ぶ",
                "選擇 1 隻我方數碼寶貝，使其在下一個對方回合結束前獲得《格擋》與《同行》",
                "选择 1 只我方数码宝贝，使其在下个对方的回合结束前获得《阻挡者》与《同归于尽》",
        ),
    }
    bt9_076("BT9-076") {
        TRASH_GATE: PromptRef (
            "Trash 1 card from your hand? (a purple card deletes an opponent's level 3 Digimon; a yellow card gives an opponent's Digimon -3000 DP)",
                "手札を1枚破棄する？（紫なら相手のLv.3デジモンを消滅、黄なら相手のデジモン1体をDP-3000）",
                "是否廢除手牌 1 張？（紫色則消滅 1 隻對方Lv.3數碼寶貝，黃色則使 1 隻對方數碼寶貝DP值-3000）",
                "是否丢弃手牌 1 张？（紫色则消灭 1 只对方Lv.3数码宝贝，黄色则使 1 只对方数码宝贝DP-3000）",
        ),
        TRASH_PICK: PromptRef (
            "Choose 1 card in your hand to trash",
                "破棄する手札を1枚選ぶ",
                "選擇要廢除的手牌 1 張",
                "选择要丢弃的手牌 1 张",
        ),
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's level 3 Digimon to delete (you trashed a purple card)",
                "消滅させる、Lv.3の相手のデジモンを1体選ぶ（紫を破棄した）",
                "選擇要消滅的 1 隻對方Lv.3數碼寶貝（我方廢除了紫色卡片）",
                "选择要消灭的 1 只对方Lv.3数码宝贝（我方丢弃了紫色卡牌）",
        ),
        DP_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to get -3000 DP for the turn (you trashed a yellow card)",
                "このターンの間DP-3000する相手のデジモンを1体選ぶ（黄を破棄した）",
                "選擇 1 隻對方數碼寶貝這個回合DP值-3000（我方廢除了黃色卡片）",
                "选择 1 只对方数码宝贝本回合DP-3000（我方丢弃了黄色卡牌）",
        ),
    }
    bt9_077("BT9-077") {
        TRASH_GATE: PromptRef (
            "Trash 1 [Undead]/[Dark Animal]-trait card from your hand to give this Digimon +3000 DP for the turn?",
                "手札の特徴に「アンデッド型」/「魔獣型」を持つカードを1枚破棄して、このデジモンをこのターンの間DP+3000する？",
                "廢除手牌 1 張擁有「不死型」/「魔獸型」特徵的卡片，使此數碼寶貝這個回合 DP值+3000？",
                "丢弃手牌 1 张拥有“不死型”/“魔兽型”特征的卡牌，使此数码宝贝本回合 DP+3000？",
        ),
        TRASH_PICK: PromptRef (
            "Choose a [Undead]/[Dark Animal]-trait card in your hand to trash",
                "破棄する手札の特徴に「アンデッド型」/「魔獣型」を持つカードを1枚選ぶ",
                "選擇要廢除的手牌中擁有「不死型」/「魔獸型」特徵的卡片",
                "选择要丢弃的手牌中拥有“不死型”/“魔兽型”特征的卡牌",
        ),
    }
    bt9_078("BT9-078") {
        TRASH_GATE: PromptRef (
            "Trash 1 [Dex]/[DeathX]-name or [X Antibody]-trait card from your hand to gain 1 memory?",
                "手札から、名称に「デクス」を含むか特徴に「X抗体」を持つカード1枚を破棄して、メモリー+1？",
                "從手牌廢除 1 張名稱包含「死X(死亡)」或擁有「X抗體」特徵的卡片，記憶體+1？",
                "从手牌丢弃 1 张名称中包含“死X”或拥有“X抗体”特征的卡牌，内存值+1？",
        ),
        TRASH_PICK: PromptRef (
            "Choose a [Dex]/[DeathX]-name or [X Antibody]-trait card in your hand to trash",
                "破棄する、手札の名称に「デクス」を含むか特徴に「X抗体」を持つカードを1枚選ぶ",
                "選擇要廢除的、手牌中名稱包含「死X(死亡)」或擁有「X抗體」特徵的卡片",
                "选择要丢弃的、手牌中名称中包含“死X”或拥有“X抗体”特征的卡牌",
        ),
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's level 4 or lower Digimon to delete",
                "消滅させる、Lv.4以下の相手のデジモンを1体選ぶ",
                "選擇要消滅的 1 隻Lv.4 以下的對方數碼寶貝",
                "选择要消灭的 1 只等级不高于 Lv.4的对方数码宝贝",
        ),
    }
