    bt21_077("BT21-077") {
        TRASH_GATE: PromptRef (
            "Trash 1 card with [Gammamon] in its text from your hand to give 1 of your opponent's Digimon ＜Collision＞ and \"[Start of Your Main Phase] This Digimon attacks.\" until the end of their turn?",
                "自分の手札の「ガンマモン」の記述があるカード1枚を破棄し、相手のターン終了まで、相手のデジモン1体に≪衝突≫と「【自分のメインフェイズ開始時】このデジモンでアタックする。」の効果を与える？",
                "廢除我方手牌中 1 張有記載「伽馬獸」的卡片，在對方回合結束前造成對方 1 隻數碼寶貝《衝突》和「【我方主要階段開始時】使用此數碼寶貝進行攻擊。」的效果？",
                "丢弃我方手牌中 1 张记述有“伽马兽”的卡牌，直到对方的回合结束为止给与对方 1 只数码宝贝《冲突》和“【我方的主要阶段开始时】用此数码宝贝进行攻击。”效果？",
        ),
        TRASH_PICK: PromptRef (
            "Choose 1 card with [Gammamon] in its text in your hand to trash",
                "自分の手札から、破棄する「ガンマモン」の記述があるカード1枚を選ぶ",
                "選擇我方手牌中要廢除的 1 張有記載「伽馬獸」的卡片",
                "选择我方手牌中要丢弃的 1 张记述有“伽马兽”的卡牌",
        ),
        TARGET_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to gain ＜Collision＞ and \"[Start of Your Main Phase] This Digimon attacks.\" until the end of their turn",
                "相手のターン終了まで、≪衝突≫と「【自分のメインフェイズ開始時】このデジモンでアタックする。」の効果を与える相手のデジモン1体を選ぶ",
                "選擇對方 1 隻數碼寶貝，在對方回合結束前造成《衝突》和「【我方主要階段開始時】使用此數碼寶貝進行攻擊。」的效果",
                "选择对方 1 只数码宝贝，直到对方的回合结束为止给与《冲突》和“【我方的主要阶段开始时】用此数码宝贝进行攻击。”效果",
        ),
        PLAY_TOP_GATE: PromptRef (
            "Play 1 [Canoweissmon] or 1 level 4 or lower Digimon card with [Gammamon] in its text from your trash without paying the cost?",
                "自分のトラッシュから「カノーヴァイスモン」1枚か「ガンマモン」の記述があるLv.4以下のデジモンカード1枚をコストを支払わずに登場させる？",
                "從我方廢卡區不需耗費消耗值登場 1 張「卡諾維斯獸」或有記載「伽馬獸」的 Lv.4 以下數碼寶貝卡？",
                "从我方废弃区不支付费用登场 1 张“卡诺维斯兽”或记述有“伽马兽”且等级不高于 Lv.4 的数码宝贝卡牌？",
        ),
        PLAY_INH_GATE: PromptRef (
            "Play 1 level 4 or lower Digimon card with [Gammamon] in its text from your trash without paying the cost?",
                "自分のトラッシュから「ガンマモン」の記述があるLv.4以下のデジモンカード1枚をコストを支払わずに登場させる？",
                "從我方廢卡區不需耗費消耗值登場 1 張有記載「伽馬獸」的 Lv.4 以下數碼寶貝卡？",
                "从我方废弃区不支付费用登场 1 张记述有“伽马兽”且等级不高于 Lv.4 的数码宝贝卡牌？",
        ),
    }
    bt21_078("BT21-078") {
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to delete (level 4 or lower; maximum +1 if your Tamers have 2 or more total colors)",
                "消滅させるLv.4以下の相手のデジモンを1体選ぶ（自分のテイマーの色合計が2色以上なら、Lv.上限+1）",
                "選擇要消滅的 1 隻Lv.4以下的對方數碼寶貝（若我方馴獸師合計有2種顏色以上，Lv.上限+1）",
                "选择要消灭的 1 只等级不高于Lv.4的对方数码宝贝（若我方驯兽师的颜色合计为2种或更多，Lv.数值上限+1）",
        ),
    }
    bt21_079("BT21-079") {
        PLAY_GATE: PromptRef (
            "Play 1 Digimon card with [Guilmon] or [Growlmon] in its name from your trash without paying the cost (play cost maximum 3, plus 2 for every 10 total cards in both players' trashes)?",
                "自分のトラッシュの名称に[ギルモン]/[グラウモン]を含むデジモンカードを1枚、コストを支払わず登場させる（登場コスト上限は3、お互いのトラッシュ合計10枚ごとに上限+2）？",
                "從我方廢卡區不需耗費消耗值登場1張名稱包含「基爾獸」/「古拉獸」的數碼寶貝卡（登場消耗值上限為3，雙方廢卡區合計每10張卡片，上限+2）？",
                "从我方废弃区不支付费用登场1张名称中包含“基尔兽”/“古拉兽”的数码宝贝卡牌（登场费用上限为3，双方废弃区合计每10张卡牌，上限+2）？",
        ),
        PLAY_PICK: PromptRef (
            "Choose the Digimon card with [Guilmon] or [Growlmon] in its name in your trash to play without paying the cost",
                "コストを支払わず登場させる、自分のトラッシュの名称に[ギルモン]か[グラウモン]を含むデジモンカードを選ぶ",
                "選擇要不需耗費消耗值登場的、我方廢卡區中名稱包含「基爾獸」或「古拉獸」的數碼寶貝卡",
                "选择要不支付费用登场的、我方废弃区中名称中包含“基尔兽”或“古拉兽”的数码宝贝卡牌",
        ),
    }
    bt21_080("BT21-080") {
        SUSPEND_GATE: PromptRef (
            "Suspend this Tamer to ＜Draw 1＞ and gain 1 memory?",
                "このテイマーをレストさせ、≪1ドロー≫してメモリー+1する？",
                "使此馴獸師休息以 《1抽》 並增加 1 記憶體？",
                "将此驯兽师转换为休息状态，并《抽1张卡》，且内存值+1？",
        ),
    }
    bt21_081("BT21-081") {
        SUSPEND_GATE: PromptRef (
            "Suspend this Tamer to give 1 of your Digimon with the [Reptile] or [Dragonkin] trait ＜Piercing＞ for the turn and make it attack?",
                "このテイマーをレストさせ、ターン終了まで特徴に[爬虫類型]/[竜人型]を持つ自分のデジモン1体に≪貫通≫を与え、そのデジモンでアタックする？",
                "使此馴獸師休息，在這個回合結束前，給我方 1 隻擁有[爬蟲類型]/[龍人型]特徵的數碼寶貝《貫通》，並使用該數碼寶貝進行攻擊？",
                "将此驯兽师转换为休息状态，直到本回合结束为止，给予我方 1 只拥有[爬虫类型]/[龙人型]特征的数码宝贝《贯通》效果，并用该数码宝贝进行攻击？",
        ),
        TARGET_PICK: PromptRef (
            "Choose 1 of your Digimon with the [Reptile] or [Dragonkin] trait to gain ＜Piercing＞ for the turn and attack",
                "ターン終了まで≪貫通≫を得てアタックする、特徴に[爬虫類型]か[竜人型]を持つ自分のデジモンを1体選ぶ",
                "選擇我方 1 隻擁有[爬蟲類型]或[龍人型]特徵的數碼寶貝，在這個回合結束前，獲得《貫通》並進行攻擊",
                "选择我方 1 只拥有[爬虫类型]或[龙人型]特征的数码宝贝，直到本回合结束为止，获得《贯通》效果并进行攻击",
        ),
    }
    bt21_082("BT21-082") {
        DIGIVOLVE_GATE: PromptRef (
            "Digivolve 1 of your Digimon or Tamers into a Digimon card with the [Hybrid] or [Hero] trait in your hand (digivolution cost reduced by 1 for each of your red Tamers with different names)?",
                "自分のデジモンかテイマー1体を、手札の特徴に[ハイブリッド体]/[ヒーロー]を持つデジモンカードに進化させる（名称の異なる赤の自分のテイマー1体ごとに支払う進化コスト-1）？",
                "讓我方1隻數碼寶貝或馴獸師進化成手牌中擁有「混合體」/「英雄」特徵的數碼寶貝卡（我方每有1隻名稱不同的紅色馴獸師，耗費進化消耗值-1）？",
                "让我方1只数码宝贝或驯兽师进化成手牌中拥有“混合体”/“HERO”特征的数码宝贝卡牌（我方每有1张名称不同的红色驯兽师，需支付的进化费用-1）？",
        ),
        SOURCE_PICK: PromptRef (
            "Choose your Digimon or Tamer to digivolve",
                "進化させる自分のデジモンかテイマーを選ぶ",
                "選擇要進化的我方數碼寶貝或馴獸師",
                "选择要进化的我方数码宝贝或驯兽师",
        ),
        TARGET_PICK: PromptRef (
            "Choose the Digimon card with the [Hybrid] or [Hero] trait in your hand to digivolve into",
                "進化先の、手札の特徴に[ハイブリッド体]か[ヒーロー]を持つデジモンカードを選ぶ",
                "選擇要進化成的、手牌中擁有「混合體」或「英雄」特徵的數碼寶貝卡",
                "选择要进化成的、手牌中拥有“混合体”或“HERO”特征的数码宝贝卡牌",
        ),
        PLAY_TAMER_GATE: PromptRef (
            "Play 1 red Tamer card from your hand without paying the cost?",
                "手札の赤のテイマーを1枚、コストを支払わず登場させる？",
                "不需耗費消耗值登場手牌 1 張紅色馴獸師卡？",
                "不支付费用登场手牌 1 张红色驯兽师卡牌？",
        ),
    }
    bt21_083("BT21-083") {
        PLAYED_ATTACK_PICK: PromptRef (
            "Choose 1 of your played or digivolved Digimon with the [Xros Heart] or [Hero] trait to attack with",
                "アタックする、登場か進化した特徴に「クロスハート」か「ヒーロー」を持つ自分のデジモン1体を選ぶ",
                "選擇我方 1 隻登場或進化且擁有「Xros Heart」或「英雄」特徵的數碼寶貝進行攻擊",
                "选择我方 1 只登场或进化且拥有“Xros Heart”或“HERO”特征的数码宝贝进行攻击",
        ),
        PLACE_GATE: PromptRef (
            "Place 1 Digimon card with the [Xros Heart], [Blue Flare] or [Hero] trait from your hand under this Tamer to ＜Draw 1＞ and gain 1 memory?",
                "自分の手札から特徴に「クロスハート」か「ブルーフレア」か「ヒーロー」を持つデジモンカード1枚をこのテイマーの下に置き、≪1ドロー≫してメモリー+1する？",
                "將我方手牌中 1 張擁有「Xros Heart」或「Blue Flare」或「英雄」特徵的數碼寶貝卡放置在此馴獸師下面，《1抽》、記憶體+1？",
                "将我方手牌中 1 张拥有“Xros Heart”或“蓝色闪耀”或“HERO”特征的数码宝贝卡牌置于此驯兽师下方，并《抽1张卡》，且内存值+1？",
        ),
        PLACE_PICK: PromptRef (
            "Choose 1 Digimon card with the [Xros Heart], [Blue Flare] or [Hero] trait in your hand to place under this Tamer",
                "自分の手札から、このテイマーの下に置く特徴に「クロスハート」か「ブルーフレア」か「ヒーロー」を持つデジモンカード1枚を選ぶ",
                "選擇我方手牌中要放置在此馴獸師下面的 1 張擁有「Xros Heart」或「Blue Flare」或「英雄」特徵的數碼寶貝卡",
                "选择我方手牌中要置于此驯兽师下方的 1 张拥有“Xros Heart”或“蓝色闪耀”或“HERO”特征的数码宝贝卡牌",
        ),
        ATTACK_GATE: PromptRef (
            "Suspend this Tamer to have the played/digivolved Digimon attack?",
                "このテイマーをレストさせる（登場/進化したデジモンでアタックできる）？",
                "使此馴獸師休息，使登場/進化的數碼寶貝攻擊？",
                "将此驯兽师转换为休息状态，使登场/进化的数码宝贝攻击？",
        ),
    }
    bt21_084("BT21-084") {
        SUSPEND_GATE: PromptRef (
            "Suspend this Tamer to ＜Draw 1＞ (then you may app fuse)?",
                "このテイマーをレストさせることで、≪1ドロー≫する（その後アプ合体してもよい）？",
                "使此馴獸師休息以 《1抽》（之後可進行APP合體）？",
                "将此驯兽师转换为休息状态以 《抽1张卡》（之后可进行应用合体）？",
        ),
        FUSE_PICK: PromptRef (
            "Choose the App Fusion Digimon card in your hand to fuse into",
                "アプ合体先の、自分の手札のデジモンカードを選ぶ",
                "選擇要APP合體成的、我方手牌中的數碼寶貝卡",
                "选择要应用合体成的、我方手牌中的数码宝贝卡牌",
        ),
    }
    bt21_085("BT21-085") {
        MAIN_GATE: PromptRef (
            "Suspend this Tamer and trash the top stacked card of 1 of your Digimon with the [Armor Form] trait to ＜Draw 1＞ and gain 1 memory?",
                "このテイマーをレストさせ、特徴に[アーマー体]を持つ自分のデジモン1体に重ねられているカードを上から1枚破棄して、≪1ドロー≫しメモリー+1する？",
                "使此馴獸師休息，並從上面廢除 1 張疊放在我方 1 隻擁有「裝甲體」特徵的數碼寶貝的卡片，《1抽》、記憶體+1？",
                "将此驯兽师转换为休息状态，并丢弃重叠在我方 1 只拥有“装甲体”特征的数码宝贝最上方的 1 张卡牌，《抽1张卡》、内存值+1？",
        ),
        TRASH_PICK: PromptRef (
            "Choose 1 of your Digimon with the [Armor Form] trait: trash its top stacked card (then ＜Draw 1＞ + gain 1 memory)",
                "重ねられているカードを上から1枚破棄する特徴に[アーマー体]を持つ自分のデジモンを1体選ぶ（その後 ≪1ドロー≫＋メモリー+1）",
                "選擇我方 1 隻擁有「裝甲體」特徵的數碼寶貝：廢除疊放在其最上面的1張卡片（然後 《1抽》＋記憶體+1）",
                "选择我方 1 只「装甲体」数码宝贝：丢弃重叠在其最上方的1张卡牌（然后 《抽1张卡》＋内存值+1）",
        ),
    }
    bt21_086("BT21-086") {
        ON_PLAY_GATE: PromptRef (
            "Suspend 1 of your [Marcus Damon] Tamers?",
                "自分の「大門大」1体をレストさせる？",
                "使我方 1 隻「大門大」馴獸師休息？",
                "将我方 1 张「大门大」驯兽师转换为休息状态？",
        ),
        ON_PLAY_PICK: PromptRef (
            "Choose 1 of your [Marcus Damon] Tamers to suspend",
                "レストさせる自分の「大門大」1体を選ぶ",
                "選擇要使其休息的我方「大門大」馴獸師 1 隻",
                "选择要转换为休息状态的我方「大门大」驯兽师 1 张",
        ),
        BUFF_PICK: PromptRef (
            "Choose 1 of your Digimon to gain ＜Piercing＞ and +3000 DP for the turn",
                "このターンの間≪貫通≫を得てDP+3000する自分のデジモン1体を選ぶ",
                "選擇我方 1 隻數碼寶貝在這個回合獲得《貫通》、DP值+3000",
                "选择我方 1 只数码宝贝在本回合获得《贯通》效果，且 DP+3000",
        ),
        DEBUFF_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to get -3000 DP for the turn",
                "このターンDP-3000する相手のデジモン1体を選ぶ",
                "選擇對方 1 隻數碼寶貝在這個回合 DP值-3000",
                "选择对方 1 只数码宝贝在本回合 DP-3000",
        ),
    }
    bt21_087("BT21-087") {
        MODE_PROMPT: PromptRef (
            "Choose: play 1 revealed [Vemmon] without paying the cost, or add 1 revealed card with [Vemmon] in its text to your hand",
                "オープンしたカードから選ぶ：[ベムモン]1枚をコストを支払わず登場させるか、[ベムモン]の記述があるカード1枚を手札に加える",
                "從翻開的卡片中選擇：1 張「異眼獸」不需耗費消耗值即可登場，或將 1 張有記載「異眼獸」的卡片加入手牌",
                "从翻开的卡牌中选择：不支付费用登场 1 张「贝姆兽」，或将 1 张记述有「贝姆兽」的卡牌加入手牌",
        ),
        MODE_PLAY_VEMMON: PromptRef (
            "Play 1 revealed [Vemmon] without paying the cost",
                "オープンした[ベムモン]1枚をコストを支払わずに登場させる",
                "翻開的卡片中 1 張「異眼獸」不需耗費消耗值即可登場",
                "不支付费用登场翻开的卡牌中 1 张「贝姆兽」",
        ),
        MODE_ADD_VEMMON_TEXT: PromptRef (
            "Add 1 revealed card with [Vemmon] in its text to your hand",
                "オープンした[ベムモン]の記述があるカード1枚を手札に加える",
                "將翻開的卡片中 1 張有記載「異眼獸」的卡片加入手牌",
                "将翻开的卡牌中 1 张记述有「贝姆兽」的卡牌加入手牌",
        ),
        PLAY_PICK: PromptRef (
            "Choose 1 revealed [Vemmon] to play without paying the cost",
                "オープンしたカードから、コストを支払わず登場させる[ベムモン]を1枚選ぶ",
                "從翻開的卡片中，選擇要不需耗費消耗值登場的 1 張「異眼獸」",
                "从翻开的卡牌中，选择要不支付费用登场的 1 张「贝姆兽」",
        ),
        ADD_PICK: PromptRef (
            "Choose 1 card with [Vemmon] in its text to add to your hand",
                "手札に加える、[ベムモン]の記述があるカードを1枚選ぶ",
                "從翻開的卡片中，選擇 1 張有記載「異眼獸」的卡片加入手牌",
                "从翻开的卡牌中，选择 1 张记述有「贝姆兽」的卡牌加入手牌",
        ),
    }
    bt21_088("BT21-088") {
        PLACE_GATE: PromptRef (
            "Place 1 Digimon card with ＜Save＞ in its text or the [Hero] trait from your hand under this Tamer (then ＜Draw 1＞ + gain 1 memory)?",
                "≪セーブ≫の記述があるか特徴に[ヒーロー]を持つデジモンカードを手札から1枚このテイマーの下に置く？（その後 ≪1ドロー≫＋メモリー+1）",
                "從手牌將 1 張有記載《儲存》或擁有「英雄」特徵的數碼寶貝卡置於此馴獸師之下（然後 《1抽》＋記憶體+1）？",
                "从手牌将 1 张记述有《保存》或拥有“HERO”特征的数码宝贝卡牌置于此驯兽师之下（然后 《抽1张卡》＋内存值+1）？",
        ),
        PLACE_PICK: PromptRef (
            "Choose the Digimon card with ＜Save＞ in its text or the [Hero] trait in your hand to place under this Tamer",
                "このテイマーの下に置く、≪セーブ≫の記述があるか特徴に[ヒーロー]を持つ手札のデジモンカードを選ぶ",
                "選擇要置於此馴獸師之下的、手牌中有記載《儲存》或擁有「英雄」特徵的數碼寶貝卡",
                "选择要置于此驯兽师之下的、手牌中记述有《保存》或拥有“HERO”特征的数码宝贝卡牌",
        ),
        REDUCE_GATE: PromptRef (
            "Suspend this Tamer and place 1 card from under your Tamers as the digivolving Digimon's bottom digivolution card to reduce the digivolution cost by 1?",
                "このテイマーをレストさせ、自分のテイマーの下のカードを1枚進化するデジモンの進化元の下に置き、支払う進化コストを1減らす？",
                "使此馴獸師休息，並將我方馴獸師下面1張卡片置於進化中的數碼寶貝的進化元最下面，使耗費的進化消耗值減少1？",
                "将此驯兽师转换为休息状态，然后将我方驯兽师下方1张卡牌置于进化中的数码宝贝的进化源最下方，使需支付的进化费用减少1？",
        ),
        REDUCE_PICK: PromptRef (
            "Choose the card from under your Tamers to place as the digivolving Digimon's bottom digivolution card",
                "進化するデジモンの進化元の下に置く、自分のテイマーの下のカードを1枚選ぶ",
                "選擇要置於進化中數碼寶貝進化元最下面的、我方馴獸師下面的卡片",
                "选择要置于进化中数码宝贝进化源最下方的、我方驯兽师下方的卡牌",
        ),
    }
    bt21_089("BT21-089") {
        SUSPEND_GATE: PromptRef (
            "Suspend this Tamer to give 1 of your Digimon with [Guilmon], [Growlmon], [Gallantmon] or [Megidramon] in its name or the [Hero] trait ＜Blocker＞ and, if both players' trashes total 10 or more cards, +2000 DP until the end of your opponent's turn?",
                "このテイマーをレストさせて、名称に「ギルモン」か「グラウモン」か「デュークモン」か「メギドラモン」を含むか特徴に「ヒーロー」を持つ自分のデジモン1体に、相手のターン終了まで≪ブロッカー≫を与える（お互いのトラッシュが合計10枚以上ならDP+2000）？",
                "使此馴獸師休息，使我方 1 隻名稱包含「基爾獸」或「古拉獸」或「紅蓮騎士獸」或「滅世魔龍獸」或擁有「英雄」特徵的數碼寶貝，在對方回合結束前獲得《格擋》（若雙方廢卡區卡片合計 10 張以上，DP值+2000）？",
                "将此驯兽师转换为休息状态，使我方 1 只名称中包含“基尔兽”或“古拉兽”或“公爵兽”或“灭世龙兽”或拥有“HERO”特征的数码宝贝，直到对方的回合结束为止获得《阻挡者》效果（若双方废弃区合计有 10 张或更多卡牌，则 DP+2000）？",
        ),
        TARGET_PICK: PromptRef (
            "Choose 1 of your Digimon with [Guilmon], [Growlmon], [Gallantmon] or [Megidramon] in its name or the [Hero] trait to gain ＜Blocker＞ and, if both players' trashes total 10 or more cards, +2000 DP until the end of your opponent's turn",
                "相手のターン終了まで≪ブロッカー≫を得る、名称に「ギルモン」か「グラウモン」か「デュークモン」か「メギドラモン」を含むか特徴に「ヒーロー」を持つ自分のデジモン1体を選ぶ（お互いのトラッシュが合計10枚以上ならDP+2000）",
                "選擇我方 1 隻名稱包含「基爾獸」或「古拉獸」或「紅蓮騎士獸」或「滅世魔龍獸」或擁有「英雄」特徵的數碼寶貝，在對方回合結束前獲得《格擋》（若雙方廢卡區卡片合計 10 張以上，DP值+2000）",
                "选择我方 1 只名称中包含“基尔兽”或“古拉兽”或“公爵兽”或“灭世龙兽”或拥有“HERO”特征的数码宝贝，直到对方的回合结束为止获得《阻挡者》效果（若双方废弃区合计有 10 张或更多卡牌，则 DP+2000）",
        ),
    }
    bt21_090("BT21-090") {
        ADD_PICK: PromptRef (
            "Choose 1 card with [Gammamon] in its text to add to your hand",
                "手札に加える、[ガンマモン]の記述があるカードを1枚選ぶ",
                "從翻開的卡片中選擇 1 張有記載「伽馬獸」的卡片加入手牌",
                "从翻开的卡牌中选择 1 张记述有「伽马兽」的卡牌加入手牌",
        ),
        DELAY_GATE: PromptRef (
            "Trash this card to let 1 of your Digimon digivolve into a Digimon card with [Gammamon] in its text in your hand without paying the cost?",
                "このカードを破棄し、自分のデジモン1体を手札の[ガンマモン]の記述があるデジモンカードにコストを支払わず進化させる？",
                "廢除這張卡片，使我方 1 隻數碼寶貝不需耗費消耗值進化成手牌中有記載「伽馬獸」的數碼寶貝卡？",
                "丢弃此卡牌，不支付费用将我方 1 只数码宝贝进化成手牌中记述有「伽马兽」的数码宝贝卡牌？",
        ),
        SOURCE_PICK: PromptRef (
            "Choose 1 of your Digimon to digivolve",
                "進化させる自分のデジモンを1体選ぶ",
                "選擇要進化的我方數碼寶貝 1 隻",
                "选择要进化的我方数码宝贝 1 只",
        ),
        TARGET_PICK: PromptRef (
            "Choose 1 Digimon card with [Gammamon] in its text in your hand to digivolve into without paying the cost",
                "進化先となる、手札の[ガンマモン]の記述があるデジモンカードを1枚選ぶ（コストを支払わずに進化）",
                "選擇要不需耗費消耗值進化成的、手牌中 1 張有記載「伽馬獸」的數碼寶貝卡",
                "选择要不支付费用进化成的、手牌中 1 张记述有「伽马兽」的数码宝贝卡牌",
        ),
        SEC_GATE: PromptRef (
            "Play 1 card with [Gammamon] in its text (play cost 4 or less) from your hand or trash without paying the cost?",
                "自分の手札かトラッシュから[ガンマモン]の記述がある登場コスト4以下のカードを1枚コストを支払わず登場させる？",
                "從我方手牌或廢卡區中，1 張有記載「伽馬獸」登場消耗值4以下的卡片不需耗費消耗值即可登場？",
                "从我方的手牌或废弃区中，不支付费用登场 1 张记述有「伽马兽」且登场费用不高于4的卡牌？",
        ),
    }
    bt21_091("BT21-091") {
        MAIN_GATE: PromptRef (
            "Trash 1 card with the [Hybrid] trait from your hand to ＜Draw 2＞ and place this card in the battle area?",
                "自分の手札から特徴に[ハイブリッド体]を持つカードを1枚破棄して、≪2ドロー≫し、このカードをバトルエリアに置く？",
                "從我方手牌廢除 1 張擁有「混合體」特徵的卡片，《2抽》，並將這張卡片放置在戰鬥區？",
                "从我方手牌丢弃 1 张拥有“混合体”特征的卡牌，《抽2张卡》，并将此卡牌置于战斗区？",
        ),
        TRASH_PICK: PromptRef (
            "Choose 1 card with the [Hybrid] trait in your hand to trash (then ＜Draw 2＞)",
                "破棄する手札の特徴に[ハイブリッド体]を持つカードを1枚選ぶ（その後 ≪2ドロー≫）",
                "選擇要廢除的手牌中擁有「混合體」特徵的卡片1張（然後 《2抽》）",
                "选择要丢弃的手牌中拥有“混合体”特征的卡牌1张（然后 《抽2张卡》）",
        ),
        DELAY_GATE: PromptRef (
            "Trash this card to spirit-evolve 1 of your Tamers into a Digimon card with the [Hybrid] trait in your hand without paying the cost?",
                "このカードを破棄し、自分のテイマー1体を手札の特徴に[ハイブリッド体]を持つデジモンカードにコストを支払わず進化させる？",
                "廢除此卡片，使我方馴獸師 1 隻不需耗費消耗值進化成手牌中擁有「混合體」特徵的數碼寶貝卡？",
                "丢弃此卡牌，使我方驯兽师1张不支付费用进化成手牌中拥有“混合体”特征的数码宝贝卡牌？",
        ),
        TAMER_PICK: PromptRef (
            "Choose 1 of your Tamers to spirit-evolve into a Digimon card with the [Hybrid] trait in your hand",
                "手札の特徴に[ハイブリッド体]を持つデジモンカードに進化させる自分のテイマーを1体選ぶ",
                "選擇要進化成手牌中擁有「混合體」特徵的數碼寶貝卡的我方馴獸師 1 隻",
                "选择要进化成手牌中拥有“混合体”特征的数码宝贝卡牌的我方驯兽师1张",
        ),
        HYBRID_PICK: PromptRef (
            "Choose the Digimon card with the [Hybrid] trait in your hand to spirit-evolve into (without paying the cost)",
                "進化先となる、手札の特徴に[ハイブリッド体]を持つデジモンカードを選ぶ（コストを支払わない）",
                "選擇要進化成的、手牌中擁有「混合體」特徵的數碼寶貝卡（不需耗費消耗值）",
                "选择要进化成的、手牌中拥有“混合体”特征的数码宝贝卡牌（不支付费用）",
        ),
        SEC_GATE: PromptRef (
            "Play 1 Tamer with inherited effects from your hand or trash without paying the cost?",
                "手札かトラッシュから、進化元効果を持つテイマーをコストを支払わず1枚登場させる？",
                "從手牌或廢卡區不需耗費消耗值登場 1 張持有進化元效果的馴獸師？",
                "从手牌或废弃区不支付费用登场 1 张拥有进化源效果的驯兽师？",
        ),
    }
    bt21_092("BT21-092") {
        FROM_PICK: PromptRef (
            "Choose 1 of your Digimon with the [Xros Heart] trait to place all Digimon cards in its digivolution cards under 1 of your Tamers",
                "進化元のデジモンカード全てを自分のテイマー1体の下に置く、特徴に「クロスハート」を持つ自分のデジモン1体を選ぶ",
                "選擇我方 1 隻擁有「Xros Heart」特徵的數碼寶貝，將其進化元數碼寶貝卡全數放置在我方 1 隻馴獸師下面",
                "选择我方 1 只拥有“Xros Heart”特征的数码宝贝，将其进化源中的所有数码宝贝卡牌置于我方 1 张驯兽师的下方",
        ),
        TAMER_PICK: PromptRef (
            "Choose 1 of your Tamers to place those Digimon cards under",
                "そのデジモンカードを下に置く、自分のテイマー1体を選ぶ",
                "選擇我方 1 隻馴獸師，將那些數碼寶貝卡放置在其下面",
                "选择我方 1 张驯兽师，将那些数码宝贝卡牌置于其下方",
        ),
        PLAY_PICK: PromptRef (
            "Choose 1 Digimon card with the [Xros Heart] trait from your hand to play (play cost reduced by 1 for each card this effect placed)",
                "登場させる、特徴に「クロスハート」を持つ自分の手札のデジモンカード1枚を選ぶ（この効果で置いたカード1枚ごとに、支払う登場コスト-1）",
                "選擇我方手牌中 1 張擁有「Xros Heart」特徵的數碼寶貝卡登場（每有 1 張以此效果放置的卡片，耗費登場消耗值-1）",
                "选择我方手牌中 1 张拥有“Xros Heart”特征的数码宝贝卡牌登场（通过此效果每放置 1 张卡牌，需支付的登场费用-1）",
        ),
        SEC_GATE: PromptRef (
            "Play 1 card with the [Xros Heart] trait and a play cost of 5 or less from your hand or trash without paying the cost?",
                "自分の手札かトラッシュから、特徴に「クロスハート」を持つ登場コスト5以下のカード1枚をコストを支払わずに登場させる？",
                "從我方手牌或廢卡區中，不需耗費消耗值登場 1 張擁有「Xros Heart」特徵且登場消耗值 5 以下的卡片？",
                "从我方手牌或废弃区中，不支付费用登场 1 张拥有“Xros Heart”特征且登场费用不高于 5 的卡牌？",
        ),
    }
    bt21_093("BT21-093") {
        DELETE_HIGHEST_DP: PromptRef (
            "Delete 1 of your opponent's Digimon with the highest DP",
                "相手のデジモンの中でDPが最も高いデジモンを1体消滅させる",
                "消滅對方DP值最高的數碼寶貝 1 隻",
                "消灭对方 DP 最高的数码宝贝 1 只",
        ),
        DELAY_GATE: PromptRef (
            "Trash this card to let 1 of your Digimon with the [Reptile] or [Dragonkin] trait digivolve into a Digimon card with the [Reptile] or [Dragonkin] trait in your hand without paying the cost?",
                "このカードを破棄し、特徴に[爬虫類型]/[竜人型]を持つ自分のデジモン1体を、手札の特徴に[爬虫類型]/[竜人型]を持つデジモンカードにコストを支払わず進化させる？",
                "廢除這張卡片，使我方 1 隻擁有「爬蟲類型」/「龍人型」特徵的數碼寶貝不需耗費消耗值進化成手牌中擁有「爬蟲類型」/「龍人型」特徵的數碼寶貝卡？",
                "丢弃此卡牌，不支付费用将我方 1 只拥有「爬虫类型」/「龙人型」特征的数码宝贝进化成手牌中拥有「爬虫类型」/「龙人型」特征的数码宝贝卡牌？",
        ),
        SOURCE_PICK: PromptRef (
            "Choose 1 of your Digimon with the [Reptile] or [Dragonkin] trait to digivolve",
                "進化させる特徴に[爬虫類型]/[竜人型]を持つ自分のデジモンを1体選ぶ",
                "選擇要進化的我方 1 隻擁有「爬蟲類型」/「龍人型」特徵的數碼寶貝",
                "选择要进化的我方 1 只拥有「爬虫类型」/「龙人型」特征的数码宝贝",
        ),
        TARGET_PICK: PromptRef (
            "Choose 1 Digimon card with the [Reptile] or [Dragonkin] trait in your hand to digivolve into without paying the cost",
                "進化先となる、手札の特徴に[爬虫類型]/[竜人型]を持つデジモンカードを1枚選ぶ（コストを支払わずに進化）",
                "選擇要不需耗費消耗值進化成的、手牌中 1 張擁有「爬蟲類型」/「龍人型」特徵的數碼寶貝卡",
                "选择要不支付费用进化成的、手牌中 1 张拥有「爬虫类型」/「龙人型」特征的数码宝贝卡牌",
        ),
    }
    bt21_094("BT21-094") {
        GROUP_DAVIS_NAMED: HeadingRef (
            "card with [Davis Motomiya] in its name",
                "名称に「本宮大輔」を含むカード",
                "名稱包含「本宮大輔」的卡片",
                "名称中包含“本宫大辅”的卡牌",
        ),
        GROUP_FREE_ATTRIBUTE: HeadingRef (
            "card with the [Free] trait",
                "特徴に「フリー」を持つカード",
                "擁有「自由種」特徵的卡片",
                "拥有“自由”特征的卡牌",
        ),
        DELAY_GATE: PromptRef (
            "Trash [Armor Digivolution] to digivolve 1 of your Digimon into a Digimon card with the [Armor Form] trait in your hand without paying the cost?",
                "「アーマー進化」を破棄して、自分のデジモン1体を手札の特徴に[アーマー体]を持つデジモンカードにコストを支払わず進化させる？",
                "廢除「裝甲進化」，使我方1隻數碼寶貝不需耗費消耗值進化成手牌中擁有「裝甲體」特徵的數碼寶貝卡？",
                "丢弃“装甲进化”，使我方1只数码宝贝不支付费用进化成手牌中拥有“装甲体”特征的数码宝贝卡牌？",
        ),
        DELAY_SOURCE: PromptRef (
            "Choose 1 of your Digimon to digivolve",
                "進化させる自分のデジモンを1体選ぶ",
                "選擇要進化的我方數碼寶貝 1 隻",
                "选择要进化的我方数码宝贝 1 只",
        ),
        DELAY_TARGET: PromptRef (
            "Choose the Digimon card with the [Armor Form] trait in your hand to digivolve into",
                "進化先となる、手札の特徴に[アーマー体]を持つデジモンカードを選ぶ",
                "選擇要進化成的、手牌中擁有「裝甲體」特徵的數碼寶貝卡",
                "选择要进化成的、手牌中拥有“装甲体”特征的数码宝贝卡牌",
        ),
        REVEAL_DAVIS: PromptRef (
            "Choose 1 revealed card with [Davis Motomiya] in its name to add to the hand",
                "オープンしたカードから、名称に[本宮大輔]を含むカードを1枚手札に加える",
                "從翻開的卡片中選擇 1 張名稱包含「本宮大輔」的卡片加入手牌",
                "从翻开的卡牌中选择1张名称中包含“本宫大辅”的卡牌加入手牌",
        ),
        REVEAL_FREE: PromptRef (
            "Choose 1 revealed card with the [Free] trait to add to the hand",
                "オープンしたカードから、特徴に[フリー]を持つカードを1枚手札に加える",
                "從翻開的卡片中選擇 1 張擁有「自由種」特徵的卡片加入手牌",
                "从翻开的卡牌中选择1张拥有“自由”特征的卡牌加入手牌",
        ),
    }
    bt21_095("BT21-095") {
        SEC_GATE: PromptRef (
            "Play 1 level 5 or lower Digimon card with the [WG] trait from your hand without paying the cost?",
                "自分の手札から、特徴に「WG」を持つLv.5以下のデジモンカード1枚をコストを支払わずに登場させる？",
                "從我方手牌中，不需耗費消耗值登場 1 張擁有「WG」特徵 Lv.5 以下的數碼寶貝卡？",
                "从我方手牌中，不支付费用登场 1 张拥有“WG”特征且等级不高于Lv.5的数码宝贝卡牌？",
        ),
    }
    bt21_096("BT21-096") {
        MAIN_PICK: PromptRef (
            "Choose 1 of your [Marcus Damon]s to also treat as a 12000 DP Digimon that can't digivolve and gains ＜Rush＞ for the turn",
                "ターン終了まで、デジモン・DP12000としても扱い、進化できず、≪速攻≫を得る自分の[大門大]を1体選ぶ",
                "選擇我方 1 隻「大門大」，在這個回合結束前，也可視為DP值12000的數碼寶貝，無法進化，並獲得《速攻》",
                "选择我方场上的 1 张「大门大」，直到本回合结束为止，也视为DP12000的数码宝贝，且无法进化，并获得《速攻》效果",
        ),
    }
    bt21_097("BT21-097") {
        DELAY_GATE: PromptRef (
            "Trash [App Link] to link 1 card from your hand with 1 of your Digimon without paying the cost?",
                "「アプリンク」を破棄して、手札のカード1枚を自分のデジモン1体にコストを支払わずリンクする？",
                "廢除「APP連線」，將我方手牌1張卡片不需耗費消耗值與我方1隻數碼寶貝連線？",
                "丢弃“应用链接”，将我方手牌1张卡牌不支付费用与我方1只数码宝贝链接？",
        ),
        DELAY_CARD: PromptRef (
            "Choose the card in your hand to link",
                "リンクする手札のカードを選ぶ",
                "選擇要連線的手牌卡片",
                "选择要链接的手牌卡牌",
        ),
        DELAY_HOST: PromptRef (
            "Choose 1 of your Digimon to link the card with",
                "リンクする自分のデジモンを1体選ぶ",
                "選擇要連線的我方數碼寶貝 1 隻",
                "选择要链接的我方数码宝贝 1 只",
        ),
    }
    bt21_098("BT21-098") {
        DELAY_GATE: PromptRef (
            "Trash [Ragnarok Cannon] to delete 1 of your opponent's Digimon with the lowest play cost, and if this effect doesn't delete, trash their top security cards until 1 remains?",
                "「ラグナロク・キャノン」を破棄して、最も登場コストの低い相手のデジモン1体を消滅させ、この効果で消滅しなかったなら、相手のセキュリティが1枚になるように上から破棄する？",
                "廢除「末日浩劫炮」，消滅對方 1 隻登場消耗值最低的數碼寶貝，若以此效果沒有消滅，從對方安全區最上面廢除卡片至剩 1 張？",
                "丢弃“诸神黄昏炮”，消灭对方 1 只登场费用最低的数码宝贝，若通过此效果没有消灭，丢弃对方安防区最上方的卡牌直到剩 1 张？",
        ),
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's lowest-play-cost Digimon to delete",
                "消滅させる、登場コストが最も低い相手のデジモン1体を選ぶ",
                "選擇要消滅的對方 1 隻登場消耗值最低的數碼寶貝",
                "选择要消灭的对方 1 只登场费用最低的数码宝贝",
        ),
        SEC_GATE: PromptRef (
            "Play 1 card with [Vemmon] in its text and a play cost of 6 or less from your hand or trash without paying the cost?",
                "自分の手札かトラッシュから、「ベムモン」の記述がある登場コスト6以下のカード1枚をコストを支払わずに登場させる？",
                "從我方手牌或廢卡區中，不需耗費消耗值登場 1 張有記載「異眼獸」且登場消耗值 6 以下的卡片？",
                "从我方手牌或废弃区中，不支付费用登场 1 张记述有“贝姆兽”且登场费用不高于 6 的卡牌？",
        ),
    }
    bt21_099("BT21-099") {
        PLACE_CARD: PromptRef (
            "Choose 1 Digimon card with ＜Save＞ in its text from your hand or trash to place under one of your Tamers",
                "自分の手札/トラッシュから、自分のテイマーの下に置く≪セーブ≫の記述があるデジモンカードを1枚選ぶ",
                "從我方手牌/廢卡區中，選擇要放置在我方馴獸師下面的 1 張有記載《儲存》的數碼寶貝卡",
                "从我方的手牌/废弃区中，选择要置于我方驯兽师下方的 1 张记述有《保存》的数码宝贝卡牌",
        ),
        PLACE_TAMER: PromptRef (
            "Choose 1 of your Tamers to place the card under",
                "カードを下に置く自分のテイマーを1体選ぶ",
                "選擇要在其下面放置卡片的我方馴獸師",
                "选择要在其下方放置卡牌的我方驯兽师",
        ),
        DIGIVOLVE_TARGET: PromptRef (
            "Choose the Digimon card with ＜Save＞ in its text in your trash to digivolve into",
                "進化先となる、自分のトラッシュの≪セーブ≫の記述があるデジモンカードを1枚選ぶ",
                "從我方廢卡區中，選擇要進化成的 1 張有記載《儲存》的數碼寶貝卡",
                "从我方的废弃区中，选择要进化成的 1 张记述有《保存》的数码宝贝卡牌",
        ),
        DIGIVOLVE_SOURCE: PromptRef (
            "Choose 1 of your Digimon to digivolve",
                "進化させる自分のデジモンを1体選ぶ",
                "選擇要進化的你的數碼寶貝 1 隻",
                "选择要进化的你的数码宝贝 1 只",
        ),
        SEC_GATE: PromptRef (
            "Play 1 card with ＜Save＞ in its text and a play cost of 5 or less from your hand or trash without paying the cost?",
                "自分の手札かトラッシュから、≪セーブ≫の記述がある登場コスト5以下のカード1枚をコストを支払わず登場させる？",
                "從我方手牌或廢卡區中，1 張有記載《儲存》登場消耗值5以下的卡片不需耗費消耗值即可登場？",
                "从我方的手牌或废弃区中，不支付费用登场 1 张记述有《保存》且登场费用不高于5的卡牌？",
        ),
    }
    bt21_100("BT21-100") {
        DELAY_GATE: PromptRef (
            "Trash [The Digimon I Designed] to digivolve 1 of your Digimon with [Guilmon] or [Growlmon] in its name into a Digimon card with [Growlmon], [Gallantmon] or [Megidramon] in its name in your trash without paying the cost?",
                "「僕の考えたデジモン」を破棄して、名称に[ギルモン]か[グラウモン]を含む自分のデジモンを、トラッシュの名称に[グラウモン]/[デュークモン]/[メギドラモン]を含むデジモンカードにコストを支払わず進化させる？",
                "廢除「我想像的數碼寶貝」，使名稱包含「基爾獸」或「古拉獸」的我方數碼寶貝，不需耗費消耗值進化成廢卡區中名稱包含「古拉獸」/「紅蓮騎士獸」/「滅世魔龍獸」的數碼寶貝卡？",
                "丢弃“我设计的数码宝贝”，使名称中包含“基尔兽”或“古拉兽”的我方数码宝贝，不支付费用进化成废弃区中名称中包含“古拉兽”/“公爵兽”/“灭世龙兽”的数码宝贝卡牌？",
        ),
        DELAY_TARGET: PromptRef (
            "Choose the Digimon card with [Growlmon], [Gallantmon] or [Megidramon] in its name in your trash to digivolve into",
                "進化先となる、トラッシュの名称に[グラウモン]/[デュークモン]/[メギドラモン]を含むデジモンカードを選ぶ",
                "選擇要進化成的、廢卡區中名稱包含「古拉獸」/「紅蓮騎士獸」/「滅世魔龍獸」的數碼寶貝卡",
                "选择要进化成的、废弃区中名称中包含“古拉兽”/“公爵兽”/“灭世龙兽”的数码宝贝卡牌",
        ),
        DELAY_SOURCE: PromptRef (
            "Choose 1 of your Digimon with [Guilmon] or [Growlmon] in its name to digivolve",
                "進化させる、名称に[ギルモン]か[グラウモン]を含む自分のデジモンを1体選ぶ",
                "選擇要進化的、名稱包含「基爾獸」或「古拉獸」的我方數碼寶貝 1 隻",
                "选择要进化的、名称中包含“基尔兽”或“古拉兽”的我方数码宝贝 1 只",
        ),
    }
    bt21_101("BT21-101") {
        LINK_GATE: PromptRef (
            "Link 1 Digimon card with the [Appmon] trait from your hand or this Digimon's digivolution cards to 1 of your Digimon without paying the cost?",
                "自分の手札かこのデジモンの進化元から、特徴に「アプモン」を持つデジモンカード1枚を自分のデジモン1体にコストを支払わずにリンクする？",
                "從我方手牌中或此數碼寶貝的進化元中，不需耗費消耗值將 1 張擁有「APP獸」特徵的數碼寶貝卡與我方 1 隻數碼寶貝連線？",
                "从我方手牌中或此数码宝贝的进化源中，不支付费用将 1 张拥有“应用兽”特征的数码宝贝卡牌与我方 1 只数码宝贝链接？",
        ),
        LINK_CARD: PromptRef (
            "Choose 1 Digimon card with the [Appmon] trait to link from your hand or this Digimon's digivolution cards",
                "自分の手札かこのデジモンの進化元から、リンクする特徴に「アプモン」を持つデジモンカード1枚を選ぶ",
                "從我方手牌中或此數碼寶貝的進化元中，選擇要連線的 1 張擁有「APP獸」特徵的數碼寶貝卡",
                "从我方手牌中或此数码宝贝的进化源中，选择要链接的 1 张拥有“应用兽”特征的数码宝贝卡牌",
        ),
        LINK_HOST: PromptRef (
            "Choose 1 of your Digimon to link the Digimon card with the [Appmon] trait to",
                "特徴に「アプモン」を持つデジモンカードをリンクする自分のデジモン1体を選ぶ",
                "選擇我方 1 隻數碼寶貝，與該張擁有「APP獸」特徵的數碼寶貝卡連線",
                "选择我方 1 只数码宝贝，与该张拥有“应用兽”特征的数码宝贝卡牌链接",
        ),
        N7_GATE: PromptRef (
            "Unsuspend this Digimon to trash your opponent's top security card?",
                "このデジモンをアクティブにすることで、相手のセキュリティを上から1枚破棄する？",
                "將此數碼寶貝置為活動狀態，並從對方安全區最上面廢除 1 張卡片？",
                "将此数码宝贝转换为活跃状态，并丢弃对方安防区最上方的 1 张卡牌？",
        ),
    }
    bt21_102("BT21-102") {
        ATTACK_GATE: PromptRef (
            "Suspend [Tai Kamiya] to ＜Draw 1＞?",
                "[八神太一]をレストさせることで、≪1ドロー≫する？",
                "使此「八神太一」休息以《1抽》？",
                "将此「八神太一」转换为休息状态以《抽1张卡》？",
        ),
        PLAY_PICK: PromptRef (
            "Choose 1 card with the [ADVENTURE] or [Hero] trait in your hand to play without paying the cost (play cost maximum 2, plus 1 per color of your Tamers). Then, return this Tamer to the bottom of the deck.",
                "自分の手札から、コストを支払わず登場させる特徴に[アドベンチャー]/[ヒーロー]を持つカードを1枚選ぶ（登場コスト上限2。自分のテイマーの色1色ごとに上限+1）。その後、このテイマーをデッキの下に戻す。",
                "從我方手牌中，選擇要不需耗費消耗值登場的 1 張擁有「大冒險」/「英雄」特徵的卡片（登場消耗值上限2；我方馴獸師每有1種顏色，上限+1）。之後，將此馴獸師放回卡組下面。",
                "从我方的手牌中，选择要不支付费用登场的 1 张拥有「大冒险」/「HERO」特征的卡牌（登场费用上限2；我方驯兽师每有1种颜色，上限+1）。此后，将此驯兽师放回到卡组最下方。",
        ),
    }
    bt22_003("BT22-003") {
        DP_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to give -2000 DP for the turn",
                "ターン終了までDPを-2000する相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝，在這個回合結束前，DP值-2000",
                "选择 1 只对方数码宝贝，直到本回合结束为止，DP-2000",
        ),
    }
    bt22_004("BT22-004") {
        DIGIVOLVE_GATE: PromptRef (
            "Digivolve this Digimon into a Digimon card with the [CS] trait in your hand for the cost reduced by 1?",
                "このデジモンを手札の特徴に[CS]を持つデジモンカードに支払う進化コスト-1で進化させる？",
                "將此數碼寶貝進化為手牌中擁有「CS」特徵的數碼寶貝卡（耗費進化消耗值-1）？",
                "将此数码宝贝进化为手牌中拥有“CS”特征的数码宝贝卡牌（需支付的进化费用-1）？",
        ),
        DIGIVOLVE_PICK: PromptRef (
            "Choose the Digimon card with the [CS] trait in your hand to digivolve into (cost -1)",
                "進化先の手札の特徴に[CS]を持つデジモンカードを1枚選ぶ（支払う進化コスト-1）",
                "選擇要進化成的手牌中擁有「CS」特徵的數碼寶貝卡（耗費進化消耗值-1）",
                "选择要进化成的手牌中拥有“CS”特征的数码宝贝卡牌（需支付的进化费用-1）",
        ),
    }
    bt22_007("BT22-007") {
        PLAY_MOTHER_PICK: PromptRef (
            "Choose the [Mother Eater] digivolution card to play",
                "登場させる進化元の「マザー・イーター」を選ぶ",
                "選擇要登場的進化元「母體・侵蝕者」",
                "选择要登场的进化源“侵食者母体”",
        ),
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to delete",
                "消滅させる相手のデジモンを1体選ぶ",
                "選擇要消滅的 1 隻對方數碼寶貝",
                "选择要消灭的 1 只对方数码宝贝",
        ),
        INSPECT_EGG: PromptRef (
            "Look at the top card of your Digi-Egg deck",
                "自分のデジタマデッキの上から1枚を確認する",
                "確認我方數碼蛋卡組最上面的1張卡片",
                "确认我方数码蛋卡组最上方的1张卡牌",
        ),
        PLACE_EGG_GATE: PromptRef (
            "Place the [Mother Eater] on top of your Digi-Egg deck as this Digimon's top digivolution card?",
                "デジタマデッキの上の[マザー・イーター]をこのデジモンの進化元の一番上に置く？",
                "將我方數碼蛋卡組最上面的「母體・侵蝕者」置於此數碼寶貝的進化元上面？",
                "把数码蛋卡组最上方的“侵食者母体” 置为此数码宝贝的进化源最上方？",
        ),
        RESCUE_GATE: PromptRef (
            "Place your Digimon with the [Eater] trait that would leave as this Digimon's bottom digivolution cards?",
                "特徴に[イーター]を持つ離れる自分のデジモンをこのデジモンの進化元の一番下に置く？",
                "將我方即將離場的擁有「侵蝕者」特徵的數碼寶貝置為此數碼寶貝的進化元最下面？",
                "将我方将要离场的拥有“侵食者”特征的数码宝贝置为此数码宝贝的进化源最下方？",
        ),
    }
    bt22_008("BT22-008") {
        RETURN_GATE: PromptRef (
            "Return 1 Digimon card with [Greymon], [Garurumon] or [Omnimon] in its name from your trash to your hand?",
                "自分のトラッシュから、名称に「グレイモン」/「ガルルモン」/「オメガモン」を含むデジモンカード1枚を手札に戻す？",
                "從我方廢卡區中，將 1 張名稱包含「暴龍獸」/「加魯魯獸」/「奧米加獸」的數碼寶貝卡放回手牌？",
                "从我方废弃区中，将 1 张名称中包含“暴龙兽”/“加鲁鲁兽”/“奥米加兽”的数码宝贝卡牌放回到手牌中？",
        ),
        RETURN_PICK: PromptRef (
            "Choose 1 Digimon card with [Greymon], [Garurumon] or [Omnimon] in its name from your trash to return to your hand",
                "自分のトラッシュから、手札に戻す名称に「グレイモン」/「ガルルモン」/「オメガモン」を含むデジモンカード1枚を選ぶ",
                "從我方廢卡區中，選擇要放回手牌的 1 張名稱包含「暴龍獸」/「加魯魯獸」/「奧米加獸」的數碼寶貝卡",
                "从我方废弃区中，选择要放回到手牌中的 1 张名称中包含“暴龙兽”/“加鲁鲁兽”/“奥米加兽”的数码宝贝卡牌",
        ),
    }
    bt22_009("BT22-009") {
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with 4000 DP or less to delete",
                "DP4000以下の相手のデジモンを1体消滅させる",
                "選擇要消滅的、DP值4000以下的對方數碼寶貝 1 隻",
                "选择要消灭的、DP不高于4000的对方数码宝贝 1 只",
        ),
    }
    bt22_010("BT22-010") {
        MAIN_GATE: PromptRef (
            "Pay 2 cost so this Digimon gains ＜Raid＞ and ＜Piercing＞ for the turn and may attack?",
                "2コスト支払って、ターン終了まで、このデジモンは≪突進≫と≪貫通≫を得て、アタックできる？",
                "耗費消耗值 2，在回合結束前，此數碼寶貝獲得《突進》和《貫通》，並可以進行攻擊？",
                "支付 2 费用，直到回合结束为止，此数码宝贝获得《突进》和《贯通》效果，并可以进行攻击？",
        ),
    }
    bt22_011("BT22-011") {
        MAIN_GATE: PromptRef (
            "Pay 3 cost to allow playing 1 play cost 5 or lower Digimon card with the [Flame] or [CS] trait from your trash without paying the cost, then allow this Digimon to attack?",
                "3コスト支払うことで、自分のトラッシュから特徴に「火炎型」/「CS」を持つ登場コスト5以下のデジモンカード1枚をコストを支払わずに登場でき、その後、このデジモンでアタックできる？",
                "耗費消耗值 3，並可以從我方廢卡區中，不需耗費消耗值登場 1 張擁有「火焰型」/「CS」特徵且登場消耗值 5 以下的數碼寶貝卡，之後可以使用此數碼寶貝進行攻擊？",
                "支付 3 费用，并可以从我方废弃区中，不支付费用登场 1 张拥有“火炎型”/“CS”特征且登场费用不高于 5 的数码宝贝卡牌，此后可以用此数码宝贝进行攻击？",
        ),
        PLAY_PICK: PromptRef (
            "Choose 1 play cost 5 or lower Digimon card with the [Flame] or [CS] trait from your trash to play without paying the cost",
                "自分のトラッシュから、コストを支払わずに登場させる特徴に「火炎型」/「CS」を持つ登場コスト5以下のデジモンカード1枚を選ぶ",
                "從我方廢卡區中，選擇要不需耗費消耗值登場的 1 張擁有「火焰型」/「CS」特徵且登場消耗值 5 以下的數碼寶貝卡",
                "从我方废弃区中，选择要不支付费用登场的 1 张拥有“火炎型”/“CS”特征且登场费用不高于 5 的数码宝贝卡牌",
        ),
    }
    bt22_012("BT22-012") {
        PLAY_GATE: PromptRef (
            "Play 1 red or black Tamer card with a play cost of 4 or less, or 1 Tamer card with the [CS] trait, from your hand without paying the cost?",
                "自分の手札から、赤か黒で登場コスト4以下のテイマーカードか特徴に[CS]を持つテイマーカードを1枚、コストを支払わず登場させる？",
                "從我方手牌中，1 張紅色或黑色且登場消耗值4以下的馴獸師卡，或擁有「CS」特徵的馴獸師卡，不需耗費消耗值即可登場？",
                "从我方的手牌中，不支付费用登场 1 张登场费用不高于4的红色或黑色驯兽师卡牌，或拥有「CS」特征的驯兽师卡牌？",
        ),
        PLAY_PICK: PromptRef (
            "Choose 1 red or black Tamer card with a play cost of 4 or less, or 1 Tamer card with the [CS] trait, in your hand to play without paying the cost",
                "自分の手札から、コストを支払わず登場させる、赤か黒で登場コスト4以下のテイマーカードか特徴に[CS]を持つテイマーカードを1枚選ぶ",
                "從我方手牌中，選擇要不需耗費消耗值登場的 1 張紅色或黑色且登場消耗值4以下的馴獸師卡，或擁有「CS」特徵的馴獸師卡",
                "从我方的手牌中，选择要不支付费用登场的 1 张登场费用不高于4的红色或黑色驯兽师卡牌，或拥有「CS」特征的驯兽师卡牌",
        ),
    }
    bt22_013("BT22-013") {
        AGUMON_PICK: PromptRef (
            "Choose 1 of your [Agumon] to digivolve into this [WarGreymon] for a digivolution cost of 6, ignoring digivolution requirements",
                "進化条件を無視して進化コスト6でこのウォーグレイモンに進化させる、自分の[アグモン]を1体選ぶ",
                "選擇要無視進化條件、耗費進化消耗值6進化成此「戰鬥暴龍獸」的我方「亞古獸」",
                "选择要无视进化条件、支付进化费用6进化成此“战斗暴龙兽”的我方“亚古兽”",
        ),
        MODE_PROMPT: PromptRef (
            "Activate 1 of the effects below",
                "以下の効果を1つ発揮する",
                "發動下列效果之一",
                "发动下列效果之一",
        ),
        MODE_GABUMON_EVOLVE: PromptRef (
            "1 of your [Gabumon] may digivolve into [MetalGarurumon] in your hand, ignoring digivolution requirements and without paying the cost",
                "自分の[ガブモン]1体を手札の[メタルガルルモン]に進化条件を無視してコストを支払わずに進化できる",
                "我方1隻「加布獸」可無視進化條件、不需耗費消耗值進化成手牌中的「鋼鐵加魯魯獸」",
                "我方1只“加布兽”可以无视进化条件、不支付费用进化成手牌中的“钢铁加鲁鲁兽”",
        ),
        MODE_DELETE_LOWEST: PromptRef (
            "Delete 1 of your opponent's Digimon with the lowest DP",
                "最もDPの低い相手のデジモン1体を消滅させる",
                "消滅對方1隻DP值最低的數碼寶貝",
                "消灭对方1只DP最低的数码宝贝",
        ),
        GABUMON_PICK: PromptRef (
            "Choose 1 of your [Gabumon] to digivolve into [MetalGarurumon] in your hand, ignoring digivolution requirements and without paying the cost",
                "進化条件を無視してコストを支払わず手札の[メタルガルルモン]に進化させる、自分の[ガブモン]を1体選ぶ",
                "選擇要無視進化條件、不需耗費消耗值進化成手牌「鋼鐵加魯魯獸」的我方「加布獸」",
                "选择要无视进化条件、不支付费用进化成手牌“钢铁加鲁鲁兽”的我方“加布兽”",
        ),
        METALGARU_PICK: PromptRef (
            "Choose the [MetalGarurumon] in your hand to digivolve into",
                "進化先の手札の[メタルガルルモン]を選ぶ",
                "選擇要進化成的手牌「鋼鐵加魯魯獸」",
                "选择要进化成的手牌“钢铁加鲁鲁兽”",
        ),
        DELETE_LOWEST_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with the lowest DP to delete",
                "DPが最も低い相手のデジモンを1体消滅させる",
                "選擇要消滅的、DP值最低的對方數碼寶貝1隻",
                "选择要消灭的、DP 最低的对方数码宝贝 1 只",
        ),
    }
    bt22_014("BT22-014") {
        UNSUSPEND_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to unsuspend",
                "アクティブにする相手のデジモンを1体選ぶ",
                "選擇要置為活動狀態的對方數碼寶貝 1 隻",
                "选择要转换为活跃状态的对方数码宝贝 1 只",
        ),
    }
