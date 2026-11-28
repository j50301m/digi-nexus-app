    ex1_062("EX1-062") {
        PLAY_GATE: PromptRef (
            "Play 1 [Agumon] from your trash suspended without paying its cost?",
                "自分のトラッシュから「アグモン」1枚をコストを支払わずにレスト状態で登場させる？",
                "從我方廢卡區中，1 張「亞古獸」不需耗費消耗值以休息狀態登場？",
                "从我方的废弃区中，不支付费用以休息状态登场 1 张“亚古兽”？",
        ),
        PLAY_PICK: PromptRef (
            "Choose 1 [Agumon] in your trash to play suspended without paying its memory cost",
                "コストを支払わずにレスト状態で登場させる「アグモン」を自分のトラッシュから1枚選ぶ",
                "選擇我方廢卡區中 1 張「亞古獸」，不需耗費消耗值以休息狀態登場",
                "选择我方废弃区中 1 张“亚古兽”，不支付费用以休息状态登场",
        ),
    }
    ex1_063("EX1-063") {
        PLAY_GATE: PromptRef (
            "Play 1 purple level 4 or lower Digimon card with ＜Retaliation＞ from your trash without paying the cost? (Its [On Play] effects don't activate.)",
                "自分のトラッシュから、≪道連れ≫を持つ紫のLv.4以下のデジモンカード1枚をコストを支払わずに登場させる？（そのデジモンの【登場時】効果は発揮しない）",
                "從我方廢卡區不需耗費消耗值登場1張持有《同行》的紫色Lv.4以下數碼寶貝卡？（該數碼寶貝不會發揮【登場時】效果）",
                "从我方废弃区不支付费用登场1张拥有《同归于尽》效果且等级不高于Lv.4的紫色数码宝贝卡牌？（该数码宝贝不发动【登场时】效果）",
        ),
        PLAY_PICK: PromptRef (
            "Choose the purple level 4 or lower Digimon card with ＜Retaliation＞ to play from your trash ([On Play] don't activate)",
                "登場させる紫の≪道連れ≫を持つLv.4以下のデジモンカードをトラッシュから選ぶ（【登場時】効果は発揮しない）",
                "選擇要從廢卡區登場的擁有《同行》的Lv.4以下紫色數碼寶貝卡（其【登場時】效果不會發揮）",
                "选择要从废弃区登场的拥有《同归于尽》的等级不高于Lv.4的紫色数码宝贝卡牌（其【登场时】效果不发动）",
        ),
    }
    ex1_064("EX1-064") {
        DELETE_PICK: PromptRef (
            "Choose 4 of your opponent's unsuspended level 4 or lower Digimon to delete",
                "消滅させるLv.4以下のアクティブ状態の相手のデジモン4体を選ぶ",
                "選擇要消滅的對方 4 隻 Lv.4以下活動狀態的數碼寶貝",
                "选择要消灭的对方4只处于活跃状态的等级不高于Lv.4的数码宝贝",
        ),
    }
    ex1_065("EX1-065") {
        TOKEN_GATE: PromptRef (
            "Play 1 [Diaboromon] Token without paying its memory cost?",
                "「ディアボロモン」のトークン1体をコストを支払わずに登場させる？",
                "1 隻「超惡魔獸」指示物不需耗費消耗值登場？",
                "不支付费用登场 1 只“超恶魔兽”的替代卡？",
        ),
    }
    ex1_066("EX1-066") {
        SUSPEND_GATE: PromptRef (
            "Suspend this [Analog Youth] to gain 1 memory, then hatch 1 Digi-Egg card if your breeding area is empty?",
                "この「アナログの少年」をレストさせ、メモリー+1し、自分の育成エリアが空ならデジタマカード1枚を孵化させる？",
                "使此「類比的少年」休息，記憶體+1，若我方育成區為空則孵化1張數碼蛋卡片？",
                "将此“类比的少年”转换为休息状态，内存值+1，并在我方养成区为空时孵化1张数码蛋卡牌？",
        ),
    }
    ex1_067("EX1-067") {
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with 6000 DP or less and ＜Blocker＞ to delete",
                "消滅させるDP6000以下かつ≪ブロッカー≫を持つ相手のデジモン1体を選ぶ",
                "選擇要消滅的對方 1 隻 DP值6000以下且持有《格擋》的數碼寶貝",
                "选择要消灭的对方1只拥有《阻挡者》效果且DP不高于6000的数码宝贝",
        ),
    }
    ex1_069("EX1-069") {
        TRASH_GATE: PromptRef (
            "Trash 1 level 5 Digimon card with the [Cyborg] trait from your hand to ＜Draw 1＞ and gain 2 memory?",
                "手札から特徴に「サイボーグ型」を持つLv.5のデジモンカードを1枚破棄して、≪1ドロー≫し、メモリーを+2？",
                "從手牌廢除 1 張擁有「生化型」特徵的 Lv.5 數碼寶貝卡，《1抽》，記憶體+2？",
                "从手牌丢弃 1 张拥有“改造型”特征的 Lv.5 数码宝贝卡牌，《抽1张卡》，内存值+2？",
        ),
        TRASH_PICK: PromptRef (
            "Choose the level 5 Digimon card with the [Cyborg] trait to trash from your hand",
                "破棄する、特徴に「サイボーグ型」を持つLv.5のデジモンカードを手札から選ぶ",
                "選擇要從手牌廢除的擁有「生化型」特徵的 Lv.5 數碼寶貝卡",
                "选择要从手牌丢弃的拥有“改造型”特征的 Lv.5 数码宝贝卡牌",
        ),
    }
    ex1_070("EX1-070") {
        PLAY_PICK: PromptRef (
            "Choose 1 purple level 4 or lower Digimon card to play from your trash without paying its cost",
                "自分のトラッシュから、コストを支払わずに登場させる紫のLv.4以下のデジモンカード1枚を選ぶ",
                "選擇我方廢卡區中要不需耗費消耗值登場的 1 張紫色 Lv.4以下的數碼寶貝卡",
                "选择我方废弃区中要不支付费用登场的1张等级不高于Lv.4的紫色数码宝贝卡牌",
        ),
        GRANT_PICK: PromptRef (
            "Choose 1 of your Digimon to gain ＜Blocker＞ until the end of your opponent's next turn",
                "≪ブロッカー≫を得る自分のデジモンを1体選ぶ（次の相手のターン終了時まで）",
                "選擇我方 1 隻數碼寶貝獲得《格擋》（直到下一個對方回合結束）",
                "选择我方1只数码宝贝获得《阻挡者》（直到下个对方的回合结束）",
        ),
    }
    ex1_071("EX1-071") {
        WINDOW_GATE: PromptRef (
            "Trash 1 Digimon card in your hand matching the digivolving Digimon's colour to reduce the cost by 4?",
                "進化するデジモンと同じ色の手札のデジモンカードを1枚破棄し、進化コストを4減らす？",
                "是否廢除 1 張與進化的數碼寶貝顏色相同的我方手牌數碼寶貝卡，使此次耗費的進化消耗值-4？",
                "是否丢弃 1 张与进化中数码宝贝同色的手牌数码宝贝卡牌，将进化费用减少 4？",
        ),
        WINDOW_PICK: PromptRef (
            "Choose 1 Digimon card in your hand of the digivolving Digimon's colour to trash",
                "破棄する、進化するデジモンと同じ色の手札のデジモンカードを1枚選ぶ",
                "選擇 1 張與進化中數碼寶貝同色的手牌數碼寶貝卡廢除",
                "选择 1 张与进化中数码宝贝同色的手牌数码宝贝卡牌丢弃",
        ),
    }
    ex1_073("EX1-073") {
        ON_PLAY_PICK: PromptRef (
            "Place up to 5 different-numbered level 5 red/black cards with the Cyborg trait from your hand and/or trash in this Digimon's digivolution cards (+1 memory each)",
                "自分の手札やトラッシュから、特徴に「サイボーグ型」を持つ赤か黒のLv.5のカードをカードナンバーが異なるように5枚まで、このデジモンの進化元に置く（置いた1枚ごとにメモリー+1）",
                "從我方手牌或廢卡區將至多 5 張不同卡片編號、擁有「生化型」特徵的紅色或黑色 Lv.5數碼寶貝卡放置在此數碼寶貝的進化元（每放置 1 張記憶體+1）",
                "从我方手牌或废弃区将最多5张卡牌编号不同、拥有“改造型”特征的红色或黑色Lv.5卡牌置于此数码宝贝的进化源（每放置1张内存值+1）",
        ),
        PREVENT_GATE: PromptRef (
            "Trash 2 level 5 Digimon cards from this Digimon's digivolution cards to prevent this Digimon from being deleted?",
                "このデジモンの進化元のLv.5のデジモンカード2枚を破棄して、このデジモンが消滅するのを防ぐ？",
                "廢除此數碼寶貝進化元中的 2 張 Lv.5數碼寶貝卡，以防止此數碼寶貝被消滅？",
                "丢弃此数码宝贝进化源中的2张Lv.5数码宝贝卡牌，以防止此数码宝贝被消灭？",
        ),
        PREVENT_PICK: PromptRef (
            "Choose 2 level 5 Digimon cards from this Digimon's digivolution cards to trash",
                "破棄するこのデジモンの進化元のLv.5のデジモンカード2枚を選ぶ",
                "選擇此數碼寶貝進化元中要廢除的 2 張 Lv.5數碼寶貝卡",
                "选择此数码宝贝进化源中要丢弃的2张Lv.5数码宝贝卡牌",
        ),
    }
    ex10_003("EX10-003") {
        END_GATE: PromptRef (
            "Trash 3 [Mineral]/[Rock] digivolution cards from this Digimon to end the attack?",
                "このデジモンの[鉱物型]/[鉱石型]の進化元を3枚破棄して、アタックを終了させる？",
                "廢除此數碼寶貝的 3 張[礦物型]/[礦石型]進化元，使攻擊結束？",
                "丢弃此数码宝贝的 3 张[矿物型]/[矿石型]进化源，使攻击结束？",
        ),
        TRASH3_PICK: PromptRef (
            "Choose 3 [Mineral]/[Rock] digivolution cards from this Digimon to trash (end the attack)",
                "3枚破棄するこのデジモンの[鉱物型]/[鉱石型]の進化元を選ぶ（アタックを終了させる）",
                "選擇此數碼寶貝的 3 張[礦物型]/[礦石型]進化元廢除（使攻擊結束）",
                "选择此数码宝贝的 3 张[矿物型]/[矿石型]进化源丢弃（使攻击结束）",
        ),
    }
    ex10_004("EX10-004") {
        TRASH_GATE: PromptRef (
            "Trash 1 card from your hand to ＜Draw 1＞ and gain 1 memory?",
                "手札を1枚破棄して、≪1ドロー≫し、メモリー+1？",
                "廢除我方手牌 1 張，《1抽》，記憶體+1？",
                "丢弃我方的 1 张手牌，《抽1张卡》，内存值+1？",
        ),
        TRASH_HAND_PICK: PromptRef (
            "Choose 1 card in your hand to trash (cost) — then ＜Draw 1＞ and gain 1 memory",
                "破棄する手札のカードを1枚選ぶ（コスト）——その後≪1ドロー≫し、メモリー+1",
                "選擇要廢除的手牌 1 張（代價），之後《1抽》，記憶體+1",
                "选择要丢弃的手牌 1 张（代价），此后《抽1张卡》，内存值+1",
        ),
    }
    ex10_006("EX10-006") {
        RETURN_GATE: PromptRef (
            "Return 1 [Virus] Digimon card with [Greymon] in its name from your trash to your hand?",
                "自分のトラッシュから、名称に「グレイモン」を含み特徴に「ウィルス種」を持つデジモンカード1枚を手札に戻す？",
                "將你的廢卡區中 1 張名稱含有「暴龍獸」且擁有「病毒種」特徵的數碼寶貝卡放回手牌？",
                "将你的废弃区中 1 张名称中包含“暴龙兽”且拥有“病毒种”特征的数码宝贝卡牌放回到手牌中？",
        ),
        RETURN_PICK: PromptRef (
            "Choose 1 [Virus] Digimon card with [Greymon] in its name from your trash to return to your hand",
                "手札に戻す、自分のトラッシュの名称に「グレイモン」を含み特徴に「ウィルス種」を持つデジモンカード1枚を選ぶ",
                "選擇你的廢卡區中 1 張名稱含有「暴龍獸」且擁有「病毒種」特徵的數碼寶貝卡放回手牌",
                "选择你的废弃区中 1 张名称中包含“暴龙兽”且拥有“病毒种”特征的数码宝贝卡牌放回到手牌中",
        ),
    }
    ex10_007("EX10-007") {
        DP_PICK: PromptRef (
            "Choose 1 Digimon (yours or your opponent's) to get +3000 DP until your opponent's turn ends",
                "相手のターン終了までDP+3000するデジモン1体を選ぶ（自分・相手どちらでも）",
                "選擇1隻數碼寶貝（我方或對方），在對方回合結束前DP值+3000",
                "选择1只数码宝贝（我方或对方），直到对方的回合结束为止DP+3000",
        ),
    }
    ex10_008("EX10-008") {
        TARGET_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to give ＜Collision＞ and \"[Start of Your Main Phase] This Digimon attacks.\" until their turn ends",
                "相手のターン終了まで、≪衝突≫と「【自分のメインフェイズ開始時】このデジモンでアタックする。」の効果を与える相手のデジモン1体を選ぶ",
                "選擇對方1隻數碼寶貝，在對方回合結束前，造成其《衝突》和「【我方主要階段開始時】使用此數碼寶貝進行攻擊。」的效果",
                "选择对方的1只数码宝贝，直到对方的回合结束为止，给与其《冲突》和“【我方的主要阶段开始时】用此数码宝贝进行攻击。”效果",
        ),
    }
    ex10_009("EX10-009") {
        PLAY_GATE: PromptRef (
            "Play 1 red or purple 5000 DP or lower Digimon card from your trash to your empty breeding area without paying the cost?",
                "自分のトラッシュから、DP5000以下の赤/紫のデジモンカード1枚を空いている自分の育成エリアにコストを支払わずに登場させる？",
                "從你的廢卡區將 1 張紅色或紫色 DP值 5000 以下的數碼寶貝卡不需耗費消耗值登場至我方育成區空位？",
                "从你的废弃区将 1 张红色或紫色 DP 不高于 5000 的数码宝贝卡牌不支付费用登场到我方空闲的养成区中？",
        ),
        PLAY_PICK: PromptRef (
            "Choose 1 red or purple 5000 DP or lower Digimon card in your trash to play to your empty breeding area",
                "空いている自分の育成エリアに登場させる、自分のトラッシュのDP5000以下の赤/紫のデジモンカード1枚を選ぶ",
                "選擇要登場至我方育成區空位的、你的廢卡區中紅色或紫色 DP值 5000 以下的數碼寶貝卡 1 張",
                "选择要登场到我方空闲的养成区中的、你的废弃区中红色或紫色 DP 不高于 5000 的数码宝贝卡牌 1 张",
        ),
        ATTACK_GATE: PromptRef (
            "Have this Digimon attack?",
                "このデジモンでアタックする？",
                "讓此數碼寶貝進行攻擊？",
                "让此数码宝贝进行攻击？",
        ),
    }
    ex10_010("EX10-010") {
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's play cost 7 or lower Digimon or Tamers to delete",
                "消滅させる、登場コスト7以下の相手のデジモンかテイマーを1体選ぶ",
                "選擇要消滅的、登場消耗值7以下的對方數碼寶貝或馴獸師 1 隻",
                "选择要消灭的、登场费用不高于7的对方数码宝贝或驯兽师 1 只",
        ),
    }
    ex10_011("EX10-011") {
        TRASH_MAIN_GATE: PromptRef (
            "Delete 2 of your level 5 or higher Digimon with [Myotismon] in their texts to play this card with the play cost reduced by 11?",
                "「ヴァンデモン」の記述があるLv.5以上の自分のデジモン2体を消滅させて、このカードを支払う登場コスト-11で登場させる？",
                "消滅我方2隻有記載「吸血魔獸」Lv.5以上的數碼寶貝，讓這張卡片耗費登場消耗值-11登場？",
                "消灭我方2只记述有“吸血魔兽”且Lv.5或更高等级的数码宝贝，并以需支付的登场费用-11登场此卡牌？",
        ),
        COST_DELETE: PromptRef (
            "Choose 2 of your level 5 or higher Digimon with [Myotismon] in their texts to delete (cost)",
                "コストとして消滅させる、「ヴァンデモン」の記述がある自分のLv.5以上のデジモンを2体選ぶ",
                "選擇我方2隻有記載「吸血魔獸」且Lv.5以上的數碼寶貝消滅（代價）",
                "选择我方2只记述有“吸血魔兽”且Lv.5或更高等级的数码宝贝消灭（代价）",
        ),
        RETURN_PICK: PromptRef (
            "Choose 1 of your opponent's lowest-DP Digimon to return to the bottom of the deck",
                "デッキの下に戻す、最もDPの低い相手のデジモンを1体選ぶ",
                "選擇對方1隻DP值最低的數碼寶貝放回卡組下面",
                "选择对方1只DP最低的数码宝贝放回到其卡组最下方",
        ),
        DELETE_PICK: PromptRef (
            "Choose 2 other unsuspended Digimon to delete",
                "消滅させる、アクティブ状態の他のデジモン2体を選ぶ",
                "選擇其他2隻活動狀態的數碼寶貝消滅",
                "选择另外2只活跃状态的数码宝贝消灭",
        ),
    }
    ex10_012("EX10-012") {
        PLAY_GATE: PromptRef (
            "Play [MetalSeadramon] from your hand with the play cost reduced by 5? (it is deleted at turn end)",
                "手札の[メタルシードラモン]を登場コスト-5で登場させる？（ターン終了時に消滅する）",
                "以登場消耗值 -5 從手牌登場這張「鋼鐵海龍獸」？（於回合結束時消滅以此效果登場的數碼寶貝）",
                "以登场费用 -5 从手牌登场「金属海龙兽」？（于回合结束时消灭）",
        ),
        DIGIMON_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon — it can't suspend until the end of their turn",
                "相手のターン終了までレストできなくなる相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝，使其在對方回合結束前無法休息",
                "选择 1 只对方数码宝贝，使其直到对方的回合结束为止无法转换为休息状态",
        ),
        TAMER_PICK: PromptRef (
            "Choose 1 of your opponent's Tamers — it can't suspend until the end of their turn",
                "相手のターン終了までレストできなくなる相手のテイマーを1体選ぶ",
                "選擇 1 隻對方馴獸師，使其在對方回合結束前無法休息",
                "选择 1 张对方驯兽师，使其直到对方的回合结束为止无法转换为休息状态",
        ),
    }
    ex10_013("EX10-013") {
        MOVE_GATE: PromptRef (
            "Move this Digimon from the breeding area to the battle area?",
                "このデジモンを育成エリアからバトルエリアに移動させる？",
                "將此數碼寶貝從育成區移動到戰鬥區？",
                "将此数码宝贝从养成区移动到战斗区？",
        ),
        RETURN_GATE: PromptRef (
            "Return 5 cards with [Lucemon] in their texts from your trash to the bottom of the deck? Then, this Digimon may digivolve into [Lucemon: Chaos Mode] in your trash without paying the cost.",
                "自分のトラッシュから「ルーチェモン」の記述があるカード5枚をデッキの下に戻す？その後、このデジモンを自分のトラッシュの「ルーチェモン：フォールダウンモード」にコストを支払わずに進化できる。",
                "從我方廢卡區將5張有記載「光明獸」的卡片放回卡組下面？之後，此數碼寶貝可不需耗費消耗值進化成我方廢卡區中的「光明獸：墮落形態」。",
                "从我方废弃区将5张记述有“光明兽”的卡牌放回到卡组最下方？此后，可以不支付费用将此数码宝贝进化成我方废弃区中的“光明兽：堕落形态”。",
        ),
        RETURN_PICK: PromptRef (
            "Choose 5 cards with [Lucemon] in their texts from your trash to return to the bottom of the deck",
                "自分のトラッシュから、デッキの下に戻す「ルーチェモン」の記述があるカード5枚を選ぶ",
                "選擇我方廢卡區中要放回卡組下面的5張有記載「光明獸」的卡片",
                "选择我方废弃区中要放回到卡组最下方的5张记述有“光明兽”的卡牌",
        ),
    }
    ex10_014("EX10-014") {
        SECA_PICK: PromptRef (
            "Choose 2 of your opponent's Digimon to give ＜Security A. -1＞ until their turn ends",
                "相手のターン終了まで、≪Sアタック-1≫を与える相手のデジモン2体を選ぶ",
                "選擇對方2隻數碼寶貝，在對方回合結束前，造成其《S攻擊-1》",
                "选择对方的2只数码宝贝，直到对方的回合结束为止，给与其《安防攻击-1》效果",
        ),
        LINK_ATTACK_GATE: PromptRef (
            "Trash 1 of this Digimon's link cards to give 1 of your opponent's Digimon -6000 DP for the turn?",
                "このデジモンのリンクカード1枚を破棄することで、ターン終了まで、相手のデジモン1体をDP-6000する？",
                "廢除1張此數碼寶貝的連線卡片，在這個回合，使對方1隻數碼寶貝的DP值-6000？",
                "丢弃此数码宝贝的1张链接卡牌，在本回合，使对方1只数码宝贝的DP-6000？",
        ),
        LINK_ATTACK_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to give -6000 DP for the turn",
                "ターン終了まで、DP-6000する相手のデジモン1体を選ぶ",
                "選擇對方1隻數碼寶貝，在這個回合，其DP值-6000",
                "选择对方1只数码宝贝，在本回合，其DP-6000",
        ),
    }
    ex10_015("EX10-015") {
        COST_GATE: PromptRef (
            "Trash 1 card with ＜Save＞ in its text from your hand to ＜Draw 1＞ and suspend 1 of your opponent's Digimon?",
                "自分の手札から≪セーブ≫の記述があるカード1枚を破棄することで、≪1ドロー≫し、相手のデジモン1体をレストさせる？",
                "從你的手牌廢除 1 張有記載《儲存》的卡片，《1抽》並使 1 隻對方數碼寶貝休息？",
                "从你的手牌丢弃 1 张记述有《保存》的卡牌，并《抽1张卡》，且将 1 只对方数码宝贝转换为休息状态？",
        ),
        COST_PICK: PromptRef (
            "Choose a card with ＜Save＞ in its text from your hand to trash",
                "破棄する≪セーブ≫の記述がある手札のカードを選ぶ",
                "選擇要廢除、有記載《儲存》的手牌卡片 1 張",
                "选择要丢弃、记述有《保存》的手牌卡牌 1 张",
        ),
        SUSPEND_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to suspend",
                "レストさせる相手のデジモンを1体選ぶ",
                "選擇要使其休息的 1 隻對方數碼寶貝",
                "选择要转换为休息状态的 1 只对方数码宝贝",
        ),
    }
    ex10_016("EX10-016") {
        SUSPEND_GATE: PromptRef (
            "Suspend 1 of your opponent's Digimon?",
                "相手のデジモン1体をレストさせる？",
                "使 1 隻對方數碼寶貝休息？",
                "将 1 只对方数码宝贝转换为休息状态？",
        ),
        SUSPEND_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to suspend",
                "レストさせる相手のデジモンを1体選ぶ",
                "選擇要使其休息的 1 隻對方數碼寶貝",
                "选择要转换为休息状态的 1 只对方数码宝贝",
        ),
        LINK_ATTACK_GATE: PromptRef (
            "Trash 1 of this Digimon's link cards to suspend 2 of your opponent's Digimon?",
                "このデジモンのリンクカード1枚を破棄して、相手のデジモン2体をレストさせる？",
                "廢除此數碼寶貝的1張連線卡片，使對方2隻數碼寶貝休息？",
                "丢弃此数码宝贝的1张链接卡牌，将对方2只数码宝贝转换为休息状态？",
        ),
        LINK_ATTACK_PICK: PromptRef (
            "Choose 2 of your opponent's Digimon to suspend",
                "レストさせる相手のデジモン2体を選ぶ",
                "選擇要使其休息的對方2隻數碼寶貝",
                "选择要转换为休息状态的对方2只数码宝贝",
        ),
    }
    ex10_017("EX10-017") {
        PLAY_TAMER_GATE: PromptRef (
            "Play 1 [Leviathan] trait Tamer card from your hand without paying the cost?",
                "手札から特徴「リヴァイアサン」を持つテイマーカードを1枚コストを支払わずに登場させる？",
                "從我方手牌中，不需耗費消耗值登場1張擁有「利維坦」特徵的馴獸師卡？",
                "从我方的手牌中，不支付费用登场1张拥有“利维坦”特征的驯兽师卡牌？",
        ),
        LINK_TRASH_GATE: PromptRef (
            "Trash 1 of this Digimon's link cards to ＜Draw 1＞ and gain 1 memory?",
                "このデジモンのリンクカードを1枚破棄して、≪1ドロー≫しメモリー+1する？",
                "廢除1張此數碼寶貝的連線卡片，《1抽》、記憶體+1？",
                "丢弃此数码宝贝的1张链接卡牌，《抽1张卡》，并使内存值+1？",
        ),
    }
    ex10_018("EX10-018") {
        PLAY_GATE: PromptRef (
            "Play 1 play cost 4 or lower card with ＜Save＞ in its text from under your Tamers without paying the cost?",
                "テイマーの下から登場コスト4以下の≪セーブ≫の記述があるカード1枚をコストを支払わず登場させる？",
                "從你的馴獸師下面不需耗費消耗值登場 1 張登場消耗值 4 以下、有記載《儲存》的卡片？",
                "从你的驯兽师下方不支付费用登场 1 张登场费用不高于 4、记述有《保存》的卡牌？",
        ),
        PLAY_PICK: PromptRef (
            "Choose 1 play cost 4 or lower card with ＜Save＞ in its text under your Tamers to play without paying the cost",
                "コストを支払わず登場させる、テイマーの下の登場コスト4以下の≪セーブ≫の記述があるカードを1枚選ぶ",
                "選擇要不需耗費消耗值登場的、你的馴獸師下面登場消耗值 4 以下、有記載《儲存》的卡片 1 張",
                "选择要不支付费用登场的、你的驯兽师下方登场费用不高于 4、记述有《保存》的卡牌 1 张",
        ),
    }
    ex10_019("EX10-019") {
        LINK_GATE: PromptRef (
            "Link 1 level 4 or lower Digimon card from your trash or this Digimon's digivolution cards to this Digimon without paying the cost?",
                "自分のトラッシュかこのデジモンの進化元からLv.4以下のデジモンカード1枚をこのデジモンにコストを支払わずにリンクする？",
                "從我方廢卡區或此數碼寶貝進化元中，不需耗費消耗值將1張Lv.4以下的數碼寶貝卡片與此數碼寶貝連線？",
                "从我方废弃区或此数码宝贝进化源中，不支付费用将1张等级不高于Lv.4的数码宝贝卡牌与此数码宝贝链接？",
        ),
        LINK_PICK: PromptRef (
            "Choose 1 level 4 or lower Digimon card from your trash or this Digimon's digivolution cards to link to this Digimon",
                "このデジモンにリンクするLv.4以下のデジモンカード1枚を、自分のトラッシュかこのデジモンの進化元から選ぶ",
                "從我方廢卡區或此數碼寶貝進化元中，選擇要與此數碼寶貝連線的1張Lv.4以下數碼寶貝卡片",
                "从我方废弃区或此数码宝贝进化源中，选择要与此数码宝贝链接的1张等级不高于Lv.4的数码宝贝卡牌",
        ),
        SUSPEND_GATE: PromptRef (
            "Suspend 1 of your opponent's Digimon or Tamers? It also can't unsuspend during your opponent's next unsuspend phase.",
                "相手のデジモンかテイマー1体をレストさせる？次の相手のアクティブフェイズでは、そのデジモンかテイマーはアクティブにならない。",
                "使對方1隻數碼寶貝或馴獸師休息？在下一個對方活動階段，該數碼寶貝或馴獸師無法置為活動狀態。",
                "将对方1只数码宝贝或驯兽师转换为休息状态？在下个对方的激活阶段中，该数码宝贝或驯兽师无法转换为活跃状态。",
        ),
        SUSPEND_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon or Tamers to suspend (it can't unsuspend during your opponent's next unsuspend phase)",
                "レストさせる相手のデジモンかテイマー1体を選ぶ（次の相手のアクティブフェイズではアクティブにならない）",
                "選擇要使其休息的對方1隻數碼寶貝或馴獸師（在下一個對方活動階段無法置為活動狀態）",
                "选择要转换为休息状态的对方1只数码宝贝或驯兽师（在下个对方的激活阶段中无法转换为活跃状态）",
        ),
        TRASH_GATE: PromptRef (
            "Trash 1 of this Digimon's link cards to trash your opponent's top security card?",
                "このデジモンのリンクカードを1枚破棄して、相手のセキュリティを上から1枚破棄する？",
                "廢除此數碼寶貝 1張連線卡片，以從對方安全區最上面廢除1張卡片？",
                "丢弃此数码宝贝 1张链接卡牌，以丢弃对方安防区最上方的1张卡牌？",
        ),
    }
    ex10_020("EX10-020") {
        PLAY_GATE: PromptRef (
            "Play this card from your hand with the play cost reduced by 5? (the Digimon played by this effect is deleted at turn end)",
                "手札のこのカードを支払う登場コスト-5で登場させる？（ターン終了時、この効果で登場したデジモンを消滅させる）",
                "從我方手牌中，將這張卡片耗費登場消耗值-5登場？（回合結束時，消滅以此效果登場的數碼寶貝）",
                "从我方手牌中，以需支付的登场费用-5登场此卡牌？（当回合结束时，消灭通过此效果登场的数码宝贝）",
        ),
        RETURN_PICK: PromptRef (
            "Choose 1 of your opponent's suspended Digimon to return to the bottom of the deck",
                "デッキの下に戻すレスト状態の相手のデジモンを1体選ぶ",
                "選擇要放回卡組下面的 1 隻休息狀態的對方數碼寶貝",
                "选择要放回卡组最下方的 1 只处于休息状态的对方数码宝贝",
        ),
    }
    ex10_021("EX10-021") {
        PLACE_GATE: PromptRef (
            "Place 1 [Belphemon: Rage Mode] from your trash as this Digimon's top digivolution card? (until your opponent's turn ends it can't attack and their effects don't affect it)",
                "トラッシュの「ベルフェモン：レイジモード」1枚をこのデジモンの進化元の1番上に置く？（相手のターン終了までアタックできず、相手の効果を受けない）",
                "從你的廢卡區將 1 張「貝爾菲獸：憤怒型態」放置在此數碼寶貝的進化元上面？（在對方回合結束前，此數碼寶貝無法攻擊，也不受對方的效果影響）",
                "从你的废弃区将 1 张“贝尔菲兽：愤怒形态”置于此数码宝贝的进化源最上方？（直到对方的回合结束为止，此数码宝贝无法攻击，且不受到对方的效果影响）",
        ),
        SUSPEND_GATE: PromptRef (
            "Trash 2 cards in your hand to suspend 2 of your opponent's Digimon or Tamers?",
                "自分の手札2枚を破棄することで、相手のデジモン/テイマー2体をレストさせる？",
                "廢除手牌 2 張，使 2 隻對方數碼寶貝或馴獸師休息？",
                "丢弃你的 2 张手牌，将对方的 2 只数码宝贝或驯兽师转换为休息状态？",
        ),
        HAND_TRASH_PICK: PromptRef (
            "Choose 2 cards in your hand to trash",
                "破棄する手札を2枚選ぶ",
                "選擇要廢除的 2 張手牌",
                "选择要丢弃的 2 张手牌",
        ),
        SUSPEND_PICK: PromptRef (
            "Choose 2 of your opponent's Digimon or Tamers to suspend",
                "レストさせる相手のデジモン/テイマーを2体選ぶ",
                "選擇 2 隻要使其休息的對方數碼寶貝或馴獸師",
                "选择 2 只要转换为休息状态的对方数码宝贝或驯兽师",
        ),
        PLACE_PICK: PromptRef (
            "Choose 1 [Belphemon: Rage Mode] card in your trash to place as the top digivolution card", "進化元の一番上に置くトラッシュの「ベルフェモン：レイジモード」1枚を選ぶ", "選擇你的廢卡區中 1 張「貝爾菲獸：憤怒型態」放置在此數碼寶貝的進化元上面", "选择废弃区中1张“贝尔菲兽：愤怒形态”置于进化源最上方",
        ),
    }
    ex10_022("EX10-022") {
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's suspended Digimon or Tamers to delete",
                "消滅させるレスト状態の相手のデジモン/テイマーを1体選ぶ",
                "選擇對方 1 隻休息的數碼寶貝或馴獸師消滅",
                "选择对方 1 只休息状态的数码宝贝或驯兽师消灭",
        ),
    }
    ex10_023("EX10-023") {
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's suspended Digimon to delete",
                "消滅させるレスト状態の相手のデジモンを1体選ぶ",
                "選擇要消滅的 1 隻休息狀態的對方數碼寶貝",
                "选择要消灭的 1 只处于休息状态的对方数码宝贝",
        ),
    }
    ex10_024("EX10-024") {
        LINK_ATTACK_GATE: PromptRef (
            "Trash 1 of this Digimon's link cards to ＜De-Digivolve 1＞ 1 of your opponent's Digimon?",
                "このデジモンのリンクカードを1枚破棄して、相手のデジモン1体を≪退化1≫する？",
                "廢除此數碼寶貝的 1 張連線卡片，將對方 1 隻數碼寶貝《退化1》？",
                "丢弃此数码宝贝的 1 张链接卡牌，并将对方的 1 只数码宝贝《退化1》？",
        ),
        DEDIGIVOLVE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to ＜De-Digivolve 1＞",
                "≪退化1≫する相手のデジモンを1体選ぶ",
                "選擇要施加《退化1》的 1 隻對方數碼寶貝",
                "选择要施加《退化1》的 1 只对方数码宝贝",
        ),
    }
    ex10_025("EX10-025") {
        PLACE_GATE: PromptRef (
            "Place 2 cards with the [Mineral] or [Rock] trait from your trash as the bottom digivolution cards of 1 of your Digimon with the [Mineral] or [Rock] trait?",
                "自分のトラッシュから特徴に「鉱物型」か「鉱石型」を持つカード2枚を、特徴に「鉱物型」か「鉱石型」を持つ自分のデジモン1体の進化元の下に置く？",
                "從我方廢卡區將2張擁有「礦物型」或「礦石型」特徵的卡片，放置在我方1隻擁有「礦物型」或「礦石型」特徵的數碼寶貝進化元最下面？",
                "从我方废弃区将2张拥有“矿物型”或“矿石型”特征的卡牌，置于我方1只拥有“矿物型”或“矿石型”特征的数码宝贝进化源最下方？",
        ),
        PLACE_CARDS_PICK: PromptRef (
            "Choose 2 cards with the [Mineral] or [Rock] trait from your trash to place as the bottom digivolution cards",
                "進化元の下に置く、自分のトラッシュの特徴に「鉱物型」か「鉱石型」を持つカード2枚を選ぶ",
                "選擇我方廢卡區中要放置在進化元最下面的2張擁有「礦物型」或「礦石型」特徵的卡片",
                "选择我方废弃区中要置于进化源最下方的2张拥有“矿物型”或“矿石型”特征的卡牌",
        ),
        HOST_PICK: PromptRef (
            "Choose 1 of your Digimon with the [Mineral] or [Rock] trait to place the cards under as its bottom digivolution cards",
                "カードを進化元の下に置く、特徴に「鉱物型」か「鉱石型」を持つ自分のデジモン1体を選ぶ",
                "選擇我方1隻擁有「礦物型」或「礦石型」特徵的數碼寶貝，將卡片放置在其進化元最下面",
                "选择我方1只拥有“矿物型”或“矿石型”特征的数码宝贝，将卡牌置于其进化源最下方",
        ),
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with a play cost of 4 or less to delete",
                "消滅させる登場コスト4以下の相手のデジモンを1体選ぶ",
                "選擇 1 隻登場消耗值4以下的對方數碼寶貝消滅",
                "选择 1 只登场费用不高于4的对方数码宝贝消灭",
        ),
    }
    ex10_026("EX10-026") {
        TRASH_GATE: PromptRef (
            "Trash 1 card from your hand to delete an opponent's Digimon with a play cost of 4 or less?",
                "手札を1枚破棄して、登場コスト4以下の相手のデジモンを1体消滅させる？",
                "廢除我方手牌1張，消滅對方1隻登場消耗值4以下的數碼寶貝？",
                "丢弃我方的1张手牌，消灭对方1只登场费用不高于4的数码宝贝？",
        ),
        TRASH_PICK: PromptRef (
            "Choose 1 card in your hand to trash",
                "破棄する手札のカードを1枚選ぶ",
                "選擇要廢除的 1 張手牌",
                "选择要丢弃的 1 张手牌",
        ),
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with a play cost of 4 or less to delete",
                "消滅させる登場コスト4以下の相手のデジモンを1体選ぶ",
                "選擇對方1隻登場消耗值4以下的數碼寶貝消滅",
                "选择对方1只登场费用不高于4的数码宝贝消灭",
        ),
    }
    ex10_027("EX10-027") {
        RETURN_GATE: PromptRef (
            "Trash 1 card from your hand, then you may return 1 Digimon card with [Knightmon] in its text or the [Bagra Army] or [Twilight] trait from your trash to the hand?",
                "自分の手札1枚を破棄することで、自分のトラッシュから、「ナイトモン」の記述があるか特徴に「バグラ軍」/「トワイライト」を持つデジモンカード1枚を手札に戻せる？",
                "廢除你的手牌 1 張，從你的廢卡區中，可將 1 張有記載「騎士獸」或擁有「巴古拉軍」/「Twilight」特徵的數碼寶貝卡放回手牌？",
                "丢弃你的 1 张手牌，并可以从你的废弃区中，将 1 张记述有“骑士兽”或拥有“巴格拉军”/“黑军”特征的数码宝贝卡牌放回到手牌中？",
        ),
        TRASH_PICK: PromptRef (
            "Choose 1 card in your hand to trash",
                "破棄する手札のカードを1枚選ぶ",
                "選擇要廢除的 1 張手牌",
                "选择要丢弃的 1 张手牌",
        ),
        RETURN_PICK: PromptRef (
            "Choose 1 Digimon card with [Knightmon] in its text or the [Bagra Army] or [Twilight] trait in your trash to return to the hand",
                "手札に戻す、「ナイトモン」の記述があるか特徴に「バグラ軍」/「トワイライト」を持つデジモンカード1枚を自分のトラッシュから選ぶ",
                "選擇你的廢卡區中 1 張有記載「騎士獸」或擁有「巴古拉軍」/「Twilight」特徵的數碼寶貝卡放回手牌",
                "选择你的废弃区中 1 张记述有“骑士兽”或拥有“巴格拉军”/“黑军”特征的数码宝贝卡牌放回到手牌中",
        ),
    }
    ex10_028("EX10-028") {
        COST_GATE: PromptRef (
            "Trash 1 card with the [Mineral] or [Rock] trait from your Digimon's digivolution cards to give 1 of your Digimon with the [Mineral] or [Rock] trait ＜Reboot＞, ＜Blocker＞ and +3000 DP until your opponent's turn ends?",
                "自分のデジモンの進化元から特徴に「鉱物型」か「鉱石型」を持つカード1枚を破棄して、相手のターン終了まで特徴に「鉱物型」か「鉱石型」を持つ自分のデジモン1体に≪再起動≫と≪ブロッカー≫を与え、DP+3000する？",
                "從我方數碼寶貝的進化元中廢除1張擁有「礦物型」或「礦石型」特徵的卡片，使我方1隻擁有「礦物型」或「礦石型」特徵的數碼寶貝在對方回合結束前獲得《再起動》和《格擋》、DP值+3000？",
                "从我方数码宝贝的进化源中丢弃1张拥有“矿物型”或“矿石型”特征的卡牌，使我方1只拥有“矿物型”或“矿石型”特征的数码宝贝直到对方的回合结束为止获得《重启》和《阻挡者》效果，且DP+3000？",
        ),
        COST_PICK: PromptRef (
            "Choose 1 card with the [Mineral] or [Rock] trait from your Digimon's digivolution cards to trash",
                "自分のデジモンの進化元から、破棄する特徴に「鉱物型」か「鉱石型」を持つカード1枚を選ぶ",
                "選擇我方數碼寶貝進化元中要廢除的1張擁有「礦物型」或「礦石型」特徵的卡片",
                "选择我方数码宝贝进化源中要丢弃的1张拥有“矿物型”或“矿石型”特征的卡牌",
        ),
        GRANT_PICK: PromptRef (
            "Choose 1 of your Digimon with the [Mineral] or [Rock] trait to gain ＜Reboot＞, ＜Blocker＞ and +3000 DP until your opponent's turn ends",
                "相手のターン終了まで≪再起動≫と≪ブロッカー≫を得てDP+3000する、特徴に「鉱物型」か「鉱石型」を持つ自分のデジモン1体を選ぶ",
                "選擇我方1隻擁有「礦物型」或「礦石型」特徵的數碼寶貝，在對方回合結束前獲得《再起動》和《格擋》、DP值+3000",
                "选择我方1只拥有“矿物型”或“矿石型”特征的数码宝贝，直到对方的回合结束为止获得《重启》和《阻挡者》效果，且DP+3000",
        ),
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with a play cost of 4 or less to delete",
                "消滅させる登場コスト4以下の相手のデジモンを1体選ぶ",
                "選擇 1 隻登場消耗值4以下的對方數碼寶貝消滅",
                "选择 1 只登场费用不高于4的对方数码宝贝消灭",
        ),
    }
    ex10_029("EX10-029") {
        LINK_GATE: PromptRef (
            "Trash 1 of this Digimon's link cards so ＜De-Digivolve＞ effects don't affect 1 of your Digimon until your opponent's turn ends?",
                "このデジモンのリンクカード1枚を破棄することで、相手のターン終了まで、自分のデジモン1体が≪退化≫の効果を受けないようにする？",
                "廢除1張此數碼寶貝的連線卡片，在對方回合結束前，使我方1隻數碼寶貝不受《退化》的效果影響？",
                "丢弃此数码宝贝的1张链接卡牌，直到对方的回合结束为止，使我方1只数码宝贝不受到《退化》效果的影响？",
        ),
        TARGET_PICK: PromptRef (
            "Choose 1 of your Digimon that ＜De-Digivolve＞ effects won't affect (until your opponent's turn ends)",
                "≪退化≫効果を受けなくする自分のデジモンを1体選ぶ（相手のターン終了まで）",
                "選擇 1 隻不受《退化》效果影響的我方數碼寶貝（至對方回合結束）",
                "选择 1 只不受《退化》效果影响的我方数码宝贝（至对方的回合结束）",
        ),
    }
    ex10_030("EX10-030") {
        LINK_GATE: PromptRef (
            "Link 1 level 4 or lower Digimon card from your hand or this Digimon's digivolution cards to this Digimon without paying the cost?",
                "手札かこのデジモンの進化元から、Lv.4以下のデジモンカードを1枚このデジモンにコストを支払わずリンクする？",
                "從你的手牌或此數碼寶貝的進化元中，將 1 張 Lv.4 以下的數碼寶貝卡不需耗費消耗值與此數碼寶貝連線？",
                "从你的手牌或此数码宝贝的进化源中，不支付费用将 1 张等级不高于 Lv.4 的数码宝贝卡牌与此数码宝贝链接？",
        ),
        LINK_PICK: PromptRef (
            "Choose the level 4 or lower Digimon card to link (from your hand or this Digimon's digivolution cards)",
                "リンクするLv.4以下のデジモンカードを、手札かこのデジモンの進化元から選ぶ",
                "選擇要連線的 Lv.4 以下數碼寶貝卡（手牌或本數碼寶貝進化元）",
                "选择要与此数码宝贝链接的等级不高于 Lv.4 的数码宝贝卡牌（你的手牌或此数码宝贝的进化源）",
        ),
        DEBUFF_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to give -8000 DP for the turn",
                "ターン終了までDP-8000する相手のデジモン1体を選ぶ",
                "選擇 1 隻對方數碼寶貝，在回合結束前，其 DP值-8000",
                "选择 1 只对方数码宝贝，直到回合结束为止，其 DP-8000",
        ),
        PREVENT_GATE: PromptRef (
            "Trash 1 of this Digimon's link cards to prevent it from leaving the battle area?",
                "このデジモンのリンクカードを1枚破棄して、バトルエリアを離れないようにする？",
                "廢除此數碼寶貝的 1 張連線卡片，以防止其離開戰鬥區？",
                "丢弃此数码宝贝的 1 张链接卡牌，以防止其离开战斗区？",
        ),
    }
    ex10_031("EX10-031") {
        PROTECT_PICK: PromptRef (
            "Choose 1 of your Digimon to be unaffected by your opponent's ＜De-Digivolve＞ effects and get +3000 DP until your opponent's turn ends",
                "相手のターン終了まで相手の≪退化≫効果を受けずDP+3000する、自分のデジモン1体を選ぶ",
                "選擇我方1隻數碼寶貝，在對方回合結束前不受對方《退化》效果影響、DP值+3000",
                "选择我方1只数码宝贝，直到对方的回合结束为止不受到对方的《退化》效果影响，且DP+3000",
        ),
        LEAVE_GATE: PromptRef (
            "Play 1 play cost 4 or lower card from this Digimon's digivolution cards without paying the cost?",
                "コストを支払わず、このデジモンの進化元から登場コスト4以下のカードを1枚登場させる？",
                "不需耗費消耗值，從此數碼寶貝的進化元登場1張登場消耗值4以下的卡片？",
                "不支付费用，从此数码宝贝的进化源登场1张登场费用不高于4的卡牌？",
        ),
        LEAVE_PICK: PromptRef (
            "Choose a play cost 4 or lower card from this Digimon's digivolution cards to play",
                "登場させる、このデジモンの進化元の登場コスト4以下のカードを選ぶ",
                "選擇要登場的、此數碼寶貝進化元中登場消耗值4以下的卡片",
                "选择要登场的、此数码宝贝进化源中登场费用不高于4的卡牌",
        ),
        REDIRECT_GATE: PromptRef (
            "Change the attack target to this Digimon?",
                "アタック対象をこのデジモンに変更する？",
                "將攻擊對象變更為此數碼寶貝？",
                "将攻击目标变更为此数码宝贝？",
        ),
    }
    ex10_032("EX10-032") {
        HAND_MAIN_GATE: PromptRef (
            "Place 1 [Landramon] from your trash as 1 of your [Sunarizamon]'s bottom digivolution cards to digivolve it into this card for a digivolution cost of 3, ignoring digivolution requirements?",
                "自分のトラッシュから、「ランドラモン」1枚を自分の「スナリザモン」の進化元の下に置くことで、そのデジモンをこのカードに進化条件を無視して進化コスト3で進化させる？",
                "從我方廢卡區中，將1張「陸龍獸」放置在我方「沙蜥蝪獸」的進化元下面，將該數碼寶貝無視進化條件並耗費進化消耗值3進化成這張卡片？",
                "从我方的废弃区中，将1张“沙地龙兽”置于我方“沙蜥蜴兽”的进化源最下方，将该数码宝贝无视进化条件且支付3费用进化成此卡牌？",
        ),
        HAND_MAIN_HOST_PICK: PromptRef (
            "Choose 1 of your [Sunarizamon] to digivolve into this card",
                "このカードに進化させる自分の「スナリザモン」1体を選ぶ",
                "選擇我方1隻「沙蜥蝪獸」進化成這張卡片",
                "选择我方1只“沙蜥蜴兽”进化成此卡牌",
        ),
        COST_GATE: PromptRef (
            "Trash 1 [Mineral]/[Rock] trait digivolution card from your Digimon to give 1 of your [Mineral]/[Rock] trait Digimon ＜Collision＞, ＜Piercing＞ and +3000 DP until your opponent's turn ends?",
                "自分のデジモンの進化元から、特徴に「鉱物型」か「鉱石型」を持つカード1枚を破棄することで、相手のターン終了まで、特徴に「鉱物型」か「鉱石型」を持つ自分のデジモン1体に≪衝突≫と≪貫通≫とDP+3000を与える？",
                "從我方數碼寶貝的進化元中，廢除1張擁有「礦物型」或「礦石型」特徵的卡片，在對方回合結束前，使我方1隻擁有「礦物型」或「礦石型」特徵的數碼寶貝獲得《衝突》和《貫通》、DP值+3000？",
                "从我方数码宝贝的进化源中，丢弃1张拥有“矿物型”或“矿石型”特征的卡牌，直到对方的回合结束为止，使我方1只拥有“矿物型”或“矿石型”特征的数码宝贝获得《冲突》和《贯通》效果，且DP+3000？",
        ),
        COST_PICK: PromptRef (
            "Choose 1 [Mineral]/[Rock] trait digivolution card from your Digimon to trash",
                "自分のデジモンの進化元から、破棄する特徴に「鉱物型」か「鉱石型」を持つカード1枚を選ぶ",
                "從我方數碼寶貝的進化元中，選擇1張擁有「礦物型」或「礦石型」特徵的卡片廢除",
                "从我方数码宝贝的进化源中，选择1张拥有“矿物型”或“矿石型”特征的卡牌丢弃",
        ),
        GRANT_PICK: PromptRef (
            "Choose 1 of your [Mineral]/[Rock] trait Digimon to gain ＜Collision＞, ＜Piercing＞ and +3000 DP until your opponent's turn ends",
                "相手のターン終了まで、≪衝突≫と≪貫通≫を得てDP+3000する、特徴に「鉱物型」か「鉱石型」を持つ自分のデジモン1体を選ぶ",
                "選擇我方1隻擁有「礦物型」或「礦石型」特徵的數碼寶貝，在對方回合結束前，使其獲得《衝突》和《貫通》、DP值+3000",
                "选择我方1只拥有“矿物型”或“矿石型”特征的数码宝贝，直到对方的回合结束为止，使其获得《冲突》和《贯通》效果，且DP+3000",
        ),
        DEDIGI_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to ＜De-Digivolve 1＞",
                "≪退化1≫させる相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝進行《退化1》",
                "选择 1 只对方数码宝贝进行《退化1》",
        ),
    }
    ex10_033("EX10-033") {
        PLACE_GATE: PromptRef (
            "Place up to 3 [Mineral]/[Rock] cards from your trash as this Digimon's bottom digivolution cards?",
                "トラッシュの[鉱物型]/[鉱石型]のカードを3枚まで、このデジモンの一番下の進化元として置く？",
                "將你的廢卡區至多 3 張擁有「礦物型」/「礦石型」特徵的卡片放置在此數碼寶貝的進化元下面？",
                "将你的废弃区中最多 3 张拥有“矿物型”/“矿石型”特征的卡牌置于此数码宝贝的进化源最下方？",
        ),
        PLACE_PICK: PromptRef (
            "Choose up to 3 [Mineral]/[Rock] cards from your trash to place as this Digimon's bottom digivolution cards",
                "このデジモンの一番下の進化元として置く[鉱物型]/[鉱石型]のカードをトラッシュから3枚まで選ぶ",
                "選擇你的廢卡區至多 3 張擁有「礦物型」/「礦石型」特徵的卡片，放置在此數碼寶貝的進化元下面",
                "选择你的废弃区中最多 3 张拥有“矿物型”/“矿石型”特征的卡牌，置于此数码宝贝的进化源最下方",
        ),
        TRASH_GATE: PromptRef (
            "Trash up to 3 [Mineral]/[Rock] trait cards from your Digimon's digivolution cards to reduce 1 of your opponent's Digimon's play cost by 2 per card trashed until their turn ends?",
                "自分のデジモンの進化元から特徴に「鉱物型」/「鉱石型」を持つカード3枚までを破棄することで、相手のターン終了まで、相手のデジモン1体を破棄した1枚ごとに登場コスト-2する？",
                "從你的數碼寶貝的進化元中，廢除至多 3 張擁有「礦物型」/「礦石型」特徵的卡片，在對方回合結束前，每廢除 1 張卡片，對方 1 隻數碼寶貝的登場消耗值 -2？",
                "从你的数码宝贝的进化源中，丢弃最多 3 张拥有“矿物型”/“矿石型”特征的卡牌，直到对方的回合结束为止，每丢弃 1 张，对方 1 只数码宝贝的登场费用 -2？",
        ),
        TRASH_PICK: PromptRef (
            "Choose up to 3 [Mineral]/[Rock] digivolution cards from your Digimon to trash",
                "破棄する自分のデジモンの[鉱物型]/[鉱石型]の進化元を3枚まで選ぶ",
                "選擇至多 3 張要廢除的、你的數碼寶貝進化元中擁有「礦物型」/「礦石型」特徵的卡片",
                "选择最多 3 张要丢弃的、你的数码宝贝进化源中拥有“矿物型”/“矿石型”特征的卡牌",
        ),
        TARGET_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to reduce its play cost by 2 per card trashed until their turn ends",
                "相手のターン終了まで、破棄した1枚ごとに登場コスト-2する相手のデジモン1体を選ぶ",
                "選擇 1 隻對方數碼寶貝，在對方回合結束前，每廢除 1 張卡片，其登場消耗值 -2",
                "选择 1 只对方数码宝贝，直到对方的回合结束为止，每丢弃 1 张，其登场费用 -2",
        ),
    }
    ex10_034("EX10-034") {
        GRANT_TARGET: PromptRef (
            "Choose 1 of your opponent's Digimon to gain \"[Start of Your Main Phase] This Digimon attacks\" until your opponent's turn ends",
                "相手のターン終了まで「【自分のメインフェイズ開始時】このデジモンでアタックする。」の効果を与える相手のデジモン1体を選ぶ",
                "選擇對方1隻數碼寶貝，在對方回合結束前造成其「【我方主要階段開始時】使用此數碼寶貝進行攻擊。」的效果",
                "选择对方1只数码宝贝，直到对方的回合结束为止给与其“【我方的主要阶段开始时】用此数码宝贝进行攻击。”效果",
        ),
        TRASH_GATE: PromptRef (
            "Trash any 2 of this Digimon's digivolution cards so this Digimon gains ＜Security A. +1＞ and +3000 DP until your turn ends?",
                "このデジモンの進化元を選んで2枚破棄して、自分のターン終了までこのデジモンに≪Sアタック+1≫を与え、DP+3000する？",
                "選擇並廢除此數碼寶貝的2張進化元卡片，在我方回合結束前，此數碼寶貝獲得《S攻擊+1》、DP值+3000？",
                "选择并丢弃此数码宝贝的2张进化源，直到我方的回合结束为止，此数码宝贝获得《安防攻击+1》效果，且DP+3000？",
        ),
        TRASH_PICK: PromptRef (
            "Choose 2 of this Digimon's digivolution cards to trash",
                "破棄するこのデジモンの進化元を2枚選ぶ",
                "選擇要廢除的此數碼寶貝的 2 張進化元",
                "选择要丢弃的此数码宝贝的 2 张进化源",
        ),
    }
    ex10_035("EX10-035") {
        DEDIGIVOLVE_PICK: PromptRef (
            "Choose 2 of your opponent's Digimon to ＜De-Digivolve 2＞",
                "≪退化2≫させる相手のデジモンを2体選ぶ",
                "選擇 2 隻對方數碼寶貝進行《退化2》",
                "选择 2 只对方数码宝贝进行《退化2》",
        ),
        HAND_MAIN_GATE: PromptRef (
            "Play this card from your hand with the play cost reduced by 5? (it is deleted at turn end)",
                "このカードを登場コスト-5で登場させる？（ターン終了時に消滅する）",
                "從我方手牌中，將這張卡片耗費登場消耗值-5登場？（回合結束時，消滅以此效果登場的數碼寶貝）",
                "从我方手牌中，以需支付的登场费用-5登场此卡牌？（当回合结束时，消灭通过此效果登场的数码宝贝）",
        ),
    }
    ex10_036("EX10-036") {
        TRASH3_GATE: PromptRef (
            "Trash 3 [Mineral]/[Rock] digivolution cards from your Digimon to delete 1 of your opponent's Digimon and trash their top security card?",
                "自分のデジモンの[鉱物型]/[鉱石型]の進化元を3枚破棄して、相手のデジモンを1体消滅させ、相手のセキュリティを上から1枚破棄する？",
                "從我方數碼寶貝的進化元中，廢除 3 張擁有「礦物型」/「礦石型」特徵的卡片，消滅對方 1 隻數碼寶貝，並從對方安全區最上面廢除 1 張卡片？",
                "从我方数码宝贝的进化源中，丢弃 3 张拥有“矿物型”/“矿石型”特征的卡牌，消灭对方的 1 只数码宝贝，并丢弃对方安防区最上方的 1 张卡牌？",
        ),
        TRASH3_PICK: PromptRef (
            "Choose 3 [Mineral]/[Rock] digivolution cards from your Digimon to trash (delete an opponent Digimon and trash their top security)",
                "破棄する自分のデジモンの特徴に「鉱物型」/「鉱石型」を持つ進化元を3枚選ぶ（相手のデジモン1体を消滅させ、相手のセキュリティを上から1枚破棄する）",
                "選擇你的數碼寶貝進化元中 3 張擁有「礦物型」/「礦石型」特徵的卡片廢除（消滅對方 1 隻數碼寶貝，並從對方安全區最上面廢除 1 張卡片）",
                "选择你的数码宝贝进化源中 3 张拥有“矿物型”/“矿石型”特征的卡牌丢弃（消灭对方的 1 只数码宝贝，并丢弃对方安防区最上方的 1 张卡牌）",
        ),
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to delete",
                "消滅させる相手のデジモンを1体選ぶ",
                "選擇要消滅的對方數碼寶貝 1 隻",
                "选择要消灭的对方数码宝贝 1 只",
        ),
        PLACE_GATE: PromptRef (
            "Place 3 [Mineral]/[Rock] cards from your trash as this Digimon's bottom digivolution cards so it unsuspends?",
                "トラッシュの[鉱物型]/[鉱石型]のカードを3枚このデジモンの一番下の進化元として置き、アクティブにする？",
                "將你的廢卡區 3 張擁有「礦物型」/「礦石型」特徵的卡片放置在此數碼寶貝的進化元下面，並將此數碼寶貝置為活動狀態？",
                "将你的废弃区中 3 张拥有“矿物型”/“矿石型”特征的卡牌置于此数码宝贝的进化源最下方，并将此数码宝贝转换为活跃状态？",
        ),
        PLACE_PICK: PromptRef (
            "Choose 3 [Mineral]/[Rock] cards from your trash to place as this Digimon's bottom digivolution cards",
                "このデジモンの一番下の進化元として置く[鉱物型]/[鉱石型]のカードをトラッシュから3枚選ぶ",
                "選擇你的廢卡區 3 張擁有「礦物型」/「礦石型」特徵的卡片，放置在此數碼寶貝的進化元下面",
                "选择你的废弃区中 3 张拥有“矿物型”/“矿石型”特征的卡牌，置于此数码宝贝的进化源最下方",
        ),
    }
