    ex9_046("EX9-046") {
        GROUP_ADD_NEGAMON: HeadingRef (
            "card with [Negamon] in its text",
                "「ネガーモン」の記述があるカード",
                "有記載「負面獸」的卡片",
                "记述有“负面兽”的卡牌",
        ),
        GROUP_ADD_ABBADOMON: HeadingRef (
            "Digimon card with [Abbadomon] in its name",
                "名称に「アバドモン」を含むデジモンカード",
                "名稱包含「亞巴頓獸」的數碼寶貝卡",
                "名称中包含“亚巴顿兽”的数码宝贝卡牌",
        ),
        ADD_TO_HAND: PromptRef (
            "Add 1 card with [Negamon] in its text and 1 Digimon card with [Abbadomon] in its name among the revealed cards to your hand",
                "オープンしたカードから[ネガーモン]の記述があるカード1枚と、名称に[アバドモン]を含むデジモンカード1枚を手札に加える",
                "從翻開的卡片中，選擇1張有記載「負面獸」的卡片和1張名稱包含「亞巴頓獸」的數碼寶貝卡加入手牌",
                "从翻开的卡牌中，选择1张记述有“负面兽”的卡牌和1张名称中包含“亚巴顿兽”的数码宝贝卡牌加入手牌",
        ),
    }
    ex9_047("EX9-047") {
        RETURN_GATE: PromptRef (
            "Return 1 Digimon card with [Negamon] in its text from your trash to your hand?",
                "トラッシュから[ネガーモン]の記述があるデジモンカードを1枚手札に戻す？",
                "將 1 張有記載「負面獸」的數碼寶貝卡從你的廢卡區放回手牌？",
                "将 1 张记述有“负面兽”的数码宝贝卡牌从你的废弃区放回到手牌中？",
        ),
        RETURN_PICK: PromptRef (
            "Choose 1 Digimon card with [Negamon] in its text in your trash to return to your hand",
                "手札に戻す、[ネガーモン]の記述があるデジモンカードをトラッシュから1枚選ぶ",
                "選擇要放回手牌的、你的廢卡區中有記載「負面獸」的數碼寶貝卡 1 張",
                "选择要放回到手牌中的、你的废弃区中记述有“负面兽”的数码宝贝卡牌 1 张",
        ),
    }
    ex9_048("EX9-048") {
        TRASH_GATE: PromptRef (
            "Trash 1 card with [Negamon] in its text from your hand to ＜Draw 2＞?",
                "自分の手札から「ネガーモン」の記述があるカード1枚を破棄して、≪2ドロー≫する？",
                "從我方手牌廢除1張有記載「負面獸」的卡片，並《2抽》？",
                "从我方手牌丢弃1张记述有“负面兽”的卡牌，并《抽2张卡》？",
        ),
        TRASH_PICK: PromptRef (
            "Choose 1 card with [Negamon] in its text from your hand to trash",
                "破棄する、自分の手札の「ネガーモン」の記述があるカード1枚を選ぶ",
                "選擇我方手牌中要廢除的1張有記載「負面獸」的卡片",
                "选择我方手牌中要丢弃的1张记述有“负面兽”的卡牌",
        ),
    }
    ex9_049("EX9-049") {
        PLACE_GATE: PromptRef (
            "Place 3 [Ver.3] trait Digimon cards from your trash face down as this Digimon's bottom digivolution cards, then it may digivolve into a [Ver.3] trait Digimon card in your hand or trash?",
                "自分のトラッシュから、特徴に「Ver.3」を持つデジモンカード3枚をこのデジモンの進化元の下に裏向きで置くことで、このデジモンを手札/トラッシュの特徴に「Ver.3」を持つデジモンカードに進化させる？",
                "從我方廢卡區中，將3張擁有「Ver.3」特徵的數碼寶貝卡背面朝上放置在此數碼寶貝的進化元下面，之後此數碼寶貝可以進化成我方手牌或廢卡區中擁有「Ver.3」特徵的數碼寶貝卡？",
                "从我方的废弃区中，将3张拥有“Ver.3”特征的数码宝贝卡牌正面朝下置于此数码宝贝的进化源最下方，此后可以将此数码宝贝进化成我方手牌或废弃区中拥有“Ver.3”特征的数码宝贝卡牌？",
        ),
        PLACE_PICK: PromptRef (
            "Choose 3 [Ver.3] trait Digimon cards from your trash to place face down as this Digimon's bottom digivolution cards",
                "自分のトラッシュから、このデジモンの進化元の下に裏向きで置く、特徴に「Ver.3」を持つデジモンカード3枚を選ぶ",
                "從我方廢卡區中，選擇3張擁有「Ver.3」特徵的數碼寶貝卡，背面朝上放置在此數碼寶貝的進化元下面",
                "从我方的废弃区中，选择3张拥有“Ver.3”特征的数码宝贝卡牌，正面朝下置于此数码宝贝的进化源最下方",
        ),
        DIGIVOLVE_PICK: PromptRef (
            "Choose the [Ver.3] trait Digimon card in your hand or trash to digivolve into",
                "進化先となる、手札/トラッシュの特徴「Ver.3」を持つデジモンカードを選ぶ",
                "選擇要進化成的、手牌/廢卡區中擁有「Ver.3」特徵的數碼寶貝卡",
                "选择要进化成的、手牌/废弃区中拥有“Ver.3”特征的数码宝贝卡牌",
        ),
    }
    ex9_050("EX9-050") {
        PLACE_GATE: PromptRef (
            "Place 3 [Ver.1] Digimon cards from your trash face down as this Digimon's bottom digivolution cards, then it may digivolve into a [Ver.1] Digimon card in the hand or trash?",
                "自分のトラッシュから特徴に「Ver.1」を持つデジモンカード3枚をこのデジモンの進化元の下に裏向きで置くことで、このデジモンを手札/トラッシュの特徴に「Ver.1」を持つデジモンカードに進化できる？",
                "從你的廢卡區將 3 張擁有「Ver.1」特徵的數碼寶貝卡背面朝上放置在此數碼寶貝的進化元下面，此數碼寶貝可以進化成手牌/廢卡區中擁有「Ver.1」特徵的數碼寶貝卡？",
                "从你的废弃区将 3 张拥有“Ver.1”特征的数码宝贝卡牌正面朝下置于此数码宝贝的进化源最下方，并可以将此数码宝贝进化成手牌/废弃区中拥有“Ver.1”特征的数码宝贝卡牌？",
        ),
        PLACE_PICK: PromptRef (
            "Choose 3 [Ver.1] Digimon cards in your trash to place face down as this Digimon's bottom digivolution cards",
                "このデジモンの進化元の下に裏向きで置く、自分のトラッシュの特徴に「Ver.1」を持つデジモンカードを3枚選ぶ",
                "選擇 3 張要背面朝上放置在此數碼寶貝的進化元下面的、你的廢卡區中擁有「Ver.1」特徵的數碼寶貝卡",
                "选择 3 张要正面朝下置于此数码宝贝的进化源最下方的、你的废弃区中拥有“Ver.1”特征的数码宝贝卡牌",
        ),
        DIGIVOLVE_PICK: PromptRef (
            "Choose the [Ver.1] trait Digimon card in your hand or trash to digivolve into",
                "進化先となる、手札/トラッシュの特徴「Ver.1」を持つデジモンカードを選ぶ",
                "選擇要進化成的、手牌/廢卡區中擁有「Ver.1」特徵的數碼寶貝卡",
                "选择要进化成的、手牌/废弃区中拥有“Ver.1”特征的数码宝贝卡牌",
        ),
    }
    ex9_051("EX9-051") {
        PLACE_DEDIGI_GATE: PromptRef (
            "Place 1 card in your hand face down as this Digimon's bottom digivolution card to ＜De-Digivolve 1＞ 1 of your opponent's Digimon?",
                "自分の手札1枚をこのデジモンの進化元の下に裏向きで置くことで、相手のデジモン1体を≪退化1≫する？",
                "將我方 1 張手牌背面朝上放置在此數碼寶貝的進化元下面，將對方 1 隻數碼寶貝《退化1》？",
                "将我方 1 张手牌正面朝下置于此数码宝贝的进化源最下方，并将对方的 1 只数码宝贝《退化1》？",
        ),
        DEDIGI_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to ＜De-Digivolve 1＞",
                "≪退化1≫する相手のデジモンを1体選ぶ",
                "選擇 1 隻要執行《退化1》的對方數碼寶貝",
                "选择 1 只要执行《退化1》的对方数码宝贝",
        ),
    }
    ex9_052("EX9-052") {
        PLACE_GATE: PromptRef (
            "Place 3 [Ver.5] trait Digimon cards from your trash face down as this Digimon's bottom digivolution cards, then it may digivolve into a [Ver.5] trait Digimon card in your hand or trash?",
                "自分のトラッシュから、特徴に「Ver.5」を持つデジモンカード3枚をこのデジモンの進化元の下に裏向きで置くことで、このデジモンを手札/トラッシュの特徴に「Ver.5」を持つデジモンカードに進化させる？",
                "從我方廢卡區中，將3張擁有「Ver.5」特徵的數碼寶貝卡背面朝上放置在此數碼寶貝的進化元下面，之後此數碼寶貝可以進化成我方手牌或廢卡區中擁有「Ver.5」特徵的數碼寶貝卡？",
                "从我方的废弃区中，将3张拥有“Ver.5”特征的数码宝贝卡牌正面朝下置于此数码宝贝的进化源最下方，此后可以将此数码宝贝进化成我方手牌或废弃区中拥有“Ver.5”特征的数码宝贝卡牌？",
        ),
        PLACE_PICK: PromptRef (
            "Choose 3 [Ver.5] trait Digimon cards from your trash to place face down as this Digimon's bottom digivolution cards",
                "自分のトラッシュから、このデジモンの進化元の下に裏向きで置く、特徴に「Ver.5」を持つデジモンカード3枚を選ぶ",
                "從我方廢卡區中，選擇3張擁有「Ver.5」特徵的數碼寶貝卡，背面朝上放置在此數碼寶貝的進化元下面",
                "从我方的废弃区中，选择3张拥有“Ver.5”特征的数码宝贝卡牌，正面朝下置于此数码宝贝的进化源最下方",
        ),
        DIGIVOLVE_PICK: PromptRef (
            "Choose the [Ver.5] trait Digimon card in your hand or trash to digivolve into",
                "進化先となる、手札/トラッシュの特徴「Ver.5」を持つデジモンカードを選ぶ",
                "選擇要進化成的、手牌/廢卡區中擁有「Ver.5」特徵的數碼寶貝卡",
                "选择要进化成的、手牌/废弃区中拥有“Ver.5”特征的数码宝贝卡牌",
        ),
        DEDIGI_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to ＜De-Digivolve 1＞",
                "≪退化1≫させる相手のデジモンを1体選ぶ",
                "選擇 1 隻要執行《退化1》的對方數碼寶貝",
                "选择 1 只要执行《退化1》的对方数码宝贝",
        ),
    }
    ex9_053("EX9-053") {
        PLAY_FREE_GATE: PromptRef (
            "You may play 1 [DM] trait card among the revealed cards without paying the cost, with a play cost of 4 or lower plus 1 for each of this Digimon's face-down digivolution cards",
                "オープンしたカードから、特徴に「DM」を持つ登場コスト4以下のカード1枚をコストを支払わずに登場できる（このデジモンの裏向きの進化元1枚ごとに、登場コスト上限+1）",
                "可從已翻開的卡片中不需耗費消耗值登場 1 張擁有「DM」特徵且登場消耗值 4 以下的卡片（此數碼寶貝每有 1 張背面朝上的進化元卡，登場消耗值上限 +1）",
                "可以不支付费用登场已翻开的卡牌中 1 张拥有“DM”特征且登场费用不高于 4 的卡牌（此数码宝贝每持有 1 张正面朝下的进化源，登场费用上限 +1）",
        ),
        DEDIGI_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to ＜De-Digivolve 1＞",
                "≪退化1≫する相手のデジモンを1体選ぶ",
                "選擇 1 隻要執行《退化1》的對方數碼寶貝",
                "选择 1 只要执行《退化1》的对方数码宝贝",
        ),
    }
    ex9_054("EX9-054") {
        DEDIG_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to ＜De-Digivolve 1＞",
                "≪退化1≫する相手のデジモンを1体選ぶ",
                "選擇要進行《退化1》的 1 隻對方數碼寶貝",
                "选择要进行《退化1》的 1 只对方数码宝贝",
        ),
        PLAY_GATE: PromptRef (
            "Play 1 Digimon card with [Negamon] in its text from your hand without paying the cost (level 4 or lower; increase this level limit by 1 for every 2 [Negamon] in your trash or your Digimon's digivolution cards)?",
                "自分の手札から「ネガーモン」の記述があるLv.4以下のデジモンカード1枚をコストを支払わずに登場させる？自分のトラッシュか自分のデジモンの進化元にある「ネガーモン」2枚ごとに、このLv.上限+1。",
                "從我方手牌不需耗費消耗值登場1張有記載「負面獸」Lv.4以下的數碼寶貝卡片？我方廢卡區或我方數碼寶貝的進化元中每有2張「負面獸」，此Lv.上限+1。",
                "从我方手牌不支付费用登场1张记述有“负面兽”且等级不高于Lv.4的数码宝贝卡牌？我方废弃区或我方数码宝贝的进化源中每有2张“负面兽”，此Lv.数值上限+1。",
        ),
        PLAY_PICK: PromptRef (
            "Choose 1 Digimon card with [Negamon] in its text from your hand to play without paying the cost (level 4 or lower; increase the limit by 1 for every 2 [Negamon] in your trash or your Digimon's digivolution cards)",
                "自分の手札から、コストを支払わずに登場させる「ネガーモン」の記述があるLv.4以下のデジモンカード1枚を選ぶ（自分のトラッシュかデジモンの進化元の「ネガーモン」2枚ごとにLv.上限+1）",
                "選擇我方手牌中1張有記載「負面獸」Lv.4以下的數碼寶貝卡片，不需耗費消耗值登場（我方廢卡區或我方數碼寶貝的進化元中每有2張「負面獸」，Lv.上限+1）",
                "选择我方手牌中1张记述有“负面兽”且等级不高于Lv.4的数码宝贝卡牌，不支付费用登场（我方废弃区或我方数码宝贝的进化源中每有2张“负面兽”，Lv.数值上限+1）",
        ),
    }
    ex9_055("EX9-055") {
        BREEDING_GATE: PromptRef (
            "Play 1 [Abbadomon Core] from your hand or trash to your empty breeding area without paying the cost?",
                "自分の手札かトラッシュから、「アバドモンコア」1枚を空いている自分の育成エリアにコストを支払わずに登場させる？",
                "從我方手牌或廢卡區中，將1張「亞巴頓獸核心」不需耗費消耗值登場到我方育成區空位？",
                "从我方的手牌或废弃区中，不支付费用将1张“亚巴顿兽 核心”登场到我方空闲的养成区中？",
        ),
        PLACE_GATE: PromptRef (
            "Place 1 level 6 or lower Digimon card with [Negamon] in its text from your trash as this Digimon's top digivolution card to delete 1 of your opponent's Digimon with the same level as the placed card?",
                "自分のトラッシュから、「ネガーモン」の記述があるLv.6以下のデジモンカード1枚をこのデジモンの進化元の上に置くことで、置いたカードと同じLv.の相手のデジモン1体を消滅させる？",
                "從我方廢卡區中，將1張有記載「負面獸」且Lv.6以下的數碼寶貝卡放置在此數碼寶貝的進化元上面，消滅對方1隻Lv.和放置的卡片相同的數碼寶貝？",
                "从我方的废弃区中，将1张记述有“负面兽”且等级不高于Lv.6的数码宝贝卡牌置于此数码宝贝的进化源最上方，消灭对方1只与被放置的卡牌相同Lv.数值的数码宝贝？",
        ),
        PLACE_PICK: PromptRef (
            "Choose 1 level 6 or lower Digimon card with [Negamon] in its text from your trash to place as this Digimon's top digivolution card",
                "自分のトラッシュから、このデジモンの進化元の上に置く、「ネガーモン」の記述があるLv.6以下のデジモンカード1枚を選ぶ",
                "從我方廢卡區中，選擇1張有記載「負面獸」且Lv.6以下的數碼寶貝卡，放置在此數碼寶貝的進化元上面",
                "从我方的废弃区中，选择1张记述有“负面兽”且等级不高于Lv.6的数码宝贝卡牌，置于此数码宝贝的进化源最上方",
        ),
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with the same level as the placed card to delete",
                "置いたカードと同じLv.の相手のデジモンを1体選んで消滅させる",
                "選擇對方1隻Lv.和放置的卡片相同的數碼寶貝消滅",
                "选择对方1只与被放置的卡牌相同Lv.数值的数码宝贝消灭",
        ),
    }
    ex9_056("EX9-056") {
        PLACE_PICK: PromptRef (
            "Choose 1 Digimon with 8000 DP or lower to place as the bottom security card (cost)",
                "コストとしてセキュリティの下に置く、DP8000以下のデジモンを1体選ぶ",
                "選擇 1 隻 DP值 8000 以下的數碼寶貝作為費用放置在安全區下面",
                "选择 1 只 DP 不高于 8000 的数码宝贝作为费用置于安防区最下方",
        ),
        PLACE_SECURITY_GATE: PromptRef (
            "Place 1 Digimon with 8000 DP or lower as the bottom security card to trash your opponent's top security card?",
                "DP8000以下のデジモン1体をセキュリティの下に置くことで、相手のセキュリティを上から1枚破棄する？",
                "將 1 隻 DP 值 8000 以下的數碼寶貝放置在安全區下面，從對方安全區最上面廢除 1 張卡片？",
                "将 1 只 DP 不高于 8000 的数码宝贝置于安防区最下方，并丢弃对方安防区最上方的 1 张卡牌？",
        ),
        KEEP_GATE: PromptRef (
            "Trash your top security card so all of your [Ver.3] trait Digimon that would leave the battle area do not leave?",
                "自分のセキュリティを上から1枚破棄して、バトルエリアを離れようとしている特徴に「Ver.3」を持つ自分のデジモンすべてを離れさせない？",
                "從我方安全區最上面廢除 1 張卡片，使即將離開戰鬥區的我方擁有「Ver.3」特徵的所有數碼寶貝不會離開？",
                "丢弃我方安防区最上方的 1 张卡牌，使将要离开战斗区的我方拥有“Ver.3”特征的所有数码宝贝不会离开？",
        ),
    }
    ex9_057("EX9-057") {
        MOVE_GATE: PromptRef (
            "Return 4 [Negamon] from your trash or your Digimon's digivolution cards to the bottom of the Digi-Egg deck to move this Digimon to the battle area?",
                "自分のトラッシュか自分のデジモンの進化元から「ネガーモン」4枚をデジタマデッキの下に戻し、このデジモンをバトルエリアに移動させる？",
                "從我方廢卡區或我方數碼寶貝的進化元中，將合計4張「負面獸」放回數碼蛋卡組下面，將此數碼寶貝移動到戰鬥區？",
                "从我方废弃区或我方数码宝贝的进化源中，将合计4张“负面兽”放回到数码蛋卡组最下方，将此数码宝贝移动到战斗区？",
        ),
        PLACE_GATE: PromptRef (
            "Place 3 level 6 or lower Digimon cards with [Negamon] in their texts from your trash as this Digimon's top digivolution cards to delete all of your opponent's lowest level Digimon?",
                "自分のトラッシュから「ネガーモン」の記述があるLv.6以下のデジモンカード3枚をこのデジモンの進化元の上に置き、最もLv.の低い相手のデジモン全てを消滅させる？",
                "從我方廢卡區將3張有記載「負面獸」Lv.6以下的數碼寶貝卡片放置在此數碼寶貝的進化元上面，消滅對方全數Lv.最低的數碼寶貝？",
                "从我方废弃区将3张记述有“负面兽”且等级不高于Lv.6的数码宝贝卡牌置于此数码宝贝的进化源最上方，消灭对方所有Lv.数值最低的数码宝贝？",
        ),
        PLACE_PICK: PromptRef (
            "Choose 3 level 6 or lower Digimon cards with [Negamon] in their texts from your trash to place as this Digimon's top digivolution cards",
                "このデジモンの進化元の上に置く、自分のトラッシュの「ネガーモン」の記述があるLv.6以下のデジモンカード3枚を選ぶ",
                "選擇我方廢卡區中要放置在此數碼寶貝進化元上面的3張有記載「負面獸」Lv.6以下的數碼寶貝卡片",
                "选择我方废弃区中要置于此数码宝贝进化源最上方的3张记述有“负面兽”且等级不高于Lv.6的数码宝贝卡牌",
        ),
        MOVE_PICK: PromptRef (
            "Choose 4 [Negamon] from your trash or your Digimon's digivolution cards to return to the bottom of the Digi-Egg deck",
                "自分のトラッシュか自分のデジモンの進化元から、デジタマデッキの下に戻す「ネガーモン」4枚を選ぶ",
                "選擇我方廢卡區或我方數碼寶貝進化元中合計4張「負面獸」，放回數碼蛋卡組下面",
                "选择我方废弃区或我方数码宝贝进化源中合计4张“负面兽”，放回到数码蛋卡组最下方",
        ),
    }
    ex9_058("EX9-058") {
        GROUP_VERX_CARD: HeadingRef (
            "card with the [Ver.5] trait",
                "特徴に「Ver.5」を持つカード",
                "擁有「Ver.5」特徵的卡片",
                "拥有“Ver.5”特征的卡牌",
        ),
    }
    ex9_059("EX9-059") {
        PLACE_DELETE_GATE: PromptRef (
            "Place 1 card in your hand face down as this Digimon's bottom digivolution card to delete 1 of your opponent's level 4 or lower Digimon?",
                "自分の手札1枚をこのデジモンの進化元の下に裏向きで置くことで、Lv.4以下の相手のデジモン1体を消滅させる？",
                "將我方 1 張手牌背面朝上放置在此數碼寶貝的進化元下面，消滅對方 1 隻 Lv.4 以下的數碼寶貝？",
                "将我方 1 张手牌正面朝下置于此数码宝贝的进化源最下方，并消灭对方 1 只等级不高于 Lv.4 的数码宝贝？",
        ),
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's level 4 or lower Digimon to delete",
                "消滅する相手のLv.4以下のデジモンを1体選ぶ",
                "選擇 1 隻要消滅的對方 Lv.4 以下的數碼寶貝",
                "选择 1 只要消灭的对方等级不高于 Lv.4 的数码宝贝",
        ),
    }
    ex9_060("EX9-060") {
        PLACE_DRAW_GATE: PromptRef (
            "Place 1 card in your hand face down as this Digimon's bottom digivolution card to ＜Draw 1＞?",
                "自分の手札1枚をこのデジモンの進化元の下に裏向きで置くことで、≪1ドロー≫する？",
                "將我方 1 張手牌背面朝上放置在此數碼寶貝的進化元下面，並《1抽》？",
                "将我方 1 张手牌正面朝下置于此数码宝贝的进化源最下方，并《抽1张卡》？",
        ),
        ON_DELETION_PICK: PromptRef (
            "Choose 1 of your opponent's level 4 or lower Digimon to delete",
                "消滅させる相手のLv.4以下のデジモンを1体選ぶ",
                "選擇 1 隻要消滅的對方 Lv.4 以下的數碼寶貝",
                "选择 1 只要消灭的对方 等级不高于Lv.4的数码宝贝",
        ),
    }
    ex9_061("EX9-061") {
        PLACE_DELETE_GATE: PromptRef (
            "Place your deck's top card face down as this Digimon's bottom digivolution card to delete 1 of your opponent's level 3 or lower Digimon (+1 to the level maximum for every 2 face-down digivolution cards)?",
                "自分のデッキの上から1枚をこのデジモンの進化元の下に裏向きで置くことで、Lv.3以下の相手のデジモン1体を消滅させる？（このデジモンの裏向きの進化元2枚ごとに、この効果のLv.上限+1）",
                "從我方卡組上面將 1 張卡片背面朝上放置在此數碼寶貝的進化元下面，消滅對方 1 隻 Lv.3 以下的數碼寶貝？（此數碼寶貝每有 2 張背面朝上的進化元卡，此效果的 Lv. 上限 +1）",
                "将我方卡组最上方的 1 张卡牌正面朝下置于此数码宝贝的进化源最下方，并消灭对方 1 只等级不高于 Lv.3 的数码宝贝？（此数码宝贝每持有 2 张正面朝下的进化源，此效果的 Lv. 数值上限 +1）",
        ),
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon within the level maximum to delete",
                "消滅させる、Lv.上限以下の相手のデジモンを1体選ぶ",
                "選擇對方1隻Lv.未超過此效果上限的數碼寶貝消滅",
                "选择对方1只等级未超过此效果上限的数码宝贝消灭",
        ),
    }
    ex9_062("EX9-062") {
        RETURN_PICK: PromptRef (
            "Choose 1 [DM] trait Digimon card in your trash to return to your hand",
                "手札に戻す、特徴に[DM]を持つデジモンカードをトラッシュから1枚選ぶ",
                "選擇要放回手牌的、你的廢卡區中擁有「DM」特徵的數碼寶貝卡 1 張",
                "选择要放回到手牌中的、你的废弃区中拥有“DM”特征的数码宝贝卡牌 1 张",
        ),
        PLAY_GATE: PromptRef (
            "Play 1 level 4 or lower [DM] trait Digimon card from your trash without paying the cost?",
                "自分のトラッシュから、特徴に「DM」を持つLv.4以下のデジモンカード1枚をコストを支払わずに登場させる？",
                "從你的廢卡區不需耗費消耗值登場 1 張擁有「DM」特徵 Lv.4 以下的數碼寶貝卡？",
                "从你的废弃区不支付费用登场 1 张拥有“DM”特征且等级不高于 Lv.4 的数码宝贝卡牌？",
        ),
    }
    ex9_063("EX9-063") {
        PLAY_GATE: PromptRef (
            "Trash the bottom card among this Digimon's face-down digivolution cards? Then, you may play 1 Digimon card with the [DM] trait and a play cost of 4 or less from your trash without paying the cost.",
                "このデジモンの裏向きの進化元を下から1枚破棄する？その後、自分のトラッシュから、特徴に「DM」を持つ登場コスト4以下のデジモンカード1枚をコストを支払わずに登場できる。",
                "從此數碼寶貝背面朝上的進化元中廢除最下面的1張卡片？之後，可從我方廢卡區不需耗費消耗值登場1張擁有「DM」特徵、登場消耗值4以下的數碼寶貝卡片。",
                "从此数码宝贝正面朝下的进化源中丢弃最下方的1张卡牌？此后，可以从我方废弃区不支付费用登场1张拥有“DM”特征且登场费用不高于4的数码宝贝卡牌。",
        ),
        PLAY_PICK: PromptRef (
            "Choose 1 Digimon card with the [DM] trait and a play cost of 4 or less from your trash to play without paying the cost",
                "自分のトラッシュから、コストを支払わずに登場させる、特徴に「DM」を持つ登場コスト4以下のデジモンカード1枚を選ぶ",
                "選擇我方廢卡區中要不需耗費消耗值登場的1張擁有「DM」特徵、登場消耗值4以下的數碼寶貝卡片",
                "选择我方废弃区中要不支付费用登场的1张拥有“DM”特征且登场费用不高于4的数码宝贝卡牌",
        ),
    }
    ex9_064("EX9-064") {
        REDUCE_GATE: PromptRef (
            "Trash 1 [Cyborg] or [Ver.4] trait card from your hand to reduce this card's play cost by 2?",
                "自分の手札から特徴に「サイボーグ型」または「Ver.4」を持つカードを1枚破棄し、このカードの登場コストを2減らす？",
                "從我方手牌中，廢除1張擁有「生化型」或「Ver.4」特徵的卡片，使這張卡片耗費的登場消耗值-2？",
                "从我方的手牌中，丢弃1张拥有“改造型”或“Ver.4”特征的卡牌，使此卡牌需支付的登场费用-2？",
        ),
        REDUCE_PICK: PromptRef (
            "Choose 1 [Cyborg] or [Ver.4] trait card in your hand to trash (cost)",
                "コストとして破棄する、特徴に「サイボーグ型」または「Ver.4」を持つ手札のカードを1枚選ぶ",
                "選擇我方手牌中1張擁有「生化型」或「Ver.4」特徵的卡片廢除（代價）",
                "选择我方手牌中1张拥有“改造型”或“Ver.4”特征的卡牌丢弃（代价）",
        ),
        DELETE_PICK: PromptRef (
            "Choose 2 of your opponent's Digimon within the play-cost maximum to delete",
                "登場コスト上限以下の相手のデジモンを2体選んで消滅させる",
                "選擇對方2隻登場消耗值未超過此效果上限的數碼寶貝消滅",
                "选择对方2只登场费用未超过此效果上限的数码宝贝消灭",
        ),
        PLACE_DELETE_GATE: PromptRef (
            "Place 1 Digimon card from your trash face down as this Digimon's bottom digivolution card to delete 2 of your opponent's play cost 4 or lower Digimon (+1 to the maximum per face-down digivolution card)?",
                "自分のトラッシュから、デジモンカード1枚をこのデジモンの進化元の下に裏向きで置くことで、登場コスト4以下の相手のデジモン2体を消滅させる？（このデジモンの裏向きの進化元1枚ごとに、この効果の登場コスト上限+1）",
                "從我方廢卡區中，將 1 張數碼寶貝卡背面朝上放置在此數碼寶貝的進化元下面，消滅對方 2 隻登場消耗值 4 以下的數碼寶貝？（此數碼寶貝每有 1 張背面朝上的進化元卡，此效果的登場消耗值上限 +1）",
                "从我方的废弃区中，将 1 张数码宝贝卡牌正面朝下置于此数码宝贝的进化源最下方，并消灭对方 2 只登场费用不高于 4 的数码宝贝？（此数码宝贝每持有 1 张正面朝下的进化源，此效果的登场费用上限 +1）",
        ),
        INH_UNSUSPEND_GATE: PromptRef (
            "Unsuspend this Digimon to delete 1 of your Digimon with the lowest level?",
                "このデジモンをアクティブにすることで、最もLv.の低い自分のデジモン1体を消滅させる？",
                "將此數碼寶貝置為活動狀態，並消滅我方 1 隻 Lv. 最低的數碼寶貝？",
                "将此数码宝贝转换为活跃状态，并消灭我方 1 只 Lv. 数值最低的数码宝贝？",
        ),
        INH_DELETE: PromptRef (
            "Choose 1 of your Digimon with the lowest level to delete",
                "消滅させる、最もLv.の低い自分のデジモンを1体選ぶ",
                "選擇我方1隻Lv.最低的數碼寶貝消滅",
                "选择我方1只Lv.数值最低的数码宝贝消灭",
        ),
    }
    ex9_065("EX9-065") {
        PLAY_TRASH_GATE: PromptRef (
            "Play 1 level 4 or lower [DM] trait Digimon card from your trash without paying the cost?",
                "自分のトラッシュから、特徴に「DM」を持つLv.4以下のデジモンカード1枚をコストを支払わずに登場させる？",
                "從你的廢卡區不需耗費消耗值登場 1 張擁有「DM」特徵 Lv.4 以下的數碼寶貝卡？",
                "从你的废弃区不支付费用登场 1 张拥有“DM”特征且等级不高于 Lv.4 的数码宝贝卡牌？",
        ),
    }
    ex9_066("EX9-066") {
        RETURN_PICK: PromptRef (
            "Choose 1 Digimon card with [Greymon], [Garurumon] or [Omnimon] in its name from your trash to return to the hand",
                "自分のトラッシュから、手札に戻す名称に「グレイモン」か「ガルルモン」か「オメガモン」を含むデジモンカード1枚を選ぶ",
                "選擇我方廢卡區中要放回手牌的1張名稱包含「暴龍獸」或「加魯魯獸」或「奧米加獸」的數碼寶貝卡片",
                "选择我方废弃区中要放回到手牌中的1张名称中包含“暴龙兽”或“加鲁鲁兽”或“奥米加兽”的数码宝贝卡牌",
        ),
        SUSPEND_GATE: PromptRef (
            "Suspend this Tamer? Gain 1 memory if you have a Digimon with [Greymon] in its name. Then, gain 1 memory if you have a Digimon with [Garurumon] in its name.",
                "このテイマーをレストさせる？名称に「グレイモン」を含む自分のデジモンがいるならメモリー+1。その後、名称に「ガルルモン」を含む自分のデジモンがいるならメモリー+1。",
                "使此馴獸師休息？若場上存在我方名稱包含「暴龍獸」的數碼寶貝，記憶體+1。之後，若場上存在我方名稱包含「加魯魯獸」的數碼寶貝，記憶體+1。",
                "将此驯兽师转换为休息状态？若我方场上存在名称中包含“暴龙兽”的数码宝贝，则内存值+1。此后，若我方场上存在名称中包含“加鲁鲁兽”的数码宝贝，则内存值+1。",
        ),
    }
    ex9_067("EX9-067") {
        GROUP_ADD_PUPPET_LIB: HeadingRef (
            "card with the [Puppet] or [LIBERATOR] trait",
                "特徴に「パペット型」/「リベレイター」を持つカード",
                "擁有「玩偶型」/「界放者」特徵的卡片",
                "拥有“玩偶型”/“界放者”特征的卡牌",
        ),
        REVEAL_ADD: PromptRef (
            "Add 1 revealed [Puppet]/[LIBERATOR]-trait card to your hand (the rest go to the deck bottom)",
                "オープンしたカードから[パペット型]/[リベレイター]のカード1枚を手札に加える（残りはデッキの下）",
                "從翻開的卡片中，將1張擁有「玩偶型」或「界放者」特徵的卡片加入手牌（其餘卡片放回卡組下面）",
                "从翻开的卡牌中，将1张拥有“玩偶型”或“界放者”特征的卡牌加入手牌（剩余的卡牌放回到卡组最下方）",
        ),
        PLAY_GATE: PromptRef (
            "Return this Tamer to the bottom of the deck to play 1 [Arisa Kinosaki] or 1 [Puppet] trait Digimon card from your hand with the play cost reduced by 3?",
                "このテイマーをデッキの下に戻すことで、自分の手札から、「城之崎有紗」か特徴に「パペット型」を持つデジモンカード1枚を支払う登場コスト-3で登場させる？",
                "將此馴獸師放回卡組下面，從我方手牌中，將1張「城之崎有紗」或擁有「玩偶型」特徵的數碼寶貝卡耗費登場消耗值-3登場？",
                "将此驯兽师放回到卡组最下方，从我方的手牌中，以需支付的登场费用-3登场1张“城之崎有纱”或1张拥有“玩偶型”特征的数码宝贝卡牌？",
        ),
        PLAY_PICK: PromptRef (
            "Choose 1 [Arisa Kinosaki] or 1 [Puppet] trait Digimon card from your hand to play with the play cost reduced by 3",
                "自分の手札から、支払う登場コスト-3で登場させる「城之崎有紗」か特徴に「パペット型」を持つデジモンカード1枚を選ぶ",
                "從我方手牌中，選擇1張「城之崎有紗」或擁有「玩偶型」特徵的數碼寶貝卡，耗費登場消耗值-3登場",
                "从我方的手牌中，选择1张“城之崎有纱”或1张拥有“玩偶型”特征的数码宝贝卡牌，以需支付的登场费用-3登场",
        ),
    }
    ex9_068("EX9-068") {
        PLAYED_HOST_PICK: PromptRef (
            "Choose 1 of your played Digimon with play cost 7 or higher and the [Cyborg], [Machine] or [DM] trait to place 1 card from your hand face down as its bottom digivolution card",
                "自分の手札1枚を進化元の下に裏向きで置く、登場した特徴に「サイボーグ型」/「マシーン型」/「DM」を持つ登場コスト7以上の自分のデジモン1体を選ぶ",
                "選擇 1 隻登場的我方擁有「生化型」/「機械型」/「DM」特徵且登場消耗值 7 以上的數碼寶貝，將我方 1 張手牌背面朝上放置在其進化元下面",
                "选择 1 只登场的我方拥有“改造型”/“机械型”/“DM”特征且登场费用为 7 或更高的数码宝贝，将我方 1 张手牌正面朝下置于其进化源最下方",
        ),
        SUSPEND_GATE: PromptRef (
            "Suspend this Tamer to ＜Draw 1＞ and gain 1 memory, then you may place 1 card from your hand face down as one of the qualifying played Digimon's bottom digivolution cards?",
                "このテイマーをレストさせることで、≪1ドロー≫し、メモリー+1。その後、自分の手札1枚を登場した条件を満たすデジモン1体の進化元の下に裏向きで置ける？",
                "使此馴獸師休息，《1抽》、記憶體+1。之後，可將我方 1 張手牌背面朝上放置在登場且符合條件的 1 隻數碼寶貝的進化元下面？",
                "将此驯兽师转换为休息状态，并《抽1张卡》，且内存值+1。此后，可以将我方 1 张手牌正面朝下置于登场且符合条件的 1 只数码宝贝的进化源最下方？",
        ),
    }
    ex9_069("EX9-069") {
        PLACE_GATE: PromptRef (
            "Place 1 card from your hand face down as the bottom digivolution card of 1 of your Digimon with the [DM] trait?",
                "自分の手札1枚を特徴に「DM」を持つ自分のデジモンの進化元の下に裏向きで置く？",
                "將我方1張手牌背面朝上放置在我方擁有「DM」特徵的數碼寶貝進化元最下面？",
                "将我方1张手牌正面朝下置于我方拥有“DM”特征的数码宝贝进化源最下方？",
        ),
        PLACE_HOST: PromptRef (
            "Choose 1 of your Digimon with the [DM] trait to place the card under as its bottom face-down digivolution card",
                "裏向きのカードを進化元の下に置く、特徴に「DM」を持つ自分のデジモン1体を選ぶ",
                "選擇我方1隻擁有「DM」特徵的數碼寶貝，將卡片背面朝上放置在其進化元最下面",
                "选择我方1只拥有“DM”特征的数码宝贝，将卡牌正面朝下置于其进化源最下方",
        ),
        SUSPEND_GATE: PromptRef (
            "Suspend this Tamer to gain 1 memory (then ＜Draw 1＞ if you have 7 or fewer cards in hand)?",
                "このテイマーをレストさせることで、メモリー+1する？（手札が7枚以下なら≪1ドロー≫）",
                "使此馴獸師休息以增加 1 記憶體？（我方手牌7張以下則 《1抽》）",
                "将此驯兽师转换为休息状态，并使内存值+1？（我方持有的手牌不多于7张则 《抽1张卡》）",
        ),
    }
    ex9_070("EX9-070") {
        DELAY_GATE: PromptRef (
            "Trash this Option card and place 1 card from your hand face down as 1 of your [DM] trait Digimon's bottom digivolution cards to let that Digimon digivolve into a [DM] trait Digimon card in your hand with the digivolution cost reduced by 2?",
                "このオプションカードを破棄し、自分の手札1枚を特徴に「DM」を持つ自分のデジモンの進化元の下に裏向きで置くことで、そのデジモンを手札の特徴に「DM」を持つデジモンカードに支払う進化コスト-2で進化させる？",
                "廢除這張行動卡，將我方1張手牌背面朝上放置在我方1隻擁有「DM」特徵的數碼寶貝進化元下面，讓該數碼寶貝耗費進化消耗值-2進化成我方手牌中擁有「DM」特徵的數碼寶貝卡？",
                "丢弃此选项卡牌，将我方1张手牌正面朝下置于我方1只拥有“DM”特征的数码宝贝进化源最下方，使该数码宝贝以需支付的进化费用-2进化成我方手牌中拥有“DM”特征的数码宝贝卡牌？",
        ),
        PLACE_HOST: PromptRef (
            "Choose 1 of your [DM] trait Digimon to place 1 card from your hand face down as its bottom digivolution card",
                "自分の手札1枚を進化元の下に裏向きで置く、特徴に「DM」を持つ自分のデジモン1体を選ぶ",
                "選擇我方1隻擁有「DM」特徵的數碼寶貝，將我方1張手牌背面朝上放置在其進化元下面",
                "选择我方1只拥有“DM”特征的数码宝贝，将我方1张手牌正面朝下置于其进化源最下方",
        ),
        PLACE_CARD: PromptRef (
            "Choose 1 card in your hand to place face down as the chosen Digimon's bottom digivolution card",
                "選んだデジモンの進化元の下に裏向きで置く、自分の手札のカード1枚を選ぶ",
                "選擇我方1張手牌，背面朝上放置在選擇的數碼寶貝進化元下面",
                "选择我方1张手牌，正面朝下置于所选数码宝贝的进化源最下方",
        ),
        DIGIVOLVE_TARGET: PromptRef (
            "Choose the [DM] trait Digimon card in your hand to digivolve into with the digivolution cost reduced by 2",
                "支払う進化コスト-2で進化先となる、手札の特徴に「DM」を持つデジモンカードを選ぶ",
                "選擇我方手牌中擁有「DM」特徵的數碼寶貝卡，耗費進化消耗值-2進化成該卡",
                "选择我方手牌中拥有“DM”特征的数码宝贝卡牌，以需支付的进化费用-2进化成该卡牌",
        ),
    }
    ex9_071("EX9-071") {
        DELAY_GATE: PromptRef (
            "Trash [Protein] in your battle area and 2 bottom face-down digivolution cards from 1 of your [DM] trait Digimon to unsuspend that Digimon?",
                "バトルエリアの「プロテイン」と、特徴に「DM」を持つ自分のデジモン1体の裏向きの進化元を下から2枚破棄して、そのデジモンをアクティブにする？",
                "廢除戰鬥區的「蛋白質」，並從下面廢除我方1隻擁有「DM」特徵的數碼寶貝的背面朝上進化元卡2張，將該數碼寶貝置為活動狀態？",
                "丢弃战斗区的“蛋白质”，并丢弃我方1只拥有“DM”特征的数码宝贝最下方的2张正面朝下的进化源，将该数码宝贝转换为活跃状态？",
        ),
        UNSUSPEND_HOST: PromptRef (
            "Choose your [DM] trait Digimon to trash its bottom 2 face-down digivolution cards and unsuspend it",
                "自分の特徴に「DM」を持つデジモンを1体選び、その裏向きの進化元を下から2枚破棄してアクティブにする",
                "選擇我方 1 隻擁有「DM」特徵的數碼寶貝，從下面廢除其背面朝上進化元卡 2 張，並將該數碼寶貝置為活動狀態",
                "选择我方 1 只拥有“DM”特征的数码宝贝，丢弃其最下方的 2 张正面朝下的进化源，并将该数码宝贝转换为活跃状态",
        ),
    }
    ex9_072("EX9-072") {
        PLAY_GATE: PromptRef (
            "Play 1 card with the [DM] trait and a play cost of 5 or less from your hand or trash without paying the cost?",
                "自分の手札かトラッシュから、特徴に「DM」を持つ登場コスト5以下のカード1枚をコストを支払わずに登場させる？",
                "從我方手牌或廢卡區不需耗費消耗值登場1張擁有「DM」特徵、登場消耗值5以下的卡片？",
                "从我方手牌或废弃区不支付费用登场1张拥有“DM”特征且登场费用不高于5的卡牌？",
        ),
    }
    ex9_073("EX9-073") {
        COPY_GATE: PromptRef (
            "Place 1 level 5 [Cyborg] or [Ver.5] trait card from your hand or trash as this Digimon's top digivolution card to activate 1 of the placed card's [On Play] effects as this Digimon's effect?",
                "自分の手札かトラッシュから、特徴に「サイボーグ型」か「Ver.5」を持つLv.5のカード1枚をこのデジモンの進化元の上に置くことで、置いたカードの【登場時】効果1つをこのデジモンの効果として発揮する？",
                "從我方手牌或廢卡區中，將1張擁有「生化型」或「Ver.5」特徵且Lv.5的卡片放置在此數碼寶貝的進化元上面，將該卡片的1項【登場時】效果作為此數碼寶貝的效果發揮？",
                "从我方的手牌或废弃区中，将1张拥有“改造型”或“Ver.5”特征的Lv.5卡牌置于此数码宝贝的进化源最上方，将该卡牌的1个【登场时】效果作为此数码宝贝的效果发动？",
        ),
        COPY_PICK: PromptRef (
            "Choose 1 level 5 [Cyborg] or [Ver.5] trait card from your hand or trash to place as this Digimon's top digivolution card",
                "自分の手札かトラッシュから、このデジモンの進化元の上に置く、特徴に「サイボーグ型」か「Ver.5」を持つLv.5のカード1枚を選ぶ",
                "從我方手牌或廢卡區中，選擇1張擁有「生化型」或「Ver.5」特徵且Lv.5的卡片，放置在此數碼寶貝的進化元上面",
                "从我方的手牌或废弃区中，选择1张拥有“改造型”或“Ver.5”特征的Lv.5卡牌，置于此数码宝贝的进化源最上方",
        ),
        LEAVE_GATE: PromptRef (
            "Trash the bottom 2 of this Digimon's face-down or [Cyborg] trait digivolution cards so it doesn't leave the battle area?",
                "このデジモンの進化元から、特徴に「サイボーグ型」を持つか裏向きのカードを下から2枚破棄することで、バトルエリアを離れないようにする？",
                "從此數碼寶貝的進化元下面，廢除2張擁有「生化型」特徵或背面朝上的卡片，使其不會離開戰鬥區？",
                "从此数码宝贝的进化源中，丢弃拥有“改造型”特征或正面朝下的卡牌中最下方的2张卡牌，使其不会离开战斗区？",
        ),
        LEAVE_PICK: PromptRef (
            "Trash the bottom 2 of this Digimon's face-down or [Cyborg] trait digivolution cards (cost)",
                "このデジモンの進化元から、特徴に「サイボーグ型」を持つか裏向きのカードを下から2枚破棄する（コスト）",
                "從此數碼寶貝的進化元下面，廢除2張擁有「生化型」特徵或背面朝上的卡片（代價）",
                "从此数码宝贝的进化源中，丢弃拥有“改造型”特征或正面朝下的卡牌中最下方的2张卡牌（代价）",
        ),
    }
    ex9_074("EX9-074") {
        PLACE_PICK: PromptRef (
            "Choose 1 level 4 or lower [DM] trait Digimon card in your trash to place as this Digimon's top digivolution card",
                "このデジモンの進化元の上に置く、自分のトラッシュの特徴に「DM」を持つLv.4以下のデジモンカード1枚を選ぶ",
                "選擇你的廢卡區中 1 張擁有「DM」特徵 Lv.4 以下的數碼寶貝卡，放置在此數碼寶貝的進化元上面",
                "选择你的废弃区中 1 张拥有“DM”特征且等级不高于 Lv.4 的数码宝贝卡牌，置于此数码宝贝的进化源最上方",
        ),
        DELETE_ONE: PromptRef (
            "Choose 1 of your opponent's Digimon (same colour as this Digimon's digivolution cards) to delete",
                "消滅する相手のデジモン（このデジモンの進化元と同じ色）1体を選ぶ",
                "選擇要消滅的對方數碼寶貝 1 隻（與此數碼寶貝進化元同色）",
                "选择要消灭的对方数码宝贝 1 只（与此数码宝贝进化源同色）",
        ),
        DELETE_PER_COLOR: PromptRef (
            "Choose 1 of your opponent's Digimon of this colour to delete",
                "この色の相手のデジモン1体を消滅する",
                "選擇要消滅的此色對方數碼寶貝 1 隻",
                "选择要消灭的此色对方数码宝贝 1 只",
        ),
    }
    st1_08("ST1-08") {
        BUFF_PROMPT: PromptRef (
            "Choose 1 of your Digimon to get +3000 DP for the turn",
                "このターンの間、DPを+3000する自分のデジモン1体を選ぶ",
                "選擇我方1隻數碼寶貝，使其此回合內DP值+3000",
                "选择我方1只数码宝贝，使其本回合中DP+3000",
        ),
    }
    st1_13("ST1-13") {
        BUFF_PROMPT: PromptRef (
            "Choose 1 of your Digimon to get +3000 DP for the turn",
                "このターンの間、DPを+3000する自分のデジモン1体を選ぶ",
                "選擇我方1隻數碼寶貝，此回合內使其DP值+3000",
                "选择我方1只数码宝贝，本回合中使其DP+3000",
        ),
    }
    st1_15("ST1-15") {
        DELETE_PROMPT: PromptRef (
            "Choose up to 2 of your opponent's Digimon with 4000 DP or less to delete",
                "消滅させるDP4000以下の相手のデジモンを2体まで選ぶ",
                "選擇要消滅的對方至多2隻DP值4000以下的數碼寶貝",
                "选择要消灭的对方最多2只DP不高于4000的数码宝贝",
        ),
    }
    st1_16("ST1-16") {
        DELETE_PROMPT: PromptRef (
            "Choose 1 of your opponent's Digimon to delete",
                "消滅させる相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝消滅",
                "选择 1 只对方数码宝贝消灭",
        ),
    }
    st10_04("ST10-04") {
        GROUP_YELLOW_DIGIMON: HeadingRef (
            "yellow Digimon card",
                "黄のデジモンカード",
                "黃色數碼寶貝卡",
                "黄色数码宝贝卡牌",
        ),
        GROUP_PURPLE_DIGIMON: HeadingRef (
            "purple Digimon card",
                "紫のデジモンカード",
                "紫色數碼寶貝卡",
                "紫色数码宝贝卡牌",
        ),
        ADD_YELLOW: PromptRef (
            "Add 1 yellow Digimon card among those revealed to your hand",
                "オープンしたカードから黄のデジモンカード1枚を手札に加える",
                "將翻開的卡片中1張黃色數碼寶貝卡加入手牌",
                "将翻开的卡牌中1张黄色数码宝贝卡牌加入手牌",
        ),
        ADD_PURPLE: PromptRef (
            "Add 1 purple Digimon card among those revealed to your hand",
                "オープンしたカードから紫のデジモンカード1枚を手札に加える",
                "將翻開的卡片中1張紫色數碼寶貝卡加入手牌",
                "将翻开的卡牌中1张紫色数码宝贝卡牌加入手牌",
        ),
    }
    st10_05("ST10-05") {
        GRANT_SEC_MINUS2: PromptRef (
            "Choose 1 of your opponent's Digimon to give ＜Security Attack -2＞ until the end of your opponent's next turn",
                "次の相手のターン終了時まで≪セキュリティアタック-2≫を与える相手のデジモン1体を選ぶ",
                "選擇對方1隻數碼寶貝，在下一個對方回合結束前造成《安全區攻擊-2》",
                "选择对方1只数码宝贝，直到下个对方的回合结束时为止给与《安防攻击-2》效果",
        ),
    }
    st10_06("ST10-06") {
        TRASH_TO_SEC: PromptRef (
            "Choose 1 yellow or purple Digimon card from your trash to place on top of your security stack face down",
                "自分のトラッシュから、自分のセキュリティの上に裏向きで置く黄か紫のデジモンカード1枚を選ぶ",
                "選擇我方廢卡區中1張黃色或紫色數碼寶貝卡片，背面朝上放置在我方安全區上面",
                "选择我方废弃区中1张黄色或紫色数码宝贝卡牌，正面朝下置于我方安防区最上方",
        ),
        SEARCH_SECURITY: PromptRef (
            "Play 1 level 5 or lower Digimon card from your inspected security stack without paying its memory cost?",
                "確認した自分のセキュリティの中から、Lv.5以下のデジモンカード1枚をコストを支払わずに登場させる？",
                "從已確認的我方安全區中，使1張Lv.5以下的數碼寶貝卡片不需耗費消耗值登場？",
                "从已确认的我方安防区中，不支付费用登场1张等级不高于Lv.5的数码宝贝卡牌？",
        ),
        PLAY_FROM_SEC: PromptRef (
            "Choose 1 level 5 or lower Digimon card from your inspected security stack to play without paying its memory cost",
                "確認した自分のセキュリティの中から、コストを支払わずに登場させるLv.5以下のデジモンカード1枚を選ぶ",
                "選擇已確認的我方安全區中1張Lv.5以下的數碼寶貝卡片，不需耗費消耗值登場",
                "选择已确认的我方安防区中1张等级不高于Lv.5的数码宝贝卡牌，不支付费用登场",
        ),
        DELETE_BY_LEVEL: PromptRef (
            "Choose 1 of your opponent's Digimon whose level is less than or equal to the played Digimon's level to delete",
                "消滅させる、登場したデジモンのLv.以下の相手のデジモン1体を選ぶ",
                "選擇要消滅的對方1隻Lv.在登場數碼寶貝Lv.以下的數碼寶貝",
                "选择要消灭的对方1只等级不高于登场数码宝贝的数码宝贝",
        ),
    }
    st10_09("ST10-09") {
        RETURN_PURPLE_LE5: PromptRef (
            "Return 1 purple level 5 or lower Digimon card from your trash to your hand",
                "自分のトラッシュから紫のLv.5以下のデジモンカード1枚を手札に戻す",
                "將我方廢卡區中1張紫色Lv.5以下的數碼寶貝卡片放回手牌",
                "将我方废弃区中1张等级不高于Lv.5的紫色数码宝贝卡牌放回到手牌中",
        ),
    }
    st10_11("ST10-11") {
        DELETE_LV3: PromptRef (
            "Delete 1 of your opponent's level 3 Digimon",
                "Lv.3の相手のデジモン1体を消滅させる",
                "消滅對方1隻Lv.3的數碼寶貝",
                "消灭对方1只Lv.3的数码宝贝",
        ),
    }
    st10_12("ST10-12") {
        GROUP_YELLOW_ANGEL: HeadingRef (
            "yellow card", "黄のカード", "黃色卡片", "黄色卡牌",
        ),
        GROUP_PURPLE_ANGEL: HeadingRef (
            "purple card", "紫のカード", "紫色卡片", "紫色卡牌",
        ),
        TRASH_TO_REVEAL: PromptRef (
            "Trash 1 card from your hand to reveal the top 3 cards of your deck?",
                "自分の手札を1枚破棄して、自分のデッキの上から3枚オープンする？",
                "廢除我方1張手牌，並從我方卡組最上面翻開3張卡片？",
                "丢弃我方1张手牌，并翻开我方卡组最上方的3张卡牌？",
        ),
        PICK_HAND_TO_TRASH: PromptRef (
            "Choose 1 card from your hand to trash",
                "自分の手札から破棄するカード1枚を選ぶ",
                "選擇要廢除的我方1張手牌",
                "选择要丢弃的我方1张手牌",
        ),
        ADD_YELLOW_ANGEL: PromptRef (
            "Add 1 revealed yellow card with [Angel], [Archangel], or [Fallen Angel] in its traits to your hand",
                "特徴に「天使型」か「大天使型」か「堕天使型」を持つ黄のカード1枚を手札に加える",
                "將 1 張擁有「天使型」或「大天使型」或「墮天使型」特徵的黃色卡片加入手牌",
                "将 1 张拥有“天使型”或“大天使型”或“堕天使型”特征的黄色卡牌加入手牌",
        ),
        ADD_PURPLE_ANGEL: PromptRef (
            "Add 1 revealed purple card with [Angel], [Archangel], or [Fallen Angel] in its traits to your hand",
                "特徴に「天使型」か「大天使型」か「堕天使型」を持つ紫のカード1枚を手札に加える",
                "將 1 張擁有「天使型」或「大天使型」或「墮天使型」特徵的紫色卡片加入手牌",
                "将 1 张拥有“天使型”或“大天使型”或“堕天使型”特征的紫色卡牌加入手牌",
        ),
    }
    st10_14("ST10-14") {
        PICK_TARGET: PromptRef (
            "Choose 1 of your opponent's Digimon to place face down into their security stack",
                "相手のデジモン1体を選び、相手のセキュリティに裏向きで置く",
                "選擇對方1隻數碼寶貝，背面朝上放置在對方安全區",
                "选择对方1只数码宝贝，正面朝下置于对方安防区",
        ),
        PICK_POSITION: PromptRef (
            "Place it at the top or bottom of your opponent's security stack?",
                "相手のセキュリティの上か下に置く？",
                "放置在對方安全區上面或下面？",
                "置于对方安防区最上方或最下方？",
        ),
        MODE_SEC_TOP: PromptRef (
            "Top of your opponent's security stack",
                "相手のセキュリティの上",
                "對方安全區上面",
                "对方安防区最上方",
        ),
        MODE_SEC_BOTTOM: PromptRef (
            "Bottom of your opponent's security stack",
                "相手のセキュリティの下",
                "對方安全區下面",
                "对方安防区最下方",
        ),
    }
    st12_08("ST12-08") {
        PLAY_SISTERMON: PromptRef (
            "You may play 1 Digimon card with [Sistermon] in its name from your hand or trash without paying the cost.",
                "自分の手札かトラッシュから名称に「シスタモン」を含むデジモンカード1枚をコストを支払わずに登場できる。",
                "從我方手牌或廢卡區中，1張名稱包含「修女獸」的數碼寶貝卡可不需耗費消耗值登場。",
                "可以从我方手牌或废弃区中，不支付费用登场1张名称中包含“修女兽”的数码宝贝卡牌。",
        ),
    }
    st12_10("ST12-10") {
        PLAY_SISTERMON_FROM_HAND: PromptRef (
            "Play 1 Digimon card with [Sistermon] in its name from your hand without paying its memory cost?",
                "自分の手札から、名称に「シスタモン」を含むデジモンカード1枚をコストを支払わずに登場させる？",
                "從我方手牌中，選擇1張名稱包含「修女獸」的數碼寶貝卡，不需耗費消耗值登場？",
                "从我方的手牌中，选择1张名称中包含“修女兽”的数码宝贝卡牌，不支付费用登场？",
        ),
    }
    st12_11("ST12-11") {
        PLAY_FROM_TRASH: PromptRef (
            "You may play 1 [Huckmon] or 1 Digimon card with [Sistermon] in its name from your trash without paying the cost.",
                "自分のトラッシュから「ハックモン」か名称に「シスタモン」を含むデジモンカード1枚をコストを支払わずに登場できる。",
                "從我方廢卡區中，1張「哈克獸」或名稱包含「修女獸」的數碼寶貝卡可不需耗費消耗值登場。",
                "可以从我方废弃区中，不支付费用登场1张“哈克兽”或名称中包含“修女兽”的数码宝贝卡牌。",
        ),
        DE_DIGIVOLVE: PromptRef (
            "Choose up to 2 of your opponent's Digimon to ＜De-Digivolve 1＞",
                "相手のデジモンを2体まで選び、≪退化1≫を行う",
                "選擇對方至多2隻數碼寶貝《退化1》",
                "选择最多2只对方的数码宝贝执行《退化1》",
        ),
    }
    st12_12("ST12-12") {
        TRASH_FOR_DRAW: PromptRef (
            "Choose 1 card from your hand to trash (then draw 2)",
                "自分の手札から破棄するカード1枚を選ぶ（その後≪2ドロー≫）",
                "選擇要廢除的我方1張手牌（之後《2抽》）",
                "选择要丢弃的我方1张手牌（此后《抽2张卡》）",
        ),
    }
    st12_14("ST12-14") {
        PICK_DP_TARGET: PromptRef (
            "Choose 1 of your Digimon to give +2000 DP for the turn",
                "このターンの間、DP+2000する自分のデジモン1体を選ぶ",
                "選擇我方1隻數碼寶貝，使其此回合內DP值+2000",
                "选择我方1只数码宝贝，使其本回合中DP+2000",
        ),
        PICK_PIERCING_TARGET: PromptRef (
            "Choose 1 of your Digimon to give ＜Piercing＞ for the turn",
                "このターンの間≪貫通≫を得る自分のデジモン1体を選ぶ",
                "選擇我方1隻數碼寶貝，使其在這個回合獲得《貫通》",
                "选择我方1只数码宝贝，使其本回合中获得《贯通》",
        ),
    }
