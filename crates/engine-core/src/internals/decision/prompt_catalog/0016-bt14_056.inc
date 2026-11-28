    bt14_056("BT14-056") {
        ADD_PICK: PromptRef (
            "Add 1 revealed card with the [D-Brigade] or [DigiPolice] trait to your hand",
                "オープンしたカードから特徴に「D-ブリガード」か「デジ対」を持つカードを1枚手札に加える",
                "從翻開的卡片中將 1 張擁有「D-旅團」或「數對」特徵的卡片加入手牌",
                "从翻开的卡牌中将 1 张拥有“D-旅团”或“数码部队”特征的卡牌加入手牌",
        ),
        LEAVE_GATE: PromptRef (
            "Delete 1 of your other Digimon with the [D-Brigade] trait so this Digimon doesn't leave the battle area?",
                "特徴に「D-ブリガード」を持つ他の自分のデジモンを1体消滅させ、このデジモンがバトルエリアを離れないようにする？",
                "消滅我方 1 隻其他擁有「D-旅團」特徵的數碼寶貝，使此數碼寶貝不會離開戰鬥區？",
                "消灭我方另 1 只拥有“D-旅团”特征的数码宝贝，使此数码宝贝不会离开战斗区？",
        ),
        LEAVE_PICK: PromptRef (
            "Choose 1 of your other Digimon with the [D-Brigade] trait to delete",
                "消滅させる、特徴に「D-ブリガード」を持つ他の自分のデジモンを1体選ぶ",
                "選擇要消滅的我方 1 隻其他擁有「D-旅團」特徵的數碼寶貝",
                "选择要消灭的我方另 1 只拥有“D-旅团”特征的数码宝贝",
        ),
    }
    bt14_058("BT14-058") {
        COST_PICK: PromptRef (
            "You may place 1 [Satsuki Tamahime] from your hand as this Digimon's bottom digivolution card as the cost",
                "コストとして手札から[玉姫紗月]1枚をこのデジモンの進化元の一番下に置くことができる",
                "可將手牌中1張「玉姬紗月」置於此數碼寶貝的進化元最下面作為費用",
                "可将手牌中1张“玉姬纱月”置于此数码宝贝的进化源最下方作为费用",
        ),
        RUSH_PICK: PromptRef (
            "Choose 1 of your Digimon to gain ＜Rush＞ for the turn",
                "このターンの間、≪速攻≫を得る自分のデジモンを1体選ぶ",
                "選擇 1 隻我方數碼寶貝，這個回合獲得《速攻》",
                "选择 1 只我方数码宝贝，本回合获得《速攻》",
        ),
    }
    bt14_060("BT14-060") {
        PLAY_PICK: PromptRef (
            "Play 1 revealed card with the [D-Brigade] or [DigiPolice] trait and a play cost of 3 or less without paying the cost?",
                "オープンした特徴に「D-ブリガード」/「デジ対」を持つ登場コスト3以下のカード1枚をコストを支払わずに登場させる？",
                "將翻開的1張擁有「D-旅團」/「數對」特徵且登場消耗值3以下的卡片不需耗費消耗值登場？",
                "不支付费用登场翻开的1张拥有“D-旅团”/“数码部队”特征且登场费用不高于3的卡牌？",
        ),
        LEAVE_GATE: PromptRef (
            "Delete 1 of your other Digimon with the [D-Brigade] trait so this Digimon doesn’t leave the battle area?",
                "特徴に「D-ブリガード」を持つ他の自分のデジモン1体を消滅させ、このデジモンがバトルエリアを離れないようにする？",
                "消滅我方1隻其他擁有「D-旅團」特徵的數碼寶貝，使此數碼寶貝不會離開戰鬥區？",
                "消灭我方另1只拥有“D-旅团”特征的数码宝贝，使此数码宝贝不会离开战斗区？",
        ),
        LEAVE_PICK: PromptRef (
            "Choose 1 of your other Digimon with the [D-Brigade] trait to delete",
                "消滅させる、特徴に「D-ブリガード」を持つ他の自分のデジモンを1体選ぶ",
                "選擇要消滅的我方1隻其他擁有「D-旅團」特徵的數碼寶貝",
                "选择要消灭的我方另1只拥有“D-旅团”特征的数码宝贝",
        ),
    }
    bt14_061("BT14-061") {
        RETURN_PICK: PromptRef (
            "Choose 1 Digimon card in your opponent's trash to return to the top of their deck (gain 1 memory)",
                "デッキの上に戻す相手のトラッシュのデジモンカードを1枚選ぶ（メモリー+1）",
                "選擇 1 張對方廢卡區的數碼寶貝卡放回其卡組上面（記憶體 +1）",
                "选择 1 张对方废弃区的数码宝贝卡牌放回其卡组最上方（并使内存值+1）",
        ),
    }
    bt14_063("BT14-063") {
        GROUP_ADD_MONZAEMON: HeadingRef (
            "card with [Monzaemon] in its name",
                "名称に「もんざえモン」を含むカード",
                "名稱包含「熊仔獸」的卡片",
                "名称中包含“熊仔兽”的卡牌",
        ),
        GROUP_PLAY_NUMEMON: HeadingRef (
            "Digimon card with [Numemon] in its name",
                "名称に「ヌメモン」を含むデジモンカード",
                "名稱包含「鼻涕獸」的數碼寶貝卡",
                "名称中包含“鼻涕兽”的数码宝贝卡牌",
        ),
        ADD_MONZA_PICK: PromptRef (
            "Add 1 revealed card with [Monzaemon] in its name to your hand",
                "オープンしたカードから名称に「もんざえモン」を含むカードを1枚手札に加える",
                "從翻開的卡片中將1張名稱包含「熊仔獸」的卡片加入手牌",
                "从翻开的卡牌中将1张名称中包含“熊仔兽”的卡牌加入手牌",
        ),
        PLAY_NUME_PICK: PromptRef (
            "Play 1 revealed Digimon card with [Numemon] in its name without paying the cost",
                "オープンしたカードから名称に「ヌメモン」を含むデジモンカード1枚をコストを支払わず登場させる",
                "從翻開的卡片中，將1張名稱包含「鼻涕獸」的數碼寶貝卡不需耗費消耗值登場",
                "从翻开的卡牌中不支付费用登场1张名称中包含“鼻涕兽”的数码宝贝卡牌",
        ),
    }
    bt14_064("BT14-064") {
        PLAY_GATE: PromptRef (
            "Play 1 revealed card with the [D-Brigade] or [DigiPolice] trait with play cost 4 or less without paying the cost?",
                "オープンしたカードから特徴に[D-ブリガード]か[デジ対]を持つ登場コスト4以下のカードを1枚コストを支払わず登場させる？",
                "從翻開的卡片中不需耗費消耗值登場 1 張登場消耗值4以下且擁有「D-旅團」或「數對」特徵的卡片？",
                "从翻开的卡牌中不支付费用登场 1 张登场费用不高于4且拥有“D-旅团”或“数码部队”特征的卡牌？",
        ),
        PLAY_COMMANDRAMON_GATE: PromptRef (
            "Play 1 revealed [Commandramon] without paying the cost?",
                "オープンしたカードから[コマンドラモン]を1枚コストを支払わず登場させる？",
                "從翻開的卡片中不需耗費消耗值登場 1 張「突擊龍獸」？",
                "从翻开的卡牌中不支付费用登场 1 张“突击龙兽”？",
        ),
    }
    bt14_065("BT14-065") {
        RETURN_REVEALED_POSITION: RevealedPrompt ("Revealed card {position} from the top of your opponent's deck ({number}): return it to the top of your opponent's deck? (No = bottom)", "相手のデッキの上から{position}枚目のオープンしたカード（{number}）を相手のデッキの一番上に戻す？（いいえ＝一番下）", "從對方卡組最上面起第 {position} 張翻開的卡片（{number}）：放回對方卡組上面？（否＝下面）", "从对方卡组最上方起第 {position} 张翻开的卡牌（{number}）：放回对方卡组最上方？（否＝最下方）"),
        DEDIGIV_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to ＜De-Digivolve 1＞",
                "≪退化1≫する相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝進行《退化1》",
                "选择 1 只对方数码宝贝进行《退化1》",
        ),
    }
    bt14_066("BT14-066") {
        TRASH_GATE: PromptRef (
            "Trash 1 card with [Numemon] in its name from your hand to gain 2 memory?",
                "自分の手札の名称に「ヌメモン」を含むカード1枚を破棄してメモリー+2？",
                "廢除我方手牌中1張名稱包含「鼻涕獸」的卡片，記憶體+2？",
                "丢弃我方手牌中1张名称中包含“鼻涕兽”的卡牌，内存值+2？",
        ),
        TRASH_PICK: PromptRef (
            "Choose a card with [Numemon] in its name in your hand to trash",
                "破棄する、自分の手札の名称に「ヌメモン」を含むカードを1枚選ぶ",
                "選擇我方手牌中1張名稱包含「鼻涕獸」的卡片廢除",
                "选择我方手牌中1张名称中包含“鼻涕兽”的卡牌丢弃",
        ),
        PLAY_GATE: PromptRef (
            "Play 1 level 5 or lower Digimon card with [Numemon] or [Monzaemon] in its name from your hand without paying the cost?",
                "自分の手札から、名称に「ヌメモン」/「もんざえモン」を含むLv.5以下のデジモンカード1枚をコストを支払わず登場させる？",
                "從我方手牌中，將1張名稱包含「鼻涕獸」/「熊仔獸」的Lv.5以下數碼寶貝卡不需耗費消耗值登場？",
                "从我方手牌中，不支付费用登场1张名称中包含“鼻涕兽”/“熊仔兽”且等级不高于Lv.5的数码宝贝卡牌？",
        ),
    }
    bt14_067("BT14-067") {
        CHOOSE_DIGI: PromptRef (
            "Choose 1 revealed Digimon card (its play cost caps the deletion)",
                "オープンしたデジモンカードを1枚選ぶ（その登場コストが消滅の上限）",
                "選擇 1 張翻開的數碼寶貝卡（其登場消耗值為消滅上限）",
                "选择 1 张翻开的数码宝贝卡牌（其登场费用为消灭上限）",
        ),
        DELETE_PICK: PromptRef (
            "Choose your opponent's Digimon to delete (total play cost ≤ the chosen card's play cost)",
                "消滅させる相手のデジモンを選ぶ（登場コスト合計が選んだカードの登場コスト以下）",
                "選擇要消滅的對方數碼寶貝（登場消耗值合計在所選卡片的登場消耗值以下）",
                "选择要消灭的对方数码宝贝（登场费用合计不高于所选卡牌的登场费用）",
        ),
        TOP_GATE: PromptRef (
            "Return this revealed card to the TOP of your opponent's deck? (No = bottom)",
                "オープンしたこのカードを相手のデッキの一番上に戻す？（いいえ＝一番下）",
                "將此翻開的卡片放回對方卡組上面？（否＝下面）",
                "将此翻开的卡牌放回对方卡组最上方？（否＝最下方）",
        ),
    }
    bt14_068("BT14-068") {
        DELETE_PICK: PromptRef (
            "Choose your opponent's Digimon to delete (total play cost up to 7)",
                "消滅させる相手のデジモンを選ぶ（登場コスト合計7まで）",
                "選擇要消滅的對方數碼寶貝（登場消耗值合計7以內）",
                "选择要消灭的对方数码宝贝（登场费用合计最多为7）",
        ),
        PLAY_PICK: PromptRef (
            "Choose revealed cards with the [D-Brigade] or [DigiPolice] trait to play without paying the costs (total play cost up to 7)",
                "コストを支払わずに登場させる、オープンした特徴に「D-ブリガード」/「デジ対」を持つカードを選ぶ（登場コスト合計7まで）",
                "選擇要不需耗費消耗值登場的翻開卡片中擁有「D-旅團」/「數對」特徵的卡片（登場消耗值合計7以內）",
                "选择要不支付费用登场的翻开卡牌中拥有“D-旅团”/“数码部队”特征的卡牌（登场费用合计最多为7）",
        ),
    }
    bt14_071("BT14-071") {
        PLACE_GATE: PromptRef (
            "Place 1 [Eiji Nagasumi] from your hand or trash as this Digimon's bottom digivolution card to gain 1 memory?",
                "自分の手札かトラッシュから「永住瑛士」を1枚このデジモンの進化元の下に置き、メモリー+1？",
                "從我方手牌或廢卡區中將 1 張「永住瑛士」放置在此數碼寶貝的進化元最下面，記憶體+1？",
                "从我方手牌或废弃区中将 1 张“永住瑛士”置于此数码宝贝的进化源最下方，内存值+1？",
        ),
        PLACE_PICK: PromptRef (
            "Choose the [Eiji Nagasumi] in your hand or trash to place as this Digimon's bottom digivolution card",
                "このデジモンの進化元の下に置く、自分の手札かトラッシュの「永住瑛士」を選ぶ",
                "選擇要放置在此數碼寶貝進化元最下面的我方手牌或廢卡區中的「永住瑛士」",
                "选择要置于此数码宝贝进化源最下方的我方手牌或废弃区中的“永住瑛士”",
        ),
    }
    bt14_072("BT14-072") {
        RETURN_PICK: PromptRef (
            "Return 1 purple Digimon card with the [Dark Animal] trait from your trash to your hand",
                "自分のトラッシュから特徴に「魔獣型」を持つ紫のデジモンカード1枚を手札に戻す",
                "從我方廢卡區將1張擁有「魔獸型」特徵的紫色數碼寶貝卡放回手牌",
                "从我方废弃区将1张拥有“魔兽型”特征的紫色数码宝贝卡牌放回到手牌中",
        ),
        TRASH_PICK: PromptRef (
            "Trash 1 card in your hand",
                "手札を1枚破棄する",
                "從我方手牌廢除1張卡片",
                "从我方手牌丢弃1张卡牌",
        ),
    }
    bt14_074("BT14-074") {
        COST_GATE: PromptRef (
            "Trash 1 card in your hand to ＜Draw 1＞ (and gain 1 memory if [Eiji Nagasumi] is in this Digimon's digivolution cards)?",
                "自分の手札を1枚破棄して≪1ドロー≫する？（このデジモンの進化元に「永住瑛士」があればメモリー+1）",
                "從我方手牌中廢除 1 張卡片以《1抽》？（此數碼寶貝的進化元有「永住瑛士」則記憶體+1）",
                "从我方手牌中丢弃 1 张卡牌以《抽1张卡》？（此数码宝贝的进化源中存在“永住瑛士”则内存值+1）",
        ),
        TRASH_PICK: PromptRef (
            "Trash 1 card in your hand",
                "自分の手札を1枚破棄する",
                "從我方手牌中廢除 1 張卡片",
                "从我方手牌中丢弃 1 张卡牌",
        ),
    }
    bt14_076("BT14-076") {
        COST_GATE: PromptRef (
            "Trash 1 card in your hand to delete the lowest-level Digimon on each side?",
                "手札を1枚破棄して、両者のLv.が最も低いデジモンを1体ずつ消滅させる？",
                "從手牌廢除 1 張卡片，消滅雙方各 1 隻Lv.最低的數碼寶貝？",
                "从手牌丢弃 1 张卡牌，消灭双方各 1 只Lv.最低的数码宝贝？",
        ),
        COST_TRASH: PromptRef (
            "Trash 1 card in your hand",
                "手札を1枚破棄する",
                "從手牌廢除 1 張卡片",
                "从手牌丢弃 1 张卡牌",
        ),
        DELETE_OWN: PromptRef (
            "Choose 1 of your lowest-level Digimon to delete",
                "消滅させる自分のLv.が最も低いデジモンを選ぶ",
                "選擇要消滅的我方Lv.最低的數碼寶貝",
                "选择要消灭的我方Lv.最低的数码宝贝",
        ),
        DELETE_OPP: PromptRef (
            "Choose 1 of your opponent's lowest-level Digimon to delete",
                "消滅させる相手のLv.が最も低いデジモンを選ぶ",
                "選擇要消滅的對方Lv.最低的數碼寶貝",
                "选择要消灭的对方Lv.最低的数码宝贝",
        ),
        PLAY_AGUMON: PromptRef (
            "Play 1 [Agumon] from your trash without paying the cost?",
                "トラッシュから「アグモン」を1枚コストを支払わず登場させる？",
                "從廢卡區不需耗費消耗值登場 1 張「亞古獸」？",
                "从废弃区不支付费用登场 1 张“亚古兽”？",
        ),
        PLAY_PICK: PromptRef (
            "Choose the [Agumon] to play for free",
                "コストを支払わず登場させる「アグモン」を選ぶ",
                "選擇要不需耗費消耗值登場的「亞古獸」",
                "选择要不支付费用登场的“亚古兽”",
        ),
    }
    bt14_078("BT14-078") {
        RETURN_GATE: PromptRef (
            "Return 1 [Loogamon] from your trash to your hand?",
                "トラッシュから「ルガモン」を1枚手札に戻す？",
                "從我方廢卡區將1張「魔狼獸」放回手牌？",
                "从我方废弃区将1张“小狼兽”放回到手牌中？",
        ),
        TRASH_PICK: PromptRef (
            "Trash up to 3 cards with the [Dark Animal] or [SoC] trait in your hand (raises the deletable level)",
                "自分の手札から特徴に「魔獣型」/「SoC」を持つカードを3枚まで破棄する（この効果で選べるLv.が上がる）",
                "從我方手牌廢除至多3張擁有「魔獸型」/「SoC」特徵的卡片（提升此效果可選擇的Lv.）",
                "从我方手牌丢弃最多3张拥有“魔兽型”/“SoC”特征的卡牌（提升此效果可选择的Lv.）",
        ),
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's eligible-level Digimon to delete",
                "消滅させる、この効果のLv.上限以下の相手のデジモンを1体選ぶ",
                "選擇要消滅的對方1隻符合此效果Lv.上限的數碼寶貝",
                "选择要消灭的对方1只符合此效果Lv.上限的数码宝贝",
        ),
    }
    bt14_079("BT14-079") {
        PLAY_GATE: PromptRef (
            "Play 1 eligible card with the [Dark Animal] or [SoC] trait from your trash without paying the cost?",
                "トラッシュから対象の特徴に[魔獣型]か[SoC]を持つカードを1枚コストを支払わず登場させる？",
                "從廢卡區不需耗費消耗值登場 1 張符合Lv.上限且擁有「魔獸型」/「SoC」特徵的卡片？",
                "从废弃区不支付费用登场 1 张等级不高于此效果Lv.上限且拥有“魔兽型”/“SoC”特征的卡牌？",
        ),
        PLAY_PICK: PromptRef (
            "Choose the card with the [Dark Animal] or [SoC] trait to play for free",
                "コストを支払わず登場させる特徴に[魔獣型]か[SoC]を持つカードを選ぶ",
                "選擇要不需耗費消耗值登場的擁有「魔獸型」/「SoC」特徵的卡片",
                "选择要不支付费用登场的拥有“魔兽型”/“SoC”特征的卡牌",
        ),
        ATK_GATE: PromptRef (
            "Trash 1 card in your hand to gain 1 memory?",
                "手札を1枚破棄してメモリー+1？",
                "從手牌廢除 1 張卡片，記憶體+1？",
                "从手牌丢弃 1 张卡牌，内存值+1？",
        ),
        ATK_TRASH: PromptRef (
            "Trash 1 card in your hand",
                "手札を1枚破棄する",
                "從手牌廢除 1 張卡片",
                "从手牌丢弃 1 张卡牌",
        ),
        UNSUSPEND_GATE: PromptRef (
            "Unsuspend this Digimon?",
                "このデジモンをアクティブにする？",
                "使此數碼寶貝置為活動狀態？",
                "使此数码宝贝转换为活跃状态？",
        ),
    }
    bt14_081("BT14-081") {
        PLAY_GATE: PromptRef (
            "Play eligible level 4 or lower cards with the [Dark Animal] or [SoC] trait from your trash without paying the cost?",
                "自分のトラッシュから、特徴に「魔獣型」/「SoC」を持つLv.4以下の対象カードをコストを支払わず登場させる？",
                "從我方廢卡區將擁有「魔獸型」/「SoC」特徵且Lv.4以下的卡片不需耗費消耗值登場？",
                "从我方废弃区不支付费用登场拥有“魔兽型”/“SoC”特征且等级不高于Lv.4的卡牌？",
        ),
        PLAY_PICK: PromptRef (
            "Choose the cards with the [Dark Animal] or [SoC] trait to play without paying the cost (as many as possible)",
                "コストを支払わず登場させる、特徴に「魔獣型」/「SoC」を持つカードを選ぶ（可能な限り）",
                "選擇要不需耗費消耗值登場的擁有「魔獸型」/「SoC」特徵的卡片（盡可能多）",
                "选择要不支付费用登场的拥有“魔兽型”/“SoC”特征的卡牌（尽可能多）",
        ),
        ATK_GATE: PromptRef (
            "Delete 1 of your opponent's eligible-level Digimon to unsuspend this Digimon?",
                "この効果のLv.上限以下の相手のデジモン1体を消滅させ、このデジモンをアクティブにする？",
                "消滅對方1隻符合此效果Lv.上限的數碼寶貝，使此數碼寶貝置為活動狀態？",
                "消灭对方1只符合此效果Lv.上限的数码宝贝，使此数码宝贝转换为活跃状态？",
        ),
        ATK_PICK: PromptRef (
            "Choose the opponent's Digimon to delete",
                "消滅させる相手のデジモンを選ぶ",
                "選擇要消滅的對方數碼寶貝",
                "选择要消灭的对方数码宝贝",
        ),
    }
    bt14_082("BT14-082") {
        BUFF_PICK: PromptRef (
            "Choose 1 of your [Vaccine] Digimon to get +2000 DP for the turn",
                "このターンDP+2000する特徴に[ワクチン種]を持つ自分のデジモンを選ぶ",
                "選擇 1 隻我方擁有「疫苗種」特徵的數碼寶貝，使其這個回合 DP值+2000",
                "选择 1 只我方拥有“疫苗种”特征的数码宝贝，使其本回合 DP+2000",
        ),
        SUSPEND_GATE: PromptRef (
            "Suspend this Tamer to gain 1 memory?",
                "このテイマーをレストさせることで、メモリー+1？",
                "使此馴獸師休息，記憶體+1？",
                "将此驯兽师转换为休息状态，内存值+1？",
        ),
    }
    bt14_083("BT14-083") {
        TARGET_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to trash any 1 of its digivolution cards",
                "進化元を1枚破棄する相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝，廢除其 1 張進化元卡",
                "选择 1 只对方数码宝贝，丢弃其 1 张进化源",
        ),
        SUSPEND_GATE: PromptRef (
            "Suspend this Tamer to gain 1 memory?",
                "このテイマーをレストさせることで、メモリー+1？",
                "使此馴獸師休息，記憶體+1？",
                "将此驯兽师转换为休息状态，内存值+1？",
        ),
    }
    bt14_084("BT14-084") {
        PLAY_GATE: PromptRef (
            "Return your top security card to hand? Then, you may place 1 yellow card with the [Vaccine] trait from your hand at the bottom of your security stack.",
                "自分のセキュリティを上から1枚手札に戻す？（その後、手札の特徴に「ワクチン種」を持つ黄のカード1枚を自分のセキュリティの下に置ける）",
                "將我方安全區最上面1張卡片放回手牌？（之後，可將我方手牌中1張擁有「疫苗種」特徵的黃色卡片放置在我方安全區下面）",
                "将我方安防区最上方1张卡牌放回到手牌中？（此后，可以将我方手牌中1张拥有“疫苗种”特征的黄色卡牌置于我方安防区最下方）",
        ),
        PLACE_PICK: PromptRef (
            "Choose a yellow card with the [Vaccine] trait in your hand to place at the bottom of your security stack",
                "自分のセキュリティの下に置く、手札の特徴に「ワクチン種」を持つ黄のカードを選ぶ",
                "選擇我方手牌中擁有「疫苗種」特徵的黃色卡片，放置在我方安全區下面",
                "选择我方手牌中拥有“疫苗种”特征的黄色卡牌，置于我方安防区最下方",
        ),
        SUSPEND_GATE: PromptRef (
            "Suspend this Tamer to gain 1 memory?",
                "このテイマーをレストさせることで、メモリー+1？",
                "使此馴獸師休息，記憶體+1？",
                "将此驯兽师转换为休息状态，内存值+1？",
        ),
    }
    bt14_085("BT14-085") {
        ADD_PROMPT: PromptRef (
            "Add 1 revealed Digimon with [Vegetation], [Plant], or [Fairy] in one of its traits to your hand",
                "オープンしたカードから特徴に「植物型」/「妖精型」を含むデジモン1枚を手札に加える",
                "從翻開的卡片中將 1 張含有「植物型」/「妖精型」特徵的數碼寶貝卡片加入手牌",
                "从翻开的卡牌中将 1 张特征中包含“植物型”/“妖精型”的数码宝贝卡牌加入手牌",
        ),
        SUSPEND_GATE: PromptRef (
            "Suspend this Tamer to gain 1 memory?",
                "このテイマーをレストさせることで、メモリー+1？",
                "使此馴獸師休息，記憶體+1？",
                "将此驯兽师转换为休息状态，内存值+1？",
        ),
    }
    bt14_086("BT14-086") {
        LINK_PICK: PromptRef (
            "Choose 1 of your Digimon with [Numemon] or [Monzaemon] in its name or the [DigiPolice] trait and no Tamer cards in its digivolution cards to ＜Mind Link＞ this Tamer under as its bottom digivolution card",
                "名称に「ヌメモン」/「もんざえモン」を含むか特徴に「デジ対」を持ち、進化元にテイマーカードが無い自分のデジモンを1体選び、≪マインドリンク≫でこのテイマーをその進化元の下に置く",
                "選擇我方 1 隻名稱包含「鼻涕獸」/「熊仔獸」或擁有「數對」特徵、且進化元中沒有馴獸師卡的數碼寶貝，以《意識連結》將此馴獸師放置在其進化元下面",
                "选择我方 1 只名称中包含“鼻涕兽”/“熊仔兽”或拥有“数码部队”特征、且进化源中没有驯兽师卡牌的数码宝贝，以《意识链接》将此驯兽师置于其进化源最下方",
        ),
        UNLINK_GATE: PromptRef (
            "Play 1 [Satsuki Tamahime] from this Digimon's digivolution cards without paying the cost?",
                "このデジモンの進化元から「玉姫紗月」を1枚コストを支払わずに登場させる？",
                "從此數碼寶貝的進化元中不需耗費消耗值登場 1 張「玉姬紗月」？",
                "从此数码宝贝的进化源中不支付费用登场 1 张“玉姬纱月”？",
        ),
        UNLINK_PICK: PromptRef (
            "Choose the [Satsuki Tamahime] card in this Digimon's digivolution cards to play without paying the cost",
                "コストを支払わずに登場させる、このデジモンの進化元の「玉姫紗月」を1枚選ぶ",
                "選擇要不需耗費消耗值登場的此數碼寶貝進化元中的「玉姬紗月」",
                "选择要不支付费用登场的此数码宝贝进化源中的“玉姬纱月”",
        ),
    }
    bt14_087("BT14-087") {
        LINK_PICK: PromptRef (
            "Choose 1 of your Digimon with the [Dark Animal] or [SoC] trait to ＜Mind Link＞ this Tamer under as its bottom digivolution card",
                "≪マインドリンク≫でこのテイマーを進化元の下に置く、特徴に「魔獣型」/「SoC」を持つ自分のデジモンを1体選ぶ",
                "選擇我方1隻擁有「魔獸型」/「SoC」特徵的數碼寶貝，以《意識連結》將此馴獸師放置在其進化元下面",
                "选择我方1只拥有“魔兽型”/“SoC”特征的数码宝贝，以《意识链接》将此驯兽师置于其进化源最下方",
        ),
        UNLINK_GATE: PromptRef (
            "Play [Eiji Nagasumi] from this Digimon's digivolution cards without paying the cost?",
                "このデジモンの進化元から「永住瑛士」をコストを支払わず登場させる？",
                "從此數碼寶貝的進化元中，不需耗費消耗值登場1張「永住瑛士」？",
                "从此数码宝贝的进化源不支付费用登场「永住瑛士」？",
        ),
        UNLINK_PICK: PromptRef (
            "Choose the [Eiji Nagasumi] digivolution card to play",
                "登場させる進化元の「永住瑛士」を1枚選ぶ",
                "選擇要登場的進化元「永住瑛士」",
                "选择要登场的进化源“永住瑛士”",
        ),
    }
    bt14_088("BT14-088") {
        GROUP_LEVEL_3_DIGIMON: HeadingRef (
            "level 3 Digimon card",
                "Lv.3のデジモンカード",
                "Lv.3的數碼寶貝卡",
                "Lv.3的数码宝贝卡牌",
        ),
        GROUP_NON_WHITE_TAMER: HeadingRef (
            "non-white Tamer card",
                "白以外のテイマーカード",
                "白色以外的馴獸師卡",
                "白色以外的驯兽师卡牌",
        ),
        REVEAL_PICK: PromptRef (
            "Add 1 level 3 Digimon and 1 non-white Tamer among the revealed cards to your hand",
                "オープンしたカードからLv.3のデジモン1枚と白以外のテイマー1枚を手札に加える",
                "從翻開的卡片中將 1 張 Lv.3 數碼寶貝與 1 張非白色馴獸師加入手牌",
                "从翻开的卡牌中将 1 张 Lv.3 数码宝贝与 1 张非白色驯兽师加入手牌",
        ),
        REVEAL_GATE: PromptRef (
            "Reveal the top 5 cards of your deck to add a level 3 Digimon and a non-white Tamer?",
                "自分のデッキの上から5枚をオープンして、Lv.3のデジモンと白以外のテイマーを加える？",
                "翻開我方卡組最上面 5 張，以加入 Lv.3 數碼寶貝與非白色馴獸師？",
                "翻开我方卡组最上方 5 张，以加入 Lv.3 数码宝贝与非白色驯兽师？",
        ),
        MOVE_GATE: PromptRef (
            "Suspend this Tamer to move 1 of your Digimon from the breeding area to the battle area?",
                "このテイマーをレストさせることで、自分の育成エリアのデジモン1体をバトルエリアに移動する？",
                "使此馴獸師休息，將我方育成區的 1 隻數碼寶貝移動到戰鬥區？",
                "将此驯兽师转换为休息状态，将我方养成区的 1 只数码宝贝移动到战斗区？",
        ),
    }
    bt14_089("BT14-089") {
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with 6000 DP or less to delete",
                "消滅させる相手のDP6000以下のデジモンを1体選ぶ",
                "選擇要消滅的 1 隻對方DP值6000以下的數碼寶貝",
                "选择要消灭的 1 只对方DP不高于6000的数码宝贝",
        ),
        DELETE_LOWEST_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with the lowest DP to delete",
                "消滅させる相手のDPが最も低いデジモンを1体選ぶ",
                "選擇要消滅的 1 隻對方DP值最低的數碼寶貝",
                "选择要消灭的 1 只对方DP最低的数码宝贝",
        ),
    }
    bt14_090("BT14-090") {
        SEC_PLAY_GATE: PromptRef (
            "Play 1 [Agumon] from your hand or trash without paying the cost?",
                "手札かトラッシュから[アグモン]を1枚、コストを支払わずに登場させる？",
                "從我方手牌或廢卡區，不需耗費消耗值登場 1 張「亞古獸」？",
                "从我方手牌或废弃区，不支付费用登场 1 张“亚古兽”？",
        ),
        MAIN_GATE: PromptRef (
            "Place 1 [Greymon] and 1 [MetalGreymon] from your trash as 1 of your [Agumon]’s bottom digivolution cards?",
                "自分のトラッシュから[グレイモン]1枚と[メタルグレイモン]1枚を自分の[アグモン]1体の進化元の下に置く？",
                "從我方廢卡區將 1 張「暴龍獸」與 1 張「機械暴龍獸」放置在我方 1 隻「亞古獸」的進化元下面？",
                "从我方废弃区将 1 张“暴龙兽”与 1 张“机械暴龙兽”置于我方 1 只“亚古兽”的进化源最下方？",
        ),
        AGUMON_PICK: PromptRef (
            "Choose 1 of your [Agumon] to place the cards as its bottom digivolution cards",
                "カードを進化元の下に置く自分の[アグモン]を1体選ぶ",
                "選擇要將卡片放置在其進化元下面的我方 1 隻「亞古獸」",
                "选择要将卡牌置于其进化源最下方的我方 1 只“亚古兽”",
        ),
    }
    bt14_091("BT14-091") {
        TRASH_PICK: PromptRef (
            "Choose 2 digivolution cards to trash from your opponent's Digimon",
                "破棄する相手のデジモンの進化元を2枚選ぶ",
                "選擇 2 張要廢除的對方數碼寶貝進化元",
                "选择 2 张要丢弃的对方数码宝贝进化源",
        ),
        CHOOSE_OWN_PICK: PromptRef (
            "Choose 1 of your Digimon to unsuspend (if your opponent has none with as many or more digivolution cards)",
                "自分のデジモンを1体選ぶ（そのデジモン以上の進化元を持つ相手のデジモンがいないなら、アクティブにする）",
                "選擇我方 1 隻數碼寶貝（若對方無進化元同等或更多者則置為活動狀態）",
                "选择我方 1 只数码宝贝（若对方无进化源同等或更多者则转换为活跃状态）",
        ),
    }
    bt14_092("BT14-092") {
        CHOOSE_OWN_PICK: PromptRef (
            "Choose 1 of your Digimon (its digivolution-card count sets the threshold)",
                "基準となる進化元の枚数を決める自分のデジモンを1体選ぶ",
                "選擇我方 1 隻數碼寶貝（以其進化元卡張數為基準）",
                "选择我方 1 只数码宝贝（以其进化源张数为基准）",
        ),
        RESTRICT_PICK: PromptRef (
            "Choose 3 of your opponent's Digimon with as many or fewer digivolution cards as the chosen Digimon that can't attack or block until the end of your opponent's turn",
                "進化元の枚数が選んだデジモン以下の相手のデジモンを3体選び、相手のターン終了までアタックとブロックができなくする",
                "選擇 3 隻進化元卡張數少於等於所選數碼寶貝進化元卡張數的對方數碼寶貝，使其在對方回合結束前無法攻擊和格擋",
                "选择 3 只进化源张数不多于所选数码宝贝进化源张数的对方数码宝贝，使其直到对方的回合结束为止无法攻击和阻挡",
        ),
        SEC_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon that can't attack for the turn",
                "このターンアタックできなくする相手のデジモンを1体選ぶ",
                "選擇這個回合無法攻擊的 1 隻對方數碼寶貝",
                "选择本回合无法攻击的 1 只对方数码宝贝",
        ),
    }
    bt14_093("BT14-093") {
        DIGIVOLVE_GATE: PromptRef (
            "Digivolve 1 of your Digimon into a yellow level 6 or lower Digimon card with the [Vaccine] trait in your security stack without paying the cost?",
                "自分のデジモン1体を、自分のセキュリティの特徴に[ワクチン種]を持つ黄のLv.6以下のデジモンカードに、コストを支払わずに進化させる？",
                "將我方 1 隻數碼寶貝，不需耗費消耗值進化成我方安全區中擁有「疫苗種」特徵的黃色 Lv.6以下數碼寶貝卡？",
                "将我方 1 只数码宝贝，不支付费用进化成我方安防区中拥有“疫苗种”特征且等级不高于Lv.6的黄色数码宝贝卡牌？",
        ),
        SOURCE_PICK: PromptRef (
            "Choose which of your Digimon digivolves",
                "進化する自分のデジモンを1体選ぶ",
                "選擇要進化的我方 1 隻數碼寶貝",
                "选择要进化的我方 1 只数码宝贝",
        ),
        TARGET_PICK: PromptRef (
            "Choose the security card to digivolve into",
                "進化先にするセキュリティのカードを1枚選ぶ",
                "選擇要作為進化目標的安全區卡片",
                "选择要作为进化目标的安防区卡牌",
        ),
        SEC_PLAY_GATE: PromptRef (
            "Play 1 [Patamon] from your hand or trash without paying the cost?",
                "手札かトラッシュから[パタモン]を1枚、コストを支払わずに登場させる？",
                "從我方手牌或廢卡區，不需耗費消耗值登場 1 張「巴達獸」？",
                "从我方手牌或废弃区，不支付费用登场 1 张“巴达兽”？",
        ),
    }
    bt14_094("BT14-094") {
        MODE_PROMPT: PromptRef (
            "Choose Heaven's Knuckle's effect",
                "「ヘブンズナックル」の効果を選ぶ",
                "選擇「天堂之拳」的效果",
                "选择“天堂之拳”的效果",
        ),
        MODE_DP_MINUS: PromptRef (
            "1 of your opponent's Digimon gets -6000 DP for the turn",
                "ターン終了まで、相手のデジモン1体をDP-6000",
                "對方1隻數碼寶貝這個回合DP值-6000",
                "对方1只数码宝贝直到回合结束为止DP-6000",
        ),
        MODE_ANGEMON: PromptRef (
            "By deleting 1 of your [Angemon], place 1 opponent Digimon at the bottom of their security",
                "自分の「エンジェモン」1体を消滅させることで、相手のデジモン1体を相手のセキュリティの下に置く",
                "消滅我方1隻「天使獸」，將對方1隻數碼寶貝置於對方安全區下面",
                "消灭我方1只“天使兽”，将对方1只数码宝贝置于对方安防区最下方",
        ),
        MINUS_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to give -6000 DP for the turn",
                "このターンDP-6000する相手のデジモンを1体選ぶ",
                "選擇這個回合DP值-6000的 1 隻對方數碼寶貝",
                "选择本回合DP-6000的 1 只对方数码宝贝",
        ),
        ANGEMON_DELETE_PICK: PromptRef (
            "Choose 1 of your [Angemon] to delete as the cost",
                "コストとして消滅させる自分の[エンジェモン]を1体選ぶ",
                "選擇要作為費用消滅的 1 隻我方「天使獸」",
                "选择要作为费用消灭的 1 只我方“天使兽”",
        ),
        PLACE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to place at the bottom of their security stack",
                "相手のセキュリティの一番下に置く相手のデジモンを1体選ぶ",
                "選擇要置於對方安全區下面的 1 隻對方數碼寶貝",
                "选择要置于对方安防区最下方的 1 只对方数码宝贝",
        ),
    }
    bt14_095("BT14-095") {
        GRANT_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to gain \"[All Turns] When this Digimon becomes suspended, lose 2 memory.\" until the end of your opponent's turn",
                "相手のターン終了まで、「【お互いのターン】このデジモンがレストしたとき、メモリー-2。」の効果を与える相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝，在對方回合結束前造成「【雙方回合】此數碼寶貝休息時，記憶體-2。」的效果",
                "选择 1 只对方数码宝贝，直到对方的回合结束为止给与“【双方的回合】当此数码宝贝转换为休息状态时，内存值-2。”效果",
        ),
    }
    bt14_096("BT14-096") {
        SUSPEND_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to suspend",
                "レストさせる相手のデジモンを1体選ぶ",
                "選擇要使其休息的 1 隻對方數碼寶貝",
                "选择要转换为休息状态的 1 只对方数码宝贝",
        ),
        NO_UNSUSPEND_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to prevent it from unsuspending until the end of their turn",
                "相手のデジモンを1体選び、相手のターン終了までアクティブにならなくする",
                "選擇 1 隻對方數碼寶貝，直到對方回合結束無法為活動狀態",
                "选择 1 只对方数码宝贝，直到对方的回合结束无法转换为活跃状态",
        ),
    }
    bt14_097("BT14-097") {
        DIGIVOLVE_GATE: PromptRef (
            "Digivolve 1 of your non-white Digimon into a Digimon card with [Sukamon] in its name in your hand without paying the cost, ignoring its digivolution requirements?",
                "白以外の自分のデジモン1体を、手札の名称に[スカモン]を含むデジモンカードに進化条件を無視してコストを支払わずに進化する？",
                "將我方1隻白色以外的數碼寶貝，無視進化條件、不需耗費消耗值進化成手牌中名稱包含「大便獸」的數碼寶貝卡？",
                "将我方1只白色以外的数码宝贝，无视进化条件且不支付费用进化成手牌中名称中包含“大便兽”的数码宝贝卡牌？",
        ),
        SOURCE_PICK: PromptRef (
            "Choose 1 of your non-white Digimon to digivolve",
                "進化する白以外の自分のデジモンを1体選ぶ",
                "選擇要進化的 1 隻我方白色以外的數碼寶貝",
                "选择要进化的 1 只我方白色以外的数码宝贝",
        ),
        INTO_PICK: PromptRef (
            "Choose a Digimon card with [Sukamon] in its name in your hand to digivolve into",
                "進化先となる手札の名称に[スカモン]を含むデジモンカードを選ぶ",
                "選擇作為進化目標的手牌中名稱包含「大便獸」的數碼寶貝卡",
                "选择作为进化目标的手牌中名称中包含“大便兽”的数码宝贝卡牌",
        ),
        SEC_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to change its original name to [Sukamon], color to white, and DP to 3000 until the end of your turn",
                "自分のターン終了まで元々の名称[スカモン]・白・DP3000に変更する相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝，在我方回合結束前，將其原始名稱變更為「大便獸」、顏色變更為白色、DP值變更為3000",
                "选择 1 只对方数码宝贝，直到我方的回合结束为止，将其原本的名称变更为“大便兽”、颜色变更为白色、DP变更为3000",
        ),
    }
    bt14_098("BT14-098") {
        DEDIGIV_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to ＜De-Digivolve 1＞",
                "≪退化1≫する相手のデジモンを1体選ぶ",
                "選擇要進行《退化1》的 1 隻對方數碼寶貝",
                "选择要进行《退化1》的 1 只对方数码宝贝",
        ),
        RETURN_GATE: PromptRef (
            "Return 3 cards with the [D-Brigade] or [DigiPolice] trait from your trash to the top of the deck to delete your opponent's Digimon with a total play cost of up to 6?",
                "自分のトラッシュから特徴に「D-ブリガード」/「デジ対」を持つカードを3枚デッキの上に戻して、登場コスト合計6まで相手のデジモンを消滅させる？",
                "從我方廢卡區中將 3 張擁有「D-旅團」/「數對」特徵的卡片放回卡組上面，以消滅對方登場消耗值合計6以內的數碼寶貝？",
                "从我方的废弃区中将 3 张拥有“D-旅团”/“数码部队”特征的卡牌放回到卡组最上方，以消灭对方登场费用合计最多为6的数码宝贝？",
        ),
        RETURN_PICK: PromptRef (
            "Choose 3 cards with the [D-Brigade] or [DigiPolice] trait in your trash to return to the top of your deck",
                "デッキの上に戻す、自分のトラッシュの特徴に「D-ブリガード」/「デジ対」を持つカードを3枚選ぶ",
                "選擇我方廢卡區中要放回卡組上面的 3 張擁有「D-旅團」/「數對」特徵的卡片",
                "选择我方废弃区中要放回到卡组最上方的 3 张拥有“D-旅团”/“数码部队”特征的卡牌",
        ),
        DELETE_PICK: PromptRef (
            "Delete your opponent's Digimon whose play costs total 6 or less",
                "登場コスト合計6までになるように消滅させる相手のデジモンを選ぶ",
                "選擇要消滅的對方登場消耗值合計6以內的數碼寶貝",
                "选择要消灭的对方登场费用合计最多为6的数码宝贝",
        ),
    }
    bt14_099("BT14-099") {
        GRANT_PICK: PromptRef (
            "Choose 1 of your Digimon with [Devimon] in its name to gain ＜Security A. +1＞ for the turn",
                "このターン≪Sアタック+1≫を得る、名称に[デビモン]を含む自分のデジモンを1体選ぶ",
                "選擇 1 隻名稱包含「惡魔獸」的我方數碼寶貝，這個回合獲得《S攻擊+1》",
                "选择 1 只名称中包含“恶魔兽”的我方数码宝贝，本回合获得《安防攻击+1》",
        ),
    }
    bt14_100("BT14-100") {
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's level 4 or lower Digimon to delete",
                "消滅する相手のLv.4以下のデジモンを1体選ぶ",
                "選擇要消滅的 1 隻對方 Lv.4 以下數碼寶貝",
                "选择要消灭的 1 只对方 等级不高于 Lv.4 的数码宝贝",
        ),
    }
    bt14_102("BT14-102") {
        MODE_PROMPT: PromptRef (
            "Choose Angemon's [When Attacking] effect (by deleting this Digimon)",
                "「エンジェモン」の[アタック時]効果を選ぶ（このデジモンを消滅させて）",
                "選擇「天使獸」的[攻擊時]效果（消滅此數碼寶貝）",
                "选择「天使兽」的[攻击时]效果（消灭此数码宝贝）",
        ),
        MODE_VIRUS_PLACE: PromptRef (
            "Place 1 opponent Digimon with the [Virus] trait at the bottom of their security stack",
                "特徴に「ウィルス種」を持つ相手のデジモン1体を相手のセキュリティの下に置く",
                "將對方1隻擁有「病毒種」特徵的數碼寶貝放置在對方安全區下面",
                "将对方1只拥有「病毒种」特征的数码宝贝置于对方安防区最下方",
        ),
        MODE_DP_MINUS: PromptRef (
            "1 opponent Digimon gets -5000 DP for the turn",
                "ターン終了まで、相手のデジモン1体をDP-5000",
                "在回合結束前，對方1隻數碼寶貝的DP值-5000",
                "直到回合结束为止，对方1只数码宝贝的DP-5000",
        ),
        ATTACK_GATE: PromptRef (
            "Delete this Digimon to activate 1 of its [When Attacking] effects?",
                "このデジモンを消滅させて、[アタック時]効果のどちらかを発動する？",
                "消滅此數碼寶貝，發動[攻擊時]效果之一？",
                "消灭此数码宝贝，发动[攻击时]效果之一？",
        ),
        VIRUS_PLACE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with the [Virus] trait to place at the bottom of their security stack",
                "相手のセキュリティの下に置く、特徴に[ウィルス種]を持つ相手のデジモンを1体選ぶ",
                "選擇要放置在對方安全區下面的 1 隻對方擁有「病毒種」特徵的數碼寶貝",
                "选择要置于对方安防区最下方的 1 只对方拥有“病毒种”特征的数码宝贝",
        ),
        MINUS_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to give -5000 DP for the turn",
                "このターンDPを-5000する相手のデジモンを1体選ぶ",
                "選擇這個回合使其 DP值-5000 的 1 隻對方數碼寶貝",
                "选择本回合给予 -5000 DP 的 1 只对方数码宝贝",
        ),
        HATCH_GATE: PromptRef (
            "Hatch a Digi-Egg in your breeding area?",
                "育成エリアに孵化する？",
                "在育成區孵化？",
                "在养成区孵化？",
        ),
        INHERITED_PLACE_GATE: PromptRef (
            "Place 1 yellow card with the [Vaccine] trait from your hand at the bottom of your security stack?",
                "自分の手札から特徴に[ワクチン種]を持つ黄のカードを1枚、自分のセキュリティの下に置く？",
                "從我方手牌將 1 張擁有「疫苗種」特徵的黃色卡片放置在我方安全區下面？",
                "从我方手牌将 1 张拥有“疫苗种”特征的黄色卡牌置于我方安防区最下方？",
        ),
        INHERITED_PLACE_PICK: PromptRef (
            "Choose a yellow card with the [Vaccine] trait in your hand to place at the bottom of your security stack",
                "自分のセキュリティの下に置く、手札の特徴に[ワクチン種]を持つ黄のカードを1枚選ぶ",
                "選擇我方手牌中要放置在我方安全區下面的 1 張擁有「疫苗種」特徵的黃色卡片",
                "选择我方手牌中要置于我方安防区最下方的 1 张拥有“疫苗种”特征的黄色卡牌",
        ),
    }
    bt15_001("BT15-001") {
        RETURN_PICK: PromptRef (
            "Choose 1 Digimon card with [Avian], [Bird], [Beast], [Animal] or [Sovereign] (not [Sea Animal]) from your trash to return to the hand",
                "手札に戻す、特徴に「鳥」/「獣」を含むデジモンカードを自分のトラッシュから1枚選ぶ",
                "選擇廢卡區中 1 張含有「鳥」/「獸」特徵的數碼寶貝卡放回手牌",
                "选择废弃区中 1 张特征中包含“鸟”/“兽”的数码宝贝卡牌放回到手牌中",
        ),
    }
    bt15_003("BT15-003") {
        COST_GATE: PromptRef (
            "Trash the top or bottom card of your security stack to gain 1 memory?",
                "自分のセキュリティを上か下から1枚破棄して、メモリー+1？",
                "從我方安全區上面或下面廢除 1 張卡片，記憶體+1？",
                "丢弃我方安防区最上方或最下方的 1 张卡牌，并使内存值+1？",
        ),
        END_PICK: PromptRef (
            "Trash the TOP or the BOTTOM card of your security stack?",
                "自分のセキュリティを上か下から、どちらから破棄する？",
                "要廢除安全區上面還是下面的卡片？",
                "要丢弃我方安防区最上方还是最下方的卡牌？",
        ),
        MODE_TOP: PromptRef (
            "Top", "上から", "上面", "最上方",
        ),
        MODE_BOTTOM: PromptRef (
            "Bottom", "下から", "下面", "最下方",
        ),
    }
    bt15_006("BT15-006") {
        COST_GATE: PromptRef (
            "Trash 1 level 5 or higher Digimon card in your hand to ＜Draw 2＞?",
                "手札のLv.5以上のデジモンカードを1枚破棄して≪2ドロー≫する？",
                "從我方手牌廢除 1 張 Lv.5以上的數碼寶貝卡以 《2抽》？",
                "从我方手牌丢弃 1 张 Lv.5或更高等级的数码宝贝卡牌以 《抽2张卡》？",
        ),
        COST_PICK: PromptRef (
            "Choose the level 5 or higher Digimon card in your hand to trash",
                "破棄するLv.5以上のデジモンカードを1枚選ぶ",
                "選擇要廢除的 Lv.5以上數碼寶貝卡",
                "选择要丢弃的 Lv.5或更高等级数码宝贝卡牌",
        ),
    }
    bt15_007("BT15-007") {
        GROUP_RED_CARD: HeadingRef (
            "red card", "赤のカード", "紅色卡片", "红色卡牌",
        ),
        TRASH_GATE: PromptRef (
            "Trash 1 [Avian]/[Bird]/[Beast]/[Animal]/[Sovereign] (not [Sea Animal]) Digimon card from your hand to reveal the top 4 and add 1 red card?",
                "手札から、特徴に「鳥」/「獣」を含むデジモンカード1枚を破棄して、自分のデッキの上から4枚オープンし赤のカード1枚を手札に加える？",
                "從手牌廢除 1 張含有「鳥」/「獸」特徵的數碼寶貝卡，翻開我方卡組最上面 4 張並將 1 張紅色卡片加入手牌？",
                "从手牌丢弃 1 张特征中包含“鸟”/“兽”的数码宝贝卡牌，翻开我方卡组最上方 4 张并将 1 张红色卡牌加入手牌？",
        ),
        TRASH_PICK: PromptRef (
            "Choose the [Avian]/[Bird]/[Beast]/[Animal]/[Sovereign] (not [Sea Animal]) Digimon card in your hand to trash",
                "破棄する、手札の特徴に「鳥」/「獣」を含むデジモンカードを1枚選ぶ",
                "選擇要廢除的、手牌中含有「鳥」/「獸」特徵的數碼寶貝卡",
                "选择要丢弃的、手牌中特征中包含“鸟”/“兽”的数码宝贝卡牌",
        ),
        ADD_RED_PICK: PromptRef (
            "Choose 1 red card among the revealed cards to add to your hand",
                "オープンしたカードから、手札に加える赤のカードを1枚選ぶ",
                "從翻開的卡片中選擇 1 張紅色卡片加入手牌",
                "从翻开的卡牌中选择 1 张红色卡牌加入手牌",
        ),
    }
    bt15_009("BT15-009") {
        MAIN_GATE: PromptRef (
            "Pay 2 cost to delete 1 of your opponent's Digimon with DP less than or equal to this Digimon's DP?",
                "2コスト支払って、このデジモンのDP以下の相手のデジモン1体を消滅させる？",
                "耗費 2 消耗值，消滅對方 1 隻 DP值低於等於此數碼寶貝 DP值的數碼寶貝？",
                "支付 2 费用，消灭对方 1 只 DP 不高于此数码宝贝 DP 的数码宝贝？",
        ),
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with DP up to this Digimon's DP to delete",
                "このデジモンのDP以下の相手のデジモンを1体選んで消滅させる",
                "選擇 1 隻 DP值低於等於此數碼寶貝 DP值的對方數碼寶貝消滅",
                "选择 1 只 DP 不高于此数码宝贝 DP 的对方数码宝贝消灭",
        ),
    }
    bt15_010("BT15-010") {
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with 3000 DP or less to delete",
                "DP3000以下の相手のデジモンを1体選んで消滅させる",
                "選擇 1 隻 DP值 3000 以下的對方數碼寶貝消滅",
                "选择 1 只 DP不高于 3000 的对方数码宝贝消灭",
        ),
    }
    bt15_011("BT15-011") {
        GROUP_SOC_DIGIMON: HeadingRef (
            "Digimon card with the [SoC] trait",
                "特徴に「SoC」を持つデジモンカード",
                "擁有「SoC」特徵的數碼寶貝卡",
                "拥有“SoC”特征的数码宝贝卡牌",
        ),
        GROUP_SOC_TAMER: HeadingRef (
            "Tamer card with the [SoC] trait",
                "特徴に「SoC」を持つテイマーカード",
                "擁有「SoC」特徵的馴獸師卡",
                "拥有“SoC”特征的驯兽师卡牌",
        ),
        ADD_SOC_DIGIMON: PromptRef (
            "Choose 1 Digimon card with the [SoC] trait among the revealed cards to add to your hand",
                "オープンしたカードから、手札に加える特徴に「SoC」を持つデジモンカードを1枚選ぶ",
                "從翻開的卡片中選擇 1 張擁有「SoC」特徵的數碼寶貝卡加入手牌",
                "从翻开的卡牌中选择 1 张拥有“SoC”特征的数码宝贝卡牌加入手牌",
        ),
        ADD_SOC_TAMER: PromptRef (
            "Choose 1 Tamer card with the [SoC] trait among the revealed cards to add to your hand",
                "オープンしたカードから、手札に加える特徴に「SoC」を持つテイマーカードを1枚選ぶ",
                "從翻開的卡片中選擇 1 張擁有「SoC」特徵的馴獸師卡加入手牌",
                "从翻开的卡牌中选择 1 张拥有“SoC”特征的驯兽师卡牌加入手牌",
        ),
        TRASH_PICK: PromptRef (
            "Choose 1 card in your hand to trash",
                "破棄する自分の手札のカードを1枚選ぶ",
                "選擇要廢除的我方 1 張手牌",
                "选择要丢弃的我方 1 张手牌",
        ),
    }
    bt15_012("BT15-012") {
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
        DELETE_SELF_GATE: PromptRef (
            "Delete this Digimon to gain 1 memory?",
                "このデジモンを消滅させてメモリー+1？",
                "消滅此數碼寶貝，記憶體+1？",
                "消灭此数码宝贝，内存值+1？",
        ),
        SUSPEND_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to suspend",
                "レストさせる相手のデジモンを1体選ぶ",
                "選擇要使其休息的 1 隻對方數碼寶貝",
                "选择要转换为休息状态的 1 只对方数码宝贝",
        ),
    }
    bt15_013("BT15-013") {
        RETURN_PICK: PromptRef (
            "Choose 1 red Digimon card with [Avian]/[Bird]/[Beast]/[Animal]/[Sovereign] (not [Sea Animal]) from your trash to return to the hand",
                "手札に戻す、特徴に「鳥」/「獣」を含む赤のデジモンカードを1枚選ぶ",
                "選擇廢卡區中 1 張含有「鳥」/「獸」特徵的紅色數碼寶貝卡放回手牌",
                "选择废弃区中 1 张特征中包含“鸟”/“兽”的红色数码宝贝卡牌放回手牌",
        ),
    }
    bt15_014("BT15-014") {
        PLAY_TAMER_GATE: PromptRef (
            "Play 1 red Tamer card with a play cost of 4 or lower from your hand without paying the cost?",
                "コストを支払わずに、自分の手札の登場コスト4以下の赤のテイマーカードを1枚登場させる？",
                "不需耗費消耗值，從我方手牌中登場 1 張登場消耗值4以下的紅色馴獸師卡？",
                "不支付费用，从我方的手牌中登场 1 张登场费用不高于4的红色驯兽师卡牌？",
        ),
        DELETE_BLOCKER_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with ＜Blocker＞ to delete",
                "消滅させる≪ブロッカー≫を持つ相手のデジモンを1体選ぶ",
                "選擇要消滅的 1 隻持有《格擋》的對方數碼寶貝",
                "选择要消灭的 1 只拥有《阻挡者》效果的对方数码宝贝",
        ),
    }
    bt15_015("BT15-015") {
        MAIN_GATE: PromptRef (
            "Pay 2 cost to give this Digimon ＜Security A. +1＞ for the turn, after which it may attack?",
                "2コスト支払って、ターン終了まで、このデジモンは≪Sアタック+1≫を得る？（その後、このデジモンでアタックできる）",
                "耗費 2 消耗值，在回合結束前，此數碼寶貝獲得《S攻擊+1》？（之後，可使用此數碼寶貝進行攻擊）",
                "支付 2 费用，直到回合结束为止，此数码宝贝获得《安防攻击+1》效果？（此后，可以用此数码宝贝进行攻击）",
        ),
    }
