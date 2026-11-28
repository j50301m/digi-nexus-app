    bt25_055("BT25-055") {
        SUSPEND_PICK: PromptRef (
            "Choose 1 Digimon to suspend (yours or your opponent's)",
                "レストさせるデジモンを1体選ぶ（自分または相手）",
                "選擇要使其休息的 1 隻數碼寶貝（我方或對方的）",
                "选择要转换为休息状态的 1 只数码宝贝（我方或对方的）",
        ),
        UNSUSPEND_PICK: PromptRef (
            "Choose 1 of your Digimon to unsuspend",
                "アクティブにする自分のデジモンを1体選ぶ",
                "選擇要置為活動狀態的 1 隻我方數碼寶貝",
                "选择要转换为活跃状态的 1 只我方数码宝贝",
        ),
        PLAY_GATE: PromptRef (
            "Play 1 4000 DP or lower Digimon card with [Vegetation], [Plant], [Avian] or [Bird] in any of its traits or the [TS] trait from your hand without paying the cost?",
                "手札から、DP4000以下の、特徴に「植物型」/「鳥」を含むか特徴「TS」を持つデジモンカード1枚を、コストを支払わず登場させる？",
                "從我方手牌不需耗費消耗值登場1張DP值4000以下、含有「植物型」或「鳥」特徵或擁有「TS」特徵的數碼寶貝卡？",
                "从我方手牌不支付费用登场1张DP不高于4000，且（特征中包含“植物型”或“鸟”或拥有“TS”特征）的数码宝贝卡牌？",
        ),
        PLAY_PICK: PromptRef (
            "Choose 1 4000 DP or lower Digimon card with [Vegetation], [Plant], [Avian] or [Bird] in any of its traits or the [TS] trait in your hand to play without paying the cost",
                "コストを支払わず登場させる、DP4000以下の、特徴に「植物型」/「鳥」を含むか特徴「TS」を持つ手札のデジモンカードを1枚選ぶ",
                "選擇要不需耗費消耗值登場的、DP值4000以下且（含有「植物型」或「鳥」特徵或擁有「TS」特徵）的手牌數碼寶貝卡",
                "选择要不支付费用登场的、DP不高于4000且（特征中包含“植物型”或“鸟”或拥有“TS”特征）的手牌数码宝贝卡牌",
        ),
        SWITCH_GATE: PromptRef (
            "Change the attack target to 1 of your suspended Digimon?",
                "アタックの対象をレスト状態の自分のデジモン1体に変更する？",
                "將攻擊對象變更為 1 隻休息狀態的我方數碼寶貝？",
                "将攻击目标变更为 1 只处于休息状态的我方数码宝贝？",
        ),
        SWITCH_PICK: PromptRef (
            "Choose 1 of your suspended Digimon to become the attack target",
                "アタックの対象にするレスト状態の自分のデジモンを1体選ぶ",
                "選擇 1 隻休息狀態的我方數碼寶貝作為攻擊對象",
                "选择 1 只处于休息状态的我方数码宝贝作为攻击目标",
        ),
    }
    bt25_056("BT25-056") {
        LINK_GATE: PromptRef (
            "Link 1 [Social], [Tool] or [Game] trait Digimon card from your hand or this Digimon's digivolution cards to this Digimon with the cost reduced by 2?",
                "自分の手札かこのデジモンの進化元から、特徴「ソーシャル」/「ツール」/「ゲーム」を持つデジモンカード1枚を、支払うコスト-2でこのデジモンにリンクする？",
                "從我方手牌中或此數碼寶貝的進化元中，將 1 張擁有「社交」/「工具」/「遊戲」特徵的數碼寶貝卡耗費消耗值-2與此數碼寶貝連線？",
                "从我方手牌中或此数码宝贝的进化源中，将 1 张拥有“社交”/“工具”/“游戏”特征的数码宝贝卡牌以需支付的费用-2与此数码宝贝链接？",
        ),
        LINK_PICK: PromptRef (
            "Choose the [Social]/[Tool]/[Game] trait Digimon card to link (from your hand or this Digimon's digivolution cards)",
                "リンクする特徴「ソーシャル」/「ツール」/「ゲーム」を持つデジモンカードを、手札かこのデジモンの進化元から選ぶ",
                "從我方手牌中或此數碼寶貝的進化元中，選擇要連線的 1 張擁有「社交」/「工具」/「遊戲」特徵的數碼寶貝卡",
                "从我方手牌中或此数码宝贝的进化源中，选择要链接的 1 张拥有“社交”/“工具”/“游戏”特征的数码宝贝卡牌",
        ),
        SUSPEND_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon or Tamers to suspend",
                "レストさせる相手のデジモン/テイマーを1体選ぶ",
                "選擇要使其休息的 1 隻對方數碼寶貝或馴獸師",
                "选择要转换为休息状态的 1 只对方数码宝贝或驯兽师",
        ),
        BOUNCE_PICK: PromptRef (
            "Choose 1 of your opponent's suspended Digimon to return to the bottom of the deck",
                "デッキの下に戻すレスト状態の相手のデジモンを1体選ぶ",
                "選擇對方 1 隻休息狀態的數碼寶貝放回卡組下面",
                "选择对方 1 只休息状态的数码宝贝放回到其卡组最下方",
        ),
    }
    bt25_057("BT25-057") {
        COST_GATE: PromptRef (
            "Trash the bottom face-down card under 1 of your Tamers to ＜De-Digivolve 1＞ 1 of your opponent's Digimon?",
                "自分のテイマーの下の裏向きカードを下から1枚破棄して、相手のデジモン1体を≪退化1≫する？",
                "從最下面廢除1張我方馴獸師下面背面朝上的卡片，將對方1隻數碼寶貝《退化1》？",
                "丢弃我方驯兽师下方正面朝下的卡牌中最下方的1张，并将对方1只数码宝贝《退化1》？",
        ),
        DEDIG_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to ＜De-Digivolve 1＞",
                "≪退化1≫する相手のデジモンを1体選ぶ",
                "選擇要《退化1》的 1 隻對方數碼寶貝",
                "选择要《退化1》的 1 只对方数码宝贝",
        ),
        BATTLE_GATE: PromptRef (
            "Have this Digimon battle 1 of your opponent's Digimon?",
                "このデジモンと相手のデジモン1体でバトルする？",
                "使此數碼寶貝與對方1隻數碼寶貝進行對戰？",
                "让此数码宝贝与 1 只对方数码宝贝进行战斗？",
        ),
        BATTLE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to battle against",
                "バトルする相手のデジモンを1体選ぶ",
                "選擇要與此數碼寶貝對戰的對方1隻數碼寶貝",
                "选择要与之战斗的 1 只对方数码宝贝",
        ),
        GRANT_PICK: PromptRef (
            "Choose 1 of your Digimon to gain ＜Rush＞, ＜Security A. +1＞ and +5000 DP for this turn (it may then attack). The Japanese text says this turn and takes priority over the printed English opponent-turn wording.",
                "ターン終了まで≪速攻≫と≪Sアタック+1≫を得てDP+5000する自分のデジモン1体を選ぶ（その後、そのデジモンでアタックできる）",
                "選擇我方1隻數碼寶貝，在這個回合結束前獲得《速攻》《S攻擊+1》並且DP值+5000（之後可以使用該數碼寶貝進行攻擊）",
                "选择我方的1只数码宝贝，直到本回合结束为止获得《速攻》和《安防攻击+1》效果且DP+5000（此后可以用该数码宝贝进行攻击）",
        ),
    }
    bt25_058("BT25-058") {
        SUSPEND_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon or Tamers to suspend",
                "レストさせる相手のデジモン/テイマーを1体選ぶ",
                "選擇要使其休息的 1 隻對方數碼寶貝或馴獸師",
                "选择要转换为休息状态的 1 只对方数码宝贝或驯兽师",
        ),
        LOCK_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon or Tamers that can't unsuspend until their turn ends",
                "相手のターン終了までアクティブにならない相手のデジモン/テイマーを1体選ぶ",
                "選擇直到對方回合結束為止無法為活動狀態的 1 隻對方數碼寶貝或馴獸師",
                "选择直到对方的回合结束为止无法转换为活跃状态的 1 只对方数码宝贝或驯兽师",
        ),
        DEDIG_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to ＜De-Digivolve 1＞",
                "≪退化1≫する相手のデジモンを1体選ぶ",
                "選擇要《退化1》的 1 隻對方數碼寶貝",
                "选择要《退化1》的 1 只对方数码宝贝",
        ),
        BATTLE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to battle against",
                "バトルする相手のデジモンを1体選ぶ",
                "選擇要與之對戰的 1 隻對方數碼寶貝",
                "选择要与之战斗的 1 只对方数码宝贝",
        ),
    }
    bt25_059("BT25-059") {
        SUSPEND_PICK: PromptRef (
            "Choose up to 2 Digimon to suspend (yours or your opponent's)",
                "レストさせるデジモンを2体まで選ぶ（自分/相手）",
                "選擇至多 2 隻要使其休息的數碼寶貝（我方或對方）",
                "选择最多 2 只要转换为休息状态的数码宝贝（我方或对方）",
        ),
        DRAIN_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to get -3000 DP for each suspended Digimon until their turn ends",
                "相手のターン終了まで、レスト状態のデジモン1体ごとにDP-3000する相手のデジモンを1体選ぶ",
                "選擇對方 1 隻數碼寶貝，在對方回合結束前，場上每有 1 隻休息狀態的數碼寶貝，該數碼寶貝 DP值-3000",
                "选择对方 1 只数码宝贝，直到对方的回合结束为止，场上每有 1 只休息状态的数码宝贝，被选中的数码宝贝 DP-3000",
        ),
    }
    bt25_060("BT25-060") {
        LINK_GATE: PromptRef (
            "Link 1 Digimon card with the [Appmon] trait from your hand or this Digimon's digivolution cards to this Digimon without paying the cost so 1 of your Digimon may unsuspend?",
                "自分の手札かこのデジモンの進化元から特徴「アプモン」を持つデジモンカード1枚をこのデジモンにコストを支払わずリンクさせることで、自分のデジモン1体をアクティブにしてもよい？",
                "從我方手牌中或此數碼寶貝的進化元中，使1張擁有「APP獸」特徵的數碼寶貝卡不需耗費消耗值與此數碼寶貝連線，可將我方1隻數碼寶貝置為活動狀態？",
                "从我方手牌中或此数码宝贝的进化源中，不支付费用将1张拥有“应用兽”特征的数码宝贝卡牌与此数码宝贝链接，并可以将我方的1只数码宝贝转换为活跃状态？",
        ),
        LINK_PICK: PromptRef (
            "Choose 1 Digimon card with the [Appmon] trait from your hand or this Digimon's digivolution cards to link to this Digimon without paying the cost",
                "自分の手札かこのデジモンの進化元から、このデジモンにコストを支払わずにリンクさせる特徴「アプモン」を持つデジモンカード1枚を選ぶ",
                "從我方手牌中或此數碼寶貝的進化元中選擇要不需耗費消耗值與此數碼寶貝連線的1張擁有「APP獸」特徵的數碼寶貝卡",
                "从我方手牌中或此数码宝贝的进化源中选择要不支付费用与此数码宝贝链接的1张拥有“应用兽”特征的数码宝贝卡牌",
        ),
        UNSUSPEND_PICK: PromptRef (
            "Choose 1 of your Digimon to unsuspend",
                "アクティブにする自分のデジモンを1体選ぶ",
                "選擇要置為活動狀態的 1 隻我方數碼寶貝",
                "选择要转换为活跃状态的 1 只我方数码宝贝",
        ),
    }
    bt25_061("BT25-061") {
        COST_GATE: PromptRef (
            "Trash 1 [Appmon] trait card from your hand to ＜Draw 1＞ and gain 1 memory?",
                "自分の手札から特徴「アプモン」を持つカード1枚を破棄して、≪1ドロー≫、メモリー+1する？",
                "要廢除 1 張手牌中擁有「APP獸」特徵的卡片，《1抽》，記憶體+1嗎？",
                "要丢弃 1 张手牌中拥有“应用兽”特征的卡牌，《抽1张卡》，内存值+1吗？",
        ),
        TRASH_PICK: PromptRef (
            "Choose 1 [Appmon] trait card from your hand to trash",
                "破棄する、特徴「アプモン」を持つ手札のカードを1枚選ぶ",
                "選擇要廢除的 1 張擁有「APP獸」特徵的手牌卡片",
                "选择要丢弃的 1 张拥有“应用兽”特征的手牌卡牌",
        ),
        LOCK_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon that can't unsuspend until their turn ends",
                "相手のターン終了までアクティブにならない相手のデジモンを1体選ぶ",
                "選擇直到對方回合結束為止無法為活動狀態的 1 隻對方數碼寶貝",
                "选择直到对方的回合结束为止无法转换为活跃状态的 1 只对方数码宝贝",
        ),
    }
    bt25_062("BT25-062") {
        DIGI_GATE: PromptRef (
            "Digivolve this Digimon into a [Machine], [Cyborg] or [TS] trait Digimon card in your hand without paying the cost?",
                "このデジモンを手札の特徴「マシーン型」/「サイボーグ型」/「TS」を持つデジモンカードにコストを支払わず進化させる？",
                "使此數碼寶貝不需耗費消耗值進化成我方手牌中擁有「機械型」/「生化型」/「TS」特徵的數碼寶貝卡？",
                "不支付费用将此数码宝贝进化成我方手牌中拥有“机械型”/“改造型”/“TS”特征的数码宝贝卡牌？",
        ),
        DIGI_PICK: PromptRef (
            "Choose 1 [Machine], [Cyborg] or [TS] trait Digimon card from your hand to digivolve into",
                "進化する、特徴「マシーン型」/「サイボーグ型」/「TS」を持つ手札のデジモンカードを1枚選ぶ",
                "從我方手牌中，選擇要進化成的 1 張擁有「機械型」/「生化型」/「TS」特徵的數碼寶貝卡",
                "从我方手牌中，选择要进化成的 1 张拥有“机械型”/“改造型”/“TS”特征的数码宝贝卡牌",
        ),
    }
    bt25_063("BT25-063") {
        ADD_PICK: PromptRef (
            "Choose 1 card with [Chaosmon] in its name or the [D-Brigade] or [ACCEL] trait to add to your hand",
                "手札に加える、名称に「カオスモン」を含むか特徴「D-ブリガード」/「アクセル」を持つカードを1枚選ぶ",
                "從翻開的卡片中選擇1張名稱包含「混沌獸」或擁有「D-旅團」/「加速器」特徵的卡片加入手牌",
                "从翻开的卡牌中选择1张名称中包含“混沌兽”或拥有“D-旅团”/“ACCEL”特征的卡牌加入手牌",
        ),
        REST_MODE: PromptRef (
            "Return the rest to the top or the bottom of the deck",
                "残りをデッキの上か下に戻す",
                "將其餘卡片只放回卡組上面或下面",
                "将剩余的卡牌仅放回到卡组最上方或最下方",
        ),
        MODE_TOP_DECK: PromptRef (
            "top of the deck", "デッキの上", "卡組上面", "卡组最上方",
        ),
        MODE_BOTTOM_DECK: PromptRef (
            "bottom of the deck", "デッキの下", "卡組下面", "卡组最下方",
        ),
    }
    bt25_064("BT25-064") {
        GROUP_OPTION_CARD: HeadingRef (
            "Option card", "オプションカード", "行動卡", "选项卡牌",
        ),
        GROUP_TS: HeadingRef (
            "[TS] trait card",
                "特徴「TS」を持つカード",
                "擁有「TS」特徵的卡片",
                "拥有“TS”特征的卡牌",
        ),
        OPTION_PICK: PromptRef (
            "Choose 1 Option card among the revealed cards to add to your hand",
                "オープンしたカードからオプションカード1枚を選んで手札に加える",
                "從翻開的卡片中選擇 1 張行動卡加入手牌",
                "从翻开的卡牌中选择 1 张选项卡牌加入手牌",
        ),
        TS_PICK: PromptRef (
            "Choose 1 [TS] trait card among the revealed cards to add to your hand",
                "オープンしたカードから特徴「TS」を持つカード1枚を選んで手札に加える",
                "從翻開的卡片中選擇 1 張擁有「TS」特徵的卡片加入手牌",
                "从翻开的卡牌中选择 1 张拥有“TS”特征的卡牌加入手牌",
        ),
    }
    bt25_066("BT25-066") {
        PREVENT_GATE: PromptRef (
            "Trash 1 of this Digimon's link cards to prevent it from leaving the battle area?",
                "このデジモンのリンクカードを1枚破棄して、バトルエリアを離れないようにする？",
                "廢除1張此數碼寶貝的連線卡片，使其不會離開戰鬥區？",
                "丢弃此数码宝贝的1张链接卡牌，并使其不会离开战斗区？",
        ),
    }
    bt25_067("BT25-067") {
        DIGIVOLVE_GATE: PromptRef (
            "Digivolve this Digimon into a [D-Brigade] or [ACCEL] trait Digimon card in your hand with the cost reduced by 2?",
                "このデジモンを手札の特徴「D-ブリガード」/「アクセル」を持つデジモンカードに支払うコスト-2で進化する？",
                "此數碼寶貝要以減少2的進化消耗值 進化成手牌中擁有「D-旅團」/「加速器」特徵的數碼寶貝卡嗎？",
                "此数码宝贝要以减少2的进化费用 进化成手牌中拥有“D-旅团”/“ACCEL”特征的数码宝贝卡牌吗？",
        ),
        DIGIVOLVE_PICK: PromptRef (
            "Choose the [D-Brigade] or [ACCEL] trait Digimon card in your hand to digivolve into",
                "進化先となる、手札の特徴「D-ブリガード」/「アクセル」を持つデジモンカードを選ぶ",
                "選擇要進化成的、手牌中擁有「D-旅團」/「加速器」特徵的數碼寶貝卡",
                "选择要进化成的、手牌中拥有“D-旅团”/“ACCEL”特征的数码宝贝卡牌",
        ),
    }
    bt25_068("BT25-068") {
        DEDIGIVOLVE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to ＜De-Digivolve 1＞",
                "≪退化1≫させる相手のデジモンを1体選ぶ",
                "選擇要《退化1》的對方數碼寶貝 1 隻",
                "选择要《退化1》的对方数码宝贝 1 只",
        ),
    }
    bt25_069("BT25-069") {
        LINK_GATE: PromptRef (
            "Link 1 [TS] trait card from your trash to 1 of your Digimon without paying the cost?",
                "自分のトラッシュから、特徴「TS」を持つカード1枚を自分のデジモン1体にコストを支払わずリンクする？",
                "從我方廢卡區中將1張擁有「TS」特徵的卡片不需耗費消耗值與我方1隻數碼寶貝連線？",
                "从我方的废弃区中不支付费用将1张拥有“TS”特征的卡牌与我方1只数码宝贝链接？",
        ),
        LINK_CARD_PICK: PromptRef (
            "Choose the [TS] trait card in your trash to link",
                "自分のトラッシュから、リンクする特徴「TS」を持つカード1枚を選ぶ",
                "從我方廢卡區中選擇要連線的1張擁有「TS」特徵的卡片",
                "从我方的废弃区中选择要链接的1张拥有“TS”特征的卡牌",
        ),
        LINK_HOST_PICK: PromptRef (
            "Choose which of your Digimon to link it to",
                "リンク先の自分のデジモンを1体選ぶ",
                "選擇要連線到的 1 隻我方數碼寶貝",
                "选择要链接到的 1 只我方数码宝贝",
        ),
    }
    bt25_070("BT25-070") {
        MAIN_LINK_PICK: PromptRef (
            "Choose the [Social], [Tool] or [Game] trait Digimon card to link to this Digimon (cost reduced by 1)",
                "このデジモンにリンクする、特徴「ソーシャル」/「ツール」/「ゲーム」を持つデジモンカードを選ぶ（支払うコスト-1）",
                "選擇要連線至此數碼寶貝的、擁有「社交」/「工具」/「遊戲」特徵的數碼寶貝卡（連線消耗值減少1）",
                "选择要链接至此数码宝贝的、拥有“社交”/“工具”/“游戏”特征的数码宝贝卡牌（链接费用减少1）",
        ),
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with a play cost of 4 or less to delete",
                "消滅させる、登場コスト4以下の相手のデジモンを1体選ぶ",
                "選擇要消滅的、登場消耗值4以下的對方數碼寶貝 1 隻",
                "选择要消灭的、登场费用不高于4的对方数码宝贝 1 只",
        ),
        RESTRICT_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon or Tamers that can't unsuspend until their turn ends",
                "相手のターン終了までアクティブにならない相手のデジモン/テイマーを1体選ぶ",
                "選擇直到對方回合結束為止無法為活動狀態的對方數碼寶貝或馴獸師 1 隻",
                "选择直到对方的回合结束为止无法转换为活跃状态的对方数码宝贝/驯兽师 1 只",
        ),
    }
    bt25_071("BT25-071") {
        NO_ATTACK_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon or Tamers — it can't attack until their turn ends",
                "相手のターン終了までアタックできなくなる、相手のデジモン/テイマーを1体選ぶ",
                "選擇對方 1 隻數碼寶貝或馴獸師，在對方回合結束前無法攻擊",
                "选择对方 1 只数码宝贝或驯兽师，直到对方的回合结束为止无法进行攻击",
        ),
        PLAY_GATE: PromptRef (
            "Play 1 revealed play cost 4 or lower [TS] trait Digimon card without paying the cost?",
                "オープンしたカードから、特徴「TS」を持つ登場コスト4以下のデジモンカード1枚をコストを支払わず登場させる？",
                "從翻開的卡片中，不需耗費消耗值登場 1 張擁有「TS」特徵且登場消耗值 4 以下的數碼寶貝卡？",
                "从翻开的卡牌中，不支付费用登场 1 张拥有“TS”特征且登场费用不高于 4 的数码宝贝卡牌？",
        ),
    }
    bt25_072("BT25-072") {
        LINK_GATE: PromptRef (
            "If it's your turn, link 1 Digimon card with the [Social], [Tool] or [Game] trait from your trash or this Digimon's digivolution cards to this Digimon with the cost reduced by 2?",
                "自分のターンなら、自分のトラッシュかこのデジモンの進化元から特徴「ソーシャル」/「ツール」/「ゲーム」を持つデジモンカード1枚をこのデジモンに支払うコスト-2でリンクする？",
                "若是我方回合，從我方廢卡區中或此數碼寶貝的進化元中，將1張擁有「社交」/「工具」/「遊戲」特徵的數碼寶貝卡耗費消耗值-2與此數碼寶貝連線？",
                "若在我方的回合中，从我方废弃区中或此数码宝贝的进化源中，将1张拥有“社交”/“工具”/“游戏”特征的数码宝贝卡牌以需支付的费用-2与此数码宝贝链接？",
        ),
        LINK_PICK: PromptRef (
            "Choose the [Social]/[Tool]/[Game] trait Digimon card to link (from your trash or this Digimon's digivolution cards)",
                "リンクする特徴「ソーシャル」/「ツール」/「ゲーム」を持つデジモンカード1枚を、自分のトラッシュかこのデジモンの進化元から選ぶ",
                "從我方廢卡區中或此數碼寶貝的進化元中選擇要連線的1張擁有「社交」/「工具」/「遊戲」特徵的數碼寶貝卡",
                "从我方废弃区中或此数码宝贝的进化源中选择要链接的1张拥有“社交”/“工具”/“游戏”特征的数码宝贝卡牌",
        ),
        NO_DIGIVOLVE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon or Tamers — it can't digivolve until their turn ends",
                "相手のターン終了まで進化できなくなる、相手のデジモン/テイマーを1体選ぶ",
                "選擇對方1隻數碼寶貝/馴獸師，在對方回合結束前使其無法進化",
                "选择对方的1只数码宝贝/驯兽师，直到对方的回合结束为止使其无法进化",
        ),
        NO_UNSUSPEND_PICK: PromptRef (
            "Choose 2 of your opponent's Digimon or Tamers — they can't unsuspend until their turn ends",
                "相手のターン終了までアクティブにならなくする相手のデジモン/テイマー2体を選ぶ",
                "選擇對方2隻數碼寶貝/馴獸師，在對方回合結束前使其無法為活動狀態",
                "选择对方的2只数码宝贝/驯兽师，直到对方的回合结束为止使其无法转换为活跃状态",
        ),
    }
    bt25_073("BT25-073") {
        TRASH_GATE: PromptRef (
            "Trash 1 of your Digimon's link cards, to optionally play or use 1 [TS] trait card with a play or use cost of 5 or less from your hand without paying the cost?",
                "自分のデジモンのリンクカード1枚を破棄して、手札から特徴「TS」を持つ登場/使用コスト5以下のカード1枚をコストを支払わず登場/使用できる？",
                "廢除我方數碼寶貝的 1 張連線卡片，可從我方手牌不需耗費消耗值登場／使用 1 張擁有「TS」特徵且登場／使用消耗值5以下的卡片？",
                "丢弃我方数码宝贝的 1 张链接卡牌，可以从我方手牌不支付费用登场／使用 1 张拥有“TS”特征且登场／使用费用不高于5的卡牌？",
        ),
        TRASH_HOST_PICK: PromptRef (
            "Choose which of your Digimon trashes 1 link card",
                "リンクカードを1枚破棄する自分のデジモンを1体選ぶ",
                "選擇要廢除 1 張連線卡片的我方數碼寶貝",
                "选择要丢弃 1 张链接卡牌的我方数码宝贝",
        ),
        PLAY_PICK: PromptRef (
            "Choose the [TS] trait card to play or use without paying the cost",
                "コストを支払わず登場/使用する、特徴「TS」を持つカードを1枚選ぶ",
                "選擇要不需耗費消耗值登場／使用的擁有「TS」特徵的卡片",
                "选择要不支付费用登场／使用的拥有“TS”特征的卡牌",
        ),
        PREVENT_GATE: PromptRef (
            "Trash 1 of this Digimon's link cards to prevent it from leaving the battle area?",
                "このデジモンのリンクカードを1枚破棄して、バトルエリアを離れないようにする？",
                "廢除此數碼寶貝 1 張連線卡片，以防止其離開戰鬥區？",
                "丢弃此数码宝贝 1 张链接卡牌，以防止其离开战斗区？",
        ),
    }
    bt25_074("BT25-074") {
        PLAY_GATE: PromptRef (
            "Play 1 revealed play cost 12 or lower [D-Brigade]/[ACCEL] trait Digimon card with the cost reduced by 5?",
                "オープンしたカードから、特徴「D-ブリガード」/「アクセル」を持つ登場コスト12以下のデジモンカード1枚を支払うコスト-5で登場させる？",
                "從翻開的卡片中，耗費消耗值-5登場 1 張擁有「D-旅團」/「加速器」特徵且登場消耗值 12 以下的數碼寶貝卡？",
                "从翻开的卡牌中，以需支付的费用-5登场 1 张拥有“D-旅团”/“ACCEL”特征且登场费用不高于 12 的数码宝贝卡牌？",
        ),
        NO_DIGIVOLVE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon — it can't digivolve until their turn ends",
                "相手のターン終了まで進化できなくなる、相手のデジモンを1体選ぶ",
                "選擇對方 1 隻數碼寶貝，在對方回合結束前無法進化",
                "选择对方 1 只数码宝贝，直到对方的回合结束为止无法进化",
        ),
    }
    bt25_075("BT25-075") {
        LINK_PICK: PromptRef (
            "Choose up to 2 cards from your hand or trash to link to your Digimon without paying the cost",
                "自分のデジモンにコストを支払わずリンクする、手札/トラッシュのカードを2枚まで選ぶ",
                "選擇至多 2 張我方手牌／廢卡區的卡片，不需耗費消耗值與我方數碼寶貝連線",
                "选择最多 2 张我方手牌／废弃区的卡牌，不支付费用与我方数码宝贝链接",
        ),
        HOST_PICK: PromptRef (
            "Choose which of your Digimon to link the chosen card to",
                "選んだカードをリンクする自分のデジモンを1体選ぶ",
                "選擇要將所選卡片連線到的我方數碼寶貝",
                "选择要将所选卡牌链接到的我方数码宝贝",
        ),
        ATTACK_GATE: PromptRef (
            "Attack with 1 of your Digimon that got linked?",
                "リンクした自分のデジモン1体でアタックする？",
                "以本次連線的我方數碼寶貝中的 1 隻進行攻擊？",
                "用此次进行链接的我方数码宝贝中的 1 只进行攻击？",
        ),
        ATTACK_PICK: PromptRef [legacy_field_order] (
            "Choose which linked Digimon will attack.",
                "アタックする、リンクしたデジモンを選ぶ。",
                "選擇本次連線後要進行攻擊的我方數碼寶貝。",
                "选择此次进行链接后要进行攻击的我方数码宝贝。",
        ),
    }
    bt25_076("BT25-076") {
        ALT_COST_GATE: PromptRef (
            "Delete 1 of your play cost 11 or lower Digimon with [Negamon] in its digivolution cards and [Negamon] in its text, to reduce this card's cost by the deleted Digimon's play cost?",
                "進化元に「ネガーモン」を持つ「ネガーモン」の記述がある登場コスト11以下の自分のデジモン1体を消滅させて、消滅させたデジモンの登場コスト分このカードの支払うコストをマイナスする？",
                "消滅 1 隻進化元中有「負面獸」且有記載「負面獸」、登場消耗值11以下的我方數碼寶貝，耗費的登場消耗值減少消滅的數碼寶貝的登場消耗值？",
                "消灭 1 只进化源中持有“负面兽”且记述有“负面兽”、登场费用不高于11的我方数码宝贝，需支付的登场费用减少消灭的数码宝贝的登场费用？",
        ),
        ALT_COST_PICK: PromptRef (
            "Choose the Digimon to delete — this card's cost is reduced by its play cost",
                "消滅させる自分のデジモンを1体選ぶ——その登場コスト分、支払うコストをマイナスする",
                "選擇要消滅的我方數碼寶貝，這張卡片耗費的登場消耗值減少消滅的數碼寶貝的登場消耗值",
                "选择要消灭的我方数码宝贝，此卡牌需支付的登场费用减少消灭的数码宝贝的登场费用",
        ),
        DELETE_LOWEST_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with the lowest play cost to delete",
                "消滅させる、最も登場コストの低い相手のデジモンを1体選ぶ",
                "選擇要消滅的登場消耗值最低的對方數碼寶貝",
                "选择要消灭的登场费用最低的对方数码宝贝",
        ),
    }
    bt25_077("BT25-077") {
        PLAY_GATE: PromptRef (
            "Play 1 [TS] trait Digimon card with 6000 DP or less from your hand without paying the cost?",
                "自分の手札から、特徴「TS」を持つDP6000以下のデジモンカード1枚をコストを支払わず登場させる？",
                "從我方手牌中，不需耗費消耗值登場 1 張擁有「TS」特徵且 DP值6000 以下的數碼寶貝卡？",
                "从我方手牌中，不支付费用登场 1 张拥有“TS”特征且 DP不高于6000 的数码宝贝卡牌？",
        ),
        PLAY_PICK: PromptRef (
            "Choose the 6000 DP or lower [TS] trait Digimon card in your hand to play for free",
                "コストを支払わず登場させる、DP6000以下の特徴「TS」を持つ手札のデジモンカードを1枚選ぶ",
                "從我方手牌中，選擇要不需耗費消耗值登場的 1 張擁有「TS」特徵且 DP值6000 以下的數碼寶貝卡",
                "从我方手牌中，选择要不支付费用登场的 1 张拥有“TS”特征且 DP不高于6000 的数码宝贝卡牌",
        ),
        SUSPEND_PICK: PromptRef (
            "Choose 1 Digimon to suspend (yours or your opponent's)",
                "レストさせるデジモン1体を選ぶ（自分または相手）",
                "選擇要使其休息的 1 隻數碼寶貝（我方或對方的）",
                "选择要转换为休息状态的 1 只数码宝贝（我方或对方的）",
        ),
        DELETE_LOWEST_PICK: PromptRef (
            "Choose 1 of your opponent's lowest DP Digimon to delete",
                "消滅させる、最もDPの低い相手のデジモンを1体選ぶ",
                "選擇要消滅的對方 1 隻 DP值最低的數碼寶貝",
                "选择要消灭的对方 1 只 DP最低的数码宝贝",
        ),
    }
    bt25_078("BT25-078") {
        MODE_PROMPT: PromptRef (
            "Choose: add a card with [Three Musketeers] in its text to your hand, or place a [Three Musketeers] trait card as this Digimon's bottom digivolution card",
                "「三銃士」の記述があるカード1枚を手札に加えるか、特徴「三銃士」を持つカード1枚をこのデジモンの進化元の下に置くかを選ぶ",
                "選擇：將 1 張有記載「三槍手」的卡片加入手牌，或將 1 張具有「三槍手」特徵的卡片放置為此數碼寶貝最下面的進化元卡",
                "选择：将 1 张记述有“三枪手”的卡牌加入手牌，或将 1 张具有“三枪手”特征的卡牌放置为此数码宝贝最下方的进化源卡",
        ),
        MODE_ADD_TO_HAND: PromptRef (
            "Add a card with [Three Musketeers] in its text to your hand",
                "「三銃士」の記述があるカード1枚を手札に加える",
                "將有記載「三槍手」的卡片加入手牌",
                "将记述有“三枪手”的卡牌加入手牌",
        ),
        MODE_PLACE_UNDER: PromptRef (
            "Place a [Three Musketeers] trait card as this Digimon's bottom digivolution card",
                "特徴「三銃士」を持つカード1枚をこのデジモンの進化元の下に置く",
                "將「三槍手」特徵卡片放置為此數碼寶貝最下面的進化元卡",
                "将“三枪手”特征卡牌放置为此数码宝贝最下方的进化源卡",
        ),
        ADD_PICK: PromptRef (
            "Choose 1 revealed card with [Three Musketeers] in its text to add to your hand",
                "手札に加える「三銃士」の記述があるカードを1枚選ぶ",
                "選擇要加入手牌的 1 張有記載「三槍手」的卡片",
                "选择要加入手牌的 1 张记述有“三枪手”的卡牌",
        ),
        PLACE_PICK: PromptRef (
            "Choose 1 revealed [Three Musketeers] trait card to place as this Digimon's bottom digivolution card",
                "このデジモンの進化元の下に置く、特徴「三銃士」を持つカードを1枚選ぶ",
                "選擇要放置為此數碼寶貝最下面進化元卡的 1 張「三槍手」特徵卡片",
                "选择要放置为此数码宝贝最下方进化源卡的 1 张“三枪手”特征卡牌",
        ),
    }
    bt25_080("BT25-080") {
        COST_GATE: PromptRef (
            "Trash 1 card in your hand? (you may return 1 [Titan] trait card from your trash to your hand; if this Digimon was played by an effect, then delete 1 of your opponent's level 5 or lower Digimon)",
                "自分の手札1枚を破棄する？（トラッシュから特徴「タイタン族」を持つカード1枚を手札に戻せる。効果で登場していたなら、さらにLv.5以下の相手のデジモン1体を消滅させる）",
                "廢除我方手牌 1 張？（可將我方廢卡區中 1 張擁有「泰坦族」特徵的卡片放回手牌；若此數碼寶貝因效果登場，接著消滅對方 1 隻 Lv.5 以下的數碼寶貝）",
                "丢弃我方 1 张手牌？（可将我方废弃区中 1 张拥有“泰坦族”特征的卡牌放回到手牌中；若此数码宝贝通过效果登场，接着消灭对方 1 只等级不高于Lv.5的数码宝贝）",
        ),
        TRASH_PICK: PromptRef (
            "Choose 1 card in your hand to trash",
                "破棄する自分の手札1枚を選ぶ",
                "選擇要廢除的我方 1 張手牌",
                "选择要丢弃的我方 1 张手牌",
        ),
        RETURN_PICK: PromptRef (
            "Choose 1 [Titan] trait card in your trash to return to your hand (a Digi-Egg card goes to the bottom of your digi-egg deck instead)",
                "手札に戻すトラッシュの特徴「タイタン族」を持つカードを1枚選ぶ（デジタマカードはデジタマデッキの下に戻る）",
                "選擇我方廢卡區中要放回手牌的 1 張擁有「泰坦族」特徵的卡片（數碼蛋卡改為返回數碼蛋卡組下面）",
                "选择我方废弃区中要放回到手牌中的 1 张拥有“泰坦族”特征的卡牌（数码蛋卡牌改为返回数码蛋卡组最下方）",
        ),
        RIDER_DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's level 5 or lower Digimon to delete",
                "消滅させるLv.5以下の相手のデジモンを1体選ぶ",
                "選擇要消滅的對方 1 隻 Lv.5 以下的數碼寶貝",
                "选择要消灭的对方 1 只等级不高于Lv.5的数码宝贝",
        ),
        INH_DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's level 4 or lower Digimon to delete",
                "消滅させるLv.4以下の相手のデジモンを1体選ぶ",
                "選擇要消滅的對方 1 隻 Lv.4 以下的數碼寶貝",
                "选择要消灭的对方 1 只等级不高于Lv.4的数码宝贝",
        ),
    }
    bt25_081("BT25-081") {
        SUSPEND_PICK: PromptRef (
            "Choose 1 non-purple Tamer to suspend (either player's)",
                "レストさせる紫以外のテイマーを1体選ぶ（お互いのテイマーが対象）",
                "選擇要使其休息的 1 隻非紫色馴獸師（雙方皆可選）",
                "选择要转换为休息状态的 1 只非紫色驯兽师（双方皆可选）",
        ),
    }
    bt25_082("BT25-082") {
        PLAY_GATE: PromptRef (
            "Play 1 Tamer card with [Three Musketeers] in its text from your hand without paying the cost?",
                "自分の手札から、「三銃士」の記述があるテイマーカード1枚をコストを支払わず登場させる？",
                "不需耗費消耗值，從手牌登場 1 張有記載「三槍手」的馴獸師卡？",
                "不支付费用，从手牌登场 1 张记述有“三枪手”的驯兽师卡牌？",
        ),
        PLACE_GATE: PromptRef (
            "Place 1 [Three Musketeers] trait card from your hand or trash as this Digimon's bottom digivolution card to ＜Draw 1＞?",
                "自分の手札/トラッシュから、特徴「三銃士」を持つカード1枚をこのデジモンの進化元の下に置いて≪1ドロー≫する？",
                "從手牌／廢卡區放置 1 張擁有「三槍手」特徵的卡片為此數碼寶貝最下面的進化元卡，以《1抽》？",
                "从手牌／废弃区放置 1 张拥有“三枪手”特征的卡牌为此数码宝贝最下方的进化源卡，以《抽1张卡》？",
        ),
        PLACE_PICK: PromptRef (
            "Choose the [Three Musketeers] trait card to place as this Digimon's bottom digivolution card",
                "このデジモンの進化元の下に置く、特徴「三銃士」を持つカードを1枚選ぶ",
                "選擇要放置為此數碼寶貝最下面進化元卡的擁有「三槍手」特徵的卡片",
                "选择要放置为此数码宝贝最下方进化源卡的拥有“三枪手”特征的卡牌",
        ),
    }
    bt25_083("BT25-083") {
        PLACE_GATE: PromptRef (
            "Place 1 [Three Musketeers] trait card from your hand or trash as any of your Digimon's bottom digivolution card to ＜Draw 1＞?",
                "自分の手札/トラッシュから、特徴「三銃士」を持つカード1枚を自分のデジモンの進化元の下に置いて≪1ドロー≫する？",
                "從我方手牌/廢卡區中，將 1 張擁有「三槍手」特徵的卡片放置在我方數碼寶貝的進化元下面，《1抽》？",
                "从我方手牌/废弃区中，将 1 张拥有“三枪手”特征的卡牌置于我方数码宝贝的进化源最下方，并《抽1张卡》？",
        ),
        HOST_PICK: PromptRef (
            "Choose which of your Digimon receives the card as its bottom digivolution card",
                "進化元の下にカードを置く自分のデジモンを1体選ぶ",
                "選擇我方 1 隻數碼寶貝，將卡片放置在其進化元下面",
                "选择我方 1 只数码宝贝，将卡牌置于其进化源最下方",
        ),
        PLACE_PICK: PromptRef (
            "Choose the [Three Musketeers] trait card to place (from your hand or trash)",
                "置く特徴「三銃士」を持つカードを1枚選ぶ（手札/トラッシュ）",
                "從我方手牌/廢卡區中，選擇要放置的 1 張擁有「三槍手」特徵的卡片",
                "从我方手牌/废弃区中，选择要放置的 1 张拥有“三枪手”特征的卡牌",
        ),
        COST_GATE: PromptRef (
            "Trash 1 Option card from any of your Digimon's digivolution cards to use 1 [Three Musketeers] trait Option card from your trash with the cost reduced by 3?",
                "自分のデジモンの進化元からオプションカード1枚を破棄して、トラッシュの特徴「三銃士」を持つオプションカード1枚を支払うコスト-3で使用する？",
                "從我方數碼寶貝的進化元中，廢除 1 張行動卡，可以從我方廢卡區中耗費消耗值-3使用 1 張擁有「三槍手」特徵的行動卡？",
                "从我方数码宝贝的进化源中，丢弃 1 张选项卡牌，可以从我方废弃区中以需支付的费用-3使用 1 张拥有“三枪手”特征的选项卡牌？",
        ),
        COST_PICK: PromptRef (
            "Choose the Option card to trash from your Digimon's digivolution cards",
                "破棄する自分のデジモンの進化元のオプションカードを1枚選ぶ",
                "從我方數碼寶貝的進化元中，選擇要廢除的 1 張行動卡",
                "从我方数码宝贝的进化源中，选择要丢弃的 1 张选项卡牌",
        ),
        USE_PICK: PromptRef (
            "Choose the [Three Musketeers] trait Option card in your trash to use with the cost reduced by 3",
                "支払うコスト-3で使用する、トラッシュの特徴「三銃士」を持つオプションカードを1枚選ぶ",
                "從我方廢卡區中，選擇要耗費消耗值-3使用的 1 張擁有「三槍手」特徵的行動卡",
                "从我方废弃区中，选择要以需支付的费用-3使用的 1 张拥有“三枪手”特征的选项卡牌",
        ),
        REVIVE_GATE: PromptRef (
            "Play 1 level 4 or lower Digimon card with [Three Musketeers] in its text from your trash without paying the cost?",
                "自分のトラッシュから、「三銃士」の記述があるLv.4以下のデジモンカード1枚をコストを支払わず登場させる？",
                "從我方廢卡區中，不需耗費消耗值登場 1 張有記載「三槍手」Lv.4 以下的數碼寶貝卡？",
                "从我方废弃区中，不支付费用登场 1 张记述有“三枪手”且等级不高于Lv.4的数码宝贝卡牌？",
        ),
    }
    bt25_084("BT25-084") {
        COST_GATE: PromptRef (
            "Trash 1 card in your hand to delete all of your opponent's highest DP Digimon? (if this Digimon was played or digivolved by an effect, also trash their top security card)",
                "自分の手札1枚を破棄して、最もDPの高い相手のデジモン全てを消滅させる？（効果で登場/進化していたなら、さらに相手のセキュリティを上から1枚破棄する）",
                "要廢除 1 張我方手牌，消滅全數 DP值最高的對方數碼寶貝嗎？（若此數碼寶貝是以效果登場／進化的，接著從對方安全區最上面廢除 1 張卡片）",
                "要丢弃 1 张我方的手牌，消灭所有 DP 最高的对方数码宝贝吗？（若此数码宝贝是通过效果登场／进化的，接着丢弃对方安防区最上方的 1 张卡牌）",
        ),
        TRASH_PICK: PromptRef (
            "Choose 1 card in your hand to trash",
                "破棄する手札を1枚選ぶ",
                "選擇要廢除的 1 張手牌",
                "选择要丢弃的 1 张手牌",
        ),
        STAY_GATE: PromptRef (
            "Trash 2 cards in your hand so this Digimon doesn't leave the battle area?",
                "自分の手札2枚を破棄して、このデジモンをバトルエリアから離れさせない？",
                "要廢除 2 張手牌，使此數碼寶貝不離開戰鬥區嗎？",
                "要丢弃 2 张手牌，使此数码宝贝不离开战斗区吗？",
        ),
        STAY_PICK: PromptRef (
            "Choose 2 cards in your hand to trash",
                "破棄する手札を2枚選ぶ",
                "選擇要廢除的 2 張手牌",
                "选择要丢弃的 2 张手牌",
        ),
        LOW_DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's lowest DP Digimon to delete",
                "消滅させる、最もDPの低い相手のデジモンを1体選ぶ",
                "選擇要消滅的 DP值最低的對方數碼寶貝 1 隻",
                "选择要消灭的 DP 最低的对方数码宝贝 1 只",
        ),
    }
    bt25_085("BT25-085") {
        USE_GATE: PromptRef (
            "Use 1 [Three Musketeers] or [TS] trait Option card from your hand or this Digimon's digivolution cards without paying the cost?",
                "自分の手札かこのデジモンの進化元から、特徴「三銃士」/「TS」を持つオプションカード1枚をコストを支払わず使用する？",
                "不需耗費消耗值，從手牌或此數碼寶貝的進化元使用 1 張擁有「三槍手」/「TS」特徵的行動卡？",
                "不支付费用，从手牌或此数码宝贝的进化源使用 1 张拥有“三枪手”/“TS”特征的选项卡牌？",
        ),
        USE_PICK: PromptRef (
            "Choose the Option card with the [Three Musketeers] or [TS] trait to use without paying the cost",
                "コストを支払わず使用する特徴「三銃士」/「TS」を持つオプションカードを選ぶ",
                "選擇要不需耗費消耗值使用的擁有「三槍手」或「TS」特徵的行動卡",
                "选择要不支付费用使用的拥有“三枪手”或“TS”特征的选项卡牌",
        ),
        UNSUSPEND_GATE: PromptRef (
            "Trash 1 Option card from any of your Digimon's digivolution cards or link cards to unsuspend this Digimon?",
                "自分のデジモンの進化元かリンクカードから、オプションカード1枚を破棄して、このデジモンをアクティブにする？",
                "從我方數碼寶貝的進化元或連線卡片廢除 1 張行動卡，使此數碼寶貝置為活動狀態？",
                "从我方数码宝贝的进化源或链接卡牌丢弃 1 张选项卡牌，使此数码宝贝转换为活跃状态？",
        ),
        UNSUSPEND_COST_PICK: PromptRef (
            "Choose the Option card to trash (from your Digimon's digivolution cards or link cards)",
                "破棄するオプションカードを選ぶ（自分のデジモンの進化元かリンクカードから）",
                "選擇要廢除的行動卡（我方數碼寶貝的進化元或連線卡片）",
                "选择要丢弃的选项卡牌（我方数码宝贝的进化源或链接卡牌）",
        ),
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's highest level Digimon to delete",
                "消滅させる、最もLv.の高い相手のデジモンを1体選ぶ",
                "選擇要消滅的 1 隻Lv.最高的對方數碼寶貝",
                "选择要消灭的 1 只Lv.数值最高的对方数码宝贝",
        ),
        PLACE_PICK: PromptRef (
            "Choose the [Three Musketeers] trait card to place as a bottom digivolution card",
                "進化元の下に置く特徴「三銃士」を持つカードを選ぶ",
                "選擇要放置為進化元最下面的擁有「三槍手」特徵的卡片",
                "选择要置于进化源最下方的拥有“三枪手”特征的卡牌",
        ),
        PLACE_HOST_PICK: PromptRef (
            "Choose which of your Digimon to place it under",
                "そのカードを下に置く自分のデジモンを1体選ぶ",
                "選擇要將該卡片放置在其進化元最下面的 1 隻我方數碼寶貝",
                "选择要将该卡牌置于其进化源最下方的 1 只我方数码宝贝",
        ),
    }
    bt25_086("BT25-086") {
        SUSPEND_GATE: PromptRef (
            "Suspend [Dan Yuki] to give 1 of your [TS] trait Digimon +1000 DP per opponent memory for the turn (it may then attack)?",
                "「結城ダン」をレストさせて、ターン終了まで、特徴「TS」を持つ自分のデジモン1体を相手側のメモリー1ごとにDP+1000する（その後アタックできる）？",
                "使「結城丹」休息，在回合結束前，對方的記憶體每有 1，我方 1 隻擁有「TS」特徵的數碼寶貝 DP值+1000（之後可以使用該數碼寶貝進行攻擊）？",
                "将“结城丹”转换为休息状态，直到回合结束为止，对方的内存值每有 1 点，使我方 1 只拥有“TS”特征的数码宝贝 DP+1000（之后可进行攻击）？",
        ),
        DP_TARGET: PromptRef (
            "Choose 1 of your [TS] trait Digimon to get the DP boost (it may then attack)",
                "DPを上げる特徴「TS」を持つ自分のデジモンを1体選ぶ（その後アタックできる）",
                "選擇我方 1 隻擁有「TS」特徵的數碼寶貝提升 DP值（之後可以使用該數碼寶貝進行攻擊）",
                "选择要提升 DP 的 1 只拥有“TS”特征的我方数码宝贝（之后可进行攻击）",
        ),
    }
    bt25_087("BT25-087") {
        STORE_GATE: PromptRef (
            "Suspend [Thomas H. Norstein] so you may place the top 2 cards of your deck face down under it?",
                "「トーマ・H・ノルシュタイン」をレストさせる？（その後、自分のデッキの上から2枚をその下に裏向きで置ける）",
                "使「托馬・H・諾史丁」休息，之後可以從我方卡組最上面將 2 張卡片背面朝上放置在其下面？",
                "将“托马・H・诺尔修坦”转换为休息状态，此后可以将我方卡组最上方的 2 张卡牌正面朝下置于其下方？",
        ),
        PLACE_GATE: PromptRef (
            "Place the top 2 cards of your deck face down under [Thomas H. Norstein]?",
                "デッキの上から2枚を「トーマ・H・ノルシュタイン」の下に裏向きで置く？",
                "從我方卡組最上面將 2 張卡片背面朝上放置在「托馬・H・諾史丁」下面？",
                "将我方卡组最上方的 2 张卡牌正面朝下置于“托马・H・诺尔修坦”下方？",
        ),
        DIGIVOLVE_COST_GATE: PromptRef (
            "Trash the bottom face-down card from under one of your Tamers to reduce the cost of this digivolution into a [DATA SQUAD] trait Digimon card by 1?",
                "自分のテイマーの下にある裏向きのカードを下から1枚破棄して、特徴「セイバーズ」を持つデジモンカードへの進化コストを-1する？",
                "從最下面廢除 1 張我方馴獸師下面背面朝上的卡片，使此次進化成擁有「拯救隊」特徵的數碼寶貝卡的進化消耗值-1？",
                "丢弃我方驯兽师下方正面朝下的卡牌中最下方的 1 张，使此次进化成拥有“拯救队”特征的数码宝贝卡牌的进化费用-1？",
        ),
    }
    bt25_088("BT25-088") {
        STORE_GATE: PromptRef (
            "Suspend this [Kyo Sawashiro] to optionally place the top 2 cards of your deck face down under this Tamer?",
                "この「沢城キョウ」をレストさせ、自分のデッキの上から2枚をこのテイマーの下に裏向きで置くことができる？",
                "使此「澤城京」休息，可將我方卡組最上面的2張卡片背面朝上放置在此馴獸師下面？",
                "将此“泽城响”转换为休息状态，可以将我方卡组最上方的2张卡牌正面朝下置于此驯兽师下方？",
        ),
        PLACE_GATE: PromptRef (
            "Place the top 2 cards of your deck face down under this [Kyo Sawashiro]?",
                "自分のデッキの上から2枚をこの「沢城キョウ」の下に裏向きで置く？",
                "將我方卡組最上面的2張卡片背面朝上放置在此「澤城京」下面？",
                "将我方卡组最上方的2张卡牌正面朝下置于此“泽城响”下方？",
        ),
        PLAY_COST_GATE: PromptRef (
            "Trash the bottom face-down card from under one of your Tamers to reduce the play cost of this card with the [Glowing Dawn] trait by 1?",
                "自分のテイマーの下にある裏向きのカードを下から1枚破棄して、特徴「グローイングドーン」を持つこのカードの登場コストを-1する？",
                "廢除我方1隻馴獸師下面背面朝上的卡片中最下面的1張，使此擁有「灼熱黎明」特徵的卡片耗費的登場消耗值減少1？",
                "丢弃我方1张驯兽师下方正面朝下的卡牌中最下方的1张，使此拥有“光辉黎明”特征的卡牌需支付的登场费用减少1？",
        ),
    }
    bt25_089("BT25-089") {
        LINK_GATE: PromptRef (
            "Suspend this Tamer to link 1 [Appmon] trait Digimon card from your hand or your Digimon's digivolution cards to 1 of your Digimon (link cost reduced by 2)?",
                "このテイマーをレストさせて、自分の手札かデジモンの進化元から、特徴「アプモン」を持つデジモンカード1枚を自分のデジモン1体に支払うコスト-2でリンクする？",
                "使此馴獸師休息，可以從我方手牌中或我方數碼寶貝的進化元中，將 1 張擁有「APP獸」特徵的數碼寶貝卡耗費消耗值-2與我方 1 隻數碼寶貝連線？",
                "将此驯兽师转换为休息状态，可以从我方手牌中或我方数码宝贝的进化源中，将 1 张拥有“应用兽”特征的数码宝贝卡牌以需支付的费用-2与我方 1 只数码宝贝链接？",
        ),
        LINK_CARD_PICK: PromptRef (
            "Choose the [Appmon] trait Digimon card to link (cost reduced by 2)",
                "リンクする特徴「アプモン」を持つデジモンカードを選ぶ（支払うコスト-2）",
                "從我方手牌中或我方數碼寶貝的進化元中，選擇要連線的 1 張擁有「APP獸」特徵的數碼寶貝卡（耗費消耗值-2）",
                "从我方手牌中或我方数码宝贝的进化源中，选择要链接的 1 张拥有“应用兽”特征的数码宝贝卡牌（需支付的费用-2）",
        ),
        LINK_HOST_PICK: PromptRef (
            "Choose which of your Digimon to link it to",
                "リンク先の自分のデジモンを1体選ぶ",
                "選擇要連線到的 1 隻我方數碼寶貝",
                "选择要链接到的 1 只我方数码宝贝",
        ),
        FUSE_GATE: PromptRef (
            "Have 1 of your Digimon app fuse into a Digimon card in your hand?",
                "自分のデジモン1体を手札のデジモンカードにアプ合体させる？",
                "使我方 1 隻數碼寶貝APP合體成我方手牌中的數碼寶貝卡？",
                "将我方 1 只数码宝贝应用合体成我方手牌中的数码宝贝卡牌？",
        ),
        FUSE_PICK: PromptRef (
            "Choose the App Fusion Digimon card in your hand to fuse into",
                "手札から、アプ合体先となるデジモンカード1枚を選ぶ",
                "從我方手牌中，選擇要APP合體成的 1 張數碼寶貝卡",
                "从我方手牌中，选择要应用合体成的 1 张数码宝贝卡牌",
        ),
    }
    bt25_090("BT25-090") {
        STORE_GATE: PromptRef (
            "Suspend [Tomoro Tenma] so you may place the top 2 cards of your deck face down under it?",
                "「天馬トモロウ」をレストさせる？（その後、自分のデッキの上から2枚をその下に裏向きで置ける）",
                "使「天馬明日」休息，之後可以從我方卡組最上面將 2 張卡片背面朝上放置在其下面？",
                "将“天马友朗”转换为休息状态，此后可以将我方卡组最上方的 2 张卡牌正面朝下置于其下方？",
        ),
        PLACE_GATE: PromptRef (
            "Place the top 2 cards of your deck face down under [Tomoro Tenma]?",
                "デッキの上から2枚を「天馬トモロウ」の下に裏向きで置く？",
                "從我方卡組最上面將 2 張卡片背面朝上放置在「天馬明日」下面？",
                "将我方卡组最上方的 2 张卡牌正面朝下置于“天马友朗”下方？",
        ),
        USE_COST_GATE: PromptRef (
            "Trash the bottom face-down card from under one of your Tamers to reduce this [Glowing Dawn] trait Option card's use cost by 1?",
                "自分のテイマーの下にある裏向きのカードを下から1枚破棄して、特徴「グローイングドーン」を持つオプションカードの使用コストを-1する？",
                "從最下面廢除 1 張我方馴獸師下面背面朝上的卡片，使此擁有「灼熱黎明」特徵的行動卡的使用消耗值-1？",
                "丢弃我方驯兽师下方正面朝下的卡牌中最下方的 1 张，使此拥有“光辉黎明”特征的选项卡牌的使用费用-1？",
        ),
    }
    bt25_091("BT25-091") {
        RETURN_PICK: PromptRef (
            "Choose the [TS] trait Option card to return to your hand",
                "手札に戻す特徴「TS」を持つオプションカードを選ぶ",
                "選擇要放回手牌的擁有「TS」特徵的行動卡",
                "选择要放回到手牌的拥有“TS”特征的选项卡牌",
        ),
        SUSPEND_GATE: PromptRef (
            "Suspend this [Monica Simmons] so 1 of your opponent's Digimon can't attack until their turn ends?",
                "この「モニカ・シモンズ」をレストさせて、相手のターン終了まで、相手のデジモン1体をアタックできなくする？",
                "使此「摩妮卡．希蒙絲」休息，在對方回合結束前，使 1 隻對方數碼寶貝無法攻擊？",
                "将此“摩妮卡·希蒙丝”转换为休息状态，直到对方的回合结束为止，使 1 只对方数码宝贝无法攻击？",
        ),
        RESTRICT_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon that can't attack until their turn ends",
                "相手のターン終了まで、アタックできなくする相手のデジモンを1体選ぶ",
                "選擇在對方回合結束前無法攻擊的 1 隻對方數碼寶貝",
                "选择直到对方的回合结束为止无法攻击的 1 只对方数码宝贝",
        ),
    }
