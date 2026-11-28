//! BT4-093 Thomas H. Norstein（トーマ・H・ノルシュタイン） — Blue Tamer, play cost 3.
//! Effect: [On Play] Trigger ＜Draw 1＞. (Draw 1 card from your deck.)
//!         [Main] If your opponent has 8 or more cards in their hand, you may suspend this Tamer to
//!           unsuspend 1 of your Digimon with [Gao] in its name.
//! Inherited: (none)
//! Security: [Security] Play this card without paying its memory cost.
//!
//! References: §15-7, §15-7-5, §15-8-4.

use crate::card_query::catalog::bt4_093 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt4_093::MAIN_GATE;
use crate::decision::prompt::catalog::bt4_093::UNSUSPEND_PICK;

fn gao_unsuspend_candidates(ctx: &Ctx) -> Vec<Iid> {
    ctx.all_digimons(Filter::your_digimon().matches_name(&query::NAME_CONTAINS_1))
}

/// `[Main]` is offered while the printed "if" holds (the OPPONENT holds ≥8 hand cards) and the
/// suspend cost is payable (§15-8-4-4-1). §15-7-5: owning a suspended [Gao] Digimon to unsuspend is
/// NOT part of that — with none, the half after the cost simply has nothing to do.
fn main_can_activate(ctx: &Ctx) -> bool {
    let opp = 1 - ctx.controller;
    if ctx.game.hand_len(opp) < 8 {
        return false;
    }
    let Some(me) = ctx.self_iid.clone() else {
        return false;
    };
    !is_suspended(ctx.game, &me) && !ctx.restricted(&me, Restriction::Suspend)
}

const MAIN_UNSUSPEND_GAO_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        if !main_can_activate(ctx) {
            return false;
        }
        let Some(_me) = ctx.self_iid.clone() else {
            return false;
        };
        // §15-7-4: "by suspending this Tamer" is optional — the gate is the run's first question.

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&MAIN_GATE),
        payment: CostPlan::One(CostPart::SuspendSelf),
        benefit: &EffectStage::Process(|ctx, _| {
            // §15-8-3-7: the [Gao] candidates are read after the suspend was paid.
            let cands = gao_unsuspend_candidates(ctx);
            let Some(target) = ctx
                .pick_from_iids_prompt(cands, 1, 1, &UNSUSPEND_PICK)?
                .first()
                .cloned()
            else {
                return Ok(Outcome::Nothing);
            };
            Ok(Outcome::Sequence(vec![Op::Unsuspend { iid: target }]))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT4-093",
    name: "トーマ・H・ノルシュタイン",
    card_type: CardType::Tamer,
    colors: &[Color::Blue],
    play_cost: CardNumber::new(3),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-play",
            registrations: &[2],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Play this card without paying its memory cost.",
                "【セキュリティ】このカードをコストを支払わずに登場させる。",
                "【安全區】不需耗費消耗值即可登場。",
                "【安防】不支付费用登场此卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play]",
                "【登場時】",
                "【登場時】",
                "【登场时】",
            )),
            text: PromptText::new(
                "[On Play] Trigger ＜Draw 1＞. (Draw 1 card from your deck.)",
                "【登場時】≪1ドロー≫（自分のデッキからカードを1枚引く）",
                "【登場時】《1抽》（從我方的卡組中抽取1張卡片）",
                "【登场时】《抽1张卡》（从我方的卡组上方抽取1张卡牌）",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main]",
                "【メイン】",
                "【主要】",
                "【主要】",
            )),
            text: PromptText::new(
                "[Main] If your opponent has 8 or more cards in their hand, you may suspend this Tamer to unsuspend 1 of your Digimon with [Gao] in its name.",
                "【メイン】相手の手札が8枚以上のとき、このテイマーをレストさせることで、名称に「ガオ」を含む自分のデジモン1体をアクティブにする。",
                "【主要】對方的手牌有8張以上時，使此馴獸師休息，我方1隻名稱包含「迦奧」的數碼寶貝置為活動狀態。",
                "【主要】当对方持有8张或更多的手牌时，可将此驯兽师转换为休息状态，并将名称中包含“加奥”的1只数码宝贝转换为活跃状态。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(Outcome::Sequence(vec![Op::Draw {
                        player: ctx.controller,
                        n: 1,
                    }]))
                },
            },
        ),
        Effect::staged(
            When::Main,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: Some(EffectCondition::AtActivation(main_can_activate)),
                stages: &MAIN_UNSUSPEND_GAO_STAGES,
            },
        ),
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
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static GAO: CardDef = CardDef {
        number: "T-GAO",
        name: "ガオモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Option,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(0),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    fn opp_hand(n: usize) -> Vec<CardId> {
        vec!["T-FILL".into(); n]
    }

    // [On Play]: Draw 1.
    #[test]
    fn on_play_draws_one() {
        let reg = Registry::new(vec![&CARD, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 10;
        g.players[0].hand = vec!["BT4-093".into()];
        g.players[0].deck = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle
        );
        assert_eq!(e.committed().players[0].hand.len(), 1, "drew 1");
    }

    // [Main]: opp hand ≥8 + a suspended [Gao] → suspend Thomas, unsuspend the Gao.
    #[test]
    fn main_unsuspends_gao_when_opponent_hand_large() {
        let reg = Registry::new(vec![&CARD, &GAO, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.players[0].battle.push(stack_of(1, &["BT4-093"], false)); // Thomas (unsuspended)
        g.players[0].battle.push(stack_of(2, &["T-GAO"], true)); // a suspended Gaomon
        g.players[1].hand = (opp_hand(8)).into_iter().map(Into::into).collect(); // ≥8 → the "if" holds
        let actions = crate::legal_actions(&g, &reg).expect("board query settles");
        assert!(
            actions.contains(&Action::ActivateMain { iid: 1 }),
            "offered when opp hand ≥8"
        );
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 1 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // activation gate
                _ => e.answer_choice(Answer::Iids(vec![2])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap()
                .suspended,
            "Thomas suspended"
        );
        assert!(
            !c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .unwrap()
                .suspended,
            "Gaomon unsuspended"
        );
    }

    // effect[2] [Security]: play this Tamer for free off a security check.
    #[test]
    fn security_plays_tamer_free() {
        static ATTACKER: CardDef = CardDef {
            number: "T-ATK",
            name: "Atkmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(3),
            dp: CardNumber::new(3000),
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &ATTACKER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 50;
        g.players[1].battle.push(stack_of(1, &["T-ATK"], false));
        g.players[0].security = vec!["BT4-093".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(false));
        }
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT4-093")),
            "Thomas was played from security for free"
        );
    }

    // §15-7-5 (ruling 99): with the printed "if" met and the suspend payable, the [Main] stays
    // declarable even with no SUSPENDED [Gao] to unsuspend. Thomas really suspends, nothing is
    // unsuspended, and no §15-7-2 "not executed" line is emitted.
    #[test]
    fn the_main_is_declarable_with_no_suspended_gao() {
        let reg = Registry::new(vec![&CARD, &GAO, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.players[0].battle.push(stack_of(1, &["BT4-093"], false)); // Thomas (unsuspended)
        g.players[0].battle.push(stack_of(2, &["T-GAO"], false)); // an UNSUSPENDED Gaomon
        g.players[1].hand = (opp_hand(8)).into_iter().map(Into::into).collect();
        assert!(
            crate::legal_actions(&g, &reg)
                .expect("board query settles")
                .contains(&Action::ActivateMain { iid: 1 }),
            "the printed condition holds and the suspend is payable"
        );
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::ActivateMain { iid: 1 }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.answer_choice(Answer::Bool(true)),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Iids(vec![2])), StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.suspended),
            "the cost really was paid"
        );
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was executed — no §15-7-2 line"
        );
    }

    // [Main] not offered when the opponent has < 8 cards.
    #[test]
    fn main_not_offered_below_eight() {
        let reg = Registry::new(vec![&CARD, &GAO, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.players[0].battle.push(stack_of(1, &["BT4-093"], false));
        g.players[0].battle.push(stack_of(2, &["T-GAO"], true));
        g.players[1].hand = (opp_hand(7)).into_iter().map(Into::into).collect();
        let actions = crate::legal_actions(&g, &reg).expect("board query settles");
        assert!(
            !actions.contains(&Action::ActivateMain { iid: 1 }),
            "not offered below 8"
        );
    }

    // §15-7-4: declining the gate suspends nothing and unsuspends nothing.
    #[test]
    fn declining_the_main_gate_pays_nothing() {
        let reg = Registry::new(vec![&CARD, &GAO, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.players[0].battle.push(stack_of(1, &["BT4-093"], false));
        g.players[0].battle.push(stack_of(2, &["T-GAO"], true));
        g.players[1].hand = (opp_hand(8)).into_iter().map(Into::into).collect();
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::ActivateMain { iid: 1 }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Bool(false)), StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .expect("Thomas")
                .suspended,
            "Thomas stayed unsuspended — the cost was never paid"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .expect("ガオモン")
                .suspended,
            "the [Gao] Digimon stayed suspended"
        );
        assert!(
            crate::legal_actions(c, &reg)
                .expect("board query settles")
                .contains(&Action::ActivateMain { iid: 1 }),
            "declining is not an activation — the [Main] is still declarable"
        );
    }

    use crate::state_selection_test_support::{input, instance as selection_b_instance};

    fn selection_b_game() -> Game {
        let mut game = Game::new();
        game.phase = Phase::Main;
        game.turn_count = 5;
        game.memory = 10;
        game.next_iid = 100;
        game
    }

    fn selection_b_default(decision: &Decision) -> Answer {
        match decision.kind.selection_kind() {
            DecisionKind::ChoosePendingEffect { options } => Answer::Number(options.len() as i32),
            _ if matches!(decision.kind, DecisionKind::Optional { .. }) => Answer::Optional(None),
            _ => crate::card_test_choices::first_complete_selection(&decision.kind),
        }
    }

    fn selection_b_drive<'r>(
        engine: &mut Engine<'r>,
        registry: &'r Registry,
        requested: Action,
        mut choose: impl FnMut(&Decision, &Game) -> Answer,
    ) -> Vec<crate::CompletedAction> {
        let action = crate::legal_actions(engine.game(), registry)
            .expect("legal board query")
            .into_iter()
            .find(|action| *action == requested)
            .expect("scenario action is currently legal");
        let mut result = input(engine, registry, Ok(action));
        let mut completed = Vec::new();
        for _ in 0..64 {
            completed.extend_from_slice(engine.completed_steps());
            if result != StepResult::AwaitDecision {
                assert_eq!(result, StepResult::Idle);
                return completed;
            }
            let decision = engine.decision().expect("paused decision").clone();
            let requested = choose(&decision, engine.game());
            let answer = match (&decision.kind, requested) {
                (DecisionKind::Optional { .. }, Answer::Bool(false)) => Answer::Optional(None),
                (DecisionKind::Optional { .. }, Answer::Iids(iids)) if iids.is_empty() => {
                    Answer::Optional(None)
                }
                (_, answer @ Answer::Optional(_)) => answer,
                (_, answer) => decision.kind.selected_answer(answer),
            };
            result = input(engine, registry, Err(answer));
        }
        panic!(
            "scenario exceeded the decision bound: {:?}",
            engine.decision()
        );
    }

    fn selection_b_options(decision: &Decision, expected: &[crate::Iid]) {
        let DecisionKind::ChooseDigimon { options, .. } = decision.kind.selection_kind() else {
            panic!("expected target selection")
        };
        assert_eq!(
            options, expected,
            "printed target conditions permit both orientations"
        );
    }

    fn selection_b_pick(chosen: Option<crate::Iid>) -> Answer {
        Answer::Iids(chosen.into_iter().collect())
    }

    #[test]
    fn selection_b_paid_main_keeps_active_gao_and_payment_limits() {
        let gao = &crate::cards::card_bt4_021::CARD;
        let plain = &crate::cards::card_st1_03::CARD;
        assert_eq!(
            (gao.name, gao.dp, gao.card_type),
            ("ガオモン", CardNumber::new(2000), CardType::Digimon)
        );
        let registry = Registry::new(vec![&CARD, gao, plain]);
        for chosen in [Some(2), Some(3), None] {
            let mut game = selection_b_game();
            game.players[0].battle = vec![
                selection_b_instance(1, &[CARD.number], false),
                selection_b_instance(2, &[gao.number], false),
                selection_b_instance(3, &[gao.number], true),
                selection_b_instance(4, &[plain.number], true),
            ];
            game.players[1].hand = vec![plain.number.into(); 8];
            let mut engine = Engine::new(game, &registry);
            let mut saw = false;
            let records = selection_b_drive(
                &mut engine,
                &registry,
                Action::ActivateMain { iid: 1 },
                |d, _| {
                    if d.prompt.label.as_ref() == Some(MAIN_GATE.text()) {
                        Answer::Bool(chosen.is_some())
                    } else if d.prompt.label.as_ref() == Some(UNSUSPEND_PICK.text()) {
                        saw = true;
                        selection_b_options(d, &[2, 3]);
                        selection_b_pick(chosen)
                    } else {
                        selection_b_default(d)
                    }
                },
            );
            assert_eq!(saw, chosen.is_some());
            assert!(
                engine.game().players[0]
                    .battle
                    .iter()
                    .any(|i| i.iid == 1 && i.suspended == chosen.is_some())
            );
            assert!(
                engine.game().players[0]
                    .battle
                    .iter()
                    .any(|i| i.iid == 3 && i.suspended == (chosen != Some(3)))
            );
            assert!(
                engine.game().players[0]
                    .battle
                    .iter()
                    .any(|i| i.iid == 4 && i.suspended)
            );
            assert!(records.iter().all(|step| {
                !step
                    .events
                    .iter()
                    .any(|event| matches!(event, ClientEvent::ProcessingConditionUnmet { .. }))
            }));
            if chosen == Some(2) {
                assert!(records.iter().any(|step| {
                    step.events
                        .iter()
                        .any(|event| matches!(event, ClientEvent::PaidForNothing { .. }))
                }));
            }
        }
        for (rested, hand) in [(true, 8), (false, 7)] {
            let mut game = selection_b_game();
            game.players[0].battle = vec![selection_b_instance(1, &[CARD.number], rested)];
            game.players[1].hand = vec![plain.number.into(); hand];
            assert!(
                !crate::legal_actions(&game, &registry)
                    .unwrap()
                    .contains(&Action::ActivateMain { iid: 1 })
            );
        }
    }
}
