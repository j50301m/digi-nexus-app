    bt19_101("BT19-101") {
        RETURN_GATE: PromptRef (
            "Return 1 Digimon card in your opponent's trash to the top of their deck to return 1 of their Digimon to the bottom?",
                "相手のトラッシュのデジモンカード1枚をデッキの上に戻して、相手のデジモン1体をデッキの下に戻す？",
                "將對方廢卡區的 1 張數碼寶貝卡放回其卡組上面，並將對方 1 隻數碼寶貝放回其卡組下面？",
                "将对方废弃区的 1 张数码宝贝卡牌放回其卡组最上方，并将对方 1 只数码宝贝放回其卡组最下方？",
        ),
        RETURN_TRASH_PICK: PromptRef (
            "Choose 1 Digimon card in your opponent's trash to return to the top of their deck",
                "デッキの上に戻す相手のトラッシュのデジモンカードを1枚選ぶ",
                "選擇 1 張對方廢卡區的數碼寶貝卡放回其卡組上面",
                "选择 1 张对方废弃区的数码宝贝卡牌放回其卡组最上方",
        ),
        BOUNCE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to return to the bottom of their deck",
                "デッキの下に戻す相手のデジモンを1体選ぶ",
                "選擇 1 隻要放回卡組下面的對方數碼寶貝",
                "选择 1 只要放回卡组最下方的对方数码宝贝",
        ),
    }
    bt19_102("BT19-102") {
        PLAY_COST_GATE: PromptRef (
            "Play 1 level 4 or lower Digimon card from another Digimon's digivolution cards without paying the cost to delete that Digimon?",
                "他のデジモンの進化元からLv.4以下のデジモンカード1枚をコストを支払わずに登場させることで、そのデジモンを消滅させる？",
                "從其他數碼寶貝的進化元中，1 張Lv.4以下的數碼寶貝卡不需耗費消耗值即可登場，以消滅該數碼寶貝？",
                "从另1只数码宝贝的进化源中，不支付费用登场 1 张等级不高于Lv.4的数码宝贝卡牌，并消灭该数码宝贝？",
        ),
        CHOOSE_UNDER: PromptRef (
            "Choose 1 level 4 or lower Digimon card from another Digimon's digivolution cards to play without paying the cost and delete that Digimon",
                "他のデジモンの進化元から、コストを支払わずに登場させるLv.4以下のデジモンカード1枚を選ぶ（そのデジモンを消滅させる）",
                "從其他數碼寶貝的進化元中，選擇要不需耗費消耗值登場的 1 張Lv.4以下的數碼寶貝卡，並消滅該數碼寶貝",
                "从另1只数码宝贝的进化源中，选择要不支付费用登场的 1 张等级不高于Lv.4的数码宝贝卡牌，并消灭该数码宝贝",
        ),
        PLAY_UNDER_TAMER_GATE: PromptRef (
            "Play 1 play-cost 5 or lower card from under your Tamers without paying the cost?",
                "自分のテイマーの下から登場コスト5以下のカードを1枚、コストを支払わず登場させる？",
                "從我方馴獸師下面，1 張登場消耗值5以下的卡片不需耗費消耗值即可登場？",
                "从我方驯兽师下方，不支付费用登场 1 张登场费用不高于5的卡牌？",
        ),
        PLAY_UNDER_TAMER_PICK: PromptRef (
            "Choose 1 card with a play cost of 5 or less from under your Tamers to play without paying the cost",
                "自分のテイマーの下から、コストを支払わず登場させる登場コスト5以下のカードを1枚選ぶ",
                "從我方馴獸師下面，選擇要不需耗費消耗值登場的 1 張登場消耗值5以下的卡片",
                "从我方驯兽师下方，选择要不支付费用登场的 1 张登场费用不高于5的卡牌",
        ),
    }
    bt2_013("BT2-013") {
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with 2000 DP or less to delete",
                "消滅させるDP2000以下の相手のデジモンを1体選ぶ",
                "選擇要消滅的 1 隻 DP 值 2000 以下的對方數碼寶貝",
                "选择要消灭的 1 只 DP 不高于 2000 的对方数码宝贝",
        ),
    }
    bt2_017("BT2-017") {
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with 3000 DP or less to delete",
                "消滅させるDP3000以下の相手のデジモンを1体選ぶ",
                "選擇要消滅的 1 隻DP值3000以下的對方數碼寶貝",
                "选择要消灭的 1 只DP不高于3000的对方数码宝贝",
        ),
    }
    bt2_020("BT2-020") {
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with 6000 DP or less to delete",
                "消滅させるDP6000以下の相手のデジモンを1体選ぶ",
                "選擇要消滅的 1 隻DP值6000以下的對方數碼寶貝",
                "选择要消灭的 1 只DP不高于6000的对方数码宝贝",
        ),
    }
    bt2_025("BT2-025") {
        TRASH_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to trash its top digivolution card",
                "進化元の1番上のカードを破棄する相手のデジモンを1体選ぶ",
                "選擇 1 隻對方的數碼寶貝，將其最上面的進化元卡廢除",
                "选择 1 只对方的数码宝贝，将其最上方的进化源卡丢弃",
        ),
    }
    bt2_028("BT2-028") {
        UNSUSPEND_PICK: PromptRef (
            "Choose 1 of your blue Digimon to unsuspend",
                "アクティブにする青の自分のデジモンを1体選ぶ",
                "選擇 1 隻我方藍色數碼寶貝置為活動狀態",
                "选择 1 只我方蓝色数码宝贝转换为活跃状态",
        ),
    }
    bt2_030("BT2-030") {
        BOUNCE_PICK: PromptRef (
            "Choose up to 2 of your opponent's level 4 or lower Digimon to return to their hand",
                "手札に戻す相手のLv.4以下のデジモンを2体まで選ぶ",
                "選擇至多 2 隻對方Lv.4 以下的數碼寶貝使其回到手牌",
                "选择最多 2 只对方等级不高于Lv.4的数码宝贝使其回到手牌",
        ),
    }
    bt2_035("BT2-035") {
        DEBUFF_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to get -2000 DP for the turn",
                "ターン終了までDPが-2000される相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝，這個回合DP值-2000",
                "选择 1 只对方数码宝贝，本回合DP-2000",
        ),
    }
    bt2_036("BT2-036") {
        DEBUFF_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to get -4000 DP for the turn",
                "ターン終了までDPが-4000される相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝，這個回合 DP值-4000",
                "选择 1 只对方数码宝贝，本回合 DP-4000",
        ),
    }
    bt2_038("BT2-038") {
        PLAY_GATE: PromptRef (
            "Play 1 yellow Tamer card from your hand without paying the cost (its [On Play] won't activate)?",
                "黄のテイマーカード1枚を手札からコストを支払わずに登場させる？（その【登場時】は発揮しない）",
                "不需耗費消耗值從手牌登場 1 張黃色馴獸師卡？（其【登場時】不發揮）",
                "不支付费用从手牌登场 1 张黄色驯兽师卡牌？（其【登场时】不发动）",
        ),
        PLAY_PICK: PromptRef (
            "Choose a yellow Tamer card to play without paying the cost",
                "コストを支払わずに登場させる黄のテイマーカードを1枚選ぶ",
                "選擇要不需耗費消耗值登場的黃色馴獸師卡",
                "选择要不支付费用登场的黄色驯兽师卡牌",
        ),
    }
    bt2_039("BT2-039") {
        PLAY_GATE: PromptRef (
            "Play 1 yellow level 3 Digimon from your hand for free?",
                "黄色のLv.3デジモン1枚を手札からコストを支払わずに登場させる？",
                "不需耗費消耗值從手牌登場 1 張黃色 Lv.3 數碼寶貝卡？",
                "不支付费用从手牌登场 1 张黄色 Lv.3 数码宝贝卡牌？",
        ),
        PLAY_PICK: PromptRef (
            "Choose a yellow level 3 Digimon to play for free",
                "コストを支払わずに登場させる黄色のLv.3デジモンを1枚選ぶ",
                "選擇要不需耗費消耗值登場的黃色 Lv.3 數碼寶貝卡",
                "选择要不支付费用登场的黄色 Lv.3 数码宝贝卡牌",
        ),
    }
    bt2_041("BT2-041") {
        DEBUFF_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to get -4000 DP for the turn",
                "ターン終了までDPが-4000される相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝，這個回合DP值-4000",
                "选择 1 只对方数码宝贝，本回合DP-4000",
        ),
    }
    bt2_044("BT2-044") {
        GROUP_LEVEL5_DIGIMON: HeadingRef (
            "level 5 Digimon card",
                "Lv.5のデジモンカード",
                "Lv.5的數碼寶貝卡",
                "Lv.5的数码宝贝卡牌",
        ),
        GROUP_GREEN_TAMER: HeadingRef (
            "green Tamer card",
                "緑のテイマーカード",
                "綠色馴獸師卡",
                "绿色驯兽师卡牌",
        ),
        REVEAL_PROMPT: PromptRef (
            "Choose 1 level 5 Digimon and 1 green Tamer among the revealed cards to add to your hand",
                "オープンしたカードからLv.5のデジモン1枚と緑のテイマー1枚を手札に加えるカードを選ぶ",
                "從翻開的卡片中選擇 1 張 Lv.5 數碼寶貝和 1 張綠色馴獸師加入手牌",
                "从翻开的卡牌中选择 1 张 Lv.5 数码宝贝和 1 张绿色驯兽师加入手牌",
        ),
    }
    bt2_045("BT2-045") {
        SUSPEND_GATE: PromptRef (
            "Suspend 1 of your Digimon to reduce this digivolution's cost by 2? (＜Digisorption -2＞)",
                "自分のデジモンを1体レストさせて、この進化の支払うコスト-2にする？（≪吸収進化-2≫）",
                "讓我方 1 隻數碼寶貝休息，使此進化耗費的消耗值 -2？（《吸收進化-2》）",
                "将我方的 1 只数码宝贝转换为休息状态，使此进化需支付的费用 -2？（《吸收进化-2》）",
        ),
        SUSPEND_PICK: PromptRef (
            "Choose 1 of your Digimon to suspend",
                "レストさせる自分のデジモンを1体選ぶ",
                "選擇要休息的 1 隻我方數碼寶貝",
                "选择要转换为休息状态的 1 只我方数码宝贝",
        ),
    }
    bt2_047("BT2-047") {
        SUSPEND_GATE: PromptRef (
            "Suspend 1 of your Digimon to reduce this digivolution's cost by 3? (＜Digisorption -3＞)",
                "自分のデジモンを1体レストさせて、この進化の支払うコスト-3にする？（≪吸収進化-3≫）",
                "讓我方 1 隻數碼寶貝休息，使此進化耗費的消耗值 -3？（《吸收進化-3》）",
                "将我方 1 只数码宝贝转换为休息状态，使此进化需支付的费用 -3？（《吸收进化-3》）",
        ),
        SUSPEND_PICK: PromptRef (
            "Choose 1 of your Digimon to suspend",
                "レストさせる自分のデジモンを1体選ぶ",
                "選擇要休息的 1 隻我方數碼寶貝",
                "选择要转换为休息状态的 1 只我方数码宝贝",
        ),
        PLAY_GATE: PromptRef (
            "Play 1 level 3 green Digimon card from your hand suspended without paying the cost?",
                "緑のLv.3のデジモンカード1枚を手札からレスト状態でコストを支払わずに登場させる？",
                "不需耗費消耗值以休息狀態從手牌登場 1 張綠色Lv.3數碼寶貝卡？",
                "不支付费用以休息状态从手牌登场 1 张绿色Lv.3数码宝贝卡牌？",
        ),
        PLAY_PICK: PromptRef (
            "Choose a level 3 green Digimon to play suspended",
                "レスト状態で登場させる緑のLv.3のデジモンカードを1枚選ぶ",
                "選擇要以休息狀態登場的綠色Lv.3數碼寶貝卡",
                "选择要以休息状态登场的绿色Lv.3数码宝贝卡牌",
        ),
    }
    bt2_049("BT2-049") {
        SUSPEND_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to suspend",
                "レストさせる相手のデジモンを1体選ぶ",
                "選擇 1 隻要使其休息的對方數碼寶貝",
                "选择 1 只要转换为休息状态的对方数码宝贝",
        ),
    }
    bt2_050("BT2-050") {
        SUSPEND_GATE: PromptRef (
            "Suspend 1 of your Digimon to reduce this digivolution's cost by 3? (＜Digisorption -3＞)",
                "自分のデジモンを1体レストさせて、この進化の支払うコスト-3にする？（≪吸収進化-3≫）",
                "讓我方 1 隻數碼寶貝休息，使此進化耗費的消耗值 -3？（《吸收進化-3》）",
                "将我方 1 只数码宝贝转换为休息状态，使此进化需支付的费用 -3？（《吸收进化-3》）",
        ),
        SUSPEND_PICK: PromptRef (
            "Choose 1 of your Digimon to suspend",
                "レストさせる自分のデジモンを1体選ぶ",
                "選擇要休息的 1 隻我方數碼寶貝",
                "选择要转换为休息状态的 1 只我方数码宝贝",
        ),
    }
    bt2_051("BT2-051") {
        SUSPEND_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to suspend",
                "レストさせる相手のデジモンを1体選ぶ",
                "選擇要休息的 1 隻對方數碼寶貝",
                "选择要转换为休息状态的 1 只对方数码宝贝",
        ),
    }
    bt2_066("BT2-066") {
        FIRST_PICK: PromptRef (
            "Choose the 1st of your opponent's Digimon to ＜De-Digivolve 2＞",
                "≪退化2≫させる相手のデジモンを1体目選ぶ",
                "選擇第 1 隻對方數碼寶貝進行《退化2》",
                "选择第 1 只对方数码宝贝进行《退化2》",
        ),
        SECOND_PICK: PromptRef (
            "Choose the 2nd of your opponent's Digimon to ＜De-Digivolve 2＞",
                "≪退化2≫させる相手のデジモンを2体目選ぶ",
                "選擇第 2 隻對方數碼寶貝進行《退化2》",
                "选择第 2 只对方数码宝贝进行《退化2》",
        ),
    }
    bt2_077("BT2-077") {
        SACRIFICE_GATE: PromptRef (
            "Delete one of your other Digimon to delete 1 of your opponent's level 5 or lower Digimon?",
                "他の自分のデジモン1体を消滅させて、相手のLv.5以下のデジモン1体を消滅させる？",
                "消滅我方另 1 隻數碼寶貝以消滅 1 隻對方Lv.5以下的數碼寶貝？",
                "消灭我方的另 1 只数码宝贝以消灭 1 只对方等级不高于Lv.5的数码宝贝？",
        ),
        SACRIFICE_PICK: PromptRef (
            "Choose one of your other Digimon to delete as the cost",
                "コストとして消滅させる他の自分のデジモンを1体選ぶ",
                "選擇我方另 1 隻數碼寶貝作為代價消滅",
                "选择我方的另 1 只数码宝贝作为代价消灭",
        ),
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's level 5 or lower Digimon to delete",
                "消滅させる相手のLv.5以下のデジモンを1体選ぶ",
                "選擇 1 隻對方Lv.5以下的數碼寶貝消滅",
                "选择 1 只对方等级不高于Lv.5的数码宝贝消灭",
        ),
    }
    bt2_078("BT2-078") {
        UNSUSPEND_GATE: PromptRef (
            "Delete 1 of your other Digimon to unsuspend this Digimon?",
                "自分の他のデジモンを1体消滅させて、このデジモンをアクティブにする？",
                "消滅我方 1 隻其他數碼寶貝，將此數碼寶貝置為活動狀態？",
                "消灭我方 1 只其他数码宝贝，将此数码宝贝转换为活跃状态？",
        ),
        SACRIFICE_PICK: PromptRef (
            "Choose 1 of your other Digimon to delete as the cost",
                "コストとして消滅させる自分の他のデジモンを1体選ぶ",
                "選擇 1 隻要作為費用消滅的我方其他數碼寶貝",
                "选择 1 只要作为费用消灭的我方其他数码宝贝",
        ),
    }
    bt2_080("BT2-080") {
        PLAY_PICK: PromptRef (
            "Choose up to 2 level 4 or lower purple Digimon cards in your trash to play without paying their costs (their [On Play] don't activate)",
                "コストを支払わずに登場させるLv.4以下の紫のデジモンカードを2枚までトラッシュから選ぶ（【登場時】は発揮しない）",
                "從廢卡區選至多 2 張Lv.4以下的紫色數碼寶貝卡不需耗費消耗值登場（其【登場時】效果不發揮）",
                "从废弃区选最多 2 张等级不高于Lv.4的紫色数码宝贝卡牌不支付费用登场（其【登场时】效果不发动）",
        ),
    }
    bt2_081("BT2-081") {
        PLAY_GATE: PromptRef (
            "Play 1 purple level 3 Digimon card from your trash for free (its [On Play] doesn't activate)?",
                "紫のLv.3デジモンカードを1枚トラッシュからコストを支払わずに登場させる（【登場時】効果は発揮しない）？",
                "不需耗費消耗值登場廢卡區中的紫色 Lv.3 數碼寶貝卡 1 張（其【登場時】效果不發揮）？",
                "不支付费用登场废弃区中的紫色 Lv.3 数码宝贝卡牌 1 张（其【登场时】效果不发动）？",
        ),
        LV3_PICK: PromptRef (
            "Choose 1 purple level 3 Digimon card in your trash to play without paying its cost",
                "コストを支払わずに登場させる紫のLv.3デジモンカードを1枚選ぶ",
                "選擇要不需耗費消耗值登場的 1 張紫色 Lv.3 數碼寶貝卡",
                "选择要不支付费用登场的 1 张紫色 Lv.3 数码宝贝卡牌",
        ),
    }
    bt2_082("BT2-082") {
        TOKEN_GATE: PromptRef (
            "Play 1 [Diaboromon] Token for free?",
                "[ディアボロモン]トークンを1体コストを支払わずに登場させる？",
                "不需耗費消耗值登場 1 隻「超惡魔獸」指示物？",
                "不支付费用登场 1 张“超恶魔兽”替代卡？",
        ),
        PREVENT_GATE: PromptRef (
            "Delete one of your other [Diaboromon] so this Digimon isn't deleted?",
                "他の自分の[ディアボロモン]を1体消滅させ、このデジモンを消滅させない？",
                "消滅 1 隻我方其他「超惡魔獸」，讓此數碼寶貝不被消滅？",
                "消灭 1 只我方其他“超恶魔兽”，让此数码宝贝不被消灭？",
        ),
        PREVENT_PICK: PromptRef (
            "Choose another [Diaboromon] to delete",
                "消滅する他の自分の[ディアボロモン]を1体選ぶ",
                "選擇要消滅的我方其他「超惡魔獸」",
                "选择要消灭的我方其他“超恶魔兽”",
        ),
    }
    bt2_083("BT2-083") {
        BOUNCE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to return to the bottom of their deck",
                "デッキの下に戻す相手のデジモンを1体選ぶ",
                "選擇要置於卡組下面的 1 隻對方數碼寶貝",
                "选择要置于卡组最下方的 1 只对方数码宝贝",
        ),
        REPLAY_GATE: PromptRef (
            "Play this Millenniummon from your trash without paying the cost?",
                "このミレニアモンをトラッシュからコストを支払わずに登場させる？",
                "不需耗費消耗值從廢卡區登場此千年獸？",
                "不支付费用从废弃区登场此千年兽？",
        ),
    }
    bt2_084("BT2-084") {
        SUSPEND_GATE: PromptRef (
            "Suspend Sora Takenouchi to give that Digimon +2000 DP for the turn?",
                "武之内空をレストさせることで、そのデジモンにターン終了までDP+2000する？",
                "使武之內空休息，使該數碼寶貝這個回合 DP值+2000？",
                "将武之内空转换为休息状态，使该数码宝贝本回合 DP+2000？",
        ),
    }
    bt2_085("BT2-085") {
        SUSPEND_GATE: PromptRef (
            "Suspend Joe Kido to gain 1 memory?",
                "城戸丈をレストさせることで、メモリー+1？",
                "使城戶丈休息，記憶體+1？",
                "将城户丈转换为休息状态，内存值+1？",
        ),
    }
    bt2_086("BT2-086") {
        SUSPEND_GATE: PromptRef (
            "Suspend this Tamer to give the attacking Digimon +1000 DP for the turn?",
                "このテイマーをレストさせ、アタックしたデジモンのDPを+1000する？",
                "使此馴獸師休息，給予攻擊中的數碼寶貝這個回合DP值+1000？",
                "将此驯兽师转换为休息状态，给予攻击中的数码宝贝本回合DP+1000？",
        ),
        ADD_VEE: PromptRef (
            "Add 1 Digimon card with [Vee] in its name to your hand",
                "名称に「ブイ」を含むデジモンカードを1枚手札に加える",
                "將 1 張名稱包含「V」的數碼寶貝卡加入手牌",
                "将 1 张名称中包含“V”的数码宝贝卡牌加入手牌",
        ),
    }
    bt2_088("BT2-088") {
        REDUCE_GATE: PromptRef (
            "Suspend Taiga to reduce this digivolution into a [Tyrannomon] by 1?",
                "タイガをレストさせることで、[ティラノモン]への進化の支払うコスト-1にする？",
                "使大河休息，使此往「巨龍獸」的進化耗費的消耗值 -1？",
                "将大河转换为休息状态，使此往「巨龙兽」的进化需支付的费用 -1？",
        ),
    }
    bt2_090("BT2-090") {
        RETURN_PICK: PromptRef (
            "Choose 1 purple Digimon card or purple Option card in your trash to return to your hand",
                "手札に戻す紫のデジモンカードか紫のオプションカードを1枚選ぶ",
                "選擇要放回手牌的 1 張紫色數碼寶貝卡或紫色行動卡",
                "选择要放回手牌的 1 张紫色数码宝贝卡牌或紫色选项卡牌",
        ),
    }
    bt2_091("BT2-091") {
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with 4000 DP or less to delete",
                "消滅させるDP4000以下の相手のデジモンを1体選ぶ",
                "選擇要消滅的 1 隻 DP 值 4000 以下的對方數碼寶貝",
                "选择要消灭的 1 只 DP 不高于 4000 的对方数码宝贝",
        ),
    }
    bt2_092("BT2-092") {
        GRANT_PICK: PromptRef (
            "Choose up to 2 of your Digimon to gain ＜Security Attack +1＞ for the turn",
                "ターン終了まで≪セキュリティアタック+1≫を得る自分のデジモンを2体まで選ぶ",
                "選擇我方至多 2 隻數碼寶貝，這個回合獲得《安全區攻擊+1》",
                "选择我方的最多 2 只数码宝贝，本回合获得《安防攻击+1》",
        ),
    }
    bt2_093("BT2-093") {
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to delete",
                "消滅させる相手のデジモンを1体選ぶ",
                "選擇要消滅的 1 隻對方數碼寶貝",
                "选择要消灭的 1 只对方数码宝贝",
        ),
    }
    bt2_094("BT2-094") {
        TRASH_TARGET: PromptRef (
            "Choose 1 of your opponent's Digimon whose digivolution card will be trashed",
                "進化元カードを破棄する相手のデジモンを1体選ぶ",
                "選擇 1 隻要廢除進化元卡的對方數碼寶貝",
                "选择 1 只要丢弃进化源卡的对方数码宝贝",
        ),
        DP_PICK: PromptRef (
            "Choose 1 of your Digimon to get +2000 DP for the turn",
                "ターン終了までDPが+2000される自分のデジモンを1体選ぶ",
                "選擇 1 隻我方數碼寶貝，這個回合 DP值+2000",
                "选择 1 只我方数码宝贝，本回合 DP+2000",
        ),
    }
    bt2_095("BT2-095") {
        BOUNCE_PICK: PromptRef (
            "Choose up to 3 of your opponent's level 3 Digimon to return to their hand",
                "手札に戻す相手のLv.3のデジモンを3体まで選ぶ",
                "選擇至多 3 隻對方Lv.3的數碼寶貝使其回到手牌",
                "选择最多 3 只对方Lv.3的数码宝贝使其回到手牌",
        ),
    }
    bt2_096("BT2-096") {
        BOUNCE_PICK: PromptRef (
            "Choose 1 of your opponent's level 5 or lower Digimon to return to their hand",
                "手札に戻す相手のLv.5以下のデジモンを1体選ぶ",
                "選擇 1 隻對方Lv.5 以下的數碼寶貝使其回到手牌",
                "选择 1 只对方等级不高于Lv.5的数码宝贝使其回到手牌",
        ),
        UNSUSPEND_PICK: PromptRef (
            "Choose 1 of your Digimon to unsuspend",
                "アクティブにする自分のデジモンを1体選ぶ",
                "選擇 1 隻我方數碼寶貝置為活動狀態",
                "选择 1 只我方的数码宝贝转换为活跃状态",
        ),
    }
    bt2_097("BT2-097") {
        DEBUFF_PICK: PromptRef (
            "Choose 3 of your opponent's level 3 Digimon to get -4000 DP for the turn",
                "ターン終了までDPが-4000される相手のLv.3デジモンを3体選ぶ",
                "選擇 3 隻對方的 Lv.3 數碼寶貝，這個回合 DP值-4000",
                "选择 3 只对方的 Lv.3 数码宝贝，本回合 DP-4000",
        ),
    }
    bt2_098("BT2-098") {
        DEBUFF_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to get -1000 DP for each card in your hand this turn",
                "ターン終了まで自分の手札1枚ごとにDP-1000する相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝，這個回合我方每持有1張手牌，DP值-1000",
                "选择 1 只对方数码宝贝，本回合我方每持有1张手牌，DP-1000",
        ),
    }
    bt2_099("BT2-099") {
        DEBUFF_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to get -12000 DP for the turn",
                "ターン終了までDPが-12000される相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝，這個回合 DP值-12000",
                "选择 1 只对方数码宝贝，本回合 DP-12000",
        ),
    }
    bt2_100("BT2-100") {
        SUSPEND_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to suspend",
                "レストさせる相手のデジモンを1体選ぶ",
                "選擇 1 隻要使其休息的對方數碼寶貝",
                "选择 1 只要转换为休息状态的对方数码宝贝",
        ),
        DP_PICK: PromptRef (
            "Choose 1 of your Digimon to get +2000 DP for the turn",
                "ターン終了までDPが+2000される自分のデジモンを1体選ぶ",
                "選擇 1 隻我方數碼寶貝，這個回合 DP值+2000",
                "选择 1 只我方数码宝贝，本回合 DP+2000",
        ),
    }
    bt2_102("BT2-102") {
        RETURN_PICK: PromptRef (
            "Choose 1 of your opponent's suspended Digimon to return to the bottom of their deck",
                "デッキの下に戻す、レスト状態の相手のデジモンを1体選ぶ",
                "選擇 1 隻要放回卡組下面的休息狀態的對方數碼寶貝",
                "选择 1 只要放回卡组最下方的处于休息状态的对方数码宝贝",
        ),
    }
    bt2_103("BT2-103") {
        MAIN_PICK: PromptRef (
            "Choose 1 of your Digimon to get +3000 DP for the turn",
                "ターン終了までDPが+3000される自分のデジモンを1体選ぶ",
                "選擇 1 隻我方數碼寶貝，這個回合 DP值+3000",
                "选择 1 只我方数码宝贝，本回合 DP+3000",
        ),
        SEC_PICK: PromptRef (
            "Choose 1 of your Digimon with ＜Blocker＞ to unsuspend",
                "アクティブにする≪ブロッカー≫を持つ自分のデジモンを1体選ぶ",
                "選擇 1 隻擁有《格擋》的我方數碼寶貝置為活動狀態",
                "选择 1 只拥有《阻挡者》的我方数码宝贝转换为活跃状态",
        ),
    }
    bt2_104("BT2-104") {
        MAIN_PICK: PromptRef (
            "Choose 1 of your Digimon with ＜Blocker＞ to unsuspend",
                "アクティブにする≪ブロッカー≫を持つ自分のデジモンを1体選ぶ",
                "選擇 1 隻擁有《格擋》的我方數碼寶貝置為活動狀態",
                "选择 1 只拥有《阻挡者》的我方数码宝贝转换为活跃状态",
        ),
    }
    bt2_105("BT2-105") {
        DEDIGIV_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to ＜De-Digivolve 1＞",
                "≪退化1≫させる相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝進行《退化1》",
                "选择 1 只对方数码宝贝进行《退化1》",
        ),
    }
    bt2_106("BT2-106") {
        DEDIGIV_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to ＜De-Digivolve 4＞",
                "≪退化4≫させる相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝進行《退化4》",
                "选择 1 只对方数码宝贝进行《退化4》",
        ),
    }
    bt2_107("BT2-107") {
        DP_PICK: PromptRef (
            "Choose 1 of your Digimon to get +3000 DP for the turn",
                "ターン終了までDPが+3000される自分のデジモンを1体選ぶ",
                "選擇我方 1 隻數碼寶貝，這個回合DP值+3000",
                "选择我方 1 只数码宝贝，本回合DP+3000",
        ),
    }
    bt2_108("BT2-108") {
        LV3_PICK: PromptRef (
            "Choose 1 purple level 3 Digimon card in your trash to play without paying its cost (its [On Play] doesn't activate)",
                "トラッシュから紫のLv.3デジモンカードを1枚コストを支払わずに登場させる（【登場時】効果は発揮しない）",
                "從廢卡區選 1 張紫色 Lv.3 數碼寶貝卡不需耗費消耗值登場（其【登場時】效果不發揮）",
                "从废弃区选 1 张紫色 Lv.3 数码宝贝卡牌不支付费用登场（其【登场时】效果不发动）",
        ),
    }
    bt2_109("BT2-109") {
        COST_GATE: PromptRef (
            "Delete 1 of your Digimon to delete up to 2 of your opponent's level 4 or lower Digimon?",
                "自分のデジモン1体を消滅させて、Lv.4以下の相手のデジモンを2体まで消滅させる？",
                "消滅 1 隻我方數碼寶貝，以消滅至多 2 隻對方Lv.4 以下的數碼寶貝？",
                "消灭 1 只我方数码宝贝，以消灭最多 2 只对方等级不高于 Lv.4的数码宝贝？",
        ),
        SACRIFICE_PICK: PromptRef (
            "Choose 1 of your Digimon to delete as the cost",
                "コストとして消滅させる自分のデジモンを1体選ぶ",
                "選擇 1 隻要作為消耗值消滅的我方數碼寶貝",
                "选择 1 只要作为费用消灭的我方数码宝贝",
        ),
        DELETE_OPP_PICK: PromptRef (
            "Choose up to 2 of your opponent's level 4 or lower Digimon to delete",
                "消滅させるLv.4以下の相手のデジモンを2体まで選ぶ",
                "選擇至多 2 隻要消滅的對方Lv.4 以下的數碼寶貝",
                "选择最多 2 只要消灭的对方等级不高于 Lv.4的数码宝贝",
        ),
    }
    bt2_110("BT2-110") {
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's unsuspended Digimon to delete",
                "消滅させる相手のアクティブ状態のデジモンを1体選ぶ",
                "選擇要消滅的對方 1 隻活動狀態的數碼寶貝",
                "选择要消灭的对方 1 只活跃状态的数码宝贝",
        ),
    }
    bt2_111("BT2-111") {
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's level 4 or lower Digimon to delete",
                "消滅させる相手のLv.4以下のデジモンを1体選ぶ",
                "選擇要消滅的 1 隻對方 Lv.4 以下數碼寶貝",
                "选择要消灭的 1 只对方 等级不高于Lv.4 的数码宝贝",
        ),
    }
    bt20_003("BT20-003") {
        PLACE_GATE: PromptRef (
            "Place 1 of your Tamers with [Pulsemon] in its text or the [SoC] or [SEEKERS] trait as the bottom digivolution card of this Digimon with no Tamer cards in its digivolution cards?",
                "「パルスモン」の記述があるか特徴に「SoC」/「シーカーズ」を持つ自分のテイマー1体を、進化元にテイマーカードがないこのデジモンの進化元の下に置く？",
                "將我方 1 隻有記載「脈衝獸」或擁有「SoC」/「追尋者」特徵的馴獸師，放置在進化元沒有馴獸師卡的此數碼寶貝的進化元下面？",
                "将我方 1 张记述有“脉冲兽”或拥有“SoC”/“SEEKERS”特征的驯兽师，置于进化源中没有驯兽师卡牌的此数码宝贝进化源最下方？",
        ),
        TAMER_PICK: PromptRef (
            "Choose 1 of your Tamers with [Pulsemon] in its text or the [SoC] or [SEEKERS] trait to place as this Digimon's bottom digivolution card",
                "このデジモンの進化元の下に置く、「パルスモン」の記述があるか特徴に「SoC」/「シーカーズ」を持つ自分のテイマーを1体選ぶ",
                "選擇要放置在此數碼寶貝進化元下面的 1 隻我方有記載「脈衝獸」或擁有「SoC」/「追尋者」特徵的馴獸師",
                "选择要置于此数码宝贝进化源最下方的 1 张我方记述有“脉冲兽”或拥有“SoC”/“SEEKERS”特征的驯兽师",
        ),
    }
    bt20_004("BT20-004") {
        DV_GATE: PromptRef (
            "Digivolve this Digimon into a Digimon card with the [ACCEL] trait in your hand with the digivolution cost reduced by 2?",
                "このデジモンを手札の特徴に[アクセル]を持つデジモンカードに支払う進化コスト-2で進化させる？",
                "讓此數碼寶貝耗費進化消耗值-2 進化成手牌中擁有「加速器」特徵的數碼寶貝卡？",
                "让此数码宝贝以需支付的进化费用-2 进化成手牌中拥有“ACCEL”特征的数码宝贝卡牌？",
        ),
        DV_TARGET: PromptRef (
            "Choose the Digimon card with the [ACCEL] trait in your hand to digivolve into",
                "進化先となる手札の特徴に[アクセル]を持つデジモンカードを1枚選ぶ",
                "選擇要進化成的手牌中擁有「加速器」特徵的數碼寶貝卡",
                "选择要进化成的手牌中拥有“ACCEL”特征的数码宝贝卡牌",
        ),
    }
    bt20_006("BT20-006") {
        RETURN_GATE: PromptRef (
            "Return 1 Digimon card with the [Ghost] trait from your trash to your hand?",
                "自分のトラッシュの特徴に「ゴースト型」を持つデジモンカード1枚を手札に戻す？",
                "將我方廢卡區中 1 張擁有「幽靈型」特徵的數碼寶貝卡放回手牌？",
                "将我方废弃区中 1 张拥有「幽灵型」特征的数码宝贝卡牌放回到手牌中？",
        ),
        RETURN_PICK: PromptRef (
            "Choose 1 Digimon card with the [Ghost] trait in your trash to return to your hand",
                "手札に戻す、特徴に「ゴースト型」を持つ自分のトラッシュのデジモンカードを1枚選ぶ",
                "選擇我方廢卡區中 1 張擁有「幽靈型」特徵的數碼寶貝卡放回手牌",
                "选择我方废弃区中 1 张拥有「幽灵型」特征的数码宝贝卡牌放回到手牌中",
        ),
    }
    bt20_007("BT20-007") {
        TRASH_GATE: PromptRef (
            "Trash 1 card with [Dracomon] or [Examon] in its text from your hand to ＜Draw 1＞ and gain 1 memory?",
                "手札から[ドラコモン]か[エグザモン]の記述があるカードを1枚破棄して、≪1ドロー≫し、メモリー+1する？",
                "從手牌廢除 1 張有記載「天龍獸」或「艾克薩獸」的卡片，以《1抽》，記憶體+1？",
                "从手牌丢弃 1 张记述有“龙仔兽”或“艾可萨兽”的卡牌，以《抽1张卡》，内存值+1？",
        ),
        TRASH_PICK: PromptRef (
            "Choose the card with [Dracomon] or [Examon] in its text in your hand to trash",
                "破棄する手札の[ドラコモン]か[エグザモン]の記述があるカードを1枚選ぶ",
                "選擇要廢除的手牌中有記載「天龍獸」或「艾克薩獸」的卡片",
                "选择要丢弃的手牌中记述有“龙仔兽”或“艾可萨兽”的卡牌",
        ),
    }
    bt20_008("BT20-008") {
        TRASH_GATE: PromptRef (
            "Trash 1 card with [Huckmon]/[Sistermon] in its name or the [Royal Knight] trait from your hand to ＜Draw 1＞ and gain 1 memory?",
                "自分の手札から名称に「ハックモン」か「シスタモン」を含むか特徴に「ロイヤルナイツ」を持つカード1枚を破棄して、≪1ドロー≫し、メモリー+1する？",
                "從我方手牌廢除 1 張名稱包含「哈克獸」或「修女獸」或擁有「皇家騎士」特徵的卡片，並《1抽》、記憶體+1？",
                "从我方手牌丢弃 1 张名称中包含“哈克兽”或“修女兽”或拥有“皇家骑士”特征的卡牌，并《抽1张卡》，且内存值+1？",
        ),
        TRASH_PICK: PromptRef (
            "Choose 1 card with [Huckmon]/[Sistermon] in its name or the [Royal Knight] trait in your hand to trash",
                "自分の手札から、破棄する名称に「ハックモン」か「シスタモン」を含むか特徴に「ロイヤルナイツ」を持つカード1枚を選ぶ",
                "選擇我方手牌中要廢除的 1 張名稱包含「哈克獸」或「修女獸」或擁有「皇家騎士」特徵的卡片",
                "选择我方手牌中要丢弃的 1 张名称中包含“哈克兽”或“修女兽”或拥有“皇家骑士”特征的卡牌",
        ),
    }
    bt20_009("BT20-009") {
        DIGIVOLVE_GATE: PromptRef (
            "One of your purple Digimon was played: digivolve this Digimon into a Digimon card with the [Free] trait in your hand with the digivolution cost reduced by 1?",
                "紫の自分のデジモンが登場した：このデジモンを手札の特徴に[フリー]を持つデジモンカードに支払う進化コスト-1で進化させる？",
                "我方紫色數碼寶貝登場了：將此數碼寶貝耗費進化消耗值-1進化成手牌中擁有[自由種]特徵的數碼寶貝卡？",
                "我方的紫色数码宝贝登场了：将此数码宝贝以需支付的进化费用-1进化成手牌中拥有[自由]特征的数码宝贝卡牌？",
        ),
        DIGIVOLVE_PICK: PromptRef (
            "Choose 1 Digimon card with the [Free] trait in your hand to digivolve into (digivolution cost reduced by 1)",
                "進化先となる手札の特徴に[フリー]を持つデジモンカードを1枚選ぶ（支払う進化コスト-1）",
                "選擇要進化成的手牌中 1 張擁有[自由種]特徵的數碼寶貝卡（耗費進化消耗值-1）",
                "选择要进化成的手牌中 1 张拥有[自由]特征的数码宝贝卡牌（需支付的进化费用-1）",
        ),
    }
    bt20_011("BT20-011") {
        DNA_SET_PROMPT: PromptRef (
            "Choose the Digimon card with [Imperialdramon] in its name or the [Free] trait in your hand to DNA digivolve into and 2 of your Digimon as its sources",
                "ジョグレス進化先の手札の名称に「インペリアルドラモン」を含むか特徴に「フリー」を持つデジモンカードと、素材にする自分のデジモン2体を選ぶ",
                "選擇要合體進化成的手牌中名稱包含「帝皇龍甲獸」或擁有「自由種」特徵的數碼寶貝卡，以及作為素材的我方 2 隻數碼寶貝",
                "选择要合步进化成的手牌中名称中包含“帝皇龙甲兽”或拥有“自由”特征的数码宝贝卡牌，以及作为素材的我方 2 只数码宝贝",
        ),
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with 3000 DP or less to delete",
                "消滅させるDP3000以下の相手のデジモンを1体選ぶ",
                "選擇要消滅的對方 1 隻 DP值3000 以下數碼寶貝",
                "选择要消灭的对方 1 只 DP不高于3000 的数码宝贝",
        ),
    }
    bt20_012("BT20-012") {
        DIGIVOLVE_GATE: PromptRef (
            "Digivolve this Digimon into [Hisyaryumon] or a Digimon card with the [Chronicle] trait in your hand?",
                "このデジモンを手札の[ヒシャリュウモン]か特徴に[クロニクル]を持つデジモンカードに進化させる？",
                "將此數碼寶貝進化成手牌中[飛車龍獸]或擁有[編年史]特徵的數碼寶貝卡？",
                "将此数码宝贝进化成手牌中[飞车龙兽]或拥有[Chronicle]特征的数码宝贝卡牌？",
        ),
        DIGIVOLVE_PICK: PromptRef (
            "Choose [Hisyaryumon] or a Digimon card with the [Chronicle] trait in your hand to digivolve into",
                "進化先となる手札の[ヒシャリュウモン]か特徴に[クロニクル]を持つデジモンカードを選ぶ",
                "選擇要進化成的手牌中[飛車龍獸]或擁有[編年史]特徵的數碼寶貝卡",
                "选择要进化成的手牌中[飞车龙兽]或拥有[Chronicle]特征的数码宝贝卡牌",
        ),
    }
    bt20_013("BT20-013") {
        PLAY_GATE: PromptRef (
            "Play 1 Digimon card with [Sistermon] or [Gankoomon] in its name from your hand with the play cost reduced by 2?",
                "手札から名称に[シスタモン]か[ガンクゥモン]を含むデジモンカードを1枚、支払う登場コスト-2で登場させる？",
                "從我方手牌中耗費登場消耗值-2登場1張名稱包含「修女獸」或「頑固獸」的數碼寶貝卡？",
                "从我方手牌中以需支付的登场费用-2登场1张名称中包含“修女兽”或“顽固兽”的数码宝贝卡牌？",
        ),
        PLAY_PICK: PromptRef (
            "Choose the Digimon card with [Sistermon] or [Gankoomon] in its name in your hand to play (play cost reduced by 2)",
                "登場させる手札の名称に[シスタモン]か[ガンクゥモン]を含むデジモンカードを1枚選ぶ（支払う登場コスト-2）",
                "選擇要登場的手牌中名稱包含「修女獸」或「頑固獸」的數碼寶貝卡（耗費登場消耗值-2）",
                "选择要登场的手牌中名称中包含“修女兽”或“顽固兽”的数码宝贝卡牌（需支付的登场费用-2）",
        ),
    }
    bt20_014("BT20-014") {
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with 5000 DP or less to delete",
                "消滅するDP5000以下の相手のデジモンを1体選ぶ",
                "選擇要消滅的對方 1 隻 DP值5000 以下數碼寶貝",
                "选择要消灭的对方 1 只 DP不高于5000 的数码宝贝",
        ),
        DIGIVOLVE_GATE: PromptRef (
            "Suspend 1 of your other Digimon so this Digimon may digivolve into a Digimon card with [Jesmon] in its name in your hand without paying the cost?",
                "他の自分のデジモン1体をレストさせる（このデジモンを手札の名称に「ジエスモン」を含むデジモンカードにコストを支払わずに進化できる）？",
                "使我方 1 隻其他數碼寶貝休息（此數碼寶貝可不需耗費消耗值進化成手牌中名稱包含「傑斯獸」的數碼寶貝卡）？",
                "将我方另 1 只数码宝贝转换为休息状态（此数码宝贝可不支付费用进化成手牌中名称中包含“杰斯兽”的数码宝贝卡牌）？",
        ),
        SUSPEND_PICK: PromptRef (
            "Choose 1 of your other Digimon to suspend (cost)",
                "コストとしてレストさせる他の自分のデジモン1体を選ぶ",
                "選擇我方 1 隻其他數碼寶貝休息作為代價",
                "选择我方另 1 只数码宝贝转换为休息状态作为代价",
        ),
        DIGIVOLVE_PICK: PromptRef (
            "Choose the [Jesmon]-name Digimon card in your hand to digivolve into",
                "進化先となる手札の名称に[ジエスモン]を含むデジモンカードを選ぶ",
                "選擇要進化成的手牌中名稱包含「傑斯獸」的數碼寶貝卡",
                "选择要进化成的手牌中名称中包含“杰斯兽”的数码宝贝卡牌",
        ),
    }
    bt20_015("BT20-015") {
        BREED_PICK: PromptRef (
            "Choose 1 [Dorumon] or [Ryudamon] in your hand to play to your empty breeding area without paying the cost",
                "空いている自分の育成エリアにコストを支払わずに登場させる自分の手札の[ドルモン]か[リュウダモン]を1枚選ぶ",
                "從我方手牌中，選擇要不需耗費消耗值在我方育成區空位登場的 1 張「多路獸」或「龍駘獸」",
                "从我方的手牌中，选择要不支付费用登场到我方空闲养成区中的 1 张「多路兽」或「龙蛇兽」",
        ),
        BUFF_PICK: PromptRef (
            "Choose 1 of your Digimon to gain ＜Security A.+1＞ and +5000 DP until the end of your opponent's turn",
                "相手のターン終了まで、≪Sアタック+1≫を得てDP+5000する自分のデジモンを1体選ぶ",
                "選擇 1 隻我方數碼寶貝，在對方回合結束前，獲得《S攻擊+1》，DP值+5000",
                "选择 1 只我方的数码宝贝，直到对方的回合结束为止，获得《安防攻击+1》效果，且DP+5000",
        ),
    }
    bt20_016("BT20-016") {
        BUFF_PICK: PromptRef (
            "Choose 1 of your Digimon to gain ＜Piercing＞ and +4000 DP for the turn",
                "このターン≪貫通≫を与えてDP+4000する自分のデジモンを1体選ぶ",
                "選擇1隻我方數碼寶貝，這個回合獲得《貫通》與DP值+4000",
                "选择1只我方数码宝贝，本回合获得《贯通》效果且DP+4000",
        ),
        DNA_GATE: PromptRef (
            "DNA digivolve 2 of your Digimon into [Imperialdramon: Dragon Mode] in your hand?",
                "自分のデジモン2体を、手札の[インペリアルドラモン：ドラゴンモード]へジョグレス進化させる？",
                "讓我方2隻數碼寶貝 合體進化成手牌的「帝皇龍甲獸：龍型態」？",
                "让我方2只数码宝贝 合步进化成手牌的“帝皇龙甲兽：龙形态”？",
        ),
        DNA_SET_PROMPT: PromptRef (
            "Choose the [Imperialdramon: Dragon Mode] in your hand to DNA digivolve into and 2 of your Digimon as its sources",
                "ジョグレス進化先となる手札の[インペリアルドラモン：ドラゴンモード]と、素材となる自分のデジモン2体を選ぶ",
                "選擇要 合體進化成的手牌「帝皇龍甲獸：龍型態」，以及作為素材的 2 隻我方數碼寶貝",
                "选择要 合步进化成的手牌“帝皇龙甲兽：龙形态”，以及作为素材的 2 只我方数码宝贝",
        ),
    }
    bt20_017("BT20-017") {
        TOKEN_GATE: PromptRef (
            "Play 1 [Atho, René & Por] Token?",
                "[アト＆ルネ＆ポル]トークンを1体登場させる？",
                "登場 1 隻「阿多＆勒內＆波爾」指示物？",
                "登场 1 只“阿多&勒内&波尔”替代卡？",
        ),
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with 8000 DP or less to delete",
                "消滅するDP8000以下の相手のデジモンを1体選ぶ",
                "選擇要消滅的對方 1 隻 DP值8000 以下數碼寶貝",
                "选择要消灭的对方 1 只 DP不高于8000 的数码宝贝",
        ),
        ATTACKER_PICK: PromptRef (
            "Choose 1 of your Digimon to attack with",
                "アタックさせる自分のデジモンを1体選ぶ",
                "選擇要進行攻擊的我方 1 隻數碼寶貝",
                "选择要进行攻击的我方 1 只数码宝贝",
        ),
    }
    bt20_018("BT20-018") {
        DEDIGIVOLVE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to ＜De-Digivolve 2＞",
                "≪退化2≫する相手のデジモンを1体選ぶ",
                "選擇要進行《退化2》的 1 隻對方數碼寶貝",
                "选择要进行《退化2》的 1 只对方数码宝贝",
        ),
        DELETE_LOWEST_DP: PromptRef (
            "Choose 1 of your opponent's lowest-DP Digimon to delete",
                "消滅する相手の一番DPが低いデジモンを1体選ぶ",
                "選擇要消滅的 1 隻對方DP值最低的數碼寶貝",
                "选择要消灭的 1 只对方 DP 最低的数码宝贝",
        ),
        BREED_DIGIV_PICK: PromptRef (
            "Choose 1 level 6 or lower Digimon card with the [Chronicle] trait from your hand or trash for your breeding Digimon to digivolve into without paying the cost",
                "自分の手札/トラッシュから、育成エリアの自分のデジモンの進化先にする、特徴に[クロニクル]を持つLv.6以下のデジモンカードを1枚選ぶ（コストを支払わずに進化）",
                "從我方手牌/廢卡區中，選擇要讓我方育成區數碼寶貝不需耗費消耗值進化成的 1 張擁有[編年史]特徵Lv.6以下的數碼寶貝卡",
                "从我方的手牌/废弃区中，选择要让此养成区的我方数码宝贝不支付费用进化成的 1 张拥有[Chronicle]特征且等级不高于Lv.6的数码宝贝卡牌",
        ),
    }
    bt20_019("BT20-019") {
        IMMUNE_PICK: PromptRef (
            "Choose 1 of your Digimon — it isn't affected by your opponent's effects for the turn",
                "このターン、相手の効果を受けなくなる自分のデジモンを1体選ぶ",
                "選擇 1 隻我方數碼寶貝，這個回合不受對方的效果影響",
                "选择 1 只我方数码宝贝，本回合不受对方效果影响",
        ),
        ATTACKER_PICK: PromptRef (
            "Choose 1 of your Digimon to attack",
                "アタックする自分のデジモンを1体選ぶ",
                "選擇要攻擊的我方數碼寶貝 1 隻",
                "选择要攻击的我方数码宝贝 1 只",
        ),
    }
    bt20_020("BT20-020") {
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon (DP ≤ this Digimon's DP) to delete",
                "このデジモンのDP以下の相手のデジモンを1体選んで消滅させる",
                "選擇對方 1 隻 DP值低於等於此數碼寶貝 DP值的數碼寶貝消滅",
                "选择对方 1 只 DP不高于此数码宝贝 DP的数码宝贝消灭",
        ),
    }
    bt20_021("BT20-021") {
        PLACE_GATE: PromptRef (
            "Place 1 [Royal Knight] trait card from your hand or trash as this Digimon's bottom digivolution card to delete 1 opponent Digimon (DP ≤ this Digimon's DP)?",
                "自分の手札かトラッシュから、特徴に[ロイヤルナイツ]を持つカードを1枚このデジモンの進化元の下に置いて、このデジモンのDP以下の相手のデジモンを1体消滅させる？",
                "從我方手牌或廢卡區中，將 1 張擁有[皇家騎士]特徵的卡片放置在此數碼寶貝的進化元下面，消滅 1 隻DP值低於等於此數碼寶貝DP值的對方數碼寶貝？",
                "从我方的手牌或废弃区中，将 1 张拥有[皇家骑士]特征的卡牌置于此数码宝贝的进化源最下方，消灭 1 只DP不高于此数码宝贝DP的对方数码宝贝？",
        ),
        PLACE_PICK: PromptRef (
            "Choose 1 card with the [Royal Knight] trait from your hand or trash to place as this Digimon's bottom digivolution card",
                "自分の手札かトラッシュから、このデジモンの進化元の下に置く特徴に[ロイヤルナイツ]を持つカードを1枚選ぶ",
                "從我方手牌或廢卡區中，選擇要放置在此數碼寶貝進化元下面的 1 張擁有[皇家騎士]特徵的卡片",
                "从我方的手牌或废弃区中，选择要置于此数码宝贝进化源最下方的 1 张拥有[皇家骑士]特征的卡牌",
        ),
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon (DP ≤ this Digimon's DP) to delete",
                "このデジモンのDP以下の相手のデジモンを1体選んで消滅させる",
                "選擇要消滅的 1 隻DP值低於等於此數碼寶貝DP值的對方數碼寶貝",
                "选择要消灭的 1 只DP不高于此数码宝贝DP的对方数码宝贝",
        ),
    }
    bt20_022("BT20-022") {
        IMMUNE_PICK: PromptRef (
            "Choose 1 of your Digimon — it can't be deleted in battle until the end of your opponent's turn",
                "相手のターン終了までバトルで消滅しなくなる自分のデジモンを1体選ぶ",
                "選擇 1 隻我方數碼寶貝，直到對方回合結束不會在對戰中被消滅",
                "选择 1 只我方数码宝贝，直到对方的回合结束不会在战斗中被消灭",
        ),
    }
    bt20_023("BT20-023") {
        DV_GATE: PromptRef (
            "Digivolve this Digimon into [Wingdramon] in your hand with the digivolution cost reduced by 2?",
                "このデジモンを手札の[ウイングドラモン]に進化コスト-2で進化させる？",
                "將此數碼寶貝以耗費進化消耗值 -2 進化成手牌中的「翼龍獸」？",
                "将此数码宝贝以需支付的进化费用 -2 进化成手牌中的「翼龙兽」？",
        ),
        DV_TARGET: PromptRef (
            "Choose a [Wingdramon] card in your hand to digivolve into",
                "進化先となる手札の[ウイングドラモン]を1枚選ぶ",
                "選擇要進化成的手牌中的「翼龍獸」",
                "选择要进化成的手牌中的「翼龙兽」",
        ),
    }
    bt20_024("BT20-024") {
        BOUNCE_PICK: PromptRef (
            "Choose 1 of your opponent's level 3 Digimon to return to the bottom of the deck",
                "デッキの下に戻す相手のLv.3デジモンを1体選ぶ",
                "選擇 1 隻要放回卡組下面的對方Lv.3數碼寶貝",
                "选择 1 只要放回到其卡组最下方的对方Lv.3数码宝贝",
        ),
        TAMER_LOCK_PICK: PromptRef (
            "Choose 1 of your opponent's Tamers — it can't suspend until the end of their turn",
                "相手のターン終了までレストできなくなる相手のテイマーを1体選ぶ",
                "選擇 1 隻對方馴獸師：在對方回合結束前，該馴獸師無法休息",
                "选择 1 张对方驯兽师：直到对方的回合结束为止，该驯兽师无法转换为休息状态",
        ),
    }
    bt20_025("BT20-025") {
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with 6000 DP or less to delete",
                "消滅させるDP6000以下の相手のデジモンを1体選ぶ",
                "選擇要消滅的 1 隻 DP值6000以下的對方數碼寶貝",
                "选择要消灭的 1 只 DP不高于6000的对方数码宝贝",
        ),
    }
    bt20_026("BT20-026") {
        RETURN_PICK: PromptRef (
            "Choose 1 of your opponent's level 4 or lower Digimon to return to the bottom of the deck",
                "デッキの下に戻す相手のLv.4以下のデジモン1体を選ぶ",
                "選擇對方 1 隻 Lv.4 以下數碼寶貝，放回卡組下面",
                "选择对方 1 只等级不高于 Lv.4 的数码宝贝，放回到其卡组最下方",
        ),
        SUSPEND_LOCK_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon that can't suspend until the end of their turn",
                "相手のターン終了までレストにできなくなる相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝，直到對方回合結束前無法休息",
                "选择 1 只对方数码宝贝，直到对方的回合结束前无法转换为休息状态",
        ),
    }
    bt20_027("BT20-027") {
        TRASH_TARGET_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to trash 3 of its digivolution cards",
                "進化元を3枚破棄する相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝，廢除其 3 張進化元卡",
                "选择 1 只对方数码宝贝，丢弃其 3 张进化源",
        ),
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with no digivolution cards to delete",
                "消滅させる進化元のない相手のデジモンを1体選ぶ",
                "選擇要消滅的 1 隻沒有進化元的對方數碼寶貝",
                "选择要消灭的 1 只没有进化源的对方数码宝贝",
        ),
        UNSUSPEND_GATE: PromptRef (
            "Unsuspend 1 of your Digimon with [Dracomon] or [Examon] in its text?",
                "[ドラコモン]か[エグザモン]の記述がある自分のデジモンを1体アクティブにする？",
                "將 1 隻我方有記載「天龍獸」或「艾克薩獸」的數碼寶貝置為活動狀態？",
                "将 1 只我方记述有「龙仔兽」或「艾可萨兽」的数码宝贝转换为活跃状态？",
        ),
        UNSUSPEND_PICK: PromptRef (
            "Choose 1 of your Digimon with [Dracomon] or [Examon] in its text to unsuspend",
                "アクティブにする、[ドラコモン]か[エグザモン]の記述がある自分のデジモンを1体選ぶ",
                "選擇要置為活動狀態的 1 隻有記載「天龍獸」或「艾克薩獸」的你的數碼寶貝",
                "选择要转换为活跃状态的 1 只记述有「龙仔兽」或「艾可萨兽」的你的数码宝贝",
        ),
        KEEP_GATE: PromptRef (
            "Suspend this Digimon so your Digimon with [Dracomon] or [Examon] in their texts that would leave the battle area other than in battle do not leave?",
                "このデジモンをレストさせることで、バトル以外でバトルエリアを離れる「ドラコモン」か「エグザモン」の記述がある自分のデジモンを離れさせない？",
                "使此數碼寶貝休息，使我方有記載「天龍獸」或「艾克薩獸」、因對戰以外原因即將離開戰鬥區的數碼寶貝不離開？",
                "将此数码宝贝转换为休息状态，使我方记述有「龙仔兽」或「艾可萨兽」、因战斗以外方式将要离开战斗区的数码宝贝不会离开？",
        ),
    }
    bt20_028("BT20-028") {
        PLAY_GATE: PromptRef (
            "Play 1 level 5 or lower Digimon from this Digimon's digivolution cards without paying the cost?",
                "このデジモンの進化元からLv.5以下のデジモンカードを1枚コストを支払わず登場させる？",
                "從此數碼寶貝的進化元中，不需耗費消耗值登場 1 張Lv.5以下的數碼寶貝卡？",
                "从此数码宝贝的进化源中，不支付费用登场 1 张等级不高于Lv.5的数码宝贝卡牌？",
        ),
        PLAY_PICK: PromptRef (
            "Choose a level 5 or lower Digimon from this Digimon's digivolution cards to play without paying the cost",
                "登場させる、このデジモンの進化元のLv.5以下のデジモンカードを1枚選ぶ",
                "選擇要不需耗費消耗值登場的、此數碼寶貝進化元中的 1 張Lv.5以下的數碼寶貝卡",
                "选择要不支付费用登场的、此数码宝贝进化源中的 1 张等级不高于Lv.5的数码宝贝卡牌",
        ),
        DEDIGI_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to ＜De-Digivolve 2＞",
                "≪退化2≫する相手のデジモンを1体選ぶ",
                "選擇要進行《退化2》的 1 隻對方數碼寶貝",
                "选择要进行《退化2》的 1 只对方数码宝贝",
        ),
    }
