    bt18_022("BT18-022") {
        TRASH_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to trash its bottom 2 digivolution cards",
                "下から2枚の進化元を破棄する相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝，廢除其最下面 2 張進化元",
                "选择 1 只对方数码宝贝，丢弃其最下方 2 张进化源",
        ),
        JUMP_GATE: PromptRef (
            "Digivolve 1 of your Digimon or Tamers into a blue or red Digimon card with the [Hybrid] trait in your hand (digivolution cost reduced by 1)?",
                "自分のデジモン/テイマーを手札の特徴に[ハイブリッド体]を持つ青か赤のデジモンカードに支払う進化コスト-1で進化させる？",
                "讓 1 隻我方數碼寶貝或馴獸師耗費進化消耗值-1 進化成手牌中擁有「混合體」特徵的藍色或紅色數碼寶貝卡？",
                "让 1 只我方数码宝贝或驯兽师以需支付的进化费用-1 进化成手牌中拥有“混合体”特征的蓝色或红色数码宝贝卡牌？",
        ),
        JUMP_SOURCE_PICK: PromptRef (
            "Choose 1 of your Digimon or Tamers to digivolve",
                "進化させる自分のデジモン/テイマーを1体選ぶ",
                "選擇要進化的我方數碼寶貝或馴獸師 1 隻",
                "选择要进化的我方数码宝贝或驯兽师 1 只",
        ),
        JUMP_TARGET_PICK: PromptRef (
            "Choose the blue or red Digimon card with the [Hybrid] trait in your hand to digivolve into",
                "進化先の手札の特徴に[ハイブリッド体]を持つ青か赤のデジモンカードを選ぶ",
                "選擇要進化成的手牌中擁有「混合體」特徵的藍色或紅色數碼寶貝卡",
                "选择要进化成的手牌中拥有“混合体”特征的蓝色或红色数码宝贝卡牌",
        ),
        PLAY_TAMER_GATE: PromptRef (
            "Play 1 Tamer with inherited effects from this Digimon's digivolution cards without paying the cost?",
                "コストを支払わず、このデジモンの進化元から進化元効果を持つテイマーを1枚登場させる？",
                "不需耗費消耗值，從此數碼寶貝的進化元登場 1 張持有進化元效果的馴獸師？",
                "不支付费用，从此数码宝贝的进化源登场 1 张拥有进化源效果的驯兽师？",
        ),
        PLAY_TAMER_PICK: PromptRef (
            "Choose a Tamer with inherited effects from this Digimon's digivolution cards to play",
                "登場させる進化元効果を持つテイマーをこのデジモンの進化元から1枚選ぶ",
                "從此數碼寶貝的進化元選擇要登場的持有進化元效果的馴獸師",
                "从此数码宝贝的进化源选择要登场的拥有进化源效果的驯兽师",
        ),
    }
    bt18_023("BT18-023") {
        GROUP_AQUA_OR_SEA: HeadingRef (
            "Digimon card with [Aqua] or [Sea Animal] in any of its traits",
                "特徴に「水棲」を含むデジモンカード",
                "含有「水棲」特徵的數碼寶貝卡",
                "特征中包含“水栖”的数码宝贝卡牌",
        ),
        ADD_PICK: PromptRef (
            "Choose 1 revealed Digimon card with [Aqua] or [Sea Animal] in any of its traits to add to hand or place as one of your blue Digimon's bottom digivolution card",
                "オープンした特徴に「水棲」を含むデジモンカード1枚を選び、手札に加えるか青の自分のデジモンの進化元の下に置く",
                "選擇翻開的 1 張含有「水棲」特徵的數碼寶貝卡，加入手牌或放置在我方藍色數碼寶貝的進化元下面",
                "选择翻开的 1 张特征中包含“水栖”的数码宝贝卡牌，加入手牌或置于我方蓝色数码宝贝的进化源最下方",
        ),
        DEST_MODE: PromptRef (
            "Add the chosen card to your hand, or place it as one of your blue Digimon's bottom digivolution card?",
                "選んだカードを手札に加える、それとも青の自分のデジモンの進化元の下に置く？",
                "將選擇的卡片加入手牌，或放置在我方藍色數碼寶貝的進化元下面？",
                "将选择的卡牌加入手牌，或置于我方蓝色数码宝贝的进化源最下方？",
        ),
        HOST_PICK: PromptRef (
            "Choose 1 of your blue Digimon to place the card under as its bottom digivolution card",
                "カードを進化元の下に置く青の自分のデジモン1体を選ぶ",
                "選擇要將卡片放置在其進化元下面的我方 1 隻藍色數碼寶貝",
                "选择要将卡牌置于其进化源最下方的我方 1 只蓝色数码宝贝",
        ),
        MODE_ADD_TO_HAND: PromptRef (
            "Add to hand", "手札に加える", "加入手牌", "加入手牌",
        ),
        MODE_PLACE_UNDER: PromptRef (
            "Place as one of your blue Digimon's bottom digivolution card",
                "青の自分のデジモンの進化元の下に置く",
                "放置在我方藍色數碼寶貝的進化元下面",
                "置于我方蓝色数码宝贝的进化源最下方",
        ),
        RETURN_PICK: PromptRef (
            "Choose 1 level 3 Digimon to return to the hand",
                "手札に戻すLv.3のデジモンを1体選ぶ",
                "選擇要放回手牌的 1 隻 Lv.3 數碼寶貝",
                "选择要放回到手牌中的 1 只 Lv.3 数码宝贝",
        ),
    }
    bt18_024("BT18-024") {
        RETURN_PICK: PromptRef (
            "Choose 1 of your opponent's level 4 or lower Digimon to return to the hand",
                "手札に戻す相手のLv.4以下のデジモンを1体選ぶ",
                "選擇要放回手牌的 1 隻對方 Lv.4以下的數碼寶貝",
                "选择要放回到其手牌中的 1 只对方等级不高于Lv.4的数码宝贝",
        ),
        PLACE_PICK: PromptRef (
            "Choose the blue level 3 Digimon card in your hand to place as this Digimon's bottom digivolution card",
                "このデジモンの進化元の下に置く、自分の手札の青のLv.3のデジモンカードを1枚選ぶ",
                "選擇要放置在此數碼寶貝進化元下面的我方手牌中藍色 Lv.3數碼寶貝卡",
                "选择要置于此数码宝贝进化源最下方的我方手牌中 Lv.3的蓝色数码宝贝卡牌",
        ),
        INH_RETURN_PICK: PromptRef (
            "Choose 1 level 3 Digimon to return to the hand",
                "手札に戻すLv.3のデジモンを1体選ぶ",
                "選擇要放回手牌的 1 隻 Lv.3數碼寶貝",
                "选择要放回到手牌中的 1 只 Lv.3数码宝贝",
        ),
    }
    bt18_025("BT18-025") {
        RESTRICT_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with no digivolution cards that can't suspend until the end of their turn",
                "相手のターン終了まで、レストできなくする相手の進化元のないデジモンを1体選ぶ",
                "選擇 1 隻對方沒有進化元的數碼寶貝，直到對方回合結束無法休息",
                "选择 1 只对方没有进化源的数码宝贝，直到对方的回合结束无法转换为休息状态",
        ),
    }
    bt18_026("BT18-026") {
        HAND_MAIN_GATE: PromptRef (
            "Place 1 [Kumamon] and 1 [Korikakumon] from your trash under 1 of your blue or red Tamers to digivolve it into this card for a digivolution cost of 3, ignoring digivolution requirements?",
                "自分のトラッシュの「チャックモン」1枚と「ブリザーモン」1枚を自分の青か赤のテイマー1体の下に置いて、そのテイマーを進化条件を無視して進化コスト3でこのカードに進化させる？",
                "將我方廢卡區的 1 張「冰熊獸」與 1 張「巴撒獸」置於我方 1 隻藍色或紅色馴獸師下面，使其無視進化條件、耗費進化消耗值 3 進化成這張卡片？",
                "将我方废弃区的 1 张“冰熊兽”与 1 张“暴雪兽”置于我方 1 张蓝色或红色驯兽师下方，使其无视进化条件、以需支付的进化费用 3 进化成此卡牌？",
        ),
        HOST_PICK: PromptRef (
            "Choose 1 of your blue or red Tamers to place [Kumamon] and [Korikakumon] under and digivolve",
                "[チャックモン]と[ブリザーモン]を下に置いて進化させる、自分の青か赤のテイマーを1体選ぶ",
                "選擇要將「冰熊獸」與「巴撒獸」置於其下並進化的我方 1 隻藍色或紅色馴獸師",
                "选择要将“冰熊兽”与“暴雪兽”置于其下并进化的我方 1 张蓝色或红色驯兽师",
        ),
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with no digivolution cards to delete",
                "消滅する進化元のない相手のデジモンを1体選ぶ",
                "選擇要消滅的 1 隻沒有進化元的對方數碼寶貝",
                "选择要消灭的 1 只没有进化源的对方数码宝贝",
        ),
    }
    bt18_027("BT18-027") {
        PLAY_GATE: PromptRef (
            "Play 1 blue level 3 Digimon card or 1 Tamer card from this Digimon's digivolution cards without paying the cost?",
                "このデジモンの進化元から青のLv.3デジモンカードかテイマーカードを1枚コストを支払わず登場させる？",
                "從此數碼寶貝的進化元中，不需耗費消耗值登場 1 張藍色 Lv.3數碼寶貝卡或 1 張馴獸師卡？",
                "从此数码宝贝的进化源中，不支付费用登场 1 张 Lv.3的蓝色数码宝贝卡牌或 1 张驯兽师卡牌？",
        ),
        PLAY_PICK: PromptRef (
            "Choose 1 blue level 3 Digimon card or 1 Tamer card in this Digimon's digivolution cards to play without paying the cost",
                "このデジモンの進化元からコストを支払わずに登場させる、青のLv.3のデジモンカード1枚かテイマーカード1枚を選ぶ",
                "選擇此數碼寶貝進化元中，要不需耗費消耗值登場的 1 張藍色 Lv.3數碼寶貝卡或 1 張馴獸師卡",
                "选择此数码宝贝进化源中，要不支付费用登场的 1 张 Lv.3的蓝色数码宝贝卡牌或 1 张驯兽师卡牌",
        ),
    }
    bt18_028("BT18-028") {
        PLAY_GATE: PromptRef (
            "Play 1 level 4 or lower Digimon card with the [Mammal], [Ice-Snow] or [Hybrid] trait from this Digimon's digivolution cards without paying the cost?",
                "このデジモンの進化元から、特徴に[哺乳類型]/[氷雪型]/[ハイブリッド体]を持つLv.4以下のデジモンカードを1枚コストを支払わず登場させる？",
                "從此數碼寶貝的進化元中，不需耗費消耗值登場 1 張擁有「哺乳類型」/「冰雪型」/「混合體」特徵Lv.4以下的數碼寶貝卡？",
                "从此数码宝贝的进化源中，不支付费用登场 1 张拥有“哺乳类型”/“冰雪型”/“混合体”特征且等级不高于Lv.4的数码宝贝卡牌？",
        ),
        PLAY_PICK: PromptRef (
            "Choose the level 4 or lower digivolution card to play as a new Digimon without paying the cost",
                "新しいデジモンとしてコストを支払わず登場させるLv.4以下の進化元を選ぶ",
                "選擇要不需耗費消耗值登場為新數碼寶貝的Lv.4以下進化元",
                "选择要不支付费用登场为新数码宝贝的等级不高于Lv.4的进化源",
        ),
    }
    bt18_029("BT18-029") {
        RETURN_OPP_PICK: PromptRef (
            "Choose 1 of your opponent's level 4 or lower Digimon to return to the hand (for each of your other Digimon, add 1 to the level this effect can choose)",
                "手札に戻すLv.4以下の相手のデジモン1体を選ぶ（他の自分のデジモン1体ごとに、この効果で選べるLv.+1）",
                "選擇要放回手牌的對方 1 隻 Lv.4 以下數碼寶貝（我方每有 1 隻其他數碼寶貝，使用此效果可以選擇的 Lv.+1）",
                "选择要放回到其手牌中的对方 1 只等级不高于 Lv.4 的数码宝贝（我方场上每存在 1 只其它数码宝贝，通过此效果可以选择的 Lv.数值+1）",
        ),
        LEAVE_GATE: PromptRef (
            "From this Digimon's digivolution cards, return to the hand or play without paying the cost 1 level 4 or lower blue Digimon card?",
                "このデジモンの進化元から、青のLv.4以下のデジモンカード1枚を手札に戻すかコストを支払わずに登場させる？",
                "從此數碼寶貝的進化元中，將 1 張藍色 Lv.4 以下數碼寶貝卡放回手牌，或不需耗費消耗值登場？",
                "从此数码宝贝的进化源中，将 1 张等级不高于 Lv.4 的蓝色数码宝贝卡牌放回到手牌中，或不支付费用登场？",
        ),
        LEAVE_PICK: PromptRef (
            "Choose 1 level 4 or lower blue Digimon card from this Digimon's digivolution cards",
                "このデジモンの進化元から、青のLv.4以下のデジモンカード1枚を選ぶ",
                "從此數碼寶貝的進化元中選擇 1 張藍色 Lv.4 以下數碼寶貝卡",
                "从此数码宝贝的进化源中选择 1 张等级不高于 Lv.4 的蓝色数码宝贝卡牌",
        ),
        LEAVE_MODE: PromptRef (
            "Return the card to the hand, or play it without paying the cost?",
                "そのカードを手札に戻す、それともコストを支払わずに登場させる？",
                "將該張卡片放回手牌，還是不需耗費消耗值即可登場？",
                "将该卡牌放回到手牌中，还是不支付费用登场？",
        ),
        MODE_RETURN_TO_HAND: PromptRef (
            "Return to hand", "手札に戻す", "放回手牌", "放回手牌",
        ),
        MODE_PLAY_FREE: PromptRef (
            "Play without paying the cost",
                "コストを支払わずに登場する",
                "不需耗費消耗值即可登場",
                "不支付费用登场",
        ),
    }
    bt18_030("BT18-030") {
        GROUP_YELLOW_DATA: HeadingRef (
            "yellow card with the [Data] trait",
                "特徴に「データ種」を持つ黄のカード",
                "擁有「數據種」特徵的黃色卡片",
                "拥有“数据种”特征的黄色卡牌",
        ),
        GROUP_WITCHELNY: HeadingRef (
            "card with the [Witchelny] trait",
                "特徴に「ウィッチェルニー」を持つカード",
                "擁有「威徹爾尼」特徵的卡片",
                "拥有“威彻尔尼”特征的卡牌",
        ),
        ADD_YELLOW_DATA: PromptRef (
            "Add 1 revealed yellow card with the [Data] trait to your hand",
                "オープンしたカードから、特徴に[データ種]を持つ黄色のカードを1枚手札に加える",
                "從翻開的卡片中將 1 張擁有「數據種」特徵的黃色卡片加入手牌",
                "从翻开的卡牌中将 1 张拥有“数据种”特征的黄色卡牌加入手牌",
        ),
        ADD_WITCHELNY: PromptRef (
            "Add 1 revealed card with the [Witchelny] trait to your hand",
                "オープンしたカードから、特徴に[ウィッチェルニー]を持つカードを1枚手札に加える",
                "從翻開的卡片中將 1 張擁有「威徹爾尼」特徵的卡片加入手牌",
                "从翻开的卡牌中将 1 张拥有“威彻尔尼”特征的卡牌加入手牌",
        ),
        PREVENT_GATE: PromptRef (
            "Trash your top security card to prevent this Digimon from leaving the battle area?",
                "自分のセキュリティを上から1枚破棄して、このデジモンがバトルエリアを離れるのを防ぐ？",
                "從我方安全區最上面廢除 1 張卡片，使此數碼寶貝不離開戰鬥區？",
                "丢弃我方安防区最上方的 1 张卡牌，使此数码宝贝不离开战斗区？",
        ),
    }
    bt18_031("BT18-031") {
        GROUP_HYBRID_OR_TEN_WARRIORS: HeadingRef (
            "card with the [Hybrid] or [Ten Warriors] trait",
                "特徴に「ハイブリッド体」/「十闘士」を持つカード",
                "擁有「混合體」/「十鬥士」特徵的卡片",
                "拥有“混合体”/“十斗士”特征的卡牌",
        ),
        GROUP_YELLOW_TAMER_WITH_INHERITED: HeadingRef (
            "yellow Tamer card with inherited effects",
                "進化元効果を持つ黄のテイマーカード",
                "持有進化元效果的黃色馴獸師卡",
                "拥有进化源效果的黄色驯兽师卡牌",
        ),
        ADD_HYBRID: PromptRef (
            "Add 1 revealed card with the [Hybrid] or [Ten Warriors] trait to your hand",
                "オープンしたカードから、特徴に[ハイブリッド体]か[十闘士]を持つカードを1枚手札に加える",
                "從翻開的卡片中將 1 張擁有「混合體」或「十鬥士」特徵的卡片加入手牌",
                "从翻开的卡牌中将1张拥有“混合体”或“十斗士”特征的卡牌加入手牌",
        ),
        ADD_TAMER: PromptRef (
            "Add 1 revealed yellow Tamer card with inherited effects to your hand",
                "オープンしたカードから、進化元効果を持つ黄色のテイマーカードを1枚手札に加える",
                "從翻開的卡片中將 1 張持有進化元效果的黃色馴獸師卡加入手牌",
                "从翻开的卡牌中将1张拥有进化源效果的黄色驯兽师卡牌加入手牌",
        ),
    }
    bt18_032("BT18-032") {
        DEBUFF_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to get -2000 DP for the turn",
                "このターンの間DP-2000する相手のデジモンを1体選ぶ",
                "選擇對方 1 隻數碼寶貝在這個回合 DP值-2000",
                "选择对方 1 只数码宝贝在本回合 DP-2000",
        ),
    }
    bt18_033("BT18-033") {
        HAND_MAIN_GATE: PromptRef (
            "Return 1 [Three Great Angels]-trait Digimon card from your trash to the bottom of your deck to play this card into the breeding area without paying the cost?",
                "トラッシュの特徴に「三大天使」を持つデジモンカード1枚をデッキの下に戻して、このカードをコストを支払わずに育成エリアに登場させる？",
                "將廢卡區 1 張擁有「三大天使」特徵的數碼寶貝卡放回卡組下面，使此卡片不需耗費消耗值即可登場到育成區？",
                "将废弃区 1 张拥有「三大天使」特征的数码宝贝卡牌放回卡组最下方，使此卡牌不支付费用登场到养成区？",
        ),
        COST_PICK: PromptRef (
            "Choose 1 [Three Great Angels]-trait Digimon card in your trash to return to the bottom of the deck (cost)",
                "コストとしてデッキの下に戻す、自分のトラッシュの特徴に[三大天使]を持つデジモンカードを1枚選ぶ",
                "選擇要作為費用放回卡組下面的我方廢卡區 1 張擁有「三大天使」特徵的數碼寶貝卡",
                "选择要作为费用放回到卡组最下方的我方废弃区 1 张拥有“三大天使”特征的数码宝贝卡牌",
        ),
    }
    bt18_034("BT18-034") {
        TRASH_HAND_GATE: PromptRef (
            "Trash 1 card from your hand? (Your opponent may then trash their top security card; if this effect didn't trash their security card, ＜Recovery +1 ≪Deck≫＞)",
                "手札を1枚破棄する？（その後、相手は自身のセキュリティを上から1枚破棄できる。この効果で破棄しなかったなら≪リカバリー+1《デッキ》≫）",
                "廢除手牌 1 張？（之後對方可從自身安全區最上面廢除1張卡片；若以此效果沒有廢除則《復活+1《卡組》》）",
                "丢弃手牌 1 张？（之后对方可丢弃其安防区最上方的1张卡牌；若通过此效果没有丢弃则《恢复+1〈卡组〉》）",
        ),
        TRASH_HAND_PICK: PromptRef (
            "Choose 1 card in your hand to trash (cost)",
                "コストとして破棄する手札を1枚選ぶ",
                "選擇要廢除的 1 張手牌（費用）",
                "选择要丢弃的 1 张手牌（费用）",
        ),
        OPP_TRASH_GATE: PromptRef (
            "You may trash your top security card (if you don't, your opponent ＜Recovery +1 ≪Deck≫＞)",
                "セキュリティの一番上を1枚破棄できる（しなければ、相手は≪リカバリー+1《デッキ》≫）",
                "你可廢除安全區最上面 1 張（若不廢除，對方《復活+1《卡組》》）",
                "你可丢弃安防区最上方 1 张（若不丢弃，对方《恢复+1〈卡组〉》）",
        ),
        CHAOS_GATE: PromptRef (
            "Place 1 of your level 6 Digimon as the top security card to have this Digimon digivolve into [Lucemon: Chaos Mode] in your trash without paying the cost?",
                "自分のLv.6デジモンを1体セキュリティの上に置いて、このデジモンを自分のトラッシュの[ルーチェモン：フォールダウンモード]にコストを支払わず進化させることができる？",
                "將我方1隻Lv.6的數碼寶貝置於安全區上面，此數碼寶貝可不需耗費消耗值進化成我方廢卡區中的「光明獸：墮落形態」？",
                "将我方1只Lv.6的数码宝贝置于安防区最上方，可以不支付费用将此数码宝贝进化成我方废弃区中的“光明兽：堕落形态”？",
        ),
        CHAOS_PICK: PromptRef (
            "You may choose a [Lucemon: Chaos Mode] in your trash to digivolve into without paying the cost",
                "コストを支払わず進化するトラッシュの[ルーチェモン：フォールダウンモード]を選べる",
                "可選擇廢卡區中的「光明獸：墮落形態」，不需耗費消耗值進化",
                "可选择废弃区中的“光明兽：堕落形态”，不支付费用进化",
        ),
        CHAOS_COST_PICK: PromptRef (
            "Choose 1 of your level 6 Digimon to place as the top security card (cost)",
                "コストとしてセキュリティの一番上に置く自分のLv.6デジモンを1体選ぶ",
                "選擇要作為費用置於安全區上面的我方 Lv.6 數碼寶貝",
                "选择要作为费用置于安防区最上方的我方 Lv.6 数码宝贝",
        ),
    }
    bt18_035("BT18-035") {
        DEBUFF_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to get -2000 DP for the turn",
                "このターンの間DP-2000する相手のデジモンを1体選ぶ",
                "選擇對方 1 隻數碼寶貝在這個回合 DP值-2000",
                "选择对方 1 只数码宝贝在本回合 DP-2000",
        ),
    }
    bt18_036("BT18-036") {
        TRASH_GATE: PromptRef (
            "Trash your top security card to ＜Draw 1＞ and gain 1 memory?",
                "自分のセキュリティを上から1枚破棄して、≪1ドロー≫し、メモリー+1？",
                "從我方安全區最上面廢除 1 張卡片，並《1抽》、記憶體+1？",
                "丢弃我方安防区最上方的 1 张卡牌，并《抽1张卡》，且内存值+1？",
        ),
        PREVENT_GATE: PromptRef (
            "Trash your top security card to prevent this Digimon from leaving the battle area?",
                "自分のセキュリティを上から1枚破棄して、このデジモンがバトルエリアを離れるのを防ぐ？",
                "從我方安全區最上面廢除 1 張卡片，使此數碼寶貝不離開戰鬥區？",
                "丢弃我方安防区最上方的 1 张卡牌，使此数码宝贝不离开战斗区？",
        ),
    }
    bt18_037("BT18-037") {
        SEARCH_PROMPT: PromptRef (
            "You may add 1 card with the [Hybrid] or [Ten Warriors] trait from your security to your hand",
                "自分のセキュリティから特徴に[ハイブリッド体]か[十闘士]を持つカードを1枚手札に加えられる",
                "可從我方安全區將1張擁有「混合體」或「十鬥士」特徵的卡片加入手牌",
                "可以从我方安防区将1张拥有“混合体”或“十斗士”特征的卡牌加入手牌",
        ),
    }
    bt18_038("BT18-038") {
        PLACE_PICK: PromptRef (
            "Choose 1 Digimon card with the [Angel], [Archangel] or [Three Great Angels] trait from your hand to place as the bottom security card",
                "自分の手札から、セキュリティの下に置く特徴に「天使型」か「大天使型」か「三大天使」を持つデジモンカード1枚を選ぶ",
                "選擇我方手牌中要放置在安全區下面的 1 張擁有「天使型」或「大天使型」或「三大天使」特徵的數碼寶貝卡",
                "选择我方手牌中要置于安防区最下方的 1 张拥有“天使型”或“大天使型”或“三大天使”特征的数码宝贝卡牌",
        ),
    }
    bt18_039("BT18-039") {
        TRASH_GATE: PromptRef (
            "Trash your top security card to change 1 Digimon's original DP to 6000 until the end of your opponent's turn?",
                "自分のセキュリティを上から1枚破棄して、相手のターン終了まで、デジモン1体の元々のDPを6000に変更する？",
                "從我方安全區最上面廢除 1 張卡片，使 1 隻數碼寶貝的原始DP值在對方回合結束前變更成6000？",
                "丢弃我方安防区最上方的 1 张卡牌，直到对方的回合结束为止，将 1 只数码宝贝原本的DP变更为6000？",
        ),
        TARGET_PICK: PromptRef (
            "Choose 1 Digimon; its original DP becomes 6000 until the end of your opponent's turn",
                "相手のターン終了まで元々のDPを6000にするデジモンを1体選ぶ",
                "選擇 1 隻數碼寶貝，其原始DP值在對方回合結束前變更成6000",
                "选择 1 只数码宝贝，直到对方的回合结束为止，其原本的DP变更为6000",
        ),
        UNSUSPEND_GATE: PromptRef (
            "Unsuspend this Digimon?",
                "このデジモンをアクティブにする？",
                "使此數碼寶貝置為活動狀態？",
                "使此数码宝贝转换为活跃状态？",
        ),
    }
    bt18_040("BT18-040") {
        COST_GATE: PromptRef (
            "Trash your top security card to give 1 of your opponent's Digimon -6000 DP until the end of your opponent's turn?",
                "自分のセキュリティを上から1枚破棄して、相手のターン終了まで相手のデジモン1体をDP-6000する？",
                "從我方安全區最上面廢除1張卡片，使對方1隻數碼寶貝在對方回合結束前DP值-6000？",
                "丢弃我方安防区最上方的1张卡牌，使对方1只数码宝贝直到对方的回合结束为止DP-6000？",
        ),
        TARGET_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to get -6000 DP until the end of their turn",
                "相手のターン終了までDP-6000する相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝，使其DP值-6000直到對方回合結束",
                "选择 1 只对方数码宝贝，使其DP-6000直到对方的回合结束",
        ),
    }
    bt18_041("BT18-041") {
        SEC_ATTACK_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to give ＜Security A. -2＞ until the end of their turn",
                "相手のターン終了まで≪Sアタック-2≫を与える相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝，賦予《S攻擊-2》直到對方回合結束",
                "选择 1 只对方数码宝贝，赋予《安防攻击-2》直到对方的回合结束",
        ),
        DEDIGIVOLVE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to ＜De-Digivolve 1＞",
                "≪退化1≫する相手のデジモンを1体選ぶ",
                "選擇 1 隻要進行《退化1》的對方數碼寶貝",
                "选择 1 只要进行《退化1》的对方数码宝贝",
        ),
    }
    bt18_042("BT18-042") {
        PLACE_GATE: PromptRef (
            "Place 1 Digimon card from this Digimon's digivolution cards as the bottom security card, then delete all opponent Digimon of that level?",
                "このデジモンの進化元からデジモンカードを1枚セキュリティの下に置き、置いたカードと同じLv.の相手のデジモン全てを消滅させる？",
                "從此數碼寶貝的進化元將 1 張數碼寶貝卡放置在安全區下面，消滅全數Lv.和放置的卡片相同的對方數碼寶貝？",
                "从此数码宝贝的进化源将 1 张数码宝贝卡牌置于安防区最下方，消灭所有与被放置卡牌Lv.数值相同的对方数码宝贝？",
        ),
        PLACE_PICK: PromptRef (
            "Choose 1 Digimon card from this Digimon's digivolution cards to place as the bottom security card",
                "セキュリティの下に置く、このデジモンの進化元のデジモンカードを1枚選ぶ",
                "選擇要置於安全區下面的、此數碼寶貝進化元中的 1 張數碼寶貝卡",
                "选择要置于安防区最下方的、此数码宝贝进化源中的 1 张数码宝贝卡牌",
        ),
        UNSUSPEND_GATE: PromptRef (
            "Add your top security card to the hand to unsuspend this Digimon?",
                "自分のセキュリティを上から1枚手札に加えて、このデジモンをアクティブにする？",
                "從我方安全區最上面將 1 張卡片加入手牌，並將此數碼寶貝置為活動狀態？",
                "将我方安防区最上方的 1 张卡牌加入手牌，并将此数码宝贝转换为活跃状态？",
        ),
    }
    bt18_044("BT18-044") {
        PLACE_GATE: PromptRef (
            "Place 1 Digimon card with the [Royal Base] trait from your hand face up as the bottom security card to add your top security card to the hand?",
                "自分の手札から特徴に「ローヤルベース」を持つデジモンカード1枚をセキュリティの下に表向きで置いて、自分のセキュリティを上から1枚手札に加える？",
                "將我方手牌中 1 張擁有「皇家基地」特徵的數碼寶貝卡正面朝上放置在安全區下面，並從我方安全區最上面將 1 張卡片加入手牌？",
                "将我方手牌中 1 张拥有“皇家基地”特征的数码宝贝卡牌正面朝上置于安防区最下方，并将我方安防区最上方的 1 张卡牌加入手牌？",
        ),
        PLACE_PICK: PromptRef (
            "Choose 1 Digimon card with the [Royal Base] trait from your hand to place face up as the bottom security card",
                "自分の手札から、セキュリティの下に表向きで置く特徴に「ローヤルベース」を持つデジモンカード1枚を選ぶ",
                "選擇我方手牌中 1 張擁有「皇家基地」特徵的數碼寶貝卡，正面朝上放置在安全區下面",
                "选择我方手牌中 1 张拥有“皇家基地”特征的数码宝贝卡牌，正面朝上置于安防区最下方",
        ),
    }
    bt18_047("BT18-047") {
        SUSPEND_GATE: PromptRef (
            "Suspend 1 of your green Digimon to suspend 1 of your opponent's Digimon or Tamers?",
                "自分の緑のデジモン1体をレストさせて、相手のデジモン/テイマー1体をレストさせる？",
                "使我方 1 隻綠色數碼寶貝休息，使對方 1 隻數碼寶貝或馴獸師休息？",
                "将我方 1 只绿色数码宝贝转换为休息状态，将对方 1 只数码宝贝或驯兽师转换为休息状态？",
        ),
        SUSPEND_GREEN_PICK: PromptRef (
            "Choose 1 of your green Digimon to suspend (the cost)",
                "コストとしてレストさせる自分の緑のデジモンを1体選ぶ",
                "選擇 1 隻要使其休息的我方綠色數碼寶貝（代價）",
                "选择 1 只要转换为休息状态的我方绿色数码宝贝（代价）",
        ),
        SUSPEND_OPP_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon or Tamers to suspend",
                "レストさせる相手のデジモンかテイマーを1体選ぶ",
                "選擇要使其休息的對方數碼寶貝或馴獸師 1 隻",
                "选择要转换为休息状态的对方数码宝贝或驯兽师 1 只",
        ),
        INH_SUSPEND_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to suspend",
                "レストさせる相手のデジモンを1体選ぶ",
                "選擇要使其休息的對方數碼寶貝 1 隻",
                "选择要转换为休息状态的对方数码宝贝 1 只",
        ),
    }
    bt18_048("BT18-048") {
        SUSPEND_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to suspend",
                "レストさせる相手のデジモンを1体選ぶ",
                "選擇要使其休息的對方數碼寶貝 1 隻",
                "选择要转换为休息状态的对方数码宝贝 1 只",
        ),
        JUMP_GATE: PromptRef (
            "Digivolve 1 of your Digimon or Tamers into a green or red Digimon card with the [Hybrid] trait in your hand (digivolution cost −1)?",
                "自分のデジモン/テイマー1体を手札の特徴に[ハイブリッド体]を持つ緑か赤のデジモンカードに進化コスト-1で進化させる？",
                "讓我方 1 隻數碼寶貝或馴獸師以進化消耗值-1進化成手牌中擁有「混合體」特徵的綠色或紅色數碼寶貝卡？",
                "让我方 1 只数码宝贝或驯兽师以进化费用-1进化成手牌中拥有“混合体”特征的绿色或红色数码宝贝卡牌？",
        ),
        JUMP_SOURCE_PICK: PromptRef (
            "Choose 1 of your Digimon or Tamers to digivolve",
                "進化させる自分のデジモン/テイマーを1体選ぶ",
                "選擇要進化的我方數碼寶貝或馴獸師 1 隻",
                "选择要进化的我方数码宝贝或驯兽师 1 只",
        ),
        JUMP_TARGET_PICK: PromptRef (
            "Choose the green or red Digimon card with the [Hybrid] trait in your hand to digivolve into",
                "進化先の手札の特徴に[ハイブリッド体]を持つ緑か赤のデジモンカードを選ぶ",
                "選擇要進化成的手牌中擁有「混合體」特徵的綠色或紅色數碼寶貝卡",
                "选择要进化成的手牌中拥有“混合体”特征的绿色或红色数码宝贝卡牌",
        ),
        PLAY_TAMER_GATE: PromptRef (
            "Play 1 Tamer card with inherited effects from this Digimon's digivolution cards without paying the cost?",
                "コストを支払わずに、このデジモンの進化元から進化元効果を持つテイマーカードを1枚登場させる？",
                "不需耗費消耗值，從此數碼寶貝的進化元登場 1 張持有進化元效果的馴獸師卡？",
                "不支付费用，从此数码宝贝的进化源登场 1 张拥有进化源效果的驯兽师卡牌？",
        ),
        PLAY_TAMER_PICK: PromptRef (
            "Choose a Tamer card with inherited effects from this Digimon's digivolution cards to play",
                "登場させる進化元効果を持つテイマーカードをこのデジモンの進化元から1枚選ぶ",
                "從此數碼寶貝的進化元選擇要登場的持有進化元效果的馴獸師卡",
                "从此数码宝贝的进化源选择要登场的拥有进化源效果的驯兽师卡牌",
        ),
    }
    bt18_049("BT18-049") {
        BUFF_PICK: PromptRef (
            "Choose 1 of your Digimon to get +3000 DP until the end of your opponent's turn",
                "相手のターン終了までDP+3000する自分のデジモンを1体選ぶ",
                "選擇 1 隻我方數碼寶貝，使其DP值+3000 直到對方回合結束",
                "选择 1 只我方数码宝贝，使其DP+3000 直到对方的回合结束",
        ),
    }
    bt18_050("BT18-050") {
        UNSUSPEND_PICK: PromptRef (
            "Choose 1 of your level 4 or lower Digimon with [Plant] or [Vegetation] in any of its traits to unsuspend",
                "アクティブにする特徴に「植物型」を含むLv.4以下の自分のデジモンを1体選ぶ",
                "選擇 1 隻要置為活動狀態的我方含有「植物型」特徵 Lv.4 以下的數碼寶貝",
                "选择 1 只要转换为活跃状态的我方特征中包含“植物型”且等级不高于 Lv.4 的数码宝贝",
        ),
        INH_SUSPEND_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to suspend",
                "レストさせる相手のデジモンを1体選ぶ",
                "選擇要使其休息的對方數碼寶貝 1 隻",
                "选择要转换为休息状态的对方数码宝贝 1 只",
        ),
    }
    bt18_052("BT18-052") {
        DEDIGIVOLVE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to ＜De-Digivolve 1＞ (per your face-up security card)",
                "≪退化1≫する相手のデジモンを1体選ぶ（自分の表向きのセキュリティ1枚につき）",
                "選擇 1 隻要進行《退化1》的對方數碼寶貝（我方安全區每有1張正面朝上的卡片）",
                "选择 1 只要进行《退化1》的对方数码宝贝（我方每持有1张正面朝上的安防卡牌）",
        ),
    }
    bt18_053("BT18-053") {
        HAND_MAIN_GATE: PromptRef (
            "Place 1 [Kazemon] and 1 [Zephyrmon] from your trash under 1 of your green or red Tamers to digivolve it into this card for a digivolution cost of 3, ignoring digivolution requirements?",
                "自分のトラッシュの「フェアリモン」1枚と「シューツモン」1枚を自分の緑か赤のテイマー1体の下に置いて、そのテイマーを進化条件を無視して進化コスト3でこのカードに進化させる？",
                "將我方廢卡區的 1 張「仙女獸」與 1 張「和風獸」置於我方 1 隻綠色或紅色馴獸師下面，使其無視進化條件、耗費進化消耗值 3 進化成這張卡片？",
                "将我方废弃区的 1 张“仙女兽”与 1 张“和风兽”置于我方 1 张绿色或红色驯兽师下方，使其无视进化条件、以需支付的进化费用 3 进化成此卡牌？",
        ),
        TAMER_PICK: PromptRef (
            "Choose 1 of your green or red Tamers to place [Kazemon] + [Zephyrmon] under and digivolve into JetSilphymon",
                "「フェアリモン」と「シューツモン」を下に置いて「ジェットシルフィーモン」に進化させる、緑か赤の自分のテイマーを1体選ぶ",
                "選擇我方 1 隻綠色或紅色馴獸師，於其下置入「仙女獸」和「和風獸」並進化成「噴射風靈獸」",
                "选择我方 1 张绿色或红色驯兽师，于其下置入“仙女兽”和“和风兽”并进化成“喷射西尔芙兽”",
        ),
        SUSPEND_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon or Tamers to suspend (it can't unsuspend until end of their turn)",
                "レストさせる相手のデジモンかテイマーを1体選ぶ（相手のターン終了時までアクティブにならない）",
                "選擇 1 隻要使其休息的對方數碼寶貝或馴獸師（其無法為活動狀態直到對方回合結束）",
                "选择 1 只要转换为休息状态的对方数码宝贝或驯兽师（其无法转换为活跃状态直到对方的回合结束）",
        ),
    }
    bt18_054("BT18-054") {
        LEAVE_GATE: PromptRef (
            "Play 1 level 4 or lower Digimon card with the [Hybrid] trait or [Avian], [Bird] or [Fairy] in any of its traits from this Digimon's digivolution cards without paying the cost?",
                "コストを支払わず、このデジモンの進化元から、特徴に「鳥」/「妖精」を含むか「ハイブリッド体」を持つLv.4以下のデジモンカード1枚を登場させる？",
                "不需耗費消耗值，從此數碼寶貝的進化元登場 1 張含有「鳥」/「妖精」特徵或擁有「混合體」特徵、Lv.4以下的數碼寶貝卡？",
                "不支付费用，从此数码宝贝的进化源登场 1 张特征中包含“鸟”/“妖精”或拥有“混合体”特征且等级不高于Lv.4的数码宝贝卡牌？",
        ),
        LEAVE_PICK: PromptRef (
            "Choose the level 4 or lower Digimon card with the [Hybrid] trait or [Avian], [Bird] or [Fairy] in any of its traits in this Digimon's digivolution cards to play without paying the cost",
                "コストを支払わずに登場させる、特徴に「鳥」/「妖精」を含むか「ハイブリッド体」を持つLv.4以下の進化元のデジモンカードを選ぶ",
                "選擇要不需耗費消耗值登場的、含有「鳥」/「妖精」特徵或擁有「混合體」特徵、Lv.4以下的進化元數碼寶貝卡",
                "选择要不支付费用登场的、特征中包含“鸟”/“妖精”或拥有“混合体”特征且等级不高于Lv.4的进化源数码宝贝卡牌",
        ),
    }
    bt18_055("BT18-055") {
        LEAVE_GATE: PromptRef (
            "From this Digimon's digivolution cards, return to the hand or play without paying the cost 1 level 4 or lower green Digimon card?",
                "このデジモンの進化元から、Lv.4以下の緑のデジモンカードを手札に戻すかコストを支払わず登場させる？",
                "從此數碼寶貝的進化元中，將1張綠色Lv.4以下的數碼寶貝卡放回手牌，或不需耗費消耗值登場？",
                "从此数码宝贝的进化源中，将1张等级不高于Lv.4的绿色数码宝贝卡牌放回手牌，或不支付费用登场？",
        ),
        LEAVE_PICK: PromptRef (
            "Choose the level 4 or lower green digivolution card",
                "Lv.4以下の緑の進化元を1枚選ぶ",
                "選擇Lv.4以下綠色進化元 1 張",
                "选择等级不高于Lv.4的绿色进化源 1 张",
        ),
        LEAVE_MODE: PromptRef (
            "Return the card to the hand, or play it without paying the cost?",
                "そのカードを手札に戻す、それともコストを支払わずに登場させる？",
                "將該卡放回手牌，還是不需耗費消耗值即可登場？",
                "将该卡放回手牌，还是不支付费用登场？",
        ),
        MODE_RETURN_TO_HAND: PromptRef (
            "Return to hand", "手札に戻す", "放回手牌", "放回手牌",
        ),
        MODE_PLAY_FREE: PromptRef (
            "Play without paying the cost",
                "コストを支払わずに登場する",
                "不需耗費消耗值即可登場",
                "不支付费用登场",
        ),
    }
    bt18_056("BT18-056") {
        SUSPEND_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to suspend (1 per your face-up security card)",
                "レストさせる相手のデジモンを1体選ぶ（自分の表向きのセキュリティ1枚につき1体）",
                "選擇 1 隻要使其休息的對方數碼寶貝（我方安全區每有 1 張正面朝上的卡片，選擇 1 隻）",
                "选择 1 只要转换为休息状态的对方数码宝贝（我方每持有 1 张正面朝上的安防卡牌，选择 1 只）",
        ),
        UNSUSPEND_GATE: PromptRef (
            "Another Digimon was deleted in battle — unsuspend this Digimon?",
                "他のデジモンがバトルで消滅した：このデジモンをアクティブにする？",
                "其他數碼寶貝在對戰中消滅時，將此數碼寶貝置為活動狀態？",
                "其它数码宝贝因战斗被消灭时，将此数码宝贝转换为活跃状态？",
        ),
    }
    bt18_058("BT18-058") {
        TRASH_GATE: PromptRef (
            "Trash 1 card with [Knightmon] in its text from your hand to ＜Draw 2＞?",
                "手札の[ナイトモン]の記述があるカードを1枚破棄して≪2ドロー≫する？",
                "從手牌廢除 1 張有記載「騎士獸」的卡片以執行 《2抽》？",
                "从手牌丢弃 1 张记述有“骑士兽”的卡牌以执行 《抽2张卡》？",
        ),
        TRASH_PICK: PromptRef (
            "Choose the card with [Knightmon] in its text in your hand to trash",
                "破棄する手札の[ナイトモン]の記述があるカードを1枚選ぶ",
                "選擇要廢除的手牌中有記載「騎士獸」的卡片",
                "选择要丢弃的手牌中记述有“骑士兽”的卡牌",
        ),
    }
    bt18_060("BT18-060") {
        GROUP_VEMMON_ADD: HeadingRef (
            "card with [Vemmon] in its text",
                "「ベムモン」の記述があるカード",
                "有記載「異眼獸」的卡片",
                "记述有“贝姆兽”的卡牌",
        ),
        GROUP_VEMMON_PLACE: HeadingRef (
            "[Vemmon]", "「ベムモン」", "「異眼獸」", "“贝姆兽”",
        ),
        ADD_PICK: PromptRef (
            "Add 1 revealed card with [Vemmon] in its text to your hand",
                "オープンしたカードから[ベムモン]の記述があるカードを1枚手札に加える",
                "從翻開的卡片中選擇 1 張有記載「異眼獸」的卡片加入手牌",
                "从翻开的卡牌中选择 1 张记述有“贝姆兽”的卡牌加入手牌",
        ),
        VEMMON_PICK: PromptRef (
            "Place 1 revealed [Vemmon] under one of your Digimon as its bottom digivolution card",
                "オープンした[ベムモン]を1枚、自分のデジモンの進化元の下に置く",
                "將翻開的 1 張「異眼獸」放置在我方數碼寶貝的進化元下面",
                "将翻开的 1 张“贝姆兽”置于我方数码宝贝的进化源最下方",
        ),
        HOST_PICK: PromptRef (
            "Choose 1 of your Digimon to place the [Vemmon] under as its bottom digivolution card",
                "[ベムモン]を進化元の下に置く自分のデジモンを1体選ぶ",
                "選擇要將「異眼獸」放置在其進化元下面的我方數碼寶貝 1 隻",
                "选择要将“贝姆兽”置于其进化源最下方的我方数码宝贝 1 只",
        ),
    }
    bt18_061("BT18-061") {
        PLACE_PICK: PromptRef (
            "Choose the revealed Tamer card or level 4 or lower black card to place as this Digimon's bottom digivolution card",
                "このデジモンの進化元の下に置く、オープンしたテイマーかLv.4以下の黒のカードを選ぶ",
                "選擇要置於此數碼寶貝進化元最下面的、翻開的馴獸師卡或Lv.4以下的黑色卡片",
                "选择要置于此数码宝贝进化源最下方的、翻开的驯兽师卡牌或等级不高于Lv.4的黑色卡牌",
        ),
        REST_MODE: PromptRef (
            "Return the rest to the TOP or BOTTOM of the deck?",
                "残りをデッキの上か下に戻す？",
                "將其餘卡片放回卡組上面或下面？",
                "将其余卡牌放回卡组最上方或最下方？",
        ),
        MODE_DECK_BOTTOM: PromptRef (
            "Bottom of deck", "デッキの下", "卡組下面", "卡组最下方",
        ),
        MODE_DECK_TOP: PromptRef (
            "Top of deck", "デッキの上", "卡組上面", "卡组最上方",
        ),
        PLAY_TAMER_GATE: PromptRef (
            "Play 1 Tamer card from this Digimon's digivolution cards without paying the cost?",
                "コストを支払わず、このデジモンの進化元からテイマーカードを1枚登場させる？",
                "不需耗費消耗值，從此數碼寶貝的進化元登場 1 張馴獸師卡？",
                "不支付费用，从此数码宝贝的进化源登场 1 张驯兽师卡牌？",
        ),
        PLAY_TAMER_PICK: PromptRef (
            "Choose the Tamer card from this Digimon's digivolution cards to play without paying the cost",
                "このデジモンの進化元から、コストを支払わず登場させるテイマーカード1枚を選ぶ",
                "選擇要不需耗費消耗值登場的、此數碼寶貝進化元中的馴獸師卡",
                "选择要不支付费用登场的、此数码宝贝进化源中的驯兽师卡牌",
        ),
    }
    bt18_062("BT18-062") {
        TRASH_GATE: PromptRef (
            "Trash 1 card with [Knightmon] in its text from your hand — make 1 of your Digimon undeletable by opponent effects until end of their turn?",
                "自分の手札の「ナイトモン」の記述があるカードを1枚破棄して、相手のターン終了時まで自分のデジモン1体を相手の効果で消滅されないようにする？",
                "從我方手牌廢除 1 張有記載「騎士獸」的卡片，使 1 隻我方數碼寶貝直到對方回合結束不會被對方的效果消滅？",
                "从我方手牌丢弃 1 张记述有“骑士兽”的卡牌，使 1 只我方数码宝贝直到对方的回合结束不会被对方效果消灭？",
        ),
        TRASH_PICK: PromptRef (
            "Choose the card with [Knightmon] in its text in your hand to trash",
                "破棄する自分の手札の「ナイトモン」の記述があるカードを1枚選ぶ",
                "選擇我方手牌中要廢除的 1 張有記載「騎士獸」的卡片",
                "选择我方手牌中要丢弃的 1 张记述有“骑士兽”的卡牌",
        ),
        IMMUNE_PICK: PromptRef (
            "Choose 1 of your Digimon to protect from your opponent's deletion effects until end of their turn",
                "相手のターン終了時まで相手の消滅効果から守る自分のデジモンを1体選ぶ",
                "選擇 1 隻我方數碼寶貝，使其直到對方回合結束不會被對方消滅效果消滅",
                "选择 1 只我方数码宝贝，使其直到对方的回合结束不会被对方消灭效果消灭",
        ),
    }
    bt18_063("BT18-063") {
        JUMP_GATE: PromptRef (
            "Digivolve 1 of your Digimon or Tamers into a black or yellow Digimon card with the [Hybrid] trait in your hand (digivolution cost −1)?",
                "自分のデジモン/テイマー1体を手札の特徴に[ハイブリッド体]を持つ黒か黄のデジモンカードに進化コスト-1で進化させる？",
                "讓我方 1 隻數碼寶貝或馴獸師以進化消耗值-1進化成手牌中擁有「混合體」特徵的黑色或黃色數碼寶貝卡？",
                "让我方 1 只数码宝贝或驯兽师以进化费用-1进化成手牌中拥有“混合体”特征的黑色或黄色数码宝贝卡牌？",
        ),
        JUMP_SOURCE_PICK: PromptRef (
            "Choose 1 of your Digimon or Tamers to digivolve",
                "進化させる自分のデジモン/テイマーを1体選ぶ",
                "選擇要進化的我方數碼寶貝或馴獸師 1 隻",
                "选择要进化的我方数码宝贝或驯兽师 1 只",
        ),
        JUMP_TARGET_PICK: PromptRef (
            "Choose the black or yellow Digimon card with the [Hybrid] trait in your hand to digivolve into",
                "進化先の手札の特徴に[ハイブリッド体]を持つ黒か黄のデジモンカードを選ぶ",
                "選擇要進化成的手牌中擁有「混合體」特徵的黑色或黃色數碼寶貝卡",
                "选择要进化成的手牌中拥有“混合体”特征的黑色或黄色数码宝贝卡牌",
        ),
        PLAY_TAMER_GATE: PromptRef (
            "Play 1 Tamer card with inherited effects from this Digimon's digivolution cards without paying the cost?",
                "コストを支払わずに、このデジモンの進化元から進化元効果を持つテイマーカードを1枚登場させる？",
                "不需耗費消耗值，從此數碼寶貝的進化元登場 1 張持有進化元效果的馴獸師卡？",
                "不支付费用，从此数码宝贝的进化源登场 1 张拥有进化源效果的驯兽师卡牌？",
        ),
        PLAY_TAMER_PICK: PromptRef (
            "Choose a Tamer card with inherited effects from this Digimon's digivolution cards to play",
                "登場させる進化元効果を持つテイマーカードをこのデジモンの進化元から1枚選ぶ",
                "從此數碼寶貝的進化元選擇要登場的持有進化元效果的馴獸師卡",
                "从此数码宝贝的进化源选择要登场的拥有进化源效果的驯兽师卡牌",
        ),
    }
    bt18_065("BT18-065") {
        PLACE_VEMMON: PromptRef (
            "Place up to 2 [Vemmon] from your trash as this Digimon's bottom digivolution cards",
                "自分のトラッシュの「ベムモン」2枚までをこのデジモンの進化元の下に置く",
                "將我方廢卡區至多 2 張「異眼獸」放置在此數碼寶貝的進化元下面",
                "将我方废弃区最多 2 张“贝姆兽”置于此数码宝贝的进化源最下方",
        ),
        DIGIVOLVE_GATE: PromptRef (
            "This Digimon has 4 or more digivolution cards: digivolve it into a Digimon card with [Vemmon] in its text in your hand?",
                "このデジモンの進化元が4枚以上：このデジモンを手札の「ベムモン」の記述があるデジモンカードに進化させる？",
                "此數碼寶貝的進化元卡有 4 張以上：將此數碼寶貝進化成手牌中有記載「異眼獸」的數碼寶貝卡？",
                "此数码宝贝持有 4 张或更多进化源：将此数码宝贝进化成手牌中记述有“贝姆兽”的数码宝贝卡牌？",
        ),
        DIGIVOLVE_PICK: PromptRef (
            "Choose the Digimon card with [Vemmon] in its text in your hand to digivolve into",
                "進化先となる手札の「ベムモン」の記述があるデジモンカードを選ぶ",
                "選擇要進化成的手牌中有記載「異眼獸」的數碼寶貝卡",
                "选择要进化成的手牌中记述有“贝姆兽”的数码宝贝卡牌",
        ),
    }
    bt18_066("BT18-066") {
        MODE_FROM_TRASH: PromptRef (
            "From your trash", "トラッシュから", "從廢卡區", "从废弃区",
        ),
        MODE_FROM_HAND: PromptRef (
            "From your hand", "手札から", "從手牌", "从手牌",
        ),
        TRASH_PICK: PromptRef (
            "Choose 1 level 4 or lower card with the [Hybrid] trait other than [Sephirothmon] in your trash to place as this Digimon's bottom digivolution card",
                "このデジモンの進化元の下に置く、自分のトラッシュの[セフィロトモン]以外の特徴に[ハイブリッド体]を持つLv.4以下のカードを1枚選ぶ",
                "選擇要放置在此數碼寶貝進化元下面的我方廢卡區中 1 張「魔彈獸」以外擁有「混合體」特徵 Lv.4以下的卡片",
                "选择要置于此数码宝贝进化源最下方的我方废弃区中 1 张“十数兽”以外的拥有“混合体”特征且等级不高于Lv.4的卡牌",
        ),
        HAND_PICK: PromptRef (
            "Choose 1 level 4 or lower card with the [Hybrid] trait other than [Sephirothmon] in your hand to place as this Digimon's bottom digivolution card",
                "このデジモンの進化元の下に置く、自分の手札の[セフィロトモン]以外の特徴に[ハイブリッド体]を持つLv.4以下のカードを1枚選ぶ",
                "選擇要放置在此數碼寶貝進化元下面的我方手牌中 1 張「魔彈獸」以外擁有「混合體」特徵 Lv.4以下的卡片",
                "选择要置于此数码宝贝进化源最下方的我方手牌中 1 张“十数兽”以外的拥有“混合体”特征且等级不高于Lv.4的卡牌",
        ),
        ZONE_MODE: PromptRef (
            "Place the card from your hand or your trash?",
                "手札かトラッシュ、どちらから置く？",
                "從手牌或廢卡區置放？",
                "从手牌或废弃区置放？",
        ),
        PLACE_GATE: PromptRef (
            "Place 1 level 4 or lower card with the [Hybrid] trait other than [Sephirothmon] from your hand or trash as this Digimon's bottom digivolution card, then optionally activate 1 of its [On Play] effects as this Digimon's effect?",
                "自分の手札かトラッシュから、[セフィロトモン]以外の特徴に[ハイブリッド体]を持つLv.4以下のカードを1枚、このデジモンの進化元の下に置き、その[登場時]効果1つをこのデジモンの効果として発揮できるようにする？",
                "從我方手牌或廢卡區將 1 張「魔彈獸」以外擁有「混合體」特徵 Lv.4以下的卡片放置在此數碼寶貝進化元下面，之後可將其1項[登場時]效果作為此數碼寶貝的效果發揮？",
                "从我方手牌或废弃区将 1 张“十数兽”以外的拥有“混合体”特征且等级不高于Lv.4的卡牌置于此数码宝贝进化源最下方，之后可以将其1个[登场时]效果作为此数码宝贝的效果发动？",
        ),
    }
    bt18_067("BT18-067") {
        DEDIGIV_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to ＜De-Digivolve 1＞",
                "≪退化1≫する相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝進行《退化1》",
                "选择 1 只对方数码宝贝进行《退化1》",
        ),
    }
    bt18_068("BT18-068") {
        RETURN_REVEALED_POSITION: RevealedPrompt ("Revealed card {position} ({number}): return to deck top? (No = bottom)", "オープンした{position}枚目（{number}）をデッキの上に戻す？（いいえ＝下）", "翻開的第 {position} 張（{number}）放回卡組上面？（否＝下面）", "翻开的第 {position} 张（{number}）放回到卡组最上方？（否＝最下方）"),
        SIDE_MODE: PromptRef (
            "Reveal the top 5 cards of which deck?",
                "どちらのデッキの上から5枚をオープンする？",
                "翻開哪一方卡組最上面的 5 張卡片？",
                "翻开哪一方卡组最上方的 5 张卡牌？",
        ),
        MODE_YOUR_DECK: PromptRef (
            "Your deck", "自分のデッキ", "我方卡組", "我方卡组",
        ),
        MODE_OPP_DECK: PromptRef (
            "Your opponent's deck",
                "相手のデッキ",
                "對方卡組",
                "对方卡组",
        ),
    }
    bt18_069("BT18-069") {
        FORCE_PICK: PromptRef (
            "You may choose 1 of your opponent's Digimon — your opponent must then attack with it",
                "相手のデジモンを1体選んでよい — 選んだら相手はそのデジモンでアタックする",
                "你可以選擇 1 隻對方數碼寶貝，選擇後對方須以該數碼寶貝攻擊",
                "你可以选择 1 只对方数码宝贝，选择后对方须以该数码宝贝攻击",
        ),
    }
