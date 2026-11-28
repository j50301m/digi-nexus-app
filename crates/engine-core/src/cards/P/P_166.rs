//! P-166 Galemon / ゲイルモン — green Digimon, Lv.4, DP4000, play4, green Lv.3:2.
//! 成熟期 / データ種 / 鳥竜型・リベレイター.
//! 【登場時】【進化時】デジモン1体をレストできる。その後、自分のターンなら、このデジモンを手札の特徴に「鳥」を含むデジモンカードに進化できる。レスト状態の他のデジモン1体ごとに、この効果で支払う進化コスト-1。
//! Inherited: 【自分のターン】このデジモンをDP+2000。 Security: none.
//! Q4276: count other suspended Digimon after Hidden Potential Discovered!'s suspension payment.

use crate::cards::prelude::*;
use crate::decision::prompt::catalog::p_166::{EVOLVE, SUSPEND};

fn digivolve(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx
        .self_iid
        .clone()
        .filter(|_| ctx.game.turn() == ctx.controller)
    else {
        return Ok(Outcome::Nothing);
    };
    let payment = ctx.live_digivolve_payment(|ctx| {
        (0..2)
            .flat_map(|p| ctx.game.battle(p))
            .filter(|inst| {
                Some(inst.iid()) != ctx.source
                    && inst.suspended()
                    && top_card_def(ctx.game, ctx.registry, inst.iid())
                        .is_some_and(|d| d.is_digimon())
            })
            .count() as u32
    });
    let candidates: Vec<_> = ctx
        .effect_digivolve_candidates(
            &me,
            CardZone::Hand,
            &crate::effect_evolution::catalog::p_166::RESPECT.mode(),
            LineScope::PrintedRequirements,
            None,
            &|d| d.is_digimon_card() && crate::card_query::catalog::p_166::BIRD.matches(&d),
        )
        .into_iter()
        .filter(|&index| ctx.printed_hand_digivolution_payment_allows(&me, index, &payment.clone()))
        .collect();
    if candidates.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let cards = candidates
        .iter()
        .filter_map(|&i| ctx.game.own_hand().get(i).cloned())
        .collect();
    let Some(&hand_index) = ctx
        .pick_from_cards_prompt(cards, 0, 1, &EVOLVE)?
        .first()
        .and_then(|&i| candidates.get(i))
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::EffectDigivolveFromHand {
        controller: ctx.controller,
        target: me,
        hand_index,
        payment,
        requirements: crate::effect_evolution::catalog::p_166::RESPECT.mode(),
        lines: LineScope::PrintedRequirements,
        line_cost_cap: None,
    }]))
}

fn on_play_or_digivolving(ctx: &Ctx) -> RunResult {
    match ctx.pick_digimon_prompt(Filter::any_digimon(), true, &SUSPEND)? {
        Some(iid) => Ok(Outcome::then_sequence(
            vec![Op::Suspend { iid }],
            |ctx, _| digivolve(ctx),
        )),
        None => digivolve(ctx),
    }
}

static MAIN: EffectBox = EffectBox {
    turn: TurnScope::Unmarked,
    active_at: EffectLocation::Top,
    uses_per_turn: 0,
    condition: None,
    run: |ctx| on_play_or_digivolving(ctx),
};

pub static CARD: CardDef = CardDef {
    number: "P-166",
    name: "ゲイルモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    form: Form::Champion,
    attribute: Attribute::Data,
    traits: &[TypeTrait::BIRD_DRAGON, TypeTrait::LIBERATOR],
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
        level: Some(3),
        cost: 2,
        ..DigivolveReq::EMPTY
    }],
    effect_texts: &[
        EffectText {
            passive: &[PassiveEffectRef::Persistent(0)],
            id: "inherited-1",
            registrations: &[],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[Your Turn]",
                "【自分のターン】",
                "【我方回合】",
                "【我方的回合】",
            )),
            text: PromptText::new(
                "[Your Turn] This Digimon gets +2000 DP.",
                "【自分のターン】このデジモンをDP+2000。",
                "【我方回合】此數碼寶貝的DP值+2000。",
                "【我方的回合】此数码宝贝的DP+2000。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] You may suspend 1 Digimon. Then, if it's your turn, this Digimon may digivolve into a Digimon card with [Avian] or [Bird] in any of its traits in the hand. For every other suspended Digimon, reduce this effect's digivolution cost by 1.",
                "【登場時】【進化時】デジモン1体をレストできる。その後、自分のターンなら、このデジモンを手札の特徴に「鳥」を含むデジモンカードに進化できる。レスト状態の他のデジモン1体ごとに、この効果で支払う進化コスト-1。",
                "【登場時】【進化時】1隻數碼寶貝可以休息。之後，若是我方回合，此數碼寶貝可以進化成手牌中含有「鳥」特徵的數碼寶貝卡。每有1隻其他休息狀態的數碼寶貝，以此效果耗費進化消耗值-1。",
                "【登场时】【进化时】可以将1只数码宝贝转换为休息状态。此后，若在我方的回合中，则可以将此数码宝贝进化成手牌中的特征中包含“鸟”的数码宝贝卡牌。场上每存在1只休息状态的其它数码宝贝，通过此效果需支付的进化费用-1。",
            ),
        },
    ],
    effects: &[MAIN.at(When::OnPlay), MAIN.at(When::WhenDigivolving)],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Dp(2000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BIRD: CardDef = CardDef {
        number: "T558-BIRD",
        name: "T558-BIRD",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(9),
        traits: &[TypeTrait::BIRD],
        digivolve: &[DigivolveReq {
            colors: &[Color::Green],
            level: Some(4),
            cost: 9,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    const FILL: CardDef = CardDef {
        number: "T558-FILL",
        name: "T558-FILL",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static TAMER: CardDef = CardDef {
        number: "T558-TAMER",
        card_type: CardType::Tamer,
        ..FILL
    };
    static SPAWNER: CardDef = CardDef {
        number: "T558-SPAWNER",
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |_| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::PlayCardFromZone {
                            player: 1,
                            zone: Zone::Hand,
                            index: 0,
                            payment: Payment::WithoutPaying,
                            trigger_on_play: true,
                            then_grant: None,
                            enters_suspended: false,
                        },
                    ]))
                },
            },
        )],
        ..FILL
    };

    fn setup() -> (Game, Registry) {
        let registry = Registry::new(vec![
            &CARD,
            &BIRD,
            &FILL,
            &TAMER,
            &SPAWNER,
            crate::cards::card("BT3-103").unwrap(),
        ]);
        let mut game = Game::new();
        game.phase = Phase::Main;
        game.turn_count = 3;
        game.memory = 10;
        game.next_iid = 20;
        game.players[0].battle = vec![
            Instance::new(1, vec![FILL.number.into()]),
            Instance::new(2, vec![FILL.number.into()]),
        ];
        game.players[1].battle = vec![Instance::new(10, vec![FILL.number.into()])];
        game.players[0].hand = vec!["BT3-103".into(), "P-166".into(), BIRD.number.into()];
        for p in &mut game.players {
            p.deck = vec![FILL.number.into(); 6];
            p.security = vec![SecCard::down(FILL.number.into()); 3];
        }
        (game, registry)
    }

    fn answer<'a>(engine: &mut Engine<'a>, registry: &'a Registry, answer: Answer) -> StepResult {
        let snapshot =
            serde_json::from_value(serde_json::to_value(engine.snapshot()).unwrap()).unwrap();
        *engine = Engine::restore(snapshot, registry);
        engine.answer_choice(answer)
    }

    fn pay_hpd<'a>(engine: &mut Engine<'a>, registry: &'a Registry) -> StepResult {
        assert_eq!(
            answer(engine, registry, Answer::Bool(true)),
            StepResult::AwaitDecision
        );
        answer(engine, registry, Answer::Iids(vec![2]))
    }

    fn begin(engine: &mut Engine<'_>) {
        assert_eq!(
            engine.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::Idle
        );
        assert_eq!(
            engine.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
    }

    #[test]
    fn q4276_counts_the_second_suspension_after_payment_and_replay() {
        let (game, registry) = setup();
        let mut engine = Engine::new(game, &registry);
        begin(&mut engine);
        assert_eq!(
            answer(&mut engine, &registry, Answer::Iids(vec![10])),
            StepResult::AwaitDecision
        );
        assert_eq!(
            answer(&mut engine, &registry, Answer::Indices(vec![0])),
            StepResult::AwaitDecision
        );
        assert_eq!(pay_hpd(&mut engine, &registry), StepResult::Idle);
        let game = engine.committed();
        assert_eq!(game.memory, 4, "10 - play4 - (9 - P166's2 - HPD's5)");
        assert_eq!(
            game.players[0]
                .battle
                .last()
                .unwrap()
                .stack()
                .last()
                .unwrap()
                .as_str(),
            BIRD.number
        );
        assert_eq!(
            crate::effective_dp(game, &registry, 20),
            10000,
            "inherited +2000 on your turn"
        );
        assert!(game.next_digisorption_window.is_none());
    }

    #[test]
    fn self_tamers_and_breeding_do_not_inflate_the_other_digimon_count() {
        let (mut game, registry) = setup();
        let mut tamer = Instance::new(3, vec![TAMER.number.into()]);
        tamer.suspended = true;
        let mut egg = Instance::new(4, vec![FILL.number.into()]);
        egg.suspended = true;
        game.players[0].battle.push(tamer);
        game.players[0].breeding.push(egg);
        let mut engine = Engine::new(game, &registry);
        begin(&mut engine);
        assert_eq!(
            answer(&mut engine, &registry, Answer::Iids(vec![20])),
            StepResult::AwaitDecision
        );
        assert_eq!(
            answer(&mut engine, &registry, Answer::Indices(vec![0])),
            StepResult::AwaitDecision
        );
        assert_eq!(pay_hpd(&mut engine, &registry), StepResult::Idle);
        assert_eq!(
            engine.committed().memory,
            3,
            "only HPD's other Digimon counts: 10-4-(9-1-5)"
        );
    }

    #[test]
    fn may_skip_first_processing_and_still_digivolve_or_decline_evolution() {
        for evolve in [false, true] {
            let (game, registry) = setup();
            let mut engine = Engine::new(game, &registry);
            begin(&mut engine);
            assert_eq!(
                answer(&mut engine, &registry, Answer::Iids(vec![])),
                StepResult::AwaitDecision
            );
            let step = answer(
                &mut engine,
                &registry,
                Answer::Indices(if evolve { vec![0] } else { vec![] }),
            );
            if evolve {
                assert_eq!(step, StepResult::AwaitDecision);
                assert_eq!(pay_hpd(&mut engine, &registry), StepResult::Idle);
                assert_eq!(engine.committed().memory, 3);
            } else {
                assert_eq!(step, StepResult::Idle);
                assert_eq!(engine.committed().memory, 6);
                assert_eq!(
                    engine.committed().players[0]
                        .battle
                        .last()
                        .unwrap()
                        .stack()
                        .last()
                        .unwrap()
                        .as_str(),
                    "P-166"
                );
            }
        }
    }

    #[test]
    fn when_digivolving_uses_the_same_processing_and_inherited_bonus_expires_on_other_turn() {
        let (mut game, registry) = setup();
        game.players[0].hand.remove(0);
        let mut engine = Engine::new(game, &registry);
        assert_eq!(
            engine.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            answer(&mut engine, &registry, Answer::Iids(vec![10])),
            StepResult::AwaitDecision
        );
        assert_eq!(
            answer(&mut engine, &registry, Answer::Indices(vec![0])),
            StepResult::Idle
        );
        let game = engine.committed();
        assert_eq!(game.memory, 0, "10-2-(9-1)");
        assert_eq!(crate::effective_dp(game, &registry, 1), 10000);
        let mut other_turn = game.clone();
        other_turn.turn = 1;
        assert_eq!(crate::effective_dp(&other_turn, &registry, 1), 8000);
    }

    #[test]
    fn opponents_turn_still_suspends_but_does_not_offer_evolution() {
        let (mut game, registry) = setup();
        game.players[0].battle = vec![Instance::new(1, vec![SPAWNER.number.into()])];
        game.players[1].hand = vec!["P-166".into(), BIRD.number.into()];
        let mut engine = Engine::new(game, &registry);
        assert_eq!(
            engine.act(Action::ActivateMain { iid: 1 }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            answer(&mut engine, &registry, Answer::Iids(vec![1])),
            StepResult::Idle
        );
        assert!(engine.committed().players[0].battle[0].suspended);
        assert_eq!(engine.committed().players[1].hand.len(), 1);
        assert_eq!(
            engine.committed().players[1]
                .battle
                .last()
                .unwrap()
                .stack()
                .last()
                .unwrap()
                .as_str(),
            "P-166"
        );
    }
    #[test]
    fn already_resting_digimon_remains_a_legal_first_target_and_independent_evolution_can_skip() {
        let (mut game, registry) = setup();
        game.players[0].hand.remove(0);
        game.players[1].battle[0].suspended = true;
        let mut engine = Engine::new(game, &registry);
        assert_eq!(
            crate::state_selection_test_support::input(
                &mut engine,
                &registry,
                Ok(Action::PlayFromHand { player: 0, idx: 0 })
            ),
            StepResult::AwaitDecision
        );
        assert!(
            matches!(engine.decision().unwrap().kind.selection_kind(),DecisionKind::ChooseDigimon {options,..} if options.contains(&10))
        );
        assert_eq!(
            crate::state_selection_test_support::answer(
                &mut engine,
                &registry,
                Answer::Iids(vec![10])
            ),
            StepResult::AwaitDecision
        );
        assert_eq!(
            crate::state_selection_test_support::answer(
                &mut engine,
                &registry,
                Answer::Indices(vec![])
            ),
            StepResult::Idle
        );
        assert!(engine.game().players[1].battle[0].suspended);
        assert_eq!(engine.game().memory, 6);
        assert_eq!(
            engine.game().players[0]
                .battle
                .last()
                .unwrap()
                .stack_top()
                .unwrap(),
            "P-166"
        );
    }
}
