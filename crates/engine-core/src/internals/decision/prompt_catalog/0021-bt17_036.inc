    bt17_036("BT17-036") {
        LEAVE_GATE: PromptRef (
            "Trash the top card of your security stack so this Digimon doesn't leave the battle area?",
                "セキュリティの上から1枚破棄して、このデジモンをバトルエリアから離れなくする？",
                "從我方安全區最上面廢除 1 張卡片，使此數碼寶貝不離開戰鬥區？",
                "丢弃我方安防区最上方的 1 张卡牌，使此数码宝贝不离开战斗区？",
        ),
        DIGIVOLVE_GATE: PromptRef (
            "Digivolve this Digimon into a Digimon card with [Pulsemon] in its text in your hand without paying the cost?",
                "このデジモンを、手札の「パルスモン」の記述があるデジモンカードにコストを支払わずに進化させる？",
                "讓此數碼寶貝不需耗費消耗值進化成手牌中有記載「脈衝獸」的數碼寶貝卡？",
                "让此数码宝贝不支付费用进化成手牌中记述有“脉冲兽”的数码宝贝卡牌？",
        ),
        DIGIVOLVE_PICK: PromptRef (
            "Choose the Digimon card with [Pulsemon] in its text in your hand to digivolve into",
                "進化先となる、手札の「パルスモン」の記述があるデジモンカードを選ぶ",
                "選擇要進化成的、手牌中有記載「脈衝獸」的數碼寶貝卡",
                "选择要进化成的、手牌中记述有“脉冲兽”的数码宝贝卡牌",
        ),
    }
    bt17_037("BT17-037") {
        COST_GATE: PromptRef (
            "Suspend 1 of your yellow Tamers to give 1 opponent's Digimon -3000 DP for the turn?",
                "自分の黄色のテイマー1体をレストさせて、相手のデジモン1体をこのターンDP-3000する？",
                "使我方1隻黃色馴獸師休息，使1隻對方數碼寶貝這個回合DP值-3000？",
                "将我方1张黄色驯兽师转换为休息状态，使1只对方数码宝贝本回合DP-3000？",
        ),
        SUSPEND_TAMER: PromptRef (
            "Choose 1 of your yellow Tamers to suspend (cost) to give 1 opponent's Digimon -3000 DP for the turn",
                "相手のデジモン1体をこのターンDP-3000するため、コストとしてレストさせる自分の黄色のテイマーを1体選ぶ",
                "選擇要作為費用使其休息的1隻我方黃色馴獸師，使1隻對方數碼寶貝這個回合DP值-3000",
                "选择要作为费用转换为休息状态的1张我方黄色驯兽师，使1只对方数码宝贝本回合DP-3000",
        ),
        DEBUFF_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to get -3000 DP for the turn",
                "このターンDP-3000する相手のデジモンを1体選ぶ",
                "選擇這個回合DP值-3000的對方數碼寶貝1隻",
                "选择本回合DP-3000的对方数码宝贝1只",
        ),
        PLACE_SEC_PICK: PromptRef (
            "Choose 1 [Marcus Damon] in your trash to place on top of your security stack",
                "自分のセキュリティの上に置く、自分のトラッシュの[大門大]を1枚選ぶ",
                "選擇 1 張要放到我方安全區上面的我方廢卡區「大門大」",
                "选择 1 张要放到我方安防区最上方的我方废弃区“大门大”",
        ),
    }
    bt17_038("BT17-038") {
        DEBUFF_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to get -6000 DP for the turn",
                "このターンDP-6000する相手のデジモンを1体選ぶ",
                "選擇對方 1 隻數碼寶貝在這個回合 DP值-6000",
                "选择对方 1 只数码宝贝在本回合 DP-6000",
        ),
        USE_PICK: PromptRef (
            "Choose 1 Option card from your hand with a use cost of 5 or less (yellow or with [Plug-In] in its name) to use without paying the cost",
                "自分の手札から、コストを支払わずに使用する名称に「プラグイン」を含むか黄の使用コスト5以下のオプションカード1枚を選ぶ",
                "選擇我方手牌中要不需耗費消耗值使用的 1 張名稱包含「外掛程式」或黃色、消耗值 5 以下的行動卡",
                "选择我方手牌中要不支付费用使用的 1 张名称中包含“插件”或黄色、费用不高于 5 的选项卡牌",
        ),
    }
    bt17_039("BT17-039") {
        PLAY_MARCUS_GATE: PromptRef (
            "Play 1 [Marcus Damon] from your hand without paying the cost?",
                "コストを支払わず手札の[大門大]を1枚登場させる？",
                "不需耗費消耗值，從我方手牌登場 1 張「大門大」？",
                "不支付费用，从手牌登场 1 张「大门大」？",
        ),
        PLAY_MARCUS_PICK: PromptRef (
            "Choose the [Marcus Damon] in your hand to play without paying the cost",
                "コストを支払わず登場させる[大門大]を選ぶ",
                "選擇要不需耗費消耗值登場的「大門大」",
                "选择要不支付费用登场的“大门大”",
        ),
        RETURN_TAMER_GATE: PromptRef (
            "Return 1 of your yellow Tamers to the hand so this Digimon doesn't leave the battle area?",
                "自分の黄色のテイマー1体を手札に戻して、このデジモンをバトルエリアから離れなくする？",
                "將我方 1 隻黃色馴獸師放回手牌，使此數碼寶貝不離開戰鬥區？",
                "将我方 1 张黄色驯兽师放回到手牌中，使此数码宝贝不离开战斗区？",
        ),
        RETURN_TAMER_PICK: PromptRef (
            "Choose 1 of your yellow Tamers to return to the hand",
                "手札に戻す自分の黄色のテイマーを1体選ぶ",
                "選擇要放回手牌的我方黃色馴獸師 1 隻",
                "选择要放回到手牌中的我方黄色驯兽师 1 张",
        ),
    }
    bt17_040("BT17-040") {
        SUSPEND_OPP: PromptRef (
            "Choose 1 of your opponent's Digimon to suspend",
                "レストさせる相手のデジモンを1体選ぶ",
                "選擇要使其休息的對方數碼寶貝",
                "选择要转换为休息状态的对方数码宝贝",
        ),
        DEBUFF_6000: PromptRef (
            "Choose 1 of your opponent's Digimon to give -6000 DP for the turn",
                "このターンの間DP-6000する相手のデジモンを1体選ぶ",
                "選擇1隻對方數碼寶貝，這個回合DP值-6000",
                "选择1只对方数码宝贝，本回合DP-6000",
        ),
        ATTACKER_PICK: PromptRef (
            "Choose 1 of your Digimon to attack an opponent's Digimon with",
                "相手のデジモンにアタックさせる自分のデジモンを1体選ぶ",
                "選擇要攻擊對方數碼寶貝的1隻我方數碼寶貝",
                "选择要攻击对方数码宝贝的1只我方数码宝贝",
        ),
        DEBUFF_8000: PromptRef (
            "Choose 1 of your opponent's Digimon to give -8000 DP for the turn",
                "このターンの間DP-8000する相手のデジモンを1体選ぶ",
                "選擇1隻對方數碼寶貝，這個回合DP值-8000",
                "选择1只对方数码宝贝，本回合DP-8000",
        ),
    }
    bt17_041("BT17-041") {
        PLAY_TAMER_GATE: PromptRef (
            "Play 1 Tamer card from your hand without paying the cost?",
                "自分の手札からテイマーカード1枚をコストを支払わずに登場させる？",
                "從我方手牌不需耗費消耗值登場 1 張馴獸師卡？",
                "从我方手牌不支付费用登场 1 张驯兽师卡牌？",
        ),
        DEBUFF_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to give -5000 DP per your Tamer for the turn",
                "このターンの間、自分のテイマー1体につきDP-5000する相手のデジモンを1体選ぶ",
                "選擇對方 1 隻數碼寶貝在這個回合，我方每有 1 隻馴獸師，其 DP值-5000",
                "选择对方 1 只数码宝贝在本回合，我方场上每存在 1 张驯兽师，其 DP-5000",
        ),
        SUSPEND_TAMERS_PICK: PromptRef (
            "Suspend up to 2 of your yellow Tamers (this Digimon gains ＜Security A. +1＞ for the turn for each one suspended by this effect)",
                "黄の自分のテイマー2体までをレストさせる（この効果でレストした1体ごとに、ターン終了まで、このデジモンは≪Sアタック+1≫を得る）",
                "使我方至多 2 隻黃色馴獸師休息（每有 1 隻以此效果休息的馴獸師，此數碼寶貝在這個回合獲得《S攻擊+1》）",
                "将我方最多 2 张黄色驯兽师转换为休息状态（通过此效果每有 1 张转换为休息状态的驯兽师，此数码宝贝在本回合获得《安防攻击+1》效果）",
        ),
    }
    bt17_042("BT17-042") {
        GROUP_ARGOMON: HeadingRef (
            "[Argomon]", "「アルゴモン」", "「阿爾戈獸」", "“阿耳戈兽”",
        ),
        GROUP_RHYTHM: HeadingRef (
            "[Rhythm]", "「リズム」", "「莉茲姆」", "“莉兹姆”",
        ),
        ADD_ARGOMON: PromptRef (
            "Add 1 revealed [Argomon] to your hand",
                "オープンしたカードから[アルゴモン]を1枚手札に加える",
                "從翻開的卡片中將 1 張「阿爾戈獸」加入手牌",
                "从翻开的卡牌中将 1 张“阿耳戈兽”加入手牌",
        ),
        ADD_RHYTHM: PromptRef (
            "Add 1 revealed [Rhythm] to your hand",
                "オープンしたカードから[リズム]を1枚手札に加える",
                "從翻開的卡片中將 1 張「莉茲姆」加入手牌",
                "从翻开的卡牌中将 1 张“莉兹姆”加入手牌",
        ),
    }
    bt17_043("BT17-043") {
        SUSPEND_OPP: PromptRef (
            "Suspend 1 of your opponent's Digimon?",
                "相手のデジモンを1体レストさせる？",
                "使 1 隻對方的數碼寶貝休息？",
                "将 1 只对方的数码宝贝转换为休息状态？",
        ),
        SUSPEND_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to suspend",
                "レストさせる相手のデジモンを1体選ぶ",
                "選擇要使其休息的對方數碼寶貝",
                "选择要转换为休息状态的对方数码宝贝",
        ),
    }
    bt17_044("BT17-044") {
        DV_GATE: PromptRef (
            "Digivolve this Digimon into [Eosmon] in your hand with the cost reduced by 3?",
                "このデジモンを、手札の[エオスモン]へ進化コスト-3で進化させる？",
                "將此數碼寶貝以耗費進化消耗值 -3 進化成我方手牌中的「厄俄斯獸」？",
                "将此数码宝贝以需支付的进化费用 -3 进化成我方手牌中的“厄俄斯兽”？",
        ),
        DV_TARGET_PICK: PromptRef (
            "Choose the [Eosmon] in your hand to digivolve into (cost reduced by 3)",
                "進化先となる手札の[エオスモン]を1枚選ぶ（コスト-3）",
                "選擇要進化成的我方手牌「厄俄斯獸」（耗費進化消耗值 -3）",
                "选择要进化成的我方手牌“厄俄斯兽”（需支付的进化费用 -3）",
        ),
    }
    bt17_045("BT17-045") {
        PLAY_RHYTHM_GATE: PromptRef (
            "Play 1 [Rhythm] from your hand without paying the cost?",
                "手札の[リズム]を1枚コストを支払わずに登場させる？",
                "從我方手牌，不需耗費消耗值登場 1 張「莉茲姆」？",
                "从我方手牌，不支付费用登场 1 张“莉兹姆”？",
        ),
    }
    bt17_046("BT17-046") {
        PLAY_TERRIER_GATE: PromptRef (
            "Play 1 [Terriermon] from your trash without paying the cost?",
                "トラッシュの[テリアモン]を1枚コストを支払わずに登場させる？",
                "從廢卡區不需耗費消耗值登場 1 張「大耳獸」？",
                "从废弃区不支付费用登场 1 张“梗犬兽”？",
        ),
    }
    bt17_047("BT17-047") {
        SUSPEND_OPP: PromptRef (
            "Choose 1 of your opponent's Digimon to suspend",
                "レストさせる相手のデジモンを1体選ぶ",
                "選擇要使其休息的對方 1 隻數碼寶貝",
                "选择要转换为休息状态的对方 1 只数码宝贝",
        ),
        UNSUSPEND_SELF_GATE: PromptRef (
            "Unsuspend this Digimon?",
                "このデジモンをアクティブにする？",
                "使此數碼寶貝置為活動狀態？",
                "使此数码宝贝转换为活跃状态？",
        ),
    }
    bt17_048("BT17-048") {
        SUSPEND_TAMERS_PICK: PromptRef (
            "Choose up to 5 Tamers to suspend (reduce this digivolution's cost by 1 for each)",
                "レストさせるテイマーを5体まで選ぶ（この効果でレストした1体ごとに進化コスト-1）",
                "選擇至多 5 隻要使其休息的馴獸師（每有 1 隻以此效果休息，進化消耗值-1）",
                "选择最多 5 张要转换为休息状态的驯兽师（通过此效果每有 1 张转换为休息状态，进化费用-1）",
        ),
        EOA_UNSUSPEND_GATE: PromptRef (
            "Suspend 1 of your [Rhythm] to unsuspend this Digimon?",
                "自分の[リズム]を1体レストさせて、このデジモンをアクティブにする？",
                "使我方 1 隻「莉茲姆」休息，並將此數碼寶貝置為活動狀態？",
                "将我方 1 只“莉兹姆”转换为休息状态，并将此数码宝贝转换为活跃状态？",
        ),
        EOA_RHYTHM_PICK: PromptRef (
            "Choose 1 of your [Rhythm] to suspend (the cost)",
                "コストとしてレストさせる自分の[リズム]を1体選ぶ",
                "選擇要作為費用使其休息的我方「莉茲姆」",
                "选择要作为费用转换为休息状态的我方“莉兹姆”",
        ),
        PLAY_LV6_GATE: PromptRef (
            "Play 1 level 6 [Argomon] from your hand without paying the cost?",
                "手札からLv.6の[アルゴモン]を1枚コストを支払わずに登場させる？",
                "從我方手牌，不需耗費消耗值登場 1 張 Lv.6「阿爾戈獸」？",
                "从我方手牌，不支付费用登场 1 张 Lv.6“阿耳戈兽”？",
        ),
    }
    bt17_049("BT17-049") {
        PLAY_TRASH_GATE: PromptRef (
            "Play 1 level 3 green or yellow Digimon from your trash without paying the cost?",
                "トラッシュからLv.3の緑か黄のデジモンカードを1枚コストを支払わずに登場させる？",
                "從廢卡區不需耗費消耗值登場 1 張 Lv.3 綠色或黃色數碼寶貝？",
                "从废弃区不支付费用登场 1 张 Lv.3 绿色或黄色数码宝贝？",
        ),
        EOA_GATE: PromptRef (
            "Delete 1 of your other suspended Digimon to then optionally play 1 level 3 Digimon card with the [Beast] trait from your trash without paying the cost?",
                "他の自分のレスト状態のデジモンを1体消滅させて、自分のトラッシュから特徴に[獣型]を持つLv.3のデジモンカード1枚をコストを支払わずに登場させることができる？",
                "消滅我方1隻其他休息狀態的數碼寶貝，從我方廢卡區中可不需耗費消耗值登場1張擁有「獸型」特徵Lv.3的數碼寶貝卡？",
                "消灭我方另1只休息状态的数码宝贝，并可以从我方废弃区中不支付费用登场1张拥有“兽型”特征的Lv.3数码宝贝卡牌？",
        ),
        EOA_DELETE_PICK: PromptRef (
            "Choose 1 of your other suspended Digimon to delete (the cost)",
                "コストとして消滅させる他の自分のレスト状態のデジモンを1体選ぶ",
                "選擇要作為費用消滅的我方其他休息狀態的數碼寶貝",
                "选择要作为费用消灭的我方其他处于休息状态的数码宝贝",
        ),
        EOA_PLAY_PICK: PromptRef (
            "Choose 1 level 3 Digimon card with the [Beast] trait in your trash to play without paying the cost",
                "コストを支払わずに登場させる自分のトラッシュの特徴に[獣型]を持つLv.3のデジモンカードを1枚選ぶ",
                "選擇要不需耗費消耗值登場的我方廢卡區中擁有「獸型」特徵Lv.3的數碼寶貝卡",
                "选择要不支付费用登场的我方废弃区中拥有“兽型”特征的Lv.3数码宝贝卡牌",
        ),
    }
    bt17_050("BT17-050") {
        MAIN_GATE: PromptRef (
            "Pay 4 cost and place this card as 1 of your level 5 or higher Digimon's bottom digivolution card to optionally suspend 1 of your opponent's Digimon and attack an opponent's Digimon with that Digimon?",
                "4コスト支払い、このカードをLv.5以上の自分のデジモン1体の進化元の下に置く（相手のデジモン1体をレストさせ、置いたデジモンで相手のデジモンにアタックできる）？",
                "耗費消耗值 4，將這張卡片放置在我方 1 隻 Lv.5 以上數碼寶貝的進化元下面（可使對方 1 隻數碼寶貝休息，並使用放置的數碼寶貝攻擊對方數碼寶貝）？",
                "支付 4 费用，将此卡牌置于我方 1 只 Lv.5 或更高等级数码宝贝的进化源最下方（可将对方 1 只数码宝贝转换为休息状态，且用被放置了此卡牌的数码宝贝攻击对方数码宝贝）？",
        ),
        MAIN_HOST: PromptRef (
            "Choose 1 of your level 5 or higher Digimon to place this card as its bottom digivolution card",
                "このカードを進化元の下に置くLv.5以上の自分のデジモン1体を選ぶ",
                "選擇要將這張卡片放置在其進化元下面的我方 1 隻 Lv.5 以上數碼寶貝",
                "选择要将此卡牌置于其进化源最下方的我方 1 只 Lv.5 或更高等级数码宝贝",
        ),
        SUSPEND_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to suspend and attack an opponent's Digimon with the Digimon this card was placed under",
                "レストさせる相手のデジモン1体を選ぶ（置いたデジモンで相手のデジモンにアタックする）",
                "選擇要使其休息的對方 1 隻數碼寶貝，並使用放置的數碼寶貝攻擊對方數碼寶貝",
                "选择要转换为休息状态的对方 1 只数码宝贝，并用被放置了此卡牌的数码宝贝攻击对方数码宝贝",
        ),
        PLAY_PARASITEMON_GATE: PromptRef (
            "Play 1 [Parasitemon] from this Digimon's digivolution cards without paying the cost?",
                "このデジモンの進化元から[パラサイモン]を1枚コストを支払わず登場させる？",
                "從此數碼寶貝的進化元中，不需耗費消耗值登場 1 張「寄生蟲獸」？",
                "从此数码宝贝的进化源中，不支付费用登场 1 张「寄生兽」？",
        ),
        PLAY_PARASITEMON_PICK: PromptRef (
            "Choose 1 [Parasitemon] from this Digimon's digivolution cards to play without paying the cost",
                "このデジモンの進化元から、コストを支払わずに登場させる「パラサイモン」1枚を選ぶ",
                "選擇此數碼寶貝的進化元中要不需耗費消耗值登場的 1 張「寄生蟲獸」",
                "选择此数码宝贝的进化源中要不支付费用登场的 1 张“寄生兽”",
        ),
    }
    bt17_051("BT17-051") {
        PLACE_ARGOMON_PICK: PromptRef (
            "Place up to 4 level 5 or lower [Argomon] from your trash as this Digimon's bottom digivolution cards",
                "自分のトラッシュからLv.5以下の[アルゴモン]を4枚まで、このデジモンの進化元の下に置く",
                "從我方廢卡區將至多 4 張 Lv.5以下的「阿爾戈獸」放置在此數碼寶貝的進化元下面",
                "从我方废弃区将最多 4 张等级不高于Lv.5的“阿耳戈兽”置于此数码宝贝的进化源最下方",
        ),
        DELETE_LEVEL_PICK: PromptRef (
            "Delete your opponent's Digimon whose levels add up to the maximum or less (base maximum 4; +1 for every 2 [Argomon] in this Digimon's digivolution cards)",
                "Lv.合計が上限以下になる相手のデジモンを消滅させる（基本上限4、このデジモンの進化元の「アルゴモン」2枚ごとに上限+1）",
                "消滅對方數碼寶貝（Lv.合計至多為上限；基本上限4，此數碼寶貝的進化元中每有2張「阿爾戈獸」，上限+1）",
                "消灭对方数码宝贝（Lv.数值合计最高为上限；基本上限4，此数码宝贝的进化源中每存在2张“阿耳戈兽”，上限+1）",
        ),
    }
    bt17_053("BT17-053") {
        DIGIVOLVE_GATE: PromptRef (
            "Digivolve this Digimon into [Infermon] in your hand, ignoring digivolution requirements and without paying the cost?",
                "このデジモンを手札の「インフェルモン」に進化条件を無視してコストを支払わずに進化させる？",
                "無視進化條件，不需耗費消耗值將此數碼寶貝進化成手牌中的「地獄使者獸」？",
                "无视进化条件，不支付费用将此数码宝贝进化成手牌中的“地狱使者兽”？",
        ),
        DIGIVOLVE_PICK: PromptRef (
            "Choose the [Infermon] in your hand to digivolve into",
                "進化先となる、手札の[インフェルモン]を選ぶ",
                "選擇要進化成的、手牌中的「地獄使者獸」",
                "选择要进化成的、手牌中的「地狱使者兽」",
        ),
        TOKEN_GATE: PromptRef (
            "Play 1 [Diaboromon] Token without paying the cost?",
                "[ディアボロモン]トークンをコストを支払わず1体登場させる？",
                "不需耗費消耗值登場 1 隻「超惡魔獸」指示物？",
                "不支付费用登场 1 只「超恶魔兽」替代卡？",
        ),
    }
    bt17_055("BT17-055") {
        DEDIGIVOLVE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to ＜De-Digivolve 1＞",
                "≪退化1≫させる相手のデジモンを1体選ぶ",
                "選擇要《退化1》的對方數碼寶貝 1 隻",
                "选择要《退化1》的对方数码宝贝 1 只",
        ),
        CANT_ATTACK_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with a play cost of 8 or less that can't attack players until the end of your opponent's turn",
                "相手のターン終了までプレイヤーにアタックできなくする、登場コスト8以下の相手のデジモンを1体選ぶ",
                "選擇1隻登場消耗值8以下的對方數碼寶貝，使其在對方回合結束前無法攻擊玩家",
                "选择1只登场费用不高于8的对方数码宝贝，使其直到对方的回合结束为止无法攻击玩家",
        ),
    }
    bt17_056("BT17-056") {
        GROUP_PARASITE_OR_BLACK_LE5: HeadingRef (
            "[Parasitemon] or 1 level 5 or lower black Digimon card",
                "「パラサイモン」か黒のLv.5以下のデジモンカード",
                "「寄生蟲獸」或黑色Lv.5以下的數碼寶貝卡",
                "“寄生兽”或等级不高于Lv.5的黑色数码宝贝卡牌",
        ),
        PLACE_PICK: PromptRef (
            "Choose 1 revealed [Parasitemon] or level 5 or lower black Digimon card to place as this Digimon's bottom digivolution card",
                "オープンしたカードから、「パラサイモン」か黒のLv.5以下のデジモンカード1枚をこのデジモンの進化元の下に置く",
                "選擇翻開的 1 張「寄生蟲獸」或黑色 Lv.5 以下的數碼寶貝卡，放置在此數碼寶貝的進化元下面",
                "选择翻开的 1 张“寄生兽”或等级不高于 Lv.5 的黑色数码宝贝卡牌，置于此数码宝贝的进化源最下方",
        ),
        DIGIVOLVE_GATE: PromptRef (
            "Digivolve this Digimon into [GroundLocomon] in your hand without paying the cost?",
                "このデジモンを、手札の[グランドロコモン]にコストを支払わず進化する？",
                "不需耗費消耗值，使此數碼寶貝進化成手牌中的「超級火車獸」？",
                "不支付费用，使此数码宝贝进化成手牌中的「大火车头兽」？",
        ),
        DIGIVOLVE_PICK: PromptRef (
            "Choose the [GroundLocomon] in your hand to digivolve into",
                "進化先となる、手札の[グランドロコモン]を選ぶ",
                "選擇要進化成的、手牌中的「超級火車獸」",
                "选择要进化成的、手牌中的「大火车头兽」",
        ),
    }
    bt17_057("BT17-057") {
        PLACE_GATE: PromptRef (
            "Place 1 [Cyborg] or [SoC] trait card from your trash as this Digimon's bottom digivolution card to delete up to 7 play cost's worth of opponent Digimon?",
                "自分のトラッシュの特徴に[サイボーグ型]/[SoC]を持つカードを1枚、このデジモンの進化元の下に置いて、相手のデジモンを登場コスト合計7まで消滅させる？",
                "將我方廢卡區 1 張擁有「生化型」/「SoC」特徵的卡片放置在此數碼寶貝進化元下面，消滅登場消耗值合計7以內的對方數碼寶貝？",
                "将我方废弃区 1 张拥有“改造型”/“SoC”特征的卡牌置于此数码宝贝进化源最下方，消灭登场费用合计最多为7的对方数码宝贝？",
        ),
        PLACE_PICK: PromptRef (
            "Choose the [Cyborg]/[SoC] trait card in your trash to place as the bottom digivolution card",
                "このデジモンの進化元の下に置く、自分のトラッシュの特徴に[サイボーグ型]/[SoC]を持つカードを選ぶ",
                "選擇要放置在此數碼寶貝進化元下面的、我方廢卡區中擁有「生化型」/「SoC」特徵的卡片",
                "选择要置于此数码宝贝进化源最下方的、我方废弃区中拥有“改造型”/“SoC”特征的卡牌",
        ),
        DELETE_SUM: PromptRef (
            "Choose your opponent's Digimon to delete (total play cost up to 7)",
                "消滅させる相手のデジモンを選ぶ（登場コストの合計7まで）",
                "選擇要消滅的對方數碼寶貝（登場消耗值合計7以內）",
                "选择要消灭的对方数码宝贝（登场费用合计最多为7）",
        ),
        PREVENT_GATE: PromptRef (
            "Trash 2 cards with the [Cyborg], [Machine] or [SoC] trait in this Digimon's digivolution cards to prevent it from leaving the battle area?",
                "このデジモンの進化元の特徴に[サイボーグ型]/[マシーン型]/[SoC]を持つカードを2枚破棄して、バトルエリアを離れるのを防ぐ？",
                "廢除此數碼寶貝進化元中 2 張擁有「生化型」/「機械型」/「SoC」特徵的卡片，使其不離開戰鬥區？",
                "丢弃此数码宝贝进化源中 2 张拥有“改造型”/“机械型”/“SoC”特征的卡牌，使其不离开战斗区？",
        ),
        PREVENT_PICK: PromptRef (
            "Choose 2 cards with the [Cyborg], [Machine] or [SoC] trait in this Digimon's digivolution cards to trash",
                "破棄する、このデジモンの進化元の特徴に[サイボーグ型]/[マシーン型]/[SoC]を持つカードを2枚選ぶ",
                "選擇要廢除的、此數碼寶貝進化元中 2 張擁有「生化型」/「機械型」/「SoC」特徵的卡片",
                "选择要丢弃的、此数码宝贝进化源中 2 张拥有“改造型”/“机械型”/“SoC”特征的卡牌",
        ),
    }
    bt17_058("BT17-058") {
        GROUP_BLACK_LE5: HeadingRef (
            "level 5 or lower black Digimon card",
                "黒のLv.5以下のデジモンカード",
                "黑色Lv.5以下的數碼寶貝卡",
                "等级不高于Lv.5的黑色数码宝贝卡牌",
        ),
        PLACE_PICK: PromptRef (
            "Choose 1 revealed level 5 or lower black Digimon to place as this Digimon's bottom digivolution card",
                "オープンしたLv.5以下の黒のデジモンを1枚、このデジモンの一番下の進化元として置く",
                "選擇翻開的 1 張Lv.5以下黑色數碼寶貝置於此數碼寶貝進化元最下面",
                "选择翻开的 1 张等级不高于Lv.5的黑色数码宝贝置于此数码宝贝进化源最下方",
        ),
        PLAY_GATE: PromptRef (
            "Play 1 level 5 or lower Digimon card with the [Machine] trait from this Digimon's digivolution cards without paying the cost?",
                "このデジモンの進化元から、Lv.5以下の特徴に[マシーン型]を持つデジモンカードを1枚コストを支払わず登場させる？",
                "從此數碼寶貝的進化元，不需耗費消耗值登場 1 張Lv.5以下擁有「機械型」特徵的數碼寶貝卡？",
                "从此数码宝贝的进化源，不支付费用登场 1 张等级不高于Lv.5的拥有“机械型”特征的数码宝贝卡牌？",
        ),
        PLAY_PICK: PromptRef (
            "Choose the level 5 or lower Digimon card with the [Machine] trait in the digivolution cards to play",
                "登場させる、進化元のLv.5以下の特徴に[マシーン型]を持つデジモンカードを選ぶ",
                "選擇要登場的、進化元中Lv.5以下擁有「機械型」特徵的數碼寶貝卡",
                "选择要登场的、进化源中等级不高于Lv.5的拥有“机械型”特征的数码宝贝卡牌",
        ),
    }
    bt17_059("BT17-059") {
        COST_GATE: PromptRef (
            "Place 1 [Doomsday Clock] from your hand or trash as this Digimon's bottom digivolution card (you may then play 2 [Diaboromon] Tokens without paying the cost)?",
                "自分の手札かトラッシュから「終末のトケイ」1枚をこのデジモンの進化元の下に置く（その後、「ディアボロモン」のトークン2体をコストを支払わずに登場できる）？",
                "從我方手牌或廢卡區將 1 張「終末之鐘」放置在此數碼寶貝的進化元下面（之後可不需耗費消耗值登場 2 隻「超惡魔獸」指示物）？",
                "从我方手牌或废弃区将 1 张“末日之钟”置于此数码宝贝的进化源最下方（此后可不支付费用登场 2 只“超恶魔兽”替代卡）？",
        ),
        COST_PICK: PromptRef (
            "Choose 1 [Doomsday Clock] from your hand or trash to place as this Digimon's bottom digivolution card",
                "自分の手札かトラッシュから、このデジモンの進化元の下に置く「終末のトケイ」1枚を選ぶ",
                "選擇我方手牌或廢卡區中要放置在此數碼寶貝的進化元下面的 1 張「終末之鐘」",
                "选择我方手牌或废弃区中要置于此数码宝贝的进化源最下方的 1 张“末日之钟”",
        ),
        TOKEN_GATE: PromptRef (
            "Play 2 [Diaboromon] Tokens without paying the cost?",
                "[ディアボロモン]トークンをコストを支払わず2体登場させる？",
                "不需耗費消耗值登場 2 隻「超惡魔獸」指示物？",
                "不支付费用登场 2 只「超恶魔兽」替代卡？",
        ),
        SWITCH_GATE: PromptRef (
            "Switch the attack target to 1 of your Digimon with [Diaboromon] in its name?",
                "アタックの対象を、名称に「ディアボロモン」を含む自分のデジモン1体に変更する？",
                "將攻擊對象變為我方 1 隻名稱包含「超惡魔獸」的數碼寶貝？",
                "将攻击目标改为我方 1 只名称中包含“超恶魔兽”的数码宝贝？",
        ),
        SWITCH_PICK: PromptRef (
            "Choose 1 of your Digimon with [Diaboromon] in its name to become the new attack target",
                "新しいアタックの対象となる、名称に「ディアボロモン」を含む自分のデジモン1体を選ぶ",
                "選擇成為新攻擊對象的我方 1 隻名稱包含「超惡魔獸」的數碼寶貝",
                "选择成为新攻击目标的我方 1 只名称中包含“超恶魔兽”的数码宝贝",
        ),
    }
    bt17_060("BT17-060") {
        RETURN_MASS: PromptRef (
            "Choose up to 13 cards with the [Unidentified] trait or [Diaboromon] in their texts in your trash to place at the bottom of your deck (−1 play cost each)",
                "デッキの下に置く、自分のトラッシュの特徴に「種族不明」を持つか「ディアボロモン」の記述があるカードを13枚まで選ぶ（1枚につき登場コスト-1）",
                "選擇至多 13 張我方廢卡區中擁有「種族不明」特徵或有記載「超惡魔獸」的卡片放置在卡組下面（每張登場消耗值-1）",
                "选择最多 13 张我方废弃区中拥有“种族不明”特征或记述有“超恶魔兽”的卡牌置于卡组最下方（每张登场费用-1）",
        ),
        DELETE_SUM: PromptRef (
            "Choose your opponent's Digimon to delete (total play cost up to 15)",
                "消滅させる相手のデジモンを選ぶ（登場コストの合計15まで）",
                "選擇要消滅的對方數碼寶貝（登場消耗值合計15以內）",
                "选择要消灭的对方数码宝贝（登场费用合计最多为15）",
        ),
    }
    bt17_061("BT17-061") {
        COST_GATE: PromptRef (
            "Delete 1 of your other Digimon to delete 1 of your opponent's level 4 or lower Digimon?",
                "自分の他のデジモンを1体消滅させて、相手のLv.4以下のデジモンを1体消滅させる？",
                "消滅 1 隻我方其他數碼寶貝，以消滅 1 隻對方Lv.4以下的數碼寶貝？",
                "消灭 1 只我方其他数码宝贝，以消灭 1 只对方等级不高于Lv.4的数码宝贝？",
        ),
        SACRIFICE_PICK: PromptRef (
            "Choose 1 of your other Digimon to delete (the cost)",
                "コストとして消滅させる自分の他のデジモンを1体選ぶ",
                "選擇要消滅的 1 隻我方其他數碼寶貝（作為費用）",
                "选择要消灭的 1 只我方其他数码宝贝（作为费用）",
        ),
        TARGET_PICK: PromptRef (
            "Choose 1 of your opponent's level 4 or lower Digimon to delete",
                "消滅させる相手のLv.4以下のデジモンを1体選ぶ",
                "選擇要消滅的 1 隻對方Lv.4以下的數碼寶貝",
                "选择要消灭的 1 只对方等级不高于Lv.4的数码宝贝",
        ),
    }
    bt17_062("BT17-062") {
        DIGIVOLVE_GATE: PromptRef (
            "Digivolve this Digimon into [Dorugoramon] in your hand for a digivolution cost of 4, ignoring its digivolution requirements?",
                "このデジモンを手札の「ドルゴラモン」に進化条件を無視して進化コスト4で進化させる？",
                "無視進化條件耗費進化消耗值 4，將此數碼寶貝進化成手牌中的「多路戰龍獸」？",
                "无视进化条件支付 4 费用，将此数码宝贝进化成手牌中的“多路战龙兽”？",
        ),
        DIGIVOLVE_PICK: PromptRef (
            "Choose the [Dorugoramon] in your hand to digivolve into",
                "進化先となる、手札の[ドルゴラモン]を選ぶ",
                "選擇要進化成的、手牌中的「多路戰龍獸」",
                "选择要进化成的、手牌中的「多路战龙兽」",
        ),
    }
    bt17_063("BT17-063") {
        DRAW_TRASH_PROMPT: PromptRef (
            "After ＜Draw 1＞, choose 1 card in your hand to trash",
                "≪1ドロー≫の後、破棄する手札を1枚選ぶ",
                "《1抽》後，選擇要廢除的 1 張手牌",
                "《抽1张卡》后，选择要丢弃的 1 张手牌",
        ),
        DIGIVOLVE_PICK: PromptRef (
            "Choose the [Murmukusmon] in your hand to digivolve into for a digivolution cost of 2, ignoring digivolution requirements",
                "進化条件を無視して進化コスト2で進化する、手札の[ムルムクスモン]を選ぶ",
                "選擇要無視進化條件、耗費進化消耗值2進化成的手牌中的「梅路梅克斯獸」",
                "选择要无视进化条件、支付2费用进化成的手牌中的“毛莫兽”",
        ),
    }
    bt17_064("BT17-064") {
        TRASH_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to trash its bottom 2 digivolution cards",
                "一番下の進化元を2枚破棄する相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝，廢除其最下面的2張進化元",
                "选择 1 只对方数码宝贝，丢弃其最下方的2张进化源",
        ),
    }
    bt17_065("BT17-065") {
        TRASH_PREVENT: PromptRef (
            "Digivolve your [Dorugamon] into this [DexDorugamon] in the trash without paying the cost to prevent its deletion?",
                "自分の「ドルガモン」をトラッシュのこの「デクスドルガモン」にコストを支払わずに進化させ、消滅させない？",
                "將我方「多路加獸」不需耗費消耗值進化成廢卡區的此「死亡多路加獸」，防止其消滅？",
                "将我方“多路加兽”不支付费用进化成废弃区的此“死X多路加兽”，防止其消灭？",
        ),
        HAND_TRASH_PICK: PromptRef (
            "Choose 1 card in your hand to trash",
                "破棄する手札を1枚選ぶ",
                "選擇要廢除的 1 張手牌",
                "选择要丢弃的 1 张手牌",
        ),
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with a play cost of 4 or less to delete",
                "消滅させる、登場コスト4以下の相手のデジモンを1体選ぶ",
                "選擇要消滅的對方 1 隻登場消耗值 4 以下的數碼寶貝",
                "选择要消灭的对方 1 只登场费用不高于 4 的数码宝贝",
        ),
    }
    bt17_066("BT17-066") {
        PLAY_GATE: PromptRef (
            "Play 1 level 3 purple or yellow Digimon card from your hand without paying the cost?",
                "自分の手札から紫か黄のLv.3のデジモンカードを1枚、コストを支払わずに登場させる？",
                "從我方手牌，不需耗費消耗值登場 1 張紫色或黃色 Lv.3數碼寶貝卡？",
                "从我方手牌，不支付费用登场 1 张 Lv.3的紫色或黄色数码宝贝卡牌？",
        ),
    }
    bt17_067("BT17-067") {
        TRASH_PREVENT: PromptRef (
            "Digivolve your [DoruGreymon] into this [DexDoruGreymon] in the trash for free to prevent its deletion?",
                "トラッシュのこの[デクスドルグレモン]に[ドルグレモン]をコストを支払わず進化させ、消滅させない？",
                "讓我方「多路龍獸」不需耗費消耗值進化成廢卡區的此「死亡多路龍獸」，防止其消滅？",
                "让我方“多路暴龙兽”不支付费用进化成废弃区的此“死X多路暴龙兽”，防止其消灭？",
        ),
        HAND_TRASH_PICK: PromptRef (
            "Trash 1 card from your hand",
                "手札を1枚破棄する",
                "從手牌廢除 1 張卡",
                "从手牌丢弃 1 张卡",
        ),
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with a play cost of 6 or less to delete",
                "消滅させる登場コスト6以下の相手のデジモンを1体選ぶ",
                "選擇要消滅的 1 隻登場消耗值6以下的對方數碼寶貝",
                "选择要消灭的 1 只登场费用不高于6的对方数码宝贝",
        ),
        INH_GATE: PromptRef (
            "Choose 1 of your Digimon to delete (and delete 1 opponent's Digimon of equal or lower level)?",
                "自分のデジモンを1体選び消滅させる（選んだデジモンのLv.以下の相手のデジモンも1体消滅）？",
                "選擇消滅 1 隻我方數碼寶貝（並消滅 1 隻Lv.不高於該數碼寶貝的對方數碼寶貝）？",
                "选择消灭 1 只我方数码宝贝（并消灭 1 只等级不高于该数码宝贝Lv.数值的对方数码宝贝）？",
        ),
        INH_OWN_PICK: PromptRef (
            "Choose 1 of your Digimon to delete",
                "消滅させる自分のデジモンを1体選ぶ",
                "選擇要消滅的 1 隻我方數碼寶貝",
                "选择要消灭的 1 只我方数码宝贝",
        ),
        INH_OPP_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon (level ≤ your chosen Digimon) to delete",
                "消滅させる相手のデジモン（選んだデジモンのLv.以下）を1体選ぶ",
                "選擇要消滅的 1 隻對方數碼寶貝（Lv.不高於我方選擇的數碼寶貝）",
                "选择要消灭的 1 只对方数码宝贝（等级不高于我方选择的数码宝贝Lv.数值）",
        ),
    }
    bt17_068("BT17-068") {
        REDUCE_GATE: PromptRef (
            "Return 1 [Apocalymon] from your trash to the deck bottom to reduce the play cost by 3?",
                "自分のトラッシュの「アポカリモン」1枚をデッキの下に戻し、登場コストを3減らす？",
                "將我方廢卡區中 1 張「啟示錄獸」放回卡組下面，使登場消耗值 -3？",
                "将我方废弃区中 1 张“启示录兽”放回到卡组最下方，使登场费用 -3？",
        ),
        PLAY_GATE: PromptRef (
            "Play 1 [Gulfmon] or 1 level 6 Digimon card with the [Dark Masters] trait from your hand or trash without paying the cost?",
                "自分の手札かトラッシュから「ガルフモン」か特徴に「ダークマスターズ」を持つLv.6のデジモンカード1枚をコストを支払わずに登場させる？",
                "從我方手牌或廢卡區不需耗費消耗值登場 1 張「深淵獸」或擁有「黑暗四天王」特徵的 Lv.6 數碼寶貝卡？",
                "从我方手牌或废弃区不支付费用登场 1 张“深渊兽”或拥有“黑暗四天王”特征的 Lv.6 数码宝贝卡牌？",
        ),
        PLACE_GATE: PromptRef (
            "Place 1 level 5 or lower card with [Dark Masters] in its text from your trash as this Digimon's bottom digivolution card to give this Digimon +2000 DP for the turn?",
                "自分のトラッシュから「ダークマスターズ」の記述があるLv.5以下のカード1枚をこのデジモンの進化元の下に置いて、ターン終了までこのデジモンをDP+2000する？",
                "從我方廢卡區將 1 張有記載「黑暗四天王」的 Lv.5 以下卡片放置在此數碼寶貝的進化元下面，使此數碼寶貝在這個回合 DP值+2000？",
                "从我方废弃区将 1 张记述有“黑暗四天王”且等级不高于 Lv.5 的卡牌置于此数码宝贝的进化源最下方，使此数码宝贝在本回合 DP+2000？",
        ),
        PLACE_PICK: PromptRef (
            "Choose 1 level 5 or lower card with [Dark Masters] in its text in your trash to place as this Digimon's bottom digivolution card",
                "自分のトラッシュから、このデジモンの進化元の下に置く「ダークマスターズ」の記述があるLv.5以下のカード1枚を選ぶ",
                "選擇我方廢卡區中要放置在此數碼寶貝的進化元下面的 1 張有記載「黑暗四天王」的 Lv.5 以下卡片",
                "选择我方废弃区中要置于此数码宝贝的进化源最下方的 1 张记述有“黑暗四天王”且等级不高于 Lv.5 的卡牌",
        ),
        RETURN_COST_PICK: PromptRef (
            "Choose 1 [Apocalymon] in your trash to return to the bottom of your deck",
             "デッキの下に戻す自分のトラッシュの「アポカリモン」1枚を選ぶ",
             "選擇我方廢卡區中要放回卡組下面的 1 張「啟示錄獸」",
             "选择我方废弃区中要放回到卡组最下方的 1 张“启示录兽”",
        ),
    }
    bt17_069("BT17-069") {
        PLAY_GATE: PromptRef (
            "Play 1 [Fenriloogamon] or [Kazuchimon] from your trash without paying the cost (return that Digimon to the hand at the next end of your opponent’s turn)?",
                "自分のトラッシュから[フェンリルガモン]か[カヅチモン]を1枚コストを支払わずに登場させる？（次の相手のターン終了時に手札に戻す）",
                "從我方廢卡區，不需耗費消耗值登場 1 張「芬里爾狼獸」或「建御雷獸」？（在下一個對方回合結束時放回手牌）",
                "从我方废弃区，不支付费用登场 1 张“芬里尔魔狼兽”或“建御雷兽”？（当下个对方的回合结束时放回到手牌中）",
        ),
        PLAY_PICK: PromptRef (
            "Choose the [Fenriloogamon] or [Kazuchimon] in your trash to play without paying the cost",
                "登場させるトラッシュの[フェンリルガモン]か[カヅチモン]を選ぶ",
                "選擇要不需耗費消耗值登場的、我方廢卡區的「芬里爾狼獸」或「建御雷獸」",
                "选择要不支付费用登场的、我方废弃区的“芬里尔魔狼兽”或“建御雷兽”",
        ),
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with 10000 DP or less to delete",
                "消滅させるDP10000以下の相手のデジモンを1体選ぶ",
                "選擇要消滅的 DP值10000以下的對方數碼寶貝 1 隻",
                "选择要消灭的 DP不高于10000的对方数码宝贝 1 只",
        ),
    }
    bt17_070("BT17-070") {
        PLACE_GATE: PromptRef (
            "Place 1 level 5 card with [Dark Masters] in its text from your hand or trash as this Digimon's bottom digivolution card to delete an opponent's level 5 or lower Digimon?",
                "手札かトラッシュから「ダークマスターズ」の記述があるLv.5カードをこのデジモンの進化元の一番下に置き、相手のLv.5以下のデジモンを1体消滅させる？",
                "從我方手牌或廢卡區將 1 張有記載“黑暗四天王”的 Lv.5 卡牌置於此數碼寶貝的進化元最下面，消滅 1 隻對方 Lv.5 以下數碼寶貝？",
                "从我方手牌或废弃区将 1 张记述有“黑暗四天王”的 Lv.5 卡牌置于此数码宝贝的进化源最下方，消灭 1 只对方 等级不高于Lv.5的数码宝贝？",
        ),
        PLACE_PICK: PromptRef (
            "Choose a level 5 card with [Dark Masters] in its text to place as this Digimon's bottom digivolution card",
                "このデジモンの進化元の一番下に置く「ダークマスターズ」の記述があるLv.5カードを1枚選ぶ",
                "選擇要置於此數碼寶貝的進化元最下面的有記載“黑暗四天王”的 Lv.5 卡牌",
                "选择要置于此数码宝贝的进化源最下方的记述有“黑暗四天王”的 Lv.5 卡牌",
        ),
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's level 5 or lower Digimon to delete",
                "消滅させる相手のLv.5以下のデジモンを1体選ぶ",
                "選擇要消滅的 1 隻對方 Lv.5 以下數碼寶貝",
                "选择要消灭的 1 只对方 等级不高于Lv.5的数码宝贝",
        ),
        UNSUSPEND_GATE: PromptRef (
            "Return 7 cards from your opponent's trash to the deck bottom to unsuspend this Digimon?",
                "相手のトラッシュから7枚をデッキの下に戻し、このデジモンをアクティブにする？",
                "將對方廢卡區 7 張放回卡組下面，使此數碼寶貝置為活動狀態？",
                "将对方废弃区 7 张放回卡组最下方，使此数码宝贝转换为活跃状态？",
        ),
        RETURN_SEVEN_PICK: PromptRef (
            "Choose 7 cards from your opponent's trash to return to the bottom of their deck", "デッキの下に戻す相手のトラッシュのカード7枚を選ぶ", "選擇對方廢卡區的 7 張卡片放回其卡組下面", "选择对方废弃区的 7 张卡牌放回其卡组最下方",
        ),
    }
    bt17_071("BT17-071") {
        DELETE_GATE: PromptRef (
            "Delete 1 of your other Digimon to optionally play 1 [Ornismon] from your trash without paying the cost?",
                "他の自分のデジモン1体を消滅させる（その後、自分のトラッシュから「オニスモン」1枚をコストを支払わずに登場できる）？",
                "消滅我方 1 隻其他數碼寶貝（之後可從我方廢卡區不需耗費消耗值登場 1 張「奧尼斯獸」）？",
                "消灭我方另 1 只数码宝贝（此后可从我方废弃区不支付费用登场 1 张“奥尼斯兽”）？",
        ),
        DELETE_OWN_PICK: PromptRef (
            "Choose 1 of your other Digimon to delete",
                "消滅させる他の自分のデジモンを1体選ぶ",
                "選擇要消滅的我方 1 隻其他數碼寶貝",
                "选择要消灭的我方另 1 只数码宝贝",
        ),
        REACTOR_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon (level ≤ the deleted Digimon) to delete",
                "消滅したデジモンのLv.以下の相手のデジモン1体を選んで消滅させる",
                "選擇要消滅的對方 1 隻 Lv.低於等於已消滅數碼寶貝 Lv.的數碼寶貝",
                "选择要消灭的对方 1 只等级不高于被消灭数码宝贝 Lv.数值的数码宝贝",
        ),
    }
    bt17_072("BT17-072") {
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's unsuspended Digimon to delete",
                "消滅させる相手のアクティブなデジモンを1体選ぶ",
                "選擇要消滅的 1 隻對方活動狀態的數碼寶貝",
                "选择要消灭的 1 只对方活跃状态的数码宝贝",
        ),
    }
    bt17_073("BT17-073") {
        TRASH_PREVENT: PromptRef (
            "Digivolve your [Dorugoramon] into this [DexDorugoramon] in the trash for free to prevent its deletion?",
                "トラッシュのこの[デクスドルゴラモン]に[ドルゴラモン]をコストを支払わず進化させ、消滅させない？",
                "讓我方「多路戰龍獸」不需耗費消耗值進化成廢卡區的此「死亡多路戰龍獸」，防止其消滅？",
                "让我方“多路战龙兽”不支付费用进化成废弃区的此“死X多路战龙兽”，防止其消灭？",
        ),
        DEDIGIVOLVE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to ＜De-Digivolve 3＞",
                "≪退化3≫させる相手のデジモンを1体選ぶ",
                "選擇要進行《退化3》的 1 隻對方數碼寶貝",
                "选择要进行《退化3》的 1 只对方数码宝贝",
        ),
        UNSUSPEND_GATE: PromptRef (
            "Unsuspend this Digimon?",
                "このデジモンをアクティブにする？",
                "將此數碼寶貝置為活動狀態？",
                "将此数码宝贝转换为活跃状态？",
        ),
    }
    bt17_074("BT17-074") {
        PLAY_PICK: PromptRef (
            "Choose 1 white Tamer card with a play cost of 4 or less or 1 level 5 or lower [Eosmon] from your hand to play for a play cost of 2",
                "自分の手札から、登場コスト2で登場させる白の登場コスト4以下のテイマーカードかLv.5以下の「エオスモン」1枚を選ぶ",
                "選擇我方手牌中要耗費登場消耗值 2 登場的 1 張白色登場消耗值 4 以下馴獸師卡或 Lv.5 以下「厄俄斯獸」",
                "选择我方手牌中要以登场费用 2 登场的 1 张登场费用不高于 4 的白色驯兽师卡牌或等级不高于 Lv.5 的“厄俄斯兽”",
        ),
        OPP_PLAY_GATE: PromptRef (
            "You may play 1 Tamer card from your hand without paying the cost",
                "自分の手札からテイマーカード1枚をコストを支払わずに登場できる",
                "可從我方手牌不需耗費消耗值登場 1 張馴獸師卡",
                "可从我方手牌不支付费用登场 1 张驯兽师卡牌",
        ),
        SWITCH_PROMPT: PromptRef (
            "You may switch the target of attack to 1 of your [Eosmon]",
                "アタック対象を自分の[エオスモン]1体に移してもよい",
                "可將攻擊對象變為我方 1 隻「厄俄斯獸」",
                "可将攻击目标移至我方 1 只“厄俄斯兽”",
        ),
    }
    bt17_075("BT17-075") {
        OPP_PLAY_GATE: PromptRef (
            "You may play 1 Tamer card from your hand without paying the cost (if this effect doesn't play, your opponent may play 1 white Tamer card with a play cost of 4 or less from their hand without paying the cost). Either way, ＜De-Digivolve 1＞ 1 of your Digimon for every 2 Tamers in play — both players' Tamers are counted.",
                "手札からテイマーカード1枚をコストを支払わずに登場できる（この効果で登場しなかったなら、相手は手札から白の登場コスト4以下のテイマーカード1枚をコストを支払わずに登場できる）。登場の有無にかかわらず、その後お互いのテイマー2体ごとに、あなたのデジモン1体を≪退化1≫",
                "你可從手牌將 1 張馴獸師卡不需耗費消耗值登場（若以此效果沒有登場，對方可從手牌將 1 張白色登場消耗值 4 以下的馴獸師卡不需耗費消耗值登場）。不論是否登場，之後雙方每有 2 隻馴獸師，將你 1 隻數碼寶貝《退化1》",
                "你可以从手牌不支付费用登场 1 张驯兽师卡牌（若通过此效果没有登场，则对方可以从手牌不支付费用登场 1 张登场费用不高于 4 的白色驯兽师卡牌）。不论是否登场，此后双方场上每存在 2 张驯兽师，将你的 1 只数码宝贝《退化1》",
        ),
        DEDIGIVOLVE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to ＜De-Digivolve 1＞ (once for every 2 Tamers in play, both players' counted)",
                "≪退化1≫させる相手のデジモンを1体選ぶ（お互いのテイマー2体につき1回）",
                "選擇 1 隻要進行《退化1》的對方數碼寶貝（雙方每有 2 隻馴獸師進行 1 次）",
                "选择 1 只要进行《退化1》的对方数码宝贝（双方场上每存在 2 张驯兽师进行 1 次）",
        ),
        SWITCH_PROMPT: PromptRef (
            "You may switch the target of attack to 1 of your [Eosmon]",
                "アタックの対象を自分の[エオスモン]1体に変更できる",
                "可將攻擊對象變為我方 1 隻「厄俄斯獸」",
                "可以将攻击对象变更为我方 1 只“厄俄斯兽”",
        ),
    }
    bt17_076("BT17-076") {
        PLAY_GATE: PromptRef (
            "Play 1 level 5 or lower [Eosmon] from your hand without paying the cost?",
                "手札からLv.5以下の[エオスモン]を1枚コストを支払わず登場させる？",
                "從手牌不需耗費消耗值登場 1 張 Lv.5 以下的「厄俄斯獸」？",
                "从手牌不支付费用登场 1 张 等级不高于Lv.5的“厄俄斯兽”？",
        ),
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with as much or less DP as the played [Eosmon] to delete",
                "消滅させる、登場した[エオスモン]のDP以下の相手のデジモンを1体選ぶ",
                "選擇要消滅的 1 隻 DP值不高於已登場「厄俄斯獸」DP值的對方數碼寶貝",
                "选择要消灭的 1 只 DP不高于已登场“厄俄斯兽”DP的对方数码宝贝",
        ),
    }
    bt17_077("BT17-077") {
        SIDE_MODE: PromptRef (
            "Return all cards in which player's trash to the bottom of the deck?",
                "どちらのトラッシュのカード全てをデッキの下に戻す？",
                "將哪一方廢卡區中的卡片全數放回卡組下面？",
                "将哪一方废弃区中的所有卡牌放回到其卡组最下方？",
        ),
        MODE_YOUR_TRASH: PromptRef (
            "Your trash", "自分のトラッシュ", "我方廢卡區", "我方废弃区",
        ),
        MODE_OPP_TRASH: PromptRef (
            "Your opponent's trash",
                "相手のトラッシュ",
                "對方廢卡區",
                "对方废弃区",
        ),
        UNSUSPEND_GATE: PromptRef (
            "Return 1 of your opponent's Digimon with no digivolution cards to the deck bottom to unsuspend this Digimon?",
                "進化元のない相手のデジモンを1体デッキの下に戻し、このデジモンをアクティブにする？",
                "將對方 1 隻未持有進化元的數碼寶貝放回卡組下面，使此數碼寶貝置為活動狀態？",
                "将对方 1 只没有进化源的数码宝贝放回到其卡组最下方，使此数码宝贝转换为活跃状态？",
        ),
        UNSUSPEND_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with no digivolution cards to return to the deck bottom",
                "デッキの下に戻す進化元のない相手のデジモンを1体選ぶ",
                "選擇要放回卡組下面的對方 1 隻未持有進化元的數碼寶貝",
                "选择要放回到其卡组最下方的对方 1 只没有进化源的数码宝贝",
        ),
    }
    bt17_078("BT17-078") {
        BLAST_SET_PROMPT: PromptRef (
            "＜Blast DNA Digivolve ([WarGreymon] + [MetalGarurumon])＞: choose one of each named material, one in your battle area and the other in hand.",
            "≪ブラストジョグレス《「ウォーグレイモン」+「メタルガルルモン」》≫：指定の各名称を、自分のバトルエリアのデジモン1体と手札のカード1枚から選ぶ。",
            "《BLAST合體進化《「戰鬥暴龍獸」+「鋼鐵加魯魯獸」》》：選擇兩種指定名稱，分別為我方戰鬥區1隻數碼寶貝與手牌中1張卡片。",
            "《突风合步<“战斗暴龙兽”+“钢铁加鲁鲁兽”>》：选择两种指定名称，分别为我方战斗区1只指定数码宝贝和手牌中1张指定卡牌。",
        ),
        RETURN_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon (it and all their Digimon of the same level return to the deck bottom)",
                "相手のデジモンを1体選ぶ（そのデジモンと同じLv.の相手のデジモン全てをデッキの下に戻す）",
                "選擇 1 隻對方數碼寶貝（將其與所有Lv.相同的對方數碼寶貝放回卡組下面）",
                "选择 1 只对方数码宝贝（将其与所有Lv.数值相同的对方数码宝贝放回到其卡组最下方）",
        ),
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to delete",
                "消滅させる相手のデジモンを1体選ぶ",
                "選擇要消滅的 1 隻對方數碼寶貝",
                "选择要消灭的 1 只对方数码宝贝",
        ),
    }
