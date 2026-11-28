//! EX2-057 Kenta Kitagawa（北川健太） — Tamer / Blue / play 2.
//! [Effect]
//!   [Your Turn] When you would play a [MarineAngemon] from your hand, reduce its play cost by 1.
//!   [Your Turn] When you play a blue Digimon, you may suspend this Tamer to trash the bottom
//!     digivolution card of 1 of your opponent's Digimon. Then, if the Digimon played is
//!     [MarineAngemon], trash the bottom digivolution card of all of your opponent's Digimon.
//! [Inherited] (none)
//! [Security] [Security] Play this card without paying its memory cost.

use crate::card_query::catalog::ex2_057 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex2_057::SUSPEND_GATE;
use crate::decision::prompt::catalog::ex2_057::TARGET_PICK;

/// "a [MarineAngemon]" — the card NAMED [MarineAngemon] (§2-3-1-2, alias-aware).
fn is_marineangemon(d: LiveCard<'_>) -> bool {
    query::PRINTED_1.matches(&d)
}

fn would_play_marineangemon_discount(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller
        || !own_play_matches(ctx, Some(PlayedFrom::Hand), is_marineangemon)
    {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::replace(Replace::ReducePlayCost(1)))
}

fn when_you_play_blue_trigger(ctx: &Ctx) -> bool {
    ctx.event.digimon_plays().any(|play| {
        if ctx.game.turn() != ctx.controller {
            return false; // [Your Turn]
        }
        let &CardPlayFacts {
            ref iid, player, ..
        } = play.receipt();
        if player != ctx.controller
            || !ctx
                .game
                .effective_colors(ctx.registry, iid)
                .contains(&Color::Blue)
        {
            return false;
        }
        true
    })
}

const WHEN_YOU_PLAY_BLUE_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        // §15-7 cost = suspend THIS Tamer: unavailable if already suspended. §15-7-5: whether the
        // opponent has a Digimon to strip is read after the cost is paid.
        if is_suspended(ctx.game, me) {
            return false;
        }

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&SUSPEND_GATE),
        payment: CostPlan::One(CostPart::SuspendSelf),
        benefit: &EffectStage::Process(|ctx, _| {
            let subjects: Vec<Iid> = ctx
                .event
                .digimon_plays()
                .filter(|play| {
                    play.player == ctx.controller
                        && play
                            .facts
                            .as_ref()
                            .is_some_and(|facts| facts.colors.contains(&Color::Blue))
                })
                .map(|play| play.iid.clone())
                .collect();

            let Some(target) =
                ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &TARGET_PICK)?
            else {
                return Ok(Outcome::Nothing);
            };
            Ok(Outcome::then_sequence(
                vec![Op::TrashBottomDigivolution {
                    iid: target,
                    count: Declared::Fixed(1),
                }],
                move |ctx, _| {
                    if !subjects
                        .iter()
                        .any(|iid| ctx.matches_name(iid, &query::PRINTED_1))
                    {
                        return Ok(Outcome::Nothing);
                    }
                    Ok(ops_or_nothing(
                        Simultaneous::TrashDigivolution(DigivolutionTrash::Bottom {
                            targets: ctx.all_digimons(Filter::opponent_digimon()),
                            count: Declared::Fixed(1),
                        })
                        .into_ops(),
                    ))
                },
            ))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "EX2-057",
    name: "北川健太",
    card_type: CardType::Tamer,
    colors: &[Color::Blue],
    play_cost: CardNumber::new(2),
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
                "[Your Turn]",
                "【自分のターン】",
                "【我方回合】",
                "【我方的回合】",
            )),
            text: PromptText::new(
                "[Your Turn] When you would play a [MarineAngemon] from your hand, reduce its play cost by 1.",
                "【自分のターン】手札の「マリンエンジェモン」を登場させるとき、支払う登場コスト-1。",
                "【我方回合】使手牌中的「海天使獸」登場時，耗費登場消耗值-1。",
                "【我方的回合】当从手牌中登场“海天使兽”时，需支付的登场费用-1。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn]",
                "【自分のターン】",
                "【我方回合】",
                "【我方的回合】",
            )),
            text: PromptText::new(
                "[Your Turn] When you play a blue Digimon, you may suspend this Tamer to trash the bottom digivolution card of 1 of your opponent's Digimon. Then, if the Digimon played is [MarineAngemon], trash the bottom digivolution card of all of your opponent's Digimon.",
                "【自分のターン】青の自分のデジモンが登場したとき、このテイマーをレストさせることで、相手のデジモン1体の進化元を、下から1枚破棄する。その後、登場させたデジモンが「マリンエンジェモン」のとき、相手のデジモン全ての進化元を、下から1枚破棄する。",
                "【我方回合】當我方藍色數碼寶貝登場時，使此馴獸師休息，並從最下面廢除對方1隻數碼寶貝的進化元卡1張。之後，若登場的數碼寶貝是「海天使獸」時，從最下面廢除對方全體數碼寶貝的進化元卡1張。",
                "【我方的回合】当我方的蓝色数码宝贝登场时，可将此驯兽师转换为休息状态，并丢弃对方1只数码宝贝最下方的1张进化源。此后，当登场的数码宝贝是“海天使兽”时，丢弃对方所有数码宝贝最下方的1张进化源。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WouldBePlayed,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| would_play_marineangemon_discount(ctx),
            },
        ),
        Effect::staged(
            When::WhenPlayed,
            StagedEffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: Some(EffectCondition::AtTrigger(when_you_play_blue_trigger)),
                stages: &WHEN_YOU_PLAY_BLUE_STAGES,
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

    static MARINE: CardDef = CardDef {
        number: "T-MARINE",
        name: "マリンエンジェモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static BLUE: CardDef = CardDef {
        number: "T-BLU",
        name: "Bluemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static UNDER: CardDef = CardDef {
        number: "T-UND",
        name: "Undermon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn reg() -> Registry {
        Registry::new(vec![&CARD, &MARINE, &BLUE, &UNDER, &FOE])
    }

    fn game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 50;
        g
    }

    // box1: playing a [MarineAngemon] from hand while Kenta is on board reduces its cost by 1.
    #[test]
    fn marineangemon_cost_reduced_by_one() {
        let reg = reg();
        let mut g = game();
        g.players[0].battle.push(inst(1, &["EX2-057"])); // Kenta
        g.players[0].hand = vec!["T-MARINE".into()]; // cost 5
        let before = g.memory;
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        // box2 also fires (MarineAngemon is blue) — decline the suspend.
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(false));
        }
        // Cost 5 − 1 = 4 paid.
        assert_eq!(
            before - e.committed().memory,
            4,
            "MarineAngemon cost reduced by 1"
        );
    }

    // box2: playing a plain blue Digimon → suspend Kenta to trash 1 opponent's bottom digivolution.
    #[test]
    fn play_blue_suspends_to_trash_one_bottom() {
        let reg = reg();
        let mut g = game();
        g.players[0].battle.push(inst(1, &["EX2-057"])); // Kenta (unsuspended)
        g.players[0].hand = vec!["T-BLU".into()];
        // opponent Digimon with a bottom digivolution card.
        g.players[1].battle.push(inst(10, &["T-UND", "T-FOE"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        while r == StepResult::AwaitDecision {
            r = match e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone()
            {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(is_suspended(c, 1), "Kenta suspended as the cost");
        let foe = c.players[1].battle.iter().find(|i| i.iid == 10).unwrap();
        assert_eq!(
            foe.stack(),
            vec!["T-FOE".to_string()],
            "bottom digivolution card trashed"
        );
    }

    // box2 "Then": playing a [MarineAngemon] trashes the bottom digivolution of ALL opponents (the
    // chosen target loses two — once as the single pick, once in the "all" sweep).
    #[test]
    fn marineangemon_trashes_all_bottom_digivolution() {
        for first_under in [0, 2] {
            let reg = reg();
            let mut g = game();
            g.players[0].battle.push(inst(1, &["EX2-057"]));
            g.players[0].hand = vec!["T-MARINE".into()];
            // Two opponents: the picked one has 2 under-cards (loses both), the other has 1.
            let mut first_stack = vec!["T-UND"; first_under];
            first_stack.push("T-FOE");
            g.players[1].battle.push(inst(10, &first_stack));
            g.players[1].battle.push(inst(11, &["T-UND", "T-FOE"]));
            let mut e = Engine::new(g, &reg);
            let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
            while r == StepResult::AwaitDecision {
                r = match e
                    .decision()
                    .expect("decision")
                    .kind
                    .selection_kind()
                    .clone()
                {
                    DecisionKind::YesNo | DecisionKind::Confirm => {
                        e.answer_choice(Answer::Bool(true))
                    }
                    DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                    DecisionKind::ChoosePendingEffect { options } => {
                        e.answer_choice(Answer::Number(options.len() as i32))
                    }
                    _ => e.answer_choice(Answer::Bool(true)),
                };
            }
            let c = e.committed();
            let a = c.players[1].battle.iter().find(|i| i.iid == 10).unwrap();
            let b = c.players[1].battle.iter().find(|i| i.iid == 11).unwrap();
            assert_eq!(
                a.stack(),
                vec!["T-FOE".to_string()],
                "picked target lost both under-cards"
            );
            assert_eq!(
                b.stack(),
                vec!["T-FOE".to_string()],
                "the other opponent lost its one under-card"
            );
        }
    }

    // §15-7-5 (裁決 99): the Digimon to strip is the BENEFIT, so an empty opponent board does not
    // close the gate — the suspend is still offered and still paid.
    #[test]
    fn the_gate_is_offered_with_no_opponent_digimon() {
        let reg = reg();
        let mut g = game();
        g.players[0].battle.push(inst(1, &["EX2-057"])); // Kenta, unsuspended
        g.players[0].hand = vec!["T-BLU".into()];
        // p1's battle area is deliberately empty — nothing to strip.
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let d = e.decision().expect("d").clone();
            if crate::card_test_choices::has_offered_selection(&e)
                && d.prompt.processing_label.as_ref().or(d
                    .prompt
                    .processing_label
                    .as_ref()
                    .or(d.prompt.label.as_ref()))
                    == Some(&SUSPEND_GATE)
                && d.prompt.intent == PickIntent::MayActivate
            {
                saw_gate = true;
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    if d.prompt
                        .processing_label
                        .as_ref()
                        .or(d.prompt.label.as_ref())
                        == Some(&SUSPEND_GATE)
                        && d.prompt.intent == PickIntent::MayActivate
                    {
                        saw_gate = true;
                    }
                    e.answer_choice(Answer::Bool(true))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(saw_gate, "the suspend cost was offered as a labeled gate");
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.suspended),
            "Kenta suspended — the cost really was paid"
        );
    }

    #[test]
    fn security_plays_kenta_free() {
        let reg = reg();
        let mut g = game();
        g.turn = 1;
        g.memory = 0;
        g.players[1].battle.push(inst(1, &["T-FOE"]));
        g.players[0].security = vec!["EX2-057".into()];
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
                .any(|i| i.stack_top().map(String::as_str) == Some("EX2-057")),
            "Kenta played from security for free"
        );
    }
}
