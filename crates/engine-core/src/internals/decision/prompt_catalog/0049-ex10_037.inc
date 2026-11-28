    ex10_037("EX10-037") {
        DELETE_GATE: PromptRef (
            "Delete 1 of your opponent's level 4 or lower Digimon?",
                "相手のLv.4以下のデジモンを1体消滅させる？",
                "消滅 1 隻對方 Lv.4 以下的數碼寶貝？",
                "消灭 1 只对方 等级不高于Lv.4的数码宝贝？",
        ),
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's level 4 or lower Digimon to delete",
                "消滅させる相手のLv.4以下のデジモンを1体選ぶ",
                "選擇要消滅的 1 隻對方 Lv.4 以下數碼寶貝",
                "选择要消灭的 1 只对方 等级不高于Lv.4的数码宝贝",
        ),
    }
    ex10_038("EX10-038") {
        GROUP_APPMON: HeadingRef (
            "card with the [Appmon] trait",
                "特徴に「アプモン」を持つカード",
                "擁有「APP獸」特徵的卡片",
                "拥有“应用兽”特征的卡牌",
        ),
        GROUP_LEVIATHAN: HeadingRef (
            "card with the [Leviathan] trait",
                "特徴に「リヴァイアサン」を持つカード",
                "擁有「利維坦」特徵的卡片",
                "拥有“利维坦”特征的卡牌",
        ),
        REVEAL_ADD: PromptRef (
            "Add 1 [Appmon]-trait card and 1 [Leviathan]-trait card among the revealed cards to your hand (rest to deck bottom)",
                "オープンしたカードから[アプモン]のカード1枚と[リヴァイアサン]のカード1枚を手札に加える（残りはデッキの下）",
                "從翻開的卡片中，將1張擁有「APP獸」特徵的卡片和1張擁有「利維坦」特徵的卡片加入手牌（其餘卡片放回卡組下面）",
                "从翻开的卡牌中，将1张拥有“应用兽”特征的卡牌和1张拥有“利维坦”特征的卡牌加入手牌（剩余的卡牌放回到卡组最下方）",
        ),
        LINK_ATTACK_GATE: PromptRef (
            "Trash 1 of this Digimon's link cards to return 1 [Appmon] trait Digimon card from your trash to your hand?",
                "このデジモンのリンクカード1枚を破棄することで、自分のトラッシュから、特徴に「アプモン」を持つデジモンカード1枚を手札に戻す？",
                "廢除1張此數碼寶貝的連線卡片，從我方廢卡區中，將1張擁有「APP獸」特徵的數碼寶貝卡放回手牌？",
                "丢弃此数码宝贝的1张链接卡牌，从我方的废弃区中，将1张拥有“应用兽”特征的数码宝贝卡牌放回到手牌中？",
        ),
        RETURN_PICK: PromptRef (
            "Choose 1 [Appmon] trait Digimon card in your trash to return to your hand",
                "自分のトラッシュから、手札に戻す特徴に「アプモン」を持つデジモンカード1枚を選ぶ",
                "從我方廢卡區中，選擇1張擁有「APP獸」特徵的數碼寶貝卡放回手牌",
                "从我方的废弃区中，选择1张拥有“应用兽”特征的数码宝贝卡牌放回到手牌中",
        ),
    }
    ex10_039("EX10-039") {
        PLACE_GATE: PromptRef (
            "Place 1 [Bagra Army] trait Digimon card from your hand or trash as one of your [Bagra Army] trait Digimon's bottom digivolution cards or under one of your [Bagra Army] trait Tamers?",
                "自分の手札/トラッシュから、特徴に「バグラ軍」を持つデジモンカード1枚を、特徴に「バグラ軍」を持つ自分のデジモンの進化元の下か、特徴に「バグラ軍」を持つ自分のテイマーの下に置く？",
                "將你的手牌/廢卡區中 1 張擁有「巴古拉軍」特徵的數碼寶貝卡，放置在我方擁有「巴古拉軍」特徵的數碼寶貝進化元下面或我方擁有「巴古拉軍」特徵的馴獸師下面？",
                "将你的手牌/废弃区中 1 张拥有“巴格拉军”特征的数码宝贝卡牌，置于我方拥有“巴格拉军”特征的数码宝贝进化源最下方，或我方拥有“巴格拉军”特征的驯兽师下方？",
        ),
        SOURCE_PICK: PromptRef (
            "Choose a [Bagra Army] Digimon card in your hand or trash to place",
                "置く、手札/トラッシュの[バグラ軍]のデジモンカードを1枚選ぶ",
                "選擇要放置的、手牌/廢卡區中的[巴古拉軍]數碼寶貝卡",
                "选择要放置的、手牌/废弃区中的[巴格拉军]数码宝贝卡牌",
        ),
        HOST_PICK: PromptRef (
            "Choose one of your [Bagra Army] Digimon (bottom dv card) or Tamers (under) to place it under",
                "下に置く先の、自分の[バグラ軍]のデジモン（一番下の進化元）かテイマー（下）を1つ選ぶ",
                "選擇要置於其下面的、你的[巴古拉軍]數碼寶貝（最下面進化元）或馴獸師（下面）",
                "选择要置于其下方的、你的[巴格拉军]数码宝贝（最下方进化源）或驯兽师（下方）",
        ),
    }
    ex10_041("EX10-041") {
        GRANT_PICK: PromptRef (
            "This card was effect-trashed from your deck or security stack — choose 1 of your opponent's Digimon to give ＜Security A. -1＞ until their turn ends",
                "このカードがデッキかセキュリティから効果で破棄されたため、相手のターン終了まで、≪Sアタック-1≫を与える相手のデジモン1体を選ぶ",
                "這張卡片因效果而從卡組或安全區中被廢除，選擇對方1隻數碼寶貝，在對方回合結束前，造成其《S攻擊-1》",
                "此卡牌因效果从卡组或安防区中被丢弃，选择对方的1只数码宝贝，直到对方的回合结束为止，给与其《安防攻击-1》效果",
        ),
        SEC_COST_GATE: PromptRef (
            "Trash your top security card to trash the top 2 cards of your deck and give all your opponent's Digimon -3000 DP for the turn?",
                "自分のセキュリティを上から1枚破棄することで、自分のデッキの上から2枚破棄し、ターン終了まで、相手のデジモン全てをDP-3000する？",
                "從我方安全區最上面廢除1張卡片，從我方卡組最上面廢除2張卡片，並在這個回合，使對方全數數碼寶貝的DP值-3000？",
                "丢弃我方安防区最上方的1张卡牌，并丢弃我方卡组最上方的2张卡牌，且在本回合，使对方所有数码宝贝的DP-3000？",
        ),
    }
    ex10_042("EX10-042") {
        PLACE_PICK: PromptRef (
            "Choose 1 Digimon card with [Gammamon] in its name in your trash to place as this Digimon's bottom digivolution card",
                "このデジモンの進化元の下に置く、自分のトラッシュの名称に「ガンマモン」を含むデジモンカード1枚を選ぶ",
                "選擇你的廢卡區中 1 張名稱包含「伽馬獸」的數碼寶貝卡，放置在此數碼寶貝的進化元下面",
                "选择你的废弃区中 1 张名称中包含“伽马兽”的数码宝贝卡牌，置于此数码宝贝的进化源最下方",
        ),
        DIGIVOLVE_GATE: PromptRef (
            "Digivolve this Digimon into [Regulusmon] in your hand or trash with the digivolution cost reduced by 1?",
                "このデジモンを手札/トラッシュの「レグルスモン」に支払う進化コスト-1で進化させる？",
                "使此數碼寶貝耗費進化消耗值 -1 進化成手牌/廢卡區中的「軒轅十四獸」？",
                "将此数码宝贝以需支付的进化费用 -1 进化成手牌/废弃区中的“轩辕十四兽”？",
        ),
        DIGIVOLVE_PICK: PromptRef (
            "Choose the [Regulusmon] in your hand or trash to digivolve into",
                "進化先となる、手札/トラッシュの[レグルスモン]を選ぶ",
                "選擇要進化成的、手牌/廢卡區中的[軒轅十四獸]",
                "选择要进化成的、手牌/废弃区中的[轩辕十四兽]",
        ),
    }
    ex10_043("EX10-043") {
        DELETE_L3: PromptRef (
            "Choose 1 of your opponent's level 3 Digimon to delete",
                "消滅させる相手のLv.3のデジモンを1体選ぶ",
                "選擇 1 隻要消滅的對方 Lv.3 數碼寶貝",
                "选择 1 只要消灭的对方 Lv.3 数码宝贝",
        ),
        ATTACK_GATE: PromptRef (
            "Trash 1 of this Digimon's link cards, to delete 1 of your opponent's level 4 or lower Digimon?",
                "このデジモンのリンクカードを1枚破棄して、相手のLv.4以下のデジモンを1体消滅させる？",
                "廢除此數碼寶貝 1張連線卡片，消滅 1 隻對方 Lv.4 以下數碼寶貝？",
                "丢弃此数码宝贝 1张链接卡牌，消灭 1 只对方 等级不高于Lv.4的数码宝贝？",
        ),
        DELETE_LE4: PromptRef (
            "Choose 1 of your opponent's level 4 or lower Digimon to delete",
                "消滅させる相手のLv.4以下のデジモンを1体選ぶ",
                "選擇 1 隻要消滅的對方 Lv.4 以下數碼寶貝",
                "选择 1 只要消灭的对方 等级不高于Lv.4的数码宝贝",
        ),
    }
    ex10_044("EX10-044") {
        PLACE_GATE: PromptRef (
            "Place 1 [Bagra Army] trait Digimon card from your hand or trash under 1 of your Tamers to ＜Draw 1＞?",
                "自分の手札かトラッシュから、特徴に「バグラ軍」を持つデジモンカード1枚を自分のテイマーの下に置くことで、≪1ドロー≫する？",
                "從我方手牌或廢卡區中，將1張擁有「巴古拉軍」特徵的數碼寶貝卡放置在我方1隻馴獸師下面，《1抽》？",
                "从我方的手牌或废弃区中，将1张拥有“巴格拉军”特征的数码宝贝卡牌置于我方1张驯兽师的下方，《抽1张卡》？",
        ),
        SOURCE_PICK: PromptRef (
            "Choose 1 [Bagra Army] trait Digimon card from your hand or trash to place under 1 of your Tamers",
                "自分の手札かトラッシュから、自分のテイマーの下に置く特徴に「バグラ軍」を持つデジモンカード1枚を選ぶ",
                "從我方手牌或廢卡區中，選擇1張擁有「巴古拉軍」特徵的數碼寶貝卡，放置在我方馴獸師下面",
                "从我方的手牌或废弃区中，选择1张拥有“巴格拉军”特征的数码宝贝卡牌，置于我方驯兽师的下方",
        ),
        TAMER_PICK: PromptRef (
            "Choose which of your Tamers to place the card under",
                "下にカードを置く、自分のテイマーを1体選ぶ",
                "選擇我方1隻馴獸師，將卡片放置在其下面",
                "选择我方1张驯兽师，将卡牌置于其下方",
        ),
        PLAY_PICK: PromptRef (
            "Choose 1 [Tuwarmon] with a play cost of 7 or less from under your Tamers to play without paying the cost",
                "自分のテイマーの下から、コストを支払わずに登場させる登場コスト7以下の「ツワーモン」1枚を選ぶ",
                "從我方馴獸師下面，選擇1張登場消耗值7以下的「強者獸」，不需耗費消耗值登場",
                "从我方驯兽师的下方，选择1张登场费用不高于7的“强者兽”，不支付费用登场",
        ),
    }
    ex10_045("EX10-045") {
        COST_GATE: PromptRef (
            "Trash 1 digivolution card of your [Bagra Army] Digimon to give 1 of your [Bagra Army] Digimon ＜Blocker＞ and ＜Retaliation＞ until your opponent's turn ends?",
                "自分の[バグラ軍]のデジモンの進化元を1枚破棄して、相手のターン終了まで自分の[バグラ軍]のデジモン1体に≪ブロッカー≫と≪道連れ≫を与える？",
                "廢除我方[巴古拉軍]數碼寶貝的 1 張進化元，使我方 1 隻[巴古拉軍]數碼寶貝在對方回合結束前獲得《格擋》與《同行》？",
                "丢弃我方[巴格拉军]数码宝贝的 1 张进化源，使我方 1 只[巴格拉军]数码宝贝在对方的回合结束前获得《阻挡者》与《同归于尽》？",
        ),
        COST_PICK: PromptRef (
            "Choose 1 digivolution card of your [Bagra Army] Digimon to trash",
                "破棄する自分の[バグラ軍]のデジモンの進化元を1枚選ぶ",
                "選擇 1 張你的[巴古拉軍]數碼寶貝的進化元廢除",
                "选择 1 张你的[巴格拉军]数码宝贝的进化源丢弃",
        ),
        GRANT_PICK: PromptRef (
            "Choose 1 of your [Bagra Army] Digimon to gain ＜Blocker＞ and ＜Retaliation＞ until your opponent's turn ends",
                "相手のターン終了まで≪ブロッカー≫と≪道連れ≫を得る、自分の[バグラ軍]のデジモンを1体選ぶ",
                "選擇 1 隻你的[巴古拉軍]數碼寶貝，使其獲得《格擋》與《同行》直到對方回合結束",
                "选择 1 只你的[巴格拉军]数码宝贝，使其获得《阻挡者》与《同归于尽》直到对方的回合结束",
        ),
    }
    ex10_046("EX10-046") {
        RETURN_PICK: PromptRef (
            "Choose 1 card with the [Fallen Angel] or [Undead] trait from your trash to return to your hand",
                "自分のトラッシュから、手札に戻す特徴に「堕天使型」か「アンデッド型」を持つカード1枚を選ぶ",
                "選擇我方廢卡區中要放回手牌的1張擁有「墮天使型」或「不死型」特徵的卡片",
                "选择我方废弃区中要放回到手牌中的1张拥有“堕天使型”或“不死型”特征的卡牌",
        ),
    }
    ex10_047("EX10-047") {
        TRASH_COST_GATE: PromptRef (
            "Trash 1 card from your hand to delete up to 6000 DP total worth of your opponent's Digimon?",
                "手札を1枚破棄して、合計DP6000以下の相手のデジモンを消滅させる？",
                "廢除我方手牌1張，消滅對方合計在DP值6000以內的數碼寶貝？",
                "丢弃我方的1张手牌，消灭对方DP合计最高为6000的数码宝贝？",
        ),
        TRASH_COST_PICK: PromptRef (
            "Choose 1 card from your hand to trash (cost)",
                "コストとして破棄する手札を1枚選ぶ",
                "選擇我方1張手牌廢除（代價）",
                "选择我方1张手牌丢弃（代价）",
        ),
        DELETE_PICK: PromptRef (
            "Choose any number of your opponent's Digimon to delete (total DP 6000 or less)",
                "消滅させる相手のデジモンを好きな数選ぶ（合計DP6000以下）",
                "選擇任意數量的對方數碼寶貝消滅（合計在DP值6000以內）",
                "选择任意数量的对方数码宝贝消灭（DP合计最高为6000）",
        ),
    }
    ex10_048("EX10-048") {
        REDUCE_GATE: PromptRef (
            "Delete 1 of your Digimon with [Myotismon] in its text to reduce this card's play cost by 4?",
                "[ヴァンデモン]の記述がある自分のデジモン1体を消滅させ、このカードの登場コストを4減らす？",
                "消滅 1 隻有記載「吸血魔獸」的我方數碼寶貝，使此卡的登場消耗值 -4？",
                "消灭 1 只记述有「吸血魔兽」的我方数码宝贝，使此卡的登场费用 -4？",
        ),
        REDUCE_PICK: PromptRef (
            "Choose 1 of your Digimon with [Myotismon] in its text to delete (cost)",
                "コストとして消滅させる、[ヴァンデモン]の記述がある自分のデジモンを1体選ぶ",
                "選擇要消滅的 1 隻有記載「吸血魔獸」的我方數碼寶貝（費用）",
                "选择要消灭的 1 只记述有「吸血魔兽」的我方数码宝贝（费用）",
        ),
        GRANT_PICK: PromptRef (
            "Choose 1 of your purple Digimon to gain ＜Blocker＞ and ＜Retaliation＞ until your opponent's turn ends",
                "相手のターン終了まで≪ブロッカー≫と≪道連れ≫を得る自分の紫のデジモン1体を選ぶ",
                "選擇我方 1 隻紫色數碼寶貝，使其在對方回合結束前獲得《格擋》和《同行》",
                "选择我方的 1 只紫色数码宝贝，使其直到对方的回合结束为止获得《阻挡者》和《同归于尽》效果",
        ),
        PLAY_TAMER_GATE: PromptRef (
            "Play 1 purple Tamer card from your trash suspended without paying the cost?",
                "自分のトラッシュから、紫のテイマーカード1枚をコストを支払わずにレスト状態で登場させる？",
                "從你的廢卡區以休息狀態不需耗費消耗值登場 1 張紫色馴獸師卡？",
                "从你的废弃区不支付费用以休息状态登场 1 张紫色驯兽师卡牌？",
        ),
        PLAY_TAMER_PICK: PromptRef (
            "Choose 1 purple Tamer card in your trash to play suspended without paying the cost",
                "コストを支払わずにレスト状態で登場させる、自分のトラッシュの紫のテイマーカード1枚を選ぶ",
                "選擇你的廢卡區中 1 張紫色馴獸師卡，以休息狀態不需耗費消耗值登場",
                "选择你的废弃区中 1 张紫色驯兽师卡牌，不支付费用以休息状态登场",
        ),
    }
    ex10_049("EX10-049") {
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's level 3 or lower Digimon to delete (increase this level limit by 2 if your opponent has 10 or more cards in their trash)",
                "Lv.3以下の相手のデジモン1体を選んで消滅させる（相手のトラッシュが10枚以上なら、このLv.上限+2）",
                "選擇要消滅的對方1隻Lv.3以下數碼寶貝（若對方廢卡區有10張以上卡片，此Lv.上限+2）",
                "选择要消灭的对方1只等级不高于Lv.3的数码宝贝（若对方废弃区有10张或更多卡牌，此Lv.数值上限+2）",
        ),
    }
    ex10_050("EX10-050") {
        PLAY_BEELZEMON_GATE: PromptRef (
            "Play 1 [Beelzemon] from your trash without paying the cost?",
                "自分のトラッシュから「ベルゼブモン」1枚をコストを支払わずに登場させる？",
                "從我方廢卡區中，不需耗費消耗值登場1張「墮天地獄獸」？",
                "从我方的废弃区中，不支付费用登场1张“别西卜兽”？",
        ),
    }
    ex10_051("EX10-051") {
        TRASH_COST_GATE: PromptRef (
            "Trash 1 card from your hand to ＜De-Digivolve 1＞ 1 of your opponent's Digimon?",
                "手札を1枚破棄して、相手のデジモン1体を≪退化1≫する？",
                "廢除我方手牌 1 張，對 1 隻對方數碼寶貝進行《退化1》？",
                "丢弃我方的 1 张手牌，对 1 只对方数码宝贝进行《退化1》？",
        ),
        TRASH_COST_PICK: PromptRef (
            "Choose 1 card from your hand to trash (cost)",
                "コストとして破棄する手札を1枚選ぶ",
                "選擇要廢除的 1 張手牌（費用）",
                "选择要丢弃的 1 张手牌（费用）",
        ),
        DEDIGIVOLVE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to ＜De-Digivolve 1＞",
                "≪退化1≫する相手のデジモンを1体選ぶ",
                "選擇 1 隻要進行《退化1》的對方數碼寶貝",
                "选择 1 只要进行《退化1》的对方数码宝贝",
        ),
    }
    ex10_052("EX10-052") {
        OPP_DELETE_OR_RECOVERY: PromptRef (
            "You may delete 1 of your Digimon or Tamers (if this effect doesn't delete, your opponent ＜Recovery +1 ≪Deck≫＞)",
                "自分のデジモンかテイマーを1体消滅させてもよい（この効果で消滅しなかったなら、相手は≪リカバリー+1《デッキ》≫）",
                "你可以消滅 1 隻你的數碼寶貝或馴獸師（若以此效果沒有消滅，對方《復活+1《卡組》》）",
                "你可以消灭 1 只你的数码宝贝或驯兽师（若通过此效果没有消灭，则对方《恢复+1〈卡组〉》）",
        ),
        OPP_DELETE_OR_STAYS: PromptRef (
            "You may delete 1 of your Digimon or Tamers (if this effect doesn't delete, your opponent's [Lucemon: Chaos Mode] doesn't leave the battle area)",
                "自分のデジモンかテイマーを1体消滅させてもよい（この効果で消滅しなかったなら、相手の「ルーチェモン：フォールダウンモード」はバトルエリアを離れない）",
                "你可以消滅 1 隻你的數碼寶貝或馴獸師（若以此效果沒有消滅，對方的「光明獸：墮落形態」不會離開戰鬥區）",
                "你可以消灭 1 只你的数码宝贝或驯兽师（若通过此效果没有消灭，则对方的“光明兽：堕落形态”不会离开战斗区）",
        ),
        TRASH_COST_GATE: PromptRef (
            "Trash 1 card from your hand? Your opponent may delete 1 of their Digimon or Tamers; if this effect doesn't delete, you ＜Recovery +1 ≪Deck≫＞.",
                "自分の手札1枚を破棄する？相手は自身のデジモンかテイマー1体を消滅できる。この効果で消滅しなかったなら、自分は≪リカバリー+1《デッキ》≫。",
                "廢除我方手牌1張？對方可以消滅自身1隻數碼寶貝或馴獸師；若以此效果沒有消滅，我方《復活+1《卡組》》。",
                "丢弃我方的1张手牌？对方可以消灭其1只数码宝贝或驯兽师；若通过此效果没有消灭，则我方《恢复+1〈卡组〉》。",
        ),
        TRASH_COST_PICK: PromptRef (
            "Choose 1 card from your hand to trash (cost)",
                "コストとして破棄する手札のカードを1枚選ぶ",
                "選擇作為代價要廢除的 1 張手牌",
                "选择作为代价要丢弃的 1 张手牌",
        ),
    }
    ex10_053("EX10-053") {
        PLACE_PICK: PromptRef (
            "Choose up to 5 differently named Digimon cards with [Gammamon] in their names from your trash to place as this Digimon's bottom digivolution cards",
                "自分のトラッシュから、このデジモンの進化元の下に置く、名称に「ガンマモン」を含み、名称の異なるデジモンカードを5枚まで選ぶ",
                "從我方廢卡區中，選擇至多5張名稱包含「伽馬獸」且名稱不同的數碼寶貝卡，放置在此數碼寶貝的進化元下面",
                "从我方的废弃区中，选择最多5张名称中包含“伽马兽”且名称不同的数码宝贝卡牌，置于此数码宝贝的进化源最下方",
        ),
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with DP at most this Digimon's DP to delete",
                "消滅させる、このデジモン以下のDPの相手のデジモンを1体選ぶ",
                "選擇對方1隻DP值低於等於此數碼寶貝DP值的數碼寶貝消滅",
                "选择对方1只DP不高于此数码宝贝DP的数码宝贝消灭",
        ),
        ATTACK_GATE: PromptRef (
            "This Digimon may attack without suspending (5+ digivolution cards). Attack?",
                "このデジモンはレストせずにアタックできる（進化元5枚以上）。アタックする？",
                "此數碼寶貝可不休息進行攻擊（進化元 5 張以上）。要攻擊嗎？",
                "此数码宝贝可不转换为休息状态进行攻击（进化源 5 张以上）。要攻击吗？",
        ),
    }
    ex10_054("EX10-054") {
        SUSPEND_PICK: PromptRef (
            "You may suspend 2 of your opponent's Digimon or Tamers",
                "レストさせる相手のデジモン/テイマー2体を選べる",
                "可選擇對方 2 隻數碼寶貝/馴獸師，使其休息",
                "可以选择对方的 2 只数码宝贝/驯兽师，将其转换为休息状态",
        ),
        SKIP_PICK: PromptRef (
            "Choose 2 of your opponent's Digimon or Tamers so they can't unsuspend until their turn ends",
                "相手のターン終了までアクティブにならなくなる相手のデジモン/テイマー2体を選ぶ",
                "選擇對方 2 隻數碼寶貝/馴獸師，使其在對方回合結束前無法為活動狀態",
                "选择对方的 2 只数码宝贝/驯兽师，使其直到对方的回合结束为止无法转换为活跃状态",
        ),
        DELETE_SUSPENDED_PICK: PromptRef (
            "Choose 1 of your opponent's suspended Digimon to delete",
                "消滅させるレスト状態の相手のデジモンを1体選ぶ",
                "選擇要消滅的 1 隻休息狀態的對方數碼寶貝",
                "选择要消灭的 1 只处于休息状态的对方数码宝贝",
        ),
        TRASH_MAIN_GATE: PromptRef (
            "Delete 1 of your level 5 Digimon with [Myotismon] in its text to play this card with the play cost reduced by 7?",
                "「ヴァンデモン」の記述があるLv.5の自分のデジモン1体を消滅させて、このカードを支払う登場コスト-7で登場させる？",
                "消滅我方1隻有記載「吸血魔獸」Lv.5的數碼寶貝，使這張卡片可以耗費登場消耗值-7登場？",
                "消灭我方1只记述有“吸血魔兽”的Lv.5数码宝贝，并以需支付的登场费用-7登场此卡牌？",
        ),
        DELETE_COST_PICK: PromptRef (
            "Choose 1 of your level 5 Digimon with [Myotismon] in its text to delete (cost)",
                "コストとして消滅させる、「ヴァンデモン」の記述がある自分のLv.5のデジモン1体を選ぶ",
                "選擇作為費用消滅的、有記載[吸血魔獸]的你的 Lv.5 數碼寶貝",
                "选择作为费用消灭的、记述有[吸血魔兽]的你的 Lv.5 数码宝贝",
        ),
    }
    ex10_055("EX10-055") {
        DELETE_GATE: PromptRef (
            "Choose 1 of your Digimon, then delete it and 1 opponent Digimon whose level is no higher than its level?",
                "自分のデジモン1体を選び、そのデジモンのLv.以下の相手のデジモン1体と選んだ自分のデジモン1体を消滅させる？",
                "選擇我方1隻數碼寶貝，消滅對方1隻Lv.在該數碼寶貝Lv.以下的數碼寶貝和選擇的我方數碼寶貝？",
                "选择我方1只数码宝贝，消灭对方1只Lv.数值不高于该数码宝贝Lv.数值的数码宝贝和我方被选中的数码宝贝？",
        ),
        CHOOSE_SELF_PICK: PromptRef (
            "Choose 1 of your Digimon to delete",
                "消滅させる自分のデジモンを1体選ぶ",
                "選擇要消滅的我方數碼寶貝 1 隻",
                "选择要消灭的我方数码宝贝 1 只",
        ),
        DELETE_OPP_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon whose level is no higher than the level of your chosen Digimon to delete",
                "選んだ自分のデジモンのLv.以下の相手のデジモン1体を選んで消滅させる",
                "選擇要消滅的對方1隻Lv.在選擇的我方數碼寶貝Lv.以下的數碼寶貝",
                "选择要消灭的对方1只Lv.数值不高于我方被选中数码宝贝Lv.数值的数码宝贝",
        ),
        KEEP_GATE: PromptRef (
            "Trash 2 of this Digimon's digivolution cards so your Digimon with the [Bagra Army] trait don't leave the battle area by effects?",
                "このデジモンの進化元を選んで2枚破棄して、特徴に「バグラ軍」を持つ自分のデジモンを効果でバトルエリアから離れさせない？",
                "選擇並廢除此數碼寶貝的2張進化元卡片，使我方擁有「巴古拉軍」特徵的數碼寶貝不因效果離開戰鬥區？",
                "选择并丢弃此数码宝贝的2张进化源，使我方拥有“巴格拉军”特征的数码宝贝不会因效果离开战斗区？",
        ),
    }
    ex10_056("EX10-056") {
        PLACE_GATE: PromptRef (
            "Place 1 of your opponent's Digimon as another of their Digimon's bottom digivolution card or under 1 of their Tamers?",
                "相手のデジモン1体を、他の相手のデジモンの進化元の下か相手のテイマーの下に置く？",
                "將對方1隻數碼寶貝放置在對方其他的數碼寶貝的進化元下面或對方馴獸師下面？",
                "将对方的1只数码宝贝置于对方其它数码宝贝的进化源最下方或对方驯兽师的下方？",
        ),
        PLACE_SOURCE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to place as another of their Digimon's bottom digivolution card or under 1 of their Tamers",
                "他の相手のデジモンの進化元の下か相手のテイマーの下に置く、相手のデジモン1体を選ぶ",
                "選擇對方1隻數碼寶貝，放置在對方其他的數碼寶貝的進化元下面或對方馴獸師下面",
                "选择对方的1只数码宝贝，置于对方其它数码宝贝的进化源最下方或对方驯兽师的下方",
        ),
        PLACE_HOST_PICK: PromptRef (
            "Choose another of your opponent's Digimon to place the chosen Digimon as its bottom digivolution card, or choose 1 of their Tamers to place it under",
                "選んだデジモンを進化元の下に置く他の相手のデジモンか、下に置く相手のテイマー1体を選ぶ",
                "選擇對方其他的1隻數碼寶貝或1隻馴獸師，將所選數碼寶貝放置在其進化元下面或馴獸師下面",
                "选择对方其它的1只数码宝贝或1张驯兽师，将所选数码宝贝置于其进化源最下方或驯兽师下方",
        ),
        SECURITY_TRASH_GATE: PromptRef (
            "Trash 2 of this Digimon's digivolution cards to trash your opponent's top security card?",
                "このデジモンの進化元を2枚破棄して、相手のセキュリティの上から1枚を破棄する？",
                "廢除2張此數碼寶貝的進化元卡，從對方安全區最上面廢除1張卡片？",
                "丢弃此数码宝贝的2张进化源，并丢弃对方安防区最上方的1张卡牌？",
        ),
    }
    ex10_057("EX10-057") {
        DELETE_UNSUSP_PICK: PromptRef (
            "Choose 1 of your opponent's unsuspended Digimon to delete",
                "消滅させるアクティブの相手のデジモンを1体選ぶ",
                "選擇要消滅的 1 隻處於活動狀態的對方數碼寶貝",
                "选择要消灭的 1 只处于活跃状态的对方数码宝贝",
        ),
    }
    ex10_058("EX10-058") {
        GRANT_TARGET_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon or Tamers to gain \"[End of Your Turn] Delete 1 of your Digimon\" (until their turn ends)",
                "「【自分のターン終了時】自分のデジモン1体を消滅させる。」の効果を与える相手のデジモン/テイマーを1体選ぶ（相手のターン終了まで）",
                "選擇 1 隻對方數碼寶貝或馴獸師，造成其「【我方回合結束時】消滅我方1隻的數碼寶貝。」的效果（直到對方回合結束）",
                "选择 1 只对方数码宝贝或驯兽师，给与其“【我方的回合结束时】消灭我方的1只数码宝贝。”效果（直到对方的回合结束为止）",
        ),
        PLAY_LE4_GATE: PromptRef (
            "Trash 2 of this Digimon's digivolution cards? Then, you may play 1 level 4 or lower purple Digimon card from your trash without paying the cost.",
                "このデジモンの進化元を選んで2枚破棄する？その後、自分のトラッシュから紫のLv.4以下のデジモンカード1枚をコストを支払わずに登場できる。",
                "選擇並廢除此數碼寶貝的2張進化元卡片？之後，可從我方廢卡區不需耗費消耗值登場1張Lv.4以下的紫色數碼寶貝卡片。",
                "选择并丢弃此数码宝贝的2张进化源？此后，可以从我方废弃区不支付费用登场1张等级不高于Lv.4的紫色数码宝贝卡牌。",
        ),
        PLAY_LE4_PICK: PromptRef (
            "Choose 1 level 4 or lower purple Digimon card from your trash to play without paying the cost",
                "自分のトラッシュから、コストを支払わずに登場させる紫のLv.4以下のデジモンカード1枚を選ぶ",
                "選擇我方廢卡區中要不需耗費消耗值登場的1張Lv.4以下紫色數碼寶貝卡片",
                "选择我方废弃区中要不支付费用登场的1张等级不高于Lv.4的紫色数码宝贝卡牌",
        ),
        GRANT_DELETE_PICK: PromptRef (
            "Choose 1 of your Digimon to delete",
                "消滅させる自分のデジモンを1体選ぶ",
                "選擇要消滅的我方數碼寶貝 1 隻",
                "选择要消灭的我方数码宝贝 1 只",
        ),
    }
    ex10_059("EX10-059") {
        BLIND_HOST_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon or Tamers to place 1 card chosen blindly from their hand face up as that Digimon's bottom digivolution card or at the bottom of the cards under that Tamer",
                "相手の手札1枚を見ないで選び、表向きで進化元の下かテイマーの下のカードの一番下に置く、相手のデジモンかテイマー1体を選ぶ",
                "選擇對方1隻數碼寶貝或馴獸師，不查看並選擇對方1張手牌，正面朝上放置在該數碼寶貝的進化元下面，或該馴獸師下面卡片的最下面",
                "选择对方的1只数码宝贝或1张驯兽师，不确认手牌内容而选择对方的1张手牌，将其正面朝上置于该数码宝贝的进化源最下方，或该驯兽师下方卡牌的最下方",
        ),
        PLACE3_GATE: PromptRef (
            "Place 3 [Bagra Army] trait Digimon cards from your trash as this Digimon's top digivolution cards to delete 1 of your opponent's Digimon or Tamers with cards under it?",
                "自分のトラッシュから、特徴に「バグラ軍」を持つデジモンカード3枚をこのデジモンの進化元の上に置くことで、下にカードがある相手のデジモンかテイマー1体を消滅させる？",
                "從我方廢卡區中，將3張擁有「巴古拉軍」特徵的數碼寶貝卡放置在此數碼寶貝的進化元上面，消滅對方1隻下面有卡片的數碼寶貝或馴獸師？",
                "从我方的废弃区中，将3张拥有“巴格拉军”特征的数码宝贝卡牌置于此数码宝贝的进化源最上方，消灭对方1只下方存在卡牌的数码宝贝或1张下方存在卡牌的驯兽师？",
        ),
        PLACE3_PICK: PromptRef (
            "Choose 3 [Bagra Army] trait Digimon cards from your trash to place as this Digimon's top digivolution cards",
                "自分のトラッシュから、このデジモンの進化元の上に置く、特徴に「バグラ軍」を持つデジモンカード3枚を選ぶ",
                "從我方廢卡區中，選擇3張擁有「巴古拉軍」特徵的數碼寶貝卡，放置在此數碼寶貝的進化元上面",
                "从我方的废弃区中，选择3张拥有“巴格拉军”特征的数码宝贝卡牌，置于此数码宝贝的进化源最上方",
        ),
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon or Tamers with cards under it to delete",
                "下にカードがある相手のデジモンかテイマー1体を選んで消滅させる",
                "選擇對方1隻下面有卡片的數碼寶貝或馴獸師消滅",
                "选择对方1只下方存在卡牌的数码宝贝或1张下方存在卡牌的驯兽师消灭",
        ),
    }
    ex10_060("EX10-060") {
        LARVA_GATE: PromptRef (
            "Play 1 [Lucemon: Larva] from your trash to your empty breeding area without paying the cost to delete all of your opponent's Digimon with the highest level?",
                "自分のトラッシュの「ルーチェモン：ラルバ」1枚を空いている自分の育成エリアにコストを支払わずに登場させることで、最もLv.の高い相手のデジモン全てを消滅させる？",
                "從你的廢卡區將 1 張「光明獸：幼蟲」不需耗費消耗值登場至我方育成區空位，消滅對方全數 Lv.最高的數碼寶貝？",
                "从你的废弃区不支付费用将 1 张“光明兽：幼虫”登场到我方空闲的养成区中，并消灭对方所有 Lv.数值最高的数码宝贝？",
        ),
        OPP_DELETE_PICK: PromptRef (
            "You may delete 1 of your Digimon or Tamers (if this effect doesn't delete, your opponent trashes your top security card and unsuspends their [Lucemon: Satan Mode])",
                "自分のデジモンかテイマーを1体消滅させてもよい（この効果で消滅しなかったなら、相手はあなたのセキュリティを上から1枚破棄し、相手の「ルーチェモン：サタンモード」をアクティブにする）",
                "你可以消滅 1 隻你的數碼寶貝或馴獸師（若以此效果沒有消滅，對方從你的安全區最上面廢除 1 張卡片，並將對方的「光明獸：撒旦型態」置為活動狀態）",
                "你可以消灭 1 只你的数码宝贝或驯兽师（若通过此效果没有消灭，则对方丢弃你安防区最上方的 1 张卡牌，并将对方的“光明兽：撒旦形态”转换为活跃状态）",
        ),
        LARVA_PICK: PromptRef (
            "Choose 1 [Lucemon: Larva] in your trash to play in your empty breeding area",
             "空いている自分の育成エリアに登場させる、自分のトラッシュの「ルーチェモン：ラルバ」1枚を選ぶ",
             "選擇你的廢卡區中「光明獸：幼蟲」1 張，登場至我方育成區空位",
             "选择你的废弃区中“光明兽：幼虫”1 张，登场到我方空闲的养成区中",
        ),
    }
    ex10_061("EX10-061") {
        GROUP_DARK_MASTERS: HeadingRef (
            "Dark Masters",
                "ダークマスターズ",
                "黑暗四天王",
                "黑暗四天王",
        ),
        UNDER_PICK: PromptRef (
            "Choose 1 card of each different name with the [Dark Masters] trait from this Digimon's digivolution cards to play without paying the costs",
                "このデジモンの進化元から、コストを支払わずに登場させる、名称の異なる特徴に「ダークマスターズ」を持つカードを1枚ずつ選ぶ",
                "從此數碼寶貝的進化元中，選擇要不需耗費消耗值登場的、名稱不同且擁有「黑暗四天王」特徵的卡片各1張",
                "从此数码宝贝的进化源中，选择要不支付费用登场的、名称不同且拥有“黑暗四天王”特征的卡牌各1张",
        ),
        SECURITY_PICK: PromptRef (
            "Choose 1 face-up card of each different name with the [Dark Masters] trait from your security stack to place under this card",
                "自分のセキュリティから、このカードの下に置く、名称の異なる特徴に「ダークマスターズ」を持つ表向きのカードを1枚ずつ選ぶ",
                "從我方安全區中，選擇要放置在此卡片下面的、名稱不同且擁有「黑暗四天王」特徵的正面朝上卡片各1張",
                "从我方安防区中，选择要置于此卡牌最下方的、名称不同且拥有“黑暗四天王”特征的正面朝上卡牌各1张",
        ),
        WOULD_PLAY_GATE: PromptRef (
            "Place 1 face-up card of each different name with the [Dark Masters] trait from your security stack under this card to reduce its play cost by 4 for each card placed?",
                "自分のセキュリティから、名称の異なる特徴に「ダークマスターズ」を持つ表向きのカードを1枚ずつこのカードの下に置き、置いたカード1枚ごとに支払う登場コストを4減らす？",
                "從我方安全區中，將名稱不同且擁有「黑暗四天王」特徵的正面朝上卡片各1張放置在此卡片下面，每放置1張使此卡片的登場消耗值-4？",
                "从我方安防区中，将名称不同且拥有“黑暗四天王”特征的正面朝上卡牌各1张置于此卡牌最下方，每放置1张使此卡牌的登场费用-4？",
        ),
    }
    ex10_062("EX10-062") {
        SUSPEND_GATE: PromptRef (
            "Suspend this Tamer to ＜Draw 1＞ (effects trashed your Digimon's link card)?",
                "このテイマーをレストさせることで、≪1ドロー≫する（自分のデジモンのリンクカードが効果で破棄された）？",
                "使此馴獸師休息，《1抽》（我方數碼寶貝的連線卡片因效果而被廢除）？",
                "将此驯兽师转换为休息状态，《抽1张卡》（我方数码宝贝的链接卡牌因效果被丢弃）？",
        ),
        FUSE_GATE: PromptRef (
            "Have 1 of your Digimon app fuse into a Digimon card in your hand?",
                "自分のデジモン1体を手札のデジモンカードにアプ合体させる？",
                "將我方1隻數碼寶貝APP合體成我方手牌中的數碼寶貝卡？",
                "将我方的1只数码宝贝应用合体成我方手牌中的数码宝贝卡牌？",
        ),
        FUSE_PICK: PromptRef (
            "Choose the App Fusion Digimon card in your hand to fuse into",
                "アプ合体先となる、手札のデジモンカードを選ぶ",
                "選擇要APP合體成的、我方手牌中的數碼寶貝卡",
                "选择要应用合体成的、我方手牌中的数码宝贝卡牌",
        ),
    }
    ex10_063("EX10-063") {
        RETURN_GATE: PromptRef (
            "Return this Tamer to the bottom of the deck, then you may play 1 [Close] from your hand without paying the cost; then, if you have no Digimon, you may play 1 [Sunarizamon] from your trash without paying the cost?",
                "このテイマーをデッキの下に戻すことで、自分の手札から「クローズ」1枚をコストを支払わずに登場できる。その後、自分のデジモンがいないなら、自分のトラッシュから「スナリザモン」1枚をコストを支払わずに登場できる？",
                "將此馴獸師放回卡組下面，從你的手牌中，可將 1 張「克洛茲」不需耗費消耗值登場。之後，若場上不存在我方數碼寶貝，可從你的廢卡區不需耗費消耗值登場 1 張「沙蜥蝪獸」？",
                "将此驯兽师放回到卡组的最下方，并可以从你的手牌中，不支付费用登场 1 张“克洛兹”。此后，若我方场上不存在数码宝贝，则可以从你的废弃区中，不支付费用登场 1 张“沙蜥蜴兽”？",
        ),
        SUSPEND_GATE: PromptRef (
            "Suspend this Tamer to gain 1 memory?",
                "このテイマーをレストさせることで、メモリー+1？",
                "使此馴獸師休息，記憶體+1？",
                "将此驯兽师转换为休息状态，内存值+1？",
        ),
    }
    ex10_064("EX10-064") {
        PLACE_GATE: PromptRef (
            "Place 1 Digimon card with the [Bagra Army] or [Twilight] trait from your hand or trash under this Tamer to ＜Draw 1＞?",
                "自分の手札かトラッシュから、特徴に「バグラ軍」か「トワイライト」を持つデジモンカード1枚をこのテイマーの下に置いて、≪1ドロー≫する？",
                "從我方手牌或廢卡區，將1張擁有「巴古拉軍」或「Twilight」特徵的數碼寶貝卡片放置在此馴獸師下面，以《1抽》？",
                "从我方手牌或废弃区，将1张拥有“巴格拉军”或“黑军”特征的数码宝贝卡牌置于此驯兽师下方，并《抽1张卡》？",
        ),
        PLACE_PICK: PromptRef (
            "Choose 1 Digimon card with the [Bagra Army] or [Twilight] trait from your hand or trash to place under this Tamer",
                "自分の手札かトラッシュから、このテイマーの下に置く、特徴に「バグラ軍」か「トワイライト」を持つデジモンカード1枚を選ぶ",
                "從我方手牌或廢卡區，選擇要放置在此馴獸師下面的1張擁有「巴古拉軍」或「Twilight」特徵的數碼寶貝卡片",
                "从我方手牌或废弃区，选择要置于此驯兽师下方的1张拥有“巴格拉军”或“黑军”特征的数码宝贝卡牌",
        ),
        XROS_GATE: PromptRef (
            "Suspend this Tamer to allow 1 card from under your Tamers and 1 card from your trash for each matching Digimon's DigiXros?",
                "このテイマーをレストさせ、条件を満たす各カードのデジクロスに自分のテイマーの下とトラッシュから1枚ずつ使用する？",
                "使此馴獸師休息，允許每張擁有「巴古拉軍」或「Twilight」特徵且持有數碼合體條件的我方數碼寶貝卡片在數碼合體時從我方馴獸師下面與廢卡區各使用 1 張卡片？",
                "将此驯兽师转换为休息状态，允许每张拥有“巴格拉军”或“黑军”特征且拥有数码合体条件的我方数码宝贝卡牌在数码合体时从我方驯兽师下方与废弃区各使用 1 张卡牌？",
        ),
    }
    ex10_065("EX10-065") {
        PLAYED_RUSH_PICK: PromptRef (
            "Choose 1 of the played Digimon with [Myotismon] in its name to gain ＜Rush＞ for the turn",
                "ターン終了まで、≪速攻≫を得る、登場した名称に「ヴァンデモン」を含むデジモン1体を選ぶ",
                "選擇登場的其中1隻名稱包含「吸血魔獸」的數碼寶貝，在這個回合，使其獲得《速攻》",
                "选择登场的其中1只名称中包含“吸血魔兽”的数码宝贝，在本回合，使其获得《速攻》效果",
        ),
        DELETE_GATE: PromptRef (
            "Delete this Tamer to give 1 of the played Digimon with [Myotismon] in its name ＜Rush＞ for the turn, then gain 1 memory?",
                "このテイマーを消滅させることで、ターン終了まで、登場した名称に「ヴァンデモン」を含むデジモン1体に≪速攻≫を与え、その後、メモリー+1する？",
                "消滅此馴獸師，在這個回合，使登場的其中1隻名稱包含「吸血魔獸」的數碼寶貝獲得《速攻》，之後記憶體+1？",
                "消灭此驯兽师，在本回合，使登场的其中1只名称中包含“吸血魔兽”的数码宝贝获得《速攻》效果，此后内存值+1？",
        ),
    }
    ex10_066("EX10-066") {
        PLACE_GATE: PromptRef (
            "With 6 or fewer cards in your hand, place this Tamer as the bottom digivolution card of 1 of your Digimon with [Belphemon] in its name, then that Digimon may digivolve into a Digimon card with [Belphemon] in its name in your trash without paying the cost?",
                "自分の手札が6枚以下なら、このテイマーを名称に「ベルフェモン」を含む自分のデジモンの進化元の下に置くことで、そのデジモンを自分のトラッシュの名称に「ベルフェモン」を含むデジモンカードにコストを支払わずに進化できる？",
                "若我方手牌 6 張以下，將此馴獸師放置在我方名稱含有「貝爾菲獸」的數碼寶貝進化元下面，該數碼寶貝可以不需耗費消耗值進化成你的廢卡區中名稱包含「貝爾菲獸」的數碼寶貝卡？",
                "若我方手牌不多于 6 张，可将此驯兽师置于我方名称中包含“贝尔菲兽”的数码宝贝进化源最下方，并可以不支付费用将该数码宝贝进化成你的废弃区中名称中包含“贝尔菲兽”的数码宝贝卡牌？",
        ),
        HOST_PICK: PromptRef (
            "Choose 1 of your Digimon with [Belphemon] in its name to place this Tamer as its bottom digivolution card",
                "このテイマーを進化元の下に置く、名称に「ベルフェモン」を含む自分のデジモン1体を選ぶ",
                "選擇我方 1 隻名稱含有「貝爾菲獸」的數碼寶貝，將此馴獸師放置在其進化元下面",
                "选择我方 1 只名称中包含“贝尔菲兽”的数码宝贝，将此驯兽师置于其进化源最下方",
        ),
        TARGET_PICK: PromptRef (
            "Choose the [Belphemon]-name Digimon card in your trash to digivolve into without paying the cost",
                "コストを支払わず進化する、トラッシュの[ベルフェモン]を名前に持つデジモンカードを選ぶ",
                "選擇要不需耗費消耗值進化成的、你的廢卡區中名稱包含「貝爾菲獸」的數碼寶貝卡",
                "选择要不支付费用进化成的、你的废弃区中名称中包含“贝尔菲兽”的数码宝贝卡牌",
        ),
    }
    ex10_067("EX10-067") {
        PLACE_GATE: PromptRef (
            "Suspend this Tamer and place 1 Digimon card with ＜Save＞ in its text from under your Tamers as that Digimon's bottom digivolution card to give it ＜Alliance＞ for the turn?",
                "このテイマーをレストさせ、自分のテイマーの下から≪セーブ≫の記述があるデジモンカード1枚をそのデジモンの進化元の下に置き、ターン終了までそのデジモンに≪連携≫を与える？",
                "使此馴獸師休息，從我方馴獸師下面，將1張有記載《儲存》的數碼寶貝卡片放置在該數碼寶貝進化元最下面，使其這個回合獲得《聯手》？",
                "将此驯兽师转换为休息状态，从我方驯兽师下方，将1张记述有《保存》的数码宝贝卡牌置于该数码宝贝进化源最下方，使其本回合获得《联协》？",
        ),
        PLACE_PICK: PromptRef (
            "Choose 1 Digimon card with ＜Save＞ in its text from under your Tamers to place as that Digimon's bottom digivolution card",
                "自分のテイマーの下から、そのデジモンの進化元の下に置く、≪セーブ≫の記述があるデジモンカード1枚を選ぶ",
                "從我方馴獸師下面，選擇要放置在該數碼寶貝進化元最下面的1張有記載《儲存》的數碼寶貝卡片",
                "从我方驯兽师下方，选择要置于该数码宝贝进化源最下方的1张记述有《保存》的数码宝贝卡牌",
        ),
    }
    ex10_068("EX10-068") {
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's play cost 5 or lower Digimon to delete",
                "消滅させる、登場コスト5以下の相手のデジモン1体を選ぶ",
                "選擇對方1隻登場消耗值5以下的數碼寶貝消滅",
                "选择对方1只登场费用不高于5的数码宝贝消灭",
        ),
        RETURN_GATE: PromptRef (
            "Return 1 Digimon card from your opponent's trash to the bottom of their deck to play 1 level 4 or lower Digimon card with the same color as the returned card from your hand or trash without paying the cost?",
                "相手のトラッシュから、デジモンカード1枚を相手のデッキの下に戻すことで、自分の手札かトラッシュから、戻したカードと同じ色のLv.4以下のデジモンカード1枚をコストを支払わずに登場させる？",
                "從對方廢卡區中，將1張數碼寶貝卡放回對方卡組下面，從我方手牌或廢卡區中，不需耗費消耗值登場1張和放回的卡片顏色相同且Lv.4以下的數碼寶貝卡？",
                "从对方的废弃区中，将1张数码宝贝卡牌放回到其卡组最下方，从我方手牌或废弃区中，不支付费用登场1张颜色与放回的卡牌颜色相同且等级不高于Lv.4的数码宝贝卡牌？",
        ),
        RETURN_PICK: PromptRef (
            "Choose 1 Digimon card from your opponent's trash to return to the bottom of their deck",
                "相手のトラッシュから、相手のデッキの下に戻すデジモンカード1枚を選ぶ",
                "從對方廢卡區中，選擇1張數碼寶貝卡放回對方卡組下面",
                "从对方的废弃区中，选择1张数码宝贝卡牌放回到其卡组最下方",
        ),
        PLAY_PICK: PromptRef (
            "Choose 1 level 4 or lower Digimon card with the same color as the returned card from your hand or trash to play without paying the cost",
                "自分の手札かトラッシュから、コストを支払わずに登場させる、戻したカードと同じ色のLv.4以下のデジモンカード1枚を選ぶ",
                "從我方手牌或廢卡區中，選擇1張和放回的卡片顏色相同且Lv.4以下的數碼寶貝卡，不需耗費消耗值登場",
                "从我方手牌或废弃区中，选择1张颜色与放回的卡牌颜色相同且等级不高于Lv.4的数码宝贝卡牌，不支付费用登场",
        ),
    }
    ex10_069("EX10-069") {
        PLAY_GATE: PromptRef (
            "Play 1 [Sunarizamon] or [Close] from your hand or trash without paying the cost?",
                "手札かトラッシュから「スナリザモン」か「クローズ」を1枚、コストを支払わずに登場する？",
                "從你的手牌或廢卡區不需耗費消耗值登場 1 張「沙蜥蝪獸」或「克洛茲」？",
                "从手牌或废弃区不支付费用登场 1 张「沙蜥蜴兽」或「克洛兹」？",
        ),
        DIGIVOLVE_GATE: PromptRef (
            "Trash this card, then 1 of your [Mineral] or [Rock] trait Digimon may digivolve into a Digimon card with both the [Mineral] and [LIBERATOR] traits in your hand with the digivolution cost reduced by 3?",
                "このカードを破棄し、特徴に「鉱物型」/「鉱石型」を持つ自分のデジモン1体を、手札の特徴に「鉱物型」と「リベレイター」を持つデジモンカードに支払う進化コスト-3で進化できる？",
                "廢除這張卡片，我方 1 隻擁有「礦物型」/「礦石型」特徵的數碼寶貝可以耗費進化消耗值 -3 進化成手牌中擁有「礦物型」和「界放者」特徵的數碼寶貝卡？",
                "丢弃此卡牌，可以将我方 1 只拥有“矿物型”/“矿石型”特征的数码宝贝以需支付的进化费用 -3 进化成手牌中拥有“矿物型”和“界放者”特征的数码宝贝卡牌？",
        ),
        SOURCE_PICK: PromptRef (
            "Choose 1 of your [Mineral] or [Rock] trait Digimon to digivolve",
                "進化させる自分の[鉱物型]か[鉱石型]のデジモンを1体選ぶ",
                "選擇要進化的我方[礦物型]或[礦石型]數碼寶貝 1 隻",
                "选择要进化的我方[矿物型]或[矿石型]数码宝贝 1 只",
        ),
        TARGET_PICK: PromptRef (
            "Choose the Digimon card with both the [Mineral] and [LIBERATOR] traits in your hand to digivolve into (digivolution cost -3)",
                "進化先となる、手札の特徴に「鉱物型」と「リベレイター」を持つデジモンカードを選ぶ（支払う進化コスト-3）",
                "選擇要進化成的、手牌中擁有「礦物型」和「界放者」特徵的數碼寶貝卡（進化消耗值 -3）",
                "选择要进化成的、手牌中拥有“矿物型”和“界放者”特征的数码宝贝卡牌（需支付的进化费用 -3）",
        ),
    }
    ex10_070("EX10-070") {
        DELAY_GATE: PromptRef (
            "Trash this card? Then, you may link 1 Digimon card with the [Appmon] trait from your trash to 1 of those Digimon without paying the cost.",
                "このカードを破棄する？その後、自分のトラッシュから、特徴に「アプモン」を持つデジモンカード1枚をそのデジモン1体にコストを支払わずにリンクできる。",
                "廢除此卡片？之後，可從我方廢卡區，將1張擁有「APP獸」特徵的數碼寶貝卡片不需耗費消耗值與其中1隻數碼寶貝連線。",
                "丢弃此卡牌？此后，可以从我方废弃区，不支付费用将1张拥有“应用兽”特征的数码宝贝卡牌与其中1只数码宝贝链接。",
        ),
        LINK_PICK: PromptRef (
            "Choose 1 Digimon card with the [Appmon] trait from your trash to link to that Digimon without paying the cost",
                "自分のトラッシュから、そのデジモンにコストを支払わずにリンクする、特徴に「アプモン」を持つデジモンカード1枚を選ぶ",
                "從我方廢卡區，選擇要不需耗費消耗值與該數碼寶貝連線的1張擁有「APP獸」特徵的數碼寶貝卡片",
                "从我方废弃区，选择要不支付费用与该数码宝贝链接的1张拥有“应用兽”特征的数码宝贝卡牌",
        ),
    }
    ex10_071("EX10-071") {
        ACTIVATE_GATE: PromptRef (
            "Return this card from your trash to the bottom of your deck to trash your top security card and have 1 of your Digimon attack without suspending?",
                "トラッシュのこのカードをデッキの下に戻すことで、自分のセキュリティを上から1枚破棄し、自分のデジモン1体でレストせずにアタックする？",
                "將我方廢卡區的這張卡片放回卡組下面，從我方安全區最上面廢除1張卡片，並使用我方1隻數碼寶貝不置為休息狀態進行攻擊？",
                "将我方废弃区的此卡牌放回到卡组最下方，丢弃我方安防区最上方的1张卡牌，并用我方1只数码宝贝不转换为休息状态而进行攻击？",
        ),
        ATTACKER_PICK: PromptRef (
            "Choose 1 of your Digimon to attack without suspending",
                "レストせずにアタックさせる、自分のデジモンを1体選ぶ",
                "選擇我方1隻數碼寶貝，不置為休息狀態進行攻擊",
                "选择我方1只数码宝贝，不转换为休息状态而进行攻击",
        ),
        GRANT_TARGET: PromptRef (
            "Choose 1 of your Digimon with [Lucemon] in its name to gain ＜Raid＞, ＜Piercing＞, ＜Blocker＞ and +3000 DP until your opponent's turn ends",
                "相手のターン終了まで、≪突進≫と≪貫通≫と≪ブロッカー≫を得てDP+3000する、名称に「ルーチェモン」を含む自分のデジモン1体を選ぶ",
                "選擇我方1隻名稱包含「光明獸」的數碼寶貝，在對方回合結束前，使其獲得《突進》和《貫通》和《格擋》、DP值+3000",
                "选择我方1只名称中包含“光明兽”的数码宝贝，直到对方的回合结束为止，使其获得《突进》《贯通》和《阻挡者》效果，且DP+3000",
        ),
        SECURITY_GATE: PromptRef (
            "Play 1 [Lucemon] from your trash without paying the cost?",
                "自分のトラッシュから「ルーチェモン」1枚をコストを支払わずに登場させる？",
                "從我方廢卡區中，不需耗費消耗值登場1張「光明獸」？",
                "从我方的废弃区中，不支付费用登场1张“光明兽”？",
        ),
    }
