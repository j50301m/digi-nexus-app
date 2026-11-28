    st20_11("ST20-11") {
        PROTECT_PICK_PROMPT: PromptRef (
            "Choose 1 of your Digimon for every 2 colors your Tamers have; your opponent's Digimon's effects won't affect them until the end of your opponent's turn",
                "自分のテイマーの色2色ごとに、相手のターン終了まで相手のデジモンの効果を受けなくなる自分のデジモン1体を選ぶ",
                "我方馴獸師每有2種顏色，選擇我方1隻數碼寶貝，在對方回合結束前，其不受對方數碼寶貝的效果影響",
                "我方驯兽师每有2种颜色，选择我方1只数码宝贝，直到对方的回合结束为止，其不受到对方数码宝贝的效果影响",
        ),
        DELETE_LOWEST_DP_PROMPT: PromptRef (
            "Choose 1 of your opponent's lowest DP Digimon to delete",
                "DPがもっとも低い相手のデジモンを1体選んで消滅させる",
                "選擇要消滅的對方1隻DP值最低的數碼寶貝",
                "选择要消灭的对方1只DP最低的数码宝贝",
        ),
    }
    st20_12("ST20-12") {
        SUSPEND_GATE: PromptRef (
            "Suspend [Sora Takenouchi & Kari Kamiya] to reduce the play cost by 1?",
                "「武之内空＆八神ヒカリ」をレストさせて、支払う登場コスト-1？",
                "使「武之內空＆八神嘉兒」休息，耗費登場消耗值-1？",
                "将「武之内空＆八神光」转换为休息状态，使支付的登场费用 -1？",
        ),
    }
    st20_13("ST20-13") {
        SUSPEND_GATE: PromptRef (
            "Suspend [Tai Kamiya & Izzy Izumi] to reduce the play cost by 1?",
                "「八神太一＆泉光子郎」をレストさせて、支払う登場コストを-1する？",
                "使「八神太一＆泉光子郎」休息，使需耗費的登場消耗值-1？",
                "将“八神太一＆泉光子郎”转换为休息状态，使需支付的登场费用-1？",
        ),
    }
    st20_14("ST20-14") {
        DELAY_GATE: PromptRef (
            "Trash [Our Courage United] to play 1 level 5 or lower Digimon card with the [ADVENTURE] trait from your hand without paying the cost?",
                "「勇気をひとつに」を破棄して、自分の手札から特徴に「アドベンチャー」を持つLv.5以下のデジモンカード1枚をコストを支払わずに登場させる？",
                "廢除「凝聚勇氣」，從我方手牌中，使1張擁有「大冒險」特徵的Lv.5以下數碼寶貝卡片不需耗費消耗值登場？",
                "丢弃“勇气的团结”，从我方手牌中，不支付费用登场1张拥有“大冒险”特征且等级不高于Lv.5的数码宝贝卡牌？",
        ),
        DELAY_PICK: PromptRef (
            "Choose 1 level 5 or lower Digimon card with the [ADVENTURE] trait from your hand to play without paying the cost",
                "自分の手札から、コストを支払わずに登場させる、特徴に「アドベンチャー」を持つLv.5以下のデジモンカード1枚を選ぶ",
                "選擇我方手牌中1張擁有「大冒險」特徵的Lv.5以下數碼寶貝卡片，不需耗費消耗值登場",
                "选择我方手牌中1张拥有“大冒险”特征且等级不高于Lv.5的数码宝贝卡牌，不支付费用登场",
        ),
    }
    st20_15("ST20-15") {
        TAMER_GATE: PromptRef (
            "Play 1 Tamer card from your hand without paying the cost?",
                "自分の手札から、テイマーカード1枚をコストを支払わずに登場させる？",
                "從我方手牌中，選擇1張馴獸師卡，不需耗費消耗值登場？",
                "从手牌不支付费用登场 1 张驯兽师卡牌？",
        ),
    }
    st21_01("ST21-01") {
        RETURN_GATE: PromptRef (
            "Return 1 Digimon card with the [ADVENTURE] trait from your trash to the hand?",
                "自分のトラッシュから特徴に「アドベンチャー」を持つデジモンカード1枚を手札に戻す？",
                "將我方廢卡區中1張擁有「大冒險」特徵的數碼寶貝卡片放回手牌？",
                "将我方废弃区中1张拥有“大冒险”特征的数码宝贝卡牌放回到手牌中？",
        ),
        RETURN_PICK: PromptRef (
            "Choose 1 Digimon card with the [ADVENTURE] trait from your trash to return to your hand",
                "自分のトラッシュから手札に戻す、特徴に「アドベンチャー」を持つデジモンカード1枚を選ぶ",
                "選擇我方廢卡區中1張擁有「大冒險」特徵的數碼寶貝卡片，放回手牌",
                "选择我方废弃区中1张拥有“大冒险”特征的数码宝贝卡牌，放回到手牌中",
        ),
    }
    st21_03("ST21-03") {
        TRASH_TARGET: PromptRef (
            "Choose 1 of your opponent's Digimon to trash its top 2 digivolution cards",
                "進化元を上から2枚破棄する相手のデジモンを1体選ぶ",
                "選擇對方1隻數碼寶貝，從最上面廢除其進化元卡2張",
                "选择对方1只数码宝贝，丢弃其最上方的2张进化源",
        ),
        RESTRICT_TARGET: PromptRef (
            "Choose 1 of your opponent's Digimon with no digivolution cards — it can't attack or block until the end of their turn",
                "相手のターン終了まで、アタックとブロックができなくなる進化元を持たない相手のデジモンを1体選ぶ",
                "選擇對方1隻未持有進化元的數碼寶貝，在對方回合結束前使其無法攻擊和格擋",
                "选择对方1只没有进化源的数码宝贝，直到对方的回合结束为止使其无法进行攻击和阻挡",
        ),
    }
    st21_04("ST21-04") {
        TRASH_TARGET: PromptRef (
            "Choose 1 of your opponent's Digimon whose digivolution cards will be trashed (1 per 2 colors of your Tamers)",
                "進化元を破棄する相手のデジモン1体を選ぶ（自分のテイマーの色2色ごとに1枚）",
                "選擇要廢除進化元卡片的對方1隻數碼寶貝（我方馴獸師每有2種顏色，廢除1張）",
                "选择要丢弃进化源的对方1只数码宝贝（我方驯兽师每有2种颜色，丢弃1张）",
        ),
        BOUNCE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with 1 or fewer digivolution cards to return to the hand",
                "手札に戻す進化元枚数1枚以下の相手のデジモンを1体選ぶ",
                "選擇對方1隻進化元卡片張數在1張以下的數碼寶貝，放回手牌",
                "选择对方1只进化源张数不多于1张的数码宝贝，放回到其手牌中",
        ),
    }
    st21_05("ST21-05") {
        PLAY_TAMER_GATE: PromptRef (
            "Play 1 Tamer card with the [ADVENTURE] trait from your hand without paying the cost?",
                "自分の手札から、特徴に「アドベンチャー」を持つテイマーカード1枚をコストを支払わずに登場させる？",
                "從我方手牌中，使1張擁有「大冒險」特徵的馴獸師卡片不需耗費消耗值登場？",
                "从我方手牌中，不支付费用登场1张拥有“大冒险”特征的驯兽师卡牌？",
        ),
        DEBUFF_TARGET: PromptRef (
            "Choose 1 of your opponent's Digimon to get -2000 DP for the turn",
                "ターン終了まで、DP-2000する相手のデジモンを1体選ぶ",
                "選擇對方1隻數碼寶貝，在回合結束前，其DP值-2000",
                "选择对方1只数码宝贝，直到回合结束为止，其DP-2000",
        ),
    }
    st21_06("ST21-06") {
        PLACE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon within this effect's DP maximum (6000, +2000 for every 2 colors your Tamers have) to place face down as the top card of its owner's security stack",
                "この効果のDP上限以下（6000、自分のテイマーの色2色ごとに+2000）の相手のデジモン1体を選び、セキュリティの上に裏向きで置く",
                "選擇對方1隻DP值在此效果上限以下的數碼寶貝（6000，我方馴獸師每有2種顏色則+2000），背面朝上放置在其安全區上面",
                "选择对方1只DP不高于此效果上限的数码宝贝（6000，我方的驯兽师每有2种颜色则+2000），背面朝上置于其安防区最上方",
        ),
    }
    st21_07("ST21-07") {
        TRASH_ADV_GATE: PromptRef (
            "Trash 1 card with the [ADVENTURE] trait from your hand to draw 2 cards?",
                "自分の手札から特徴に「アドベンチャー」を持つカード1枚を破棄して、≪2ドロー≫する？",
                "從我方手牌中廢除1張擁有「大冒險」特徵的卡片，並《2抽》？",
                "从我方手牌中丢弃1张拥有“大冒险”特征的卡牌，并《抽2张卡》？",
        ),
        TRASH_ADV_PICK: PromptRef (
            "Choose 1 card with the [ADVENTURE] trait in your hand to trash",
                "自分の手札から破棄する、特徴に「アドベンチャー」を持つカード1枚を選ぶ",
                "選擇要廢除的我方手牌中1張擁有「大冒險」特徵的卡片",
                "选择要丢弃的我方手牌中1张拥有“大冒险”特征的卡牌",
        ),
    }
    st21_08("ST21-08") {
        FREE_DIGIVOLVE_GATE: PromptRef (
            "Digivolve this Digimon into a Digimon card with the [ADVENTURE] trait in your hand without paying the cost?",
                "このデジモンを自分の手札の特徴に「アドベンチャー」を持つデジモンカードにコストを支払わずに進化させる？",
                "使此數碼寶貝不需耗費消耗值，進化成我方手牌中擁有「大冒險」特徵的數碼寶貝卡片？",
                "将此数码宝贝不支付费用进化成我方手牌中拥有“大冒险”特征的数码宝贝卡牌？",
        ),
        FREE_DIGIVOLVE_PICK: PromptRef (
            "Choose 1 Digimon card with the [ADVENTURE] trait in your hand for this Digimon to digivolve into without paying the cost",
                "自分の手札から、このデジモンをコストを支払わずに進化させる、特徴に「アドベンチャー」を持つデジモンカード1枚を選ぶ",
                "選擇我方手牌中1張擁有「大冒險」特徵的數碼寶貝卡片，使此數碼寶貝不需耗費消耗值進化成該卡片",
                "选择我方手牌中1张拥有“大冒险”特征的数码宝贝卡牌，使此数码宝贝不支付费用进化成该卡牌",
        ),
    }
    st21_09("ST21-09") {
        BOTTOM_PICK: PromptRef (
            "Choose your opponent's suspended Digimon to return to the bottom of the deck (1 per 2 colors of your Tamers)",
                "デッキの下に戻すレスト状態の相手のデジモンを選ぶ（自分のテイマーの色2色ごとに1体）",
                "選擇要放回卡組下面的對方休息狀態的數碼寶貝（我方馴獸師每有2種顏色，放回1隻）",
                "选择要放回到其卡组最下方的对方休息状态的数码宝贝（我方的驯兽师每有2种颜色，放回1只）",
        ),
    }
    st21_11("ST21-11") {
        BOUNCE_PROMPT: PromptRef (
            "Choose 1 of your opponent's Digimon at or under the level maximum to return to the bottom of the deck (base maximum: level 4; add 1 per 2 colors of your Tamers)",
                "デッキの下に戻す、Lv.上限以下の相手のデジモン1体を選ぶ（上限はLv.4、自分のテイマーの色2色ごとに上限+1）",
                "選擇對方1隻Lv.在上限以下的數碼寶貝，放回卡組下面（上限為Lv.4，我方馴獸師每有2種顏色，上限+1）",
                "选择对方1只等级不高于Lv.上限的数码宝贝，放回到其卡组最下方（上限为Lv.4，我方驯兽师每有2种颜色，上限+1）",
        ),
        TRASH_PLAY_GATE: PromptRef (
            "Play 1 level 4 or lower Digimon card from your trash without paying the cost?",
                "自分のトラッシュから、Lv.4以下のデジモンカード1枚をコストを支払わずに登場させる？",
                "從我方廢卡區中，使1張Lv.4以下的數碼寶貝卡片不需耗費消耗值登場？",
                "从我方废弃区中，不支付费用登场1张等级不高于Lv.4的数码宝贝卡牌？",
        ),
    }
    st21_12("ST21-12") {
        SUSPEND_GATE: PromptRef (
            "Suspend [Joe Kido & Mimi Tachikawa] to reduce the play cost by 1?",
                "「城戸丈＆太刀川ミミ」をレストさせて、支払う登場コスト-1？",
                "使「城戶丈＆太刀川美美」休息，耗費登場消耗值-1？",
                "将「城户丈＆太刀川美美」转换为休息状态，使支付的登场费用 -1？",
        ),
    }
    st21_13("ST21-13") {
        SUSPEND_GATE: PromptRef (
            "Suspend [Matt Ishida & T.K. Takaishi] to reduce the play cost by 1?",
                "「石田ヤマト＆高石タケル」をレストさせて、支払う登場コストを-1する？",
                "使「石田大和＆高石岳」休息，使需耗費的登場消耗值-1？",
                "将“石田大和＆高石岳”转换为休息状态，使需支付的登场费用-1？",
        ),
    }
    st21_14("ST21-14") {
        ADD_PICK: PromptRef (
            "Choose 1 revealed card with the [ADVENTURE] trait to add to your hand",
                "オープンしたカードから、手札に加える特徴に「アドベンチャー」を持つカード1枚を選ぶ",
                "選擇 1 張擁有「大冒險」特徵的卡片加入手牌",
                "选择 1 张拥有“大冒险”特征的卡牌加入手牌",
        ),
        DELAY_GATE: PromptRef (
            "Trash [Believe in Our Friendship] in your battle area to gain 2 memory?",
                "自分のバトルエリアの「友情を信じて」を破棄して、メモリー+2する？",
                "廢除我方戰鬥區的「相信友情」，記憶體+2？",
                "丢弃我方战斗区的“友情的信赖”，内存值+2？",
        ),
    }
    st21_15("ST21-15") {
        LV3_GATE: PromptRef (
            "Play 1 level 3 Digimon card from your trash without paying the cost?",
                "自分のトラッシュから、Lv.3のデジモンカード1枚をコストを支払わずに登場させる？",
                "從我方廢卡區中，選擇1張Lv.3數碼寶貝卡，不需耗費消耗值登場？",
                "从废弃区不支付费用登场 1 张 Lv.3 数码宝贝卡牌？",
        ),
    }
    st22_01("ST22-01") {
        DIGIVOLVE_GATE: PromptRef (
            "Digivolve this Digimon into a Digimon card with [Kyubimon], [Taomon] or [Sakuyamon] in its name in your hand with the digivolution cost reduced by 3?",
                "このデジモンを自分の手札の名称に「キュウビモン」/「タオモン」/「サクヤモン」を含むデジモンカードに、支払う進化コスト-3で進化させる？",
                "將此數碼寶貝以需耗費的進化消耗值-3，進化成我方手牌中名稱含有「九尾狐獸」/「祭師獸」/「沙古牙獸」的數碼寶貝卡片？",
                "将此数码宝贝以需支付的进化费用-3，进化成我方手牌中名称中包含“九尾兽”/“道士兽”/“咲耶兽”的数码宝贝卡牌？",
        ),
        DIGIVOLVE_PICK: PromptRef (
            "Choose 1 Digimon card with [Kyubimon], [Taomon] or [Sakuyamon] in its name in your hand for this Digimon to digivolve into (digivolution cost reduced by 3)",
                "このデジモンを支払う進化コスト-3で進化させる、自分の手札の名称に「キュウビモン」/「タオモン」/「サクヤモン」を含むデジモンカード1枚を選ぶ",
                "選擇我方手牌中1張名稱含有「九尾狐獸」/「祭師獸」/「沙古牙獸」的數碼寶貝卡片，使此數碼寶貝以需耗費的進化消耗值-3進化成該卡片",
                "选择我方手牌中1张名称中包含“九尾兽”/“道士兽”/“咲耶兽”的数码宝贝卡牌，使此数码宝贝以需支付的进化费用-3进化成该卡牌",
        ),
    }
    st22_02("ST22-02") {
        RECALL_GATE: PromptRef (
            "Trash 1 card in your hand to return 1 Option card with the [Onmyōjutsu] or [Plug-In] trait from your trash to the hand?",
                "自分の手札1枚を破棄して、自分のトラッシュから特徴に「陰陽術」/「プラグイン」を持つオプションカード1枚を手札に戻す？",
                "廢除我方1張手牌，將我方廢卡區中1張擁有「陰陽術」/「外掛程式」特徵的行動卡放回手牌？",
                "丢弃我方1张手牌，将我方废弃区中1张拥有“阴阳术”/“插件”特征的选项卡牌放回到手牌中？",
        ),
        TRASH_PICK: PromptRef (
            "Choose 1 card in your hand to trash",
                "破棄する自分の手札1枚を選ぶ",
                "選擇要廢除的我方1張手牌",
                "选择要丢弃的我方1张手牌",
        ),
        RETURN_PICK: PromptRef (
            "Choose 1 Option card with the [Onmyōjutsu] or [Plug-In] trait in your trash to return to the hand",
                "自分のトラッシュから手札に戻す、特徴に「陰陽術」/「プラグイン」を持つオプションカード1枚を選ぶ",
                "選擇我方廢卡區中1張擁有「陰陽術」/「外掛程式」特徵的行動卡，放回手牌",
                "选择我方废弃区中1张拥有“阴阳术”/“插件”特征的选项卡牌，放回到手牌中",
        ),
    }
    st22_03("ST22-03") {
        ADD_PICK: PromptRef (
            "Choose 1 card with [Renamon], [Kyubimon], [Taomon], [Sakuyamon] or [Rika Nonaka] in its name or the [Onmyōjutsu] or [Plug-In] trait to add to your hand",
                "手札に加える名称に「レナモン」/「キュウビモン」/「タオモン」/「サクヤモン」/「牧野留姫」を含むか特徴に「陰陽術」/「プラグイン」を持つカードを1枚選ぶ",
                "選擇要加入手牌的 1 張名稱包含「妖狐獸」/「九尾狐獸」/「祭師獸」/「沙古牙獸」/「牧野留姬」或擁有「陰陽術」/「外掛程式」特徵的卡",
                "选择要加入手牌的 1 张名称中包含“狐狸兽”/“九尾兽”/“道士兽”/“咲耶兽”/“牧野留姫”或拥有“阴阳术”/“插件”特征的卡牌",
        ),
    }
    st22_04("ST22-04") {
        TARGET_PROMPT: PromptRef (
            "Choose 1 of your opponent's Digimon: until their turn ends, it can't activate [When Digivolving] effects and gets -3000 DP",
                "相手のターン終了まで、【進化時】効果を発揮せず、DP-3000する相手のデジモン1体を選ぶ",
                "選擇對方1隻數碼寶貝：在對方回合結束前，其不會發揮【進化時】效果，DP值-3000",
                "选择对方1只数码宝贝：直到对方的回合结束为止，其不发动【进化时】效果，DP-3000",
        ),
        OPTION_GATE: PromptRef (
            "Use 1 Option card with the [Onmyōjutsu] or [Plug-In] trait from your hand or under your Tamers without paying the cost?",
                "自分の手札かテイマーの下から、特徴に「陰陽術」/「プラグイン」を持つオプションカード1枚をコストを支払わずに使用する？",
                "從我方手牌中或我方馴獸師下面，使1張擁有「陰陽術」/「外掛程式」特徵的行動卡不需耗費消耗值使用？",
                "从我方手牌中或我方驯兽师下方，不支付费用使用1张拥有“阴阳术”/“插件”特征的选项卡牌？",
        ),
        OPTION_PICK: PromptRef (
            "Choose 1 Option card with the [Onmyōjutsu] or [Plug-In] trait from your hand or under your Tamers to use without paying the cost",
                "自分の手札かテイマーの下から、コストを支払わずに使用する、特徴に「陰陽術」/「プラグイン」を持つオプションカード1枚を選ぶ",
                "選擇我方手牌中或我方馴獸師下面1張擁有「陰陽術」/「外掛程式」特徵的行動卡，不需耗費消耗值使用",
                "选择我方手牌中或我方驯兽师下方1张拥有“阴阳术”/“插件”特征的选项卡牌，不支付费用使用",
        ),
        UNSUSPEND_GATE: PromptRef (
            "Trash your top security card to unsuspend 1 of your Digimon with [Sakuyamon] in its name?",
                "自分のセキュリティを上から1枚破棄して、名称に「サクヤモン」を含む自分のデジモン1体をアクティブにする？",
                "從我方安全區最上面廢除1張卡片，將我方1隻名稱含有「沙古牙獸」的數碼寶貝置為活動狀態？",
                "丢弃我方安防区最上方的1张卡牌，将我方1只名称中包含“咲耶兽”的数码宝贝转换为活跃状态？",
        ),
        UNSUSPEND_PICK: PromptRef (
            "Choose 1 of your Digimon with [Sakuyamon] in its name to unsuspend",
                "アクティブにする、名称に「サクヤモン」を含む自分のデジモンを1体選ぶ",
                "選擇我方1隻名稱含有「沙古牙獸」的數碼寶貝，置為活動狀態",
                "选择我方1只名称中包含“咲耶兽”的数码宝贝，转换为活跃状态",
        ),
    }
    st22_05("ST22-05") {
        TOKEN_GATE: PromptRef (
            "Play 1 [Pipe Fox] Token? (Digimon / Yellow / 6000 DP / ＜Blocker＞)",
                "「管狐」トークン1体を登場させる？（デジモン・黄・DP6000・≪ブロッカー≫）",
                "登場 1 隻「管狐」指示物？（數碼寶貝／黃／DP6000／《格擋》）",
                "登场 1 只「管狐」替代卡？（数码宝贝／黄／DP6000／《阻挡者》）",
        ),
        OPTION_PICK: PromptRef (
            "Choose up to 1 Option card with the [Onmyōjutsu] or [Plug-In] trait from your hand or under your Tamers to use without paying the cost",
                "自分の手札かテイマーの下から、特徴に「陰陽術」/「プラグイン」を持つオプションカード1枚までを選び、コストを支払わずに使用する",
                "選擇我方手牌中或我方馴獸師下面至多1張擁有「陰陽術」/「外掛程式」特徵的行動卡，不需耗費消耗值使用",
                "选择我方手牌中或我方驯兽师下方最多1张拥有“阴阳术”/“插件”特征的选项卡牌，不支付费用使用",
        ),
    }
    st22_06("ST22-06") {
        OPTION_GATE: PromptRef (
            "Use 1 Option card with the [Onmyōjutsu] or [Plug-In] trait from your hand or under your Tamers without paying the cost?",
                "自分の手札かテイマーの下から、特徴に「陰陽術」/「プラグイン」を持つオプションカード1枚をコストを支払わずに使用する？",
                "從我方手牌或馴獸師下面，選擇1張擁有「陰陽術」或「外掛程式」特徵的行動卡，不需耗費消耗值使用？",
                "从手牌或你的驯兽师下方，不支付费用使用 1 张具有「阴阳术」/「插件」特征的选项卡牌？",
        ),
        OPTION_PICK: PromptRef (
            "Choose the Option card to use without paying the cost (from your hand or under your Tamers)",
                "コストを支払わずに使用するオプションカードを選ぶ（手札／テイマーの下）",
                "選擇要不需耗費消耗值使用的行動卡（我方手牌或馴獸師下面）",
                "选择要不支付费用使用的选项卡牌（手牌／驯兽师下方）",
        ),
        PLACE_GATE: PromptRef (
            "Place 1 of your opponent's lowest-DP Digimon as their bottom security card to trash their top security card?",
                "最もDPの低い相手のデジモン1体をセキュリティの下に置いて、相手のセキュリティを上から1枚破棄する？",
                "將對方1隻DP值最低的數碼寶貝放置在其安全區下面，並從對方安全區最上面廢除1張卡片？",
                "将 1 只 DP 最低的对方数码宝贝置于其安防区最下方，并丢弃对方安防区最上方 1 张卡？",
        ),
        PLACE_PICK: PromptRef (
            "Choose 1 of your opponent's lowest-DP Digimon to place as their bottom security card",
                "セキュリティの下に置く、最もDPの低い相手のデジモンを1体選ぶ",
                "選擇對方1隻DP值最低的數碼寶貝，放置在其安全區下面",
                "选择 1 只 DP 最低的对方数码宝贝置于其安防区最下方",
        ),
    }
    st22_07("ST22-07") {
        STORE_GATE: PromptRef (
            "Place 1 Option card with the [Onmyōjutsu] or [Plug-In] trait from your hand under this Tamer to ＜Draw 1＞ and gain 1 memory?",
                "自分の手札から、特徴に「陰陽術」/「プラグイン」を持つオプションカード1枚をこのテイマーの下に置いて、≪1ドロー≫し、メモリー+1する？",
                "將我方手牌中1張擁有「陰陽術」/「外掛程式」特徵的行動卡放置在此馴獸師下面，《1抽》，記憶體+1？",
                "将我方手牌中1张拥有“阴阳术”/“插件”特征的选项卡牌置于此驯兽师下方，并《抽1张卡》，内存值+1？",
        ),
        STORE_PICK: PromptRef (
            "Choose 1 Option card with the [Onmyōjutsu] or [Plug-In] trait from your hand to place under this Tamer",
                "自分の手札から、このテイマーの下に置く、特徴に「陰陽術」/「プラグイン」を持つオプションカード1枚を選ぶ",
                "選擇我方手牌中要放置在此馴獸師下面的1張擁有「陰陽術」/「外掛程式」特徵的行動卡",
                "选择我方手牌中要置于此驯兽师下方的1张拥有“阴阳术”/“插件”特征的选项卡牌",
        ),
        USE_GATE: PromptRef (
            "Suspend [Rika Nonaka] to use 1 Option card with the [Onmyōjutsu] or [Plug-In] trait and a use cost at or below the attacking Digimon's level from under this Tamer without paying the cost?",
                "「牧野留姫」をレストさせて、このテイマーの下から、使用コストがアタックしたデジモンのLv.の数値以下の、特徴に「陰陽術」/「プラグイン」を持つオプションカード1枚をコストを支払わずに使用する？",
                "使「牧野留姬」休息，從此馴獸師下面，使1張使用消耗值在攻擊數碼寶貝Lv.數值以下、擁有「陰陽術」/「外掛程式」特徵的行動卡不需耗費消耗值使用？",
                "将“牧野留姫”转换为休息状态，从此驯兽师下方，不支付费用使用1张费用不高于攻击数码宝贝Lv.数值且拥有“阴阳术”/“插件”特征的选项卡牌？",
        ),
        USE_PICK: PromptRef (
            "Choose up to 1 Option card with the [Onmyōjutsu] or [Plug-In] trait and a use cost at or below the attacking Digimon's level from under this Tamer to use without paying the cost",
                "このテイマーの下から、使用コストがアタックしたデジモンのLv.の数値以下の、特徴に「陰陽術」/「プラグイン」を持つオプションカード1枚までを選び、コストを支払わずに使用する",
                "選擇此馴獸師下面至多1張使用消耗值在攻擊數碼寶貝Lv.數值以下、擁有「陰陽術」/「外掛程式」特徵的行動卡，不需耗費消耗值使用",
                "选择此驯兽师下方最多1张费用不高于攻击数码宝贝Lv.数值且拥有“阴阳术”/“插件”特征的选项卡牌，不支付费用使用",
        ),
    }
    st22_08("ST22-08") {
        REF_PROMPT: PromptRef (
            "Choose 1 of your Digimon as the DP reference (an opponent's Digimon with that much or less DP can be deleted)",
                "DPの基準にする自分のデジモンを1体選ぶ（そのDP以下の相手のデジモンを消滅できる）",
                "選擇我方1隻數碼寶貝作為DP值基準（可消滅DP值在該數碼寶貝DP值以下的對方數碼寶貝）",
                "选择我方1只数码宝贝作为DP基准（可消灭DP不高于该数码宝贝DP的对方数码宝贝）",
        ),
        DELETE_PROMPT: PromptRef (
            "Choose 1 of your opponent's Digimon with as much or less DP as the chosen one of your Digimon to delete",
                "消滅させる相手のデジモン1体を選ぶ（選んだ自分のデジモンのDP以下）",
                "選擇要消滅的對方1隻DP值在基準DP值以下的數碼寶貝",
                "选择要消灭的对方1只DP不高于基准DP的数码宝贝",
        ),
        SEC_DELETE_PROMPT: PromptRef (
            "Choose 1 of your opponent's Digimon with the lowest DP to delete",
                "消滅させる最もDPの低い相手のデジモンを1体選ぶ",
                "選擇要消滅的對方1隻DP值最低的數碼寶貝",
                "选择要消灭的对方1只DP最低的数码宝贝",
        ),
        EOT_ATTACK_GATE: PromptRef (
            "Attack with this Digimon at the end of your turn?",
                "自分のターン終了時、このデジモンでアタックする？",
                "我方回合結束時，使用此數碼寶貝進行攻擊？",
                "我方的回合结束时，用此数码宝贝进行攻击？",
        ),
    }
    st22_09("ST22-09") {
        MAIN_RESTRICT_PROMPT: PromptRef (
            "Choose 1 of your opponent's Digimon or Tamers to prevent from suspending until the end of your opponent's turn",
                "相手のターン終了まで、レストできなくする相手のデジモン/テイマー1体を選ぶ",
                "選擇對方1隻數碼寶貝或馴獸師，在對方回合結束前使其無法休息",
                "选择对方的1只数码宝贝或驯兽师，直到对方的回合结束为止使其无法转换为休息状态",
        ),
        SEC_RESTRICT_PROMPT: PromptRef (
            "Choose 1 of your opponent's Digimon or Tamers to prevent from suspending until the end of your turn",
                "自分のターン終了まで、レストできなくする相手のデジモン/テイマー1体を選ぶ",
                "選擇對方1隻數碼寶貝或馴獸師，在我方回合結束前使其無法休息",
                "选择对方的1只数码宝贝或驯兽师，直到我方的回合结束为止使其无法转换为休息状态",
        ),
    }
    st22_10("ST22-10") {
        GUARD_GATE: PromptRef (
            "Trash [Amethyst Mandala] from your security stack so that 1 of those Digimon does not leave the battle area?",
                "自分のセキュリティの「金剛界曼荼羅」を破棄して、そのデジモン1体をバトルエリアから離れさせない？",
                "廢除我方安全區的「金剛界曼荼羅」，使其中1隻數碼寶貝不離開戰鬥區？",
                "丢弃我方安防区的“金刚界曼荼罗”，使其中1只数码宝贝不会离开战斗区？",
        ),
        DEBUFF_PROMPT: PromptRef (
            "Choose 1 of your opponent's Digimon to get -9000 DP for the turn",
                "ターン終了まで、DP-9000する相手のデジモンを1体選ぶ",
                "選擇對方1隻數碼寶貝，這個回合，其DP值-9000",
                "选择对方1只数码宝贝，本回合中，其DP-9000",
        ),
    }
    st22_11("ST22-11") {
        SEC_DEDIG_PROMPT: PromptRef (
            "Choose 1 of your opponent's Digimon to ＜De-Digivolve 2＞",
                "≪退化2≫する相手のデジモン1体を選ぶ",
                "選擇 1 隻對方數碼寶貝《退化2》",
                "选择 1 只对方数码宝贝《退化2》",
        ),
        GRANT_PROMPT: PromptRef (
            "Choose 1 of your Digimon to gain ＜Reboot＞ and +3000 DP until the end of your opponent's turn",
                "相手のターン終了まで、≪再起動≫を得てDP+3000する自分のデジモン1体を選ぶ",
                "選擇我方1隻數碼寶貝，在對方回合結束前，其獲得《再起動》，DP值+3000",
                "选择我方1只数码宝贝，直到对方的回合结束为止，其获得《重启》效果，DP+3000",
        ),
    }
    st22_12("ST22-12") {
        LINK_GATE: PromptRef (
            "Link 1 Digimon card with the [Social], [Navi] or [Tool] trait to this Digimon with the link cost reduced by 2?",
                "特徴に「ソーシャル」/「ナビ」/「ツール」を持つデジモンカード1枚を、支払うリンクコスト-2でこのデジモンにリンクする？",
                "從我方手牌中或此數碼寶貝的進化元中，將1張擁有「社交」/「導航」/「工具」特徵的數碼寶貝卡，耗費連線消耗值-2與此數碼寶貝連線？",
                "支付的链接费用 -2，将 1 张拥有「社交」/「导航」/「工具」特征的数码宝贝卡牌链接至此数码宝贝？",
        ),
        LINK_PICK: PromptRef (
            "Choose the Digimon card to link (from your hand or this Digimon's digivolution cards)",
                "リンクするデジモンカードを選ぶ（手札かこのデジモンの進化元から）",
                "選擇要連線的數碼寶貝卡（從手牌或此數碼寶貝的進化元）",
                "选择要链接的数码宝贝卡牌（从手牌或此数码宝贝的进化源）",
        ),
        BOUNCE_PROMPT: PromptRef (
            "Choose 1 of your opponent's Digimon with 5000 DP or less to return to the bottom of the deck",
                "デッキの下に戻すDP5000以下の相手のデジモン1体を選ぶ",
                "選擇要放回卡組下面的對方1隻DP值5000以下數碼寶貝",
                "选择要放回到其卡组最下方的对方1只DP不高于5000的数码宝贝",
        ),
    }
    st22_13("ST22-13") {
        SUSPEND_PICK: PromptRef (
            "Choose 1 Digimon (either player's) to suspend",
                "レストさせるデジモンを1体選ぶ（自分・相手どちらでも）",
                "選擇要使其休息的 1 隻數碼寶貝（雙方皆可）",
                "选择要转换为休息状态的 1 只数码宝贝（双方皆可）",
        ),
        UNSUSPEND_GATE: PromptRef (
            "Unsuspend this Digimon?",
                "このデジモンをアクティブにする？",
                "將此數碼寶貝置為活動狀態？",
                "将此数码宝贝转换为活跃状态？",
        ),
    }
    st22_14("ST22-14") {
        OPP_TRASH_TO_SIX: PromptRef (
            "[Barbamon]: trash cards from your hand so that you have 6 left",
                "「バルバモン」：手札が6枚になるように破棄するカードを選ぶ",
                "「巴爾巴獸」：廢除手牌，使手牌剩下 6 張",
                "「巴尔巴兽」：丢弃手牌，使手牌剩下 6 张",
        ),
        OPP_TRASH_ONE: PromptRef (
            "[Barbamon]: trash 1 card from your hand",
                "「バルバモン」：破棄する手札を1枚選ぶ",
                "「巴爾巴獸」：選擇要廢除的手牌 1 張",
                "「巴尔巴兽」：选择要丢弃的手牌 1 张",
        ),
        DELETE_LOWEST: PromptRef (
            "Choose 1 of your opponent's lowest level Digimon to delete",
                "消滅させる最もLv.の低い相手のデジモン1体を選ぶ",
                "選擇要消滅的對方1隻Lv.最低的數碼寶貝",
                "选择要消灭的对方1只Lv.数值最低的数码宝贝",
        ),
    }
    st23_01("ST23-01") {
        TRASH_DIGIVOLVE_GATE: PromptRef (
            "Trash the bottom face-down card from under 1 of your Tamers to digivolve this Digimon into a [Glowing Dawn] trait Digimon card in your hand with the cost reduced by 2?",
                "自分のテイマーの下にある裏向きのカードを下から1枚破棄して、このデジモンを手札の特徴「グローイングドーン」を持つデジモンカードに支払うコスト-2で進化させる？",
                "從最下面廢除1張我方馴獸師下面背面朝上的卡片，將此數碼寶貝以耗費消耗值-2進化成手牌中擁有「灼熱黎明」特徵的數碼寶貝卡？",
                "丢弃我方驯兽师下方正面朝下的卡牌中最下方的1张，将此数码宝贝以需支付的费用-2进化成手牌中拥有“光辉黎明”特征的数码宝贝卡牌？",
        ),
        DIGIVOLVE_PICK: PromptRef (
            "Choose the [Glowing Dawn] trait Digimon card in your hand to digivolve into",
                "進化先になる特徴「グローイングドーン」を持つデジモンカードを1枚選ぶ",
                "選擇要進化成的擁有「灼熱黎明」特徵的數碼寶貝卡",
                "选择要进化成的拥有“光辉黎明”特征的数码宝贝卡牌",
        ),
    }
    st23_03("ST23-03") {
        WINDOW_GATE: PromptRef (
            "Trash the bottom face-down card from under 1 of your Tamers to reduce the digivolution cost by 2?",
                "自分のテイマーの下にある裏向きのカードを下から1枚破棄して、支払うコスト-2にする？",
                "從最下面廢除1張我方馴獸師下面背面朝上的卡片，使耗費的消耗值-2？",
                "丢弃我方驯兽师下方正面朝下的卡牌中最下方的1张，使需支付的费用-2？",
        ),
    }
    st23_04("ST23-04") {
        DEBUFF_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to get -5000 DP for the turn",
                "ターン終了まで、DP-5000する相手のデジモンを1体選ぶ",
                "選擇對方1隻數碼寶貝，在回合結束前使其DP值-5000",
                "选择 1 只对方数码宝贝：直到回合结束为止 DP-5000",
        ),
    }
    st23_05("ST23-05") {
        PLACE_PICK: PromptRef (
            "Choose 1 of your opponent's lowest-DP Digimon to place on top of their security stack",
                "セキュリティの上に置く、最もDPの低い相手のデジモンを1体選ぶ",
                "選擇 1 隻 DP 值最低的對方數碼寶貝放置在其安全區上面",
                "选择 1 只 DP 最低的对方数码宝贝置于其安防区最上方",
        ),
        RECOVERY_GATE: PromptRef (
            "Trash the top security card of 1 player with the most security cards to trigger ＜Recovery +1＞?",
                "最もセキュリティ枚数が多いプレイヤー1人のセキュリティを上から1枚破棄して、≪リカバリー+1≫する？",
                "從1位安全區卡片張數最多的玩家的安全區最上面廢除1張卡片，發揮《復活+1》？",
                "丢弃安防卡牌张数最多的1名玩家安防区最上方的1张卡牌，并《恢复+1》？",
        ),
        RECOVERY_WHO: PromptRef (
            "Both players are tied for the most security cards — choose whose top security card to trash",
                "セキュリティ枚数が同数：どちらのプレイヤーのセキュリティを上から1枚破棄するか選ぶ",
                "雙方安全區卡片張數相同：選擇要廢除哪1位玩家安全區最上面1張卡片",
                "双方安防卡牌张数相同：选择要丢弃哪1名玩家安防区最上方的1张卡牌",
        ),
        MODE_YOUR_SEC: PromptRef (
            "Your security stack",
                "自分のセキュリティ",
                "我方安全區",
                "我方安防区",
        ),
        MODE_OPP_SEC: PromptRef (
            "Opponent's security stack",
                "相手のセキュリティ",
                "對方安全區",
                "对方安防区",
        ),
        KEEP_GATE: PromptRef (
            "Trash your top security card so your Digimon with the [Glowing Dawn] trait do not leave the battle area?",
                "自分のセキュリティを上から1枚破棄して、特徴「グローイングドーン」を持つ自分のデジモンをバトルエリアから離れさせない？",
                "從我方安全區最上面廢除1張卡片，使我方擁有「灼熱黎明」特徵的數碼寶貝不離開戰鬥區？",
                "丢弃我方安防区最上方的1张卡牌，使我方拥有“光辉黎明”特征的数码宝贝不会离开战斗区？",
        ),
    }
    st23_06("ST23-06") {
        GROUP_GLOWING_DAWN_TO_HAND: HeadingRef (
            "[Glowing Dawn] trait card",
                "特徴「グローイングドーン」を持つカード",
                "擁有「灼熱黎明」特徵的卡片",
                "拥有“光辉黎明”特征的卡牌",
        ),
        GROUP_GLOWING_DAWN_UNDER_TAMER: HeadingRef (
            "[Glowing Dawn] trait card",
                "特徴「グローイングドーン」を持つカード",
                "擁有「灼熱黎明」特徵的卡片",
                "拥有“光辉黎明”特征的卡牌",
        ),
        REVEAL_HAND_PROMPT: PromptRef (
            "Choose 1 [Glowing Dawn] trait card among the revealed cards to add to your hand",
                "オープンしたカードから、手札に加える特徴「グローイングドーン」を持つカードを1枚選ぶ",
                "從翻開的卡片中選擇 1 張擁有「灼熱黎明」特徵的卡片加入手牌",
                "从翻开的卡牌中选择1张拥有“光辉黎明”特征的卡牌，加入手牌",
        ),
        REVEAL_STORE_PROMPT: PromptRef (
            "Choose 1 [Glowing Dawn] trait card among the revealed cards to place face down under your [Glowing Dawn] trait Tamer",
                "オープンしたカードから、特徴「グローイングドーン」を持つ自分のテイマーの下に裏向きで置く、特徴「グローイングドーン」を持つカード1枚を選ぶ",
                "從翻開的卡片中選擇1張擁有「灼熱黎明」特徵的卡片，背面朝上放置在我方擁有「灼熱黎明」特徵的馴獸師下面",
                "从翻开的卡牌中选择1张拥有“光辉黎明”特征的卡牌，正面朝下置于我方拥有“光辉黎明”特征的驯兽师下方",
        ),
        STORE_TAMER_PICK: PromptRef (
            "Choose 1 of your Tamers with the [Glowing Dawn] trait to place the card under",
                "カードを下に置く、特徴「グローイングドーン」を持つ自分のテイマー1体を選ぶ",
                "選擇要將卡片放置在其下面的我方1隻擁有「灼熱黎明」特徵的馴獸師",
                "选择要将卡牌置于其下方的我方1张拥有“光辉黎明”特征的驯兽师",
        ),
    }
    st23_07("ST23-07") {
        PLAY_TAMER_GATE: PromptRef (
            "Play 1 Tamer card with the [Glowing Dawn] trait from your hand without paying the cost?",
                "手札から特徴「グローイングドーン」を持つテイマーカードを1枚、コストを支払わず登場させる？",
                "從我方手牌中，選擇1張擁有「灼熱黎明」特徵的馴獸師卡，不需耗費消耗值登場？",
                "从手牌不支付费用登场 1 张拥有“光辉黎明”特征的驯兽师卡牌？",
        ),
    }
    st23_09("ST23-09") {
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's lowest-DP Digimon to delete",
                "消滅させる、最もDPの低い相手のデジモンを1体選ぶ",
                "選擇要消滅的 1 隻 DP 值最低的對方數碼寶貝",
                "选择要消灭的 1 只 DP 最低的对方数码宝贝",
        ),
        SUSPEND_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to suspend",
                "レストさせる相手のデジモンを1体選ぶ",
                "選擇要使其休息的 1 隻對方數碼寶貝",
                "选择要转换为休息状态的 1 只对方数码宝贝",
        ),
        BOUNCE_PICK: PromptRef (
            "Choose 1 of your opponent's highest-DP suspended Digimon to return to the bottom of the deck",
                "デッキの下に戻す、最もDPの高いレスト状態の相手のデジモンを1体選ぶ",
                "選擇要放回卡組下面的 1 隻 DP 值最高休息狀態的對方數碼寶貝",
                "选择要放回卡组最下方的 1 只 DP 最高休息状态的对方数码宝贝",
        ),
    }
    st23_10("ST23-10") {
        STORE_GATE: PromptRef (
            "Place 1 card from your hand face down under your [Glowing Dawn] trait Tamer to draw 2 cards?",
                "手札1枚を特徴「グローイングドーン」を持つ自分のテイマーの下に裏向きで置いて、カードを2枚引く？",
                "將 1 張手牌背面朝上放置在你擁有「灼熱黎明」特徵的馴獸師下面，抽 2 張卡片？",
                "将 1 张手牌正面朝下置于你拥有“光辉黎明”特征的驯兽师下方，抽 2 张卡牌？",
        ),
        HAND_PICK: PromptRef (
            "Choose 1 card in your hand to place face down under the Tamer",
                "テイマーの下に裏向きで置く手札を1枚選ぶ",
                "選擇 1 張手牌背面朝上放置在馴獸師下面",
                "选择 1 张手牌正面朝下置于驯兽师下方",
        ),
        STORE_TAMER_PICK: PromptRef (
            "Choose the [Glowing Dawn] trait Tamer to place the card under",
                "カードを下に置く特徴「グローイングドーン」を持つテイマーを1体選ぶ",
                "選擇要將卡片放置在其下面的「灼熱黎明」特徵馴獸師",
                "选择要将卡牌置于其下方的“光辉黎明”特征驯兽师",
        ),
    }
    st23_11("ST23-11") {
        WINDOW_GATE: PromptRef (
            "Trash the bottom face-down card from under 1 of your Tamers to reduce the digivolution cost by 2?",
                "自分のテイマーの下にある裏向きのカードを下から1枚破棄して、支払うコスト-2にする？",
                "從最下面廢除1張我方馴獸師下面背面朝上的卡片，使耗費的消耗值-2？",
                "丢弃我方驯兽师下方正面朝下的卡牌中最下方的1张，使需支付的费用-2？",
        ),
    }
    st23_12("ST23-12") {
        RECALL_GATE: PromptRef (
            "Trash the bottom face-down card from under one of your Tamers, to return 1 Digimon card with the [Glowing Dawn] trait from your trash to your hand?",
                "自分のテイマーの下にある裏向きのカードを下から1枚破棄して、自分のトラッシュから特徴「グローイングドーン」を持つデジモンカード1枚を手札に戻す？",
                "從最下面廢除1張我方馴獸師下面背面朝上的卡片，將我方廢卡區中1張擁有「灼熱黎明」特徵的數碼寶貝卡片放回手牌？",
                "丢弃我方驯兽师下方正面朝下的卡牌中最下方的1张，将我方废弃区中1张拥有“光辉黎明”特征的数码宝贝卡牌放回到手牌中？",
        ),
        RECALL_PICK: PromptRef (
            "Choose 1 Digimon card with the [Glowing Dawn] trait in your trash to return to your hand",
                "自分のトラッシュから手札に戻す、特徴「グローイングドーン」を持つデジモンカード1枚を選ぶ",
                "選擇我方廢卡區中1張擁有「灼熱黎明」特徵的數碼寶貝卡片，放回手牌",
                "选择我方废弃区中1张拥有“光辉黎明”特征的数码宝贝卡牌，放回到手牌中",
        ),
    }
    st23_13("ST23-13") {
        PLACE_GATE: PromptRef (
            "Place the top card of your deck face down under [Tomoro Tenma & Kyo Sawashiro]?",
                "デッキの上から1枚を「天馬トモロウ&沢城キョウ」の下に裏向きで置く？",
                "從我方卡組最上面將1張卡片背面朝上放置在「天馬明日&澤城京」下面？",
                "将卡组最上方的 1 张卡牌正面朝下置于“天马友朗&泽城响”下方？",
        ),
        SUSPEND_GATE: PromptRef (
            "Suspend [Tomoro Tenma & Kyo Sawashiro] to give 1 of your [Glowing Dawn] trait Digimon +3000 DP until the end of your opponent's turn?",
                "「天馬トモロウ&沢城キョウ」をレストさせて、相手のターン終了まで、特徴「グローイングドーン」を持つ自分のデジモン1体をDP+3000？",
                "使「天馬明日&澤城京」休息，在對方回合結束前，使我方1隻擁有「灼熱黎明」特徵的數碼寶貝DP值+3000？",
                "将“天马友朗&泽城响”转换为休息状态，直到对方的回合结束为止，使我方1只拥有“光辉黎明”特征的数码宝贝DP+3000？",
        ),
        DP_TARGET: PromptRef (
            "Choose 1 of your [Glowing Dawn] trait Digimon to get +3000 DP until the end of your opponent's turn",
                "相手のターン終了まで、DP+3000する特徴「グローイングドーン」を持つ自分のデジモンを1体選ぶ",
                "選擇我方1隻擁有「灼熱黎明」特徵的數碼寶貝，在對方回合結束前使其DP值+3000",
                "选择我方 1 只拥有“光辉黎明”特征的数码宝贝，直到对方的回合结束为止 DP+3000",
        ),
    }
    st23_14("ST23-14") {
        PLACE_GATE: PromptRef (
            "Place the top card of your deck face down under [Reina Sakuya & Makoto Kuonji]?",
                "自分のデッキの上から1枚を「咲夜レーナ&久遠寺マコト」の下に裏向きで置く？",
                "從我方卡組最上面將1張卡片背面朝上放置在「咲夜蕾娜&久遠寺誠」下面？",
                "将我方卡组最上方的1张卡牌正面朝下置于“咲夜蕾娜&久远寺真”下方？",
        ),
        SUSPEND_GATE: PromptRef (
            "Suspend [Reina Sakuya & Makoto Kuonji] to give 1 of your [Glowing Dawn] trait Digimon ＜Jamming＞ for the turn?",
                "「咲夜レーナ&久遠寺マコト」をレストさせて、ターン終了まで、特徴「グローイングドーン」を持つ自分のデジモン1体に≪ジャミング≫を与える？",
                "使「咲夜蕾娜&久遠寺誠」休息，在回合結束前，使我方 1 隻擁有「灼熱黎明」特徵的數碼寶貝獲得《干擾》？",
                "将“咲夜蕾娜&久远寺真”转换为休息状态，直到回合结束为止，使我方1只拥有“光辉黎明”特征的数码宝贝获得《干扰》效果？",
        ),
        JAMMING_TARGET: PromptRef (
            "Choose 1 of your [Glowing Dawn] trait Digimon to gain ＜Jamming＞ for the turn",
                "ターン終了まで、≪ジャミング≫を得る特徴「グローイングドーン」を持つ自分のデジモンを1体選ぶ",
                "選擇我方 1 隻擁有「灼熱黎明」特徵的數碼寶貝，在回合結束前獲得《干擾》",
                "选择我方 1 只拥有“光辉黎明”特征的数码宝贝，直到回合结束为止获得《干扰》",
        ),
    }
    st23_15("ST23-15") {
        PLAY_GATE: PromptRef (
            "Play 1 [BEATBREAK] trait card with a play cost of 4 or less from your hand or trash without paying the cost?",
                "自分の手札/トラッシュから、特徴「ビートブレイク」を持つ登場コスト4以下のカードを1枚、コストを支払わず登場させる？",
                "從我方手牌/廢卡區中，使1張擁有「覺醒節拍」特徵且登場消耗值4以下的卡片不需耗費消耗值登場？",
                "从我方的手牌/废弃区中，不支付费用登场 1 张拥有“觉醒节拍”特征且登场费用不高于 4 的卡牌？",
        ),
        TUCK_GATE: PromptRef (
            "Place this card from the battle area face down under your [BEATBREAK] trait Tamer to draw 1 card and gain 1 memory?",
                "バトルエリアのこのカードを特徴「ビートブレイク」を持つ自分のテイマーの下に裏向きで置いて、≪1ドロー≫、メモリー+1？",
                "將戰鬥區的此卡片背面朝上放置在我方擁有「覺醒節拍」特徵的馴獸師下面，《1抽》、記憶體+1？",
                "将战斗区中的此卡牌正面朝下置于我方拥有“觉醒节拍”特征的驯兽师下方，《抽1张卡》且内存值+1？",
        ),
        TUCK_TAMER_PICK: PromptRef (
            "Choose 1 of your Tamers with the [BEATBREAK] trait to place this card under",
                "このカードを下に置く、特徴「ビートブレイク」を持つ自分のテイマー1体を選ぶ",
                "選擇要將此卡片放置在其下面的我方1隻擁有「覺醒節拍」特徵的馴獸師",
                "选择要将此卡牌置于其下方的我方1张拥有“觉醒节拍”特征的驯兽师",
        ),
    }
    st24_01("ST24-01") {
        TRASH_DIGIVOLVE_GATE: PromptRef (
            "Trash the bottom face-down card from under 1 of your Tamers to digivolve this Digimon into a [DATA SQUAD] trait Digimon card in your hand with the cost reduced by 2?",
                "自分のテイマーの下にある裏向きのカードを下から1枚破棄して、このデジモンを手札の特徴「セイバーズ」を持つデジモンカードに支払うコスト-2で進化させる？",
                "從最下面廢除1張我方馴獸師下面背面朝上的卡片，將此數碼寶貝以耗費消耗值-2進化成手牌中擁有「拯救隊」特徵的數碼寶貝卡？",
                "丢弃我方驯兽师下方正面朝下的卡牌中最下方的1张，将此数码宝贝以需支付的费用-2进化成手牌中拥有“拯救队”特征的数码宝贝卡牌？",
        ),
        DIGIVOLVE_PICK: PromptRef (
            "Choose the [DATA SQUAD] trait Digimon card in your hand to digivolve into",
                "進化先になる特徴「セイバーズ」を持つデジモンカードを1枚選ぶ",
                "選擇要進化成的擁有「拯救隊」特徵的數碼寶貝卡",
                "选择要进化成的拥有“拯救队”特征的数码宝贝卡牌",
        ),
    }
    st24_02("ST24-02") {
        STORE_GATE: PromptRef (
            "Place 1 card from your hand face down under 1 of your Tamers with the [DATA SQUAD] trait to draw 2 cards?",
                "自分の手札1枚を特徴「セイバーズ」を持つ自分のテイマー1体の下に裏向きで置いて、≪2ドロー≫する？",
                "將我方1張手牌背面朝上放置在我方1隻擁有「拯救隊」特徵的馴獸師下面，《2抽》？",
                "将我方1张手牌正面朝下置于我方1张拥有“拯救队”特征的驯兽师下方，并《抽2张卡》？",
        ),
        HAND_PICK: PromptRef (
            "Choose 1 card in your hand to place face down under the Tamer",
                "自分の手札からテイマーの下に裏向きで置くカード1枚を選ぶ",
                "選擇我方1張手牌，背面朝上放置在馴獸師下面",
                "选择我方1张手牌，正面朝下置于驯兽师下方",
        ),
        STORE_TAMER_PICK: PromptRef (
            "Choose 1 of your Tamers with the [DATA SQUAD] trait to place the card under",
                "カードを下に置く、特徴「セイバーズ」を持つ自分のテイマー1体を選ぶ",
                "選擇要將卡片放置在其下面的我方1隻擁有「拯救隊」特徵的馴獸師",
                "选择要将卡牌置于其下方的我方1张拥有“拯救队”特征的驯兽师",
        ),
    }
    st24_03("ST24-03") {
        RETURN_PICK: PromptRef (
            "Choose up to 1 of your opponent's level 3 Digimon to return to the hand",
                "手札に戻すLv.3の相手のデジモン1体までを選ぶ",
                "選擇對方至多1隻Lv.3數碼寶貝，放回手牌",
                "选择对方最多1只Lv.3数码宝贝，放回到其手牌中",
        ),
        PLACE_TAMER_PICK: PromptRef (
            "Choose up to 1 of your Tamers with the [DATA SQUAD] trait to place the top card of your deck face down under",
                "自分のデッキの上から1枚を下に裏向きで置く、特徴「セイバーズ」を持つ自分のテイマー1体までを選ぶ",
                "選擇我方至多1隻擁有「拯救隊」特徵的馴獸師，從我方卡組最上面將1張卡片背面朝上放置在其下面",
                "选择我方最多1张拥有“拯救队”特征的驯兽师，将我方卡组最上方的1张卡牌正面朝下置于其下方",
        ),
    }
    st24_04("ST24-04") {
        GROUP_DATA_SQUAD_TO_HAND: HeadingRef (
            "[DATA SQUAD] trait card",
                "特徴「セイバーズ」を持つカード",
                "擁有「拯救隊」特徵的卡片",
                "拥有“拯救队”特征的卡牌",
        ),
        GROUP_DATA_SQUAD_UNDER_TAMER: HeadingRef (
            "[DATA SQUAD] trait card",
                "特徴「セイバーズ」を持つカード",
                "擁有「拯救隊」特徵的卡片",
                "拥有“拯救队”特征的卡牌",
        ),
        REVEAL_HAND_PROMPT: PromptRef (
            "Choose 1 [DATA SQUAD] trait card among the revealed cards to add to your hand",
                "オープンしたカードから、手札に加える特徴「セイバーズ」を持つカードを1枚選ぶ",
                "從翻開的卡片中選擇 1 張擁有「拯救隊」特徵的卡片加入手牌",
                "从翻开的卡片中选择 1 张拥有“拯救队”特征的卡片加入手牌",
        ),
        REVEAL_STORE_PROMPT: PromptRef (
            "Choose 1 [DATA SQUAD] trait card among the revealed cards to place face down under your [DATA SQUAD] trait Tamer",
                "オープンしたカードから、特徴「セイバーズ」を持つ自分のテイマーの下に裏向きで置くカードを1枚選ぶ",
                "從翻開的卡片中選擇 1 張擁有「拯救隊」特徵的卡片，背面朝上放置在你擁有「拯救隊」特徵的馴獸師下面",
                "从翻开的卡片中选择 1 张拥有“拯救队”特征的卡片，正面朝下置于你拥有“拯救队”特征的驯兽师下方",
        ),
        STORE_TAMER_PICK: PromptRef (
            "Choose the [DATA SQUAD] trait Tamer to place the card under",
                "カードを下に置く特徴「セイバーズ」を持つテイマーを1体選ぶ",
                "選擇要將卡片放置在其下面的「拯救隊」特徵馴獸師",
                "选择要将卡牌置于其下方的“拯救队”特征驯兽师",
        ),
    }
    st24_05("ST24-05") {
        PLAY_TAMER_GATE: PromptRef (
            "Play 1 Tamer card with the [DATA SQUAD] trait from your hand without paying the cost?",
                "自分の手札から、特徴「セイバーズ」を持つテイマーカード1枚をコストを支払わず登場させる？",
                "從我方手牌中，使1張擁有「拯救隊」特徵的馴獸師卡片不需耗費消耗值登場？",
                "从我方的手牌中，不支付费用登场 1 张拥有“拯救队”特征的驯兽师卡牌？",
        ),
    }
