use crate::*;

static PLAIN: CardDef = CardDef {
    number: "ALL-PLAIN",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(4),
    ..CardDef::EMPTY
};

fn field(iid: Iid, cards: &[&str]) -> Instance {
    Instance::new(iid, cards.iter().map(|card| (*card).into()).collect())
}

fn all_trash_redirects_the_responders_whole_pile(card: &str, original_sources: usize) {
    let registry = Registry::new(vec![
        &PLAIN,
        &cards::card_bt1_099::CARD,
        &cards::card_bt24_040::CARD,
        &cards::card_bt10_084::CARD,
    ]);
    for player in [0, 1] {
        let opponent = 1 - player;
        let mut game = Game::new();
        game.turn = player;
        game.phase = Phase::Main;
        game.turn_count = 5;
        game.memory = if player == 0 { 10 } else { -10 };
        game.next_iid = 50;
        game.players[player].hand = vec![card.into()];
        game.players[player].battle.push(field(1, &["ALL-PLAIN"]));
        game.players[opponent].battle = vec![
            field(10, &vec!["ALL-PLAIN"; original_sources + 1]),
            field(20, &["ALL-PLAIN", "ALL-PLAIN", "ALL-PLAIN", "BT10-084"]),
        ];
        let mut engine = Engine::new(game, &registry);
        let action = if card == "BT1-099" {
            Action::UseOption {
                player,
                hand_idx: 0,
            }
        } else {
            Action::PlayFromHand { player, idx: 0 }
        };
        let mut step = engine.act(action);
        for _ in 0..8 {
            assert_eq!(step, StepResult::AwaitDecision);
            let decision = engine.decision().expect("trash host");
            if matches!(
                decision.kind.selection_kind(),
                DecisionKind::ChooseDigimon { .. }
            ) {
                assert_eq!(decision.prompt.source.as_deref(), Some(card));
                break;
            }
            let DecisionKind::ChoosePendingEffect { options } = decision.kind.selection_kind()
            else {
                panic!("unexpected decision before the trash: {decision:?}");
            };
            step = engine.answer_choice(Answer::Number(options.len() as i32));
        }
        step = engine.answer_choice(Answer::Iids(vec![10]));
        let mut replacements = 0;
        for _ in 0..12 {
            if step != StepResult::AwaitDecision {
                break;
            }
            let decision = engine.decision().expect("replacement or independent lock");
            let answer = match decision.kind.selection_kind() {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    assert_eq!(decision.chooser, opponent);
                    assert_eq!(decision.prompt.source.as_deref(), Some("BT10-084"));
                    replacements += 1;
                    Answer::Bool(true)
                }
                DecisionKind::ChooseDigimon {
                    options,
                    min: 2,
                    max: 2,
                    ..
                } => {
                    assert_eq!(card, "BT24-040");
                    assert_eq!(decision.chooser, player);
                    assert_eq!(options, &[10, 20]);
                    Answer::Iids(vec![10, 20])
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    Answer::Number(options.len() as i32)
                }
                _ => panic!("unexpected replacement decision: {decision:?}"),
            };
            step = engine.answer_choice(answer);
        }
        assert_eq!(step, StepResult::Idle);
        assert_eq!(
            replacements, 1,
            "{card}: an empty host still permits replacement"
        );
        let state = engine.committed();
        assert_eq!(
            state.players[opponent].battle[0].stack().len(),
            original_sources + 1
        );
        assert_eq!(
            state.players[opponent].battle[1].stack().len(),
            1,
            "{card}: all is not capped by the original host's pile"
        );
        assert_eq!(state.players[opponent].trash.len(), 3);
        assert_eq!(
            state.memory,
            if player == 0 {
                if card == "BT1-099" { 7 } else { 3 }
            } else if card == "BT1-099" {
                -7
            } else {
                -3
            }
        );
        if card == "BT24-040" {
            for iid in [10, 20] {
                let modifiers = collect_modifiers(state, &registry, iid);
                assert!(modifiers.contains(&Modifier::Restrict(Restriction::Suspend)));
                assert!(
                    modifiers.contains(&Modifier::Restrict(Restriction::WhenDigivolvingEffects))
                );
            }
        } else {
            assert_eq!(
                state.players[player]
                    .trash
                    .iter()
                    .filter(|c| c.number().as_str() == card)
                    .count(),
                1
            );
        }
    }
}

#[test]
fn bt1_empty_all_trash_keeps_the_replacement_window() {
    all_trash_redirects_the_responders_whole_pile("BT1-099", 0);
}

#[test]
fn bt24_empty_all_trash_keeps_the_replacement_window() {
    all_trash_redirects_the_responders_whole_pile("BT24-040", 0);
}

#[test]
fn bt1_all_trash_replacement_keeps_all_instead_of_the_old_pile_count() {
    all_trash_redirects_the_responders_whole_pile("BT1-099", 2);
}

#[test]
fn bt24_nonempty_all_trash_replacement_keeps_all() {
    all_trash_redirects_the_responders_whole_pile("BT24-040", 2);
}

static BLUE_FIVE: CardDef = CardDef {
    number: "TRASH-BLUE-FIVE",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    level: CardNumber::new(5),
    dp: CardNumber::new(6000),
    ..CardDef::EMPTY
};
static TAMER: CardDef = CardDef {
    number: "TRASH-TAMER",
    card_type: CardType::Tamer,
    play_cost: CardNumber::new(3),
    ..CardDef::EMPTY
};

fn restored_answer<'a>(
    engine: &mut Engine<'a>,
    registry: &'a Registry,
    answer: Answer,
) -> StepResult {
    let mut restored = Engine::restore(
        serde_json::from_slice(&serde_json::to_vec(&engine.snapshot()).unwrap()).unwrap(),
        registry,
    );
    assert_eq!(engine.decision(), restored.decision());
    let result = engine.answer_choice(answer.clone());
    assert_eq!(restored.answer_choice(answer), result);
    assert_eq!(
        serde_json::to_value(engine.snapshot()).unwrap(),
        serde_json::to_value(restored.snapshot()).unwrap()
    );
    result
}

#[test]
fn simultaneous_tamer_trash_only_opens_a_digivolution_replacement_when_converted() {
    let registry = Registry::new(vec![
        &PLAIN,
        &BLUE_FIVE,
        &TAMER,
        &cards::card_p_089::CARD,
        &cards::card_bt10_084::CARD,
    ]);
    for player in [0, 1] {
        for converted in [false, true] {
            for accept in [false, true] {
                let opponent = 1 - player;
                let mut game = Game::new();
                game.turn = player;
                game.phase = Phase::Main;
                game.turn_count = 5;
                game.memory = if player == 0 { 10 } else { -10 };
                game.next_iid = 50;
                game.players[player].hand = vec!["P-089".into(), PLAIN.number.into()];
                game.players[player].deck = vec![PLAIN.number.into(); 3];
                game.players[player].battle = vec![field(1, &[BLUE_FIVE.number])];
                let mut tamer = field(10, &[PLAIN.number, TAMER.number]);
                if converted {
                    tamer.buffs_mut().push(Buff::rule(
                        BuffKind::TreatTamerAsDigimon { dp: 3000 },
                        DurationData::ThisTurn,
                    ));
                }
                game.players[opponent].battle = vec![tamer, field(20, &[PLAIN.number, "BT10-084"])];
                let mut engine = Engine::new(game, &registry);
                let mut step = engine.act(Action::Digivolve {
                    player,
                    hand_idx: 0,
                    target: 1,
                });
                let mut picks = 0;
                let mut replacements = 0;
                let lock = if converted && accept { 20 } else { 10 };
                for _ in 0..12 {
                    if step != StepResult::AwaitDecision {
                        break;
                    }
                    let decision = engine
                        .decision()
                        .expect("discard, under card, replacement or lock");
                    let answer = match decision.kind.selection_kind() {
                        DecisionKind::ChooseCards { .. } => {
                            picks += 1;
                            Answer::Indices(vec![0])
                        }
                        DecisionKind::YesNo | DecisionKind::Confirm => {
                            assert!(
                                converted,
                                "ordinary Tamer stored cards cannot open Tactimon"
                            );
                            assert_eq!(decision.chooser, opponent);
                            assert_eq!(decision.prompt.source.as_deref(), Some("BT10-084"));
                            replacements += 1;
                            Answer::Bool(accept)
                        }
                        DecisionKind::ChooseDigimon { options, .. } => {
                            assert_eq!(decision.chooser, player);
                            assert_eq!(decision.prompt.source.as_deref(), Some("P-089"));
                            assert!(options.contains(&lock));
                            Answer::Iids(vec![lock])
                        }
                        DecisionKind::ChoosePendingEffect { options } => {
                            Answer::Number(options.len() as i32)
                        }
                        _ => panic!("unexpected decision: {decision:?}"),
                    };
                    step = restored_answer(&mut engine, &registry, answer);
                }
                assert_eq!(step, StepResult::Idle);
                assert_eq!(picks, if converted && accept { 3 } else { 2 });
                assert_eq!(replacements, usize::from(converted));
                let state = engine.committed();
                assert_eq!(state.players[player].trash.len(), 1);
                assert_eq!(state.players[opponent].trash.len(), 1);
                assert_eq!(
                    state.players[opponent].battle[0].stack().len(),
                    if converted && accept { 2 } else { 1 }
                );
                assert_eq!(
                    state.players[opponent].battle[1].stack().len(),
                    if converted && accept { 1 } else { 2 }
                );
                assert_eq!(state.memory, if player == 0 { 7 } else { -7 });
                assert!(
                    collect_modifiers(state, &registry, lock)
                        .contains(&Modifier::Restrict(Restriction::Suspend))
                );
            }
        }
    }
}

#[test]
fn digimon_only_chosen_trash_excludes_an_ordinary_tamers_stored_cards() {
    let registry = Registry::new(vec![&PLAIN, &TAMER, &cards::card_bt14_091::CARD]);
    for player in [0, 1] {
        for converted in [false, true] {
            let opponent = 1 - player;
            let mut game = Game::new();
            game.turn = player;
            game.phase = Phase::Main;
            game.turn_count = 5;
            game.memory = if player == 0 { 10 } else { -10 };
            game.next_iid = 50;
            game.players[player].hand = vec!["BT14-091".into()];
            game.players[player].battle = vec![field(1, &[PLAIN.number])];
            let mut tamer = field(10, &[PLAIN.number, TAMER.number]);
            if converted {
                tamer.buffs_mut().push(Buff::rule(
                    BuffKind::TreatTamerAsDigimon { dp: 3000 },
                    DurationData::ThisTurn,
                ));
            }
            game.players[opponent].battle = vec![tamer, field(20, &[PLAIN.number, PLAIN.number])];
            game.players[opponent].breeding = vec![field(30, &[PLAIN.number, PLAIN.number])];
            let mut engine = Engine::new(game, &registry);
            assert_eq!(
                engine.act(Action::UseOption {
                    player,
                    hand_idx: 0
                }),
                StepResult::AwaitDecision
            );
            let decision = engine.decision().expect("opponent digivolution cards");
            let DecisionKind::ChooseCards {
                options, min, max, ..
            } = decision.kind.selection_kind()
            else {
                panic!("{decision:?}")
            };
            let count = if converted { 2 } else { 1 };
            assert_eq!(
                options.len(),
                count,
                "ordinary Tamer and breeding cards are not candidates"
            );
            assert_eq!((*min, *max), (count as u8, count as u8));
            let mut step = restored_answer(
                &mut engine,
                &registry,
                Answer::Indices((0..count).collect()),
            );
            for _ in 0..6 {
                if step != StepResult::AwaitDecision {
                    break;
                }
                let decision = engine.decision().expect("pending effects");
                let DecisionKind::ChoosePendingEffect { options } = decision.kind.selection_kind()
                else {
                    panic!("{decision:?}")
                };
                let answer = Answer::Number(options.len() as i32);
                step = restored_answer(&mut engine, &registry, answer);
            }
            assert_eq!(step, StepResult::Idle);
            let state = engine.committed();
            assert_eq!(
                state.players[opponent].battle[0].stack().len(),
                if converted { 1 } else { 2 }
            );
            assert_eq!(state.players[opponent].battle[1].stack().len(), 1);
            assert_eq!(state.players[opponent].breeding[0].stack().len(), 2);
            assert_eq!(state.players[opponent].trash.len(), count);
            assert_eq!(state.players[player].trash.len(), 1);
            assert_eq!(state.memory, if player == 0 { 8 } else { -8 });
        }
    }
}
