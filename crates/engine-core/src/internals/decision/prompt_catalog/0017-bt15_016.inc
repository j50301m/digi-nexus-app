    bt15_016("BT15-016") {
        CANT_ATTACK_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with 8000 DP or more that can't attack until the end of their turn",
                "相手のターン終了までアタックできなくする、DP8000以上の相手のデジモンを1体選ぶ",
                "選擇 1 隻 DP值 8000 以上的對方數碼寶貝，使其直到對方回合結束無法攻擊",
                "选择 1 只 DP为8000或更高的对方数码宝贝，使其直到对方的回合结束无法攻击",
        ),
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with 6000 DP or less to delete",
                "DP6000以下の相手のデジモンを1体選んで消滅させる",
                "選擇 1 隻 DP值 6000 以下的對方數碼寶貝消滅",
                "选择 1 只 DP不高于 6000 的对方数码宝贝消灭",
        ),
        RETURN_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with 7000 DP or less to return to the hand",
                "手札に戻す、DP7000以下の相手のデジモンを1体選ぶ",
                "選擇 1 隻 DP值 7000 以下的對方數碼寶貝放回手牌",
                "选择 1 只 DP不高于 7000 的对方数码宝贝放回到手牌",
        ),
    }
    bt15_017("BT15-017") {
        DELETE_LOWEST_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with the lowest DP to delete",
                "DPが最も低い相手のデジモンを1体選んで消滅させる",
                "選擇 1 隻DP值最低的對方數碼寶貝消滅",
                "选择 1 只DP最低的对方数码宝贝消灭",
        ),
        PLAY_GATE: PromptRef (
            "Play 1 red Digimon card with 5000 DP or less or 1 red Tamer card from your hand without paying the cost?",
                "コストを支払わずに、自分の手札の赤のDP5000以下のデジモンカードか赤のテイマーカードを1枚登場させる？",
                "不需耗費消耗值，從我方手牌中登場 1 張紅色DP值5000以下的數碼寶貝卡或紅色馴獸師卡？",
                "不支付费用，从我方的手牌中登场 1 张DP不高于5000的红色数码宝贝卡牌或 1 张红色驯兽师卡牌？",
        ),
    }
    bt15_018("BT15-018") {
        DELETE_LOWEST_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with the lowest DP to delete",
                "DPが最も低い相手のデジモンを1体選んで消滅させる",
                "選擇 1 隻 DP值最低的對方數碼寶貝消滅",
                "选择 1 只 DP 最低的对方数码宝贝消灭",
        ),
        DELETE_HIGHEST_COST_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with the highest play cost to delete",
                "登場コストが最も高い相手のデジモンを1体選んで消滅させる",
                "選擇 1 隻登場消耗值最高的對方數碼寶貝消滅",
                "选择 1 只登场费用最高的对方数码宝贝消灭",
        ),
    }
    bt15_019("BT15-019") {
        TRASH_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to trash its bottom digivolution card",
                "一番下の進化元を破棄する相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝廢除其最下面的進化元",
                "选择 1 只对方数码宝贝丢弃其最下方的进化源",
        ),
    }
    bt15_020("BT15-020") {
        BLOCKER_PICK: PromptRef (
            "Choose 1 of your Digimon to gain ＜Blocker＞ until the end of your opponent's turn",
                "相手のターン終了まで≪ブロッカー≫を得る自分のデジモンを1体選ぶ",
                "選擇 1 隻我方數碼寶貝獲得《格擋》，直到對方回合結束",
                "选择 1 只我方数码宝贝获得《阻挡者》，直到对方的回合结束",
        ),
    }
    bt15_021("BT15-021") {
        GROUP_ADD_TRAIT: HeadingRef (
            "card with the [Sea Beast], [Plesiosaur], [Beastkin] or [X Antibody] trait",
                "特徴に「海獣型」/「首長竜型」/「獣人型」/「X抗体」を持つカード",
                "擁有「海獸型」/「蛇頸龍型」/「獸人型」/「X抗體」特徵的卡片",
                "拥有“海兽型”/“长颈龙型”/“兽人型”/“X抗体”特征的卡牌",
        ),
        ADD_PICK: PromptRef (
            "Add 1 card with the [Sea Beast], [Plesiosaur], [Beastkin] or [X Antibody] trait among the revealed cards to your hand",
                "オープンしたカードから、特徴に「海獣型」「首長竜型」「獣人型」「X抗体」を持つカードを1枚手札に加える",
                "從翻開的卡片中選擇 1 張擁有「海獸型」/「蛇頸龍型」/「獸人型」/「X抗體」特徵的卡片加入手牌",
                "从翻开的卡牌中选择 1 张拥有“海兽型”/“长颈龙型”/“兽人型”/“X抗体”特征的卡牌加入手牌",
        ),
        CANT_ATTACK_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon (digivolution cards ≤ this Digimon's): it can't attack until the end of their turn",
                "進化元の枚数がこのデジモン以下の相手のデジモンを1体選ぶ：相手のターン終了までアタックできない",
                "選擇 1 隻進化元卡張數少於等於此數碼寶貝進化元卡張數的對方數碼寶貝：在對方回合結束前無法攻擊",
                "选择 1 只进化源张数不多于此数码宝贝进化源张数的对方数码宝贝：直到对方的回合结束无法进行攻击",
        ),
    }
    bt15_022("BT15-022") {
        CANT_ATTACK_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon: it can't attack until the end of their turn",
                "相手のターン終了までアタックできない相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝：直到對方回合結束不能攻擊",
                "选择 1 只对方数码宝贝：直到对方的回合结束不能攻击",
        ),
    }
    bt15_023("BT15-023") {
        TRASH_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to trash its bottom 2 digivolution cards",
                "進化元を下から2枚破棄する相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝，從下面廢除其 2 張進化元卡",
                "选择 1 只对方数码宝贝，丢弃其最下方的 2 张进化源",
        ),
    }
    bt15_024("BT15-024") {
        PLAY_PICK: PromptRef (
            "Choose 1 Tamer card with [Matt Ishida] in its name from your hand to play (play cost reduced by 3)",
                "登場コストを3減らして登場させる、手札の名称に[石田ヤマト]を含むテイマーカードを1枚選ぶ",
                "選擇我方手牌中要登場的 1 張名稱包含「石田大和」的馴獸師卡（登場消耗值-3）",
                "选择我方手牌中要登场的 1 张名称中包含“石田大和”的驯兽师卡牌（登场费用-3）",
        ),
    }
    bt15_026("BT15-026") {
        DRAW_TRASH_PICK: PromptRef (
            "You have 5 or more cards in your hand: choose 1 card in your hand to trash",
                "自分の手札が5枚以上：自分の手札のカードを1枚選んで破棄する",
                "我方手牌有5張以上：選擇我方手牌中 1 張卡片廢除",
                "我方持有5张或更多手牌：选择我方手牌中 1 张卡牌丢弃",
        ),
        CANT_SUSPEND_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon or Tamers: it can't suspend until the end of their turn",
                "相手のターン終了までレストできない相手のデジモンかテイマーを1体選ぶ",
                "選擇 1 隻對方數碼寶貝或馴獸師：在對方回合結束前無法休息",
                "选择 1 只对方数码宝贝或 1 张驯兽师：直到对方的回合结束为止无法转换为休息状态",
        ),
    }
    bt15_028("BT15-028") {
        TRASH_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to trash its bottom 3 digivolution cards",
                "一番下の進化元を3枚破棄する相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝廢除其最下面的3張進化元",
                "选择 1 只对方数码宝贝丢弃其最下方的3张进化源",
        ),
    }
    bt15_029("BT15-029") {
        PLACE_GATE: PromptRef (
            "Place 1 of your other blue Digimon as this Digimon's bottom digivolution card to return an opponent's Digimon with a level less than or equal to the placed card's level to the deck bottom?",
                "他の青の自分のデジモン1体をこのデジモンの進化元の下に置いて、置いたカードのLv.以下の相手のデジモンをデッキの下に戻す？",
                "將我方 1 隻其他藍色數碼寶貝放置在此數碼寶貝的進化元下面，將Lv.低於等於放置卡片Lv.的對方數碼寶貝放回卡組下面？",
                "将我方另 1 只蓝色数码宝贝置于此数码宝贝的进化源最下方，将等级不高于放置卡牌Lv.的对方数码宝贝放回到其卡组最下方？",
        ),
        PLACE_SOURCE: PromptRef (
            "Choose 1 of your other blue Digimon to place as this Digimon's bottom digivolution card (cost)",
                "コストとしてこのデジモンの進化元の下に置く、他の青の自分のデジモンを1体選ぶ",
                "選擇要放置在此數碼寶貝進化元下面的我方 1 隻其他藍色數碼寶貝（代價）",
                "选择要置于此数码宝贝进化源最下方的我方另 1 只蓝色数码宝贝（代价）",
        ),
        RETURN_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with a level less than or equal to the placed card's level to return to the bottom of the deck",
                "置いたカードのLv.以下の相手のデジモンを1体選んでデッキの下に戻す",
                "選擇 1 隻Lv.低於等於放置卡片Lv.的對方數碼寶貝放回卡組下面",
                "选择 1 只等级不高于放置卡牌Lv.的对方数码宝贝放回到其卡组最下方",
        ),
        UNSUSPEND_GATE: PromptRef (
            "Place 1 of your other blue Digimon as this Digimon's bottom digivolution card to unsuspend it?",
                "他の青の自分のデジモン1体をこのデジモンの進化元の下に置いて、このデジモンをアクティブにする？",
                "將我方 1 隻其他藍色數碼寶貝放置在此數碼寶貝的進化元下面，以將此數碼寶貝置為活動狀態？",
                "将我方另 1 只蓝色数码宝贝置于此数码宝贝的进化源最下方，以将此数码宝贝转换为活跃状态？",
        ),
    }
    bt15_030("BT15-030") {
        BOUNCE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with no digivolution cards to return to the bottom of the deck",
                "進化元のない相手のデジモンを1体選んでデッキの下に戻す",
                "選擇 1 隻未持有進化元的對方數碼寶貝放回卡組下面",
                "选择 1 只没有进化源的对方数码宝贝放回到其卡组最下方",
        ),
    }
    bt15_031("BT15-031") {
        BOUNCE_PICK: PromptRef (
            "Choose 1 of your opponent's level 5 or lower Digimon to return to the hand",
                "Lv.5以下の相手のデジモンを1体選んで手札に戻す",
                "選擇 1 隻 Lv.5 以下的對方數碼寶貝放回手牌",
                "选择 1 只 等级不高于 Lv.5 的对方数码宝贝放回手牌",
        ),
    }
    bt15_032("BT15-032") {
        RETURN_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with as many or fewer digivolution cards as this Digimon to return to the hand",
                "進化元の枚数がこのデジモン以下の相手のデジモンを1体選んで手札に戻す",
                "選擇 1 隻進化元卡張數少於等於此數碼寶貝進化元卡張數的對方數碼寶貝放回手牌",
                "选择 1 只进化源张数不多于此数码宝贝进化源张数的对方数码宝贝放回到其手牌中",
        ),
    }
    bt15_034("BT15-034") {
        ADD_GATE: PromptRef (
            "Add the top card of your security stack to your hand?",
                "自分のセキュリティの一番上のカードを手札に加える？",
                "將我方安全區最上面1張卡片加入手牌？",
                "将我方安防区最上方1张卡牌加入手牌？",
        ),
        PLACE_PICK: PromptRef (
            "Choose the yellow Digimon card with the [Vaccine] trait to place on your security stack",
                "自分のセキュリティに置く特徴に[ワクチン種]を持つ黄色のデジモンカードを選ぶ",
                "選擇要置於我方安全區的擁有「疫苗種」特徵的黃色數碼寶貝卡",
                "选择要置于我方安防区的拥有“疫苗种”特征的黄色数码宝贝卡牌",
        ),
        END_PICK: PromptRef (
            "Place it at the TOP or the BOTTOM of your security stack?",
                "自分のセキュリティの一番上と一番下、どちらに置く？",
                "要置於我方安全區的上面還是下面？",
                "要置于我方安防区的最上方还是最下方？",
        ),
        MODE_TOP: PromptRef (
            "Top", "上に置く", "上面", "最上方",
        ),
        MODE_BOTTOM: PromptRef (
            "Bottom", "下に置く", "下面", "最下方",
        ),
        DEBUFF_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to get -2000 DP for the turn",
                "このターンの間DP-2000する相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝，這個回合 DP值-2000",
                "选择 1 只对方数码宝贝，本回合 DP-2000",
        ),
    }
    bt15_035("BT15-035") {
        COST_GATE: PromptRef (
            "Trash 1 card with [Numemon] or [Sukamon] in its name from your hand to give 1 of your opponent's Digimon ＜Security A. -1＞ until the end of your opponent's turn?",
                "自分の手札の名称に「ヌメモン」/「スカモン」を含むカードを1枚破棄して、相手のターン終了まで相手のデジモン1体に≪Sアタック-1≫を与える？",
                "廢除我方手牌中 1 張名稱包含「鼻涕獸」/「大便獸」的卡片，在對方回合結束前造成對方 1 隻數碼寶貝《S攻擊-1》？",
                "丢弃我方手牌中 1 张名称中包含“鼻涕兽”/“大便兽”的卡牌，直到对方的回合结束为止给予对方 1 只数码宝贝《安防攻击-1》效果？",
        ),
        COST_PICK: PromptRef (
            "Choose the card with [Numemon] or [Sukamon] in its name in your hand to trash",
                "破棄する、自分の手札の名称に「ヌメモン」/「スカモン」を含むカードを選ぶ",
                "選擇要廢除的我方手牌中名稱包含「鼻涕獸」/「大便獸」的卡片",
                "选择要丢弃的我方手牌中名称中包含“鼻涕兽”/“大便兽”的卡牌",
        ),
        GRANT_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to give ＜Security A. -1＞ until the end of your opponent's turn",
                "相手のターン終了まで≪Sアタック-1≫を与える相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝，在對方回合結束前造成《S攻擊-1》",
                "选择 1 只对方数码宝贝，直到对方的回合结束为止给予《安防攻击-1》效果",
        ),
        INHERITED_GRANT: PromptRef (
            "Choose 1 of your opponent's Digimon to give ＜Security A. -1＞ until the end of your opponent's turn",
                "相手のターン終了まで≪Sアタック-1≫を与える相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝，在對方回合結束前造成《S攻擊-1》",
                "选择 1 只对方数码宝贝，直到对方的回合结束为止给予《安防攻击-1》效果",
        ),
    }
    bt15_036("BT15-036") {
        COST_GATE: PromptRef (
            "Trash the top or bottom card of your security stack to give 1 opponent's Digimon -6000 DP until the end of their turn?",
                "自分のセキュリティを上か下から1枚破棄して、相手のターン終了まで相手のデジモン1体をDP-6000する？",
                "從我方安全區上面或下面廢除 1 張卡片，使 1 隻對方數碼寶貝在對方回合結束前 DP值-6000？",
                "丢弃我方安防区最上方或最下方的 1 张卡牌，使 1 只对方数码宝贝直到对方的回合结束为止 DP-6000？",
        ),
        END_PICK: PromptRef (
            "Trash the TOP or the BOTTOM card of your security stack?",
                "自分のセキュリティを上か下から、どちらから破棄する？",
                "要廢除安全區上面還是下面的卡片？",
                "要丢弃我方安防区最上方还是最下方的卡牌？",
        ),
        MODE_TOP: PromptRef (
            "Top", "上から破棄", "從上面廢除", "从最上方丢弃",
        ),
        MODE_BOTTOM: PromptRef (
            "Bottom", "下から破棄", "從下面廢除", "从最下方丢弃",
        ),
        TARGET_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to get -6000 DP until the end of their turn",
                "相手のターン終了までDP-6000する相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝，在對方回合結束前 DP值-6000",
                "选择 1 只对方数码宝贝，直到对方的回合结束为止 DP-6000",
        ),
    }
    bt15_037("BT15-037") {
        EFFECT_TRASH_GATE: PromptRef (
            "An effect trashed this card from your security stack — play it without paying the cost?",
                "効果でセキュリティから破棄されたこのカードを、コストを支払わず登場させる？",
                "此卡因效果從安全區被廢除，不需耗費消耗值登場它？",
                "此卡因效果从安防区被丢弃，不支付费用登场它？",
        ),
    }
    bt15_038("BT15-038") {
        COST_GATE: PromptRef (
            "Trash the top or bottom card of your security stack to give 1 of your opponent's Digimon -6000 DP until the end of your opponent's turn?",
                "自分のセキュリティを上か下から1枚破棄して、相手のターン終了まで相手のデジモン1体をDP-6000する？",
                "從我方安全區上面或下面廢除 1 張卡片，在對方回合結束前使對方 1 隻數碼寶貝DP值-6000？",
                "丢弃我方安防区最上方或最下方的 1 张卡牌，直到对方的回合结束为止使对方 1 只数码宝贝DP-6000？",
        ),
        END_PICK: PromptRef (
            "Trash the TOP or the BOTTOM card of your security stack?",
                "自分のセキュリティの一番上と一番下、どちらを破棄する？",
                "要廢除我方安全區上面還是下面的卡片？",
                "要丢弃我方安防区最上方还是最下方的卡牌？",
        ),
        MODE_TOP: PromptRef (
            "Top", "上から破棄", "從上面廢除", "从最上方丢弃",
        ),
        MODE_BOTTOM: PromptRef (
            "Bottom", "下から破棄", "從下面廢除", "从最下方丢弃",
        ),
        TARGET_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to get -6000 DP until the end of their turn",
                "相手のターン終了までDP-6000する相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝，在對方回合結束前DP值-6000",
                "选择 1 只对方数码宝贝，直到对方的回合结束为止DP-6000",
        ),
    }
    bt15_039("BT15-039") {
        PICK: PromptRef (
            "Choose 1 of your opponent's Digimon: until the end of their turn, it gets -3000 DP and gains \"[On Deletion] Lose 1 memory\"",
                "相手のデジモン1体を選ぶ：相手のターン終了まで、DP-3000し、「【消滅時】メモリー-1」の効果を与える",
                "選擇對方1隻數碼寶貝：在對方回合結束前，DP值-3000，並造成「【消滅時】記憶體-1」的效果",
                "选择对方1只数码宝贝：直到对方的回合结束为止，DP-3000，并给与其“【消灭时】内存值-1”效果",
        ),
    }
    bt15_040("BT15-040") {
        PLAY_GATE: PromptRef (
            "Play 1 [Numemon] or level 3 Digimon card from your hand without paying the cost?",
                "手札から[ヌメモン]かLv.3のデジモンカードを1枚コストを支払わず登場させる？",
                "從手牌不需耗費消耗值登場 1 張「鼻涕獸」或Lv.3 數碼寶貝卡？",
                "从手牌不支付费用登场 1 张“鼻涕兽”或Lv.3 数码宝贝卡牌？",
        ),
        DEBUFF_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to get -2000 DP for each of your Digimon until the end of their turn",
                "相手のターン終了まで、自分のデジモン1体ごとにDP-2000する相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝，在對方回合結束前，我方每有1隻數碼寶貝，其DP值-2000",
                "选择 1 只对方数码宝贝，直到对方的回合结束为止，我方每有1只数码宝贝，其DP-2000",
        ),
    }
    bt15_041("BT15-041") {
        DEBUFF_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to get -6000 DP until the end of their turn",
                "相手のターン終了までDP-6000する相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝，在對方回合結束前DP值-6000",
                "选择 1 只对方数码宝贝，直到对方的回合结束为止DP-6000",
        ),
        PLAY_GATE: PromptRef (
            "Delete this Digimon to play 1 [Rosemon] or [Jijimon] from your hand without paying the cost, then activate that Digimon's [When Digivolving] effects?",
                "このデジモンを消滅させて、自分の手札から「ロゼモン」か「ジジモン」を1枚コストを支払わずに登場させ、その後そのデジモンの【進化時】効果を発揮する？",
                "消滅此數碼寶貝，從我方手牌中不需耗費消耗值登場 1 張「薔薇獸」或「公公獸」，之後發揮該數碼寶貝的【進化時】效果？",
                "消灭此数码宝贝，从我方的手牌中不支付费用登场 1 张“蔷薇兽”或“公公兽”，此后发动该数码宝贝的【进化时】效果？",
        ),
        PLAY_PICK: PromptRef (
            "Choose the [Rosemon] or [Jijimon] in your hand to play without paying the cost",
                "コストを支払わずに登場させる自分の手札の「ロゼモン」か「ジジモン」を選ぶ",
                "選擇要不需耗費消耗值登場的我方手牌中的「薔薇獸」或「公公獸」",
                "选择要不支付费用登场的我方手牌中的“蔷薇兽”或“公公兽”",
        ),
    }
    bt15_042("BT15-042") {
        COST_GATE: PromptRef (
            "Trash the top or bottom card of your security stack to give 1 opponent's Digimon -9000 DP until the end of their turn?",
                "自分のセキュリティを上か下から1枚破棄して、相手のターン終了まで相手のデジモン1体をDP-9000する？",
                "從我方安全區上面或下面廢除 1 張卡片，使 1 隻對方數碼寶貝在對方回合結束前 DP值-9000？",
                "丢弃我方安防区最上方或最下方的 1 张卡牌，使 1 只对方数码宝贝直到对方的回合结束为止 DP-9000？",
        ),
        COST_END_PICK: PromptRef (
            "Trash the TOP or the BOTTOM card of your security stack?",
                "自分のセキュリティを上か下から、どちらから破棄する？",
                "要廢除安全區上面還是下面的卡片？",
                "要丢弃我方安防区最上方还是最下方的卡牌？",
        ),
        TARGET_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to get -9000 DP until the end of their turn",
                "相手のターン終了までDP-9000する相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝，在對方回合結束前 DP值-9000",
                "选择 1 只对方数码宝贝，直到对方的回合结束为止 DP-9000",
        ),
        PLACE_GATE: PromptRef (
            "Place 1 yellow card from your hand at the top or bottom of your security stack?",
                "自分の手札の黄のカードを1枚、自分のセキュリティの上か下に置く？",
                "將我方手牌中 1 張黃色卡片放置在我方安全區的上面或下面？",
                "将我方手牌中 1 张黄色卡牌置于我方安防区最上方或最下方？",
        ),
        PLACE_PICK: PromptRef (
            "Choose the yellow card to place on your security stack",
                "セキュリティに置く黄色のカードを選ぶ",
                "選擇要放置在我方安全區的黃色卡片",
                "选择要置于我方安防区的黄色卡牌",
        ),
        PLACE_END_PICK: PromptRef (
            "Place it at the TOP or the BOTTOM of your security stack?",
                "自分のセキュリティの上か下、どちらに置く？",
                "要置於安全區的上面還是下面？",
                "要置于安防区的最上方还是最下方？",
        ),
        MODE_TOP: PromptRef (
            "Top", "上から/上に", "上面", "最上方",
        ),
        MODE_BOTTOM: PromptRef (
            "Bottom", "下から/下に", "下面", "最下方",
        ),
    }
    bt15_043("BT15-043") {
        SUSPEND_COST: PromptRef (
            "Choose 1 Digimon to suspend (cost)",
                "コストとしてレストさせるデジモンを1体選ぶ",
                "選擇要使其休息的 1 隻數碼寶貝（費用）",
                "选择要转换为休息状态的 1 只数码宝贝（费用）",
        ),
        BUFF_PICK: PromptRef (
            "Choose 1 of your Digimon with the [Insectoid] trait to get +3000 DP until the end of your opponent's turn",
                "相手のターン終了までDP+3000する、特徴に[昆虫型]を持つ自分のデジモンを1体選ぶ",
                "選擇1隻擁有「昆蟲型」特徵的我方數碼寶貝，在對方回合結束前DP值+3000",
                "选择1只拥有“昆虫型”特征的我方数码宝贝，直到对方的回合结束为止DP+3000",
        ),
    }
    bt15_044("BT15-044") {
        RESTRICT_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon that can't unsuspend until the end of their turn",
                "相手のターン終了時までアクティブにできなくする相手のデジモンを1体選ぶ",
                "選擇 1 隻直到對方回合結束前無法為活動狀態的對方數碼寶貝",
                "选择 1 只直到对方的回合结束前无法转换为活跃状态的对方数码宝贝",
        ),
    }
    bt15_045("BT15-045") {
        SUSPEND_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to suspend",
                "レストさせる相手のデジモンを1体選ぶ",
                "選擇要使其休息的 1 隻對方數碼寶貝",
                "选择要转换为休息状态的 1 只对方数码宝贝",
        ),
    }
    bt15_048("BT15-048") {
        RESTRICT_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to prevent it from unsuspending until the end of their turn",
                "相手のターン終了時までアクティブにできなくする相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝，使其在對方回合結束前無法為活動狀態",
                "选择 1 只对方数码宝贝，使其直到对方的回合结束为止无法转换为活跃状态",
        ),
        SUSPEND_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to suspend",
                "レストさせる相手のデジモンを1体選ぶ",
                "選擇要使其休息的 1 隻對方數碼寶貝",
                "选择要转换为休息状态的 1 只对方数码宝贝",
        ),
    }
    bt15_049("BT15-049") {
        BUFF_PICK: PromptRef (
            "Choose 1 of your Digimon to get +3000 DP until the end of your opponent's turn",
                "相手のターン終了までDP+3000する自分のデジモンを1体選ぶ",
                "選擇1隻我方數碼寶貝，在對方回合結束前DP值+3000",
                "选择1只我方数码宝贝，直到对方的回合结束为止DP+3000",
        ),
        SWITCH_GATE: PromptRef (
            "Switch the target of the attacking opponent Digimon to this Digimon?",
                "アタックしている相手のデジモンのアタックの対象をこのデジモンに変更する？",
                "將正在攻擊的對方數碼寶貝的攻擊對象改為此數碼寶貝？",
                "将正在攻击的对方数码宝贝的攻击对象改为此数码宝贝？",
        ),
    }
    bt15_052("BT15-052") {
        RETURN_PICK: PromptRef (
            "Choose 1 of your opponent's suspended Digimon to return to the bottom of the deck",
                "デッキの下に戻すレスト状態の相手のデジモンを1体選ぶ",
                "選擇要放回卡組下面的 1 隻休息狀態的對方數碼寶貝",
                "选择要放回卡组最下方的 1 只处于休息状态的对方数码宝贝",
        ),
        PLAY_PICK: PromptRef (
            "Choose the Digimon card with the [Dark Masters] trait (other than [Puppetmon]) to play for free",
                "コストを支払わず登場させる特徴に[ダークマスターズ]を持つデジモンカード（[ピノッキモン]以外）を選ぶ",
                "選擇要不需耗費消耗值登場的擁有「黑暗四天王」特徵的數碼寶貝卡（「木偶獸」以外）",
                "选择要不支付费用登场的拥有“黑暗四天王”特征的数码宝贝卡牌（“木偶兽”以外）",
        ),
    }
    bt15_053("BT15-053") {
        SUSPEND_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to suspend",
                "レストさせる相手のデジモンを1体選ぶ",
                "選擇要使其休息的 1 隻對方數碼寶貝",
                "选择要转换为休息状态的 1 只对方数码宝贝",
        ),
        PIERCING_PICK: PromptRef (
            "Choose 1 of your Digimon to gain ＜Piercing＞ for the turn",
                "このターンの間≪貫通≫を得る自分のデジモンを1体選ぶ",
                "選擇 1 隻我方數碼寶貝，這個回合獲得《貫通》",
                "选择 1 只我方数码宝贝，本回合获得《贯通》",
        ),
    }
    bt15_054("BT15-054") {
        SUSPEND_DIGI: PromptRef (
            "Choose 1 of your opponent's Digimon to suspend (can't unsuspend until the end of their turn)",
                "レストさせる相手のデジモンを1体選ぶ（相手のターン終了時までアクティブにできない）",
                "選擇要使其休息的 1 隻對方數碼寶貝（直到對方回合結束前無法為活動狀態）",
                "选择要转换为休息状态的 1 只对方数码宝贝（直到对方的回合结束前无法转换为活跃状态）",
        ),
        SUSPEND_TAMER: PromptRef (
            "Choose 1 of your opponent's Tamers to suspend (can't unsuspend until the end of their turn)",
                "レストさせる相手のテイマーを1体選ぶ（相手のターン終了までアクティブにならない）",
                "選擇要使其休息的 1 隻對方馴獸師（在對方回合結束前無法為活動狀態）",
                "选择要转换为休息状态的 1 张对方驯兽师（直到对方的回合结束前无法转换为活跃状态）",
        ),
        REACT_GATE: PromptRef (
            "Suspend 1 of your opponent's Digimon?",
                "相手のデジモンを1体レストさせる？",
                "使 1 隻對方數碼寶貝休息？",
                "将 1 只对方数码宝贝转换为休息状态？",
        ),
        REACT_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to suspend",
                "レストさせる相手のデジモンを1体選ぶ",
                "選擇要使其休息的 1 隻對方數碼寶貝",
                "选择要转换为休息状态的 1 只对方数码宝贝",
        ),
    }
    bt15_055("BT15-055") {
        GROUP_MACHINE_CYBORG: HeadingRef (
            "card with the [Machine] or [Cyborg] trait",
                "特徴に「マシーン型」/「サイボーグ型」を持つカード",
                "擁有「機械型」/「生化型」特徵的卡片",
                "拥有“机械型”/“改造型”特征的卡牌",
        ),
        GROUP_BLACK_TAMER: HeadingRef (
            "black Tamer card",
                "黒のテイマーカード",
                "黑色馴獸師卡",
                "黑色驯兽师卡牌",
        ),
        ADD_PICK: PromptRef (
            "Add 1 card with the [Machine] or [Cyborg] trait and 1 black Tamer card among the revealed cards to your hand",
                "オープンしたカードから特徴に[マシーン型]か[サイボーグ型]を持つカード1枚と黒のテイマーカード1枚を手札に加える",
                "從翻開的卡片中選擇 1 張擁有「機械型」/「生化型」特徵的卡片與 1 張黑色馴獸師卡加入手牌",
                "从翻开的卡牌中选择 1 张拥有“机械型”/“改造型”特征的卡牌与 1 张黑色驯兽师卡牌加入手牌",
        ),
    }
    bt15_056("BT15-056") {
        PLACE_GATE: PromptRef (
            "Place 1 [Shuu Yulin] from your hand as this Digimon's bottom digivolution card to make it unaffected by your opponent's Digimon effects until the end of their turn?",
                "自分の手札の「徐月鈴」1枚をこのデジモンの進化元の下に置き、相手のターン終了まで相手のデジモンの効果を受けないようにする？",
                "將我方手牌中 1 張「徐月鈴」放置到此數碼寶貝的進化元下面，使其在對方回合結束前不受對方數碼寶貝的效果影響？",
                "将我方手牌中 1 张“徐 月铃”置于此数码宝贝的进化源最下方，使其直到对方的回合结束为止不受到对方数码宝贝的效果影响？",
        ),
        SUSPEND_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon or Tamers with a play cost less than or equal to this Digimon's play cost to suspend",
                "このデジモンの登場コスト以下の相手のデジモンかテイマーを1体レストさせる",
                "選擇對方 1 隻登場消耗值小於等於此數碼寶貝登場消耗值的數碼寶貝或馴獸師休息",
                "选择对方 1 只登场费用不高于此数码宝贝登场费用的数码宝贝或 1 张符合该条件的驯兽师转换为休息状态",
        ),
    }
    bt15_057("BT15-057") {
        PLAY_GATE: PromptRef (
            "Play 1 Digimon card with [Numemon] in its name from your trash without paying the cost?",
                "自分のトラッシュから名称に「ヌメモン」を含むデジモンカード1枚をコストを支払わずに登場させる？",
                "從我方廢卡區，不需耗費消耗值登場 1 張名稱包含「鼻涕獸」的數碼寶貝卡？",
                "从我方废弃区，不支付费用登场 1 张名称中包含“鼻涕兽”的数码宝贝卡牌？",
        ),
    }
    bt15_058("BT15-058") {
        SUSPEND_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to suspend",
                "レストさせる相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝休息",
                "选择 1 只对方数码宝贝转换为休息状态",
        ),
        INHERITED_SUSPEND_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon or Tamers (play cost ≤ this Digimon's) to suspend",
                "このデジモンの登場コスト以下の相手のデジモンかテイマーを1体レストさせる",
                "選擇 1 隻登場消耗值在此數碼寶貝的登場消耗值以下的對方數碼寶貝或馴獸師休息",
                "选择 1 只登场费用不高于此数码宝贝的登场费用的对方数码宝贝或驯兽师转换为休息状态",
        ),
    }
    bt15_059("BT15-059") {
        PLACE_GATE: PromptRef (
            "Place 1 [Marvin Jackson] from your hand as this Digimon's bottom digivolution card to ＜De-Digivolve 1＞ an opponent's Digimon?",
                "自分の手札の「マーヴィン・ジャクソン」1枚をこのデジモンの進化元の下に置き、相手のデジモン1体を≪退化1≫する？",
                "將我方手牌中 1 張「馬文・傑克遜」放置到此數碼寶貝的進化元下面，對 1 隻對方數碼寶貝進行《退化1》？",
                "将我方手牌中 1 张“马文 杰克逊”置于此数码宝贝的进化源最下方，对 1 只对方数码宝贝进行《退化1》？",
        ),
        DEDIGIV_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to ＜De-Digivolve 1＞",
                "≪退化1≫する相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝進行《退化1》",
                "选择 1 只对方数码宝贝进行《退化1》",
        ),
    }
    bt15_060("BT15-060") {
        DV_GATE: PromptRef (
            "Have 1 of your other Digimon digivolve into a black Digimon card with [Greymon] or [Garurumon] in its name in your hand with the digivolution cost reduced by 2?",
                "他の自分のデジモン1体を、手札の名称に[グレイモン]/[ガルルモン]を含む黒のデジモンカードに進化コスト-2で進化させる？",
                "讓我方另 1 隻數碼寶貝以進化消耗值-2進化成手牌中名稱包含「暴龍獸」/「加魯魯獸」的黑色數碼寶貝卡？",
                "让我方另 1 只数码宝贝以进化费用-2进化成手牌中名称中包含“暴龙兽”/“加鲁鲁兽”的黑色数码宝贝卡牌？",
        ),
        DV_SOURCE_PICK: PromptRef (
            "Choose 1 of your other Digimon to digivolve",
                "進化させる他の自分のデジモンを1体選ぶ",
                "選擇要進化的我方另 1 隻數碼寶貝",
                "选择要进化的我方另 1 只数码宝贝",
        ),
        DV_TARGET_PICK: PromptRef (
            "Choose the black Digimon card with [Greymon] or [Garurumon] in its name in your hand to digivolve into",
                "進化先の手札の名称に[グレイモン]/[ガルルモン]を含む黒のデジモンカードを1枚選ぶ",
                "選擇進化成的手牌中名稱包含「暴龍獸」/「加魯魯獸」的黑色數碼寶貝卡",
                "选择进化成的手牌中名称中包含“暴龙兽”/“加鲁鲁兽”的黑色数码宝贝卡牌",
        ),
        DEDIGIV_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to ＜De-Digivolve 1＞",
                "≪退化1≫する相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝進行《退化1》",
                "选择 1 只对方数码宝贝进行《退化1》",
        ),
    }
    bt15_061("BT15-061") {
        TRASH_GATE: PromptRef (
            "Trash 1 card with the [Machine] or [Cyborg] trait from your hand to make 1 of your Digimon undeletable by opponent effects until the end of their turn?",
                "手札の特徴に[マシーン型]か[サイボーグ型]を持つカード1枚を破棄し、自分のデジモン1体を相手のターン終了まで相手の効果で消滅しないようにする？",
                "廢除手牌1張擁有「機械型」/「生化型」特徵的卡片，使我方 1 隻數碼寶貝直到對方回合結束前不會被對方的效果消滅？",
                "丢弃手牌1张拥有“机械型”/“改造型”特征的卡牌，使我方 1 只数码宝贝直到对方的回合结束前不会被对方效果消灭？",
        ),
        TRASH_PICK: PromptRef (
            "Choose a card with the [Machine] or [Cyborg] trait in your hand to trash (cost)",
                "コストとして破棄する手札の特徴に[マシーン型]か[サイボーグ型]を持つカードを1枚選ぶ",
                "選擇要廢除的 1 張手牌中擁有「機械型」/「生化型」特徵的卡片（費用）",
                "选择要丢弃的 1 张手牌中拥有“机械型”/“改造型”特征的卡牌（费用）",
        ),
        IMMUNE_PICK: PromptRef (
            "Choose 1 of your Digimon to be undeletable by opponent effects until the end of their turn",
                "相手のターン終了まで相手の効果で消滅しない自分のデジモンを1体選ぶ",
                "選擇 1 隻我方數碼寶貝，直到對方回合結束前不會被對方的效果消滅",
                "选择 1 只我方数码宝贝，直到对方的回合结束前不会被对方效果消灭",
        ),
    }
    bt15_063("BT15-063") {
        DIGIVOLVE_GATE: PromptRef (
            "Digivolve this Digimon into a Digimon card with the [Beast Dragon] or [DigiPolice] trait in your hand without paying the cost?",
                "このデジモンを手札の特徴に[獣竜型]/[デジ対]を持つデジモンカードにコストを支払わずに進化させる？",
                "將此數碼寶貝不需耗費消耗值進化成手牌中 1 張擁有「獸龍型」/「數對」特徵的數碼寶貝卡？",
                "将此数码宝贝不支付费用进化成手牌中 1 张拥有“兽龙型”/“数码部队”特征的数码宝贝卡牌？",
        ),
        DIGIVOLVE_TARGET: PromptRef (
            "Choose the Digimon card with the [Beast Dragon] or [DigiPolice] trait in your hand to digivolve into",
                "進化先の手札の特徴に[獣竜型]/[デジ対]を持つデジモンカードを1枚選ぶ",
                "選擇進化成的手牌中擁有「獸龍型」/「數對」特徵的數碼寶貝卡",
                "选择进化成的手牌中拥有“兽龙型”/“数码部队”特征的数码宝贝卡牌",
        ),
        UNSUSPEND_PICK: PromptRef (
            "Choose 1 of your Digimon with the [Beast Dragon] or [DigiPolice] trait to unsuspend",
                "アクティブにする、特徴に[獣竜型]/[デジ対]を持つ自分のデジモンを1体選ぶ",
                "選擇我方 1 隻擁有「獸龍型」/「數對」特徵的數碼寶貝置為活動狀態",
                "选择我方 1 只拥有“兽龙型”/“数码部队”特征的数码宝贝转换为活跃状态",
        ),
    }
    bt15_064("BT15-064") {
        GROUP_PLACE_CANDIDATE: HeadingRef (
            "[Machine], [Cyborg] or [SoC] trait card",
                "特徴に「マシーン型」/「サイボーグ型」/「SoC」を持つカード",
                "擁有「機械型」/「生化型」/「SoC」特徵的卡片",
                "拥有“机械型”/“改造型”/“SoC”特征的卡牌",
        ),
        GROUP_ADD_CANDIDATE: HeadingRef (
            "[Machine], [Cyborg] or [SoC] trait card",
                "特徴に「マシーン型」/「サイボーグ型」/「SoC」を持つカード",
                "擁有「機械型」/「生化型」/「SoC」特徵的卡片",
                "拥有“机械型”/“改造型”/“SoC”特征的卡牌",
        ),
        PLACE_PICK: PromptRef (
            "Choose 1 revealed card with the [Machine], [Cyborg], or [SoC] trait to place under this Digimon (bottom)",
                "オープンした特徴に[マシーン型]か[サイボーグ型]か[SoC]を持つカードを1枚、このデジモンの一番下の進化元として置く",
                "選擇翻開的 1 張擁有「機械型」/「生化型」/「SoC」特徵的卡片置於此數碼寶貝最下面的進化元",
                "选择翻开的 1 张拥有“机械型”/“改造型”/“SoC”特征的卡牌置于此数码宝贝最下方的进化源",
        ),
        ADD_PICK: PromptRef (
            "Choose 1 revealed card with the [Machine], [Cyborg], or [SoC] trait to add to your hand",
                "オープンした特徴に[マシーン型]か[サイボーグ型]か[SoC]を持つカードを1枚手札に加える",
                "選擇翻開的 1 張擁有「機械型」/「生化型」/「SoC」特徵的卡片加入手牌",
                "选择翻开的 1 张拥有“机械型”/“改造型”/“SoC”特征的卡牌加入手牌",
        ),
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's play cost 3 or lower Digimon or Tamers to delete",
                "消滅させる、登場コスト3以下の相手のデジモンかテイマーを1体選ぶ",
                "選擇要消滅的 1 隻登場消耗值 3 以下的對方數碼寶貝或馴獸師",
                "选择要消灭的 1 只登场费用不高于 3的对方数码宝贝或驯兽师",
        ),
        DEDIGIV_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to ＜De-Digivolve 1＞",
                "≪退化1≫する相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝進行《退化1》",
                "选择 1 只对方数码宝贝进行《退化1》",
        ),
    }
    bt15_065("BT15-065") {
        DEDIGIV_GATE: PromptRef (
            "Trash 1 card with [Numemon] in its name from your hand or this Digimon's digivolution cards to ＜De-Digivolve 1＞ an opponent's Digimon?",
                "自分の手札かこのデジモンの進化元から名称に「ヌメモン」を含むカード1枚を破棄し、相手のデジモン1体を≪退化1≫する？",
                "從我方手牌或此數碼寶貝的進化元中廢除 1 張名稱包含「鼻涕獸」的卡片，對 1 隻對方數碼寶貝進行《退化1》？",
                "从我方手牌或此数码宝贝的进化源中丢弃 1 张名称中包含“鼻涕兽”的卡牌，对 1 只对方数码宝贝进行《退化1》？",
        ),
        TRASH_SOURCE_PICK: PromptRef (
            "Choose the card with [Numemon] in its name to trash (from your hand or this Digimon's digivolution cards)",
                "破棄する名称に「ヌメモン」を含むカードを選ぶ（自分の手札かこのデジモンの進化元）",
                "選擇要廢除的名稱包含「鼻涕獸」的卡片（我方手牌或此數碼寶貝的進化元）",
                "选择要丢弃的名称中包含“鼻涕兽”的卡牌（我方手牌或此数码宝贝的进化源）",
        ),
        DEDIGIV_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to ＜De-Digivolve 1＞",
                "≪退化1≫する相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝進行《退化1》",
                "选择 1 只对方数码宝贝进行《退化1》",
        ),
        PLACE_GATE: PromptRef (
            "Place 1 card with [Numemon] in its name from your trash as this Digimon's bottom digivolution card so all your opponent's Digimon with a play cost of 5 or less can't attack players until the end of your opponent's turn?",
                "自分のトラッシュの名称に「ヌメモン」を含むカード1枚をこのデジモンの進化元の下に置き、相手のターン終了まで登場コスト5以下の相手のデジモン全てがプレイヤーにアタックできないようにする？",
                "將我方廢卡區中 1 張名稱包含「鼻涕獸」的卡片放置在此數碼寶貝的進化元下面，使對方登場消耗值5以下的數碼寶貝全體在對方回合結束前無法攻擊玩家？",
                "将我方废弃区中 1 张名称中包含“鼻涕兽”的卡牌置于此数码宝贝的进化源最下方，使对方所有登场费用不高于5的数码宝贝直到对方的回合结束为止无法攻击玩家？",
        ),
        PLACE_PICK: PromptRef (
            "Choose a card with [Numemon] in its name in your trash to place as this Digimon's bottom digivolution card",
                "このデジモンの進化元の下に置く、自分のトラッシュの名称に「ヌメモン」を含むカードを1枚選ぶ",
                "選擇要放置在此數碼寶貝進化元下面的我方廢卡區中名稱包含「鼻涕獸」的卡片",
                "选择要置于此数码宝贝进化源最下方的我方废弃区中名称中包含“鼻涕兽”的卡牌",
        ),
    }
    bt15_066("BT15-066") {
        DEDIGIV_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to ＜De-Digivolve 2＞",
                "≪退化2≫する相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝進行《退化2》",
                "选择 1 只对方数码宝贝进行《退化2》",
        ),
    }
    bt15_067("BT15-067") {
        RETURN_PICK: PromptRef (
            "Choose 1 of your opponent's suspended Digimon or Tamers to return to the bottom of the deck",
                "デッキの一番下に戻す、レスト状態の相手のデジモンかテイマーを1体選ぶ",
                "選擇 1 隻休息狀態的對方數碼寶貝或馴獸師放回卡組下面",
                "选择 1 只处于休息状态的对方数码宝贝或驯兽师放回到卡组最下方",
        ),
        PLAY_GATE: PromptRef (
            "Play 1 Digimon card with the [Beast Dragon] or [DigiPolice] trait with 5000 DP or less from your hand without paying the cost?",
                "手札の特徴に[獣竜型]か[デジ対]を持つDP5000以下のデジモンカードを1枚コストを支払わず登場させる？",
                "不需耗費消耗值登場手牌1張擁有「獸龍型」/「數對」特徵且DP值5000以下的數碼寶貝卡？",
                "不支付费用登场手牌1张拥有“兽龙型”/“数码部队”特征且DP不高于5000的数码宝贝卡牌？",
        ),
    }
    bt15_068("BT15-068") {
        GRANT_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to gain \"[On Deletion] Lose 1 memory.\" until the end of your opponent's turn",
                "相手のターン終了まで、「【消滅時】メモリー-1。」の効果を与える相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝，在對方回合結束前造成「【消滅時】記憶體-1。」的效果",
                "选择 1 只对方数码宝贝，直到对方的回合结束为止给与“【消灭时】内存值-1。”效果",
        ),
    }
    bt15_070("BT15-070") {
        ADD_PICK: PromptRef (
            "Choose 1 revealed card with [Myotismon] in its text to add to your hand",
                "オープンしたカードから、「ヴァンデモン」の記述があるカードを1枚手札に加える",
                "從翻開的卡片中選擇 1 張有記載「吸血魔獸」的卡片加入手牌",
                "从翻开的卡牌中选择 1 张记述有“吸血魔兽”的卡牌加入手牌",
        ),
        TRASH_PICK: PromptRef (
            "Choose 1 card in your hand to trash",
                "破棄する手札のカードを1枚選ぶ",
                "選擇要廢除的 1 張手牌",
                "选择要丢弃的 1 张手牌",
        ),
    }
    bt15_071("BT15-071") {
        COST_GATE: PromptRef (
            "Trash 1 card from your hand to delete 1 of your opponent's Digimon with 3000 DP or less (and ＜Draw 1＞ if a Tamer card with the [SoC] trait is in this Digimon's digivolution cards)?",
                "自分の手札を1枚破棄し、DP3000以下の相手のデジモンを1体消滅させる？（このデジモンの進化元に特徴に「SoC」を持つテイマーカードがあれば≪1ドロー≫）",
                "廢除我方 1 張手牌，消滅對方 1 隻DP值3000以下的數碼寶貝？（若此數碼寶貝進化元中有擁有「SoC」特徵的馴獸師卡則《1抽》）",
                "丢弃我方 1 张手牌，消灭对方 1 只DP不高于3000的数码宝贝？（若此数码宝贝进化源中存在拥有“SoC”特征的驯兽师卡牌则《抽1张卡》）",
        ),
        COST_TRASH: PromptRef (
            "Choose 1 card in your hand to trash (to delete an opponent's Digimon with 3000 DP or less)",
                "破棄する自分の手札を1枚選ぶ（DP3000以下の相手のデジモンを1体消滅させる）",
                "選擇我方 1 張手牌廢除（消滅對方 1 隻DP值3000以下的數碼寶貝）",
                "选择我方 1 张手牌丢弃（消灭对方 1 只DP不高于3000的数码宝贝）",
        ),
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with 3000 DP or less to delete",
                "消滅させるDP3000以下の相手のデジモンを1体選ぶ",
                "選擇要消滅的對方 1 隻DP值3000以下的數碼寶貝",
                "选择要消灭的对方 1 只DP不高于3000的数码宝贝",
        ),
    }
    bt15_072("BT15-072") {
        PREVENT_GATE: PromptRef (
            "Delete this Digimon to prevent 1 of your [Apocalymon] or Digimon with the [Dark Masters] trait from leaving the battle area?",
                "このデジモンを消滅させて、自分の「アポカリモン」か特徴に「ダークマスターズ」を持つ自分のデジモン1体がバトルエリアを離れるのを防ぐ？",
                "消滅此數碼寶貝，使我方的「啟示錄獸」或擁有「黑暗四天王」特徵的我方數碼寶貝其中1隻不離開戰鬥區？",
                "消灭此数码宝贝，使我方的“启示录兽”或拥有“黑暗四天王”特征的我方数码宝贝其中1只不离开战斗区？",
        ),
    }
    bt15_074("BT15-074") {
        OPP_TRASH: PromptRef (
            "You may trash 1 Digimon card in your hand (decline → opponent gains 1 memory)",
                "自分の手札のデジモンカードを1枚破棄してよい（しない場合、相手はメモリー+1）",
                "可以廢除我方手牌中 1 張數碼寶貝卡（若不廢除，對方的記憶體+1）",
                "可以丢弃我方手牌中 1 张数码宝贝卡牌（若没有丢弃，则对方内存值+1）",
        ),
    }
    bt15_075("BT15-075") {
        COST_GATE: PromptRef (
            "Trash 1 card from your hand so this Digimon gets +2000 DP for the turn?",
                "手札を1枚破棄し、このデジモンをこのターンDP+2000する？",
                "廢除我方 1 張手牌，使此數碼寶貝這個回合 DP值+2000？",
                "丢弃 1 张手牌，使此数码宝贝本回合 DP+2000？",
        ),
        COST_TRASH: PromptRef (
            "Choose 1 card in your hand to trash (this Digimon gets +2000 DP for the turn)",
                "破棄する手札を1枚選ぶ（このデジモンはこのターンDP+2000）",
                "選擇我方 1 張手牌廢除（此數碼寶貝這個回合 DP值+2000）",
                "选择 1 张手牌丢弃（此数码宝贝本回合 DP+2000）",
        ),
    }
    bt15_076("BT15-076") {
        PLAY_GATE: PromptRef (
            "Play 1 purple level 3 Digimon or 1 purple Tamer from your trash without paying the cost?",
                "トラッシュから紫のLv.3デジモンか紫のテイマーを1枚、コストを支払わず登場させる？",
                "從廢卡區不需耗費消耗值登場 1 張紫色 Lv.3 數碼寶貝或 1 張紫色馴獸師？",
                "从废弃区不支付费用登场 1 张紫色 Lv.3 数码宝贝或 1 张紫色驯兽师？",
        ),
    }
    bt15_078("BT15-078") {
        OPP_PLAY_PICK: PromptRef (
            "Choose 1 level 4 or lower Digimon card in your trash to play suspended without paying the cost (its [On Play] effects do not activate)",
                "自分のトラッシュからコストを支払わずにレスト状態で登場させるLv.4以下のデジモンカードを1枚選ぶ（【登場時】効果は発揮しない）",
                "從我方廢卡區選擇 1 張 Lv.4以下的數碼寶貝卡，不需耗費消耗值以休息狀態登場（不會發揮【登場時】效果）",
                "从我方废弃区选择 1 张等级不高于Lv.4的数码宝贝卡牌，不支付费用以休息状态登场（不发动【登场时】效果）",
        ),
        SWITCH_GATE: PromptRef (
            "Switch the target of attack to that just-played Digimon?",
                "アタックの対象を、登場したそのデジモンに変更する？",
                "將攻擊對象變為剛登場的那隻數碼寶貝？",
                "将攻击对象变更为刚登场的那只数码宝贝？",
        ),
    }
    bt15_079("BT15-079") {
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's unsuspended Digimon to delete",
                "消滅させるアクティブな相手のデジモンを1体選ぶ",
                "選擇要消滅的 1 隻活動狀態的對方數碼寶貝",
                "选择要消灭的 1 只活跃状态的对方数码宝贝",
        ),
    }
    bt15_080("BT15-080") {
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's level 5 or lower Digimon to delete",
                "消滅させるLv.5以下の相手のデジモンを1体選ぶ",
                "選擇要消滅的 1 隻Lv.5以下的對方數碼寶貝",
                "选择要消灭的 1 只等级不高于Lv.5的对方数码宝贝",
        ),
    }
    bt15_081("BT15-081") {
        DIGIVOLVE_GATE: PromptRef (
            "Digivolve 1 of your [Leviamon], or a Digimon with [X Antibody] in its digivolution cards, into this Leviamon (X Antibody) card in your trash without paying the cost?",
                "トラッシュから、自分の「リヴァイアモン」/進化元に「X抗体」がある自分のデジモンを「リヴァイアモンX抗体」へコストを支払わず進化させる？",
                "讓我方的「利維坦獸」或進化元中有「X抗體」的我方 1 隻數碼寶貝，不需耗費消耗值進化成我方廢卡區的此「利維坦獸X抗體」卡片？",
                "将我方的“利维亚兽”或进化源中存在“X抗体”的我方 1 只数码宝贝，不支付费用进化成我方废弃区的此“利维亚兽X抗体”卡牌？",
        ),
        DIGIVOLVE_SOURCE: PromptRef (
            "Choose 1 of your [Leviamon], or a Digimon with [X Antibody] in its digivolution cards, to digivolve into Leviamon (X Antibody)",
                "「リヴァイアモンX抗体」へ進化させる、自分の「リヴァイアモン」/進化元に「X抗体」がある自分のデジモンを1体選ぶ",
                "選擇要進化成「利維坦獸X抗體」的我方「利維坦獸」或進化元中有「X抗體」的我方 1 隻數碼寶貝",
                "选择要进化成“利维亚兽X抗体”的我方“利维亚兽”或进化源中存在“X抗体”的我方 1 只数码宝贝",
        ),
        DELETE_TAMER: PromptRef (
            "Choose 1 of your opponent's Tamers to delete",
                "消滅させる相手のテイマーを1体選ぶ",
                "選擇要消滅的 1 隻對方馴獸師",
                "选择要消灭的 1 张对方驯兽师",
        ),
        DELETE_LV3: PromptRef (
            "Choose 1 of your opponent's level 3 Digimon to delete",
                "消滅させるLv.3の相手のデジモンを1体選ぶ",
                "選擇要消滅的 1 隻 Lv.3對方數碼寶貝",
                "选择要消灭的 1 只 Lv.3对方数码宝贝",
        ),
        DELETE_LV5: PromptRef (
            "Choose 1 of your opponent's level 5 Digimon to delete",
                "消滅させるLv.5の相手のデジモンを1体選ぶ",
                "選擇要消滅的 1 隻 Lv.5對方數碼寶貝",
                "选择要消灭的 1 只 Lv.5对方数码宝贝",
        ),
        DELETE_LV7: PromptRef (
            "Choose 1 of your opponent's level 7 Digimon to delete",
                "消滅させるLv.7の相手のデジモンを1体選ぶ",
                "選擇要消滅的 1 隻 Lv.7對方數碼寶貝",
                "选择要消灭的 1 只 Lv.7对方数码宝贝",
        ),
    }
