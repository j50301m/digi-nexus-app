    bt13_033("BT13-033") {
        ATTACK_GATE: PromptRef (
            "Choose cards in your opponent's hand without looking and return them to the bottom of the deck so that 8 remain, to unsuspend this Digimon?",
                "相手の手札を8枚になるように見ないで選びデッキの下に戻して、このデジモンをアクティブにする？",
                "不查看對方手牌選擇多餘的手牌放回卡組下面使對方手牌剩下 8 張，將此數碼寶貝置為活動狀態？",
                "不查看来选择对方手牌放回其卡组最下方直到对方手牌变为 8 张，将此数码宝贝转换为活跃状态？",
        ),
        RETURN_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to return to the hand",
                "手札に戻す相手のデジモンを1体選ぶ",
                "選擇要放回手牌的對方數碼寶貝 1 隻",
                "选择要放回到其手牌中的对方数码宝贝 1 只",
        ),
    }
    bt13_034("BT13-034") {
        GROUP_YELLOW_VACCINE_DIGIMON: HeadingRef (
            "yellow Digimon card with the [Vaccine] trait",
                "特徴に「ワクチン種」を持つ黄のデジモンカード",
                "擁有「疫苗種」特徵的黃色數碼寶貝卡",
                "拥有“疫苗种”特征的黄色数码宝贝卡牌",
        ),
        GROUP_YELLOW_TAMER: HeadingRef (
            "yellow Tamer card",
                "黄のテイマーカード",
                "黃色馴獸師卡",
                "黄色驯兽师卡牌",
        ),
        REVEAL_DIGIMON_PROMPT: PromptRef (
            "Add 1 revealed yellow Digimon card with the [Vaccine] trait to your hand",
                "オープンしたカードから、特徴に「ワクチン種」を持つ黄のデジモンカードを1枚手札に加える",
                "從翻開的卡片中選擇1張擁有「疫苗種」特徵的黃色數碼寶貝卡加入手牌",
                "从翻开的卡牌中选择1张拥有“疫苗种”特征的黄色数码宝贝卡牌加入手牌",
        ),
        REVEAL_TAMER_PROMPT: PromptRef (
            "Add 1 revealed yellow Tamer card to your hand",
                "オープンしたカードから、黄のテイマーカードを1枚手札に加える",
                "從翻開的卡片中選擇 1 張黃色馴獸師卡加入手牌",
                "从翻开的卡牌中选择1张黄色驯兽师卡牌加入手牌",
        ),
        MINUS2000_PROMPT: PromptRef (
            "Choose 1 of your opponent's Digimon to get -2000 DP for the turn",
                "このターン中-2000DPする相手のデジモンを1体選ぶ",
                "選擇1隻對方數碼寶貝，這個回合DP值-2000",
                "选择 1 只对方数码宝贝，本回合 -2000 DP",
        ),
    }
    bt13_035("BT13-035") {
        PLAY_GATE: PromptRef (
            "Play 1 Digimon card with [Chessmon] in its name from your hand without paying the cost, within this effect's level cap (level 3, increased by 2 if you have 8 or more [Chessmon]-name Digimon cards in your trash)?",
                "手札から名称に「チェスモン」を含むデジモンカードを1枚、Lv.上限以下でコストを支払わず登場させる（通常Lv.3、トラッシュの名称に「チェスモン」を含むデジモンカードが8枚以上なら上限+2）？",
                "從手牌不需耗費消耗值登場1張名稱包含「棋獸」且符合此效果Lv.上限的數碼寶貝卡（通常Lv.3；我方廢卡區有8張以上名稱包含「棋獸」的數碼寶貝卡時，上限+2）？",
                "从手牌不支付费用登场1张名称中包含“棋兽”且等级不高于此效果Lv.上限的数码宝贝卡牌（通常Lv.3；我方废弃区中有8张或更多名称中包含“棋兽”的数码宝贝卡牌时，上限+2）？",
        ),
        PLAY_PICK: PromptRef (
            "Choose the Digimon card with [Chessmon] in its name to play without paying the cost",
                "コストを支払わず登場させる名称に「チェスモン」を含むデジモンカードを選ぶ",
                "選擇要不需耗費消耗值登場的名稱包含「棋獸」的數碼寶貝卡",
                "选择要不支付费用登场的名称中包含“棋兽”的数码宝贝卡牌",
        ),
    }
    bt13_037("BT13-037") {
        COST_GATE: PromptRef (
            "Trash the top card of your security stack to give 1 of your opponent's Digimon -4000 DP for the turn?",
                "セキュリティの上から1枚を破棄して、相手のデジモン1体をこのターン中-4000DPする？",
                "廢除我方安全區最上面1張卡片，使1隻對方數碼寶貝這個回合DP值-4000？",
                "丢弃我方安防区最上方1张卡牌，使1只对方数码宝贝本回合DP-4000？",
        ),
        TARGET_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to get -4000 DP for the turn",
                "このターン中-4000DPする相手のデジモンを1体選ぶ",
                "選擇1隻對方數碼寶貝，這個回合DP值-4000",
                "选择 1 只对方数码宝贝，本回合 -4000 DP",
        ),
    }
    bt13_038("BT13-038") {
        COST_GATE: PromptRef (
            "Trash the top card of your security stack to give 1 of your opponent's Digimon ＜Security Attack -2＞ until the end of your opponent's next turn?",
                "自分のセキュリティの上から1枚を破棄して、次の相手のターン終了まで、相手のデジモン1体に≪セキュリティアタック-2≫を与える？",
                "廢除我方安全區最上面1張卡片，在下一個對方回合結束前，使 1 隻對方數碼寶貝獲得《安全區攻擊-2》？",
                "丢弃我方安防区最上方1张卡牌，直到下个对方的回合结束为止，使 1 只对方数码宝贝获得《安防攻击-2》？",
        ),
        TARGET_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to gain ＜Security Attack -2＞ until the end of your opponent's next turn",
                "次の相手のターン終了まで≪セキュリティアタック-2≫を与える相手のデジモンを1体選ぶ",
                "選擇1隻對方數碼寶貝，在下一個對方回合結束前獲得《安全區攻擊-2》",
                "选择1只对方数码宝贝，直到下个对方的回合结束为止获得《安防攻击-2》",
        ),
    }
    bt13_039("BT13-039") {
        PLAY_GATE: PromptRef (
            "Play 1 level 4 or lower Digimon card with [Chessmon] in its name from your hand without paying the cost?",
                "自分の手札から名称に「チェスモン」を含むLv.4以下のデジモンカードを1枚コストを支払わずに登場させる？",
                "從我方手牌中不需耗費消耗值登場 1 張名稱包含「棋獸」Lv.4以下的數碼寶貝卡？",
                "从我方的手牌中不支付费用登场 1 张名称中包含“棋兽”且等级不高于Lv.4的数码宝贝卡牌？",
        ),
        PLAY_PICK: PromptRef (
            "Choose the level 4 or lower Digimon card with [Chessmon] in its name in your hand to play without paying the cost",
                "コストを支払わずに登場させる、自分の手札の名称に「チェスモン」を含むLv.4以下のデジモンカードを選ぶ",
                "選擇要不需耗費消耗值登場的我方手牌中名稱包含「棋獸」Lv.4以下的數碼寶貝卡",
                "选择要不支付费用登场的我方手牌中名称中包含“棋兽”且等级不高于Lv.4的数码宝贝卡牌",
        ),
    }
    bt13_040("BT13-040") {
        PLAY_PICK: PromptRef (
            "Choose the [Veemon] to play without paying the cost",
                "コストを支払わず登場させる[ブイモン]を選ぶ",
                "選擇要不需耗費消耗值登場的「V仔獸」",
                "选择要不支付费用登场的“V仔兽”",
        ),
    }
    bt13_041("BT13-041") {
        PLAY_GATE: PromptRef (
            "Play 1 [Kudamon] from your hand or trash suspended without paying the cost?",
                "手札かトラッシュから「クダモン」を1枚レスト状態でコストを支払わず登場させる？",
                "從手牌或廢卡區以休息狀態登場 1 張「管狐獸」，不需耗費消耗值？",
                "从手牌或废弃区以休息状态登场 1 张“管狐兽”，不支付费用？",
        ),
        PLAY_PICK: PromptRef (
            "Choose the [Kudamon] to play suspended for free",
                "レスト状態で登場させる「クダモン」を選ぶ",
                "選擇要以休息狀態登場的「管狐獸」",
                "选择要以休息状态登场的“管狐兽”",
        ),
    }
    bt13_042("BT13-042") {
        PLAY_GATE: PromptRef (
            "Play 1 level 5 or lower Digimon card with [Chessmon] in its name from your hand without paying the cost?",
                "自分の手札から名称に「チェスモン」を含むLv.5以下のデジモンカードを1枚コストを支払わずに登場させる？",
                "從我方手牌中不需耗費消耗值登場 1 張名稱包含「棋獸」Lv.5以下的數碼寶貝卡？",
                "从我方的手牌中不支付费用登场 1 张名称中包含“棋兽”且等级不高于Lv.5的数码宝贝卡牌？",
        ),
        PLAY_PICK: PromptRef (
            "Choose the level 5 or lower Digimon card with [Chessmon] in its name in your hand to play without paying the cost",
                "コストを支払わずに登場させる、自分の手札の名称に「チェスモン」を含むLv.5以下のデジモンカードを選ぶ",
                "選擇要不需耗費消耗值登場的我方手牌中名稱包含「棋獸」Lv.5以下的數碼寶貝卡",
                "选择要不支付费用登场的我方手牌中名称中包含“棋兽”且等级不高于Lv.5的数码宝贝卡牌",
        ),
    }
    bt13_044("BT13-044") {
        COST_GATE: PromptRef (
            "Trash the top card of your security stack to give 1 of your opponent's Digimon -6000 DP until the end of your opponent's next turn?",
                "自分のセキュリティを上から1枚破棄して、次の相手のターン終了まで、相手のデジモン1体をDP-6000する？",
                "廢除我方安全區最上面1張卡片，在下一個對方回合結束前，使1隻對方數碼寶貝的DP值-6000？",
                "丢弃我方安防区最上方1张卡牌，直到下个对方的回合结束为止，使1只对方数码宝贝的DP-6000？",
        ),
        TARGET_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to get -6000 DP until the end of your opponent's next turn",
                "次の相手のターン終了までDP-6000する相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝，直到下一個對方回合結束 DP值-6000",
                "选择 1 只对方数码宝贝，直到下个对方的回合结束 DP-6000",
        ),
        PLAY_TAMER_GATE: PromptRef (
            "Play 1 yellow Tamer card from your hand without paying the cost?",
                "手札から黄のテイマーカードを1枚コストを支払わず登場させる？",
                "從手牌不需耗費消耗值登場 1 張黃色馴獸師卡？",
                "从手牌不支付费用登场 1 张黄色驯兽师卡牌？",
        ),
    }
    bt13_045("BT13-045") {
        PLAY_GATE: PromptRef (
            "By deleting 1 of your other Digimon, play 1 Digimon card with [Chessmon] in its name (other than [KingChessmon]) from your hand without paying the cost?",
                "自分の他のデジモン1体を消滅させて、自分の手札から「キングチェスモン」以外の名称に「チェスモン」を含むデジモンカードを1枚コストを支払わずに登場させる？",
                "消滅 1 隻我方其他數碼寶貝，從我方手牌中不需耗費消耗值登場 1 張「王棋獸」以外名稱包含「棋獸」的數碼寶貝卡？",
                "消灭 1 只我方其他数码宝贝，从我方的手牌中不支付费用登场 1 张“王棋兽”以外名称中包含“棋兽”的数码宝贝卡牌？",
        ),
        DELETE_PICK: PromptRef (
            "Choose 1 of your other Digimon to delete (cost)",
                "コストとして消滅させる自分の他のデジモンを1体選ぶ",
                "選擇 1 隻我方其他數碼寶貝消滅（作為代價）",
                "选择 1 只我方其他数码宝贝消灭（作为代价）",
        ),
        PLAY_PICK: PromptRef (
            "Choose the Digimon card with [Chessmon] in its name, other than [KingChessmon], in your hand to play without paying the cost",
                "コストを支払わずに登場させる、自分の手札の「キングチェスモン」以外の名称に「チェスモン」を含むデジモンカードを選ぶ",
                "選擇要不需耗費消耗值登場的我方手牌中「王棋獸」以外名稱包含「棋獸」的數碼寶貝卡",
                "选择要不支付费用登场的我方手牌中“王棋兽”以外名称中包含“棋兽”的数码宝贝卡牌",
        ),
    }
    bt13_046("BT13-046") {
        REVEAL_PICK: PromptRef (
            "Reveal 1 card from your hand (a yellow card goes face down on top of your security stack)",
                "手札を1枚オープンする（黄のカードなら自分のセキュリティの上に裏向きで置く）",
                "公開我方手牌1張（若為黃色卡片則背面朝上放置在我方安全區上面）",
                "翻开我方手牌1张（若为黄色卡牌则正面朝下置于我方安防区最上方）",
        ),
        ATTACK_GATE: PromptRef (
            "Trash the top card of your security stack to unsuspend this Digimon and give 1 of your opponent's Digimon -7000 DP for the turn?",
                "自分のセキュリティを上から1枚破棄して、このデジモンをアクティブにし、相手のデジモン1体をこのターン-7000DPする？",
                "從我方安全區最上面廢除1張卡片，將此數碼寶貝置為活動狀態，並使對方1隻數碼寶貝這個回合DP值-7000？",
                "丢弃我方安防区最上方的 1 张卡牌，将此数码宝贝转换为活跃状态，并使对方 1 只数码宝贝本回合 -7000 DP？",
        ),
        MINUS_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to give -7000 DP for the turn",
                "このターン-7000DPする相手のデジモンを1体選ぶ",
                "選擇1隻對方數碼寶貝，使其這個回合DP值-7000",
                "选择1只对方数码宝贝，使其本回合DP-7000",
        ),
    }
    bt13_048("BT13-048") {
        GROUP_BEAST_ANIMAL_SOVEREIGN: HeadingRef (
            "Digimon card with [Beast], [Animal], or [Sovereign], other than [Sea Animal], in one of its traits",
                "特徴に「獣」を含むデジモンカード",
                "含有「獸」特徵的數碼寶貝卡",
                "特征中包含“兽”的数码宝贝卡牌",
        ),
        GROUP_ROYAL_KNIGHT: HeadingRef (
            "Digimon card with the [Royal Knight] trait",
                "特徴に「ロイヤルナイツ」を持つデジモンカード",
                "擁有「皇家騎士」特徵的數碼寶貝卡",
                "拥有“皇家骑士”特征的数码宝贝卡牌",
        ),
        ADD_BEAST_PROMPT: PromptRef (
            "Add 1 revealed Digimon card with [Beast], [Animal], or [Sovereign], other than [Sea Animal], in one of its traits to your hand",
                "オープンしたカードから、特徴に「獣」を含むデジモンカードを1枚手札に加える",
                "從翻開的卡片中將 1 張含有「獸」特徵的數碼寶貝卡加入手牌",
                "从翻开的卡牌中将 1 张特征中包含“兽”的数码宝贝卡牌加入手牌",
        ),
        ADD_RK_PROMPT: PromptRef (
            "Add 1 revealed Digimon card with the [Royal Knight] trait to your hand",
                "オープンしたカードから、特徴に「ロイヤルナイツ」を持つデジモンカードを1枚手札に加える",
                "從翻開的卡片中將 1 張擁有「皇家騎士」特徵的數碼寶貝卡加入手牌",
                "从翻开的卡牌中将 1 张拥有“皇家骑士”特征的数码宝贝卡牌加入手牌",
        ),
    }
    bt13_049("BT13-049") {
        GROUP_TRAIT: HeadingRef (
            "Digimon card with [Vegetation], [Plant], or [Fairy] in one of its traits",
                "特徴に「植物型」か「妖精型」を含むデジモンカード",
                "含有「植物型」或「妖精型」特徵的數碼寶貝卡",
                "特征中包含“植物型”或“妖精型”的数码宝贝卡牌",
        ),
        GROUP_YOSHINO: HeadingRef (
            "[Yoshino Fujieda]",
                "「藤枝淑乃」",
                "「藤枝淑乃」",
                "“藤枝淑乃”",
        ),
        ADD_TRAIT_PROMPT: PromptRef (
            "Add 1 revealed Digimon card with [Vegetation], [Plant], or [Fairy] in one of its traits to your hand",
                "オープンしたカードから、特徴に「植物型」か「妖精型」を含むデジモンカードを1枚手札に加える",
                "從翻開的卡片中將1張含有「植物型」或「妖精型」特徵的數碼寶貝卡加入手牌",
                "从翻开的卡牌中将1张特征中包含“植物型”或“妖精型”的数码宝贝卡牌加入手牌",
        ),
        ADD_YOSHINO_PROMPT: PromptRef (
            "Add 1 revealed [Yoshino Fujieda] to your hand",
                "オープンしたカードから、「藤枝淑乃」を1枚手札に加える",
                "從翻開的卡片中將 1 張「藤枝淑乃」加入手牌",
                "从翻开的卡牌中将1张“藤枝淑乃”加入手牌",
        ),
    }
    bt13_050("BT13-050") {
        DIGIVOLVE_GATE: PromptRef (
            "Suspend this Digimon to digivolve 1 of your Digimon into a Digimon card with [Fairy] in one of its traits in your hand with the digivolution cost reduced by 2?",
                "このデジモンをレストさせて、自分のデジモン1体を手札の特徴に[妖精型]を含むデジモンカードに、支払う進化コストを2減らして進化させる？",
                "使此數碼寶貝休息，並使我方1隻數碼寶貝進化成手牌中含有「妖精型」特徵的數碼寶貝卡，需耗費的進化消耗值減少2？",
                "将此数码宝贝转换为休息状态，并将我方1只数码宝贝进化成手牌中特征中包含“妖精型”的数码宝贝卡牌，需支付的进化费用减少2？",
        ),
        SOURCE_PICK: PromptRef (
            "Choose 1 of your Digimon to digivolve into a Digimon card with [Fairy] in one of its traits in your hand",
                "手札の特徴に[妖精型]を含むデジモンカードに進化させる自分のデジモンを1体選ぶ",
                "選擇要進化成手牌中含有「妖精型」特徵的數碼寶貝卡的我方數碼寶貝",
                "选择要进化成手牌中特征中包含“妖精型”的数码宝贝卡牌的我方数码宝贝",
        ),
        TARGET_PICK: PromptRef (
            "Choose the Digimon card with [Fairy] in one of its traits in your hand to digivolve into",
                "進化先となる手札の特徴に[妖精型]を含むデジモンカードを1枚選ぶ",
                "選擇要進化成的手牌中含有「妖精型」特徵的數碼寶貝卡",
                "选择要进化成的手牌中特征中包含“妖精型”的数码宝贝卡牌",
        ),
    }
    bt13_051("BT13-051") {
        PIERCING_PICK: PromptRef (
            "Choose 1 of your Digimon to gain ＜Piercing＞ for the turn",
                "このターンの間≪貫通≫を得る自分のデジモンを1体選ぶ",
                "選擇 1 隻我方數碼寶貝，這個回合獲得《貫通》",
                "选择 1 只我方数码宝贝，本回合获得《贯通》",
        ),
    }
    bt13_053("BT13-053") {
        SUSPEND_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with 7000 DP or less to suspend",
                "DP7000以下の相手のデジモンを1体選んでレストさせる",
                "選擇 1 隻 DP值 7000 以下的對方數碼寶貝休息",
                "选择 1 只 DP不高于 7000 的对方数码宝贝转换为休息状态",
        ),
        LOCK_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon: it won't unsuspend until the end of your opponent's next turn",
                "次の相手のターン終了までアクティブにならない相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝：直到下一個對方回合結束無法為活動狀態",
                "选择 1 只对方数码宝贝：直到下个对方的回合结束无法转换为活跃状态",
        ),
    }
    bt13_054("BT13-054") {
        PLAY_YOSHINO_GATE: PromptRef (
            "Play 1 [Yoshino Fujieda] from your hand without paying the cost?",
                "自分の手札から「藤枝淑乃」を1枚、コストを支払わずに登場させる？",
                "是否從我方手牌中不需耗費消耗值登場 1 張「藤枝淑乃」？",
                "是否从我方的手牌中不支付费用登场 1 张“藤枝淑乃”？",
        ),
    }
    bt13_055("BT13-055") {
        HAND_MAIN_GATE: PromptRef (
            "Place 1 [SymbareAngoramon] from your hand as 1 of your [Angoramon]'s bottom digivolution card to digivolve it into this card for a digivolution cost of 3, ignoring digivolution requirements?",
                "自分の手札の「ジンバーアンゴラモン」1枚を自分の「アンゴラモン」1体の進化元の下に置いて、そのデジモンを進化条件を無視して進化コスト3でこのカードに進化させる？",
                "將我方手牌中的1張「勁霸安哥拉獸」放置在我方1隻「安哥拉獸」的進化元下面，使其無視進化條件、耗費進化消耗值3進化成此卡片？",
                "将我方手牌中的1张“劲霸安哥拉兽”置于我方1只“安哥拉兽”的进化源最下方，使其无视进化条件、支付3进化费用进化成此卡牌？",
        ),
        HOST_PICK: PromptRef (
            "Choose 1 of your [Angoramon]s to place a hand [SymbareAngoramon] under and digivolve into Lamortmon",
                "[ジンバーアンゴラモン]を下に置いてラモールモンに進化させる、自分の[アンゴラモン]を1体選ぶ",
                "選擇我方1隻「安哥拉獸」，將手牌「勁霸安哥拉獸」放置在其進化元下面並進化成「拉莫爾獸」",
                "选择我方1只“安哥拉兽”，将手牌“劲霸安哥拉兽”置于其进化源最下方并进化成“死神兽”",
        ),
    }
    bt13_056("BT13-056") {
        PLAY_GATE: PromptRef (
            "Play 1 green Digimon or Digimon with the [Royal Knight] trait from your hand for the cost (reduced by 4)?",
                "手札から緑か特徴に「ロイヤルナイツ」を持つデジモンを1枚コストで登場させる（コスト-4）？",
                "從手牌耗費消耗值登場 1 張綠色或擁有「皇家騎士」特徵的數碼寶貝（登場消耗值減少4）？",
                "从手牌支付费用登场 1 张绿色或拥有“皇家骑士”特征的数码宝贝（登场费用减少4）？",
        ),
        PLAY_PICK: PromptRef (
            "Choose the green Digimon or Digimon with the [Royal Knight] trait to play for the cost (reduced by 4)",
                "コスト-4で登場させる緑か特徴に「ロイヤルナイツ」を持つデジモンを選ぶ",
                "選擇要耗費登場消耗值減少4登場的綠色或擁有「皇家騎士」特徵的數碼寶貝",
                "选择要支付登场费用减少4登场的绿色或拥有“皇家骑士”特征的数码宝贝",
        ),
    }
    bt13_057("BT13-057") {
        COST_GATE: PromptRef (
            "Suspend 1 of your opponent's Digimon or Tamers to unsuspend this Digimon?",
                "相手のデジモンかテイマー1体をレストさせて、このデジモンをアクティブにする？",
                "使對方 1 隻數碼寶貝或馴獸師休息，將此數碼寶貝置為活動狀態？",
                "将对方 1 只数码宝贝或 1 张驯兽师转换为休息状态，将此数码宝贝转换为活跃状态？",
        ),
        COST_SUSPEND_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon or Tamers to suspend (cost)",
                "コストとしてレストさせる相手のデジモンかテイマーを1体選ぶ",
                "選擇 1 隻對方數碼寶貝或馴獸師休息（作為代價）",
                "选择 1 只对方数码宝贝或 1 张驯兽师转换为休息状态（作为代价）",
        ),
        REACT_SUSPEND_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon or Tamers to suspend",
                "レストさせる相手のデジモンかテイマーを1体選ぶ",
                "選擇 1 隻對方數碼寶貝或馴獸師休息",
                "选择 1 只对方数码宝贝或 1 张驯兽师转换为休息状态",
        ),
    }
    bt13_058("BT13-058") {
        SUSPEND_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to suspend",
                "レストさせる相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝休息",
                "选择 1 只对方数码宝贝转换为休息状态",
        ),
        LOCK_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon: it won't unsuspend until the end of your opponent's next turn",
                "次の相手のターン終了までアクティブにならなくする相手のデジモンを1体選ぶ",
                "選擇1隻對方數碼寶貝：在下一個對方回合結束前無法置為活動狀態",
                "选择1只对方数码宝贝：直到下个对方的回合结束为止无法转换为活跃状态",
        ),
        COST_GATE: PromptRef (
            "Suspend 1 of your other Digimon to unsuspend this Digimon?",
                "自分の他のデジモン1体をレストさせて、このデジモンをアクティブにする？",
                "使我方 1 隻其他數碼寶貝休息，將此數碼寶貝置為活動狀態？",
                "将我方 1 只其他数码宝贝转换为休息状态，将此数码宝贝转换为活跃状态？",
        ),
        COST_SUSPEND_OTHER_PICK: PromptRef (
            "Choose 1 of your other Digimon to suspend (cost) to unsuspend this Digimon",
                "このデジモンをアクティブにするためコストとしてレストさせる自分の他のデジモンを1体選ぶ",
                "選擇我方1隻其他數碼寶貝，使其休息以將此數碼寶貝置為活動狀態",
                "选择我方另1只数码宝贝，将其转换为休息状态以将此数码宝贝转换为活跃状态",
        ),
    }
    bt13_059("BT13-059") {
        SUSPEND_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to suspend (it won't unsuspend during your opponent's next unsuspend phase)",
                "レストさせる相手のデジモンを1体選ぶ（相手の次のアクティブフェイズにアクティブにならない）",
                "選擇 1 隻對方數碼寶貝休息（下一個對方活動階段無法為活動狀態）",
                "选择 1 只对方数码宝贝转换为休息状态（下个对方的激活阶段无法转换为活跃状态）",
        ),
        REACT_GATE: PromptRef (
            "An opponent's Digimon became suspended — activate one of Examon's effects?",
                "相手のデジモンがレストした——エグザモンの効果を1つ発動する？",
                "對方數碼寶貝休息了，發動「艾克薩獸」的其中 1 項效果？",
                "对方数码宝贝转换为休息状态了，发动“艾可萨兽”的其中 1 个效果？",
        ),
        REACT_MODE: PromptRef (
            "Choose: suspend 1 of your opponent's Digimon, OR unsuspend 1 of your Digimon",
                "選ぶ：相手のデジモン1体をレストさせる、または自分のデジモン1体をアクティブにする",
                "選擇：使 1 隻對方數碼寶貝休息，或將1 隻我方數碼寶貝置為活動狀態",
                "选择：将 1 只对方数码宝贝转换为休息状态，或转换为活跃状态 1 只我方数码宝贝",
        ),
        MODE_SUSPEND_OPP: PromptRef (
            "Suspend 1 of your opponent's Digimon",
                "相手のデジモン1体をレストさせる",
                "使1隻對方數碼寶貝休息",
                "将对方1只数码宝贝转换为休息状态",
        ),
        MODE_UNSUSPEND_YOURS: PromptRef (
            "Unsuspend 1 of your Digimon",
                "自分のデジモン1体をアクティブにする",
                "將我方1隻數碼寶貝置為活動狀態",
                "将我方1只数码宝贝转换为活跃状态",
        ),
        REACT_SUSPEND_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to suspend",
                "レストさせる相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝休息",
                "选择 1 只对方数码宝贝转换为休息状态",
        ),
        REACT_UNSUSPEND_PICK: PromptRef (
            "Choose 1 of your Digimon to unsuspend",
                "アクティブにする自分のデジモンを1体選ぶ",
                "選擇 1 隻我方數碼寶貝置為活動狀態",
                "选择 1 只我方数码宝贝转换为活跃状态",
        ),
    }
    bt13_060("BT13-060") {
        SUSPEND_DIGIMON_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to suspend",
                "レストさせる相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝休息",
                "选择 1 只对方数码宝贝转换为休息状态",
        ),
        SUSPEND_TAMER_PICK: PromptRef (
            "Choose 1 of your opponent's Tamers to suspend",
                "レストさせる相手のテイマーを1体選ぶ",
                "選擇 1 隻對方馴獸師休息",
                "选择 1 张对方驯兽师转换为休息状态",
        ),
    }
    bt13_061("BT13-061") {
        GROUP_BLACK_CARD: HeadingRef (
            "black card", "黒のカード", "黑色卡片", "黑色卡牌",
        ),
        ADD_BLACK_PROMPT: PromptRef (
            "Add 1 revealed black card to your hand",
                "オープンしたカードから、黒のカードを1枚手札に加える",
                "從翻開的卡片中將1張黑色卡片加入手牌",
                "从翻开的卡牌中将1张黑色卡牌加入手牌",
        ),
    }
    bt13_062("BT13-062") {
        GROUP_RETURN_SUKAMON: HeadingRef (
            "card with [Sukamon] in its name",
                "名称に「スカモン」を含むカード",
                "名稱包含「大便獸」的卡片",
                "名称中包含“大便兽”的卡牌",
        ),
        COST_GATE: PromptRef (
            "Trash 1 card with [Sukamon] or [Etemon] in its name from your hand, to return 1 card with [Sukamon] in its name from your trash to the hand?",
                "手札の名称に「スカモン」か「エテモン」を含むカードを1枚破棄し、トラッシュから名称に「スカモン」を含むカードを1枚手札に戻す？",
                "從我方手牌中廢除 1 張名稱包含「大便獸」或「悟空獸」的卡片，並從我方廢卡區中將 1 張名稱包含「大便獸」的卡片放回手牌？",
                "从我方的手牌中丢弃 1 张名称中包含“大便兽”或“猿猴兽”的卡牌，并从我方的废弃区中将 1 张名称中包含“大便兽”的卡牌放回到手牌中？",
        ),
        RETURN_PICK: PromptRef (
            "Choose 1 [Sukamon]-name card in your trash to return to your hand",
                "手札に戻す、トラッシュの名称に「スカモン」を含むカードを1枚選ぶ",
                "選擇 1 張廢卡區中名稱包含「大便獸」的卡片放回手牌",
                "选择 1 张废弃区中名称中包含“大便兽”的卡牌放回到手牌",
        ),
        TRASH_COST_PICK: PromptRef (
            "Choose 1 [Sukamon]/[Etemon]-name card in your hand to trash (cost)",
                "コストとして破棄する、手札の名称に「スカモン」か「エテモン」を含むカードを1枚選ぶ",
                "選擇 1 張手牌中名稱包含「大便獸」或「悟空獸」的卡片作為費用廢除",
                "选择 1 张手牌中名称中包含“大便兽”或“猿猴兽”的卡牌作为费用丢弃",
        ),
        PLAY_GATE: PromptRef (
            "Play 1 [Chuumon] from your trash suspended without paying the cost?",
                "トラッシュから「チューモン」を1枚レスト状態でコストを支払わず登場させる？",
                "從廢卡區以休息狀態登場 1 張「老鼠獸」，不需耗費消耗值？",
                "从废弃区以休息状态登场 1 张“吱吱兽”，不支付费用？",
        ),
        PLAY_PICK: PromptRef (
            "Choose the [Chuumon] to play suspended for free",
                "レスト状態で登場させる「チューモン」を選ぶ",
                "選擇要以休息狀態登場的「老鼠獸」",
                "选择要以休息状态登场的“吱吱兽”",
        ),
    }
    bt13_064("BT13-064") {
        PLAY_GATE: PromptRef (
            "Play 1 Digimon card with [Chessmon] in its name (within this effect’s level cap) from your hand without paying the cost?",
                "自分の手札から、この効果のLv.上限以下で名称に「チェスモン」を含むデジモンカード1枚をコストを支払わず登場させる？",
                "從我方手牌中，將1張名稱包含「棋獸」且符合此效果Lv.上限的數碼寶貝卡不需耗費消耗值登場？",
                "从我方手牌中，不支付费用登场1张名称中包含“棋兽”且符合此效果Lv.上限的数码宝贝卡牌？",
        ),
        PLAY_PICK: PromptRef (
            "Choose the Digimon card with [Chessmon] in its name to play without paying the cost",
                "コストを支払わず登場させる、名称に「チェスモン」を含むデジモンカードを選ぶ",
                "選擇要不需耗費消耗值登場的名稱包含「棋獸」的數碼寶貝卡",
                "选择要不支付费用登场的名称中包含“棋兽”的数码宝贝卡牌",
        ),
    }
    bt13_065("BT13-065") {
        DEDIGIVOLVE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to ＜De-Digivolve 1＞",
                "≪退化1≫させる相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝進行《退化1》",
                "选择 1 只对方数码宝贝进行《退化1》",
        ),
        PREVENT_GATE: PromptRef (
            "Delete 1 other Digimon with [Sukamon] in its name to prevent this Digimon's deletion?",
                "名称に「スカモン」を含む他のデジモンを1体消滅させて、このデジモンの消滅を防ぐ？",
                "消滅 1 隻其他名稱包含「大便獸」的數碼寶貝，以阻止此數碼寶貝被消滅？",
                "消灭 1 只其他名称中包含“大便兽”的数码宝贝，以阻止此数码宝贝被消灭？",
        ),
        PREVENT_COST_PICK: PromptRef (
            "Choose 1 other Digimon with [Sukamon] in its name to delete (the prevent cost)",
                "消滅させる名称に「スカモン」を含む他のデジモンを1体選ぶ（防御のコスト）",
                "選擇要消滅的其他名稱包含「大便獸」的數碼寶貝 1 隻（防止的代價）",
                "选择要消灭的其他名称中包含“大便兽”的数码宝贝 1 只（防止的代价）",
        ),
    }
    bt13_068("BT13-068") {
        PLAY_GATE: PromptRef (
            "Play 1 level 4 or lower Digimon card with [Chessmon] in its name from your hand without paying the cost?",
                "手札から名称に「チェスモン」を含むLv.4以下のデジモンカードを1枚コストを支払わず登場させる？",
                "從手牌不需耗費消耗值登場 1 張名稱包含「棋獸」的 Lv.4 以下數碼寶貝？",
                "从手牌不支付费用登场 1 张名称中包含“棋兽”且等级不高于 Lv.4 的数码宝贝卡牌？",
        ),
        PLAY_PICK: PromptRef (
            "Choose the Digimon card with [Chessmon] in its name to play without paying the cost",
                "コストを支払わず登場させる名称に「チェスモン」を含むデジモンカードを選ぶ",
                "選擇要不需耗費消耗值登場的名稱包含「棋獸」的數碼寶貝卡",
                "选择要不支付费用登场的名称中包含“棋兽”的数码宝贝卡牌",
        ),
    }
    bt13_069("BT13-069") {
        PLAY_GATE: PromptRef (
            "Play 1 level 4 or lower Digimon card with [Sukamon] in its name from your hand without paying the cost?",
                "自分の手札から名称に「スカモン」を含むLv.4以下のデジモンカードを1枚コストを支払わずに登場させる？",
                "從我方手牌中不需耗費消耗值登場 1 張名稱包含「大便獸」Lv.4以下的數碼寶貝卡？",
                "从我方的手牌中不支付费用登场 1 张名称中包含“大便兽”且等级不高于Lv.4的数码宝贝卡牌？",
        ),
        PLAY_PICK: PromptRef (
            "Choose the level 4 or lower Digimon card with [Sukamon] in its name in your hand to play without paying the cost",
                "コストを支払わずに登場させる、自分の手札の名称に「スカモン」を含むLv.4以下のデジモンカードを選ぶ",
                "選擇要不需耗費消耗值登場的我方手牌中名稱包含「大便獸」Lv.4以下的數碼寶貝卡",
                "选择要不支付费用登场的我方手牌中名称中包含“大便兽”且等级不高于Lv.4的数码宝贝卡牌",
        ),
    }
    bt13_070("BT13-070") {
        PLAY_GATE: PromptRef (
            "Play 1 level 5 or lower Digimon card with [Chessmon] in its name from your hand without paying the cost?",
                "自分の手札から、名称に「チェスモン」を含むLv.5以下のデジモンカード1枚をコストを支払わず登場させる？",
                "從我方手牌中，將1張名稱包含「棋獸」的Lv.5以下數碼寶貝卡不需耗費消耗值登場？",
                "从我方手牌中，不支付费用登场1张名称中包含“棋兽”且等级不高于Lv.5的数码宝贝卡牌？",
        ),
        PLAY_PICK: PromptRef (
            "Choose the Digimon card with [Chessmon] in its name to play without paying the cost",
                "コストを支払わず登場させる、名称に「チェスモン」を含むデジモンカードを選ぶ",
                "選擇要不需耗費消耗值登場的名稱包含「棋獸」的數碼寶貝卡",
                "选择要不支付费用登场的名称中包含“棋兽”的数码宝贝卡牌",
        ),
    }
    bt13_072("BT13-072") {
        GROUP_X_ANTIBODY_TRAIT: HeadingRef (
            "card with the [X Antibody] trait",
                "特徴に「X抗体」を持つカード",
                "擁有「X抗體」特徵的卡片",
                "拥有“X抗体”特征的卡牌",
        ),
        PLACE_PICK: PromptRef (
            "Choose 1 revealed [X Antibody]-trait card to place under this Digimon as its bottom digivolution card",
                "オープンした特徴に「X抗体」を持つカードを1枚、このデジモンの一番下の進化元として置く",
                "選擇翻開的 1 張擁有「X抗體」特徵的卡片放置在此數碼寶貝的進化元下面",
                "选择翻开的 1 张拥有“X抗体”特征的卡牌置于此数码宝贝的进化源最下方",
        ),
        HAND_GATE: PromptRef (
            "Place 1 Digimon card with the [X Antibody] trait from your hand as this Digimon's bottom digivolution card?",
                "自分の手札から特徴に「X抗体」を持つデジモンカードを1枚、このデジモンの進化元の下に置く？",
                "從我方手牌中將 1 張擁有「X抗體」特徵的數碼寶貝卡放置在此數碼寶貝的進化元下面？",
                "从我方的手牌中将 1 张拥有“X抗体”特征的数码宝贝卡牌置于此数码宝贝的进化源最下方？",
        ),
        HAND_PICK: PromptRef (
            "Choose the Digimon card with the [X Antibody] trait in your hand to place under this Digimon as its bottom digivolution card",
                "このデジモンの進化元の下に置く、自分の手札の特徴に「X抗体」を持つデジモンカードを1枚選ぶ",
                "選擇要放置在此數碼寶貝進化元下面的我方手牌中擁有「X抗體」特徵的數碼寶貝卡",
                "选择要置于此数码宝贝进化源最下方的我方手牌中拥有“X抗体”特征的数码宝贝卡牌",
        ),
    }
    bt13_074("BT13-074") {
        PLAY_GATE: PromptRef (
            "Play 1 revealed Digimon card with [Mamemon] in its name with play cost 10 or less without paying the cost?",
                "オープンしたカードから、名称に「マメモン」を含む登場コスト10以下のデジモンを1枚コストを支払わず登場させる？",
                "從翻開的卡片中不需耗費消耗值登場 1 張名稱包含「豆豆獸」、登場消耗值 10 以下的數碼寶貝？",
                "从翻开的卡牌中不支付费用登场 1 张名称中包含“豆豆兽”、登场费用不高于 10的数码宝贝？",
        ),
    }
    bt13_075("BT13-075") {
        PLACE_GATE: PromptRef (
            "Place 1 Digimon card with the [X Antibody] or [Royal Knight] trait from your trash as this Digimon's bottom digivolution card so all your opponent's play cost 10 or higher Digimon can't attack players until the end of your opponent's next turn?",
                "自分のトラッシュから特徴に「X抗体」か「ロイヤルナイツ」を持つデジモンカード1枚をこのデジモンの進化元の下に置いて、次の相手のターン終了まで登場コスト10以上の相手のデジモン全てがプレイヤーにアタックできないようにする？",
                "從我方廢卡區中將 1 張擁有「X抗體」或「皇家騎士」特徵的數碼寶貝卡放置在此數碼寶貝的進化元下面，使對方全體登場消耗值10以上的數碼寶貝在下一個對方回合結束前無法攻擊玩家？",
                "从我方的废弃区中将 1 张拥有“X抗体”或“皇家骑士”特征的数码宝贝卡牌置于此数码宝贝的进化源最下方，使对方所有登场费用为10或更高的数码宝贝直到下个对方的回合结束为止无法攻击玩家？",
        ),
        PLACE_PICK: PromptRef (
            "Choose the Digimon card with the [X Antibody] or [Royal Knight] trait in your trash to place as this Digimon's bottom digivolution card",
                "このデジモンの進化元の下に置く、自分のトラッシュの特徴に「X抗体」か「ロイヤルナイツ」を持つデジモンカードを1枚選ぶ",
                "選擇要放置在此數碼寶貝進化元下面的我方廢卡區中擁有「X抗體」或「皇家騎士」特徵的數碼寶貝卡",
                "选择要置于此数码宝贝进化源最下方的我方废弃区中拥有“X抗体”或“皇家骑士”特征的数码宝贝卡牌",
        ),
        PREVENT_GATE: PromptRef (
            "Return 1 card with the [X Antibody] or [Royal Knight] trait from this Digimon's digivolution cards to the bottom of the deck to prevent it from leaving?",
                "このデジモンの進化元から特徴に「X抗体」か「ロイヤルナイツ」を持つカードを1枚デッキの下に戻して、場を離れるのを防ぐ？",
                "將此數碼寶貝進化元中的 1 張擁有「X抗體」或「皇家騎士」特徵的卡片放回卡組下面，以阻止其離場？",
                "将此数码宝贝进化源中的 1 张拥有“X抗体”或“皇家骑士”特征的卡牌放回到卡组最下方，以阻止其离场？",
        ),
        PREVENT_COST_PICK: PromptRef (
            "Choose the card with the [X Antibody] or [Royal Knight] trait in this Digimon's digivolution cards to return to the bottom of the deck",
                "デッキの下に戻す、このデジモンの進化元の特徴に「X抗体」か「ロイヤルナイツ」を持つカードを1枚選ぶ",
                "選擇要放回卡組下面的此數碼寶貝進化元中擁有「X抗體」或「皇家騎士」特徵的卡片",
                "选择要放回到卡组最下方的此数码宝贝进化源中拥有“X抗体”或“皇家骑士”特征的卡牌",
        ),
    }
    bt13_076("BT13-076") {
        OPP_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to get -3000 DP and ＜Security Attack -1＞",
                "-3000 DPと≪セキュリティアタック-1≫を与える相手のデジモンを1体選ぶ",
                "選擇1隻對方數碼寶貝，使其DP值-3000並獲得《安全區攻擊-1》",
                "选择 1 只对方数码宝贝，使其 -3000 DP 并获得《安防攻击-1》",
        ),
    }
    bt13_077("BT13-077") {
        FORCE_PICK: PromptRef (
            "You may choose 1 of your opponent's Digimon — your opponent must then attack with it",
                "相手のデジモンを1体選んでよい — 選んだら相手はそのデジモンでアタックする",
                "你可以選擇 1 隻對方數碼寶貝，選擇後對方須以該數碼寶貝攻擊",
                "你可以选择 1 只对方数码宝贝，选择后对方须以该数码宝贝攻击",
        ),
    }
    bt13_079("BT13-079") {
        RETALIATION_PICK: PromptRef (
            "Choose 1 of your purple Digimon to gain ＜Retaliation＞ until the end of your opponent's turn",
                "次の相手のターン終了まで≪道連れ≫を得る、自分の紫のデジモンを1体選ぶ",
                "選擇我方1隻紫色數碼寶貝，在下一個對方回合結束前獲得《同行》",
                "选择我方1只紫色数码宝贝，直到下个对方的回合结束为止获得《同归于尽》",
        ),
        OPP_TRASH_PICK: PromptRef (
            "Choose 1 card in your hand to trash",
                "手札を1枚破棄する",
                "選擇 1 張手牌廢除",
                "选择 1 张手牌丢弃",
        ),
    }
    bt13_080("BT13-080") {
        PLAY_COST_GATE: PromptRef (
            "Delete 1 of your level 2 Digimon in the breeding area to reduce this card's play cost by 2?",
                "育成エリアの自分のLv.2のデジモンを1体消滅させ、このカードの登場コストを-2する？",
                "消滅 1 隻我方育成區的 Lv.2 數碼寶貝，使此卡的登場消耗值 -2？",
                "消灭 1 只我方养成区的 Lv.2 数码宝贝，使此卡的登场费用 -2？",
        ),
        PLAY_COST_PICK: PromptRef (
            "Choose 1 of your level 2 Digimon in the breeding area to delete",
                "消滅する育成エリアの自分のLv.2のデジモンを1体選ぶ",
                "選擇要消滅的我方育成區 Lv.2 數碼寶貝 1 隻",
                "选择要消灭的我方养成区 Lv.2 数码宝贝 1 只",
        ),
        RECUR_GATE: PromptRef (
            "Return 2 cards with [Gizmon] in their names from your trash to the bottom of your deck in any order to play 1 [Gizmon: AT] for free?",
                "トラッシュの名称に[ギズモン]を含むカード2枚を好きな順番でデッキの下に戻し、トラッシュの[ギズモン:AT]1枚をコストを支払わず登場させる？",
                "將廢卡區2張名稱包含「基茲獸」的卡片依任意順序放回卡組下面，不需耗費消耗值登場 1 隻「基茲獸AT」？",
                "将废弃区2张名称中包含“基兹兽”的卡牌自选顺序放回到卡组最下方，不支付费用登场 1 只“基兹兽AT”？",
        ),
        RECUR_RETURN_PICK: PromptRef (
            "Choose 2 cards with [Gizmon] in their names in your trash to return to the bottom of the deck",
                "デッキの下に戻すトラッシュの名称に[ギズモン]を含むカードを2枚選ぶ",
                "選擇要放回卡組下面的廢卡區中名稱包含「基茲獸」的2張卡片",
                "选择要放回到卡组最下方的废弃区中名称中包含“基兹兽”的2张卡牌",
        ),
        RECUR_PLAY_PICK: PromptRef (
            "Choose a [Gizmon: AT] in your trash to play for free",
                "コストを支払わず登場させるトラッシュの[ギズモン:AT]を選ぶ",
                "選擇廢卡區中不需耗費消耗值登場的「基茲獸AT」",
                "选择废弃区中不支付费用登场的“基兹兽AT”",
        ),
    }
    bt13_081("BT13-081") {
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's level 3 Digimon to delete",
                "消滅させる相手のLv.3のデジモンを1体選ぶ",
                "選擇要消滅的對方Lv.3 數碼寶貝 1 隻",
                "选择要消灭的对方Lv.3 数码宝贝 1 只",
        ),
    }
    bt13_082("BT13-082") {
        OPP_TRASH_PICK: PromptRef (
            "Choose 1 card in your hand to trash",
                "手札を1枚破棄する",
                "選擇 1 張手牌廢除",
                "选择 1 张手牌丢弃",
        ),
    }
    bt13_083("BT13-083") {
        PLAY_COST_GATE: PromptRef (
            "Delete 1 of your level 3 Digimon to reduce this card's play cost by 4?",
                "自分のLv.3のデジモンを1体消滅させ、このカードの登場コストを-4する？",
                "消滅 1 隻我方 Lv.3 數碼寶貝，使此卡的登場消耗值 -4？",
                "消灭 1 只我方 Lv.3 数码宝贝，使此卡的登场费用 -4？",
        ),
        PLAY_COST_PICK: PromptRef (
            "Choose 1 of your level 3 Digimon to delete",
                "消滅する自分のLv.3のデジモンを1体選ぶ",
                "選擇要消滅的我方 Lv.3 數碼寶貝 1 隻",
                "选择要消灭的我方 Lv.3 数码宝贝 1 只",
        ),
        TRASH_TWO_PICK: PromptRef (
            "Choose 2 cards in your hand to trash",
                "破棄する手札を2枚選ぶ",
                "選擇 2 張手牌廢除",
                "选择 2 张手牌丢弃",
        ),
        RECUR_GATE: PromptRef (
            "Return 2 cards with [Gizmon] in their names from your trash to the bottom of your deck in any order to play 1 [Gizmon: XT] for free?",
                "トラッシュの名称に「ギズモン」を含むカード2枚を好きな順番でデッキの下に戻し、トラッシュの「ギズモン:XT」1枚をコストを支払わず登場させる？",
                "將廢卡區2張名稱包含「基茲獸」的卡片依任意順序放回卡組下面，不需耗費消耗值登場 1 隻「基茲獸XT」？",
                "将废弃区2张名称中包含“基兹兽”的卡牌自选顺序放回到卡组最下方，不支付费用登场 1 只“基兹兽XT”？",
        ),
        RECUR_RETURN_PICK: PromptRef (
            "Choose 2 cards with [Gizmon] in their names in your trash to return to the bottom of the deck",
                "デッキの下に戻すトラッシュの名称に[ギズモン]を含むカードを2枚選ぶ",
                "選擇要放回卡組下面的廢卡區中名稱包含「基茲獸」的2張卡片",
                "选择要放回到卡组最下方的废弃区中名称中包含“基兹兽”的2张卡牌",
        ),
        RECUR_PLAY_PICK: PromptRef (
            "Choose a [Gizmon: XT] in your trash to play for free",
                "コストを支払わず登場させる、トラッシュの「ギズモン:XT」を選ぶ",
                "選擇廢卡區中不需耗費消耗值登場的「基茲獸XT」",
                "选择废弃区中不支付费用登场的“基兹兽XT”",
        ),
    }
    bt13_084("BT13-084") {
        DIGIVOLVE_GATE: PromptRef (
            "Delete 1 of your other purple Digimon so this Digimon may digivolve into a Digimon card with [Belphemon] in its name in your hand without paying the cost?",
                "他の紫の自分のデジモンを1体消滅させ、このデジモンを自分の手札の名称に「ベルフェモン」を含むデジモンカードにコストを支払わずに進化させる？",
                "消滅 1 隻我方其他紫色數碼寶貝，使此數碼寶貝不需耗費消耗值進化成我方手牌中名稱包含「貝爾菲獸」的數碼寶貝卡？",
                "消灭 1 只我方其他紫色数码宝贝，使此数码宝贝不支付费用进化成我方手牌中名称中包含“贝尔菲兽”的数码宝贝卡牌？",
        ),
        DELETE_PICK: PromptRef (
            "Choose 1 of your other purple Digimon to delete",
                "消滅させる他の紫の自分のデジモンを1体選ぶ",
                "選擇要消滅的我方其他紫色數碼寶貝 1 隻",
                "选择要消灭的我方其他紫色数码宝贝 1 只",
        ),
        BELPHEMON_PICK: PromptRef (
            "Choose the Digimon card with [Belphemon] in its name in your hand to digivolve into",
                "進化先となる、自分の手札の名称に「ベルフェモン」を含むデジモンカードを選ぶ",
                "選擇要進化成的我方手牌中名稱包含「貝爾菲獸」的數碼寶貝卡",
                "选择要进化成的我方手牌中名称中包含“贝尔菲兽”的数码宝贝卡牌",
        ),
        RECUR_GATE: PromptRef (
            "Play 1 level 4 or lower purple Digimon card from your trash without paying the cost?",
                "自分のトラッシュの紫のLv.4以下のデジモンカード1枚をコストを支払わずに登場させる？",
                "不需耗費消耗值登場我方廢卡區中 1 張紫色Lv.4以下的數碼寶貝卡？",
                "不支付费用登场我方废弃区中 1 张等级不高于Lv.4的紫色数码宝贝卡牌？",
        ),
    }
    bt13_085("BT13-085") {
        DIGIVOLVE_GATE: PromptRef (
            "Digivolve this Digimon into [Ravemon] in your trash for the digivolution cost?",
                "このデジモンをトラッシュの[レイヴモン]に進化コストを支払って進化する？",
                "耗費進化消耗值，使此數碼寶貝進化成我方廢卡區中的「鴉神獸」？",
                "支付进化费用，使此数码宝贝进化成废弃区中的「渡鸦兽」？",
        ),
        DIGIVOLVE_PICK: PromptRef (
            "Choose the [Ravemon] in your trash to digivolve into",
                "進化先となる、トラッシュの[レイヴモン]を選ぶ",
                "選擇要進化成的、廢卡區中的「鴉神獸」",
                "选择要进化成的、废弃区中的「渡鸦兽」",
        ),
        RECUR_GATE: PromptRef (
            "Play 1 level 4 or lower purple Digimon card from your trash without paying the cost?",
                "自分のトラッシュの紫のLv.4以下のデジモンカード1枚をコストを支払わず登場させる？",
                "從我方廢卡區中，將1張紫色Lv.4以下的數碼寶貝卡不需耗費消耗值登場？",
                "从我方废弃区中，不支付费用登场1张等级不高于Lv.4的紫色数码宝贝卡牌？",
        ),
    }
    bt13_086("BT13-086") {
        PLAY_COST_GATE: PromptRef (
            "Delete 1 of your level 4 Digimon to reduce this card's play cost by 6?",
                "自分のLv.4のデジモンを1体消滅させ、このカードの登場コストを-6する？",
                "消滅 1 隻我方 Lv.4 數碼寶貝，使此卡的登場消耗值 -6？",
                "消灭 1 只我方 Lv.4 数码宝贝，使此卡的登场费用 -6？",
        ),
        PLAY_COST_PICK: PromptRef (
            "Choose 1 of your level 4 Digimon to delete",
                "消滅する自分のLv.4のデジモンを1体選ぶ",
                "選擇要消滅的我方 Lv.4 數碼寶貝 1 隻",
                "选择要消灭的我方 Lv.4 数码宝贝 1 只",
        ),
        PLAY_KURATA: PromptRef (
            "Choose [Akihiro Kurata] in your trash to play for free",
                "コストを支払わず登場させる[倉田明宏]を選ぶ",
                "選擇廢卡區中不需耗費消耗值登場的「倉田明宏」",
                "选择废弃区中不支付费用登场的“仓田明宏”",
        ),
        RECUR_GATE: PromptRef (
            "Play 1 [ProtoGizmon] from your trash for free?",
                "トラッシュの[プロトギズモン]1枚をコストを支払わず登場させる？",
                "不需耗費消耗值登場廢卡區中的「原型基茲獸」1 隻？",
                "不支付费用登场废弃区中的“原型基兹兽”1 只？",
        ),
        RECUR_PICK: PromptRef (
            "Choose a [ProtoGizmon] in your trash to play for free",
                "コストを支払わず登場させる[プロトギズモン]を選ぶ",
                "選擇廢卡區中不需耗費消耗值登場的「原型基茲獸」",
                "选择废弃区中不支付费用登场的“原型基兹兽”",
        ),
    }
    bt13_087("BT13-087") {
        GROUP_ADD_LUCEMON_RK: HeadingRef (
            "cards with [Lucemon] in their names or the [Royal Knight] trait",
                "名称に「ルーチェモン」を含むか、特徴に「ロイヤルナイツ」を持つカード",
                "名稱包含「光明獸」、或擁有「皇家騎士」特徵的卡片",
                "名称中包含“光明兽”或拥有“皇家骑士”特征的卡牌",
        ),
        ADD_PICK: PromptRef (
            "Add 2 revealed cards with [Lucemon] in their names or the [Royal Knight] trait to your hand",
                "オープンした名称に「ルーチェモン」を含むか、特徴に「ロイヤルナイツ」を持つカードを2枚手札に加える",
                "將翻開的 2 張名稱包含「光明獸」或擁有「皇家騎士」特徵的卡片加入手牌",
                "将翻开的 2 张名称中包含“光明兽”或拥有“皇家骑士”特征的卡牌加入手牌",
        ),
    }
    bt13_088("BT13-088") {
        PLACE_GATE: PromptRef (
            "Place 1 [Belphemon: Rage Mode] from your trash as this Digimon's top digivolution card (it can't attack and isn't affected by opponent's effects until end of opponent's next turn)?",
                "自分のトラッシュの「ベルフェモン:レイジモード」1枚をこのデジモンの進化元の上に置く？（次の相手のターン終了までアタックできず、相手の効果を受けない）",
                "將我方廢卡區1張「貝爾菲獸：憤怒型態」放置在此數碼寶貝的進化元上面？（在下一個對方回合結束前無法攻擊且不受對方的效果影響）",
                "将我方废弃区1张“贝尔菲兽：愤怒形态”置于此数码宝贝的进化源最上方？（直到下个对方的回合结束为止无法攻击且不受对方效果影响）",
        ),
        END_ATTACK_GATE: PromptRef (
            "Trash 2 cards in your hand to end the attack?",
                "手札を2枚破棄して、そのアタックを終わらせる？",
                "廢除我方2張手牌，結束該攻擊？",
                "丢弃我方2张手牌，结束该攻击？",
        ),
        END_ATTACK_PICK: PromptRef (
            "Choose 2 cards in your hand to trash",
                "破棄する手札を2枚選ぶ",
                "選擇我方2張手牌廢除",
                "选择我方2张手牌丢弃",
        ),
        PLACE_PICK: PromptRef (
            "Choose 1 [Belphemon: Rage Mode] card in your trash to place as the top digivolution card", "進化元の上に置く自分のトラッシュの「ベルフェモン:レイジモード」1枚を選ぶ", "選擇我方廢卡區中1張「貝爾菲獸：憤怒型態」放置在進化元上面", "选择我方废弃区中1张“贝尔菲兽：愤怒形态”置于进化源最上方",
        ),
    }
    bt13_089("BT13-089") {
        SCHEDULE_GATE: PromptRef (
            "Delete this Digimon (it has a [Bird]/[Avian] digivolution card) to schedule playing 1 [Ravemon] from your trash for free at the next end of your opponent's turn?",
                "特徴に「鳥」を含むカードを進化元に持つこのデジモンを消滅させ、次の相手のターン終了時にトラッシュの「レイヴモン」1枚をコストを支払わずに登場させる予約をする？",
                "消滅此進化元中含有「鳥」特徵卡片的數碼寶貝，於下一個對方回合結束時從廢卡區不需耗費消耗值登場 1 張「鴉神獸」？",
                "消灭此进化源中存在特征中包含“鸟”的卡牌的数码宝贝，于下个对方的回合结束时从废弃区不支付费用登场 1 张“渡鸦兽”？",
        ),
        RECUR_GATE: PromptRef (
            "Play 1 [Falcomon] or [Keenan Crier] from your hand or trash for free?",
                "手札かトラッシュの[ファルコモン]か[イクト]1枚をコストを支払わず登場させる？",
                "不需耗費消耗值登場手牌或廢卡區 1 張「夜鷹獸」或「郁人」？",
                "不支付费用登场手牌或废弃区 1 张“猎鹰兽”或“郁人”？",
        ),
    }
