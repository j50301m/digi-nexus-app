    bt21_023("BT21-023") {
        LINK_GATE: PromptRef (
            "Link 1 level 4 or lower Digimon card from your hand or this Digimon's digivolution cards to this Digimon without paying the cost?",
                "自分の手札かこのデジモンの進化元から、Lv.4以下のデジモンカード1枚をコストを支払わずにこのデジモンにリンクする？",
                "從我方手牌或此數碼寶貝的進化元中，將 1 張 Lv.4 以下數碼寶貝卡不需耗費消耗值與此數碼寶貝連線？",
                "从我方手牌或此数码宝贝的进化源中，不支付费用将 1 张等级不高于 Lv.4 的数码宝贝卡牌与此数码宝贝链接？",
        ),
        LINK_PICK: PromptRef (
            "Choose 1 level 4 or lower Digimon card from your hand or this Digimon's digivolution cards to link to this Digimon without paying the cost",
                "自分の手札かこのデジモンの進化元から、コストを支払わずにこのデジモンにリンクするLv.4以下のデジモンカード1枚を選ぶ",
                "選擇我方手牌或此數碼寶貝的進化元中要不需耗費消耗值與此數碼寶貝連線的 1 張 Lv.4 以下數碼寶貝卡",
                "选择我方手牌或此数码宝贝的进化源中要不支付费用与此数码宝贝链接的 1 张等级不高于 Lv.4 的数码宝贝卡牌",
        ),
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with DP equal to or less than this Digimon's to delete",
                "このデジモン以下のDPを持つ相手のデジモンを1体消滅させる",
                "選擇要消滅的對方 1 隻 DP值低於等於此數碼寶貝 DP值的數碼寶貝",
                "选择要消灭的对方 1 只 DP不高于此数码宝贝 DP的数码宝贝",
        ),
    }
    bt21_024("BT21-024") {
        PLACE_PROMPT: PromptRef (
            "Place 1 card from your hand as your bottom security card",
                "自分の手札1枚を自分のセキュリティの下に置く",
                "將你的 1 張手牌放置在你的安全區下面",
                "将你的 1 张手牌置于你的安防区最下方",
        ),
    }
    bt21_025("BT21-025") {
        PLAY_GATE: PromptRef (
            "Play 1 Digimon card with the [Reptile] or [Dragonkin] trait (5000 DP or less) from your hand without paying the cost?",
                "コストを支払わず、自分の手札の特徴に[爬虫類型]か[竜人型]を持つDP5000以下のデジモンカードを1枚登場させる？",
                "不需耗費消耗值，從我方手牌登場1張擁有「爬蟲類型」或「龍人型」特徵且DP值5000以下的數碼寶貝卡？",
                "不支付费用，从我方手牌登场1张拥有“爬虫类型”或“龙人型”特征且DP不高于5000的数码宝贝卡牌？",
        ),
    }
    bt21_026("BT21-026") {
        UNSUSPEND_GATE: PromptRef (
            "Unsuspend this Digimon?",
                "このデジモンをアクティブにする？",
                "將此數碼寶貝置為活動狀態？",
                "将此数码宝贝转换为活跃状态？",
        ),
    }
    bt21_027("BT21-027") {
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with the lowest DP to delete",
                "DPが最も低い相手のデジモンを1体選んで消滅させる",
                "選擇要消滅的 1 隻DP值最低的對方數碼寶貝",
                "选择 1 只 DP 最低的对方数码宝贝消灭",
        ),
        SAVE_PICK: PromptRef (
            "Choose up to 4 Digimon cards with the [Xros Heart] or [Blue Flare] trait from this Digimon's digivolution cards to place under 1 of your Tamers",
                "このデジモンの進化元から、自分のテイマー1体の下に置く特徴に[クロスハート]/[ブルーフレア]を持つデジモンカードを4枚まで選ぶ",
                "從此數碼寶貝的進化元中，選擇至多 4 張擁有「Xros Heart」/「Blue Flare」特徵的數碼寶貝卡，放置在我方 1 隻馴獸師下面",
                "从此数码宝贝的进化源中，选择最多 4 张拥有「Xros Heart」/「蓝色闪耀」特征的数码宝贝卡牌，置于我方 1 张驯兽师下方",
        ),
    }
    bt21_028("BT21-028") {
        PLACE_GATE: PromptRef (
            "Place 1 Digimon card with [Gammamon] in its text or the [Hero] trait from your hand as this Digimon's bottom digivolution card to delete the opponent's lowest DP Digimon?",
                "自分の手札の[ガンマモン]の記述があるか特徴に[ヒーロー]を持つデジモンカードを1枚このデジモンの一番下の進化元として置き、DPが最も低い相手のデジモンを1体消滅させる？",
                "將我方手牌中1張有記載「伽馬獸」或擁有「英雄」特徵的數碼寶貝卡置於此數碼寶貝的進化元最下面，消滅1隻DP值最低的對方數碼寶貝？",
                "将我方手牌中1张记述有“伽马兽”或拥有“HERO”特征的数码宝贝卡牌置于此数码宝贝的进化源最下方，消灭1只DP最低的对方数码宝贝？",
        ),
        PLACE_PICK: PromptRef (
            "Choose the Digimon card with [Gammamon] in its text or the [Hero] trait in your hand to place as this Digimon's bottom digivolution card",
                "このデジモンの一番下の進化元として置く、自分の手札の[ガンマモン]の記述があるか特徴に[ヒーロー]を持つデジモンカードを1枚選ぶ",
                "選擇要置於此數碼寶貝進化元最下面的、我方手牌中有記載「伽馬獸」或擁有「英雄」特徵的數碼寶貝卡",
                "选择要置于此数码宝贝进化源最下方的、我方手牌中记述有“伽马兽”或拥有“HERO”特征的数码宝贝卡牌",
        ),
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with the lowest DP to delete",
                "DPが最も低い相手のデジモンを1体選んで消滅させる",
                "選擇1隻DP值最低的對方數碼寶貝消滅",
                "选择 1 只 DP 最低的对方数码宝贝消灭",
        ),
    }
    bt21_029("BT21-029") {
        DELETE_GATE: PromptRef (
            "Delete 1 of your opponent's lowest DP Digimon?",
                "DPが最も低い相手のデジモンを1体消滅させる？",
                "消滅對方 1 隻 DP值最低的數碼寶貝？",
                "消灭 1 只 DP 最低的对方数码宝贝？",
        ),
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with the lowest DP to delete",
                "DPが最も低い相手のデジモンを1体選んで消滅させる",
                "選擇對方 1 隻 DP值最低的數碼寶貝消滅",
                "选择 1 只 DP 最低的对方数码宝贝消灭",
        ),
    }
    bt21_030("BT21-030") {
        WOULD_PLAY_GATE: PromptRef (
            "Place 1 of your [Shoutmon] in the battle area under this card to reduce the play cost by 1 and allow cards from your trash for its DigiXros?",
                "バトルエリアの自分の[シャウトモン]1体をこのカードの下に置き、支払う登場コスト-1し、自分のトラッシュのカードもデジクロスで置けるようにする？",
                "將我方戰鬥區的 1 隻[咆哮獸]放置在這張卡片下面，耗費登場消耗值-1，並允許我方廢卡區的卡片也透過數碼合體放置？",
                "将我方战斗区的 1 只[高吼兽]置于此卡牌下方，使需支付的登场费用-1，且我方废弃区中的卡牌也可以通过数码合体放置？",
        ),
        WOULD_PLAY_SOURCE: PromptRef (
            "Choose 1 of your [Shoutmon] in the battle area to place under this card",
                "このカードの下に置く、バトルエリアの自分の[シャウトモン]を1体選ぶ",
                "選擇要放置在這張卡片下面的、我方戰鬥區的 1 隻[咆哮獸]",
                "选择要置于此卡牌下方的、我方战斗区的 1 只[高吼兽]",
        ),
        TRASH_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to trash its top 10 stacked cards",
                "重ねられているカードを上から10枚破棄する相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝，從上面廢除疊放在該數碼寶貝的 10 張卡片",
                "选择 1 只对方数码宝贝，丢弃重叠在该数码宝贝最上方的 10 张卡牌",
        ),
        RETURN_GATE: PromptRef (
            "Return 1 of your opponent's Digimon with no digivolution cards to the bottom of the deck?",
                "進化元のない相手のデジモン1体をデッキの下に戻す？",
                "將 1 隻沒有進化元的對方數碼寶貝放回卡組下面？",
                "将 1 只没有进化源的对方数码宝贝放回到其卡组最下方？",
        ),
        RETURN_PICK: PromptRef (
            "Choose the opponent's Digimon with no digivolution cards to return to the deck bottom",
                "デッキの下に戻す進化元のない相手のデジモンを1体選ぶ",
                "選擇要放回卡組下面的、沒有進化元的對方數碼寶貝",
                "选择要放回到其卡组最下方的、没有进化源的对方数码宝贝",
        ),
    }
    bt21_033("BT21-033") {
        GROUP_AVIAN_OR_BIRD: HeadingRef (
            "card with [Avian] or [Bird] in any of its traits",
                "特徴に「鳥」を含むカード",
                "含有「鳥」特徵的卡片",
                "特征中包含“鸟”的卡牌",
        ),
        GROUP_WG: HeadingRef (
            "card with the [WG] trait",
                "特徴に「WG」を持つカード",
                "擁有「WG」特徵的卡片",
                "拥有“WG”特征的卡牌",
        ),
        REVEAL_AVIAN_PROMPT: PromptRef (
            "Choose 1 card with [Avian] or [Bird] in its traits among the revealed cards to add to your hand",
                "オープンしたカードから、特徴に「鳥」を含むカードを1枚手札に加える",
                "從翻開的卡片中選擇 1 張含有「鳥」特徵的卡片加入手牌",
                "从翻开的卡牌中选择 1 张特征中包含“鸟”的卡牌加入手牌",
        ),
        REVEAL_WG_PROMPT: PromptRef (
            "Choose 1 card with the [WG] trait among the revealed cards to add to your hand",
                "オープンしたカードから、特徴に[WG]を持つカードを1枚手札に加える",
                "從翻開的卡片中選擇 1 張擁有[WG]特徵的卡片加入手牌",
                "从翻开的卡牌中选择 1 张拥有[WG]特征的卡牌加入手牌",
        ),
    }
    bt21_036("BT21-036") {
        DEBUFF_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to give -2000 DP for the turn for each card with the [Armor Form] trait in your trash",
                "ターン終了まで、自分のトラッシュの特徴に[アーマー体]を持つカード1枚ごとにDPを-2000する相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝，在這個回合結束前，我方廢卡區中每有1張擁有[裝甲體]特徵的卡片，該數碼寶貝的DP值-2000",
                "选择 1 只对方数码宝贝，直到本回合结束为止，我方废弃区中每有1张拥有[装甲体]特征的卡牌，该数码宝贝的DP-2000",
        ),
    }
    bt21_037("BT21-037") {
        SUSPEND_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to suspend",
                "レストさせる相手のデジモンを1体選ぶ",
                "選擇要使其休息的 1 隻對方數碼寶貝",
                "选择要转换为休息状态的 1 只对方数码宝贝",
        ),
    }
    bt21_038("BT21-038") {
        UNSUSPEND_GATE: PromptRef (
            "Unsuspend 1 of your [WG] trait Digimon?",
                "特徴に「WG」を持つ自分のデジモン1体をアクティブにする？",
                "將我方 1 隻擁有「WG」特徵的數碼寶貝置為活動狀態？",
                "将我方 1 只拥有“WG”特征的数码宝贝转换为活跃状态？",
        ),
        UNSUSPEND_PICK: PromptRef (
            "Choose 1 of your [WG] trait Digimon to unsuspend",
                "アクティブにする特徴に「WG」を持つ自分のデジモン1体を選ぶ",
                "選擇要置為活動狀態的我方 1 隻擁有「WG」特徵的數碼寶貝",
                "选择要转换为活跃状态的我方 1 只拥有“WG”特征的数码宝贝",
        ),
    }
    bt21_039("BT21-039") {
        PLAY_GATE: PromptRef (
            "Play 1 level 4 or lower Digimon card with the [WG] trait from your hand without paying the cost?",
                "自分の手札から、特徴に[WG]を持つLv.4以下のデジモンカードを1枚コストを支払わず登場させる？",
                "從我方手牌中，1 張擁有「WG」特徵Lv.4以下的數碼寶貝卡不需耗費消耗值即可登場？",
                "从我方的手牌中，不支付费用登场 1 张拥有「WG」特征且等级不高于Lv.4的数码宝贝卡牌？",
        ),
        DIGIVOLVE_GATE: PromptRef (
            "Have 1 of your other Digimon digivolve into a Digimon card with the [WG] trait in your hand without paying the cost?",
                "他の自分のデジモン1体を、手札の特徴に[WG]を持つデジモンカードにコストを支払わず進化させる？",
                "讓我方 1 隻其他數碼寶貝不需耗費消耗值進化成手牌中擁有「WG」特徵的數碼寶貝卡？",
                "不支付费用将我方另 1 只数码宝贝进化成手牌中拥有「WG」特征的数码宝贝卡牌？",
        ),
        DIGIVOLVE_TARGET: PromptRef (
            "Choose 1 Digimon card with the [WG] trait in your hand to digivolve into",
                "進化先となる手札の特徴に[WG]を持つデジモンカードを1枚選ぶ",
                "選擇要進化成的、手牌中 1 張擁有「WG」特徵的數碼寶貝卡",
                "选择要进化成的、手牌中 1 张拥有「WG」特征的数码宝贝卡牌",
        ),
        DIGIVOLVE_SOURCE: PromptRef (
            "Choose 1 of your other Digimon to digivolve",
                "進化させる自分の他のデジモンを1体選ぶ",
                "選擇要進化的你的其他數碼寶貝 1 隻",
                "选择要进化的你的其他数码宝贝 1 只",
        ),
    }
    bt21_042("BT21-042") {
        DIGIVOLVE_GATE: PromptRef (
            "Digivolve this Digimon into a yellow Digimon card with [RizeGreymon] in its name in your hand without paying the cost?",
                "このデジモンを手札の名称に[ライズグレイモン]を含む黄のデジモンカードにコストを支払わず進化させる？",
                "讓此數碼寶貝不需耗費消耗值進化成手牌中名稱包含「進昇暴龍獸」的黃色數碼寶貝卡？",
                "不支付费用将此数码宝贝进化成手牌中名称中包含“跃升暴龙兽”的黄色数码宝贝卡牌？",
        ),
        DIGIVOLVE_PICK: PromptRef (
            "Choose 1 yellow Digimon card with [RizeGreymon] in its name in your hand to digivolve into",
                "進化先となる手札の名称に[ライズグレイモン]を含む黄のデジモンカードを1枚選ぶ",
                "選擇要進化成的、手牌中 1 張名稱包含「進昇暴龍獸」的黃色數碼寶貝卡",
                "选择要进化成的、手牌中 1 张名称中包含“跃升暴龙兽”的黄色数码宝贝卡牌",
        ),
    }
    bt21_043("BT21-043") {
        DEBUFF_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to get -2000 DP until their turn ends",
                "相手のターン終了まで、DP-2000する相手のデジモンを1体選ぶ",
                "選擇1隻對方數碼寶貝，在對方回合結束前DP值-2000",
                "选择1只对方数码宝贝，直到对方的回合结束为止DP-2000",
        ),
    }
    bt21_044("BT21-044") {
        MARCUS_PICK: PromptRef (
            "Choose 1 of your [Marcus Damon]s to also treat as a 3000 DP Digimon that can't digivolve and gains ＜Rush＞ and ＜Alliance＞ for the turn",
                "ターン終了までデジモン・DP3000としても扱い、進化できず、≪速攻≫と≪連携≫を得る自分の「大門大」1体を選ぶ",
                "選擇我方 1 隻「大門大」，在這個回合也視為數碼寶貝、DP值3000，無法進化，並獲得《速攻》和《聯手》",
                "选择我方 1 张“大门大”，在本回合也视为数码宝贝、DP3000，且无法进化，并获得《速攻》和《联协》效果",
        ),
        ATTACKER_PICK: PromptRef (
            "Choose 1 of your Digimon to attack with",
                "アタックする自分のデジモン1体を選ぶ",
                "選擇要進行攻擊的我方 1 隻數碼寶貝",
                "选择要进行攻击的我方 1 只数码宝贝",
        ),
        PLACE_GATE: PromptRef (
            "Place 1 [Marcus Damon] from your trash as the top security card?",
                "自分のトラッシュの「大門大」1枚をセキュリティの上に置く？",
                "將我方廢卡區中 1 張「大門大」放置在我方安全區上面？",
                "将我方废弃区中 1 张“大门大”置于安防区最上方？",
        ),
    }
    bt21_045("BT21-045") {
        DELETE_GATE: PromptRef (
            "Delete 1 of your opponent's Digimon with 9000 DP or less?",
                "DP9000以下の相手のデジモンを1体消滅させる？",
                "消滅 1 隻DP值9000以下的對方數碼寶貝？",
                "消灭 1 只DP不高于9000的对方数码宝贝？",
        ),
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with 9000 DP or less to delete",
                "消滅させる相手のDP9000以下のデジモンを1体選ぶ",
                "選擇要消滅的對方DP值9000以下的數碼寶貝 1 隻",
                "选择要消灭的对方DP不高于9000的数码宝贝 1 只",
        ),
        SUSPEND_GATE: PromptRef (
            "Suspend 1 of your yellow or red Tamers so this Digimon gains ＜Security A. +1＞ and +3000 DP for the turn?",
                "黄か赤の自分のテイマーを1体レストさせ、ターン終了まで、このデジモンに≪Sアタック+1≫を与えDP+3000する？",
                "使我方 1 隻黃色或紅色馴獸師休息，在這個回合結束前，此數碼寶貝獲得《S攻擊+1》，DP值+3000？",
                "将我方的 1 张黄色或红色驯兽师转换为休息状态，直到本回合结束为止，此数码宝贝获得《安防攻击+1》效果，且DP+3000？",
        ),
        SUSPEND_PICK: PromptRef (
            "Choose 1 of your yellow or red Tamers to suspend",
                "レストさせる黄か赤の自分のテイマーを1体選ぶ",
                "選擇要使其休息的你的黃色或紅色馴獸師 1 隻",
                "选择要转换为休息状态的我方黄色或红色驯兽师 1 张",
        ),
    }
    bt21_046("BT21-046") {
        DIGIVOLVE_GATE: PromptRef (
            "Digivolve this Digimon into a [Coredramon] in your hand without paying the cost?",
                "このデジモンを手札の[コアドラモン]にコストを支払わず進化させる？",
                "讓此數碼寶貝不需耗費消耗值進化成手牌中的「核龍獸」？",
                "让此数码宝贝不支付费用进化成手牌中的“核龙兽”？",
        ),
        DIGIVOLVE_PICK: PromptRef (
            "Choose the [Coredramon] in your hand to digivolve into",
                "進化先となる手札の[コアドラモン]を選ぶ",
                "選擇要進化成的手牌「核龍獸」",
                "选择要进化成的手牌“核龙兽”",
        ),
    }
    bt21_047("BT21-047") {
        GROUP_APPMON: HeadingRef (
            "card with the [Appmon] trait",
                "特徴に「アプモン」を持つカード",
                "擁有「APP獸」特徵的卡片",
                "拥有“应用兽”特征的卡牌",
        ),
        GROUP_APP_DRIVER: HeadingRef (
            "card with the [App Driver] trait",
                "特徴に「アプリドライヴァー」を持つカード",
                "擁有「APP驅動者」特徵的卡片",
                "拥有“应用驱动持有者”特征的卡牌",
        ),
        REVEAL_PROMPT: PromptRef (
            "Add 1 [Appmon]-trait card and 1 [App Driver]-trait card among the revealed cards to your hand",
                "オープンしたカードから特徴に「アプモン」を持つカード1枚と特徴に「アプリドライヴァー」を持つカード1枚を手札に加える",
                "從翻開的卡片中將 1 張擁有「APP獸」特徵的卡片和 1 張擁有「APP驅動者」特徵的卡片加入手牌",
                "从翻开的卡牌中将 1 张拥有“应用兽”特征的卡牌和 1 张拥有“应用驱动持有者”特征的卡牌加入手牌",
        ),
    }
    bt21_048("BT21-048") {
        SUSPEND_GATE: PromptRef (
            "Suspend 1 Digimon (yours or your opponent's)?",
                "デジモンを1体レストさせる（自分または相手）？",
                "使 1 隻數碼寶貝休息（我方或對方的）？",
                "将 1 只数码宝贝转换为休息状态（我方或对方的）？",
        ),
        SUSPEND_PICK: PromptRef (
            "Choose 1 Digimon to suspend (yours or your opponent's)",
                "レストさせるデジモンを1体選ぶ（自分または相手）",
                "選擇要使其休息的 1 隻數碼寶貝（你或對方的）",
                "选择要转换为休息状态的 1 只数码宝贝（你或对方的）",
        ),
    }
    bt21_049("BT21-049") {
        SUSPEND_GATE: PromptRef (
            "Suspend 1 Digimon (yours or your opponent's)?",
                "デジモンを1体レストさせる（自分または相手）？",
                "使1隻數碼寶貝休息（我方或對方的）？",
                "将1只数码宝贝转换为休息状态（我方或对方的）？",
        ),
        SUSPEND_PICK: PromptRef (
            "Choose 1 Digimon to suspend (yours or your opponent's)",
                "レストさせるデジモンを1体選ぶ（自分または相手）",
                "選擇要使其休息的 1 隻數碼寶貝（我方或對方的）",
                "选择要转换为休息状态的 1 只数码宝贝（我方或对方的）",
        ),
        SUSPEND_OPP_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to suspend",
                "レストさせる相手のデジモンを1体選ぶ",
                "選擇要使其休息的 1 隻對方數碼寶貝",
                "选择要转换为休息状态的 1 只对方数码宝贝",
        ),
    }
    bt21_050("BT21-050") {
        SUSPEND_GATE: PromptRef (
            "Suspend 1 Digimon (yours or your opponent's)?",
                "デジモン1体をレストさせる（自分または相手）？",
                "讓 1 隻數碼寶貝休息（我方或對方）？",
                "让 1 只数码宝贝转换为休息状态（我方或对方）？",
        ),
        SUSPEND_PICK: PromptRef (
            "Choose 1 Digimon to suspend (yours or your opponent's)",
                "レストさせるデジモン1体を選ぶ（自分または相手）",
                "選擇要使其休息的 1 隻數碼寶貝（我方或對方）",
                "选择要转换为休息状态的 1 只数码宝贝（我方或对方）",
        ),
        SWITCH_GATE: PromptRef (
            "Change the attack target to 1 of your [WG] trait Digimon?",
                "アタックの対象を特徴に「WG」を持つ自分のデジモン1体に移し替える？",
                "將攻擊對象變更為我方1隻擁有「WG」特徵的數碼寶貝？",
                "将攻击目标移至我方 1 只拥有“WG”特征的数码宝贝？",
        ),
        SWITCH_PICK: PromptRef (
            "Choose 1 of your [WG] trait Digimon to become the attack target",
                "アタックの対象にする特徴に「WG」を持つ自分のデジモン1体を選ぶ",
                "選擇我方 1 隻擁有「WG」特徵的數碼寶貝作為攻擊對象",
                "选择我方 1 只拥有“WG”特征的数码宝贝作为攻击目标",
        ),
        REACT_SUSPEND_GATE: PromptRef (
            "Your Digimon with the [WG] trait was played — suspend 1 of your opponent's Digimon?",
                "特徴に「WG」を持つ自分のデジモンが登場した：相手のデジモン1体をレストさせる？",
                "我方擁有「WG」特徵的數碼寶貝登場時，使對方 1 隻數碼寶貝休息？",
                "我方拥有“WG”特征的数码宝贝登场时，将对方 1 只数码宝贝转换为休息状态？",
        ),
        REACT_SUSPEND_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to suspend",
                "レストさせる相手のデジモン1体を選ぶ",
                "選擇要使其休息的 1 隻對方數碼寶貝",
                "选择要转换为休息状态的 1 只对方数码宝贝",
        ),
    }
    bt21_051("BT21-051") {
        DEDIGIV_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to ＜De-Digivolve 2＞",
                "≪退化2≫する相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝進行《退化2》",
                "选择 1 只对方数码宝贝进行《退化2》",
        ),
        RETURN_PICK: PromptRef (
            "Choose 1 of your opponent's suspended Digimon to return to the bottom of the deck",
                "デッキの下に戻す相手のレスト状態のデジモンを1体選ぶ",
                "選擇 1 隻對方休息狀態的數碼寶貝放回卡組下面",
                "选择 1 只对方休息状态的数码宝贝放回到其卡组最下方",
        ),
    }
    bt21_052("BT21-052") {
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's suspended Digimon or Tamers to delete",
                "消滅させる相手のレスト状態のデジモンかテイマーを1体選ぶ",
                "選擇 1 隻對方休息狀態的數碼寶貝或馴獸師消滅",
                "选择 1 只对方休息状态的数码宝贝或驯兽师消灭",
        ),
    }
    bt21_053("BT21-053") {
        CANT_ATTACK_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon that can't attack players until their turn ends",
                "相手のターン終了まで、プレイヤーにアタックできなくする相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝，使其直到對方回合結束無法攻擊玩家",
                "选择 1 只对方数码宝贝，使其直到对方的回合结束无法攻击玩家",
        ),
    }
    bt21_054("BT21-054") {
        TRASH_GATE: PromptRef (
            "Trash 1 card with the [Appmon] or [Three Musketeers] trait from any of your Digimon's digivolution cards to ＜De-Digivolve 1＞ 1 of your opponent's Digimon?",
                "自分のデジモンの進化元から、特徴に[アプモン]/[三銃士]を持つカードを1枚破棄し、相手のデジモン1体を≪退化1≫する？",
                "從我方數碼寶貝的進化元中廢除 1 張擁有[APP獸]/[三槍手]特徵的卡片，對 1 隻對方數碼寶貝進行《退化1》？",
                "从我方数码宝贝的进化源中丢弃 1 张拥有[应用兽]/[三枪手]特征的卡牌，对 1 只对方数码宝贝进行《退化1》？",
        ),
        TRASH_PICK: PromptRef (
            "Choose 1 card with the [Appmon] or [Three Musketeers] trait from any of your Digimon's digivolution cards to trash (cost)",
                "自分のデジモンの進化元から、破棄する特徴に[アプモン]/[三銃士]を持つカードを1枚選ぶ（コスト）",
                "從我方數碼寶貝的進化元中，選擇要廢除的 1 張擁有[APP獸]/[三槍手]特徵的卡片（費用）",
                "从我方数码宝贝的进化源中，选择要丢弃的 1 张拥有[应用兽]/[三枪手]特征的卡牌（费用）",
        ),
        DEDIGIV_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to ＜De-Digivolve 1＞",
                "≪退化1≫する相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝進行《退化1》",
                "选择 1 只对方数码宝贝进行《退化1》",
        ),
        LINK_DELETE: PromptRef (
            "Choose 1 of your opponent's Digimon with a play cost of 3 or less to delete",
                "消滅させる登場コスト3以下の相手のデジモンを1体選ぶ",
                "選擇要消滅的 1 隻登場消耗值 3 以下的對方數碼寶貝",
                "选择要消灭的 1 只登场费用不高于3的对方数码宝贝",
        ),
    }
    bt21_055("BT21-055") {
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with a play cost of 4 or less to delete",
                "消滅させる登場コスト4以下の相手のデジモンを1体選ぶ",
                "選擇 1 隻登場消耗值4以下的對方數碼寶貝消滅",
                "选择 1 只登场费用不高于4的对方数码宝贝消灭",
        ),
    }
    bt21_056("BT21-056") {
        RETURN_GATE: PromptRef (
            "Trash 1 card with [Vemmon] in its text from your hand to optionally return 1 non-Digi-Egg card with [Vemmon] in its text from your trash to the hand?",
                "自分の手札の「ベムモン」の記述があるカード1枚を破棄する（自分のトラッシュからデジタマカード以外の「ベムモン」の記述があるカード1枚を手札に戻せる）？",
                "從我方手牌廢除 1 張有記載「異眼獸」的卡片（可將我方廢卡區中 1 張數碼蛋卡以外有記載「異眼獸」的卡片放回手牌）？",
                "从我方手牌丢弃 1 张记述有“贝姆兽”的卡牌（可将我方废弃区中 1 张记述有“贝姆兽”的数码蛋卡牌以外的卡牌放回到手牌中）？",
        ),
        TRASH_PICK: PromptRef (
            "Choose 1 card with [Vemmon] in its text in your hand to trash (cost)",
                "破棄する自分の手札の「ベムモン」の記述があるカード1枚を選ぶ（コスト）",
                "選擇我方手牌中要廢除作為代價的 1 張有記載「異眼獸」的卡片",
                "选择我方手牌中要丢弃作为代价的 1 张记述有“贝姆兽”的卡牌",
        ),
        RETURN_PICK: PromptRef (
            "Choose 1 non-Digi-Egg card with [Vemmon] in its text in your trash to return to the hand",
                "自分のトラッシュから、手札に戻すデジタマカード以外の「ベムモン」の記述があるカード1枚を選ぶ",
                "選擇我方廢卡區中要放回手牌的 1 張數碼蛋卡以外有記載「異眼獸」的卡片",
                "选择我方废弃区中要放回到手牌中的 1 张记述有“贝姆兽”的数码蛋卡牌以外的卡牌",
        ),
    }
    bt21_057("BT21-057") {
        GRANT_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to gain \"[Start of Your Main Phase] This Digimon attacks.\" until the end of your opponent's turn",
                "相手のターン終了まで「【自分のメインフェイズ開始時】このデジモンでアタックする。」の効果を与える相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝，在對方回合結束前，造成其「【我方主要階段開始時】使用此數碼寶貝進行攻擊。」的效果",
                "选择 1 只对方数码宝贝，直到对方的回合结束为止，给与其“【我方的主要阶段开始时】用此数码宝贝进行攻击。”效果",
        ),
    }
    bt21_058("BT21-058") {
        GROUP_VEMMON_TEXT: HeadingRef (
            "card with [Vemmon] in its text",
                "「ベムモン」の記述があるカード",
                "有記載「異眼獸」的卡片",
                "记述有“贝姆兽”的卡牌",
        ),
        REVEAL_PICK: PromptRef (
            "Add 1 revealed card with [Vemmon] in its text to your hand",
                "オープンしたカードから[ベムモン]の記述があるカードを1枚手札に加える",
                "從翻開的卡片中將 1 張有記載「異眼獸」的卡片加入手牌",
                "从翻开的卡牌中将1张记述有“贝姆兽”的卡牌加入手牌",
        ),
        PLACE_GATE: PromptRef (
            "Place up to 2 [Vemmon] from your trash under 1 of your Digimon as its bottom digivolution cards",
                "トラッシュから「ベムモン」を2枚まで自分のデジモン1体の進化元の一番下に置く",
                "從廢卡區將至多 2 張「異眼獸」置於我方1隻數碼寶貝進化元最下面",
                "从废弃区将最多2张“贝姆兽”置于我方1只数码宝贝进化源最下方",
        ),
        HOST_PICK: PromptRef (
            "Choose 1 of your Digimon to place the [Vemmon] under",
                "「ベムモン」を下に置く自分のデジモンを1体選ぶ",
                "選擇要置入「異眼獸」的 1隻我方數碼寶貝",
                "选择要置入“贝姆兽”的 1只我方数码宝贝",
        ),
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with a play cost of 4 or less to delete",
                "消滅させる登場コスト4以下の相手のデジモンを1体選ぶ",
                "選擇 1 隻登場消耗值4以下的對方數碼寶貝消滅",
                "选择 1 只登场费用不高于4的对方数码宝贝消灭",
        ),
    }
    bt21_059("BT21-059") {
        DEDIGIV_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to ＜De-Digivolve 1＞",
                "≪退化1≫する相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝進行《退化1》",
                "选择 1 只对方数码宝贝进行《退化1》",
        ),
    }
    bt21_060("BT21-060") {
        DEDIGIV_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to ＜De-Digivolve 1＞ for every 2 [Vemmon] in this Digimon's digivolution cards",
                "このデジモンの進化元の「ベムモン」2枚ごとに≪退化1≫する相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝，此數碼寶貝的進化元中每有 2 張「異眼獸」，對所選數碼寶貝進行《退化1》",
                "选择 1 只对方数码宝贝，此数码宝贝的进化源中每有 2 张「贝姆兽」，对所选数码宝贝进行《退化1》",
        ),
        PLAY_GATE: PromptRef (
            "Play 1 [Vemmon] from this Digimon's digivolution cards without paying the cost (before it leaves)?",
                "場を離れる前に、このデジモンの進化元から「ベムモン」を1枚コストを支払わずに登場させる？",
                "在其離場前，從此數碼寶貝的進化元中，1 張「異眼獸」不需耗費消耗值即可登場？",
                "在其离场前，从此数码宝贝的进化源中，不支付费用登场 1 张「贝姆兽」？",
        ),
        PLAY_PICK: PromptRef (
            "Choose 1 [Vemmon] from this Digimon's digivolution cards to play without paying the cost",
                "このデジモンの進化元から、コストを支払わず登場させる「ベムモン」を1枚選ぶ",
                "從此數碼寶貝的進化元中，選擇要不需耗費消耗值登場的 1 張「異眼獸」",
                "从此数码宝贝的进化源中，选择要不支付费用登场的 1 张「贝姆兽」",
        ),
        END_ATTACK_GATE: PromptRef (
            "Return 2 [Vemmon] from this Digimon's digivolution cards to the bottom of the deck to end the attack?",
                "このデジモンの進化元から「ベムモン」2枚をデッキの下に戻し、そのアタックを終わらせる？",
                "從此數碼寶貝進化元將 2 張「異眼獸」放回卡組下面，結束該次攻擊？",
                "从此数码宝贝的进化源中，将 2 张「贝姆兽」放回到卡组最下方，结束该次攻击？",
        ),
    }
    bt21_061("BT21-061") {
        DEDIGIVOLVE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to ＜De-Digivolve 1＞ once for every 2 colors your Tamers have",
                "自分のテイマーの色2色ごとに≪退化1≫する相手のデジモンを1体選ぶ",
                "選擇1隻對方數碼寶貝，我方馴獸師每有2種顏色，對其進行1次《退化1》",
                "选择1只对方数码宝贝，我方驯兽师每有2种颜色，对其进行1次《退化1》",
        ),
    }
    bt21_062("BT21-062") {
        USE_GATE: PromptRef (
            "Place 4 cards with [Vemmon] in their texts from your trash as this Digimon's bottom digivolution cards to optionally use 1 [Ragnarok Cannon] from your hand or trash without paying the cost?",
                "自分のトラッシュの「ベムモン」の記述があるカード4枚をこのデジモンの進化元の下に置く（自分の手札かトラッシュの「ラグナロク・キャノン」1枚をコストを支払わずに使用できる）？",
                "從我方廢卡區將 4 張有記載「異眼獸」的卡片放置在此數碼寶貝的進化元下面（可不需耗費消耗值使用我方手牌或廢卡區中 1 張「末日浩劫炮」）？",
                "从我方废弃区将 4 张记述有“贝姆兽”的卡牌置于此数码宝贝的进化源最下方（可不支付费用使用我方手牌或废弃区中 1 张“诸神黄昏炮”）？",
        ),
        USE_PICK: PromptRef (
            "Choose 1 [Ragnarok Cannon] from your hand or trash to use without paying the cost (or decline)",
                "自分の手札かトラッシュから、コストを支払わずに使用する「ラグナロク・キャノン」1枚を選ぶ（しなくてもよい）",
                "選擇我方手牌或廢卡區中要不需耗費消耗值使用的 1 張「末日浩劫炮」（可不選）",
                "选择我方手牌或废弃区中要不支付费用使用的 1 张“诸神黄昏炮”（可不选）",
        ),
        PLACE_PICK: PromptRef (
            "Choose 4 cards with [Vemmon] in their texts in your trash to place as this Digimon's bottom digivolution cards (cost)",
                "このデジモンの進化元の下に置く、自分のトラッシュの「ベムモン」の記述があるカード4枚を選ぶ（コスト）",
                "選擇我方廢卡區中要放置在此數碼寶貝的進化元下面的 4 張有記載「異眼獸」的卡片（代價）",
                "选择我方废弃区中要置于此数码宝贝的进化源最下方的 4 张记述有“贝姆兽”的卡牌（代价）",
        ),
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to delete",
                "消滅させる相手のデジモンを1体選ぶ",
                "選擇要消滅的 1 隻對方數碼寶貝",
                "选择要消灭的 1 只对方数码宝贝",
        ),
        PREVENT_GATE: PromptRef (
            "Return 4 [Vemmon] from this Digimon's digivolution cards to the bottom of the deck to prevent it from leaving?",
                "このデジモンの進化元から「ベムモン」4枚をデッキの下に戻し、場を離れるのを防ぐ？",
                "從此數碼寶貝進化元將 4 張「異眼獸」放回卡組下面，以防止其離場？",
                "从此数码宝贝进化源将 4 张「贝姆兽」放回卡组最下方，以防止其离场？",
        ),
    }
    bt21_063("BT21-063") {
        TRASH_GATE: PromptRef (
            "Trash 1 card with ＜Save＞ in its text or the [Hero] trait from your hand to ＜Draw 2＞?",
                "自分の手札から、≪セーブ≫の記述があるか特徴に[ヒーロー]を持つカードを1枚破棄して≪2ドロー≫する？",
                "從我方手牌中，廢除 1 張有記載《儲存》或擁有[英雄]特徵的卡片，並《2抽》？",
                "从我方的手牌中，丢弃 1 张记述有《保存》或拥有[HERO]特征的卡牌，并《抽2张卡》？",
        ),
        TRASH_PICK: PromptRef (
            "Choose a card with ＜Save＞ in its text or the [Hero] trait in your hand to trash",
                "自分の手札から、破棄する≪セーブ≫の記述があるか特徴に[ヒーロー]を持つカードを1枚選ぶ",
                "從我方手牌中，選擇要廢除的 1 張有記載《儲存》或擁有[英雄]特徵的卡片",
                "从我方的手牌中，选择要丢弃的 1 张记述有《保存》或拥有[HERO]特征的卡牌",
        ),
    }
    bt21_064("BT21-064") {
        TRASH_GATE: PromptRef (
            "Trash 1 card with [Guilmon]/[Growlmon]/[Gallantmon]/[Megidramon] in its name or the [Hero] trait from your hand to draw 2 cards?",
                "名称に[ギルモン]/[グラウモン]/[デュークモン]/[メギドラモン]を含むか特徴に[ヒーロー]を持つカードを手札から1枚破棄してカードを2枚引く？",
                "廢除 1 張手牌中名稱包含「基爾獸」/「古拉獸」/「紅蓮騎士獸」/「滅世魔龍獸」或擁有「英雄」特徵的卡片以抽 2 張卡？",
                "丢弃 1 张手牌中名称中包含“基尔兽”/“古拉兽”/“公爵兽”/“灭世龙兽”或拥有“HERO”特征的卡牌以抽 2 张卡？",
        ),
        TRASH_PICK: PromptRef (
            "Choose the card in your hand to trash",
                "破棄する手札のカードを1枚選ぶ",
                "選擇要廢除的手牌卡片",
                "选择要丢弃的手牌卡牌",
        ),
    }
    bt21_066("BT21-066") {
        PLAY_TAMER_GATE: PromptRef (
            "Play 1 Tamer card with the [Hunter] or [Hero] trait from your hand without paying the cost?",
                "自分の手札から、特徴に[ハンター]/[ヒーロー]を持つテイマーカードを1枚コストを支払わず登場させる？",
                "從我方手牌中，1 張擁有[狩獵者]/[英雄]特徵的馴獸師卡不需耗費消耗值即可登場？",
                "从我方的手牌中，不支付费用登场 1 张拥有[猎人]/[HERO]特征的驯兽师卡牌？",
        ),
        PLACE_PICK: PromptRef (
            "Choose 1 Digimon card with ＜Save＞ in its text or the [Hero] trait from your hand or trash to place under one of your Tamers",
                "自分の手札/トラッシュから、自分のテイマーの下に置く、≪セーブ≫の記述があるか特徴に[ヒーロー]を持つデジモンカードを1枚選ぶ",
                "從我方手牌/廢卡區中，選擇要放置在我方馴獸師下面的 1 張有記載《儲存》或擁有[英雄]特徵的數碼寶貝卡",
                "从我方的手牌/废弃区中，选择要置于我方驯兽师下方的 1 张记述有《保存》或拥有[HERO]特征的数码宝贝卡牌",
        ),
        PLACE_TAMER: PromptRef (
            "Choose 1 of your Tamers to place the card under",
                "カードを下に置く自分のテイマーを1体選ぶ",
                "選擇要在其下面放置卡片的我方馴獸師",
                "选择要在其下方放置卡牌的我方驯兽师",
        ),
    }
    bt21_067("BT21-067") {
        RETURN_GATE: PromptRef (
            "Return 1 Digimon card with the [ADVENTURE] trait from your trash to the hand?",
                "自分のトラッシュの特徴に[アドベンチャー]を持つデジモンカード1枚を手札に戻す？",
                "將我方廢卡區中1張擁有「大冒險」特徵的數碼寶貝卡放回手牌？",
                "将我方废弃区中1张拥有“大冒险”特征的数码宝贝卡牌放回手牌？",
        ),
        RETURN_PICK: PromptRef (
            "Choose 1 Digimon card with the [ADVENTURE] trait in your trash to return to the hand",
                "手札に戻す自分のトラッシュの特徴に[アドベンチャー]を持つデジモンカードを1枚選ぶ",
                "選擇要放回手牌的我方廢卡區中擁有「大冒險」特徵的數碼寶貝卡",
                "选择要放回手牌的我方废弃区中拥有“大冒险”特征的数码宝贝卡牌",
        ),
    }
    bt21_068("BT21-068") {
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with 4000 DP or less to delete",
                "消滅させる相手のDP4000以下のデジモンを1体選ぶ",
                "選擇要消滅的對方 1 隻 DP值4000 以下數碼寶貝",
                "选择要消灭的对方 1 只 DP不高于4000 的数码宝贝",
        ),
    }
    bt21_069("BT21-069") {
        PLACE_GATE: PromptRef (
            "Place 1 Digimon card with [Gammamon] in its name from your hand or trash as this Digimon's bottom digivolution card to delete 1 of your opponent's level 4 or lower Digimon?",
                "自分の手札かトラッシュから、名称に[ガンマモン]を含むデジモンカード1枚をこのデジモンの進化元の下に置き、Lv.4以下の相手のデジモンを1体消滅させる？",
                "從我方手牌或廢卡區中，將 1 張名稱包含[伽馬獸]的數碼寶貝卡放置在此數碼寶貝的進化元下面，消滅 1 隻Lv.4以下的對方數碼寶貝？",
                "从我方的手牌或废弃区中，将 1 张名称中包含[伽马兽]的数码宝贝卡牌置于此数码宝贝的进化源最下方，消灭 1 只等级不高于Lv.4的对方数码宝贝？",
        ),
        PLACE_PICK: PromptRef (
            "Choose 1 Digimon card with [Gammamon] in its name from your hand or trash to place as this Digimon's bottom digivolution card",
                "自分の手札かトラッシュから、このデジモンの進化元の下に置く名称に[ガンマモン]を含むデジモンカードを1枚選ぶ",
                "從我方手牌或廢卡區中，選擇要放置在此數碼寶貝進化元下面的 1 張名稱包含[伽馬獸]的數碼寶貝卡",
                "从我方的手牌或废弃区中，选择要置于此数码宝贝进化源最下方的 1 张名称中包含[伽马兽]的数码宝贝卡牌",
        ),
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's level 4 or lower Digimon to delete",
                "消滅させるLv.4以下の相手のデジモンを1体選ぶ",
                "選擇要消滅的 1 隻Lv.4以下的對方數碼寶貝",
                "选择要消灭的 1 只等级不高于Lv.4的对方数码宝贝",
        ),
    }
    bt21_070("BT21-070") {
        RETURN_GATE: PromptRef (
            "Return 1 Digimon card with the [Appmon] trait from your trash to the hand?",
                "自分のトラッシュの特徴に[アプモン]を持つデジモンカードを1枚手札に戻す？",
                "將我方廢卡區中1張擁有「APP獸」特徵的數碼寶貝卡放回手牌？",
                "将我方废弃区中1张拥有“应用兽”特征的数码宝贝卡牌放回手牌？",
        ),
        RETURN_PICK: PromptRef (
            "Choose a Digimon card with the [Appmon] trait in your trash to return to the hand",
                "手札に戻す自分のトラッシュの特徴に[アプモン]を持つデジモンカードを1枚選ぶ",
                "選擇要放回手牌的我方廢卡區中擁有「APP獸」特徵的數碼寶貝卡",
                "选择要放回手牌的我方废弃区中拥有“应用兽”特征的数码宝贝卡牌",
        ),
    }
    bt21_071("BT21-071") {
        PLACE_GATE: PromptRef (
            "Place 1 card with the [Appmon] or [Three Musketeers] trait from your hand or trash as 1 of your Digimon's bottom digivolution card to gain 1 memory?",
                "自分の手札かトラッシュから、特徴に「アプモン」か「三銃士」を持つカード1枚を自分のデジモン1体の進化元の下に置いて、メモリー+1する？",
                "從我方手牌或廢卡區將 1 張擁有「APP獸」或「三槍手」特徵的卡片放置在我方 1 隻數碼寶貝的進化元下面，記憶體+1？",
                "从我方手牌或废弃区将 1 张拥有“应用兽”或“三枪手”特征的卡牌置于我方 1 只数码宝贝的进化源最下方，内存值+1？",
        ),
        PLACE_PICK: PromptRef (
            "Choose 1 card with the [Appmon] or [Three Musketeers] trait from your hand or trash to place as the bottom digivolution card",
                "自分の手札かトラッシュから、進化元の下に置く特徴に「アプモン」か「三銃士」を持つカード1枚を選ぶ",
                "選擇我方手牌或廢卡區中要放置在進化元下面的 1 張擁有「APP獸」或「三槍手」特徵的卡片",
                "选择我方手牌或废弃区中要置于进化源最下方的 1 张拥有“应用兽”或“三枪手”特征的卡牌",
        ),
        HOST_PICK: PromptRef (
            "Choose 1 of your Digimon to place the card as its bottom digivolution card",
                "カードを進化元の下に置く自分のデジモン1体を選ぶ",
                "選擇要將卡片放置在其進化元下面的我方 1 隻數碼寶貝",
                "选择要将卡牌置于其进化源最下方的我方 1 只数码宝贝",
        ),
        LINK_TRASH_PICK: PromptRef (
            "Choose 2 cards in your hand to trash (after drawing 2)",
                "（2枚引いた後）破棄する手札のカードを2枚選ぶ",
                "（抽 2 張後）選擇要廢除的 2 張手牌",
                "（抽 2 张后）选择要丢弃的 2 张手牌",
        ),
    }
    bt21_072("BT21-072") {
        ATTACK_GATE: PromptRef (
            "Have this Digimon attack without suspending?",
                "このデジモンをレストせずにアタックさせる？",
                "讓此數碼寶貝不置為休息狀態進行攻擊？",
                "让此数码宝贝不转换为休息状态进行攻击？",
        ),
    }
    bt21_073("BT21-073") {
        PREVENT_GATE: PromptRef (
            "Trash 1 of this Digimon's link cards to prevent it from leaving the battle area?",
                "このデジモンのリンクカードを1枚破棄し、場を離れるのを防ぐ？",
                "廢除此數碼寶貝 1張連線卡片，以防止其離場？",
                "丢弃此数码宝贝 1张链接卡牌，以防止其离场？",
        ),
        LINK_GATE: PromptRef (
            "Link 1 level 4 or lower Digimon card from your trash or this Digimon's digivolution cards to this Digimon without paying the cost?",
                "自分のトラッシュかこのデジモンの進化元から、Lv.4以下のデジモンカードを1枚このデジモンにコストを支払わずリンクする？",
                "從我方廢卡區或此數碼寶貝進化元中，不需耗費消耗值將1張Lv.4以下的數碼寶貝卡與此數碼寶貝連線？",
                "从我方废弃区或此数码宝贝进化源中，不支付费用将1张等级不高于Lv.4的数码宝贝卡牌与此数码宝贝链接？",
        ),
        LINK_PICK: PromptRef (
            "Choose the level 4 or lower Digimon card to link (from your trash or this Digimon's digivolution cards)",
                "リンクするLv.4以下のデジモンカードをトラッシュかこのデジモンの進化元から選ぶ",
                "選擇要連線的Lv.4以下數碼寶貝卡（廢卡區或此數碼寶貝進化元）",
                "选择要链接的等级不高于Lv.4的数码宝贝卡牌（废弃区或此数码宝贝进化源）",
        ),
        GRANT_TARGET: PromptRef (
            "Choose 1 of your opponent's Digimon to give \"[Start of Your Main Phase] This Digimon attacks\" until the end of your opponent's turn",
                "相手のターン終了まで「【自分のメインフェイズ開始時】このデジモンでアタックする。」の効果を与える相手のデジモンを1体選ぶ",
                "選擇1隻對方數碼寶貝，在對方回合結束前造成「【我方主要階段開始時】使用此數碼寶貝進行攻擊。」的效果",
                "选择1只对方数码宝贝，直到对方的回合结束为止给与“【我方的主要阶段开始时】用此数码宝贝进行攻击。”效果",
        ),
    }
    bt21_074("BT21-074") {
        PLACE_GATE: PromptRef (
            "Place 1 card with the [Appmon] or [Three Musketeers] trait from your hand or trash as one of your Digimon's bottom digivolution card so your opponent's effects can't return it to hands or decks or affect it with ＜De-Digivolve＞ until the end of their turn?",
                "自分の手札かトラッシュから、特徴に「アプモン」か「三銃士」を持つカード1枚を自分のデジモンの進化元の下に置いて、相手のターン終了までそのデジモンを相手の効果による手札/デッキへの移動と≪退化≫から守る？",
                "從我方手牌或廢卡區將 1 張擁有「APP獸」或「三槍手」特徵的卡片放置在我方數碼寶貝的進化元下面，使該數碼寶貝在對方回合結束前不會因對方的效果而放回手牌／卡組、也不受《退化》的效果影響？",
                "从我方手牌或废弃区将 1 张拥有“应用兽”或“三枪手”特征的卡牌置于我方数码宝贝的进化源最下方，使该数码宝贝直到对方的回合结束为止不会因对方的效果而放回到手牌／卡组，且不受到《退化》效果的影响？",
        ),
        PLACE_PICK: PromptRef (
            "Choose 1 card with the [Appmon] or [Three Musketeers] trait from your hand or trash to place as the bottom digivolution card",
                "自分の手札かトラッシュから、進化元の下に置く特徴に「アプモン」か「三銃士」を持つカード1枚を選ぶ",
                "選擇我方手牌或廢卡區中要放置在進化元下面的 1 張擁有「APP獸」或「三槍手」特徵的卡片",
                "选择我方手牌或废弃区中要置于进化源最下方的 1 张拥有“应用兽”或“三枪手”特征的卡牌",
        ),
        HOST_PICK: PromptRef (
            "Choose 1 of your Digimon to place the card as its bottom digivolution card (it gains the protection until the end of your opponent's turn)",
                "カードを進化元の下に置く自分のデジモン1体を選ぶ（相手のターン終了まで保護される）",
                "選擇要將卡片放置在其進化元下面的我方 1 隻數碼寶貝（在對方回合結束前獲得保護）",
                "选择要将卡牌置于其进化源最下方的我方 1 只数码宝贝（直到对方的回合结束为止获得保护）",
        ),
        DEDIGIV_GATE: PromptRef (
            "Trash 1 card with the [Appmon] or [Three Musketeers] trait from your Digimon's digivolution cards to ＜De-Digivolve 1＞ 1 of your opponent's Digimon?",
                "自分のデジモンの進化元から、特徴に「アプモン」か「三銃士」を持つカード1枚を破棄し、相手のデジモン1体を≪退化1≫する？",
                "從我方數碼寶貝的進化元中廢除 1 張擁有「APP獸」或「三槍手」特徵的卡片，將對方 1 隻數碼寶貝《退化1》？",
                "从我方数码宝贝的进化源中丢弃 1 张拥有“应用兽”或“三枪手”特征的卡牌，将对方 1 只数码宝贝《退化1》？",
        ),
        DEDIGIV_TRASH_PICK: PromptRef (
            "Choose 1 card with the [Appmon] or [Three Musketeers] trait from your Digimon's digivolution cards to trash (cost)",
                "自分のデジモンの進化元から、破棄する特徴に「アプモン」か「三銃士」を持つカード1枚を選ぶ（コスト）",
                "選擇我方數碼寶貝的進化元中要廢除的 1 張擁有「APP獸」或「三槍手」特徵的卡片（代價）",
                "选择我方数码宝贝的进化源中要丢弃的 1 张拥有“应用兽”或“三枪手”特征的卡牌（代价）",
        ),
        DEDIGIV_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to ＜De-Digivolve 1＞",
                "≪退化1≫する相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝進行《退化1》",
                "选择 1 只对方数码宝贝进行《退化1》",
        ),
        LINK_DELETE: PromptRef (
            "Choose 1 of your opponent's level 4 or lower Digimon to delete",
                "消滅させるLv.4以下の相手のデジモン1体を選ぶ",
                "選擇對方 1 隻 Lv.4 以下數碼寶貝消滅",
                "选择对方 1 只等级不高于 Lv.4 的数码宝贝消灭",
        ),
    }
    bt21_075("BT21-075") {
        GRANT_PICK: PromptRef (
            "Choose 1 of your Digimon to gain ＜Raid＞ and ＜Retaliation＞ until your opponent's turn ends",
                "相手のターン終了まで≪突進≫と≪道連れ≫を得る自分のデジモンを1体選ぶ",
                "選擇 1 隻你的數碼寶貝，獲得《突進》與《同行》直到對方回合結束",
                "选择 1 只你的数码宝贝，获得《突进》与《同归于尽》直到对方的回合结束",
        ),
        PLAY_GATE: PromptRef (
            "Play 1 card with the [ADVENTURE] trait and a play cost of 4 or less from your trash without paying the cost?",
                "自分のトラッシュから、特徴に[アドベンチャー]を持つ登場コスト4以下のカード1枚をコストを支払わず登場させる？",
                "從我方廢卡區中，1 張擁有[大冒險]特徵登場消耗值4以下的卡片不需耗費消耗值即可登場？",
                "从我方的废弃区中，不支付费用登场 1 张拥有[大冒险]特征且登场费用不高于4的卡牌？",
        ),
    }
    bt21_076("BT21-076") {
        DIGIVOLVE_GATE: PromptRef (
            "Digivolve this Digimon into a Digimon card with [Megidramon] or [ChaosGallantmon] in its name in your hand (digivolution cost reduced by 1 for every 10 total cards in both players' trashes)?",
                "このデジモンを手札の名称に[メギドラモン]/[カオスデュークモン]を含むデジモンカードに進化させる（お互いのトラッシュ合計10枚ごとに支払う進化コスト-1）？",
                "讓此數碼寶貝進化成手牌中名稱包含「滅世魔龍獸」/「混沌紅蓮騎士獸」的數碼寶貝卡（雙方廢卡區合計每10張卡片，耗費進化消耗值-1）？",
                "让此数码宝贝进化成手牌中名称中包含“灭世龙兽”/“混沌公爵兽”的数码宝贝卡牌（双方废弃区合计每10张卡牌，需支付的进化费用-1）？",
        ),
        DIGIVOLVE_PICK: PromptRef (
            "Choose the Digimon card with [Megidramon] or [ChaosGallantmon] in its name in your hand to digivolve into",
                "進化先の、手札の名称に[メギドラモン]か[カオスデュークモン]を含むデジモンカードを選ぶ",
                "選擇要進化成的、手牌中名稱包含「滅世魔龍獸」或「混沌紅蓮騎士獸」的數碼寶貝卡",
                "选择要进化成的、手牌中名称中包含“灭世龙兽”或“混沌公爵兽”的数码宝贝卡牌",
        ),
    }
