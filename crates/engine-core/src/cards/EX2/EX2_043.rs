//! Q3337–Q3339: each player chooses their own hand down to five, after the evolution draw.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex2_043::SELF_TRASH_PICK;
use crate::decision::prompt::catalog::ex2_043::UNSUSPEND_GATE;
use crate::decision::prompt::catalog::ex2_043::UNSUSPEND_PICK;

/// `[When Digivolving]`: both players trash down to 5 (turn player first), each choosing their own.
fn when_digivolving(ctx: &Ctx) -> RunResult {
    let mut selections = Vec::new();
    for who in [ctx.game.turn(), 1 - ctx.game.turn()] {
        let hand = ctx.game.hand_len(who);
        let to_trash = hand.saturating_sub(5);
        if to_trash == 0 {
            continue;
        }
        let n = to_trash.min(u8::MAX as usize) as u8;
        let indices =
            ctx.pick_cards_for_prompt(who, who, CardZone::Hand, n, n, &SELF_TRASH_PICK)?;
        selections.push((who, indices));
    }
    Ok(ops_or_nothing(
        Simultaneous::TrashHands { selections }.into_ops(),
    ))
}

/// `[Your Turn][Once Per Turn]` `When::HandTrashedByEffect`: unsuspend 1 of your Digimon.
fn on_hand_trashed(ctx: &ActivationCtx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn]
    }
    let candidates = ctx.all_digimons(Filter::your_digimon());
    if candidates.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&UNSUSPEND_GATE, |ctx| {
        let Some(iid) = ctx.pick_digimon_prompt(Filter::your_digimon(), false, &UNSUSPEND_PICK)?
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::Unsuspend { iid }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "EX2-043",
    name: "ガルフモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
        level: Some(5),
        cost: 4,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::DARK_ANIMAL],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] All players trash cards in their hand until they have 5 cards left.",
                "【進化時】お互いはそれぞれ手札が5枚になるように破棄する。",
                "【進化時】雙方各自廢除手牌至只有5張。",
                "【进化时】双方丢弃各自的手牌直到持有5张为止。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn][Once Per Turn]",
                "【自分のターン】［ターンに1回］",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn][Once Per Turn] When one of your effects trashes a card in your hand, you may unsuspend 1 of your Digimon.",
                "【自分のターン】［ターンに1回］自分の効果で自分の手札を破棄したとき、自分のデジモン1体をアクティブにできる。",
                "【我方回合】［每回合1次］因我方的效果而廢除我方的手牌時，我方1隻數碼寶貝可置為活動狀態。",
                "【我方的回合】[每回合1次]当因我方的效果丢弃我方的手牌时，可以将我方的1只数码宝贝转换为活跃状态。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_digivolving(ctx),
            },
        ),
        Effect::new(
            When::HandTrashedByEffect,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| on_hand_trashed(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BASE5: CardDef = CardDef {
        number: "T-BASE5",
        name: "Base5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    // [When Digivolving]: both players trash down to 5.
    #[test]
    fn digivolve_trashes_both_hands_to_five() {
        let reg = Registry::new(vec![&CARD, &BASE5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-BASE5"], false)); // digivolve source
        g.players[0].hand = vec!["EX2-043".into()]; // the digivolve card + fillers below
        // After the digivolve + §8-1-3 bonus draw both players trim down to 5 (Q3338/Q3339);
        // the exact trim count doesn't matter — the assertion is "both end at 5".
        for _ in 0..7 {
            g.players[0].hand.push("J".into());
        }
        for _ in 0..6 {
            g.players[1].hand.push("K".into());
        }
        // NO suspended Digimon → box1 finds no candidate and never prompts.
        g.players[0].deck = vec!["D".into(); 3]; // §8-1-3 bonus draw
        let mut e = Engine::new(g, &reg);
        // Digivolve Gulfmon (hand idx 0) onto the Lv.5 source.
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseCards { min, .. } => {
                    // trash the first `min` offered
                    e.answer_choice(Answer::Indices((0..min as usize).collect()))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.players[0].hand.len(), 5, "controller down to 5");
        assert_eq!(c.players[1].hand.len(), 5, "opponent down to 5");
    }

    // [Your Turn][OPT]: a self-effect hand trash lets you unsuspend a Digimon.
    #[test]
    fn hand_trash_unsuspends() {
        fn trash_own_hand(ctx: &Ctx) -> RunResult {
            Ok(crate::OutcomeData::Sequence(vec![
                crate::OpData::TrashFromHand {
                    player: ctx.controller,
                    indices: vec![0],
                },
            ]))
        }
        static TRASHER: CardDef = CardDef {
            number: "T-TRASH",
            name: "Trasher",
            card_type: CardType::Digimon,
            colors: &[Color::Purple],
            level: CardNumber::new(3),
            dp: CardNumber::new(3000),
            play_cost: CardNumber::new(3),
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| trash_own_hand(ctx),
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &TRASHER, &BASE5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX2-043"], false)); // Gulfmon on top, box1 live
        g.players[0].battle.push(inst(2, &["T-TRASH"], false)); // trashes own hand on [Main]
        g.players[0].battle.push(inst(3, &["T-BASE5"], true)); // a SUSPENDED Digimon to unsuspend
        g.players[0].hand = vec!["J".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::ActivateMain { iid: 2 }),
            StepResult::AwaitDecision
        );
        // gate yes
        assert_eq!(e.answer_choice(Answer::Iids(vec![3])), StepResult::Idle); // unsuspend #3
        assert!(
            !e.committed().players[0]
                .battle
                .iter()
                .find(|i| i.iid == 3)
                .unwrap()
                .suspended,
            "unsuspended"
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
    fn selection_b_hand_trash_keeps_active_target_and_opt_choice() {
        // Explicit repeatable effect-trash fixture, driven through its public Main action.
        static DRIVER: CardDef = CardDef {
            number: "T-SELECTION-TRASH",
            name: "Trash Driver",
            card_type: CardType::Tamer,
            colors: &[Color::Purple],
            play_cost: CardNumber::new(2),
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::TrashFromHand {
                                player: ctx.controller,
                                indices: vec![0],
                            },
                        ]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let plain = &crate::cards::card_st1_03::CARD;
        let registry = Registry::new(vec![&CARD, plain, &DRIVER]);
        for chosen in [Some(2), Some(3), None] {
            let mut game = selection_b_game();
            game.players[0].battle = vec![
                selection_b_instance(1, &[CARD.number], false),
                selection_b_instance(2, &[plain.number], false),
                selection_b_instance(3, &[plain.number], chosen != Some(2)),
                selection_b_instance(4, &[DRIVER.number], false),
            ];
            game.players[0].hand = vec![plain.number.into(); 3];
            let mut engine = Engine::new(game, &registry);
            let mut saw = false;
            selection_b_drive(
                &mut engine,
                &registry,
                Action::ActivateMain { iid: 4 },
                |d, _| {
                    if d.prompt.label.as_ref() == Some(UNSUSPEND_PICK.text()) {
                        saw = true;
                        selection_b_options(d, &[1, 2, 3]);
                        selection_b_pick(chosen)
                    } else {
                        selection_b_default(d)
                    }
                },
            );
            assert!(saw);
            assert_eq!(engine.game().players[0].hand.len(), 2);
            assert!(
                engine.game().players[0]
                    .battle
                    .iter()
                    .any(|i| i.iid == 3 && i.suspended == (chosen != Some(2) && chosen != Some(3)))
            );
            let mut second = false;
            selection_b_drive(
                &mut engine,
                &registry,
                Action::ActivateMain { iid: 4 },
                |d, _| {
                    if d.prompt.label.as_ref() == Some(UNSUSPEND_PICK.text()) {
                        second = true;
                        selection_b_pick(Some(3))
                    } else {
                        selection_b_default(d)
                    }
                },
            );
            assert_eq!(second, chosen.is_none());
        }
    }

    #[test]
    fn formal_soloogarmon_attack_payment_triggers_unsuspend_and_preserves_opt_choice() {
        use crate::decision::prompt::catalog::bt14_079::{ATK_GATE, ATK_TRASH};
        let registry = crate::card_registry();
        let producer = &crate::cards::card_bt14_079::CARD;
        let plain = &crate::cards::card_st1_03::CARD;
        let payment = &crate::cards::card_st1_04::CARD;
        assert_eq!(
            (producer.card_type, producer.level, producer.dp),
            (CardType::Digimon, CardNumber::new(5), CardNumber::new(8000))
        );
        let physical_count = |g: &Game| -> usize {
            g.players
                .iter()
                .map(|p| {
                    p.hand.len()
                        + p.deck.len()
                        + p.trash.len()
                        + p.security.len()
                        + p.battle
                            .iter()
                            .map(|i| i.stack().len() + i.links().len())
                            .sum::<usize>()
                })
                .sum()
        };
        for (pay, chosen) in [
            (true, Some(3)),
            (true, Some(4)),
            (true, None),
            (false, None),
        ] {
            // Initial field fixture contains only official cards; two printed Soloogarmon attack costs produce the events.
            let mut game = selection_b_game();
            game.memory = 6;
            game.players[0].battle = vec![
                selection_b_instance(1, &[CARD.number], false),
                selection_b_instance(2, &[producer.number], false),
                selection_b_instance(3, &[plain.number], false),
                selection_b_instance(4, &[plain.number], true),
                selection_b_instance(5, &[producer.number], false),
            ];
            game.players[0].hand = vec![payment.number.into(); 2];
            game.players[1].security = vec![SecCard::down(plain.number.into()); 4];
            let total = physical_count(&game);
            let mut engine = Engine::new(game, &registry);
            let mut offered = false;
            let first = selection_b_drive(
                &mut engine,
                &registry,
                Action::Attack {
                    attacker: 2,
                    target: crate::AttackTargetData::Player,
                },
                |d, g| {
                    if d.prompt.label.as_ref() == Some(UNSUSPEND_PICK.text()) {
                        offered = true;
                        selection_b_options(d, &[1, 2, 3, 4, 5]);
                        assert_eq!(
                            g.players[0].hand.len(),
                            1,
                            "the printed attack cost has already trashed one hand card"
                        );
                        assert_eq!(
                            g.players[0]
                                .trash
                                .iter()
                                .filter(|c| *c == payment.number)
                                .count(),
                            1
                        );
                        assert_eq!(
                            g.memory, 7,
                            "Soloogarmon's printed benefit has resolved before the derived choice"
                        );
                        assert_eq!(physical_count(g), total);
                        assert!(
                            g.players[0]
                                .battle
                                .iter()
                                .any(|i| i.iid == 3 && !i.suspended)
                        );
                        assert!(
                            g.players[0]
                                .battle
                                .iter()
                                .any(|i| i.iid == 4 && i.suspended)
                        );
                        selection_b_pick(chosen)
                    } else if d.prompt.label.as_ref() == Some(ATK_TRASH.text())
                        || d.prompt.label.as_ref() == Some(ATK_GATE.text())
                        || d.prompt.processing_label.as_ref() == Some(ATK_GATE.text())
                    {
                        if pay {
                            crate::card_test_choices::first_complete_selection(&d.kind)
                        } else {
                            Answer::Bool(false)
                        }
                    } else {
                        selection_b_default(d)
                    }
                },
            );
            assert_eq!(
                offered, pay,
                "declining a real printed cost does not produce a hand-trash trigger"
            );
            assert_eq!(engine.game().memory, if pay { 7 } else { 6 });
            assert_eq!(engine.game().players[0].hand.len(), if pay { 1 } else { 2 });
            assert!(
                engine.game().players[0]
                    .battle
                    .iter()
                    .any(|i| i.iid == 4 && i.suspended == (chosen != Some(4)))
            );
            assert!(first.iter().any(|step| step.events.iter().any(|event| matches!(event, ClientEvent::AttackDeclared { attacker, owner: Some(0), .. } if attacker.iid == Some(2)))));
            assert_eq!(physical_count(engine.game()), total);
            let mut second_offered = false;
            selection_b_drive(
                &mut engine,
                &registry,
                Action::Attack {
                    attacker: 5,
                    target: crate::AttackTargetData::Player,
                },
                |d, g| {
                    if d.prompt.label.as_ref() == Some(UNSUSPEND_PICK.text()) {
                        second_offered = true;
                        selection_b_options(d, &[1, 2, 3, 4, 5]);
                        assert_eq!(physical_count(g), total);
                        selection_b_pick(Some(3))
                    } else if d.prompt.label.as_ref() == Some(ATK_TRASH.text())
                        || d.prompt.label.as_ref() == Some(ATK_GATE.text())
                        || d.prompt.processing_label.as_ref() == Some(ATK_GATE.text())
                    {
                        crate::card_test_choices::first_complete_selection(&d.kind)
                    } else {
                        selection_b_default(d)
                    }
                },
            );
            assert_eq!(
                second_offered,
                !pay || chosen.is_none(),
                "accepting an active target spends Gulfmon's OPT; declining preserves it"
            );
            assert_eq!(engine.game().memory, if pay { 8 } else { 7 });
            assert_eq!(engine.game().players[0].hand.len(), if pay { 0 } else { 1 });
            assert_eq!(
                engine.game().players[0]
                    .trash
                    .iter()
                    .filter(|c| *c == payment.number)
                    .count(),
                if pay { 2 } else { 1 }
            );
            assert_eq!(engine.game().players[1].security.len(), 2);
            assert!(
                engine.game().players[0]
                    .battle
                    .iter()
                    .any(|i| i.iid == 3 && !i.suspended)
            );
            assert!(
                engine.game().players[0]
                    .battle
                    .iter()
                    .any(|i| i.iid == 4 && i.suspended == (chosen != Some(4)))
            );
            assert_eq!(physical_count(engine.game()), total);
        }
    }
}
