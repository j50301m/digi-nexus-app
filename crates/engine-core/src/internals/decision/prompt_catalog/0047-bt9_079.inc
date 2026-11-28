    bt9_079("BT9-079") {
        DIGIVOLVE_GATE: PromptRef (
            "Digivolve 1 of your other Digimon into a [Undead]/[Dark Animal]-trait Digimon card from your trash without paying the cost?",
                "自分の他のデジモン1体を、トラッシュの特徴に「アンデッド型」/「魔獣型」を持つデジモンカードにコストを支払わず進化する？",
                "是否將我方另 1 隻數碼寶貝不需耗費消耗值進化成廢卡區中擁有「不死型」/「魔獸型」特徵的數碼寶貝卡？",
                "是否将我方另 1 只数码宝贝不支付费用进化成废弃区中拥有“不死型”/“魔兽型”特征的数码宝贝卡牌？",
        ),
        TARGET_PICK: PromptRef (
            "Choose 1 of your other Digimon to digivolve",
                "進化させる自分の他のデジモンを1体選ぶ",
                "選擇要進化的我方另 1 隻數碼寶貝",
                "选择要进化的我方另 1 只数码宝贝",
        ),
        TRASH_PICK: PromptRef (
            "Choose the [Undead]/[Dark Animal]-trait Digimon card in your trash to digivolve into (without paying the cost)",
                "進化先となる、トラッシュの特徴に「アンデッド型」/「魔獣型」を持つデジモンカードを選ぶ（コストを支払わずに進化）",
                "選擇要進化成的、廢卡區中擁有「不死型」/「魔獸型」特徵的數碼寶貝卡（不需耗費消耗值）",
                "选择要进化成的、废弃区中拥有“不死型”/“魔兽型”特征的数码宝贝卡牌（不支付费用）",
        ),
        PLAY_GATE: PromptRef (
            "Play 1 purple level 3 Digimon from your trash without paying its memory cost?",
                "トラッシュの紫のLv.3のデジモンカードを1枚、コストを支払わず登場させる？",
                "是否從廢卡區不需耗費消耗值登場 1 張紫色Lv.3數碼寶貝卡？",
                "是否从废弃区不支付费用登场 1 张紫色Lv.3数码宝贝卡牌？",
        ),
    }
    bt9_080("BT9-080") {
        MODE_PROMPT: PromptRef (
            "Choose which Digimon to play from your trash (you have 1 or fewer security cards)",
                "トラッシュから登場させるデジモンを選ぶ（セキュリティが1枚以下）",
                "選擇要從廢卡區登場的數碼寶貝（我方安全區為 1 張以下）",
                "选择要从废弃区登场的数码宝贝（我方安防卡牌不多于 1 张）",
        ),
        BASE_PICK: PromptRef (
            "Play 1 purple or yellow Digimon card with 6000 DP or less from your trash without paying its cost",
                "トラッシュの紫か黄のDP6000以下のデジモンカードを1枚、コストを支払わず登場させる",
                "從廢卡區不需耗費消耗值登場 1 張紫色或黃色、DP值 6000 以下的數碼寶貝卡",
                "从废弃区不支付费用登场 1 张紫色或黄色、DP 不高于 6000 的数码宝贝卡牌",
        ),
        ANGEL_PICK: PromptRef (
            "Play 1 level 6 or lower [Angel]/[Fallen Angel]-trait Digimon card from your trash without paying its cost",
                "トラッシュの特徴に「天使型」/「堕天使型」を持つLv.6以下のデジモンカードを1枚、コストを支払わず登場させる",
                "從廢卡區不需耗費消耗值登場 1 張擁有「天使型」或「墮天使型」特徵、Lv.6 以下的數碼寶貝卡",
                "从废弃区不支付费用登场 1 张拥有“天使型”/“堕天使型”特征且等级不高于Lv.6的数码宝贝卡牌",
        ),
        MODE_BASE: PromptRef (
            "Play 1 purple or yellow Digimon card with 6000 DP or less from your trash",
                "紫か黄のDP6000以下のデジモンカード1枚をトラッシュから登場させる",
                "從廢卡區登場1張紫色或黃色DP值6000以下的數碼寶貝卡",
                "从废弃区登场1张DP不高于6000的紫色或黄色数码宝贝卡牌",
        ),
        MODE_ANGEL: PromptRef (
            "Play 1 level 6 or lower [Angel]/[Fallen Angel]-trait Digimon card from your trash",
                "特徴に「天使型」か「堕天使型」を持つLv.6以下のデジモンカード1枚をトラッシュから登場させる",
                "從廢卡區登場1張擁有「天使型」或「墮天使型」特徵的Lv.6以下數碼寶貝卡",
                "从废弃区登场1张拥有“天使型”或“堕天使型”特征且等级不高于Lv.6的数码宝贝卡牌",
        ),
    }
    bt9_081("BT9-081") {
        MODE_PROMPT: PromptRef (
            "Choose which Digimon to play from your trash (you have 5+ [Dex]/[DeathX]-name cards in your trash)",
                "トラッシュから登場させるデジモンを選ぶ（トラッシュに名称に「デクス」を含むカードが5枚以上）",
                "選擇要從廢卡區登場的數碼寶貝（廢卡區中名稱包含「死X(死亡)」的卡片有 5 張以上）",
                "选择要从废弃区登场的数码宝贝（废弃区中有 5 张或更多名称中包含“死X”的卡牌）",
        ),
        BASE_PICK: PromptRef (
            "Play 1 purple or black level 3 Digimon from your trash without paying its cost",
                "トラッシュの紫か黒のLv.3デジモンを1枚、コストを支払わず登場させる",
                "從廢卡區不需耗費消耗值登場 1 張紫色或黑色Lv.3 數碼寶貝",
                "从废弃区不支付费用登场 1 张紫色或黑色Lv.3 数码宝贝",
        ),
        DEATHX_PICK: PromptRef (
            "Play 1 [DeathXmon] from your trash without paying its cost",
                "トラッシュの[デクスモン]を1枚、コストを支払わず登場させる",
                "從廢卡區不需耗費消耗值登場 1 張 [死X獸]",
                "从废弃区不支付费用登场 1 张 [死X兽]",
        ),
        MODE_BASE: PromptRef (
            "Play 1 purple or black level 3 Digimon from your trash",
                "紫か黒のLv.3のデジモンカード1枚をトラッシュから登場させる",
                "從廢卡區登場1張紫色或黑色Lv.3的數碼寶貝",
                "从废弃区登场1张Lv.3的紫色或黑色数码宝贝",
        ),
        MODE_DEATHX: PromptRef (
            "Play 1 [DeathXmon] from your trash",
                "「デクスモン」1枚をトラッシュから登場させる",
                "從廢卡區登場1張「死X獸」",
                "从废弃区登场1张「死X兽」",
        ),
        PLAY_GATE: PromptRef (
            "Play 1 Digimon from your trash without paying its memory cost?",
                "トラッシュからデジモンを1枚、コストを支払わず登場させる？",
                "是否從廢卡區不需耗費消耗值登場 1 張數碼寶貝？",
                "是否从废弃区不支付费用登场 1 张数码宝贝？",
        ),
    }
    bt9_082("BT9-082") {
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's level 6 or higher Digimon to delete",
                "消滅させる、Lv.6以上の相手のデジモンを1体選ぶ",
                "選擇要消滅的 1 隻Lv.6以上的對方數碼寶貝",
                "选择要消灭的 1 只Lv.6或更高等级的对方数码宝贝",
        ),
        REPLAY_GATE: PromptRef (
            "Trash the top card of your security stack to play this Ordinemon from your trash without paying the cost?",
                "セキュリティを上から1枚破棄して、このオルディネモンをトラッシュからコストを支払わずに登場させる？",
                "是否廢除安全區最上面 1 張卡片，將此秩序獸從廢卡區不需耗費消耗值登場？",
                "是否丢弃安防区最上方 1 张卡牌，将此秩序兽从废弃区不支付费用登场？",
        ),
    }
    bt9_083("BT9-083") {
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to delete (1 per card with [Mega] in its traits in this Digimon's digivolution cards)",
                "消滅させる相手のデジモンを1体選ぶ（このデジモンの進化元の特徴に「究極体」を持つカード1枚につき1体）",
                "選擇要消滅的對方數碼寶貝（此數碼寶貝進化元每有 1 張擁有「究極體」特徵的卡片選 1 隻）",
                "选择要消灭的对方数码宝贝（此数码宝贝进化源每有 1 张拥有“究极体”特征的卡牌选 1 只）",
        ),
        PLACE_PICK: PromptRef (
            "Choose which 10 cards from your opponent's trash to place at the bottom of their deck",
                "相手のデッキの下に置く相手のトラッシュのカードを10枚選ぶ",
                "選擇要放到對方卡組下面的對方廢卡區卡片（10 張）",
                "选择要放到对方卡组最下方的对方废弃区卡牌（10 张）",
        ),
    }
    bt9_084("BT9-084") {
        SUSPEND_GATE: PromptRef (
            "Suspend Tai & Kari to give all of your opponent's Security Digimon -2000 DP for the turn?",
                "太一＆ヒカリをレストさせることで、相手のセキュリティデジモン全てをこのターンDP-2000する？",
                "使太一＆光休息，使對方所有安全區數碼寶貝這個回合 DP值-2000？",
                "将太一＆光转换为休息状态，使对方所有安防数码宝贝本回合 DP-2000？",
        ),
    }
    bt9_085("BT9-085") {
        SUSPEND_GATE: PromptRef (
            "Suspend [Matt Ishida & Sora Takenouchi] to return 1 of your opponent's level 3 Digimon to its owner's hand?",
                "「石田ヤマト＆武之内空」をレストさせることで、相手のLv.3デジモン1体を手札に戻す？",
                "使「石田大和&武之內空」休息，使 1 隻對方 Lv.3 數碼寶貝放回持有者手牌？",
                "将“石田大和&武之内空”转换为休息状态，使 1 只对方 Lv.3 数码宝贝放回持有者手牌？",
        ),
        RETURN_PICK: PromptRef (
            "Choose 1 of your opponent's level 3 Digimon to return to its owner's hand",
                "手札に戻す相手のLv.3デジモンを1体選ぶ",
                "選擇要放回持有者手牌的對方 Lv.3 數碼寶貝",
                "选择要放回持有者手牌的对方 Lv.3 数码宝贝",
        ),
    }
    bt9_086("BT9-086") {
        SUSPEND_GATE: PromptRef (
            "Suspend Kiyoshiro to draw 1 card?",
                "東御手洗清司郎をレストさせることで、≪1ドロー≫する？",
                "使東御手洗清司郎休息，《1抽》？",
                "将东御手洗清司郎转换为休息状态，《抽1张卡》？",
        ),
    }
    bt9_087("BT9-087") {
        SUSPEND_GATE: PromptRef (
            "Suspend T.K. & Izzy to give 1 of your opponent's Digimon -1000 DP until the end of your opponent's next turn?",
                "タケル＆光子郎をレストさせることで、相手のデジモン1体を次の相手のターン終了時までDP-1000する？",
                "使阿武＆光子郎休息，使 1 隻對方數碼寶貝在下一個對方回合結束前 DP值-1000？",
                "将阿武＆光子郎转换为休息状态，使 1 只对方数码宝贝在下个对方的回合结束前 DP-1000？",
        ),
        DP_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to get -1000 DP until the end of your opponent's next turn",
                "次の相手のターン終了時までDP-1000する相手のデジモンを1体選ぶ",
                "選擇要在下一個對方回合結束前 DP值-1000 的對方數碼寶貝",
                "选择要在下个对方的回合结束前 DP-1000 的对方数码宝贝",
        ),
    }
    bt9_088("BT9-088") {
        SUSPEND_GATE: PromptRef (
            "Suspend [Mimi Tachikawa & Joe Kido] to draw 1 card?",
                "「太刀川ミミ＆城戸丈」をレストさせることで、カードを1枚ドローする？",
                "使「太刀川美美&城戶丈」休息以抽 1 張卡片？",
                "将“太刀川美美&城户丈”转换为休息状态以抽 1 张卡牌？",
        ),
    }
    bt9_089("BT9-089") {
        SUSPEND_GATE: PromptRef (
            "Suspend Daigo to gain 1 memory?",
                "西島大吾をレストさせることで、メモリー+1？",
                "使西島大吾休息，記憶體+1？",
                "将西岛大吾转换为休息状态，并使内存值+1？",
        ),
    }
    bt9_090("BT9-090") {
        GROUP_TAPIRMON_NAME: HeadingRef (
            "[Tapirmon]", "「バクモン」", "「夢貘獸」", "“梦貘兽”",
        ),
        GROUP_TWO_COLOR_BLACK: HeadingRef (
            "2-color black card",
                "黒を含む2色のカード",
                "含有黑色的2色卡片",
                "包含黑色的2色卡牌",
        ),
        NAME_PICK: PromptRef (
            "Add 1 revealed [Tapirmon] to your hand",
                "オープンしたカードから、「バクモン」を1枚手札に加える",
                "從翻開的卡片中選擇 1 張「夢貘獸」加入手牌",
                "从翻开的卡牌中选择 1 张“梦貘兽”加入手牌",
        ),
        TWOCOLOR_PICK: PromptRef (
            "Add 1 revealed 2-color black card to your hand",
                "オープンしたカードから、黒を含む2色のカードを1枚手札に加える",
                "從翻開的卡片中選擇 1 張含有黑色的2色卡片加入手牌",
                "从翻开的卡牌中选择 1 张包含黑色的2色卡牌加入手牌",
        ),
        SUSPEND_GATE: PromptRef (
            "Suspend Maki to reduce the digivolution cost by 1?",
                "姫川マキをレストさせることで、進化コストを-1する？",
                "使姬川真希休息，使進化消耗值 -1？",
                "将姬川真希转换为休息状态，使进化费用 -1？",
        ),
    }
    bt9_091("BT9-091") {
        REVEAL_GATE: PromptRef (
            "Reveal the top 3 cards of your deck to add 1 purple or yellow Digimon card and trash the rest?",
                "デッキの上から3枚をオープンし、紫か黄のデジモンカードを1枚加えて残りを破棄する？",
                "翻開卡組最上面 3 張卡片，加入 1 張紫色或黃色數碼寶貝卡並廢除其餘？",
                "翻开卡组最上方 3 张卡牌，加入 1 张紫色或黄色数码宝贝卡牌并丢弃其余？",
        ),
        SUSPEND_GATE: PromptRef (
            "Suspend [Meiko Mochizuki] to gain 1 memory?",
                "望月芽心をレストさせることで、メモリー+1？",
                "使望月芽心休息，記憶體+1？",
                "将望月芽心转换为休息状态，并使内存值+1？",
        ),
    }
    bt9_092("BT9-092") {
        GROUP_X_ANTIBODY_DIGIMON: HeadingRef (
            "Digimon card with [X Antibody] in its traits",
                "特徴に「X抗体」を持つデジモンカード",
                "擁有「X抗體」特徵的數碼寶貝卡",
                "拥有“X抗体”特征的数码宝贝卡牌",
        ),
        GROUP_X_ANTIBODY_OPTION: HeadingRef (
            "Option card with [X Antibody] in its traits",
                "特徴に「X抗体」を持つオプションカード",
                "擁有「X抗體」特徵的行動卡",
                "拥有“X抗体”特征的选项卡牌",
        ),
        DIGI_PICK: PromptRef (
            "Add 1 revealed Digimon card with the [X Antibody] trait to your hand",
                "オープンしたカードから、特徴に「X抗体」を持つデジモンカードを1枚手札に加える",
                "從翻開的卡片中選擇 1 張擁有「X抗體」特徵的數碼寶貝卡加入手牌",
                "从翻开的卡牌中选择 1 张拥有“X抗体”特征的数码宝贝卡牌加入手牌",
        ),
        OPTION_PICK: PromptRef (
            "Add 1 revealed Option card with the [X Antibody] trait to your hand",
                "オープンしたカードから、特徴に「X抗体」を持つオプションカードを1枚手札に加える",
                "從翻開的卡片中選擇 1 張擁有「X抗體」特徵的行動卡加入手牌",
                "从翻开的卡牌中选择 1 张拥有“X抗体”特征的选项卡牌加入手牌",
        ),
        SUSPEND_GATE: PromptRef (
            "Suspend Cool Boy to ＜Draw 1＞ and gain 1 memory?",
                "「クールボーイ」をレストさせて、≪1ドロー≫し、メモリー+1？",
                "使「冷酷男孩」休息，《1抽》，記憶體+1？",
                "将“炫酷少年”转换为休息状态，《抽1张卡》，内存值+1？",
        ),
    }
    bt9_093("BT9-093") {
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with 5000 DP or less to delete",
                "消滅させるDP5000以下の相手のデジモンを1体選ぶ",
                "選擇要消滅的 1 隻 DP 值 5000 以下的對方數碼寶貝",
                "选择要消灭的 1 只 DP 不高于 5000 的对方数码宝贝",
        ),
        SOURCE_PICK: PromptRef (
            "Choose 1 of your Digimon to digivolve into a [Shoutmon] hand card",
                "手札の[シャウトモン]カードに進化させる自分のデジモンを1体選ぶ",
                "選擇要進化成手牌[咆哮獸]卡的我方 1 隻數碼寶貝",
                "选择要进化成手牌[高吼兽]卡的我方 1 只数码宝贝",
        ),
        TARGET_PICK: PromptRef (
            "Choose the [Shoutmon] hand card to digivolve into",
                "進化先となる[シャウトモン]の手札カードを選ぶ",
                "選擇要進化成的[咆哮獸]手牌卡",
                "选择要进化成的[高吼兽]手牌卡",
        ),
    }
    bt9_094("BT9-094") {
        DELETE_PICK: PromptRef (
            "Choose any number of your opponent's Digimon whose total DP is 10000 or less to delete",
                "合計DP10000以下になるように相手のデジモンを好きな数選んで消滅させる",
                "選擇任意數量的對方數碼寶貝（DP值合計10000以下）將其消滅",
                "选择任意数量的对方数码宝贝（DP合计不高于10000）将其消灭",
        ),
    }
    bt9_095("BT9-095") {
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with 13000 DP or less to delete",
                "消滅させるDP13000以下の相手のデジモンを1体選ぶ",
                "選擇要消滅的 1 隻 DP值13000以下的對方數碼寶貝",
                "选择要消灭的 1 只DP不高于13000的对方数码宝贝",
        ),
        ATTACKER_PICK: PromptRef (
            "Choose 1 of your Digimon with [Greymon] in its name to attack your opponent",
                "プレイヤーにアタックする、名称に「グレイモン」を含む自分のデジモンを1体選ぶ",
                "選擇我方1隻名稱包含「暴龍獸」的數碼寶貝攻擊對方玩家",
                "选择我方1只名称中包含“暴龙兽”的数码宝贝攻击对方玩家",
        ),
        SEC_DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to delete",
                "消滅させる相手のデジモンを1体選ぶ",
                "選擇要消滅的 1 隻對方數碼寶貝",
                "选择要消灭的 1 只对方数码宝贝",
        ),
    }
    bt9_096("BT9-096") {
        DIGIMON_BOUNCE: PromptRef (
            "Choose 1 of your opponent's level 4 or lower Digimon to return to its owner's hand",
                "持ち主の手札に戻すLv.4以下の相手のデジモンを1体選ぶ",
                "選擇 1 隻對方Lv.4 以下的數碼寶貝放回其持有者手牌",
                "选择 1 只对方等级不高于 Lv.4的数码宝贝放回到其持有者手牌",
        ),
        TAMER_BOUNCE: PromptRef (
            "Choose 1 of your opponent's Tamers to return to its owner's hand",
                "持ち主の手札に戻す相手のテイマーを1体選ぶ",
                "選擇 1 隻對方馴獸師放回其持有者手牌",
                "选择 1 张对方驯兽师放回到其持有者手牌",
        ),
    }
    bt9_097("BT9-097") {
        DIGIMON_BOUNCE: PromptRef (
            "Choose 1 of your opponent's level 6 or lower Digimon to return to its owner's hand",
                "持ち主の手札に戻すLv.6以下の相手のデジモンを1体選ぶ",
                "選擇 1 隻對方Lv.6以下的數碼寶貝放回其持有者手牌",
                "选择 1 只对方等级不高于Lv.6的数码宝贝放回到其持有者手牌",
        ),
        UNSUSPEND_PICK: PromptRef (
            "Choose 1 of your Digimon with [Garurumon] in its name to unsuspend",
                "アクティブにする、名称に「ガルルモン」を含む自分のデジモンを1体選ぶ",
                "選擇要置為活動狀態的 1 隻我方名稱包含「加魯魯獸」的數碼寶貝",
                "选择要转换为活跃状态的 1 只我方名称中包含“加鲁鲁兽”的数码宝贝",
        ),
    }
    bt9_098("BT9-098") {
        DIGIVOLVE_GATE: PromptRef (
            "Digivolve 1 of your Digimon with [Armor Form] in its traits into a Digimon card with [Magnamon] in its name in your hand (without paying the cost, ignoring requirements)?",
                "特徴に「アーマー体」を持つ自分のデジモン1体を、進化条件を無視しコストを支払わず手札の名称に「マグナモン」を含むデジモンカードに進化させる？",
                "將我方1隻擁有「裝甲體」特徵的數碼寶貝，無視進化條件、不需耗費消耗值進化成手牌中名稱包含「金甲龍獸」的數碼寶貝卡？",
                "将我方1只拥有“装甲体”特征的数码宝贝，无视进化条件、不支付费用进化成手牌中名称中包含“金甲龙兽”的数码宝贝卡牌？",
        ),
        SOURCE_PICK: PromptRef (
            "Choose 1 of your Digimon with [Armor Form] in its traits to digivolve into a Digimon card with [Magnamon] in its name in your hand",
                "手札の名称に「マグナモン」を含むデジモンカードに進化させる、特徴に「アーマー体」を持つ自分のデジモンを1体選ぶ",
                "選擇要進化成手牌中名稱包含「金甲龍獸」的數碼寶貝卡的我方1隻擁有「裝甲體」特徵的數碼寶貝",
                "选择要进化成手牌中名称中包含“金甲龙兽”的数码宝贝卡牌的我方1只拥有“装甲体”特征的数码宝贝",
        ),
        TARGET_PICK: PromptRef (
            "Choose a Digimon card with [Magnamon] in its name in your hand to digivolve into",
                "進化先となる、手札の名称に「マグナモン」を含むデジモンカードを選ぶ",
                "選擇要進化成的手牌中名稱包含「金甲龍獸」的數碼寶貝卡",
                "选择要进化成的手牌中名称中包含“金甲龙兽”的数码宝贝卡牌",
        ),
        SEC_TRASH_PICK: PromptRef (
            "Choose 1 card with [Magnamon] in its name in your trash to return to your hand",
                "手札に戻す、トラッシュの名称に「マグナモン」を含むカードを1枚選ぶ",
                "選擇我方廢卡區1張名稱包含「金甲龍獸」的卡片放回手牌",
                "选择我方废弃区1张名称中包含“金甲龙兽”的卡牌放回到手牌中",
        ),
    }
    bt9_099("BT9-099") {
        DEBUFF_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to get -3000 DP per yellow/red Tamer you have in play",
                "自分の黄/赤のテイマーの数だけ DP-3000 する相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝，依我方場上黃／紅馴獸師數量 DP值-3000",
                "选择 1 只对方数码宝贝，按我方场上黄／红驯兽师数量 DP-3000",
        ),
    }
    bt9_100("BT9-100") {
        SUSPEND_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to suspend",
                "レストさせる相手のデジモンを1体選ぶ",
                "選擇要使其休息的 1 隻對方數碼寶貝",
                "选择要转换为休息状态的 1 只对方数码宝贝",
        ),
        UNSUSPEND_PICK: PromptRef (
            "Choose 1 of your Digimon with [Insectoid] in its traits to unsuspend and let attack an opponent's Digimon",
                "アクティブにして相手のデジモンにアタックできる、特徴に「昆虫型」を持つ自分のデジモンを1体選ぶ",
                "選擇 1 隻我方擁有「昆蟲型」特徵的數碼寶貝，置為活動狀態並可使用該數碼寶貝攻擊對方數碼寶貝",
                "选择 1 只我方拥有“昆虫型”特征的数码宝贝，转换为活跃状态并可用该数码宝贝攻击对方数码宝贝",
        ),
        SEC_SUSPEND_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon or Tamers to suspend",
                "レストさせる相手のデジモンかテイマーを1体選ぶ",
                "選擇要使其休息的 1 隻對方數碼寶貝或馴獸師",
                "选择要转换为休息状态的 1 只对方数码宝贝或 1 张驯兽师",
        ),
    }
    bt9_101("BT9-101") {
        DIGIMON_PICK: PromptRef (
            "Choose 1 of your opponent's suspended Digimon to return to the bottom of its owner's deck",
                "持ち主のデッキの下に戻すレスト状態の相手のデジモンを1体選ぶ",
                "選擇 1 隻對方休息狀態的數碼寶貝放回其持有者卡組下面",
                "选择 1 只对方处于休息状态的数码宝贝放回到其持有者卡组最下方",
        ),
        TAMER_PICK: PromptRef (
            "Choose 1 of your opponent's suspended Tamers to return to the bottom of its owner's deck",
                "持ち主のデッキの下に戻すレスト状態の相手のテイマーを1体選ぶ",
                "選擇 1 隻對方休息狀態的馴獸師放回其持有者卡組下面",
                "选择 1 张对方处于休息状态的驯兽师放回到其持有者卡组最下方",
        ),
    }
    bt9_102("BT9-102") {
        MAIN_GATE: PromptRef (
            "Trash 1 [Cyborg]/[Machine] trait card from your hand to grant all of your level 6 [Machine] trait Digimon for the turn: ＜Rush＞ and the effect [On Play] If this Digimon has a digivolution card, ＜Blitz＞?",
                "手札の特徴に[サイボーグ型]/[マシーン型]を持つカードを1枚破棄して、このターンの間、特徴に[マシーン型]を持つLv.6の自分のデジモン全てに≪速攻≫と「【登場時】このデジモンに進化元があるとき、≪進撃≫」の効果を与える？",
                "從手牌廢除 1 張擁有[生化型]/[機械型]特徵的卡片，使我方擁有[機械型]特徵的Lv.6數碼寶貝全體在這個回合獲得《速攻》和「【登場時】此數碼寶貝有進化元時，《進擊》」的效果？",
                "从手牌丢弃 1 张拥有[改造型]/[机械型]特征的卡牌，使我方所有拥有[机械型]特征的Lv.6数码宝贝在本回合获得《速攻》和“【登场时】当此数码宝贝持有进化源时，《进击》”的效果？",
        ),
        MAIN_TRASH_PICK: PromptRef (
            "Choose a [Cyborg]/[Machine] card in your hand to trash",
                "破棄する[サイボーグ型]/[マシーン型]の手札を1枚選ぶ",
                "選擇 1 張[生化型]/[機械型]手牌廢除",
                "选择 1 张[改造型]/[机械型]手牌丢弃",
        ),
        SEC_GATE: PromptRef (
            "Trash 1 [Cyborg]/[Machine] Digimon card from your hand to delete an opponent Digimon with a play cost ≤ its play cost?",
                "手札の[サイボーグ型]/[マシーン型]のデジモンカードを1枚破棄して、その登場コスト以下の相手のデジモンを1体消滅させる？",
                "從手牌廢除 1 張[生化型]/[機械型]數碼寶貝卡，消滅 1 隻登場消耗值在被廢除卡片的登場消耗值以下的對方數碼寶貝？",
                "从手牌丢弃 1 张[改造型]/[机械型]数码宝贝卡牌，消灭 1 只登场费用不高于被丢弃卡牌的登场费用的对方数码宝贝？",
        ),
        SEC_TRASH_PICK: PromptRef (
            "Choose a [Cyborg]/[Machine] Digimon card in your hand to trash",
                "破棄する[サイボーグ型]/[マシーン型]のデジモンカードを1枚選ぶ",
                "選擇 1 張[生化型]/[機械型]數碼寶貝手牌廢除",
                "选择 1 张[改造型]/[机械型]数码宝贝手牌丢弃",
        ),
        SEC_DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to delete (play cost ≤ the trashed card's play cost)",
                "消滅させる相手のデジモン（破棄したカードの登場コスト以下）を1体選ぶ",
                "選擇要消滅的 1 隻對方數碼寶貝（登場消耗值在被廢除卡片的登場消耗值以下）",
                "选择要消灭的 1 只对方数码宝贝（登场费用不高于被丢弃卡牌的登场费用）",
        ),
    }
    bt9_104("BT9-104") {
        SOURCE_PICK: PromptRef (
            "Choose 1 of your Digimon to digivolve into a revealed Digimon card with [X Antibody] in its traits (without paying cost)",
                "オープンした特徴に「X抗体」を持つデジモンカードにコストを支払わず進化させる、自分のデジモンを1体選ぶ",
                "選擇我方1隻數碼寶貝，不需耗費消耗值進化成翻開的擁有「X抗體」特徵的數碼寶貝卡",
                "选择我方1只数码宝贝，不支付费用进化成翻开的拥有“X抗体”特征的数码宝贝卡牌",
        ),
        DIGIVOLVE_PICK: PromptRef (
            "Choose a revealed Digimon card with [X Antibody] in its traits to digivolve into (or decline)",
                "進化先となる、オープンした特徴に「X抗体」を持つデジモンカードを選ぶ（しなくてもよい）",
                "選擇要進化成的翻開的擁有「X抗體」特徵的數碼寶貝卡（可不選）",
                "选择要进化成的翻开的拥有“X抗体”特征的数码宝贝卡牌（可不选）",
        ),
        PLACE_TRASH_PICK: PromptRef (
            "Choose 1 card with [X Antibody] in its traits in your trash to place under a Digimon",
                "デジモンの下に置く、トラッシュの特徴に「X抗体」を持つカードを1枚選ぶ",
                "選擇我方廢卡區1張擁有「X抗體」特徵的卡片置於數碼寶貝下面",
                "选择我方废弃区1张拥有“X抗体”特征的卡牌置于数码宝贝下方",
        ),
        PLACE_HOST_PICK: PromptRef (
            "Choose 1 of your Digimon with [X Antibody] in its traits to place the card from your trash under as its bottom digivolution card",
                "トラッシュのカードを進化元の下に置く、特徴に「X抗体」を持つ自分のデジモンを1体選ぶ",
                "選擇我方1隻擁有「X抗體」特徵的數碼寶貝，將廢卡區選出的卡片置於其進化元下面",
                "选择我方1只拥有“X抗体”特征的数码宝贝，将废弃区选出的卡牌置于其进化源最下方",
        ),
        SEC_REVEAL_GATE: PromptRef (
            "Reveal the top 3 cards of your deck to add 1 card with [X Antibody] in its traits to your hand?",
                "デッキの上から3枚をオープンして特徴に「X抗体」を持つカードを1枚手札に加える？",
                "翻開我方卡組最上面3張，將其中1張擁有「X抗體」特徵的卡片加入手牌？",
                "翻开我方卡组最上方3张，将其中1张拥有“X抗体”特征的卡牌加入手牌？",
        ),
    }
    bt9_105("BT9-105") {
        CHOOSE_REVEALED: PromptRef (
            "Choose 1 revealed [X Antibody] Digimon card; the opponent's Digimon you delete must cost ≤ its play cost",
                "オープンした[X抗体]デジモンを1枚選ぶ（消滅させる相手はその登場コスト以下）",
                "選擇 1 張翻開的 [X抗體] 數碼寶貝卡（要消滅的對方數碼寶貝的登場消耗值須在所選卡片的登場消耗值以下）",
                "选择 1 张翻开的 [X抗体] 数码宝贝卡牌（要消灭的对方数码宝贝的登场费用须不高于所选卡牌的登场费用）",
        ),
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon (play cost ≤ the chosen card's) to delete",
                "消滅させる、選んだカードの登場コスト以下の相手のデジモンを1体選ぶ",
                "選擇要消滅的 1 隻登場消耗值在所選卡片的登場消耗值以下的對方數碼寶貝",
                "选择要消灭的 1 只登场费用不高于所选卡牌的登场费用的对方数码宝贝",
        ),
        PLACE_CARD: PromptRef (
            "Choose 1 [X Antibody] card in your trash to place under your Digimon",
                "自分のデジモンの下に置く、トラッシュの[X抗体]カードを1枚選ぶ",
                "選擇要置於我方數碼寶貝下面的廢卡區 [X抗體] 卡 1 張",
                "选择要置于我方数码宝贝下方的废弃区 [X抗体] 卡 1 张",
        ),
        PLACE_HOST: PromptRef (
            "Choose your [X Antibody] Digimon to place the card under (as its bottom digivolution card)",
                "[X抗体]カードを下に置く自分の[X抗体]デジモンを1体選ぶ",
                "選擇要將該卡置於下面（作為最下面進化元）的我方 [X抗體] 數碼寶貝",
                "选择要将该卡置于下方（作为最下方进化源）的我方 [X抗体] 数码宝贝",
        ),
    }
    bt9_106("BT9-106") {
        DIGIVOLVE_GATE: PromptRef (
            "Digivolve 1 of your Digimon into a [Dex]/[DeathX]-named card from your trash for its memory cost?",
                "自分のデジモン1体を、トラッシュの名称に「デクス」を含むデジモンカードにコストを支払って進化させる？",
                "是否讓 1 隻我方數碼寶貝耗費進化消耗值進化成廢卡區中名稱包含「死X(死亡)」的數碼寶貝卡？",
                "是否让 1 只我方数码宝贝支付费用进化成废弃区中名称中包含“死X”的数码宝贝卡牌？",
        ),
        SOURCE_PICK: PromptRef (
            "Choose the Digimon to digivolve into a [Dex]/[DeathX]-named card from your trash",
                "トラッシュの名称に「デクス」を含むデジモンカードに進化させる自分のデジモンを1体選ぶ",
                "選擇要進化成廢卡區中名稱包含「死X(死亡)」的數碼寶貝卡的我方數碼寶貝",
                "选择要进化成废弃区中名称中包含“死X”的数码宝贝卡牌的我方数码宝贝",
        ),
        TARGET_PICK: PromptRef (
            "Choose the [Dex]/[DeathX]-named Digimon card in your trash to digivolve into",
                "進化先となる、トラッシュの名称に「デクス」を含むデジモンカードを1枚選ぶ",
                "選擇要進化成的廢卡區中名稱包含「死X(死亡)」的數碼寶貝卡",
                "选择要进化成的废弃区中名称中包含“死X”的数码宝贝卡牌",
        ),
    }
    bt9_107("BT9-107") {
        TRASH_PICK: PromptRef (
            "Trash up to 3 cards from your hand (＜De-Digivolve 1＞ per card trashed)",
                "手札を3枚まで破棄する（破棄した枚数ぶん≪退化1≫）",
                "從我方手牌廢除至多3張（依廢除張數《退化1》）",
                "从我方手牌丢弃最多3张（依丢弃张数《退化1》）",
        ),
        DEDIGI_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to ＜De-Digivolve 1＞ once per card you trashed",
                "破棄した枚数ぶん≪退化1≫する相手のデジモンを1体選ぶ",
                "選擇要依廢除張數《退化1》的 1 隻對方數碼寶貝",
                "选择要依丢弃张数《退化1》的 1 只对方数码宝贝",
        ),
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's level 4 or lower Digimon to delete",
                "消滅させるLv.4以下の相手のデジモンを1体選ぶ",
                "選擇要消滅的1隻Lv.4以下的對方數碼寶貝",
                "选择要消灭的1只等级不高于Lv.4的对方数码宝贝",
        ),
    }
    bt9_108("BT9-108") {
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's unsuspended Digimon to delete",
                "消滅させる相手のアクティブ状態のデジモンを1体選ぶ",
                "選擇要消滅的 1 隻對方活動狀態數碼寶貝",
                "选择要消灭的 1 只对方活跃状态数码宝贝",
        ),
        PLAY_PICK: PromptRef (
            "Choose the purple level 3 Digimon card in your trash to play for free",
                "コストを支払わず登場させるトラッシュの紫のLv.3デジモンを1枚選ぶ",
                "選擇要不需耗費消耗值登場的廢卡區紫色Lv.3 數碼寶貝",
                "选择要不支付费用登场的废弃区紫色Lv.3 数码宝贝",
        ),
    }
    bt9_109("BT9-109") {
        PLACE_HOST_PICK: PromptRef (
            "Place this card under 1 of your Digimon with no card named [X Antibody] in its digivolution cards, as its bottom digivolution card",
                "進化元に「X抗体」がない自分のデジモン1体を選び、その一番下の進化元としてこのカードを置く",
                "選擇 1 隻我方進化元中沒有「X抗體」的數碼寶貝，將此卡片放置在其進化元下面",
                "选择 1 只我方进化源中没有“X抗体”的数码宝贝，将此卡牌置于其进化源最下方",
        ),
        DIGIVOLVE_PICK: PromptRef (
            "Choose the Digimon card with [X Antibody] in its traits in your hand to digivolve into",
                "進化先となる手札の特徴に「X抗体」を持つデジモンカードを1枚選ぶ",
                "選擇要進化成的手牌中擁有「X抗體」特徵的數碼寶貝卡",
                "选择要进化成的手牌中拥有“X抗体”特征的数码宝贝卡牌",
        ),
    }
    bt9_110("BT9-110") {
        DELETE_ONE: PromptRef (
            "Choose 1 Digimon without [X Antibody] in its traits to delete",
                "消滅させる、特徴に「X抗体」を持たないデジモンを1体選ぶ",
                "選擇要消滅的1隻未擁有「X抗體」特徵的數碼寶貝",
                "选择要消灭的1只没有“X抗体”特征的数码宝贝",
        ),
        SEC_DELETE: PromptRef (
            "Choose 1 of your opponent's Digimon without [X Antibody] in its traits to delete",
                "消滅させる、特徴に「X抗体」を持たない相手のデジモンを1体選ぶ",
                "選擇要消滅的1隻未擁有「X抗體」特徵的對方數碼寶貝",
                "选择要消灭的1只没有“X抗体”特征的对方数码宝贝",
        ),
    }
    bt9_111("BT9-111") {
        RETURN_PICK: PromptRef (
            "Return up to 7 non-Digi-Egg [X Antibody] cards from this Digimon's digivolution cards to your deck bottom (gain 1 memory each)",
                "このデジモンの進化元からデジタマカード以外の特徴に[X抗体]を持つカードを7枚までデッキの下に戻す（1枚につきメモリー+1）",
                "將此數碼寶貝進化元中至多 7 張數碼蛋卡以外擁有 [X抗體] 特徵的卡片放回卡組下面（每張記憶體+1）",
                "将此数码宝贝进化源中最多 7 张数码蛋卡牌以外拥有 [X抗体] 特征的卡牌放回卡组最下方（每张内存值+1）",
        ),
    }
    ex1_001("EX1-001") {
        ADD_PROMPT: PromptRef (
            "Add 1 Tamer card or 1 Digimon card with [Agumon] in its name among the revealed cards to your hand",
                "オープンしたカードからテイマーカード1枚か名称に「アグモン」を含むデジモンカード1枚を手札に加える",
                "從翻開的卡片中將 1 張馴獸師卡或 1 張名稱包含「亞古獸」的數碼寶貝卡加入手牌",
                "从翻开的卡牌中将1张驯兽师卡牌或1张名称中包含“亚古兽”的数码宝贝卡牌加入手牌",
        ),
    }
    ex1_003("EX1-003") {
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with 3000 DP or less to delete",
                "消滅させるDP3000以下の相手のデジモンを1体選ぶ",
                "選擇要消滅的 1 隻 DP值3000以下的對方數碼寶貝",
                "选择要消灭的 1 只 DP不高于3000的对方数码宝贝",
        ),
    }
    ex1_004("EX1-004") {
        PLAY_GATE: PromptRef (
            "Play 1 [Tai Kamiya] with a play cost of 3 or less from your hand without paying its cost?",
                "自分の手札から登場コスト3以下の「八神太一」1枚をコストを支払わず登場させる？",
                "從我方手牌不需耗費消耗值登場 1 張登場消耗值 3 以下的「八神太一」？",
                "从我方手牌不支付费用登场1张登场费用不高于3的“八神太一”？",
        ),
    }
    ex1_005("EX1-005") {
        PLAY_TAIGA_GATE: PromptRef (
            "If you have no [Taiga] in play, play 1 [Taiga] from your hand without paying its memory cost?",
                "自分の「タイガ」がいないとき、自分の手札から「タイガ」1枚をコストを支払わずに登場させる？",
                "場上不存在我方的「大河」時，從我方手牌中，1 張「大河」不需耗費消耗值登場？",
                "当我方的场上不存在“大河”时，从我方的手牌中不支付费用登场 1 张“大河”？",
        ),
    }
    ex1_007("EX1-007") {
        DELETE_PROMPT: PromptRef (
            "Choose up to 2 of your opponent's Digimon with 3000 DP or less to delete",
                "相手のDP3000以下のデジモンを2体まで選んで消滅させる",
                "選擇要消滅的對方至多 2 隻 DP值3000以下的數碼寶貝",
                "选择要消灭的对方最多2只DP不高于3000的数码宝贝",
        ),
    }
    ex1_008("EX1-008") {
        DELETE_PROMPT: PromptRef (
            "Choose 1 of your opponent's Digimon with 4000 DP or less to delete",
                "DP4000以下の相手のデジモンを1体選んで消滅させる",
                "選擇要消滅的 1 隻DP值4000以下的對方數碼寶貝",
                "选择要消灭的 1 只DP不高于4000的对方数码宝贝",
        ),
    }
    ex1_009("EX1-009") {
        DELETE_PROMPT: PromptRef (
            "Choose 1 of your opponent's Digimon with ＜Blocker＞ to delete",
                "≪ブロッカー≫を持つ相手のデジモンを1体選んで消滅させる",
                "選擇 1 隻擁有《格擋》的對方數碼寶貝消滅",
                "选择 1 只拥有《阻挡者》的对方数码宝贝消灭",
        ),
    }
    ex1_011("EX1-011") {
        ADD_PROMPT: PromptRef (
            "Add 1 Tamer card or 1 Digimon card with [Gabumon] in its name among the revealed cards to your hand",
                "オープンしたカードから、テイマーカードか名称に「ガブモン」を含むデジモンカード1枚を手札に加える",
                "將翻開的卡片中 1 張馴獸師卡或名稱包含「加布獸」的數碼寶貝卡加入手牌",
                "将翻开的卡牌中 1 张驯兽师卡牌或名称中包含“加布兽”的数码宝贝卡牌加入手牌",
        ),
    }
    ex1_012("EX1-012") {
        TRASH_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to trash its bottom digivolution card",
                "一番下の進化元を破棄する相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝，廢除其最下面的1張進化元卡",
                "选择 1 只对方数码宝贝，丢弃其最下方的1张进化源",
        ),
    }
    ex1_015("EX1-015") {
        PLAY_GATE: PromptRef (
            "Play 1 [Matt Ishida] with a play cost of 3 or less from your hand without paying the cost?",
                "自分の手札から登場コスト3以下の「石田ヤマト」1枚をコストを支払わず登場させる？",
                "從我方手牌不需耗費消耗值登場1張登場消耗值3以下的「石田大和」？",
                "从我方手牌不支付费用登场1张登场费用不高于3的“石田大和”？",
        ),
    }
    ex1_018("EX1-018") {
        TRASH_BOTTOM_PROMPT: PromptRef (
            "Choose 1 of your opponent's Digimon to trash its bottom digivolution card",
                "一番下の進化元カードを破棄する相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝，廢除其最下面的進化元",
                "选择 1 只对方数码宝贝，丢弃其最下方的进化源",
        ),
    }
    ex1_021("EX1-021") {
        RETURN_PICK: PromptRef (
            "Return 1 of your opponent's Digimon with an [On Deletion] effect to the bottom of its deck",
                "【消滅時】効果を持つ相手のデジモン1体をデッキの下に戻す",
                "將 1 隻具有【消滅時】效果的對方數碼寶貝放回卡組下面",
                "将 1 只具有【消灭时】效果的对方数码宝贝放回到卡组最下方",
        ),
    }
    ex1_022("EX1-022") {
        SUSPEND_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to suspend",
                "レストさせる相手のデジモンを1体選ぶ",
                "選擇要使其休息的 1 隻對方數碼寶貝",
                "选择要转换为休息状态的 1 只对方数码宝贝",
        ),
    }
    ex1_023("EX1-023") {
        SA_MINUS1_PROMPT: PromptRef (
            "Choose 1 of your opponent's Digimon to gain Security Attack -1 for the turn",
                "このターン、≪セキュリティアタック-1≫を与える相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝，使其於此回合內獲得《安全區攻擊-1》",
                "选择 1 只对方数码宝贝，本回合获得 《安防攻击-1》",
        ),
    }
    ex1_024("EX1-024") {
        ADD_ANGEL: PromptRef (
            "Choose 1 Digimon card with [Angel], [Archangel], or [Three Great Angels] in its traits to add to your hand",
                "特徴に「天使型」か「大天使型」か「三大天使」を持つデジモンカード1枚を選んで手札に加える",
                "選擇 1 張擁有「天使型」或「大天使型」或「三大天使」特徵的數碼寶貝卡加入手牌",
                "选择 1 张拥有“天使型”或“大天使型”或“三大天使”特征的数码宝贝卡牌加入手牌",
        ),
    }
    ex1_026("EX1-026") {
        DEBUFF: PromptRef (
            "If you have 3 or more security cards, choose 1 of your opponent's Digimon to get -2000 DP for the turn",
                "自分のセキュリティが3枚以上のとき、このターンの間DP-2000する相手のデジモンを1体選ぶ",
                "我方安全區有 3 張卡片以上時，選擇對方 1 隻數碼寶貝，使其在這個回合DP值-2000",
                "当我方持有 3 张或更多的安防卡牌时，选择对方 1 只数码宝贝，使其本回合中DP-2000",
        ),
    }
    ex1_030("EX1-030") {
        FIELD_DEBUFF: PromptRef (
            "Choose 1 of your opponent's Digimon to get -3000 DP for the turn",
                "ターン終了まで、DP-3000する相手のデジモンを1体選ぶ",
                "選擇1隻對方數碼寶貝，這個回合DP值-3000",
                "选择1只对方数码宝贝，本回合DP-3000",
        ),
        INHERITED_DEBUFF: PromptRef (
            "Choose 1 of your opponent's Digimon to get -2000 DP for the turn",
                "ターン終了まで、DP-2000する相手のデジモンを1体選ぶ",
                "選擇1隻對方數碼寶貝，這個回合DP值-2000",
                "选择1只对方数码宝贝，本回合DP-2000",
        ),
    }
    ex1_032("EX1-032") {
        TRASH_GATE: PromptRef (
            "Trash the top card of your security stack to unsuspend this Digimon?",
                "自分のセキュリティを上から1枚破棄して、このデジモンをアクティブにする？",
                "從我方安全區最上面廢除 1 張卡片，使此數碼寶貝置為活動狀態？",
                "丢弃我方安防区最上方的 1 张卡牌，将此数码宝贝转换为活跃状态？",
        ),
    }
    ex1_034("EX1-034") {
        SUSPEND_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with 5000 DP or less to suspend",
                "DP5000以下の相手のデジモンを1体選んでレストさせる",
                "選擇要使其休息的對方 1 隻 DP值5000以下的數碼寶貝",
                "选择要转换为休息状态的对方1只DP不高于5000的数码宝贝",
        ),
    }
    ex1_035("EX1-035") {
        DV_GATE: PromptRef (
            "Have this Digimon digivolve into an [Insectoid] trait Digimon card in your hand for its digivolution cost?",
                "このデジモンを、手札の特徴「昆虫型」を持つデジモンカードにコストを支払って進化させる？",
                "讓此數碼寶貝耗費進化消耗值進化成我方手牌中擁有「昆蟲型」特徵的數碼寶貝卡？",
                "将此数码宝贝支付进化费用进化成我方手牌中拥有“昆虫型”特征的数码宝贝卡牌？",
        ),
        DV_TARGET_PICK: PromptRef (
            "Choose 1 [Insectoid] trait Digimon card in your hand to digivolve into for its digivolution cost",
                "コストを支払って進化する、手札の特徴「昆虫型」を持つデジモンカードを1枚選ぶ",
                "選擇要耗費進化消耗值進化成的我方手牌中 1 張擁有「昆蟲型」特徵的數碼寶貝卡",
                "选择要支付进化费用进化成的我方手牌中 1 张拥有“昆虫型”特征的数码宝贝卡牌",
        ),
    }
    ex1_037("EX1-037") {
        SUSPEND_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with 3000 DP or less to suspend",
                "DP3000以下の相手のデジモンを1体選んでレストさせる",
                "選擇要使其休息的對方 1 隻 DP值3000以下的數碼寶貝",
                "选择要转换为休息状态的对方1只DP不高于3000的数码宝贝",
        ),
        SKIP_PICK: PromptRef (
            "Choose 1 of your opponent's suspended Digimon; it won't unsuspend during their next unsuspend phase",
                "次の相手のアクティブフェイズにアクティブにならない、レスト状態の相手のデジモンを1体選ぶ",
                "選擇對方 1 隻休息狀態的數碼寶貝，使其於對方下一個活動階段無法為活動狀態",
                "选择对方1只处于休息状态的数码宝贝，使其于下个对方的激活阶段无法转换为活跃状态",
        ),
    }
    ex1_040("EX1-040") {
        DV_GATE: PromptRef (
            "Digivolve this Digimon into a Digimon card with the Insectoid or Ancient Insect trait in your hand for its digivolution cost?",
                "このデジモンを、自分の手札の特徴に「昆虫型」か「古代昆虫型」を持つデジモンカードにコストを支払って進化させる？",
                "讓此數碼寶貝耗費消耗值進化成我方手牌中擁有「昆蟲型」或「古代昆蟲型」特徵的數碼寶貝卡？",
                "让此数码宝贝支付费用进化成我方手牌中拥有“昆虫型”或“古代昆虫型”特征的数码宝贝卡牌？",
        ),
        DV_TARGET_PICK: PromptRef (
            "Choose 1 Digimon card with the Insectoid or Ancient Insect trait in your hand to digivolve into",
                "進化先となる自分の手札の特徴に「昆虫型」か「古代昆虫型」を持つデジモンカード1枚を選ぶ",
                "選擇我方手牌中要進化成的 1 張擁有「昆蟲型」或「古代昆蟲型」特徵的數碼寶貝卡",
                "选择我方手牌中要进化成的1张拥有“昆虫型”或“古代昆虫型”特征的数码宝贝卡牌",
        ),
    }
    ex1_041("EX1-041") {
        SUSPEND_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with 5000 DP or less to suspend",
                "レストさせるDPが5000以下の相手のデジモンを1体選ぶ",
                "選擇要使其休息的 1 隻DP值5000以下的對方數碼寶貝",
                "选择要转换为休息状态的 1 只DP不高于5000的对方数码宝贝",
        ),
    }
    ex1_042("EX1-042") {
        SUSPEND_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to suspend",
                "レストさせる相手のデジモンを1体選ぶ",
                "選擇要使其休息的 1 隻對方數碼寶貝",
                "选择要转换为休息状态的 1 只对方数码宝贝",
        ),
    }
    ex1_043("EX1-043") {
        UNSUSPEND_GATE: PromptRef (
            "Unsuspend this Digimon?",
                "このデジモンをアクティブにする？",
                "將此數碼寶貝置為活動狀態？",
                "将此数码宝贝转换为活跃状态？",
        ),
    }
    ex1_045("EX1-045") {
        TRASH_GATE: PromptRef (
            "Trash 1 [Machine]/[Cyborg]-trait Digimon card from your hand to draw 2 cards?",
                "手札から特徴に[マシーン型]か[サイボーグ型]を持つデジモンカードを1枚破棄して2枚ドローする？",
                "從手牌廢除 1 張擁有「機械型」或「生化型」特徵的數碼寶貝卡來抽 2 張卡？",
                "从手牌丢弃 1 张拥有“机械型”或“改造型”特征的数码宝贝卡牌来抽 2 张卡？",
        ),
        TRASH_PICK: PromptRef (
            "Choose the Digimon card with the [Machine] or [Cyborg] trait in your hand to trash (then draw 2)",
                "破棄する特徴に[マシーン型]か[サイボーグ型]を持つデジモンカードを手札から1枚選ぶ（その後2枚ドロー）",
                "選擇要廢除的 1 張擁有「機械型」或「生化型」特徵的數碼寶貝卡（之後抽 2 張）",
                "选择要丢弃的 1 张拥有“机械型”或“改造型”特征的数码宝贝卡牌（之后抽 2 张）",
        ),
    }
    ex1_047("EX1-047") {
        TRASH_GATE: PromptRef (
            "Trash 1 [Machine]/[Cyborg]-trait Digimon card from your hand to draw 2 cards?",
                "自分の手札から特徴に「マシーン型」か「サイボーグ型」を持つデジモンカードを1枚破棄して、≪2ドロー≫する？",
                "從我方手牌中廢除 1 張擁有「機械型」或「生化型」特徵的數碼寶貝卡，《2抽》？",
                "从我方的手牌中丢弃 1 张拥有“机械型”或“改造型”特征的数码宝贝卡牌，并《抽2张卡》？",
        ),
        TRASH_PICK: PromptRef (
            "Choose 1 [Machine] or [Cyborg] trait Digimon card in your hand to trash (then ＜Draw 2＞)",
                "特徴に「マシーン型」か「サイボーグ型」を持つデジモンカードを自分の手札から1枚選んで破棄する（その後≪2ドロー≫）",
                "從我方手牌中選擇要廢除的 1 張擁有「機械型」或「生化型」特徵的數碼寶貝卡（之後《2抽》）",
                "从我方的手牌中选择要丢弃的 1 张拥有“机械型”或“改造型”特征的数码宝贝卡牌（此后《抽2张卡》）",
        ),
    }
    ex1_048("EX1-048") {
        REVEAL_GATE: PromptRef (
            "Reveal the top 3 cards of your deck, add 1 level 6 Digimon card with the [Machine] trait among them to your hand, and trash the rest?",
                "自分のデッキの上から3枚をオープンし、特徴に[マシーン型]を持つLv.6のデジモンカード1枚を手札に加え、残りを破棄する？",
                "翻開我方卡組最上面的3張卡片，將其中1張擁有「機械型」特徵的Lv.6數碼寶貝卡加入手牌，並廢除其餘卡片？",
                "翻开我方卡组最上方的3张卡牌，将其中1张拥有“机械型”特征的Lv.6数码宝贝卡牌加入手牌，并丢弃剩余的卡牌？",
        ),
    }
    ex1_049("EX1-049") {
        REVEAL_GATE: PromptRef (
            "Reveal the top 3 cards of your deck to add 1 level 6 Digimon card with the Machine trait among them to your hand (trash the rest)?",
                "自分のデッキの上から3枚をオープンし、その中の特徴に「マシーン型」を持つLv.6のデジモンカード1枚を手札に加える（残りを破棄）？",
                "翻開我方卡組最上面 3 張卡片，將其中 1 張擁有「機械型」特徵的 Lv.6數碼寶貝卡加入手牌（其餘廢除）？",
                "翻开我方卡组最上方的3张卡牌，将其中1张拥有“机械型”特征的Lv.6数码宝贝卡牌加入手牌（其余丢弃）？",
        ),
    }
    ex1_050("EX1-050") {
        REVEAL_GATE: PromptRef (
            "Reveal the top 3 cards of your deck to add 1 level 6 [Machine] trait Digimon card among them to your hand and trash the rest?",
                "自分のデッキの上から3枚オープンし、その中の特徴に「マシーン型」を持つLv.6のデジモンカード1枚を手札に加え、残ったカードを破棄する？",
                "從我方卡組最上面翻開 3 張卡片，將其中 1 張擁有「機械型」特徵的 Lv.6數碼寶貝卡加入手牌，並廢除其餘卡片？",
                "翻开我方卡组最上方的 3 张卡牌，将其中 1 张拥有“机械型”特征的 Lv.6数码宝贝卡牌加入手牌，并丢弃剩余的卡牌？",
        ),
        DELETE_PICK: PromptRef (
            "If this Digimon has the [Machine] trait, choose 1 of your opponent's Digimon with a play cost of 5 or less to delete",
                "このデジモンが特徴に「マシーン型」を持つとき、消滅させる登場コスト5以下の相手のデジモンを1体選ぶ",
                "此數碼寶貝擁有「機械型」特徵時，選擇要消滅的 1 隻登場消耗值5以下的對方數碼寶貝",
                "当此数码宝贝拥有“机械型”特征时，选择要消灭的 1 只登场费用不高于5的对方数码宝贝",
        ),
    }
    ex1_053("EX1-053") {
        DEDIGI_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to ＜De-Digivolve 1＞",
                "≪退化1≫させる相手のデジモンを1体選ぶ",
                "選擇要進行《退化1》的對方數碼寶貝 1 隻",
                "选择要进行《退化1》的对方数码宝贝 1 只",
        ),
    }
    ex1_054("EX1-054") {
        DEDIGI_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to ＜De-Digivolve 1＞",
                "≪退化1≫させる相手のデジモンを1体選ぶ",
                "選擇要進行《退化1》的對方數碼寶貝 1 隻",
                "选择要进行《退化1》的对方数码宝贝 1 只",
        ),
    }
    ex1_058("EX1-058") {
        RETURN_PICK: PromptRef (
            "Choose 1 purple level 4 or lower Digimon card in your trash to return to your hand",
                "手札に戻す紫のLv.4以下のデジモンカードを自分のトラッシュから1枚選ぶ",
                "選擇我方廢卡區中要放回手牌的 1 張紫色 Lv.4以下的數碼寶貝卡",
                "选择我方废弃区中要放回到手牌的1张等级不高于Lv.4的紫色数码宝贝卡牌",
        ),
    }
    ex1_059("EX1-059") {
        SECATK_GATE: PromptRef (
            "Trash 1 card from your hand to give this Digimon ＜Security Attack +1＞ for the turn?",
                "手札を1枚破棄してこのデジモンにこのターン中≪セキュリティアタック+1≫を与える？",
                "廢除我方手牌 1 張，在這個回合，使此數碼寶貝獲得《安全區攻擊+1》？",
                "丢弃我方的 1 张手牌，本回合中，使此数码宝贝获得《安防攻击+1》效果？",
        ),
        DP_GATE: PromptRef (
            "Trash 1 card from your hand to give this Digimon +2000 DP for the turn?",
                "自分の手札を1枚破棄して、このターンの間、このデジモンのDPを+2000する？",
                "廢除我方手牌 1 張，在這個回合，此數碼寶貝的DP值+2000？",
                "丢弃我方的 1 张手牌，本回合中，此数码宝贝的DP+2000？",
        ),
        TRASH_PICK: PromptRef (
            "Choose 1 card in your hand to trash",
                "破棄する手札を1枚選ぶ",
                "選擇要廢除的 1 張手牌",
                "选择要丢弃的 1 张手牌",
        ),
    }
    ex1_060("EX1-060") {
        TRASH_GATE: PromptRef (
            "Trash the top 3 cards of your deck?",
                "自分のデッキの上から3枚を破棄する？",
                "廢除我方卡組最上面的3張卡片？",
                "丢弃我方卡组最上方的3张卡牌？",
        ),
    }
