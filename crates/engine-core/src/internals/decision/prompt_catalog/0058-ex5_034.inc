    ex5_034("EX5-034") {
        SUSPEND_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to suspend",
                "レストさせる相手のデジモンを1体選ぶ",
                "選擇 1 隻要使其休息的對方數碼寶貝",
                "选择 1 只要转换为休息状态的对方数码宝贝",
        ),
        DEBUFF_GATE: PromptRef (
            "Have 1 of your opponent's Digimon get -4000 DP and ＜Security A. -1＞ until the end of their turn?",
                "相手のターン終了まで、相手のデジモン1体をDP-4000し、≪Sアタック-1≫を与える？",
                "使1隻對方數碼寶貝在對方回合結束前DP值-4000，並獲得《S攻擊-1》？",
                "使1只对方的数码宝贝直到对方的回合结束为止DP-4000，并获得《安防攻击-1》效果？",
        ),
        DEBUFF_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to get -4000 DP and ＜Security A. -1＞ until the end of your opponent's turn",
                "相手のターン終了までDP-4000し、≪Sアタック-1≫を与える相手のデジモンを1体選ぶ",
                "選擇1隻對方數碼寶貝，使其在對方回合結束前DP值-4000，並獲得《S攻擊-1》",
                "选择1只对方的数码宝贝，使其直到对方的回合结束为止DP-4000，并获得《安防攻击-1》效果",
        ),
    }
    ex5_039("EX5-039") {
        SUSPEND_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with DP ≤ this Digimon's DP to suspend",
                "レストさせる、このデジモンのDP以下の相手のデジモンを1体選ぶ",
                "選擇要使其休息的對方 1 隻 DP值低於等於此數碼寶貝的 DP值的數碼寶貝",
                "选择要转换为休息状态的对方1只DP不高于此数码宝贝DP的数码宝贝",
        ),
    }
    ex5_041("EX5-041") {
        SUSPEND_PICK: PromptRef (
            "Choose your opponent's Digimon to suspend (1 per your Digimon with the [Deva] or [Four Sovereigns] trait)",
                "レストさせる相手のデジモンを選ぶ（特徴に「デーヴァ」か「四聖獣」を持つ自分のデジモン1体ごとに1体）",
                "選擇要使其休息的對方數碼寶貝（我方每有1隻擁有「十二神將」或「四聖獸」特徵的數碼寶貝，使1隻休息）",
                "选择要转换为休息状态的对方数码宝贝（我方每存在1只拥有“十二神将”或“四圣兽”特征的数码宝贝，将1只转换为休息状态）",
        ),
        DELETE_SUSPENDED_PICK: PromptRef (
            "Choose 1 of your opponent's suspended Digimon to delete",
                "消滅させる、レスト状態の相手のデジモンを1体選ぶ",
                "選擇要消滅的、對方休息狀態的數碼寶貝 1 隻",
                "选择要消灭的、对方处于休息状态的数码宝贝 1 只",
        ),
    }
    ex5_043("EX5-043") {
        PLAY_GATE: PromptRef (
            "Play 1 green Digimon card from your hand with the play cost reduced by 4, and by a further 3 if this Digimon has a card with [Leopardmon] in its name or [X Antibody] in its digivolution cards?",
                "自分の手札から緑のデジモンカード1枚を登場コスト-4で登場させる？（このデジモンの進化元に名称に「ドゥフトモン」を含むカードか「X抗体」があるなら、さらに-3）",
                "從我方手牌中，以登場消耗值-4登場1張綠色數碼寶貝卡？（若此數碼寶貝的進化元有名稱包含「芳香獸」的卡片或「X抗體」，再-3）",
                "从我方的手牌中，以登场费用-4登场1张绿色数码宝贝卡牌？（若此数码宝贝的进化源中存在名称中包含“芳香兽”的卡牌或“X抗体”，则再-3）",
        ),
        PLAY_PICK: PromptRef (
            "Choose 1 green Digimon card from your hand to play with the reduced play cost",
                "自分の手札から、登場コストを減らして登場させる緑のデジモンカード1枚を選ぶ",
                "從我方手牌中，選擇要以減少登場消耗值登場的1張綠色數碼寶貝卡",
                "从我方的手牌中，选择要以减少登场费用登场的1张绿色数码宝贝卡牌",
        ),
        RETURN_GATE: PromptRef (
            "Return 1 of your opponent's Digimon with 5000 DP or less to the hand, adding 3000 to this limit for each of your other Digimon?",
                "DP5000以下の相手のデジモン1体を手札に戻す？（他の自分のデジモン1体ごとに、このDP上限+3000）",
                "將1隻DP值5000以下的對方數碼寶貝放回手牌？（我方每有1隻其他的數碼寶貝，此DP值上限+3000）",
                "将1只DP不高于5000的对方数码宝贝放回到其手牌中？（我方场上每存在1只其它数码宝贝，此DP上限+3000）",
        ),
        RETURN_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with 5000 DP or less to return to the hand, adding 3000 to this limit for each of your other Digimon",
                "手札に戻すDP5000以下の相手のデジモンを1体選ぶ（他の自分のデジモン1体ごとに、このDP上限+3000）",
                "選擇要放回手牌的1隻DP值5000以下的對方數碼寶貝（我方每有1隻其他的數碼寶貝，此DP值上限+3000）",
                "选择要放回到其手牌中的1只DP不高于5000的对方数码宝贝（我方场上每存在1只其它数码宝贝，此DP上限+3000）",
        ),
    }
    ex5_044("EX5-044") {
        ADD_LEOMON: PromptRef (
            "Add 1 revealed card with [Leomon] in its name to your hand",
                "オープンしたカードから、名称に「レオモン」を含むカードを1枚手札に加える",
                "從翻開的卡片中選擇 1 張名稱包含「獅子獸」的卡片加入手牌",
                "从翻开的卡牌中选择1张名称中包含“狮子兽”的卡牌加入手牌",
        ),
        DEDIGIVOLVE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to ＜De-Digivolve 1＞",
                "≪退化1≫させる相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝進行《退化1》",
                "选择 1 只对方数码宝贝进行《退化1》",
        ),
    }
    ex5_045("EX5-045") {
        PLAY_SUKAMON: PromptRef (
            "Play 1 revealed Digimon card with [Sukamon] in its name without paying the cost (or decline)",
                "オープンしたカードから、名称に「スカモン」を含むデジモンカード1枚をコストを支払わず登場させる（登場しなくてもよい）",
                "從翻開的卡片中不需耗費消耗值登場 1 張名稱包含「大便獸」的數碼寶貝卡（可不登場）",
                "从翻开的卡牌中不支付费用登场1张名称中包含“大便兽”的数码宝贝卡牌（可不登场）",
        ),
        ONDEL_PLAY_GATE: PromptRef (
            "Play 1 [Chuumon] from your trash suspended without paying the cost?",
                "自分のトラッシュから「チューモン」1枚をコストを支払わずレスト状態で登場させる？",
                "從我方廢卡區不需耗費消耗值以休息狀態登場 1 張「老鼠獸」？",
                "从我方废弃区不支付费用以休息状态登场1张“吱吱兽”？",
        ),
        ONDEL_PLAY_PICK: PromptRef (
            "Choose 1 Chuumon in your trash to play suspended without paying the cost",
                "自分のトラッシュから、コストを支払わずレスト状態で登場させる「チューモン」1枚を選ぶ",
                "選擇我方廢卡區中要不需耗費消耗值以休息狀態登場的 1 張「老鼠獸」",
                "选择我方废弃区中要不支付费用以休息状态登场的1张“吱吱兽”",
        ),
    }
    ex5_046("EX5-046") {
        COST_PICK: PromptRef (
            "Choose 1 card with [Etemon] or [Sukamon] in its name in your hand to trash as the cost to return this card to the hand",
                "このカードを手札に戻すため、コストとして破棄する、手札の名称に「エテモン」か「スカモン」を含むカードを1枚選ぶ",
                "選擇1張我方手牌中名稱包含「悟空獸」或「大便獸」的卡片作為費用廢除，將這張卡片放回手牌",
                "选择1张我方手牌中名称中包含“猿猴兽”或“大便兽”的卡牌作为费用丢弃，将此卡牌放回到手牌中",
        ),
        PREVENT_GATE: PromptRef (
            "Delete 1 other Digimon with [Sukamon] in its name to prevent this Digimon's deletion?",
                "名称に「スカモン」を含む他のデジモン1体を消滅させることで、このデジモンの消滅を防ぐ？",
                "消滅1隻其他名稱包含「大便獸」的數碼寶貝，使此數碼寶貝不會消滅？",
                "消灭另1只名称中包含“大便兽”的数码宝贝，使此数码宝贝不会被消灭？",
        ),
        PREVENT_COST_PICK: PromptRef (
            "Choose 1 other Digimon with [Sukamon] in its name to delete as the cost to prevent this deletion",
                "このデジモンの消滅を防ぐため、名称に「スカモン」を含む他のデジモン1体を選んで消滅させる",
                "選擇要消滅的1隻其他名稱包含「大便獸」的數碼寶貝，作為使此數碼寶貝不會消滅的代價",
                "选择要消灭的另1只名称中包含“大便兽”的数码宝贝，作为使此数码宝贝不会被消灭的代价",
        ),
    }
    ex5_047("EX5-047") {
        DV_GATE: PromptRef (
            "Digivolve this Digimon into a Digimon card with [Leomon] in its name in your hand with the digivolution cost reduced by 1?",
                "このデジモンを、自分の手札の名称に「レオモン」を含むデジモンカードに、支払う進化コストを1減らして進化させる？",
                "讓此數碼寶貝耗費進化消耗值-1進化成我方手牌中名稱包含「獅子獸」的數碼寶貝卡片？",
                "让此数码宝贝以需支付的进化费用-1进化成我方手牌中名称中包含“狮子兽”的数码宝贝卡牌？",
        ),
        DV_TARGET_PICK: PromptRef (
            "Choose 1 Digimon card with [Leomon] in its name in your hand to digivolve into",
                "進化先の、自分の手札の名称に「レオモン」を含むデジモンカード1枚を選ぶ",
                "選擇要進化成的我方手牌中1張名稱包含「獅子獸」的數碼寶貝卡片",
                "选择要进化成的我方手牌中1张名称中包含“狮子兽”的数码宝贝卡牌",
        ),
        DEDIGIVOLVE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to ＜De-Digivolve 1＞",
                "≪退化1≫させる相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝進行《退化1》",
                "选择 1 只对方数码宝贝进行《退化1》",
        ),
    }
    ex5_048("EX5-048") {
        DEBUFF_GRANT_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to get -3000 DP and gain \"[Start of Your Main Phase] This Digimon attacks.\" until the end of your opponent's turn",
                "相手のターン終了までDP-3000し、「【自分のメインフェイズ開始時】このデジモンでアタックする。」の効果を与える相手のデジモン1体を選ぶ",
                "選擇對方 1 隻數碼寶貝，在對方回合結束前 DP值-3000，並獲得「【我方主要階段開始時】使用此數碼寶貝進行攻擊。」的效果",
                "选择对方1只数码宝贝，直到对方的回合结束为止DP-3000，并获得“【我方的主要阶段开始时】用此数码宝贝进行攻击。”效果",
        ),
        REVEAL_GATE: PromptRef (
            "Reveal the top 3 cards of your deck to optionally play 1 black or yellow Digimon card with a play cost of 3 or less without paying the cost?",
                "自分のデッキの上から3枚をオープンし、その中の黒/黄の登場コスト3以下のデジモンカード1枚をコストを支払わず登場させる（登場しないこともできる）？",
                "翻開我方卡組最上面 3 張卡片，從其中選擇 1 張黑色或黃色、登場消耗值 3 以下的數碼寶貝卡不需耗費消耗值登場（可不登場）？",
                "翻开我方卡组最上方的3张卡牌，从其中选择1张登场费用不高于3的黑色或黄色数码宝贝卡牌不支付费用登场（可不登场）？",
        ),
        PLAY_PICK: PromptRef (
            "Play 1 revealed black/yellow Digimon card with a play cost of 3 or less without paying the cost (or decline)",
                "オープンしたカードから、黒/黄の登場コスト3以下のデジモンカード1枚をコストを支払わず登場させる（登場しなくてもよい）",
                "從翻開的卡片中不需耗費消耗值登場 1 張黑色或黃色、登場消耗值 3 以下的數碼寶貝卡（可不登場）",
                "从翻开的卡牌中不支付费用登场1张登场费用不高于3的黑色或黄色数码宝贝卡牌（可不登场）",
        ),
    }
    ex5_049("EX5-049") {
        RETURN_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with 4000 DP or less to return to the bottom of the deck",
                "デッキの下に戻す、DP4000以下の相手のデジモンを1体選ぶ",
                "選擇要放回卡組下面的1隻DP值4000以下的對方數碼寶貝",
                "选择要放回到其卡组最下方的1只DP不高于4000的对方数码宝贝",
        ),
    }
    ex5_053("EX5-053") {
        HIGHEST_COST_PICK: PromptRef (
            "Choose 1 of your opponent's highest play cost Digimon to delete",
                "消滅させる、相手の最も登場コストの高いデジモンを1体選ぶ",
                "選擇要消滅的、對方登場消耗值最高的數碼寶貝 1 隻",
                "选择要消灭的、对方登场费用最高的数码宝贝 1 只",
        ),
    }
    ex5_054("EX5-054") {
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon or Tamers with an eligible play cost to delete",
                "消滅させる、登場コストが対象の相手のデジモン/テイマーを1体選ぶ",
                "選擇要消滅的對方 1 隻登場消耗值符合條件的數碼寶貝或馴獸師",
                "选择要消灭的、登场费用符合的对方数码宝贝或驯兽师 1 只",
        ),
        PLACE_GATE: PromptRef (
            "Place 1 card with [Etemon] or [Sukamon] in its name from your hand on top of your security to switch this attack's target to this Digimon or the player?",
                "自分の手札の名称に「エテモン」/「スカモン」を含むカード1枚を自分のセキュリティの上に置いて、アタックの対象をこのデジモンかプレイヤーに変更する？",
                "將我方手牌中 1 張名稱包含「悟空獸」/「大便獸」的卡片放置在我方安全區上面，以將此攻擊的對象變為此數碼寶貝或玩家？",
                "将我方手牌中1张名称中包含“猿猴兽”/“大便兽”的卡牌置于我方安防区最上方，以将此攻击的目标变更为此数码宝贝或玩家？",
        ),
        PLACE_PICK: PromptRef (
            "Choose 1 card with [Etemon] or [Sukamon] in its name in your hand to place on top of your security",
                "自分のセキュリティの上に置く、自分の手札の名称に「エテモン」/「スカモン」を含むカード1枚を選ぶ",
                "選擇我方手牌中要放置在我方安全區上面的 1 張名稱包含「悟空獸」/「大便獸」的卡片",
                "选择我方手牌中要置于我方安防区最上方的1张名称中包含“猿猴兽”/“大便兽”的卡牌",
        ),
        SWITCH_MODE: PromptRef (
            "Switch the attack target to this Digimon or the player?",
                "アタックの対象をこのデジモンかプレイヤーに変更する",
                "將攻擊對象變為此數碼寶貝或玩家",
                "将攻击目标变更为此数码宝贝或玩家",
        ),
        MODE_THIS_DIGIMON: PromptRef (
            "This Digimon", "このデジモン", "此數碼寶貝", "此数码宝贝",
        ),
        MODE_THE_PLAYER: PromptRef (
            "The player", "プレイヤー", "玩家", "玩家",
        ),
    }
    ex5_055("EX5-055") {
        DEDIGI_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to De-Digivolve 1",
                "≪退化1≫する相手のデジモンを1体選ぶ",
                "選擇要進行《退化1》的對方數碼寶貝 1 隻",
                "选择要进行《退化1》的对方数码宝贝 1 只",
        ),
        RETURN6_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with 6000 DP or less to return to the bottom of the deck",
                "デッキの下に戻す、DP6000以下の相手のデジモンを1体選ぶ",
                "選擇要放回卡組下面的1隻DP值6000以下的對方數碼寶貝",
                "选择要放回到其卡组最下方的1只DP不高于6000的对方数码宝贝",
        ),
        RETURN4_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with 4000 DP or less to return to the bottom of the deck",
                "デッキの下に戻す、DP4000以下の相手のデジモンを1体選ぶ",
                "選擇要放回卡組下面的1隻DP值4000以下的對方數碼寶貝",
                "选择要放回到其卡组最下方的1只DP不高于4000的对方数码宝贝",
        ),
    }
    ex5_056("EX5-056") {
        TRASH_PICK: PromptRef (
            "Choose 1 card in your hand to trash",
                "破棄する手札のカードを1枚選ぶ",
                "選擇要廢除的手牌卡片 1 張",
                "选择要丢弃的手牌卡牌 1 张",
        ),
    }
    ex5_057("EX5-057") {
        RETURN_GATE: PromptRef (
            "Trash 1 card in your hand to return 1 Digimon card with the Dark Animal or Shaman trait from your trash to your hand?",
                "自分の手札1枚を破棄して、自分のトラッシュから特徴に「魔獣型」/「神人型」を持つデジモンカード1枚を手札に戻す？",
                "廢除我方 1 張手牌，將我方廢卡區中 1 張擁有「魔獸型」/「神人型」特徵的數碼寶貝卡放回手牌？",
                "丢弃我方1张手牌，将我方废弃区中1张拥有“魔兽型”/“神人型”特征的数码宝贝卡牌放回到手牌？",
        ),
        TRASH_PICK: PromptRef (
            "Choose 1 card in your hand to trash as the cost",
                "代償として破棄する自分の手札1枚を選ぶ",
                "選擇要作為代價廢除的我方 1 張手牌",
                "选择要作为代价丢弃的我方1张手牌",
        ),
        RETURN_PICK: PromptRef (
            "Choose 1 Digimon card with the Dark Animal or Shaman trait in your trash to return to your hand, or skip",
                "手札に戻す、自分のトラッシュの特徴に「魔獣型」/「神人型」を持つデジモンカード1枚を選ぶ（戻さないこともできる）",
                "選擇我方廢卡區中要放回手牌的 1 張擁有「魔獸型」/「神人型」特徵的數碼寶貝卡，或略過",
                "选择我方废弃区中要放回到手牌的1张拥有“魔兽型”/“神人型”特征的数码宝贝卡牌，或跳过",
        ),
    }
    ex5_059("EX5-059") {
        RETALIATION_PICK: PromptRef (
            "Choose 1 of your Digimon to gain ＜Retaliation＞ until the end of your opponent's turn",
                "相手のターンの終わりまで≪道連れ≫を得る、自分のデジモンを1体選ぶ",
                "選擇 1 隻我方數碼寶貝獲得《同行》（直到對方回合結束）",
                "选择 1 只我方数码宝贝获得《同归于尽》（直到对方的回合结束）",
        ),
    }
    ex5_060("EX5-060") {
        OPP_PLAY_PICK: PromptRef (
            "Choose 1 level 4 or lower Digimon card in your trash to play suspended without paying the cost; its [On Play] effects don't activate",
                "自分のトラッシュからコストを支払わずレスト状態で登場させるLv.4以下のデジモンカード1枚を選ぶ（【登場時】効果は発揮しない）",
                "從自身廢卡區選擇 1 張 Lv.4以下的數碼寶貝卡不需耗費消耗值以休息狀態登場（不會發揮【登場時】效果）",
                "从自身废弃区选择1张等级不高于Lv.4的数码宝贝卡牌，不支付费用以休息状态登场（不发动【登场时】效果）",
        ),
        SELF_PLAY_GATE: PromptRef (
            "Play 1 purple Digimon card with a level less than or equal to the opponent's just-played Digimon from your trash without paying the cost?",
                "自分のトラッシュから、登場した相手のデジモンのLv.以下の紫のデジモンカード1枚をコストを支払わず登場させる？",
                "從我方廢卡區不需耗費消耗值登場 1 張 Lv.低於等於對方剛登場數碼寶貝的 Lv.的紫色數碼寶貝卡？",
                "从我方废弃区不支付费用登场1张Lv.不高于对方刚登场数码宝贝Lv.的紫色数码宝贝卡牌？",
        ),
        SELF_PLAY_PICK: PromptRef (
            "Choose 1 purple Digimon card in your trash with a level less than or equal to the opponent's just-played Digimon to play without paying the cost",
                "自分のトラッシュから、コストを支払わず登場させる、登場した相手のデジモンのLv.以下の紫のデジモンカード1枚を選ぶ",
                "選擇我方廢卡區中要不需耗費消耗值登場的 1 張 Lv.低於等於對方剛登場數碼寶貝的 Lv.的紫色數碼寶貝卡",
                "选择我方废弃区中要不支付费用登场的1张Lv.不高于对方刚登场数码宝贝Lv.的紫色数码宝贝卡牌",
        ),
    }
    ex5_061("EX5-061") {
        ON_PLAY_GATE: PromptRef (
            "Play 1 purple level 3 Digimon card from your trash without paying the cost?",
                "自分のトラッシュから、紫のLv.3のデジモンカード1枚をコストを支払わずに登場させる？",
                "從我方廢卡區中，不需耗費消耗值登場1張紫色Lv.3的數碼寶貝卡？",
                "从我方的废弃区中，不支付费用登场1张Lv.3的紫色数码宝贝卡牌？",
        ),
        INH_UNSUSPEND_GATE: PromptRef (
            "Delete 1 of your other Digimon to unsuspend this Digimon?",
                "あなたの他のデジモンを1体消滅させて、このデジモンをアクティブにする？",
                "消滅我方1隻其他的數碼寶貝，將此數碼寶貝置為活動狀態？",
                "消灭我方的另1只数码宝贝，并将此数码宝贝转换为活跃状态？",
        ),
        INH_DELETE_PICK: PromptRef (
            "Choose 1 of your other Digimon to delete",
                "消滅させるあなたの他のデジモンを1体選ぶ",
                "選擇要消滅的你的另 1 隻數碼寶貝",
                "选择要消灭的你的另 1 只数码宝贝",
        ),
    }
    ex5_062("EX5-062") {
        TRASH_PROMPT: PromptRef (
            "Trash up to 3 cards in your hand (each further reduces the play cost by 1)",
                "手札を3枚まで破棄する（1枚につき登場コストをさらに-1）",
                "廢除我方手牌至多3張（每張使登場消耗值再-1）",
                "丢弃最多 3 张手牌（每张使登场费用再 -1）",
        ),
        PLAY_PROMPT: PromptRef (
            "Choose 1 purple Digimon card from your trash to play with its play cost reduced by 3, plus 1 for each card trashed by this effect",
                "自分のトラッシュから、支払う登場コストを3とこの効果で破棄したカードの枚数だけ減らして登場させる、紫のデジモンカード1枚を選ぶ",
                "從我方廢卡區選擇1張紫色數碼寶貝卡片，以登場消耗值減3、再減去此效果廢除的卡片張數登場",
                "从我方废弃区选择1张紫色数码宝贝卡牌，以登场费用减3、再减去此效果丢弃的卡牌张数登场",
        ),
        DELETE_PROMPT: PromptRef (
            "Choose 1 of your opponent's level 5 or lower Digimon to delete",
                "消滅させる相手のLv.5以下のデジモンを1体選ぶ",
                "選擇要消滅的對方Lv.5以下數碼寶貝 1 隻",
                "选择要消灭的对方等级不高于Lv.5数码宝贝 1 只",
        ),
    }
    ex5_063("EX5-063") {
        HIGHEST_PICK: PromptRef (
            "Choose 1 of your opponent's highest level Digimon to delete",
                "消滅させる最もLv.の高い相手のデジモン1体を選ぶ",
                "選擇要消滅的對方 1 隻 Lv.最高的數碼寶貝",
                "选择要消灭的对方1只Lv.最高的数码宝贝",
        ),
        LOWEST_PICK: PromptRef (
            "Choose 1 of your opponent's lowest level Digimon to delete",
                "消滅させる最もLv.の低い相手のデジモン1体を選ぶ",
                "選擇要消滅的對方 1 隻 Lv.最低的數碼寶貝",
                "选择要消灭的对方1只Lv.最低的数码宝贝",
        ),
    }
    ex5_064("EX5-064") {
        TARGET_PICK: PromptRef (
            "Choose 1 Digimon card in your hand to digivolve into without paying the cost",
                "コストを支払わずに進化する先の手札のデジモンカードを1枚選ぶ",
                "選擇要不需耗費消耗值進化成的手牌中1張數碼寶貝卡",
                "选择要不支付费用进化成的手牌中1张数码宝贝卡牌",
        ),
        SOURCE_PICK: PromptRef (
            "Choose 1 of your Digimon to digivolve without paying the cost",
                "コストを支払わずに進化させる自分のデジモンを1体選ぶ",
                "選擇要不需耗費消耗值進化的我方1隻數碼寶貝",
                "选择要不支付费用进化的我方1只数码宝贝",
        ),
        CYCLE_PICK: PromptRef (
            "Choose 1 of your [Light Fang] or [Night claw] trait Digimon to place its top card as its bottom digivolution card",
                "重ねられているカードを上から1枚そのデジモンの進化元の下に置く、特徴に「ライトファング」/「ナイトクロウ」を持つ自分のデジモンを1体選ぶ",
                "選擇我方1隻擁有「光之牙」/「夜之爪」特徵的數碼寶貝，將疊放在其最上面的1張卡片放置在其進化元最下面",
                "选择我方1只拥有“光之牙”/“夜之爪”特征的数码宝贝，将重叠在其最上方的1张卡牌置于其进化源最下方",
        ),
        GATE: PromptRef (
            "Suspend this Tamer and place the top card of 1 of your [Light Fang] or [Night claw] trait Digimon as its bottom digivolution card to let 1 of your Digimon digivolve into a Digimon card in your hand without paying the cost?",
                "このテイマーをレストさせ、特徴に「ライトファング」/「ナイトクロウ」を持つ自分のデジモンに重ねられているカードを上から1枚そのデジモンの進化元の下に置くことで、自分のデジモン1体を手札のデジモンカードにコストを支払わずに進化できる効果を使う？",
                "使此馴獸師休息，將疊放在我方1隻擁有「光之牙」/「夜之爪」特徵的數碼寶貝最上面的1張卡片放置在該數碼寶貝的進化元最下面，讓我方1隻數碼寶貝可以不需耗費消耗值進化成手牌中的數碼寶貝卡？",
                "将此驯兽师转换为休息状态，将重叠在我方1只拥有“光之牙”/“夜之爪”特征的数码宝贝最上方的1张卡牌置于该数码宝贝进化源最下方，并可以不支付费用将我方1只数码宝贝进化成手牌中的数码宝贝卡牌？",
        ),
    }
    ex5_065("EX5-065") {
        SUSPEND_GATE: PromptRef (
            "Suspend this Tamer to gain 1 memory?",
                "このテイマーをレストさせることで、メモリー+1？",
                "使此馴獸師休息，記憶體+1？",
                "将此驯兽师转换为休息状态，内存值+1？",
        ),
        BOX1_GATE: PromptRef (
            "Play 1 card from the digivolution cards of 1 of your Digimon with the [Night Claw] or [Light Fang] trait, with the same level as that Digimon, without paying the cost? Then, you may DNA digivolve 2 of your Digimon into a Digimon card in your hand. The played Digimon returns to the hand at the end of the turn.",
                "特徴に「ナイトクロウ」か「ライトファング」を持つ自分のデジモンの進化元から、そのデジモンと同じLv.のカード1枚をコストを支払わずに登場させる？その後、自分のデジモン2体で手札のデジモンカードにジョグレス進化できる。登場したデジモンはターン終了時に手札に戻る。",
                "從我方擁有「夜之爪」或「光之牙」特徵的數碼寶貝的進化元中，使1張與該數碼寶貝相同Lv.的卡片不需耗費消耗值登場？之後，可將我方2隻數碼寶貝合體進化成我方手牌中的數碼寶貝卡片。登場的數碼寶貝在回合結束時放回手牌。",
                "从我方拥有“夜之爪”或“光之牙”特征的数码宝贝进化源中，不支付费用登场1张与该数码宝贝Lv.相同的卡牌？此后，可以将我方2只数码宝贝合步进化成我方手牌中的数码宝贝卡牌。登场的数码宝贝在回合结束时放回到手牌中。",
        ),
        UNDER_PICK: PromptRef (
            "Choose 1 digivolution card with the same level as its Digimon to play without paying the cost",
                "そのデジモンと同じLv.の進化元カードから、コストを支払わずに登場させる1枚を選ぶ",
                "選擇要不需耗費消耗值登場的1張與該數碼寶貝相同Lv.的進化元卡片",
                "选择要不支付费用登场的1张与该数码宝贝Lv.相同的进化源卡牌",
        ),
        DNA_SET_PROMPT: PromptRef (
            "Choose a Digimon card in your hand and 2 of your Digimon to DNA digivolve, or decline",
                "ジョグレス進化先となる手札のデジモンカードと、自分のデジモン2体を選ぶ（進化しなくてもよい）",
                "選擇合體進化的手牌數碼寶貝卡片與我方2隻數碼寶貝，或選擇不進化",
                "选择合步进化的手牌数码宝贝卡牌与我方2只数码宝贝，或选择不进化",
        ),
    }
    ex5_066("EX5-066") {
        DELETE_LOWEST_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with the lowest DP to delete",
                "消滅させるDPが最も低い相手のデジモンを1体選ぶ",
                "選擇要消滅的對方 1 隻 DP值最低的數碼寶貝",
                "选择要消灭的 1 只 DP 最低的对方数码宝贝",
        ),
        RETURN_PICK: PromptRef (
            "Choose 1 Digimon card with the Light Fang, Night Claw or Galaxy trait in your trash to return to the hand",
                "手札に戻す、自分のトラッシュの特徴に「ライトファング」/「ナイトクロウ」/「銀河型」を持つデジモンカード1枚を選ぶ",
                "選擇我方廢卡區中要放回手牌的 1 張擁有「光之牙」/「夜之爪」/「銀河型」特徵的數碼寶貝卡",
                "选择我方废弃区中要放回到手牌的1张拥有“光之牙”/“夜之爪”/“银河型”特征的数码宝贝卡牌",
        ),
    }
    ex5_067("EX5-067") {
        DIGIMON_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to prevent from suspending until the end of your opponent's turn",
                "相手のターン終了までレストできなくする相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝，使其到對方回合結束前無法休息",
                "选择 1 只对方数码宝贝，使其到对方的回合结束前无法转换为休息状态",
        ),
        TAMER_PICK: PromptRef (
            "Choose 1 of your opponent's Tamers to prevent from suspending until the end of your opponent's turn",
                "相手のターン終了までレストできなくする相手のテイマーを1体選ぶ",
                "選擇1隻對方馴獸師，使其在對方回合結束前無法休息",
                "选择1张对方的驯兽师，使其直到对方的回合结束为止无法转换为休息状态",
        ),
    }
    ex5_068("EX5-068") {
        SUSPEND_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to suspend",
                "レストさせる相手のデジモンを1体選ぶ",
                "選擇要使其休息的 1 隻對方數碼寶貝",
                "选择要转换为休息状态的 1 只对方数码宝贝",
        ),
        DEBUFF_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to get -12000 DP for the turn",
                "このターンの間DP-12000する相手のデジモンを1体選ぶ",
                "選擇這個回合DP值-12000的對方1隻數碼寶貝",
                "选择本回合DP-12000的对方1只数码宝贝",
        ),
        ATTACKER_PICK: PromptRef (
            "Choose 1 of your Digimon with [Leomon] or [Bancho] in its name to attack (or decline)",
                "アタックさせる、名称に「レオモン」か「バンチョー」を含む自分のデジモン1体を選ぶ（しなくてもよい）",
                "選擇我方1隻名稱包含「獅子獸」或「番長」的數碼寶貝進行攻擊（可不選）",
                "选择我方1只名称中包含“狮子兽”或“番长”的数码宝贝进行攻击（可不选）",
        ),
    }
    ex5_069("EX5-069") {
        MAIN_GATE: PromptRef (
            "Trash 1 card in your hand to delete 1 of your opponent's level 6 or lower Digimon?",
                "自分の手札を1枚破棄して、Lv.6以下の相手のデジモン1体を消滅させる？",
                "廢除我方手牌1張，消滅對方1隻Lv.6以下的數碼寶貝？",
                "丢弃我方的1张手牌，并消灭对方1只等级不高于Lv.6的数码宝贝？",
        ),
        TRASH_PICK: PromptRef (
            "Choose 1 card in your hand to trash (a card with the Seven Great Demon Lords trait places this Option in the battle area)",
                "破棄する自分の手札1枚を選ぶ（特徴に「七大魔王」を持つカードなら、このカードをバトルエリアに置く）",
                "選擇要廢除的我方 1 張手牌（若擁有「七大魔王」特徵，則將此卡片放置在戰鬥區）",
                "选择要丢弃的我方1张手牌（若拥有“七大魔王”特征，则将此卡牌置于战斗区）",
        ),
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's level 6 or lower Digimon to delete",
                "消滅させる相手のLv.6以下のデジモンを1体選ぶ",
                "選擇要消滅的 1 隻對方 Lv.6 以下數碼寶貝",
                "选择要消灭的对方1只等级不高于Lv.6的数码宝贝",
        ),
        DELAY_GATE: PromptRef (
            "Trash this Option from the battle area to play 1 Leviamon from your trash without paying the cost?",
                "このオプションカードをバトルエリアから破棄して、自分のトラッシュから「リヴァイアモン」1枚をコストを支払わず登場させる？",
                "廢除戰鬥區的此行動卡，從我方廢卡區不需耗費消耗值登場 1 張「利維坦獸」？",
                "丢弃战斗区的此选项卡牌，从我方废弃区不支付费用登场1张“利维亚兽”？",
        ),
        DELAY_PICK: PromptRef (
            "Choose 1 Leviamon in your trash to play without paying the cost",
                "コストを支払わずに登場させる、自分のトラッシュの「リヴァイアモン」1枚を選ぶ",
                "選擇我方廢卡區中要不需耗費消耗值登場的 1 張「利維坦獸」",
                "选择我方废弃区中要不支付费用登场的1张“利维亚兽”",
        ),
    }
    ex5_070("EX5-070") {
        DIGIVOLVE_GATE: PromptRef (
            "Have 1 of your Digimon without [X Antibody] in its digivolution cards digivolve into a Digimon card with the [X Antibody] trait in your hand with the digivolution cost reduced by 1, and if it digivolves, place this card as its bottom digivolution card?",
                "進化元に「X抗体」がない自分のデジモン1体を手札の特徴に「X抗体」を持つデジモンカードに支払う進化コスト-1で進化させ、進化したならこのカードをそのデジモンの進化元の下に置く？",
                "讓我方1隻進化元中沒有「X抗體」的數碼寶貝，以進化消耗值-1進化成手牌中擁有「X抗體」特徵的數碼寶貝卡；若以此效果進化，將這張卡片放置在該數碼寶貝的進化元最下面？",
                "让我方1只进化源中没有“X抗体”的数码宝贝，以需支付的进化费用-1进化成手牌中拥有“X抗体”特征的数码宝贝卡牌；若通过此效果进化，将此卡牌置于该数码宝贝的进化源最下方？",
        ),
        SOURCE_PICK: PromptRef (
            "Choose 1 of your Digimon (without [X Antibody] in its digivolution cards) to digivolve",
                "進化させる、進化元に「X抗体」がない自分のデジモンを1体選ぶ",
                "選擇 1 隻要進化的（進化元中沒有「X抗體」的）你的數碼寶貝",
                "选择 1 只要进化的（进化源中没有“X抗体”的）你的数码宝贝",
        ),
        TARGET_PICK: PromptRef (
            "Choose 1 Digimon card with the [X Antibody] trait in your hand to digivolve into with the digivolution cost reduced by 1",
                "支払う進化コスト-1で進化する先の、手札の特徴に「X抗体」を持つデジモンカードを1枚選ぶ",
                "選擇要以進化消耗值-1進化成的手牌中1張擁有「X抗體」特徵的數碼寶貝卡",
                "选择要以需支付的进化费用-1进化成的手牌中1张拥有“X抗体”特征的数码宝贝卡牌",
        ),
        RETURN_PICK: PromptRef (
            "Choose 1 Digimon card in this Digimon's digivolution cards to return to the hand",
                "手札に戻すこのデジモンの進化元のデジモンカードを1枚選ぶ",
                "從此數碼寶貝的進化元中，選擇要放回手牌的1張數碼寶貝卡",
                "从此数码宝贝的进化源中，选择要放回到手牌中的1张数码宝贝卡牌",
        ),
        SECURITY_PICK: PromptRef (
            "Choose 1 [X Antibody] card from this Digimon's digivolution cards to place on top of your security stack",
                "このデジモンの進化元から、自分のセキュリティの上に置く「X抗体」1枚を選ぶ",
                "從此數碼寶貝的進化元中，選擇要放置在我方安全區上面的1張「X抗體」",
                "从此数码宝贝的进化源中，选择要置于我方安防区最上方的1张“X抗体”",
        ),
    }
    ex5_071("EX5-071") {
        CARD_PICK: PromptRef (
            "Choose 1 revealed card with the [Deva] or [Four Sovereigns] trait to place as 1 of your Digimon's bottom digivolution card or add to your hand",
                "自分のデジモン1体の進化元の下に置くか手札に加える、オープンした特徴に「デーヴァ」か「四聖獣」を持つカード1枚を選ぶ",
                "選擇翻開的1張擁有「十二神將」或「四聖獸」特徵的卡片，放置在我方1隻數碼寶貝的進化元最下面或加入手牌",
                "选择翻开的1张拥有“十二神将”或“四圣兽”特征的卡牌，置于我方1只数码宝贝的进化源最下方或加入手牌",
        ),
        DISPOSE_MODE: PromptRef (
            "Place the card as 1 of your Digimon's bottom digivolution card, or add it to your hand?",
                "そのカードを自分のデジモンの進化元の下に置くか、手札に加えるか？",
                "將該卡片放置在我方數碼寶貝進化元最下面，或加入手牌？",
                "将该卡牌置于我方数码宝贝进化源最下方，或加入手牌？",
        ),
        MODE_PLACE_UNDER: PromptRef (
            "Place under 1 of your Digimon (bottom digivolution card)",
                "自分のデジモンの進化元の下に置く",
                "放置在我方數碼寶貝進化元最下面",
                "置于我方数码宝贝进化源最下方",
        ),
        MODE_ADD_TO_HAND: PromptRef (
            "Add to hand", "手札に加える", "加入手牌", "加入手牌",
        ),
        HOST_PICK: PromptRef (
            "Choose 1 of your Digimon to place the card under as its bottom digivolution card",
                "そのカードを進化元の一番下に置く、自分のデジモンを1体選ぶ",
                "選擇要將該卡片放置在其進化元最下面的我方數碼寶貝 1 隻",
                "选择要将该卡牌置于其进化源最下方的我方数码宝贝 1 只",
        ),
        REST_MODE: PromptRef (
            "Return the rest to the TOP or BOTTOM of the deck?",
                "残りをデッキの上か下に戻す？",
                "將其餘卡片放回卡組上面或下面？",
                "将其余卡牌放回到卡组最上方或最下方？",
        ),
        MODE_DECK_BOTTOM: PromptRef (
            "Bottom of deck", "デッキの下", "卡組下面", "卡组最下方",
        ),
        MODE_DECK_TOP: PromptRef (
            "Top of deck", "デッキの上", "卡組上面", "卡组最上方",
        ),
    }
    ex5_072("EX5-072") {
        PLAY_GATE: PromptRef (
            "Play 1 Digimon card with [Fanglongmon] in its name from your hand without paying the cost?",
                "自分の手札から名称に「ファンロンモン」を含むデジモンカード1枚をコストを支払わず登場させる？",
                "從我方手牌不需耗費消耗值登場 1 張名稱包含「黃龍獸」的數碼寶貝卡？",
                "从我方手牌不支付费用登场1张名称中包含“黄龙兽”的数码宝贝卡牌？",
        ),
        RETURN_PICK: PromptRef (
            "Choose 1 card with [Fanglongmon] in its name in your trash to return to the hand",
                "手札に戻す、自分のトラッシュにある名称に「ファンロンモン」を含むカード1枚を選ぶ",
                "選擇我方廢卡區中要放回手牌的 1 張名稱包含「黃龍獸」的卡片",
                "选择我方废弃区中要放回到手牌的1张名称中包含“黄龙兽”的卡牌",
        ),
    }
    ex5_073("EX5-073") {
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with digivolution cards ≤ this Digimon's to delete",
                "進化元の枚数がこのデジモン以下の、消滅させる相手のデジモンを1体選ぶ",
                "選擇要消滅的1隻進化元卡張數少於等於此數碼寶貝的對方數碼寶貝",
                "选择要消灭的、进化源数量不多于此数码宝贝的对方数码宝贝 1 只",
        ),
        TRASH8_PICK: PromptRef (
            "Choose 8 digivolution cards to trash from your opponent's Digimon",
                "破棄する相手のデジモンの進化元を8枚選ぶ",
                "選擇要廢除的8張對方數碼寶貝進化元卡",
                "选择要丢弃的对方数码宝贝的8张进化源",
        ),
        PREVENT_GATE: PromptRef (
            "Trash 2 same-level cards in this Digimon's digivolution cards to prevent it from leaving the battle area by an opponent's effect?",
                "このデジモンが相手の効果でバトルエリアを離れるのを防ぐため、このデジモンの進化元からLv.の同じカード2枚を破棄する？",
                "從此數碼寶貝的進化元中，廢除2張相同Lv.的卡片，使其不會因對方的效果離開戰鬥區？",
                "丢弃此数码宝贝进化源中2张Lv.相同的卡牌，使此数码宝贝不会因对方的效果离开战斗区？",
        ),
        LEVEL_MODE: PromptRef (
            "Choose which level's 2 digivolution cards to trash",
                "破棄する進化元2枚のLv.を選ぶ",
                "選擇要廢除的2張進化元卡的Lv.",
                "选择要丢弃的2张进化源的Lv.",
        ),
        TRASH2_PICK: PromptRef (
            "Choose 2 same-level digivolution cards of this Digimon to trash",
                "破棄する、このデジモンのLv.の同じ進化元2枚を選ぶ",
                "選擇要廢除的此數碼寶貝2張相同Lv.的進化元卡",
                "选择要丢弃的此数码宝贝2张Lv.相同的进化源",
        ),
    }
    ex5_074("EX5-074") {
        RETURN_UP_TO_4: PromptRef (
            "Return up to 4 cards with the [Deva] or [Four Sovereigns] trait from your trash to the bottom of the deck (all your opponent's Digimon get -4000 DP per returned card for the turn)",
                "自分のトラッシュから特徴に「デーヴァ」か「四聖獣」を持つカード4枚までをデッキの下に戻す（戻した1枚ごとに、ターン終了まで相手のデジモン全てをDP-4000）",
                "從我方廢卡區將至多4張擁有「十二神將」或「四聖獸」特徵的卡片放回卡組下面（每放回1張，這個回合使對方全體數碼寶貝DP值-4000）",
                "从我方废弃区将最多4张拥有“十二神将”或“四圣兽”特征的卡牌放回到卡组最下方（每放回1张，本回合使对方所有数码宝贝DP-4000）",
        ),
    }
    ex5_fujitsumontoken("EX5-FujitsumonToken") {
        TRASH_PICK: PromptRef (
            "Choose 1 card in your hand to trash ([Fujitsumon] Token [On Deletion])",
                "「フジツモン」トークンの【消滅時】：破棄する手札のカードを1枚選ぶ",
                "選擇要廢除的手牌卡片 1 張（「藤壺獸」指示物【消滅時】）",
                "选择要丢弃的手牌卡牌 1 张（“藤壶兽”替代卡【消灭时】）",
        ),
    }
    ex6_002("EX6-002") {
        PLACE_GATE: PromptRef (
            "Place 1 level 3 blue Digimon card from your hand as this Digimon's bottom digivolution card?",
                "自分の手札から青のLv.3のデジモンカード1枚を、このデジモンの進化元の下に置く？",
                "從我方手牌中，將1張藍色Lv.3的數碼寶貝卡放置在此數碼寶貝的進化元最下面？",
                "从我方的手牌中，将1张Lv.3的蓝色数码宝贝卡牌置于此数码宝贝的进化源最下方？",
        ),
        PLACE_PICK: PromptRef (
            "Choose 1 level 3 blue Digimon card in your hand to place as this Digimon's bottom digivolution card",
                "このデジモンの進化元の下に置く、自分の手札の青のLv.3のデジモンカードを1枚選ぶ",
                "從我方手牌中，選擇要放置在此數碼寶貝進化元最下面的1張藍色Lv.3數碼寶貝卡",
                "从我方的手牌中，选择要置于此数码宝贝进化源最下方的1张Lv.3蓝色数码宝贝卡牌",
        ),
    }
    ex6_003("EX6-003") {
        PLAY_GATE: PromptRef (
            "Add the top card of your security stack to your hand? Then, you may place 1 Digimon card with the [Angel], [Archangel] or [Three Great Angels] trait from your hand at the bottom of your security stack.",
                "自分のセキュリティを上から1枚手札に加える？その後、自分の手札から、特徴に「天使型」か「大天使型」か「三大天使」を持つデジモンカード1枚を自分のセキュリティの下に置ける。",
                "從我方安全區最上面將1張卡片加入手牌？之後，可從我方手牌將1張擁有「天使型」或「大天使型」或「三大天使」特徵的數碼寶貝卡片放置在我方安全區下面。",
                "将我方安防区最上方的1张卡牌加入手牌？此后，可以从我方手牌将1张拥有“天使型”或“大天使型”或“三大天使”特征的数码宝贝卡牌置于我方安防区最下方。",
        ),
        PLACE_PICK: PromptRef (
            "Choose 1 Digimon card with the [Angel], [Archangel] or [Three Great Angels] trait from your hand to place at the bottom of your security stack",
                "自分のセキュリティの下に置く、自分の手札の特徴に「天使型」か「大天使型」か「三大天使」を持つデジモンカード1枚を選ぶ",
                "選擇我方手牌中1張擁有「天使型」或「大天使型」或「三大天使」特徵的數碼寶貝卡片，放置在我方安全區下面",
                "选择我方手牌中1张拥有“天使型”或“大天使型”或“三大天使”特征的数码宝贝卡牌，置于我方安防区最下方",
        ),
    }
    ex6_004("EX6-004") {
        DP_PICK: PromptRef (
            "+2000 DP for the turn to 1 of your Digimon",
                "自分のデジモン1体にターンの間+2000DP",
                "我方 1 隻數碼寶貝在這個回合 DP值+2000",
                "我方1只数码宝贝在本回合DP+2000",
        ),
    }
    ex6_005("EX6-005") {
        PAY_GATE: PromptRef (
            "Return 1 card with the [Legend-Arms] trait from this Digimon's digivolution cards to the hand to gain 1 memory?",
                "このデジモンの進化元から、特徴に「Legend-Arms」を持つカード1枚を手札に戻すことで、メモリー+1？",
                "從此數碼寶貝的進化元中，將1張擁有「Legend-Arms」特徵的卡片放回手牌，記憶體+1？",
                "从此数码宝贝的进化源中，将1张拥有“Legend-Arms”特征的卡牌放回到手牌中，并使内存值+1？",
        ),
        RETURN_PICK: PromptRef (
            "Choose 1 card with the [Legend-Arms] trait in this Digimon's digivolution cards to return to the hand",
                "手札に戻す、このデジモンの進化元の特徴に「Legend-Arms」を持つカードを1枚選ぶ",
                "從此數碼寶貝的進化元中，選擇要放回手牌的1張擁有「Legend-Arms」特徵的卡片",
                "从此数码宝贝的进化源中，选择要放回到手牌中的1张拥有“Legend-Arms”特征的卡牌",
        ),
    }
    ex6_006("EX6-006") {
        REFILL_PICK: PromptRef (
            "Choose 1 card with the [Seven Great Demon Lords] trait from your trash to place as this Digimon's bottom digivolution card",
                "自分のトラッシュから、このデジモンの進化元の下に置く、特徴に「七大魔王」を持つカード1枚を選ぶ",
                "從我方廢卡區選擇1張擁有「七大魔王」特徵的卡片，放置在此數碼寶貝的進化元最下面",
                "从我方废弃区选择1张拥有“七大魔王”特征的卡牌，置于此数码宝贝的进化源最下方",
        ),
        PLAY_OGUDOMON_GATE: PromptRef (
            "Delete this Digimon with 7 or more differently named digivolution cards? Then, you may play 1 [Ogudomon] from your trash without paying the cost.",
                "名称の異なる進化元カードが7枚以上あるこのデジモンを消滅させる？その後、自分のトラッシュから「オグドモン」1枚をコストを支払わずに登場できる。",
                "消滅進化元中有7張以上名稱不同卡片的此數碼寶貝？之後，可從我方廢卡區不需耗費消耗值登場1張「奧古杜獸」。",
                "消灭进化源中存在7张或更多名称不同卡牌的此数码宝贝？此后，可以从我方废弃区不支付费用登场1张“奥古杜兽”。",
        ),
        OGUDOMON_PICK: PromptRef (
            "Choose 1 [Ogudomon] from your trash to play without paying the cost",
                "自分のトラッシュから、コストを支払わずに登場させる「オグドモン」1枚を選ぶ",
                "從我方廢卡區選擇要不需耗費消耗值登場的1張「奧古杜獸」",
                "从我方废弃区选择要不支付费用登场的1张“奥古杜兽”",
        ),
        COST_CUT_GATE: PromptRef (
            "Reduce the play cost of the Digimon card with the [Seven Great Demon Lords] trait being played?",
                "登場する特徴に「七大魔王」を持つデジモンカードの登場コストを減らす？",
                "減少即將登場的擁有「七大魔王」特徵的數碼寶貝卡片的登場消耗值？",
                "减少将要登场的拥有“七大魔王”特征的数码宝贝卡牌的登场费用？",
        ),
        PICK: PromptRef (
            "Choose how much to reduce the play cost",
                        "支払う登場コストの軽減値を選ぶ",
                        "選擇登場消耗值的減少量",
                        "选择登场费用的减少量",
        ),
        THREE: PromptRef (
            "Reduce by 3", "3軽減", "減少 3", "减少 3",
        ),
        FOUR: PromptRef (
            "Reduce by 4", "4軽減", "減少 4", "减少 4",
        ),
    }
    ex6_007("EX6-007") {
        HAND_MAIN_GATE: PromptRef (
            "Pay 1 cost and place this card as the bottom digivolution card of 1 of your Digimon that has the Legend-Arms trait or is level 3 to give that Digimon +4000 DP for the turn?",
                "1コスト支払い、このカードを特徴に「Legend-Arms」を持つかLv.3の自分のデジモン1体の進化元の下に置いて、ターン終了まで、そのデジモンをDP+4000する？",
                "耗費 1 消耗值，將這張卡片放置在我方 1 隻擁有「Legend-Arms」特徵或 Lv.3的數碼寶貝的進化元下面，在回合結束前，該數碼寶貝的 DP值+4000？",
                "支付1费用，将此卡牌置于我方1只拥有“Legend-Arms”特征或Lv.3的数码宝贝的进化源最下方，直到回合结束为止，该数码宝贝DP+4000？",
        ),
        PLACE_HOST_PROMPT: PromptRef (
            "Choose 1 of your Digimon that has the Legend-Arms trait or is level 3 to place this card under as its bottom digivolution card (that Digimon gets +4000 DP for the turn)",
                "このカードを進化元の下に置く、特徴に「Legend-Arms」を持つかLv.3の自分のデジモン1体を選ぶ（そのデジモンはターン終了までDP+4000）",
                "選擇我方 1 隻擁有「Legend-Arms」特徵或 Lv.3的數碼寶貝，將這張卡片放置在其進化元下面（該數碼寶貝在這個回合 DP值+4000）",
                "选择我方1只拥有“Legend-Arms”特征或Lv.3的数码宝贝，将此卡牌置于其进化源最下方（该数码宝贝在本回合DP+4000）",
        ),
    }
    ex6_008("EX6-008") {
        HAND_MAIN_GATE: PromptRef (
            "Pay 1 cost and place [ZubaEagermon] as 1 of your [Legend-Arms] or level 4 Digimon's bottom digivolution card to give it +4000 DP for the turn?",
                "1コスト支払い、「ズバイガーモン」を特徴に「Legend-Arms」を持つかLv.4の自分のデジモン1体の進化元の下に置いて、ターン終了まで、そのデジモンをDP+4000する？",
                "耗費 1 消耗值，將「茲巴伊戈獸」放置在我方 1 隻擁有「Legend-Arms」特徵或 Lv.4 的數碼寶貝的進化元下面，在回合結束前，該數碼寶貝的 DP 值+4000？",
                "支付 1 费用，将“兹巴伊戈兽”置于我方 1 只拥有“Legend-Arms”特征或 Lv.4 的数码宝贝的进化源最下方，直到回合结束为止，该数码宝贝的 DP+4000？",
        ),
        PLACE_HOST_PROMPT: PromptRef (
            "Choose 1 of your Digimon with the [Legend-Arms] trait or at level 4 to place this card as its bottom digivolution card, giving that Digimon +4000 DP for the turn",
                "このカードを進化元の下に置く、特徴に「Legend-Arms」を持つかLv.4の自分のデジモン1体を選ぶ（ターン終了まで、そのデジモンをDP+4000）",
                "選擇我方1隻擁有「Legend-Arms」特徵或Lv.4的數碼寶貝，將這張卡片放置在其進化元最下面（在回合結束前，該數碼寶貝的DP值+4000）",
                "选择我方1只拥有“Legend-Arms”特征或Lv.4的数码宝贝，将此卡牌置于其进化源最下方（直到回合结束为止，该数码宝贝的DP+4000）",
        ),
    }
    ex6_009("EX6-009") {
        HAND_MAIN_GATE: PromptRef (
            "Pay 2 cost and place this [Duramon] as 1 of your Digimon with the [Legend-Arms] trait or level 5 Digimon's bottom digivolution card to give it ＜Security A. +1＞ for the turn?",
                "2コスト支払い、この「デュラモン」を特徴に「Legend-Arms」を持つかLv.5の自分のデジモン1体の進化元の下に置いて、ターン終了まで、そのデジモンに≪Sアタック+1≫を与える？",
                "耗費 2 消耗值，將此「杜蘭獸」放置在我方 1 隻擁有「Legend-Arms」特徵或 Lv.5 的數碼寶貝的進化元下面，在回合結束前，使該數碼寶貝獲得《S攻擊+1》？",
                "支付 2 费用，将此“杜兰兽”置于我方 1 只拥有“Legend-Arms”特征或 Lv.5 的数码宝贝的进化源最下方，直到回合结束为止，使该数码宝贝获得《安防攻击+1》？",
        ),
        PLACE_HOST_PROMPT: PromptRef (
            "Choose 1 of your Digimon with the [Legend-Arms] trait or 1 of your level 5 Digimon to place this card under as its bottom digivolution card (that Digimon gains ＜Security A. +1＞ for the turn)",
                "このカードを進化元の下に置く、特徴に「Legend-Arms」を持つかLv.5の自分のデジモン1体を選ぶ（ターン終了まで、そのデジモンは≪Sアタック+1≫を得る）",
                "選擇我方1隻擁有「Legend-Arms」特徵或Lv.5的數碼寶貝，將此卡片放置在其進化元最下面（這個回合該數碼寶貝獲得《S攻擊+1》）",
                "选择我方1只拥有“Legend-Arms”特征或Lv.5的数码宝贝，将此卡牌置于其进化源最下方（本回合该数码宝贝获得《安防攻击+1》效果）",
        ),
    }
    ex6_010("EX6-010") {
        HAND_MAIN_GATE: PromptRef (
            "Pay 3 cost and place this card as the bottom digivolution card of 1 of your Digimon that has the Legend-Arms trait or is level 6 to delete 1 of your opponent's Digimon with as much or less DP as that Digimon?",
                "3コスト支払い、このカードを特徴に「Legend-Arms」を持つかLv.6の自分のデジモン1体の進化元の下に置いて、そのデジモンのDP以下の相手のデジモン1体を消滅させる？",
                "耗費 3 消耗值，將這張卡片放置在我方 1 隻擁有「Legend-Arms」特徵或 Lv.6的數碼寶貝的進化元下面，並消滅對方 1 隻 DP值低於等於該數碼寶貝的數碼寶貝？",
                "支付3费用，将此卡牌置于我方1只拥有“Legend-Arms”特征或Lv.6的数码宝贝的进化源最下方，并消灭对方1只DP不高于该数码宝贝DP的数码宝贝？",
        ),
        PLACE_HOST_PROMPT: PromptRef (
            "Choose 1 of your Digimon that has the Legend-Arms trait or is level 6 to place this card under as its bottom digivolution card",
                "このカードを進化元の下に置く、特徴に「Legend-Arms」を持つかLv.6の自分のデジモン1体を選ぶ",
                "選擇我方 1 隻擁有「Legend-Arms」特徵或 Lv.6的數碼寶貝，將這張卡片放置在其進化元下面",
                "选择我方1只拥有“Legend-Arms”特征或Lv.6的数码宝贝，将此卡牌置于其进化源最下方",
        ),
        DELETE_PROMPT: PromptRef (
            "Delete 1 of your opponent's Digimon with DP equal to or less than that Digimon's DP",
                "そのデジモンのDP以下の相手のデジモン1体を消滅させる",
                "消滅對方 1 隻 DP值低於等於該數碼寶貝的 DP值的數碼寶貝",
                "消灭对方1只DP不高于该数码宝贝DP的数码宝贝",
        ),
        ATTACKER_PROMPT: PromptRef (
            "You may choose 1 of your Digimon to attack",
                "アタックする自分のデジモン1体を選んでもよい",
                "可選擇1隻我方數碼寶貝進行攻擊",
                "可选择1只我方数码宝贝进行攻击",
        ),
    }
