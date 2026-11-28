    bt24_075("BT24-075") {
        COST_GATE: PromptRef (
            "Trash 1 card in your hand to delete 1 each of your opponent's level 3 and level 4 Digimon?",
                "自分の手札1枚を破棄し、Lv.3とLv.4の相手のデジモン1体ずつを消滅させる？",
                "廢除我方手牌1張，消滅對方Lv.3和Lv.4的數碼寶貝各1隻？",
                "丢弃我方的1张手牌，消灭对方的1只Lv.3数码宝贝和1只Lv.4数码宝贝？",
        ),
        COST_PICK: PromptRef (
            "Choose 1 card in your hand to trash",
                "破棄する手札を1枚選ぶ",
                "選擇要廢除的我方手牌1張",
                "选择要丢弃的我方的1张手牌",
        ),
        DELETE_LV3_PICK: PromptRef (
            "Choose 1 of your opponent's level 3 Digimon to delete",
                "消滅させるLv.3の相手のデジモンを1体選ぶ",
                "選擇 1 隻要消滅的對方 Lv.3 數碼寶貝",
                "选择 1 只要消灭的对方 Lv.3 数码宝贝",
        ),
        DELETE_LV4_PICK: PromptRef (
            "Choose 1 of your opponent's level 4 Digimon to delete",
                "消滅させるLv.4の相手のデジモンを1体選ぶ",
                "選擇 1 隻要消滅的對方 Lv.4 數碼寶貝",
                "选择 1 只要消灭的对方 Lv.4 数码宝贝",
        ),
    }
    bt24_076("BT24-076") {
        TRASH_MAIN_DELETE: PromptRef (
            "Choose 1 of your opponent's level 4 or lower Digimon to delete",
                "消滅させるLv.4以下の相手のデジモンを1体選ぶ",
                "選擇要消滅的 1 隻Lv.4 以下的對方數碼寶貝",
                "选择要消灭的 1 只等级不高于Lv.4的对方数码宝贝",
        ),
        ON_DELETION_GATE: PromptRef (
            "Play 1 level 4 or lower Digimon card with the [Dark Dragon] or [Evil Dragon] trait from your trash without paying the cost?",
                "トラッシュから、特徴に「魔竜型」/「邪竜型」を持つLv.4以下のデジモンカード1枚をコストを支払わずに登場させる？",
                "從廢卡區不需耗費消耗值登場1張擁有「魔龍型」或「邪龍型」特徵Lv.4以下的數碼寶貝卡？",
                "从废弃区不支付费用登场1张拥有“魔龙型”或“邪龙型”特征且等级不高于Lv.4的数码宝贝卡牌？",
        ),
    }
    bt24_077("BT24-077") {
        LINK_GATE: PromptRef (
            "Link 1 level 4 or lower Digimon card from your trash or this Digimon's digivolution cards to 1 of your Digimon without paying the cost?",
                "自分のトラッシュかこのデジモンの進化元から、Lv.4以下のデジモンカード1枚を自分のデジモン1体にコストを支払わずリンクする？",
                "從我方廢卡區中或此數碼寶貝的進化元中，不需耗費消耗值將 1 張 Lv.4 以下的數碼寶貝卡與我方 1 隻數碼寶貝連線？",
                "从我方废弃区中或此数码宝贝的进化源中，不支付费用将 1 张等级不高于Lv.4的数码宝贝卡牌与我方 1 只数码宝贝链接？",
        ),
        LINK_CARD_PICK: PromptRef (
            "Choose 1 level 4 or lower Digimon card from your trash or this Digimon's digivolution cards to link",
                "自分のトラッシュかこのデジモンの進化元から、リンクするLv.4以下のデジモンカード1枚を選ぶ",
                "從我方廢卡區中或此數碼寶貝的進化元中，選擇要連線的 1 張 Lv.4 以下數碼寶貝卡",
                "从我方废弃区中或此数码宝贝的进化源中，选择要链接的 1 张等级不高于Lv.4的数码宝贝卡牌",
        ),
        LINK_HOST_PICK: PromptRef (
            "Choose which of your Digimon to link it to",
                "リンク先の自分のデジモンを1体選ぶ",
                "選擇要連線到的 1 隻我方數碼寶貝",
                "选择要链接到的 1 只我方数码宝贝",
        ),
        PLAY_GATE: PromptRef (
            "Play 1 level 4 or lower [Appmon] trait Digimon card from your trash without paying the cost?",
                "自分のトラッシュから、特徴に「アプモン」を持つLv.4以下のデジモンカード1枚をコストを支払わずに登場させる？",
                "從我方廢卡區中，不需耗費消耗值登場 1 張擁有「APP獸」特徵 Lv.4 以下的數碼寶貝卡？",
                "从我方废弃区中，不支付费用登场 1 张拥有“应用兽”特征且等级不高于Lv.4的数码宝贝卡牌？",
        ),
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's lowest-DP Digimon to delete",
                "消滅させる最もDPの低い相手のデジモンを1体選ぶ",
                "選擇要消滅的對方 1 隻 DP值最低的數碼寶貝",
                "选择 1 只要消灭的 DP 最低的对方数码宝贝",
        ),
    }
    bt24_078("BT24-078") {
        DIGIVOLVE_GATE: PromptRef (
            "If your opponent has 10 or more cards in their trash, digivolve that attacking [Creepymon] into this card in your trash without paying the cost to trash your opponent's top security card?",
                "相手のトラッシュが10枚以上なら、アタックしたその「デーモン」をトラッシュのこのカードにコストを支払わずに進化させ、相手のセキュリティを上から1枚破棄する？",
                "若對方廢卡區的卡片有10張以上，使該攻擊的「究極魔獸」不需耗費消耗值進化成我方廢卡區的這張卡片，並從對方安全區最上面廢除1張卡片？",
                "若对方的废弃区中有10张或更多卡牌，将该进行攻击的“究极魔兽”不支付费用进化成我方废弃区中的此卡牌，并丢弃对方安防区最上方的1张卡牌？",
        ),
        PLAY_TRASH: PromptRef (
            "Play cards with the [Evil] or [Fallen Angel] trait from your trash without paying the cost, with total play cost up to 4 plus 4 for every 10 cards in your opponent's trash",
                "自分のトラッシュから、特徴に「小悪魔型」/「堕天使型」を持つカードを登場コスト合計4まで、コストを支払わずに登場させる（相手のトラッシュ10枚ごとに、上限+4）",
                "從我方廢卡區中將擁有「小惡魔型」/「墮天使型」特徵、登場消耗值合計在4以內的卡片不需耗費消耗值登場（對方的廢卡區每有10張卡片，此上限+4）",
                "从我方的废弃区中不支付费用登场拥有“小恶魔型”/“堕天使型”特征且登场费用合计最多为4的卡牌（对方的废弃区中每有10张卡牌，此上限+4）",
        ),
    }
    bt24_079("BT24-079") {
        PLAY_PICK: PromptRef (
            "Choose the Digimon card to play without paying the cost",
                "コストを支払わず登場させるデジモンカードを選ぶ",
                "選擇要不需耗費消耗值登場的數碼寶貝卡",
                "选择要不支付费用登场的数码宝贝卡牌",
        ),
        LINK_CARD_PICK: PromptRef (
            "Choose the Digimon card with the [Appmon] trait to link",
                "リンクする特徴に「アプモン」を持つデジモンカードを選ぶ",
                "選擇要連線的擁有「APP獸」特徵的數碼寶貝卡",
                "选择要链接的拥有“应用兽”特征的数码宝贝卡牌",
        ),
        LINK_HOST_PICK: PromptRef (
            "Choose which of your Digimon to link it to",
                "リンク先の自分のデジモンを1体選ぶ",
                "選擇要連線到的 1 隻我方數碼寶貝",
                "选择要链接到的 1 只我方数码宝贝",
        ),
        ACTIVATE_GATE: PromptRef (
            "Activate 1 of this Digimon's [When Digivolving] effects?",
                "このデジモンの【進化時】効果1つを発揮する？",
                "發揮此數碼寶貝的 1 項【進化時】效果？",
                "发动此数码宝贝的 1 个【进化时】效果？",
        ),
    }
    bt24_080("BT24-080") {
        DIGIVOLVE_GATE: PromptRef (
            "Digivolve 1 of your [Dark Dragon]/[Evil Dragon] Digimon into this card in your trash without paying the cost?",
                "トラッシュから、特徴に「魔竜型」/「邪竜型」を持つ自分のデジモン1体をこのカード（メギドラモン）にコストを支払わずに進化させる？",
                "讓我方 1 隻擁有「魔龍型」/「邪龍型」特徵的數碼寶貝不需耗費消耗值進化成廢卡區中的這張卡片？",
                "不支付费用，让 1 只拥有「魔龙型」/「邪龙型」特征的我方数码宝贝进化成废弃区中的这张灭世龙兽？",
        ),
        DIGIVOLVE_HOST_PICK: PromptRef (
            "Choose 1 of your [Dark Dragon]/[Evil Dragon] Digimon to digivolve into Megidramon",
                "「メギドラモン」に進化させる、特徴に「魔竜型」/「邪竜型」を持つ自分のデジモンを1体選ぶ",
                "選擇要進化成「滅世魔龍獸」的 1 隻擁有「魔龍型」/「邪龍型」特徵的我方數碼寶貝",
                "选择要进化成“灭世龙兽”的 1 只拥有“魔龙型”/“邪龙型”特征的我方数码宝贝",
        ),
    }
    bt24_081("BT24-081") {
        COST_GATE: PromptRef (
            "Trash 1 card in your hand to delete all of your opponent's lowest-level Digimon?",
                "自分の手札1枚を破棄して、最もLv.の低い相手のデジモン全てを消滅させる？",
                "廢除我方手牌1張，消滅對方全數Lv.最低的數碼寶貝？",
                "丢弃我方的1张手牌，消灭对方所有Lv.数值最低的数码宝贝？",
        ),
        COST_PICK: PromptRef (
            "Choose 1 card in your hand to trash",
                "破棄する手札を1枚選ぶ",
                "選擇要廢除的我方手牌1張",
                "选择要丢弃的我方的1张手牌",
        ),
        ON_DELETION_GATE: PromptRef (
            "Play 1 [Titamon] or 1 level 5 or lower Digimon card with the [Titan] trait from your trash without paying the cost?",
                "自分のトラッシュから「タイタモン」か特徴に「タイタン族」を持つLv.5以下のデジモンカード1枚をコストを支払わずに登場させる？",
                "從我方廢卡區中將1張「泰坦獸」或擁有「泰坦族」特徵、Lv.5以下的數碼寶貝卡不需耗費消耗值登場？",
                "从我方的废弃区中不支付费用登场1张“泰坦兽”或拥有“泰坦族”特征且等级不高于Lv.5的数码宝贝卡牌？",
        ),
    }
    bt24_082("BT24-082") {
        RETURN_GATE: PromptRef (
            "Return this Tamer to the bottom of the deck? (You may play 1 [Owen Dreadnought] from your hand without paying the cost. Then, if you have no Digimon, you may play 1 [Elizamon] from your trash without paying the cost.)",
                "このテイマーをデッキの下に戻す？（自分の手札から「オーウェン・ドレッドノート」1枚をコストを支払わず登場できる。その後、自分のデジモンがいないなら、自分のトラッシュから「エリザモン」1枚をコストを支払わず登場できる）",
                "將此馴獸師放回卡組下面？（可從我方手牌中不需耗費消耗值登場1張「歐文・德雷德諾特」。之後，若場上不存在我方數碼寶貝，可從我方廢卡區中不需耗費消耗值登場1張「褶襟蜥蜴獸」）",
                "将此驯兽师放回卡组最下方？（可以从我方手牌中不支付费用登场1张“欧文·德雷德诺特”。此后，若我方场上不存在数码宝贝，则可以从我方废弃区中不支付费用登场1张“皇后襟蜥兽”）",
        ),
        PLAY_OWEN_PICK: PromptRef (
            "Choose the [Owen Dreadnought] to play from your hand",
                "登場させる手札の「オーウェン・ドレッドノート」を選ぶ",
                "選擇要登場的手牌「歐文・德雷德諾特」",
                "选择要登场的手牌“欧文·德雷德诺特”",
        ),
        PLAY_ELIZA_PICK: PromptRef (
            "Choose the [Elizamon] to play from your trash",
                "登場させるトラッシュの「エリザモン」を選ぶ",
                "選擇要登場的廢卡區「褶襟蜥蜴獸」",
                "选择要登场的废弃区“皇后襟蜥兽”",
        ),
        SUSPEND_GATE: PromptRef (
            "Suspend this [Owen Dreadnought]? (That Digimon gets +3000 DP for the turn; then it may attack.)",
                "この「オーウェン・ドレッドノート」をレストさせる？（ターン終了まで、そのデジモンをDP+3000。その後、そのデジモンでアタックできる）",
                "使此「歐文・德雷德諾特」休息？（這個回合該數碼寶貝DP值+3000，之後可用其進行攻擊）",
                "将此“欧文·德雷德诺特”转换为休息状态？（本回合该数码宝贝DP+3000，之后可用其进行攻击）",
        ),
    }
    bt24_083("BT24-083") {
        RETURN_GATE: PromptRef (
            "Return this Tamer to the bottom of the deck to allow playing 1 [Hiroko Sagisaka] or 1 Digimon card with the [TS] trait and 5000 DP or less from your hand without paying the cost?",
                "このテイマーをデッキの下に戻すことで、自分の手札から「鷺坂ヒロコ」か特徴に「TS」を持つDP5000以下のデジモンカード1枚をコストを支払わずに登場できる？",
                "將此馴獸師放回卡組下面，可以從我方手牌中，不需耗費消耗值登場 1 張「鷺坂弘子」或擁有「TS」特徵且 DP值5000 以下的數碼寶貝卡？",
                "将此驯兽师放回到卡组最下方，可以从我方手牌中，不支付费用登场 1 张“鹭坂弘子”或拥有“TS”特征且 DP不高于5000 的数码宝贝卡牌？",
        ),
        PLAY_PICK: PromptRef (
            "Choose the card to play from your hand for free (or decline)",
                "コストを支払わず登場させる手札のカードを選ぶ（選ばなくてもよい）",
                "從我方手牌中，選擇要不需耗費消耗值登場的 1 張卡片（可不選）",
                "从我方手牌中，选择要不支付费用登场的 1 张卡牌（可不选）",
        ),
    }
    bt24_084("BT24-084") {
        SUSPEND_GATE: PromptRef (
            "Suspend [Inori Misono] so 1 of your [Aegiomon] may digivolve into a Digimon card with [Aegiochusmon] in its name in your hand without paying the cost?",
                "「御園イノリ」をレストさせ、自分の「アイギオモン」1体を手札の名称に「アイギオテュースモン」を含むデジモンカードにコストを支払わずに進化させてもよい？",
                "使「御園伊紀」休息，可將我方1隻「埃癸奧獸」不需耗費消耗值進化成手牌中名稱包含「埃癸奧都斯獸」的數碼寶貝卡？",
                "将“御园伊纪”转换为休息状态，并可以不支付费用将我方1只“埃癸奥兽”进化成手牌中名称中包含“埃癸奥都斯兽”的数码宝贝卡牌？",
        ),
        HOST_PICK: PromptRef (
            "Choose 1 of your [Aegiomon] to digivolve (or decline)",
                "進化させる自分の「アイギオモン」を1体選ぶ（選ばなくてもよい）",
                "選擇要進化的 1 隻我方「埃癸奧獸」（可不選）",
                "选择要进化的 1 只我方「埃癸奥兽」（可不选）",
        ),
        INTO_PICK: PromptRef (
            "Choose the Digimon card with [Aegiochusmon] in its name in your hand to digivolve into",
                "進化先の手札の名称に「アイギオテュースモン」を含むデジモンカードを選ぶ",
                "選擇要進化成的手牌中名稱包含「埃癸奧都斯獸」的數碼寶貝卡",
                "选择要进化成的手牌中名称中包含“埃癸奥都斯兽”的数码宝贝卡牌",
        ),
    }
    bt24_085("BT24-085") {
        SUSPEND_GATE: PromptRef (
            "Suspend this [Dan Yuki & Kanan Yuki]? (You may use 1 Option card with the [TS] trait and a use cost no higher than your opponent's memory from your hand without paying the cost. Then, 1 of your Digimon with the [TS] trait may attack.)",
                "この「結城ダン＆結城カナン」をレストさせる？（自分の手札から、使用コストが相手側のメモリー以下の特徴に「TS」を持つオプションカード1枚をコストを支払わず使用できる。その後、特徴に「TS」を持つ自分のデジモン1体でアタックできる）",
                "使此「結城丹＆結城卡娜」休息？（可從我方手牌中不需耗費消耗值使用1張消耗值少於等於對方記憶體、擁有「TS」特徵的行動卡。之後，可使用我方1隻擁有「TS」特徵的數碼寶貝進行攻擊）",
                "将此“结城丹＆结城卡娜”转换为休息状态？（可以从我方手牌中不支付费用使用1张费用不高于对方内存值、拥有“TS”特征的选项卡牌。此后，可以用我方1只拥有“TS”特征的数码宝贝进行攻击）",
        ),
        USE_PICK: PromptRef (
            "Choose the Option card with the [TS] trait in your hand to use without paying the cost",
                "コストを支払わず使用する手札の特徴に「TS」を持つオプションカードを選ぶ",
                "選擇要不需耗費消耗值使用的手牌中擁有「TS」特徵的行動卡",
                "选择要不支付费用使用的手牌中拥有“TS”特征的选项卡牌",
        ),
        ATTACK_PICK: PromptRef (
            "Choose the [TS] trait Digimon that attacks",
                "アタックする特徴に「TS」を持つ自分のデジモンを1体選ぶ",
                "選擇要進行攻擊的我方擁有「TS」特徵的數碼寶貝",
                "选择要进行攻击的我方拥有“TS”特征的数码宝贝",
        ),
    }
    bt24_086("BT24-086") {
        LINK_GATE: PromptRef (
            "＜Mind Link＞ [The Crossroad Witch] with 1 of your [X Antibody]/[DigiPolice]/[SEEKERS] Digimon?",
                "「三叉路の魔女」を特徴に「X抗体」/「デジ対」/「シーカーズ」を持つ自分のデジモン1体に≪マインドリンク≫する？",
                "將「三岔路的魔女」與我方 1 隻擁有「X抗體」/「數對」/「追尋者」特徵的數碼寶貝《意識連結》？",
                "将“三叉路的魔女”与我方 1 只拥有“X抗体”/“数码部队”/“SEEKERS”特征的数码宝贝《意识链接》？",
        ),
        LINK_PICK: PromptRef (
            "Choose 1 of your [X Antibody]/[DigiPolice]/[SEEKERS] Digimon to ＜Mind Link＞ with",
                "≪マインドリンク≫する、特徴に「X抗体」/「デジ対」/「シーカーズ」を持つ自分のデジモン1体を選ぶ",
                "選擇要《意識連結》的我方 1 隻擁有「X抗體」/「數對」/「追尋者」特徵的數碼寶貝",
                "选择要《意识链接》的我方 1 只拥有“X抗体”/“数码部队”/“SEEKERS”特征的数码宝贝",
        ),
        UNLINK_GATE: PromptRef (
            "Play 1 [Shuu Yulin] from this Digimon's digivolution cards without paying the cost?",
                "このデジモンの進化元から「徐月鈴」1枚をコストを支払わずに登場させる？",
                "從此數碼寶貝的進化元中，不需耗費消耗值登場 1 張「徐月鈴」？",
                "从此数码宝贝的进化源中，不支付费用登场 1 张“徐月铃”？",
        ),
        UNLINK_PICK: PromptRef (
            "Choose the [Shuu Yulin] to play from this Digimon's digivolution cards",
                "登場させる進化元の「徐月鈴」を選ぶ",
                "選擇要登場的進化元「徐月鈴」",
                "选择要登场的进化源“徐月铃”",
        ),
    }
    bt24_087("BT24-087") {
        SUSPEND_GATE: PromptRef (
            "Suspend this Tamer to ＜Draw 1＞ and trash 1 card in your hand, then optionally app fuse 1 of your Digimon into a Digimon card with the [System], [Life] or [Transmutation] trait in your trash?",
                "このテイマーをレストさせることで、≪1ドロー≫し、自分の手札1枚を破棄する。その後、自分のデジモン1体をトラッシュの特徴に「システム」/「ライフ」/「変化」を持つデジモンカードにアプ合体してもよい？",
                "使此馴獸師休息，《1抽》並廢除我方手牌1張。之後，可將我方1隻數碼寶貝APP合體成我方廢卡區中擁有「系統」/「生活」/「變化」特徵的數碼寶貝卡？",
                "将此驯兽师转换为休息状态，并《抽1张卡》，且丢弃我方的1张手牌。此后，可以将我方的1只数码宝贝应用合体成我方废弃区中拥有“系统”/“生活”/“变化”特征的数码宝贝卡牌？",
        ),
        HAND_TRASH_PICK: PromptRef (
            "Choose 1 card in your hand to trash",
                "破棄する手札を1枚選ぶ",
                "選擇要廢除的我方手牌1張",
                "选择要丢弃的我方的1张手牌",
        ),
        FUSE_PICK: PromptRef (
            "Choose the Digimon card with the [System], [Life] or [Transmutation] trait in your trash for 1 of your Digimon to app fuse into",
                "自分のデジモン1体がアプ合体する、トラッシュの特徴に「システム」/「ライフ」/「変化」を持つデジモンカードを選ぶ",
                "從我方廢卡區中選擇要讓我方1隻數碼寶貝APP合體成的、擁有「系統」/「生活」/「變化」特徵的數碼寶貝卡",
                "从我方废弃区中选择要让我方的1只数码宝贝应用合体成的、拥有“系统”/“生活”/“变化”特征的数码宝贝卡牌",
        ),
    }
    bt24_088("BT24-088") {
        RETURN_GATE: PromptRef (
            "Return this Tamer to the bottom of the deck to play 1 [Asuna Shiroki] or 1 level 4 or lower Digimon card with the [TS] trait or [Three Musketeers] in its text from your trash without paying the cost?",
                "このテイマーをデッキの下に戻し、トラッシュから「城木明日奈」1枚かLv.4以下の「三銃士」の記述があるか特徴に「TS」を持つデジモンカード1枚をコストを支払わずに登場させる？",
                "將此馴獸師放回卡組下面，從廢卡區不需耗費消耗值登場 1 張「城木明日奈」或 1張Lv.4以下、有記載「三槍手」或擁有「TS」特徵的數碼寶貝卡？",
                "将此驯兽师放回卡组最下方，从废弃区不支付费用登场 1 张“城木明日奈”或 1张等级不高于Lv.4、记述有“三枪手”或拥有“TS”特征的数码宝贝卡牌？",
        ),
        PLAY_PICK: PromptRef (
            "Choose the card to play from your trash without paying the cost (or decline)",
                "コストを支払わず登場させるトラッシュのカードを選ぶ（選ばなくてもよい）",
                "選擇要不需耗費消耗值登場的廢卡區卡片（可不選）",
                "选择要不支付费用登场的废弃区卡牌（可不选）",
        ),
        TRASH_GATE: PromptRef (
            "Trash 1 card with [Three Musketeers] in its text or the [TS] trait from your hand to ＜Draw 2＞?",
                "手札から「三銃士」の記述があるか特徴に「TS」を持つカード1枚を破棄して≪2ドロー≫する？",
                "廢除 1 張手牌中有記載「三槍手」或擁有「TS」特徵的卡片以《2抽》？",
                "丢弃 1 张手牌中记述有“三枪手”或拥有“TS”特征的卡牌以《抽2张卡》？",
        ),
        TRASH_PICK: PromptRef (
            "Choose the card with [Three Musketeers] in its text or the [TS] trait in your hand to trash",
                "破棄する手札の「三銃士」の記述があるか特徴に「TS」を持つカードを選ぶ",
                "選擇要廢除的手牌卡片（有記載「三槍手」或擁有「TS」特徵）",
                "选择要丢弃的手牌卡牌（记述有“三枪手”或拥有“TS”特征）",
        ),
    }
    bt24_089("BT24-089") {
        DELAY_GATE: PromptRef (
            "Trash [Unique Emblem: Blazing Conductor] to allow 1 of your Digimon with the [Reptile] or [Dragonkin] trait to digivolve into a Digimon card with the [Reptile] or [Dragonkin] trait and the [LIBERATOR] trait in your hand with the digivolution cost reduced by 3?",
                "「ユニークエンブレム：烈火の指揮者」を破棄して、特徴に「爬虫類型」/「竜人型」を持つ自分のデジモン1体を、手札の特徴に「爬虫類型」/「竜人型」と「リベレイター」を持つデジモンカードに支払う進化コスト-3で進化できる？",
                "廢除「專屬徽章：烈火的指揮者」，使我方 1 隻擁有「爬蟲類型」或「龍人型」特徵的數碼寶貝，可以耗費進化消耗值-3進化成我方手牌中擁有「爬蟲類型」或「龍人型」特徵，且擁有「界放者」特徵的數碼寶貝卡？",
                "丢弃“专属徽章:烈火指挥者”，使我方 1 只拥有“爬虫类型”或“龙人型”特征的数码宝贝，可以以需支付的进化费用-3进化成我方手牌中拥有“爬虫类型”或“龙人型”特征，且拥有“界放者”特征的数码宝贝卡牌？",
        ),
        DELAY_TARGET: PromptRef (
            "Choose 1 Digimon card with the [Reptile] or [Dragonkin] trait and the [LIBERATOR] trait from your hand to digivolve into (or decline)",
                "手札から、進化先となる特徴に「爬虫類型」/「竜人型」と「リベレイター」を持つデジモンカード1枚を選ぶ（選ばなくてもよい）",
                "從我方手牌中，選擇要進化成的 1 張擁有「爬蟲類型」或「龍人型」特徵，且擁有「界放者」特徵的數碼寶貝卡（可不選）",
                "从我方手牌中，选择要进化成的 1 张拥有“爬虫类型”或“龙人型”特征，且拥有“界放者”特征的数码宝贝卡牌（可不选）",
        ),
        DELAY_SOURCE: PromptRef (
            "Choose 1 of your Digimon with the [Reptile] or [Dragonkin] trait to digivolve",
                "進化させる、特徴に「爬虫類型」/「竜人型」を持つ自分のデジモン1体を選ぶ",
                "選擇要進化的我方 1 隻擁有「爬蟲類型」或「龍人型」特徵的數碼寶貝",
                "选择要进化的我方 1 只拥有“爬虫类型”或“龙人型”特征的数码宝贝",
        ),
    }
    bt24_090("BT24-090") {
        PLAY_PICK: PromptRef (
            "Choose 1 blue or yellow Digimon card with the [TS] trait in your hand to play with the play cost reduced by 3",
                "支払う登場コスト-3で登場させる、手札の特徴に「TS」を持つ青/黄のデジモンカード1枚を選ぶ",
                "從我方手牌中選擇要耗費登場消耗值-3登場的1張擁有「TS」特徵、藍色/黃色的數碼寶貝卡",
                "从我方的手牌中选择要以需支付的登场费用-3登场的1张拥有“TS”特征的蓝色/黄色数码宝贝卡牌",
        ),
        SEC_GATE: PromptRef (
            "Play 1 level 4 or lower blue or yellow Digimon card with the [TS] trait from your hand or trash without paying the cost?",
                "自分の手札かトラッシュから、特徴に「TS」を持つ青/黄のLv.4以下のデジモンカード1枚をコストを支払わずに登場させる？",
                "從我方手牌或廢卡區中將1張擁有「TS」特徵、藍色/黃色Lv.4以下的數碼寶貝卡不需耗費消耗值登場？",
                "从我方的手牌或废弃区中不支付费用登场1张拥有“TS”特征且等级不高于Lv.4的蓝色/黄色数码宝贝卡牌？",
        ),
    }
    bt24_091("BT24-091") {
        UNSUSPEND_PICK: PromptRef (
            "Choose 1 of your [TS] trait Digimon to unsuspend",
                "アクティブにする特徴「TS」を持つ自分のデジモンを1体選ぶ",
                "選擇 1 隻我方擁有「TS」特徵的數碼寶貝置為活動狀態",
                "选择 1 只我方拥有“TS”特征的数码宝贝转换为活跃状态",
        ),
        LINK_TARGET: PromptRef (
            "Choose 1 of your Digimon (battle or breeding area) to link this card to",
                "このカードをリンクする自分のデジモン（バトル/育成エリア）を1体選ぶ",
                "選擇要與這張卡片連線的我方1隻數碼寶貝（戰鬥區或育成區）",
                "选择要与此卡牌链接的我方1只数码宝贝（战斗区或养成区）",
        ),
        LINK_ATTACK_PICK: PromptRef (
            "Choose 1 of your opponent's lowest level Digimon to return to the hand",
                "手札に戻す最もLv.の低い相手のデジモンを1体選ぶ",
                "選擇要放回手牌的 1 隻對方 Lv. 最低的數碼寶貝",
                "选择要放回手牌的 1 只对方 Lv. 最低的数码宝贝",
        ),
    }
    bt24_092("BT24-092") {
        DP_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to give -6000 DP for the turn",
                "ターン終了まで、DP-6000する相手のデジモンを1体選ぶ",
                "選擇對方 1 隻數碼寶貝，這個回合 DP值-6000",
                "选择 1 只对方数码宝贝，本回合 DP-6000",
        ),
        LINK_TARGET: PromptRef (
            "Choose 1 of your Digimon in the battle or breeding area to link this card to without paying the cost",
                "このカードをコストを支払わずにリンクする、自分のデジモン1体を選ぶ（バトル/育成エリア）",
                "選擇我方 1 隻數碼寶貝，與這張卡片不需耗費消耗值連線（戰鬥區或育成區）",
                "选择我方 1 只数码宝贝，与此卡牌不支付费用链接（战斗区或养成区）",
        ),
        LINK_ATTACK_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to give -6000 DP for the turn",
                "ターン終了まで、DP-6000する相手のデジモンを1体選ぶ",
                "選擇對方 1 隻數碼寶貝，這個回合 DP值-6000",
                "选择 1 只对方数码宝贝，本回合 DP-6000",
        ),
    }
    bt24_093("BT24-093") {
        DELAY_GATE: PromptRef (
            "Trash [Temple of Beginnings] to optionally place the top stacked card of 1 of your Digimon with [Aegiochusmon] or [Jupitermon] in its name as your top security card?",
                "「はじまりの神殿」を破棄して、名称に「アイギオテュースモン」/「ユピテルモン」を含む自分のデジモンに重ねられているカードを上から1枚、自分のセキュリティの上に置いてもよい？",
                "廢除「起始神殿」，可將1張疊放在我方名稱包含「埃癸奧都斯獸」/「朱庇特獸」的數碼寶貝最上面的卡片放置在我方安全區上面？",
                "丢弃“初始神殿”，可以将重叠在我方名称中包含“埃癸奥都斯兽”/“朱庇特兽”的数码宝贝最上方的1张卡牌置于我方安防区最上方？",
        ),
        HOST_PICK: PromptRef (
            "Choose 1 of your Digimon with [Aegiochusmon] or [Jupitermon] in its name whose top stacked card goes to the top of your security stack (or decline)",
                "重ねられているカードを上から1枚自分のセキュリティの上に置く、名称に「アイギオテュースモン」/「ユピテルモン」を含む自分のデジモン1体を選ぶ（選ばなくてもよい）",
                "選擇要將疊放在最上面的1張卡片放置在我方安全區上面的我方1隻名稱包含「埃癸奧都斯獸」/「朱庇特獸」的數碼寶貝（可不選）",
                "选择要将重叠在最上方的1张卡牌置于我方安防区最上方的我方1只名称中包含“埃癸奥都斯兽”/“朱庇特兽”的数码宝贝（可不选）",
        ),
        SEC_GATE: PromptRef (
            "Play 1 [Aegiomon] or [Elecmon] from your hand or trash without paying the cost?",
                "自分の手札かトラッシュから「アイギオモン」/「エレキモン」1枚をコストを支払わずに登場させる？",
                "從我方手牌或廢卡區中將1張「埃癸奧獸」/「艾力獸」不需耗費消耗值登場？",
                "从我方的手牌或废弃区中不支付费用登场1张“埃癸奥兽”/“艾力兽”？",
        ),
    }
    bt24_094("BT24-094") {
        PLAY_PICK: PromptRef (
            "Choose the green or yellow Digimon card with the [TS] trait in your hand to play (play cost reduced by 3)",
                "登場させる手札の特徴に「TS」を持つ緑/黄のデジモンカードを選ぶ（支払う登場コスト-3）",
                "選擇要登場的手牌擁有「TS」特徵的綠色/黃色數碼寶貝卡（登場消耗值減少3）",
                "选择要登场的手牌拥有“TS”特征的绿色/黄色数码宝贝卡牌（登场费用减少3）",
        ),
        SEC_GATE: PromptRef (
            "Play 1 level 4 or lower green or yellow Digimon card with the [TS] trait from your hand or trash without paying the cost?",
                "手札かトラッシュから、特徴に「TS」を持つ緑/黄のLv.4以下のデジモンカード1枚をコストを支払わず登場させる？",
                "從手牌或廢卡區不需耗費消耗值登場 1 張擁有「TS」特徵的綠色/黃色 Lv.4 以下數碼寶貝卡？",
                "从手牌或废弃区不支付费用登场 1 张拥有“TS”特征的等级不高于Lv.4的绿色/黄色数码宝贝卡牌？",
        ),
    }
    bt24_095("BT24-095") {
        SUSPEND_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon or Tamers to suspend (it can't unsuspend next unsuspend phase)",
                "レストさせる相手のデジモン／テイマー1体を選ぶ（次の相手のアクティブフェイズでアクティブにならない）",
                "選擇對方 1 隻數碼寶貝或馴獸師，使其休息（在下一個對方活動階段，無法為活動狀態）",
                "选择对方 1 只数码宝贝或驯兽师，将其转换为休息状态（在下个对方的激活阶段中，无法转换为活跃状态）",
        ),
        LINK_TARGET: PromptRef (
            "Choose 1 of your Digimon in the battle or breeding area to link this card to without paying the cost",
                "このカードをコストを支払わずにリンクする、自分のデジモン1体を選ぶ（バトル/育成エリア）",
                "選擇我方 1 隻數碼寶貝，與這張卡片不需耗費消耗值連線（戰鬥區或育成區）",
                "选择我方 1 只数码宝贝，与此卡牌不支付费用链接（战斗区或养成区）",
        ),
        LINK_ATTACK_PICK: PromptRef (
            "Choose 1 of your opponent's suspended Digimon to return to the hand",
                "手札に戻すレスト状態の相手のデジモンを1体選ぶ",
                "選擇要放回手牌的 1 隻對方休息狀態數碼寶貝",
                "选择要放回到其手牌中的对方 1 只休息状态数码宝贝",
        ),
    }
    bt24_096("BT24-096") {
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's level 6 or higher Digimon to delete",
                "消滅させるLv.6以上の相手のデジモンを1体選ぶ",
                "選擇要消滅的 1 隻 Lv.6 以上的對方數碼寶貝",
                "选择要消灭的 1 只 Lv.6 或更高等级的对方数码宝贝",
        ),
        TRASH_GATE: PromptRef (
            "Return this [Seventh Graviton] card from your trash to the bottom of the deck to activate its [Main] effects?",
                "トラッシュのこの「セブンス・グラビトン」をデッキの下に戻し、このカードの【メイン】効果を発揮する？",
                "將我方廢卡區的這張「第七重力子」放回卡組下面，發揮這張卡片的【主要】效果？",
                "将我方废弃区中的此“七之引力子”卡牌放回到卡组最下方，并发动此卡牌的【主要】效果？",
        ),
    }
    bt24_097("BT24-097") {
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's level 6 or higher Digimon to delete",
                "消滅させるLv.6以上の相手のデジモンを1体選ぶ",
                "選擇要消滅的 1 隻對方 Lv.6 以上數碼寶貝",
                "选择要消灭的 1 只对方 Lv.6 或更高等级数码宝贝",
        ),
        LINK_TARGET: PromptRef (
            "Choose 1 of your Digimon (battle or breeding area) to link this card to",
                "このカードをリンクする自分のデジモン（バトル/育成エリア）を1体選ぶ",
                "選擇要與這張卡片連線的我方1隻數碼寶貝（戰鬥區或育成區）",
                "选择要与此卡牌链接的我方1只数码宝贝（战斗区或养成区）",
        ),
        LINK_ATTACK_PICK: PromptRef (
            "Choose 1 of your opponent's level 5 or lower Digimon to delete",
                "消滅させるLv.5以下の相手のデジモンを1体選ぶ",
                "選擇要消滅的 1 隻對方 Lv.5 以下數碼寶貝",
                "选择要消灭的 1 只对方等级不高于 Lv.5 的数码宝贝",
        ),
    }
    bt24_098("BT24-098") {
        TRASH_PICK: PromptRef (
            "Choose 2 cards to trash from your hand (after ＜Draw 2＞)",
                "≪2ドロー≫後の手札から破棄する2枚を選ぶ",
                "選擇《2抽》後要從我方手牌廢除的 2 張卡片",
                "选择《抽2张卡》后要从我方手牌丢弃的 2 张卡牌",
        ),
        DELAY_GATE: PromptRef (
            "Trash [Invasion of the Titans] to activate ＜Delay＞? If your opponent has 5 or more memory, you may play 1 level 5 or lower Digimon card with the [Titan] trait from your trash without paying the cost.",
                "「タイタン族の侵攻」を破棄して≪ディレイ≫効果を発揮する？メモリーが相手側の5以上なら、自分のトラッシュから特徴に「タイタン族」を持つLv.5以下のデジモンカード1枚をコストを支払わずに登場できる。",
                "廢除「泰坦族侵略」發揮《延遲》效果？若記憶體在對方的 5 以上，可以從我方廢卡區中，不需耗費消耗值登場 1 張擁有「泰坦族」特徵 Lv.5 以下的數碼寶貝卡。",
                "丢弃“泰坦族的入侵”发动《延迟》效果？若内存值为对方的 5 或更多，可以从我方废弃区中，不支付费用登场 1 张拥有“泰坦族”特征且等级不高于Lv.5的数码宝贝卡牌。",
        ),
        PLAY_PICK: PromptRef (
            "Choose 1 level 5 or lower Digimon card with the [Titan] trait from your trash to play",
                "自分のトラッシュから、登場させる特徴に「タイタン族」を持つLv.5以下のデジモンカード1枚を選ぶ",
                "從我方廢卡區中，選擇要登場的 1 張擁有「泰坦族」特徵 Lv.5 以下的數碼寶貝卡",
                "从我方废弃区中，选择要登场的 1 张拥有“泰坦族”特征且等级不高于Lv.5的数码宝贝卡牌",
        ),
        SEC_GATE: PromptRef (
            "Play 1 level 4 or lower Digimon card with the [Titan] trait from your hand or trash without paying the cost?",
                "自分の手札かトラッシュから、特徴に「タイタン族」を持つLv.4以下のデジモンカード1枚をコストを支払わずに登場させる？",
                "從我方手牌或廢卡區中，不需耗費消耗值登場 1 張擁有「泰坦族」特徵 Lv.4 以下的數碼寶貝卡？",
                "从我方手牌或废弃区中，不支付费用登场 1 张拥有“泰坦族”特征且等级不高于Lv.4的数码宝贝卡牌？",
        ),
    }
    bt24_099("BT24-099") {
        COST_GATE: PromptRef (
            "Trash 1 [Appmon] trait card from your hand to ＜Draw 2＞ (then place this card in the battle area)?",
                "自分の手札から特徴に「アプモン」を持つカード1枚を破棄して≪2ドロー≫し、その後、このカードをバトルエリアに置く？",
                "從我方手牌中廢除1張擁有「APP獸」特徵的卡片，《2抽》。之後，將這張卡片放置在戰鬥區？",
                "从我方的手牌中丢弃1张拥有“应用兽”特征的卡牌，并《抽2张卡》。此后，将此卡牌置于战斗区？",
        ),
        COST_PICK: PromptRef (
            "Choose the [Appmon] trait card in your hand to trash",
                "破棄する、手札の特徴に「アプモン」を持つカード1枚を選ぶ",
                "從我方手牌中選擇要廢除的1張擁有「APP獸」特徵的卡片",
                "从我方的手牌中选择要丢弃的1张拥有“应用兽”特征的卡牌",
        ),
        DELAY_GATE: PromptRef (
            "Trash [Super Hacking] to optionally link 1 Digimon card with the [Appmon] trait from your trash to 1 of your Digimon without paying the cost?",
                "「超ハッキング」を破棄して、自分のトラッシュから特徴に「アプモン」を持つデジモンカード1枚を自分のデジモン1体にコストを支払わずにリンクさせてもよい？",
                "廢除「超級駭客」，可從我方廢卡區中將1張擁有「APP獸」特徵的數碼寶貝卡不需耗費消耗值與我方1隻數碼寶貝連線？",
                "丢弃“超级入侵”，可以从我方的废弃区中，不支付费用将1张拥有“应用兽”特征的数码宝贝卡牌与我方的1只数码宝贝链接？",
        ),
        DELAY_CARD: PromptRef (
            "Choose 1 Digimon card with the [Appmon] trait in your trash to link without paying the cost (or decline)",
                "自分のトラッシュから、コストを支払わずにリンクする特徴に「アプモン」を持つデジモンカード1枚を選ぶ（選ばなくてもよい）",
                "從我方廢卡區中選擇要不需耗費消耗值連線的1張擁有「APP獸」特徵的數碼寶貝卡（可不選）",
                "从我方的废弃区中选择要不支付费用链接的1张拥有“应用兽”特征的数码宝贝卡牌（可不选）",
        ),
        DELAY_HOST: PromptRef (
            "Choose 1 of your Digimon to link the card with",
                "リンクする自分のデジモンを1体選ぶ",
                "選擇要連線的我方數碼寶貝 1 隻",
                "选择要链接的我方数码宝贝 1 只",
        ),
    }
    bt24_100("BT24-100") {
        DELAY_GATE: PromptRef (
            "Trash [In-Between Theater] to gain 2 memory?",
                "「時の狭間劇場」を破棄して、メモリー+2する？",
                "廢除「時之狹間劇場」，記憶體+2？",
                "丢弃“时空夹缝剧场”，内存值+2？",
        ),
        REVEAL_PICK: PromptRef (
            "Add 1 card with the [TS] trait among those revealed to your hand",
                "オープンしたカードから特徴に「TS」を持つカードを1枚手札に加える",
                "從翻開的卡片中選擇 1 張擁有「TS」特徵的卡片加入手牌",
                "从翻开的卡牌中选择 1 张拥有“TS”特征的卡牌加入手牌",
        ),
    }
    bt26_103("BT26-103") {
        DP_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to get -15000 DP until their turn ends",
            "相手のターン終了までDP-15000する相手のデジモンを1体選ぶ",
            "選擇對方 1 隻數碼寶貝，使其在對方回合結束前DP值-15000",
            "选择对方 1 只数码宝贝，使其直到对方的回合结束为止DP-15000",
        ),
    }
    bt24_101("BT24-101") {
        DP_DEBUFF_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to get -13000 DP until their turn ends",
                "相手のターン終了までDP-13000する相手のデジモンを1体選ぶ",
                "選擇對方 1 隻數碼寶貝，在對方回合結束前 DP值-13000",
                "选择对方 1 只数码宝贝，直到对方的回合结束为止 DP-13000",
        ),
        LEAVE_PREVENT_GATE: PromptRef (
            "Trash your top security card so your Digimon or Tamers with the [TS] trait don't leave the battle area?",
                "自分のセキュリティを上から1枚破棄することで、特徴に「TS」を持つ自分のデジモン/テイマーをバトルエリアから離れなくする？",
                "從我方安全區最上面廢除 1 張卡片，使我方擁有「TS」特徵的數碼寶貝或馴獸師不離開戰鬥區？",
                "丢弃我方安防区最上方的 1 张卡牌，使我方拥有“TS”特征的数码宝贝或驯兽师不会离开战斗区？",
        ),
    }
    bt24_102("BT24-102") {
        SUSPEND_GATE: PromptRef (
            "Suspend [Homeros] to optionally activate 1 [On Play] or [When Digivolving] effect of 1 of your Digimon with the [Olympos XII] trait?",
                "「ホメロス」をレストさせ、特徴に「オリンポス十二神」を持つ自分のデジモン1体の【登場時】/【進化時】効果1つを発揮してもよい？",
                "使「赫梅魯斯」休息，可以發揮我方1隻擁有「奧林匹斯十二神族」特徵的數碼寶貝1項【登場時】/【進化時】效果？",
                "将“荷马”转换为休息状态，并可以发动我方1只拥有“奥林匹斯十二神族”特征的数码宝贝的1个【登场时】/【进化时】效果？",
        ),
        TARGET_PICK: PromptRef (
            "Choose 1 of your [Olympos XII] trait Digimon whose effect to activate",
                "効果を発揮する、特徴に「オリンポス十二神」を持つ自分のデジモン1体を選ぶ",
                "選擇要發揮效果的我方1隻擁有「奧林匹斯十二神族」特徵的數碼寶貝",
                "选择要发动效果的我方1只拥有“奥林匹斯十二神族”特征的数码宝贝",
        ),
        TIMING_PICK: PromptRef (
            "Choose which effect timing to activate",
                "発揮する効果のタイミングを選ぶ",
                "選擇要發揮的效果時點",
                "选择要发动的效果时点",
        ),
        MODE_ON_PLAY: PromptRef (
            "[On Play]", "【登場時】", "【登場時】", "【登场时】",
        ),
        MODE_WHEN_DIGIVOLVING: PromptRef (
            "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
        ),
    }
    bt25_003("BT25-003") {
        DIGIVOLVE_GATE: PromptRef (
            "Trash your top security card to optionally digivolve this Digimon into a card with the [Glowing Dawn] trait in your hand with the cost reduced by 1?",
                "自分のセキュリティを上から1枚破棄し、このデジモンを手札の特徴「グローイングドーン」を持つカードに支払うコスト-1で進化させてもよい？",
                "從我方安全區最上面廢除1張卡片，此數碼寶貝可以耗費進化消耗值-1進化成手牌中擁有「灼熱黎明」特徵的卡片？",
                "丢弃我方安防区最上方的1张卡牌，并可以将此数码宝贝以需支付的费用-1进化成手牌中拥有“光辉黎明”特征的卡牌？",
        ),
        DIGIVOLVE_PICK: PromptRef (
            "Choose the [Glowing Dawn] trait card in your hand to digivolve into",
                "進化先となる手札の特徴「グローイングドーン」を持つカード1枚を選ぶ",
                "選擇要進化成的手牌中擁有「灼熱黎明」特徵的卡片",
                "选择要进化成的手牌中拥有“光辉黎明”特征的卡牌",
        ),
    }
    bt25_004("BT25-004") {
        REDUCE_GATE: PromptRef (
            "Reduce the cost of linking this [Social]/[Tool]/[Game] trait card to this Digimon by 1?",
                "このデジモンにリンクする特徴「ソーシャル」/「ツール」/「ゲーム」を持つカードの支払うコストを-1する？",
                "將此擁有「社交」/「工具」/「遊戲」特徵的卡片連線至此數碼寶貝的耗費消耗值 -1？",
                "将此拥有“社交”/“工具”/“游戏”特征的卡牌链接至此数码宝贝的需支付费用 -1？",
        ),
    }
    bt25_005("BT25-005") {
        DIGIVOLVE_GATE: PromptRef (
            "Digivolve this Digimon into a Digimon card with [Three Musketeers] in its text or the [TS] trait in your hand (cost −2)?",
                "このデジモンを手札の「三銃士」の記述があるか特徴「TS」を持つデジモンカードに支払うコスト-2で進化させる？",
                "使此數碼寶貝耗費消耗值-2進化成我方手牌中有記載「三槍手」或擁有「TS」特徵的數碼寶貝卡？",
                "以需支付的费用-2将此数码宝贝进化成我方手牌中记述有“三枪手”或拥有“TS”特征的数码宝贝卡牌？",
        ),
        DIGIVOLVE_PICK: PromptRef (
            "Choose the Digimon card in your hand to digivolve into ([Three Musketeers] in its text or [TS] trait)",
                "進化先となる手札のデジモンカードを1枚選ぶ（「三銃士」の記述があるか特徴に「TS」を持つ）",
                "從我方手牌中，選擇要進化成的 1 張數碼寶貝卡（有記載「三槍手」或擁有「TS」特徵）",
                "从我方手牌中，选择要进化成的 1 张数码宝贝卡牌（记述有“三枪手”或拥有“TS”特征）",
        ),
    }
    bt25_006("BT25-006") {
        COST_GATE: PromptRef (
            "Trash 1 card in your hand to unsuspend 1 of your [Titan] trait Digimon?",
                "自分の手札1枚を破棄し、「タイタン族」特徴を持つ自分のデジモン1体をアクティブにする？",
                "廢除我方手牌1張，將我方1隻擁有「泰坦族」特徵的數碼寶貝置為活動狀態？",
                "丢弃我方的1张手牌，并将我方1只拥有“泰坦族”特征的数码宝贝转换为活跃状态？",
        ),
        COST_PICK: PromptRef (
            "Choose 1 card in your hand to trash",
                "破棄する手札を1枚選ぶ",
                "選擇要廢除的我方手牌1張",
                "选择要丢弃的我方的1张手牌",
        ),
        UNSUSPEND_PICK: PromptRef (
            "Choose 1 of your [Titan] trait Digimon to unsuspend",
                "アクティブにする「タイタン族」特徴を持つ自分のデジモンを1体選ぶ",
                "選擇要置為活動狀態的我方1隻擁有「泰坦族」特徵的數碼寶貝",
                "选择要转换为活跃状态的我方1只拥有“泰坦族”特征的数码宝贝",
        ),
    }
    bt25_007("BT25-007") {
        GROUP_APPMON: HeadingRef (
            "[Appmon] trait card",
                "特徴「アプモン」を持つカード",
                "擁有「APP獸」特徵的卡片",
                "拥有“应用兽”特征的卡牌",
        ),
        GROUP_ATTR: HeadingRef (
            "[Social], [Tool], [Reboot] or [Creation] trait card",
                "特徴「ソーシャル」/「ツール」/「再起動」/「創造」を持つカード",
                "擁有「社交」/「工具」/「重新啟動」/「創造」特徵的卡片",
                "拥有“社交”/“工具”/“重启”/“创造”特征的卡牌",
        ),
        ADD_APPMON: PromptRef (
            "Choose 1 revealed card with the [Appmon] trait to add to your hand",
                "オープンしたカードから、特徴「アプモン」を持つカードを1枚手札に加える",
                "從翻開的卡片中選擇 1 張擁有「APP獸」特徵的卡片加入手牌",
                "从翻开的卡牌中选择1张拥有“应用兽”特征的卡牌加入手牌",
        ),
        ADD_ATTR: PromptRef (
            "Choose 1 revealed card with the [Social], [Tool], [Reboot] or [Creation] trait to add to your hand",
                "オープンしたカードから、特徴「ソーシャル」/「ツール」/「再起動」/「創造」を持つカードを1枚手札に加える",
                "從翻開的卡片中選擇 1 張擁有「社交」/「工具」/「重新啟動」/「創造」特徵的卡片加入手牌",
                "从翻开的卡牌中选择1张拥有“社交”/“工具”/“重启”/“创造”特征的卡牌加入手牌",
        ),
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with 3000 DP or less to delete",
                "消滅させるDP3000以下の相手のデジモンを1体選ぶ",
                "選擇要消滅的 1 隻 DP值3000以下的對方數碼寶貝",
                "选择要消灭的 1 只 DP不高于3000的对方数码宝贝",
        ),
    }
    bt25_008("BT25-008") {
        TRASH_PICK: PromptRef (
            "Trash up to 2 [Iliad] or [TS] trait cards from your hand (＜Draw 1＞ for each card trashed)",
                "自分の手札から、特徴「イリアス」/「TS」を持つカード2枚までを破棄する（破棄した1枚ごとに≪1ドロー≫）",
                "從我方手牌中廢除至多 2 張擁有「伊利亞斯」/「TS」特徵的卡片（每廢除 1 張《1抽》）",
                "从我方手牌中丢弃最多 2 张拥有“伊利亚斯”/“TS”特征的卡牌（每丢弃 1 张《抽1张卡》）",
        ),
    }
    bt25_009("BT25-009") {
        DIGIVOLVE_GATE: PromptRef (
            "If you have 4 or less memory, digivolve this Digimon into a Digimon card with [Beast], [Animal] or [Sovereign], other than [Sea Animal], in any of its traits or the [TS] trait in your hand without paying the cost?",
                "メモリーが4以下なら、このデジモンを手札の特徴に「獣」を含むか特徴「TS」を持つデジモンカードにコストを支払わずに進化させる？",
                "若記憶體在4以下，此數碼寶貝要不需耗費消耗值進化成手牌中含有「獸」特徵或擁有「TS」特徵的數碼寶貝卡嗎？",
                "若内存值不多于4，是否不支付费用将此数码宝贝进化成手牌中特征中包含“兽”或拥有“TS”特征的数码宝贝卡牌？",
        ),
        DIGIVOLVE_PICK: PromptRef (
            "Choose the Digimon card with [Beast], [Animal] or [Sovereign], other than [Sea Animal], in any of its traits or the [TS] trait in your hand to digivolve into without paying the cost",
                "コストを支払わずに進化する、手札の特徴に「獣」を含むか特徴「TS」を持つデジモンカードを選ぶ",
                "選擇要不需耗費消耗值進化成的手牌中含有「獸」特徵或擁有「TS」特徵的數碼寶貝卡",
                "选择要不支付费用进化成的手牌中特征中包含“兽”或拥有“TS”特征的数码宝贝卡牌",
        ),
    }
    bt25_011("BT25-011") {
        SUSPEND_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to suspend",
                "レストさせる相手のデジモンを1体選ぶ",
                "選擇要使其休息的 1 隻對方數碼寶貝",
                "选择要转换为休息状态的 1 只对方数码宝贝",
        ),
        DNA_SET_PROMPT: PromptRef (
            "Choose the [Silphymon] in your hand to DNA digivolve into and 2 of your Digimon as its sources",
                "ジョグレス進化する手札の「シルフィーモン」と、素材となる自分のデジモン2体を選ぶ",
                "選擇要合體進化成的手牌「人面戰鷹獸」，以及作為素材的 2 隻我方數碼寶貝",
                "选择要合步进化成的手牌「西尔芙兽」，以及作为素材的 2 只我方数码宝贝",
        ),
    }
    bt25_012("BT25-012") {
        BUFF_PICK: PromptRef (
            "Choose 1 of your Digimon with [Beast], [Animal] or [Sovereign], other than [Sea Animal], in any of its traits or the [Shaman] or [TS] trait to gain ＜Raid＞ and +3000 DP for the turn",
                "ターン終了まで≪突進≫を得てDP+3000する、特徴に「獣」を含むか特徴「神人型」/「TS」を持つ自分のデジモンを1体選ぶ",
                "選擇我方1隻含有「獸」特徵或擁有「神人型」/「TS」特徵的數碼寶貝，在這個回合結束前獲得《突進》且DP值+3000",
                "选择我方1只特征中包含“兽”或拥有“神人型”/“TS”特征的数码宝贝，直到本回合结束为止获得《突进》效果且DP+3000",
        ),
    }
    bt25_013("BT25-013") {
        COST_GATE: PromptRef (
            "Trash 1 card in your hand to optionally return 1 red or blue Digimon card with the [Iliad] trait from your trash to the hand?",
                "自分の手札1枚を破棄して、自分のトラッシュから特徴「イリアス」を持つ赤/青のデジモンカード1枚を手札に戻せる？",
                "廢除我方1張手牌，可從我方廢卡區將1張擁有「伊利亞斯」特徵的紅色/藍色數碼寶貝卡放回手牌？",
                "丢弃我方1张手牌，可以从我方废弃区中，将1张拥有“伊利亚斯”特征的红色/蓝色数码宝贝卡牌放回到手牌中？",
        ),
        COST_PICK: PromptRef (
            "Choose the card in your hand to trash",
                "破棄する手札のカードを選ぶ",
                "選擇要廢除的手牌卡片",
                "选择要丢弃的手牌卡牌",
        ),
        RETURN_PICK: PromptRef (
            "Choose the red or blue Digimon card with the [Iliad] trait in your trash to return to the hand",
                "手札に戻すトラッシュの特徴「イリアス」を持つ赤/青のデジモンカードを選ぶ",
                "選擇要放回手牌的、廢卡區中擁有「伊利亞斯」特徵的紅色/藍色數碼寶貝卡",
                "选择要放回到手牌的、废弃区中拥有“伊利亚斯”特征的红色/蓝色数码宝贝卡牌",
        ),
        DIGIVOLVE_GATE: PromptRef (
            "Digivolve this Digimon into [Flaremon] in the hand with the cost reduced by 1?",
                "このデジモンを手札の「フレアモン」に、支払うコスト-1で進化する？",
                "此數碼寶貝要以減少1的進化消耗值 進化成手牌中的「耀獅獸」嗎？",
                "此数码宝贝要以减少1的进化费用 进化成手牌中的“耀狮兽”吗？",
        ),
        DIGIVOLVE_PICK: PromptRef (
            "Choose the [Flaremon] in your hand to digivolve into with the cost reduced by 1",
                "進化する手札の「フレアモン」を選ぶ（支払うコスト-1）",
                "選擇要進化成的手牌「耀獅獸」（進化消耗值減少1）",
                "选择要进化成的手牌“耀狮兽”（进化费用减少1）",
        ),
    }
    bt25_014("BT25-014") {
        MAIN_GATE: PromptRef (
            "Trash 1 [Flame] or [TS] trait card from your hand to delete 1 of your opponent's Digimon with 4000 DP or less? (If this effect doesn't delete, ＜Draw 2＞.)",
                "自分の手札から特徴「火炎型」/「TS」を持つカード1枚を破棄して、DP4000以下の相手のデジモン1体を消滅させる？（消滅しなかったなら≪2ドロー≫）",
                "從我方手牌中，廢除 1 張擁有「火焰型」/「TS」特徵的卡片，消滅對方 1 隻 DP值4000 以下的數碼寶貝？（若以此效果沒有消滅，《2抽》）",
                "从我方手牌中，丢弃 1 张拥有“火炎型”/“TS”特征的卡牌，消灭对方 1 只 DP不高于4000 的数码宝贝？（若通过此效果没有消灭，则《抽2张卡》）",
        ),
        COST_PICK: PromptRef (
            "Choose the [Flame] or [TS] trait card in your hand to trash",
                "破棄する手札の特徴「火炎型」/「TS」を持つカードを選ぶ",
                "從我方手牌中，選擇要廢除的 1 張擁有「火焰型」/「TS」特徵的卡片",
                "从我方手牌中，选择要丢弃的 1 张拥有“火炎型”/“TS”特征的卡牌",
        ),
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with 4000 DP or less to delete",
                "消滅させるDP4000以下の相手のデジモンを1体選ぶ",
                "選擇要消滅的對方 1 隻 DP值4000 以下的數碼寶貝",
                "选择要消灭的对方 1 只 DP不高于4000 的数码宝贝",
        ),
    }
    bt25_015("BT25-015") {
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with 6000 DP or less to delete",
                "消滅させるDP6000以下の相手のデジモンを1体選ぶ",
                "選擇要消滅的對方1隻DP值6000以下的數碼寶貝",
                "选择要消灭的对方1只DP不高于6000的数码宝贝",
        ),
    }
