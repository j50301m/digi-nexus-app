    bt24_030("BT24-030") {
        UNSUSPEND_GATE: PromptRef (
            "Unsuspend this Digimon?",
                "このデジモンをアクティブにする？",
                "將此數碼寶貝置為活動狀態？",
                "将此数码宝贝转换为活跃状态？",
        ),
        RESCUE_GATE: PromptRef (
            "Suspend this Digimon to prevent your Digimon with the [TS] trait or [Aqua] or [Sea Animal] in any of their traits from leaving the battle area by your opponent's effects?",
                "このデジモンをレストさせて、特徴に「水棲」を含むか特徴に「TS」を持つ自分のデジモンが相手の効果でバトルエリアを離れないようにする？",
                "使此數碼寶貝休息，使我方含有「水棲」特徵或擁有「TS」特徵的數碼寶貝不會因對方的效果而離開戰鬥區？",
                "将此数码宝贝转换为休息状态，使我方特征中包含“水栖”或拥有“TS”特征的数码宝贝不会因对方效果而离开战斗区？",
        ),
    }
    bt24_031("BT24-031") {
        GROUP_ILIAD: HeadingRef (
            "card with the [Iliad] trait",
                "特徴に「イリアス」を持つカード",
                "擁有「伊利亞斯」特徵的卡片",
                "拥有“伊利亚斯”特征的卡牌",
        ),
        GROUP_TS: HeadingRef (
            "card with the [TS] trait",
                "特徴に「TS」を持つカード",
                "擁有「TS」特徵的卡片",
                "拥有“TS”特征的卡牌",
        ),
        ADD_ILIAD: PromptRef (
            "Choose 1 revealed card with the [Iliad] trait to add to your hand",
                "オープンしたカードから、[イリアス]の特徴を持つカードを1枚手札に加える",
                "從翻開的卡片中選擇 1 張擁有「伊利亞斯」特徵的卡片加入手牌",
                "从翻开的卡牌中选择1张拥有“伊利亚斯”特征的卡牌加入手牌",
        ),
        ADD_TS: PromptRef (
            "Choose 1 revealed card with the [TS] trait to add to your hand",
                "オープンしたカードから、[TS]の特徴を持つカードを1枚手札に加える",
                "從翻開的卡片中選擇 1 張擁有「TS」特徵的卡片加入手牌",
                "从翻开的卡牌中选择1张拥有“TS”特征的卡牌加入手牌",
        ),
        ADD_SECURITY_GATE: PromptRef (
            "Add your top security card to the hand?",
                "自分のセキュリティの一番上のカードを手札に加える？",
                "將我方安全區最上面的1張卡片加入手牌？",
                "将我方安防区最上方的1张卡牌加入手牌？",
        ),
    }
    bt24_032("BT24-032") {
        GROUP_APPMON: HeadingRef (
            "card with the [Appmon] trait",
                "特徴に「アプモン」を持つカード",
                "擁有「APP獸」特徵的卡片",
                "拥有“应用兽”特征的卡牌",
        ),
        GROUP_SYSTEM: HeadingRef (
            "card with the [System] or [Transmutation] trait",
                "特徴に「システム」/「変化」を持つカード",
                "擁有「系統」/「變化」特徵的卡片",
                "拥有“系统”/“变化”特征的卡牌",
        ),
        ADD_APPMON: PromptRef (
            "Choose 1 revealed card with the [Appmon] trait to add to your hand",
                "オープンしたカードから、[アプモン]の特徴を持つカードを1枚手札に加える",
                "從翻開的卡片中選擇 1 張擁有「APP獸」特徵的卡片加入手牌",
                "从翻开的卡牌中选择 1 张拥有“应用兽”特征的卡牌加入手牌",
        ),
        ADD_SYSTEM: PromptRef (
            "Choose 1 revealed card with the [System] or [Transmutation] trait to add to your hand",
                "オープンしたカードから、[システム]か[変化]の特徴を持つカードを1枚手札に加える",
                "從翻開的卡片中選擇 1 張擁有「系統」或「變化」特徵的卡片加入手牌",
                "从翻开的卡牌中选择 1 张拥有“系统”或“变化”特征的卡牌加入手牌",
        ),
        DEBUFF_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to get -2000 DP for the turn",
                "このターンの間、DP-2000する相手のデジモンを1体選ぶ",
                "選擇對方 1 隻數碼寶貝，這個回合 DP值-2000",
                "选择 1 只对方数码宝贝，本回合 DP-2000",
        ),
    }
    bt24_034("BT24-034") {
        COST_GATE: PromptRef (
            "Add your top security card to the hand? (You may then play 1 Tamer card with the [TS] trait from your hand without paying the cost.)",
                "自分のセキュリティの一番上のカードを手札に加える？（その後、手札から[TS]の特徴を持つテイマーカード1枚をコストを支払わず登場できる）",
                "將我方安全區最上面的1張卡片加入手牌？（之後可以不需耗費消耗值登場 1 張手牌中擁有「TS」特徵的馴獸師卡）",
                "将我方安防区最上方的1张卡牌加入手牌？（之后可以不支付费用登场 1 张手牌中拥有“TS”特征的驯兽师卡牌）",
        ),
        PLAY_PICK: PromptRef (
            "Choose the Tamer card with the [TS] trait to play without paying the cost",
                "コストを支払わず登場させる特徴に[TS]を持つテイマーカードを1枚選ぶ",
                "選擇要不需耗費消耗值登場的擁有「TS」特徵的馴獸師卡",
                "选择要不支付费用登场的拥有“TS”特征的驯兽师卡牌",
        ),
    }
    bt24_035("BT24-035") {
        DNA_SET_PROMPT: PromptRef (
            "Choose the [Silphymon] in your hand to DNA digivolve into and 2 of your Digimon as its sources",
                "ジョグレス進化する手札の「シルフィーモン」と、素材となる自分のデジモン2体を選ぶ",
                "選擇要合體進化成的手牌「人面戰鷹獸」，以及作為素材的 2 隻我方數碼寶貝",
                "选择要合步进化成的手牌「西尔芙兽」，以及作为素材的 2 只我方数码宝贝",
        ),
        DEBUFF_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to get -3000 DP for the turn",
                "ターン終了まで、DP-3000する相手のデジモンを1体選ぶ",
                "選擇對方 1 隻數碼寶貝，這個回合 DP值-3000",
                "选择对方 1 只数码宝贝，本回合 DP-3000",
        ),
    }
    bt24_036("BT24-036") {
        DEBUFF_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to get -3000 DP for the turn",
                "ターン終了まで、DP-3000する相手のデジモンを1体選ぶ",
                "選擇對方1隻數碼寶貝，在這個回合結束前使其DP值-3000",
                "选择对方1只数码宝贝，直到本回合结束为止使其DP-3000",
        ),
        LINK_DEBUFF_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to get -5000 DP for the turn",
                "ターン終了まで、DP-5000する相手のデジモンを1体選ぶ",
                "選擇對方1隻數碼寶貝，在這個回合結束前使其DP值-5000",
                "选择对方1只数码宝贝，直到本回合结束为止使其DP-5000",
        ),
    }
    bt24_037("BT24-037") {
        DEBUFF_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to get -5000 DP for the turn",
                "ターン終了まで、DP-5000する相手のデジモンを1体選ぶ",
                "選擇1隻對方數碼寶貝：這個回合DP值-5000",
                "选择1只对方数码宝贝：本回合DP-5000",
        ),
        ATTACK_PICK: PromptRef (
            "Choose 1 of your Digimon to attack with",
                "アタックする自分のデジモンを1体選ぶ",
                "選擇要進行攻擊的我方數碼寶貝 1 隻",
                "选择要进行攻击的我方数码宝贝 1 只",
        ),
        GRANT_PICK: PromptRef (
            "Choose 1 of your Digimon to gain ＜Security A. +1＞ and +5000 DP for the turn",
                "ターン終了まで、≪Sアタック+1≫とDP+5000を得る自分のデジモンを1体選ぶ",
                "選擇 1 隻我方數碼寶貝：這個回合獲得《S攻擊+1》且DP值+5000",
                "选择 1 只我方数码宝贝：本回合获得《安防攻击+1》效果且DP+5000",
        ),
        PLAY_GATE: PromptRef (
            "Play 1 level 4 or lower yellow, red or [TS] trait Digimon card from this Digimon's digivolution cards without paying the cost?",
                "このデジモンの進化元から、特徴に「TS」を持つか黄/赤の、Lv.4以下のデジモンカード1枚をコストを支払わず登場させる？",
                "不需耗費消耗值，從此數碼寶貝的進化元登場 1 張 Lv.4 以下的黃色、紅色或擁有「TS」特徵的數碼寶貝卡？",
                "不支付费用，从此数码宝贝的进化源登场 1 张 等级不高于Lv.4，且（颜色为黄色/红色或拥有“TS”特征）的数码宝贝卡牌？",
        ),
        PLAY_PICK: PromptRef (
            "Choose the Digimon card to play from the digivolution cards",
                "進化元から登場させるデジモンカードを選ぶ",
                "選擇要從進化元登場的數碼寶貝卡",
                "选择要从进化源登场的数码宝贝卡牌",
        ),
    }
    bt24_038("BT24-038") {
        LINK_SELF_GATE: PromptRef (
            "Link 1 level 4 or lower Digimon card from your hand or this Digimon's digivolution cards to this Digimon without paying the cost?",
                "自分の手札かこのデジモンの進化元から、Lv.4以下のデジモンカード1枚をこのデジモンにコストを支払わずにリンクする？",
                "從我方手牌中或此數碼寶貝的進化元中，不需耗費消耗值將 1 張 Lv.4 以下的數碼寶貝卡與此數碼寶貝連線？",
                "从我方手牌中或此数码宝贝的进化源中，不支付费用将 1 张等级不高于Lv.4的数码宝贝卡牌与此数码宝贝链接？",
        ),
        LINK_SELF_PICK: PromptRef (
            "Choose 1 level 4 or lower Digimon card from your hand or this Digimon's digivolution cards to link to this Digimon",
                "自分の手札かこのデジモンの進化元から、このデジモンにリンクするLv.4以下のデジモンカード1枚を選ぶ",
                "從我方手牌中或此數碼寶貝的進化元中，選擇 1 張 Lv.4 以下的數碼寶貝卡與此數碼寶貝連線",
                "从我方手牌中或此数码宝贝的进化源中，选择 1 张等级不高于Lv.4的数码宝贝卡牌与此数码宝贝链接",
        ),
        LINKED_DEBUFF_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to get -7000 DP for the turn",
                "ターン終了まで、DP-7000する相手のデジモンを1体選ぶ",
                "選擇對方 1 隻數碼寶貝，這個回合 DP值-7000",
                "选择对方 1 只数码宝贝，本回合 DP-7000",
        ),
    }
    bt24_040("BT24-040") {
        TRASH_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to trash all of its digivolution cards",
                "進化元を全て破棄する相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝：廢除其全部進化元卡",
                "选择 1 只对方数码宝贝：丢弃其全部进化源",
        ),
        LOCK_PICK: PromptRef (
            "Choose 2 of your opponent's Digimon or Tamers that can't suspend or activate [When Digivolving] effects until their turn ends",
                "相手のターン終了まで、レストできず【進化時】効果を発揮しない相手のデジモン/テイマーを2体選ぶ",
                "選擇 2 隻對方數碼寶貝或馴獸師：直到對方回合結束無法休息、不發揮【進化時】效果",
                "选择 2 只对方数码宝贝或驯兽师：直到对方的回合结束无法转换为休息状态、不发动【进化时】效果",
        ),
        RESCUE_GATE: PromptRef (
            "Place 1 other Digimon with no digivolution cards as the bottom security card so all of your leaving Digimon with the [TS] trait don't leave the battle area?",
                "進化元を持たない他のデジモン1体をセキュリティの下に置いて、離れようとしている特徴に[TS]を持つ自分のデジモン全てがバトルエリアを離れないようにする？",
                "將1隻其他未持有進化元的數碼寶貝放置在安全區下面，使其中即將離開、我方擁有「TS」特徵的數碼寶貝全體不離開戰鬥區？",
                "将另1只没有进化源的数码宝贝置于安防区最下方，使其中将要离开、我方拥有“TS”特征的所有数码宝贝不会离开战斗区？",
        ),
        RESCUE_PICK: PromptRef (
            "Choose the other Digimon with no digivolution cards to place as the bottom security card",
                "セキュリティの下に置く、進化元を持たない他のデジモンを1体選ぶ",
                "選擇要放置在安全區下面的、未持有進化元的其他數碼寶貝",
                "选择要置于安防区最下方的、没有进化源的其他数码宝贝",
        ),
    }
    bt24_041("BT24-041") {
        DEDIGI_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon for ＜De-Digivolve 1＞ for each of your Digimon",
                "自分のデジモン1体ごとに≪退化1≫する相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝：我方每有 1 隻數碼寶貝，將其《退化1》",
                "选择 1 只对方数码宝贝：我方每存在 1 只数码宝贝，将其《退化1》",
        ),
    }
    bt24_043("BT24-043") {
        GROUP_SHAMAN_OR_BEASTLIKE: HeadingRef (
            "Digimon card with the [Shaman] trait or with [Beast], [Animal] or [Sovereign], other than [Sea Animal], in any of its traits",
                "特徴に「獣」を含むか特徴に「神人型」を持つデジモンカード",
                "含有「獸」特徵或擁有「神人型」特徵的數碼寶貝卡",
                "特征中包含“兽”或拥有“神人型”特征的数码宝贝卡牌",
        ),
        GROUP_TS: HeadingRef (
            "card with the [TS] trait",
                "特徴に「TS」を持つカード",
                "擁有「TS」特徵的卡片",
                "拥有“TS”特征的卡牌",
        ),
        ADD_BEAST_PICK: PromptRef (
            "Choose 1 Digimon card with the [Shaman] trait or with [Beast]/[Animal]/[Sovereign] (other than [Sea Animal]) in any of its traits to add to the hand",
                "手札に加える、特徴に「獣」を含むか特徴に「神人型」を持つデジモンカードを1枚選ぶ",
                "選擇要加入手牌的 1 張含有「獸」特徵或擁有「神人型」特徵的數碼寶貝卡",
                "选择要加入手牌的 1 张特征中包含“兽”或拥有“神人型”特征的数码宝贝卡牌",
        ),
        ADD_TS_PICK: PromptRef (
            "Choose 1 card with the [TS] trait to add to the hand",
                "手札に加える、特徴に「TS」を持つカードを1枚選ぶ",
                "選擇要加入手牌的 1 張擁有「TS」特徵的卡片",
                "选择要加入手牌的 1 张拥有「TS」特征的卡牌",
        ),
        SUSPEND_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to suspend",
                "レストさせる相手のデジモンを1体選ぶ",
                "選擇要使其休息的對方數碼寶貝 1 隻",
                "选择要转换为休息状态的对方数码宝贝 1 只",
        ),
    }
    bt24_044("BT24-044") {
        GROUP_SHOTO_ADD: HeadingRef (
            "[Shoto Kazama]",
                "「風真照人」",
                "「風真照人」",
                "“风真照人”",
        ),
        GROUP_BIRD_VORTEX_ADD: HeadingRef (
            "card with [Avian] or [Bird] in any of its traits or the [Vortex Warriors] trait",
                "特徴に「鳥」を含むか特徴に「ヴォルテクスウォリアー」を持つカード",
                "含有「鳥」特徵或擁有「渦旋戰士」特徵的卡片",
                "特征中包含“鸟”或拥有“旋风战士”特征的卡牌",
        ),
        SUSPEND_GATE: PromptRef (
            "Suspend 1 level 6 or lower Digimon? If this effect suspends your Digimon, reveal your top 3 deck cards, add 1 [Shoto Kazama] and 1 card with [Avian] or [Bird] in its traits or the [Vortex Warriors] trait to your hand, and return the rest to the deck bottom.",
                "Lv.6以下のデジモン1体をレストさせる？この効果で自分のデジモンがレストしたなら、自分のデッキの上から3枚オープンし、その中の「風真照人」1枚と特徴に「鳥」を含むか特徴に「ヴォルテクスウォリアー」を持つカード1枚を手札に加え、残りはデッキの下に戻す。",
                "使 1 隻 Lv.6 以下的數碼寶貝休息？若我方數碼寶貝因此效果休息，從我方卡組最上面翻開 3 張卡片，將其中 1 張「風真照人」和 1 張含有「鳥」特徵或擁有「渦旋戰士」特徵的卡片加入手牌，其餘放回卡組下面。",
                "将 1 只等级不高于Lv.6的数码宝贝转换为休息状态？若通过此效果将我方数码宝贝转换为休息状态，则翻开我方卡组最上方的 3 张卡牌，将其中 1 张“风真照人”和 1 张特征中包含“鸟”或拥有“旋风战士”特征的卡牌加入手牌，剩余卡牌放回到卡组最下方。",
        ),
        SUSPEND_PICK: PromptRef (
            "Choose 1 level 6 or lower Digimon to suspend (either side)",
                "レストさせるLv.6以下のデジモンを1体選ぶ（お互いのデジモンから）",
                "選擇要使其休息的 Lv.6 以下數碼寶貝 1 隻（雙方皆可）",
                "选择要转换为休息状态的 1 只等级不高于Lv.6的数码宝贝（双方皆可）",
        ),
        ADD_SHOTO_PICK: PromptRef (
            "Choose 1 [Shoto Kazama] to add to the hand",
                "手札に加える「風真照人」を1枚選ぶ",
                "選擇要加入手牌的 1 張「風真照人」",
                "选择要加入手牌的 1 张「风真照人」",
        ),
        ADD_BIRD_PICK: PromptRef (
            "Choose 1 card with [Avian]/[Bird] in any of its traits or the [Vortex Warriors] trait to add to the hand",
                "手札に加える、特徴に「鳥」を含むか特徴に「ヴォルテクスウォリアー」を持つカードを1枚選ぶ",
                "選擇要加入手牌的 1 張任一特徵含有「鳥」或擁有「渦旋戰士」特徵的卡片",
                "选择要加入手牌的 1 张任一特征包含「鸟」或拥有「旋风战士」特征的卡牌",
        ),
    }
    bt24_045("BT24-045") {
        TRASH_GATE: PromptRef (
            "Trash 1 card in your hand to suspend 1 of your opponent's Digimon (it can't unsuspend in their next unsuspend phase)?",
                "自分の手札1枚を破棄して、相手のデジモン1体をレストさせる（次の相手のアクティブフェイズでは、そのデジモンはアクティブにならない）？",
                "廢除我方手牌1張，使對方1隻數碼寶貝休息（在下一個對方活動階段，該數碼寶貝無法為活動狀態）？",
                "丢弃我方的1张手牌，将对方1只数码宝贝转换为休息状态（在下个对方的激活阶段中，该数码宝贝无法转换为活跃状态）？",
        ),
        TRASH_PICK: PromptRef (
            "Choose 1 card in your hand to trash",
                "破棄する手札を1枚選ぶ",
                "選擇要廢除的我方手牌1張",
                "选择要丢弃的我方的1张手牌",
        ),
        SUSPEND_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to suspend (it can't unsuspend in their next unsuspend phase)",
                "レストさせる相手のデジモンを1体選ぶ（次の相手のアクティブフェイズでアクティブにならない）",
                "選擇要使其休息的對方1隻數碼寶貝（在下一個對方活動階段，該數碼寶貝無法為活動狀態）",
                "选择要转换为休息状态的对方数码宝贝 1 只（下个对方的激活阶段无法转换为活跃状态）",
        ),
    }
    bt24_046("BT24-046") {
        SUSPEND_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to suspend",
                "レストさせる相手のデジモンを1体選ぶ",
                "選擇要使其休息的對方數碼寶貝 1 隻",
                "选择要转换为休息状态的对方数码宝贝 1 只",
        ),
    }
    bt24_047("BT24-047") {
        SUSPEND_GATE: PromptRef (
            "Suspend 1 Digimon on either side? If this effect suspends your Digimon, unsuspend 1 of your Digimon with [Avian] or [Bird] in its traits or the [Vortex Warriors] trait. If this effect unsuspends it, that Digimon may attack.",
                "自分か相手のデジモン1体をレストさせる？この効果で自分のデジモンがレストしたなら、特徴に「鳥」を含むか特徴に「ヴォルテクスウォリアー」を持つ自分のデジモン1体をアクティブにし、この効果でアクティブになったなら、そのデジモンでアタックできる。",
                "使我方或對方 1 隻數碼寶貝休息？若我方數碼寶貝因此效果休息，將我方 1 隻含有「鳥」特徵或擁有「渦旋戰士」特徵的數碼寶貝置為活動狀態，若因此效果置為活動狀態，可以使用該數碼寶貝進行攻擊。",
                "将我方或对方 1 只数码宝贝转换为休息状态？若通过此效果将我方数码宝贝转换为休息状态，则将我方 1 只特征中包含“鸟”或拥有“旋风战士”特征的数码宝贝转换为活跃状态，若通过此效果转换为活跃状态，则可以用该数码宝贝进行攻击。",
        ),
        SUSPEND_PICK: PromptRef (
            "Choose 1 Digimon to suspend (yours or your opponent's)",
                "レストさせるデジモン1体を選ぶ（自分か相手）",
                "選擇 1 隻要使其休息的數碼寶貝（我方或對方的）",
                "选择 1 只要转换为休息状态的数码宝贝（我方或对方的）",
        ),
        UNSUSPEND_PICK: PromptRef (
            "Choose 1 of your Digimon with [Avian]/[Bird] in any of its traits or the [Vortex Warriors] trait to unsuspend",
                "アクティブにする、特徴に「鳥」を含むか特徴に「ヴォルテクスウォリアー」を持つ自分のデジモンを1体選ぶ",
                "選擇要置為活動狀態的 1 隻任一特徵含有「鳥」或擁有「渦旋戰士」特徵的我方數碼寶貝",
                "选择要转换为活跃状态的 1 只任一特征包含「鸟」或拥有「旋风战士」特征的我方数码宝贝",
        ),
    }
    bt24_048("BT24-048") {
        HATCH_GATE: PromptRef (
            "Hatch in your breeding area?",
                "自分の育成エリアに孵化する？",
                "在我方育成區進行孵化？",
                "在我方的养成区中孵化？",
        ),
        DIGIV_PICK: PromptRef (
            "Choose 1 level 5 or lower Digimon card with [Avian] or [Bird] in any of its traits in your hand for your breeding-area Digimon with [Avian] or [Bird] in any of its traits to digivolve into without paying the cost",
                "育成エリアの特徴に「鳥」を含む自分のデジモン1体がコストを支払わずに進化する、手札の特徴に「鳥」を含むLv.5以下のデジモンカード1枚を選ぶ",
                "選擇進化成的卡片：從我方手牌中選擇1張含有「鳥」特徵、Lv.5以下的數碼寶貝卡，讓我方育成區含有「鳥」特徵的數碼寶貝不需耗費消耗值進化成該卡片",
                "选择进化成的卡牌：从我方的手牌中选择1张特征中包含“鸟”且等级不高于Lv.5的数码宝贝卡牌，将我方养成区中特征中包含“鸟”的数码宝贝不支付费用进化成该卡牌",
        ),
        UNSUSPEND_GATE: PromptRef (
            "Unsuspend this Digimon?",
                "このデジモンをアクティブにする？",
                "將此數碼寶貝置為活動狀態？",
                "将此数码宝贝转换为活跃状态？",
        ),
    }
    bt24_049("BT24-049") {
        SUSPEND_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to suspend",
                "レストさせる相手のデジモンを1体選ぶ",
                "選擇要使其休息的對方數碼寶貝 1 隻",
                "选择要转换为休息状态的对方数码宝贝 1 只",
        ),
        RETURN_PICK: PromptRef (
            "Choose the opponent's suspended Digimon with the lowest DP to return to the hand",
                "手札に戻す、最もDPの低いレスト状態の相手のデジモンを選ぶ",
                "選擇要放回手牌的、DP 值最低的休息狀態對方數碼寶貝",
                "选择要放回手牌的、DP 最低的休息状态对方数码宝贝",
        ),
    }
    bt24_050("BT24-050") {
        UNSUSPEND_PICK: PromptRef (
            "Choose 1 of your Digimon to unsuspend",
                "アクティブにする自分のデジモンを1体選ぶ",
                "選擇要置為活動狀態的我方數碼寶貝 1 隻",
                "选择要转换为活跃状态的我方数码宝贝 1 只",
        ),
        NO_UNSUSPEND_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon or Tamers that can't unsuspend until their turn ends",
                "相手のターン終了までアクティブにならない相手のデジモン/テイマーを1体選ぶ",
                "選擇對方 1 隻數碼寶貝或馴獸師：直到對方回合結束無法變為活動狀態",
                "选择对方 1 只数码宝贝或驯兽师：直到对方的回合结束无法转换为活跃状态",
        ),
        PLAY_GATE: PromptRef (
            "Play 1 Digimon card with 4000 DP or less and the [Iliad] trait or [Beast], [Animal] or [Sovereign], other than [Sea Animal], in any of its traits from your hand without paying the cost?",
                "自分の手札から、DP4000以下の、特徴に「獣」を含むか特徴に「イリアス」を持つデジモンカード1枚をコストを支払わずに登場させる？",
                "從我方手牌中，不需耗費消耗值登場 1 張 DP值4000 以下、含有「獸」特徵或擁有「伊利亞斯」特徵的數碼寶貝卡？",
                "从我方的手牌中，不支付费用登场 1 张 DP 不高于 4000，且特征中包含“兽”或拥有“伊利亚斯”特征的数码宝贝卡牌？",
        ),
    }
    bt24_051("BT24-051") {
        SUSPEND_PICK: PromptRef (
            "Choose 2 of your opponent's Digimon or Tamers to suspend",
                "レストさせる相手のデジモン/テイマー2体を選ぶ",
                "選擇要使其休息的對方2隻數碼寶貝/馴獸師",
                "选择要转换为休息状态的对方2只数码宝贝/驯兽师",
        ),
        PUMP_PICK: PromptRef (
            "Choose 1 of your Digimon: it gains +5000 DP for the turn and must attack an opponent's Digimon",
                "ターン終了までDP+5000され、相手のデジモンにアタックする自分のデジモン1体を選ぶ",
                "選擇我方1隻數碼寶貝，在這個回合結束前DP值+5000，並必須攻擊對方的數碼寶貝",
                "选择我方的1只数码宝贝，直到本回合结束为止DP+5000，并必须攻击对方的数码宝贝",
        ),
        UNSUSPEND_GATE: PromptRef (
            "Unsuspend 1 of your Digimon?",
                "自分のデジモン1体をアクティブにする？",
                "將我方1隻數碼寶貝置為活動狀態？",
                "将我方的1只数码宝贝转换为活跃状态？",
        ),
        UNSUSPEND_PICK: PromptRef (
            "Choose 1 of your Digimon to unsuspend",
                "アクティブにする自分のデジモンを1体選ぶ",
                "選擇要置為活動狀態的我方1隻數碼寶貝",
                "选择要转换为活跃状态的我方1只数码宝贝",
        ),
    }
    bt24_052("BT24-052") {
        TOKEN_GATE: PromptRef (
            "Play 1 [Diaboromon] Token without paying the cost?",
                "「ディアボロモン」トークン1体をコストを支払わずに登場させる？",
                "不需耗費消耗值登場 1 隻「超惡魔獸」指示物？",
                "不支付费用登场 1 只“超恶魔兽”的替代卡？",
        ),
        SURVIVE_GATE: PromptRef (
            "Delete 1 of your other [Diaboromon] so this Digimon doesn't leave the battle area?",
                "他の自分の「ディアボロモン」1体を消滅させ、このデジモンを離れないようにする？",
                "消滅 1 隻我方其他「超惡魔獸」，使此數碼寶貝不離開戰鬥區域？",
                "消灭我方的另 1 只“超恶魔兽”，使此数码宝贝不会离开战斗区？",
        ),
        SURVIVE_PICK: PromptRef (
            "Choose 1 of your other [Diaboromon] to delete",
                "消滅させる自分の他の「ディアボロモン」を1体選ぶ",
                "選擇要消滅的我方其他「超惡魔獸」1 隻",
                "选择要消灭的我方另 1 只“超恶魔兽”",
        ),
    }
    bt24_054("BT24-054") {
        DIGIVOLVE_GATE: PromptRef (
            "Digivolve this Digimon into [Hisyaryumon] in the hand for a digivolution cost of 3, ignoring digivolution requirements?",
                "このデジモンを手札の「ヒシャリュウモン」に進化条件を無視して進化コスト3で進化させる？",
                "此數碼寶貝要無視進化條件、耗費進化消耗值 3 進化成手牌中的「飛車龍獸」嗎？",
                "将此数码宝贝无视进化条件且支付 3 费用进化成手牌中的“飞车龙兽”？",
        ),
        DIGIVOLVE_PICK: PromptRef (
            "Choose the [Hisyaryumon] in your hand to digivolve into",
                "進化先となる手札の「ヒシャリュウモン」を選ぶ",
                "選擇要進化成的手牌「飛車龍獸」",
                "选择要进化成的手牌“飞车龙兽”",
        ),
        SUSPEND_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon or Tamers (play cost at most this Digimon's) to suspend",
                "このデジモンの登場コスト以下の、レストさせる相手のデジモン/テイマーを1体選ぶ",
                "選擇要使其休息的對方1隻登場消耗值小於等於此數碼寶貝登場消耗值的數碼寶貝/馴獸師",
                "选择要转换为休息状态的对方1只登场费用不高于此数码宝贝登场费用的数码宝贝/驯兽师",
        ),
    }
    bt24_055("BT24-055") {
        PLACE_GATE: PromptRef (
            "Place 1 [Shuu Yulin] from your hand as this Digimon's bottom digivolution card so 1 of your Digimon with the [DigiPolice] or [SEEKERS] trait is unaffected by your opponent's ＜De-Digivolve＞ effects until their turn ends?",
                "自分の手札から「徐月鈴」1枚をこのデジモンの進化元の下に置くことで、相手のターン終了まで、特徴に「デジ対」/「シーカーズ」を持つ自分のデジモン1体が相手の≪退化≫の効果を受けないようにする？",
                "從我方手牌將1張「徐月鈴」放置在此數碼寶貝的進化元最下面，使我方1隻擁有「數對」或「追尋者」特徵的數碼寶貝在對方回合結束前不受對方的《退化》效果影響？",
                "从我方手牌将1张“徐月铃”置于此数码宝贝的进化源最下方，使我方1只拥有“数码部队”或“SEEKERS”特征的数码宝贝直到对方的回合结束为止不受到对方的《退化》效果影响？",
        ),
        PLACE_PICK: PromptRef (
            "Choose the [Shuu Yulin] in your hand to place under this Digimon",
                "このデジモンの進化元の下に置く手札の「徐月鈴」を選ぶ",
                "選擇要放置在此數碼寶貝的進化元最下面的手牌「徐月鈴」",
                "选择要置于此数码宝贝的进化源最下方的手牌“徐月铃”",
        ),
        PROTECT_PICK: PromptRef (
            "Choose 1 of your Digimon with the [DigiPolice] or [SEEKERS] trait: your opponent's ＜De-Digivolve＞ effects don't affect it until their turn ends",
                "相手のターン終了まで相手の≪退化≫の効果を受けない、特徴に「デジ対」/「シーカーズ」を持つ自分のデジモンを1体選ぶ",
                "選擇我方1隻擁有「數對」或「追尋者」特徵的數碼寶貝：在對方回合結束前不受對方的《退化》效果影響",
                "选择我方 1 只拥有“数码部队”/“SEEKERS”特征的数码宝贝：直到对方的回合结束不受对方的《退化》效果影响",
        ),
        SUSPEND_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon or Tamers (play cost at most this Digimon's) to suspend",
                "このデジモンの登場コスト以下の、レストさせる相手のデジモン/テイマーを1体選ぶ",
                "選擇要休息的、登場消耗值小於等於此數碼寶貝登場消耗值的對方數碼寶貝或馴獸師 1 隻",
                "选择要转换为休息状态的、登场费用不高于此数码宝贝登场费用的对方数码宝贝/驯兽师 1 只",
        ),
    }
    bt24_056("BT24-056") {
        PROTECT_PICK: PromptRef (
            "Choose 1 of your [System]/[Life]/[Transmutation] Digimon: your opponent's effects can't return it to hands or decks until their turn ends",
                "相手のターン終了まで相手の効果で手札/デッキに戻らない、特徴に「システム」/「ライフ」/「変化」を持つ自分のデジモンを1体選ぶ",
                "選擇我方 1 隻擁有「系統」/「生活」/「變化」特徵的數碼寶貝，在對方回合結束前不會因對方的效果而放回手牌/卡組",
                "选择我方 1 只拥有“系统”/“生活”/“变化”特征的数码宝贝：直到对方的回合结束不会因对方的效果而放回到手牌/卡组",
        ),
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with a play cost of 5 or less to delete",
                "消滅させる登場コスト5以下の相手のデジモンを1体選ぶ",
                "選擇要消滅的、登場消耗值 5 以下的對方數碼寶貝 1 隻",
                "选择要消灭的、登场费用不高于 5 的对方数码宝贝 1 只",
        ),
    }
    bt24_057("BT24-057") {
        NO_ATTACK_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon: it can't attack players until their turn ends",
                "相手のターン終了までプレイヤーにアタックできなくする相手のデジモン1体を選ぶ",
                "選擇對方 1 隻數碼寶貝：在對方回合結束前無法攻擊玩家",
                "选择对方 1 只数码宝贝：直到对方的回合结束无法攻击玩家",
        ),
        DEDIGIVOLVE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to ＜De-Digivolve 1＞",
                "≪退化1≫させる相手のデジモンを1体選ぶ",
                "選擇要《退化1》的對方數碼寶貝 1 隻",
                "选择要《退化1》的对方数码宝贝 1 只",
        ),
    }
    bt24_058("BT24-058") {
        TAKE_PICK: PromptRef (
            "Choose 1 revealed Digimon or Tamer card with the [Machine], [Cyborg] or [TS] trait to add to the hand or place under a Digimon",
                "オープンしたカードから、特徴に「マシーン型」/「サイボーグ型」/「TS」を持つデジモンカード/テイマーカードを1枚選ぶ",
                "從翻開的卡片中選擇 1 張擁有「機械型」/「生化型」/「TS」特徵的數碼寶貝卡或馴獸師卡",
                "从翻开的卡牌中选择 1 张拥有“机械型”/“改造型”/“TS”特征的数码宝贝卡牌/驯兽师卡牌",
        ),
        DEST_MODE: PromptRef (
            "Add the chosen card to the hand, or place it as a Digimon's bottom digivolution card?",
                "選んだカードを手札に加えるか、自分のデジモンの進化元の下に置く？",
                "將所選卡片加入手牌，或放置在我方數碼寶貝的進化元最下面？",
                "将所选卡牌加入手牌，或置于我方数码宝贝的进化源最下方？",
        ),
        MODE_ADD_TO_HAND: PromptRef (
            "Add it to the hand", "手札に加える", "加入手牌", "加入手牌",
        ),
        MODE_PLACE_UNDER_DIGI: PromptRef (
            "Place it as a Digimon's bottom digivolution card",
                "自分のデジモンの進化元の下に置く",
                "放置在我方數碼寶貝的進化元最下面",
                "置于我方数码宝贝的进化源最下方",
        ),
        HOST_PICK: PromptRef (
            "Choose your Digimon with the [Machine], [Cyborg] or [TS] trait to receive the card as its bottom digivolution card",
                "そのカードを進化元の下に置く、特徴に「マシーン型」/「サイボーグ型」/「TS」を持つ自分のデジモンを選ぶ",
                "選擇要在其進化元最下面放置該卡片、我方擁有「機械型」或「生化型」或「TS」特徵的數碼寶貝",
                "选择要将该卡牌置于其进化源最下方、我方拥有“机械型”或“改造型”或“TS”特征的数码宝贝",
        ),
    }
    bt24_059("BT24-059") {
        DEDIGI_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to ＜De-Digivolve 1＞",
                "≪退化1≫する相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝進行《退化1》",
                "选择 1 只对方数码宝贝进行《退化1》",
        ),
        PLAY_GATE: PromptRef (
            "Play 1 revealed play cost 7 or lower card with the [TS] trait suspended without paying the cost?",
                "オープンしたカードから、特徴に「TS」を持つ登場コスト7以下のカード1枚をコストを支払わずにレスト状態で登場させる？",
                "從翻開的卡片中，不需耗費消耗值以休息狀態登場 1 張擁有「TS」特徵且登場消耗值 7 以下的卡片？",
                "从翻开的卡牌中，不支付费用以休息状态登场 1 张拥有“TS”特征且登场费用不高于 7 的卡牌？",
        ),
        PLACE_GATE: PromptRef (
            "Place 1 of your other Digimon as this Digimon's bottom digivolution card so this Digimon unsuspends?",
                "自分の他のデジモン1体をこのデジモンの進化元の下に置き、このデジモンをアクティブにする？",
                "將我方 1 隻其他數碼寶貝放置在此數碼寶貝的進化元下面，使此數碼寶貝置為活動狀態？",
                "将我方 1 只其他数码宝贝置于此数码宝贝进化源最下方，使此数码宝贝转换为活跃状态？",
        ),
        PLACE_PICK: PromptRef (
            "Choose 1 of your other Digimon to place as this Digimon's bottom digivolution card",
                "このデジモンの進化元の下に置く自分の他のデジモンを1体選ぶ",
                "選擇我方 1 隻其他數碼寶貝，放置在此數碼寶貝的進化元下面",
                "选择要置于此数码宝贝进化源最下方的我方其他数码宝贝",
        ),
    }
    bt24_060("BT24-060") {
        LEAVE_PICK: PromptRef (
            "Choose 1 Tamer card with the [DigiPolice] or [SEEKERS] trait in this Digimon's digivolution cards to play without paying the cost",
                "このデジモンの進化元から、コストを支払わずに登場させる特徴に「デジ対」/「シーカーズ」を持つテイマーカード1枚を選ぶ",
                "從此數碼寶貝的進化元中選擇要不需耗費消耗值登場的1張擁有「數對」/「追尋者」特徵的馴獸師卡",
                "从此数码宝贝的进化源中选择要不支付费用登场的1张拥有“数码部队”/“SEEKERS”特征的驯兽师卡牌",
        ),
        LEAVE_GATE: PromptRef (
            "Play 1 Tamer card with the [DigiPolice] or [SEEKERS] trait from this Digimon's digivolution cards without paying the cost to prevent your Digimon with the [DigiPolice] or [SEEKERS] trait from leaving the battle area?",
                "このデジモンの進化元から特徴に「デジ対」/「シーカーズ」を持つテイマーカード1枚をコストを支払わずに登場させ、特徴に「デジ対」/「シーカーズ」を持つ自分のデジモンがバトルエリアを離れないようにする？",
                "從此數碼寶貝的進化元中將1張擁有「數對」/「追尋者」特徵的馴獸師卡不需耗費消耗值登場，使我方擁有「數對」/「追尋者」特徵的數碼寶貝不會離開戰鬥區？",
                "从此数码宝贝的进化源中不支付费用登场1张拥有“数码部队”/“SEEKERS”特征的驯兽师卡牌，使我方拥有“数码部队”/“SEEKERS”特征的数码宝贝不会离开战斗区？",
        ),
        DIGI_PICK: PromptRef (
            "Choose 1 revealed Digimon card with the [DigiPolice] or [SEEKERS] trait to digivolve this Digimon into without paying the cost (or decline)",
                "このデジモンをコストを支払わずに進化させる、オープンした特徴に「デジ対」/「シーカーズ」を持つデジモンカード1枚を選ぶ（しなくてもよい）",
                "選擇要讓此數碼寶貝不需耗費消耗值進化成的1張翻開的、擁有「數對」/「追尋者」特徵的數碼寶貝卡（可不選）",
                "选择要让此数码宝贝不支付费用进化成的1张翻开的、拥有“数码部队”/“SEEKERS”特征的数码宝贝卡牌（可不选）",
        ),
        REST_MODE: PromptRef (
            "Return the rest to the TOP or BOTTOM of the deck?",
                "残りをデッキの上か下に戻す？",
                "將其餘卡片放回卡組上面或下面？",
                "将剩余的卡牌放回到卡组最上方或最下方？",
        ),
        MODE_REST_BOTTOM: PromptRef (
            "Bottom of deck",
                "デッキの下に戻す",
                "放回卡組下面",
                "放回到卡组最下方",
        ),
        MODE_REST_TOP: PromptRef (
            "Top of deck",
                "デッキの上に戻す",
                "放回卡組上面",
                "放回到卡组最上方",
        ),
        SUSPEND_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to suspend",
                "レストさせる相手のデジモンを1体選ぶ",
                "選擇要使其休息的對方1隻數碼寶貝",
                "选择 1 只要转换为休息状态的对方数码宝贝",
        ),
    }
    bt24_061("BT24-061") {
        RETURN_PICK: PromptRef (
            "Choose 1 of your opponent's play cost 3 or lower Digimon or Tamers to return to the top of the deck",
                "デッキの上に戻す、登場コスト3以下の相手のデジモンまたはテイマーを1体選ぶ",
                "選擇要放回卡組上面的、登場消耗值 3 以下的對方數碼寶貝或馴獸師 1 隻",
                "选择要放回卡组最上方的、登场费用不高于3的对方数码宝贝或驯兽师 1 只",
        ),
        DEDIGI_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to De-Digivolve 1",
                "≪退化1≫する相手のデジモンを1体選ぶ",
                "選擇要進行《退化1》的對方數碼寶貝 1 隻",
                "选择要进行《退化1》的对方数码宝贝 1 只",
        ),
    }
    bt24_062("BT24-062") {
        PLAY_UNDER_GATE: PromptRef (
            "Play 1 play cost 5 or lower card with the [Machine], [Cyborg] or [TS] trait from this Digimon's digivolution cards without paying the cost?",
                "このデジモンの進化元から、登場コスト5以下の特徴に[マシーン型]/[サイボーグ型]/[TS]を持つカードを1枚コストを支払わず登場させる？",
                "從此數碼寶貝的進化元中，不需耗費消耗值登場 1 張擁有「機械型」/「生化型」/「TS」特徵且登場消耗值 5 以下的卡片？",
                "从此数码宝贝的进化源中，不支付费用登场 1 张拥有“机械型”/“改造型”/“TS”特征且登场费用不高于 5 的卡牌？",
        ),
        PLAY_UNDER_PICK: PromptRef (
            "Choose the [Machine]/[Cyborg]/[TS] card (play cost 5 or lower) in this Digimon's digivolution cards to play",
                "登場させる、このデジモンの進化元にある登場コスト5以下の特徴に[マシーン型]/[サイボーグ型]/[TS]を持つカードを1枚選ぶ",
                "從此數碼寶貝的進化元中，選擇要登場的 1 張擁有「機械型」/「生化型」/「TS」特徵且登場消耗值 5 以下的卡片",
                "从此数码宝贝的进化源中，选择要登场的 1 张拥有“机械型”/“改造型”/“TS”特征且登场费用不高于 5 的卡牌",
        ),
    }
    bt24_063("BT24-063") {
        PLAY_GATE: PromptRef (
            "Play 1 revealed play cost 5 or lower card with the [Machine], [Cyborg] or [TS] trait without paying the cost?",
                "オープンしたカードから登場コスト5以下の特徴に「マシーン型」/「サイボーグ型」/「TS」を持つカード1枚をコストを支払わず登場させる？",
                "從翻開的卡片中將1張擁有「機械型」/「生化型」/「TS」特徵、登場消耗值5以下的卡片不需耗費消耗值登場？",
                "从翻开的卡牌中不支付费用登场1张拥有“机械型”/“改造型”/“TS”特征且登场费用不高于5的卡牌？",
        ),
    }
    bt24_064("BT24-064") {
        PLAY_GATE: PromptRef (
            "Play 1 revealed play cost 7 or lower card with the [DigiPolice] or [SEEKERS] trait without paying the cost?",
                "オープンしたカードから登場コスト7以下の特徴に「デジ対」/「シーカーズ」を持つカード1枚をコストを支払わず登場させる？",
                "從翻開的卡片不需耗費消耗值登場 1 張登場消耗值7以下、擁有「數對」/「追尋者」特徵的卡片？",
                "从翻开的卡牌不支付费用登场 1 张登场费用不高于7、拥有“数码部队”/“SEEKERS”特征的卡牌？",
        ),
        DEDIGI_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to ＜De-Digivolve 2＞",
                "≪退化2≫する相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝進行《退化2》",
                "选择 1 只对方数码宝贝进行《退化2》",
        ),
    }
    bt24_065("BT24-065") {
        DEDIGIVOLVE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon: ＜De-Digivolve 1＞ it for each of your Digimon",
                "自分のデジモン1体ごとに≪退化1≫させる相手のデジモンを1体選ぶ",
                "選擇對方 1 隻數碼寶貝：我方每有 1 隻數碼寶貝，將其《退化1》",
                "选择对方 1 只数码宝贝：我方场上每存在 1 只数码宝贝，将其《退化1》",
        ),
        REPLAY_GATE: PromptRef (
            "Play 1 [Diaboromon] from your hand or this Digimon's digivolution cards without paying the cost?",
                "自分の手札かこのデジモンの進化元から、「ディアボロモン」1枚をコストを支払わずに登場させる？",
                "從我方手牌或此數碼寶貝的進化元，不需耗費消耗值登場 1 張「超惡魔獸」？",
                "从我方手牌中或此数码宝贝的进化源中，不支付费用登场 1 张“超恶魔兽”？",
        ),
        REPLAY_PICK: PromptRef (
            "Choose the [Diaboromon] to play for free (from your hand or this Digimon's digivolution cards)",
                "コストを支払わずに登場させる「ディアボロモン」を選ぶ（手札かこのデジモンの進化元から）",
                "選擇要不需耗費消耗值登場的 1 張「超惡魔獸」（我方手牌或此數碼寶貝的進化元）",
                "选择要不支付费用登场的 1 张“超恶魔兽”（我方手牌或此数码宝贝的进化源）",
        ),
    }
    bt24_066("BT24-066") {
        GROUP_ADD: HeadingRef (
            "[Evil], [Dark Dragon], [Evil Dragon] or [Dark Knight] trait card or purple Tamer card",
                "特徴に「小悪魔型」/「魔竜型」/「邪竜型」/「暗黒騎士型」を持つカードか紫のテイマーカード",
                "擁有「小惡魔型」/「魔龍型」/「邪龍型」/「黑暗騎士型」特徵的卡片或紫色的馴獸師卡",
                "拥有“小恶魔型”/“魔龙型”/“邪龙型”/“黑暗骑士型”特征的卡牌或紫色驯兽师卡牌",
        ),
        GROUP_TRASH: HeadingRef (
            "[Evil], [Dark Dragon], [Evil Dragon] or [Dark Knight] trait card or purple Tamer card",
                "特徴に「小悪魔型」/「魔竜型」/「邪竜型」/「暗黒騎士型」を持つカードか紫のテイマーカード",
                "擁有「小惡魔型」/「魔龍型」/「邪龍型」/「黑暗騎士型」特徵的卡片或紫色的馴獸師卡",
                "拥有“小恶魔型”/“魔龙型”/“邪龙型”/“黑暗骑士型”特征的卡牌或紫色驯兽师卡牌",
        ),
        ADD_PICK: PromptRef (
            "Choose 1 revealed [Evil]/[Dark Dragon]/[Evil Dragon]/[Dark Knight] trait card or purple Tamer card to add to the hand",
                "オープンしたカードから、特徴に「小悪魔型」/「魔竜型」/「邪竜型」/「暗黒騎士型」を持つカードか紫のテイマーカードを1枚手札に加える",
                "從翻開的卡片中選擇 1 張擁有「小惡魔型」/「魔龍型」/「邪龍型」/「黑暗騎士型」特徵的卡片或紫色馴獸師卡加入手牌",
                "从翻开的卡牌中选择 1 张拥有“小恶魔型”/“魔龙型”/“邪龙型”/“黑暗骑士型”特征的卡牌或紫色驯兽师卡牌加入手牌",
        ),
        TRASH_PICK: PromptRef (
            "Choose 1 revealed [Evil]/[Dark Dragon]/[Evil Dragon]/[Dark Knight] trait card or purple Tamer card to trash",
                "オープンしたカードから、特徴に「小悪魔型」/「魔竜型」/「邪竜型」/「暗黒騎士型」を持つカードか紫のテイマーカードを1枚破棄する",
                "從翻開的卡片中選擇 1 張擁有「小惡魔型」/「魔龍型」/「邪龍型」/「黑暗騎士型」特徵的卡片或紫色馴獸師卡廢除",
                "从翻开的卡牌中选择 1 张拥有“小恶魔型”/“魔龙型”/“邪龙型”/“黑暗骑士型”特征的卡牌或紫色驯兽师卡牌丢弃",
        ),
        DELETE_LV3_PICK: PromptRef (
            "Choose 1 of your opponent's level 3 Digimon to delete",
                "消滅させるLv.3の相手のデジモンを1体選ぶ",
                "選擇要消滅的對方 Lv.3 數碼寶貝 1 隻",
                "选择要消灭的对方 Lv.3 数码宝贝 1 只",
        ),
    }
    bt24_067("BT24-067") {
        PLAY_REI_GATE: PromptRef (
            "Play 1 [Rei Katsura] from your hand without paying the cost?",
                "自分の手札から「桂レイ」1枚をコストを支払わずに登場させる？",
                "從我方手牌不需耗費消耗值登場 1 張「桂黎」？",
                "从我方的手牌中不支付费用登场 1 张“桂零”？",
        ),
    }
    bt24_068("BT24-068") {
        GROUP_EVIL: HeadingRef (
            "card with the [Evil] or [Fallen Angel] trait",
                "特徴に「小悪魔型」/「堕天使型」を持つカード",
                "擁有「小惡魔型」/「墮天使型」特徵的卡片",
                "拥有“小恶魔型”/“堕天使型”特征的卡牌",
        ),
        GROUP_SGDL: HeadingRef (
            "card with the [Seven Great Demon Lords] trait",
                "特徴に「七大魔王」を持つカード",
                "擁有「七大魔王」特徵的卡片",
                "拥有“七大魔王”特征的卡牌",
        ),
        REVEAL_EVIL: PromptRef (
            "Choose 1 revealed card with the [Evil] or [Fallen Angel] trait to add to the hand",
                "オープンしたカードから、特徴に「小悪魔型」/「堕天使型」を持つカードを1枚手札に加える",
                "從翻開的卡片中選擇 1 張擁有「小惡魔型」/「墮天使型」特徵的卡片加入手牌",
                "从翻开的卡牌中选择 1 张拥有“小恶魔型”/“堕天使型”特征的卡牌加入手牌",
        ),
        REVEAL_SGDL: PromptRef (
            "Choose 1 revealed card with the [Seven Great Demon Lords] trait to add to the hand",
                "オープンしたカードから、特徴に「七大魔王」を持つカードを1枚手札に加える",
                "從翻開的卡片中選擇 1 張擁有「七大魔王」特徵的卡片加入手牌",
                "从翻开的卡牌中选择 1 张拥有“七大魔王”特征的卡牌加入手牌",
        ),
    }
    bt24_069("BT24-069") {
        TRASH_OWN_PICK: PromptRef (
            "Choose 1 card in your hand to trash",
                "破棄する自分の手札を1枚選ぶ",
                "選擇 1 張要廢除的我方手牌",
                "选择 1 张要丢弃的我方手牌",
        ),
        OPP_TRASH_PICK: PromptRef (
            "You may trash 1 card in your hand (if you don't, the top 2 cards of your deck are trashed)",
                "自分の手札1枚を破棄できる（破棄しないなら、自分のデッキの上から2枚破棄される）",
                "你可以廢除 1 張手牌（若不廢除，將從你的卡組最上面廢除 2 張）",
                "你可以丢弃 1 张手牌（若不丢弃，将从你的卡组最上方丢弃 2 张）",
        ),
    }
    bt24_070("BT24-070") {
        PLAY_GATE: PromptRef (
            "Play 1 purple Tamer card with a play cost of 4 or less from your trash without paying the cost?",
                "自分のトラッシュから、登場コスト4以下の紫のテイマーカード1枚をコストを支払わずに登場させる？",
                "不需耗費消耗值，從我方廢卡區登場 1 張登場消耗值4以下的紫色馴獸師卡？",
                "不支付费用，从我方废弃区登场 1 张登场费用不高于4的紫色驯兽师卡牌？",
        ),
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's level 3 Digimon to delete",
                "消滅させるLv.3の相手のデジモンを1体選ぶ",
                "選擇 1 隻要消滅的對方 Lv.3 數碼寶貝",
                "选择 1 只要消灭的对方 Lv.3 数码宝贝",
        ),
    }
    bt24_071("BT24-071") {
        SECA_PICK: PromptRef (
            "Choose 1 of your [System]/[Life]/[Transmutation] Digimon to gain ＜Security A. +1＞ for the turn",
                "ターン終了まで≪Sアタック+1≫を得る、特徴に「システム」/「ライフ」/「変化」を持つ自分のデジモンを1体選ぶ",
                "選擇我方 1 隻擁有「系統」/「生活」/「變化」特徵的數碼寶貝，這個回合獲得《S攻擊+1》",
                "选择 1 只拥有「系统」/「生活」/「变化」特征的我方数码宝贝：本回合获得《安防攻击+1》",
        ),
        PLAY_GATE: PromptRef (
            "Play 1 level 3 [Appmon] trait Digimon card from your trash without paying the cost?",
                "自分のトラッシュから、特徴に「アプモン」を持つLv.3のデジモンカード1枚をコストを支払わずに登場させる？",
                "從我方廢卡區中，不需耗費消耗值登場 1 張擁有「APP獸」特徵 Lv.3 的數碼寶貝卡？",
                "不支付费用，从我方废弃区登场 1 张拥有「应用兽」特征的 Lv.3 数码宝贝卡牌？",
        ),
    }
    bt24_072("BT24-072") {
        COST_GATE: PromptRef (
            "Trash 1 card in your hand so 1 of your Digimon with the [Demon], [Shaman] or [Titan] trait gains ＜Blocker＞ and ＜Retaliation＞ until your opponent's turn ends?",
                "自分の手札1枚を破棄し、相手のターン終了まで、特徴に「鬼人型」/「神人型」/「タイタン族」を持つ自分のデジモン1体に≪ブロッカー≫と≪道連れ≫を与える？",
                "廢除我方手牌1張，在對方回合結束前，使我方1隻擁有「鬼人型」/「神人型」/「泰坦族」特徵的數碼寶貝獲得《格擋》和《同行》？",
                "丢弃我方的1张手牌，直到对方的回合结束为止，使我方1只拥有“鬼人型”/“神人型”/“泰坦族”特征的数码宝贝获得《阻挡者》和《同归于尽》效果？",
        ),
        COST_PICK: PromptRef (
            "Choose 1 card in your hand to trash",
                "破棄する手札を1枚選ぶ",
                "選擇要廢除的我方手牌1張",
                "选择要丢弃的我方的1张手牌",
        ),
        GRANT_PICK: PromptRef (
            "Choose 1 of your Digimon with the [Demon], [Shaman] or [Titan] trait to gain ＜Blocker＞ and ＜Retaliation＞ until your opponent's turn ends",
                "相手のターン終了まで≪ブロッカー≫と≪道連れ≫を得る、特徴に「鬼人型」/「神人型」/「タイタン族」を持つ自分のデジモン1体を選ぶ",
                "選擇我方1隻擁有「鬼人型」/「神人型」/「泰坦族」特徵的數碼寶貝，在對方回合結束前獲得《格擋》和《同行》",
                "选择我方1只拥有“鬼人型”/“神人型”/“泰坦族”特征的数码宝贝，直到对方的回合结束为止获得《阻挡者》和《同归于尽》效果",
        ),
        PLAY_GATE: PromptRef (
            "Play 1 level 4 or lower [Demon] or [Titan] trait Digimon card from your trash without paying the cost?",
                "自分のトラッシュから、特徴に「鬼人型」/「タイタン族」を持つLv.4以下のデジモンカード1枚をコストを支払わずに登場させる？",
                "從我方廢卡區中將1張擁有「鬼人型」/「泰坦族」特徵、Lv.4以下的數碼寶貝卡不需耗費消耗值登場？",
                "从我方的废弃区中不支付费用登场1张拥有“鬼人型”/“泰坦族”特征且等级不高于Lv.4的数码宝贝卡牌？",
        ),
    }
    bt24_073("BT24-073") {
        PLAY_PICK: PromptRef (
            "Choose the Digimon card to play without paying the cost",
                "コストを支払わず登場させるデジモンカードを選ぶ",
                "選擇要不需耗費消耗值登場的數碼寶貝卡",
                "选择要不支付费用登场的数码宝贝卡牌",
        ),
    }
    bt24_074("BT24-074") {
        TARGET_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to trash 3 of its digivolution cards",
                "進化元を選んで3枚破棄する相手のデジモン1体を選ぶ",
                "選擇對方 1 隻數碼寶貝，選擇並廢除其 3 張進化元卡",
                "选择对方 1 只数码宝贝，选择并丢弃其 3 张进化源",
        ),
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with no digivolution cards to delete",
                "消滅させる進化元を持たない相手のデジモンを1体選ぶ",
                "選擇 1 隻要消滅的、未持有進化元的對方數碼寶貝",
                "选择 1 只要消灭的、没有进化源的对方数码宝贝",
        ),
        PLACE_GATE: PromptRef (
            "Place 1 of your other Digimon as this Digimon's bottom digivolution card to unsuspend it?",
                "他の自分のデジモン1体をこのデジモンの進化元の下に置き、このデジモンをアクティブにする？",
                "將我方 1 隻其他的數碼寶貝放置在此數碼寶貝的進化元下面，並將此數碼寶貝置為活動狀態？",
                "将 1 只我方其他数码宝贝放置到此数码宝贝进化源最下方，并使此数码宝贝转换为活跃状态？",
        ),
        PLACE_PICK: PromptRef (
            "Choose 1 of your other Digimon to place as this Digimon's bottom digivolution card",
                "このデジモンの進化元の下に置く他の自分のデジモン1体を選ぶ",
                "選擇我方 1 隻其他的數碼寶貝，放置在此數碼寶貝的進化元下面",
                "选择我方另 1 只数码宝贝，置于此数码宝贝的进化源最下方",
        ),
    }
