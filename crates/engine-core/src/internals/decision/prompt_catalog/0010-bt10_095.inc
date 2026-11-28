    bt10_095("BT10-095") {
        MODE_PROMPT: PromptRef (
            "Choose one effect to activate",
                "発動する効果を1つ選ぶ",
                "選擇要發動的 1 項效果",
                "选择要发动的 1 个效果",
        ),
        MODE_SECA: PromptRef (
            "Give 1 of your [Xros Heart] trait Digimon ＜Security Attack +1＞ for the turn",
                "このターンの間、特徴に「クロスハート」を持つ自分のデジモン1体は≪セキュリティアタック+1≫を得る",
                "使我方1隻擁有「Xros Heart」特徵的數碼寶貝這個回合獲得《安全區攻擊+1》",
                "使我方1只拥有“Xros Heart”特征的数码宝贝在本回合获得《安防攻击+1》",
        ),
        MODE_DRAW2: PromptRef (
            "＜Draw 2＞", "≪2ドロー≫", "《2抽》", "《抽2张卡》",
        ),
        SECA_TARGET: PromptRef (
            "Choose 1 of your [Xros Heart] Digimon to gain ＜Security Attack +1＞ for the turn",
                "ターン終了まで≪セキュリティアタック+1≫を得る特徴に[クロスハート]を持つ自分のデジモンを1体選ぶ",
                "選擇 1 隻擁有「Xros Heart」特徵的我方數碼寶貝，獲得《安全區攻擊+1》直到回合結束",
                "选择 1 只拥有“Xros Heart”特征的我方数码宝贝，获得《安防攻击+1》直到回合结束",
        ),
    }
    bt10_096("BT10-096") {
        GROUP_XROS_HEART_ADD: HeadingRef (
            "Digimon card with [Xros Heart] in its traits",
                "特徴に「クロスハート」を持つデジモンカード",
                "擁有「Xros Heart」特徵的數碼寶貝卡",
                "拥有“Xros Heart”特征的数码宝贝卡牌",
        ),
        GROUP_TAIKI_PLAY: HeadingRef (
            "[Taiki Kudo]",
                "「工藤タイキ」",
                "「工藤大樹」",
                "“工藤大器”",
        ),
        COMPARATOR_PROMPT: PromptRef (
            "Choose 1 of your level 4 or higher Digimon with [Shoutmon] in its name (the DP comparator)",
                "DPを比べる、名称に「シャウトモン」を含むLv.4以上の自分のデジモンを1体選ぶ",
                "選擇我方 1 隻名稱包含「咆哮獸」Lv.4以上的數碼寶貝（比較DP值用）",
                "选择我方 1 只Lv.4或更高等级且名称中包含“高吼兽”的数码宝贝（比较DP用）",
        ),
        DELETE_PROMPT: PromptRef (
            "Choose your opponent's Digimon to delete (DP ≤ the chosen Digimon)",
                "消滅させる相手のデジモン（選んだデジモンのDP以下）を選ぶ",
                "選擇要消滅的對方數碼寶貝（DP值低於等於所選數碼寶貝的DP值）",
                "选择要消灭的对方数码宝贝（DP不高于所选数码宝贝的DP）",
        ),
        SEC_ADD_PICK: PromptRef (
            "Choose 1 revealed Digimon card with [Xros Heart] in its traits to add to hand",
                "手札に加えるオープンした特徴に「クロスハート」を持つデジモンカード1枚を選ぶ",
                "選擇翻開的 1 張擁有「Xros Heart」特徵的數碼寶貝卡加入手牌",
                "选择翻开的 1 张拥有“Xros Heart”特征的数码宝贝卡牌加入手牌",
        ),
        SEC_PLAY_PICK: PromptRef (
            "Choose 1 revealed [Taiki Kudo] to play without paying",
                "コストを支払わずに登場させるオープンした[工藤タイキ]1枚を選ぶ",
                "選擇翻開的 1 張「工藤大樹」不需耗費消耗值登場",
                "选择翻开的 1 张“工藤大器”不支付费用登场",
        ),
    }
    bt10_097("BT10-097") {
        GROUP_BLUE_FLARE_ADD: HeadingRef (
            "cards with [Blue Flare] in their traits",
                "特徴に「ブルーフレア」を持つカード",
                "擁有「Blue Flare」特徵的卡片",
                "拥有“蓝色闪耀”特征的卡牌",
        ),
        GROUP_PLAY_KIRIHA: HeadingRef (
            "[Kiriha Aonuma]",
                "「蒼沼キリハ」",
                "「蒼沼桐葉」",
                "“苍沼切羽”",
        ),
        ADD_PICK: PromptRef (
            "Choose the [Blue Flare]-trait cards among the revealed cards to add to your hand",
                "オープンしたカードから手札に加える[ブルーフレア]の特徴を持つカードを選ぶ",
                "從翻開的卡片中選擇要加入手牌的擁有[Blue Flare]特徵的卡片",
                "从翻开的卡牌中选择要加入手牌的拥有[蓝色闪耀]特征的卡牌",
        ),
        DELAY_GATE: PromptRef (
            "Trash [Blazing Memory Boost!] to gain 2 memory?",
                "「ブレイジング・メモリーブースト！！」を破棄して、メモリー+2する？",
                "廢除「熾熱・記憶體提升！！」，記憶體+2？",
                "丢弃「炽烈·内存值推进！！」，内存值+2？",
        ),
        PLAY_KIRIHA_PICK: PromptRef (
            "Choose 1 [Kiriha Aonuma] among the revealed cards to play without paying its memory cost",
                "オープンしたカードからコストを支払わずに登場させる[蒼沼キリハ]1枚を選ぶ",
                "從翻開的卡片中選擇 1 張不需耗費消耗值登場的[蒼沼桐葉]",
                "从翻开的卡牌中选择1张不支付费用登场的“苍沼切羽”",
        ),
    }
    bt10_098("BT10-098") {
        BOUNCE_LV6: PromptRef (
            "Choose 1 of your opponent's level 6 or higher Digimon to return to its owner's hand",
                "持ち主の手札に戻すLv.6以上の相手のデジモンを1体選ぶ",
                "選擇 1 隻對方Lv.6 以上的數碼寶貝放回其持有者手牌",
                "选择 1 只对方Lv.6或更高等级的数码宝贝放回到其持有者手牌",
        ),
        BOUNCE_ANY: PromptRef (
            "Choose 1 of your opponent's Digimon to return to its owner's hand",
                "持ち主の手札に戻す相手のデジモンを1体選ぶ",
                "選擇 1 隻對方的數碼寶貝放回其持有者手牌",
                "选择 1 只对方的数码宝贝放回到其持有者手牌",
        ),
    }
    bt10_099("BT10-099") {
        SEC_DOWN_PICK: PromptRef (
            "Choose your opponent's Digimon to give ＜Security Attack -1＞ until the end of your opponent's next turn",
                "次の相手のターン終了まで≪セキュリティアタック-1≫を与える相手のデジモンを選ぶ",
                "選擇要給予《安全區攻擊-1》（持續到下一個對方回合結束）的對方數碼寶貝",
                "选择要给予《安防攻击-1》（持续到下个对方的回合结束）的对方数码宝贝",
        ),
    }
    bt10_100("BT10-100") {
        PLAY_PULSEMON_GATE: PromptRef (
            "Play 1 [Pulsemon] from your hand without paying its play cost?",
                "手札から[パルスモン]1枚をコストを支払わずに登場させる？",
                "從我方手牌中，將1張「脈衝獸」不需耗費消耗值登場？",
                "从我方手牌中，不支付费用登场1张“脉冲兽”？",
        ),
        DELAY_GATE: PromptRef (
            "Trash [Impulse Memory Boost!] to gain 2 memory?",
                "「インパルス・メモリーブースト！！」を破棄して、メモリー+2する？",
                "廢除「衝動・記憶體提升！！」，記憶體+2？",
                "丢弃「脉冲·内存值推进！！」，内存值+2？",
        ),
    }
    bt10_101("BT10-101") {
        DP_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to give -12000 DP for the turn",
                "このターンDP-12000する相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝，使其這個回合 DP值-12000",
                "选择 1 只对方数码宝贝，使其本回合 DP-12000",
        ),
        SECURITY_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to place face down on top of their security stack",
                "相手のセキュリティの上に裏向きで置く相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝，背面朝上放置於對方安全區上面",
                "选择 1 只对方数码宝贝，正面朝下放置于对方安防区最上方",
        ),
    }
    bt10_102("BT10-102") {
        PIERCE_PICK: PromptRef (
            "Choose 1 of your Digimon to give ＜Piercing＞ for the turn",
                "このターン≪貫通≫を与える自分のデジモンを1体選ぶ",
                "選擇要給予《貫通》（持續這個回合）的我方 1 隻數碼寶貝",
                "选择要给予《贯通》（持续本回合）的我方 1 只数码宝贝",
        ),
        SUSPEND_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to suspend",
                "レストさせる相手のデジモンを1体選ぶ",
                "選擇要使其休息的 1 隻對方數碼寶貝",
                "选择要转换为休息状态的 1 只对方数码宝贝",
        ),
    }
    bt10_103("BT10-103") {
        SUSPEND_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to suspend",
                "レストさせる相手のデジモンを1体選ぶ",
                "選擇要使其休息的 1 隻對方數碼寶貝",
                "选择要转换为休息状态的 1 只对方数码宝贝",
        ),
        RETURN_PICK: PromptRef (
            "Choose 1 of your opponent's suspended Digimon to return to the bottom of its owner's deck",
                "持ち主のデッキの下に戻すレスト状態の相手のデジモンを1体選ぶ",
                "選擇 1 隻對方休息狀態的數碼寶貝放回其持有者卡組下面",
                "选择 1 只对方处于休息状态的数码宝贝放回到其持有者卡组最下方",
        ),
    }
    bt10_104("BT10-104") {
        PLAY_DK_PICK: PromptRef (
            "Choose the [DarkKnightmon] to play from your trash",
                "登場させるトラッシュの[ダークナイトモン]を選ぶ",
                "選擇要登場的廢卡區「黑暗騎士獸」",
                "选择要登场的废弃区“黑暗骑士兽”",
        ),
        XROS_GATE: PromptRef (
            "DigiXros it from your trash, placing cards from your trash as its DigiXros materials?",
                "トラッシュからカードをデジクロスの進化元として置いて、これをデジクロスで登場させる？",
                "從廢卡區放置卡片作為數碼合體進化元，以數碼合體登場此卡？",
                "从废弃区放置卡牌作为数码合体进化源，以数码合体登场此卡？",
        ),
    }
    bt10_105("BT10-105") {
        REVEALED_PLAY_PICK: PromptRef (
            "Play 1 revealed Digimon card with a play cost of 4 or less without paying its play cost?",
                "オープンした登場コスト4以下のデジモンカード1枚をコストを支払わずに登場させる？",
                "不需耗費消耗值登場翻開的 1 張登場消耗值4以下的數碼寶貝卡？",
                "不支付费用登场翻开的 1 张登场费用不高于4的数码宝贝卡牌？",
        ),
        GRANT_PICK: PromptRef (
            "Choose 1 of your Digimon to give ＜Blocker＞, ＜Reboot＞, and can't-be-deleted-by-opponent's-effects until the end of your opponent's next turn",
                "次の相手のターン終了まで≪ブロッカー≫と≪再起動≫を得て、相手の効果で消滅しなくなる自分のデジモンを1体選ぶ",
                "選擇 1 隻我方數碼寶貝，給予《格擋》《再起動》與不會被對方的效果消滅（持續到下一個對方回合結束）",
                "选择 1 只我方数码宝贝，给予《阻挡者》《重启》与不会被对方效果消灭（持续到下个对方的回合结束）",
        ),
    }
    bt10_106("BT10-106") {
        PLAY_JUSTIMON_GATE: PromptRef (
            "Play 1 Digimon card with [Justimon] in its name from your hand without paying its play cost?",
                "自分の手札から名称に「ジャスティモン」を含むデジモンカード1枚をコストを支払わずに登場させる？",
                "從我方手牌中，將1張名稱包含「裁決獸」的數碼寶貝卡不需耗費消耗值登場？",
                "从我方手牌中，不支付费用登场1张名称中包含“正义兽”的数码宝贝卡牌？",
        ),
        PLAY_JUSTIMON_PICK: PromptRef (
            "Choose 1 Digimon card with [Justimon] in its name in your hand to play",
                "登場させる、手札の名称に「ジャスティモン」を含むデジモンカードを1枚選ぶ",
                "選擇我方手牌中要登場的1張名稱包含「裁決獸」的數碼寶貝卡",
                "选择我方手牌中要登场的1张名称中包含“正义兽”的数码宝贝卡牌",
        ),
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with a play cost less than or equal to the played Digimon's play cost to delete",
                "消滅させる、登場させたデジモンの登場コスト以下の相手のデジモンを1体選ぶ",
                "選擇要消滅的對方1隻登場消耗值為所登場數碼寶貝的登場消耗值以下的數碼寶貝",
                "选择要消灭的对方1只登场费用不高于所登场数码宝贝的登场费用的数码宝贝",
        ),
    }
    bt10_107("BT10-107") {
        ADD_PROMPT: PromptRef (
            "Add 1 revealed card with [Bagra Army] in its traits to your hand",
                "オープンしたカードから特徴に[バグラ軍]を持つカードを1枚手札に加える",
                "從翻開的卡片中將 1 張擁有「巴古拉軍」特徵的卡片加入手牌",
                "从翻开的卡牌中将 1 张拥有“巴格拉军”特征的卡牌加入手牌",
        ),
        UNDER_PICK: PromptRef (
            "Choose a [Bagra Army] Digimon in your trash to place under one of your Tamers",
                "自分のテイマーの下に置く特徴に[バグラ軍]を持つトラッシュのデジモンを選ぶ",
                "選擇要置於我方馴獸師下面的廢卡區中擁有「巴古拉軍」特徵的數碼寶貝",
                "选择要置于我方驯兽师下方的废弃区中拥有“巴格拉军”特征的数码宝贝",
        ),
        TAMER_PICK: PromptRef (
            "Choose one of your Tamers to place the Digimon under",
                "デジモンを下に置く自分のテイマーを1体選ぶ",
                "選擇要將數碼寶貝置於其下的我方馴獸師",
                "选择要将数码宝贝置于其下的我方驯兽师",
        ),
    }
    bt10_108("BT10-108") {
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to delete (level 6 or lower, or 7 or lower if your trash has 10+)",
                "消滅させる相手のデジモンを1体選ぶ（Lv.6以下、自分のトラッシュ10枚以上ならLv.7以下）",
                "選擇要消滅的 1 隻對方數碼寶貝（Lv.6以下，我方廢卡區有10張卡片以上時為Lv.7以下）",
                "选择要消灭的 1 只对方数码宝贝（等级不高于Lv.6，我方的废弃区中有10张或更多卡牌时为等级不高于Lv.7）",
        ),
    }
    bt10_109("BT10-109") {
        DP_PICK: PromptRef (
            "Choose 1 of your Digimon to get +3000 DP until the end of your opponent's turn",
                "次の相手のターン終了までDPを+3000する自分のデジモンを1体選ぶ",
                "選擇我方1隻數碼寶貝，使其DP值+3000（在下一個對方回合結束前）",
                "选择我方1只数码宝贝，使其DP+3000（直到下个对方的回合结束为止）",
        ),
    }
    bt10_110("BT10-110") {
        UNSUSPEND_PICK: PromptRef (
            "Choose 1 of your Digimon to unsuspend",
                "アクティブにする自分のデジモンを1体選ぶ",
                "選擇要置為活動狀態的我方 1 隻數碼寶貝",
                "选择要转换为活跃状态的我方 1 只数码宝贝",
        ),
    }
    bt10_111("BT10-111") {
        RETURN_PICK: PromptRef (
            "Choose a card with a DigiXros requirement in your trash to return to your hand",
                "手札に戻すデジクロス条件を持つ自分のトラッシュのカードを選ぶ",
                "選擇要放回手牌的我方廢卡區中持有數碼合體條件的卡片",
                "选择要放回到手牌中的我方废弃区中拥有数码合体条件的卡牌",
        ),
        MAT_SAVE_GATE: PromptRef (
            "＜Material Save 1＞: this Digimon would be deleted — place the DigiXros requirement cards among its digivolution cards under 1 of your Tamers?",
                "≪マテリアルセーブ1≫：このデジモンが消滅するとき、このデジモンのデジクロス条件にある進化元のカードを自分のテイマー1体の下に置く？",
                "《儲存資料1》：此數碼寶貝將消滅時，要將在此數碼寶貝的數碼合體條件中的進化元卡放置在我方 1 隻馴獸師下面嗎？",
                "《素材保存-1》：当此数码宝贝将要被消灭时，要将此数码宝贝的数码合体条件中的进化源卡牌置于我方 1 张驯兽师的下方吗？",
        ),
        MATERIAL_SAVE_PROMPT: PromptRef (
            "＜Material Save 1＞: choose the DigiXros requirement cards among this Digimon's digivolution cards to place under 1 of your Tamers",
                "≪マテリアルセーブ1≫：自分のテイマー1体の下に置く、このデジモンのデジクロス条件にある進化元のカードを選ぶ",
                "《儲存資料1》：選擇此數碼寶貝數碼合體條件中的進化元卡，放置在我方 1 隻馴獸師下面",
                "《素材保存-1》：选择此数码宝贝数码合体条件中的进化源卡牌，置于我方 1 张驯兽师的下方",
        ),
    }
    bt10_112("BT10-112") {
        PLACE_PICK: PromptRef (
            "Choose 1 card with [Royal Knight] in its traits and a play cost of 13 or less from your hand or trash to place under this Digimon as its bottom digivolution card",
                "このデジモンの進化元の下に置く、自分の手札かトラッシュの特徴に「ロイヤルナイツ」を持つ登場コスト13以下のカードを1枚選ぶ",
                "從我方手牌或廢卡區中，選擇1張擁有「皇家騎士」特徵且登場消耗值13以下的卡片，放置在此數碼寶貝的進化元下面",
                "从我方手牌或废弃区中，选择1张拥有“皇家骑士”特征且登场费用不高于13的卡牌，置于此数码宝贝的进化源最下方",
        ),
    }
    bt11_007("BT11-007") {
        GROUP_RED_VACCINE_DIGIMON: HeadingRef (
            "red Digimon card with [Vaccine] in its traits",
                "特徴に「ワクチン種」を持つ赤のデジモンカード",
                "擁有「疫苗種」特徵的紅色數碼寶貝卡",
                "拥有“疫苗种”特征的红色数码宝贝卡牌",
        ),
        GROUP_RED_TAMER: HeadingRef (
            "red Tamer card",
                "赤のテイマーカード",
                "紅色馴獸師卡",
                "红色驯兽师卡牌",
        ),
        REVEAL_DIGIMON_PROMPT: PromptRef (
            "Add 1 revealed red Digimon card with [Vaccine] in its traits to your hand",
                "オープンしたカードから、特徴に「ワクチン種」を持つ赤のデジモンカードを1枚手札に加える",
                "從翻開的卡片中選擇 1 張擁有「疫苗種」特徵的紅色數碼寶貝卡加入手牌",
                "从翻开的卡牌中选择 1 张拥有“疫苗种”特征的红色数码宝贝卡牌加入手牌",
        ),
        REVEAL_TAMER_PROMPT: PromptRef (
            "Add 1 revealed red Tamer card to your hand",
                "オープンしたカードから、赤のテイマーカードを1枚手札に加える",
                "從翻開的卡片中選擇 1 張紅色馴獸師卡加入手牌",
                "从翻开的卡牌中选择 1 张红色驯兽师卡牌加入手牌",
        ),
    }
    bt11_009("BT11-009") {
        MAT_SAVE_GATE: PromptRef (
            "＜Material Save 1＞: this Digimon would be deleted — place the DigiXros requirement cards among its digivolution cards under 1 of your Tamers?",
                "≪マテリアルセーブ1≫：このデジモンが消滅するとき、このデジモンのデジクロス条件にある進化元のカードを自分のテイマー1体の下に置く？",
                "《儲存資料1》：此數碼寶貝將消滅時，要將在此數碼寶貝的數碼合體條件中的進化元卡放置在我方 1 隻馴獸師下面嗎？",
                "《素材保存1》：当此数码宝贝将要被消灭时，要将此数码宝贝的数码合体条件中的进化源卡牌置于我方 1 张驯兽师的下方吗？",
        ),
        MAT_SAVE_PROMPT: PromptRef (
            "＜Material Save 1＞: choose the DigiXros requirement cards among this Digimon's digivolution cards to place under 1 of your Tamers",
                "≪マテリアルセーブ1≫：自分のテイマー1体の下に置く、このデジモンのデジクロス条件にある進化元のカードを選ぶ",
                "《儲存資料1》：選擇此數碼寶貝數碼合體條件中的進化元卡，放置在我方 1 隻馴獸師下面",
                "《素材保存1》：选择此数码宝贝数码合体条件中的进化源卡牌，置于我方 1 张驯兽师的下方",
        ),
        DEBUFF_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to get -3000 DP for the turn",
                "ターン終了までDP-3000する相手のデジモンを1体選ぶ",
                "選擇1隻對方數碼寶貝，在這個回合，使其DP值-3000",
                "选择 1 只对方的数码宝贝，使其 DP -3000 直到回合结束",
        ),
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with 2000 DP or less to delete",
                "DP2000以下の相手のデジモンを1体選んで消滅させる",
                "選擇1隻DP值2000以下的對方數碼寶貝消滅",
                "选择1只DP不高于2000的对方数码宝贝消灭",
        ),
    }
    bt11_011("BT11-011") {
        PLAY_GATE: PromptRef (
            "Play 1 red Tamer card with a play cost of 4 or less from your hand without paying the cost?",
                "自分の手札から登場コスト4以下の赤のテイマーカードを1枚コストを支払わずに登場させる？",
                "從我方手牌中不需耗費消耗值登場 1 張登場消耗值 4 以下的紅色馴獸師卡？",
                "从我方的手牌中不支付费用登场 1 张登场费用不高于4的红色驯兽师卡牌？",
        ),
    }
    bt11_012("BT11-012") {
        GROUP_XROS_HEART_OR_BLUE_FLARE: HeadingRef (
            "cards with [Xros Heart] and/or [Blue Flare] in their traits",
                "特徴に「クロスハート」か「ブルーフレア」を持つカード",
                "擁有「Xros Heart」或「Blue Flare」特徵的卡片",
                "拥有“Xros Heart”或“蓝色闪耀”特征的卡牌",
        ),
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
        SELF_DELETE_GATE: PromptRef (
            "Delete this Digimon to gain 1 memory?",
                "このデジモンを消滅させてメモリー+1する？",
                "消滅此數碼寶貝以使記憶體 +1？",
                "消灭此数码宝贝以使内存值 +1？",
        ),
        REVEAL_PICK: PromptRef (
            "Add 2 revealed cards with [Xros Heart] and/or [Blue Flare] in their traits to your hand",
                "オープンしたカードから、特徴に「クロスハート」か「ブルーフレア」を持つカード2枚を手札に加える",
                "從翻開的卡片中將2張擁有「Xros Heart」或「Blue Flare」特徵的卡片加入手牌",
                "从翻开的卡牌中将2张拥有“Xros Heart”或“蓝色闪耀”特征的卡牌加入手牌",
        ),
    }
    bt11_013("BT11-013") {
        PLAY_GATE: PromptRef (
            "Play 1 red Tamer card with a play cost of 4 or less from your hand without paying the cost?",
                "手札から登場コスト4以下の赤のテイマーカードを1枚コストを支払わずに登場させる？",
                "從手牌不需耗費消耗值登場 1 張登場消耗值 4 以下的紅色馴獸師卡？",
                "从手牌不支付费用登场 1 张登场费用不高于 4的红色驯兽师卡牌？",
        ),
    }
    bt11_015("BT11-015") {
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with 4000 DP or less to delete",
                "DP4000以下の相手のデジモンを1体選んで消滅させる",
                "選擇1隻DP值4000以下的對方數碼寶貝消滅",
                "选择1只DP不高于4000的对方数码宝贝消灭",
        ),
        DELETE_PICK_TWO: PromptRef (
            "Choose 2 of your opponent's Digimon with 4000 DP or less to delete",
                "DP4000以下の相手のデジモンを2体選んで消滅させる",
                "選擇2隻DP值4000以下的對方數碼寶貝消滅",
                "选择2只DP不高于4000的对方数码宝贝消灭",
        ),
    }
    bt11_016("BT11-016") {
        ACTIVATE_GATE: PromptRef (
            "Activate this Digimon's [On Deletion] effect?",
                "このデジモンの【消滅時】効果を発揮する？",
                "發揮此數碼寶貝的【消滅時】效果？",
                "发动此数码宝贝的【消灭时】效果？",
        ),
        PLAY_GATE: PromptRef (
            "Play 1 red [Avian]/[Bird]/[Beast]/[Animal]/[Sovereign] (not [Sea Animal]) Digimon within the DP cap from your hand without paying the cost?",
                "手札から、特徴に「鳥」か「獣」を含むDP上限以下の赤のデジモンをコストを支払わず登場させる？",
                "從手牌不需耗費消耗值登場 1 隻含有「鳥」或「獸」特徵且 DP值上限以下的紅色數碼寶貝？",
                "从我方手牌不支付费用登场 1 只特征中包含“鸟”或“兽”且 DP 不高于上限的红色数码宝贝？",
        ),
        PLAY_PICK: PromptRef (
            "Choose the red Digimon to play from your hand without paying the cost",
                "コストを支払わず登場させる赤のデジモンを1枚選ぶ",
                "選擇要不需耗費消耗值登場的紅色數碼寶貝",
                "选择要不支付费用登场的红色数码宝贝",
        ),
    }
    bt11_018("BT11-018") {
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
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with 8000 DP or less to delete",
                "DP8000以下の相手のデジモンを1体選んで消滅させる",
                "選擇1隻DP值8000以下的對方數碼寶貝消滅",
                "选择1只DP不高于8000的对方数码宝贝消灭",
        ),
        CANT_ATTACK_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to prevent from attacking until the end of your opponent's next turn",
                "次の相手のターン終了まで、アタックできなくする相手のデジモンを1体選ぶ",
                "選擇1隻對方數碼寶貝，使其在下一個對方回合結束前無法攻擊",
                "选择1只对方数码宝贝，使其直到下个对方的回合结束为止无法进行攻击",
        ),
        EOA_GATE: PromptRef (
            "Delete this Digimon to gain 1 memory?",
                "このデジモンを消滅させてメモリー+1する？",
                "消滅此數碼寶貝以使記憶體 +1？",
                "消灭此数码宝贝以使内存值 +1？",
        ),
    }
    bt11_019("BT11-019") {
        MAT_SAVE_GATE: PromptRef (
            "＜Material Save 4＞: this Digimon would be deleted — place the DigiXros requirement cards among its digivolution cards under 1 of your Tamers?",
                "≪マテリアルセーブ4≫：このデジモンが消滅するとき、このデジモンのデジクロス条件にある進化元のカードを自分のテイマー1体の下に置く？",
                "《儲存資料4》：此數碼寶貝將消滅時，要將在此數碼寶貝的數碼合體條件中的進化元卡放置在我方 1 隻馴獸師下面嗎？",
                "《素材保存4》：当此数码宝贝将要被消灭时，要将此数码宝贝的数码合体条件中的进化源卡牌置于我方 1 张驯兽师的下方吗？",
        ),
        MAT_SAVE_PROMPT: PromptRef (
            "＜Material Save 4＞: choose the DigiXros requirement cards among this Digimon's digivolution cards to place under 1 of your Tamers",
                "≪マテリアルセーブ4≫：自分のテイマー1体の下に置く、このデジモンのデジクロス条件にある進化元のカードを選ぶ",
                "《儲存資料4》：選擇此數碼寶貝數碼合體條件中的進化元卡，放置在我方 1 隻馴獸師下面",
                "《素材保存4》：选择此数码宝贝数码合体条件中的进化源卡牌，置于我方 1 张驯兽师的下方",
        ),
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with DP less than or equal to this Digimon's DP to delete",
                "このデジモンのDP以下の相手のデジモンを1体選んで消滅させる",
                "選擇 1 隻 DP值在此數碼寶貝的DP值以下的對方數碼寶貝消滅",
                "选择 1 只 DP 不高于此数码宝贝的对方数码宝贝消灭",
        ),
    }
    bt11_020("BT11-020") {
        GROUP_GAOGAMON: HeadingRef (
            "Digimon card with [Gaogamon] in its name",
                "名称に「ガオガモン」を含むデジモンカード",
                "名稱包含「迦奧迦獸」的數碼寶貝卡",
                "名称中包含“加奥加兽”的数码宝贝卡牌",
        ),
        GROUP_BLUE_TAMER: HeadingRef (
            "blue Tamer card",
                "青のテイマーカード",
                "藍色馴獸師卡",
                "蓝色驯兽师卡牌",
        ),
        ADD_GAOGAMON_PROMPT: PromptRef (
            "Add 1 revealed Digimon card with [Gaogamon] in its name to your hand",
                "オープンしたカードから、名称に「ガオガモン」を含むデジモンカードを1枚手札に加える",
                "從翻開的卡片中將 1 張名稱包含「迦奧迦獸」的數碼寶貝卡加入手牌",
                "从翻开的卡牌中将 1 张名称中包含“加奥加兽”的数码宝贝卡牌加入手牌",
        ),
        ADD_TAMER_PROMPT: PromptRef (
            "Add 1 revealed blue Tamer card to your hand",
                "オープンしたカードから、青のテイマーカードを1枚手札に加える",
                "從翻開的卡片中將 1 張藍色馴獸師卡加入手牌",
                "从翻开的卡牌中将 1 张蓝色驯兽师卡牌加入手牌",
        ),
        RETURN_PICK: PromptRef (
            "Choose 1 of your opponent's level 3 Digimon to return to its owner's hand",
                "持ち主の手札に戻す、Lv.3の相手のデジモンを1体選ぶ",
                "選擇 1 隻Lv.3 的對方數碼寶貝放回其持有者手牌",
                "选择 1 只Lv.3 的对方数码宝贝放回其持有者手牌",
        ),
    }
    bt11_023("BT11-023") {
        GROUP_VEEDRAMON: HeadingRef (
            "Digimon card with [Veedramon] in its name",
                "名称に「ブイドラモン」を含むデジモンカード",
                "名稱包含「V龍獸」的數碼寶貝卡",
                "名称中包含“V龙兽”的数码宝贝卡牌",
        ),
        GROUP_BLUE_TAMER: HeadingRef (
            "blue Tamer card",
                "青のテイマーカード",
                "藍色馴獸師卡",
                "蓝色驯兽师卡牌",
        ),
        ADD_VEEDRAMON_PROMPT: PromptRef (
            "Add 1 revealed Digimon card with [Veedramon] in its name to your hand",
                "オープンしたカードから、名称に「ブイドラモン」を含むデジモンカードを1枚手札に加える",
                "從翻開的卡片中將 1 張名稱包含「V龍獸」的數碼寶貝卡加入手牌",
                "从翻开的卡牌中将 1 张名称中包含“V龙兽”的数码宝贝卡牌加入手牌",
        ),
        ADD_TAMER_PROMPT: PromptRef (
            "Add 1 revealed blue Tamer card to your hand",
                "オープンしたカードから、青のテイマーカードを1枚手札に加える",
                "從翻開的卡片中將 1 張藍色馴獸師卡加入手牌",
                "从翻开的卡牌中将 1 张蓝色驯兽师卡牌加入手牌",
        ),
    }
    bt11_024("BT11-024") {
        PLACE_GATE: PromptRef (
            "Place 1 blue level 3 Digimon card or 1 Digimon card with [Aqua] or [Sea Animal] in one of its traits from your hand under this Digimon as its bottom digivolution card to ＜Draw 1＞?",
                "自分の手札から青のLv.3のデジモンカードか特徴に「水棲」を含むデジモンカード1枚をこのデジモンの進化元の下に置いて、≪1ドロー≫する？",
                "從我方手牌中，將1張藍色Lv.3的數碼寶貝卡或含有「水棲」特徵的數碼寶貝卡放置在此數碼寶貝的進化元最下面，並《1抽》？",
                "从我方手牌中，将1张Lv.3的蓝色数码宝贝卡牌或特征中包含“水栖”的数码宝贝卡牌置于此数码宝贝的进化源最下方，并《抽1张卡》？",
        ),
        PLACE_PICK: PromptRef (
            "Choose the Digimon card from your hand to place under this Digimon as its bottom digivolution card",
                "このデジモンの進化元の下に置く手札のデジモンカードを1枚選ぶ",
                "選擇要放置在此數碼寶貝進化元最下面的我方手牌數碼寶貝卡",
                "选择要置于此数码宝贝进化源最下方的我方手牌数码宝贝卡牌",
        ),
    }
    bt11_025("BT11-025") {
        RETURN_PICK: PromptRef (
            "Choose 1 of your opponent's level 3 Digimon to return to its owner's hand",
                "持ち主の手札に戻す、Lv.3の相手のデジモンを1体選ぶ",
                "選擇 1 隻Lv.3 的對方數碼寶貝放回其持有者手牌",
                "选择 1 只Lv.3 的对方数码宝贝放回其持有者手牌",
        ),
    }
    bt11_029("BT11-029") {
        MAIN_GATE: PromptRef (
            "Suspend this Digimon to reveal the top 3 cards of your deck and add all blue Tamer cards among them to your hand?",
                "このデジモンをレストさせて、自分のデッキの上から3枚オープンし、その中の青のテイマーカードをすべて手札に加える？",
                "使此數碼寶貝休息，並從我方卡組最上面翻開 3 張卡片，將其中所有藍色的馴獸師卡加入手牌？",
                "将此数码宝贝转换为休息状态，并翻开我方卡组最上方的 3 张卡牌，将其中所有蓝色的驯兽师卡牌加入手牌？",
        ),
        RINA_PICK: PromptRef (
            "Choose 1 of your [Rina Shinomiya] to activate its [On Play] effect",
                "【登場時】効果を発揮する自分の「四ノ宮リナ」を1体選ぶ",
                "選擇要發揮【登場時】效果的 1 隻我方「四之宮莉娜」",
                "选择要发动【登场时】效果的 1 张我方“四之宫莉娜”",
        ),
    }
    bt11_030("BT11-030") {
        PLACE_GATE: PromptRef (
            "Place 1 Digimon card with [Blue Flare] in its traits from your hand or under your Tamers under this Digimon as its bottom digivolution card?",
                "自分の手札かテイマーの下から、特徴に「ブルーフレア」を持つデジモンカード1枚をこのデジモンの進化元の下に置く？",
                "從我方手牌或馴獸師下面，將1張擁有「Blue Flare」特徵的數碼寶貝卡放置在此數碼寶貝的進化元下面？",
                "从我方手牌或驯兽师下方，将1张拥有“蓝色闪耀”特征的数码宝贝卡牌置于此数码宝贝的进化源最下方？",
        ),
        PLACE_PICK: PromptRef (
            "Choose 1 Digimon card with [Blue Flare] in its traits to place under this Digimon as its bottom digivolution card",
                "このデジモンの進化元の下に置く、特徴に「ブルーフレア」を持つデジモンカードを1枚選ぶ",
                "選擇要放置在此數碼寶貝進化元下面的1張擁有「Blue Flare」特徵的數碼寶貝卡",
                "选择要置于此数码宝贝进化源最下方的1张拥有“蓝色闪耀”特征的数码宝贝卡牌",
        ),
        RETURN_LV3_PICK: PromptRef (
            "Choose 1 of your opponent's level 3 Digimon to return to the bottom of its owner's deck",
                "持ち主のデッキの下に戻す、Lv.3の相手のデジモンを1体選ぶ",
                "選擇1隻Lv.3的對方數碼寶貝放回其持有者卡組下面",
                "选择1只Lv.3的对方数码宝贝放回到其持有者卡组最下方",
        ),
        RETURN_LV4_PICK: PromptRef (
            "Choose 1 of your opponent's level 4 or lower Digimon to return to the bottom of its owner's deck",
                "持ち主のデッキの下に戻す、Lv.4以下の相手のデジモンを1体選ぶ",
                "選擇1隻Lv.4以下的對方數碼寶貝放回其持有者卡組下面",
                "选择1只等级不高于Lv.4的对方数码宝贝放回到其持有者卡组最下方",
        ),
    }
    bt11_031("BT11-031") {
        GREYMON_PICK: PromptRef (
            "Choose 1 blue [Greymon] in your trash to place under one of your Tamers with [General] in its traits",
                "特徴に[ジェネラル]を持つ自分のテイマーの下に置く、トラッシュの青の「グレイモン」を1枚選ぶ",
                "選擇要置於我方擁有「指揮官」特徵的馴獸師下面的廢卡區藍色「暴龍獸」",
                "选择要置于我方拥有“指挥官”特征的驯兽师下方的废弃区蓝色“暴龙兽”",
        ),
        MAILBIRD_PICK: PromptRef (
            "Choose 1 blue [MailBirdramon] in your trash to place under one of your Tamers with [General] in its traits",
                "特徴に[ジェネラル]を持つ自分のテイマーの下に置く、トラッシュの青の「メイルバードラモン」を1枚選ぶ",
                "選擇要置於我方擁有「指揮官」特徵的馴獸師下面的廢卡區藍色「鎧甲巴多拉獸」",
                "选择要置于我方拥有“指挥官”特征的驯兽师下方的废弃区蓝色“铠甲鸟龙兽”",
        ),
        GENERAL_TAMER_PICK: PromptRef (
            "Choose 1 of your Tamers with [General] in its traits to place the cards under",
                "カードを下に置く、特徴に[ジェネラル]を持つ自分のテイマーを1体選ぶ",
                "選擇要將卡片置於其下、擁有「指揮官」特徵的我方馴獸師",
                "选择要将卡牌置于其下、拥有“指挥官”特征的我方驯兽师",
        ),
    }
    bt11_032("BT11-032") {
        PLAY_TAMER_GATE: PromptRef (
            "Play 1 blue Tamer card from your hand without paying the cost?",
                "自分の手札から青のテイマーカードを1枚コストを支払わずに登場させる？",
                "不需耗費消耗值從我方手牌中登場 1 張藍色馴獸師卡？",
                "不支付费用从我方的手牌中登场 1 张蓝色驯兽师卡牌？",
        ),
        RETURN_PICK: PromptRef (
            "Choose 1 of your opponent's level 3 or lower Digimon to return to its owner's hand (add 1 to the maximum level for each blue Tamer you have in play)",
                "持ち主の手札に戻す相手のデジモンを1体選ぶ（Lv.3以下、青の自分のテイマー1体ごとに選べるLv.+1）",
                "選擇 1 隻對方數碼寶貝放回其持有者手牌（Lv.3以下，我方每有1隻藍色馴獸師，可選擇的Lv.+1）",
                "选择 1 只对方数码宝贝放回到其持有者手牌中（等级不高于Lv.3，我方场上每存在1张蓝色驯兽师，可以选择的Lv.+1）",
        ),
    }
    bt11_033("BT11-033") {
        RETURN_PICK: PromptRef (
            "Choose 1 of your opponent's level 5 or lower Digimon to return to its owner's hand",
                "持ち主の手札に戻す、Lv.5以下の相手のデジモンを1体選ぶ",
                "選擇1隻Lv.5以下的對方數碼寶貝放回其持有者手牌",
                "选择1只等级不高于Lv.5的对方数码宝贝放回到其持有者手牌中",
        ),
    }
    bt11_034("BT11-034") {
        UNDER_PICK_ONE: PromptRef (
            "Choose 1 [Xros Heart] Digimon in your trash to place under one of your Tamers",
                "自分のテイマーの下に置く特徴に[クロスハート]を持つトラッシュのデジモンを1枚選ぶ",
                "選擇要置於我方馴獸師下面的廢卡區中擁有「Xros Heart」特徵的數碼寶貝",
                "选择要置于我方驯兽师下方的废弃区中拥有“Xros Heart”特征的数码宝贝",
        ),
        UNDER_PICK_TWO: PromptRef (
            "Choose up to 2 [Xros Heart] Digimon in your trash to place under one of your Tamers",
                "自分のテイマーの下に置く特徴に[クロスハート]を持つトラッシュのデジモンを2枚まで選ぶ",
                "選擇至多 2 隻要置於我方馴獸師下面的廢卡區中擁有「Xros Heart」特徵的數碼寶貝",
                "选择最多 2 只要置于我方驯兽师下方的废弃区中拥有“Xros Heart”特征的数码宝贝",
        ),
        TAMER_PICK: PromptRef (
            "Choose one of your Tamers to place the Digimon under",
                "デジモンを下に置く自分のテイマーを1体選ぶ",
                "選擇要將數碼寶貝置於其下的我方馴獸師",
                "选择要将数码宝贝置于其下的我方驯兽师",
        ),
    }
    bt11_036("BT11-036") {
        PLAY_GATE: PromptRef (
            "Play 1 [Chuumon] from your trash suspended without paying the cost?",
                "自分のトラッシュから「チューモン」1枚をコストを支払わずにレスト状態で登場させる？",
                "從我方廢卡區中，將1張「老鼠獸」不需耗費消耗值以休息狀態登場？",
                "从我方废弃区中，不支付费用以休息状态登场1张“吱吱兽”？",
        ),
        PLAY_PICK: PromptRef (
            "Choose a [Chuumon] in your trash to play suspended",
                "レスト状態で登場させる自分のトラッシュの「チューモン」を1枚選ぶ",
                "選擇要以休息狀態登場的我方廢卡區中1張「老鼠獸」",
                "选择要以休息状态登场的我方废弃区中1张“吱吱兽”",
        ),
    }
    bt11_038("BT11-038") {
        PLAY_DEVIMON_GATE: PromptRef (
            "Play 1 [Devimon] from your trash without paying the cost?",
                "自分のトラッシュから「デビモン」1枚をコストを支払わずに登場させる？",
                "從我方廢卡區中不需耗費消耗值登場 1 張「惡魔獸」？",
                "从我方的废弃区中不支付费用登场 1 张“恶魔兽”？",
        ),
    }
    bt11_039("BT11-039") {
        PLACE_GATE: PromptRef (
            "Place 1 of your other yellow Digimon on top of your security stack face down?",
                "自分の他の黄色のデジモン1体を、セキュリティの一番上に裏向きで置く？",
                "將我方1隻其他黃色數碼寶貝背面朝上放置在我方安全區上面？",
                "将我方另1只黄色数码宝贝正面朝下置于我方安防区最上方？",
        ),
        PLACE_PICK: PromptRef (
            "Choose 1 of your other yellow Digimon to place face down on top of your security stack",
                "セキュリティの一番上に裏向きで置く自分の他の黄色のデジモンを1体選ぶ",
                "選擇要背面朝上放置在我方安全區上面的我方1隻其他黃色數碼寶貝",
                "选择要正面朝下置于我方安防区最上方的我方另1只黄色数码宝贝",
        ),
    }
    bt11_040("BT11-040") {
        DELETE_COST_PICK: PromptRef (
            "Delete 1 other Digimon with [Sukamon] in its name to prevent this deletion",
                "名称に[スカモン]を含む他のデジモン1体を消滅させて、この消滅を無効にする",
                "消滅另 1 隻名稱包含「大便獸」的數碼寶貝，以阻止此消滅",
                "消灭另 1 只名称中包含“大便兽”的数码宝贝，以阻止此消灭",
        ),
        PREVENT_GATE: PromptRef (
            "Delete 1 other Digimon with [Sukamon] in its name to prevent this Digimon from being deleted?",
                "名称に[スカモン]を含む他のデジモン1体を消滅させて、このデジモンの消滅を防ぐ？",
                "消滅另 1 隻名稱包含「大便獸」的數碼寶貝，以阻止此數碼寶貝被消滅？",
                "消灭另 1 只名称中包含“大便兽”的数码宝贝，以阻止此数码宝贝被消灭？",
        ),
    }
    bt11_041("BT11-041") {
        TRASH_GATE: PromptRef (
            "Trash 1 card with [Sukamon] in its name from your hand or this Digimon’s digivolution cards for the debuff?",
                "自分の手札かこのデジモンの進化元から、名称に「スカモン」を含むカードを1枚破棄して効果を発揮する？",
                "從我方手牌或此數碼寶貝的進化元中，廢除 1 張名稱包含「大便獸」的卡片以發揮效果？",
                "从我方的手牌或此数码宝贝的进化源中，丢弃 1 张名称中包含“大便兽”的卡牌以发动效果？",
        ),
        TRASH_PICK: PromptRef (
            "Trash 1 card with [Sukamon] in its name (from your hand or this Digimon's digivolution cards)",
                "自分の手札かこのデジモンの進化元から名称に「スカモン」を含むカードを1枚破棄する",
                "從我方手牌或此數碼寶貝的進化元廢除 1 張名稱包含「大便獸」的卡片",
                "从我方的手牌或此数码宝贝的进化源丢弃 1 张名称中包含“大便兽”的卡牌",
        ),
        DEBUFF_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to get -3000 DP and ＜Security Attack -1＞ until the end of your opponent's next turn",
                "次の相手のターン終了までDP-3000と≪セキュリティアタック-1≫を与える相手のデジモンを1体選ぶ",
                "選擇在下一個對方回合結束前DP值-3000並造成《安全區攻擊-1》的 1 隻對方數碼寶貝",
                "选择直到下个对方的回合结束为止DP-3000并给予《安防攻击-1》效果的 1 只对方数码宝贝",
        ),
        DELETE_COST_PICK: PromptRef (
            "Delete 1 other Digimon with [Sukamon] in its name to prevent this deletion",
                "名称に「スカモン」を含む他のデジモン1体を消滅させて、このデジモンが消滅しないようにする",
                "消滅另 1 隻名稱包含「大便獸」的數碼寶貝，以阻止此消滅",
                "消灭另 1 只名称中包含“大便兽”的数码宝贝，以阻止此消灭",
        ),
        PREVENT_GATE: PromptRef (
            "Delete 1 other Digimon with [Sukamon] in its name to prevent this Digimon from being deleted?",
                "名称に「スカモン」を含む他のデジモン1体を消滅させて、このデジモンの消滅を防ぐ？",
                "消滅另 1 隻名稱包含「大便獸」的數碼寶貝，以阻止此數碼寶貝被消滅？",
                "消灭另 1 只名称中包含“大便兽”的数码宝贝，以阻止此数码宝贝被消灭？",
        ),
    }
    bt11_042("BT11-042") {
        SEARCH_PROMPT: PromptRef (
            "Search your security for 1 card with [Angel], [Archangel], or [Fallen Angel] in its traits to add to your hand",
                "自分のセキュリティから、特徴に「天使型」か「大天使型」か「堕天使型」を持つカードを1枚手札に加える",
                "從我方安全區搜尋1張擁有「天使型」或「大天使型」或「墮天使型」特徵的卡片加入手牌",
                "从我方安防区搜寻1张拥有“天使型”或“大天使型”或“堕天使型”特征的卡牌加入手牌",
        ),
        SEARCH_GATE: PromptRef (
            "Look at all cards in your security stack? After looking, you may reveal 1 card with [Angel], [Archangel], or [Fallen Angel] in its traits and add it to your hand. Even if you decline to look, shuffle your security stack at the end.",
                "自分のセキュリティを全て確認しますか？確認後、特徴に「天使型」か「大天使型」か「堕天使型」を持つカード1枚をオープンして手札に加えるか選べます。確認しない場合も、最後にセキュリティをシャッフルします。",
                "要查看我方安全區的所有卡片嗎？查看後，可另行決定是否翻開 1張擁有「天使型」或「大天使型」或「墮天使型」特徵的卡片並加入手牌。即使不查看，最後仍會將安全區洗牌。",
                "要查看我方安防区的所有卡牌吗？查看后，可另行决定是否翻开 1张拥有“天使型”或“大天使型”或“堕天使型”特征的卡牌并加入手牌。即使不查看，最后仍会将安防区洗牌。",
        ),
    }
    bt11_043("BT11-043") {
        OVERRIDE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to change its original name to [Sukamon], color to white, and DP to 3000 until the end of your opponent's next turn",
                "次の相手のターン終了まで元々の名称[スカモン]・白・DP3000に変更する相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝，在下一個對方回合結束前，將其原始名稱變更為「大便獸」、顏色變更為白色、DP值變更為3000",
                "选择 1 只对方数码宝贝，直到下个对方的回合结束为止，将其原本的名称变更为“大便兽”、颜色变更为白色、DP变更为3000",
        ),
        PREVENT_GATE: PromptRef (
            "Delete 1 other Digimon with [Sukamon] in its name to prevent this Digimon from being deleted?",
                "名称に[スカモン]を含む他のデジモン1体を消滅させて、このデジモンの消滅を防ぐ？",
                "消滅另 1 隻名稱包含「大便獸」的數碼寶貝，以阻止此數碼寶貝被消滅？",
                "消灭另 1 只名称中包含“大便兽”的数码宝贝，以阻止此数码宝贝被消灭？",
        ),
        DELETE_COST_PICK: PromptRef (
            "Delete 1 other Digimon with [Sukamon] in its name to prevent this deletion",
                "名称に[スカモン]を含む他のデジモン1体を消滅させて、この消滅を無効にする",
                "消滅另 1 隻名稱包含「大便獸」的數碼寶貝，以阻止此消滅",
                "消灭另 1 只名称中包含“大便兽”的数码宝贝，以阻止此消灭",
        ),
    }
    bt11_044("BT11-044") {
        PLAY_PICK: PromptRef (
            "Choose any number of revealed Digimon cards with [Chuumon], [Sukamon], or [Etemon] in their names (total play cost ≤ 7) to play without paying their costs",
                "オープンした、名称に「チューモン」か「スカモン」か「エテモン」を含むデジモンカード（登場コスト合計7まで）を好きな数、コストを支払わず登場させる",
                "選擇任意數量翻開的名稱包含「老鼠獸」或「大便獸」或「悟空獸」的數碼寶貝卡（登場消耗值合計7以內）不需耗費消耗值登場",
                "选择任意数量翻开的名称中包含“吱吱兽(啾啾兽)”或“大便兽”或“猿猴兽”的数码宝贝卡牌（登场费用合计不高于7）不支付费用登场",
        ),
    }
    bt11_045("BT11-045") {
        DEBUFF_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to get -4000 DP for the turn",
                "DP-4000を与える相手のデジモンを1体選ぶ",
                "選擇1隻對方數碼寶貝，使其DP值-4000（持續這個回合）",
                "选择要获得 -4000 DP（持续本回合）的 1 只对方数码宝贝",
        ),
    }
    bt11_046("BT11-046") {
        ADD_TAMER_PROMPT: PromptRef (
            "Add 1 revealed Tamer card to your hand",
                "オープンしたカードからテイマーカードを1枚手札に加える",
                "從翻開的卡片中將 1 張馴獸師卡加入手牌",
                "从翻开的卡牌中将 1 张驯兽师卡牌加入手牌",
        ),
    }
    bt11_050("BT11-050") {
        SUSPEND_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to suspend",
                "レストさせる相手のデジモンを1体選ぶ",
                "選擇 1 隻要使其休息的對方數碼寶貝",
                "选择 1 只要转换为休息状态的对方数码宝贝",
        ),
    }
    bt11_052("BT11-052") {
        PLAY_TAMER_GATE: PromptRef (
            "Play 1 Tamer (play cost 3 or less) from your hand without paying the cost?",
                "手札から登場コスト3以下のテイマーをコストを支払わず登場させる？",
                "從手牌不需耗費消耗值登場 1 張登場消耗值 3 以下的馴獸師？",
                "从手牌不支付费用登场 1 张登场费用不高于 3的驯兽师？",
        ),
    }
    bt11_054("BT11-054") {
        PLAY_TAMER_GATE: PromptRef (
            "Play 1 green or blue Tamer card (play cost 4 or less) from your hand without paying the cost?",
                "自分の手札から登場コスト4以下の緑か青のテイマーカード1枚をコストを支払わず登場させる？",
                "從我方手牌中，將1張登場消耗值4以下的綠色或藍色馴獸師卡不需耗費消耗值登場？",
                "从我方手牌中，不支付费用登场1张登场费用不高于4的绿色或蓝色驯兽师卡牌？",
        ),
        RUSH_PICK: PromptRef (
            "Choose 1 of your Digimon to gain ＜Rush＞ for the turn",
                "このターン中≪速攻≫を得る自分のデジモンを1体選ぶ",
                "選擇我方1隻數碼寶貝，這個回合獲得《速攻》",
                "选择我方1只数码宝贝，本回合获得《速攻》",
        ),
    }
    bt11_055("BT11-055") {
        SUSPEND_PICK: PromptRef (
            "Choose your opponent's Digimon to suspend (1 per green or black Tamer you have in play)",
                "レストさせる相手のデジモンを選ぶ（緑か黒の自分のテイマー1体ごとに1体）",
                "選擇要使其休息的對方數碼寶貝（我方每有 1 隻綠色或黑色馴獸師選 1 隻）",
                "选择要转换为休息状态的对方数码宝贝（我方的场上每存在 1 张绿色或黑色驯兽师选 1 只）",
        ),
        LOCK_PICK: PromptRef (
            "Choose 1 of your opponent's suspended Digimon: it can't unsuspend during their next unsuspend phase",
                "相手のレスト状態のデジモンを1体選ぶ：次の相手のアクティブフェイズにアクティブにならない",
                "選擇 1 隻對方休息狀態的數碼寶貝：其在對方下一個活動階段無法為活動狀態",
                "选择 1 只对方休息状态的数码宝贝：其在下个对方的激活阶段无法转换为活跃状态",
        ),
    }
    bt11_056("BT11-056") {
        PLAY_TAMER_GATE: PromptRef (
            "Play 1 revealed Tamer card without paying the cost?",
                "オープンしたテイマーカードをコストを支払わず登場させる？",
                "不需耗費消耗值登場 1 張翻開的馴獸師卡？",
                "不支付费用登场 1 张翻开的驯兽师卡牌？",
        ),
        PLAY_DIGIMON_PICK: PromptRef (
            "Choose any number of revealed green or black Digimon cards (total play cost ≤ 10) to play without paying their costs",
                "オープンした緑か黒のデジモンカード（登場コスト合計10まで）を好きな数、コストを支払わず登場させる",
                "選擇任意數量翻開的綠色或黑色數碼寶貝卡（登場消耗值合計10以內）不需耗費消耗值登場",
                "选择任意数量翻开的绿色或黑色数码宝贝卡牌（登场费用合计最多为10）不支付费用登场",
        ),
    }
    bt11_057("BT11-057") {
        TRASH_PICK: PromptRef (
            "Choose up to 3 cards in your hand to trash (suspends 1 opponent Digimon per card trashed)",
                "破棄する手札を3枚まで選ぶ（破棄したカード1枚につき相手のデジモン1体をレストさせる）",
                "選擇我方至多3張手牌廢除（每廢除1張使1隻對方數碼寶貝休息）",
                "选择我方最多3张手牌丢弃（每丢弃1张将1只对方数码宝贝转换为休息状态）",
        ),
        SUSPEND_PICK: PromptRef (
            "Choose your opponent's Digimon to suspend (1 per card you trashed)",
                "レストさせる相手のデジモンを選ぶ（破棄した手札1枚につき1体）",
                "選擇要使其休息的對方數碼寶貝（每張廢除手牌 1 隻）",
                "选择要转换为休息状态的对方数码宝贝（每张丢弃手牌 1 只）",
        ),
    }
    bt11_058("BT11-058") {
        RETURN_PICK: PromptRef (
            "Choose 1 of your opponent's suspended Digimon to return to the bottom of its owner's deck",
                "持ち主のデッキの下に戻す、相手のレスト状態のデジモンを1体選ぶ",
                "選擇 1 隻對方休息狀態的數碼寶貝，放回其持有者的卡組下面",
                "选择 1 只对方休息状态的数码宝贝，放回其持有者的卡组最下方",
        ),
    }
