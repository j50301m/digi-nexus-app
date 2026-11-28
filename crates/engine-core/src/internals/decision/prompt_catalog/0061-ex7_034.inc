    ex7_034("EX7-034") {
        SUSPEND_GATE: PromptRef (
            "Suspend 1 Digimon? If this effect suspends your Digimon, this Digimon is unaffected by opponent Digimon effects until the end of their turn.",
                "デジモン1体をレストさせる？この効果で自分のデジモンがレストしたなら、相手のターン終了まで、このデジモンは相手のデジモンの効果を受けない。",
                "使1隻數碼寶貝休息？若我方數碼寶貝因此效果休息，在對方回合結束前，此數碼寶貝不受對方數碼寶貝的效果影響。",
                "将1只数码宝贝转换为休息状态？若通过此效果将我方的数码宝贝转换为休息状态，则直到对方的回合结束为止，此数码宝贝不受到对方数码宝贝的效果影响。",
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
                "將此數碼寶貝置為活動狀態？",
                "将此数码宝贝转换为活跃状态？",
        ),
    }
    ex7_035("EX7-035") {
        SUSPEND_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to suspend and lock from unsuspending until their turn ends",
                "レストさせ、相手のターン終了までアクティブにならない相手のデジモン1体を選ぶ",
                "選擇 1 隻對方數碼寶貝休息，並使其直到對方回合結束無法為活動狀態",
                "选择 1 只对方数码宝贝转换为休息状态，并使其直到对方的回合结束无法转换为活跃状态",
        ),
    }
    ex7_036("EX7-036") {
        SUSPEND_PICK: PromptRef (
            "Choose 1 Digimon to suspend (yours or your opponent's)",
                "レストさせるデジモンを1体選ぶ（自分または相手）",
                "選擇要使其休息的 1 隻數碼寶貝（你或對方的）",
                "选择要转换为休息状态的 1 只数码宝贝（你或对方的）",
        ),
        RETURN_PICK: PromptRef (
            "Choose 1 of your opponent's suspended Digimon to return to the bottom of the deck",
                "デッキの下に戻す相手のレスト状態のデジモンを1体選ぶ",
                "選擇要放回卡組下面的1隻對方休息狀態的數碼寶貝",
                "选择要放回到其卡组最下方的1只对方休息状态的数码宝贝",
        ),
    }
    ex7_037("EX7-037") {
        PLAY_PICK: PromptRef (
            "Choose 1 Digimon card with the [NSp] trait and a play cost of 7 or less from your hand to play without paying the cost",
                "自分の手札から、コストを支払わずに登場させる、特徴に「NSp」を持つ登場コスト7以下のデジモンカード1枚を選ぶ",
                "選擇我方手牌中要不需耗費消耗值登場的1張擁有「NSp」特徵、登場消耗值7以下的數碼寶貝卡片",
                "选择我方手牌中要不支付费用登场的1张拥有“NSp”特征且登场费用不高于7的数码宝贝卡牌",
        ),
        PLAY_DNA_GATE: PromptRef (
            "DNA digivolving: play up to 2 Digimon cards with the [NSp] trait, different colors and a play cost of 7 or less from your hand without paying the cost?",
                "ジョグレス進化：自分の手札から、特徴に「NSp」を持つ色の異なる登場コスト7以下のデジモンカード2枚までをコストを支払わずに登場させる？",
                "合體進化：從我方手牌不需耗費消耗值登場至多2張擁有「NSp」特徵、顏色不同、登場消耗值7以下的數碼寶貝卡片？",
                "合步进化：从我方手牌不支付费用登场最多2张拥有“NSp”特征且登场费用不高于7的颜色不同的数码宝贝卡牌？",
        ),
        PLAY_DNA_PICK1: PromptRef (
            "Choose the 1st Digimon card with the [NSp] trait and a play cost of 7 or less from your hand to play without paying the cost",
                "自分の手札から、コストを支払わずに登場させる1枚目の、特徴に「NSp」を持つ登場コスト7以下のデジモンカードを選ぶ",
                "選擇我方手牌中要不需耗費消耗值登場的第1張擁有「NSp」特徵、登場消耗值7以下的數碼寶貝卡片",
                "选择我方手牌中要不支付费用登场的第1张拥有“NSp”特征且登场费用不高于7的数码宝贝卡牌",
        ),
        PLAY_DNA_PICK2: PromptRef (
            "Choose a 2nd Digimon card with the [NSp] trait, a different color and a play cost of 7 or less from your hand to play without paying the cost (or decline)",
                "自分の手札から、コストを支払わずに登場させる2枚目の、1枚目と色が異なり、特徴に「NSp」を持つ登場コスト7以下のデジモンカードを選ぶ（またはしない）",
                "選擇我方手牌中要不需耗費消耗值登場的第2張擁有「NSp」特徵、與第1張顏色不同、登場消耗值7以下的數碼寶貝卡片（或不選）",
                "选择我方手牌中要不支付费用登场的第2张拥有“NSp”特征、与第1张颜色不同且登场费用不高于7的数码宝贝卡牌（或不选）",
        ),
        DEBUFF_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to get -7000 DP for each of your Digimon this turn",
                "ターン終了まで、自分のデジモン1体ごとにDP-7000する相手のデジモン1体を選ぶ",
                "選擇對方1隻數碼寶貝，這個回合我方每有1隻數碼寶貝，使其DP值-7000",
                "选择对方1只数码宝贝，本回合我方每存在1只数码宝贝，使其DP-7000",
        ),
    }
    ex7_039("EX7-039") {
        PAY_GATE: PromptRef (
            "Trash 1 card with the [Rock Dragon] or [Earth Dragon] trait from your hand to ＜Draw 1＞ and gain 1 memory?",
                "手札から特徴「岩竜型」/「地竜型」のカード1枚を破棄して、≪1ドロー≫しメモリー+1？",
                "從我方手牌中，廢除1張擁有「岩龍型」/「地龍型」特徵的卡片，並《1抽》、記憶體+1？",
                "从我方的手牌中，丢弃1张拥有“岩龙型”/“地龙型”特征的卡牌，并《抽1张卡》，且内存值+1？",
        ),
        PAY_PICK: PromptRef (
            "Choose 1 card with the [Rock Dragon] or [Earth Dragon] trait in your hand to trash",
                "破棄する手札の特徴「岩竜型」/「地竜型」のカードを1枚選ぶ",
                "從我方手牌中，選擇要廢除的1張擁有「岩龍型」/「地龍型」特徵的卡片",
                "从我方的手牌中，选择要丢弃的1张拥有“岩龙型”/“地龙型”特征的卡牌",
        ),
    }
    ex7_040("EX7-040") {
        TRASH_GATE: PromptRef (
            "Trash 1 card with the [Three Musketeers] trait from your hand to ＜Draw 2＞?",
                "自分の手札から特徴に「三銃士」を持つカード1枚を破棄して、≪2ドロー≫する？",
                "從我方手牌廢除1張擁有「三槍手」特徵的卡片，並《2抽》？",
                "从我方手牌丢弃1张拥有“三枪手”特征的卡牌，并《抽2张卡》？",
        ),
        TRASH_PICK: PromptRef (
            "Choose 1 card with the [Three Musketeers] trait from your hand to trash",
                "自分の手札から、破棄する特徴に「三銃士」を持つカード1枚を選ぶ",
                "選擇我方手牌中要廢除的1張擁有「三槍手」特徵的卡片",
                "选择我方手牌中要丢弃的1张拥有“三枪手”特征的卡牌",
        ),
    }
    ex7_042("EX7-042") {
        TRASH_GATE: PromptRef (
            "Trash 1 card with the [Rock Dragon] or [Earth Dragon] trait from your hand to ＜Draw 2＞?",
                "手札から特徴「岩竜型」/「地竜型」のカード1枚を破棄して、≪2ドロー≫する？",
                "從我方手牌中，廢除1張擁有「岩龍型」/「地龍型」特徵的卡片，並《2抽》？",
                "从我方的手牌中，丢弃1张拥有“岩龙型”/“地龙型”特征的卡牌，并《抽2张卡》？",
        ),
        TRASH_PICK: PromptRef (
            "Choose 1 card with the [Rock Dragon] or [Earth Dragon] trait in your hand to trash",
                "破棄する手札の特徴「岩竜型」/「地竜型」のカードを1枚選ぶ",
                "從我方手牌中，選擇要廢除的1張擁有「岩龍型」/「地龍型」特徵的卡片",
                "从我方的手牌中，选择要丢弃的1张拥有“岩龙型”/“地龙型”特征的卡牌",
        ),
        PLAY_HINA_GATE: PromptRef (
            "If you have 1 or fewer Tamers, play 1 [Hina Kurihara] from your hand without paying the cost?",
                "自分のテイマーが1体以下なら、自分の手札から「栗原ヒナ」1枚をコストを支払わずに登場させる？",
                "若我方馴獸師在1隻以下，從我方手牌中，不需耗費消耗值登場1張「栗原陽菜」？",
                "若我方场上存在的驯兽师不多于1张，从我方的手牌中，不支付费用登场1张“栗原阳菜”？",
        ),
    }
    ex7_043("EX7-043") {
        RETURN_GATE: PromptRef (
            "Return 3 [Three Musketeers] trait cards from your hand or trash to the top of the deck to ＜De-Digivolve 1＞ 1 opponent Digimon?",
                "手札やトラッシュから特徴に「三銃士」を持つカード3枚をデッキの上に戻して、相手のデジモン1体を≪退化1≫する？",
                "從我方手牌或廢卡區將3張擁有「三槍手」特徵的卡片放回卡組上面，對 1 隻對方數碼寶貝進行《退化1》？",
                "从我方手牌或废弃区将3张拥有“三枪手”特征的卡牌放回到卡组最上方，对 1 只对方数码宝贝进行《退化1》？",
        ),
        RETURN_PICK: PromptRef (
            "Choose 3 [Three Musketeers] trait cards in your hand or trash to return to the top of the deck (cost)",
                "デッキの上に戻す、手札やトラッシュの特徴に「三銃士」を持つカードを3枚選ぶ（コスト）",
                "選擇要放回卡組上面的3張我方手牌或廢卡區中擁有「三槍手」特徵的卡片（代價）",
                "选择要放回到卡组最上方的3张我方手牌或废弃区中拥有“三枪手”特征的卡牌（代价）",
        ),
        DEDIGIVOLVE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to ＜De-Digivolve 1＞",
                "≪退化1≫する相手のデジモンを1体選ぶ",
                "選擇要進行《退化1》的 1 隻對方數碼寶貝",
                "选择要进行《退化1》的 1 只对方数码宝贝",
        ),
    }
    ex7_044("EX7-044") {
        PLACE_PICK: PromptRef (
            "Choose 1 revealed Option card with the Three Musketeers trait to place as this Digimon's bottom digivolution card",
                "このデジモンの進化元の下に置く、オープンした特徴に「三銃士」を持つオプションカード1枚を選ぶ",
                "選擇 1 張翻開的擁有「三槍手」特徵的行動卡，放置在此數碼寶貝的進化元下面",
                "选择1张翻开的拥有“三枪手”特征的选项卡牌，置于此数码宝贝的进化源最下方",
        ),
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's play cost 3 or lower Digimon or Tamers to delete",
                "消滅させる、登場コスト3以下の相手のデジモンかテイマーを1体選ぶ",
                "選擇要消滅的對方 1 隻登場消耗值 3 以下的數碼寶貝或馴獸師",
                "选择要消灭的对方1只登场费用不高于3的数码宝贝或驯兽师",
        ),
    }
    ex7_045("EX7-045") {
        DEDIGIV_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to ＜De-Digivolve 1＞",
                "≪退化1≫する相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝進行《退化1》",
                "选择 1 只对方数码宝贝进行《退化1》",
        ),
    }
    ex7_046("EX7-046") {
        DEDIGIV_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to ＜De-Digivolve 1＞",
                "≪退化1≫する相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝進行《退化1》",
                "选择 1 只对方数码宝贝进行《退化1》",
        ),
        REDIRECT_GATE: PromptRef (
            "Change the attack target to this Digimon?",
                "アタック対象をこのデジモンに変更する？",
                "將攻擊對象變更為此數碼寶貝？",
                "将攻击目标变更为此数码宝贝？",
        ),
    }
    ex7_047("EX7-047") {
        PLAY_PICK: PromptRef (
            "Choose the revealed Digimon cards with the NSp trait to play without paying the costs (up to 7 total play cost)",
                "コストを支払わず登場させる、オープンした特徴に「NSp」を持つデジモンカードを選ぶ（登場コスト合計7まで）",
                "選擇翻開的擁有「NSp」特徵的數碼寶貝卡，不需耗費消耗值登場（登場消耗值合計 7 以內）",
                "选择翻开的拥有“NSp”特征的数码宝贝卡牌，不支付费用登场（登场费用合计最多为7）",
        ),
        DNA_GATE: PromptRef (
            "Have 2 of your Digimon DNA digivolve into a Digimon card with the NSp trait in your hand?",
                "自分のデジモン2体を、自分の手札の特徴に「NSp」を持つデジモンカードにジョグレス進化させる？",
                "使用我方 2 隻數碼寶貝合體進化成我方手牌中擁有「NSp」特徵的數碼寶貝卡？",
                "将我方2只数码宝贝合步进化成我方手牌中拥有“NSp”特征的数码宝贝卡牌？",
        ),
        DNA_SET_PROMPT: PromptRef (
            "Choose 1 Digimon card with the NSp trait in your hand to DNA digivolve into and 2 of your Digimon as its sources",
                "ジョグレス進化先となる自分の手札の特徴に「NSp」を持つデジモンカード1枚と、素材にする自分のデジモン2体を選ぶ",
                "選擇我方手牌中要合體進化成的 1 張擁有「NSp」特徵的數碼寶貝卡，以及作為素材的我方 2 隻數碼寶貝",
                "选择我方手牌中要合步进化成的1张拥有“NSp”特征的数码宝贝卡牌，以及作为素材的我方2只数码宝贝",
        ),
    }
    ex7_048("EX7-048") {
        USE_OPT_PICK: PromptRef (
            "Choose 1 revealed Option card with the [Three Musketeers] trait to use without paying the cost",
                "コストを支払わず使用する、オープンした[三銃士]特徴のオプションカードを1枚選ぶ",
                "從翻開的卡片中，選擇要不需耗費消耗值使用的1張擁有「三槍手」特徵的行動卡",
                "从翻开的卡牌中，选择要不支付费用使用的1张拥有“三枪手”特征的选项卡牌",
        ),
        PREVENT_GATE: PromptRef (
            "Trash 1 Option card from this Digimon's digivolution cards to prevent all your Digimon with the [Three Musketeers] trait that would leave the battle area other than by your effects from leaving?",
                "このデジモンの進化元からオプションカード1枚を破棄することで、自分の効果以外でバトルエリアを離れる特徴に「三銃士」を持つ自分のデジモン全てを離れなくする？",
                "從此數碼寶貝的進化元中，廢除1張行動卡，使所有因我方效果以外的原因即將離開戰鬥區、擁有「三槍手」特徵的我方數碼寶貝不會離開？",
                "丢弃此数码宝贝进化源中的1张选项卡牌，使所有因我方效果以外的方式将要离开战斗区、拥有“三枪手”特征的我方数码宝贝不会离开？",
        ),
        TRASH_COST_PICK: PromptRef (
            "Choose the Option card to trash from this Digimon's digivolution cards (cost)",
                "破棄する、このデジモンの進化元のオプションカードを1枚選ぶ（コスト）",
                "選擇要廢除的、此數碼寶貝進化元中的行動卡 1 張（費用）",
                "选择要丢弃的、此数码宝贝进化源中的选项卡牌 1 张（费用）",
        ),
    }
    ex7_049("EX7-049") {
        DEDIGIV_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to ＜De-Digivolve 4＞",
                "≪退化4≫する相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝進行《退化4》",
                "选择 1 只对方数码宝贝进行《退化4》",
        ),
        LEAVE_PLAY_GATE: PromptRef (
            "Play 1 Digimon card with the [Rock Dragon] or [Earth Dragon] trait from your trash without paying the cost?",
                "自分のトラッシュから、特徴に「岩竜型」か「地竜型」を持つデジモンカード1枚をコストを支払わずに登場させる？",
                "從我方廢卡區不需耗費消耗值登場1張擁有「岩龍型」或「地龍型」特徵的數碼寶貝卡片？",
                "从我方废弃区不支付费用登场1张拥有“岩龙型”或“地龙型”特征的数码宝贝卡牌？",
        ),
    }
    ex7_051("EX7-051") {
        PLACE_GATE: PromptRef (
            "Place 1 Option card with the [Three Musketeers] trait from your hand or trash as 1 of your Digimon's bottom digivolution card to ＜Draw 1＞?",
                "自分の手札/トラッシュから、特徴に「三銃士」を持つオプションカード1枚を自分のデジモン1体の進化元の下に置くことで、≪1ドロー≫する？",
                "從我方手牌/廢卡區中，將1張擁有「三槍手」特徵的行動卡放置在我方1隻數碼寶貝的進化元最下面，並《1抽》？",
                "从我方的手牌/废弃区中，将1张拥有“三枪手”特征的选项卡牌置于我方1只数码宝贝的进化源最下方，并《抽1张卡》？",
        ),
        HOST_PICK: PromptRef (
            "Choose 1 of your Digimon to place the Option card with the [Three Musketeers] trait as its bottom digivolution card",
                "特徴に「三銃士」を持つオプションカードを進化元の下に置く自分のデジモンを1体選ぶ",
                "選擇我方1隻數碼寶貝，將擁有「三槍手」特徵的行動卡放置在其進化元最下面",
                "选择我方1只数码宝贝，将拥有“三枪手”特征的选项卡牌置于其进化源最下方",
        ),
        SOURCE_PICK: PromptRef (
            "Choose 1 Option card with the [Three Musketeers] trait from your hand or trash to place as the bottom digivolution card",
                "進化元の下に置く、自分の手札/トラッシュの特徴に「三銃士」を持つオプションカード1枚を選ぶ",
                "從我方手牌/廢卡區中，選擇要放置在進化元最下面的1張擁有「三槍手」特徵的行動卡",
                "从我方的手牌/废弃区中，选择要置于进化源最下方的1张拥有“三枪手”特征的选项卡牌",
        ),
    }
    ex7_052("EX7-052") {
        GROUP_LILITHMON_TEXT: HeadingRef (
            "card with [Lilithmon] in its text",
                "「リリスモン」の記述があるカード",
                "有記載「莉莉絲獸」的卡片",
                "记述有“莉莉丝兽”的卡牌",
        ),
        GROUP_PURPLE_TRASH: HeadingRef (
            "purple card", "紫のカード", "紫色卡片", "紫色卡牌",
        ),
        ADD_LILITHMON: PromptRef (
            "Add 1 revealed card with [Lilithmon] in its text to your hand",
                "オープンしたカードから「リリスモン」の記述があるカード1枚を手札に加える",
                "從翻開的卡片中，將 1 張有記載「莉莉絲獸」的卡片加入手牌",
                "从翻开的卡牌中，将1张记述有“莉莉丝兽”的卡牌加入手牌",
        ),
        TRASH_PURPLE: PromptRef (
            "Trash 1 revealed purple card",
                "オープンした紫のカード1枚を破棄する",
                "廢除 1 張翻開的紫色卡片",
                "丢弃 1 张翻开的紫色卡牌",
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
    ex7_053("EX7-053") {
        TRASH_PICK: PromptRef (
            "Trash 1 card from your hand",
                "自分の手札を1枚破棄する",
                "廢除我方 1 張手牌",
                "丢弃我方1张手牌",
        ),
        RETURN_PICK: PromptRef (
            "Choose 1 Digimon card with the Evil, Dark Dragon or Evil Dragon trait in your trash to return to your hand, or skip",
                "手札に戻す、自分のトラッシュの特徴に「小悪魔型」/「魔竜型」/「邪竜型」を持つデジモンカード1枚を選ぶ（戻さないこともできる）",
                "選擇我方廢卡區中要放回手牌的 1 張擁有「小惡魔型」/「魔龍型」/「邪龍型」特徵的數碼寶貝卡，或略過",
                "选择我方废弃区中要放回到手牌的1张拥有“小恶魔型”/“魔龙型”/“邪龙型”特征的数码宝贝卡牌，或跳过",
        ),
    }
    ex7_054("EX7-054") {
        GRANT_GATE: PromptRef (
            "Trash 1 card in your hand so 1 of your Digimon gains ＜Blocker＞ and ＜Retaliation＞ until the end of your opponent's turn?",
                "手札を1枚破棄することで、相手のターン終了まで自分のデジモン1体に≪ブロッカー≫と≪道連れ≫を与える？",
                "廢除 1 張手牌，使我方 1 隻數碼寶貝直到對方回合結束獲得《格擋》《同行》？",
                "丢弃 1 张手牌，使我方 1 只数码宝贝直到对方的回合结束获得《阻挡者》《同归于尽》？",
        ),
        TRASH_COST_PICK: PromptRef (
            "Trash 1 card in your hand to grant 1 of your Digimon ＜Blocker＞ and ＜Retaliation＞ until the end of your opponent's turn",
                "相手のターン終了まで自分のデジモン1体に≪ブロッカー≫と≪道連れ≫を与えるため、自分の手札を1枚破棄する",
                "廢除我方手牌1張，使我方1隻數碼寶貝在對方回合結束前獲得《格擋》和《同行》",
                "丢弃我方的1张手牌，使我方1只数码宝贝直到对方的回合结束为止获得《阻挡者》和《同归于尽》效果",
        ),
        GRANT_TARGET_PICK: PromptRef (
            "Choose 1 of your Digimon to gain ＜Blocker＞ + ＜Retaliation＞ until the end of your opponent's turn",
                "相手のターン終了まで≪ブロッカー≫と≪道連れ≫を得る自分のデジモンを1体選ぶ",
                "選擇 1 隻我方數碼寶貝獲得《格擋》《同行》（直到對方回合結束）",
                "选择 1 只我方数码宝贝获得《阻挡者》《同归于尽》（直到对方的回合结束）",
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
    ex7_055("EX7-055") {
        PLAY_YUUKI_GATE: PromptRef (
            "Play 1 [Yuuki] from your hand without paying the cost?",
                "自分の手札の「ユウキ」1枚をコストを支払わずに登場させる？",
                "從我方手牌不需耗費消耗值登場1張「優希」？",
                "从我方手牌不支付费用登场1张“优希”？",
        ),
    }
    ex7_056("EX7-056") {
        TRASH_PICK: PromptRef (
            "Trash 1 card from your hand",
                "自分の手札を1枚破棄する",
                "廢除我方 1 張手牌",
                "丢弃我方1张手牌",
        ),
        DELETE_LV3: PromptRef (
            "Choose 1 of your opponent's level 3 Digimon to delete",
                "消滅させる相手のLv.3のデジモンを1体選ぶ",
                "選擇要消滅的對方 1 隻 Lv.3數碼寶貝",
                "选择要消灭的对方1只Lv.3数码宝贝",
        ),
        DELETE_LV4: PromptRef (
            "Choose 1 of your opponent's level 4 Digimon to delete",
                "消滅させる相手のLv.4のデジモンを1体選ぶ",
                "選擇要消滅的對方 1 隻 Lv.4數碼寶貝",
                "选择要消灭的对方1只Lv.4数码宝贝",
        ),
    }
    ex7_057("EX7-057") {
        TRASH_TWO_PICK: PromptRef (
            "Trash 2 cards from your hand",
                "手札を2枚破棄する",
                "廢除 2 張你的手牌",
                "丢弃 2 张你的手牌",
        ),
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with 7000 DP or less to delete",
                "消滅させるDP7000以下の相手のデジモンを1体選ぶ",
                "選擇要消滅的1隻DP值7000以下的對方數碼寶貝",
                "选择要消灭的1只DP不高于7000的对方数码宝贝",
        ),
    }
    ex7_058("EX7-058") {
        GRANT_TARGET_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to gain \"[End of Attack] Delete this Digimon\" (until their turn ends)",
                "「【アタック終了時】このデジモンを消滅させる」を与える相手のデジモンを1体選ぶ（相手のターン終了まで）",
                "選擇 1 隻對方數碼寶貝獲得「【攻擊結束時】消滅此數碼寶貝」（直到對方回合結束）",
                "选择 1 只对方数码宝贝获得“【攻击结束时】消灭此数码宝贝”（直到对方的回合结束）",
        ),
        TOKEN_GATE: PromptRef (
            "Play 1 [Volée & Zerdrücken] Token without paying the cost?",
                "「ヴォーレ＆ツェードルゥケン」トークンを1体コストを支払わず登場させる？",
                "不需耗費消耗值登場 1 隻「Volée＆Zerdrücken」指示物？",
                "不支付费用登场 1 只“突袭＆粉碎”替代卡？",
        ),
        PLAY_LE4_GATE: PromptRef (
            "Play 1 level 4 or lower purple Digimon card from your trash without paying the cost?",
                "自分のトラッシュから紫のLv.4以下のデジモンカード1枚をコストを支払わずに登場させる？",
                "從我方廢卡區不需耗費消耗值登場1張Lv.4以下的紫色數碼寶貝卡片？",
                "从我方废弃区不支付费用登场1张等级不高于Lv.4的紫色数码宝贝卡牌？",
        ),
    }
    ex7_059("EX7-059") {
        USE_OPT_PICK: PromptRef (
            "Choose 1 Option card with the Three Musketeers trait in your hand to use without paying the cost",
                "コストを支払わず使用する、自分の手札の特徴に「三銃士」を持つオプションカード1枚を選ぶ",
                "選擇我方手牌中要不需耗費消耗值使用的 1 張擁有「三槍手」特徵的行動卡",
                "选择我方手牌中要不支付费用使用的1张拥有“三枪手”特征的选项卡牌",
        ),
        RETURN_OPT_PICK: PromptRef (
            "Choose 1 Option card in your trash to return to your hand",
                "手札に戻す、自分のトラッシュのオプションカード1枚を選ぶ",
                "選擇我方廢卡區中要放回手牌的 1 張行動卡",
                "选择我方废弃区中要放回到手牌的1张选项卡牌",
        ),
        ATTACK_TRASH_GATE: PromptRef (
            "Trash 1 Option card from this Digimon's digivolution cards to use 1 Option card with the Three Musketeers trait from your hand without paying the cost?",
                "このデジモンの進化元からオプションカード1枚を破棄して、自分の手札の特徴に「三銃士」を持つオプションカード1枚をコストを支払わず使用する？",
                "廢除此數碼寶貝進化元中 1 張行動卡，以不需耗費消耗值使用我方手牌中 1 張擁有「三槍手」特徵的行動卡？",
                "丢弃此数码宝贝进化源中1张选项卡牌，以不支付费用使用我方手牌中1张拥有“三枪手”特征的选项卡牌？",
        ),
        TRASH_COST_PICK: PromptRef (
            "Choose 1 Option card to trash from this Digimon's digivolution cards as the cost",
                "代償として破棄する、このデジモンの進化元のオプションカード1枚を選ぶ",
                "選擇要作為代價廢除的此數碼寶貝進化元中 1 張行動卡",
                "选择要作为代价丢弃的此数码宝贝进化源中1张选项卡牌",
        ),
    }
    ex7_060("EX7-060") {
        PLAY_TRASH_GATE: PromptRef (
            "Play 1 level 5 or lower Digimon card with the [Dark Dragon] or [Evil Dragon] trait from your trash without paying the cost?",
                "自分のトラッシュから、特徴に「魔竜型」/「邪竜型」を持つLv.5以下のデジモンカード1枚をコストを支払わずに登場させる？",
                "從我方廢卡區中，不需耗費消耗值登場1張擁有「魔龍型」/「邪龍型」特徵的Lv.5以下數碼寶貝卡？",
                "从我方的废弃区中，不支付费用登场1张拥有“魔龙型”/“邪龙型”特征且等级不高于Lv.5的数码宝贝卡牌？",
        ),
    }
    ex7_061("EX7-061") {
        LEAVE_GATE: PromptRef (
            "Delete 1 other Digimon so this Digimon doesn't leave the battle area?",
                "他のデジモン1体を消滅させて、このデジモンが場を離れないようにする？",
                "消滅另 1 隻數碼寶貝，使此數碼寶貝不離開戰鬥區？",
                "消灭另 1 只数码宝贝，使此数码宝贝不离开战斗区？",
        ),
        LEAVE_COST_PICK: PromptRef (
            "Choose 1 other Digimon to delete (so this Digimon doesn't leave)",
                "消滅させる他のデジモンを1体選ぶ（このデジモンが場を離れないため）",
                "選擇要消滅的另 1 隻數碼寶貝（使此數碼寶貝不離場）",
                "选择要消灭的另 1 只数码宝贝（使此数码宝贝不离场）",
        ),
        PLAY_LE4_GATE: PromptRef (
            "Play 1 level 4 or lower purple Digimon card from your trash without paying the cost?",
                "自分のトラッシュから紫のLv.4以下のデジモンカード1枚をコストを支払わずに登場させる？",
                "從我方廢卡區不需耗費消耗值登場1張Lv.4以下的紫色數碼寶貝卡片？",
                "从我方废弃区不支付费用登场1张等级不高于Lv.4的紫色数码宝贝卡牌？",
        ),
    }
    ex7_062("EX7-062") {
        TRASH_TWO_PICK: PromptRef (
            "Trash 2 cards from your hand",
                "自分の手札を2枚破棄する",
                "廢除我方 2 張手牌",
                "丢弃我方2张手牌",
        ),
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with DP no higher than this Digimon's to delete",
                "消滅させる、このデジモンのDP以下の相手のデジモンを1体選ぶ",
                "選擇要消滅的對方 1 隻 DP值低於等於此數碼寶貝的數碼寶貝",
                "选择要消灭的对方1只DP不高于此数码宝贝DP的数码宝贝",
        ),
        EOT_PLAY_GATE: PromptRef (
            "Play 1 card with the Evil, Dark Dragon or Evil Dragon trait (play cost within the reduced maximum) from your trash without paying the cost?",
                "自分のトラッシュから、特徴に「小悪魔型」/「魔竜型」/「邪竜型」を持つカード1枚（登場コストが減少後の上限以下）をコストを支払わず登場させる？",
                "從我方廢卡區不需耗費消耗值登場 1 張擁有「小悪魔型」/「魔龍型」/「邪龍型」特徵的卡片（登場消耗值在減少後的上限內）？",
                "从我方废弃区不支付费用登场1张拥有“小恶魔型”/“魔龙型”/“邪龙型”特征的卡牌（登场费用不高于减少后的上限）？",
        ),
        EOT_PLAY_PICK: PromptRef (
            "Choose 1 card with the Evil, Dark Dragon or Evil Dragon trait in your trash to play without paying the cost",
                "コストを支払わず登場させる、自分のトラッシュの特徴に「小悪魔型」/「魔竜型」/「邪竜型」を持つカード1枚を選ぶ",
                "選擇我方廢卡區中要不需耗費消耗值登場的 1 張擁有「小悪魔型」/「魔龍型」/「邪龍型」特徵的卡片",
                "选择我方废弃区中要不支付费用登场的1张拥有“小恶魔型”/“魔龙型”/“邪龙型”特征的卡牌",
        ),
    }
    ex7_063("EX7-063") {
        PLAY_GATE: PromptRef (
            "Suspend Arisa Kinosaki so you may play 1 level 3 Digimon card with the [Puppet] trait from your hand without paying the cost?",
                "城之崎有紗をレストさせることで、自分の手札から特徴に「パペット型」を持つLv.3のデジモンカード1枚をコストを支払わずに登場できる効果を使う？",
                "使城之崎有紗休息，讓你可以從我方手牌中，不需耗費消耗值登場1張擁有「玩偶型」特徵的Lv.3數碼寶貝卡？",
                "将城之崎有纱转换为休息状态，并可以从我方的手牌中，不支付费用登场1张拥有“玩偶型”特征的Lv.3数码宝贝卡牌？",
        ),
        PLAY_PICK: PromptRef (
            "Choose 1 level 3 Digimon card with the [Puppet] trait in your hand to play without paying the cost",
                "コストを支払わずに登場させる、自分の手札の特徴に「パペット型」を持つLv.3のデジモンカード1枚を選ぶ",
                "從我方手牌中，選擇要不需耗費消耗值登場的1張擁有「玩偶型」特徵的Lv.3數碼寶貝卡",
                "从我方的手牌中，选择要不支付费用登场的1张拥有“玩偶型”特征的Lv.3数码宝贝卡牌",
        ),
    }
    ex7_064("EX7-064") {
        SUSPEND_GATE: PromptRef (
            "Suspend this [Shoto Kazama] to give 1 of your Digimon ＜Piercing＞ and ＜Blocker＞ until the end of your opponent's turn? If that Digimon has the [Vortex Warriors] trait, unsuspend it.",
                "この「風真照人」をレストさせて、相手のターン終了まで自分のデジモン1体に≪貫通≫と≪ブロッカー≫を与える？そのデジモンが特徴に「ヴォルテクスウォリアー」を持つなら、そのデジモンをアクティブにする。",
                "使此「風真照人」休息，使我方1隻數碼寶貝在對方回合結束前獲得《貫通》和《格擋》？若該數碼寶貝擁有「渦旋戰士」特徵，將該數碼寶貝置為活動狀態。",
                "将此“风真照人”转换为休息状态，使我方1只数码宝贝直到对方的回合结束为止获得《贯通》和《阻挡者》效果？若该数码宝贝拥有“旋风战士”特征，则将该数码宝贝转换为活跃状态。",
        ),
        TARGET_PICK: PromptRef (
            "Choose 1 of your Digimon to gain ＜Piercing＞ and ＜Blocker＞ until the end of your opponent's turn",
                "相手のターン終了まで≪貫通≫と≪ブロッカー≫を得る自分のデジモン1体を選ぶ",
                "選擇我方1隻數碼寶貝，在對方回合結束前獲得《貫通》和《格擋》",
                "选择我方1只数码宝贝，直到对方的回合结束为止获得《贯通》和《阻挡者》效果",
        ),
    }
    ex7_065("EX7-065") {
        DIGIVOLVE_GATE: PromptRef (
            "Suspend this Tamer so 1 of your Digimon may digivolve into a Digimon card with the Dark Dragon or Evil Dragon trait in your trash?",
                "このテイマーをレストさせることで、自分のデジモン1体を自分のトラッシュの特徴に「魔竜型」/「邪竜型」を持つデジモンカードに進化させる？",
                "使此馴獸師休息，讓我方 1 隻數碼寶貝進化成我方廢卡區中擁有「魔龍型」/「邪龍型」特徵的數碼寶貝卡？",
                "将此驯兽师转换为休息状态，将我方1只数码宝贝进化成我方废弃区中拥有“魔龙型”/“邪龙型”特征的数码宝贝卡牌？",
        ),
        SOURCE_PICK: PromptRef (
            "Choose 1 of your Digimon to digivolve into a Digimon card with the Dark Dragon or Evil Dragon trait in your trash",
                "自分のトラッシュの特徴に「魔竜型」/「邪竜型」を持つデジモンカードに進化させる自分のデジモン1体を選ぶ",
                "選擇我方 1 隻數碼寶貝，要進化成我方廢卡區中擁有「魔龍型」/「邪龍型」特徵的數碼寶貝卡",
                "选择我方1只数码宝贝，要进化成我方废弃区中拥有“魔龙型”/“邪龙型”特征的数码宝贝卡牌",
        ),
        TARGET_PICK: PromptRef (
            "Choose 1 Digimon card with the Dark Dragon or Evil Dragon trait in your trash to digivolve into",
                "進化先となる、自分のトラッシュの特徴に「魔竜型」/「邪竜型」を持つデジモンカード1枚を選ぶ",
                "選擇我方廢卡區中要進化成的 1 張擁有「魔龍型」/「邪龍型」特徵的數碼寶貝卡",
                "选择我方废弃区中要进化成的1张拥有“魔龙型”/“邪龙型”特征的数码宝贝卡牌",
        ),
    }
    ex7_066("EX7-066") {
        TRASH_DP_PICK: PromptRef (
            "Choose 1 of your Digimon to get +3000 DP until the end of your opponent's turn",
                "相手のターン終了までDP+3000する自分のデジモンを1体選ぶ",
                "選擇1隻我方數碼寶貝，使其在對方回合結束前DP值+3000",
                "选择1只我方数码宝贝，使其直到对方的回合结束为止DP+3000",
        ),
        MAIN_DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with 9000 DP or less to delete, adding 3000 to this limit for each of your Digimon with the [Three Musketeers] trait and different names",
                "消滅させるDP9000以下の相手のデジモンを1体選ぶ（特徴に「三銃士」を持ち、名称の異なる自分のデジモン1体ごとに、このDP上限+3000）",
                "選擇要消滅的1隻DP值9000以下的對方數碼寶貝（我方每有1隻擁有「三槍手」特徵、名稱不同的數碼寶貝，此DP值上限+3000）",
                "选择要消灭的1只DP不高于9000的对方数码宝贝（我方场上每存在1只拥有“三枪手”特征且名称不同的数码宝贝，此DP上限+3000）",
        ),
        SECURITY_DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with 12000 DP or less to delete",
                "消滅させる相手のDP12000以下のデジモンを1体選ぶ",
                "選擇要消滅的1隻DP值12000以下的對方數碼寶貝",
                "选择要消灭的1只DP不高于12000的对方数码宝贝",
        ),
        PLACE_HOST_PICK: PromptRef (
            "Choose 1 of your Digimon with the [Three Musketeers] trait to place this card as its bottom digivolution card",
                "このカードを進化元の下に置く、特徴に「三銃士」を持つ自分のデジモン1体を選ぶ",
                "選擇我方1隻擁有「三槍手」特徵的數碼寶貝，將這張卡片放置在其進化元最下面",
                "选择我方1只拥有“三枪手”特征的数码宝贝，将此卡牌置于其进化源最下方",
        ),
    }
    ex7_069("EX7-069") {
        SUSPEND_GATE: PromptRef (
            "Suspend 1 level 6 or lower Digimon?",
                "Lv.6以下のデジモン1体をレストさせる？",
                "使1隻Lv.6以下的數碼寶貝休息？",
                "将1只等级不高于Lv.6的数码宝贝转换为休息状态？",
        ),
        SUSPEND_PICK: PromptRef (
            "Choose 1 level 6 or lower Digimon to suspend",
                "レストさせるLv.6以下のデジモンを1体選ぶ",
                "選擇要使其休息的1隻Lv.6以下的數碼寶貝",
                "选择要转换为休息状态的1只等级不高于Lv.6的数码宝贝",
        ),
        UNSUSPEND_PICK: PromptRef (
            "Choose 1 of your Digimon to unsuspend",
                "アクティブにする自分のデジモンを1体選ぶ",
                "選擇要置為活動狀態的 1 隻你的數碼寶貝",
                "选择要转换为活跃状态的 1 只你的数码宝贝",
        ),
    }
    ex7_070("EX7-070") {
        DEDIGIVOLVE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to ＜De-Digivolve 1＞",
                "≪退化1≫させる相手のデジモンを1体選ぶ",
                "選擇要施加《退化1》的 1 隻對方數碼寶貝",
                "选择要施加《退化1》的 1 只对方数码宝贝",
        ),
        LOWEST_DELETE: PromptRef (
            "Choose 1 of your opponent's Digimon with the lowest play cost to delete",
                "消滅させる登場コストが最も低い相手のデジモンを1体選ぶ",
                "選擇要消滅的登場消耗值最低的 1 隻對方數碼寶貝",
                "选择要消灭的登场费用最低的 1 只对方数码宝贝",
        ),
        PLACE_HOST: PromptRef (
            "Choose 1 of your Digimon with the [Three Musketeers] trait to place this card under as its bottom digivolution card",
                "このカードを進化元の下に置く、特徴に「三銃士」を持つ自分のデジモン1体を選ぶ",
                "選擇我方1隻擁有「三槍手」特徵的數碼寶貝，將此卡片放置在其進化元最下面",
                "选择我方1只拥有“三枪手”特征的数码宝贝，将此卡牌置于其进化源最下方",
        ),
    }
    ex7_071("EX7-071") {
        DELETE_L3: PromptRef (
            "Choose 1 of your opponent's level 3 Digimon to delete",
                "消滅させるLv.3の相手のデジモンを1体選ぶ",
                "選擇要消滅的 1 隻 Lv.3 對方數碼寶貝",
                "选择要消灭的 1 只 Lv.3 对方数码宝贝",
        ),
        DELETE_L4: PromptRef (
            "Choose 1 of your opponent's level 4 Digimon to delete",
                "消滅させるLv.4の相手のデジモンを1体選ぶ",
                "選擇要消滅的 1 隻 Lv.4 對方數碼寶貝",
                "选择要消灭的 1 只 Lv.4 对方数码宝贝",
        ),
        DELETE_L5: PromptRef (
            "Choose 1 of your opponent's level 5 Digimon to delete",
                "消滅させるLv.5の相手のデジモンを1体選ぶ",
                "選擇要消滅的 1 隻 Lv.5 對方數碼寶貝",
                "选择要消灭的 1 只 Lv.5 对方数码宝贝",
        ),
        PLACE_HOST: PromptRef (
            "Choose 1 of your Digimon with the Three Musketeers trait to place this card under as its bottom digivolution card",
                "このカードを進化元の下に置く、特徴に「三銃士」を持つ自分のデジモン1体を選ぶ",
                "選擇我方 1 隻擁有「三槍手」特徵的數碼寶貝，將這張卡片放置在其進化元下面",
                "选择我方1只拥有“三枪手”特征的数码宝贝，将此卡牌置于其进化源最下方",
        ),
    }
    ex7_072("EX7-072") {
        TRASH_RETURN_GATE: PromptRef (
            "Return this card from your trash to the bottom of the deck to activate its [Main] effect?",
                "トラッシュのこのカードをデッキの下に戻すことで、このカードの【メイン】効果を発揮する？",
                "將我方廢卡區中的這張卡片放回卡組下面，並發揮這張卡片的【主要】效果？",
                "将我方废弃区中的此卡牌放回到卡组最下方，并发动此卡牌的【主要】效果？",
        ),
        GRANT_DELETE_PICK: PromptRef (
            "Choose 1 of your Digimon to delete",
                "消滅させる自分のデジモンを1体選ぶ",
                "選擇要消滅的我方數碼寶貝 1 隻",
                "选择要消灭的我方数码宝贝 1 只",
        ),
        SEC_DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's unsuspended Digimon to delete",
                "消滅させる、アクティブの相手のデジモンを1体選ぶ",
                "選擇要消滅的 1 隻活動狀態的對方數碼寶貝",
                "选择要消灭的 1 只活跃状态的对方数码宝贝",
        ),
    }
    ex7_073("EX7-073") {
        USE_OPT_GATE: PromptRef (
            "Use 1 Option card with [Three Musketeers] in its text from your hand without paying the cost?",
                "手札の「三銃士」の記述があるオプションカード1枚をコストを支払わず使用する？",
                "不需耗費消耗值，使用我方手牌中1張有記載「三槍手」的行動卡？",
                "不支付费用，使用我方手牌中1张记述有“三枪手”的选项卡牌？",
        ),
        USE_OPT_PICK: PromptRef (
            "Choose 1 Option card with [Three Musketeers] in its text to use without paying the cost",
                "コストを支払わず使用する、「三銃士」の記述があるオプションカードを1枚選ぶ",
                "選擇要不需耗費消耗值使用的、有記載「三槍手」的行動卡 1 張",
                "选择要不支付费用使用的、记述有“三枪手”的选项卡牌 1 张",
        ),
        TRASH_TWO_GATE: PromptRef (
            "Trash 2 cards with the [Three Musketeers] trait from this Digimon's digivolution cards to delete 1 of your opponent's Digimon with the highest level and trash their top security card?",
                "このデジモンの進化元から特徴に「三銃士」を持つカードを2枚破棄することで、最もLv.の高い相手のデジモンを1体消滅させ、相手のセキュリティを上から1枚破棄する？",
                "廢除此數碼寶貝進化元中 2張擁有「三槍手」特徵的卡片，消滅 1 隻Lv.最高的對方數碼寶貝，並廢除對方安全區最上面1張卡片？",
                "丢弃此数码宝贝进化源中 2张拥有“三枪手”特征的卡牌，消灭 1 只Lv.数值最高的对方数码宝贝，并丢弃对方安防区最上方1张卡牌？",
        ),
        TRASH_COST_PICK: PromptRef (
            "Choose 2 cards with the [Three Musketeers] trait to trash from this Digimon's digivolution cards (cost)",
                "破棄する、このデジモンの進化元の特徴に「三銃士」を持つカードを2枚選ぶ（コスト）",
                "選擇要廢除的、此數碼寶貝進化元中的擁有「三槍手」特徵的卡片2張（代價）",
                "选择要丢弃的、此数码宝贝进化源中的拥有“三枪手”特征的卡牌2张（代价）",
        ),
        HIGHEST_LEVEL_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with the highest level to delete",
                "消滅させる最もLv.の高い相手のデジモンを1体選ぶ",
                "選擇要消滅的Lv.最高的 1 隻對方數碼寶貝",
                "选择要消灭的Lv.数值最高的 1 只对方数码宝贝",
        ),
    }
    ex7_074("EX7-074") {
        GROUP_LIBERATOR: HeadingRef (
            "card with the [LIBERATOR] trait",
                "特徴に「リベレイター」を持つカード",
                "擁有「界放者」特徵的卡片",
                "拥有“界放者”特征的卡牌",
        ),
        ADD_LIBERATOR: PromptRef (
            "Choose 1 revealed card with the LIBERATOR trait to add to your hand",
                "手札に加える、オープンした特徴に「リベレイター」を持つカード1枚を選ぶ",
                "選擇 1 張翻開的擁有「界放者」特徵的卡片加入手牌",
                "选择1张翻开的拥有“界放者”特征的卡牌加入手牌",
        ),
        DIGIVOLVE_HOST: PromptRef (
            "Choose 1 of your Digimon to digivolve with the digivolution cost reduced by 4",
                "支払う進化コスト-4で進化させる自分のデジモン1体を選ぶ",
                "選擇要耗費進化消耗值-4進化的我方 1 隻數碼寶貝",
                "选择要以需支付的进化费用-4进化的我方1只数码宝贝",
        ),
        DIGIVOLVE_INTO: PromptRef (
            "Choose 1 Digimon card in your hand to digivolve into with the digivolution cost reduced by 4",
                "支払う進化コスト-4で進化先となる、自分の手札のデジモンカード1枚を選ぶ",
                "選擇我方手牌中要耗費進化消耗值-4進化成的 1 張數碼寶貝卡",
                "选择我方手牌中要以需支付的进化费用-4进化成的1张数码宝贝卡牌",
        ),
    }
    ex8_001("EX8-001") {
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with 3000 DP or less to delete",
                "消滅させるDP3000以下の相手のデジモンを1体選ぶ",
                "選擇要消滅的1隻DP值3000以下的對方數碼寶貝",
                "选择要消灭的1只DP不高于3000的对方数码宝贝",
        ),
    }
    ex8_003("EX8-003") {
        DEBUFF_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to get -2000 DP for the turn",
                "このターン、DP-2000する相手のデジモンを1体選ぶ",
                "選擇對方 1 隻數碼寶貝在這個回合 DP值-2000",
                "选择对方1只数码宝贝在本回合DP-2000",
        ),
    }
    ex8_006("EX8-006") {
        DELETE_GATE: PromptRef (
            "Trash 1 card in your hand to delete 1 of your opponent's level 3 Digimon?",
                "自分の手札1枚を破棄して、相手のLv.3のデジモン1体を消滅させる？",
                "廢除我方 1 張手牌，消滅對方 1 隻 Lv.3數碼寶貝？",
                "丢弃我方1张手牌，消灭对方1只Lv.3数码宝贝？",
        ),
        TRASH_HAND_PICK: PromptRef (
            "Choose 1 card in your hand to trash as the cost",
                "代償として破棄する自分の手札のカード1枚を選ぶ",
                "選擇要作為代價廢除的我方 1 張手牌",
                "选择要作为代价丢弃的我方1张手牌",
        ),
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's level 3 Digimon to delete",
                "消滅させるLv.3の相手のデジモンを1体選ぶ",
                "選擇要消滅的 1 隻 Lv.3 對方數碼寶貝",
                "选择要消灭的 1 只 Lv.3 对方数码宝贝",
        ),
    }
    ex8_007("EX8-007") {
        GROUP_TYRANNO_OR_REPTILE_DINO: HeadingRef (
            "card with [Tyrannomon] in its name or the [Reptile] or [Dinosaur] trait",
                "名称に「ティラノモン」を含むか特徴に「爬虫類型」/「恐竜型」を持つカード",
                "名稱包含「巨龍獸」或擁有「爬蟲類型」/「恐龍型」特徵的卡片",
                "名称中包含“巨龙兽”或拥有“爬虫类型”/“恐龙型”特征的卡牌",
        ),
        GROUP_RYUTARO_WILLIAMS: HeadingRef (
            "[Ryutaro Williams]",
                "「リュウタロー・ウィリアムズ」",
                "「龍太郎・威廉士」",
                "“龙太郎·威廉姆斯”",
        ),
        REVEAL_ADD: PromptRef (
            "Add 1 card with [Tyrannomon] in its name or the [Reptile]/[Dinosaur] trait and 1 [Ryutaro Williams] among the revealed cards to your hand",
                "オープンしたカードから、名前に[ティラノモン]を含むか[爬虫類型]/[恐竜型]の特徴を持つカード1枚と[リュウタロー・ウィリアムズ]1枚を手札に加える",
                "從翻開的卡片中，將1張名稱包含「巨龍獸」或擁有「爬蟲類型」/「恐龍型」特徵的卡片和1張「龍太郎・威廉士」加入手牌",
                "从翻开的卡牌中，将1张名称中包含“巨龙兽”或拥有“爬虫类型”/“恐龙型”特征的卡牌和1张“龙太郎·威廉姆斯”加入手牌",
        ),
    }
    ex8_009("EX8-009") {
        GROUP_GROWLMON_OR_GALLANTMON_NAME: HeadingRef (
            "card with [Growlmon] or [Gallantmon] in its name",
                "名称に「グラウモン」/「デュークモン」を含むカード",
                "名稱包含「古拉獸」/「紅蓮騎士獸」的卡片",
                "名称中包含“古拉兽”/“公爵兽”的卡牌",
        ),
        GROUP_X_ANTIBODY: HeadingRef (
            "[X Antibody]", "「X抗体」", "「X抗體」", "“X抗体”",
        ),
        REVEAL_ADD: PromptRef (
            "Add 1 card with [Growlmon] or [Gallantmon] in its name and 1 [X Antibody] card among the revealed cards to your hand",
                "オープンしたカードから、名称に「グラウモン」か「デュークモン」を含むカード1枚と名称が「X抗体」のカード1枚を手札に加える",
                "從翻開的卡片中，選擇 1 張名稱包含「古拉獸」或「紅蓮騎士獸」的卡片與 1 張「X抗體」加入手牌",
                "从翻开的卡牌中，选择1张名称中包含“古拉兽”或“公爵兽”的卡牌与1张“X抗体”加入手牌",
        ),
    }
    ex8_010("EX8-010") {
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with 4000 DP or less to delete",
                "消滅させるDP4000以下の相手のデジモンを1体選ぶ",
                "選擇要消滅的1隻DP值4000以下的對方數碼寶貝",
                "选择要消灭的1只DP不高于4000的对方数码宝贝",
        ),
    }
    ex8_012("EX8-012") {
        GUILMON_PLAY_GATE: PromptRef (
            "Play 1 card with [Guilmon] in its name from your trash without paying the cost?",
                "自分のトラッシュから名称に「ギルモン」を含むカード1枚をコストを支払わず登場させる？",
                "不需耗費消耗值，從我方廢卡區登場 1 張名稱包含「基爾獸」的卡片？",
                "不支付费用，从我方废弃区登场1张名称中包含“基尔兽”的卡牌？",
        ),
    }
    ex8_014("EX8-014") {
        SUSPEND_PICK: PromptRef (
            "Choose 1 Digimon to suspend (either player's)",
                "レストさせるデジモンを1体選ぶ（どちらのプレイヤーでも可）",
                "選擇要使其休息的1隻數碼寶貝（雙方皆可）",
                "选择要转换为休息状态的1只数码宝贝（双方皆可）",
        ),
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with 8000 DP or less to delete",
                "消滅させる相手のDP8000以下のデジモンを1体選ぶ",
                "選擇 1 隻要消滅的對方DP值8000以下的數碼寶貝",
                "选择 1 只要消灭的对方DP不高于8000的数码宝贝",
        ),
    }
    ex8_015("EX8-015") {
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with 10000 DP or less to delete",
                "消滅させるDP10000以下の相手のデジモンを1体選ぶ",
                "選擇要消滅的對方 1 隻 DP值10000以下的數碼寶貝",
                "选择要消灭的对方1只DP不高于10000的数码宝贝",
        ),
    }
    ex8_016("EX8-016") {
        SUSPEND_PICK: PromptRef (
            "Choose 1 Digimon to suspend (either player's)",
                "レストさせるデジモンを1体選ぶ（どちらのプレイヤーでも可）",
                "選擇要使其休息的1隻數碼寶貝（雙方皆可）",
                "选择要转换为休息状态的1只数码宝贝（双方皆可）",
        ),
        DELETE_LOWEST: PromptRef (
            "Choose 1 of your opponent's suspended Digimon with the lowest DP to delete",
                "消滅させる、最もDPの低いレスト状態の相手のデジモンを1体選ぶ",
                "選擇要消滅的1隻DP值最低且處於休息狀態的對方數碼寶貝",
                "选择要消灭的1只DP最低且处于休息状态的对方数码宝贝",
        ),
    }
    ex8_017("EX8-017") {
        BLOCKER_PICK: PromptRef (
            "Choose 1 of your Digimon to gain ＜Blocker＞ until the end of your opponent's turn",
                "相手のターン終了まで≪ブロッカー≫を得る自分のデジモンを1体選ぶ",
                "選擇 1 隻我方數碼寶貝，在對方回合結束前獲得《格擋》",
                "选择 1 只我方数码宝贝，直到对方的回合结束为止获得《阻挡者》",
        ),
    }
    ex8_018("EX8-018") {
        GROUP_DS_TRAIT: HeadingRef (
            "card with the [DS] trait",
                "特徴に「DS」を持つカード",
                "擁有「DS」特徵的卡片",
                "拥有“DS”特征的卡牌",
        ),
        GROUP_SEA_BEAST_OR_PLESIOSAUR: HeadingRef (
            "card with the [Sea Beast] or [Plesiosaur] trait",
                "特徴に「海獣型」/「首長竜型」を持つカード",
                "擁有「海獸型」/「蛇頸龍型」特徵的卡片",
                "拥有“海兽型”/“长颈龙型”特征的卡牌",
        ),
        REVEAL_ADD: PromptRef (
            "Add 1 [DS] trait card and 1 [Sea Beast] or [Plesiosaur] trait card among the revealed cards to your hand",
                "オープンしたカードから、特徴「DS」のカード1枚と特徴「海獣型」または「首長竜型」のカード1枚を手札に加える",
                "從翻開的卡片中，選擇 1 張擁有「DS」特徵的卡片與 1 張擁有「海獸型」或「蛇頸龍型」特徵的卡片加入手牌",
                "从翻开的卡牌中，选择1张拥有“DS”特征的卡牌与1张拥有“海兽型”或“长颈龙型”特征的卡牌加入手牌",
        ),
    }
    ex8_019("EX8-019") {
        SEC_DEBUFF_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to give ＜Security A. -1＞ until the end of their turn",
                "相手のターン終了まで≪Sアタック-1≫を与える相手のデジモンを1体選ぶ",
                "選擇1隻對方數碼寶貝，使其在對方回合結束前獲得《S攻擊-1》",
                "选择1只对方的数码宝贝，使其直到对方的回合结束为止获得《安防攻击-1》效果",
        ),
    }
    ex8_022("EX8-022") {
        TRASH_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon — trash its bottom 2 digivolution cards",
                "進化元の下2枚を破棄する相手のデジモンを1体選ぶ",
                "選擇1隻對方數碼寶貝，廢除其進化元最下面2張卡片",
                "选择1只对方数码宝贝，丢弃其最下方的2张进化源",
        ),
        SEC_DEBUFF_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to give ＜Security A. -1＞ until the end of their turn",
                "相手のターン終了まで≪Sアタック-1≫を与える相手のデジモンを1体選ぶ",
                "選擇1隻對方數碼寶貝，使其在對方回合結束前獲得《S攻擊-1》",
                "选择1只对方的数码宝贝，使其直到对方的回合结束为止获得《安防攻击-1》效果",
        ),
    }
