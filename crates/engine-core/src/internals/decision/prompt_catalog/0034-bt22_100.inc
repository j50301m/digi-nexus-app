    bt22_100("BT22-100") {
        SEC_GATE: PromptRef (
            "Play 1 play cost 5 or lower card with the [CS] trait from your hand without paying the cost?",
                "自分の手札から特徴に[CS]を持つ登場コスト5以下のカード1枚をコストを支払わず登場させる？",
                "從我方手牌不需耗費消耗值登場1張擁有「CS」特徵、登場消耗值5以下的卡片？",
                "从我方手牌不支付费用登场1张拥有“CS”特征、登场费用不高于5的卡牌？",
        ),
    }
    bt22_101("BT22-101") {
        RETURN_GATE: PromptRef (
            "Suspend this Tamer to return 1 Digimon card with the [CS] trait from your trash to your hand?",
                "このテイマーをレストさせることで、自分のトラッシュから、特徴に「CS」を持つデジモンカード1枚を手札に戻す？",
                "使此馴獸師休息，從我方廢卡區中，將 1 張擁有「CS」特徵的數碼寶貝卡放回手牌？",
                "将此驯兽师转换为休息状态，并从我方废弃区中，将 1 张拥有“CS”特征的数码宝贝卡牌放回到手牌中？",
        ),
        RETURN_PICK: PromptRef (
            "Choose 1 Digimon card with the [CS] trait from your trash to return to your hand",
                "自分のトラッシュから、手札に戻す特徴に「CS」を持つデジモンカード1枚を選ぶ",
                "從我方廢卡區中，選擇要放回手牌的 1 張擁有「CS」特徵的數碼寶貝卡",
                "从我方废弃区中，选择要放回到手牌中的 1 张拥有“CS”特征的数码宝贝卡牌",
        ),
        DIGIVOLVE_GATE: PromptRef (
            "Digivolve this Tamer into [Alphamon] in your hand with the digivolution cost reduced by 2?",
                "このテイマーを手札の「アルファモン」に支払う進化コスト-2で進化させる？",
                "使此馴獸師耗費進化消耗值-2進化成我方手牌中的「阿爾法獸」？",
                "将此驯兽师以需支付的进化费用-2进化成我方手牌中的“阿尔法兽”？",
        ),
        DIGIVOLVE_PICK: PromptRef (
            "Choose 1 [Alphamon] card from your hand to digivolve into with the digivolution cost reduced by 2",
                "進化先となる手札の「アルファモン」1枚を選ぶ（支払う進化コスト-2）",
                "從我方手牌中，選擇要進化成的 1 張「阿爾法獸」（耗費進化消耗值-2）",
                "从我方手牌中，选择要进化成的 1 张“阿尔法兽”（需支付的进化费用-2）",
        ),
    }
    bt22_102("BT22-102") {
        DIGIVOLVE_GATE: PromptRef (
            "Suspend this Tamer to digivolve the attacking Digimon into a Digimon card with the [Night Claw], [Light Fang], [Galaxy] or [CS] trait in your trash with the digivolution cost reduced by 2?",
                "このテイマーをレストさせることで、アタックしたデジモンを自分のトラッシュの特徴に[ナイトクロウ]/[ライトファング]/[銀河型]/[CS]を持つデジモンカードに支払う進化コスト-2で進化させる？",
                "使此馴獸師休息，將攻擊的數碼寶貝耗費進化消耗值-2進化成我方廢卡區中擁有[夜之鴉]/[光之牙]/[銀河型]/[CS]特徵的數碼寶貝卡？",
                "将此驯兽师转换为休息状态，将攻击的数码宝贝以需支付的进化费用-2进化成我方废弃区中拥有[夜之爪]/[光之牙]/[银河型]/[CS]特征的数码宝贝卡牌？",
        ),
        DIGIVOLVE_PICK: PromptRef (
            "Choose 1 Digimon card with the [Night Claw], [Light Fang], [Galaxy] or [CS] trait in your trash for the attacking Digimon to digivolve into",
                "アタックしたデジモンの進化先となる、自分のトラッシュの特徴に[ナイトクロウ]/[ライトファング]/[銀河型]/[CS]を持つデジモンカードを1枚選ぶ",
                "從我方廢卡區中，選擇要讓攻擊的數碼寶貝進化成的 1 張擁有[夜之鴉]/[光之牙]/[銀河型]/[CS]特徵的數碼寶貝卡",
                "从我方的废弃区中，选择要让攻击的数码宝贝进化成的 1 张拥有[夜之爪]/[光之牙]/[银河型]/[CS]特征的数码宝贝卡牌",
        ),
    }
    bt22_familiar_token("BT22-Familiar-Token") {
        DEBUFF_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to give -3000 DP for the turn",
                "ターン終了までDP-3000する相手のデジモンを1体選ぶ",
                "選擇要這個回合DP值-3000的對方數碼寶貝 1 隻",
                "选择要本回合DP-3000的对方数码宝贝 1 只",
        ),
    }
    bt23_004("BT23-004") {
        GHOST_PICK: PromptRef (
            "Choose 1 of your [Ghost]-trait Digimon to gain ＜Blocker＞ and ＜Retaliation＞ until your opponent's turn ends",
                "相手のターン終了まで、≪ブロッカー≫と≪道連れ≫を得る[ゴースト型]の特徴を持つ自分のデジモンを1体選ぶ",
                "選擇 1 隻我方擁有「幽靈型」特徵的數碼寶貝，獲得《格擋》與《同行》直到對方回合結束",
                "选择 1 只我方拥有“幽灵型”特征的数码宝贝，获得《阻挡者》与《同归于尽》直到对方的回合结束",
        ),
    }
    bt23_006("BT23-006") {
        GROUP_NAMED: HeadingRef (
            "card with [Huckmon] or [Sistermon] in its name",
                "名称に「ハックモン」/「シスタモン」を含むカード",
                "名稱包含「哈克獸」/「修女獸」的卡片",
                "名称中包含“哈克兽”/“修女兽”的卡牌",
        ),
        GROUP_ROYAL_KNIGHT: HeadingRef (
            "card with the [Royal Knight] trait",
                "特徴に「ロイヤルナイツ」を持つカード",
                "擁有「皇家騎士」特徵的卡片",
                "拥有“皇家骑士”特征的卡牌",
        ),
        ADD_NAMED: PromptRef (
            "Choose 1 revealed card with [Huckmon] or [Sistermon] in its name to add to your hand",
                "オープンしたカードから、名称に「ハックモン」か「シスタモン」を含むカードを1枚手札に加える",
                "從翻開的卡片中選擇 1 張名稱包含「哈克獸」或「修女獸」的卡片加入手牌",
                "从翻开的卡牌中选择 1 张名称中包含「哈克兽」或「修女兽」的卡牌加入手牌",
        ),
        ADD_ROYAL_KNIGHT: PromptRef (
            "Choose 1 revealed card with the [Royal Knight] trait to add to your hand",
                "オープンしたカードから、[ロイヤルナイツ]の特徴を持つカードを1枚手札に加える",
                "從翻開的卡片中選擇 1 張擁有[皇家騎士]特徵的卡片加入手牌",
                "从翻开的卡牌中选择 1 张拥有[皇家骑士]特征的卡牌加入手牌",
        ),
    }
    bt23_008("BT23-008") {
        CYCLE_GATE: PromptRef (
            "Place this Digimon's top stacked card as its bottom digivolution card to allow playing 1 [Gabumon] or [Nokia Shiramine] from your hand with the play cost reduced by 2?",
                "このデジモンに重ねられているカードを上から1枚このデジモンの進化元の下に置くことで、自分の手札から「ガブモン」か「白峰ノキア」1枚を支払う登場コスト-2で登場できる？",
                "將 1 張疊放在此數碼寶貝最上面的卡片放置在此數碼寶貝的進化元下面，可以從我方手牌中耗費登場消耗值-2登場 1 張「加布獸」或「白峰諾奇雅」？",
                "将重叠在此数码宝贝最上方的 1 张卡牌置于此数码宝贝的进化源最下方，可以从我方手牌中以需支付的登场费用-2登场 1 张“加布兽”或“白峰乃树爱”？",
        ),
        PLAY_PICK: PromptRef (
            "Choose 1 [Gabumon] or [Nokia Shiramine] from your hand to play with the play cost reduced by 2",
                "自分の手札から、支払う登場コスト-2で登場させる「ガブモン」か「白峰ノキア」1枚を選ぶ",
                "從我方手牌中，選擇要耗費登場消耗值-2登場的 1 張「加布獸」或「白峰諾奇雅」",
                "从我方手牌中，选择要以需支付的登场费用-2登场的 1 张“加布兽”或“白峰乃树爱”",
        ),
    }
    bt23_009("BT23-009") {
        DP_PICK: PromptRef (
            "Choose 1 of your Digimon to get +4000 DP for the turn",
                "ターン終了まで、DPを+4000する自分のデジモンを1体選ぶ",
                "選擇 1 隻我方數碼寶貝，在這個回合結束前，DP值+4000",
                "选择 1 只我方数码宝贝，直到本回合结束为止，DP+4000",
        ),
        EOT_ATTACK_GATE: PromptRef (
            "Attack a player with this Digimon at the end of your turn?",
                "自分のターン終了時、このデジモンでプレイヤーにアタックする？",
                "我方回合結束時，使用此數碼寶貝攻擊玩家？",
                "我方的回合结束时，用此数码宝贝攻击玩家？",
        ),
    }
    bt23_011("BT23-011") {
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with 4000 DP or less to delete",
                "消滅させる相手のDP4000以下のデジモンを1体選ぶ",
                "選擇要消滅的對方 1 隻 DP值4000 以下的數碼寶貝",
                "选择要消灭的对方 1 只 DP不高于4000 的数码宝贝",
        ),
        PLAY_TAMER_GATE: PromptRef (
            "Play 1 red or [CS] trait Tamer card from your hand without paying the cost?",
                "自分の手札から、特徴に「CS」を持つか赤のテイマーカード1枚をコストを支払わずに登場させる？",
                "從我方手牌中，不需耗費消耗值登場 1 張擁有「CS」特徵或紅色的馴獸師卡？",
                "从我方手牌中，不支付费用登场 1 张拥有“CS”特征或红色的驯兽师卡牌？",
        ),
    }
    bt23_012("BT23-012") {
        RAID_PICK: PromptRef (
            "Choose 1 of your Digimon to gain ＜Raid＞ for the turn",
                "ターン終了まで≪突進≫を得るあなたのデジモンを1体選ぶ",
                "選擇 1 隻我方數碼寶貝，在這個回合結束前獲得《突進》",
                "选择本回合获得《突进》的 1 只你的数码宝贝",
        ),
        PLAY_GATE: PromptRef (
            "Play 1 level 4 or lower Digimon card with the [CS] trait or [Avian], [Bird], [Beast], [Animal] or [Sovereign], other than [Sea Animal], in any of its traits from your hand without paying the cost?",
                "自分の手札からLv.4以下の、特徴に「鳥」/「獣」を含むか特徴に「CS」を持つデジモンカード1枚を、コストを支払わず登場させる？",
                "從我方手牌中，1 張Lv.4以下、含有「鳥」/「獸」特徵或擁有「CS」特徵的數碼寶貝卡不需耗費消耗值即可登場？",
                "从我方的手牌中，不支付费用登场 1 张等级不高于Lv.4，且特征中包含“鸟”/“兽”或拥有“CS”特征的数码宝贝卡牌？",
        ),
    }
    bt23_013("BT23-013") {
        PLAY_GATE: PromptRef (
            "Play 1 [Atho, René & Por] Token or 1 Digimon card with [Sistermon] in its name from your hand or trash without paying the cost?",
                "[アト＆ルネ＆ポル]トークン1体か、手札かトラッシュから名前に「シスタモン」を含むデジモンカード1枚を、コストを支払わず登場させる？",
                "不需耗費消耗值，登場 1 隻「阿多＆勒內＆波爾」指示物，或從手牌／廢卡區登場 1 張名稱包含「修女獸」的數碼寶貝卡？",
                "不支付费用，登场 1 只“阿多&勒内&波尔”替代卡，或从手牌／废弃区登场 1 张名称中包含“修女兽”的数码宝贝卡牌？",
        ),
        MODE_PROMPT: PromptRef (
            "Choose what to play without paying the cost",
                "コストを支払わず登場させるものを選ぶ",
                "選擇要不需耗費消耗值登場的對象",
                "选择要不支付费用登场的对象",
        ),
        MODE_TOKEN: PromptRef (
            "Play 1 [Atho, René & Por] Token",
                "「アト＆ルネ＆ポル」トークン1体を登場させる",
                "登場 1 隻「阿多＆勒內＆波爾」的指示物",
                "登场1只“阿多&勒内&波尔”的替代卡",
        ),
        PLAY_FROM_HAND: PromptRef (
            "Play 1 Digimon card with [Sistermon] in its name from your hand", "手札の名称に「シスタモン」を含むデジモンカード1枚を登場させる",
            "從手牌登場1張名稱包含「修女獸」的數碼寶貝卡", "从手牌登场1张名称中包含“修女兽”的数码宝贝卡牌",
        ),
        PLAY_FROM_TRASH: PromptRef (
            "Play 1 Digimon card with [Sistermon] in its name from your trash", "トラッシュの名称に「シスタモン」を含むデジモンカード1枚を登場させる",
            "從廢卡區登場1張名稱包含「修女獸」的數碼寶貝卡", "从废弃区登场1张名称中包含“修女兽”的数码宝贝卡牌",
        ),
        SISTER_PICK: PromptRef (
            "Choose the Digimon card with [Sistermon] in its name to play without paying the cost",
                "コストを支払わず登場させる名称に「シスタモン」を含むデジモンカードを選ぶ",
                "選擇要不需耗費消耗值登場的名稱包含「修女獸」的數碼寶貝卡",
                "选择要不支付费用登场的名称中包含“修女兽”的数码宝贝卡牌",
        ),
    }
    bt23_014("BT23-014") {
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to delete (8000 DP or less, +2000 for each of their Digimon and Tamers)",
                "消滅させる相手のデジモンを1体選ぶ（DP8000以下＋相手のデジモン/テイマー1体につき+2000）",
                "選擇要消滅的對方數碼寶貝 1 隻（DP值8000 以下，對方每有 1 隻數碼寶貝／馴獸師，此 DP 消滅效果的上限 +2000）",
                "选择要消灭的对方数码宝贝 1 只（DP不高于8000，对方每有 1 只数码宝贝／驯兽师，此 DP 消灭效果的上限 +2000）",
        ),
    }
    bt23_015("BT23-015") {
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with 9000 DP or less to delete",
                "消滅させる相手のDP9000以下のデジモンを1体選ぶ",
                "選擇要消滅的對方DP值9000以下的數碼寶貝 1 隻",
                "选择要消灭的对方DP不高于9000的数码宝贝 1 只",
        ),
        RETURN_PICK: PromptRef (
            "Return up to 3 non-Digi-Egg cards from your opponent's trash to the bottom of their deck",
                "相手のトラッシュのデジタマカード以外のカードを3枚まで選び、デッキの下に戻す",
                "選擇對方廢卡區中至多 3 張非數碼蛋卡，放回其卡組下面",
                "选择对方废弃区中最多 3 张数码蛋卡牌以外的卡牌，放回到其卡组最下方",
        ),
    }
    bt23_016("BT23-016") {
        PLAY_GATE: PromptRef (
            "Play 1 [Eri Karan] from your hand without paying the cost?",
                "手札の[花嵐エリ]を1枚、コストを支払わず登場させる？",
                "不需耗費消耗值，登場 1 張手牌中的「花嵐繪里」？",
                "不支付费用，登场 1 张手牌中的“花岚惠理”？",
        ),
        PLAY_PICK: PromptRef (
            "Choose the [Eri Karan] in your hand to play without paying the cost",
                "コストを支払わず登場させる手札の[花嵐エリ]を1枚選ぶ",
                "選擇要不需耗費消耗值登場的手牌中的「花嵐繪里」",
                "选择要不支付费用登场的手牌中的“花岚惠理”",
        ),
    }
    bt23_017("BT23-017") {
        PAY_GATE: PromptRef (
            "Trash 1 card from your hand to allow returning 1 non-Digi-Egg card with the [CS] trait from your trash to your hand?",
                "自分の手札1枚を破棄することで、自分のトラッシュからデジタマカード以外の特徴に「CS」を持つカード1枚を手札に戻せる？",
                "廢除我方手牌 1 張，可以從我方廢卡區中，將 1 張數碼蛋卡以外擁有「CS」特徵的卡片放回手牌？",
                "丢弃我方 1 张手牌，可以从我方废弃区中，将 1 张数码蛋卡牌以外的拥有“CS”特征的卡牌放回到手牌中？",
        ),
        PAY_PICK: PromptRef (
            "Choose 1 card in your hand to trash",
                "破棄する自分の手札1枚を選ぶ",
                "選擇要廢除的我方 1 張手牌",
                "选择要丢弃的我方 1 张手牌",
        ),
        RETURN_PICK: PromptRef (
            "Choose 1 non-Digi-Egg card with the [CS] trait from your trash to return to your hand",
                "自分のトラッシュから、手札に戻すデジタマカード以外の特徴に「CS」を持つカード1枚を選ぶ",
                "從我方廢卡區中，選擇要放回手牌的 1 張數碼蛋卡以外擁有「CS」特徵的卡片",
                "从我方废弃区中，选择要放回到手牌中的 1 张数码蛋卡牌以外的拥有“CS”特征的卡牌",
        ),
        PLAY_GATE: PromptRef (
            "Play 1 play cost 5 or lower Digimon card with the [Hudie] trait from your hand without paying the cost? (It can't digivolve and is deleted at the end of your opponent's turn.)",
                "自分の手札から、特徴に「フーディエ」を持つ登場コスト5以下のデジモンカード1枚をコストを支払わずに登場させる？（この効果で登場したデジモンは進化できず、相手のターン終了時に消滅する）",
                "從我方手牌中，不需耗費消耗值登場 1 張擁有「蝴蝶」特徵且登場消耗值 5 以下的數碼寶貝卡？（以此效果登場的數碼寶貝無法進化，並在對方回合結束時消滅）",
                "从我方手牌中，不支付费用登场 1 张拥有“Hudie”特征且登场费用不高于 5 的数码宝贝卡牌？（通过此效果登场的数码宝贝无法进化，且当对方的回合结束时消灭）",
        ),
    }
    bt23_018("BT23-018") {
        CYCLE_GATE: PromptRef (
            "Place this Digimon's top stacked card as its bottom digivolution card (then you may play 1 [Agumon] or [Nokia Shiramine] from your hand with the play cost reduced by 2)?",
                "このデジモンに重ねられているカードを上から1枚このデジモンの進化元の下に置く（その後、自分の手札の「アグモン」/「白峰ノキア」1枚を支払う登場コスト-2で登場できる）？",
                "將1張疊放在此數碼寶貝最上面的卡片放置在此數碼寶貝的進化元下面（之後，我方手牌中1張「亞古獸」/「白峰諾奇雅」可以耗費登場消耗值-2登場）？",
                "将重叠在此数码宝贝最上方的1张卡牌置于此数码宝贝进化源最下方（此后，可以从我方的手牌中，以需支付的登场费用-2登场1张「亚古兽」/「白峰乃树爱」）？",
        ),
        PLAY_PICK: PromptRef (
            "Choose 1 [Agumon] or [Nokia Shiramine] in your hand to play with the play cost reduced by 2",
                "支払う登場コスト-2で登場させる自分の手札の「アグモン」/「白峰ノキア」を1枚選ぶ",
                "從我方手牌中，選擇要耗費登場消耗值-2登場的1張「亞古獸」/「白峰諾奇雅」",
                "从我方的手牌中，选择要以需支付的登场费用-2登场的1张「亚古兽」/「白峰乃树爱」",
        ),
    }
    bt23_019("BT23-019") {
        TRASH_PICK: PromptRef (
            "Choose 2 digivolution cards of your opponent's Digimon to trash",
                "破棄する相手のデジモンの進化元カードを2枚選ぶ",
                "選擇要廢除的對方數碼寶貝的 2 張進化元卡",
                "选择要丢弃的对方数码宝贝的 2 张进化源",
        ),
    }
    bt23_021("BT23-021") {
        LINK_GATE: PromptRef (
            "Link 1 level 3 Digimon card from your hand or this Digimon's digivolution cards to this Digimon without paying the cost?",
                "自分の手札かこのデジモンの進化元から、Lv.3のデジモンカードを1枚このデジモンにコストを支払わずリンクする？",
                "從我方手牌中或此數碼寶貝的進化元中，1 張Lv.3的數碼寶貝卡不需耗費消耗值即可與此數碼寶貝連線？",
                "从我方手牌中或此数码宝贝的进化源中，不支付费用将 1 张Lv.3的数码宝贝卡牌与此数码宝贝链接？",
        ),
        LINK_PICK: PromptRef (
            "Choose 1 level 3 Digimon card from your hand or this Digimon's digivolution cards to link to this Digimon without paying the cost",
                "自分の手札かこのデジモンの進化元から、このデジモンにコストを支払わずリンクするLv.3のデジモンカードを1枚選ぶ",
                "從我方手牌中或此數碼寶貝的進化元中，選擇要不需耗費消耗值與此數碼寶貝連線的 1 張Lv.3數碼寶貝卡",
                "从我方手牌中或此数码宝贝的进化源中，选择要不支付费用与此数码宝贝链接的 1 张Lv.3数码宝贝卡牌",
        ),
    }
    bt23_022("BT23-022") {
        LINK_GATE: PromptRef (
            "Link 1 level 4 or lower Digimon card from your hand or this Digimon's digivolution cards to this Digimon without paying the cost?",
                "手札かこのデジモンの進化元から、Lv.4以下のデジモンカードを1枚このデジモンにコストを支払わずリンクする？",
                "從手牌或此數碼寶貝進化元，不需耗費消耗值將 1 張 Lv.4 以下數碼寶貝卡連線至此數碼寶貝？",
                "从手牌或此数码宝贝进化源，不支付费用将 1 张 等级不高于Lv.4的数码宝贝卡牌链接至此数码宝贝？",
        ),
        LINK_PICK: PromptRef (
            "Choose the level 4 or lower Digimon card to link (from your hand or this Digimon's digivolution cards)",
                "リンクするLv.4以下のデジモンカードを、手札かこのデジモンの進化元から選ぶ",
                "選擇要連線的 Lv.4 以下數碼寶貝卡（手牌或此數碼寶貝進化元）",
                "选择要链接的 等级不高于Lv.4的数码宝贝卡牌（手牌或此数码宝贝进化源）",
        ),
        UNSUSPEND_GATE: PromptRef (
            "Unsuspend this Digimon?",
                "このデジモンをアクティブにする？",
                "將此數碼寶貝置為活動狀態？",
                "将此数码宝贝转换为活跃状态？",
        ),
    }
    bt23_023("BT23-023") {
        PLAY_GATE: PromptRef (
            "Play 1 level 4 or lower blue or [CS] trait Digimon card from this Digimon's digivolution cards without paying the cost?",
                "このデジモンの進化元から、Lv.4以下の、特徴に「CS」を持つか青のデジモンカード1枚をコストを支払わずに登場させる？",
                "從此數碼寶貝的進化元中，不需耗費消耗值登場 1 張 Lv.4 以下、擁有「CS」特徵或藍色的數碼寶貝卡？",
                "从此数码宝贝的进化源中，不支付费用登场 1 张等级不高于Lv.4，且拥有“CS”特征或蓝色的数码宝贝卡牌？",
        ),
        PLAY_PICK: PromptRef (
            "Choose 1 level 4 or lower Digimon card that is blue or has the [CS] trait from this Digimon's digivolution cards to play without paying the cost",
                "このデジモンの進化元から、コストを支払わずに登場させるLv.4以下の、特徴に「CS」を持つか青のデジモンカード1枚を選ぶ",
                "從此數碼寶貝的進化元中，選擇要不需耗費消耗值登場的 1 張 Lv.4 以下、擁有「CS」特徵或藍色的數碼寶貝卡",
                "从此数码宝贝的进化源中，选择要不支付费用登场的 1 张等级不高于Lv.4，且拥有“CS”特征或蓝色的数码宝贝卡牌",
        ),
    }
    bt23_024("BT23-024") {
        LINK_GATE: PromptRef (
            "Link 1 Digimon card with the [Appmon] trait from your hand or this Digimon's digivolution cards to this Digimon without paying the cost?",
                "自分の手札かこのデジモンの進化元から、特徴に[アプモン]を持つデジモンカードを1枚このデジモンにコストを支払わずリンクする？",
                "從我方手牌中或此數碼寶貝的進化元中，1 張擁有「APP獸」特徵的數碼寶貝卡不需耗費消耗值即可與此數碼寶貝連線？",
                "从我方手牌中或此数码宝贝的进化源中，不支付费用将 1 张拥有「应用兽」特征的数码宝贝卡牌与此数码宝贝链接？",
        ),
        LINK_PICK: PromptRef (
            "Choose 1 Digimon card with the [Appmon] trait from your hand or this Digimon's digivolution cards to link to this Digimon without paying the cost",
                "自分の手札かこのデジモンの進化元から、このデジモンにコストを支払わずリンクする特徴に[アプモン]を持つデジモンカードを1枚選ぶ",
                "從我方手牌中或此數碼寶貝的進化元中，選擇要不需耗費消耗值與此數碼寶貝連線的 1 張擁有「APP獸」特徵的數碼寶貝卡",
                "从我方手牌中或此数码宝贝的进化源中，选择要不支付费用与此数码宝贝链接的 1 张拥有「应用兽」特征的数码宝贝卡牌",
        ),
        UNSUSPEND_GATE: PromptRef (
            "Unsuspend this Digimon? (Then, other than their highest play cost Digimon, none of your opponent's Digimon can suspend until their turn ends.)",
                "このデジモンをアクティブにする？（相手のターン終了まで、最も登場コストの高い相手のデジモン以外はレストできない）",
                "將此數碼寶貝置為活動狀態？（在對方回合結束前，對方全數登場消耗值最高的數碼寶貝以外的數碼寶貝無法休息）",
                "将此数码宝贝转换为活跃状态？（在对方的回合结束前，除其登场费用最高的数码宝贝外，对方的数码宝贝均无法转换为休息状态）",
        ),
    }
    bt23_025("BT23-025") {
        PAY_GATE: PromptRef (
            "Pay 5 cost to give 3 of your opponent's Digimon ＜Security A. -1＞ until their turn ends (then place this card as the top security card)?",
                "5コスト支払い、相手のターン終了まで相手のデジモン3体に≪Sアタック-1≫を与える（その後、このカードをセキュリティの上に置く）？",
                "耗費消耗值5，直到對方回合結束前給予對方 3 隻數碼寶貝《S攻擊-1》（之後將這張卡片放置於安全區上面）？",
                "支付 5 费用，直到对方的回合结束前给予对方 3 只数码宝贝《安防攻击-1》（之后将此卡牌置于安防区最上方）？",
        ),
        SECA_PICK: PromptRef (
            "Choose 3 of your opponent's Digimon to give ＜Security A. -1＞ until their turn ends",
                "相手のターン終了まで≪Sアタック-1≫を与える相手のデジモンを3体選ぶ",
                "選擇 3 隻對方數碼寶貝，直到對方回合結束前給予《S攻擊-1》",
                "选择 3 只对方数码宝贝，直到对方的回合结束前给予《安防攻击-1》",
        ),
        RETURN_PICK: PromptRef (
            "Choose 1 of your opponent's lowest level Digimon to return to the hand",
                "手札に戻す最もLv.の低い相手のデジモンを1体選ぶ",
                "選擇 1 隻Lv.最低的對方數碼寶貝放回手牌",
                "选择 1 只Lv.数值最低的对方数码宝贝放回手牌",
        ),
    }
    bt23_026("BT23-026") {
        DP_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to give -2000 DP for the turn",
                "そのターンの間、-2000DPする相手のデジモンを1体選ぶ",
                "選擇對方 1 隻數碼寶貝，這個回合 DP值-2000",
                "选择对方 1 只数码宝贝，本回合 DP-2000",
        ),
    }
    bt23_027("BT23-027") {
        DNA_SET_PROMPT: PromptRef (
            "Choose the [Shakkoumon] in your hand to DNA digivolve into and 2 of your Digimon as its sources",
                "ジョグレス進化先にする手札の「シャッコウモン」と、素材にする自分のデジモン2体を選ぶ",
                "選擇要合體進化成的手牌「古神獸」，以及作為素材的我方2隻數碼寶貝",
                "选择要合步进化成的手牌“土偶兽”，以及作为素材的我方2只数码宝贝",
        ),
    }
    bt23_028("BT23-028") {
        DEBUFF_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to get -3000 DP for the turn",
                "ターン終了まで、DP-3000する相手のデジモンを1体選ぶ",
                "選擇1隻對方數碼寶貝，這個回合DP值-3000",
                "选择1只对方数码宝贝，本回合DP-3000",
        ),
        RESTRICT_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon: until their turn ends, it can't activate [When Digivolving] effects",
                "相手のターン終了まで、【進化時】効果を発揮できなくする相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝：直到對方回合結束，無法發動【進化時】效果",
                "选择 1 只对方数码宝贝：直到对方的回合结束，无法发动【进化时】效果",
        ),
    }
    bt23_029("BT23-029") {
        RESTRICT_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon: until their turn ends, it can't activate [When Digivolving] effects",
                "相手のターン終了まで、【進化時】効果を発揮できなくする相手のデジモンを1体選ぶ",
                "選擇對方 1 隻數碼寶貝，在對方回合結束前，不會發揮【進化時】效果",
                "选择 1 只对方数码宝贝：直到对方的回合结束，无法发动【进化时】效果",
        ),
        DEBUFF_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to get -4000 DP for the turn",
                "ターン終了まで、DP-4000する相手のデジモンを1体選ぶ",
                "選擇對方 1 隻數碼寶貝，這個回合 DP值-4000",
                "选择对方 1 只数码宝贝，本回合 DP-4000",
        ),
    }
    bt23_030("BT23-030") {
        MAIN_GATE: PromptRef (
            "Pay 1 cost to optionally play 1 play cost 3 or lower card with [Chuumon] or [Sukamon] in its name or the [CS] trait from your hand without paying the cost, then give 1 of your level 3 or higher Digimon ＜Reboot＞ and ＜Blocker＞ until your opponent's turn ends?",
                "1コスト支払い、手札から登場コスト3以下で名称に「チューモン」/「スカモン」を含むか特徴に「CS」を持つカード1枚をコストを支払わずに登場させてもよい。その後、相手のターン終了まで、Lv.3以上の自分のデジモン1体に≪再起動≫と≪ブロッカー≫を与える？",
                "耗費消耗值1，可從我方手牌中將1張登場消耗值3以下、名稱包含「老鼠獸」/「大便獸」或擁有「CS」特徵的卡片不需耗費消耗值登場。之後，在對方回合結束前，使我方1隻Lv.3以上的數碼寶貝獲得《再起動》和《格擋》？",
                "支付1费用，可以从我方的手牌中不支付费用登场1张登场费用不高于3，且名称中包含“吱吱兽（啾啾兽）”/“大便兽”或拥有“CS”特征的卡牌。此后，直到对方的回合结束为止，使我方1只Lv.3或更高等级的数码宝贝获得《重启》和《阻挡者》效果？",
        ),
        GRANT_PICK: PromptRef (
            "Choose 1 of your level 3 or higher Digimon to gain ＜Reboot＞ and ＜Blocker＞ until your opponent's turn ends",
                "相手のターン終了まで、≪再起動≫と≪ブロッカー≫を得るLv.3以上の自分のデジモンを1体選ぶ",
                "選擇我方1隻Lv.3以上的數碼寶貝，在對方回合結束前獲得《再起動》和《格擋》",
                "选择我方1只Lv.3或更高等级的数码宝贝，直到对方的回合结束为止获得《重启》和《阻挡者》效果",
        ),
    }
    bt23_032("BT23-032") {
        GRANT_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to gain [Start of Your Main Phase] This Digimon attacks (until their turn ends)",
                "「【自分のメインフェイズ開始時】このデジモンでアタックする。」の効果を与える相手のデジモンを1体選ぶ（相手のターン終了まで）",
                "選擇 1 隻對方數碼寶貝，使其獲得「【我方主要階段開始時】使用此數碼寶貝進行攻擊。」的效果（直到對方回合結束）",
                "选择 1 只对方数码宝贝，使其获得“【我方的主要阶段开始时】用此数码宝贝进行攻击。”效果（直到对方的回合结束）",
        ),
        DEDIGI_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon for ＜De-Digivolve 1＞",
                "≪退化1≫する相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝進行《退化1》",
                "选择 1 只对方数码宝贝进行《退化1》",
        ),
        PLAY_GATE: PromptRef (
            "Play 1 level 4 or lower yellow, black or [CS] trait Digimon card from this Digimon's digivolution cards without paying the cost?",
                "このデジモンの進化元から、Lv.4以下の、特徴に「CS」を持つか黄/黒のデジモンカード1枚をコストを支払わずに登場させる？",
                "從此數碼寶貝的進化元中，不需耗費消耗值登場 1 張 Lv.4 以下、擁有「CS」特徵或黃色/黑色的數碼寶貝卡？",
                "从此数码宝贝的进化源中，不支付费用登场 1 张等级不高于Lv.4，且拥有“CS”特征或黄色/黑色的数码宝贝卡牌？",
        ),
        PLAY_PICK: PromptRef (
            "Choose 1 level 4 or lower Digimon card that is yellow, black or has the [CS] trait from this Digimon's digivolution cards to play without paying the cost",
                "このデジモンの進化元から、コストを支払わずに登場させるLv.4以下の、特徴に「CS」を持つか黄/黒のデジモンカード1枚を選ぶ",
                "從此數碼寶貝的進化元中，選擇要不需耗費消耗值登場的 1 張 Lv.4 以下、擁有「CS」特徵或黃色/黑色的數碼寶貝卡",
                "从此数码宝贝的进化源中，选择要不支付费用登场的 1 张等级不高于Lv.4，且拥有“CS”特征或黄色/黑色的数码宝贝卡牌",
        ),
    }
    bt23_033("BT23-033") {
        LINK_SELF_GATE: PromptRef (
            "Link 1 level 4 or lower Digimon card from your trash or this Digimon's digivolution cards to this Digimon without paying the cost?",
                "自分のトラッシュかこのデジモンの進化元から、Lv.4以下のデジモンカード1枚をこのデジモンにコストを支払わずにリンクする？",
                "從我方廢卡區中或此數碼寶貝的進化元中，將1張Lv.4以下的數碼寶貝卡不需耗費消耗值與此數碼寶貝連線？",
                "从我方废弃区中或此数码宝贝的进化源中，不支付费用将1张等级不高于Lv.4的数码宝贝卡牌与此数码宝贝链接？",
        ),
        LINK_SELF_PICK: PromptRef (
            "Choose the level 4 or lower Digimon card to link (from your trash or this Digimon's digivolution cards)",
                "リンクするLv.4以下のデジモンカード1枚を、自分のトラッシュかこのデジモンの進化元から選ぶ",
                "從我方廢卡區中或此數碼寶貝的進化元中，選擇要與此數碼寶貝連線的1張Lv.4以下的數碼寶貝卡",
                "从我方废弃区中或此数码宝贝的进化源中，选择要与此数码宝贝链接的1张等级不高于Lv.4的数码宝贝卡牌",
        ),
        DEBUFF_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to get -1000 DP until their turn ends for each of your security cards",
                "相手のターン終了まで、自分のセキュリティ1枚につきDP-1000する相手のデジモンを1体選ぶ",
                "選擇對方1隻數碼寶貝，在對方回合結束前，我方安全區每有1張卡片，使該數碼寶貝的DP值-1000",
                "选择对方1只数码宝贝，直到对方的回合结束为止，我方每持有1张安防卡牌，使该数码宝贝的DP-1000",
        ),
    }
    bt23_034("BT23-034") {
        TARGET_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon: until their turn ends, it can't activate [When Digivolving] effects and gets -6000 DP",
                "相手のターン終了まで、【進化時】効果を発揮できずDP-6000する相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝：直到對方回合結束，無法發動【進化時】效果並DP值-6000",
                "选择 1 只对方数码宝贝：直到对方的回合结束，无法发动【进化时】效果且其DP-6000",
        ),
    }
    bt23_035("BT23-035") {
        COST_GATE: PromptRef (
            "Trash your top security card to give ALL of your opponent's Digimon -6000 DP for the turn?",
                "自分のセキュリティを上から1枚破棄して、ターン終了まで相手のデジモン全てをDP-6000する？",
                "從我方安全區最上面廢除 1 張卡片，這個回合對方全數數碼寶貝的 DP值-6000？",
                "丢弃我方安防区最上方的 1 张卡牌，本回合对方所有数码宝贝的 DP-6000？",
        ),
    }
    bt23_036("BT23-036") {
        BLAST_GATE: PromptRef (
            "Digivolve 1 of your other Digimon into a level 6 or lower Digimon card with [Leomon] in its name or the [CS] trait in your hand without paying the cost?",
                "自分の他のデジモン1体を、手札のLv.6以下で名称に「レオモン」を含むか特徴に「CS」を持つデジモンカードにコストを支払わずに進化させる？",
                "將我方1隻其他的數碼寶貝不需耗費消耗值進化成手牌中Lv.6以下、名稱包含「獅子獸」或擁有「CS」特徵的數碼寶貝卡？",
                "不支付费用将我方另1只数码宝贝进化成手牌中等级不高于Lv.6，且名称中包含“狮子兽”或拥有“CS”特征的数码宝贝卡牌？",
        ),
        BLAST_TARGET_PICK: PromptRef (
            "Choose 1 of your other Digimon to digivolve",
                "進化させる自分の他のデジモンを1体選ぶ",
                "選擇要進化的我方1隻其他的數碼寶貝",
                "选择要进化的我方另1只数码宝贝",
        ),
        BLAST_INTO_PICK: PromptRef (
            "Choose the level 6 or lower Digimon card with [Leomon] in its name or the [CS] trait in your hand to digivolve into",
                "進化先となる手札のLv.6以下で名称に「レオモン」を含むか特徴に「CS」を持つデジモンカードを選ぶ",
                "選擇要進化成的手牌中Lv.6以下、名稱包含「獅子獸」或擁有「CS」特徵的數碼寶貝卡",
                "选择要进化成的手牌中等级不高于Lv.6，且名称中包含“狮子兽”或拥有“CS”特征的数码宝贝卡牌",
        ),
        RAID_PICK: PromptRef (
            "Choose 1 of your Digimon to gain ＜Raid＞ for the turn (it may then attack)",
                "ターン終了まで≪突進≫を得る自分のデジモン1体を選ぶ（その後、そのデジモンでアタックできる）",
                "選擇我方1隻數碼寶貝，在這個回合結束前獲得《突進》（之後可以使用該數碼寶貝進行攻擊）",
                "选择我方的1只数码宝贝，直到本回合结束为止获得《突进》效果（此后可以用该数码宝贝进行攻击）",
        ),
    }
    bt23_037("BT23-037") {
        PLAY_GATE: PromptRef (
            "Play 1 play cost 5 or lower Digimon card with the [Hudie] trait from your hand without paying the cost? (It can't digivolve and is deleted at the end of your opponent's turn.)",
                "手札から登場コスト5以下の特徴に[フーディエ]を持つデジモンカード1枚をコストを支払わず登場させる？（進化できず、相手のターン終了時に消滅する）",
                "從我方手牌不需耗費消耗值登場1張擁有「蝴蝶」特徵、登場消耗值5以下的數碼寶貝卡？（其不能進化，並於對方回合結束時消滅）",
                "从我方手牌不支付费用登场1张拥有“Hudie”特征、登场费用不高于5的数码宝贝卡牌？（其不能进化，并于对方的回合结束时消灭）",
        ),
    }
    bt23_038("BT23-038") {
        GROUP_ROYAL_BASE: HeadingRef (
            "card with [Royal Base] in its text",
                "「ローヤルベース」の記述があるカード",
                "有記載「皇家基地」的卡片",
                "记述有“皇家基地”的卡牌",
        ),
        GROUP_CS: HeadingRef (
            "card with the [CS] trait",
                "特徴に「CS」を持つカード",
                "擁有「CS」特徵的卡片",
                "拥有“CS”特征的卡牌",
        ),
        REVEAL_RB: PromptRef (
            "Choose 1 revealed card with [Royal Base] in its text to add to the hand",
                "オープンしたカードから、[ローヤルベース]の記述があるカードを1枚手札に加える",
                "從翻開的卡片中選擇 1 張有記載「皇家基地」的卡片加入手牌",
                "从翻开的卡牌中选择 1 张记述有“皇家基地”的卡牌加入手牌",
        ),
        REVEAL_CS: PromptRef (
            "Choose 1 revealed card with the [CS] trait to add to the hand",
                "オープンしたカードから、[CS]特徴のカードを1枚手札に加える",
                "從翻開的卡片中選擇 1 張擁有「CS」特徵的卡片加入手牌",
                "从翻开的卡牌中选择 1 张拥有“CS”特征的卡牌加入手牌",
        ),
    }
    bt23_039("BT23-039") {
        GROUP_APPMON: HeadingRef (
            "card with the [Appmon] trait",
                "特徴に「アプモン」を持つカード",
                "擁有「APP獸」特徵的卡片",
                "拥有“应用兽”特征的卡牌",
        ),
        GROUP_GAME_INVINCIBLE: HeadingRef (
            "card with the [Game] or [Invincible] trait",
                "特徴に「ゲーム」/「無敵」を持つカード",
                "擁有「遊戲」/「無敵」特徵的卡片",
                "拥有“游戏”/“无敌”特征的卡牌",
        ),
        REVEAL_APPMON: PromptRef (
            "Choose 1 revealed card with the [Appmon] trait to add to the hand",
                "オープンしたカードから、特徴に「アプモン」を持つカード1枚を手札に加える",
                "從翻開的卡片中選擇1張擁有「APP獸」特徵的卡片加入手牌",
                "从翻开的卡牌中选择1张拥有“应用兽”特征的卡牌加入手牌",
        ),
        REVEAL_GAME_INV: PromptRef (
            "Choose 1 revealed card with the [Game] or [Invincible] trait to add to the hand",
                "オープンしたカードから、特徴に「ゲーム」/「無敵」を持つカード1枚を手札に加える",
                "從翻開的卡片中選擇1張擁有「遊戲」/「無敵」特徵的卡片加入手牌",
                "从翻开的卡牌中选择1张拥有“游戏”/“无敌”特征的卡牌加入手牌",
        ),
        SUSPEND_GATE: PromptRef (
            "Suspend 1 of your opponent's Digimon?",
                "相手のデジモンを1体レストさせる？",
                "使 1 隻對方數碼寶貝休息？",
                "将 1 只对方数码宝贝转换为休息状态？",
        ),
        SUSPEND_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to suspend",
                "レストさせる相手のデジモンを1体選ぶ",
                "選擇要使其休息的對方數碼寶貝 1 隻",
                "选择要转换为休息状态的对方数码宝贝 1 只",
        ),
    }
    bt23_040("BT23-040") {
        ERIKA_GATE: PromptRef (
            "Place 1 of your [Erika Mishima] in the battle area as this Digimon's bottom digivolution card, then optionally digivolve this Digimon into [Hudiemon] in the hand or trash with the digivolution cost reduced by 2?",
                "自分のバトルエリアの[御島エリカ]1体をこのデジモンの進化元の下に置き、このデジモンを手札かトラッシュの[フーディエモン]に支払う進化コスト-2で進化できる？",
                "將我方戰鬥區的1隻「御島艾莉卡」放置於此數碼寶貝的進化元最下面，此數碼寶貝可進化成手牌或廢卡區中的「羽蝶獸」，耗費的進化消耗值減少2？",
                "将我方战斗区的1张“御岛艾莉卡”置于此数码宝贝的进化源最下方，此数码宝贝可以进化成手牌或废弃区中的“胡蝶兽”，需支付的进化费用减少2？",
        ),
        ERIKA_PICK: PromptRef (
            "Choose the [Erika Mishima] in your battle area to place under this Digimon",
                "このデジモンの進化元の下に置く自分のバトルエリアの[御島エリカ]を選ぶ",
                "選擇要放到此數碼寶貝的進化元最下面的、我方戰鬥區的「御島艾莉卡」",
                "选择要放到此数码宝贝的进化源最下方的、我方战斗区的「御岛艾莉卡」",
        ),
        HUDIEMON_PICK: PromptRef (
            "Choose the [Hudiemon] in your hand or trash to digivolve into (cost reduced by 2)",
                "進化先となる手札かトラッシュの[フーディエモン]を選ぶ（進化コスト-2）",
                "選擇要進化成的、手牌或廢卡區的「羽蝶獸」（進化消耗值減少2）",
                "选择要进化成的、手牌或废弃区的「胡蝶兽」（进化费用减少2）",
        ),
    }
    bt23_041("BT23-041") {
        BUFF_PICK: PromptRef (
            "Choose 1 of your Digimon to gain ＜Piercing＞ and +3000 DP for the turn",
                "このターン≪貫通≫と+3000DPを得る自分のデジモンを1体選ぶ",
                "選擇我方 1 隻數碼寶貝，這個回合獲得《貫通》、DP值+3000",
                "选择我方 1 只数码宝贝，本回合获得《贯通》效果，且 DP+3000",
        ),
    }
    bt23_042("BT23-042") {
        PLAY_GATE: PromptRef (
            "If you have 1 or fewer Tamers, play 1 Tamer card with [Royal Base] in its text from your hand without paying the cost?",
                "自分のテイマーが1体以下なら、自分の手札から「ローヤルベース」の記述があるテイマーカード1枚をコストを支払わずに登場させる？",
                "若我方馴獸師在1隻以下，從我方手牌中將1張有記載「皇家基地」的馴獸師卡不需耗費消耗值登場？",
                "若我方场上存在的驯兽师不多于1张，从我方的手牌中不支付费用登场1张记述有“皇家基地”的驯兽师卡牌？",
        ),
    }
    bt23_043("BT23-043") {
        FLIP_GATE_SELF: PromptRef (
            "Flip your top face-up security card face down so this Digimon doesn't leave the battle area?",
                "自分の表向きのセキュリティを上から1枚裏向きにして、このデジモンがバトルエリアを離れないようにする？",
                "將我方安全區正面朝上的卡片中最上面的1張翻成背面朝上，使此數碼寶貝不離開戰鬥區？",
                "将我方安防区正面朝上的卡牌中最上方的1张变为正面朝下，使此数码宝贝不离开战斗区？",
        ),
        FLIP_GATE_BOARD: PromptRef (
            "Flip your top face-up security card face down so 1 of those leaving Digimon with the [Royal Base] trait doesn't leave the battle area?",
                "自分の表向きのセキュリティを上から1枚裏向きにして、離れようとしている特徴に[ローヤルベース]を持つ自分のデジモン1体がバトルエリアを離れないようにする？",
                "將我方安全區正面朝上的卡片中最上面的1張翻成背面朝上，使其中即將離開、我方擁有「皇家基地」特徵的1隻數碼寶貝不離開戰鬥區？",
                "将我方安防区正面朝上的卡牌中最上方的1张变为正面朝下，使其中将要离开、我方拥有“皇家基地”特征的1只数码宝贝不离开战斗区？",
        ),
    }
    bt23_044("BT23-044") {
        SUSPEND_GATE: PromptRef (
            "Suspend 1 Digimon to prevent your opponent's effects from returning 1 of your Digimon with [Vegetation], [Plant] or [Fairy] in any of its traits or the [CS] trait to hands or decks until your opponent's turn ends?",
                "デジモン1体をレストさせることで、相手のターン終了まで、特徴に「植物型」/「妖精型」を含むか特徴に「CS」を持つ自分のデジモン1体を相手の効果で手札/デッキに戻らなくする？",
                "使 1 隻數碼寶貝休息，在對方回合結束前，使我方 1 隻含有「植物型」/「妖精型」特徵或擁有「CS」特徵的數碼寶貝不會因對方的效果而放回手牌/卡組？",
                "将 1 只数码宝贝转换为休息状态，直到对方的回合结束为止，使我方 1 只特征中包含“植物型”/“妖精型”或拥有“CS”特征的数码宝贝不会因对方的效果而放回到手牌/卡组？",
        ),
        SUSPEND_PICK: PromptRef (
            "Choose 1 Digimon on either side to suspend as the cost",
                "コストとしてレストさせるデジモン1体を選ぶ（自分か相手のどちらでも可）",
                "選擇我方或對方 1 隻數碼寶貝，使其休息作為代價",
                "选择我方或对方 1 只数码宝贝，将其转换为休息状态作为代价",
        ),
        PROTECT_PICK: PromptRef (
            "Choose 1 of your Digimon with [Vegetation], [Plant] or [Fairy] in any of its traits or the [CS] trait that your opponent's effects can't return to hands or decks until your opponent's turn ends",
                "相手のターン終了まで相手の効果で手札/デッキに戻らなくする、特徴に「植物型」/「妖精型」を含むか特徴に「CS」を持つ自分のデジモン1体を選ぶ",
                "選擇我方 1 隻含有「植物型」/「妖精型」特徵或擁有「CS」特徵的數碼寶貝，在對方回合結束前，不會因對方的效果而放回手牌/卡組",
                "选择我方 1 只特征中包含“植物型”/“妖精型”或拥有“CS”特征的数码宝贝，直到对方的回合结束为止，不会因对方的效果而放回到手牌/卡组",
        ),
    }
    bt23_045("BT23-045") {
        PLACE_GATE: PromptRef (
            "Place 1 [Royal Base] or [Zaxon] trait Digimon card from your hand or trash face up as your bottom security card to return 1 of your opponent's Digimon with as much or less DP as this Digimon to the hand?",
                "自分の手札/トラッシュから特徴に「ローヤルベース」/「ザクソン」を持つデジモンカード1枚をセキュリティの下に表向きで置くことで、このデジモンのDP以下の相手のデジモン1体を手札に戻す？",
                "從我方手牌/廢卡區中，將1張擁有「皇家基地」/「ZAXON」特徵的數碼寶貝卡正面朝上放置在我方安全區下面，並將對方1隻DP值低於等於此數碼寶貝DP值的數碼寶貝放回手牌？",
                "从我方的手牌/废弃区中，将1张拥有“皇家基地”/“Zaxon”特征的数码宝贝卡牌正面朝上置于我方安防区最下方，并将对方1只DP不高于此数码宝贝DP的数码宝贝放回到其手牌中？",
        ),
        PLACE_PICK: PromptRef (
            "Choose 1 [Royal Base] or [Zaxon] trait Digimon card from your hand or trash to place face up as your bottom security card",
                "自分の手札/トラッシュから、セキュリティの下に表向きで置く、特徴に「ローヤルベース」/「ザクソン」を持つデジモンカード1枚を選ぶ",
                "從我方手牌/廢卡區中，選擇要正面朝上放置在我方安全區下面的1張擁有「皇家基地」/「ZAXON」特徵的數碼寶貝卡",
                "从我方的手牌/废弃区中，选择要正面朝上置于我方安防区最下方的1张拥有“皇家基地”/“Zaxon”特征的数码宝贝卡牌",
        ),
        BOUNCE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with as much or less DP as this Digimon to return to the hand",
                "手札に戻す、このデジモンのDP以下の相手のデジモンを1体選ぶ",
                "選擇對方1隻DP值低於等於此數碼寶貝DP值的數碼寶貝放回手牌",
                "选择对方1只DP不高于此数码宝贝DP的数码宝贝放回到其手牌中",
        ),
        FLIP_GATE: PromptRef (
            "Flip your top face-up security card face down to unsuspend 1 of your Digimon?",
                "自分の表向きのセキュリティを上から1枚裏向きにして、自分のデジモン1体をアクティブにする？",
                "將我方安全區最上面1張正面朝上的卡片翻成背面朝上，將我方1隻數碼寶貝置為活動狀態？",
                "将我方安防区最上方1张正面朝上的卡牌变为正面朝下，并将我方的1只数码宝贝转换为活跃状态？",
        ),
        UNSUSPEND_PICK: PromptRef (
            "Choose 1 of your Digimon to unsuspend",
                "アクティブにする自分のデジモンを1体選ぶ",
                "選擇要置為活動狀態的我方數碼寶貝 1 隻",
                "选择要转换为活跃状态的我方数码宝贝 1 只",
        ),
    }
    bt23_046("BT23-046") {
        SUSPEND_GATE: PromptRef (
            "Suspend 1 Digimon or Tamer so that 1 of your opponent's Digimon or Tamers can't unsuspend until their turn ends?",
                "デジモン/テイマー1体をレストさせ、相手のターン終了まで、相手のデジモン/テイマー1体をアクティブにならなくする？",
                "使1隻數碼寶貝或馴獸師休息，使對方1隻數碼寶貝或馴獸師在對方回合結束前無法為活動狀態？",
                "将1只数码宝贝或驯兽师转换为休息状态，直到对方的回合结束为止，对方的1只数码宝贝或驯兽师无法转换为活跃状态？",
        ),
        SUSPEND_PICK: PromptRef (
            "Choose 1 Digimon or Tamer (either side) to suspend as the cost",
                "コストとしてレストさせるデジモン/テイマーを1体選ぶ（どちらのでもよい）",
                "選擇要使作為代價的數碼寶貝或馴獸師休息 1 隻（雙方皆可）",
                "选择要将作为代价的数码宝贝或驯兽师转换为休息状态 1 只（双方皆可）",
        ),
        LOCK_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon or Tamers that can't unsuspend until their turn ends",
                "相手のターン終了までアクティブにならない相手のデジモン/テイマーを1体選ぶ",
                "選擇對方 1 隻數碼寶貝或馴獸師，直到對方回合結束前無法為活動狀態",
                "选择对方 1 只数码宝贝或驯兽师，直到对方的回合结束前无法转换为活跃状态",
        ),
        SWITCH_GATE: PromptRef (
            "Change the attack target to 1 of your suspended Digimon with [Vegetation], [Plant] or [Fairy] in any of its traits or the [CS] trait?",
                "アタックの対象を、レスト状態の、特徴に「植物型」/「妖精型」を含むか特徴に「CS」を持つ自分のデジモン1体に変更する？",
                "將攻擊對象變更為我方 1 隻休息狀態、含有「植物型」/「妖精型」特徵或擁有「CS」特徵的數碼寶貝？",
                "将攻击对象变更为我方 1 只休息状态的，且特征中包含“植物型”/“妖精型”或拥有“CS”特征的数码宝贝？",
        ),
        SWITCH_PICK: PromptRef (
            "Choose the suspended Digimon to become the new attack target",
                "新しいアタックの対象になるレスト状態の自分のデジモンを1体選ぶ",
                "選擇我方1隻休息狀態的數碼寶貝，作為新的攻擊對象",
                "选择我方1只休息状态的数码宝贝，作为新的攻击目标",
        ),
    }
    bt23_047("BT23-047") {
        SUSPEND5_PICK: PromptRef (
            "Choose 5 of your opponent's Digimon or Tamers to suspend",
                "レストさせる相手のデジモン/テイマー5体を選ぶ",
                "選擇對方 5 隻數碼寶貝或馴獸師，使其休息",
                "选择对方 5 只数码宝贝或驯兽师，将其转换为休息状态",
        ),
        TRASH_OPTION_PICK: PromptRef (
            "Choose 1 of your opponent's Option cards in the battle area to trash",
                "破棄するバトルエリアの相手のオプションカードを1枚選ぶ",
                "選擇要廢除的對方戰鬥區行動卡 1 張",
                "选择要丢弃的对方战斗区选项卡牌 1 张",
        ),
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's suspended Digimon or Tamers to delete",
                "消滅させるレスト状態の相手のデジモン/テイマーを1体選ぶ",
                "選擇要消滅的對方 1 隻休息狀態的數碼寶貝或馴獸師",
                "选择要消灭的对方 1 只休息状态的数码宝贝或驯兽师",
        ),
    }
    bt23_048("BT23-048") {
        GROUP_HUDIE: HeadingRef (
            "card with the [Hudie] trait",
                "特徴に「フーディエ」を持つカード",
                "擁有「蝴蝶」特徵的卡片",
                "拥有“Hudie”特征的卡牌",
        ),
        GROUP_CS_TAMER_OPTION: HeadingRef (
            "Tamer card or Option card with the [CS] trait",
                "特徴に「CS」を持つテイマーカード/オプションカード",
                "擁有「CS」特徵的馴獸師卡/行動卡",
                "拥有“CS”特征的驯兽师卡牌/选项卡牌",
        ),
        REVEAL_HUDIE: PromptRef (
            "Choose 1 revealed card with the [Hudie] trait to add to the hand",
                "オープンしたカードから、特徴に[フーディエ]を持つカードを1枚手札に加える",
                "從翻開的卡片中選擇1張擁有「蝴蝶」特徵的卡片加入手牌",
                "从翻开的卡牌中选择1张拥有“Hudie”特征的卡牌加入手牌",
        ),
        REVEAL_CS_TO: PromptRef (
            "Choose 1 revealed Tamer or Option card with the [CS] trait to add to the hand",
                "オープンしたカードから、特徴に[CS]を持つテイマーカード/オプションカードを1枚手札に加える",
                "從翻開的卡片中選擇 1 張擁有「CS」特徵的馴獸師卡或行動卡加入手牌",
                "从翻开的卡牌中选择1张拥有“CS”特征的驯兽师卡牌或选项卡牌加入手牌",
        ),
        PLAY_GATE: PromptRef (
            "Play 1 play cost 5 or lower Digimon card with the [Hudie] trait from your hand without paying the cost? (It can't digivolve and is deleted at the end of your opponent's turn.)",
                "自分の手札から特徴に「フーディエ」を持つ登場コスト5以下のデジモンカード1枚をコストを支払わずに登場させる？（この効果で登場したデジモンは進化できず、相手のターン終了時に消滅する）",
                "從我方手牌中將1張擁有「蝴蝶」特徵、登場消耗值5以下的數碼寶貝卡不需耗費消耗值登場？（以此效果登場的數碼寶貝無法進化，並在對方回合結束時消滅）",
                "从我方的手牌中不支付费用登场1张拥有“Hudie”特征且登场费用不高于5的数码宝贝卡牌？（通过此效果登场的数码宝贝无法进化，且当对方的回合结束时消灭）",
        ),
    }
