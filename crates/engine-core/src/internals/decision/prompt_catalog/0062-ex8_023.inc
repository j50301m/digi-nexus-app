    ex8_023("EX8-023") {
        TRASH2: PromptRef (
            "Choose 2 digivolution cards under your opponent's Digimon to trash",
                "破棄する相手のデジモンの進化元を2枚選ぶ",
                "選擇要廢除的2張對方數碼寶貝的進化元卡片",
                "选择要丢弃的对方数码宝贝的2张进化源卡牌",
        ),
        LOCK_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with no digivolution cards — it can't suspend or activate [When Digivolving] effects until the end of their turn",
                "相手のターン終了まで、レストできず【進化時】効果を発揮できなくなる、進化元のない相手のデジモン1体を選ぶ",
                "選擇對方1隻沒有進化元的數碼寶貝，在對方回合結束前，其無法休息，也不會發揮【進化時】效果",
                "选择对方1只没有进化源的数码宝贝，直到对方的回合结束为止，其无法转换为休息状态，也不发动【进化时】效果",
        ),
    }
    ex8_024("EX8-024") {
        UNSUSPEND_PICK: PromptRef (
            "Choose 1 of your Digimon to unsuspend",
                "アクティブにする自分のデジモンを1体選ぶ",
                "選擇 1 隻要置為活動狀態的我方數碼寶貝",
                "选择 1 只要转换为活跃状态的我方数码宝贝",
        ),
        NO_SUSPEND_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon — it can't suspend until the end of their turn",
                "相手のターン終了まで、レストできなくなる相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝，在對方回合結束前無法休息",
                "选择1只对方数码宝贝，直到对方的回合结束为止无法转换为休息状态",
        ),
        PLACE_GATE: PromptRef (
            "Place 1 of your other Digimon as this Digimon's bottom digivolution card to unsuspend it?",
                "他の自分のデジモン1体をこのデジモンの進化元の下に置き、このデジモンをアクティブにする？",
                "將 1 隻我方其他數碼寶貝放置到此數碼寶貝進化元最下面，並使此數碼寶貝置為活動狀態？",
                "将 1 只我方其他数码宝贝放置到此数码宝贝进化源最下方，并使此数码宝贝转换为活跃状态？",
        ),
        PLACE_PICK: PromptRef (
            "Choose 1 of your other Digimon to place as this Digimon's bottom digivolution card",
                "このデジモンの進化元の下に置く他の自分のデジモン1体を選ぶ",
                "選擇我方 1 隻其他數碼寶貝，放置在此數碼寶貝的進化元最下面",
                "选择我方另1只数码宝贝，置于此数码宝贝的进化源最下方",
        ),
    }
    ex8_025("EX8-025") {
        PLACE_GATE: PromptRef (
            "Place 1 [DS]-trait Digimon card from your trash as this Digimon's bottom digivolution card?",
                "自分のトラッシュから、特徴に「DS」を持つデジモンカード1枚をこのデジモンの進化元の下に置く？",
                "從我方廢卡區中，將1張擁有「DS」特徵的數碼寶貝卡放置在此數碼寶貝進化元最下面？",
                "从我方的废弃区中，将1张拥有“DS”特征的数码宝贝卡牌置于此数码宝贝进化源最下方？",
        ),
        PLACE_PICK: PromptRef (
            "Choose 1 [DS]-trait Digimon card from your trash to place as the bottom digivolution card",
                "このデジモンの進化元の下に置く、特徴に「DS」を持つデジモンカードを自分のトラッシュから1枚選ぶ",
                "選擇 1 張廢卡區的[DS]特徵數碼寶貝卡，置於進化元最下面",
                "选择 1 张废弃区的[DS]特征数码宝贝卡牌，置于进化源最下方",
        ),
        PLAY_GATE: PromptRef (
            "Play 1 Digimon card with the [DS] trait and a play cost of 5 or less from this Digimon's digivolution cards without paying the cost?",
                "このデジモンの進化元から、特徴に「DS」を持つ登場コスト5以下のデジモンカード1枚をコストを支払わずに登場させる？",
                "從此數碼寶貝的進化元中，不需耗費消耗值登場1張擁有「DS」特徵且登場消耗值5以下的數碼寶貝卡？",
                "从此数码宝贝的进化源中，不支付费用登场1张拥有“DS”特征且登场费用不高于5的数码宝贝卡牌？",
        ),
        PLAY_PICK: PromptRef (
            "Choose 1 Digimon card with the [DS] trait and a play cost of 5 or less from this Digimon's digivolution cards to play without paying the cost",
                "このデジモンの進化元から、コストを支払わずに登場させる特徴に「DS」を持つ登場コスト5以下のデジモンカード1枚を選ぶ",
                "從此數碼寶貝的進化元中，選擇要不需耗費消耗值登場的1張擁有「DS」特徵且登場消耗值5以下的數碼寶貝卡",
                "从此数码宝贝的进化源中，选择要不支付费用登场的1张拥有“DS”特征且登场费用不高于5的数码宝贝卡牌",
        ),
    }
    ex8_026("EX8-026") {
        RETURN_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with play cost 7 or lower to return to the bottom of the deck",
                "デッキの下に戻す、登場コスト7以下の相手のデジモンを1体選ぶ",
                "選擇 1 隻要放回卡組下面的、登場消耗值7以下的對方數碼寶貝",
                "选择 1 只要放回到其卡组最下方的、登场费用不高于7的对方数码宝贝",
        ),
        DEDIGIVOLVE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to ＜De-Digivolve 1＞",
                "≪退化1≫する相手のデジモンを1体選ぶ",
                "選擇 1 隻要進行《退化1》的對方數碼寶貝",
                "选择 1 只要进行《退化1》的对方数码宝贝",
        ),
    }
    ex8_027("EX8-027") {
        PLAY_UNDER_GATE: PromptRef (
            "Play 1 level 4 or lower Digimon card from this Digimon's digivolution cards without paying the cost?",
                "このデジモンの進化元から、Lv.4以下のデジモンカード1枚をコストを支払わず登場させる？",
                "從此數碼寶貝的進化元中，不需耗費消耗值登場 1 張 Lv.4以下的數碼寶貝卡？",
                "从此数码宝贝的进化源中，不支付费用登场1张等级不高于Lv.4的数码宝贝卡牌？",
        ),
        PLAY_UNDER_PICK: PromptRef (
            "Choose 1 level 4 or lower Digimon card from this Digimon's digivolution cards to play without paying the cost",
                "このデジモンの進化元から、コストを支払わず登場させるLv.4以下のデジモンカード1枚を選ぶ",
                "選擇此數碼寶貝進化元中要不需耗費消耗值登場的 1 張 Lv.4以下的數碼寶貝卡",
                "选择此数码宝贝进化源中要不支付费用登场的1张等级不高于Lv.4的数码宝贝卡牌",
        ),
        DNA_GATE: PromptRef (
            "Have 2 of your Digimon DNA digivolve into a Digimon card with the DS trait in your hand, then that Digimon may attack?",
                "自分のデジモン2体を自分の手札の特徴に「DS」を持つデジモンカードにジョグレス進化させ、その後、ジョグレス進化したそのデジモンでアタックすることができる？",
                "使用我方 2 隻數碼寶貝合體進化成我方手牌中擁有「DS」特徵的數碼寶貝卡，之後可使用合體進化的該數碼寶貝進行攻擊？",
                "将我方2只数码宝贝合步进化成我方手牌中拥有“DS”特征的数码宝贝卡牌，此后可以用合步进化成的该数码宝贝进行攻击？",
        ),
        DNA_SET_PROMPT: PromptRef (
            "Choose 1 Digimon card with the DS trait in your hand to DNA digivolve into and 2 of your Digimon as its sources",
                "ジョグレス進化先となる自分の手札の特徴に「DS」を持つデジモンカード1枚と、素材となる自分のデジモン2体を選ぶ",
                "選擇我方手牌中要合體進化成的 1 張擁有「DS」特徵的數碼寶貝卡，以及作為素材的我方 2 隻數碼寶貝",
                "选择我方手牌中要合步进化成的1张拥有“DS”特征的数码宝贝卡牌，以及作为素材的我方2只数码宝贝",
        ),
    }
    ex8_028("EX8-028") {
        PLAY_GATE: PromptRef (
            "Play 1 level 4 or lower Digimon card with the [Ice-Snow] trait from your hand without paying the cost, adding 1 to this level maximum for each of your opponent's Digimon with no digivolution cards?",
                "自分の手札から、特徴に「氷雪型」を持つLv.4以下のデジモンカード1枚をコストを支払わずに登場させる？（進化元を持たない相手のデジモン1体ごとに、このLv.上限+1）",
                "從我方手牌中，不需耗費消耗值登場1張擁有「冰雪型」特徵的Lv.4以下數碼寶貝卡？（對方每有1隻未持有進化元的數碼寶貝，此Lv.上限+1）",
                "从我方的手牌中，不支付费用登场1张拥有“冰雪型”特征且等级不高于Lv.4的数码宝贝卡牌？（对方场上每存在1只没有进化源的数码宝贝，此Lv.数值上限+1）",
        ),
        PLAY_PICK: PromptRef (
            "Choose 1 Digimon card with the [Ice-Snow] trait from your hand to play without paying the cost, with level maximum 4 plus 1 for each of your opponent's Digimon with no digivolution cards",
                "自分の手札から、コストを支払わずに登場させる特徴に「氷雪型」を持つLv.4以下のデジモンカード1枚を選ぶ（進化元を持たない相手のデジモン1体ごとに、このLv.上限+1）",
                "從我方手牌中，選擇要不需耗費消耗值登場的1張擁有「冰雪型」特徵的Lv.4以下數碼寶貝卡（對方每有1隻未持有進化元的數碼寶貝，此Lv.上限+1）",
                "从我方的手牌中，选择要不支付费用登场的1张拥有“冰雪型”特征且等级不高于Lv.4的数码宝贝卡牌（对方场上每存在1只没有进化源的数码宝贝，此Lv.数值上限+1）",
        ),
        UNSUSPEND_GATE: PromptRef (
            "Place 1 Digimon with no digivolution cards as the bottom security card so this Digimon unsuspends?",
                "進化元を持たないデジモン1体をセキュリティの下に置くことで、このデジモンをアクティブにする？",
                "將1隻未持有進化元的數碼寶貝放置在安全區下面，將此數碼寶貝置為活動狀態？",
                "将 1 只没有进化源的数码宝贝置于安防区最下方，使此数码宝贝转换为活跃状态？",
        ),
        SECURITY_PICK: PromptRef (
            "Choose 1 Digimon with no digivolution cards (either player's) to place as the bottom security card; this Digimon unsuspends",
                "このデジモンをアクティブにするため、セキュリティの下に置く進化元を持たないデジモン1体を選ぶ（どちらのプレイヤーでも可）",
                "選擇 1 隻沒有進化元的數碼寶貝（雙方皆可）放置在安全區下面；此數碼寶貝置為活動狀態",
                "选择 1 只没有进化源的数码宝贝（双方皆可）置于安防区最下方；此数码宝贝转换为活跃状态",
        ),
    }
    ex8_029("EX8-029") {
        RETURN_PICK: PromptRef (
            "Choose any number of your opponent's Digimon whose total play cost is 14 or less to return to the bottom of the deck",
                "デッキの下に戻す、登場コスト合計14以下の相手のデジモンを任意の数選ぶ",
                "選擇任意數量、登場消耗值合計14以下的對方數碼寶貝，放回卡組下面",
                "选择任意数量、登场费用合计最多为14的对方数码宝贝，放回到其卡组最下方",
        ),
        PLAY_UNDER_PICK: PromptRef (
            "Choose cards with the [DS] trait from this Digimon's digivolution cards to play without paying the costs (total play cost up to 12)",
                "このデジモンの進化元から、コストを支払わずに登場させる、特徴に「DS」を持つカードを選ぶ（登場コスト合計12まで）",
                "從此數碼寶貝的進化元中選擇要不需耗費消耗值登場的擁有「DS」特徵的卡片（登場消耗值合計12以內）",
                "从此数码宝贝的进化源中选择要不支付费用登场的拥有“DS”特征的卡牌（登场费用合计最多为12）",
        ),
    }
    ex8_031("EX8-031") {
        RETURN_TRASH: PromptRef (
            "Choose 1 Option card with [Plug-In] in its name to return from your trash to the hand",
                "自分のトラッシュから手札に戻す、名称に「プラグイン」を含むオプションカードを1枚選ぶ",
                "從我方廢卡區中，選擇要放回手牌的1張名稱包含「外掛程式」的行動卡",
                "从我方的废弃区中，选择要放回到手牌中的1张名称中包含“插件”的选项卡牌",
        ),
        DEBUFF_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to get -2000 DP for the turn",
                "このターン中DP-2000する相手のデジモンを1体選ぶ",
                "選擇1隻對方數碼寶貝，在回合結束前，DP值-2000",
                "选择1只对方的数码宝贝，直到回合结束为止，DP-2000",
        ),
    }
    ex8_032("EX8-032") {
        DEBUFF_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to get -2000 DP for the turn",
                "このターンの間DP-2000する相手のデジモンを1体選ぶ",
                "選擇對方1隻數碼寶貝，這個回合DP值-2000",
                "选择对方1只数码宝贝，本回合DP-2000",
        ),
    }
    ex8_033("EX8-033") {
        RETURN_TRASH: PromptRef (
            "Choose 1 card with the NSo trait in your trash to return to your hand",
                "手札に戻す、自分のトラッシュの特徴に「NSo」を持つカード1枚を選ぶ",
                "選擇我方廢卡區中要放回手牌的 1 張擁有「NSo」特徵的卡片",
                "选择我方废弃区中要放回到手牌的1张拥有“NSo”特征的卡牌",
        ),
        DEBUFF_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to get -4000 DP for the turn",
                "このターン中DP-4000する相手のデジモンを1体選ぶ",
                "選擇對方 1 隻數碼寶貝在這個回合 DP值-4000",
                "选择对方1只数码宝贝在本回合DP-4000",
        ),
    }
    ex8_034("EX8-034") {
        PLAY_GATE: PromptRef (
            "Play 1 [NSo]-trait Digimon card with a play cost of 3 or less from your hand without paying the cost?",
                "手札から、[NSo]特徴を持つ登場コスト3以下のデジモンカード1枚をコストを支払わず登場させる？",
                "從我方手牌中，不需耗費消耗值登場1張擁有「NSo」特徵且登場消耗值3以下的數碼寶貝卡？",
                "从我方的手牌中，不支付费用登场1张拥有“NSo”特征且登场费用不高于3的数码宝贝卡牌？",
        ),
        SECA_PICK: PromptRef (
            "Choose 2 of your opponent's Digimon to gain ＜Security A. -1＞ until the end of their turn",
                "相手のターン終了まで≪Sアタック-1≫を与える相手のデジモンを2体選ぶ",
                "選擇 2 隻對方數碼寶貝，至對方回合結束前獲得《S攻擊-1》",
                "选择 2 只对方数码宝贝，至对方的回合结束前获得《安防攻击-1》",
        ),
        DEBUFF_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to get -4000 DP for the turn",
                "このターン中DP-4000する相手のデジモンを1体選ぶ",
                "選擇1隻對方數碼寶貝，在回合結束前，DP值-4000",
                "选择1只对方的数码宝贝，直到回合结束为止，DP-4000",
        ),
    }
    ex8_035("EX8-035") {
        SECA_PICK: PromptRef (
            "Choose 2 of your opponent's Digimon to gain ＜Security A. -1＞ for the turn",
                "このターン中≪Sアタック-1≫を与える相手のデジモンを2体選ぶ",
                "選擇 2 隻對方數碼寶貝，這個回合獲得《S攻擊-1》",
                "选择 2 只对方数码宝贝，本回合获得《安防攻击-1》",
        ),
    }
    ex8_036("EX8-036") {
        PLAY_GATE: PromptRef (
            "Play 1 [NSo]-trait Digimon card with a play cost of 5 or less from your hand or trash without paying the cost?",
                "自分の手札またはトラッシュから、特徴に「NSo」を持つ登場コスト5以下のデジモンカード1枚をコストを支払わず登場させる？",
                "從我方手牌或廢卡區不需耗費消耗值登場 1 張擁有「NSo」特徵且登場消耗值 5 以下的數碼寶貝卡？",
                "从我方手牌或废弃区不支付费用登场1张拥有“NSo”特征且登场费用不高于5的数码宝贝卡牌？",
        ),
    }
    ex8_037("EX8-037") {
        USE_OPT_GATE: PromptRef (
            "Use 1 single-color Option card with a use cost of 5 or less from your hand without paying the cost, and if it is used by this effect, unsuspend 1 of your Digimon?",
                "自分の手札から、1色の使用コスト5以下のオプションカード1枚をコストを支払わずに使用し、この効果で使用したなら自分のデジモン1体をアクティブにする？",
                "從我方手牌中，不需耗費消耗值使用1張單一顏色、消耗值5以下的行動卡，若以此效果使用，將我方1隻數碼寶貝置為活動狀態？",
                "从我方的手牌中，不支付费用使用1张费用不高于5的1色选项卡牌，若通过此效果使用了，则将我方的1只数码宝贝转换为活跃状态？",
        ),
        USE_OPT_PICK: PromptRef (
            "Choose 1 single-color Option card with a use cost of 5 or less from your hand to use without paying the cost",
                "自分の手札から、コストを支払わずに使用する1色の使用コスト5以下のオプションカード1枚を選ぶ",
                "從我方手牌中，選擇要不需耗費消耗值使用的1張單一顏色、消耗值5以下的行動卡",
                "从我方的手牌中，选择要不支付费用使用的1张费用不高于5的1色选项卡牌",
        ),
        UNSUSPEND_PICK: PromptRef (
            "Choose 1 of your Digimon to unsuspend",
                "アクティブにする自分のデジモンを1体選ぶ",
                "選擇 1 隻要置為活動狀態的你的數碼寶貝",
                "选择 1 只要转换为活跃状态的你的数码宝贝",
        ),
    }
    ex8_038("EX8-038") {
        SUSPEND_GATE: PromptRef (
            "Suspend 1 Digimon?",
                "デジモン1体をレストさせる？",
                "使 1 隻數碼寶貝休息？",
                "将1只数码宝贝转换为休息状态？",
        ),
        SUSPEND_PICK: PromptRef (
            "Choose 1 Digimon to suspend",
                "レストさせるデジモンを1体選ぶ",
                "選擇要使其休息的1隻數碼寶貝",
                "选择要转换为休息状态的1只数码宝贝",
        ),
    }
    ex8_039("EX8-039") {
        GROUP_INSECTOID: HeadingRef (
            "card with the [Insectoid] trait",
                "特徴に「昆虫型」を持つカード",
                "擁有「昆蟲型」特徵的卡片",
                "拥有“昆虫型”特征的卡牌",
        ),
        GROUP_NSP: HeadingRef (
            "card with the [NSp] trait",
                "特徴に「NSp」を持つカード",
                "擁有「NSp」特徵的卡片",
                "拥有“NSp”特征的卡牌",
        ),
        REVEAL_ADD: PromptRef (
            "Add 1 [Insectoid] trait card and 1 [NSp] trait card among the revealed cards to your hand",
                "オープンしたカードから、特徴「昆虫型」のカード1枚と特徴「NSp」のカード1枚を手札に加える",
                "從翻開的卡片中，選擇 1 張擁有「昆蟲型」特徵的卡片與 1 張擁有「NSp」特徵的卡片加入手牌",
                "从翻开的卡牌中，选择1张拥有“昆虫型”特征的卡牌与1张拥有“NSp”特征的卡牌加入手牌",
        ),
    }
    ex8_040("EX8-040") {
        SUSPEND_GATE: PromptRef (
            "Suspend 1 Digimon?",
                "デジモン1体をレストさせる？",
                "使 1 隻數碼寶貝休息？",
                "将1只数码宝贝转换为休息状态？",
        ),
        SUSPEND_PICK: PromptRef (
            "Choose 1 Digimon to suspend (either side)",
                "レストさせるデジモンを1体選ぶ（どちらのプレイヤーでもよい）",
                "選擇要使其休息的1隻數碼寶貝（雙方皆可）",
                "选择要转换为休息状态的1只数码宝贝（双方皆可）",
        ),
    }
    ex8_041("EX8-041") {
        SUSPEND_PICK: PromptRef (
            "Choose 1 of your opponent's Tamers to suspend",
                "レストさせる相手のテイマーを1体選ぶ",
                "選擇要使其休息的對方1隻馴獸師",
                "选择 1 张要转换为休息状态的对方驯兽师",
        ),
        LOCK_PICK: PromptRef (
            "Choose 1 of your opponent's Tamers that can't unsuspend until the end of their turn",
                "相手のターン終了時までアクティブにできない相手のテイマーを1体選ぶ",
                "選擇在對方回合結束前無法置為活動狀態的對方1隻馴獸師",
                "选择 1 张直到对方的回合结束前无法转换为活跃状态的对方驯兽师",
        ),
    }
    ex8_043("EX8-043") {
        SUSPEND_PICK: PromptRef (
            "Choose 1 Digimon to suspend (either player's)",
                "レストさせるデジモンを1体選ぶ（どちらのプレイヤーでも可）",
                "選擇要使其休息的1隻數碼寶貝（雙方皆可）",
                "选择要转换为休息状态的1只数码宝贝（双方皆可）",
        ),
        DEDIGIVOLVE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to ＜De-Digivolve 1＞",
                "≪退化1≫する相手のデジモンを1体選ぶ",
                "選擇 1 隻要施加《退化1》的對方數碼寶貝",
                "选择 1 只要施加《退化1》的对方数码宝贝",
        ),
    }
    ex8_044("EX8-044") {
        SUSPEND_PICK: PromptRef (
            "Choose up to 3 Digimon (either player's) to suspend — gain 1 memory per opponent Digimon this effect suspended",
                "レストさせるデジモンを3体まで選ぶ（どちらのプレイヤーでも可）。この効果でレストした相手のデジモン1体ごとにメモリー+1",
                "選擇要使其休息的至多3隻數碼寶貝（雙方皆可），對方每有1隻以此效果休息的數碼寶貝，記憶體+1",
                "选择要转换为休息状态的最多3只数码宝贝（双方皆可），对方每有1只数码宝贝因此效果转换为休息状态，内存值+1",
        ),
        PIERCING_PICK: PromptRef (
            "Choose 1 of your Digimon to gain ＜Piercing＞ and +3000 DP until the end of your opponent's turn",
                "相手のターン終了まで≪貫通≫を得てDP+3000する、自分のデジモン1体を選ぶ",
                "選擇我方1隻數碼寶貝，在對方回合結束前獲得《貫通》、DP值+3000",
                "选择我方1只数码宝贝，直到对方的回合结束为止获得《贯通》效果，且DP+3000",
        ),
    }
    ex8_045("EX8-045") {
        SUSPEND_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon or Tamers to suspend",
                "レストさせる相手のデジモン/テイマーを1体選ぶ",
                "選擇要使其休息的 1 隻對方數碼寶貝或馴獸師",
                "选择要转换为休息状态的 1 只对方数码宝贝或驯兽师",
        ),
        RETURN_TAMER_PICK: PromptRef (
            "Choose 1 of your opponent's suspended Tamers to return to the bottom of the deck",
                "デッキの下に戻すレスト状態の相手のテイマー1体を選ぶ",
                "選擇要放回卡組下面的 1 隻對方休息狀態馴獸師",
                "选择要放回卡组最下方的 1 张对方休息状态驯兽师",
        ),
    }
    ex8_046("EX8-046") {
        DRAW_GATE: PromptRef (
            "Trash 1 card with the [Mineral] or [Rock] trait in your hand to ＜Draw 2＞?",
                "自分の手札から、特徴に「鉱物型」/「鉱石型」を持つカード1枚を破棄することで、≪2ドロー≫する？",
                "從我方手牌中，廢除1張擁有「礦物型」/「礦石型」特徵的卡片，《2抽》？",
                "从我方的手牌中，丢弃1张拥有“矿物型”/“矿石型”特征的卡牌，并《抽2张卡》？",
        ),
        TRASH_MINERAL_ROCK: PromptRef (
            "Choose 1 [Mineral] or [Rock] trait card in your hand to trash (cost) to draw 2",
                "コストとして破棄する、手札の[鉱物型]か[鉱石型]の特徴を持つカードを1枚選ぶ（2枚ドロー）",
                "從我方手牌中，選擇要作為費用廢除的1張擁有「礦物型」/「礦石型」特徵的卡片（《2抽》）",
                "从我方的手牌中，选择要作为费用丢弃的1张拥有“矿物型”/“矿石型”特征的卡牌（《抽2张卡》）",
        ),
    }
    ex8_047("EX8-047") {
        GROUP_MINERAL_OR_ROCK: HeadingRef (
            "card with the [Mineral] or [Rock] trait",
                "特徴に「鉱物型」/「鉱石型」を持つカード",
                "擁有「礦物型」/「礦石型」特徵的卡片",
                "拥有“矿物型”/“矿石型”特征的卡牌",
        ),
        GROUP_LIBERATOR: HeadingRef (
            "card with the [LIBERATOR] trait",
                "特徴に「リベレイター」を持つカード",
                "擁有「界放者」特徵的卡片",
                "拥有“界放者”特征的卡牌",
        ),
        REVEAL_ADD: PromptRef (
            "Add 1 card with the [Mineral] or [Rock] trait and 1 card with the [LIBERATOR] trait among the revealed cards to your hand",
                "オープンしたカードから、特徴に「鉱物型」か「鉱石型」を持つカード1枚と特徴に「リベレイター」を持つカード1枚を手札に加える",
                "從翻開的卡片中，將1張擁有「礦物型」或「礦石型」特徵的卡片與1張擁有「界放者」特徵的卡片加入手牌",
                "从翻开的卡牌中，将1张拥有“矿物型”或“矿石型”特征的卡牌与1张拥有“界放者”特征的卡牌加入手牌",
        ),
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with a play cost of 4 or less to delete",
                "消滅させる登場コスト4以下の相手のデジモンを1体選ぶ",
                "選擇 1 隻登場消耗值4以下的對方數碼寶貝消滅",
                "选择 1 只登场费用不高于4的对方数码宝贝消灭",
        ),
    }
    ex8_048("EX8-048") {
        PLAY_CLOSE_GATE: PromptRef (
            "Play 1 [Close] from your hand without paying the cost?",
                "自分の手札から「クローズ」1枚をコストを支払わず登場させる？",
                "從我方手牌不需耗費消耗值登場 1 張「克洛茲」？",
                "从我方手牌不支付费用登场1张“克洛兹”？",
        ),
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with a play cost of 4 or less to delete",
                "消滅させる登場コスト4以下の相手のデジモンを1体選ぶ",
                "選擇要消滅的對方 1 隻登場消耗值 4 以下的數碼寶貝",
                "选择要消灭的对方1只登场费用不高于4的数码宝贝",
        ),
    }
    ex8_049("EX8-049") {
        DEDIGI_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to ＜De-Digivolve 1＞",
                "≪退化1≫する相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝執行《退化1》",
                "选择 1 只对方数码宝贝执行《退化1》",
        ),
    }
    ex8_050("EX8-050") {
        REDIRECT_GATE: PromptRef (
            "Change the attack target to this Digimon?",
                "アタック対象をこのデジモンに変更する？",
                "將攻擊對象變更為此數碼寶貝？",
                "将攻击目标变更为此数码宝贝？",
        ),
    }
    ex8_051("EX8-051") {
        DEDIGIVOLVE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to ＜De-Digivolve 1＞",
                "≪退化1≫させる相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝執行《退化1》",
                "选择 1 只对方数码宝贝执行《退化1》",
        ),
    }
    ex8_052("EX8-052") {
        PLACE_GATE: PromptRef (
            "If [Cyberdramon] or [X Antibody] is in this Digimon's digivolution cards, place 1 Option card with the [Device] trait from your hand or trash in the battle area?",
                "このデジモンの進化元に「サイバードラモン」/「X抗体」があるなら、自分の手札/トラッシュから特徴に「デヴァイス」を持つオプションカード1枚をバトルエリアに置く？",
                "若此數碼寶貝的進化元中有「電子龍獸」/「X抗體」，從我方手牌/廢卡區中，將1張擁有「裝置」特徵的行動卡放置在戰鬥區？",
                "若此数码宝贝的进化源中存在“电子龙兽”/“X抗体”，从我方的手牌/废弃区中，将1张拥有“装置”特征的选项卡牌置于战斗区中？",
        ),
        PLACE_PICK: PromptRef (
            "Choose 1 [Device]-trait Option card (from your hand or trash) to place in the battle area",
                "バトルエリアに置く、特徴に「デヴァイス」を持つオプションカードを自分の手札/トラッシュから1枚選ぶ",
                "選擇 1 張要置於戰鬥區的[裝置]特徵行動卡（手牌或廢卡區）",
                "选择 1 张要置于战斗区的[装置]特征选项卡牌（手牌或废弃区）",
        ),
        DEDIG_GATE: PromptRef (
            "Trash 1 of your battle-area Option cards to ＜De-Digivolve 2＞ 1 of your opponent's Digimon?",
                "バトルエリアの自分のオプションカードを1枚破棄することで、相手のデジモンを1体≪退化2≫する？",
                "廢除我方戰鬥區 1 張行動卡，對 1 隻對方數碼寶貝執行《退化2》？",
                "丢弃我方战斗区 1 张选项卡牌，对 1 只对方数码宝贝执行《退化2》？",
        ),
        SEC_GATE: PromptRef (
            "Trash 1 of your battle-area Option cards to trash your opponent's top security card?",
                "バトルエリアの自分のオプションカードを1枚破棄することで、相手のセキュリティを上から1枚破棄する？",
                "廢除我方戰鬥區 1 張行動卡，廢除對方安全區最上面 1 張？",
                "丢弃我方战斗区 1 张选项卡牌，丢弃对方安防区最上方 1 张？",
        ),
        TRASH_OPTION_DEDIG_PICK: PromptRef (
            "Choose 1 of your battle-area Option cards to trash (＜De-Digivolve 2＞ 1 opponent Digimon)",
                "破棄するバトルエリアの自分のオプションカードを1枚選ぶ（相手のデジモン1体を≪退化2≫）",
                "選擇 1 張要廢除的我方戰鬥區行動卡（對 1 隻對方數碼寶貝執行《退化2》）",
                "选择 1 张要丢弃的我方战斗区选项卡牌（对 1 只对方数码宝贝执行《退化2》）",
        ),
        DEDIG_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to ＜De-Digivolve 2＞",
                "≪退化2≫する相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝執行《退化2》",
                "选择 1 只对方数码宝贝执行《退化2》",
        ),
        TRASH_OPTION_SEC_PICK: PromptRef (
            "Choose 1 of your battle-area Option cards to trash (trash your opponent's top security card)",
                "破棄するバトルエリアの自分のオプションカードを1枚選ぶ（相手のセキュリティを上から1枚破棄）",
                "選擇要廢除的我方1張戰鬥區行動卡（從對方安全區最上面廢除1張卡片）",
                "选择要丢弃的我方战斗区中的1张选项卡牌（丢弃对方安防区最上方的1张卡牌）",
        ),
    }
    ex8_054("EX8-054") {
        JUSTIMON_PICK: PromptRef (
            "Choose 1 Digimon card with [Justimon] in its name from this Digimon's digivolution cards to activate 1 of its [When Digivolving] effects as this Digimon's effect",
                "このデジモンの進化元から、名称に「ジャスティモン」を含むデジモンカード1枚を選び、その【進化時】効果1つをこのデジモンの効果として発揮する",
                "從此數碼寶貝的進化元中，選擇1張名稱包含「裁決獸」的數碼寶貝卡，將其1個【進化時】效果作為此數碼寶貝的效果發揮",
                "从此数码宝贝的进化源中，选择1张名称包含“正义兽”的数码宝贝卡牌，将其1个【进化时】效果作为此数码宝贝的效果发动",
        ),
        EOT_ATTACK_GATE: PromptRef (
            "Attack a player with this Digimon at the end of your turn?",
                "自分のターン終了時、このデジモンでプレイヤーにアタックする？",
                "我方回合結束時，使用此數碼寶貝攻擊玩家？",
                "我方的回合结束时，用此数码宝贝攻击玩家？",
        ),
    }
    ex8_055("EX8-055") {
        TRASH3_GATE: PromptRef (
            "Trash 3 digivolution cards with the [Mineral] or [Rock] trait from your Digimon so this Digimon unsuspends and gains ＜Security A. +1＞ for the turn?",
                "自分のデジモンの進化元から、特徴に「鉱物型」/「鉱石型」を持つカード3枚を破棄することで、このデジモンをアクティブにし、ターン終了まで≪Sアタック+1≫を得る？",
                "從我方數碼寶貝的進化元中，廢除3張擁有「礦物型」/「礦石型」特徵的卡片，將此數碼寶貝置為活動狀態，並使其在回合結束前獲得《S攻擊+1》？",
                "丢弃我方数码宝贝进化源中3张拥有“矿物型”/“矿石型”特征的卡牌，将此数码宝贝转换为活跃状态，并使其直到回合结束为止获得《安防攻击+1》效果？",
        ),
        TRASH3_PICK: PromptRef (
            "Choose 3 digivolution cards with the [Mineral] or [Rock] trait from your Digimon to trash so this Digimon unsuspends and gains ＜Security A. +1＞ for the turn",
                "自分のデジモンの進化元から、破棄する特徴に「鉱物型」/「鉱石型」を持つカード3枚を選ぶ（このデジモンをアクティブにし、ターン終了まで≪Sアタック+1≫を得る）",
                "從我方數碼寶貝的進化元中，選擇要廢除的3張擁有「礦物型」/「礦石型」特徵的卡片（將此數碼寶貝置為活動狀態，並使其在回合結束前獲得《S攻擊+1》）",
                "选择要丢弃的我方数码宝贝进化源中3张拥有“矿物型”/“矿石型”特征的卡牌（将此数码宝贝转换为活跃状态，并使其直到回合结束为止获得《安防攻击+1》效果）",
        ),
        PLACE_GATE: PromptRef (
            "Place up to 3 cards with the [Mineral] or [Rock] trait from your trash as this Digimon's bottom digivolution cards?",
                "自分のトラッシュから、特徴に「鉱物型」/「鉱石型」を持つカード3枚までをこのデジモンの進化元の下に置く？",
                "從我方廢卡區中，將至多3張擁有「礦物型」/「礦石型」特徵的卡片放置在此數碼寶貝的進化元最下面？",
                "从我方的废弃区中，将最多3张拥有“矿物型”/“矿石型”特征的卡牌置于此数码宝贝的进化源最下方？",
        ),
        PLACE_PICK: PromptRef (
            "Choose 1 to 3 cards with the [Mineral] or [Rock] trait from your trash to place as this Digimon's bottom digivolution cards",
                "このデジモンの進化元の下に置く、特徴に「鉱物型」/「鉱石型」を持つカードを自分のトラッシュから1～3枚選ぶ",
                "從我方廢卡區中，選擇1至3張擁有「礦物型」/「礦石型」特徵的卡片，放置在此數碼寶貝的進化元最下面",
                "从我方的废弃区中，选择1至3张拥有“矿物型”/“矿石型”特征的卡牌，置于此数码宝贝的进化源最下方",
        ),
    }
    ex8_056("EX8-056") {
        DELETE_L3: PromptRef (
            "Choose 1 of your opponent's level 3 Digimon to delete",
                "消滅させる相手のLv.3のデジモンを1体選ぶ",
                "選擇 1 隻要消滅的對方 Lv.3 數碼寶貝",
                "选择 1 只要消灭的对方 Lv.3 数码宝贝",
        ),
    }
    ex8_057("EX8-057") {
        GROUP_NSO_TRAIT: HeadingRef (
            "card with the [NSo] trait",
                "特徴に「NSo」を持つカード",
                "擁有「NSo」特徵的卡片",
                "拥有“NSo”特征的卡牌",
        ),
        GROUP_FALLEN_ANGEL_TRAIT: HeadingRef (
            "card with the [Fallen Angel] trait",
                "特徴に「堕天使型」を持つカード",
                "擁有「墮天使型」特徵的卡片",
                "拥有“堕天使型”特征的卡牌",
        ),
        REVEAL_ADD: PromptRef (
            "Add 1 [NSo]-trait card and 1 [Fallen Angel]-trait card among the revealed cards to your hand",
                "オープンしたカードから、[NSo]特徴を持つカード1枚と[堕天使型]特徴を持つカード1枚を手札に加える",
                "從翻開的卡片中，選擇1張擁有「NSo」特徵的卡片和1張擁有「墮天使型」特徵的卡片加入手牌",
                "从翻开的卡片中，选择1张拥有“NSo”特征的卡牌和1张拥有“堕天使型”特征的卡牌加入手牌",
        ),
    }
    ex8_058("EX8-058") {
        DELETE_L3: PromptRef (
            "Choose 1 of your opponent's level 3 Digimon to delete",
                "消滅させる相手のLv.3のデジモンを1体選ぶ",
                "選擇 1 隻要消滅的對方 Lv.3 數碼寶貝",
                "选择 1 只要消灭的对方 Lv.3 数码宝贝",
        ),
    }
    ex8_059("EX8-059") {
        GRANT_GATE: PromptRef (
            "Trash 1 card in your hand to give 1 of your opponent's Digimon \"[On Deletion] Trash 1 card in your hand\" until their turn ends?",
                "手札を1枚破棄することで、相手のターン終了まで、相手のデジモン1体に「【消滅時】自分の手札1枚を破棄する」を与える？",
                "廢除我方手牌 1 張，在對方回合結束前，造成對方 1 隻數碼寶貝「【消滅時】廢除我方手牌1張。」的效果？",
                "丢弃我方的 1 张手牌，直到对方的回合结束为止，给与对方 1 只数码宝贝“【消灭时】丢弃我方的1张手牌。”效果？",
        ),
        TRASH_COST_PICK: PromptRef (
            "Trash 1 card in your hand to give an opponent's Digimon \"[On Deletion] Trash 1 card in your hand\"",
                "相手のデジモン1体に「【消滅時】自分の手札1枚を破棄する。」の効果を与えるため、自分の手札1枚を破棄する",
                "為了造成對方 1 隻數碼寶貝「【消滅時】廢除我方手牌1張。」的效果，廢除我方手牌 1 張",
                "为了给与对方 1 只数码宝贝“【消灭时】丢弃我方的1张手牌。”效果，丢弃我方的 1 张手牌",
        ),
        GRANT_TARGET_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to gain \"[On Deletion] Trash 1 card in your hand\" (until their turn ends)",
                "「【消滅時】自分の手札1枚を破棄する。」の効果を与える相手のデジモンを1体選ぶ（相手のターン終了まで）",
                "選擇 1 隻對方數碼寶貝，造成其「【消滅時】廢除我方手牌1張。」的效果（在對方回合結束前）",
                "选择 1 只对方数码宝贝，给与其“【消灭时】丢弃我方的1张手牌。”效果（直到对方的回合结束为止）",
        ),
        GRANTED_TRASH_PICK: PromptRef (
            "Choose 1 card in your hand to trash",
                "破棄する手札のカードを1枚選ぶ",
                "選擇要廢除的手牌 1 張",
                "选择要丢弃的手牌 1 张",
        ),
    }
    ex8_060("EX8-060") {
        SAC_PICK: PromptRef (
            "Choose 1 of your other Digimon to delete (cost to unsuspend this Digimon)",
                "消滅させる他の自分のデジモンを1体選ぶ（このデジモンをアクティブにするコスト）",
                "選擇我方1隻其他的數碼寶貝消滅（將此數碼寶貝置為活動狀態的代價）",
                "选择我方的另1只数码宝贝消灭（将此数码宝贝转换为活跃状态的代价）",
        ),
        SAC_GATE: PromptRef (
            "Delete 1 of your other Digimon to unsuspend this Digimon?",
                "他の自分のデジモンを1体消滅させて、このデジモンをアクティブにする？",
                "消滅我方1隻其他的數碼寶貝，將此數碼寶貝置為活動狀態？",
                "消灭我方的另1只数码宝贝，将此数码宝贝转换为活跃状态？",
        ),
        TRASH_PLAY_GATE: PromptRef (
            "Play 1 [NSo] Digimon card with a play cost of 3 or less from your trash without paying the cost?",
                "自分のトラッシュから、特徴に「NSo」を持つ登場コスト3以下のデジモンカード1枚をコストを支払わずに登場させる？",
                "從我方廢卡區中，不需耗費消耗值登場1張擁有「NSo」特徵且登場消耗值3以下的數碼寶貝卡？",
                "从我方的废弃区中，不支付费用登场1张拥有“NSo”特征且登场费用不高于3的数码宝贝卡牌？",
        ),
        DNA_GATE: PromptRef (
            "Have 2 of your Digimon DNA digivolve into an [NSo]-trait Digimon card in your hand?",
                "自分のデジモン2体を、手札の[NSo]のデジモンカードにジョグレス進化させる？",
                "將我方2隻數碼寶貝合體進化成我方手牌中擁有「NSo」特徵的數碼寶貝卡？",
                "将我方2只数码宝贝合步进化成我方手牌中拥有“NSo”特征的数码宝贝卡牌？",
        ),
        DNA_SET_PROMPT: PromptRef (
            "Choose the [NSo]-trait Digimon card in your hand to DNA digivolve into and 2 of your Digimon as its sources",
                "ジョグレス進化先となる手札の[NSo]のデジモンカードと、素材となる自分のデジモン2体を選ぶ",
                "選擇要合體進化成的我方手牌中擁有「NSo」特徵的數碼寶貝卡，以及作為素材的我方2隻數碼寶貝",
                "选择要合步进化成的我方手牌中拥有“NSo”特征的数码宝贝卡牌，以及作为素材的我方2只数码宝贝",
        ),
    }
    ex8_061("EX8-061") {
        PLAY_ATK_GATE: PromptRef (
            "If you have 1 or more memory, play 1 level 4 or lower Digimon card with the [DS], [Mollusk] or [Crustacean] trait from your trash without paying the cost?",
                "メモリーが1以上なら、自分のトラッシュから、特徴に「DS」/「軟体型」/「甲殻類型」を持つLv.4以下のデジモンカード1枚をコストを支払わずに登場させる？",
                "若記憶體在1以上，從我方廢卡區中，不需耗費消耗值登場1張擁有「DS」/「軟體型」/「甲殼類型」特徵的Lv.4以下數碼寶貝卡？",
                "若内存值为1或更多，从我方的废弃区中，不支付费用登场1张拥有“DS”/“软体型”/“甲壳类型”特征且等级不高于Lv.4的数码宝贝卡牌？",
        ),
        PLAY_DEL_GATE: PromptRef (
            "Play 1 level 4 or lower Digimon card with the [DS], [Mollusk] or [Crustacean] trait from your trash without paying the cost?",
                "自分のトラッシュから、特徴に「DS」/「軟体型」/「甲殻類型」を持つLv.4以下のデジモンカード1枚をコストを支払わずに登場させる？",
                "從我方廢卡區中，不需耗費消耗值登場1張擁有「DS」/「軟體型」/「甲殼類型」特徵的Lv.4以下數碼寶貝卡？",
                "从我方的废弃区中，不支付费用登场1张拥有“DS”/“软体型”/“甲壳类型”特征且等级不高于Lv.4的数码宝贝卡牌？",
        ),
    }
    ex8_062("EX8-062") {
        MINUS_2000_1: PromptRef (
            "Choose 1 of your opponent's Digimon to get -2000 DP for the turn (1 of 4)",
                "このターンの間DP-2000する相手のデジモン1体を選ぶ（4回中1回目）",
                "選擇這個回合DP值-2000的對方1隻數碼寶貝（第1／4次）",
                "选择本回合DP-2000的对方1只数码宝贝（第1／4次）",
        ),
        MINUS_2000_2: PromptRef (
            "Choose 1 of your opponent's Digimon to get -2000 DP for the turn (2 of 4)",
                "このターンの間DP-2000する相手のデジモン1体を選ぶ（4回中2回目）",
                "選擇這個回合DP值-2000的對方1隻數碼寶貝（第2／4次）",
                "选择本回合DP-2000的对方1只数码宝贝（第2／4次）",
        ),
        MINUS_2000_3: PromptRef (
            "Choose 1 of your opponent's Digimon to get -2000 DP for the turn (3 of 4)",
                "このターンの間DP-2000する相手のデジモン1体を選ぶ（4回中3回目）",
                "選擇這個回合DP值-2000的對方1隻數碼寶貝（第3／4次）",
                "选择本回合DP-2000的对方1只数码宝贝（第3／4次）",
        ),
        MINUS_2000_4: PromptRef (
            "Choose 1 of your opponent's Digimon to get -2000 DP for the turn (4 of 4)",
                "このターンの間DP-2000する相手のデジモン1体を選ぶ（4回中4回目）",
                "選擇這個回合DP值-2000的對方1隻數碼寶貝（第4／4次）",
                "选择本回合DP-2000的对方1只数码宝贝（第4／4次）",
        ),
        PLAY_FROM_TRASH_GATE: PromptRef (
            "Play 1 level 4 or lower [NSo] trait Digimon card from your trash without paying the cost?",
                "トラッシュから特徴に「NSo」を持つLv.4以下のデジモンカードを1枚コストを支払わずに登場させる？",
                "是否從我方廢卡區不需耗費消耗值登場1張擁有「NSo」特徵、Lv.4 以下的數碼寶貝卡片？",
                "是否从我方废弃区不支付费用登场 1 张拥有“NSo”特征且等级不高于 Lv.4 的数码宝贝卡牌？",
        ),
    }
    ex8_063("EX8-063") {
        OPP_TRASH_PICK: PromptRef (
            "You may trash 1 card in your hand (if this effect doesn't trash, your opponent may play 1 [Fallen Angel] trait Digimon card with a play cost of 7 or less from their trash without paying the cost)",
                "手札のカードを1枚破棄してもよい（この効果で破棄しなかったなら、相手はトラッシュから特徴に「堕天使型」を持つ登場コスト7以下のデジモンカード1枚をコストを支払わずに登場できる）",
                "可以廢除自身手牌1張（若以此效果沒有廢除，對方可從其廢卡區中，不需耗費消耗值登場1張擁有「墮天使型」特徵且登場消耗值7以下的數碼寶貝卡）",
                "可以丢弃自身的1张手牌（若通过此效果没有丢弃，对方可从其废弃区中，不支付费用登场1张拥有“堕天使型”特征且登场费用不高于7的数码宝贝卡牌）",
        ),
        PLAY_PICK: PromptRef (
            "Choose 1 [Fallen Angel] trait Digimon card with a play cost of 7 or less from your trash to play without paying the cost",
                "自分のトラッシュから、コストを支払わずに登場させる特徴に「堕天使型」を持つ登場コスト7以下のデジモンカード1枚を選ぶ",
                "從我方廢卡區中，選擇1張擁有「墮天使型」特徵且登場消耗值7以下的數碼寶貝卡，不需耗費消耗值登場",
                "从我方的废弃区中，选择1张拥有“堕天使型”特征且登场费用不高于7的数码宝贝卡牌，不支付费用登场",
        ),
    }
    ex8_064("EX8-064") {
        DEDIGIVOLVE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to ＜De-Digivolve 3＞",
                "≪退化3≫する相手のデジモンを1体選ぶ",
                "選擇 1 隻要進行《退化3》的對方數碼寶貝",
                "选择 1 只要进行《退化3》的对方数码宝贝",
        ),
        PLAY_TRASH: PromptRef (
            "Choose any number of Digimon cards with the [NSo] trait in your trash whose total play cost is 10 or less to play without paying the cost",
                "自分のトラッシュから、コストを支払わずに登場させる特徴に「NSo」を持つデジモンカードを登場コスト合計10まで選ぶ",
                "從我方廢卡區中，選擇擁有「NSo」特徵、登場消耗值合計10以內的數碼寶貝卡，不需耗費消耗值登場",
                "从我方的废弃区中，选择拥有“NSo”特征且登场费用合计最多为10的数码宝贝卡牌，不支付费用登场",
        ),
    }
    ex8_065("EX8-065") {
        DIGIVOLVE_GATE: PromptRef (
            "Suspend this Tamer? Then, the attacking Digimon may digivolve into a Digimon card with [Tyrannomon] in its name or the [Dinosaur] trait in your hand with the digivolution cost reduced by 1.",
                "このテイマーをレストさせる？その後、アタックしているデジモンを、自分の手札の名称に「ティラノモン」を含むか特徴に「恐竜型」を持つデジモンカードに、支払う進化コストを1減らして進化できる。",
                "使此馴獸師休息？之後，攻擊中的該數碼寶貝可以耗費進化消耗值-1進化成我方手牌中名稱包含「巨龍獸」或擁有「恐龍型」特徵的數碼寶貝卡片。",
                "将此驯兽师转换为休息状态？此后，可以将攻击中的该数码宝贝以需支付的进化费用-1进化成我方手牌中名称中包含“巨龙兽”或拥有“恐龙型”特征的数码宝贝卡牌。",
        ),
        DIGIVOLVE_TARGET: PromptRef (
            "Choose 1 Digimon card with [Tyrannomon] in its name or the [Dinosaur] trait from your hand for that Digimon to digivolve into",
                "そのデジモンの進化先となる、自分の手札の名称に「ティラノモン」を含むか特徴に「恐竜型」を持つデジモンカード1枚を選ぶ",
                "選擇我方手牌中1張名稱包含「巨龍獸」或擁有「恐龍型」特徵的數碼寶貝卡片，讓該數碼寶貝進化",
                "选择我方手牌中1张名称中包含“巨龙兽”或拥有“恐龙型”特征的数码宝贝卡牌，让该数码宝贝进化",
        ),
    }
    ex8_066("EX8-066") {
        SUSPEND_GATE: PromptRef (
            "Suspend this Tamer to trash any 1 digivolution card from your opponent's Digimon?",
                "このテイマーをレストさせることで、相手のデジモンの進化元を1枚破棄する？",
                "使此馴獸師休息，廢除對方數碼寶貝的 1 張進化元？",
                "将此驯兽师转换为休息状态，丢弃对方数码宝贝的 1 张进化源？",
        ),
        TRASH_PICK: PromptRef (
            "Choose 1 digivolution card under your opponent's Digimon to trash",
                "破棄する相手のデジモンの進化元を1枚選ぶ",
                "選擇 1 張要廢除的、對方數碼寶貝的進化元",
                "选择 1 张要丢弃的、对方数码宝贝的进化源",
        ),
    }
    ex8_067("EX8-067") {
        SUSPEND_GATE: PromptRef (
            "Suspend this Tamer to place up to 2 [Mineral]/[Rock] trait cards from your trash as that Digimon's bottom digivolution cards?",
                "このテイマーをレストさせることで、自分のトラッシュから特徴に「鉱物型」/「鉱石型」を持つカード2枚までをそのデジモンの進化元の下に置く？",
                "使此馴獸師休息，從我方廢卡區中，將至多2張擁有「礦物型」/「礦石型」特徵的卡片放置在該數碼寶貝進化元最下面？",
                "将此驯兽师转换为休息状态，从我方的废弃区中，将最多2张拥有“矿物型”/“矿石型”特征的卡牌置于该数码宝贝进化源最下方？",
        ),
        PLACE_PICK: PromptRef (
            "Choose up to 2 [Mineral]/[Rock] trait cards from your trash to place as that Digimon's bottom digivolution cards",
                "そのデジモンの進化元の下に置く、特徴に「鉱物型」/「鉱石型」を持つカードを自分のトラッシュから2枚まで選ぶ",
                "從我方廢卡區中，選擇至多2張擁有「礦物型」/「礦石型」特徵的卡片，放置在該數碼寶貝進化元最下面",
                "从我方的废弃区中，选择最多2张拥有“矿物型”/“矿石型”特征的卡牌，置于该数码宝贝进化源最下方",
        ),
    }
    ex8_068("EX8-068") {
        PLAY_GATE: PromptRef (
            "Play 1 level 5 or lower Digimon card with the [DS] trait from your hand without paying the cost?",
                "自分の手札から、特徴に「DS」を持つLv.5以下のデジモンカード1枚をコストを支払わずに登場させる？",
                "從我方手牌不需耗費消耗值登場1張擁有「DS」特徵、Lv.5以下的數碼寶貝卡片？",
                "从我方手牌不支付费用登场1张拥有“DS”特征且等级不高于Lv.5的数码宝贝卡牌？",
        ),
    }
    ex8_069("EX8-069") {
        PLAY_GATE: PromptRef (
            "Play 1 level 5 or lower [NSp] trait Digimon card from your hand without paying the cost?",
                "自分の手札から、特徴に「NSp」を持つLv.5以下のデジモンカード1枚をコストを支払わずに登場させる？",
                "從我方手牌中，不需耗費消耗值登場1張擁有「NSp」特徵且Lv.5以下的數碼寶貝卡？",
                "从我方的手牌中，不支付费用登场1张拥有“NSp”特征且等级不高于Lv.5的数码宝贝卡牌？",
        ),
    }
    ex8_070("EX8-070") {
        MAIN_GATE: PromptRef (
            "Trash 1 digivolution card of 1 of your [Mineral]/[Rock] Digimon to give it ＜Collision＞, ＜Piercing＞, ＜Reboot＞, +3000 DP and immunity to your opponent's return effects until the end of your opponent's turn?",
                "特徴に「鉱物型」/「鉱石型」を持つ自分のデジモン1体の進化元を1枚破棄して、相手のターン終了まで、そのデジモンに≪衝突≫≪貫通≫≪再起動≫とDP+3000を与え、相手の効果で手札/デッキに戻らなくする？",
                "廢除我方 1 隻擁有「礦物型」/「礦石型」特徵的數碼寶貝的 1 張進化元，在對方回合結束前，使該數碼寶貝獲得《衝突》《貫通》《再起動》、DP 值+3000，且不會因對方的效果而放回手牌/卡組？",
                "丢弃我方 1 只拥有「矿物型」/「矿石型」特征的数码宝贝的 1 张进化源，直到对方的回合结束为止，使该数码宝贝获得《冲突》《贯通》《重启》效果、DP+3000，且不会因对方的效果被放回到手牌/卡组？",
        ),
        BENEFIT_PICK: PromptRef (
            "Choose 1 of your Digimon with the [Mineral] or [Rock] trait to trash 1 of its digivolution cards and give it ＜Collision＞, ＜Piercing＞, ＜Reboot＞, +3000 DP and protection from being returned to hands or decks by opponent effects until the end of your opponent's turn",
                "進化元1枚を破棄し、相手のターン終了まで≪衝突≫と≪貫通≫と≪再起動≫を得て、相手の効果で手札/デッキに戻らず、DP+3000する、特徴に「鉱物型」/「鉱石型」を持つ自分のデジモン1体を選ぶ",
                "選擇我方1隻擁有「礦物型」或「礦石型」特徵的數碼寶貝，廢除其1張進化元卡，使其在對方回合結束前獲得《衝突》《貫通》《再起動》、不會因對方的效果而放回手牌/卡組，且DP值+3000",
                "选择我方1只拥有“矿物型”或“矿石型”特征的数码宝贝，丢弃其1张进化源，使其直到对方的回合结束为止获得《冲突》《贯通》《重启》效果、不会因对方的效果被放回到手牌/卡组，且DP+3000",
        ),
        TRASH_DV_PICK: PromptRef (
            "Choose 1 digivolution card from 1 of your Digimon with the [Mineral] or [Rock] trait to trash as the cost",
                "コストとして破棄する、特徴に「鉱物型」/「鉱石型」を持つ自分のデジモン1体の進化元1枚を選ぶ",
                "從我方1隻擁有「礦物型」/「礦石型」特徵的數碼寶貝進化元中，選擇要作為費用廢除的1張卡片",
                "选择要作为费用丢弃的我方1只拥有“矿物型”/“矿石型”特征的数码宝贝的1张进化源",
        ),
        LOWEST_DELETE: PromptRef (
            "Choose 1 of your opponent's Digimon with the lowest play cost to delete",
                "消滅させる登場コストが最も低い相手のデジモンを1体選ぶ",
                "選擇要消滅的1隻登場消耗值最低的對方數碼寶貝",
                "选择要消灭的登场费用最低的 1 只对方数码宝贝",
        ),
    }
    ex8_071("EX8-071") {
        PLAY_GATE: PromptRef (
            "Play 1 level 5 or lower Digimon card with the [NSo] trait from your hand without paying the cost?",
                "自分の手札から、特徴に「NSo」を持つLv.5以下のデジモンカード1枚をコストを支払わずに登場させる？",
                "從我方手牌不需耗費消耗值登場1張擁有「NSo」特徵、Lv.5以下的數碼寶貝卡片？",
                "从我方手牌不支付费用登场1张拥有“NSo”特征且等级不高于Lv.5的数码宝贝卡牌？",
        ),
    }
    ex8_072("EX8-072") {
        TRASH_RETURN_GATE: PromptRef (
            "Return this card from your trash to the bottom of the deck to activate its [Main] effects?",
                "トラッシュのこのカードをデッキの下に戻すことで、このカードの【メイン】効果を発揮する？",
                "將我方廢卡區的這張卡片放回卡組下面，發揮這張卡片的【主要】效果？",
                "将我方废弃区的此卡牌放回到卡组最下方，发动此卡牌的【主要】效果？",
        ),
        OPP_DISCARD: PromptRef (
            "Trash 1 card from your hand",
                "手札から1枚を破棄する",
                "從自身手牌中廢除1張卡片",
                "从自身的手牌中丢弃1张卡牌",
        ),
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon within the level maximum to delete",
                "消滅させる、Lv.上限以下の相手のデジモンを1体選ぶ",
                "選擇對方1隻Lv.未超過此效果上限的數碼寶貝消滅",
                "选择对方1只等级未超过此效果上限的数码宝贝消灭",
        ),
    }
    ex8_073("EX8-073") {
        DEBUFF_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to get -4000 DP until the end of their turn",
                "相手のターン終了までDP-4000する相手のデジモンを1体選ぶ",
                "選擇1隻對方數碼寶貝，使其在對方回合結束前DP值-4000",
                "选择1只对方的数码宝贝，使其直到对方的回合结束为止DP-4000",
        ),
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with 10000 DP or lower to delete",
                "消滅させるDP10000以下の相手のデジモンを1体選ぶ",
                "選擇要消滅的1隻DP值10000以下的對方數碼寶貝",
                "选择要消灭的1只DP不高于10000的对方数码宝贝",
        ),
    }
