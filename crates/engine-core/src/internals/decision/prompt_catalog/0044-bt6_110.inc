    bt6_110("BT6-110") {
        PLAY_PICK: PromptRef (
            "Choose the level 5 or lower [Eosmon] to play without paying its cost",
                "コストを支払わず登場させるLv.5以下の「エオスモン」を選ぶ",
                "選擇要不需耗費消耗值登場的 Lv.5 以下的「厄俄斯獸」",
                "选择要不支付费用登场的等级不高于Lv.5的“厄俄斯兽”",
        ),
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to delete (DP ≤ the played Eosmon's DP)",
                "消滅させる相手のデジモンを1体選ぶ（登場したエオスモンのDP以下）",
                "選擇要消滅的對方數碼寶貝（DP值 ≤ 登場的「厄俄斯獸」的 DP值）",
                "选择要消灭的对方数码宝贝（DP ≤ 登场的“厄俄斯兽”的 DP）",
        ),
    }
    bt6_111("BT6-111") {
        PAY_PROMPT: PromptRef (
            "Pay up to 5 memory — this Digimon gets +1000 DP for the turn for each memory paid",
                "コストを5まで支払う — 支払ったコスト1ごとに、このデジモンはこのターンDP+1000",
                "至多耗費 5 消耗值， 每耗費 1 消耗值，此數碼寶貝這個回合 DP值+1000",
                "最多支付 5 费用， 每支付 1 费用，此数码宝贝本回合 DP+1000",
        ),
        RESTRICT_PICK: PromptRef (
            "Choose up to 12 of your opponent's Digimon that can't attack players for the turn",
                "このターン、プレイヤーをアタックできない相手のデジモンを12体まで選ぶ",
                "選擇至多 12 隻這個回合不能攻擊玩家的對方數碼寶貝",
                "选择最多 12 只本回合不能攻击玩家的对方数码宝贝",
        ),
    }
    bt6_112("BT6-112") {
        USE_PICK: PromptRef (
            "Choose the cost-7 Option card to use without paying its cost",
                "コストを支払わず使用する使用コスト7のオプションカードを選ぶ",
                "選擇要不需耗費消耗值使用的消耗值7行動卡",
                "选择要不支付费用使用的费用7选项卡牌",
        ),
        RETURN_PICK: PromptRef (
            "Choose a cost-7 Option card from your trash to return to your hand",
                "手札に戻すトラッシュの使用コスト7のオプションカードを1枚選ぶ",
                "選擇 1 張廢卡區消耗值7的行動卡放回手牌",
                "选择 1 张废弃区费用7的选项卡牌放回手牌",
        ),
    }
    bt7_003("BT7-003") {
        DP_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to get -1000 DP for the turn",
                "ターン終了までDP-1000する相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝，這個回合DP值-1000",
                "选择 1 只对方数码宝贝，本回合DP-1000",
        ),
    }
    bt7_004("BT7-004") {
        PLACE_MODE: PromptRef (
            "Place the revealed card on the top or bottom of your deck",
                "オープンしたカードをデッキの上か下に置く",
                "將翻開的卡片放到卡組上面或下面",
                "将翻开的卡牌放到卡组最上方或最下方",
        ),
        MODE_TOP_DECK: PromptRef (
            "Top of deck", "デッキの上", "卡組上面", "卡组最上方",
        ),
        MODE_BOTTOM_DECK: PromptRef (
            "Bottom of deck", "デッキの下", "卡組下面", "卡组最下方",
        ),
    }
    bt7_006("BT7-006") {
        REVEAL_GATE: PromptRef (
            "Reveal the top 3 cards of your deck? (if a Tamer is revealed you must trash 1 of them)",
                "デッキの上から3枚をオープンする？（テイマーカードがオープンしたら1枚を破棄する）",
                "翻開卡組最上面 3 張卡片？（若翻開了馴獸師卡則必須廢除其中 1 張）",
                "翻开卡组最上方 3 张卡牌？（若翻开了驯兽师卡牌则必须丢弃其中 1 张）",
        ),
        TRASH_PICK: PromptRef (
            "Choose 1 revealed Tamer card to trash",
                "オープンしたテイマーカードから破棄する1枚を選ぶ",
                "從翻開的馴獸師卡中選擇要廢除的 1 張",
                "从翻开的驯兽师卡牌中选择要丢弃的 1 张",
        ),
    }
    bt7_008("BT7-008") {
        ADD_PICK: PromptRef (
            "Add 1 revealed card with [Hybrid] in its traits, [Susanoomon], or [Takuya Kanbara] to your hand",
                "オープンしたカードから特徴に[ハイブリッド体]を持つカードか[スサノオモン]か[神原拓也]を1枚手札に加える",
                "從翻開的卡片中選擇 1 張擁有[混合體]特徵的卡片、[須佐之男獸] 或 [神原拓也]加入手牌",
                "从翻开的卡牌中选择 1 张拥有[混合体]特征的卡牌、[须佐之男兽] 或 [神原拓也]加入手牌",
        ),
        PLAY_GATE: PromptRef (
            "Play 1 [Takuya Kanbara] from your hand without paying its cost?",
                "手札から[神原拓也]を1枚コストを支払わず登場させる？",
                "從手牌不需耗費消耗值登場 1 張[神原拓也]？",
                "从手牌不支付费用登场 1 张[神原拓也]？",
        ),
    }
    bt7_010("BT7-010") {
        DP_PICK: PromptRef (
            "Choose 1 of your Digimon to get +2000 DP for the turn",
                "ターン終了までDPを+2000する自分のデジモンを1体選ぶ",
                "選擇 1 隻我方數碼寶貝，這個回合 DP值+2000",
                "选择 1 只我方数码宝贝，本回合 DP+2000",
        ),
    }
    bt7_011("BT7-011") {
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with 4000 DP or less to delete",
                "消滅させるDP4000以下の相手のデジモンを1体選ぶ",
                "選擇 1 隻要消滅的對方 DP 值 4000 以下數碼寶貝",
                "选择 1 只要消灭的对方 DP 不高于 4000 的数码宝贝",
        ),
    }
    bt7_013("BT7-013") {
        PLAY_GATE: PromptRef (
            "Play 1 red Tamer card from your hand without paying its cost?",
                "手札から赤のテイマーカードを1枚コストを支払わず登場させる？",
                "從手牌不需耗費消耗值登場 1 張紅色馴獸師卡？",
                "从手牌不支付费用登场 1 张红色驯兽师卡牌？",
        ),
    }
    bt7_015("BT7-015") {
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with [Three Musketeers] trait or 8000 DP or less to delete",
                "消滅させる、特徴に「三銃士」を持つかDP8000以下の相手のデジモンを1体選ぶ",
                "選擇要消滅的 1 隻擁有「三銃士」特徵或 DP 值 8000 以下的對方數碼寶貝",
                "选择要消灭的 1 只带“三枪手”特征或 DP 不高于 8000 的对方数码宝贝",
        ),
    }
    bt7_017("BT7-017") {
        PLACE_GATE: PromptRef (
            "Place 1 red or black level 5 [Cyborg] trait card from your hand or trash on top of this Digimon's digivolution cards?",
                "手札かトラッシュから赤か黒のLv.5で特徴に「サイボーグ型」を持つカードを1枚、このデジモンの進化元の上に置く？",
                "從手牌或廢卡區將 1 張紅色或黑色、Lv.5 帶「生化型」特徵的卡片置於此數碼寶貝進化元上面？",
                "从手牌或废弃区将 1 张红色或黑色、Lv.5 带“改造型”特征的卡牌置于此数码宝贝进化源最上方？",
        ),
        PLACE_PICK: PromptRef (
            "Choose a red or black level 5 [Cyborg] trait card to place on this Digimon's digivolution cards",
                "このデジモンの進化元の上に置く赤か黒のLv.5で特徴に「サイボーグ型」を持つカードを1枚選ぶ",
                "選擇要置於此數碼寶貝進化元上面、紅色或黑色Lv.5 帶「生化型」特徵的卡片",
                "选择要置于此数码宝贝进化源最上方、红色或黑色Lv.5 带“改造型”特征的卡牌",
        ),
        DELETE_PICK: PromptRef (
            "Choose your opponent's Digimon with 6000 DP or less to delete (1 per level 5 [Cyborg] digivolution card)",
                "消滅させるDP6000以下の相手のデジモンを選ぶ（Lv.5の「サイボーグ型」進化元1枚につき1体）",
                "選擇要消滅的對方 DP 值 6000 以下數碼寶貝（每張Lv.5「生化型」進化元 1 隻）",
                "选择要消灭的对方 DP 不高于 6000 的数码宝贝（每张Lv.5“改造型”进化源 1 只）",
        ),
    }
    bt7_019("BT7-019") {
        ADD_PICK: PromptRef (
            "Add 1 revealed card with [Hybrid] trait, [Susanoomon], or [Koji Minamoto] to your hand",
                "オープンした中から特徴に「ハイブリッド体」を持つカードか「スサノオモン」か「源輝二」を1枚手札に加える",
                "從翻開的卡片中將 1 張擁有「混合體」特徵的卡片或「須佐之男獸」或「源輝二」加入手牌",
                "从翻开的卡牌中将 1 张拥有“混合体”特征的卡牌或“须佐之男兽”或“源辉二”加入手牌",
        ),
        KOJI_PLAY_GATE: PromptRef (
            "Play 1 [Koji Minamoto] from your hand without paying its memory cost?",
                "手札から「源輝二」を1枚コストを支払わずに登場させる？",
                "不需耗費消耗值從手牌登場 1 張「源輝二」？",
                "不支付费用从手牌登场 1 张“源辉二”？",
        ),
    }
    bt7_021("BT7-021") {
        TRASH_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to trash its bottom digivolution card",
                "一番下の進化元を破棄する相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝，廢除其進化元最下面1張卡片",
                "选择 1 只对方数码宝贝，丢弃其进化源最下方1张卡牌",
        ),
    }
    bt7_023("BT7-023") {
        LOCK_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with no digivolution cards to stop it attacking or blocking",
                "進化元のない相手のデジモンを1体選び、アタックもブロックもできなくする",
                "選擇 1 隻沒有進化元的對方數碼寶貝，使其無法攻擊或格擋",
                "选择 1 只没有进化源的对方数码宝贝，使其无法攻击或阻挡",
        ),
    }
    bt7_025("BT7-025") {
        RETURN_GATE: PromptRef (
            "Return 1 [Hybrid] trait card from this Digimon's digivolution cards to return an opponent's level 4 or lower Digimon?",
                "このデジモンの進化元から特徴に「ハイブリッド体」を持つカードを1枚手札に戻して、Lv.4以下の相手のデジモンを持ち主の手札に戻す？",
                "將此數碼寶貝進化元中 1 張擁有「混合體」特徵的卡片放回手牌，以將 1 隻Lv.4 以下的對方數碼寶貝放回其持有者手牌？",
                "将此数码宝贝进化源中 1 张拥有“混合体”特征的卡牌放回到手牌，以将 1 只等级不高于Lv.4的对方数码宝贝放回到其持有者手牌？",
        ),
        RETURN_CARD_PICK: PromptRef (
            "Choose a [Hybrid] trait digivolution card to return to your hand",
                "手札に戻す特徴に「ハイブリッド体」を持つ進化元を1枚選ぶ",
                "選擇要放回手牌、擁有「混合體」特徵的 1 張進化元",
                "选择要放回到手牌、拥有“混合体”特征的 1 张进化源",
        ),
        TARGET_PICK: PromptRef (
            "Choose 1 of your opponent's level 4 or lower Digimon to return to its owner's hand",
                "持ち主の手札に戻す、Lv.4以下の相手のデジモンを1体選ぶ",
                "選擇 1 隻Lv.4 以下的對方數碼寶貝放回其持有者手牌",
                "选择 1 只等级不高于Lv.4的对方数码宝贝放回到其持有者手牌",
        ),
    }
    bt7_026("BT7-026") {
        PLAY_TAMER_GATE: PromptRef (
            "Play 1 blue Tamer card from your hand without paying its memory cost?",
                "手札から青のテイマーカードを1枚コストを支払わずに登場させる？",
                "不需耗費消耗值從手牌登場 1 張藍色馴獸師卡？",
                "不支付费用从手牌登场 1 张蓝色驯兽师卡牌？",
        ),
    }
    bt7_027("BT7-027") {
        PLAY_UNDER_PICK: PromptRef (
            "Choose a level 3 Digimon digivolution card to play as a new Digimon",
                "別のデジモンとして登場させるLv.3の進化元を1枚選ぶ",
                "選擇 1 張要作為新數碼寶貝登場的Lv.3進化元",
                "选择 1 张要作为新数码宝贝登场的Lv.3进化源",
        ),
        PLACE_CARD_PICK: PromptRef (
            "Choose a blue Digimon card from your hand to place at the bottom of one of your Digimon's digivolution cards",
                "自分のデジモンの進化元の1番下に置く自分の手札の青のデジモンカードを1枚選ぶ",
                "選擇 1 張要放置在我方數碼寶貝進化元最下面的我方手牌藍色數碼寶貝卡",
                "选择 1 张要置于我方数码宝贝进化源最下方的我方手牌蓝色数码宝贝卡牌",
        ),
        PLACE_HOST_PICK: PromptRef (
            "Choose which of your Digimon to place the card under as its bottom digivolution card",
                "そのカードを進化元の1番下に置く自分のデジモンを選ぶ",
                "選擇要將該卡片放置在其進化元最下面的我方數碼寶貝",
                "选择要将该卡牌置于其进化源最下方的我方数码宝贝",
        ),
    }
    bt7_028("BT7-028") {
        PLAY_UNDER_GATE: PromptRef (
            "Play 1 level 3 Digimon card or 1 [Whamon] from this Digimon's digivolution cards as another Digimon for free?",
                "このデジモンの進化元からLv.3のデジモンカードか「ホエーモン」を1枚、別のデジモンとしてコストを支払わず登場させる？",
                "從此數碼寶貝進化元中將 1 張Lv.3 數碼寶貝卡或「巨鯨獸」作為新數碼寶貝不需耗費消耗值登場？",
                "从此数码宝贝进化源中将 1 张Lv.3 数码宝贝卡牌或“巨鲸兽”作为新数码宝贝不支付费用登场？",
        ),
        PLAY_UNDER_PICK: PromptRef (
            "Choose a level 3 Digimon card or [Whamon] digivolution card to play as a new Digimon",
                "別のデジモンとして登場させるLv.3のデジモンカードか「ホエーモン」の進化元を1枚選ぶ",
                "選擇 1 張要作為新數碼寶貝登場的Lv.3 數碼寶貝卡或「巨鯨獸」進化元",
                "选择 1 张要作为新数码宝贝登场的Lv.3 数码宝贝卡牌或“巨鲸兽”进化源",
        ),
        RETURN_PICK: PromptRef (
            "Choose 1 of your opponent's level 4 or lower Digimon to return to its owner's hand",
                "持ち主の手札に戻す、Lv.4以下の相手のデジモンを1体選ぶ",
                "選擇 1 隻Lv.4 以下的對方數碼寶貝放回其持有者手牌",
                "选择 1 只等级不高于Lv.4的对方数码宝贝放回到其持有者手牌",
        ),
    }
    bt7_029("BT7-029") {
        RETURN_GATE: PromptRef (
            "Return 1 [Hybrid] trait card from this Digimon's digivolution cards to return an opponent's Digimon of the same level?",
                "このデジモンの進化元から特徴に「ハイブリッド体」を持つカードを1枚手札に戻して、同じLv.の相手のデジモンを手札に戻す？",
                "將此數碼寶貝進化元中 1 張帶「混合體」特徵的卡片放回手牌，以將 1 隻相同Lv.的對方數碼寶貝放回手牌？",
                "将此数码宝贝进化源中 1 张带“混合体”特征的卡牌放回手牌，以将 1 只等级相同的对方数码宝贝放回手牌？",
        ),
        RETURN_CARD_PICK: PromptRef (
            "Choose a [Hybrid] trait digivolution card to return to your hand",
                "手札に戻す特徴に「ハイブリッド体」を持つ進化元を1枚選ぶ",
                "選擇要放回手牌、帶「混合體」特徵的 1 張進化元",
                "选择要放回手牌、带“混合体”特征的 1 张进化源",
        ),
        TARGET_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon of the same level to return to its owner's hand",
                "持ち主の手札に戻す、同じLv.の相手のデジモンを1体選ぶ",
                "選擇 1 隻相同Lv.的對方數碼寶貝放回其持有者手牌",
                "选择 1 只等级相同的对方数码宝贝放回其持有者手牌",
        ),
        UNSUSPEND_GATE: PromptRef (
            "An effect added a card to your hand — unsuspend 1 of your Digimon?",
                "効果で手札にカードが加わった：自分のデジモンを1体アクティブにする？",
                "效果使卡片加入手牌，將我方 1 隻數碼寶貝置為活動狀態？",
                "效果使卡牌加入手牌，将我方 1 只数码宝贝转换为活跃状态？",
        ),
        UNSUSPEND_PICK: PromptRef (
            "Choose 1 of your Digimon to unsuspend",
                "アクティブにする自分のデジモンを1体選ぶ",
                "選擇要置為活動狀態的 1 隻我方數碼寶貝",
                "选择要转换为活跃状态的 1 只我方数码宝贝",
        ),
    }
    bt7_030("BT7-030") {
        PLAY_GATE: PromptRef (
            "Play 1 blue level 4 or lower [Hybrid] trait card from your hand without paying the cost?",
                "手札から特徴に「ハイブリッド体」を持つ青のLv.4以下のカードを1枚コストを支払わずに登場させる？",
                "從手牌不需耗費消耗值登場 1 張擁有「混合體」特徵的藍色Lv.4以下卡片？",
                "从手牌不支付费用登场 1 张拥有“混合体”特征的蓝色等级不高于Lv.4的卡牌？",
        ),
    }
    bt7_034("BT7-034") {
        MAIN_GATE: PromptRef (
            "Trash 2 of this Digimon's digivolution cards (＜Digi-Burst 2＞) to give 1 of your opponent's Digimon ＜Security Attack -2＞ until the end of their next turn?",
                "このデジモンの進化元を、選んで2枚破棄して（≪デジバースト2≫）、次の相手のターン終了時まで、相手のデジモン1体に≪セキュリティアタック-2≫を与える？",
                "廢除此數碼寶貝的 2 張進化元（《數碼爆裂2》），使 1 隻對方數碼寶貝獲得《安全區攻擊-2》直到下一個對方回合結束？",
                "丢弃此数码宝贝的 2 张进化源（《数码爆裂2》），使 1 只对方数码宝贝获得《安防攻击-2》直到下个对方的回合结束？",
        ),
        TARGET_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to gain ＜Security Attack -2＞ until the end of their next turn",
                "相手のターン終了まで≪セキュリティアタック-2≫を得る相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝，獲得《安全區攻擊-2》直到下一個對方回合結束",
                "选择 1 只对方数码宝贝，获得《安防攻击-2》直到下个对方的回合结束",
        ),
    }
    bt7_039("BT7-039") {
        PLACE_PICK: PromptRef (
            "Choose up to 2 yellow level 4 or lower Digimon in your hand to place at the bottom (then ＜Draw 1＞ each)",
                "一番下に置く手札の黄のLv.4以下のデジモンカードを2枚まで選ぶ（その後、置いた数だけ≪1ドロー≫）",
                "選擇至多 2 張手牌中黃色Lv.4以下的數碼寶貝卡置於此數碼寶貝的進化元下面（之後每放置1張《1抽》）",
                "选择最多 2 张手牌中黄色等级不高于Lv.4的数码宝贝卡牌置于此数码宝贝的进化源最下方（之后每放置1张《抽1张卡》）",
        ),
        SEC_ATK_PICK: PromptRef (
            "Choose 1 of your Digimon to gain ＜Security Attack +1＞ for the turn",
                "ターン終了まで≪セキュリティアタック+1≫を得る自分のデジモンを1体選ぶ",
                "選擇我方 1 隻數碼寶貝，獲得《安全區攻擊+1》直到回合結束",
                "选择我方的 1 只数码宝贝，获得《安防攻击+1》直到回合结束",
        ),
    }
    bt7_040("BT7-040") {
        BURST_COUNT: PromptRef (
            "＜Digi-Burst up to 4＞: how many of this Digimon's digivolution cards to trash?",
                "≪デジバースト4枚まで≫：このデジモンの進化元を何枚破棄する？",
                "《數碼爆裂至多4張》：要廢除幾張此數碼寶貝的進化元？",
                "《数码爆裂最多4张》：要丢弃几张此数码宝贝的进化源？",
        ),
        DP_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to get -3000 DP per card trashed for the turn",
                "破棄したカード1枚ごとにDP-3000する相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝，每廢除 1 張卡片這個回合 DP值-3000",
                "选择 1 只对方数码宝贝，每丢弃 1 张卡牌本回合 DP-3000",
        ),
    }
    bt7_041("BT7-041") {
        RECOVERY_GATE: PromptRef (
            "＜Recovery +1 (Deck)＞ until there are 3 cards in your security stack?",
                "セキュリティが3枚になるまで≪リカバリー+1《デッキ》≫する？",
                "進行《復活+1《卡組》》直到安全區有 3 張卡片？",
                "进行《恢复+1〈卡组〉》直到安防区有 3 张卡牌？",
        ),
    }
    bt7_042("BT7-042") {
        PLAY_GATE: PromptRef (
            "Play 1 yellow level 4 or lower [Hybrid] trait card from your hand without paying the cost?",
                "手札から特徴に「ハイブリッド体」を持つ黄のLv.4以下のカードを1枚コストを支払わずに登場させる？",
                "從手牌不需耗費消耗值登場 1 張擁有「混合體」特徵的黃色Lv.4以下卡片？",
                "从手牌不支付费用登场 1 张拥有“混合体”特征的黄色等级不高于Lv.4的卡牌？",
        ),
    }
    bt7_043("BT7-043") {
        GATE: PromptRef (
            "Reveal 1 green Digimon card from your hand and place it on top of your deck?",
                "手札の緑のデジモンカード1枚をオープンしてデッキの上に置く？",
                "翻開 1 張手牌中的綠色數碼寶貝卡並置於卡組上面？",
                "翻开 1 张手牌中的绿色数码宝贝卡牌并置于卡组最上方？",
        ),
        PICK: PromptRef (
            "Choose a green Digimon card in your hand to reveal and place on top of your deck",
                "オープンしてデッキの上に置く、手札の緑のデジモンカードを1枚選ぶ",
                "選擇 1 張要翻開並置於卡組上面的手牌綠色數碼寶貝卡",
                "选择 1 张要翻开并置于卡组最上方的手牌绿色数码宝贝卡牌",
        ),
    }
    bt7_044("BT7-044") {
        ADD_PROMPT: PromptRef (
            "Choose 1 green level 4 Digimon or 1 green Tamer among the revealed cards to add to your hand",
                "オープンしたカードから、緑のLv.4デジモン1枚か緑のテイマー1枚を手札に加える",
                "從翻開的卡片中選擇 1 張綠色Lv.4 數碼寶貝或 1 張綠色馴獸師加入手牌",
                "从翻开的卡牌中选择 1 张绿色Lv.4 数码宝贝或 1 张绿色驯兽师加入手牌",
        ),
    }
    bt7_045("BT7-045") {
        GATE: PromptRef (
            "Reveal 1 green Digimon card from your hand and place it on top of your deck to give this Digimon +3000 DP for the turn?",
                "手札の緑のデジモンカード1枚をオープンしてデッキの上に置き、このデジモンをDP+3000する？",
                "翻開 1 張手牌中的綠色數碼寶貝卡並置於卡組上面，使此數碼寶貝這個回合DP值+3000？",
                "翻开 1 张手牌中的绿色数码宝贝卡牌并置于卡组最上方，使此数码宝贝本回合DP+3000？",
        ),
        PICK: PromptRef (
            "Choose a green Digimon card in your hand to reveal and place on top of your deck",
                "オープンしてデッキの上に置く、手札の緑のデジモンカードを1枚選ぶ",
                "選擇 1 張要翻開並置於卡組上面的手牌綠色數碼寶貝卡",
                "选择 1 张要翻开并置于卡组最上方的手牌绿色数码宝贝卡牌",
        ),
    }
    bt7_046("BT7-046") {
        GROUP_HYBRID_TRAIT: HeadingRef (
            "card with [Hybrid] in its traits",
                "特徴に「ハイブリッド体」を持つカード",
                "擁有「混合體」特徵的卡片",
                "拥有“混合体”特征的卡牌",
        ),
        GROUP_JP_SHIBAYAMA: HeadingRef (
            "[J.P. Shibayama]",
                "「柴山純平」",
                "「柴山純平」",
                "“柴山纯平”",
        ),
        REVEAL_PROMPT: PromptRef (
            "Choose 1 card with [Hybrid] in its traits and 1 [J.P. Shibayama] among the revealed cards to add to your hand",
                "オープンしたカードから、特徴に「ハイブリッド体」を持つカード1枚と「柴山純平」1枚を手札に加える",
                "從翻開的卡片中選擇 1 張擁有「混合體」特徵的卡片和 1 張「柴山純平」加入手牌",
                "从翻开的卡牌中选择 1 张拥有“混合体”特征的卡牌和 1 张“柴山纯平”加入手牌",
        ),
    }
    bt7_047("BT7-047") {
        SUSPEND_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with 6000 DP or less to suspend",
                "レストさせるDP6000以下の相手のデジモンを1体選ぶ",
                "選擇 1 隻要使其休息的對方 DP 值 6000 以下數碼寶貝",
                "选择 1 只要使其转换为休息状态的对方 DP 不高于 6000 的数码宝贝",
        ),
    }
    bt7_049("BT7-049") {
        DIGIVOLVE_PICK: PromptRef (
            "Choose a revealed green level 6 card to digivolve this Digimon into for free (or decline)",
                "このデジモンを進化させる、オープンした緑のLv.6カードを選ぶ（しなくてもよい）",
                "選擇要讓此數碼寶貝不需耗費消耗值進化成的翻開綠色 Lv.6 卡片（可不選）",
                "选择要让此数码宝贝不支付费用进化成的翻开绿色 Lv.6 卡牌（可不选）",
        ),
    }
    bt7_051("BT7-051") {
        ATTACK_GATE: PromptRef (
            "Digivolve this Digimon into a Digimon card with [Insectoid] or [Ten Warriors] in its traits from your hand for memory cost 3?",
                "このデジモンを、手札の特徴に「昆虫型」か「十闘士」を持つデジモンカードに進化コスト3で進化させる？",
                "以進化消耗值 3，將此數碼寶貝進化成手牌中擁有「昆蟲型」或「十鬥士」特徵的數碼寶貝卡？",
                "支付 3 费用，将此数码宝贝进化成手牌中拥有“昆虫型”或“十斗士”特征的数码宝贝卡牌？",
        ),
        ATTACK_PICK: PromptRef (
            "Choose the Digimon card with [Insectoid] or [Ten Warriors] in its traits in your hand to digivolve into for memory cost 3",
                "進化コスト3で進化させる、手札の特徴に「昆虫型」か「十闘士」を持つデジモンカードを1枚選ぶ",
                "選擇要以進化消耗值 3 進化成的手牌中擁有「昆蟲型」或「十鬥士」特徵的數碼寶貝卡",
                "选择要支付 3 费用进化成的手牌中拥有“昆虫型”或“十斗士”特征的数码宝贝卡牌",
        ),
    }
    bt7_053("BT7-053") {
        SUSPEND_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to suspend",
                "レストさせる相手のデジモンを1体選ぶ",
                "選擇 1 隻要使其休息的對方數碼寶貝",
                "选择 1 只要使其转换为休息状态的对方数码宝贝",
        ),
    }
    bt7_054("BT7-054") {
        ON_DELETION_GATE: PromptRef (
            "Play 1 green level 4 or lower [Hybrid]-trait card from your hand without paying its cost?",
                "手札から、特徴に「ハイブリッド体」を持つ緑のLv.4以下のカード1枚をコストを支払わずに登場させる？",
                "從手牌不需耗費消耗值登場 1 張擁有「混合體」特徵的綠色Lv.4以下卡片？",
                "从手牌不支付费用登场 1 张拥有“混合体”特征的绿色等级不高于Lv.4的卡牌？",
        ),
    }
    bt7_055("BT7-055") {
        SUSPEND_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to suspend",
                "レストさせる相手のデジモンを1体選ぶ",
                "選擇 1 隻要使其休息的對方數碼寶貝",
                "选择 1 只要使其转换为休息状态的对方数码宝贝",
        ),
    }
    bt7_056("BT7-056") {
        GROUP_X_ANTIBODY_TRAIT: HeadingRef (
            "card with [X-Antibody] in its traits",
                "特徴に「X抗体」を持つカード",
                "擁有「X抗體」特徵的卡片",
                "拥有“X抗体”特征的卡牌",
        ),
        GROUP_KOTA_DOMOTO: HeadingRef (
            "[Kota Domoto]",
                "「堂本コータ」",
                "「堂本光太」",
                "“堂本光太”",
        ),
        REVEAL_PROMPT: PromptRef (
            "Choose 1 card with [X-Antibody] in its traits and 1 [Kota Domoto] among the revealed cards to add to your hand",
                "オープンしたカードから、特徴に「X抗体」を持つカード1枚と「堂本コータ」1枚を手札に加える",
                "從翻開的卡片中選擇 1 張擁有「X抗體」特徵的卡片和 1 張「堂本光太」加入手牌",
                "从翻开的卡牌中选择 1 张拥有“X抗体”特征的卡牌和 1 张“堂本光太”加入手牌",
        ),
    }
    bt7_057("BT7-057") {
        GROUP_KNIGHTMON_OR_DEADLY_AXEMON: HeadingRef (
            "card with [Knightmon] in its name or 1 [DeadlyAxemon]",
                "名称に「ナイトモン」を含むカードか「デッドリーアックスモン」",
                "名稱包含「騎士獸」的卡片或「致命巨斧獸」",
                "名称中包含“骑士兽”的卡牌或“致命巨斧兽”",
        ),
        REVEAL_PROMPT: PromptRef (
            "Choose 1 card with [Knightmon] in its name or 1 [DeadlyAxemon] among the revealed cards to add to your hand",
                "オープンしたカードから、名称に「ナイトモン」を含むカード1枚か「デッドリーアックスモン」1枚を手札に加える",
                "從翻開的卡片中選擇 1 張名稱含有「騎士獸」的卡片或 1 張「致命巨斧獸」加入手牌",
                "从翻开的卡牌中选择 1 张名称中包含「骑士兽」的卡牌或 1 张「致命巨斧兽」加入手牌",
        ),
    }
    bt7_058("BT7-058") {
        SOURCE_PICK: PromptRef (
            "Choose 1 of your [DeadlyAxemon] to trash its digivolution cards and place at the bottom of this Digimon's digivolution cards",
                "進化元を破棄してこのデジモンの進化元の下に置く、自分の「デッドリーアックスモン」を1体選ぶ",
                "選擇 1 隻我方「致命巨斧獸」，廢除其進化元並置於此數碼寶貝進化元下面",
                "选择 1 只我方“致命巨斧兽”，丢弃其进化源并置于此数码宝贝进化源最下方",
        ),
        DIGIVOLVE_GATE: PromptRef (
            "Trash all digivolution cards of 1 of your [DeadlyAxemon] and place it at the bottom of this Digimon's digivolution cards, to digivolve into [DarkKnightmon] in your hand for free?",
                "自分の「デッドリーアックスモン」1体の進化元を全て破棄してこのデジモンの進化元の下に置き、手札の「ダークナイトモン」にコストを支払わず進化する？",
                "廢除我方 1 隻「致命巨斧獸」的全部進化元並置於此數碼寶貝進化元下面，以不需耗費進化消耗值進化成手牌中的「黑暗騎士獸」？",
                "丢弃我方 1 只“致命巨斧兽”的全部进化源并置于此数码宝贝进化源最下方，以不支付费用进化成手牌中的“黑暗骑士兽”？",
        ),
        HAND_PICK: PromptRef (
            "Choose the [DarkKnightmon] in your hand to digivolve this Digimon into for free",
                "コストを支払わず進化する、手札の「ダークナイトモン」を1枚選ぶ",
                "選擇要不需耗費進化消耗值進化成的手牌中「黑暗騎士獸」",
                "选择要不支付费用进化成的手牌中“黑暗骑士兽”",
        ),
    }
    bt7_059("BT7-059") {
        GROUP_KNIGHTMON_NAMED: HeadingRef (
            "cards with [Knightmon] in their names",
                "名称に「ナイトモン」を含むカード",
                "名稱包含「騎士獸」的卡片",
                "名称中包含“骑士兽”的卡牌",
        ),
        REVEAL_PROMPT: PromptRef (
            "Choose up to 2 cards with [Knightmon] in their names among the revealed cards to add to your hand",
                "オープンしたカードから、名称に「ナイトモン」を含むカードを2枚まで手札に加える",
                "從翻開的卡片中選擇至多 2 張名稱含有「騎士獸」的卡片加入手牌",
                "从翻开的卡牌中选择最多 2 张名称包含“骑士兽”的卡牌加入手牌",
        ),
    }
    bt7_063("BT7-063") {
        ON_PLAY_PLACE: PromptRef (
            "Choose up to 1 [SkullKnightmon] and up to 1 [DeadlyAxemon] from your hand or trash to place under this Digimon",
            "手札/トラッシュから「スカルナイトモン」と「デッドリーアックスモン」を各1枚まで選び、このデジモンの下に置く",
            "從手牌或廢卡區選擇「骷髏騎士獸」與「致命巨斧獸」各至多 1 張，放置在此數碼寶貝下面",
            "从手牌或废弃区选择“骷髅骑士兽”与“致命巨斧兽”各最多 1 张，置于此数码宝贝下方",
        ),
        ON_PLAY_SK_PICK: PromptRef (
            "Choose the [SkullKnightmon] to place under this Digimon",
                "このデジモンの下に置く「スカルナイトモン」を1枚選ぶ",
                "選擇要置於此數碼寶貝下面的「骷髏騎士獸」",
                "选择要置于此数码宝贝下方的「骷髅骑士兽」",
        ),
        ON_PLAY_DA_PICK: PromptRef (
            "Choose the [DeadlyAxemon] to place under this Digimon",
                "このデジモンの下に置く「デッドリーアックスモン」を1枚選ぶ",
                "選擇要置於此數碼寶貝下面的「致命巨斧獸」",
                "选择要置于此数码宝贝下方的「致命巨斧兽」",
        ),
        PLAY_BOTH_GATE: PromptRef (
            "Play both [SkullKnightmon] and [DeadlyAxemon] from this Digimon's digivolution cards suspended without paying the cost?",
                "このデジモンの進化元から「スカルナイトモン」と「デッドリーアックスモン」の両方をレスト状態でコストを支払わず登場させる？",
                "從此數碼寶貝的進化元不需耗費消耗值以休息狀態登場「骷髏騎士獸」與「致命巨斧獸」兩者？",
                "从此数码宝贝的进化源不支付费用以休息状态登场「骷髅骑士兽」与「致命巨斧兽」两者？",
        ),
        PLAY_PICK: PromptRef (
            "Choose a digivolution card to play suspended without paying the cost",
                "レスト状態でコストを支払わず登場させる進化元を選ぶ",
                "選擇要不需耗費消耗值以休息狀態登場的進化元卡片",
                "选择要不支付费用以休息状态登场的进化源卡牌",
        ),
        PLAY_ONE_GATE: PromptRef (
            "Play it from this Digimon's digivolution cards suspended without paying the cost?",
                "このデジモンの進化元からレスト状態でコストを支払わず登場させる？",
                "從此數碼寶貝的進化元不需耗費消耗值以休息狀態登場它？",
                "从此数码宝贝的进化源不支付费用以休息状态登场它？",
        ),
    }
    bt7_064("BT7-064") {
        PLACE_GATE: PromptRef (
            "Place 1 black [X-Antibody] card from your hand at the bottom of this Digimon's digivolution cards to prevent effects from deleting it or reducing its DP?",
                "手札から黒で特徴に「X抗体」を持つカードを1枚このデジモンの進化元の1番下に置いて、効果での消滅とDPダウンを防ぐ？",
                "從手牌將 1 張黑色且特徵含有「X抗體」的卡片置於此數碼寶貝進化元最下面，以防止效果消滅它或降低其 DP值？",
                "从手牌将 1 张拥有“X抗体”特征的黑色卡牌置于此数码宝贝进化源最下方，以防止效果消灭它或降低其 DP值？",
        ),
        PLACE_PICK: PromptRef (
            "Choose the black [X-Antibody] card in your hand to place at the bottom of this Digimon's digivolution cards",
                "このデジモンの進化元の1番下に置く、手札の黒で特徴に「X抗体」を持つカードを1枚選ぶ",
                "選擇要置於此數碼寶貝進化元最下面的手牌中擁有「X抗體」特徵的黑色卡片",
                "选择要置于此数码宝贝进化源最下方的手牌中拥有“X抗体”特征的黑色卡牌",
        ),
    }
    bt7_065("BT7-065") {
        PLACE_GATE: PromptRef (
            "Place 1 [X-Antibody] card from your hand under this Digimon to delete up to 2 opponent's Digimon with low play cost?",
                "手札から特徴に“X抗体”を持つカードを1枚このデジモンの下に置いて、登場コストの低い相手のデジモンを2体まで消滅させる？",
                "從手牌將 1 張特徵含有「X抗體」的卡片置於此數碼寶貝下面，以消滅至多 2 隻登場消耗值較低的對方數碼寶貝？",
                "从手牌将 1 张特征包含“X抗体”的卡牌置于此数码宝贝下方，以消灭最多 2 只登场费用较低的对方数码宝贝？",
        ),
        PLACE_PICK: PromptRef (
            "Choose the [X-Antibody] card in your hand to place under this Digimon",
                "このデジモンの下に置く、手札の特徴に“X抗体”を持つカードを1枚選ぶ",
                "選擇要置於此數碼寶貝下面的手牌中「X抗體」卡片",
                "选择要置于此数码宝贝下方的手牌中“X抗体”卡牌",
        ),
        DELETE_PICK: PromptRef (
            "Choose up to 2 of your opponent's Digimon with low enough play cost to delete",
                "消滅させる、登場コストが条件以下の相手のデジモンを2体まで選ぶ",
                "選擇至多 2 隻登場消耗值符合條件的對方數碼寶貝消滅",
                "选择最多 2 只登场费用符合条件的对方数码宝贝消灭",
        ),
    }
    bt7_066("BT7-066") {
        DEDIGIVOLVE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to ＜De-Digivolve 3＞",
                "≪退化3≫させる相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝進行《退化3》",
                "选择 1 只对方数码宝贝进行《退化3》",
        ),
        PLAY_GATE: PromptRef (
            "Play 1 black level 4 or lower [Hybrid]-trait card from your hand without paying the cost?",
                "手札から特徴に「ハイブリッド体」を持つ黒のLv.4以下のカードを1枚コストを支払わず登場させる？",
                "從手牌不需耗費消耗值登場 1 張擁有「混合體」特徵的黑色Lv.4以下卡片？",
                "从手牌不支付费用登场 1 张拥有“混合体”特征的黑色等级不高于Lv.4的卡牌？",
        ),
    }
    bt7_069("BT7-069") {
        TRASH_PROMPT: PromptRef (
            "Choose 2 cards in your hand to trash",
                "破棄する手札を2枚選ぶ",
                "選擇 2 張手牌廢除",
                "选择 2 张手牌丢弃",
        ),
    }
    bt7_070("BT7-070") {
        REVEAL_GATE: PromptRef (
            "Reveal the top 5 cards of your deck (then trash all Tamer cards among them)?",
                "デッキの上から5枚をオープンする（その中のテイマーカードをすべて破棄する）？",
                "翻開卡組最上面 5 張卡片（並廢除其中所有馴獸師卡）？",
                "翻开卡组最上方 5 张卡牌（并丢弃其中所有驯兽师卡牌）？",
        ),
    }
    bt7_072("BT7-072") {
        PLAY_GATE: PromptRef (
            "Play this card from the trash without paying its memory cost?",
                "このカードをトラッシュからコストを支払わずに登場させる？",
                "從廢卡區不需耗費消耗值登場此卡片？",
                "从废弃区不支付费用登场此卡牌？",
        ),
    }
    bt7_074("BT7-074") {
        PLAY_GATE: PromptRef (
            "Play 1 purple Tamer with play cost 3 or less from your trash without paying the cost?",
                "トラッシュから紫の登場コスト3以下のテイマーを1枚コストを支払わずに登場させる？",
                "從廢卡區不需耗費消耗值登場 1 張登場消耗值 3 以下的紫色馴獸師？",
                "从废弃区不支付费用登场 1 张登场费用不高于 3的紫色驯兽师？",
        ),
    }
    bt7_075("BT7-075") {
        ON_DEL_GATE: PromptRef (
            "Play 1 purple Tamer card from your trash without paying the cost?",
                "トラッシュから紫のテイマーカードを1枚コストを支払わずに登場させる？",
                "從廢卡區不需耗費消耗值登場 1 張紫色馴獸師卡？",
                "从废弃区不支付费用登场 1 张紫色驯兽师卡牌？",
        ),
    }
    bt7_076("BT7-076") {
        TRASH_GATE: PromptRef (
            "Trash 1 card from your hand to gain 1 memory?",
                "手札を1枚破棄してメモリー+1？",
                "廢除手牌 1 張，記憶體+1？",
                "丢弃手牌 1 张，内存值+1？",
        ),
        TRASH_PICK: PromptRef (
            "Choose 1 card in your hand to trash",
                "破棄する手札を1枚選ぶ",
                "選擇要廢除的 1 張手牌",
                "选择要丢弃的 1 张手牌",
        ),
    }
    bt7_077("BT7-077") {
        TRASH_GATE: PromptRef (
            "Trash 1 card from your hand to delete 1 of your opponent's level 4 or lower Digimon?",
                "手札を1枚破棄して、相手のLv.4以下のデジモンを1体消滅させる？",
                "廢除手牌 1 張，消滅 1 隻對方Lv.4 以下的數碼寶貝？",
                "丢弃手牌 1 张，消灭 1 只对方等级不高于 Lv.4的数码宝贝？",
        ),
        TRASH_PICK: PromptRef (
            "Choose 1 card in your hand to trash",
                "破棄する手札を1枚選ぶ",
                "選擇要廢除的 1 張手牌",
                "选择要丢弃的 1 张手牌",
        ),
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's level 4 or lower Digimon to delete",
                "消滅させる相手のLv.4以下のデジモンを1体選ぶ",
                "選擇要消滅的 1 隻對方Lv.4 以下的數碼寶貝",
                "选择要消灭的 1 只对方等级不高于 Lv.4的数码宝贝",
        ),
    }
    bt7_078("BT7-078") {
        SACRIFICE_GATE: PromptRef (
            "Delete 1 of your [Ten Warriors]/[Hybrid] Digimon to delete 1 opponent Digimon of equal or lower level?",
                "特徴に「十闘士」か「ハイブリッド体」を持つ自分のデジモンを1体消滅させ、そのLv.以下の相手のデジモンを1体消滅させる？",
                "消滅 我方 1 隻擁有「十鬥士」或「混合體」特徵的數碼寶貝，以消滅 1 隻Lv.在它的Lv.以下的對方數碼寶貝？",
                "消灭 我方 1 只拥有「十斗士」或「混合体」特征的数码宝贝，以消灭 1 只等级不高于它的Lv.的对方数码宝贝？",
        ),
        SACRIFICE_PICK: PromptRef (
            "Choose 1 of your [Ten Warriors]/[Hybrid] Digimon to delete",
                "消滅させる特徴に「十闘士」か「ハイブリッド体」を持つ自分のデジモンを1体選ぶ",
                "選擇要消滅的 我方 1 隻擁有「十鬥士」或「混合體」特徵的數碼寶貝",
                "选择要消灭的 我方 1 只拥有「十斗士」或「混合体」特征的数码宝贝",
        ),
        FOE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon (level ≤ the deleted Digimon's level) to delete",
                "消滅させる相手のデジモン（消滅させたデジモンのLv.以下）を1体選ぶ",
                "選擇要消滅的 1 隻對方數碼寶貝（Lv.在已消滅數碼寶貝的Lv.以下）",
                "选择要消灭的 1 只对方数码宝贝（等级不高于被消灭数码宝贝Lv.）",
        ),
        ON_DEL_GATE: PromptRef (
            "Play 1 purple level 4 or lower card with [Hybrid] in its traits from your hand without paying the cost?",
                "手札から特徴に「ハイブリッド体」を持つ紫のLv.4以下のカードを1枚コストを支払わずに登場させる？",
                "從手牌不需耗費消耗值登場 1 張擁有「混合體」特徵的紫色Lv.4以下卡片？",
                "从手牌不支付费用登场 1 张拥有“混合体”特征的紫色等级不高于Lv.4的卡牌？",
        ),
    }
    bt7_079("BT7-079") {
        PLAY_TAMER_PICK: PromptRef (
            "Choose the purple Tamer card to play from your trash",
                "登場させる紫のテイマーカードを選ぶ",
                "選擇要從廢卡區登場的紫色馴獸師卡",
                "选择要从废弃区登场的紫色驯兽师卡牌",
        ),
        DELETE_PICK: PromptRef (
            "Choose your opponent's level 4 or lower Digimon to delete (1 per Tamer you have in play)",
                "消滅させる相手のLv.4以下のデジモンを選ぶ（自分のテイマー1体につき1体）",
                "選擇要消滅的對方Lv.4 以下數碼寶貝（我方每有 1 隻馴獸師可選 1 隻）",
                "选择要消灭的对方等级不高于Lv.4的数码宝贝（我方的场上每存在 1 张驯兽师可选 1 只）",
        ),
        ON_DEL_PICK: PromptRef (
            "Choose the level 3 Digimon card to play from your trash",
                "登場させるトラッシュのLv.3のデジモンカードを選ぶ",
                "選擇要從廢卡區登場的Lv.3 數碼寶貝卡",
                "选择要从废弃区登场的Lv.3 数码宝贝卡牌",
        ),
    }
    bt7_080("BT7-080") {
        ON_PLAY_GATE: PromptRef (
            "Play 1 Tamer with an inherited effect from your hand without paying the cost?",
                "手札から進化元効果を持つテイマーを1枚コストを支払わずに登場させる？",
                "從手牌不需耗費消耗值登場 1 張具備進化元效果的馴獸師？",
                "从手牌不支付费用登场 1 张具备进化源效果的驯兽师？",
        ),
        ON_DEL_GATE: PromptRef (
            "Play 1 Tamer from your trash without paying the cost?",
                "トラッシュからテイマーを1枚コストを支払わずに登場させる？",
                "從廢卡區不需耗費消耗值登場 1 張馴獸師？",
                "从废弃区不支付费用登场 1 张驯兽师？",
        ),
    }
    bt7_081("BT7-081") {
        GROUP_HYBRID_OR_TEN_WARRIORS: HeadingRef (
            "card with [Hybrid] or [Ten Warriors] in its traits",
                "特徴に「ハイブリッド体」か「十闘士」を持つカード",
                "擁有「混合體」或「十鬥士」特徵的卡片",
                "拥有“混合体”或“十斗士”特征的卡牌",
        ),
        GROUP_TAMER: HeadingRef (
            "Tamer card", "テイマーカード", "馴獸師卡", "驯兽师卡牌",
        ),
        REVEAL_PROMPT: PromptRef (
            "Add 1 [Hybrid]/[Ten Warriors]-trait card and 1 Tamer card among the revealed cards to your hand",
                "オープンしたカードから特徴に「ハイブリッド体」か「十闘士」を持つカード1枚とテイマーカード1枚を手札に加える",
                "從翻開的卡片中將 1 張擁有「混合體」或「十鬥士」特徵的卡片與 1 張馴獸師卡加入手牌",
                "从翻开的卡牌中将 1 张拥有“混合体”或“十斗士”特征的卡牌与 1 张驯兽师卡牌加入手牌",
        ),
    }
    bt7_082("BT7-082") {
        PLACE_GATE: PromptRef (
            "Place 1 [Sistermon Blanc] from your hand or trash under this Digimon (bottom) for ＜Recovery +1 (Deck)＞?",
                "手札かトラッシュから「シスタモン ブラン」を1枚このデジモンの進化元の一番下に置いて≪リカバリー+1《デッキ》≫する？",
                "從手牌或廢卡區將 1 張「修女獸 白」置於此數碼寶貝進化元最下面，發動《復活+1《卡組》》？",
                "从手牌或废弃区将 1 张“修女兽白”置于此数码宝贝进化源最下方，发动《恢复+1〈卡组〉》？",
        ),
        PLACE_PICK: PromptRef (
            "Choose the [Sistermon Blanc] to place at the bottom of this Digimon's digivolution cards",
                "このデジモンの進化元の1番下に置く「シスタモン ブラン」を選ぶ",
                "選擇要置於此數碼寶貝進化元最下面的「修女獸 白」",
                "选择要置于此数码宝贝进化源最下方的“修女兽白”",
        ),
        RETURN_PICK: PromptRef (
            "Choose 1 card with [Jesmon], [Huckmon], or [Sistermon] in its name (other than [Sistermon Blanc (Awakened)]) from your trash to return to your hand",
                "トラッシュから名称に「ジエスモン」か「ハックモン」か「シスタモン」を含むカード（「シスタモン ブラン（覚醒）」以外）を1枚手札に戻す",
                "從廢卡區選擇 1 張名稱包含「傑斯獸」或「哈克獸」或「修女獸」的卡片（「修女獸 白（覺醒）」除外）放回手牌",
                "从废弃区选择 1 张名称中包含“杰斯兽”或“哈克兽”或“修女兽”的卡牌（“修女兽白（觉醒）”除外）放回到手牌",
        ),
    }
    bt7_083("BT7-083") {
        PLACE_GATE: PromptRef (
            "Place 1 [Sistermon Ciel] from your hand or trash under this Digimon (bottom) to delete 1 opponent Digimon with play cost 5 or less?",
                "手札かトラッシュから「シスタモン ノワール」を1枚このデジモンの進化元の一番下に置いて、登場コスト5以下の相手のデジモンを1体消滅させる？",
                "從手牌或廢卡區將 1 張「修女獸 黑」置於此數碼寶貝進化元最下面，消滅 1 隻登場消耗值 5 以下的對方數碼寶貝？",
                "从手牌或废弃区将 1 张“修女兽黑”置于此数码宝贝进化源最下方，消灭 1 只登场费用不高于 5的对方数码宝贝？",
        ),
        PLACE_PICK: PromptRef (
            "Choose the [Sistermon Ciel] to place under this Digimon",
                "このデジモンの下に置く「シスタモン ノワール」を選ぶ",
                "選擇要置於此數碼寶貝下面的「修女獸 黑」",
                "选择要置于此数码宝贝下方的“修女兽黑”",
        ),
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with play cost 5 or less to delete",
                "消滅させる登場コスト5以下の相手のデジモンを1体選ぶ",
                "選擇要消滅的 1 隻登場消耗值 5 以下的對方數碼寶貝",
                "选择要消灭的 1 只登场费用不高于 5的对方数码宝贝",
        ),
        RETURN_PICK: PromptRef (
            "Choose 1 [Jesmon]/[Huckmon]/[Sistermon]-name card (other than [Sistermon Ciel (Awakened)]) from your trash to return to your hand",
                "トラッシュから名称に「ジエスモン」「ハックモン」「シスタモン」を含むカード（「シスタモン ノワール（覚醒）」以外）を1枚手札に戻す",
                "從廢卡區選擇 1 張名稱包含「傑斯獸」「哈克獸」「修女獸」的卡片（「修女獸 黑（覺醒）」以外）放回手牌",
                "从废弃区选择 1 张名称中包含“杰斯兽”“哈克兽”“修女兽”的卡牌（“修女兽黑（觉醒）”/“修女兽天蓝（觉醒）”以外）放回手牌",
        ),
    }
    bt7_084("BT7-084") {
        ON_DEL_GATE: PromptRef (
            "Play 1 level 5 or lower [Eosmon] from your hand without paying the cost?",
                "手札からLv.5以下の【エオスモン】を1枚コストを支払わずに登場させる？",
                "從手牌不需耗費消耗值登場 1 張Lv.5以下的「厄俄斯獸」？",
                "从手牌不支付费用登场 1 张等级不高于Lv.5的“厄俄斯兽”？",
        ),
    }
    bt7_085("BT7-085") {
        DIGIVOLVE_PICK: PromptRef (
            "Choose the [EmperorGreymon] in your hand to digivolve into",
                "進化先となる手札の「カイゼルグレイモン」を選ぶ",
                "選擇要進化成的我方手牌中的「凱撒暴龍獸」",
                "选择要进化成的我方手牌中的“恺撒暴龙兽”",
        ),
        PLACE_PICK: PromptRef (
            "Choose 5 [Hybrid] trait cards in your trash to place under this Tamer",
                "このテイマーの下に置く、トラッシュの特徴に「ハイブリッド体」を持つカードを5枚選ぶ",
                "選擇我方廢卡區中 5 張擁有「混合體」特徵的卡片置於此馴獸師下面",
                "选择我方的废弃区中 5 张拥有“混合体”特征的卡牌置于此驯兽师下方",
        ),
        MAIN_GATE: PromptRef (
            "Place 5 [Hybrid] trait cards from your trash under this Tamer to digivolve it into an [EmperorGreymon] in your hand for its digivolution cost as if this Tamer is a level 5 red Digimon?",
                "自分のトラッシュから、特徴に「ハイブリッド体」を持つカード5枚を好きな順番でこのテイマーの下に置いて、このテイマーを赤のLv.5のデジモンとして扱い手札の「カイゼルグレイモン」に進化コストを支払って進化する？",
                "從我方廢卡區中，將5張擁有「混合體」特徵的卡片依任意順序放置在此馴獸師下面，使此馴獸師作為紅色Lv.5的數碼寶貝耗費進化消耗值進化成手牌中的「凱撒暴龍獸」？",
                "从我方的废弃区中，将5张拥有“混合体”特征的卡牌自选顺序置于此驯兽师的下方，并将此驯兽师视为Lv.5的红色数码宝贝支付进化费用进化成手牌中的“恺撒暴龙兽”？",
        ),
    }
    bt7_086("BT7-086") {
        TRASH_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to trash 3 of its bottom digivolution cards",
                "進化元の下から3枚を破棄する相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝，廢除其最下面 3 張進化元",
                "选择 1 只对方数码宝贝，丢弃其最下方 3 张进化源",
        ),
        RESTRICT_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with no digivolution cards: it can't attack or block",
                "進化元を持たない相手のデジモンを1体選ぶ：アタックもブロックもできなくなる",
                "選擇 1 隻沒有進化元的對方數碼寶貝：使其無法攻擊或格擋",
                "选择 1 只没有进化源的对方数码宝贝：使其无法攻击或阻挡",
        ),
    }
    bt7_087("BT7-087") {
        MEMORY_GATE: PromptRef (
            "An effect added a card to your hand — gain 1 memory and make this Digimon unblockable this turn?",
                "効果で手札にカードが加わった：メモリー+1し、このデジモンをこのターン、ブロックされなくする？",
                "效果使卡片加入我方手牌：記憶體+1，並使此數碼寶貝這個回合不會遭到格擋？",
                "效果使卡牌加入我方的手牌：内存值+1，并使此数码宝贝本回合不会被阻挡？",
        ),
        MAIN_GATE: PromptRef (
            "Place 5 [Hybrid] trait cards from your hand under this Tamer to digivolve it into a [MagnaGarurumon] in your hand for its digivolution cost as if this Tamer is a level 5 blue Digimon?",
                "自分の手札から、特徴に「ハイブリッド体」を持つカード5枚を好きな順番でこのテイマーの下に置いて、このテイマーを青のLv.5のデジモンとして扱い手札の「マグナガルルモン」に進化コストを支払って進化する？",
                "從我方手牌中，將5張擁有「混合體」特徵的卡片依任意順序放置在此馴獸師下面，使此馴獸師作為藍色Lv.5的數碼寶貝耗費進化消耗值進化成手牌中的「鎧甲加魯魯獸」？",
                "从我方的手牌中，将5张拥有“混合体”特征的卡牌自选顺序置于此驯兽师的下方，并将此驯兽师视为Lv.5的蓝色数码宝贝支付进化费用进化成手牌中的“盔甲加鲁鲁兽”？",
        ),
        PLACE_PICK: PromptRef (
            "Choose 5 [Hybrid] trait cards in your hand to place under this Tamer",
                "このテイマーの下に置く、手札の特徴に「ハイブリッド体」を持つカードを5枚選ぶ",
                "選擇我方手牌中 5 張擁有「混合體」特徵的卡片置於此馴獸師下面",
                "选择我方的手牌中 5 张拥有“混合体”特征的卡牌置于此驯兽师的下方",
        ),
    }
    bt7_088("BT7-088") {
        SEARCH_PROMPT: PromptRef (
            "Add 1 [Hybrid]/[Ten Warriors] card from your security to your hand",
                "セキュリティから特徴に「ハイブリッド体」/「十闘士」を持つカードを1枚手札に加える",
                "從安全區將 1 張擁有「混合體」/「十鬥士」特徵的卡片加入手牌",
                "从安防区将 1 张拥有“混合体”/“十斗士”特征的卡牌加入手牌",
        ),
    }
    bt7_090("BT7-090") {
        ADD_PICK: PromptRef (
            "Choose a revealed [X-Antibody] card to add to your hand",
                "オープンした中から手札に加える特徴に「X抗体」を持つカードを1枚選ぶ",
                "從翻開的卡片中選擇 1 張擁有「X抗體」特徵的卡片加入手牌",
                "从翻开的卡牌中选择 1 张拥有“X抗体”特征的卡牌加入手牌",
        ),
    }
    bt7_092("BT7-092") {
        GRANT_PICK: PromptRef (
            "Choose 1 of your Digimon to gain ＜Security Attack +1＞ for the turn",
                "ターン終了まで≪セキュリティアタック+1≫を得る自分のデジモンを1体選ぶ",
                "選擇 1 隻我方數碼寶貝，獲得《安全區攻擊+1》直到回合結束",
                "选择 1 只我方数码宝贝，获得《安防攻击+1》直到回合结束",
        ),
        DELAY_GATE: PromptRef (
            "Trash [Flame Memory Boost!] in your battle area to gain 2 memory?",
                "バトルエリアの「フレイム・メモリーブースト！！」を破棄して、メモリー+2する？",
                "廢除戰鬥區的「火焰・記憶體提升‼」，記憶體+2？",
                "丢弃战斗区的“烈焰·内存值推进！！”，内存值+2？",
        ),
    }
    bt7_093("BT7-093") {
        HYBRID_PICK: PromptRef (
            "Choose 1 of your Digimon with [Hybrid] in its traits",
                "特徴に「ハイブリッド体」を持つ自分のデジモンを1体選ぶ",
                "選擇我方 1 隻擁有「混合體」特徵的數碼寶貝",
                "选择我方 1 只拥有“混合体”特征的数码宝贝",
        ),
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with DP ≤ the chosen Digimon's DP to delete",
                "選んだデジモンのDP以下の相手のデジモンを1体消滅させる",
                "選擇 1 隻 DP值低於等於所選數碼寶貝的對方數碼寶貝消滅",
                "选择 1 只 DP不高于所选数码宝贝DP的对方数码宝贝消灭",
        ),
        PLAY_TAKUYA_GATE: PromptRef (
            "Play 1 [Takuya Kanbara] from your hand or trash without paying its cost?",
                "手札かトラッシュから「神原拓也」を1枚コストを支払わずに登場させる？",
                "從手牌或廢卡區不需耗費消耗值登場 1 張「神原拓也」？",
                "从手牌或废弃区不支付费用登场 1 张「神原拓也」？",
        ),
    }
