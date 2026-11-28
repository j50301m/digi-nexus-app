    bt22_015("BT22-015") {
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's lowest-DP Digimon to delete",
                "消滅させる相手の最もDPが低いデジモンを1体選ぶ",
                "選擇要消滅的 1 隻對方DP值最低的數碼寶貝",
                "选择要消灭的 1 只对方 DP 最低的数码宝贝",
        ),
        RETURN_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to return to the bottom of the deck",
                "デッキの下に戻す相手のデジモンを1体選ぶ",
                "選擇要放回卡組下面的 1 隻對方數碼寶貝",
                "选择要放回到其卡组最下方的 1 只对方数码宝贝",
        ),
    }
    bt22_016("BT22-016") {
        GROUP_APPMON: HeadingRef (
            "card with the [Appmon] trait",
                "特徴に「アプモン」を持つカード",
                "擁有「APP獸」特徵的卡片",
                "拥有“应用兽”特征的卡牌",
        ),
        GROUP_ENT_AWAKE: HeadingRef (
            "card with the [Entertainment] or [Awakening] trait",
                "特徴に「エンタメ」/「覚醒」を持つカード",
                "擁有「娛樂」/「覺醒 」特徵的卡片",
                "拥有“娱乐”/“觉醒”特征的卡牌",
        ),
        ADD_APPMON: PromptRef (
            "Add 1 revealed card with the [Appmon] trait to your hand",
                "オープンしたカードから、特徴に[アプモン]を持つカードを1枚手札に加える",
                "從翻開的卡片中將 1 張擁有「APP獸」特徵的卡片加入手牌",
                "从翻开的卡牌中将1张拥有“应用兽”特征的卡牌加入手牌",
        ),
        ADD_ENT_AWAKE: PromptRef (
            "Add 1 revealed card with the [Entertainment] or [Awakening] trait to your hand",
                "オープンしたカードから、特徴に[エンタメ]か[覚醒]を持つカードを1枚手札に加える",
                "從翻開的卡片中將 1 張擁有「娛樂」或「覺醒」特徵的卡片加入手牌",
                "从翻开的卡牌中将1张拥有“娱乐”或“觉醒”特征的卡牌加入手牌",
        ),
        TRASH_TARGET: PromptRef (
            "Choose 1 of your opponent's Digimon to trash 1 of its digivolution cards",
                "進化元を1枚破棄する相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝，廢除其 1 張進化元卡",
                "选择 1 只对方数码宝贝，丢弃其 1 张进化源卡",
        ),
    }
    bt22_017("BT22-017") {
        GROUP_OMNIMON: HeadingRef (
            "card with [Omnimon] in its text",
                "「オメガモン」の記述があるカード",
                "有記載「奧米加獸」的卡片",
                "记述有“奥米加兽”的卡牌",
        ),
        GROUP_CS: HeadingRef (
            "card with the [CS] trait",
                "特徴に「CS」を持つカード",
                "擁有「CS」特徵的卡片",
                "拥有“CS”特征的卡牌",
        ),
        ADD_OMNIMON: PromptRef (
            "Add 1 revealed card with [Omnimon] in its text to your hand",
                "オープンしたカードから、[オメガモン]の記述があるカードを1枚手札に加える",
                "從翻開的卡片中將 1 張有記載「奧米加獸」的卡片加入手牌",
                "从翻开的卡牌中将 1 张记述有“奥米加兽”的卡牌加入手牌",
        ),
        ADD_CS: PromptRef (
            "Add 1 revealed card with the [CS] trait to your hand",
                "オープンしたカードから、特徴に[CS]を持つカードを1枚手札に加える",
                "從翻開的卡片中將 1 張擁有「CS」特徵的卡片加入手牌",
                "从翻开的卡牌中将 1 张拥有“CS”特征的卡牌加入手牌",
        ),
    }
    bt22_019("BT22-019") {
        PREVENT_GATE: PromptRef (
            "Suspend this Digimon to prevent it from leaving the battle area?",
                "このデジモンをレストさせることで、バトルエリアを離れるのを防ぐ？",
                "使此數碼寶貝休息，使其不離開戰鬥區？",
                "将此数码宝贝转换为休息状态，使其不离开战斗区？",
        ),
    }
    bt22_020("BT22-020") {
        PLACE_GATE: PromptRef (
            "Place 1 Digimon card with [Gammamon] in its name from your hand as this Digimon's bottom digivolution card to ＜Draw 1＞?",
                "自分の手札から、名称に「ガンマモン」を含むデジモンカード1枚をこのデジモンの進化元の下に置くことで、≪1ドロー≫する？",
                "從我方手牌中，將 1 張名稱包含「伽馬獸」的數碼寶貝卡放置在此數碼寶貝的進化元下面，並《1抽》？",
                "从我方手牌中，将 1 张名称中包含“伽马兽”的数码宝贝卡牌置于此数码宝贝的进化源最下方，并《抽1张卡》？",
        ),
        PLACE_PICK: PromptRef (
            "Choose 1 Digimon card with [Gammamon] in its name from your hand to place as this Digimon's bottom digivolution card",
                "自分の手札から、このデジモンの進化元の下に置く名称に「ガンマモン」を含むデジモンカード1枚を選ぶ",
                "從我方手牌中，選擇 1 張名稱包含「伽馬獸」的數碼寶貝卡放置在此數碼寶貝的進化元下面",
                "从我方手牌中，选择 1 张名称中包含“伽马兽”的数码宝贝卡牌置于此数码宝贝的进化源最下方",
        ),
    }
    bt22_021("BT22-021") {
        PLACE_GATE: PromptRef (
            "Place 1 level 5 or lower Digimon card with [Aqua] or [Sea Animal] in any of its traits from your hand as one of your Digimon's bottom digivolution card?",
                "自分の手札から、特徴に[水棲]を含むLv.5以下のデジモンカード1枚を自分のデジモンの進化元の下に置く？",
                "從我方手牌中，將 1 張含有[水棲]特徵Lv.5以下的數碼寶貝卡放置在我方數碼寶貝的進化元下面？",
                "从我方的手牌中，将 1 张特征中包含[水栖]且等级不高于Lv.5的数码宝贝卡牌置于我方数码宝贝的进化源最下方？",
        ),
        PLACE_HAND_PICK: PromptRef (
            "Choose 1 level 5 or lower Digimon card with [Aqua] or [Sea Animal] in any of its traits in your hand to place as a bottom digivolution card",
                "自分の手札から置く、特徴に[水棲]を含むLv.5以下のデジモンカードを1枚選ぶ",
                "從我方手牌中，選擇要放置的 1 張含有[水棲]特徵Lv.5以下的數碼寶貝卡",
                "从我方的手牌中，选择要放置的 1 张特征中包含[水栖]且等级不高于Lv.5的数码宝贝卡牌",
        ),
        PLACE_HOST_PICK: PromptRef (
            "Choose one of your Digimon to place the card under (as its bottom digivolution card)",
                "カードを進化元の下に置く自分のデジモンを1体選ぶ",
                "選擇要將卡片放置在其進化元下面的 1 隻我方數碼寶貝",
                "选择要将卡牌置于其进化源最下方的 1 只我方数码宝贝",
        ),
    }
    bt22_022("BT22-022") {
        PLAY_TAMER_GATE: PromptRef (
            "Play 1 Tamer with [Veedramon] in its text from your hand without paying the cost?",
                "手札から[ブイドラモン]の記述があるテイマーカードを1枚コストを支払わず登場させる？",
                "從手牌不需耗費消耗值登場 1 張有記載「V龍獸」的馴獸師卡？",
                "从手牌不支付费用登场 1 张记述有“V龙兽”的驯兽师卡牌？",
        ),
        PREVENT_GATE: PromptRef (
            "Suspend this Digimon to prevent it from leaving the battle area?",
                "このデジモンをレストさせることで、バトルエリアを離れるのを防ぐ？",
                "使此數碼寶貝休息，使其不離開戰鬥區？",
                "将此数码宝贝转换为休息状态，使其不离开战斗区？",
        ),
    }
    bt22_023("BT22-023") {
        RETURN_PICK: PromptRef (
            "Choose 1 of your opponent's level 4 or lower Digimon to return to the bottom of the deck",
                "デッキの下に戻す相手のLv.4以下のデジモンを1体選ぶ",
                "選擇對方 1 隻 Lv.4 以下的數碼寶貝放回卡組下面",
                "选择对方 1 只等级不高于Lv.4的数码宝贝放回到其卡组最下方",
        ),
        UNSUSPEND_GATE: PromptRef (
            "Unsuspend 1 of your blue Digimon or Tamers?",
                "青の自分のデジモン／テイマー1体をアクティブにする？",
                "將 1 隻我方藍色數碼寶貝或馴獸師置為活動狀態？",
                "将 1 只我方蓝色数码宝贝或驯兽师转换为活跃状态？",
        ),
        UNSUSPEND_PICK: PromptRef (
            "Choose 1 of your blue Digimon or Tamers to unsuspend",
                "アクティブにする青の自分のデジモン／テイマー1体を選ぶ",
                "選擇要置為活動狀態的 1 隻我方藍色數碼寶貝或馴獸師",
                "选择要转换为活跃状态的 1 只我方蓝色数码宝贝或驯兽师",
        ),
        SELF_UNSUSPEND_GATE: PromptRef (
            "Unsuspend this Digimon?",
                "このデジモンをアクティブにする？",
                "將此數碼寶貝置為活動狀態？",
                "将此数码宝贝转换为活跃状态？",
        ),
    }
    bt22_024("BT22-024") {
        HAND_MAIN_GATE: PromptRef (
            "Place 1 [Shellmon] from your trash as your [Sangomon]'s bottom digivolution card so it digivolves into this MarineBullmon card for a digivolution cost of 3, ignoring digivolution requirements?",
                "自分のトラッシュの「シェルモン」1枚を自分の「サンゴモン」の進化元の下に置いて、そのデジモンをこの「マリンブルモン」に進化条件を無視して進化コスト3で進化させる？",
                "從我方廢卡區將 1 張「貝殼獸」放置在我方「珊瑚獸」的進化元下面，使該數碼寶貝無視進化條件耗費進化消耗值 3 進化成這張「海蛞蝓獸」？",
                "从我方废弃区将 1 张“贝壳兽”置于我方“珊瑚兽”的进化源最下方，使该数码宝贝无视进化条件且支付 3 费用进化成此“海蛞蝓兽”卡牌？",
        ),
        SANGOMON_PICK: PromptRef (
            "Choose 1 of your [Sangomon]s to digivolve into this MarineBullmon card (place 1 [Shellmon] from your trash as its bottom digivolution card)",
                "この「マリンブルモン」に進化させる自分の[サンゴモン]を1体選ぶ（自分のトラッシュの[シェルモン]1枚をその進化元の下に置く）",
                "選擇要進化成這張「海蛞蝓獸」的我方[珊瑚獸]（將我方廢卡區的 1 張[貝殼獸]放置在其進化元下面）",
                "选择要进化成此“海蛞蝓兽”卡牌的我方[珊瑚兽]（将我方废弃区的 1 张[贝壳兽]置于其进化源最下方）",
        ),
        PLAY_GATE: PromptRef (
            "Play 1 level 4 or lower Digimon card with [Aqua] or [Sea Animal] in any of its traits from this Digimon's digivolution cards without paying the cost?",
                "このデジモンの進化元から、特徴に「水棲」を含むLv.4以下のデジモンカード1枚をコストを支払わずに登場させる？",
                "從此數碼寶貝的進化元中，1 張含有「水棲」特徵Lv.4以下的數碼寶貝卡不需耗費消耗值即可登場？",
                "从此数码宝贝的进化源不支付费用登场 1 张特征中包含“水栖”且等级不高于 Lv.4 的数码宝贝卡牌？",
        ),
        PLAY_PICK: PromptRef (
            "Choose 1 level 4 or lower Digimon card with [Aqua] or [Sea Animal] in any of its traits from this Digimon's digivolution cards to play without paying the cost",
                "このデジモンの進化元から、コストを支払わず登場させる特徴に「水棲」を含むLv.4以下のデジモンカードを1枚選ぶ",
                "從此數碼寶貝的進化元中，選擇要不需耗費消耗值登場的 1 張含有「水棲」特徵Lv.4以下的數碼寶貝卡",
                "从此数码宝贝的进化源中，选择要不支付费用登场的 1 张特征中包含“水栖”且等级不高于Lv.4的数码宝贝卡牌",
        ),
    }
    bt22_025("BT22-025") {
        RETURN_PICK: PromptRef (
            "Choose 1 of your opponent's lowest level Digimon to return to the bottom of the deck",
                "デッキの下に戻す最もLv.の低い相手のデジモンを1体選ぶ",
                "選擇 1 隻Lv.最低的對方數碼寶貝放回卡組下面",
                "选择 1 只Lv.数值最低的对方数码宝贝放回卡组最下方",
        ),
        PLAY_TAMER_GATE: PromptRef (
            "Play 1 play-cost-4-or-lower blue Tamer from your hand without paying the cost?",
                "手札から青の登場コスト4以下のテイマーカードを1枚コストを支払わず登場させる？",
                "從手牌不需耗費消耗值登場 1 張登場消耗值4以下的藍色馴獸師卡？",
                "从手牌不支付费用登场 1 张登场费用不高于4的蓝色驯兽师卡牌？",
        ),
        MODE_PROMPT: PromptRef (
            "Choose 1 effect to activate",
                "発揮する効果を1つ選ぶ",
                "選擇要發揮的 1 項效果",
                "选择要发挥的 1 个效果",
        ),
        MODE_RETURN: PromptRef (
            "Return 1 opponent's lowest level Digimon to the deck bottom",
                "最もLv.の低い相手のデジモン1体をデッキの下に戻す",
                "將 1 隻對方Lv.最低的數碼寶貝放回卡組下面",
                "将 1 只对方Lv.数值最低的数码宝贝放回卡组最下方",
        ),
        MODE_PLAY_TAMER: PromptRef (
            "Play 1 play-cost-4-or-lower blue Tamer from your hand without paying the cost",
                "自分の手札から青の登場コスト4以下のテイマーカード1枚をコストを支払わずに登場できる",
                "從手牌不需耗費消耗值登場 1 張藍色登場消耗值 4 以下的馴獸師卡",
                "从手牌不支付费用登场 1 张登场费用不高于4的蓝色驯兽师卡牌",
        ),
        UNSUSPEND_SELF: PromptRef (
            "Unsuspend this Digimon?",
                "このデジモンをアクティブにする？",
                "將此數碼寶貝置為活動狀態？",
                "将此数码宝贝转换为活跃状态？",
        ),
    }
    bt22_026("BT22-026") {
        GABUMON_PICK: PromptRef (
            "Choose 1 of your [Gabumon] to digivolve into this card (digivolution cost 6, ignoring digivolution requirements)",
                "このカードに進化させる自分の「ガブモン」1体を選ぶ（進化コスト6、進化条件を無視）",
                "選擇要進化成這張卡片的我方「加布獸」1 隻（進化消耗值 6，無視進化條件）",
                "选择要进化成此卡牌的我方“加布兽”1 只（支付 6 费用，无视进化条件）",
        ),
        AGUMON_PICK: PromptRef (
            "Choose 1 of your [Agumon] to digivolve into [WarGreymon] in your hand (without paying the cost, ignoring digivolution requirements)",
                "手札の「ウォーグレイモン」に進化させる自分の「アグモン」1体を選ぶ（コストを支払わずに、進化条件を無視）",
                "選擇要進化成我方手牌中「戰鬥暴龍獸」的我方「亞古獸」1 隻（不需耗費消耗值，無視進化條件）",
                "选择要进化成我方手牌中“战斗暴龙兽”的我方“亚古兽”1 只（不支付费用，无视进化条件）",
        ),
        WARGREYMON_PICK: PromptRef (
            "Choose a [WarGreymon] card in your hand to digivolve into",
                "進化先となる手札の[ウォーグレイモン]を1枚選ぶ",
                "從我方手牌中選擇要進化成的 1 張「戰鬥暴龍獸」",
                "从我方手牌中选择要进化成的 1 张“战斗暴龙兽”",
        ),
        RETURN_HAND_PICK: PromptRef (
            "Choose 1 of your opponent's lowest level Digimon to return to the hand",
                "手札に戻す最もLv.の低い相手のデジモンを1体選ぶ",
                "選擇對方 1 隻 Lv. 最低的數碼寶貝放回手牌",
                "选择对方 1 只 Lv.数值最低的数码宝贝放回到其手牌中",
        ),
        MODE_PROMPT: PromptRef (
            "Choose 1 effect to activate",
                "発揮する効果を1つ選ぶ",
                "選擇要發揮的 1 項效果",
                "选择要发挥的 1 个效果",
        ),
        MODE_AGUMON: PromptRef (
            "1 of your [Agumon] may digivolve into [WarGreymon] in your hand, ignoring digivolution requirements and without paying the cost",
                "自分の「アグモン」1体を手札の「ウォーグレイモン」に進化条件を無視してコストを支払わずに進化できる",
                "我方 1 隻「亞古獸」可無視進化條件，不需耗費消耗值即可進化成手牌中的「戰鬥暴龍獸」",
                "可以将我方1只“亚古兽”无视进化条件且不支付费用进化成手牌中的“战斗暴龙兽”",
        ),
        MODE_RETURN_HAND: PromptRef (
            "Return 1 opponent's lowest level Digimon to the hand",
                "最もLv.の低い相手のデジモン1体を手札に戻す",
                "將對方 1 隻 Lv. 最低的數碼寶貝放回手牌",
                "将对方1只Lv.数值最低的数码宝贝放回到其手牌中",
        ),
    }
    bt22_027("BT22-027") {
        PLACE_GATE: PromptRef (
            "Place 1 level 5 or lower Digimon card with [Aqua] or [Sea Animal] in any of its traits from your hand as this Digimon's bottom digivolution card to prevent 1 of your opponent's Digimon or Tamers from suspending until the end of their turn?",
                "自分の手札から、特徴に[水棲]を含むLv.5以下のデジモンカード1枚をこのデジモンの進化元の下に置き、相手のターン終了まで相手のデジモン/テイマー1体をレストできなくする？",
                "從我方手牌中，將 1 張含有[水棲]特徵Lv.5以下的數碼寶貝卡放置在此數碼寶貝的進化元下面，使對方 1 隻數碼寶貝或馴獸師在對方回合結束前無法休息？",
                "从我方的手牌中，将 1 张特征中包含[水栖]且等级不高于Lv.5的数码宝贝卡牌置于此数码宝贝的进化源最下方，使对方 1 只数码宝贝或驯兽师直到对方的回合结束为止无法转换为休息状态？",
        ),
        PLACE_PICK: PromptRef (
            "Choose 1 level 5 or lower Digimon card with [Aqua] or [Sea Animal] in any of its traits in your hand to place as this Digimon's bottom digivolution card",
                "自分の手札から、このデジモンの進化元の下に置く特徴に[水棲]を含むLv.5以下のデジモンカードを1枚選ぶ",
                "從我方手牌中，選擇要放置在此數碼寶貝進化元下面的 1 張含有[水棲]特徵Lv.5以下的數碼寶貝卡",
                "从我方的手牌中，选择要置于此数码宝贝进化源最下方的 1 张特征中包含[水栖]且等级不高于Lv.5的数码宝贝卡牌",
        ),
        SUSPEND_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon or Tamers to prevent from suspending until the end of their turn",
                "相手のデジモンかテイマーを1体選ぶ。相手のターン終了まで、そのデジモンかテイマーはレストできない",
                "選擇 1 隻對方數碼寶貝或馴獸師，使其在對方回合結束前無法休息",
                "选择 1 只对方数码宝贝或驯兽师，使其直到对方的回合结束为止无法转换为休息状态",
        ),
        RETURN_PICK: PromptRef (
            "Choose 1 of your opponent's level 5 or lower Digimon to return to the bottom of the deck",
                "デッキの下に戻す相手のLv.5以下のデジモンを1体選ぶ",
                "選擇要放回卡組下面的 1 隻對方Lv.5以下數碼寶貝",
                "选择要放回到其卡组最下方的 1 只对方等级不高于Lv.5的数码宝贝",
        ),
    }
    bt22_028("BT22-028") {
        PLAY_GATE: PromptRef (
            "Play 1 each of level 3, level 4 and level 5 Digimon cards with [Aqua] or [Sea Animal] in any of their traits from this Digimon's digivolution cards without paying the costs?",
                "このデジモンの進化元から特徴に「水棲」を含むLv.3とLv.4とLv.5のデジモンカードを1枚ずつコストを支払わずに登場させる？",
                "從此數碼寶貝的進化元不需耗費消耗值各登場1張含有「水棲」特徵的 Lv.3、Lv.4、Lv.5的數碼寶貝卡？",
                "从此数码宝贝的进化源不支付费用各登场1张特征中包含“水栖”的 Lv.3、Lv.4、Lv.5的数码宝贝卡牌？",
        ),
        PLAY_PICK: PromptRef (
            "Choose which Digimon card of this level with [Aqua] or [Sea Animal] in any of its traits to play from the digivolution cards",
                "この進化元から登場させるこのLv.の特徴に「水棲」を含むデジモンカードを1枚選ぶ",
                "選擇要從進化元登場的此Lv.、含有「水棲」特徵的數碼寶貝卡",
                "选择要从进化源登场的此Lv.数值、特征中包含“水栖”的数码宝贝卡牌",
        ),
        PLACE_OTHER_GATE: PromptRef (
            "Place 1 of your other Digimon as this Digimon's bottom digivolution card to return 1 opponent Digimon to the deck bottom and unsuspend this Digimon?",
                "自分の他のデジモン1体をこのデジモンの進化元の下に置き、相手のデジモン1体をデッキの下に戻してこのデジモンをアクティブにする？",
                "將 1 隻我方其他數碼寶貝置於此數碼寶貝的進化元最下面，使 1 隻對方數碼寶貝放回卡組下面並使此數碼寶貝置為活動狀態？",
                "将 1 只我方其他数码宝贝置于此数码宝贝的进化源最下方，使 1 只对方数码宝贝放回卡组最下方并使此数码宝贝转换为活跃状态？",
        ),
        PLACE_OTHER_PICK: PromptRef (
            "Choose 1 of your other Digimon to place as this Digimon's bottom digivolution card",
                "このデジモンの進化元の下に置く自分の他のデジモンを1体選ぶ",
                "選擇要置於此數碼寶貝的進化元最下面的 1 隻我方其他數碼寶貝",
                "选择要置于此数码宝贝的进化源最下方的 1 只我方其他数码宝贝",
        ),
        RETURN_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to return to the bottom of the deck",
                "デッキの下に戻す相手のデジモンを1体選ぶ",
                "選擇要放回卡組下面的 1 隻對方數碼寶貝",
                "选择要放回卡组最下方的 1 只对方数码宝贝",
        ),
    }
    bt22_029("BT22-029") {
        BLOCKER_PICK: PromptRef (
            "Choose 1 of your [Puppet] Digimon to gain ＜Blocker＞ until your opponent's turn ends",
                "相手のターン終了まで≪ブロッカー≫を得る、特徴に[パペット型]を持つ自分のデジモンを1体選ぶ",
                "選擇我方 1 隻擁有「玩偶型」特徵的數碼寶貝獲得《格擋》（在對方回合結束前）",
                "选择我方 1 只拥有“玩偶型”特征的数码宝贝获得《阻挡者》效果（直到对方的回合结束为止）",
        ),
        DEBUFF_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to get -2000 DP for the turn",
                "このターンの間、DPを-2000する相手のデジモンを1体選ぶ",
                "選擇對方 1 隻數碼寶貝，這個回合 DP值-2000",
                "选择对方 1 只数码宝贝，本回合 DP-2000",
        ),
    }
    bt22_030("BT22-030") {
        PLAY_GATE: PromptRef (
            "Play 1 [Torajiro Asuka] from your hand without paying the cost?",
                "自分の手札から[飛鳥虎次郎]を1枚コストを支払わず登場させる？",
                "從我方手牌中，1 張「飛鳥虎次郎」不需耗費消耗值即可登場？",
                "从我方的手牌中，不支付费用登场 1 张「飞鸟虎次郎」？",
        ),
        DEBUFF_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to get -2000 DP for the turn",
                "このターンの間、DPを-2000する相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝，在這個回合結束前，DP值-2000",
                "选择 1 只对方数码宝贝，直到本回合结束为止，DP-2000",
        ),
    }
    bt22_031("BT22-031") {
        SEC_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to give ＜Security A. -2＞ until their turn ends",
                "相手のターン終了まで≪Sアタック-2≫を与える相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝，給予《S攻擊-2》（直到對方回合結束）",
                "选择 1 只对方数码宝贝，给予《安防攻击-2》（直到对方的回合结束）",
        ),
        DIGI_PICK: PromptRef (
            "Choose a [PlatinumNumemon] card in your hand to digivolve into for a digivolution cost of 4, ignoring digivolution requirements",
                "進化条件を無視して進化コスト4で進化する、手札の[プラチナヌメモン]を1枚選ぶ",
                "選擇要無視進化條件、耗費進化消耗值4進化成的手牌中「白金鼻涕獸」",
                "选择要无视进化条件、支付进化费用4进化成的手牌中“白金鼻涕兽”",
        ),
    }
    bt22_032("BT22-032") {
        PLAY_GATE: PromptRef (
            "Play 1 level 3 Digimon card with the [Puppet] trait from your hand without paying the cost?",
                "自分の手札から、特徴に「パペット型」を持つLv.3のデジモンカード1枚をコストを支払わずに登場させる？",
                "從我方手牌中，不需耗費消耗值登場 1 張擁有「玩偶型」特徵 Lv.3 的數碼寶貝卡？",
                "从我方手牌中，不支付费用登场 1 张拥有“玩偶型”特征的Lv.3数码宝贝卡牌？",
        ),
        DEBUFF_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to get -2000 DP for the turn",
                "このターンの間、DPを-2000する相手のデジモンを1体選ぶ",
                "選擇對方 1 隻數碼寶貝，這個回合 DP值-2000",
                "选择对方 1 只数码宝贝，本回合 DP-2000",
        ),
    }
    bt22_033("BT22-033") {
        DEBUFF_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to get -4000 DP for the turn",
                "ターン終了まで、DPを-4000する相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝，在這個回合結束前，DP值-4000",
                "选择 1 只对方数码宝贝，直到本回合结束为止，DP-4000",
        ),
        LINKED_PLAY_GATE: PromptRef (
            "This Digimon got linked — play 1 level 3 Digimon card with the [Appmon] trait from your hand without paying the cost?",
                "このデジモンがリンクした——自分の手札から、特徴に[アプモン]を持つLv.3のデジモンカードを1枚コストを支払わず登場させる？",
                "此數碼寶貝連線時，從我方手牌中，1 張擁有「APP獸」特徵Lv.3的數碼寶貝卡不需耗費消耗值即可登場？",
                "此数码宝贝进行链接时，从我方的手牌中不支付费用登场 1 张拥有「应用兽」特征的Lv.3数码宝贝卡牌？",
        ),
        LINK_ATTACK_GATE: PromptRef (
            "[Link Effect] When attacking — play 1 level 3 Digimon card with the [Appmon] trait from your hand without paying the cost?",
                "[リンク中効果]【アタック時】自分の手札から、特徴に[アプモン]を持つLv.3のデジモンカードを1枚コストを支払わず登場させる？",
                "連線中的【攻擊時】效果：從我方手牌中，1 張擁有「APP獸」特徵Lv.3的數碼寶貝卡不需耗費消耗值即可登場？",
                "链接中的【攻击时】效果：从我方的手牌中不支付费用登场 1 张拥有「应用兽」特征的Lv.3数码宝贝卡牌？",
        ),
    }
    bt22_034("BT22-034") {
        DEBUFF_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to reduce its DP until their turn ends",
                "相手のターン終了までDPをマイナスする相手のデジモンを1体選ぶ",
                "選擇1隻對方數碼寶貝，在對方回合結束前使其DP值減少",
                "选择1只对方数码宝贝，直到对方的回合结束为止使其DP减少",
        ),
        UPGRADE_GATE: PromptRef (
            "Trash your top security card to make it -6000 DP instead of -3000 DP?",
                "自分のセキュリティを上から1枚破棄して、DP-3000の代わりにDP-6000にする？",
                "從我方安全區最上面廢除1張卡片，將在對方回合結束前DP值-3000替換成DP值-6000？",
                "丢弃我方安防区最上方的1张卡牌，将直到对方的回合结束为止DP-3000改为DP-6000？",
        ),
        PLAY_SELF_GATE: PromptRef (
            "An effect trashed this card from your security stack — play it without paying the cost?",
                "効果でセキュリティから破棄されたこのカードを、コストを支払わず登場させる？",
                "此卡片因效果從安全區被廢除，不需耗費消耗值登場此卡片？",
                "此卡牌因效果从安防区被丢弃，不支付费用登场此卡牌？",
        ),
        INHERITED_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to get -2000 DP for the turn",
                "ターン終了まで、DP-2000する相手のデジモンを1体選ぶ",
                "選擇1隻對方數碼寶貝，這個回合DP值-2000",
                "选择1只对方数码宝贝，本回合DP-2000",
        ),
    }
    bt22_035("BT22-035") {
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
        PLAY_APPMON_GATE: PromptRef (
            "This Digimon got linked — play 1 play cost 4 or lower card with the [Appmon] trait from your hand without paying the cost?",
                "このデジモンがリンクしたので、自分の手札から特徴に「アプモン」を持つ登場コスト4以下のカード1枚をコストを支払わずに登場させる？",
                "此數碼寶貝連線時，從我方手牌中，不需耗費消耗值登場 1 張擁有「APP獸」特徵且登場消耗值 4 以下的卡片？",
                "此数码宝贝进行链接时，从我方手牌中，不支付费用登场 1 张拥有“应用兽”特征且登场费用不高于 4 的卡牌？",
        ),
        LINK_DEBUFF_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to get -4000 DP for the turn for each of your Digimon with the [Appmon] trait",
                "ターン終了まで、特徴に「アプモン」を持つ自分のデジモン1体ごとにDP-4000する相手のデジモン1体を選ぶ",
                "選擇對方 1 隻數碼寶貝，這個回合我方每有 1 隻擁有「APP獸」特徵的數碼寶貝，該數碼寶貝 DP值-4000",
                "选择对方 1 只数码宝贝，本回合我方每有 1 只拥有“应用兽”特征的数码宝贝，该数码宝贝 DP-4000",
        ),
    }
    bt22_036("BT22-036") {
        HAND_MAIN_GATE: PromptRef (
            "Place 1 [ShoeShoemon] from your trash as 1 of your [Shoemon]'s bottom digivolution card to digivolve it into this card for a digivolution cost of 3, ignoring digivolution requirements?",
                "自分のトラッシュから、「シューシューモン」1枚を自分の「シューモン」の進化元の下に置いて、そのデジモンをこのカードに進化条件を無視して進化コスト3で進化させる？",
                "從我方廢卡區中，將1張「溜溜鞋獸」放置在我方「鞋子獸」的進化元下面，使該數碼寶貝無視進化條件耗費進化消耗值3進化成這張卡片？",
                "从我方的废弃区中，将1张“靴靴兽”置于我方“鞋鞋兽”的进化源最下方，并将该数码宝贝无视进化条件支付3费用进化成此卡牌？",
        ),
        HOST_PICK: PromptRef (
            "Choose 1 of your [Shoemon]s to place 1 [ShoeShoemon] from your trash as its bottom digivolution card and digivolve into this Chaperomon card",
                "自分のトラッシュの[シューシューモン]1枚を進化元の下に置いて、この[シャペロモン]に進化させる自分の[シューモン]を1体選ぶ",
                "選擇要將我方廢卡區的 1 張[溜溜鞋獸]放置在其進化元下面，並進化成這張[紅頭巾獸]的我方[鞋子獸]",
                "选择要将我方废弃区的 1 张[靴靴兽]置于其进化源最下方，并进化成此[小红帽兽]卡牌的我方[鞋鞋兽]",
        ),
        LEAVE_GATE: PromptRef (
            "Delete 1 of your Tokens or 1 of your other Digimon with the [Puppet] trait so this Digimon doesn't leave the battle area?",
                "自分のトークンか特徴に[パペット型]を持つ他の自分のデジモンを1体消滅させ、このデジモンがバトルエリアを離れないようにする？",
                "消滅我方的指示物或我方 1 隻其他擁有「玩偶型」特徵的數碼寶貝，使此數碼寶貝不離開戰鬥區？",
                "消灭我方的 1 张替代卡或我方另 1 只拥有「玩偶型」特征的数码宝贝，使此数码宝贝不会离开战斗区？",
        ),
        LEAVE_PICK: PromptRef (
            "Choose 1 of your Tokens or 1 of your other Digimon with the [Puppet] trait to delete",
                "消滅させる自分のトークンか特徴に[パペット型]を持つ他の自分のデジモンを1体選ぶ",
                "選擇要消滅的我方指示物或我方 1 隻其他擁有「玩偶型」特徵的數碼寶貝",
                "选择要消灭的我方 1 张替代卡或我方另 1 只拥有「玩偶型」特征的数码宝贝",
        ),
    }
    bt22_037("BT22-037") {
        SECURITY_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to get -8000 DP for the turn",
                "ターン終了まで、DP-8000する相手のデジモンを1体選ぶ",
                "選擇1隻對方數碼寶貝，這個回合DP值-8000",
                "选择1只对方数码宝贝，本回合DP-8000",
        ),
        DIGIVOLVE_GATE: PromptRef (
            "Trash your top security card to let this Digimon digivolve into a Digimon card with [Kentaurosmon] or [Mitamamon] in its name or the [CS] trait in your hand, with the digivolution cost reduced by 2?",
                "自分のセキュリティを上から1枚破棄して、このデジモンを手札の名称に[スレイプモン]/[ミタマモン]を含むか特徴に[CS]を持つデジモンカードに支払う進化コスト-2で進化させることができる？",
                "從我方安全區最上面廢除1張卡片，此數碼寶貝可耗費進化消耗值-2進化成手牌中名稱包含「八腳馬獸」/「御魂獸」或擁有「CS」特徵的數碼寶貝卡？",
                "丢弃我方安防区最上方的1张卡牌，并可以将此数码宝贝以需支付的进化费用-2进化成手牌中名称中包含“斯雷普兽”/“御魂兽”或拥有“CS”特征的数码宝贝卡牌？",
        ),
        DIGIVOLVE_TARGET: PromptRef (
            "Choose the card in your hand to digivolve into (cost reduced by 2)",
                "進化先となる手札のカードを選ぶ（支払う進化コスト-2）",
                "選擇要進化成的手牌卡片（耗費進化消耗值-2）",
                "选择要进化成的手牌卡牌（需支付的进化费用-2）",
        ),
        INHERITED_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to get -4000 DP for the turn",
                "ターン終了まで、DP-4000する相手のデジモンを1体選ぶ",
                "選擇1隻對方數碼寶貝，這個回合DP值-4000",
                "选择1只对方数码宝贝，本回合DP-4000",
        ),
    }
    bt22_038("BT22-038") {
        TRASH_GATE: PromptRef (
            "Trash this Digimon's bottom face-down digivolution card to prevent 1 of your opponent's Digimon from activating [When Digivolving] effects and give it -4000 DP until your opponent's turn ends?",
                "このデジモンの裏向きの進化元を下から1枚破棄することで、相手のターン終了まで、相手のデジモン1体の【進化時】効果を発揮させず、DP-4000する？",
                "從下面廢除此數碼寶貝背面朝上的進化元卡 1 張，在對方回合結束前，使對方 1 隻數碼寶貝不會發揮【進化時】效果、DP值-4000？",
                "丢弃此数码宝贝最下方的 1 张正面朝下的进化源，直到对方的回合结束为止，使对方 1 只数码宝贝不发动【进化时】效果，且其 DP-4000？",
        ),
        DEBUFF_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon that can't activate [When Digivolving] effects and gets -4000 DP until your opponent's turn ends",
                "相手のターン終了まで、【進化時】効果を発揮せずDP-4000する相手のデジモン1体を選ぶ",
                "選擇對方 1 隻數碼寶貝，在對方回合結束前，不會發揮【進化時】效果、DP值-4000",
                "选择对方 1 只数码宝贝，直到对方的回合结束为止，不发动【进化时】效果，且其 DP-4000",
        ),
        INH_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to give -4000 DP for the turn",
                "ターン終了までDP-4000する相手のデジモン1体を選ぶ",
                "選擇對方 1 隻數碼寶貝，這個回合 DP值-4000",
                "选择对方 1 只数码宝贝，本回合 DP-4000",
        ),
    }
    bt22_039("BT22-039") {
        PLAY_GATE: PromptRef (
            "Play 1 level 4 or lower Digimon card with the [Appmon] trait from your hand without paying the cost?",
                "自分の手札から、特徴に[アプモン]を持つLv.4以下のデジモンカードを1枚コストを支払わず登場させる？",
                "從我方手牌中，1 張擁有「APP獸」特徵Lv.4以下的數碼寶貝卡不需耗費消耗值即可登場？",
                "从我方的手牌中，不支付费用登场 1 张拥有「应用兽」特征且等级不高于Lv.4的数码宝贝卡牌？",
        ),
        LINK_GATE: PromptRef (
            "Link 1 Digimon card with the [Appmon] trait from this Digimon's digivolution cards to 1 of your Digimon without paying the cost?",
                "このデジモンの進化元から、特徴に[アプモン]を持つデジモンカード1枚を自分のデジモン1体にコストを支払わずリンクする？",
                "從此數碼寶貝的進化元中，1 張擁有「APP獸」特徵的數碼寶貝卡不需耗費消耗值即可與我方 1 隻數碼寶貝連線？",
                "从此数码宝贝的进化源中，不支付费用将 1 张拥有「应用兽」特征的数码宝贝卡牌与我方 1 只数码宝贝链接？",
        ),
        LINK_PICK: PromptRef (
            "Choose 1 Digimon card with the [Appmon] trait in this Digimon's digivolution cards to link without paying the cost",
                "このデジモンの進化元から、コストを支払わずリンクする特徴に[アプモン]を持つデジモンカードを1枚選ぶ",
                "從此數碼寶貝的進化元中，選擇要不需耗費消耗值連線的 1 張擁有「APP獸」特徵的數碼寶貝卡",
                "从此数码宝贝的进化源中，选择要不支付费用链接的 1 张拥有「应用兽」特征的数码宝贝卡牌",
        ),
    }
    bt22_040("BT22-040") {
        PLAY_FAMILIAR_GATE: PromptRef (
            "Play 1 [Familiar] Token?",
                "[使い魔]トークンを1体登場させる？",
                "登場 1 隻「使役魔」指示物？",
                "登场 1 只“使魔”的替代卡？",
        ),
    }
    bt22_041("BT22-041") {
        PLACE_GATE: PromptRef (
            "Place 1 yellow card from your hand as your top security card?",
                "自分の手札から、黄のカード1枚を自分のセキュリティの上に置く？",
                "從我方手牌中，將 1 張黃色卡片放置在我方安全區上面？",
                "从我方手牌中，将 1 张黄色卡牌置于我方安防区最上方？",
        ),
        PLACE_PICK: PromptRef (
            "Choose 1 yellow card from your hand to place as your top security card",
                "自分の手札から、自分のセキュリティの上に置く黄のカード1枚を選ぶ",
                "從我方手牌中，選擇要放置在我方安全區上面的 1 張黃色卡片",
                "从我方手牌中，选择要置于我方安防区最上方的 1 张黄色卡牌",
        ),
        UNSUSPEND_GATE: PromptRef (
            "Trash your top security card to unsuspend this Digimon?",
                "自分のセキュリティを上から1枚破棄することで、このデジモンをアクティブにする？",
                "從我方安全區最上面廢除 1 張卡片，將此數碼寶貝置為活動狀態？",
                "丢弃我方安防区最上方的 1 张卡牌，并将此数码宝贝转换为活跃状态？",
        ),
    }
    bt22_042("BT22-042") {
        PLAY_PICK: PromptRef (
            "Choose 1 level 4 or lower Digimon card with the [Puppet] trait in your hand to play without paying the cost",
                "自分の手札から、コストを支払わず登場させる特徴に[パペット型]を持つLv.4以下のデジモンカードを1枚選ぶ",
                "從我方手牌中，選擇要不需耗費消耗值登場的 1 張擁有「玩偶型」特徵Lv.4以下的數碼寶貝卡",
                "从我方的手牌中，选择要不支付费用登场的 1 张拥有「玩偶型」特征且等级不高于Lv.4的数码宝贝卡牌",
        ),
        DEBUFF_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to get -3000 DP until their turn ends per your Digimon",
                "相手のターン終了まで、自分のデジモン1体ごとにDPを-3000する相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝，在對方回合結束前，我方每有1隻數碼寶貝，所選數碼寶貝的DP值-3000",
                "选择 1 只对方数码宝贝，直到对方的回合结束为止，我方场上每存在1只数码宝贝，所选数码宝贝的DP-3000",
        ),
        REACTIVATE_GATE: PromptRef (
            "One of your other Digimon was deleted — activate 1 of this Digimon's [When Digivolving] effects?",
                "自分の他のデジモンが消滅した——このデジモンの[進化時]効果を1つ発揮する？",
                "我方其他數碼寶貝消滅時，發揮此數碼寶貝 1 項【進化時】效果？",
                "我方的其它数码宝贝被消灭时，发动此数码宝贝的 1 个【进化时】效果？",
        ),
    }
    bt22_043("BT22-043") {
        PLAY_TAMER_GATE: PromptRef (
            "Play 1 Tamer card with the [CS] trait from your hand without paying the cost?",
                "手札の特徴に[CS]を持つテイマーカードを1枚、コストを支払わず登場させる？",
                "不需耗費消耗值，登場 1 張手牌中擁有「CS」特徵的馴獸師卡？",
                "不支付费用，登场 1 张手牌中拥有“CS”特征的驯兽师卡牌？",
        ),
        PLAY_TAMER_PICK: PromptRef (
            "Choose the Tamer card with the [CS] trait in your hand to play without paying the cost",
                "コストを支払わず登場させる手札の特徴に[CS]を持つテイマーカードを1枚選ぶ",
                "選擇要不需耗費消耗值登場的手牌中擁有「CS」特徵的馴獸師卡",
                "选择要不支付费用登场的手牌中拥有“CS”特征的驯兽师卡牌",
        ),
    }
    bt22_045("BT22-045") {
        PLACE_GATE: PromptRef (
            "Place 1 Digimon card with [Gammamon] in its name from your hand as this Digimon's bottom digivolution card so it gains ＜Blocker＞ and +3000 DP until the end of your opponent's turn?",
                "自分の手札から名称に[ガンマモン]を含むデジモンカードを1枚このデジモンの進化元の下に置き、相手のターン終了まで、このデジモンが≪ブロッカー≫を得てDP+3000する？",
                "從我方手牌中，將 1 張名稱包含「伽馬獸」的數碼寶貝卡放置在此數碼寶貝的進化元下面，在對方回合結束前，此數碼寶貝獲得《格擋》，DP值+3000？",
                "从我方的手牌中，将 1 张名称中包含「伽马兽」的数码宝贝卡牌置于此数码宝贝的进化源最下方，直到对方的回合结束为止，此数码宝贝获得《阻挡者》效果，且DP+3000？",
        ),
        PLACE_PICK: PromptRef (
            "Choose 1 Digimon card with [Gammamon] in its name in your hand to place as this Digimon's bottom digivolution card",
                "このデジモンの進化元の下に置く、名称に[ガンマモン]を含む自分の手札のデジモンカードを1枚選ぶ",
                "從我方手牌中，選擇要放置在此數碼寶貝進化元下面的 1 張名稱包含「伽馬獸」的數碼寶貝卡",
                "从我方的手牌中，选择要置于此数码宝贝进化源最下方的 1 张名称中包含「伽马兽」的数码宝贝卡牌",
        ),
    }
    bt22_046("BT22-046") {
        PLAY_TAMER_GATE: PromptRef (
            "Play 1 Tamer card with the [CS] trait from your hand without paying the cost?",
                "手札から特徴に[CS]を持つテイマーカードを1枚コストを支払わず登場させる？",
                "從手牌不需耗費消耗值登場 1 張擁有「CS」特徵的馴獸師卡？",
                "从手牌不支付费用登场 1 张拥有“CS”特征的驯兽师卡牌？",
        ),
    }
    bt22_047("BT22-047") {
        SUSPEND_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to suspend",
                "レストさせる相手のデジモン1体を選ぶ",
                "選擇要使其休息的對方數碼寶貝 1 隻",
                "选择要转换为休息状态的对方数码宝贝 1 只",
        ),
        LOCK_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon that can't unsuspend until their turn ends",
                "相手のターン終了までアクティブにできない相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝，直到對方回合結束無法為活動狀態",
                "选择 1 只对方数码宝贝，直到对方的回合结束无法转换为活跃状态",
        ),
    }
    bt22_048("BT22-048") {
        BUFF_PICK: PromptRef (
            "Choose 1 of your Digimon to get +3000 DP for the turn",
                "ターン終了まで、DPを+3000する自分のデジモンを1体選ぶ",
                "選擇 1 隻我方數碼寶貝，在這個回合結束前，DP值+3000",
                "选择 1 只我方数码宝贝，直到本回合结束为止，DP+3000",
        ),
    }
    bt22_049("BT22-049") {
        PLACE_GATE: PromptRef (
            "Place 3 Digimon cards with the [Ver.2] trait from your trash face down as this Digimon's bottom digivolution cards, then optionally digivolve this Digimon into a Digimon card with the [Ver.2] trait in your hand or trash?",
                "自分のトラッシュから特徴に[Ver.2]を持つデジモンカード3枚を裏向きでこのデジモンの進化元の下に置き、このデジモンを手札かトラッシュの特徴に[Ver.2]を持つデジモンカードに進化させることができる？",
                "從我方廢卡區將3張擁有「Ver.2」特徵的數碼寶貝卡背面朝上置於此數碼寶貝的進化元最下面，然後此數碼寶貝可進化成手牌或廢卡區中擁有「Ver.2」特徵的數碼寶貝卡？",
                "从我方废弃区将3张拥有“Ver.2”特征的数码宝贝卡牌正面朝下置于此数码宝贝的进化源最下方，然后可以将此数码宝贝进化成手牌或废弃区中拥有“Ver.2”特征的数码宝贝卡牌？",
        ),
        TARGET_PICK: PromptRef (
            "Choose the Digimon card with the [Ver.2] trait in your hand or trash to digivolve into",
                "進化する手札かトラッシュの特徴に[Ver.2]を持つデジモンカードを選ぶ",
                "選擇要進化的手牌或廢卡區中擁有「Ver.2」特徵的數碼寶貝卡",
                "选择要进化的手牌或废弃区中拥有“Ver.2”特征的数码宝贝卡牌",
        ),
        FACEDOWN_PICK: PromptRef (
            "Choose 3 Digimon cards with the [Ver.2] trait from your trash to place face down",
                "裏向きで置くトラッシュの特徴に[Ver.2]を持つデジモンカードを3枚選ぶ",
                "選擇 3 張要背面朝上放置的我方廢卡區中擁有「Ver.2」特徵的數碼寶貝卡",
                "选择 3 张要正面朝下放置的我方废弃区中拥有“Ver.2”特征的数码宝贝卡牌",
        ),
    }
    bt22_050("BT22-050") {
        SUSPEND_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to suspend",
                "レストさせる相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝休息",
                "选择 1 只对方数码宝贝转换为休息状态",
        ),
    }
    bt22_051("BT22-051") {
        SUSPEND_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to suspend",
                "レストさせる相手のデジモンを1体選ぶ",
                "選擇要使其休息的 1 隻對方數碼寶貝",
                "选择要转换为休息状态的 1 只对方数码宝贝",
        ),
        RETURN_PICK: PromptRef (
            "Choose 1 of your opponent's lowest-DP suspended Digimon to return to the hand",
                "手札に戻す、DPがもっとも低い相手のレスト状態のデジモンを1体選ぶ",
                "從對方休息狀態的數碼寶貝中，選擇 1 隻DP值最低的放回手牌",
                "从对方处于休息状态的数码宝贝中，选择 1 只DP最低的放回到其手牌中",
        ),
    }
    bt22_053("BT22-053") {
        GROUP_ARATA: HeadingRef (
            "[Arata Sanada]", "「真田アラタ」", "「真田新」", "“真田新”",
        ),
        GROUP_UNID_CS: HeadingRef (
            "card with the [Unidentified] or [CS] trait",
                "特徴に「種族不明」/「CS」を持つカード",
                "擁有「種族不明」/「CS」特徵的卡片",
                "拥有“种族不明”/“CS”特征的卡牌",
        ),
        REVEAL_ARATA: PromptRef (
            "Choose 1 revealed [Arata Sanada] card to add to the hand",
                "オープンしたカードから、[真田アラタ]を1枚手札に加える",
                "從翻開的卡片中選擇 1 張「真田新」加入手牌",
                "从翻开的卡牌中选择 1 张“真田新”加入手牌",
        ),
        REVEAL_TRAIT: PromptRef (
            "Choose 1 revealed card with the [Unidentified] or [CS] trait to add to the hand",
                "オープンしたカードから、[種族不明]か[CS]特徴のカードを1枚手札に加える",
                "從翻開的卡片中選擇 1 張擁有「種族不明」或「CS」特徵的卡片加入手牌",
                "从翻开的卡牌中选择 1 张拥有“种族不明”或“CS”特征的卡牌加入手牌",
        ),
        SURVIVE_GATE: PromptRef (
            "Delete 1 of your other [Diaboromon] so this Digimon doesn't leave the battle area?",
                "自分の他の[ディアボロモン]を1体消滅させ、このデジモンを離れないようにする？",
                "消滅我方 1 隻其他的「超惡魔獸」，使此數碼寶貝不離開戰鬥區？",
                "消灭我方另 1 只“超恶魔兽”，使此数码宝贝不离开战斗区？",
        ),
        SURVIVE_PICK: PromptRef (
            "Choose 1 of your other [Diaboromon] to delete",
                "消滅させる自分の他の[ディアボロモン]を1体選ぶ",
                "選擇要消滅的我方 1 隻其他的「超惡魔獸」",
                "选择要消灭的我方另 1 只“超恶魔兽”",
        ),
    }
    bt22_054("BT22-054") {
        DP_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to give -3000 DP for the turn",
                "ターン終了まで、DPを-3000する相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝，在這個回合結束前，DP值-3000",
                "选择 1 只对方数码宝贝，直到本回合结束为止，DP-3000",
        ),
    }
    bt22_055("BT22-055") {
        TRASH_GATE: PromptRef (
            "Trash 1 Digimon card with the [Appmon] trait from your hand to draw 2 cards?",
                "手札の特徴に[アプモン]を持つデジモンカードを1枚破棄してカードを2枚引く？",
                "廢除手牌 1 張擁有「APP獸」特徵的數碼寶貝卡以抽 2 張卡？",
                "丢弃手牌 1 张拥有“应用兽”特征的数码宝贝卡牌以抽 2 张卡？",
        ),
        TRASH_PICK: PromptRef (
            "Choose an [Appmon]-trait Digimon card in your hand to trash",
                "破棄する、手札の特徴に[アプモン]を持つデジモンカードを1枚選ぶ",
                "選擇要廢除的、手牌中擁有「APP獸」特徵的數碼寶貝卡",
                "选择要丢弃的、手牌中拥有“应用兽”特征的数码宝贝卡牌",
        ),
    }
    bt22_056("BT22-056") {
        DP_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to give -3000 DP for the turn",
                "このターンの間、DP-3000する相手のデジモンを1体選ぶ",
                "選擇對方 1 隻數碼寶貝，這個回合 DP值-3000",
                "选择对方 1 只数码宝贝，本回合 DP-3000",
        ),
        DEDIG_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to ＜De-Digivolve 1＞",
                "≪退化1≫する相手のデジモン1体を選ぶ",
                "選擇 1 隻對方數碼寶貝《退化1》",
                "选择 1 只对方数码宝贝《退化1》",
        ),
    }
    bt22_057("BT22-057") {
        PLAY_GATE: PromptRef (
            "Play 1 [Arata Sanada] from your hand without paying the cost?",
                "自分の手札から[真田アラタ]を1枚コストを支払わず登場させる？",
                "從我方手牌中，1 張「真田新」不需耗費消耗值即可登場？",
                "从我方的手牌中，不支付费用登场 1 张「真田新」？",
        ),
        SURVIVE_GATE: PromptRef (
            "Delete 1 of your other [Diaboromon] so this Digimon doesn't leave the battle area?",
                "自分の他の[ディアボロモン]を1体消滅させ、このデジモンを離れないようにする？",
                "消滅我方 1 隻其他的「超惡魔獸」，使此數碼寶貝不離開戰鬥區？",
                "消灭我方的另 1 只「超恶魔兽」，使此数码宝贝不会离开战斗区？",
        ),
        SURVIVE_PICK: PromptRef (
            "Choose 1 of your other [Diaboromon] to delete",
                "消滅させる自分の他の[ディアボロモン]を1体選ぶ",
                "選擇要消滅的、你的其他「超惡魔獸」1 隻",
                "选择要消灭的、你的其他「超恶魔兽」1 只",
        ),
    }
    bt22_058("BT22-058") {
        PROTECT_PICK: PromptRef (
            "Choose 1 of your Digimon your opponent's effects can't return to hand or deck until their turn ends",
                "相手のターン終了まで、相手の効果で手札やデッキに戻らなくなる自分のデジモンを1体選ぶ",
                "選擇 1 隻我方數碼寶貝，直到對方回合結束不會被對方的效果放回手牌或卡組",
                "选择 1 只我方数码宝贝，直到对方的回合结束不会被对方效果放回手牌或卡组",
        ),
        DEDIG_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to ＜De-Digivolve 1＞",
                "≪退化1≫する相手のデジモン1体を選ぶ",
                "選擇 1 隻對方數碼寶貝《退化1》",
                "选择 1 只对方数码宝贝《退化1》",
        ),
    }
    bt22_059("BT22-059") {
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with a play cost of 5 or less to delete",
                "消滅させる登場コスト5以下の相手のデジモン1体を選ぶ",
                "選擇要消滅的對方 1 隻登場消耗值 5 以下的數碼寶貝",
                "选择要消灭的对方 1 只登场费用不高于 5 的数码宝贝",
        ),
        PLAY_DIABOROMON_GATE: PromptRef (
            "Play 1 [Diaboromon] Token without paying the cost?",
                "コストを支払わず[ディアボロモン]トークンを1体登場させる？",
                "不需耗費消耗值登場 1 隻「超惡魔獸」的指示物？",
                "不支付费用，登场 1 只「超恶魔兽」替代卡？",
        ),
    }
    bt22_060("BT22-060") {
        FORCE_GATE: PromptRef (
            "Choose 1 of your opponent's Digimon and make your opponent attack with it?",
                "相手のデジモンを1体選び、相手にそのデジモンでアタックさせる？",
                "選擇 1 隻對方數碼寶貝並使對方以其攻擊？",
                "选择 1 只对方数码宝贝并使对方以其攻击？",
        ),
        FORCE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon for your opponent to attack with",
                "相手がアタックする相手のデジモンを1体選ぶ",
                "選擇對方要以其攻擊的 1 隻對方數碼寶貝",
                "选择对方要以其攻击的 1 只对方数码宝贝",
        ),
    }
