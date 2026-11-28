    bt19_013("BT19-013") {
        SAVE_PICK: PromptRef (
            "Choose up to 3 Digimon cards with the [Xros Heart] trait from this Digimon's digivolution cards to place under 1 of your Tamers",
                "自分のテイマー1体の下に置く、このデジモンの進化元の特徴に[クロスハート]を持つデジモンカードを3枚まで選ぶ",
                "從此數碼寶貝的進化元選擇至多3張擁有「Xros Heart」特徵的數碼寶貝卡，置於我方1隻馴獸師下面",
                "从此数码宝贝的进化源选择最多3张拥有“Xros Heart”特征的数码宝贝卡牌，置于我方1张驯兽师下方",
        ),
        SAVE_TAMER: PromptRef (
            "Choose 1 of your Tamers to place the saved cards under",
                "保存するカードを下に置く自分のテイマーを1体選ぶ",
                "選擇 1 隻我方馴獸師，將儲存的卡片放置在其下面",
                "选择1张我方驯兽师，将保存的卡牌置于其下方",
        ),
        PLAY_GATE: PromptRef (
            "Play 1 Digimon card with the [Xros Heart] trait and a play cost of 4 or less from under your Tamers without paying the cost?",
                "自分のテイマーの下から特徴に[クロスハート]を持つ登場コスト4以下のデジモンカードを1枚、コストを支払わず登場させる？",
                "從我方馴獸師下面不需耗費消耗值登場1張擁有「Xros Heart」特徵且登場消耗值4以下的數碼寶貝卡？",
                "从我方驯兽师下方不支付费用登场1张拥有“Xros Heart”特征且登场费用不高于4的数码宝贝卡牌？",
        ),
        PLAY_PICK: PromptRef (
            "Choose the Digimon card with the [Xros Heart] trait (under one of your Tamers) to play without paying the cost",
                "コストを支払わず登場させる特徴に[クロスハート]を持つデジモンカード（自分のテイマーの下）を1枚選ぶ",
                "選擇要不需耗費消耗值登場的擁有「Xros Heart」特徵的數碼寶貝卡（我方馴獸師下面）",
                "选择要不支付费用登场的拥有“Xros Heart”特征的数码宝贝卡牌（我方驯兽师下方）",
        ),
    }
    bt19_014("BT19-014") {
        MAT_SAVE_GATE: PromptRef (
            "＜Material Save 4＞: this Digimon would be deleted — place the DigiXros requirement cards among its digivolution cards under 1 of your Tamers?",
                "≪マテリアルセーブ4≫：このデジモンが消滅するとき、このデジモンのデジクロス条件にある進化元のカードを自分のテイマー1体の下に置く？",
                "《儲存資料4》：此數碼寶貝將消滅時，要將在此數碼寶貝的數碼合體條件中的進化元卡放置在我方 1 隻馴獸師下面嗎？",
                "《素材保存4》：当此数码宝贝将要被消灭时，要将此数码宝贝的数码合体条件中的进化源卡牌置于我方 1 张驯兽师的下方吗？",
        ),
        MAT_SAVE_PROMPT: PromptRef (
            "＜Material Save 4＞: choose the DigiXros requirement cards among this Digimon's digivolution cards to place under 1 of your Tamers",
                "≪マテリアルセーブ4≫：自分のテイマー1体の下に置く、このデジモンのデジクロス条件にある進化元のカードを選ぶ",
                "《儲存資料4》：選擇此數碼寶貝數碼合體條件中的進化元卡，放置在我方 1 隻馴獸師下面",
                "《素材保存4》：选择此数码宝贝数码合体条件中的进化源卡牌，置于我方 1 张驯兽师的下方",
        ),
        PLAY_PICK: PromptRef (
            "Choose 1 [ShootingStarmon] from under your Tamers to play without paying the cost",
                "自分のテイマーの下から、コストを支払わずに登場させる「シューティングスターモン」1枚を選ぶ",
                "選擇我方馴獸師下面要不需耗費消耗值登場的 1 張「流星獸」",
                "选择我方驯兽师下方要不支付费用登场的 1 张“流星兽”",
        ),
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with DP equal to or less than this Digimon's DP to delete",
                "消滅させる、このデジモン以下のDPを持つ相手のデジモンを1体選ぶ",
                "選擇要消滅的對方 1 隻 DP值低於等於此數碼寶貝 DP值的數碼寶貝",
                "选择要消灭的对方 1 只 DP不高于此数码宝贝 DP的数码宝贝",
        ),
    }
    bt19_015("BT19-015") {
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with 8000 DP or less to delete",
                "消滅させる相手のDP8000以下のデジモンを1体選ぶ",
                "選擇要消滅的對方 DP值8000以下的數碼寶貝 1 隻",
                "选择要消灭的对方 DP不高于8000的数码宝贝 1 只",
        ),
    }
    bt19_016("BT19-016") {
        PLACE_GATE: PromptRef (
            "Place 1 Digimon card with the [Blue Flare] trait from your hand under one of your Tamers to ＜Draw 1＞?",
                "手札の特徴に[ブルーフレア]を持つデジモンカードを1枚自分のテイマーの下に置いて、≪1ドロー≫する？",
                "從手牌將 1 張擁有「Blue Flare」特徵的數碼寶貝卡置於我方馴獸師下面，以《1抽》？",
                "从手牌将 1 张拥有“蓝色闪耀”特征的数码宝贝卡牌置于我方驯兽师下方，以《抽1张卡》？",
        ),
        PLACE_PICK: PromptRef (
            "Choose the Digimon card with the [Blue Flare] trait in your hand to place under a Tamer",
                "テイマーの下に置く手札の特徴に[ブルーフレア]を持つデジモンカードを1枚選ぶ",
                "選擇要置於馴獸師下面的手牌中擁有「Blue Flare」特徵的數碼寶貝卡",
                "选择要置于驯兽师下方的手牌中拥有“蓝色闪耀”特征的数码宝贝卡牌",
        ),
        TAMER_PICK: PromptRef (
            "Choose 1 of your Tamers to place the card under",
                "カードを下に置く自分のテイマーを1体選ぶ",
                "選擇要將卡片置於其下面的我方馴獸師",
                "选择要将卡牌置于其下方的我方驯兽师",
        ),
    }
    bt19_017("BT19-017") {
        GROUP_AQUA_OR_SEA_ANIMAL: HeadingRef (
            "card with [Aqua] or [Sea Animal] in any of its traits",
                "特徴に「水棲」を含むカード",
                "含有「水棲」特徵的卡片",
                "特征中包含“水栖”的卡牌",
        ),
        GROUP_LIBERATOR: HeadingRef (
            "card with the [LIBERATOR] trait",
                "特徴に「リベレイター」を持つカード",
                "擁有「界放者」特徵的卡片",
                "拥有“界放者”特征的卡牌",
        ),
        ADD_AQUA: PromptRef (
            "Choose 1 card with [Aqua] or [Sea Animal] in its traits to add to your hand",
                "手札に加える特徴に「水棲」を含むカードを1枚選ぶ",
                "選擇要加入手牌的 1 張含有「水棲」特徵的卡片",
                "选择要加入手牌的 1 张特征中包含“水栖”的卡牌",
        ),
        ADD_LIBERATOR: PromptRef (
            "Choose 1 card with the [LIBERATOR] trait to add to your hand",
                "手札に加える特徴に「リベレイター」を持つカードを1枚選ぶ",
                "選擇要加入手牌的 1 張擁有「界放者」特徵的卡片",
                "选择要加入手牌的 1 张拥有“界放者”特征的卡牌",
        ),
    }
    bt19_019("BT19-019") {
        PLAY_YAO_GATE: PromptRef (
            "Play 1 [Yao Qinglan] from your hand without paying the cost?",
                "手札から[姚青嵐]を1枚、コストを支払わずに登場させる？",
                "從手牌不需耗費消耗值登場 1 張「姚藍嵐」？",
                "从手牌不支付费用登场 1 张“姚青岚”？",
        ),
    }
    bt19_021("BT19-021") {
        BOUNCE_PICK: PromptRef (
            "Choose 1 of your opponent's level 3 Digimon to return to the hand",
                "手札に戻すLv.3の相手のデジモンを1体選ぶ",
                "選擇 1 隻對方 Lv.3數碼寶貝放回手牌",
                "选择 1 只对方 Lv.3数码宝贝放回到其手牌中",
        ),
    }
    bt19_022("BT19-022") {
        PLACE_CARD_PICK: PromptRef (
            "Choose the Digimon card with the [Blue Flare] trait in your trash to place under a Tamer",
                "テイマーの下に置く自分のトラッシュの特徴に[ブルーフレア]を持つデジモンカードを1枚選ぶ",
                "選擇要置於馴獸師下面的我方廢卡區中擁有「Blue Flare」特徵的數碼寶貝卡",
                "选择要置于驯兽师下方的我方废弃区中拥有“蓝色闪耀”特征的数码宝贝卡牌",
        ),
        PLACE_TAMER_PICK: PromptRef (
            "Choose 1 of your Tamers to place the Digimon card with the [Blue Flare] trait under",
                "特徴に[ブルーフレア]を持つデジモンカードを下に置く自分のテイマーを1体選ぶ",
                "選擇要將擁有「Blue Flare」特徵的數碼寶貝卡置於其下面的我方馴獸師",
                "选择要将拥有“蓝色闪耀”特征的数码宝贝卡牌置于其下方的我方驯兽师",
        ),
    }
    bt19_023("BT19-023") {
        IMMUNITY_PICK: PromptRef (
            "Choose 1 of your Digimon that can't be deleted in battle until the end of your opponent's turn",
                "相手のターン終了まで、バトルで消滅しなくなる自分のデジモンを1体選ぶ",
                "選擇我方 1 隻數碼寶貝，在對方回合結束前不會在對戰中消滅",
                "选择我方 1 只数码宝贝，直到对方的回合结束为止不会因战斗而被消灭",
        ),
    }
    bt19_024("BT19-024") {
        DECODE_GATE: PromptRef (
            "＜Decode (Blue Lv.4)＞: play 1 level 4 blue Digimon card from this Digimon's digivolution cards without paying the cost?",
                "≪デコード《青Lv.4》≫：このデジモンの進化元から青のLv.4のデジモンカードを1枚、コストを支払わずに登場させる？",
                "《解碼《藍Lv.4》》：從此數碼寶貝的進化元，將 1 張藍色 Lv.4數碼寶貝卡不需耗費消耗值登場？",
                "≪解码《蓝色Lv.4》≫：从此数码宝贝的进化源，将 1 张 Lv.4的蓝色数码宝贝卡牌不支付费用登场？",
        ),
        DECODE_PICK: PromptRef (
            "Choose the level 4 blue Digimon card among the digivolution cards to play",
                "登場させる青のLv.4の進化元のデジモンカードを1枚選ぶ",
                "選擇要登場的藍色 Lv.4進化元數碼寶貝卡",
                "选择要登场的 Lv.4蓝色进化源数码宝贝卡牌",
        ),
        PLACE_GATE: PromptRef (
            "Place 1 Digimon card with [Aqua] or [Sea Animal] in any of its traits from your hand as 1 of your Digimon's bottom digivolution card?",
                "自分の手札の特徴に「水棲」を含むデジモンカードを1枚、自分のデジモン1体の進化元の下に置く？",
                "將我方手牌 1 張含有「水棲」特徵的數碼寶貝卡放置在我方1隻數碼寶貝的進化元下面？",
                "将我方手牌 1 张特征中包含“水栖”的数码宝贝卡牌置于我方1只数码宝贝的进化源最下方？",
        ),
        PLACE_CARD_PICK: PromptRef (
            "Choose the Digimon card with [Aqua] or [Sea Animal] in any of its traits in your hand to place",
                "進化元の下に置く手札の特徴に「水棲」を含むデジモンカードを1枚選ぶ",
                "選擇要放置的手牌中含有「水棲」特徵的數碼寶貝卡",
                "选择要放置的手牌中特征中包含“水栖”的数码宝贝卡牌",
        ),
        PLACE_HOST_PICK: PromptRef (
            "Choose which of your Digimon to place the card under",
                "カードを進化元の下に置く自分のデジモンを1体選ぶ",
                "選擇要將卡片放置在其進化元下面的我方數碼寶貝",
                "选择要将卡牌置于其进化源最下方的我方数码宝贝",
        ),
        EOA_GATE: PromptRef (
            "Play 1 level 4 or lower Digimon card with [Aqua] or [Sea Animal] in any of its traits from this Digimon's digivolution cards without paying the cost?",
                "このデジモンの進化元から特徴に「水棲」を含むLv.4以下のデジモンカードを1枚、コストを支払わずに登場させる？",
                "從此數碼寶貝的進化元將 1 張含有「水棲」特徵、Lv.4以下的數碼寶貝卡不需耗費消耗值登場？",
                "从此数码宝贝的进化源将 1 张特征中包含“水栖”且等级不高于Lv.4的数码宝贝卡牌不支付费用登场？",
        ),
        EOA_PICK: PromptRef (
            "Choose the level 4 or lower Digimon card with [Aqua] or [Sea Animal] in any of its traits among the digivolution cards to play",
                "登場させる特徴に「水棲」を含むLv.4以下の進化元のデジモンカードを1枚選ぶ",
                "選擇要登場的、含有「水棲」特徵、Lv.4以下的進化元數碼寶貝卡",
                "选择要登场的、特征中包含“水栖”且等级不高于Lv.4的进化源数码宝贝卡牌",
        ),
    }
    bt19_025("BT19-025") {
        MAT_SAVE_GATE: PromptRef (
            "＜Material Save 2＞: this Digimon would be deleted — place the DigiXros requirement cards among its digivolution cards under 1 of your Tamers?",
                "≪マテリアルセーブ2≫：このデジモンが消滅するとき、このデジモンのデジクロス条件にある進化元のカードを自分のテイマー1体の下に置く？",
                "《儲存資料2》：此數碼寶貝將消滅時，要將在此數碼寶貝的數碼合體條件中的進化元卡放置在我方 1 隻馴獸師下面嗎？",
                "《素材保存2》：当此数码宝贝将要被消灭时，要将此数码宝贝的数码合体条件中的进化源卡牌置于我方 1 张驯兽师的下方吗？",
        ),
        MATERIAL_SAVE_PROMPT: PromptRef (
            "＜Material Save 2＞: choose the DigiXros requirement cards among this Digimon's digivolution cards to place under 1 of your Tamers",
                "≪マテリアルセーブ2≫：自分のテイマー1体の下に置く、このデジモンのデジクロス条件にある進化元のカードを選ぶ",
                "《儲存資料2》：選擇此數碼寶貝數碼合體條件中的進化元卡，放置在我方 1 隻馴獸師下面",
                "《素材保存2》：选择此数码宝贝数码合体条件中的进化源卡牌，置于我方 1 张驯兽师的下方",
        ),
        DEDIGIVOLVE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to ＜De-Digivolve 1＞",
                "≪退化1≫する相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝進行《退化1》",
                "选择 1 只对方数码宝贝进行《退化1》",
        ),
        DIGIVOLVE_INTO_PICK: PromptRef (
            "Choose the Digimon card with the [Blue Flare] trait under your Tamers to digivolve into without paying the cost",
                "コストを支払わず進化する、自分のテイマーの下の特徴に[ブルーフレア]を持つデジモンカードを選ぶ",
                "選擇要不需耗費消耗值進化成的、我方馴獸師下面擁有「Blue Flare」特徵的數碼寶貝卡",
                "选择要不支付费用进化成的、我方驯兽师下方拥有“蓝色闪耀”特征的数码宝贝卡牌",
        ),
        EOA_PLAY_GATE: PromptRef (
            "Play 1 level 4 or lower Digimon card with the [Blue Flare] trait from under your Tamers without paying the cost?",
                "コストを支払わず、自分のテイマーの下の特徴に[ブルーフレア]を持つLv.4以下のデジモンカードを1枚登場させる？",
                "不需耗費消耗值，登場1張我方馴獸師下面擁有「Blue Flare」特徵且Lv.4以下的數碼寶貝卡？",
                "不支付费用，登场1张我方驯兽师下方拥有“蓝色闪耀”特征且等级不高于Lv.4的数码宝贝卡牌？",
        ),
        EOA_PLAY_PICK: PromptRef (
            "Choose the level 4 or lower Digimon card with the [Blue Flare] trait under your Tamers to play without paying the cost",
                "コストを支払わず登場させる、自分のテイマーの下の特徴に[ブルーフレア]を持つLv.4以下のデジモンカードを選ぶ",
                "選擇要不需耗費消耗值登場的、我方馴獸師下面擁有「Blue Flare」特徵且Lv.4以下的數碼寶貝卡",
                "选择要不支付费用登场的、我方驯兽师下方拥有“蓝色闪耀”特征且等级不高于Lv.4的数码宝贝卡牌",
        ),
    }
    bt19_026("BT19-026") {
        DEDIGIVOLVE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to ＜De-Digivolve 2＞",
                "≪退化2≫する相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝進行《退化2》",
                "选择 1 只对方数码宝贝进行《退化2》",
        ),
        RETURN_PICK: PromptRef (
            "Choose 1 of your opponent's level 4 or lower Digimon to return to the hand",
                "手札に戻す、相手のLv.4以下のデジモンを1体選ぶ",
                "選擇對方 1 隻 Lv.4 以下的數碼寶貝放回手牌",
                "选择对方 1 只等级不高于 Lv.4 的数码宝贝放回到其手牌中",
        ),
        PLAY_PICK: PromptRef (
            "Choose 1 Digimon card with the [Blue Flare] or [Xros Heart] trait and a play cost of 5 or less from under your Tamers to play without paying the cost",
                "自分のテイマーの下から、コストを支払わずに登場させる特徴に「ブルーフレア」か「クロスハート」を持つ登場コスト5以下のデジモンカード1枚を選ぶ",
                "選擇我方馴獸師下面要不需耗費消耗值登場的 1 張擁有「Blue Flare」或「Xros Heart」特徵、登場消耗值 5 以下的數碼寶貝卡",
                "选择我方驯兽师下方要不支付费用登场的 1 张拥有“蓝色闪耀”或“Xros Heart”特征且登场费用不高于 5 的数码宝贝卡牌",
        ),
    }
    bt19_027("BT19-027") {
        DECODE_GATE: PromptRef (
            "Play 1 level 5 blue Digimon card from this Digimon's digivolution cards without paying the cost?",
                "コストを支払わずに、このデジモンの進化元から青のLv.5のデジモンカードを1枚登場させる？",
                "不需耗費消耗值，從此數碼寶貝的進化元中登場 1 張藍色 Lv.5數碼寶貝卡？",
                "不支付费用，从此数码宝贝的进化源中登场 1 张 Lv.5的蓝色数码宝贝卡牌？",
        ),
        DECODE_PICK: PromptRef (
            "Choose the level 5 blue Digimon card among this Digimon's digivolution cards to play without paying the cost",
                "コストを支払わずに登場させる、進化元の青のLv.5のデジモンカードを選ぶ",
                "選擇要不需耗費消耗值登場的、進化元中的藍色 Lv.5數碼寶貝卡",
                "选择要不支付费用登场的、进化源中的 Lv.5蓝色数码宝贝卡牌",
        ),
        WHEN_DIGI_GATE: PromptRef (
            "Play 1 level 4 or lower blue Digimon card from this Digimon's digivolution cards without paying the cost?",
                "コストを支払わずに、このデジモンの進化元から青のLv.4以下のデジモンカードを1枚登場させる？",
                "不需耗費消耗值，從此數碼寶貝的進化元中登場 1 張藍色 Lv.4以下的數碼寶貝卡？",
                "不支付费用，从此数码宝贝的进化源中登场 1 张等级不高于Lv.4的蓝色数码宝贝卡牌？",
        ),
        WHEN_DIGI_PICK: PromptRef (
            "Choose the level 4 or lower blue Digimon card among this Digimon's digivolution cards to play without paying the cost",
                "コストを支払わずに登場させる、進化元の青のLv.4以下のデジモンカードを選ぶ",
                "選擇要不需耗費消耗值登場的、進化元中藍色 Lv.4以下的數碼寶貝卡",
                "选择要不支付费用登场的、进化源中等级不高于Lv.4的蓝色数码宝贝卡牌",
        ),
        EOYT_GATE: PromptRef (
            "Return 1 of your Digimon to the bottom of the deck to return 1 opponent Digimon of equal or lower level?",
                "自分のデジモンを1体デッキの下に戻して、戻したデジモンのLv.以下の相手のデジモンを1体デッキの下に戻す？",
                "將我方 1 隻數碼寶貝放回卡組下面，並將 1 隻 Lv.低於等於放回數碼寶貝 Lv.的對方數碼寶貝放回卡組下面？",
                "将我方 1 只数码宝贝放回到卡组最下方，并将 1 只 Lv.数值不高于被放回数码宝贝 Lv.数值的对方数码宝贝放回到其卡组最下方？",
        ),
        EOYT_OWN_PICK: PromptRef (
            "Choose 1 of your Digimon to return to the bottom of the deck (the cost)",
                "デッキの下に戻す自分のデジモンを1体選ぶ（コスト）",
                "選擇要放回卡組下面的我方 1 隻數碼寶貝（費用）",
                "选择要放回到卡组最下方的我方 1 只数码宝贝（费用）",
        ),
        EOYT_OPP_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon of equal or lower level to return to the bottom of the deck",
                "デッキの下に戻す、戻したデジモンのLv.以下の相手のデジモンを1体選ぶ",
                "選擇要放回卡組下面的、Lv.低於等於放回數碼寶貝 Lv.的對方數碼寶貝",
                "选择要放回到其卡组最下方的、Lv.数值不高于被放回数码宝贝 Lv.数值的对方数码宝贝",
        ),
    }
    bt19_028("BT19-028") {
        UNSUSPEND_PICK: PromptRef (
            "Choose 1 of your Digimon to unsuspend",
                "アクティブにする自分のデジモンを1体選ぶ",
                "選擇 1 隻我方數碼寶貝置為活動狀態",
                "选择 1 只我方数码宝贝转换为活跃状态",
        ),
        PLACE_GATE: PromptRef (
            "Place 1 of your other Digimon with [Aqua] or [Sea Animal] in any of its traits as this Digimon's bottom digivolution card to gain 3 memory?",
                "特徴に「水棲」を含む他の自分のデジモン1体をこのデジモンの進化元の下に置いて、メモリー+3？",
                "將我方另1隻含有「水棲」特徵的數碼寶貝置於此數碼寶貝的進化元最下面，記憶體+3？",
                "将我方另1只特征中包含“水栖”的数码宝贝置于此数码宝贝的进化源最下方，内存值+3？",
        ),
        PLACE_SOURCE_PICK: PromptRef (
            "Choose your other Digimon with [Aqua] or [Sea Animal] in any of its traits to place as this Digimon's bottom digivolution card",
                "このデジモンの進化元の下に置く、特徴に「水棲」を含む他の自分のデジモンを選ぶ",
                "選擇要置於此數碼寶貝的進化元最下面的、我方另1隻含有「水棲」特徵的數碼寶貝",
                "选择要置于此数码宝贝的进化源最下方的、我方另1只特征中包含“水栖”的数码宝贝",
        ),
    }
    bt19_029("BT19-029") {
        ONPLAY_GATE: PromptRef (
            "Trash your top security card to gain 1 memory?",
                "自分のセキュリティを上から1枚破棄して、メモリー+1する？",
                "從我方安全區最上面廢除 1 張卡片，記憶體+1？",
                "丢弃我方安防区最上方的 1 张卡牌，并使内存值+1？",
        ),
        PREVENT_GATE: PromptRef (
            "Trash your top security card to prevent this Digimon from leaving the battle area?",
                "自分のセキュリティを上から1枚破棄して、このデジモンがバトルエリアを離れるのを防ぐ？",
                "從我方安全區最上面廢除 1 張卡片，使此數碼寶貝不離開戰鬥區？",
                "丢弃我方安防区最上方的 1 张卡牌，使此数码宝贝不离开战斗区？",
        ),
    }
    bt19_030("BT19-030") {
        MINUS_DP_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to get -2000 DP for the turn",
                "ターン終了まで、DPを-2000する相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝，在這個回合結束前，DP值-2000",
                "选择 1 只对方数码宝贝，直到本回合结束为止，DP-2000",
        ),
    }
    bt19_031("BT19-031") {
        PLAY_SS_GATE: PromptRef (
            "Play 1 [ShootingStarmon] from under your Tamers without paying the cost?",
                "コストを支払わず、自分のテイマーの下から[シューティングスターモン]を1枚登場させる？",
                "不需耗費消耗值，從我方馴獸師下面登場1張「流星獸」？",
                "不支付费用，从我方驯兽师下方登场1张“流星兽”？",
        ),
        PLAY_SS_PICK: PromptRef (
            "Choose the [ShootingStarmon] under your Tamer to play without paying the cost",
                "コストを支払わず登場させる、自分のテイマーの下の[シューティングスターモン]を選ぶ",
                "選擇要不需耗費消耗值登場的、我方馴獸師下面的「流星獸」",
                "选择要不支付费用登场的、我方驯兽师下方的“流星兽”",
        ),
        PLACE_STARMONS_PICK: PromptRef (
            "Choose 1 [Starmons] in your trash to place as that Digimon's bottom digivolution card",
                "そのデジモンの進化元の一番下に置く、自分のトラッシュの[スターモンズ]を1枚選ぶ",
                "選擇 1 張廢卡區的「星星獸軍團」，置於該數碼寶貝的進化元最下面",
                "选择 1 张废弃区的“星星兽S”，置于该数码宝贝的进化源最下方",
        ),
        PLACE_PICKMONS_PICK: PromptRef (
            "Choose 1 [Pickmons] in your trash to place as that Digimon's bottom digivolution card",
                "そのデジモンの進化元の一番下に置く、自分のトラッシュの[ピックモンズ]を1枚選ぶ",
                "選擇 1 張廢卡區的「撥片獸軍團」，置於該數碼寶貝的進化元最下面",
                "选择 1 张废弃区的“拨片兽S”，置于该数码宝贝的进化源最下方",
        ),
        ATK_DEBUFF: PromptRef (
            "Choose 1 of your opponent's Digimon to get -2000 DP for the turn",
                "ターン終了までDP-2000する相手のデジモンを1体選ぶ",
                "選擇1隻對方數碼寶貝，這個回合DP值-2000",
                "选择1只对方数码宝贝，本回合DP-2000",
        ),
    }
    bt19_032("BT19-032") {
        SECA_MINUS: PromptRef (
            "Choose 1 of your opponent's Digimon to give ＜Security A. -1＞ until the end of their turn",
                "相手のターン終了まで≪Sアタック-1≫を与える相手のデジモンを1体選ぶ",
                "選擇對方 1 隻數碼寶貝，在對方回合結束前造成《S攻擊-1》",
                "选择对方 1 只数码宝贝，直到对方的回合结束为止给与《安防攻击-1》效果",
        ),
    }
    bt19_033("BT19-033") {
        DIGIVOLVE_GATE: PromptRef (
            "Digivolve this Digimon into [JaegerDorulumon] under your Tamers without paying the cost?",
                "コストを支払わず、このデジモンを自分のテイマーの下の[イェーガードルルモン]に進化させる？",
                "不需耗費消耗值，將此數碼寶貝進化成我方馴獸師下面的[獵兵多魯路獸]？",
                "不支付费用，将此数码宝贝进化成我方驯兽师下方的[猎兵多鲁路兽]？",
        ),
        DIGIVOLVE_PICK: PromptRef (
            "Choose the [JaegerDorulumon] under your Tamer to digivolve into",
                "進化先の、自分のテイマーの下の[イェーガードルルモン]を選ぶ",
                "選擇要進化成的、我方馴獸師下面的[獵兵多魯路獸]",
                "选择要进化成的、我方驯兽师下方的[猎兵多鲁路兽]",
        ),
    }
    bt19_034("BT19-034") {
        PLAY_RIKA_GATE: PromptRef (
            "Play 1 [Rika Nonaka] from your hand without paying the cost?",
                "コストを支払わず、手札の[牧野留姫]を1枚登場させる？",
                "不需耗費消耗值，從手牌登場 1 張「牧野留姫」？",
                "不支付费用，从手牌登场1张“牧野留姫”？",
        ),
        PLAY_RIKA_PICK: PromptRef (
            "Choose the [Rika Nonaka] in your hand to play without paying the cost",
                "コストを支払わず登場させる[牧野留姫]を選ぶ",
                "選擇要不需耗費消耗值登場的「牧野留姫」",
                "选择要不支付费用登场的“牧野留姫”",
        ),
        OPTION_DEBUFF: PromptRef (
            "Choose 1 of your opponent's Digimon to get -2000 DP for the turn",
                "ターン終了までDP-2000する相手のデジモンを1体選ぶ",
                "選擇1隻對方數碼寶貝，這個回合DP值-2000",
                "选择1只对方数码宝贝，本回合DP-2000",
        ),
    }
    bt19_035("BT19-035") {
        PLAYED_DEBUFF: PromptRef (
            "Choose 1 of your opponent's Digimon to give ＜Security A. -1＞ and -3000 DP until their turn ends",
                "相手のターン終了まで≪Sアタック-1≫とDP-3000を与える相手のデジモンを1体選ぶ",
                "選擇對方 1 隻數碼寶貝，在對方回合結束前造成《S攻擊-1》、DP值-3000",
                "选择对方 1 只数码宝贝，直到对方的回合结束为止给与《安防攻击-1》效果，且 DP-3000",
        ),
        PLACE_GATE: PromptRef (
            "Place 1 Digimon card with the [Xros Heart] or [Blue Flare] trait from your hand or trash under one of your Tamers?",
                "自分の手札かトラッシュから特徴に「クロスハート」か「ブルーフレア」を持つデジモンカード1枚を自分のテイマーの下に置く？",
                "將我方手牌或廢卡區中 1 張擁有「Xros Heart」或「Blue Flare」特徵的數碼寶貝卡放置在我方馴獸師下面？",
                "将我方手牌或废弃区中 1 张拥有“Xros Heart”或“蓝色闪耀”特征的数码宝贝卡牌置于我方驯兽师下方？",
        ),
        PLACE_PICK: PromptRef (
            "Choose 1 Digimon card with the [Xros Heart] or [Blue Flare] trait from your hand or trash to place under one of your Tamers",
                "自分の手札かトラッシュから、自分のテイマーの下に置く特徴に「クロスハート」か「ブルーフレア」を持つデジモンカード1枚を選ぶ",
                "選擇我方手牌或廢卡區中要放置在我方馴獸師下面的 1 張擁有「Xros Heart」或「Blue Flare」特徵的數碼寶貝卡",
                "选择我方手牌或废弃区中要置于我方驯兽师下方的 1 张拥有“Xros Heart”或“蓝色闪耀”特征的数码宝贝卡牌",
        ),
        PLACE_TAMER_PICK: PromptRef (
            "Choose 1 of your Tamers to place the Digimon card under",
                "デジモンカードを下に置く自分のテイマー1体を選ぶ",
                "選擇要將數碼寶貝卡放置在其下面的我方 1 隻馴獸師",
                "选择要将数码宝贝卡牌置于其下方的我方 1 张驯兽师",
        ),
        ATK_DEBUFF: PromptRef (
            "Choose 1 of your opponent's Digimon to get -2000 DP for the turn",
                "ターン終了までDP-2000する相手のデジモンを1体選ぶ",
                "選擇對方 1 隻數碼寶貝在這個回合 DP值-2000",
                "选择对方 1 只数码宝贝在本回合 DP-2000",
        ),
    }
    bt19_036("BT19-036") {
        PLACE_PICK: PromptRef (
            "Choose 1 yellow or purple Option card with a use cost of 5 or lower from your hand to place as your bottom security card",
                "自分の手札から、セキュリティの下に置く使用コスト5以下の黄/紫のオプションカード1枚を選ぶ",
                "從我方手牌中，選擇要放置在我方安全區下面的 1 張消耗值 5 以下的黃色/紫色行動卡",
                "从我方的手牌中，选择要置于我方安防区最下方的1张费用不高于5的黄色/紫色选项卡牌",
        ),
        PREVENT_GATE: PromptRef (
            "Trash your top security card to prevent this Digimon from leaving the battle area?",
                "自分のセキュリティを上から1枚破棄して、このデジモンがバトルエリアを離れるのを防ぐ？",
                "從我方安全區最上面廢除 1 張卡片，使此數碼寶貝不離開戰鬥區？",
                "丢弃我方安防区最上方的 1 张卡牌，使此数码宝贝不离开战斗区？",
        ),
    }
    bt19_037("BT19-037") {
        USE_GATE: PromptRef (
            "Use 1 single-color Option card (use cost 5 or lower) from your hand without paying the cost?",
                "手札の単色で使用コスト5以下のオプションカードを1枚、コストを支払わず使用する？",
                "不需耗費消耗值使用 1 張手牌中單色且使用消耗值5以下的行動卡？",
                "不支付费用使用 1 张手牌中单色且使用费用不高于5的选项卡牌？",
        ),
        USE_PICK: PromptRef (
            "Choose 1 single-color Option card with a use cost of 5 or less in your hand to use without paying the cost",
                "コストを支払わず使用する手札の単色で使用コスト5以下のオプションカードを1枚選ぶ",
                "選擇要不需耗費消耗值使用的手牌中單色且使用消耗值5以下的行動卡",
                "选择要不支付费用使用的手牌中单色且使用费用不高于5的选项卡牌",
        ),
        SECA_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to give ＜Security A. -1＞ and stop its [When Digivolving] effects for the turn",
                "このターン≪Sアタック-1≫を与え、【進化時】効果を発動できなくする相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝，這個回合給予《S攻擊-1》並使其無法發動【進化時】效果",
                "选择 1 只对方数码宝贝，本回合给予《安防攻击-1》并使其无法发动【进化时】效果",
        ),
        MINUS4000_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to get -4000 DP for the turn",
                "このターンDP-4000する相手のデジモンを1体選ぶ",
                "選擇1隻對方數碼寶貝，這個回合DP值-4000",
                "选择1只对方数码宝贝，本回合DP-4000",
        ),
    }
    bt19_038("BT19-038") {
        SUSPEND_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to suspend",
                "レストさせる相手のデジモンを1体選ぶ",
                "選擇 1 隻要使其休息的對方數碼寶貝",
                "选择 1 只要转换为休息状态的对方数码宝贝",
        ),
        RESTRICT_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon that can't activate [When Digivolving] effects or unsuspend until the end of their turn",
                "相手のターン終了まで【進化時】効果を発揮せず、アクティブにならない相手のデジモン1体を選ぶ",
                "選擇對方 1 隻數碼寶貝，在對方回合結束前不會發揮【進化時】效果、無法為活動狀態",
                "选择对方 1 只数码宝贝，直到对方的回合结束为止不发动【进化时】效果，且无法转换为活跃状态",
        ),
        PLACE_GATE: PromptRef (
            "Place 1 Digimon card with the [Xros Heart] or [Blue Flare] trait from your hand or trash under one of your Tamers?",
                "自分の手札かトラッシュから、特徴に「クロスハート」か「ブルーフレア」を持つデジモンカード1枚を自分のテイマーの下に置く？",
                "將我方手牌或廢卡區中 1 張擁有「Xros Heart」或「Blue Flare」特徵的數碼寶貝卡放置在我方馴獸師下面？",
                "将我方手牌或废弃区中 1 张拥有“Xros Heart”或“蓝色闪耀”特征的数码宝贝卡牌置于我方驯兽师下方？",
        ),
        PLACE_PICK: PromptRef (
            "Choose 1 Digimon card with the [Xros Heart] or [Blue Flare] trait from your hand or trash to place under one of your Tamers",
                "自分の手札かトラッシュから、自分のテイマーの下に置く特徴に「クロスハート」か「ブルーフレア」を持つデジモンカード1枚を選ぶ",
                "選擇我方手牌或廢卡區中要放置在我方馴獸師下面的 1 張擁有「Xros Heart」或「Blue Flare」特徵的數碼寶貝卡",
                "选择我方手牌或废弃区中要置于我方驯兽师下方的 1 张拥有“Xros Heart”或“蓝色闪耀”特征的数码宝贝卡牌",
        ),
        PLACE_TAMER: PromptRef (
            "Choose 1 of your Tamers to place the card under",
                "カードを下に置く自分のテイマー1体を選ぶ",
                "選擇要將卡片放置在其下面的我方 1 隻馴獸師",
                "选择要将卡牌置于其下方的我方 1 张驯兽师",
        ),
    }
    bt19_039("BT19-039") {
        COST_GATE: PromptRef (
            "Trash your top security card to delete 1 of your opponent's level 4 or lower Digimon and gain 1 memory?",
                "自分のセキュリティを上から1枚破棄して、Lv.4以下の相手のデジモンを1体消滅させ、メモリー+1？",
                "從我方安全區最上面廢除 1 張卡片，消滅 1 隻對方Lv.4以下的數碼寶貝，記憶體+1？",
                "丢弃我方安防区最上方的 1 张卡牌，消灭 1 只对方等级不高于Lv.4的数码宝贝，内存值+1？",
        ),
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's level 4 or lower Digimon to delete",
                "消滅させるLv.4以下の相手のデジモンを1体選ぶ",
                "選擇要消滅的 1 隻對方Lv.4以下的數碼寶貝",
                "选择要消灭的 1 只对方等级不高于Lv.4的数码宝贝",
        ),
        UNSUSPEND_GATE: PromptRef (
            "Unsuspend this Digimon?",
                "このデジモンをアクティブにする？",
                "將此數碼寶貝置為活動狀態？",
                "将此数码宝贝转换为活跃状态？",
        ),
    }
    bt19_040("BT19-040") {
        USE_PICK: PromptRef (
            "Choose 1 single-color Option card with a use cost of 5 or less in your hand to use without paying the cost",
                "コストを支払わず使用する手札の単色で使用コスト5以下のオプションカードを1枚選ぶ",
                "選擇要不需耗費消耗值使用的手牌中單色且使用消耗值5以下的行動卡",
                "选择要不支付费用使用的手牌中单色且使用费用不高于5的选项卡牌",
        ),
    }
    bt19_041("BT19-041") {
        COST_GATE: PromptRef (
            "Trash your top security card to give 1 of your Digimon ＜Blocker＞ and +6000 DP until your opponent's turn ends?",
                "自分のセキュリティを上から1枚破棄して、相手のターン終了まで自分のデジモン1体に≪ブロッカー≫を与え、DP+6000する？",
                "從我方安全區最上面廢除 1 張卡片，使我方 1 隻數碼寶貝在對方回合結束前獲得《格擋》、DP值+6000？",
                "丢弃我方安防区最上方的 1 张卡牌，使我方 1 只数码宝贝直到对方的回合结束为止获得《阻挡者》效果，且 DP+6000？",
        ),
        TARGET_PICK: PromptRef (
            "Choose 1 of your Digimon to gain ＜Blocker＞ and +6000 DP until your opponent's turn ends",
                "相手のターン終了まで≪ブロッカー≫を得てDP+6000する自分のデジモン1体を選ぶ",
                "選擇我方 1 隻數碼寶貝，在對方回合結束前獲得《格擋》、DP值+6000",
                "选择我方 1 只数码宝贝，直到对方的回合结束为止获得《阻挡者》效果，且 DP+6000",
        ),
    }
    bt19_042("BT19-042") {
        COST_GATE: PromptRef (
            "Trash your top security card to trash your opponent's top security card and give this Digimon +6000 DP until the end of your opponent's turn?",
                "自分のセキュリティを上から1枚破棄して、相手のセキュリティを上から1枚破棄し、相手のターン終了まで、このデジモンをDP+6000する？",
                "從我方安全區最上面廢除 1 張卡片，並從對方安全區最上面廢除 1 張卡片，且在對方回合結束前，此數碼寶貝的DP值+6000？",
                "丢弃我方安防区最上方的 1 张卡牌，并丢弃对方安防区最上方的 1 张卡牌，且直到对方的回合结束为止，此数码宝贝的DP+6000？",
        ),
    }
    bt19_043("BT19-043") {
        PREVENT_GATE: PromptRef (
            "Trash both players' top security cards to prevent this Digimon from leaving the battle area?",
                "お互いのセキュリティを上から1枚ずつ破棄して、このデジモンがバトルエリアを離れるのを防ぐ？",
                "廢除雙方玩家安全區最上面各 1 張，使此數碼寶貝不離開戰鬥區？",
                "丢弃双方玩家安防区最上方各 1 张，使此数码宝贝不离开战斗区？",
        ),
        OPP_TRASH_GATE: PromptRef (
            "You may trash your top security card (if you don't, your opponent ＜Recovery +1 ≪Deck≫＞ and deletes 1 of your Digimon or Tamers)",
                "自分のセキュリティを上から1枚破棄できる（しなければ、相手は≪リカバリー+1《デッキ》≫し、あなたのデジモン／テイマーを1体消滅させる）",
                "你可廢除安全區最上面 1 張（若不廢除，對方《復活+1《卡組》》並消滅你 1 隻數碼寶貝或馴獸師）",
                "你可丢弃安防区最上方 1 张（若不丢弃，对方《恢复+1〈卡组〉》并消灭你 1 只数码宝贝或驯兽师）",
        ),
        DELETE_PROMPT: PromptRef (
            "Choose 1 of your opponent's Digimon or Tamers to delete",
                "消滅させる相手のデジモン／テイマーを1体選ぶ",
                "選擇要消滅的 1 隻對方數碼寶貝或馴獸師",
                "选择要消灭的 1 只对方数码宝贝或驯兽师",
        ),
    }
    bt19_044("BT19-044") {
        SUSPEND_PROMPT: PromptRef (
            "Choose 1 of your opponent's Digimon to suspend",
                "レストさせる相手のデジモンを1体選ぶ",
                "選擇要使其休息的 1 隻對方數碼寶貝",
                "选择要转换为休息状态的 1 只对方数码宝贝",
        ),
    }
    bt19_046("BT19-046") {
        SUSPEND_PROMPT: PromptRef (
            "Choose 1 of your opponent's Digimon to suspend",
                "レストさせる相手のデジモンを1体選ぶ",
                "選擇要使其休息的 1 隻對方數碼寶貝",
                "选择要转换为休息状态的 1 只对方数码宝贝",
        ),
        RESTRICT_PROMPT: PromptRef (
            "Choose 1 of your opponent's Digimon with the [Data] trait that can't unsuspend until the end of their turn",
                "相手のターン終了時までアクティブにできなくする、特徴に[データ種]を持つ相手のデジモンを1体選ぶ",
                "選擇 1 隻直到對方回合結束前無法為活動狀態的、對方擁有「數據種」特徵的數碼寶貝",
                "选择 1 只直到对方的回合结束无法转换为活跃状态的、对方拥有“数据种”特征的数码宝贝",
        ),
    }
    bt19_047("BT19-047") {
        DIGIVOLVE_GATE: PromptRef (
            "Digivolve this Digimon into [AtlurBallistamon] under your Tamers without paying the cost?",
                "コストを支払わず、このデジモンを自分のテイマーの下の「アトラーバリスタモン」に進化させる？",
                "不需耗費消耗值，將此數碼寶貝進化成我方馴獸師下面的「超弩炮獸」？",
                "不支付费用，将此数码宝贝进化成我方驯兽师下方的“阿特拉弩炮兽”？",
        ),
        DIGIVOLVE_PICK: PromptRef (
            "Choose 1 [AtlurBallistamon] under your Tamer to digivolve into",
                "進化先となる自分のテイマーの下の「アトラーバリスタモン」1枚を選ぶ",
                "選擇要進化成的我方馴獸師下面 1 張「超弩炮獸」",
                "选择要进化成的我方驯兽师下方 1 张“阿特拉弩炮兽”",
        ),
    }
    bt19_048("BT19-048") {
        PREVENT_GATE: PromptRef (
            "Place this Digimon face up as your bottom security card to prevent your other Digimon with the [Royal Base] trait from leaving the battle area?",
                "このデジモンを表向きで自分のセキュリティの下に置いて、特徴に[ローヤルベース]を持つ他の自分のデジモンがバトルエリアを離れるのを防ぐ？",
                "將此數碼寶貝正面朝上放置在我方安全區下面，使我方其他擁有「皇家基地」特徵的數碼寶貝不離開戰鬥區？",
                "将此数码宝贝正面朝上置于我方安防区最下方，使我方其它拥有「皇家基地」特征的数码宝贝不离开战斗区？",
        ),
    }
    bt19_049("BT19-049") {
        PLAY_HENRY_GATE: PromptRef (
            "Play 1 [Henry Wong] from your hand without paying the cost?",
                "手札の「李健良」を1枚、コストを支払わず登場させる？",
                "不需耗費消耗值從手牌登場 1 張「李健良」？",
                "不支付费用从手牌登场1张“李健良”？",
        ),
        SUSPEND_PROMPT: PromptRef (
            "Choose 1 of your opponent's Digimon to suspend",
                "レストさせる相手のデジモンを1体選ぶ",
                "選擇要使其休息的 1 隻對方數碼寶貝",
                "选择要转换为休息状态的 1 只对方数码宝贝",
        ),
    }
    bt19_050("BT19-050") {
        SUSPEND_PROMPT: PromptRef (
            "Choose 1 of your opponent's Digimon or Tamers to suspend",
                "レストさせる相手のデジモン／テイマーを1体選ぶ",
                "選擇要使其休息的 1 隻對方數碼寶貝或馴獸師",
                "选择要转换为休息状态的 1 只对方数码宝贝或驯兽师",
        ),
        RESTRICT_PROMPT: PromptRef (
            "Choose 1 of your opponent's Digimon or Tamers that can't unsuspend until the end of their turn",
                "相手のターン終了時までアクティブにできなくする相手のデジモン／テイマーを1体選ぶ",
                "選擇 1 隻對方數碼寶貝或馴獸師，使其直到對方回合結束前無法為活動狀態",
                "选择 1 只对方数码宝贝或驯兽师，使其直到对方的回合结束前无法转换为活跃状态",
        ),
    }
    bt19_051("BT19-051") {
        PROTECT_PROMPT: PromptRef (
            "Choose 1 of your Digimon: until the end of your opponent's turn, it can't be returned to hands or decks by your opponent's effects and gets +3000 DP",
                "相手のターン終了まで、相手の効果で手札・デッキに戻らずDP+3000する自分のデジモンを1体選ぶ",
                "選擇 1 隻我方數碼寶貝：在對方回合結束前，不會因對方的效果而放回手牌／卡組，DP值+3000",
                "选择 1 只我方的数码宝贝：直到对方的回合结束为止，不会因对方的效果而放回到手牌／卡组，且DP+3000",
        ),
        PLACE_GATE: PromptRef (
            "Place 1 Digimon card with the [Xros Heart] or [Blue Flare] trait from your hand or trash under one of your Tamers?",
                "自分の手札かトラッシュから、特徴に[クロスハート]か[ブルーフレア]を持つデジモンカードを1枚、自分のテイマーの下に置く？",
                "將我方手牌或廢卡區中 1 張擁有「Xros Heart」或「Blue Flare」特徵的數碼寶貝卡放置在我方馴獸師下面？",
                "将我方的手牌或废弃区中 1 张拥有「Xros Heart」或「蓝色闪耀」特征的数码宝贝卡牌置于我方驯兽师的下方？",
        ),
        PLACE_PICK: PromptRef (
            "Choose 1 Digimon card with the [Xros Heart] or [Blue Flare] trait from your hand or trash to place under one of your Tamers",
                "自分の手札/トラッシュから、自分のテイマーの下に置く、特徴に[クロスハート]/[ブルーフレア]を持つデジモンカードを1枚選ぶ",
                "從我方手牌/廢卡區中，選擇要放置在我方馴獸師下面的 1 張擁有「Xros Heart」/「Blue Flare」特徵的數碼寶貝卡",
                "从我方的手牌/废弃区中，选择要置于我方驯兽师下方的 1 张拥有「Xros Heart」/「蓝色闪耀」特征的数码宝贝卡牌",
        ),
        PLACE_TAMER: PromptRef (
            "Choose 1 of your Tamers to place the card under",
                "カードを下に置く自分のテイマーを1体選ぶ",
                "選擇要在其下面放置卡片的 1 隻我方馴獸師",
                "选择要在其下方置入卡牌的 1 张我方驯兽师",
        ),
    }
    bt19_052("BT19-052") {
        DELETE_PROMPT: PromptRef (
            "Choose 1 of your opponent's Digimon within the play-cost maximum to delete (base 2, plus 2 for each of your face-up security cards)",
                "登場コストの上限以下の相手のデジモンを1体選んで消滅させる（上限は2、自分の表向きのセキュリティ1枚ごとに+2）",
                "選擇 1 隻登場消耗值上限以內的對方數碼寶貝將其消滅（上限為2，我方安全區每有1張正面朝上的卡片，上限+2）",
                "选择 1 只登场费用不高于上限的对方数码宝贝将其消灭（上限为2，我方每持有1张正面朝上的安防卡牌，上限+2）",
        ),
    }
    bt19_053("BT19-053") {
        PLAY_GATE: PromptRef (
            "Play 1 Digimon card with the [Royal Base] trait from your face-up security cards with the play cost reduced by 8?",
                "自分の表向きのセキュリティから特徴に「ローヤルベース」を持つデジモンカード1枚を支払う登場コスト-8で登場させる？",
                "從我方安全區正面朝上的卡片中，以耗費登場消耗值 -8 登場 1 張擁有「皇家基地」特徵的數碼寶貝卡？",
                "从我方正面朝上的安防卡牌中，以需支付的登场费用 -8 登场 1 张拥有“皇家基地”特征的数码宝贝卡牌？",
        ),
        PLAY_PICK: PromptRef (
            "Choose 1 Digimon card with the [Royal Base] trait from your face-up security cards to play (play cost reduced by 8)",
                "自分の表向きのセキュリティから、登場させる特徴に「ローヤルベース」を持つデジモンカード1枚を選ぶ（支払う登場コスト-8）",
                "選擇我方安全區正面朝上的卡片中要登場的 1 張擁有「皇家基地」特徵的數碼寶貝卡（耗費登場消耗值 -8）",
                "选择我方正面朝上的安防卡牌中要登场的 1 张拥有“皇家基地”特征的数码宝贝卡牌（需支付的登场费用 -8）",
        ),
        REDIRECT_GATE: PromptRef (
            "Place all of your Digimon with the [Royal Base] trait that would leave the battle area face up as the bottom security cards instead?",
                "バトルエリアを離れる特徴に「ローヤルベース」を持つ自分のデジモン全てを、代わりにセキュリティの下に表向きで置く？",
                "改為將即將離開戰鬥區的我方擁有「皇家基地」特徵的數碼寶貝全數正面朝上放置在安全區下面？",
                "改为将我方所有将要离开战斗区的拥有“皇家基地”特征的数码宝贝正面朝上置于安防区最下方？",
        ),
    }
    bt19_054("BT19-054") {
        RETURN_GATE: PromptRef (
            "Return 1 of your opponent's suspended Digimon to the bottom of the deck?",
                "相手のレスト状態のデジモンを1体、デッキの下に戻す？",
                "將 1 隻對方休息狀態的數碼寶貝放回卡組下面？",
                "将 1 只对方休息状态的数码宝贝放回到其卡组最下方？",
        ),
        RETURN_PICK: PromptRef (
            "Choose 1 of your opponent's suspended Digimon to return to the bottom of the deck",
                "デッキの下に戻す相手のレスト状態のデジモンを1体選ぶ",
                "選擇要放回卡組下面的 1 隻對方休息狀態的數碼寶貝",
                "选择要放回到其卡组最下方的 1 只对方休息状态的数码宝贝",
        ),
    }
    bt19_055("BT19-055") {
        GROUP_KNIGHTMON_TWILIGHT_ADD: HeadingRef (
            "card with [Knightmon] in its text or the [Twilight] trait",
                "「ナイトモン」の記述があるか特徴に「トワイライト」を持つカード",
                "有記載「騎士獸」的卡片或擁有「Twilight」特徵的卡片",
                "记述有“骑士兽”或拥有“黑军”特征的卡牌",
        ),
        GROUP_KNIGHTMON_TWILIGHT_UNDER: HeadingRef (
            "card with [Knightmon] in its text or the [Twilight] trait",
                "「ナイトモン」の記述があるか特徴に「トワイライト」を持つカード",
                "有記載「騎士獸」的卡片或擁有「Twilight」特徵的卡片",
                "记述有“骑士兽”或拥有“黑军”特征的卡牌",
        ),
        ADD_HAND: PromptRef (
            "Add 1 revealed card with [Knightmon] in its text or the [Twilight] trait to your hand",
                "オープンしたカードから[ナイトモン]の記述があるカードか特徴に[トワイライト]を持つカードを1枚手札に加える",
                "從翻開的卡片中將 1 張有記載「騎士獸」或擁有「Twilight」特徵的卡片加入手牌",
                "从翻开的卡牌中将 1 张记述有“骑士兽”或拥有“黑军”特征的卡牌加入手牌",
        ),
        PLACE_UNDER: PromptRef (
            "Place 1 revealed card with [Knightmon] in its text or the [Twilight] trait under your Tamer",
                "オープンしたカードから[ナイトモン]の記述があるカードか特徴に[トワイライト]を持つカードを1枚テイマーの下に置く",
                "從翻開的卡片中將 1 張有記載「騎士獸」或擁有「Twilight」特徵的卡片置於我方馴獸師之下",
                "从翻开的卡牌中将 1 张记述有“骑士兽”或拥有“黑军”特征的卡牌置于我方驯兽师之下",
        ),
        TAMER_PICK: PromptRef (
            "Choose which of your Tamers to place the card under",
                "下にカードを置く自分のテイマーを1体選ぶ",
                "選擇要將卡片置於其下面的我方馴獸師",
                "选择要将卡片置于其下方的我方驯兽师",
        ),
    }
    bt19_056("BT19-056") {
        GROUP_DRAGONKIN_OR_CYBORG: HeadingRef (
            "card with the [Dragonkin] or [Cyborg] trait",
                "特徴に「竜人型」/「サイボーグ型」を持つカード",
                "擁有「龍人型」/「生化型」特徴的卡片",
                "拥有“龙人型”/“改造型”特征的卡牌",
        ),
        GROUP_RYO_OR_DEVICE_OPTION: HeadingRef (
            "[Ryo Akiyama] or [Device] trait Option card",
                "「秋山遼」か特徴に「デヴァイス」を持つオプションカード",
                "「秋山遼」或擁有「裝置」特徵的行動卡",
                "“秋山辽”或拥有“装置”特征的选项卡牌",
        ),
        ADD_TRAIT: PromptRef (
            "Add 1 revealed card with the [Dragonkin] or [Cyborg] trait to your hand",
                "オープンしたカードから特徴に[竜人型]か[サイボーグ型]を持つカードを1枚手札に加える",
                "從翻開的卡片中將 1 張具有[龍人型]或[生化型]特徵的卡片加入手牌",
                "从翻开的卡牌中将 1 张拥有“龙人型”或“改造型”特征的卡牌加入手牌",
        ),
        ADD_OPTION: PromptRef (
            "Add 1 revealed [Ryo Akiyama] or [Device]-trait Option card to your hand",
                "オープンしたカードから[秋山遼]か特徴に[デヴァイス]を持つオプションカードを1枚手札に加える",
                "從翻開的卡片中將 1 張[秋山遼]或具有[裝置]特徵的行動卡加入手牌",
                "从翻开的卡牌中将 1 张“秋山辽”或拥有“装置”特征的选项卡牌加入手牌",
        ),
    }
    bt19_057("BT19-057") {
        DIGIVOLVE_GATE: PromptRef (
            "Digivolve this Digimon into [RaptorSparrowmon] under your Tamer without paying the cost?",
                "このデジモンを自分のテイマーの下の[ラプタースパロウモン]に、コストを支払わず進化させる？",
                "將此數碼寶貝不需耗費消耗值進化成我方馴獸師下面的[猛禽麻雀獸]？",
                "不支付费用将此数码宝贝进化成我方驯兽师下方的[猛禽麻雀兽]？",
        ),
        DIGIVOLVE_PICK: PromptRef (
            "Choose the [RaptorSparrowmon] under your Tamer to digivolve this Digimon into",
                "進化先となる、自分のテイマーの下の[ラプタースパロウモン]を1枚選ぶ",
                "選擇要進化成的、我方馴獸師下面的[猛禽麻雀獸]",
                "选择要进化成的、我方驯兽师下方的[猛禽麻雀兽]",
        ),
    }
    bt19_060("BT19-060") {
        PLAY_RYO_GATE: PromptRef (
            "Play 1 [Ryo Akiyama] from your hand without paying the cost?",
                "自分の手札から[秋山遼]1枚をコストを支払わず登場させる？",
                "從我方手牌中，1 張[秋山遼]不需耗費消耗值即可登場？",
                "从我方的手牌中，不支付费用登场 1 张[秋山辽]？",
        ),
    }
    bt19_061("BT19-061") {
        PLACE_GATE: PromptRef (
            "Place 1 Digimon card with the [Xros Heart] or [Blue Flare] trait from your hand or trash under one of your Tamers?",
                "手札かトラッシュの特徴に[クロスハート]か[ブルーフレア]を持つデジモンカードを1枚、自分のテイマーの下に置く？",
                "將我方手牌或廢卡區中1張擁有「Xros Heart」或「Blue Flare」特徵的數碼寶貝卡置於我方馴獸師下面？",
                "将我方手牌或废弃区中1张拥有“Xros Heart”或“蓝色闪耀”特征的数码宝贝卡牌置于我方驯兽师下方？",
        ),
        PLACE_PICK: PromptRef (
            "Choose the Digimon card with the [Xros Heart] or [Blue Flare] trait to place under a Tamer",
                "自分のテイマーの下に置く特徴に[クロスハート]/[ブルーフレア]を持つデジモンカードを選ぶ",
                "選擇要置於我方馴獸師下面的擁有「Xros Heart」/「Blue Flare」特徵的數碼寶貝卡",
                "选择要置于我方驯兽师下方的拥有“Xros Heart”/“蓝色闪耀”特征的数码宝贝卡牌",
        ),
        PLACE_TAMER_PICK: PromptRef (
            "Choose one of your Tamers to place the Digimon under",
                "デジモンを下に置く自分のテイマーを1体選ぶ",
                "選擇要將數碼寶貝置於其下的我方馴獸師",
                "选择要将数码宝贝置于其下的我方驯兽师",
        ),
    }
    bt19_062("BT19-062") {
        TRASH_OPTION_PICK: PromptRef (
            "Choose 1 of your Option cards in the battle area to trash",
                "破棄するバトルエリアの自分のオプションカードを1枚選ぶ",
                "選擇要廢除的我方戰鬥區中 1 張行動卡",
                "选择要丢弃的我方战斗区中 1 张选项卡牌",
        ),
    }
