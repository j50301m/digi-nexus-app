//! BT25-006 Dorimon（ドリモン） — Digi-Egg / Purple / Lv.2 / In-Training /
//!   [Lesser]/[X Antibody]/[Titan]/[TS].
//! Effect: (none)
//! Inherited: [Opponent's Turn] [Once Per Turn] When one of your opponent's Digimon attacks, by
//!            trashing 1 card in your hand, 1 of your [Titan] trait Digimon unsuspends.
//! Security: (none)
//! JA: 【相手のターン】[ターン1回]相手のデジモンがアタックしたとき、自分の手札1枚を破棄することで、
//!     特徴「タイタン族」を持つ自分のデジモン1体をアクティブにする。
//! Q&A: none.
//!
//! References: §1-3-3, §15-14-1, §15-7-2, §15-7-5.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt25_006::COST_GATE;
use crate::decision::prompt::catalog::bt25_006::COST_PICK;
use crate::decision::prompt::catalog::bt25_006::UNSUSPEND_PICK;

/// §1-3-3: an already-active [Titan] remains a legal target.
fn own_titans(ctx: &Ctx) -> Vec<Iid> {
    ctx.all_digimons(
        Filter::your_digimon().with_trait(&crate::card_query::catalog::bt25_006::TRAIT_EXACT_1),
    )
}

/// Inherited `[Opponent's Turn][OPT]`: an opponent Digimon attacks → by trashing 1 hand card,
/// unsuspend 1 of your [Titan] trait Digimon.
const INHERITED_ON_OPPONENT_ATTACK_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        if ctx.game.turn() == ctx.controller {
            return false; // [Opponent's Turn]
        }
        let Event::Attacking { .. } = ctx.event.clone() else {
            return false;
        };

        let hand_len = ctx.game.own_hand().len();

        if hand_len == 0 {
            return false;
        }
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&COST_GATE),
        payment: CostPlan::One(CostPart::TrashHand {
            accept: |_, _| true,
            count: CostCardCount::Exact(1),
            auto_single: false,
            prompt: &COST_PICK,
        }),
        benefit: &EffectStage::Process(|ctx, _| {
            // §15-7-2 / §15-8-3-7: the pool is read, and chosen from, on the post-cost board.
            let titans = own_titans(ctx);
            if titans.is_empty() {
                return Ok(Outcome::Nothing);
            }
            let Some(target) = ctx
                .pick_from_iids_prompt(titans, 1, 1, &UNSUSPEND_PICK)?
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
    number: "BT25-006",
    name: "ドリモン",
    card_type: CardType::DigiEgg,
    colors: &[Color::Purple],
    form: Form::InTraining,
    level: CardNumber::new(2),
    traits: &[
        crate::TypeTrait::LESSER,
        crate::TypeTrait::X_ANTIBODY,
        crate::TypeTrait::TITAN,
        crate::TypeTrait::TS,
    ],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[Opponent's Turn] [Once Per Turn]",
            "【相手のターン】[ターン1回]",
            "【對方回合】［每回合1次］",
            "【对方的回合】[每回合1次]",
        )),
        text: PromptText::new(
            "[Opponent's Turn] [Once Per Turn] When one of your opponent's Digimon attacks, by trashing 1 card in your hand, 1 of your [Titan] trait Digimon unsuspends.",
            "【相手のターン】[ターン1回]相手のデジモンがアタックしたとき、自分の手札1枚を破棄することで、特徴「タイタン族」を持つ自分のデジモン1体をアクティブにする。",
            "【對方回合】［每回合1次］對方的數碼寶貝攻擊時，廢除我方手牌1張，並將我方1隻擁有「泰坦族」特徵的數碼寶貝置為活動狀態。",
            "【对方的回合】[每回合1次]当对方的数码宝贝进行攻击时，可丢弃我方的1张手牌，并将我方1只拥有“泰坦族”特征的数码宝贝转换为活跃状态。",
        ),
    }],
    effects: &[Effect::staged(
        When::WhenOpponentAttacks,
        StagedEffectBox {
            turn: TurnScope::OpponentTurn,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 1,
            condition: None,
            stages: &INHERITED_ON_OPPONENT_ATTACK_STAGES,
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // Your [Titan] Digimon (starts suspended in the fixtures).
    static TITAN: CardDef = CardDef {
        number: "T-TITAN",
        name: "Titanmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        traits: &[crate::TypeTrait::TITAN],
        ..CardDef::EMPTY
    };
    // The opponent's attacker.
    static ATTACKER: CardDef = CardDef {
        number: "T-ATK",
        name: "Attackermon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // Player 1 is the turn player and attacks; player 0 carries Dorimon.
    fn base(hand: &[&str]) -> Game {
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = -5; // p0-view axis: p1 is acting on its own memory
        g.next_iid = 30;
        g.players[0]
            .battle
            .push(inst(1, &["BT25-006", "T-HOST"], false)); // carrier
        g.players[0].battle.push(inst(2, &["T-TITAN"], true)); // a suspended [Titan]
        g.players[0].hand = hand.iter().map(|c| c.to_string()).map(Into::into).collect();
        g.players[0].security = vec![SecCard::down("T-FILL".into())];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        g.players[1].battle.push(inst(10, &["T-ATK"], false));
        g.players[1].deck = vec!["T-FILL".into(); 3];
        g
    }

    fn drive(e: &mut Engine, mut r: StepResult, yes: bool) -> StepResult {
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            if !yes && matches!(e.decision().unwrap().kind, DecisionKind::Optional { .. }) {
                r = e.answer_choice(Answer::Bool(false));
                continue;
            }
            r = match e.decision().map(|d| d.kind.selection_kind().clone()) {
                Some(DecisionKind::YesNo | DecisionKind::Confirm) => {
                    e.answer_choice(Answer::Bool(yes))
                }
                Some(DecisionKind::ChooseCards { .. }) => e.answer_choice(Answer::Indices(vec![0])),
                Some(DecisionKind::ChooseDigimon { options, .. }) => {
                    e.answer_choice(Answer::Iids(options.into_iter().take(1).collect()))
                }
                Some(DecisionKind::ChoosePendingEffect { options }) => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        r
    }

    fn titan_suspended(e: &Engine) -> bool {
        e.committed().players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .is_none_or(|i| i.suspended)
    }

    // Opponent attack → pay (trash 1 hand card) → the suspended [Titan] unsuspends.
    #[test]
    fn unsuspends_titan_by_trashing_hand_card() {
        let reg = Registry::new(vec![&CARD, &HOST, &TITAN, &ATTACKER, &FILL]);
        let mut e = Engine::new(base(&["T-FILL"]), &reg);
        let r = e.act(Action::Attack {
            attacker: 10,
            target: crate::AttackTargetData::Player,
        });
        assert_eq!(drive(&mut e, r, true), StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            c.players[0].hand.len(),
            0,
            "1 hand card trashed as the cost"
        );
        // The trash holds the paid hand card (plus the security card the attack then took).
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-FILL"),
            "the trashed hand card is in the trash"
        );
        assert!(!titan_suspended(&e), "the [Titan] Digimon unsuspended");
    }

    // Declining: hand intact, the [Titan] stays suspended (and the OPT is not burned).
    #[test]
    fn declining_changes_nothing() {
        let reg = Registry::new(vec![&CARD, &HOST, &TITAN, &ATTACKER, &FILL]);
        let mut e = Engine::new(base(&["T-FILL"]), &reg);
        let r = e.act(Action::Attack {
            attacker: 10,
            target: crate::AttackTargetData::Player,
        });
        assert_eq!(drive(&mut e, r, false), StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.players[0].hand.len(), 1, "hand intact");
        assert!(titan_suspended(&e), "the [Titan] stayed suspended");
    }

    // §15-7-5 / §1-3-3: a paid cost still selects the already-active Titan.
    #[test]
    fn the_cost_gate_is_offered_with_no_suspended_titan() -> Result<(), Box<dyn std::error::Error>>
    {
        let reg = Registry::new(vec![&CARD, &HOST, &TITAN, &ATTACKER, &FILL]);
        let mut g = base(&["T-FILL"]);
        if let Some(i) = g.players[0].battle.iter_mut().find(|i| i.iid == 2) {
            i.suspended = false;
        }
        let mut e = Engine::new(g, &reg);
        let mut r = state_input(
            &mut e,
            &reg,
            Ok(Action::Attack {
                attacker: 10,
                target: crate::AttackTargetData::Player,
            }),
        );
        let mut saw_gate = false;
        let mut saw_active_recipient = false;
        for _ in 0..25 {
            if r != StepResult::AwaitDecision {
                break;
            }
            let d = e.decision().ok_or("cost or active recipient decision")?;
            if matches!(d.kind, DecisionKind::Optional { .. })
                && d.prompt
                    .processing_label
                    .as_ref()
                    .or(d.prompt.label.as_ref())
                    == Some(&*COST_GATE)
                && d.prompt.intent == PickIntent::MayActivate
            {
                saw_gate = true;
            }
            let answer = match d.kind.selection_kind() {
                DecisionKind::YesNo | DecisionKind::Confirm => Answer::Bool(true),
                DecisionKind::ChooseCards {
                    options, min, max, ..
                } => {
                    assert_eq!(options, &vec![FILL.number.to_string()]);
                    assert_eq!((*min, *max), (1, 1));
                    Answer::Indices(vec![0])
                }
                DecisionKind::ChooseDigimon {
                    options, min, max, ..
                } => {
                    assert_eq!(d.prompt.label.as_ref(), Some(&*UNSUSPEND_PICK));
                    assert_eq!(options, &vec![2]);
                    assert_eq!((*min, *max), (1, 1));
                    saw_active_recipient = true;
                    Answer::Iids(vec![2])
                }
                _ => return Err("unexpected cost or active recipient question".into()),
            };
            r = state_selection_answer(&mut e, &reg, answer)?;
        }
        assert_eq!(r, StepResult::Idle);
        assert!(saw_gate, "the gate was offered with no suspended [Titan]");
        assert!(
            saw_active_recipient,
            "the active Titan remained a legal benefit recipient"
        );
        let c = e.committed();
        assert!(
            c.players[0].hand.is_empty(),
            "the cost was really paid — the hand card was trashed"
        );
        assert!(!titan_suspended(&e));
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was performed, so nothing reports an unmet processing condition"
        );
        Ok(())
    }

    // §15-7-2: an empty hand makes the cost unpayable — the gate is never offered.
    #[test]
    fn empty_hand_means_no_offer() {
        let reg = Registry::new(vec![&CARD, &HOST, &TITAN, &ATTACKER, &FILL]);
        let mut e = Engine::new(base(&[]), &reg);
        let r = e.act(Action::Attack {
            attacker: 10,
            target: crate::AttackTargetData::Player,
        });
        assert_eq!(drive(&mut e, r, true), StepResult::Idle);
        assert!(
            titan_suspended(&e),
            "no offer, the [Titan] stayed suspended"
        );
    }
    use crate::state_selection_test_support::{input as state_input, instance as state_instance};

    fn state_selection_answer<'r>(
        engine: &mut Engine<'r>,
        registry: &'r Registry,
        raw: Answer,
    ) -> Result<StepResult, Box<dyn std::error::Error>> {
        let d = engine.decision().ok_or("expected a real pause")?;
        assert!(d.is_explained());
        let answer = match raw {
            Answer::Optional(_) => raw,
            Answer::Bool(false) if matches!(d.kind, DecisionKind::Optional { .. }) => {
                Answer::Optional(None)
            }
            other => d.kind.selected_answer(other),
        };
        Ok(crate::state_selection_test_support::input(
            engine,
            registry,
            Err(answer),
        ))
    }

    #[test]
    fn state_selection_paid_hand_trash_can_choose_active_titan_and_keeps_refusal_controls()
    -> Result<(), Box<dyn std::error::Error>> {
        let registry = Registry::new(crate::cards::all_cards());
        for (rested, pay, has_hand) in [
            (false, true, true),
            (true, true, true),
            (true, false, true),
            (true, true, false),
        ] {
            // Trusted snapshot: Witchmon carries Dorimon and has Titan; old opposing Togemon may attack.
            let mut game = Game::new();
            game.phase = Phase::Main;
            game.turn_count = 3;
            game.memory = 10;
            game.next_iid = 30;
            game.players[0].deck = vec!["ST1-03".into(); 4];
            game.players[1].deck = vec!["ST1-03".into(); 4];

            game.turn = 1;
            game.memory = -5;
            game.players[0].battle = vec![
                state_instance(1, &[CARD.number, "BT25-080"], false),
                state_instance(2, &["BT25-080"], rested),
                state_instance(3, &["BT25-080"], true),
            ];
            if has_hand {
                game.players[0].hand = vec!["ST4-04".into()];
            }
            game.players[0].security = vec!["ST1-03".into(); 2];
            game.players[1].battle = vec![state_instance(10, &["ST4-06"], false)];
            let mut engine = Engine::new(game, &registry);
            let mut step = state_input(
                &mut engine,
                &registry,
                Ok(Action::Attack {
                    attacker: 10,
                    target: crate::AttackTargetData::Player,
                }),
            );
            let mut saw_cost = false;
            let mut saw_benefit = false;
            for _ in 0..20 {
                if step != StepResult::AwaitDecision {
                    break;
                }
                let d = engine.decision().ok_or("hand trash decision")?;
                let answer = match d.kind.selection_kind() {
                    DecisionKind::ChooseCards {
                        options, min, max, ..
                    } => {
                        saw_cost = true;
                        assert_eq!(options, &vec!["ST4-04".to_string()]);
                        assert_eq!((*min, *max), (1, 1));
                        if pay {
                            Answer::Indices(vec![0])
                        } else {
                            Answer::Optional(None)
                        }
                    }
                    DecisionKind::ChooseDigimon {
                        options, min, max, ..
                    } => {
                        saw_benefit = true;
                        assert_eq!(options, &vec![1, 2, 3]);
                        assert_eq!((*min, *max), (1, 1));
                        Answer::Iids(vec![2])
                    }
                    _ => return Err("unexpected Titan question".into()),
                };
                step = state_selection_answer(&mut engine, &registry, answer)?;
            }
            assert_eq!(step, StepResult::Idle);
            assert_eq!(saw_cost, has_hand);
            assert_eq!(saw_benefit, has_hand && pay);
            assert_eq!(
                engine.committed().players[0].hand.len(),
                usize::from(has_hand && !pay)
            );
            assert_eq!(
                engine.committed().players[0]
                    .trash
                    .iter()
                    .filter(|card| card.number() == &"ST4-04".to_string())
                    .count(),
                usize::from(has_hand && pay)
            );
            assert_eq!(
                engine.committed().players[0]
                    .battle
                    .iter()
                    .find(|i| i.iid == 2)
                    .map(|i| i.suspended),
                Some(rested && !(has_hand && pay))
            );
            assert_eq!(
                engine.committed().players[0]
                    .battle
                    .iter()
                    .find(|i| i.iid == 3)
                    .map(|i| i.suspended),
                Some(true)
            );
            assert_eq!(
                engine
                    .committed()
                    .used_counts()
                    .iter()
                    .filter(|((_, card, _), _)| card == CARD.number)
                    .map(|(_, count)| *count)
                    .sum::<u8>(),
                u8::from(has_hand && pay)
            );
        }
        Ok(())
    }
}
