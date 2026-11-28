    bt23_049("BT23-049") {
        TRASH_GATE: PromptRef (
            "Trash 1 card with the [Dragonkin], [Cyborg], [Device] or [CS] trait from your hand to draw 1 and gain 1 memory?",
                "自分の手札から特徴に[竜人型]/[サイボーグ型]/[デヴァイス]/[CS]を持つカードを1枚破棄して、1ドローしメモリー+1する？",
                "從手牌廢除1張擁有「龍人型」/「生化型」/「裝置」/「CS」特徵的卡片，抽 1 張卡並使記憶體 +1？",
                "从手牌丢弃1张拥有“龙人型”/“改造型”/“装置”/“CS”特征的卡牌，并《抽1张卡》，且内存值+1？",
        ),
        TRASH_PICK: PromptRef (
            "Choose the card with the [Dragonkin], [Cyborg], [Device] or [CS] trait to trash from your hand",
                "手札から破棄する特徴に[竜人型]/[サイボーグ型]/[デヴァイス]/[CS]を持つカードを選ぶ",
                "選擇要從手牌廢除的擁有「龍人型」/「生化型」/「裝置」/「CS」特徵的卡片",
                "选择要从手牌丢弃的拥有“龙人型”/“改造型”/“装置”/“CS”特征的卡牌",
        ),
    }
    bt23_050("BT23-050") {
        DEBUFF_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to get -2000 DP until their turn ends",
                "相手のターン終了まで、DP-2000する相手のデジモンを1体選ぶ",
                "選擇對方 1 隻數碼寶貝，在對方回合結束前 DP值-2000",
                "选择对方 1 只数码宝贝，直到对方的回合结束为止 DP-2000",
        ),
        DNA_SET_PROMPT: PromptRef (
            "Choose the [Shakkoumon] card in your hand to DNA digivolve into and 2 of your Digimon as its sources",
                "ジョグレス進化先の手札の「シャッコウモン」1枚と、素材にする自分のデジモン2体を選ぶ",
                "選擇我方手牌中要合體進化成的 1 張「古神獸」，以及作為素材的我方 2 隻數碼寶貝",
                "选择我方手牌中要合步进化成的 1 张“土偶兽”，以及作为素材的我方 2 只数码宝贝",
        ),
    }
    bt23_051("BT23-051") {
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with 4000 DP or less to delete",
                "消滅させるDP4000以下の相手のデジモンを1体選ぶ",
                "選擇要消滅的對方1隻DP值4000以下的數碼寶貝",
                "选择要消灭的对方1只DP不高于4000的数码宝贝",
        ),
    }
    bt23_052("BT23-052") {
        NO_ATTACK_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon that can't attack players until their turn ends",
                "相手のターン終了まで、プレイヤーにアタックできなくする相手のデジモンを1体選ぶ",
                "選擇對方 1 隻數碼寶貝，直到對方回合結束前無法攻擊玩家",
                "选择对方 1 只数码宝贝，直到对方的回合结束前无法攻击玩家",
        ),
    }
    bt23_053("BT23-053") {
        DIGIVOLVE_GATE: PromptRef (
            "Digivolve this Digimon into a Digimon card with [Cyberdramon] in its name or the [CS] trait in your hand with the digivolution cost reduced by 2?",
                "このデジモンを、手札の名称に「サイバードラモン」を含むか特徴に「CS」を持つデジモンカードに、支払う進化コスト-2で進化させる？",
                "使此數碼寶貝耗費進化消耗值-2進化成我方手牌中名稱包含「電子龍獸」或擁有「CS」特徵的數碼寶貝卡？",
                "将此数码宝贝以需支付的进化费用-2进化成我方手牌中名称中包含“电子龙兽”或拥有“CS”特征的数码宝贝卡牌？",
        ),
        DIGIVOLVE_PICK: PromptRef (
            "Choose 1 Digimon card with [Cyberdramon] in its name or the [CS] trait from your hand to digivolve into",
                "手札から、進化先となる名称に「サイバードラモン」を含むか特徴に「CS」を持つデジモンカード1枚を選ぶ",
                "從我方手牌中，選擇要進化成的 1 張名稱包含「電子龍獸」或擁有「CS」特徵的數碼寶貝卡",
                "从我方手牌中，选择要进化成的 1 张名称中包含“电子龙兽”或拥有“CS”特征的数码宝贝卡牌",
        ),
    }
    bt23_054("BT23-054") {
        PROTECT_PICK: PromptRef (
            "Choose 1 of your Digimon with the [Royal Knight] or [CS] trait to prevent your opponent's effects from returning it to hands or decks until their turn ends",
                "相手のターン終了まで相手の効果で手札/デッキに戻らなくする、特徴に「ロイヤルナイツ」/「CS」を持つ自分のデジモン1体を選ぶ",
                "選擇我方1隻擁有「皇家騎士」/「CS」特徵的數碼寶貝，在對方回合結束前，使其不會因對方的效果而放回手牌/卡組",
                "选择我方1只拥有“皇家骑士”/“CS”特征的数码宝贝，直到对方的回合结束为止，使其不会因对方的效果而放回到手牌/卡组",
        ),
    }
    bt23_055("BT23-055") {
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with a play cost of 5 or less to delete",
                "消滅させる登場コスト5以下の相手のデジモンを1体選ぶ",
                "選擇要消滅的 1 隻登場消耗值5以下的對方數碼寶貝",
                "选择要消灭的 1 只登场费用不高于5的对方数码宝贝",
        ),
        PREVENT_GATE: PromptRef (
            "Trash 1 of your Option cards in the battle area so this Digimon doesn't leave?",
                "バトルエリアの自分のオプションカード1枚を破棄して、このデジモンが離れないようにする？",
                "廢除 1 張我方戰鬥區的行動卡，使此數碼寶貝不離開戰鬥區域？",
                "丢弃 1 张我方战斗区的选项卡牌，使此数码宝贝不离开战斗区？",
        ),
        OPTION_PICK: PromptRef (
            "Choose 1 of your Option cards in the battle area to trash (cost)",
                "破棄するバトルエリアの自分のオプションカードを1枚選ぶ（コスト）",
                "選擇要廢除的 1 張我方戰鬥區的行動卡（費用）",
                "选择要丢弃的 1 张我方战斗区的选项卡牌（费用）",
        ),
    }
    bt23_056("BT23-056") {
        GRANT_TARGET: PromptRef (
            "Choose 1 of your opponent's Digimon to gain [Start of Your Main Phase] This Digimon attacks (until your opponent's turn ends)",
                "「【自分のメインフェイズ開始時】このデジモンでアタックする。」の効果を与える相手のデジモン1体を選ぶ（相手のターン終了まで）",
                "選擇對方 1 隻數碼寶貝，造成其「【我方主要階段開始時】使用此數碼寶貝進行攻擊。」的效果（在對方回合結束前）",
                "选择对方 1 只数码宝贝，给与其“【我方的主要阶段开始时】用此数码宝贝进行攻击。”效果（直到对方的回合结束为止）",
        ),
        DEDIGI_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to ＜De-Digivolve 1＞",
                "≪退化1≫させる相手のデジモンを1体選ぶ",
                "選擇要《退化1》的對方數碼寶貝 1 隻",
                "选择要《退化1》的对方数码宝贝 1 只",
        ),
    }
    bt23_057("BT23-057") {
        RETURN_GATE: PromptRef (
            "Return 3 cards with [Huckmon], [Sistermon] or [Jesmon] in their names from your trash to the top or bottom of the deck to reduce the play cost by 5?",
                "自分のトラッシュから名称に「ハックモン」/「シスタモン」/「ジエスモン」を含むカード3枚をデッキの上か下だけに戻すことで、支払う登場コスト-5？",
                "從我方廢卡區中將3張名稱包含「哈克獸」/「修女獸」/「傑斯獸」的卡片只放回卡組上面或下面，耗費登場消耗值-5？",
                "从我方的废弃区中，将3张名称中包含“哈克兽”/“修女兽”/“杰斯兽”的卡牌仅放回到卡组最上方或最下方，使需支付的登场费用-5？",
        ),
        RETURN_PICK: PromptRef (
            "Choose 3 cards with [Huckmon], [Sistermon] or [Jesmon] in their names from your trash to return to the top or bottom of the deck (cost)",
                "自分のトラッシュから、デッキの上か下だけに戻す、名称に「ハックモン」/「シスタモン」/「ジエスモン」を含むカード3枚を選ぶ（コスト）",
                "從我方廢卡區中選擇要只放回卡組上面或下面的3張名稱包含「哈克獸」/「修女獸」/「傑斯獸」的卡片（代價）",
                "从我方的废弃区中选择要仅放回到卡组最上方或最下方的3张名称中包含“哈克兽”/“修女兽”/“杰斯兽”的卡牌（费用）",
        ),
        TOP_OR_BOTTOM: PromptRef (
            "Return them to the top or the bottom of the deck?",
                "デッキの上に戻すか、下に戻すかを選ぶ",
                "選擇放回卡組上面還是下面",
                "选择放回到卡组最上方还是最下方",
        ),
        MODE_DECK_TOP: PromptRef (
            "Return them to the top of the deck",
                "デッキの上に戻す",
                "放回卡組上面",
                "放回到卡组最上方",
        ),
        MODE_DECK_BOTTOM: PromptRef (
            "Return them to the bottom of the deck",
                "デッキの下に戻す",
                "放回卡組下面",
                "放回到卡组最下方",
        ),
        TOKEN_GATE: PromptRef (
            "Play 1 [Hinukamuy] Token? (Digimon/White/6000 DP/＜Alliance＞＜Reboot＞＜Blocker＞)",
                "「ヒヌカムイ」トークン1体を登場させる？（デジモン・白・DP6000・≪連携≫≪再起動≫≪ブロッカー≫）",
                "登場 1 隻「火神威」指示物？（數碼寶貝・白・DP6000・《聯手》《再起動》《格擋》）",
                "登场 1 只「火神威」替代卡？（数码宝贝・白・DP6000・《联协》《重启》《阻挡者》）",
        ),
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to delete with play cost at most 6 + 3 for each of your other Digimon",
                "消滅させる、登場コストがこの効果の上限（6＋他の自分のデジモン1体ごとに3）以下の相手のデジモン1体を選ぶ",
                "選擇要消滅的對方1隻登場消耗值不超過6加上我方每隻其他數碼寶貝×3的數碼寶貝",
                "选择要消灭的对方1只登场费用不高于6加上我方每只其它数码宝贝×3的数码宝贝",
        ),
    }
    bt23_058("BT23-058") {
        SUSPEND_GATE: PromptRef (
            "Suspend this Digimon so 1 of those leaving Digimon or Tamers doesn't leave the battle area?",
                "このデジモンをレストさせて、離れようとしている自分のデジモン/テイマー1体がバトルエリアを離れないようにする？",
                "使此數碼寶貝休息，使其中即將離開的我方1隻數碼寶貝或馴獸師不離開戰鬥區？",
                "将此数码宝贝转换为休息状态，使其中将要离开的我方1只数码宝贝或驯兽师不离开战斗区？",
        ),
    }
    bt23_059("BT23-059") {
        COST_GATE: PromptRef (
            "Trash 1 Option card in the battle area to delete 1 of your opponent's lowest-play-cost Digimon?",
                "バトルエリアのオプションカード1枚を破棄して、登場コストが最も低い相手のデジモンを1体消滅させる？",
                "廢除 1 張戰鬥區的行動卡，消滅對方 1 隻登場消耗值最低的數碼寶貝？",
                "丢弃 1 张战斗区中的选项卡牌，消灭 1 只登场费用最低的对方数码宝贝？",
        ),
        COST_PICK: PromptRef (
            "Choose 1 Option card in the battle area to trash (cost, either side)",
                "破棄するバトルエリアのオプションカードを1枚選ぶ（コスト・どちらの側でも可）",
                "選擇要廢除的 1 張戰鬥區行動卡（作為代價，任一方皆可）",
                "选择要丢弃的 1 张战斗区选项卡牌（作为代价，任一方皆可）",
        ),
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's lowest-play-cost Digimon to delete",
                "消滅させる、登場コストが最も低い相手のデジモン1体を選ぶ",
                "選擇要消滅的對方 1 隻登場消耗值最低的數碼寶貝",
                "选择要消灭的 1 只对方登场费用最低的数码宝贝",
        ),
    }
    bt23_060("BT23-060") {
        DEDIGI_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to ＜De-Digivolve 1＞",
                "≪退化1≫させる相手のデジモンを1体選ぶ",
                "選擇要《退化1》的對方數碼寶貝 1 隻",
                "选择要《退化1》的对方数码宝贝 1 只",
        ),
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with 8000 DP or less to delete",
                "消滅させるDP8000以下の相手のデジモンを1体選ぶ",
                "選擇要消滅的對方1隻DP值8000以下的數碼寶貝",
                "选择要消灭的 1 只 DP 不高于 8000 的对方数码宝贝",
        ),
        SEC_PICK: PromptRef (
            "Choose 1 face-up Digimon card with the [Zaxon] trait in your security stack to activate 1 of its [On Play] effects as an effect of this Digimon",
                "自分のセキュリティから、【登場時】効果1つをこのデジモンの効果として発揮する、特徴に「ザクソン」を持つ表向きのデジモンカード1枚を選ぶ",
                "從我方安全區中選擇1張擁有「ZAXON」特徵、正面朝上的數碼寶貝卡，將其中1項【登場時】效果作為此數碼寶貝的效果發揮",
                "从我方安防区中选择1张拥有“Zaxon”特征且正面朝上的数码宝贝卡牌，将其1个【登场时】效果作为此数码宝贝的效果发动",
        ),
    }
    bt23_061("BT23-061") {
        BLOCKER_PICK: PromptRef (
            "Choose 1 of your [Ghost] trait Digimon to gain ＜Blocker＞ until your opponent's turn ends",
                "相手のターン終了まで≪ブロッカー≫を得る、特徴に[ゴースト型]を持つ自分のデジモンを1体選ぶ",
                "選擇 1 隻我方擁有「幽靈型」特徵的數碼寶貝，直到對方回合結束獲得《格擋》",
                "选择 1 只我方拥有“幽灵型”特征的数码宝贝，直到对方的回合结束获得《阻挡者》",
        ),
    }
    bt23_062("BT23-062") {
        TRASH_GATE: PromptRef (
            "Trash 1 card with the [Undead], [Dark Animal] or [CS] trait from your hand to gain 1 memory?",
                "自分の手札から、特徴に「アンデッド型」/「魔獣型」/「CS」を持つカード1枚を破棄することで、メモリー+1する？",
                "從我方手牌中，廢除 1 張擁有「不死型」/「魔獸型」/「CS」特徵的卡片，記憶體+1？",
                "从我方手牌中，丢弃 1 张拥有“不死型”/“魔兽型”/“CS”特征的卡牌，并使内存值+1？",
        ),
        TRASH_PICK: PromptRef (
            "Choose 1 card with the [Undead], [Dark Animal] or [CS] trait from your hand to trash",
                "自分の手札から、破棄する特徴に「アンデッド型」/「魔獣型」/「CS」を持つカード1枚を選ぶ",
                "從我方手牌中，選擇要廢除的 1 張擁有「不死型」/「魔獸型」/「CS」特徵的卡片",
                "从我方手牌中，选择要丢弃的 1 张拥有“不死型”/“魔兽型”/“CS”特征的卡牌",
        ),
        DIGIVOLVE_GATE: PromptRef (
            "Digivolve 1 of your Digimon into a Digimon card with the [Undead] or [Dark Animal] trait in your trash for the digivolution cost?",
                "自分のデジモン1体を、トラッシュの特徴に「アンデッド型」/「魔獣型」を持つデジモンカードに進化コストを支払って進化させる？",
                "耗費進化消耗值，將我方 1 隻數碼寶貝進化成我方廢卡區中擁有「不死型」或「魔獸型」特徵的數碼寶貝卡？",
                "支付进化费用，将我方 1 只数码宝贝进化成我方废弃区中拥有“不死型”或“魔兽型”特征的数码宝贝卡牌？",
        ),
        DIGIVOLVE_TARGET: PromptRef (
            "Choose 1 Digimon card with the [Undead] or [Dark Animal] trait from your trash to digivolve into",
                "トラッシュから、進化先となる特徴に「アンデッド型」/「魔獣型」を持つデジモンカード1枚を選ぶ",
                "從我方廢卡區中，選擇要進化成的 1 張擁有「不死型」或「魔獸型」特徵的數碼寶貝卡",
                "从我方废弃区中，选择要进化成的 1 张拥有“不死型”或“魔兽型”特征的数码宝贝卡牌",
        ),
        DIGIVOLVE_SOURCE: PromptRef (
            "Choose 1 of your Digimon to digivolve",
                "進化させる自分のデジモンを1体選ぶ",
                "選擇要進化的我方 1 隻數碼寶貝",
                "选择要进化的我方 1 只数码宝贝",
        ),
    }
    bt23_063("BT23-063") {
        SELF_DIGIVOLVE_GATE: PromptRef (
            "Digivolve this Digimon into a Digimon card with the [Undead] or [CS] trait in your trash for the digivolution cost?",
                "このデジモンを、トラッシュの特徴に「アンデッド型」/「CS」を持つデジモンカードに進化コストを支払って進化させる？",
                "耗費進化消耗值，使此數碼寶貝進化成我方廢卡區中擁有「不死型」/「CS」特徵的數碼寶貝卡？",
                "支付进化费用，使此数码宝贝进化成我方废弃区中拥有“不死型”/“CS”特征的数码宝贝卡牌？",
        ),
        SELF_DIGIVOLVE_TARGET: PromptRef (
            "Choose the Digimon card with the [Undead] or [CS] trait in your trash to digivolve into",
                "進化先となるトラッシュの特徴に「アンデッド型」/「CS」を持つデジモンカードを選ぶ",
                "選擇要進化成的我方廢卡區中擁有「不死型」/「CS」特徵的數碼寶貝卡",
                "选择要进化成的我方废弃区中拥有“不死型”/“CS”特征的数码宝贝卡牌",
        ),
        INH_DIGIVOLVE_GATE: PromptRef (
            "Digivolve 1 of your Digimon into a Digimon card with the [Undead] or [Dark Animal] trait in your trash for the digivolution cost?",
                "自分のデジモン1体を、トラッシュの特徴に「アンデッド型」/「魔獣型」を持つデジモンカードに進化コストを支払って進化させる？",
                "耗費進化消耗值，使我方1隻數碼寶貝進化成我方廢卡區中擁有「不死型」/「魔獸型」特徵的數碼寶貝卡？",
                "支付进化费用，使我方1只数码宝贝进化成我方废弃区中拥有“不死型”/“魔兽型”特征的数码宝贝卡牌？",
        ),
        INH_DIGIVOLVE_TARGET: PromptRef (
            "Choose the Digimon card with the [Undead] or [Dark Animal] trait in your trash to digivolve into",
                "進化先となるトラッシュの特徴に「アンデッド型」/「魔獣型」を持つデジモンカードを選ぶ",
                "選擇要進化成的我方廢卡區中擁有「不死型」/「魔獸型」特徵的數碼寶貝卡",
                "选择要进化成的我方废弃区中拥有“不死型”/“魔兽型”特征的数码宝贝卡牌",
        ),
        INH_DIGIVOLVE_SOURCE: PromptRef (
            "Choose 1 of your Digimon to digivolve",
                "進化させる自分のデジモンを1体選ぶ",
                "選擇要進化的我方1隻數碼寶貝",
                "选择要进化的我方1只数码宝贝",
        ),
    }
    bt23_064("BT23-064") {
        DELETE_GATE: PromptRef (
            "Delete 1 of your Digimon to delete 1 of your opponent's level 4 or lower Digimon?",
                "自分のデジモン1体を消滅させて、Lv.4以下の相手のデジモン1体を消滅させる？",
                "消滅我方 1 隻數碼寶貝，以消滅 1 隻對方Lv.4 以下的數碼寶貝？",
                "消灭我方 1 只数码宝贝，以消灭 1 只对方等级不高于Lv.4的数码宝贝？",
        ),
        OWN_PICK: PromptRef (
            "Choose 1 of your Digimon to delete (the cost)",
                "消滅させる自分のデジモンを1体選ぶ（コスト）",
                "選擇要消滅的我方 1 隻數碼寶貝（費用）",
                "选择要消灭的我方 1 只数码宝贝（费用）",
        ),
        OPP_PICK: PromptRef (
            "Choose 1 of your opponent's level 4 or lower Digimon to delete",
                "消滅させるLv.4以下の相手のデジモンを1体選ぶ",
                "選擇要消滅的 1 隻對方Lv.4 以下的數碼寶貝",
                "选择要消灭的 1 只对方等级不高于Lv.4的数码宝贝",
        ),
    }
    bt23_065("BT23-065") {
        PLACE_GATE: PromptRef (
            "Place 1 [Bakemon] from your trash as 1 of your [Ghostmon]'s bottom digivolution card to digivolve that Digimon into this card for a digivolution cost of 3, ignoring digivolution requirements?",
                "自分のトラッシュから、「バケモン」1枚を自分の「ゴースモン」の進化元の下に置くことで、そのデジモンをこのカードに進化条件を無視して進化コスト3で進化させる？",
                "從我方廢卡區中，將 1 張「猛鬼獸」放置在我方「幽靈獸」的進化元下面，使該數碼寶貝無視進化條件耗費進化消耗值 3 進化成這張卡片？",
                "从我方废弃区中，将 1 张“鬼怪兽”置于我方“幽灵兽”的进化源最下方，使该数码宝贝无视进化条件支付 3 费用进化成此卡牌？",
        ),
        HOST_PICK: PromptRef (
            "Choose 1 of your [Ghostmon] to place [Bakemon] under as its bottom digivolution card and digivolve into this card",
                "「バケモン」を進化元の下に置き、このカードに進化させる自分の「ゴースモン」1体を選ぶ",
                "選擇我方 1 隻「幽靈獸」，將「猛鬼獸」放置在其進化元下面，並進化成這張卡片",
                "选择我方 1 只“幽灵兽”，将“鬼怪兽”置于其进化源最下方，并进化成此卡牌",
        ),
        BAKEMON_PICK: PromptRef (
            "Choose 1 [Bakemon] from your trash to place as the bottom digivolution card",
                "自分のトラッシュから、進化元の下に置く「バケモン」1枚を選ぶ",
                "從我方廢卡區中，選擇要放置在進化元下面的 1 張「猛鬼獸」",
                "从我方废弃区中，选择要置于进化源最下方的 1 张“鬼怪兽”",
        ),
        PLAY_GATE: PromptRef (
            "Play 1 level 4 or lower Digimon card with the [Ghost] trait from your trash without paying the cost?",
                "自分のトラッシュから、特徴に「ゴースト型」を持つLv.4以下のデジモンカード1枚をコストを支払わずに登場させる？",
                "從我方廢卡區中，不需耗費消耗值登場 1 張擁有「幽靈型」特徵 Lv.4 以下的數碼寶貝卡？",
                "从我方废弃区中，不支付费用登场 1 张拥有“幽灵型”特征且等级不高于Lv.4的数码宝贝卡牌？",
        ),
    }
    bt23_066("BT23-066") {
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's level 4 or lower Digimon to delete",
                "消滅させるLv.4以下の相手のデジモンを1体選ぶ",
                "選擇要消滅的對方1隻Lv.4以下的數碼寶貝",
                "选择要消灭的对方1只等级不高于Lv.4的数码宝贝",
        ),
        RESCUE_GATE: PromptRef (
            "Delete this Digimon to prevent your other Digimon from leaving the battle area?",
                "このデジモンを消滅させて、他の自分のデジモンをバトルエリアから離れさせない？",
                "消滅此數碼寶貝，使我方其他即將離開戰鬥區的數碼寶貝不會離開？",
                "消灭此数码宝贝，使我方其它将要离开战斗区的数码宝贝不会离开？",
        ),
    }
    bt23_067("BT23-067") {
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's level 4 or lower Digimon to delete",
                "消滅させるLv.4以下の相手のデジモンを1体選ぶ",
                "選擇要消滅的 1 隻對方Lv.4 以下的數碼寶貝",
                "选择要消灭的 1 只对方等级不高于Lv.4的数码宝贝",
        ),
    }
    bt23_068("BT23-068") {
        DIGIVOLVE_GATE: PromptRef (
            "Digivolve 1 of your Digimon into a level 6 or lower Digimon card with the [Undead] or [Dark Animal] trait in your trash without paying the cost?",
                "自分のデジモン1体を、トラッシュの特徴に「アンデッド型」/「魔獣型」を持つLv.6以下のデジモンカードにコストを支払わずに進化させる？",
                "將我方 1 隻數碼寶貝不需耗費消耗值進化成我方廢卡區中擁有「不死型」或「魔獸型」特徵 Lv.6 以下的數碼寶貝卡？",
                "不支付费用将我方 1 只数码宝贝进化成我方废弃区中拥有“不死型”或“魔兽型”特征且等级不高于Lv.6的数码宝贝卡牌？",
        ),
        DIGIVOLVE_TARGET: PromptRef (
            "Choose 1 level 6 or lower Digimon card with the [Undead] or [Dark Animal] trait from your trash to digivolve into",
                "トラッシュから、進化先となる特徴に「アンデッド型」/「魔獣型」を持つLv.6以下のデジモンカード1枚を選ぶ",
                "從我方廢卡區中，選擇要進化成的 1 張擁有「不死型」或「魔獸型」特徵 Lv.6 以下的數碼寶貝卡",
                "从我方废弃区中，选择要进化成的 1 张拥有“不死型”或“魔兽型”特征且等级不高于Lv.6的数码宝贝卡牌",
        ),
        DIGIVOLVE_SOURCE: PromptRef (
            "Choose 1 of your Digimon to digivolve",
                "進化させる自分のデジモンを1体選ぶ",
                "選擇要進化的我方 1 隻數碼寶貝",
                "选择要进化的我方 1 只数码宝贝",
        ),
        PLAY_GATE: PromptRef (
            "Play 1 level 4 or lower purple Digimon card from your trash without paying the cost?",
                "自分のトラッシュから、紫のLv.4以下のデジモンカード1枚をコストを支払わずに登場させる？",
                "從我方廢卡區中，不需耗費消耗值登場 1 張紫色 Lv.4 以下的數碼寶貝卡？",
                "从我方废弃区中，不支付费用登场 1 张等级不高于Lv.4的紫色数码宝贝卡牌？",
        ),
    }
    bt23_069("BT23-069") {
        SELF_DELETE_GATE: PromptRef (
            "Delete this Digimon to delete 1 of your opponent's level 6 or lower Digimon? If this effect doesn't delete your opponent's Digimon, you may end that attack.",
                "このデジモンを消滅させて、Lv.6以下の相手のデジモン1体を消滅させる？この効果で相手のデジモンが消滅しなかったなら、そのアタックを終了できる。",
                "消滅此數碼寶貝，並消滅對方1隻Lv.6以下的數碼寶貝？若以此效果沒有消滅對方的數碼寶貝，可以結束該攻擊。",
                "消灭此数码宝贝，并消灭对方1只等级不高于Lv.6的数码宝贝？若通过此效果没有消灭对方的数码宝贝，则可以结束该次攻击。",
        ),
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's level 6 or lower Digimon to delete",
                "消滅させるLv.6以下の相手のデジモンを1体選ぶ",
                "選擇要消滅的對方1隻Lv.6以下的數碼寶貝",
                "选择要消灭的对方1只等级不高于Lv.6的数码宝贝",
        ),
        END_ATTACK_GATE: PromptRef (
            "This effect didn't delete an opponent's Digimon — end that attack?",
                "この効果で相手のデジモンが消滅しなかった——そのアタックを終了する？",
                "此效果沒有消滅對方的數碼寶貝，結束該攻擊？",
                "此效果没有消灭对方的数码宝贝，结束该次攻击？",
        ),
        PLAY_GATE: PromptRef (
            "Play 1 level 5 or lower Digimon card with the [Ghost] trait from your trash without paying the cost?",
                "自分のトラッシュから、特徴に「ゴースト型」を持つLv.5以下のデジモンカード1枚をコストを支払わずに登場させる？",
                "從我方廢卡區中將1張擁有「幽靈型」特徵、Lv.5以下的數碼寶貝卡不需耗費消耗值登場？",
                "从我方的废弃区中不支付费用登场1张拥有“幽灵型”特征且等级不高于Lv.5的数码宝贝卡牌？",
        ),
    }
    bt23_070("BT23-070") {
        SLEEP_GATE: PromptRef (
            "Digivolve this Digimon into [Belphemon: Sleep Mode] in your trash, ignoring digivolution requirements and without paying the cost?",
                "このデジモンを、トラッシュの「ベルフェモン：スリープモード」に進化条件を無視してコストを支払わずに進化させる？",
                "無視進化條件且不需耗費消耗值，使此數碼寶貝進化成廢卡區的「貝爾菲獸：睡眠型態」？",
                "无视进化条件且不支付费用，使此数码宝贝进化成废弃区的“贝尔菲兽：沉睡形态”？",
        ),
        SLEEP_PICK: PromptRef (
            "Choose the [Belphemon: Sleep Mode] in your trash to digivolve into",
                "進化先となるトラッシュの「ベルフェモン：スリープモード」を選ぶ",
                "選擇要進化成的廢卡區「貝爾菲獸：睡眠型態」",
                "选择要进化成的废弃区“贝尔菲兽：沉睡形态”",
        ),
    }
    bt23_071("BT23-071") {
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with the highest level to delete",
                "消滅させる最もLv.の高い相手のデジモンを1体選ぶ",
                "選擇要消滅的對方 1 隻 Lv. 最高的數碼寶貝",
                "选择要消灭的对方 1 只 Lv.数值最高的数码宝贝",
        ),
        PLAY_GATE: PromptRef (
            "Play 1 level 6 or lower [Ghost] trait Digimon card from your trash without paying the cost?",
                "自分のトラッシュから、特徴に「ゴースト型」を持つLv.6以下のデジモンカード1枚をコストを支払わずに登場させる？",
                "從我方廢卡區中，不需耗費消耗值登場 1 張擁有「幽靈型」特徵 Lv.6 以下的數碼寶貝卡？",
                "从我方废弃区中，不支付费用登场 1 张拥有“幽灵型”特征且等级不高于Lv.6的数码宝贝卡牌？",
        ),
    }
    bt23_072("BT23-072") {
        PLAYED_RUSH_PICK: PromptRef (
            "Choose 1 of the played Digimon to gain ＜Rush＞, ＜Raid＞, ＜Reboot＞ and ＜Blocker＞ until your opponent's turn ends",
                "相手のターン終了まで≪速攻≫≪突進≫≪再起動≫≪ブロッカー≫を得る、登場したデジモン1体を選ぶ",
                "選擇1隻登場的數碼寶貝，在對方回合結束前獲得《速攻》《突進》《再起動》《格擋》",
                "选择其中1只登场的数码宝贝，直到对方的回合结束为止获得《速攻》《突进》《重启》和《阻挡者》效果",
        ),
        HAND_MAIN_GATE: PromptRef (
            "Pay 3 cost and place this card as the bottom digivolution card of your breeding [King Drasil_7D6]/[Mother Eater] to ＜Draw 1＞?",
                "3コスト支払い、このカードを育成エリアの自分の「イグドラシル_7D6」/「マザー・イーター」の進化元の下に置いて、≪1ドロー≫する？",
                "耗費消耗值3，將這張卡片放置在我方育成區「世界樹＿7D6」/「母體・侵蝕者」的進化元下面，進行《1抽》？",
                "支付3费用并将此卡牌置于我方养成区中的“世界树_7D6”/“侵食者母体”的进化源最下方，进行《抽1张卡》？",
        ),
        HOST_PICK: PromptRef (
            "Choose your [King Drasil_7D6] or [Mother Eater] in the breeding area to place this card as its bottom digivolution card",
                "このカードを進化元の下に置く、育成エリアの自分の「イグドラシル_7D6」/「マザー・イーター」を選ぶ",
                "選擇要將這張卡片放置在其進化元下面的我方育成區「世界樹＿7D6」/「母體・侵蝕者」",
                "选择要将此卡牌置于其进化源最下方的我方养成区中的“世界树_7D6”/“侵食者母体”",
        ),
        SUSPEND_GATE: PromptRef (
            "Suspend this Digimon so 1 of the played Digimon gains ＜Rush＞, ＜Raid＞, ＜Reboot＞ and ＜Blocker＞ until your opponent's turn ends?",
                "このデジモンをレストさせ、登場したデジモン1体に相手のターン終了まで≪速攻≫≪突進≫≪再起動≫≪ブロッカー≫を与える？",
                "使此數碼寶貝休息，在對方回合結束前，使1隻登場的數碼寶貝獲得《速攻》《突進》《再起動》《格擋》？",
                "将此数码宝贝转换为休息状态，直到对方的回合结束为止，使其中1只登场的数码宝贝获得《速攻》《突进》《重启》和《阻挡者》效果？",
        ),
        PLAY_GATE: PromptRef (
            "If this Digimon has 6 or more digivolution cards, play 1 Digimon card with [King Drasil] in its name from its digivolution cards without paying the cost?",
                "このデジモンの進化元が6枚以上なら、このデジモンの進化元から名称に「イグドラシル」を含むデジモンカード1枚をコストを支払わずに登場させる？",
                "若此數碼寶貝的進化元卡有6張以上，從此數碼寶貝的進化元中將1張名稱包含「世界樹」的數碼寶貝卡不需耗費消耗值登場？",
                "若此数码宝贝持有6张或更多进化源，从此数码宝贝的进化源中不支付费用登场1张名称中包含“世界树”的数码宝贝卡牌？",
        ),
        PLAY_PICK: PromptRef (
            "Choose the Digimon card with [King Drasil] in its name to play from this Digimon's digivolution cards",
                "このデジモンの進化元から、登場させる名称に「イグドラシル」を含むデジモンカード1枚を選ぶ",
                "從此數碼寶貝的進化元中選擇要登場的1張名稱包含「世界樹」的數碼寶貝卡",
                "从此数码宝贝的进化源中选择要登场的1张名称中包含“世界树”的数码宝贝卡牌",
        ),
    }
    bt23_073("BT23-073") {
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's level 3 Digimon to delete",
                "消滅させるLv.3の相手のデジモンを1体選ぶ",
                "選擇要消滅的 1 隻 Lv.3 對方數碼寶貝",
                "选择要消灭的 1 只 Lv.3 对方数码宝贝",
        ),
        PREVENT_GATE: PromptRef (
            "Delete this Digimon or place it as your breeding [Mother Eater]'s bottom digivolution card so 1 of your other leaving Digimon with the [Eater] or [Hudie] trait doesn't leave the battle area?",
                "このデジモンを消滅させるか育成エリアの自分の「マザー・イーター」の進化元の下に置いて、離れようとしている特徴に[イーター]か[フーディエ]を持つ他の自分のデジモン1体がバトルエリアを離れないようにする？",
                "消滅此數碼寶貝或將其置於我方育成區「母體・侵蝕者」的進化元最下面，使其中即將離開、我方其他擁有「侵蝕者」或「蝴蝶」特徵的1隻數碼寶貝不離開戰鬥區？",
                "消灭此数码宝贝或将其置于我方养成区“侵食者母体”的进化源最下方，使其中将要离开、我方其它拥有“侵食者”或“Hudie”特征的1只数码宝贝不离开战斗区？",
        ),
        MODE_PROMPT: PromptRef (
            "Choose how to pay: delete this Digimon, or place it as the bottom digivolution card of your [Mother Eater] in the breeding area",
                "コストを選ぶ：このデジモンを消滅させる／育成エリアの自分の「マザー・イーター」の進化元の下に置く",
                "選擇支付方式：消滅此數碼寶貝，或將其置於我方育成區「母體・侵蝕者」的進化元最下面",
                "选择支付方式：消灭此数码宝贝，或将其置于我方养成区“侵食者母体”的进化源最下方",
        ),
        MODE_DELETE_SELF: PromptRef (
            "Delete this Digimon",
                "このデジモンを消滅させる",
                "消滅此數碼寶貝",
                "消灭此数码宝贝",
        ),
        MODE_PLACE_UNDER: PromptRef (
            "Place it as the bottom digivolution card of your [Mother Eater] in the breeding area",
                "育成エリアの自分の「マザー・イーター」の進化元の下に置く",
                "將其置於我方育成區「母體・侵蝕者」的進化元最下面",
                "将此数码宝贝置于我方养成区“侵食者母体”的进化源最下方",
        ),
        REDUCE_GATE: PromptRef (
            "Reduce the play cost of this Digimon card with the [Eater] trait by 1?",
                "この特徴に[イーター]を持つデジモンカードの登場コストを1減らす？",
                "將此擁有「侵蝕者」特徵的數碼寶貝的登場消耗值減少 1？",
                "将此拥有“侵食者”特征的数码宝贝的登场费用减少 1？",
        ),
    }
    bt23_074("BT23-074") {
        PLAY_PICK: PromptRef (
            "Choose 1 Digimon card with the [Eater] trait from your hand to play without paying the cost (total play cost up to 6; choose nothing to stop)",
                "自分の手札から、コストを支払わずに登場させる特徴に「イーター」を持つデジモンカード1枚を選ぶ（登場コスト合計6まで／選ばず終了できる）",
                "選擇要不需耗費消耗值登場的我方手牌中擁有「侵蝕者」特徵的數碼寶貝卡（登場消耗值合計 6 以內；不選即結束）",
                "选择要不支付费用登场的我方手牌中拥有“侵食者”特征的数码宝贝卡牌（登场费用合计最多为 6；不选即结束）",
        ),
    }
    bt23_075("BT23-075") {
        RETURN_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon or Tamers to return to the bottom of the deck with play cost at most 6 + the number of digivolution cards of your [Mother Eater] in the breeding area",
                "登場コストが6＋育成エリアの自分の「マザー・イーター」の進化元枚数以下の相手のデジモン/テイマー1体を選び、デッキの下に戻す",
                "選擇對方1隻登場消耗值不超過6加上我方育成區「母體・侵蝕者」的進化元卡張數的數碼寶貝/馴獸師，放回卡組下面",
                "选择对方1只登场费用不高于6加上我方养成区中的“侵食者母体”的进化源张数的数码宝贝/驯兽师，放回到其卡组最下方",
        ),
        PLAY_GATE: PromptRef (
            "Play 1 [Eater] trait Digimon card from your hand without paying the cost?",
                "自分の手札から特徴に「イーター」を持つデジモンカード1枚をコストを支払わずに登場させる？",
                "從我方手牌中將1張擁有「侵蝕者」特徵的數碼寶貝卡不需耗費消耗值登場？",
                "从我方的手牌中不支付费用登场1张拥有“侵食者”特征的数码宝贝卡牌？",
        ),
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's lowest play cost Digimon to delete",
                "消滅させる、最も登場コストの低い相手のデジモンを1体選ぶ",
                "選擇要消滅的對方1隻登場消耗值最低的數碼寶貝",
                "选择要消灭的 1 只登场费用最低的对方数码宝贝",
        ),
    }
    bt23_076("BT23-076") {
        DIGIVOLVE_GATE: PromptRef (
            "Digivolve 1 of your other Digimon into a Digimon card with [Huckmon] in its name or the [Royal Knight] or [CS] trait in the hand or trash (digivolution cost reduced by 1)?",
                "他の自分のデジモン1体を、手札かトラッシュの名称に「ハックモン」を含むか特徴に「ロイヤルナイツ」/「CS」を持つデジモンカードに進化コスト-1で進化させる？",
                "使 1 隻我方其他數碼寶貝以減少1的進化消耗值，進化成手牌或廢卡區中名稱包含「哈克獸」或擁有「皇家騎士」/「CS」特徵的數碼寶貝卡？",
                "使 1 只我方其它数码宝贝以减少1的进化费用，进化成手牌或废弃区中名称中包含“哈克兽”或拥有“皇家骑士”/“CS”特征的数码宝贝卡牌？",
        ),
        DIGIVOLVER_PICK: PromptRef (
            "Choose 1 of your other Digimon to digivolve",
                "進化させる他の自分のデジモンを1体選ぶ",
                "選擇要進化的 1 隻我方其他數碼寶貝",
                "选择要进化的 1 只我方其它数码宝贝",
        ),
        INTO_PICK: PromptRef (
            "Choose the Digimon card in your hand or trash to digivolve into (cost reduced by 1)",
                "進化先となる手札かトラッシュのデジモンカードを選ぶ（進化コスト-1）",
                "選擇要進化成的手牌或廢卡區數碼寶貝卡（進化消耗值減少1）",
                "选择要进化成的手牌或废弃区数码宝贝卡牌（进化费用减少1）",
        ),
    }
    bt23_077("BT23-077") {
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with a play cost of 4 or less to delete",
                "消滅させる登場コスト4以下の相手のデジモンを1体選ぶ",
                "選擇要消滅的對方 1 隻登場消耗值 4 以下的數碼寶貝",
                "选择要消灭的对方 1 只登场费用不高于 4 的数码宝贝",
        ),
        DEDIGIVOLVE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to ＜De-Digivolve 1＞",
                "≪退化1≫させる相手のデジモンを1体選ぶ",
                "選擇要《退化1》的 1 隻對方數碼寶貝",
                "选择要《退化1》的 1 只对方数码宝贝",
        ),
    }
    bt23_078("BT23-078") {
        RETURN_GATE: PromptRef (
            "Return this Tamer to the hand so 1 of your Digimon gets +3000 DP for the turn (then 1 of your Digimon may attack)?",
                "このテイマーを手札に戻し、ターン終了まで自分のデジモン1体をDP+3000する（その後、自分のデジモン1体でアタックできる）？",
                "將此馴獸師放回手牌，使我方1隻數碼寶貝在這個回合結束前DP值+3000（之後可以使用我方1隻數碼寶貝進行攻擊）？",
                "将此驯兽师放回到手牌中，使我方1只数码宝贝直到本回合结束为止DP+3000（此后可以用我方的1只数码宝贝进行攻击）？",
        ),
        DP_PICK: PromptRef (
            "Choose 1 of your Digimon to get +3000 DP for the turn",
                "ターン終了まで、DP+3000する自分のデジモンを1体選ぶ",
                "選擇我方1隻數碼寶貝，在這個回合結束前使其DP值+3000",
                "选择我方1只数码宝贝，直到本回合结束为止使其DP+3000",
        ),
        ATTACKER_PICK: PromptRef (
            "Choose 1 of your Digimon to attack with",
                "アタックする自分のデジモンを1体選ぶ",
                "選擇要進行攻擊的我方1隻數碼寶貝",
                "选择要进行攻击的我方1只数码宝贝",
        ),
    }
    bt23_079("BT23-079") {
        SUSPEND_GATE: PromptRef (
            "Suspend this Tamer to give the linked Digimon +3000 DP until your opponent's turn ends (then you may app fuse)?",
                "このテイマーをレストさせることで、相手のターン終了まで、リンクしたデジモンをDP+3000する（その後アプ合体してもよい）？",
                "使此馴獸師休息，使剛連線的數碼寶貝在對方回合結束前DP值+3000（之後可進行APP合體）？",
                "将此驯兽师转换为休息状态，使刚链接的数码宝贝直到对方的回合结束为止DP+3000（之后可进行应用合体）？",
        ),
        FUSE_PICK: PromptRef (
            "Choose the App Fusion Digimon card in your hand to fuse into",
                "アプ合体先の、手札のアプ合体デジモンカードを選ぶ",
                "選擇要APP合體成的、手牌中的APP合體數碼寶貝卡",
                "选择要应用合体成的、手牌中的应用合体数码宝贝卡牌",
        ),
    }
    bt23_080("BT23-080") {
        PREVENT_GATE: PromptRef (
            "Return this Tamer to the bottom of the deck to place 1 of your Digimon with the [CS] trait that would be deleted as your top security card?",
                "このテイマーをデッキの下に戻すことで、消滅する特徴に「CS」を持つ自分のデジモンのうち1体を自分のセキュリティの上に置く？",
                "將此馴獸師放回卡組下面，將即將消滅的我方擁有「CS」特徵的數碼寶貝其中 1 隻放置在我方安全區上面？",
                "将此驯兽师放回到卡组最下方，将即将被消灭的我方拥有“CS”特征的数码宝贝其中 1 只置于我方安防区最上方？",
        ),
        PICK: PromptRef (
            "Choose 1 of those Digimon with the [CS] trait to place as your top security card",
                            "その特徴に「CS」を持つ自分のデジモンから、自分のセキュリティの上に置く1体を選ぶ",
                            "從那些我方擁有「CS」特徵的數碼寶貝中選擇 1 隻，放置在我方安全區上面",
                            "从那些我方拥有“CS”特征的数码宝贝中选择 1 只，置于我方安防区最上方",
        ),
    }
    bt23_081("BT23-081") {
        PLAY_GATE: PromptRef (
            "Play 1 play cost 5 or lower [Hudie] trait Digimon card from your hand without paying the cost?",
                "手札から、特徴に[フーディエ]を持つ登場コスト5以下のデジモンカード1枚をコストを支払わず登場させる？",
                "從我方手牌中將1張擁有「蝴蝶」特徵、登場消耗值5以下的數碼寶貝卡不需耗費消耗值登場？",
                "从我方的手牌中不支付费用登场1张拥有“Hudie”特征且登场费用不高于5的数码宝贝卡牌？",
        ),
        SUSPEND_GATE: PromptRef (
            "Suspend this Tamer to give 1 of your opponent's Digimon -3000 DP for the turn?",
                "このテイマーをレストさせ、ターン終了まで、相手のデジモン1体をDP-3000する？",
                "使此馴獸師休息，在這個回合結束前，使對方1隻數碼寶貝的DP值-3000？",
                "将此驯兽师转换为休息状态，直到本回合结束为止，使对方1只数码宝贝的DP-3000？",
        ),
        DEBUFF_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to get -3000 DP for the turn",
                "ターン終了まで、DP-3000する相手のデジモンを1体選ぶ",
                "選擇對方1隻數碼寶貝，在這個回合結束前使其DP值-3000",
                "选择对方1只数码宝贝，直到本回合结束为止使其DP-3000",
        ),
    }
    bt23_082("BT23-082") {
        COST_GATE: PromptRef (
            "Return this Tamer to the hand to play 1 [Lopmon] or level 3 Digimon card with the [CS] trait from your hand without paying the cost?",
                "このテイマーを手札に戻し、手札から「ロップモン」か特徴に[CS]を持つLv.3のデジモンカード1枚をコストを支払わず登場させる？",
                "將此馴獸師放回手牌，可不需耗費消耗值登場 1 張手牌中的「黑大耳獸」或 擁有「CS」特徵Lv.3的數碼寶貝卡？",
                "将此驯兽师放回手牌，可以不支付费用登场 1 张手牌中的「垂耳兔兽」或 拥有“CS”特征的Lv.3数码宝贝卡牌？",
        ),
        PLAY_PICK: PromptRef (
            "Choose the [Lopmon] or level 3 Digimon card with the [CS] trait in your hand to play without paying the cost",
                "コストを支払わず登場させる手札の「ロップモン」か特徴に[CS]を持つLv.3のデジモンカードを選ぶ",
                "選擇要不需耗費消耗值登場的手牌中的「黑大耳獸」或 擁有「CS」特徵Lv.3的數碼寶貝卡",
                "选择要不支付费用登场的手牌中的「垂耳兔兽」或 拥有“CS”特征的Lv.3数码宝贝卡牌",
        ),
    }
    bt23_083("BT23-083") {
        SUSPEND_GATE: PromptRef (
            "Suspend this Tamer to gain 1 memory (then, if you have 7 or fewer cards in hand, ＜Draw 1＞)?",
                "このテイマーをレストさせて、メモリー+1（その後、手札が7枚以下なら≪1ドロー≫）？",
                "使此馴獸師休息，記憶體+1（之後若我方手牌在 7 張卡片以下，《1抽》）？",
                "将此驯兽师转换为休息状态，内存值+1（此后若我方持有的手牌不多于 7 张，则《抽1张卡》）？",
        ),
    }
    bt23_084("BT23-084") {
        COST_GATE: PromptRef (
            "Suspend this Tamer and return 1 of your Digimon with the [Hudie] trait to the hand to optionally play 1 level 3 Digimon card with the [CS] trait from your hand to your empty breeding area without paying the cost?",
                "このテイマーをレストさせ、特徴に「フーディエ」を持つ自分のデジモン1体を手札に戻して、自分の手札から特徴に「CS」を持つLv.3のデジモンカード1枚を空いている自分の育成エリアにコストを支払わずに登場させてもよい？",
                "使此馴獸師休息並將我方1隻擁有「蝴蝶」特徵的數碼寶貝放回手牌，可從我方手牌中將1張擁有「CS」特徵、Lv.3的數碼寶貝卡不需耗費消耗值在我方育成區空位登場？",
                "将此驯兽师转换为休息状态，然后将我方1只拥有“Hudie”特征的数码宝贝放回到手牌中，并可以从我方的手牌中，不支付费用将1张拥有“CS”特征的Lv.3数码宝贝卡牌登场到我方空闲的养成区中？",
        ),
        HUDIE_PICK: PromptRef (
            "Choose 1 of your [Hudie] trait Digimon to return to the hand",
                "手札に戻す、特徴に「フーディエ」を持つ自分のデジモン1体を選ぶ",
                "選擇要放回手牌的我方1隻擁有「蝴蝶」特徵的數碼寶貝",
                "选择要放回到手牌中的我方1只拥有“Hudie”特征的数码宝贝",
        ),
        BREED_PICK: PromptRef (
            "Choose 1 level 3 Digimon card with the [CS] trait in your hand to play to your empty breeding area without paying the cost",
                "コストを支払わずに空いている自分の育成エリアに登場させる、手札の特徴に「CS」を持つLv.3のデジモンカード1枚を選ぶ",
                "從我方手牌中選擇要不需耗費消耗值在我方育成區空位登場的1張擁有「CS」特徵、Lv.3的數碼寶貝卡",
                "从我方的手牌中选择要不支付费用登场到我方空闲的养成区中的1张拥有“CS”特征的Lv.3数码宝贝卡牌",
        ),
    }
    bt23_085("BT23-085") {
        PROTECT_PICK: PromptRef (
            "Choose 1 of your Digimon with the [Hudie] trait: until your opponent's turn ends, their effects can't reduce its DP and it gains ＜Reboot＞ and ＜Blocker＞",
                "相手のターン終了まで、相手の効果でDPをマイナスされず、≪再起動≫と≪ブロッカー≫を得る特徴に[フーディエ]を持つ自分のデジモンを1体選ぶ",
                "選擇我方1隻擁有「蝴蝶」特徵的數碼寶貝：直到對方回合結束，對方的效果無法減少其DP值，並獲得《再起動》與《格擋》",
                "选择我方1只拥有“Hudie”特征的数码宝贝：直到对方的回合结束，对方效果无法减少其 DP，并获得《重启》与《阻挡者》",
        ),
        USE_GATE: PromptRef (
            "Suspend this Tamer to use 1 single-color [CS] trait Option card from your hand without paying the cost?",
                "このテイマーをレストさせ、手札から特徴に[CS]を持つ1色のオプションカード1枚をコストを支払わず使用する？",
                "使此馴獸師休息，以不需耗費消耗值使用1張手牌中擁有「CS」特徵、單一顏色的行動卡？",
                "将此驯兽师转换为休息状态，以不支付费用使用1张手牌中拥有“CS”特征的1色选项卡牌？",
        ),
        USE_PICK: PromptRef (
            "Choose the single-color Option card with the [CS] trait in your hand to use without paying the cost",
                "コストを支払わず使用する手札の特徴に[CS]を持つ1色のオプションカードを選ぶ",
                "選擇要不需耗費消耗值使用的手牌中擁有「CS」特徵、單一顏色的行動卡",
                "选择要不支付费用使用的手牌中拥有“CS”特征的1色选项卡牌",
        ),
    }
    bt23_086("BT23-086") {
        COST_GATE: PromptRef (
            "Add your top security card to your hand to allow placing 1 Digimon card with the [Zaxon] trait from your hand or trash face up as your bottom security card?",
                "自分のセキュリティを上から1枚手札に加えることで、自分の手札/トラッシュから特徴に「ザクソン」を持つデジモンカード1枚を自分のセキュリティの下に表向きで置ける？",
                "從我方安全區最上面將 1 張卡片加入手牌，可以從我方手牌/廢卡區中，將 1 張擁有「ZAXON」特徵的數碼寶貝卡正面朝上放置在我方安全區下面？",
                "将我方安防区最上方的 1 张卡牌加入手牌，可以从我方手牌/废弃区中，将 1 张拥有“Zaxon”特征的数码宝贝卡牌正面朝上置于我方安防区最下方？",
        ),
        PLACE_PICK: PromptRef (
            "Choose 1 Digimon card with the [Zaxon] trait from your hand or trash to place face up as your bottom security card",
                "自分の手札/トラッシュから、自分のセキュリティの下に表向きで置く特徴に「ザクソン」を持つデジモンカード1枚を選ぶ",
                "從我方手牌/廢卡區中，選擇要正面朝上放置在我方安全區下面的 1 張擁有「ZAXON」特徵的數碼寶貝卡",
                "从我方手牌/废弃区中，选择要正面朝上置于我方安防区最下方的 1 张拥有“Zaxon”特征的数码宝贝卡牌",
        ),
        ATTACK_GATE: PromptRef (
            "Suspend this Tamer so 1 of your level 6 Digimon with the [Machine] or [Zaxon] trait may attack a player?",
                "このテイマーをレストさせることで、特徴に「マシーン型」/「ザクソン」を持つLv.6の自分のデジモン1体でプレイヤーにアタックできる？",
                "使此馴獸師休息，並可以使用我方 1 隻擁有「機械型」或「ZAXON」特徵 Lv.6 的數碼寶貝攻擊玩家？",
                "将此驯兽师转换为休息状态，并可以用我方 1 只拥有“机械型”或“Zaxon”特征的Lv.6数码宝贝攻击玩家？",
        ),
        ATTACKER_PICK: PromptRef (
            "Choose 1 of your level 6 Digimon with the [Machine] or [Zaxon] trait to attack a player",
                "プレイヤーにアタックする、特徴に「マシーン型」/「ザクソン」を持つLv.6の自分のデジモン1体を選ぶ",
                "選擇要攻擊玩家的我方 1 隻擁有「機械型」或「ZAXON」特徵 Lv.6 的數碼寶貝",
                "选择要攻击玩家的我方 1 只拥有“机械型”或“Zaxon”特征的Lv.6数码宝贝",
        ),
    }
    bt23_087("BT23-087") {
        COST_GATE: PromptRef (
            "Return this Tamer to the bottom of the deck to optionally play 1 [Violet Inboots] from your hand without paying the cost, then, if you don't have a Digimon, optionally play 1 [Ghostmon] from your trash without paying the cost?",
                "このテイマーをデッキの下に戻し、自分の手札から「ヴァイオレット・インブーツ」1枚をコストを支払わずに登場させてもよい。その後、自分のデジモンがいないなら、自分のトラッシュから「ゴースモン」1枚をコストを支払わずに登場させてもよい？",
                "將此馴獸師放回卡組下面，可從我方手牌中將1張「紫靴」不需耗費消耗值登場。之後，若場上不存在我方數碼寶貝，可從我方廢卡區中將1張「幽靈獸」不需耗費消耗值登場？",
                "将此驯兽师放回到卡组的最下方，并可以从我方的手牌中不支付费用登场1张“薇奥莱特·因卜兹”。此后，若我方的场上不存在数码宝贝，则可以从我方的废弃区中不支付费用登场1张“幽灵兽”？",
        ),
        VIB_PICK: PromptRef (
            "Choose 1 [Violet Inboots] in your hand to play without paying the cost",
                "コストを支払わず登場させる手札の[ヴァイオレット・インブーツ]を1枚選ぶ",
                "從我方手牌中選擇要不需耗費消耗值登場的1張「紫靴」",
                "从我方的手牌中选择要不支付费用登场的1张“薇奥莱特·因卜兹”",
        ),
        GHOST_PICK: PromptRef (
            "Choose 1 [Ghostmon] in your trash to play without paying the cost",
                "自分のトラッシュから、コストを支払わずに登場させる「ゴースモン」1枚を選ぶ",
                "從我方廢卡區中選擇要不需耗費消耗值登場的1張「幽靈獸」",
                "从我方的废弃区中选择要不支付费用登场的1张“幽灵兽”",
        ),
        RUSH_GATE: PromptRef (
            "Suspend this Tamer so that [Ghost] trait Digimon gains ＜Rush＞ for the turn?",
                "このテイマーをレストさせることで、その特徴に「ゴースト型」を持つデジモンにターン終了まで≪速攻≫を与える？",
                "使此馴獸師休息，使該擁有「幽靈型」特徵的數碼寶貝在這個回合結束前獲得《速攻》？",
                "将此驯兽师转换为休息状态，使该拥有“幽灵型”特征的数码宝贝直到本回合结束为止获得《速攻》效果？",
        ),
    }
