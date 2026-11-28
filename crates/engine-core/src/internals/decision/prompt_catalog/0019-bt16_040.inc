    bt16_040("BT16-040") {
        DIGIVOLVE_GATE: PromptRef (
            "Digivolve 1 of your Digimon into a level 4 Digimon card with the [Insectoid] or [Free] trait in your trash with the digivolution cost reduced by 1?",
                "自分のデジモン1体を、トラッシュの特徴に[昆虫型]か[フリー]を持つLv.4のデジモンカードに、支払う進化コストを1減らして進化させる？",
                "使我方1隻數碼寶貝進化成廢卡區中擁有「昆蟲型」/「自由種」特徵Lv.4的數碼寶貝卡，需耗費的進化消耗值減少1？",
                "将我方1只数码宝贝进化成废弃区中拥有“昆虫型”/“自由”特征的Lv.4数码宝贝卡牌，需支付的进化费用减少1？",
        ),
        SOURCE_PICK: PromptRef (
            "Choose 1 of your Digimon to digivolve into a Digimon card in your trash",
                "トラッシュから進化させる、自分のデジモンを1体選ぶ",
                "選擇要從廢卡區進化的 1 隻我方數碼寶貝",
                "选择要从废弃区进化的 1 只我方数码宝贝",
        ),
        TARGET_PICK: PromptRef (
            "Choose the level 4 Digimon card with the [Insectoid] or [Free] trait in your trash to digivolve into",
                "進化先となる、トラッシュの特徴に[昆虫型]か[フリー]を持つLv.4のデジモンカードを選ぶ",
                "選擇要進化成的、廢卡區中擁有「昆蟲型」/「自由種」特徵Lv.4的數碼寶貝卡",
                "选择要进化成的、废弃区中拥有“昆虫型”/“自由”特征的Lv.4数码宝贝卡牌",
        ),
        SUSPEND_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to suspend",
                "レストさせる相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝休息",
                "选择 1 只对方数码宝贝转换为休息状态",
        ),
    }
    bt16_041("BT16-041") {
        SUSPEND_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to suspend",
                "レストさせる相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝休息",
                "选择 1 只对方数码宝贝转换为休息状态",
        ),
    }
    bt16_042("BT16-042") {
        BUFF_PICK: PromptRef (
            "Choose 1 of your Digimon to get +3000 DP until the end of your opponent's turn",
                "相手のターン終了までDPを+3000する、自分のデジモンを1体選ぶ",
                "選擇我方 1 隻數碼寶貝，使其在對方回合結束前 DP值+3000",
                "选择我方 1 只数码宝贝，使其直到对方的回合结束为止 DP+3000",
        ),
    }
    bt16_043("BT16-043") {
        SUSPEND_OPP: PromptRef (
            "Choose 1 of your opponent's Digimon to suspend",
                "レストさせる相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝休息",
                "选择 1 只对方数码宝贝转换为休息状态",
        ),
    }
    bt16_044("BT16-044") {
        SUSPEND_OPP: PromptRef (
            "Choose 1 of your opponent's Digimon to suspend (it can't unsuspend during your opponent's next unsuspend phase)",
                "レストさせる相手のデジモンを1体選ぶ（次の相手のアクティブフェイズではアクティブにならない）",
                "選擇對方 1 隻數碼寶貝休息（在對方下一個活動階段無法為活動狀態）",
                "选择对方 1 只数码宝贝转换为休息状态（在下个对方的激活阶段中无法转换为活跃状态）",
        ),
    }
    bt16_045("BT16-045") {
        SUSPEND_PICK: PromptRef (
            "Choose 1 Digimon to suspend",
                "レストさせるデジモンを1体選ぶ",
                "選擇要使其休息的 1 隻數碼寶貝",
                "选择要转换为休息状态的 1 只数码宝贝",
        ),
        BUFF_PICK: PromptRef (
            "Choose 1 of your Digimon to get +3000 DP until the end of your opponent's turn",
                "相手のターン終了までDPを+3000する自分のデジモンを1体選ぶ",
                "選擇我方 1 隻數碼寶貝，在對方回合結束前 DP值+3000",
                "选择我方 1 只数码宝贝，直到对方的回合结束为止 DP+3000",
        ),
        SWITCH_GATE: PromptRef (
            "Switch the target of attack to 1 of your suspended Digimon with the [Insectoid] trait?",
                "アタックの対象を特徴に[昆虫型]を持つレスト状態の自分のデジモン1体に変更する？",
                "將攻擊對象變為我方 1 隻擁有「昆蟲型」特徵休息狀態的數碼寶貝？",
                "将攻击对象变更为我方 1 只拥有“昆虫型”特征且处于休息状态的数码宝贝？",
        ),
        SWITCH_PICK: PromptRef (
            "Choose 1 of your suspended Digimon with the [Insectoid] trait as the new target of attack",
                "新しいアタックの対象となる、特徴に[昆虫型]を持つレスト状態の自分のデジモンを1体選ぶ",
                "選擇我方 1 隻擁有「昆蟲型」特徵休息狀態的數碼寶貝作為新的攻擊對象",
                "选择我方 1 只拥有“昆虫型”特征且处于休息状态的数码宝贝作为新的攻击对象",
        ),
    }
    bt16_046("BT16-046") {
        SUSPEND_PICK: PromptRef (
            "Choose 2 of your opponent's Digimon or Tamers to suspend",
                "レストさせる相手のデジモンかテイマーを2体選ぶ",
                "選擇要使其休息的對方數碼寶貝或馴獸師，共2隻",
                "选择要转换为休息状态的对方数码宝贝或驯兽师，共2只",
        ),
        DELETE_TAMER_PICK: PromptRef (
            "Choose 1 of your opponent's suspended Tamers to delete",
                "消滅させる相手のレストしたテイマーを1体選ぶ",
                "選擇要消滅的對方休息狀態馴獸師 1 隻",
                "选择要消灭的对方休息状态驯兽师1张",
        ),
        SECA_PICK: PromptRef (
            "Choose 1 of your Digimon to gain ＜Security A. +1＞ for the turn",
                "このターン≪Sアタック+1≫を得る自分のデジモンを1体選ぶ",
                "選擇 1 隻我方數碼寶貝，這個回合獲得《S攻擊+1》",
                "选择 1 只我方数码宝贝，本回合获得《安防攻击+1》",
        ),
    }
    bt16_047("BT16-047") {
        SUSPEND_OPP: PromptRef (
            "Choose 1 of your opponent's Digimon to suspend",
                "レストさせる相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝休息",
                "选择 1 只对方数码宝贝转换为休息状态",
        ),
        CANT_UNSUSPEND: PromptRef (
            "Choose 1 of your opponent's Digimon that can't unsuspend until the end of their turn",
                "相手のターン終了時までアクティブにできない相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝，直到對方回合結束無法為活動狀態",
                "选择 1 只对方数码宝贝，直到对方的回合结束无法转换为活跃状态",
        ),
    }
    bt16_048("BT16-048") {
        PLAY_GATE: PromptRef (
            "Play 1 Digimon card with the [Insectoid] or [Larva] trait from your hand with the play cost reduced by 8?",
                "自分の手札の特徴に[昆虫型]/[幼虫型]を持つデジモンカードを1枚、登場コスト-8で登場させる？",
                "從我方手牌登場 1 張擁有「昆蟲型」/「幼蟲型」特徵的數碼寶貝卡，登場消耗值-8？",
                "从我方手牌登场 1 张拥有“昆虫型”/“幼虫型”特征的数码宝贝卡牌，登场费用-8？",
        ),
        PLAY_PICK: PromptRef (
            "Choose the Digimon card with the [Insectoid] or [Larva] trait to play (play cost -8)",
                "登場コスト-8で登場させる、特徴に[昆虫型]/[幼虫型]を持つデジモンカードを選ぶ",
                "選擇要登場（登場消耗值-8）的擁有「昆蟲型」/「幼蟲型」特徵的數碼寶貝卡",
                "选择要登场（登场费用-8）的拥有“昆虫型”/“幼虫型”特征的数码宝贝卡牌",
        ),
        SUSPEND_GATE: PromptRef (
            "Suspend 1 of your other Digimon to return 1 of your opponent's Digimon with as much or less DP as the suspended Digimon to the bottom of the deck?",
                "他の自分のデジモンを1体レストさせて、この効果でレストしたデジモンのDP以下の相手のデジモンを1体デッキの下に戻す？",
                "使我方 1 隻其他數碼寶貝休息，將 1 隻 DP值低於等於以此效果休息的數碼寶貝 DP值的對方數碼寶貝放回卡組下面？",
                "将我方另 1 只数码宝贝转换为休息状态，将 1 只 DP不高于因此效果转换为休息状态的数码宝贝 DP的对方数码宝贝放回到其卡组最下方？",
        ),
        SUSPEND_PICK: PromptRef (
            "Choose 1 of your other Digimon to suspend (its DP caps the opponent target)",
                "レストさせる自分の他のデジモンを1体選ぶ（そのDPが相手対象の上限）",
                "選擇要使其休息的我方 1 隻其他數碼寶貝（其 DP值為對方對象 DP值的上限）",
                "选择要转换为休息状态的我方 1 只其他数码宝贝（其 DP 为对方对象的上限）",
        ),
        RETURN_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with DP less than or equal to the DP of the Digimon this effect suspended to return to the bottom of the deck",
                "デッキの下に戻す相手のデジモン（この効果でレストしたデジモンのDP以下）を1体選ぶ",
                "選擇要放回卡組下面的對方數碼寶貝（DP值低於等於以此效果休息的數碼寶貝 DP值）1 隻",
                "选择要放回到其卡组最下方的对方数码宝贝（DP不高于因此效果转换为休息状态的数码宝贝 DP）1 只",
        ),
    }
    bt16_051("BT16-051") {
        PLACE_GATE: PromptRef (
            "Place 1 [Kosuke Kisakata] from your hand as this Digimon's bottom digivolution card so it can't leave the battle area (other than by deletion) until the end of your opponent's turn?",
                "自分の手札の[象潟講介]1枚をこのデジモンの進化元の下に置き、相手のターン終了まで、消滅以外ではこのデジモンがバトルエリアを離れないようにする？",
                "將我方手牌 1 張「象潟講介」放置在此數碼寶貝的進化元下面，使其在對方回合結束前，消滅以外無法離開戰鬥區？",
                "将我方手牌 1 张“象泻讲介”置于此数码宝贝的进化源最下方，使其直到对方的回合结束为止，不会因消灭以外的方式离开战斗区？",
        ),
    }
    bt16_052("BT16-052") {
        TOKEN_GATE: PromptRef (
            "Play 1 [KoHagurumon] Token?",
                "「コハグルモン」トークンを1体登場させる？",
                "登場 1 隻「小齒輪獸」指示物？",
                "登场 1 张“小齿轮兽”替代卡？",
        ),
    }
    bt16_053("BT16-053") {
        RESTRICT_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon: it can't attack players until the end of their turn",
                "相手のターン終了までプレイヤーにアタックできない相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝：直到對方回合結束不能攻擊玩家",
                "选择 1 只对方数码宝贝：直到对方的回合结束不能攻击玩家",
        ),
    }
    bt16_054("BT16-054") {
        COST_GATE: PromptRef (
            "Return 3 cards with the [D-Brigade] or [DigiPolice] trait from your trash to the top of your deck to give this Digimon ＜Rush＞ and make it unblockable for the turn?",
                "自分のトラッシュの特徴に[D-ブリガード]/[デジ対]を持つカードを3枚デッキの上に戻して、このターン、このデジモンに≪速攻≫を与えブロックされないようにする？",
                "將我方廢卡區 3 張擁有「D-旅團」/「數對」特徵的卡片放回卡組上面，使此數碼寶貝這個回合獲得《速攻》且不會遭到格擋？",
                "将我方废弃区 3 张拥有“D-旅团”/“数码部队”特征的卡牌放回到卡组最上方，使此数码宝贝本回合获得《速攻》且不会被阻挡？",
        ),
        COST_PICK: PromptRef (
            "Choose 3 cards with the [D-Brigade] or [DigiPolice] trait in your trash to return to the top of your deck",
                "デッキの上に戻す、自分のトラッシュの特徴に[D-ブリガード]/[デジ対]を持つカードを3枚選ぶ",
                "選擇 3 張要放回卡組上面的我方廢卡區中擁有「D-旅團」/「數對」特徵的卡片",
                "选择 3 张要放回到卡组最上方的我方废弃区中拥有“D-旅团”/“数码部队”特征的卡牌",
        ),
    }
    bt16_055("BT16-055") {
        IMMUNE_YOURS: PromptRef (
            "Choose 1 of your Digimon: until the end of your opponent's turn its DP can't be reduced by your opponent's effects and it isn't affected by ＜De-Digivolve＞",
                "相手のターン終了まで、相手の効果でDPを減らされず≪退化≫の効果を受けない自分のデジモンを1体選ぶ",
                "選擇 1 隻我方數碼寶貝：直到對方回合結束，其DP值不會被對方的效果減少，且不受《退化》效果影響",
                "选择 1 只我方数码宝贝：直到对方的回合结束，其 DP 不会被对方效果减少，且不受《退化》效果影响",
        ),
        BLOCKER_REBOOT_YOURS: PromptRef (
            "Choose 1 of your Digimon to gain ＜Blocker＞ and ＜Reboot＞ until the end of your opponent's turn",
                "相手のターン終了まで≪ブロッカー≫≪再起動≫を得る自分のデジモンを1体選ぶ",
                "選擇 1 隻我方數碼寶貝，直到對方回合結束獲得《格擋》和《再起動》",
                "选择 1 只我方数码宝贝，直到对方的回合结束获得《阻挡者》和《重启》",
        ),
    }
    bt16_056("BT16-056") {
        PLACE_GATE: PromptRef (
            "Place the top card of 1 of your opponent's Digimon with the [Vaccine] trait on top of their security stack?",
                "特徴に「ワクチン種」を持つ相手のデジモン1体に重ねられているカードを上から1枚相手のセキュリティの上に置く？",
                "將 1 張疊放在對方 1 隻擁有「疫苗種」特徵的數碼寶貝上面的卡片放置在對方安全區上面？",
                "将重叠在对方 1 只拥有“疫苗种”特征的数码宝贝最上方的 1 张卡牌置于对方安防区最上方？",
        ),
        PLACE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with the [Vaccine] trait: its top card goes on top of their security stack",
                "重ねられているカードを上から1枚相手のセキュリティの上に置く、特徴に「ワクチン種」を持つ相手のデジモン1体を選ぶ",
                "選擇對方 1 隻擁有「疫苗種」特徵的數碼寶貝：將 1 張疊放在其上面的卡片放置在對方安全區上面",
                "选择对方 1 只拥有“疫苗种”特征的数码宝贝：将重叠在其最上方的 1 张卡牌置于对方安防区最上方",
        ),
        END_PROMPT: PromptRef (
            "Choose to trash the TOP or BOTTOM card of your opponent's security stack",
                "相手のセキュリティの一番上か一番下のカードを破棄する方を選ぶ",
                "選擇從對方安全區上面或下面廢除 1 張卡片",
                "选择丢弃对方安防区最上方或最下方的 1 张卡牌",
        ),
        MODE_TRASH_TOP: PromptRef (
            "Trash the top card of their security stack",
                "相手のセキュリティの上から1枚を破棄",
                "從對方安全區上面廢除 1 張卡片",
                "丢弃对方安防区最上方的 1 张卡牌",
        ),
        MODE_TRASH_BOTTOM: PromptRef (
            "Trash the bottom card of their security stack",
                "相手のセキュリティの下から1枚を破棄",
                "從對方安全區下面廢除 1 張卡片",
                "丢弃对方安防区最下方的 1 张卡牌",
        ),
    }
    bt16_057("BT16-057") {
        PLACE_GATE: PromptRef (
            "Place 1 of your other Digimon with the [DigiPolice] trait as this Digimon's bottom digivolution card to ＜De-Digivolve 1＞ an opponent's Digimon?",
                "特徴に[デジ対]を持つ他の自分のデジモン1体をこのデジモンの進化元の下に置いて、相手のデジモンを1体≪退化1≫する？",
                "將我方 1 隻其他擁有「數對」特徵的數碼寶貝放置在此數碼寶貝的進化元下面，對 1 隻對方數碼寶貝進行《退化1》？",
                "将我方另 1 只拥有“数码部队”特征的数码宝贝置于此数码宝贝的进化源最下方，对 1 只对方数码宝贝进行《退化1》？",
        ),
        SOURCE_PICK: PromptRef (
            "Choose 1 of your other Digimon with the [DigiPolice] trait to place as this Digimon's bottom digivolution card (cost)",
                "コストとしてこのデジモンの進化元の下に置く、特徴に[デジ対]を持つ他の自分のデジモンを1体選ぶ",
                "選擇要放置在此數碼寶貝進化元下面的我方 1 隻其他擁有「數對」特徵的數碼寶貝（費用）",
                "选择要置于此数码宝贝进化源最下方的我方另 1 只拥有“数码部队”特征的数码宝贝（费用）",
        ),
        DEDIGIV_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to ＜De-Digivolve 1＞",
                "≪退化1≫する相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝進行《退化1》",
                "选择 1 只对方数码宝贝进行《退化1》",
        ),
    }
    bt16_058("BT16-058") {
        COST_GATE: PromptRef (
            "By trashing 1 card in your hand, draw 1?",
                "手札を1枚破棄して1枚ドローする？",
                "廢除手牌 1 張，抽 1 張？",
                "丢弃手牌 1 张，抽 1 张？",
        ),
        COST_TRASH: PromptRef (
            "Choose 1 card in your hand to trash (cost)",
                "破棄する手札を1枚選ぶ（コスト）",
                "選擇要廢除的手牌 1 張（費用）",
                "选择要丢弃的手牌 1 张（费用）",
        ),
        GRANT_TARGET: PromptRef (
            "Choose 1 opponent Digimon to gain “[Start of Your Main Phase] This Digimon attacks” until the end of your opponent's turn",
                "相手のターン終了まで、「【自分のメインフェイズ開始時】このデジモンでアタックする。」の効果を与える相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝在對方回合結束前獲得「【我方主要階段開始時】使用此數碼寶貝進行攻擊。」的效果（「我方」指此數碼寶貝的控制者）",
                "选择 1 只对方数码宝贝直到对方的回合结束为止获得“【我方的主要阶段开始时】用此数码宝贝进行攻击。”效果（“我方”指此数码宝贝的控制者）",
        ),
    }
    bt16_059("BT16-059") {
        DEDIGIVOLVE_OPP: PromptRef (
            "Choose 1 of your opponent's Digimon for ＜De-Digivolve 1＞",
                "≪退化1≫する相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝進行《退化1》",
                "选择 1 只对方数码宝贝进行《退化1》",
        ),
        DELETE_COST6: PromptRef (
            "Choose 1 of your opponent's Digimon with a play cost of 6 or less to delete",
                "消滅する登場コスト6以下の相手のデジモンを1体選ぶ",
                "選擇對方 1 隻登場消耗值 6 以下的數碼寶貝消滅",
                "选择对方 1 只登场费用不高于 6 的数码宝贝消灭",
        ),
    }
    bt16_060("BT16-060") {
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon (play cost 4 or less) to delete",
                "消滅させる相手のデジモン（登場コスト4以下）を1体選ぶ",
                "選擇要消滅的 1 隻對方數碼寶貝（登場消耗值4以下）",
                "选择要消灭的 1 只对方数码宝贝（登场费用不高于4）",
        ),
        DEDIGIVOLVE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to De-Digivolve 1",
                "≪退化1≫する相手のデジモンを1体選ぶ",
                "選擇要退化 1 的對方數碼寶貝 1 隻",
                "选择要退化 1 的对方数码宝贝 1 只",
        ),
    }
    bt16_061("BT16-061") {
        DIGIVOLVE_GATE: PromptRef (
            "Digivolve into a Digimon card with the [Beast Dragon], [Undead], or [SoC] trait in your hand without paying the cost?",
                "手札の特徴に[獣竜型]か[アンデッド型]か[SoC]を持つデジモンカードにコストを支払わず進化する？",
                "進化成手牌中擁有「獸龍型」/「不死型」/「SoC」特徵的數碼寶貝卡，不需耗費消耗值？",
                "进化成手牌中拥有“兽龙型”/“不死型”/“SoC”特征的数码宝贝卡牌，不支付费用？",
        ),
        DIGIVOLVE_TARGET: PromptRef (
            "Choose the hand Digimon to digivolve into for free",
                "コストを支払わず進化する手札のデジモンを選ぶ",
                "選擇要不需耗費消耗值進化成的手牌數碼寶貝",
                "选择要不支付费用进化成的手牌数码宝贝",
        ),
        PLAY_GATE: PromptRef (
            "Play 1 card with the [X Antibody] or [SoC] trait (play cost 5 or less) from your trash without paying the cost?",
                "トラッシュから特徴に[X抗体]か[SoC]を持つカード（登場コスト5以下）をコストを支払わず登場させる？",
                "從廢卡區不需耗費消耗值登場 1 張擁有「X抗體」/「SoC」特徵的卡片（登場消耗值5以下）？",
                "从废弃区不支付费用登场 1 张拥有“X抗体”/“SoC”特征的卡牌（登场费用不高于5）？",
        ),
        PLAY_PICK: PromptRef (
            "Choose the trash card to play for free",
                "コストを支払わず登場させるトラッシュのカードを選ぶ",
                "選擇要不需耗費消耗值登場的廢卡區卡片",
                "选择要不支付费用登场的废弃区卡牌",
        ),
    }
    bt16_062("BT16-062") {
        DEDIGIVOLVE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon (DP ≤ this Digimon's DP) for ＜De-Digivolve 1＞",
                "≪退化1≫する、このデジモン以下のDPの相手のデジモンを1体選ぶ",
                "選擇對方 1 隻 DP值低於等於此數碼寶貝 DP值的數碼寶貝進行《退化1》",
                "选择对方 1 只 DP不高于此数码宝贝 DP的数码宝贝进行《退化1》",
        ),
        DELETE_PICK: PromptRef (
            "Choose 1 Digimon with a play cost of 3 or less to delete",
                "登場コスト3以下のデジモンを1体選んで消滅させる",
                "選擇 1 隻登場消耗值 3 以下的數碼寶貝消滅",
                "选择 1 只登场费用不高于 3 的数码宝贝消灭",
        ),
    }
    bt16_063("BT16-063") {
        PLACE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with a level no higher than either player's security card count to place at the bottom of their security stack",
                "相手のセキュリティの下に置く、自分/相手のセキュリティの枚数以下のLv.の相手のデジモンを1体選ぶ",
                "選擇要放置在對方安全區下面的、Lv.低於等於我方/對方安全區卡片張數的對方數碼寶貝 1 隻",
                "选择要置于对方安防区最下方的、Lv.数值不高于我方/对方安防卡牌张数的对方数码宝贝 1 只",
        ),
    }
    bt16_064("BT16-064") {
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's unsuspended Digimon or Tamers to delete",
                "消滅する相手のアクティブ状態のデジモンかテイマーを1体選ぶ",
                "選擇要消滅的 1 隻對方活動狀態數碼寶貝或馴獸師",
                "选择要消灭的 1 只对方活跃状态数码宝贝或驯兽师",
        ),
        UNSUSPEND_GATE: PromptRef (
            "Another Digimon was deleted — unsuspend this Digimon?",
                "他のデジモンが消滅した——このデジモンをアクティブにする？",
                "其他數碼寶貝被消滅了，讓此數碼寶貝置為活動狀態？",
                "其他数码宝贝被消灭了，让此数码宝贝转换为活跃状态？",
        ),
    }
    bt16_065("BT16-065") {
        RETURN_GATE: PromptRef (
            "Return 6 cards with the [D-Brigade] trait from your trash to the top of your deck to reduce this card's play cost by 6?",
                "自分のトラッシュから、特徴に「D-ブリガード」を持つカード6枚をデッキの上に戻して、このカードの登場コストを-6する？",
                "從我方廢卡區中，將 6 張擁有「D-旅團」特徵的卡片放回卡組上面，使這張卡片的登場消耗值 -6？",
                "从我方废弃区中，将 6 张拥有“D-旅团”特征的卡牌放回到卡组最上方，使此卡牌的登场费用 -6？",
        ),
        RETURN_PICK: PromptRef (
            "Choose 6 cards with the [D-Brigade] trait in your trash to return to the top of your deck",
                "自分のトラッシュから、デッキの上に戻す特徴に「D-ブリガード」を持つカード6枚を選ぶ",
                "選擇我方廢卡區中要放回卡組上面的 6 張擁有「D-旅團」特徵的卡片",
                "选择我方废弃区中要放回到卡组最上方的 6 张拥有“D-旅团”特征的卡牌",
        ),
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with a play cost no higher than 1 revealed Digimon card's play cost to delete",
                "オープンしたデジモンカード1枚の登場コスト以下の相手のデジモン1体を選んで消滅させる",
                "選擇要消滅的對方 1 隻登場消耗值小於等於翻開的其中 1 張數碼寶貝卡登場消耗值的數碼寶貝",
                "选择要消灭的对方 1 只登场费用不高于翻开的其中 1 张数码宝贝卡牌登场费用的数码宝贝",
        ),
        DNA_GATE: PromptRef (
            "DNA digivolve 2 of your Digimon into [Chaosmon] in your hand?",
                "自分のデジモン2体を、手札の[カオスモン]へジョグレス進化させる？",
                "將我方 2 隻數碼寶貝合體進化成手牌中的「混沌獸」？",
                "将我方 2 只数码宝贝合步进化成手牌中的“混沌兽”？",
        ),
        DNA_SET_PROMPT: PromptRef (
            "Choose the [Chaosmon] in your hand to DNA digivolve into and 2 of your Digimon as its sources",
                "ジョグレス進化先となる手札の[カオスモン]と、素材となる自分のデジモン2体を選ぶ",
                "選擇要合體進化成的手牌「混沌獸」，以及作為素材的我方 2 隻數碼寶貝",
                "选择要合步进化成的手牌“混沌兽”，以及作为素材的我方 2 只数码宝贝",
        ),
    }
    bt16_066("BT16-066") {
        OPP_TRASH: PromptRef (
            "You may trash 1 Digimon card in your hand (decline → opponent gains 1 memory)",
                "手札のデジモンカードを1枚破棄してよい（しない場合、相手はメモリー+1）",
                "你可以廢除手牌中 1 張數碼寶貝卡（若不廢除，對方的記憶體 +1）",
                "你可以丢弃手牌中 1 张数码宝贝卡牌（若没有丢弃，则对方内存值+1）",
        ),
    }
    bt16_067("BT16-067") {
        TRASH_GATE: PromptRef (
            "Trash 1 card from your hand to give 1 of your Digimon +3000 DP for the turn?",
                "自分の手札を1枚破棄して、ターン終了まで自分のデジモン1体をDP+3000？",
                "廢除我方手牌 1 張，並在回合結束前，使我方 1 隻數碼寶貝的 DP 值+3000？",
                "丢弃我方的 1 张手牌，直到回合结束为止，使我方 1 只数码宝贝的 DP+3000？",
        ),
        TRASH_PICK: PromptRef (
            "Choose 1 card in your hand to trash (then +3000 DP to 1 of your Digimon)",
                "破棄する手札を1枚選ぶ（その後、自分のデジモン1体をDP+3000）",
                "選擇要廢除的 1 張手牌（之後使我方1隻數碼寶貝DP值+3000）",
                "选择要丢弃的 1 张手牌（之后使我方1只数码宝贝DP+3000）",
        ),
        DP_PICK: PromptRef (
            "Choose 1 of your Digimon to get +3000 DP for the turn",
                "ターン終了までDP+3000する自分のデジモンを1体選ぶ",
                "選擇1隻我方數碼寶貝，這個回合DP值+3000",
                "选择1只我方数码宝贝，本回合DP+3000",
        ),
    }
    bt16_068("BT16-068") {
        BLOCKER_PICK: PromptRef (
            "Choose 1 of your Digimon to gain ＜Blocker＞ until the end of your opponent's turn",
                "相手のターン終了まで≪ブロッカー≫を得る自分のデジモンを1体選ぶ",
                "選擇我方 1 隻數碼寶貝，獲得《格擋》直到對方回合結束",
                "选择我方 1 只数码宝贝，获得《阻挡者》直到对方的回合结束",
        ),
    }
    bt16_069("BT16-069") {
        TARGET_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon or Tamers to trash any 3 cards under it",
                "下のカードを選んで3枚破棄する相手のデジモンかテイマーを1体選ぶ",
                "選擇對方 1 隻數碼寶貝或馴獸師，從其下面選擇並廢除 3 張卡片",
                "选择对方 1 只数码宝贝或驯兽师，选择并丢弃其下方的 3 张卡牌",
        ),
        CANT_SUSPEND_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon or Tamers without cards under it: it can't suspend until the end of their turn",
                "下にカードのない相手のデジモンかテイマーを1体選ぶ：相手のターン終了までレストできない",
                "選擇 1 隻下面沒有卡片的對方數碼寶貝或馴獸師：在對方回合結束前無法休息",
                "选择 1 只下方没有卡牌的对方数码宝贝或驯兽师：直到对方的回合结束为止无法转换为休息状态",
        ),
    }
    bt16_070("BT16-070") {
        CHOOSE_GATE: PromptRef (
            "Choose 1 of your Digimon to delete it and 1 opponent Digimon with as much or less DP as it?",
                "自分のデジモンを1体選んで消滅させ、それと同じか低いDPの相手のデジモンを1体消滅させる？",
                "選擇 1 隻我方數碼寶貝消滅，並消滅 1 隻 DP值在所選數碼寶貝的DP值以下的對方數碼寶貝？",
                "选择 1 只我方数码宝贝消灭，并消灭 1 只 DP不高于所选数码宝贝DP的对方数码宝贝？",
        ),
        CHOOSE_OWN: PromptRef (
            "Choose 1 of your Digimon to delete (it sets the opponent DP threshold)",
                "消滅させる自分のデジモンを1体選ぶ（その相手DP上限を決める）",
                "選擇要消滅的 1 隻我方數碼寶貝（決定對方DP值上限）",
                "选择要消灭的 1 只我方数码宝贝（决定对方 DP 上限）",
        ),
        DELETE_OPP: PromptRef (
            "Choose 1 of your opponent's Digimon with as much or less DP to delete",
                "同じか低いDPの相手のデジモンを1体選んで消滅させる",
                "選擇要消滅的 1 隻 DP值在所選數碼寶貝的DP值以下的對方數碼寶貝",
                "选择要消灭的 1 只 DP不高于所选数码宝贝DP的对方数码宝贝",
        ),
    }
    bt16_071("BT16-071") {
        DIGIVOLVE_GATE: PromptRef (
            "Digivolve this Digimon into a Digimon card with [Leomon] in its name in your hand or trash (paying its cost)?",
                "このデジモンを、手札かトラッシュの名称に「レオモン」を含むデジモンカードに進化させる（コストを支払う）？",
                "將此數碼寶貝進化成我方手牌或廢卡區中名稱包含「獅子獸」的數碼寶貝卡（耗費進化消耗值）？",
                "将此数码宝贝进化成我方手牌或废弃区中名称中包含“狮子兽”的数码宝贝卡牌（支付进化费用）？",
        ),
        DIGIVOLVE_PICK: PromptRef (
            "Choose the Digimon card with [Leomon] in its name in your hand or trash to digivolve into",
                "進化先となる、手札かトラッシュの名称に「レオモン」を含むデジモンカードを選ぶ",
                "選擇要進化成的我方手牌或廢卡區中名稱包含「獅子獸」的數碼寶貝卡",
                "选择要进化成的我方手牌或废弃区中名称中包含“狮子兽”的数码宝贝卡牌",
        ),
        EOA_GATE: PromptRef (
            "Delete this Digimon to play 1 level 4 or lower Digimon card from your trash without paying the cost?",
                "このデジモンを消滅させて、自分のトラッシュからLv.4以下のデジモンカード1枚をコストを支払わずに登場させる？",
                "消滅此數碼寶貝，從我方廢卡區中不需耗費消耗值登場 1 張 Lv.4 以下的數碼寶貝卡？",
                "消灭此数码宝贝，从我方废弃区中不支付费用登场 1 张等级不高于 Lv.4 的数码宝贝卡牌？",
        ),
        EOA_PICK: PromptRef (
            "Choose 1 level 4 or lower Digimon card in your trash to play without paying the cost",
                "自分のトラッシュから、コストを支払わずに登場させるLv.4以下のデジモンカード1枚を選ぶ",
                "選擇要不需耗費消耗值登場的我方廢卡區中 1 張 Lv.4 以下的數碼寶貝卡",
                "选择要不支付费用登场的我方废弃区中 1 张等级不高于 Lv.4 的数码宝贝卡牌",
        ),
    }
    bt16_072("BT16-072") {
        GROUP_TRASH_PURPLE: HeadingRef (
            "purple cards", "紫のカード", "紫色卡片", "紫色卡牌",
        ),
        REVEAL_TRASH_PICK: PromptRef (
            "Choose 2 purple cards among the revealed cards to trash (the rest go to the deck bottom)",
                "オープンしたカードの中から破棄する紫のカードを2枚選ぶ（残りはデッキの下に戻す）",
                "從翻開的卡片中選擇 2 張紫色卡片廢除（其餘放回卡組下面）",
                "从翻开的卡牌中选择 2 张紫色卡牌丢弃（其余放回到卡组最下方）",
        ),
        PLAY_TAMER_PICK: PromptRef (
            "Choose 1 Tamer card with [Myotismon] in its text and without the same name as any of your Tamers in your trash to play without paying the cost",
                "コストを支払わずに登場させる、自分のトラッシュの同じ名称の自分のテイマーがいない、[ヴァンデモン]の記述があるテイマーカードを1枚選ぶ",
                "選擇要不需耗費消耗值登場的、我方廢卡區中 1 張與我方場上馴獸師名稱不同且有記載「吸血魔獸」的馴獸師卡",
                "选择要不支付费用登场的、我方废弃区中 1 张名称与我方场上所有驯兽师不同且记述有“吸血魔兽”的驯兽师卡牌",
        ),
    }
    bt16_073("BT16-073") {
        TRASH_TWO_PICK: PromptRef (
            "Choose 2 cards in your hand to trash",
                "破棄する手札を2枚選ぶ",
                "選擇 2 張手牌廢除",
                "选择 2 张手牌丢弃",
        ),
    }
    bt16_074("BT16-074") {
        TRASH_AFTER_DRAW: PromptRef (
            "Choose 1 card in your hand to trash",
                "破棄する手札のカードを1枚選ぶ",
                "選擇要廢除的 1 張手牌",
                "选择要丢弃的 1 张手牌",
        ),
        PLAY_GATE: PromptRef (
            "Play 1 Digimon card with [Pulsemon] in its text and 6000 DP or less from your trash without paying the cost (delete it at the next end of your opponent's turn)?",
                "自分のトラッシュから、「パルスモン」の記述があるDP6000以下のデジモンカード1枚をコストを支払わずに登場させる（次の相手のターン終了時、そのデジモンを消滅させる）？",
                "從我方廢卡區中不需耗費消耗值登場 1 張有記載「脈衝獸」且 DP值6000 以下的數碼寶貝卡（在下一個對方回合結束時，消滅該數碼寶貝）？",
                "从我方废弃区中不支付费用登场 1 张记述有“脉冲兽”且 DP不高于6000 的数码宝贝卡牌（当下个对方的回合结束时，消灭该数码宝贝）？",
        ),
    }
    bt16_075("BT16-075") {
        RETURN_GATE: PromptRef (
            "Return 1 Digimon card with the [Dark Animal] or [Shaman] trait from your trash to your hand?",
                "自分のトラッシュから特徴に[魔獣型]/[神人型]を持つデジモンカードを1枚手札に戻す？",
                "從我方廢卡區將 1 張擁有「魔獸型」/「神人型」特徵的數碼寶貝卡放回手牌？",
                "从我方废弃区将 1 张拥有“魔兽型”/“神人型”特征的数码宝贝卡牌放回到手牌中？",
        ),
        RETURN_PICK: PromptRef (
            "Choose 1 Digimon card with the [Dark Animal] or [Shaman] trait in your trash to return to your hand",
                "手札に戻す自分のトラッシュの特徴に[魔獣型]/[神人型]を持つデジモンカードを1枚選ぶ",
                "選擇 1 張要放回手牌的我方廢卡區中擁有「魔獸型」/「神人型」特徵的數碼寶貝卡",
                "选择 1 张要放回到手牌中的我方废弃区中拥有“魔兽型”/“神人型”特征的数码宝贝卡牌",
        ),
        RUSH_PICK: PromptRef (
            "Choose 1 of your Digimon to gain ＜Rush＞ for the turn",
                "このターン≪速攻≫を得る自分のデジモンを1体選ぶ",
                "選擇我方 1 隻數碼寶貝，這個回合獲得《速攻》",
                "选择我方 1 只数码宝贝，本回合获得《速攻》",
        ),
    }
    bt16_076("BT16-076") {
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's 6000 DP or lower Digimon to delete",
                "消滅させるDP6000以下の相手のデジモンを1体選ぶ",
                "選擇要消滅的 1 隻 DP值6000 以下對方數碼寶貝",
                "选择要消灭的 1 只 DP不高于6000 的对方数码宝贝",
        ),
        COST_GATE: PromptRef (
            "Trash 2 cards in your hand to delete 1 opponent Digimon with 6000 DP or less (if this effect did not delete, you may play 1 level 4 or lower Digimon card with the [SoC] trait from your trash without paying the cost)?",
                "手札を2枚破棄して、DP6000以下の相手デジモンを消滅させる（この効果で消滅しなければトラッシュの特徴に[SoC]を持つLv.4以下のデジモンカード1枚をコストを支払わず登場できる）？",
                "廢除 2 張手牌以消滅 1 隻 DP值6000 以下對方數碼寶貝（若以此效果未消滅數碼寶貝，則可不需耗費消耗值登場廢卡區1張擁有「SoC」特徵Lv.4以下的數碼寶貝卡）？",
                "丢弃 2 张手牌以消灭 1 只 DP不高于6000 的对方数码宝贝（若通过此效果未消灭，则可不支付费用登场废弃区1张拥有“SoC”特征且等级不高于Lv.4的数码宝贝卡牌）？",
        ),
        TRASH_PICK: PromptRef (
            "Choose 2 cards in your hand to trash (cost)",
                "コストとして破棄する手札を2枚選ぶ",
                "選擇要廢除作為消耗的 2 張手牌",
                "选择要丢弃作为消耗的 2 张手牌",
        ),
        DIGIVOLVE_GATE: PromptRef (
            "Digivolve this Digimon into [Fenriloogamon] in your trash without paying the cost?",
                "このデジモンをトラッシュの「フェンリルガモン」に進化コストを支払わずに進化させる？",
                "讓此數碼寶貝不需耗費消耗值進化成廢卡區的「芬里爾魔狼獸」？",
                "让此数码宝贝不支付费用进化成废弃区的“芬里尔魔狼兽”？",
        ),
        DIGIVOLVE_PICK: PromptRef (
            "Choose the [Fenriloogamon] in your trash to digivolve into",
                "進化先となる、トラッシュの「フェンリルガモン」を選ぶ",
                "選擇要進化成的、廢卡區的「芬里爾魔狼獸」",
                "选择要进化成的、废弃区的“芬里尔魔狼兽”",
        ),
    }
    bt16_077("BT16-077") {
        PLAY_PICK: PromptRef (
            "Choose 1 level 5 or lower Digimon card with the [Free] trait from your trash to play without paying the cost",
                "自分のトラッシュから、コストを支払わずに登場させる特徴に「フリー」を持つLv.5以下のデジモンカード1枚を選ぶ",
                "選擇要不需耗費消耗值登場的我方廢卡區中 1 張擁有「自由種」特徵的 Lv.5 以下數碼寶貝卡",
                "选择要不支付费用登场的我方废弃区中 1 张拥有“自由”特征且等级不高于 Lv.5 的数码宝贝卡牌",
        ),
        RUSH_PICK: PromptRef (
            "Choose 1 of your Digimon to gain ＜Rush＞ for the turn and attack a player",
                "ターン終了まで≪速攻≫を得てプレイヤーにアタックする自分のデジモン1体を選ぶ",
                "選擇我方 1 隻數碼寶貝在這個回合獲得《速攻》，並攻擊玩家",
                "选择我方 1 只数码宝贝在本回合获得《速攻》效果，并攻击玩家",
        ),
    }
    bt16_078("BT16-078") {
        DELETE_PICK: PromptRef (
            "Choose 1 level 4 or lower Digimon to delete",
                "消滅させるLv.4以下のデジモンを1体選ぶ",
                "選擇要消滅的 1 隻 Lv.4以下數碼寶貝",
                "选择要消灭的 1 只等级不高于Lv.4的数码宝贝",
        ),
        PLAY_GATE: PromptRef (
            "Play 1 level 5 or lower Digimon card with the [Undead] or [Dark Animal] trait from your trash without paying the cost?",
                "自分のトラッシュから特徴に[アンデッド型]/[魔獣型]を持つLv.5以下のデジモンカードを1枚コストを支払わずに登場させる？",
                "不需耗費消耗值從我方廢卡區登場 1 張擁有「不死型」/「魔獸型」特徵 Lv.5以下的數碼寶貝卡？",
                "不支付费用从我方废弃区登场 1 张拥有“不死型”/“魔兽型”特征且等级不高于Lv.5的数码宝贝卡牌？",
        ),
    }
    bt16_079("BT16-079") {
        PLAY_GATE: PromptRef (
            "Play 1 level 4 or lower yellow or green Digimon from your hand or trash without paying the cost?",
                "手札またはトラッシュからLv.4以下の黄か緑のデジモンを1枚コストを支払わずに登場させる？",
                "不需耗費消耗值從手牌或廢卡區登場 1 張Lv.4 以下黃色或綠色數碼寶貝？",
                "不支付费用从手牌或废弃区登场 1 张等级不高于 Lv.4 的黄色或绿色数码宝贝？",
        ),
        DELETE_GATE: PromptRef (
            "Delete 1 of your opponent's Digimon (within the level cap)?",
                "Lv.上限以下の相手のデジモンを1体消滅させる？",
                "消滅 1 隻此效果Lv.上限以下的對方數碼寶貝？",
                "消灭 1 只等级不高于此效果Lv.上限的对方数码宝贝？",
        ),
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon (within the level cap) to delete",
                "消滅させる、Lv.上限以下の相手のデジモンを1体選ぶ",
                "選擇要消滅的 1 隻此效果Lv.上限以下的對方數碼寶貝",
                "选择要消灭的 1 只等级不高于此效果Lv.上限的对方数码宝贝",
        ),
    }
    bt16_080("BT16-080") {
        MINUS_7000: PromptRef (
            "Choose 1 of your opponent's Digimon to get -7000 DP for the turn",
                "このターンの間、DP-7000する相手のデジモンを1体選ぶ",
                "選擇對方 1 隻數碼寶貝在這個回合 DP值-7000",
                "选择对方 1 只数码宝贝在本回合 DP-7000",
        ),
        DELETE_UNSUSPENDED: PromptRef (
            "Choose 1 of your opponent's unsuspended Digimon to delete",
                "消滅する相手のアクティブなデジモンを1体選ぶ",
                "選擇 1 隻對方活動狀態的數碼寶貝消滅",
                "选择 1 只对方活跃状态的数码宝贝消灭",
        ),
        PREVENT_GATE: PromptRef (
            "Trash the top card of your security stack to prevent this Digimon from leaving the battle area?",
                "自分のセキュリティを上から1枚破棄して、このデジモンがバトルエリアを離れるのを防ぐ？",
                "從我方安全區最上面廢除 1 張卡片，使此數碼寶貝不離開戰鬥區？",
                "丢弃我方安防区最上方的 1 张卡牌，使此数码宝贝不离开战斗区？",
        ),
    }
    bt16_081("BT16-081") {
        COST_GATE: PromptRef (
            "Delete 1 of your Digimon or Tamers to delete 1 of your opponent's unsuspended Digimon (or 1 of their Tamers if no Digimon was deleted)?",
                "自分のデジモン/テイマー1体を消滅させ、アクティブ状態の相手のデジモン1体を消滅させる？（消滅させられなかった場合、相手のテイマー1体を消滅させる）",
                "消滅我方 1 隻數碼寶貝/馴獸師，並消滅對方 1 隻活動狀態的數碼寶貝？（若沒有消滅到，則改為消滅對方 1 隻馴獸師）",
                "消灭我方的 1 只数码宝贝/驯兽师，并消灭对方 1 只活跃状态的数码宝贝？（若没有消灭到，则改为消灭对方的 1 张驯兽师）",
        ),
        COST_PICK: PromptRef (
            "Choose 1 of your Digimon or Tamers to delete (cost)",
                "コストとして消滅させる自分のデジモンまたはテイマーを1体選ぶ",
                "選擇要作為費用消滅的我方 1 隻數碼寶貝或馴獸師",
                "选择要作为费用消灭的我方 1 只数码宝贝或驯兽师",
        ),
        DELETE_DIGIMON: PromptRef (
            "Choose 1 of your opponent's unsuspended Digimon to delete",
                "消滅させる相手のアクティブなデジモンを1体選ぶ",
                "選擇要消滅的 1 隻對方活動狀態的數碼寶貝",
                "选择要消灭的 1 只对方活跃状态的数码宝贝",
        ),
        DELETE_TAMER: PromptRef (
            "Choose 1 of your opponent's Tamers to delete",
                "消滅させる相手のテイマーを1体選ぶ",
                "選擇要消滅的 1 隻對方馴獸師",
                "选择要消灭的 1 张对方驯兽师",
        ),
    }
    bt16_082("BT16-082") {
        ADD_PICK: PromptRef (
            "Add 1 revealed Digimon or Tamer card to your hand",
                "オープンしたデジモンカードまたはテイマーカードを1枚手札に加える",
                "將翻開的 1 張數碼寶貝卡或馴獸師卡加入手牌",
                "将翻开的 1 张数码宝贝卡牌或驯兽师卡牌加入手牌",
        ),
        HATCH_GATE: PromptRef (
            "Hatch in your breeding area?",
                "自分の育成エリアで孵化する？",
                "在我方育成區孵化？",
                "在我方养成区孵化？",
        ),
    }
    bt16_083("BT16-083") {
        PLAY_GATE: PromptRef (
            "Play 1 Tamer card from your hand and 1 [Ukkomon] from your trash without paying the costs?",
                "自分の手札からテイマーカード1枚と、自分のトラッシュから「ウッコモン」1枚をコストを支払わずに登場させる？",
                "不需耗費消耗值登場我方手牌中 1 張馴獸師卡和我方廢卡區中 1 張「烏科獸」？",
                "不支付费用登场我方手牌中 1 张驯兽师卡牌和我方废弃区中 1 张“乌科兽”？",
        ),
        GROUP_TAMER: HeadingRef (
            "Tamer card", "テイマーカード", "馴獸師卡", "驯兽师卡牌",
        ),
        GROUP_UKKOMON: HeadingRef (
            "Ukkomon", "ウッコモン", "烏科獸", "乌科兽",
        ),
        EGG_GATE: PromptRef (
            "Return 1 Digi-Egg card from your trash to the bottom of the Digi-Egg deck to delete 1 of your opponent's lowest-level Digimon, then optionally play 1 level 4 or lower Digimon card from your hand to an empty space in your breeding area without paying the cost?",
                "自分のトラッシュからデジタマカード1枚をデジタマデッキの下に戻して、最もLv.の低い相手のデジモン1体を消滅させる（その後、自分の手札からLv.4以下のデジモンカード1枚を空いている自分の育成エリアにコストを支払わずに登場できる）？",
                "從我方廢卡區將 1 張數碼蛋卡放回數碼蛋卡組下面，消滅對方 1 隻 Lv.最低的數碼寶貝，之後可不需耗費消耗值將我方手牌中 1 張 Lv.4 以下的數碼寶貝卡在我方育成區空位登場？",
                "从我方废弃区将 1 张数码蛋卡牌放回到数码蛋卡组最下方，消灭对方 1 只 Lv.数值最低的数码宝贝，此后可不支付费用将我方手牌中 1 张等级不高于 Lv.4 的数码宝贝卡牌登场到我方空闲的养成区中？",
        ),
        EGG_PICK: PromptRef (
            "Choose 1 Digi-Egg card in your trash to return to the bottom of the Digi-Egg deck (cost)",
                "コストとしてデジタマデッキの下に戻す自分のトラッシュのデジタマカード1枚を選ぶ",
                "選擇作為代價放回數碼蛋卡組下面的我方廢卡區中 1 張數碼蛋卡",
                "选择作为代价放回到数码蛋卡组最下方的我方废弃区中 1 张数码蛋卡牌",
        ),
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's lowest-level Digimon to delete",
                "消滅させる、最もLv.の低い相手のデジモン1体を選ぶ",
                "選擇要消滅的對方 1 隻 Lv.最低的數碼寶貝",
                "选择要消灭的对方 1 只 Lv.数值最低的数码宝贝",
        ),
        BREED_PICK: PromptRef (
            "Choose 1 level 4 or lower Digimon card in your hand to play to an empty space in your breeding area without paying the cost",
                "自分の手札から、空いている自分の育成エリアにコストを支払わずに登場させるLv.4以下のデジモンカード1枚を選ぶ",
                "選擇我方手牌中要不需耗費消耗值在我方育成區空位登場的 1 張 Lv.4 以下數碼寶貝卡",
                "选择我方手牌中要不支付费用登场到我方空闲养成区的 1 张等级不高于 Lv.4 的数码宝贝卡牌",
        ),
    }
    bt16_084("BT16-084") {
        PLAY_GATE: PromptRef (
            "Play 1 [Hawkmon] or [Salamon] from your hand without paying the cost (return it to the hand at the next end of your opponent’s turn)?",
                "自分の手札から[ホークモン]か[プロットモン]を1枚、コストを支払わずに登場させる？（次の相手のターン終了時に手札に戻す）",
                "從我方手牌，不需耗費消耗值登場 1 張「麻鷹獸」或「小狗獸」？（在下一個對方回合結束時放回手牌）",
                "从我方手牌，不支付费用登场 1 张“麻鹰兽”或“小狗兽”？（当下个对方的回合结束时放回到手牌中）",
        ),
        SUSPEND_GATE: PromptRef (
            "Suspend this Tamer to gain 1 memory (and, if a DNA digivolution, give 1 of your opponent's Digimon -3000 DP for the turn)?",
                "このテイマーをレストさせることで、メモリー+1（ジョグレス進化ならさらにターン終了まで相手のデジモン1体をDP-3000）する？",
                "使此馴獸師休息，記憶體+1（若為合體進化，再使對方 1 隻數碼寶貝在回合結束前 DP值-3000）？",
                "将此驯兽师转换为休息状态，并使内存值+1（若进行了合步进化，再使对方 1 只数码宝贝直到回合结束为止 DP-3000）？",
        ),
        DP_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to get -3000 DP for the turn",
                "このターンDP-3000する相手のデジモンを1体選ぶ",
                "選擇這個回合使其 DP值-3000 的對方數碼寶貝 1 隻",
                "选择本回合使其 DP-3000 的对方数码宝贝 1 只",
        ),
    }
    bt16_085("BT16-085") {
        PLAY_GATE: PromptRef (
            "Play 1 [Veemon] or [Wormmon] from your hand without paying the cost, then return that Digimon to the hand at the end of your opponent's next turn?",
                "手札から[ブイモン]か[ワームモン]を1枚、コストを支払わず登場させ、次の相手のターン終了時にそのデジモンを手札に戻す？",
                "從手牌不需耗費消耗值登場1張「V仔獸」或「蟲蟲獸」，在下一個對方回合結束時將該數碼寶貝放回手牌？",
                "从手牌不支付费用登场1张“V仔兽”或“虫虫兽”，当下个对方的回合结束时将该数码宝贝放回到手牌中？",
        ),
        SUSPEND_GATE: PromptRef (
            "Suspend this Tamer to gain 1 memory (and, if a DNA digivolution, trash any 3 digivolution cards under your opponent's Digimon)?",
                "このテイマーをレストさせることで、メモリー+1（ジョグレス進化ならさらに相手のデジモンの進化元を合計3枚破棄）する？",
                "使此馴獸師休息，使記憶體 +1（若為合體進化，再廢除對方數碼寶貝下面合計 3 張進化元）？",
                "将此驯兽师转换为休息状态，并使内存值+1（若进行了合步进化，再丢弃对方数码宝贝下方合计 3 张进化源）？",
        ),
        TRASH_PICK: PromptRef (
            "Choose 3 digivolution cards to trash from under your opponent's Digimon",
                "破棄する相手のデジモンの進化元カードを3枚選ぶ",
                "選擇要廢除的對方數碼寶貝下面進化元 3 張",
                "选择要丢弃的对方数码宝贝下方进化源 3 张",
        ),
    }
    bt16_086("BT16-086") {
        LINK_PICK: PromptRef (
            "Choose 1 of your Digimon with [Pulsemon] in its text and no Tamer cards in its digivolution cards to ＜Mind Link＞ this Tamer as its bottom digivolution card",
                "このテイマーを≪マインドリンク≫で進化元の下に置く、「パルスモン」の記述があり進化元にテイマーカードが無い自分のデジモン1体を選ぶ",
                "選擇我方 1 隻有記載「脈衝獸」且進化元中沒有馴獸師卡的數碼寶貝，以《意識連結》將此馴獸師放置在其進化元下面",
                "选择我方 1 只记述有“脉冲兽”且进化源中没有驯兽师卡牌的数码宝贝，以《意识链接》将此驯兽师置于其进化源最下方",
        ),
        UNLINK_GATE: PromptRef (
            "Play 1 [Hacker Judge] from this Digimon's digivolution cards without paying the cost?",
                "このデジモンの進化元から「ハッカー・ジャッジ」1枚をコストを支払わずに登場させる？",
                "從此數碼寶貝的進化元中不需耗費消耗值登場 1 張「駭客・審判」？",
                "从此数码宝贝的进化源中不支付费用登场 1 张“黑客・审判”？",
        ),
        UNLINK_PICK: PromptRef (
            "Choose 1 [Hacker Judge] from this Digimon's digivolution cards to play without paying the cost",
                "このデジモンの進化元から、コストを支払わずに登場させる「ハッカー・ジャッジ」1枚を選ぶ",
                "選擇此數碼寶貝的進化元中要不需耗費消耗值登場的 1 張「駭客・審判」",
                "选择此数码宝贝的进化源中要不支付费用登场的 1 张“黑客・审判”",
        ),
    }
    bt16_087("BT16-087") {
        LINK_PICK: PromptRef (
            "Choose 1 of your Digimon with the [X Antibody] or [SoC] trait to ＜Mind Link＞ this Tamer as its bottom digivolution card",
                "≪マインドリンク≫でこのテイマーを進化元の下に置く、特徴に[X抗体]/[SoC]を持つ自分のデジモンを1体選ぶ",
                "選擇我方 1 隻擁有「X抗體」/「SoC」特徵的數碼寶貝，以《意識連結》將此馴獸師放置在其進化元下面",
                "选择我方 1 只拥有“X抗体”/“SoC”特征的数码宝贝，以《意识链接》将此驯兽师置于其进化源最下方",
        ),
        UNLINK_GATE: PromptRef (
            "Play [Kosuke Kisakata] from this Digimon's digivolution cards without paying the cost?",
                "このデジモンの進化元から「象潟講介」をコストを支払わず登場させる？",
                "從此數碼寶貝的進化元，不需耗費消耗值登場 1 張「象潟講介」？",
                "从此数码宝贝的进化源不支付费用登场「象泻讲介」？",
        ),
        UNLINK_PICK: PromptRef (
            "Choose the [Kosuke Kisakata] digivolution card to play",
                "登場させる進化元の「象潟講介」を1枚選ぶ",
                "選擇要登場的進化元「象潟講介」",
                "选择要登场的进化源“象泻讲介”",
        ),
    }
    bt16_088("BT16-088") {
        PLAY_GATE: PromptRef (
            "Play 1 [Armadillomon] or [Patamon] from your hand without paying the cost, then return that Digimon to the hand at the end of your opponent's next turn?",
                "手札から[アルマジモン]か[パタモン]を1枚、コストを支払わず登場させ、次の相手のターン終了時にそのデジモンを手札に戻す？",
                "從手牌不需耗費消耗值登場1張「穿山獸」或「巴達獸」，在下一個對方回合結束時將該數碼寶貝放回手牌？",
                "从手牌不支付费用登场1张“犰狳兽”或“巴达兽”，当下个对方的回合结束时将该数码宝贝放回到手牌中？",
        ),
        SUSPEND_GATE: PromptRef (
            "Suspend this Tamer to gain 1 memory (and, if a DNA digivolution, ＜De-Digivolve 1＞ an opponent's Digimon)?",
                "このテイマーをレストさせることで、メモリー+1（ジョグレス進化ならさらに相手のデジモン1体を≪退化1≫）する？",
                "使此馴獸師休息，使記憶體 +1（若為合體進化，再對對方 1 隻數碼寶貝《退化1》）？",
                "将此驯兽师转换为休息状态，并使内存值+1（若进行了合步进化，再对对方 1 只数码宝贝《退化1》）？",
        ),
        DEDIGIV_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to ＜De-Digivolve 1＞",
                "≪退化1≫する相手のデジモンを1体選ぶ",
                "選擇要《退化1》的對方數碼寶貝 1 隻",
                "选择要《退化1》的对方数码宝贝 1 只",
        ),
    }
    bt16_089("BT16-089") {
        REDUCE_GATE: PromptRef (
            "Delete this Tamer to reduce the [Arukenimon]/[Mummymon]'s play cost by 3?",
                "このテイマーを消滅させ、[アルケニモン]/[マミーモン]の登場コストを-3する？",
                "消滅此馴獸師，使「亞基利獸」/「木乃伊獸」的登場消耗值 -3？",
                "消灭此驯兽师，使「阿剌克涅兽」/「木乃伊兽」的登场费用 -3？",
        ),
        PLAY_GATE: PromptRef (
            "Play 1 level 5 or lower Digimon card with [Myotismon] in its text from your trash without paying the cost (delete it at the next end of your opponent's turn)?",
                "自分のトラッシュから、「ヴァンデモン」の記述があるLv.5以下のデジモンカード1枚をコストを支払わずに登場させる（次の相手のターン終了時、そのデジモンを消滅させる）？",
                "從我方廢卡區中不需耗費消耗值登場 1 張有記載「吸血魔獸」且 Lv.5 以下的數碼寶貝卡（在下一個對方回合結束時，消滅該數碼寶貝）？",
                "从我方废弃区中不支付费用登场 1 张记述有“吸血魔兽”且等级不高于 Lv.5 的数码宝贝卡牌（当下个对方的回合结束时，消灭该数码宝贝）？",
        ),
    }
