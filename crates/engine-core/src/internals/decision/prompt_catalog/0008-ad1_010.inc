    ad1_010("AD1-010") {
        EVO_GATE: PromptRef (
            "Digivolve this Digimon into a [Garurumon]-name Digimon card in your hand without paying the cost?",
                "このデジモンを、手札の名称に「ガルルモン」を含むデジモンカードにコストを支払わずに進化させる？",
                "讓此數碼寶貝不需耗費消耗值進化成手牌中名稱含「加魯魯獸」的數碼寶貝卡？",
                "让此数码宝贝不支付费用进化成手牌中名称含“加鲁鲁兽”的数码宝贝卡牌？",
        ),
        EVO_CARD: PromptRef (
            "Choose the [Garurumon]-name Digimon card in your hand to digivolve into",
                "進化先になる、名称に「ガルルモン」を含む手札のデジモンカードを選ぶ",
                "選擇要進化成的、手牌中名稱含「加魯魯獸」的數碼寶貝卡",
                "选择要进化成的、手牌中名称含“加鲁鲁兽”的数码宝贝卡牌",
        ),
    }
    ad1_011("AD1-011") {
        IMPERIAL_GATE: PromptRef (
            "Digivolve this Digimon into a Digimon card with [Imperialdramon] in its name in your hand, with the digivolution cost reduced by 2?",
                "このデジモンを手札の名称に「インペリアルドラモン」を含むデジモンカードに、支払う進化コスト-2で進化させる？",
                "要將此數碼寶貝以進化消耗值 -2 進化成手牌中名稱包含[帝皇龍甲獸]的數碼寶貝卡嗎？",
                "要将此数码宝贝以进化费用 -2 进化成手牌中名称包含[帝皇龙甲兽]的数码宝贝卡牌吗？",
        ),
        IMPERIAL_PICK: PromptRef (
            "Choose the Digimon card with [Imperialdramon] in its name in your hand to digivolve into (cost -2)",
                "進化先となる、手札の名称に「インペリアルドラモン」を含むデジモンカードを選ぶ",
                "選擇要進化成的、手牌中名稱包含[帝皇龍甲獸]的數碼寶貝卡（消耗值 -2）",
                "选择要进化成的、手牌中名称包含[帝皇龙甲兽]的数码宝贝卡牌（费用 -2）",
        ),
    }
    ad1_012("AD1-012") {
        RETARGET_PICK: PromptRef (
            "Choose 1 of your Digimon as the new attack target",
                "新しいアタックの対象となる自分のデジモンを1体選ぶ",
                "選擇作為新攻擊對象的我方數碼寶貝 1 隻",
                "选择作为新攻击目标的我方数码宝贝 1 只",
        ),
        DNA_SET_PROMPT: PromptRef (
            "Choose 2 of your Digimon to DNA digivolve into [Omnimon Alter-S] (they must satisfy its DNA digivolution requirement)",
                "[オメガモン Alter-S]にジョグレス進化させる自分のデジモンを2体選ぶ（そのカードのジョグレス進化条件を満たすこと）",
                "選擇要 合體進化成[奧米加獸 Alter-S]的 2 隻我方數碼寶貝（須滿足該卡的合體進化條件）",
                "选择要 合步进化成[奥米加兽 Alter-S]的 2 只我方数码宝贝（须满足该卡的合步进化条件）",
        ),
        RETURN_PICK: PromptRef (
            "Choose 1 of your opponent's lowest level Digimon to return to the hand (tied candidates)",
                "手札に戻す、最もLv.の低い相手のデジモンを1体選ぶ（同値の候補）",
                "選擇要放回手牌的、對方 Lv. 最低的數碼寶貝 1 隻（同值候補）",
                "选择要放回手牌的、对方 Lv. 最低的数码宝贝 1 只（同值候补）",
        ),
        SELF_UNSUSPEND_GATE: PromptRef (
            "Unsuspend this Digimon (CresGarurumon)?",
                "このデジモン（クーレスガルルモン）をアクティブにする？",
                "要將此數碼寶貝（偃月加魯魯獸）置為活動狀態嗎？",
                "要将此数码宝贝（偃月加鲁鲁兽）转换为活跃状态吗？",
        ),
        GREYMON_UNSUSPEND_PICK: PromptRef (
            "Choose 1 of your Digimon with [Greymon] in its name to unsuspend",
                "アクティブにする、名称に「グレイモン」を含む自分のデジモンを1体選ぶ",
                "選擇要置為活動狀態的、名稱包含[暴龍獸]的我方數碼寶貝 1 隻",
                "选择要转换为活跃状态的、名称包含[暴龙兽]的我方数码宝贝 1 只",
        ),
    }
    ad1_013("AD1-013") {
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with the fewest digivolution cards to delete",
                "消滅させる、最も進化元枚数が少ない相手のデジモンを1体選ぶ",
                "選擇要消滅的進化元卡張數最少的對方數碼寶貝 1 隻",
                "选择要消灭的进化源张数最少的对方数码宝贝 1 只",
        ),
        PLAY_GATE: PromptRef (
            "Play 1 level 5 or lower [Blue Flare]/[Xros Heart] trait Digimon card from this Digimon's \
                 digivolution cards without paying the cost?",
                "このデジモンの進化元から、特徴に「ブルーフレア」/「クロスハート」を持つLv.5以下のデジモン\
                 カード1枚をコストを支払わずに登場させる？",
                "要從此數碼寶貝的進化元中，1 張擁有「藍 Flare」/「Xros Heart」特徵 Lv.5 以下的數碼寶貝卡\
                 不需耗費消耗值登場嗎？",
                "要从此数码宝贝的进化源中，不支付费用登场 1 张拥有“蓝色闪耀”/“Xros Heart”特征且等级不高于 \
                 Lv.5 的数码宝贝卡牌吗？",
        ),
        PLAY_PICK: PromptRef (
            "Choose the level 5 or lower [Blue Flare]/[Xros Heart] trait Digimon card to play without \
                 paying the cost",
                "コストを支払わずに登場させる、特徴に「ブルーフレア」/「クロスハート」を持つLv.5以下の\
                 デジモンカードを1枚選ぶ",
                "選擇要不需耗費消耗值登場的「藍 Flare」/「Xros Heart」特徵 Lv.5 以下數碼寶貝卡",
                "选择要不支付费用登场的“蓝色闪耀”/“Xros Heart”特征且等级不高于 Lv.5 的数码宝贝卡牌",
        ),
    }
    ad1_014("AD1-014") {
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's level 5 or lower Digimon to delete",
                "消滅させるLv.5以下の相手のデジモンを1体選ぶ",
                "選擇要消滅的 Lv.5 以下對方數碼寶貝 1 隻",
                "选择要消灭的等级不高于 Lv.5 的对方数码宝贝 1 只",
        ),
        LOCK_PICK: PromptRef (
            "Choose your opponent's Digimon or Tamers that can't suspend until their turn ends (1 for every 2 of your Tamers' colors)",
                "相手のターン終了まで、レストできなくする相手のデジモン/テイマーを選ぶ（自分のテイマーの色2色ごとに1体）",
                "選擇直到對方回合結束無法休息的對方數碼寶貝/馴獸師（我方馴獸師每 2 種顏色選 1 隻）",
                "选择直到对方的回合结束为止无法转换为休息状态的对方数码宝贝/驯兽师（我方驯兽师每有 2 种颜色选 1 只）",
        ),
        UNSUSPEND_GATE: PromptRef (
            "Unsuspend this Digimon?",
                "このデジモンをアクティブにする？",
                "要將此數碼寶貝置為活動狀態嗎？",
                "要将此数码宝贝转换为活跃状态吗？",
        ),
        INH_LOCK_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon or Tamers that can't suspend until their turn ends",
                "相手のターン終了まで、レストできなくする相手のデジモン/テイマーを1体選ぶ",
                "選擇 1 隻直到對方回合結束無法休息的對方數碼寶貝/馴獸師",
                "选择 1 只直到对方的回合结束为止无法转换为休息状态的对方数码宝贝/驯兽师",
        ),
    }
    ad1_015("AD1-015") {
        DEBUFF_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to get -4000 DP for the turn",
                "ターン終了まで、DP-4000する相手のデジモンを1体選ぶ",
                "選擇在回合結束前 DP 值 -4000 的對方數碼寶貝 1 隻",
                "选择直到回合结束为止 DP -4000 的对方数码宝贝 1 只",
        ),
        PLAY_GATE: PromptRef (
            "Play 1 yellow, black or purple Tamer card with inherited effects from your hand or trash \
                 without paying the cost?",
                "手札/トラッシュから、進化元効果を持つ黄/黒/紫のテイマーカード1枚をコストを支払わずに登場させる？",
                "從手牌或廢卡區不需耗費消耗值登場 1 張持有進化元效果的黃色/黑色/紫色馴獸師卡？",
                "从手牌或废弃区不支付费用登场 1 张拥有进化源效果的黄色/黑色/紫色驯兽师卡牌？",
        ),
        PLACE_GATE: PromptRef (
            "Place 1 [Hybrid] or [Ten Warriors] trait card from your hand under this Digimon or one of \
                 your Tamers, to ＜Draw 2＞?",
                "手札から特徴に「ハイブリッド体」/「十闘士」を持つカード1枚をこのデジモンか自分のテイマーの下に置いて、≪2ドロー≫する？",
                "將手牌中 1 張擁有「混合體」/「十鬥士」特徵的卡片放置在此數碼寶貝或我方馴獸師下面，《2抽》？",
                "将手牌中 1 张拥有“混合体”/“十斗士”特征的卡牌置于此数码宝贝或我方驯兽师下方，《抽2张卡》？",
        ),
        PLACE_PICK: PromptRef (
            "Choose the [Hybrid]/[Ten Warriors] trait card to place from your hand",
                "下に置く「ハイブリッド体」/「十闘士」のカードを手札から1枚選ぶ",
                "選擇要從手牌放置的「混合體」/「十鬥士」特徵卡片",
                "选择要从手牌放置的“混合体”/“十斗士”特征卡牌",
        ),
        PLACE_DEST: PromptRef (
            "Choose where to place it: this Digimon or one of your Tamers",
                "置き先を選ぶ：このデジモンか自分のテイマー",
                "選擇放置目標：此數碼寶貝或我方的馴獸師",
                "选择放置目标：此数码宝贝或我方的驯兽师",
        ),
    }
    ad1_016("AD1-016") {
        DEBUFF_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to get -3000 DP for each of your Digimon and Tamers until their turn ends",
                "相手のターン終了まで、自分のデジモンとテイマー1体ごとにDP-3000する相手のデジモンを1体選ぶ",
                "選擇對方 1 隻數碼寶貝：直到對方回合結束前，我方每有 1 隻數碼寶貝/馴獸師，其DP值-3000",
                "选择对方 1 只数码宝贝：直到对方的回合结束为止，我方每有 1 只数码宝贝/驯兽师，其DP值-3000",
        ),
        DELETE_GATE: PromptRef (
            "Delete 1 of your opponent's Digimon with DP equal to or less than this Digimon?",
                "このデジモンのDP以下の相手のデジモンを1体消滅させる？",
                "要消滅對方 1 隻 DP值低於等於此數碼寶貝的數碼寶貝嗎？",
                "要消灭对方 1 只 DP 不高于此数码宝贝的数码宝贝吗？",
        ),
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with DP equal to or less than this Digimon to delete",
                "消滅させる、このデジモンのDP以下の相手のデジモンを1体選ぶ",
                "選擇要消滅的 DP值低於等於此數碼寶貝的對方數碼寶貝 1 隻",
                "选择要消灭的 DP 不高于此数码宝贝的对方数码宝贝 1 只",
        ),
    }
    ad1_017("AD1-017") {
        COST_GATE: PromptRef (
            "Trash your top or bottom security card to give ALL of your opponent's Digimon -6000 DP for the turn?",
                "自分のセキュリティを上か下から1枚破棄することで、ターン終了まで、相手のデジモン全てをDP-6000する？",
                "從我方安全區上面或下面廢除 1 張卡片，這個回合所有對方數碼寶貝 DP值-6000？",
                "丢弃我方安防区最上方或最下方 1 张卡牌，本回合所有对方数码宝贝 DP-6000？",
        ),
        END_PICK: PromptRef (
            "Trash your security card from the top or the bottom?",
                "セキュリティを上と下のどちらから破棄する？",
                "從安全區的上面還是下面廢除？",
                "从安防区的最上方还是最下方丢弃？",
        ),
        MODE_TOP: PromptRef (
            "Top", "上から", "上面", "最上方",
        ),
        MODE_BOTTOM: PromptRef (
            "Bottom", "下から", "下面", "最下方",
        ),
        DELETE_GATE: PromptRef (
            "Delete 1 of your opponent's lowest DP Digimon?",
                "最もDPの低い相手のデジモン1体を消滅させる？",
                "消滅對方 1 隻 DP 值最低的數碼寶貝？",
                "消灭对方 1 只 DP 最低的数码宝贝？",
        ),
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's lowest DP Digimon to delete",
                "消滅させる最もDPの低い相手のデジモンを1体選ぶ",
                "選擇要消滅的對方 DP 值最低數碼寶貝",
                "选择要消灭的对方 DP 最低数码宝贝",
        ),
        SECA_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to give ＜Security A. -1＞ for the turn",
                "ターン終了まで、≪Sアタック-1≫を与える相手のデジモンを1体選ぶ",
                "選擇這個回合被賦予《S攻擊-1》的對方數碼寶貝",
                "选择本回合被给与《安防攻击-1》的对方数码宝贝",
        ),
        DP_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to get -3000 DP until your turn ends",
                "自分のターン終了まで、DP-3000する相手のデジモンを1体選ぶ",
                "選擇在我方回合結束前 DP值-3000 的對方數碼寶貝",
                "选择直到我方的回合结束为止 DP-3000 的对方数码宝贝",
        ),
    }
    ad1_018("AD1-018") {
        PROTECT_PICK: PromptRef (
            "Choose 1 of your Digimon: your opponent's Digimon's effects won't affect it until their turn ends",
                "相手のターン終了まで、相手のデジモンの効果を受けない自分のデジモンを1体選ぶ",
                "選擇 1 隻我方數碼寶貝：在對方回合結束前，其不受對方數碼寶貝的效果影響",
                "选择 1 只我方数码宝贝：直到对方的回合结束为止，其不受对方数码宝贝的效果影响",
        ),
        DEDIG2_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to ＜De-Digivolve 2＞",
                "≪退化2≫する相手のデジモンを1体選ぶ",
                "選擇要《退化2》的對方數碼寶貝",
                "选择要《退化2》的对方数码宝贝",
        ),
        SEC_DEDIG_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to ＜De-Digivolve 1＞",
                "≪退化1≫する相手のデジモンを1体選ぶ",
                "選擇要《退化1》的對方數碼寶貝",
                "选择要《退化1》的对方数码宝贝",
        ),
        SEC_DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with a play cost of 3 or less to delete",
                "消滅させる登場コスト3以下の相手のデジモンを1体選ぶ",
                "選擇要消滅的登場消耗值 3 以下的對方數碼寶貝",
                "选择要消灭的登场费用不高于 3 的对方数码宝贝",
        ),
    }
    ad1_019("AD1-019") {
        SUSPEND_GATE: PromptRef (
            "Suspend [Matt Ishida & T.K. Takaishi] to play 1 [ADVENTURE] trait card from your hand at a reduced cost?",
                "「石田ヤマト＆高石タケル」をレストさせて、手札から特徴に「アドベンチャー」を持つカード1枚を登場させる？",
                "使「石田大和＆高石岳」休息，從手牌登場 1 張擁有「大冒險」特徵的卡片（消耗值減免）？",
                "将「石田大和＆高石岳」转换为休息状态，从手牌登场 1 张拥有“大冒险”特征的卡牌（费用减免）？",
        ),
        PLAY_PICK: PromptRef (
            "Choose 1 [ADVENTURE] trait card in your hand to play (cost reduced by 1 for every 2 of your Tamers' colors)",
                "登場させる特徴に「アドベンチャー」を持つカードを選ぶ（自分のテイマーの色2色ごとに登場コスト-1）",
                "選擇要登場的擁有「大冒險」特徵的卡片（我方馴獸師每 2 種顏色，登場消耗值 -1）",
                "选择要登场的拥有“大冒险”特征的卡牌（我方的驯兽师每 2 种颜色，登场费用 -1）",
        ),
    }
    ad1_020("AD1-020") {
        PLACE_PICK: PromptRef (
            "Choose up to 2 [Hybrid] trait cards with different colors from your hand or trash to place under this Tamer",
            "手札/トラッシュから色が異なる特徴「ハイブリッド体」を持つカードを2枚まで選び、このテイマーの下に置く",
            "選擇至多 2 張手牌/廢卡區中顏色不同、擁有「混合體」特徵的卡片放置到此馴獸師下面",
            "选择最多 2 张手牌/废弃区中颜色不同、拥有“混合体”特征的卡牌放置到此驯兽师下方",
        ),
        ATTACK_GATE: PromptRef (
            "Attack with this Digimon to have it gain ＜Security A. +1＞ for the attack?",
                "このデジモンでアタックすることで、アタック終了まで≪Sアタック+1≫を得る？",
                "以此數碼寶貝進行攻擊，使其在攻擊結束前獲得《S攻擊+1》？",
                "以此数码宝贝进行攻击，使其在攻击结束前获得《安防攻击+1》？",
        ),
    }
    ad1_021("AD1-021") {
        HOST_PICK: PromptRef (
            "Choose 1 of your Digimon to digivolve",
                "進化させる自分のデジモンを1体選ぶ",
                "選擇要進化的我方數碼寶貝 1 隻",
                "选择要进化的我方数码宝贝 1 只",
        ),
        INTO_PICK: PromptRef (
            "Choose the yellow Digimon card with [Greymon] in its name in your hand to digivolve into (cost reduced by 3)",
                "進化先になる、手札の名称に「グレイモン」を含む黄のデジモンカードを選ぶ（進化コスト-3）",
                "選擇要進化成的手牌中名稱包含「暴龍獸」的黃色數碼寶貝卡（進化消耗值 -3）",
                "选择要进化成的手牌中名称包含“暴龙兽”的黄色数码宝贝卡牌（进化费用 -3）",
        ),
        MARCUS_PICK: PromptRef (
            "Choose 1 of your [Marcus Damon]s — for the turn it is also treated as a 6000 DP Digimon, gains ＜Rush＞ and can't digivolve",
                "ターン終了まで、デジモン・DP6000としても扱い、≪速攻≫を得て進化できなくなる自分の「大門大」を1体選ぶ",
                "選擇我方 1 隻「大門大」，直到回合結束前，也視為 DP 6000 的數碼寶貝、獲得《速攻》且無法進化",
                "选择我方 1 张“大门大”，直到回合结束为止，也视为 DP 6000 的数码宝贝、获得《速攻》且无法进化",
        ),
        ATTACKER_PICK: PromptRef (
            "Choose 1 of your Digimon to attack",
                "アタックする自分のデジモンを1体選ぶ",
                "選擇要進行攻擊的我方數碼寶貝 1 隻",
                "选择要进行攻击的我方数码宝贝 1 只",
        ),
    }
    ad1_022("AD1-022") {
        SUSPEND_GATE: PromptRef (
            "Suspend [Izzy Izumi & Tai Kamiya] to digivolve 1 of your Digimon into an [ADVENTURE] trait Digimon card in your hand?",
                "「泉光子郎＆八神太一」をレストさせて、自分のデジモン1体を手札の特徴に「アドベンチャー」を持つデジモンカードに進化させる？",
                "使「泉光子郎＆八神太一」休息，使我方 1 隻數碼寶貝進化成手牌中擁有「大冒險」特徵的數碼寶貝卡？",
                "将「泉光子郎＆八神太一」转换为休息状态，使我方 1 只数码宝贝进化成手牌中拥有“大冒险”特征的数码宝贝卡牌？",
        ),
        HOST_PICK: PromptRef (
            "Choose 1 of your Digimon to digivolve into an [ADVENTURE] trait Digimon card in your hand",
                "手札の特徴に「アドベンチャー」を持つデジモンカードに進化させる自分のデジモンを1体選ぶ",
                "選擇要進化成手牌中擁有「大冒險」特徵數碼寶貝卡的我方數碼寶貝",
                "选择要进化成手牌中拥有“大冒险”特征数码宝贝卡牌的我方数码宝贝",
        ),
        INTO_PICK: PromptRef (
            "Choose the [ADVENTURE] trait Digimon card in your hand to digivolve into (cost reduced by 1 for every 2 of your Tamers' colors)",
                "進化先になる特徴に「アドベンチャー」を持つデジモンカードを選ぶ（自分のテイマーの色2色ごとに進化コスト-1）",
                "選擇要進化成的擁有「大冒險」特徵的數碼寶貝卡（我方馴獸師每 2 種顏色，進化消耗值 -1）",
                "选择要进化成的拥有“大冒险”特征的数码宝贝卡牌（我方的驯兽师每 2 种颜色，进化费用 -1）",
        ),
    }
    ad1_023("AD1-023") {
        PLACE_PICK: PromptRef (
            "Choose up to 2 [Hybrid] trait cards with different colors from your hand or trash to place under this Tamer",
            "手札/トラッシュから色が異なる特徴「ハイブリッド体」を持つカードを2枚まで選び、このテイマーの下に置く",
            "選擇至多 2 張手牌/廢卡區中顏色不同、擁有「混合體」特徵的卡片放置到此馴獸師下面",
            "选择最多 2 张手牌/废弃区中颜色不同、拥有“混合体”特征的卡牌放置到此驯兽师下方",
        ),
        PREVENT_GATE: PromptRef (
            "Add your top security card to the hand so this Digimon doesn't leave?",
                "自分のセキュリティを上から1枚手札に加えることで、このデジモンを離れないようにする？",
                "從我方安全區最上面將 1 張卡片加入手牌，使此數碼寶貝不離場？",
                "从我方安防区最上方将 1 张卡牌加入手牌，使此数码宝贝不离场？",
        ),
    }
    ad1_024("AD1-024") {
        RETURN_LOWEST_PICK: PromptRef (
            "Choose 1 of your opponent's lowest DP Digimon to return to the bottom of the deck",
                "デッキの下に戻す、最もDPの低い相手のデジモンを1体選ぶ",
                "選擇要放回卡組下面的 DP 值最低的對方數碼寶貝 1 隻",
                "选择要放回卡组最下方的 DP 最低的对方数码宝贝 1 只",
        ),
        SUSPEND_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to suspend",
                "レストさせる相手のデジモンを1体選ぶ",
                "選擇要使其休息的對方數碼寶貝 1 隻",
                "选择要转换为休息状态的对方数码宝贝 1 只",
        ),
        UNSUSPEND_ALONE_GATE: PromptRef (
            "Unsuspend this Digimon?",
                "このデジモンをアクティブにする？",
                "要將此數碼寶貝置為活動狀態嗎？",
                "要将此数码宝贝转换为活跃状态吗？",
        ),
        BOTTOM_PICK: PromptRef (
            "Choose 1 of your opponent's suspended Digimon to return to the bottom of the deck",
                "デッキの下に戻す、レスト状態の相手のデジモンを1体選ぶ",
                "選擇要放回卡組下面的 1 隻休息狀態的對方數碼寶貝",
                "选择要放回卡组最下方的休息状态的对方数码宝贝 1 只",
        ),
    }
    ad1_025("AD1-025") {
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to delete",
                "消滅させる相手のデジモンを1体選ぶ",
                "選擇要消滅的對方數碼寶貝 1 隻",
                "选择要消灭的对方数码宝贝 1 只",
        ),
        OPTION_TRASH_PICK: PromptRef (
            "Choose 1 of your opponent's Option cards in the battle area to trash",
                "破棄するバトルエリアの相手のオプションカードを1枚選ぶ",
                "選擇要廢除的對方戰鬥區的行動卡 1 張",
                "选择要丢弃的对方战斗区中的选项卡牌 1 张",
        ),
    }
    bt1_010("BT1-010") {
        PICK_TAMER: PromptRef (
            "Add 1 Tamer card from the revealed cards to your hand",
                "オープンした中からテイマーカードを1枚手札に加える",
                "將翻開的卡片中 1 張馴獸師卡加入手牌",
                "将翻开的卡牌中 1 张驯兽师卡牌加入手牌",
        ),
    }
    bt1_011("BT1-011") {
        RETURN_AGUMON: PromptRef (
            "Return 1 Digimon card with [Agumon] in its name from your trash to your hand",
                "名称に「アグモン」を含むデジモンカードを1枚トラッシュから手札に戻す",
                "將 1 張名稱含有「亞古獸」的數碼寶貝卡從廢卡區放回手牌",
                "将 1 张名称包含“亚古兽”的数码宝贝卡牌从废弃区放回手牌",
        ),
    }
    bt1_017("BT1-017") {
        GRANT_SA: PromptRef (
            "Choose 1 of your Digimon to gain <Security Attack +1> for the turn",
                "ターン終了まで≪セキュリティアタック+1≫を得る自分のデジモンを1体選ぶ",
                "選擇 1 隻我方數碼寶貝，獲得《安全區攻擊+1》直到回合結束",
                "选择 1 只我方数码宝贝，获得《安防攻击+1》直到回合结束",
        ),
    }
    bt1_023("BT1-023") {
        DELETE_BLOCKER: PromptRef (
            "Choose 1 of your opponent's Digimon with <Blocker> to delete",
                "消滅させる≪ブロッカー≫を持つ相手のデジモンを1体選ぶ",
                "選擇要消滅的 1 隻擁有《格擋》的對方數碼寶貝",
                "选择要消灭的 1 只拥有《阻挡者》的对方数码宝贝",
        ),
    }
    bt1_036("BT1-036") {
        UNSUSPEND_PROMPT: PromptRef (
            "Choose 1 of your Digimon to unsuspend",
                "アクティブにする自分のデジモンを1体選ぶ",
                "選擇要置為活動狀態的我方 1 隻數碼寶貝",
                "选择要转换为活跃状态的我方的 1 只数码宝贝",
        ),
    }
    bt1_039("BT1-039") {
        UNSUSPEND_GATE: PromptRef (
            "Trash 3 cards from your hand to unsuspend this Digimon?",
                "手札を3枚破棄してこのデジモンをアクティブにする？",
                "廢除 3 張手牌以將此數碼寶貝置為活動狀態？",
                "丢弃 3 张手牌以将此数码宝贝转换为活跃状态？",
        ),
        TRASH_PICK: PromptRef (
            "Choose 3 cards in your hand to trash",
                "破棄する手札を3枚選ぶ",
                "選擇 3 張手牌廢除",
                "选择 3 张手牌丢弃",
        ),
    }
    bt1_043("BT1-043") {
        TRASH_4_PROMPT: PromptRef (
            "Choose 1 of your opponent's Digimon to trash its bottom 4 digivolution cards",
                "進化元を下から4枚破棄する相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝，廢除其最下面 4 張進化元卡",
                "选择 1 只对方数码宝贝，丢弃其最下方 4 张进化源",
        ),
    }
    bt1_044("BT1-044") {
        PLAY_UNDER_PROMPT: PromptRef (
            "Choose a level 4 or lower digivolution card under this Digimon to play as a new Digimon",
                "このデジモンの下にあるLv.4以下のデジモンカードを1枚選び、別のデジモンとして登場させる",
                "選擇此數碼寶貝下面 1 張 Lv.4 以下進化元，作為新數碼寶貝登場",
                "选择此数码宝贝下方 1 张 等级不高于 Lv.4 的进化源，作为新数码宝贝登场",
        ),
    }
    bt1_054("BT1-054") {
        DEBUFF_PROMPT: PromptRef (
            "Choose 1 of your opponent's Digimon to get -2000 DP for the turn",
                "ターン終了までDP-2000する相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝，這個回合DP值-2000",
                "选择 1 只对方数码宝贝，本回合DP-2000",
        ),
    }
    bt1_055("BT1-055") {
        DEBUFF_PROMPT: PromptRef (
            "Choose 1 of your opponent's Digimon to get -3000 DP for the turn",
                "ターン終了までDP-3000する相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝，這個回合 DP值-3000",
                "选择 1 只对方数码宝贝，本回合 DP-3000",
        ),
    }
    bt1_056("BT1-056") {
        PLAY_TINKERMON_GATE: PromptRef (
            "Play 1 [Tinkermon] from your hand or trash without paying the cost?",
                "手札かトラッシュから[ティンカーモン]を1枚コストを支払わずに登場させる？",
                "從手牌或廢卡區不需耗費消耗值登場 1 張「叮克獸」？",
                "从手牌或废弃区不支付费用登场 1 张“汀克兽”？",
        ),
    }
    bt1_061("BT1-061") {
        DEBUFF_PROMPT: PromptRef (
            "Choose 2 of your opponent's Digimon to each get -3000 DP for the turn",
                "ターン終了までそれぞれDP-3000する相手のデジモンを2体選ぶ",
                "選擇 2 隻對方數碼寶貝，這個回合各 DP值-3000",
                "选择 2 只对方数码宝贝，本回合各 DP-3000",
        ),
    }
    bt1_062("BT1-062") {
        DEBUFF_PROMPT: PromptRef (
            "Choose 1 of your opponent's Digimon to get -8000 DP for the turn",
                "ターン終了までDP-8000する相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝，這個回合 DP值-8000",
                "选择 1 只对方数码宝贝，本回合 DP-8000",
        ),
    }
    bt1_066("BT1-066") {
        SUSPEND_PROMPT: PromptRef (
            "Choose 1 of your opponent's Digimon with 3000 DP or less to suspend",
                "DP3000以下の相手のデジモンを1体レストさせる",
                "選擇 1 隻DP值3000以下的對方數碼寶貝使其休息",
                "选择 1 只DP不高于3000的对方数码宝贝转换为休息状态",
        ),
    }
    bt1_070("BT1-070") {
        SUSPEND_PROMPT: PromptRef (
            "Choose 1 of your opponent's Digimon to suspend",
                "レストさせる相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝休息",
                "选择 1 只对方数码宝贝转换为休息状态",
        ),
    }
    bt1_078("BT1-078") {
        DIGIVOLVE_PROMPT: PromptRef (
            "Choose a revealed level 6 green Digimon to digivolve into without paying the cost (or decline)",
                "コストを支払わず進化するオープンしたLv.6の緑のデジモンを選ぶ（しなくてもよい）",
                "選擇要不需耗費消耗值進化成的翻開 Lv.6 綠色數碼寶貝（可不選）",
                "选择要不支付费用进化成的翻开 Lv.6 绿色数码宝贝（可不选）",
        ),
    }
    bt1_079("BT1-079") {
        SUSPEND_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon without ＜Blocker＞ to suspend",
                "レストさせる≪ブロッカー≫を持たない相手のデジモンを1体選ぶ",
                "選擇 1 隻沒有《格擋》的對方數碼寶貝使其休息",
                "选择 1 只没有《阻挡者》的对方数码宝贝将其转换为休息状态",
        ),
    }
    bt1_081("BT1-081") {
        UNSUSPEND_GATE: PromptRef (
            "Decrease your memory by 3 to unsuspend this Digimon?",
                "メモリーを-3することで、このデジモンをアクティブにする？",
                "記憶體-3，將此數碼寶貝置為活動狀態？",
                "内存值-3，将此数码宝贝转换为活跃状态？",
        ),
    }
    bt1_082("BT1-082") {
        SUSPEND_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to suspend",
                "レストさせる相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝使其休息",
                "选择 1 只对方数码宝贝将其转换为休息状态",
        ),
    }
    bt1_084("BT1-084") {
        CHOOSE_PROMPT: PromptRef (
            "Choose 1 of your opponent's Digimon; all of their Digimon sharing its name are deleted",
                "相手のデジモンを1体選ぶ。同じ名前を持つ相手のデジモンをすべて消滅させる",
                "選擇 1 隻對方數碼寶貝；對方所有同名數碼寶貝都將被消滅",
                "选择 1 只对方数码宝贝；对方所有同名数码宝贝都将被消灭",
        ),
        UNSUSPEND_GATE: PromptRef (
            "Return 1 of this Digimon's level 6 digivolution cards to your hand to unsuspend it?",
                "このデジモンのLv.6の進化元を1枚手札に戻してアクティブにする？",
                "將此數碼寶貝的 1 張 Lv.6 進化元放回手牌以將其置為活動狀態？",
                "将此数码宝贝的 1 张 Lv.6 进化源放回手牌以将其转换为活跃状态？",
        ),
        RETURN_PICK: PromptRef (
            "Choose a level 6 digivolution card to return to your hand",
                "手札に戻すLv.6の進化元を1枚選ぶ",
                "選擇要放回手牌的 1 張 Lv.6 進化元",
                "选择要放回手牌的 1 张 Lv.6 进化源",
        ),
    }
    bt1_086("BT1-086") {
        SUSPEND_GATE: PromptRef (
            "Suspend this Tamer to trash the bottom digivolution card of an opponent's Digimon?",
                "このテイマーをレストさせることで、相手のデジモン1体の一番下の進化元を破棄する？",
                "使此馴獸師休息，廢除對方 1 隻數碼寶貝最下面的進化元？",
                "将此驯兽师转换为休息状态，丢弃对方 1 只数码宝贝最下方的进化源？",
        ),
        TARGET_PICK: PromptRef (
            "Choose an opponent's Digimon to lose its bottom digivolution card",
                "一番下の進化元を失う相手のデジモンを1体選ぶ",
                "選擇要失去最下面進化元的對方數碼寶貝",
                "选择要失去最下方进化源的对方数码宝贝",
        ),
    }
    bt1_087("BT1-087") {
        REVEAL_PICK: PromptRef (
            "Choose 1 card in your security stack to reveal and add to your hand",
                "手札に加える、オープンするセキュリティのカードを1枚選ぶ",
                "選擇要翻開並加入手牌的 1 張安全區卡片",
                "选择要翻开并加入手牌的 1 张安防卡牌",
        ),
    }
    bt1_088("BT1-088") {
        SUSPEND_GATE: PromptRef (
            "Suspend this Tamer to reveal the top card of your deck?",
                "このテイマーをレストさせることで、デッキの上のカードを1枚オープンする？",
                "使此馴獸師休息，翻開卡組最上面的 1 張卡片？",
                "将此驯兽师转换为休息状态，翻开卡组最上方的 1 张卡片？",
        ),
    }
    bt1_089("BT1-089") {
        SUSPEND_GATE: PromptRef (
            "Suspend this Tamer to hatch a Digi-Egg or move a Digimon from breeding to battle?",
                "このテイマーをレストさせることで、デジタマを孵化するか、育成エリアのデジモンを1体バトルエリアに移動する？",
                "使此馴獸師休息，孵化 1 張數碼蛋卡，或將育成區的 1 隻數碼寶貝移動到戰鬥區？",
                "将此驯兽师转换为休息状态，孵化 1 张数码蛋卡牌，或将养成区的 1 只数码宝贝移动到战斗区？",
        ),
        MODE_PROMPT: PromptRef (
            "Choose: hatch a Digi-Egg, or move a level 3 or higher Digimon from breeding to battle",
                "選ぶ：デジタマを孵化する／育成エリアのLv.3以上のデジモンをバトルエリアに移動する",
                "選擇：孵化數碼蛋／將育成區 Lv.3 以上的數碼寶貝移動到戰鬥區",
                "选择：孵化数码蛋／将养成区 Lv.3或更高等级的数码宝贝移动到战斗区",
        ),
        MODE_HATCH: PromptRef (
            "Hatch a Digi-Egg",
                "デジタマを孵化する",
                "孵化數碼蛋",
                "孵化数码蛋",
        ),
        MODE_MOVE: PromptRef (
            "Move a Digimon to battle",
                "デジモンをバトルエリアに移動する",
                "將數碼寶貝移動到戰鬥區",
                "将数码宝贝移动到战斗区",
        ),
    }
    bt1_091("BT1-091") {
        PIERCING_PICK: PromptRef (
            "Choose 1 of your Digimon to gain ＜Piercing＞ for the turn",
                "ターン終了まで≪貫通≫を得る自分のデジモンを1体選ぶ",
                "選擇 1 隻我方數碼寶貝，獲得《貫通》直到回合結束",
                "选择 1 只我方的数码宝贝，获得《贯通》直到回合结束",
        ),
    }
    bt1_092("BT1-092") {
        DP_PICK: PromptRef (
            "Choose 1 of your Digimon to get +2000 DP for the turn",
                "ターン終了までDPが+2000される自分のデジモンを1体選ぶ",
                "選擇 1 隻我方數碼寶貝，這個回合 DP值+2000",
                "选择 1 只我方数码宝贝，本回合 DP+2000",
        ),
    }
    bt1_093("BT1-093") {
        TORNADO_PICK: PromptRef (
            "Choose 1 of your Digimon to get +2000 DP and ＜Security Attack +1＞ for the turn",
                "ターン終了までDP+2000と≪セキュリティアタック+1≫を得る自分のデジモンを1体選ぶ",
                "選擇我方 1 隻數碼寶貝，這個回合DP值+2000並獲得《安全區攻擊+1》",
                "选择我方 1 只数码宝贝，本回合DP+2000并获得《安防攻击+1》",
        ),
    }
    bt1_094("BT1-094") {
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with ＜Blocker＞ to delete",
                "消滅させる≪ブロッカー≫を持つ相手のデジモンを1体選ぶ",
                "選擇 1 隻具有《格擋》的對方數碼寶貝消滅",
                "选择 1 只具有《阻挡者》的对方数码宝贝消灭",
        ),
    }
    bt1_095("BT1-095") {
        PICK_MAIN: PromptRef (
            "Choose 1 of your Digimon to unsuspend and gain ＜Blocker＞ until the end of your opponent's next turn",
                "アクティブにし、次の相手のターン終了まで≪ブロッカー≫を得る自分のデジモンを1体選ぶ",
                "選擇 1 隻我方數碼寶貝置為活動狀態，並在下一個對方回合結束前獲得《格擋》",
                "选择 1 只我方数码宝贝转换为活跃状态，并在下个对方的回合结束前获得《阻挡者》",
        ),
        PICK_SECURITY: PromptRef (
            "Choose 1 of your Digimon to unsuspend and gain ＜Blocker＞ for the turn",
                "アクティブにし、ターン終了まで≪ブロッカー≫を得る自分のデジモンを1体選ぶ",
                "選擇 1 隻我方數碼寶貝置為活動狀態，並在這個回合獲得《格擋》",
                "选择 1 只我方数码宝贝转换为活跃状态，并在本回合获得《阻挡者》",
        ),
    }
    bt1_096("BT1-096") {
        DP_PICK: PromptRef (
            "Choose 1 of your Digimon to get +3000 DP for the turn",
                "ターン終了までDPが+3000される自分のデジモンを1体選ぶ",
                "選擇我方 1 隻數碼寶貝，這個回合DP值+3000",
                "选择我方 1 只数码宝贝，本回合DP+3000",
        ),
    }
    bt1_098("BT1-098") {
        JAMMING_PICK: PromptRef (
            "Choose 1 of your Digimon to gain ＜Jamming＞ for the turn",
                "ターン終了まで≪ジャミング≫を得る自分のデジモンを1体選ぶ",
                "選擇 1 隻我方數碼寶貝，獲得《干擾》直到回合結束",
                "选择 1 只我方数码宝贝，获得《干扰》直到回合结束",
        ),
    }
    bt1_099("BT1-099") {
        TRASH_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to trash all digivolution cards under it",
                "進化元をすべて破棄する相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝，廢除其下面所有進化元",
                "选择 1 只对方数码宝贝，丢弃其下方所有进化源",
        ),
    }
    bt1_103("BT1-103") {
        BLOCKER_PICK: PromptRef (
            "Choose 1 of your Digimon to gain ＜Blocker＞ until the end of your opponent's next turn",
                "次の相手のターン終了まで≪ブロッカー≫を得る自分のデジモンを1体選ぶ",
                "選擇 1 隻我方數碼寶貝，在下一個對方回合結束前獲得《格擋》",
                "选择 1 只我方的数码宝贝，在下个对方的回合结束前获得《阻挡者》",
        ),
    }
    bt1_104("BT1-104") {
        DEBUFF_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to get -2000 DP for the turn",
                "ターン終了までDPが-2000される相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝，這個回合 DP值-2000",
                "选择 1 只对方数码宝贝，本回合 DP-2000",
        ),
    }
    bt1_105("BT1-105") {
        TARGET_PROMPT: PromptRef (
            "Choose 1 of your opponent's Digimon; its original DP becomes 3000",
                "相手のデジモンを1体選ぶ。その元々のDPを3000にする",
                "選擇 1 隻對方數碼寶貝；其原始DP值變為 3000",
                "选择 1 只对方数码宝贝；其原本 DP 变为 3000",
        ),
    }
    bt1_106("BT1-106") {
        DEBUFF_PROMPT: PromptRef (
            "Choose 1 of your opponent's Digimon to get -7000 DP this turn",
                "このターンの間、DP-7000する相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝，這個回合 DP值-7000",
                "选择 1 只对方数码宝贝，本回合 DP-7000",
        ),
    }
    bt1_108("BT1-108") {
        BUFF_PROMPT: PromptRef (
            "Choose 1 of your Digimon to get +3000 DP this turn",
                "このターン中DP+3000する自分のデジモンを1体選ぶ",
                "選擇我方 1 隻數碼寶貝，這個回合DP值+3000",
                "选择我方 1 只数码宝贝，本回合DP+3000",
        ),
        SUSPEND_PROMPT: PromptRef (
            "Choose 1 of your opponent's Digimon to suspend",
                "レストさせる相手のデジモンを1体選ぶ",
                "選擇要使其休息的 1 隻對方數碼寶貝",
                "选择要转换为休息状态的 1 只对方数码宝贝",
        ),
    }
    bt1_110("BT1-110") {
        SUSPEND_PROMPT: PromptRef (
            "Choose 1 of your opponent's Digimon to suspend",
                "レストさせる相手のデジモンを1体選ぶ",
                "選擇要使其休息的 1 隻對方數碼寶貝",
                "选择要转换为休息状态的 1 只对方数码宝贝",
        ),
    }
    bt1_111("BT1-111") {
        MODE_PROMPT: PromptRef (
            "Choose how to suspend your opponent's Digimon",
                "相手のデジモンをレストさせる方法を選ぶ",
                "選擇使對方數碼寶貝休息的方式",
                "选择将对方数码宝贝转换为休息状态的方式",
        ),
        SUSPEND_ONE_PROMPT: PromptRef (
            "Choose 1 of your opponent's Digimon to suspend",
                "レストさせる相手のデジモンを1体選ぶ",
                "選擇要使其休息的 1 隻對方數碼寶貝",
                "选择要转换为休息状态的 1 只对方数码宝贝",
        ),
        SUSPEND_TWO_PROMPT: PromptRef (
            "Choose 2 of your opponent's Digimon with 5000 DP or less to suspend",
                "レストさせるDP5000以下の相手のデジモンを2体選ぶ",
                "選擇要使其休息的 2 隻DP值5000以下的對方數碼寶貝",
                "选择要转换为休息状态的 2 只DP不高于5000的对方数码宝贝",
        ),
        MODE_SUSPEND_ONE: PromptRef (
            "Suspend 1 opponent Digimon",
                "相手のデジモン1体をレストさせる",
                "使對方1隻數碼寶貝休息",
                "将对方1只数码宝贝转换为休息状态",
        ),
        MODE_SUSPEND_TWO: PromptRef (
            "Suspend 2 opponent Digimon with 5000 DP or less",
                "DP5000以下の相手のデジモン2体をレストさせる",
                "使對方2隻DP值5000以下的數碼寶貝休息",
                "将对方2只DP不高于5000的数码宝贝转换为休息状态",
        ),
    }
    bt1_112("BT1-112") {
        GRANT_PROMPT: PromptRef (
            "Choose 1 of your Digimon to gain \"When this Digimon deletes an opponent's Digimon in battle and survives, unsuspend it.\" this turn",
                "「このデジモンがバトルで相手のデジモンだけを消滅させたとき、このデジモンをアクティブにする。」の効果を得る自分のデジモンを1体選ぶ",
                "選擇 1 隻我方數碼寶貝，這個回合獲得「此數碼寶貝在對戰階段只消滅對方數碼寶貝時，將此數碼寶貝置為活動狀態。」的效果",
                "选择 1 只我方的数码宝贝，本回合获得“当此数码宝贝在战斗中仅有对方的数码宝贝被消灭时，将此数码宝贝转换为活跃状态”的效果",
        ),
    }
    bt1_113("BT1-113") {
        RESTRICT_PROMPT: PromptRef (
            "Choose 1 of your opponent's Digimon that can't attack or block until the end of their next turn",
                "次の相手のターン終了時までアタックもブロックもできなくする相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝，在下一個對方回合結束前無法攻擊或格擋",
                "选择 1 只对方数码宝贝，在下个对方的回合结束前无法攻击或阻挡",
        ),
    }
    bt10_008("BT10-008") {
        GROUP_XROS_HEART_DIGIMON: HeadingRef (
            "Digimon card with [Xros Heart] in their traits",
                "特徴に「クロスハート」を持つデジモンカード",
                "擁有「Xros Heart」特徵的數碼寶貝卡",
                "拥有“Xros Heart”特征的数码宝贝卡牌",
        ),
        GROUP_XROS_HEART_TAMER: HeadingRef (
            "Tamer card with [Xros Heart] in their traits",
                "特徴に「クロスハート」を持つテイマーカード",
                "擁有「Xros Heart」特徵的馴獸師卡",
                "拥有“Xros Heart”特征的驯兽师卡牌",
        ),
        DIGIMON_PICK: PromptRef (
            "Add 1 revealed [Xros Heart] Digimon card to your hand",
                "オープンしたカードから、特徴に「クロスハート」を持つデジモンカードを1枚手札に加える",
                "從翻開的卡片中選擇 1 張擁有「Xros Heart」特徵的數碼寶貝卡加入手牌",
                "从翻开的卡牌中选择 1 张拥有“Xros Heart”特征的数码宝贝卡牌加入手牌",
        ),
        TAMER_PICK: PromptRef (
            "Add 1 revealed [Xros Heart] Tamer card to your hand",
                "オープンしたカードから、特徴に「クロスハート」を持つテイマーカードを1枚手札に加える",
                "從翻開的卡片中選擇 1 張擁有「Xros Heart」特徵的馴獸師卡加入手牌",
                "从翻开的卡牌中选择 1 张拥有“Xros Heart”特征的驯兽师卡牌加入手牌",
        ),
    }
    bt10_009("BT10-009") {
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
        EOA_GATE: PromptRef (
            "Place all of this Digimon's digivolution cards under 1 of your Tamers to unsuspend 1 of your Tamers and delete this Digimon?",
                "このデジモンの下のすべての進化元を自分のテイマー1体の下に置き、自分のテイマー1体をアクティブにしてこのデジモンを消滅させる？",
                "將此數碼寶貝的進化元全數放置在我方 1 隻馴獸師下面，將我方 1 隻馴獸師置為活動狀態並消滅此數碼寶貝？",
                "将此数码宝贝的所有进化源置于我方 1 张驯兽师的下方，将我方 1 张驯兽师转换为活跃状态并消灭此数码宝贝？",
        ),
        EOA_DEST_TAMER: PromptRef (
            "Choose 1 of your Tamers to place all digivolution cards under",
                "すべての進化元を下に置く自分のテイマーを1体選ぶ",
                "選擇要將進化元全數放置在其下面的我方馴獸師",
                "选择要将所有进化源置于其下方的我方驯兽师",
        ),
        EOA_UNSUSPEND_TAMER: PromptRef (
            "Choose 1 of your Tamers to unsuspend",
                "アクティブにする自分のテイマーを1体選ぶ",
                "選擇要置為活動狀態的 1 隻我方馴獸師",
                "选择要转换为活跃状态的 1 张我方驯兽师",
        ),
    }
    bt10_012("BT10-012") {
        PLACE_GATE: PromptRef (
            "Place 1 Digimon card with [Xros Heart] in its traits from your hand or from under one of your Tamers under this Digimon as its bottom digivolution card?",
                "自分の手札かテイマーの下から、特徴に「クロスハート」を持つデジモンカード1枚をこのデジモンの進化元の下に置く？",
                "從我方手牌中或馴獸師下面，將 1 張擁有「Xros Heart」特徵的數碼寶貝卡放置在此數碼寶貝的進化元下面？",
                "从我方的手牌或驯兽师下方，将 1 张拥有“Xros Heart”特征的数码宝贝卡牌置于此数码宝贝的进化源最下方？",
        ),
        PLACE_PICK: PromptRef (
            "Choose a Digimon card with [Xros Heart] in its traits (from your hand or under one of your Tamers) to place under this Digimon as its bottom digivolution card",
                "このデジモンの進化元の下に置く、特徴に「クロスハート」を持つデジモンカード（自分の手札かテイマーの下）を1枚選ぶ",
                "選擇 1 張擁有「Xros Heart」特徵的數碼寶貝卡（我方手牌中或馴獸師下面）放置在此數碼寶貝的進化元下面",
                "选择 1 张拥有“Xros Heart”特征的数码宝贝卡牌（我方的手牌或驯兽师下方）置于此数码宝贝的进化源最下方",
        ),
        RETURN_PICK: PromptRef (
            "Return 2 cards with [Xros Heart] in their traits from your trash to your hand",
                "自分のトラッシュから特徴に「クロスハート」を持つカードを2枚手札に戻す",
                "從我方廢卡區將 2 張擁有「Xros Heart」特徵的卡片放回手牌",
                "从我方的废弃区将 2 张拥有“Xros Heart”特征的卡牌放回到手牌中",
        ),
    }
    bt10_013("BT10-013") {
        MAT_SAVE_GATE: PromptRef (
            "＜Material Save 3＞: this Digimon would be deleted — place the DigiXros requirement cards among its digivolution cards under 1 of your Tamers?",
                "≪マテリアルセーブ3≫：このデジモンが消滅するとき、このデジモンのデジクロス条件にある進化元のカードを自分のテイマー1体の下に置く？",
                "《儲存資料3》：此數碼寶貝將消滅時，要將在此數碼寶貝的數碼合體條件中的進化元卡放置在我方 1 隻馴獸師下面嗎？",
                "《素材保存3》：当此数码宝贝将要被消灭时，要将此数码宝贝的数码合体条件中的进化源卡牌置于我方 1 张驯兽师的下方吗？",
        ),
        MAT_SAVE_PROMPT: PromptRef (
            "＜Material Save 3＞: choose the DigiXros requirement cards among this Digimon's digivolution cards to place under 1 of your Tamers",
                "≪マテリアルセーブ3≫：自分のテイマー1体の下に置く、このデジモンのデジクロス条件にある進化元のカードを選ぶ",
                "《儲存資料3》：選擇此數碼寶貝數碼合體條件中的進化元卡，放置在我方 1 隻馴獸師下面",
                "《素材保存3》：选择此数码宝贝数码合体条件中的进化源卡牌，置于我方 1 张驯兽师的下方",
        ),
    }
    bt10_015("BT10-015") {
        PLACE_GATE: PromptRef (
            "Place 1 Digimon card with [Xros Heart] in its traits from your hand or from under one of your Tamers under this Digimon as its bottom digivolution card?",
                "自分の手札かテイマーの下から、特徴に「クロスハート」を持つデジモンカード1枚をこのデジモンの進化元の下に置く？",
                "從我方手牌中或馴獸師下面，將 1 張擁有「Xros Heart」特徵的數碼寶貝卡放置在此數碼寶貝的進化元下面？",
                "从我方的手牌或驯兽师下方，将 1 张拥有“Xros Heart”特征的数码宝贝卡牌置于此数码宝贝的进化源最下方？",
        ),
        PLACE_PICK: PromptRef (
            "Choose a Digimon card with [Xros Heart] in its traits (from your hand or under one of your Tamers) to place under this Digimon as its bottom digivolution card",
                "このデジモンの進化元の下に置く、特徴に「クロスハート」を持つデジモンカード（自分の手札かテイマーの下）を1枚選ぶ",
                "選擇 1 張擁有「Xros Heart」特徵的數碼寶貝卡（我方手牌中或馴獸師下面）放置在此數碼寶貝的進化元下面",
                "选择 1 张拥有“Xros Heart”特征的数码宝贝卡牌（我方的手牌或驯兽师下方）置于此数码宝贝的进化源最下方",
        ),
        PLAY_PICK: PromptRef (
            "Choose the level 4 or lower Digimon card with [Xros Heart] in its traits in your trash to play without paying its play cost",
                "コストを支払わず登場させる、トラッシュの特徴に「クロスハート」を持つLv.4以下のデジモンカードを選ぶ",
                "選擇要不需耗費消耗值登場的廢卡區中擁有「Xros Heart」特徵Lv.4以下的數碼寶貝卡",
                "选择要不支付费用登场的废弃区中拥有“Xros Heart”特征且等级不高于Lv.4的数码宝贝卡牌",
        ),
    }
    bt10_018("BT10-018") {
        PLAY_GATE: PromptRef (
            "Play 1 level 4 Digimon card with [Blue Flare] in its traits from your hand suspended without paying its play cost?",
                "自分の手札の特徴に「ブルーフレア」を持つLv.4のデジモンカードを1枚、レスト状態でコストを支払わず登場させる？",
                "從我方手牌中不需耗費消耗值以休息狀態登場 1 張擁有「Blue Flare」特徵Lv.4的數碼寶貝卡？",
                "从我方的手牌中不支付费用以休息状态登场 1 张拥有“蓝色闪耀”特征的Lv.4数码宝贝卡牌？",
        ),
        PLAY_PICK: PromptRef (
            "Choose the level 4 Digimon card with [Blue Flare] in its traits to play suspended without paying its play cost",
                "コストを支払わずレスト状態で登場させる特徴に「ブルーフレア」を持つLv.4のデジモンカードを1枚選ぶ",
                "選擇要不需耗費消耗值以休息狀態登場的擁有「Blue Flare」特徵Lv.4的數碼寶貝卡",
                "选择要不支付费用以休息状态登场的拥有“蓝色闪耀”特征的Lv.4数码宝贝卡牌",
        ),
    }
    bt10_019("BT10-019") {
        MODE_PROMPT: PromptRef (
            "Choose this Greymon's [On Play] effect",
                "このグレイモンの【登場時】効果を選ぶ",
                "選擇此暴龍獸的【登場時】效果",
                "选择此暴龙兽的【登场时】效果",
        ),
        MODE_REVEAL: PromptRef (
            "Reveal the top 4 cards of your deck, add 2 cards with [Blue Flare] in their traits to your hand, and return the rest to the bottom of your deck",
                "自分のデッキの上から4枚オープンし、特徴に「ブルーフレア」を持つカード2枚を手札に加え、残りはデッキの下に戻す",
                "翻開我方卡組最上面4張，將其中2張擁有「Blue Flare」特徵的卡片加入手牌，其餘放回卡組下面",
                "翻开我方卡组最上方4张，将其中2张拥有“蓝色闪耀”特征的卡牌加入手牌，其余放回到卡组最下方",
        ),
        MODE_RETURN: PromptRef (
            "Return 1 [MetalGreymon] from your trash to your hand",
                "トラッシュから「メタルグレイモン」1枚を手札に戻す",
                "將我方廢卡區1張「機械暴龍獸」放回手牌",
                "将我方废弃区1张“机械暴龙兽”放回到手牌中",
        ),
        ADD_BLUE_FLARE: PromptRef (
            "Add 2 cards with [Blue Flare] in their traits among the revealed cards to your hand",
                "オープンしたカードから特徴に「ブルーフレア」を持つカード2枚を手札に加える",
                "從翻開的卡片中將2張擁有「Blue Flare」特徵的卡片加入手牌",
                "从翻开的卡牌中将2张拥有“蓝色闪耀”特征的卡牌加入手牌",
        ),
        RETURN_PICK: PromptRef (
            "Choose 1 [MetalGreymon] in your trash to return to your hand",
                "手札に戻すトラッシュの「メタルグレイモン」を1枚選ぶ",
                "選擇我方廢卡區1張「機械暴龍獸」放回手牌",
                "选择我方废弃区1张“机械暴龙兽”放回到手牌中",
        ),
    }
    bt10_021("BT10-021") {
        RETURN_PICK: PromptRef (
            "Choose 1 [MetalGreymon] in your trash to return to your hand",
                "手札に戻す自分のトラッシュの「メタルグレイモン」を1枚選ぶ",
                "選擇 1 張我方廢卡區的「機械暴龍獸」放回手牌",
                "选择 1 张我方的废弃区的“机械暴龙兽”放回到手牌中",
        ),
        RESTRICT_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon that can't attack or block until the end of your opponent's next turn",
                "次の相手のターン終了まで、アタックもブロックもできなくする相手のデジモンを1体選ぶ",
                "選擇 1 隻在下一個對方回合結束前無法攻擊或格擋的對方數碼寶貝",
                "选择 1 只直到下个对方的回合结束为止无法攻击或阻挡的对方数码宝贝",
        ),
    }
    bt10_023("BT10-023") {
        UNSUSPEND_GATE: PromptRef (
            "Trash 2 cards in your hand to unsuspend this Digimon?",
                "手札を2枚破棄して、このデジモンをアクティブにする？",
                "廢除 2 張手牌使此數碼寶貝置為活動狀態？",
                "丢弃 2 张手牌使此数码宝贝转换为活跃状态？",
        ),
        TRASH_PICK: PromptRef (
            "Choose 2 cards in your hand to trash",
                "破棄する手札を2枚選ぶ",
                "選擇 2 張手牌廢除",
                "选择 2 张手牌丢弃",
        ),
    }
