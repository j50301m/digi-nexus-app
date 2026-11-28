    bt20_030("BT20-030") {
        GROUP_CHAOSMON_OR_ACCEL_DIGIMON: HeadingRef (
            "Digimon card with [Chaosmon] in its name or the [ACCEL] trait",
                "名称に「カオスモン」を含むか特徴に「アクセル」を持つデジモンカード",
                "名稱包含「混沌獸」或擁有「加速器」特徵的數碼寶貝卡",
                "名称中包含“混沌兽”或拥有“ACCEL”特征的数码宝贝卡牌",
        ),
        GROUP_ACCEL_OPTION: HeadingRef (
            "Option card with the [ACCEL] trait",
                "特徴に「アクセル」を持つオプションカード",
                "擁有「加速器」特徵的行動卡",
                "拥有“ACCEL”特征的选项卡牌",
        ),
        ADD_DIGIMON: PromptRef (
            "Add 1 revealed Digimon card with [Chaosmon] in its name or the [ACCEL] trait to your hand",
                "オープンしたカードから名称に[カオスモン]を含むか特徴に[アクセル]を持つデジモンカードを1枚手札に加える",
                "從翻開的卡片中將 1 張名稱包含「混沌獸」或擁有「加速器」特徵的數碼寶貝卡加入手牌",
                "从翻开的卡牌中将 1 张名称中包含「混沌兽」或拥有「ACCEL」特征的数码宝贝卡牌加入手牌",
        ),
        ADD_OPTION: PromptRef (
            "Add 1 revealed Option card with the [ACCEL] trait to your hand",
                "オープンしたカードから特徴に[アクセル]を持つオプションカードを1枚手札に加える",
                "從翻開的卡片中將 1 張具有「加速器」特徵的行動卡加入手牌",
                "从翻开的卡片中将 1 张具有「ACCEL」特征的选项卡牌加入手牌",
        ),
    }
    bt20_031("BT20-031") {
        DEBUFF_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to give -3000 DP for the turn",
                "このターンの間DP-3000する相手のデジモンを1体選ぶ",
                "選擇1隻對方數碼寶貝，這個回合DP值-3000",
                "选择1只对方数码宝贝，本回合DP-3000",
        ),
    }
    bt20_032("BT20-032") {
        ADD_GATE: PromptRef (
            "Add your top security card to your hand?",
                "自分のセキュリティを上から1枚手札に加える？",
                "從我方安全區最上面將 1 張卡片加入手牌？",
                "将我方安防区最上方的 1 张卡牌加入手牌？",
        ),
    }
    bt20_033("BT20-033") {
        RESTRICT_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon: until their turn ends, it can't activate [When Digivolving] effects and gets -3000 DP",
                "相手のデジモンを1体選ぶ。相手のターン終了まで、そのデジモンの【進化時】効果は発揮せず、DP-3000",
                "選擇 1 隻對方數碼寶貝：在對方回合結束前，不會發揮【進化時】效果，DP值-3000",
                "选择 1 只对方数码宝贝：直到对方的回合结束为止，不发动【进化时】效果，且DP-3000",
        ),
        REDIRECT_GATE: PromptRef (
            "Change the attack target to this Digimon?",
                "アタックの対象をこのデジモンに変更する？",
                "將攻擊對象變更為此數碼寶貝？",
                "将攻击目标切换为此数码宝贝？",
        ),
    }
    bt20_034("BT20-034") {
        RESTRICT_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon that can't activate [When Digivolving] effects until the end of their turn",
                "相手のターン終了まで【進化時】効果を発動できなくなる相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝，直到對方回合結束無法發動【進化時】效果",
                "选择 1 只对方数码宝贝，直到对方的回合结束无法发动【进化时】效果",
        ),
    }
    bt20_035("BT20-035") {
        SUSPEND_PROMPT: PromptRef (
            "Choose 1 of your opponent's Digimon or Tamers to suspend",
                "レストさせる相手のデジモン／テイマーを1体選ぶ",
                "選擇要使其休息的 1 隻對方數碼寶貝或馴獸師",
                "选择要转换为休息状态的 1 只对方数码宝贝或驯兽师",
        ),
        RESTRICT_PROMPT: PromptRef (
            "Choose 1 of your opponent's Digimon or Tamers that can't unsuspend until the end of their turn",
                "相手のターン終了までアクティブにできなくする相手のデジモン／テイマーを1体選ぶ",
                "選擇 1 隻對方數碼寶貝或馴獸師，使其直到對方回合結束前無法為活動狀態",
                "选择 1 只对方数码宝贝或驯兽师，使其直到对方的回合结束前无法转换为活跃状态",
        ),
        ATTACKER_PICK: PromptRef (
            "Choose 1 of your Digimon to attack your opponent's Digimon with",
                "相手のデジモンにアタックする自分のデジモン1体を選ぶ",
                "選擇要攻擊對方數碼寶貝的我方 1 隻數碼寶貝",
                "选择要攻击对方数码宝贝的我方 1 只数码宝贝",
        ),
    }
    bt20_036("BT20-036") {
        GROUP_THIS_DIGIMON: HeadingRef (
            "This Digimon", "このデジモン", "此數碼寶貝", "此数码宝贝",
        ),
        GROUP_OTHER_DIGIMON: HeadingRef (
            "any of your other Digimon",
                "他の自分のデジモン",
                "我方其他數碼寶貝",
                "我方的其它数码宝贝",
        ),
        DEDIGI_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to ＜De-Digivolve 2＞",
                "≪退化2≫させる相手のデジモンを1体選ぶ",
                "選擇要進行《退化2》的對方數碼寶貝 1 隻",
                "选择要进行《退化2》的对方数码宝贝 1 只",
        ),
        DEBUFF_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to give -5000 DP until the end of their turn",
                "相手のターン終了までDPを-5000する相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝，在對方回合結束前，DP值-5000",
                "选择 1 只对方数码宝贝，直到对方的回合结束为止，DP-5000",
        ),
        DNA_GATE: PromptRef (
            "DNA digivolve this Digimon and another of your Digimon into a Digimon card with [Chaosmon] in its name in your hand?",
                "このデジモンと他の自分のデジモンを、手札の名称に[カオスモン]を含むデジモンカードへジョグレス進化させる？",
                "使用此數碼寶貝與我方另 1 隻數碼寶貝，合體進化成手牌中名稱包含「混沌獸」的數碼寶貝卡？",
                "将此数码宝贝与我方的另 1 只数码宝贝，合步进化成手牌中名称中包含「混沌兽」的数码宝贝卡牌？",
        ),
        DNA_SET_PROMPT: PromptRef (
            "Choose the Digimon card with [Chaosmon] in its name in your hand to DNA digivolve into and your other Digimon to DNA digivolve with this Digimon",
                "ジョグレス進化先となる手札の名称に[カオスモン]を含むデジモンカードと、このデジモンと共にジョグレス進化させる他の自分のデジモンを選ぶ",
                "選擇要合體進化成的手牌中名稱包含「混沌獸」的數碼寶貝卡，以及與此數碼寶貝一起合體進化的我方另 1 隻數碼寶貝",
                "选择要合步进化成的手牌中名称中包含「混沌兽」的数码宝贝卡牌，以及与此数码宝贝一起合步进化的我方另 1 只数码宝贝",
        ),
        REDIRECT_GATE: PromptRef (
            "Change the attack target to this Digimon?",
                "アタックの対象をこのデジモンに変更する？",
                "將攻擊對象變更為此數碼寶貝？",
                "将攻击目标切换为此数码宝贝？",
        ),
    }
    bt20_037("BT20-037") {
        SUSPEND_PICK: PromptRef (
            "Choose your opponent's Digimon or Tamers to suspend (1 per level 6 digivolution card)",
                "レストさせる相手のデジモンかテイマーを選ぶ（Lv.6の進化元1枚につき1体）",
                "選擇要使其休息的對方數碼寶貝或馴獸師（此數碼寶貝的每張Lv.6進化元卡片選 1 隻）",
                "选择要转换为休息状态的对方数码宝贝或驯兽师（此数码宝贝的每张Lv.6进化源卡牌选 1 只）",
        ),
    }
    bt20_039("BT20-039") {
        SUSPEND_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to suspend",
                "レストさせる相手のデジモンを1体選ぶ",
                "選擇要使其休息的對方數碼寶貝 1 隻",
                "选择要转换为休息状态的对方数码宝贝 1 只",
        ),
    }
    bt20_040("BT20-040") {
        DV_GATE: PromptRef (
            "Digivolve this Digimon into [Groundramon] in your hand with the digivolution cost reduced by 2?",
                "このデジモンを手札の[グラウンドラモン]に支払う進化コスト-2で進化させる？",
                "讓此數碼寶貝耗費進化消耗值-2 進化成手牌中的「地龍獸」？",
                "让此数码宝贝以需支付的进化费用-2 进化成手牌中的“地龙兽”？",
        ),
        DV_TARGET: PromptRef (
            "Choose a [Groundramon] card in your hand to digivolve into",
                "進化先となる手札の[グラウンドラモン]を1枚選ぶ",
                "選擇要進化成的手牌中的「地龍獸」",
                "选择要进化成的手牌中的“地龙兽”",
        ),
    }
    bt20_041("BT20-041") {
        SUSPEND_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to suspend",
                "レストさせる相手のデジモンを1体選ぶ",
                "選擇要使其休息的對方數碼寶貝 1 隻",
                "选择要转换为休息状态的对方数码宝贝 1 只",
        ),
        PUMP_PICK: PromptRef (
            "Choose 1 of your Digimon to get +3000 DP for the turn",
                "このターンDP+3000する自分のデジモン1体を選ぶ",
                "選擇我方 1 隻數碼寶貝在這個回合 DP值+3000",
                "选择我方 1 只数码宝贝在本回合 DP+3000",
        ),
        ATTACKER_PICK: PromptRef (
            "Choose 1 of your Digimon to attack with",
                "アタックする自分のデジモン1体を選ぶ",
                "選擇要進行攻擊的我方 1 隻數碼寶貝",
                "选择要进行攻击的我方 1 只数码宝贝",
        ),
        DEBUFF_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to get -4000 DP for the turn",
                "このターンDP-4000する相手のデジモン1体を選ぶ",
                "選擇對方 1 隻數碼寶貝在這個回合 DP值-4000",
                "选择对方 1 只数码宝贝在本回合 DP-4000",
        ),
    }
    bt20_042("BT20-042") {
        SUSPEND_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon or Tamers to suspend",
                "レストさせる相手のデジモンかテイマーを1体選ぶ",
                "選擇要使其休息的對方數碼寶貝或馴獸師 1 隻",
                "选择要转换为休息状态的对方数码宝贝或驯兽师 1 只",
        ),
        LOCK_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon or Tamers to prevent from unsuspending until the end of their turn",
                "相手のターン終了までアクティブにならなくなる相手のデジモンかテイマーを1体選ぶ",
                "選擇 1 隻對方數碼寶貝或馴獸師，使其直到對方回合結束無法為活動狀態",
                "选择 1 只对方数码宝贝或驯兽师，使其直到对方的回合结束无法转换为活跃状态",
        ),
    }
    bt20_043("BT20-043") {
        GROUP_THIS_DIGIMON: HeadingRef (
            "This Digimon", "このデジモン", "此數碼寶貝", "此数码宝贝",
        ),
        GROUP_OTHER_DIGIMON: HeadingRef (
            "any of your other Digimon",
                "他の自分のデジモン",
                "我方其他數碼寶貝",
                "我方的其它数码宝贝",
        ),
        DP_BUFF_PICK: PromptRef (
            "Choose 1 of your Digimon to get +3000 DP for the turn",
                "ターンの間、DP+3000する自分のデジモンを1体選ぶ",
                "選擇1隻我方數碼寶貝，這個回合DP值+3000",
                "选择1只我方数码宝贝，本回合DP+3000",
        ),
        ATTACKER_PICK: PromptRef (
            "Choose 1 of your Digimon to attack",
                "アタックする自分のデジモン1体を選ぶ",
                "選擇發動攻擊的1隻我方數碼寶貝",
                "选择发动攻击的1只我方数码宝贝",
        ),
        DNA_GATE: PromptRef (
            "DNA digivolve this Digimon with another of your Digimon into a Digimon card with [Chaosmon] in its name in your hand, then have the DNA digivolved Digimon optionally attack?",
                "このデジモンと他の自分のデジモンで、手札の名称に[カオスモン]を含むデジモンカードにジョグレス進化する（その後、ジョグレス進化したデジモンでアタックできる）？",
                "用此數碼寶貝與我方另1隻數碼寶貝合體進化成手牌中名稱包含「混沌獸」的數碼寶貝卡（之後可以使用合體進化的數碼寶貝攻擊）？",
                "用此数码宝贝与我方另1只数码宝贝合步进化成手牌中名称中包含“混沌兽”的数码宝贝卡牌（此后可以用合步进化成的数码宝贝攻击）？",
        ),
        DNA_SET_PROMPT: PromptRef (
            "Choose the Digimon card with [Chaosmon] in its name in your hand to DNA digivolve into and your other Digimon to DNA digivolve with this Digimon",
                "ジョグレス進化先の手札の名称に[カオスモン]を含むデジモンカードと、このデジモンと共にジョグレス進化させる自分の他のデジモンを選ぶ",
                "選擇 合體進化成的手牌中名稱包含「混沌獸」的數碼寶貝卡，以及與此數碼寶貝一起 合體進化的我方另1隻數碼寶貝",
                "选择 合步进化成的手牌中名称中包含“混沌兽”的数码宝贝卡牌，以及与此数码宝贝一起 合步进化的我方另1只数码宝贝",
        ),
        INHERITED_DEBUFF_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to get -4000 DP for the turn",
                "ターンの間、DP-4000する相手のデジモンを1体選ぶ",
                "選擇1隻對方數碼寶貝，這個回合DP值-4000",
                "选择1只对方数码宝贝，本回合DP-4000",
        ),
    }
    bt20_044("BT20-044") {
        SUSPEND_PICK: PromptRef (
            "Choose 2 of your opponent's Digimon or Tamers to suspend",
                "レストさせる相手のデジモンかテイマー2体を選ぶ",
                "選擇 2 隻要使其休息的對方數碼寶貝或馴獸師",
                "选择 2 只要转换为休息状态的对方数码宝贝或驯兽师",
        ),
        ATTACKER_PICK: PromptRef (
            "Choose 1 of your Digimon to attack with",
                "アタックする自分のデジモン1体を選ぶ",
                "選擇要進行攻擊的我方 1 隻數碼寶貝",
                "选择要进行攻击的我方 1 只数码宝贝",
        ),
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's suspended Digimon or Tamers to delete",
                "消滅させる相手のレスト状態のデジモンかテイマーを1体選ぶ",
                "選擇要消滅的 1 隻對方休息狀態的數碼寶貝或馴獸師",
                "选择要消灭的 1 只对方休息状态的数码宝贝或驯兽师",
        ),
    }
    bt20_045("BT20-045") {
        BLAST_DNA_GATE: PromptRef (
            "＜Blast DNA Digivolve ([Breakdramon] + [Slayerdramon])＞: DNA digivolve 1 of your specified Digimon and 1 specified card in your hand into Examon ACE without paying the cost?",
                "≪ブラストジョグレス《「ブレイクドラモン」+「スレイヤードラモン」》≫：指定の自分のデジモン1体と手札の指定のカード1枚で、エグザモンACEにコストを支払わずジョグレス進化させる？",
                "《BLAST合體進化《「破壞龍獸」+「斬龍獸」》》：以我方 1 隻指定的數碼寶貝和手牌中 1 張指定的卡片，不需耗費消耗值合體進化成「艾克薩獸ACE」？",
                "《突风合步<“破坏龙兽”+“斩龙兽”>》：将我方 1 只指定的数码宝贝和手牌中 1 张指定的卡牌，不支付费用合步进化成“艾可萨兽ACE”？",
        ),
        BLAST_SET_PROMPT: PromptRef (
            "Choose your field [Breakdramon]/[Slayerdramon] and the other source in your hand for the ＜Blast DNA Digivolve ([Breakdramon] + [Slayerdramon])＞ into Examon ACE",
                "エグザモンACEへの≪ブラストジョグレス《「ブレイクドラモン」+「スレイヤードラモン」》≫の素材となる自分の場の[ブレイクドラモン]/[スレイヤードラモン]と、手札のもう1枚の素材カードを選ぶ",
                "選擇《BLAST合體進化《「破壞龍獸」+「斬龍獸」》》成「艾克薩獸ACE」的素材：我方場上「破壞龍獸」/「斬龍獸」與我方手牌的另一張素材卡",
                "选择《突风合步<“破坏龙兽”+“斩龙兽”>》成“艾可萨兽ACE”的素材：我方场上「破坏龙兽」/「斩龙兽」与我方手牌的另一张素材卡牌",
        ),
        UNSUSPEND_GATE: PromptRef (
            "Unsuspend Examon ACE?",
                "エグザモンACEをアクティブにする？",
                "將「艾克薩獸ACE」置為活動狀態？",
                "将“艾可萨兽ACE”转换为活跃状态？",
        ),
    }
    bt20_048("BT20-048") {
        GROUP_X_ANTIBODY: HeadingRef (
            "card with the [X Antibody] trait",
                "特徴に「X抗体」を持つカード",
                "擁有「X抗體」特徵的卡片",
                "拥有“X抗体”特征的卡牌",
        ),
        GROUP_CHRONICLE_TAMER_OR_OPTION: HeadingRef (
            "Tamer card or Option card with the [Chronicle] trait",
                "特徴に「クロニクル」を持つテイマーカード/オプションカード",
                "擁有「編年史」特徵的馴獸師卡/行動卡",
                "拥有“Chronicle”特征的驯兽师卡牌/选项卡牌",
        ),
        ADD_XANTIBODY: PromptRef (
            "Add 1 revealed card with the [X Antibody] trait to your hand",
                "オープンしたカードから特徴に[X抗体]を持つカードを1枚手札に加える",
                "從翻開的卡片中將 1 張具有「X抗體」特徵的卡片加入手牌",
                "从翻开的卡牌中将 1 张拥有「X抗体」特征的卡牌加入手牌",
        ),
        ADD_CHRONICLE: PromptRef (
            "Add 1 revealed Tamer card or Option card with the [Chronicle] trait to your hand",
                "オープンしたカードから特徴に[クロニクル]を持つテイマーカードかオプションカードを1枚手札に加える",
                "從翻開的卡片中將 1 張擁有「編年史」特徵的馴獸師卡或行動卡加入手牌",
                "从翻开的卡牌中将 1 张拥有「Chronicle」特征的驯兽师卡牌或选项卡牌加入手牌",
        ),
    }
    bt20_049("BT20-049") {
        CANT_ATTACK_PROMPT: PromptRef (
            "Choose 1 of your opponent's Digimon that can't attack players until the end of their turn",
                "相手のターン終了まで、プレイヤーにアタックできなくなる相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝，直到對方回合結束前無法攻擊玩家",
                "选择 1 只对方数码宝贝，直到对方的回合结束前无法攻击玩家",
        ),
    }
    bt20_051("BT20-051") {
        PLAY_KOTA_GATE: PromptRef (
            "Play 1 [Kota Domoto] from your hand without paying the cost?",
                "自分の手札の「堂本コータ」を1枚、コストを支払わず登場させる？",
                "從我方手牌中，1 張「堂本光太」不需耗費消耗值即可登場？",
                "从我方的手牌中，不支付费用登场 1 张「堂本光太」？",
        ),
    }
    bt20_052("BT20-052") {
        PLACE_GATE: PromptRef (
            "Place this Digimon's top stacked card face up as the bottom security card?",
                "このデジモンに重ねられているカードを上から1枚セキュリティの下に表向きで置く？",
                "將疊放在此數碼寶貝最上面的1張卡片正面朝上置於安全區下面？",
                "将重叠于此数码宝贝最上方的1张卡牌正面朝上置于安防区最下方？",
        ),
    }
    bt20_053("BT20-053") {
        BREED_PICK: PromptRef (
            "Choose 1 [Dorumon] or [Ryudamon] in your hand to play to your empty breeding area without paying the cost",
                "自分の手札から、空いている自分の育成エリアにコストを支払わずに登場させる「ドルモン」か「リュウダモン」1枚を選ぶ",
                "選擇我方手牌中要不需耗費消耗值在我方育成區空位登場的 1 張「多路獸」或「龍駘獸」",
                "选择我方手牌中要不支付费用登场到我方空闲养成区的 1 张“多路兽”或“龙蛇兽”",
        ),
        BUFF_PICK: PromptRef (
            "Choose 1 of your Digimon to be unaffected by your opponent's Digimon's effects and get +5000 DP until the end of your opponent's turn",
                "相手のターン終了まで相手のデジモンの効果を受けずDP+5000する自分のデジモン1体を選ぶ",
                "選擇我方 1 隻數碼寶貝，在對方回合結束前不受對方數碼寶貝的效果影響、DP值+5000",
                "选择我方 1 只数码宝贝，直到对方的回合结束为止不受到对方数码宝贝的效果影响，且 DP+5000",
        ),
        REDIRECT_GATE: PromptRef (
            "Change the attack target to this Digimon?",
                "アタックの対象をこのデジモンに移し替える？",
                "將攻擊對象改為此數碼寶貝？",
                "将攻击目标改为此数码宝贝？",
        ),
    }
    bt20_054("BT20-054") {
        PLAY_GATE: PromptRef (
            "Play 1 play cost 4 or lower Digimon card from this Digimon's digivolution cards without paying the cost?",
                "このデジモンの進化元から登場コスト4以下のデジモンカードを1枚、コストを支払わず登場させる？",
                "從此數碼寶貝的進化元中，1 張登場消耗值4以下的數碼寶貝卡不需耗費消耗值即可登場？",
                "从此数码宝贝的进化源中，不支付费用登场 1 张登场费用不高于4的数码宝贝卡牌？",
        ),
        PLAY_PICK: PromptRef (
            "Choose 1 Digimon card with a play cost of 4 or lower from this Digimon's digivolution cards to play without paying the cost",
                "このデジモンの進化元から、コストを支払わず登場させる登場コスト4以下のデジモンカードを1枚選ぶ",
                "從此數碼寶貝的進化元中，選擇要不需耗費消耗值登場的 1 張登場消耗值4以下的數碼寶貝卡",
                "从此数码宝贝的进化源中，选择要不支付费用登场的 1 张登场费用不高于4的数码宝贝卡牌",
        ),
        REDIRECT_GATE: PromptRef (
            "Change the attack target to this Digimon?",
                "アタックの対象をこのデジモンに移し替える？",
                "將攻擊對象變更為此數碼寶貝？",
                "将攻击目标改为此数码宝贝？",
        ),
    }
    bt20_055("BT20-055") {
        DEDIGIVOLVE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to ＜De-Digivolve 2＞",
                "≪退化2≫する相手のデジモンを1体選ぶ",
                "選擇要進行《退化2》的 1 隻對方數碼寶貝",
                "选择要进行《退化2》的 1 只对方数码宝贝",
        ),
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with 1 or fewer digivolution cards to delete",
                "進化元が1枚以下の相手のデジモンを1体選んで消滅させる",
                "選擇要消滅的 1 隻進化元 1 張以下的對方數碼寶貝",
                "选择要消灭的 1 只进化源张数不多于1张的对方数码宝贝",
        ),
        PLACE_GATE: PromptRef (
            "Place this Digimon's top stacked card face up as the bottom security card?",
                "このデジモンに重ねられているカードを上から1枚セキュリティの下に表向きで置く？",
                "將疊放在此數碼寶貝最上面的1張卡片正面朝上置於安全區下面？",
                "将重叠于此数码宝贝最上方的1张卡牌正面朝上置于安防区最下方？",
        ),
    }
    bt20_056("BT20-056") {
        DEBUFF_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to get -8000 DP for the turn",
                "このターンの間DP-8000する相手のデジモン1体を選ぶ",
                "選擇對方 1 隻數碼寶貝在這個回合 DP值-8000",
                "选择对方 1 只数码宝贝在本回合 DP-8000",
        ),
        PREVENT_GATE: PromptRef (
            "Trash your top security card so this Digimon doesn't leave the battle area?",
                "自分のセキュリティを上から1枚破棄して、このデジモンがバトルエリアを離れないようにする？",
                "從我方安全區最上面廢除 1 張卡片，使此數碼寶貝不離開戰鬥區？",
                "丢弃我方安防区最上方的 1 张卡牌，使此数码宝贝不离开战斗区？",
        ),
        BREED_DIGIV_PICK: PromptRef (
            "Choose 1 level 6 or lower Digimon card with the [Chronicle] trait in your hand or trash to digivolve your breeding-area Digimon into without paying the cost",
                "自分の育成エリアのデジモンの進化先となる、手札かトラッシュの特徴に「クロニクル」を持つLv.6以下のデジモンカード1枚を選ぶ（コストを支払わずに進化）",
                "選擇我方育成區數碼寶貝要不需耗費消耗值進化成的手牌或廢卡區中 1 張擁有「編年史」特徵的 Lv.6 以下數碼寶貝卡",
                "选择我方养成区数码宝贝要不支付费用进化成的手牌或废弃区中 1 张拥有“Chronicle”特征且等级不高于 Lv.6 的数码宝贝卡牌",
        ),
    }
    bt20_057("BT20-057") {
        DIGIVOLVE_GATE: PromptRef (
            "Digivolve 1 of your Digimon into a level 6 or lower Digimon card with [Huckmon] in its name or the [Royal Knight] trait in your hand or trash without paying the cost?",
                "自分のデジモン1体を、自分の手札かトラッシュの名称に[ハックモン]を含むか特徴に[ロイヤルナイツ]を持つLv.6以下のデジモンカードにコストを支払わず進化させる？",
                "將我方 1 隻數碼寶貝不需耗費消耗值進化成我方手牌或廢卡區中名稱包含「哈克獸」或擁有「皇家騎士」特徵Lv.6以下的數碼寶貝卡？",
                "不支付费用将我方 1 只数码宝贝进化成我方手牌或废弃区中名称中包含「哈克兽」或拥有「皇家骑士」特征且等级不高于Lv.6的数码宝贝卡牌？",
        ),
        SOURCE_PICK: PromptRef (
            "Choose 1 of your Digimon to digivolve",
                "進化する自分のデジモンを1体選ぶ",
                "選擇要進化的 1 隻我方數碼寶貝",
                "选择要进化的 1 只我方数码宝贝",
        ),
        INTO_PICK: PromptRef (
            "Choose 1 level 6 or lower Digimon card with [Huckmon] in its name or the [Royal Knight] trait in your hand or trash to digivolve into without paying the cost",
                "自分の手札かトラッシュから、コストを支払わず進化する進化先となる、名称に[ハックモン]を含むか特徴に[ロイヤルナイツ]を持つLv.6以下のデジモンカードを1枚選ぶ",
                "從我方手牌或廢卡區中，選擇要不需耗費消耗值進化成的 1 張名稱包含「哈克獸」或擁有「皇家騎士」特徵Lv.6以下的數碼寶貝卡",
                "从我方的手牌或废弃区中，选择要不支付费用进化成的 1 张名称中包含「哈克兽」或拥有「皇家骑士」特征且等级不高于Lv.6的数码宝贝卡牌",
        ),
    }
    bt20_058("BT20-058") {
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with play cost 7 or less to delete",
                "登場コスト7以下の相手のデジモンを1体選んで消滅させる",
                "選擇要消滅的 1 隻登場消耗值7以下的對方數碼寶貝",
                "选择要消灭的 1 只登场费用不高于7的对方数码宝贝",
        ),
        PLAY_GATE: PromptRef (
            "Play 1 Digimon card with the [Machine] or [Cyborg] trait and a play cost of 11 or less from this Digimon's digivolution cards without paying the cost?",
                "このデジモンの進化元から、特徴に[マシーン型]/[サイボーグ型]を持つ登場コスト11以下のデジモンカードを1枚、コストを支払わず登場させる？",
                "從此數碼寶貝的進化元不需耗費消耗值登場1張擁有「機械型」/「生化型」特徵且登場消耗值11以下的數碼寶貝卡？",
                "从此数码宝贝的进化源不支付费用登场1张拥有“机械型”/“改造型”特征且登场费用不高于11的数码宝贝卡牌？",
        ),
        PLAY_PICK: PromptRef (
            "Choose the Digimon card with the [Machine] or [Cyborg] trait and a play cost of 11 or less to play without paying the cost",
                "コストを支払わず登場させる特徴に[マシーン型]/[サイボーグ型]を持つ登場コスト11以下のデジモンカードを選ぶ",
                "選擇要不需耗費消耗值登場的擁有「機械型」/「生化型」特徵且登場消耗值11以下的數碼寶貝卡",
                "选择要不支付费用登场的拥有“机械型”/“改造型”特征且登场费用不高于11的数码宝贝卡牌",
        ),
    }
    bt20_059("BT20-059") {
        DEDIGIVOLVE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to ＜De-Digivolve 2＞",
                "≪退化2≫する相手のデジモンを1体選ぶ",
                "選擇要進行《退化2》的 1 隻對方數碼寶貝",
                "选择要进行《退化2》的 1 只对方数码宝贝",
        ),
    }
    bt20_060("BT20-060") {
        BLAST_SET_PROMPT: PromptRef (
            "＜Blast DNA Digivolve ([Alphamon] + [Ouryumon])＞: choose 1 of your specified Digimon in the battle area and 1 specified card in your hand, one of each named material.",
            "≪ブラストジョグレス《「アルファモン」+「オウリュウモン」》≫：指定の各名称から、自分のバトルエリアのデジモン1体と自分の手札のカード1枚を選ぶ。",
            "《BLAST合體進化《「阿爾法獸」+「王龍獸」》》：選擇我方戰鬥區 1 隻指定的數碼寶貝與我方手牌 1 張指定的卡片，兩種名稱各選一。",
            "《突风合步<“阿尔法兽”+“王龙兽”>》：选择我方战斗区的 1 只指定数码宝贝与我方手牌的 1 张指定卡牌，两种名称各选一。",
        ),
        DEBUFF_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to get -15000 DP until the end of their turn",
                "相手のターン終了までDPを-15000する相手のデジモンを1体選ぶ",
                "選擇 1 隻對方數碼寶貝，在對方回合結束前，DP值-15000",
                "选择 1 只对方数码宝贝，直到对方的回合结束为止，DP-15000",
        ),
    }
    bt20_061("BT20-061") {
        GROUP_EVIL_DARK_DRAGON: HeadingRef (
            "card with the [Evil], [Dark Dragon] or [Evil Dragon] trait",
                "特徴に「小悪魔型」/「魔竜型」/「邪竜型」を持つカード",
                "擁有「小惡魔型」/「魔龍型」/「邪龍型」特徵的卡片",
                "拥有“小恶魔型”/“魔龙型”/“邪龙型”特征的卡牌",
        ),
        GROUP_YUUKI: HeadingRef (
            "[Yuuki]", "「ユウキ」", "「優希」", "“优希”",
        ),
        ADD_PICK: PromptRef (
            "Add 1 card with the [Evil], [Dark Dragon] or [Evil Dragon] trait and 1 [Yuuki] among the revealed cards to your hand",
                "オープンしたカードから特徴に[小悪魔型]か[魔竜型]か[邪竜型]を持つカード1枚と[ユウキ]1枚を手札に加える",
                "從翻開的卡片中選擇 1 張擁有「小惡魔型」/「魔龍型」/「邪龍型」特徵的卡片與 1 張「優希」加入手牌",
                "从翻开的卡牌中选择 1 张拥有“小恶魔型”/“魔龙型”/“邪龙型”特征的卡牌与 1 张“优希”加入手牌",
        ),
    }
    bt20_062("BT20-062") {
        COST_GATE: PromptRef (
            "Trash 1 card in your hand to delete 1 of your opponent's level 4 or lower Digimon?",
                "自分の手札1枚を破棄して、相手のLv.4以下のデジモン1体を消滅させる？",
                "廢除我方 1 張手牌，以消滅對方 1 隻 Lv.4 以下數碼寶貝？",
                "丢弃我方 1 张手牌，以消灭对方 1 只等级不高于 Lv.4 的数码宝贝？",
        ),
        COST_PICK: PromptRef (
            "Choose 1 card in your hand to trash",
                "破棄する手札を1枚選ぶ",
                "選擇要廢除的 1 張手牌",
                "选择要丢弃的 1 张手牌",
        ),
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's level 4 or lower Digimon to delete",
                "消滅させる相手のLv.4以下のデジモン1体を選ぶ",
                "選擇要消滅的對方 1 隻 Lv.4 以下數碼寶貝",
                "选择要消灭的对方 1 只等级不高于 Lv.4 的数码宝贝",
        ),
    }
    bt20_063("BT20-063") {
        GROUP_GHOST: HeadingRef (
            "card with the [Ghost] trait",
                "特徴に「ゴースト型」を持つカード",
                "擁有「幽靈型」特徵的卡片",
                "拥有“幽灵型”特征的卡牌",
        ),
        GROUP_LIBERATOR: HeadingRef (
            "card with the [LIBERATOR] trait",
                "特徴に「リベレイター」を持つカード",
                "擁有「界放者」特徵的卡片",
                "拥有“界放者”特征的卡牌",
        ),
        ADD_PICK: PromptRef (
            "Add 1 [Ghost]-trait card and 1 [LIBERATOR]-trait card among the revealed cards to your hand",
                "オープンしたカードから特徴に[ゴースト型]を持つカード1枚と特徴に[リベレイター]を持つカード1枚を手札に加える",
                "從翻開的卡片中選擇 1 張具有[幽靈型]特徵的卡片與 1 張具有[界放者]特徵的卡片加入手牌",
                "从翻开的卡牌中选择 1 张拥有[幽灵型]特征的卡牌与 1 张拥有[界放者]特征的卡牌加入手牌",
        ),
    }
    bt20_064("BT20-064") {
        GROUP_SOC_SEEKERS: HeadingRef (
            "card with the [SoC] or [SEEKERS] trait",
                "特徴に「SoC」/「シーカーズ」を持つカード",
                "擁有「SoC」/「追尋者」特徵的卡片",
                "拥有“SoC”/“SEEKERS”特征的卡牌",
        ),
        GROUP_EIJI_NAGASUMI: HeadingRef (
            "[Eiji Nagasumi]",
                "「永住瑛士」",
                "「永住瑛士」",
                "“永住瑛士”",
        ),
        ADD_PICK: PromptRef (
            "Add 1 card with the [SoC] or [SEEKERS] trait and 1 [Eiji Nagasumi] among the revealed cards to your hand",
                "オープンしたカードから特徴に[SoC]か[シーカーズ]を持つカード1枚と[永住瑛士]1枚を手札に加える",
                "從翻開的卡片中選擇 1 張擁有「SoC」/「追尋者」特徵的卡片與1張「永住瑛士」加入手牌",
                "从翻开的卡牌中选择1张拥有“SoC”/“SEEKERS”特征的卡牌与1张“永住瑛士”加入手牌",
        ),
    }
    bt20_065("BT20-065") {
        COST_GATE: PromptRef (
            "Trash 1 card in your hand to give 1 of your opponent's Digimon \"[On Deletion] Lose 1 memory\" until the end of their turn?",
                "自分の手札1枚を破棄して、相手のターン終了まで、相手のデジモン1体に「【消滅時】メモリー-1。」の効果を与える？",
                "廢除我方手牌 1 張，在對方回合結束前，造成對方 1 隻數碼寶貝「【消滅時】記憶體-1。」的效果？",
                "丢弃我方 1 张手牌，直到对方的回合结束为止，给与对方 1 只数码宝贝“【消灭时】内存值-1。”效果？",
        ),
        COST_PICK: PromptRef (
            "Choose 1 card in your hand to trash",
                "破棄する手札を1枚選ぶ",
                "選擇要廢除的 1 張手牌",
                "选择要丢弃的 1 张手牌",
        ),
        GRANT_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to gain \"[On Deletion] Lose 1 memory\" until the end of their turn",
                "相手のターン終了まで「【消滅時】メモリー-1。」の効果を与える相手のデジモン1体を選ぶ",
                "選擇對方 1 隻數碼寶貝，在對方回合結束前造成其「【消滅時】記憶體-1。」的效果",
                "选择对方 1 只数码宝贝，直到对方的回合结束为止给与其“【消灭时】内存值-1。”效果",
        ),
    }
    bt20_066("BT20-066") {
        DNA_SET_PROMPT: PromptRef (
            "Choose the Digimon card with [Imperialdramon] in its name or the [Free] trait in your hand to DNA digivolve into and 2 of your Digimon as its sources",
                "ジョグレス進化先の手札の名称に[インペリアルドラモン]を含むか特徴に[フリー]を持つデジモンカードと、素材にする自分のデジモン2体を選ぶ",
                "選擇要合體進化成的手牌中名稱包含[帝皇龍甲獸]或擁有[自由種]特徵的數碼寶貝卡，以及作為素材的 2 隻我方數碼寶貝",
                "选择要合步进化成的手牌中名称中包含[帝皇龙甲兽]或拥有[自由]特征的数码宝贝卡牌，以及作为素材的 2 只我方数码宝贝",
        ),
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's level 3 Digimon to delete",
                "消滅させるLv.3の相手のデジモンを1体選ぶ",
                "選擇要消滅的 1 隻對方Lv.3數碼寶貝",
                "选择要消灭的 1 只对方Lv.3数码宝贝",
        ),
    }
    bt20_067("BT20-067") {
        RETALIATION_PICK: PromptRef (
            "Choose 1 of your Digimon to gain ＜Retaliation＞ until the end of your opponent's turn",
                "相手のターン終了まで≪道連れ≫を与える自分のデジモンを1体選ぶ",
                "選擇 1 隻我方數碼寶貝，獲得《同行》（直到對方回合結束）",
                "选择 1 只我方数码宝贝，获得《同归于尽》（直到对方的回合结束）",
        ),
        DELETE_GATE: PromptRef (
            "Trash 1 card in your hand to delete 1 of your opponent's level 4 or lower Digimon?",
                "手札を1枚破棄して、相手のLv.4以下のデジモンを1体消滅させる？",
                "廢除 1 張手牌，消滅 1 隻對方 Lv.4 以下的數碼寶貝？",
                "丢弃 1 张手牌，消灭 1 只对方 等级不高于Lv.4的数码宝贝？",
        ),
        DELETE_TRASH_PICK: PromptRef (
            "Choose 1 card in your hand to trash as the cost",
                "コストとして破棄する手札を1枚選ぶ",
                "選擇 1 張手牌作為費用廢除",
                "选择 1 张手牌作为费用丢弃",
        ),
        DELETE_TARGET_PICK: PromptRef (
            "Choose 1 of your opponent's level 4 or lower Digimon to delete",
                "消滅させる相手のLv.4以下のデジモンを1体選ぶ",
                "選擇要消滅的對方 Lv.4 以下的數碼寶貝",
                "选择要消灭的对方 等级不高于Lv.4的数码宝贝",
        ),
    }
    bt20_068("BT20-068") {
        PLAY_GATE: PromptRef (
            "Play 1 [Violet Inboots] from your hand without paying the cost?",
                "自分の手札の「ヴァイオレット・インブーツ」1枚、コストを支払わずに登場させる？",
                "從我方手牌不需耗費消耗值登場 1 張「紫靴」？",
                "从我方手牌不支付费用登场 1 张“薇奥莱特·因卜兹”？",
        ),
    }
    bt20_069("BT20-069") {
        TRASH_PICK: PromptRef (
            "Trash 1 card in your hand",
                "自分の手札を1枚破棄する",
                "廢除我方手牌 1 張",
                "丢弃我方的 1 张手牌",
        ),
        GRANT_PICK: PromptRef (
            "Choose 1 of your Digimon to gain ＜Blocker＞ and ＜Retaliation＞ until the end of your opponent's turn",
                "相手のターン終了まで≪ブロッカー≫と≪道連れ≫を与える自分のデジモンを1体選ぶ",
                "選擇 1 隻你的數碼寶貝，獲得《格擋》與《同行》（直到對方回合結束）",
                "选择 1 只你的数码宝贝，获得《阻挡者》与《同归于尽》（直到对方的回合结束）",
        ),
    }
    bt20_070("BT20-070") {
        GATE: PromptRef (
            "Trash 1 card in your hand to return 1 card with the [SoC] or [SEEKERS] trait from your trash to your hand?",
                "手札を1枚破棄して、自分のトラッシュの特徴に[SoC]か[シーカーズ]を持つカードを1枚手札に戻す？",
                "廢除 1 張手牌，將 1 張廢卡區擁有「SoC」或「追尋者」特徵的卡片放回手牌？",
                "丢弃 1 张手牌，将 1 张废弃区拥有“SoC”或“SEEKERS”特征的卡牌放回手牌？",
        ),
        TRASH_PICK: PromptRef (
            "Choose 1 card in your hand to trash as the cost",
                "コストとして破棄する手札を1枚選ぶ",
                "選擇 1 張手牌作為費用廢除",
                "选择 1 张手牌作为费用丢弃",
        ),
        RETURN_PICK: PromptRef (
            "Choose the card with the [SoC] or [SEEKERS] trait in your trash to return to your hand",
                "手札に戻す自分のトラッシュの特徴に[SoC]か[シーカーズ]を持つカードを1枚選ぶ",
                "選擇要放回手牌的廢卡區中擁有「SoC」或「追尋者」特徵的卡片",
                "选择要放回手牌的废弃区中拥有“SoC”或“SEEKERS”特征的卡牌",
        ),
    }
    bt20_071("BT20-071") {
        BUFF_GATE: PromptRef (
            "Trash 1 card in your hand to give 1 of your Digimon ＜Raid＞ and +3000 DP for the turn?",
                "自分の手札1枚を破棄して、ターン終了まで自分のデジモン1体に≪突進≫を与え、DP+3000する？",
                "廢除我方 1 張手牌，使我方 1 隻數碼寶貝在這個回合獲得《突進》、DP值+3000？",
                "丢弃我方 1 张手牌，使我方 1 只数码宝贝在本回合获得《突进》效果，且 DP+3000？",
        ),
        BUFF_TRASH_PICK: PromptRef (
            "Choose 1 card in your hand to trash as the cost",
                "コストとして破棄する自分の手札1枚を選ぶ",
                "選擇我方 1 張手牌作為代價廢除",
                "选择我方 1 张手牌作为代价丢弃",
        ),
        BUFF_TARGET_PICK: PromptRef (
            "Choose 1 of your Digimon to gain ＜Raid＞ and +3000 DP for the turn",
                "ターン終了まで≪突進≫を得てDP+3000する自分のデジモン1体を選ぶ",
                "選擇我方 1 隻數碼寶貝在這個回合獲得《突進》、DP值+3000",
                "选择我方 1 只数码宝贝在本回合获得《突进》效果，且 DP+3000",
        ),
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with 6000 DP or less to delete",
                "消滅させる相手のDP6000以下のデジモンを1体選ぶ",
                "選擇要消滅的對方 1 隻 DP值6000 以下數碼寶貝",
                "选择要消灭的对方 1 只 DP不高于6000 的数码宝贝",
        ),
    }
    bt20_072("BT20-072") {
        GATE: PromptRef (
            "Play 1 level 4 or lower Digimon card with the [Ghost] trait from your trash without paying the cost?",
                "自分のトラッシュから、特徴に[ゴースト型]を持つLv.4以下のデジモンカードを1枚、コストを支払わずに登場させる？",
                "從我方廢卡區中，1 張擁有「幽靈型」特徵Lv.4以下的數碼寶貝卡不需耗費消耗值即可登場？",
                "从我方的废弃区中，不支付费用登场 1 张拥有「幽灵型」特征且等级不高于Lv.4的数码宝贝卡牌？",
        ),
    }
    bt20_073("BT20-073") {
        DELETE_OWN_GATE: PromptRef (
            "Delete 1 of your Digimon to delete 1 of your opponent's level 5 or lower Digimon?",
                "自分のデジモンを1体消滅させ、相手のLv.5以下のデジモンを1体消滅させる？",
                "消滅我方1隻數碼寶貝，以消滅 1 隻對方Lv.5以下的數碼寶貝？",
                "消灭我方1只数码宝贝，以消灭 1 只对方等级不高于Lv.5的数码宝贝？",
        ),
        DELETE_OWN_PICK: PromptRef (
            "Choose 1 of your Digimon to delete (as the cost)",
                "コストとして消滅する自分のデジモンを1体選ぶ",
                "選擇要作為費用消滅的我方1隻數碼寶貝",
                "选择要作为费用消灭的我方1只数码宝贝",
        ),
        DELETE_OPP_PICK: PromptRef (
            "Choose 1 of your opponent's level 5 or lower Digimon to delete",
                "消滅する相手のLv.5以下のデジモンを1体選ぶ",
                "選擇要消滅的 1 隻對方Lv.5以下的數碼寶貝",
                "选择要消灭的 1 只对方等级不高于Lv.5的数码宝贝",
        ),
        DEDIGI_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to ＜De-Digivolve 1＞",
                "≪退化1≫させる相手のデジモンを1体選ぶ",
                "選擇要進行《退化1》的對方數碼寶貝 1 隻",
                "选择要进行《退化1》的对方数码宝贝 1 只",
        ),
    }
    bt20_074("BT20-074") {
        RETURN_GATE: PromptRef (
            "Return 1 Digimon card with [Imperialdramon] in its name or the [Free] trait from your trash to your hand?",
                "自分のトラッシュから、名称に「インペリアルドラモン」を含むか特徴に「フリー」を持つデジモンカード1枚を手札に戻す？",
                "將我方廢卡區中 1 張名稱包含「帝皇龍甲獸」或擁有「自由種」特徵的數碼寶貝卡放回手牌？",
                "将我方废弃区中 1 张名称中包含“帝皇龙甲兽”或拥有“自由”特征的数码宝贝卡牌放回到手牌中？",
        ),
        RETURN_PICK: PromptRef (
            "Choose 1 Digimon card with [Imperialdramon] in its name or the [Free] trait in your trash to return to hand",
                "自分のトラッシュから、手札に戻す名称に「インペリアルドラモン」を含むか特徴に「フリー」を持つデジモンカード1枚を選ぶ",
                "選擇我方廢卡區中要放回手牌的 1 張名稱包含「帝皇龍甲獸」或擁有「自由種」特徵的數碼寶貝卡",
                "选择我方废弃区中要放回到手牌中的 1 张名称中包含“帝皇龙甲兽”或拥有“自由”特征的数码宝贝卡牌",
        ),
        DNA_GATE: PromptRef (
            "DNA digivolve 2 of your Digimon into [Imperialdramon: Dragon Mode] in your hand?",
                "自分のデジモン2体を、手札の[インペリアルドラモン：ドラゴンモード]へジョグレス進化させる？",
                "將我方 2 隻數碼寶貝合體進化成手牌中的「帝皇龍甲獸：龍型態」？",
                "将我方 2 只数码宝贝合步进化成手牌中的「帝皇龙甲兽：龙形态」？",
        ),
        DNA_SET_PROMPT: PromptRef (
            "Choose the [Imperialdramon: Dragon Mode] in your hand to DNA digivolve into and 2 of your Digimon as its sources",
                "ジョグレス進化先となる手札の[インペリアルドラモン：ドラゴンモード]と、素材となる自分のデジモン2体を選ぶ",
                "選擇要合體進化成的手牌「帝皇龍甲獸：龍型態」，以及作為素材的我方 2 隻數碼寶貝",
                "选择要合步进化成的手牌「帝皇龙甲兽：龙形态」，以及作为素材的我方 2 只数码宝贝",
        ),
    }
    bt20_075("BT20-075") {
        TRASH_TWO_PICK: PromptRef (
            "Choose 2 cards in your hand to trash",
                "破棄する自分の手札を2枚選ぶ",
                "選擇要廢除的 2 張我方手牌",
                "选择要丢弃的 2 张我方手牌",
        ),
        GRANT_PICK: PromptRef (
            "Choose 1 of your Digimon to gain ＜Raid＞ and ＜Piercing＞ and +4000 DP for the turn",
                "ターン終了まで≪突進≫と≪貫通≫を得てDP+4000する自分のデジモンを1体選ぶ",
                "選擇 1 隻我方數碼寶貝，在這個回合結束前，獲得《突進》和《貫通》，DP值+4000",
                "选择 1 只我方的数码宝贝，直到本回合结束为止，获得《突进》和《贯通》效果，且DP+4000",
        ),
    }
    bt20_076("BT20-076") {
        BLAST_SET_PROMPT: PromptRef (
            "＜Blast DNA Digivolve ([Dinobeemon] + [Paildramon])＞: choose one of each named material, one in your battle area and the other in hand.",
            "≪ブラストジョグレス《「ディノビーモン」+「パイルドラモン」》≫：指定の各名称から、自分のバトルエリアのデジモン1体と手札のカード1枚を、それぞれ異なる名称で選ぶ。",
            "《BLAST合體進化《「恐蜂獸」+「機甲龍獸」》》：選擇我方戰鬥區的1隻數碼寶貝與手牌的1張卡片，兩者須為不同的指定名稱。",
            "《突风合步<“恐蜂兽”+“机甲龙兽”>》：选择我方战斗区的1只数码宝贝与手牌的1张卡牌，两者须为不同的指定名称。",
        ),
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon with 11000 DP or less to delete",
                "消滅させるDP11000以下の相手のデジモンを1体選ぶ",
                "選擇要消滅的 DP值11000以下的對方數碼寶貝 1 隻",
                "选择要消灭的 DP不高于11000的对方数码宝贝 1 只",
        ),
        FM_PICK: PromptRef (
            "Choose the [Imperialdramon: Fighter Mode] in your hand or trash to digivolve into without paying the cost",
                "コストを支払わず進化する、手札かトラッシュの[インペリアルドラモン：ファイターモード]を選ぶ",
                "選擇要不需耗費消耗值進化成的、手牌或廢卡區的「帝皇龍甲獸：戰鬥型態」",
                "选择要不支付费用进化成的、手牌或废弃区的“帝皇龙甲兽：战士形态”",
        ),
    }
    bt20_077("BT20-077") {
        BLAST_PROMPT: PromptRef (
            "＜Blast Digivolve＞: digivolve 1 of your Digimon into HeavyMetaldramon ACE without paying the cost?",
                "≪ブラスト進化≫：自分のデジモン1体をヘヴィーメタルドラモンACEにコストを支払わず進化させる？",
                "《BLAST進化》：將我方 1 隻數碼寶貝不需耗費消耗值進化成「重金屬龍獸ACE」？",
                "《突风进化》：将我方 1 只数码宝贝不支付费用进化成“重金属龙兽ACE”？",
        ),
        TRASH_DOWN_PICK: PromptRef (
            "Choose the cards in your hand to trash (trash down to 4 — each trashed lowers the playable DP cap by 2000)",
                "手札を4枚になるまで破棄する（1枚につき登場可能DP上限が-2000）。破棄する手札を選ぶ",
                "選擇要廢除的手牌（廢除至剩 4 張，每張使可登場 DP 上限 -2000）",
                "选择要丢弃的手牌（丢弃至剩 4 张，每张使可登场 DP 上限 -2000）",
        ),
        PLAY_PICK: PromptRef (
            "Choose 1 Digimon card in your trash to play without paying the cost (within the DP maximum)",
                "自分のトラッシュから、コストを支払わずに登場させるDP上限内のデジモンカード1枚を選ぶ",
                "選擇我方廢卡區中要不需耗費消耗值登場的 1 張 DP值在上限內的數碼寶貝卡",
                "选择我方废弃区中要不支付费用登场的 1 张 DP在上限内的数码宝贝卡牌",
        ),
    }
    bt20_078("BT20-078") {
        DEDIGI_PICK: PromptRef (
            "Choose 1 of your opponent's Digimon to ＜De-Digivolve 1＞",
                "≪退化1≫させる相手のデジモンを1体選ぶ",
                "選擇要進行《退化1》的對方數碼寶貝 1 隻",
                "选择要进行《退化1》的对方数码宝贝 1 只",
        ),
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's play cost 4 or lower Digimon or Tamers to delete",
                "消滅させる登場コスト4以下の相手のデジモンかテイマーを1体選ぶ",
                "選擇要消滅的登場消耗值 4 以下對方數碼寶貝或馴獸師 1 隻",
                "选择要消灭的登场费用不高于 4 的对方数码宝贝或驯兽师 1 只",
        ),
    }
    bt20_079("BT20-079") {
        DELETE_LOWEST_LEVEL: PromptRef (
            "Choose 1 of your opponent's lowest-level Digimon to delete",
                "消滅する相手の最もLv.の低いデジモンを1体選ぶ",
                "選擇要消滅的 1 隻對方Lv.最低的數碼寶貝",
                "选择要消灭的 1 只对方Lv.数值最低的数码宝贝",
        ),
        GHOST_PLAY_GATE: PromptRef (
            "Play 1 level 5 or lower Digimon card with the [Ghost] trait from your trash without paying the cost?",
                "コストを支払わず、自分のトラッシュから特徴に[ゴースト型]を持つLv.5以下のデジモンカードを1枚登場させる？",
                "不需耗費消耗值，從我方廢卡區登場1張擁有「幽靈型」特徵且Lv.5以下的數碼寶貝卡？",
                "不支付费用，从我方废弃区登场1张拥有“幽灵型”特征且等级不高于Lv.5的数码宝贝卡牌？",
        ),
    }
    bt20_080("BT20-080") {
        TRASH_PLAY_GATE: PromptRef (
            "Play 1 level 4 or lower Digimon card with the [SoC] or [SEEKERS] trait from your trash without paying the cost?",
                "自分のトラッシュから、特徴に「SoC」か「シーカーズ」を持つLv.4以下のデジモンカード1枚をコストを支払わずに登場させる？",
                "從我方廢卡區不需耗費消耗值登場 1 張擁有「SoC」或「追尋者」特徵的 Lv.4 以下數碼寶貝卡？",
                "从我方废弃区不支付费用登场 1 张拥有“SoC”或“SEEKERS”特征且等级不高于 Lv.4 的数码宝贝卡牌？",
        ),
        ATTACKER_PICK: PromptRef (
            "Choose 1 of your Digimon to attack a player with",
                "プレイヤーをアタックさせる自分のデジモンを1体選ぶ",
                "選擇要攻擊玩家的我方 1 隻數碼寶貝",
                "选择要攻击玩家的我方 1 只数码宝贝",
        ),
    }
    bt20_081("BT20-081") {
        BLAST_DNA_PROMPT: PromptRef (
            "＜Blast DNA Digivolve ([Fenriloogamon] + [Kazuchimon])＞: DNA digivolve 1 of your specified Digimon and 1 specified card in your hand into this card without paying the cost?",
                "≪ブラストジョグレス《「フェンリルガモン」+「カヅチモン」》≫：指定の自分のデジモン1体と手札の指定のカード1枚で、このカードにコストを支払わずジョグレス進化させる？",
                "《BLAST合體進化《「芬里爾狼獸」+「建御雷獸」》》：以我方 1 隻指定的數碼寶貝和手牌中 1 張指定的卡片，不需耗費消耗值合體進化成這張卡片？",
                "《突风合步<“芬里尔魔狼兽”+“建御雷兽”>》：将我方 1 只指定的数码宝贝和手牌中 1 张指定的卡牌，不支付费用合步进化成此卡牌？",
        ),
        BLAST_SET_PROMPT: PromptRef (
            "＜Blast DNA Digivolve ([Fenriloogamon] + [Kazuchimon])＞: choose 1 of your specified Digimon in the battle area and 1 specified card in your hand, one of each named material.",
            "≪ブラストジョグレス《「フェンリルガモン」+「カヅチモン」》≫：指定の各名称から、自分のバトルエリアのデジモン1体と自分の手札のカード1枚を選ぶ。",
            "《BLAST合體進化《「芬里爾狼獸」+「建御雷獸」》》：選擇我方戰鬥區 1 隻指定的數碼寶貝與我方手牌 1 張指定的卡片，兩種名稱各選一。",
            "《突风合步<“芬里尔魔狼兽”+“建御雷兽”>》：选择我方战斗区的 1 只指定数码宝贝与我方手牌的 1 张指定卡牌，两种名称各选一。",
        ),
        DP_PICK_1: PromptRef (
            "Choose the 1st of your opponent's Digimon to give -10000 DP for the turn",
                "ターン終了までDPを-10000する相手のデジモンを1体目選ぶ",
                "選擇第 1 隻對方數碼寶貝，在這個回合結束前，DP值-10000",
                "选择第 1 只对方数码宝贝，直到本回合结束为止，DP-10000",
        ),
        DP_PICK_2: PromptRef (
            "Choose the 2nd (different) of your opponent's Digimon to give -10000 DP for the turn",
                "ターン終了までDPを-10000する相手のデジモンを2体目（別の）選ぶ",
                "選擇第 2 隻（不同的）對方數碼寶貝，在這個回合結束前，DP值-10000",
                "选择第 2 只（不同的）对方数码宝贝，直到本回合结束为止，DP-10000",
        ),
        DELETE_PICK: PromptRef (
            "Choose 1 of your opponent's 10000 DP or lower Digimon to delete",
                "消滅させるDP10000以下の相手のデジモンを1体選ぶ",
                "選擇要消滅的 1 隻DP值10000以下的對方數碼寶貝",
                "选择要消灭的 1 只DP不高于10000的对方数码宝贝",
        ),
        ATK_GATE: PromptRef (
            "Trash your top security card to activate 1 of this Digimon's [When Digivolving] effects?",
                "自分のセキュリティを上から1枚破棄して、このデジモンの【進化時】効果1つを発揮する？",
                "從我方安全區最上面廢除 1 張卡片，發揮此數碼寶貝 1 項【進化時】效果？",
                "丢弃我方安防区最上方的 1 张卡牌，发动此数码宝贝的 1 个【进化时】效果？",
        ),
    }
    bt20_082("BT20-082") {
        PREVENT_GATE: PromptRef (
            "Return 3 [Dex]/[DeathX]-named cards from your trash to the deck bottom so this Digimon doesn't leave?",
                "トラッシュから名称に「デクス」を含むカードを3枚デッキの下に戻し、このデジモンが離れるのを防ぐ？",
                "從廢卡區將 3 張名稱包含「死X(死亡)」的卡片放回卡組下面，使此數碼寶貝不離開？",
                "从废弃区将 3 张名称中包含“死X”的卡牌放回卡组最下方，使此数码宝贝不离开？",
        ),
        PREVENT_PICK: PromptRef (
            "Choose 3 [Dex]/[DeathX]-named cards in your trash to return to the deck bottom",
                "デッキの下に戻す、トラッシュの名称に「デクス」を含むカードを3枚選ぶ",
                "選擇要放回卡組下面的、廢卡區中 3 張名稱包含「死X(死亡)」的卡片",
                "选择要放回卡组最下方的、废弃区中 3 张名称中包含“死X”的卡牌",
        ),
    }
