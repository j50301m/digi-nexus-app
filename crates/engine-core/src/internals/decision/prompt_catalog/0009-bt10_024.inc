    bt10_024("BT10-024") {
        RESTRICT_PICK: PromptRef (
            "Choose 3 of your opponent's Digimon that can't attack or block until the end of your opponent's next turn",
                "次の相手のターン終了まで、アタックもブロックもできなくする相手のデジモンを3体選ぶ",
                "選擇 3 隻在下一個對方回合結束前無法攻擊或格擋的對方數碼寶貝",
                "选择 3 只直到下个对方的回合结束为止无法攻击或阻挡的对方数码宝贝",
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
    }
    bt10_025("BT10-025") {
        PLACE_GATE: PromptRef (
            "Pay 3 memory to place this Cyberdramon under 1 of your Digimon with [Blue Flare] in its traits as its bottom digivolution card?",
                "3コスト支払うことで、このサイバードラモンを特徴に「ブルーフレア」を持つ自分のデジモンの一番下の進化元として置く？",
                "耗費3消耗值，將此電子龍獸放置在我方1隻擁有「Blue Flare」特徵的數碼寶貝的進化元下面？",
                "支付3费用，将此电子龙兽置于我方1只拥有“蓝色闪耀”特征的数码宝贝的进化源最下方？",
        ),
        PLACE_HOST: PromptRef (
            "Choose 1 of your Digimon with [Blue Flare] in its traits to place this card under and unsuspend",
                "このカードを下に置き、アクティブにする特徴に「ブルーフレア」を持つ自分のデジモンを1体選ぶ",
                "選擇我方1隻擁有「Blue Flare」特徵的數碼寶貝，將此卡片放置在其進化元下面並將其置為活動狀態",
                "选择我方1只拥有“蓝色闪耀”特征的数码宝贝，将此卡牌置于其进化源最下方并将其转换为活跃状态",
        ),
    }
    bt10_026("BT10-026") {
        PLACE_GATE: PromptRef (
            "Place 1 [Blue Flare] Digimon from your hand or from under one of your Tamers under this Digimon as its bottom digivolution card?",
                "手札か自分のテイマーの下から特徴に「ブルーフレア」を持つデジモンを1枚、このデジモンの一番下の進化元として置く？",
                "將 1 張手牌或我方馴獸師下面擁有「Blue Flare」特徵的數碼寶貝置於此數碼寶貝最下面進化元？",
                "将 1 张手牌或我方驯兽师下方拥有“蓝色闪耀”特征的数码宝贝置于此数码宝贝最下方进化源？",
        ),
        PLACE_PICK: PromptRef (
            "Choose the [Blue Flare] Digimon (from your hand or under one of your Tamers) to place under this Digimon",
                "このデジモンの下に置く「ブルーフレア」デジモン（手札か自分のテイマーの下）を1枚選ぶ",
                "選擇要置於此數碼寶貝下面的「Blue Flare」數碼寶貝（手牌或我方馴獸師下面）",
                "选择要置于此数码宝贝下方的“蓝色闪耀”数码宝贝（手牌或我方驯兽师下方）",
        ),
        RESTRICT_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon that can't attack or block until the end of your opponent's next turn",
                "次の相手のターン終了まで、アタックもブロックもできなくする相手のデジモンを1体選ぶ",
                "選擇 1 隻直到下一個對方回合結束無法攻擊或格擋的對方數碼寶貝",
                "选择 1 只直到下个对方的回合结束无法攻击或阻挡的对方数码宝贝",
        ),
    }
    bt10_027("BT10-027") {
        TRASH_TARGET: PromptRef (
            "Choose 1 of your opponent's Digimon to trash its bottom 2 digivolution cards",
                "一番下の進化元を2枚破棄する相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝，從下面廢除其 2 張進化元卡",
                "选择 1 只对方数码宝贝，丢弃其最下方的 2 张进化源",
        ),
        PLAY_GATE: PromptRef (
            "Play 1 level 3 and 1 level 4 Digimon card from this Digimon's digivolution cards without paying their play costs?",
                "このデジモンの進化元から、Lv.3とLv.4のデジモンカードを1枚ずつコストを支払わず登場させる？",
                "從此數碼寶貝的進化元中，不需耗費消耗值各登場 1 張Lv.3與Lv.4數碼寶貝卡？",
                "从此数码宝贝的进化源中，不支付费用各登场 1 张Lv.3与Lv.4数码宝贝卡牌？",
        ),
        PLAY_LV3: PromptRef (
            "Choose the level 3 digivolution card to play without paying its play cost",
                "コストを支払わず登場させるLv.3の進化元を1枚選ぶ",
                "選擇要不需耗費消耗值登場的Lv.3進化元",
                "选择要不支付费用登场的Lv.3进化源",
        ),
        PLAY_LV4: PromptRef (
            "Choose the level 4 digivolution card to play without paying its play cost",
                "コストを支払わず登場させるLv.4の進化元を1枚選ぶ",
                "選擇要不需耗費消耗值登場的Lv.4進化元",
                "选择要不支付费用登场的Lv.4进化源",
        ),
    }
    bt10_030("BT10-030") {
        TARGET_PROMPT: PromptRef (
            "Choose 1 of your opponent's level 5 or lower Digimon to gain ＜Security Attack -1＞ until the end of your opponent's next turn",
                "次の相手のターン終了まで、≪セキュリティアタック-1≫を得る相手のLv.5以下のデジモンを1体選ぶ",
                "選擇 1 隻對方Lv.5以下的數碼寶貝，在下一個對方回合結束前獲得《安全區攻擊-1》",
                "选择 1 只对方等级不高于Lv.5的数码宝贝，直到下个对方的回合结束为止获得《安防攻击-1》",
        ),
    }
    bt10_032("BT10-032") {
        GROUP_PLUG_IN_OPTION: HeadingRef (
            "Option card with [Plug-In] in its name",
                "名称に「プラグイン」を含むオプションカード",
                "名稱包含「外掛程式」的行動卡",
                "名称中包含“插件”的选项卡牌",
        ),
        GROUP_YELLOW_TAMER: HeadingRef (
            "yellow Tamer card",
                "黄のテイマー",
                "黃色馴獸師卡",
                "黄色驯兽师卡牌",
        ),
        ADD_OPTION: PromptRef (
            "Add 1 Option card with [Plug-In] in its name among the revealed cards to your hand",
                "オープンしたカードから名称に「プラグイン」を含むオプションカードを1枚手札に加える",
                "從翻開的卡片中將 1 張名稱包含「外掛程式」的行動卡加入手牌",
                "从翻开的卡牌中将 1 张名称中包含“插件”的选项卡牌加入手牌",
        ),
        ADD_TAMER: PromptRef (
            "Add 1 yellow Tamer card among the revealed cards to your hand",
                "オープンしたカードから黄色のテイマーカードを1枚手札に加える",
                "從翻開的卡片中將 1 張黃色馴獸師卡加入手牌",
                "从翻开的卡牌中将 1 张黄色驯兽师卡牌加入手牌",
        ),
        DEBUFF_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to get -2000 DP for the turn",
                "このターンの間、DP-2000する相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝，這個回合 DP值-2000",
                "选择 1 只对方数码宝贝，本回合 DP -2000",
        ),
    }
    bt10_034("BT10-034") {
        DEBUFF_TARGET: PromptRef (
            "Choose 1 of your opponent's Digimon to get -3000 DP until the end of your opponent's next turn",
                "次の相手のターン終了まで、DPを-3000する相手のデジモンを1体選ぶ",
                "選擇1隻對方數碼寶貝，在下一個對方回合結束前，DP值-3000",
                "选择1只对方数码宝贝，直到下个对方的回合结束为止，DP-3000",
        ),
    }
    bt10_035("BT10-035") {
        SEC_MINUS_TARGET: PromptRef (
            "Choose 1 of your opponent's Digimon to give ＜Security Attack -1＞ until the end of their next turn",
                "次の相手のターン終了まで≪セキュリティアタック-1≫を与える相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝，給予《安全區攻擊-1》直到下一個對方回合結束",
                "选择 1 只对方数码宝贝，给予《安防攻击-1》直到下个对方的回合结束",
        ),
    }
    bt10_036("BT10-036") {
        MODE_PROMPT: PromptRef (
            "Choose which [When Digivolving] effect to activate",
                "発揮する【進化時】効果を選ぶ",
                "選擇要發揮的【進化時】效果",
                "选择要发动的【进化时】效果",
        ),
        RETURN_GATE: PromptRef (
            "Return 1 Option card with [Plug-In] in its name from your trash to your hand?",
                "自分のトラッシュから名称に「プラグイン」を含むオプションカード1枚を手札に戻す？",
                "將我方廢卡區 1 張名稱包含「外掛程式」的行動卡放回手牌？",
                "将我方的废弃区 1 张名称中包含“插件”的选项卡牌放回到手牌中？",
        ),
        RETURN_PICK: PromptRef (
            "Choose an Option card with [Plug-In] in its name in your trash to return to your hand",
                "手札に戻す自分のトラッシュの名称に「プラグイン」を含むオプションカードを1枚選ぶ",
                "選擇要放回手牌的我方廢卡區中名稱包含「外掛程式」的行動卡",
                "选择要放回到手牌中的我方废弃区中名称中包含“插件”的选项卡牌",
        ),
        DRAW_GATE: PromptRef (
            "Trash 1 Option card with [Plug-In] in its name in your hand to ＜Draw 2＞?",
                "自分の手札の名称に「プラグイン」を含むオプションカード1枚を破棄して≪2ドロー≫する？",
                "廢除我方手牌中 1 張名稱包含「外掛程式」的行動卡以抽 2 張卡片？",
                "丢弃我方的手牌中 1 张名称中包含“插件”的选项卡牌以抽 2 张卡牌？",
        ),
        DRAW_TRASH_PICK: PromptRef (
            "Choose an Option card with [Plug-In] in its name in your hand to trash",
                "破棄する自分の手札の名称に「プラグイン」を含むオプションカードを1枚選ぶ",
                "選擇要廢除的我方手牌中名稱包含「外掛程式」的行動卡",
                "选择要丢弃的我方手牌中名称中包含“插件”的选项卡牌",
        ),
        MODE_RETURN: PromptRef (
            "Return 1 Option card with [Plug-In] in its name from your trash to your hand",
                "自分のトラッシュから名称に「プラグイン」を含むオプションカード1枚を手札に戻す",
                "從我方廢卡區將1張名稱包含「外掛程式」的行動卡放回手牌",
                "将我方的废弃区1张名称中包含“插件”的选项卡牌放回到手牌中",
        ),
        MODE_DRAW: PromptRef (
            "Trash 1 Option card with [Plug-In] in its name from your hand to ＜Draw 2＞",
                "自分の手札の名称に「プラグイン」を含むオプションカード1枚を破棄して≪2ドロー≫",
                "廢除我方手牌中1張名稱包含「外掛程式」的行動卡，《2抽》",
                "丢弃我方的手牌中1张名称中包含“插件”的选项卡牌，《抽2张卡》",
        ),
    }
    bt10_038("BT10-038") {
        SEC_MINUS_TARGET: PromptRef (
            "Choose 1 of your opponent's Digimon to give ＜Security Attack -1＞ until the end of their next turn",
                "次の相手のターン終了まで≪セキュリティアタック-1≫を与える相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝，給予《安全區攻擊-1》直到下一個對方回合結束",
                "选择 1 只对方数码宝贝，给予《安防攻击-1》直到下个对方的回合结束",
        ),
    }
    bt10_039("BT10-039") {
        USE_GATE: PromptRef (
            "Use 1 Option card with [Plug-In] in its name from your hand without meeting its color requirements or paying its cost?",
                "自分の手札から名称に「プラグイン」を含むオプションカード1枚を、色条件を無視してコストを支払わずに使用する？",
                "從我方手牌中不需耗費消耗值使用 1 張名稱包含「外掛程式」的行動卡（無視顏色條件）？",
                "从我方的手牌中不支付费用使用 1 张名称中包含“插件”的选项卡牌（无视颜色条件）？",
        ),
        USE_PICK: PromptRef (
            "Choose an Option card with [Plug-In] in its name in your hand to use without paying the cost",
                "コストを支払わず使用する自分の手札の名称に「プラグイン」を含むオプションカードを1枚選ぶ",
                "選擇要不需耗費消耗值使用的我方手牌中名稱包含「外掛程式」的行動卡",
                "选择要不支付费用使用的我方手牌中名称中包含“插件”的选项卡牌",
        ),
    }
    bt10_040("BT10-040") {
        DEBUFF_TARGET: PromptRef (
            "Choose 1 of your opponent's Digimon to get -5000 DP for the turn",
                "ターン終了まで、DP-5000する相手のデジモンを1体選ぶ",
                "選擇1隻對方數碼寶貝，在這個回合，DP值-5000",
                "选择1只对方数码宝贝，本回合中，DP-5000",
        ),
    }
    bt10_041("BT10-041") {
        USE_GATE: PromptRef (
            "Use 1 [Plug-In] or yellow cost-5-or-less Option from your hand for free (it goes face down on security)?",
                "手札から名称に「プラグイン」を含むか、黄で使用コスト5以下のオプションカード1枚をコストを支払わず使用する？（セキュリティの上に裏向きで置く）",
                "從手牌不需耗費消耗值使用 1 張名稱包含「外掛程式」或黃色且消耗值 5 以下的行動卡？（使用後置於安全區上面背面朝上）",
                "从手牌不支付费用使用 1 张名称中包含“插件”或黄色且费用不高于 5的选项卡牌？（使用后置于安防区最上方正面朝下）",
        ),
        USE_PICK: PromptRef (
            "Choose an Option card in your hand to use without paying the cost",
                "コストを支払わず使用する手札のオプションカードを1枚選ぶ",
                "選擇要不需耗費消耗值使用的手牌行動卡",
                "选择要不支付费用使用的手牌选项卡牌",
        ),
        EVO_GATE: PromptRef (
            "Digivolve into a [Sakuyamon] in your hand for a cost of 1, ignoring requirements?",
                "手札の「サクヤモン」にコスト1で進化条件を無視して進化する？",
                "耗費 1 消耗值、無視進化條件，進化成手牌的「沙古牙獸」？",
                "支付 1 费用、无视进化条件，进化成手牌的“咲耶兽”？",
        ),
        EVO_PICK: PromptRef (
            "Choose a [Sakuyamon] card in your hand to digivolve into",
                "進化先の手札の「サクヤモン」カードを1枚選ぶ",
                "選擇要進化成的手牌「沙古牙獸」卡",
                "选择要进化成的手牌“咲耶兽”卡",
        ),
    }
    bt10_046("BT10-046") {
        GROUP_VEGETATION_OR_PLANT: HeadingRef (
            "card with [Vegetation] or [Plant] in one of its traits",
                "特徴に「植物型」を含むカード",
                "含有「植物型」特徵的卡片",
                "特征中包含“植物型”的卡牌",
        ),
        GROUP_FAIRY: HeadingRef (
            "card with [Fairy] in its traits",
                "特徴に「妖精型」を持つカード",
                "擁有「妖精型」特徵的卡片",
                "拥有“妖精型”特征的卡牌",
        ),
        VEG_PICK: PromptRef (
            "Choose 1 card with [Vegetation] or [Plant] in one of its traits among those revealed to add to your hand",
                "オープンしたカードから手札に加える特徴に「植物型」を含むカードを1枚選ぶ",
                "從翻開的卡片中選擇 1 張含有「植物型」特徵的卡片加入手牌",
                "从翻开的卡牌中选择1张特征中包含“植物型”的卡牌加入手牌",
        ),
        FAIRY_PICK: PromptRef (
            "Choose a [Fairy]-trait card among those revealed to add to your hand",
                "オープンしたカードから手札に加える特徴に「妖精型」を持つカードを1枚選ぶ",
                "從翻開的卡片中選擇1張擁有「妖精型」特徵的卡片加入手牌",
                "从翻开的卡牌中选择1张拥有“妖精型”特征的卡牌加入手牌",
        ),
    }
    bt10_048("BT10-048") {
        COST_GATE: PromptRef (
            "Suspend 1 of your green Digimon to play a Digimon card with [Vegetation], [Plant], or [Fairy] in one of its traits (3000 DP or less) from your hand without paying its play cost?",
                "緑の自分のデジモン1体をレストさせることで、自分の手札の特徴に「植物型」か「妖精型」を含むDP3000以下のデジモンカードを1枚コストを支払わず登場させる？",
                "使 1 隻我方綠色數碼寶貝休息，從我方手牌中不需耗費消耗值登場 1 張含有「植物型」或「妖精型」特徵、DP值3000以下的數碼寶貝卡？",
                "将 1 只我方绿色数码宝贝转换为休息状态，从我方手牌中不支付费用登场 1 张特征中包含“植物型”或“妖精型”、DP不高于3000的数码宝贝卡牌？",
        ),
        COST_PICK: PromptRef (
            "Choose 1 of your green Digimon to suspend",
                "レストさせる緑の自分のデジモンを1体選ぶ",
                "選擇要使其休息的 1 隻我方綠色數碼寶貝",
                "选择要转换为休息状态的 1 只我方绿色数码宝贝",
        ),
        PLAY_PICK: PromptRef (
            "Choose a Digimon card with [Vegetation], [Plant], or [Fairy] in one of its traits (3000 DP or less) in your hand to play without paying its play cost",
                "コストを支払わず登場させる、特徴に「植物型」か「妖精型」を含むDP3000以下の自分の手札のデジモンカードを1枚選ぶ",
                "選擇要不需耗費消耗值登場的我方手牌中含有「植物型」或「妖精型」特徵、DP值3000以下的數碼寶貝卡",
                "选择要不支付费用登场的我方手牌中特征中包含“植物型”或“妖精型”且DP不高于3000的数码宝贝卡牌",
        ),
    }
    bt10_052("BT10-052") {
        SUSPEND_GATE: PromptRef (
            "Suspend 1 of your Digimon to reduce this digivolution's cost by 2? (＜Digisorption -2＞)",
                "自分のデジモン1体をレストさせることで、この進化の支払う進化コスト-2にする？（≪吸収進化-2≫）",
                "使我方1隻數碼寶貝休息，並使需耗費的進化消耗值-2？（《吸收進化-2》）",
                "将我方1只数码宝贝转换为休息状态，并使需支付的进化费用-2？（《吸收进化-2》）",
        ),
        SUSPEND_PICK: PromptRef (
            "Choose 1 of your Digimon to suspend",
                "レストさせる自分のデジモンを1体選ぶ",
                "選擇要休息的 1 隻我方數碼寶貝",
                "选择要转换为休息状态的 1 只我方数码宝贝",
        ),
        SWITCH_GATE: PromptRef (
            "Switch the target of the attack to 1 of your suspended Digimon?",
                "アタックの対象をレスト状態の自分のデジモン1体に変更する？",
                "將攻擊對象變為我方1隻休息狀態的數碼寶貝？",
                "将攻击对象变更为我方1只处于休息状态的数码宝贝？",
        ),
        SWITCH_PICK: PromptRef (
            "Choose 1 of your suspended Digimon to become the new target of the attack",
                "アタックの新しい対象にする、レスト状態の自分のデジモンを1体選ぶ",
                "選擇我方1隻休息狀態的數碼寶貝作為新的攻擊對象",
                "选择我方1只处于休息状态的数码宝贝作为新的攻击对象",
        ),
    }
    bt10_053("BT10-053") {
        MAIN_GATE: PromptRef (
            "Suspend 1 of your green Digimon to play 1 [Vegetation]/[Plant]/[Fairy] Digimon (DP ≤3000) from your hand for free?",
                "緑の自分のデジモンを1体レストさせて、手札からDP3000以下の特徴に「植物型」か「妖精型」を含むデジモンを1体コストを支払わず登場させる？",
                "使我方 1 隻綠色數碼寶貝休息，從手牌不需耗費消耗值登場 1 隻 DP值3000 以下、含有「植物型」或「妖精型」特徵的數碼寶貝？",
                "将我方 1 只绿色数码宝贝转换为休息状态，从手牌不支付费用登场 1 只 DP不高于3000、特征中包含“植物型”或“妖精型”的数码宝贝？",
        ),
        SUSPEND_PICK: PromptRef (
            "Choose 1 of your green Digimon to suspend",
                "レストさせる緑の自分のデジモンを1体選ぶ",
                "選擇要使其休息的 1 隻我方綠色數碼寶貝",
                "选择要转换为休息状态的 1 只我方绿色数码宝贝",
        ),
        PLAY_PICK: PromptRef (
            "Choose the Digimon to play for free",
                "コストを支払わず登場させるデジモンを選ぶ",
                "選擇要不需耗費消耗值登場的數碼寶貝",
                "选择要不支付费用登场的数码宝贝",
        ),
    }
    bt10_054("BT10-054") {
        SUSPEND_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to suspend",
                "レストさせる相手のデジモンを1体選ぶ",
                "選擇要使其休息的 1 隻對方數碼寶貝",
                "选择要转换为休息状态的 1 只对方数码宝贝",
        ),
    }
    bt10_056("BT10-056") {
        SUSPEND_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to suspend (it won't unsuspend during your opponent's next unsuspend phase)",
                "レストさせる相手のデジモンを1体選ぶ（次の相手のアクティブフェイズでアクティブにならない）",
                "選擇要使其休息的 1 隻對方數碼寶貝（下一個對方活動階段無法為活動狀態）",
                "选择要转换为休息状态的 1 只对方数码宝贝（下个对方的激活阶段无法转换为活跃状态）",
        ),
        GRANTED_RETURN_PICK: PromptRef (
            "Choose 1 Digimon card with 3000 DP or less in your trash to return to your hand",
                "手札に戻す、トラッシュのDP3000以下のデジモンカードを1枚選ぶ",
                "選擇 1 張廢卡區 DP值3000 以下的數碼寶貝卡放回手牌",
                "选择 1 张废弃区 DP不高于3000的数码宝贝卡牌放回手牌",
        ),
    }
    bt10_057("BT10-057") {
        SUSPEND_PICK: PromptRef (
            "Choose 1 of your Digimon to suspend",
                "レストさせる自分のデジモンを1体選ぶ",
                "選擇要休息的 1 隻我方數碼寶貝",
                "选择要转换为休息状态的 1 只我方数码宝贝",
        ),
    }
    bt10_058("BT10-058") {
        GROUP_MONITAMON_ADD: HeadingRef (
            "cards that are either black with [Knightmon] or [DeadlyAxemon] in their names or with [Twilight] in their traits",
                "名称に「ナイトモン」か「デッドリーアックスモン」を含む黒のカードか特徴に「トワイライト」を持つカード",
                "名稱包含「騎士獸」或「致命巨斧獸」的黑色卡片或擁有「Twilight」特徵的卡片",
                "名称中包含“骑士兽”或“致命巨斧兽”的黑色卡牌或拥有“黑军”特征的卡牌",
        ),
        REVEAL_PROMPT: PromptRef (
            "Add 2 revealed cards that are either black with [Knightmon] or [DeadlyAxemon] in their names or with [Twilight] in their traits to your hand",
                "オープンしたカードから、名称に「ナイトモン」か「デッドリーアックスモン」を含む黒のカードか特徴に「トワイライト」を持つカード2枚を手札に加える",
                "從翻開的卡片中將2張名稱包含「騎士獸」或「致命巨斧獸」的黑色卡片或擁有「Twilight」特徵的卡片加入手牌",
                "从翻开的卡牌中将2张名称中包含“骑士兽”或“致命巨斧兽”的黑色卡牌或拥有“黑军”特征的卡牌加入手牌",
        ),
    }
    bt10_059("BT10-059") {
        DEDIGI_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to ＜De-Digivolve 1＞",
                "≪退化1≫する相手のデジモンを1体選ぶ",
                "選擇要進行《退化1》的 1 隻對方數碼寶貝",
                "选择要进行《退化1》的 1 只对方数码宝贝",
        ),
        REVEAL_PICK: PromptRef (
            "Add 1 revealed [Legend-Arms] or [Xros Heart] trait card to your hand",
                "オープンしたカードから、特徴に“Legend-Arms”か「クロスハート」を持つカードを1枚手札に加える",
                "從翻開的卡片中選擇 1 張擁有“Legend-Arms”或“Xros Heart”特徵的卡片加入手牌",
                "从翻开的卡牌中选择 1 张拥有“Legend-Arms”或“Xros Heart”特征的卡牌加入手牌",
        ),
    }
    bt10_061("BT10-061") {
        ADD_PICK: PromptRef (
            "Add 1 revealed card with [Knightmon] in its name, [DeadlyAxemon], or [Nene Amano] to your hand",
                "オープンしたカードから、名称に「ナイトモン」を含むカードか「デッドリーアックスモン」か「天野ネネ」を1枚手札に加える",
                "從翻開的卡片中選擇 1 張名稱包含「騎士獸」的卡片或「致命巨斧獸」或「天野寧寧」加入手牌",
                "从翻开的卡牌中选择1张名称中包含“骑士兽”的卡牌或“致命巨斧兽”或“天野音音”加入手牌",
        ),
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with a play cost of 4 or less to delete",
                "消滅させる、登場コスト4以下の相手のデジモンを1体選ぶ",
                "選擇要消滅的1隻登場消耗值4以下的對方數碼寶貝",
                "选择要消灭的1只登场费用不高于4的对方数码宝贝",
        ),
    }
    bt10_066("BT10-066") {
        DEDIGI_PICK: PromptRef (
            "Choose an opponent's Digimon to ＜De-Digivolve 1＞",
                "≪退化1≫する相手のデジモンを1体選ぶ",
                "選擇要進行《退化1》的對方數碼寶貝",
                "选择要进行《退化1》的对方数码宝贝",
        ),
        DELETE_PICK: PromptRef (
            "Choose an opponent's Digimon with play cost 5 or less to delete",
                "消滅させる登場コスト5以下の相手のデジモンを1体選ぶ",
                "選擇要消滅的、登場消耗值5以下的對方數碼寶貝",
                "选择要消灭的、登场费用不高于5的对方数码宝贝",
        ),
        RETURN_GATE: PromptRef (
            "Return 1 level 4 or lower black Digimon card from this Digimon's digivolution cards to its owner's hand (then you may play a [SkullKnightmon]/[DeadlyAxemon] from this Digimon's digivolution cards without paying its play cost)?",
                "このデジモンの進化元の黒のLv.4以下のデジモンカードを1枚手札に戻す（その後、このデジモンの進化元から「スカルナイトモン」/「デッドリーアックスモン」をコストを支払わずに登場させてよい）？",
                "將此數碼寶貝進化元中 1 張黑色Lv.4以下的數碼寶貝卡放回手牌（之後可從此數碼寶貝進化元中不需耗費消耗值登場「骷髏騎士獸」/「致命巨斧獸」）？",
                "将此数码宝贝进化源中 1 张等级不高于Lv.4的黑色数码宝贝卡牌放回到手牌中（之后可从此数码宝贝进化源中不支付费用登场“骷髅骑士兽”/“致命巨斧兽”）？",
        ),
        RETURN_CARD_PICK: PromptRef (
            "Choose the level 4 or lower black Digimon card in this Digimon's digivolution cards to return to its owner's hand",
                "手札に戻す、このデジモンの進化元の黒のLv.4以下のデジモンカードを1枚選ぶ",
                "選擇要放回手牌的此數碼寶貝進化元中黑色Lv.4以下的數碼寶貝卡",
                "选择要放回到手牌中的此数码宝贝进化源中等级不高于Lv.4的黑色数码宝贝卡牌",
        ),
        PLAY_CARD_PICK: PromptRef (
            "Choose the [SkullKnightmon]/[DeadlyAxemon] digivolution card to play without paying its play cost",
                "コストを支払わずに登場させる、このデジモンの進化元の「スカルナイトモン」/「デッドリーアックスモン」を1枚選ぶ",
                "選擇要不需耗費消耗值登場的此數碼寶貝進化元中的「骷髏騎士獸」/「致命巨斧獸」",
                "选择要不支付费用登场的此数码宝贝进化源中的“骷髅骑士兽”/“致命巨斧兽”",
        ),
    }
    bt10_067("BT10-067") {
        RETURN_GATE: PromptRef (
            "Return 1 card with [Justimon] in its name other than [Justimon: Critical Arm] from this Digimon's digivolution cards to delete an opponent's Digimon with a play cost of 9 or less?",
                "このデジモンの進化元から、「ジャスティモン:クリティカルアーム」以外の名称に「ジャスティモン」を含むカード1枚を手札に戻して、登場コスト9以下の相手のデジモンを消滅させる？",
                "將此數碼寶貝進化元中1張「裁決獸:致命臂」以外名稱包含「裁決獸」的卡片放回手牌，並消滅對方1隻登場消耗值9以下的數碼寶貝？",
                "将此数码宝贝进化源中“正义兽：临界武装”以外的1张名称中包含“正义兽”的卡牌放回到手牌中，并消灭对方1只登场费用不高于9的数码宝贝？",
        ),
        RETURN_CARD_PICK: PromptRef (
            "Choose 1 card with [Justimon] in its name other than [Justimon: Critical Arm] from this Digimon's digivolution cards to return to your hand",
                "手札に戻す、このデジモンの進化元にある「ジャスティモン:クリティカルアーム」以外の名称に「ジャスティモン」を含むカードを1枚選ぶ",
                "選擇此數碼寶貝進化元中1張「裁決獸:致命臂」以外名稱包含「裁決獸」的卡片放回手牌",
                "选择此数码宝贝进化源中“正义兽：临界武装”以外的1张名称中包含“正义兽”的卡牌放回到手牌中",
        ),
        DELETE_PICK: PromptRef (
            "Choose an opponent's Digimon with play cost 9 or less to delete",
                "消滅させる登場コスト9以下の相手のデジモンを1体選ぶ",
                "選擇要消滅的1隻登場消耗值9以下的對方數碼寶貝",
                "选择要消灭的1只登场费用不高于9的对方数码宝贝",
        ),
        DIGIVOLVE_GATE: PromptRef (
            "Digivolve into a Digimon card with [Justimon] in its name other than [Justimon: Critical Arm] in your hand for cost 2, ignoring requirements?",
                "手札の「ジャスティモン:クリティカルアーム」以外の名称に「ジャスティモン」を含むデジモンカードに、進化条件を無視して2コスト支払って進化する？",
                "無視進化條件耗費2消耗值，進化為手牌中「裁決獸:致命臂」以外名稱包含「裁決獸」的數碼寶貝卡？",
                "无视进化条件支付2费用，进化成手牌中“正义兽：临界武装”以外名称中包含“正义兽”的数码宝贝卡牌？",
        ),
        DIGIVOLVE_PICK: PromptRef (
            "Choose a Digimon card with [Justimon] in its name other than [Justimon: Critical Arm] in your hand to digivolve into",
                "進化先となる、手札の「ジャスティモン:クリティカルアーム」以外の名称に「ジャスティモン」を含むデジモンカードを選ぶ",
                "選擇要進化為的手牌中「裁決獸:致命臂」以外名稱包含「裁決獸」的數碼寶貝卡",
                "选择要进化成的手牌中“正义兽：临界武装”以外名称中包含“正义兽”的数码宝贝卡牌",
        ),
    }
    bt10_069("BT10-069") {
        RETURN_PICK: PromptRef (
            "Choose a black or purple Digimon card other than [DarkKnightmon (X Antibody)] in your trash to return to your hand",
                "手札に戻す、自分のトラッシュの「ダークナイトモンX抗体」以外の黒か紫のデジモンカードを1枚選ぶ",
                "選擇要放回手牌的我方廢卡區中「黑暗騎士獸X抗體」以外的黑色或紫色數碼寶貝卡",
                "选择要放回到手牌中的我方废弃区中“黑暗骑士兽X抗体”以外的黑色或紫色数码宝贝卡牌",
        ),
        DELETE_TAMER_PICK: PromptRef (
            "Choose 1 Tamer to delete",
                "消滅させるテイマーを1体選ぶ",
                "選擇要消滅的 1 隻馴獸師",
                "选择要消灭的 1 张驯兽师",
        ),
        PLAY_DK_GATE: PromptRef (
            "Play 1 [DarkKnightmon] from your trash without paying its cost?",
                "自分のトラッシュから「ダークナイトモン」を1枚コストを支払わず登場させる？",
                "從我方廢卡區不需耗費消耗值登場 1 張「黑暗騎士獸」？",
                "从我方的废弃区不支付费用登场 1 张“黑暗骑士兽”？",
        ),
    }
    bt10_070("BT10-070") {
        TRASH_GATE: PromptRef (
            "Trash 1 of this Digimon's digivolution cards to delete an opponent's level 4 or lower Digimon?",
                "このデジモンの進化元を1枚破棄して、相手のLv.4以下のデジモンを1体消滅させる？",
                "廢除此數碼寶貝的1張進化元卡，並消滅對方1隻Lv.4以下的數碼寶貝？",
                "丢弃此数码宝贝的1张进化源，并消灭对方1只等级不高于Lv.4的数码宝贝？",
        ),
        DELETE_PICK: PromptRef (
            "Choose an opponent's level 4 or lower Digimon to delete",
                "消滅させる相手のLv.4以下のデジモンを1体選ぶ",
                "選擇要消滅的1隻對方Lv.4以下的數碼寶貝",
                "选择要消灭的1只对方等级不高于Lv.4的数码宝贝",
        ),
    }
    bt10_072("BT10-072") {
        PLACE_GATE: PromptRef (
            "Place 1 purple Digimon card from your hand under one of your Tamers to draw 1?",
                "自分の手札の紫のデジモンカードを1枚自分のテイマーの下に置いてカードを1枚引く？",
                "將我方手牌中 1 張紫色數碼寶貝卡放置在我方馴獸師下面以抽 1 張卡片？",
                "将我方的手牌中 1 张紫色数码宝贝卡牌置于我方驯兽师的下方以抽 1 张卡牌？",
        ),
        CARD_PICK: PromptRef (
            "Choose a purple Digimon card in your hand to place under one of your Tamers",
                "自分のテイマーの下に置く自分の手札の紫のデジモンカードを1枚選ぶ",
                "選擇我方手牌中 1 張紫色數碼寶貝卡放置在我方馴獸師下面",
                "选择我方手牌中 1 张紫色数码宝贝卡牌置于我方驯兽师的下方",
        ),
        TAMER_PICK: PromptRef (
            "Choose 1 of your Tamers to place the card under",
                "カードを下に置く自分のテイマーを1体選ぶ",
                "選擇要將卡片放置在其下面的我方馴獸師",
                "选择要将卡牌置于其下方的我方驯兽师",
        ),
    }
    bt10_073("BT10-073") {
        GROUP_BAGRA_ARMY_DIGIMON: HeadingRef (
            "Digimon card with [Bagra Army] in one of its traits",
                "特徴に「バグラ軍」を含むデジモンカード",
                "含有「巴古拉軍」特徵的數碼寶貝卡",
                "特征中包含“巴格拉军”的数码宝贝卡牌",
        ),
        GROUP_YUU_AMANO: HeadingRef (
            "[Yuu Amano]", "「天野ユウ」", "「天野悠」", "“天野悠”",
        ),
        BAGRA_PICK: PromptRef (
            "Add 1 revealed Digimon card with [Bagra Army] in one of its traits to your hand",
                "オープンしたカードから、特徴に「バグラ軍」を含むデジモンカードを1枚手札に加える",
                "從翻開的卡片中選擇1張含有「巴古拉軍」特徵的數碼寶貝卡加入手牌",
                "从翻开的卡牌中选择1张特征中包含“巴格拉军”的数码宝贝卡牌加入手牌",
        ),
        YUU_PICK: PromptRef (
            "Add 1 revealed [Yuu Amano] to your hand",
                "オープンしたカードから[天野ユウ]を1枚手札に加える",
                "從翻開的卡片中選擇 1 張「天野悠」加入手牌",
                "从翻开的卡牌中选择1张“天野悠”加入手牌",
        ),
    }
    bt10_075("BT10-075") {
        PLAY_YUU_GATE: PromptRef (
            "Play 1 [Yuu Amano] from your hand without paying its cost?",
                "自分の手札から「天野ユウ」を1枚コストを支払わず登場させる？",
                "從我方手牌中不需耗費消耗值登場 1 張「天野悠」？",
                "从我方的手牌中不支付费用登场 1 张“天野悠”？",
        ),
    }
    bt10_076("BT10-076") {
        TRASH_GATE: PromptRef (
            "Trash 1 of this Digimon's digivolution cards to gain 1 memory?",
                "このデジモンの進化元を1枚破棄してメモリー+1？",
                "廢除此數碼寶貝的 1 張進化元，記憶體+1？",
                "丢弃此数码宝贝的 1 张进化源，并使内存值+1？",
        ),
    }
    bt10_077("BT10-077") {
        TRASH_GATE: PromptRef (
            "Trash 1 of this Digimon's digivolution cards to make your opponent trash hand cards equal to the number added to their hand by the effect?",
                "このデジモンの進化元を1枚破棄して、相手に効果で手札が増えた枚数と同じだけ手札を破棄させる？",
                "廢除此數碼寶貝的 1 張進化元，使對方廢除與該效果增加手牌張數相同數量的手牌？",
                "丢弃此数码宝贝的 1 张进化源，使对方丢弃与通过该效果增加手牌张数相同数量的手牌？",
        ),
        OPP_TRASH_PICK: PromptRef (
            "Choose cards in your hand to trash equal to the number just added to your hand by an effect",
                "効果で手札が増えた枚数と同じだけ手札を選んで破棄する",
                "選擇與本次因效果增加手牌張數相同數量的手牌廢除",
                "选择与本次因效果增加手牌张数相同数量的手牌丢弃",
        ),
    }
    bt10_078("BT10-078") {
        PLAY_GAMMAMON_GATE: PromptRef (
            "Play 1 [Gammamon] from your trash suspended without paying its cost?",
                "自分のトラッシュから「ガンマモン」を1枚コストを支払わずにレスト状態で登場させる？",
                "從我方廢卡區中以休息狀態不需耗費消耗值登場 1 張「伽馬獸」？",
                "从我方的废弃区中不支付费用以休息状态登场 1 张“伽马兽”？",
        ),
        PLAY_GAMMAMON_PICK: PromptRef (
            "Choose the [Gammamon] in your trash to play suspended",
                "コストを支払わずにレスト状態で登場させる、自分のトラッシュの「ガンマモン」を1枚選ぶ",
                "選擇要不需耗費消耗值以休息狀態登場的我方廢卡區中的「伽馬獸」",
                "选择要不支付费用以休息状态登场的我方废弃区中的“伽马兽”",
        ),
    }
    bt10_080("BT10-080") {
        DIGIVOLVE_GATE: PromptRef (
            "Digivolve 1 of your Digimon into a purple [Undead] or [Dark Animal] Digimon from your trash for its digivolution cost?",
                "自分のデジモン1体を、トラッシュの特徴に「アンデッド型」か「魔獣型」を持つ紫のデジモンカードに進化コストを支払って進化させる？",
                "讓我方 1 隻數碼寶貝耗費進化消耗值，進化成廢卡區中擁有「不死型」或「魔獸型」特徵的紫色數碼寶貝？",
                "让我方 1 只数码宝贝支付进化费用，进化成废弃区中拥有“不死型”或“魔兽型”特征的紫色数码宝贝？",
        ),
        SOURCE_PICK: PromptRef (
            "Choose 1 of your Digimon to digivolve",
                "進化させる自分のデジモンを1体選ぶ",
                "選擇要進化的 1 隻我方數碼寶貝",
                "选择要进化的 1 只我方数码宝贝",
        ),
        TARGET_PICK: PromptRef (
            "Choose a purple [Undead] or [Dark Animal] Digimon from your trash to digivolve into",
                "進化先の特徴に「アンデッド型」か「魔獣型」を持つ紫のデジモンカードをトラッシュから選ぶ",
                "從廢卡區選擇要進化成的紫色數碼寶貝卡，須擁有「不死型」或「魔獸型」特徵",
                "从废弃区选择要进化成的紫色数码宝贝卡牌，须拥有“不死型”或“魔兽型”特征",
        ),
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to delete",
                "消滅させる相手のデジモンを1体選ぶ",
                "選擇要消滅的 1 隻對方數碼寶貝",
                "选择要消灭的 1 只对方数码宝贝",
        ),
    }
    bt10_081("BT10-081") {
        MILL_PROMPT: PromptRef (
            "Trash how many cards from the top of your deck (up to 3)?",
                "自分のデッキの上から破棄する枚数を選ぶ（最大3枚）",
                "從我方卡組最上面廢除幾張卡片（至多 3 張）？",
                "从我方卡组最上方丢弃几张卡牌（最多 3 张）？",
        ),
        BEELZE_GATE: PromptRef (
            "Play 1 [Beelzemon] from your trash without paying its play cost?",
                "自分のトラッシュから「ベルゼブモン」を1枚コストを支払わずに登場させる？",
                "從我方廢卡區中不需耗費消耗值登場 1 張「墮天地獄獸」？",
                "从我方的废弃区中不支付费用登场 1 张“别西卜兽”？",
        ),
    }
    bt10_082("BT10-082") {
        MILL_GATE: PromptRef (
            "Trash the top 3 cards of your deck?",
                "デッキの上から3枚破棄する？",
                "從我方卡組最上面廢除3張卡片？",
                "丢弃我方卡组最上方的3张卡牌？",
        ),
        DELETE_PROMPT: PromptRef (
            "Choose your opponent's level 4 or lower Digimon to delete",
                "消滅させる相手のLv.4以下のデジモンを1体選ぶ",
                "選擇要消滅的對方1隻Lv.4以下的數碼寶貝",
                "选择要消灭的对方1只等级不高于Lv.4的数码宝贝",
        ),
    }
    bt10_083("BT10-083") {
        ON_OPP_PLAY_GATE: PromptRef (
            "Play 1 purple level 4 or lower Digimon from your trash without paying its play cost?",
                "トラッシュから紫のLv.4以下のデジモンを1枚コストを支払わずに登場させる？",
                "從廢卡區不需耗費消耗值登場 1 隻紫色Lv.4 以下的數碼寶貝？",
                "从废弃区不支付费用登场 1 只紫色等级不高于 Lv.4 的数码宝贝？",
        ),
        ON_OPP_PLAY_PICK: PromptRef (
            "Choose a purple level 4 or lower Digimon in your trash to play for free",
                "コストを支払わず登場させる紫のLv.4以下のデジモンをトラッシュから選ぶ",
                "選擇 1 隻廢卡區的紫色Lv.4 以下數碼寶貝不需耗費消耗值登場",
                "选择 1 只废弃区的紫色等级不高于 Lv.4 的数码宝贝不支付费用登场",
        ),
        ON_DEL_GATE: PromptRef (
            "Play 1 purple level 5 or lower Digimon or 1 [Mervamon] from your trash without paying its play cost?",
                "トラッシュから紫のLv.5以下のデジモンか[メルヴァモン]を1枚コストを支払わずに登場させる？",
                "從廢卡區不需耗費消耗值登場 1 隻紫色Lv.5 以下的數碼寶貝或「梅爾瓦獸」？",
                "从废弃区不支付费用登场 1 只紫色等级不高于 Lv.5 的数码宝贝或“梅尔瓦兽”？",
        ),
    }
    bt10_084("BT10-084") {
        PLAY_GATE: PromptRef (
            "Play level 4 or lower Digimon cards with [Bagra Army] in their traits from your trash without paying their play costs?",
                "自分のトラッシュから、特徴に「バグラ軍」を持つLv.4以下のデジモンカードをコストを支払わずに登場させる？",
                "要從我方廢卡區中，讓擁有「巴古拉軍」特徵Lv.4以下的數碼寶貝卡不需耗費消耗值登場嗎？",
                "要从我方的废弃区中，不支付费用登场拥有“巴格拉军”特征且等级不高于Lv.4的数码宝贝卡牌吗？",
        ),
        PLAY_PROMPT: PromptRef (
            "Choose the level 4 or lower Digimon cards with [Bagra Army] in their traits in your trash to play without paying their play costs",
                "コストを支払わずに登場させる自分のトラッシュの特徴に「バグラ軍」を持つLv.4以下のデジモンカードを選ぶ",
                "選擇要不需耗費消耗值登場的我方廢卡區中擁有「巴古拉軍」特徵Lv.4以下的數碼寶貝卡",
                "选择要不支付费用登场的我方的废弃区中拥有“巴格拉军”特征且等级不高于Lv.4的数码宝贝卡牌",
        ),
        REDIRECT_GATE: PromptRef (
            "Trash this Digimon's digivolution cards instead of your other Digimon's?",
                "代わりにこのデジモンの進化元を破棄する？",
                "改為廢除此數碼寶貝的進化元？",
                "改为丢弃此数码宝贝的进化源？",
        ),
        CHOOSE_PROMPT: PromptRef (
            "Choose this Digimon's digivolution cards to trash instead",
                "代わりに破棄するこのデジモンの進化元を選ぶ",
                "選擇改為廢除的此數碼寶貝進化元",
                "选择改为丢弃的此数码宝贝进化源",
        ),
    }
    bt10_085("BT10-085") {
        DV_GATE: PromptRef (
            "Digivolve 1 of your Digimon into a Digimon card with [Royal Knight] in its traits in your hand for its digivolution cost?",
                "自分のデジモン1体を手札の特徴に「ロイヤルナイツ」を持つデジモンカードに進化コストを支払って進化させる？",
                "耗費進化消耗值，將我方1隻數碼寶貝進化成手牌中擁有「皇家騎士」特徵的數碼寶貝卡？",
                "支付进化费用，将我方1只数码宝贝进化成手牌中拥有“皇家骑士”特征的数码宝贝卡牌？",
        ),
        DV_SOURCE: PromptRef (
            "Choose the Digimon to digivolve",
                "進化させるデジモンを選ぶ",
                "選擇要進化的數碼寶貝",
                "选择要进化的数码宝贝",
        ),
        DV_TARGET: PromptRef (
            "Choose a Digimon card with [Royal Knight] in its traits in your hand to digivolve into",
                "進化先となる、手札の特徴に「ロイヤルナイツ」を持つデジモンカードを選ぶ",
                "選擇要進化成的手牌中擁有「皇家騎士」特徵的數碼寶貝卡",
                "选择要进化成的手牌中拥有“皇家骑士”特征的数码宝贝卡牌",
        ),
    }
    bt10_086("BT10-086") {
        SEC_COST_GATE: PromptRef (
            "Place 1 [X Antibody] or level 6 card from this Digimon's digivolution cards on the bottom of your deck to reveal and trash 1 of your opponent's security cards?",
                "このデジモンの進化元から[X抗体]かLv.6のカードを1枚デッキの下に戻して、相手のセキュリティをオープンし1枚破棄する？",
                "從此數碼寶貝的進化元將 1 張「X抗體」或Lv.6 的卡片放回卡組下面，翻開對方安全區並廢除其中 1 張？",
                "从此数码宝贝的进化源将 1 张“X抗体”或Lv.6 的卡牌放回卡组最下方，翻开对方安防区并丢弃其中 1 张？",
        ),
        SEC_COST_PICK: PromptRef (
            "Choose an [X Antibody] or level 6 digivolution card to place on the bottom of your deck",
                "デッキの下に戻す[X抗体]かLv.6の進化元を1枚選ぶ",
                "選擇 1 張要放回卡組下面的「X抗體」或Lv.6 進化元",
                "选择 1 张要放回卡组最下方的“X抗体”或Lv.6 进化源",
        ),
    }
    bt10_087("BT10-087") {
        GROUP_XROS_HEART_TO_HAND: HeadingRef (
            "card with [Xros Heart] in its traits",
                "特徴に「クロスハート」を持つカード",
                "擁有「Xros Heart」特徵的卡片",
                "拥有“Xros Heart”特征的卡牌",
        ),
        GROUP_XROS_HEART_UNDER_TAMER: HeadingRef (
            "Digimon card with [Xros Heart] in its traits",
                "特徴に「クロスハート」を持つデジモンカード",
                "擁有「Xros Heart」特徵的數碼寶貝卡",
                "拥有“Xros Heart”特征的数码宝贝卡牌",
        ),
        ADD_PROMPT: PromptRef (
            "Add 1 revealed card with [Xros Heart] in its traits to your hand",
                "オープンしたカードから特徴に[クロスハート]を持つカードを1枚手札に加える",
                "從翻開的卡片中將 1 張擁有「Xros Heart」特徵的卡片加入手牌",
                "从翻开的卡牌中将 1 张拥有“Xros Heart”特征的卡牌加入手牌",
        ),
        UNDER_PROMPT: PromptRef (
            "Place 1 revealed Digimon card with [Xros Heart] in its traits face up under this Tamer",
                "オープンしたカードから特徴に「クロスハート」を持つデジモンカード1枚をこのテイマーの下に置く",
                "從翻開的卡片中將 1 張擁有「Xros Heart」特徵的數碼寶貝卡放置在此馴獸師下面",
                "从翻开的卡牌中将 1 张拥有“Xros Heart”特征的数码宝贝卡牌置于此驯兽师的下方",
        ),
        XROS_GATE: PromptRef (
            "Suspend this Tamer to allow cards from under your Tamers for this DigiXros?",
                "このテイマーをレストさせ、このデジクロスに自分のテイマーの下のカードを使用する？",
                "使此馴獸師休息，允許此次數碼合體使用我方馴獸師下面的卡片？",
                "将此驯兽师转换为休息状态，允许此次数码合体使用我方驯兽师下方的卡牌？",
        ),
    }
    bt10_088("BT10-088") {
        XROS_GATE: PromptRef (
            "Suspend this Tamer to allow cards from under your Tamers for this DigiXros?",
                "このテイマーをレストさせ、このデジクロスに自分のテイマーの下のカードを使用する？",
                "使此馴獸師休息，允許此次數碼合體使用我方馴獸師下面的卡片？",
                "将此驯兽师转换为休息状态，允许此次数码合体使用我方驯兽师下方的卡牌？",
        ),
    }
    bt10_089("BT10-089") {
        DORULU_GATE: PromptRef (
            "Play 1 [Dorulumon] from your hand or from under one of your Tamers without paying its memory cost?",
                "手札か自分のテイマーの下から[ドルルモン]を1枚コストを支払わずに登場させる？",
                "從手牌或我方馴獸師下面不需耗費消耗值登場 1 隻「多路路獸」？",
                "从手牌或我方驯兽师下方不支付费用登场 1 只“多鲁路兽”？",
        ),
        DORULU_PICK: PromptRef (
            "Choose the [Dorulumon] (from your hand or under one of your Tamers) to play for free",
                "コストを支払わず登場させる[ドルルモン]（手札か自分のテイマーの下）を1枚選ぶ",
                "選擇要不需耗費消耗值登場的「多路路獸」（手牌或我方馴獸師下面）",
                "选择要不支付费用登场的“多鲁路兽”（手牌或我方驯兽师下方）",
        ),
        DRAW_GATE: PromptRef (
            "Suspend this Tamer to draw 1?",
                "このテイマーをレストさせることで、1枚ドローする？",
                "使此馴獸師休息以抽 1 張卡？",
                "将此驯兽师转换为休息状态以抽 1 张卡？",
        ),
    }
    bt10_090("BT10-090") {
        BALLISTA_GATE: PromptRef (
            "Play 1 [Ballistamon] from your hand or from under one of your Tamers without paying its memory cost?",
                "自分の手札か自分のテイマーの下から「バリスタモン」を1枚コストを支払わずに登場させる？",
                "從我方手牌中或我方馴獸師下面不需耗費消耗值登場 1 張「弩機獸」？",
                "从我方手牌中或我方驯兽师的下方不支付费用登场 1 张“弩炮兽”？",
        ),
        BALLISTA_PICK: PromptRef (
            "Choose the [Ballistamon] (from your hand or under one of your Tamers) to play without paying its play cost",
                "コストを支払わず登場させる「バリスタモン」（自分の手札か自分のテイマーの下）を1枚選ぶ",
                "選擇要不需耗費消耗值登場的「弩機獸」（我方手牌中或我方馴獸師下面）",
                "选择要不支付费用登场的“弩炮兽”（我方手牌中或我方驯兽师的下方）",
        ),
        MEMORY_GATE: PromptRef (
            "Suspend this Tamer to gain 1 memory?",
                "このテイマーをレストさせることで、メモリー+1？",
                "使此馴獸師休息，記憶體+1？",
                "将此驯兽师转换为休息状态，内存值+1？",
        ),
    }
    bt10_091("BT10-091") {
        SUSPEND_GATE: PromptRef (
            "Suspend this Tamer to suspend an opponent's Digimon with 5000 DP or less?",
                "このテイマーをレストさせることで、DP5000以下の相手のデジモンを1体レストさせる？",
                "使此馴獸師休息，使1隻DP值5000以下的對方數碼寶貝休息？",
                "将此驯兽师转换为休息状态，将1只DP不高于5000的对方数码宝贝转换为休息状态？",
        ),
        SUSPEND_TARGET: PromptRef (
            "Choose an opponent's Digimon with 5000 DP or less to suspend",
                "レストさせる相手のDP5000以下のデジモンを1体選ぶ",
                "選擇要使其休息的對方1隻DP值5000以下的數碼寶貝",
                "选择要转换为休息状态的对方1只DP不高于5000的数码宝贝",
        ),
    }
    bt10_092("BT10-092") {
        ADD_PROMPT: PromptRef (
            "Add 1 revealed [Knightmon]/[DeadlyAxemon]-name or [Twilight]-trait card to your hand",
                "オープンしたカードから名称に[ナイトモン]/[デッドリーアックスモン]を含むか特徴に[トワイライト]を持つカードを1枚手札に加える",
                "從翻開的卡片中將 1 張名稱包含「騎士獸」/「致命巨斧獸」或擁有「Twilight」特徵的卡片加入手牌",
                "从翻开的卡牌中将 1 张名称中包含“骑士兽”/“致命巨斧兽”或拥有“黑军”特征的卡牌加入手牌",
        ),
    }
    bt10_093("BT10-093") {
        STAGE_PROMPT: PromptRef (
            "Place up to 3 purple Digimon cards from under your Tamers in the played Digimon card's digivolution cards (reduce its play cost by 2 each)",
                "登場するデジモンの進化元として、自分のテイマーの下から紫のデジモンカードを3枚まで置く（1枚につき登場コスト-2）",
                "從我方馴獸師下面將至多 3 張紫色數碼寶貝卡放置在登場數碼寶貝卡的進化元（每張使耗費登場消耗值-2）",
                "从我方驯兽师下方将最多 3 张紫色数码宝贝卡牌置于登场数码宝贝卡牌的进化源中（每张使需支付的登场费用-2）",
        ),
    }
    bt10_094("BT10-094") {
        BUFF_PROMPT: PromptRef (
            "Choose 1 of your Digimon to give +2000 DP for the turn",
                "このターンの間、DPを+2000する自分のデジモンを1体選ぶ",
                "選擇我方1隻數碼寶貝，在這個回合，DP值+2000",
                "选择我方1只数码宝贝，本回合中，DP+2000",
        ),
        PLACE_GATE: PromptRef (
            "Place 1 Digimon card with [Gammamon] in its name from your hand under 1 of your Digimon as its bottom digivolution card to ＜Draw 1＞?",
                "自分の手札から名称に「ガンマモン」を含むデジモンカード1枚を自分のデジモン1体の進化元の下に置いて、≪1ドロー≫する？",
                "從我方手牌中，將1張名稱包含「伽馬獸」的數碼寶貝卡放置在我方1隻數碼寶貝的進化元下面，並《1抽》？",
                "从我方手牌中，将1张名称中包含“伽马兽”的数码宝贝卡牌置于我方1只数码宝贝的进化源最下方，并《抽1张卡》？",
        ),
        PLACE_HAND_PICK: PromptRef (
            "Choose 1 Digimon card with [Gammamon] in its name in your hand to place",
                "下に置く、手札の名称に「ガンマモン」を含むデジモンカードを1枚選ぶ",
                "選擇要放置的我方手牌中1張名稱包含「伽馬獸」的數碼寶貝卡",
                "选择要放置的我方手牌中1张名称中包含“伽马兽”的数码宝贝卡牌",
        ),
        PLACE_HOST_PICK: PromptRef (
            "Choose 1 of your Digimon to place the card with [Gammamon] in its name under",
                "名称に「ガンマモン」を含むカードを進化元の下に置く、自分のデジモンを1体選ぶ",
                "選擇我方1隻數碼寶貝，將名稱包含「伽馬獸」的卡片放置在其進化元下面",
                "选择我方1只数码宝贝，将名称中包含“伽马兽”的卡牌置于其进化源最下方",
        ),
        SEC_GATE: PromptRef (
            "Play 1 [Gammamon] from your hand or trash without paying its memory cost?",
                "手札かトラッシュから[ガンマモン]を1枚コストを支払わずに登場させる？",
                "從我方手牌或廢卡區中，將1張「伽馬獸」不需耗費消耗值登場？",
                "从我方手牌或废弃区中，不支付费用登场1张“伽马兽”？",
        ),
    }
