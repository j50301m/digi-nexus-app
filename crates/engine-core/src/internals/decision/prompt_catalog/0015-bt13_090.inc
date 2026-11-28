    bt13_090("BT13-090") {
        RETURN_GATE: PromptRef (
            "Return 1 card with [Lucemon] in its name or the [Royal Knight] trait from your trash to your hand?",
                "自分のトラッシュの名称に「ルーチェモン」を含むか、特徴に「ロイヤルナイツ」を持つカードを1枚手札に戻す？",
                "將我方廢卡區中 1 張名稱包含「光明獸」或擁有「皇家騎士」特徵的卡片放回手牌？",
                "将我方的废弃区中 1 张名称中包含“光明兽”或拥有“皇家骑士”特征的卡牌放回到手牌中？",
        ),
        RETURN_PICK: PromptRef (
            "Choose a card with [Lucemon] in its name or the [Royal Knight] trait in your trash to return to your hand",
                "手札に戻す、自分のトラッシュの名称に「ルーチェモン」を含むか、特徴に「ロイヤルナイツ」を持つカードを選ぶ",
                "選擇要放回手牌的我方廢卡區中名稱包含「光明獸」或擁有「皇家騎士」特徵的卡片",
                "选择要放回到手牌中的我方废弃区中名称中包含“光明兽”或拥有“皇家骑士”特征的卡牌",
        ),
    }
    bt13_091("BT13-091") {
        UNSUSPEND_GATE: PromptRef (
            "Delete 1 of your other Digimon to unsuspend this Digimon?",
                "自分の他のデジモンを1体消滅させ、このデジモンをアクティブにする？",
                "消滅我方1隻其他數碼寶貝，使此數碼寶貝置為活動狀態？",
                "消灭我方另1只数码宝贝，使此数码宝贝转换为活跃状态？",
        ),
        UNSUSPEND_PICK: PromptRef (
            "Choose 1 of your other Digimon to delete",
                "消滅させる自分の他のデジモンを1体選ぶ",
                "選擇要消滅的我方1隻其他數碼寶貝",
                "选择要消灭的我方另1只数码宝贝",
        ),
    }
    bt13_092("BT13-092") {
        SEARCH_TRASH_PICK: PromptRef (
            "Search your opponent's hand and choose 1 card to trash",
                "相手の手札を見て、その中の1枚を破棄する",
                "查看對方手牌，選擇其中 1 張廢除",
                "查看对方手牌，选择其中 1 张丢弃",
        ),
        RETURN_GATE: PromptRef (
            "Return 1 Digimon card from your opponent's trash to the bottom of their deck, then delete all their Digimon with that name?",
                "相手のトラッシュのデジモンカード1枚をデッキの下に戻し、戻したカードと同じ名称の相手のデジモンを全て消滅させる？",
                "將對方廢卡區 1 張數碼寶貝卡放回其卡組下面，消滅其全部該名稱的數碼寶貝？",
                "将对方废弃区 1 张数码宝贝卡牌放回到其卡组最下方，消灭其全部该名称的数码宝贝？",
        ),
        RETURN_PICK: PromptRef (
            "Choose a Digimon card in your opponent's trash to return to the bottom of their deck",
                "デッキの下に戻す相手のトラッシュのデジモンカードを選ぶ",
                "選擇要放回對方卡組下面的對方廢卡區數碼寶貝卡",
                "选择要放回到对方卡组最下方的对方废弃区数码宝贝卡牌",
        ),
    }
    bt13_093("BT13-093") {
        PLACE_PICK: PromptRef (
            "Choose a Digimon card with the [Royal Knight] trait in your hand to place as the bottom digivolution card of your [King Drasil_7D6] in the breeding area",
                "育成エリアの自分の「イグドラシル_7D6」の進化元の下に置く、自分の手札の特徴に「ロイヤルナイツ」を持つデジモンカードを選ぶ",
                "選擇要放置在我方育成區「世界樹_7D6」進化元下面的我方手牌中擁有「皇家騎士」特徵的數碼寶貝卡",
                "选择要置于我方养成区“世界树_7D6”进化源最下方的我方手牌中拥有“皇家骑士”特征的数码宝贝卡牌",
        ),
        HOST_PICK: PromptRef (
            "Choose which of your [King Drasil_7D6] in the breeding area to place the card under as its bottom digivolution card",
                "進化元の下に置く先の、育成エリアの自分の「イグドラシル_7D6」を選ぶ",
                "選擇要將卡片放置在其進化元下面的我方育成區「世界樹_7D6」",
                "选择要将卡牌置于其进化源最下方的我方养成区“世界树_7D6”",
        ),
    }
    bt13_094("BT13-094") {
        GRANT_PICK: PromptRef (
            "Choose 1 of your Digimon to gain the [On Deletion] play-[Biyomon] effect",
                "「【消滅時】自分の手札かトラッシュから、「ピヨモン」1枚をコストを支払わずに登場できる。」の効果を得る自分のデジモンを1体選ぶ",
                "選擇 1 隻我方數碼寶貝，獲得「【消滅時】從我方的手牌或廢卡區中，1張「比丘獸」不需耗費消耗值即可登場。」的效果",
                "选择 1 只我方数码宝贝，获得“【消灭时】可以从我方的手牌或废弃区中，不支付费用登场1张“比丘兽”。”效果",
        ),
        BIYOMON_GATE: PromptRef (
            "Play 1 [Biyomon] from your hand or trash without paying the cost?",
                "手札かトラッシュの[ピヨモン]1枚をコストを支払わず登場させる？",
                "從我方手牌或廢卡區中，將1張「比丘獸」不需耗費消耗值登場？",
                "从我方手牌或废弃区中，不支付费用登场1张“比丘兽”？",
        ),
    }
    bt13_095("BT13-095") {
        SUSPEND_GATE: PromptRef (
            "Suspend this Tamer?",
                "このテイマーをレストする？",
                "使此馴獸師休息？",
                "将此驯兽师转换为休息状态？",
        ),
        DEBUFF_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to get -3000 DP for the turn",
                "ターン終了まで、DP-3000する相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝，這個回合 DP值-3000",
                "选择 1 只对方数码宝贝，本回合 DP-3000",
        ),
    }
    bt13_096("BT13-096") {
        PLAYED_HOST_PICK: PromptRef (
            "Choose 1 of your played blue Digimon to place a card under as its bottom digivolution card",
                "カードを進化元の下に置く、登場した青の自分のデジモン1体を選ぶ",
                "選擇我方 1 隻登場的藍色數碼寶貝，將卡片放置在其進化元下面",
                "选择我方 1 只登场的蓝色数码宝贝，将卡牌置于其进化源最下方",
        ),
        PLAY_UNDER_GATE: PromptRef (
            "Play 1 blue level 3 Digimon card from one of your Digimon's digivolution cards without paying the cost?",
                "自分のデジモンの進化元から青のLv.3のデジモンカードを1枚コストを支払わずに登場させる？",
                "從我方數碼寶貝進化元中不需耗費消耗值登場 1 張藍色Lv.3數碼寶貝卡？",
                "从我方数码宝贝进化源中不支付费用登场 1 张Lv.3的蓝色数码宝贝卡牌？",
        ),
        PLAY_UNDER_PICK: PromptRef (
            "Choose the blue level 3 Digimon card in one of your Digimon's digivolution cards to play without paying the cost",
                "コストを支払わずに登場させる、自分のデジモンの進化元の青のLv.3のデジモンカードを1枚選ぶ",
                "選擇要不需耗費消耗值登場的我方數碼寶貝進化元中的藍色Lv.3數碼寶貝卡",
                "选择要不支付费用登场的我方数码宝贝进化源中的Lv.3蓝色数码宝贝卡牌",
        ),
        PLACE_GATE: PromptRef (
            "Suspend this Tamer to place 1 blue level 4 or lower Digimon card from your hand under that Digimon as its bottom digivolution card?",
                "このテイマーをレストさせることで、自分の手札の青のLv.4以下のデジモンカードを1枚そのデジモンの進化元の下に置く？",
                "使此馴獸師休息，將我方手牌中 1 張藍色Lv.4以下的數碼寶貝卡放置在該數碼寶貝的進化元下面？",
                "将此驯兽师转换为休息状态，将我方手牌中 1 张等级不高于Lv.4的蓝色数码宝贝卡牌置于该数码宝贝的进化源最下方？",
        ),
        PLACE_PICK: PromptRef (
            "Choose a blue level 4 or lower Digimon card in your hand to place as the bottom digivolution card",
                "そのデジモンの進化元の下に置く、自分の手札の青のLv.4以下のデジモンカードを選ぶ",
                "選擇要放置在該數碼寶貝進化元下面的我方手牌中藍色Lv.4以下的數碼寶貝卡",
                "选择要置于该数码宝贝进化源最下方的我方手牌中等级不高于Lv.4的蓝色数码宝贝卡牌",
        ),
    }
    bt13_097("BT13-097") {
        SUSPEND_GATE: PromptRef (
            "Suspend this Tamer so both players draw 1 card?",
                "このテイマーをレストさせることで、お互いのプレイヤーが1枚ドローする？",
                "使此馴獸師休息，使雙方玩家各抽 1 張？",
                "将此驯兽师转换为休息状态，使双方玩家各抽 1 张？",
        ),
    }
    bt13_098("BT13-098") {
        DIGIVOLVE_GATE: PromptRef (
            "Suspend this Tamer to digivolve 1 of your [Kudamon] into [Kentaurosmon] in your hand (ignoring its level) for the digivolution cost?",
                "このテイマーをレストさせることで、自分の[クダモン]1体を手札の[スレイプモン]にLv.を無視して進化コストを支払って進化させる？",
                "使此馴獸師休息，我方 1 隻「管狐獸」無視Lv.耗費進化消耗值進化成手牌中的「八腳馬獸」？",
                "将此驯兽师转换为休息状态，我方 1 只“管狐兽”无视Lv.条件支付进化费用进化成手牌中的“斯雷普兽”？",
        ),
        SOURCE_PICK: PromptRef (
            "Choose 1 of your [Kudamon] to digivolve",
                "進化させる自分の[クダモン]を1体選ぶ",
                "選擇要進化的我方「管狐獸」 1 隻",
                "选择要进化的我方“管狐兽” 1 只",
        ),
        TARGET_PICK: PromptRef (
            "Choose the [Kentaurosmon] in your hand to digivolve into",
                "進化先となる、手札の[スレイプモン]を選ぶ",
                "選擇要進化成的、手牌中的「八腳馬獸」",
                "选择要进化成的、手牌中的“斯雷普兽”",
        ),
        EFFECT_TRASH_GATE: PromptRef (
            "An effect trashed this card from your security stack — play it without paying the cost?",
                "効果でセキュリティから破棄されたこのカードを、コストを支払わず登場させる？",
                "此卡因效果從安全區被廢除，不需耗費消耗值登場它？",
                "此卡因效果从安防区被丢弃，不支付费用登场它？",
        ),
    }
    bt13_099("BT13-099") {
        MINUS_PICK: PromptRef (
            "-1000 DP to 1 of your opponent's Digimon until the end of your opponent's next turn",
                "次の相手のターン終了まで、相手のデジモン1体をDP-1000",
                "在下一個對方回合結束前，對方 1 隻數碼寶貝的DP值-1000",
                "直到下个对方的回合结束为止，对方 1 只数码宝贝的DP-1000",
        ),
        TREAT_GATE: PromptRef (
            "Also treat this Tamer as a 3000 DP Digimon that can't digivolve and gains ＜Blocker＞ until the end of your opponent's next turn?",
                "次の相手のターン終了まで、このテイマーをデジモン・DP3000としても扱い、進化できず、≪ブロッカー≫を得る？",
                "使此馴獸師在下一個對方回合結束前也視為數碼寶貝・DP3000，無法進化並獲得《格擋》？",
                "使此驯兽师直到下个对方的回合结束为止也视为数码宝贝·DP3000，无法进化并获得《阻挡者》效果？",
        ),
    }
    bt13_100("BT13-100") {
        SUSPEND_GATE: PromptRef (
            "Suspend this Tamer to gain 1 memory?",
                "このテイマーをレストさせることで、メモリー+1？",
                "讓此馴獸師休息，記憶體+1？",
                "将此驯兽师转换为休息状态，内存值+1？",
        ),
    }
    bt13_101("BT13-101") {
        PLAY_GATE: PromptRef (
            "Play 1 [PawnChessmon]-name Digimon from your hand without paying the cost?",
                "手札から名称に[ポーンチェスモン]を含むデジモンカードを1枚、コストを支払わずに登場させる？",
                "從手牌不需耗費消耗值登場 1 隻名稱包含「兵棋獸」的數碼寶貝？",
                "从手牌不支付费用登场 1 只名称中包含“兵棋兽”的数码宝贝？",
        ),
        SUSPEND_GATE: PromptRef (
            "Suspend this Tamer to ＜Draw 1＞ and gain 1 memory?",
                "このテイマーをレストさせることで、≪1ドロー≫、メモリー+1？",
                "使此馴獸師休息以《1抽》，記憶體+1？",
                "将此驯兽师转换为休息状态以《抽1张卡》，内存值+1？",
        ),
    }
    bt13_102("BT13-102") {
        OPP_TRASH: PromptRef (
            "[Keenan Crier]: you may trash 1 Tamer card or Option card in your hand (decline → your opponent draws 1 card, then gains 1 memory)",
                "「イクト」：自分の手札のテイマーカードかオプションカードを1枚破棄してよい（しない場合、相手は≪1ドロー≫し、メモリー+1）",
                "「郁人」：可以廢除我方手牌中 1 張馴獸師卡或行動卡（若沒有廢除，對方《1抽》，記憶體+1）",
                "“郁人”：可以丢弃我方手牌中 1 张驯兽师卡牌或选项卡牌（若没有丢弃，对方《抽1张卡》，内存值+1）",
        ),
        SUSPEND_GATE: PromptRef (
            "Suspend this Tamer to gain 1 memory?",
                "このテイマーをレストさせることで、メモリー+1？",
                "使此馴獸師休息，記憶體+1？",
                "将此驯兽师转换为休息状态，内存值+1？",
        ),
    }
    bt13_103("BT13-103") {
        REDUCE_GATE: PromptRef (
            "Delete 1 of your Digimon with [Gizmon] in its name to reduce the play cost of the card with [Belphemon] in its name by the deleted Digimon’s play cost?",
                "名称に「ギズモン」を含む自分のデジモン1体を消滅させ、名称に「ベルフェモン」を含むカードの登場コストを、消滅したデジモンの登場コスト分減らす？",
                "消滅我方1隻名稱包含「基茲獸」的數碼寶貝，使名稱包含「貝爾菲獸」的卡片的登場消耗值減少被消滅數碼寶貝的登場消耗值？",
                "消灭我方1只名称中包含“基兹兽”的数码宝贝，使名称中包含“贝尔菲兽”的卡牌的登场费用减少被消灭数码宝贝的登场费用？",
        ),
        REDUCE_PICK: PromptRef (
            "Choose 1 of your Digimon with [Gizmon] in its name to delete",
                "消滅させる、名称に「ギズモン」を含む自分のデジモンを1体選ぶ",
                "選擇要消滅的我方1隻名稱包含「基茲獸」的數碼寶貝",
                "选择要消灭的我方1只名称中包含“基兹兽”的数码宝贝",
        ),
        PLACE_GATE: PromptRef (
            "Place this Tamer as the bottom digivolution card of 1 of your Digimon with [Belphemon] in its name to delete 1 of your opponent’s level 6 Digimon?",
                "このテイマーを名称に「ベルフェモン」を含む自分のデジモン1体の進化元の下に置き、相手のLv.6のデジモンを1体消滅させる？",
                "將此馴獸師放置到我方1隻名稱包含「貝爾菲獸」的數碼寶貝的進化元下面，消滅對方1隻Lv.6的數碼寶貝？",
                "将此驯兽师置于我方1只名称中包含“贝尔菲兽”的数码宝贝的进化源最下方，消灭对方1只Lv.6的数码宝贝？",
        ),
        PLACE_HOST_PICK: PromptRef (
            "Choose 1 of your Digimon with [Belphemon] in its name to place this Tamer under as its bottom digivolution card",
                "このテイマーを進化元の下に置く、名称に「ベルフェモン」を含む自分のデジモンを1体選ぶ",
                "選擇我方1隻名稱包含「貝爾菲獸」的數碼寶貝，將此馴獸師放置在其進化元下面",
                "选择我方1只名称中包含“贝尔菲兽”的数码宝贝，将此驯兽师置于其进化源最下方",
        ),
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's level 6 Digimon to delete",
                "消滅させる相手のLv.6のデジモンを1体選ぶ",
                "選擇要消滅的對方1隻Lv.6數碼寶貝",
                "选择要消灭的对方1只Lv.6数码宝贝",
        ),
    }
    bt13_104("BT13-104") {
        MINUS_PICK: PromptRef (
            "-12000 DP to 1 of your opponent's Digimon until the end of your opponent's next turn",
                "次の相手のターン終了まで、相手のデジモン1体をDP-12000",
                "對方1隻數碼寶貝的DP值-12000，直到下一個對方回合結束",
                "对方1只数码宝贝的DP-12000，直到下个对方的回合结束",
        ),
    }
    bt13_105("BT13-105") {
        RETURN_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to return to the hand",
                "手札に戻す相手のデジモンを1体選ぶ",
                "選擇要放回手牌的對方數碼寶貝 1 隻",
                "选择要放回到其手牌中的对方数码宝贝 1 只",
        ),
    }
    bt13_106("BT13-106") {
        MINUS_PICK: PromptRef (
            "-3000 DP to 1 of your opponent's Digimon until the end of your opponent's turn",
                "次の相手のターン終了まで、相手のデジモン1体のDPを-3000",
                "在下一個對方回合結束前，對方1隻數碼寶貝的DP值-3000",
                "直到下个对方的回合结束为止，对方1只数码宝贝的DP-3000",
        ),
    }
    bt13_107("BT13-107") {
        CHOOSE_PICK: PromptRef (
            "Choose 1 of your Digimon (its DP is the cap for the opponent return)",
                "自分のデジモンを1体選ぶ（そのDPが相手を手札に戻す上限）",
                "選擇我方數碼寶貝 1 隻（其DP值為將對方數碼寶貝放回手牌的上限）",
                "选择我方数码宝贝 1 只（其DP为将对方数码宝贝放回到手牌的上限）",
        ),
        RETURN_OPP_PICK: PromptRef (
            "Choose 1 of your opponent's suspended Digimon with DP ≤ the chosen Digimon's DP to return to the hand",
                "選んだデジモンのDP以下の、レスト状態の相手のデジモンを1体、手札に戻す",
                "選擇 1 隻 DP值在所選數碼寶貝的DP值以下、且為休息狀態的對方數碼寶貝放回手牌",
                "选择 1 只 DP不高于所选数码宝贝的DP、且处于休息状态的对方数码宝贝放回手牌",
        ),
        UNSUSPEND_GATE: PromptRef (
            "Return the top card of one of your [Leopardmon: Leopard Mode] to the hand to unsuspend all of your Digimon?",
                "自分の「ドゥフトモン:レオパルドモード」1体の上のカードを手札に戻し、自分のデジモンをすべてアクティブにする？",
                "將我方 1 隻「芳香獸：豹型態」最上面的卡片放回手牌，將我方全體數碼寶貝置為活動狀態？",
                "将我方 1 只“芳香兽：豹式形态”最上方的卡牌放回手牌，将我方所有数码宝贝转换为活跃状态？",
        ),
        UNSUSPEND_HOST_PICK: PromptRef (
            "Choose the [Leopardmon: Leopard Mode] whose top card to return to the hand",
                "上のカードを手札に戻す自分の「ドゥフトモン:レオパルドモード」を1体選ぶ",
                "選擇要將最上面的卡片放回手牌的我方「芳香獸：豹型態」",
                "选择要将最上方的卡牌放回手牌的我方“芳香兽：豹式形态”",
        ),
        SEC_SUSPEND_PICK: PromptRef (
            "Suspend 1 of your opponent's Digimon",
                "相手のデジモンを1体レストさせる",
                "使對方數碼寶貝休息 1 隻",
                "将对方数码宝贝转换为休息状态 1 只",
        ),
    }
    bt13_108("BT13-108") {
        GRANT_PICK: PromptRef (
            "Choose 1 of your Digimon to gain [Opponent's Turn] effects that delete all opponent Digimon with play costs less than or equal to its own when it becomes suspended, and prevent it from being affected by your opponent's Option cards, until the end of your opponent's next turn",
                "次の相手のターン終了まで、「【相手のターン】このデジモンがレストしたとき、このデジモンの登場コスト以下の相手のデジモン全てを消滅させる。」と「【相手のターン】このデジモンは相手のオプションカードの効果を受けない。」の効果を得る自分のデジモンを1体選ぶ",
                "選擇 1 隻我方數碼寶貝，在下一個對方回合結束前獲得「【對方回合】此數碼寶貝休息時，消滅對方全數登場消耗值小於等於此數碼寶貝的數碼寶貝。」與「【對方回合】此數碼寶貝不受對方行動卡的效果影響。」的效果",
                "选择 1 只我方数码宝贝，直到下个对方的回合结束为止获得“【对方的回合】当此数码宝贝转换为休息状态时，消灭对方所有登场费用不高于此数码宝贝的数码宝贝。”和“【对方的回合】此数码宝贝不受到对方选项卡牌效果的影响。”效果",
        ),
        SEC_DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's lowest-play-cost Digimon to delete",
                "消滅させる、登場コストが最も低い相手のデジモンを1体選ぶ",
                "選擇要消滅的、登場消耗值最低的對方數碼寶貝 1 隻",
                "选择要消灭的、登场费用最低的对方数码宝贝 1 只",
        ),
    }
    bt13_109("BT13-109") {
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's level 6 or higher Digimon to delete",
                "消滅させる相手のLv.6以上のデジモンを1体選ぶ",
                "選擇要消滅的對方1隻Lv.6以上數碼寶貝",
                "选择要消灭的对方1只Lv.6或更高等级的数码宝贝",
        ),
        DIGIVOLVE_SOURCE: PromptRef (
            "Choose 1 of your Digimon to digivolve into [Belphemon: Sleep Mode] without paying the cost",
                "コストを支払わずに「ベルフェモン：スリープモード」に進化させる自分のデジモンを1体選ぶ",
                "選擇要不需耗費消耗值進化成「貝爾菲獸：睡眠型態」的我方1隻數碼寶貝",
                "选择要不支付费用进化成“贝尔菲兽：沉睡形态”的我方1只数码宝贝",
        ),
        DIGIVOLVE_TARGET: PromptRef (
            "Choose the [Belphemon: Sleep Mode] in your trash to digivolve into",
                "進化先となるトラッシュの[ベルフェモン：スリープモード]を1枚選ぶ",
                "選擇要進化成的我方廢卡區「貝爾菲獸：睡眠型態」",
                "选择要进化成的我方废弃区“贝尔菲兽：沉睡形态”",
        ),
        SEC_GATE: PromptRef (
            "Trash 1 Digimon card in your hand to delete 1 of your opponent’s Digimon whose level is less than or equal to the trashed card’s level?",
                "自分の手札のデジモンカード1枚を破棄して、破棄したカードのLv.以下の相手のデジモン1体を消滅させる？",
                "廢除我方手牌中1張數碼寶貝卡，消滅對方1隻Lv.為已廢除卡片的Lv.以下的數碼寶貝？",
                "丢弃我方手牌中1张数码宝贝卡牌，消灭对方1只等级不高于被丢弃卡牌Lv.的数码宝贝？",
        ),
        SEC_TRASH_PICK: PromptRef (
            "Choose 1 Digimon card in your hand to trash (its level caps the opponent Digimon you delete)",
                "破棄する手札のデジモンカードを1枚選ぶ（そのLv.が消滅させる相手のデジモンのLv.上限）",
                "選擇要廢除的我方1張手牌數碼寶貝卡（其Lv.為可消滅對方數碼寶貝的Lv.上限）",
                "选择要丢弃的我方1张手牌数码宝贝卡牌（其Lv.为可消灭对方数码宝贝的Lv.上限）",
        ),
        SEC_DELETE_PICK: PromptRef (
            "Choose 1 of your opponent’s Digimon with a level less than or equal to the trashed card’s level to delete",
                "消滅させる、破棄したカードのLv.以下の相手のデジモンを1体選ぶ",
                "選擇要消滅的對方1隻Lv.為已廢除卡片的Lv.以下的數碼寶貝",
                "选择要消灭的对方1只等级不高于被丢弃卡牌Lv.的数码宝贝",
        ),
    }
    bt13_110("BT13-110") {
        PLACE_CARD_PICK: PromptRef (
            "Choose the Digimon card in your hand to place as the bottom digivolution card of your [King Drasil_7D6] in the breeding area",
                "育成エリアの自分の[イグドラシル_7D6]の進化元の一番下に置く手札のデジモンカードを1枚選ぶ",
                "選擇要置於我方育成區「世界樹_7D6」的進化元最下面的手牌數碼寶貝卡",
                "选择要置于我方养成区“世界树_7D6”的进化源最下方的手牌数码宝贝卡牌",
        ),
        PLACE_HOST_PICK: PromptRef (
            "Choose the breeding [King Drasil_7D6] to place the card under",
                "下にカードを置く育成エリアの[イグドラシル_7D6]を1体選ぶ",
                "選擇要置於其進化元最下面的我方育成區「世界樹_7D6」",
                "选择要置于其进化源最下方的我方养成区“世界树_7D6”",
        ),
        DELAY_GATE: PromptRef (
            "Trash [Royal Knights of the Purge] to play 1 [Royal Knight] trait card from your breeding Digimon's digivolution cards without paying the cost (its [On Play] won't activate, it gains ＜Rush＞ for the turn)?",
                "「粛清のロイヤルナイツ」を破棄して、育成エリアの自分のデジモンの進化元から特徴に「ロイヤルナイツ」を持つカード1枚をコストを支払わず登場させる（【登場時】は発揮されず、このターンの間、≪速攻≫を得る）？",
                "廢除「肅清的皇家騎士」，我方育成區數碼寶貝的進化元中 1 張擁有「皇家騎士」特徵的卡片不需耗費消耗值即可登場（其【登場時】效果不發揮，這個回合獲得《速攻》）？",
                "丢弃“肃清的皇家骑士”，将我方养成区数码宝贝的进化源中 1 张拥有“皇家骑士”特征的卡牌不支付费用登场（其【登场时】不发动，本回合获得《速攻》）？",
        ),
        DELAY_PICK: PromptRef (
            "Choose the card with the [Royal Knight] trait from your breeding Digimon's digivolution cards to play",
                "登場させる、育成エリアの自分のデジモンの進化元の特徴に[ロイヤルナイツ]を持つカードを選ぶ",
                "選擇要登場的、我方育成區數碼寶貝進化元中擁有「皇家騎士」特徵的卡片",
                "选择要登场的、我方养成区数码宝贝进化源中拥有“皇家骑士”特征的卡牌",
        ),
    }
    bt13_111("BT13-111") {
        DELETE_LE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with 6000 DP or less to delete",
                "消滅させる、DP6000以下の相手のデジモンを1体選ぶ",
                "選擇要消滅的對方DP值6000以下的數碼寶貝 1 隻",
                "选择要消灭的对方DP不高于6000的数码宝贝 1 只",
        ),
        DELETE_GE_PICK: PromptRef (
            "No opponent's Digimon was deleted by this effect — choose 1 of your opponent's Digimon with 13000 DP or more to delete",
                "この効果で相手のデジモンが消滅しなかったので、DP13000以上の相手のデジモンを1体選んで消滅させる",
                "以此效果沒有消滅對方的數碼寶貝，選擇要消滅的對方DP值13000以上的數碼寶貝 1 隻",
                "通过此效果没有消灭对方的数码宝贝，选择要消灭的对方DP13000或更高的数码宝贝 1 只",
        ),
    }
    bt13_112("BT13-112") {
        MODE_PROMPT: PromptRef (
            "Choose: delete 1 opponent Digimon, or play 1 of each distinct-named Digimon card with the [Royal Knight] trait from your breeding Digimon's digivolution cards without paying the costs (or neither)",
                "選ぶ：相手のデジモン1体を消滅させるか、育成エリアの自分のデジモンの進化元から特徴に「ロイヤルナイツ」を持ち、名称の異なるデジモンカード1枚ずつをコストを支払わずに登場させる（または何もしない）",
                "選擇：消滅對方1隻數碼寶貝，或從我方育成區數碼寶貝的進化元中，將擁有「皇家騎士」特徵且名稱不同的數碼寶貝卡各1張不需耗費消耗值登場（或都不選）",
                "选择：消灭对方1只数码宝贝，或从我方养成区数码宝贝的进化源中，不支付费用登场拥有“皇家骑士”特征且名称不同的数码宝贝卡牌各1张（或都不选）",
        ),
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to delete",
                "消滅させる相手のデジモンを1体選ぶ",
                "選擇要消滅的對方數碼寶貝 1 隻",
                "选择要消灭的对方数码宝贝 1 只",
        ),
        MODE_DELETE: PromptRef (
            "Delete 1 of your opponent's Digimon",
                "相手のデジモン1体を消滅させる",
                "消滅對方1隻數碼寶貝",
                "消灭对方1只数码宝贝",
        ),
        MODE_PLAY: PromptRef (
            "Play 1 of each distinct-named Digimon card with the [Royal Knight] trait from your breeding Digimon's digivolution cards without paying the costs",
                "育成エリアの自分のデジモンの進化元から、特徴に「ロイヤルナイツ」を持ち、名称の異なるデジモンカード1枚ずつをコストを支払わずに登場させる",
                "從我方育成區數碼寶貝的進化元中，將擁有「皇家騎士」特徵且名稱不同的數碼寶貝卡各1張不需耗費消耗值登場",
                "从我方养成区数码宝贝的进化源中，不支付费用登场拥有“皇家骑士”特征且名称不同的数码宝贝卡牌各1张",
        ),
        MODE_NONE: PromptRef (
            "Do neither", "何もしない", "都不選", "都不选",
        ),
        SAME_NAME_PICK: PromptRef (
            "Multiple digivolution cards with the [Royal Knight] trait share that name — choose which one to play",
                "特徴に「ロイヤルナイツ」を持つ同じ名称の進化元のカードが複数あります。登場させる1枚を選ぶ",
                "有多張擁有「皇家騎士」特徵的同名進化元卡片，選擇要登場的1張",
                "有多张拥有“皇家骑士”特征的同名进化源卡牌，选择要登场的1张",
        ),
    }
    bt14_005("BT14-005") {
        COST_GATE: PromptRef (
            "Return 3 cards with the [D-Brigade] or [DigiPolice] trait from your trash to the top of your deck to give this Digimon +2000 DP for the turn?",
                "自分のトラッシュの特徴に「D-ブリガード」/「デジ対」を持つカードを3枚デッキの上に戻して、ターン終了までこのデジモンをDP+2000する？",
                "將我方廢卡區中 3 張擁有「D-旅團」/「數對」特徵的卡片放回卡組上面，在回合結束前使此數碼寶貝DP值+2000？",
                "将我方废弃区中 3 张拥有“D-旅团”/“数码部队”特征的卡牌放回到卡组最上方，直到回合结束为止使此数码宝贝DP+2000？",
        ),
        COST_PICK: PromptRef (
            "Choose 3 cards with the [D-Brigade] or [DigiPolice] trait in your trash to return to the top of your deck",
                "デッキの上に戻す、自分のトラッシュの特徴に「D-ブリガード」/「デジ対」を持つカードを3枚選ぶ",
                "選擇我方廢卡區中 3 張要放回卡組上面的擁有「D-旅團」/「數對」特徵的卡片",
                "选择我方废弃区中 3 张要放回到卡组最上方的拥有“D-旅团”/“数码部队”特征的卡牌",
        ),
    }
    bt14_006("BT14-006") {
        DIGIVOLVE_PICK: PromptRef (
            "Choose the Digimon card with the [Dark Animal] or [SoC] trait just trashed from your hand to digivolve into",
                "進化先となる、今回自分の手札から破棄された特徴に「魔獣型」/「SoC」を持つデジモンカードを選ぶ",
                "選擇要進化成的、本次從我方手牌廢除的擁有「魔獸型」/「SoC」特徵的數碼寶貝卡",
                "选择要进化成的、本次从我方手牌丢弃的拥有“魔兽型”/“SoC”特征的数码宝贝卡牌",
        ),
    }
    bt14_007("BT14-007") {
        DIGIVOLVE_GATE: PromptRef (
            "Digivolve this Digimon into a [Greymon] in your hand without paying the cost?",
                "このデジモンを手札の[グレイモン]にコストを支払わず進化させる？",
                "讓此數碼寶貝不需耗費消耗值進化成手牌中的「暴龍獸」？",
                "让此数码宝贝不支付费用进化成手牌中的“暴龙兽”？",
        ),
        DIGIVOLVE_PICK: PromptRef (
            "Choose the [Greymon] in your hand to digivolve into",
                "進化先となる手札の[グレイモン]を選ぶ",
                "選擇要進化成的手牌「暴龍獸」",
                "选择要进化成的手牌“暴龙兽”",
        ),
    }
    bt14_008("BT14-008") {
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with 3000 DP or less to delete",
                "DP3000以下の相手のデジモンを1体選んで消滅させる",
                "選擇 1 隻DP值3000以下的對方數碼寶貝消滅",
                "选择 1 只DP不高于3000的对方数码宝贝消灭",
        ),
    }
    bt14_013("BT14-013") {
        EOT_ATTACK_GATE: PromptRef (
            "Attack with this Digimon at the end of your turn?",
                "自分のターン終了時、このデジモンでアタックする？",
                "於我方回合結束時，用此數碼寶貝攻擊？",
                "于我方的回合结束时，用此数码宝贝攻击？",
        ),
    }
    bt14_014("BT14-014") {
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with 6000 DP or less to delete",
                "DP6000以下の相手のデジモンを1体選んで消滅させる",
                "選擇 1 隻DP值6000以下的對方數碼寶貝消滅",
                "选择 1 只DP不高于6000的对方数码宝贝消灭",
        ),
    }
    bt14_015("BT14-015") {
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with 5000 DP or less to delete",
                "DP5000以下の相手のデジモンを1体選んで消滅させる",
                "選擇1隻DP值5000以下的對方數碼寶貝消滅",
                "选择1只DP不高于5000的对方数码宝贝消灭",
        ),
    }
    bt14_020("BT14-020") {
        TRASH_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to trash 1 of its digivolution cards",
                "進化元を1枚破棄する相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝，廢除其 1 張進化元卡",
                "选择 1 只对方数码宝贝，丢弃其 1 张进化源",
        ),
        TRASH_WHICH: PromptRef (
            "Choose which digivolution card to trash",
                "破棄する進化元を選ぶ",
                "選擇要廢除的進化元卡",
                "选择要丢弃的进化源",
        ),
        PLAY_GATE: PromptRef (
            "Play 1 [Gomamon] from this Digimon's digivolution cards without paying the cost?",
                "このデジモンの進化元から「ゴマモン」を1枚コストを支払わずに登場させる？",
                "從此數碼寶貝的進化元中，不需耗費消耗值登場 1 張「哥瑪獸」？",
                "从此数码宝贝的进化源中，不支付费用登场 1 张“哥玛兽”？",
        ),
        PLAY_PICK: PromptRef (
            "Choose the [Gomamon] digivolution card to play without paying the cost",
                "コストを支払わずに登場させる、このデジモンの進化元の「ゴマモン」を選ぶ",
                "選擇要不需耗費消耗值登場的此數碼寶貝進化元中的「哥瑪獸」",
                "选择要不支付费用登场的此数码宝贝进化源中的“哥玛兽”",
        ),
    }
    bt14_022("BT14-022") {
        TRASH_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to trash 1 of its digivolution cards",
                "進化元を1枚破棄する相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝，廢除其 1 張進化元",
                "选择 1 只对方数码宝贝，丢弃其 1 张进化源",
        ),
        TRASH_WHICH: PromptRef (
            "Choose which digivolution card to trash",
                "破棄する進化元を選ぶ",
                "選擇要廢除的進化元",
                "选择要丢弃的进化源",
        ),
        BOUNCE_PICK: PromptRef (
            "Choose 1 of your opponent's level 5 or lower Digimon with no digivolution cards to return to the hand",
                "進化元のないLv.5以下の相手のデジモンを1体選んで手札に戻す",
                "選擇 1 隻沒有進化元、Lv.5 以下的對方數碼寶貝放回手牌",
                "选择 1 只没有进化源、等级不高于 Lv.5的对方数码宝贝放回手牌",
        ),
    }
    bt14_023("BT14-023") {
        TRASH_PICK: PromptRef (
            "Choose 2 digivolution cards to trash from your opponent's Digimon",
                "相手のデジモンから破棄する進化元を2枚選ぶ",
                "從對方數碼寶貝中選擇 2 張進化元卡廢除",
                "从对方数码宝贝中选择 2 张进化源丢弃",
        ),
        CANT_ATTACK_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon (with as many or fewer digivolution cards as this Digimon) that can't attack until the end of their turn",
                "進化元の枚数がこのデジモン以下の相手のデジモンを1体選び、相手のターン終了までアタックできなくする",
                "選擇 1 隻進化元卡張數少於等於此數碼寶貝進化元卡張數的對方數碼寶貝，使其直到對方回合結束無法攻擊",
                "选择 1 只进化源张数不多于此数码宝贝进化源张数的对方数码宝贝，使其直到对方的回合结束无法攻击",
        ),
    }
    bt14_026("BT14-026") {
        TRASH_PICK: PromptRef (
            "Choose 2 digivolution cards to trash from your opponent's Digimon",
                "相手のデジモンから破棄する進化元を2枚選ぶ",
                "從對方數碼寶貝中選擇 2 張進化元卡廢除",
                "从对方数码宝贝中选择 2 张进化源丢弃",
        ),
        BOUNCE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with no digivolution cards to return to the hand",
                "進化元のない相手のデジモンを1体選んで手札に戻す",
                "選擇 1 隻沒有進化元的對方數碼寶貝放回手牌",
                "选择 1 只没有进化源的对方数码宝贝放回到其手牌中",
        ),
    }
    bt14_029("BT14-029") {
        TRASH_PICK: PromptRef (
            "Choose 3 digivolution cards to trash from your opponent's Digimon",
                "相手のデジモンから破棄する進化元を3枚選ぶ",
                "從對方數碼寶貝中選擇 3 張進化元卡廢除",
                "从对方数码宝贝中选择 3 张进化源丢弃",
        ),
    }
    bt14_030("BT14-030") {
        COST_GATE: PromptRef (
            "Return 1 of your opponent's level 3 Digimon or 1 of your Digimon to the hand?",
                "Lv.3の相手のデジモン1体か自分のデジモン1体を手札に戻す？",
                "要將對方1隻Lv.3數碼寶貝或我方1隻數碼寶貝放回手牌嗎？",
                "要将对方1只Lv.3数码宝贝或我方1只数码宝贝放回到手牌中吗？",
        ),
        COST_PICK: PromptRef (
            "Choose a Digimon to return to hand as the cost",
                "コストとして手札に戻すデジモンを選ぶ",
                "選擇作為費用放回手牌的數碼寶貝",
                "选择作为费用放回到手牌中的数码宝贝",
        ),
        RETURN_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to return to hand (level less than or equal to the returned Digimon's level)",
                "戻したデジモンのLv.以下で、手札に戻す相手のデジモンを選ぶ",
                "選擇要放回手牌的對方1隻數碼寶貝（Lv.為已放回數碼寶貝的Lv.以下）",
                "选择要放回到手牌中的对方1只数码宝贝（等级不高于已放回数码宝贝Lv.）",
        ),
    }
    bt14_031("BT14-031") {
        DEBUFF: PromptRef (
            "Choose 1 of your opponent's Digimon to get -2000 DP for the turn",
                "ターン終了まで、DP-2000する相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝，直到回合結束 DP值-2000",
                "选择 1 只对方数码宝贝，直到回合结束 DP-2000",
        ),
    }
    bt14_032("BT14-032") {
        PLACE_PICK: PromptRef (
            "Choose the card with [Sukamon] in its name in your hand to place on top of your security stack",
                "自分のセキュリティの上に置く、自分の手札の名称に「スカモン」を含むカードを選ぶ",
                "選擇要放置在我方安全區上面的我方手牌中名稱包含「大便獸」的卡片",
                "选择要置于我方安防区最上方的我方手牌中名称中包含“大便兽”的卡牌",
        ),
        DEBUFF: PromptRef (
            "Choose 1 of your opponent's Digimon to get -3000 DP for the turn",
                "ターン終了までDP-3000する相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝，這個回合DP值-3000",
                "选择 1 只对方数码宝贝，本回合DP-3000",
        ),
    }
    bt14_033("BT14-033") {
        DIGIVOLVE_GATE: PromptRef (
            "Digivolve this Digimon into a yellow Digimon card with the [Vaccine] trait in your security stack without paying the cost?",
                "自分のセキュリティの特徴に「ワクチン種」を持つ黄のデジモンカードに、コストを支払わずこのデジモンを進化させる？",
                "將此數碼寶貝不需耗費消耗值進化成我方安全區中擁有「疫苗種」特徵的黃色數碼寶貝卡？",
                "将此数码宝贝不支付费用进化成我方安防区中拥有“疫苗种”特征的黄色数码宝贝卡牌？",
        ),
        SOURCE_PICK: PromptRef (
            "Choose which of your Digimon digivolves",
                "進化する自分のデジモンを1体選ぶ",
                "選擇要進化的我方數碼寶貝",
                "选择要进化的我方数码宝贝",
        ),
        DIGIVOLVE_PICK: PromptRef (
            "Choose the yellow Digimon card with the [Vaccine] trait in your security to digivolve into",
                "進化先となる、自分のセキュリティの特徴に「ワクチン種」を持つ黄のデジモンカードを選ぶ",
                "選擇要進化成的我方安全區中擁有「疫苗種」特徵的黃色數碼寶貝卡",
                "选择要进化成的我方安防区中拥有“疫苗种”特征的黄色数码宝贝卡牌",
        ),
        PLACE_PICK: PromptRef (
            "Choose the yellow card with the [Vaccine] trait in your hand to place at the bottom of your security stack",
                "自分のセキュリティの下に置く、手札の特徴に「ワクチン種」を持つ黄のカードを選ぶ",
                "選擇我方手牌中擁有「疫苗種」特徵的黃色卡片，放置在我方安全區下面",
                "选择我方手牌中拥有“疫苗种”特征的黄色卡牌，置于我方安防区最下方",
        ),
    }
    bt14_034("BT14-034") {
        DEBUFF: PromptRef (
            "Choose 1 of your opponent's Digimon to get -3000 DP for the turn",
                "ターン終了までDP-3000する相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝，這個回合 DP值-3000",
                "选择 1 只对方数码宝贝，本回合 DP-3000",
        ),
    }
    bt14_036("BT14-036") {
        DIGIVOLVE_TARGET: PromptRef (
            "Choose 1 of your opponent's Digimon to get -3000 DP for the turn",
                "このターン-3000DPする相手のデジモンを1体選ぶ",
                "選擇1隻對方數碼寶貝，使其這個回合DP值-3000",
                "选择1只对方数码宝贝，使其本回合DP-3000",
        ),
        ATTACK_TARGET: PromptRef (
            "Choose 1 of your opponent's Digimon to get -2000 DP for the turn",
                "このターン-2000DPする相手のデジモンを1体選ぶ",
                "選擇1隻對方數碼寶貝，使其這個回合DP值-2000",
                "选择1只对方数码宝贝，使其本回合DP-2000",
        ),
    }
    bt14_037("BT14-037") {
        MINUS_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to get -1000 DP per card in your security stack for the turn",
                "ターン終了まで、自分のセキュリティ1枚ごとにDP-1000する相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝，這個回合我方安全區每有1張卡片，其DP值-1000",
                "选择 1 只对方数码宝贝，本回合我方每持有1张安防卡牌，其DP-1000",
        ),
    }
    bt14_038("BT14-038") {
        SECURITY_GATE: PromptRef (
            "Play 1 level 6 Digimon card with [Etemon] in its name from your hand without paying the cost?",
                "自分の手札の名称に「エテモン」を含むLv.6のデジモンカードを1枚コストを支払わずに登場させる？",
                "從我方手牌中不需耗費消耗值登場 1 張名稱包含「悟空獸」Lv.6的數碼寶貝卡？",
                "从我方的手牌中不支付费用登场 1 张名称中包含“猿猴兽”的Lv.6数码宝贝卡牌？",
        ),
        INHERITED_PICK: PromptRef (
            "Choose 1 [Etemon] in your trash to place at the bottom of your security stack",
                "自分のセキュリティの下に置く自分のトラッシュの「エテモン」を1枚選ぶ",
                "選擇我方廢卡區中 1 張「悟空獸」放置在我方安全區下面",
                "选择我方废弃区中 1 张“猿猴兽”置于我方安防区最下方",
        ),
    }
    bt14_039("BT14-039") {
        SOURCE_PICK: PromptRef (
            "Choose a Digimon card with [Numemon] in its name in your trash to place as this Digimon's bottom digivolution card (gain 2 memory)",
                "このデジモンの進化元の下に置く、自分のトラッシュの名称に「ヌメモン」を含むデジモンカードを1枚選ぶ（メモリー+2）",
                "選擇我方廢卡區1張名稱包含「鼻涕獸」的數碼寶貝卡放置在此數碼寶貝的進化元最下面（記憶體+2）",
                "选择我方废弃区1张名称中包含“鼻涕兽”的数码宝贝卡牌置于此数码宝贝的进化源最下方（内存值+2）",
        ),
    }
    bt14_040("BT14-040") {
        PLACE_GATE: PromptRef (
            "Place 1 Tamer card from your hand on top of your security stack?",
                "手札のテイマーカード1枚を自分のセキュリティの上に置く？",
                "將手牌中 1 張馴獸師卡置於我方安全區上面？",
                "将手牌中 1 张驯兽师卡牌置于我方安防区最上方？",
        ),
        PLACE_PICK: PromptRef (
            "Choose the Tamer card to place on top of your security stack",
                "自分のセキュリティの上に置くテイマーカードを選ぶ",
                "選擇要置於我方安全區上面的馴獸師卡",
                "选择要置于我方安防区最上方的驯兽师卡牌",
        ),
        PLAY_GATE: PromptRef (
            "Play 1 level 3 Digimon from your hand without paying the cost?",
                "手札のLv.3デジモンを1枚コストを支払わず登場させる？",
                "從手牌不需耗費消耗值登場 1 張Lv.3 數碼寶貝？",
                "从手牌不支付费用登场 1 张Lv.3 数码宝贝？",
        ),
    }
    bt14_041("BT14-041") {
        MINUS_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to get -7000 DP for the turn",
                "このターンの間、DP-7000する相手のデジモンを1体選ぶ",
                "選擇這個回合DP值-7000的對方數碼寶貝 1 隻",
                "选择本回合DP-7000的对方数码宝贝 1 只",
        ),
    }
    bt14_042("BT14-042") {
        GROUP_GREEN: HeadingRef (
            "green card", "緑のカード", "綠色卡片", "绿色卡牌",
        ),
        COST_GATE: PromptRef (
            "Suspend this Digimon to reveal the top 3 cards?",
                "このデジモンをレストさせて、デッキの上から3枚オープンする？",
                "使此數碼寶貝休息，翻開我方卡組最上面3張卡片？",
                "将此数码宝贝转换为休息状态，翻开我方卡组最上方3张卡牌？",
        ),
        ADD_PICK: PromptRef (
            "Add 1 green card among the revealed cards to your hand",
                "オープンしたカードから、緑のカード1枚を手札に加える",
                "從翻開的卡片中選擇 1 張綠色卡片加入手牌",
                "从翻开的卡牌中选择1张绿色卡牌加入手牌",
        ),
    }
    bt14_043("BT14-043") {
        SUSPEND_OWN: PromptRef (
            "Choose 1 of your Digimon to suspend (cost)",
                "コストとしてレストさせる自分のデジモンを1体選ぶ",
                "選擇要使其休息的 1 隻我方數碼寶貝（費用）",
                "选择要转换为休息状态的 1 只我方数码宝贝（费用）",
        ),
        SUSPEND_OPP: PromptRef (
            "Choose 1 of your opponent's Digimon to suspend",
                "レストさせる相手のデジモンを1体選ぶ",
                "選擇要使其休息的 1 隻對方數碼寶貝",
                "选择要转换为休息状态的 1 只对方数码宝贝",
        ),
    }
    bt14_044("BT14-044") {
        GRANT_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to gain \"[All Turns] When this Digimon becomes suspended, lose 2 memory.\" until the end of your opponent's turn",
                "相手のターン終了まで、「【お互いのターン】このデジモンがレストしたとき、メモリー-2。」の効果を与える相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝，在對方回合結束前獲得「【雙方回合】此數碼寶貝休息時，記憶體-2。」的效果",
                "选择 1 只对方数码宝贝，直到对方的回合结束为止获得“【双方的回合】当此数码宝贝转换为休息状态时，内存值-2。”效果",
        ),
        DISCOUNT_GATE: PromptRef (
            "Reduce this digivolution's cost by 1 (you have a green Tamer)?",
                "緑の自分のテイマーがいるので、支払う進化コスト-1？",
                "場上存在我方綠色馴獸師，本次耗費進化消耗值-1？",
                "我方场上存在绿色驯兽师，本次需支付的进化费用-1？",
        ),
    }
    bt14_046("BT14-046") {
        DISCOUNT_GATE: PromptRef (
            "Suspend 1 of your green Digimon to reduce this green Tamer's play cost by 3?",
                "緑の自分のデジモンを1体レストさせて、この緑のテイマーの登場コストを3減らす？",
                "使我方 1 隻綠色數碼寶貝休息，將此綠色馴獸師的登場消耗值 -3？",
                "将我方 1 只绿色数码宝贝转换为休息状态，将此绿色驯兽师的登场费用 -3？",
        ),
        SUSPEND_PICK: PromptRef (
            "Choose 1 of your green Digimon to suspend (cost)",
                "コストとしてレストさせる緑の自分のデジモンを1体選ぶ",
                "選擇要使其休息的 1 隻我方綠色數碼寶貝（費用）",
                "选择要转换为休息状态的 1 只我方绿色数码宝贝（费用）",
        ),
        INHERITED_GATE: PromptRef (
            "Reduce this digivolution's cost by 1 (you have a green Tamer)?",
                "緑の自分のテイマーがいるので、この進化コストを1減らす？",
                "我方場上存在綠色馴獸師，本次進化消耗值 -1？",
                "我方场上存在绿色驯兽师，本次进化费用 -1？",
        ),
    }
    bt14_047("BT14-047") {
        SUSPEND_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to suspend",
                "レストさせる相手のデジモンを1体選ぶ",
                "選擇要使其休息的 1 隻對方數碼寶貝",
                "选择要转换为休息状态的 1 只对方数码宝贝",
        ),
    }
    bt14_048("BT14-048") {
        DIGIVOLVE_GATE: PromptRef (
            "Digivolve this Digimon into a level 6 Digimon card with [Leomon] in its name in your hand for a digivolution cost of 6 (ignoring requirements)?",
                "このデジモンを手札の名称に「レオモン」を含むLv.6のデジモンカードに、進化条件を無視して進化コスト6で進化させる？",
                "將此數碼寶貝耗費進化消耗值6、無視進化條件，進化成手牌中1張名稱包含「獅子獸」的Lv.6數碼寶貝卡？",
                "将此数码宝贝支付6进化费用、无视进化条件，进化成手牌中1张名称中包含“狮子兽”的Lv.6数码宝贝卡牌？",
        ),
        DIGIVOLVE_PICK: PromptRef (
            "Choose the level 6 Digimon card with [Leomon] in its name in your hand to digivolve into",
                "進化先となる、手札の名称に「レオモン」を含むLv.6のデジモンカードを選ぶ",
                "選擇要進化成的手牌中名稱包含「獅子獸」的Lv.6數碼寶貝卡",
                "选择要进化成的手牌中名称中包含“狮子兽”的Lv.6数码宝贝卡牌",
        ),
    }
    bt14_049("BT14-049") {
        SUSPEND_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to suspend",
                "レストさせる相手のデジモンを1体選ぶ",
                "選擇要使其休息的 1 隻對方數碼寶貝",
                "选择要转换为休息状态的 1 只对方数码宝贝",
        ),
        RETURN_PICK: PromptRef (
            "Choose the suspended opponent Digimon (5000 DP or less) to return to the bottom of the deck",
                "デッキの下に戻すDP5000以下のレスト状態の相手のデジモンを選ぶ",
                "選擇要放回卡組下面的 DP值5000 以下休息狀態的對方數碼寶貝",
                "选择要放回卡组最下方的 DP不高于5000 且处于休息状态的对方数码宝贝",
        ),
    }
    bt14_050("BT14-050") {
        LOCK_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon: it won't unsuspend until the end of their turn",
                "相手のターン終了までアクティブにならない相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝：直到對方回合結束無法為活動狀態",
                "选择 1 只对方数码宝贝：直到对方的回合结束无法转换为活跃状态",
        ),
    }
    bt14_051("BT14-051") {
        GROUP_GREEN_DIGIMON: HeadingRef (
            "green Digimon cards",
                "緑のデジモンカード",
                "綠色數碼寶貝卡",
                "绿色数码宝贝卡牌",
        ),
        GATE: PromptRef (
            "Suspend 1 of your Digimon to reveal the top 5 cards of your deck and add 2 green Digimon cards to your hand?",
                "自分のデジモン1体をレストさせて、自分のデッキの上から5枚をオープンし、緑のデジモンカード2枚を手札に加える？",
                "使我方1隻數碼寶貝休息，翻開我方卡組最上面5張並將其中2張綠色數碼寶貝卡加入手牌？",
                "将我方1只数码宝贝转换为休息状态，翻开我方卡组最上方5张并将其中2张绿色数码宝贝卡牌加入手牌？",
        ),
        SUSPEND_PICK: PromptRef (
            "Choose 1 of your Digimon to suspend (cost)",
                "コストとしてレストさせる自分のデジモンを1体選ぶ",
                "選擇要休息的我方1隻數碼寶貝（費用）",
                "选择要转换为休息状态的我方1只数码宝贝（费用）",
        ),
        ADD_PICK: PromptRef (
            "Add 2 green Digimon cards among the revealed cards to your hand",
                "オープンしたカードから、緑のデジモンカード2枚を手札に加える",
                "從翻開的卡片中選擇2張綠色數碼寶貝卡加入手牌",
                "从翻开的卡牌中选择2张绿色数码宝贝卡牌加入手牌",
        ),
    }
    bt14_052("BT14-052") {
        SUSPEND_PROMPT: PromptRef (
            "Choose 1 of your opponent's Digimon to suspend",
                "レストさせる相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝休息",
                "选择 1 只对方数码宝贝转换为休息状态",
        ),
    }
    bt14_053("BT14-053") {
        SUSPEND_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon or Tamers to suspend",
                "レストさせる相手のデジモンかテイマーを1体選ぶ",
                "選擇 1 隻對方數碼寶貝或馴獸師休息",
                "选择 1 只对方数码宝贝或 1 张驯兽师转换为休息状态",
        ),
        UNSUSPEND_GATE: PromptRef (
            "An effect suspended a Digimon or Tamer — unsuspend this Rosemon?",
                "効果でデジモンかテイマーがレストした——このロゼモンをアクティブにする？",
                "數碼寶貝或馴獸師因效果而休息，將此「薔薇獸」置為活動狀態？",
                "数码宝贝或驯兽师因效果而转换为休息状态，将此“蔷薇兽”转换为活跃状态？",
        ),
    }
    bt14_054("BT14-054") {
        SUSPEND_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to suspend",
                "レストさせる相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝休息",
                "选择 1 只对方数码宝贝转换为休息状态",
        ),
        COST_GATE: PromptRef (
            "Unsuspend this Digimon to suspend 1 opponent Digimon?",
                "このデジモンをアクティブにして、相手のデジモン1体をレストさせる？",
                "將此數碼寶貝置為活動狀態，並使對方1隻數碼寶貝休息？",
                "将此数码宝贝转换为活跃状态，并将对方1只数码宝贝转换为休息状态？",
        ),
    }
