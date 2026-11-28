    bt25_092("BT25-092") {
        SOM_GATE: PromptRef (
            "Trash 1 card with [Three Musketeers] in its text or the [TS] trait from your hand to ＜Draw 1＞ and gain 1 memory?",
                "自分の手札から「三銃士」の記述があるカードか特徴「TS」を持つカード1枚を破棄して、≪1ドロー≫しメモリー+1する？",
                "從我方手牌中，廢除 1 張有記載「三槍手」或擁有「TS」特徵的卡片，《1抽》、記憶體+1？",
                "从我方手牌中，丢弃 1 张记述有“三枪手”或拥有“TS”特征的卡牌，《抽1张卡》，内存值+1？",
        ),
        SOM_PICK: PromptRef (
            "Choose the card with [Three Musketeers] in its text or the [TS] trait in your hand to trash",
                "破棄する手札の「三銃士」の記述があるカードか特徴「TS」を持つカードを選ぶ",
                "從我方手牌中，選擇要廢除的 1 張有記載「三槍手」或擁有「TS」特徵的卡片",
                "从我方手牌中，选择要丢弃的 1 张记述有“三枪手”或拥有“TS”特征的卡牌",
        ),
        MAIN_GATE: PromptRef (
            "Suspend this Tamer and trash 1 Option card from your hand or your Digimon's digivolution cards so 1 of your Digimon may digivolve into a Digimon card with [Three Musketeers] in its text or the [TS] trait in your hand or trash with the cost reduced by 1?",
                "このテイマーをレストさせ、自分の手札か自分のデジモンの進化元からオプションカード1枚を破棄することで、自分のデジモン1体を手札/トラッシュの「三銃士」の記述があるか特徴「TS」を持つデジモンカードに支払うコスト-1で進化できる？",
                "使此馴獸師休息，並從我方手牌中或我方數碼寶貝的進化元中廢除 1 張行動卡，使我方 1 隻數碼寶貝可以耗費消耗值-1進化成我方手牌/廢卡區中有記載「三槍手」或擁有「TS」特徵的數碼寶貝卡？",
                "将此驯兽师转换为休息状态，并从我方手牌中或我方数码宝贝的进化源中丢弃 1 张选项卡牌，使我方 1 只数码宝贝可以以需支付的费用-1进化成我方手牌/废弃区中记述有“三枪手”或拥有“TS”特征的数码宝贝卡牌？",
        ),
        COST_PICK: PromptRef (
            "Choose the Option card to trash from your hand or your Digimon's digivolution cards",
                "破棄するオプションカードを手札か自分のデジモンの進化元から1枚選ぶ",
                "從我方手牌中或我方數碼寶貝的進化元中，選擇要廢除的 1 張行動卡",
                "从我方手牌中或我方数码宝贝的进化源中，选择要丢弃的 1 张选项卡牌",
        ),
        HOST_PICK: PromptRef (
            "Choose 1 of your Digimon to digivolve",
                "進化させる自分のデジモンを1体選ぶ",
                "選擇要進化的我方 1 隻數碼寶貝",
                "选择要进化的我方 1 只数码宝贝",
        ),
        INTO_PICK: PromptRef (
            "Choose 1 Digimon card with [Three Musketeers] in its text or the [TS] trait from your hand or trash to digivolve into (cost reduced by 1)",
                "手札/トラッシュから、進化先となる「三銃士」の記述があるか特徴「TS」を持つデジモンカード1枚を選ぶ（支払うコスト-1）",
                "從我方手牌/廢卡區中，選擇要進化成的 1 張有記載「三槍手」或擁有「TS」特徵的數碼寶貝卡（耗費消耗值-1）",
                "从我方手牌/废弃区中，选择要进化成的 1 张记述有“三枪手”或拥有“TS”特征的数码宝贝卡牌（需支付的费用-1）",
        ),
    }
    bt25_093("BT25-093") {
        FALLBACK_PICK: PromptRef (
            "Choose 1 of your opponent's Option cards in the battle area to trash",
                "破棄するバトルエリアの相手のオプションカードを1枚選ぶ",
                "選擇要廢除的對方戰鬥區的 1 張行動卡",
                "选择要丢弃的对方战斗区的 1 张选项卡牌",
        ),
        LINK_TARGET: PromptRef (
            "Choose up to 1 of your [TS] trait Digimon in the battle or breeding area to link this card to without paying the cost",
                "このカードをコストを支払わずリンクする、バトルエリアか育成エリアの特徴「TS」を持つ自分のデジモンを1体まで選ぶ",
                "選擇至多 1 隻戰鬥區或育成區中擁有「TS」特徵的我方數碼寶貝，與這張卡片不需耗費消耗值連線",
                "选择战斗区或养成区中最多 1 只拥有“TS”特征的我方数码宝贝，不支付费用与此卡牌链接",
        ),
        LINK_ATTACK_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with as much DP as this Digimon or less to delete",
                "消滅させるこのデジモンのDP以下の相手のデジモンを1体選ぶ",
                "選擇要消滅的 DP值低於等於此數碼寶貝的 1 隻對方數碼寶貝",
                "选择要消灭的 DP 不高于此数码宝贝的 1 只对方数码宝贝",
        ),
    }
    bt25_094("BT25-094") {
        PLAY_PICK: PromptRef (
            "Choose the red or blue Digimon card with the [TS] trait in your hand to play (play cost reduced by 3)",
                "登場させる手札の特徴「TS」を持つ赤/青のデジモンカードを選ぶ（支払う登場コスト-3）",
                "選擇要登場的手牌擁有「TS」特徵的紅色/藍色數碼寶貝卡（登場消耗值減少3）",
                "选择要登场的手牌拥有“TS”特征的红色/蓝色数码宝贝卡牌（登场费用减少3）",
        ),
        SEC_GATE: PromptRef (
            "Play 1 level 4 or lower red or blue Digimon card with the [TS] trait from your hand or trash without paying the cost?",
                "手札かトラッシュから、特徴「TS」を持つ赤/青のLv.4以下のデジモンカード1枚をコストを支払わず登場させる？",
                "從手牌或廢卡區不需耗費消耗值登場 1 張擁有「TS」特徵的紅色/藍色 Lv.4 以下數碼寶貝卡？",
                "从手牌或废弃区不支付费用登场 1 张拥有“TS”特征的等级不高于Lv.4的红色/蓝色数码宝贝卡牌？",
        ),
    }
    bt25_095("BT25-095") {
        PLAY_PICK: PromptRef (
            "Choose the red or green [TS] Digimon card in your hand to play (cost -3)",
                "自分の手札から、登場させる特徴「TS」を持つ赤/緑のデジモンカード1枚を選ぶ（支払うコスト-3）",
                "從我方手牌中，選擇要登場的 1 張擁有「TS」特徵紅色或綠色的數碼寶貝卡（耗費消耗值-3）",
                "从我方手牌中，选择要登场的 1 张拥有“TS”特征的红色或绿色数码宝贝卡牌（需支付的费用-3）",
        ),
        SEC_GATE: PromptRef (
            "Play 1 level 4 or lower red or green [TS] Digimon from your hand or trash without paying the cost?",
                "自分の手札かトラッシュから、特徴「TS」を持つ赤/緑のLv.4以下のデジモンカード1枚をコストを支払わず登場させる？",
                "從我方手牌或廢卡區中，不需耗費消耗值登場 1 張擁有「TS」特徵紅色或綠色 Lv.4 以下的數碼寶貝卡？",
                "从我方手牌或废弃区中，不支付费用登场 1 张拥有“TS”特征且等级不高于Lv.4的红色或绿色数码宝贝卡牌？",
        ),
    }
    bt25_096("BT25-096") {
        WOULD_USE_GATE: PromptRef (
            "Trash the bottom face-down card from under 1 of your Tamers to reduce this card's use cost by 2?",
                "自分のテイマーの下にある裏向きのカードを下から1枚破棄して、このカードの支払うコストを-2する？",
                "從最下面廢除 1 張我方馴獸師下面背面朝上的卡片，使這張卡片的使用消耗值-2？",
                "丢弃我方驯兽师下方正面朝下的卡牌中最下方的 1 张，使此卡牌的使用费用-2？",
        ),
        PLACE_GATE: PromptRef (
            "Place 1 [Gaogamon] and 1 [MachGaogamon] from your trash as 1 of your [Gaomon]'s bottom digivolution cards so that Digimon may digivolve into [MirageGaogamon] in your hand, ignoring digivolution requirements and without paying the cost?",
                "自分のトラッシュから「ガオガモン」と「マッハガオガモン」1枚ずつを、自分の「ガオモン」1体の進化元の下に置く？（その後、そのデジモンを手札の「ミラージュガオガモン」に進化条件を無視してコストを支払わず進化できる）",
                "從我方廢卡區將「迦奧迦獸」和「音速迦奧迦獸」各 1 張放置在我方 1 隻「迦奧獸」的進化元最下面，之後該數碼寶貝可無視進化條件，不需耗費消耗值進化成我方手牌中的「幻影迦奧迦獸」？",
                "从我方的废弃区将“加奥加兽”和“音速加奥加兽”各 1 张置于我方 1 只“加奥兽”的进化源最下方，此后可以将该数码宝贝无视进化条件且不支付费用进化成我方手牌中的“幻影加奥加兽”？",
        ),
        HOST_PICK: PromptRef (
            "Choose 1 of your [Gaomon] to place both cards under as its bottom digivolution cards",
                "両方のカードを進化元の下に置く、自分の「ガオモン」を1体選ぶ",
                "選擇要將這兩張卡片放置在進化元最下面的我方 1 隻「迦奧獸」",
                "选择要将这两张卡牌置于进化源最下方的我方 1 只“加奥兽”",
        ),
        GAOGA_PICK: PromptRef (
            "Choose the [Gaogamon] in your trash to place",
                "置くトラッシュの「ガオガモン」を1枚選ぶ",
                "選擇要放置的廢卡區「迦奧迦獸」",
                "选择要放置的废弃区“加奥加兽”",
        ),
        MACH_PICK: PromptRef (
            "Choose the [MachGaogamon] in your trash to place",
                "置くトラッシュの「マッハガオガモン」を1枚選ぶ",
                "選擇要放置的廢卡區「音速迦奧迦獸」",
                "选择要放置的废弃区“音速加奥加兽”",
        ),
        DIGIVOLVE_PICK: PromptRef (
            "Choose up to 1 [MirageGaogamon] in your hand for that Digimon to digivolve into, ignoring digivolution requirements and without paying the cost",
                "そのデジモンが進化条件を無視してコストを支払わず進化する、手札の「ミラージュガオガモン」を1枚まで選ぶ",
                "選擇至多 1 張我方手牌中的「幻影迦奧迦獸」，使該數碼寶貝無視進化條件，不需耗費消耗值進化",
                "选择我方手牌中的最多 1 张“幻影加奥加兽”，使该数码宝贝无视进化条件且不支付费用进化",
        ),
        SEC_PLAY_GATE: PromptRef (
            "Play 1 [Gaomon] or [Thomas H. Norstein] from your hand or trash without paying the cost? Then, add this card to your hand.",
                "自分の手札かトラッシュから「ガオモン」/「トーマ・H・ノルシュタイン」1枚をコストを支払わず登場させる？ その後、このカードを手札に加える。",
                "從我方手牌或廢卡區中，1 張「迦奧獸」或「托馬・H・諾史丁」不需耗費消耗值登場？之後，將這張卡片加入手牌。",
                "从我方的手牌或废弃区中，不支付费用登场 1 张“加奥兽”或“托马・H・诺尔修坦”？此后，将此卡牌加入手牌。",
        ),
    }
    bt25_097("BT25-097") {
        PLAY_PICK: PromptRef (
            "Choose the yellow or purple Digimon card with the [TS] trait in your hand to play (play cost reduced by 3)",
                "登場させる手札の特徴「TS」を持つ黄/紫のデジモンカードを選ぶ（支払う登場コスト-3）",
                "選擇要登場的手牌擁有「TS」特徵的黃色/紫色數碼寶貝卡（登場消耗值減少3）",
                "选择要登场的手牌拥有“TS”特征的黄色/紫色数码宝贝卡牌（登场费用减少3）",
        ),
        SEC_GATE: PromptRef (
            "Play 1 level 4 or lower yellow or purple Digimon card with the [TS] trait from your hand or trash without paying the cost?",
                "手札かトラッシュから、特徴「TS」を持つ黄/紫のLv.4以下のデジモンカード1枚をコストを支払わず登場させる？",
                "從手牌或廢卡區不需耗費消耗值登場 1 張擁有「TS」特徵的黃色/紫色 Lv.4 以下數碼寶貝卡？",
                "从手牌或废弃区不支付费用登场 1 张拥有“TS”特征的等级不高于Lv.4的黄色/紫色数码宝贝卡牌？",
        ),
    }
    bt25_098("BT25-098") {
        DELAY_GATE: PromptRef (
            "Trash [Cyber Engage] to activate its ＜Delay＞ effect (you may then play 1 [Appmon] trait card from your hand with the cost reduced by 3)?",
                "「サイバーエンゲージ」を破棄して、≪ディレイ≫の効果を発揮する？（その後、手札の特徴「アプモン」を持つカード1枚を支払うコスト-3で登場できる）",
                "廢除「網路連結」，發揮其《延遲》效果？（之後，從我方手牌中 1 張擁有「APP獸」特徵的卡片耗費登場消耗值-3即可登場）",
                "丢弃“数据连结”，发动其《延迟》效果？（此后可以从我方手牌中，以需支付的费用-3登场 1 张拥有“应用兽”特征的卡牌）",
        ),
        DELAY_PLAY_PICK: PromptRef (
            "Choose the [Appmon] trait card in your hand to play (cost -3)",
                "自分の手札から、登場させる特徴「アプモン」を持つカード1枚を選ぶ（支払うコスト-3）",
                "從我方手牌中，選擇要登場的 1 張擁有「APP獸」特徵的卡片（耗費登場消耗值-3）",
                "从我方手牌中，选择要登场的 1 张拥有“应用兽”特征的卡牌（需支付的费用-3）",
        ),
    }
    bt25_099("BT25-099") {
        PLAY_PICK: PromptRef (
            "Choose up to 1 green or black [TS] trait Digimon card in your hand to play (cost -3)",
                "登場させる自分の手札の、特徴「TS」を持つ緑/黒のデジモンカードを1枚まで選ぶ（コスト-3）",
                "選擇至多 1 張我方手牌中擁有「TS」特徵的綠色／黑色數碼寶貝卡登場（登場消耗值-3）",
                "选择我方手牌中最多 1 张拥有“TS”特征的绿色／黑色数码宝贝卡牌登场（登场费用-3）",
        ),
        SEC_GATE: PromptRef (
            "Play 1 level 4 or lower green or black [TS] trait Digimon card from your hand or trash without paying the cost?",
                "手札かトラッシュから、特徴「TS」を持つ緑/黒のLv.4以下のデジモンカード1枚をコストを支払わず登場させる？",
                "從我方手牌或廢卡區中，1 張擁有「TS」特徵的綠色／黑色 Lv.4以下數碼寶貝卡不需耗費消耗值登場？",
                "从我方的手牌或废弃区中，不支付费用登场 1 张拥有“TS”特征且等级不高于Lv.4的绿色／黑色数码宝贝卡牌？",
        ),
    }
    bt25_100("BT25-100") {
        DEDIG_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to ＜De-Digivolve 2＞",
                "≪退化2≫する相手のデジモンを1体選ぶ",
                "選擇要《退化2》的 1 隻對方數碼寶貝",
                "选择要《退化2》的 1 只对方数码宝贝",
        ),
        LINK_TARGET: PromptRef (
            "Choose 1 of your Digimon (battle or breeding area) to link this card to",
                "このカードをリンクする自分のデジモン（バトル/育成エリア）を1体選ぶ",
                "選擇要與這張卡片連線的我方1隻數碼寶貝（戰鬥區或育成區）",
                "选择要与此卡牌链接的我方1只数码宝贝（战斗区或养成区）",
        ),
    }
    bt25_101("BT25-101") {
        TRASH_GATE: PromptRef (
            "Trash 1 card with the [TS] trait from your hand to ＜Draw 2＞, then allow linking this card or 1 card with the [TS] trait from your trash to 1 of your Digimon on the field without paying the cost?",
                "自分の手札から特徴「TS」を持つカード1枚を破棄することで≪2ドロー≫し、さらに、このカードか自分のトラッシュの特徴「TS」を持つカード1枚をエリアの自分のデジモン1体にコストを支払わずリンクできる？",
                "從我方手牌中，廢除 1 張擁有「TS」特徵的卡片，《2抽》，而且可以將這張卡片或我方廢卡區中 1 張擁有「TS」特徵的卡片，不需耗費消耗值與我方區域 1 隻數碼寶貝連線？",
                "从我方手牌中，丢弃 1 张拥有“TS”特征的卡牌，《抽2张卡》，接着可以不支付费用将此卡牌或我方废弃区中 1 张拥有“TS”特征的卡牌，与我方区域中 1 只数码宝贝链接？",
        ),
        TRASH_PICK: PromptRef (
            "Choose the [TS] trait card in your hand to trash",
                "破棄する手札の特徴「TS」を持つカードを選ぶ",
                "從我方手牌中，選擇要廢除的 1 張擁有「TS」特徵的卡片",
                "从我方手牌中，选择要丢弃的 1 张拥有“TS”特征的卡牌",
        ),
        LINK_CARD_PICK: PromptRef (
            "Choose this card or 1 card with the [TS] trait from your trash to link",
                "リンクする、このカードか自分のトラッシュの特徴「TS」を持つカード1枚を選ぶ",
                "選擇這張卡片或我方廢卡區中 1 張擁有「TS」特徵的卡片進行連線",
                "选择此卡牌或我方废弃区中 1 张拥有“TS”特征的卡牌进行链接",
        ),
        LINK_HOST_PICK: PromptRef (
            "Choose 1 of your Digimon in the battle or breeding area to link the card to without paying the cost",
                "カードをコストを支払わずにリンクする自分のデジモン1体を選ぶ（バトル/育成エリア）",
                "選擇我方 1 隻數碼寶貝，與該卡片不需耗費消耗值連線（戰鬥區或育成區）",
                "选择我方 1 只数码宝贝，与该卡牌不支付费用链接（战斗区或养成区）",
        ),
        PREVENT_GATE: PromptRef (
            "Trash 1 of this [Vulcanusmon]'s link cards so it doesn't leave the battle area?",
                "この「ウルカヌスモン」のリンクカード1枚を破棄して、バトルエリアを離れないようにする？",
                "廢除此「伏爾坎獸」的 1 張連線卡片，使其不離開戰鬥區？",
                "丢弃此“武尔坎努斯兽”的 1 张链接卡牌，使其不会离开战斗区？",
        ),
    }
    bt25_102("BT25-102") {
        PLAY_PICK: PromptRef (
            "Choose up to 1 black or red [TS] trait Digimon card in your hand to play (cost -3)",
                "登場させる自分の手札の、特徴「TS」を持つ黒/赤のデジモンカードを1枚まで選ぶ（コスト-3）",
                "選擇至多 1 張我方手牌中擁有「TS」特徵的黑色／紅色數碼寶貝卡登場（登場消耗值-3）",
                "选择我方手牌中最多 1 张拥有“TS”特征的黑色／红色数码宝贝卡牌登场（登场费用-3）",
        ),
        SEC_GATE: PromptRef (
            "Play 1 level 4 or lower black or red [TS] trait Digimon card from your hand or trash without paying the cost?",
                "手札かトラッシュから、特徴「TS」を持つ黒/赤のLv.4以下のデジモンカード1枚をコストを支払わず登場させる？",
                "從我方手牌或廢卡區中，1 張擁有「TS」特徵的黑色／紅色 Lv.4以下數碼寶貝卡不需耗費消耗值登場？",
                "从我方的手牌或废弃区中，不支付费用登场 1 张拥有“TS”特征且等级不高于Lv.4的黑色／红色数码宝贝卡牌？",
        ),
    }
    bt25_103("BT25-103") {
        RETURN_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon (with as many or fewer digivolution cards as this Digimon) to return to the bottom of the deck",
                "デッキの下に戻す、このデジモンの進化元枚数以下の相手のデジモンを1体選ぶ",
                "選擇 1 隻進化元卡張數少於等於此數碼寶貝的進化元卡張數的對方數碼寶貝，放回卡組下面",
                "选择 1 只进化源张数不多于此数码宝贝进化源张数的对方数码宝贝，放回到卡组最下方",
        ),
        STRIP_PICK: PromptRef (
            "You may trash 1 digivolution card from your opponent's Digimon (choose it, or pick nothing to stop trashing digivolution cards)",
                "相手のデジモンの進化元を選んで1枚破棄できる（選ばなければ進化元の破棄を終了）",
                "可廢除對方數碼寶貝的 1 張進化元（不選則停止廢除進化元卡）",
                "可丢弃对方数码宝贝的 1 张进化源（不选则停止丢弃进化源）",
        ),
        END_GATE: PromptRef (
            "End this attack?",
                "このアタックを終了する？",
                "結束此次攻擊？",
                "结束此次攻击？",
        ),
    }
    bt25_104("BT25-104") {
        DEBUFF_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to get -15000 DP for the turn",
                "ターン終了まで、DP-15000する相手のデジモンを1体選ぶ",
                "選擇對方 1 隻數碼寶貝，這個回合 DP值-15000",
                "选择 1 只对方数码宝贝，本回合 DP-15000",
        ),
        TAMER_PICK: PromptRef (
            "Choose 1 Tamer card from your hand to play without paying the cost",
                "自分の手札から、コストを支払わず登場させるテイマーカード1枚を選ぶ",
                "從我方手牌中，選擇要不需耗費消耗值登場的 1 張馴獸師卡",
                "从我方手牌中，选择要不支付费用登场的 1 张驯兽师卡牌",
        ),
    }
    bt3_001("BT3-001") {
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with 1000 DP or less to delete",
                "消滅させるDP1000以下の相手のデジモンを1体選ぶ",
                "選擇要消滅的 1 隻DP值1000以下的對方數碼寶貝",
                "选择要消灭的 1 只DP不高于1000的对方数码宝贝",
        ),
    }
    bt3_008("BT3-008") {
        GROUP_RAGNA_LOARDMON: HeadingRef (
            "[RagnaLoardmon] Digimon card",
                "「ラグナロードモン」",
                "「諸神領主獸」",
                "“诸神之主兽”",
        ),
        GROUP_LEGEND_ARMS_DIGIMON: HeadingRef (
            "Digimon card with [Legend-Arms] in its type",
                "特徴に「Legend-Arms」を持つデジモンカード",
                "擁有「Legend-Arms」特徵的數碼寶貝卡",
                "拥有“Legend-Arms”特征的数码宝贝卡牌",
        ),
        REVEAL_RAGNA_PROMPT: PromptRef (
            "Choose 1 [RagnaLoardmon] Digimon card among the revealed cards to add to your hand",
                "オープンしたカードから、手札に加える「ラグナロードモン」のデジモンカードを1枚選ぶ",
                "從翻開的卡片中選擇 1 張「諸神領主獸」數碼寶貝卡加入手牌",
                "从翻开的卡牌中选择 1 张“诸神之主兽”数码宝贝卡牌加入手牌",
        ),
        REVEAL_LEGEND_PROMPT: PromptRef (
            "Choose 1 Digimon card with [Legend-Arms] in its type among the revealed cards to add to your hand",
                "オープンしたカードから、手札に加える特徴に「Legend-Arms」を持つデジモンカードを1枚選ぶ",
                "從翻開的卡片中選擇 1 張擁有「Legend-Arms」特徵的數碼寶貝卡加入手牌",
                "从翻开的卡牌中选择 1 张拥有“Legend-Arms”特征的数码宝贝卡牌加入手牌",
        ),
    }
    bt3_012("BT3-012") {
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with 2000 DP or less to delete",
                "消滅させるDP2000以下の相手のデジモンを1体選ぶ",
                "選擇要消滅的 1 隻 DP 值 2000 以下的對方數碼寶貝",
                "选择要消灭的 1 只 DP 不高于 2000 的对方数码宝贝",
        ),
    }
    bt3_014("BT3-014") {
        DP_TARGET: PromptRef (
            "Choose 1 of your opponent's level 4 or lower Digimon — its original DP becomes 1000 for the turn",
                "元々のDPがターン終了まで1000になる相手のLv.4以下のデジモンを1体選ぶ",
                "選擇 1 隻對方Lv.4 以下的數碼寶貝，這個回合其原本 DP值 變為 1000",
                "选择 1 只对方等级不高于Lv.4的数码宝贝，這個回合其原本 DP值 变为 1000",
        ),
    }
    bt3_015("BT3-015") {
        RETURN_GATE: PromptRef (
            "Return 1 level 7 Digimon card with [Virus] attribute from your trash to your hand?",
                "トラッシュからLv.7の[ウィルス種]のデジモンカード1枚を手札に戻す？",
                "將廢卡區中 1 張屬性為「病毒種」的 Lv.7 數碼寶貝卡加回手牌？",
                "将废弃区中 1 张属性为“病毒种”的 Lv.7 数码宝贝卡牌加回手牌？",
        ),
        RETURN_PICK: PromptRef (
            "Choose 1 level 7 Digimon card with [Virus] attribute from your trash to return to your hand",
                "手札に戻すLv.7の[ウィルス種]のデジモンカードを1枚選ぶ",
                "選擇廢卡區中 1 張屬性為「病毒種」的 Lv.7 數碼寶貝卡加回手牌",
                "选择废弃区中 1 张属性为“病毒种”的 Lv.7 数码宝贝卡牌加回手牌",
        ),
    }
    bt3_017("BT3-017") {
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with 4000 DP or less to delete",
                "消滅させるDP4000以下の相手のデジモンを1体選ぶ",
                "選擇要消滅的 1 隻 DP值 4000 以下的對方數碼寶貝",
                "选择要消灭的 1 只 DP 不高于 4000的对方数码宝贝",
        ),
    }
    bt3_018("BT3-018") {
        DEDIGI_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to trigger <De-Digivolve 2>",
                "≪退化2≫を発動する相手のデジモンを1体選ぶ",
                "選擇 1 隻對方的數碼寶貝觸發《退化2》",
                "选择 1 只对方的数码宝贝触发《退化2》",
        ),
    }
    bt3_019("BT3-019") {
        PLACE_GATE: PromptRef (
            "Place 1 [Durandamon] or [BryweLudramon] from your hand on top of this Digimon's digivolution cards to gain 3 memory?",
                "自分の手札の「デュランダモン」か「ブリウエルドラモン」1枚をこのデジモンの進化元の1番上に置いてメモリー+3？",
                "將我方手牌中的「杜蘭達獸」或「布利維路德獸」1 張放在此數碼寶貝進化元的最上面，記憶體+3？",
                "将我方的手牌中的“杜兰达兽”或“布利维路德龙兽”1 张置于此数码宝贝的进化源最上方，内存值+3？",
        ),
        PLACE_PICK: PromptRef (
            "Choose 1 [Durandamon] or [BryweLudramon] from your hand to place on top of this Digimon's digivolution cards",
                "このデジモンの進化元の1番上に置く「デュランダモン」か「ブリウエルドラモン」を自分の手札から1枚選ぶ",
                "選擇我方手牌中 1 張要放在此數碼寶貝進化元最上面的「杜蘭達獸」或「布利維路德獸」",
                "选择我方手牌中 1 张要置于此数码宝贝进化源最上方的“杜兰达兽”或“布利维路德龙兽”",
        ),
    }
    bt3_023("BT3-023") {
        TRASH_BOTTOM_PROMPT: PromptRef (
            "Choose 1 of your opponent's Digimon to trash its bottom digivolution card",
                "相手のデジモンを1体選び、その一番下の進化元カードを破棄する",
                "選擇 1 隻對方數碼寶貝，廢除其最下面的進化元",
                "选择 1 只对方数码宝贝，丢弃其最下方的进化源",
        ),
    }
    bt3_025("BT3-025") {
        UNSUSPEND_PICK: PromptRef (
            "Choose 1 of your level 4 or lower Digimon to unsuspend",
                "アクティブにするLv.4以下の自分のデジモンを1体選ぶ",
                "選擇我方 1 隻Lv.4以下數碼寶貝置為活動狀態",
                "选择我方 1 只等级不高于Lv.4的数码宝贝转换为活跃状态",
        ),
    }
    bt3_026("BT3-026") {
        TRASH_BOTTOM_PROMPT: PromptRef (
            "Choose 1 of your opponent's Digimon to trash its bottom digivolution card",
                "相手のデジモンを1体選び、その一番下の進化元カードを破棄する",
                "選擇 1 隻對方數碼寶貝，廢除其最下面的進化元",
                "选择 1 只对方数码宝贝，丢弃其最下方的进化源",
        ),
    }
    bt3_030("BT3-030") {
        PLAY_GATE: PromptRef (
            "Play 1 level 4 or lower digivolution card of one of your Digimon as another Digimon for free?",
                "自分のデジモン1体のLv.4以下の進化元カード1枚を、別のデジモンとしてコストを支払わずに登場させる？",
                "將我方 1 隻數碼寶貝下面 1 張 Lv.4 以下進化元不需耗費消耗值作為新數碼寶貝登場？",
                "将我方 1 只数码宝贝下方 1 张 等级不高于 Lv.4 的进化源不支付费用作为新数码宝贝登场？",
        ),
        UNDER_PICK: PromptRef (
            "Choose the level 4 or lower digivolution card to play as a new Digimon",
                "別のデジモンとして登場させるLv.4以下の進化元カードを1枚選ぶ",
                "選擇要作為新數碼寶貝登場的 Lv.4 以下進化元",
                "选择要作为新数码宝贝登场的 等级不高于 Lv.4 的进化源",
        ),
    }
    bt3_033("BT3-033") {
        DEBUFF_TARGET: PromptRef (
            "Choose 1 of your opponent's Digimon to get -1000 DP for the turn",
                "ターン終了まで、DP-1000する相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝，直到回合結束 DP值-1000",
                "选择 1 只对方数码宝贝，直到回合结束 DP -1000",
        ),
    }
    bt3_034("BT3-034") {
        ADD_GATE: PromptRef (
            "Add the top card of your security stack to your hand to trigger ＜Draw 1＞?",
                "セキュリティを上から1枚手札に加えて≪1ドロー≫を発動する？",
                "將安全區最上面 1 張卡片加入手牌以發動《1抽》？",
                "将安防区最上方 1 张卡牌加入手牌以发动《抽1张卡》？",
        ),
        LOOK: PromptRef (
            "Look at the top card of your security stack",
                "セキュリティの内容を上から1枚確認する",
                "查看安全區最上面 1 張卡片",
                "查看安防区最上方 1 张卡牌",
        ),
    }
    bt3_035("BT3-035") {
        DEBUFF_TARGET: PromptRef (
            "Choose 1 of your opponent's Digimon to get -1000 DP for the turn",
                "ターン終了まで、DP-1000する相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝，直到回合結束 DP值-1000",
                "选择 1 只对方数码宝贝，直到回合结束 DP -1000",
        ),
    }
    bt3_039("BT3-039") {
        SEC_ATK_DOWN_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to gain ＜Security Attack -2＞ until the end of your opponent's next turn",
                "次の相手のターン終了時まで≪セキュリティアタック-2≫を得る相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝，使其獲得《安全區攻擊-2》直到下一個對方回合結束",
                "选择 1 只对方数码宝贝，使其获得《安防攻击-2》直到下个对方的回合结束",
        ),
        PLAY_GATE: PromptRef (
            "Play 1 yellow level 3 Digimon card from your hand without paying its memory cost?",
                "手札の黄色のLv.3のデジモンカードを1枚、コストを支払わずに登場させる？",
                "從手牌不需耗費消耗值登場 1 張黃色Lv.3 數碼寶貝卡？",
                "从手牌不支付费用登场 1 张黄色Lv.3 数码宝贝卡牌？",
        ),
    }
    bt3_041("BT3-041") {
        TRASH_TO_SEC: PromptRef (
            "Choose 1 yellow Digimon card from your trash to place on top of your security stack face down",
                "自分のトラッシュの黄色のデジモンカード1枚を選び、セキュリティの上に裏向きで置く",
                "從廢卡區選擇 1 張黃色數碼寶貝卡，背面朝上放到安全區上面",
                "从废弃区选择 1 张黄色数码宝贝卡牌，正面朝下放到安防区最上方",
        ),
    }
    bt3_042("BT3-042") {
        DP_DOWN_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to get -6000 DP for the turn",
                "ターン終了までDP-6000する相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝，這個回合 DP值-6000",
                "选择 1 只对方数码宝贝，本回合 DP-6000",
        ),
    }
    bt3_043("BT3-043") {
        SEC_ATK_DOWN_PICK: PromptRef (
            "Choose up to 5 of your opponent's Digimon to gain ＜Security Attack -2＞ until the end of your opponent's next turn",
                "次の相手のターン終了時まで≪セキュリティアタック-2≫を得る相手のデジモンを5体まで選ぶ",
                "選擇至多 5 隻對方數碼寶貝，使其獲得《安全區攻擊-2》直到下一個對方回合結束",
                "选择最多 5 只对方数码宝贝，使其获得《安防攻击-2》直到下个对方的回合结束",
        ),
        DP_DOWN_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to get -11000 DP for the turn",
                "ターン終了までDP-11000する相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝，這個回合DP值-11000",
                "选择 1 只对方数码宝贝，本回合DP-11000",
        ),
    }
    bt3_051("BT3-051") {
        GROUP_LV5_ADD: HeadingRef (
            "level 5 Digimon card",
                "Lv.5のデジモンカード",
                "Lv.5的數碼寶貝卡",
                "Lv.5的数码宝贝卡牌",
        ),
        GROUP_LV6_ADD: HeadingRef (
            "level 6 Digimon card",
                "Lv.6のデジモンカード",
                "Lv.6的數碼寶貝卡",
                "Lv.6的数码宝贝卡牌",
        ),
        ADD_LV5: PromptRef (
            "Add 1 level 5 Digimon among the revealed cards to your hand",
                "オープンしたカードからLv.5のデジモンを1枚手札に加える",
                "從翻開的卡片中將 1 張Lv.5 數碼寶貝加入手牌",
                "从翻开的卡牌中将 1 张Lv.5 数码宝贝加入手牌",
        ),
        ADD_LV6: PromptRef (
            "Add 1 level 6 Digimon among the revealed cards to your hand",
                "オープンしたカードからLv.6のデジモンを1枚手札に加える",
                "從翻開的卡片中將 1 張Lv.6 數碼寶貝加入手牌",
                "从翻开的卡牌中将 1 张Lv.6 数码宝贝加入手牌",
        ),
    }
    bt3_054("BT3-054") {
        SUSPEND_GATE: PromptRef (
            "Suspend 1 of your Digimon to reduce this digivolution's cost by 3? (＜Digisorption -3＞)",
                "自分のデジモンを1体レストさせて、この進化の支払うコスト-3にする？（≪吸収進化-3≫）",
                "使我方 1 隻數碼寶貝休息，使此進化耗費的消耗值 -3？（《吸收進化-3》）",
                "将我方 1 只数码宝贝转换为休息状态，使此进化需支付的费用 -3？（《吸收进化-3》）",
        ),
        SUSPEND_PICK: PromptRef (
            "Choose 1 of your Digimon to suspend",
                "レストさせる自分のデジモンを1体選ぶ",
                "選擇要使其休息的 1 隻我方數碼寶貝",
                "选择要转换为休息状态的 1 只我方数码宝贝",
        ),
    }
    bt3_056("BT3-056") {
        SUSPEND_GATE: PromptRef (
            "Suspend 1 Digimon to reduce this digivolution's cost by 3? (＜Digisorption -3＞)",
                "デジモンを1体レストさせて、この進化の支払うコスト-3にする？（≪吸収進化-3≫）",
                "讓 1 隻數碼寶貝休息，使此進化耗費的消耗值 -3？（《吸收進化-3》）",
                "将 1 只数码宝贝转换为休息状态，使此进化需支付的费用 -3？（《吸收进化-3》）",
        ),
        SUSPEND_PICK: PromptRef (
            "Choose 1 of your Digimon to suspend",
                "レストさせる自分のデジモンを1体選ぶ",
                "選擇要休息的 1 隻我方數碼寶貝",
                "选择要转换为休息状态的 1 只我方数码宝贝",
        ),
    }
    bt3_057("BT3-057") {
        SUSPEND_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to suspend (it can't unsuspend during your opponent's next unsuspend phase)",
                "レストさせる相手のデジモンを1体選ぶ（次の相手のアクティブフェイズでアクティブにならない）",
                "選擇要使其休息的 1 隻對方數碼寶貝（其下一個活動階段無法為活動狀態）",
                "选择要转换为休息状态的 1 只对方数码宝贝（其下个激活阶段无法转换为活跃状态）",
        ),
    }
    bt3_062("BT3-062") {
        GROUP_RAGNA_LOARDMON: HeadingRef (
            "[RagnaLoardmon] Digimon card",
                "「ラグナロードモン」",
                "「諸神領主獸」",
                "“诸神之主兽”",
        ),
        GROUP_LEGEND_ARMS_DIGIMON: HeadingRef (
            "Digimon card with [Legend-Arms] in its type",
                "特徴に「Legend-Arms」を持つデジモンカード",
                "擁有「Legend-Arms」特徵的數碼寶貝卡",
                "拥有“Legend-Arms”特征的数码宝贝卡牌",
        ),
        REVEAL_RAGNA_PROMPT: PromptRef (
            "Choose 1 [RagnaLoardmon] Digimon card among the revealed cards to add to your hand",
                "オープンしたカードから、手札に加える「ラグナロードモン」のデジモンカードを1枚選ぶ",
                "從翻開的卡片中選擇 1 張「諸神領主獸」數碼寶貝卡加入手牌",
                "从翻开的卡牌中选择 1 张“诸神之主兽”数码宝贝卡牌加入手牌",
        ),
        REVEAL_LEGEND_PROMPT: PromptRef (
            "Choose 1 Digimon card with [Legend-Arms] in its type among the revealed cards to add to your hand",
                "オープンしたカードから、手札に加える特徴に「Legend-Arms」を持つデジモンカードを1枚選ぶ",
                "從翻開的卡片中選擇 1 張擁有「Legend-Arms」特徵的數碼寶貝卡加入手牌",
                "从翻开的卡牌中选择 1 张拥有“Legend-Arms”特征的数码宝贝卡牌加入手牌",
        ),
    }
    bt3_064("BT3-064") {
        DEDIGIVOLVE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to ＜De-Digivolve 1＞",
                "≪退化1≫させる相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝進行《退化1》",
                "选择 1 只对方数码宝贝进行《退化1》",
        ),
    }
    bt3_069("BT3-069") {
        DEDIGIVOLVE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to ＜De-Digivolve 1＞",
                "≪退化1≫させる相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝進行《退化1》",
                "选择 1 只对方数码宝贝进行《退化1》",
        ),
    }
    bt3_071("BT3-071") {
        RETURN_PICK: PromptRef (
            "Choose a level 7 Digimon card with the [Virus] attribute in your trash to return to your hand",
                "手札に戻す、特徴に「ウィルス種」を持つLv.7のデジモンカードをトラッシュから1枚選ぶ",
                "選擇 1 張廢卡區中擁有「病毒種」特徵的 Lv.7 數碼寶貝卡放回手牌",
                "选择 1 张废弃区中拥有“病毒种”特征的 Lv.7 数码宝贝卡牌放回到手牌",
        ),
    }
    bt3_086("BT3-086") {
        PAY_GATE: PromptRef (
            "Pay 3 memory to play 1 [MaloMyotismon] from your hand for free, then delete this Digimon?",
                "メモリーを-3することで、手札の「ベリアルヴァンデモン」を1枚コストを支払わずに登場させ、このデジモンを消滅させる？",
                "記憶體-3，從我方手牌中 1 張「貝利亞吸血魔獸」不需耗費消耗值即可登場，之後消滅此數碼寶貝？",
                "将内存值-3，不支付费用从手牌登场 1 张“贝利亚吸血魔兽”，然后消灭此数码宝贝？",
        ),
        PLAY_PICK: PromptRef (
            "Choose the [MaloMyotismon] in your hand to play for free",
                "コストを支払わずに登場させる手札の「ベリアルヴァンデモン」を1枚選ぶ",
                "選擇要不需耗費消耗值登場的手牌「貝利亞吸血魔獸」",
                "选择要不支付费用登场的手牌“贝利亚吸血魔兽”",
        ),
    }
    bt3_087("BT3-087") {
        PAY_GATE: PromptRef (
            "Pay 3 memory to play 1 [MaloMyotismon] from your trash for free, then delete this Digimon?",
                "メモリーを-3することで、トラッシュの「ベリアルヴァンデモン」を1枚コストを支払わずに登場させ、このデジモンを消滅させる？",
                "記憶體-3，從我方廢卡區中 1 張「貝利亞吸血魔獸」不需耗費消耗值即可登場，之後消滅此數碼寶貝？",
                "将内存值-3，不支付费用从废弃区登场 1 张“贝利亚吸血魔兽”，然后消灭此数码宝贝？",
        ),
        PLAY_PICK: PromptRef (
            "Choose the [MaloMyotismon] in your trash to play for free",
                "コストを支払わずに登場させるトラッシュの「ベリアルヴァンデモン」を1枚選ぶ",
                "選擇要不需耗費消耗值登場的廢卡區「貝利亞吸血魔獸」",
                "选择要不支付费用登场的废弃区“贝利亚吸血魔兽”",
        ),
    }
    bt3_088("BT3-088") {
        TRASH_PICK: PromptRef (
            "Choose 2 cards in your hand to trash",
                "破棄する手札を2枚選ぶ",
                "選擇 2 張手牌廢除",
                "选择 2 张手牌丢弃",
        ),
        DELETE_LV3: PromptRef (
            "Choose 1 of your opponent's level 3 Digimon to delete",
                "消滅させるLv.3の相手のデジモンを1体選ぶ",
                "選擇要消滅的 1 隻對方Lv.3數碼寶貝",
                "选择要消灭的 1 只对方Lv.3数码宝贝",
        ),
    }
    bt3_090("BT3-090") {
        PLAY_PICK: PromptRef (
            "Choose 1 purple or yellow Digimon card with level 4 or less in your trash to play without paying its cost",
                "コストを支払わずに登場させる、トラッシュのLv.4以下の紫か黄のデジモンカードを1枚選ぶ",
                "選擇要不需耗費消耗值登場的 1 張廢卡區內 等级不高于 Lv.4 的紫色或黃色數碼寶貝卡",
                "选择要不支付费用登场的 1 张废弃区内 等级不高于 Lv.4 的紫色或黄色数码宝贝卡牌",
        ),
    }
    bt3_091("BT3-091") {
        RETURN_PICK: PromptRef (
            "Choose up to 2 purple Option cards in your trash to return to your hand",
                "手札に戻す紫のオプションカードを2枚まで選ぶ",
                "選擇至多 2 張要放回手牌的廢卡區紫色行動卡",
                "选择最多 2 张要放回手牌的废弃区紫色选项卡牌",
        ),
    }
    bt3_093("BT3-093") {
        GROUP_BLUE_DIGIMON: HeadingRef (
            "blue Digimon card",
                "青のデジモンカード",
                "藍色的數碼寶貝卡片",
                "蓝色数码宝贝卡牌",
        ),
        GROUP_GREEN_DIGIMON: HeadingRef (
            "green Digimon card",
                "緑のデジモンカード",
                "綠色的數碼寶貝卡片",
                "绿色数码宝贝卡牌",
        ),
        REVEAL_BLUE_PROMPT: PromptRef (
            "Choose 1 blue Digimon among the revealed cards to add to your hand",
                "オープンしたカードから、手札に加える青のデジモンを1枚選ぶ",
                "從翻開的卡片中選擇 1 張藍色數碼寶貝加入手牌",
                "从翻开的卡牌中选择 1 张蓝色数码宝贝加入手牌",
        ),
        REVEAL_GREEN_PROMPT: PromptRef (
            "Choose 1 green Digimon among the revealed cards to add to your hand",
                "オープンしたカードから、手札に加える緑のデジモンを1枚選ぶ",
                "從翻開的卡片中選擇 1 張綠色數碼寶貝加入手牌",
                "从翻开的卡牌中选择 1 张绿色数码宝贝加入手牌",
        ),
    }
    bt3_094("BT3-094") {
        SUSPEND_GATE: PromptRef (
            "Suspend this Tamer to gain 1 memory?",
                "このテイマーをレストさせることで、メモリー+1？",
                "使此馴獸師休息，記憶體+1？",
                "将此驯兽师转换为休息状态，并使内存值+1？",
        ),
    }
    bt3_096("BT3-096") {
        SUSPEND_GATE: PromptRef (
            "Suspend this Tamer to gain 1 memory?",
                "このテイマーをレストさせることで、メモリー+1？",
                "使此馴獸師休息，記憶體+1？",
                "将此驯兽师转换为休息状态，并使内存值+1？",
        ),
    }
    bt3_097("BT3-097") {
        GRANT_PICK: PromptRef (
            "Choose 1 of your Digimon to gain \"This Digimon doesn't activate the [Security] effects of any Option cards it checks\" for the turn",
                "ターン終了まで「このデジモンがチェックしたオプションカードの【セキュリティ】効果は発揮しない。」の効果を得る自分のデジモンを1体選ぶ",
                "選擇 1 隻我方數碼寶貝：此回合內，該數碼寶貝確認過的行動卡片不會發揮【安全區】效果",
                "选择 1 只我方数码宝贝，本回合获得“此数码宝贝判定的选项卡牌不发动【安防】效果。”的效果",
        ),
    }
    bt3_098("BT3-098") {
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with 13000 DP or more to delete",
                "消滅させるDP13000以上の相手のデジモンを1体選ぶ",
                "選擇要消滅的 1 隻 DP值 13000 以上的對方數碼寶貝",
                "选择要消灭的 1 只 DP 13000 或更高的对方数码宝贝",
        ),
    }
    bt3_100("BT3-100") {
        SUSPEND_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with no digivolution cards to suspend",
                "進化元のない相手のデジモンを1体レストさせる",
                "選擇要使其休息的 1 隻沒有進化元的對方數碼寶貝",
                "选择要转换为休息状态的 1 只没有进化源的对方数码宝贝",
        ),
    }
    bt3_101("BT3-101") {
        DEBUFF_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to get -3000 DP and ＜Security Attack -1＞",
                "DP-3000と≪セキュリティアタック-1≫を与える相手のデジモンを1体選ぶ",
                "選擇要獲得 DP值-3000 與《安全區攻擊-1》的 1 隻對方數碼寶貝",
                "选择要获得 DP-3000 与《安防攻击-1》的 1 只对方数码宝贝",
        ),
    }
    bt3_102("BT3-102") {
        OPP_TRASH_TOP: PromptRef (
            "You may trash your top security card (if you don't, your opponent ＜Recovery +1 (Deck)＞)",
                "セキュリティを上から1枚破棄できる（しなければ、相手は≪リカバリー+1《デッキ》≫）",
                "你可廢除安全區最上面 1 張（若不廢除，對方《復活+1《卡組》》）",
                "你可丢弃安防区最上方 1 张（若不丢弃，对方《恢复+1〈卡组〉》）",
        ),
    }
    bt3_103("BT3-103") {
        SUSPEND_GATE: PromptRef (
            "Suspend 1 of your Digimon to reduce this green Digimon's digivolution cost by 5?",
                "自分のデジモンを1体レストさせて、この緑のデジモンの進化コスト-5にする？",
                "讓我方 1 隻數碼寶貝休息，使此綠色數碼寶貝進化耗費的消耗值 -5？",
                "将我方 1 只数码宝贝转换为休息状态，使此绿色数码宝贝进化需支付的费用 -5？",
        ),
        SUSPEND_PICK: PromptRef (
            "Choose 1 Digimon to suspend (yours, or your opponent's when an effect allows it)",
                "レストさせるデジモンを1体選ぶ（自分、または効果で相手のデジモンも選べる）",
                "選擇要休息的 1 隻數碼寶貝（我方，或效果允許時可選對方）",
                "选择要转换为休息状态的 1 只数码宝贝（我方，或效果允许时可选对方）",
        ),
    }
    bt3_104("BT3-104") {
        RESTRICT_PICK: PromptRef (
            "Choose up to 2 of your opponent's Digimon that can't attack or block",
                "アタックもブロックもできなくする相手のデジモンを2体まで選ぶ",
                "選擇至多 2 隻對方數碼寶貝，使其無法攻擊或格擋",
                "选择最多 2 只对方数码宝贝，使其无法攻击或阻挡",
        ),
        RESTRICT_PICK_SEC: PromptRef (
            "Choose up to 2 of your opponent's Digimon that can't attack for the turn",
                "このターンアタックできなくする相手のデジモンを2体まで選ぶ",
                "選擇至多 2 隻對方數碼寶貝，這個回合無法攻擊",
                "选择最多 2 只对方数码宝贝，本回合无法攻击",
        ),
        BOUNCE_PICK: PromptRef (
            "Choose 1 of your opponent's suspended Digimon to return to its owner's hand",
                "持ち主の手札に戻す相手のレスト状態のデジモンを1体選ぶ",
                "選擇 1 隻對方休息狀態的數碼寶貝放回其持有者手牌",
                "选择 1 只对方休息状态的数码宝贝放回到其持有者手牌",
        ),
    }
    bt3_105("BT3-105") {
        GRANT_PICK: PromptRef (
            "Choose 1 of your Digimon to gain ＜Reboot＞ and \"This Digimon can't have its DP reduced or be returned to its owner's hand or deck\"",
                "≪再起動≫と「このデジモンは、DPをマイナスされず、手札、デッキに戻らない。」の効果を得る自分のデジモンを1体選ぶ",
                "選擇 1 隻我方數碼寶貝，獲得《再起動》與「此數碼寶貝不會損失DP值，不會放回手牌、卡組。」的效果",
                "选择 1 只我方数码宝贝，获得《重启》和“此数码宝贝的DP不会减少，不会放回到手牌、卡组中。”效果",
        ),
    }
    bt3_107("BT3-107") {
        DEDIGIV_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to ＜De-Digivolve 1＞ (then delete it if its play cost becomes 4 or less)",
                "≪退化1≫させる相手のデジモンを1体選ぶ（退化後の登場コストが4以下なら消滅させる）",
                "選擇 1 隻對方數碼寶貝進行《退化1》（退化後登場消耗值 4 以下則消滅）",
                "选择 1 只对方数码宝贝进行《退化1》（退化后登场费用不高于 4则消灭）",
        ),
    }
    bt3_108("BT3-108") {
        GRANT_PICK: PromptRef (
            "Choose 1 of your Digimon to gain ＜Retaliation＞ until the end of your opponent's next turn",
                "次の相手のターン終了時まで≪道連れ≫を得る自分のデジモンを1体選ぶ",
                "選擇 1 隻我方數碼寶貝，獲得《同行》直到下一個對方回合結束",
                "选择 1 只我方数码宝贝，获得《同归于尽》直到下个对方的回合结束",
        ),
    }
    bt3_109("BT3-109") {
        GRANT_PICK: PromptRef (
            "Choose 1 of your Digimon to gain \"[On Deletion] Play this card without paying its memory cost. Any [On Play] effects on Digimon played with this effect don't activate\" for the turn",
                "このターンの間、「【消滅時】このカードをコストを支払わずに登場させる。この効果で登場したデジモンの【登場時】効果は発揮しない。」の効果を得る自分のデジモンを1体選ぶ",
                "選擇我方 1 隻數碼寶貝，此回合內獲得「【消滅時】不需耗費消耗值即可登場。以此效果登場的數碼寶貝不會發揮【登場時】效果。」的效果",
                "选择我方的 1 只数码宝贝，本回合获得“【消灭时】不支付费用登场此卡牌。通过此效果登场的数码宝贝不发动【登场时】效果”效果",
        ),
    }
    bt3_110("BT3-110") {
        PLAY_PICK: PromptRef (
            "Choose 1 level 5 purple Digimon card in your trash to play without paying its cost (its [On Play] doesn't activate)",
                "コストを支払わず登場させるトラッシュのLv.5の紫のデジモンカードを1枚選ぶ（【登場時】効果は発揮しない）",
                "選擇 1 張廢卡區的Lv.5 紫色數碼寶貝卡不需耗費消耗值登場（其【登場時】效果不發揮）",
                "选择 1 张废弃区的Lv.5 紫色数码宝贝卡牌不支付费用登场（其【登场时】效果不发动）",
        ),
    }
    bt3_112("BT3-112") {
        UNSUSPEND_GATE: PromptRef (
            "Return 1 of this Digimon's level 6 digivolution cards to your hand to make it unblockable for the turn?",
                "このデジモンのLv.6の進化元を1枚手札に戻して、このターン、このデジモンをブロックされないようにする？",
                "將此數碼寶貝的 1 張 Lv.6 進化元放回手牌，使其這個回合不會遭到格擋？",
                "将此数码宝贝的 1 张 Lv.6 进化源放回手牌，使其本回合不会被阻挡？",
        ),
        RETURN_PICK: PromptRef (
            "Choose a level 6 digivolution card to return to your hand",
                "手札に戻すLv.6の進化元を1枚選ぶ",
                "選擇要放回手牌的 1 張 Lv.6 進化元",
                "选择要放回手牌的 1 张 Lv.6 进化源",
        ),
    }
    bt4_002("BT4-002") {
        TRASH_PICK: PromptRef (
            "Choose 1 of your opponent's level 4 or lower Digimon — trash its bottom digivolution card",
                "進化元の一番下を破棄する相手のLv.4以下のデジモンを1体選ぶ",
                "選擇 1 隻對方Lv.4 以下的數碼寶貝，廢除其最下面進化元",
                "选择 1 只对方等级不高于 Lv.4的数码宝贝，丢弃其最下方进化源",
        ),
    }
    bt4_003("BT4-003") {
        DP_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to get -1000 DP for the turn",
                "ターン終了までDP-1000する相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝，這個回合DP值-1000",
                "选择 1 只对方数码宝贝，本回合DP-1000",
        ),
    }
    bt4_009("BT4-009") {
        GROUP_HYBRID_DIGIMON: HeadingRef (
            "Digimon card with [Hybrid] in its form",
                "特徴に「ハイブリッド体」を持つデジモンカード",
                "擁有「混合體」特徵的數碼寶貝卡",
                "拥有“混合体”特征的数码宝贝卡牌",
        ),
        GROUP_RED_TAMER: HeadingRef (
            "red Tamer card",
                "赤のテイマーカード",
                "紅色馴獸師卡",
                "红色驯兽师卡牌",
        ),
        REVEAL_PROMPT: PromptRef (
            "Choose 1 [Hybrid] form Digimon and/or 1 red Tamer among the revealed cards to add to your hand",
                "オープンしたカードから特徴に「ハイブリッド体」を持つデジモン1枚と/または赤のテイマー1枚を手札に加える",
                "從翻開的卡片中選擇 1 張擁有「混合體」特徵的數碼寶貝和/或 1 張紅色馴獸師加入手牌",
                "从翻开的卡牌中选择 1 张拥有“混合体”特征的数码宝贝和/或 1 张红色驯兽师加入手牌",
        ),
    }
    bt4_012("BT4-012") {
        BURST_GATE: PromptRef (
            "Activate ＜Digi-Burst 2＞ (trash 2 of this Digimon's digivolution cards) to delete 1 of your opponent's Digimon with 4000 DP or less?",
                "≪デジバースト2≫（このデジモンの進化元を2枚破棄）を発動して、DP4000以下の相手のデジモン1体を消滅させる？",
                "發動《數碼爆裂2》（廢除此數碼寶貝的 2 張進化元），消滅 1 隻DP值4000以下的對方數碼寶貝？",
                "发动≪数码爆裂2≫（丢弃此数码宝贝的 2 张进化源），消灭 1 只DP不高于4000的对方数码宝贝？",
        ),
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with 4000 DP or less to delete",
                "消滅させるDP4000以下の相手のデジモンを1体選ぶ",
                "選擇要消滅的 1 隻DP值4000以下的對方數碼寶貝",
                "选择要消灭的 1 只DP不高于4000的对方数码宝贝",
        ),
    }
    bt4_017("BT4-017") {
        BURST_GATE: PromptRef (
            "Activate ＜Digi-Burst 2＞ (trash 2 of this Digimon's digivolution cards) to play a red or yellow Tamer with a play cost of 4 or less from your hand without paying its memory cost?",
                "≪デジバースト2≫（このデジモンの進化元を2枚破棄）を発動して、手札の赤か黄の登場コスト4以下のテイマーカード1枚をコストを支払わずに登場させる？",
                "發動《數碼爆裂2》（廢除此數碼寶貝的 2 張進化元），將手牌 1 張紅色或黃色、登場消耗值 4 以下的馴獸師卡不需耗費消耗值即可登場？",
                "发动≪数码爆裂2≫（丢弃此数码宝贝的 2 张进化源），将手牌 1 张红色或黄色、登场费用不高于 4的驯兽师卡牌不支付费用登场？",
        ),
        DP_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to get -2000 DP for the turn",
                "ターン終了までDP-2000にする相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝，這個回合 DP值-2000",
                "选择 1 只对方数码宝贝，本回合 DP-2000",
        ),
    }
    bt4_019("BT4-019") {
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with 8000 DP or less to delete",
                "消滅させるDP8000以下の相手のデジモンを1体選ぶ",
                "選擇要消滅的 1 隻 DP值 8000 以下的對方數碼寶貝",
                "选择要消灭的 1 只 DP 不高于 8000的对方数码宝贝",
        ),
    }
    bt4_023("BT4-023") {
        GROUP_HYBRID_DIGIMON: HeadingRef (
            "Digimon card with [Hybrid] in its form",
                "特徴に「ハイブリッド体」を持つデジモンカード",
                "擁有「混合體」特徵的數碼寶貝卡",
                "拥有“混合体”特征的数码宝贝卡牌",
        ),
        GROUP_BLUE_TAMER: HeadingRef (
            "blue Tamer card",
                "青のテイマーカード",
                "藍色馴獸師卡",
                "蓝色驯兽师卡牌",
        ),
        ADD_HYBRID: PromptRef (
            "Add 1 [Hybrid] form Digimon card to your hand",
                "[ハイブリッド体]形態のデジモンカードを1枚手札に加える",
                "將 1 張[混合體]形態的數碼寶貝卡加入手牌",
                "将 1 张[混合体]形态的数码宝贝卡牌加入手牌",
        ),
        ADD_BLUE_TAMER: PromptRef (
            "Add 1 blue Tamer card to your hand",
                "青のテイマーカードを1枚手札に加える",
                "將 1 張藍色馴獸師卡加入手牌",
                "将 1 张蓝色驯兽师卡牌加入手牌",
        ),
    }
    bt4_026("BT4-026") {
        BURST_GATE: PromptRef (
            "Activate ＜Digi-Burst 2＞ (trash 2 of this Digimon's digivolution cards) to ＜Draw 1＞?",
                "≪デジバースト2≫（このデジモンの進化元を2枚破棄）を発動して、≪1ドロー≫する？",
                "發動《數碼爆裂2》（廢除此數碼寶貝的 2 張進化元），《1抽》？",
                "发动≪数码爆裂2≫（丢弃此数码宝贝的 2 张进化源），《抽1张卡》？",
        ),
    }
