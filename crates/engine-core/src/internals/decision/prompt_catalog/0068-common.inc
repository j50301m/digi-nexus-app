    common("shared") {
        RETURN_REVEALED_PICK: PromptRef (
            "Return each revealed card to the deck top or bottom, in the chosen order",
            "オープンした各カードをデッキの上か下に、選んだ順番で戻す",
            "選擇每張翻開卡放回卡組上面或下面，並指定順序",
            "选择每张翻开的卡牌放回卡组最上方或最下方，并指定顺序",
        ),
        RETURN_REVEALED_TOP: PromptRef (
            "Return to deck top", "デッキの上に戻す", "放回卡組上面", "放回卡组最上方",
        ),
        RETURN_REVEALED_BOTTOM: PromptRef (
            "Return to deck bottom", "デッキの下に戻す", "放回卡組下面", "放回卡组最下方",
        ),
        GROUP_RETURN_REVEALED_TOP: PromptRef (
            "Deck top (first chosen nearest the top)", "デッキの上（最初に選んだカードが一番上）", "卡組上面（先選的靠上）", "卡组最上方（先选的靠上）",
        ),
        GROUP_RETURN_REVEALED_BOTTOM: PromptRef (
            "Deck bottom (first chosen nearest the top)", "デッキの下（最初に選んだカードが上側）", "卡組下面（先選的靠上）", "卡组最下方（先选的靠上）",
        ),
        RETURN_REVEALED_POSITION: RevealedPrompt ("Revealed card {position} ({number}): return it to the top of your deck? (No = bottom)", "オープンした{position}枚目（{number}）をデッキの上に戻す？（いいえ＝下）", "第 {position} 張翻開卡（{number}）：放回我方卡組上面？（否＝下面）", "第 {position} 张翻开卡（{number}）：放回我方卡组最上方？（否＝最下方）"),
        GROUP_BLAST_DNA_FIELD: HeadingRef (
            "1 of your specified Digimon",
                "指定の自分のデジモン1体",
                "我方1隻指定的數碼寶貝",
                "我方1只指定的数码宝贝",
        ),
        GROUP_BLAST_DNA_HAND: HeadingRef (
            "1 specified card in the hand",
                "手札の指定のカード1枚",
                "手牌中1張指定的卡片",
                "手牌中1张指定的卡牌",
        ),
        BLAST_DIGIVOLVE_PROMPT: PromptRef (
            "Choose one of your Digimon to Blast Digivolve into this card without paying the cost",
                "コストを支払わずにこのカードにブラスト進化させる自分のデジモンを1体選ぶ",
                "選擇 1 隻我方數碼寶貝，不需耗費消耗值以《BLAST進化》進化成此卡",
                "选择 1 只我方数码宝贝，不支付费用以《突风进化》进化成此卡",
        ),
        OPTIONAL_DIGIVOLVE_CARD_PICK: PromptRef (
            "Choose a card to digivolve into",
                "進化するカードを選ぶ",
                "選擇要進化成的卡片",
                "选择要进化成的卡牌",
        ),
        PICK: PromptRef (
            "Choose 1 of those Digimon or Tamers to keep in the battle area",
                        "バトルエリアに残す、そのデジモンかテイマー1体を選ぶ",
                        "從那些數碼寶貝或馴獸師中，選擇 1 隻留在戰鬥區",
                        "从那些数码宝贝或驯兽师中，选择 1 只留在战斗区",
        ),
        GROUP_THIS_DIGIMON: HeadingRef (
            "This Digimon", "このデジモン", "此數碼寶貝", "此数码宝贝",
        ),
        GROUP_YOUR_OTHER_DIGIMON: HeadingRef (
            "any of your other Digimon",
                "他の自分のデジモン",
                "我方其他數碼寶貝",
                "我方其它数码宝贝",
        ),
        ADD_TO_HAND_PROMPT: PromptRef (
            "Choose a card from those revealed to add to your hand",
                "オープンしたカードから手札に加えるカードを1枚選ぶ",
                "從翻開的卡片中選擇 1 張加入手牌",
                "从翻开的卡片中选择 1 张加入手牌",
        ),
        DRAW_TRASH_PROMPT: PromptRef (
            "Choose a card in your hand to trash",
                "破棄する手札を1枚選ぶ",
                "選擇 1 張手牌廢除",
                "选择 1 张手牌丢弃",
        ),
        RETURN_FROM_TRASH_PROMPT: PromptRef (
            "Choose a Digimon in your trash to return to your hand",
                "手札に戻すトラッシュのデジモンを1体選ぶ",
                "選擇 1 張廢卡區的數碼寶貝放回手牌",
                "选择 1 张废弃区的数码宝贝放回手牌",
        ),
        PLAY_FREE_GATE_PROMPT: PromptRef (
            "Play the revealed card without paying its cost?",
                "オープンしたカードをコストを支払わずに登場させる？",
                "不需耗費消耗值登場翻開的卡片？",
                "不支付费用登场翻开的卡片？",
        ),
        PLAY_FREE_PICK_PROMPT: PromptRef (
            "Choose the revealed card to play without paying its cost",
                "コストを支払わずに登場させる、オープンしたカードを選ぶ",
                "選擇要不需耗費消耗值登場的翻開的卡片",
                "选择要不支付费用登场的翻开的卡片",
        ),
        PLAY_FROM_ZONE_PROMPT: PromptRef (
            "Choose a card to play for free (or decline)",
                "コストを支払わず登場させるカードを選ぶ（しなくてもよい）",
                "選擇 1 張不需耗費消耗值登場的卡片（可不選）",
                "选择 1 张不支付费用登场的卡片（可不选）",
        ),
        GATED_PLAY_PICK_PROMPT: PromptRef (
            "Choose which card to play for free",
                "コストを支払わず登場させるカードを選ぶ",
                "選擇要不需耗費消耗值登場的卡片",
                "选择要不支付费用登场的卡片",
        ),
        PLACE_UNDER_GATE_PROMPT: PromptRef (
            "Place this Digimon under one of your Digimon as a digivolution card?",
                "このデジモンを自分のデジモンの下に進化元として置く？",
                "將此數碼寶貝置於我方數碼寶貝下面作為進化元？",
                "将此数码宝贝置于我方数码宝贝下方作为进化源？",
        ),
        PLACE_UNDER_HOST_PROMPT: PromptRef (
            "Choose which of your Digimon to place this under",
                "下に置く自分のデジモンを選ぶ",
                "選擇要置於其下面的我方數碼寶貝",
                "选择要置于其下方的我方数码宝贝",
        ),
        DNA_GATE_PROMPT: PromptRef (
            "DNA digivolve this Digimon with another of your Digimon?",
                "このデジモンと自分の他のデジモンでジョグレス進化する？",
                "用此數碼寶貝與我方另 1 隻數碼寶貝進行合體進化？",
                "用此数码宝贝与我方另 1 只数码宝贝进行 合步进化？",
        ),
        DNA_SET_PROMPT: PromptRef (
            "Choose the Digimon card to DNA digivolve into and your other Digimon to DNA digivolve with this Digimon",
                "ジョグレス進化先のデジモンカードと、このデジモンと共にジョグレス進化させる自分の他のデジモンを選ぶ",
                "選擇要合體進化成的數碼寶貝卡，以及與此數碼寶貝一起合體進化的我方另 1 隻數碼寶貝",
                "选择要合步进化成的数码宝贝卡牌，以及与此数码宝贝一起合步进化的我方另 1 只数码宝贝",
        ),
        REVEAL_ROLES_WINDOW: PromptRef (
            "Choose the revealed cards for each action",
                "オープンしたカードから各項目のカードを選ぶ",
                "從翻開的卡片中，為每個項目選卡",
                "从翻开的卡片中，为每个项目选卡",
        ),
        MATERIAL_SAVE_TAMER_PROMPT: PromptRef (
            "Choose 1 of your Tamers to place the saved digivolution cards under",
                "保存するデジモンカードを置く自分のテイマーを1体選ぶ",
                "選擇 1 隻我方馴獸師，將儲存的進化元卡放置在其下面",
                "选择 1 张我方驯兽师，将保存的进化源卡牌置于其下方",
        ),
        TRAINING_GATE: PromptRef (
            "Suspend this Digimon to place your deck's top card face down as its bottom digivolution card?",
                "このデジモンをレストさせて、自分のデッキの上から1枚をこのデジモンの進化元の下に裏向きで置く？",
                "使此數碼寶貝休息，從我方卡組最上面將 1 張卡片背面朝上放置在此數碼寶貝的進化元下面？",
                "将此数码宝贝转换为休息状态，并将我方卡组最上方的 1 张卡牌正面朝下置于此数码宝贝的进化源最下方？",
        ),
        EGG_DIGIVOLVE_HAND_GATE: PromptRef (
            "Digivolve into a Digimon card of the matching trait in your hand with the digivolution cost reduced by 1?",
                "手札の該当特徴のデジモンカードに進化コスト-1で進化する？",
                "以進化消耗值 -1 進化成手牌 1 張對應特徵的數碼寶貝卡？",
                "以进化费用 -1 进化成手牌 1 张对应特征的数码宝贝卡牌？",
        ),
        EGG_DIGIVOLVE_HAND_PICK: PromptRef (
            "Choose the Digimon card in your hand to digivolve into (digivolution cost reduced by 1)",
                "進化先の手札のデジモンカードを選ぶ（進化コスト-1）",
                "選擇要進化成的手牌數碼寶貝卡（進化消耗值 -1）",
                "选择要进化成的手牌数码宝贝卡牌（进化费用 -1）",
        ),
        PLACE_ONE_HAND_FACEDOWN: PromptRef (
            "Choose 1 card in your hand to place FACE DOWN as a digivolution card",
                "進化元カードとして裏向きで置く手札のカードを1枚選ぶ",
                "選擇 1 張手牌，背面朝上作為進化元卡放置",
                "选择 1 张手牌，面朝下作为进化源卡放置",
        ),
        PLACE_ONE_TRASH_DIGIMON_FACEDOWN: PromptRef (
            "Choose 1 Digimon card in your trash to place FACE DOWN as a digivolution card",
                "進化元カードとして裏向きで置くトラッシュのデジモンカードを1枚選ぶ",
                "選擇 1 張廢卡區的數碼寶貝卡，背面朝上作為進化元卡放置",
                "选择 1 张废弃区的数码宝贝卡牌，面朝下作为进化源卡放置",
        ),
        GROUP_DM_CARD: HeadingRef (
            "card with the [DM] trait",
                "特徴に「DM」を持つカード",
                "擁有「DM」特徵的卡片",
                "拥有“DM”特征的卡牌",
        ),
        REVEAL_ADD_DM: PromptRef (
            "Add 1 [DM] trait card among the revealed cards to your hand",
                "オープンしたカードから[DM]特徴のカード1枚を手札に加える",
                "從翻開的卡片中選擇 1 張[DM]特徵的卡加入手牌",
                "从翻开的卡片中选择 1 张[DM]特征的卡加入手牌",
        ),
        PLACE_VERX_FACEDOWN: PromptRef (
            "Choose 1 revealed card to place FACE DOWN as a digivolution card",
                "進化元カードとして裏向きで置く、オープンしたカードを1枚選ぶ",
                "選擇 1 張翻開的卡，背面朝上作為進化元卡放置",
                "选择 1 张翻开的卡，面朝下作为进化源卡放置",
        ),
        PLACE_VERX_HOST: PromptRef (
            "Choose 1 of your [DM] Digimon to place the face-down card under",
                "裏向きのカードを下に置く自分の[DM]デジモン1体を選ぶ",
                "選擇 1 隻我方[DM]數碼寶貝，將背面朝上的卡置於其下面",
                "选择 1 只我方[DM]数码宝贝，将面朝下的卡置于其下方",
        ),
        CS_CYCLE_GATE: PromptRef (
            "CS-cycle: place this Digimon's top card as its bottom digivolution card, then draw 1?",
                "このデジモンの一番上のカードを一番下の進化元カードとして置き、1枚ドローしますか？",
                "把此數碼寶貝最上面的卡置於其最下面作為進化元卡，然後抽 1 張？",
                "把此数码宝贝最上方的卡牌置于其最下方作为进化源卡牌，然后抽 1 张？",
        ),
        LIBERATOR_PLAY_GATE: PromptRef (
            "Play 1 [LIBERATOR] card with play cost 4 or less from your hand or trash without paying the cost?",
                "手札かトラッシュから特徴に「リベレイター」を持つコスト4以下のカードを1枚コストを支払わずに登場させる？",
                "從手牌或廢卡區不需耗費消耗值登場 1 張消耗值 4 以下、擁有「界放者」特徵的卡片？",
                "从手牌或废弃区不支付费用登场 1 张登场费用不高于 4、拥有“界放者”特征的卡牌？",
        ),
        TRASH_PUPPET_GATE: PromptRef (
            "Trash 1 [Puppet] card from your hand to draw 2 cards?",
                "手札の特徴に「パペット型」を持つカードを1枚破棄してカードを2枚引く？",
                "廢除 1 張手牌中擁有「玩偶型」特徵的卡片以抽 2 張卡？",
                "丢弃 1 张手牌中拥有“玩偶型”特征的卡牌以抽 2 张卡？",
        ),
        TRASH_PUPPET_PICK: PromptRef (
            "Choose a [Puppet] card in your hand to trash",
                "破棄する、手札の特徴に「パペット型」を持つカードを1枚選ぶ",
                "選擇 1 張手牌中擁有「玩偶型」特徵的卡片廢除",
                "选择 1 张手牌中拥有“玩偶型”特征的卡牌丢弃",
        ),
        ADVENTURE_ALLIANCE_PICK: PromptRef (
            "Choose 1 of your Digimon to gain ＜Alliance＞ for the turn",
                "ターン終了まで≪連携≫を得る自分のデジモンを1体選ぶ",
                "選擇 1 隻我方數碼寶貝，獲得《聯手》直到回合結束",
                "选择 1 只我方数码宝贝，获得《联协》直到回合结束",
        ),
        ADVENTURE_ATTACKER_PICK: PromptRef (
            "Choose the Digimon that attacks",
                "アタックするデジモンを選ぶ",
                "選擇發動攻擊的數碼寶貝",
                "选择发动攻击的数码宝贝",
        ),
        SW_ALLIANCE_PICK: PromptRef (
            "Choose 1 of your other [SW] trait Digimon to gain ＜Alliance＞ for the turn and attack",
                "≪連携≫を得てアタックする自分の他の[SW]のデジモンを1体選ぶ",
                "選擇要獲得《聯手》並攻擊的我方其他 [SW] 特徵數碼寶貝 1 隻",
                "选择要获得《联协》并攻击的我方其他 [SW] 特征数码宝贝 1 只",
        ),
        PLUG_IN_LINK_GATE: PromptRef (
            "Link this card to 1 of your Digimon without paying the cost?",
                "このカードを自分のデジモン1体にコストを支払わずにリンクする？",
                "不需耗費消耗值將此卡連線至我方 1 隻數碼寶貝？",
                "不支付费用将此卡链接至我方 1 只数码宝贝？",
        ),
        PLUG_IN_LINK_TARGET: PromptRef (
            "Choose the Digimon to link this card to",
                "このカードをリンクするデジモンを選ぶ",
                "選擇此卡要連線的數碼寶貝",
                "选择此卡要链接的数码宝贝",
        ),
        GLOWING_DAWN_TRASH_GATE: PromptRef (
            "Trash the bottom face-down card from under one of your Tamers, to play or use 1 [Glowing Dawn] trait card from your hand with the cost reduced by 3?",
                "自分のテイマーの下にある裏向きのカードを下から1枚破棄して、手札から特徴「グローイングドーン」を持つカード1枚を支払うコスト-3で登場/使用する？",
                "從最下面廢除 1 張我方馴獸師下面背面朝上的卡片，從手牌以消耗值 -3 登場/使用 1 張擁有「灼熱黎明」特徵的卡片？",
                "丢弃我方驯兽师下方正面朝下的卡牌中最下方的 1 张，以需支付的费用 -3 从手牌登场/使用 1 张拥有“光辉黎明”特征的卡牌？",
        ),
        GLOWING_DAWN_PLAY_PICK: PromptRef (
            "Choose the [Glowing Dawn] trait card to play or use with the cost reduced by 3",
                "支払うコスト-3で登場/使用する、特徴「グローイングドーン」を持つカードを1枚選ぶ",
                "選擇要以消耗值 -3 登場/使用的「灼熱黎明」特徵卡片",
                "选择要以需支付的费用 -3 登场/使用的“光辉黎明”特征卡牌",
        ),
        GLOWING_DAWN_EOA_GATE: PromptRef (
            "Trash the bottom face-down card from under one of your Tamers to unsuspend this Digimon?",
                "自分のテイマーの下にある裏向きのカードを下から1枚破棄して、このデジモンをアクティブにする？",
                "從最下面廢除 1 張我方馴獸師下面背面朝上的卡片，將此數碼寶貝置為活動狀態？",
                "丢弃我方驯兽师下方正面朝下的卡牌中最下方的 1 张，将此数码宝贝转换为活跃状态？",
        ),
        SAVE_GATE_PROMPT: PromptRef (
            "＜Save＞: place this card under one of your Tamers?",
                "≪セーブ≫：このカードを自分のテイマーの下に置く？",
                "《儲存》：將此卡置於我方 1 隻馴獸師下面？",
                "《保存》：将此卡置于我方 1 张驯兽师下方？",
        ),
        SAVE_TAMER_PROMPT: PromptRef (
            "Choose 1 of your Tamers to place this card under",
                "このカードを下に置くテイマーを1体選ぶ",
                "選擇要將此卡置於其下面的馴獸師",
                "选择要将此卡置于其下方的驯兽师",
        ),
        DEMON_LORD_GATE_PICK: PromptRef (
            "Choose 1 [Seven Great Demon Lords] card from your trash to place under your [Gate of Deadly Sins]",
                "育成エリアの「大罪の門」の下に置く、トラッシュの特徴に「七大魔王」を持つカードを1枚選ぶ",
                "選擇 1 張我方廢卡區擁有「七大魔王」特徵的卡置於育成區「大罪之門」下面",
                "选择 1 张我方废弃区拥有“七大魔王”特征的卡牌置于养成区“大罪之门”下方",
        ),
        DM_BREED_GATE: PromptRef (
            "By deleting 1 of your Digimon, play 1 [Dark Masters] Digimon from your hand to your empty breeding area for free?",
                "自分のデジモン1体を消滅させ、手札の[ダークマスターズ]デジモン1枚を空の育成エリアにコストを支払わず登場させる？",
                "消滅我方 1 隻數碼寶貝，將手牌 1 張擁有「黑暗四天王」特徵的數碼寶貝不需耗費消耗值登場到空的育成區？",
                "消灭我方 1 只数码宝贝，将手牌 1 张拥有“黑暗四天王”特征的数码宝贝不支付费用登场到空的养成区？",
        ),
        DM_BREED_DELETE: PromptRef (
            "Choose 1 of your Digimon to delete (cost)",
                "消滅する自分のデジモンを1体選ぶ（コスト）",
                "選擇要消滅的我方數碼寶貝 1 隻（費用）",
                "选择要消灭的我方数码宝贝 1 只（费用）",
        ),
        DM_BREED_PLAY: PromptRef (
            "Choose a [Dark Masters] Digimon in your hand to play to the breeding area",
                "育成エリアに登場させる、手札の[ダークマスターズ]デジモンを1枚選ぶ",
                "選擇要登場到育成區的、手牌中擁有「黑暗四天王」特徵的數碼寶貝 1 張",
                "选择要登场到养成区的、手牌中拥有“黑暗四天王”特征的数码宝贝 1 张",
        ),
        GROUP_LV6_OR_HIGHER_CARD: HeadingRef (
            "level 6 or higher cards",
                "Lv.6以上のカード",
                "Lv.6以上的卡片",
                "Lv.6或更高等级的卡牌",
        ),
        REVEAL4_ADD2_LV6: PromptRef (
            "Add 2 level 6 or higher cards among the revealed cards to your hand",
                "オープンしたカードから、Lv.6以上のカード2枚を手札に加える",
                "從翻開的卡片中選擇 2 張Lv.6以上的卡片加入手牌",
                "从翻开的卡牌中选择 2 张Lv.6或更高等级的卡牌加入手牌",
        ),
        DEVA_BREED_PICK: PromptRef (
            "Choose a [Deva] Digimon in your hand to play to the breeding area",
                "育成エリアに登場させる、手札の特徴に「デーヴァ」を持つデジモンを1枚選ぶ",
                "選擇要登場到育成區的、手牌中擁有「十二神將」特徵的數碼寶貝 1 張",
                "选择要登场到养成区的、手牌中拥有“十二神将”特征的数码宝贝 1 张",
        ),
        FRONTIER_HOST_PICK: PromptRef (
            "Choose 1 of your Tamers to place [Hybrid] cards under",
                "「ハイブリッド体」のカードを下に置く自分のテイマーを1体選ぶ",
                "選擇要將「混合體」卡置於其下的我方馴獸師",
                "选择要将“混合体”卡牌置于其下方的我方驯兽师",
        ),
        FRONTIER_PLACE_PICK: PromptRef (
            "Choose a [Hybrid] card (different name) from your hand or trash to place under your Tamer, or stop",
                "テイマーの下に置く、手札かトラッシュの「ハイブリッド体」のカード(異なる名称)を1枚選ぶ、または終了",
                "選擇要置於馴獸師下的手牌或廢卡區「混合體」卡(不同名稱)，或結束",
                "选择要置于驯兽师下方的手牌或废弃区“混合体”卡牌(不同名称)，或结束",
        ),
        FRONTIER_DIGIVOLVE_HOST_PICK: PromptRef (
            "Choose 1 of your Tamers with 5 or more cards under it to digivolve",
                "進化させる進化元が5枚以上の自分のテイマーを1体選ぶ",
                "選擇要進化的進化元 5 張以上的我方馴獸師",
                "选择要进化的进化源有 5 张或更多的我方驯兽师",
        ),
        FRONTIER_DIGIVOLVE_SRC_PICK: PromptRef (
            "Choose the named Digimon card in your hand or trash to digivolve into",
                "進化先にする手札かトラッシュの指定のデジモンカードを1枚選ぶ",
                "選擇進化目標：手牌或廢卡區的指定數碼寶貝卡",
                "选择进化目标：手牌或废弃区的指定数码宝贝卡牌",
        ),
        CARD_PLACEMENT_PICK: PromptRef (
            "Choose a card to place underneath",
                "下に置くカードを選ぶ",
                "選擇要放置在下面的卡片",
                "选择要置于下方的卡牌",
        ),
        TRASH_PREVENT_PICK: PromptRef (
            "Choose 1 of those Digimon to digivolve into this card and prevent its deletion",
                    "このカードに進化させて消滅を防ぐ、そのデジモン1体を選ぶ",
                    "從那些數碼寶貝中，選擇 1 隻進化成此卡並防止消滅",
                    "从那些数码宝贝中，选择 1 只进化为此卡并防止消灭",
        ),
        UNDER_RETURN_PICK: PromptRef (
            "Choose the digivolution cards to return to the bottom of the deck",
                "デッキの下に戻す進化元のカードを選ぶ",
                "選擇要放回卡組下面的進化元卡片",
                "选择要放回卡组最下方的进化源卡牌",
        ),
    }
    engine_ctx("shared") {
        CHOSEN_TRASH_PICK: PromptRef (
            "Choose this Digimon's digivolution cards to trash",
                "破棄するこのデジモンの進化元を選ぶ",
                "選擇要廢除的此數碼寶貝進化元",
                "选择要丢弃的此数码宝贝进化源",
        ),
        DIGIBURST_TRASH_PICK: PromptRef (
            "＜Digi-Burst＞: choose digivolution cards to trash",
                "≪デジバースト≫：破棄する進化元を選ぶ",
                "數碼爆裂：選擇要廢除的進化元",
                "数码爆裂：选择要丢弃的进化源",
        ),
    }
    engine_persistent_test_support("shared") {
        TARGET: PromptRef (
            "Target", "対象", "目標", "目标",
        ),
        AMOUNT: PromptRef (
            "DP reduction", "DPマイナス", "DP減少", "DP减少",
        ),
        REMOVAL: PromptRef (
            "Removal", "除去", "移除", "移除",
        ),
    }
    engine_sim_assembly("shared") {
        UNAVAILABLE: PromptRef (
                "Assembly currently unavailable: no combination fills every material requirement.",
                "現在アセンブリできません：全ての素材条件を満たす組み合わせがありません。",
                "目前無法使用集結：沒有同時滿足所有素材條件的組合。",
                "目前无法使用组装：没有同时满足所有素材条件的组合。",
            ),

        DIFFERENT_LEVELS: PromptRef (
            "Assembly: choose materials with different levels in top-to-bottom order, or decline Assembly",
            "アセンブリ：Lv.の異なる素材を上から下の順で選ぶ（アセンブリしないこともできます）",
            "集結：由上至下選擇Lv.不同的素材，或選擇不使用集結",
            "组装：从上到下选择Lv.数值不同的素材，或选择不使用组装",
        ),
        DIFFERENT_COLORS: PromptRef (
            "Assembly: choose materials that can each supply a different color, in top-to-bottom order, or decline Assembly",
            "アセンブリ：異なる色を1つずつ参照できる素材を上から下の順で選ぶ（アセンブリしないこともできます）",
            "集結：由上至下選擇可各自提供不同顏色的素材，或選擇不使用集結",
            "组装：从上到下选择可各自提供不同颜色的素材，或选择不使用组装",
        ),
        ASSEMBLY_MATERIALS: PromptRef (
            "Assembly: choose all required trash materials, or decline Assembly",
                "アセンブリ：必要なトラッシュの素材を全て選ぶ（アセンブリしないこともできます）",
                "集結：選滿所需的廢卡區素材，或選擇不使用集結",
                "组装：选齐所需的废弃区素材，或选择不使用组装",
        ),
    }
    engine_sim_attack("shared") {
        RAID_RETARGET: PromptRef (
            "＜Raid＞: choose the opponent's Digimon to switch this attack to",
                "≪突進≫：アタック対象を変更する相手のデジモン1体を選ぶ",
                "《突進》：選擇要將這次攻擊改打的對方數碼寶貝",
                "《突进》：选择要将这次攻击改打的对方数码宝贝",
        ),
        FORCE_ATTACK_TARGET: PromptRef (
            "Forced to attack — choose this Digimon's attack target",
                "強制アタック：このデジモンのアタック対象を選ぶ",
                "強制攻擊：選擇此數碼寶貝的攻擊對象",
                "强制攻击：选择此数码宝贝的攻击目标",
        ),
        VORTEX_ATTACK: PromptRef (
            "＜Vortex＞ end-of-turn attack: choose an opponent's Digimon to attack, or decline",
                "≪ヴォルテクス≫ターン終了時のアタック：アタックする相手のデジモン1体を選ぶ／しない",
                "《渦旋》回合結束攻擊：選擇要攻擊的對方數碼寶貝，或不攻擊",
                "《旋风》回合结束攻击：选择要攻击的对方数码宝贝，或不攻击",
        ),
        VORTEX_ATTACK_ANY: PromptRef (
            "＜Vortex＞ end-of-turn attack: choose an opponent's Digimon or the player to attack, or decline",
                "≪ヴォルテクス≫ターン終了時のアタック：アタックする相手のデジモン1体または相手プレイヤーを選ぶ／しない",
                "《渦旋》回合結束攻擊：選擇要攻擊的對方數碼寶貝或玩家，或不攻擊",
                "《旋风》回合结束攻击：选择要攻击的对方数码宝贝或玩家，或不攻击",
        ),
        EXECUTE_ATTACK: PromptRef (
            "＜Execute＞ end-of-turn attack: choose a target (this Digimon is deleted after the attack), or decline",
                "≪エグゼキュート≫ターン終了時のアタック：対象を選ぶ（アタック後このデジモンは消滅）／しない",
                "《執行》回合結束攻擊：選擇攻擊對象（攻擊後此數碼寶貝消滅），或不攻擊",
                "《处决》回合结束攻击：选择攻击目标（攻击后此数码宝贝消灭），或不攻击",
        ),
        ENGAGE_ATTACK: PromptRef (
            "＜Engage＞ end-of-turn attack: choose an opponent's Digimon or the player to attack, or decline",
                "≪急襲≫ターン終了時のアタック：アタックする相手のデジモン1体または相手プレイヤーを選ぶ／しない",
                "《突襲》回合結束攻擊：選擇要攻擊的對方數碼寶貝或玩家，或不攻擊",
                "《急袭》回合结束攻击：选择要攻击的对方数码宝贝或玩家，或不攻击",
        ),
        OPTIONAL_DIGIMON_ATTACK: PromptRef (
            "May attack: choose an opponent's Digimon for this Digimon to attack, or decline",
                "アタックしてよい：このデジモンがアタックする相手のデジモン1体を選ぶ／しない",
                "可攻擊：選擇要讓此數碼寶貝攻擊的對方數碼寶貝，或不攻擊",
                "可攻击：选择要让此数码宝贝攻击的对方数码宝贝，或不攻击",
        ),
        BLITZ_ATTACK: PromptRef (
            "＜Blitz＞: choose an attack target, or decline",
                "≪進撃≫：アタック対象を選ぶ／しない",
                "《進擊》：選擇攻擊對象，或不攻擊",
                "《进击》：选择攻击目标，或不攻击",
        ),
        OPTIONAL_ANY_ATTACK: PromptRef (
            "May attack: choose this Digimon's attack target (the player or a Digimon), or decline",
                "アタックしてよい：このデジモンのアタック対象（プレイヤーかデジモン）を選ぶ／しない",
                "可攻擊：選擇此數碼寶貝的攻擊對象（玩家或數碼寶貝），或不攻擊",
                "可攻击：选择此数码宝贝的攻击目标（玩家或数码宝贝），或不攻击",
        ),
        COLLISION_FORCED_BLOCK: PromptRef (
            "＜Collision＞: the attacking Digimon forces a block — choose 1 ＜Blocker＞ to block with",
                "≪衝突≫：アタック中のデジモンの効果で、ブロック可能なら必ずブロックする——ブロックするブロッカー1体を選ぶ",
                "《衝突》：攻擊中的數碼寶貝強制我方必須格擋，選擇 1 隻要進行格擋的數碼寶貝",
                "《冲突》：攻击中的数码宝贝强制我方必须阻挡，选择 1 只要进行阻挡的数码宝贝",
        ),
        OVERCLOCK_SACRIFICE: PromptRef (
            "＜Overclock＞: you may delete 1 of your Tokens or other matching-trait Digimon even if you cannot attack. If this Digimon can still attack, it attacks the player without suspending.",
                "≪オーバークロック≫：アタックできない場合でも、自分のトークンか同じ特徴を持つ他のデジモン1体を消滅させることを選べる。このデジモンがアタック可能なら、レストせずにプレイヤーへアタックする。",
                "《超頻》：即使無法攻擊，仍可選擇消滅我方 1 隻指示物或同特徵的其他數碼寶貝。若此數碼寶貝仍可攻擊，則不休息地攻擊玩家。",
                "《超频》：即使无法攻击，仍可选择消灭我方 1 张替代卡或同特征的其他数码宝贝。若此数码宝贝仍可攻击，则不转换为休息状态地攻击玩家。",
        ),
        ALLIANCE_ALLY: PromptRef (
            "＜Alliance＞: attack declared — suspend 1 of your other Digimon to add its DP to the attacker for this attack",
                "≪連携≫：アタック宣言中、自分の他のデジモン1体をレストさせ、そのDPをこのアタックの間アタッカーに加える",
                "《聯手》：攻擊宣告中，使我方 1 隻其他數碼寶貝休息，其 DP 加給攻擊者用於本次攻擊結算",
                "《联协》：攻击宣告中，将我方 1 只其他数码宝贝转换为休息状态，其 DP 加给攻击者用于本次攻击结算",
        ),
        COUNTER: PromptRef (
            "Counter timing — you may respond to this attack: activate a field [Counter] effect, or ＜Blast Digivolve＞ an ACE card from your hand (it digivolves immediately, mid-attack). Decline to let the attack proceed",
                "カウンタータイミング — このアタックに対応できます：場の[カウンター]効果を発動、または手札のACEを≪ブラスト進化≫（アタック中に即進化）。しない場合はそのまま進行",
                "反擊時間：可對這次攻擊做出反應，發動場上的[反擊]效果，或讓手牌的 ACE 卡《BLAST進化》（攻擊中直接進化出來）。不需要就按不選，攻擊照常結算",
                "反击时间：可对这次攻击做出反应，发动场上的[反击]效果，或让手牌的 ACE 卡《突风进化》（攻击中直接进化出来）。不需要就按不选，攻击照常结算",
        ),
        UNSUSPEND_TAX_GATE: PromptRef (
            "Trash cards from your hand to unsuspend this Digimon? (If you decline it stays suspended.)",
                "手札を破棄してこのデジモンをアクティブにする？（しない場合はレストのまま）",
                "是否廢除手牌使此數碼寶貝置為活動狀態？（不付則維持休息）",
                "是否丢弃手牌使此数码宝贝转换为活跃状态？（不支付则保持休息）",
        ),
        UNSUSPEND_TAX_TRASH: PromptRef (
            "Choose cards in your hand to trash to unsuspend this Digimon",
                "このデジモンをアクティブにするために破棄する手札を選ぶ",
                "選擇要廢除以將此數碼寶貝置為活動狀態的手牌",
                "选择要丢弃以使此数码宝贝转换为活跃状态的手牌",
        ),
    }
    engine_sim_deletion("shared") {
        DETACH: PromptRef (
            "Choose 1 specified link card to trash and activate Detach, preventing this Digimon from leaving",
            "分離を発揮してこのデジモンをバトルエリアに残すため、破棄する指定のリンクカード1枚を選ぶ",
            "選擇要廢除的 1 張指定連線卡片，發動分離使此數碼寶貝不會離開戰鬥區",
            "选择要丢弃的1张指定链接卡牌，发动分离使此数码宝贝不会离开战斗区",
        ),
        EVADE: PromptRef (
            "＜Evade＞: suspend this Digimon to prevent its deletion?",
                "≪回避≫：このデジモンをレストさせて消滅を無効にする？",
                "《回避》：使此數碼寶貝休息以阻止它被消滅？",
                "《回避》：将此数码宝贝转换为休息状态以阻止它被消灭？",
        ),
        BARRIER: PromptRef (
            "＜Barrier＞: trash the top card of your security stack to prevent this battle deletion?",
                "≪防壁≫：自分のセキュリティを上から1枚破棄してこのバトルによる消滅を無効にする？",
                "《壁壘》：廢除安全區最上面 1 張卡片以阻止這次戰鬥消滅？",
                "《屏障》：丢弃安防区最上方 1 张卡片以阻止这次战斗消灭？",
        ),
        ARMOR_PURGE: PromptRef (
            "＜Armor Purge＞: trash this Digimon's top card to prevent its deletion?",
                "≪アーマー解除≫：このデジモンの一番上を破棄して消滅を無効にする？",
                "《解除裝甲》：廢除此數碼寶貝最上面的卡片以阻止它被消滅？",
                "《装甲解除》：丢弃此数码宝贝最上方的卡牌以阻止它被消灭？",
        ),
        DECOY: PromptRef (
            "Decoy: delete this Digimon to prevent the deletion of 1 other qualifying Digimon?",
                "デコイ：このデジモンを消滅させて、条件に合う他のデジモン1体の消滅を防ぐ？",
                "誘餌：消滅此數碼寶貝，使其他 1 隻符合條件的數碼寶貝不被消滅？",
                "诱饵：消灭此数码宝贝，使其他 1 只符合条件的数码宝贝不被消灭？",
        ),
        DECOY_TARGET: PromptRef (
            "Decoy: choose 1 Digimon whose deletion will be prevented",
                "デコイ：消滅しないデジモン1体を選ぶ",
                "誘餌：選擇 1 隻不被消滅的數碼寶貝",
                "诱饵：选择 1 只不被消灭的数码宝贝",
        ),
        GUARD: PromptRef (
            "＜Guard＞: delete this Digimon to prevent your other Digimon from leaving?",
                "≪守護≫：このデジモンを消滅させて、他の自分のデジモンの離脱を防ぐ？",
                "《守護》：消滅此數碼寶貝，使其他我方數碼寶貝不離場？",
                "《守护》：消灭此数码宝贝，使其他我方数码宝贝不离场？",
        ),
        SCAPEGOAT: PromptRef (
            "＜Scapegoat＞: delete 1 of your other Digimon to prevent this Digimon's deletion?",
                "≪スケープゴート≫：自分の他のデジモン1体を消滅させてこのデジモンの消滅を無効にする？",
                "《替身》：消滅我方 1 隻其他數碼寶貝以阻止此數碼寶貝被消滅？",
                "《替罪》：消灭我方 1 只其他数码宝贝以阻止此数码宝贝被消灭？",
        ),
        DECODE: PromptRef (
            "＜Decode＞: play 1 specified card from this Digimon's digivolution cards without paying the cost?",
                "≪デコード≫：このデジモンの進化元から指定カード1枚をコストを支払わずに登場させる？",
                "《解碼》：從此數碼寶貝的進化元登場 1 張指定卡片（不需耗費消耗值）？",
                "《解码》：从此数码宝贝的进化源登场 1 张指定卡牌（不支付费用）？",
        ),
        DECODE_PICK: PromptRef (
            "＜Decode＞: choose which specified digivolution card to play.",
                "≪デコード≫：登場させる指定の進化元カードを選ぶ。",
                "《解碼》：選擇要登場的指定進化元卡片。",
                "《解码》：选择要登场的指定进化源卡牌。",
        ),
        FRAGMENT: PromptRef (
            "Fragment: trash the required number of this Digimon's digivolution cards to prevent its deletion?",
                "フラグメント：このデジモンの進化元を規定枚数破棄して消滅を無効にする？",
                "破碎：廢除此數碼寶貝規定張數的進化元以阻止它被消滅？",
                "碎片：丢弃此数码宝贝规定张数的进化源以阻止它被消灭？",
        ),
        FRAGMENT_PICK: PromptRef (
            "Fragment: choose the digivolution cards to trash.",
                "フラグメント：破棄する進化元カードを選ぶ。",
                "破碎：選擇要廢除的進化元卡片。",
                "碎片：选择要丢弃的进化源卡牌。",
        ),
        LINK_TRIM: PromptRef (
            "Over the link limit: choose the link card(s) to trash from this Digimon",
                "リンク上限超過：このデジモンから破棄するリンクカードを選ぶ",
                "超過連線上限：選擇要從此數碼寶貝廢除的連線卡",
                "超过链接上限：选择要从此数码宝贝丢弃的链接卡牌",
        ),
        ASCENSION: PromptRef (
            "＜Ascension＞: place this deleted card face down on top of your security stack?",
                "≪天昇≫：消滅したこのカードをセキュリティの上に置く？",
                "《昇天》：將這張被消滅的卡片背面朝上放到我方安全區上面？",
                "《升天》：将这张被消灭的卡片面朝下放到我方安防区最上方？",
        ),
        REACTION_MENU: PromptRef (
            "Multiple reactions can activate for this card's leave — choose one to activate, or none.",
                "このカードの離場に複数のリアクションが発動できます。発動するものを1つ選ぶ（発動しないも可）。",
                "多個反應可對這張卡的離場發動，選擇要發動的 1 個（或都不發動）。",
                "多个反应可对这张卡的离场发动，选择要发动的 1 个（或都不发动）。",
        ),
    }
    engine_sim_digivolve("shared") {
        SPIRIT_PLACE_PROMPT: PromptRef (
            "Choose cards from your hand and trash to place at the bottom of your deck",
                "手札とトラッシュからデッキの下に戻すカードを選ぶ",
                "選擇要從手牌與廢卡區放回卡組下面的卡片",
                "选择要从手牌与废弃区放回卡组最下方的卡牌",
        ),
        DNA_ORDER: PromptRef (
            "Order the DNA digivolution materials: choose the upper stack first; each stack keeps its digivolution cards in order",
                "ジョグレス素材の重なり順を選ぶ（上の束から。各束の進化元の順番は変わりません）",
                "排列合體進化素材：先選上方整疊，各疊原有進化元順序保持不變",
                "排列合步进化素材：先选上方整叠，各叠原有进化源顺序保持不变",
        ),
        DNA_SWITCH_TARGET: PromptRef (
            "You may change the attack target to 1 of your Digimon (or decline)",
                "アタックの対象を自分のデジモン1体に変更してもよい（変更しなくてもよい）",
                "可將攻擊對象變更為我方 1 隻數碼寶貝（也可不變更）",
                "可将攻击目标变更为我方 1 只数码宝贝（也可不变更）",
        ),
        SPIRIT_PERMISSION_PROMPT: PromptRef (
            "Pay the card-placement condition to allow Spirit Evolution?",
                "カードをデッキの下に戻す条件を満たし、テイマーからも進化できるようにする？",
                "支付放回卡組下面的卡片條件，允許從馴獸師進化？",
                "支付放回卡组最下方的卡牌条件，允许从驯兽师进化？",
        ),
        SPIRIT_SOURCE_PROMPT: PromptRef (
            "Choose the card to digivolve",
                "進化させるカードを選ぶ",
                "選擇要進化的卡片",
                "选择要进化的卡牌",
        ),
        DIGIVOLVE_REQUIREMENT_PROMPT: PromptRef (
            "Choose the digivolution requirement to use",
                "使用する進化条件を選ぶ",
                "選擇本次使用的進化條件",
                "选择本次使用的进化条件",
        ),
        DIGISORPTION_PERMISSION_PICK: PromptRef (
            "Choose whose once-per-turn effect to use to suspend an opponent's Digimon for Digisorption",
                "≪吸収進化≫で相手のデジモンをレストさせるために使う［ターンに1回］の効果を選ぶ",
                "選擇要使用哪隻數碼寶貝的每回合一次效果，讓吸收進化改為使對方數碼寶貝休息",
                "选择要使用哪只数码宝贝的每回合一次效果，让吸收进化改为将对方数码宝贝转换为休息状态",
        ),
    }
    engine_sim_effect_box("shared") {
        ACTIVATE_BOX_PICK: PromptRef (
            "Choose the effect to activate",
                "発動する効果を選ぶ",
                "選擇要發動的效果",
                "选择要发动的效果",
        ),
    }
    engine_sim_play("shared") {
        PLAY_REACTIONS: PromptRef (
            "Choose an effect to activate before these cards enter play",
                "登場する前に発揮する効果を選ぶ",
                "選擇要在卡片登場前發揮的效果",
                "选择要在卡牌登场前发动的效果",
        ),
        ARTS_DIGIVOLVE_PICK: PromptRef (
            "＜Arts Digivolve＞: choose 1 of your Digimon to digivolve into this card (decline to trash it as normal)",
                "≪アーツ進化≫：このカードに進化させる自分のデジモンを1体選ぶ（選ばない場合は通常通り破棄）",
                "《技藝進化》：選擇 1 隻要進化為此卡的我方數碼寶貝（不選則照常廢除）",
                "技艺进化：选择 1 只要进化为此卡的我方数码宝贝（不选则照常丢弃）",
        ),
    }
    engine_sim_security("shared") {
        SECURITY_BLAST: PromptRef (
            "＜Blast Digivolve＞: digivolve 1 of your Digimon into this revealed security card for free? Choose one, or decline",
                "≪ブラスト進化≫：オープンしたセキュリティのこのカードに自分のデジモン1体をコストを支払わず進化させる？選ぶ／しない",
                "《BLAST進化》：將我方 1 隻數碼寶貝不需耗費消耗值進化成這張翻開的安全區卡？選擇一隻，或不發動",
                "《突风进化》：将我方 1 只数码宝贝不支付费用进化成这张翻开的安防区卡？选择一只，或不发动",
        ),
    }
    lm_020("LM-020") {
        PAY: PromptRef (
            "Place 1 Digimon as its owner's top security card to reveal the opponent's security?",
            "デジモン1体を持ち主のセキュリティの上に置いて相手のセキュリティをオープンする？",
            "要將 1 隻數碼寶貝放到其持有者的安全區上面，翻開對方全數安全區卡片嗎？",
            "是否将 1 只数码宝贝置于其持有者的安防区最上方，翻开对方所有安防卡牌？",
        ),
        PLACE: PromptRef (
            "Choose 1 Digimon to place as its owner's top security card (this Digimon is allowed)",
            "持ち主のセキュリティの上に置くデジモン1体を選ぶ（このデジモンも選べる）",
            "選擇 1 隻數碼寶貝放到其持有者的安全區上面（可選此數碼寶貝）",
            "选择 1 只数码宝贝置于其持有者的安防区最上方（可以选择此数码宝贝）",
        ),
        DECLARE: PromptRef (
            "Declare 1 card category, then reveal the top card of the opponent's deck",
            "カードカテゴリー1つを宣言して相手のデッキの上から1枚オープンする",
            "宣告 1 種卡片種類，之後翻開對方卡組最上面的 1張卡片",
            "宣言 1 种卡牌类别，此后翻开对方卡组最上方的 1张卡牌",
        ),
        DIGIMON: PromptRef ("Digimon card", "デジモンカード", "數碼寶貝卡", "数码宝贝卡牌"),
        EGG: PromptRef ("Digi-Egg card", "デジタマカード", "數碼蛋卡", "数码蛋卡牌"),
        TAMER: PromptRef ("Tamer card", "テイマーカード", "馴獸師卡", "驯兽师卡牌"),
        OPTION: PromptRef ("Option card", "オプションカード", "行動卡", "选项卡牌"),
        RETURN: PromptRef (
            "Return the revealed card to the top or bottom of the opponent's deck",
            "オープンしたカードを相手のデッキの上か下に戻す",
            "將翻開的卡片放回對方卡組上面或下面",
            "将翻开的卡牌放回到对方卡组最上方或最下方",
        ),
        TOP: PromptRef ("Top of opponent's deck", "相手のデッキの上", "對方卡組上面", "对方卡组最上方"),
        BOTTOM: PromptRef ("Bottom of opponent's deck", "相手のデッキの下", "對方卡組下面", "对方卡组最下方"),
    }
    engine_sim_security_ops("shared") {
        SECURITY_DECK_TOP_PICK: PromptRef (
            "Choose 1 revealed security card to place on top of its owner's deck",
            "オープンしたセキュリティから持ち主のデッキの上に置く1枚を選ぶ",
            "從翻開的安全區卡片選擇 1 張，放到其持有者的卡組上面",
            "从翻开的安防卡选择 1 张，放到其持有者的卡组最上方",
        ),

        SECURITY_TRASH_PICK: PromptRef (
            "Choose 1 of the revealed security cards to trash",
                "オープンしたセキュリティのカードから破棄する1枚を選ぶ",
                "從翻開的安全區卡片中選擇 1 張廢除",
                "从翻开的安防卡中选择 1 张丢弃",
        ),
    }
    engine_sim_triggers("shared") {
        TOP_CARD: PromptRef ("top card", "一番上のカード", "頂卡", "顶牌"),

        IMMEDIATE_REACTIONS: PromptRef (
            "Choose an immediate effect to activate first",
                "先に発揮する即時型効果を選ぶ",
                "選擇要先發揮的立即效果",
                "选择要先发动的即时型效果",
        ),
        PENDING_PICKER_PROMPT: PromptRef (
            "Multiple effects triggered at the same time — choose which one to resolve first.",
                "複数の効果が同時にトリガーしました。先に解決する効果を選んでください。",
                "多個效果同時觸發，選擇要先結算哪一個。",
                "多个效果同时触发，选择要先结算哪一个。",
        ),
    }
    engine_sim_turn("shared") {
        FUTURE_PLAY_GATE: PromptRef (
            "Play this card from your trash for free? (scheduled by the deleted Digimon)",
                "予約されたカードをトラッシュからコストを支払わずに登場させる？",
                "要從廢卡區不需耗費消耗值登場這張預定的卡片嗎？",
                "要从废弃区不支付费用登场这张预定的卡牌吗？",
        ),
        FUTURE_PLAY_PICK: PromptRef (
            "Choose which copy to play for free",
                "コストを支払わずに登場させるカードを選ぶ",
                "選擇要不需耗費消耗值登場的卡片",
                "选择要不支付费用登场的卡牌",
        ),
    }
    engine_sim_under_cards("shared") {
        DE_DIGIVOLVE_DECLARE: PromptRef (
            "Choose the De-Digivolve count",
                "≪退化≫の枚数を選ぶ",
                "選擇退化張數",
                "选择退化张数",
        ),
    }
    engine_sim_xros_link("shared") {
        XROS_LINE: PromptRef (
            "Choose which DigiXros requirement line to use",
                "どのデジクロス条件を使うか選んでください",
                "選擇要使用哪一條數碼合體條件",
                "选择要使用哪一条数码合体条件",
        ),
        XROS_OPTIONAL_MATERIALS: PromptRef (
            "Choose DigiXros materials for this card (choose none to play without DigiXros)",
                "このカードのデジクロス素材を選ぶ（選ばずに登場することもできる）",
                "選擇要用於此卡數碼合體的卡片（不選則直接登場，不進行數碼合體）",
                "选择要用于此卡数码合体的卡牌（不选则直接登场，不进行数码合体）",
        ),
        XROS_MATERIALS: PromptRef (
            "Choose DigiXros materials",
                "デジクロス素材を選ぶ",
                "數碼合體：選擇要放置的卡片",
                "数码合体：选择要放置的卡牌",
        ),
        XROS_ORDER: PromptRef (
            "Order the materials: choose the top digivolution card first",
                "素材の重なり順を選ぶ（進化元の上から順に）",
                "排列要放置的素材：先選最上面的進化元",
                "排列要放置的素材：先选最上方的进化源",
        ),
        LINK_TRASH_PICK: PromptRef (
            "Choose the link card(s) to trash from this Digimon",
                "このデジモンから破棄するリンクカードを選ぶ",
                "選擇要從此數碼寶貝廢除的連線卡",
                "选择要从此数码宝贝丢弃的链接卡牌",
        ),
        LINK_PLACE_UNDER_PICK: PromptRef (
            "Choose the link card to place as this Digimon's bottom digivolution card",
                "このデジモンの進化元の下に置くリンクカードを選ぶ",
                "選擇要放到此數碼寶貝進化元最下面的連線卡",
                "选择要放到此数码宝贝进化源最下方的链接卡牌",
        ),
    }
    engine_card_def_cost("shared") {
        TRASH_STORED_TAMER_PICK_PROMPT: PromptRef (
            "Choose the Tamer whose bottom stored face-down card to trash",
                "下に置かれた裏向きカードの一番下を破棄するテイマーを1体選ぶ",
                "選擇馴獸師，廢除其下面背面朝上卡片中最下面的 1 張",
                "选择驯兽师，丢弃其下方面朝下卡牌中最下方的 1 张",
        ),
    }
    engine_card_def_digisorption("shared") {
        DIGISORPTION_OPPONENT_PICK: PromptRef (
            "Choose 1 Digimon to suspend; choosing an opponent's uses a once-per-turn permission",
                "レストするデジモン1体を選ぶ（相手を選ぶと［ターンに1回］の効果を使う）",
                "選擇要休息的 1 隻數碼寶貝；選擇對方會使用一次每回合一次效果",
                "选择要转换为休息状态的1只数码宝贝；选择对方会使用一次每回合一次效果",
        ),
        DIGISORPTION_OPPONENT_GATE: PromptRef (
            "Use Digisorption to reduce the digivolution cost? You may suspend your Digimon or use a once-per-turn effect to suspend an opponent's",
                "≪吸収進化≫で進化コストを減らす？（自分のデジモン、または［ターンに1回］の効果を使って相手のデジモンをレストさせる）",
                "使用吸收進化減少進化消耗值嗎？可使我方數碼寶貝休息，或使用每回合一次效果改為使對方休息",
                "使用吸收进化减少进化费用吗？可将我方数码宝贝转换为休息状态，或使用每回合一次效果改为将对方转换为休息状态",
        ),
    }
    bt5_060("BT5-060") {
        INSPECT_TOP: PromptRef (
            "Look at the top card of your deck", "デッキの一番上のカードを確認する",
            "查看卡組最上面 1 張卡片", "查看卡组最上方 1 张卡牌",
        ),
    }

    engine_sim_pending_processing("shared") {
        DELETE: PromptRef (
                "Delete this Digimon",
                "このデジモンを消滅",
                "消滅此數碼寶貝",
                "消灭此数码宝贝",
            ),
        RETURN_HAND: PromptRef (
                    "Return this Digimon to hand",
                    "このデジモンを手札に戻す",
                    "將此數碼寶貝返回手牌",
                    "将此数码宝贝返回手牌",
                ),
        PLAY_SCHEDULED: PromptRef (
                "Play the scheduled card for free",
                "指定のカードをコストを支払わずに登場",
                "不需耗費消耗值登場指定卡片",
                "不支付费用登场指定卡牌",
            ),
        RETURN_BOTTOM: PromptRef (
                "Return this Digimon to the deck bottom",
                "このデジモンをデッキの下に戻す",
                "將此數碼寶貝返回卡組下面",
                "将此数码宝贝返回卡组最下方",
            ),
        BURST_TOP: PromptRef (
                "Trash the burst stack’s top card",
                "バースト進化したデジモンの一番上を破棄",
                "廢除此爆裂進化數碼寶貝最上面的卡片",
                "丢弃此爆裂进化数码宝贝最上方的卡牌",
            ),
    }
    engine_sim_placement_order("shared") {
        ORDER_UNDERNEATH: PromptRef (
                "Underneath: order top to bottom",
                "カードの下に置く順番（上から）",
                "置於卡片下面：由上到下排列",
                "置于卡牌下方：从上到下排列",
            ),
    }
    engine_loop_procedure("shared") {
        LOOP_UNSUSPEND: PromptRef (
            "Unsuspend this Digimon?",
            "このデジモンをアクティブにする？",
            "將此數碼寶貝置為活動狀態？",
            "将此数码宝贝转换为活跃状态？",
        ),
        LOOP_SUSPEND: PromptRef (
            "Suspend this Digimon?",
            "このデジモンをレストにする？",
            "使此數碼寶貝休息？",
            "将此数码宝贝转换为休息状态？",
        ),
    }
    engine_sim_shared("shared") {
        PROBE_EFFECT: PromptRef (
    "Preview paused after resolving the effect",
    "効果の処理後にプレビューを停止しました",
    "效果處理後已暫停預覽",
    "效果处理后已暂停预览",
),
        PROBE_UNKNOWN: PromptRef (
    "Preview paused before unknown information",
    "プレビューは未知の情報の前で停止しました",
    "預覽已在未知資訊前暫停",
    "预览已在未知信息前暂停",
),
    }

p_181("P-181") {
PLAY: PromptRef("Play 1 level 5 or lower Digimon card with the [Royal Base] trait from your hand without paying the cost?", "自分の手札から特徴に「ローヤルベース」を持つLv.5以下のデジモンカード1枚をコストを支払わずに登場させる？", "從我方手牌中，使1張擁有「皇家基地」特徵Lv.5以下的數碼寶貝卡不需耗費消耗值登場？", "从我方手牌中，不支付费用登场1张拥有“皇家基地”特征且等级不高于Lv.5的数码宝贝卡牌？"),
}

p_182("P-182") {
DELETE: PromptRef("Choose 1 of your opponent's Digimon with DP no greater than this Digimon's DP to delete.", "このデジモンのDP以下の相手のデジモン1体を消滅させる。", "選擇對方1隻DP值低於等於此數碼寶貝DP值的數碼寶貝並消滅。", "选择对方1只DP不高于此数码宝贝DP的数码宝贝并消灭。"),
}

p_185("P-185") {
DELETE: PromptRef("Choose 1 of your opponent's Digimon with DP no greater than this Digimon's DP to delete.", "このデジモンのDP以下の相手のデジモン1体を消滅させる。", "選擇對方1隻DP值低於等於此數碼寶貝DP值的數碼寶貝並消滅。", "选择对方1只DP不高于此数码宝贝DP的数码宝贝并消灭。"),
}

p_183("P-183") {
TARGET: PromptRef("Choose 1 of your opponent's Digimon to gain \"[Start of Your Main Phase] This Digimon attacks.\" until their turn ends", "相手のターン終了まで「【自分のメインフェイズ開始時】このデジモンでアタックする。」の効果を与える相手のデジモン1体を選ぶ", "選擇對方1隻數碼寶貝，使其在對方回合結束前獲得「【我方主要階段開始時】使用此數碼寶貝進行攻擊。」的效果", "选择对方1只数码宝贝，使其直到对方的回合结束为止获得“【我方的主要阶段开始时】用此数码宝贝进行攻击。”效果"),
}

p_186("P-186") {
TARGET: PromptRef("Choose 1 Digimon with 13000 DP or more to delete.", "消滅させるDP13000以上のデジモン1体を選ぶ。", "選擇要消滅的1隻DP值13000以上數碼寶貝。", "选择要消灭的1只DP为13000或更高的数码宝贝。"),
}

p_187("P-187") {
PLACE: PromptRef("Place 1 other Digimon or Tamer in its owner’s security to trash the opponent’s top security card?", "他のデジモンかテイマー1体を持ち主のセキュリティに置き、相手のセキュリティを上から1枚破棄する？", "將1隻其他數碼寶貝或馴獸師放置在持有者的安全區，廢除對方安全區最上面1張卡片？", "将另1只数码宝贝或驯兽师置于持有者的安防区，并丢弃对方安防区最上方的1张卡牌？"),
TOP: PromptRef("top", "上", "安全區上面", "安防区的最上方"),
BOTTOM: PromptRef("bottom security card", "下", "下面", "最下方"),
DESTINATION: PromptRef("Choose the other Digimon or Tamer and the top or bottom of its owner’s security.", "他のデジモンかテイマーと、持ち主のセキュリティの上か下を選ぶ。", "選擇其他數碼寶貝或馴獸師，以及持有者的安全區上面或下面。", "选择另1只数码宝贝或驯兽师及其持有者安防区的最上方或最下方。"),
TRASH: PromptRef("Trash your top security card to play a qualifying Digimon without paying the cost?", "自分のセキュリティを上から1枚破棄し、条件を満たすデジモンをコストを支払わずに登場させる？", "廢除我方安全區最上面1張卡片，將符合條件的數碼寶貝不需耗費消耗值登場？", "丢弃我方安防区最上方的1张卡牌，并将符合条件的数码宝贝不支付费用登场？"),
PLAY: PromptRef("Choose 1 purple or yellow Digimon card with 6000 DP or less from your hand or trash to play without paying the cost.", "コストを支払わずに登場させる、自分の手札かトラッシュのDP6000以下の紫か黄のデジモンカード1枚を選ぶ。", "選擇要不需耗費消耗值登場的我方手牌或廢卡區中1張DP值6000以下的紫色或黃色數碼寶貝卡。", "选择要不支付费用登场的我方手牌或废弃区中1张DP不高于6000的紫色或黄色数码宝贝卡牌。"),
}

