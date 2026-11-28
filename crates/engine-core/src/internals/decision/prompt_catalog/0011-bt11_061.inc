    bt11_061("BT11-061") {
        GROUP_NAMED_ADD: HeadingRef (
            "[Snatchmon], [Destromon], [Galacticmon], or [Fusionize]",
                "「スナッチモン」か「デストロモン」か「ラグナモン」か「フュージョナイズ」",
                "「掠奪獸」或「殲滅獸」或「末日浩劫獸」或「化敵為己」",
                "“抢夺兽”或“歼灭兽”或“诸神黄昏兽”或“合体吸收”",
        ),
        GROUP_VEMMON_UNDER: HeadingRef (
            "[Vemmon]", "「ベムモン」", "「異眼獸」", "“贝姆兽”",
        ),
        MAIN_GATE: PromptRef (
            "Suspend this Digimon to reveal the top 3 cards of your deck, add up to 1 [Snatchmon]/[Destromon]/[Galacticmon]/[Fusionize] among them to your hand and place 1 [Vemmon] among them under this Digimon?",
                "このデジモンをレストさせて、自分のデッキの上から3枚オープンし、その中の「スナッチモン」「デストロモン」「ラグナモン」「フュージョナイズ」を1枚まで手札に加え、その中の「ベムモン」1枚をこのデジモンの進化元の一番下に置く？",
                "使此數碼寶貝休息，並從我方卡組最上面翻開 3 張卡片，將其中至多 1 張「掠奪獸」「殲滅獸」「末日浩劫獸」「化敵為己」加入手牌，並將其中 1 張「異眼獸」置於此數碼寶貝進化元最下面？",
                "将此数码宝贝转换为休息状态，并翻开我方卡组最上方的 3 张卡牌，将其中最多 1 张“抢夺兽”“歼灭兽”“诸神黄昏兽”“合体吸收”加入手牌，并将其中 1 张“贝姆兽”置于此数码宝贝进化源最下方？",
        ),
        NAME_PICK: PromptRef (
            "Add up to 1 revealed [Snatchmon]/[Destromon]/[Galacticmon]/[Fusionize] to your hand",
                "オープンしたカードから「スナッチモン」「デストロモン」「ラグナモン」「フュージョナイズ」を1枚まで手札に加える",
                "從翻開的卡片中選擇至多 1 張「掠奪獸」「殲滅獸」「末日浩劫獸」「化敵為己」加入手牌",
                "从翻开的卡牌中选择最多 1 张“抢夺兽”“歼灭兽”“诸神黄昏兽”“合体吸收”加入手牌",
        ),
        VEMMON_PICK: PromptRef (
            "Place 1 revealed [Vemmon] under this Digimon as its bottom digivolution card",
                "オープンした「ベムモン」を1枚このデジモンの進化元の一番下に置く",
                "將翻開的 1 張「異眼獸」置於此數碼寶貝進化元最下面",
                "将翻开的 1 张“贝姆兽”置于此数码宝贝进化源最下方",
        ),
    }
    bt11_062("BT11-062") {
        GROUP_GREYMON_XANTIBODY_NAME: HeadingRef (
            "card with [Greymon] or [X Antibody] in its name",
                "名称に「グレイモン」か「X抗体」を含むカード",
                "名稱包含「暴龍獸」或「X抗體」的卡片",
                "名称中包含“暴龙兽”或“X抗体”的卡牌",
        ),
        GROUP_BLACK_TAMER: HeadingRef (
            "black Tamer card",
                "黒のテイマーカード",
                "黑色馴獸師卡",
                "黑色驯兽师卡牌",
        ),
        NAME_PICK: PromptRef (
            "Add 1 revealed card with [Greymon] or [X Antibody] in its name to your hand",
                "オープンしたカードから、名称に「グレイモン」か「X抗体」を含むカードを1枚手札に加える",
                "從翻開的卡片中選擇 1 張名稱包含「暴龍獸」或「X抗體」的卡片加入手牌",
                "从翻开的卡牌中选择 1 张名称中包含“暴龙兽”或“X抗体”的卡牌加入手牌",
        ),
        TAMER_PICK: PromptRef (
            "Add 1 revealed black Tamer card to your hand",
                "オープンしたカードから、黒のテイマーカードを1枚手札に加える",
                "從翻開的卡片中選擇 1 張黑色馴獸師卡加入手牌",
                "从翻开的卡牌中选择 1 张黑色驯兽师卡牌加入手牌",
        ),
        PREVENT_GATE: PromptRef (
            "Place 1 [X Antibody] from this Digimon's digivolution cards at the bottom of its owner's deck to prevent this Digimon from being deleted or returned to hand or deck?",
                "このデジモンの進化元から「X抗体」を1枚デッキの下に戻して、消滅せず、手札、デッキに戻らないようにする？",
                "將此數碼寶貝進化元中的 1 張「X抗體」放回卡組下面，使此數碼寶貝不會消滅，不會放回手牌、卡組？",
                "将此数码宝贝进化源中的 1 张“X抗体”放回到卡组最下方，使此数码宝贝不会被消灭，不会放回到手牌、卡组？",
        ),
        PREVENT_COST_PICK: PromptRef (
            "Choose the [X Antibody] card in this Digimon's digivolution cards to place at the bottom of its owner's deck",
                "デッキの下に戻す、このデジモンの進化元の「X抗体」を1枚選ぶ",
                "選擇要放回卡組下面的此數碼寶貝進化元中的「X抗體」",
                "选择要放回到卡组最下方的此数码宝贝进化源中的“X抗体”",
        ),
    }
    bt11_063("BT11-063") {
        TRASH_GATE: PromptRef (
            "Trash 1 card with [Numemon], [Sukamon], [Nanimon], or [Etemon] in its name from your hand to ＜Draw 2＞?",
                "自分の手札から名称に「ヌメモン」か「スカモン」か「ナニモン」か「エテモン」を含むカード1枚を破棄して、≪2ドロー≫する？",
                "從我方手牌中，廢除1張名稱包含「鼻涕獸」或「大便獸」或「亞伯獸」或「悟空獸」的卡片，並《2抽》？",
                "从我方手牌中，丢弃1张名称中包含“鼻涕兽”或“大便兽”或“什么兽”或“猿猴兽”的卡牌，并《抽2张卡》？",
        ),
        TRASH_PICK: PromptRef (
            "Trash 1 card with [Numemon], [Sukamon], [Nanimon], or [Etemon] in its name from your hand to ＜Draw 2＞",
                "自分の手札から名称に「ヌメモン」か「スカモン」か「ナニモン」か「エテモン」を含むカードを1枚破棄して≪2ドロー≫",
                "從我方手牌廢除1張名稱包含「鼻涕獸」或「大便獸」或「亞伯獸」或「悟空獸」的卡片，《2抽》",
                "从我方手牌丢弃1张名称中包含“鼻涕兽”或“大便兽”或“什么兽”或“猿猴兽”的卡牌，《抽2张卡》",
        ),
    }
    bt11_064("BT11-064") {
        PREVENT_GATE: PromptRef (
            "Place 1 [X Antibody] from this Digimon's digivolution cards at the bottom of its owner's deck to prevent it from leaving play?",
                "このデジモンの進化元から[X抗体]を1枚デッキの下に戻して、場を離れるのを防ぐ？",
                "將此數碼寶貝進化元中的 1 張「X抗體」放回卡組下面，以防止其離場？",
                "将此数码宝贝进化源中的 1 张“X抗体”放回到卡组最下方，以防止其离场？",
        ),
        PREVENT_COST_PICK: PromptRef (
            "Choose the [X Antibody] digivolution card to place at the bottom of the deck",
                "デッキの下に戻す進化元の[X抗体]を1枚選ぶ",
                "選擇要放回卡組下面的進化元「X抗體」",
                "选择要放回到卡组最下方的进化源“X抗体”",
        ),
    }
    bt11_065("BT11-065") {
        PLACE_GATE: PromptRef (
            "Place up to 2 [Vemmon] from your trash under this Digimon as its bottom digivolution cards?",
                "自分のトラッシュから「ベムモン」を2枚までこのデジモンの進化元の一番下に置く？",
                "從我方廢卡區中將至多 2 張「異眼獸」放置在此數碼寶貝的進化元下面？",
                "从我方的废弃区中将最多 2 张“贝姆兽”置于此数码宝贝的进化源最下方？",
        ),
    }
    bt11_068("BT11-068") {
        TAMER_PLAY_PICK: PromptRef (
            "Play 1 revealed Tamer card with play cost 4 or less without paying the cost?",
                "オープンした登場コスト4以下のテイマーカード1枚をコストを支払わず登場させる？",
                "不需耗費消耗值登場翻開的 1 張登場消耗值4以下的馴獸師卡？",
                "不支付费用登场翻开的 1 张登场费用不高于4的驯兽师卡牌？",
        ),
        BLOCKER_PICK: PromptRef (
            "Choose 1 of your Digimon to gain ＜Blocker＞ until the end of your opponent's next turn",
                "次の相手のターン終了まで≪ブロッカー≫を得る自分のデジモンを1体選ぶ",
                "選擇 1 隻我方數碼寶貝獲得《格擋》，在下一個對方回合結束前",
                "选择 1 只我方数码宝贝获得《阻挡者》，直到下个对方的回合结束为止",
        ),
    }
    bt11_069("BT11-069") {
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with 6000 DP or less to delete",
                "消滅させるDP6000以下の相手のデジモンを1体選ぶ",
                "選擇要消滅的1隻DP值6000以下的對方數碼寶貝",
                "选择要消灭的1只DP不高于6000的对方数码宝贝",
        ),
    }
    bt11_070("BT11-070") {
        GROUP_VEMMON_UNDER: HeadingRef (
            "[Vemmon]", "「ベムモン」", "「異眼獸」", "“贝姆兽”",
        ),
        VEMMON_PICK: PromptRef (
            "Place 1 revealed [Vemmon] under this Digimon as its bottom digivolution card",
                "オープンした「ベムモン」を1枚このデジモンの進化元の一番下に置く",
                "將翻開的 1 張「異眼獸」置於此數碼寶貝進化元最下面",
                "将翻开的 1 张“贝姆兽”置于此数码宝贝进化源最下方",
        ),
        DELETE_TAMER: PromptRef (
            "Choose 1 of your opponent's Tamers to delete",
                "消滅させる相手のテイマーを1体選ぶ",
                "選擇要消滅的 1 隻對方馴獸師",
                "选择要消灭的 1 张对方驯兽师",
        ),
        SWITCH_GATE: PromptRef (
            "Place 2 [Vemmon] from 1 of your [Galacticmon]'s digivolution cards at the bottom of their decks to switch the attack to this Digimon?",
                "自分の「ラグナモン」1体の進化元から「ベムモン」2枚をデッキの下に戻して、アタックの対象をこのデジモンに変更する？",
                "從我方 1 隻「末日浩劫獸」的進化元將 2 張「異眼獸」放回卡組下面，將攻擊對象變為此數碼寶貝？",
                "从我方 1 只“诸神黄昏兽”的进化源将 2 张“贝姆兽”放回到卡组最下方，将攻击对象变更为此数码宝贝？",
        ),
        GALACTI_PICK: PromptRef (
            "Choose 1 of your [Galacticmon] to place 2 [Vemmon] from under it at the bottom of your deck",
                "進化元から「ベムモン」2枚をデッキの下に戻す自分の「ラグナモン」を1体選ぶ",
                "選擇要從其進化元將 2 張「異眼獸」放回卡組下面的 1 隻我方「末日浩劫獸」",
                "选择要从其进化源将 2 张“贝姆兽”放回到卡组最下方的 1 只我方“诸神黄昏兽”",
        ),
        VEMMON_COST_PICK: PromptRef (
            "Choose 2 [Vemmon] under that [Galacticmon] to place at the bottom of their owners' decks",
                "デッキの下に戻す、その「ラグナモン」の進化元の「ベムモン」を2枚選ぶ",
                "選擇要放回卡組下面的、該「末日浩劫獸」進化元中的 2 張「異眼獸」",
                "选择要放回到卡组最下方的、该“诸神黄昏兽”进化源中的 2 张“贝姆兽”",
        ),
    }
    bt11_071("BT11-071") {
        PLACE_PICK: PromptRef (
            "Choose a Digimon card with [Knightmon] in its name or [Bagra Army] in its traits from your hand or trash to place under this Digimon as its top digivolution card",
                "このデジモンの進化元の1番上に置く、自分の手札かトラッシュの名称に「ナイトモン」を含むか、特徴に「バグラ軍」を持つデジモンカードを1枚選ぶ",
                "選擇我方手牌或廢卡區中 1 張名稱包含「騎士獸」、或擁有「巴古拉軍」特徵的數碼寶貝卡，放在此數碼寶貝的進化元最上面",
                "选择我方手牌或废弃区中 1 张名称中包含“骑士兽”或拥有“巴格拉军”特征的数码宝贝卡牌，置于此数码宝贝的进化源最上方",
        ),
        DEDIGI_PICK: PromptRef (
            "Choose 3 of your opponent's Digimon to ＜De-Digivolve 1＞",
                "≪退化1≫する相手のデジモンを3体選ぶ",
                "選擇 3 隻對方數碼寶貝進行《退化1》",
                "选择 3 只对方数码宝贝进行《退化1》",
        ),
        RETURN_PICK: PromptRef (
            "Choose up to 2 black and/or purple Digimon cards in your trash to return to your hand",
                "手札に戻す自分のトラッシュの黒か紫のデジモンカードを2枚まで選ぶ",
                "選擇至多 2 張我方廢卡區的黑色或紫色數碼寶貝卡放回手牌",
                "选择最多 2 张我方废弃区的黑色或紫色数码宝贝卡牌放回到手牌中",
        ),
    }
    bt11_072("BT11-072") {
        GROUP_ANALOGMAN: HeadingRef (
            "[Analogman]", "「アナログマン」", "「類比人」", "“类比人”",
        ),
        GROUP_CYBORG_MACHINE: HeadingRef (
            "card with [Cyborg] or [Machine] in its traits",
                "特徴に「サイボーグ型」か「マシーン型」を持つカード",
                "擁有「生化型」或「機械型」特徵的卡片",
                "拥有“改造型”或“机械型”特征的卡牌",
        ),
        ANALOG_PICK: PromptRef (
            "Add 1 revealed [Analogman] to your hand",
                "オープンしたカードから「アナログマン」を1枚手札に加える",
                "從翻開的卡片中選擇 1 張「類比人」加入手牌",
                "从翻开的卡牌中选择1张“类比人”加入手牌",
        ),
        CYBORG_PICK: PromptRef (
            "Choose 1 revealed card with [Cyborg] or [Machine] in its traits to add to your hand or place under this Digimon as its bottom digivolution card",
                "オープンした特徴に「サイボーグ型」か「マシーン型」を持つカードを1枚選び、手札に加えるか、このデジモンの進化元の下に置く",
                "選擇翻開的1張擁有「生化型」或「機械型」特徵的卡片，加入手牌或放置在此數碼寶貝的進化元下面",
                "选择翻开的1张拥有“改造型”或“机械型”特征的卡牌，加入手牌或置于此数码宝贝的进化源最下方",
        ),
        CYBORG_MODE: PromptRef (
            "Add the card with [Cyborg] or [Machine] in its traits to your hand, or place it under this Digimon as its bottom digivolution card?",
                "特徴に「サイボーグ型」か「マシーン型」を持つカードを手札に加えるか、このデジモンの進化元の下に置くか選ぶ",
                "將該擁有「生化型」或「機械型」特徵的卡片加入手牌，或放置在此數碼寶貝的進化元下面？",
                "将该拥有“改造型”或“机械型”特征的卡牌加入手牌，或置于此数码宝贝的进化源最下方？",
        ),
        MODE_HAND: PromptRef (
            "Add to hand", "手札に加える", "加入手牌", "加入手牌",
        ),
        MODE_UNDER_BOTTOM: PromptRef (
            "Place under this Digimon as its bottom digivolution card",
                "このデジモンの進化元の一番下に置く",
                "放置在此數碼寶貝的進化元下面",
                "置于此数码宝贝进化源最下方",
        ),
        ONDEL_GATE: PromptRef (
            "Return 1 of your [Analogman]s in play to the bottom of its owner's deck to play 1 [Machinedramon] from your hand without paying the cost?",
                "自分の「アナログマン」1体をデッキの下に戻して、自分の手札から「ムゲンドラモン」1枚をコストを支払わずに登場させる？",
                "將場上我方1隻「類比人」放回卡組下面，從我方手牌中，將1張「機械邪龍獸」不需耗費消耗值登場？",
                "将场上我方1张“类比人”放回到卡组最下方，并从我方手牌中，不支付费用登场1张“无限龙兽”？",
        ),
        ONDEL_ANALOG_PICK: PromptRef (
            "Choose 1 of your [Analogman]s in play to return to the bottom of its owner's deck",
                "デッキの下に戻す自分の「アナログマン」を1体選ぶ",
                "選擇要放回卡組下面的場上我方1隻「類比人」",
                "选择要放回到卡组最下方的场上我方1张“类比人”",
        ),
        ONDEL_PLAY_PICK: PromptRef (
            "Choose the [Machinedramon] in your hand to play without paying the cost",
                "コストを支払わず登場させる手札の「ムゲンドラモン」を選ぶ",
                "選擇我方手牌中要不需耗費消耗值登場的「機械邪龍獸」",
                "选择我方手牌中要不支付费用登场的“无限龙兽”",
        ),
    }
    bt11_073("BT11-073") {
        RETURN_GATE: PromptRef (
            "Return 1 level 6 Digimon (not [Justimon: Accel Arm]) from this Digimon's digivolution cards to hand for ＜Security Attack +1＞ and ＜Piercing＞?",
                "進化元のLv.6デジモン（「ジャスティモン:アクセルアーム」以外）を1枚持ち主の手札に戻して、≪セキュリティアタック+1≫と≪貫通≫を得る？",
                "將進化元中 1 張Lv.6 數碼寶貝（非「裁決獸:加速臂」）放回持有者手牌，獲得《安全區攻擊+1》與《貫通》？",
                "将进化源中 1 张Lv.6 数码宝贝（非“正义兽：加速武装”）放回持有者手牌，获得《安防攻击+1》与《贯通》？",
        ),
        RETURN_PICK: PromptRef (
            "Choose the level 6 digivolution card to return to its owner's hand",
                "持ち主の手札に戻すLv.6の進化元を1枚選ぶ",
                "選擇要放回持有者手牌的Lv.6 進化元",
                "选择要放回持有者手牌的Lv.6 进化源",
        ),
        DIGIVOLVE_GATE: PromptRef (
            "Digivolve into a Digimon card with [Justimon] in its name (other than [Justimon: Accel Arm]) in your hand for cost 2, ignoring its requirements?",
                "手札の名称に[ジャスティモン]を含むデジモンカード（「ジャスティモン:アクセルアーム」以外）に、進化条件を無視してコスト2で進化する？",
                "耗費進化消耗值 2、無視進化條件，進化成手牌中名稱包含「裁決獸」的數碼寶貝卡（非「裁決獸:加速臂」）？",
                "支付进化费用 2、无视进化条件，进化成手牌中名称中包含“正义兽”的数码宝贝卡牌（非“正义兽：加速武装”）？",
        ),
        DIGIVOLVE_PICK: PromptRef (
            "Choose the Digimon card with [Justimon] in its name in your hand to digivolve into",
                "進化先となる手札の名称に[ジャスティモン]を含むデジモンカードを選ぶ",
                "選擇要進化成的手牌中名稱包含「裁決獸」的數碼寶貝卡",
                "选择要进化成的手牌中名称中包含“正义兽”的数码宝贝卡牌",
        ),
    }
    bt11_074("BT11-074") {
        SWITCH_GATE: PromptRef (
            "Switch the target of the attack to this Digimon?",
                "アタックの対象をこのデジモンに変更する？",
                "將攻擊對象變為此數碼寶貝？",
                "将攻击目标切换为此数码宝贝？",
        ),
        DELETE_GATE: PromptRef (
            "Delete 1 of your opponent's Digimon with the lowest play cost?",
                "登場コストが最も低い相手のデジモンを1体消滅させる？",
                "消滅 1 隻登場消耗值最低的對方數碼寶貝？",
                "消灭 1 只登场费用最低的对方数码宝贝？",
        ),
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's lowest-play-cost Digimon to delete",
                "消滅させる、登場コストが最も低い相手のデジモンを1体選ぶ",
                "選擇要消滅的 1 隻登場消耗值最低的對方數碼寶貝",
                "选择要消灭的 1 只登场费用最低的对方数码宝贝",
        ),
    }
    bt11_076("BT11-076") {
        COST_GATE: PromptRef (
            "Delete another of your Digimon to pay this effect’s cost?",
                "この効果のコストとして他の自分のデジモン1体を消滅させる？",
                "消滅另 1 隻我方數碼寶貝以支付此效果的費用？",
                "消灭另 1 只我方数码宝贝以支付此效果的费用？",
        ),
        COST_PICK: PromptRef (
            "Choose 1 of your other Digimon to delete (cost)",
                "コストとして消滅させる、他の自分のデジモンを1体選ぶ",
                "選擇要消滅作為費用的另 1 隻我方數碼寶貝",
                "选择要消灭作为费用的另 1 只我方数码宝贝",
        ),
        VICTIM_PICK: PromptRef (
            "Choose 1 unsuspended opponent Digimon (level ≤ the deleted Digimon's) to delete",
                "消滅させる、消滅したデジモンのLv.以下のアクティブな相手のデジモンを1体選ぶ",
                "選擇要消滅的對方數碼寶貝（活動狀態、Lv.在被消滅者的Lv.以下）",
                "选择要消灭的对方数码宝贝（活跃状态、等级不高于被消灭者）",
        ),
    }
    bt11_077("BT11-077") {
        GROUP_BAGRA_ARMY: HeadingRef (
            "card with [Bagra Army] in its traits",
                "特徴に「バグラ軍」を持つカード",
                "擁有「巴古拉軍」特徵的卡片",
                "拥有“巴格拉军”特征的卡牌",
        ),
        DELETE_GATE: PromptRef (
            "Delete this Digimon to reveal the top 5 cards of your deck?",
                "このデジモンを消滅させて自分のデッキの上から5枚オープンする？",
                "消滅此數碼寶貝，從我方卡組最上面翻開 5 張卡片？",
                "消灭此数码宝贝，翻开我方卡组最上方的 5 张卡牌？",
        ),
        REVEAL_PICK: PromptRef (
            "Add 1 revealed card with [Bagra Army] in its traits to your hand",
                "オープンしたカードから、特徴に「バグラ軍」を持つカードを1枚手札に加える",
                "從翻開的卡片中選擇 1 張擁有「巴古拉軍」特徵的卡片加入手牌",
                "从翻开的卡牌中选择 1 张拥有“巴格拉军”特征的卡牌加入手牌",
        ),
    }
    bt11_081("BT11-081") {
        TRASH_GATE: PromptRef (
            "Trash 1 of this Digimon's digivolution cards to ＜Draw 2＞?",
                "このデジモンの進化元を1枚破棄して、≪2ドロー≫する？",
                "廢除此數碼寶貝的 1 張進化元以 《2抽》？",
                "丢弃此数码宝贝的 1 张进化源以 《抽2张卡》？",
        ),
    }
    bt11_082("BT11-082") {
        PLAY_DAMEMON_GATE: PromptRef (
            "Play 1 [Damemon] from your trash suspended without paying the cost?",
                "トラッシュから[ダメモン]1枚をレスト状態で、コストを支払わずに登場させる？",
                "從廢卡區將 1 張「不行獸」以休息狀態不需耗費消耗值登場？",
                "从废弃区将 1 张“不行兽”以休息状态不支付费用登场？",
        ),
        PLAY_DAMEMON_PICK: PromptRef (
            "Choose a [Damemon] in your trash to play suspended",
                "レスト状態で登場させるトラッシュの[ダメモン]を選ぶ",
                "選擇要以休息狀態登場的廢卡區中「不行獸」",
                "选择要以休息状态登场的废弃区中“不行兽”",
        ),
    }
    bt11_083("BT11-083") {
        TRASH_GATE: PromptRef (
            "Trash 1 card in your hand (then you may return 1 [Mirei Mikagura] or 1 card with [Angel], [Archangel], or [Fallen Angel] in its traits from your trash to your hand)?",
                "自分の手札を1枚破棄する（そうしたとき、自分のトラッシュから「御神楽ミレイ」か特徴に「天使型」か「大天使型」か「堕天使型」を持つカード1枚を手札に戻せる）？",
                "廢除我方手牌中 1 張卡片（同時可從我方廢卡區中將 1 張「御神樂米蕾」或擁有「天使型」或「大天使型」或「墮天使型」特徵的卡片放回手牌）？",
                "丢弃我方手牌中 1 张卡牌（那样做时可从我方废弃区中将 1 张“御神乐美丽”或拥有“天使型”或“大天使型”或“堕天使型”特征的卡牌放回到手牌中）？",
        ),
        TRASH_PICK: PromptRef (
            "Choose the card in your hand to trash",
                "破棄する自分の手札を1枚選ぶ",
                "選擇要廢除的我方手牌",
                "选择要丢弃的我方手牌",
        ),
        RETURN_PICK: PromptRef (
            "Choose 1 [Mirei Mikagura] or 1 card with [Angel], [Archangel], or [Fallen Angel] in its traits in your trash to return to your hand",
                "手札に戻す、自分のトラッシュの「御神楽ミレイ」か特徴に「天使型」か「大天使型」か「堕天使型」を持つカードを1枚選ぶ",
                "選擇要放回手牌的我方廢卡區中「御神樂米蕾」或擁有「天使型」或「大天使型」或「墮天使型」特徵的卡片",
                "选择要放回到手牌中的我方废弃区中“御神乐美丽”或拥有“天使型”或“大天使型”或“堕天使型”特征的卡牌",
        ),
    }
    bt11_084("BT11-084") {
        TRASH_PICK: PromptRef (
            "Choose 2 cards in your hand to trash",
                "手札から2枚を選んで破棄する",
                "選擇我方手牌中的2張卡片廢除",
                "选择我方手牌中的2张卡牌丢弃",
        ),
    }
    bt11_085("BT11-085") {
        PLAY_GATE: PromptRef (
            "Play 1 purple/blue level 3 Digimon from one of your purple/blue Digimon's digivolution cards for free?",
                "自分の紫か青のデジモンの進化元から、紫か青のLv.3デジモンを1枚コストを支払わず登場させる？",
                "從我方紫色或藍色數碼寶貝的進化元中，不需耗費消耗值登場 1 張紫色或藍色 Lv.3 數碼寶貝？",
                "从我方紫色或蓝色数码宝贝的进化源中，不支付费用登场 1 张紫色或蓝色 Lv.3 数码宝贝？",
        ),
        CARD_PICK: PromptRef (
            "Choose the purple/blue level 3 Digimon digivolution card to play",
                "登場させる、紫か青のLv.3デジモンの進化元カードを選ぶ",
                "選擇要登場的紫色或藍色 Lv.3 數碼寶貝進化元卡",
                "选择要登场的紫色或蓝色 Lv.3 数码宝贝进化源卡",
        ),
    }
    bt11_086("BT11-086") {
        PLAY_GATE: PromptRef (
            "Play purple level 4 or lower Digimon cards or level 4 or lower Digimon cards with [Xros Heart] in their traits from your trash without paying the cost?",
                "自分のトラッシュから紫のLv.4以下のデジモンカードか特徴に「クロスハート」を持つLv.4以下のデジモンカードを、コストを支払わずに登場させる？",
                "從我方廢卡區中不需耗費消耗值登場紫色Lv.4以下的數碼寶貝卡或擁有「Xros Heart」特徵Lv.4以下的數碼寶貝卡？",
                "从我方的废弃区中不支付费用登场等级不高于Lv.4的紫色数码宝贝卡牌或拥有“Xros Heart”特征且等级不高于Lv.4的数码宝贝卡牌？",
        ),
        PLAY_PICK: PromptRef (
            "Choose the purple level 4 or lower Digimon cards or level 4 or lower Digimon cards with [Xros Heart] in their traits to play from your trash without paying the cost",
                "コストを支払わずに登場させる、自分のトラッシュの紫のLv.4以下のデジモンカードか特徴に「クロスハート」を持つLv.4以下のデジモンカードを選ぶ",
                "選擇要不需耗費消耗值登場的我方廢卡區中紫色Lv.4以下的數碼寶貝卡或擁有「Xros Heart」特徵Lv.4以下的數碼寶貝卡",
                "选择要不支付费用登场的我方废弃区中等级不高于Lv.4的紫色数码宝贝卡牌或拥有“Xros Heart”特征且等级不高于Lv.4的数码宝贝卡牌",
        ),
    }
    bt11_087("BT11-087") {
        ADD_PICK: PromptRef (
            "Add up to 2 cards with [Bagra Army] in one of their traits from your trash to your hand",
                "自分のトラッシュから特徴に「バグラ軍」を含むカードを2枚まで手札に加える",
                "從我方廢卡區將至多2張含有「巴古拉軍」特徵的卡片加入手牌",
                "从我方废弃区将最多2张特征中包含“巴格拉军”的卡牌加入手牌",
        ),
        PLACE_PICK: PromptRef (
            "Place up to 2 Digimon cards with [Bagra Army] in their traits from your trash under 1 of your Tamers",
                "自分のトラッシュから特徴に「バグラ軍」を持つデジモンカードを2枚まで自分のテイマー1体の下に置く",
                "從我方廢卡區將至多2張擁有「巴古拉軍」特徵的數碼寶貝卡放置在我方1隻馴獸師下面",
                "从我方废弃区将最多2张拥有“巴格拉军”特征的数码宝贝卡牌置于我方1张驯兽师下方",
        ),
        PLACE_TAMER_PICK: PromptRef (
            "Choose 1 of your Tamers to place the cards under",
                "カードを下に置く自分のテイマーを1体選ぶ",
                "選擇我方1隻馴獸師，將卡片放置在其下面",
                "选择我方1张驯兽师，将卡牌置于其下方",
        ),
        MOVE_GATE: PromptRef (
            "Trash 1 of this Digimon's digivolution cards to give the moved Digimon \"[When Attacking] Lose 3 memory\" for the turn?",
                "このデジモンの進化元を1枚破棄して、このターンの間、移動した相手のデジモンに「【アタック時】メモリー-3。」の効果を与える？",
                "廢除此數碼寶貝的1張進化元卡，在這個回合，造成移動的對方數碼寶貝「【攻擊時】記憶體-3。」的效果？",
                "丢弃此数码宝贝的1张进化源，本回合中，给与移动的对方数码宝贝“【攻击时】内存值-3。”效果？",
        ),
    }
    bt11_088("BT11-088") {
        HAND_TRASH_PICK: PromptRef (
            "Look at your opponent's hand and choose 1 card to trash",
                "相手の手札を見て、破棄するカードを1枚選ぶ",
                "查看對方手牌，選擇 1 張廢除",
                "查看对方手牌，选择 1 张丢弃",
        ),
        PLACE_SOURCE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to place as the bottom digivolution card of another of their Digimon",
                "相手の他のデジモンの進化元の一番下に置く相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝，置於對方另 1 隻數碼寶貝的進化元最下面",
                "选择 1 只对方数码宝贝，置于对方另 1 只数码宝贝的进化源最下方",
        ),
        PLACE_HOST_PICK: PromptRef (
            "Choose 1 of your opponent's other Digimon to place the chosen Digimon under as its bottom digivolution card",
                "選んだデジモンを進化元の一番下に置く相手の他のデジモンを1体選ぶ",
                "選擇對方另 1 隻數碼寶貝，將所選數碼寶貝置於其進化元最下面",
                "选择对方另 1 只数码宝贝，将所选数码宝贝置于其进化源最下方",
        ),
        SECURITY_TRASH_GATE: PromptRef (
            "Trash 1 of this Digimon's digivolution cards to trash the top card of your opponent's security stack?",
                "このデジモンの進化元を1枚破棄して、相手のセキュリティの上から1枚を破棄する？",
                "廢除此數碼寶貝 1 張進化元，廢除對方安全區最上面 1 張？",
                "丢弃此数码宝贝 1 张进化源，丢弃对方安防区最上方 1 张？",
        ),
    }
    bt11_089("BT11-089") {
        ADD_PROMPT: PromptRef (
            "Add 1 revealed red Digimon card with [Vaccine] in its traits to your hand",
                "オープンしたカードから特徴に「ワクチン種」を持つ赤のデジモンカード1枚を手札に加える",
                "從翻開的卡片中將 1 張擁有「疫苗種」特徵的紅色數碼寶貝卡加入手牌",
                "从翻开的卡牌中将 1 张拥有“疫苗种”特征的红色数码宝贝卡牌加入手牌",
        ),
        RUSH_GATE: PromptRef (
            "Suspend this Tamer to give that Digimon ＜Rush＞ for the turn?",
                "このテイマーをレストさせることで、そのデジモンにこのターン≪速攻≫を与える？",
                "使此馴獸師休息，使該數碼寶貝在這個回合獲得《速攻》？",
                "将此驯兽师转换为休息状态，使该数码宝贝在本回合获得《速攻》？",
        ),
    }
    bt11_090("BT11-090") {
        JAMMING_PICK: PromptRef (
            "Choose 1 of your Digimon with [Gaomon] or [Gaogamon] in its name to gain ＜Jamming＞ for the turn",
                "このターンの間、≪ジャミング≫を与える名称に「ガオモン」か「ガオガモン」を含む自分のデジモンを1体選ぶ",
                "選擇我方1隻名稱包含「迦奧獸」或「迦奧迦獸」的數碼寶貝，使其在這個回合獲得《干擾》",
                "选择我方1只名称中包含“加奥兽”或“加奥加兽”的数码宝贝，使其本回合获得《干扰》",
        ),
        MEMORY_GATE: PromptRef (
            "Suspend this Tamer to gain 1 memory?",
                "このテイマーをレストさせることで、メモリー+1？",
                "使此馴獸師休息，記憶體+1？",
                "将此驯兽师转换为休息状态，内存值+1？",
        ),
    }
    bt11_091("BT11-091") {
        SUSPEND_GATE: PromptRef (
            "Suspend this Tamer to reduce the digivolution cost by 1?",
                "このテイマーをレストさせることで、進化コストを-1する？",
                "使此馴獸師休息，使進化消耗值 -1？",
                "将此驯兽师转换为休息状态，使进化费用 -1？",
        ),
    }
    bt11_092("BT11-092") {
        TRASH_GATE: PromptRef (
            "Trash 1 level 5 card with [Cyborg] in its traits from your hand to ＜Draw 1＞ and gain 1 memory?",
                "自分の手札から特徴に「サイボーグ型」を持つLv.5のカードを1枚破棄して、≪1ドロー≫し、メモリー+1？",
                "從我方手牌中廢除 1 張擁有「生化型」特徵的 Lv.5 卡片，《1抽》，記憶體+1？",
                "从我方的手牌中丢弃 1 张拥有“改造型”特征的 Lv.5 卡牌，《抽1张卡》，内存值+1？",
        ),
        TRASH_PICK: PromptRef (
            "Choose the level 5 card with [Cyborg] in its traits in your hand to trash",
                "破棄する自分の手札の特徴に「サイボーグ型」を持つLv.5のカードを選ぶ",
                "選擇要廢除的我方手牌中擁有「生化型」特徵Lv.5的卡片",
                "选择要丢弃的我方手牌中拥有“改造型”特征的Lv.5卡牌",
        ),
        SWITCH_GATE: PromptRef (
            "Suspend this Tamer to switch the attack to 1 of your level 6 Digimon with [Machine] in its traits?",
                "このテイマーをレストさせることで、アタックの対象を特徴に「マシーン型」を持つLv.6の自分のデジモン1体に変更する？",
                "使此馴獸師休息，將攻擊對象變為我方 1 隻擁有「機械型」特徵的 Lv.6 數碼寶貝？",
                "将此驯兽师转换为休息状态，并将攻击对象变更为我方 1 只拥有“机械型”特征的 Lv.6 数码宝贝？",
        ),
        SWITCH_PICK: PromptRef (
            "Choose your level 6 Digimon with [Machine] in its traits to switch the attack onto",
                "アタックの対象を変更する特徴に「マシーン型」を持つLv.6の自分のデジモンを選ぶ",
                "選擇要將攻擊對象變為的我方擁有「機械型」特徵Lv.6的數碼寶貝",
                "选择要将攻击对象变更为的我方拥有“机械型”特征的Lv.6数码宝贝",
        ),
    }
    bt11_093("BT11-093") {
        DP_GATE: PromptRef (
            "Suspend this Tamer to give that Digimon +2000 DP until the end of your opponent's turn?",
                "このテイマーをレストさせることで、そのデジモンを次の相手のターン終了までDP+2000する？",
                "使此馴獸師休息，使該數碼寶貝在下一個對方回合結束前DP值+2000？",
                "将此驯兽师转换为休息状态，使该数码宝贝在下个对方的回合结束前 DP +2000？",
        ),
    }
    bt11_094("BT11-094") {
        SUSPEND_GATE: PromptRef (
            "Suspend this Tamer to play the OTHER of [Angewomon]/[LadyDevimon] from your hand for free?",
                "このテイマーをレストさせることで、進化先とは異なる「エンジェウーモン」/「レディーデビモン」を手札からコストを支払わず登場させる？",
                "使此馴獸師休息，從手牌不需耗費消耗值登場與進化對象不同名稱的「天女獸」/「女惡魔獸」？",
                "将此驯兽师转换为休息状态，从手牌不支付费用登场与进化对象不同名称的“天女兽”/“女恶魔兽”？",
        ),
        PLAY_PICK: PromptRef (
            "Choose the card in your hand to play for free",
                "コストを支払わず登場させる手札のカードを選ぶ",
                "選擇要不需耗費消耗值登場的手牌卡片",
                "选择要不支付费用登场的手牌卡牌",
        ),
    }
    bt11_095("BT11-095") {
        STORE_GATE: PromptRef (
            "Place 1 Digimon card with [Xros Heart] or [Blue Flare] in its traits from your hand under this Tamer to ＜Draw 1＞ and gain 1 memory?",
                "自分の手札から特徴に「クロスハート」か「ブルーフレア」を持つデジモンカード1枚をこのテイマーの下に置き、≪1ドロー≫し、メモリー+1？",
                "從我方手牌中將 1 張擁有「Xros Heart」或「Blue Flare」特徵的數碼寶貝卡放置在此馴獸師下面，《1抽》，記憶體+1？",
                "从我方的手牌中将 1 张拥有“Xros Heart”或“蓝色闪耀”特征的数码宝贝卡牌置于此驯兽师的下方，《抽1张卡》，内存值+1？",
        ),
        STORE_PICK: PromptRef (
            "Choose 1 Digimon card with [Xros Heart] or [Blue Flare] in its traits in your hand to place under this Tamer",
                "このテイマーの下に置く、自分の手札の特徴に「クロスハート」か「ブルーフレア」を持つデジモンカードを1枚選ぶ",
                "選擇要放置在此馴獸師下面的我方手牌中 1 張擁有「Xros Heart」或「Blue Flare」特徵的數碼寶貝卡",
                "选择要置于此驯兽师下方的我方手牌中 1 张拥有“Xros Heart”或“蓝色闪耀”特征的数码宝贝卡牌",
        ),
        XROS_GATE: PromptRef (
            "Suspend this Tamer to allow cards from under your Tamers for this DigiXros?",
                "このテイマーをレストさせ、このデジクロスに自分のテイマーの下のカードを使用する？",
                "使此馴獸師休息，允許此次數碼合體使用我方馴獸師下面的卡片？",
                "将此驯兽师转换为休息状态，允许此次数码合体使用我方驯兽师下方的卡牌？",
        ),
    }
    bt11_096("BT11-096") {
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with the lowest DP to delete",
                "消滅させるDPが最も低い相手のデジモンを1体選ぶ",
                "選擇要消滅的1隻DP值最低的對方數碼寶貝",
                "选择要消灭的 1 只 DP 最低的对方数码宝贝",
        ),
    }
    bt11_097("BT11-097") {
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with 8000 DP or less to delete",
                "消滅させるDP8000以下の相手のデジモンを1体選ぶ",
                "選擇要消滅的 1 隻 DP值 8000 以下的對方數碼寶貝",
                "选择要消灭的 1 只 DP不高于 8000 的对方数码宝贝",
        ),
        ON_DELETION_TARGET: PromptRef (
            "Choose 1 of your red [Vaccine] Digimon to activate its [On Deletion] effect",
                "【消滅時】効果を発揮する、特徴に「ワクチン種」を持つ赤の自分のデジモンを1体選ぶ",
                "選擇要發揮【消滅時】效果的 1 隻擁有「疫苗種」特徵的紅色我方數碼寶貝",
                "选择要发动【消灭时】效果的 1 只拥有“疫苗种”特征的红色我方数码宝贝",
        ),
    }
    bt11_098("BT11-098") {
        PLAY_PICK: PromptRef (
            "Choose the blue Digimon card from one of your blue Digimon's digivolution cards to play without paying the cost",
                "コストを支払わずに登場させる、青の自分のデジモンの進化元の青のデジモンカードを選ぶ",
                "選擇要不需耗費消耗值登場的我方藍色數碼寶貝進化元中的藍色數碼寶貝卡",
                "选择要不支付费用登场的我方蓝色数码宝贝进化源中的蓝色数码宝贝卡牌",
        ),
        RETURN_PICK: PromptRef (
            "Choose 1 of your opponent's level 4 or lower Digimon to return to the bottom of its owner's deck",
                "持ち主のデッキの下に戻すLv.4以下の相手のデジモンを1体選ぶ",
                "選擇 1 隻對方Lv.4以下的數碼寶貝放回其持有者卡組下面",
                "选择 1 只对方等级不高于Lv.4的数码宝贝放回其持有者卡组最下方",
        ),
    }
    bt11_099("BT11-099") {
        TRASH_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to trash its top 3 digivolution cards",
                "上から進化元3枚を破棄する相手のデジモンを1体選ぶ",
                "選擇1隻對方數碼寶貝，廢除其最上面3張進化元卡",
                "选择1只对方数码宝贝，丢弃其最上方3张进化源",
        ),
        RETURN_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with no digivolution cards to return to its owner's hand",
                "持ち主の手札に戻す進化元のない相手のデジモンを1体選ぶ",
                "選擇1隻沒有進化元的對方數碼寶貝放回其持有者手牌",
                "选择1只没有进化源的对方数码宝贝放回到其持有者手牌中",
        ),
    }
    bt11_100("BT11-100") {
        DP_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to get -8000 DP until the end of their next turn",
                "次の相手のターン終了までDP-8000される相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝的DP值-8000，直到下一個對方回合結束",
                "选择 1 只对方数码宝贝的DP-8000，直到下个对方的回合结束",
        ),
    }
    bt11_101("BT11-101") {
        PICK: PromptRef (
            "Choose 3 of your opponent's Digimon to get -5000 DP and ＜Security Attack -1＞ until the end of your opponent's next turn",
                "次の相手のターン終了までDP-5000され≪セキュリティアタック-1≫を得る相手のデジモンを3体選ぶ",
                "選擇 3 隻對方數碼寶貝，在下一個對方回合結束前DP值-5000並造成《安全區攻擊-1》",
                "选择 3 只对方数码宝贝，直到下个对方的回合结束为止DP-5000并给予《安防攻击-1》效果",
        ),
    }
    bt11_102("BT11-102") {
        COMPARATOR_PICK: PromptRef (
            "Choose 1 of your Digimon with [Insect] in one of its traits (the DP comparator)",
                "DPを比べる、特徴に「昆虫型」を含む自分のデジモンを1体選ぶ",
                "選擇我方1隻含有「昆蟲型」特徵的數碼寶貝（比較DP值用）",
                "选择我方1只特征中包含“昆虫型”的数码宝贝（比较DP用）",
        ),
        SUSPEND_PICK: PromptRef (
            "Choose 2 of your opponent's Digimon with DP less than or equal to the chosen Digimon's DP to suspend",
                "レストさせる、選んだデジモンのDP以下の相手のデジモンを2体選ぶ",
                "選擇2隻DP值為所選數碼寶貝的DP值以下的對方數碼寶貝，使其休息",
                "选择2只DP不高于所选数码宝贝DP的对方数码宝贝，将其转换为休息状态",
        ),
        SKIP_PICK: PromptRef (
            "Choose 1 of your opponent's suspended Digimon to prevent from unsuspending during your opponent's next unsuspend phase",
                "次の相手のアクティブフェイズにアクティブにならなくする、レスト状態の相手のデジモンを1体選ぶ",
                "選擇1隻對方休息狀態的數碼寶貝，使其無法在對方下一個活動階段置為活動狀態",
                "选择1只对方处于休息状态的数码宝贝，使其无法在下个对方的激活阶段转换为活跃状态",
        ),
        SEC_SUSPEND_PICK: PromptRef (
            "Choose 2 of your opponent's Digimon to suspend",
                "レストさせる相手のデジモンを2体選ぶ",
                "選擇 2 隻對方數碼寶貝休息",
                "选择 2 只对方数码宝贝转换为休息状态",
        ),
    }
    bt11_104("BT11-104") {
        BOOST_PICK: PromptRef (
            "Choose 1 of your Digimon to get +5000 DP and ＜Rush＞ for the turn",
                "このターン、DP+5000され≪速攻≫を得る自分のデジモンを1体選ぶ",
                "選擇 1 隻我方數碼寶貝，這個回合DP值+5000並獲得《速攻》",
                "选择 1 只我方数码宝贝，本回合DP+5000并获得《速攻》效果",
        ),
        ATTACKER_PICK: PromptRef (
            "Choose 1 of your Digimon to attack one of your opponent's Digimon",
                "相手のデジモンをアタックする自分のデジモンを1体選ぶ",
                "選擇 1 隻我方數碼寶貝攻擊對方的數碼寶貝",
                "选择 1 只我方数码宝贝攻击对方的数码宝贝",
        ),
    }
    bt11_105("BT11-105") {
        PLACE_GATE: PromptRef (
            "Place 1 [Vemmon] or [Destromon] from your trash under 1 of your Digimon as its bottom digivolution card?",
                "自分のトラッシュの「ベムモン」か「デストロモン」1枚を、自分のデジモン1体の進化元の下に置く？",
                "將我方廢卡區1張「異眼獸」或「殲滅獸」放置在我方1隻數碼寶貝的進化元下面？",
                "将我方废弃区1张“贝姆兽”或“歼灭兽”置于我方1只数码宝贝的进化源最下方？",
        ),
        PLACE_CARD_PICK: PromptRef (
            "Choose the [Vemmon]/[Destromon] in your trash to place under a Digimon",
                "デジモンの進化元の下に置く自分のトラッシュの「ベムモン」か「デストロモン」を1枚選ぶ",
                "選擇要放置在數碼寶貝進化元下面的我方廢卡區1張「異眼獸」或「殲滅獸」",
                "选择要置于数码宝贝进化源最下方的我方废弃区1张“贝姆兽”或“歼灭兽”",
        ),
        HOST_PICK: PromptRef (
            "Choose which of your Digimon to place the card under",
                "進化元の下にカードを置く自分のデジモンを1体選ぶ",
                "選擇我方1隻數碼寶貝，將卡片放置在其進化元下面",
                "选择我方1只数码宝贝，将卡牌置于其进化源最下方",
        ),
        DIGIVOLVE_SOURCE_PICK: PromptRef (
            "Choose 1 of your Digimon to digivolve into the [Destromon]/[Galacticmon] from your trash",
                "自分のトラッシュの「デストロモン」か「ラグナモン」に進化させる自分のデジモンを1体選ぶ",
                "選擇要進化成我方廢卡區「殲滅獸」或「末日浩劫獸」的我方1隻數碼寶貝",
                "选择要进化成我方废弃区“歼灭兽”或“诸神黄昏兽”的我方1只数码宝贝",
        ),
        DIGIVOLVE_TARGET_PICK: PromptRef (
            "Choose the [Destromon]/[Galacticmon] in your trash to digivolve into",
                "進化先となるトラッシュの[デストロモン]/[ラグナモン]を1枚選ぶ",
                "選擇要進化成的我方廢卡區1張「殲滅獸」或「末日浩劫獸」",
                "选择要进化成的我方废弃区1张“歼灭兽”或“诸神黄昏兽”",
        ),
        SEC_REVEAL_GATE: PromptRef (
            "Reveal the top 3 cards of your deck to play 1 [Vemmon] among them without paying the cost (trash the rest)?",
                "デッキの上から3枚をオープンし、その中の[ベムモン]を1枚コストを支払わず登場させる（残りは破棄）？",
                "翻開我方卡組最上面3張，從中不需耗費消耗值登場1張「異眼獸」（其餘廢除）？",
                "翻开我方卡组最上方3张，从中不支付费用登场1张“贝姆兽”（其余丢弃）？",
        ),
        SEC_PLAY_PICK: PromptRef (
            "Choose 1 revealed [Vemmon] to play without paying the cost",
                "オープンした「ベムモン」1枚をコストを支払わず登場させる",
                "選擇1張翻開的「異眼獸」不需耗費消耗值登場",
                "选择1张翻开的“贝姆兽”不支付费用登场",
        ),
    }
    bt11_106("BT11-106") {
        GRANT_PICK: PromptRef (
            "Choose 1 of your Digimon with [Numemon], [Sukamon], [Nanimon], or [Etemon] in its name to be unblockable and gain \"[On Deletion] Gain 3 memory\" until the end of your opponent's next turn",
                "次の相手のターン終了までブロックされず「【消滅時】メモリー+3。」の効果を得る、名称に「ヌメモン」か「スカモン」か「ナニモン」か「エテモン」を含む自分のデジモンを1体選ぶ",
                "選擇 1 隻名稱包含「鼻涕獸」或「大便獸」或「亞伯獸」或「悟空獸」的我方數碼寶貝，直到下一個對方回合結束前不會遭到格擋並獲得「【消滅時】記憶體+3。」的效果",
                "选择 1 只名称中包含“鼻涕兽”或“大便兽”或“什么兽”或“猿猴兽”的我方数码宝贝，直到下个对方的回合结束为止不会被阻挡并获得“【消灭时】内存值+3。”效果",
        ),
        SEC_PLAY_GATE: PromptRef (
            "Play 1 black Digimon card with a play cost of 3 or less from the revealed cards without paying the cost?",
                "オープンしたカードから登場コスト3以下の黒のデジモンカードを1枚コストを支払わず登場させる？",
                "從翻開的卡片中，不需耗費消耗值登場 1 張登場消耗值 3 以下的黑色數碼寶貝卡？",
                "从翻开的卡牌中，不支付费用登场 1 张登场费用不高于 3的黑色数码宝贝卡牌？",
        ),
    }
    bt11_107("BT11-107") {
        DELETE_PICK: PromptRef (
            "Choose any number of your opponent's Digimon and/or Tamers whose combined play costs are less than or equal to the play cost of 1 of your Digimon with [Greymon] in its name to delete",
                "登場コストの合計が名称に「グレイモン」を含む自分のデジモン1体の登場コスト以下になるように相手のデジモンとテイマーを好きな数選んで消滅させる",
                "選擇任意數量、登場消耗值合計低於等於我方 1 隻名稱包含「暴龍獸」的數碼寶貝登場消耗值的對方數碼寶貝或馴獸師消滅",
                "选择任意数量、登场费用合计不高于我方 1 只名称中包含“暴龙兽”的数码宝贝登场费用的对方数码宝贝或驯兽师消灭",
        ),
        ATTACKER_PICK: PromptRef (
            "Choose 1 of your Digimon with [Greymon] in its name to attack your opponent",
                "相手プレイヤーにアタックする、名称に「グレイモン」を含む自分のデジモンを1体選ぶ",
                "選擇 1 隻我方名稱包含「暴龍獸」的數碼寶貝攻擊對方玩家",
                "选择 1 只我方名称中包含“暴龙兽”的数码宝贝攻击对方玩家",
        ),
        SEC_DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with the highest play cost to delete",
                "消滅させる登場コストが最も高い相手のデジモンを1体選ぶ",
                "選擇要消滅的 1 隻登場消耗值最高的對方數碼寶貝",
                "选择要消灭的 1 只登场费用最高的对方数码宝贝",
        ),
    }
    bt11_108("BT11-108") {
        DEDIGI_PICK: PromptRef (
            "Choose 3 of your opponent's Digimon to ＜De-Digivolve 1＞",
                "≪退化1≫させる相手のデジモンを3体選ぶ",
                "選擇 3 隻對方數碼寶貝進行《退化1》",
                "选择 3 只对方数码宝贝进行《退化1》",
        ),
        DELETE_PICK: PromptRef (
            "Choose 3 of your opponent's Digimon with a play cost of 6 or less to delete",
                "消滅させる登場コスト6以下の相手のデジモンを3体選ぶ",
                "選擇要消滅的3隻登場消耗值6以下的對方數碼寶貝",
                "选择要消灭的3只登场费用不高于6的对方数码宝贝",
        ),
    }
    bt11_109("BT11-109") {
        PLACE_PICK: PromptRef (
            "Choose up to 3 [Bagra Army] Digimon cards in your trash to place under one of your Digimon as its bottom digivolution cards or under one of your Tamers",
                "自分のデジモンの進化元の一番下か自分のテイマーの下に置く、特徴に[バグラ軍]を持つトラッシュのデジモンカードを3枚まで選ぶ",
                "選擇至多 3 張擁有「巴古拉軍」特徵的廢卡區數碼寶貝卡，置於我方數碼寶貝的進化元最下面或我方馴獸師下面",
                "选择最多 3 张拥有“巴格拉军”特征的废弃区数码宝贝卡牌，置于我方数码宝贝的进化源最下方或我方驯兽师下方",
        ),
        DEST_PICK: PromptRef (
            "Choose your Digimon (places as bottom digivolution cards) or Tamer to place the cards under",
                "カードを下に置く自分のデジモン（一番下の進化元）かテイマーを1体選ぶ",
                "選擇要將卡片置於其下面的我方數碼寶貝（進化元最下面）或馴獸師",
                "选择要将卡牌置于其下方的我方数码宝贝（进化源最下方）或驯兽师",
        ),
        OPP_SOURCE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to place under another of their Digimon as its bottom digivolution card",
                "相手の他のデジモンの進化元の一番下に置く相手のデジモンを1体選ぶ",
                "選擇要置於對方另 1 隻數碼寶貝的進化元最下面的對方數碼寶貝",
                "选择要置于对方另 1 只数码宝贝的进化源最下方的对方数码宝贝",
        ),
        OPP_HOST_PICK: PromptRef (
            "Choose the opponent's other Digimon to place the chosen Digimon under (as its bottom digivolution card)",
                "選んだデジモンを一番下の進化元として置く、相手の他のデジモンを1体選ぶ",
                "選擇要將所選數碼寶貝作為最下面的進化元置於其下面的對方另 1 隻數碼寶貝",
                "选择要将所选数码宝贝作为最下方的进化源置于其下方的对方另 1 只数码宝贝",
        ),
    }
    bt11_110("BT11-110") {
        DELETE_PICK: PromptRef (
            "Choose 3 of your opponent's unsuspended level 5 or lower Digimon to delete",
                "消滅させるアクティブ状態でLv.5以下の相手のデジモンを3体選ぶ",
                "選擇要消滅的 3 隻對方活動狀態且Lv.5以下的數碼寶貝",
                "选择要消灭的 3 只对方处于活跃状态且等级不高于Lv.5的数码宝贝",
        ),
    }
    bt11_111("BT11-111") {
        PLACE_GATE: PromptRef (
            "Place up to 4 [Vemmon] from your trash under this Digimon as its bottom digivolution cards?",
                "自分のトラッシュから「ベムモン」を4枚までこのデジモンの進化元の下に置く？",
                "從我方廢卡區將至多4張「異眼獸」放置在此數碼寶貝的進化元下面？",
                "从我方废弃区将最多4张“贝姆兽”置于此数码宝贝的进化源最下方？",
        ),
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to delete",
                "消滅させる相手のデジモンを1体選ぶ",
                "選擇要消滅的 1 隻對方數碼寶貝",
                "选择要消灭的 1 只对方数码宝贝",
        ),
        PREVENT_GATE: PromptRef (
            "Place 4 [Vemmon] from this Digimon's digivolution cards at the bottom of their decks to prevent it from leaving play?",
                "このデジモンの進化元から「ベムモン」4枚をデッキの下に戻して、バトルエリアを離れるのを防ぐ？",
                "從此數碼寶貝進化元將4張「異眼獸」放回卡組下面，以防止其離開對戰區？",
                "将此数码宝贝进化源中的4张“贝姆兽”放回到卡组最下方，以防止其离开战斗区？",
        ),
    }
    bt11_112("BT11-112") {
        ON_PLAY_PICK: PromptRef (
            "Choose 1 of your Digimon with [Veemon] or [Veedramon] in its name to gain ＜Blocker＞ and ＜Evade＞ until your opponent's next turn ends",
                "次の相手のターン終了まで≪ブロッカー≫と≪回避≫を得る、名称に「ブイモン」か「ブイドラモン」を含む自分のデジモンを1体選ぶ",
                "選擇 1 隻名稱包含「V仔獸」或「V龍獸」的我方數碼寶貝，獲得《格擋》與《回避》直到下一個對方回合結束",
                "选择 1 只名称中包含“V仔兽”或“V龙兽”的我方数码宝贝，获得《阻挡者》与《回避》直到下个对方的回合结束",
        ),
        INVOKE_PICK: PromptRef (
            "Choose one of the Digimon that suspended to activate 1 of its [When Digivolving] effects.",
                "レストしたデジモンから1体を選び、その【進化時】効果1つを発揮する。",
                "選擇這次休息的 1 隻數碼寶貝，發揮其 1 個【進化時】效果。",
                "选择本次转换为休息状态的1只数码宝贝，发动其1个【进化时】效果。",
        ),
        SUSPEND_GATE: PromptRef (
            "Suspend this Tamer to activate 1 of that [Veedramon]'s [When Digivolving] effects?",
                "このテイマーをレストさせることで、その「ブイドラモン」の【進化時】効果1つを発揮する？",
                "使此馴獸師休息，發揮該「V龍獸」的 1 項【進化時】效果？",
                "将此驯兽师转换为休息状态，发动该“V龙兽”的 1 项【进化时】效果？",
        ),
    }
    bt12_003("BT12-003") {
        DEBUFF_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to get -1000 DP for the turn",
                "ターン終了まで DP-1000 する相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝，直到回合結束 DP值-1000",
                "选择 1 只对方数码宝贝，直到回合结束 DP-1000",
        ),
    }
    bt12_008("BT12-008") {
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with 4000 DP or less to delete",
                "DP4000以下の相手のデジモンを1体選んで消滅させる",
                "選擇1隻DP值4000以下的對方數碼寶貝消滅",
                "选择1只DP不高于4000的对方数码宝贝消灭",
        ),
    }
