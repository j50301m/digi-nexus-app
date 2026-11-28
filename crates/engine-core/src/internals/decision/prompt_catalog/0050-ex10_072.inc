    ex10_072("EX10-072") {
        PLAY_SECURITY_GATE: PromptRef (
            "Trash this card, then you may play 1 face-up [Dark Masters] trait Digimon card from your security stack without paying the cost; the Digimon played is deleted at the end of your turn?",
                "このカードを破棄し、自分のセキュリティから特徴に「ダークマスターズ」を持つ表向きのデジモンカード1枚をコストを支払わずに登場できる？（自分のターン終了時、この効果で登場したデジモンを消滅させる）",
                "廢除這張卡片，可從你的安全區不需耗費消耗值登場 1 張正面朝上且擁有「黑暗四天王」特徵的數碼寶貝卡？（我方回合結束時，消滅以此效果登場的數碼寶貝）",
                "丢弃此卡牌，可以从你的安防区中，不支付费用登场 1 张正面朝上且拥有“黑暗四天王”特征的数码宝贝卡牌？（当我方的回合结束时，消灭通过此效果登场的数码宝贝）",
        ),
        PLAY_SECURITY_PICK: PromptRef (
            "Choose 1 face-up [Dark Masters] trait Digimon card in your security stack to play without paying the cost (the Digimon played is deleted at the end of your turn)",
                "コストを支払わずに登場させる、自分のセキュリティの特徴に「ダークマスターズ」を持つ表向きのデジモンカード1枚を選ぶ（自分のターン終了時、この効果で登場したデジモンを消滅させる）",
                "選擇你的安全區中 1 張正面朝上且擁有「黑暗四天王」特徵的數碼寶貝卡，不需耗費消耗值登場（我方回合結束時，消滅以此效果登場的數碼寶貝）",
                "选择你的安防区中 1 张正面朝上且拥有“黑暗四天王”特征的数码宝贝卡牌，不支付费用登场（当我方的回合结束时，消灭通过此效果登场的数码宝贝）",
        ),
        SECURITY_PLAY_GATE: PromptRef (
            "Play 1 [Dark Masters] trait Digimon card from your hand or trash without paying the cost? (Then add this card to your hand; the Digimon played is deleted at turn end.)",
                "自分の手札/トラッシュから、特徴に「ダークマスターズ」を持つデジモンカード1枚をコストを支払わずに登場させる？（その後、このカードを手札に加える。ターン終了時、この効果で登場したデジモンを消滅させる）",
                "從你的手牌或廢卡區不需耗費消耗值登場 1 張擁有「黑暗四天王」特徵的數碼寶貝卡？（之後，將這張卡片加入手牌；回合結束時，消滅以此效果登場的數碼寶貝）",
                "从你的手牌或废弃区不支付费用登场 1 张拥有“黑暗四天王”特征的数码宝贝卡牌？（此后，此卡牌加入手牌；当回合结束时，消灭通过此效果登场的数码宝贝）",
        ),
    }
    ex10_073("EX10-073") {
        LINK_HAND_PICK: PromptRef (
            "Choose 1 Digimon card from your hand to link to this Digimon without paying the cost",
                "自分の手札から、このデジモンにコストを支払わずにリンクするデジモンカード1枚を選ぶ",
                "從我方手牌，選擇要不需耗費消耗值與此數碼寶貝連線的1張數碼寶貝卡片",
                "从我方手牌，选择要不支付费用与此数码宝贝链接的1张数码宝贝卡牌",
        ),
        LINK_DVC_PICK: PromptRef (
            "Choose 1 Digimon card from this Digimon's digivolution cards to link to this Digimon without paying the cost",
                "このデジモンの進化元から、このデジモンにコストを支払わずにリンクするデジモンカード1枚を選ぶ",
                "從此數碼寶貝的進化元，選擇要不需耗費消耗值與此數碼寶貝連線的1張數碼寶貝卡片",
                "从此数码宝贝的进化源，选择要不支付费用与此数码宝贝链接的1张数码宝贝卡牌",
        ),
        DELETE_LOWEST: PromptRef (
            "Choose 1 of your opponent's lowest play cost Digimon to delete",
                "消滅する登場コストが最も低い相手のデジモンを1体選ぶ",
                "選擇 1 隻要消滅的登場消耗值最低的對方數碼寶貝",
                "选择 1 只要消灭的登场费用最低的对方数码宝贝",
        ),
    }
    ex10_074("EX10-074") {
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon within the play-cost limit to delete",
                "消滅させる、登場コスト上限以下の相手のデジモンを1体選ぶ",
                "選擇對方1隻登場消耗值未超過此效果上限的數碼寶貝消滅",
                "选择对方1只登场费用未超过此效果上限的数码宝贝消灭",
        ),
        RETURN_GATE: PromptRef (
            "Return 2 non-Digi-Egg cards from your trash to the top of your deck to ＜De-Digivolve 2＞ 1 opponent Digimon?",
                "自分のトラッシュから、デジタマカード以外のカード2枚をデッキの上に戻すことで、相手のデジモン1体を≪退化2≫させる？",
                "從我方廢卡區中，將2張數碼蛋卡以外的卡片放回卡組上面，將對方1隻數碼寶貝《退化2》？",
                "从我方的废弃区中，将2张数码蛋卡牌以外的卡牌放回到卡组最上方，将对方的1只数码宝贝《退化2》？",
        ),
        RETURN_PICK: PromptRef (
            "Choose 2 non-Digi-Egg cards in your trash to return to the top of the deck (cost)",
                "自分のトラッシュから、コストとしてデッキの上に戻すデジタマカード以外のカード2枚を選ぶ",
                "從我方廢卡區中，選擇2張數碼蛋卡以外的卡片放回卡組上面（代價）",
                "从我方的废弃区中，选择2张数码蛋卡牌以外的卡牌放回到卡组最上方（代价）",
        ),
        DEDIGIVOLVE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to ＜De-Digivolve 2＞",
                "≪退化2≫させる相手のデジモンを1体選ぶ",
                "選擇要進行《退化2》的對方數碼寶貝 1 隻",
                "选择要进行《退化2》的对方数码宝贝 1 只",
        ),
    }
    ex11_001("EX11-001") {
        DIGIVOLVE_GATE: PromptRef (
            "Digivolve this Digimon into a Digimon card with [Tyrannomon] in its name or the [Dinosaur] trait in your hand?",
                "このデジモンを、手札の名称に「ティラノモン」を含むか特徴に「恐竜型」を持つデジモンカードに進化させる？",
                "讓此數碼寶貝進化成手牌中名稱包含「巨龍獸」或擁有「恐龍型」特徵的數碼寶貝卡？",
                "将此数码宝贝进化成手牌中名称中包含“巨龙兽”或拥有“恐龙型”特征的数码宝贝卡牌？",
        ),
        DIGIVOLVE_PICK: PromptRef (
            "Choose the Digimon card with [Tyrannomon] in its name or the [Dinosaur] trait in your hand to digivolve into",
                "進化先となる、手札の名称に「ティラノモン」を含むか特徴に「恐竜型」を持つデジモンカードを選ぶ",
                "選擇要進化成的、手牌中名稱包含「巨龍獸」或擁有「恐龍型」特徵的數碼寶貝卡",
                "选择要进化成的、手牌中名称中包含“巨龙兽”或拥有“恐龙型”特征的数码宝贝卡牌",
        ),
    }
    ex11_005("EX11-005") {
        DIGIVOLVE_GATE: PromptRef (
            "Digivolve this Digimon into a Digimon card with the [Dark Dragon] or [Evil Dragon] trait in your trash with the digivolution cost reduced by 1? If this effect digivolves, trash 2 cards in your hand.",
                "このデジモンを自分のトラッシュの、特徴に「魔竜型」か「邪竜型」を持つデジモンカードに支払う進化コスト-1で進化させる？この効果で進化したなら、自分の手札2枚を破棄する。",
                "使此數碼寶貝耗費進化消耗值-1進化成我方廢卡區中擁有「魔龍型」或「邪龍型」特徵的數碼寶貝卡片？若以此效果進化，廢除我方手牌2張。",
                "将此数码宝贝以需支付的进化费用-1进化成我方废弃区中拥有“魔龙型”或“邪龙型”特征的数码宝贝卡牌？若通过此效果进化，则丢弃我方的2张手牌。",
        ),
        DIGIVOLVE_PICK: PromptRef (
            "Choose 1 Digimon card with the [Dark Dragon] or [Evil Dragon] trait in your trash to digivolve into with the digivolution cost reduced by 1",
                "自分のトラッシュから、支払う進化コスト-1で進化する、特徴に「魔竜型」か「邪竜型」を持つデジモンカード1枚を選ぶ",
                "從我方廢卡區，選擇要耗費進化消耗值-1進化成的1張擁有「魔龍型」或「邪龍型」特徵的數碼寶貝卡片",
                "从我方废弃区，选择要以需支付的进化费用-1进化成的1张拥有“魔龙型”或“邪龙型”特征的数码宝贝卡牌",
        ),
        TRASH_TWO_PICK: PromptRef (
            "Choose 2 cards in your hand to trash",
                "破棄する自分の手札を2枚選ぶ",
                "選擇 我方手牌2張廢除",
                "选择 我方的2张手牌丢弃",
        ),
    }
    ex11_006("EX11-006") {
        DIGIVOLVE_GATE: PromptRef (
            "Digivolve this Digimon linked with [Maquinamon] into a Digimon card with [Maquinamon] in its text in your hand with the digivolution cost reduced by 2?",
                "この[マキナモン]とリンクしているデジモンを、手札の[マキナモン]の記述があるデジモンカードに進化コスト-2で進化させる？",
                "將此與「瑪奇納獸」連線的數碼寶貝，耗費進化消耗值-2進化成我方手牌中有記載「瑪奇納獸」的數碼寶貝卡？",
                "将此与“玛机那兽”链接中的数码宝贝，以需支付的进化费用-2进化成我方手牌中记述有“玛机那兽”的数码宝贝卡牌？",
        ),
        DIGIVOLVE_PICK: PromptRef (
            "Choose the Digimon card with [Maquinamon] in its text in your hand to digivolve into (cost -2)",
                "進化先となる、手札の[マキナモン]の記述があるデジモンカードを選ぶ（進化コスト-2）",
                "選擇我方手牌中有記載「瑪奇納獸」的數碼寶貝卡，耗費進化消耗值-2進化成該卡",
                "选择我方手牌中记述有“玛机那兽”的数码宝贝卡牌，以需支付的进化费用-2进化成该卡牌",
        ),
    }
    ex11_007("EX11-007") {
        GRANT_PICK: PromptRef (
            "Choose 1 of your Digimon with [Tyrannomon] in its name or the [Reptile]/[Dinosaur] trait to gain ＜Raid＞ and ＜Piercing＞ for the turn",
                "ターン終了まで≪突進≫と≪貫通≫を得る、名称に「ティラノモン」を含むか特徴に「爬虫類型」/「恐竜型」を持つ自分のデジモン1体を選ぶ",
                "選擇 1 隻名稱包含「巨龍獸」或擁有「爬蟲類型」/「恐龍型」特徵的你的數碼寶貝，使其在回合結束前獲得《突進》與《貫通》",
                "选择 1 只名称中包含“巨龙兽”或拥有“爬虫类型”/“恐龙型”特征的你的数码宝贝，使其直到回合结束为止获得《突进》与《贯通》效果",
        ),
    }
    ex11_008("EX11-008") {
        GRANT_PICK: PromptRef (
            "Choose 1 of your Digimon with the [Reptile] or [Dragonkin] trait to gain ＜Raid＞ and +3000 DP for the turn",
                "ターン終了まで≪突進≫を得てDP+3000する、特徴に「爬虫類型」か「竜人型」を持つ自分のデジモン1体を選ぶ",
                "選擇我方1隻擁有「爬蟲類型」或「龍人型」特徵的數碼寶貝，使其這個回合獲得《突進》、DP值+3000",
                "选择我方1只拥有“爬虫类型”或“龙人型”特征的数码宝贝，使其本回合获得《突进》效果，且DP+3000",
        ),
    }
    ex11_009("EX11-009") {
        PLAY_RYUTARO_GATE: PromptRef (
            "Play 1 [Ryutaro Williams] from your hand without paying the cost?",
                "手札から「リュウタロー・ウィリアムズ」1枚をコストを支払わず登場させる？",
                "從我方手牌中，不需耗費消耗值登場1張「龍太郎・威廉士」？",
                "从我方的手牌中，不支付费用登场1张“龙太郎·威廉姆斯”？",
        ),
    }
    ex11_010("EX11-010") {
        SUSPEND_PICK: PromptRef (
            "You may suspend 1 Digimon (either player's). Then, if this Digimon is suspended, it gets +4000 DP until your opponent's turn ends",
                "デジモン1体をレストできる（自分または相手）。その後、このデジモンがレスト状態なら、相手のターン終了まで、このデジモンをDP+4000",
                "可使 1 隻數碼寶貝休息（雙方皆可）。之後，若此數碼寶貝為休息狀態，在對方回合結束前，此數碼寶貝的 DP值+4000",
                "可以将 1 只数码宝贝转换为休息状态（双方皆可）。此后，若此数码宝贝处于休息状态，则直到对方的回合结束为止，此数码宝贝的 DP+4000",
        ),
    }
    ex11_011("EX11-011") {
        SUSPEND_PICK: PromptRef (
            "Choose 1 Digimon to suspend (either player's)",
                "レストさせるデジモンを1体選ぶ（どちらのプレイヤーでも可）",
                "選擇要使其休息的1隻數碼寶貝（雙方皆可）",
                "选择要转换为休息状态的1只数码宝贝（双方皆可）",
        ),
        KEEP_YOURS: PromptRef (
            "Choose 1 of your highest play-cost Digimon to keep (all your other Digimon are deleted)",
                "残す自分の最も登場コストが高いデジモンを1体選ぶ（他の自分のデジモンは全て消滅）",
                "選擇 1 隻我方登場消耗值最高的數碼寶貝保留（其餘我方數碼寶貝全部消滅）",
                "选择 1 只我方登场费用最高的数码宝贝保留（其余我方数码宝贝全部消灭）",
        ),
        KEEP_OPP: PromptRef (
            "Choose 1 of your opponent's highest play-cost Digimon to keep (all their other Digimon are deleted)",
                "残す相手の最も登場コストが高いデジモンを1体選ぶ（他の相手のデジモンは全て消滅）",
                "選擇 1 隻對方登場消耗值最高的數碼寶貝保留（其餘對方數碼寶貝全部消滅）",
                "选择 1 只对方登场费用最高的数码宝贝保留（其余对方数码宝贝全部消灭）",
        ),
    }
    ex11_012("EX11-012") {
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with DP at most this Digimon's DP to delete",
                "消滅させる、このデジモン以下のDPの相手のデジモン1体を選ぶ",
                "選擇對方1隻DP值低於等於此數碼寶貝DP值的數碼寶貝消滅",
                "选择对方1只DP不高于此数码宝贝DP的数码宝贝消灭",
        ),
        TOKEN_GATE: PromptRef (
            "Return 1 card from your opponent's trash to the bottom of the deck so they play 1 [Petrification] Token?",
                "相手のトラッシュから、カード1枚をデッキの下に戻すことで、相手は「石化」トークン1体を登場させる？",
                "從對方廢卡區中，將 1 張卡片放回卡組下面，對方使 1 隻「石化」的指示物登場？",
                "从对方的废弃区中，将 1 张卡牌放回到其卡组最下方，且对方登场 1 只“石化”的替代卡？",
        ),
        RETURN_COST_PICK: PromptRef (
            "Choose 1 card from your opponent's trash to return to the bottom of their deck",
                "デッキの下に戻す相手のトラッシュのカードを1枚選ぶ",
                "從對方廢卡區中，選擇1張卡片放回對方卡組下面",
                "从对方的废弃区中，选择1张卡牌放回到其卡组最下方",
        ),
        LEAVE_GATE: PromptRef (
            "Delete 1 Token so this Digimon doesn't leave the battle area?",
                "トークン1体を消滅させることで、このデジモンがバトルエリアを離れないようにする？",
                "消滅1隻指示物，使此數碼寶貝不會離開戰鬥區？",
                "消灭1只替代卡，使此数码宝贝不会离开战斗区？",
        ),
        LEAVE_DELETE_PICK: PromptRef (
            "Choose 1 Token to delete",
                "消滅させるトークン1体を選ぶ",
                "選擇1隻指示物消滅",
                "选择1只替代卡消灭",
        ),
    }
    ex11_014("EX11-014") {
        GROUP_SUZUNE: HeadingRef (
            "[Suzune Kazuki]",
                "「輝月涼音」",
                "「輝月涼音」",
                "“辉月凉音”",
        ),
        GROUP_ICE_SNOW: HeadingRef (
            "[Ice-Snow] trait Digimon card",
                "特徴に「氷雪型」を持つデジモンカード",
                "擁有「冰雪型」特徵的數碼寶貝卡",
                "拥有“冰雪型”特征的数码宝贝卡牌",
        ),
        ADD_SUZUNE: PromptRef (
            "Choose the revealed [Suzune Kazuki] to add to your hand",
                "オープンしたカードから「輝月涼音」を1枚手札に加える",
                "從翻開的卡片中選擇1張「輝月涼音」加入手牌",
                "从翻开的卡片中选择1张“辉月凉音”加入手牌",
        ),
        ADD_ICE_SNOW: PromptRef (
            "Choose 1 revealed Digimon card with the [Ice-Snow] trait to add to your hand",
                "オープンしたカードから、特徴に「氷雪型」を持つデジモンカード1枚を手札に加える",
                "從翻開的卡片中選擇1張擁有「冰雪型」特徵的數碼寶貝卡片加入手牌",
                "从翻开的卡牌中选择1张拥有“冰雪型”特征的数码宝贝卡牌加入手牌",
        ),
    }
    ex11_015("EX11-015") {
        PLAY_SUZUNE_GATE: PromptRef (
            "Play 1 [Suzune Kazuki] from your hand without paying the cost?",
                "手札から「輝月涼音」1枚をコストを支払わず登場させる？",
                "從我方手牌中，不需耗費消耗值登場1張「輝月涼音」？",
                "从我方的手牌中，不支付费用登场1张“辉月凉音”？",
        ),
    }
    ex11_016("EX11-016") {
        PLACE_WHERE: PromptRef (
            "Place it as the top or bottom security card?",
                "セキュリティの上と下、どちらに置く？",
                "置於安全區上面還是下面？",
                "置于安防区最上方还是最下方？",
        ),
        MODE_SEC_BOTTOM: PromptRef (
            "Bottom security card",
                "セキュリティの下",
                "安全區下面",
                "安防区最下方",
        ),
        MODE_SEC_TOP: PromptRef (
            "Top security card",
                "セキュリティの上",
                "安全區上面",
                "安防区最上方",
        ),
        PLACE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with no digivolution cards to place as their top or bottom security card",
                "相手のセキュリティの上か下に置く、進化元を持たない相手のデジモン1体を選ぶ",
                "選擇 1 隻沒有進化元的對方數碼寶貝，放置在對方安全區的上面或下面",
                "选择 1 只没有进化源的对方数码宝贝，置于对方安防区最上方或最下方",
        ),
        TRASH2: PromptRef (
            "Choose 2 digivolution cards under your opponent's Digimon to trash",
                "破棄する相手のデジモンの進化元を2枚選ぶ",
                "選擇 2 張要廢除的、對方數碼寶貝的進化元卡",
                "选择 2 张要丢弃的、对方数码宝贝的进化源",
        ),
    }
    ex11_017("EX11-017") {
        PLAY_GATE: PromptRef (
            "Play 1 [Suzune Kazuki] or 1 level 4 or lower Digimon card with the [Ice-Snow] trait from your hand without paying the cost?",
                "自分の手札から、「輝月涼音」か特徴に「氷雪型」を持つLv.4以下のデジモンカード1枚をコストを支払わずに登場させる？",
                "從我方手牌，不需耗費消耗值登場1張「輝月涼音」或擁有「冰雪型」特徵Lv.4以下的數碼寶貝卡片？",
                "从我方手牌，不支付费用登场1张“辉月凉音”或拥有“冰雪型”特征且等级不高于Lv.4的数码宝贝卡牌？",
        ),
        TRASH3: PromptRef (
            "Choose 3 digivolution cards under your opponent's Digimon to trash",
                "破棄する相手のデジモンの進化元を3枚選ぶ",
                "選擇要廢除的3張對方數碼寶貝進化元卡片",
                "选择要丢弃的对方数码宝贝的3张进化源卡牌",
        ),
        LOCK_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with no digivolution cards — it can't suspend until their turn ends",
                "相手のターン終了までレストできなくなる、進化元のない相手のデジモンを1体選ぶ",
                "選擇 1 隻沒有進化元的對方數碼寶貝，在對方回合結束前無法休息",
                "选择 1 只没有进化源的对方数码宝贝，直到对方的回合结束为止无法转换为休息状态",
        ),
    }
    ex11_018("EX11-018") {
        PLACE_GATE: PromptRef (
            "Place 1 Digimon card with [Aqua] or [Sea Animal] in any of its traits from your hand as this Digimon's bottom digivolution card to unsuspend 1 of your Digimon?",
                "自分の手札から、特徴に「水棲」を含むデジモンカード1枚をこのデジモンの進化元の下に置くことで、自分のデジモン1体をアクティブにする？",
                "從我方手牌中，將1張含有「水棲」特徵的數碼寶貝卡放置在此數碼寶貝的進化元下面，將我方1隻數碼寶貝置為活動狀態？",
                "从我方的手牌中，将1张特征中包含“水栖”的数码宝贝卡牌置于此数码宝贝的进化源最下方，将我方的1只数码宝贝转换为活跃状态？",
        ),
        PLACE_PICK: PromptRef (
            "Choose 1 Digimon card with [Aqua] or [Sea Animal] in any of its traits from your hand to place as this Digimon's bottom digivolution card",
                "自分の手札から、このデジモンの進化元の下に置く、特徴に「水棲」を含むデジモンカード1枚を選ぶ",
                "從我方手牌中，選擇1張含有「水棲」特徵的數碼寶貝卡，放置在此數碼寶貝的進化元下面",
                "从我方的手牌中，选择1张特征中包含“水栖”的数码宝贝卡牌，置于此数码宝贝的进化源最下方",
        ),
        UNSUSPEND_PICK: PromptRef (
            "Choose 1 of your Digimon to unsuspend",
                "アクティブにする自分のデジモンを1体選ぶ",
                "選擇我方1隻數碼寶貝置為活動狀態",
                "选择我方的1只数码宝贝转换为活跃状态",
        ),
        RETURN_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with as many or fewer digivolution cards as this Digimon to return to the bottom of the deck",
                "デッキの下に戻す、進化元枚数がこのデジモン以下の相手のデジモン1体を選ぶ",
                "選擇對方1隻進化元卡張數少於等於此數碼寶貝進化元卡張數的數碼寶貝，放回卡組下面",
                "选择对方1只进化源张数不多于此数码宝贝进化源张数的数码宝贝，放回到其卡组最下方",
        ),
    }
    ex11_019("EX11-019") {
        PLAY_FAMILIAR_GATE: PromptRef (
            "Play 1 [Familiar] Token?",
                "[使い魔]トークンを1体登場させる？",
                "登場 1 隻「使役魔」指示物？",
                "登场 1 只“使魔”替代卡？",
        ),
    }
    ex11_020("EX11-020") {
        PLAY_SHOEMON_GATE: PromptRef (
            "Play 1 [Shoemon] from your hand without paying the cost?",
                "自分の手札から「シューモン」1枚をコストを支払わずに登場させる？",
                "不需耗費消耗值，從我方手牌登場1張「鞋子獸」？",
                "不支付费用，从我方手牌登场1张“鞋鞋兽”？",
        ),
        END_GATE: PromptRef (
            "Delete 1 of your other Digimon to end the attack?",
                "他の自分のデジモン1体を消滅させて、アタックを終了させる？",
                "消滅另 1 隻我方數碼寶貝，使攻擊結束？",
                "消灭另 1 只我方数码宝贝，使攻击结束？",
        ),
        END_COST_PICK: PromptRef (
            "Choose 1 of your other Digimon to delete to end the attack",
                "アタックを終了させるために消滅させる他の自分のデジモンを1体選ぶ",
                "選擇要消滅以結束攻擊的另 1 隻我方數碼寶貝",
                "选择要消灭以结束攻击的另 1 只我方数码宝贝",
        ),
    }
    ex11_021("EX11-021") {
        PLAY_MIRAI_GATE: PromptRef (
            "Play 1 [Mirai Kinosaki] from your hand without paying the cost?",
                "手札の[城之崎観来]を1枚コストを支払わず登場させる？",
                "從我方手牌中，不需耗費消耗值登場1張「城之崎觀來」？",
                "从我方的手牌中，不支付费用登场1张“城之崎观来”？",
        ),
        END_GATE: PromptRef (
            "Delete 1 of your other Digimon to end the attack?",
                "他の自分のデジモン1体を消滅させて、アタックを終了させる？",
                "消滅另 1 隻我方數碼寶貝，使攻擊結束？",
                "消灭另 1 只我方数码宝贝，使攻击结束？",
        ),
        END_COST_PICK: PromptRef (
            "Choose 1 of your other Digimon to delete to end the attack",
                "アタックを終了させるために消滅させる他の自分のデジモンを1体選ぶ",
                "選擇要消滅以結束攻擊的另 1 隻我方數碼寶貝",
                "选择要消灭以结束攻击的另 1 只我方数码宝贝",
        ),
    }
    ex11_022("EX11-022") {
        PLAY_GATE: PromptRef (
            "Play 1 [Puppet]-trait Digimon card with 4000 DP or less from your hand or trash without paying the cost? (it is deleted at turn end)",
                "手札かトラッシュのDP4000以下の[パペット型]のデジモンカードを1枚コストを支払わず登場させる？（ターン終了時に消滅する）",
                "從你的手牌或廢卡區不需耗費消耗值登場 1 張擁有「玩偶型」特徵且 DP值 4000 以下的數碼寶貝卡？（於回合結束時消滅以此效果登場的數碼寶貝）",
                "从你的手牌或废弃区不支付费用登场 1 张拥有“玩偶型”特征且 DP 不高于 4000 的数码宝贝卡牌？（当回合结束时，消灭通过此效果登场的数码宝贝）",
        ),
        PLAY_PICK: PromptRef (
            "Choose a [Puppet]-trait Digimon card with 4000 DP or less to play from your hand or trash",
                "登場させるDP4000以下の[パペット型]のデジモンカードを手札かトラッシュから選ぶ",
                "選擇你的手牌或廢卡區中 1 張擁有「玩偶型」特徵且 DP值 4000 以下的數碼寶貝卡登場",
                "选择你的手牌或废弃区中 1 张拥有“玩偶型”特征且 DP 不高于 4000 的数码宝贝卡牌登场",
        ),
        LEAVE_GATE: PromptRef (
            "When this Digimon would leave the battle area other than by your effects, delete 1 of your Tokens or other [Puppet] trait Digimon so it doesn't leave?",
                "このデジモンが自分の効果以外でバトルエリアを離れるとき、自分のトークンか特徴に「パペット型」を持つ他の自分のデジモン1体を消滅させることで、離れない？",
                "此數碼寶貝因我方效果以外的原因即將離開戰鬥區時，消滅我方 1 隻指示物或我方其他擁有「玩偶型」特徵的數碼寶貝，即不會離開？",
                "当此数码宝贝因我方效果以外的方式将要离开战斗区时，消灭我方 1 只替代卡或我方另 1 只拥有“玩偶型”特征的数码宝贝，并使此数码宝贝不会离开？",
        ),
        LEAVE_DELETE_PICK: PromptRef (
            "Choose 1 of your Tokens or other [Puppet] Digimon to delete",
                "消滅する自分のトークンか他の[パペット型]のデジモンを1体選ぶ",
                "選擇要消滅的 1 隻你的指示物或其他「玩偶型」數碼寶貝",
                "选择要消灭的 1 只你的替代卡或其他「玩偶型」数码宝贝",
        ),
    }
    ex11_023("EX11-023") {
        LOWEST_PICK: PromptRef (
            "Choose 1 of your opponent's lowest-level Digimon to delete",
                "消滅させる、Lv.が最も低い相手のデジモンを1体選ぶ",
                "選擇要消滅的、Lv.最低的 1 隻對方數碼寶貝",
                "选择要消灭的、Lv.数值最低的 1 只对方数码宝贝",
        ),
        PLAY_GATE: PromptRef (
            "Play 1 level 4 or lower Digimon card with the [Puppet] trait from your trash without paying the cost?",
                "自分のトラッシュから、特徴に「パペット型」を持つLv.4以下のデジモンカード1枚をコストを支払わずに登場させる？",
                "從我方廢卡區不需耗費消耗值登場1張擁有「玩偶型」特徵Lv.4以下的數碼寶貝卡片？",
                "从我方废弃区不支付费用登场1张拥有“玩偶型”特征且等级不高于Lv.4的数码宝贝卡牌？",
        ),
    }
    ex11_024("EX11-024") {
        PLAY_PUPPET_GATE: PromptRef (
            "Play 1 level 4 or lower [Puppet] trait Digimon card from your hand without paying the cost?",
                "自分の手札から、特徴に「パペット型」を持つLv.4以下のデジモンカード1枚をコストを支払わずに登場させる？",
                "從我方手牌中，不需耗費消耗值登場1張擁有「玩偶型」特徵且Lv.4以下的數碼寶貝卡？",
                "从我方的手牌中，不支付费用登场1张拥有“玩偶型”特征且等级不高于Lv.4的数码宝贝卡牌？",
        ),
        PLAY_FAMILIAR_GATE: PromptRef (
            "Play 1 [Familiar] Token for each of your opponent's Digimon?",
                "相手のデジモン1体ごとに、「使い魔」トークン1体を登場させる？",
                "對方每有1隻數碼寶貝，登場1隻「使役魔」的指示物？",
                "对方的场上每存在1只数码宝贝，登场1只“使魔”的替代卡？",
        ),
        DEBUFF_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to give -3000 DP for the turn for each of your Digimon",
                "ターン終了まで、自分のデジモン1体ごとにDP-3000する相手のデジモン1体を選ぶ",
                "選擇對方1隻數碼寶貝，在這個回合，我方每有1隻數碼寶貝，該數碼寶貝的DP值-3000",
                "选择对方1只数码宝贝，在本回合，我方的场上每存在1只数码宝贝，该数码宝贝的DP-3000",
        ),
    }
    ex11_025("EX11-025") {
        PLACE_PICK: PromptRef (
            "Choose 1 [Royal Base] trait Digimon card in your hand to place face up as your bottom security card",
                "自分のセキュリティの下に表向きで置く、自分の手札の特徴に「ローヤルベース」を持つデジモンカード1枚を選ぶ",
                "選擇你的手牌中 1 張擁有「皇家基地」特徵的數碼寶貝卡，正面朝上放置在我方安全區下面",
                "选择你的手牌中 1 张拥有“皇家基地”特征的数码宝贝卡牌，正面朝上置于我方安防区最下方",
        ),
    }
    ex11_026("EX11-026") {
        SUSPEND_PICK: PromptRef (
            "Choose 1 Digimon to suspend (yours or your opponent's)",
                "レストさせるデジモンを1体選ぶ（自分または相手）",
                "選擇要使其休息的 1 隻數碼寶貝（我方或對方的）",
                "选择要转换为休息状态的 1 只数码宝贝（我方或对方的）",
        ),
        DP_PICK: PromptRef (
            "Choose 1 of your Digimon with [Avian] or [Bird] in any of their traits or the [Vortex Warriors] trait to get +3000 DP until your opponent's turn ends",
                "相手のターン終了までDP+3000する、特徴に「鳥」を含むか特徴に「ヴォルテクスウォリアー」を持つ自分のデジモンを1体選ぶ",
                "選擇我方 1 隻含有「鳥」特徵或擁有「渦旋戰士」特徵的數碼寶貝，在對方回合結束前DP值+3000",
                "选择我方 1 只特征中包含“鸟”或拥有“旋风战士”特征的数码宝贝，直到对方的回合结束为止DP+3000",
        ),
    }
    ex11_027("EX11-027") {
        GROUP_MAQUINAMON: HeadingRef (
            "[Maquinamon]",
                "「マキナモン」",
                "「瑪奇納獸」",
                "“玛机那兽”",
        ),
        GROUP_MAQUINAMON_IN_TEXT: HeadingRef (
            "card with [Maquinamon] in its text",
                "「マキナモン」の記述があるカード",
                "有記載「瑪奇納獸」的卡片",
                "记述有“玛机那兽”的卡牌",
        ),
        REVEAL_MAQ_PROMPT: PromptRef (
            "Choose 1 [Maquinamon] among the revealed cards to add to your hand",
                "オープンしたカードから、手札に加える[マキナモン]を1枚選ぶ",
                "從翻開的卡片中選擇 1 張[瑪奇納獸]加入手牌",
                "从翻开的卡牌中选择1张“玛机那兽”加入手牌",
        ),
        REVEAL_INTEXT_PROMPT: PromptRef (
            "Choose 1 card with [Maquinamon] in its text among the revealed cards to add to your hand",
                "オープンしたカードから、手札に加える[マキナモン]の記述があるカードを1枚選ぶ",
                "從翻開的卡片中選擇 1 張有記載[瑪奇納獸]的卡片加入手牌",
                "从翻开的卡牌中选择1张记述有“玛机那兽”的卡牌加入手牌",
        ),
        LINK_SOURCE_PICK: PromptRef (
            "Choose what to link without paying the cost: this Digimon, or 1 [Maquinamon] in your hand",
                "コストを支払わずにリンクするものを選ぶ：このデジモンか、自分の手札の「マキナモン」1枚",
                "選擇要不需耗費消耗值連線的來源：此數碼寶貝，或我方手牌中的1張「瑪奇納獸」",
                "选择要不支付费用链接的来源：此数码宝贝，或我方手牌中的1张“玛机那兽”",
        ),
        LINK_HOST_PICK: PromptRef (
            "Choose 1 of your OTHER Digimon to link it to without paying the cost",
                "コストを支払わずにリンクする、他の自分のデジモン1体を選ぶ",
                "選擇我方1隻其他的數碼寶貝，不需耗費消耗值與其連線",
                "选择我方另1只数码宝贝，不支付费用与其链接",
        ),
        PREVENT_GATE: PromptRef (
            "Place 1 of this Digimon's link cards as its bottom digivolution card so it doesn't leave the battle area?",
                "このデジモンのリンクカード1枚をこのデジモンの進化元の下に置くことで、バトルエリアを離れないようにする？",
                "將1張此數碼寶貝的連線卡片放置在此數碼寶貝的進化元下面，使其不會離開戰鬥區？",
                "将此数码宝贝的1张链接卡牌置于此数码宝贝进化源最下方，使其不会离开战斗区？",
        ),
    }
    ex11_028("EX11-028") {
        SUSPEND_GATE: PromptRef (
            "Suspend 1 Digimon (yours or your opponent's)?",
                "デジモン1体をレストさせる（自分または相手）？",
                "使 1 隻數碼寶貝休息（你或對方的）？",
                "将 1 只数码宝贝转换为休息状态（你或对方的）？",
        ),
        SUSPEND_PICK: PromptRef (
            "Choose 1 Digimon to suspend (yours or your opponent's)",
                "レストさせるデジモンを1体選ぶ（自分または相手）",
                "選擇要使其休息的 1 隻數碼寶貝（你或對方的）",
                "选择要转换为休息状态的 1 只数码宝贝（你或对方的）",
        ),
        PLAY_GATE: PromptRef (
            "Play 1 [Shoto Kazama] from your hand without paying the cost?",
                "手札から[風真照人]を1枚、コストを支払わず登場させる？",
                "從你的手牌不需耗費消耗值登場 1 張「風真照人」？",
                "从手牌不支付费用登场 1 张[风真照人]？",
        ),
    }
    ex11_029("EX11-029") {
        LINK_GATE: PromptRef (
            "Link 1 [Maquinamon] from your hand or this Digimon's digivolution cards to 1 of your Digimon without paying the cost?",
                "自分の手札かこのデジモンの進化元から「マキナモン」1枚を自分のデジモン1体にコストを支払わずにリンクする？",
                "從我方手牌或此數碼寶貝的進化元中，將1張「瑪奇納獸」不需耗費消耗值與我方1隻數碼寶貝連線？",
                "从我方手牌或此数码宝贝的进化源中，不支付费用将1张“玛机那兽”与我方1只数码宝贝链接？",
        ),
        LINK_CARD_PICK: PromptRef (
            "Choose 1 [Maquinamon] to link from your hand or this Digimon's digivolution cards",
                "自分の手札かこのデジモンの進化元から、リンクする「マキナモン」1枚を選ぶ",
                "從我方手牌或此數碼寶貝的進化元中，選擇要連線的1張「瑪奇納獸」",
                "从我方手牌或此数码宝贝的进化源中，选择要链接的1张“玛机那兽”",
        ),
        LINK_HOST_PICK: PromptRef (
            "Choose 1 of your Digimon to link the [Maquinamon] to",
                "「マキナモン」をリンクする自分のデジモン1体を選ぶ",
                "選擇要與「瑪奇納獸」連線的我方1隻數碼寶貝",
                "选择要与“玛机那兽”链接的我方1只数码宝贝",
        ),
        PLAY_GATE: PromptRef (
            "Play 1 [Unchained] from your hand or trash without paying the cost?",
                "自分の手札かトラッシュから「アンチェイン」1枚をコストを支払わずに登場させる？",
                "從我方手牌或廢卡區，不需耗費消耗值登場1張「安琴恩」？",
                "从我方手牌或废弃区，不支付费用登场1张“安琴恩”？",
        ),
    }
    ex11_030("EX11-030") {
        PLACE_PICK: PromptRef (
            "Choose 1 [Royal Base] trait Digimon card from your hand to place face up as your bottom security card",
                "自分の手札から、セキュリティの下に表向きで置く、特徴に「ローヤルベース」を持つデジモンカード1枚を選ぶ",
                "從我方手牌中，選擇1張擁有「皇家基地」特徵的數碼寶貝卡，正面朝上放置在我方安全區下面",
                "从我方的手牌中，选择1张拥有“皇家基地”特征的数码宝贝卡牌，正面朝上置于我方安防区最下方",
        ),
    }
    ex11_031("EX11-031") {
        SUSPEND_PICK: PromptRef (
            "Choose your opponent's Digimon or Tamers to suspend (1 for each of your face-up security cards)",
                "レストさせる相手のデジモンかテイマーを選ぶ（自分の表向きのセキュリティ1枚ごとに1体）",
                "選擇要使其休息的對方數碼寶貝或馴獸師（我方安全區每有 1 張正面朝上的卡片，選擇 1 隻）",
                "选择要转换为休息状态的对方数码宝贝或驯兽师（我方每持有 1 张正面朝上的安防卡牌，选择 1 只）",
        ),
        SKIP_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon or Tamers so it can't unsuspend until their turn ends",
                "相手のターン終了までアクティブにならなくなる相手のデジモンかテイマー1体を選ぶ",
                "選擇對方 1 隻數碼寶貝或馴獸師，使其在對方回合結束前無法為活動狀態",
                "选择对方的 1 只数码宝贝或驯兽师，使其直到对方的回合结束为止无法转换为活跃状态",
        ),
        FLIP_GATE: PromptRef (
            "Flip your top face-up security card face down so 1 of your [Royal Base] trait Digimon that would leave the battle area other than by your effects doesn't leave?",
                "自分の表向きのセキュリティを上から1枚裏向きにして、自分の効果以外でバトルエリアを離れようとしている特徴に「ローヤルベース」を持つ自分のデジモン1体を離れさせない？",
                "從我方安全區最上面將 1 張正面朝上的卡片翻成背面朝上，使因我方效果以外的原因即將離開戰鬥區的我方擁有「皇家基地」特徵的數碼寶貝中 1 隻不會離開？",
                "将我方安防区最上方 1 张正面朝上的卡牌变为正面朝下，使因我方效果以外的方式将要离开战斗区的我方拥有“皇家基地”特征的数码宝贝中的 1 只不会离开？",
        ),
    }
    ex11_032("EX11-032") {
        HAND_MAIN_GATE: PromptRef (
            "Place 1 [Galemon] from your trash as your [Pteromon]'s bottom digivolution card to digivolve it into this card for a digivolution cost of 3, ignoring digivolution requirements?",
                "自分のトラッシュから「ゲイルモン」1枚を自分の「プテロモン」の進化元の下に置いて、そのデジモンを進化条件を無視して進化コスト3でこのカードに進化させる？",
                "從我方廢卡區中，將1張「暴風獸」放置在我方「翼角獸」的進化元最下面，使該數碼寶貝無視進化條件耗費進化消耗值3進化成這張卡片？",
                "从我方的废弃区中，将1张“强风兽”置于我方“飞翼兽”的进化源最下方，并将该数码宝贝无视进化条件支付3费用进化成此卡牌？",
        ),
        SUSPEND_PICK: PromptRef (
            "Choose 1 Digimon to suspend",
                "レストさせるデジモンを1体選ぶ",
                "選擇 1 隻要使其休息的數碼寶貝",
                "选择 1 只要转换为休息状态的数码宝贝",
        ),
        PLAY_PICK: PromptRef (
            "Choose 1 green Digimon card with [Avian] or [Bird] in any of its traits from your hand to play without paying the cost (3000 DP maximum, plus 1000 for each suspended Digimon)",
                "自分の手札から、コストを支払わずに登場させる、特徴に「鳥」を含む緑のデジモンカード1枚を選ぶ（DP上限3000、レスト状態のデジモン1体ごとに上限+1000）",
                "從我方手牌，選擇要不需耗費消耗值登場的1張含有「鳥」特徵的綠色數碼寶貝卡片（DP值上限3000，每有1隻休息狀態的數碼寶貝，上限+1000）",
                "从我方手牌，选择要不支付费用登场的1张特征中包含“鸟”的绿色数码宝贝卡牌（DP上限3000，每存在1只休息状态的数码宝贝，上限+1000）",
        ),
        GALEMON_PICK: PromptRef (
            "Choose 1 [Galemon] in your trash to place as your [Pteromon]'s bottom digivolution card",
                "自分の「プテロモン」の進化元の下に置く、自分のトラッシュの「ゲイルモン」を1枚選ぶ",
                "選擇 1 張我方廢卡區的「暴風獸」，作為我方「翼角獸」最下面的進化元",
                "选择 1 张我方废弃区的“强风兽”，作为我方“飞翼兽”最下方的进化源",
        ),
        PTEROMON_PICK: PromptRef (
            "Choose your [Pteromon] to digivolve into this card (cost 3, ignoring requirements)",
                "このカードに進化させる自分の「プテロモン」を選ぶ（コスト3、進化条件を無視）",
                "選擇要進化成此卡片的我方「翼角獸」（進化消耗值3，無視進化條件）",
                "选择要进化成此卡牌的我方“飞翼兽”（进化费用3，无视进化条件）",
        ),
    }
    ex11_033("EX11-033") {
        UNSUSPEND_SELF: PromptRef (
            "Unsuspend this Digimon?",
            "このデジモンをアクティブにする？",
            "要將此數碼寶貝置為活動狀態嗎？",
            "是否将此数码宝贝转换为活跃状态？",
        ),
        PLAY_GATE: PromptRef (
            "Play 1 [Maquinamon] from your hand or this Digimon's link cards without paying the cost?",
                "手札かこのデジモンのリンクカードから[マキナモン]を1枚コストを支払わずに登場させる？",
                "從我方手牌中或此數碼寶貝的連線卡片中，不需耗費消耗值登場1張「瑪奇納獸」？",
                "从我方手牌中或此数码宝贝的链接卡牌中，不支付费用登场1张“玛机那兽”？",
        ),
        PLAY_PICK: PromptRef (
            "Choose 1 [Maquinamon] from your hand or this Digimon's link cards to play without paying the cost",
                "手札かこのデジモンのリンクカードから、コストを支払わずに登場させる「マキナモン」1枚を選ぶ",
                "從我方手牌中或此數碼寶貝的連線卡片中，選擇1張「瑪奇納獸」，不需耗費消耗值登場",
                "从我方手牌中或此数码宝贝的链接卡牌中，选择1张“玛机那兽”，不支付费用登场",
        ),
        SUSPEND_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to suspend",
                "レストさせる相手のデジモンを1体選ぶ",
                "選擇 1 隻要使其休息的對方數碼寶貝",
                "选择 1 只要转换为休息状态的对方数码宝贝",
        ),
        SKIP_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon that can't unsuspend until their turn ends",
                "相手のターン終了までアクティブにならない相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝，直到對方回合結束無法置為活動狀態",
                "选择 1 只对方数码宝贝，直到对方的回合结束无法转换为活跃状态",
        ),
    }
    ex11_034("EX11-034") {
        PLAY_PICK: PromptRef (
            "Choose 1 card with [Royal Base] in its text in your hand to play (play cost -1 for each of your face-up security cards)",
                "登場させる、自分の手札の「ローヤルベース」の記述があるカード1枚を選ぶ（自分の表向きのセキュリティ1枚ごとに、支払う登場コスト-1）",
                "選擇你的手牌中 1 張有記載「皇家基地」的卡片登場（我方安全區每有 1 張正面朝上的卡片，耗費登場消耗值 -1）",
                "选择你的手牌中 1 张记述有“皇家基地”的卡牌登场（我方每持有 1 张正面朝上的安防卡牌，需支付的登场费用 -1）",
        ),
        PLAY_GATE: PromptRef (
            "Play 1 card with [Royal Base] in its text from your hand with the play cost reduced by 1 for each of your face-up security cards?",
                "自分の手札から「ローヤルベース」の記述があるカード1枚を、自分の表向きのセキュリティ1枚ごとに支払う登場コスト-1で登場させる？",
                "從你的手牌登場 1 張有記載「皇家基地」的卡片，我方安全區每有 1 張正面朝上的卡片，耗費登場消耗值 -1？",
                "从你的手牌登场 1 张记述有“皇家基地”的卡牌，我方每持有 1 张正面朝上的安防卡牌，需支付的登场费用 -1？",
        ),
        DELETE_PICK: PromptRef (
            "Choose your opponent's Digimon to delete with total play cost up to 8 plus 2 for each of your face-up security cards",
                "登場コスト合計が8+2×自分の表向きのセキュリティの枚数までになるように、消滅させる相手のデジモンを選ぶ",
                "選擇要消滅的對方數碼寶貝（登場消耗值合計上限為 8 + 2 × 我方安全區正面朝上的卡片張數）",
                "选择要消灭的对方数码宝贝（登场费用合计上限为 8 + 2 × 我方正面朝上的安防卡牌张数）",
        ),
        MODE_TOP: PromptRef (
            "Top", "上", "上面", "最上方",
        ),
        MODE_BOTTOM: PromptRef (
            "Bottom", "下", "下面", "最下方",
        ),
        TOP_BOTTOM_MODE: PromptRef (
            "Security top or bottom?",
                "セキュリティの上か下？",
                "安全區上面或下面？",
                "安防区最上方或最下方？",
        ),
        PLACE_PICK: PromptRef (
            "Choose 1 [Royal Base] trait card from your hand or trash to place face up as your top or bottom security card",
                "自分のセキュリティの上か下に表向きで置く、自分の手札/トラッシュの特徴に「ローヤルベース」を持つカード1枚を選ぶ",
                "選擇你的手牌或廢卡區中 1 張擁有「皇家基地」特徵的卡片，正面朝上放置在我方安全區上面或下面",
                "选择你的手牌或废弃区中 1 张拥有“皇家基地”特征的卡牌，正面朝上置于我方安防区最上方或最下方",
        ),
    }
    ex11_035("EX11-035") {
        UNSUSPEND_PICK: PromptRef (
            "Choose 1 Digimon to unsuspend (yours or your opponent's)",
                "アクティブにするデジモン1体を選ぶ（自分か相手）",
                "選擇 1 隻要置為活動狀態的數碼寶貝（我方或對方的）",
                "选择 1 只要转换为活跃状态的数码宝贝（我方或对方的）",
        ),
        SUSPEND_PICK: PromptRef (
            "Choose 1 Digimon to suspend (yours or your opponent's)",
                "レストさせるデジモン1体を選ぶ（自分か相手）",
                "選擇 1 隻要使其休息的數碼寶貝（我方或對方的）",
                "选择 1 只要转换为休息状态的数码宝贝（我方或对方的）",
        ),
        PLAY_GATE: PromptRef (
            "Play 1 green Digimon card with [Avian] or [Bird] in any of its traits from your hand without paying the cost (3000 DP maximum, plus 2000 for each suspended Digimon)?",
                "自分の手札から、特徴に「鳥」を含む緑のデジモンカード1枚をコストを支払わずに登場させる（DP上限3000、レスト状態のデジモン1体ごとに上限+2000）？",
                "從我方手牌，不需耗費消耗值登場1張含有「鳥」特徵的綠色數碼寶貝卡片（DP值上限3000，每有1隻休息狀態的數碼寶貝，上限+2000）？",
                "从我方手牌，不支付费用登场1张特征中包含“鸟”的绿色数码宝贝卡牌（DP上限3000，每存在1只休息状态的数码宝贝，上限+2000）？",
        ),
        PLAY_PICK: PromptRef (
            "Choose 1 green Digimon card with [Avian] or [Bird] in any of its traits from your hand to play without paying the cost (3000 DP maximum, plus 2000 for each suspended Digimon)",
                "自分の手札から、コストを支払わずに登場させる、特徴に「鳥」を含む緑のデジモンカード1枚を選ぶ（DP上限3000、レスト状態のデジモン1体ごとに上限+2000）",
                "從我方手牌，選擇要不需耗費消耗值登場的1張含有「鳥」特徵的綠色數碼寶貝卡片（DP值上限3000，每有1隻休息狀態的數碼寶貝，上限+2000）",
                "从我方手牌，选择要不支付费用登场的1张特征中包含“鸟”的绿色数码宝贝卡牌（DP上限3000，每存在1只休息状态的数码宝贝，上限+2000）",
        ),
    }
    ex11_036("EX11-036") {
        SUSPEND_PICK: PromptRef (
            "Choose 2 of your opponent's Digimon or Tamers to suspend",
                "レストさせる相手のデジモンかテイマーを2体選ぶ",
                "選擇 2 隻要使其休息的對方數碼寶貝或馴獸師",
                "选择 2 只要转换为休息状态的对方数码宝贝或驯兽师",
        ),
        SKIP_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon or Tamers that can't unsuspend until their turn ends",
                "相手のターン終了までアクティブにならない相手のデジモンかテイマーを1体選ぶ",
                "選擇 1 隻對方數碼寶貝或馴獸師，直到對方回合結束無法置為活動狀態",
                "选择 1 只对方数码宝贝或驯兽师，直到对方的回合结束无法转换为活跃状态",
        ),
        DIGIVOLVE_GATE: PromptRef (
            "Digivolve 1 of your other Digimon into a black Digimon card with [Maquinamon] in its text in your hand without paying the cost?",
                "他の自分のデジモン1体を、手札の「マキナモン」の記述がある黒のデジモンカードにコストを支払わずに進化させる？",
                "將我方1隻其他的數碼寶貝，不需耗費消耗值進化成我方手牌中有記載「瑪奇納獸」的黑色數碼寶貝卡？",
                "将我方另1只数码宝贝，不支付费用进化成我方手牌中记述有“玛机那兽”的黑色数码宝贝卡牌？",
        ),
        TARGET_PICK: PromptRef (
            "Choose the black Digimon card with [Maquinamon] in its text in your hand to digivolve into",
                "進化先にする、手札の黒の[マキナモン]の記述があるデジモンカードを1枚選ぶ",
                "選擇要進化成的、我方手牌中有記載「瑪奇納獸」的黑色數碼寶貝卡",
                "选择要进化成的、我方手牌中记述有“玛机那兽”的黑色数码宝贝卡牌",
        ),
        SOURCE_PICK: PromptRef (
            "Choose 1 of your other Digimon to digivolve into that card",
                "そのカードに進化させる他の自分のデジモン1体を選ぶ",
                "選擇我方1隻其他的數碼寶貝進化成該卡",
                "选择我方另1只数码宝贝进化成该卡牌",
        ),
        LINK_SUSPEND_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to suspend",
                "レストさせる相手のデジモンを1体選ぶ",
                "選擇 1 隻要使其休息的對方數碼寶貝",
                "选择 1 只要转换为休息状态的对方数码宝贝",
        ),
    }
    ex11_038("EX11-038") {
        COST_GATE: PromptRef (
            "Trash 1 card with the [Mineral] or [Rock] trait from your hand or your Digimon's digivolution cards to ＜Draw 1＞?",
                "自分の手札か自分のデジモンの進化元から、特徴に「鉱物型」か「鉱石型」を持つカード1枚を破棄して、≪1ドロー≫する？",
                "從我方手牌或我方數碼寶貝的進化元中，廢除1張擁有「礦物型」或「礦石型」特徵的卡片，並《1抽》？",
                "从我方手牌或我方数码宝贝的进化源中，丢弃1张拥有“矿物型”或“矿石型”特征的卡牌，并《抽1张卡》？",
        ),
        COST_PICK: PromptRef (
            "Choose 1 card with the [Mineral] or [Rock] trait from your hand or your Digimon's digivolution cards to trash",
                "自分の手札か自分のデジモンの進化元から、破棄する、特徴に「鉱物型」か「鉱石型」を持つカード1枚を選ぶ",
                "從我方手牌或我方數碼寶貝的進化元中，選擇要廢除的1張擁有「礦物型」或「礦石型」特徵的卡片",
                "从我方手牌或我方数码宝贝的进化源中，选择要丢弃的1张拥有“矿物型”或“矿石型”特征的卡牌",
        ),
    }
    ex11_039("EX11-039") {
        PLAY_GATE: PromptRef (
            "Play 1 [Altea] from your hand without paying the cost?",
                "手札の[アルテア]を1枚、コストを支払わず登場させる？",
                "從我方手牌中，不需耗費消耗值登場1張「阿爾提亞」？",
                "从我方的手牌中，不支付费用登场1张“阿尔迪亚”？",
        ),
        PLAY_PICK: PromptRef (
            "Choose 1 [Altea] from your hand to play without paying the cost",
                "コストを支払わず登場させる手札の[アルテア]を1枚選ぶ",
                "從我方手牌中，選擇1張「阿爾提亞」，不需耗費消耗值登場",
                "从我方的手牌中，选择1张“阿尔迪亚”，不支付费用登场",
        ),
    }
    ex11_040("EX11-040") {
        LINK_GATE: PromptRef (
            "Link 1 [Maquinamon] from your hand or this Digimon's digivolution cards to 1 of your Digimon without paying the cost?",
                "手札かこのデジモンの進化元から[マキナモン]を1枚、自分のデジモン1体にコストを支払わずリンクする？",
                "從你的手牌或此數碼寶貝的進化元中，將 1 張「瑪奇納獸」不需耗費消耗值與我方 1 隻數碼寶貝連線？",
                "从你的手牌或此数码宝贝的进化源中，不支付费用将 1 张“玛机那兽”与我方 1 只数码宝贝链接？",
        ),
        LINK_CARD_PICK: PromptRef (
            "Choose the [Maquinamon] to link (from your hand or this Digimon's digivolution cards)",
                "リンクする[マキナモン]を、手札かこのデジモンの進化元から選ぶ",
                "選擇要連線的[瑪奇納獸]（手牌或本數碼寶貝進化元）",
                "选择要链接的[玛机那兽]（手牌或本数码宝贝进化源）",
        ),
        LINK_HOST_PICK: PromptRef (
            "Choose 1 of your Digimon to link the [Maquinamon] to",
                "[マキナモン]をリンクする自分のデジモンを1体選ぶ",
                "選擇要連線[瑪奇納獸]的你的數碼寶貝 1 隻",
                "选择要链接[玛机那兽]的你的数码宝贝 1 只",
        ),
        PLAY_GATE: PromptRef (
            "Play 1 [Unchained] from your hand or trash without paying the cost?",
                "手札かトラッシュから[アンチェイン]を1枚、コストを支払わず登場させる？",
                "從你的手牌或廢卡區不需耗費消耗值登場 1 張「安琴恩」？",
                "从手牌或废弃区不支付费用登场 1 张[安琴恩]？",
        ),
    }
    ex11_041("EX11-041") {
        DEDIGIVOLVE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to ＜De-Digivolve 1＞",
                "≪退化1≫する相手のデジモンを1体選ぶ",
                "選擇要進行《退化1》的 1 隻對方數碼寶貝",
                "选择要进行《退化1》的 1 只对方数码宝贝",
        ),
        EVO_CARD: PromptRef (
            "Choose 1 [Invisimon] in your hand for this Digimon to digivolve into without paying the cost",
                "自分の手札から、このデジモンがコストを支払わずに進化する「インビジモン」1枚を選ぶ",
                "從我方手牌，選擇此數碼寶貝要不需耗費消耗值進化成的1張「隱形獸」",
                "从我方手牌，选择此数码宝贝要不支付费用进化成的1张“隐形突袭兽”",
        ),
        PLACE_GATE: PromptRef (
            "Place this Digimon's top stacked card face up as the bottom security card?",
                "このデジモンの一番上のカードを表向きで自分のセキュリティの下に置く？",
                "將此數碼寶貝最上面的1張卡片正面朝上放置在我方安全區下面？",
                "将此数码宝贝最上方的1张卡牌正面朝上置于我方安防区最下方？",
        ),
    }
