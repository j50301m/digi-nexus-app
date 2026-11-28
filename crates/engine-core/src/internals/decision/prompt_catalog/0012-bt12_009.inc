    bt12_009("BT12-009") {
        TRASH_GATE: PromptRef (
            "Trash 1 [Hybrid] Digimon card from your hand to ＜Draw 2＞?",
                "手札の特徴に「ハイブリッド体」を持つデジモンカードを1枚破棄して、≪2ドロー≫する？",
                "從手牌廢除 1 張擁有「混合體」特徵的數碼寶貝卡以 《2抽》？",
                "从手牌丢弃 1 张拥有“混合体”特征的数码宝贝卡牌以 《抽2张卡》？",
        ),
        TRASH_PICK: PromptRef (
            "Choose a [Hybrid] Digimon card to trash from your hand",
                "手札から破棄する、特徴に「ハイブリッド体」を持つデジモンカードを1枚選ぶ",
                "選擇 1 張要從手牌廢除、擁有「混合體」特徵的數碼寶貝卡",
                "选择 1 张要从手牌丢弃、拥有“混合体”特征的数码宝贝卡牌",
        ),
    }
    bt12_010("BT12-010") {
        PLAY_GATE: PromptRef (
            "Play 1 [Takato Matsuki] from your hand without paying the cost?",
                "コストを支払わず、自分の手札から「松田啓人」を1枚登場させる？",
                "不需耗費消耗值，從我方手牌中登場 1 張「松田啟人」？",
                "不支付费用，从我方的手牌中登场 1 张“松田启人”？",
        ),
    }
    bt12_011("BT12-011") {
        PLAY_TAMER_GATE: PromptRef (
            "Play 1 [Taiki Kudo], [Yuu Amano], or [Tagiru Akashi] from your hand without paying the cost?",
                "コストを支払わず、手札から[工藤タイキ]・[天野ユウ]・[明石タギル]のいずれかを1枚登場させる？",
                "從我方手牌中，將1張「工藤大樹」或「天野悠」或「明石小進」不需耗費消耗值登場？",
                "从我方手牌中，不支付费用登场1张“工藤大器”或“天野悠”或“明石激”？",
        ),
        SAVE_FROM_TRASH_PICK: PromptRef (
            "Choose a Digimon card with ＜Save＞ in its text from your trash to place under a Tamer",
                "自分のテイマーの下に置く、≪セーブ≫の記述があるデジモンカードを自分のトラッシュから1枚選ぶ",
                "選擇要放置在我方馴獸師下面、有記載《儲存》的數碼寶貝卡（從我方廢卡區）",
                "选择要置于我方驯兽师下方、记述有《保存》的数码宝贝卡牌（从我方废弃区）",
        ),
        SAVE_FROM_TRASH_HOST: PromptRef (
            "Choose 1 of your Tamers to place the card under",
                "カードを下に置く自分のテイマーを1体選ぶ",
                "選擇我方1隻馴獸師，將卡片放置在其下面",
                "选择我方1张驯兽师，将卡牌置于其下方",
        ),
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with 4000 DP or less to delete",
                "DP4000以下の相手のデジモンを1体選んで消滅させる",
                "選擇1隻DP值4000以下的對方數碼寶貝消滅",
                "选择1只DP不高于4000的对方数码宝贝消灭",
        ),
    }
    bt12_012("BT12-012") {
        PLAY_FLAMEMON_GATE: PromptRef (
            "Play 1 [Flamemon] from your hand suspended without paying the cost?",
                "コストを支払わず、手札から[フレイモン]を1枚レスト状態で登場させる？",
                "不需耗費消耗值，從手牌以休息狀態登場 1 張「野火獸」？",
                "不支付费用，从手牌以休息状态登场 1 张“野火兽”？",
        ),
        PLAY_FLAMEMON_PICK: PromptRef (
            "Choose a [Flamemon] from your hand to play suspended",
                "レスト状態で登場させる[フレイモン]を手札から1枚選ぶ",
                "選擇要以休息狀態登場的「野火獸」（從手牌）",
                "选择要以休息状态登场的“野火兽”（从手牌）",
        ),
        PLAY_TAKUYA_GATE: PromptRef (
            "Play 1 [Takuya Kanbara] from your hand without paying the cost?",
                "コストを支払わず、手札から[神原拓也]を1枚登場させる？",
                "不需耗費消耗值，從手牌登場 1 張「神原拓也」？",
                "不支付费用，从手牌登场 1 张“神原拓也”？",
        ),
    }
    bt12_014("BT12-014") {
        DELETE_PICK: PromptRef (
            "Choose any number of your opponent's Digimon whose total DP is within the cap to delete",
                "合計DPが上限以下になるように相手のデジモンを好きな数選んで消滅させる",
                "選擇任意數量、DP值合計在上限以下的對方數碼寶貝消滅",
                "选择对方DP合计不高于上限的数码宝贝，消灭所有被选中的数码宝贝",
        ),
        DELETE_PICK_INH: PromptRef (
            "Choose 1 of your opponent's Digimon with 4000 DP or less to delete",
                "DP4000以下の相手のデジモンを1体選んで消滅させる",
                "選擇1隻DP值4000以下的對方數碼寶貝消滅",
                "选择1只DP不高于4000的对方数码宝贝消灭",
        ),
    }
    bt12_015("BT12-015") {
        HAND_MAIN_GATE: PromptRef (
            "Place 1 [Agunimon] and 1 [BurningGreymon] from your trash under 1 of your [Takuya Kanbara]s to digivolve it into this card as if that card is a level 4 red Digimon for the digivolution cost?",
                "トラッシュの「アグニモン」1枚と「ヴリトラモン」1枚を自分の「神原拓也」1体の下に置いて、そのテイマーを赤のLv.4のデジモンとして扱いこのカードに進化コストを支払って進化させる？",
                "將廢卡區的 1 張「火神獸」與 1 張「炎龍獸」置於我方 1 隻「神原拓也」下面，使該馴獸師作為紅色Lv.4數碼寶貝耗費進化消耗值進化成這張卡片？",
                "将废弃区的 1 张“火神兽”与 1 张“炎龙兽”置于我方 1 张“神原拓也”下方，并将该驯兽师视为Lv.4的红色数码宝贝，支付进化费用进化成此卡牌？",
        ),
        HOST_PICK: PromptRef (
            "Choose 1 of your [Takuya Kanbara]s to place [Agunimon] and [BurningGreymon] under and digivolve",
                "[アグニモン]と[ヴリトラモン]を下に置いて進化させる、自分の[神原拓也]を1体選ぶ",
                "選擇要將「火神獸」與「炎龍獸」置於其下並進化的我方「神原拓也」",
                "选择要将“火神兽”与“炎龙兽”置于其下并进化的我方“神原拓也”",
        ),
        RETURN_PICK: PromptRef (
            "Choose 1 [Takuya Kanbara] in your trash to return to your hand",
                "手札に戻すトラッシュの[神原拓也]を1枚選ぶ",
                "選擇要從廢卡區放回手牌的「神原拓也」",
                "选择要从废弃区放回到手牌的“神原拓也”",
        ),
    }
    bt12_016("BT12-016") {
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with 4000 DP or less to delete",
                "DP4000以下の相手のデジモンを1体選んで消滅させる",
                "選擇 1 隻 DP值4000以下的對方數碼寶貝消滅",
                "选择 1 只 DP不高于4000的对方数码宝贝消灭",
        ),
        DIGIVOLVE_PICK: PromptRef (
            "Choose the level 6 Digimon card with [Gallantmon] in its name in your hand to digivolve into (digivolution cost -1)",
                "進化先となる手札の名称に「デュークモン」を含むLv.6のデジモンカードを1枚選ぶ（支払う進化コスト-1）",
                "選擇要進化成的手牌中名稱包含「紅蓮騎士獸」Lv.6的數碼寶貝卡（耗費進化消耗值-1）",
                "选择要进化成的手牌中名称中包含“公爵兽”的Lv.6数码宝贝卡牌（需支付的进化费用-1）",
        ),
    }
    bt12_017("BT12-017") {
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to delete",
                "消滅させる相手のデジモンを1体選ぶ",
                "選擇要消滅的 1 隻對方數碼寶貝",
                "选择要消灭的 1 只对方数码宝贝",
        ),
        PLAY_TAKUYA_GATE: PromptRef (
            "Play 1 [Takuya Kanbara] from your hand or trash without paying its cost?",
                "手札かトラッシュから「神原拓也」を1枚コストを支払わず登場させる？",
                "從我方手牌或廢卡區中，將1張「神原拓也」不需耗費消耗值登場？",
                "从我方手牌或废弃区中，不支付费用登场1张“神原拓也”？",
        ),
    }
    bt12_018("BT12-018") {
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with 6000 DP or less to delete",
                "DP6000以下の相手のデジモンを1体消滅させる",
                "選擇要消滅的 1 隻 DP值6000 以下的對方數碼寶貝",
                "选择要消灭的 1 只 DP不高于6000 的对方数码宝贝",
        ),
    }
    bt12_019("BT12-019") {
        TRASH_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to trash its bottom digivolution card",
                "進化元を下から1枚破棄する相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝，從其進化元卡最下面廢除1張",
                "选择 1 只对方数码宝贝，丢弃其最下方的1张进化源",
        ),
    }
    bt12_021("BT12-021") {
        GROUP_IMPERIALDRAMON_OR_FREE: HeadingRef (
            "Digimon card with [Imperialdramon] in its name or the [Free] trait",
                "名称に「インペリアルドラモン」を含むか特徴に「フリー」を持つデジモンカード",
                "名稱包含「帝皇龍甲獸」或擁有「自由種」特徵的數碼寶貝卡",
                "名称中包含“帝皇龙甲兽”或拥有“自由”特征的数码宝贝卡牌",
        ),
        GROUP_DAVIS_TAMER: HeadingRef (
            "Tamer card with [Davis Motomiya] in its name",
                "名称に「本宮大輔」を含むテイマーカード",
                "名稱包含「本宮大輔」的馴獸師卡",
                "名称中包含“本宫大辅”的驯兽师卡牌",
        ),
        REVEAL_PROMPT: PromptRef (
            "Add 1 revealed Digimon card with [Imperialdramon] in its name or the [Free] trait and 1 revealed Tamer card with [Davis Motomiya] in its name to your hand",
                "オープンしたカードから名称に「インペリアルドラモン」を含むか特徴に「フリー」を持つデジモンカードと名称に「本宮大輔」を含むテイマーカード1枚ずつを手札に加える",
                "從翻開的卡片中將名稱包含「帝皇龍甲獸」或擁有「自由種」特徵的數碼寶貝卡和名稱包含「本宮大輔」的馴獸師卡各1張加入手牌",
                "从翻开的卡牌中将1张名称中包含“帝皇龙甲兽”或拥有“自由”特征的数码宝贝卡牌和1张名称中包含“本宫大辅”的驯兽师卡牌加入手牌",
        ),
    }
    bt12_023("BT12-023") {
        TRASH_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to trash its bottom digivolution card",
                "進化元の一番下を破棄する相手のデジモンを1体選ぶ",
                "選擇1隻對方數碼寶貝，廢除其最下面1張進化元卡",
                "选择1只对方数码宝贝，丢弃其最下方1张进化源",
        ),
    }
    bt12_024("BT12-024") {
        COST_GATE: PromptRef (
            "Place 1 blue level 3 Digimon card from your hand as the bottom digivolution card of 1 of your blue Digimon to give this Digimon ＜Jamming＞ for the turn?",
                "手札の青のLv.3デジモンカード1枚を青の自分のデジモン1体の進化元の一番下に置き、このターンの間、このデジモンに≪ジャミング≫を与える？",
                "將手牌的1張藍色Lv.3數碼寶貝卡放置在我方1隻藍色數碼寶貝的進化元最下面，使此數碼寶貝這個回合獲得《干擾》？",
                "将手牌的1张Lv.3蓝色数码宝贝卡牌置于我方1只蓝色数码宝贝的进化源最下方，使此数码宝贝在本回合获得《干扰》？",
        ),
        HAND_PICK: PromptRef (
            "Choose a blue level 3 Digimon in your hand to place as a bottom digivolution card",
                "進化元の一番下に置く手札の青のLv.3デジモンを1枚選ぶ",
                "選擇要作為最下面的進化元置入的 1 張手牌藍色 Lv.3 數碼寶貝",
                "选择要作为最下方的进化源置入的 1 张手牌蓝色 Lv.3 数码宝贝",
        ),
        HOST_PICK: PromptRef (
            "Choose which of your blue Digimon to place it under",
                "下に置く先の自分の青のデジモンを1体選ぶ",
                "選擇要置於其下面的我方藍色數碼寶貝",
                "选择要置于其下方的我方蓝色数码宝贝",
        ),
    }
    bt12_025("BT12-025") {
        PLAY_GATE: PromptRef (
            "Play 1 blue level 3 Digimon card from one of your blue Digimon's digivolution cards without paying the cost?",
                "青の自分のデジモンの進化元から青のLv.3のデジモンカードを1枚コストを支払わず登場させる？",
                "從我方藍色數碼寶貝的進化元中將 1 張藍色Lv.3數碼寶貝卡不需耗費消耗值登場？",
                "从我方蓝色数码宝贝的进化源中将 1 张Lv.3的蓝色数码宝贝卡牌不支付费用登场？",
        ),
        PLAY_PICK: PromptRef (
            "Choose a blue level 3 Digimon card from one of your blue Digimon's digivolution cards to play without paying the cost",
                "コストを支払わずに登場させる、青の自分のデジモンの進化元の青のLv.3のデジモンカードを1枚選ぶ",
                "選擇要不需耗費消耗值登場的我方藍色數碼寶貝進化元中的 1 張藍色Lv.3數碼寶貝卡",
                "选择要不支付费用登场的我方蓝色数码宝贝进化源中的 1 张Lv.3的蓝色数码宝贝卡牌",
        ),
    }
    bt12_026("BT12-026") {
        PLACE_GATE: PromptRef (
            "Place 1 blue level 5 or lower Digimon card from your hand as this Digimon's bottom digivolution card, to trash the bottom 2 digivolution cards of 2 of your opponent's Digimon?",
                "手札の青のLv.5以下のデジモンカードを1枚このデジモンの進化元の下に置き、相手のデジモン2体の進化元を下から2枚破棄する？",
                "將我方手牌中1張藍色Lv.5以下的數碼寶貝卡放置到此數碼寶貝的進化元下面，並從最下面各廢除對方2隻數碼寶貝的進化元卡2張？",
                "将我方手牌中1张等级不高于Lv.5的蓝色数码宝贝卡牌置于此数码宝贝的进化源最下方，并丢弃对方2只数码宝贝最下方的2张进化源？",
        ),
        HAND_PICK: PromptRef (
            "Choose a blue level 5 or lower Digimon card in your hand to place under this Digimon as its bottom digivolution card",
                "このデジモンの進化元の下に置く手札の青のLv.5以下のデジモンカードを1枚選ぶ",
                "選擇要放置到此數碼寶貝進化元下面的我方手牌中1張藍色Lv.5以下的數碼寶貝卡",
                "选择要置于此数码宝贝进化源最下方的我方手牌中1张等级不高于Lv.5的蓝色数码宝贝卡牌",
        ),
        TRASH_PICK: PromptRef (
            "Choose 2 of your opponent's Digimon to trash their bottom 2 digivolution cards",
                "進化元を下から2枚破棄する相手のデジモンを2体選ぶ",
                "選擇2隻對方數碼寶貝，各廢除其最下面2張進化元卡",
                "选择2只对方数码宝贝，各丢弃其最下方2张进化源",
        ),
    }
    bt12_027("BT12-027") {
        PLACE_GATE: PromptRef (
            "Place 1 of your other blue Digimon as this Digimon's bottom digivolution card, to gain 2 memory?",
                "他の青の自分のデジモン1体をこのデジモンの進化元の下に置き、メモリー+2？",
                "將我方 1 隻其他的藍色數碼寶貝置於此數碼寶貝的進化元最下面，記憶體+2？",
                "将我方另 1 只蓝色数码宝贝置于此数码宝贝的进化源最下方，内存值+2？",
        ),
        PLACE_PICK: PromptRef (
            "Choose 1 of your other blue Digimon to place as the bottom digivolution card (then +2 memory)",
                "一番下の進化元として置く自分の他の青のデジモンを1体選ぶ（その後メモリー+2）",
                "選擇 1 隻我方其他藍色數碼寶貝作為最下面的進化元置入（之後 記憶體+2）",
                "选择 1 只我方其他蓝色数码宝贝作为最下方的进化源置入（之后内存值+2）",
        ),
    }
    bt12_028("BT12-028") {
        CANT_ATTACK_PICK: PromptRef (
            "Choose 2 of your opponent's Digimon with no digivolution cards (they can't attack until the end of your opponent's next turn)",
                "進化元のない相手のデジモンを2体選ぶ（次の相手のターン終了までアタックできなくなる）",
                "選擇 2 隻沒有進化元的對方數碼寶貝（其在下一個對方回合結束前無法攻擊）",
                "选择 2 只没有进化源的对方数码宝贝（其直到下个对方的回合结束为止无法攻击）",
        ),
    }
    bt12_029("BT12-029") {
        UNSUSPEND_PICK: PromptRef (
            "Choose this Digimon or 1 of your blue Tamers to unsuspend",
                "アクティブにするこのデジモンか自分の青のテイマーを1つ選ぶ",
                "選擇此數碼寶貝或我方1隻藍色馴獸師置為活動狀態",
                "选择此数码宝贝或我方1张蓝色驯兽师转换为活跃状态",
        ),
        RETURN_PICK: PromptRef (
            "Choose 1 of your opponent's lowest-level Digimon to return to its owner's hand",
                "手札に戻すLv.が最も低い相手のデジモンを1体選ぶ",
                "選擇要放回其持有者手牌的1隻Lv.最低的對方數碼寶貝",
                "选择要放回到其持有者手牌中的1只Lv.最低的对方数码宝贝",
        ),
    }
    bt12_030("BT12-030") {
        SUSPEND_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to suspend",
                "レストさせる相手のデジモンを1体選ぶ",
                "選擇要使其休息的 1 隻對方數碼寶貝",
                "选择要转换为休息状态的 1 只对方数码宝贝",
        ),
        DV_GATE: PromptRef (
            "Digivolve this Digimon into a Digimon card with [Imperialdramon] in its name in your hand with the digivolution cost reduced by 2?",
                "このデジモンを手札の名称に「インペリアルドラモン」を含むデジモンカードに、支払う進化コストを2減らして進化させる？",
                "使此數碼寶貝進化成手牌中名稱包含「帝皇龍甲獸」的數碼寶貝卡，需耗費的進化消耗值減少2？",
                "将此数码宝贝进化成手牌中名称中包含“帝皇龙甲兽”的数码宝贝卡牌，需支付的进化费用减少2？",
        ),
        DV_TARGET: PromptRef (
            "Choose the Digimon card with [Imperialdramon] in its name in your hand to digivolve into",
                "進化先となる手札の名称に「インペリアルドラモン」を含むデジモンカードを1枚選ぶ",
                "選擇要進化成的手牌中名稱包含「帝皇龍甲獸」的數碼寶貝卡",
                "选择要进化成的手牌中名称中包含“帝皇龙甲兽”的数码宝贝卡牌",
        ),
    }
    bt12_031("BT12-031") {
        RETURN_PICK: PromptRef (
            "Choose 1 of your opponent's suspended Digimon to return to its owner's hand",
                "手札に戻す相手のレスト状態のデジモンを1体選ぶ",
                "選擇要放回其持有者手牌的 1 隻對方休息狀態的數碼寶貝",
                "选择要放回到其持有者手牌中的 1 只对方处于休息状态的数码宝贝",
        ),
        MODE_PICK: PromptRef (
            "Choose: return 1 suspended opponent Digimon to hand, OR (by returning 1 [Imperialdramon: Dragon Mode] from this Digimon's digivolution cards to its owner's hand) deck-bottom ALL suspended opponent Digimon",
                "選ぶ：相手のレスト状態のデジモン1体を手札に戻す、または（このデジモンの進化元の「インペリアルドラモン:ドラゴンモード」1枚を手札に戻して）相手のレスト状態のデジモン全てをデッキの下に戻す",
                "選擇：將 1 隻對方休息狀態的數碼寶貝放回手牌，或（將此數碼寶貝進化元中 1 張「帝皇龍甲獸：龍型態」放回手牌）將對方休息狀態的數碼寶貝全數放回卡組下面",
                "选择：将 1 只对方处于休息状态的数码宝贝放回到其手牌中，或（将此数码宝贝进化源中 1 张“帝皇龙甲兽：龙形态”放回到手牌中）将对方所有处于休息状态的数码宝贝放回到其卡组最下方",
        ),
        MODE_RETURN_ONE: PromptRef (
            "Return 1 suspended opponent Digimon to its owner's hand",
                "レスト状態の相手のデジモン1体を手札に戻す",
                "將1隻對方休息狀態的數碼寶貝放回手牌",
                "将1只对方处于休息状态的数码宝贝放回到其手牌中",
        ),
        MODE_DECK_BOTTOM_ALL: PromptRef (
            "Return 1 [Imperialdramon: Dragon Mode] from this Digimon's digivolution cards to its owner's hand to instead place ALL suspended opponent Digimon at the bottom of their owners' decks",
                "このデジモンの進化元の「インペリアルドラモン:ドラゴンモード」1枚を手札に戻して、代わりに、レスト状態の相手のデジモン全てをデッキの下に戻す",
                "將此數碼寶貝進化元中 1 張「帝皇龍甲獸：龍型態」放回手牌，則替換成將對方休息狀態的數碼寶貝全數放回卡組下面",
                "将此数码宝贝进化源中 1 张“帝皇龙甲兽：龙形态”放回到手牌中，并改为将对方所有处于休息状态的数码宝贝放回到其卡组最下方",
        ),
        ALT_COST_PICK: PromptRef (
            "Choose the [Imperialdramon: Dragon Mode] digivolution card to return to its owner's hand",
                "手札に戻す、このデジモンの進化元の「インペリアルドラモン:ドラゴンモード」を1枚選ぶ",
                "選擇要放回手牌的此數碼寶貝進化元中的「帝皇龍甲獸：龍型態」",
                "选择要放回到手牌中的此数码宝贝进化源中的“帝皇龙甲兽：龙形态”",
        ),
    }
    bt12_032("BT12-032") {
        PLAY_UNDER_GATE: PromptRef (
            "Play 1 blue Digimon card with the [Hybrid] trait, or with [Aqua] or [Sea Animal] in one of its traits, from 1 of your blue Digimon's digivolution cards without paying the cost?",
                "青の自分のデジモンの進化元から、特徴に「ハイブリッド体」か「水棲」を含む青のデジモンカード1枚をコストを支払わず登場させる？",
                "從我方藍色數碼寶貝的進化元中，將1張含有「混合體」或「水棲」特徵的藍色數碼寶貝卡不需耗費消耗值登場？",
                "从我方蓝色数码宝贝的进化源中，不支付费用登场1张特征中包含“混合体”或“水栖”的蓝色数码宝贝卡牌？",
        ),
        PLAY_UNDER_PICK: PromptRef (
            "Choose the digivolution card to play",
                "登場させる進化元を1枚選ぶ",
                "選擇要登場的進化元",
                "选择要登场的进化源",
        ),
        PLAY_HAND_GATE: PromptRef (
            "Play 1 blue level 4 or lower Digimon card with the [Hybrid] trait from your hand without paying its cost?",
                "自分の手札から、特徴に「ハイブリッド体」を持つ青のLv.4以下のデジモンカード1枚をコストを支払わず登場させる？",
                "從我方手牌中，將1張擁有「混合體」特徵的藍色Lv.4以下數碼寶貝卡不需耗費消耗值登場？",
                "从我方手牌中，不支付费用登场1张拥有“混合体”特征且等级不高于Lv.4的蓝色数码宝贝卡牌？",
        ),
    }
    bt12_034("BT12-034") {
        GROUP_GREYMON: HeadingRef (
            "Digimon card with [Greymon] in its name",
                "名称に「グレイモン」を含むデジモンカード",
                "名稱包含「暴龍獸」的數碼寶貝卡",
                "名称中包含“暴龙兽”的数码宝贝卡牌",
        ),
        GROUP_MARCUS: HeadingRef (
            "[Marcus Damon]", "「大門大」", "「大門大」", "“大门大”",
        ),
        ADD_GREYMON_PROMPT: PromptRef (
            "Add 1 revealed Digimon card with [Greymon] in its name to your hand",
                "オープンしたカードから、名称に「グレイモン」を含むデジモンカードを1枚手札に加える",
                "從翻開的卡片中將 1 張名稱包含「暴龍獸」的數碼寶貝卡加入手牌",
                "从翻开的卡牌中将 1 张名称中包含“暴龙兽”的数码宝贝卡牌加入手牌",
        ),
        ADD_MARCUS_PROMPT: PromptRef (
            "Add 1 revealed [Marcus Damon] to your hand",
                "オープンしたカードから、「大門大」を1枚手札に加える",
                "從翻開的卡片中將 1 張「大門大」加入手牌",
                "从翻开的卡牌中将 1 张“大门大”加入手牌",
        ),
        DEBUFF_PROMPT: PromptRef (
            "Choose 1 of your opponent's Digimon to get -2000 DP for the turn",
                "このターンの間、DP-2000する相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝，這個回合DP值-2000",
                "选择 1 只对方数码宝贝，本回合DP-2000",
        ),
    }
    bt12_035("BT12-035") {
        MINUS_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to get -2000 DP for the turn",
                "このターンの間、DP-2000する相手のデジモンを1体選ぶ",
                "選擇1隻對方數碼寶貝，這個回合DP值-2000",
                "选择 1 只对方数码宝贝，本回合 -2000 DP",
        ),
    }
    bt12_037("BT12-037") {
        PLAY_REVEALED_PICK: PromptRef (
            "Choose 1 revealed [Airu Suzaki], [Ren Tobari], or [Ryoma Mogami] to play without paying its cost (or decline)",
                "オープンした「洲崎アイル」か「戸張レン」か「最上リョウマ」1枚をコストを支払わずに登場させる（しなくてもよい）",
                "選擇翻開的1張「州崎愛琉」或「戶張蓮」或「最上龍馬」不需耗費消耗值登場（可不選）",
                "选择翻开的1张“洲崎爱瑠”或“户张莲”或“最上龙马”不支付费用登场（可不选）",
        ),
        SAVE_TRASH_PICK: PromptRef (
            "Choose 1 Digimon card with ＜Save＞ in its text in your trash to place under 1 of your Tamers",
                "自分のテイマーの下に置く、自分のトラッシュの≪セーブ≫の記述があるデジモンカードを1枚選ぶ",
                "選擇要放置在我方 1 隻馴獸師下面的我方廢卡區中有記載《儲存》的數碼寶貝卡",
                "选择要置于我方 1 张驯兽师下方的我方废弃区中记述有《保存》的数码宝贝卡牌",
        ),
        SAVE_TRASH_TAMER_PICK: PromptRef (
            "Choose 1 of your Tamers to place the Digimon card with ＜Save＞ in its text under",
                "≪セーブ≫の記述があるデジモンカードを下に置く自分のテイマーを1体選ぶ",
                "選擇要將有記載《儲存》的數碼寶貝卡放置在其下面的我方馴獸師",
                "选择要将记述有《保存》的数码宝贝卡牌置于其下方的我方驯兽师",
        ),
        MINUS_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to get -2000 DP for the turn",
                "このターンの間、DP-2000する相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝，這個回合DP值-2000",
                "选择 1 只对方数码宝贝，本回合DP-2000",
        ),
    }
    bt12_038("BT12-038") {
        PLAY_MARCUS_GATE: PromptRef (
            "Play 1 [Marcus Damon] from your hand without paying its cost?",
                "手札の「大門大」を1枚コストを支払わず登場させる？",
                "從我方手牌中，將1張「大門大」不需耗費消耗值登場？",
                "从我方手牌中，不支付费用登场1张“大门大”？",
        ),
        DEBUFF_PROMPT: PromptRef (
            "Choose 1 of your opponent's Digimon to get -2000 DP for the turn",
                "ターンの間、DP-2000する相手のデジモンを1体選ぶ",
                "選擇1隻對方數碼寶貝，這個回合DP值-2000",
                "选择 1 只对方数码宝贝，本回合 -2000 DP",
        ),
    }
    bt12_039("BT12-039") {
        SECA_MINUS_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to gain ＜Security Attack -1＞ until the end of their next turn",
                "次の相手のターン終了まで≪セキュリティアタック-1≫を得る相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝，至下一個對方回合結束獲得《安全區攻擊-1》",
                "选择 1 只对方数码宝贝，至下个对方的回合结束获得《安防攻击-1》",
        ),
    }
    bt12_040("BT12-040") {
        SECA_MINUS_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to gain ＜Security Attack -1＞ until the end of your opponent's next turn",
                "次の相手のターン終了まで≪セキュリティアタック-1≫を得る相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝，在下一個對方回合結束前獲得《安全區攻擊-1》",
                "选择 1 只对方数码宝贝，直到下个对方的回合结束为止获得《安防攻击-1》",
        ),
    }
    bt12_041("BT12-041") {
        MINUS3000_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to get -3000 DP for the turn",
                "このターンの間、DP-3000する相手のデジモンを1体選ぶ",
                "選擇1隻對方數碼寶貝，這個回合DP值-3000",
                "选择 1 只对方数码宝贝，本回合 -3000 DP",
        ),
        MINUS2000_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to get -2000 DP for the turn",
                "このターンの間、DP-2000する相手のデジモンを1体選ぶ",
                "選擇1隻對方數碼寶貝，這個回合DP值-2000",
                "选择 1 只对方数码宝贝，本回合 -2000 DP",
        ),
    }
    bt12_043("BT12-043") {
        DEBUFF_PROMPT: PromptRef (
            "Choose 1 of your opponent's Digimon — it and all your opponent's Security Digimon get -3000 DP for the turn per yellow and/or red Tamer you have in play",
                "このターンの間、黄か赤の自分のテイマー1体ごとに、相手のデジモン1体と相手のセキュリティデジモン全てをDP-3000する。対象の相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝：這個回合，我方每有 1 隻黃色或紅色馴獸師，該數碼寶貝與對方安全區的數碼寶貝全體DP值-3000",
                "选择 1 只对方数码宝贝：本回合，我方场上每存在 1 张黄色或红色驯兽师，该数码宝贝与对方所有安防数码宝贝的DP-3000",
        ),
    }
    bt12_044("BT12-044") {
        SEC_DOWN_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to give ＜Security Attack -2＞",
                "≪セキュリティアタック-2≫を与える相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝賦予《安全區攻擊-2》",
                "选择 1 只对方数码宝贝赋予《安防攻击-2》",
        ),
    }
    bt12_047("BT12-047") {
        GROUP_IMPERIAL_FREE: HeadingRef (
            "Digimon card with [Imperialdramon] in its name or the [Free] trait",
                "名称に「インペリアルドラモン」を含むか特徴に「フリー」を持つデジモンカード",
                "名稱包含「帝皇龍甲獸」或擁有「自由種」特徵的數碼寶貝卡",
                "名称中包含“帝皇龙甲兽”或拥有“自由”特征的数码宝贝卡牌",
        ),
        GROUP_KEN_TAMER: HeadingRef (
            "Tamer card with [Ken Ichijoji] in its name",
                "名称に「一乗寺賢」を含むテイマーカード",
                "名稱包含「一乘寺賢」的馴獸師卡",
                "名称中包含“一乘寺贤”的驯兽师卡牌",
        ),
        ADD_FREE_PROMPT: PromptRef (
            "Add 1 revealed Digimon card with [Imperialdramon] in its name or the [Free] trait to your hand",
                "オープンしたカードから、名称に「インペリアルドラモン」を含むか特徴に「フリー」を持つデジモンカードを1枚手札に加える",
                "從翻開的卡片中將1張名稱包含「帝皇龍甲獸」或擁有「自由種」特徵的數碼寶貝卡加入手牌",
                "从翻开的卡牌中将1张名称中包含“帝皇龙甲兽”或拥有“自由”特征的数码宝贝卡牌加入手牌",
        ),
        ADD_KEN_PROMPT: PromptRef (
            "Add 1 revealed Tamer card with [Ken Ichijoji] in its name to your hand",
                "オープンしたカードから、名称に「一乗寺賢」を含むテイマーカードを1枚手札に加える",
                "從翻開的卡片中將1張名稱包含「一乘寺賢」的馴獸師卡加入手牌",
                "从翻开的卡牌中将1张名称中包含“一乘寺贤”的驯兽师卡牌加入手牌",
        ),
    }
    bt12_048("BT12-048") {
        REVEAL_TAMERS_PICK: PromptRef (
            "Reveal up to 3 Tamer cards in your hand to place at the bottom of your deck in any order (＜Draw 1＞ for each)",
                "手札のテイマーカードを3枚までオープンし、全てを好きな順番でデッキの下に戻す（戻した1枚ごとに≪1ドロー≫）",
                "公開至多 3 張手牌中的馴獸師卡，全數依任意順序放回卡組下面（每放回1張《1抽》）",
                "翻开最多 3 张手牌中的驯兽师卡牌，将其全数自选顺序放回到卡组最下方（每放回1张《抽1张卡》）",
        ),
    }
    bt12_051("BT12-051") {
        PLAY_TAMER_GATE: PromptRef (
            "Play 1 [Airu Suzaki], [Ren Tobari], or [Ryoma Mogami] from your hand without paying the cost?",
                "手札の[洲崎アイル]、[戸張レン]、[最上リョウマ]を1枚コストを支払わず登場させる？",
                "從手牌不需耗費消耗值登場 1 張「州崎愛琉」、「戶張蓮」或「最上龍馬」？",
                "从手牌不支付费用登场 1 张“洲崎爱瑠”、“户张莲”或“最上龙马”？",
        ),
        SAVE_TRASH_PICK: PromptRef (
            "Choose 1 Digimon with ＜Save＞ in its text in your trash to place under 1 of your Tamers",
                "自分のテイマーの下に置く、トラッシュの≪セーブ≫の記述があるデジモンを1枚選ぶ",
                "選擇要置於我方 1 隻馴獸師下面、廢卡區中有記載《儲存》的數碼寶貝",
                "选择要置于我方 1 张驯兽师下方、废弃区中记述有《保存》的数码宝贝",
        ),
        SAVE_TRASH_TAMER_PICK: PromptRef (
            "Choose 1 of your Tamers to place the Digimon with ＜Save＞ in its text under",
                "≪セーブ≫の記述があるデジモンを下に置く自分のテイマーを1体選ぶ",
                "選擇要將有記載《儲存》的數碼寶貝置於其下面的我方馴獸師",
                "选择要将记述有《保存》的数码宝贝置于其下方的我方驯兽师",
        ),
    }
    bt12_054("BT12-054") {
        PLAY_PICK: PromptRef (
            "Choose up to 2 [Yakiimon] and/or [Potamon] in your hand to play without paying their costs",
                "コストを支払わず登場させる、手札の「ヤキイモン」か「ポテモン」を2枚まで選ぶ",
                "選擇至多 2 張手牌中的「烤地瓜獸」或「薯條獸」不需耗費消耗值登場",
                "选择最多 2 张手牌中的“烤薯兽”或“薯条兽”不支付费用登场",
        ),
    }
    bt12_055("BT12-055") {
        SUSPEND_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to suspend",
                "レストさせる相手のデジモンを1体選ぶ",
                "選擇要使其休息的 1 隻對方數碼寶貝",
                "选择要转换为休息状态的 1 只对方数码宝贝",
        ),
    }
    bt12_056("BT12-056") {
        SUSPEND_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to suspend",
                "レストさせる相手のデジモンを1体選ぶ",
                "選擇要使其休息的 1 隻對方數碼寶貝",
                "选择要转换为休息状态的 1 只对方数码宝贝",
        ),
    }
    bt12_057("BT12-057") {
        ATK_SUSPEND_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon or Tamers to suspend",
                "レストさせる相手のデジモンかテイマーを1体選ぶ",
                "選擇要使其休息的 1 隻對方數碼寶貝或馴獸師",
                "选择要转换为休息状态的 1 只对方数码宝贝或 1 张对方驯兽师",
        ),
    }
    bt12_059("BT12-059") {
        GROUP_GREYMON_OMNIMON: HeadingRef (
            "Digimon card with [Greymon] or [Omnimon] in its name",
                "名称に「グレイモン」か「オメガモン」を含むデジモンカード",
                "名稱包含「暴龍獸」或「奧米加獸」的數碼寶貝卡",
                "名称中包含“暴龙兽”或“奥米加兽”的数码宝贝卡牌",
        ),
        GROUP_TAI_KAMIYA: HeadingRef (
            "Tamer card with [Tai Kamiya] in its name",
                "名称に「八神太一」を含むテイマーカード",
                "名稱包含「八神太一」的馴獸師卡",
                "名称中包含“八神太一”的驯兽师卡牌",
        ),
        ADD_PICK: PromptRef (
            "Add 1 Digimon card with [Greymon] or [Omnimon] in its name and 1 Tamer card with [Tai Kamiya] in its name to your hand (add as many as possible)",
                "名称に「グレイモン」か「オメガモン」を含むデジモンカードと名称に「八神太一」を含むテイマーカードを1枚ずつ手札に加える（できる限り加える）",
                "將1張名稱包含「暴龍獸」或「奧米加獸」的數碼寶貝卡與1張名稱包含「八神太一」的馴獸師卡加入手牌（盡量加入）",
                "将1张名称中包含“暴龙兽”或“奥米加兽”的数码宝贝卡牌与1张名称中包含“八神太一”的驯兽师卡牌加入手牌（尽量加入）",
        ),
    }
    bt12_062("BT12-062") {
        PLAY_TAI_GATE: PromptRef (
            "Play 1 Tamer card with [Tai Kamiya] in its name from your hand without paying the cost?",
                "自分の手札の名称に「八神太一」を含むテイマーカード1枚をコストを支払わず登場させる？",
                "從我方手牌中，將1張名稱包含「八神太一」的馴獸師卡不需耗費消耗值登場？",
                "从我方手牌中，不支付费用登场1张名称中包含“八神太一”的驯兽师卡牌？",
        ),
    }
    bt12_063("BT12-063") {
        PLAY_REVEALED_PICK: PromptRef (
            "Choose a revealed Tamer to play without paying its cost (or decline)",
                "オープンしたテイマーを1枚コストを支払わず登場させる（しなくてもよい）",
                "選擇翻開的1張馴獸師不需耗費消耗值登場（可不選）",
                "选择翻开的1张驯兽师不支付费用登场（可不选）",
        ),
        SAVE_TRASH_PICK: PromptRef (
            "Choose 1 Digimon with ＜Save＞ in its text in your trash to place under 1 of your Tamers",
                "自分のテイマーの下に置く、トラッシュの≪セーブ≫の記述があるデジモンを1枚選ぶ",
                "選擇要置於我方 1 隻馴獸師下面、廢卡區中有記載《儲存》的數碼寶貝",
                "选择要置于我方 1 张驯兽师下方、废弃区中记述有《保存》的数码宝贝",
        ),
        SAVE_TRASH_TAMER_PICK: PromptRef (
            "Choose 1 of your Tamers to place the Digimon with ＜Save＞ in its text under",
                "≪セーブ≫の記述があるデジモンを下に置く自分のテイマーを1体選ぶ",
                "選擇要將有記載《儲存》的數碼寶貝置於其下面的我方馴獸師",
                "选择要将记述有《保存》的数码宝贝置于其下方的我方驯兽师",
        ),
    }
    bt12_064("BT12-064") {
        DEDIGIVOLVE_PICK: PromptRef (
            "Choose 1 of your opponent's level 5 or lower Digimon to ＜De-Digivolve 1＞ (add 1 to the maximum level for every 2 cards in this Digimon's digivolution cards)",
                "≪退化1≫するLv.5以下の相手のデジモンを1体選ぶ（このデジモンの進化元2枚ごとに選べるLv.+1）",
                "選擇要進行《退化1》的 1 隻對方Lv.5以下的數碼寶貝（此數碼寶貝每有2張進化元卡，可選擇的Lv.+1）",
                "选择要进行《退化1》的 1 只对方等级不高于Lv.5的数码宝贝（此数码宝贝每持有2张进化源，可以选择的Lv.+1）",
        ),
        SAVE_TRASH_PICK: PromptRef (
            "Choose 1 Digimon card with ＜Save＞ in its text in your trash to place under 1 of your Tamers",
                "自分のテイマーの下に置く、自分のトラッシュの≪セーブ≫の記述があるデジモンカードを1枚選ぶ",
                "選擇要放置在我方 1 隻馴獸師下面的我方廢卡區中有記載《儲存》的數碼寶貝卡",
                "选择要置于我方 1 张驯兽师下方的我方废弃区中记述有《保存》的数码宝贝卡牌",
        ),
        SAVE_TRASH_TAMER_PICK: PromptRef (
            "Choose 1 of your Tamers to place the Digimon card with ＜Save＞ in its text under",
                "≪セーブ≫の記述があるデジモンカードを下に置く自分のテイマーを1体選ぶ",
                "選擇要將有記載《儲存》的數碼寶貝卡放置在其下面的我方馴獸師",
                "选择要将记述有《保存》的数码宝贝卡牌置于其下方的我方驯兽师",
        ),
    }
    bt12_065("BT12-065") {
        GRANT_ATTACK_TARGET: PromptRef (
            "Choose an opponent's Digimon to gain [Start of Your Main Phase] This Digimon attacks",
                "「【自分のメインフェイズ開始時】このデジモンでアタックする。」の効果を与える相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝獲得「【我方主要階段開始時】使用此數碼寶貝進行攻擊。」的效果",
                "选择 1 只对方数码宝贝获得“【我方的主要阶段开始时】用此数码宝贝进行攻击。”效果",
        ),
    }
    bt12_066("BT12-066") {
        GRANT_BLOCKER_TARGET: PromptRef (
            "Choose 1 of your Digimon to gain ＜Blocker＞ until the end of your opponent's next turn",
                "次の相手のターン終了まで≪ブロッカー≫を得る自分のデジモンを1体選ぶ",
                "選擇 1 隻我方數碼寶貝獲得《格擋》直到下一個對方回合結束",
                "选择 1 只我方数码宝贝获得《阻挡者》直到下个对方的回合结束",
        ),
    }
    bt12_068("BT12-068") {
        PLAY_TAMER_GATE: PromptRef (
            "Play 1 black or red Tamer card (play cost 4 or less) from your hand without paying the cost?",
                "自分の手札から黒か赤の登場コスト4以下のテイマーカードを1枚、コストを支払わずに登場させる？",
                "從我方手牌中，將1張登場消耗值4以下的黑色或紅色馴獸師卡不需耗費消耗值登場？",
                "从我方手牌中，不支付费用登场1张登场费用不高于4的黑色或红色驯兽师卡牌？",
        ),
    }
    bt12_071("BT12-071") {
        REVEAL_GATE: PromptRef (
            "Reveal the top 3 cards of your deck to play 1 black card with a play cost of 6 or less without paying the cost?",
                "自分のデッキの上から3枚をオープンし、黒の登場コスト6以下のカード1枚をコストを支払わずに登場させる？",
                "翻開我方卡組最上面3張，將其中1張登場消耗值6以下的黑色卡片不需耗費消耗值登場？",
                "翻开我方卡组最上方3张，不支付费用登场其中1张登场费用不高于6的黑色卡牌？",
        ),
        PLAY_PICK: PromptRef (
            "Play 1 revealed black card with a play cost of 6 or less without paying the cost",
                "オープンしたカードから黒の登場コスト6以下のカードを1枚コストを支払わず登場させる",
                "從翻開的卡片中，將1張登場消耗值6以下的黑色卡片不需耗費消耗值登場",
                "从翻开的卡牌中，不支付费用登场1张登场费用不高于6的黑色卡牌",
        ),
        ON_DEL_GATE: PromptRef (
            "Play 1 black level 4 or lower card with the [Hybrid] trait from your hand without paying the cost?",
                "自分の手札から、特徴に「ハイブリッド体」を持つ黒のLv.4以下のカード1枚をコストを支払わずに登場させる？",
                "從我方手牌中，將1張擁有「混合體」特徵的黑色Lv.4以下卡片不需耗費消耗值登場？",
                "从我方手牌中，不支付费用登场1张拥有“混合体”特征且等级不高于Lv.4的黑色卡牌？",
        ),
    }
    bt12_072("BT12-072") {
        PLACE_TRASH_PICK: PromptRef (
            "Choose a [Cyborg]- or [Machine]-trait Digimon in your trash to place as this Digimon's bottom digivolution card",
                "このデジモンの進化元の一番下に置く、[サイボーグ型]か[マシーン型]の特徴を持つトラッシュのデジモンを1枚選ぶ",
                "選擇 1 張廢卡區擁有「生化型」或「機械型」特徵的數碼寶貝，放置在此數碼寶貝的進化元最下面",
                "选择 1 张废弃区拥有“改造型”或“机械型”特征的数码宝贝，置于此数码宝贝的进化源最下方",
        ),
    }
    bt12_073("BT12-073") {
        COST_GATE: PromptRef (
            "Trash 1 Option card in your hand (then you may return 1 Digimon card with the [Evil], [Wizard], or [Demon Lord] trait from your trash to your hand)?",
                "自分の手札のオプションカードを1枚破棄する（自分のトラッシュから特徴に「小悪魔型」か「魔人型」か「魔王型」を持つデジモンカード1枚を手札に戻せる）？",
                "從我方手牌中廢除 1 張行動卡（之後可從我方廢卡區中將 1 張擁有「小惡魔型」或「魔人型」或「魔王型」特徵的數碼寶貝卡放回手牌）？",
                "从我方的手牌中丢弃 1 张选项卡牌（之后可以从我方的废弃区中将 1 张拥有“小恶魔型”或“魔人型”或“魔王型”特征的数码宝贝卡牌放回到手牌中）？",
        ),
        TRASH_PICK: PromptRef (
            "Choose the Option card in your hand to trash",
                "破棄する自分の手札のオプションカードを1枚選ぶ",
                "選擇要廢除的我方手牌中的行動卡",
                "选择要丢弃的我方手牌中的选项卡牌",
        ),
        RETURN_PICK: PromptRef (
            "Choose the Digimon card with the [Evil], [Wizard], or [Demon Lord] trait to return from your trash to your hand",
                "手札に戻す、自分のトラッシュの特徴に「小悪魔型」か「魔人型」か「魔王型」を持つデジモンカードを1枚選ぶ",
                "選擇要從我方廢卡區放回手牌的擁有「小惡魔型」或「魔人型」或「魔王型」特徵的數碼寶貝卡",
                "选择要从我方废弃区放回到手牌中的拥有“小恶魔型”或“魔人型”或“魔王型”特征的数码宝贝卡牌",
        ),
    }
    bt12_074("BT12-074") {
        PLACE_GATE: PromptRef (
            "Place 1 Digimon card with ＜Save＞ in its text from your hand under one of your Tamers to ＜Draw 1＞?",
                "手札の≪セーブ≫の記述があるデジモンカードを1枚自分のテイマーの下に置いて、≪1ドロー≫する？",
                "從我方手牌中，將1張有記載《儲存》的數碼寶貝卡放置在我方馴獸師下面，並《1抽》？",
                "从我方手牌中，将1张记述有《保存》的数码宝贝卡牌置于我方驯兽师下方，并《抽1张卡》？",
        ),
        PLACE_PICK: PromptRef (
            "Choose the Digimon card with ＜Save＞ in its text in your hand to place under one of your Tamers",
                "自分のテイマーの下に置く手札の≪セーブ≫の記述があるデジモンカードを1枚選ぶ",
                "選擇要放置在我方馴獸師下面的我方手牌中有記載《儲存》的數碼寶貝卡",
                "选择要置于我方驯兽师下方的我方手牌中记述有《保存》的数码宝贝卡牌",
        ),
        TAMER_PICK: PromptRef (
            "Choose 1 of your Tamers to place the card under",
                "カードを下に置く自分のテイマーを1体選ぶ",
                "選擇我方1隻馴獸師，將卡片放置在其下面",
                "选择我方1张驯兽师，将卡牌置于其下方",
        ),
    }
    bt12_075("BT12-075") {
        RETURN_GATE: PromptRef (
            "Return 1 Digimon card with ＜Save＞ in its text from under one of your Tamers to your hand?",
                "自分のテイマーの下から≪セーブ≫の記述があるデジモンカードを1枚手札に戻す？",
                "將我方馴獸師下面 1 張有記載《儲存》的數碼寶貝放回手牌？",
                "将我方驯兽师下方 1 张记述有《保存》的数码宝贝放回手牌？",
        ),
        RETURN_PICK: PromptRef (
            "Choose the Digimon with ＜Save＞ in its text under one of your Tamers to return to your hand",
                "手札に戻す自分のテイマーの下の≪セーブ≫の記述があるデジモンを1枚選ぶ",
                "選擇要放回手牌的我方馴獸師下面有記載《儲存》的數碼寶貝",
                "选择要放回手牌的我方驯兽师下方记述有《保存》的数码宝贝",
        ),
    }
    bt12_077("BT12-077") {
        PLACE_FROM_TRASH_PICK: PromptRef (
            "Choose a Digimon card with ＜Save＞ in its text in your trash to place under one of your Tamers",
                "自分のテイマーの下に置く自分のトラッシュの≪セーブ≫の記述があるデジモンカードを1枚選ぶ",
                "選擇要放置在我方馴獸師下面的我方廢卡區中有記載《儲存》的數碼寶貝卡",
                "选择要置于我方驯兽师下方的我方废弃区中记述有《保存》的数码宝贝卡牌",
        ),
        PLACE_FROM_TRASH_TAMER: PromptRef (
            "Choose 1 of your Tamers to place the card from your trash under",
                "トラッシュのカードを下に置く自分のテイマーを1体選ぶ",
                "選擇我方1隻馴獸師，將我方廢卡區選出的卡片放置在其下面",
                "选择我方1张驯兽师，将我方废弃区选出的卡牌置于其下方",
        ),
    }
    bt12_080("BT12-080") {
        ADD_PICK: PromptRef (
            "Add 1 revealed purple or black Digimon card to your hand",
                "オープンしたカードから紫か黒のデジモンカードを1枚手札に加える",
                "從翻開的卡片中將 1 張紫色或黑色數碼寶貝卡加入手牌",
                "从翻开的卡牌中将1张紫色或黑色数码宝贝卡牌加入手牌",
        ),
    }
    bt12_081("BT12-081") {
        QUARTZMON_SOURCE_PICK: PromptRef (
            "Choose where to digivolve into [Quartzmon] from (your hand or under one of your Tamers)",
                "[クオーツモン]に進化する場所を選ぶ（自分の手札か自分のテイマーの下）",
                "選擇進化成「晶界獸」的來源（我方手牌或我方馴獸師下面）",
                "选择进化成“晶界兽”的来源（我方手牌或我方驯兽师下方）",
        ),
        PLAY_SAVE_GATE: PromptRef (
            "Play 1 level 4 or lower Digimon with ＜Save＞ in its text from under one of your Tamers without paying the cost?",
                "自分のテイマーの下のLv.4以下の≪セーブ≫の記述があるデジモンカードを1枚、コストを支払わずに登場させる？",
                "不需耗費消耗值登場 1 張我方馴獸師下面 Lv.4 以下有記載《儲存》的數碼寶貝卡？",
                "不支付费用登场 1 张我方驯兽师下方记述有《保存》且等级不高于 Lv.4 的数码宝贝卡牌？",
        ),
        PLAY_SAVE_PICK: PromptRef (
            "Choose the Digimon with ＜Save＞ in its text under your Tamer to play",
                "登場させる、自分のテイマーの下の≪セーブ≫の記述があるデジモンを1枚選ぶ",
                "選擇要登場的、我方馴獸師下面有記載《儲存》的數碼寶貝",
                "选择要登场的、我方驯兽师下方记述有《保存》的数码宝贝",
        ),
    }
    bt12_082("BT12-082") {
        RETURN_PICK: PromptRef (
            "Choose an [X Antibody] in your trash to return to your hand",
                "手札に戻す自分のトラッシュの「X抗体」を1枚選ぶ",
                "選擇要從我方廢卡區放回手牌的「X抗體」",
                "选择要从我方废弃区放回到手牌中的“X抗体”",
        ),
        DELETE_PICK: PromptRef (
            "Choose an opponent's level 4 or lower Digimon to delete",
                "消滅させる相手のLv.4以下のデジモンを1体選ぶ",
                "選擇要消滅的對方Lv.4以下數碼寶貝",
                "选择要消灭的对方等级不高于Lv.4数码宝贝",
        ),
    }
    bt12_083("BT12-083") {
        SOURCE_PICK: PromptRef (
            "Choose 1 of your opponent's level 3 or lower Digimon to place as another opponent's Digimon's bottom digivolution card or under an opponent's Tamer (increase the maximum level by 1 for each different color among your Tamers)",
                "他の相手のデジモンの進化元の下か相手のテイマーの下に置く、Lv.3以下の相手のデジモンを1体選ぶ（自分のテイマーの異なる色1色ごとに、選べるLv.+1）",
                "選擇1隻Lv.3以下的對方數碼寶貝，放置在對方其他數碼寶貝的進化元下面或對方馴獸師下面（我方馴獸師每有1種不同顏色，可選擇的Lv.+1）",
                "选择1只等级不高于Lv.3的对方数码宝贝，置于对方其它数码宝贝的进化源最下方或对方驯兽师下方（我方驯兽师每拥有1种不同颜色，可选择的Lv.+1）",
        ),
        HOST_PICK: PromptRef (
            "Choose another opponent's Digimon or an opponent's Tamer to place the chosen Digimon under",
                "選んだデジモンを下に置く、別の相手のデジモンか相手のテイマーを選ぶ",
                "選擇要將所選數碼寶貝放置於其下的、另一隻對方數碼寶貝或對方馴獸師",
                "选择要将所选数码宝贝放置于其下的、另一只对方数码宝贝或对方驯兽师",
        ),
        EOT_ATTACK_GATE: PromptRef (
            "This Digimon has 4+ digivolution cards: attack without suspending at the end of your turn?",
                "進化元が4枚以上：ターン終了時、レストせずにアタックする？",
                "進化元卡4張以上：在我方回合結束時不置為休息狀態進行攻擊？",
                "持有4张或更多进化源：在我方的回合结束时不转换为休息状态进行攻击？",
        ),
    }
    bt12_084("BT12-084") {
        PLACE_PICK: PromptRef (
            "Choose 1 Digimon card with the [Xros Heart] trait from your hand or under one of your Tamers to place as this Digimon's bottom digivolution card",
                "このデジモンの進化元の一番下に置く、特徴に[クロスハート]を持つデジモンカードを自分の手札か自分のテイマーの下から1枚選ぶ",
                "從我方手牌或我方馴獸師下面選擇1張擁有「Xros Heart」特徵的數碼寶貝卡，放置在此數碼寶貝的進化元最下面",
                "从我方手牌或我方驯兽师下方选择1张拥有“Xros Heart”特征的数码宝贝卡牌，置于此数码宝贝的进化源最下方",
        ),
    }
    bt12_085("BT12-085") {
        PLAY_IMPMON_GATE: PromptRef (
            "Play 1 Digimon card with [Impmon] in its name from your trash without paying the cost?",
                "自分のトラッシュから名称に「インプモン」を含むデジモンカードを1枚、コストを支払わず登場させる？",
                "從我方廢卡區中不需耗費消耗值登場 1 張名稱包含「小妖獸」的數碼寶貝卡？",
                "从我方的废弃区中不支付费用登场 1 张名称中包含“小妖兽”的数码宝贝卡牌？",
        ),
    }
    bt12_086("BT12-086") {
        GROUP_SAVE_DIGIMON: HeadingRef (
            "Digimon cards with different colors and ＜Save＞ in their texts",
                "≪セーブ≫の記述があり、色の異なるデジモンカード",
                "有記載《儲存》且不同顏色的數碼寶貝",
                "记述有《保存》且颜色不同的数码宝贝卡牌",
        ),
        PICK: PromptRef (
            "Add up to 2 Digimon cards with different colors and ＜Save＞ in their texts among the revealed cards to your hand",
                "オープンしたカードから、手札に加える色が異なる、≪セーブ≫の記述があるデジモンカードを2枚まで選ぶ",
                "從翻開的卡片中選擇至多 2 張不同顏色的、有記載《儲存》的數碼寶貝卡加入手牌",
                "从翻开的卡牌中选择最多2张颜色不同的、记述有《保存》的数码宝贝卡牌加入手牌",
        ),
    }
    bt12_087("BT12-087") {
        STORE_GATE: PromptRef (
            "Place 1 Digimon card with ＜Save＞ in its text from your hand under this Tamer to ＜Draw 1＞?",
                "手札から、≪セーブ≫の記述があるデジモンカード1枚をこのテイマーの下に置き、≪1ドロー≫する？",
                "從手牌將 1 張有記載《儲存》的數碼寶貝卡放置在此馴獸師下面，《1抽》？",
                "从手牌将 1 张记述有《保存》的数码宝贝卡牌置于此驯兽师的下方，《抽1张卡》？",
        ),
        STORE_PICK: PromptRef (
            "Choose 1 Digimon card with ＜Save＞ in its text to place under this Tamer",
                "このテイマーの下に置く、≪セーブ≫の記述があるデジモンカードを1枚選ぶ",
                "選擇要放置在此馴獸師下面、有記載《儲存》的數碼寶貝卡 1 張",
                "选择要置于此驯兽师下方、记述有《保存》的数码宝贝卡牌 1 张",
        ),
        REDUCE_GATE: PromptRef (
            "Suspend this Tamer and place 1 card from under one of your Tamers as the bottom digivolution card of the Digimon that would digivolve to reduce the digivolution cost by 1?",
                "このテイマーをレストさせ、自分のテイマーの下のカード1枚を進化するそのデジモンの進化元の一番下に置いて、進化コストを1減らす？",
                "使此馴獸師休息，將我方馴獸師下面的1張卡片放置在將進化的該數碼寶貝的進化元最下面，使進化消耗值減少1？",
                "将此驯兽师转换为休息状态，然后将我方驯兽师下方的1张卡牌置于将要进化的该数码宝贝的进化源最下方，使进化费用减少1？",
        ),
        REDUCE_PICK: PromptRef (
            "Choose 1 card from under your Tamers to place as the bottom digivolution card",
                "進化元の一番下に置く、自分のテイマーの下のカードを1枚選ぶ",
                "選擇 1 張我方馴獸師下面的卡片作為最下面的進化元",
                "选择 1 张我方驯兽师下方的卡牌作为最下方的进化源",
        ),
    }
