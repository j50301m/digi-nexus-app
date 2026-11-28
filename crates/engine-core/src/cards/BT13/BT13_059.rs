//! BT13-059 Examon（エグザモン） — Green/Blue Digimon / Lv.7 / DP 14000 / play 14 / digivolve Green/Blue Lv.6 cost 4.
//! Traits: Holy Warrior · Royal Knight · Form Mega · Attribute Data.
//! [Special Digivolution Condition] [DNA Digivolution] 0 from green Lv.6 + blue Lv.6 — digivolve
//!   unsuspended with the 2 specified Digimon stacked on top of each other.
//! [Effect] [On Play][When Digivolving] Suspend 1 of your opponent's Digimon. That Digimon doesn't
//!   unsuspend during your opponent's next unsuspend phase. [All Turns][Once Per Turn] When an
//!   opponent's Digimon becomes suspended, you may activate 1 of the effects below.
//!   ・ Suspend 1 of your opponent's Digimon.  ・ Unsuspend 1 of your Digimon.
//! [Inherited] (none)
//! [Security] (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt13_059::MODE_SUSPEND_OPP;
use crate::decision::prompt::catalog::bt13_059::MODE_UNSUSPEND_YOURS;
use crate::decision::prompt::catalog::bt13_059::REACT_GATE;
use crate::decision::prompt::catalog::bt13_059::REACT_MODE;
use crate::decision::prompt::catalog::bt13_059::SUSPEND_PICK;

/// `[On Play][When Digivolving]`: suspend 1 opp Digimon + it doesn't unsuspend next phase.
fn suspend_and_lock(ctx: &Ctx) -> RunResult {
    let Some(target) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &SUSPEND_PICK)?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![
        Op::Suspend {
            iid: target.clone(),
        },
        Op::SkipNextUnsuspend { iid: target },
    ]))
}

/// `[All Turns][Once Per Turn]`: when an opponent's Digimon becomes suspended, you may suspend an
/// opponent Digimon OR unsuspend one of yours.
fn on_opponent_suspended(ctx: &ActivationCtx) -> RunResult {
    let Event::Suspended { members } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    if !members
        .iter()
        .any(|m| m.owner != ctx.controller && m.facts.is_digimon)
    {
        return Ok(Outcome::Nothing);
    }
    let suspend = ctx.all_digimons(Filter::opponent_digimon());
    let unsuspend = ctx.all_digimons(Filter::your_digimon());
    let targets: Vec<_> = suspend.iter().chain(&unsuspend).cloned().collect();
    if targets.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&REACT_GATE, |ctx| {
        let Some(iid) = ctx.pick_field_groups_prompt(
            &[
                (&MODE_SUSPEND_OPP, &suspend),
                (&MODE_UNSUSPEND_YOURS, &unsuspend),
            ],
            &REACT_MODE,
        )?
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![if suspend.contains(&iid) {
            Op::Suspend { iid }
        } else {
            Op::Unsuspend { iid }
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "BT13-059",
    name: "エグザモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green, Color::Blue],
    attribute: Attribute::Data,
    form: Form::Mega,
    level: CardNumber::new(7),
    dp: CardNumber::new(14000),
    play_cost: CardNumber::new(14),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(6),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(6),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
    ],
    dna: &[DnaReq {
        left: DnaSourceSpec {
            color: Some(Color::Green),
            level: Some(6),
        },
        right: DnaSourceSpec {
            color: Some(Color::Blue),
            level: Some(6),
        },
        cost: 0,
    }],
    traits: &[
        crate::TypeTrait::HOLY_WARRIOR,
        crate::TypeTrait::ROYAL_KNIGHT,
    ],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play][When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play][When Digivolving] Suspend 1 of your opponent's Digimon. That Digimon doesn't unsuspend during your opponent's next unsuspend phase.",
                "【登場時】【進化時】相手のデジモン1体をレストさせる。次の相手のアクティブフェイズでは、そのデジモンはアクティブにならない。",
                "【登場時】【進化時】使對方1隻數碼寶貝休息。在對方下一個活動階段，該數碼寶貝無法為活動狀態。",
                "【登场时】【进化时】将对方的1只数码宝贝转换为休息状态。在下个对方的激活阶段中，该数码宝贝无法转换为活跃状态。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns][Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns][Once Per Turn] When an opponent's Digimon becomes suspended, you may activate 1 of the effects below. ・ Suspend 1 of your opponent's Digimon. ・ Unsuspend 1 of your Digimon.",
                "【お互いのターン】[ターンに1回]相手のデジモンがレストしたとき、以下の効果から1つを選んで発揮できる。・相手のデジモン1体をレストさせる。・自分のデジモン1体をアクティブにする。",
                "【雙方回合】［每回合1次］對方的數碼寶貝休息時，可以選擇並發揮以下其中1項效果。・使對方1隻數碼寶貝休息。・將我方1隻數碼寶貝置為活動狀態。",
                "【双方的回合】[每回合1次]当对方的数码宝贝转换为休息状态时，可以选择以下的1个效果发动。\n・将对方的1只数码宝贝转换为休息状态。\n・将我方的1只数码宝贝转换为活跃状态。",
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
                run: |ctx| suspend_and_lock(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| suspend_and_lock(ctx),
            },
        ),
        Effect::new(
            When::WhenSuspended,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| on_opponent_suspended(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static GREEN6: CardDef = CardDef {
        number: "T-G6",
        name: "Green6mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    static BLUE6: CardDef = CardDef {
        number: "T-B6",
        name: "Blue6mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    static OPP_D: CardDef = CardDef {
        number: "T-OPPD",
        name: "OppDmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // A [Main] that suspends an opponent (p1) Digimon — drives the broadcast reactor.
    static OPP_SUSPENDER: CardDef = CardDef {
        number: "T-OSUS",
        name: "OppSusmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(0),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    let t = ctx.pick_digimon(crate::FilterData::opponent_digimon(), false)?;
                    Ok(match t {
                        Some(iid) => crate::OutcomeData::Sequence(vec![crate::OpData::Suspend {
                            iid: ctx.game.test_reference(iid),
                        }]),
                        None => crate::OutcomeData::Nothing,
                    })
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    // DNA digivolve (green Lv.6 + blue Lv.6) → [On Play/When Digivolving] suspends + locks an opp Digimon.
    #[test]
    fn dna_digivolve_suspends_and_locks_opponent() {
        let reg = Registry::new(vec![&CARD, &GREEN6, &BLUE6, &OPP_D]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-G6"], false)); // green Lv.6 source
        g.players[0].battle.push(inst(2, &["T-B6"], false)); // blue Lv.6 source
        g.players[0].hand = vec!["BT13-059".into()];
        g.players[0].deck = vec!["T-G6".into(); 3];
        g.players[1].battle.push(inst(9, &["T-OPPD"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::DnaDigivolve {
            player: 0,
            hand_idx: 0,
            sources: [1, 2],
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&9) => {
                    e.answer_choice(Answer::Iids(vec![9]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(crate::card_test_choices::first_complete_selection(
                    &e.decision().unwrap().kind,
                )),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let opp = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 9)
            .expect("opp present");
        assert!(opp.suspended, "opp Digimon suspended");
        assert!(
            opp.buffs()
                .iter()
                .any(|b| matches!(b.kind, BuffKind::SkipUnsuspend)),
            "and locked from unsuspending"
        );
    }

    // Reactor: when an opp Digimon becomes suspended, mode 0 → suspend another opp Digimon.
    #[test]
    fn reactor_mode_suspend_opponent() {
        let reg = Registry::new(vec![&CARD, &GREEN6, &OPP_D, &OPP_SUSPENDER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 10;
        g.next_iid = 50;
        // Examon carrying the reactor must be the TOP of its stack (its [All Turns] reactor is an
        // `ActiveAt::Top` printed box) — its under-card sits beneath it.
        g.players[0]
            .battle
            .push(inst(1, &["T-G6", "BT13-059"], false));
        g.players[0].battle.push(inst(2, &["T-OSUS"], false)); // p0 suspends an opp Digimon
        g.players[1].battle.push(inst(9, &["T-OPPD"], false)); // suspended by OSUS
        g.players[1].battle.push(inst(10, &["T-OPPD"], false)); // the reactor target
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        // The suspender pick (opp Digimon, options [9, 10]) comes first → pick 9; the reactor pick
        // (same options, since suspending an already-suspended target is a legal no-op) comes second
        // → pick the SECOND opponent (10). A simple "first ChooseDigimon = 9, then 10" sequencer (the
        // option sets alone can't tell the two picks apart).
        let mut suspended_first = false;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let d = e.decision().expect("d");
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChooseGrouped { locations, .. } => {
                    let index = locations
                        .iter()
                        .position(|location| {
                            location.as_ref().is_some_and(|location| location.iid == 10)
                        })
                        .expect("intended reactor target");
                    e.answer_choice(Answer::Indices(vec![index]))
                }
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)), // suspend opponent
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(
                    crate::card_test_choices::first_complete_selection(&e.decision().unwrap().kind),
                ),
                DecisionKind::ChooseDigimon { options, .. } => {
                    if !suspended_first && options.contains(&9) {
                        suspended_first = true;
                        e.answer_choice(Answer::Iids(vec![9])) // the suspender picks 9
                    } else if options.contains(&10) {
                        e.answer_choice(Answer::Iids(vec![10])) // reactor suspends 10
                    } else if !options.is_empty() {
                        e.answer_choice(Answer::Iids(options.into_iter().take(1).collect()))
                    } else {
                        e.answer_choice(crate::card_test_choices::first_complete_selection(
                            &e.decision().unwrap().kind,
                        ))
                    }
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(crate::card_test_choices::first_complete_selection(
                    &e.decision().unwrap().kind,
                )),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .unwrap()
                .suspended,
            "reactor suspended 2nd opp"
        );
    }

    // Reactor mode 1 → unsuspend one of your Digimon.
    #[test]
    fn reactor_mode_unsuspend_yours() {
        let reg = Registry::new(vec![&CARD, &GREEN6, &OPP_D, &OPP_SUSPENDER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 10;
        g.next_iid = 50;
        // Examon carrying the reactor must be the TOP of its stack (its [All Turns] reactor is an
        // `ActiveAt::Top` printed box) — its under-card sits beneath it.
        g.players[0]
            .battle
            .push(inst(1, &["T-G6", "BT13-059"], false));
        g.players[0].battle.push(inst(2, &["T-OSUS"], false));
        g.players[0].battle.push(inst(3, &["T-G6"], true)); // a suspended ally to unsuspend
        g.players[1].battle.push(inst(9, &["T-OPPD"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let d = e.decision().expect("d");
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChooseGrouped { locations, .. } => {
                    let index = locations
                        .iter()
                        .position(|location| {
                            location.as_ref().is_some_and(|location| location.iid == 3)
                        })
                        .expect("intended reactor target");
                    e.answer_choice(Answer::Indices(vec![index]))
                }
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(1)), // unsuspend yours
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(
                    crate::card_test_choices::first_complete_selection(&e.decision().unwrap().kind),
                ),
                DecisionKind::ChooseDigimon { options, .. } => {
                    if options.contains(&9) {
                        e.answer_choice(Answer::Iids(vec![9])) // suspender picks opp 9
                    } else if options.contains(&3) {
                        e.answer_choice(Answer::Iids(vec![3])) // reactor unsuspends ally 3
                    } else if !options.is_empty() {
                        e.answer_choice(Answer::Iids(options.into_iter().take(1).collect()))
                    } else {
                        e.answer_choice(crate::card_test_choices::first_complete_selection(
                            &e.decision().unwrap().kind,
                        ))
                    }
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(crate::card_test_choices::first_complete_selection(
                    &e.decision().unwrap().kind,
                )),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(
            !e.committed().players[0]
                .battle
                .iter()
                .find(|i| i.iid == 3)
                .unwrap()
                .suspended,
            "ally unsuspended"
        );
    }

    // box0 [On Play]: playing Examon straight from hand suspends + locks an opp Digimon.
    #[test]
    fn on_play_suspends_and_locks_opponent() {
        let reg = Registry::new(vec![&CARD, &OPP_D]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 14;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT13-059".into()];
        g.players[1].battle.push(inst(9, &["T-OPPD"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&9) => {
                    e.answer_choice(Answer::Iids(vec![9]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(crate::card_test_choices::first_complete_selection(
                    &e.decision().unwrap().kind,
                )),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let opp = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 9)
            .expect("opp present");
        assert!(opp.suspended, "opp Digimon suspended");
        assert!(
            opp.buffs()
                .iter()
                .any(|b| matches!(b.kind, BuffKind::SkipUnsuspend)),
            "and locked from unsuspending"
        );
    }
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
    fn state_selection_active_own_mode_can_activate_or_decline_after_attack_suspend()
    -> Result<(), Box<dyn std::error::Error>> {
        let registry = Registry::new(crate::cards::all_cards());
        for chosen in [Some(2), Some(3), None] {
            // Trusted snapshot: the opponent's old Togemon can attack; Examon is already active.
            let mut game = Game::new();
            game.turn = 1;
            game.phase = Phase::Main;
            game.turn_count = 3;
            game.memory = -5;
            game.next_iid = 30;
            game.players[0].battle = vec![
                inst(1, &[CARD.number], false),
                inst(2, &["ST1-03"], false),
                inst(3, &["ST1-03"], true),
            ];
            game.players[0].security = vec!["ST1-03".into(); 2];
            game.players[1].battle = vec![inst(10, &["ST4-06"], false)];
            let action = Action::Attack {
                attacker: 10,
                target: crate::AttackTargetData::Player,
            };
            assert!(
                crate::legal_actions(&game, &registry)
                    .map_err(|fault| format!("{fault:?}"))?
                    .contains(&action)
            );
            let mut engine = Engine::new(game, &registry);
            let mut step =
                crate::state_selection_test_support::input(&mut engine, &registry, Ok(action));
            let mut saw = false;
            for _ in 0..20 {
                if step != StepResult::AwaitDecision {
                    break;
                }
                let d = engine.decision().ok_or("attack decision")?;
                let answer = if d.prompt.label.as_ref() == Some(&*REACT_MODE) {
                    let DecisionKind::ChooseGrouped { locations, .. } = d.kind.selection_kind()
                    else {
                        return Err("grouped mode".into());
                    };
                    let offered: Vec<_> = locations
                        .iter()
                        .filter_map(|l| l.as_ref().map(|l| l.iid))
                        .collect();
                    assert_eq!(offered, vec![10, 1, 2, 3]);
                    saw = true;
                    match chosen {
                        Some(iid) => Answer::Indices(vec![
                            locations
                                .iter()
                                .position(|l| l.as_ref().is_some_and(|l| l.iid == iid))
                                .ok_or("chosen own mode")?,
                        ]),
                        None => Answer::Optional(None),
                    }
                } else {
                    return Err("unexpected attack question".into());
                };
                step = state_selection_answer(&mut engine, &registry, answer)?;
            }
            assert!(saw);
            assert_eq!(step, StepResult::Idle);
            assert_eq!(
                engine.committed().players[0]
                    .battle
                    .iter()
                    .find(|i| i.iid == 3)
                    .map(|i| i.suspended),
                Some(chosen != Some(3))
            );
            assert_eq!(
                engine.committed().players[0]
                    .battle
                    .iter()
                    .find(|i| i.iid == 2)
                    .map(|i| i.suspended),
                Some(false)
            );
            assert_eq!(
                engine
                    .committed()
                    .used_counts()
                    .iter()
                    .filter(|((_, card, _), _)| card == CARD.number)
                    .map(|(_, count)| *count)
                    .sum::<u8>(),
                u8::from(chosen.is_some())
            );
        }
        Ok(())
    }
}
