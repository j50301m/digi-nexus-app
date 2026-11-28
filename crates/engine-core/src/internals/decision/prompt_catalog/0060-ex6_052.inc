    ex6_052("EX6-052") {
        PLAY_LV3_GATE: PromptRef (
            "Play 1 level 3 purple Digimon card from your trash without paying the cost?",
                "自分のトラッシュから紫のLv.3のデジモンカード1枚をコストを支払わず登場させる？",
                "從我方廢卡區不需耗費消耗值登場 1 張紫色 Lv.3數碼寶貝卡？",
                "从我方废弃区不支付费用登场1张Lv.3的紫色数码宝贝卡牌？",
        ),
        PLAY_LE4_GATE: PromptRef (
            "Play 1 level 4 or lower purple Digimon card from your trash without paying the cost?",
                "自分のトラッシュから紫のLv.4以下のデジモンカード1枚をコストを支払わず登場させる？",
                "從我方廢卡區不需耗費消耗值登場 1 張紫色 Lv.4以下的數碼寶貝卡？",
                "从我方废弃区不支付费用登场1张等级不高于Lv.4的紫色数码宝贝卡牌？",
        ),
    }
    ex6_053("EX6-053") {
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's level 4 or lower Digimon to delete",
                "消滅させる相手のLv.4以下のデジモンを1体選ぶ",
                "選擇要消滅的1隻對方Lv.4以下的數碼寶貝",
                "选择要消灭的1只对方等级不高于Lv.4的数码宝贝",
        ),
        PLAY_MIREI_GATE: PromptRef (
            "If you have no [Mirei Mikagura] in play, play 1 [Mirei Mikagura] from your trash without paying the cost?",
                "自分の「御神楽ミレイ」がいないなら、自分のトラッシュから「御神楽ミレイ」1枚をコストを支払わずに登場させる？",
                "若場上不存在我方「御神樂米蕾」，從我方廢卡區中，不需耗費消耗值登場1張「御神樂米蕾」？",
                "若我方的场上不存在“御神乐美丽”，从我方的废弃区中，不支付费用登场1张“御神乐美丽”？",
        ),
    }
    ex6_054("EX6-054") {
        OPP_DELETE_PICK: PromptRef (
            "You may delete 1 of your Digimon or Tamers (if this effect doesn't delete, your opponent trashes your top security card and ＜Recovery +1 ≪Deck≫＞)",
                "自分のデジモンかテイマーを1体消滅させてもよい（この効果で消滅しなかったなら、相手はあなたのセキュリティを上から1枚破棄し、≪リカバリー+1《デッキ》≫）",
                "你可以消滅 1 隻你的數碼寶貝或馴獸師（若以此效果沒有消滅，對方從你的安全區最上面廢除 1 張卡片，並《復活+1《卡組》》）",
                "你可以消灭 1 只你的数码宝贝或驯兽师（若通过此效果没有消灭，则对方丢弃你安防区最上方的 1 张卡牌，并《恢复+1〈卡组〉》）",
        ),
        COST_SOURCE_MODE: PromptRef (
            "Return 1 [Lucemon] to the bottom of the deck as the cost — from where?",
                "コストとして「ルーチェモン」1枚をデッキの下に戻す——どこから？",
                "作為代價將1張「光明獸」放回卡組下面：從哪裡？",
                "作为代价将1张“光明兽”放回到卡组最下方：从哪里？",
        ),
        COST_GATE: PromptRef (
            "Return 1 [Lucemon] from this Digimon's digivolution cards or your trash to the bottom of the deck? Then, you may play 1 [Lucemon: Satan Mode] or 1 level 6 Digimon card with the [Seven Great Demon Lords] trait from your trash without paying the cost.",
                "このデジモンの進化元か自分のトラッシュの「ルーチェモン」1枚をデッキの下に戻す？その後、自分のトラッシュから、「ルーチェモン：サタンモード」か特徴に「七大魔王」を持つLv.6のデジモンカード1枚をコストを支払わずに登場できる。",
                "將此數碼寶貝進化元中或我方廢卡區中的1張「光明獸」放回卡組下面？之後，可從我方廢卡區不需耗費消耗值登場1張「光明獸：撒旦型態」或擁有「七大魔王」特徵Lv.6的數碼寶貝卡片。",
                "将此数码宝贝进化源中或我方废弃区中的1张“光明兽”放回到卡组最下方？此后，可以从我方废弃区不支付费用登场1张“光明兽：撒旦形态”或拥有“七大魔王”特征的Lv.6数码宝贝卡牌。",
        ),
        MODE_FROM_DV: PromptRef (
            "Digivolution cards", "進化元から", "進化元中", "进化源中",
        ),
        MODE_FROM_TRASH: PromptRef (
            "Trash", "トラッシュから", "廢卡區中", "废弃区中",
        ),
        DV_LUCEMON_PICK: PromptRef (
            "Choose 1 [Lucemon] among this Digimon's digivolution cards to return to the deck bottom (cost)",
                "デッキの下に戻す、このデジモンの進化元の「ルーチェモン」を1枚選ぶ（コスト）",
                "選擇要放回卡組下面的、此數碼寶貝進化元中的「光明獸」1 張（代價）",
                "选择要放回到卡组最下方的、此数码宝贝进化源中的「光明兽」1 张（代价）",
        ),
        TRASH_LUCEMON_PICK: PromptRef (
            "Choose 1 [Lucemon] in your trash to return to the deck bottom (cost)",
                "デッキの下に戻す、トラッシュの「ルーチェモン」を1枚選ぶ（コスト）",
                "選擇要放回卡組下面的、廢卡區的「光明獸」1 張（代價）",
                "选择要放回到卡组最下方的、废弃区的「光明兽」1 张（代价）",
        ),
        PLAY_PICK: PromptRef (
            "Choose 1 [Lucemon: Satan Mode] or 1 level 6 Digimon card with the [Seven Great Demon Lords] trait from your trash to play without paying the cost",
                "自分のトラッシュから、コストを支払わずに登場させる「ルーチェモン：サタンモード」か特徴に「七大魔王」を持つLv.6のデジモンカード1枚を選ぶ",
                "從我方廢卡區選擇要不需耗費消耗值登場的1張「光明獸：撒旦型態」或擁有「七大魔王」特徵Lv.6的數碼寶貝卡片",
                "从我方废弃区选择要不支付费用登场的1张“光明兽：撒旦形态”或拥有“七大魔王”特征的Lv.6数码宝贝卡牌",
        ),
    }
    ex6_055("EX6-055") {
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's level 5 or lower Digimon to delete",
                "消滅させるLv.5以下の相手のデジモンを1体選ぶ",
                "選擇要消滅的對方 1 隻 Lv.5以下的數碼寶貝",
                "选择要消灭的对方1只等级不高于Lv.5的数码宝贝",
        ),
        OPP_TRASH_PICK: PromptRef (
            "Choose 1 card in your hand to trash",
                "破棄する自分の手札のカード1枚を選ぶ",
                "選擇要廢除的自身 1 張手牌",
                "选择要丢弃的自身1张手牌",
        ),
    }
    ex6_056("EX6-056") {
        DEDIGIVOLVE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to ＜De-Digivolve 2＞",
                "≪退化2≫する相手のデジモンを1体選ぶ",
                "選擇要《退化2》的對方數碼寶貝 1 隻",
                "选择要《退化2》的对方数码宝贝 1 只",
        ),
    }
    ex6_057("EX6-057") {
        GRANT_TARGET_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to gain \"[End of Your Turn] Delete this Digimon\" (until their turn ends)",
                "「【自分のターン終了時】このデジモンを消滅させる。」の効果を与える相手のデジモンを1体選ぶ（相手のターン終了まで）",
                "選擇 1 隻對方數碼寶貝，造成「【我方回合結束時】消滅此數碼寶貝。」的效果（直到對方回合結束）",
                "选择 1 只对方数码宝贝，给与“【我方的回合结束时】消灭此数码宝贝。”效果（直到对方的回合结束）",
        ),
        PREVENT_GATE: PromptRef (
            "Delete 1 level 5 or lower Digimon so this Digimon doesn't leave the battle area?",
                "Lv.5以下のデジモン1体を消滅させて、このデジモンがバトルエリアから離れないようにする？",
                "消滅 1 隻Lv.5以下的數碼寶貝，使此數碼寶貝不離開戰鬥區？",
                "消灭 1 只等级不高于Lv.5的数码宝贝，使此数码宝贝不离开战斗区？",
        ),
        PREVENT_DELETE_PICK: PromptRef (
            "Choose 1 level 5 or lower Digimon to delete (cost)",
                "消滅させるLv.5以下のデジモンを1体選ぶ（コスト）",
                "選擇要消滅的 1 隻Lv.5以下的數碼寶貝（代價）",
                "选择要消灭的 1 只等级不高于Lv.5的数码宝贝（代价）",
        ),
    }
    ex6_058("EX6-058") {
        LOWEST_DP_PICK: PromptRef (
            "Choose 1 of your opponent's lowest-DP Digimon to delete",
                "消滅させる、最もDPの低い相手のデジモンを1体選ぶ",
                "選擇要消滅的對方 1 隻 DP值最低的數碼寶貝",
                "选择要消灭的、DP 最低的对方数码宝贝 1 只",
        ),
    }
    ex6_059("EX6-059") {
        PLAY_GATE: PromptRef (
            "Play 1 purple card with a play cost of 10 or less from your trash without paying the cost, reducing this maximum by 1 for each card in your opponent's hand?",
                "自分のトラッシュから、紫の登場コスト10以下のカード1枚をコストを支払わずに登場させる？（相手の手札1枚ごとに、この登場コスト上限-1）",
                "從我方廢卡區中，不需耗費消耗值登場1張紫色登場消耗值10以下的卡片？（對方每有1張手牌，此登場消耗值上限-1）",
                "从我方的废弃区中，不支付费用登场1张登场费用不高于10的紫色卡牌？（对方每持有1张手牌，此登场费用上限-1）",
        ),
        PLAY_PICK: PromptRef (
            "Choose 1 purple card with a play cost of 10 or less from your trash to play without paying the cost, reducing this maximum by 1 for each card in your opponent's hand (Tamer allowed)",
                "自分のトラッシュから、コストを支払わずに登場させる紫の登場コスト10以下のカード1枚を選ぶ（相手の手札1枚ごとに、この登場コスト上限-1。テイマー可）",
                "從我方廢卡區中，選擇要不需耗費消耗值登場的1張紫色登場消耗值10以下的卡片（對方每有1張手牌，此登場消耗值上限-1；可選馴獸師）",
                "从我方的废弃区中，选择要不支付费用登场的1张登场费用不高于10的紫色卡牌（对方每持有1张手牌，此登场费用上限-1；可选驯兽师）",
        ),
    }
    ex6_060("EX6-060") {
        TRASH_HAND: PromptRef (
            "Trash up to 3 cards in your hand (suspend 1 opponent level 5 or lower Digimon per trashed card; then delete all of their suspended Digimon with the lowest play cost)",
                "自分の手札を3枚まで破棄する（破棄した1枚ごとにLv.5以下の相手のデジモン1体をレストさせ、その後、レスト状態の相手のデジモンの中で最も登場コストの低いデジモン全てを消滅させる）",
                "廢除我方手牌至多3張（每廢除1張，使對方1隻Lv.5以下的數碼寶貝休息；之後，消滅對方休息狀態的數碼寶貝中全數登場消耗值最低的數碼寶貝）",
                "丢弃我方最多3张手牌（每丢弃1张，将对方1只等级不高于Lv.5的数码宝贝转换为休息状态；此后，消灭对方处于休息状态的数码宝贝中所有登场费用最低的数码宝贝）",
        ),
        SUSPEND_PICK: PromptRef (
            "Choose your opponent's level 5 or lower Digimon to suspend (1 per card trashed by this effect)",
                "この効果で破棄したカード1枚ごとに、レストさせるLv.5以下の相手のデジモン1体を選ぶ",
                "依此效果每廢除1張卡片，選擇要使其休息的對方1隻Lv.5以下數碼寶貝",
                "依此效果每丢弃1张卡牌，选择要转换为休息状态的对方1只等级不高于Lv.5的数码宝贝",
        ),
    }
    ex6_061("EX6-061") {
        TRASH_GATE: PromptRef (
            "Trash 1 card in your hand to return the bottom 3 digivolution cards of 1 opponent Digimon to the deck bottom?",
                "自分の手札1枚を破棄して、相手のデジモン1体の進化元を下から3枚デッキの下に戻す？",
                "廢除我方 1 張手牌，將對方 1 隻數碼寶貝最下面 3 張進化元卡放回卡組下面？",
                "丢弃我方1张手牌，将对方1只数码宝贝最下方的3张进化源放回到其卡组最下方？",
        ),
        TRASH_HAND_PICK: PromptRef (
            "Choose 1 card in your hand to trash as the cost",
                "代償として破棄する自分の手札のカード1枚を選ぶ",
                "選擇要作為代價廢除的我方 1 張手牌",
                "选择要作为代价丢弃的我方1张手牌",
        ),
        RETURN_TARGET_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon — return the bottom 3 of its digivolution cards to the deck bottom",
                "進化元の下から3枚をデッキの下に戻す相手のデジモンを1体選ぶ",
                "選擇對方 1 隻數碼寶貝，將其最下面 3 張進化元卡放回卡組下面",
                "选择对方1只数码宝贝，将其最下方的3张进化源放回到其卡组最下方",
        ),
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with no digivolution cards to delete",
                "消滅させる進化元のない相手のデジモンを1体選ぶ",
                "選擇要消滅的 1 隻沒有進化元的對方數碼寶貝",
                "选择要消灭的 1 只没有进化源的对方数码宝贝",
        ),
    }
    ex6_062("EX6-062") {
        PLACE_PICK: PromptRef (
            "Place up to 2 level 6 cards from your trash as this Digimon's bottom digivolution cards",
                "このデジモンの進化元の下に置く、自分のトラッシュのLv.6のカードを2枚まで選ぶ",
                "從我方廢卡區中，選擇至多2張Lv.6卡片，放置在此數碼寶貝的進化元最下面",
                "从我方的废弃区中，选择最多2张Lv.6卡牌，置于此数码宝贝的进化源最下方",
        ),
        RETURN_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to return to the bottom of the deck for each level 6 card in this Digimon's digivolution cards",
                "このデジモンの進化元のLv.6のカード1枚ごとに、デッキの下に戻す相手のデジモンを1体選ぶ",
                "此數碼寶貝的進化元中每有1張Lv.6卡片，選擇1隻要放回卡組下面的對方數碼寶貝",
                "此数码宝贝进化源中每有1张Lv.6卡牌，选择要放回到其卡组最下方的1只对方数码宝贝",
        ),
    }
    ex6_063("EX6-063") {
        BARRIER_PICK: PromptRef (
            "Choose 1 of your yellow Digimon to gain ＜Barrier＞ until the end of your opponent's turn",
                "相手のターン終了まで≪防壁≫を得る黄の自分のデジモンを1体選ぶ",
                "選擇 1 隻我方黃色數碼寶貝，在對方回合結束前獲得《壁壘》",
                "选择 1 只我方黄色数码宝贝，在对方的回合结束前获得《屏障》",
        ),
        SUSPEND_GATE: PromptRef (
            "Suspend this Tamer to gain 1 memory?",
                "このテイマーをレストさせることで、メモリー+1？",
                "使此馴獸師休息，記憶體+1？",
                "将此驯兽师转换为休息状态，内存值+1？",
        ),
    }
    ex6_064("EX6-064") {
        SUSPEND_GATE: PromptRef (
            "Suspend this Tamer to digivolve 1 of your Digimon into a Digimon card with the Beastkin, Holy Beast or Cherub trait in your hand with the digivolution cost reduced by 2?",
                "このテイマーをレストさせることで、自分のデジモン1体を自分の手札の特徴に「獣人型」/「聖獣型」/「智天使型」を持つデジモンカードに支払う進化コスト-2で進化させる？",
                "使此馴獸師休息，讓我方 1 隻數碼寶貝耗費進化消耗值-2進化成我方手牌中擁有「獸人型」/「聖獸型」/「智天使型」特徵的數碼寶貝卡？",
                "将此驯兽师转换为休息状态，将我方1只数码宝贝以需支付的进化费用-2进化成我方手牌中拥有“兽人型”/“圣兽型”/“智天使型”特征的数码宝贝卡牌？",
        ),
        SOURCE_PICK: PromptRef (
            "Choose 1 of your Digimon to digivolve (digivolution cost reduced by 2)",
                "進化コスト-2で進化させる自分のデジモンを1体選ぶ",
                "選擇要耗費進化消耗值-2進化的我方 1 隻數碼寶貝",
                "选择要以需支付的进化费用-2进化的我方1只数码宝贝",
        ),
        TARGET_PICK: PromptRef (
            "Choose 1 Digimon card with the Beastkin, Holy Beast or Cherub trait in your hand to digivolve into",
                "進化先となる自分の手札の特徴に「獣人型」/「聖獣型」/「智天使型」を持つデジモンカード1枚を選ぶ",
                "選擇我方手牌中要進化成的 1 張擁有「獸人型」/「聖獸型」/「智天使型」特徵的數碼寶貝卡",
                "选择我方手牌中要进化成的1张拥有“兽人型”/“圣兽型”/“智天使型”特征的数码宝贝卡牌",
        ),
    }
    ex6_065("EX6-065") {
        DELAY_PICK: PromptRef (
            "Choose 1 card with the [Legend-Arms] trait from the leaving Digimon's digivolution cards to play without paying the cost",
                "離れるデジモンの進化元から、コストを支払わずに登場させる特徴に「Legend-Arms」を持つカード1枚を選ぶ",
                "從離開戰鬥區的數碼寶貝的進化元中，選擇要不需耗費消耗值登場的1張擁有「Legend-Arms」特徵的卡片",
                "从将要离开战斗区的数码宝贝的进化源中，选择要不支付费用登场的1张拥有“Legend-Arms”特征的卡牌",
        ),
        DELAY_GATE: PromptRef (
            "Trash [Mythical Arms of Salvation!] so you may play 1 card with the [Legend-Arms] trait from the leaving Digimon's digivolution cards without paying the cost?",
                "「伝承されし救滅の神装！」を破棄して、離れるデジモンの進化元から特徴に「Legend-Arms」を持つカード1枚をコストを支払わずに登場できる効果を使う？",
                "廢除「傳世救滅的神裝！」，讓你可以從離開戰鬥區的數碼寶貝的進化元中，不需耗費消耗值登場1張擁有「Legend-Arms」特徵的卡片？",
                "丢弃“被传承的救灭之神装！”，并可以从将要离开战斗区的数码宝贝的进化源中，不支付费用登场1张拥有“Legend-Arms”特征的卡牌？",
        ),
        PLACE_HOST_PICK: PromptRef (
            "Choose 1 of your Digimon to place the Digimon card with the [Legend-Arms] trait as its bottom digivolution card",
                "特徴に「Legend-Arms」を持つデジモンカードを進化元の下に置く自分のデジモンを1体選ぶ",
                "選擇我方1隻數碼寶貝，將擁有「Legend-Arms」特徵的數碼寶貝卡放置在其進化元最下面",
                "选择我方1只数码宝贝，将拥有“Legend-Arms”特征的数码宝贝卡牌置于其进化源最下方",
        ),
        PLACE_TRASH_PICK: PromptRef (
            "Choose 1 Digimon card with the [Legend-Arms] trait from your trash to place as the bottom digivolution card of 1 of your Digimon",
                "自分のデジモン1体の進化元の下に置く、自分のトラッシュの特徴に「Legend-Arms」を持つデジモンカード1枚を選ぶ",
                "從我方廢卡區中，選擇要放置在我方1隻數碼寶貝進化元最下面的1張擁有「Legend-Arms」特徵的數碼寶貝卡",
                "从我方的废弃区中，选择要置于我方1只数码宝贝进化源最下方的1张拥有“Legend-Arms”特征的数码宝贝卡牌",
        ),
        LEAVING_PICK: PromptRef (
            "Choose 1 of your Digimon leaving the battle area other than by your effects to play a card from its digivolution cards",
                "進化元からカードを登場させる、自分の効果以外でバトルエリアを離れる自分のデジモン1体を選ぶ",
                "選擇我方1隻因我方效果以外的原因離開戰鬥區的數碼寶貝，從其進化元中登場卡片",
                "选择我方1只因我方效果以外的方式将要离开战斗区的数码宝贝，从其进化源中登场卡牌",
        ),
    }
    ex6_066("EX6-066") {
        PLACE_GATE: PromptRef (
            "Place 1 Digimon card with [Aqua] or [Sea Animal] in one of its traits from your hand as 1 of your blue Digimon's bottom digivolution card, then return all opponent Digimon with the same level as the placed card to the hand?",
                "自分の手札の特徴に「水棲」を含むデジモンカード1枚を、青の自分のデジモン1体の進化元の下に置き、置いたカードと同じLv.の相手のデジモン全てを手札に戻す？",
                "將我方手牌中1張含有「水棲」特徵的數碼寶貝卡片放置在我方1隻藍色數碼寶貝的進化元最下面，將對方和放置卡片相同Lv.的數碼寶貝全數放回手牌？",
                "将我方手牌中1张特征中包含“水栖”的数码宝贝卡牌置于我方1只蓝色数码宝贝的进化源最下方，将对方所有与放置卡牌Lv.数值相同的数码宝贝放回到其手牌中？",
        ),
        PLACE_HAND_PICK: PromptRef (
            "Choose 1 Digimon card with [Aqua] or [Sea Animal] in one of its traits from your hand to place as 1 of your blue Digimon's bottom digivolution card",
                "青の自分のデジモン1体の進化元の下に置く、自分の手札の特徴に「水棲」を含むデジモンカード1枚を選ぶ",
                "選擇我方手牌中要放置在我方1隻藍色數碼寶貝進化元最下面的1張含有「水棲」特徵的數碼寶貝卡片",
                "选择我方手牌中要置于我方1只蓝色数码宝贝进化源最下方的1张特征中包含“水栖”的数码宝贝卡牌",
        ),
        PLACE_HOST_PICK: PromptRef (
            "Choose 1 of your blue Digimon to place the card under as a bottom digivolution card",
                "カードを進化元の一番下に置く自分の青のデジモンを1体選ぶ",
                "選擇要將卡片置於其進化元最下面的我方1隻藍色數碼寶貝",
                "选择要将卡片置于其进化源最下方的我方1只蓝色数码宝贝",
        ),
    }
    ex6_067("EX6-067") {
        UNSUSPEND_PICK: PromptRef (
            "Choose 1 of your Digimon with the Angel, Archangel or Three Great Angels trait to unsuspend",
                "アクティブにする、特徴に「天使型」/「大天使型」/「三大天使」を持つ自分のデジモンを1体選ぶ",
                "選擇我方 1 隻擁有「天使型」/「大天使型」/「三大天使」特徵的數碼寶貝置為活動狀態",
                "选择我方1只拥有“天使型”/“大天使型”/“三大天使”特征的数码宝贝转换为活跃状态",
        ),
    }
    ex6_068("EX6-068") {
        PLACE_PICK: PromptRef (
            "Choose 1 Digimon card with the [Angel], [Archangel] or [Three Great Angels] trait in your hand to place at the bottom of your security stack",
                "自分のセキュリティの下に置く、自分の手札の特徴に「天使型」/「大天使型」/「三大天使」を持つデジモンカード1枚を選ぶ",
                "從我方手牌中，選擇要放置在我方安全區下面的1張擁有「天使型」/「大天使型」/「三大天使」特徵的數碼寶貝卡",
                "从我方的手牌中，选择要置于我方安防区最下方的1张拥有“天使型”/“大天使型”/“三大天使”特征的数码宝贝卡牌",
        ),
        DELAY_GATE: PromptRef (
            "Play 1 Digimon card with the [Three Great Angels] trait from your security stack without paying the cost, then shuffle your security stack?",
                "自分のセキュリティから特徴に「三大天使」を持つデジモンカード1枚をコストを支払わずに登場させ、その後自分のセキュリティをシャッフルする？",
                "從我方安全區中，不需耗費消耗值登場1張擁有「三大天使」特徵的數碼寶貝卡，之後將我方安全區卡片洗牌？",
                "从我方的安防区中，不支付费用登场1张拥有“三大天使”特征的数码宝贝卡牌，此后将我方的安防卡牌进行洗牌？",
        ),
        DELAY_PICK: PromptRef (
            "Choose 1 Digimon card with the [Three Great Angels] trait from your security stack to play without paying the cost",
                "自分のセキュリティから、コストを支払わずに登場させる特徴に「三大天使」を持つデジモンカード1枚を選ぶ",
                "從我方安全區中，選擇要不需耗費消耗值登場的1張擁有「三大天使」特徵的數碼寶貝卡",
                "从我方的安防区中，选择要不支付费用登场的1张拥有“三大天使”特征的数码宝贝卡牌",
        ),
    }
    ex6_069("EX6-069") {
        MODE_FROM_TRASH: PromptRef (
            "From your trash", "トラッシュから", "從廢卡區", "从废弃区",
        ),
        MODE_FROM_HAND: PromptRef (
            "From your hand", "手札から", "從手牌", "从手牌",
        ),
        DELAY_PICK: PromptRef (
            "Choose 1 Digimon card with the [Seven Great Demon Lords] trait from the digivolution cards of your [Gate of Deadly Sins] in the breeding area to play without paying the cost",
                "育成エリアの自分の「大罪の門」の進化元から、コストを支払わずに登場させる、特徴に「七大魔王」を持つデジモンカード1枚を選ぶ",
                "從我方育成區「大罪之門」的進化元中，選擇要不需耗費消耗值登場的1張擁有「七大魔王」特徵的數碼寶貝卡片",
                "从我方养成区中“大罪之门”的进化源中，选择要不支付费用登场的1张拥有“七大魔王”特征的数码宝贝卡牌",
        ),
        DELAY_GATE: PromptRef (
            "Trash this card to activate ＜Delay＞? Then, you may play 1 Digimon card with the [Seven Great Demon Lords] trait from your breeding [Gate of Deadly Sins]'s digivolution cards without paying the cost.",
                "このカードを破棄して≪ディレイ≫を発揮する？その後、育成エリアの自分の「大罪の門」の進化元から、特徴に「七大魔王」を持つデジモンカード1枚をコストを支払わずに登場できる。",
                "廢除此卡片以發揮《延遲》？之後，可從我方育成區「大罪之門」的進化元中，不需耗費消耗值登場1張擁有「七大魔王」特徵的數碼寶貝卡片。",
                "丢弃此卡牌以发动《延迟》？此后，可以从我方养成区中“大罪之门”的进化源中，不支付费用登场1张拥有“七大魔王”特征的数码宝贝卡牌。",
        ),
        HOST_PICK: PromptRef (
            "Choose your [Gate of Deadly Sins] in the breeding area to place the card under as its bottom digivolution card",
                "カードを進化元の下に置く、育成エリアの自分の「大罪の門」を選ぶ",
                "選擇我方育成區的「大罪之門」，將卡片放置在其進化元最下面",
                "选择我方养成区中的“大罪之门”，将卡牌置于其进化源最下方",
        ),
        PLACE_TRASH_PICK: PromptRef (
            "Choose 1 Digimon card with the [Seven Great Demon Lords] trait from your trash to place as the bottom digivolution card",
                "進化元の下に置く、自分のトラッシュの特徴に「七大魔王」を持つデジモンカード1枚を選ぶ",
                "選擇我方廢卡區中1張擁有「七大魔王」特徵的數碼寶貝卡片，放置在進化元最下面",
                "选择我方废弃区中1张拥有“七大魔王”特征的数码宝贝卡牌，置于进化源最下方",
        ),
        PLACE_HAND_PICK: PromptRef (
            "Choose 1 Digimon card with the [Seven Great Demon Lords] trait from your hand to place as the bottom digivolution card",
                "進化元の下に置く、自分の手札の特徴に「七大魔王」を持つデジモンカード1枚を選ぶ",
                "選擇我方手牌中1張擁有「七大魔王」特徵的數碼寶貝卡片，放置在進化元最下面",
                "选择我方手牌中1张拥有“七大魔王”特征的数码宝贝卡牌，置于进化源最下方",
        ),
        PLACE_SOURCE_MODE: PromptRef (
            "Place the Digimon card with the [Seven Great Demon Lords] trait from your hand or your trash?",
                "特徴に「七大魔王」を持つデジモンカードを自分の手札から置く？自分のトラッシュから置く？",
                "從我方手牌還是我方廢卡區放置擁有「七大魔王」特徵的數碼寶貝卡片？",
                "从我方手牌还是我方废弃区放置拥有“七大魔王”特征的数码宝贝卡牌？",
        ),
    }
    ex6_070("EX6-070") {
        GRANT_TARGET_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to gain \"[End of Your Turn] Delete this Digimon.\" (until their turn ends)",
                "「【自分のターン終了時】このデジモンを消滅させる。」の効果を与える相手のデジモンを1体選ぶ（相手のターン終了まで）",
                "選擇 1 隻對方數碼寶貝，造成其「【我方回合結束時】消滅此數碼寶貝。」的效果（在對方回合結束前）",
                "选择 1 只对方数码宝贝，给与其“【我方的回合结束时】消灭此数码宝贝。”效果（直到对方的回合结束为止）",
        ),
        DELAY_GATE: PromptRef (
            "＜Delay＞: trash this Option to delete 1 of your opponent's unsuspended Digimon?",
                "≪ディレイ≫：このカードを破棄し、アクティブ状態の相手のデジモン1体を消滅させる？",
                "《延遲》：要廢除此卡片，消滅對方 1 隻活動狀態的數碼寶貝嗎？",
                "《延迟》：要丢弃此卡牌，消灭对方 1 只活跃状态的数码宝贝吗？",
        ),
        DELAY_DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's unsuspended Digimon to delete",
                "消滅させる、アクティブの相手のデジモンを1体選ぶ",
                "選擇要消滅的 1 隻活動狀態的對方數碼寶貝",
                "选择要消灭的 1 只活跃状态的对方数码宝贝",
        ),
        SEC_DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's unsuspended Digimon to delete",
                "消滅させる、アクティブの相手のデジモンを1体選ぶ",
                "選擇要消滅的 1 隻活動狀態的對方數碼寶貝",
                "选择要消灭的 1 只活跃状态的对方数码宝贝",
        ),
    }
    ex6_071("EX6-071") {
        OPP_TRASH_PICK: PromptRef (
            "Trash 1 card from your hand",
                "手札を1枚破棄する",
                "從你的手牌廢除 1 張卡",
                "从你的手牌丢弃 1 张卡",
        ),
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with a level at least their hand count to delete",
                "相手の手札の枚数以上のLv.の相手のデジモンを1体選んで消滅させる",
                "選擇要消滅的1隻Lv.在對方手牌張數以上的對方數碼寶貝",
                "选择要消灭的1只Lv.数值为对方手牌张数或更高的对方数码宝贝",
        ),
    }
    ex6_072("EX6-072") {
        GROUP_LV6_DIGIMON: HeadingRef (
            "1 of your level 6 Digimon",
                "Lv.6の自分のデジモン1体",
                "我方1隻Lv.6的數碼寶貝",
                "我方1只Lv.6的数码宝贝",
        ),
        GROUP_HAND_CARD: HeadingRef (
            "1 card in the hand",
                "手札のカード1枚",
                "1張手牌中的卡片",
                "手牌中的1张卡牌",
        ),
        DNA_GATE: PromptRef (
            "DNA digivolve 1 of your level 6 Digimon and 1 hand card into a level 7 Digimon card in your hand?",
                "Lv.6の自分のデジモン1体と手札のカード1枚を、手札のLv.7のデジモンカードにジョグレス進化させる？",
                "將我方 1 隻 Lv.6 數碼寶貝與 1 張手牌 合體進化成手牌中的 Lv.7 數碼寶貝卡片？",
                "将我方 1 只 Lv.6 数码宝贝与 1 张手牌 合步进化成手牌中的 Lv.7 数码宝贝卡牌？",
        ),
        DNA_SET_PROMPT: PromptRef (
            "Choose the level 7 Digimon card in your hand to DNA digivolve into, 1 of your level 6 Digimon, and 1 card in your hand as its materials",
                "ジョグレス進化先となる手札のLv.7のデジモンカードと、素材にするLv.6の自分のデジモン1体と手札のカード1枚を選ぶ",
                "選擇要合體進化成的我方手牌中Lv.7數碼寶貝卡片，以及作為素材的 1 隻我方 Lv.6 數碼寶貝與 1 張手牌",
                "选择要合步进化成的我方手牌中Lv.7数码宝贝卡牌，以及作为素材的 1 只我方 Lv.6 数码宝贝与 1 张手牌",
        ),
        SEC_RETURN_PICK: PromptRef (
            "Choose 1 level 6 or higher Digimon card from your trash to return to your hand",
                "自分のトラッシュから、手札に戻すLv.6以上のデジモンカード1枚を選ぶ",
                "選擇我方廢卡區中要放回手牌的1張Lv.6以上數碼寶貝卡片",
                "选择我方废弃区中要放回到手牌中的1张Lv.6或更高等级的数码宝贝卡牌",
        ),
    }
    ex6_073("EX6-073") {
        PLACE_PICK: PromptRef (
            "Choose up to 7 cards with the Seven Great Demon Lords trait and different names in your trash to place as this Digimon's bottom digivolution cards",
                "このデジモンの進化元の下に置く、自分のトラッシュの特徴に「七大魔王」を持ち名称の異なるカード7枚までを選ぶ",
                "選擇我方廢卡區中要放置在此數碼寶貝進化元下面的至多 7 張擁有「七大魔王」特徵且名稱不同的卡片",
                "选择我方废弃区中要置于此数码宝贝进化源最下方的最多7张拥有“七大魔王”特征且名称不同的卡牌",
        ),
        DELETE_PICK_4PLUS: PromptRef (
            "Choose 1 of your opponent's Digimon or Tamers to delete (4 or more placed)",
                "消滅させる相手のデジモン/テイマー1体を選ぶ（4枚以上置いた）",
                "選擇要消滅的 1 隻對方數碼寶貝或馴獸師（已置 4 張以上）",
                "选择要消灭的1只对方数码宝贝或驯兽师（已放置4张或更多）",
        ),
        RETURN_GATE: PromptRef (
            "Return 7 cards with the Seven Great Demon Lords trait and different names from this Digimon's digivolution cards to the bottom of the deck to delete 7 of your opponent's Digimon or Tamers?",
                "このデジモンの進化元から、特徴に「七大魔王」を持ち名称の異なるカード7枚をデッキの下に戻し、相手のデジモン/テイマー7体を消滅させる？",
                "從此數碼寶貝進化元中將 7 張擁有「七大魔王」特徵且名稱不同的卡片放回卡組下面，消滅對方 7 隻數碼寶貝或馴獸師？",
                "从此数码宝贝进化源中将7张拥有“七大魔王”特征且名称不同的卡牌放回到卡组最下方，消灭对方7只数码宝贝或驯兽师？",
        ),
        DELETE_PICK_SEVEN: PromptRef (
            "Choose 7 of your opponent's Digimon or Tamers to delete",
                "消滅させる相手のデジモン/テイマー7体を選ぶ",
                "選擇要消滅的對方 7 隻數碼寶貝或馴獸師",
                "选择要消灭的对方7只数码宝贝或驯兽师",
        ),
    }
    ex6_074("EX6-074") {
        SUSPEND_GATE: PromptRef (
            "Suspend this Tamer to gain 1 memory, then you may digivolve 1 of your Digimon into [Angewomon] or [LadyDevimon] in your trash with the digivolution cost reduced by 1?",
                "このテイマーをレストさせることで、メモリー+1し、その後、自分のデジモン1体を自分のトラッシュの「エンジェウーモン」/「レディーデビモン」に支払う進化コスト-1で進化できる効果を使う？",
                "使此馴獸師休息，記憶體+1，之後可讓我方1隻數碼寶貝以進化消耗值-1進化成我方廢卡區中的「天女獸」/「女惡魔獸」？",
                "将此驯兽师转换为休息状态，内存值+1，此后可以将我方1只数码宝贝以需支付的进化费用-1进化成我方废弃区中的“天女兽”/“女恶魔兽”？",
        ),
        SOURCE_PICK: PromptRef (
            "Choose 1 of your Digimon to digivolve into [Angewomon] or [LadyDevimon] in your trash with the digivolution cost reduced by 1",
                "トラッシュの「エンジェウーモン」/「レディーデビモン」に進化コスト-1で進化させる自分のデジモンを1体選ぶ",
                "選擇我方1隻數碼寶貝，以進化消耗值-1進化成我方廢卡區中的「天女獸」/「女惡魔獸」",
                "选择我方1只数码宝贝，以需支付的进化费用-1进化成我方废弃区中的“天女兽”/“女恶魔兽”",
        ),
        TARGET_PICK: PromptRef (
            "Choose the [Angewomon] or [LadyDevimon] in your trash to digivolve into",
                "進化先となるトラッシュの「エンジェウーモン」/「レディーデビモン」を選ぶ",
                "選擇要進化成的廢卡區「天女獸」/「女惡魔獸」",
                "选择要进化成的废弃区“天女兽”/“女恶魔兽”",
        ),
        DNA_GATE: PromptRef (
            "Have 2 of your Digimon DNA digivolve into a Digimon card in your hand?",
                "自分のデジモン2体で手札のデジモンカードにジョグレス進化させる？",
                "讓我方2隻數碼寶貝合體進化成手牌中的數碼寶貝卡？",
                "让我方的2只数码宝贝合步进化成手牌中的数码宝贝卡牌？",
        ),
        DNA_SET_PROMPT: PromptRef (
            "Choose the Digimon card in your hand to DNA digivolve into and 2 of your Digimon as its sources",
                "ジョグレス進化先となる手札のデジモンカードと、素材にする自分のデジモン2体を選ぶ",
                "選擇要 合體進化成的手牌數碼寶貝卡，以及作為素材的 2 隻你的數碼寶貝",
                "选择要 合步进化成的手牌数码宝贝卡牌，以及作为素材的 2 只你的数码宝贝",
        ),
    }
    ex7_006("EX7-006") {
        TRASH_DIGIVOLVE_GATE: PromptRef (
            "If you have 4 or fewer cards in your hand, digivolve this Digimon into a Digimon card with the [Dark Dragon] or [Evil Dragon] trait in your trash?",
                "自分の手札が4枚以下なら、このデジモンを自分のトラッシュの特徴に「魔竜型」/「邪竜型」を持つデジモンカードに進化させる？",
                "若我方手牌在4張卡片以下，使此數碼寶貝進化成我方廢卡區中擁有「魔龍型」/「邪龍型」特徵的數碼寶貝卡？",
                "若我方持有的手牌不多于4张，将此数码宝贝进化成我方废弃区中拥有“魔龙型”/“邪龙型”特征的数码宝贝卡牌？",
        ),
        TRASH_DIGIVOLVE_PICK: PromptRef (
            "Choose the [Dark Dragon]/[Evil Dragon] trait Digimon card in your trash to digivolve into",
                "進化先となる、自分のトラッシュの特徴に「魔竜型」/「邪竜型」を持つデジモンカードを1枚選ぶ",
                "選擇要進化成的、廢卡區的「魔龍型」/「邪龍型」特徵數碼寶貝卡",
                "选择要进化成的、废弃区的“魔龙型”/“邪龙型”特征数码宝贝卡牌",
        ),
    }
    ex7_007("EX7-007") {
        GROUP_DRAGON_TRAIT: HeadingRef (
            "card with the [Rock Dragon], [Earth Dragon], [Machine Dragon] or [Sky Dragon] trait",
                "特徴に「岩竜型」/「地竜型」/「機竜型」/「天竜型」を持つカード",
                "擁有「岩龍型」/「地龍型」/「機龍型」/「天龍型」特徵的卡片",
                "拥有“岩龙型”/“地龙型”/“机龙型”/“天龙型”特征的卡牌",
        ),
        GROUP_HINA_KURIHARA: HeadingRef (
            "[Hina Kurihara]",
                "「栗原ヒナ」",
                "「栗原陽菜」",
                "“栗原阳菜”",
        ),
        REVEAL_ADD: PromptRef (
            "Add 1 card with the [Rock Dragon], [Earth Dragon], [Machine Dragon] or [Sky Dragon] trait and 1 [Hina Kurihara] among the revealed cards to your hand",
                "オープンしたカードから、特徴に「岩竜型」か「地竜型」か「機竜型」か「天竜型」を持つカード1枚と「栗原ヒナ」1枚を手札に加える",
                "從翻開的卡片中，將1張擁有「岩龍型」或「地龍型」或「機龍型」或「天龍型」特徵的卡片與1張「栗原陽菜」加入手牌",
                "从翻开的卡牌中，将1张拥有“岩龙型”或“地龙型”或“机龙型”或“天龙型”特征的卡牌与1张“栗原阳菜”加入手牌",
        ),
    }
    ex7_008("EX7-008") {
        GROUP_OPTION_USE_COST_6: HeadingRef (
            "Option card with a use cost of 6",
                "使用コスト6のオプションカード",
                "消耗值6的行動卡",
                "费用为6的选项卡牌",
        ),
        GROUP_THREE_MUSKETEERS_IN_TEXT: HeadingRef (
            "card with [Three Musketeers] in its text",
                "「三銃士」の記述があるカード",
                "有記載「三槍手」的卡片",
                "记述有“三枪手”的卡牌",
        ),
        REVEAL_ADD: PromptRef (
            "Add 1 card with [Three Musketeers] in its text and 1 Option card with a use cost of 6 among the revealed cards to your hand",
                "オープンしたカードから、「三銃士」の記述があるカード1枚と使用コスト6のオプションカード1枚を手札に加える",
                "從翻開的卡片中，選擇 1 張有記載「三槍手」的卡片與 1 張消耗值 6 的行動卡加入手牌",
                "从翻开的卡牌中，选择1张记述有“三枪手”的卡牌与1张费用为6的选项卡牌加入手牌",
        ),
    }
    ex7_009("EX7-009") {
        RETURN_TRASH: PromptRef (
            "Choose 1 card with the [Machine Dragon] or [Sky Dragon] trait or 1 [Hina Kurihara] in your trash to return to your hand",
                "自分のトラッシュから手札に戻す、特徴に「機竜型」/「天竜型」を持つカードか「栗原ヒナ」1枚を選ぶ",
                "從我方廢卡區中，選擇要放回手牌的1張擁有「機龍型」/「天龍型」特徵的卡片或「栗原陽菜」",
                "从我方的废弃区中，选择要放回到手牌中的1张拥有“机龙型”/“天龙型”特征的卡牌或1张“栗原阳菜”",
        ),
        PLAY_HINA_GATE: PromptRef (
            "If you have 1 or fewer Tamers, play 1 [Hina Kurihara] from your hand without paying the cost?",
                "自分のテイマーが1体以下なら、自分の手札から「栗原ヒナ」1枚をコストを支払わずに登場させる？",
                "若我方馴獸師在1隻以下，從我方手牌中，不需耗費消耗值登場1張「栗原陽菜」？",
                "若我方场上存在的驯兽师不多于1张，从我方的手牌中，不支付费用登场1张“栗原阳菜”？",
        ),
    }
    ex7_010("EX7-010") {
        TRASH_GATE: PromptRef (
            "Trash 1 Option card from a Digimon's digivolution cards?",
                "デジモンの進化元からオプションカード1枚を破棄する？",
                "從某隻數碼寶貝的進化元中廢除 1 張行動卡？",
                "从某只数码宝贝的进化源中丢弃 1 张选项卡牌？",
        ),
        TRASH_PICK: PromptRef (
            "Choose the Option card to trash from a Digimon's digivolution cards",
                "破棄する、デジモンの進化元のオプションカードを1枚選ぶ",
                "選擇要廢除的、數碼寶貝進化元中的行動卡 1 張",
                "选择要丢弃的、数码宝贝进化源中的选项卡牌 1 张",
        ),
    }
    ex7_011("EX7-011") {
        PLACE_GATE: PromptRef (
            "Place 1 Option card with the Three Musketeers trait from your hand or trash as this Digimon's bottom digivolution card to delete 1 opponent Digimon with 6000 DP or less?",
                "自分の手札かトラッシュの特徴に「三銃士」を持つオプションカード1枚をこのデジモンの進化元の下に置き、DP6000以下の相手のデジモン1体を消滅させる？",
                "將我方手牌或廢卡區中 1 張擁有「三槍手」特徵的行動卡放置在此數碼寶貝的進化元最下面，消滅對方 1 隻 DP值6000以下的數碼寶貝？",
                "将我方手牌或废弃区中1张拥有“三枪手”特征的选项卡牌置于此数码宝贝的进化源最下方，消灭对方1只DP不高于6000的数码宝贝？",
        ),
        PLACE_PICK: PromptRef (
            "Choose 1 Option card with the Three Musketeers trait from your hand or trash to place as this Digimon's bottom digivolution card as the cost",
                "代償としてこのデジモンの進化元の下に置く、自分の手札かトラッシュの特徴に「三銃士」を持つオプションカード1枚を選ぶ",
                "選擇我方手牌或廢卡區中，要作為代價放置在此數碼寶貝進化元最下面的 1 張擁有「三槍手」特徵的行動卡",
                "选择我方手牌或废弃区中，要作为代价置于此数码宝贝进化源最下方的1张拥有“三枪手”特征的选项卡牌",
        ),
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with 6000 DP or less to delete",
                "消滅させるDP6000以下の相手のデジモンを1体選ぶ",
                "選擇要消滅的對方 1 隻 DP值6000以下的數碼寶貝",
                "选择要消灭的对方1只DP不高于6000的数码宝贝",
        ),
    }
    ex7_012("EX7-012") {
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with 6000 DP or less to delete",
                "消滅させるDP6000以下の相手のデジモンを1体選ぶ",
                "選擇要消滅的1隻DP值6000以下的對方數碼寶貝",
                "选择要消灭的1只DP不高于6000的对方数码宝贝",
        ),
    }
    ex7_013("EX7-013") {
        USE_OPT_PICK: PromptRef (
            "Choose 1 Option card with the [Three Musketeers] trait from your hand to use without paying the cost",
                "自分の手札から、コストを支払わずに使用する、特徴に「三銃士」を持つオプションカード1枚を選ぶ",
                "選擇我方手牌中要不需耗費消耗值使用的1張擁有「三槍手」特徵的行動卡",
                "选择我方手牌中要不支付费用使用的1张拥有“三枪手”特征的选项卡牌",
        ),
        TRASH_GATE: PromptRef (
            "Trash 1 Option card from this Digimon's digivolution cards so 1 of your Digimon with the [Three Musketeers] trait gains ＜Security A. +1＞ for the turn and attacks?",
                "このデジモンの進化元からオプションカード1枚を破棄して、ターン終了まで特徴に「三銃士」を持つ自分のデジモン1体に≪Sアタック+1≫を与え、そのデジモンでアタックする？",
                "廢除此數碼寶貝進化元中1張行動卡，使我方1隻擁有「三槍手」特徵的數碼寶貝這個回合獲得《S攻擊+1》並攻擊？",
                "丢弃此数码宝贝进化源中1张选项卡牌，使我方1只拥有“三枪手”特征的数码宝贝本回合获得《安防攻击+1》效果并攻击？",
        ),
        TRASH_COST_PICK: PromptRef (
            "Choose the Option card to trash from this Digimon's digivolution cards (cost)",
                "破棄する、このデジモンの進化元のオプションカードを1枚選ぶ（コスト）",
                "選擇要廢除的、此數碼寶貝進化元中的行動卡 1 張（代價）",
                "选择要丢弃的、此数码宝贝进化源中的选项卡牌 1 张（代价）",
        ),
        ATTACKER_PICK: PromptRef (
            "Choose 1 of your Digimon with the [Three Musketeers] trait to gain ＜Security A. +1＞ for the turn and attack",
                "ターン終了まで≪Sアタック+1≫を得てアタックする、特徴に「三銃士」を持つ自分のデジモン1体を選ぶ",
                "選擇我方1隻擁有「三槍手」特徵的數碼寶貝，這個回合獲得《S攻擊+1》並攻擊",
                "选择我方1只拥有“三枪手”特征的数码宝贝，本回合获得《安防攻击+1》效果并攻击",
        ),
    }
    ex7_014("EX7-014") {
        LOWEST_DELETE: PromptRef (
            "Choose 1 of your opponent's Digimon with the lowest DP to delete",
                "消滅させるDPが最も低い相手のデジモンを1体選ぶ",
                "選擇要消滅的對方 1 隻 DP值最低的數碼寶貝",
                "选择要消灭的 DP 最低的 1 只对方数码宝贝",
        ),
        LEAVE_PLAY_GATE: PromptRef (
            "Play 1 Digimon card with the Machine Dragon or Sky Dragon trait from your hand without paying the cost?",
                "自分の手札から特徴に「機竜型」/「天竜型」を持つデジモンカード1枚をコストを支払わず登場させる？",
                "從我方手牌不需耗費消耗值登場 1 張擁有「機龍型」/「天龍型」特徵的數碼寶貝卡？",
                "从我方手牌不支付费用登场1张拥有“机龙型”/“天龙型”特征的数码宝贝卡牌？",
        ),
    }
    ex7_016("EX7-016") {
        GROUP_NAME_MATCH: HeadingRef (
            "card with [Paledramon] or [Hexeblaumon] in its name",
                "名称に「ペイルドラモン」/「ヘクセブラウモン」を含むカード",
                "名稱包含「蒼龍獸」/「魔導碧晶獸」的卡片",
                "名称中包含“苍龙兽”/“冰空领主兽”的卡牌",
        ),
        GROUP_ICE_SNOW_TRAIT: HeadingRef (
            "card with the [Ice-Snow] trait",
                "特徴に「氷雪型」を持つカード",
                "擁有「冰雪型」特徵的卡片",
                "拥有“冰雪型”特征的卡牌",
        ),
        REVEAL_ADD: PromptRef (
            "Add 1 card with [Paledramon] or [Hexeblaumon] in its name and 1 card with the [Ice-Snow] trait among the revealed cards to your hand",
                "オープンしたカードから、名称に「ペイルドラモン」か「ヘクセブラウモン」を含むカード1枚と特徴に「氷雪型」を持つカード1枚を手札に加える",
                "從翻開的卡片中，將1張名稱包含「蒼龍獸」或「魔導碧晶獸」的卡片與1張擁有「冰雪型」特徵的卡片加入手牌",
                "从翻开的卡牌中，将1张名称中包含“苍龙兽”或“冰空领主兽”的卡牌与1张拥有“冰雪型”特征的卡牌加入手牌",
        ),
        TRASH_TOP_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to trash its top digivolution card",
                "1番上の進化元カードを破棄する、相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝，廢除其進化元最上面的1張卡片",
                "选择 1 只对方数码宝贝，丢弃其进化源最上方的1张卡牌",
        ),
    }
    ex7_017("EX7-017") {
        TRASH_TOP_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to trash its top digivolution card",
                "進化元を上から1枚破棄する相手のデジモンを1体選ぶ",
                "選擇對方 1 隻數碼寶貝，從最上面廢除其進化元卡 1 張",
                "选择对方1只数码宝贝，丢弃其最上方的1张进化源",
        ),
    }
    ex7_019("EX7-019") {
        UNSUSPEND_PICK: PromptRef (
            "Choose 1 of your Digimon to unsuspend",
                "アクティブにする自分のデジモンを1体選ぶ",
                "選擇要置為活動狀態的 1 隻我方數碼寶貝",
                "选择要转换为活跃状态的 1 只我方数码宝贝",
        ),
        TRASH_TOP_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to trash its top digivolution card",
                "1番上の進化元カードを破棄する、相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝，廢除其進化元最上面的1張卡片",
                "选择 1 只对方数码宝贝，丢弃其进化源最上方的1张卡牌",
        ),
    }
    ex7_020("EX7-020") {
        TRASH_BOTTOM_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to trash its bottom 2 digivolution cards",
                "進化元を下から2枚破棄する相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝，廢除其最下面 2 張進化元卡",
                "选择 1 只对方数码宝贝，丢弃其最下方 2 张进化源卡",
        ),
        TRASH_TOP_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to trash its top digivolution card",
                "進化元を上から1枚破棄する相手のデジモンを1体選ぶ",
                "選擇對方 1 隻數碼寶貝，從最上面廢除其進化元卡 1 張",
                "选择对方1只数码宝贝，丢弃其最上方的1张进化源",
        ),
    }
    ex7_021("EX7-021") {
        TRASH2: PromptRef (
            "Choose 2 digivolution cards under your opponent's Digimon to trash",
                "破棄する相手のデジモンの進化元を2枚選ぶ",
                "選擇要廢除的2張對方數碼寶貝進化元卡",
                "选择要丢弃的对方数码宝贝的2张进化源",
        ),
    }
    ex7_022("EX7-022") {
        NO_SUSPEND_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon or Tamers — it can't suspend until the end of their turn",
                "相手のターン終了まで、レストできなくなる相手のデジモンかテイマーを1体選ぶ",
                "選擇 1 隻對方數碼寶貝或馴獸師，在對方回合結束前，其無法休息",
                "选择 1 只对方数码宝贝或驯兽师，直到对方的回合结束前，其无法转换为休息状态",
        ),
    }
    ex7_023("EX7-023") {
        TRASH4: PromptRef (
            "Choose 4 digivolution cards under your opponent's Digimon to trash",
                "破棄する相手のデジモンの進化元を4枚選ぶ",
                "選擇要廢除的 4 張對方數碼寶貝的進化元卡",
                "选择要丢弃的对方数码宝贝的4张进化源",
        ),
        RETURN_TAMER: PromptRef (
            "Choose 1 of your opponent's Tamers to return to the bottom of the deck",
                "デッキの下に戻す相手のテイマー1体を選ぶ",
                "選擇要放回卡組下面的對方 1 隻馴獸師",
                "选择要放回到其卡组最下方的对方1张驯兽师",
        ),
    }
    ex7_025("EX7-025") {
        PLAY_ARISA_GATE: PromptRef (
            "Play 1 [Arisa Kinosaki] from your hand without paying the cost?",
                "自分の手札から「城之崎有紗」1枚をコストを支払わずに登場させる？",
                "從我方手牌不需耗費消耗值登場1張「城之崎有紗」？",
                "从我方手牌不支付费用登场1张“城之崎有纱”？",
        ),
    }
    ex7_026("EX7-026") {
        DEBUFF: PromptRef (
            "Choose 1 of your opponent's Digimon to get -3000 DP for the turn",
                "このターンの間DP-3000する相手のデジモンを1体選ぶ",
                "選擇對方 1 隻數碼寶貝在這個回合 DP值-3000",
                "选择对方1只数码宝贝在本回合DP-3000",
        ),
    }
    ex7_027("EX7-027") {
        PLAY_PUPPET_GATE: PromptRef (
            "Play 1 level 3 Digimon card with the [Puppet] trait from your hand without paying the cost?",
                "自分の手札から、特徴に「パペット型」を持つLv.3のデジモンカード1枚をコストを支払わずに登場させる？",
                "從我方手牌中，不需耗費消耗值登場1張擁有「玩偶型」特徵的Lv.3數碼寶貝卡？",
                "从我方的手牌中，不支付费用登场1张拥有“玩偶型”特征的Lv.3数码宝贝卡牌？",
        ),
        LEAVE_GATE: PromptRef (
            "Delete 1 of your Tokens or other Digimon with the [Puppet] trait to prevent this Digimon from leaving the battle area other than by your effects?",
                "自分のトークンか特徴に「パペット型」を持つ他の自分のデジモン1体を消滅させることで、このデジモンが自分の効果以外でバトルエリアを離れるのを防ぐ？",
                "消滅我方1隻指示物或我方1隻其他擁有「玩偶型」特徵的數碼寶貝，使此數碼寶貝不會因我方效果以外的原因離開戰鬥區？",
                "消灭我方的1张替代卡或我方另1只拥有“玩偶型”特征的数码宝贝，使此数码宝贝不会因我方效果以外的方式离开战斗区？",
        ),
        LEAVE_PICK: PromptRef (
            "Choose 1 of your Tokens or other Digimon with the [Puppet] trait to delete",
                "消滅させる、自分のトークンか特徴に「パペット型」を持つ他の自分のデジモンを1体選ぶ",
                "選擇要消滅的我方1隻指示物或我方1隻其他擁有「玩偶型」特徵的數碼寶貝",
                "选择要消灭的我方1张替代卡或我方另1只拥有“玩偶型”特征的数码宝贝",
        ),
    }
    ex7_028("EX7-028") {
        PLAY_GATE: PromptRef (
            "Play 1 Digimon card with a play cost of 4 or less that is yellow or has the [NSp] trait from your hand without paying the cost?",
                "自分の手札から、特徴に「NSp」を持つか黄の登場コスト4以下のデジモンカード1枚をコストを支払わずに登場させる？",
                "從我方手牌不需耗費消耗值登場1張登場消耗值4以下、擁有「NSp」特徵或黃色的數碼寶貝卡片？",
                "从我方手牌不支付费用登场1张登场费用不高于4且为黄色或拥有“NSp”特征的数码宝贝卡牌？",
        ),
        DEBUFF: PromptRef (
            "Choose 1 of your opponent's Digimon to get -4000 DP for the turn",
                "このターンの間DP-4000する相手のデジモンを1体選ぶ",
                "選擇對方1隻數碼寶貝，這個回合DP值-4000",
                "选择对方1只数码宝贝，本回合DP-4000",
        ),
    }
    ex7_029("EX7-029") {
        SUSPENDED_DEBUFF: PromptRef (
            "Choose 2 of your opponent's SUSPENDED Digimon to get -8000 DP until the end of your turn",
                "自分のターン終了までDP-8000する、レスト状態の相手のデジモン2体を選ぶ",
                "選擇對方 2 隻休息狀態的數碼寶貝，在我方回合結束前 DP值-8000",
                "选择对方2只休息状态的数码宝贝，直到我方的回合结束为止DP-8000",
        ),
        SUSPEND_TARGET: PromptRef (
            "Choose 1 of your opponent's Digimon to suspend",
                "レストさせる相手のデジモンを1体選ぶ",
                "選擇要使其休息的 1 隻對方數碼寶貝",
                "选择要转换为休息状态的 1 只对方数码宝贝",
        ),
    }
    ex7_030("EX7-030") {
        PLAY_FAMILIAR_GATE: PromptRef (
            "Play 1 [Familiar] Token?",
                "[使い魔]トークンを1体登場させる？",
                "登場 1 隻「使役魔」指示物？",
                "登场 1 只“使魔”替代卡？",
        ),
        DEBUFF: PromptRef (
            "Choose 1 of your opponent's Digimon to get -6000 DP for the turn",
                "ターン終了までDP-6000する相手のデジモンを1体選ぶ",
                "選擇1隻對方數碼寶貝，在回合結束前，DP值-6000",
                "选择1只对方的数码宝贝，直到回合结束为止，DP-6000",
        ),
    }
    ex7_032("EX7-032") {
        PLAY_SHOTO_GATE: PromptRef (
            "Play 1 [Shoto Kazama] from your hand without paying the cost?",
                "自分の手札の「風真照人」1枚をコストを支払わず登場させる？",
                "從我方手牌不需耗費消耗值登場 1 張「風真照人」？",
                "从我方手牌不支付费用登场1张“风真照人”？",
        ),
    }
