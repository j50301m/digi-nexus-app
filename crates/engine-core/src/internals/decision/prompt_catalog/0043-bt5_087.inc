    bt5_087("BT5-087") {
        PLAY_PICK: PromptRef (
            "Choose up to 2 black/purple Digimon cards (play cost 8 or less) in your trash to play without paying their costs",
                "コストを支払わず登場させる、トラッシュの黒か紫の登場コスト8以下のデジモンカードを2枚まで選ぶ",
                "選擇至多 2 張廢卡區中黑色或紫色登場消耗值 8 以下的數碼寶貝卡不需耗費消耗值登場",
                "选择最多 2 张废弃区中黑色或紫色登场费用不高于 8 的数码宝贝卡牌不支付费用登场",
        ),
        ATK_GATE: PromptRef (
            "Return a level 6 Digimon digivolution card to hand to delete an opponent's unsuspended Digimon (play cost 12 or less)?",
                "進化元のLv.6デジモンカードを1枚手札に戻し、登場コスト12以下の相手のアクティブなデジモンを1体消滅させる？",
                "將 1 張進化元Lv.6 數碼寶貝卡放回手牌，消滅 1 隻登場消耗值 12 以下的對方活動狀態數碼寶貝？",
                "将 1 张进化源Lv.6 数码宝贝卡牌放回到手牌，消灭 1 只登场费用不高于 12 的对方活跃状态数码宝贝？",
        ),
        RETURN_PICK: PromptRef (
            "Choose a level 6 Digimon digivolution card to return to its owner's hand",
                "持ち主の手札に戻す進化元のLv.6デジモンカードを1枚選ぶ",
                "選擇要放回持有者手牌的 1 張進化元Lv.6 數碼寶貝卡",
                "选择要放回到持有者手牌的 1 张进化源Lv.6 数码宝贝卡牌",
        ),
        DELETE_PICK: PromptRef (
            "Choose an opponent's unsuspended Digimon with play cost 12 or less to delete",
                "消滅させる登場コスト12以下の相手のアクティブなデジモンを1体選ぶ",
                "選擇要消滅的 1 隻登場消耗值 12 以下對方活動狀態數碼寶貝",
                "选择要消灭的 1 只登场费用不高于 12 的对方活跃状态数码宝贝",
        ),
    }
    bt5_088("BT5-088") {
        SUSPEND_GATE: PromptRef (
            "Suspend this Tamer to trash up to 2 bottom digivolution cards of an opponent's Digimon?",
                "このテイマーをレストさせることで、相手のデジモン1体の一番下の進化元を2枚まで破棄する？",
                "使此馴獸師休息，廢除對方 1 隻數碼寶貝最下面至多 2 張進化元？",
                "将此驯兽师转换为休息状态，丢弃对方 1 只数码宝贝最下方最多 2 张进化源？",
        ),
        TARGET_PICK: PromptRef (
            "Choose an opponent's Digimon to lose up to 2 bottom digivolution cards",
                "一番下の進化元を2枚まで失う相手のデジモンを1体選ぶ",
                "選擇要失去最下面至多 2 張進化元的對方數碼寶貝",
                "选择要失去最下方最多 2 张进化源的对方数码宝贝",
        ),
    }
    bt5_089("BT5-089") {
        SUSPEND_GATE: PromptRef (
            "Suspend this Tamer to reveal 3 and digivolve the attacker into a revealed green level 6 Digimon?",
                "このテイマーをレストさせることで、デッキの上から3枚をオープンし、アタック中のデジモンをオープンした緑のLv.6デジモンに進化させる？",
                "使此馴獸師休息，翻開卡組最上面 3 張，將攻擊中的數碼寶貝進化成翻開的綠色Lv.6數碼寶貝？",
                "将此驯兽师转换为休息状态，翻开卡组最上方 3 张，将攻击中的数码宝贝进化成翻开的绿色Lv.6数码宝贝？",
        ),
        DIGIVOLVE_PICK: PromptRef (
            "Choose a revealed green level 6 Digimon to digivolve the attacker into (or decline)",
                "アタック中のデジモンを進化させる、オープンした緑のLv.6デジモンを選ぶ（しなくてもよい）",
                "選擇要讓攻擊者進化成的翻開綠色Lv.6數碼寶貝（可不選）",
                "选择要让攻击者进化成的翻开绿色Lv.6数码宝贝（可不选）",
        ),
    }
    bt5_090("BT5-090") {
        SUSPEND_GATE: PromptRef (
            "Suspend this Tamer to play 1 [Diaboromon] Token without paying its memory cost?",
                "このテイマーをレストさせることで、[ディアボロモン]トークンを1体コストを支払わず登場させる？",
                "使此馴獸師休息，不需耗費消耗值登場 1 隻「超惡魔獸」指示物？",
                "将此驯兽师转换为休息状态，不支付费用登场 1 张“超恶魔兽”替代卡？",
        ),
    }
    bt5_091("BT5-091") {
        SUSPEND_GATE: PromptRef (
            "Suspend this Tamer to trigger ＜Draw 1＞?",
                "このテイマーをレストさせることで、≪1ドロー≫する？",
                "使此馴獸師休息，發動《1抽》？",
                "将此驯兽师转换为休息状态，发动《抽1张卡》？",
        ),
    }
    bt5_092("BT5-092") {
        AGU_GABU_GATE: PromptRef (
            "Play 1 [Agumon] or [Gabumon] from your hand without paying its memory cost?",
                "手札から[アグモン]か[ガブモン]を1枚コストを支払わず登場させる？",
                "從手牌不需耗費消耗值登場 1 張「亞古獸」或「加布獸」？",
                "从手牌不支付费用登场 1 只「亚古兽」或「加布兽」？",
        ),
        SUSPEND_GATE: PromptRef (
            "Suspend this Tamer to reduce the digivolution cost by 1?",
                "このテイマーをレストさせることで、進化コストを-1する？",
                "使此馴獸師休息，使進化消耗值 -1？",
                "将此驯兽师转换为休息状态，使进化费用 -1？",
        ),
    }
    bt5_094("BT5-094") {
        PLACE_GATE: PromptRef (
            "Place a red level 4 or lower Digimon from your hand under one of your Digimon (then ＜Draw 2＞)?",
                "手札の赤のLv.4以下のデジモンを1枚自分のデジモンの下に置く（その後≪2ドロー≫）？",
                "將手牌 1 張紅色Lv.4 以下數碼寶貝置於我方數碼寶貝下面（之後《2抽》）？",
                "将手牌 1 张红色等级不高于 Lv.4 的数码宝贝置于我方数码宝贝下方（之后《抽2张卡》）？",
        ),
        HAND_PICK: PromptRef (
            "Choose a red level 4 or lower Digimon in your hand to place",
                "下に置く手札の赤のLv.4以下のデジモンを1枚選ぶ",
                "選擇要置入的 1 張手牌紅色Lv.4 以下數碼寶貝",
                "选择要置入的 1 张手牌红色等级不高于 Lv.4 的数码宝贝",
        ),
        HOST_PICK: PromptRef (
            "Choose which of your Digimon to place it under (as its bottom digivolution card)",
                "下に置く先の自分のデジモンを1体選ぶ（一番下の進化元として）",
                "選擇要置於其下面的我方數碼寶貝（作為最下面進化元）",
                "选择要置于其下方的我方数码宝贝（作为最下方进化源）",
        ),
    }
    bt5_095("BT5-095") {
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to delete (within the DP threshold)",
                "消滅する相手のデジモンを1体選ぶ（DPしきい値以内）",
                "選擇要消滅的 1 隻對方數碼寶貝（DP值門檻以內）",
                "选择要消灭的 1 只对方数码宝贝（DP 门槛以内）",
        ),
    }
    bt5_097("BT5-097") {
        TRASH_PICK: PromptRef (
            "Choose an opponent's Digimon to lose its bottom digivolution card",
                "一番下の進化元を失う相手のデジモンを1体選ぶ",
                "選擇要失去最下面進化元的對方數碼寶貝",
                "选择要失去最下方进化源的对方数码宝贝",
        ),
        RETURN_PICK: PromptRef (
            "Choose an opponent's Digimon with no digivolution cards to return to the bottom of its deck",
                "進化元のない相手のデジモンを1体選び、デッキの下に戻す",
                "選擇 1 隻沒有進化元的對方數碼寶貝放回卡組下面",
                "选择 1 只没有进化源的对方数码宝贝放回卡组最下方",
        ),
    }
    bt5_098("BT5-098") {
        PLAY_GATE: PromptRef (
            "Play 1 yellow Digimon card with [Starmon] in its name from your hand without paying its memory cost?",
                "手札から[スターモン]を名称に含む黄のデジモンカードを1枚コストを支払わず登場させる？",
                "從手牌不需耗費消耗值登場 1 張名稱含有「星星獸」的黃色數碼寶貝卡？",
                "从手牌不支付费用登场 1 张名称中包含“星兽”的黄色数码宝贝卡牌？",
        ),
    }
    bt5_099("BT5-099") {
        DEBUFF_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to get -3000 DP for the turn (once per Digimon you have)",
                "ターン終了までDP-3000する相手のデジモンを1体選ぶ（自分のデジモン1体につき1回）",
                "選擇 1 隻對方數碼寶貝，這個回合 DP值-3000（每有 1 隻我方數碼寶貝執行 1 次）",
                "选择 1 只对方数码宝贝，本回合 DP-3000（每有 1 只我方的数码宝贝执行 1 次）",
        ),
    }
    bt5_101("BT5-101") {
        SUSPEND_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to suspend",
                "レストさせる相手のデジモンを1体選ぶ",
                "選擇要使其休息的 1 隻對方數碼寶貝",
                "选择要转换为休息状态的 1 只对方数码宝贝",
        ),
    }
    bt5_102("BT5-102") {
        RESTRICT_PICK: PromptRef (
            "Choose up to 2 of your opponent's Digimon that can't attack or block",
                "アタックもブロックもできなくする相手のデジモンを2体まで選ぶ",
                "選擇至多 2 隻不能攻擊或格擋的對方數碼寶貝",
                "选择最多 2 只不能攻击或阻挡的对方数码宝贝",
        ),
        RESTRICT_ATTACK_PICK: PromptRef (
            "Choose up to 2 of your opponent's Digimon that can't attack this turn",
                "このターンアタックできなくする相手のデジモンを2体まで選ぶ",
                "選擇至多 2 隻這個回合不能攻擊的對方數碼寶貝",
                "选择最多 2 只本回合不能攻击的对方数码宝贝",
        ),
    }
    bt5_104("BT5-104") {
        DEDIGI_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to ＜De-Digivolve 2＞",
                "≪退化2≫する相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝執行《退化2》",
                "选择 1 只对方数码宝贝执行《退化2》",
        ),
        TOKEN_GATE: PromptRef (
            "Play 1 [Diaboromon] Token without paying its memory cost?",
                "[ディアボロモン]トークンを1体コストを支払わず登場させる？",
                "不需耗費消耗值登場 1 隻「超惡魔獸」指示物？",
                "不支付费用登场 1 张「超恶魔兽」替代卡？",
        ),
    }
    bt5_105("BT5-105") {
        DEDIGI_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to ＜De-Digivolve 3＞",
                "≪退化3≫する相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝執行《退化3》",
                "选择 1 只对方数码宝贝执行《退化3》",
        ),
    }
    bt5_106("BT5-106") {
        MAIN_GATE: PromptRef (
            "Delete 1 of your Digimon to unsuspend 1 of your purple Digimon?",
                "自分のデジモンを1体消滅させ、自分の紫のデジモンを1体アクティブにする？",
                "消滅 1 隻我方數碼寶貝，使我方 1 隻紫色數碼寶貝置為活動狀態？",
                "消灭 1 只我方数码宝贝，使我方 1 只紫色数码宝贝转换为活跃状态？",
        ),
        DELETE_PICK: PromptRef (
            "Choose 1 of your Digimon to delete (the cost)",
                "コストとして消滅させる自分のデジモンを1体選ぶ",
                "選擇要消滅的 1 隻我方數碼寶貝（消耗值）",
                "选择要消灭的 1 只我方数码宝贝（费用）",
        ),
        UNSUSPEND_PICK: PromptRef (
            "Choose 1 of your purple Digimon to unsuspend",
                "アクティブにする自分の紫のデジモンを1体選ぶ",
                "選擇要置為活動狀態的 1 隻我方紫色數碼寶貝",
                "选择要转换为活跃状态的 1 只我方紫色数码宝贝",
        ),
        SEC_GATE: PromptRef (
            "Play 1 level 3 purple Digimon from your trash without paying its memory cost?",
                "トラッシュからLv.3の紫のデジモンを1枚コストを支払わず登場させる？",
                "從廢卡區不需耗費消耗值登場 1 隻Lv.3 紫色數碼寶貝？",
                "从废弃区不支付费用登场 1 只Lv.3 紫色数码宝贝？",
        ),
        SEC_PICK: PromptRef (
            "Choose a level 3 purple Digimon in your trash to play",
                "登場させるトラッシュのLv.3の紫のデジモンを1枚選ぶ",
                "選擇要登場的 1 張廢卡區Lv.3 紫色數碼寶貝",
                "选择要登场的 1 张废弃区Lv.3 紫色数码宝贝",
        ),
    }
    bt5_107("BT5-107") {
        DELETE_PICK: PromptRef (
            "Choose 1 of your purple Digimon to delete",
                "消滅させる自分の紫のデジモンを1体選ぶ",
                "選擇要消滅的我方 1 隻紫色數碼寶貝",
                "选择要消灭的我方的 1 只紫色数码宝贝",
        ),
        PLAY_PICK: PromptRef (
            "Choose a level 5 or lower purple Digimon in your trash to play",
                "登場させるトラッシュのLv.5以下の紫のデジモンを1枚選ぶ",
                "選擇要登場的 1 張廢卡區Lv.5以下紫色數碼寶貝",
                "选择要登场的 1 张废弃区等级不高于Lv.5的紫色数码宝贝",
        ),
    }
    bt5_108("BT5-108") {
        DELETE_LV4: PromptRef (
            "Choose 1 of your opponent's unsuspended level 4 Digimon to delete",
                "消滅させる相手のアクティブ状態のLv.4のデジモンを1体選ぶ",
                "選擇要消滅的 1 隻對方活動狀態Lv.4 數碼寶貝",
                "选择要消灭的 1 只对方活跃状态Lv.4 数码宝贝",
        ),
        DELETE_LV5: PromptRef (
            "Choose 1 of your opponent's unsuspended level 5 Digimon to delete",
                "消滅させる相手のアクティブ状態のLv.5のデジモンを1体選ぶ",
                "選擇要消滅的 1 隻對方活動狀態Lv.5 數碼寶貝",
                "选择要消灭的 1 只对方活跃状态Lv.5 数码宝贝",
        ),
    }
    bt5_110("BT5-110") {
        RETURN_GATE: PromptRef (
            "Return 1 of your Digimon with [Omnimon] in its name to hand to delete all Digimon and Tamers?",
                "名称に「オメガモン」を含む自分のデジモンを1体手札に戻し、すべてのデジモンとテイマーを消滅させる？",
                "將我方 1 隻名稱含有「奧米加獸」的數碼寶貝放回手牌，消滅所有數碼寶貝與馴獸師？",
                "将我方 1 只名称中包含“奥米加兽”的数码宝贝放回手牌，消灭所有数码宝贝与驯兽师？",
        ),
        RETURN_PICK: PromptRef (
            "Choose 1 of your Digimon with [Omnimon] in its name to return to its owner's hand",
                "持ち主の手札に戻す、名称に[オメガモン]を含む自分のデジモンを1体選ぶ",
                "選擇要放回持有者手牌的、名稱含有「奧米加獸」的我方數碼寶貝",
                "选择要放回持有者手牌的、名称中包含“奥米加兽”的我方数码宝贝",
        ),
    }
    bt5_111("BT5-111") {
        END_GATE: PromptRef (
            "Trash 2 of this Digimon's digivolution cards to end the attack?",
                "このデジモンの進化元を2枚破棄して、アタックを終了させる？",
                "廢除此數碼寶貝的 2 張進化元，使攻擊結束？",
                "丢弃此数码宝贝的 2 张进化源，使攻击结束？",
        ),
        DELETE_PICK: PromptRef (
            "Choose an opponent's Digimon with DP equal to or less than this Digimon's to delete",
                "このデジモンのDP以下の相手のデジモンを1体選んで消滅させる",
                "選擇 1 隻 DP值 低於等於此數碼寶貝的對方數碼寶貝消滅",
                "选择 1 只 DP 不高于此数码宝贝的对方数码宝贝消灭",
        ),
    }
    bt5_112("BT5-112") {
        DELETE_TAMER: PromptRef (
            "Choose 1 of your opponent's Tamers to delete",
                "消滅する相手のテイマーを1体選ぶ",
                "選擇要消滅的 1 隻對方馴獸師",
                "选择要消灭的 1 张对方驯兽师",
        ),
        DELETE_DIGIMON: PromptRef (
            "Choose 1 of your opponent's Digimon to delete",
                "消滅する相手のデジモンを1体選ぶ",
                "選擇要消滅的 1 隻對方數碼寶貝",
                "选择要消灭的 1 只对方数码宝贝",
        ),
    }
    bt6_009("BT6-009") {
        GROUP_HUCKMON_JESMON_SISTERMON: HeadingRef (
            "Digimon cards with [Huckmon], [Jesmon], or [Sistermon] in their names",
                "名称に「ハックモン」か「ジエスモン」か「シスタモン」を含むデジモンカード",
                "名稱包含「哈克獸」或「傑斯獸」或「修女獸」的數碼寶貝卡",
                "名称中包含“哈克兽”或“杰斯兽”或“修女兽”的数码宝贝卡牌",
        ),
        REVEAL_PROMPT: PromptRef (
            "Choose up to 2 Digimon with [Huckmon], [Jesmon], or [Sistermon] in their name to add to your hand",
                "オープンしたカードから名称に「ハックモン」「ジエスモン」「シスタモン」を含むデジモンを2枚まで手札に加える",
                "從翻開的卡片中選擇至多 2 張名稱含有「哈克獸」「傑斯獸」「修女獸」的數碼寶貝加入手牌",
                "从翻开的卡牌中选择最多 2 张名称包含“哈克兽”“杰斯兽”“修女兽”的数码宝贝加入手牌",
        ),
    }
    bt6_011("BT6-011") {
        DELETE_PROMPT: PromptRef (
            "Choose 1 of your opponent's Digimon with 5000 DP or less to delete",
                "消滅させる相手のDP5000以下のデジモンを1体選ぶ",
                "選擇要消滅的對方 DP值 5000 以下的數碼寶貝",
                "选择要消灭的对方 DP 不高于 5000的数码宝贝",
        ),
    }
    bt6_015("BT6-015") {
        PLAY_SISTERMON: PromptRef (
            "Play 1 Digimon with [Sistermon] in its name from your hand without paying the cost?",
                "手札から「シスタモン」の名を持つデジモンを1体コストを支払わずに登場させる？",
                "從手牌不需耗費消耗值登場 1 張名稱含有「修女獸」的數碼寶貝？",
                "从手牌不支付费用登场 1 张名称包含“修女兽”的数码宝贝？",
        ),
    }
    bt6_016("BT6-016") {
        PLAY_SISTERMON: PromptRef (
            "Play 1 Digimon with [Sistermon] in its name from your hand or trash without paying the cost?",
                "手札かトラッシュから名称に「シスタモン」を含むデジモンカードを1枚コストを支払わずに登場させる？",
                "從手牌或廢卡區不需耗費消耗值登場 1 張名稱包含「修女獸」的數碼寶貝卡？",
                "从手牌或废弃区不支付费用登场 1 张名称中包含“修女兽”的数码宝贝卡牌？",
        ),
    }
    bt6_017("BT6-017") {
        USE_PICK: PromptRef (
            "Choose the cost-7 Option card to use for free",
                "コストを支払わず使用する使用コスト7のオプションカードを選ぶ",
                "選擇要不需耗費消耗值使用的消耗值 7 行動卡",
                "选择要不支付费用使用的费用 7 选项卡牌",
        ),
        DELETE_PROMPT: PromptRef (
            "Choose 1 of your opponent's Digimon with 4000 DP or less to delete",
                "消滅させる相手のDP4000以下のデジモンを1体選ぶ",
                "選擇要消滅的對方 DP值 4000 以下的數碼寶貝",
                "选择要消灭的对方 DP 不高于 4000的数码宝贝",
        ),
    }
    bt6_018("BT6-018") {
        DELETE_PROMPT: PromptRef (
            "Choose 1 of your opponent's Digimon with 13000 DP or less to delete",
                "消滅させる相手のDP13000以下のデジモンを1体選ぶ",
                "選擇要消滅的對方 DP 值 13000 以下的數碼寶貝",
                "选择要消灭的对方 DP 不高于 13000 的数码宝贝",
        ),
    }
    bt6_019("BT6-019") {
        UNSUSPEND_GATE: PromptRef (
            "Unsuspend this Digimon?",
                "このデジモンをアクティブにする？",
                "將此數碼寶貝置為活動狀態？",
                "将此数码宝贝转换为活跃状态？",
        ),
    }
    bt6_024("BT6-024") {
        TRASH_BOTTOM_PROMPT: PromptRef (
            "Choose 1 of your opponent's Digimon to trash its bottom digivolution card",
                "相手のデジモンを1体選び、その一番下の進化元カードを破棄する",
                "選擇 1 隻對方數碼寶貝，廢除其最下面進化元",
                "选择 1 只对方数码宝贝，丢弃其最下方进化源",
        ),
    }
    bt6_026("BT6-026") {
        RETURN_PROMPT: PromptRef (
            "Choose 1 of your opponent's level 4 or lower Digimon with no digivolution cards to return to hand",
                "手札に戻す相手のLv.4以下で進化元のないデジモンを1体選ぶ",
                "選擇 1 隻對方Lv.4 以下且無進化元的數碼寶貝放回手牌",
                "选择 1 只对方等级不高于Lv.4且无进化源的数码宝贝放回到手牌",
        ),
    }
    bt6_027("BT6-027") {
        TRASH_TOP_PROMPT: PromptRef (
            "Choose 1 of your opponent's Digimon to trash its top digivolution card",
                "相手のデジモンを1体選び、その一番上の進化元カードを破棄する",
                "選擇 1 隻對方數碼寶貝，廢除其最上面進化元",
                "选择 1 只对方数码宝贝，丢弃其最上方进化源",
        ),
    }
    bt6_028("BT6-028") {
        MAIN_GATE: PromptRef (
            "Trash 2 of this Digimon's digivolution cards (＜Digi-Burst 2＞) so your Digimon can't be blocked this turn?",
                "このデジモンの進化元を、選んで2枚破棄して（≪デジバースト2≫）、このターン、自分のデジモンを相手のデジモンにブロックされないようにする？",
                "廢除此數碼寶貝的 2 張進化元（《數碼爆裂2》），使我方數碼寶貝在這個回合無法被對方數碼寶貝格擋？",
                "丢弃此数码宝贝的 2 张进化源（≪数码爆裂2≫），使我方数码宝贝在本回合无法被对方数码宝贝阻挡？",
        ),
    }
    bt6_030("BT6-030") {
        UNSUSPEND_GATE: PromptRef (
            "You have a Tamer — unsuspend this Digimon?",
                "自分のテイマーがいる：このデジモンをアクティブにする？",
                "我方有馴獸師，將此數碼寶貝置為活動狀態？",
                "我方有驯兽师，将此数码宝贝转换为活跃状态？",
        ),
        RETURN_PICK: PromptRef (
            "Choose 1 of your opponent's level 5 or lower Digimon to return to the bottom of its owner's deck",
                "持ち主のデッキの下に戻す相手のLv.5以下のデジモンを1体選ぶ",
                "選擇 1 隻對方Lv.5 以下的數碼寶貝放回其持有者卡組下面",
                "选择 1 只对方等级不高于 Lv.5的数码宝贝放回其持有者卡组最下方",
        ),
    }
    bt6_031("BT6-031") {
        SECATK_DOWN_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to gain ＜Security Attack -1＞",
                "≪セキュリティアタック-1≫を得る相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝，獲得《安全區攻擊-1》",
                "选择 1 只对方数码宝贝，获得《安防攻击-1》",
        ),
    }
    bt6_033("BT6-033") {
        TRASH_COUNT_PROMPT: PromptRef (
            "Choose how many cards to trash from the top of your security stack (gain 1 memory each, leaving at least 3)",
                "セキュリティの上から破棄する枚数を選ぶ（3枚残るまで、1枚ごとにメモリー+1）",
                "選擇要從安全區最上面廢除的卡片數量（每張記憶體+1，至少保留 3 張）",
                "选择要从安防区最上方丢弃的卡牌数量（每张内存值+1，至少保留 3 张）",
        ),
    }
    bt6_040("BT6-040") {
        DP_DOWN_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to get -2000 DP for the turn",
                "ターン終了までDP-2000する相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝，這個回合DP值-2000",
                "选择 1 只对方数码宝贝，本回合DP-2000",
        ),
    }
    bt6_041("BT6-041") {
        ACTIVATE_GATE: PromptRef (
            "Trash the top card of your security stack to give 1 of your opponent's Digimon -5000 DP for the turn?",
                "セキュリティの上から1枚を破棄して、ターン終了まで、相手のデジモン1体のDPを-5000する？",
                "廢除安全區最上面 1 張卡片，使對方 1 隻數碼寶貝這個回合 DP值-5000？",
                "丢弃安防区最上方 1 张卡牌，使对方 1 只数码宝贝這個回合 DP值-5000？",
        ),
        DP_DOWN_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to get -5000 DP for the turn",
                "ターン終了までDPを-5000する相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝，這個回合 DP值-5000",
                "选择 1 只对方数码宝贝，本回合 DP -5000",
        ),
    }
    bt6_042("BT6-042") {
        PLAY_GATE: PromptRef (
            "Play 1 [Rosemon] or up to 2 yellow level 3 Digimon from your hand without paying their costs?",
                "手札から「ロゼモン」1枚か黄色のLv.3のデジモン2枚までをコストを支払わずに登場させる？",
                "從手牌不需耗費消耗值登場 1 張「薔薇獸」或至多 2 張黃色Lv.3 數碼寶貝？",
                "从手牌不支付费用登场 1 张“蔷薇兽”或最多 2 张黄色Lv.3 数码宝贝？",
        ),
        MODE_PROMPT: PromptRef (
            "Play 1 [Rosemon], or up to 2 yellow level 3 Digimon?",
                "「ロゼモン」1枚か、黄色のLv.3のデジモン2枚までか？",
                "登場 1 張「薔薇獸」，或至多 2 張黃色Lv.3 數碼寶貝？",
                "登场 1 张“蔷薇兽”，或最多 2 张黄色Lv.3 数码宝贝？",
        ),
        ROSEMON_PICK: PromptRef (
            "Choose [Rosemon] in your hand to play without paying its cost",
                "コストを支払わず登場させる手札の「ロゼモン」を1枚選ぶ",
                "選擇要不需耗費消耗值登場的手牌「薔薇獸」",
                "选择要不支付费用登场的手牌“蔷薇兽”",
        ),
        YELLOW3_PICK: PromptRef (
            "Choose up to 2 yellow level 3 Digimon in your hand to play without paying their costs",
                "コストを支払わず登場させる手札の黄色のLv.3のデジモンを2枚まで選ぶ",
                "選擇至多 2 張要不需耗費消耗值登場的手牌黃色Lv.3 數碼寶貝",
                "选择最多 2 张要不支付费用登场的手牌黄色Lv.3 数码宝贝",
        ),
        MODE_PLAY_ROSEMON: PromptRef (
            "Play 1 [Rosemon]",
                "「ロゼモン」1枚",
                "登場 1 張「薔薇獸」",
                "登场 1 张“蔷薇兽”",
        ),
        MODE_PLAY_YELLOW3: PromptRef (
            "Play up to 2 yellow level 3 Digimon",
                "黄のLv.3のデジモンカード2枚まで",
                "至多 2 張黃色 Lv.3 數碼寶貝",
                "最多 2 张黄色 Lv.3 数码宝贝",
        ),
    }
    bt6_044("BT6-044") {
        REVEAL_GATE: PromptRef (
            "Trash the top card of your security stack to reveal the top 6 cards of your deck (add up to 2 level 6 or lower Digimon cards)?",
                "セキュリティの上から1枚を破棄して、デッキの上から6枚をオープンする（Lv.6以下のデジモンカードを2枚まで手札に加える）？",
                "廢除安全區最上面 1 張卡片，翻開卡組最上面 6 張卡片（加入至多 2 張 Lv.6 以下數碼寶貝卡）？",
                "丢弃安防区最上方 1 张卡牌，翻开卡组最上方 6 张卡牌（加入最多 2 张等级不高于Lv.6 的数码宝贝卡牌）？",
        ),
        ADD_PICK: PromptRef (
            "Add up to 2 level 6 or lower Digimon cards among the revealed cards to your hand",
                "オープンしたカードからLv.6以下のデジモンカードを2枚まで手札に加える",
                "從翻開的卡片中將至多 2 張Lv.6 以下數碼寶貝卡加入手牌",
                "从翻开的卡牌中将最多 2 张等级不高于Lv.6 的数码宝贝卡牌加入手牌",
        ),
    }
    bt6_047("BT6-047") {
        GROUP_MENOA_BELLUCCI: HeadingRef (
            "[Menoa Bellucci]",
                "「メノア・ベルッチ」",
                "「梅諾雅・貝魯奇」",
                "“梅诺瓦·贝卢奇”",
        ),
        GROUP_EOSMON_DIGIMON: HeadingRef (
            "Digimon card with [Eosmon] in its name",
                "名称に「エオスモン」を含むデジモンカード",
                "名稱包含「厄俄斯獸」的數碼寶貝卡",
                "名称中包含“厄俄斯兽”的数码宝贝卡牌",
        ),
        REVEAL_PROMPT: PromptRef (
            "Add 1 [Menoa Bellucci] and 1 Digimon card with [Eosmon] in its name among the revealed cards to your hand",
                "オープンしたカードから「メノア・ベルッチ」1枚と名称に「エオスモン」を含むデジモンカード1枚を手札に加える",
                "從翻開的卡片中將 1 張「梅諾雅・貝魯奇」與 1 張名稱包含「厄俄斯獸」的數碼寶貝卡加入手牌",
                "从翻开的卡牌中将 1 张“梅诺瓦·贝卢奇”与 1 张名称中包含“厄俄斯兽”的数码宝贝卡牌加入手牌",
        ),
    }
    bt6_051("BT6-051") {
        SUSPEND_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with 5000 DP or less to suspend",
                "レストさせるDP5000以下の相手のデジモンを1体選ぶ",
                "選擇 1 隻 DP 值 5000 以下的對方數碼寶貝使其休息",
                "选择 1 只 DP 不高于 5000 的对方数码宝贝将其转换为休息状态",
        ),
    }
    bt6_054("BT6-054") {
        SUSPEND_PICK: PromptRef (
            "Choose up to 2 of your opponent's Digimon without ＜Blocker＞ to suspend",
                "レストさせる≪ブロッカー≫を持たない相手のデジモンを2体まで選ぶ",
                "選擇至多 2 隻沒有《格擋》的對方數碼寶貝使其休息",
                "选择最多 2 只没有《阻挡者》的对方数码宝贝将其转换为休息状态",
        ),
        PLAY_GATE: PromptRef (
            "Play 1 green level 4 or lower [Hybrid] form Digimon from your hand without paying the cost?",
                "手札から緑のLv.4以下の[ハイブリッド体]形態のデジモンを1枚コストを支払わずに登場させる？",
                "從手牌不需耗費消耗值登場 1 張綠色Lv.4 以下的[混合體]形態數碼寶貝？",
                "从手牌不支付费用登场 1 张绿色等级不高于 Lv.4的[混合体]形态数码宝贝？",
        ),
    }
    bt6_056("BT6-056") {
        DEDIGIVOLVE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to ＜De-Digivolve 1＞",
                "≪退化1≫させる相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝進行《退化1》",
                "选择 1 只对方数码宝贝进行《退化1》",
        ),
    }
    bt6_060("BT6-060") {
        GROUP_THREE_MUSKETEERS_DIGIMON: HeadingRef (
            "Digimon card with [Three Musketeers] in its type",
                "特徴に「三銃士」を持つデジモンカード",
                "擁有「三槍手」特徵的數碼寶貝卡",
                "拥有“三枪手”特征的数码宝贝卡牌",
        ),
        GROUP_COST7_OPTION: HeadingRef (
            "Option card with a memory cost of 7",
                "使用コスト7のオプションカード",
                "消耗值7的行動卡",
                "费用为7的选项卡牌",
        ),
        REVEAL_PROMPT: PromptRef (
            "Add 1 Digimon with [Three Musketeers] in its type and 1 memory-cost-7 Option among the revealed cards to your hand",
                "オープンしたカードから特徴に「三銃士」を持つデジモンカードと使用コスト7のオプションカードを1枚ずつ手札に加える",
                "從翻開的卡片中將 1 張擁有「三槍手」特徵的數碼寶貝與 1 張消耗值 7 的行動卡加入手牌",
                "从翻开的卡牌中将 1 张拥有“三枪手”特征的数码宝贝与 1 张费用 7 的选项卡牌加入手牌",
        ),
    }
    bt6_064("BT6-064") {
        DELETE_LE7: PromptRef (
            "Choose 1 of your opponent's Digimon with a play cost of 7 or less to delete",
                "消滅させる相手の登場コスト7以下のデジモンを1体選ぶ",
                "選擇要消滅的對方登場消耗值7以下的數碼寶貝 1 隻",
                "选择要消灭的对方登场费用不高于7的数码宝贝 1 只",
        ),
    }
    bt6_065("BT6-065") {
        USE_PICK: PromptRef (
            "Choose the memory-cost-7 Option card to use without paying its cost",
                "コストを支払わず使用する使用コスト7のオプションカードを選ぶ",
                "選擇要不需耗費消耗值使用的消耗值 7 行動卡",
                "选择要不支付费用使用的费用 7 选项卡牌",
        ),
        DELETE_LE4: PromptRef (
            "Choose 1 of your opponent's Digimon with a play cost of 4 or less to delete",
                "消滅させる相手の登場コスト4以下のデジモンを1体選ぶ",
                "選擇要消滅的對方登場消耗值 4 以下的數碼寶貝 1 隻",
                "选择要消灭的对方登场费用不高于 4 的的数码宝贝 1 只",
        ),
    }
    bt6_066("BT6-066") {
        DEDIGI_TARGET: PromptRef (
            "Choose 1 of your opponent's Digimon to ＜De-Digivolve 1＞",
                "≪退化1≫する相手のデジモンを1体選ぶ",
                "選擇 1 隻對方的數碼寶貝進行《退化1》",
                "选择 1 只对方的数码宝贝进行《退化1》",
        ),
    }
    bt6_068("BT6-068") {
        PLAY_GATE: PromptRef (
            "Trash 1 card in your hand to return 1 [Seven Great Demon Lords] or [Three Musketeers] Digimon card from your trash to your hand?",
                "手札を1枚破棄して、トラッシュから特徴に「七大魔王」/「三銃士」を持つデジモンカードを1枚手札に戻す？",
                "廢除 1 張手牌，將廢卡區中擁有「七大魔王」/「三槍手」特徵的數碼寶貝卡 1 張放回手牌？",
                "丢弃 1 张手牌，将废弃区中拥有“七大魔王”/“三枪手”特征的数码宝贝卡牌 1 张放回到手牌？",
        ),
        TRASH_PICK: PromptRef (
            "Choose 1 card in your hand to trash",
                "破棄する手札を1枚選ぶ",
                "選擇要廢除的 1 張手牌",
                "选择要丢弃的 1 张手牌",
        ),
        RETURN_PICK: PromptRef (
            "Choose 1 [Seven Great Demon Lords] or [Three Musketeers] Digimon card in your trash to return to your hand",
                "手札に戻す特徴に「七大魔王」/「三銃士」を持つデジモンカードを1枚選ぶ",
                "選擇廢卡區中要放回手牌的 1 張擁有「七大魔王」/「三槍手」特徵的數碼寶貝卡",
                "选择废弃区中要放回到手牌的 1 张拥有“七大魔王”/“三枪手”特征的数码宝贝卡牌",
        ),
    }
    bt6_070("BT6-070") {
        DELETE_LV3: PromptRef (
            "Choose 1 of your opponent's level 3 Digimon to delete",
                "消滅させる相手のLv.3のデジモンを1体選ぶ",
                "選擇要消滅的對方Lv.3的數碼寶貝 1 隻",
                "选择要消灭的对方Lv.3的数码宝贝 1 只",
        ),
    }
    bt6_071("BT6-071") {
        ATTACK_GATE: PromptRef (
            "Trash 1 card in your hand to delete 1 of your opponent's level 3 Digimon?",
                "手札を1枚破棄して、相手のLv.3のデジモンを1体消滅させる？",
                "廢除 1 張手牌，消滅對方Lv.3 的數碼寶貝 1 隻？",
                "丢弃 1 张手牌，消灭对方Lv.3 的数码宝贝 1 只？",
        ),
        TRASH_PICK: PromptRef (
            "Choose 1 card in your hand to trash",
                "破棄する手札を1枚選ぶ",
                "選擇要廢除的 1 張手牌",
                "选择要丢弃的 1 张手牌",
        ),
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's level 3 Digimon to delete",
                "消滅させる相手のLv.3のデジモンを1体選ぶ",
                "選擇要消滅的對方Lv.3 的數碼寶貝 1 隻",
                "选择要消灭的对方Lv.3 的数码宝贝 1 只",
        ),
    }
    bt6_072("BT6-072") {
        PLAY_GATE: PromptRef (
            "Trash 1 card in your hand to delete 1 of your opponent's level 4 or lower Digimon?",
                "手札を1枚破棄して、相手のLv.4以下のデジモンを1体消滅させる？",
                "廢除 1 張手牌，消滅對方Lv.4 以下的數碼寶貝 1 隻？",
                "丢弃 1 张手牌，消灭对方等级不高于 Lv.4的数码宝贝 1 只？",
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
                "選擇要消滅的對方Lv.4 以下的數碼寶貝 1 隻",
                "选择要消灭的对方等级不高于 Lv.4的数码宝贝 1 只",
        ),
    }
    bt6_075("BT6-075") {
        PLACE_GATE: PromptRef (
            "Place 1 [Kinkakumon] and/or 1 [Ginkakumon] from your trash under this Digimon?",
                "トラッシュから「キンカクモン」/「ギンカクモン」を1枚ずつこのデジモンの下に置く？",
                "從廢卡區將「金角獸」/「銀角獸」各 1 張置於此數碼寶貝下面？",
                "从废弃区将“金角兽”/“银角兽”各 1 张置于此数码宝贝下方？",
        ),
        PICK_KINKAKU: PromptRef (
            "Choose the [Kinkakumon] in your trash to place under this Digimon",
                "このデジモンの下に置く「キンカクモン」を1枚選ぶ",
                "選擇要置於此數碼寶貝下面的「金角獸」",
                "选择要置于此数码宝贝下方的“金角兽”",
        ),
        PICK_GINKAKU: PromptRef (
            "Choose the [Ginkakumon] in your trash to place under this Digimon",
                "このデジモンの下に置く「ギンカクモン」を1枚選ぶ",
                "選擇要置於此數碼寶貝下面的「銀角獸」",
                "选择要置于此数码宝贝下方的“银角兽”",
        ),
    }
    bt6_077("BT6-077") {
        GRANT_GATE: PromptRef (
            "Trash 1 card in your hand to gain ＜Blocker＞ and ＜Retaliation＞ until the end of your opponent's next turn?",
                "手札を1枚破棄して、次の相手のターン終了時まで≪ブロッカー≫と≪道連れ≫を得る？",
                "廢除 1 張手牌，獲得《格擋》與《同行》直到下一個對方回合結束？",
                "丢弃 1 张手牌，获得《阻挡者》与《同归于尽》直到下个对方的回合结束？",
        ),
        TRASH_PICK: PromptRef (
            "Choose 1 card in your hand to trash",
                "破棄する手札を1枚選ぶ",
                "選擇要廢除的 1 張手牌",
                "选择要丢弃的 1 张手牌",
        ),
    }
    bt6_078("BT6-078") {
        PLACE_GATE: PromptRef (
            "Place this card under 1 of your purple Digimon as a bottom digivolution card?",
                "このカードを自分の紫のデジモン1体の進化元の一番下に置く？",
                "將此卡置於 1 隻我方紫色數碼寶貝的最下面進化元？",
                "将此卡置于 1 只我方紫色数码宝贝的最下方进化源？",
        ),
        HOST_PICK: PromptRef (
            "Choose the purple Digimon to place this card under (bottom digivolution card)",
                "このカードを下に置く紫の自分のデジモンを1体選ぶ",
                "選擇要將此卡置於其下面（最下面進化元）的我方紫色數碼寶貝",
                "选择要将此卡置于其下方（最下方进化源）的我方紫色数码宝贝",
        ),
        TRASH_GATE: PromptRef (
            "Trash 1 card from your hand to give this Digimon +3000 DP for the turn?",
                "手札を1枚破棄してこのターンの間、このデジモンのDPを+3000する？",
                "廢除手牌 1 張，使此數碼寶貝這個回合 DP值+3000？",
                "丢弃手牌 1 张，使此数码宝贝本回合 DP+3000？",
        ),
        TRASH_PICK: PromptRef (
            "Choose 1 card in your hand to trash",
                "破棄する手札を1枚選ぶ",
                "選擇要廢除的 1 張手牌",
                "选择要丢弃的 1 张手牌",
        ),
    }
    bt6_079("BT6-079") {
        PLAY_GATE: PromptRef (
            "Play 1 [Ornismon] from your trash without paying its cost?",
                "トラッシュから「オニスモン」を1枚コストを支払わずに登場させる？",
                "從廢卡區不需耗費消耗值登場 1 張「奧尼斯獸」？",
                "从废弃区不支付费用登场 1 张「奥尼斯兽」？",
        ),
    }
    bt6_080("BT6-080") {
        DELETE_LE5: PromptRef (
            "Choose 1 of your opponent's level 5 or lower Digimon to delete",
                "消滅させる相手のLv.5以下のデジモンを1体選ぶ",
                "選擇要消滅的對方Lv.5 以下的數碼寶貝 1 隻",
                "选择要消灭的对方等级不高于Lv.5的数码宝贝 1 只",
        ),
    }
    bt6_081("BT6-081") {
        TRASH_PICK: PromptRef (
            "Choose 1 card in your hand to trash",
                "破棄する手札を1枚選ぶ",
                "選擇要廢除的 1 張手牌",
                "选择要丢弃的 1 张手牌",
        ),
    }
    bt6_083("BT6-083") {
        OPP_PLAY_GATE: PromptRef (
            "You may play 1 Tamer card from your hand without paying its memory cost",
                "手札からテイマーカード1枚をコストを支払わずに登場できる",
                "你可從手牌不需耗費消耗值登場 1 張馴獸師卡",
                "你可从手牌不支付费用登场 1 张驯兽师卡牌",
        ),
        YOUR_PLAY_GATE: PromptRef (
            "Play 1 white Tamer card with a play cost of 4 or less from your hand without paying the cost?",
                "手札から白の登場コスト4以下のテイマーカードを1枚コストを支払わずに登場させる？",
                "從手牌不需耗費消耗值登場 1 張白色登場消耗值 4 以下的馴獸師卡？",
                "从手牌不支付费用登场 1 张白色登场费用不高于 4 的驯兽师卡牌？",
        ),
    }
    bt6_085("BT6-085") {
        PLAY_GATE: PromptRef (
            "Play 1 level 5 or lower [Eosmon] from your hand without paying its cost?",
                "手札からLv.5以下の「エオスモン」を1枚コストを支払わずに登場させる？",
                "從手牌不需耗費消耗值登場 1 張Lv.5以下的「厄俄斯獸」？",
                "从手牌不支付费用登场 1 张等级不高于Lv.5的「厄俄斯兽」？",
        ),
    }
    bt6_086("BT6-086") {
        PLACE_PICK: PromptRef (
            "Choose level 5 or lower [Eosmon] from your trash to place at the top of this Digimon's digivolution cards (1 per Tamer in play)",
                "進化元の上に置くトラッシュのLv.5以下の「エオスモン」を選ぶ（自分と相手のテイマー1体につき1枚）",
                "選擇要置於此數碼寶貝進化元上面的廢卡區Lv.5 以下「厄俄斯獸」（我方和對方每有 1 隻馴獸師可選 1 張）",
                "选择要置于此数码宝贝进化源最上方的废弃区等级不高于Lv.5“厄俄斯兽”（我方和对方的场上每有 1 张驯兽师可选 1 张）",
        ),
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to delete",
                "消滅させる相手のデジモンを1体選ぶ",
                "選擇要消滅的對方數碼寶貝 1 隻",
                "选择要消灭的对方数码宝贝 1 只",
        ),
    }
    bt6_087("BT6-087") {
        SOURCE_PICK: PromptRef (
            "Choose your [Agumon] to digivolve into [Agumon - Bond of Bravery], ignoring its level",
                "「アグモン-勇気の絆-」にLv.を無視して進化させる自分の「アグモン」を選ぶ",
                "選擇要無視Lv.進化成「亞古獸-勇氣的羈絆-」的我方「亞古獸」",
                "选择要无视等级要求进化成“亚古兽 -勇气之纽带-”的我方“亚古兽”",
        ),
    }
    bt6_088("BT6-088") {
        SOURCE_PICK: PromptRef (
            "Choose your [Gabumon] to digivolve into [Gabumon - Bond of Friendship], ignoring its level",
                "「ガブモン-友情の絆-」にLv.を無視して進化させる自分の「ガブモン」を選ぶ",
                "選擇要無視Lv.進化成「加布獸-友情的羈絆-」的我方「加布獸」",
                "选择要无视等级要求进化成“加布兽 -友情之纽带-”的我方“加布兽”",
        ),
    }
    bt6_089("BT6-089") {
        SUSPEND_GATE: PromptRef (
            "Suspend this Tamer to give 1 of your opponent's Digimon -1000 DP for the turn?",
                "このテイマーをレストさせることで、相手のデジモン1体をこのターンDP-1000する？",
                "使此馴獸師休息，使對方 1 隻數碼寶貝這個回合 DP值-1000？",
                "将此驯兽师转换为休息状态，使对方 1 只数码宝贝本回合 DP-1000？",
        ),
        DP_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to get -1000 DP for the turn",
                "このターンDP-1000する相手のデジモンを1体選ぶ",
                "選擇要這個回合 DP值-1000 的對方數碼寶貝",
                "选择要本回合 DP-1000 的对方数码宝贝",
        ),
    }
    bt6_090("BT6-090") {
        SUSPEND_GATE: PromptRef (
            "Suspend this Tamer to trigger ＜Draw 1＞?",
                "このテイマーをレストさせることで、≪1ドロー≫する？",
                "使此馴獸師休息，發動《1抽》？",
                "将此驯兽师转换为休息状态，发动《抽1张卡》？",
        ),
    }
    bt6_091("BT6-091") {
        SUSPEND_GATE: PromptRef (
            "Suspend this Tamer to trigger ＜Draw 1＞ then trash 1 card in your hand?",
                "このテイマーをレストさせることで、≪1ドロー≫し、手札を1枚破棄する？",
                "使此馴獸師休息，發動《1抽》，然後從手牌廢除 1 張？",
                "将此驯兽师转换为休息状态，发动《抽1张卡》，然后从手牌丢弃 1 张？",
        ),
        TRASH_PICK: PromptRef (
            "Choose 1 card in your hand to trash",
                "破棄する手札を1枚選ぶ",
                "選擇 1 張手牌廢除",
                "选择 1 张手牌丢弃",
        ),
    }
    bt6_092("BT6-092") {
        SUSPEND_GATE: PromptRef (
            "Suspend this Tamer to reveal the top 3 cards and add 1 Tamer card or 1 Digimon card with [Eosmon] in its name?",
                "このテイマーをレストさせることで、デッキの上から3枚をオープンし、テイマーカードか名称に「エオスモン」を含むデジモンカードを1枚加える？",
                "使此馴獸師休息，翻開卡組最上面 3 張，加入 1 張馴獸師卡或名稱包含「厄俄斯獸」的數碼寶貝卡？",
                "将此驯兽师转换为休息状态，翻开卡组最上方 3 张，加入 1 张驯兽师卡牌或名称中包含“厄俄斯兽”的数码宝贝卡牌？",
        ),
        ADD_PICK: PromptRef (
            "Choose 1 Tamer card or 1 Digimon card with [Eosmon] in its name to add to your hand",
                "手札に加えるテイマーカードか名称に「エオスモン」を含むデジモンカードを1枚選ぶ",
                "選擇 1 張馴獸師卡或 1 張名稱包含「厄俄斯獸」的數碼寶貝卡加入手牌",
                "选择 1 张驯兽师卡牌或 1 张名称中包含“厄俄斯兽”的数码宝贝卡牌加入手牌",
        ),
    }
    bt6_093("BT6-093") {
        ATTACK_PICK: PromptRef (
            "Choose 1 of your Digimon with [Huckmon] in its name or the [Royal Knight] trait to let it attack your opponent's unsuspended Digimon this turn",
                "このターン、アクティブ状態の相手のデジモンにもアタックできる、名称に「ハックモン」を含むか特徴に「ロイヤルナイツ」を持つ自分のデジモンを1体選ぶ",
                "選擇我方 1 隻名稱包含「哈克獸」或擁有「皇家騎士」特徵的數碼寶貝，使其這個回合可攻擊對方活動狀態的數碼寶貝",
                "选择我方 1 只名称中包含“哈克兽”或拥有“皇家骑士”特征的数码宝贝，使其本回合可攻击对方处于活跃状态的数码宝贝",
        ),
        SECURITY_PLAY_GATE: PromptRef (
            "Play 1 [Sistermon] Digimon from your hand or trash without paying its cost?",
                "手札かトラッシュから【シスタモン】のデジモンを1体、コストを支払わずに登場させる？",
                "從手牌或廢卡區不需耗費消耗值登場 1 隻「修女獸」數碼寶貝？",
                "从手牌或废弃区不支付费用登场 1 只“修女兽”数码宝贝？",
        ),
    }
    bt6_094("BT6-094") {
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to delete",
                "消滅させる相手のデジモンを1体選ぶ",
                "選擇要消滅的對方數碼寶貝",
                "选择要消灭的对方数码宝贝",
        ),
    }
    bt6_096("BT6-096") {
        GRANT_PICK: PromptRef (
            "Choose 1 of your Digimon to gain +2000 DP and the [When Attacking] return effect for the turn",
                "このターン、DP+2000と[アタック時]の手札に戻す効果を得る、自分のデジモンを1体選ぶ",
                "選擇 1 隻我方數碼寶貝，這個回合 DP值+2000，並獲得[攻擊時]放回手牌的效果",
                "选择 1 只我方数码宝贝，本回合 DP+2000，并获得[攻击时]放回手牌的效果",
        ),
        RETURN_PICK: PromptRef (
            "Choose 1 of your opponent's level 3 Digimon to return to its owner's hand",
                "持ち主の手札に戻す、相手のLv.3のデジモンを1体選ぶ",
                "選擇 1 隻對方 Lv.3 數碼寶貝放回持有者手牌",
                "选择 1 只对方 Lv.3 数码宝贝放回持有者手牌",
        ),
    }
    bt6_097("BT6-097") {
        TRASH_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to trash its bottom 2 digivolution cards",
                "進化元を下から2枚破棄する相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝，從其進化元最下面廢除 2 張",
                "选择 1 只对方数码宝贝，从其进化源最下方丢弃 2 张",
        ),
        RESTRICT_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with no digivolution cards to stop it attacking or blocking until the end of your opponent's next turn",
                "進化元のない相手のデジモンを1体選び、相手の次のターン終了までアタックもブロックもできないようにする",
                "選擇 1 隻沒有進化元的對方數碼寶貝，使其直到下一個對方回合結束無法攻擊或格擋",
                "选择 1 只没有进化源的对方数码宝贝，使其直到下个对方的回合结束无法攻击或阻挡",
        ),
        DELAY_GATE: PromptRef (
            "Trash [Howling Memory Boost!] in your battle area to gain 2 memory?",
                "バトルエリアの「ハウリング・メモリーブースト！！」を破棄して、メモリー+2する？",
                "廢除戰鬥區的「嚎叫・記憶體提升‼」，記憶體+2？",
                "丢弃战斗区的“嚎叫·内存值推进！！”，内存值+2？",
        ),
    }
    bt6_098("BT6-098") {
        RETURN_HAND_PICK: PromptRef (
            "Choose 1 of your opponent's level 5 or lower Digimon to return to its owner's hand",
                "持ち主の手札に戻す、相手のLv.5以下のデジモンを1体選ぶ",
                "選擇 1 隻對方 Lv.5 以下的數碼寶貝放回持有者手牌",
                "选择 1 只对方 等级不高于Lv.5的数码宝贝放回到持有者手牌",
        ),
        RETURN_DECK_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to return to the bottom of its owner's deck",
                "持ち主のデッキの下に戻す、相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝放回持有者卡組下面",
                "选择 1 只对方数码宝贝放回到持有者卡组最下方",
        ),
    }
    bt6_099("BT6-099") {
        DP_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to get -5000 DP for the turn",
                "このターンDP-5000する相手のデジモンを1体選ぶ",
                "選擇要這個回合 DP值-5000 的對方數碼寶貝",
                "选择要本回合 DP-5000 的对方数码宝贝",
        ),
    }
    bt6_100("BT6-100") {
        SECURITY_PICK: PromptRef (
            "Choose 1 of the revealed cards to place face down on top of your security stack (the other goes to your hand)",
                "オープンしたカードから1枚を裏向きでセキュリティの上に置く（もう1枚は手札に加える）",
                "從翻開的卡片中選擇 1 張背面朝上置於安全區上面（另 1 張加入手牌）",
                "从翻开的卡牌中选择 1 张正面朝下置于安防区最上方（另 1 张加入手牌）",
        ),
        DELAY_GATE: PromptRef (
            "Trash [Reinforcing Memory Boost!] in your battle area to gain 3 memory?",
                "バトルエリアの「リインフォース・メモリーブースト！！」を破棄して、メモリー+3する？",
                "廢除戰鬥區的「增強・記憶體提升‼」，記憶體+3？",
                "丢弃战斗区的“增援·内存值推进！！”，内存值+3？",
        ),
    }
    bt6_101("BT6-101") {
        DP_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to get -15000 DP for the turn",
                "このターンDP-15000する相手のデジモンを1体選ぶ",
                "選擇要這個回合 DP值-15000 的對方數碼寶貝",
                "选择要本回合 DP-15000 的对方数码宝贝",
        ),
    }
    bt6_102("BT6-102") {
        GRANT_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to gain \"[On Deletion] Lose 2 memory\" until the end of their next turn",
                "次の相手のターン終了時まで、「【消滅時】メモリーを-2する」の効果を与える相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝，使其獲得「【消滅時】記憶體-2」的效果直到下一個對方回合結束",
                "选择 1 只对方数码宝贝，使其获得“【消灭时】内存值-2”效果直到下个对方的回合结束",
        ),
    }
    bt6_103("BT6-103") {
        SECURITY_SUSPEND_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to suspend",
                "レストさせる相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝休息",
                "选择 1 只对方数码宝贝转换为休息状态",
        ),
    }
    bt6_104("BT6-104") {
        GRANT_PICK: PromptRef (
            "Choose 1 of your Digimon to gain \"[On Deletion] Gain 2 memory\" until the end of your opponent's next turn",
                "「【消滅時】メモリーを+2する」の効果を次の相手のターン終了時まで得る、自分のデジモンを1体選ぶ",
                "選擇 1 隻我方數碼寶貝，使其獲得「【消滅時】記憶體+2」的效果直到下一個對方回合結束前",
                "选择 1 只我方的数码宝贝，使其获得“【消灭时】内存值+2”效果直到下个对方的回合结束时为止",
        ),
    }
    bt6_107("BT6-107") {
        RETURN_PICK: PromptRef (
            "Choose a purple Digimon card from your trash to return to your hand",
                "手札に戻すトラッシュの紫のデジモンカードを1枚選ぶ",
                "選擇 1 張廢卡區的紫色數碼寶貝卡放回手牌",
                "选择 1 张废弃区的紫色数码宝贝卡牌放回到手牌",
        ),
        DELAY_GATE: PromptRef (
            "Trash [Glaive Memory Boost!] in your battle area to gain 2 memory?",
                "バトルエリアの「グレイブ・メモリーブースト！！」を破棄して、メモリー+2する？",
                "廢除戰鬥區的「墓穴・記憶體提升‼」，記憶體+2？",
                "丢弃战斗区的“坟墓·内存值推进！！”，内存值+2？",
        ),
    }
    bt6_108("BT6-108") {
        PLAY_GATE: PromptRef (
            "Play 1 purple level 4 or lower Digimon from your trash without paying its cost?",
                "トラッシュから紫のLv.4以下のデジモンを1体、コストを支払わずに登場させる？",
                "從廢卡區不需耗費消耗值登場 1 隻紫色 Lv.4 以下的數碼寶貝？",
                "从废弃区不支付费用登场 1 只紫色等级不高于 Lv.4 的数码宝贝？",
        ),
    }
    bt6_109("BT6-109") {
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's level 6 or lower Digimon to delete",
                "消滅させる相手のLv.6以下のデジモンを1体選ぶ",
                "選擇要消滅的對方 Lv.6 以下的數碼寶貝",
                "选择要消灭的对方等级不高于Lv.6的数码宝贝",
        ),
    }
