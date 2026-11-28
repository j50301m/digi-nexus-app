    st12_15("ST12-15") {
        DELAY_GATE: PromptRef (
            "Trash [From Master to Disciple] in your battle area to reduce the digivolution cost by 1 the next time one of your Digimon digivolves this turn?",
                "自分のバトルエリアの「師弟の旅路」を破棄して、このターンの間、次に自分のデジモンが進化するとき、支払う進化コストを-1する？",
                "廢除我方戰鬥區的「師徒的旅程」，這個回合，下次我方數碼寶貝進化時，需耗費的進化消耗值-1？",
                "丢弃我方战斗区的“师徒的旅程”，本回合中，当下次我方的数码宝贝将要进化时，需支付的进化费用-1？",
        ),
    }
    st12_16("ST12-16") {
        DELETE_LE13: PromptRef (
            "Delete 1 of your opponent's Digimon with a play cost of 13 or less",
                "登場コスト13以下の相手のデジモン1体を消滅させる",
                "消滅對方1隻登場消耗值13以下的數碼寶貝",
                "消灭对方1只登场费用不高于13的数码宝贝",
        ),
    }
    st13_02("ST13-02") {
        DELETE_LE3000: PromptRef (
            "Delete 1 of your opponent's Digimon with 3000 DP or less",
                "DP3000以下の相手のデジモン1体を消滅させる",
                "消滅對方1隻DP值3000以下的數碼寶貝",
                "消灭对方1只DP不高于3000的数码宝贝",
        ),
    }
    st13_03("ST13-03") {
        DELETE_LE5000: PromptRef (
            "Delete 1 of your opponent's Digimon with 5000 DP or less",
                "DP5000以下の相手のデジモン1体を消滅させる",
                "消滅對方1隻DP值5000以下的數碼寶貝",
                "消灭对方1只DP不高于5000的数码宝贝",
        ),
        DELETE_LE3000: PromptRef (
            "Delete 1 of your opponent's Digimon with 3000 DP or less",
                "DP3000以下の相手のデジモン1体を消滅させる",
                "消滅對方1隻DP值3000以下的數碼寶貝",
                "消灭对方1只DP不高于3000的数码宝贝",
        ),
    }
    st13_06("ST13-06") {
        DELETE_LE20: PromptRef (
            "Delete opponent's Digimon with a play cost of 20 or less (1 per 4 digivolution cards)",
                "このデジモンの進化元4枚ごとに、登場コスト20以下の相手のデジモン1体を消滅させる",
                "此數碼寶貝每有4張進化元，消滅對方1隻登場消耗值20以下的數碼寶貝",
                "此数码宝贝每有4张进化源，消灭对方1只登场费用不高于20的数码宝贝",
        ),
    }
    st13_11("ST13-11") {
        PLACE_UNDER_GATE: PromptRef (
            "Place this Digimon under another of your red or [Legend-Arms] Digimon to give 1 of your Digimon ＜Reboot＞ until the end of your opponent's next turn? Japanese text takes priority; the printed English omits next.",
            "このデジモンを赤か特徴に「Legend-Arms」を持つ他の自分のデジモンの進化元の下に置き、次の相手のターン終了まで自分のデジモン1体に≪再起動≫を与える？",
            "將此數碼寶貝放置在我方其他紅色或擁有「Legend-Arms」特徵的數碼寶貝進化元下面，使我方1隻數碼寶貝在下一個對方回合結束前獲得《再起動》？",
            "将此数码宝贝置于我方其他红色或拥有“Legend-Arms”特征的数码宝贝的进化源最下方，使我方1只数码宝贝直到下个对方的回合结束为止获得《重启》效果？",
        ),
        GRANT_REBOOT: PromptRef (
            "Choose 1 of your Digimon to give ＜Reboot＞ until the end of your opponent's next turn. Japanese text takes priority; the printed English omits next.",
                "次の相手のターン終了まで、≪再起動≫を得る自分のデジモン1体を選ぶ",
                "選擇我方1隻數碼寶貝，在下一個對方回合結束前，其獲得《再起動》",
                "选择我方1只数码宝贝，直到下个对方的回合结束为止，其获得《重启》效果",
        ),
    }
    st13_15("ST13-15") {
        DELETE_HIGHEST_DP: PromptRef (
            "Delete 1 of your opponent's Digimon with the highest DP",
                "最もDPの高い相手のデジモン1体を消滅させる",
                "消滅對方1隻DP值最高的數碼寶貝",
                "消灭对方1只DP最高的数码宝贝",
        ),
    }
    st13_16("ST13-16") {
        PLAY_LEGEND_ARMS: PromptRef (
            "You may play 1 Digimon card with the [Legend-Arms] trait and a play cost of 7 or less from your hand without paying the cost.",
                "自分の手札から特徴に「Legend-Arms」を持つ登場コスト7以下のデジモンカード1枚をコストを支払わずに登場できる。",
                "從我方手牌中，1張擁有「Legend-Arms」特徵且登場消耗值7以下的數碼寶貝卡可不需耗費消耗值登場。",
                "可以从我方手牌中，不支付费用登场1张拥有“Legend-Arms”特征且登场费用不高于7的数码宝贝卡牌。",
        ),
        DELAY_GATE: PromptRef (
            "Trash [Legend-Arms Alliance] in your battle area to reveal the top 4 cards of your deck and place them on the top or bottom of your deck in any order?",
                "バトルエリアの「矛盾共闘」を破棄して、自分のデッキの上から4枚オープンし、好きな順番でデッキの上か下だけに戻す？",
                "廢除戰鬥區的「矛盾共鬥」，從我方卡組最上面翻開4張卡片，依任意順序只放回卡組上面或下面？",
                "丢弃战斗区的“矛盾共斗”，翻开我方卡组最上方的4张卡牌，自选顺序仅放回到卡组最上方或最下方？",
        ),
    }
    st14_02("ST14-02") {
        PICK_BEELZEMON: PromptRef (
            "Choose a [Beelzemon] from your trash to digivolve into (or decline)",
                "自分のトラッシュから進化先の「ベルゼブモン」1枚を選ぶ（しなくてもよい）",
                "選擇我方廢卡區中要進化的 1 張「墮天地獄獸」（可不選）",
                "选择我方废弃区中要进化的 1 张“别西卜兽”（可不选）",
        ),
        DELETE_OPP_LV3: PromptRef (
            "Choose an opponent's level 3 Digimon to delete",
                "消滅させる相手のLv.3のデジモン1体を選ぶ",
                "選擇要消滅的對方 1 隻 Lv.3 的數碼寶貝",
                "选择要消灭的对方 1 只 Lv.3 的数码宝贝",
        ),
    }
    st14_07("ST14-07") {
        RECUR_GATE: PromptRef (
            "Play 1 [Beelzemon] from your trash without paying its memory cost?",
                "自分のトラッシュから「ベルゼブモン」1枚をコストを支払わずに登場させる？",
                "從我方廢卡區中，使1張「墮天地獄獸」不需耗費消耗值登場？",
                "从我方废弃区中，不支付费用登场1张“别西卜兽”？",
        ),
        PICK_BEELZEMON: PromptRef (
            "Choose 1 [Beelzemon] from your trash to play without paying its memory cost",
                "自分のトラッシュから、コストを支払わずに登場させる「ベルゼブモン」1枚を選ぶ",
                "選擇我方廢卡區中1張「墮天地獄獸」，不需耗費消耗值登場",
                "选择我方废弃区中1张“别西卜兽”，不支付费用登场",
        ),
    }
    st14_09("ST14-09") {
        RECUR_GATE: PromptRef (
            "You may play 1 [Impmon] from your trash without paying the cost; the Digimon played gains ＜Rush＞ for the turn.",
                "自分のトラッシュから「インプモン」1枚をコストを支払わず登場できる。このターンの間、そのデジモンは≪速攻≫を得る。",
                "從我方廢卡區中，1張「小妖獸」可不需耗費消耗值登場。此回合內，以此效果登場的數碼寶貝獲得《速攻》。",
                "可以从我方废弃区中，不支付费用登场1张“小妖兽”。本回合中，通过此效果登场的数码宝贝获得《速攻》效果。",
        ),
        PICK_IMPMON: PromptRef (
            "Choose 1 [Impmon] from your trash to play without paying the cost; it gains ＜Rush＞ for the turn.",
                "コストを支払わず登場させる、自分のトラッシュの「インプモン」1枚を選ぶ。このターンの間、そのデジモンは≪速攻≫を得る。",
                "選擇我方廢卡區1張「小妖獸」，不需耗費消耗值登場。此回合內，該數碼寶貝獲得《速攻》。",
                "选择我方废弃区1张“小妖兽”，不支付费用登场。本回合中，该数码宝贝获得《速攻》效果。",
        ),
    }
    st14_10("ST14-10") {
        DELETE_OPP: PromptRef (
            "Choose an opponent's Digimon to delete",
                "消滅させる相手のデジモンを選ぶ",
                "選擇要消滅的對方數碼寶貝",
                "选择要消灭的对方数码宝贝",
        ),
    }
    st14_11("ST14-11") {
        SUSPEND_GATE: PromptRef (
            "Suspend this Tamer to return 1 hand card to your deck top and gain 1 memory?",
                "このテイマーをレストさせることで、自分の手札1枚をデッキの上に戻し、メモリー+1？",
                "使此馴獸師休息，將手牌 1 張放回卡組上面，記憶體+1？",
                "将此驯兽师转换为休息状态，将手牌 1 张放回卡组最上方，内存值+1？",
        ),
        RETURN_HAND: PromptRef (
            "Choose a card from your hand to return to the top of your deck",
                "デッキの上に戻す自分の手札1枚を選ぶ",
                "選擇手牌中要放回卡組上面的卡片",
                "选择手牌中要放回卡组最上方的卡片",
        ),
    }
    st14_12("ST14-12") {
        DELETE_HIGHEST: PromptRef (
            "Choose an opponent's Digimon with the highest level to delete",
                "消滅させる最もLv.が高い相手のデジモン1体を選ぶ",
                "選擇對方1隻Lv.最高的數碼寶貝並消滅",
                "选择对方1只Lv.最高的数码宝贝并消灭",
        ),
        RETURN_TRASH: PromptRef (
            "Choose 1 purple Digimon card or purple Tamer card from your trash to return to your hand",
                "自分のトラッシュから手札に戻す、紫のデジモンカードか紫のテイマーカード1枚を選ぶ",
                "選擇我方廢卡區1張紫色數碼寶貝卡或紫色馴獸師卡，放回手牌",
                "选择我方废弃区1张紫色数码宝贝卡牌或紫色驯兽师卡牌，放回手牌",
        ),
        DELAY_GATE: PromptRef (
            "Trash this card to return 1 purple Digimon card or Tamer card from your trash to your hand?",
                "このカードを破棄して、自分のトラッシュから紫のデジモンカードかテイマーカード1枚を手札に戻す？",
                "廢除這張卡片，從我方廢卡區中將 1 張紫色數碼寶貝卡或馴獸師卡放回手牌？",
                "丢弃此卡牌，从我方的废弃区中将 1 张紫色数码宝贝卡牌或驯兽师卡牌放回手牌？",
        ),
        PLACE_GATE: PromptRef (
            "Place this Option card in the battle area?",
                "このオプションカードをバトルエリアに置く？",
                "將此行動卡放置在戰鬥區？",
                "将此选项卡牌置于战斗区？",
        ),
    }
    st15_08("ST15-08") {
        PLAY_GATE: PromptRef (
            "Play 1 [Agumon] or 1 Tamer card with [Tai Kamiya] in its name from your hand or trash without paying the cost?",
                "自分の手札かトラッシュから、「アグモン」か名称に「八神太一」を含むテイマーカード1枚をコストを支払わずに登場させる？",
                "從我方手牌或廢卡區中，選擇1張「亞古獸」或名稱包含「八神太一」的馴獸師卡，不需耗費消耗值登場？",
                "从我方的手牌或废弃区中，选择1张“亚古兽”或名称中包含“八神太一”的驯兽师卡牌，不支付费用登场？",
        ),
    }
    st15_09("ST15-09") {
        DELETE_OPP: PromptRef (
            "Choose an opponent's Digimon with play cost 5 or less to delete",
                "消滅させる相手の登場コスト5以下のデジモンを選ぶ",
                "選擇對方1隻登場消耗值5以下的數碼寶貝並消滅",
                "选择对方1只登场费用不高于5的数码宝贝并消灭",
        ),
    }
    st15_10("ST15-10") {
        DE_DIGIVOLVE_TARGET: PromptRef (
            "Choose 1 of your opponent's Digimon to ＜De-Digivolve 1＞",
                "≪退化1≫する相手のデジモン1体を選ぶ",
                "選擇要《退化1》的對方1隻數碼寶貝",
                "选择要《退化1》的对方1只数码宝贝",
        ),
    }
    st15_12("ST15-12") {
        UNSUSPEND_SELF_PROMPT: PromptRef (
            "Unsuspend this Digimon?",
                "このデジモンをアクティブにする？",
                "將此數碼寶貝置為活動狀態？",
                "将此数码宝贝转换为活跃状态？",
        ),
    }
    st15_13("ST15-13") {
        DELETE_OPP: PromptRef (
            "Choose 1 of your opponent's Digimon with a play cost of 8 or less to delete",
                "消滅させる登場コスト8以下の相手のデジモン1体を選ぶ",
                "選擇要消滅的對方1隻登場消耗值8以下的數碼寶貝",
                "选择要消灭的对方1只登场费用不高于8的数码宝贝",
        ),
    }
    st15_14("ST15-14") {
        SUSPEND_GATE: PromptRef (
            "Suspend this Tamer to draw 1 card and give 1 of your Digimon +2000 DP for the turn?",
                "このテイマーをレストさせることで、≪1ドロー≫し、ターン終了まで自分のデジモン1体をDP+2000？",
                "使此馴獸師休息，《1抽》，在回合結束前使我方1隻數碼寶貝DP值+2000？",
                "将此驯兽师转换为休息状态，并《抽1张卡》，直到回合结束为止使我方1只数码宝贝DP+2000？",
        ),
        BUFF_TARGET: PromptRef (
            "Choose one of your Digimon to give +2000 DP until the end of the turn",
                "ターン終了までDP+2000する自分のデジモン1体を選ぶ",
                "選擇我方1隻數碼寶貝，在回合結束前使其DP值+2000",
                "选择我方1只数码宝贝，直到回合结束为止使其DP+2000",
        ),
    }
    st15_15("ST15-15") {
        UNSUSPEND_TARGET: PromptRef (
            "Choose one of your Digimon to unsuspend",
                "アクティブにするあなたのデジモンを選ぶ",
                "選擇你的數碼寶貝置為活動狀態",
                "选择你的数码宝贝转换为活跃状态",
        ),
        IMMUNITY_TARGET: PromptRef (
            "Choose 1 of your Digimon with [Greymon] in its name to be unaffected by your opponent's Digimon effects until the end of your opponent's turn",
                "相手のターン終了まで相手のデジモンの効果を受けなくする、名称に「グレイモン」を含む自分のデジモン1体を選ぶ",
                "選擇我方1隻名稱包含「暴龍獸」的數碼寶貝，使其在對方回合結束前不受對方數碼寶貝的效果影響",
                "选择我方1只名称中包含“暴龙兽”的数码宝贝，使其直到对方的回合结束为止不会受到对方数码宝贝的效果影响",
        ),
    }
    st15_16("ST15-16") {
        DE_DIGIVOLVE_TARGET: PromptRef (
            "Choose 1 of your opponent's Digimon to ＜De-Digivolve 3＞",
                "≪退化3≫する相手のデジモン1体を選ぶ",
                "選擇要《退化3》的對方1隻數碼寶貝",
                "选择要《退化3》的对方1只数码宝贝",
        ),
        GRANT_ATTACK_TARGET: PromptRef (
            "Choose 1 of your opponent's Digimon to gain \"[Start of Your Main Phase] This Digimon attacks.\" until the end of your opponent's turn",
                "相手のターン終了まで、「【自分のメインフェイズ開始時】このデジモンでアタックする。」の効果を与える相手のデジモン1体を選ぶ",
                "選擇對方1隻數碼寶貝，在對方回合結束前，使其獲得「【我方主要階段開始時】使用此數碼寶貝進行攻擊。」的效果",
                "选择对方1只数码宝贝，直到对方的回合结束为止，使其获得“【我方的主要阶段开始时】用此数码宝贝进行攻击。”效果",
        ),
    }
    st16_08("ST16-08") {
        PLAY_GATE: PromptRef (
            "Play 1 [Gabumon] or 1 Tamer card with [Matt Ishida] in its name from your hand or trash without paying the cost?",
                "自分の手札かトラッシュから、「ガブモン」か名称に「石田ヤマト」を含むテイマーカード1枚をコストを支払わずに登場させる？",
                "從我方手牌或廢卡區中，選擇1張「加布獸」或名稱包含「石田大和」的馴獸師卡，不需耗費消耗值登場？",
                "从我方的手牌或废弃区中，选择1张“加布兽”或名称中包含“石田大和”的驯兽师卡牌，不支付费用登场？",
        ),
    }
    st16_09("ST16-09") {
        PLAY_GATE: PromptRef (
            "Play 1 purple level 3 Digimon card from your trash without paying its memory cost?",
                "自分のトラッシュから紫のLv.3のデジモンカード1枚をコストを支払わずに登場させる？",
                "從我方廢卡區中，使1張紫色Lv.3數碼寶貝卡片不需耗費消耗值登場？",
                "从我方废弃区中，不支付费用登场1张紫色Lv.3数码宝贝卡牌？",
        ),
    }
    st16_11("ST16-11") {
        TRASH_FOR_UNSUSPEND: PromptRef (
            "Choose a card from your hand to trash (cost) to unsuspend this Digimon",
                "このデジモンをアクティブにするために破棄する手札を選ぶ",
                "選擇我方1張手牌廢除作為代價，將此數碼寶貝置為活動狀態",
                "选择我方的1张手牌丢弃作为费用，将此数码宝贝转换为活跃状态",
        ),
        TRASH_FOR_DELETE: PromptRef (
            "Choose a card from your hand to trash (cost) to delete an opponent's Digimon",
                "相手のデジモンを消滅させるために破棄する手札を選ぶ",
                "選擇手牌中要廢除（費用）以消滅對方數碼寶貝的卡片",
                "选择手牌中要丢弃（费用）以消灭对方数码宝贝的卡片",
        ),
        DELETE_OPP: PromptRef (
            "Choose an opponent's level 4 or lower Digimon to delete",
                "消滅させる相手のLv.4以下のデジモン1体を選ぶ",
                "選擇要消滅的對方1隻Lv.4以下數碼寶貝",
                "选择要消灭的对方1只等级不高于Lv.4的数码宝贝",
        ),
    }
    st16_12("ST16-12") {
        DELETE_LOWEST_PROMPT: PromptRef (
            "Choose 1 of your opponent's Digimon with the lowest level to delete",
                "消滅させる最もLv.の低い相手のデジモン1体を選ぶ",
                "選擇要消滅的對方1隻Lv.最低的數碼寶貝",
                "选择要消灭的对方1只Lv.最低的数码宝贝",
        ),
        TRASH_FOR_MEMORY_PROMPT: PromptRef (
            "Choose up to 3 cards in your hand to trash (gain 1 memory for each card trashed)",
                "破棄する自分の手札を3枚まで選ぶ（破棄したカード1枚ごとにメモリー+1）",
                "選擇要廢除的我方至多3張手牌（每廢除1張卡片，記憶體+1）",
                "选择要丢弃的我方最多3张手牌（每丢弃1张卡牌，内存值+1）",
        ),
        COST_TRASH_PROMPT: PromptRef (
            "Choose 1 card in your hand to trash",
                "破棄する自分の手札1枚を選ぶ",
                "選擇要廢除的我方1張手牌",
                "选择要丢弃的我方1张手牌",
        ),
    }
    st16_13("ST16-13") {
        PLAY_GATE: PromptRef (
            "Play 1 purple level 4 or lower Digimon card from your trash without paying the cost?",
                "自分のトラッシュから紫のLv.4以下のデジモンカード1枚をコストを支払わずに登場させる？",
                "從我方廢卡區中，選擇1張紫色Lv.4以下的數碼寶貝卡，不需耗費消耗值登場？",
                "从我方的废弃区中，选择1张等级不高于Lv.4的紫色数码宝贝卡牌，不支付费用登场？",
        ),
    }
    st16_14("ST16-14") {
        SUSPEND_GATE: PromptRef (
            "Suspend this Tamer to gain 1 memory?",
                "このテイマーをレストさせることで、メモリー+1？",
                "使此馴獸師休息，記憶體+1？",
                "将此驯兽师转换为休息状态，内存值+1？",
        ),
    }
    st16_15("ST16-15") {
        RETURN_DIGIMON: PromptRef (
            "Choose 1 Digimon card from your trash to return to your hand",
                "自分のトラッシュから手札に戻すデジモンカード1枚を選ぶ",
                "選擇我方廢卡區中1張數碼寶貝卡片，放回手牌",
                "选择我方废弃区中1张数码宝贝卡牌，放回到手牌中",
        ),
        GRANT_ON_DELETION: PromptRef (
            "Choose 1 of your Digimon with [Garurumon] in its name to gain \"[On Deletion] Play this card without paying the cost\" until the end of your opponent's turn",
                "相手のターン終了まで、「【消滅時】このカードをコストを支払わずに登場させる。」の効果を得る、名称に「ガルルモン」を含む自分のデジモン1体を選ぶ",
                "選擇我方1隻名稱含有「加魯魯獸」的數碼寶貝，在對方回合結束前，獲得「【消滅時】不需耗費消耗值即可登場。」的效果",
                "选择我方1只名称中包含“加鲁鲁兽”的数码宝贝，直到对方的回合结束为止，获得“【消灭时】不支付费用登场此卡牌。”效果",
        ),
    }
    st16_16("ST16-16") {
        DELETE_OPP: PromptRef (
            "Choose an opponent's level 5 or lower Digimon to delete",
                "消滅させる相手のLv.5以下のデジモン1体を選ぶ",
                "選擇要消滅的對方1隻Lv.5以下數碼寶貝",
                "选择要消灭的对方1只等级不高于Lv.5的数码宝贝",
        ),
    }
    st17_02("ST17-02") {
        PLAY_GATE: PromptRef (
            "Play 1 green Tamer card or 1 level 3 Digimon card with [Lopmon] in its name from your hand with the play cost reduced by 2?",
                "自分の手札から、緑のテイマーカードか名称に「ロップモン」を含むLv.3のデジモンカード1枚を支払う登場コスト-2で登場させる？",
                "從我方手牌中登場1張綠色馴獸師卡片或名稱含有「黑大耳獸」的Lv.3數碼寶貝卡片，需耗費的登場消耗值-2？",
                "从我方手牌中登场1张绿色驯兽师卡牌或名称中包含“垂耳兔兽”的Lv.3数码宝贝卡牌，需支付的登场费用-2？",
        ),
        PLAY_PICK: PromptRef (
            "Choose 1 green Tamer card or 1 level 3 Digimon card with [Lopmon] in its name from your hand with the play cost reduced by 2 to play",
                "自分の手札から、緑のテイマーカードか名称に「ロップモン」を含むLv.3のデジモンカード1枚を支払う登場コスト-2で登場させるために選ぶ",
                "從我方手牌中選擇要登場的1張綠色馴獸師卡片或名稱含有「黑大耳獸」的Lv.3數碼寶貝卡片，需耗費的登場消耗值-2",
                "从我方手牌中选择要登场的1张绿色驯兽师卡牌或名称中包含“垂耳兔兽”的Lv.3数码宝贝卡牌，需支付的登场费用-2",
        ),
    }
    st17_03("ST17-03") {
        GRANT_PROMPT: PromptRef (
            "Choose 1 of your Digimon to gain ＜Alliance＞ for the turn",
                "ターン終了まで≪連携≫を得る自分のデジモン1体を選ぶ",
                "選擇我方1隻數碼寶貝，在回合結束前使其獲得《聯手》",
                "选择我方1只数码宝贝，直到回合结束为止使其获得《联协》效果",
        ),
    }
    st17_04("ST17-04") {
        DELETE_PROMPT: PromptRef (
            "Choose 1 level 3 or lower Digimon to delete",
                "消滅させるLv.3以下のデジモンを1体選ぶ",
                "選擇要消滅的1隻Lv.3以下數碼寶貝",
                "选择要消灭的1只等级不高于Lv.3的数码宝贝",
        ),
        REVIVE_PICK: PromptRef (
            "You may choose 1 level 3 Digimon card with [Terriermon] or [Lopmon] in its name from your trash to play without paying the cost",
                "自分のトラッシュから、名称に「テリアモン」か「ロップモン」を含むLv.3のデジモンカード1枚を選び、コストを支払わずに登場させられる",
                "可選擇我方廢卡區中1張名稱包含「大耳獸」或「黑大耳獸」的Lv.3數碼寶貝卡，不需耗費消耗值登場",
                "可以选择我方的废弃区中1张名称中包含“梗犬兽”或“垂耳兔兽”的Lv.3数码宝贝卡牌，不支付费用登场",
        ),
    }
    st17_05("ST17-05") {
        GRANT_PROMPT: PromptRef (
            "Choose 1 of your Digimon to gain ＜Jamming＞ for the turn",
                "ターン終了まで、≪ジャミング≫を得る自分のデジモン1体を選ぶ",
                "選擇我方1隻數碼寶貝，在回合結束前，其獲得《干擾》",
                "选择我方1只数码宝贝，直到回合结束为止，其获得《干扰》效果",
        ),
    }
    st17_06("ST17-06") {
        DEBUFF_PROMPT: PromptRef (
            "Choose 1 of your opponent's Digimon to get -4000 DP until the end of their turn",
                "相手のターン終了までDP-4000する相手のデジモン1体を選ぶ",
                "選擇對方1隻數碼寶貝，在對方回合結束前使其DP值-4000",
                "选择对方1只数码宝贝，直到对方的回合结束为止使其DP-4000",
        ),
    }
    st17_07("ST17-07") {
        DEDIGIV_PROMPT: PromptRef (
            "Choose 1 of your opponent's Digimon to ＜De-Digivolve 1＞",
                "≪退化1≫させる相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝進行《退化1》",
                "选择 1 只对方数码宝贝进行《退化1》",
        ),
    }
    st17_08("ST17-08") {
        SUSPEND_PROMPT: PromptRef (
            "Choose 2 of your opponent's Digimon or Tamers to suspend",
                "レストさせる相手のデジモン／テイマーを2体選ぶ",
                "選擇要使其休息的 2 隻對方數碼寶貝或馴獸師",
                "选择要转换为休息状态的 2 只对方数码宝贝或驯兽师",
        ),
        RESTRICT_PROMPT: PromptRef (
            "Choose 2 of your opponent's Digimon or Tamers that can't unsuspend or digivolve until the end of their turn",
                "相手のターン終了まで、アクティブにならず、進化できなくなる相手のデジモン/テイマー2体を選ぶ",
                "選擇對方2隻數碼寶貝/馴獸師，在對方回合結束前，其無法置為活動狀態，無法進化",
                "选择对方2只数码宝贝/驯兽师，直到对方的回合结束为止，其无法转换为活跃状态，无法进化",
        ),
        UNSUSPEND_SELF_PROMPT: PromptRef (
            "Unsuspend this Digimon?",
                "このデジモンをアクティブにする？",
                "將此數碼寶貝置為活動狀態？",
                "将此数码宝贝转换为活跃状态？",
        ),
    }
    st17_09("ST17-09") {
        DELETE_PICK: PromptRef (
            "You may choose 1 level 4 or lower Digimon to delete",
                "Lv.4以下のデジモン1体を選び、消滅させられる",
                "可選擇1隻Lv.4以下數碼寶貝消滅",
                "可以选择1只等级不高于Lv.4的数码宝贝消灭",
        ),
    }
    st17_10("ST17-10") {
        MAIN_GATE: PromptRef (
            "Place this Tamer and 1 [Gargomon] and 1 [Rapidmon] from your trash in any order as 1 of your [Terriermon]'s bottom digivolution cards to digivolve it into [MegaGargomon] from your hand for a digivolution cost of 4, ignoring digivolution requirements? If it digivolves, it gains ＜Rush＞ for the turn",
                "このテイマーと自分のトラッシュの「ガルゴモン」「ラピッドモン」各1枚を好きな順番で自分の「テリアモン」の進化元の下に置き、手札の「セントガルゴモン」に進化条件を無視して進化コスト4で進化させる？進化したなら、ターン終了まで、そのデジモンは≪速攻≫を得る",
                "將此馴獸師和我方廢卡區的「加魯哥獸」「拉比獸」各1張依任意順序放置在我方「大耳獸」的進化元下面，使其無視進化條件，耗費進化消耗值4進化成手牌中的「撒多格杜獸」？若以此效果進化，在回合結束前，該數碼寶貝獲得《速攻》",
                "将此驯兽师和我方废弃区中的“加鲁哥兽”“拉比兽”各1张自选顺序置于我方“梗犬兽”的进化源最下方，使其无视进化条件，支付4进化费用进化成手牌中的“圣加鲁哥兽”？若通过此效果进化，则直到回合结束为止，该数码宝贝获得《速攻》",
        ),
        HOST_PROMPT: PromptRef (
            "Choose 1 of your [Terriermon] to place the cards as its bottom digivolution cards",
                "進化元の下にカードを置く自分の「テリアモン」1体を選ぶ",
                "選擇要將卡片放置在其進化元下面的我方1隻「大耳獸」",
                "选择要将卡牌置于其进化源最下方的我方1只“梗犬兽”",
        ),
    }
    st17_11("ST17-11") {
        GROUP_GREEN_DIGIMON: HeadingRef (
            "green Digimon card",
                "緑のデジモンカード",
                "綠色的數碼寶貝卡",
                "绿色数码宝贝卡牌",
        ),
        GROUP_GREEN_TAMER: HeadingRef (
            "green Tamer card",
                "緑のテイマーカード",
                "綠色的馴獸師卡",
                "绿色驯兽师卡牌",
        ),
        REVEAL_PROMPT: PromptRef (
            "Choose 1 green Digimon card and 1 green Tamer card among the revealed cards to add to your hand",
                "オープンしたカードから、緑のデジモンカードと緑のテイマーカード1枚ずつを手札に加えるために選ぶ",
                "從翻開的卡片中選擇1張綠色數碼寶貝卡片和1張綠色馴獸師卡片，加入手牌",
                "从翻开的卡牌中选择1张绿色数码宝贝卡牌和1张绿色驯兽师卡牌，加入手牌",
        ),
        DELAY_GATE: PromptRef (
            "Trash [Double Typhoon] in your battle area to play 1 [Terriermon] or [Lopmon] from your hand without paying its memory cost?",
                "自分のバトルエリアの「ダブルタイフーン」を破棄して、自分の手札から「テリアモン」/「ロップモン」1枚をコストを支払わずに登場させる？",
                "廢除我方戰鬥區的「雙重颱風」，從我方手牌中，使1張「大耳獸」/「黑大耳獸」不需耗費消耗值登場？",
                "丢弃我方战斗区的“双重台风”，从我方手牌中，不支付费用登场1张“梗犬兽”/“垂耳兔兽”？",
        ),
        SECURITY_SUSPEND_PROMPT: PromptRef (
            "Choose 2 of your opponent's Digimon to suspend",
                "レストさせる相手のデジモン2体を選ぶ",
                "選擇要使其休息的對方2隻數碼寶貝",
                "选择要转换为休息状态的对方2只数码宝贝",
        ),
    }
    st17_12("ST17-12") {
        SUSPEND_PROMPT: PromptRef (
            "Choose 1 of your opponent's Digimon to suspend",
                "レストさせる相手のデジモンを1体選ぶ",
                "選擇要使其休息的 1 隻對方數碼寶貝",
                "选择要转换为休息状态的 1 只对方数码宝贝",
        ),
        RETURN_PROMPT: PromptRef (
            "Choose 1 of your opponent's suspended Digimon to return to the bottom of the deck",
                "デッキの下に戻す相手のレスト状態のデジモンを1体選ぶ",
                "選擇對方1隻休息狀態的數碼寶貝，放回卡組下面",
                "选择对方1只休息状态的数码宝贝，放回到其卡组最下方",
        ),
        RESTRICT_PROMPT: PromptRef (
            "Choose 1 of your opponent's Digimon that can't unsuspend until the end of their turn",
                "相手のターン終了まで、アクティブにならなくなる相手のデジモン1体を選ぶ",
                "選擇對方1隻數碼寶貝，在對方回合結束前，其無法置為活動狀態",
                "选择对方1只数码宝贝，直到对方的回合结束为止，其无法转换为活跃状态",
        ),
    }
    st17_13("ST17-13") {
        TRASH_PROMPT: PromptRef (
            "Choose 1 of your opponent's Digimon to trash its top digivolution card per colour",
                "色の数だけ進化元の1番上を破棄する相手のデジモンを1体選ぶ",
                "選擇對方1隻數碼寶貝，其每有1種顏色，從上面廢除其進化元卡1張",
                "选择 1 只对方数码宝贝，依其颜色数丢弃其进化源最上方的卡",
        ),
        BOUNCE_PROMPT: PromptRef (
            "Choose 1 of your opponent's Digimon with no digivolution cards to return to the hand",
                "進化元がない相手のデジモンを1体選び、手札に戻す",
                "選擇要放回手牌的對方1隻未持有進化元的數碼寶貝",
                "选择要放回到其手牌中的对方1只没有进化源的数码宝贝",
        ),
        SECURITY_DEDIGIVOLVE_PROMPT: PromptRef (
            "Choose 1 Digimon to De-Digivolve 1",
                "≪退化1≫するデジモンを1体選ぶ",
                "選擇 1 隻數碼寶貝執行《退化1》",
                "选择 1 只数码宝贝执行《退化1》",
        ),
    }
    st18_01("ST18-01") {
        SUSPEND_PROMPT: PromptRef (
            "Suspend 1 other Digimon with as much or less DP as this Digimon?",
                "このデジモンのDP以下の他のデジモン1体をレストさせる？",
                "使1隻DP值不高於此數碼寶貝DP值的其他數碼寶貝休息？",
                "将另1只DP不高于此数码宝贝DP的数码宝贝转换为休息状态？",
        ),
    }
    st18_03("ST18-03") {
        SUSPEND_PROMPT: PromptRef (
            "Choose 1 of your opponent's Digimon to suspend",
                "レストさせる相手のデジモンを1体選ぶ",
                "選擇要使其休息的對方1隻數碼寶貝",
                "选择 1 只对方数码宝贝转换为休息状态",
        ),
    }
    st18_04("ST18-04") {
        GROUP_AVIAN_OR_BIRD: HeadingRef (
            "card with [Avian] or [Bird] in any of its traits",
                "特徴に「鳥」を含むカード",
                "含有「鳥」特徵的卡片",
                "特征中包含“鸟”的卡牌",
        ),
        GROUP_VORTEX_OR_LIBERATOR: HeadingRef (
            "card with the [Vortex Warriors] or [LIBERATOR] trait",
                "特徴に「ヴォルテクスウォリアー」/「リベレイター」を持つカード",
                "擁有「渦旋戰士」/「界放者」特徵的卡片",
                "拥有“旋风战士”/“界放者”特征的卡牌",
        ),
        PICK_AVIAN_PROMPT: PromptRef (
            "Choose 1 revealed card with [Avian] or [Bird] in any of its traits to add to your hand",
                "オープンしたカードから特徴に「鳥」を含むカードを1枚手札に加える",
                "從翻開的卡片中選擇 1 張含有「鳥」特徵的卡片加入手牌",
                "从翻开的卡牌中选择 1 张特征中包含“鸟”的卡牌加入手牌",
        ),
        PICK_VORTEX_PROMPT: PromptRef (
            "Choose 1 revealed card with the [Vortex Warriors] or [LIBERATOR] trait to add to your hand",
                "オープンしたカードから、特徴に「ヴォルテクスウォリアー」/「リベレイター」を持つカード1枚を手札に加える",
                "從翻開的卡片中選擇1張擁有「渦旋戰士」/「界放者」特徵的卡片，加入手牌",
                "从翻开的卡牌中选择1张拥有“旋风战士”/“界放者”特征的卡牌，加入手牌",
        ),
    }
    st18_05("ST18-05") {
        BUFF_PROMPT: PromptRef (
            "Choose 1 of your Digimon with [Avian] or [Bird] in any of its traits or the [Vortex Warriors] trait to get +3000 DP until the end of your opponent's turn",
                "相手のターン終了まで、DP+3000する、特徴に「鳥」を含むか特徴に「ヴォルテクスウォリアー」を持つ自分のデジモン1体を選ぶ",
                "選擇我方1隻含有「鳥」特徵或擁有「渦旋戰士」特徵的數碼寶貝，在對方回合結束前，其DP值+3000",
                "选择我方1只特征中包含“鸟”或拥有“旋风战士”特征的数码宝贝，直到对方的回合结束为止，其DP+3000",
        ),
    }
    st18_06("ST18-06") {
        SUSPEND_PROMPT: PromptRef (
            "Choose 1 of your opponent's Digimon to suspend",
                "レストさせる相手のデジモンを1体選ぶ",
                "選擇要使其休息的對方1隻數碼寶貝",
                "选择 1 只对方数码宝贝转换为休息状态",
        ),
    }
    st18_09("ST18-09") {
        PLAY_GATE: PromptRef (
            "Play 1 Digimon with [Avian], [Bird], [Vegetation] or [Plant] in its traits and 3000 DP or less from your hand without paying the cost?",
                "手札から特徴に「鳥」/「植物型」を含むDP3000以下のデジモンを1体コストを支払わずに登場させる？",
                "從我方手牌中，選擇1張含有「鳥」或「植物型」特徵且DP值3000以下的數碼寶貝卡，不需耗費消耗值登場？",
                "从我方的手牌中，选择1张特征中包含“鸟”或“植物型”且DP不高于3000的数码宝贝卡牌，不支付费用登场？",
        ),
    }
    st18_10("ST18-10") {
        SUSPEND_PROMPT: PromptRef (
            "Choose 1 Digimon to suspend",
                "レストさせるデジモンを1体選ぶ",
                "選擇 1 隻數碼寶貝休息",
                "选择 1 只数码宝贝转换为休息状态",
        ),
        UNSUSPEND_PROMPT: PromptRef (
            "Unsuspend this Digimon?",
                "このデジモンをアクティブにする？",
                "將此數碼寶貝置為活動狀態？",
                "将此数码宝贝转换为活跃状态？",
        ),
    }
    st18_11("ST18-11") {
        SUSPEND_PROMPT: PromptRef (
            "Choose 1 of your opponent's Digimon to suspend",
                "レストさせる相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝休息",
                "选择 1 只对方数码宝贝转换为休息状态",
        ),
        RESTRICT_PROMPT: PromptRef (
            "Choose 1 of your opponent's Digimon to prevent from unsuspending until the end of their turn",
                "相手のターン終了まで、アクティブにならなくなる相手のデジモン1体を選ぶ",
                "選擇對方1隻數碼寶貝，在對方回合結束前，其無法置為活動狀態",
                "选择对方1只数码宝贝，直到对方的回合结束为止，其无法转换为活跃状态",
        ),
    }
    st18_12("ST18-12") {
        SUSPEND_PROMPT: PromptRef (
            "Choose 1 Digimon to suspend",
                "レストさせるデジモンを1体選ぶ",
                "選擇要使其休息的1隻數碼寶貝",
                "选择 1 只数码宝贝转换为休息状态",
        ),
        UNSUSPEND_PROMPT: PromptRef (
            "Choose 1 Digimon to unsuspend",
                "アクティブにするデジモンを1体選ぶ",
                "選擇 1 隻數碼寶貝置為活動狀態",
                "选择 1 只数码宝贝转换为活跃状态",
        ),
    }
    st18_13("ST18-13") {
        RETURN_PROMPT: PromptRef (
            "Choose 1 of your opponent's suspended Digimon to return to the hand",
                "手札に戻す相手のレスト状態のデジモンを1体選ぶ",
                "選擇對方1隻休息狀態的數碼寶貝，放回手牌",
                "选择对方1只休息状态的数码宝贝，放回到其手牌中",
        ),
    }
    st18_14("ST18-14") {
        SUSPEND_TAMER_PROMPT: PromptRef (
            "Suspend this Tamer to change the attack target?",
                "このテイマーをレストさせて、アタックの対象を変更する？",
                "使此馴獸師休息，變更攻擊對象？",
                "将此驯兽师转换为休息状态，变更攻击对象？",
        ),
        SWITCH_MODE_PROMPT: PromptRef (
            "Change the attack target to another of your opponent's Digimon or to the player?",
                "アタックの対象を他の相手のデジモンかプレイヤーに変更する？",
                "將攻擊對象變更為對方其他數碼寶貝或玩家？",
                "将攻击对象变更为对方的其它数码宝贝或玩家？",
        ),
        MODE_SWITCH_DIGIMON: PromptRef (
            "Another opponent's Digimon",
                "他の相手のデジモン",
                "對方的另 1 隻數碼寶貝",
                "对方的其它数码宝贝",
        ),
        MODE_SWITCH_PLAYER: PromptRef (
            "The player", "プレイヤー", "玩家", "玩家",
        ),
        NEW_TARGET_PROMPT: PromptRef (
            "Choose the new attack target (another of your opponent's Digimon)",
                "新しいアタックの対象となる他の相手のデジモン1体を選ぶ",
                "選擇新的攻擊對象（對方的另1隻數碼寶貝）",
                "选择新的攻击对象（对方的另1只数码宝贝）",
        ),
    }
    st18_15("ST18-15") {
        SUSPEND_PROMPT: PromptRef (
            "Choose 1 Digimon to suspend",
                "レストさせるデジモンを1体選ぶ",
                "選擇要使其休息的1隻數碼寶貝",
                "选择 1 只数码宝贝转换为休息状态",
        ),
        RETURN_PROMPT: PromptRef (
            "Choose 1 of your opponent's suspended Digimon to return to the bottom of the deck",
                "デッキの下に戻す相手のレスト状態のデジモンを1体選ぶ",
                "選擇要放回卡組下面的對方1隻休息狀態的數碼寶貝",
                "选择要放回到其卡组最下方的对方1只休息状态的数码宝贝",
        ),
        UNSUSPEND_PROMPT: PromptRef (
            "Choose 1 Digimon to unsuspend",
                "アクティブにするデジモンを1体選ぶ",
                "選擇 1 隻數碼寶貝置為活動狀態",
                "选择 1 只数码宝贝转换为活跃状态",
        ),
    }
    st19_03("ST19-03") {
        GROUP_PUPPET: HeadingRef (
            "card with the [Puppet] trait",
                "特徴に「パペット型」を持つカード",
                "擁有「玩偶型」特徵的卡片",
                "拥有“玩偶型”特征的卡牌",
        ),
        GROUP_LIBERATOR: HeadingRef (
            "card with the [LIBERATOR] trait",
                "特徴に「リベレイター」を持つカード",
                "擁有「界放者」特徵的卡片",
                "拥有“界放者”特征的卡牌",
        ),
        PUPPET_PICK: PromptRef (
            "Choose a [Puppet] card among those revealed to add to your hand",
                "オープンしたカードから手札に加える[パペット型]を1枚選ぶ",
                "從翻開的卡片中選擇 1 張「玩偶型」加入手牌",
                "从翻开的卡片中选择 1 张「玩偶型」加入手牌",
        ),
        LIBERATOR_PICK: PromptRef (
            "Choose a [LIBERATOR] card among those revealed to add to your hand",
                "オープンしたカードから手札に加える[リベレイター]を1枚選ぶ",
                "從翻開的卡片中選擇 1 張「界放者」加入手牌",
                "从翻开的卡片中选择 1 张「界放者」加入手牌",
        ),
    }
    st19_06("ST19-06") {
        TARGET: PromptRef (
            "Choose 1 of your opponent's Digimon to give ＜Security A. -1＞ until the end of their turn",
                "相手のターン終了まで≪Sアタック-1≫を与える相手のデジモンを1体選ぶ",
                "選擇對方1隻數碼寶貝，在對方回合結束前使其獲得《S攻擊-1》",
                "选择对方的1只数码宝贝，直到对方的回合结束为止给予其《安防攻击-1》效果",
        ),
    }
    st19_09("ST19-09") {
        GATE: PromptRef (
            "Play 1 level 3 [Puppet] Digimon from your hand without paying the cost?",
                "手札のLv.3で[パペット型]のデジモンを1体コストを支払わずに登場させる？",
                "從我方手牌中，選擇1張擁有「玩偶型」特徵的Lv.3數碼寶貝卡，不需耗費消耗值登場？",
                "从我方的手牌中，选择1张拥有“玩偶型”特征的Lv.3数码宝贝卡牌，不支付费用登场？",
        ),
    }
    st19_11("ST19-11") {
        DEBUFF: PromptRef (
            "Choose 1 of your opponent's Digimon to get -3000 DP for the turn (a further -3000 DP if there are 3 or more Digimon)",
                "ターン終了まで、DP-3000する相手のデジモン1体を選ぶ（デジモンが3体以上いるなら、このDPマイナス効果の数値-3000）",
                "選擇對方1隻數碼寶貝，在回合結束前，其DP值-3000（若場上存在數碼寶貝3隻以上，此DP值減少效果的數值-3000）",
                "选择对方1只数码宝贝，直到回合结束为止，其DP-3000（若场上存在3只或更多数码宝贝，则此DP减少效果的数值再-3000）",
        ),
        LEAVE_GATE: PromptRef (
            "Delete 1 of your Tokens or 1 of your other Digimon with the [Puppet] trait so this Digimon doesn't leave the battle area?",
                "自分のトークンか特徴に「パペット型」を持つ他の自分のデジモン1体を消滅させて、このデジモンをバトルエリアから離れさせない？",
                "消滅我方1個指示物或我方1隻其他擁有「玩偶型」特徵的數碼寶貝，使此數碼寶貝不離開戰鬥區？",
                "消灭我方1张替代卡或我方另1只拥有“玩偶型”特征的数码宝贝，使此数码宝贝不会离开战斗区？",
        ),
        LEAVE_PICK: PromptRef (
            "Choose 1 of your Tokens or 1 of your other Digimon with the [Puppet] trait to delete",
                "消滅させる自分のトークンか特徴に「パペット型」を持つ他の自分のデジモン1体を選ぶ",
                "選擇要消滅的我方1個指示物或我方1隻其他擁有「玩偶型」特徵的數碼寶貝",
                "选择要消灭的我方1张替代卡或我方另1只拥有“玩偶型”特征的数码宝贝",
        ),
    }
    st19_12("ST19-12") {
        GATE: PromptRef (
            "Play 2 [Familiar] Tokens?",
                "[使い魔]トークンを2体登場させる？",
                "登場 2 隻「使魔」的指示物？",
                "登场 2 张“使魔”的替代卡？",
        ),
    }
    st19_13("ST19-13") {
        GATE: PromptRef (
            "Place 1 level 5 or lower card with [Numemon] in its name or the [Puppet] trait from your trash as this Digimon's bottom digivolution card for ＜Recovery +1 (Deck)＞?",
                "自分のトラッシュから、名称に「ヌメモン」を含むか特徴に「パペット型」を持つLv.5以下のカード1枚をこのデジモンの進化元の下に置いて、≪リカバリー+1《デッキ》≫する？",
                "將我方廢卡區中1張名稱含有「鼻涕獸」或擁有「玩偶型」特徵的Lv.5以下卡片，放置在此數碼寶貝的進化元最下面，進行《復活+1《卡組》》？",
                "将我方废弃区中1张名称中包含“鼻涕兽”或拥有“玩偶型”特征且等级不高于Lv.5的卡牌，置于此数码宝贝的进化源最下方，并《恢复+1〈卡组〉》？",
        ),
        PICK: PromptRef (
            "Choose 1 level 5 or lower card with [Numemon] in its name or the [Puppet] trait from your trash to place as this Digimon's bottom digivolution card",
                "自分のトラッシュから、このデジモンの進化元の下に置く、名称に「ヌメモン」を含むか特徴に「パペット型」を持つLv.5以下のカード1枚を選ぶ",
                "選擇我方廢卡區中1張名稱含有「鼻涕獸」或擁有「玩偶型」特徵的Lv.5以下卡片，放置在此數碼寶貝的進化元最下面",
                "选择我方废弃区中1张名称中包含“鼻涕兽”或拥有“玩偶型”特征且等级不高于Lv.5的卡牌，置于此数码宝贝的进化源最下方",
        ),
    }
    st19_14("ST19-14") {
        PLAYED_RUSH_PICK: PromptRef (
            "Choose 1 of those played Digimon to gain ＜Rush＞ for the turn",
                "ターン終了まで、≪速攻≫を得る、その登場したデジモン1体を選ぶ",
                "選擇因該效果登場的其中1隻數碼寶貝，在回合結束前，其獲得《速攻》",
                "选择因该效果登场的其中1只数码宝贝，直到回合结束为止，其获得《速攻》效果",
        ),
        SUSPEND_GATE: PromptRef (
            "Suspend this Tamer to give 1 of those played Digimon ＜Rush＞ for the turn?",
                "このテイマーをレストさせて、ターン終了まで、その登場したデジモン1体に≪速攻≫を与える？",
                "使此馴獸師休息，在回合結束前，使因該效果登場的其中1隻數碼寶貝獲得《速攻》？",
                "将此驯兽师转换为休息状态，直到回合结束为止，使因该效果登场的其中1只数码宝贝获得《速攻》效果？",
        ),
    }
    st19_15("ST19-15") {
        DEBUFF: PromptRef (
            "Choose 1 of your opponent's Digimon to get -6000 DP for the turn (a further -6000 DP if there are 3 or more Digimon in play)",
                "ターン終了までDP-6000する相手のデジモン1体を選ぶ（デジモンが3体以上いるなら、このDPマイナス効果の数値-6000）",
                "選擇對方1隻數碼寶貝，在回合結束前使其DP值-6000（若場上存在3隻以上數碼寶貝，此DP值減少效果的數值再-6000）",
                "选择对方1只数码宝贝，直到回合结束为止使其DP-6000（若场上存在3只或更多数码宝贝，则此DP减少效果的数值再-6000）",
        ),
    }
    st19_familiar("ST19-Familiar") {
        DEBUFF: PromptRef (
            "Choose 1 of your opponent's Digimon to get -3000 DP for the turn",
                "ターン終了までDP-3000する相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝，這個回合DP值-3000",
                "选择 1 只对方数码宝贝，本回合DP-3000",
        ),
    }
    st2_03("ST2-03") {
        TRASH_BOTTOM_PROMPT: PromptRef (
            "Choose 1 of your opponent's Digimon with level 5 or less to trash the bottom digivolution card",
                "Lv.5以下の相手のデジモン1体を選び、進化元を下から1枚破棄する",
                "選擇對方1隻Lv.5以下數碼寶貝，從最下面廢除其進化元1張",
                "选择对方1只等级不高于Lv.5的数码宝贝，丢弃其最下方的1张进化源",
        ),
    }
    st2_06("ST2-06") {
        TRASH_BOTTOM_PROMPT: PromptRef (
            "Choose 1 of your opponent's Digimon to trash the bottom digivolution card",
                "相手のデジモン1体を選び、進化元を下から1枚破棄する",
                "選擇 1 隻對方數碼寶貝，廢除其最下面的進化元",
                "选择 1 只对方数码宝贝，丢弃其最下方的进化源",
        ),
    }
    st2_09("ST2-09") {
        TRASH_BOTTOM_PROMPT: PromptRef (
            "Choose 1 of your opponent's Digimon to trash 2 bottom digivolution cards",
                "相手のデジモン1体を選び、進化元を下から2枚破棄する",
                "選擇 1 隻對方數碼寶貝，廢除其最下面 2 張進化元",
                "选择 1 只对方数码宝贝，丢弃其最下方 2 张进化源",
        ),
    }
    st2_14("ST2-14") {
        RESTRICT_PROMPT: PromptRef (
            "Choose 1 of your opponent's Digimon with no digivolution cards to prevent from attacking or blocking",
                "進化元を持たない相手のデジモンを1体選び、アタック・ブロックできなくする",
                "選擇 1 隻對方沒有進化元的數碼寶貝，使其無法攻擊或格擋",
                "选择 1 只对方没有进化源的数码宝贝，使其无法攻击或阻挡",
        ),
    }
    st2_15("ST2-15") {
        PLAY_PROMPT: PromptRef (
            "Choose 1 Digimon card from 1 of your Digimon's digivolution cards to play as another Digimon without paying its memory cost",
                "自分のデジモン1体の進化元のデジモンカード1枚を選び、コストを支払わずに別のデジモンとして登場させる",
                "選擇我方1隻數碼寶貝進化元的數碼寶貝卡1張，不耗費消耗值作為其他數碼寶貝登場",
                "选择我方1只数码宝贝进化源中的1张数码宝贝卡牌，不支付费用将其作为另1只数码宝贝登场",
        ),
    }
    st2_16("ST2-16") {
        RETURN_PROMPT: PromptRef (
            "Choose 1 of your opponent's Digimon to return to its owner's hand",
                "相手のデジモン1体を選び、手札に戻す",
                "選擇對方1隻數碼寶貝，使其回到手牌中",
                "选择对方1只数码宝贝，放回到其手牌中",
        ),
    }
    st20_02("ST20-02") {
        GROUP_ADVENTURE_DIGIMON: HeadingRef (
            "Digimon card with the [ADVENTURE] trait",
                "特徴に「アドベンチャー」を持つデジモンカード",
                "擁有「大冒險」特徵的數碼寶貝卡",
                "拥有“大冒险”特征的数码宝贝卡牌",
        ),
        GROUP_ADVENTURE_TAMER_OPTION: HeadingRef (
            "Tamer card or Option card with the [ADVENTURE] trait",
                "特徴に「アドベンチャー」を持つテイマーカード/オプションカード",
                "擁有「大冒險」特徵的馴獸師卡/行動卡",
                "拥有“大冒险”特征的驯兽师卡牌/选项卡牌",
        ),
        REVEAL_PROMPT: PromptRef (
            "Choose 1 Digimon card with the [ADVENTURE] trait and 1 Tamer card or Option card with the [ADVENTURE] trait among the revealed cards to add to your hand",
                "オープンしたカードから、特徴に「アドベンチャー」を持つデジモンカード1枚と、特徴に「アドベンチャー」を持つテイマーカード/オプションカード1枚を手札に加えるために選ぶ",
                "從翻開的卡片中選擇1張擁有「大冒險」特徵的數碼寶貝卡片和1張擁有「大冒險」特徵的馴獸師卡片/行動卡，加入手牌",
                "从翻开的卡牌中选择1张拥有“大冒险”特征的数码宝贝卡牌和1张拥有“大冒险”特征的驯兽师卡牌/选项卡牌，加入手牌",
        ),
    }
    st20_03("ST20-03") {
        FREE_DIGIVOLVE_GATE: PromptRef (
            "Digivolve this Digimon into an [ADVENTURE] Digimon card in your hand without paying the cost?",
                "このデジモンを手札の特徴に「アドベンチャー」を持つデジモンカードにコストを支払わずに進化させる？",
                "此數碼寶貝不需耗費消耗值進化成手牌中擁有「大冒險」特徵的數碼寶貝卡？",
                "此数码宝贝不支付费用进化成手牌中拥有“大冒险”特征的数码宝贝卡牌？",
        ),
        FREE_DIGIVOLVE_PICK: PromptRef (
            "Choose the [ADVENTURE] Digimon card in your hand to digivolve into",
                "進化先になる特徴に「アドベンチャー」を持つデジモンカードを選ぶ",
                "選擇要進化成的擁有「大冒險」特徵的數碼寶貝卡",
                "选择要进化成的拥有“大冒险”特征的数码宝贝卡牌",
        ),
    }
    st20_04("ST20-04") {
        PUMP_PICK: PromptRef (
            "Choose 1 of your Digimon to gain ＜Security A. +1＞ and +2000 DP per 2 colors of your Tamers for the turn",
                "ターン終了まで、≪Sアタック+1≫を得て、自分のテイマーの色2色ごとにDP+2000する自分のデジモン1体を選ぶ",
                "選擇我方1隻數碼寶貝，在回合結束前，獲得《S攻擊+1》，並依我方馴獸師每有2種顏色，DP值+2000",
                "选择我方1只数码宝贝，直到回合结束为止，获得《安防攻击+1》效果，且我方驯兽师每有2种颜色，DP+2000",
        ),
    }
    st20_05("ST20-05") {
        SEC_MINUS_TARGETS: PromptRef (
            "Choose 2 of your opponent's Digimon to give ＜Security A. -1＞ until the end of their turn",
                "相手のターン終了まで≪Sアタック-1≫を与える相手のデジモンを2体選ぶ",
                "選擇 2 隻對方數碼寶貝，給予《S攻擊-1》直到其回合結束",
                "选择 2 只对方数码宝贝，给予《安防攻击-1》直到其回合结束",
        ),
        DEBUFF_TARGET: PromptRef (
            "Choose 1 of your opponent's Digimon to get -2000 DP for the turn",
                "ターン終了まで、DP-2000する相手のデジモンを1体選ぶ",
                "選擇對方1隻數碼寶貝，在回合結束前，其DP值-2000",
                "选择对方1只数码宝贝，直到回合结束为止，其DP-2000",
        ),
    }
    st20_06("ST20-06") {
        EVO_GATE: PromptRef (
            "Digivolve 1 of your other Digimon into an [ADVENTURE] Digimon card in your hand without paying the cost?",
                "あなたの他のデジモン1体を、手札の[アドベンチャー]のデジモンカードにコストを支払わずに進化させる？",
                "我方1隻其他的數碼寶貝不需耗費消耗值進化成手牌中擁有「大冒險」特徵的數碼寶貝卡？",
                "让你的另 1 只数码宝贝不支付费用进化成手牌中具有「大冒险」特征的数码宝贝卡牌？",
        ),
        EVO_TARGET: PromptRef (
            "Choose your other Digimon that digivolves",
                "進化するあなたの他のデジモンを選ぶ",
                "選擇要進化的你的另 1 隻數碼寶貝",
                "选择要进化的你的另 1 只数码宝贝",
        ),
        EVO_CARD: PromptRef (
            "Choose the [ADVENTURE] Digimon card in your hand to digivolve into",
                "進化先になる手札の[アドベンチャー]のデジモンカードを選ぶ",
                "選擇手牌中作為進化目標的「大冒險」數碼寶貝卡",
                "选择手牌中作为进化目标的「大冒险」数码宝贝卡牌",
        ),
    }
    st20_08("ST20-08") {
        PLAY_TAMER_GATE: PromptRef (
            "Play 1 Tamer card with the [ADVENTURE] trait from your hand without paying the cost?",
                "自分の手札から、特徴に「アドベンチャー」を持つテイマーカード1枚をコストを支払わずに登場させる？",
                "從我方手牌中，使1張擁有「大冒險」特徵的馴獸師卡片不需耗費消耗值登場？",
                "从我方手牌中，不支付费用登场1张拥有“大冒险”特征的驯兽师卡牌？",
        ),
    }
    st20_09("ST20-09") {
        UNSUSPEND_PICK: PromptRef (
            "Choose 1 of your Digimon to unsuspend",
                "アクティブにするあなたのデジモンを1体選ぶ",
                "選擇要置為活動狀態的我方1隻數碼寶貝",
                "选择要转换为活跃状态的我方1只数码宝贝",
        ),
        SUSPEND_PICK: PromptRef (
            "Choose your opponent's Digimon to suspend (1 per 2 colors of your [ADVENTURE] Tamers)",
                "レストさせる相手のデジモンを選ぶ（特徴に「アドベンチャー」を持つ自分のテイマーの色2色ごとに1体）",
                "選擇要使其休息的對方數碼寶貝（我方擁有「大冒險」特徵的馴獸師每有2種顏色，使1隻休息）",
                "选择要转换为休息状态的对方数码宝贝（我方拥有“大冒险”特征的驯兽师每有2种颜色，将1只转换为休息状态）",
        ),
    }
