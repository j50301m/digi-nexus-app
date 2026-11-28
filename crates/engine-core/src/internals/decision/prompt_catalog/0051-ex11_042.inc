    ex11_042("EX11-042") {
        PLAY_GATE: PromptRef (
            "Play 1 [Maquinamon] from your hand or this Digimon's link cards without paying the cost?",
                "手札かこのデジモンのリンクカードから[マキナモン]を1枚コストを支払わずに登場させる？",
                "從我方手牌中或此數碼寶貝的連線卡片中，不需耗費消耗值登場1張「瑪奇納獸」？",
                "从我方手牌中或此数码宝贝的链接卡牌中，不支付费用登场1张“玛机那兽”？",
        ),
        PLAY_PICK: PromptRef (
            "Choose 1 [Maquinamon] from your hand or this Digimon's link cards to play without paying the cost",
                "手札かこのデジモンのリンクカードから、コストを支払わずに登場させる「マキナモン」1枚を選ぶ",
                "從我方手牌中或此數碼寶貝的連線卡片中，選擇1張「瑪奇納獸」，不需耗費消耗值登場",
                "从我方手牌中或此数码宝贝的链接卡牌中，选择1张“玛机那兽”，不支付费用登场",
        ),
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with a play cost of 5 or less to delete",
                "消滅させる、登場コスト5以下の相手のデジモンを1体選ぶ",
                "選擇對方1隻登場消耗值5以下的數碼寶貝消滅",
                "选择对方1只登场费用不高于5的数码宝贝消灭",
        ),
        REDIRECT_GATE: PromptRef (
            "Change the attack target to this Digimon?",
                "アタック対象をこのデジモンに変更する？",
                "將攻擊對象變更為此數碼寶貝？",
                "将攻击目标变更为此数码宝贝？",
        ),
    }
    ex11_043("EX11-043") {
        RETURN_PICK: PromptRef (
            "Choose 1 of your opponent's lowest play cost Digimon to return to the bottom of the deck",
                "デッキの下に戻す、最も登場コストの低い相手のデジモン1体を選ぶ",
                "選擇對方 1 隻登場消耗值最低的數碼寶貝，放回卡組下面",
                "选择对方 1 只登场费用最低的数码宝贝，放回到其卡组最下方",
        ),
        PLACE_GATE: PromptRef (
            "Place this Digimon's top stacked card face up as the bottom security card?",
                "このデジモンに重ねられているカードを上から1枚、自分のセキュリティの下に表向きで置く？",
                "將疊放在此數碼寶貝最上面的 1 張卡片正面朝上放置在我方安全區下面？",
                "将重叠在此数码宝贝最上方的 1 张卡牌正面朝上置于我方安防区最下方？",
        ),
    }
    ex11_044("EX11-044") {
        TRASH_GATE: PromptRef (
            "Trash 3 cards with the [Mineral] or [Rock] trait from your Digimon's digivolution cards to delete 1 of your opponent's highest play cost Digimon or Tamers?",
                "自分のデジモンの進化元から特徴に「鉱物型」か「鉱石型」を持つカード3枚を破棄し、最も登場コストが高い相手のデジモンかテイマー1体を消滅させる？",
                "從我方數碼寶貝的進化元廢除3張擁有「礦物型」或「礦石型」特徵的卡片，消滅對方1隻登場消耗值最高的數碼寶貝或馴獸師？",
                "从我方数码宝贝的进化源丢弃3张拥有“矿物型”或“矿石型”特征的卡牌，消灭对方1只登场费用最高的数码宝贝或驯兽师？",
        ),
        TRASH_PICK: PromptRef (
            "Choose 3 cards with the [Mineral] or [Rock] trait from your Digimon's digivolution cards to trash as the cost",
                "コストとして破棄する、自分のデジモンの進化元の、特徴に「鉱物型」か「鉱石型」を持つカード3枚を選ぶ",
                "從我方數碼寶貝的進化元中，選擇要作為代價廢除的3張擁有「礦物型」或「礦石型」特徵的卡片",
                "从我方数码宝贝的进化源中，选择要作为代价丢弃的3张拥有“矿物型”或“矿石型”特征的卡牌",
        ),
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's highest play cost Digimon or Tamers to delete",
                "消滅させる、最も登場コストが高い相手のデジモンかテイマーを1体選ぶ",
                "選擇要消滅的 1 隻登場消耗值最高的對方數碼寶貝或馴獸師",
                "选择要消灭的 1 只登场费用最高的对方数码宝贝或驯兽师",
        ),
        PLACE_LABEL: PromptRef (
            "Choose 3 cards with the [Mineral] or [Rock] trait from your trash to place as this Digimon's bottom digivolution cards",
                "自分のトラッシュから、このデジモンの進化元の下に置く、特徴に「鉱物型」か「鉱石型」を持つカード3枚を選ぶ",
                "從我方廢卡區，選擇要放置在此數碼寶貝進化元最下面的3張擁有「礦物型」或「礦石型」特徵的卡片",
                "从我方废弃区，选择要置于此数码宝贝进化源最下方的3张拥有“矿物型”或“矿石型”特征的卡牌",
        ),
    }
    ex11_045("EX11-045") {
        DEDIGIVOLVE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to ＜De-Digivolve 2＞",
                "≪退化2≫させる相手のデジモンを1体選ぶ",
                "選擇要進行《退化2》的 1 隻對方數碼寶貝",
                "选择要进行《退化2》的 1 只对方数码宝贝",
        ),
        CANT_DIGIVOLVE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon or Tamers that can't digivolve until their turn ends",
                "相手のターン終了まで進化できなくする相手のデジモンかテイマーを1体選ぶ",
                "選擇 1 隻對方數碼寶貝或馴獸師，直到對方回合結束無法進化",
                "选择 1 只对方数码宝贝或驯兽师，直到对方的回合结束无法进化",
        ),
        DIGIVOLVE_GATE: PromptRef (
            "Digivolve 1 of your other Digimon into a green Digimon card with [Maquinamon] in its text in your hand without paying the cost?",
                "他の自分のデジモン1体を、手札の「マキナモン」の記述がある緑のデジモンカードにコストを支払わずに進化させる？",
                "將我方1隻其他的數碼寶貝，不需耗費消耗值進化成我方手牌中有記載「瑪奇納獸」的綠色數碼寶貝卡？",
                "将我方另1只数码宝贝，不支付费用进化成我方手牌中记述有“玛机那兽”的绿色数码宝贝卡牌？",
        ),
        TARGET_PICK: PromptRef (
            "Choose the green Digimon card with [Maquinamon] in its text in your hand to digivolve into",
                "進化先にする、手札の緑の[マキナモン]の記述があるデジモンカードを1枚選ぶ",
                "選擇要進化成的、手牌中綠色、有記載「瑪奇納獸」的數碼寶貝卡",
                "选择要进化成的、手牌中绿色、记述有「玛机那兽」的数码宝贝卡牌",
        ),
        SOURCE_PICK: PromptRef (
            "Choose 1 of your other Digimon to digivolve into that card",
                "そのカードに進化させる他の自分のデジモン1体を選ぶ",
                "選擇我方1隻其他的數碼寶貝進化成該卡",
                "选择我方另1只数码宝贝进化成该卡牌",
        ),
        INHERITED_DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's lowest play cost Digimon to delete",
                "消滅させる、最も登場コストの低い相手のデジモン1体を選ぶ",
                "選擇對方1隻登場消耗值最低的數碼寶貝消滅",
                "选择对方1只登场费用最低的数码宝贝消灭",
        ),
    }
    ex11_046("EX11-046") {
        KEEP_PICK: PromptRef (
            "Choose 1 of your opponent's highest play cost Digimon to keep (all their other Digimon are deleted)",
                "残す、最も登場コストの高い相手のデジモン1体を選ぶ（選んだデジモン以外の相手のデジモン全てを消滅させる）",
                "選擇要保留的對方 1 隻登場消耗值最高的數碼寶貝（其餘對方數碼寶貝全部消滅）",
                "选择要保留的对方 1 只登场费用最高的数码宝贝（其余对方数码宝贝全部消灭）",
        ),
        DIGIVOLVE_GATE: PromptRef (
            "Digivolve this Digimon into [Galacticmon] in your hand or trash, ignoring digivolution requirements and without paying the cost?",
                "手札かトラッシュの[ラグナモン]に、進化条件を無視してコストを支払わずこのデジモンを進化させる？",
                "無視進化條件，將此數碼寶貝不需耗費消耗值進化成手牌或廢卡區中的「末日浩劫獸」？",
                "将此数码宝贝无视进化条件且不支付费用进化成手牌或废弃区中的“诸神黄昏兽”？",
        ),
        DIGIVOLVE_PICK: PromptRef (
            "Choose the [Galacticmon] card in your hand or trash to digivolve into",
                "進化先にする、手札かトラッシュの[ラグナモン]を1枚選ぶ",
                "選擇要進化成的手牌或廢卡區的[末日浩劫獸]卡",
                "选择要进化成的手牌或废弃区中的“诸神黄昏兽”卡牌",
        ),
    }
    ex11_047("EX11-047") {
        TRASH_ONE_PICK: PromptRef (
            "Trash 1 card from your hand",
                "自分の手札を1枚破棄する",
                "廢除 我方手牌1張",
                "丢弃 我方的1张手牌",
        ),
    }
    ex11_048("EX11-048") {
        GRANT_PICK: PromptRef (
            "Choose 1 of your Digimon with the [Ghost] trait to gain ＜Retaliation＞ until your opponent's turn ends",
                "≪道連れ≫を得る、[ゴースト型]特徴の自分のデジモンを1体選ぶ（相手のターン終了時まで）",
                "選擇我方1隻擁有「幽靈型」特徵的數碼寶貝，在對方回合結束前，使其獲得《同行》",
                "选择我方1只拥有“幽灵型”特征的数码宝贝，直到对方的回合结束为止，使其获得《同归于尽》效果",
        ),
    }
    ex11_049("EX11-049") {
        TRASH_TWO_PICK: PromptRef (
            "Trash 2 cards from your hand",
                "手札を2枚破棄する",
                "廢除 2 張你的手牌",
                "丢弃 2 张你的手牌",
        ),
        DIGIVOLVE_PICK: PromptRef (
            "Choose the [Dark Dragon]/[Evil Dragon] trait Digimon card in your trash to digivolve into (digivolution cost reduced by 2)",
                "進化先の、トラッシュの[魔竜型]/[邪竜型]特徴のデジモンカードを選ぶ（進化コスト-2）",
                "選擇要進化成的、你的廢卡區中擁有「魔龍型」/「邪龍型」特徵的數碼寶貝卡（進化消耗值 -2）",
                "选择要进化成的、废弃区中[魔龙型]/[邪龙型]特征的数码宝贝卡牌（进化费用 -2）",
        ),
    }
    ex11_050("EX11-050") {
        TRASH_TWO_PICK: PromptRef (
            "Trash 2 cards from your hand",
                "自分の手札を2枚破棄する",
                "廢除 我方手牌2張",
                "丢弃 我方的2张手牌",
        ),
        CAP_PICK: PromptRef (
            "Choose 1 of your Digimon with the [Dark Dragon] or [Evil Dragon] trait whose DP will be the deletion maximum",
                "消滅DP上限となる、特徴に「魔竜型」か「邪竜型」を持つ自分のデジモン1体を選ぶ",
                "選擇我方1隻擁有「魔龍型」或「邪龍型」特徵的數碼寶貝，以其DP值作為消滅上限",
                "选择我方1只拥有“魔龙型”或“邪龙型”特征的数码宝贝，以其DP作为消灭上限",
        ),
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with DP at most your chosen Digimon's DP to delete",
                "選んだデジモンのDP以下のDPの、消滅させる相手のデジモン1体を選ぶ",
                "選擇要消滅的對方1隻DP值低於等於所選數碼寶貝DP值的數碼寶貝",
                "选择要消灭的对方1只DP不高于所选数码宝贝DP的数码宝贝",
        ),
    }
    ex11_051("EX11-051") {
        LOWEST_PICK: PromptRef (
            "Choose 1 of your opponent's lowest-level Digimon to delete",
                "消滅させる、最もLv.の低い相手のデジモン1体を選ぶ",
                "選擇對方1隻Lv.最低的數碼寶貝消滅",
                "选择对方1只Lv.数值最低的数码宝贝消灭",
        ),
        DIGIVOLVE_GATE: PromptRef (
            "Digivolve 1 of your [Ghost] trait Digimon into a [Ghost] trait Digimon card in your hand without paying the cost?",
                "[ゴースト型]特徴の自分のデジモン1体を、手札の[ゴースト型]特徴のデジモンカードにコストを支払わず進化させる？",
                "將我方1隻擁有「幽靈型」特徵的數碼寶貝，不需耗費消耗值進化成我方手牌中擁有「幽靈型」特徵的數碼寶貝卡？",
                "将我方1只拥有“幽灵型”特征的数码宝贝，不支付费用进化成我方手牌中拥有“幽灵型”特征的数码宝贝卡牌？",
        ),
        SOURCE_PICK: PromptRef (
            "Choose 1 of your [Ghost] trait Digimon to digivolve into a [Ghost] trait Digimon card in your hand without paying the cost",
                "手札の特徴に「ゴースト型」を持つデジモンカードにコストを支払わずに進化させる、特徴に「ゴースト型」を持つ自分のデジモン1体を選ぶ",
                "選擇我方1隻擁有「幽靈型」特徵的數碼寶貝，不需耗費消耗值進化成我方手牌中擁有「幽靈型」特徵的數碼寶貝卡",
                "选择我方1只拥有“幽灵型”特征的数码宝贝，不支付费用进化成我方手牌中拥有“幽灵型”特征的数码宝贝卡牌",
        ),
        TARGET_PICK: PromptRef (
            "Choose the [Ghost] trait Digimon card in your hand to digivolve into without paying the cost",
                "コストを支払わずに進化先となる、手札の特徴に「ゴースト型」を持つデジモンカードを選ぶ",
                "選擇我方手牌中擁有「幽靈型」特徵的數碼寶貝卡，不需耗費消耗值進化成該卡",
                "选择我方手牌中拥有“幽灵型”特征的数码宝贝卡牌，不支付费用进化成该卡牌",
        ),
    }
    ex11_052("EX11-052") {
        TRASH_TWO_PICK: PromptRef (
            "Trash 2 cards from your hand",
                "手札を2枚破棄する",
                "廢除 2 張你的手牌",
                "丢弃 2 张你的手牌",
        ),
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's unsuspended Digimon to delete",
                "消滅する、アクティブの相手のデジモンを1体選ぶ",
                "選擇要消滅的、活動狀態的 1 隻對方數碼寶貝",
                "选择要消灭的、活跃状态的 1 只对方数码宝贝",
        ),
    }
    ex11_053("EX11-053") {
        PLACE_GATE: PromptRef (
            "Place 1 Digimon card with the [Royal Knight] trait from your hand as the bottom digivolution card of 1 of your [King Drasil_7D6]s on the field to ＜Draw 1＞?",
                "自分の手札から、特徴に「ロイヤルナイツ」を持つデジモンカード1枚をエリアの自分の「イグドラシル_7D6」の進化元の下に置いて、≪1ドロー≫する？",
                "從我方手牌，將1張擁有「皇家騎士」特徵的數碼寶貝卡片放置在我方區域中1隻「世界樹＿7D6」進化元最下面，以《1抽》？",
                "从我方手牌，将1张拥有“皇家骑士”特征的数码宝贝卡牌置于我方区域中1只“世界树_7D6”进化源最下方，并《抽1张卡》？",
        ),
        PLACE_HAND_PICK: PromptRef (
            "Choose 1 Digimon card with the [Royal Knight] trait in your hand to place as a bottom digivolution card",
                "自分の手札から、進化元の下に置く、特徴に「ロイヤルナイツ」を持つデジモンカード1枚を選ぶ",
                "從我方手牌，選擇要放置在進化元最下面的1張擁有「皇家騎士」特徵的數碼寶貝卡片",
                "从我方手牌，选择要置于进化源最下方的1张拥有“皇家骑士”特征的数码宝贝卡牌",
        ),
        PLACE_HOST_PICK: PromptRef (
            "Choose 1 of your [King Drasil_7D6]s on the field to place the card under",
                "カードを進化元の下に置く、エリアの自分の「イグドラシル_7D6」1体を選ぶ",
                "選擇我方區域中要放置卡片在進化元最下面的1隻「世界樹＿7D6」",
                "选择我方区域中要将卡牌置于进化源最下方的1只“世界树_7D6”",
        ),
        PLAY_GATE: PromptRef (
            "Play 1 [Omnimon (X Antibody)] from your hand or under your [King Drasil_7D6]s on the field without paying the cost, then place this card as the played Digimon's bottom digivolution card?",
                "自分の手札かエリアの自分の「イグドラシル_7D6」の下から「オメガモンX抗体」1枚をコストを支払わずに登場させ、その後、このカードを登場したデジモンの進化元の下に置く？",
                "從我方手牌或我方區域中「世界樹＿7D6」下面，不需耗費消耗值登場1張「奧米加獸X抗體」，之後將此卡片放置在登場的數碼寶貝進化元最下面？",
                "从我方手牌或我方区域中的“世界树_7D6”下方，不支付费用登场1张“奥米加兽X抗体”，此后将此卡牌置于登场数码宝贝进化源最下方？",
        ),
        PLAY_PICK: PromptRef (
            "Choose 1 [Omnimon (X Antibody)] from your hand or under your [King Drasil_7D6]s on the field to play without paying the cost",
                "自分の手札かエリアの自分の「イグドラシル_7D6」の下から、コストを支払わずに登場させる「オメガモンX抗体」1枚を選ぶ",
                "從我方手牌或我方區域中「世界樹＿7D6」下面，選擇要不需耗費消耗值登場的1張「奧米加獸X抗體」",
                "从我方手牌或我方区域中的“世界树_7D6”下方，选择要不支付费用登场的1张“奥米加兽X抗体”",
        ),
    }
    ex11_054("EX11-054") {
        SUSPEND_GATE: PromptRef (
            "Suspend this Tamer to ＜Draw 1＞, then give 1 of your ＜Progress＞ Digimon +3000 DP for the turn?",
                "このテイマーをレストさせることで、≪1ドロー≫し、さらにターン終了まで、≪プログレス≫を持つ自分のデジモン1体をDP+3000する？",
                "使此馴獸師休息，《1抽》，之後在這個回合，使我方1隻持有《提升》的數碼寶貝的DP值+3000？",
                "将此驯兽师转换为休息状态，《抽1张卡》，接着在本回合，使我方1只拥有《进程》效果的数码宝贝DP+3000？",
        ),
        DP_PICK: PromptRef (
            "Choose 1 of your Digimon with ＜Progress＞ to gain +3000 DP for the turn",
                "このターン、DP+3000する≪プログレス≫を持つ自分のデジモンを1体選ぶ",
                "選擇我方1隻持有《提升》的數碼寶貝，在這個回合，其DP值+3000",
                "选择我方1只拥有《进程》效果的数码宝贝，在本回合，其DP+3000",
        ),
    }
    ex11_055("EX11-055") {
        TRASH_COST_GATE: PromptRef (
            "Trash 1 [Composite] or [Wicked God] trait card from your hand to ＜Draw 1＞ and gain 1 memory?",
                "手札の[合成型]か[邪神型]の特徴を持つカードを1枚破棄して、≪1ドロー≫し、メモリー+1する？",
                "廢除你的手牌中 1 張擁有「合成型」或「邪神型」特徵的卡片，《1抽》，記憶體+1？",
                "丢弃你的手牌中 1 张拥有“合成型”或“邪神型”特征的卡牌，《抽1张卡》，内存值+1？",
        ),
        TRASH_COST_PICK: PromptRef (
            "Choose 1 [Composite] or [Wicked God] trait card in your hand to trash (cost) to ＜Draw 1＞ and gain 1 memory",
                "≪1ドロー≫しメモリー+1するため、コストとして破棄する手札の[合成型]か[邪神型]の特徴を持つカードを1枚選ぶ",
                "選擇你的手牌中 1 張擁有「合成型」或「邪神型」特徵的卡片作為費用廢除，以《1抽》，記憶體+1",
                "选择你的手牌中 1 张拥有“合成型”或“邪神型”特征的卡牌作为费用丢弃，以《抽1张卡》，内存值+1",
        ),
        PLAY_GATE: PromptRef (
            "Suspend this Tamer, then you may play 1 [Gazimon] or [Gizamon] from your hand without paying the cost?",
                "このテイマーをレストさせることで、自分の手札から「ガジモン」/「ギザモン」1枚をコストを支払わずに登場できる？",
                "使此馴獸師休息，可從你的手牌不需耗費消耗值登場 1 張「加支獸」或「基剎獸」？",
                "将此驯兽师转换为休息状态，并可以从你的手牌不支付费用登场 1 张“加支兽”或“锯齿兽”？",
        ),
    }
    ex11_056("EX11-056") {
        SUSPEND_GATE: PromptRef (
            "Suspend this Tamer? You may hatch in your breeding area. After, 1 of your Digimon in the breeding area may digivolve into a Digimon card in your hand with [Tyrannomon] in its name or the [Reptile] or [Dinosaur] trait without paying the cost.",
                "このテイマーをレストさせる？自分の育成エリアに孵化できる。さらに、育成エリアの自分のデジモン1体を自分の手札の、名称に「ティラノモン」を含むか特徴に「爬虫類型」か「恐竜型」を持つデジモンカードにコストを支払わずに進化できる。",
                "使此馴獸師休息？可在我方育成區孵化。而且，我方育成區1隻數碼寶貝可不需耗費消耗值進化成我方手牌中名稱包含「巨龍獸」或擁有「爬蟲類型」或「恐龍型」特徵的數碼寶貝卡片。",
                "将此驯兽师转换为休息状态？可以在我方养成区中孵化。接着，可以不支付费用将我方养成区中的1只数码宝贝进化成我方手牌中名称中包含“巨龙兽”或拥有“爬虫类型”或“恐龙型”特征的数码宝贝卡牌。",
        ),
        HATCH_GATE: PromptRef (
            "Hatch in your breeding area?",
                "自分の育成エリアで孵化する？",
                "在我方育成區孵化？",
                "在我方养成区孵化？",
        ),
        DIGIV_PICK: PromptRef (
            "Choose 1 Digimon card in your hand with [Tyrannomon] in its name or the [Reptile] or [Dinosaur] trait for your breeding-area Digimon to digivolve into without paying the cost",
                "自分の手札から、育成エリアの自分のデジモンがコストを支払わずに進化する、名称に「ティラノモン」を含むか特徴に「爬虫類型」か「恐竜型」を持つデジモンカード1枚を選ぶ",
                "從我方手牌，選擇我方育成區數碼寶貝要不需耗費消耗值進化成的1張名稱包含「巨龍獸」或擁有「爬蟲類型」或「恐龍型」特徵的數碼寶貝卡片",
                "从我方手牌，选择我方养成区数码宝贝要不支付费用进化成的1张名称中包含“巨龙兽”或拥有“爬虫类型”或“恐龙型”特征的数码宝贝卡牌",
        ),
    }
    ex11_057("EX11-057") {
        TRASH_PICK: PromptRef (
            "Choose the digivolution cards to trash from your opponent's Digimon (1 per your [Ice-Snow] trait Digimon)",
                "相手のデジモンから破棄する進化元カードを選ぶ（特徴に「氷雪型」を持つ自分のデジモン1体ごとに1枚）",
                "選擇要從對方數碼寶貝的進化元中廢除的卡片（我方每有1隻擁有「冰雪型」特徵的數碼寶貝，廢除1張）",
                "选择要从对方数码宝贝的进化源中丢弃的卡牌（我方每存在1只拥有“冰雪型”特征的数码宝贝，丢弃1张）",
        ),
        SUSPEND_GATE: PromptRef (
            "Suspend this Tamer to gain 1 memory?",
                "このテイマーをレストさせることで、メモリー+1？",
                "使此馴獸師休息，記憶體+1？",
                "将此驯兽师转换为休息状态，内存值+1？",
        ),
    }
    ex11_058("EX11-058") {
        PLACE_GATE: PromptRef (
            "Place 1 level 5 or lower card with [Aqua] or [Sea Animal] in any of its traits from your hand as the bottom digivolution card of 1 of your Digimon with [Aqua] or [Sea Animal] in any of its traits to gain 1 memory?",
                "手札の特徴に「水棲」を含むLv.5以下のカード1枚を、特徴に「水棲」を含む自分のデジモン1体の進化元の一番下に置いてメモリー+1する？",
                "將手牌 1 張含有「水棲」特徵Lv.5以下的卡片放置在 1 隻我方含有「水棲」特徵的數碼寶貝進化元最下面，記憶體+1？",
                "将手牌 1 张特征中包含“水栖”且等级不高于Lv.5的卡牌置于 1 只我方特征中包含“水栖”的数码宝贝进化源最下方，内存值+1？",
        ),
        HAND_PICK: PromptRef (
            "Choose 1 level 5 or lower card with [Aqua] or [Sea Animal] in any of its traits in your hand to place as a bottom digivolution card",
                "進化元の一番下に置く、手札の特徴に「水棲」を含むLv.5以下のカードを1枚選ぶ",
                "選擇要放置在進化元最下面的手牌含有「水棲」特徵Lv.5以下的卡片",
                "选择要置于进化源最下方的手牌中特征中包含“水栖”且等级不高于Lv.5的卡牌",
        ),
        HOST_PICK: PromptRef (
            "Choose 1 of your Digimon with [Aqua] or [Sea Animal] in any of its traits to place the card as its bottom digivolution card",
                "カードを置く、特徴に「水棲」を含む自分のデジモンを1体選ぶ",
                "選擇要放置卡片的 1 隻我方含有「水棲」特徵的數碼寶貝",
                "选择要放置卡牌的 1 只我方特征中包含“水栖”的数码宝贝",
        ),
        SUSPEND_GATE: PromptRef (
            "Suspend this Tamer to ＜Draw 1＞; if this effect triggered from a Digimon played by ＜Decode＞, 1 of your opponent's Digimon can't suspend until their turn ends?",
                "このテイマーをレストさせることで≪1ドロー≫し、この効果が≪デコード≫で登場したデジモンによって誘発していたなら、相手のターン終了まで相手のデジモン1体をレストできなくする？",
                "使此馴獸師休息以《1抽》；若此效果因《解碼》登場的數碼寶貝而觸發，在對方回合結束前，對方 1 隻數碼寶貝無法休息？",
                "将此驯兽师转换为休息状态以《抽1张卡》；若此效果因通过《解码》登场的数码宝贝而触发，则直到对方的回合结束为止，对方的 1 只数码宝贝无法转换为休息状态？",
        ),
        DECODE_LOCK_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon so it can't suspend until their turn ends",
                "相手のターン終了までレストできなくなる相手のデジモン1体を選ぶ",
                "選擇 1 隻對方數碼寶貝，使其在對方回合結束前無法休息",
                "选择对方的 1 只数码宝贝，使其直到对方的回合结束为止无法转换为休息状态",
        ),
    }
    ex11_059("EX11-059") {
        GROUP_NSO_DIGIMON: HeadingRef (
            "1 of your [NSo] trait Digimon",
                "特徴に「NSo」を持つ自分のデジモン1体",
                "我方1隻擁有「NSo」特徵的數碼寶貝",
                "我方1只拥有“NSo”特征的数码宝贝",
        ),
        GROUP_NSO_TRASH_CARD: HeadingRef (
            "1 [NSo] trait Digimon card in the trash",
                "トラッシュの特徴に「NSo」を持つデジモンカード1枚",
                "1張廢卡區中擁有「NSo」特徵的數碼寶貝卡",
                "废弃区中1张拥有“NSo”特征的数码宝贝卡牌",
        ),
        TRASH_GATE: PromptRef (
            "Trash 1 card with the [NSo] trait from your hand to ＜Draw 1＞ and gain 1 memory?",
                "自分の手札から特徴に「NSo」を持つカード1枚を破棄して、≪1ドロー≫し、メモリー+1する？",
                "從我方手牌廢除1張擁有「NSo」特徵的卡片，《1抽》、記憶體+1？",
                "从我方手牌丢弃1张拥有“NSo”特征的卡牌，并《抽1张卡》，且内存值+1？",
        ),
        TRASH_PICK: PromptRef (
            "Choose 1 card with the [NSo] trait in your hand to trash — ＜Draw 1＞ and gain 1 memory",
                "≪1ドロー≫しメモリー+1するため、自分の手札から特徴に「NSo」を持つカード1枚を選んで破棄する",
                "選擇要廢除的我方手牌1張擁有「NSo」特徵的卡片，《1抽》、記憶體+1",
                "选择要丢弃的我方手牌1张拥有“NSo”特征的卡牌，并《抽1张卡》，且内存值+1",
        ),
        DNA_GATE: PromptRef (
            "Suspend this Tamer? Then, 1 of your Digimon with the [NSo] trait and 1 Digimon card with the [NSo] trait in your trash may DNA digivolve into a Digimon card with the [NSo] trait in your hand.",
                "このテイマーをレストさせる？その後、特徴に「NSo」を持つ自分のデジモン1体と自分のトラッシュの特徴に「NSo」を持つデジモンカード1枚で、自分の手札の特徴に「NSo」を持つデジモンカードにジョグレス進化できる。",
                "使此馴獸師休息？之後，可將我方1隻擁有「NSo」特徵的數碼寶貝和我方廢卡區1張擁有「NSo」特徵的數碼寶貝卡片，合體進化成我方手牌中擁有「NSo」特徵的數碼寶貝卡片。",
                "将此驯兽师转换为休息状态？此后，可以将我方1只拥有“NSo”特征的数码宝贝和我方废弃区中1张拥有“NSo”特征的数码宝贝卡牌，合步进化成我方手牌中拥有“NSo”特征的数码宝贝卡牌。",
        ),
        DNA_SET_PROMPT: PromptRef (
            "Choose 1 Digimon card with the [NSo] trait in your hand to DNA digivolve into, 1 of your battle-area Digimon with the [NSo] trait, and 1 Digimon card with the [NSo] trait in your trash as its sources",
                "ジョグレス進化先となる自分の手札の特徴に「NSo」を持つデジモンカード1枚と、進化元となる自分のバトルエリアの特徴に「NSo」を持つデジモン1体と自分のトラッシュの特徴に「NSo」を持つデジモンカード1枚を選ぶ",
                "選擇要合體進化成的我方手牌1張擁有「NSo」特徵的數碼寶貝卡片，以及作為進化元的我方戰鬥區1隻擁有「NSo」特徵的數碼寶貝與我方廢卡區1張擁有「NSo」特徵的數碼寶貝卡片",
                "选择要合步进化成的我方手牌1张拥有“NSo”特征的数码宝贝卡牌，以及作为进化源的我方战斗区1只拥有“NSo”特征的数码宝贝与我方废弃区1张拥有“NSo”特征的数码宝贝卡牌",
        ),
    }
    ex11_060("EX11-060") {
        SUSPEND_GATE: PromptRef (
            "Suspend this Tamer to ＜Draw 1＞? If deleted by ＜Overclock＞, you may then play 1 level 4 or lower [Puppet] trait Digimon card from your hand without paying the cost",
                "このテイマーをレストさせることで、≪1ドロー≫する？≪オーバークロック≫で消滅していたなら、その後、自分の手札から、特徴に「パペット型」を持つLv.4以下のデジモンカード1枚をコストを支払わずに登場できる",
                "使此馴獸師休息，《1抽》？若因《超頻》消滅，之後可從我方手牌中，不需耗費消耗值登場1張擁有「玩偶型」特徵且Lv.4以下的數碼寶貝卡",
                "将此驯兽师转换为休息状态，《抽1张卡》？若是通过《超频》效果被消灭，此后可从我方手牌中，不支付费用登场1张拥有“玩偶型”特征且等级不高于Lv.4的数码宝贝卡牌",
        ),
    }
    ex11_061("EX11-061") {
        SUSPEND_GATE: PromptRef (
            "Suspend this Tamer, then you may play 1 level 3 [Puppet] trait Digimon card from your hand without paying the cost (the Digimon played is deleted at turn end)?",
                "このテイマーをレストさせることで、自分の手札から特徴に「パペット型」を持つLv.3のデジモンカード1枚をコストを支払わずに登場できる？（ターン終了時、この効果で登場したデジモンを消滅させる）",
                "使此馴獸師休息，可從你的手牌不需耗費消耗值登場 1 張擁有「玩偶型」特徵 Lv.3 的數碼寶貝卡？（回合結束時，消滅以此效果登場的數碼寶貝）",
                "将此驯兽师转换为休息状态，并可以从你的手牌不支付费用登场 1 张拥有“玩偶型”特征的 Lv.3 数码宝贝卡牌？（当回合结束时，消灭通过此效果登场的数码宝贝）",
        ),
        PLAY_PICK: PromptRef (
            "Choose 1 level 3 [Puppet] trait Digimon card in your hand to play without paying the cost (the Digimon played is deleted at turn end)",
                "コストを支払わずに登場させる、自分の手札の特徴に「パペット型」を持つLv.3のデジモンカード1枚を選ぶ（ターン終了時、この効果で登場したデジモンを消滅させる）",
                "選擇你的手牌中 1 張擁有「玩偶型」特徵 Lv.3 的數碼寶貝卡，不需耗費消耗值登場（回合結束時，消滅以此效果登場的數碼寶貝）",
                "选择你的手牌中 1 张拥有“玩偶型”特征的 Lv.3 数码宝贝卡牌，不支付费用登场（当回合结束时，消灭通过此效果登场的数码宝贝）",
        ),
    }
    ex11_062("EX11-062") {
        SUSPEND_GATE: PromptRef (
            "Suspend this Tamer? If effects suspended those Digimon, ＜Draw 1＞. After, 1 of your Digimon with [Avian] or [Bird] in any of its traits or the [Vortex Warriors] trait gets +3000 DP until your opponent's turn ends.",
                "このテイマーをレストさせる？そのデジモンが効果でレストしていたなら、≪1ドロー≫。さらに、相手のターン終了まで、特徴に「鳥」を含むか特徴に「ヴォルテクスウォリアー」を持つ自分のデジモン1体をDP+3000。",
                "使此馴獸師休息？若該數碼寶貝因效果休息，《1抽》。而且，在對方回合結束前，使我方1隻含有「鳥」特徵或擁有「渦旋戰士」特徵的數碼寶貝DP值+3000。",
                "将此驯兽师转换为休息状态？若该数码宝贝是因效果转换为休息状态，则《抽1张卡》。接着，直到对方的回合结束为止，使我方1只特征中包含“鸟”或拥有“旋风战士”特征的数码宝贝DP+3000。",
        ),
        DP_PICK: PromptRef (
            "Choose 1 of your Digimon with [Avian] or [Bird] in any of its traits or the [Vortex Warriors] trait to get +3000 DP until your opponent's turn ends",
                "相手のターン終了までDP+3000する、特徴に「鳥」を含むか特徴に「ヴォルテクスウォリアー」を持つ自分のデジモン1体を選ぶ",
                "選擇我方1隻含有「鳥」特徵或擁有「渦旋戰士」特徵的數碼寶貝，在對方回合結束前DP值+3000",
                "选择我方1只特征中包含“鸟”或拥有“旋风战士”特征的数码宝贝，直到对方的回合结束为止DP+3000",
        ),
    }
    ex11_063("EX11-063") {
        PLACE_PICK: PromptRef (
            "Choose 1 [Royal Base] trait Digimon card from your hand to place face up as your bottom security card",
                "自分の手札から、セキュリティの下に表向きで置く、特徴に「ローヤルベース」を持つデジモンカード1枚を選ぶ",
                "從我方手牌中，選擇1張擁有「皇家基地」特徵的數碼寶貝卡，正面朝上放置在我方安全區下面",
                "从我方的手牌中，选择1张拥有“皇家基地”特征的数码宝贝卡牌，正面朝上置于我方安防区最下方",
        ),
        ATTACK_GATE: PromptRef (
            "Suspend this Tamer to give 1 of your [Royal Base] trait Digimon ＜Collision＞ and ＜Piercing＞ for the turn and make it attack?",
                "このテイマーをレストさせることで、ターン終了まで、特徴に「ローヤルベース」を持つ自分のデジモン1体に≪衝突≫と≪貫通≫を与え、そのデジモンでアタックする？",
                "使此馴獸師休息，在這個回合，使我方1隻擁有「皇家基地」特徵的數碼寶貝獲得《衝突》和《貫通》，並使用該數碼寶貝進行攻擊？",
                "将此驯兽师转换为休息状态，在本回合，使我方1只拥有“皇家基地”特征的数码宝贝获得《冲突》和《贯通》效果，并用该数码宝贝进行攻击？",
        ),
        ATTACK_PICK: PromptRef (
            "Choose 1 of your [Royal Base] trait Digimon to gain ＜Collision＞ and ＜Piercing＞ for the turn and attack",
                "ターン終了まで、≪衝突≫と≪貫通≫を得てアタックする、特徴に「ローヤルベース」を持つ自分のデジモン1体を選ぶ",
                "選擇我方1隻擁有「皇家基地」特徵的數碼寶貝，在這個回合，使其獲得《衝突》和《貫通》並進行攻擊",
                "选择我方1只拥有“皇家基地”特征的数码宝贝，在本回合，使其获得《冲突》和《贯通》效果并进行攻击",
        ),
    }
    ex11_064("EX11-064") {
        DIGIVOLVE_GATE: PromptRef (
            "Suspend this Tamer, then that Digimon may digivolve into a [Cyborg] or [Machine] trait Digimon card in your hand (digivolution cost reduced by 1 for each of your opponent's face-up security cards)?",
                "このテイマーをレストさせることで、そのデジモンを手札の特徴に「サイボーグ型」/「マシーン型」を持つデジモンカードに進化できる？（相手の表向きのセキュリティ1枚ごとに、支払う進化コスト-1）",
                "使此馴獸師休息，該數碼寶貝可以進化成手牌中擁有「生化型」/「機械型」特徵的數碼寶貝卡？（對方安全區每有 1 張正面朝上的卡片，耗費進化消耗值 -1）",
                "将此驯兽师转换为休息状态，并可以将该数码宝贝进化成手牌中拥有“改造型”/“机械型”特征的数码宝贝卡牌？（对方每持有 1 张正面朝上的安防卡牌，需支付的进化费用 -1）",
        ),
        DIGIVOLVE_PICK: PromptRef (
            "Choose the [Cyborg]/[Machine] Digimon card in your hand to digivolve that Digimon into",
                "そのデジモンの進化先となる手札の[サイボーグ型]/[マシーン型]デジモンカードを1枚選ぶ",
                "選擇要進化成的手牌[生化型]/[機械型]數碼寶貝卡",
                "选择要进化成的手牌[改造型]/[机械型]数码宝贝卡牌",
        ),
    }
    ex11_065("EX11-065") {
        SUSPEND_GATE: PromptRef (
            "Suspend this Tamer? Then, you may place 1 card with the [Mineral] or [Rock] trait from your hand or trash as that Digimon's bottom digivolution card.",
                "このテイマーをレストさせる？その後、自分の手札かトラッシュから特徴に「鉱物型」か「鉱石型」を持つカード1枚をそのデジモンの進化元の下に置ける。",
                "使此馴獸師休息？之後，可從我方手牌或廢卡區，將1張擁有「礦物型」或「礦石型」特徵的卡片放置在該數碼寶貝進化元最下面。",
                "将此驯兽师转换为休息状态？此后，可以从我方手牌或废弃区，将1张拥有“矿物型”或“矿石型”特征的卡牌置于该数码宝贝进化源最下方。",
        ),
        PLACE_PICK: PromptRef (
            "Choose 1 card with the [Mineral] or [Rock] trait in your hand or trash to place as that Digimon's bottom digivolution card",
                "自分の手札かトラッシュから、そのデジモンの進化元の下に置く、特徴に「鉱物型」か「鉱石型」を持つカード1枚を選ぶ",
                "從我方手牌或廢卡區，選擇要放置在該數碼寶貝進化元最下面的1張擁有「礦物型」或「礦石型」特徵的卡片",
                "从我方手牌或废弃区，选择要置于该数码宝贝进化源最下方的1张拥有“矿物型”或“矿石型”特征的卡牌",
        ),
        PLAYED_HOST_PICK: PromptRef (
            "Choose 1 of those played or digivolved Digimon to place the card under as its bottom digivolution card",
                "その登場か進化したデジモンから、カードを進化元の下に置くデジモン1体を選ぶ",
                "從那些登場或進化的數碼寶貝中，選擇1隻，將卡片放置在其進化元最下面",
                "从那些登场或进化的数码宝贝中，选择1只，将卡牌置于其进化源最下方",
        ),
        TRASH_GATE: PromptRef (
            "Trash 1 card with the [Mineral] or [Rock] trait from your hand or your Digimon's digivolution cards to gain 1 memory?",
                "自分の手札か自分のデジモンの進化元から特徴に「鉱物型」か「鉱石型」を持つカード1枚を破棄してメモリー+1する？",
                "從我方手牌或我方數碼寶貝的進化元，廢除1張擁有「礦物型」或「礦石型」特徵的卡片，記憶體+1？",
                "从我方手牌或我方数码宝贝的进化源，丢弃1张拥有“矿物型”或“矿石型”特征的卡牌，内存值+1？",
        ),
        TRASH_PICK: PromptRef (
            "Choose 1 card with the [Mineral] or [Rock] trait from your hand or your Digimon's digivolution cards to trash",
                "自分の手札か自分のデジモンの進化元から、破棄する、特徴に「鉱物型」か「鉱石型」を持つカード1枚を選ぶ",
                "從我方手牌或我方數碼寶貝的進化元，選擇要廢除的1張擁有「礦物型」或「礦石型」特徵的卡片",
                "从我方手牌或我方数码宝贝的进化源，选择要丢弃的1张拥有“矿物型”或“矿石型”特征的卡牌",
        ),
    }
    ex11_066("EX11-066") {
        PLAYED_HOST_PICK: PromptRef (
            "Choose 1 of the played or digivolved Digimon with [Vemmon] in its text to place all revealed [Vemmon] as its bottom digivolution cards",
                "登場か進化した「ベムモン」の記述があるデジモン1体を選び、オープンした「ベムモン」全てをそのデジモンの進化元の下に置く",
                "選擇登場或進化的其中1隻有記載「異眼獸」的數碼寶貝，將翻開的「異眼獸」全數放置在其進化元下面",
                "选择登场或进化的其中1只记述有“贝姆兽”的数码宝贝，将翻开的所有“贝姆兽”置于其进化源最下方",
        ),
        TRASH_GATE: PromptRef (
            "Trash 1 card with [Vemmon] in its text from your hand to ＜Draw 1＞ and gain 1 memory?",
                "手札の[ベムモン]の記述があるカード1枚を破棄して≪1ドロー≫しメモリー+1する？",
                "從我方手牌中，廢除1張有記載「異眼獸」的卡片，《1抽》、記憶體+1？",
                "从我方的手牌中，丢弃1张记述有“贝姆兽”的卡牌，《抽1张卡》，并使内存值+1？",
        ),
        TRASH_PICK: PromptRef (
            "Choose 1 card with [Vemmon] in its text from your hand to trash",
                "破棄する手札の[ベムモン]の記述があるカードを選ぶ",
                "從我方手牌中，選擇1張有記載「異眼獸」的卡片廢除",
                "从我方手牌中，选择1张记述有“贝姆兽”的卡牌丢弃",
        ),
        SUSPEND_GATE: PromptRef (
            "Suspend this Tamer to reveal the top 2 cards of your deck and place all [Vemmon] among them as 1 of those Digimon's bottom digivolution cards, then trash the rest?",
                "このテイマーをレストさせることで、自分のデッキの上から2枚オープンし、その中の「ベムモン」全てをそのデジモンの進化元の下に置き、残りを破棄する？",
                "使此馴獸師休息，從我方卡組最上面翻開2張卡片，將其中的「異眼獸」全數放置在該數碼寶貝的進化元下面，廢除其餘卡片？",
                "将此驯兽师转换为休息状态，翻开我方卡组最上方的2张卡牌，将其中所有的“贝姆兽”置于该数码宝贝进化源最下方，丢弃剩余的卡牌？",
        ),
    }
    ex11_067("EX11-067") {
        PLAY_GATE: PromptRef (
            "Digivolve 1 of your Digimon with [Lucemon] in its text in the battle or breeding area into a Digimon card with [Lucemon] in its name in your hand or trash without paying the cost?",
                "バトルエリアか育成エリアの「ルーチェモン」の記述がある自分のデジモン1体を、手札/トラッシュの名称に「ルーチェモン」を含むデジモンカードにコストを支払わずに進化させる？",
                "使我方戰鬥區或育成區中 1 隻有記載「光明獸」的數碼寶貝，不需耗費消耗值進化成手牌或廢卡區中名稱包含「光明獸」的數碼寶貝卡？",
                "不支付费用将我方战斗区或养成区中 1 只记述有“光明兽”的数码宝贝进化成手牌或废弃区中名称中包含“光明兽”的数码宝贝卡牌？",
        ),
        SOURCE_PICK: PromptRef (
            "Choose 1 of your Digimon with [Lucemon] in its text in the battle or breeding area to digivolve",
                "進化させる、バトルエリアか育成エリアの「ルーチェモン」の記述がある自分のデジモン1体を選ぶ",
                "選擇我方戰鬥區或育成區中 1 隻有記載「光明獸」的數碼寶貝進化",
                "选择我方战斗区或养成区中 1 只记述有“光明兽”的数码宝贝进化",
        ),
        TARGET_PICK: PromptRef (
            "Choose the [Lucemon]-name Digimon card in your hand or trash to digivolve into",
                "進化先の手札かトラッシュの名称に[ルーチェモン]を含むデジモンカードを選ぶ",
                "選擇要進化為的、手牌或廢卡區名稱含[光明獸]的數碼寶貝卡",
                "选择要进化为的、手牌或废弃区名称含[光明兽]的数码宝贝卡牌",
        ),
        SUSPEND_GATE: PromptRef (
            "Suspend this Tamer to gain 1 memory?",
                "このテイマーをレストさせることで、メモリー+1？",
                "使此馴獸師休息，記憶體+1？",
                "将此驯兽师转换为休息状态，内存值+1？",
        ),
    }
    ex11_068("EX11-068") {
        SUSPEND_GATE: PromptRef (
            "Suspend this Tamer to ＜Draw 1＞ and trash 1 card in your hand?",
                "このテイマーをレストさせることで、≪1ドロー≫し、自分の手札を1枚破棄する？",
                "使此馴獸師休息以 《1抽》 並廢除我方手牌1張？",
                "将此驯兽师转换为休息状态以 《抽1张卡》 并丢弃我方的1张手牌？",
        ),
        TRASH_PICK: PromptRef (
            "Choose 1 card in your hand to trash",
                "破棄する自分の手札のカードを1枚選ぶ",
                "選擇要廢除的我方手牌1張",
                "选择要丢弃的我方1张手牌",
        ),
        EXECUTE_DIGIVOLVE_PICK: PromptRef (
            "Choose 1 Digimon card with the [Ghost] trait in your hand for that Digimon to digivolve into with the digivolution cost reduced by 2",
                "自分の手札から、そのデジモンが支払う進化コスト-2で進化する、特徴に「ゴースト型」を持つデジモンカード1枚を選ぶ",
                "從我方手牌，選擇該數碼寶貝要耗費進化消耗值-2進化成的1張擁有「幽靈型」特徵的數碼寶貝卡片",
                "从我方手牌，选择该数码宝贝要以需支付的进化费用-2进化成的1张拥有“幽灵型”特征的数码宝贝卡牌",
        ),
    }
    ex11_069("EX11-069") {
        TRASH_GATE: PromptRef (
            "Trash 1 card in your hand to gain 1 memory?",
                "手札を1枚破棄してメモリー+1する？",
                "廢除我方手牌1張，記憶體+1？",
                "丢弃我方的1张手牌，内存值+1？",
        ),
        TRASH_PICK: PromptRef (
            "Choose 1 card in your hand to trash",
                "破棄する手札のカードを1枚選ぶ",
                "選擇要廢除的手牌 1 張",
                "选择要丢弃的手牌 1 张",
        ),
        DIGIVOLVE_GATE: PromptRef (
            "Digivolve the attacking Digimon into a [Dark Dragon] or [Evil Dragon] trait Digimon card in your trash with the digivolution cost reduced by 1?",
                "アタックしたそのデジモンを、自分のトラッシュの特徴に「魔竜型」か「邪竜型」を持つカードに支払う進化コスト-1で進化させる？",
                "將攻擊的該數碼寶貝，耗費進化消耗值-1進化成我方廢卡區中擁有「魔龍型」或「邪龍型」特徵的卡片？",
                "将进行攻击的该数码宝贝，以需支付的进化费用-1进化成我方废弃区中拥有“魔龙型”或“邪龙型”特征的卡牌？",
        ),
        DIGIVOLVE_PICK: PromptRef (
            "Choose the [Dark Dragon] or [Evil Dragon] trait Digimon card in your trash to digivolve into with the digivolution cost reduced by 1",
                "自分のトラッシュから、支払う進化コスト-1で進化先となる、特徴に「魔竜型」か「邪竜型」を持つカードを選ぶ",
                "從我方廢卡區中，選擇擁有「魔龍型」或「邪龍型」特徵的卡片，耗費進化消耗值-1進化成該卡",
                "从我方废弃区中，选择拥有“魔龙型”或“邪龙型”特征的卡牌，以需支付的进化费用-1进化成该卡牌",
        ),
        RETURN_GATE: PromptRef (
            "Suspend this Tamer to return 1 [Evil], [Dark Dragon] or [Evil Dragon] trait card from your trash to your hand?",
                "このテイマーをレストさせることで、自分のトラッシュから、特徴に「小悪魔型」か「魔竜型」か「邪竜型」を持つカード1枚を手札に戻す？",
                "使此馴獸師休息，從我方廢卡區中，將1張擁有「小惡魔型」或「魔龍型」或「邪龍型」特徵的卡片放回手牌？",
                "将此驯兽师转换为休息状态，从我方的废弃区中，将1张拥有“小恶魔型”或“魔龙型”或“邪龙型”特征的卡牌放回到手牌中？",
        ),
        RETURN_PICK: PromptRef (
            "Choose 1 [Evil], [Dark Dragon] or [Evil Dragon] trait card from your trash to return to your hand",
                "自分のトラッシュから、手札に戻す特徴に「小悪魔型」か「魔竜型」か「邪竜型」を持つカード1枚を選ぶ",
                "從我方廢卡區中，選擇1張擁有「小惡魔型」或「魔龍型」或「邪龍型」特徵的卡片放回手牌",
                "从我方的废弃区中，选择1张拥有“小恶魔型”或“魔龙型”或“邪龙型”特征的卡牌放回到手牌中",
        ),
    }
    ex11_070("EX11-070") {
        UNLINK_PICK: PromptRef (
            "Choose 1 [Unchained] card from this Digimon's digivolution cards to play without paying the cost",
                "登場させる進化元の「アンチェイン」を1枚選ぶ",
                "選擇此數碼寶貝進化元中的「安琴恩」1 張，不需耗費消耗值登場",
                "选择此数码宝贝进化源中的“安琴恩”1 张，不支付费用登场",
        ),
        UNLINK_GATE: PromptRef (
            "Play 1 [Unchained] from this Digimon's digivolution cards without paying the cost?",
                "このデジモンの進化元から「アンチェイン」1枚をコストを支払わずに登場させる？",
                "從此數碼寶貝的進化元不需耗費消耗值登場 1 張「安琴恩」？",
                "从此数码宝贝的进化源不支付费用登场 1 张“安琴恩”？",
        ),
        LINK_PICK: PromptRef (
            "Choose 1 of your Digimon with [Maquinamon] in its text to ＜Mind Link＞ this Tamer under",
                "≪マインドリンク≫でこのテイマーを置く[マキナモン]の記述がある自分のデジモンを選ぶ",
                "選擇要 《意識連結》 置於其下的、有記載[瑪奇納獸]的你的數碼寶貝",
                "选择要 《意识链接》 置于其下的、记述有[玛机那兽]的你的数码宝贝",
        ),
        DNA_SET_PROMPT: PromptRef (
            "Choose the [ExMaquinamon] card in your hand to DNA digivolve into and 2 of your Digimon as its sources",
                "ジョグレス進化先の手札の[エクスマキナモン]と、素材にする自分のデジモン2体を選ぶ",
                "選擇要 合體進化為的手牌[EX瑪奇納獸]，以及作為素材的 2 隻你的數碼寶貝",
                "选择要 合步进化为的手牌[EX玛机那兽]，以及作为素材的 2 只你的数码宝贝",
        ),
    }
    ex11_071("EX11-071") {
        GROUP_ADD_OMEKAMON: HeadingRef (
            "[Omekamon] or [Omnimon (X Antibody)]",
                "「オメカモン」/「オメガモンX抗体」",
                "「奧米卡獸」/「奧米加獸X抗體」",
                "“奥米卡兽”/“奥米加兽X抗体”",
        ),
        GROUP_ADD_ROYAL_KNIGHT: HeadingRef (
            "[Royal Knight] or [LIBERATOR] trait card",
                "特徴に「ロイヤルナイツ」/「リベレイター」を持つカード",
                "擁有「皇家騎士」/「界放者」特徵的卡片",
                "拥有“皇家骑士”/“界放者”特征的卡牌",
        ),
        ADD_TO_HAND: PromptRef (
            "Add 1 [Omekamon] or [Omnimon (X Antibody)] and 1 card with the [Royal Knight] or [LIBERATOR] trait among the revealed cards to your hand",
                "オープンしたカードから「オメカモン」か「オメガモンX抗体」1枚と、特徴に「ロイヤルナイツ」か「リベレイター」を持つカード1枚を手札に加える",
                "從翻開的卡片中，將1張「奧米卡獸」或「奧米加獸X抗體」與1張擁有「皇家騎士」或「界放者」特徵的卡片加入手牌",
                "从翻开的卡牌中，将1张“奥米卡兽”或“奥米加兽X抗体”与1张拥有“皇家骑士”或“界放者”特征的卡牌加入手牌",
        ),
        PLAY_GATE: PromptRef (
            "Return this Tamer to the bottom of the deck? Then, you may play 1 card with the [Royal Knight] or [LIBERATOR] trait and a play cost of 4 or more from your hand with the play cost reduced by 2.",
                "このテイマーをデッキの下に戻す？その後、自分の手札から特徴に「ロイヤルナイツ」か「リベレイター」を持つ登場コスト4以上のカード1枚を支払う登場コスト-2で登場できる。",
                "將此馴獸師放回卡組下面？之後，可從我方手牌，耗費登場消耗值-2登場1張擁有「皇家騎士」或「界放者」特徵、登場消耗值4以上的卡片。",
                "将此驯兽师放回到卡组最下方？此后，可以从我方手牌，以需支付的登场费用-2登场1张拥有“皇家骑士”或“界放者”特征且登场费用为4或更多的卡牌。",
        ),
        PLAY_PICK: PromptRef (
            "Choose 1 card with the [Royal Knight] or [LIBERATOR] trait and a play cost of 4 or more in your hand to play with the play cost reduced by 2",
                "自分の手札から、支払う登場コスト-2で登場させる、特徴に「ロイヤルナイツ」か「リベレイター」を持つ登場コスト4以上のカード1枚を選ぶ",
                "從我方手牌，選擇要耗費登場消耗值-2登場的1張擁有「皇家騎士」或「界放者」特徵、登場消耗值4以上的卡片",
                "从我方手牌，选择要以需支付的登场费用-2登场的1张拥有“皇家骑士”或“界放者”特征且登场费用为4或更多的卡牌",
        ),
    }
    ex11_072("EX11-072") {
        PLAY_GATE: PromptRef (
            "Play 1 [Pteromon], [Muchomon] or [Shoto Kazama] from your hand or trash without paying the cost?",
                "手札かトラッシュから[プテロモン]、[ムーチョモン]、[風真照人]のいずれか1枚をコストを支払わず登場させる？",
                "從我方手牌或廢卡區中，不需耗費消耗值登場1張「翼角獸」或「焰彩獸」或「風真照人」？",
                "从我方的手牌或废弃区中，不支付费用登场1张“飞翼兽”或“五彩兽”或“风真照人”？",
        ),
        DELAY_GATE: PromptRef (
            "Trash this Option to activate ＜Delay＞ and let 1 of your Digimon with [Avian] or [Bird] in any trait or the [Vortex Warriors] trait digivolve into a [Bird Dragon] and [LIBERATOR] trait Digimon card in your hand with the digivolution cost reduced by 3?",
            "このオプションカードを破棄して≪ディレイ≫を発揮し、特徴に「鳥」を含むか特徴に「ヴォルテクスウォリアー」を持つ自分のデジモン1体を、手札の特徴に「鳥竜型」と「リベレイター」を持つデジモンカードに支払う進化コスト-3で進化させる？",
            "廢除這張行動卡發揮《延遲》，將我方1隻含有「鳥」特徵或擁有「渦旋戰士」特徵的數碼寶貝，耗費進化消耗值-3進化成我方手牌中擁有「鳥龍型」和「界放者」特徵的數碼寶貝卡？",
            "丢弃此选项卡牌发动《延迟》，将我方1只特征中包含“鸟”或拥有“旋风战士”特征的数码宝贝，以需支付的进化费用-3进化成我方手牌中拥有“鸟龙型”和“界放者”特征的数码宝贝卡牌？",
        ),
        DIGIVOLVE_HOST: PromptRef (
            "Choose 1 of your Digimon with [Avian] or [Bird] in any of its traits or the [Vortex Warriors] trait to digivolve",
                "進化させる、特徴に「鳥」を含むか特徴に「ヴォルテクスウォリアー」を持つ自分のデジモンを1体選ぶ",
                "選擇要進化的、我方 1 隻含有「鳥」特徵或擁有「渦旋戰士」特徵的數碼寶貝",
                "选择要进化的、我方 1 只特征中包含“鸟”或拥有“旋风战士”特征的数码宝贝",
        ),
        DIGIVOLVE_INTO: PromptRef (
            "Choose the Digimon card with both the [Bird Dragon] and [LIBERATOR] traits in your hand to digivolve into with the digivolution cost reduced by 3",
                "手札から、支払う進化コスト-3で進化先となる、特徴に「鳥竜型」と「リベレイター」を持つデジモンカードを選ぶ",
                "選擇我方手牌中同時擁有「鳥龍型」和「界放者」特徵的數碼寶貝卡，耗費進化消耗值-3進化成該卡",
                "选择我方手牌中同时拥有“鸟龙型”和“界放者”特征的数码宝贝卡牌，以需支付的进化费用-3进化成该卡牌",
        ),
    }
    ex11_073("EX11-073") {
        LINK_PICK: PromptRef (
            "Choose up to 3 [Maquinamon] from your hand, trash or this Digimon's digivolution cards to link to this Digimon without paying the cost",
                "自分の手札/トラッシュかこのデジモンの進化元から、このデジモンにコストを支払わずにリンクする「マキナモン」を3枚まで選ぶ",
                "從你的手牌、廢卡區或此數碼寶貝的進化元中，選擇至多 3 張「瑪奇納獸」不需耗費消耗值與此數碼寶貝連線",
                "从你的手牌、废弃区或此数码宝贝的进化源中，选择最多 3 张“玛机那兽”不支付费用与此数码宝贝链接",
        ),
        RETURN_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to return to the bottom of the deck",
                "デッキの下に戻す相手のデジモンを1体選ぶ",
                "選擇 1 隻要放回卡組下面的對方數碼寶貝",
                "选择 1 只要放回卡组最下方的对方数码宝贝",
        ),
    }
