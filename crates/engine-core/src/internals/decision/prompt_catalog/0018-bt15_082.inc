    bt15_082("BT15-082") {
        RETURN_GATE: PromptRef (
            "Return this Tamer to the hand to play 1 red Digimon card with [Avian], [Bird], [Beast], [Animal], or [Sovereign], other than [Sea Animal], in one of its traits from your hand without paying the cost, with DP at most 13000 minus 2000 for each of your opponent's security cards?",
                "このテイマーを手札に戻して、手札の特徴に「鳥」/「獣」を含む赤のデジモンカード1枚をコストを支払わず登場させる（DP上限13000、相手のセキュリティ1枚ごとに上限-2000）？",
                "將此馴獸師放回手牌，從手牌不需耗費消耗值登場1張含有「鳥」/「獸」特徵且符合DP值上限的紅色數碼寶貝卡（上限13000，對方安全區每有1張卡片，上限-2000）？",
                "将此驯兽师放回到手牌，从手牌不支付费用登场1张特征中包含“鸟”/“兽”且DP不高于上限的红色数码宝贝卡牌（上限13000，对方每持有1张安防卡牌，上限-2000）？",
        ),
        PLAY_PICK: PromptRef (
            "Choose the red Digimon to play from your hand for free (DP cap 13000 minus 2000 for each of your opponent's security cards)",
                "コストを支払わず手札から登場させる赤のデジモンを1枚選ぶ（DP上限13000、相手のセキュリティ1枚ごとに上限-2000）",
                "選擇要不需耗費消耗值從手牌登場的紅色數碼寶貝（DP值上限13000，對方安全區每有1張卡片，上限-2000）",
                "选择要不支付费用从手牌登场的红色数码宝贝（DP上限13000，对方每持有1张安防卡牌，上限-2000）",
        ),
    }
    bt15_083("BT15-083") {
        GROUP_NAMED_CARD: HeadingRef (
            "card with [Gabumon] or [Garurumon] in its name",
                "名称に「ガブモン」/「ガルルモン」を含むカード",
                "名稱包含「加布獸」/「加魯魯獸」的卡片",
                "名称中包含“加布兽”/“加鲁鲁兽”的卡牌",
        ),
        ADD_NAME_PICK: PromptRef (
            "Choose 1 revealed card with [Gabumon] or [Garurumon] in its name to add to your hand",
                "オープンしたカードから、名称に「ガブモン」か「ガルルモン」を含むカードを1枚選んで手札に加える",
                "從翻開的卡片中選擇 1 張名稱包含「加布獸」或「加魯魯獸」的卡片加入手牌",
                "从翻开的卡牌中选择 1 张名称中包含“加布兽”或“加鲁鲁兽”的卡牌加入手牌",
        ),
        SUSPEND_GATE: PromptRef (
            "Suspend this Tamer to gain 1 memory?",
                "このテイマーをレストさせることで、メモリー+1？",
                "使此馴獸師休息，記憶體+1？",
                "将此驯兽师转换为休息状态，内存值+1？",
        ),
    }
    bt15_084("BT15-084") {
        GRANT_TRASH_PICK: PromptRef (
            "This card was effect-trashed from your security — choose 1 of your opponent's Digimon to gain ＜Security A. -1＞ until the end of their turn",
                "効果でこのカードがセキュリティから破棄された——相手のターン終了まで≪Sアタック-1≫を得る相手のデジモンを1体選ぶ",
                "此卡片因效果從安全區被廢除，選擇 1 隻對方數碼寶貝，在對方回合結束前獲得《S攻擊-1》",
                "此卡牌因效果从安防区被丢弃，选择 1 只对方数码宝贝，直到对方的回合结束为止获得《安防攻击-1》",
        ),
        SUSPEND_GATE: PromptRef (
            "Suspend this Tamer to give 1 of your opponent's Digimon ＜Security A. -1＞ until the end of their turn?",
                "このテイマーをレストさせることで、相手のターン終了まで、相手のデジモン1体に≪Sアタック-1≫を与える？",
                "使此馴獸師休息，使對方 1 隻數碼寶貝在對方回合結束前獲得《S攻擊-1》？",
                "将此驯兽师转换为休息状态，使对方 1 只数码宝贝直到对方的回合结束为止获得《安防攻击-1》？",
        ),
        GRANT_SUSPEND_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to gain ＜Security A. -1＞ until the end of their turn",
                "相手のターン終了時まで≪Sアタック-1≫を得る相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝獲得《S攻擊-1》直到對方回合結束",
                "选择 1 只对方数码宝贝获得《安防攻击-1》直到对方的回合结束",
        ),
    }
    bt15_085("BT15-085") {
        SUSPEND_GATE: PromptRef (
            "Suspend this Tamer to switch the attack to 1 of your suspended [Insectoid] Digimon?",
                "このテイマーをレストさせて、アタックの対象を特徴に[昆虫型]を持つレスト状態の自分のデジモン1体に変更する？",
                "使此馴獸師休息，將攻擊對象切換為我方 1 隻休息狀態且擁有「昆蟲型」特徵的數碼寶貝？",
                "将此驯兽师转换为休息状态，将攻击对象切换为我方 1 只休息状态且拥有“昆虫型”特征的数码宝贝？",
        ),
        SWITCH_TARGET_PROMPT: PromptRef (
            "Choose 1 of your suspended [Insectoid] Digimon as the new attack target",
                "新しいアタックの対象となる、特徴に[昆虫型]を持つレスト状態の自分のデジモンを1体選ぶ",
                "選擇我方 1 隻休息狀態且擁有「昆蟲型」特徵的數碼寶貝作為新的攻擊對象",
                "选择我方 1 只休息状态且拥有“昆虫型”特征的数码宝贝作为新的攻击对象",
        ),
    }
    bt15_086("BT15-086") {
        TRASH_GATE: PromptRef (
            "Trash 1 card with the [Machine], [Cyborg], or [SoC] trait from your hand to gain 1 memory?",
                "自分の手札の特徴に「マシーン型」/「サイボーグ型」/「SoC」を持つカードを1枚破棄してメモリー+1？",
                "從我方手牌中廢除 1 張擁有「機械型」/「生化型」/「SoC」特徵的卡片，記憶體+1？",
                "从我方手牌中丢弃 1 张拥有“机械型”/“改造型”/“SoC”特征的卡牌，内存值+1？",
        ),
        TRASH_PICK: PromptRef (
            "Choose the card with the [Machine], [Cyborg], or [SoC] trait in your hand to trash",
                "破棄する、自分の手札の特徴に「マシーン型」/「サイボーグ型」/「SoC」を持つカードを1枚選ぶ",
                "選擇要廢除的我方手牌中擁有「機械型」/「生化型」/「SoC」特徵的卡片",
                "选择要丢弃的我方手牌中拥有“机械型”/“改造型”/“SoC”特征的卡牌",
        ),
        LINK_PICK: PromptRef (
            "Choose 1 of your Digimon with the [Machine], [Cyborg], or [SoC] trait and no Tamer cards in its digivolution cards to ＜Mind Link＞ this Tamer under as its bottom digivolution card",
                "特徴に「マシーン型」/「サイボーグ型」/「SoC」を持ち、進化元にテイマーカードが無い自分のデジモンを1体選び、≪マインドリンク≫でこのテイマーをその進化元の下に置く",
                "選擇我方 1 隻擁有「機械型」/「生化型」/「SoC」特徵、且進化元中沒有馴獸師卡的數碼寶貝，以《意識連結》將此馴獸師放置在其進化元下面",
                "选择我方 1 只拥有“机械型”/“改造型”/“SoC”特征、且进化源中没有驯兽师卡牌的数码宝贝，以《意识链接》将此驯兽师置于其进化源最下方",
        ),
        UNLINK_GATE: PromptRef (
            "Play 1 [Marvin Jackson] from this Digimon's digivolution cards without paying the cost?",
                "このデジモンの進化元から「マーヴィン・ジャクソン」を1枚コストを支払わずに登場させる？",
                "從此數碼寶貝的進化元中不需耗費消耗值登場 1 張「馬文・傑克遜」？",
                "从此数码宝贝的进化源中不支付费用登场 1 张“马文 杰克逊”？",
        ),
        UNLINK_PICK: PromptRef (
            "Choose the [Marvin Jackson] card in this Digimon's digivolution cards to play without paying the cost",
                "コストを支払わずに登場させる、このデジモンの進化元の「マーヴィン・ジャクソン」を1枚選ぶ",
                "選擇要不需耗費消耗值登場的此數碼寶貝進化元中的「馬文・傑克遜」",
                "选择要不支付费用登场的此数码宝贝进化源中的“马文 杰克逊”",
        ),
    }
    bt15_087("BT15-087") {
        LINK_PICK: PromptRef (
            "Choose 1 of your Digimon with the [X Antibody] or [DigiPolice] trait to ＜Mind Link＞ this Tamer as its bottom digivolution card",
                "≪マインドリンク≫でこのテイマーを進化元の下に置く、特徴に「X抗体」/「デジ対」を持つ自分のデジモンを1体選ぶ",
                "選擇 1 隻我方擁有「X抗體」/「數對」特徵的數碼寶貝，以《意識連結》將此馴獸師放置在其進化元下面",
                "选择 1 只我方拥有“X抗体”/“数码部队”特征的数码宝贝，以《意识链接》将此驯兽师置于其进化源最下方",
        ),
        UNLINK_GATE: PromptRef (
            "Play [Shuu Yulin] from this Digimon's digivolution cards without paying the cost?",
                "このデジモンの進化元から「徐月鈴」をコストを支払わず登場させる？",
                "從此數碼寶貝的進化元，不需耗費消耗值登場 1 張「徐月鈴」？",
                "从此数码宝贝的进化源不支付费用登场「徐 月铃」？",
        ),
        UNLINK_PICK: PromptRef (
            "Choose the [Shuu Yulin] digivolution card to play",
                "登場させる進化元の「徐月鈴」を1枚選ぶ",
                "選擇要登場的進化元「徐月鈴」",
                "选择要登场的进化源“徐 月铃”",
        ),
    }
    bt15_088("BT15-088") {
        RETURN_RED_DIGIMON: PromptRef (
            "Choose 1 red Digimon card in your trash to return to the hand",
                "手札に戻す自分のトラッシュの赤のデジモンを1枚選ぶ",
                "選擇要放回手牌的 1 張我方廢卡區紅色數碼寶貝",
                "选择要放回手牌的 1 张我方废弃区红色数码宝贝",
        ),
    }
    bt15_089("BT15-089") {
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon within the DP cap to delete",
                "消滅させる、DP上限以下の相手のデジモンを1体選ぶ",
                "選擇要消滅的 1 隻DP值在此效果上限以下的對方數碼寶貝",
                "选择要消灭的 1 只DP不高于此效果上限的对方数码宝贝",
        ),
    }
    bt15_090("BT15-090") {
        BOUNCE_LE4: PromptRef (
            "Choose 1 of your opponent's level 4 or lower Digimon to return to the hand",
                "手札に戻す相手のLv.4以下のデジモンを1体選ぶ",
                "選擇要放回手牌的 1 隻對方 Lv.4以下數碼寶貝",
                "选择要放回到其手牌的 1 只对方等级不高于Lv.4的数码宝贝",
        ),
        BOUNCE_LOWEST: PromptRef (
            "Choose 1 of your opponent's lowest-level Digimon to return to the hand",
                "手札に戻す、最もLv.の低い相手のデジモンを1体選ぶ",
                "選擇要放回手牌的 1 隻 Lv.最低的對方數碼寶貝",
                "选择要放回到其手牌的 1 只 Lv.最低的对方数码宝贝",
        ),
    }
    bt15_091("BT15-091") {
        SEC_PLAY_GATE: PromptRef (
            "Play 1 [Gabumon] from your hand or trash without paying the cost?",
                "手札かトラッシュから[ガブモン]を1枚、コストを支払わずに登場させる？",
                "從手牌或廢卡區不需耗費消耗值登場 1 張「加布獸」？",
                "从手牌或废弃区不支付费用登场 1 张“加布兽”？",
        ),
        MAIN_GATE: PromptRef (
            "Place 1 [Garurumon] and 1 [WereGarurumon] from your trash as the bottom digivolution cards of 1 of your [Gabumon]?",
                "トラッシュから[ガルルモン]1枚と[ワーガルルモン]1枚を自分の[ガブモン]の進化元の一番下に置く？",
                "從廢卡區將 1 張「加魯魯獸」與 1 張「獸人加魯魯」置於我方1隻「加布獸」的進化元最下面？",
                "从废弃区将 1 张“加鲁鲁兽”与 1 张“狼人加鲁鲁兽”置于我方1只“加布兽”的进化源最下方？",
        ),
        GABUMON_PICK: PromptRef (
            "Choose 1 of your [Gabumon] to place the cards under",
                "カードを進化元の一番下に置く自分の[ガブモン]を1体選ぶ",
                "選擇要將卡片置於其進化元最下面的我方「加布獸」",
                "选择要将卡牌置于其进化源最下方的我方“加布兽”",
        ),
    }
    bt15_092("BT15-092") {
        SEARCH_GATE: PromptRef (
            "Play 1 yellow level 4 or lower Digimon card from your security stack without paying the cost?",
                "自分のセキュリティから黄のLv.4以下のデジモンカードを1枚、コストを支払わずに登場させる？",
                "從我方安全區中不需耗費消耗值登場 1 張黃色Lv.4以下的數碼寶貝卡？",
                "从我方安防区中不支付费用登场 1 张等级不高于Lv.4的黄色数码宝贝卡牌？",
        ),
        SEARCH_PICK: PromptRef (
            "Choose 1 yellow level 4 or lower Digimon card from your security stack to play without paying the cost",
                "コストを支払わずに登場させる、自分のセキュリティの黄のLv.4以下のデジモンカードを1枚選ぶ",
                "選擇要不需耗費消耗值登場的我方安全區中黃色Lv.4以下的數碼寶貝卡",
                "选择要不支付费用登场的我方安防区中等级不高于Lv.4的黄色数码宝贝卡牌",
        ),
    }
    bt15_093("BT15-093") {
        FIRST_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to give -6000 DP for the turn",
                "このターンDPを-6000する相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝，使其這個回合 DP值-6000",
                "选择 1 只对方数码宝贝，使其本回合 DP-6000",
        ),
        TOP_BOTTOM: PromptRef (
            "Trash the TOP or the BOTTOM card of your security stack?",
                "自分のセキュリティを上か下から、どちらから破棄する？",
                "廢除安全區上面還是下面的 1 張卡片？",
                "丢弃安防区最上方还是最下方的 1 张卡牌？",
        ),
        MODE_TOP: PromptRef (
            "Top", "上から破棄", "從上面廢除", "从最上方丢弃",
        ),
        MODE_BOTTOM: PromptRef (
            "Bottom", "下から破棄", "從下面廢除", "从最下方丢弃",
        ),
        SECOND_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to give -6000 DP for the turn",
                "このターンDPを-6000する相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝，使其這個回合 DP值-6000",
                "选择 1 只对方数码宝贝，使其本回合 DP-6000",
        ),
    }
    bt15_094("BT15-094") {
        SUSPEND_PICK: PromptRef (
            "Choose 1 level 6 or lower Digimon to suspend",
                "レストさせるLv.6以下のデジモンを1体選ぶ",
                "選擇要使其休息的 1 隻Lv.6 以下數碼寶貝",
                "选择要转换为休息状态的 1 只等级不高于 Lv.6 的数码宝贝",
        ),
        BUFF_PICK: PromptRef (
            "Choose 1 of your [Insectoid] Digimon to get +3000 DP until the end of your opponent's turn",
                "相手のターン終了までDP+3000する特徴に[昆虫型]を持つ自分のデジモンを1体選ぶ",
                "選擇 1 隻我方擁有「昆蟲型」特徵的數碼寶貝，使其至對方回合結束DP值+3000",
                "选择 1 只我方拥有“昆虫型”特征的数码宝贝，使其至对方的回合结束DP+3000",
        ),
    }
    bt15_095("BT15-095") {
        SUSPEND_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to suspend",
                "レストさせる相手のデジモンを1体選ぶ",
                "選擇要使其休息的 1 隻對方數碼寶貝",
                "选择要转换为休息状态的 1 只对方数码宝贝",
        ),
        GRANT_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to gain \"[On Deletion] Trash the top card of your security stack\" until the end of your opponent's turn",
                "相手のターン終了まで、「【消滅時】自分のセキュリティを上から1枚破棄する。」の効果を与える相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝，在對方回合結束前使其獲得「【消滅時】從我方安全區最上面廢除1張卡片。」的效果",
                "选择 1 只对方数码宝贝，直到对方的回合结束为止使其获得“【消灭时】丢弃我方安防区最上方的1张卡牌。”效果",
        ),
    }
    bt15_096("BT15-096") {
        GROUP_MACHINE_CYBORG_ADD: HeadingRef (
            "card with the [Machine] or [Cyborg] trait",
                "特徴に「マシーン型」/「サイボーグ型」を持つカード",
                "擁有「機械型」/「生化型」特徵的卡片",
                "拥有“机械型”/“改造型”特征的卡牌",
        ),
        GROUP_MACHINE_CYBORG_TRASH: HeadingRef (
            "card with the [Machine] or [Cyborg] trait",
                "特徴に「マシーン型」/「サイボーグ型」を持つカード",
                "擁有「機械型」/「生化型」特徵的卡片",
                "拥有“机械型”/“改造型”特征的卡牌",
        ),
        ADD_PICK: PromptRef (
            "Choose 1 revealed card with the [Machine] or [Cyborg] trait to add to your hand",
                "オープンしたカードから手札に加える、特徴に[マシーン型]/[サイボーグ型]を持つカードを1枚選ぶ",
                "從翻開的卡片中選 1 張擁有「機械型」/「生化型」特徵的卡片加入手牌",
                "从翻开的卡牌中选 1 张拥有“机械型”/“改造型”特征的卡牌加入手牌",
        ),
        TRASH_PICK: PromptRef (
            "Choose 1 revealed card with the [Machine] or [Cyborg] trait to trash",
                "オープンしたカードから破棄する、特徴に[マシーン型]/[サイボーグ型]を持つカードを1枚選ぶ",
                "從翻開的卡片中選 1 張擁有「機械型」/「生化型」特徵的卡片廢除",
                "从翻开的卡牌中选 1 张拥有“机械型”/“改造型”特征的卡牌丢弃",
        ),
        DELAY_GATE: PromptRef (
            "Trash [Supreme Connection!] to play 1 level 5 or higher Digimon card with the [Machine] or [Cyborg] trait from your hand with the play cost reduced by 3?",
                "「至高のコネクション！！」を破棄し、自分の手札から特徴に[マシーン型]/[サイボーグ型]を持つLv.5以上のデジモンカードを1枚、登場コスト-3で登場させる？",
                "廢除「至高的關聯!!」，從我方手牌以登場消耗值-3登場 1 張擁有「機械型」/「生化型」特徵 Lv.5以上的數碼寶貝卡？",
                "丢弃“至高的连接！！”，从我方手牌以登场费用-3登场 1 张拥有“机械型”/“改造型”特征且 Lv.5或更高等级的数码宝贝卡牌？",
        ),
        DELAY_PICK: PromptRef (
            "Choose the level 5 or higher Digimon card with the [Machine] or [Cyborg] trait in your hand to play (play cost reduced by 3)",
                "登場させる手札の特徴に[マシーン型]/[サイボーグ型]を持つLv.5以上のデジモンカードを1枚選ぶ（登場コスト-3）",
                "選擇要登場的手牌中擁有「機械型」/「生化型」特徵 Lv.5以上的數碼寶貝卡（登場消耗值-3）",
                "选择要登场的手牌中拥有“机械型”/“改造型”特征且 Lv.5或更高等级的数码宝贝卡牌（登场费用-3）",
        ),
    }
    bt15_097("BT15-097") {
        COST_GATE: PromptRef (
            "Trash 1 Digimon card with the [Machine], [Cyborg], or [SoC] trait from your hand to delete an opponent's lowest-cost Digimon or Tamer?",
                "手札の特徴に「マシーン型」/「サイボーグ型」/「SoC」を持つデジモンを1枚破棄し、相手の登場コストが最も低いデジモンかテイマーを1体消滅させる？",
                "廢除手牌中 1 張擁有「機械型」/「生化型」/「SoC」特徵的數碼寶貝，消滅 1 隻對方登場消耗值最低的數碼寶貝或馴獸師？",
                "丢弃手牌中 1 张拥有“机械型”/“改造型”/“SoC”特征的数码宝贝，消灭 1 只对方登场费用最低的数码宝贝或驯兽师？",
        ),
        TRASH_PICK: PromptRef (
            "Choose 1 Digimon card with the [Machine], [Cyborg], or [SoC] trait in your hand to trash",
                "破棄する手札の特徴に「マシーン型」/「サイボーグ型」/「SoC」を持つデジモンを1枚選ぶ",
                "選擇要廢除的 1 張手牌中擁有「機械型」/「生化型」/「SoC」特徵的數碼寶貝",
                "选择要丢弃的 1 张手牌中拥有“机械型”/“改造型”/“SoC”特征的数码宝贝",
        ),
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's lowest-play-cost Digimon or Tamers to delete",
                "消滅する、登場コストが最も低い相手のデジモンかテイマーを1体選ぶ",
                "選擇要消滅的 1 隻對方登場消耗值最低的數碼寶貝或馴獸師",
                "选择要消灭的 1 只对方登场费用最低的数码宝贝或驯兽师",
        ),
    }
    bt15_098("BT15-098") {
        DELETE_GATE: PromptRef (
            "Delete 1 of your Digimon to optionally play 1 [Myotismon] from your trash without paying the cost, then place this card in the battle area?",
                "自分のデジモンを1体消滅させ、自分のトラッシュから「ヴァンデモン」を1枚コストを支払わずに登場させてもよく、その後このカードをバトルエリアに置く？",
                "消滅我方 1 隻數碼寶貝，之後可從我方廢卡區中不需耗費消耗值登場 1 張「吸血魔獸」，再將此卡片放置在戰鬥區？",
                "消灭我方 1 只数码宝贝，之后可以从我方废弃区中不支付费用登场 1 张“吸血魔兽”，再将此卡牌置于战斗区？",
        ),
        DELETE_PICK: PromptRef (
            "Choose 1 of your Digimon to delete (the cost)",
                "消滅させる自分のデジモンを1体選ぶ（コスト）",
                "選擇要消滅的我方 1 隻數碼寶貝（代價）",
                "选择要消灭的我方 1 只数码宝贝（代价）",
        ),
        DELAY_GATE: PromptRef (
            "Trash [Mist Barrier] to play 1 [VenomMyotismon] from your trash without paying the cost?",
                "「霧の結界」を破棄し、自分のトラッシュから「ヴェノムヴァンデモン」を1枚、コストを支払わずに登場させる？",
                "廢除「霧的結界」，從我方廢卡區中不需耗費消耗值登場 1 張「究極吸血魔獸」？",
                "丢弃“雾之结界”，从我方废弃区中不支付费用登场 1 张“怨毒吸血魔兽”？",
        ),
        DELAY_PICK: PromptRef (
            "Choose 1 [VenomMyotismon] in your trash to play without paying the cost",
                "コストを支払わずに登場させる、自分のトラッシュの「ヴェノムヴァンデモン」を1枚選ぶ",
                "選擇要不需耗費消耗值登場的我方廢卡區中的「究極吸血魔獸」",
                "选择要不支付费用登场的我方废弃区中的“怨毒吸血魔兽”",
        ),
    }
    bt15_099("BT15-099") {
        COST_GATE: PromptRef (
            "Trash 1 Digimon card in your hand to delete an opponent's Digimon of equal or lower level?",
                "自分の手札のデジモンカードを1枚破棄し、そのカードのLv.以下の相手のデジモンを1体消滅させる？",
                "廢除我方手牌中 1 張數碼寶貝卡，消滅 1 隻 Lv.低於等於該卡片 Lv.的對方數碼寶貝？",
                "丢弃我方手牌中 1 张数码宝贝卡牌，消灭 1 只等级不高于该卡牌 Lv.的对方数码宝贝？",
        ),
        TRASH_PICK: PromptRef (
            "Choose 1 Digimon card in your hand to trash (its level bounds the deletion)",
                "破棄する手札のデジモンカードを1枚選ぶ（そのLv.が消滅の上限）",
                "選擇要廢除的 1 張手牌數碼寶貝卡（其Lv.為消滅上限）",
                "选择要丢弃的 1 张手牌数码宝贝卡牌（其Lv.为消灭上限）",
        ),
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon at or below the trashed card's level to delete",
                "消滅させる、破棄したカードのLv.以下の相手のデジモンを1体選ぶ",
                "選擇要消滅的、Lv.低於等於已廢除卡片 Lv.的對方數碼寶貝 1 隻",
                "选择要消灭的、等级不高于被丢弃卡牌 Lv.的对方数码宝贝 1 只",
        ),
    }
    bt15_100("BT15-100") {
        MAIN_GATE: PromptRef (
            "Trash 1 card in your hand to delete 1 of your opponent's level 4 Digimon and 1 of their level 6 Digimon?",
                "手札を1枚破棄し、相手のLv.4とLv.6のデジモンを1体ずつ消滅させる？",
                "廢除手牌中1張卡片，消滅對方各 1 隻Lv.4 與Lv.6 數碼寶貝？",
                "丢弃手牌中1张卡牌，消灭对方各 1 只Lv.4 与Lv.6 数码宝贝？",
        ),
        TRASH_GATE: PromptRef (
            "Return this card to the bottom of your deck to delete 1 of your opponent's level 4 Digimon and 1 of their level 6 Digimon?",
                "このカードをデッキの下に戻して、相手のLv.4とLv.6のデジモンを1体ずつ消滅させる？",
                "將此卡放回卡組下面，消滅對方各 1 隻Lv.4 與Lv.6 數碼寶貝？",
                "将此卡牌放回卡组最下方，消灭对方各 1 只Lv.4 与Lv.6 数码宝贝？",
        ),
        TRASH_HAND_PICK: PromptRef (
            "Choose 1 card in your hand to trash",
                "破棄する手札を1枚選ぶ",
                "選擇要廢除的 1 張手牌",
                "选择要丢弃的 1 张手牌",
        ),
        DELETE_LV4: PromptRef (
            "Choose 1 of your opponent's level 4 Digimon to delete",
                "消滅する相手のLv.4のデジモンを1体選ぶ",
                "選擇要消滅的 1 隻對方Lv.4 數碼寶貝",
                "选择要消灭的 1 只对方Lv.4 数码宝贝",
        ),
        DELETE_LV6: PromptRef (
            "Choose 1 of your opponent's level 6 Digimon to delete",
                "消滅する相手のLv.6のデジモンを1体選ぶ",
                "選擇要消滅的 1 隻對方Lv.6 數碼寶貝",
                "选择要消灭的 1 只对方Lv.6 数码宝贝",
        ),
    }
    bt15_101("BT15-101") {
        CANT_SUSPEND_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon or Tamers: it can't suspend until the end of their turn",
                "相手のターン終了までレストできない相手のデジモンかテイマーを1体選ぶ",
                "選擇 1 隻對方數碼寶貝或馴獸師：在對方回合結束前無法休息",
                "选择 1 只对方数码宝贝或 1 张驯兽师：直到对方的回合结束为止无法转换为休息状态",
        ),
        UNSUSPEND_SELF_GATE: PromptRef (
            "This Digimon became suspended: unsuspend it?",
                "このデジモンがレストした：アクティブにする？",
                "此數碼寶貝已休息：將其置為活動狀態？",
                "此数码宝贝已处于休息状态：将其转换为活跃状态？",
        ),
    }
    bt15_102("BT15-102") {
        WOULD_PLAY_PICK: PromptRef (
            "Choose 1 card with the [Dark Masters] trait and a different name (play cost -4), or finish",
                "名称の異なる、特徴に[ダークマスターズ]を持つカードを1枚選ぶ（登場コスト-4）、または終了",
                "選1張擁有「黑暗四天王」特徵、名稱不同的卡片（登場消耗值-4），或結束",
                "选1张拥有“黑暗四天王”特征且名称不同的卡牌（登场费用-4），或结束",
        ),
        EOT_GATE: PromptRef (
            "Place 1 level 6 or lower card from your trash as this Digimon's bottom digivolution card?",
                "自分のトラッシュのLv.6以下のカード1枚を、このデジモンの進化元の下に置く？",
                "將我方廢卡區 1 張 Lv.6以下的卡片放置在此數碼寶貝的進化元下面？",
                "将我方废弃区 1 张等级不高于Lv.6的卡牌置于此数码宝贝的进化源最下方？",
        ),
        EOT_PICK: PromptRef (
            "Choose a level 6 or lower card in your trash to place as the bottom digivolution card",
                "このデジモンの進化元の下に置く、自分のトラッシュのLv.6以下のカードを1枚選ぶ",
                "選擇要放置在此數碼寶貝進化元下面的、我方廢卡區 Lv.6以下的卡片 1 張",
                "选择要置于此数码宝贝进化源最下方的、我方废弃区等级不高于Lv.6的卡牌 1 张",
        ),
    }
    bt16_001("BT16-001") {
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with 2000 DP or less to delete",
                "消滅させる相手のDP2000以下のデジモンを1体選ぶ",
                "選擇要消滅的 DP值 2000 以下的對方數碼寶貝",
                "选择要消灭的 DP不高于 2000 的对方数码宝贝",
        ),
    }
    bt16_006("BT16-006") {
        COST_GATE: PromptRef (
            "Trash 1 card in your hand to gain 1 memory?",
                "手札を1枚破棄して、メモリー+1？",
                "廢除我方 1 張手牌，記憶體+1？",
                "丢弃我方 1 张手牌，并使内存值+1？",
        ),
        COST_PICK: PromptRef (
            "Choose 1 card in your hand to trash",
                "破棄する手札を1枚選ぶ",
                "選擇要廢除的 1 張手牌",
                "选择要丢弃的 1 张手牌",
        ),
    }
    bt16_007("BT16-007") {
        SUSPEND_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to suspend",
                "レストさせる相手のデジモンを1体選ぶ",
                "選擇要使其休息的 1 隻對方數碼寶貝",
                "选择要转换为休息状态的 1 只对方数码宝贝",
        ),
    }
    bt16_008("BT16-008") {
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with 3000 DP or less to delete",
                "消滅させるDP3000以下の相手のデジモンを1体選ぶ",
                "選擇要消滅的對方 1 隻DP值3000以下的數碼寶貝",
                "选择要消灭的对方 1 只DP不高于3000的数码宝贝",
        ),
        SUSPEND_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to suspend",
                "レストさせる相手のデジモンを1体選ぶ",
                "選擇要使其休息的 1 隻對方數碼寶貝",
                "选择要转换为休息状态的 1 只对方数码宝贝",
        ),
    }
    bt16_009("BT16-009") {
        DEBUFF_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to get -3000 DP for the turn",
                "このターンDP-3000する相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝，這個回合 DP值-3000",
                "选择 1 只对方数码宝贝，本回合 DP-3000",
        ),
    }
    bt16_010("BT16-010") {
        DELETE_SELF_GATE: PromptRef (
            "Delete this Digimon to delete 1 of your opponent's Digimon with the lowest DP?",
                "このデジモンを消滅させることで、DPが一番低い相手のデジモン1体を消滅させる？",
                "消滅此數碼寶貝，消滅 DP值最低的對方數碼寶貝 1 隻？",
                "消灭此数码宝贝，消灭 DP 最低的对方数码宝贝 1 只？",
        ),
        DELETE_LOWEST_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with the lowest DP to delete",
                "消滅させる、DPが一番低い相手のデジモンを1体選ぶ",
                "選擇要消滅的 DP值最低的1隻對方數碼寶貝",
                "选择要消灭的 DP 最低的 1 只对方数码宝贝",
        ),
        PLAY_GATE: PromptRef (
            "Play 1 [Loogamon] or [Eiji Nagasumi] from your trash without paying the cost?",
                "コストを支払わず、トラッシュの[ルガモン]か[永住瑛士]を1枚登場させる？",
                "不需耗費消耗值，從廢卡區登場 1 張「魔狼獸」或「永住瑛士」？",
                "不支付费用，从废弃区登场 1 张“小狼兽”或“永住瑛士”？",
        ),
    }
    bt16_011("BT16-011") {
        RETURN_PICK: PromptRef (
            "Choose 1 red Digimon card in your trash to return to the hand",
                "手札に戻す、自分のトラッシュの赤のデジモンカードを1枚選ぶ",
                "選擇我方廢卡區中 1 張紅色數碼寶貝卡放回手牌",
                "选择我方废弃区中 1 张红色数码宝贝卡牌放回到手牌中",
        ),
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with DP ≤ this Digimon's DP to delete",
                "消滅させる、このデジモンのDP以下の相手のデジモンを1体選ぶ",
                "選擇要消滅的對方 1 隻DP值低於等於此數碼寶貝DP值的數碼寶貝",
                "选择要消灭的对方 1 只DP不高于此数码宝贝DP的数码宝贝",
        ),
        RUSH_PICK: PromptRef (
            "Choose 1 of your Digimon to gain ＜Rush＞ for the turn",
                "このターン≪速攻≫を得る自分のデジモンを1体選ぶ",
                "選擇 1 隻我方數碼寶貝，這個回合獲得《速攻》",
                "选择 1 只我方数码宝贝，本回合获得《速攻》",
        ),
    }
    bt16_012("BT16-012") {
        DEBUFF_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to get -7000 DP until the end of their turn",
                "相手のターン終了までDPを-7000する相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝，在對方回合結束前 DP值-7000",
                "选择 1 只对方数码宝贝，直到对方的回合结束为止 DP-7000",
        ),
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with 4000 DP or less to delete",
                "消滅させる相手のDP4000以下のデジモンを1体選ぶ",
                "選擇要消滅的 1 隻對方 DP值4000以下數碼寶貝",
                "选择要消灭的 1 只对方 DP不高于4000的数码宝贝",
        ),
    }
    bt16_013("BT16-013") {
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's 8000 DP or lower Digimon to delete",
                "消滅させる相手のDP8000以下のデジモンを1体選ぶ",
                "選擇要消滅的 1 隻對方 DP值 8000 以下的數碼寶貝",
                "选择要消灭的 1 只对方 DP不高于 8000 的数码宝贝",
        ),
    }
    bt16_014("BT16-014") {
        OPTION_GATE: PromptRef (
            "Use 1 [God Flame] or 1 Option card with the [Four Great Dragons] trait from your hand without paying the cost?",
                "自分の手札から、「ゴッドフレイム」か特徴に「四大竜」を持つオプションカード1枚をコストを支払わずに使用する？",
                "不需耗費消耗值，使用我方手牌中 1 張「神之烈焰」或擁有「四大龍」特徵的行動卡？",
                "不支付费用，使用我方手牌中 1 张“神之烈焰”或拥有“四大龙”特征的选项卡牌？",
        ),
        OPTION_PICK: PromptRef (
            "Choose 1 [God Flame] or 1 Option card with the [Four Great Dragons] trait from your hand to use without paying the cost",
                "自分の手札から、コストを支払わずに使用する「ゴッドフレイム」か特徴に「四大竜」を持つオプションカード1枚を選ぶ",
                "選擇要不需耗費消耗值使用的我方手牌中 1 張「神之烈焰」或擁有「四大龍」特徵的行動卡",
                "选择要不支付费用使用的我方手牌中 1 张“神之烈焰”或拥有“四大龙”特征的选项卡牌",
        ),
    }
    bt16_015("BT16-015") {
        PLAY_GATE: PromptRef (
            "Play 1 red Digimon card (11000 DP or less, with [Avian], [Bird], [Beast], [Animal] or [Sovereign], other than [Sea Animal], in one of its traits) from your hand without paying the cost?",
                "コストを支払わず、手札の特徴に「鳥」/「獣」を含む赤のDP11000以下のデジモンカード1枚を登場させる？",
                "不需耗費消耗值，從我方手牌登場 1 張含有「鳥」/「獸」特徵、紅色 DP值11000以下的數碼寶貝卡？",
                "不支付费用，从手牌登场 1 张特征中包含“鸟”/“兽”且DP不高于11000的红色数码宝贝卡牌？",
        ),
        PLAY_PICK: PromptRef (
            "Choose the red Digimon card (11000 DP or less, with [Avian], [Bird], [Beast], [Animal] or [Sovereign], other than [Sea Animal], in one of its traits) to play without paying the cost",
                "コストを支払わずに登場させる、特徴に「鳥」/「獣」を含む赤のDP11000以下のデジモンカードを1枚選ぶ",
                "選擇要不需耗費消耗值登場的、含有「鳥」/「獸」特徵紅色 DP值11000以下的數碼寶貝卡",
                "选择要不支付费用登场的、特征中包含“鸟”/“兽”且 DP不高于11000的红色数码宝贝卡牌",
        ),
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon (DP ≤ the played Digimon's DP) to delete",
                "この効果で登場したデジモンのDP以下の相手のデジモンを1体選んで消滅させる",
                "選擇 1 隻 DP值低於等於以此效果登場的數碼寶貝 DP值的對方數碼寶貝消滅",
                "选择 1 只 DP不高于通过此效果登场的数码宝贝 DP的对方数码宝贝消灭",
        ),
    }
    bt16_016("BT16-016") {
        DV_GATE: PromptRef (
            "Have 1 of your Digimon digivolve into a level 4 Digimon card with the [Angel] or [Free] trait in your hand with the digivolution cost reduced by 1?",
                "自分のデジモン1体を、手札の特徴に[天使型]か[フリー]を持つLv.4のデジモンカードに、支払う進化コストを1減らして進化させる？",
                "使我方1隻數碼寶貝進化成手牌中擁有「天使型」/「自由種」特徵Lv.4的數碼寶貝卡，需耗費的進化消耗值減少1？",
                "将我方1只数码宝贝进化成手牌中拥有“天使型”/“自由”特征的Lv.4数码宝贝卡牌，需支付的进化费用减少1？",
        ),
        DV_SOURCE_PICK: PromptRef (
            "Choose 1 of your Digimon to digivolve",
                "進化させる自分のデジモンを1体選ぶ",
                "選擇要進化的我方 1 隻數碼寶貝",
                "选择要进化的我方 1 只数码宝贝",
        ),
        DV_TARGET_PICK: PromptRef (
            "Choose the level 4 Digimon card with the [Angel] or [Free] trait in your hand to digivolve into",
                "進化先の手札の特徴に[天使型]か[フリー]を持つLv.4のデジモンカードを1枚選ぶ",
                "選擇進化成的手牌中擁有「天使型」/「自由種」特徵Lv.4的數碼寶貝卡",
                "选择进化成的手牌中拥有“天使型”/“自由”特征的Lv.4数码宝贝卡牌",
        ),
        TRASH_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to trash its top digivolution card",
                "上の進化元カードを破棄する相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝，廢除其最上面的進化元卡",
                "选择 1 只对方数码宝贝，丢弃其最上方的进化源卡",
        ),
    }
    bt16_018("BT16-018") {
        IMMUNE_PICK: PromptRef (
            "Choose 1 of your Digimon: it can't be deleted in battle until the end of your opponent's turn",
                "自分のデジモンを1体選ぶ：相手のターン終了までバトルでは消滅しない",
                "選擇我方 1 隻數碼寶貝：在對方回合結束前，在對戰中不會消滅",
                "选择我方 1 只数码宝贝：直到对方的回合结束为止，在战斗中不会被消灭",
        ),
    }
    bt16_019("BT16-019") {
        UNSUSPEND_PICK: PromptRef (
            "Choose 1 of your level 4 or lower Digimon to unsuspend",
                "アクティブにするLv.4以下の自分のデジモンを1体選ぶ",
                "選擇要置為活動狀態的 1 隻Lv.4 以下的我方數碼寶貝",
                "选择要转换为活跃状态的 1 只等级不高于 Lv.4 的我方数码宝贝",
        ),
        TRASH_DV_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to trash its top digivolution card",
                "進化元を上から1枚破棄する相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝，廢除其最上面的1張進化元卡",
                "选择 1 只对方数码宝贝，丢弃其最上方的 1 张进化源卡",
        ),
    }
    bt16_021("BT16-021") {
        TRASH_DV_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to trash its top digivolution card",
                "進化元を上から1枚破棄する相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝，從最上面廢除其 1 張進化元卡",
                "选择 1 只对方数码宝贝，丢弃其最上方的 1 张进化源",
        ),
        RESTRICT_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with no digivolution cards: it can't attack or block until the end of their turn",
                "進化元のない相手のデジモンを1体選ぶ（相手のターン終了までアタックもブロックもできない）",
                "選擇 1 隻沒有進化元的對方數碼寶貝：直到對方回合結束不能攻擊或格擋",
                "选择 1 只没有进化源的对方数码宝贝：直到对方的回合结束不能攻击或阻挡",
        ),
    }
    bt16_022("BT16-022") {
        TARGET_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to trash 1 of its digivolution cards",
                "進化元を1枚破棄する相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝，廢除其 1 張進化元卡",
                "选择 1 只对方数码宝贝，丢弃其 1 张进化源卡",
        ),
        SECA_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with no digivolution cards to gain ＜Security A. -1＞ until the end of their turn",
                "進化元のない相手のデジモンを1体選び≪Sアタック-1≫を与える（相手のターン終了まで）",
                "選擇 1 隻沒有進化元的對方數碼寶貝獲得《S攻擊-1》（直到對方回合結束）",
                "选择 1 只没有进化源的对方数码宝贝获得《安防攻击-1》（直到对方的回合结束）",
        ),
    }
    bt16_023("BT16-023") {
        PULSEMON_EOA_GATE: PromptRef (
            "Trash the top card of your security stack to unsuspend this Digimon?",
                "自分のセキュリティを上から1枚破棄して、このデジモンをアクティブにする？",
                "從我方安全區最上面廢除 1 張卡片，將此數碼寶貝置為活動狀態？",
                "丢弃我方安防区最上方的 1 张卡牌，将此数码宝贝转换为活跃状态？",
        ),
        UNSUSPEND_YOURS: PromptRef (
            "Choose 1 of your Digimon to unsuspend",
                "アクティブにする自分のデジモンを1体選ぶ",
                "選擇我方 1 隻數碼寶貝置為活動狀態",
                "选择我方 1 只数码宝贝转换为活跃状态",
        ),
        RETURN_OPP: PromptRef (
            "Choose 1 of your opponent's level 4 or lower Digimon to return to the bottom of the deck",
                "デッキの下に戻す相手のLv.4以下のデジモンを1体選ぶ",
                "選擇對方 1 隻 Lv.4 以下的數碼寶貝放回卡組下面",
                "选择对方 1 只等级不高于 Lv.4 的数码宝贝放回到其卡组最下方",
        ),
    }
    bt16_024("BT16-024") {
        DIGIVOLVE_GATE: PromptRef (
            "Digivolve this Digimon into a Digimon card with the [Angel] or [Three Great Angels] trait in your security stack (digivolution cost −2)?",
                "自分のセキュリティの特徴に[天使型]/[三大天使]を持つデジモンカードに、進化コスト-2でこのデジモンを進化させる？",
                "將此數碼寶貝進化成我方安全區中 1 張擁有「天使型」/「三大天使」特徵的數碼寶貝卡（進化消耗值-2）？",
                "将此数码宝贝进化成我方安防区中 1 张拥有“天使型”/“三大天使”特征的数码宝贝卡牌（进化费用-2）？",
        ),
        SOURCE_PICK: PromptRef (
            "Choose which of your Digimon digivolves",
                "進化する自分のデジモンを1体選ぶ",
                "選擇要進化的數碼寶貝",
                "选择要进化的数码宝贝",
        ),
        DIGIVOLVE_PICK: PromptRef (
            "Choose the Digimon card with the [Angel] or [Three Great Angels] trait in your security stack to digivolve into",
                "進化先の自分のセキュリティの特徴に[天使型]/[三大天使]を持つデジモンカードを選ぶ",
                "選擇要進化成的我方安全區中擁有「天使型」/「三大天使」特徵的數碼寶貝卡",
                "选择要进化成的我方安防区中拥有“天使型”/“三大天使”特征的数码宝贝卡牌",
        ),
        PLACE_PICK: PromptRef (
            "Choose 1 Digimon card with the [Angel], [Archangel] or [Three Great Angels] trait in your hand to place at the bottom of your security stack",
                "自分のセキュリティの下に置く、手札の特徴に[天使型]/[大天使型]/[三大天使]を持つデジモンカードを1枚選ぶ",
                "選擇要放置在我方安全區下面的、手牌中 1 張擁有「天使型」/「大天使型」/「三大天使」特徵的數碼寶貝卡",
                "选择要置于我方安防区最下方的、手牌中 1 张拥有“天使型”/“大天使型”/“三大天使”特征的数码宝贝卡牌",
        ),
    }
    bt16_025("BT16-025") {
        SUSPEND_PICK: PromptRef (
            "Choose 1 of your opponent's unsuspended Digimon to suspend",
                "レストさせる相手のアクティブ状態のデジモンを1体選ぶ",
                "選擇要使其休息的 1 隻對方活動狀態數碼寶貝",
                "选择要转换为休息状态的 1 只对方活跃状态数码宝贝",
        ),
    }
    bt16_026("BT16-026") {
        DEDIGIVOLVE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to ＜De-Digivolve 2＞",
                "≪退化2≫する相手のデジモンを1体選ぶ",
                "選擇要進行《退化2》的 1 隻對方數碼寶貝",
                "选择要进行《退化2》的 1 只对方数码宝贝",
        ),
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with 1 or fewer digivolution cards to delete",
                "消滅させる、進化元が1枚以下の相手のデジモンを1体選ぶ",
                "選擇要消滅的對方 1 隻進化元卡張數在 1 張以下的數碼寶貝",
                "选择要消灭的对方 1 只进化源张数不多于 1 张的数码宝贝",
        ),
    }
    bt16_027("BT16-027") {
        RETURN_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with as many or fewer digivolution cards as this Digimon to return to the bottom of the deck",
                "デッキの下に戻す、進化元の枚数がこのデジモン以下の相手のデジモンを1体選ぶ",
                "選擇要放回卡組下面的、進化元卡張數少於等於此數碼寶貝進化元卡張數的對方數碼寶貝 1 隻",
                "选择要放回到其卡组最下方的、进化源张数不多于此数码宝贝进化源张数的对方数码宝贝 1 只",
        ),
        RETURN_SUSPENDED_PICK: PromptRef (
            "Choose 1 of your opponent's suspended Digimon to return to the bottom of the deck",
                "デッキの下に戻す相手のレストしたデジモンを1体選ぶ",
                "選擇要放回卡組下面的對方休息狀態數碼寶貝 1 隻",
                "选择要放回到其卡组最下方的对方休息状态数码宝贝 1 只",
        ),
    }
    bt16_028("BT16-028") {
        CANT_UNSUSPEND_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon or Tamers: it can't unsuspend until the end of their turn",
                "相手のターン終了までアクティブにならない相手のデジモンかテイマーを1体選ぶ",
                "選擇 1 隻對方數碼寶貝或馴獸師：直到對方回合結束無法為活動狀態",
                "选择 1 只对方数码宝贝或驯兽师：直到对方的回合结束无法转换为活跃状态",
        ),
        SUSPEND_GATE: PromptRef (
            "Suspend 1 of your opponent's Digimon or Tamers to unsuspend 1 of your Digimon?",
                "相手のデジモンかテイマーを1体レストさせて、自分のデジモンを1体アクティブにする？",
                "使對方 1 隻數碼寶貝或馴獸師休息，將我方 1 隻數碼寶貝置為活動狀態？",
                "将对方 1 只数码宝贝或驯兽师转换为休息状态，将我方 1 只数码宝贝转换为活跃状态？",
        ),
        SUSPEND_COST_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon or Tamers to suspend",
                "レストさせる相手のデジモンかテイマーを1体選ぶ",
                "選擇要使其休息的對方數碼寶貝或馴獸師 1 隻",
                "选择要转换为休息状态的对方数码宝贝或驯兽师 1 只",
        ),
        UNSUSPEND_PICK: PromptRef (
            "Choose 1 of your Digimon to unsuspend",
                "アクティブにする自分のデジモンを1体選ぶ",
                "選擇要置為活動狀態的我方數碼寶貝 1 隻",
                "选择要转换为活跃状态的我方数码宝贝 1 只",
        ),
        FM_DIGIVOLVE_GATE: PromptRef (
            "Digivolve this Digimon into [Imperialdramon: Fighter Mode] in your hand without paying the cost?",
                "コストを支払わず、このデジモンを手札の[インペリアルドラモン：ファイターモード]に進化させる？",
                "不需耗費消耗值，讓此數碼寶貝進化成手牌中的「帝皇龍甲獸：戰鬥型態」？",
                "不支付费用，让此数码宝贝进化成手牌中的“帝皇龙甲兽：战士形态”？",
        ),
        FM_DIGIVOLVE_PICK: PromptRef (
            "Choose the [Imperialdramon: Fighter Mode] in your hand to digivolve into",
                "進化先となる、手札の[インペリアルドラモン：ファイターモード]を選ぶ",
                "選擇要進化成的、手牌中的「帝皇龍甲獸：戰鬥型態」",
                "选择要进化成的、手牌中的“帝皇龙甲兽：战士形态”",
        ),
    }
    bt16_029("BT16-029") {
        GROUP_LIGHT_FANG: HeadingRef (
            "[Light Fang] trait card",
                "特徴に「ライトファング」を持つカード",
                "擁有「光之牙」特徵的卡片",
                "拥有“光之牙”特征的卡牌",
        ),
        GROUP_NIGHT_CLAW_OR_2COLOR: HeadingRef (
            "[Night Claw] trait or 1 2-color card",
                "特徴に「ナイトクロウ」を持つか2色のカード",
                "擁有「夜之鴉」特徵的卡片或2色卡片",
                "拥有“夜之爪”特征或2色的卡牌",
        ),
        ADD_LIGHT_FANG: PromptRef (
            "Add 1 revealed card with the [Light Fang] trait to your hand",
                "オープンしたカードから、特徴に「ライトファング」を持つカード1枚を手札に加える",
                "從翻開的卡片中將 1 張擁有「光之牙」特徵的卡片加入手牌",
                "从翻开的卡牌中将 1 张拥有“光之牙”特征的卡牌加入手牌",
        ),
        ADD_NIGHT_OR_2COLOR: PromptRef (
            "Add 1 revealed card with the [Night Claw] trait or 1 two-color card to your hand",
                "オープンしたカードから、特徴に「ナイトクロウ」を持つか2色のカード1枚を手札に加える",
                "從翻開的卡片中將 1 張擁有「夜之鴉」特徵的卡片或 1 張 2 色卡片加入手牌",
                "从翻开的卡牌中将 1 张拥有“夜之爪”特征或 2 色的卡牌加入手牌",
        ),
    }
    bt16_030("BT16-030") {
        DIGIVOLVE_GATE: PromptRef (
            "Digivolve 1 of your Digimon into a level 4 Digimon card with the [Holy Beast] or [Free] trait in your trash (digivolution cost -1)?",
                "自分のデジモン1体を、自分のトラッシュの特徴に[聖獣型]/[フリー]を持つLv.4のデジモンカードに進化コスト-1で進化させる？",
                "讓我方 1 隻數碼寶貝以進化消耗值-1進化成我方廢卡區中擁有「聖獸型」/「自由種」特徵 Lv.4的數碼寶貝卡？",
                "让我方 1 只数码宝贝以进化费用-1进化成我方废弃区中拥有“圣兽型”/“自由”特征的 Lv.4数码宝贝卡牌？",
        ),
        SOURCE_PICK: PromptRef (
            "Choose 1 of your Digimon to digivolve into a card in your trash",
                "トラッシュのカードに進化させる、自分のデジモンを1体選ぶ",
                "選擇要進化成廢卡區卡片的我方 1 隻數碼寶貝",
                "选择要进化成废弃区卡牌的我方 1 只数码宝贝",
        ),
        TARGET_PICK: PromptRef (
            "Choose the level 4 Digimon card with the [Holy Beast] or [Free] trait in your trash to digivolve into",
                "進化先となる、自分のトラッシュの特徴に[聖獣型]/[フリー]を持つLv.4のデジモンカードを選ぶ",
                "選擇要進化成的、我方廢卡區中擁有「聖獸型」/「自由種」特徵 Lv.4的數碼寶貝卡",
                "选择要进化成的、我方废弃区中拥有“圣兽型”/“自由”特征的 Lv.4数码宝贝卡牌",
        ),
    }
    bt16_031("BT16-031") {
        COST_GATE: PromptRef (
            "Trash 1 card from your hand to return 1 level 6 or lower 2-color Digimon card that includes red or purple from your trash to your hand?",
                "手札を1枚破棄し、トラッシュから赤か紫を含む2色のLv.6以下のデジモンカードを1枚手札に戻す？",
                "廢除 1 張手牌，將廢卡區中 1 張Lv.6以下、含有紅色或紫色的2色數碼寶貝放回手牌？",
                "丢弃 1 张手牌，将废弃区中 1 张等级不高于Lv.6且包含红色或紫色的2色数码宝贝放回手牌？",
        ),
        COST_TRASH: PromptRef (
            "Choose 1 card in your hand to trash",
                "破棄する手札を1枚選ぶ",
                "選擇 1 張手牌廢除",
                "选择 1 张手牌丢弃",
        ),
        RETURN_PICK: PromptRef (
            "Choose 1 level 6 or lower 2-color Digimon card that includes red or purple from your trash to return to the hand",
                "手札に戻す、赤か紫を含む2色のLv.6以下のデジモンカードを1枚選ぶ",
                "選擇廢卡區中 1 張Lv.6以下、含有紅色或紫色的2色數碼寶貝卡放回手牌",
                "选择废弃区中 1 张等级不高于Lv.6且包含红色或紫色的2色数码宝贝卡牌放回手牌",
        ),
    }
    bt16_032("BT16-032") {
        END_GATE: PromptRef (
            "An attack target was switched — end the attack?",
                "アタック対象が変更された——アタックを終了する？",
                "攻擊對象變更時，結束該攻擊？",
                "攻击目标被改变时，结束攻击？",
        ),
    }
    bt16_034("BT16-034") {
        MINUS_4000: PromptRef (
            "Choose 1 of your opponent's Digimon to get -4000 DP until the end of their turn",
                "相手のターン終了までDP-4000する相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝，直到對方回合結束DP值-4000",
                "选择 1 只对方数码宝贝，直到对方的回合结束DP-4000",
        ),
        SEC_ATK_MINUS_2: PromptRef (
            "Choose 1 of your opponent's Digimon to gain ＜Security A. -2＞ until the end of their turn",
                "相手のターン終了まで≪Sアタック-2≫を与える相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝，直到對方回合結束獲得《S攻擊-2》",
                "选择 1 只对方数码宝贝，直到对方的回合结束获得《安防攻击-2》",
        ),
    }
    bt16_035("BT16-035") {
        UNSUSPEND_GATE: PromptRef (
            "A card left your security stack: unsuspend this SlashAngemon?",
                "自分のセキュリティが減った：このスラッシュエンジェモンをアクティブにする？",
                "我方安全區卡片減少時：將此「斬擊天使獸」置為活動狀態？",
                "我方安防卡牌减少时：将此“斩天使兽”转换为活跃状态？",
        ),
    }
    bt16_036("BT16-036") {
        DEDIGIVOLVE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to De-Digivolve 3",
                "≪退化3≫する相手のデジモンを1体選ぶ",
                "選擇要退化 3 的對方數碼寶貝 1 隻",
                "选择要退化 3 的对方数码宝贝 1 只",
        ),
        DEBUFF_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to get -8000 DP for the turn",
                "このターンDPを-8000する相手のデジモンを1体選ぶ",
                "選擇這個回合使其 DP值-8000 的對方數碼寶貝 1 隻",
                "选择本回合使其 DP-8000 的对方数码宝贝 1 只",
        ),
    }
    bt16_037("BT16-037") {
        ADD_INSECTOID: PromptRef (
            "Add 1 revealed Digimon card with the [Insectoid] trait to your hand",
                "オープンしたカードから、特徴に[昆虫型]を持つデジモンカードを1枚手札に加える",
                "從翻開的卡片中將 1 張擁有「昆蟲型」特徵的數碼寶貝卡加入手牌",
                "从翻开的卡牌中将 1 张拥有“昆虫型”特征的数码宝贝卡牌加入手牌",
        ),
    }
    bt16_039("BT16-039") {
        GROUP_PULSEMON_IN_TEXT: HeadingRef (
            "card with [Pulsemon] in its text",
                "「パルスモン」の記述があるカード",
                "有記載「脈衝獸」的卡片",
                "记述有“脉冲兽”的卡牌",
        ),
        GROUP_ABADIN_ELECTRONICS: HeadingRef (
            "card with the [Abadin Electronics] trait",
                "特徴に「AE社」を持つカード",
                "擁有「AE社」特徵的卡片",
                "拥有“AE公司”特征的卡牌",
        ),
        ADD_PULSEMON: PromptRef (
            "Add 1 revealed card with [Pulsemon] in its text to your hand",
                "オープンしたカードから、「パルスモン」の記述があるカードを1枚手札に加える",
                "從翻開的卡片中選擇 1 張有記載「脈衝獸」的卡片加入手牌",
                "从翻开的卡牌中选择 1 张记述有“脉冲兽”的卡牌加入手牌",
        ),
        ADD_ABADIN: PromptRef (
            "Add 1 revealed card with the [Abadin Electronics] trait to your hand",
                "オープンしたカードから、特徴に「AE社」を持つカードを1枚手札に加える",
                "從翻開的卡片中選擇 1 張擁有「AE社」特徵的卡片加入手牌",
                "从翻开的卡牌中选择 1 张拥有“AE公司”特征的卡牌加入手牌",
        ),
    }
