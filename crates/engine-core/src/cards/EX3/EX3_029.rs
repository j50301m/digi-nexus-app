//! EX3-029 Airdramon（エアドラモン） — Yellow Digimon, Lv.4, DP 4000, play cost 5, Champion, [Mythical Beast], Vaccine.
//! Digivolve: Yellow Lv.3: Cost 2.
//! Effect: [On Play] Search your security stack, reveal 1 card from it, and add it to your hand. If
//!         it's a yellow card, ＜Recovery +1 (Deck)＞. (Place the top card of your deck on top of your
//!         security stack.) Then, shuffle your security stack.
//! Inherited: (none)
//! Security: (none)
//! Q&A:
//!   Q3405 — "search your security stack" = look at ALL of your security cards WITHOUT revealing them
//!     to the opponent, choose 1 to add to your hand, and reveal only THAT card.
//!
//! Own the whole private security inspection (Q3405), then publicly reveal only the selected slot.
//! Add it before testing the selected card's colour; Recovery does not require a successful add.
//! Shuffle independently after Recovery finishes.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex3_029::SEARCH_PROMPT;

fn on_play(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    Ok(Outcome::then_sequence(
        vec![Op::InspectSecurity { player: p }],
        move |ctx, applied| {
            let Some(batch) = applied.reveal_batch(0) else {
                return Ok(Outcome::Nothing);
            };
            let Some(picked) =
                ctx.picked_inspected_security_card_prompt(batch.clone(), &SEARCH_PROMPT)?
            else {
                return Ok(Outcome::Sequence(vec![Op::FinishSecurityInspection {
                    batch,
                }]));
            };
            Ok(Outcome::then_sequence(
                vec![Op::AddInspectedSecurityToHand {
                    batch: batch.clone(),
                    index: picked.index,
                }],
                move |ctx, _| {
                    let finish = vec![Op::FinishSecurityInspection { batch }];
                    if ctx
                        .registry
                        .get(&picked.card)
                        .is_some_and(|d| d.printed_colors().contains(&Color::Yellow))
                    {
                        Ok(Outcome::then_sequence(
                            vec![Op::ToSecurityFromDeck { player: p, n: 1 }],
                            move |_, _| Ok(Outcome::Sequence(finish)),
                        ))
                    } else {
                        Ok(Outcome::Sequence(finish))
                    }
                },
            ))
        },
    ))
}

pub static CARD: CardDef = CardDef {
    number: "EX3-029",
    name: "エアドラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    attribute: Attribute::Vaccine,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(5),
    digivolve: &[DigivolveReq {
        colors: &[Color::Yellow],
        level: Some(3),
        cost: 2,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::MYTHICAL_BEAST],
    effect_texts: &[EffectText {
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
            "[On Play] Search your security stack, reveal 1 card from it, and add it to your hand. If it's a yellow card, ＜Recovery +1 (Deck)＞. (Place the top card of your deck on top of your security stack.) Then, shuffle your security stack.",
            "【登場時】自分のセキュリティの内容を全て確認して、その中の1枚をオープンし手札に加える。そのカードが黄のカードのとき、≪リカバリー+1《デッキ》≫（自分はデッキの上からカードを1枚セキュリティの上に置く）。その後、自分のセキュリティをシャッフルする。",
            "【登場時】確認我方安全區卡片全部的內容後，翻開其中1張加入手牌。該張卡片為黃色卡片時《復活+1《卡組》》（從我方卡組最上面取1張卡片放在安全區上）。之後，將我方的安全區卡片洗牌。",
            "【登场时】确认我方所有的安防卡牌内容，翻开其中的1张并加入手牌。当该卡牌为黄色卡牌时，《恢复+1〈卡组〉》（将我方卡组最上方的1张卡牌置于安防区最上方）。此后，将我方的安防卡牌进行洗牌。",
        ),
    }],
    effects: &[Effect::new(
        When::OnPlay,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| on_play(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static YEL: CardDef = CardDef {
        number: "T-YEL",
        name: "Yelmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static NONYEL: CardDef = CardDef {
        number: "T-NONYEL",
        name: "Bluemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static DECKTOP: CardDef = CardDef {
        number: "T-DECKTOP",
        name: "Decktopmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn sec(card: &str) -> SecCard {
        SecCard {
            card: (card.to_string()).into(),
            faceup: false,
        }
    }

    // [On Play]: add the chosen YELLOW security card to hand → ＜Recovery +1＞ (deck top onto security),
    // then shuffle. Net security size unchanged (−1 add +1 recovery); the yellow card is in hand.
    #[test]
    fn yellow_pick_triggers_recovery() {
        let reg = Registry::new(vec![&CARD, &YEL, &NONYEL, &DECKTOP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 9;
        g.next_iid = 30;
        g.players[0].hand = vec!["EX3-029".into()];
        // security[0] = non-yellow, security[1] = yellow (matching list index 1).
        g.players[0].security = vec![sec("T-NONYEL"), sec("T-YEL")];
        g.players[0].deck = vec!["T-DECKTOP".into()];
        let sec_before = g.players[0].security.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseCards {
                    options, min, max, ..
                } => {
                    let decision = e.decision().unwrap().clone();
                    assert_eq!(decision.chooser, 0);
                    assert_eq!(options, ["T-NONYEL", "T-YEL"]);
                    assert_eq!((min, max), (1, 1));
                    assert!(
                        e.game().players[0].security.is_empty(),
                        "the inspection no longer occupies selectable Security slots"
                    );
                    for viewer in [0, 1] {
                        let view = crate::player_view(e.game(), viewer, &reg)
                            .expect("board query settles");
                        assert_eq!(
                            view.players[0].security_count, 2,
                            "held cards still count as Security"
                        );
                        assert!(view.players[0].security_faceup.is_empty());
                    }
                    let inspection = decision.prompt.inspection.as_ref().unwrap();
                    assert_eq!(inspection.zone, CardZone::Security);
                    assert_eq!(
                        inspection
                            .cards
                            .iter()
                            .map(|card| card.card.as_str())
                            .collect::<Vec<_>>(),
                        ["T-NONYEL", "T-YEL"]
                    );
                    assert!(decision.prompt.revealed.is_empty(), "the stack is private");
                    assert!(
                        !e.events().iter().any(|event| matches!(
                            event,
                            ClientEvent::Revealed { .. }
                                | ClientEvent::SecurityChecked { .. }
                                | ClientEvent::SecurityRevealedAll { .. }
                        )),
                        "no card is publicly revealed before the pick"
                    );
                    let before = e.game().clone();
                    assert_eq!(
                        e.answer_choice(Answer::Bool(false)),
                        StepResult::AwaitDecision
                    );
                    assert!(e.game().board_equals(&before));
                    assert_eq!(e.decision().unwrap(), &decision);
                    assert_eq!(
                        e.answer_choice(Answer::Indices(vec![])),
                        StepResult::AwaitDecision
                    );
                    assert!(e.game().board_equals(&before));
                    assert_eq!(e.decision().unwrap(), &decision);
                    e = Engine::restore(e.snapshot(), &reg);
                    e.answer_choice(Answer::Indices(vec![1]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Indices(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let revealed: Vec<_> = e
            .events()
            .iter()
            .enumerate()
            .filter_map(|(index, event)| match event {
                ClientEvent::Revealed { player: 0, cards } => {
                    assert_eq!(cards, &["T-YEL"]);
                    Some((index, cards.first().map(String::as_str)))
                }
                _ => None,
            })
            .collect();
        assert_eq!(revealed.len(), 1);
        assert_eq!(revealed[0].1, Some("T-YEL"));
        let added = e
            .events()
            .iter()
            .position(|event| {
                matches!(
                    event,
                    ClientEvent::Moved {
                        from: Zone::Security,
                        to: Zone::Hand,
                        ..
                    }
                )
            })
            .unwrap();
        let recovered = e
            .events()
            .iter()
            .position(|event| {
                matches!(
                    event,
                    ClientEvent::Moved {
                        to: Zone::Security,
                        ..
                    }
                )
            })
            .unwrap();
        let shuffled = e
            .events()
            .iter()
            .position(|event| matches!(event, ClientEvent::SecurityShuffled { player: 0 }))
            .unwrap();
        assert!(revealed[0].0 < added && added < recovered && recovered < shuffled);
        let c = e.committed();
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-YEL".to_string()),
            "yellow card added to hand"
        );
        assert!(
            !c.players[0].security.iter().any(|s| s.card == "T-YEL"),
            "yellow left security"
        );
        assert_eq!(
            c.players[0].security.len(),
            sec_before,
            "Recovery +1 offset the add"
        );
        assert!(
            c.players[0].deck.is_empty(),
            "the deck top went onto security (Recovery)"
        );
    }

    /// The prompt sequence this search shows: a widened or narrowed candidate list
    /// reshapes it, which a reactive "answer index 0" test cannot see.
    #[test]
    fn the_search_offers_the_whole_stack() {
        let reg = Registry::new(vec![&CARD, &YEL, &NONYEL, &DECKTOP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 9;
        g.next_iid = 30;
        g.players[0].hand = vec!["EX3-029".into()];
        // security[0] = non-yellow, security[1] = yellow (matching list index 1).
        g.players[0].security = vec![sec("T-NONYEL"), sec("T-YEL")];
        g.players[0].deck = vec!["T-DECKTOP".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut prompts: Vec<String> = Vec::new();
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            prompts.push(match &kind {
                DecisionKind::YesNo | DecisionKind::Confirm => "YesNo".to_string(),
                DecisionKind::ChooseCards {
                    options, min, max, ..
                } => format!("Cards{options:?} {min}..{max}"),
                DecisionKind::ChooseDigimon {
                    options, min, max, ..
                } => {
                    format!("Digimon{options:?} {min}..{max}")
                }
                DecisionKind::ChooseMode { labels, .. } => format!("Mode({})", labels.len()),
                other => format!("{other:?}"),
            });
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseDigimon { options, .. } => {
                    e.answer_choice(Answer::Iids(options.iter().take(1).copied().collect()))
                }
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Indices(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert_eq!(prompts, ["Cards[\"T-NONYEL\", \"T-YEL\"] 1..1"]);
    }

    // [On Play]: add a NON-yellow card → NO Recovery (security shrinks by 1, deck unchanged).
    #[test]
    fn non_yellow_pick_no_recovery() {
        let reg = Registry::new(vec![&CARD, &YEL, &NONYEL, &DECKTOP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 9;
        g.next_iid = 30;
        g.players[0].hand = vec!["EX3-029".into()];
        g.players[0].security = vec![sec("T-NONYEL"), sec("T-YEL")];
        g.players[0].deck = vec!["T-DECKTOP".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])), // non-yellow
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Indices(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(
            e.events()
                .iter()
                .any(|event| matches!(event, ClientEvent::SecurityShuffled { player: 0 }))
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-NONYEL".to_string()),
            "non-yellow added to hand"
        );
        assert_eq!(
            c.players[0].security.len(),
            1,
            "no Recovery: security shrank by 1"
        );
        assert!(
            c.players[0]
                .deck
                .iter()
                .any(|card| card.number() == &"T-DECKTOP".to_string()),
            "no Recovery: deck top stayed"
        );
    }
    #[test]
    fn failed_recovery_still_shuffles_and_security_triggers_wait() {
        static OBSERVER: CardDef = CardDef {
            number: "T-SEC-WATCH",
            name: "Security observer",
            card_type: CardType::Tamer,
            colors: &[Color::Yellow],
            effects: &[Effect::new(
                When::WhenSecurityRemoved,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        if !ctx.activation_gate(&SEARCH_PROMPT)? {
                            return Ok(crate::OutcomeData::Nothing);
                        }
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::GainMemory {
                                player: ctx.controller,
                                delta: 1,
                            },
                        ]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &YEL, &NONYEL, &DECKTOP, &OBSERVER]);
        for locked in [false, true] {
            let mut g = Game::new();
            g.phase = Phase::Main;
            g.memory = 9;
            g.next_iid = 30;
            g.players[0]
                .battle
                .push(Instance::new(1, vec![OBSERVER.number.into()]));
            g.players[0].hand = vec![CARD.number.into()];
            g.players[0].security = vec![sec(NONYEL.number), sec(YEL.number)];
            g.players[0].deck = vec![DECKTOP.number.into()];
            if locked {
                g.no_effect_security_adds_for = Some(0);
            }
            let mut e = Engine::new(g, &reg);
            assert_eq!(
                e.act(Action::PlayFromHand { player: 0, idx: 0 }),
                StepResult::AwaitDecision
            );
            let mut r = e.answer_choice(Answer::Indices(vec![1]));
            let mut saw_pending = false;
            for _ in 0..10 {
                if r != StepResult::AwaitDecision {
                    break;
                }
                let d = e.decision().unwrap().clone();
                if crate::card_test_choices::has_offered_selection(&e)
                    && (d.prompt.source.as_deref() == Some(OBSERVER.number))
                {
                    saw_pending = true;
                    assert_eq!(e.game().players[0].hand, [YEL.number]);
                    assert_eq!(
                        e.game().players[0].security.len(),
                        if locked { 1 } else { 2 }
                    );
                    assert_eq!(e.game().players[0].deck.len(), usize::from(locked));
                    assert!(
                        e.events().iter().any(|event| matches!(
                            event,
                            ClientEvent::SecurityShuffled { player: 0 }
                        ))
                    );
                }
                r = match d.kind.selection_kind().clone() {
                    DecisionKind::YesNo if d.prompt.source.as_deref() == Some(OBSERVER.number) => {
                        saw_pending = true;
                        assert_eq!(e.game().players[0].hand, [YEL.number]);
                        assert_eq!(
                            e.game().players[0].security.len(),
                            if locked { 1 } else { 2 }
                        );
                        assert_eq!(e.game().players[0].deck.len(), usize::from(locked));
                        assert!(e.events().iter().any(|event| matches!(
                            event,
                            ClientEvent::SecurityShuffled { player: 0 }
                        )));
                        e.answer_choice(Answer::Bool(true))
                    }
                    DecisionKind::ChoosePendingEffect { options } => {
                        e.answer_choice(Answer::Number(options.len() as i32))
                    }
                    _ => panic!("unexpected decision: {d:?}"),
                };
            }
            assert!(saw_pending);
            assert_eq!(r, StepResult::Idle);
        }
    }

    #[test]
    fn singleton_inspection_is_still_mandatory_and_empty_security_finishes() {
        let reg = Registry::new(vec![&CARD, &NONYEL]);
        for present in [false, true] {
            let mut g = Game::new();
            g.phase = Phase::Main;
            g.memory = 9;
            g.players[0].hand = vec![CARD.number.into()];
            if present {
                g.players[0].security = vec![sec(NONYEL.number)];
            }
            let mut e = Engine::new(g, &reg);
            let result = e.act(Action::PlayFromHand { player: 0, idx: 0 });
            if present {
                assert_eq!(result, StepResult::AwaitDecision);
                assert!(matches!(
                    e.decision().unwrap().kind,
                    DecisionKind::ChooseCards { min: 1, max: 1, .. }
                ));
                assert!(e.game().players[0].security.is_empty());
                assert_eq!(
                    e.answer_choice(Answer::Bool(false)),
                    StepResult::AwaitDecision
                );
                assert_eq!(
                    e.answer_choice(Answer::Indices(vec![])),
                    StepResult::AwaitDecision
                );
                let mut restored = Engine::restore(e.snapshot(), &reg);
                assert_eq!(
                    restored.answer_choice(Answer::Indices(vec![0])),
                    StepResult::Idle
                );
                assert_eq!(restored.committed().players[0].hand, [NONYEL.number]);
                assert_eq!(
                    crate::player_view(restored.committed(), 1, &reg)
                        .expect("board query settles")
                        .players[0]
                        .security_count,
                    0
                );
            } else {
                assert_eq!(result, StepResult::Idle);
                assert!(e.committed().players[0].hand.is_empty());
            }
        }
    }
}
