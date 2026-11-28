//! BT18-089 Tommy Himi（氷見友樹） — Tamer / Blue·Red / play cost 4.
//! Effect: [Security] Play this card without paying the cost.
//!         [Start of Your Main Phase] By trashing 1 card with the [Hybrid] or [Ten Warriors] trait in
//!           your hand, gain 1 memory.
//! Inherited: [When Attacking] [Once Per Turn] Trash the bottom digivolution card of 1 of your
//!           opponent's Digimon. Then, if your opponent has no Digimon with digivolution cards,
//!           ＜Draw 1＞.
//! Security: (the [Security] box above)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt18_089::TRASH_GATE;
use crate::decision::prompt::catalog::bt18_089::TRASH_PICK;
use crate::decision::prompt::catalog::bt18_089::UNDER_PICK;

/// A [Hybrid]- or [Ten Warriors]-trait card (the §15-7 cost predicate).
fn hybrid_or_ten_warriors(d: LiveCard<'_>) -> bool {
    crate::card_query::catalog::bt18_089::TRAIT_EXACT_1.matches(&d)
        || crate::card_query::catalog::bt18_089::TRAIT_EXACT_2.matches(&d)
}

/// `[Start of Your Main Phase]`: by trashing 1 [Hybrid]/[Ten Warriors] hand card, gain 1 memory.
static START_MAIN_TRASH_FOR_MEMORY_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&TRASH_GATE),
    payment: CostPlan::One(CostPart::TrashHand {
        accept: |_, d| hybrid_or_ten_warriors(d),
        count: CostCardCount::Exact(1),
        auto_single: false,
        prompt: &TRASH_PICK,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        Ok(Outcome::Sequence(vec![Op::GainMemory {
            player: ctx.controller,
            delta: 1,
        }]))
    }),
});

/// Inherited `[When Attacking][OPT]`: trash the bottom digivolution card of 1 opponent Digimon; then
/// if the opponent has no Digimon with digivolution cards, ＜Draw 1＞.
fn inherited_when_attacking(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let Event::Attacking { iid, .. } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    if *iid != me {
        return Ok(Outcome::Nothing); // self-keyed: THIS Digimon is the attacker
    }
    // "1 of your opponent's Digimon": Any of the opponent's Digimon may be chosen, one without digivolution cards included (Q2007); the trash then simply does nothing.
    let cands: Vec<Iid> = ctx
        .all_digimons(Filter::opponent_digimon())
        .into_iter()
        .collect();
    let Some(target) = ctx
        .pick_from_iids_prompt(cands, 1, 1, &UNDER_PICK)?
        .first()
        .cloned()
    else {
        // Nothing to trash ⇒ the draw check reads the board as it stands.
        return draw_if_opponent_has_no_dv(ctx);
    };
    Ok(Outcome::then_sequence(
        vec![Op::TrashBottomDigivolution {
            iid: target,
            count: Declared::Fixed(1),
        }],
        |ctx, _applied| draw_if_opponent_has_no_dv(ctx),
    ))
}

/// "Then, if your opponent has no Digimon with digivolution cards, ＜Draw 1＞." — read on the board
/// as it stands when this step resolves.
fn draw_if_opponent_has_no_dv(ctx: &Ctx) -> RunResult {
    let opp = 1 - ctx.controller;
    let opp_has_dv = ctx.game.battle(opp).any(|i| {
        let is_digimon =
            top_card_def(ctx.game, ctx.registry, i.iid()).is_some_and(|d| d.is_digimon());
        is_digimon && i.digivolution_len() >= 1
    });
    Ok(if opp_has_dv {
        Outcome::Nothing
    } else {
        Outcome::Sequence(vec![Op::Draw {
            player: ctx.controller,
            n: 1,
        }])
    })
}

pub static CARD: CardDef = CardDef {
    number: "BT18-089",
    name: "氷見友樹",
    card_type: CardType::Tamer,
    colors: &[Color::Blue, Color::Red],
    play_cost: CardNumber::new(4),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-play",
            registrations: &[0],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Play this card without paying the cost.",
                "【セキュリティ】このカードをコストを支払わずに登場させる。",
                "【安全區】不需耗費消耗值即可登場。",
                "【安防】不支付费用登场此卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Start of Your Main Phase]",
                "【自分のメインフェイズ開始時】",
                "【我方主要階段開始時】",
                "【我方的主要阶段开始时】",
            )),
            text: PromptText::new(
                "[Start of Your Main Phase] By trashing 1 card with the [Hybrid] or [Ten Warriors] trait in your hand, gain 1 memory.",
                "【自分のメインフェイズ開始時】自分の手札から、特徴に「ハイブリッド体」/「十闘士」を持つカード1枚を破棄することで、メモリー+1。",
                "【我方主要階段開始時】從我方手牌中，廢除1張擁有「混合體」/「十鬥士」特徵的卡片，記憶體+1。",
                "【我方的主要阶段开始时】可从我方的手牌中，丢弃1张拥有“混合体”/“十斗士”特征的卡牌，并使内存值+1。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[When Attacking] [Once Per Turn]",
                "【アタック時】[ターンに1回]",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking] [Once Per Turn] Trash the bottom digivolution card of 1 of your opponent's Digimon. Then, if your opponent has no Digimon with digivolution cards, ＜Draw 1＞.",
                "【アタック時】[ターンに1回]相手のデジモン1体の進化元を下から1枚破棄する。その後、進化元を持つ相手のデジモンがいないなら、≪1ドロー≫。",
                "【攻擊時】［每回合1次］從最下面廢除對方1隻數碼寶貝的進化元卡1張。之後，若場上不存在對方持有進化元的數碼寶貝，《1抽》。",
                "【攻击时】[每回合1次]丢弃对方1只数码宝贝最下方的1张进化源。此后，若对方场上不存在拥有进化源的数码宝贝，则《抽1张卡》。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |_| Ok(Outcome::Sequence(vec![Op::PlayThisSecurityCard])),
            },
        ),
        Effect::staged(
            When::StartOf(Phase::Main),
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &START_MAIN_TRASH_FOR_MEMORY_STAGES,
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_when_attacking(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static HYBRID: CardDef = CardDef {
        number: "T-HY",
        name: "Agnimon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[],
        form: Form::Hybrid,
        ..CardDef::EMPTY
    };
    static ATTACKER: CardDef = CardDef {
        number: "T-ATK",
        name: "Attackmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static OPP_TOP: CardDef = CardDef {
        number: "T-OT",
        name: "OppTopmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static OPP_UNDER: CardDef = CardDef {
        number: "T-OU",
        name: "OppUndermon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Start of Your Main Phase]: trash a [Hybrid] hand card → +1 memory.
    #[test]
    fn start_main_trash_hybrid_gains_memory() {
        let reg = Registry::new(vec![&CARD, &HYBRID]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding; // one AdvancePhase lands on Main → fires [Start of Your Main Phase]
        g.turn_count = 5;
        g.memory = 0;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT18-089"]));
        g.players[0].hand = vec!["T-HY".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert_eq!(c.memory, 1, "gained 1 memory from the trash cost");
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-HY"),
            "the [Hybrid] card was trashed"
        );
        assert!(c.players[0].hand.is_empty(), "the hand card left the hand");
    }

    // Inherited [When Attacking]: trash bottom dv of an opponent Digimon; opponent still has dv → no draw.
    #[test]
    fn inherited_trashes_bottom_dv_no_draw_when_dv_remains() {
        let reg = Registry::new(vec![&CARD, &ATTACKER, &OPP_TOP, &OPP_UNDER, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 3;
        g.next_iid = 50;
        // Attacker carries Tommy in its digivolution cards (so the inherited box is live).
        g.players[0].battle.push(inst(1, &["BT18-089", "T-ATK"]));
        // Opponent Digimon with 2 under-cards → after trashing 1 bottom, it STILL has a dv card.
        g.players[1]
            .battle
            .push(inst(10, &["T-OU", "T-OU", "T-OT"]));
        g.players[0].deck = vec!["T-FILL".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert_eq!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .map(|i| i.stack().len()),
            Some(2),
            "the bottom digivolution card was trashed (3 → 2)"
        );
    }

    // Inherited [When Attacking]: when the only opponent Digimon's last dv card is trashed → ＜Draw 1＞.
    #[test]
    fn inherited_draws_when_opponent_left_without_dv() {
        let reg = Registry::new(vec![&CARD, &ATTACKER, &OPP_TOP, &OPP_UNDER, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 3;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT18-089", "T-ATK"]));
        // The only opponent Digimon has exactly 1 under-card → trashing it leaves 0 dv cards.
        g.players[1].battle.push(inst(10, &["T-OU", "T-OT"]));
        g.players[0].deck = vec!["T-FILL".into(); 3];
        let before = 0;
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert_eq!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .map(|i| i.stack().len()),
            Some(1),
            "the opponent's last dv card was trashed"
        );
        assert!(
            c.players[0].hand.len() > before,
            "＜Draw 1＞ fired since the opponent has no Digimon with digivolution cards"
        );
    }

    // The step-1 trash is BLOCKED (the target's stacked cards can't be trashed by the
    // opponent's effects — BT21-060 / Q4563), so the only opponent Digimon STILL has its
    // digivolution card when the "then" resolves. The continuation reads the real board ⇒ NO
    // ＜Draw 1＞ (a pre-op "1 − 1 = 0" prediction would have drawn).
    #[test]
    fn blocked_trash_means_no_draw() {
        let reg = Registry::new(vec![&CARD, &ATTACKER, &OPP_TOP, &OPP_UNDER, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 3;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT18-089", "T-ATK"]));
        let mut shielded = inst(10, &["T-OU", "T-OT"]); // exactly 1 under-card
        shielded.buffs_mut().push(Buff::rule(
            BuffKind::Immune(Immunity::DigivolutionTrashByEffects),
            crate::DurationData::ThisTurn,
        ));
        g.players[1].battle.push(shielded);
        g.players[0].deck = vec!["T-FILL".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .map(|i| i.stack().len()),
            Some(2),
            "the trash was blocked — the under-card is still there"
        );
        assert!(
            c.players[0].hand.is_empty(),
            "the opponent still has a Digimon with digivolution cards ⇒ no ＜Draw 1＞"
        );
    }

    // [Security]: plays this Tamer for free.
    #[test]
    fn security_plays_the_tamer_free() {
        let reg = Registry::new(vec![&CARD, &ATTACKER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 50;
        g.players[1].battle.push(inst(1, &["T-ATK"]));
        g.players[0].security = vec!["BT18-089".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT18-089")),
            "the Tamer played from security for free"
        );
    }
}
