    bt22_061("BT22-061") {
        DEDIGIVOLVE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to ＜De-Digivolve 1＞",
                "≪退化1≫する相手のデジモンを1体選ぶ",
                "選擇要進行《退化1》的 1 隻對方數碼寶貝",
                "选择要进行《退化1》的 1 只对方数码宝贝",
        ),
        BOUNCE_GATE: PromptRef (
            "Trash this Digimon's bottom face-down digivolution card to return 1 opponent play cost 4 or lower Digimon/Tamer to the hand?",
                "このデジモンの裏向きの進化元を下から1枚破棄し、登場コスト4以下の相手のデジモンかテイマー1体を手札に戻す？",
                "廢除此數碼寶貝背面朝上的進化元卡中最下面的1張，將 1 隻登場消耗值4以下的對方數碼寶貝或馴獸師放回手牌？",
                "丢弃此数码宝贝正面朝下的进化源中最下方的1张，将 1 只登场费用不高于4的对方数码宝贝或驯兽师放回手牌？",
        ),
        BOUNCE_PICK: PromptRef (
            "Choose 1 of your opponent's play cost 4 or lower Digimon or Tamers to return to the hand",
                "手札に戻す登場コスト4以下の相手のデジモンかテイマーを1体選ぶ",
                "選擇要放回手牌的 1 隻登場消耗值4以下的對方數碼寶貝或馴獸師",
                "选择要放回手牌的 1 只登场费用不高于4的对方数码宝贝或驯兽师",
        ),
        REDIRECT_GATE: PromptRef (
            "Change the attack target to this Digimon?",
                "アタックの対象をこのデジモンに変更する？",
                "將攻擊對象變更為此數碼寶貝？",
                "将攻击目标变更为此数码宝贝？",
        ),
    }
    bt22_062("BT22-062") {
        LOCK_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon that can't digivolve until their turn ends",
                "相手のターン終了まで、進化できなくなる相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝，直到對方回合結束不能進化",
                "选择 1 只对方数码宝贝，直到对方的回合结束不能进化",
        ),
        FORCE_PICK: PromptRef (
            "You may choose 1 of your opponent's Digimon — your opponent must then attack with it",
                "相手のデジモンを1体選んでよい — 選んだら相手はそのデジモンでアタックする",
                "可以選擇對方 1 隻數碼寶貝，選擇後對方須以該數碼寶貝進行攻擊",
                "可以选择对方 1 只数码宝贝，选择后对方须以该数码宝贝进行攻击",
        ),
    }
    bt22_063("BT22-063") {
        DEBUFF_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to give -5000 DP for the turn",
                "ターン終了までDPを-5000する相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝，在這個回合結束前，DP值-5000",
                "选择 1 只对方数码宝贝，直到本回合结束为止，DP-5000",
        ),
    }
    bt22_064("BT22-064") {
        PLAY_DIABOROMON_GATE: PromptRef (
            "Play 1 [Diaboromon] Token without paying the cost?",
                "コストを支払わず[ディアボロモン]トークンを1体登場させる？",
                "不需耗費消耗值，登場 1 隻「超惡魔獸」指示物？",
                "不支付费用，登场 1 只“超恶魔兽”替代卡？",
        ),
        DELETE_LOWEST_COST: PromptRef (
            "Choose 1 of your opponent's lowest-play-cost Digimon to delete",
                "消滅する相手の一番登場コストが低いデジモンを1体選ぶ",
                "選擇要消滅的 1 隻對方登場消耗值最低的數碼寶貝",
                "选择要消灭的 1 只对方登场费用最低的数码宝贝",
        ),
    }
    bt22_065("BT22-065") {
        DP_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to give -8000 DP for the turn",
                "このターンの間、DP-8000する相手のデジモンを1体選ぶ",
                "選擇對方 1 隻數碼寶貝，這個回合 DP值-8000",
                "选择对方 1 只数码宝贝，本回合 DP-8000",
        ),
        DIGI_GATE: PromptRef (
            "Digivolve 1 of your other Digimon with the [CS] trait into a Digimon card with the [CS] trait in your hand without paying the cost?",
                "特徴に「CS」を持つ他の自分のデジモン1体を、手札の特徴に「CS」を持つデジモンカードにコストを支払わずに進化させる？",
                "將我方 1 隻其他擁有「CS」特徵的數碼寶貝，不需耗費消耗值進化成我方手牌中擁有「CS」特徵的數碼寶貝卡？",
                "不支付费用将我方另 1 只拥有“CS”特征的数码宝贝，进化成我方手牌中拥有“CS”特征的数码宝贝卡牌？",
        ),
        DIGI_TARGET: PromptRef (
            "Choose 1 Digimon card with the [CS] trait from your hand to digivolve into",
                "手札から、進化先となる特徴に「CS」を持つデジモンカード1枚を選ぶ",
                "從我方手牌中，選擇要進化成的 1 張擁有「CS」特徵的數碼寶貝卡",
                "从我方手牌中，选择要进化成的 1 张拥有“CS”特征的数码宝贝卡牌",
        ),
        DIGI_SOURCE: PromptRef (
            "Choose 1 of your other Digimon with the [CS] trait to digivolve",
                "進化させる、特徴に「CS」を持つ他の自分のデジモン1体を選ぶ",
                "選擇要進化的我方 1 隻其他擁有「CS」特徵的數碼寶貝",
                "选择要进化的我方另 1 只拥有“CS”特征的数码宝贝",
        ),
    }
    bt22_066("BT22-066") {
        UNSUSPEND_PICK: PromptRef (
            "Choose 1 Digimon to unsuspend (yours or your opponent's)",
                "アクティブにするデジモン1体を選ぶ（自分か相手）",
                "選擇 1 隻要置為活動狀態的數碼寶貝（你的或對方的）",
                "选择 1 只要转换为活跃状态的数码宝贝（你的或对方的）",
        ),
        SUSPEND_PICK: PromptRef (
            "Choose 1 Digimon to suspend (yours or your opponent's)",
                "レストさせるデジモン1体を選ぶ（自分か相手）",
                "選擇 1 隻要使其休息的數碼寶貝（你的或對方的）",
                "选择 1 只要转换为休息状态的数码宝贝（你的或对方的）",
        ),
        DEDIG_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to ＜De-Digivolve 1＞",
                "≪退化1≫する相手のデジモン1体を選ぶ",
                "選擇 1 隻對方數碼寶貝《退化1》",
                "选择 1 只对方数码宝贝《退化1》",
        ),
    }
    bt22_067("BT22-067") {
        BUFF_PICK: PromptRef (
            "Choose 1 of your Digimon to give +3000 DP until your opponent's turn ends",
                "相手のターン終了までDP+3000する自分のデジモンを1体選ぶ",
                "選擇我方1隻數碼寶貝，在對方回合結束前DP值+3000",
                "选择我方1只数码宝贝，直到对方的回合结束为止DP+3000",
        ),
        ATTACKER_PICK: PromptRef (
            "Choose 1 of your Digimon to attack a player",
                "プレイヤーにアタックする自分のデジモンを1体選ぶ",
                "選擇要向玩家攻擊的我方數碼寶貝 1 隻",
                "选择要向玩家攻击的我方数码宝贝 1 只",
        ),
        REVEAL_PLAY_PICK: PromptRef (
            "Choose the black or red card (play cost 4 or less) to play without paying the cost",
                "コストを支払わず登場させる黒か赤の登場コスト4以下のカードを選ぶ",
                "選擇要不需耗費消耗值登場的黑色或紅色（登場消耗值4以下）卡片",
                "选择要不支付费用登场的黑色或红色（登场费用不高于4）卡牌",
        ),
    }
    bt22_068("BT22-068") {
        RETURN_GATE: PromptRef (
            "Return 1 Digimon card with [Tyrannomon] in its name or the [Dinosaur] trait from your trash to your hand?",
                "自分のトラッシュから、名称に「ティラノモン」を含むか特徴に「恐竜型」を持つデジモンカード1枚を手札に戻す？",
                "從我方廢卡區中，將 1 張名稱包含「巨龍獸」或擁有「恐龍型」特徵的數碼寶貝卡放回手牌？",
                "从我方废弃区中，将 1 张名称中包含“巨龙兽”或拥有“恐龙型”特征的数码宝贝卡牌放回到手牌中？",
        ),
        RETURN_PICK: PromptRef (
            "Choose 1 Digimon card with [Tyrannomon] in its name or the [Dinosaur] trait from your trash to return to your hand",
                "自分のトラッシュから、手札に戻す名称に「ティラノモン」を含むか特徴に「恐竜型」を持つデジモンカード1枚を選ぶ",
                "從我方廢卡區中，選擇要放回手牌的 1 張名稱包含「巨龍獸」或擁有「恐龍型」特徵的數碼寶貝卡",
                "从我方废弃区中，选择要放回到手牌中的 1 张名称中包含“巨龙兽”或拥有“恐龙型”特征的数码宝贝卡牌",
        ),
    }
    bt22_069("BT22-069") {
        GROUP_NIGHT_CLAW: HeadingRef (
            "card with the [Night Claw] trait",
                "特徴に「ナイトクロウ」を持つカード",
                "擁有「夜之鴉」特徵的卡片",
                "拥有“夜之爪”特征的卡牌",
        ),
        GROUP_LIGHT_FANG: HeadingRef (
            "card with the [Light Fang] or [Galaxy] trait",
                "特徴に「ライトファング」/「銀河型」を持つカード",
                "擁有「光之牙」/「銀河型」特徵的卡片",
                "拥有“光之牙”/“银河型”特征的卡牌",
        ),
        REVEAL_NIGHT_CLAW_PROMPT: PromptRef (
            "Choose 1 card with the [Night Claw] trait among the revealed cards to add to your hand",
                "オープンしたカードから、[ナイトクロウ]の特徴を持つカードを1枚手札に加える",
                "從翻開的卡片中選擇 1 張擁有[夜之鴉]特徵的卡片加入手牌",
                "从翻开的卡牌中选择 1 张拥有[夜之爪]特征的卡牌加入手牌",
        ),
        REVEAL_LIGHT_FANG_PROMPT: PromptRef (
            "Choose 1 card with the [Light Fang] or [Galaxy] trait among the revealed cards to add to your hand",
                "オープンしたカードから、[ライトファング]か[銀河型]の特徴を持つカードを1枚手札に加える",
                "從翻開的卡片中選擇 1 張擁有[光之牙]或[銀河型]特徵的卡片加入手牌",
                "从翻开的卡牌中选择 1 张拥有[光之牙]或[银河型]特征的卡牌加入手牌",
        ),
    }
    bt22_070("BT22-070") {
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's level 4 or lower Digimon to delete",
                "消滅させる相手のLv.4以下のデジモンを1体選ぶ",
                "選擇要消滅的 1 隻對方Lv.4 以下的數碼寶貝",
                "选择要消灭的 1 只对方等级不高于Lv.4的数码宝贝",
        ),
        ATK_GATE: PromptRef (
            "Have this Digimon digivolve into a Digimon card with [Tyrannomon] in its name or the [Dinosaur] trait in your hand?",
                "このデジモンを、手札の名称に[ティラノモン]を含むか特徴に[恐竜型]を持つデジモンカードに進化させる？",
                "使此數碼寶貝進化成手牌中名稱包含「巨龍獸」或擁有「恐龍型」特徵的數碼寶貝卡？",
                "使此数码宝贝进化成手牌中名称中包含“巨龙兽”或拥有“恐龙型”特征的数码宝贝卡牌？",
        ),
        ATK_PICK: PromptRef (
            "Choose the Digimon in your hand to digivolve into",
                "進化先となる手札のデジモンを選ぶ",
                "選擇要進化成的手牌數碼寶貝",
                "选择要进化成的手牌数码宝贝",
        ),
    }
    bt22_071("BT22-071") {
        PLAY_GATE: PromptRef (
            "Play 1 [Jimmy KEN] from your hand without paying the cost?",
                "自分の手札から、「ジミィKEN」1枚をコストを支払わずに登場させる？",
                "從我方手牌中，不需耗費消耗值登場 1 張「吉米肯」？",
                "从我方手牌中，不支付费用登场 1 张“Jimmy Ken”？",
        ),
        PLAY_PICK: PromptRef (
            "Choose 1 [Jimmy KEN] from your hand to play without paying the cost",
                "自分の手札から、コストを支払わずに登場させる「ジミィKEN」1枚を選ぶ",
                "從我方手牌中，選擇要不需耗費消耗值登場的 1 張「吉米肯」",
                "从我方手牌中，选择要不支付费用登场的 1 张“Jimmy Ken”",
        ),
        RETURN_GATE: PromptRef (
            "Return 1 Digimon card with the [Flame] or [CS] trait from your trash to your hand?",
                "自分のトラッシュから、特徴に「火炎型」/「CS」を持つデジモンカード1枚を手札に戻す？",
                "從我方廢卡區中，將 1 張擁有「火焰型」或「CS」特徵的數碼寶貝卡放回手牌？",
                "从我方废弃区中，将 1 张拥有“火炎型”或“CS”特征的数码宝贝卡牌放回到手牌中？",
        ),
        RETURN_PICK: PromptRef (
            "Choose 1 Digimon card with the [Flame] or [CS] trait from your trash to return to your hand",
                "自分のトラッシュから、手札に戻す特徴に「火炎型」/「CS」を持つデジモンカード1枚を選ぶ",
                "從我方廢卡區中，選擇要放回手牌的 1 張擁有「火焰型」或「CS」特徵的數碼寶貝卡",
                "从我方废弃区中，选择要放回到手牌中的 1 张拥有“火炎型”或“CS”特征的数码宝贝卡牌",
        ),
    }
    bt22_072("BT22-072") {
        PLAY_GATE: PromptRef (
            "Play 1 Tamer card with the [Night Claw] or [Light Fang] trait from your hand without paying the cost, excluding cards with the same name as any of your Tamers?",
                "自分の手札から、特徴に[ナイトクロウ]か[ライトファング]を持ち、自分のテイマーと同じ名称ではないテイマーカードを1枚コストを支払わず登場させる？",
                "從我方手牌中，1 張擁有[夜之鴉]或[光之牙]特徵、且與我方馴獸師名稱不同的馴獸師卡不需耗費消耗值即可登場？",
                "从我方的手牌中，不支付费用登场 1 张拥有[夜之爪]或[光之牙]特征且与我方场上所有驯兽师名称均不相同的驯兽师卡牌？",
        ),
        PLAY_PICK: PromptRef (
            "Choose 1 Tamer card with the [Night Claw] or [Light Fang] trait in your hand to play without paying the cost, excluding cards with the same name as any of your Tamers",
                "自分の手札から、コストを支払わず登場させる特徴に[ナイトクロウ]/[ライトファング]を持ち、自分のテイマーと同じ名称ではないテイマーカードを1枚選ぶ",
                "從我方手牌中，選擇要不需耗費消耗值登場的 1 張擁有[夜之鴉]/[光之牙]特徵、且與我方馴獸師名稱不同的馴獸師卡",
                "从我方的手牌中，选择要不支付费用登场的 1 张拥有[夜之爪]/[光之牙]特征且与我方场上所有驯兽师名称均不相同的驯兽师卡牌",
        ),
        PREVENT_GATE: PromptRef (
            "Trash 2 same-level cards from this Digimon's digivolution cards to prevent this Digimon from being deleted?",
                "このデジモンの進化元から、Lv.の同じカード2枚を破棄して、このデジモンの消滅を防ぐ？",
                "從此數碼寶貝的進化元中廢除 2 張相同Lv.的卡片，使此數碼寶貝不會消滅？",
                "从此数码宝贝的进化源中丢弃 2 张Lv.数值相同的卡牌，使此数码宝贝不会被消灭？",
        ),
        LEVEL_PICK: PromptRef (
            "Choose which level of digivolution cards to trash",
                "破棄する進化元のLv.を選ぶ",
                "選擇要廢除的進化元卡的Lv.",
                "选择要丢弃的进化源卡牌的Lv.",
        ),
        PAIR_PICK: PromptRef (
            "Choose 2 digivolution cards of that level to trash",
                "そのLv.の進化元を2枚選んで破棄する",
                "選擇該Lv.的 2 張進化元卡廢除",
                "选择该Lv.的 2 张进化源卡牌丢弃",
        ),
    }
    bt22_073("BT22-073") {
        RESTRICT_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon or Tamers that can't suspend until their turn ends",
                "相手のターン終了まで、レストできなくする相手のデジモン/テイマーを1体選ぶ",
                "選擇 1 隻對方數碼寶貝或馴獸師，直到對方回合結束無法休息",
                "选择 1 只对方数码宝贝或驯兽师，直到对方的回合结束无法转换为休息状态",
        ),
        PREVENT_GATE: PromptRef (
            "Trash 2 same-level digivolution cards to prevent this Digimon from being deleted?",
                "Lv.の同じ進化元カード2枚を破棄して、このデジモンの消滅を防ぐ？",
                "廢除 2張相同Lv.的進化元卡，防止此數碼寶貝被消滅？",
                "丢弃 2张Lv.数值相同的进化源卡牌，防止此数码宝贝被消灭？",
        ),
        LEVEL_PICK: PromptRef (
            "Choose which level of digivolution cards to trash",
                "破棄する進化元のLv.を選ぶ",
                "選擇要廢除的進化元Lv.",
                "选择要丢弃的进化源Lv.数值",
        ),
        PAIR_PICK: PromptRef (
            "Choose 2 digivolution cards of that level to trash",
                "そのLv.の進化元を2枚選んで破棄する",
                "選擇該Lv.的 2 張進化元廢除",
                "选择该Lv.数值的 2 张进化源丢弃",
        ),
    }
    bt22_074("BT22-074") {
        MAIN_GATE: PromptRef (
            "Pay 3 cost to delete 1 of your opponent's level 5 or lower Digimon, gain ＜Security A. +1＞ for this Digimon for the turn if this effect doesn't delete, then allow this Digimon to attack?",
                "3コスト支払うことで、Lv.5以下の相手のデジモン1体を消滅させ、この効果で消滅しなかったならターン終了までこのデジモンは≪Sアタック+1≫を得て、その後、このデジモンでアタックできる？",
                "耗費消耗值 3，並消滅對方 1 隻 Lv.5 以下的數碼寶貝，若以此效果沒有消滅，這個回合此數碼寶貝獲得《S攻擊+1》，之後可以使用此數碼寶貝進行攻擊？",
                "支付 3 费用，并消灭对方 1 只等级不高于Lv.5的数码宝贝，若通过此效果没有消灭，本回合此数码宝贝获得《安防攻击+1》效果，此后可以用此数码宝贝进行攻击？",
        ),
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's level 5 or lower Digimon to delete",
                "消滅させる相手のLv.5以下のデジモン1体を選ぶ",
                "選擇要消滅的對方 1 隻 Lv.5 以下的數碼寶貝",
                "选择要消灭的对方 1 只等级不高于Lv.5的数码宝贝",
        ),
        TRASH_PICK: PromptRef (
            "Choose 1 card in your hand to trash (after drawing 2)",
                "（2枚引いた後）破棄する自分の手札1枚を選ぶ",
                "選擇我方 1 張手牌廢除（抽 2 張後）",
                "选择我方 1 张手牌丢弃（抽 2 张后）",
        ),
        PLAY_GATE: PromptRef (
            "Play 1 level 4 or lower Digimon card with the [Flame] or [CS] trait from your trash without paying the cost?",
                "自分のトラッシュから、特徴に「火炎型」/「CS」を持つLv.4以下のデジモンカード1枚をコストを支払わずに登場させる？",
                "從我方廢卡區中，不需耗費消耗值登場 1 張擁有「火焰型」或「CS」特徵 Lv.4 以下的數碼寶貝卡？",
                "从我方废弃区中，不支付费用登场 1 张拥有“火炎型”或“CS”特征且等级不高于Lv.4的数码宝贝卡牌？",
        ),
    }
    bt22_075("BT22-075") {
        LINK_GATE: PromptRef (
            "Link 1 level 4 or lower Digimon card from your trash or this Digimon's digivolution cards to this Digimon without paying the cost?",
                "自分のトラッシュかこのデジモンの進化元から、Lv.4以下のデジモンカード1枚をこのデジモンにコストを支払わずリンクする？",
                "從我方廢卡區中或此數碼寶貝的進化元中，1 張Lv.4以下的數碼寶貝卡不需耗費消耗值即可與此數碼寶貝連線？",
                "从我方废弃区中或此数码宝贝的进化源中，不支付费用将 1 张等级不高于Lv.4的数码宝贝卡牌与此数码宝贝链接？",
        ),
        LINK_PICK: PromptRef (
            "Choose 1 level 4 or lower Digimon card from your trash or this Digimon's digivolution cards to link to this Digimon without paying the cost",
                "自分のトラッシュかこのデジモンの進化元から、このデジモンにコストを支払わずリンクするLv.4以下のデジモンカードを1枚選ぶ",
                "從我方廢卡區中或此數碼寶貝的進化元中，選擇要不需耗費消耗值與此數碼寶貝連線的 1 張Lv.4以下數碼寶貝卡",
                "从我方废弃区中或此数码宝贝的进化源中，选择要不支付费用与此数码宝贝链接的 1 张等级不高于Lv.4的数码宝贝卡牌",
        ),
        PLAY_LINK_GATE: PromptRef (
            "Play 1 of this Digimon's link cards without paying the cost?",
                "このデジモンのリンクカードを1枚コストを支払わず登場させる？",
                "此數碼寶貝的 1 張連線卡片不需耗費消耗值即可登場？",
                "不支付费用登场此数码宝贝的 1 张链接卡牌？",
        ),
        PLAY_LINK_PICK: PromptRef (
            "Choose 1 of this Digimon's link cards to play without paying the cost",
                "コストを支払わず登場させるこのデジモンのリンクカードを1枚選ぶ",
                "選擇要不需耗費消耗值登場的此數碼寶貝的 1 張連線卡片",
                "选择要不支付费用登场的此数码宝贝的 1 张链接卡牌",
        ),
    }
    bt22_076("BT22-076") {
        SEC_GATE: PromptRef (
            "Trash this Digimon's bottom face-down digivolution card to place 1 Digimon (DP ≤ this Digimon's DP) as the top security card?",
                "このデジモンの裏向きの進化元を下から1枚破棄し、このデジモンのDP以下のデジモン1体をセキュリティの一番上に置く？",
                "廢除此數碼寶貝背面朝上的進化元卡中最下面的1張，將 1 隻 DP值不高於此數碼寶貝的DP值的數碼寶貝置於安全區上面？",
                "丢弃此数码宝贝正面朝下的进化源中最下方的1张，将 1 只 DP不高于此数码宝贝DP的数码宝贝置于安防区最上方？",
        ),
        SEC_PICK: PromptRef (
            "Choose 1 Digimon (yours or your opponent's) with DP ≤ this Digimon's DP to place as the top security card",
                "セキュリティの一番上に置く、このデジモンのDP以下のデジモン（自分か相手）を1体選ぶ",
                "選擇 1 隻 DP值不高於此數碼寶貝的DP值的數碼寶貝（我方或對方）置於安全區上面",
                "选择 1 只 DP不高于此数码宝贝DP的数码宝贝（我方或对方）置于安防区最上方",
        ),
    }
    bt22_077("BT22-077") {
        TRASH_PICK: PromptRef (
            "Choose 4 digivolution cards from your opponent's Digimon to trash",
                "破棄する相手のデジモンの進化元を4枚選ぶ",
                "選擇要廢除的對方數碼寶貝進化元卡 4 張",
                "选择要丢弃的对方数码宝贝进化源 4 张",
        ),
        RETURN_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with 1 or fewer digivolution cards to return to the bottom of the deck",
                "デッキの下に戻す、進化元が1枚以下の相手のデジモンを1体選ぶ",
                "選擇對方 1 隻進化元卡張數在 1 張以下的數碼寶貝，放回卡組下面",
                "选择对方 1 只进化源张数不多于 1 张的数码宝贝，放回到其卡组最下方",
        ),
        UNSUSPEND_GATE: PromptRef (
            "Unsuspend 1 of your Digimon?",
                "自分のデジモンを1体アクティブにする？",
                "使我方 1 隻數碼寶貝置為活動狀態？",
                "使我方 1 只数码宝贝转换为活跃状态？",
        ),
        UNSUSPEND_PICK: PromptRef (
            "Choose 1 of your Digimon to unsuspend",
                "アクティブにする自分のデジモンを1体選ぶ",
                "選擇要置為活動狀態的我方數碼寶貝 1 隻",
                "选择要转换为活跃状态的我方数码宝贝 1 只",
        ),
    }
    bt22_078("BT22-078") {
        DELETE_LOWEST_LEVEL: PromptRef (
            "Choose 1 of your opponent's lowest-level Digimon to delete",
                "消滅させる最もLv.の低い相手のデジモンを1体選ぶ",
                "選擇要消滅的 1 隻對方Lv.最低的數碼寶貝",
                "选择要消灭的 1 只对方Lv.数值最低的数码宝贝",
        ),
    }
    bt22_079("BT22-079") {
        REDUCE_GATE: PromptRef (
            "Reduce the play cost of this Digimon card with the [Eater] trait by 1?",
                "この特徴に[イーター]を持つデジモンカードの登場コストを1減らす？",
                "將此擁有「侵蝕者」特徵的數碼寶貝的登場消耗值減少 1？",
                "将此拥有“侵食者”特征的数码宝贝的登场费用减少 1？",
        ),
    }
    bt22_080("BT22-080") {
        MOVE_SPECIES_PICK: PromptRef (
            "Choose 1 [Eater (Species Form)] from this Digimon's digivolution cards to place as the bottom digivolution card of your [Mother Eater] in the breeding area",
                "このデジモンの進化元から、育成エリアの自分の「マザー・イーター」の進化元の下に置く「イーター（原種形態）」1枚を選ぶ",
                "從此數碼寶貝的進化元中，選擇 1 張「侵蝕者（原種型態）」放置在我方育成區「母體・侵蝕者」的進化元下面",
                "从此数码宝贝的进化源中，选择 1 张“侵食者（原种型态）”置于我方养成区“侵食者母体”的进化源最下方",
        ),
        REDUCE_GATE: PromptRef (
            "Reduce the play cost of this Digimon card with the [Eater] trait by 1?",
                "この特徴に「イーター」を持つデジモンカードの支払う登場コストを1減らす？",
                "將此擁有「侵蝕者」特徵的數碼寶貝卡耗費的登場消耗值-1？",
                "将此拥有“侵食者”特征的数码宝贝卡牌需支付的登场费用-1？",
        ),
        PLAY_TAMER_GATE: PromptRef (
            "Play 1 Tamer card with the [CS] trait from your hand without paying the cost?",
                "自分の手札から、特徴に「CS」を持つテイマーカード1枚をコストを支払わずに登場させる？",
                "從我方手牌中，不需耗費消耗值登場 1 張擁有「CS」特徵的馴獸師卡？",
                "从我方手牌中，不支付费用登场 1 张拥有“CS”特征的驯兽师卡牌？",
        ),
        PLACE_SPECIES_GATE: PromptRef (
            "Place 1 [Eater (Species Form)] from this Digimon's digivolution cards as the bottom digivolution card of your [Mother Eater] in the breeding area?",
                "このデジモンの進化元から、「イーター（原種形態）」1枚を育成エリアの自分の「マザー・イーター」の進化元の下に置く？",
                "從此數碼寶貝的進化元中，將 1 張「侵蝕者（原種型態）」放置在我方育成區「母體・侵蝕者」的進化元下面？",
                "从此数码宝贝的进化源中，将 1 张“侵食者（原种型态）”置于我方养成区“侵食者母体”的进化源最下方？",
        ),
    }
    bt22_081("BT22-081") {
        CANT_SUSPEND_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to prevent from suspending until the end of your opponent's turn",
                "相手のデジモンを1体選ぶ。相手のターン終了まで、そのデジモンはレストできない",
                "選擇 1 隻對方數碼寶貝，使其在對方回合結束前無法休息",
                "选择 1 只对方数码宝贝，使其直到对方的回合结束为止无法转换为休息状态",
        ),
        PLACE_PICK: PromptRef (
            "Choose 1 [Yuuko Kamishiro] from your hand or trash to place as this Digimon's bottom digivolution card",
                "自分の手札/トラッシュから、このデジモンの進化元の下に置く[神代悠子]を1枚選ぶ",
                "從我方手牌/廢卡區中，選擇要放置在此數碼寶貝進化元下面的 1 張[神代悠子]",
                "从我方的手牌/废弃区中，选择要置于此数码宝贝进化源最下方的 1 张[神代悠子]",
        ),
        LEAVE_GATE: PromptRef (
            "Play 1 [Yuuko Kamishiro] from this Digimon's digivolution cards without paying the cost?",
                "コストを支払わず、このデジモンの進化元から[神代悠子]を1枚登場させる？",
                "從此數碼寶貝的進化元中，1 張[神代悠子]不需耗費消耗值即可登場？",
                "不支付费用，从此数码宝贝的进化源登场 1 张[神代悠子]？",
        ),
        LEAVE_PICK: PromptRef (
            "Choose 1 [Yuuko Kamishiro] from this Digimon's digivolution cards to play without paying the cost",
                "このデジモンの進化元から、コストを支払わず登場させる[神代悠子]を1枚選ぶ",
                "從此數碼寶貝的進化元中，選擇要不需耗費消耗值登場的 1 張[神代悠子]",
                "从此数码宝贝的进化源中，选择要不支付费用登场的 1 张[神代悠子]",
        ),
    }
    bt22_082("BT22-082") {
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with play cost 7 or lower to delete",
                "消滅させる、登場コスト7以下の相手のデジモンを1体選ぶ",
                "選擇要消滅的、登場消耗值7以下的 1 隻對方數碼寶貝",
                "选择要消灭的、登场费用不高于7的 1 只对方数码宝贝",
        ),
        PLACE_PICK: PromptRef (
            "Choose 1 [Arata Sanada] in your hand or trash to place as this Digimon's bottom digivolution card",
                "このデジモンの進化元の下に置く、自分の手札かトラッシュの[真田アラタ]を1枚選ぶ",
                "選擇我方手牌或廢卡區中的1張「真田新」，置於此數碼寶貝的進化元最下面",
                "选择我方手牌或废弃区中的1张“真田新”，置于此数码宝贝的进化源最下方",
        ),
        LEAVE_GATE: PromptRef (
            "Play 1 [Arata Sanada] from this Digimon's digivolution cards without paying the cost?",
                "コストを支払わず、このデジモンの進化元から[真田アラタ]を1枚登場させる？",
                "不需耗費消耗值，從此數碼寶貝的進化元登場 1 張「真田新」？",
                "不支付费用，从此数码宝贝的进化源登场 1 张“真田新”？",
        ),
        LEAVE_PICK: PromptRef (
            "Choose the [Arata Sanada] to play from this Digimon's digivolution cards",
                "登場させる進化元の[真田アラタ]を選ぶ",
                "選擇要登場的進化元「真田新」",
                "选择要登场的进化源“真田新”",
        ),
    }
    bt22_083("BT22-083") {
        PROTECT_GATE: PromptRef (
            "Suspend this Tamer so 1 of your Digimon with [Greymon] in its name or the [CS] trait is unaffected by your opponent's Digimon's effects and gets +3000 DP for the turn?",
                "このテイマーをレストさせることで、ターン終了まで、名称に「グレイモン」を含むか特徴に「CS」を持つ自分のデジモン1体は相手のデジモンの効果を受けず、DP+3000する？",
                "使此馴獸師休息，這個回合我方 1 隻名稱包含「暴龍獸」或擁有「CS」特徵的數碼寶貝不受對方數碼寶貝的效果影響、DP值+3000？",
                "将此驯兽师转换为休息状态，本回合我方 1 只名称中包含“暴龙兽”或拥有“CS”特征的数码宝贝不受到对方数码宝贝的效果影响，且 DP+3000？",
        ),
        PROTECT_PICK: PromptRef (
            "Choose 1 of your Digimon with [Greymon] in its name or the [CS] trait to be unaffected by your opponent's Digimon's effects and get +3000 DP for the turn",
                "ターン終了まで相手のデジモンの効果を受けずDP+3000する、名称に「グレイモン」を含むか特徴に「CS」を持つ自分のデジモン1体を選ぶ",
                "選擇我方 1 隻名稱包含「暴龍獸」或擁有「CS」特徵的數碼寶貝，這個回合不受對方數碼寶貝的效果影響、DP值+3000",
                "选择我方 1 只名称中包含“暴龙兽”或拥有“CS”特征的数码宝贝，本回合不受到对方数码宝贝的效果影响，且 DP+3000",
        ),
        INH_PICK: PromptRef (
            "Choose 1 of your Digimon to give +3000 DP for the turn",
                "ターン終了までDP+3000する自分のデジモンを1体選ぶ",
                "選擇我方 1 隻數碼寶貝，這個回合 DP值+3000",
                "选择我方 1 只数码宝贝，本回合 DP+3000",
        ),
    }
    bt22_084("BT22-084") {
        PLAY_GATE: PromptRef (
            "Play 1 [Agumon] or [Gabumon] from your hand without paying the cost?",
                "自分の手札の[アグモン]か[ガブモン]を1枚、コストを支払わず登場させる？",
                "從我方手牌中，1 張[亞古獸]或[加布獸]不需耗費消耗值即可登場？",
                "从我方的手牌中，不支付费用登场 1 张[亚古兽]或[加布兽]？",
        ),
        PLAY_PICK: PromptRef (
            "Choose 1 [Agumon] or [Gabumon] in your hand to play without paying the cost",
                "コストを支払わず登場させる自分の手札の[アグモン]か[ガブモン]を1枚選ぶ",
                "從我方手牌中，選擇要不需耗費消耗值登場的 1 張[亞古獸]或[加布獸]",
                "从我方的手牌中，选择要不支付费用登场的 1 张[亚古兽]或[加布兽]",
        ),
    }
    bt22_085("BT22-085") {
        ON_PLAY_PICK: PromptRef (
            "Choose 1 of your Digimon with [Veedramon] in its name to get +3000 DP until your opponent's turn ends",
                "相手のターン終了までDP+3000する、名称に[ブイドラモン]を含む自分のデジモンを1体選ぶ",
                "選擇我方1隻名稱包含「V龍獸」的數碼寶貝，在對方回合結束前DP值+3000",
                "选择我方1只名称中包含“V龙兽”的数码宝贝，直到对方的回合结束为止DP+3000",
        ),
        ATTACK_GATE: PromptRef (
            "Return this Tamer to your hand to give the attacking Digimon with [Veedramon] in its name ＜Jamming＞ for the turn?",
                "このテイマーを手札に戻し、ターン終了まで、アタック中の名称に[ブイドラモン]を含むデジモンに≪ジャミング≫を与える？",
                "將此馴獸師放回手牌，使攻擊中、名稱包含「V龍獸」的數碼寶貝在這個回合獲得《干擾》？",
                "将此驯兽师放回手牌，使攻击中、名称中包含“V龙兽”的数码宝贝在本回合获得《干扰》效果？",
        ),
    }
    bt22_086("BT22-086") {
        COST_GATE: PromptRef (
            "Return this Tamer to the bottom of the deck to allow playing 1 [Yao Qinglan] from your hand without paying the cost, then, if you have no Digimon, allow playing 1 [Sangomon] from your trash without paying the cost?",
                "このテイマーをデッキの下に戻すことで、自分の手札から「姚青嵐」1枚をコストを支払わずに登場でき、その後、自分のデジモンがいないなら、自分のトラッシュから「サンゴモン」1枚をコストを支払わずに登場できる？",
                "將此馴獸師放回卡組下面，可以從我方手牌中不需耗費消耗值登場 1 張「姚青嵐」，之後若場上不存在我方數碼寶貝，可以從我方廢卡區中不需耗費消耗值登場 1 張「珊瑚獸」？",
                "将此驯兽师放回到卡组最下方，可以从我方手牌中不支付费用登场 1 张“姚青岚”，此后若我方场上不存在数码宝贝，可以从我方废弃区中不支付费用登场 1 张“珊瑚兽”？",
        ),
        YAO_PICK: PromptRef (
            "Choose 1 [Yao Qinglan] from your hand to play without paying the cost",
                "自分の手札から、コストを支払わずに登場させる「姚青嵐」1枚を選ぶ",
                "從我方手牌中，選擇要不需耗費消耗值登場的 1 張「姚青嵐」",
                "从我方手牌中，选择要不支付费用登场的 1 张“姚青岚”",
        ),
        SANGO_PICK: PromptRef (
            "Choose 1 [Sangomon] from your trash to play without paying the cost",
                "自分のトラッシュから、コストを支払わずに登場させる「サンゴモン」1枚を選ぶ",
                "從我方廢卡區中，選擇要不需耗費消耗值登場的 1 張「珊瑚獸」",
                "从我方废弃区中，选择要不支付费用登场的 1 张“珊瑚兽”",
        ),
        DRAW_GATE: PromptRef (
            "Suspend this Tamer to ＜Draw 1＞?",
                "このテイマーをレストさせることで、≪1ドロー≫する？",
                "使此馴獸師休息以 《1抽》？",
                "将此驯兽师转换为休息状态以 《抽1张卡》？",
        ),
    }
    bt22_087("BT22-087") {
        SUSPEND_GATE: PromptRef (
            "Suspend this Tamer to give 1 of your opponent's Digimon -2000 DP for the turn (then 1 of your Digimon may app fuse into a Digimon card in your hand)?",
                "このテイマーをレストさせることで、ターン終了まで相手のデジモン1体をDP-2000する（その後、自分のデジモン1体を手札のデジモンカードにアプ合体できる）？",
                "使此馴獸師休息，在這個回合結束前，對方 1 隻數碼寶貝的DP值-2000（之後，我方1隻數碼寶貝可以APP合體手牌中的數碼寶貝卡）？",
                "将此驯兽师转换为休息状态，直到本回合结束为止，对方 1 只数码宝贝的DP-2000（此后，可以将我方1只数码宝贝应用合体成手牌中的数码宝贝卡牌）？",
        ),
        DEBUFF_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to get -2000 DP for the turn",
                "このターンの間、DPを-2000する相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝，在這個回合結束前，DP值-2000",
                "选择 1 只对方数码宝贝，直到本回合结束为止，DP-2000",
        ),
        FUSE_PICK: PromptRef (
            "Choose the App Fusion Digimon card in your hand to fuse into",
                "アプ合体先の、自分の手札のデジモンカードを選ぶ",
                "選擇要APP合體成的、我方手牌中的數碼寶貝卡",
                "选择要应用合体成的、我方手牌中的数码宝贝卡牌",
        ),
    }
    bt22_088("BT22-088") {
        RETURN_GATE: PromptRef (
            "Return this Tamer to the bottom of the deck to optionally play 1 [Arisa Kinosaki] from your hand without paying the cost, then, if you have no Digimon, optionally play 1 [Shoemon] from your trash without paying the cost?",
                "このテイマーをデッキの下に戻し、自分の手札から[城之崎有紗]1枚をコストを支払わずに登場できる。その後、自分のデジモンがいないなら、自分のトラッシュから[シューモン]1枚をコストを支払わずに登場できる？",
                "將此馴獸師放回卡組下面，可從我方手牌中不需耗費消耗值登場1張「城之崎有紗」。之後，若場上不存在我方的數碼寶貝，可從我方廢卡區中不需耗費消耗值登場1張「鞋子獸」？",
                "将此驯兽师放回到卡组最下方，可以从我方手牌中不支付费用登场1张“城之崎有纱”。此后，若我方场上不存在数码宝贝，则可以从我方废弃区中不支付费用登场1张“鞋鞋兽”？",
        ),
        ARISA_PICK: PromptRef (
            "Choose the [Arisa Kinosaki] in your hand to play without paying the cost",
                "コストを支払わず登場させる、手札の[城之崎有紗]を選ぶ",
                "選擇要不需耗費消耗值登場的、手牌中的「城之崎有紗」",
                "选择要不支付费用登场的、手牌中的「城之崎有纱」",
        ),
        SHOEMON_PICK: PromptRef (
            "Choose the [Shoemon] in your trash to play without paying the cost",
                "コストを支払わず登場させる、トラッシュの[シューモン]を選ぶ",
                "選擇要不需耗費消耗值登場的、廢卡區中的「鞋子獸」",
                "选择要不支付费用登场的、废弃区中的「鞋鞋兽」",
        ),
        DRAW_GATE: PromptRef (
            "Your Token or Digimon with the [Puppet] trait was played — suspend this Tamer to ＜Draw 1＞?",
                "自分のトークンか特徴に[パペット型]を持つ自分のデジモンが登場した——このテイマーをレストさせることで、≪1ドロー≫する？",
                "我方的指示物或我方擁有「玩偶型」特徵的數碼寶貝登場了，使此馴獸師休息以《1抽》？",
                "我方的替代卡或我方拥有“玩偶型”特征的数码宝贝登场了，将此驯兽师转换为休息状态以《抽1张卡》？",
        ),
    }
    bt22_089("BT22-089") {
        RETURN_GATE: PromptRef (
            "Return this Tamer to the bottom of the deck to allow playing 1 play cost 4 or higher [Mirei Mikagura] or play cost 4 or higher Tamer card with the [CS] trait from your hand without paying the cost?",
                "このテイマーをデッキの下に戻すことで、自分の手札から、登場コスト4以上の「御神楽ミレイ」か特徴に「CS」を持つ登場コスト4以上のテイマーカード1枚をコストを支払わずに登場できる？",
                "將此馴獸師放回卡組下面，可以從我方手牌中，不需耗費消耗值登場 1 張登場消耗值 4 以上的「御神樂米蕾」或擁有「CS」特徵且登場消耗值 4 以上的馴獸師卡？",
                "将此驯兽师放回到卡组最下方，可以从我方手牌中，不支付费用登场 1 张登场费用为 4 或更高的“御神乐美丽”或拥有“CS”特征且登场费用为 4 或更高的驯兽师卡牌？",
        ),
        PLAY_PICK: PromptRef (
            "Choose 1 play cost 4 or higher [Mirei Mikagura] or play cost 4 or higher Tamer card with the [CS] trait from your hand to play without paying the cost",
                "自分の手札から、コストを支払わずに登場させる登場コスト4以上の「御神楽ミレイ」か特徴に「CS」を持つ登場コスト4以上のテイマーカード1枚を選ぶ",
                "從我方手牌中，選擇要不需耗費消耗值登場的 1 張登場消耗值 4 以上的「御神樂米蕾」或擁有「CS」特徵且登場消耗值 4 以上的馴獸師卡",
                "从我方手牌中，选择要不支付费用登场的 1 张登场费用为 4 或更高的“御神乐美丽”或拥有“CS”特征且登场费用为 4 或更高的驯兽师卡牌",
        ),
        TRASH_GATE: PromptRef (
            "Trash 1 card with the [Holy Beast], [Angel], [Archangel], [Fallen Angel] or [CS] trait from your hand to ＜Draw 2＞?",
                "自分の手札から、特徴に「聖獣型」/「天使型」/「大天使型」/「堕天使型」/「CS」を持つカード1枚を破棄することで、≪2ドロー≫する？",
                "從我方手牌中，廢除 1 張擁有「聖獸型」/「天使型」/「大天使型」/「墮天使型」/「CS」特徵的卡片，並《2抽》？",
                "从我方手牌中，丢弃 1 张拥有“圣兽型”/“天使型”/“大天使型”/“堕天使型”/“CS”特征的卡牌，并《抽2张卡》？",
        ),
        TRASH_PICK: PromptRef (
            "Choose 1 card with the [Holy Beast], [Angel], [Archangel], [Fallen Angel] or [CS] trait from your hand to trash",
                "自分の手札から、破棄する特徴に「聖獣型」/「天使型」/「大天使型」/「堕天使型」/「CS」を持つカード1枚を選ぶ",
                "從我方手牌中，選擇要廢除的 1 張擁有「聖獸型」/「天使型」/「大天使型」/「墮天使型」/「CS」特徵的卡片",
                "从我方手牌中，选择要丢弃的 1 张拥有“圣兽型”/“天使型”/“大天使型”/“堕天使型”/“CS”特征的卡牌",
        ),
    }
    bt22_090("BT22-090") {
        DIGIVOLVE_GATE: PromptRef (
            "Delete 1 of your other Digimon or Tamers with [Knightmon] in its text or the [CS] trait to digivolve this Tamer into [LordKnightmon] in your hand with the digivolution cost reduced by 3?",
                "「ナイトモン」の記述があるか特徴に「CS」を持つ他の自分のデジモンかテイマーを1体消滅させ、このテイマーを手札の[ロードナイトモン]に支払う進化コスト-3で進化させる？",
                "消滅我方 1 隻其他有記載「騎士獸」或擁有[CS]特徵的數碼寶貝或馴獸師，將此馴獸師耗費進化消耗值-3進化成手牌中的「劍皇獸」？",
                "消灭我方另 1 只记述有「骑士兽」或拥有[CS]特征的数码宝贝或驯兽师，将此驯兽师以需支付的进化费用-3进化成手牌中的「领主骑士兽」？",
        ),
        SAC_PICK: PromptRef (
            "Choose 1 of your other Digimon or Tamers with [Knightmon] in its text or the [CS] trait to delete as the cost",
                "コストとして消滅させる、「ナイトモン」の記述があるか特徴に「CS」を持つ他の自分のデジモンかテイマーを1体選ぶ",
                "選擇作為費用消滅的 1 隻我方其他有記載「騎士獸」或擁有[CS]特徵的數碼寶貝或馴獸師",
                "选择作为费用消灭的 1 只我方其它记述有「骑士兽」或拥有[CS]特征的数码宝贝或驯兽师",
        ),
        TARGET_PICK: PromptRef (
            "You may choose 1 [LordKnightmon] in your hand for this Tamer to digivolve into with the digivolution cost reduced by 3",
                "このテイマーの進化先の手札の[ロードナイトモン]を1枚まで選ぶ（支払う進化コスト-3）",
                "可選擇手牌中 1 張「劍皇獸」，讓此馴獸師耗費進化消耗值-3進化成該卡",
                "可选择手牌中 1 张「领主骑士兽」，让此驯兽师以需支付的进化费用-3进化成该卡牌",
        ),
    }
    bt22_091("BT22-091") {
        SWITCH_GATE: PromptRef (
            "Suspend this Tamer to change the attack target to 1 of your Digimon with the [Unidentified] or [CS] trait?",
                "このテイマーをレストさせることで、アタック対象を特徴に[種族不明]か[CS]を持つ自分のデジモン1体に変更する？",
                "使此馴獸師休息，將攻擊對象變更為 1 隻我方擁有「種族不明」或「CS」特徵的數碼寶貝？",
                "将此驯兽师转换为休息状态，将攻击目标变更为 1 只我方拥有“种族不明”或“CS”特征的数码宝贝？",
        ),
        SWITCH_PICK: PromptRef (
            "Choose 1 of your Digimon with the [Unidentified] or [CS] trait to become the new attack target",
                "新しいアタック対象にする特徴に[種族不明]か[CS]を持つ自分のデジモンを1体選ぶ",
                "選擇 1 隻我方擁有「種族不明」或「CS」特徵的數碼寶貝作為新攻擊對象",
                "选择 1 只我方拥有“种族不明”或“CS”特征的数码宝贝作为新攻击目标",
        ),
        INH_SWITCH_GATE: PromptRef (
            "[Eater Adam]: change the attack target to 1 of your Digimon with the [Unidentified] or [CS] trait?",
                "[イーター・アダム]：アタック対象を特徴に[種族不明]か[CS]を持つ自分のデジモン1体に変更する？",
                "「侵蝕者・亞當」：將攻擊對象變更為 1 隻我方擁有「種族不明」或「CS」特徵的數碼寶貝？",
                "“侵食者亚当”：将攻击目标变更为 1 只我方拥有“种族不明”或“CS”特征的数码宝贝？",
        ),
    }
    bt22_092("BT22-092") {
        INVOKE_PICK: PromptRef (
            "Choose 1 of your Digimon just played or digivolved with the [Flame] or [CS] trait to activate 1 of its [Main] effects",
                "登場/進化した、特徴に「火炎型」/「CS」を持つ自分のデジモンから、【メイン】効果1つを発揮する1体を選ぶ",
                "從剛登場/進化且擁有「火焰型」或「CS」特徵的我方數碼寶貝中，選擇 1 隻發揮其 1 項【主要】效果",
                "从刚登场/进化且拥有“火炎型”或“CS”特征的我方数码宝贝中，选择 1 只发动其 1 个【主要】效果",
        ),
        ACTIVATE_GATE: PromptRef (
            "Suspend this Tamer to activate 1 of that Digimon's [Main] effects, then gain 1 memory if this effect activated an effect?",
                "このテイマーをレストさせることで、そのデジモンの【メイン】効果1つを発揮し、この効果で発揮したならメモリー+1する？",
                "使此馴獸師休息，發揮該數碼寶貝 1 項【主要】效果，若以此效果發揮，記憶體+1？",
                "将此驯兽师转换为休息状态，发动该数码宝贝的 1 个【主要】效果，若通过此效果发动，则内存值+1？",
        ),
    }
    bt22_093("BT22-093") {
        SUSPEND_GATE: PromptRef (
            "Suspend this Tamer to digivolve that Digimon into a Digimon card with the [CS] trait in your hand without paying the cost?",
                "このテイマーをレストさせることで、そのデジモンをコストを支払わず手札の特徴に[CS]を持つデジモンカードに進化させる？",
                "使此馴獸師休息，使該數碼寶貝不需耗費消耗值進化成手牌中擁有[CS]特徵的數碼寶貝卡？",
                "将此驯兽师转换为休息状态，不支付费用将该数码宝贝进化成手牌中拥有[CS]特征的数码宝贝卡牌？",
        ),
        DIGIVOLVE_PICK: PromptRef (
            "Choose 1 Digimon card with the [CS] trait in your hand for that Digimon to digivolve into",
                "そのデジモンの進化先となる、手札の特徴に[CS]を持つデジモンカードを1枚選ぶ",
                "選擇要讓該數碼寶貝進化成的、手牌中 1 張擁有[CS]特徵的數碼寶貝卡",
                "选择要让该数码宝贝进化成的、手牌中 1 张拥有[CS]特征的数码宝贝卡牌",
        ),
    }
    bt22_094("BT22-094") {
        ADD_PICK: PromptRef (
            "Choose 1 card with the [CS] trait to add to your hand",
                "手札に加える特徴に[CS]を持つカードを1枚選ぶ",
                "選擇 1 張擁有 [CS] 特徵的卡片加入手牌",
                "选择 1 张拥有 [CS] 特征的卡牌加入手牌",
        ),
        REDUCE_GATE: PromptRef (
            "Return this Tamer to the bottom of the deck to reduce the play cost of this Digimon or Tamer card with the [CS] trait by 2?",
                "このテイマーをデッキの下に戻し、この特徴に[CS]を持つデジモン/テイマーの登場コストを2減らす？",
                "將此馴獸師放回卡組下面，使此擁有「CS」特徵的數碼寶貝/馴獸師的登場消耗值減少 2？",
                "将此驯兽师放回到卡组最下方，使此拥有“CS”特征的数码宝贝/驯兽师的登场费用减少 2？",
        ),
    }
    bt22_095("BT22-095") {
        SUSPEND_GATE: PromptRef (
            "Suspend this Tamer to gain 1 memory, then ＜Draw 1＞ if you have 7 or fewer cards in hand?",
                "このテイマーをレストさせることで、メモリー+1し、その後、自分の手札が7枚以下なら≪1ドロー≫する？",
                "使此馴獸師休息，記憶體+1，之後若我方手牌在 7 張卡片以下，《1抽》？",
                "将此驯兽师转换为休息状态，并使内存值+1，此后若我方持有的手牌不多于 7 张，则《抽1张卡》？",
        ),
        PLACE_HOST_PICK: PromptRef (
            "Choose 1 of your [Mother Eater] to place this Tamer under as its bottom digivolution card",
                "このテイマーを進化元の下に置く、自分の「マザー・イーター」1体を選ぶ",
                "選擇我方 1 隻「母體・侵蝕者」，將此馴獸師放置在其進化元下面",
                "选择我方 1 只“侵食者母体”，将此驯兽师置于其进化源最下方",
        ),
    }
    bt22_096("BT22-096") {
        PLAY_GATE: PromptRef (
            "Play 1 [Sangomon] or [Yao Qinglan] from your hand or trash without paying the cost?",
                "自分の手札かトラッシュから[サンゴモン]か[姚青嵐]を1枚コストを支払わず登場させる？",
                "從我方手牌或廢卡區中，1 張「珊瑚獸」或「姚青嵐」不需耗費消耗值即可登場？",
                "从我方的手牌或废弃区中，不支付费用登场 1 张「珊瑚兽」或「姚青岚」？",
        ),
        DELAY_GATE: PromptRef (
            "Trash [Unique Emblem: Poseidia Lagoon] to digivolve 1 of your Digimon with [Aqua] or [Sea Animal] in any of its traits into a Digimon card with both the [Aquatic] and [LIBERATOR] traits in your hand with the digivolution cost reduced by 3?",
                "「ユニークエンブレム：海神の楽園」を破棄して、特徴に「水棲」を含む自分のデジモン1体を手札の特徴に「水棲型」と「リベレイター」を持つデジモンカードに支払う進化コスト-3で進化させる？",
                "廢除「專屬徽章：海神的樂園」，將我方 1 隻含有「水棲」特徵的數碼寶貝耗費進化消耗值-3進化成手牌中擁有「水棲型」和「界放者」特徵的數碼寶貝卡？",
                "丢弃“专属徽章:海神的乐园”，将我方 1 只特征中包含“水栖”的数码宝贝以需支付的进化费用-3进化成手牌中拥有“水栖型”和“界放者”特征的数码宝贝卡牌？",
        ),
        DELAY_TARGET: PromptRef (
            "Choose 1 Digimon card with both the [Aquatic] and [LIBERATOR] traits in your hand to digivolve into",
                "進化先となる、手札の特徴に[水棲型]と[リベレイター]を持つデジモンカードを1枚選ぶ",
                "選擇要進化成的、手牌中 1 張擁有[水棲型]和[界放者]特徵的數碼寶貝卡",
                "选择要进化成的、手牌中 1 张拥有[水栖型]和[界放者]特征的数码宝贝卡牌",
        ),
        DELAY_SOURCE: PromptRef (
            "Choose 1 of your Digimon with [Aqua] or [Sea Animal] in any of its traits to digivolve",
                "進化させる特徴に「水棲」を含む自分のデジモンを1体選ぶ",
                "選擇要進化的、你的含有「水棲」特徵的數碼寶貝 1 隻",
                "选择要进化的、你的特征中包含“水栖”的数码宝贝 1 只",
        ),
    }
    bt22_097("BT22-097") {
        DELAY_GATE: PromptRef (
            "Trash [Music of the Heart] to link 1 Digimon card with the [Appmon] trait from your hand to 1 of your Digimon without paying the cost?",
                "「心の音楽」を破棄して、手札の特徴に[アプモン]を持つデジモンカードを1枚自分のデジモン1体にコストを支払わずリンクする？",
                "廢除「心之音樂」，將我方手牌中1張擁有「APP獸」特徵的數碼寶貝卡不需耗費消耗值連線至我方1隻數碼寶貝？",
                "丢弃「心灵的音乐」，将我方手牌中1张拥有“应用兽”特征的数码宝贝卡牌不支付费用链接至我方1只数码宝贝？",
        ),
        DELAY_CARD: PromptRef (
            "Choose the Digimon card with the [Appmon] trait in your hand to link",
                "リンクする手札の特徴に[アプモン]を持つデジモンカードを選ぶ",
                "選擇要連線的手牌中擁有「APP獸」特徵的數碼寶貝卡",
                "选择要链接的手牌中拥有“应用兽”特征的数码宝贝卡牌",
        ),
        DELAY_HOST: PromptRef (
            "Choose 1 of your Digimon to link the card with",
                "リンクする自分のデジモンを1体選ぶ",
                "選擇要連線的我方數碼寶貝 1 隻",
                "选择要链接的我方数码宝贝 1 只",
        ),
    }
    bt22_098("BT22-098") {
        PLAY_GATE: PromptRef (
            "Play 1 [Shoemon] or [Arisa Kinosaki] from your hand or trash without paying the cost?",
                "自分の手札かトラッシュから、「シューモン」か「城之崎有紗」1枚をコストを支払わずに登場させる？",
                "從我方手牌或廢卡區中，不需耗費消耗值登場 1 張「鞋子獸」或「城之崎有紗」？",
                "从我方手牌或废弃区中，不支付费用登场 1 张“鞋鞋兽”或“城之崎有纱”？",
        ),
        DELAY_GATE: PromptRef (
            "Trash [Unique Emblem: Fable Waltz] to allow 1 of your Digimon with the [Puppet] trait to digivolve into a Digimon card with both the [Puppet] and [LIBERATOR] traits in your hand with the digivolution cost reduced by 3?",
                "「ユニークエンブレム：童話の舞踏」を破棄して、特徴に「パペット型」を持つ自分のデジモン1体を、手札の特徴に「パペット型」と「リベレイター」を持つデジモンカードに支払う進化コスト-3で進化できる？",
                "廢除「專屬徽章：童話圓舞曲」，使我方 1 隻擁有「玩偶型」特徵的數碼寶貝可以耗費進化消耗值-3進化成我方手牌中擁有「玩偶型」和「界放者」特徵的數碼寶貝卡？",
                "丢弃“专属徽章:童话舞蹈家”，使我方 1 只拥有“玩偶型”特征的数码宝贝可以以需支付的进化费用-3进化成我方手牌中拥有“玩偶型”和“界放者”特征的数码宝贝卡牌？",
        ),
        DELAY_TARGET: PromptRef (
            "Choose 1 Digimon card with both the [Puppet] and [LIBERATOR] traits from your hand to digivolve into",
                "手札から、進化先となる特徴に「パペット型」と「リベレイター」を持つデジモンカード1枚を選ぶ",
                "從我方手牌中，選擇要進化成的 1 張擁有「玩偶型」和「界放者」特徵的數碼寶貝卡",
                "从我方手牌中，选择要进化成的 1 张拥有“玩偶型”和“界放者”特征的数码宝贝卡牌",
        ),
        DELAY_SOURCE: PromptRef (
            "Choose 1 of your Digimon with the [Puppet] trait to digivolve",
                "進化させる、特徴に「パペット型」を持つ自分のデジモン1体を選ぶ",
                "選擇要進化的我方 1 隻擁有「玩偶型」特徵的數碼寶貝",
                "选择要进化的我方 1 只拥有“玩偶型”特征的数码宝贝",
        ),
    }
    bt22_099("BT22-099") {
        DELAY_GATE: PromptRef (
            "Trash [Kuremi Detective Agency] to gain 2 memory?",
                "「暮海探偵事務所」を破棄して、メモリー+2する？",
                "廢除「暮海偵探事務所」，記憶體+2？",
                "丢弃“暮海侦探事务所”，内存值+2？",
        ),
        ADD_PICK: PromptRef (
            "Choose 1 card with the [CS] trait to add to your hand",
                "手札に加える特徴に[CS]を持つカードを1枚選ぶ",
                "選擇 1 張擁有 [CS] 特徵的卡片加入手牌",
                "选择 1 张拥有 [CS] 特征的卡牌加入手牌",
        ),
    }
