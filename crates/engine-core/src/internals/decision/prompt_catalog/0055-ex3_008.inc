    ex3_008("EX3-008") {
        GROUP_THIS_DIGIMON: HeadingRef (
            "This Digimon", "このデジモン", "此數碼寶貝", "此数码宝贝",
        ),
        GROUP_OTHER_DIGIMON: HeadingRef (
            "one of your other Digimon",
                "他の自分のデジモン",
                "我方其他數碼寶貝",
                "我方的其它数码宝贝",
        ),
        MODE_PROMPT: PromptRef (
            "Choose which [When Digivolving] effect to activate",
                "発揮する【進化時】効果を選ぶ",
                "選擇要發揮的【進化時】效果",
                "选择要发动的【进化时】效果",
        ),
        MODE_A_LABEL: PromptRef (
            "You may digivolve 1 of your other Digimon into a level 4 purple [Free] trait Digimon card in your trash for its digivolution cost",
                "他の自分のデジモン1体を、自分のトラッシュの特徴「フリー」を持つ紫のLv.4のデジモンカードにコストを支払って進化できる",
                "我方 1 隻其他的數碼寶貝可以耗費消耗值進化成我方廢卡區中擁有「自由種」特徵的紫色 Lv.4數碼寶貝卡",
                "可以支付费用，将我方另 1 只数码宝贝进化成我方废弃区中拥有“自由”特征的 Lv.4紫色数码宝贝卡牌",
        ),
        MODE_B_LABEL: PromptRef (
            "DNA digivolve this Digimon and 1 of your other Digimon into a Digimon card in your hand for the cost",
                "このデジモンと他の自分のデジモンで手札のデジモンカードにコストを支払ってジョグレス進化",
                "使用此數碼寶貝和我方其他數碼寶貝耗費消耗值合體進化成手牌中的數碼寶貝卡",
                "将此数码宝贝和我方其它数码宝贝支付费用合步进化成手牌中的数码宝贝卡牌",
        ),
        SOURCE_PICK: PromptRef (
            "Choose 1 of your other Digimon to digivolve into a level 4 purple [Free] trait Digimon card in your trash for its digivolution cost",
                "コストを支払って自分のトラッシュの特徴に「フリー」を持つ紫のLv.4のデジモンカードに進化させる、他の自分のデジモンを1体選ぶ",
                "選擇我方其他的 1 隻數碼寶貝，耗費消耗值進化成我方廢卡區中擁有「自由種」特徵的紫色 Lv.4數碼寶貝卡",
                "选择我方另 1 只数码宝贝，支付费用进化成我方废弃区中拥有“自由”特征的 Lv.4紫色数码宝贝卡牌",
        ),
        TRASH_PICK: PromptRef (
            "Choose 1 level 4 purple [Free] trait Digimon card in your trash to digivolve into for its digivolution cost",
                "コストを支払って進化する、自分のトラッシュの特徴に「フリー」を持つ紫のLv.4のデジモンカードを1枚選ぶ",
                "選擇要耗費消耗值進化成的我方廢卡區中 1 張擁有「自由種」特徵的紫色 Lv.4數碼寶貝卡",
                "选择要支付费用进化成的我方废弃区中 1 张拥有“自由”特征的 Lv.4紫色数码宝贝卡牌",
        ),
        DNA_SET_PROMPT: PromptRef (
            "Choose the Digimon card in your hand to DNA digivolve into and your other Digimon to DNA digivolve with this Digimon",
                "ジョグレス進化先の手札のデジモンカードと、このデジモンと共にジョグレス進化させる自分の他のデジモンを選ぶ",
                "選擇要耗費消耗值合體進化成的我方手牌數碼寶貝卡，以及與此數碼寶貝一起合體進化的我方其他的 1 隻數碼寶貝",
                "选择要支付费用合步进化成的我方手牌数码宝贝卡牌，以及与此数码宝贝一起合步进化的我方另 1 只数码宝贝",
        ),
    }
    ex3_010("EX3-010") {
        DINO_GATE: PromptRef (
            "Play 1 [Dinobeemon] from your trash without paying the cost?",
                "自分のトラッシュから「ディノビーモン」を1枚コストを支払わず登場させる？",
                "從我方廢卡區不需耗費消耗值登場 1 張「恐蜂獸」？",
                "从我方废弃区不支付费用登场1张“恐蜂兽”？",
        ),
        VEE_GATE: PromptRef (
            "Play 1 [Veemon] from your trash without paying the cost?",
                "自分のトラッシュから「ブイモン」を1枚コストを支払わず登場させる？",
                "從我方廢卡區不需耗費消耗值登場 1 張「V仔獸」？",
                "从我方废弃区不支付费用登场1张“V仔兽”？",
        ),
    }
    ex3_011("EX3-011") {
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with 5000 DP or less to delete",
                "消滅させるDP5000以下の相手のデジモンを1体選ぶ",
                "選擇要消滅的 1 隻DP值5000以下的對方數碼寶貝",
                "选择要消灭的 1 只 DP 不高于 5000 的对方数码宝贝",
        ),
    }
    ex3_013("EX3-013") {
        PLACE_PICK: PromptRef (
            "Place up to 3 different-numbered level 5 red/black cards with the Cyborg trait from your hand and/or trash as this Digimon's bottom digivolution cards (＜De-Digivolve 1＞ 1 opponent Digimon for each card placed)",
                "自分の手札やトラッシュから、特徴に「サイボーグ型」を持つ赤か黒のLv.5のカードをカードナンバーが異なるように3枚まで、このデジモンの進化元の下に置く（置いた1枚ごとに相手のデジモン1体を≪退化1≫）",
                "從我方手牌或廢卡區將至多 3 張卡片編號不同、擁有「生化型」特徵的紅色或黑色 Lv.5卡片放置在此數碼寶貝的進化元下面（每放置 1 張，對方 1 隻數碼寶貝《退化1》）",
                "从我方手牌或废弃区将最多3张卡牌编号不同、拥有“改造型”特征的红色或黑色Lv.5卡牌置于此数码宝贝的进化源最下方（每放置1张，对方1只数码宝贝《退化1》）",
        ),
        DEDIGI_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to ＜De-Digivolve 1＞",
                "≪退化1≫させる相手のデジモンを1体選ぶ",
                "選擇要《退化1》的對方數碼寶貝 1 隻",
                "选择要《退化1》的对方数码宝贝 1 只",
        ),
        PREVENT_GATE: PromptRef (
            "Trash 2 level 5 cards from this Digimon's digivolution cards to prevent it from being deleted or returned to the hand or deck?",
                "このデジモンの進化元のLv.5のカード2枚を破棄して、消滅せず、手札、デッキに戻らないようにする？",
                "廢除此數碼寶貝進化元中的 2 張 Lv.5卡片，使此數碼寶貝不會消滅、不會放回手牌或卡組？",
                "丢弃此数码宝贝进化源中的2张Lv.5卡牌，使此数码宝贝不会被消灭、不会放回到手牌或卡组？",
        ),
        PREVENT_PICK: PromptRef (
            "Choose 2 level 5 cards from this Digimon's digivolution cards to trash",
                "破棄するこのデジモンの進化元のLv.5のカード2枚を選ぶ",
                "選擇此數碼寶貝進化元中要廢除的 2 張 Lv.5卡片",
                "选择此数码宝贝进化源中要丢弃的2张Lv.5卡牌",
        ),
    }
    ex3_014("EX3-014") {
        DELETE_PROMPT: PromptRef (
            "Choose 1 of your opponent's Digimon (within the DP cap) to delete",
                "消滅させる相手のデジモン（DP上限以下）を1体選ぶ",
                "選擇要消滅的 1 隻對方數碼寶貝（DP值在上限內）",
                "选择要消灭的 1 只对方数码宝贝（DP 上限以下）",
        ),
    }
    ex3_015("EX3-015") {
        JAMMING_PICK: PromptRef (
            "Choose 1 of your blue Digimon to gain ＜Jamming＞ for the turn",
                "このターンの間、≪ジャミング≫を与える自分の青のデジモンを1体選ぶ",
                "選擇我方1隻藍色數碼寶貝，在這個回合獲得《干擾》",
                "选择我方1只蓝色数码宝贝，本回合获得《干扰》",
        ),
        PLACE_PICK: PromptRef (
            "Choose 1 blue level 5 or lower Digimon card from your hand to place as that Digimon's bottom digivolution card",
                "そのデジモンの進化元の下に置く、自分の手札の青のLv.5以下のデジモンカード1枚を選ぶ",
                "選擇我方手牌中1張藍色Lv.5以下的數碼寶貝卡片，放置在該數碼寶貝的進化元最下面",
                "选择我方手牌中1张等级不高于Lv.5的蓝色数码宝贝卡牌，置于该数码宝贝的进化源最下方",
        ),
    }
    ex3_017("EX3-017") {
        BLOCKER_PICK: PromptRef (
            "Choose 1 of your blue Digimon to gain ＜Blocker＞ until the end of your opponent's next turn. If this card was played from digivolution cards, also unsuspend that Digimon. Japanese text takes priority; the printed English omits next.",
                "次の相手のターン終了まで≪ブロッカー≫を得る青の自分のデジモンを1体選ぶ。このカードが進化元から登場していたとき、そのデジモンをアクティブにする。",
                "選擇我方 1 隻藍色數碼寶貝，使其在下一個對方回合結束前獲得《格擋》。若這張卡片從進化元中登場，再將該數碼寶貝置為活動狀態。",
                "选择我方的 1 只蓝色数码宝贝，使其直到下个对方的回合结束为止获得《阻挡者》效果。若此卡牌从进化源中登场，再将该数码宝贝转换为活跃状态。",
        ),
    }
    ex3_019("EX3-019") {
        PICK_DIGIMON: PromptRef (
            "Choose 1 of your opponent's Digimon to trash 1 chosen digivolution card from",
                "進化元を選んで1枚破棄する相手のデジモンを1体選ぶ",
                "選擇對方 1 隻數碼寶貝，選擇並廢除其進化元卡 1 張",
                "选择对方1只数码宝贝，选择并丢弃其1张进化源",
        ),
    }
    ex3_020("EX3-020") {
        GROUP_THIS_DIGIMON: HeadingRef (
            "This Digimon", "このデジモン", "此數碼寶貝", "此数码宝贝",
        ),
        GROUP_OTHER_DRAMON: HeadingRef (
            "1 of your other Digimon with [Dramon] in its name",
                "名称に「ドラモン」を含む他の自分のデジモン1体",
                "我方1隻其他名稱包含「龍獸」的數碼寶貝",
                "我方另1只名称中包含“龙兽”的数码宝贝",
        ),
        DNA_GATE: PromptRef (
            "DNA digivolve this Digimon and 1 of your other Digimon with [Dramon] in its name into a Digimon card in your hand by paying its DNA digivolution cost?",
                "このデジモンと名称に「ドラモン」を含む他の自分のデジモン1体で、手札のデジモンカードにコストを支払ってジョグレス進化させる？",
                "使用此數碼寶貝和我方 1 隻其他名稱包含「龍獸」的數碼寶貝，耗費消耗值合體進化成我方手牌中的數碼寶貝卡？",
                "支付费用，将此数码宝贝和我方另 1 只名称中包含“龙兽”的数码宝贝合步进化成我方手牌中的数码宝贝卡牌？",
        ),
        DNA_SET_PROMPT: PromptRef (
            "Choose the Digimon card in your hand to DNA digivolve into by paying its DNA digivolution cost, and 1 of your other Digimon with [Dramon] in its name to DNA digivolve with this Digimon",
                "コストを支払ってジョグレス進化する手札のデジモンカードと、このデジモンと共にジョグレス進化させる名称に「ドラモン」を含む他の自分のデジモン1体を選ぶ",
                "選擇要耗費消耗值合體進化成的我方手牌數碼寶貝卡，以及與此數碼寶貝一起合體進化的我方 1 隻其他名稱包含「龍獸」的數碼寶貝",
                "选择要支付费用合步进化成的我方手牌数码宝贝卡牌，以及与此数码宝贝一起合步进化的我方另 1 只名称中包含“龙兽”的数码宝贝",
        ),
    }
    ex3_021("EX3-021") {
        TRASH_TARGET: PromptRef (
            "Choose 1 of your opponent's Digimon to trash 2 of its digivolution cards",
                "進化元を2枚破棄する相手のデジモンを1体選ぶ",
                "選擇 1 隻要廢除 2 張進化元的對方數碼寶貝",
                "选择 1 只要丢弃 2 张进化源的对方数码宝贝",
        ),
        RESTRICT_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with no digivolution cards that can't attack or block until the end of their turn",
                "次の相手のターン終了までアタックもブロックもできなくなる、進化元のない相手のデジモンを1体選ぶ",
                "選擇 1 隻沒有進化元的對方數碼寶貝，在下一個對方回合結束前無法攻擊或格擋",
                "选择 1 只没有进化源的对方数码宝贝，直到下个对方的回合结束为止无法攻击或阻挡",
        ),
    }
    ex3_022("EX3-022") {
        PLAY_GATE: PromptRef (
            "Play 1 blue level 3 Digimon card from 1 of your blue Digimon's digivolution cards without paying the cost?",
                "青の自分のデジモン1体の進化元から、青のLv.3のデジモンカード1枚をコストを支払わず登場させる？",
                "從我方 1 隻藍色數碼寶貝的進化元中，不需耗費消耗值登場 1 張藍色 Lv.3數碼寶貝卡？",
                "从我方1只蓝色数码宝贝的进化源中，不支付费用登场1张Lv.3的蓝色数码宝贝卡牌？",
        ),
        PLAY_PICK: PromptRef (
            "Choose 1 blue level 3 Digimon card from 1 of your blue Digimon's digivolution cards to play without paying the cost",
                "青の自分のデジモン1体の進化元から、コストを支払わず登場させる青のLv.3のデジモンカード1枚を選ぶ",
                "選擇我方藍色數碼寶貝進化元中要不需耗費消耗值登場的 1 張藍色 Lv.3數碼寶貝卡",
                "选择我方蓝色数码宝贝进化源中要不支付费用登场的1张Lv.3的蓝色数码宝贝卡牌",
        ),
    }
    ex3_023("EX3-023") {
        PLAY_PICK: PromptRef (
            "From 1 of your blue Digimon's digivolution cards, choose up to 1 blue level 3 Digimon card or level 4 or lower Digimon card with [Aqua] or [Sea Animal] in one of its traits to play without paying the cost",
                "青の自分のデジモン1体の進化元から、青のLv.3のデジモンカードか特徴に「水棲」を含むLv.4以下のデジモンカードを1枚まで選び、コストを支払わずに登場させる",
                "從我方 1 隻藍色數碼寶貝的進化元中，選擇至多 1 張藍色 Lv.3數碼寶貝卡，或特徵含有「水棲」的 Lv.4以下數碼寶貝卡，不需耗費消耗值登場",
                "从我方 1 只蓝色数码宝贝的进化源中，选择最多 1 张 Lv.3蓝色数码宝贝卡牌，或特征中包含“水栖”且等级不高于Lv.4的数码宝贝卡牌，不支付费用登场",
        ),
        PLACE_PICK: PromptRef (
            "Choose up to 1 blue Digimon card in your hand to place as this Digimon's bottom digivolution card",
                "このデジモンの進化元の下に置く、手札の青のデジモンカードを1枚まで選ぶ",
                "選擇至多 1 張我方手牌中的藍色數碼寶貝卡，放置在此數碼寶貝的進化元最下面",
                "选择我方手牌中最多 1 张蓝色数码宝贝卡牌，置于此数码宝贝的进化源最下方",
        ),
        RETURN_GATE: PromptRef (
            "Return 1 of your opponent's Digimon of the same level as a Digimon you played from digivolution cards in this event to the bottom of its owner's deck?",
                "今回進化元から登場した自分のデジモンと同じLv.の相手のデジモンを1体、持ち主のデッキの下に戻す？",
                "將對方 1 隻和本次我方從進化元中登場的數碼寶貝相同Lv.的數碼寶貝放回持有者卡組下面？",
                "将对方 1 只与本次我方从进化源中登场的数码宝贝等级相同的数码宝贝放回到其卡组最下方？",
        ),
        RETURN_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon of the same level as a Digimon you played from digivolution cards in this event to return to the bottom of its owner's deck",
                "持ち主のデッキの下に戻す、今回進化元から登場した自分のデジモンと同じLv.の相手のデジモンを1体選ぶ",
                "選擇對方 1 隻和本次我方從進化元中登場的數碼寶貝相同Lv.的數碼寶貝，放回持有者卡組下面",
                "选择对方 1 只与本次我方从进化源中登场的数码宝贝等级相同的数码宝贝，放回到其卡组最下方",
        ),
    }
    ex3_024("EX3-024") {
        FORCE_GATE: PromptRef (
            "Suspend 1 of your Digimon with [Dramon] or [Examon] in its name to make 1 of your opponent's Digimon attack?",
                "[ドラモン]/[エグザモン]を名前に含む自分のデジモンを1体レストさせて、相手のデジモンを1体アタックさせる？",
                "使 1 隻名稱包含「龍獸」或「艾克薩獸」的我方數碼寶貝休息，讓 1 隻對方數碼寶貝攻擊？",
                "将 1 只名称中包含“龙兽”或“艾可萨兽”的我方数码宝贝转换为休息状态，让 1 只对方数码宝贝攻击？",
        ),
        SUSPEND_PICK: PromptRef (
            "Choose 1 of your Digimon with [Dramon] or [Examon] in its name to suspend (the cost)",
                "コストとしてレストさせる、名称に「ドラモン」か「エグザモン」を含む自分のデジモンを1体選ぶ",
                "選擇要使其休息作為代價的 1 隻名稱包含「龍獸」或「艾克薩獸」的我方數碼寶貝",
                "选择要转换为休息状态作为代价的 1 只名称中包含“龙兽”或“艾可萨兽”的我方数码宝贝",
        ),
        ATTACKER_PICK: PromptRef (
            "Choose 1 of your Digimon that must attack",
                "アタックさせる自分のデジモンを1体選ぶ",
                "選擇 1 隻必須攻擊的你的數碼寶貝",
                "选择 1 只必须攻击的你的数码宝贝",
        ),
    }
    ex3_025("EX3-025") {
        PLACE_GATE: PromptRef (
            "Place 1 [Trial of the Four Great Dragons] from your hand in your battle area?",
                "自分の手札から「四大竜の試練」を1枚バトルエリアに置く？",
                "從我方手牌將 1 張「四大龍的試煉」放置在我方戰鬥區？",
                "从我方手牌将1张“四大龙的试炼”置于我方战斗区？",
        ),
        PLACE_PICK: PromptRef (
            "Choose 1 [Trial of the Four Great Dragons] from your hand to place in your battle area",
                "自分の手札からバトルエリアに置く「四大竜の試練」1枚を選ぶ",
                "選擇我方手牌中要放置在我方戰鬥區的 1 張「四大龍的試煉」",
                "选择我方手牌中要置于我方战斗区的1张“四大龙的试炼”",
        ),
    }
    ex3_026("EX3-026") {
        PLAY_GATE: PromptRef (
            "Play 1 blue level 3 Digimon card, or 1 Digimon card with [Seadramon] in its name or [Aqua] or [Sea Animal] in one of its traits, from 1 of your blue Digimon's digivolution cards without paying the cost?",
                "青の自分のデジモン1体の進化元から、青のLv.3のデジモンカードか名称に「シードラモン」を含むか特徴に「水棲」を含むデジモンカード1枚をコストを支払わず登場させる？",
                "從我方 1 隻藍色數碼寶貝的進化元中，1 張藍色 Lv.3數碼寶貝卡，或名稱包含「超海龍獸」或特徵含有「水棲」的數碼寶貝卡，不需耗費消耗值登場？",
                "从我方 1 只蓝色数码宝贝的进化源中，不支付费用登场 1 张 Lv.3蓝色数码宝贝卡牌，或名称中包含“海龙兽”或特征中包含“水栖”的数码宝贝卡牌？",
        ),
        PLAY_PICK: PromptRef (
            "Choose 1 blue level 3 Digimon card, or 1 Digimon card with [Seadramon] in its name or [Aqua] or [Sea Animal] in one of its traits, from 1 of your blue Digimon's digivolution cards to play without paying the cost",
                "青の自分のデジモン1体の進化元から、コストを支払わず登場させる青のLv.3のデジモンカードか、名称に「シードラモン」を含むか特徴に「水棲」を含むデジモンカードを1枚選ぶ",
                "從我方 1 隻藍色數碼寶貝的進化元中，選擇 1 張藍色 Lv.3數碼寶貝卡，或名稱包含「超海龍獸」或特徵含有「水棲」的數碼寶貝卡，不需耗費消耗值登場",
                "从我方 1 只蓝色数码宝贝的进化源中，选择 1 张 Lv.3蓝色数码宝贝卡牌，或名称中包含“海龙兽”或特征中包含“水栖”的数码宝贝卡牌，不支付费用登场",
        ),
        ACTIVATE_GATE: PromptRef (
            "Activate 1 of this Digimon's [When Digivolving] effects?",
                "このデジモンの【進化時】効果を1つ発揮する？",
                "發揮此數碼寶貝的 1 項【進化時】效果？",
                "发动此数码宝贝的 1 个[进化时]效果？",
        ),
    }
    ex3_028("EX3-028") {
        GROUP_YELLOW_ANGEL: HeadingRef (
            "yellow card with [Angel], [Cherub], [Throne], [Authority], [Seraph], or [Virtue] in one of its traits",
                "特徴に「天使型」を含む黄のカード",
                "含有「天使型」特徵黃色的卡片",
                "特征中包含“天使型”的黄色卡牌",
        ),
        GROUP_FOUR_GREAT_DRAGONS: HeadingRef (
            "card with [Four Great Dragons] in its traits",
                "特徴に「四大竜」を持つカード",
                "擁有「四大龍」特徵的卡片",
                "拥有“四大龙”特征的卡牌",
        ),
        REVEAL_PROMPT: PromptRef (
            "Add 1 revealed yellow card with [Angel], [Cherub], [Throne], [Authority], [Seraph], or [Virtue] in one of its traits and 1 revealed card with the [Four Great Dragons] trait to your hand",
                "特徴に「天使型」を含む黄のカード1枚と特徴に「四大竜」を持つカード1枚を手札に加える",
                "將 1 張含有「天使型」特徵的黃色卡片和 1 張擁有「四大龍」特徵的卡片加入手牌",
                "将 1 张特征中包含“天使型”的黄色卡牌和 1 张拥有“四大龙”特征的卡牌加入手牌",
        ),
    }
    ex3_029("EX3-029") {
        SEARCH_PROMPT: PromptRef (
            "Look at all of your security cards, choose 1 to reveal and add to your hand. If it is yellow, activate ＜Recovery +1 (Deck)＞. Then, shuffle your security stack.",
                "自分のセキュリティの内容を全て確認し、その中の1枚をオープンして手札に加える。そのカードが黄なら、≪リカバリー+1《デッキ》≫。その後、自分のセキュリティをシャッフルする。",
                "查看我方安全區卡片全部的內容，選擇其中 1 張翻開並加入手牌。該卡片為黃色時，《復活+1《卡組》》。之後，將我方安全區卡片洗牌。",
                "查看我方所有的安防卡牌内容，选择其中 1 张翻开并加入手牌。该卡牌为黄色时，《恢复+1〈卡组〉》。此后，将我方的安防卡牌进行洗牌。",
        ),
    }
    ex3_030("EX3-030") {
        RUSH_PICK: PromptRef (
            "Choose 1 of the played Digimon to gain ＜Rush＞ for the turn",
                "登場したデジモン1体を選び、このターンの間、≪速攻≫を与える",
                "選擇1隻登場的數碼寶貝，在這個回合獲得《速攻》",
                "选择1只登场的数码宝贝，本回合获得《速攻》",
        ),
        GROUP_YELLOW_ANGEL: HeadingRef (
            "yellow card with [Angel], [Cherub], [Throne], [Authority], [Seraph], or [Virtue] in one of its traits",
                "特徴に「天使型」を含む黄のカード",
                "含有「天使型」特徵黃色的卡片",
                "特征中包含“天使型”的黄色卡牌",
        ),
        GROUP_FOUR_GREAT_DRAGONS: HeadingRef (
            "card with [Four Great Dragons] in its traits",
                "特徴に「四大竜」を持つカード",
                "擁有「四大龍」特徵的卡片",
                "拥有“四大龙”特征的卡牌",
        ),
        REVEAL_PROMPT: PromptRef (
            "Add 1 yellow card with [Angel], [Cherub], [Throne], [Authority], [Seraph] or [Virtue] in one of its traits and 1 card with the [Four Great Dragons] trait to your hand",
                "特徴に「天使型」を含む黄のカード1枚と特徴に「四大竜」を持つカード1枚を手札に加える",
                "將 1 張含有「天使型」特徵黃色的卡片與 1 張擁有「四大龍」特徵的卡片加入手牌",
                "将 1 张特征中包含“天使型”的黄色卡牌与 1 张拥有“四大龙”特征的卡牌加入手牌",
        ),
    }
    ex3_031("EX3-031") {
        RUSH_PICK: PromptRef (
            "Choose 1 of your newly played Digimon with the Four Great Dragons trait to gain ＜Rush＞ for the turn",
                "このターンの間≪速攻≫を得る、登場した特徴「四大竜」を持つ自分のデジモン1体を選ぶ",
                "選擇我方剛登場的 1 隻擁有「四大龍」特徵的數碼寶貝在這個回合獲得《速攻》",
                "选择我方刚登场的1只拥有“四大龙”特征的数码宝贝在本回合获得《速攻》",
        ),
        GROUP_YELLOW_DRAMON: HeadingRef (
            "yellow card with [Dramon] in its name",
                "名称に「ドラモン」を含む黄のカード",
                "名稱包含「龍獸」黃色的卡片",
                "名称中包含“龙兽”的黄色卡牌",
        ),
        GROUP_FOUR_GREAT_DRAGONS: HeadingRef (
            "card with [Four Great Dragons] in its traits",
                "特徴に「四大竜」を持つカード",
                "擁有「四大龍」特徵的卡片",
                "拥有“四大龙”特征的卡牌",
        ),
        ADD_DRAMON_PROMPT: PromptRef (
            "Add 1 yellow [Dramon]-name card to your hand",
                "名前に「ドラモン」を含む黄色のカードを1枚手札に加える",
                "將 1 張名稱包含「龍獸」的黃色卡片加入手牌",
                "将 1 张名称中包含“龙兽”的黄色卡牌加入手牌",
        ),
        ADD_FGD_PROMPT: PromptRef (
            "Add 1 revealed card with the Four Great Dragons trait to your hand",
                "オープンしたカードから特徴に「四大竜」を持つカード1枚を手札に加える",
                "將 1 張翻開的擁有「四大龍」特徵的卡片加入手牌",
                "将1张翻开的拥有“四大龙”特征的卡牌加入手牌",
        ),
        ADD_ONE_PROMPT: PromptRef (
            "Add 1 revealed card to your hand",
                "オープンしたカードを1枚手札に加える",
                "將 1 張翻開的卡片加入手牌",
                "将 1 张翻开的卡牌加入手牌",
        ),
    }
    ex3_032("EX3-032") {
        SA_PROMPT: PromptRef (
            "Choose 1 of your opponent's Digimon to gain ＜Security Attack -2＞ until the end of your opponent's next turn. Japanese text takes priority; the printed English omits next.",
                "次の相手のターン終了まで≪セキュリティアタック-2≫を与える相手のデジモンを1体選ぶ",
                "選擇對方 1 隻數碼寶貝，使其在下一個對方回合結束前獲得《安全區攻擊-2》",
                "选择对方的 1 只数码宝贝，使其直到下个对方的回合结束为止获得《安防攻击-2》效果",
        ),
    }
    ex3_033("EX3-033") {
        PLACE_GATE: PromptRef (
            "Place 1 [Trial of the Four Great Dragons] from your hand in your battle area?",
                "自分の手札から「四大竜の試練」を1枚バトルエリアに置く？",
                "從我方手牌將1張「四大龍的試煉」放置在我方戰鬥區？",
                "从我方手牌将1张“四大龙的试炼”置于我方战斗区？",
        ),
        PLACE_PICK: PromptRef (
            "Choose the [Trial of the Four Great Dragons] to place in your battle area",
                "バトルエリアに置く、自分の手札の「四大竜の試練」1枚を選ぶ",
                "選擇我方手牌中要放置在我方戰鬥區的1張「四大龍的試煉」",
                "选择我方手牌中要置于我方战斗区的1张“四大龙的试炼”",
        ),
    }
    ex3_034("EX3-034") {
        PLACE_GATE: PromptRef (
            "Place 1 [Trial of the Four Great Dragons] from your hand in your battle area?",
                "自分の手札から「四大竜の試練」を1枚バトルエリアに置く？",
                "從我方手牌將 1 張「四大龍的試煉」放置在我方戰鬥區？",
                "从我方手牌将1张“四大龙的试炼”置于我方战斗区？",
        ),
        PLACE_PICK: PromptRef (
            "Choose 1 [Trial of the Four Great Dragons] from your hand to place in your battle area",
                "自分の手札からバトルエリアに置く「四大竜の試練」1枚を選ぶ",
                "選擇我方手牌中要放置在我方戰鬥區的 1 張「四大龍的試煉」",
                "选择我方手牌中要置于我方战斗区的1张“四大龙的试炼”",
        ),
        DEBUFF_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to get -3000 DP for the turn",
                "このターン中DP-3000する相手のデジモンを1体選ぶ",
                "選擇對方 1 隻數碼寶貝在這個回合 DP值-3000",
                "选择对方1只数码宝贝在本回合DP-3000",
        ),
    }
    ex3_035("EX3-035") {
        RETURN_GATE: PromptRef (
            "Return 1 [Four Great Dragons] trait card from your trash to your hand?",
                "自分のトラッシュから特徴に「四大竜」を持つカードを1枚手札に戻す？",
                "從我方廢卡區中將 1 張擁有「四大龍」特徵的卡片放回手牌？",
                "从我方的废弃区中将 1 张拥有“四大龙”特征的卡牌放回到手牌中？",
        ),
        RETURN_PICK: PromptRef (
            "Choose 1 [Four Great Dragons] trait card in your trash to return to your hand",
                "手札に戻す、特徴に「四大竜」を持つカードを自分のトラッシュから1枚選ぶ",
                "選擇我方廢卡區中 1 張擁有「四大龍」特徵的卡片放回手牌",
                "选择我方废弃区中 1 张拥有“四大龙”特征的卡牌放回到手牌中",
        ),
        DP_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to get -6000 DP for the turn",
                "このターン、DPを-6000する相手のデジモンを1体選ぶ",
                "選擇對方 1 隻數碼寶貝，使其於此回合內DP值-6000",
                "选择对方 1 只数码宝贝，使其本回合中DP-6000",
        ),
        COST_GATE: PromptRef (
            "Return 1 [Magnadramon], 1 [Azulongmon], and 1 [Megidramon] from your trash to the bottom of your deck in any order to trash your opponent's top 2 security cards?",
                "自分のトラッシュから「ホーリードラモン」と「チンロンモン」と「メギドラモン」1枚ずつを好きな順番でデッキの下に戻し、相手のセキュリティを上から2枚破棄する？",
                "從我方廢卡區中，將「聖龍獸」「青龍獸」「滅世魔龍獸」各 1 張依任意順序放回卡組下面，並從對方安全區最上面廢除 2 張卡片？",
                "从我方的废弃区中，将“圣龙兽”“青龙兽”“灭世龙兽”各 1 张自选顺序放回到卡组最下方，并丢弃对方安防区最上方的 2 张卡牌？",
        ),
        COST_CARD_PICK: PromptRef (
            "Choose the card to return to the bottom of the deck", "デッキの下に戻すカードを選ぶ", "選擇要放回卡組下面的卡片", "选择要放回卡组最下方的卡牌",
        ),
    }
    ex3_036("EX3-036") {
        PLACE_GATE: PromptRef (
            "Place 1 [Trial of the Four Great Dragons] from your hand in your battle area?",
                "自分の手札から「四大竜の試練」を1枚バトルエリアに置く？",
                "從我方手牌將1張「四大龍的試煉」放置在我方戰鬥區？",
                "从我方手牌将1张“四大龙的试炼”置于我方战斗区？",
        ),
        PLACE_PICK: PromptRef (
            "Choose the [Trial of the Four Great Dragons] to place in your battle area",
                "バトルエリアに置く、自分の手札の「四大竜の試練」1枚を選ぶ",
                "選擇我方手牌中要放置在我方戰鬥區的1張「四大龍的試煉」",
                "选择我方手牌中要置于我方战斗区的1张“四大龙的试炼”",
        ),
    }
    ex3_037("EX3-037") {
        GROUP_GREEN_BLUE_DRAMON: HeadingRef (
            "green or blue card with [Dramon] in its name",
                "名称に「ドラモン」を含む緑か青のカード",
                "名稱包含「龍獸」綠色或藍色的卡片",
                "名称中包含“龙兽”的绿色或蓝色卡牌",
        ),
        GROUP_EXAMON: HeadingRef (
            "card with [Examon] in its name",
                "名称に「エグザモン」を含むカード",
                "名稱包含「艾克薩獸」的卡片",
                "名称中包含“艾可萨兽”的卡牌",
        ),
        REVEAL_PROMPT: PromptRef (
            "Add 1 green/blue [Dramon]-name card and 1 [Examon]-name card to your hand",
                "名前に「ドラモン」を含む緑か青のカード1枚と名前に「エグザモン」を含むカード1枚を手札に加える",
                "將 1 張名稱包含「龍獸」的綠色或藍色卡片與 1 張名稱包含「艾克薩獸」的卡片加入手牌",
                "将 1 张名称中包含“龙兽”的绿色或蓝色卡牌与 1 张名称中包含“艾可萨兽”的卡牌加入手牌",
        ),
    }
    ex3_038("EX3-038") {
        SUSPEND_OPP: PromptRef (
            "Choose 1 of your opponent's Digimon to suspend",
                "レストさせる相手のデジモンを1体選ぶ",
                "選擇要使其休息的對方數碼寶貝 1 隻",
                "选择要转换为休息状态的对方数码宝贝 1 只",
        ),
    }
    ex3_040("EX3-040") {
        SUSPEND_GATE: PromptRef (
            "Suspend this Digimon to reduce the play cost of your green Digimon card being played by 1?",
                "このデジモンをレストさせて、登場する緑の自分のデジモンカードの支払う登場コスト-1？",
                "使此數碼寶貝休息，使我方即將登場的綠色數碼寶貝卡耗費登場消耗值-1？",
                "将此数码宝贝转换为休息状态，使我方将要登场的绿色数码宝贝卡牌需支付的登场费用-1？",
        ),
        SUSPEND_OPP: PromptRef (
            "Choose 1 of your opponent's Digimon to suspend",
                "レストさせる相手のデジモンを1体選ぶ",
                "選擇要使其休息的對方數碼寶貝 1 隻",
                "选择要转换为休息状态的对方数码宝贝 1 只",
        ),
    }
    ex3_041("EX3-041") {
        GROUP_THIS_DIGIMON: HeadingRef (
            "This Digimon", "このデジモン", "此數碼寶貝", "此数码宝贝",
        ),
        GROUP_OTHER_DRAMON: HeadingRef (
            "1 of your other Digimon with [Dramon] in its name",
                "名称に「ドラモン」を含む他の自分のデジモン1体",
                "我方1隻其他名稱包含「龍獸」的數碼寶貝",
                "我方另1只名称中包含“龙兽”的数码宝贝",
        ),
        DNA_GATE: PromptRef (
            "DNA digivolve this Digimon and 1 of your other Digimon with [Dramon] in its name into a Digimon card in your hand by paying its DNA digivolution cost?",
                "このデジモンと名称に「ドラモン」を含む他の自分のデジモン1体で、手札のデジモンカードにコストを支払ってジョグレス進化させる？",
                "使用此數碼寶貝和我方 1 隻其他名稱包含「龍獸」的數碼寶貝，耗費消耗值合體進化成我方手牌中的數碼寶貝卡？",
                "支付费用，将此数码宝贝和我方另 1 只名称中包含“龙兽”的数码宝贝合步进化成我方手牌中的数码宝贝卡牌？",
        ),
        DNA_SET_PROMPT: PromptRef (
            "Choose the Digimon card in your hand to DNA digivolve into by paying its DNA digivolution cost, and 1 of your other Digimon with [Dramon] in its name to DNA digivolve with this Digimon",
                "コストを支払ってジョグレス進化する手札のデジモンカードと、このデジモンと共にジョグレス進化させる名称に「ドラモン」を含む他の自分のデジモン1体を選ぶ",
                "選擇要耗費消耗值合體進化成的我方手牌數碼寶貝卡，以及與此數碼寶貝一起合體進化的我方 1 隻其他名稱包含「龍獸」的數碼寶貝",
                "选择要支付费用合步进化成的我方手牌数码宝贝卡牌，以及与此数码宝贝一起合步进化的我方另 1 只名称中包含“龙兽”的数码宝贝",
        ),
    }
    ex3_042("EX3-042") {
        SUSPEND_OPP: PromptRef (
            "Choose 1 of your opponent's Digimon to suspend",
                "レストさせる相手のデジモンを1体選ぶ",
                "選擇要使其休息的對方數碼寶貝 1 隻",
                "选择要转换为休息状态的对方数码宝贝 1 只",
        ),
    }
    ex3_043("EX3-043") {
        SUSPEND_GATE: PromptRef (
            "Suspend 1 of your Digimon to reduce this digivolution's cost by 3? (＜Digisorption -3＞)",
                "自分のデジモン1体をレストさせて、この進化の支払うコスト-3にする？（≪吸収進化-3≫）",
                "讓我方 1 隻數碼寶貝休息，使此進化耗費的消耗值 -3？（《吸收進化-3》）",
                "让我方 1 只数码宝贝转换为休息状态，使此进化需支付的费用 -3？（《吸收进化-3》）",
        ),
        SUSPEND_PICK: PromptRef (
            "Choose 1 of your Digimon to suspend",
                "レストさせる自分のデジモンを1体選ぶ",
                "選擇要使其休息的 1 隻我方數碼寶貝",
                "选择要转换为休息状态的 1 只我方数码宝贝",
        ),
    }
    ex3_044("EX3-044") {
        SUSPEND_OPP: PromptRef (
            "Choose 1 of your opponent's Digimon to suspend",
                "レストさせる相手のデジモンを1体選ぶ",
                "選擇要使其休息的對方數碼寶貝 1 隻",
                "选择要转换为休息状态的对方数码宝贝 1 只",
        ),
    }
    ex3_045("EX3-045") {
        SUSPEND_GATE: PromptRef (
            "Suspend 1 Digimon?",
                "デジモンを1体レストさせる？",
                "使 1 隻數碼寶貝休息？",
                "将 1 只数码宝贝转换为休息状态？",
        ),
        SUSPEND_PICK: PromptRef (
            "Choose 1 Digimon to suspend",
                "レストさせるデジモンを1体選ぶ",
                "選擇要使其休息的數碼寶貝 1 隻",
                "选择要转换为休息状态的数码宝贝 1 只",
        ),
        RETURN_PICK: PromptRef (
            "Choose 1 of your opponent's suspended Digimon to return to the bottom of its owner's deck",
                "相手のレスト状態のデジモンを1体選び、持ち主のデッキの下に戻す",
                "選擇 1 隻對方休息狀態的數碼寶貝，放回其持有者卡組下面",
                "选择 1 只对方休息状态的数码宝贝，放回到其持有者卡组最下方",
        ),
    }
    ex3_048("EX3-048") {
        GROUP_DRAGON_DIGIMON: HeadingRef (
            "Digimon card with [Rock Dragon], [Earth Dragon], [Bird Dragon], [Machine Dragon], or [Sky Dragon] in its traits",
                "特徴に「岩竜型」か「地竜型」か「鳥竜型」か「機竜型」か「天竜型」を持つデジモンカード",
                "擁有「岩龍型」或「地龍型」或「鳥龍型」或「機龍型」或「天龍型」特徵的數碼寶貝卡",
                "拥有“岩龙型”或“地龙型”或“鸟龙型”或“机龙型”或“天龙型”特征的数码宝贝卡牌",
        ),
        GROUP_HINA_KURIHARA: HeadingRef (
            "[Hina Kurihara]",
                "「栗原ヒナ」",
                "「栗原陽菜」",
                "“栗原阳菜”",
        ),
        REVEAL_PROMPT: PromptRef (
            "Add 1 Digimon card with [Rock Dragon], [Earth Dragon], [Bird Dragon], [Machine Dragon], or [Sky Dragon] in its traits and 1 [Hina Kurihara] among the revealed cards to your hand",
                "オープンしたカードから、特徴に「岩竜型」か「地竜型」か「鳥竜型」か「機竜型」か「天竜型」を持つデジモンカード1枚と「栗原ヒナ」1枚を手札に加える",
                "從翻開的卡片中，將 1 張擁有「岩龍型」或「地龍型」或「鳥龍型」或「機龍型」或「天龍型」特徵的數碼寶貝卡片與 1 張「栗原陽菜」加入手牌",
                "从翻开的卡牌中，将 1 张拥有“岩龙型”或“地龙型”或“鸟龙型”或“机龙型”或“天龙型”特征的数码宝贝卡牌与 1 张“栗原阳菜”加入手牌",
        ),
    }
    ex3_051("EX3-051") {
        DIGI_PLAY_GATE: PromptRef (
            "Play 1 revealed Digimon card with the [D-Brigade] trait and a play cost of 5 or less without paying the cost?",
                "オープンしたカードから、特徴「D-ブリガード」を持つ登場コスト5以下のデジモンカード1枚をコストを支払わずに登場させる？",
                "從翻開的卡片不需耗費消耗值登場 1 張登場消耗值5以下、擁有「D-旅團」特徵的數碼寶貝卡片？",
                "从翻开的卡牌不支付费用登场 1 张登场费用不高于5、拥有“D-旅团”特征的数码宝贝卡牌？",
        ),
        COMMAND_PLAY_GATE: PromptRef (
            "Play 1 revealed [Commandramon] without paying the cost?",
                "オープンした「コマンドラモン」1枚をコストを支払わずに登場させる？",
                "從翻開的卡片不需耗費消耗值登場 1 張「突擊龍獸」？",
                "从翻开的卡牌不支付费用登场 1 张“突击龙兽”？",
        ),
    }
    ex3_052("EX3-052") {
        DEDIGI_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to ＜De-Digivolve 1＞",
                "≪退化1≫させる相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝進行《退化1》",
                "选择 1 只对方数码宝贝进行《退化1》",
        ),
    }
    ex3_053("EX3-053") {
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with a play cost of 5 or less to delete. If no Digimon is deleted, the restriction lasts until the end of your opponent's next turn. Japanese text takes priority; the printed English omits next.",
                "消滅させる登場コスト5以下の相手のデジモンを1体選ぶ",
                "選擇要消滅的 1 隻登場消耗值5以下的對方數碼寶貝",
                "选择要消灭的 1 只登场费用不高于5的对方数码宝贝",
        ),
    }
    ex3_054("EX3-054") {
        RETURN_PICK: PromptRef (
            "Choose up to 5 cards with the [D-Brigade] trait from your trash to return to the top of your deck (−1 digivolution cost each)",
                "自分のトラッシュから、特徴に「D-ブリガード」を持つカード5枚までを選び、デッキの上に戻す（1枚につき進化コスト-1）",
                "從我方廢卡區選擇至多5張擁有「D-旅團」特徵的卡片，放回卡組上面（每張進化消耗值-1）",
                "从我方废弃区选择最多5张拥有“D-旅团”特征的卡牌，放回到卡组最上方（每张进化费用-1）",
        ),
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with a play cost no higher than the play cost of the Digimon you played to delete",
                "登場したデジモンの登場コスト以下の相手のデジモン1体を選んで消滅させる",
                "選擇要消滅的對方1隻登場消耗值在我方登場的數碼寶貝的登場消耗值以下的數碼寶貝",
                "选择要消灭的对方1只登场费用不高于我方登场的数码宝贝的登场费用的数码宝贝",
        ),
    }
    ex3_055("EX3-055") {
        GROUP_IMPERIALDRAMON_OR_FREE_ADD: HeadingRef (
            "purple or red card with [Imperialdramon] in its name or [Free] in its traits",
                "特徴に「フリー」を持つ紫か赤のカードか名称に「インペリアルドラモン」を含むカード",
                "擁有「自由種」特徵紫色或紅色的卡片或名稱包含「帝皇龍甲獸」的卡片",
                "拥有“自由”特征的紫色或红色卡牌或名称中包含“帝皇龙甲兽”的卡牌",
        ),
        GROUP_IMPERIALDRAMON_OR_FREE_TRASH: HeadingRef (
            "purple or red card with [Imperialdramon] in its name or [Free] in its traits",
                "特徴に「フリー」を持つ紫か赤のカードか名称に「インペリアルドラモン」を含むカード",
                "擁有「自由種」特徵紫色或紅色的卡片或名稱包含「帝皇龍甲獸」的卡片",
                "拥有“自由”特征的紫色或红色卡牌或名称中包含“帝皇龙甲兽”的卡牌",
        ),
        ADD_PROMPT: PromptRef (
            "Add 1 revealed card with [Imperialdramon] in its name or a revealed purple/red card with the Free trait to your hand",
                "名称に「インペリアルドラモン」を含むカードか特徴に「フリー」を持つ紫か赤のカードを1枚手札に加える",
                "將 1 張名稱包含「帝皇龍甲獸」的卡片或擁有「自由種」特徵的紫色或紅色卡片加入手牌",
                "将1张名称中包含“帝皇龙甲兽”的卡牌或拥有“自由”特征的紫色或红色卡牌加入手牌",
        ),
        TRASH_PROMPT: PromptRef (
            "Trash 1 revealed card with [Imperialdramon] in its name or a revealed purple/red card with the Free trait",
                "名称に「インペリアルドラモン」を含むカードか特徴に「フリー」を持つ紫か赤のカードを1枚破棄する",
                "廢除 1 張名稱包含「帝皇龍甲獸」的卡片或擁有「自由種」特徵的紫色或紅色卡片",
                "丢弃1张名称中包含“帝皇龙甲兽”的卡牌或拥有“自由”特征的紫色或红色卡牌",
        ),
    }
    ex3_056("EX3-056") {
        DELETE_PROMPT: PromptRef (
            "Choose 1 of your opponent's Digimon with 3000 DP or less to delete",
                "DP3000以下の相手のデジモンを1体選んで消滅させる",
                "選擇要消滅的 1 隻DP值3000以下的對方數碼寶貝",
                "选择要消灭的 1 只DP不高于3000的对方数码宝贝",
        ),
    }
    ex3_057("EX3-057") {
        DELETE_PROMPT: PromptRef (
            "Choose 1 of your opponent's Digimon with 3000 DP or less to delete",
                "DP3000以下の相手のデジモンを1体選んで消滅させる",
                "選擇 1 隻 DP值3000以下的對方數碼寶貝消滅",
                "选择 1 只 DP不高于3000的对方数码宝贝消灭",
        ),
        COST_GATE: PromptRef (
            "Delete 1 of your other Digimon so this Digimon gains ＜Security Attack +1＞ for the turn?",
                "他の自分のデジモンを1体消滅させ、このデジモンにこのターン≪セキュリティアタック+1≫を得させる？",
                "消滅 1 隻我方其他數碼寶貝，讓此數碼寶貝這個回合獲得《安全區攻擊+1》？",
                "消灭 1 只我方其他数码宝贝，让此数码宝贝本回合获得《安防攻击+1》？",
        ),
        COST_PICK: PromptRef (
            "Choose 1 of your other Digimon to delete (the cost)",
                "コストとして消滅させる他の自分のデジモンを1体選ぶ",
                "選擇要作為代價消滅的我方 1 隻其他數碼寶貝",
                "选择要作为代价消灭的我方 1 只其他数码宝贝",
        ),
    }
    ex3_058("EX3-058") {
        GROUP_THIS_DIGIMON: HeadingRef (
            "This Digimon", "このデジモン", "此數碼寶貝", "此数码宝贝",
        ),
        GROUP_OTHER_DIGIMON: HeadingRef (
            "one of your other Digimon",
                "他の自分のデジモン",
                "我方其他數碼寶貝",
                "我方其它数码宝贝",
        ),
        MODE_PROMPT: PromptRef (
            "Choose which [When Digivolving] effect to activate",
                "発揮する【進化時】効果を選ぶ",
                "選擇要發揮的【進化時】效果",
                "选择要发动的【进化时】效果",
        ),
        MODE_A_LABEL: PromptRef (
            "Digivolve 1 of your other Digimon into a red level 4 Digimon card with the Free trait in your trash for the cost",
                "他の自分のデジモン1体を、自分のトラッシュの特徴「フリー」を持つ赤のLv.4デジモンカードにコストを支払って進化",
                "我方 1 隻其他數碼寶貝耗費消耗值進化成我方廢卡區中擁有「自由種」特徵的紅色 Lv.4數碼寶貝卡",
                "支付费用，将我方另1只数码宝贝进化成我方废弃区中拥有“自由”特征的Lv.4红色数码宝贝卡牌",
        ),
        MODE_B_LABEL: PromptRef (
            "DNA digivolve this Digimon and 1 of your other Digimon into a Digimon card in your hand for the cost",
                "このデジモンと他の自分のデジモンで手札のデジモンカードにコストを支払ってジョグレス進化",
                "使用此數碼寶貝和我方其他數碼寶貝耗費消耗值合體進化成手牌中的數碼寶貝卡",
                "将此数码宝贝和我方其它数码宝贝支付费用合步进化成手牌中的数码宝贝卡牌",
        ),
        SOURCE_PICK: PromptRef (
            "Choose 1 of your other Digimon to digivolve into a red level 4 Digimon card with the Free trait in your trash",
                "自分のトラッシュの特徴に「フリー」を持つ赤のLv.4のデジモンカードに進化させる、他の自分のデジモンを1体選ぶ",
                "選擇我方另 1 隻數碼寶貝，要進化成我方廢卡區中擁有「自由種」特徵的紅色 Lv.4數碼寶貝卡",
                "选择我方另1只数码宝贝，要进化成我方废弃区中拥有“自由”特征的Lv.4红色数码宝贝卡牌",
        ),
        TRASH_PICK: PromptRef (
            "Choose 1 red level 4 Digimon card with the Free trait in your trash to digivolve into",
                "進化先にする、自分のトラッシュの特徴に「フリー」を持つ赤のLv.4のデジモンカード1枚を選ぶ",
                "選擇我方廢卡區中要進化成的 1 張擁有「自由種」特徵的紅色 Lv.4數碼寶貝卡",
                "选择我方废弃区中要进化成的1张拥有“自由”特征的Lv.4红色数码宝贝卡牌",
        ),
        DNA_SET_PROMPT: PromptRef (
            "Choose 1 Digimon card in your hand to DNA digivolve into and 1 of your other Digimon to DNA digivolve with this Digimon",
                "ジョグレス進化先の自分の手札のデジモンカード1枚と、このデジモンと共にジョグレス進化させる他の自分のデジモン1体を選ぶ",
                "選擇我方手牌中要合體進化成的 1 張數碼寶貝卡，以及與此數碼寶貝一起合體進化的我方另 1 隻數碼寶貝",
                "选择我方手牌中要合步进化成的1张数码宝贝卡牌，以及与此数码宝贝一起合步进化的我方另1只数码宝贝",
        ),
    }
    ex3_059("EX3-059") {
        SUSPEND_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to suspend",
                "レストさせる相手のデジモンを1体選ぶ",
                "選擇要使其休息的對方 1 隻數碼寶貝",
                "选择 1 只对方数码宝贝转换为休息状态",
        ),
    }
    ex3_061("EX3-061") {
        PLAY_PAILDRAMON_GATE: PromptRef (
            "Play 1 [Paildramon] from your trash without paying the cost?",
                "自分のトラッシュから「パイルドラモン」を1枚コストを支払わず登場させる？",
                "從我方廢卡區不需耗費消耗值登場 1 張「機甲龍獸」？",
                "从我方废弃区不支付费用登场1张“机甲龙兽”？",
        ),
        PLAY_WORMMON_GATE: PromptRef (
            "Play 1 [Wormmon] from your trash without paying the cost?",
                "自分のトラッシュから「ワームモン」を1枚コストを支払わず登場させる？",
                "從我方廢卡區不需耗費消耗值登場 1 張「蟲蟲獸」？",
                "从我方废弃区不支付费用登场1张“虫虫兽”？",
        ),
    }
    ex3_063("EX3-063") {
        OPP_KEEP: PromptRef (
            "Choose 1 of your Digimon to keep (all your OTHER Digimon will be deleted)",
                "残す自分のデジモンを1体選ぶ（他の自分のデジモンはすべて消滅する）",
                "選擇 1 隻你的數碼寶貝保留（你的其他數碼寶貝都會被消滅）",
                "选择 1 只你的数码宝贝保留（你的其他数码宝贝都会被消灭）",
        ),
        DV_TARGET: PromptRef (
            "Choose 1 [Imperialdramon: Fighter Mode] from your hand for this Digimon to digivolve into by paying the digivolution cost",
                "このデジモンが進化コストを支払って進化する、自分の手札の「インペリアルドラモン：ファイターモード」1枚を選ぶ",
                "從我方手牌選擇1張「帝皇龍甲獸：戰鬥型態」，讓此數碼寶貝耗費進化消耗值進化",
                "从我方手牌选择1张“帝皇龙甲兽：战士形态”，支付进化费用让此数码宝贝进化",
        ),
    }
    ex3_064("EX3-064") {
        DELETE_PROMPT: PromptRef (
            "Choose 1 of your opponent's level 5 or lower Digimon to delete (increase the maximum level by 1 if played by Trial of the Four Great Dragons)",
                "消滅させるLv.5以下の相手のデジモン1体を選ぶ（「四大竜の試練」の効果で登場していたとき、選べるLv.+1）",
                "選擇要消滅的對方 1 隻 Lv.5以下的數碼寶貝（以「四大龍的試煉」的效果登場時，可以選擇的 Lv.+1）",
                "选择要消灭的对方1只等级不高于Lv.5的数码宝贝（通过“四大龙的试炼”的效果登场时，可以选择的Lv.+1）",
        ),
        PLACE_GATE: PromptRef (
            "Place 1 [Trial of the Four Great Dragons] from your hand in your battle area?",
                "自分の手札から「四大竜の試練」を1枚バトルエリアに置く？",
                "從我方手牌將 1 張「四大龍的試煉」放置在我方戰鬥區？",
                "从我方手牌将1张“四大龙的试炼”置于我方战斗区？",
        ),
        PLACE_PICK: PromptRef (
            "Choose 1 [Trial of the Four Great Dragons] from your hand to place in your battle area",
                "自分の手札からバトルエリアに置く「四大竜の試練」1枚を選ぶ",
                "選擇我方手牌中要放置在我方戰鬥區的 1 張「四大龍的試煉」",
                "选择我方手牌中要置于我方战斗区的1张“四大龙的试炼”",
        ),
    }
    ex3_065("EX3-065") {
        SUSPEND_GATE: PromptRef (
            "Suspend [Hina Kurihara] to activate 1 [On Play] effect of the Digimon you just digivolved into?",
                "「栗原ヒナ」をレストさせて、進化したデジモンの【登場時】効果1つを発揮する？",
                "使「栗原陽菜」休息，發揮剛進化的數碼寶貝的 1 項【登場時】效果？",
                "将“栗原阳菜”转换为休息状态，发动刚进化的数码宝贝的 1 个【登场时】效果？",
        ),
    }
    ex3_066("EX3-066") {
        DEDIGI_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to ＜De-Digivolve 3＞",
                "≪退化3≫させる相手のデジモンを1体選ぶ",
                "選擇要《退化3》的對方數碼寶貝 1 隻",
                "选择要《退化3》的对方数码宝贝 1 只",
        ),
        CYBORG_PICK: PromptRef (
            "Choose 1 card with the [Cyborg] trait from your hand or trash to place",
                "自分の手札かトラッシュから、置く、特徴に「サイボーグ型」を持つカード1枚を選ぶ",
                "從我方手牌或廢卡區選擇要放置的1張擁有「生化型」特徵的卡片",
                "从我方手牌或废弃区选择要放置的1张拥有“改造型”特征的卡牌",
        ),
        HOST_PICK: PromptRef (
            "Choose 1 of your level 6 Digimon with the [Machine] trait to place the card with the [Cyborg] trait under as its bottom digivolution card",
                "特徴に「サイボーグ型」を持つカードを進化元の下に置く、特徴に「マシーン型」を持つLv.6の自分のデジモン1体を選ぶ",
                "選擇我方1隻擁有「機械型」特徵的Lv.6數碼寶貝，將擁有「生化型」特徵的卡片放置在其進化元最下面",
                "选择我方1只拥有“机械型”特征的Lv.6数码宝贝，将拥有“改造型”特征的卡牌置于其进化源最下方",
        ),
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with 6000 DP or less to delete",
                "消滅させる相手のDP6000以下のデジモンを1体選ぶ",
                "選擇要消滅的對方DP值6000以下的數碼寶貝 1 隻",
                "选择要消灭的对方DP不高于6000的数码宝贝 1 只",
        ),
    }
    ex3_067("EX3-067") {
        TRASH_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to trash its top 4 digivolution cards. The attack restriction lasts until the end of your opponent's next turn. Japanese text takes priority; the printed English omits next.",
                "進化元を上から4枚破棄する相手のデジモンを1体選ぶ",
                "選擇對方 1 隻數碼寶貝，從最上面廢除其進化元卡 4 張",
                "选择对方1只数码宝贝，丢弃其最上方的4张进化源",
        ),
    }
    ex3_068("EX3-068") {
        DP_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to get -6000 DP for the turn",
                "このターンの間DP-6000する相手のデジモンを1体選ぶ",
                "選擇對方 1 隻數碼寶貝，使其於此回合內DP值-6000",
                "选择对方 1 只数码宝贝，使其本回合中DP-6000",
        ),
        RETURN_PICK: PromptRef (
            "Choose up to 1 [Four Great Dragons] trait card in your trash to return to your hand",
                "手札に戻す、特徴に「四大竜」を持つカードを自分のトラッシュから1枚まで選ぶ",
                "選擇至多 1 張我方廢卡區中擁有「四大龍」特徵的卡片放回手牌",
                "选择我方废弃区中最多 1 张拥有“四大龙”特征的卡牌放回到手牌中",
        ),
    }
