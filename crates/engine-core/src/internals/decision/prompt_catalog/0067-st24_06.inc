    st24_06("ST24-06") {
        DEBUFF_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to get -5000 DP for the turn",
                "ターン終了まで、DP-5000する相手のデジモンを1体選ぶ",
                "選擇對方1隻數碼寶貝，在回合結束前，其DP值-5000",
                "选择对方1只数码宝贝，直到回合结束为止，其DP-5000",
        ),
        TRASH_GATE: PromptRef (
            "Trash 2 bottom face-down cards from under your Tamers, to play or use 1 [DATA SQUAD] trait card with a play or use cost of 5 or less from your hand without paying the cost?",
                "自分のテイマーの下にある裏向きのカードを下から2枚破棄して、自分の手札から特徴「セイバーズ」を持つ登場/使用コスト5以下のカード1枚をコストを支払わずに登場/使用する？",
                "從最下面廢除2張我方馴獸師下面背面朝上的卡片，從我方手牌中，使1張擁有「拯救隊」特徵且登場/使用消耗值5以下的卡片不需耗費消耗值登場/使用？",
                "丢弃我方驯兽师下方正面朝下的卡牌中最下方的2张，从我方手牌中，不支付费用登场/使用1张拥有“拯救队”特征且登场费用/费用不高于5的卡牌？",
        ),
        PLAY_PICK: PromptRef (
            "Choose up to 1 card with the [DATA SQUAD] trait and a play or use cost of 5 or less from your hand to play or use without paying the cost",
                "自分の手札から、コストを支払わずに登場/使用する、特徴「セイバーズ」を持つ登場/使用コスト5以下のカード1枚までを選ぶ",
                "選擇我方手牌中至多1張擁有「拯救隊」特徵且登場/使用消耗值5以下的卡片，不需耗費消耗值登場/使用",
                "选择我方手牌中最多1张拥有“拯救队”特征且登场费用/费用不高于5的卡牌，不支付费用登场/使用",
        ),
        LEAVE_GATE: PromptRef (
            "Trash the bottom face-down card from under one of your Tamers so this Digimon doesn't leave the battle area?",
                "自分のテイマーの下にある裏向きのカードを下から1枚破棄して、このデジモンをバトルエリアから離れなくする？",
                "從最下面廢除1張我方馴獸師下面背面朝上的卡片，使此數碼寶貝不離開戰鬥區？",
                "丢弃我方驯兽师下方正面朝下的卡牌中最下方的1张，使此数码宝贝不会离开战斗区？",
        ),
    }
    st24_07("ST24-07") {
        DEBUFF_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to get -9000 DP for the turn",
                "ターン終了まで、DP-9000する相手のデジモンを1体選ぶ",
                "選擇對方1隻數碼寶貝，在回合結束前使其DP值-9000",
                "选择对方1只数码宝贝，直到回合结束为止使其DP-9000",
        ),
        DUAL_DEBUFF_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to get -6000 DP for the turn",
                "ターン終了まで、DP-6000する相手のデジモンを1体選ぶ",
                "選擇對方1隻數碼寶貝，在回合結束前使其DP值-6000",
                "选择对方1只数码宝贝，直到回合结束为止使其DP-6000",
        ),
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon within this effect's DP maximum (printed 7000) to delete",
                "この効果のDP上限以下（カードに記載された値は7000）の相手のデジモン1体を選び、消滅させる",
                "選擇要消滅的對方1隻DP值在此效果上限以下的數碼寶貝（卡面數值為7000）",
                "选择要消灭的对方1只DP不高于此效果上限的数码宝贝（卡面数值为7000）",
        ),
    }
    st24_09("ST24-09") {
        SUSPEND_PICK: PromptRef (
            "Choose up to 1 of your opponent's Digimon or Tamers to suspend",
                "レストさせる相手のデジモン/テイマー1体までを選ぶ",
                "選擇要使其休息的對方至多1隻數碼寶貝/馴獸師",
                "选择要转换为休息状态的对方最多1只数码宝贝/驯兽师",
        ),
        PLACE_TAMER_PICK: PromptRef (
            "Choose up to 1 of your Tamers with the [DATA SQUAD] trait to place the top card of your deck face down under",
                "自分のデッキの上から1枚を下に裏向きで置く、特徴「セイバーズ」を持つ自分のテイマー1体までを選ぶ",
                "選擇我方至多1隻擁有「拯救隊」特徵的馴獸師，從我方卡組最上面將1張卡片背面朝上放置在其下面",
                "选择我方最多1张拥有“拯救队”特征的驯兽师，将我方卡组最上方的1张卡牌正面朝下置于其下方",
        ),
    }
    st24_10("ST24-10") {
        SUSPEND_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon or Tamers to suspend (it can't unsuspend until their turn ends)",
                "レストさせる相手のデジモン/テイマーを1体選ぶ（相手のターン終了までアクティブにならない）",
                "選擇要使其休息的對方1隻數碼寶貝或馴獸師（在對方回合結束前使其無法為活動狀態）",
                "选择对方的1只数码宝贝或驯兽师，将其转换为休息状态（直到对方的回合结束为止使其无法转换为活跃状态）",
        ),
        DIGIVOLVE_GATE: PromptRef (
            "Trash 2 bottom face-down cards from under your Tamers, so this Digimon digivolves into a [DATA SQUAD] trait Digimon card in your hand without paying the cost?",
                "自分のテイマーの下にある裏向きのカードを下から2枚破棄して、このデジモンを手札の特徴「セイバーズ」を持つデジモンカードにコストを支払わず進化させる？",
                "從最下面廢除2張我方馴獸師下面背面朝上的卡片，使此數碼寶貝不需耗費消耗值進化成手牌中擁有「拯救隊」特徵的數碼寶貝卡？",
                "丢弃我方驯兽师下方正面朝下的卡牌中最下方的2张，使此数码宝贝不支付费用进化成手牌中拥有“拯救队”特征的数码宝贝卡牌？",
        ),
        DIGIVOLVE_PICK: PromptRef (
            "Choose the [DATA SQUAD] trait Digimon card to digivolve into without paying the cost",
                "コストを支払わず進化する、特徴「セイバーズ」を持つデジモンカードを1枚選ぶ",
                "可選擇手牌中1張擁有「拯救隊」特徵的數碼寶貝卡，不需耗費消耗值進化成該卡",
                "可以选择手牌中1张拥有“拯救队”特征的数码宝贝卡牌，不支付费用进化成该卡牌",
        ),
        LEAVE_GATE: PromptRef (
            "Trash the bottom face-down card from under one of your Tamers so this Digimon doesn't leave the battle area?",
                "自分のテイマーの下にある裏向きのカードを下から1枚破棄して、このデジモンをバトルエリアから離れなくする？",
                "從最下面廢除 1 張你的馴獸師下面背面朝上的卡片，讓此數碼寶貝不離開戰鬥區？",
                "丢弃我方驯兽师下方正面朝下的卡牌中最下方的1张，使此数码宝贝不离开战斗区？",
        ),
    }
    st24_11("ST24-11") {
        SUSPEND_PICK: PromptRef (
            "Choose up to 2 of your opponent's Digimon or Tamers to suspend",
                "レストさせる相手のデジモン/テイマーを2体まで選ぶ",
                "選擇要使其休息的對方至多2隻數碼寶貝/馴獸師",
                "选择要转换为休息状态的对方最多2只数码宝贝/驯兽师",
        ),
        LOCK_GATE: PromptRef (
            "Trash the bottom face-down card from under one of your Tamers, so none of your opponent's Digimon can unsuspend until their turn ends?",
                "自分のテイマーの下にある裏向きのカードを下から1枚破棄して、相手のターン終了まで相手のデジモン全てをアクティブにならなくする？",
                "從最下面廢除1張我方馴獸師下面背面朝上的卡片，在對方回合結束前，使對方全數數碼寶貝無法置為活動狀態？",
                "丢弃我方驯兽师下方正面朝下的卡牌中最下方的1张，直到对方的回合结束为止，使对方的所有数码宝贝无法转换为活跃状态？",
        ),
    }
    st24_12("ST24-12") {
        COST_GATE: PromptRef (
            "Trash the bottom face-down card from under 1 of your Tamers to return 1 [DATA SQUAD] trait Digimon card from your trash to your hand?",
                "自分のテイマーの下にある裏向きのカードを下から1枚破棄して、自分のトラッシュから特徴「セイバーズ」を持つデジモンカード1枚を手札に戻す？",
                "從最下面廢除1張我方馴獸師下面背面朝上的卡片，將我方廢卡區中1張擁有「拯救隊」特徵的數碼寶貝卡片放回手牌？",
                "丢弃我方驯兽师下方正面朝下的卡牌中最下方的1张，将我方废弃区中1张拥有“拯救队”特征的数码宝贝卡牌放回到手牌中？",
        ),
        RETURN_PICK: PromptRef (
            "Choose 1 [DATA SQUAD] trait Digimon card in your trash to return to your hand",
                "自分のトラッシュから手札に戻す、特徴「セイバーズ」を持つデジモンカード1枚を選ぶ",
                "選擇我方廢卡區中1張擁有「拯救隊」特徵的數碼寶貝卡片，放回手牌",
                "选择我方废弃区中1张拥有“拯救队”特征的数码宝贝卡牌，放回到手牌中",
        ),
        DELETE_LV3: PromptRef (
            "Delete 1 of your opponent's level 3 Digimon",
                "Lv.3の相手のデジモン1体を消滅させる",
                "消滅對方 1 隻 Lv.3 的數碼寶貝",
                "消灭对方 1 只 Lv.3 的数码宝贝",
        ),
    }
    st24_13("ST24-13") {
        PLACE_GATE: PromptRef (
            "Place the top card of your deck face down under [Marcus Damon & Thomas H. Norstein]?",
                "デッキの上から1枚を「大門大＆トーマ・H・ノルシュタイン」の下に裏向きで置く？",
                "從我方卡組最上面將1張卡片背面朝上放置在「大門大＆托馬・H・諾史丁」下面？",
                "将卡组最上方的 1 张卡牌正面朝下置于“大门大＆托马・H・诺尔修坦”下方？",
        ),
        SUSPEND_GATE: PromptRef (
            "Suspend [Marcus Damon & Thomas H. Norstein] to give 1 of your [DATA SQUAD] trait Digimon ＜Jamming＞ for the turn?",
                "「大門大＆トーマ・H・ノルシュタイン」をレストさせて、ターン終了まで、特徴「セイバーズ」を持つ自分のデジモン1体に≪ジャミング≫を与える？",
                "使「大門大＆托馬・H・諾史丁」休息，在回合結束前，使我方 1 隻擁有「拯救隊」特徵的數碼寶貝獲得《干擾》？",
                "将“大门大＆托马・H・诺尔修坦”转换为休息状态，直到回合结束为止，使我方1只拥有“拯救队”特征的数码宝贝获得《干扰》效果？",
        ),
        JAMMING_TARGET: PromptRef (
            "Choose 1 of your [DATA SQUAD] trait Digimon to gain ＜Jamming＞ for the turn",
                "ターン終了まで、≪ジャミング≫を得る特徴「セイバーズ」を持つ自分のデジモンを1体選ぶ",
                "選擇我方 1 隻擁有「拯救隊」特徵的數碼寶貝，在回合結束前獲得《干擾》",
                "选择我方 1 只拥有“拯救队”特征的数码宝贝，直到回合结束为止获得《干扰》",
        ),
    }
    st24_14("ST24-14") {
        PLACE_GATE: PromptRef (
            "Place the top card of your deck face down under [Yoshino Fujieda & Keenan Crier]?",
                "自分のデッキの上から1枚を「藤枝淑乃＆イクト」の下に裏向きで置く？",
                "從我方卡組最上面將1張卡片背面朝上放置在「藤枝淑乃＆郁人」下面？",
                "将我方卡组最上方的1张卡牌正面朝下置于“藤枝淑乃＆郁人”下方？",
        ),
        SUSPEND_GATE: PromptRef (
            "Suspend [Yoshino Fujieda & Keenan Crier] to suspend 1 of your opponent's Digimon?",
                "「藤枝淑乃＆イクト」をレストさせて、相手のデジモン1体をレストさせる？",
                "使「藤枝淑乃＆郁人」休息，使對方 1 隻數碼寶貝休息？",
                "使“藤枝淑乃＆郁人”转换为休息状态，并将对方 1 只数码宝贝转换为休息状态？",
        ),
        SUSPEND_TARGET: PromptRef (
            "Choose 1 of your opponent's Digimon to suspend",
                "レストさせる相手のデジモンを1体選ぶ",
                "選擇要休息的 1 隻對方數碼寶貝",
                "选择要转换为休息状态的 1 只对方数码宝贝",
        ),
    }
    st24_15("ST24-15") {
        PLAY_GATE: PromptRef (
            "Play 1 [DATA SQUAD] trait card with a play cost of 4 or less from your hand or trash without paying the cost?",
                "自分の手札/トラッシュから、特徴「セイバーズ」を持つ登場コスト4以下のカードを1枚、コストを支払わず登場させる？",
                "從我方手牌/廢卡區中，使1張擁有「拯救隊」特徵且登場消耗值4以下的卡片不需耗費消耗值登場？",
                "从我方手牌/废弃区中，不支付费用登场1张拥有“拯救队”特征且登场费用不高于4的卡牌？",
        ),
        TUCK_GATE: PromptRef (
            "Place this card from the battle area face down under your [DATA SQUAD] trait Tamer to draw 1 card and gain 1 memory?",
                "バトルエリアのこのカードを特徴「セイバーズ」を持つ自分のテイマーの下に裏向きで置いて、≪1ドロー≫、メモリー+1？",
                "將戰鬥區的此卡片背面朝上放置在我方擁有「拯救隊」特徵的馴獸師下面，《1抽》、記憶體+1？",
                "将战斗区中的此卡牌正面朝下置于我方拥有“拯救队”特征的驯兽师下方，并《抽1张卡》，内存值+1？",
        ),
        TUCK_TAMER_PICK: PromptRef (
            "Choose 1 of your Tamers with the [DATA SQUAD] trait to place this card under",
                "このカードを下に置く、特徴「セイバーズ」を持つ自分のテイマー1体を選ぶ",
                "選擇要將此卡片放置在其下面的我方1隻擁有「拯救隊」特徵的馴獸師",
                "选择要将此卡牌置于其下方的我方1张拥有“拯救队”特征的驯兽师",
        ),
    }
    st3_08("ST3-08") {
        DEBUFF_PROMPT: PromptRef (
            "Choose 1 of your opponent's Digimon to get -1000 DP for the turn",
                "このターンの間、DPを-1000する相手のデジモン1体を選ぶ",
                "選擇對方1隻數碼寶貝，此回合內使其DP值-1000",
                "选择对方1只数码宝贝，本回合中使其DP-1000",
        ),
    }
    st3_11("ST3-11") {
        DEBUFF_PROMPT: PromptRef (
            "Choose 1 of your opponent's Digimon to get -4000 DP for the turn",
                "このターンの間、DPを-4000する相手のデジモン1体を選ぶ",
                "選擇對方1隻數碼寶貝，此回合內使其DP值-4000",
                "选择对方1只数码宝贝，本回合中使其DP-4000",
        ),
    }
    st3_13("ST3-13") {
        BUFF_PROMPT: PromptRef (
            "Choose 1 of your Digimon to get +3000 DP for the turn",
                "このターンの間、DPを+3000する自分のデジモン1体を選ぶ",
                "選擇我方1隻數碼寶貝，這個回合，其DP值+3000",
                "选择我方1只数码宝贝，本回合中，其DP+3000",
        ),
    }
    st3_14("ST3-14") {
        DEBUFF_PROMPT: PromptRef (
            "Choose 1 of your opponent's Digimon to get -2000 DP for the turn",
                "このターンの間、DPを-2000する相手のデジモン1体を選ぶ",
                "選擇對方1隻數碼寶貝，此回合內使其DP值-2000",
                "选择对方1只数码宝贝，本回合中使其DP-2000",
        ),
    }
    st3_15("ST3-15") {
        SA_MINUS3_PROMPT: PromptRef (
            "Choose 1 of your opponent's Digimon to gain Security Attack -3 until the end of your opponent's next turn",
                "相手のデジモンを1体選び、次の相手ターン終了時まで≪セキュリティアタック-3≫を与える",
                "選擇 1 隻對方數碼寶貝，在下一個對方回合結束前造成《安全區攻擊-3》",
                "选择 1 只对方数码宝贝，直到下个对方的回合结束时为止给与《安防攻击-3》效果",
        ),
    }
    st3_16("ST3-16") {
        DEBUFF_PROMPT: PromptRef (
            "Choose 1 of your opponent's Digimon to get -10000 DP for the turn",
                "このターンの間、DPを-10000する相手のデジモン1体を選ぶ",
                "選擇對方1隻數碼寶貝，這個回合，其DP值-10000",
                "选择对方1只数码宝贝，本回合中，其DP-10000",
        ),
    }
    st4_10("ST4-10") {
        PICK_LV6: PromptRef (
            "Add 1 level 6 or higher Digimon from the revealed cards to your hand",
                "オープンした中からLv.6以上のデジモンを1枚手札に加える",
                "將翻開的卡片中1張Lv.6以上的數碼寶貝卡加入手牌",
                "将翻开的卡牌中1张Lv.6或更高等级的数码宝贝卡牌加入手牌",
        ),
    }
    st4_12("ST4-12") {
        RESTRICT_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon that can't attack or block until the end of their next turn",
                "次の相手のターン終了時まで、アタックとブロックができなくなる相手のデジモン1体を選ぶ",
                "選擇對方1隻數碼寶貝，在下一個對方回合結束前，其無法攻擊和格擋",
                "选择对方1只数码宝贝，直到下个对方的回合结束时为止，其无法进行攻击和阻挡",
        ),
    }
    st4_13("ST4-13") {
        MAIN_GATE: PromptRef (
            "Trash 2 of this Digimon's digivolution cards (＜Digi-Burst 2＞) to suspend 1 of your opponent's Digimon?",
                "このデジモンの進化元を、選んで2枚破棄して（≪デジバースト2≫）、相手のデジモン1体をレストさせる？",
                "廢除此數碼寶貝的 2 張進化元（《數碼爆裂2》），使 1 隻對方數碼寶貝休息？",
                "丢弃此数码宝贝的 2 张进化源（≪数码爆裂2≫），将 1 只对方数码宝贝转换为休息状态？",
        ),
        SUSPEND_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to suspend",
                "レストさせる相手のデジモンを1体選ぶ",
                "選擇 1 隻對方的數碼寶貝使其休息",
                "选择 1 只对方的数码宝贝将其转换为休息状态",
        ),
    }
    st4_14("ST4-14") {
        SUSPEND_GATE: PromptRef (
            "Suspend this Tamer to gain 1 memory?",
                "このテイマーをレストさせて、メモリー+1？",
                "使此馴獸師休息，記憶體+1？",
                "将此驯兽师转换为休息状态，并使内存值+1？",
        ),
    }
    st4_15("ST4-15") {
        SUSPEND_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to suspend",
                "レストさせる相手のデジモンを1体選ぶ",
                "選擇 1 隻對方的數碼寶貝使其休息",
                "选择 1 只对方的数码宝贝将其转换为休息状态",
        ),
    }
    st4_16("ST4-16") {
        BOUNCE_PICK: PromptRef (
            "Choose 1 of your opponent's suspended Digimon to return to their hand",
                "手札に戻す相手のレスト状態のデジモンを1体選ぶ",
                "選擇要放回手牌的對方1隻休息狀態的數碼寶貝",
                "选择要放回到其手牌中的对方1只处于休息状态的数码宝贝",
        ),
    }
    st5_09("ST5-09") {
        BLOCKER_PICK: PromptRef (
            "Choose 1 of your Digimon to gain <Blocker> until your opponent's next turn ends",
                "次の相手のターン終了時まで≪ブロッカー≫を得る自分のデジモン1体を選ぶ",
                "選擇 1 隻我方數碼寶貝，使其獲得《格擋》直到下一個對方回合結束",
                "选择 1 只我方数码宝贝，使其获得《阻挡者》直到下个对方的回合结束",
        ),
    }
    st5_12("ST5-12") {
        REBOOT_PICK: PromptRef (
            "Choose up to 2 of your Digimon to gain <Reboot> until your opponent's next turn ends",
                "次の相手のターン終了時まで≪再起動≫を得る自分のデジモンを2体まで選ぶ",
                "選擇我方至多2隻數碼寶貝，在下一個對方回合結束前使其獲得《再起動》",
                "选择最多 2 只我方数码宝贝，使其获得《重启》直到下个对方的回合结束",
        ),
    }
    st5_13("ST5-13") {
        MAIN_GATE: PromptRef (
            "Trash 2 of this Digimon's digivolution cards (＜Digi-Burst 2＞) to give 1 of your Digimon +4000 DP until the end of your opponent's next turn?",
                "このデジモンの進化元を、選んで2枚破棄して（≪デジバースト2≫）、相手の次のターン終了まで、自分のデジモン1体をDP+4000する？",
                "廢除此數碼寶貝的2張進化元卡（《數碼爆裂2》），在下一個對方回合結束前，我方1隻數碼寶貝的DP值+4000？",
                "丢弃此数码宝贝的2张进化源（《数码爆裂2》），直到下个对方的回合结束时为止，我方1只数码宝贝的DP+4000？",
        ),
        DP_BUFF_PICK: PromptRef (
            "Choose 1 of your Digimon to gain +4000 DP until your opponent's next turn ends",
                "次の相手のターン終了時までDPを+4000する自分のデジモン1体を選ぶ",
                "選擇我方1隻數碼寶貝，使其在下一個對方回合結束前DP值+4000",
                "选择我方1只数码宝贝，使其直到下个对方的回合结束时为止DP+4000",
        ),
    }
    st5_14("ST5-14") {
        SUSPEND_GATE: PromptRef (
            "Suspend this Tamer to unsuspend 1 of your Digimon?",
                "このテイマーをレストさせて、自分のデジモン1体をアクティブにする？",
                "使此馴獸師休息，將我方1隻數碼寶貝置為活動狀態？",
                "将此驯兽师转换为休息状态，并将我方1只数码宝贝转换为活跃状态？",
        ),
        UNSUSPEND_PICK: PromptRef (
            "Choose 1 of your Digimon to unsuspend",
                "アクティブにする自分のデジモンを1体選ぶ",
                "選擇 1 隻我方數碼寶貝使其置為活動狀態",
                "选择 1 只我方数码宝贝使其转换为活跃状态",
        ),
    }
    st5_15("ST5-15") {
        DE_DIGIVOLVE_PICK: PromptRef (
            "Choose up to 2 of your opponent's Digimon to trigger <De-Digivolve 1>",
                "≪退化1≫を発動する相手のデジモンを最大2体選ぶ",
                "選擇對方至多2隻數碼寶貝，將其《退化1》",
                "选择最多 2 只对方的数码宝贝触发《退化1》",
        ),
    }
    st5_16("ST5-16") {
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with a play cost of 7 or less to delete",
                "消滅させる相手のデジモン（登場コスト7以下）を1体選ぶ",
                "選擇對方1隻登場消耗值7以下的數碼寶貝並消滅",
                "选择对方1只登场费用不高于7的数码宝贝并消灭",
        ),
    }
    st6_04("ST6-04") {
        RETURN_GATE: PromptRef (
            "Return 1 purple Option card with a memory cost of 1 or 7 from your trash to your hand?",
                "自分のトラッシュから、使用コスト1か7の紫のオプションカード1枚を手札に戻す？",
                "從我方廢卡區中，將1張使用消耗值為1或7的紫色行動卡放回手牌？",
                "从我方的废弃区中，将1张费用为1或7的紫色选项卡牌放回到手牌中？",
        ),
        RETURN_PICK: PromptRef (
            "Choose 1 purple Option card (memory cost 1 or 7) from your trash to return to your hand",
                "自分のトラッシュから手札に戻す、使用コスト1か7の紫のオプションカード1枚を選ぶ",
                "選擇我方廢卡區中1張使用消耗值為1或7的紫色行動卡，放回手牌",
                "选择我方废弃区中1张费用为1或7的紫色选项卡牌，放回到手牌中",
        ),
    }
    st6_10("ST6-10") {
        RETURN_GATE: PromptRef (
            "Return 1 purple Digimon card from your trash to your hand?",
                "自分のトラッシュから紫のデジモンカード1枚を手札に戻す？",
                "從我方廢卡區中，將1張紫色數碼寶貝卡片放回手牌？",
                "从我方的废弃区中，将1张紫色数码宝贝卡牌放回到手牌中？",
        ),
        RETURN_PICK: PromptRef (
            "Choose 1 purple Digimon card from your trash to return to your hand",
                "自分のトラッシュから手札に戻す紫のデジモンカード1枚を選ぶ",
                "選擇我方廢卡區中1張紫色數碼寶貝卡片，放回手牌",
                "选择我方废弃区中1张紫色数码宝贝卡牌，放回到手牌中",
        ),
    }
    st6_12("ST6-12") {
        RETALIATION_PICK: PromptRef (
            "Choose up to 2 of your Digimon to gain <Retaliation> until your opponent's next turn ends",
                "次の相手のターン終了時まで≪道連れ≫を得る自分のデジモン2体までを選ぶ",
                "選擇我方至多2隻數碼寶貝，使其在下一個對方回合結束前獲得《同行》",
                "选择我方最多2只数码宝贝，使其直到下个对方的回合结束时为止获得《同归于尽》",
        ),
    }
    st6_13("ST6-13") {
        MAIN_GATE: PromptRef (
            "Trash 2 of this Digimon's digivolution cards (＜Digi-Burst 2＞) to play 1 purple level 3 Digimon card from your trash without paying its memory cost?",
                "このデジモンの進化元を選んで2枚破棄し（≪デジバースト2≫）、自分のトラッシュから紫のLv.3のデジモンカード1枚をコストを支払わずに登場させる？",
                "廢除此數碼寶貝的2張進化元卡片（《數碼爆裂2》），從我方廢卡區中使1張紫色Lv.3數碼寶貝卡片不需耗費消耗值登場？",
                "丢弃此数码宝贝的2张进化源（《数码爆裂2》），从我方废弃区中不支付费用登场1张紫色Lv.3数码宝贝卡牌？",
        ),
        PLAY_PICK: PromptRef (
            "Choose 1 purple level 3 Digimon card from your trash to play without paying its memory cost",
                "自分のトラッシュから、コストを支払わずに登場させる紫のLv.3のデジモンカード1枚を選ぶ",
                "選擇我方廢卡區中1張紫色Lv.3數碼寶貝卡片，不需耗費消耗值登場",
                "选择我方废弃区中1张紫色Lv.3数码宝贝卡牌，不支付费用登场",
        ),
    }
    st6_14("ST6-14") {
        SUSPEND_GATE: PromptRef (
            "Suspend this Tamer to gain 1 memory?",
                "このテイマーをレストさせて、メモリー+1？",
                "使此馴獸師休息，記憶體+1？",
                "将此驯兽师转换为休息状态，并使内存值+1？",
        ),
    }
    st6_15("ST6-15") {
        SACRIFICE_GATE: PromptRef (
            "Delete 1 of your Digimon to delete 1 of your opponent's level 4 or lower Digimon?",
                "自分のデジモン1体を消滅させて、相手のLv.4以下のデジモン1体を消滅させる？",
                "消滅我方1隻數碼寶貝，並消滅對方1隻Lv.4以下的數碼寶貝？",
                "消灭我方1只数码宝贝，并消灭对方1只等级不高于Lv.4的数码宝贝？",
        ),
        SACRIFICE_PICK: PromptRef (
            "Choose 1 of your Digimon to delete as the cost",
                "コストとして消滅させる自分のデジモンを1体選ぶ",
                "選擇 1 隻我方數碼寶貝作為費用消滅",
                "选择 1 只我方数码宝贝作为费用消灭",
        ),
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Level 4 or lower Digimon to delete",
                "消滅させる相手のLv.4以下のデジモンを1体選ぶ",
                "選擇對方1隻Lv.4以下的數碼寶貝並消滅",
                "选择对方1只等级不高于Lv.4的数码宝贝并消灭",
        ),
    }
    st6_16("ST6-16") {
        LV3_PICK: PromptRef (
            "Choose up to 1 purple level 3 Digimon card from your trash to play without paying its memory cost ([On Play] effects do not activate)",
                "自分のトラッシュから、コストを支払わずに登場させる紫のLv.3のデジモンカード1枚までを選ぶ（【登場時】効果は発揮しない）",
                "選擇我方廢卡區中至多1張紫色Lv.3數碼寶貝卡片，不需耗費消耗值登場（不會發揮【登場時】效果）",
                "选择我方废弃区中最多1张紫色Lv.3数码宝贝卡牌，不支付费用登场（不发动【登场时】效果）",
        ),
        LV4_PICK: PromptRef (
            "Choose up to 1 purple level 4 Digimon card from your trash to play without paying its memory cost ([On Play] effects do not activate)",
                "自分のトラッシュから、コストを支払わずに登場させる紫のLv.4のデジモンカード1枚までを選ぶ（【登場時】効果は発揮しない）",
                "選擇我方廢卡區中至多1張紫色Lv.4數碼寶貝卡片，不需耗費消耗值登場（不會發揮【登場時】效果）",
                "选择我方废弃区中最多1张紫色Lv.4数码宝贝卡牌，不支付费用登场（不发动【登场时】效果）",
        ),
        SEC_PICK: PromptRef (
            "Choose up to 1 purple level 4 or lower Digimon card from your trash to play without paying its memory cost ([On Play] effects do not activate)",
                "自分のトラッシュから、コストを支払わずに登場させる紫のLv.4以下のデジモンカード1枚までを選ぶ（【登場時】効果は発揮しない）",
                "選擇我方廢卡區中至多1張紫色Lv.4以下數碼寶貝卡片，不需耗費消耗值登場（不會發揮【登場時】效果）",
                "选择我方废弃区中最多1张紫色等级不高于Lv.4数码宝贝卡牌，不支付费用登场（不发动【登场时】效果）",
        ),
    }
    st7_06("ST7-06") {
        DELETE_4000: PromptRef (
            "Choose 1 of your opponent's Digimon with 4000 DP or less to delete",
                "消滅させるDP4000以下の相手のデジモン1体を選ぶ",
                "選擇要消滅的對方1隻DP值4000以下的數碼寶貝",
                "选择要消灭的对方1只DP不高于4000的数码宝贝",
        ),
    }
    st7_07("ST7-07") {
        DELETE_5000: PromptRef (
            "Choose an opponent's Digimon with 5000 DP or less to delete",
                "DP5000以下の相手のデジモン1体を選び、消滅させる",
                "選擇要消滅的對方1隻DP值5000以下數碼寶貝",
                "选择要消灭的对方1只DP不高于5000的数码宝贝",
        ),
    }
    st7_08("ST7-08") {
        DELETE_3000: PromptRef (
            "Choose 1 of your opponent's Digimon whose DP is at or below this effect's DP deletion maximum (base 3000 DP) to delete.",
                "この効果のDP上限（基本DP3000）以下の相手のデジモン1体を選び、消滅させる。",
                "選擇對方1隻DP值在此效果DP值上限（基本為3000）以下的數碼寶貝並消滅。",
                "选择对方1只DP不高于此效果DP上限（基础为3000）的数码宝贝并消灭。",
        ),
    }
    st7_09("ST7-09") {
        DELETE_4000: PromptRef (
            "Choose 1 of your opponent's Digimon with 4000 DP or less to delete",
                "消滅させるDP4000以下の相手のデジモン1体を選ぶ",
                "選擇要消滅的對方1隻DP值4000以下的數碼寶貝",
                "选择要消灭的对方1只DP不高于4000的数码宝贝",
        ),
    }
    st7_11("ST7-11") {
        BUFF_2000: PromptRef (
            "Choose 1 of your Digimon to get +2000 DP for the turn",
                "このターンの間、DPを+2000する自分のデジモン1体を選ぶ",
                "選擇我方1隻數碼寶貝，使其此回合內DP值+2000",
                "选择我方1只数码宝贝，使其本回合中DP+2000",
        ),
        GRANT_SEC_ATTACK: PromptRef (
            "If your security-card count is less than or equal to your opponent's, choose 1 of your Digimon to gain ＜Security Attack +1＞ for the turn",
                "自分のセキュリティの枚数が相手以下のとき、このターンの間≪セキュリティアタック+1≫を得る自分のデジモン1体を選ぶ",
                "若我方安全區卡片張數少於等於對方，選擇我方1隻數碼寶貝，使其在這個回合獲得《安全區攻擊+1》",
                "若我方安防卡牌张数不多于对方，选择我方1只数码宝贝，使其本回合中获得《安防攻击+1》",
        ),
    }
    st7_12("ST7-12") {
        CHOOSE_SUBSET: PromptRef (
            "Choose any number of your opponent's Digimon whose total DP is 8000 or less to delete",
                "DPの合計が8000以下になるように、消滅させる相手のデジモンを選ぶ",
                "選擇對方DP值合計8000以下的數碼寶貝，消滅全數所選擇的數碼寶貝",
                "选择对方DP合计不高于8000的数码宝贝，消灭所有被选中的数码宝贝",
        ),
    }
    st8_03("ST8-03") {
        ADD_DRAMON: PromptRef (
            "Choose 1 revealed Digimon card with [Dramon] in its name to add to your hand",
                "オープンした中から、名称に「ドラモン」を含むデジモンカード1枚を手札に加えるために選ぶ",
                "選擇翻開卡片中1張名稱含有「龍獸」的數碼寶貝卡片，加入手牌",
                "选择翻开卡牌中1张名称中包含“龙兽”的数码宝贝卡牌，加入手牌",
        ),
    }
    st8_05("ST8-05") {
        BOUNCE_LV3: PromptRef (
            "Choose an opponent's level 3 Digimon to return to its owner's hand",
                "手札に戻すLv.3の相手のデジモン1体を選ぶ",
                "選擇對方1隻Lv.3的數碼寶貝，放回手牌",
                "选择对方1只Lv.3的数码宝贝，放回到其手牌中",
        ),
    }
    st8_10("ST8-10") {
        BOUNCE_LV4: PromptRef (
            "Choose an opponent's level 4 or lower Digimon to return to its owner's hand",
                "Lv.4以下の相手のデジモン1体を選び、手札に戻す",
                "選擇要放回手牌的對方1隻Lv.4以下數碼寶貝",
                "选择要放回到其手牌中的对方1只等级不高于Lv.4的数码宝贝",
        ),
    }
    st8_11("ST8-11") {
        UNSUSPEND_BLUE: PromptRef (
            "Choose 1 of your blue Digimon to unsuspend",
                "青の自分のデジモン1体を選び、アクティブにする",
                "選擇我方一隻藍色數碼寶貝將其置為活動狀態",
                "选择我方一只蓝色数码宝贝将其转换为活跃状态",
        ),
    }
    st8_12("ST8-12") {
        BOUNCE_LV6: PromptRef (
            "Choose 1 of your opponent's level 6 or lower Digimon to return to its owner's hand",
                "手札に戻すLv.6以下の相手のデジモン1体を選ぶ",
                "選擇對方1隻Lv.6以下的數碼寶貝，放回手牌",
                "选择对方1只等级不高于Lv.6的数码宝贝，放回到其手牌中",
        ),
    }
    st9_02("ST9-02") {
        ADD_FREE: PromptRef (
            "Choose a card with [Free] in its traits to add to your hand",
                "特徴に「フリー」を持つカード1枚を選んで手札に加える",
                "選擇1張擁有「自由種」特徵的卡片加入手牌",
                "选择1张拥有“自由”特征的卡牌加入手牌",
        ),
    }
    st9_05("ST9-05") {
        RETURN_TO_DECK: PromptRef (
            "Choose an opponent's Digimon with 6000 DP or less to return to the bottom of its owner's deck",
                "DP6000以下の相手のデジモン1体を選び、デッキの下に戻す",
                "選擇對方1隻DP值6000以下的數碼寶貝，放回卡組下面",
                "选择对方1只DP不高于6000的数码宝贝，放回到其卡组最下方",
        ),
    }
    st9_06("ST9-06") {
        PLAY_BLUE: PromptRef (
            "Choose up to 1 level 4 or lower blue Digimon card from this Digimon's digivolution cards to play without paying its memory cost",
                "このデジモンの進化元から、コストを支払わずに登場させるLv.4以下の青のデジモンカード1枚までを選ぶ",
                "選擇此數碼寶貝進化元中至多1張Lv.4以下的藍色數碼寶貝卡片，不需耗費消耗值登場",
                "选择此数码宝贝进化源中最多1张等级不高于Lv.4的蓝色数码宝贝卡牌，不支付费用登场",
        ),
        PLAY_GREEN: PromptRef (
            "Choose up to 1 level 4 or lower green Digimon card from this Digimon's digivolution cards to play without paying its memory cost",
                "このデジモンの進化元から、コストを支払わずに登場させるLv.4以下の緑のデジモンカード1枚までを選ぶ",
                "選擇此數碼寶貝進化元中至多1張Lv.4以下的綠色數碼寶貝卡片，不需耗費消耗值登場",
                "选择此数码宝贝进化源中最多1张等级不高于Lv.4的绿色数码宝贝卡牌，不支付费用登场",
        ),
    }
    st9_10("ST9-10") {
        SUSPEND_OPP: PromptRef (
            "Choose 1 of your opponent's Digimon to suspend",
                "相手デジモン1体を選んでレストさせる",
                "選擇要使其休息的對方1隻數碼寶貝",
                "选择对方一只数码宝贝将其转换为休息状态",
        ),
    }
    st9_11("ST9-11") {
        SUSPEND_OPP: PromptRef (
            "Choose 1 of your opponent's Digimon to suspend. If DNA digivolving, that Digimon also cannot unsuspend during its owner's next unsuspend phase",
                "相手のデジモン1体を選び、レストさせる。ジョグレス進化していたとき、次の相手のアクティブフェイズでは、そのデジモンはアクティブにならない",
                "選擇對方1隻數碼寶貝並使其休息。合體進化時，在對方下一個活動階段，該數碼寶貝無法置為活動狀態",
                "选择对方1只数码宝贝并将其转换为休息状态。当进行了合步进化时，下个对方的激活阶段中，该数码宝贝将无法转换为活跃状态",
        ),
    }
    st9_14("ST9-14") {
        SUSPEND_TARGET: PromptRef (
            "Choose 1 of your opponent's Digimon to suspend",
                "相手デジモン1体を選んでレストさせる",
                "選擇對方1隻數碼寶貝並使其休息",
                "选择对方一只数码宝贝将其转换为休息状态",
        ),
        BOUNCE_SUSPENDED: PromptRef (
            "Choose 1 of your opponent's suspended Digimon to return to its owner's hand",
                "相手のレスト状態のデジモン1体を選んで手札に戻す",
                "選擇對方1隻休息狀態的數碼寶貝，放回手牌",
                "选择对方1只处于休息状态的数码宝贝，放回到其手牌中",
        ),
    }
    st9_15("ST9-15") {
        BUFF_2000: PromptRef (
            "Choose 1 of your Digimon to get +2000 DP for the turn",
                "このターンの間、DPを+2000する自分のデジモン1体を選ぶ",
                "選擇我方1隻數碼寶貝，這個回合，其DP值+2000",
                "选择我方1只数码宝贝，本回合中，其DP+2000",
        ),
        GRANT_PIERCING: PromptRef (
            "Choose 1 of your Digimon to gain <Piercing> for the turn",
                "このターンの間、≪貫通≫を得る自分のデジモン1体を選ぶ",
                "選擇我方1隻數碼寶貝，這個回合，其獲得《貫通》",
                "选择我方1只数码宝贝，本回合中，其获得《贯通》效果",
        ),
    }
