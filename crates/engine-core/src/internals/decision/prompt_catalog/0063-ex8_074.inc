    ex8_074("EX8-074") {
        REDUCE_GATE: PromptRef (
            "Suspend 2 Digimon to reduce this card's play cost by 4?",
                "デジモン2体をレストさせて、このカードの登場コストを-4する？",
                "讓 2 隻數碼寶貝休息，使此卡片的登場消耗值-4？",
                "将2只数码宝贝转换为休息状态，使此卡牌的登场费用-4？",
        ),
        REDUCE_PICK: PromptRef (
            "Choose 2 Digimon to suspend (yours or your opponent's)",
                "レストさせるデジモンを2体選ぶ（自分または相手）",
                "選擇 2 隻要使其休息的數碼寶貝（我方或對方的）",
                "选择 2 只要转换为休息状态的数码宝贝（我方或对方的）",
        ),
        SUSPEND_PICK: PromptRef (
            "Choose 1 Digimon to suspend (yours or your opponent's)",
                "レストさせるデジモンを1体選ぶ（自分または相手）",
                "選擇 1 隻要使其休息的數碼寶貝（我方或對方的）",
                "选择 1 只要转换为休息状态的数码宝贝（我方或对方的）",
        ),
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with 8000 DP or less to delete (add 3000 to the limit for each other suspended Digimon)",
                "DP8000以下の相手のデジモン1体を選んで消滅させる（レスト状態の他のデジモン1体ごとに上限+3000）",
                "選擇要消滅的對方1隻DP值8000以下數碼寶貝（每有1隻其他休息狀態的數碼寶貝，此上限+3000）",
                "选择要消灭的对方1只DP不高于8000的数码宝贝（场上每存在1只休息状态的其它数码宝贝，此上限+3000）",
        ),
        ACTIVATE_GATE: PromptRef (
            "Activate 1 of this Digimon's [When Digivolving] effects?",
                "このデジモンの【進化時】効果を1つ発揮する？",
                "發揮此數碼寶貝的1項【進化時】效果？",
                "发动此数码宝贝的1个【进化时】效果？",
        ),
    }
    ex9_004("EX9-004") {
        TRASH_FACEDOWN_GATE: PromptRef (
            "Trash this Digimon's bottom face-down digivolution card to gain 1 memory?",
                "このデジモンの裏向きの進化元を下から1枚破棄することで、メモリー+1する？",
                "從下面廢除此數碼寶貝背面朝上的進化元卡 1 張，記憶體 +1？",
                "丢弃此数码宝贝最下方的 1 张正面朝下的进化源，并使内存值 +1？",
        ),
    }
    ex9_005("EX9-005") {
        PLAY_GATE: PromptRef (
            "Play 1 Digimon card with [Negamon] in its text from your hand with the play cost reduced by 2 and by a further 1 for each [Negamon] in your trash or your Digimon's digivolution cards, then place this Digimon as the played Digimon's bottom digivolution card?",
                "自分の手札から「ネガーモン」の記述があるデジモンカード1枚を登場コスト-2で登場させ、自分のトラッシュかデジモンの進化元にある「ネガーモン」1枚ごとにさらに-1し、その後このデジモンを登場したデジモンの進化元の下に置く？",
                "從我方手牌中，以登場消耗值-2登場1張有記載「負面獸」的數碼寶貝卡；我方廢卡區或數碼寶貝的進化元每有1張「負面獸」，再-1。之後，將此數碼寶貝放置在登場的數碼寶貝進化元最下面？",
                "从我方的手牌中，以登场费用-2登场1张记述有“负面兽”的数码宝贝卡牌；我方废弃区或我方数码宝贝的进化源中每有1张“负面兽”，再-1。此后，将此数码宝贝置于登场数码宝贝进化源最下方？",
        ),
        PLAY_PICK: PromptRef (
            "Choose the Digimon card with [Negamon] in its text in your hand to play",
                "登場させる手札の[ネガーモン]の記述があるデジモンカードを選ぶ",
                "從我方手牌中，選擇要登場的1張有記載「負面獸」的數碼寶貝卡",
                "从我方的手牌中，选择要登场的1张记述有“负面兽”的数码宝贝卡牌",
        ),
        REDIRECT_GATE: PromptRef (
            "Change the attack target to 1 of your Digimon with [Negamon] in its text?",
                "アタックの対象を「ネガーモン」の記述がある自分のデジモン1体に変更する？",
                "將攻擊對象變更為我方1隻有記載「負面獸」的數碼寶貝？",
                "将攻击目标改为 1 只记述有[负面兽]的我方数码宝贝？",
        ),
        REDIRECT_PICK: PromptRef (
            "Choose 1 of your Digimon with [Negamon] in its text to become the attack target",
                "アタックの対象にする「ネガーモン」の記述がある自分のデジモン1体を選ぶ",
                "選擇要成為攻擊對象的我方1隻有記載「負面獸」的數碼寶貝",
                "选择要成为攻击目标、记述有[负面兽]的我方数码宝贝 1 只",
        ),
    }
    ex9_006("EX9-006") {
        GATE: PromptRef (
            "Trash the bottom card among this Digimon's face-down digivolution cards? Then, this Digimon may digivolve into a Digimon card with the [Ver.5] trait in your trash with the digivolution cost reduced by 1.",
                "このデジモンの裏向きの進化元を下から1枚破棄する？その後、このデジモンを自分のトラッシュの特徴に「Ver.5」を持つデジモンカードに、支払う進化コストを1減らして進化できる。",
                "從此數碼寶貝背面朝上的進化元中，廢除最下面的1張卡片？之後，此數碼寶貝可以耗費進化消耗值-1進化成我方廢卡區中擁有「Ver.5」特徵的數碼寶貝卡片。",
                "从此数码宝贝正面朝下的进化源中，丢弃最下方的1张卡牌？此后，可以将此数码宝贝以需支付的进化费用-1进化成我方废弃区中拥有“Ver.5”特征的数码宝贝卡牌。",
        ),
        PICK: PromptRef (
            "Choose 1 Digimon card with the [Ver.5] trait in your trash for this Digimon to digivolve into (digivolution cost reduced by 1)",
                "このデジモンの進化先となる、自分のトラッシュの特徴に「Ver.5」を持つデジモンカード1枚を選ぶ（支払う進化コスト-1）",
                "選擇我方廢卡區中1張擁有「Ver.5」特徵的數碼寶貝卡片，讓此數碼寶貝進化（耗費進化消耗值-1）",
                "选择我方废弃区中1张拥有“Ver.5”特征的数码宝贝卡牌，让此数码宝贝进化（需支付的进化费用-1）",
        ),
    }
    ex9_007("EX9-007") {
        GROUP_VERX_CARD: HeadingRef (
            "card with the [Ver.1] trait",
                "特徴に「Ver.1」を持つカード",
                "擁有「Ver.1」特徵的卡片",
                "拥有“Ver.1”特征的卡牌",
        ),
    }
    ex9_009("EX9-009") {
        PLACE_BOOST_GATE: PromptRef (
            "Place your deck's top card face down as this Digimon's bottom digivolution card so it gets +1000 DP for each of its face-down digivolution cards until your opponent's turn ends?",
                "自分のデッキの上から1枚をこのデジモンの進化元の下に裏向きで置くことで、相手のターン終了まで、このデジモンの裏向きの進化元1枚ごとにDP+1000する？",
                "從我方卡組最上面將 1 張卡片背面朝上放置在此數碼寶貝的進化元下面，在對方回合結束前，此數碼寶貝每有 1 張背面朝上的進化元卡，DP值+1000？",
                "将我方卡组最上方的 1 张卡牌正面朝下置于此数码宝贝的进化源最下方，直到对方的回合结束为止，此数码宝贝每持有 1 张正面朝下的进化源，DP+1000？",
        ),
    }
    ex9_010("EX9-010") {
        PLACE_DELETE_GATE: PromptRef (
            "Place 1 card in your hand face down as this Digimon's bottom digivolution card to delete 1 of your opponent's Digimon with 4000 DP or less?",
                "自分の手札1枚をこのデジモンの進化元の下に裏向きで置くことで、DP4000以下の相手のデジモン1体を消滅させる？",
                "將我方 1 張手牌背面朝上放置在此數碼寶貝的進化元下面，消滅對方 1 隻 DP 值 4000 以下的數碼寶貝？",
                "将我方 1 张手牌正面朝下置于此数码宝贝的进化源最下方，消灭对方 1 只 DP 不高于 4000 的数码宝贝？",
        ),
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with 4000 DP or less to delete",
                "DP4000以下の相手のデジモンを1体選んで消滅させる",
                "選擇對方1隻DP值4000以下的數碼寶貝消滅",
                "选择对方1只DP不高于4000的数码宝贝消灭",
        ),
    }
    ex9_011("EX9-011") {
        REDUCE_GATE: PromptRef (
            "Trash 1 [Cyborg] or [Ver.1] trait card from your hand to reduce this card's play cost by 2?",
                "自分の手札から特徴に「サイボーグ型」または「Ver.1」を持つカードを1枚破棄し、このカードの登場コストを2減らす？",
                "從我方手牌中，廢除1張擁有「生化型」或「Ver.1」特徵的卡片，使這張卡片的登場消耗值-2？",
                "从我方的手牌中，丢弃1张拥有“改造型”或“Ver.1”特征的卡牌，使此卡牌的登场费用-2？",
        ),
        REDUCE_PICK: PromptRef (
            "Choose 1 [Cyborg] or [Ver.1] trait card in your hand to trash (cost)",
                "コストとして破棄する、特徴に「サイボーグ型」または「Ver.1」を持つ手札のカードを1枚選ぶ",
                "選擇要廢除的 1 張擁有[生化型]或[Ver.1]特徵的手牌（費用）",
                "选择要丢弃的 1 张拥有[改造型]或[Ver.1]特征的手牌（费用）",
        ),
        PLACE_DELETE_GATE: PromptRef (
            "Place 1 Digimon card from your trash face down as this Digimon's bottom digivolution card to delete up to 5000 DP total worth of your opponent's Digimon, adding 2000 to this maximum for each of this Digimon's face-down digivolution cards?",
                "自分のトラッシュから、デジモンカード1枚をこのデジモンの進化元の下に裏向きで置くことで、DP合計5000まで、相手のデジモンを消滅させる？（このデジモンの裏向きの進化元1枚ごとにDP上限+2000）",
                "從我方廢卡區中，將 1 張數碼寶貝卡背面朝上放置在此數碼寶貝的進化元下面，消滅對方合計在 DP 值 5000 以內的數碼寶貝？（此數碼寶貝每有 1 張背面朝上的進化元卡，DP 上限 +2000）",
                "从我方的废弃区中，将 1 张数码宝贝卡牌正面朝下置于此数码宝贝的进化源最下方，并消灭对方 DP 合计最高为 5000 的数码宝贝？（此数码宝贝每持有 1 张正面朝下的进化源，DP 上限 +2000）",
        ),
        DELETE_PICK: PromptRef (
            "Choose any number of your opponent's Digimon to delete with total DP 5000 or less, adding 2000 to this maximum for each of this Digimon's face-down digivolution cards",
                "消滅させる相手のデジモンをDP合計5000まで選ぶ（このデジモンの裏向きの進化元1枚ごとに、このDP上限+2000）",
                "選擇要消滅的對方數碼寶貝，DP值合計5000以內（此數碼寶貝每有1張背面朝上的進化元卡，此DP值上限+2000）",
                "选择要消灭的对方数码宝贝，DP合计最高为5000（此数码宝贝每持有1张正面朝下的进化源，此DP上限+2000）",
        ),
    }
    ex9_012("EX9-012") {
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with 8000 DP or less to delete",
                "消滅させるDP8000以下の相手のデジモンを1体選ぶ",
                "選擇要消滅的 DP值8000以下的1隻對方數碼寶貝",
                "选择要消灭的 DP不高于8000的1只对方数码宝贝",
        ),
        EVO_GATE: PromptRef (
            "Digivolve this Digimon into a [Greymon]-name Digimon card in your hand without paying the cost?",
                "このデジモンを、手札の名前に「グレイモン」を含むデジモンカードにコストを支払わずに進化させる？",
                "讓此數碼寶貝不需耗費消耗值進化成手牌中名稱包含「暴龍獸」的數碼寶貝卡片？",
                "让此数码宝贝不支付费用进化成手牌中名称中包含“暴龙兽”的数码宝贝卡牌？",
        ),
        EVO_CARD: PromptRef (
            "Choose the [Greymon]-name Digimon card in your hand to digivolve into",
                "進化先になる、名前に「グレイモン」を含む手札のデジモンカードを選ぶ",
                "選擇要進化成的、手牌中名稱包含「暴龍獸」的數碼寶貝卡片",
                "选择要进化成的、手牌中名称中包含“暴龙兽”的数码宝贝卡牌",
        ),
    }
    ex9_013("EX9-013") {
        ATTACKER_PICK: PromptRef (
            "Choose 1 of your Digimon to attack",
                "アタックする自分のデジモンを1体選ぶ",
                "選擇我方1隻數碼寶貝進行攻擊",
                "选择我方的1只数码宝贝进行攻击",
        ),
        DNA_SET_PROMPT: PromptRef (
            "Choose 2 of your Digimon to DNA digivolve into [Omnimon Alter-S] in your hand",
                "手札の「オメガモン Alter-S」にジョグレス進化させる自分のデジモンを2体選ぶ",
                "選擇我方2隻數碼寶貝，合體進化成我方手牌中的「奧米加獸 Alter-S」",
                "选择我方2只数码宝贝，合步进化成我方手牌中的“奥米加兽 Alter-S”",
        ),
        DEDIGIVOLVE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to ＜De-Digivolve 3＞",
                "≪退化3≫させる相手のデジモンを1体選ぶ",
                "選擇 1 隻要進行《退化3》的對方數碼寶貝",
                "选择 1 只要进行《退化3》的对方数码宝贝",
        ),
    }
    ex9_014("EX9-014") {
        GROUP_VERX_CARD: HeadingRef (
            "card with the [Ver.2] trait",
                "特徴に「Ver.2」を持つカード",
                "擁有「Ver.2」特徵的卡片",
                "拥有“Ver.2”特征的卡牌",
        ),
    }
    ex9_015("EX9-015") {
        TRASH_BOTTOM_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to trash its bottom digivolution card",
                "一番下の進化元カードを破棄する相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝，廢除其最下面的1張進化元卡片",
                "选择 1 只对方数码宝贝，丢弃其最下方的1张进化源卡牌",
        ),
    }
    ex9_017("EX9-017") {
        PLACE_TRASH_GATE: PromptRef (
            "Place 1 card in your hand face down as this Digimon's bottom digivolution card to trash 1 digivolution card from your opponent's Digimon for each of this Digimon's face-down digivolution cards?",
                "自分の手札1枚をこのデジモンの進化元の下に裏向きで置くことで、このデジモンの裏向きの進化元1枚ごとに、相手のデジモンの進化元を選んで1枚破棄する？",
                "將我方 1 張手牌背面朝上放置在此數碼寶貝的進化元下面，此數碼寶貝每有 1 張背面朝上的進化元卡，選擇並廢除 1 張對方數碼寶貝的進化元卡？",
                "将我方1张手牌正面朝下置于此数码宝贝的进化源最下方，此数码宝贝每持有1张正面朝下的进化源，选择并丢弃对方数码宝贝的1张进化源？",
        ),
        TRASH_PER_FACEDOWN: PromptRef (
            "Choose digivolution cards to trash from your opponent's Digimon, 1 for each of this Digimon's face-down digivolution cards",
                "このデジモンの裏向きの進化元1枚ごとに、破棄する相手のデジモンの進化元を1枚選ぶ",
                "此數碼寶貝每有 1 張背面朝上的進化元，將對方數碼寶貝的進化元卡 1 張廢除",
                "此数码宝贝每持有1张正面朝下的进化源，选择并丢弃对方数码宝贝的1张进化源",
        ),
    }
    ex9_018("EX9-018") {
        REDUCE_GATE: PromptRef (
            "Trash 1 [Cyborg] or [Ver.2] trait card from your hand to reduce this card's play cost by 2?",
                "自分の手札から特徴に「サイボーグ型」または「Ver.2」を持つカードを1枚破棄し、このカードの登場コストを2減らす？",
                "從我方手牌廢除1張擁有「生化型」或「Ver.2」特徵的卡片，使此卡片的登場消耗值-2？",
                "从我方手牌丢弃1张拥有“改造型”或“Ver.2”特征的卡牌，使此卡牌的登场费用-2？",
        ),
        REDUCE_PICK: PromptRef (
            "Choose 1 [Cyborg] or [Ver.2] trait card in your hand to trash (cost)",
                "コストとして破棄する、特徴に「サイボーグ型」または「Ver.2」を持つ手札のカードを1枚選ぶ",
                "選擇要廢除的 1 張擁有「生化型」或「Ver.2」特徵的我方手牌卡片（代價）",
                "选择要丢弃的 1 张拥有“改造型”或“Ver.2”特征的我方手牌卡牌（代价）",
        ),
        PLACE_TRASH_GATE: PromptRef (
            "Place 1 Digimon card from your trash face down as this Digimon's bottom digivolution card to trash 1 digivolution card from 1 of your opponent's Digimon per face-down digivolution card, then return 1 of their Digimon with no digivolution cards to the bottom of the deck?",
                "自分のトラッシュから、デジモンカード1枚をこのデジモンの進化元の下に裏向きで置くことで、相手のデジモン1体の進化元をこのデジモンの裏向きの進化元1枚ごとに、選んで1枚破棄する？（その後、進化元を持たない相手のデジモン1体をデッキの下に戻す）",
                "從我方廢卡區中，將 1張數碼寶貝卡片背面朝上放置在此數碼寶貝的進化元下面，此數碼寶貝每有 1 張背面朝上的進化元卡，選擇並廢除 1 張對方 1 隻數碼寶貝的進化元卡？（之後，將對方 1 隻未持有進化元的數碼寶貝放回卡組下面）",
                "从我方的废弃区中，将 1 张数码宝贝卡牌正面朝下置于此数码宝贝的进化源最下方，并选择对方的 1 只数码宝贝，此数码宝贝每持有 1 张正面朝下的进化源，丢弃被选中数码宝贝的 1 张进化源？（此后，将对方 1 只没有进化源的数码宝贝放回到其卡组最下方）",
        ),
        TARGET_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to trash digivolution cards from",
                "進化元を破棄する相手のデジモンを1体選ぶ",
                "選擇 1 隻要廢除其進化元的對方數碼寶貝",
                "选择 1 只要丢弃其进化源的对方数码宝贝",
        ),
        RETURN_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with no digivolution cards to return to the bottom of the deck",
                "進化元のない相手のデジモンを1体選び、デッキの下に戻す",
                "選擇 1 隻沒有進化元的對方數碼寶貝，放回卡組下面",
                "选择 1 只没有进化源的对方数码宝贝，放回到其卡组最下方",
        ),
        INH_UNSUSPEND: PromptRef (
            "Choose 1 of your Digimon to unsuspend",
                "アクティブにする自分のデジモンを1体選ぶ",
                "選擇 1 隻要置為活動狀態的我方數碼寶貝",
                "选择 1 只要转换为活跃状态的我方数码宝贝",
        ),
    }
    ex9_019("EX9-019") {
        NO_SUSPEND_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon or Tamers — it can't suspend until the end of their turn",
                "相手のターン終了まで、レストできなくなる相手のデジモンかテイマーを1体選ぶ",
                "選擇對方1隻數碼寶貝或馴獸師，在對方回合結束前，其無法休息",
                "选择对方的1只数码宝贝或驯兽师，直到对方的回合结束为止，其无法转换为休息状态",
        ),
        EVO_GATE: PromptRef (
            "Digivolve this Digimon into a [Garurumon]-name Digimon card in your hand without paying the cost?",
                "このデジモンを、手札の名前に「ガルルモン」を含むデジモンカードにコストを支払わずに進化させる？",
                "將此數碼寶貝不需耗費消耗值進化成我方手牌中名稱包含「加魯魯獸」的數碼寶貝卡？",
                "将此数码宝贝不支付费用进化成我方手牌中名称包含“加鲁鲁兽”的数码宝贝卡牌？",
        ),
        EVO_CARD: PromptRef (
            "Choose the [Garurumon]-name Digimon card in your hand to digivolve into",
                "進化先になる、名前に「ガルルモン」を含む手札のデジモンカードを選ぶ",
                "選擇要進化成的、我方手牌中名稱包含「加魯魯獸」的數碼寶貝卡",
                "选择要进化成的、我方手牌中名称包含“加鲁鲁兽”的数码宝贝卡牌",
        ),
        DEDIG_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to ＜De-Digivolve 1＞",
                "≪退化1≫させる相手のデジモンを1体選ぶ",
                "選擇要進行《退化1》的 1 隻對方數碼寶貝",
                "选择要进行《退化1》的 1 只对方数码宝贝",
        ),
    }
    ex9_020("EX9-020") {
        RETURN_PICK: PromptRef (
            "Choose 1 of your opponent's level 5 or lower Digimon to return to the bottom of the deck",
                "デッキの下に戻す、Lv.5以下の相手のデジモンを1体選ぶ",
                "選擇要放回卡組下面的1隻Lv.5以下的對方數碼寶貝",
                "选择要放回到其卡组最下方的1只等级不高于Lv.5的对方数码宝贝",
        ),
        DNA_GATE: PromptRef (
            "When any of your level 6 Digimon would leave the battle area other than in battle, have 2 of your Digimon DNA digivolve into [Omnimon Alter-S] in your hand?",
                "Lv.6の自分のデジモンがバトル以外でバトルエリアを離れるとき、自分のデジモン2体で手札の「オメガモン Alter-S」にジョグレス進化させる？",
                "我方Lv.6數碼寶貝因對戰以外的原因即將離開戰鬥區時，將我方2隻數碼寶貝合體進化成手牌中的「奧米加獸 Alter-S」？",
                "当我方的Lv.6数码宝贝因战斗以外的方式将要离开战斗区时，将我方2只数码宝贝合步进化成手牌中的“奥米加兽 Alter-S”？",
        ),
        DNA_SET_PROMPT: PromptRef (
            "Choose 2 of your Digimon to DNA digivolve into [Omnimon Alter-S]",
                "[オメガモン Alter-S]にジョグレス進化させる自分のデジモンを2体選ぶ",
                "選擇要 合體進化成[奧米加獸 Alter-S]的 2 隻你的數碼寶貝",
                "选择要 合步进化成[奥米加兽 Alter-S]的 2 只你的数码宝贝",
        ),
    }
    ex9_021("EX9-021") {
        PLAY_GATE: PromptRef (
            "Play 1 card with [Greymon] in its name or the [Ver.1] trait and 1 card with [Garurumon] in its name or the [Ver.2] trait from this Digimon's digivolution cards without paying the costs? If this effect plays a card, place this Digimon as your top security card.",
                "このデジモンの進化元から、名称に「グレイモン」を含むか特徴に「Ver.1」を持つカード1枚と名称に「ガルルモン」を含むか特徴に「Ver.2」を持つカード1枚をコストを支払わずに登場させる？この効果で登場したなら、このデジモンを自分のセキュリティの上に置く。",
                "從此數碼寶貝的進化元中，不需耗費消耗值登場1張名稱包含「暴龍獸」或擁有「Ver.1」特徵的卡片和1張名稱包含「加魯魯獸」或擁有「Ver.2」特徵的卡片？若以此效果登場，將此數碼寶貝放置在我方安全區上面。",
                "从此数码宝贝的进化源中，不支付费用登场1张名称中包含“暴龙兽”或拥有“Ver.1”特征的卡牌和1张名称中包含“加鲁鲁兽”或拥有“Ver.2”特征的卡牌？若通过此效果登场，则将此数码宝贝置于我方安防区的最上方。",
        ),
        PICK_G1: PromptRef (
            "Choose 1 card with [Greymon] in its name or the [Ver.1] trait from this Digimon's digivolution cards to play",
                "このデジモンの進化元から登場させる、名称に「グレイモン」を含むか特徴に「Ver.1」を持つカード1枚を選ぶ",
                "選擇要從此數碼寶貝的進化元登場的1張名稱包含「暴龍獸」或擁有「Ver.1」特徵的卡片",
                "选择要从此数码宝贝的进化源登场的1张名称中包含“暴龙兽”或拥有“Ver.1”特征的卡牌",
        ),
        PICK_G2: PromptRef (
            "Choose 1 card with [Garurumon] in its name or the [Ver.2] trait from this Digimon's digivolution cards to play",
                "このデジモンの進化元から登場させる、名称に「ガルルモン」を含むか特徴に「Ver.2」を持つカード1枚を選ぶ",
                "選擇要從此數碼寶貝的進化元登場的1張名稱包含「加魯魯獸」或擁有「Ver.2」特徵的卡片",
                "选择要从此数码宝贝的进化源登场的1张名称中包含“加鲁鲁兽”或拥有“Ver.2”特征的卡牌",
        ),
    }
    ex9_023("EX9-023") {
        GROUP_VERX_CARD: HeadingRef (
            "card with the [Ver.3] trait",
                "特徴に「Ver.3」を持つカード",
                "擁有「Ver.3」特徵的卡片",
                "拥有“Ver.3”特征的卡牌",
        ),
    }
    ex9_024("EX9-024") {
        RETURN_GATE: PromptRef (
            "Trash 1 card from your hand? Then, you may return 1 Digimon card with the [Puppet] trait from your trash to your hand.",
                "自分の手札1枚を破棄する？その後、自分のトラッシュから特徴に「パペット型」を持つデジモンカード1枚を手札に戻せる。",
                "廢除我方手牌1張？之後，可從我方廢卡區將1張擁有「玩偶型」特徵的數碼寶貝卡片放回手牌。",
                "丢弃我方的1张手牌？此后，可以从我方废弃区将1张拥有“玩偶型”特征的数码宝贝卡牌放回到手牌中。",
        ),
        TRASH_COST_PICK: PromptRef (
            "Choose 1 card from your hand to trash (cost)",
                "コストとして破棄する手札を1枚選ぶ",
                "選擇要廢除的 1 張手牌（代價）",
                "选择要丢弃的 1 张手牌（代价）",
        ),
        RETURN_PICK: PromptRef (
            "Choose 1 Digimon card with the [Puppet] trait from your trash to return to your hand",
                "自分のトラッシュから、手札に戻す特徴に「パペット型」を持つデジモンカード1枚を選ぶ",
                "選擇我方廢卡區中要放回手牌的1張擁有「玩偶型」特徵的數碼寶貝卡片",
                "选择我方废弃区中要放回到手牌中的1张拥有“玩偶型”特征的数码宝贝卡牌",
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
    ex9_025("EX9-025") {
        PLACE_DEBUFF_GATE: PromptRef (
            "Place your deck's top card face down as this Digimon's bottom digivolution card to give 1 of your opponent's Digimon -2000 DP for the turn for each of this Digimon's face-down digivolution cards?",
                "自分のデッキの上から1枚をこのデジモンの進化元の下に裏向きで置くことで、ターン終了まで、相手のデジモン1体をこのデジモンの裏向きの進化元1枚ごとにDP-2000する？",
                "從我方卡組上面將 1 張卡片背面朝上放置在此數碼寶貝的進化元下面，在回合結束前，此數碼寶貝每有 1 張背面朝上的進化元卡，對方 1 隻數碼寶貝的 DP 值 -2000？",
                "将我方卡组最上方的 1 张卡牌正面朝下置于此数码宝贝的进化源最下方，直到回合结束为止，此数码宝贝每持有 1 张正面朝下的进化源，对方 1 只数码宝贝的 DP-2000？",
        ),
        DEBUFF_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to give -2000 DP for the turn for each of this Digimon's face-down digivolution cards",
                "ターン終了まで、このデジモンの裏向きの進化元1枚ごとにDP-2000する相手のデジモンを1体選ぶ",
                "此數碼寶貝每有1張背面朝上的進化元卡，選擇對方1隻數碼寶貝，在回合結束前，該數碼寶貝的DP值-2000",
                "此数码宝贝每持有1张正面朝下的进化源，选择对方1只数码宝贝，直到回合结束为止，该数码宝贝的DP-2000",
        ),
    }
    ex9_026("EX9-026") {
        PLACE_DEBUFF_GATE: PromptRef (
            "Place 1 card in your hand face down as this Digimon's bottom digivolution card to give 1 of your opponent's Digimon ＜Security A. -1＞ and -3000 DP until their turn ends?",
                "自分の手札1枚をこのデジモンの進化元の下に裏向きで置くことで、相手のターン終了まで、相手のデジモン1体に≪Sアタック-1≫を与え、DP-3000する？",
                "將我方 1 張手牌背面朝上放置在此數碼寶貝的進化元下面，在對方回合結束前，造成對方 1 隻數碼寶貝《S攻擊-1》、DP 值 -3000？",
                "将我方 1 张手牌正面朝下置于此数码宝贝的进化源最下方，直到对方的回合结束为止，给与对方的 1 只数码宝贝《安防攻击-1》效果，且其 DP-3000？",
        ),
        DEBUFF_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to get ＜Security A. -1＞ and -3000 DP until their turn ends",
                "相手のターン終了まで≪Sアタック-1≫を与え、DP-3000する相手のデジモンを1体選ぶ",
                "選擇1隻對方數碼寶貝，使其在對方回合結束前獲得《S攻擊-1》，且DP值-3000",
                "选择1只对方的数码宝贝，使其直到对方的回合结束为止获得《安防攻击-1》效果，且DP-3000",
        ),
    }
    ex9_027("EX9-027") {
        DEBUFF_GATE: PromptRef (
            "Trash 1 card in your hand to give 1 of your opponent's Digimon -4000 DP for the turn?",
                "自分の手札1枚を破棄して、ターン終了まで相手のデジモン1体をDP-4000する？",
                "廢除我方手牌1張，使對方1隻數碼寶貝這個回合DP值-4000？",
                "丢弃我方的1张手牌，使对方1只数码宝贝本回合DP-4000？",
        ),
        TRASH_COST_PICK: PromptRef (
            "Choose 1 card from your hand to trash (cost)",
                "コストとして破棄する手札を1枚選ぶ",
                "選擇要廢除的 1 張手牌（代價）",
                "选择要丢弃的 1 张手牌（代价）",
        ),
        DEBUFF_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to get -4000 DP for the turn",
                "このターンの間DP-4000する相手のデジモン1体を選ぶ",
                "選擇這個回合DP值-4000的對方1隻數碼寶貝",
                "选择本回合DP-4000的对方1只数码宝贝",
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
    ex9_028("EX9-028") {
        PLACE_GATE: PromptRef (
            "Place 3 [Ver.4] trait Digimon cards from your trash face down as this Digimon's bottom digivolution cards, then it may digivolve into a [Ver.4] trait Digimon card in your hand or trash?",
                "自分のトラッシュから、特徴に「Ver.4」を持つデジモンカード3枚をこのデジモンの進化元の下に裏向きで置くことで、このデジモンを手札/トラッシュの特徴に「Ver.4」を持つデジモンカードに進化させる？",
                "從我方廢卡區中，將3張擁有「Ver.4」特徵的數碼寶貝卡背面朝上放置在此數碼寶貝的進化元下面，之後此數碼寶貝可以進化成我方手牌或廢卡區中擁有「Ver.4」特徵的數碼寶貝卡？",
                "从我方的废弃区中，将3张拥有“Ver.4”特征的数码宝贝卡牌正面朝下置于此数码宝贝的进化源最下方，此后可以将此数码宝贝进化成我方手牌或废弃区中拥有“Ver.4”特征的数码宝贝卡牌？",
        ),
        PLACE_PICK: PromptRef (
            "Choose 3 [Ver.4] trait Digimon cards from your trash to place face down as this Digimon's bottom digivolution cards",
                "自分のトラッシュから、このデジモンの進化元の下に裏向きで置く、特徴に「Ver.4」を持つデジモンカード3枚を選ぶ",
                "從我方廢卡區中，選擇3張擁有「Ver.4」特徵的數碼寶貝卡，背面朝上放置在此數碼寶貝的進化元下面",
                "从我方的废弃区中，选择3张拥有“Ver.4”特征的数码宝贝卡牌，正面朝下置于此数码宝贝的进化源最下方",
        ),
        DIGIVOLVE_PICK: PromptRef (
            "Choose the [Ver.4] trait Digimon card in your hand or trash to digivolve into",
                "進化先となる、手札/トラッシュの特徴「Ver.4」を持つデジモンカードを選ぶ",
                "選擇要進化成的、手牌/廢卡區中擁有「Ver.4」特徵的數碼寶貝卡",
                "选择要进化成的、手牌/废弃区中拥有“Ver.4”特征的数码宝贝卡牌",
        ),
    }
    ex9_029("EX9-029") {
        PLACE_RECOVERY_GATE: PromptRef (
            "Place 1 card in your hand face down as this Digimon's bottom digivolution card, then ＜Recovery +1 ≪Deck≫＞ if you have as many or fewer security cards as its face-down digivolution cards?",
                "自分の手札1枚をこのデジモンの進化元の下に裏向きで置くことで、自分のセキュリティ枚数がこのデジモンの裏向きの進化元枚数以下なら、≪リカバリー+1《デッキ》≫する？",
                "將我方 1 張手牌背面朝上放置在此數碼寶貝的進化元下面，若我方安全區卡片張數少於等於此數碼寶貝背面朝上的進化元卡張數，《復活+1《卡組》》？",
                "将我方 1 张手牌正面朝下置于此数码宝贝的进化源最下方，且若我方安防卡牌张数不多于此数码宝贝正面朝下的进化源张数，则《恢复+1〈卡组〉》？",
        ),
        RECOVERY_DEBUFF: PromptRef (
            "Choose 1 of your opponent's Digimon to get -2000 DP for the turn",
                "ターン終了までDP-2000する相手のデジモンを1体選ぶ",
                "選擇1隻對方數碼寶貝，在回合結束前，DP值-2000",
                "选择1只对方的数码宝贝，直到回合结束为止，DP-2000",
        ),
    }
    ex9_030("EX9-030") {
        REDUCE_GATE: PromptRef (
            "Trash 1 [Cyborg] or [Ver.3] trait card from your hand to reduce this card's play cost by 2?",
                "自分の手札から特徴に「サイボーグ型」または「Ver.3」を持つカードを1枚破棄し、このカードの登場コストを2減らす？",
                "從我方手牌廢除1張擁有「生化型」或「Ver.3」特徵的卡片，使此卡片的登場消耗值-2？",
                "从我方手牌丢弃1张拥有“改造型”或“Ver.3”特征的卡牌，使此卡牌的登场费用-2？",
        ),
        REDUCE_PICK: PromptRef (
            "Choose 1 [Cyborg] or [Ver.3] trait card in your hand to trash (cost)",
                "コストとして破棄する、特徴に「サイボーグ型」または「Ver.3」を持つ手札のカードを1枚選ぶ",
                "選擇要廢除的 1 張擁有「生化型」或「Ver.3」特徵的我方手牌卡片（代價）",
                "选择要丢弃的 1 张拥有“改造型”或“Ver.3”特征的我方手牌卡牌（代价）",
        ),
        PLACE_DEBUFF_GATE: PromptRef (
            "Place 1 Digimon card from your trash face down as this Digimon's bottom digivolution card to give 1 of your opponent's Digimon -3000 DP until their turn ends (-2000 more per face-down digivolution card)?",
                "自分のトラッシュから、デジモンカード1枚をこのデジモンの進化元の下に裏向きで置くことで、相手のターン終了まで、相手のデジモン1体をDP-3000する？（このデジモンの裏向きの進化元1枚ごとに、このDPマイナス効果の数値-2000）",
                "從我方廢卡區中，將 1張數碼寶貝卡片背面朝上放置在此數碼寶貝的進化元下面，在對方回合結束前，對方 1 隻數碼寶貝的 DP值-3000？（此數碼寶貝每有 1 張背面朝上的進化元卡，此DP值減少效果的數值 -2000）",
                "从我方的废弃区中，将 1 张数码宝贝卡牌正面朝下置于此数码宝贝的进化源最下方，直到对方的回合结束为止，对方 1 只数码宝贝的 DP-3000？（此数码宝贝每持有 1 张正面朝下的进化源，此 DP 减少效果的数值再 -2000）",
        ),
        DEBUFF_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to get -3000 DP, and -2000 DP more per face-down digivolution card of this Digimon, until your opponent's turn ends",
                "相手のターン終了までDP-3000し、このデジモンの裏向きの進化元1枚ごとにさらにDP-2000する相手のデジモン1体を選ぶ",
                "選擇對方1隻數碼寶貝，在對方回合結束前DP值-3000，此數碼寶貝每有1張背面朝上的進化元卡，再使其DP值-2000",
                "选择对方1只数码宝贝，直到对方的回合结束为止DP-3000，此数码宝贝每持有1张正面朝下的进化源，再使其DP-2000",
        ),
    }
    ex9_031("EX9-031") {
        TRASH_RECOVERY_GATE: PromptRef (
            "Trash this Digimon's bottom face-down digivolution card to ＜Recovery +1 ≪Deck≫＞?",
                "このデジモンの裏向きの進化元を下から1枚破棄することで、≪リカバリー+1《デッキ》≫する？",
                "從下面廢除此數碼寶貝背面朝上的進化元卡 1 張，《復活+1《卡組》》？",
                "丢弃此数码宝贝最下方的 1 张正面朝下的进化源，并《恢复+1〈卡组〉》？",
        ),
        DEBUFF_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to get -4000 DP for the turn",
                "ターン終了まで、DP-4000する相手のデジモンを1体選ぶ",
                "選擇對方1隻數碼寶貝，在這個回合，其DP值-4000",
                "选择对方1只数码宝贝，在本回合，其DP-4000",
        ),
    }
    ex9_032("EX9-032") {
        DIGIVOLVE_GATE: PromptRef (
            "Delete 1 of your Tokens or other Digimon with the [Puppet] trait so this Digimon may digivolve into a Digimon card with the [Puppet] trait in your hand without paying the cost?",
                "自分のトークンか特徴に「パペット型」を持つ他の自分のデジモン1体を消滅させることで、このデジモンを手札の特徴に「パペット型」を持つデジモンカードにコストを支払わずに進化できる効果を使う？",
                "消滅我方1隻指示物或我方1隻其他擁有「玩偶型」特徵的數碼寶貝，讓此數碼寶貝可以不需耗費消耗值進化成手牌中擁有「玩偶型」特徵的數碼寶貝卡？",
                "消灭我方1张替代卡或我方另1只拥有“玩偶型”特征的数码宝贝，并可以不支付费用将此数码宝贝进化成手牌中拥有“玩偶型”特征的数码宝贝卡牌？",
        ),
        DIGIVOLVE_DELETE_PICK: PromptRef (
            "Choose 1 of your Tokens or other Digimon with the [Puppet] trait to delete",
                "消滅させる、自分のトークンか特徴に「パペット型」を持つ他の自分のデジモンを1体選ぶ",
                "選擇要消滅的我方1隻指示物或我方1隻其他擁有「玩偶型」特徵的數碼寶貝",
                "选择要消灭的我方1张替代卡或我方另1只拥有“玩偶型”特征的数码宝贝",
        ),
        DIGIVOLVE_CARD_PICK: PromptRef (
            "Choose 1 Digimon card with the [Puppet] trait in your hand for this Digimon to digivolve into without paying the cost",
                "このデジモンがコストを支払わずに進化する先の、手札の特徴に「パペット型」を持つデジモンカードを1枚選ぶ",
                "選擇此數碼寶貝要不需耗費消耗值進化成的手牌中1張擁有「玩偶型」特徵的數碼寶貝卡",
                "选择此数码宝贝要不支付费用进化成的手牌中1张拥有“玩偶型”特征的数码宝贝卡牌",
        ),
        LEAVE_GATE: PromptRef (
            "Delete 1 of your Tokens or other Digimon with the [Puppet] trait to prevent this Digimon from leaving the battle area other than by your effects?",
                "自分のトークンか特徴に「パペット型」を持つ他の自分のデジモン1体を消滅させることで、このデジモンが自分の効果以外でバトルエリアを離れるのを防ぐ？",
                "消滅我方1隻指示物或我方1隻其他擁有「玩偶型」特徵的數碼寶貝，使此數碼寶貝不會因我方效果以外的原因離開戰鬥區？",
                "消灭我方1张替代卡或我方另1只拥有“玩偶型”特征的数码宝贝，使此数码宝贝不会因我方效果以外的方式离开战斗区？",
        ),
        LEAVE_DELETE_PICK: PromptRef (
            "Choose 1 of your Tokens or other Digimon with the [Puppet] trait to delete",
                "消滅させる、自分のトークンか特徴に「パペット型」を持つ他の自分のデジモンを1体選ぶ",
                "選擇要消滅的我方1隻指示物或我方1隻其他擁有「玩偶型」特徵的數碼寶貝",
                "选择要消灭的我方1张替代卡或我方另1只拥有“玩偶型”特征的数码宝贝",
        ),
    }
    ex9_033("EX9-033") {
        LOWEST_PICK: PromptRef (
            "Choose 1 of your opponent's lowest-level Digimon to delete",
                "消滅させる、最もLv.の低い相手のデジモンを1体選ぶ",
                "選擇要消滅的、Lv.最低的 1 隻對方數碼寶貝",
                "选择要消灭的、Lv.数值最低的 1 只对方数码宝贝",
        ),
        PLAY_GATE: PromptRef (
            "Play 1 level 4 or lower Digimon card with the [Puppet] trait from your trash without paying the cost?",
                "自分のトラッシュから、特徴に「パペット型」を持つLv.4以下のデジモンカード1枚をコストを支払わずに登場させる？",
                "從我方廢卡區不需耗費消耗值登場1張擁有「玩偶型」特徵、Lv.4以下的數碼寶貝卡片？",
                "从我方废弃区不支付费用登场1张拥有“玩偶型”特征且等级不高于Lv.4的数码宝贝卡牌？",
        ),
    }
    ex9_035("EX9-035") {
        GROUP_VERX_CARD: HeadingRef (
            "card with the [Ver.4] trait",
                "特徴に「Ver.4」を持つカード",
                "擁有「Ver.4」特徵的卡片",
                "拥有“Ver.4”特征的卡牌",
        ),
        SUSPEND_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to suspend",
                "レストさせる相手のデジモンを1体選ぶ",
                "選擇 1 隻要使其休息的對方數碼寶貝",
                "选择 1 只要转换为休息状态的对方数码宝贝",
        ),
    }
    ex9_037("EX9-037") {
        PLACE_SUSPEND_GATE: PromptRef (
            "Place 1 card in your hand face down as this Digimon's bottom digivolution card to suspend 1 of your opponent's Digimon (it can't unsuspend in their next unsuspend phase)?",
                "自分の手札1枚をこのデジモンの進化元の下に裏向きで置くことで、相手のデジモン1体をレストさせる？（そのデジモンは次の相手のアクティブフェイズでアクティブにならない）",
                "將我方 1 張手牌背面朝上放置在此數碼寶貝的進化元下面，使對方 1 隻數碼寶貝休息？（該數碼寶貝在對方下一個活動階段無法為活動狀態）",
                "将我方 1 张手牌正面朝下置于此数码宝贝的进化源最下方，并将对方的 1 只数码宝贝转换为休息状态？（该数码宝贝在下个对方的激活阶段中无法转换为活跃状态）",
        ),
        SUSPEND_LOCK_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to suspend (it can't unsuspend in their next unsuspend phase)",
                "レストさせる相手のデジモンを1体選ぶ（次の相手のアクティブフェイズでアクティブにならない）",
                "選擇對方1隻數碼寶貝使其休息（在對方下一個活動階段無法置為活動狀態）",
                "选择对方的1只数码宝贝转换为休息状态（在下个对方的激活阶段中无法转换为活跃状态）",
        ),
        ATTACK_SUSPEND_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to suspend",
                "レストさせる相手のデジモンを1体選ぶ",
                "選擇 1 隻要使其休息的對方數碼寶貝",
                "选择 1 只要转换为休息状态的对方数码宝贝",
        ),
    }
    ex9_038("EX9-038") {
        PLACE_SUSPEND_GATE: PromptRef (
            "Place 1 card in your hand face down as this Digimon's bottom digivolution card to suspend 1 of your opponent's Digimon (it can't unsuspend in their next unsuspend phase)?",
                "自分の手札1枚をこのデジモンの進化元の下に裏向きで置くことで、相手のデジモン1体をレストさせる？（そのデジモンは次の相手のアクティブフェイズでアクティブにならない）",
                "將我方 1 張手牌背面朝上放置在此數碼寶貝的進化元下面，使對方 1 隻數碼寶貝休息？（該數碼寶貝在對方下一個活動階段無法為活動狀態）",
                "将我方 1 张手牌正面朝下置于此数码宝贝的进化源最下方，并将对方的 1 只数码宝贝转换为休息状态？（该数码宝贝在下个对方的激活阶段中无法转换为活跃状态）",
        ),
        SUSPEND_LOCK_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to suspend (it can't unsuspend in their next unsuspend phase)",
                "レストさせる相手のデジモンを1体選ぶ（次の相手のアクティブフェイズでアクティブにならない）",
                "選擇 1 隻要使其休息的對方數碼寶貝（在對方下一個活動階段無法為活動狀態）",
                "选择 1 只要转换为休息状态的对方数码宝贝（在下个对方的激活阶段中无法转换为活跃状态）",
        ),
    }
    ex9_039("EX9-039") {
        ATTACKER_PICK: PromptRef (
            "You may choose 1 of your Digimon to attack your opponent's Digimon",
                "相手のデジモンをアタックする自分のデジモンを1体選んでもよい",
                "可選擇 1 隻我方數碼寶貝攻擊對方數碼寶貝",
                "可选择 1 只我方数码宝贝攻击对方数码宝贝",
        ),
        SUSPEND_PICK: PromptRef (
            "Choose your opponent's Digimon to suspend (1 for each of this Digimon's face-down digivolution cards)",
                "レストさせる相手のデジモンを選ぶ（このデジモンの裏向きの進化元1枚ごとに1体）",
                "選擇要使其休息的對方數碼寶貝（此數碼寶貝每有 1 張背面朝上的進化元選 1 隻）",
                "选择要转换为休息状态的对方数码宝贝（此数码宝贝每有 1张正面朝下的进化源选 1 只）",
        ),
        SUSPEND_ONE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon or Tamers to suspend",
                "レストさせる相手のデジモン/テイマーを1体選ぶ",
                "選擇要使其休息的 1 隻對方數碼寶貝或馴獸師",
                "选择要转换为休息状态的 1 只对方数码宝贝或驯兽师",
        ),
    }
    ex9_040("EX9-040") {
        SUSPEND_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to suspend",
                "レストさせる相手のデジモンを1体選ぶ",
                "選擇要使其休息的 1 隻對方數碼寶貝",
                "选择要转换为休息状态的 1 只对方数码宝贝",
        ),
    }
    ex9_041("EX9-041") {
        SUSPEND_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to suspend",
                "レストさせる相手のデジモンを1体選ぶ",
                "選擇 1 隻要使其休息的對方數碼寶貝",
                "选择 1 只要转换为休息状态的对方数码宝贝",
        ),
        TRASH_COST: PromptRef (
            "Trash this Digimon's bottom face-down digivolution card to return 1 of your opponent's suspended Digimon with the lowest DP to the hand?",
                "このデジモンの進化元の裏向きのカードを下から1枚破棄して、相手のレスト状態でDPが最も低いデジモン1体を手札に戻す？",
                "從下面廢除此數碼寶貝背面朝上的進化元卡 1 張，將對方 1 隻 DP值最低且處於休息狀態的數碼寶貝放回手牌？",
                "丢弃此数码宝贝最下方的 1 张正面朝下的进化源，将对方 1 只 DP最低且处于休息状态的数码宝贝放回到其手牌中？",
        ),
        RETURN_LOWEST: PromptRef (
            "Choose 1 of your opponent's suspended Digimon with the lowest DP to return to the hand",
                "手札に戻す相手のレスト状態でDPが最も低いデジモンを1体選ぶ",
                "選擇 1 隻要放回手牌的、對方處於休息狀態且 DP值最低的數碼寶貝",
                "选择 1 只要放回到其手牌中的、对方处于休息状态且 DP最低的数码宝贝",
        ),
    }
    ex9_042("EX9-042") {
        SUSPEND_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to suspend",
                "レストさせる相手のデジモンを1体選ぶ",
                "選擇要使其休息的 1 隻對方數碼寶貝",
                "选择要转换为休息状态的 1 只对方数码宝贝",
        ),
        LOCK_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon — it can't unsuspend until the end of their turn",
                "相手のターン終了まで、アクティブにできなくなる相手のデジモンを1体選ぶ",
                "選擇對方1隻數碼寶貝，在對方回合結束前，其無法置為活動狀態",
                "选择对方1只数码宝贝，直到对方的回合结束为止，其无法转换为活跃状态",
        ),
        EVO_GATE: PromptRef (
            "Digivolve this Digimon into a Digimon card with the [WG] trait in your hand without paying the cost?",
                "このデジモンを、自分の手札の特徴に「WG」を持つデジモンカードにコストを支払わずに進化させる？",
                "讓此數碼寶貝不需耗費消耗值進化成我方手牌中擁有「WG」特徵的數碼寶貝卡片？",
                "让此数码宝贝不支付费用进化成我方手牌中拥有“WG”特征的数码宝贝卡牌？",
        ),
        EVO_CARD: PromptRef (
            "Choose 1 Digimon card with the [WG] trait in your hand to digivolve into",
                "進化先になる、自分の手札の特徴に「WG」を持つデジモンカード1枚を選ぶ",
                "選擇要進化成的我方手牌中1張擁有「WG」特徵的數碼寶貝卡片",
                "选择要进化成的我方手牌中1张拥有“WG”特征的数码宝贝卡牌",
        ),
        UNSUSPEND_GATE: PromptRef (
            "Unsuspend 1 of your Digimon with the [WG] trait?",
                "特徴に「WG」を持つ自分のデジモン1体をアクティブにする？",
                "將我方1隻擁有「WG」特徵的數碼寶貝置為活動狀態？",
                "将我方1只拥有“WG”特征的数码宝贝转换为活跃状态？",
        ),
        UNSUSPEND_PICK: PromptRef (
            "Choose 1 of your Digimon with the [WG] trait to unsuspend",
                "アクティブにする、特徴に「WG」を持つ自分のデジモン1体を選ぶ",
                "選擇要置為活動狀態的我方1隻擁有「WG」特徵的數碼寶貝",
                "选择要转换为活跃状态的我方1只拥有“WG”特征的数码宝贝",
        ),
    }
    ex9_043("EX9-043") {
        REDUCE_GATE: PromptRef (
            "Trash 1 [Cyborg] or [Ver.5] trait card from your hand to reduce this card's play cost by 2?",
                "自分の手札から特徴に「サイボーグ型」または「Ver.5」を持つカードを1枚破棄し、このカードの登場コストを2減らす？",
                "從我方手牌中，廢除1張擁有「生化型」或「Ver.5」特徵的卡片，使這張卡片耗費的登場消耗值-2？",
                "从我方的手牌中，丢弃1张拥有“改造型”或“Ver.5”特征的卡牌，使此卡牌需支付的登场费用-2？",
        ),
        REDUCE_PICK: PromptRef (
            "Choose 1 [Cyborg] or [Ver.5] trait card in your hand to trash (cost)",
                "コストとして破棄する、特徴に「サイボーグ型」または「Ver.5」を持つ手札のカードを1枚選ぶ",
                "選擇我方手牌中1張擁有「生化型」或「Ver.5」特徵的卡片廢除（代價）",
                "选择我方手牌中1张拥有“改造型”或“Ver.5”特征的卡牌丢弃（代价）",
        ),
        PLACE_DEDIGIVOLVE_GATE: PromptRef (
            "Place 1 Digimon card from your trash face down as this Digimon's bottom digivolution card to ＜De-Digivolve 1＞ 1 of your opponent's Digimon per face-down digivolution card, then delete 1 of your opponent's Digimon with 3000 DP or lower?",
                "自分のトラッシュから、デジモンカード1枚をこのデジモンの進化元の下に裏向きで置くことで、相手のデジモン1体をこのデジモンの裏向きの進化元1枚ごとに≪退化1≫させる？（その後、DP3000以下の相手のデジモン1体を消滅させる）",
                "從我方廢卡區中，將 1 張數碼寶貝卡背面朝上放置在此數碼寶貝的進化元下面，此數碼寶貝每有 1 張背面朝上的進化元卡，將對方 1 隻數碼寶貝《退化1》？（之後，消滅對方 1 隻 DP 值 3000 以下的數碼寶貝）",
                "从我方的废弃区中，将 1 张数码宝贝卡牌正面朝下置于此数码宝贝的进化源最下方，且此数码宝贝每持有 1 张正面朝下的进化源，将对方的 1 只数码宝贝《退化1》？（此后，消灭对方 1 只 DP 不高于 3000 的数码宝贝）",
        ),
        DEDIGIVOLVE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to ＜De-Digivolve 1＞ for each of this Digimon's face-down digivolution cards",
                "≪退化1≫させる相手のデジモンを1体選ぶ（このデジモンの裏向きの進化元1枚ごとに1回）",
                "選擇對方1隻數碼寶貝《退化1》（此數碼寶貝每有1張背面朝上的進化元卡，對該對方數碼寶貝發揮1次）",
                "选择对方的1只数码宝贝《退化1》（此数码宝贝每持有1张正面朝下的进化源，对该对方数码宝贝发动1次）",
        ),
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with 3000 DP or lower to delete",
                "消滅させる、DP3000以下の相手のデジモンを1体選ぶ",
                "選擇對方1隻DP值3000以下的數碼寶貝消滅",
                "选择对方1只DP不高于3000的数码宝贝消灭",
        ),
    }
    ex9_044("EX9-044") {
        REDUCE_GATE: PromptRef (
            "Suspend 1 of your [WG] trait Digimon to reduce this card's play cost by 4?",
                "自分の[WG]のデジモンを1体レストして、このカードの登場コストを-4する？",
                "使你的 1 隻擁有「WG」特徵的數碼寶貝休息，使此卡的登場消耗值 -4？",
                "让你 1 只[WG]特征数码宝贝转换为休息状态，使此卡的登场费用 -4？",
        ),
        REDUCE_PICK: PromptRef (
            "Choose 1 of your [WG] trait Digimon to suspend",
                "レストする自分の[WG]のデジモンを1体選ぶ",
                "選擇 1 隻要使其休息的你的[WG]特徵數碼寶貝",
                "选择 1 只要转换为休息状态的你的[WG]特征数码宝贝",
        ),
        SUSPEND_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon or Tamers to suspend",
                "レストする相手のデジモンかテイマーを1体選ぶ",
                "選擇 1 隻要使其休息的對方數碼寶貝或馴獸師",
                "选择 1 只要转换为休息状态的对方数码宝贝或驯兽师",
        ),
        NO_UNSUSPEND_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon or Tamers — it can't unsuspend until the end of their turn",
                "相手のターン終了までアクティブにならなくなる相手のデジモンかテイマーを1体選ぶ",
                "選擇 1 隻對方數碼寶貝或馴獸師（在對方回合結束前，其無法為活動狀態）",
                "选择 1 只对方数码宝贝或驯兽师（直到对方的回合结束为止，其无法转换为活跃状态）",
        ),
        DNA_GATE: PromptRef (
            "Have 2 of your Digimon DNA digivolve into a [WG] trait Digimon card in your hand?",
                "自分のデジモン2体を、手札の[WG]のデジモンカードにジョグレス進化させる？",
                "讓你 2 隻數碼寶貝 合體進化成手牌中的[WG]特徵數碼寶貝卡？",
                "让你 2 只数码宝贝 合步进化成手牌中的[WG]特征数码宝贝卡牌？",
        ),
        DNA_SET_PROMPT: PromptRef (
            "Choose the [WG] trait Digimon card in your hand to DNA digivolve into and 2 of your Digimon as its sources",
                "ジョグレス進化先となる手札の[WG]のデジモンカードと、素材となる自分のデジモン2体を選ぶ",
                "選擇要 合體進化成的手牌[WG]特徵數碼寶貝卡，以及作為素材的 2 隻你的數碼寶貝",
                "选择要 合步进化成的手牌[WG]特征数码宝贝卡牌，以及作为素材的 2 只你的数码宝贝",
        ),
    }
    ex9_045("EX9-045") {
        PLAY_GATE: PromptRef (
            "Play 1 Digimon card with the [WG] trait and a play cost of 7 or less from your hand without paying the cost?",
                "自分の手札から、特徴に「WG」を持つ登場コスト7以下のデジモンカード1枚をコストを支払わずに登場させる？",
                "從我方手牌不需耗費消耗值登場1張擁有「WG」特徵、登場消耗值7以下的數碼寶貝卡片？",
                "从我方手牌不支付费用登场1张拥有“WG”特征且登场费用不高于7的数码宝贝卡牌？",
        ),
        RETURN_PICK: PromptRef (
            "Choose up to 2 of your opponent's Digimon to return to the bottom of the deck",
                "デッキの下に戻す、相手のデジモンを2体まで選ぶ",
                "選擇至多2隻要放回卡組下面的對方數碼寶貝",
                "选择最多 2 只要放回到其卡组最下方的对方数码宝贝",
        ),
    }
