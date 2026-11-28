    ex12_077("EX12-077") {
        PLACE_GATE: PromptRef (
            "Place 2 cards with [Gammamon] in their texts or the [VB] trait from your hand or trash as 1 of your Digimon's top or bottom digivolution cards to delete 1 of your opponent's Digimon or Tamers?",
                "自分の手札/トラッシュから、「ガンマモン」の記述があるか特徴「VB」を持つカード2枚を自分のデジモン1体の進化元の上か下だけに置くことで、相手のデジモン/テイマー1体を消滅させる？",
                "從你的手牌或廢卡區中，將 2 張有記載「伽馬獸」或擁有「VB」特徵的卡片只放置在我方 1 隻數碼寶貝的進化元上面或下面，並消滅對方 1 隻數碼寶貝/馴獸師？",
                "从你的手牌或废弃区中，将 2 张记述有“伽马兽”或拥有“VB”特征的卡牌仅置于我方 1 只数码宝贝的进化源最上方或最下方，并消灭对方的 1 只数码宝贝/驯兽师？",
        ),
        PLACE_PICK: PromptRef (
            "Choose exactly 2 cards with [Gammamon] in their texts or the [VB] trait (hand and/or trash)",
                "[ガンマモン]の記述があるか[VB]のカードをちょうど2枚選ぶ（手札／トラッシュ）",
                "選擇恰好 2 張有記載[伽馬獸]或具[VB]特徵的卡片（手牌／廢卡區）",
                "选择恰好 2 张记述有“伽马兽”或拥有“VB”特征的卡牌（手牌／废弃区）",
        ),
        HOST_PICK: PromptRef (
            "Choose 1 of your Digimon to receive the placed digivolution cards",
                "カードを進化元に置く自分のデジモンを1体選ぶ",
                "選擇要放置進化元卡片的我方數碼寶貝 1 隻",
                "选择我方 1 只数码宝贝，作为这些进化源卡牌的放置对象",
        ),
        POSITION_PICK: PromptRef (
            "Place this card as the TOP (0) or BOTTOM (1) digivolution card",
                "このカードを進化元の一番上（0）か一番下（1）に置く",
                "將這張卡片置於進化元上面（0）或下面（1）",
                "将这张卡片置于进化源最上方（0）或最下方（1）",
        ),
        MODE_TOP: PromptRef (
            "Top digivolution card (directly below this Digimon)",
                "進化元の上（このデジモンのすぐ下）",
                "進化元上面（此數碼寶貝下面）",
                "进化源最上方（此数码宝贝正下方）",
        ),
        MODE_BOTTOM: PromptRef (
            "Bottom (§4-4-2 bottom digivolution card)",
                "下（§4-4-2 進化元の一番下）",
                "下面（§4-4-2 進化元最下面）",
                "下方（§4-4-2 进化源最下方）",
        ),
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon or Tamers to delete",
                "消滅させる相手のデジモンかテイマーを1体選ぶ",
                "選擇要消滅的對方數碼寶貝或馴獸師 1 隻",
                "选择要消灭的对方数码宝贝或驯兽师 1 只",
        ),
        FREE_GATE: PromptRef (
            "Play or use 1 play/use cost 10 or lower card with [Gammamon] in its text or the [VB] trait from your Digimon's digivolution cards without paying the cost?",
                "自分のデジモンの進化元から、登場／使用コスト10以下の[ガンマモン]の記述があるか[VB]のカード1枚をコストを支払わず登場／使用する？",
                "從我方數碼寶貝的進化元中，不需耗費消耗值登場／使用 1 張登場／使用消耗值 10 以下、有記載「伽馬獸」或擁有「VB」特徵的卡片？",
                "从我方数码宝贝的进化源中，不支付费用登场／使用 1 张登场／使用费用不高于 10，且记述有“伽马兽”或拥有“VB”特征的卡牌？",
        ),
        FREE_PICK: PromptRef (
            "Choose 1 card with [Gammamon] in its text or the [VB] trait from your Digimon's digivolution cards to play or use without paying the cost (play or use cost 10 or lower)",
                "コストを支払わずに登場/使用する、自分のデジモンの進化元の登場/使用コスト10以下で、「ガンマモン」の記述があるか特徴「VB」を持つカード1枚を選ぶ",
                "選擇我方數碼寶貝進化元中 1 張登場／使用消耗值 10 以下、有記載「伽馬獸」或擁有「VB」特徵的卡片，不需耗費消耗值登場／使用",
                "选择我方数码宝贝进化源中 1 张登场／使用费用不高于 10，且记述有“伽马兽”或拥有“VB”特征的卡牌，不支付费用登场／使用",
        ),
    }
    ex2_007("EX2-007") {
        MAIN_PLACE_PROMPT: PromptRef [legacy_field_order] (
            "If you have no other [Mother D-Reaper] in play, place 1 of your [ADR-02 Searcher]s from play or 1 [ADR-02 Searcher] card from your hand as this Digimon's bottom digivolution card",
                "他の自分の「マザー デ・リーパー」がいないとき、自分の「ADR-02=サーチャー」1体か手札の「ADR-02=サーチャー」1枚を、このデジモンの進化元の1番下に置く",
                "場上沒有我方其他的「母型數碼死神」時，將我方 1 隻「ADR-02=搜索者」或我方手牌中 1 張「ADR-02=搜索者」放置在此數碼寶貝的進化元最下面",
                "当我方的场上没有其它“母型数码死神”时，将我方 1 只“ADR-02=搜索者”或我方手牌中 1 张“ADR-02=搜索者”置于此数码宝贝的进化源最下方",
        ),
        REDUCE_GATE_PROMPT: PromptRef (
            "Reduce the play cost of this [D-Reaper] trait card being played from your hand by 1 for each of this Digimon's digivolution cards?",
                "手札から登場する特徴に「デ・リーパー」を持つカードの登場コストを、このデジモンの進化元1枚ごとに-1する？",
                "使我方手牌中登場的擁有「數碼死神」特徵的卡片，依此數碼寶貝每 1 張進化元使耗費的登場消耗值-1？",
                "使从我方手牌中登场的拥有“数码死神”特征的卡牌，按此数码宝贝每 1 张进化源使需支付的登场费用-1？",
        ),
    }
    ex2_008("EX2-008") {
        GROUP_GROWLMON_OR_GALLANTMON: HeadingRef (
            "card with [Growlmon] or [Gallantmon] in its name",
                "名称に「グラウモン」か「デュークモン」を含むカード",
                "名稱包含「古拉獸」或「紅蓮騎士獸」的卡片",
                "名称中包含“古拉兽”或“公爵兽”的卡牌",
        ),
        GROUP_TAKATO_MATSUKI: HeadingRef (
            "[Takato Matsuki]",
                "「松田啓人」",
                "「松田啟人」",
                "“松田启人”",
        ),
        REVEAL_NAMED_PROMPT: PromptRef (
            "Add 1 card with [Growlmon] or [Gallantmon] in its name among the revealed cards to your hand",
                "オープンしたカードから、名称に「グラウモン」または「デュークモン」を含むカードを1枚手札に加える",
                "從翻開的卡片中將 1 張名稱包含「古拉獸」或「紅蓮騎士獸」的卡片加入手牌",
                "从翻开的卡牌中将 1 张名称中包含“古拉兽”或“公爵兽”的卡牌加入手牌",
        ),
        REVEAL_TAKATO_PROMPT: PromptRef (
            "Add 1 [Takato Matsuki] among the revealed cards to your hand",
                "オープンしたカードから、「松田啓人」を1枚手札に加える",
                "從翻開的卡片中將 1 張「松田啟人」加入手牌",
                "从翻开的卡牌中将 1 张“松田启人”加入手牌",
        ),
        INHERITED_DELETE_PROMPT: PromptRef (
            "Choose 1 of your opponent's Digimon with 3000 DP or less to delete",
                "消滅させるDP3000以下の相手のデジモンを1体選ぶ",
                "選擇要消滅的 1 隻 DP值3000以下的對方數碼寶貝",
                "选择要消灭的 1 只 DP不高于3000的对方数码宝贝",
        ),
    }
    ex2_009("EX2-009") {
        ATTACK_DELETE_PROMPT: PromptRef (
            "Choose 1 of your opponent's Digimon within the DP cap to delete",
                "消滅させる、DP上限以下の相手のデジモンを1体選ぶ",
                "選擇要消滅的 1 隻 DP值在上限內的對方數碼寶貝",
                "选择要消灭的 1 只 DP 在上限内的对方数码宝贝",
        ),
        INHERITED_DELETE_PROMPT: PromptRef (
            "Choose 1 of your opponent's Digimon with 3000 DP or less to delete",
                "消滅させるDP3000以下の相手のデジモンを1体選ぶ",
                "選擇要消滅的對方 1 隻 DP值3000以下的數碼寶貝",
                "选择要消灭的对方1只DP不高于3000的数码宝贝",
        ),
    }
    ex2_010("EX2-010") {
        ATTACK_DELETE_PROMPT: PromptRef (
            "Choose 1 of your opponent's Digimon within the DP cap to delete",
                "消滅させる、DP上限以下の相手のデジモンを1体選ぶ",
                "選擇要消滅的 1 隻DP值在上限內的對方數碼寶貝",
                "选择要消灭的 1 只 DP 在上限内的对方数码宝贝",
        ),
    }
    ex2_011("EX2-011") {
        ATTACK_SUM_PROMPT: PromptRef (
            "Choose any number of your opponent's Digimon whose total DP is within the maximum to delete",
                "合計DPが最大値以下になるように相手のデジモンを好きな数選んで消滅させる",
                "選擇任意數量的對方數碼寶貝（DP值合計在上限內）將其消滅",
                "选择任意数量的对方数码宝贝（总 DP 在上限内）将其消灭",
        ),
    }
    ex2_012("EX2-012") {
        PLAY_GUILMON_GATE: PromptRef (
            "Play 1 [Guilmon] from your hand or trash without paying its memory cost?",
                "自分の手札またはトラッシュから「ギルモン」を1枚コストを支払わずに登場させる？",
                "從我方手牌或廢卡區不需耗費消耗值登場 1 張「基爾獸」？",
                "从我方手牌或废弃区不支付费用登场1张“基尔兽”？",
        ),
        PLAY_TAKATO_GATE: PromptRef (
            "Play 1 [Takato Matsuki] from your hand or trash without paying its memory cost?",
                "自分の手札またはトラッシュから「松田啓人」を1枚コストを支払わずに登場させる？",
                "從我方手牌或廢卡區不需耗費消耗值登場 1 張「松田啟人」？",
                "从我方手牌或废弃区不支付费用登场1张“松田启人”？",
        ),
        DIGIVOLVE_DELETE_PROMPT: PromptRef (
            "Choose 1 of your opponent's Digimon with 10000 DP or less to delete",
                "消滅させるDP10000以下の相手のデジモンを1体選ぶ",
                "選擇要消滅的對方 1 隻 DP值10000以下的數碼寶貝",
                "选择要消灭的对方1只DP不高于10000的数码宝贝",
        ),
    }
    ex2_014("EX2-014") {
        BOUNCE_PICK: PromptRef (
            "Choose 1 of your opponent's level 4 or lower Digimon with no digivolution cards to return to its owner's hand",
                "持ち主の手札に戻す、進化元のないLv.4以下の相手のデジモンを1体選ぶ",
                "選擇 1 隻沒有進化元的對方 Lv.4 以下數碼寶貝放回其持有者手牌",
                "选择 1 只没有进化源的对方等级不高于Lv.4的数码宝贝放回到其持有者手牌",
        ),
    }
    ex2_016("EX2-016") {
        PLAY_GATE: PromptRef (
            "Play 1 level 3 Digimon card from 1 of your blue Digimon's digivolution cards without paying its memory cost?",
                "青の自分のデジモン1体の進化元から、Lv.3のデジモンカード1枚をコストを支払わずに登場させる？",
                "從我方 1 隻藍色數碼寶貝的進化元中，1 張 Lv.3數碼寶貝卡不需耗費消耗值登場？",
                "从我方 1 只蓝色数码宝贝的进化源中，不支付费用登场 1 张 Lv.3数码宝贝卡牌？",
        ),
        UNDER_PICK: PromptRef (
            "Choose 1 level 3 Digimon card from 1 of your blue Digimon's digivolution cards to play without paying its memory cost",
                "コストを支払わずに登場させる、青の自分のデジモン1体の進化元にあるLv.3のデジモンカードを1枚選ぶ",
                "從我方 1 隻藍色數碼寶貝的進化元中，選擇要不需耗費消耗值登場的 1 張 Lv.3數碼寶貝卡",
                "从我方 1 只蓝色数码宝贝的进化源中，选择要不支付费用登场的 1 张 Lv.3数码宝贝卡牌",
        ),
    }
    ex2_019("EX2-019") {
        GROUP_NAMED_CARD: HeadingRef (
            "card with [Kyubimon], [Taomon], or [Sakuyamon] in its name",
                "名称に「キュウビモン」か「タオモン」か「サクヤモン」を含むカード",
                "名稱包含「九尾狐獸」或「祭師獸」或「沙古牙獸」的卡片",
                "名称中包含“九尾兽”或“道士兽”或“咲耶兽”的卡牌",
        ),
        GROUP_RIKA: HeadingRef (
            "[Rika Nonaka]",
                "「牧野留姫」",
                "「牧野留姬」",
                "“牧野留姬”",
        ),
        REVEAL_NAMED_PROMPT: PromptRef (
            "Choose 1 card with [Kyubimon], [Taomon], or [Sakuyamon] in its name to add to your hand",
                "手札に加える名称に「キュウビモン」/「タオモン」/「サクヤモン」を含むカードを1枚選ぶ",
                "選擇 1 張名稱包含「九尾狐獸」/「祭師獸」/「沙古牙獸」的卡片加入手牌",
                "选择 1 张名称中包含“九尾兽”/“道士兽”/“咲耶兽”的卡牌加入手牌",
        ),
        REVEAL_RIKA_PROMPT: PromptRef (
            "Choose 1 [Rika Nonaka] among the revealed cards to add to your hand",
                "オープンしたカードから、手札に加える「牧野留姫」を1枚選ぶ",
                "從翻開的卡片中選擇 1 張「牧野留姬」加入手牌",
                "从翻开的卡片中选择 1 张“牧野留姬”加入手牌",
        ),
    }
    ex2_021("EX2-021") {
        REVEAL_PROMPT: PromptRef (
            "Choose 1 Option card with [Plug-In] in its name to add to your hand",
                "手札に加える名称に「プラグイン」を含むオプションカードを1枚選ぶ",
                "選擇 1 張名稱包含「外掛程式」的行動卡加入手牌",
                "选择 1 张名称中包含“插件”的选项卡牌加入手牌",
        ),
        DEBUFF_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to get -2000 DP for the turn",
                "このターンDP-2000する相手のデジモンを1体選ぶ",
                "選擇對方 1 隻數碼寶貝在這個回合 DP值-2000",
                "选择对方1只数码宝贝在本回合DP-2000",
        ),
    }
    ex2_022("EX2-022") {
        UNSUSPEND_GATE: PromptRef (
            "Trash the top card of your security stack to unsuspend this Digimon?",
                "自分のセキュリティを上から1枚破棄して、このデジモンをアクティブにする？",
                "從我方安全區最上面廢除 1 張卡片，使此數碼寶貝置為活動狀態？",
                "丢弃我方安防区最上方的 1 张卡牌，将此数码宝贝转换为活跃状态？",
        ),
    }
    ex2_023("EX2-023") {
        PLAY_RIKA_GATE: PromptRef (
            "Play 1 [Rika Nonaka] from your hand without paying its memory cost?",
                "自分の手札から、「牧野留姫」1枚をコストを支払わずに登場する？",
                "從手牌不需耗費消耗值登場 1 張「牧野留姬」？",
                "从手牌不支付费用登场 1 张“牧野留姬”？",
        ),
        DEBUFF_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to get -2000 DP for the turn",
                "このターンDP-2000する相手のデジモンを1体選ぶ",
                "選擇1隻對方數碼寶貝，這個回合DP值-2000",
                "选择1只对方数码宝贝，本回合DP-2000",
        ),
    }
    ex2_024("EX2-024") {
        UNSUSPEND_PICK: PromptRef (
            "Choose 1 of your Digimon to unsuspend",
                "アクティブにする自分のデジモンを1体選ぶ",
                "選擇我方 1 隻數碼寶貝置為活動狀態",
                "选择我方1只数码宝贝转换为活跃状态",
        ),
        RETURN_PICK: PromptRef (
            "For each of your Tamers, choose 1 Option card with [Plug-In] in its name to return from your trash to your hand",
                "自分のテイマー1体ごとに、自分のトラッシュから手札に戻す名称に「プラグイン」を含むオプションカード1枚を選ぶ",
                "每有 1 隻我方馴獸師，選擇我方廢卡區中要放回手牌的 1 張名稱包含「外掛程式」的行動卡",
                "我方场上每存在1张驯兽师，选择我方废弃区中要放回到手牌的1张名称中包含“插件”的选项卡牌",
        ),
        DEBUFF_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to get -3000 DP for the turn",
                "このターンDP-3000する相手のデジモンを1体選ぶ",
                "選擇對方 1 隻數碼寶貝在這個回合 DP值-3000",
                "选择对方1只数码宝贝在本回合DP-3000",
        ),
    }
    ex2_027("EX2-027") {
        SUSPEND_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to suspend",
                "レストさせる相手のデジモンを1体選ぶ",
                "選擇要使其休息的 1 隻對方數碼寶貝",
                "选择要转换为休息状态的 1 只对方数码宝贝",
        ),
    }
    ex2_029("EX2-029") {
        SUSPEND_PICK: PromptRef (
            "Choose your opponent's Digimon to suspend (1 for each green Tamer you have in play)",
                "レストさせる相手のデジモンを選ぶ（緑の自分のテイマー1体ごとに1体）",
                "選擇要使其休息的對方數碼寶貝（我方每有 1 隻綠色馴獸師選 1 隻）",
                "选择要转换为休息状态的对方数码宝贝（我方的场上每存在 1 张绿色驯兽师选 1 只）",
        ),
        RETURN_PICK: PromptRef (
            "Choose 1 of your opponent's suspended Digimon with DP ≤ this Digimon's DP to return to its owner's hand",
                "このデジモンのDP以下のレスト状態の相手のデジモンを1体、持ち主の手札に戻す",
                "選擇 1 隻 DP值不高於此數碼寶貝的DP值、處於休息狀態的對方數碼寶貝，放回其持有者手牌",
                "选择 1 只 DP不高于此数码宝贝DP、处于休息状态的对方数码宝贝，放回其持有者手牌",
        ),
    }
    ex2_031("EX2-031") {
        DP_PICK: PromptRef (
            "Choose 1 of your Digimon to get +3000 DP until the end of your opponent's next turn. Japanese text takes priority; the printed English omits next.",
                "次の相手のターン終了時までDP+3000する自分のデジモンを1体選ぶ",
                "選擇我方 1 隻數碼寶貝，使其在下一個對方回合結束前DP值+3000",
                "选择我方 1 只数码宝贝，使其直到下个对方的回合结束时为止DP+3000",
        ),
    }
    ex2_032("EX2-032") {
        GROUP_BLACK_TAMER: HeadingRef (
            "black Tamer card",
                "黒のテイマーカード",
                "黑色馴獸師卡",
                "黑色驯兽师卡牌",
        ),
        ADD_TAMER: PromptRef (
            "Choose 1 black Tamer card to add to your hand",
                "手札に加える黒のテイマーカードを1枚選ぶ",
                "選擇 1 張要加入手牌的黑色馴獸師卡",
                "选择 1 张要加入手牌的黑色驯兽师卡牌",
        ),
    }
    ex2_035("EX2-035") {
        PLAY_RYO_GATE: PromptRef (
            "Play 1 [Ryo Akiyama] from your hand without paying its memory cost?",
                "手札から「秋山遼」を1枚、コストを支払わずに登場させる？",
                "從手牌不需耗費消耗值登場 1 張「秋山遼」？",
                "从手牌不支付费用登场 1 张“秋山辽”？",
        ),
        DEDIGIVOLVE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to De-Digivolve 1",
                "≪退化1≫する相手のデジモンを1体選ぶ",
                "選擇要進行 《退化1》的 1 隻對方數碼寶貝",
                "选择要进行 《退化1》的 1 只对方数码宝贝",
        ),
    }
    ex2_037("EX2-037") {
        DEDIGIVOLVE_PICK: PromptRef (
            "Choose an opponent's Digimon that unsuspended to De-Digivolve 1.",
                "アクティブになった相手のデジモン1体を選び、≪退化1≫。",
                "選擇本次置為活動狀態的對方 1 隻數碼寶貝，使其《退化1》。",
                "选择本次转换为活跃状态的对方 1 只数码宝贝，使其《退化1》。",
        ),
    }
    ex2_038("EX2-038") {
        MODE_PROMPT: PromptRef (
            "Activate 1 effect: this Digimon gets +2000 DP for the turn / Unsuspend this Digimon / Delete 1 opponent Digimon (play cost 5 or less)",
                "1つ選ぶ：このターンこのデジモンをDP+2000／このデジモンをアクティブにする／登場コスト5以下の相手のデジモンを1体消滅させる",
                "選擇1項效果：這個回合此數碼寶貝DP值+2000／將此數碼寶貝置為活動狀態／消滅1隻登場消耗值5以下的對方數碼寶貝",
                "选择1个效果：本回合此数码宝贝DP+2000／将此数码宝贝转换为活跃状态／消灭1只登场费用不高于5的对方数码宝贝",
        ),
        MODE_DP_PLUS: PromptRef (
            "This Digimon gets +2000 DP for the turn",
                "このターンの間、このデジモンをDP+2000",
                "此回合內，此數碼寶貝的DP值+2000",
                "本回合中，此数码宝贝的DP+2000",
        ),
        MODE_UNSUSPEND: PromptRef (
            "Unsuspend this Digimon",
                "このデジモンをアクティブにする",
                "此數碼寶貝置為活動狀態",
                "将此数码宝贝转换为活跃状态",
        ),
        MODE_DELETE: PromptRef (
            "Delete 1 of your opponent's Digimon with a play cost of 5 or less",
                "登場コスト5以下の相手のデジモン1体を消滅させる",
                "消滅對方1隻登場消耗值5以下的數碼寶貝",
                "消灭对方1只登场费用不高于5的数码宝贝",
        ),
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with a play cost of 5 or less to delete",
                "消滅させる、登場コスト5以下の相手のデジモンを1体選ぶ",
                "選擇要消滅的 1 隻登場消耗值5以下的對方數碼寶貝",
                "选择要消灭的 1 只登场费用不高于5的对方数码宝贝",
        ),
    }
    ex2_039("EX2-039") {
        GROUP_BEELZEMON_DIGIMON: HeadingRef (
            "Digimon card with [Beelzemon] in its name",
                "名称に「ベルゼブモン」を含むデジモンカード",
                "名稱包含「墮天地獄獸」的數碼寶貝卡",
                "名称中包含“别西卜兽”的数码宝贝卡牌",
        ),
        GROUP_AI_AND_MAKO: HeadingRef (
            "[Ai & Mako]",
                "「アイ＆マコト」",
                "「小愛&阿真」",
                "“爱&诚”",
        ),
        MILL_GATE: PromptRef (
            "Trash up to 3 cards from the top of your deck? (if activated, at least 1)",
                "自分のデッキの上から3枚まで破棄する？（発動するなら1枚以上）",
                "從我方卡組最上面廢除至多 3 張卡片？（發動則至少 1 張）",
                "从我方卡组最上方丢弃最多3张卡牌？（发动则至少1张）",
        ),
        MILL_COUNT: PromptRef (
            "Choose how many cards to trash from the top of your deck (1-3)",
                "自分のデッキの上から何枚破棄するか選ぶ（1〜3）",
                "選擇要從我方卡組最上面廢除幾張卡片（1-3）",
                "选择要从我方卡组最上方丢弃几张卡牌（1-3）",
        ),
        REVEAL_BEELZEMON: PromptRef (
            "Add 1 Digimon card with [Beelzemon] in its name among the revealed cards to your hand",
                "オープンしたカードから、名称に「ベルゼブモン」を含むデジモンカードを1枚手札に加える",
                "從翻開的卡片中將 1 張名稱包含「墮天地獄獸」的數碼寶貝卡加入手牌",
                "从翻开的卡牌中将1张名称中包含“别西卜兽”的数码宝贝卡牌加入手牌",
        ),
        REVEAL_AIMAKO: PromptRef (
            "Add 1 [Ai & Mako] among the revealed cards to your hand",
                "オープンしたカードから、「アイ＆マコト」を1枚手札に加える",
                "從翻開的卡片中將 1 張「小愛&阿真」加入手牌",
                "从翻开的卡牌中将1张“爱&诚”加入手牌",
        ),
    }
    ex2_040("EX2-040") {
        MILL_GATE: PromptRef (
            "Trash the top 2 cards of your deck?",
                "自分のデッキの上から2枚破棄する？",
                "從我方卡組最上面廢除 2 張卡片？",
                "丢弃我方卡组最上方的 2 张卡牌？",
        ),
    }
    ex2_041("EX2-041") {
        RETURN_PICK: PromptRef (
            "Return 1 purple Digimon card or 1 purple Tamer card from your trash to your hand",
                "自分のトラッシュから、紫のデジモンカードまたは紫のテイマーカードを1枚手札に戻す",
                "從我方廢卡區將 1 張紫色數碼寶貝卡或 1 張紫色馴獸師卡放回手牌",
                "从我方废弃区将 1 张紫色数码宝贝卡牌或 1 张紫色驯兽师卡牌放回手牌",
        ),
    }
    ex2_042("EX2-042") {
        TRASH_TWO_PROMPT: PromptRef (
            "Choose 2 cards in your hand to trash",
                "破棄する自分の手札を2枚選ぶ",
                "選擇我方 2 張手牌廢除",
                "选择我方2张手牌丢弃",
        ),
        INHERITED_GATE: PromptRef (
            "Trash 1 card in your hand to gain 1 memory?",
                "自分の手札を1枚破棄してメモリー+1？",
                "廢除我方 1 張手牌，記憶體+1？",
                "丢弃我方1张手牌，内存值+1？",
        ),
        INHERITED_PICK: PromptRef (
            "Choose 1 card in your hand to trash",
                "破棄する自分の手札を1枚選ぶ",
                "選擇我方 1 張手牌廢除",
                "选择我方1张手牌丢弃",
        ),
    }
    ex2_043("EX2-043") {
        SELF_TRASH_PICK: PromptRef (
            "Choose cards in your hand to trash until you have 5 left",
                "手札が5枚になるまで、破棄する手札を選ぶ",
                "選擇手牌廢除，直到剩 5 張",
                "选择手牌丢弃，直到剩 5 张",
        ),
        UNSUSPEND_GATE: PromptRef (
            "When one of your effects trashes a card in your hand, unsuspend 1 of your Digimon?",
                "自分の効果で自分の手札を破棄したとき、自分のデジモンを1体アクティブにする？",
                "因我方的效果而廢除我方的手牌時，使我方 1 隻數碼寶貝置為活動狀態？",
                "当因我方的效果丢弃我方的手牌时，将我方的 1 只数码宝贝转换为活跃状态？",
        ),
        UNSUSPEND_PICK: PromptRef (
            "Choose 1 of your Digimon to unsuspend",
                "アクティブにする自分のデジモンを1体選ぶ",
                "選擇要置為活動狀態的我方 1 隻數碼寶貝",
                "选择要转换为活跃状态的我方 1 只数码宝贝",
        ),
    }
    ex2_044("EX2-044") {
        PLAY_IMPMON_GATE: PromptRef (
            "Play 1 [Impmon] from your trash without paying its memory cost?",
                "自分のトラッシュから、「インプモン」1枚をコストを支払わずに登場する？",
                "從我方廢卡區不需耗費消耗值登場 1 張「小妖獸」？",
                "从我方废弃区不支付费用登场1张“小妖兽”？",
        ),
        MILL_GATE: PromptRef (
            "Trash the top 2 cards of your deck?",
                "デッキの上から2枚破棄する？",
                "從卡組最上面廢除 2 張卡片？",
                "从卡组最上方丢弃 2 张卡牌？",
        ),
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to delete (level 3 or lower, +1 per 10 cards in your trash)",
                "消滅させる相手のデジモンを1体選ぶ（Lv.3以下、トラッシュ10枚ごとに+1）",
                "選擇要消滅的 1 隻對方數碼寶貝（Lv.3以下，我方廢卡區每有10張卡片，此Lv.上限+1）",
                "选择要消灭的 1 只对方数码宝贝（等级不高于Lv.3，我方废弃区每有10张卡牌，此Lv.上限+1）",
        ),
    }
    ex2_045("EX2-045") {
        SUSPEND_GATE: PromptRef (
            "Suspend Calumon to ＜Draw 1＞, gain 1 memory, and have 1 of your Digimon get +3000 DP for the turn?",
                "「クルモン」をレストさせて、≪1ドロー≫し、メモリー+1、このターンの間、自分のデジモン1体をDP+3000？",
                "使「古樂獸」休息，《1抽》，記憶體+1，在這個回合，我方 1 隻數碼寶貝的DP值+3000？",
                "将“古乐兽”转换为休息状态，《抽1张卡》，内存值+1，且本回合中，我方 1 只数码宝贝的DP+3000？",
        ),
        BUFF_PICK: PromptRef (
            "Choose 1 of your Digimon to get +3000 DP for the turn",
                "このターンの間DP+3000する、自分のデジモンを1体選ぶ",
                "選擇在這個回合DP值+3000的我方 1 隻數碼寶貝",
                "选择在本回合中DP+3000的我方 1 只数码宝贝",
        ),
    }
    ex2_047("EX2-047") {
        GROUP_ADR02_SEARCHER: HeadingRef (
            "[ADR-02 Searcher]",
                "「ADR-02=サーチャー」",
                "「ADR-02=搜索者」",
                "“ADR-02=搜索者”",
        ),
        GROUP_D_REAPER_TRAIT: HeadingRef (
            "card with [D-Reaper] in its traits",
                "特徴に「デ・リーパー」を持つカード",
                "擁有「數碼死神」特徵的卡片",
                "拥有“数码死神”特征的卡牌",
        ),
        ADD_SEARCHER_PROMPT: PromptRef (
            "Add 1 [ADR-02 Searcher] among the revealed cards to your hand",
                "オープンしたカードから「ADR-02=サーチャー」を1枚手札に加える",
                "從翻開的卡片中將 1 張「ADR-02=搜索者」加入手牌",
                "从翻开的卡牌中将1张“ADR-02=搜索者”加入手牌",
        ),
        ADD_DREAPER_PROMPT: PromptRef (
            "Add 1 card with [D-Reaper] in its traits among the revealed cards to your hand",
                "オープンしたカードから、特徴に「デ・リーパー」を持つカードを1枚手札に加える",
                "從翻開的卡片中將 1 張擁有「數碼死神」特徵的卡片加入手牌",
                "从翻开的卡牌中将 1 张拥有“数码死神”特征的卡牌加入手牌",
        ),
    }
    ex2_048("EX2-048") {
        GATE_PROMPT: PromptRef (
            "Place 1 of your [ADR-02 Searcher]s from play or your hand under 1 of your [Mother D-Reaper]s as its bottom digivolution card?",
                "自分の「ADR-02=サーチャー」1体か手札の「ADR-02=サーチャー」1枚を、自分の「マザー デ・リーパー」1体の進化元の1番下に置く？",
                "將我方 1 隻「ADR-02=搜索者」或手牌中 1 張「ADR-02=搜索者」放在我方 1 隻「母型數碼死神」的進化元最下面？",
                "将我方1只“ADR-02=搜索者”或手牌中1张“ADR-02=搜索者”置于我方1只“母型数码死神”的进化源最下方？",
        ),
        HOST_PROMPT: PromptRef (
            "Choose 1 of your [Mother D-Reaper]s to place an [ADR-02 Searcher] under as its bottom digivolution card",
                "「ADR-02=サーチャー」を進化元の1番下に置く、自分の「マザー デ・リーパー」1体を選ぶ",
                "選擇我方 1 隻「母型數碼死神」，將「ADR-02=搜索者」放在其進化元最下面",
                "选择我方1只“母型数码死神”，将“ADR-02=搜索者”置于其进化源最下方",
        ),
        SOURCE_PROMPT: PromptRef [legacy_field_order] (
            "Choose 1 of your [ADR-02 Searcher]s to place (from play or your hand)",
                "置く自分の「ADR-02=サーチャー」1体か手札の「ADR-02=サーチャー」1枚を選ぶ",
                "選擇要放置的我方 1 隻「ADR-02=搜索者」或手牌中 1 張「ADR-02=搜索者」",
                "选择要放置的我方1只“ADR-02=搜索者”或手牌中1张“ADR-02=搜索者”",
        ),
    }
    ex2_049("EX2-049") {
        SUSPEND_GATE_PROMPT: PromptRef (
            "Suspend this Digimon to reveal the top 5 cards of your deck, place 1 [ADR-02 Searcher] among them as 1 of your [Mother D-Reaper]'s bottom digivolution card, and return the rest to the bottom of your deck in any order?",
                "このデジモンをレストさせて、自分のデッキの上から5枚オープンし、その中の「ADR-02=サーチャー」1枚を自分の「マザー デ・リーパー」1体の進化元の1番下に置き、残ったカードを好きな順番でデッキの下に戻す？",
                "使此數碼寶貝休息，從我方卡組最上面翻開 5 張卡片，將其中 1 張「ADR-02=搜索者」放置在我方 1 隻「母型數碼死神」的進化元最下面，並將其餘卡片依任意順序放回卡組下面？",
                "将此数码宝贝转换为休息状态，翻开我方卡组最上方的 5 张卡牌，将其中 1 张“ADR-02=搜索者”置于我方 1 只“母型数码死神”的进化源最下方，并将剩余的卡牌自选顺序放回到卡组最下方？",
        ),
        SEARCHER_PROMPT: PromptRef (
            "Choose 1 [ADR-02 Searcher] among the revealed cards to place as 1 of your [Mother D-Reaper]'s bottom digivolution card",
                "オープンしたカードから、自分の「マザー デ・リーパー」1体の進化元の1番下に置く「ADR-02=サーチャー」を1枚選ぶ",
                "從翻開的卡片中選擇 1 張「ADR-02=搜索者」，放置在我方 1 隻「母型數碼死神」的進化元最下面",
                "从翻开的卡牌中选择 1 张“ADR-02=搜索者”，置于我方 1 只“母型数码死神”的进化源最下方",
        ),
        HOST_PROMPT: PromptRef (
            "Choose 1 of your [Mother D-Reaper] to place the [ADR-02 Searcher] under as its bottom digivolution card",
                "「ADR-02=サーチャー」を進化元の1番下に置く自分の「マザー デ・リーパー」を1体選ぶ",
                "選擇要將「ADR-02=搜索者」放置在其進化元最下面的我方 1 隻「母型數碼死神」",
                "选择要将“ADR-02=搜索者”置于其进化源最下方的我方 1 只“母型数码死神”",
        ),
    }
    ex2_051("EX2-051") {
        GATE_PROMPT: PromptRef (
            "Suspend this Digimon to delete 1 opponent Digimon with DP ≤ this Digimon's DP?",
                "このデジモンをレストさせることで、DPがこのデジモン以下の相手のデジモンを1体消滅させる？",
                "使此數碼寶貝休息，消滅對方 1 隻 DP值在此數碼寶貝的 DP值以下的數碼寶貝？",
                "将此数码宝贝转换为休息状态，消灭 1 只 DP 不高于此数码宝贝的对方数码宝贝？",
        ),
        DELETE_PROMPT: PromptRef (
            "Choose 1 opponent Digimon with DP ≤ this Digimon's DP to delete",
                "消滅させる、DPがこのデジモン以下の相手のデジモンを1体選ぶ",
                "選擇要消滅的對方 1 隻 DP值在此數碼寶貝的 DP值以下的數碼寶貝",
                "选择要消灭的 1 只 DP 不高于此数码宝贝的对方数码宝贝",
        ),
    }
    ex2_053("EX2-053") {
        PLAY_PICK: PromptRef (
            "Choose a revealed card with the [D-Reaper] trait with play cost 10 or less to play without paying the cost (or decline)",
                "オープンした特徴に「デ・リーパー」を持つ登場コスト10以下のカードをコストを支払わず登場させる（しなくてもよい）",
                "選擇要不需耗費消耗值登場的 1 張翻開、擁有「數碼死神」特徵、登場消耗值 10 以下的卡片（可不選）",
                "选择要不支付费用登场的 1 张翻开的、拥有“数码死神”特征且登场费用不高于10的卡牌（可不选）",
        ),
    }
    ex2_055("EX2-055") {
        ALT_COST_GATE: PromptRef (
            "Trash 7 or more digivolution cards from the bottom of 1 of your [Mother D-Reaper] to set this Digimon's play cost to 0?",
                "自分の「マザー デ・リーパー」1体の進化元を下から7枚以上破棄して、このデジモンの登場コストを0にする？",
                "從下面廢除我方 1 隻「母型數碼死神」的進化元 7 張以上，使此數碼寶貝耗費的登場消耗值為 0？",
                "丢弃我方 1 只“母型数码死神”进化源下方的 7 张或更多卡牌，使此数码宝贝需支付的登场费用变为 0？",
        ),
        ALT_COST_HOST: PromptRef (
            "Choose 1 of your [Mother D-Reaper] to trash 7 or more digivolution cards from the bottom",
                "進化元を下から7枚以上破棄する自分の「マザー デ・リーパー」を1体選ぶ",
                "選擇我方 1 隻「母型數碼死神」，從下面廢除其進化元 7 張以上",
                "选择我方 1 只“母型数码死神”，丢弃其进化源下方的 7 张或更多卡牌",
        ),
        ALT_COST_DECLARE: PromptRef (
            "Declare how many digivolution cards to trash from the bottom (7 or more)",
                "進化元の下から破棄する枚数を宣言する（7枚以上）",
                "宣告要從下面廢除的進化元張數（7 張以上）",
                "宣言要从下方丢弃的进化源张数（7 张或更多）",
        ),
        ATTACK_GATE: PromptRef (
            "Place 2 [ADR-02 Searcher] cards from your trash in any order as this Digimon's bottom digivolution cards to unsuspend it?",
                "自分のトラッシュの「ADR-02=サーチャー」2枚をこのデジモンの進化元の下に好きな順番で置いて、このデジモンをアクティブにする？",
                "將我方廢卡區中的 2 張「ADR-02=搜索者」依任意順序放置在此數碼寶貝的進化元最下面，使此數碼寶貝置為活動狀態？",
                "将我方废弃区中的 2 张“ADR-02=搜索者”自选顺序置于此数码宝贝进化源最下方，将此数码宝贝转换为活跃状态？",
        ),
        PLACE_PICK: PromptRef (
            "Choose 2 [ADR-02 Searcher] cards in your trash to place in any order as this Digimon's bottom digivolution cards", "このデジモンの進化元の下に好きな順番で置く、自分のトラッシュの「ADR-02=サーチャー」2枚を選ぶ", "選擇我方廢卡區中 2 張「ADR-02=搜索者」，依任意順序放置在此數碼寶貝的進化元最下面", "选择我方废弃区中 2 张“ADR-02=搜索者”，自选顺序置于此数码宝贝进化源最下方",
        ),
    }
    ex2_056("EX2-056") {
        SUSPEND_GATE: PromptRef (
            "Suspend this [Takato Matsuki] to gain 1 memory?",
                "この「松田啓人」をレストさせることで、メモリー+1？",
                "使此「松田啟人」休息，記憶體+1？",
                "将此“松田启人”转换为休息状态，并使内存值+1？",
        ),
    }
    ex2_057("EX2-057") {
        SUSPEND_GATE: PromptRef (
            "Suspend this Tamer to trash the bottom digivolution card of 1 of your opponent's Digimon?",
                "このテイマーをレストさせることで、相手のデジモン1体の進化元を下から1枚破棄する？",
                "使此馴獸師休息，從最下面廢除對方 1 隻數碼寶貝的進化元卡 1 張？",
                "将此驯兽师转换为休息状态，丢弃对方1只数码宝贝最下方的1张进化源？",
        ),
        TARGET_PICK: PromptRef (
            "Choose 1 opponent Digimon to trash its bottom digivolution card",
                "進化元を下から1枚破棄する相手のデジモン1体を選ぶ",
                "選擇對方 1 隻數碼寶貝，從最下面廢除其進化元卡 1 張",
                "选择对方1只数码宝贝，丢弃其最下方的1张进化源",
        ),
    }
    ex2_058("EX2-058") {
        PLAY_LEOMON_GATE: PromptRef (
            "Play 1 [Leomon] from your hand without paying its memory cost?",
                "自分の手札から「レオモン」1枚をコストを支払わずに登場させる？",
                "從我方手牌中，1 張「獅子獸」不需耗費消耗值登場？",
                "从我方的手牌中，不支付费用登场 1 张“狮子兽”？",
        ),
        SUSPEND_GATE: PromptRef (
            "Suspend this Tamer to draw 1 card?",
                "このテイマーをレストさせることで、≪1ドロー≫する？",
                "使此馴獸師休息，並《1抽》？",
                "将此驯兽师转换为休息状态，并《抽1张卡》？",
        ),
    }
    ex2_059("EX2-059") {
        PLAY_LOPMON_GATE: PromptRef (
            "Play 1 [Lopmon] from your hand without paying its memory cost?",
                "自分の手札から、「ロップモン」1枚をコストを支払わずに登場する？",
                "從手牌不需耗費消耗值登場 1 張「黑大耳獸」？",
                "从手牌不支付费用登场 1 张“垂耳兔兽”？",
        ),
    }
    ex2_060("EX2-060") {
        SUSPEND_GATE: PromptRef (
            "Suspend Rika Nonaka to use 1 Option card with [Plug-In] in its name from your hand without paying its cost?",
                "牧野留姫をレストさせることで、自分の手札から名称に「プラグイン」を含むオプションカード1枚をコストを支払わずに使用する？",
                "使牧野留姬休息，從我方手牌不需耗費消耗值使用 1 張名稱包含「外掛程式」的行動卡？",
                "将牧野留姫转换为休息状态，从我方手牌不支付费用使用1张名称中包含“插件”的选项卡牌？",
        ),
        USE_PICK: PromptRef (
            "Choose 1 Option card with [Plug-In] in its name in your hand to use without paying the cost",
                "コストを支払わずに使用する、自分の手札の名称に「プラグイン」を含むオプションカード1枚を選ぶ",
                "選擇我方手牌中要不需耗費消耗值使用的 1 張名稱包含「外掛程式」的行動卡",
                "选择我方手牌中要不支付费用使用的1张名称中包含“插件”的选项卡牌",
        ),
    }
    ex2_061("EX2-061") {
        SUSPEND_GATE: PromptRef (
            "Suspend Henry Wong to suspend 1 of your opponent's Digimon?",
                "李健良をレストさせることで、相手のデジモンを1体レストさせる？",
                "使李健良休息，使 1 隻對方數碼寶貝休息？",
                "将李健良转换为休息状态，使 1 只对方数码宝贝转换为休息状态？",
        ),
        SUSPEND_TARGET: PromptRef (
            "Choose 1 of your opponent's Digimon to suspend",
                "レストさせる相手のデジモンを1体選ぶ",
                "選擇要使其休息的 1 隻對方數碼寶貝",
                "选择要转换为休息状态的 1 只对方数码宝贝",
        ),
    }
    ex2_062("EX2-062") {
        GROUP_DRAMON_OR_JUSTIMON: HeadingRef (
            "card with [Dramon] or [Justimon] in its name",
                "名称に「ドラモン」か「ジャスティモン」を含むカード",
                "名稱包含「龍獸」或「裁決獸」的卡片",
                "名称中包含“龙兽”或“正义兽”的卡牌",
        ),
        ADD_PROMPT: PromptRef (
            "Choose 1 card with [Dramon] or [Justimon] in its name to add to your hand",
                "手札に加える、名称に「ドラモン」か「ジャスティモン」を含むカードを1枚選ぶ",
                "選擇 1 張名稱包含「龍獸」或「裁決獸」的卡片加入手牌",
                "选择 1 张名称中包含“龙兽”或“正义兽”的卡牌加入手牌",
        ),
        SUSPEND_GATE: PromptRef (
            "Suspend this [Ryo Akiyama] to give that attacking black Digimon +1000 DP until the end of your opponent's turn?",
                "この「秋山遼」をレストさせることで、次の相手のターン終了時まで、そのアタックしている黒のデジモンをDP+1000する？",
                "使此「秋山遼」休息，使該攻擊中的黑色數碼寶貝在下一個對方回合結束前DP值+1000？",
                "将此“秋山辽”转换为休息状态，使该攻击中的黑色数码宝贝直到下个对方的回合结束时为止DP+1000？",
        ),
    }
    ex2_063("EX2-063") {
        SUSPEND_GATE: PromptRef (
            "Suspend Kazu Shioda to draw 1 card, then trash 1 card in your hand?",
                "塩田博和をレストさせることで、1枚ドローし、自分の手札を1枚破棄する？",
                "使鹽田博和休息，《1抽》，之後廢除我方 1 張手牌？",
                "将盐田博和转换为休息状态，《抽1张卡》，此后丢弃我方1张手牌？",
        ),
    }
    ex2_064("EX2-064") {
        COST_GATE: PromptRef (
            "When 1 of your Digimon would digivolve from level 5 to level 6, delete 1 of your Digimon to reduce the digivolution cost by 3?",
                "Lv.5の自分のデジモンがLv.6に進化するとき、自分のデジモンを1体消滅させて、支払う進化コストを-3する？",
                "我方 Lv.5的數碼寶貝進化到 Lv.6時，消滅我方 1 隻數碼寶貝，使耗費的進化消耗值-3？",
                "当我方的 Lv.5数码宝贝将要进化成 Lv.6时，消灭我方的 1 只数码宝贝，使需支付的进化费用-3？",
        ),
        DELETE_PICK: PromptRef (
            "Choose 1 of your Digimon to delete",
                "消滅させる自分のデジモンを1体選ぶ",
                "選擇要消滅的我方 1 隻數碼寶貝",
                "选择要消灭的我方 1 只数码宝贝",
        ),
    }
    ex2_065("EX2-065") {
        SUSPEND_GATE: PromptRef (
            "Suspend this [Ai & Mako] to trash the top card of your deck? Then, if the attacking Digimon is [Beelzemon], you may digivolve it into [Beelzemon Blast Mode] in your trash for a digivolution cost of 3.",
                "この「アイ＆マコト」をレストさせて、自分のデッキの上から1枚破棄する？その後、アタックしているデジモンが「ベルゼブモン」なら、そのデジモンを自分のトラッシュの「ベルゼブモン：ブラストモード」に進化コスト3で進化できる。",
                "使此「小愛&阿真」休息，從我方卡組最上面廢除1張卡片？之後，若攻擊中的數碼寶貝是「墮天地獄獸」，可將該數碼寶貝耗費進化消耗值3進化成我方廢卡區中的「墮天地獄獸：爆裂形態」。",
                "将此“爱&诚”转换为休息状态，丢弃我方卡组最上方的1张卡牌？此后，若进行攻击的是“别西卜兽”，可以支付3进化费用将该数码宝贝进化成我方废弃区中的“别西卜兽：疾风形态”。",
        ),
        DIGIVOLVE_PICK: PromptRef (
            "Choose the [Beelzemon Blast Mode] in your trash to digivolve into",
                "進化先となるトラッシュの「ベルゼブモン：ブラストモード」を選ぶ",
                "選擇要進化成的廢卡區「墮天地獄獸：爆裂形態」",
                "选择要进化成的废弃区「别西卜兽：疾风形态」",
        ),
    }
    ex2_066("EX2-066") {
        BUFF_PICK: PromptRef (
            "Choose 1 of your Digimon to gain ＜Security Attack +1＞ for the turn",
                "ターン終了まで≪セキュリティアタック+1≫を得る、自分のデジモンを1体選ぶ",
                "選擇我方 1 隻數碼寶貝，在這個回合獲得《安全區攻擊+1》",
                "选择我方1只数码宝贝，在本回合获得《安防攻击+1》",
        ),
        SEC_TAMER_PICK: PromptRef (
            "Choose 1 revealed Tamer card to add to your hand",
                "手札に加える、オープンしたテイマーカードを1枚選ぶ",
                "選擇 1 張翻開的馴獸師卡加入手牌",
                "选择 1 张翻开的驯兽师卡牌加入手牌",
        ),
    }
    ex2_067("EX2-067") {
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with 3000 DP or less to delete",
                "DP3000以下の相手のデジモンを1体選んで消滅させる",
                "選擇要消滅的 1 隻DP值3000以下的對方數碼寶貝",
                "选择要消灭的 1 只DP不高于3000的对方数码宝贝",
        ),
    }
    ex2_068("EX2-068") {
        TARGET_PICK: PromptRef (
            "Choose 1 of your Digimon to gain ＜Jamming＞ and be unblockable this turn",
                "このターン、≪ジャミング≫を得て相手にブロックされなくなる自分のデジモンを1体選ぶ",
                "選擇 1 隻我方數碼寶貝，這個回合獲得《干擾》且無法遭到格擋",
                "选择 1 只我方数码宝贝，本回合获得《干扰》且无法被阻挡",
        ),
    }
    ex2_069("EX2-069") {
        UNSUSPEND_PICK: PromptRef (
            "Choose 1 of your Digimon with [Leomon] or [Beelzemon] in its name to unsuspend",
                "アクティブにする、名称に「レオモン」/「ベルゼブモン」を含む自分のデジモンを1体選ぶ",
                "選擇我方 1 隻名稱包含「獅子獸」或「墮天地獄獸」的數碼寶貝置為活動狀態",
                "选择我方1只名称中包含“狮子兽”或“别西卜兽”的数码宝贝转换为活跃状态",
        ),
    }
    ex2_070("EX2-070") {
        DV_TARGET: PromptRef (
            "Choose 1 Digimon card in your hand that this Digimon can digivolve into for a digivolution cost of 3 or less, without paying its digivolution cost",
                "このデジモンが進化コスト3以下で進化できる手札のデジモンカードを1枚選び、コストを支払わずに進化する",
                "選擇我方手牌中 1 張此數碼寶貝能以進化消耗值3以下進化的數碼寶貝卡，不需耗費消耗值進化",
                "选择我方手牌中 1 张此数码宝贝能以进化费用不高于3进化的数码宝贝卡牌，不支付费用进化",
        ),
        DV_SOURCE: PromptRef (
            "Choose up to 1 of your Digimon to digivolve into a Digimon card in your hand that it can digivolve into for a digivolution cost of 3 or less, without paying its digivolution cost",
                "自分のデジモンを1体まで選び、手札の進化コスト3以下で進化できるデジモンカードにコストを支払わずに進化する",
                "選擇至多 1 隻我方數碼寶貝，不需耗費消耗值進化成我方手牌中能以進化消耗值3以下進化的數碼寶貝卡",
                "选择最多 1 只我方数码宝贝，不支付费用进化成我方手牌中能以进化费用不高于3进化的数码宝贝卡牌",
        ),
    }
    ex2_071("EX2-071") {
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to delete (level 4 or lower, +1 per 10 cards in your trash)",
                "消滅させる相手のデジモンを1体選ぶ（Lv.4以下、トラッシュ10枚ごとに+1）",
                "選擇要消滅的 1 隻對方數碼寶貝（Lv.4以下，我方廢卡區每有10張卡片，此Lv.上限+1）",
                "选择要消灭的 1 只对方数码宝贝（等级不高于Lv.4，我方废弃区每有10张卡牌，此Lv.上限+1）",
        ),
    }
    ex2_072("EX2-072") {
        SOURCE_PICK: PromptRef (
            "Choose 1 of your Digimon to digivolve",
                "進化させる自分のデジモンを1体選ぶ",
                "選擇要進化的我方 1 隻數碼寶貝",
                "选择要进化的我方1只数码宝贝",
        ),
        TARGET_PICK: PromptRef (
            "Choose 1 revealed non-white Digimon card to digivolve into without paying the cost, or skip",
                "コストを支払わずに進化先となる、オープンした白以外のデジモンカード1枚を選ぶ（進化しないこともできる）",
                "選擇要不需耗費消耗值進化成的 1 張翻開的白色以外數碼寶貝卡，或略過",
                "选择要不支付费用进化成的1张翻开的白色以外数码宝贝卡牌，或跳过",
        ),
        ADD_PICK: PromptRef (
            "Choose 1 revealed Digimon card to add to your hand",
                "手札に加える、オープンしたデジモンカードを1枚選ぶ",
                "選擇 1 張翻開的數碼寶貝卡加入手牌",
                "选择 1 张翻开的数码宝贝卡牌加入手牌",
        ),
        SEC_PLAY_GATE: PromptRef (
            "Play 1 Tamer card from your hand without paying its memory cost?",
                "自分の手札からテイマーカードを1枚コストを支払わず登場させる？",
                "從我方手牌不需耗費消耗值登場 1 張馴獸師卡？",
                "从我方手牌不支付费用登场1张驯兽师卡牌？",
        ),
    }
    ex2_074("EX2-074") {
        MILL_DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's level 4 or lower Digimon to delete",
                "消滅させるLv.4以下の相手のデジモンを1体選ぶ",
                "選擇要消滅的 1 隻對方Lv.4以下數碼寶貝",
                "选择要消灭的 1 只对方等级不高于Lv.4的数码宝贝",
        ),
    }
    ex3_003("EX3-003") {
        ADD_PROMPT: PromptRef (
            "Add 1 revealed Digimon card with [Dragon], [saur] or [Ceratopsian] in any of its traits to your hand",
                "オープンしたカードから特徴に「竜」を含むデジモンカードを1枚手札に加える",
                "從翻開的卡片中將 1 張含有「龍」特徵的數碼寶貝卡片加入手牌",
                "从翻开的卡牌中将 1 张特征中包含“龙”的数码宝贝卡牌加入手牌",
        ),
    }
    ex3_004("EX3-004") {
        PAY_GATE: PromptRef (
            "Trash 1 card with [Imperialdramon] in its name or the Free trait from your hand to ＜Draw 2＞?",
                "自分の手札から名称に「インペリアルドラモン」を含むカードか特徴に「フリー」を持つカードを1枚破棄して≪2ドロー≫する？",
                "從我方手牌廢除 1 張名稱包含「帝皇龍甲獸」或擁有「自由種」特徵的卡片，並《2抽》？",
                "从我方手牌丢弃1张名称中包含“帝皇龙甲兽”或拥有“自由”特征的卡牌，并《抽2张卡》？",
        ),
        TRASH_PICK: PromptRef (
            "Choose 1 card with [Imperialdramon] in its name or the Free trait in your hand to trash",
                "破棄する、自分の手札の名称に「インペリアルドラモン」を含むか特徴に「フリー」を持つカード1枚を選ぶ",
                "選擇我方手牌中要廢除的 1 張名稱包含「帝皇龍甲獸」或擁有「自由種」特徵的卡片",
                "选择我方手牌中要丢弃的1张名称中包含“帝皇龙甲兽”或拥有“自由”特征的卡牌",
        ),
    }
    ex3_005("EX3-005") {
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with 3000 DP or less to delete",
                "消滅させるDP3000以下の相手のデジモンを1体選ぶ",
                "選擇要消滅的 1 隻DP值3000以下的對方數碼寶貝",
                "选择要消灭的 1 只 DP 不高于 3000 的对方数码宝贝",
        ),
    }
    ex3_007("EX3-007") {
        GROUP_DRAGON_TRAIT_DIGIMON: HeadingRef (
            "Digimon card with [Rock Dragon], [Earth Dragon], [Bird Dragon], [Machine Dragon], or [Sky Dragon] in its traits",
                "特徴に「岩竜型」か「地竜型」か「鳥竜型」か「機竜型」か「天竜型」を持つデジモンカード",
                "擁有「岩龍型」或「地龍型」或「鳥龍型」或「機龍型」或「天龍型」特徵的數碼寶貝卡",
                "拥有“岩龙型”或“地龙型”或“鸟龙型”或“机龙型”或“天龙型”特征的数码宝贝卡牌",
        ),
        GROUP_HINA_KURIHARA: HeadingRef (
            "[Hina Kurihara]",
                "「栗原ヒナ」",
                "「栗原陽菜」",
                "“栗原阳菜”",
        ),
        ADD_TRAIT_PROMPT: PromptRef (
            "Add 1 revealed Digimon card with [Rock Dragon], [Earth Dragon], [Bird Dragon], [Machine Dragon], or [Sky Dragon] in its traits to your hand",
                "オープンしたカードから特徴に「岩竜型」か「地竜型」か「鳥竜型」か「機竜型」か「天竜型」を持つデジモンカードを1枚手札に加える",
                "從翻開的卡片中將 1 張擁有「岩龍型」或「地龍型」或「鳥龍型」或「機龍型」或「天龍型」特徵的數碼寶貝卡加入手牌",
                "从翻开的卡牌中将 1 张拥有“岩龙型”或“地龙型”或“鸟龙型”或“机龙型”或“天龙型”特征的数码宝贝卡牌加入手牌",
        ),
        ADD_HINA_PROMPT: PromptRef (
            "Add 1 revealed [Hina Kurihara] to your hand",
                "オープンしたカードから「栗原ヒナ」を1枚手札に加える",
                "從翻開的卡片中將 1 張「栗原陽菜」加入手牌",
                "从翻开的卡牌中将1张“栗原阳菜”加入手牌",
        ),
    }
