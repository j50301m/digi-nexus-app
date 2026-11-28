    bt18_070("BT18-070") {
        HAND_MAIN_GATE: PromptRef (
            "Place 1 [Beetlemon] and 1 [MetalKabuterimon] from your trash under 1 of your black or yellow Tamers to digivolve it into this card for a digivolution cost of 3, ignoring digivolution requirements?",
                "自分のトラッシュから、「ブリッツモン」と「ボルグモン」1枚ずつを黒/黄の自分のテイマー1体の下に置いて、そのテイマーをこのカードに進化条件を無視して進化コスト3で進化させる？",
                "從我方廢卡區中，將「電光獸」和「雷光獸」各1張放置在我方1隻黑色/黃色馴獸師下面，使該馴獸師無視進化條件耗費進化消耗值3進化成這張卡片？",
                "从我方的废弃区中，将1张“电光兽”和1张“雷光兽”置于我方1张黑色/黄色驯兽师的下方，并将该驯兽师无视进化条件支付3费用进化成此卡牌？",
        ),
        HOST_PICK: PromptRef (
            "Choose 1 of your black or yellow Tamers to place [Beetlemon] and [MetalKabuterimon] under and digivolve",
                "[ブリッツモン]と[ボルグモン]を下に置いて進化させる、自分の黒か黄色のテイマーを1体選ぶ",
                "選擇要將「電光獸」與「雷光獸」置於其下並進化的我方黑色或黃色馴獸師",
                "选择要将“电光兽”与“雷光兽”置于其下并进化的我方的黑色或黄色驯兽师",
        ),
        UNSUSPEND_GATE: PromptRef (
            "Unsuspend this Digimon (attack targets changed)?",
                "アタックの対象が変更された — このデジモンをアクティブにする？",
                "攻擊對象已變更，使此數碼寶貝置為活動狀態？",
                "攻击对象已变更，使此数码宝贝转换为活跃状态？",
        ),
        INH_DEBUFF_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to get -4000 DP for the turn",
                "このターンDP-4000する相手のデジモンを1体選ぶ",
                "選擇1隻對方數碼寶貝，這個回合DP值-4000",
                "选择1只对方数码宝贝，本回合DP-4000",
        ),
    }
    bt18_071("BT18-071") {
        DEDIGIV_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to ＜De-Digivolve 3＞",
                "≪退化3≫する相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝進行《退化3》",
                "选择 1 只对方数码宝贝进行《退化3》",
        ),
        DEBUFF_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to get -5000 DP for the turn",
                "このターンDP-5000する相手のデジモンを1体選ぶ",
                "選擇對方 1 隻數碼寶貝在這個回合 DP值-5000",
                "选择对方 1 只数码宝贝在本回合 DP-5000",
        ),
    }
    bt18_072("BT18-072") {
        DEDIGIV_PICK: PromptRef (
            "Choose 2 of your opponent's Digimon to ＜De-Digivolve 2＞",
                "≪退化2≫する相手のデジモンを2体選ぶ",
                "選擇 2 隻對方數碼寶貝進行《退化2》",
                "选择 2 只对方数码宝贝进行《退化2》",
        ),
        PLAY_GATE: PromptRef (
            "Play 1 level 4 or lower Digimon card with the [Insectoid] or [Hybrid] trait from this Digimon's digivolution cards without paying the cost?",
                "このデジモンの進化元から、特徴に[昆虫型]/[ハイブリッド体]を持つLv.4以下のデジモンカードを1枚コストを支払わずに登場させる？",
                "從此數碼寶貝的進化元中，不需耗費消耗值登場 1 張擁有「昆蟲型」/「混合體」特徵 Lv.4以下的數碼寶貝卡？",
                "从此数码宝贝的进化源中，不支付费用登场 1 张拥有“昆虫型”/“混合体”特征且等级不高于Lv.4的数码宝贝卡牌？",
        ),
        PLAY_PICK: PromptRef (
            "Choose the level 4 or lower Digimon card with the [Insectoid] or [Hybrid] trait in this Digimon's digivolution cards to play without paying the cost",
                "コストを支払わずに登場させる、特徴に[昆虫型]/[ハイブリッド体]を持つLv.4以下の進化元のデジモンカードを選ぶ",
                "選擇要不需耗費消耗值登場的、擁有「昆蟲型」/「混合體」特徵 Lv.4以下的進化元數碼寶貝卡",
                "选择要不支付费用登场的、拥有“昆虫型”/“混合体”特征且等级不高于Lv.4的进化源数码宝贝卡牌",
        ),
    }
    bt18_073("BT18-073") {
        GROUP_YOUR_KIMERAMON: HeadingRef (
            "1 of your [Kimeramon]",
                "自分の「キメラモン」1体",
                "我方1隻「基米拉獸」",
                "我方1只“奇美拉兽”",
        ),
        GROUP_TRASH_MACHINEDRAMON: HeadingRef (
            "1 [Machinedramon] in the trash",
                "トラッシュの「ムゲンドラモン」1枚",
                "1張廢卡區中的「機械邪龍獸」",
                "废弃区中1张“无限龙兽”",
        ),
        COST_GATE: PromptRef (
            "Delete 1 of your Digimon with the [Composite] trait to reduce this card's play cost by 4?",
                "特徴に[合成型]を持つ自分のデジモンを1体消滅させ、このカードの登場コストを-4する？",
                "消滅 1 隻擁有「合成型」特徵的我方數碼寶貝，使此卡片耗費的登場消耗值-4？",
                "消灭 1 只拥有“合成型”特征的我方数码宝贝，使此卡牌需支付的登场费用-4？",
        ),
        COST_PICK: PromptRef (
            "Choose 1 of your Digimon with the [Composite] trait to delete",
                "消滅する特徴に[合成型]を持つ自分のデジモンを1体選ぶ",
                "選擇要消滅的擁有「合成型」特徵的我方數碼寶貝 1 隻",
                "选择要消灭的拥有“合成型”特征的我方数码宝贝 1 只",
        ),
        SWITCH_GATE: PromptRef (
            "Change the attack target to 1 of your Digimon with the [Composite] or [Wicked God] trait?",
                "アタックの対象を、特徴に[合成型]か[邪神型]を持つ自分のデジモン1体に変更する？",
                "將攻擊對象切換為我方 1 隻擁有「合成型」或「邪神型」特徵的數碼寶貝？",
                "将攻击对象切换为我方 1 只拥有“合成型”或“邪神型”特征的数码宝贝？",
        ),
        SWITCH_PICK: PromptRef (
            "Choose 1 of your Digimon with the [Composite] or [Wicked God] trait as the new attack target",
                "新しいアタックの対象となる、特徴に[合成型]か[邪神型]を持つ自分のデジモンを1体選ぶ",
                "選擇我方 1 隻擁有「合成型」或「邪神型」特徵的數碼寶貝作為新的攻擊對象",
                "选择我方 1 只拥有“合成型”或“邪神型”特征的数码宝贝作为新的攻击对象",
        ),
        DNA_GATE: PromptRef (
            "DNA digivolve 1 of your battle-area [Kimeramon] and 1 [Machinedramon] in your trash into [Millenniummon] in your hand?",
                "手札の「ミレニアモン」に自分の「キメラモン」1体とトラッシュの「ムゲンドラモン」1枚をジョグレス進化させる？",
                "讓我方場上的1隻「基米拉獸」與廢卡區的1張「機械邪龍獸」合體進化成手牌的「千年獸」？",
                "让我方场上的1只“奇美拉兽”与废弃区的1张“无限龙兽”合步进化成手牌的“千年兽”？",
        ),
        DNA_SET_PROMPT: PromptRef (
            "Choose the [Millenniummon] in your hand to DNA digivolve into, your battle-area [Kimeramon], and a [Machinedramon] in your trash as its sources",
                "ジョグレス進化先となる手札の[ミレニアモン]と、進化元となる自分のバトルエリアの[キメラモン]とトラッシュの[ムゲンドラモン]を選ぶ",
                "選擇要 合體進化成的手牌「千年獸」，以及作為進化元的我方戰鬥區「基米拉獸」與廢卡區「機械邪龍獸」",
                "选择要 合步进化成的手牌“千年兽”，以及作为进化源的我方战斗区“奇美拉兽”与废弃区“无限龙兽”",
        ),
    }
    bt18_074("BT18-074") {
        REVEAL_GATE: PromptRef (
            "Reveal the top 3 cards of your deck to play 1 black card with a play cost of 7 or less without paying the cost (and trash the rest)?",
                "自分のデッキの上から3枚オープンし、登場コスト7以下の黒のカード1枚をコストを支払わずに登場させる（残りは破棄）？",
                "從我方卡組最上面翻開 3 張卡片，不需耗費消耗值登場 1 張登場消耗值 7 以下的黑色卡片（其餘卡片廢除）？",
                "翻开我方卡组最上方的 3 张卡牌，不支付费用登场 1 张登场费用不高于 7 的黑色卡牌（其余卡牌丢弃）？",
        ),
        PLAY_PICK: PromptRef (
            "Choose 1 revealed black card with a play cost of 7 or less to play without paying the cost",
                "コストを支払わず登場させる、オープンした登場コスト7以下の黒のカードを1枚選ぶ",
                "選擇翻開的要不需耗費消耗值登場的 1 張登場消耗值 7 以下黑色卡片",
                "选择翻开的要不支付费用登场的 1 张登场费用不高于 7 的黑色卡牌",
        ),
        LEAVE_GATE: PromptRef (
            "Return to the hand or play without paying the cost 1 level 4 or lower black Digimon card from this Digimon's digivolution cards?",
                "このデジモンの進化元から、黒のLv.4以下のデジモンカード1枚を手札に戻すかコストを支払わずに登場させる？",
                "從此數碼寶貝的進化元中，將 1 張黑色 Lv.4 以下數碼寶貝卡放回手牌，或不需耗費消耗值登場？",
                "从此数码宝贝的进化源中，将 1 张等级不高于 Lv.4 的黑色数码宝贝卡牌放回到手牌中，或不支付费用登场？",
        ),
        LEAVE_PICK: PromptRef (
            "Choose 1 level 4 or lower black Digimon card from this Digimon's digivolution cards",
                "このデジモンの進化元から、黒のLv.4以下のデジモンカード1枚を選ぶ",
                "從此數碼寶貝的進化元中選擇 1 張黑色 Lv.4 以下數碼寶貝卡",
                "从此数码宝贝的进化源中选择 1 张等级不高于 Lv.4 的黑色数码宝贝卡牌",
        ),
        LEAVE_MODE: PromptRef (
            "Return it to the hand, or play it without paying the cost?",
                "手札に戻す？それともコストを支払わず登場させる？",
                "放回手牌，或不需耗費消耗值登場？",
                "放回到手牌中，或不支付费用登场？",
        ),
        MODE_RETURN_TO_HAND: PromptRef (
            "Return to the hand", "手札に戻す", "放回手牌", "放回手牌",
        ),
        MODE_PLAY_FREE: PromptRef (
            "Play without paying the cost",
                "コストを支払わずに登場する",
                "不需耗費消耗值即可登場",
                "不支付费用登场",
        ),
    }
    bt18_076("BT18-076") {
        JUMP_GATE: PromptRef (
            "Digivolve 1 of your Digimon or Tamers into a purple or yellow Digimon card with the [Hybrid] trait in your trash?",
                "自分のデジモンかテイマー1体を、トラッシュの特徴に[ハイブリッド体]を持つ紫か黄色のデジモンカードに進化する？",
                "將我方1隻數碼寶貝或馴獸師進化為廢卡區中擁有「混合體」特徵的紫色或黃色數碼寶貝卡？",
                "将我方1只数码宝贝或驯兽师进化为废弃区中拥有“混合体”特征的紫色或黄色数码宝贝卡牌？",
        ),
        JUMP_SOURCE_PICK: PromptRef (
            "Choose 1 of your Digimon or Tamers to digivolve",
                "進化する自分のデジモンかテイマーを1体選ぶ",
                "選擇要進化的 1 隻我方數碼寶貝或馴獸師",
                "选择要进化的 1 只我方数码宝贝或驯兽师",
        ),
        JUMP_TARGET_PICK: PromptRef (
            "Choose the purple or yellow Digimon card with the [Hybrid] trait in your trash to digivolve into",
                "進化先となる、トラッシュの特徴に[ハイブリッド体]を持つ紫か黄色のデジモンカードを1枚選ぶ",
                "選擇要進化成的、廢卡區中擁有「混合體」特徵的紫色或黃色數碼寶貝卡",
                "选择要进化成的、废弃区中拥有“混合体”特征的紫色或黄色数码宝贝卡牌",
        ),
        PLAY_TAMER_GATE: PromptRef (
            "Play 1 Tamer card with inherited effects from this Digimon's digivolution cards without paying the cost?",
                "このデジモンの進化元から、進化元効果を持つテイマーを1枚コストを支払わず登場させる？",
                "從此數碼寶貝的進化元中，不需耗費消耗值登場 1 張持有進化元效果的馴獸師卡？",
                "从此数码宝贝的进化源中，不支付费用登场 1 张拥有进化源效果的驯兽师卡牌？",
        ),
        PLAY_TAMER_PICK: PromptRef (
            "Choose the Tamer with inherited effects to play without paying the cost",
                "コストを支払わず登場させる、進化元効果を持つテイマーを選ぶ",
                "選擇要不需耗費消耗值登場的、持有進化元效果的馴獸師",
                "选择要不支付费用登场的、拥有进化源效果的驯兽师",
        ),
    }
    bt18_077("BT18-077") {
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's level 4 or lower Digimon to delete",
                "消滅する相手のLv.4以下のデジモンを1体選ぶ",
                "選擇要消滅的 1 隻對方 Lv.4 以下的數碼寶貝",
                "选择要消灭的对方 1 只等级不高于 Lv.4 的数码宝贝",
        ),
    }
    bt18_078("BT18-078") {
        OVERRIDE_TARGET_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon or Tamers to change its original color until the end of their turn",
                "相手のターン終了まで元々の色を変更する相手のデジモンかテイマーを1体選ぶ",
                "選擇要在對方回合結束前變更原始顏色的 1 隻對方數碼寶貝或馴獸師",
                "选择要直到对方的回合结束为止变更原本颜色的 1 只对方数码宝贝或驯兽师",
        ),
        COLOR_MODE: PromptRef (
            "Change the target's original color to which non-white color?",
                "対象の元々の色をどの白以外の色に変更する？",
                "將對象的原始顏色變更為白色以外的哪1種顏色？",
                "将目标的原本颜色变更为哪一种非白色？",
        ),
        MODE_RED: PromptRef (
            "Red", "赤", "紅", "红",
        ),
        MODE_BLUE: PromptRef (
            "Blue", "青", "藍", "蓝",
        ),
        MODE_YELLOW: PromptRef (
            "Yellow", "黄", "黃", "黄",
        ),
        MODE_GREEN: PromptRef (
            "Green", "緑", "綠", "绿",
        ),
        MODE_BLACK: PromptRef (
            "Black", "黒", "黑", "黑",
        ),
        MODE_PURPLE: PromptRef (
            "Purple", "紫", "紫", "紫",
        ),
        JUMP_GATE: PromptRef (
            "Digivolve 1 of your Digimon or Tamers into a level 4 card with the [Hybrid] trait in your trash with the digivolution cost reduced by 1?",
                "自分のデジモンかテイマー1体を、自分のトラッシュの特徴に[ハイブリッド体]を持つLv.4のカードに進化コスト-1で進化させる？",
                "將我方 1 隻數碼寶貝或馴獸師以進化消耗值-1進化成我方廢卡區中擁有「混合體」特徵 Lv.4的卡片？",
                "将我方 1 只数码宝贝或驯兽师以进化费用-1进化成我方废弃区中拥有“混合体”特征的 Lv.4卡牌？",
        ),
        JUMP_SOURCE_PICK: PromptRef (
            "Choose 1 of your Digimon or Tamers to digivolve",
                "進化する自分のデジモンかテイマーを1体選ぶ",
                "選擇要進化的 1 隻我方數碼寶貝或馴獸師",
                "选择要进化的 1 只我方数码宝贝或驯兽师",
        ),
        JUMP_TARGET_PICK: PromptRef (
            "Choose the level 4 card with the [Hybrid] trait in your trash to digivolve into",
                "進化先となる、自分のトラッシュの特徴に[ハイブリッド体]を持つLv.4のカードを1枚選ぶ",
                "選擇要進化成的、我方廢卡區中擁有「混合體」特徵 Lv.4的卡片",
                "选择要进化成的、我方废弃区中拥有“混合体”特征的 Lv.4卡牌",
        ),
        PLAY_TAMER_GATE: PromptRef (
            "Play 1 Tamer card with a play cost of 4 or less from your trash without paying the cost?",
                "コストを支払わずに、自分のトラッシュから登場コスト4以下のテイマーカードを1枚登場させる？",
                "不需耗費消耗值，從我方廢卡區登場 1 張登場消耗值4以下的馴獸師卡？",
                "不支付费用，从我方废弃区登场 1 张登场费用不高于4的驯兽师卡牌？",
        ),
    }
    bt18_079("BT18-079") {
        COST_GATE: PromptRef (
            "Delete 1 level 4 or lower purple Digimon to delete all of your opponent's lowest-level Digimon?",
                "Lv.4以下の紫のデジモンを1体消滅させ、最もLv.の低い相手のデジモンをすべて消滅させる？",
                "消滅 1 隻 Lv.4 以下的紫色數碼寶貝，消滅所有對方Lv.最低的數碼寶貝？",
                "消灭 1 只 等级不高于Lv.4的紫色数码宝贝，消灭所有对方Lv.数值最低的数码宝贝？",
        ),
        COST_PICK: PromptRef (
            "Choose 1 level 4 or lower purple Digimon to delete as the cost",
                "コストとして消滅させるLv.4以下の紫のデジモンを1体選ぶ",
                "選擇要作為費用消滅的 1 隻 Lv.4 以下的紫色數碼寶貝",
                "选择要作为费用消灭的 1 只 等级不高于Lv.4的紫色数码宝贝",
        ),
    }
    bt18_080("BT18-080") {
        DIGIMON_PICK: PromptRef (
            "Choose 1 level 4 or lower red, green, purple or white Digimon to delete",
                "消滅するLv.4以下の赤・緑・紫・白のデジモンを1体選ぶ",
                "選擇要消滅的 1 隻 Lv.4 以下的紅・綠・紫・白數碼寶貝",
                "选择要消灭的 1 只等级不高于 Lv.4 的红色／绿色／紫色／白色数码宝贝",
        ),
        TAMER_PICK: PromptRef (
            "Choose 1 blue, yellow, black or white Tamer with a play cost of 3 or less to delete",
                "消滅させる登場コスト3以下の青・黄・黒・白のテイマー1体を選ぶ",
                "選擇要消滅的 1 隻登場消耗值 3 以下的藍色／黃色／黑色／白色馴獸師",
                "选择要消灭的 1 张登场费用不高于 3 的蓝色／黄色／黑色／白色驯兽师",
        ),
    }
    bt18_081("BT18-081") {
        HAND_MAIN_GATE: PromptRef (
            "Place 1 [Loweemon] and 1 [KaiserLeomon] from your trash under 1 of your purple or yellow Tamers to digivolve it into this card for a digivolution cost of 3, ignoring digivolution requirements?",
                "自分のトラッシュの「レーベモン」1枚と「カイザーレオモン」1枚を自分の紫か黄のテイマー1体の下に置いて、そのテイマーを進化条件を無視して進化コスト3でこのカードに進化させる？",
                "將我方廢卡區的 1 張「黑獅獸」與 1 張「凱撒獅子獸」放置在我方 1 隻紫色或黃色馴獸師下面，使其無視進化條件、耗費進化消耗值3進化成此卡片？",
                "将我方废弃区的 1 张“黑狮兽”与 1 张“恺撒狮子兽”置于我方 1 张紫色或黄色驯兽师的下方，使其无视进化条件、支付3费用进化成此卡牌？",
        ),
        TAMER_PICK: PromptRef (
            "Choose 1 of your purple or yellow Tamers to place [Loweemon] + [KaiserLeomon] under and digivolve into Rhihimon",
                "「レーベモン」と「カイザーレオモン」を下に置いて「ライヒモン」に進化させる、紫/黄の自分のテイマーを1体選ぶ",
                "選擇我方 1 隻紫色或黃色馴獸師，將「黑獅獸」和「凱撒獅子獸」放置在其下面並進化成「帝獅獸」",
                "选择我方 1 张紫色或黄色驯兽师，将“黑狮兽”和“恺撒狮子兽”置于其下方并进化成“帝狮兽”",
        ),
        PLAY_TAMER_GATE: PromptRef (
            "Play 1 Tamer card with inherited effects from your trash without paying the cost?",
                "自分のトラッシュの進化元効果を持つテイマーカードを1枚、コストを支払わずに登場させる？",
                "從我方廢卡區，不需耗費消耗值登場 1 張持有進化元效果的馴獸師卡？",
                "从我方废弃区，不支付费用登场 1 张拥有进化源效果的驯兽师卡牌？",
        ),
        DEBUFF_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to get -4000 DP for the turn",
                "このターンDP-4000する相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝，這個回合 DP值-4000",
                "选择 1 只对方数码宝贝，本回合 DP-4000",
        ),
    }
    bt18_082("BT18-082") {
        OPP_DELETE_PICK: PromptRef (
            "You may delete 1 of your Digimon or Tamers (if this effect doesn't delete, your opponent ＜Recovery +1 ≪Deck≫＞ and trashes your top security card)",
                "自分のデジモンかテイマーを1体消滅させてもよい（この効果で消滅しなかったなら、相手は≪リカバリー+1《デッキ》≫し、あなたのセキュリティを上から1枚破棄する）",
                "你可以消滅 1 隻我方的數碼寶貝或馴獸師（若以此效果沒有消滅，對方《復活+1《卡組》》，並從你的安全區最上面廢除 1 張卡片）",
                "你可以消灭 1 只我方的数码宝贝或驯兽师（若通过此效果没有消灭，则对方《恢复+1〈卡组〉》，并丢弃你安防区最上方的 1 张卡牌）",
        ),
        PREVENT_GATE: PromptRef (
            "Trash your bottom security card so this Digimon doesn't leave the battle area?",
                "自分のセキュリティを下から1枚破棄して、このデジモンがバトルエリアを離れないようにする？",
                "從我方安全區最下面廢除1張卡片，使此數碼寶貝不離開戰鬥區？",
                "丢弃我方安防区最下方的1张卡牌，使此数码宝贝不离开战斗区？",
        ),
    }
    bt18_083("BT18-083") {
        PLAY_GATE: PromptRef (
            "Play 1 level 5 or lower Digimon card with [Knightmon] in its text from your hand or trash without paying the cost?",
                "自分の手札かトラッシュから「ナイトモン」の記述があるLv.5以下のデジモンカード1枚をコストを支払わずに登場させる？",
                "從我方手牌或廢卡區中，不需耗費消耗值登場 1 張有記載「騎士獸」的 Lv.5 以下數碼寶貝卡？",
                "从我方手牌或废弃区中，不支付费用登场 1 张记述有“骑士兽”且等级不高于 Lv.5 的数码宝贝卡牌？",
        ),
    }
    bt18_084("BT18-084") {
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's unsuspended Digimon to delete",
                "消滅させるアクティブ状態の相手のデジモンを1体選ぶ",
                "選擇要消滅的 1 隻活動狀態的對方數碼寶貝",
                "选择要消灭的 1 只活跃状态的对方数码宝贝",
        ),
        LEAVE_GATE: PromptRef (
            "Play 1 level 4 or lower Digimon card with the [Dark Animal], [Mythical Beast] or [Hybrid] trait from this Digimon's digivolution cards without paying the cost?",
                "このデジモンの進化元から特徴に[魔獣型]/[幻獣型]/[ハイブリッド体]を持つLv.4以下のデジモンカードを1枚、コストを支払わずに登場させる？",
                "從此數碼寶貝的進化元，不需耗費消耗值登場 1 張擁有「魔獸型」/「幻獸型」/「混合體」特徵 Lv.4以下的數碼寶貝卡？",
                "从此数码宝贝的进化源，不支付费用登场 1 张拥有“魔兽型”/“幻兽型”/“混合体”特征且等级不高于Lv.4的数码宝贝卡牌？",
        ),
        LEAVE_PICK: PromptRef (
            "Choose the level 4 or lower Digimon card with the [Dark Animal], [Mythical Beast] or [Hybrid] trait among the digivolution cards to play without paying the cost",
                "コストを支払わずに登場させる、特徴に[魔獣型]/[幻獣型]/[ハイブリッド体]を持つLv.4以下の進化元のデジモンカードを選ぶ",
                "選擇要不需耗費消耗值登場的、擁有「魔獸型」/「幻獸型」/「混合體」特徵 Lv.4以下的進化元數碼寶貝卡",
                "选择要不支付费用登场的、拥有“魔兽型”/“幻兽型”/“混合体”特征且等级不高于Lv.4的进化源数码宝贝卡牌",
        ),
    }
    bt18_086("BT18-086") {
        RESCUE_GATE: PromptRef (
            "Move this Digimon to the battle area to prevent your [Lucemon: Satan Mode] from leaving?",
                "このデジモンをバトルエリアに移動させ、自分の[ルーチェモン：サタンモード]を離れさせない？",
                "將此數碼寶貝移動到戰鬥區，使我方「光明獸：撒旦型態」不離開戰鬥區？",
                "将此数码宝贝移动到战斗区，使我方“光明兽：撒旦形态”不离开战斗区？",
        ),
        SEC_PLAY_GATE: PromptRef (
            "Play 1 [Lucemon] from your trash without paying the cost?",
                "自分のトラッシュから「ルーチェモン」1枚をコストを支払わずに登場させる？",
                "從我方廢卡區中不需耗費消耗值登場 1 張「光明獸」？",
                "从我方废弃区中不支付费用登场 1 张“光明兽”？",
        ),
    }
    bt18_087("BT18-087") {
        SUSPEND_GATE: PromptRef (
            "Suspend this Tamer to delete 1 of your opponent's Digimon with 4000 DP or less?",
                "このテイマーをレストさせて、DP4000以下の相手のデジモンを1体消滅させる？",
                "使此馴獸師休息，消滅 1 隻 DP值4000以下的對方數碼寶貝？",
                "将此驯兽师转换为休息状态，消灭 1 只 DP不高于4000的对方数码宝贝？",
        ),
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with 4000 DP or less to delete",
                "消滅させるDP4000以下の相手のデジモンを1体選ぶ",
                "選擇要消滅的 1 隻 DP值4000以下的對方數碼寶貝",
                "选择要消灭的 1 只 DP不高于4000的对方数码宝贝",
        ),
    }
    bt18_088("BT18-088") {
        PLACE_PICK: PromptRef (
            "Choose up to 1 card with the [Hybrid] trait with different names from your trash to place under this Tamer (add 2 to the maximum for each of your other Tamers)",
                "このテイマーの下に置く、自分のトラッシュの特徴に[ハイブリッド体]を持ち名称の異なるカードを1枚まで選ぶ（他の自分のテイマー1体ごとに上限+2）",
                "從我方廢卡區選擇至多1張擁有「混合體」特徵且名稱不同的卡片置於此馴獸師下面（我方每有1隻其他馴獸師，上限+2）",
                "从我方废弃区选择最多1张拥有“混合体”特征且名称不同的卡牌置于此驯兽师下方（我方每有1张其他驯兽师，上限+2）",
        ),
        ATTACK_GATE: PromptRef (
            "This Digimon may attack a player. Attack now?",
                "このデジモンはプレイヤーをアタックできる。アタックする？",
                "此數碼寶貝可以攻擊玩家。現在攻擊？",
                "此数码宝贝可以攻击玩家。现在攻击？",
        ),
    }
    bt18_089("BT18-089") {
        TRASH_GATE: PromptRef (
            "Trash 1 card with the [Hybrid] or [Ten Warriors] trait from your hand to gain 1 memory?",
                "自分の手札から特徴に「ハイブリッド体」か「十闘士」を持つカード1枚を破棄して、メモリー+1する？",
                "從我方手牌廢除 1 張擁有「混合體」或「十鬥士」特徵的卡片，記憶體+1？",
                "从我方手牌丢弃 1 张拥有“混合体”或“十斗士”特征的卡牌，内存值+1？",
        ),
        TRASH_PICK: PromptRef (
            "Choose 1 card with the [Hybrid] or [Ten Warriors] trait in your hand to trash",
                "自分の手札から、破棄する特徴に「ハイブリッド体」か「十闘士」を持つカード1枚を選ぶ",
                "選擇我方手牌中要廢除的 1 張擁有「混合體」或「十鬥士」特徵的卡片",
                "选择我方手牌中要丢弃的 1 张拥有“混合体”或“十斗士”特征的卡牌",
        ),
        UNDER_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to trash its bottom digivolution card",
                "進化元を下から1枚破棄する相手のデジモン1体を選ぶ",
                "選擇對方 1 隻數碼寶貝，從最下面廢除其 1 張進化元卡",
                "选择对方 1 只数码宝贝，丢弃其最下方的 1 张进化源",
        ),
    }
    bt18_090("BT18-090") {
        TRASH_GATE: PromptRef (
            "Trash 1 card with the [Hybrid] or [Ten Warriors] trait from your hand to ＜Draw 1＞?",
                "自分の手札の特徴に[ハイブリッド体]/[十闘士]を持つカードを1枚破棄して、≪1ドロー≫する？",
                "從我方手牌廢除 1 張擁有「混合體」或「十鬥士」特徵的卡片，《1抽》？",
                "从我方手牌丢弃 1 张拥有“混合体”或“十斗士”特征的卡牌，《抽1张卡》？",
        ),
        TRASH_PICK: PromptRef (
            "Choose 1 card with the [Hybrid] or [Ten Warriors] trait in your hand to trash",
                "破棄する、自分の手札の特徴に[ハイブリッド体]/[十闘士]を持つカードを1枚選ぶ",
                "選擇要廢除的、我方手牌中擁有「混合體」或「十鬥士」特徵的 1 張卡片",
                "选择要丢弃的、我方手牌中拥有“混合体”或“十斗士”特征的 1 张卡牌",
        ),
        PLAY_TAMER_GATE: PromptRef (
            "Play 1 Tamer card with inherited effects from your hand without paying the cost?",
                "自分の手札の進化元効果を持つテイマーカードを1枚、コストを支払わずに登場させる？",
                "從我方手牌，不需耗費消耗值登場 1 張持有進化元效果的馴獸師卡？",
                "从我方手牌，不支付费用登场 1 张拥有进化源效果的驯兽师卡牌？",
        ),
    }
    bt18_091("BT18-091") {
        TRASH_GATE: PromptRef (
            "Trash 1 card with the [Hybrid] or [Ten Warriors] trait from your hand to ＜Draw 1＞?",
                "手札の特徴に[ハイブリッド体]か[十闘士]を持つカードを1枚破棄して、≪1ドロー≫する？",
                "從手牌廢除 1 張擁有「混合體」或「十鬥士」特徵的卡片，《1抽》？",
                "从手牌丢弃 1 张拥有“混合体”或“十斗士”特征的卡牌，《抽1张卡》？",
        ),
        TRASH_PICK: PromptRef (
            "Choose 1 card with the [Hybrid] or [Ten Warriors] trait in your hand to trash",
                "破棄する、手札の特徴に[ハイブリッド体]か[十闘士]を持つカードを1枚選ぶ",
                "選擇要廢除的、手牌中擁有「混合體」或「十鬥士」特徵的1張卡片",
                "选择要丢弃的、手牌中拥有“混合体”或“十斗士”特征的1张卡牌",
        ),
        PLAY_TAMER_GATE: PromptRef (
            "Play 1 Tamer card with inherited effects from your hand without paying the cost?",
                "手札の進化元効果を持つテイマーカードを1枚、コストを支払わずに登場させる？",
                "從我方手牌中不需耗費消耗值登場1張持有進化元效果的馴獸師卡？",
                "从我方手牌中不支付费用登场1张拥有进化源效果的驯兽师卡牌？",
        ),
    }
    bt18_092("BT18-092") {
        TRASH_GATE: PromptRef (
            "Trash 1 [Vemmon] from your hand to ＜Draw 1＞ and gain 1 memory?",
                "自分の手札の「ベムモン」1枚を破棄して≪1ドロー≫しメモリー+1？",
                "從我方手牌廢除 1 張「異眼獸」，《1抽》，記憶體+1？",
                "从我方手牌丢弃 1 张“贝姆兽”，《抽1张卡》，并使内存值+1？",
        ),
        ATTACK_GATE: PromptRef (
            "Suspend this Tamer and return 2 [Vemmon] from the attacking Digimon's digivolution cards to the bottom of the deck to ＜De-Digivolve 1＞ 1 of your opponent's Digimon?",
                "このテイマーをレストさせ、アタックしたデジモンの進化元の「ベムモン」2枚をデッキの下に戻して、相手のデジモン1体を≪退化1≫する？",
                "使此馴獸師休息，並將攻擊的數碼寶貝的進化元中 2 張「異眼獸」放回卡組下面，將對方 1 隻數碼寶貝《退化1》？",
                "将此驯兽师转换为休息状态，并将进行攻击的数码宝贝进化源中的 2 张“贝姆兽”放回到卡组最下方，将对方 1 只数码宝贝《退化1》？",
        ),
        DEDIGIV_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to ＜De-Digivolve 1＞",
                "≪退化1≫する相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝進行《退化1》",
                "选择 1 只对方数码宝贝进行《退化1》",
        ),
        TRASH_PICK: PromptRef (
            "Choose 1 [Vemmon] from your hand to trash",
             "破棄する自分の手札の「ベムモン」1枚を選ぶ",
             "選擇我方手牌中要廢除的 1 張「異眼獸」",
             "选择我方手牌中要丢弃的 1 张“贝姆兽”",
        ),
    }
    bt18_093("BT18-093") {
        TRASH_GATE: PromptRef (
            "Trash 1 Option card or 1 card with the [Ghost] or [Three Musketeers] trait from your hand to ＜Draw 1＞?",
                "手札のオプションカード1枚、または特徴に[ゴースト型]/[三銃士]を持つカード1枚を破棄して≪1ドロー≫する？",
                "從我方手牌廢除 1 張行動卡，或 1 張擁有「幽靈型」或「三槍手」特徵的卡片以執行《1抽》？",
                "从我方手牌丢弃 1 张选项卡牌，或 1 张拥有“幽灵型”或“三枪手”特征的卡牌以执行《抽1张卡》？",
        ),
        TRASH_PICK: PromptRef (
            "Choose 1 Option card or 1 card with the [Ghost] or [Three Musketeers] trait in your hand to trash",
                "破棄する手札のオプションカード、または特徴に[ゴースト型]/[三銃士]を持つカードを1枚選ぶ",
                "選擇要廢除的手牌中行動卡或擁有「幽靈型」/「三槍手」特徵的卡片",
                "选择要丢弃的手牌中选项卡牌或拥有“幽灵型”/“三枪手”特征的卡牌",
        ),
    }
    bt18_094("BT18-094") {
        TRASH_GATE: PromptRef (
            "Trash 1 card with the [Hybrid] or [Ten Warriors] trait from your hand to gain 1 memory?",
                "手札の特徴に[ハイブリッド体]/[十闘士]を持つカードを1枚破棄してメモリー+1？",
                "從手牌廢除 1 張擁有「混合體」或「十鬥士」特徵的卡片，記憶體+1？",
                "从手牌丢弃 1 张拥有“混合体”或“十斗士”特征的卡牌，并使内存值+1？",
        ),
        TRASH_PICK: PromptRef (
            "Choose the card with the [Hybrid] or [Ten Warriors] trait in your hand to trash",
                "破棄する手札の特徴に[ハイブリッド体]/[十闘士]を持つカードを1枚選ぶ",
                "選擇要廢除的手牌中擁有「混合體」或「十鬥士」特徵的卡片",
                "选择要丢弃的手牌中拥有“混合体”或“十斗士”特征的卡牌",
        ),
        RETURN_GATE: PromptRef (
            "Return 1 card with the [Hybrid] or [Ten Warriors] trait from your trash to the hand?",
                "トラッシュから特徴に[ハイブリッド体]/[十闘士]を持つカードを1枚手札に戻す？",
                "從廢卡區將 1 張擁有「混合體」或「十鬥士」特徵的卡片放回手牌？",
                "从废弃区将 1 张拥有“混合体”或“十斗士”特征的卡牌放回手牌？",
        ),
        RETURN_PICK: PromptRef (
            "Choose the card with the [Hybrid] or [Ten Warriors] trait in your trash to return to the hand",
                "手札に戻すトラッシュの特徴に[ハイブリッド体]/[十闘士]を持つカードを1枚選ぶ",
                "選擇要放回手牌的廢卡區中擁有「混合體」或「十鬥士」特徵的卡片",
                "选择要放回手牌的废弃区中拥有“混合体”或“十斗士”特征的卡牌",
        ),
    }
    bt18_095("BT18-095") {
        SEC_PLAY_GATE: PromptRef (
            "Play 1 Tamer card with inherited effects from your hand or trash without paying the cost?",
                "自分の手札またはトラッシュから進化元効果を持つテイマーカード1枚をコストを支払わずに登場させる？",
                "從我方手牌或廢卡區不需耗費消耗值登場 1 張持有進化元效果的馴獸師卡？",
                "从我方手牌或废弃区不支付费用登场 1 张拥有进化源效果的驯兽师卡牌？",
        ),
    }
    bt18_096("BT18-096") {
        DIGIV_SRC_PICK: PromptRef (
            "Choose 1 of your Digimon or Tamers to digivolve into [Susanoomon]",
                "[スサノオモン]に進化させる自分のデジモンかテイマーを1体選ぶ",
                "選擇要進化成[須佐之男獸]的我方數碼寶貝或馴獸師",
                "选择要进化成[须佐之男兽]的我方数码宝贝或驯兽师",
        ),
        SUSA_ZONE_PICK: PromptRef (
            "Choose the [Susanoomon] card in your hand or trash to digivolve into",
                "進化先にする手札かトラッシュの[スサノオモン]を1枚選ぶ",
                "選擇進化成的卡片：手牌或廢卡區的「須佐之男獸」",
                "选择进化成的卡牌：手牌或废弃区的“须佐之男兽”",
        ),
        PLACE_PICK: PromptRef (
            "Choose up to 4 of your Tamers with different colors to place as 1 of your [Susanoomon]'s bottom digivolution cards (gain 1 memory for each placed card)",
                "自分の[スサノオモン]1体の進化元の下に置く、色の異なる自分のテイマーを4体まで選ぶ（置いた1枚ごとにメモリー+1）",
                "選擇至多 4 隻顏色不同的我方馴獸師，放置在我方1隻「須佐之男獸」的進化元下面（每放置1張，記憶體+1）",
                "选择最多 4 张颜色不同的我方驯兽师，置于我方1只“须佐之男兽”的进化源最下方（每放置1张，内存值+1）",
        ),
        HOST_PICK: PromptRef (
            "Choose your [Susanoomon] to receive the Tamers",
                "テイマーを進化元の下に置く自分の「スサノオモン」を選ぶ",
                "選擇要將馴獸師放置在進化元下面的我方「須佐之男獸」",
                "选择要将驯兽师置于进化源最下方的我方“须佐之男兽”",
        ),
    }
    bt18_097("BT18-097") {
        SEC_PLAY_GATE: PromptRef (
            "Play 1 Tamer with inherited effects from your hand or trash without paying the cost?",
                "手札またはトラッシュから進化元効果を持つテイマーを1枚コストを支払わずに登場させる？",
                "從手牌或廢卡區不需耗費消耗值登場 1 張持有進化元效果的馴獸師？",
                "从手牌或废弃区不支付费用登场 1 张拥有进化源效果的驯兽师？",
        ),
    }
    bt18_098("BT18-098") {
        DEBUFF_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to get -6000 DP until the end of their turn",
                "相手のターン終了までDP-6000する相手のデジモンを1体選ぶ",
                "選擇對方 1 隻數碼寶貝在對方回合結束前 DP值-6000",
                "选择对方 1 只数码宝贝直到对方的回合结束为止 DP-6000",
        ),
        MAIN_GATE: PromptRef (
            "Trash the top card of your security stack to give 1 of your opponent's Digimon -6000 DP until the end of their turn?",
                "自分のセキュリティを上から1枚破棄して、相手のターン終了まで相手のデジモン1体をDP-6000する？",
                "從我方安全區最上面廢除 1 張卡片，使對方 1 隻數碼寶貝在對方回合結束前 DP值-6000？",
                "丢弃我方安防区最上方的 1 张卡牌，使对方 1 只数码宝贝直到对方的回合结束为止 DP-6000？",
        ),
        SEC_DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with 6000 DP or less to delete",
                "消滅させる相手のDP6000以下のデジモンを1体選ぶ",
                "選擇要消滅的對方 1 隻 DP值6000 以下的數碼寶貝",
                "选择要消灭的对方 1 只 DP不高于6000 的数码宝贝",
        ),
    }
    bt18_099("BT18-099") {
        GRANT_ATTACK_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to gain [Start of Your Main Phase] This Digimon attacks until the end of their turn",
                "相手のターン終了まで「【自分のメインフェイズ開始時】このデジモンでアタックする。」の効果を与える相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝，使其在對方回合結束前獲得「【我方主要階段開始時】使用此數碼寶貝進行攻擊。」的效果",
                "选择 1 只对方数码宝贝，使其直到对方的回合结束为止获得“【我方的主要阶段开始时】用此数码宝贝进行攻击。”效果",
        ),
        DELAY_GATE: PromptRef (
            "Trash Fist of Athena to give 1 of your Digimon ＜Piercing＞ and ＜Security A. +1＞ until the end of your turn?",
                "「アージェントフィアー」を破棄して、自分のデジモン1体に≪貫通≫と≪Sアタック+1≫を自分のターン終了まで付与する？",
                "廢除「銀色恐懼」，使我方 1 隻數碼寶貝獲得《貫通》與《S攻擊+1》直到我方回合結束？",
                "丢弃「急迫恐惧」，使我方 1 只数码宝贝获得《贯通》与《安防攻击+1》直到我方的回合结束？",
        ),
        DELAY_PICK: PromptRef (
            "Choose 1 of your Digimon to gain ＜Piercing＞ and ＜Security A. +1＞ until the end of your turn",
                "自分のターン終了まで≪貫通≫と≪Sアタック+1≫を得る自分のデジモンを1体選ぶ",
                "選擇要在我方回合結束前獲得《貫通》與《S攻擊+1》的我方數碼寶貝",
                "选择要直到我方的回合结束为止获得《贯通》与《安防攻击+1》的我方数码宝贝",
        ),
        SEC_PLAY_GATE: PromptRef (
            "Play 1 level 5 or lower Digimon card with [Knightmon] in its text from your trash without paying the cost?",
                "自分のトラッシュから[ナイトモン]の記述があるLv.5以下のデジモンカードを1枚コストを支払わずに登場させる？",
                "從我方廢卡區，不需耗費消耗值登場 1 張有記載「騎士獸」Lv.5以下的數碼寶貝卡？",
                "从我方废弃区，不支付费用登场 1 张记述有“骑士兽”且等级不高于Lv.5的数码宝贝卡牌？",
        ),
    }
    bt18_100("BT18-100") {
        DIGIV_SOURCE_PICK: PromptRef (
            "Choose 1 of your Digimon with [Lucemon] in its name to digivolve",
                "進化させる名称に[ルーチェモン]を含む自分のデジモンを1体選ぶ",
                "選擇要進化的名稱包含「光明獸」的我方數碼寶貝",
                "选择要进化的名称中包含“光明兽”的我方数码宝贝",
        ),
        DIGIV_TARGET_PICK: PromptRef (
            "Choose the [Lucemon]-name Digimon card in your trash to digivolve into (cost reduced by 3)",
                "進化先にするトラッシュの名称に[ルーチェモン]を含むデジモンカードを1枚選ぶ（支払う進化コスト-3）",
                "選擇進化成：廢卡區名稱包含「光明獸」的數碼寶貝卡（耗費進化消耗值-3）",
                "选择进化成：废弃区名称中包含“光明兽”的数码宝贝卡牌（需支付的进化费用-3）",
        ),
        DELAY_GATE: PromptRef (
            "Trash this card to activate Delay?",
                "このカードを破棄してディレイを発揮する？",
                "廢除此卡片以發動延遲？",
                "丢弃此卡牌以发动延迟？",
        ),
        DIGIVOLVE_GATE: PromptRef (
            "Digivolve 1 of your Digimon with [Lucemon] in its name into a Digimon card with [Lucemon] in its name in your trash with the digivolution cost reduced by 3 to trash 1 of your opponent's battle-area Option cards?",
                "名称に「ルーチェモン」を含む自分のデジモン1体を、トラッシュの名称に「ルーチェモン」を含むデジモンカードに支払う進化コスト-3で進化させ、相手のバトルエリアのオプションカード1枚を破棄する？",
                "讓我方1隻名稱包含「光明獸」的數碼寶貝耗費進化消耗值-3進化成廢卡區名稱包含「光明獸」的數碼寶貝卡，藉此廢除對方戰鬥區的1張行動卡？",
                "将我方1只名称中包含“光明兽”的数码宝贝以需支付的进化费用-3进化成废弃区名称中包含“光明兽”的数码宝贝卡牌，以此丢弃对方战斗区中的1张选项卡牌？",
        ),
        TRASH_OPT_PICK: PromptRef (
            "Choose 1 of your opponent's Option cards in the battle area to trash",
                "破棄する相手のバトルエリアのオプションカードを1枚選ぶ",
                "選擇要廢除的對方戰鬥區的行動卡",
                "选择要丢弃的对方战斗区的选项卡牌",
        ),
        BREED_DIGIV_GATE: PromptRef (
            "Digivolve your Digimon in the breeding area into a [Lucemon] in your trash without paying the cost?",
                "育成エリアの自分のデジモンをトラッシュの[ルーチェモン]にコストを支払わず進化させる？",
                "讓育成區的我方數碼寶貝不需耗費消耗值進化成廢卡區的「光明獸」？",
                "让养成区的我方数码宝贝不支付费用进化成废弃区的“光明兽”？",
        ),
        BREED_DIGIV_PICK: PromptRef (
            "Choose the [Lucemon] in your trash to digivolve into",
                "進化先にするトラッシュの[ルーチェモン]を1枚選ぶ",
                "選擇進化成：廢卡區的「光明獸」",
                "选择进化成：废弃区的“光明兽”",
        ),
    }
    bt18_101("BT18-101") {
        DELETE_DIGIMON_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to delete",
                "消滅させる相手のデジモンを1体選ぶ",
                "選擇 1 隻要消滅的對方數碼寶貝",
                "选择 1 只要消灭的对方数码宝贝",
        ),
        DELETE_TAMER_PICK: PromptRef (
            "Choose 1 of your opponent's Tamers to delete",
                "消滅させる相手のテイマーを1体選ぶ",
                "選擇 1 隻要消滅的對方馴獸師",
                "选择 1 张要消灭的对方驯兽师",
        ),
        LARVA_GATE: PromptRef (
            "Play 1 [Lucemon: Larva] from your trash to your empty breeding area without paying the cost to delete 1 of your opponent's Digimon or Tamers?",
                "自分のトラッシュの「ルーチェモン：ラルバ」1枚を空いている自分の育成エリアにコストを支払わずに登場させ、相手のデジモンかテイマー1体を消滅させる？",
                "從我方廢卡區將 1 張「光明獸：幼蟲」不需耗費消耗值在我方育成區空位登場，並消滅對方 1 隻數碼寶貝或馴獸師？",
                "从我方废弃区不支付费用将 1 张“光明兽：幼虫”登场到我方空闲的养成区中，并消灭对方 1 只数码宝贝或驯兽师？",
        ),
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon or Tamers to delete",
                "消滅させる相手のデジモンかテイマーを1体選ぶ",
                "選擇要消滅的 1 隻對方數碼寶貝或馴獸師",
                "选择要消灭的 1 只对方数码宝贝或驯兽师",
        ),
        LARVA_PICK: PromptRef (
            "Choose 1 [Lucemon: Larva] in your trash to play to your empty breeding area without paying the cost",
             "自分のトラッシュから、空いている自分の育成エリアにコストを支払わずに登場させる「ルーチェモン：ラルバ」1枚を選ぶ",
             "選擇我方廢卡區中要不需耗費消耗值在我方育成區空位登場的 1 張「光明獸：幼蟲」",
             "选择我方废弃区中要不支付费用登场到我方空闲养成区的 1 张“光明兽：幼虫”",
        ),
    }
    bt18_102("BT18-102") {
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon within the DP cap to delete (base 10000 DP; +2000 for each color in this Digimon's digivolution cards)",
                "消滅させるDP上限以内の相手のデジモンを1体選ぶ（基本上限10000、このデジモンの進化元の色1色ごとに上限+2000）",
                "選擇要消滅的 DP值上限以內的對方數碼寶貝（基本上限10000，此數碼寶貝的進化元每有1種顏色，上限+2000）",
                "选择要消灭的 DP上限以内的对方数码宝贝（基本上限10000，此数码宝贝的进化源中每有1种颜色，上限+2000）",
        ),
        PLACE_SEC_PICK: PromptRef (
            "Choose up to 5 Tamer cards from this Digimon's digivolution cards to place as your bottom security cards (trash your opponent's top security card for each one placed)",
                "セキュリティの下に置く、このデジモンの進化元のテイマーカードを5枚まで選ぶ（置いた1枚ごとに相手のセキュリティを上から1枚破棄）",
                "選擇從此數碼寶貝進化元中放置在安全區下面的至多5張馴獸師卡（每放置1張，從對方安全區最上面廢除1張卡片）",
                "选择从此数码宝贝进化源中置于安防区最下方的最多5张驯兽师卡牌（每放置1张，丢弃对方安防区最上方的1张卡牌）",
        ),
    }
    bt19_001("BT19-001") {
        PLACE_GATE: PromptRef (
            "Place 1 Digimon card with the [Xros Heart] or [Blue Flare] trait from your hand under one of your Tamers to draw 1?",
                "手札の特徴に「クロスハート」/「ブルーフレア」を持つデジモンカード1枚を自分のテイマーの下に置いてカードを1枚引く？",
                "將 1 張手牌中擁有「Xros Heart」／「Blue Flare」特徵的數碼寶貝卡置於我方馴獸師下面以抽 1 張卡？",
                "将 1 张手牌中拥有“Xros Heart”／“蓝色闪耀”特征的数码宝贝卡牌置于我方驯兽师下方以抽 1 张卡？",
        ),
        CARD_PICK: PromptRef (
            "Choose a Digimon card with the [Xros Heart] or [Blue Flare] trait in your hand to place under a Tamer",
                "テイマーの下に置く手札の特徴に「クロスハート」/「ブルーフレア」を持つデジモンカードを1枚選ぶ",
                "選擇 1 張手牌中擁有「Xros Heart」／「Blue Flare」特徵的數碼寶貝卡置於馴獸師下面",
                "选择 1 张手牌中拥有“Xros Heart”／“蓝色闪耀”特征的数码宝贝卡牌置于驯兽师下方",
        ),
        TAMER_PICK: PromptRef (
            "Choose 1 of your Tamers to place the card under",
                "カードを下に置く自分のテイマーを1体選ぶ",
                "選擇要將卡片置於其下面的我方馴獸師",
                "选择要将卡牌置于其下方的我方驯兽师",
        ),
    }
    bt19_002("BT19-002") {
        RETURN_GATE: PromptRef (
            "Return this Digimon with [Aqua] or [Sea Animal] in any of its traits to the bottom of the deck to return 1 of your opponent's Digimon of the returned Digimon's level or lower to the hand?",
                "特徴に「水棲」を含むこのデジモンをデッキの下に戻し、戻したデジモンのLv.以下の相手のデジモン1体を手札に戻す？",
                "將含有「水棲」特徵的此數碼寶貝放回卡組下面，將對方 1 隻 Lv.低於等於放回數碼寶貝 Lv.的數碼寶貝放回手牌？",
                "将特征中包含“水栖”的此数码宝贝放回到卡组最下方，将对方 1 只 Lv.数值不高于被放回数码宝贝 Lv.数值的数码宝贝放回到手牌中？",
        ),
        BOUNCE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon of the returned Digimon's level or lower to return to the hand",
                "手札に戻す、戻したデジモンのLv.以下の相手のデジモンを1体選ぶ",
                "選擇對方 1 隻 Lv.低於等於放回數碼寶貝 Lv.的數碼寶貝放回手牌",
                "选择对方 1 只 Lv.数值不高于被放回数码宝贝 Lv.数值的数码宝贝放回到手牌中",
        ),
    }
    bt19_003("BT19-003") {
        RETURN_PICK: PromptRef (
            "Choose 1 Option card with [Plug-In] in its name from your trash to return to your hand",
                "手札に戻す、名称に「プラグイン」を含むトラッシュのオプションカードを1枚選ぶ",
                "選擇我方廢卡區中 1 張名稱包含「外掛程式」的行動卡放回手牌",
                "选择我方废弃区中 1 张名称中包含“插件”的选项卡牌放回到手牌中",
        ),
    }
    bt19_006("BT19-006") {
        RETURN_PICK: PromptRef (
            "Choose 1 level 3 purple Digimon card from your trash to return to your hand",
                "手札に戻す、紫のLv.3のトラッシュのデジモンカードを1枚選ぶ",
                "選擇我方廢卡區中 1 張紫色 Lv.3數碼寶貝卡放回手牌",
                "选择我方废弃区中 1 张 Lv.3的紫色数码宝贝卡牌放回到手牌中",
        ),
    }
    bt19_008("BT19-008") {
        DIGIVOLVE_GATE: PromptRef (
            "Digivolve this Digimon into [OmniShoutmon] under your Tamer without paying the cost?",
                "このデジモンを自分のテイマーの下の「オメガシャウトモン」にコストを支払わずに進化させる？",
                "將此數碼寶貝不需耗費消耗值進化成我方馴獸師下面的「奧米加咆哮獸」？",
                "将此数码宝贝不支付费用进化成我方驯兽师下方的“奥米加高吼兽”？",
        ),
        DIGIVOLVE_PICK: PromptRef (
            "Choose the [OmniShoutmon] under your Tamer to digivolve this Digimon into",
                "進化先となる自分のテイマーの下の「オメガシャウトモン」1枚を選ぶ",
                "選擇要進化成的我方馴獸師下面 1 張「奧米加咆哮獸」",
                "选择要进化成的我方驯兽师下方 1 张“奥米加高吼兽”",
        ),
    }
    bt19_009("BT19-009") {
        PLAY_TAKATO_GATE: PromptRef (
            "Play 1 [Takato Matsuki] from your hand without paying the cost?",
                "手札から[松田啓人]を1枚コストを支払わずに登場させる？",
                "從我方手牌，不需耗費消耗值登場 1 張「松田啟人」？",
                "从我方手牌，不支付费用登场 1 张“松田启人”？",
        ),
    }
    bt19_010("BT19-010") {
        SAVE_PICK: PromptRef (
            "Choose up to 3 Digimon cards with the [Xros Heart] trait from this Digimon's digivolution cards to place under 1 of your Tamers",
                "自分のテイマー1体の下に置く、このデジモンの進化元から特徴に[クロスハート]を持つデジモンカードを3枚まで選ぶ",
                "從此數碼寶貝的進化元選擇至多3張擁有「Xros Heart」特徵的數碼寶貝卡，置於我方1隻馴獸師下面",
                "从此数码宝贝的进化源选择最多3张拥有“Xros Heart”特征的数码宝贝卡牌，置于我方1张驯兽师下方",
        ),
    }
    bt19_011("BT19-011") {
        DELETE_PICK: PromptRef (
            "Choose any number of your opponent's Digimon whose total DP is within the maximum to delete",
                "合計DPが最大値以下になるように相手のデジモンを好きな数選んで消滅させる",
                "選擇任意數量的對方數碼寶貝（合計 DP值在上限內）將其消滅",
                "选择任意数量的对方数码宝贝（总 DP 在上限内）将其消灭",
        ),
    }
    bt19_012("BT19-012") {
        DEBUFF_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to give -3000 DP for the turn",
                "このターンDPを-3000する相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝，這個回合 DP值-3000",
                "选择 1 只对方数码宝贝，本回合 DP-3000",
        ),
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with 3000 DP or less to delete",
                "DP3000以下の相手のデジモンを1体選んで消滅させる",
                "選擇要消滅的 1 隻 DP值3000以下的對方數碼寶貝",
                "选择要消灭的 1 只 DP不高于3000的对方数码宝贝",
        ),
        PLACE_GATE: PromptRef (
            "Place 1 Digimon card with the [Xros Heart] or [Blue Flare] trait from your hand or trash under one of your Tamers?",
                "自分の手札かトラッシュの特徴に[クロスハート]/[ブルーフレア]を持つデジモンカードを1枚、自分のテイマーの下に置く？",
                "將我方手牌或廢卡區中 1 張擁有「Xros Heart」或「Blue Flare」特徵的數碼寶貝卡放置在我方 1 隻馴獸師下面？",
                "将我方手牌或废弃区中 1 张拥有“Xros Heart”或“蓝色闪耀”特征的数码宝贝卡牌置于我方 1 张驯兽师的下方？",
        ),
        PLACE_PICK: PromptRef (
            "Choose the Digimon card with the [Xros Heart] or [Blue Flare] trait to place under one of your Tamers",
                "自分のテイマーの下に置く、特徴に[クロスハート]/[ブルーフレア]を持つデジモンカードを1枚選ぶ",
                "選擇要放置在我方馴獸師下面的擁有「Xros Heart」/「Blue Flare」特徵的數碼寶貝卡",
                "选择要置于我方驯兽师下方的拥有“Xros Heart”/“蓝色闪耀”特征的数码宝贝卡牌",
        ),
        PLACE_TAMER: PromptRef (
            "Choose the Tamer to place the card under",
                "カードを下に置く自分のテイマーを1体選ぶ",
                "選擇要將卡片放置在其下面的我方馴獸師",
                "选择要将卡牌置于其下方的我方驯兽师",
        ),
    }
