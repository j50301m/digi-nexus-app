    ex12_045("EX12-045") {
        ADD_GATE: PromptRef (
            "Add your top security card to the hand?",
                "自分のセキュリティの上から1枚目を手札に加える？",
                "要將我方安全區最上面 1張卡片加入手牌嗎？",
                "要将我方安防区最上方 1张卡牌加入手牌吗？",
        ),
        PLAY_GATE: PromptRef (
            "Play 1 card with [Gokuumon] in its text or the [SW] trait from your hand with the cost reduced by 2?",
                "自分の手札から、「ゴクウモン」の記述があるか特徴「SW」を持つカード1枚を支払うコスト-2で登場させる？",
                "從我方手牌，耗費消耗值-2登場1張有記載「孫悟空獸」或擁有「SW」特徵的卡片？",
                "从我方手牌，以需支付的费用-2登场1张记述有“悟空兽”或拥有“SW”特征的卡牌？",
        ),
        PLAY_PICK: PromptRef (
            "Choose 1 card with [Gokuumon] in its text or the [SW] trait in your hand to play with the cost reduced by 2",
                "自分の手札から、支払うコスト-2で登場させる、「ゴクウモン」の記述があるか特徴「SW」を持つカード1枚を選ぶ",
                "從我方手牌，選擇要耗費消耗值-2登場的1張有記載「孫悟空獸」或擁有「SW」特徵的卡片",
                "从我方手牌，选择要以需支付的费用-2登场的1张记述有“悟空兽”或拥有“SW”特征的卡牌",
        ),
        INH_DEBUFF: PromptRef (
            "Choose 1 of your opponent's Digimon to get -4000 DP for the turn",
                "ターン終了まで DP-4000 する相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝，在回合結束前DP值-4000",
                "选择 1 只对方数码宝贝，直到回合结束为止DP-4000",
        ),
    }
    ex12_046("EX12-046") {
        DEBUFF_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to get ＜Security A. -1＞ and -3000 DP until their turn ends",
                "相手のターン終了まで≪Sアタック-1≫とDP-3000を与える相手のデジモンを1体選ぶ",
                "選擇對方1隻數碼寶貝，在對方回合結束前，造成其《S攻擊-1》、DP值-3000",
                "选择对方的1只数码宝贝，直到对方的回合结束为止，给与其《安防攻击-1》效果，且其DP-3000",
        ),
        DIGIVOLVE_GATE: PromptRef (
            "Digivolve this Digimon into a [TB] trait Digimon card in your hand with the cost reduced by 2?",
                "このデジモンを、進化コスト-2で手札の特徴「TB」のデジモンカードに進化させる？",
                "將此數碼寶貝耗費進化消耗值-2，進化成我方手牌中擁有「TB」特徵的數碼寶貝卡？",
                "将此数码宝贝以需支付的进化费用-2，进化成我方手牌中拥有“TB”特征的数码宝贝卡牌？",
        ),
        DIGIVOLVE_PICK: PromptRef (
            "Choose the [TB] trait Digimon card in your hand to digivolve into (cost -2)",
                "進化先となる、手札の特徴「TB」のデジモンカードを選ぶ（コスト-2）",
                "選擇我方手牌中擁有「TB」特徵的數碼寶貝卡（耗費進化消耗值-2）",
                "选择我方手牌中拥有“TB”特征的数码宝贝卡牌（需支付的进化费用-2）",
        ),
        INH_PLAY_GATE: PromptRef (
            "Play 1 [TB] trait Digimon card with 5000 DP or less from your hand without paying the cost?",
                "手札から、DP5000以下の特徴「TB」のデジモンカード1枚をコストを支払わず登場させる？",
                "從我方手牌中，不需耗費消耗值登場1張擁有「TB」特徵且DP值5000以下的數碼寶貝卡？",
                "从我方的手牌中，不支付费用登场1张拥有“TB”特征且DP不高于5000的数码宝贝卡牌？",
        ),
    }
    ex12_047("EX12-047") {
        FREE_PLAY_PICK: PromptRef (
            "Choose 1 level 5 or lower [TB] trait Digimon card in your hand to play without paying the cost",
                "登場させる、手札のLv.5以下の特徴「TB」のデジモンカードを1枚選ぶ",
                "選擇你的手牌中 1 張擁有「TB」特徵 Lv.5 以下的數碼寶貝卡，不需耗費消耗值登場",
                "选择你的手牌中 1 张拥有“TB”特征且等级不高于 Lv.5 的数码宝贝卡牌，不支付费用登场",
        ),
        TRASH_RETURN_PICK: PromptRef (
            "Choose 1 [TB] trait card in your trash to return to the hand",
                "手札に戻す、トラッシュの特徴「TB」のカードを1枚選ぶ",
                "選擇你的廢卡區中 1 張擁有「TB」特徵的卡片放回手牌",
                "选择你的废弃区中 1 张拥有“TB”特征的卡牌放回到手牌中",
        ),
        DEBUFF_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to get -5000 DP per returned colour for the turn",
                "ターン終了まで、戻したカードの色1色ごとにDP-5000する相手のデジモンを1体選ぶ",
                "選擇對方 1 隻數碼寶貝，在回合結束前，放回卡組的卡片每有 1 種顏色，其 DP值-5000",
                "选择对方 1 只数码宝贝，直到回合结束为止，放回的卡牌每有 1 种颜色，其 DP-5000",
        ),
        RETURN_PICK: PromptRef (
            "You may return 2 cards in your opponent's trash to the bottom of their deck so this Digimon gets +6000 DP and 1 of their Digimon gets -5000 DP for each distinct color among those returned cards, for the turn",
                "相手のトラッシュのカード2枚をデッキの下に戻すことで、ターン終了まで、このデジモンをDP+6000し、相手のデジモン1体を戻したカードの色1色ごとにDP-5000できる",
                "可將對方廢卡區中的 2 張卡片放回卡組下面，在回合結束前，此數碼寶貝的 DP值+6000、放回卡組的卡片每有 1 種顏色，對方 1 隻數碼寶貝的 DP值-5000",
                "可将对方废弃区中的 2 张卡牌放回到其卡组最下方，直到回合结束为止，此数码宝贝 DP+6000，且放回的卡牌每有 1 种颜色，对方的 1 只数码宝贝 DP-5000",
        ),
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's lowest-DP Digimon to delete",
                "消滅させるDPが最も低い相手のデジモンを1体選ぶ",
                "選擇要消滅的對方 DP值最低的數碼寶貝 1 隻",
                "选择要消灭的 DP 最低的对方数码宝贝 1 只",
        ),
    }
    ex12_048("EX12-048") {
        DEBUFF_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to get -8000 DP, with a further -3000 DP for each of this Digimon's level 5 digivolution cards, until their turn ends",
                "相手のターン終了までDP-8000（このデジモンのLv.5の進化元1枚ごとにさらにDP-3000）する相手のデジモン1体を選ぶ",
                "選擇對方1隻數碼寶貝，在對方回合結束前DP值-8000（此數碼寶貝每有1張Lv.5進化元卡片，再DP值-3000）",
                "选择对方1只数码宝贝，直到对方的回合结束为止DP-8000（此数码宝贝每有1张Lv.5进化源卡牌，再DP-3000）",
        ),
        LEAVE_PLAY_GATE: PromptRef (
            "Play 2 level 5 cards with [Gokuumon] in their texts or the [SW] trait from this Digimon's digivolution cards without paying the costs?",
                "このデジモンの進化元から、Lv.5の、「ゴクウモン」の記述があるか特徴「SW」を持つカード2枚をコストを支払わずに登場させる？",
                "從此數碼寶貝的進化元，將2張Lv.5、有記載「孫悟空獸」或擁有「SW」特徵的卡片不需耗費消耗值登場？",
                "从此数码宝贝的进化源，不支付费用登场2张Lv.5，且记述有“悟空兽”或拥有“SW”特征的卡牌？",
        ),
        LEAVE_PLAY_PICK: PromptRef (
            "Choose 2 level 5 cards with [Gokuumon] in their texts or the [SW] trait from this Digimon's digivolution cards to play without paying the costs",
                "このデジモンの進化元から、コストを支払わずに登場させる、Lv.5の、「ゴクウモン」の記述があるか特徴「SW」を持つカード2枚を選ぶ",
                "從此數碼寶貝的進化元，選擇要不需耗費消耗值登場的2張Lv.5、有記載「孫悟空獸」或擁有「SW」特徵的卡片",
                "从此数码宝贝的进化源，选择要不支付费用登场的2张Lv.5，且记述有“悟空兽”或拥有“SW”特征的卡牌",
        ),
    }
    ex12_049("EX12-049") {
        GROUP_ANGORAMON_TEXT: HeadingRef (
            "card with [Angoramon] in its text",
                "「アンゴラモン」の記述があるカード",
                "有記載「安哥拉獸」的卡片",
                "记述有“安哥拉兽”的卡牌",
        ),
        GROUP_NSP_TRAIT: HeadingRef (
            "card with the [NSp] trait",
                "特徴「NSp」を持つカード",
                "擁有「NSp」特徵的卡片",
                "拥有“NSp”特征的卡牌",
        ),
        REVEAL_ADD: PromptRef (
            "Add 1 card with [Angoramon] in its text and 1 [NSp] trait card among the revealed cards to your hand",
                "オープンしたカードから、「アンゴラモン」の記述があるカード1枚と特徴「NSp」のカード1枚を手札に加える",
                "從翻開的卡片中，選擇1張有記載「安哥拉獸」的卡片和1張擁有「NSp」特徵的卡片加入手牌",
                "从翻开的卡牌中，选择1张记述有“安哥拉兽”的卡牌和1张拥有“NSp”特征的卡牌加入手牌",
        ),
    }
    ex12_050("EX12-050") {
        PLAY_USE_GATE: PromptRef (
            "Play or use 1 card with [Angoramon] in its text or the [NSp] trait from your hand with the cost reduced by 2?",
                "手札から、[アンゴラモン]の記述があるカードか特徴[NSp]を持つカード1枚を支払うコスト-2で登場/使用する？",
                "從你的手牌耗費消耗值 -2 登場/使用 1 張有記載「安哥拉獸」或擁有「NSp」特徵的卡片？",
                "从手牌以支付费用 -2 登场/使用 1 张记述有[安哥拉兽]或拥有[NSp]特征的卡牌？",
        ),
        PLAY_USE_PICK: PromptRef (
            "Choose the card with [Angoramon] in its text or the [NSp] trait to play or use with the cost reduced by 2",
                "支払うコスト-2で登場/使用する、[アンゴラモン]の記述があるか特徴[NSp]を持つカードを1枚選ぶ",
                "選擇你的手牌中要耗費消耗值 -2 登場/使用的、有記載「安哥拉獸」或擁有「NSp」特徵的卡片",
                "选择要以支付费用 -2 登场/使用的、记述有[安哥拉兽]或拥有[NSp]特征的卡牌",
        ),
    }
    ex12_051("EX12-051") {
        SUSPEND_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon or Tamers to suspend",
                "レストさせる相手のデジモンかテイマーを1体選ぶ",
                "選擇要使其休息的對方數碼寶貝或馴獸師 1 隻",
                "选择要转换为休息状态的对方数码宝贝或驯兽师 1 只",
        ),
        DEDIGI_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to ＜De-Digivolve 1＞",
                "≪退化1≫する相手のデジモンを1体選ぶ",
                "選擇要《退化1》的對方數碼寶貝 1 隻",
                "选择要《退化1》的对方数码宝贝 1 只",
        ),
    }
    ex12_052("EX12-052") {
        IMMUNITY_PICK: PromptRef (
            "Choose 1 of your Digimon that your opponent's Digimon effects don't affect until their turn ends",
                "相手のターン終了まで相手のデジモンの効果を受けない自分のデジモンを1体選ぶ",
                "選擇 1 隻我方數碼寶貝，直到對方回合結束不受對方數碼寶貝的效果影響",
                "选择 1 只我方数码宝贝，直到对方的回合结束不受对方数码宝贝的效果影响",
        ),
        BUFF_GATE: PromptRef (
            "Give 1 of your Digimon +3000 DP until your opponent's turn ends and have it battle 1 of their Digimon?",
                "自分のデジモン1体を相手のターン終了までDP+3000し、相手のデジモン1体とバトルさせる？",
                "在對方回合結束前，使我方1隻數碼寶貝的DP值+3000，並使用該數碼寶貝與對方1隻數碼寶貝進行對戰？",
                "直到对方的回合结束为止，使我方1只数码宝贝的DP+3000，并用该数码宝贝和对方1只数码宝贝进行战斗？",
        ),
        BUFF_PICK: PromptRef (
            "Choose 1 of your Digimon to get +3000 DP until your opponent's turn ends",
                "相手のターン終了までDP+3000する自分のデジモンを1体選ぶ",
                "選擇我方1隻數碼寶貝，在對方回合結束前，其DP值+3000",
                "选择我方1只数码宝贝，直到对方的回合结束为止，其DP+3000",
        ),
        BATTLE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to battle (mandatory)",
                "バトルする相手のデジモンを1体選ぶ（強制）",
                "選擇要進行對戰的對方數碼寶貝 1 隻（強制）",
                "选择要进行对战的对方数码宝贝 1 只（强制）",
        ),
        UNSUSPEND_PICK: PromptRef (
            "Choose 1 of your Digimon to unsuspend",
                "アクティブにする自分のデジモンを1体選ぶ",
                "選擇要置為活動狀態的我方數碼寶貝 1 隻",
                "选择要转换为活跃状态的我方数码宝贝 1 只",
        ),
        SUSPEND_PICK: PromptRef (
            "Choose 2 of your opponent's Digimon to suspend",
                "レストさせる相手のデジモンを2体選ぶ",
                "選擇要使其休息的對方數碼寶貝 2 隻",
                "选择要转换为休息状态的对方数码宝贝 2 只",
        ),
        LOCK_PICK: PromptRef (
            "Choose 2 of your opponent's Digimon or Tamers that can't unsuspend until their turn ends",
                "相手のターン終了までアクティブにできない相手のデジモンかテイマーを2体選ぶ",
                "選擇直到對方回合結束不能置為活動狀態的對方數碼寶貝或馴獸師 2 隻",
                "选择直到对方的回合结束不能转换为活跃状态的对方数码宝贝或驯兽师 2 只",
        ),
    }
    ex12_053("EX12-053") {
        GROUP_MACHINE_CYBORG_OR_MUTANT: HeadingRef (
            "card with the [Machine], [Cyborg] or [Mutant] trait",
                "特徴「マシーン型」/「サイボーグ型」/「突然変異型」を持つカード",
                "擁有「機械型」/「生化型」/「突然變異型」特徵的卡片",
                "拥有“机械型”/“改造型”/“突然变异型”特征的卡牌",
        ),
        GROUP_ME_TRAIT: HeadingRef (
            "card with the [ME] trait",
                "特徴「ME」を持つカード",
                "擁有「ME」特徵的卡片",
                "拥有“ME”特征的卡牌",
        ),
        REVEAL_ADD: PromptRef (
            "Add 1 card with the [Machine], [Cyborg] or [Mutant] trait and 1 card with the [ME] trait among the revealed cards to your hand",
                "オープンしたカードから、特徴[マシーン型]/[サイボーグ型]/[突然変異型]のカード1枚と特徴[ME]のカード1枚を手札に加える",
                "從翻開的卡片中，選擇 1 張擁有[機械型]/[生化型]/[突然變異型]特徵的卡片與 1 張擁有[ME]特徵的卡片加入手牌",
                "从翻开的卡牌中，选择 1 张拥有[机械型]/[改造型]/[突然变异型]特征的卡牌与 1 张拥有[ME]特征的卡牌加入手牌",
        ),
    }
    ex12_054("EX12-054") {
        TRASH_GATE: PromptRef (
            "Trash 1 card with the [Machine], [Cyborg] or [ME] trait from your hand to draw 2 cards?",
                "自分の手札から特徴「マシーン型」か「サイボーグ型」か「ME」を持つカード1枚を破棄して、≪2ドロー≫する？",
                "從我方手牌廢除1張擁有「機械型」或「生化型」或「ME」特徵的卡片，《2抽》？",
                "从我方手牌丢弃1张拥有“机械型”或“改造型”或“ME”特征的卡牌，并《抽2张卡》？",
        ),
        TRASH_PICK: PromptRef (
            "Choose 1 card with the [Machine], [Cyborg] or [ME] trait in your hand to trash",
                "自分の手札から、破棄する、特徴「マシーン型」か「サイボーグ型」か「ME」を持つカード1枚を選ぶ",
                "從我方手牌，選擇要廢除的1張擁有「機械型」或「生化型」或「ME」特徵的卡片",
                "从我方手牌，选择要丢弃的1张拥有“机械型”或“改造型”或“ME”特征的卡牌",
        ),
    }
    ex12_055("EX12-055") {
        PLAY_FREE_PICK: PromptRef (
            "You may play 1 play cost 5 or lower [Machine], [Cyborg] or [ME] trait card among the revealed cards without paying the cost (the rest are trashed)",
                "オープンしたカードの中から、登場コスト5以下の特徴「マシーン型」/「サイボーグ型」/「ME」のカード1枚をコストを支払わず登場できる（残りは破棄）",
                "可從翻開的卡片中，不需耗費消耗值登場1張擁有「機械型」或「生化型」或「ME」特徵且登場消耗值5以下的卡片（廢除其餘卡片）",
                "可从翻开的卡牌中，不支付费用登场1张拥有“机械型”或“改造型”或“ME”特征且登场费用不高于5的卡牌（丢弃剩余的卡牌）",
        ),
        COUNTER_GATE: PromptRef (
            "Digivolve 1 of your other Digimon into a level 6 or lower [ME] trait Digimon card in your hand without paying the cost?",
                "自分の他のデジモン1体を、コストを支払わず手札のLv.6以下の特徴「ME」のデジモンカードに進化させる？",
                "將我方1隻其他的數碼寶貝，不需耗費消耗值進化成我方手牌中擁有「ME」特徵且Lv.6以下的數碼寶貝卡？",
                "将我方另1只数码宝贝，不支付费用进化成我方手牌中拥有“ME”特征且等级不高于Lv.6的数码宝贝卡牌？",
        ),
        COUNTER_HOST_PICK: PromptRef (
            "Choose 1 of your other Digimon to digivolve",
                "進化させる自分の他のデジモンを1体選ぶ",
                "選擇要進化的我方其他數碼寶貝 1 隻",
                "选择要进化的我方其他数码宝贝 1 只",
        ),
        COUNTER_CARD_PICK: PromptRef (
            "Choose the level 6 or lower [ME] trait Digimon card in your hand to digivolve into without paying the cost",
                "コストを支払わずに進化先となる、手札の特徴「ME」を持つLv.6以下のデジモンカードを選ぶ",
                "選擇我方手牌中擁有「ME」特徵且Lv.6以下的數碼寶貝卡，不需耗費消耗值進化成該卡",
                "选择我方手牌中拥有“ME”特征且等级不高于Lv.6的数码宝贝卡牌，不支付费用进化成该卡牌",
        ),
        RETARGET_GATE: PromptRef (
            "Change the attack target to this Digimon?",
                "アタックの対象をこのデジモンに変更する？",
                "將攻擊對象變更為此數碼寶貝？",
                "将攻击目标变更为此数码宝贝？",
        ),
    }
    ex12_056("EX12-056") {
        XROS_HEADING: HeadingRef (
            "Lv.5 or lower Digimon card w/[Gokuumon] in text or w/[SW] trait",
                "Lv.5以下の、「ゴクウモン」の記述があるか特徴「SW」を持つデジモンカード",
                "Lv.5以下、有記載「孫悟空獸」或擁有「SW」特徵的數碼寶貝卡",
                "等级不高于Lv.5，且记述有“悟空兽”或拥有“SW”特征的数码宝贝卡牌",
        ),
        DEDIGI_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to ＜De-Digivolve 1＞",
                "≪退化1≫する相手のデジモンを1体選ぶ",
                "選擇要《退化1》的對方數碼寶貝 1 隻",
                "选择要《退化1》的对方数码宝贝 1 只",
        ),
        RETARGET_GATE: PromptRef (
            "Change the attack target to this Digimon?",
                "アタックの対象をこのデジモンに変更する？",
                "要將攻擊對象變更為此數碼寶貝嗎？",
                "要将攻击目标变更为这只数码宝贝吗？",
        ),
    }
    ex12_057("EX12-057") {
        TOKEN_GATE: PromptRef (
            "Play 1 [Paishu] Token? (Yellow/6000 DP/＜Blocker＞＜Guard＞)",
                "「パイシュー」トークン1体を登場させる？（黄・DP6000・≪ブロッカー≫≪守護≫）",
                "要登場 1 隻「白鼠」指示物嗎？（黃・DP6000・《格擋》《守護》）",
                "要登场 1 只“白鼠”替代卡吗？（黄・DP6000・《阻挡者》《守护》）",
        ),
        DEDIGI_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to ＜De-Digivolve 2＞",
                "≪退化2≫する相手のデジモンを1体選ぶ",
                "選擇要《退化2》的對方數碼寶貝 1 隻",
                "选择要《退化2》的对方数码宝贝 1 只",
        ),
        DEBUFF_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to get -6000 DP until their turn ends",
                "相手のターン終了まで DP-6000 する相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝，在對方回合結束前DP值-6000",
                "选择 1 只对方数码宝贝，直到对方的回合结束为止DP-6000",
        ),
    }
    ex12_058("EX12-058") {
        PLAY_FREE_PICK: PromptRef (
            "You may play 1 play cost 7 or lower [Machine], [Cyborg] or [ME] trait card among the revealed cards without paying the cost (the rest are trashed)",
                "オープンしたカードの中から、登場コスト7以下の特徴「マシーン型」/「サイボーグ型」/「ME」のカード1枚をコストを支払わず登場できる（残りは破棄）",
                "可從翻開的卡片中，不需耗費消耗值登場1張擁有「機械型」或「生化型」或「ME」特徵且登場消耗值7以下的卡片（廢除其餘卡片）",
                "可从翻开的卡牌中，不支付费用登场1张拥有“机械型”或“改造型”或“ME”特征且登场费用不高于7的卡牌（丢弃剩余的卡牌）",
        ),
    }
    ex12_059("EX12-059") {
        DEDIGI_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to ＜De-Digivolve 3＞",
                "≪退化3≫する相手のデジモンを1体選ぶ",
                "選擇要《退化3》的對方數碼寶貝 1 隻",
                "选择要《退化3》的对方数码宝贝 1 只",
        ),
        PLACE_GATE: PromptRef (
            "Place 2 level 5 or lower [Machine]/[Cyborg]/[ME] trait cards from your hand or trash as this Digimon's bottom digivolution cards? (Your opponent's effects then can't trash any of your Digimon's stacked cards until their turn ends.)",
                "自分の手札/トラッシュから、特徴「マシーン型」/「サイボーグ型」/「ME」を持つLv.5以下のカード2枚をこのデジモンの進化元の下に置く？（相手のターン終了まで、自分のデジモン全てに重ねられているカードは相手の効果で破棄されない）",
                "從你的手牌或廢卡區中，將 2 張擁有「機械型」/「生化型」/「ME」特徵 Lv.5 以下的卡片放置在此數碼寶貝的進化元下面？（在對方回合結束前，疊放在我方全數數碼寶貝的卡片不會因對方的效果被廢除）",
                "从你的手牌或废弃区中，将 2 张拥有“机械型”/“改造型”/“ME”特征且等级不高于 Lv.5 的卡牌置于此数码宝贝的进化源最下方？（直到对方的回合结束为止，我方所有数码宝贝中重叠的卡牌不会因对方效果而被丢弃）",
        ),
        PLACE_PICK: PromptRef (
            "Choose exactly 2 level 5 or lower [Machine]/[Cyborg]/[ME] trait cards (hand and/or trash) to place as bottom digivolution cards",
                "このデジモンの進化元の下に置く、特徴「マシーン型」/「サイボーグ型」/「ME」を持つLv.5以下のカード2枚を自分の手札/トラッシュから選ぶ",
                "選擇你的手牌或廢卡區中 2 張擁有「機械型」/「生化型」/「ME」特徵 Lv.5 以下的卡片，放置在此數碼寶貝的進化元下面",
                "选择你的手牌或废弃区中 2 张拥有“机械型”/“改造型”/“ME”特征且等级不高于 Lv.5 的卡牌，置于此数码宝贝的进化源最下方",
        ),
    }
    ex12_060("EX12-060") {
        PLACE_GATE: PromptRef (
            "Place 2 level 5 or lower cards with the [Machine], [Cyborg] or [ME] trait from your hand or trash as this Digimon's bottom digivolution cards? Then, delete 2 of your opponent's Digimon with a play cost at or below this Digimon's digivolution card count.",
                "自分の手札かトラッシュから、特徴「マシーン型」か「サイボーグ型」か「ME」を持つLv.5以下のカード2枚をこのデジモンの進化元の下に置く？その後、登場コストがこのデジモンの進化元枚数以下の相手のデジモン2体を消滅させる。",
                "從我方手牌或廢卡區，將2張擁有「機械型」或「生化型」或「ME」特徵Lv.5以下的卡片放置在此數碼寶貝進化元最下面？之後，消滅對方2隻登場消耗值少於等於此數碼寶貝進化元張數的數碼寶貝。",
                "从我方手牌或废弃区，将2张拥有“机械型”或“改造型”或“ME”特征且等级不高于Lv.5的卡牌置于此数码宝贝进化源最下方？此后，消灭对方2只登场费用不高于此数码宝贝进化源张数的数码宝贝。",
        ),
        PLACE_PICK: PromptRef (
            "Choose exactly 2 level 5 or lower cards with the [Machine], [Cyborg] or [ME] trait from your hand or trash to place as this Digimon's bottom digivolution cards",
                "自分の手札かトラッシュから、このデジモンの進化元の下に置く、特徴「マシーン型」か「サイボーグ型」か「ME」を持つLv.5以下のカードをちょうど2枚選ぶ",
                "從我方手牌或廢卡區，選擇恰好2張要放置在此數碼寶貝進化元最下面的、擁有「機械型」或「生化型」或「ME」特徵Lv.5以下的卡片",
                "从我方手牌或废弃区，选择恰好2张要置于此数码宝贝进化源最下方的、拥有“机械型”或“改造型”或“ME”特征且等级不高于Lv.5的卡牌",
        ),
        DELETE_PICK: PromptRef (
            "Choose 2 of your opponent's Digimon with play cost at or below this Digimon's digivolution card count to delete",
                "消滅させる、このデジモンの進化元の枚数以下の登場コストを持つ相手のデジモンを2体選ぶ",
                "選擇要消滅的、登場消耗值少於等於此數碼寶貝進化元張數的對方數碼寶貝 2 隻",
                "选择要消灭的、登场费用不高于此数码宝贝进化源张数的对方数码宝贝 2 只",
        ),
    }
    ex12_061("EX12-061") {
        TRASH_GATE: PromptRef (
            "Trash 1 card with the [Puppet] or [TB] trait from your hand to draw 2 cards?",
                "自分の手札から、特徴「パペット型」か「TB」を持つカード1枚を破棄することで、≪2ドロー≫する？",
                "從我方手牌中，廢除1張擁有「玩偶型」或「TB」特徵的卡片，《2抽》？",
                "从我方的手牌中，丢弃1张拥有“玩偶型”或“TB”特征的卡牌，《抽2张卡》？",
        ),
        TRASH_PICK: PromptRef (
            "Choose 1 card with the [Puppet] or [TB] trait from your hand to trash",
                "自分の手札から、破棄する特徴「パペット型」か「TB」を持つカード1枚を選ぶ",
                "從我方手牌中，選擇1張擁有「玩偶型」或「TB」特徵的卡片廢除",
                "从我方的手牌中，选择1张拥有“玩偶型”或“TB”特征的卡牌丢弃",
        ),
    }
    ex12_062("EX12-062") {
        DELETE_GATE: PromptRef (
            "Delete 1 of your Digimon to delete 1 of your opponent's level 4 or lower Digimon?",
                "自分のデジモンを1体消滅させ、相手のLv.4以下のデジモンを1体消滅させる？",
                "消滅 1 隻你的數碼寶貝，以消滅 1 隻對方 Lv.4 以下的數碼寶貝？",
                "消灭我方的 1 只数码宝贝，并消灭对方 1 只等级不高于 Lv.4 的数码宝贝？",
        ),
        OWN_PICK: PromptRef (
            "Choose 1 of your Digimon to delete",
                "消滅する自分のデジモンを1体選ぶ",
                "選擇要消滅的 1 隻你的數碼寶貝",
                "选择要消灭的 1 只我方数码宝贝",
        ),
        OPP_PICK: PromptRef (
            "Choose 1 of your opponent's level 4 or lower Digimon to delete",
                "消滅する相手のLv.4以下のデジモンを1体選ぶ",
                "選擇要消滅的 1 隻對方 Lv.4 以下的數碼寶貝",
                "选择要消灭的对方 1 只等级不高于 Lv.4 的数码宝贝",
        ),
    }
    ex12_063("EX12-063") {
        SUSPEND_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon or Tamers to suspend",
                "レストさせる相手のデジモンかテイマーを1体選ぶ",
                "選擇要使其休息的對方數碼寶貝或馴獸師 1 隻",
                "选择要转换为休息状态的对方数码宝贝或驯兽师 1 只",
        ),
        LOCK_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon or Tamers that can't unsuspend until their turn ends",
                "相手のターン終了までアクティブにできない相手のデジモンかテイマーを1体選ぶ",
                "選擇在對方回合結束前不能置為活動狀態的對方數碼寶貝或馴獸師 1 隻",
                "选择直到对方的回合结束为止不能转换为活跃状态的对方数码宝贝或驯兽师 1 只",
        ),
        PLAY_GATE: PromptRef (
            "Play 1 level 4 or lower Digimon card with the [Puppet] or [TB] trait from your trash without paying the cost?",
                "自分のトラッシュから、特徴「パペット型」か「TB」を持つLv.4以下のデジモンカード1枚をコストを支払わずに登場させる？",
                "從我方廢卡區不需耗費消耗值登場1張擁有「玩偶型」或「TB」特徵Lv.4以下的數碼寶貝卡片？",
                "从我方废弃区不支付费用登场1张拥有“玩偶型”或“TB”特征且等级不高于Lv.4的数码宝贝卡牌？",
        ),
    }
    ex12_064("EX12-064") {
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's level 4 or lower Digimon to delete",
                "消滅させるLv.4以下の相手のデジモンを1体選ぶ",
                "選擇對方1隻Lv.4以下的數碼寶貝消滅",
                "选择对方1只等级不高于Lv.4的数码宝贝消灭",
        ),
        DEDIGI_PICK: PromptRef (
            "This effect didn't delete — choose 1 of your opponent's Digimon to ＜De-Digivolve 1＞",
                "この効果で消滅しなかったため、≪退化1≫させる相手のデジモン1体を選ぶ",
                "以此效果沒有消滅，選擇對方1隻數碼寶貝《退化1》",
                "通过此效果没有消灭，选择对方的1只数码宝贝《退化1》",
        ),
        REACT_GATE: PromptRef (
            "Activate 1 of this Digimon's [When Digivolving] effects?",
                "このデジモンの【進化時】効果1つを発揮する？",
                "發揮此數碼寶貝的1項【進化時】效果？",
                "发动此数码宝贝的1个【进化时】效果？",
        ),
        UNSUSPEND_GATE: PromptRef (
            "Unsuspend this Digimon to delete 1 of your Digimon with the lowest play cost?",
                "このデジモンをアクティブにすることで、登場コストが最も低い自分のデジモン1体を消滅させる？",
                "將此數碼寶貝置為活動狀態，消滅我方1隻登場消耗值最低的數碼寶貝？",
                "将此数码宝贝转换为活跃状态，消灭我方1只登场费用最低的数码宝贝？",
        ),
        SAC_PICK: PromptRef (
            "Choose 1 of your Digimon with the lowest play cost to delete",
                "消滅させる、登場コストが最も低い自分のデジモンを1体選ぶ",
                "選擇我方1隻登場消耗值最低的數碼寶貝消滅",
                "选择要消灭的、登场费用最低的我方数码宝贝 1 只",
        ),
    }
    ex12_065("EX12-065") {
        PLAY_GATE: PromptRef (
            "Play 1 play cost 5 or lower [Puppet] or [Shambala] trait card from your trash without paying the cost?",
                "トラッシュから、登場コスト5以下の特徴「パペット型」/「シャンバラ」のカード1枚をコストを支払わず登場させる？",
                "從你的廢卡區不需耗費消耗值登場 1 張擁有「玩偶型」/「香巴拉」特徵且登場消耗值 5 以下的卡片？",
                "从你的废弃区不支付费用登场 1 张拥有“玩偶型”/“香巴拉”特征且登场费用不高于 5 的卡牌？",
        ),
        BOTTOM_PICK: PromptRef (
            "Choose 1 of your opponent's lowest level Digimon to return to the bottom of the deck",
                "デッキの下に戻す、Lv.が最も低い相手のデジモンを1体選ぶ",
                "選擇要放回卡組下面的、對方 Lv.最低的數碼寶貝 1 隻",
                "选择要放回到其卡组最下方的、对方 Lv.数值最低的数码宝贝 1 只",
        ),
    }
    ex12_066("EX12-066") {
        SUSPEND_GATE: PromptRef (
            "Suspend this Tamer to digivolve the attacker (cost -1) or use an Option (cost -2)?",
                "このテイマーをレストさせ、アタック中のデジモンの進化（コスト-1）かオプション使用（コスト-2）を行う？",
                "要使此馴獸師休息，讓攻擊的數碼寶貝進化（耗費進化消耗值-1）或使用行動卡（耗費消耗值-2）嗎？",
                "要将此驯兽师转换为休息状态，让攻击的数码宝贝进化（需支付的费用-1）或使用选项卡牌（需支付的费用-2）吗？",
        ),
        MODE_DIGIVOLVE: PromptRef (
            "Digivolve (cost -1)",
                "進化させる（コスト-1）",
                "進化（耗費進化消耗值-1）",
                "进化（需支付的费用-1）",
        ),
        MODE_USE_OPTION: PromptRef (
            "Use Option (cost -2)",
                "オプション使用（コスト-2）",
                "使用行動卡（耗費消耗值-2）",
                "使用选项卡牌（需支付的费用-2）",
        ),
        MODE_PROMPT: PromptRef (
            "Choose 1 effect: digivolve the attacker (cost -1), or use 1 Option from your hand (cost -2)",
                "効果を1つ選ぶ：アタック中のデジモンを進化させる（コスト-1）／自分の手札のオプションを使用する（コスト-2）",
                "選擇 1 項效果：讓攻擊的數碼寶貝進化（耗費進化消耗值-1）／從我方手牌使用 1 張行動卡（耗費消耗值-2）",
                "选择 1 个效果：让攻击的数码宝贝进化（需支付的费用-1）／从我方手牌使用 1 张选项卡牌（需支付的费用-2）",
        ),
        DV_PICK: PromptRef (
            "Choose 1 level 6 or lower card with [Gammamon] in its text or the [VB] trait in your hand for the attacker to digivolve into with the cost reduced by 1",
                "自分の手札から、アタック中のデジモンが支払うコスト-1で進化する、Lv.6以下の、「ガンマモン」の記述があるか特徴「VB」を持つカード1枚を選ぶ",
                "從我方手牌，選擇攻擊中的數碼寶貝要耗費進化消耗值-1進化成的1張Lv.6以下、有記載「伽馬獸」或擁有「VB」特徵的卡片",
                "从我方手牌，选择攻击中的数码宝贝要以需支付的费用-1进化成的1张等级不高于Lv.6，且记述有“伽马兽”或拥有“VB”特征的卡牌",
        ),
        OPT_PICK: PromptRef (
            "Choose 1 Option card with [Gammamon] in its text or the [VB] trait in your hand to use with the cost reduced by 2",
                "自分の手札から、支払うコスト-2で使用する、「ガンマモン」の記述があるか特徴「VB」を持つオプションカード1枚を選ぶ",
                "從我方手牌，選擇要耗費消耗值-2使用的1張有記載「伽馬獸」或擁有「VB」特徵的行動卡",
                "从我方手牌，选择要以需支付的费用-2使用的1张记述有“伽马兽”或拥有“VB”特征的选项卡牌",
        ),
    }
    ex12_067("EX12-067") {
        SUSPEND_GATE: PromptRef (
            "Suspend this Tamer to digivolve the attacking Digimon into a level 6 or lower matching card in your hand (cost -1), or use 1 matching Option card from your hand (cost -2)?",
                "このテイマーをレストさせることで、アタックしたそのデジモンを手札の条件に合うLv.6以下のカードに進化させる（支払うコスト-1）か、手札の条件に合うオプションカード1枚を使用する（支払うコスト-2）？",
                "使此馴獸師休息，將攻擊的該數碼寶貝進化成我方手牌中符合條件且Lv.6以下的卡片（耗費進化消耗值-1），或從我方手牌中使用1張符合條件的行動卡（耗費消耗值-2）？",
                "将此驯兽师转换为休息状态，将进行攻击的该数码宝贝进化成我方手牌中符合条件且等级不高于Lv.6的卡牌（需支付的费用-1），或从我方手牌中使用1张符合条件的选项卡牌（需支付的费用-2）？",
        ),
        MODE_PROMPT: PromptRef (
            "Choose 1 effect: digivolve the attacking Digimon into a matching level 6 or lower card in your hand (cost -1), or use 1 matching Option card from your hand (cost -2)",
                "効果を1つ選ぶ：アタックしたそのデジモンを手札の条件に合うLv.6以下のカードに進化させる（支払うコスト-1）か、手札の条件に合うオプションカード1枚を使用する（支払うコスト-2）",
                "選擇1項效果：將攻擊的該數碼寶貝進化成我方手牌中符合條件且Lv.6以下的卡片（耗費進化消耗值-1），或從我方手牌中使用1張符合條件的行動卡（耗費消耗值-2）",
                "选择1个效果：将进行攻击的该数码宝贝进化成我方手牌中符合条件且等级不高于Lv.6的卡牌（需支付的费用-1），或从我方手牌中使用1张符合条件的选项卡牌（需支付的费用-2）",
        ),
        MODE_DIGIVOLVE: PromptRef (
            "Digivolve (cost -1)",
                "進化する（コスト-1）",
                "進化（耗費進化消耗值-1）",
                "进化（需支付的费用-1）",
        ),
        MODE_USE_OPTION: PromptRef (
            "Use Option (cost -2)",
                "オプションを使用する（コスト-2）",
                "使用行動卡（耗費消耗值-2）",
                "使用选项卡牌（需支付的费用-2）",
        ),
        DV_PICK: PromptRef (
            "Choose 1 level 6 or lower card from your hand (with [Jellymon] in its text or the [DS] trait) to digivolve the attacking Digimon into with the cost reduced by 1",
                "自分の手札から、アタックしたそのデジモンの進化先となる、Lv.6以下の、「ジェリーモン」の記述があるか特徴「DS」を持つカード1枚を選ぶ（支払うコスト-1）",
                "從我方手牌中，選擇1張Lv.6以下、有記載「海蜇獸」或擁有「DS」特徵的卡片，將攻擊的該數碼寶貝耗費進化消耗值-1進化成該卡",
                "从我方手牌中，选择1张等级不高于Lv.6，且记述有“洁莉兽”或拥有“DS”特征的卡牌，将进行攻击的该数码宝贝以需支付的费用-1进化成该卡牌",
        ),
        OPT_PICK: PromptRef (
            "Choose 1 Option card with [Jellymon] in its text or the [DS] trait to use from your hand (cost -2)",
                "自分の手札から、使用する「ジェリーモン」の記述があるか特徴「DS」を持つオプションカード1枚を選ぶ（支払うコスト-2）",
                "從我方手牌中，選擇1張有記載「海蜇獸」或擁有「DS」特徵的行動卡，耗費消耗值-2使用",
                "从我方手牌中，选择1张记述有“洁莉兽”或拥有“DS”特征的选项卡牌，以需支付的费用-2使用",
        ),
    }
    ex12_068("EX12-068") {
        SUSPEND_GATE: PromptRef (
            "Suspend this Tamer to choose 1 effect: the attacker may digivolve into a level 6 or lower card with [Angoramon] in its text or the [NSp] trait in your hand (digivolution cost -1), or you may use 1 Option card with [Angoramon] in its text or the [NSp] trait from your hand (use cost -2)?",
                "このテイマーをレストさせて、アタック中のデジモンを手札のLv.6以下の「アンゴラモン」の記述があるか特徴「NSp」を持つカードに進化できる（支払う進化コスト-1）か、手札から「アンゴラモン」の記述があるか特徴「NSp」を持つオプションカード1枚を使用できる（支払う使用コスト-2）効果を1つ選ぶ？",
                "使此馴獸師休息，選擇 1 項效果：攻擊的數碼寶貝可以進化成手牌中 Lv.6 以下、有記載「安哥拉獸」或擁有「NSp」特徵的卡片（進化消耗值 -1）；或可從手牌使用 1 張有記載「安哥拉獸」或擁有「NSp」特徵的行動卡（使用消耗值 -2）？",
                "将此驯兽师转换为休息状态，选择 1 个效果：可以将攻击的数码宝贝进化成手牌中等级不高于 Lv.6，且记述有“安哥拉兽”或拥有“NSp”特征的卡牌（需支付的进化费用 -1）；或可以从手牌使用 1 张记述有“安哥拉兽”或拥有“NSp”特征的选项卡牌（需支付的使用费用 -2）？",
        ),
        MODE_PROMPT: PromptRef (
            "Choose 1 effect: digivolve the attacker (cost -1), or use 1 Option from your hand (cost -2)",
                "効果を1つ選ぶ：アタック中のデジモンを進化させる（コスト-1）／手札のオプションを使用する（コスト-2）",
                "選擇 1 項效果：攻擊的數碼寶貝可以進化（進化消耗值 -1）／可從手牌使用 1 張行動卡（使用消耗值 -2）",
                "选择 1 个效果：让攻击的数码宝贝进化（费用 -1）／从手牌使用 1 张选项卡牌（费用 -2）",
        ),
        MODE_DIGIVOLVE: PromptRef (
            "Digivolve (cost -1)",
                "進化する（コスト-1）",
                "進化（進化消耗值 -1）",
                "进化（费用 -1）",
        ),
        MODE_USE_OPTION: PromptRef (
            "Use Option (cost -2)",
                "オプションを使用する（コスト-2）",
                "使用行動卡（使用消耗值 -2）",
                "使用选项卡牌（费用 -2）",
        ),
        DV_PICK: PromptRef (
            "Choose a level 6 or lower card with [Angoramon] in its text or the [NSp] trait to digivolve the attacker into (cost -1)",
                "アタック中のデジモンの進化先となる、手札のLv.6以下で、「アンゴラモン」の記述があるか特徴「NSp」を持つカードを選ぶ（支払う進化コスト-1）",
                "選擇攻擊數碼寶貝要進化成的手牌中 Lv.6 以下、有記載「安哥拉獸」或擁有「NSp」特徵的卡片（進化消耗值 -1）",
                "选择攻击数码宝贝要进化成的手牌中等级不高于 Lv.6，且记述有“安哥拉兽”或拥有“NSp”特征的卡牌（需支付的进化费用 -1）",
        ),
        OPT_PICK: PromptRef (
            "Choose 1 Option card with [Angoramon] in its text or the [NSp] trait to use from your hand (cost -2)",
                "使用する、「アンゴラモン」の記述があるか特徴「NSp」のオプションカードを1枚選ぶ（コスト-2）",
                "選擇你的手牌中要使用的、有記載「安哥拉獸」或擁有「NSp」特徵的行動卡 1 張（使用消耗值 -2）",
                "选择要使用的、记述有[安哥拉兽]或具有[NSp]特征的选项卡牌 1 张（费用 -2）",
        ),
    }
    ex12_069("EX12-069") {
        ATTACK_GATE: PromptRef (
            "Play 1 Digimon card with the [VB] trait and the same level as the attacker from your hand with the cost reduced by 3?",
                "自分の手札から、アタック中のデジモンと同じLv.の特徴「VB」を持つデジモンカード1枚を支払うコスト-3で登場させる？",
                "從我方手牌，耗費消耗值-3登場1張與攻擊中的數碼寶貝Lv.相同、擁有「VB」特徵的數碼寶貝卡片？",
                "从我方手牌，以需支付的费用-3登场1张与攻击中的数码宝贝Lv.数值相同且拥有“VB”特征的数码宝贝卡牌？",
        ),
        ATTACK_PICK: PromptRef (
            "Choose 1 Digimon card with the [VB] trait and the same level as the attacker in your hand to play with the cost reduced by 3",
                "自分の手札から、支払うコスト-3で登場させる、アタック中のデジモンと同じLv.の特徴「VB」を持つデジモンカード1枚を選ぶ",
                "從我方手牌，選擇要耗費消耗值-3登場的1張與攻擊中的數碼寶貝Lv.相同、擁有「VB」特徵的數碼寶貝卡片",
                "从我方手牌，选择要以需支付的费用-3登场的1张与攻击中的数码宝贝Lv.数值相同且拥有“VB”特征的数码宝贝卡牌",
        ),
        PLAY_GATE: PromptRef (
            "Play 1 level 5 or lower Digimon card with the [VB] trait from your hand without paying the cost?",
                "自分の手札から、特徴「VB」を持つLv.5以下のデジモンカード1枚をコストを支払わずに登場させる？",
                "從我方手牌不需耗費消耗值登場1張擁有「VB」特徵Lv.5以下的數碼寶貝卡片？",
                "从我方手牌不支付费用登场1张拥有“VB”特征且等级不高于Lv.5的数码宝贝卡牌？",
        ),
    }
    ex12_070("EX12-070") {
        BY_GATE: PromptRef (
            "Trash 1 [TB] trait card from your hand to ＜Draw 2＞ and place this card in the battle area?",
                "手札から特徴「TB」のカード1枚を破棄し、≪2ドロー≫してこのカードをバトルエリアに置く？",
                "從我方手牌中，廢除1張擁有「TB」特徵的卡片，《2抽》並將這張卡片放置在戰鬥區？",
                "从我方的手牌中，丢弃1张拥有“TB”特征的卡牌，《抽2张卡》并将此卡牌置于战斗区？",
        ),
        BY_PICK: PromptRef (
            "Choose 1 [TB] trait card in your hand to trash",
                "破棄する、手札の特徴「TB」のカードを1枚選ぶ",
                "從我方手牌中，選擇1張擁有「TB」特徵的卡片廢除",
                "从我方的手牌中，选择1张拥有“TB”特征的卡牌丢弃",
        ),
        DELAY_GATE: PromptRef (
            "＜Delay＞: trash this Option to play 1 [Sanmyojin] trait Digimon card from your hand without paying the cost?",
                "≪ディレイ≫：このカードを破棄し、手札から特徴「三明神」のデジモンカード1枚をコストを支払わず登場させる？",
                "《延遲》：廢除這張卡片，從我方手牌中，不需耗費消耗值登場1張擁有「三明神」特徵的數碼寶貝卡？",
                "《延迟》：丢弃此卡牌，从我方的手牌中，不支付费用登场1张拥有“三明神”特征的数码宝贝卡牌？",
        ),
        DELAY_PICK: PromptRef (
            "Choose 1 [Sanmyojin] trait Digimon card from your hand to play without paying the cost",
                "自分の手札から、コストを支払わずに登場させる、特徴「三明神」を持つデジモンカード1枚を選ぶ",
                "從我方手牌中，選擇1張擁有「三明神」特徵的數碼寶貝卡，不需耗費消耗值登場",
                "从我方的手牌中，选择1张拥有“三明神”特征的数码宝贝卡牌，不支付费用登场",
        ),
    }
    ex12_071("EX12-071") {
        BY_GATE: PromptRef (
            "Trash 1 [SW] trait card from your hand to ＜Draw 2＞ and place this card in the battle area?",
                "手札から特徴「SW」のカード1枚を破棄し、≪2ドロー≫してこのカードをバトルエリアに置く？",
                "從你的手牌廢除 1 張擁有「SW」特徵的卡片，《2抽》並將這張卡片放置在戰鬥區？",
                "从你的手牌丢弃 1 张拥有“SW”特征的卡牌，并《抽2张卡》，接着将此卡牌置于战斗区？",
        ),
        BY_PICK: PromptRef (
            "Choose 1 [SW] trait card in your hand to trash",
                "破棄する、手札の特徴「SW」のカードを1枚選ぶ",
                "選擇你的手牌中要廢除的、擁有「SW」特徵的卡片 1 張",
                "选择你的手牌中要丢弃的、拥有“SW”特征的卡牌 1 张",
        ),
        DELAY_GATE: PromptRef (
            "＜Delay＞: trash this Option, then 1 of your [SW] trait Digimon may digivolve into a [Saneiketsu] trait Digimon card in your hand without paying the cost?",
                "≪ディレイ≫：このカードを破棄し、特徴「SW」を持つ自分のデジモン1体を手札の特徴「三英傑」を持つデジモンカードにコストを支払わずに進化できる？",
                "《延遲》：廢除這張卡片，我方 1 隻擁有「SW」特徵的數碼寶貝可以不需耗費消耗值進化成手牌中擁有「三英傑」特徵的數碼寶貝卡？",
                "《延迟》：丢弃此卡牌，可以不支付费用将我方 1 只拥有“SW”特征的数码宝贝进化成手牌中拥有“三英杰”特征的数码宝贝卡牌？",
        ),
        DELAY_TARGET: PromptRef (
            "Choose 1 of your [SW] trait Digimon to digivolve",
                "進化させる、自分の特徴「SW」のデジモンを1体選ぶ",
                "選擇要進化的你的[SW]特徵數碼寶貝 1 隻",
                "选择要进化的你的[SW]特征数码宝贝 1 只",
        ),
        DELAY_PICK: PromptRef (
            "Choose the [Saneiketsu] trait Digimon card in your hand to digivolve into without paying the cost",
                "コストを支払わずに進化する、手札の特徴「三英傑」を持つデジモンカードを選ぶ",
                "選擇要不需耗費消耗值進化成的、手牌中擁有「三英傑」特徵的數碼寶貝卡",
                "选择要不支付费用进化成的、手牌中拥有“三英杰”特征的数码宝贝卡牌",
        ),
    }
    ex12_072("EX12-072") {
        PLAY_GATE: PromptRef (
            "Play 1 level 5 or lower Digimon card with the [ME] trait from your hand without paying the cost?",
                "自分の手札から、特徴「ME」を持つLv.5以下のデジモンカード1枚をコストを支払わずに登場させる？",
                "從我方手牌不需耗費消耗值登場1張擁有「ME」特徵Lv.5以下的數碼寶貝卡片？",
                "从我方手牌不支付费用登场1张拥有“ME”特征且等级不高于Lv.5的数码宝贝卡牌？",
        ),
    }
    ex12_073("EX12-073") {
        GROUP_USE_REQ_TRAIT: HeadingRef (
            "[NSp], [DS], [NSo], [WG], [ME] or [VB] trait card",
                "特徴「NSp」/「DS」/「NSo」/「WG」/「ME」/「VB」を持つカード",
                "擁有「NSp」/「DS」/「NSo」/「WG」/「ME」/「VB」特徵的卡片",
                "拥有“NSp”/“DS”/“NSo”/“WG”/“ME”/“VB”特征的卡牌",
        ),
        REVEAL_ADD: PromptRef (
            "Add 1 [NSp], [DS], [NSo], [WG], [ME] or [VB] trait card among the revealed cards to your hand",
                "オープンしたカードから、特徴[NSp]/[DS]/[NSo]/[WG]/[ME]/[VB]のカードを1枚手札に加える",
                "從翻開的卡片中，選擇 1 張擁有[NSp]/[DS]/[NSo]/[WG]/[ME]/[VB]特徵的卡片加入手牌",
                "从翻开的卡牌中，选择 1 张拥有[NSp]/[DS]/[NSo]/[WG]/[ME]/[VB]特征的卡牌加入手牌",
        ),
        DELAY_GATE: PromptRef (
            "Trash this Option card in your battle area to gain 2 memory?",
                "バトルエリアのこのオプションカードを破棄して、メモリー+2する？",
                "廢除戰鬥區的這張行動卡，記憶體+2？",
                "丢弃战斗区的此选项卡牌，内存值+2？",
        ),
    }
    ex12_074("EX12-074") {
        ATTACK_GATE: PromptRef (
            "Digivolve the attacker into a [Shambala] trait Digimon card in your hand with the cost reduced by 1?",
                "アタック中のデジモンを、手札の特徴「シャンバラ」のデジモンカードにコスト-1で進化させる？",
                "讓攻擊的數碼寶貝耗費進化消耗值 -1，進化成手牌中擁有「香巴拉」特徵的數碼寶貝卡？",
                "要让攻击的数码宝贝以费用 -1 进化成手牌中的[香巴拉]特征数码宝贝卡牌吗？",
        ),
        ATTACK_PICK: PromptRef (
            "Choose the [Shambala] trait Digimon card to digivolve the attacker into (cost -1)",
                "進化先となる、手札の特徴「シャンバラ」のデジモンカードを選ぶ（コスト-1）",
                "選擇攻擊數碼寶貝要進化成的、手牌中擁有「香巴拉」特徵的數碼寶貝卡（進化消耗值 -1）",
                "选择攻击数码宝贝的进化目标：[香巴拉]特征数码宝贝卡牌（费用 -1）",
        ),
        PLAY_PICK: PromptRef (
            "Choose 1 [Shambala] trait card in your hand to play (play cost -3)",
                "支払う登場コスト-3で登場させる、自分の手札の特徴「シャンバラ」を持つカード1枚を選ぶ",
                "選擇你的手牌中 1 張擁有「香巴拉」特徵的卡片登場（登場消耗值 -3）",
                "选择你的手牌中 1 张拥有“香巴拉”特征的卡牌登场（需支付的登场费用 -3）",
        ),
        SEC_GATE: PromptRef (
            "Play 1 play cost 5 or lower [Shambala] trait card from your hand or trash without paying the cost?",
                "手札かトラッシュから、登場コスト5以下の特徴「シャンバラ」のカード1枚をコストを支払わず登場させる？",
                "從你的手牌或廢卡區不需耗費消耗值登場 1 張擁有「香巴拉」特徵且登場消耗值 5 以下的卡片？",
                "从你的手牌或废弃区不支付费用登场 1 张拥有“香巴拉”特征且登场费用不高于 5 的卡牌？",
        ),
    }
    ex12_075("EX12-075") {
        GROUP_SHAMBALA: HeadingRef (
            "[Shambala] trait card",
                "特徴「シャンバラ」を持つカード",
                "擁有「香巴拉」特徵的卡片",
                "拥有“香巴拉”特征的卡牌",
        ),
        REVEAL_ADD: PromptRef (
            "Add 1 card with the [Shambala] trait among the revealed cards to your hand",
                "オープンしたカードから、特徴「シャンバラ」を持つカード1枚を手札に加える",
                "從翻開的卡片中，選擇1張擁有「香巴拉」特徵的卡片加入手牌",
                "从翻开的卡牌中，选择1张拥有“香巴拉”特征的卡牌加入手牌",
        ),
        DELAY_GATE: PromptRef (
            "Trash this [Kunlun's Imperial Decree] in your battle area to gain 2 memory?",
                "自分のバトルエリアのこの「コンロンの勅令」を破棄して、メモリー+2する？",
                "廢除我方戰鬥區的此「崑崙的敕令」，記憶體+2？",
                "丢弃我方战斗区的此“昆仑的敕令”，内存值+2？",
        ),
    }
    ex12_076("EX12-076") {
        PLACE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to place as the top security card",
                "相手のセキュリティの一番上に置く、相手のデジモンを1体選ぶ",
                "選擇 1 隻對方的數碼寶貝，放置在其安全區上面",
                "选择 1 只对方的数码宝贝，置于其安防区最上方",
        ),
    }
