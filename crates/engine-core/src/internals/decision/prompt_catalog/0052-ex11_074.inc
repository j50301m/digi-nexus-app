    ex11_074("EX11-074") {
        SUSPEND_GATE: PromptRef (
            "Suspend 1 Digimon (yours or your opponent's)?",
                "デジモン1体をレストさせる（自分または相手）？",
                "使 1 隻數碼寶貝休息（我方或對方的）？",
                "将 1 只数码宝贝转换为休息状态（我方或对方的）？",
        ),
        SUSPEND_PICK: PromptRef (
            "Choose 1 Digimon to suspend (yours or your opponent's)",
                "レストさせるデジモンを1体選ぶ（自分または相手）",
                "選擇要使其休息的 1 隻數碼寶貝（我方或對方的）",
                "选择要转换为休息状态的 1 只数码宝贝（我方或对方的）",
        ),
        UNSUSPEND_GATE: PromptRef (
            "Unsuspend this Digimon?",
                "このデジモンをアクティブにする？",
                "使此數碼寶貝置為活動狀態？",
                "将此数码宝贝转换为活跃状态？",
        ),
        BATTLE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon for this Digimon to battle",
                "このデジモンとバトルさせる相手のデジモンを1体選ぶ",
                "選擇要與此數碼寶貝戰鬥的對方數碼寶貝 1 隻",
                "选择要与此数码宝贝战斗的对方数码宝贝 1 只",
        ),
    }
    ex12_001("EX12-001") {
        GROUP_THIS_DIGIMON: HeadingRef (
            "This [VB] trait Digimon",
                "特徴「VB」を持つこのデジモン",
                "擁有「VB」特徵的此數碼寶貝",
                "拥有“VB”特征的此数码宝贝",
        ),
        GROUP_OTHER_DIGIMON: HeadingRef (
            "any of your other Digimon",
                "他の自分のデジモン",
                "我方其他數碼寶貝",
                "我方其它数码宝贝",
        ),
        DNA_GATE: PromptRef (
            "DNA digivolve this [VB] trait Digimon and 1 of your other Digimon into a [VB] trait Digimon card in your hand? Then, that DNA digivolved Digimon may attack",
                "特徴「VB」を持つこのデジモンと他の自分のデジモン1体を、手札の特徴「VB」を持つデジモンカードにジョグレス進化させる？その後、ジョグレス進化したそのデジモンでアタックできる",
                "將擁有「VB」特徵的此數碼寶貝與我方其他1隻數碼寶貝，合體進化成我方手牌中擁有「VB」特徵的數碼寶貝卡？之後，可使用合體進化的該數碼寶貝進行攻擊",
                "将拥有“VB”特征的此数码宝贝与我方其它1只数码宝贝，合步进化成我方手牌中拥有“VB”特征的数码宝贝卡牌？此后，可以用合步进化成的该数码宝贝进行攻击",
        ),
        DNA_SET_PROMPT: PromptRef (
            "Choose the [VB] trait Digimon card in your hand to DNA digivolve into and 1 of your other Digimon as the second source (with this Digimon)",
                "ジョグレス進化先となる手札の特徴「VB」のデジモンカードと、このデジモンと共に素材となる自分の他のデジモン1体を選ぶ",
                "選擇要合體進化成的手牌[VB]特徵數碼寶貝卡，以及與此數碼寶貝一起作為素材的我方其他 1 隻數碼寶貝",
                "选择要合步进化成的手牌[VB]特征数码宝贝卡牌，以及与此数码宝贝一起作为素材的我方其他 1 只数码宝贝",
        ),
    }
    ex12_002("EX12-002") {
        DIGIVOLVE_GATE: PromptRef (
            "Digivolve this Digimon into an [SW] trait Digimon card in your hand with the cost reduced by 2?",
                "このデジモンを、進化コスト-2で手札の特徴「SW」のデジモンカードに進化させる？",
                "要讓此數碼寶貝耗費進化消耗值 -2，進化成手牌中擁有「SW」特徵的數碼寶貝卡嗎？",
                "要让这只数码宝贝以进化费用 -2，进化成手牌中带有[SW]特征的数码宝贝卡牌吗？",
        ),
        DIGIVOLVE_PICK: PromptRef (
            "Choose the [SW] trait Digimon card in your hand to digivolve into (cost -2)",
                "進化先となる、手札の特徴「SW」のデジモンカードを選ぶ（コスト-2）",
                "選擇要進化成的、手牌中擁有「SW」特徵的數碼寶貝卡（進化消耗值 -2）",
                "选择要进化成的、手牌中带有[SW]特征的数码宝贝卡牌（费用 -2）",
        ),
    }
    ex12_003("EX12-003") {
        GROUP_LEAVER: HeadingRef (
            "1 of them",
                "そのデジモン1体",
                "1隻該數碼寶貝",
                "其中的1只数码宝贝",
        ),
        GROUP_OTHER_DIGIMON: HeadingRef (
            "any of your other Digimon",
                "他の自分のデジモン",
                "我方其他數碼寶貝",
                "我方其它数码宝贝",
        ),
        DNA_GATE: PromptRef (
            "DNA digivolve 1 of your leaving Digimon with the [ME] trait and 1 of your other Digimon into a Digimon card with the [ME] trait in your hand?",
                "離れる特徴「ME」を持つ自分のデジモン1体と他の自分のデジモン1体を、自分の手札の特徴「ME」を持つデジモンカードにジョグレス進化させる？",
                "將即將離場的我方1隻擁有「ME」特徵的數碼寶貝與我方其他1隻數碼寶貝，合體進化成我方手牌中擁有「ME」特徵的數碼寶貝卡片？",
                "将即将离场的我方1只拥有“ME”特征的数码宝贝与我方其它1只数码宝贝，合步进化成我方手牌中拥有“ME”特征的数码宝贝卡牌？",
        ),
        DNA_SET_PROMPT: PromptRef (
            "Choose 1 Digimon card with the [ME] trait in your hand to DNA digivolve into and 1 of your other Digimon as the second source with the leaving Digimon",
                "ジョグレス進化先となる自分の手札の特徴「ME」を持つデジモンカード1枚と、離れるデジモンと共に進化元となる他の自分のデジモン1体を選ぶ",
                "選擇要合體進化成的我方手牌1張擁有「ME」特徵的數碼寶貝卡片，以及與離場數碼寶貝一起作為進化元的我方其他1隻數碼寶貝",
                "选择要合步进化成的我方手牌1张拥有“ME”特征的数码宝贝卡牌，以及与离场数码宝贝一起作为进化源的我方其它1只数码宝贝",
        ),
    }
    ex12_005("EX12-005") {
        TRASH_GATE: PromptRef (
            "Trash 1 card with [Greymon] in its name or the [VB] trait from your hand to draw 2 cards?",
                "手札から名称に「グレイモン」を含むカードか特徴「VB」のカードを1枚破棄して、2枚引く？",
                "廢除你的手牌中 1 張名稱包含「暴龍獸」或擁有「VB」特徵的卡片以《2抽》？",
                "丢弃你的手牌中 1 张名称中包含“暴龙兽”或拥有“VB”特征的卡牌，并《抽2张卡》？",
        ),
        TRASH_PICK: PromptRef (
            "Choose 1 card with [Greymon] in its name or the [VB] trait in your hand to trash",
                "破棄する手札のカードを1枚選ぶ（名称に「グレイモン」を含むか特徴「VB」）",
                "選擇你的手牌中 1 張名稱包含「暴龍獸」或擁有「VB」特徵的卡片廢除",
                "选择你的手牌中 1 张名称中包含“暴龙兽”或拥有“VB”特征的卡牌丢弃",
        ),
    }
    ex12_006("EX12-006") {
        TRASH_GATE: PromptRef (
            "Trash 1 card with the [SW] trait from your hand to draw 1 card and gain 1 memory?",
                "自分の手札から特徴「SW」を持つカード1枚を破棄して、≪1ドロー≫、メモリー+1する？",
                "從我方手牌廢除1張擁有「SW」特徵的卡片，《1抽》、記憶體+1？",
                "从我方手牌丢弃1张拥有“SW”特征的卡牌，并《抽1张卡》，且内存值+1？",
        ),
        TRASH_PICK: PromptRef (
            "Choose 1 card with the [SW] trait in your hand to trash",
                "自分の手札から、破棄する特徴「SW」を持つカード1枚を選ぶ",
                "從我方手牌選擇要廢除的1張擁有「SW」特徵的卡片",
                "从我方手牌选择要丢弃的1张拥有“SW”特征的卡牌",
        ),
    }
    ex12_007("EX12-007") {
        GROUP_GAMMAMON_TEXT: HeadingRef (
            "card with [Gammamon] in its text",
                "「ガンマモン」の記述があるカード",
                "有記載「伽馬獸」的卡片",
                "记述有“伽马兽”的卡牌",
        ),
        GROUP_VB_TRAIT: HeadingRef (
            "card with the [VB] trait",
                "特徴「VB」を持つカード",
                "擁有「VB」特徵的卡片",
                "拥有“VB”特征的卡牌",
        ),
        REVEAL_ADD: PromptRef (
            "Add 1 card with [Gammamon] in its text and 1 card with the [VB] trait among the revealed cards to your hand",
                "オープンしたカードから、「ガンマモン」の記述があるカード1枚と特徴「VB」のカード1枚を手札に加える",
                "從翻開的卡片中，選擇1張有記載「伽馬獸」的卡片和1張擁有「VB」特徵的卡片加入手牌",
                "从翻开的卡牌中，选择1张记述有“伽马兽”的卡牌和1张拥有“VB”特征的卡牌加入手牌",
        ),
    }
    ex12_008("EX12-008") {
        TRASH_GATE: PromptRef (
            "Trash 1 card with the [Puppet] or [ME] trait from your hand to draw 1 card and gain 1 memory?",
                "手札から特徴「パペット型」か「ME」のカードを1枚破棄して、1枚引いてメモリー+1する？",
                "廢除你的手牌中 1 張擁有「玩偶型」或「ME」特徵的卡片，《1抽》，記憶體+1？",
                "丢弃你的手牌中 1 张拥有“玩偶型”或“ME”特征的卡牌，并《抽1张卡》，且内存值+1？",
        ),
        TRASH_PICK: PromptRef (
            "Choose 1 card with the [Puppet] or [ME] trait in your hand to trash",
                "破棄する手札の特徴「パペット型」か「ME」のカードを1枚選ぶ",
                "選擇你的手牌中 1 張擁有「玩偶型」或「ME」特徵的卡片廢除",
                "选择你的手牌中 1 张拥有“玩偶型”或“ME”特征的卡牌丢弃",
        ),
    }
    ex12_009("EX12-009") {
        GROUP_SHAMBALA_TRAIT: HeadingRef (
            "card with the [Shambala] trait",
                "特徴「シャンバラ」を持つカード",
                "擁有「香巴拉」特徵的卡片",
                "拥有“香巴拉”特征的卡牌",
        ),
        GROUP_TB_TRAIT: HeadingRef (
            "card with the [TB] trait",
                "特徴「TB」を持つカード",
                "擁有「TB」特徵的卡片",
                "拥有“TB”特征的卡牌",
        ),
        REVEAL_ADD: PromptRef (
            "Add 1 card with the [Shambala] trait and 1 card with the [TB] trait among the revealed cards to your hand",
                "オープンしたカードから、特徴「シャンバラ」を持つカード1枚と特徴「TB」を持つカード1枚を手札に加える",
                "從翻開的卡片中，選擇1張擁有「香巴拉」特徵的卡片與1張擁有「TB」特徵的卡片加入手牌",
                "从翻开的卡牌中，选择1张拥有“香巴拉”特征的卡牌与1张拥有“TB”特征的卡牌加入手牌",
        ),
    }
    ex12_010("EX12-010") {
        RETURN_GATE: PromptRef (
            "Return 1 Digimon card with [Greymon] in its name or the [ME]/[VB] trait from your trash to the hand?",
                "トラッシュから名称に「グレイモン」を含むか特徴「ME」/「VB」のデジモンカードを1枚、手札に戻す？",
                "從我方廢卡區中，將1張名稱包含「暴龍獸」或擁有「ME」或「VB」特徵的數碼寶貝卡放回手牌？",
                "从我方的废弃区中，将1张名称中包含“暴龙兽”或拥有“ME”或“VB”特征的数码宝贝卡牌放回到手牌中？",
        ),
        RETURN_PICK: PromptRef (
            "Choose 1 Digimon card in your trash to return to the hand (with [Greymon] in its name or the [ME]/[VB] trait)",
                "手札に戻すトラッシュのデジモンカードを1枚選ぶ（名称に「グレイモン」を含むか特徴「ME」/「VB」）",
                "從我方廢卡區中，選擇1張名稱包含「暴龍獸」或擁有「ME」或「VB」特徵的數碼寶貝卡放回手牌",
                "从我方的废弃区中，选择1张名称中包含“暴龙兽”或拥有“ME”或“VB”特征的数码宝贝卡牌放回到手牌中",
        ),
    }
    ex12_011("EX12-011") {
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with 5000 DP or less to delete",
                "消滅させる相手のDP5000以下のデジモンを1体選ぶ",
                "選擇要消滅的對方 1 隻 DP值 5000 以下的數碼寶貝",
                "选择要消灭的对方 1 只 DP 不高于 5000 的数码宝贝",
        ),
    }
    ex12_012("EX12-012") {
        TRASH_GATE: PromptRef (
            "Trash 1 card with the [SW] trait from your hand to draw 2 cards?",
                "自分の手札から特徴「SW」を持つカード1枚を破棄して、≪2ドロー≫する？",
                "從我方手牌廢除1張擁有「SW」特徵的卡片，《2抽》？",
                "从我方手牌丢弃1张拥有“SW”特征的卡牌，并《抽2张卡》？",
        ),
        TRASH_PICK: PromptRef (
            "Choose 1 card with the [SW] trait in your hand to trash",
                "自分の手札から、破棄する特徴「SW」を持つカード1枚を選ぶ",
                "從我方手牌選擇要廢除的1張擁有「SW」特徵的卡片",
                "从我方手牌选择要丢弃的1张拥有“SW”特征的卡牌",
        ),
    }
    ex12_013("EX12-013") {
        MAIN_GATE: PromptRef (
            "Play or use 1 card with [Gammamon] in its text or the [VB] trait from your hand with the cost reduced by 2?",
                "手札から、「ガンマモン」の記述があるか特徴「VB」を持つカード1枚を支払うコスト-2で登場/使用する？",
                "從我方手牌中，將1張有記載「伽馬獸」或擁有「VB」特徵的卡片耗費消耗值-2登場或使用？",
                "从我方的手牌中，以需支付的费用-2登场或使用1张记述有“伽马兽”或拥有“VB”特征的卡牌？",
        ),
        MAIN_PICK: PromptRef (
            "Choose 1 card with [Gammamon] in its text or the [VB] trait from your hand to play or use with the cost reduced by 2",
                "自分の手札から、支払うコスト-2で登場か使用する「ガンマモン」の記述があるか特徴「VB」を持つカード1枚を選ぶ",
                "從我方手牌中，選擇1張有記載「伽馬獸」或擁有「VB」特徵的卡片，耗費消耗值-2登場或使用",
                "从我方的手牌中，选择1张记述有“伽马兽”或拥有“VB”特征的卡牌，以需支付的费用-2登场或使用",
        ),
    }
    ex12_014("EX12-014") {
        PLACE_PICK: PromptRef (
            "Choose 1 level 5 or lower Digimon card with [Gammamon] in its text or the [VB] trait from your hand or trash to place as this Digimon's bottom digivolution card",
                "このデジモンの進化元の下に置く、自分の手札/トラッシュのLv.5以下で、「ガンマモン」の記述があるか特徴「VB」を持つデジモンカード1枚を選ぶ",
                "選擇你的手牌或廢卡區中 1 張 Lv.5 以下、有記載「伽馬獸」或擁有「VB」特徵的數碼寶貝卡，放置在此數碼寶貝的進化元下面",
                "选择你的手牌或废弃区中 1 张等级不高于 Lv.5，且记述有“伽马兽”或拥有“VB”特征的数码宝贝卡牌，置于此数码宝贝的进化源最下方",
        ),
        ATTACK_PICK: PromptRef (
            "Choose 1 of your Digimon to attack with",
                "アタックする自分のデジモンを1体選ぶ",
                "選擇要進行攻擊的我方數碼寶貝 1 隻",
                "选择要进行攻击的我方数码宝贝 1 只",
        ),
    }
    ex12_015("EX12-015") {
        XROS_HEADING: HeadingRef (
            "Lv.5 or lower Digimon card w/[Gokuumon] in text or w/[SW] trait",
                "Lv.5以下の、「ゴクウモン」の記述があるか特徴「SW」を持つデジモンカード",
                "Lv.5以下、有記載「孫悟空獸」或擁有「SW」特徵的數碼寶貝卡",
                "等级不高于Lv.5，且记述有“悟空兽”或拥有“SW”特征的数码宝贝卡牌",
        ),
        DEBUFF_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to get -4000 DP until their turn ends",
                "相手のターン終了まで、DP-4000する相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝：在對方回合結束前DP值-4000",
                "选择 1 只对方数码宝贝：直到对方的回合结束为止DP-4000",
        ),
        DELETE_GATE: PromptRef (
            "Delete 1 of your opponent's Digimon with 6000 DP or less?",
                "DP6000以下の相手のデジモンを1体消滅させる？",
                "要消滅 1 隻 DP值6000以下的對方數碼寶貝嗎？",
                "要消灭1只DP不高于6000的对方数码宝贝吗？",
        ),
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with 6000 DP or less to delete",
                "消滅させるDP6000以下の相手のデジモンを1体選ぶ",
                "選擇要消滅的 DP值6000以下的對方數碼寶貝 1 隻",
                "选择要消灭的DP不高于6000的对方数码宝贝 1 只",
        ),
    }
    ex12_016("EX12-016") {
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with 6000 DP or less to delete",
                "消滅させるDP6000以下の相手のデジモンを1体選ぶ",
                "選擇對方1隻DP值6000以下的數碼寶貝消滅",
                "选择对方1只DP不高于6000的数码宝贝消灭",
        ),
        CURSE_PICK: PromptRef (
            "Give 1 of your opponent's Digimon \"[Start of Your Main Phase] This Digimon attacks.\" until their turn ends — choose it",
                "相手のターン終了まで「【自分のメインフェイズ開始時】このデジモンでアタックする。」の効果を与える相手のデジモンを1体選ぶ",
                "選擇對方數碼寶貝 1 隻，在對方回合結束前造成其「【我方主要階段開始時】使用此數碼寶貝進行攻擊。」的效果",
                "选择对方数码宝贝 1 只，直到对方的回合结束为止给与其“【我方的主要阶段开始时】用此数码宝贝进行攻击。”效果",
        ),
    }
    ex12_017("EX12-017") {
        RETARGET_PICK: PromptRef (
            "Choose 1 of your Digimon as the new attack target",
                "新しいアタックの対象となる自分のデジモン1体を選ぶ",
                "選擇作為新攻擊對象的我方數碼寶貝 1 隻",
                "选择作为新攻击目标的我方数码宝贝 1 只",
        ),
        DNA_SET_PROMPT: PromptRef (
            "Choose the [Omnimon] or [ME]/[VB] trait Digimon card in your hand to DNA digivolve into and 2 of your Digimon as its sources (they must satisfy its [DNA Digivolve])",
                "ジョグレス進化先となる手札の「オメガモン」か特徴「ME」/「VB」のデジモンカードと、素材にする自分のデジモン2体を選ぶ（ジョグレス進化条件を満たすこと）",
                "選擇要合體進化成的手牌[奧米加獸]或[ME]/[VB]特徵數碼寶貝卡，以及作為素材的 2 隻我方數碼寶貝（須滿足該卡的合體進化條件）",
                "选择要合步进化成的手牌[奥米加兽]或[ME]/[VB]特征数码宝贝卡牌，以及作为素材的 2 只我方数码宝贝（须满足该卡的合步进化条件）",
        ),
        DEDIGI_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to ＜De-Digivolve 2＞",
                "≪退化2≫する相手のデジモンを1体選ぶ",
                "選擇要《退化2》的對方數碼寶貝 1 隻",
                "选择要《退化2》的对方数码宝贝 1 只",
        ),
        LOWEST_PICK: PromptRef (
            "Choose 1 of your opponent's lowest DP Digimon to delete (tied candidates)",
                "消滅させる相手のDPが最も低いデジモンを1体選ぶ（同値の候補）",
                "選擇要消滅的對方 DP值最低數碼寶貝 1 隻（同值候補）",
                "选择要消灭的对方 DP 最低数码宝贝 1 只（同值候补）",
        ),
    }
    ex12_018("EX12-018") {
        PLACE_PICK: PromptRef (
            "Place up to 2 Digimon cards with [Gammamon] in their texts or the [VB] trait from your hand or trash as this Digimon's top or bottom digivolution cards",
                "自分の手札かトラッシュから、「ガンマモン」の記述があるか特徴「VB」を持つデジモンカード2枚までを、このデジモンの進化元の上か下だけに置く",
                "從我方手牌或廢卡區，選擇至多2張有記載「伽馬獸」或擁有「VB」特徵的數碼寶貝卡片，只放置在此數碼寶貝進化元上面或下面",
                "从我方手牌或废弃区，选择最多2张记述有“伽马兽”或拥有“VB”特征的数码宝贝卡牌，仅置于此数码宝贝进化源最上方或最下方",
        ),
        MODE_DV_TOP: PromptRef (
            "Top digivolution card",
                "進化元の一番上",
                "進化元卡上面",
                "进化源最上方",
        ),
        MODE_DV_BOTTOM: PromptRef (
            "Bottom digivolution card",
                "進化元の一番下",
                "進化元卡下面",
                "进化源最下方",
        ),
        POS_PICK: PromptRef (
            "Place this card as this Digimon's TOP or BOTTOM digivolution card?",
                "このカードをこのデジモンの進化元の一番上/一番下のどちらに置く？",
                "要將此卡片放置在此數碼寶貝進化元卡的上面還是下面？",
                "要将此卡牌置于此数码宝贝进化源的最上方还是最下方？",
        ),
        DEBUFF_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to get -2000 DP until their turn ends for each of this Digimon's digivolution cards",
                "相手のターン終了まで、このデジモンの進化元1枚につきDP-2000する相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝：此數碼寶貝每有 1 張進化元卡，在對方回合結束前DP值-2000",
                "选择 1 只对方数码宝贝：此数码宝贝每有 1 张进化源，直到对方的回合结束为止DP-2000",
        ),
        DEL_PICK: PromptRef (
            "Choose 1 of your opponent's highest DP Digimon to delete",
                "消滅させるDPが最も高い相手のデジモンを1体選ぶ",
                "選擇要消滅的 DP值最高的對方數碼寶貝 1 隻",
                "选择要消灭的DP最高的对方数码宝贝 1 只",
        ),
        ATK_PICK: PromptRef (
            "Choose 1 of your Digimon to attack",
                "アタックする自分のデジモンを1体選ぶ",
                "選擇要進行攻擊的我方數碼寶貝 1 隻",
                "选择要进行攻击的我方数码宝贝 1 只",
        ),
    }
    ex12_019("EX12-019") {
        UNSUSPEND_GATE: PromptRef (
            "A security stack was removed from: unsuspend this Digimon?",
                "セキュリティが減った：このデジモンをアクティブにする？",
                "安全區卡片減少：將此數碼寶貝置為活動狀態？",
                "安防卡牌减少：将此数码宝贝转换为活跃状态？",
        ),
    }
    ex12_021("EX12-021") {
        TRASH_GATE: PromptRef (
            "Trash 1 card with [Garurumon] in its name or the [VB] trait from your hand to draw 1 card and gain 1 memory?",
                "自分の手札から、名称に「ガルルモン」を含むか特徴「VB」を持つカード1枚を破棄して、≪1ドロー≫、メモリー+1する？",
                "從我方手牌廢除 1 張名稱包含「加魯魯獸」或擁有「VB」特徵的卡片，以《1抽》並使記憶體 +1？",
                "从我方手牌丢弃 1 张名称中包含“加鲁鲁兽”或拥有“VB”特征的卡牌，以《抽1张卡》并使内存值 +1？",
        ),
        TRASH_PICK: PromptRef (
            "Choose the card with [Garurumon] in its name or the [VB] trait to trash from your hand",
                "破棄する名称に「ガルルモン」を含むか特徴「VB」を持つ自分の手札を1枚選ぶ",
                "選擇要廢除的名稱包含「加魯魯獸」或擁有「VB」特徵的我方手牌1張",
                "选择要丢弃的名称中包含“加鲁鲁兽”或拥有“VB”特征的我方手牌1张",
        ),
    }
    ex12_022("EX12-022") {
        GROUP_SHAMBALA_TRAIT: HeadingRef (
            "card with the [Shambala] trait",
                "特徴「シャンバラ」を持つカード",
                "擁有「香巴拉」特徵的卡片",
                "拥有“香巴拉”特征的卡牌",
        ),
        GROUP_SW_TRAIT: HeadingRef (
            "card with the [SW] trait",
                "特徴「SW」を持つカード",
                "擁有「SW」特徵的卡片",
                "拥有“SW”特征的卡牌",
        ),
        REVEAL_ADD: PromptRef (
            "Add 1 [Shambala] trait card and 1 [SW] trait card among the revealed cards to your hand",
                "オープンしたカードから、特徴「シャンバラ」のカード1枚と特徴「SW」のカード1枚を手札に加える",
                "從翻開的卡片中，選擇1張擁有「香巴拉」特徵的卡片和1張擁有「SW」特徵的卡片加入手牌",
                "从翻开的卡牌中，选择1张拥有“香巴拉”特征的卡牌和1张拥有“SW”特征的卡牌加入手牌",
        ),
    }
    ex12_023("EX12-023") {
        GROUP_JELLYMON_TEXT: HeadingRef (
            "card with [Jellymon] in its text",
                "「ジェリーモン」の記述があるカード",
                "有記載「海蜇獸」的卡片",
                "记述有“洁莉兽”的卡牌",
        ),
        GROUP_DS_TRAIT: HeadingRef (
            "card with the [DS] trait",
                "特徴「DS」を持つカード",
                "擁有「DS」特徵的卡片",
                "拥有“DS”特征的卡牌",
        ),
        REVEAL_ADD: PromptRef (
            "Add 1 card with [Jellymon] in its text and 1 card with the [DS] trait among the revealed cards to your hand",
                "オープンしたカードから、「ジェリーモン」の記述があるカード1枚と特徴「DS」のカード1枚を手札に加える",
                "從翻開的卡片中，選擇 1 張有記載「海蜇獸」的卡片與 1 張擁有「DS」特徵的卡片加入手牌",
                "从翻开的卡牌中，选择 1 张记述有“洁莉兽”的卡牌与 1 张拥有“DS”特征的卡牌加入手牌",
        ),
        TRASH_PICK: PromptRef (
            "Your hand has 7 or more cards: choose 1 card in your hand to trash",
                "手札が7枚以上：破棄する手札を1枚選ぶ",
                "手牌已達 7 張以上：選擇 1 張手牌廢除",
                "手牌已达 7 张或更多：选择 1 张手牌丢弃",
        ),
    }
    ex12_024("EX12-024") {
        BOUNCE_PICK: PromptRef (
            "Choose 1 of your opponent's level 4 or lower Digimon to return to the hand",
                "手札に戻すLv.4以下の相手のデジモンを1体選ぶ",
                "選擇要放回手牌的 1 隻Lv.4以下的對方數碼寶貝",
                "选择要放回手牌的 1 只等级不高于Lv.4 的对方数码宝贝",
        ),
    }
    ex12_025("EX12-025") {
        BOUNCE_GATE: PromptRef (
            "Return 1 of your opponent's level 4 or lower Digimon to the hand?",
                "Lv.4以下の相手のデジモンを1体手札に戻す？",
                "將對方1隻Lv.4以下的數碼寶貝放回手牌？",
                "将对方1只等级不高于Lv.4的数码宝贝放回到其手牌中？",
        ),
        BOUNCE_PICK: PromptRef (
            "Choose 1 of your opponent's level 4 or lower Digimon to return to the hand",
                "手札に戻すLv.4以下の相手のデジモンを1体選ぶ",
                "選擇對方1隻Lv.4以下的數碼寶貝放回手牌",
                "选择对方1只等级不高于Lv.4的数码宝贝放回到其手牌中",
        ),
    }
    ex12_026("EX12-026") {
        TRASH_TARGET_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to trash its bottom 2 digivolution cards",
                "進化元を下から2枚破棄する相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝：從下面廢除其進化元卡 2 張",
                "选择 1 只对方数码宝贝：丢弃其最下方的 2 张进化源",
        ),
        RESTRICT_PICK: PromptRef (
            "Choose 1 opponent Digimon with 1 or fewer digivolution cards — it can't attack or block until their turn ends",
                "相手のターン終了まで、アタック/ブロックできなくする進化元が1枚以下の相手のデジモンを1体選ぶ",
                "選擇 1 隻進化元卡在 1 張以下的對方數碼寶貝：在對方回合結束前無法攻擊/格擋",
                "选择 1 只进化源不多于 1 张的对方数码宝贝：直到对方的回合结束为止无法攻击/阻挡",
        ),
    }
    ex12_027("EX12-027") {
        PLAY_USE_GATE: PromptRef (
            "Play or use 1 card with [Jellymon] in its text or the [DS] trait from your hand with the cost reduced by 2?",
                "自分の手札から「ジェリーモン」の記述があるか特徴「DS」を持つカード1枚を、支払うコスト-2で登場/使用する？",
                "從我方手牌耗費消耗值-2 登場/使用 1 張有記載「海蜇獸」或擁有「DS」特徵的卡片？",
                "从我方手牌以需支付的费用-2 登场/使用 1 张记述有“洁莉兽”或拥有“DS”特征的卡牌？",
        ),
        PLAY_USE_PICK: PromptRef (
            "Choose 1 card with [Jellymon] in its text or the [DS] trait in your hand to play or use with the cost reduced by 2",
                "自分の手札から、支払うコスト-2で登場か使用する、「ジェリーモン」の記述があるか特徴「DS」を持つカード1枚を選ぶ",
                "從我方手牌，選擇要耗費消耗值-2登場或使用的1張有記載「海蜇獸」或擁有「DS」特徵的卡片",
                "从我方手牌，选择要以需支付的费用-2登场或使用的1张记述有“洁莉兽”或拥有“DS”特征的卡牌",
        ),
        TRASH_PICK: PromptRef (
            "Your hand has 7 or more cards: choose 1 card in your hand to trash",
                "自分の手札が7枚以上：破棄する自分の手札を1枚選ぶ",
                "我方手牌在7張卡片以上：選擇我方手牌1張廢除",
                "我方持有7张或更多的手牌：选择我方的1张手牌丢弃",
        ),
    }
    ex12_028("EX12-028") {
        PLACE_GATE: PromptRef (
            "Place 1 [DS] trait Digimon card from your hand as this Digimon's bottom digivolution card to ＜De-Digivolve 1＞ 1 of your opponent's Digimon? After, if you have 0 or less memory, gain 1 memory",
                "自分の手札から、特徴「DS」を持つデジモンカード1枚をこのデジモンの進化元の下に置くことで、相手のデジモン1体を≪退化1≫させる？さらに、メモリーが0以下なら、メモリー+1",
                "從我方手牌中，將1張擁有「DS」特徵的數碼寶貝卡放置在此數碼寶貝的進化元下面，將對方1隻數碼寶貝《退化1》？而且，若記憶體在0以下，記憶體+1",
                "从我方的手牌中，将1张拥有“DS”特征的数码宝贝卡牌置于此数码宝贝的进化源最下方，将对方的1只数码宝贝《退化1》？接着，若内存值不多于0，则内存值+1",
        ),
        PLACE_PICK: PromptRef (
            "Choose 1 [DS] trait Digimon card in your hand to place as this Digimon's bottom digivolution card",
                "このデジモンの進化元の一番下に置く特徴「DS」のデジモンカードを手札から1枚選ぶ",
                "選擇要放置到此數碼寶貝進化元卡最下面的[DS]特徵數碼寶貝卡 1 張",
                "选择要放置到此数码宝贝进化源最下方的[DS]特征数码宝贝卡牌 1 张",
        ),
        DEDIGI_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to ＜De-Digivolve 1＞",
                "≪退化1≫させる相手のデジモンを1体選ぶ",
                "選擇要《退化1》的對方數碼寶貝 1 隻",
                "选择要《退化1》的对方数码宝贝 1 只",
        ),
        RETARGET_GATE: PromptRef (
            "Change the attack target to 1 of your [DS] trait Digimon?",
                "アタックの対象を特徴「DS」を持つ自分のデジモン1体に変更する？",
                "將攻擊對象變更為我方1隻擁有「DS」特徵的數碼寶貝？",
                "要将攻击目标变更为我方 1 只[DS]特征数码宝贝吗？",
        ),
        RETARGET_PICK: PromptRef (
            "Choose 1 of your [DS] trait Digimon as the new attack target",
                "アタックの新しい対象にする特徴「DS」の自分のデジモンを1体選ぶ",
                "選擇我方1隻擁有「DS」特徵的數碼寶貝作為新的攻擊對象",
                "选择作为新攻击目标的我方[DS]特征数码宝贝 1 只",
        ),
    }
    ex12_029("EX12-029") {
        XROS_HEADING: HeadingRef (
            "Lv.5 or lower Digimon card w/[Gokuumon] in text or w/[SW] trait",
                "Lv.5以下の、「ゴクウモン」の記述があるか特徴「SW」を持つデジモンカード",
                "Lv.5以下、有記載「孫悟空獸」或擁有「SW」特徵的數碼寶貝卡",
                "等级不高于Lv.5，且记述有“悟空兽”或拥有“SW”特征的数码宝贝卡牌",
        ),
        SUSPEND_LOCK_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon or Tamers — it can't suspend until their turn ends",
                "相手のターン終了までレストできなくする相手のデジモンかテイマー1体を選ぶ",
                "選擇 1 隻對方數碼寶貝或馴獸師：在對方回合結束前無法休息",
                "选择 1 只对方数码宝贝或驯兽师：直到对方的回合结束为止无法转换为休息状态",
        ),
        TRASH_TARGET_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to trash its bottom 2 digivolution cards",
                "進化元を下から2枚破棄する相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝：從下面廢除其進化元卡 2 張",
                "选择 1 只对方数码宝贝：丢弃其最下方的 2 张进化源",
        ),
        LOCK_PICK: PromptRef (
            "Choose 1 opponent Digimon with no digivolution cards — it can't suspend until their turn ends",
                "相手のターン終了まで、レストできなくする進化元のない相手のデジモンを1体選ぶ",
                "選擇 1 隻沒有進化元卡的對方數碼寶貝：在對方回合結束前無法休息",
                "选择 1 只没有进化源的对方数码宝贝：直到对方的回合结束为止无法转换为休息状态",
        ),
    }
    ex12_030("EX12-030") {
        UNSUSPEND_PICK: PromptRef (
            "Unsuspend this Digimon?",
            "このデジモンをアクティブにする？",
            "要將此數碼寶貝置為活動狀態嗎？",
            "是否将此数码宝贝转换为活跃状态？",
        ),
        TRASH_UPTO: PromptRef (
            "Trash up to 3 cards from your hand (give 1 of your opponent's Digimon -2000 DP for the turn for each card trashed)",
                "自分の手札3枚までを破棄する（ターン終了まで、相手のデジモン1体をこの効果で破棄した1枚ごとにDP-2000）",
                "從我方手牌廢除至多3張卡片（這個回合，以此效果每廢除1張卡片，對方同1隻數碼寶貝的DP值-2000）",
                "从我方手牌丢弃最多3张卡牌（本回合，通过此效果每丢弃1张卡牌，对方同1只数码宝贝DP-2000）",
        ),
        DEBUFF_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to get -2000 DP for the turn for each card this effect trashed",
                "ターン終了まで、この効果で破棄した1枚ごとにDP-2000する相手のデジモン1体を選ぶ",
                "選擇對方1隻數碼寶貝，這個回合以此效果每廢除1張卡片，使其DP值-2000",
                "选择对方1只数码宝贝，本回合通过此效果每丢弃1张卡牌，使其DP-2000",
        ),
        RETURN_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with 5000 DP or less to return to the bottom of the deck",
                "デッキの下に戻すDP5000以下の相手のデジモン1体を選ぶ",
                "選擇要放回卡組下面的對方1隻DP值5000以下的數碼寶貝",
                "选择要放回到其卡组最下方的对方1只DP不高于5000的数码宝贝",
        ),
        UNSUS_GATE: PromptRef (
            "Return 3 cards with [Jellymon] in their texts or the [DS] trait from your trash to the bottom of the deck? Then, this Digimon may unsuspend.",
                "自分のトラッシュから「ジェリーモン」の記述があるか特徴「DS」を持つカード3枚をデッキの下に戻す？その後、このデジモンをアクティブにできる。",
                "從我方廢卡區，將3張有記載「海蜇獸」或擁有「DS」特徵的卡片放回卡組下面？之後，此數碼寶貝可置為活動狀態。",
                "从我方废弃区，将3张记述有“洁莉兽”或拥有“DS”特征的卡牌放回到卡组最下方？此后，可以将此数码宝贝转换为活跃状态。",
        ),
        RETURN3_PICK: PromptRef (
            "Choose exactly 3 cards with [Jellymon] in their texts or the [DS] trait in your trash to return to the bottom of the deck",
                "デッキの下に戻す「ジェリーモン」の記述があるか特徴「DS」を持つカードを自分のトラッシュから3枚選ぶ",
                "從我方廢卡區選擇要放回卡組下面的有記載「海蜇獸」或擁有「DS」特徵的卡片3張",
                "从我方废弃区选择要放回到卡组最下方的记述有“洁莉兽”或拥有“DS”特征的卡牌3张",
        ),
    }
    ex12_031("EX12-031") {
        PLACE_GATE: PromptRef (
            "Place 1 level 6 or lower card from your hand with [Aqua] or [Sea Animal] in any trait or the [TB] trait as this Digimon's bottom digivolution card to return 1 of your opponent's Digimon with 1 or fewer digivolution cards to the hand?",
                "自分の手札から、Lv.6以下の、特徴に「水棲」を含むか特徴「TB」を持つカード1枚をこのデジモンの進化元の下に置くことで、進化元が1枚以下の相手のデジモン1体を手札に戻す？",
                "從我方手牌中，將1張Lv.6以下、含有「水棲」特徵或擁有「TB」特徵的卡片放置在此數碼寶貝的進化元下面，將對方1隻進化元卡在1張以下的數碼寶貝放回手牌？",
                "从我方的手牌中，将1张等级不高于Lv.6，且特征中包含“水栖”或拥有“TB”特征的卡牌置于此数码宝贝的进化源最下方，将对方1只进化源张数不多于1张的数码宝贝放回到其手牌中？",
        ),
        PLACE_PICK: PromptRef (
            "Choose 1 level 6 or lower card from your hand (with [Aqua] or [Sea Animal] in any trait or the [TB] trait) to place as this Digimon's bottom digivolution card",
                "自分の手札から、このデジモンの進化元の下に置く、Lv.6以下の、特徴に「水棲」を含むか特徴「TB」を持つカード1枚を選ぶ",
                "從我方手牌中，選擇1張Lv.6以下、含有「水棲」特徵或擁有「TB」特徵的卡片，放置在此數碼寶貝的進化元下面",
                "从我方的手牌中，选择1张等级不高于Lv.6，且特征中包含“水栖”或拥有“TB”特征的卡牌，置于此数码宝贝的进化源最下方",
        ),
        RETURN_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with 1 or fewer digivolution cards to return to the hand",
                "手札に戻す進化元が1枚以下の相手のデジモンを1体選ぶ",
                "選擇對方1隻進化元卡在1張以下的數碼寶貝放回手牌",
                "选择对方1只进化源张数不多于1张的数码宝贝放回到其手牌中",
        ),
    }
    ex12_032("EX12-032") {
        RESTRICT_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon or Tamers so it can't suspend until their turn ends",
                "相手のターン終了まで、レストできなくする相手のデジモン/テイマー1体を選ぶ",
                "選擇對方 1 隻數碼寶貝或馴獸師，使其在對方回合結束前無法休息",
                "选择对方的 1 只数码宝贝或驯兽师，使其直到对方的回合结束为止无法转换为休息状态",
        ),
        DIGIVOLVE_GATE: PromptRef (
            "If this Digimon has 2 or more same-level stacked cards, digivolve it into a Digimon card with [Garurumon] in its name or the [NSo]/[VB] trait in your trash with the digivolution cost reduced by 2?",
                "このデジモンにLv.の同じカードが2枚以上重ねられているなら、このデジモンを自分のトラッシュの名称に「ガルルモン」を含むか特徴「NSo」/「VB」を持つデジモンカードに、支払う進化コスト-2で進化させる？",
                "若疊放在此數碼寶貝、相同 Lv.的卡片有 2 張以上，使此數碼寶貝耗費進化消耗值 -2 進化成你的廢卡區中名稱包含「加魯魯獸」或擁有「NSo」/「VB」特徵的數碼寶貝卡？",
                "若此数码宝贝中重叠有 2 张或更多 Lv.数值相同的卡牌，将此数码宝贝以需支付的进化费用 -2 进化成你的废弃区中名称中包含“加鲁鲁兽”或拥有“NSo”/“VB”特征的数码宝贝卡牌？",
        ),
        DIGIVOLVE_PICK: PromptRef (
            "Choose the Digimon card with [Garurumon] in its name or the [NSo]/[VB] trait in your trash to digivolve into (digivolution cost -2)",
                "進化先となる、自分のトラッシュの名称に「ガルルモン」を含むか特徴「NSo」/「VB」を持つデジモンカード1枚を選ぶ（支払う進化コスト-2）",
                "選擇要進化成的、你的廢卡區中名稱包含「加魯魯獸」或擁有「NSo」/「VB」特徵的數碼寶貝卡（進化消耗值 -2）",
                "选择要进化成的、你的废弃区中名称中包含“加鲁鲁兽”或拥有“NSo”/“VB”特征的数码宝贝卡牌（需支付的进化费用 -2）",
        ),
    }
    ex12_033("EX12-033") {
        TRASH_PICK: PromptRef (
            "You may trash up to 3 cards in your hand (give 1 of your opponent's Digimon -4000 DP until your turn ends for each card this effect trashed)",
                "自分の手札3枚までを破棄できる（自分のターン終了まで、相手のデジモン1体をこの効果で破棄した1枚ごとにDP-4000）",
                "可廢除我方手牌至多3張（在我方回合結束前，以此效果每廢除1張卡片，對方同1隻數碼寶貝的DP值-4000）",
                "可以丢弃我方的最多3张手牌（直到我方的回合结束为止，通过此效果每丢弃1张卡牌，对方同1只数码宝贝DP-4000）",
        ),
        DEBUFF_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to get -4000 DP per card this effect trashed until your turn ends",
                "自分のターン終了まで、この効果で破棄した1枚ごとにDP-4000する相手のデジモン1体を選ぶ",
                "選擇對方1隻數碼寶貝，在我方回合結束前，以此效果每廢除1張卡片，使其DP值-4000",
                "选择对方1只数码宝贝，直到我方的回合结束为止，通过此效果每丢弃1张卡牌，使其DP-4000",
        ),
        KEEP_GATE: PromptRef (
            "Return 3 cards from your trash to the bottom of the deck so your leaving Digimon with [Jellymon] in their texts or the [DS] trait don't leave?",
                "自分のトラッシュのカード3枚をデッキの下に戻して、離れる「ジェリーモン」の記述があるか特徴「DS」を持つ自分のデジモンを離れさせない？",
                "將我方廢卡區3張卡片放回卡組下面，使即將離場的我方有記載「海蜇獸」或擁有「DS」特徵的數碼寶貝不離場？",
                "将我方废弃区3张卡牌放回到卡组最下方，使即将离场的我方记述有“洁莉兽”或拥有“DS”特征的数码宝贝不会离场？",
        ),
        COST_PICK: PromptRef (
            "Choose 3 cards in your trash to return to the bottom of the deck",
                "デッキの下に戻す自分のトラッシュのカードを3枚選ぶ",
                "選擇要放回卡組下面的 我方廢卡區3張卡片",
                "选择要放回卡组最下方的 我方废弃区3张卡牌",
        ),
        UNDER_TRASH_PICK: PromptRef (
            "Trash any 4 cards under your opponent's Digimon or Tamers",
                "相手のデジモン/テイマーの下のカードを合計4枚破棄する",
                "廢除對方數碼寶貝或馴獸師下面的4張卡片",
                "丢弃对方数码宝贝或驯兽师下方的4张卡牌",
        ),
        RETURN_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon or Tamers without cards under it to return to the hand",
                "手札に戻す、下にカードがない相手のデジモン/テイマー1体を選ぶ",
                "選擇要放回手牌、下面沒有卡片的 1 隻對方數碼寶貝或馴獸師",
                "选择要放回到其手牌中、下方没有卡片的 1 只对方数码宝贝或驯兽师",
        ),
    }
    ex12_034("EX12-034") {
        TOKEN_GATE: PromptRef (
            "Play 1 [Kotenken] Token? (Digimon/Black/9000 DP/＜Blocker＞)",
                "[コウテンケン]トークンを1体登場させる？（デジモン/黒/DP9000/≪ブロッカー≫）",
                "要讓 1 隻「哮天犬」指示物登場嗎？（數碼寶貝／黑／DP9000／《格擋》）",
                "要让 1 只“哮天犬”替代卡登场吗？（数码宝贝／黑／DP9000／《阻挡者》）",
        ),
        RETURN_PICK: PromptRef (
            "Choose 1 of your opponent's lowest level Digimon to return to the bottom of the deck",
                "デッキの下に戻す、最もLv.の低い相手のデジモンを1体選ぶ",
                "選擇對方1隻Lv.最低的數碼寶貝放回卡組下面",
                "选择对方1只Lv.数值最低的数码宝贝放回到其卡组最下方",
        ),
        PLAY_GATE: PromptRef (
            "Play 1 level 5 or lower [SW] trait card from your hand or this Digimon's digivolution cards without paying the cost?",
                "自分の手札かこのデジモンの進化元から、特徴「SW」を持つLv.5以下のカード1枚をコストを支払わず登場させる？",
                "從我方手牌中或此數碼寶貝的進化元中，不需耗費消耗值登場1張擁有「SW」特徵且Lv.5以下的卡片？",
                "从我方手牌中或此数码宝贝的进化源中，不支付费用登场1张拥有“SW”特征且等级不高于Lv.5的卡牌？",
        ),
        PLAY_PICK: PromptRef (
            "Choose 1 level 5 or lower [SW] trait card from your hand or this Digimon's digivolution cards to play without paying the cost",
                "自分の手札かこのデジモンの進化元から、コストを支払わずに登場させる、特徴「SW」を持つLv.5以下のカード1枚を選ぶ",
                "從我方手牌中或此數碼寶貝的進化元中，選擇1張擁有「SW」特徵且Lv.5以下的卡片，不需耗費消耗值登場",
                "从我方手牌中或此数码宝贝的进化源中，选择1张拥有“SW”特征且等级不高于Lv.5的卡牌，不支付费用登场",
        ),
    }
    ex12_035("EX12-035") {
        TRASH_PICK: PromptRef (
            "Trash any 4 digivolution cards from your opponent's Digimon",
                "相手のデジモンの進化元カードを合計4枚破棄する",
                "廢除對方數碼寶貝的任意 4 張進化元卡",
                "选择并丢弃对方数码宝贝的 4 张进化源",
        ),
        RETURN_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with as many or fewer digivolution cards as this Digimon to return to the bottom of the deck",
                "このデジモン以下の枚数の進化元カードを持つ相手のデジモン1体を選び、デッキの下に戻す",
                "選擇對方 1 隻進化元卡張數少於等於此數碼寶貝進化元卡張數的數碼寶貝，放回卡組下面",
                "选择对方 1 只进化源张数不多于此数码宝贝进化源张数的数码宝贝，放回到其卡组最下方",
        ),
        RESTRICT_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon so it can't suspend until their turn ends",
                "相手のターン終了まで、レストできなくする相手のデジモンを1体選ぶ",
                "選擇對方 1 隻數碼寶貝，使其在對方回合結束前無法休息",
                "选择对方的 1 只数码宝贝，使其直到对方的回合结束为止无法转换为休息状态",
        ),
    }
    ex12_036("EX12-036") {
        PLACE_GATE: PromptRef (
            "Place 1 level 6 or lower card with [Aqua]/[Sea Animal] in any trait or the [TB] trait from your hand as this Digimon's bottom digivolution card, so 1 of your Digimon may unsuspend?",
                "自分の手札から、Lv.6以下の、特徴に「水棲」を含むか特徴「TB」を持つカード1枚をこのデジモンの進化元の下に置くことで、自分のデジモン1体をアクティブにできる。置く？",
                "要從我方手牌將 1 張 Lv.6 以下、含有「水棲」特徵或擁有「TB」特徵的卡片放置在此數碼寶貝的進化元最下面，使我方 1 隻數碼寶貝可置為活動狀態嗎？",
                "要从我方手牌将 1 张等级不高于Lv.6，且特征中包含“水栖”或拥有“TB”特征的卡牌置于此数码宝贝的进化源最下方，使我方 1 只数码宝贝可以转换为活跃状态吗？",
        ),
        PLACE_PICK: PromptRef (
            "Choose 1 level 6 or lower card with [Aqua] or [Sea Animal] in any of its traits or the [TB] trait from your hand to place as this Digimon's bottom digivolution card",
                "自分の手札から、このデジモンの進化元の下に置く、Lv.6以下の、特徴に「水棲」を含むか特徴「TB」を持つカード1枚を選ぶ",
                "從我方手牌，選擇要放置在此數碼寶貝進化元最下面的1張Lv.6以下、含有「水棲」特徵或擁有「TB」特徵的卡片",
                "从我方手牌，选择要置于此数码宝贝进化源最下方的1张等级不高于Lv.6，且特征中包含“水栖”或拥有“TB”特征的卡牌",
        ),
        UNSUSPEND_PICK: PromptRef (
            "You may unsuspend 1 of your Digimon",
                "自分のデジモン1体をアクティブにできる",
                "可置為活動狀態 1 隻我方數碼寶貝",
                "可转换为活跃状态 1 只我方数码宝贝",
        ),
        RESTRICT_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon that can't activate [When Digivolving] effects or suspend until their turn ends",
                "相手のターン終了まで、【進化時】効果を発揮できず、レストもできなくする相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝，在對方回合結束前無法發動【進化時】效果、也無法休息",
                "选择 1 只对方数码宝贝，直到对方的回合结束为止无法发动【进化时】效果、也无法转换为休息状态",
        ),
    }
    ex12_037("EX12-037") {
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to delete",
                "消滅させる相手のデジモンを1体選ぶ",
                "選擇要消滅的 1 隻對方數碼寶貝",
                "选择要消灭的 1 只对方数码宝贝",
        ),
        MODE_DP_MINUS: PromptRef (
            "1 of your opponent's Digimon gets -13000 DP until their turn ends",
                "相手のターン終了まで、相手のデジモン1体をDP-13000",
                "在對方回合結束前，對方1隻數碼寶貝的DP值-13000",
                "直到对方的回合结束为止，对方1只数码宝贝的DP-13000",
        ),
        MODE_RECOVERY: PromptRef (
            "Trash your opponent's top security card, then <Recovery +1>",
                "相手のセキュリティを上から1枚破棄する。その後、≪リカバリー+1≫",
                "廢除對方安全區最上面1張卡片。之後，《復活+1》",
                "丢弃对方安防区最上方的1张卡牌。此后，《恢复+1》",
        ),
        MODE_PICK: PromptRef (
            "For every 5 of this Digimon's digivolution cards, activate 1 of the effects",
                "このデジモンの進化元カード5枚ごとに、以下の効果から1つを発揮する",
                "此數碼寶貝每有5張進化元卡，發揮以下其中1種效果",
                "此数码宝贝每持有5张进化源，发动以下的1个效果",
        ),
        DEBUFF_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to get -13000 DP until their turn ends",
                "相手のターン終了まで、DP-13000する相手のデジモンを1体選ぶ",
                "選擇對方1隻數碼寶貝，在對方回合結束前，其DP值-13000",
                "选择对方1只数码宝贝，直到对方的回合结束为止，其DP-13000",
        ),
    }
    ex12_038("EX12-038") {
        TRASH_GATE: PromptRef (
            "Trash 1 card with the [Mutant] or [ME] trait from your hand to ＜Draw 2＞?",
                "手札から特徴「突然変異型」/「ME」を持つカード1枚を破棄して、≪2ドロー≫する？",
                "從手牌廢除 1 張擁有「突然變異型」或「ME」特徵的卡片，以《2抽》？",
                "从手牌丢弃 1 张拥有“突然变异型”或“ME”特征的卡牌，以《抽2张卡》？",
        ),
        TRASH_PICK: PromptRef (
            "Choose the [Mutant] or [ME] card in your hand to trash",
                "破棄する手札の特徴「突然変異型」/「ME」を持つカードを1枚選ぶ",
                "選擇要廢除的擁有「突然變異型」或「ME」特徵的手牌",
                "选择要丢弃的拥有“突然变异型”或“ME”特征的手牌",
        ),
        DEBUFF_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to get -2000 DP for the turn",
                "ターン終了まで、DP-2000する相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝，在回合結束前，其 DP值-2000",
                "选择 1 只对方数码宝贝：直到回合结束为止 DP-2000",
        ),
    }
    ex12_041("EX12-041") {
        PLAY_USE_GATE: PromptRef (
            "Play or use 1 card with the [Mutant] or [ME] trait from your hand with the cost reduced by 2?",
                "手札から特徴「突然変異型」/「ME」を持つカード1枚を、支払うコスト-2で登場/使用する？",
                "從手牌以消耗值 -2 登場/使用 1 張擁有「突然變異型」或「ME」特徵的卡片？",
                "从手牌以需支付的费用 -2 登场/使用 1 张拥有“突然变异型”或“ME”特征的卡牌？",
        ),
        PLAY_USE_PICK: PromptRef (
            "Choose the [Mutant] or [ME] card to play or use with the cost reduced by 2",
                "支払うコスト-2で登場/使用する特徴「突然変異型」/「ME」のカードを1枚選ぶ",
                "選擇要以消耗值 -2 登場/使用的「突然變異型」或「ME」卡片",
                "选择要以需支付的费用 -2 登场/使用的“突然变异型”或“ME”卡牌",
        ),
        DEBUFF_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to get -2000 DP for the turn",
                "ターン終了まで、DP-2000する相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝，在回合結束前，其 DP值-2000",
                "选择 1 只对方数码宝贝：直到回合结束为止 DP-2000",
        ),
    }
    ex12_043("EX12-043") {
        PLAY_USE_GATE: PromptRef (
            "Play or use 1 card with the [SW] trait from your hand with the cost reduced by 2?",
                "手札から特徴「SW」を持つカード1枚を、支払うコスト-2で登場/使用する？",
                "從我方手牌中，將1張擁有「SW」特徵的卡片耗費消耗值-2登場或使用？",
                "从我方的手牌中，以需支付的费用-2登场或使用1张拥有“SW”特征的卡牌？",
        ),
        PLAY_USE_PICK: PromptRef (
            "Choose 1 [SW] trait card from your hand to play or use with the cost reduced by 2",
                "自分の手札から、支払うコスト-2で登場か使用する特徴「SW」を持つカード1枚を選ぶ",
                "從我方手牌中，選擇1張擁有「SW」特徵的卡片，耗費消耗值-2登場或使用",
                "从我方的手牌中，选择1张拥有“SW”特征的卡牌，以需支付的费用-2登场或使用",
        ),
    }
    ex12_044("EX12-044") {
        DEBUFF_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to get -4000 DP for the turn",
                "ターン終了まで DP-4000 する相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝，在回合結束前，其 DP值-4000",
                "选择对方 1 只数码宝贝，直到回合结束为止，其 DP-4000",
        ),
        DIGIVOLVE_GATE: PromptRef (
            "If this Digimon has 2 or more same-level stacked cards, digivolve it into an [Angel]/[Holy Dragon]/[Three Great Angels]/[NSp]/[VB] trait Digimon card in your hand with the digivolution cost reduced by 2?",
                "このデジモンにLv.の同じカードが2枚以上重ねられているなら、このデジモンを手札の特徴「天使型」/「聖竜型」/「三大天使」/「NSp」/「VB」を持つデジモンカードに支払う進化コスト-2で進化させる？",
                "若疊放在此數碼寶貝、相同 Lv.的卡片有 2 張以上，讓此數碼寶貝耗費進化消耗值 -2，進化成手牌中擁有「天使型」/「聖龍型」/「三大天使」/「NSp」/「VB」特徵的數碼寶貝卡？",
                "若此数码宝贝中重叠有 2 张或更多 Lv.数值相同的卡牌，将此数码宝贝以需支付的进化费用 -2 进化成手牌中拥有“天使型”/“圣龙型”/“三大天使”/“NSp”/“VB”特征的数码宝贝卡牌？",
        ),
        DIGIVOLVE_PICK: PromptRef (
            "Choose the [Angel]/[Holy Dragon]/[Three Great Angels]/[NSp]/[VB] trait Digimon card in your hand to digivolve into (digivolution cost -2)",
                "進化先となる、手札の特徴「天使型」/「聖竜型」/「三大天使」/「NSp」/「VB」を持つデジモンカードを選ぶ（支払う進化コスト-2）",
                "選擇要進化成的、手牌中擁有「天使型」/「聖龍型」/「三大天使」/「NSp」/「VB」特徵的數碼寶貝卡（進化消耗值 -2）",
                "选择要进化成的、手牌中拥有“天使型”/“圣龙型”/“三大天使”/“NSp”/“VB”特征的数码宝贝卡牌（需支付的进化费用 -2）",
        ),
    }
