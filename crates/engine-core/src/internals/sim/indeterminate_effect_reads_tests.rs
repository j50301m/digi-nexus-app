use super::*;

const A_DEF: CardDef = CardDef {
    number: "T-READ-A",
    name: "T-READ-A",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    level: CardNumber::new(3),
    dp: CardNumber::new(3000),
    traits: &[crate::TypeTrait::ANGEL],
    ..CardDef::EMPTY
};
static A: CardDef = A_DEF;
static B: CardDef = CardDef {
    number: "T-READ-B",
    name: "T-READ-B",
    traits: &[],
    ..A_DEF
};
static PICK: PromptRef = PromptRef::new("Choose a card", "カードを選ぶ", "選擇卡片", "选择卡牌");

fn board(hidden: &str) -> Game {
    let mut g = Game::new();
    g.phase = Phase::Main;
    g.memory = 6;
    g.players[0]
        .battle
        .push(Instance::new(1, vec!["T-READ-A".into()]));
    g.players[1]
        .battle
        .push(Instance::new(2, vec!["T-READ-B".into()]));
    g.players[0].security = vec![SecCard::down(hidden.into()), SecCard::down(hidden.into())];
    g.players[0].egg_deck = vec![hidden.into()];
    g.players[0].hand = vec![hidden.into()];
    g
}

fn gain<I: crate::IdentityFamily>(delta: i32) -> crate::OpData<I> {
    crate::OpData::GainMemory { player: 0, delta }
}

fn assert_op_boundary(op: Op, mut g: Game, chooser: Pid) {
    let reg = Registry::new(vec![&A, &B]);
    g.ensure_card_ids();
    let before = serde_json::to_value(&g).unwrap();
    let mut sim = Sim::new(&mut g, &reg, &[]);
    sim.used = 1;
    sim.probe = Some(ProbeRun::new(chooser, 0));
    let result = sim.apply_sequence(vec![gain(1), op, gain(9)], None, 0, 0);
    assert!(
        result.is_err(),
        "must pause before unknown content, got {result:?}"
    );
    let pause = result
        .as_ref()
        .err()
        .and_then(|e| e.0.prompt.label.as_ref())
        .map(|p| p.en.as_ref());
    assert_eq!(
        pause,
        Some("Preview paused before unknown information"),
        "a target question is not an information boundary"
    );
    assert_eq!(
        sim.game.memory, 7,
        "retain the known prefix, never the suffix"
    );
    assert_eq!(
        sim.events.len(),
        1,
        "only the known memory gain: {:?}",
        sim.events
    );
    assert!(
        sim.refusals.is_empty(),
        "unknown search is not a failed search"
    );
    assert!(sim.notes.is_empty());
    assert!(sim.apply_frames.is_empty(), "all apply frames unwind");
    sim.game.memory = 6;
    assert_eq!(
        serde_json::to_value(&*sim.game).unwrap(),
        before,
        "no unknown op state may survive"
    );
}

#[test]
fn unknown_op_rolls_back_its_own_partial_public_mutation() {
    let mut game = board("T-READ-A");
    game.players[0].security[1].faceup = true;
    assert_op_boundary(crate::OpData::TrashSecurityTop { player: 0, n: 2 }, game, 0);
}

#[test]
fn flip_stops_without_a_zone_exit() {
    for hidden in ["T-READ-A", "T-READ-B"] {
        assert_op_boundary(
            crate::OpData::FlipSecurityFaceUp { player: 0 },
            board(hidden),
            0,
        );
    }
}

#[test]
fn search_stops_before_target_candidates() {
    assert_op_boundary(
        crate::OpData::SearchSecurityToHand {
            player: 0,
            any_traits: vec!["天使型".into()],
            card_type: None,
            prompt: PICK.clone(),
        },
        board("T-READ-A"),
        0,
    );
}

#[test]
fn search_stops_before_no_match_return() {
    assert_op_boundary(
        crate::OpData::SearchSecurityToHand {
            player: 0,
            any_traits: vec!["天使型".into()],
            card_type: None,
            prompt: PICK.clone(),
        },
        board("T-READ-B"),
        0,
    );
}

#[test]
fn reveal_all_stops_before_target_question() {
    assert_op_boundary(
        crate::OpData::RevealAllSecurityChoose {
            player: 0,
            destination: RevealedSecurityDestination::Trash,
        },
        board("T-READ-A"),
        0,
    );
}

#[test]
fn detached_concealed_piles_stop_before_disclosure() {
    for breeding in [false, true] {
        for hidden in ["T-READ-A", "T-READ-B"] {
            let mut g = board(hidden);
            g.players[1].battle[0].push_facedown_bottom(hidden.into());
            let op = if breeding {
                let inst = g.players[1].battle.pop().unwrap();
                g.players[1].breeding.push(inst);
                crate::OpData::PlaceUnderAsDigivolution { source: 2, host: 1 }
            } else {
                crate::OpData::Delete { iid: 2 }
            };
            assert_op_boundary(op, g, 0);
        }
    }
}

static READ: Effect = Effect::new(
    When::Main,
    EffectBox {
        turn: TurnScope::Unmarked,
        active_at: EffectLocation::Top,
        uses_per_turn: 0,
        condition: None,
        run: |ctx| {
            if ctx
                .game
                .own_security_matching(
                    ctx.registry.raw(),
                    CardFilter::any()
                        .any_traits(const { &[&crate::TraitRef::test_exact("天使型")] }),
                )
                .next()
                .is_some()
            {
                Ok(crate::OutcomeData::Sequence(vec![gain(9)]))
            } else {
                Ok(crate::OutcomeData::Nothing)
            }
        },
    },
);
static CONDITION: Effect = Effect::new(
    (READ).timing(),
    EffectBox {
        turn: TurnScope::Unmarked,
        condition: Some(EffectCondition::AtActivation(|ctx| {
            ctx.game
                .own_security_matching(
                    ctx.registry.raw(),
                    CardFilter::any()
                        .any_traits(const { &[&crate::TraitRef::test_exact("天使型")] }),
                )
                .next()
                .is_some()
        })),
        run: |_| Ok(crate::OutcomeData::Sequence(vec![gain(9)])),
        ..(READ).definition()
    },
);
static HAND: Effect = Effect::new(
    (READ).timing(),
    EffectBox {
        turn: TurnScope::Unmarked,
        run: |ctx| {
            if ctx.game.own_hand().first().map(String::as_str) == Some("T-READ-A") {
                Ok(crate::OutcomeData::Sequence(vec![gain(9)]))
            } else {
                Ok(crate::OutcomeData::Nothing)
            }
        },
        ..(READ).definition()
    },
);
fn site(eff: &'static Effect) -> RunSite {
    RunSite::new(
        eff,
        Some(1),
        Some("T-READ-A".into()),
        0,
        crate::LiveEvent::InvokedOnPlay { iid: 1 },
    )
}

fn assert_read_boundary(eff: &'static Effect, hidden: &str, chooser: Pid) {
    let reg = Registry::new(vec![&A, &B]);
    let mut g = board(hidden);
    let mut sim = Sim::new(&mut g, &reg, &[]);
    sim.used = 1;
    sim.probe = Some(ProbeRun::new(chooser, 0));
    let result = sim.run_at(&site(eff));
    assert!(
        result.is_err(),
        "a hidden read must pause even when it returns Nothing"
    );
    assert_eq!(sim.game.memory, 6);
    assert!(sim.events.is_empty());
    assert!(sim.notes.is_empty());
}

#[test]
fn board_run_hidden_read() {
    for hidden in ["T-READ-A", "T-READ-B"] {
        assert_read_boundary(&READ, hidden, 0);
    }
}

#[test]
fn board_condition_false_still_stops() {
    assert_read_boundary(&CONDITION, "T-READ-B", 0);
}

#[test]
fn board_opponent_chooser_cannot_read_controller_hand() {
    let reg = Registry::new(vec![&A, &B]);
    assert_eq!(
        serde_json::to_value(
            player_view(&board("T-READ-A"), 1, &reg).expect("board query settles")
        )
        .unwrap(),
        serde_json::to_value(
            player_view(&board("T-READ-B"), 1, &reg).expect("board query settles")
        )
        .unwrap(),
    );
    for hidden in ["T-READ-A", "T-READ-B"] {
        assert_read_boundary(&HAND, hidden, 1);
    }
}

#[test]
fn board_continuation_nothing_retains_paid_prefix() {
    for hidden in ["T-READ-A", "T-READ-B"] {
        let reg = Registry::new(vec![&A, &B]);
        let mut g = board(hidden);
        let mut sim = Sim::new(&mut g, &reg, &[]);
        sim.used = 1;
        sim.probe = Some(ProbeRun::new(0, 0));
        let outcome = crate::OutcomeData::paid_sequence(vec![gain(1)], |ctx, _| {
            let _ = ctx
                .game
                .own_security_matching(ctx.registry.raw(), CardFilter::any())
                .next();
            Ok(crate::OutcomeData::Nothing)
        });
        let result = sim.resolve_and_apply(outcome, &site(&READ), |sim, ops| {
            sim.apply_sequence(ops, None, 0, 0)
        });
        assert!(
            result.is_err(),
            "unknown continuation must not become PaidForNothing"
        );
        assert_eq!(sim.game.memory, 7);
        assert_eq!(sim.events.len(), 1);
        assert!(sim.notes.is_empty());
    }
}

#[test]
fn known_reads_and_real_execution_remain_available() {
    let reg = Registry::new(vec![&A, &B]);
    for eff in [&READ, &CONDITION, &HAND] {
        let mut g = board("T-READ-A");
        let mut sim = Sim::new(&mut g, &reg, &[]);
        assert!(matches!(
            sim.run_at(&site(eff)),
            Ok(crate::OutcomeData::Sequence(_))
        ));
    }
    let mut g = board("T-READ-A");
    let mut sim = Sim::new(&mut g, &reg, &[]);
    sim.used = 1;
    sim.probe = Some(ProbeRun::new(0, 0));
    assert!(
        matches!(
            sim.run_at(&site(&HAND)),
            Ok(crate::OutcomeData::Sequence(_))
        ),
        "own hand remains known"
    );
    for sec in &mut sim.game.players[0].security {
        sec.faceup = true;
    }
    assert!(
        matches!(
            sim.run_at(&site(&READ)),
            Ok(crate::OutcomeData::Sequence(_))
        ),
        "face-up security remains known"
    );
    sim.game.players[0].battle[0].push_facedown_bottom("T-READ-A".into());
    assert!(
        sim.apply_sequence(vec![crate::OpData::Delete { iid: 1 }], None, 0, 0)
            .is_ok(),
        "owner knows their concealed attachments"
    );
}

static PRELOOK: Effect = Effect::new(
    (READ).timing(),
    EffectBox {
        turn: TurnScope::Unmarked,
        run: |ctx| {
            let found = ctx
                .game
                .own_security_matching(
                    ctx.registry.raw(),
                    CardFilter::any()
                        .any_traits(const { &[&crate::TraitRef::test_exact("天使型")] }),
                )
                .next()
                .is_some();
            let _ = ctx.pick_yesno_prompt(&PICK)?;
            if found {
                Ok(crate::OutcomeData::Sequence(vec![gain(9)]))
            } else {
                Ok(crate::OutcomeData::Nothing)
            }
        },
        ..(READ).definition()
    },
);

#[test]
fn same_invocation_pre_answer_read_stops_but_history_replays() {
    let reg = Registry::new(vec![&A, &B]);
    let mut g = board("T-READ-A");
    let answers = [Answer::Bool(true)];
    let mut sim = Sim::new(&mut g, &reg, &answers);
    let mut probe = ProbeRun::new(0, 0);
    probe.asking_read_scope = Some((2, 2));
    sim.probe = Some(probe);
    assert!(
        matches!(
            sim.run_at(&site(&READ)),
            Ok(crate::OutcomeData::Sequence(_))
        ),
        "earlier completed invocation must replay"
    );
    assert!(sim.apply_sequence(vec![gain(1)], None, 0, 0).is_ok());
    let result = sim.run_at(&site(&PRELOOK));
    assert!(
        result.is_err(),
        "a predicate retained before consuming the hypothetical answer is still unknown"
    );
    assert_eq!(sim.game.memory, 7, "completed known prefix stays intact");
}

#[test]
fn board_err_is_replaced_by_unknown_pause() {
    let reg = Registry::new(vec![&A, &B]);
    let mut g = board("T-READ-A");
    let mut sim = Sim::new(&mut g, &reg, &[]);
    sim.used = 1;
    sim.probe = Some(ProbeRun::new(0, 0));
    let result = sim.run_at(&site(&PRELOOK));
    let label = result.err().and_then(|e| e.0.prompt.label).map(|p| p.en);
    assert_eq!(
        label.as_deref(),
        Some("Preview paused before unknown information"),
        "do not adopt a decision made after a blocked read"
    );
}

#[test]
fn lazy_iterator_blocks_before_unknown_predicate() {
    let reg = Registry::new(vec![&A, &B]);
    let mut g = board("T-READ-A");
    g.players[0].security[0].faceup = true;
    let reads = crate::state::ProbeReads::new(0, 0, 1, false);
    let mut b = crate::Board::full(&g, 0);
    b = b.with_probe_reads(Some(&reads));
    let mut candidates = b.own_security_matching(&reg, CardFilter::any());
    assert!(
        !reads.stopped.get(),
        "creating a lazy iterator does not read a card"
    );
    assert_eq!(candidates.next(), Some(0), "public prefix may be read");
    let calls = std::cell::Cell::new(0);
    let unseen: Vec<_> = candidates.inspect(|_| calls.set(calls.get() + 1)).collect();
    assert_eq!(
        calls.get(),
        0,
        "the unknown candidate must never reach its consumer predicate"
    );
    assert!(unseen.is_empty());
    assert!(reads.stopped.get());
}

#[test]
fn raw_ctx_zone_predicate_never_receives_unknown_card() {
    let reg = Registry::new(vec![&A, &B]);
    let g = board("T-READ-A");
    let reads = crate::state::ProbeReads::new(0, 0, 1, false);
    let ctx = Ctx::new(
        &g,
        &reg,
        Some(1),
        None,
        0,
        crate::LiveEvent::InvokedOnPlay { iid: 1 },
        When::Main,
        None,
        None,
        None,
        &[],
        1,
    )
    .with_probe_reads(Some(&reads));
    let calls = std::cell::Cell::new(0);
    let _ = ctx.pick_zone_card_where_gated(
        0,
        CardZone::Security,
        CardFilter::any(),
        &[ctx.game.test_reference(1)],
        |_, _| {
            calls.set(calls.get() + 1);
            true
        },
        &PICK,
        &PICK,
        &PICK,
    );
    assert_eq!(calls.get(), 0, "secret must not reach the card's predicate");
    assert!(reads.stopped.get());
}

#[test]
fn raw_ctx_reveal_and_hand_match_stop_on_read_attempt() {
    static REVEAL: Effect = Effect::new(
        (READ).timing(),
        EffectBox {
            turn: TurnScope::Unmarked,
            run: |_ctx| {
                Ok(crate::OutcomeData::reveal(
                    0,
                    1,
                    RevealRemainder::DeckBottom,
                    |_, _| Ok(crate::OutcomeData::Nothing),
                ))
            },
            ..(READ).definition()
        },
    );
    static FUSION: Effect = Effect::new(
        (READ).timing(),
        EffectBox {
            turn: TurnScope::Unmarked,
            run: |ctx| {
                let _ = ctx.app_fusion_match(
                    0,
                    0,
                    &ctx.game.test_reference(1),
                    &ctx.game.test_reference(1),
                );
                Ok(crate::OutcomeData::Nothing)
            },
            ..(READ).definition()
        },
    );
    let reg = Registry::new(vec![&A, &B]);
    for eff in [&REVEAL, &FUSION] {
        let mut g = board("T-READ-A");
        g.players[0].deck.push("T-READ-A".into());
        let mut sim = Sim::new(&mut g, &reg, &[]);
        sim.used = 1;
        sim.probe = Some(ProbeRun::new(1, 0));
        let site = site(eff);
        let result = sim.run_at(&site).and_then(|outcome| {
            sim.resolve_and_apply(outcome, &site, |sim, ops| {
                sim.apply_effect_ops(ops, "T-READ-A", super::BoxIdx::Effect(0), Some(1), 0, 0)
            })
        });
        assert!(result.is_err());
    }
}

#[test]
fn cross_host_app_fusion_ctx_rejects_before_the_hidden_hand() {
    static FUSION: Effect = Effect::new(
        (READ).timing(),
        EffectBox {
            turn: TurnScope::Unmarked,
            run: |ctx| {
                assert!(
                    ctx.app_fusion_match(
                        0,
                        0,
                        &ctx.game.test_reference(1),
                        &ctx.game.test_reference(2),
                    )
                    .is_none()
                );
                Ok(crate::OutcomeData::Nothing)
            },
            ..(READ).definition()
        },
    );
    let registry = Registry::new(vec![&A, &B]);
    let mut game = board("T-READ-A");
    let mut sim = Sim::new(&mut game, &registry, &[]);
    sim.used = 1;
    sim.probe = Some(ProbeRun::new(1, 0));
    assert!(sim.run_at(&site(&FUSION)).is_ok());
}

#[test]
fn added_then_err_discards_decision_after_unknown_read() {
    for hidden in ["T-READ-A", "T-READ-B"] {
        let reg = Registry::new(vec![&A, &B]);
        let mut g = board(hidden);
        let mut sim = Sim::new(&mut g, &reg, &[]);
        sim.used = 1;
        sim.probe = Some(ProbeRun::new(0, 0));
        let outcome = crate::OutcomeData::paid_sequence(vec![gain(1)], |ctx, _| {
            let _ = ctx
                .game
                .own_security_matching(ctx.registry.raw(), CardFilter::any())
                .next();
            ctx.pick_yesno_prompt(&PICK)?;
            Ok(crate::OutcomeData::Nothing)
        });
        let result = sim.resolve_and_apply(outcome, &site(&READ), |sim, ops| {
            sim.apply_sequence(ops, None, 0, 0)
        });
        let label = result.err().and_then(|e| e.0.prompt.label).map(|p| p.en);
        assert_eq!(
            label.as_deref(),
            Some("Preview paused before unknown information"),
            "a continuation's ordinary Err decision must not escape after a blocked read"
        );
        assert_eq!(sim.game.memory, 7);
        assert_eq!(sim.events.len(), 1, "retain only the paid prefix");
        assert!(
            sim.notes.is_empty(),
            "neither Nothing nor PaidForNothing is adopted"
        );
    }
}

#[test]
fn added_iterator_crosses_answer_before_first_read() {
    let reg = Registry::new(vec![&A, &B]);
    let g = board("T-READ-A");
    let answers = [Answer::Bool(true)];
    let reads = crate::state::ProbeReads::new(0, 0, 0, false);
    let ctx = Ctx::new(
        &g,
        &reg,
        Some(1),
        None,
        0,
        crate::LiveEvent::InvokedOnPlay { iid: 1 },
        When::Main,
        None,
        None,
        None,
        &answers,
        0,
    )
    .with_probe_reads(Some(&reads));
    let candidates = ctx.game.own_security_matching(&reg, CardFilter::any());
    assert!(
        !reads.stopped.get(),
        "iterator construction is not a card read"
    );
    assert!(matches!(ctx.pick_yesno_prompt(&PICK), Ok(true)));
    assert_eq!(ctx.cursor(), 1, "the hypothetical answer was consumed");
    let calls = std::cell::Cell::new(0);
    let unseen: Vec<_> = candidates.inspect(|_| calls.set(calls.get() + 1)).collect();
    assert_eq!(
        calls.get(),
        0,
        "a pre-existing iterator must consult the updated budget before yielding a secret"
    );
    assert!(unseen.is_empty());
    assert!(reads.stopped.get());
}

#[test]
fn raw_shuffle_stops_before_permutation_even_without_a_removal() {
    for faceup in [false, true] {
        let mut game = board("T-READ-A");
        for card in &mut game.players[0].security {
            card.faceup = faceup;
        }
        assert_op_boundary(crate::OpData::ShuffleSecurity { player: 0 }, game, 0);
    }
    let mut game = board("T-READ-A");
    game.players[0].deck = vec!["T-READ-A".into(), "T-READ-B".into()];
    assert_op_boundary(
        crate::OpData::MoveToHand {
            player: 0,
            zone: CardZone::Deck,
            indices: vec![],
        },
        game,
        0,
    );
}

#[test]
fn raw_shuffle_zero_or_one_card_has_no_unknown_permutation() {
    let registry = Registry::new(vec![&A, &B]);
    for faceup in [false, true] {
        for len in [0, 1] {
            let mut game = board("T-READ-A");
            game.players[0].security.truncate(len);
            for card in &mut game.players[0].security {
                card.faceup = faceup;
            }
            let rng = game.rng;
            let mut sim = Sim::new(&mut game, &registry, &[]);
            sim.used = 1;
            sim.probe = Some(ProbeRun::new(0, 0));
            assert!(
                sim.apply_sequence(
                    vec![crate::OpData::ShuffleSecurity { player: 0 }],
                    None,
                    0,
                    0
                )
                .is_ok()
            );
            assert_eq!(sim.game.rng, rng);
            assert!(sim.game.players[0].security.iter().all(|s| !s.faceup));
        }
    }
}

#[test]
fn raw_missing_hand_match_cannot_be_a_known_failure() {
    assert_op_boundary(
        crate::OpData::PlaceCardsOnDeckBottom {
            order: PlacementOrder::Choose,
            player: 0,
            cards: vec![(Zone::Hand, 0)],
        },
        board("T-READ-A"),
        1,
    );
}

#[test]
fn raw_breeding_detach_observes_owner_but_whole_move_preserves_piles() {
    let mut game = board("T-READ-A");
    let mut breeding = game.players[1].battle.pop().unwrap();
    breeding.push_facedown_bottom("T-READ-A".into());
    breeding.push_facedown_bottom("T-READ-B".into());
    game.players[1].breeding.push(breeding.clone());
    assert_op_boundary(
        crate::OpData::TrashBreedingDigimon { iid: 2 },
        game.clone(),
        0,
    );
    let registry = Registry::new(vec![&A, &B]);
    let mut live = game.clone();
    for probe in [false, true] {
        let g = if probe { &mut game } else { &mut live };
        let mut sim = Sim::new(g, &registry, &[]);
        sim.used = 1;
        if probe {
            sim.probe = Some(ProbeRun::new(0, 0));
        }
        assert!(
            sim.apply_sequence(
                vec![crate::OpData::MoveBreedingToBattle { player: 1 }],
                None,
                0,
                0
            )
            .is_ok()
        );
        assert_eq!(
            sim.game.players[1].battle[0].stored_facedown(),
            breeding.stored_facedown()
        );
        assert_eq!(
            sim.game.players[1].battle[0].facedown_digivolution(),
            breeding.facedown_digivolution()
        );
    }
    assert_eq!(
        serde_json::to_value(game).unwrap(),
        serde_json::to_value(live).unwrap()
    );
}

#[test]
fn raw_missing_egg_host_is_known_before_reading_the_deck() {
    let registry = Registry::new(vec![&A, &B]);
    let op = crate::OpData::RevealEggDeckTopUnderHost { host: 999 };
    let mut game = board("T-READ-A");
    let mut sim = Sim::new(&mut game, &registry, &[]);
    sim.used = 1;
    sim.probe = Some(ProbeRun::new(0, 0));
    assert!(sim.apply_sequence(vec![op, gain(1)], None, 0, 0).is_ok());
    assert_eq!(sim.game.memory, 7);
    assert_eq!(sim.game.players[0].egg_deck, ["T-READ-A"]);
    assert!(sim.refusals.iter().any(|r| r.reason == FailReason::Gone));
}

#[test]
fn raw_nested_shuffle_retains_the_completed_public_search() {
    let registry = Registry::new(vec![&A, &B]);
    let mut game = board("T-READ-A");
    game.players[0].security = vec![
        SecCard::up("T-READ-A".into()),
        SecCard::up("T-READ-B".into()),
        SecCard::up("T-READ-B".into()),
    ];
    let answers = [Answer::Bool(false), Answer::Indices(vec![0])];
    let mut sim = Sim::new(&mut game, &registry, &answers);
    sim.used = 1;
    sim.probe = Some(ProbeRun::new(0, 0));
    let pause = sim
        .apply_sequence(
            vec![
                gain(1),
                crate::OpData::SearchSecurityToHand {
                    player: 0,
                    any_traits: vec!["天使型".into()],
                    card_type: None,
                    prompt: PICK.clone(),
                },
                crate::OpData::ShuffleSecurity { player: 0 },
                gain(9),
            ],
            None,
            0,
            0,
        )
        .unwrap_err();
    assert_eq!(pause.0.prompt.label.as_ref().unwrap().en, PROBE_UNKNOWN.en);
    assert_eq!(sim.game.memory, 7);
    assert_eq!(sim.game.players[0].hand, ["T-READ-A", "T-READ-A"]);
    assert_eq!(
        (sim.game.players[0].security)
            .iter()
            .map(|s| (s.card.number().clone(), s.faceup))
            .collect::<Vec<_>>(),
        ([
            SecCard::up("T-READ-B".into()),
            SecCard::up("T-READ-B".into())
        ])
        .iter()
        .map(|s| (s.card.number().clone(), s.faceup))
        .collect::<Vec<_>>()
    );
    assert!(
        sim.events
            .iter()
            .any(|e| matches!(e, ClientEvent::SecurityChecked { .. }))
    );
    assert!(sim.apply_frames.is_empty());
}

#[test]
fn raw_unarmed_egg_replay_preserves_live_anchor_and_facts() {
    let registry = Registry::new(vec![&A, &B]);
    let op = crate::OpData::RevealEggDeckTopUnderHost { host: 999 };
    let mut initial = board("T-READ-A");
    initial.pending.push(PendingEffect {
        display_grant: None,
        processing: None,
        prior_position: None,
        origin: None,
        sequence: 1,
        iid: None,
        source: "T-READ-A".into(),
        effect_idx: 0,
        controller: 0,
        event: crate::LiveEvent::InvokedOnPlay { iid: 1 },
        generation: 0,
        owned_scan: false,
        added_timing: None,
        granter: None,
        granted_source: None,
        kind: PendingKind::Effect,
        anchor: Some(ZoneAnchor::at(ZoneId::EggDeck(0), 0)),
    });
    let mut outcomes = Vec::new();
    for preview in [false, true] {
        let mut game = initial.clone();
        let mut sim = Sim::new(&mut game, &registry, &[]);
        if preview {
            sim.probe = Some(ProbeRun::new(0, 0));
        }
        sim.apply_sequence(vec![op.clone()], None, 0, 0).unwrap();
        assert_eq!(sim.game.pending[0].anchor, Some(ZoneAnchor::Departed));
        outcomes.push((
            serde_json::to_value(&*sim.game).unwrap(),
            format!("{:?}", (&sim.events, &sim.refusals, &sim.notes)),
        ));
    }
    assert_eq!(outcomes[0], outcomes[1]);
}

#[test]
fn raw_shuffle_frame_preserves_live_board_and_all_facts() {
    let registry = Registry::new(vec![&A, &B]);
    for len in [0, 1, 2] {
        let mut outcomes = Vec::new();
        for framed in [false, true] {
            let mut game = board("T-READ-A");
            game.players[0].security = vec![
                SecCard::up("T-READ-A".into()),
                SecCard::up("T-READ-B".into()),
            ];
            game.players[0].security.truncate(len);
            let mut sim = Sim::new(&mut game, &registry, &[]);
            let op = crate::OpData::ShuffleSecurity { player: 0 };
            assert!(sim.post_event(&op, &OpReport::Took).is_none());
            if framed {
                sim.apply_sequence(vec![op], None, 0, 0).unwrap();
            } else {
                sim.apply_op(op, None, 0, 0).unwrap();
            }
            outcomes.push((
                serde_json::to_value(&*sim.game).unwrap(),
                format!("{:?}", (&sim.events, &sim.refusals, &sim.notes)),
            ));
        }
        assert_eq!(outcomes[0], outcomes[1]);
    }
}

#[test]
fn raw_source_peeks_stop_before_type_failure() {
    for op in [
        crate::OpData::UseOptionFree {
            player: 0,
            source: crate::OptionUseSourceData::Hand(0),
            payment: Payment::WithoutPaying,
            used_to_security: false,
            waive_color: true,
        },
        crate::OpData::PlaceOptionFromHandInBattle {
            player: 0,
            hand_index: 0,
        },
        crate::OpData::LinkCard {
            host: 1,
            source: crate::LinkCardSourceData::Hand(0),
            discount: 0,
        },
        crate::OpData::PlayHandCardToBreeding {
            player: 0,
            hand_index: 0,
            payment: Payment::WithoutPaying,
        },
    ] {
        assert_op_boundary(op, board("T-READ-A"), 1);
    }
}

#[test]
fn raw_digivolve_readers_stop_before_empty_plan() {
    let mut game = board("T-READ-A");
    game.players[0]
        .battle
        .push(Instance::new(3, vec!["T-READ-B".into()]));
    for op in [
        crate::OpData::EffectDigivolveFromHand {
            controller: 0,
            target: 1,
            hand_index: 0,
            payment: Payment::FULL,
            requirements: RequirementMode::RESPECT,
            lines: LineScope::StandardActionRoutes,
            line_cost_cap: None,
        },
        crate::OpData::AppFusionByEffect {
            player: 0,
            target: 1,
            source: AppFuseSource::Hand(0),
            link_from: 1,
        },
        crate::OpData::DnaDigivolve {
            hand_idx: 0,
            sources: [1, 3],
            then: None,
        },
    ] {
        assert_op_boundary(op, game.clone(), 1);
    }
    assert_op_boundary(
        crate::OpData::DigivolveFromSecurity {
            target: 1,
            sec_index: 0,
            payment: Payment::WithoutPaying,
        },
        game,
        0,
    );
}

#[test]
fn raw_source_known_invalid_gates_keep_live_results() {
    let registry = Registry::new(vec![&A, &B]);
    for op in [
        crate::OpData::LinkCard {
            host: 999,
            source: crate::LinkCardSourceData::Hand(0),
            discount: 0,
        },
        crate::OpData::AppFusionByEffect {
            player: 0,
            target: 999,
            source: AppFuseSource::Hand(0),
            link_from: 1,
        },
        crate::OpData::DnaDigivolve {
            hand_idx: 0,
            sources: [1, 999],
            then: None,
        },
        crate::OpData::EffectDigivolveFromHand {
            controller: 0,
            target: 999,
            hand_index: 0,
            payment: Payment::FULL,
            requirements: RequirementMode::RESPECT,
            lines: LineScope::StandardActionRoutes,
            line_cost_cap: None,
        },
        crate::OpData::PlayHandCardToBreeding {
            player: 0,
            hand_index: 0,
            payment: Payment::WithoutPaying,
        },
        crate::OpData::UseOptionFree {
            player: 0,
            source: crate::OptionUseSourceData::Hand(99),
            payment: Payment::WithoutPaying,
            used_to_security: false,
            waive_color: true,
        },
    ] {
        let mut outcomes = Vec::new();
        for preview in [false, true] {
            let mut game = board("T-READ-A");
            game.players[0]
                .breeding
                .push(Instance::new(4, vec!["T-READ-A".into()]));
            let mut sim = Sim::new(&mut game, &registry, &[]);
            sim.used = 1;
            if preview {
                sim.probe = Some(ProbeRun::new(1, 0));
            }
            sim.apply_sequence(vec![op.clone(), gain(1)], None, 0, 0)
                .unwrap();
            outcomes.push((
                serde_json::to_value(&*sim.game).unwrap(),
                format!("{:?}", (&sim.events, &sim.refusals, &sim.notes)),
            ));
        }
        assert_eq!(outcomes[0], outcomes[1], "{op:?}");
    }
}

#[test]
fn raw_option_guard_precedes_identity_callback() {
    use std::sync::atomic::{AtomicUsize, Ordering};
    static CALLS: AtomicUsize = AtomicUsize::new(0);
    static OPTION: CardDef = CardDef {
        number: "T-READ-OPTION",
        name: "T-READ-OPTION",
        card_type: CardType::Option,
        colors: &[Color::Purple],
        color_waiver: Some(|_| {
            CALLS.fetch_add(1, Ordering::SeqCst);
            false
        }),
        ..CardDef::EMPTY
    };
    let registry = Registry::new(vec![&A, &OPTION]);
    for preview in [true, false] {
        CALLS.store(0, Ordering::SeqCst);
        let mut game = board("T-READ-OPTION");
        let mut sim = Sim::new(&mut game, &registry, &[]);
        sim.used = 1;
        if preview {
            sim.probe = Some(ProbeRun::new(1, 0));
        }
        let result = sim.apply_sequence(
            vec![crate::OpData::UseOptionFree {
                player: 0,
                source: crate::OptionUseSourceData::Hand(0),
                payment: Payment::WithoutPaying,
                used_to_security: false,
                waive_color: false,
            }],
            None,
            0,
            0,
        );
        if preview {
            assert!(result.is_err());
            assert_eq!(CALLS.load(Ordering::SeqCst), 0);
        } else {
            assert!(result.is_ok());
            assert!(CALLS.load(Ordering::SeqCst) > 0);
        }
    }
}

#[test]
fn raw_xros_material_is_guarded_before_matching() {
    static XROS: CardDef = CardDef {
        number: "T-READ-XROS",
        digixros: &[XrosReq {
            materials: &[],
            cost_reduction: 1,
            distinct_numbers: false,
            distinct_names: false,
        }],
        ..A_DEF
    };
    let registry = Registry::new(vec![&A, &B, &XROS]);
    let mut game = board("T-READ-A");
    game.players[0].trash.push("T-READ-XROS".into());
    let mut sim = Sim::new(&mut game, &registry, &[]);
    sim.used = 1;
    sim.probe = Some(ProbeRun::new(1, 0));
    let pause = sim
        .apply_sequence(
            vec![
                gain(1),
                crate::OpData::DigiXrosFromTrash {
                    player: 0,
                    trash_idx: 0,
                    materials: vec![crate::XrosMaterialData::Hand(0)],
                },
                gain(9),
            ],
            None,
            0,
            0,
        )
        .unwrap_err();
    assert_eq!(pause.0.prompt.label.as_ref().unwrap().en, PROBE_UNKNOWN.en);
    assert_eq!(sim.game.memory, 7);
    assert_eq!(sim.game.players[0].hand, ["T-READ-A"]);
    assert_eq!(sim.game.players[0].trash, ["T-READ-XROS"]);
    assert!(sim.refusals.is_empty());
}

#[test]
fn raw_deck_reveal_and_blind_moves_stop_even_when_they_return_to_hidden() {
    let mut game = board("T-READ-A");
    game.players[0].deck = vec!["T-READ-A".into(), "T-READ-B".into()];
    for op in [
        crate::OpData::Draw { player: 0, n: 1 },
        crate::OpData::TrashTopDeck { player: 0, n: 1 },
        crate::OpData::BeginReveal { player: 0, n: 1 },
        crate::OpData::BeginReveal { player: 0, n: 2 },
    ] {
        assert_op_boundary(op, game.clone(), 0);
    }
    assert_op_boundary(
        crate::OpData::BlindReturnOpponentHandToDeckBottom {
            chooser: 1,
            keep: 0,
        },
        game,
        1,
    );
}

#[test]
fn raw_zero_count_option_lock_and_full_breeding_remain_known() {
    let registry = Registry::new(vec![&A, &B]);
    for op in [
        crate::OpData::Draw { player: 0, n: 0 },
        crate::OpData::TrashTopDeck { player: 0, n: 0 },
        crate::OpData::BeginReveal { player: 0, n: 0 },
        crate::OpData::HatchDigiEgg { player: 0 },
        crate::OpData::UseOptionFree {
            player: 0,
            source: crate::OptionUseSourceData::Hand(0),
            payment: Payment::WithoutPaying,
            used_to_security: false,
            waive_color: false,
        },
    ] {
        let mut outcomes = Vec::new();
        for preview in [false, true] {
            let mut game = board("T-READ-A");
            game.players[0].deck.push("T-READ-B".into());
            game.players[0]
                .breeding
                .push(Instance::new(3, vec!["T-READ-A".into()]));
            game.timed_option_locks.push(crate::state::TimedOptionLock(
                0,
                crate::DurationData::ThisTurn,
                None,
            ));
            let mut sim = Sim::new(&mut game, &registry, &[]);
            sim.used = 1;
            if preview {
                sim.probe = Some(ProbeRun::new(1, 0));
            }
            sim.apply_sequence(vec![op.clone(), gain(1)], None, 0, 0)
                .unwrap();
            outcomes.push((
                serde_json::to_value(&*sim.game).unwrap(),
                format!("{:?}", (&sim.events, &sim.refusals, &sim.notes)),
            ));
        }
        assert_eq!(outcomes[0], outcomes[1], "{op:?}");
    }
}

#[test]
fn reader_rule_preflight_stops_before_refusal_or_hand_adoption() {
    use std::sync::atomic::{AtomicUsize, Ordering};
    static IDENTITIES: AtomicUsize = AtomicUsize::new(0);
    static LOCK: CardDef = CardDef {
        number: "T-READER-LOCK",
        rules: &[RuleEffect {
            active_at: ActiveAt::Top,
            turn: TurnScope::Always,
            lock: RuleLock::TurnEndConditionOppMemory3,
            condition: Some(|ctx| {
                assert_eq!(ctx.controller, 0);
                ctx.game.own_hand().iter().any(|_| {
                    IDENTITIES.fetch_add(1, Ordering::SeqCst);
                    false
                })
            }),
        }],
        ..A_DEF
    };
    let registry = Registry::new(vec![&A, &B, &LOCK]);
    for preview in [true, false] {
        IDENTITIES.store(0, Ordering::SeqCst);
        let mut game = board("T-READ-A");
        *game.players[0].battle[0].stack_mut() = vec!["T-READER-LOCK".into()];
        let mut sim = Sim::new(&mut game, &registry, &[]);
        sim.used = 1;
        if preview {
            sim.probe = Some(ProbeRun::new(1, 0));
        }
        let result = sim.read_query(|r| r.turn_should_end());
        if preview {
            assert!(result.is_err());
            assert_eq!(IDENTITIES.load(Ordering::SeqCst), 0);
            assert!(sim.refusals.is_empty());
            assert!(sim.events.is_empty());
            assert_eq!(sim.game.players[0].hand.len(), 1);
        } else {
            assert!(result.is_ok());
            assert!(IDENTITIES.load(Ordering::SeqCst) > 0);
        }
    }
}

#[test]
fn reader_option_placeholder_is_checked_before_consume_and_payment() {
    use std::sync::atomic::{AtomicUsize, Ordering};
    static CALLBACKS: AtomicUsize = AtomicUsize::new(0);
    static OPTION: CardDef = CardDef {
        number: "T-READER-OPTION",
        card_type: CardType::Option,
        play_cost: CardNumber::new(3),
        color_waiver: Some(|ctx| {
            CALLBACKS.fetch_add(1, Ordering::SeqCst);
            ctx.game
                .own_security_matching(ctx.registry.raw(), CardFilter::any())
                .next()
                .is_some()
        }),
        ..A_DEF
    };
    let registry = Registry::new(vec![&A, &B, &OPTION]);
    let mut game = board("T-READ-A");
    game.players[0].hand = vec!["T-READER-OPTION".into()];
    let mut sim = Sim::new(&mut game, &registry, &[]);
    sim.used = 1;
    sim.probe = Some(ProbeRun::new(0, 0));
    CALLBACKS.store(0, Ordering::SeqCst);
    let result = sim.use_option_free(
        0,
        crate::OptionUseSourceData::Hand(0),
        Payment::WithoutPaying,
        false,
        false,
        0,
    );
    assert!(result.is_err());
    assert_eq!(
        CALLBACKS.load(Ordering::SeqCst),
        1,
        "known hand reaches the callback"
    );
    assert!(sim.probe.as_ref().unwrap().hidden_exit);
    assert_eq!(sim.game.players[0].hand, ["T-READER-OPTION"]);
    assert_eq!(sim.game.memory, 6);
    assert!(sim.events.is_empty() && sim.refusals.is_empty());
}

#[test]
fn xros_public_invalid_material_keeps_completed_prefix() {
    static XROS: CardDef = CardDef {
        number: "T-READ-XROS-PREFIX",
        digixros: &[XrosReq {
            materials: &[XrosMaterialSpec {
                max: 2,
                ..XrosMaterialSpec::EMPTY
            }],
            cost_reduction: 1,
            distinct_numbers: false,
            distinct_names: false,
        }],
        ..A_DEF
    };
    let registry = Registry::new(vec![&A, &B, &XROS]);
    let mut outcomes = Vec::new();
    for preview in [false, true] {
        let mut game = board("T-READ-A");
        game.players[0].battle[0]
            .stack_mut()
            .insert(0, "T-READ-B".into());
        game.players[0].trash.push("T-READ-XROS-PREFIX".into());
        let mut sim = Sim::new(&mut game, &registry, &[]);
        sim.used = 1;
        if preview {
            sim.probe = Some(ProbeRun::new(0, 0));
        }
        sim.apply_sequence(
            vec![
                gain(1),
                crate::OpData::DigiXrosFromTrash {
                    player: 0,
                    trash_idx: 0,
                    materials: vec![
                        crate::XrosMaterialData::Battle(1),
                        crate::XrosMaterialData::Battle(2),
                    ],
                },
            ],
            None,
            0,
            0,
        )
        .unwrap();
        assert!(!sim.probe.as_ref().is_some_and(|p| p.hidden_exit));
        outcomes.push((
            serde_json::to_value(&*sim.game).unwrap(),
            format!("{:?}", (&sim.events, &sim.refusals, &sim.notes)),
        ));
    }
    assert_eq!(outcomes[0], outcomes[1]);
    assert_eq!(outcomes[0].0["memory"], serde_json::json!(7));
    let mut expected = board("T-READ-A");
    expected.players[0].battle[0]
        .stack_mut()
        .insert(0, "T-READ-B".into());
    expected.players[0].trash.push("T-READ-XROS-PREFIX".into());
    expected.ensure_card_ids();
    assert_eq!(
        outcomes[0].0["players"][0]["battle"],
        serde_json::to_value(&expected.players[0].battle).unwrap()
    );
    assert_eq!(
        outcomes[0].0["players"][0]["trash"],
        serde_json::to_value(&expected.players[0].trash).unwrap()
    );
}

#[test]
fn reader_leaf_stops_before_op_report_adoption() {
    use std::sync::atomic::{AtomicUsize, Ordering};
    static IDENTITIES: AtomicUsize = AtomicUsize::new(0);
    fn hidden(c: &PersistentCtx) -> bool {
        c.game.own_hand().iter().any(|_| {
            IDENTITIES.fetch_add(1, Ordering::SeqCst);
            true
        })
    }
    static LOCK: CardDef = CardDef {
        number: "T-READER-LEAF",
        rules: &[
            RuleEffect {
                active_at: ActiveAt::Top,
                turn: TurnScope::Always,
                lock: RuleLock::MemoryGain,
                condition: Some(hidden),
            },
            RuleEffect {
                active_at: ActiveAt::Top,
                turn: TurnScope::Always,
                lock: RuleLock::NoEffectDigimonPlays,
                condition: Some(hidden),
            },
        ],
        ..A_DEF
    };
    let registry = Registry::new(vec![&A, &B, &LOCK]);
    for op in [
        crate::OpData::GainMemory {
            player: 0,
            delta: 2,
        },
        crate::OpData::GainMemoryAtEndOfTurn {
            player: 0,
            delta: -2,
        },
        crate::OpData::SetMemory {
            player: 0,
            value: 9,
        },
        crate::OpData::PlayHandCardToBreeding {
            player: 0,
            hand_index: 0,
            payment: Payment::WithoutPaying,
        },
        crate::OpData::PlayTrashCardToBreeding {
            player: 0,
            trash_index: 0,
            payment: Payment::WithoutPaying,
        },
    ] {
        let mut game = board("T-READ-A");
        // Source hand is public to chooser; rule holder's hand is unknown.
        game.players[1].hand.push("T-READ-B".into());
        *game.players[1].battle[0].stack_mut() = vec!["T-READER-LEAF".into()];
        game.players[0].trash.push("T-READ-A".into());
        game.ensure_card_ids();
        let mut expected = game.clone();
        // Q1097: scheduling the loss does not read the gain lock. Only the following gain
        // reaches the hidden guard, so the completed scheduling prefix remains.
        if let crate::OpData::GainMemoryAtEndOfTurn { player, delta } = &op {
            expected
                .pending_eot_memory
                .push(crate::state::PendingMemory {
                    player: *player,
                    delta: *delta,
                    by: Some(crate::EventEffectData {
                        display_origin: Some(crate::FieldEffectOrigin {
                            card: "T-READ-A".into(),
                            controller: Some(0),
                            effect_ref: None,
                            actor: None,
                            source_instance: None,
                            granter: None,
                            inherited: false,
                            link: false,
                            granted: false,
                            acquired: false,
                            invoked_from: None,
                            granted_by: vec![],
                        }),
                        source_iid: None,
                        source_types: Some(EffectTypeSet::of(EffectType::Digimon)),
                        effect_ref: None,
                        source: "T-READ-A".into(),
                        actor: None,
                        actor_facts: None,
                        controller: 0,
                        granter: None,
                    }),
                });
        }
        let before = serde_json::to_value(&expected).unwrap();
        let mut sim = Sim::new(&mut game, &registry, &[]);
        sim.used = 1;
        sim.probe = Some(ProbeRun::new(0, 0));
        IDENTITIES.store(0, Ordering::SeqCst);
        let result = sim.apply_sequence(
            vec![op.clone(), gain(1)],
            Some(EffectSource::effect("T-READ-A", BoxIdx::Effect(0))),
            0,
            0,
        );
        assert!(result.is_err(), "{op:?}");
        assert_eq!(IDENTITIES.load(Ordering::SeqCst), 0);
        assert_eq!(serde_json::to_value(&*sim.game).unwrap(), before, "{op:?}");
        assert!(sim.events.is_empty() && sim.refusals.is_empty() && sim.notes.is_empty());
        assert_eq!(sim.used, 1);
        assert!(sim.apply_frames.is_empty());
    }
}

#[test]
fn reader_second_price_stop_rolls_back_only_own_op() {
    static INTO: CardDef = CardDef {
        number: "T-READER-SECOND-PRICE",
        digivolve: &[DigivolveReq {
            cost: 3,
            ..DigivolveReq::EMPTY
        }],
        ..A_DEF
    };
    static LOCK: CardDef = CardDef {
        number: "T-READER-SECOND-LOCK",
        rules: &[RuleEffect {
            active_at: ActiveAt::Top,
            turn: TurnScope::Always,
            lock: RuleLock::OpponentDigivolveCostReduction,
            condition: Some(|c| {
                // Synthetic stage gate: declaration removes a selectable slot, not its count.
                c.game.runtime().raw().players[0].hand.is_empty()
                    && c.game
                        .own_security_matching(c.registry, CardFilter::any())
                        .next()
                        .is_some()
            }),
        }],
        ..A_DEF
    };
    let registry = Registry::new(vec![&A, &B, &INTO, &LOCK]);
    let mut game = board("T-READER-SECOND-PRICE");
    *game.players[1].battle[0].stack_mut() = vec!["T-READER-SECOND-LOCK".into()];
    game.players[1]
        .security
        .push(SecCard::down("T-READ-B".into()));
    let mut sim = Sim::new(&mut game, &registry, &[]);
    sim.used = 1;
    sim.probe = Some(ProbeRun::new(0, 0));
    let result = sim.apply_sequence(
        vec![
            gain(1),
            crate::OpData::EffectDigivolveFromHand {
                controller: 0,
                target: 1,
                hand_index: 0,
                payment: Payment::FULL,
                requirements: RequirementMode::RESPECT,
                lines: LineScope::StandardActionRoutes,
                line_cost_cap: None,
            },
            gain(2),
        ],
        None,
        0,
        0,
    );
    assert!(result.is_err());
    assert_eq!(sim.game.memory, 7);
    assert_eq!(sim.game.players[0].hand, ["T-READER-SECOND-PRICE"]);
    assert_eq!(sim.game.players[0].battle[0].stack(), ["T-READ-A"]);
    assert_eq!(sim.events.len(), 1);
    assert!(sim.refusals.is_empty() && sim.notes.is_empty());
}

#[test]
fn reader_direct_prices_stop_before_the_cost_is_adopted() {
    use std::sync::atomic::{AtomicUsize, Ordering};
    static CALLS: AtomicUsize = AtomicUsize::new(0);
    fn hidden(c: &PersistentCtx) -> bool {
        CALLS.fetch_add(1, Ordering::SeqCst);
        c.game
            .own_security_matching(c.registry, CardFilter::any())
            .next()
            .is_some()
    }
    static LINE: CardDef = CardDef {
        number: "T-READER-LINE",
        digivolve: &[DigivolveReq {
            cost: 3,
            ..DigivolveReq::EMPTY
        }],
        dynamic_line_cost: Some(|_, c| hidden(c).then_some(2)),
        ..A_DEF
    };
    static DYNAMIC: CardDef = CardDef {
        number: "T-READER-DYNAMIC",
        digivolve: &[DigivolveReq {
            cost: 3,
            ..DigivolveReq::EMPTY
        }],
        dynamic_digivolve_cost: Some(|c| if hidden(c) { 2 } else { 3 }),
        ..A_DEF
    };
    static CONDITIONAL: CardDef = CardDef {
        number: "T-READER-CONDITIONAL",
        conditional_digivolve_from: &[ConditionalDigivolveFrom {
            from_name: Some("T-READ-A"),
            cost: 2,
            condition: hidden,
            ..ConditionalDigivolveFrom::CONDITION
        }],
        ..A_DEF
    };
    static GRANT: CardDef = CardDef {
        number: "T-READER-GRANT",
        digivolve_grants: &[DigivolveGrant {
            active_at: ActiveAt::Top,
            turn: TurnScope::Always,
            into_name: "T-READ-B",
            into_pred: None,
            cost: 2,
            condition: hidden,
        }],
        ..A_DEF
    };
    let registry = Registry::new(vec![&A, &B, &LINE, &DYNAMIC, &CONDITIONAL, &GRANT]);
    for (into, from) in [
        (&LINE, &A),
        (&DYNAMIC, &A),
        (&CONDITIONAL, &A),
        (&B, &GRANT),
    ] {
        for preview in [true, false] {
            let mut game = board(into.number);
            *game.players[0].battle[0].stack_mut() = vec![from.number.into()];
            let mut sim = Sim::new(&mut game, &registry, &[]);
            sim.used = 1;
            if preview {
                sim.probe = Some(ProbeRun::new(0, 0));
            }
            CALLS.store(0, Ordering::SeqCst);
            let result = sim.digivolve(0, 0, 1, true);
            assert_eq!(result.is_err(), preview, "{}", into.number);
            assert!(CALLS.load(Ordering::SeqCst) > 0);
            if preview {
                assert_eq!(sim.game.players[0].hand, [into.number]);
                assert_eq!(sim.game.memory, 6);
                assert!(sim.events.is_empty() && sim.refusals.is_empty());
            } else {
                assert_eq!(
                    sim.game.players[0].battle[0].stack_top().unwrap(),
                    into.number
                );
            }
        }
    }
}

#[test]
fn reader_raw_hand_never_reaches_a_pricing_callback() {
    use std::sync::atomic::{AtomicUsize, Ordering};
    static CALLS: AtomicUsize = AtomicUsize::new(0);
    static INTO: CardDef = CardDef {
        number: "T-READER-RAW-INTO",
        digivolve: &[DigivolveReq {
            cost: 3,
            ..DigivolveReq::EMPTY
        }],
        dynamic_line_cost: Some(|_, _| {
            CALLS.fetch_add(1, Ordering::SeqCst);
            None
        }),
        ..A_DEF
    };
    let registry = Registry::new(vec![&A, &B, &INTO]);
    let game = board(INTO.number);
    for observed in [true, false] {
        let reads = crate::state::ProbeReads::new(1, 0, 0, true);
        let mut b = crate::Board::full(&game, 0);
        if observed {
            b = b.with_probe_reads(Some(&reads));
        }
        let reader = Reader::on(b, &registry);
        CALLS.store(0, Ordering::SeqCst);
        let costs = reader.digivolve_line_costs(0, 0, 1, crate::sim::LineQuery::PLAIN);
        assert_eq!(reads.stopped.get(), observed);
        assert_eq!(costs.is_empty(), observed);
        assert_eq!(CALLS.load(Ordering::SeqCst), usize::from(!observed));
    }
}

#[test]
fn reader_battle_scan_preserves_completed_attack_child() {
    use std::sync::atomic::{AtomicUsize, Ordering};
    static READS: AtomicUsize = AtomicUsize::new(0);
    static ATTACKER: CardDef = CardDef {
        battle_mods: &[BattleMod {
            active_at: ActiveAt::Top,
            turn: TurnScope::Always,
            apply: |c| {
                READS.fetch_add(1, Ordering::SeqCst);
                c.game
                    .own_security_matching(c.registry, CardFilter::any())
                    .count() as i32
            },
        }],
        effects: &[Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |_| Ok(crate::OutcomeData::Sequence(vec![gain(2)])),
            },
        )],
        ..A_DEF
    };
    static PARENT: Effect = Effect::new(
        When::OnPlay,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |c| {
                if !c.activation_gate(&PICK)? {
                    return Ok(crate::OutcomeData::Nothing);
                }
                Ok(crate::OutcomeData::Sequence(vec![
                    gain(1),
                    crate::OpData::ForceAttack {
                        attacker: c.game.test_reference(1),
                        end_of_turn: false,
                        suspend: true,
                        digimon_only: true,
                    },
                    gain(1),
                ]))
            },
        },
    );
    let registry = Registry::new(vec![&ATTACKER, &B]);
    let mut game = board("T-READ-A");
    game.players[1].battle[0].suspended = true;
    let mut actual = Sim::new(&mut game, &registry, &[]);
    assert!(actual.run_at(&site(&PARENT)).is_err());
    let scope = actual.asking_read_scope;
    drop(actual);
    let answers = [Answer::Bool(true)];
    let mut sim = Sim::new(&mut game, &registry, &answers);
    let mut probe = ProbeRun::new(0, 0);
    probe.asking_read_scope = scope;
    sim.probe = Some(probe);
    READS.store(0, Ordering::SeqCst);
    let root = site(&PARENT);
    let outcome = sim.run_at(&root).unwrap();
    let pause = sim
        .resolve_and_apply(outcome, &root, |sim, ops| {
            sim.apply_sequence(ops, None, 0, 0)
        })
        .unwrap_err();
    assert_eq!(pause.0.prompt.label.as_ref().unwrap().en, PROBE_UNKNOWN.en);
    assert_eq!(
        READS.load(Ordering::SeqCst),
        1,
        "reach the direct battle callback"
    );
    assert_eq!(
        sim.game.memory, 10,
        "keep both completed parent gains and the OnAttack child +2"
    );
    assert_eq!(
        sim.events
            .iter()
            .filter_map(|event| match event {
                ClientEvent::MemoryChanged { to } => Some(*to),
                _ => None,
            })
            .collect::<Vec<_>>(),
        vec![7, 8, 10]
    );
    assert!(sim.game.players[0].battle[0].suspended);
    assert!(sim.game.players[0].battle.iter().any(|i| i.iid == 1));
    assert!(sim.game.players[1].battle.iter().any(|i| i.iid == 2));
    assert!(
        sim.events
            .iter()
            .any(|e| matches!(e, ClientEvent::AttackDeclared { .. }))
    );
    assert!(sim.refusals.is_empty() && sim.notes.is_empty());
    assert_eq!(sim.used, 1);
    assert!(sim.apply_frames.is_empty());
}

#[test]
fn reader_play_zone_would_lock_restores_unfinished_source_removal() {
    static LOCK: CardDef = CardDef {
        number: "T-READER-PLAY-WINDOW-LOCK",
        rules: &[RuleEffect {
            active_at: ActiveAt::Top,
            turn: TurnScope::Always,
            lock: RuleLock::PlayCostReduction,
            condition: Some(|c| {
                c.game
                    .own_security_matching(c.registry, CardFilter::any())
                    .next()
                    .is_some()
            }),
        }],
        // The lock is read when a real Would reduction is accepted, not as an
        // unconditional preflight for a play with no reduction to suppress.
        effects: &[Effect::new(
            When::WouldBePlayed,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |_| {
                    Ok(crate::OutcomeData::Prevent(crate::PendingReplacementData {
                        cost_sequence: vec![],
                        replace: crate::ReplaceData::ReducePlayCost(1),
                    }))
                },
            },
        )],
        ..A_DEF
    };
    static PLAY: CardDef = CardDef {
        play_cost: CardNumber::new(3),
        ..A_DEF
    };
    let registry = Registry::new(vec![&PLAY, &B, &LOCK]);
    let mut game = board("T-READ-A");
    *game.players[0].battle[0].stack_mut() = vec![LOCK.number.into()];
    game.ensure_card_ids();
    let before = serde_json::to_value(&game).unwrap();
    let mut sim = Sim::new(&mut game, &registry, &[]);
    sim.used = 1;
    sim.probe = Some(ProbeRun::new(0, 0));
    let result = sim.apply_sequence(
        vec![
            gain(1),
            crate::OpData::PlayCardFromZone {
                player: 0,
                zone: Zone::Hand,
                index: 0,
                payment: Payment::FULL,
                trigger_on_play: true,
                enters_suspended: false,
                then_grant: None,
            },
            gain(2),
        ],
        None,
        0,
        0,
    );
    assert!(result.is_err());
    assert_eq!(sim.game.memory, 7);
    assert_eq!(
        sim.events.as_slice(),
        &[
            ClientEvent::MemoryChanged { to: 7 },
            ClientEvent::CardDeclared {
                player: 0,
                card: "T-READ-A".into(),
                from: CardZone::Hand
            },
        ]
    );
    assert!(sim.refusals.is_empty() && sim.notes.is_empty());
    sim.game.memory = 6;
    assert_eq!(serde_json::to_value(&*sim.game).unwrap(), before);
}

#[test]
fn reader_security_dp_stops_before_publishing_comparison() {
    use std::sync::atomic::{AtomicUsize, Ordering};
    static CALLS: AtomicUsize = AtomicUsize::new(0);
    static SOURCE: CardDef = CardDef {
        security_mods: &[SecurityMod {
            active_at: ActiveAt::Top,
            turn: TurnScope::Always,
            side: SecuritySide::Opponents,
            apply: |c| {
                assert_eq!(c.controller, 0);
                CALLS.fetch_add(1, Ordering::SeqCst);
                c.game
                    .own_security_matching(c.registry, CardFilter::any())
                    .count() as i32
            },
        }],
        ..A_DEF
    };
    let registry = Registry::new(vec![&SOURCE, &B]);
    let mut game = board("T-READ-B");
    game.players[1].security.push(SecCard {
        card: "T-READ-B".into(),
        faceup: true,
    });
    let mut sim = Sim::new(&mut game, &registry, &[]);
    sim.used = 1;
    sim.probe = Some(ProbeRun::new(0, 0));
    CALLS.store(0, Ordering::SeqCst);
    assert!(sim.security_check(1, 1).is_err());
    assert_eq!(CALLS.load(Ordering::SeqCst), 1);
    assert!(
        sim.game.players[1].security.is_empty(),
        "retain the known check prefix"
    );
    assert!(
        sim.events
            .iter()
            .any(|e| matches!(e, ClientEvent::SecurityChecked { .. }))
    );
    assert!(sim.game.current_security_battle.is_none());
    assert!(sim.game.current_security_battle_dp.is_none());
    assert!(sim.game.players[0].battle.iter().any(|i| i.iid == 1));
    assert!(sim.refusals.is_empty());
}

#[test]
fn reader_free_option_dynamic_price_stops_before_payment_even_when_free() {
    static OPTION: CardDef = CardDef {
        number: "T-READER-FREE-DYNAMIC",
        card_type: CardType::Option,
        play_cost: CardNumber::new(1),
        option_cost: Some(OptionCost::Everywhere(|c| {
            c.game
                .own_security_matching(c.registry, CardFilter::any())
                .count() as i32
        })),
        ..A_DEF
    };
    let registry = Registry::new(vec![&A, &B, &OPTION]);
    for payment in [Payment::FULL, Payment::WithoutPaying] {
        let mut game = board(OPTION.number);
        let mut sim = Sim::new(&mut game, &registry, &[]);
        sim.used = 1;
        sim.probe = Some(ProbeRun::new(0, 0));
        assert!(
            sim.apply_sequence(
                vec![
                    gain(1),
                    crate::OpData::UseOptionFree {
                        player: 0,
                        source: crate::OptionUseSourceData::Hand(0),
                        payment,
                        used_to_security: false,
                        waive_color: true,
                    },
                    gain(2)
                ],
                None,
                0,
                0
            )
            .is_err()
        );
        assert_eq!(sim.game.players[0].hand, [OPTION.number]);
        assert_eq!(sim.game.memory, 7);
        assert_eq!(sim.events.len(), 1);
        assert!(sim.refusals.is_empty());
    }
}

#[test]
fn reader_post_entry_lock_keeps_the_completed_play() {
    static TAMER: CardDef = CardDef {
        number: "T-READER-PUBLIC-TAMER",
        card_type: CardType::Tamer,
        ..CardDef::EMPTY
    };
    static LOCK: CardDef = CardDef {
        rules: &[RuleEffect {
            active_at: ActiveAt::Top,
            turn: TurnScope::Always,
            lock: RuleLock::OpponentTamerOnPlay,
            condition: Some(|c| {
                c.game
                    .own_security_matching(c.registry, CardFilter::any())
                    .next()
                    .is_some()
            }),
        }],
        ..A_DEF
    };
    let registry = Registry::new(vec![&LOCK, &B, &TAMER]);
    let mut game = board("T-READ-A");
    game.next_iid = 10;
    game.players[1].trash.push(TAMER.number.into());
    let mut sim = Sim::new(&mut game, &registry, &[]);
    sim.used = 1;
    sim.probe = Some(ProbeRun::new(1, 0));
    assert!(
        sim.apply_sequence(
            vec![
                crate::OpData::PlayCardFromZone {
                    player: 1,
                    zone: Zone::Trash,
                    index: 0,
                    payment: Payment::WithoutPaying,
                    trigger_on_play: true,
                    enters_suspended: false,
                    then_grant: None,
                },
                gain(2)
            ],
            None,
            1,
            0
        )
        .is_err()
    );
    assert!(sim.game.players[1].trash.is_empty());
    assert!(sim.game.players[1].battle.iter().any(|i| i.iid == 10));
    assert!(
        sim.events
            .iter()
            .any(|e| matches!(e, ClientEvent::Played { .. }))
    );
    assert_eq!(sim.game.memory, 6);
    assert!(sim.refusals.is_empty() && sim.notes.is_empty());
}

#[test]
fn ordinary_attack_reads_turn_lock_but_effect_attack_does_not() {
    use std::sync::atomic::{AtomicUsize, Ordering};
    static CALLS: AtomicUsize = AtomicUsize::new(0);
    static LOCK: CardDef = CardDef {
        rules: &[RuleEffect {
            active_at: ActiveAt::Top,
            turn: TurnScope::Always,
            lock: RuleLock::TurnEndConditionOppMemory3,
            condition: Some(|c| {
                CALLS.fetch_add(1, Ordering::SeqCst);
                c.game
                    .own_security_matching(c.registry, CardFilter::any())
                    .next()
                    .is_some()
            }),
        }],
        ..A_DEF
    };
    let registry = Registry::new(vec![&LOCK, &B]);
    for (ordinary, preview) in [(true, true), (true, false), (false, true), (false, false)] {
        let mut game = board("T-READ-A");
        let mut sim = Sim::new(&mut game, &registry, &[]);
        sim.used = 1;
        if preview {
            sim.probe = Some(ProbeRun::new(0, 0));
        }
        CALLS.store(0, Ordering::SeqCst);
        let result = if ordinary {
            // Ordinary Action legality must still observe its direct turn-end rule callback.
            (|| {
                sim.apply_sequence(vec![gain(1)], None, 0, 0)?;
                let _ =
                    sim.read_query(|reader| reader.can_attack(1, crate::AttackTargetData::Player))?;
                sim.apply_sequence(vec![gain(2)], None, 0, 0)
            })()
        } else {
            sim.apply_sequence(
                vec![
                    gain(1),
                    crate::OpData::ForceAttack {
                        attacker: 1,
                        end_of_turn: false,
                        suspend: true,
                        digimon_only: false,
                    },
                    gain(2),
                ],
                None,
                0,
                0,
            )
        };
        assert_eq!(result.is_err(), ordinary && preview);
        assert_eq!(CALLS.load(Ordering::SeqCst) > 0, ordinary);
        if !ordinary && preview {
            assert!(
                !sim.probe.as_ref().unwrap().hidden_exit,
                "an irrelevant ordinary turn-lock query must not interrupt the effect attack"
            );
        }
        if ordinary && preview {
            assert_eq!(sim.game.memory, 7);
            assert!(!sim.game.players[0].battle[0].suspended);
            assert_eq!(sim.events.len(), 1);
            assert!(sim.refusals.is_empty());
        }
    }
}

#[test]
fn cost_query_captures_pre_answer_callback_and_direct_lock() {
    use std::sync::atomic::{AtomicUsize, Ordering};
    static IDENTITIES: AtomicUsize = AtomicUsize::new(0);
    fn hidden(c: &PersistentCtx) {
        for _ in c.game.own_security_matching(c.registry, CardFilter::any()) {
            IDENTITIES.fetch_add(1, Ordering::SeqCst);
        }
    }
    const LINES: &[DigivolveReq] = &[
        DigivolveReq {
            cost: 1,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            cost: 3,
            ..DigivolveReq::EMPTY
        },
    ];
    static INTO: CardDef = CardDef {
        number: "T-QUERY-INTO",
        digivolve: LINES,
        dynamic_line_cost: Some(|_, c| {
            hidden(c);
            None
        }),
        ..A_DEF
    };
    static PUBLIC: CardDef = CardDef {
        number: "T-QUERY-PUBLIC",
        digivolve: LINES,
        ..A_DEF
    };
    static LOCK: CardDef = CardDef {
        number: "T-QUERY-LOCK",
        rules: &[RuleEffect {
            active_at: ActiveAt::Top,
            turn: TurnScope::Always,
            lock: RuleLock::OwnDigivolveWhileBreeding,
            condition: Some(|c| {
                hidden(c);
                false
            }),
        }],
        ..A_DEF
    };
    static PARENT: Effect = Effect::new(
        When::OnPlay,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![
                    gain(1),
                    crate::OpData::EffectDigivolveFromHand {
                        controller: 0,
                        hand_index: 0,
                        target: ctx.game.test_reference(1),
                        payment: Payment::FULL,
                        requirements: RequirementMode::RESPECT,
                        lines: LineScope::StandardActionRoutes,
                        line_cost_cap: None,
                    },
                    gain(2),
                ]))
            },
        },
    );
    let registry = Registry::new(vec![&A, &B, &INTO, &PUBLIC, &LOCK]);
    for (into, source) in [(&INTO, &A), (&PUBLIC, &LOCK)] {
        let mut base = board(into.number);
        *base.players[0].battle[0].stack_mut() = vec![source.number.into()];
        let mut actual_board = base.clone();
        let mut actual = Sim::new(&mut actual_board, &registry, &[]);
        let root = site(&PARENT);
        let outcome = actual.run_at(&root).unwrap();
        let ask = actual
            .resolve_and_apply(outcome, &root, |sim, ops| {
                sim.apply_sequence(ops, None, 0, 0)
            })
            .unwrap_err();
        assert!(matches!(ask.0.kind, DecisionKind::ChooseMode { .. }));
        let scope = actual.asking_read_scope.unwrap();
        for selected in [0, 1] {
            IDENTITIES.store(0, Ordering::SeqCst);
            let answers = [Answer::Number(selected)];
            let mut game = base.clone();
            let mut sim = Sim::new(&mut game, &registry, &answers);
            let mut probe = ProbeRun::new(0, 0);
            probe.asking_read_scope = Some(scope);
            sim.probe = Some(probe);
            let root = site(&PARENT);
            let outcome = sim.run_at(&root).unwrap();
            let stop = sim.resolve_and_apply(outcome, &root, |sim, ops| {
                sim.apply_sequence(ops, None, 0, 0)
            });
            assert_eq!(IDENTITIES.load(Ordering::SeqCst), 0);
            assert_eq!(sim.used, 0, "stop before adopting the candidate price");
            assert_eq!(sim.game.memory, 7);
            assert_eq!(sim.game.players[0].hand, [into.number]);
            assert!(sim.refusals.is_empty() && sim.notes.is_empty());
            assert_eq!(
                stop.unwrap_err().0.prompt.label.as_ref().unwrap().en,
                PROBE_UNKNOWN.en.as_ref()
            );
        }
    }
}

#[test]
fn reaction_menu_captures_its_own_filter_query() {
    use std::sync::atomic::{AtomicUsize, Ordering};
    static IDENTITIES: AtomicUsize = AtomicUsize::new(0);
    fn hidden(c: &Ctx) -> bool {
        c.game
            .own_security_matching(c.registry, CardFilter::any())
            .any(|_| {
                IDENTITIES.fetch_add(1, Ordering::SeqCst);
                true
            })
    }
    const REACTION: Effect = Effect::new(
        When::WouldBeDeleted,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: Some(EffectCondition::AtActivation(hidden)),
            run: |_| {
                Ok(crate::OutcomeData::Prevent(crate::PendingReplacementData {
                    cost_sequence: vec![],
                    replace: crate::ReplaceData::PreventLeave,
                }))
            },
        },
    );
    static DELETE: CardDef = CardDef {
        number: "T-QUERY-DELETE",
        effects: &[
            REACTION,
            Effect::new(
                (REACTION).timing(),
                EffectBox {
                    turn: TurnScope::Unmarked,
                    condition: None,
                    ..(REACTION).definition()
                },
            ),
        ],
        ..A_DEF
    };
    static RETURN: CardDef = CardDef {
        number: "T-QUERY-RETURN",
        effects: &[
            Effect::new(
                When::WouldLeave,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    ..(REACTION).definition()
                },
            ),
            Effect::new(
                When::WouldLeave,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    condition: None,
                    ..(REACTION).definition()
                },
            ),
        ],
        ..A_DEF
    };
    static REDIRECT: CardDef = CardDef {
        number: "T-QUERY-REDIRECT",
        effects: &[Effect::new(
            When::WouldTrashDigivolution,
            EffectBox {
                turn: TurnScope::Unmarked,
                ..(REACTION).definition()
            },
        )],
        ..A_DEF
    };
    static PUBLIC_REDIRECT: CardDef = CardDef {
        number: "T-QUERY-REDIRECT-PUBLIC",
        effects: &[Effect::new(
            When::WouldTrashDigivolution,
            EffectBox {
                turn: TurnScope::Unmarked,
                condition: None,
                ..(REACTION).definition()
            },
        )],
        ..A_DEF
    };
    const PARENT: Effect = Effect::new(
        When::OnPlay,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![
                    gain(1),
                    crate::OpData::Delete {
                        iid: ctx.game.test_reference(2),
                    },
                    gain(2),
                ]))
            },
        },
    );
    static DELETE_PARENT: Effect = PARENT;
    static RETURN_PARENT: Effect = Effect::new(
        (PARENT).timing(),
        EffectBox {
            turn: TurnScope::Unmarked,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![
                    gain(1),
                    crate::OpData::ReturnToHand {
                        iid: ctx.game.test_reference(2),
                    },
                    gain(2),
                ]))
            },
            ..(PARENT).definition()
        },
    );
    static REDIRECT_PARENT: Effect = Effect::new(
        (PARENT).timing(),
        EffectBox {
            turn: TurnScope::Unmarked,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![
                    gain(1),
                    crate::OpData::TrashBottomDigivolution {
                        iid: ctx.game.test_reference(2),
                        count: Declared::Fixed(1),
                    },
                    gain(2),
                ]))
            },
            ..(PARENT).definition()
        },
    );
    let registry = Registry::new(vec![&A, &B, &DELETE, &RETURN, &REDIRECT, &PUBLIC_REDIRECT]);
    for (parent, leaver, redirect) in [
        (&DELETE_PARENT, &DELETE, false),
        (&RETURN_PARENT, &RETURN, false),
        (&REDIRECT_PARENT, &B, true),
    ] {
        let mut base = board("T-READ-A");
        *base.players[1].battle[0].stack_mut() = vec!["T-READ-A".into(), leaver.number.into()];
        base.players[1].security = vec![SecCard::down("T-READ-B".into())];
        if redirect {
            base.players[1]
                .battle
                .push(Instance::new(3, vec![REDIRECT.number.into()]));
            base.players[1]
                .battle
                .push(Instance::new(4, vec![PUBLIC_REDIRECT.number.into()]));
        }
        let mut actual_board = base.clone();
        let mut actual = Sim::new(&mut actual_board, &registry, &[]);
        let root = site(parent);
        let outcome = actual.run_at(&root).unwrap();
        let ask = actual
            .resolve_and_apply(outcome, &root, |sim, ops| {
                sim.apply_sequence(ops, None, 0, 0)
            })
            .unwrap_err();
        assert!(
            matches!(ask.0.kind, DecisionKind::ChooseReaction { ref options } if options.len() == 2)
        );
        let scope = actual.asking_read_scope.unwrap();
        // Sim accounting: Engine currently has no ChooseReaction candidate producer.
        for selected in [0, 1] {
            IDENTITIES.store(0, Ordering::SeqCst);
            let answers = [Answer::Number(selected)];
            let mut game = base.clone();
            let mut sim = Sim::new(&mut game, &registry, &answers);
            let mut probe = ProbeRun::new(1, 0);
            probe.asking_read_scope = Some(scope);
            sim.probe = Some(probe);
            let root = site(parent);
            let outcome = sim.run_at(&root).unwrap();
            let result = sim.resolve_and_apply(outcome, &root, |sim, ops| {
                sim.apply_sequence(ops, None, 0, 0)
            });
            assert_eq!(IDENTITIES.load(Ordering::SeqCst), 0);
            assert_eq!(
                sim.used, 0,
                "a filtered placeholder never consumes the menu answer"
            );
            assert_eq!(
                sim.game.memory, 7,
                "only the parent prefix, no responder or suffix"
            );
            assert!(sim.game.players[1].battle.iter().any(|i| i.iid == 2));
            assert!(sim.refusals.is_empty() && sim.notes.is_empty());
            assert_eq!(
                result.unwrap_err().0.prompt.label.as_ref().unwrap().en,
                PROBE_UNKNOWN.en.as_ref()
            );
        }
    }
}

#[test]
fn shared_live_consumers_keep_the_real_cursor() {
    use std::sync::atomic::{AtomicUsize, Ordering};
    static IDENTITIES: AtomicUsize = AtomicUsize::new(0);
    fn hidden(c: &Ctx) {
        for _ in c.game.own_security_matching(c.registry, CardFilter::any()) {
            IDENTITIES.fetch_add(1, Ordering::SeqCst);
        }
    }
    static AUTO: CardDef = CardDef {
        number: "T-LIVE-AUTO",
        effects: &[Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: Some(EffectCondition::AtActivation(|c| {
                    hidden(c);
                    false
                })),
                run: |_| Ok(crate::OutcomeData::Nothing),
            },
        )],
        ..A_DEF
    };
    static MANDATORY: CardDef = CardDef {
        number: "T-LIVE-MANDATORY",
        effects: &[Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |c| {
                    if !c.pick_yesno_prompt(&PICK)? {
                        hidden(c);
                    }
                    Ok(crate::OutcomeData::Nothing)
                },
            },
        )],
        ..A_DEF
    };
    static COUNTER: CardDef = CardDef {
        number: "T-LIVE-COUNTER",
        effects: &[Effect::new(
            When::Counter,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |c| {
                    hidden(c);
                    Ok(crate::OutcomeData::Nothing)
                },
            },
        )],
        ..A_DEF
    };
    let registry = Registry::new(vec![&A, &B, &AUTO, &MANDATORY, &COUNTER]);
    for which in 0..3 {
        for armed in [false, true] {
            let mut game = board("T-READ-A");
            game.players[1]
                .security
                .push(SecCard::down("T-READ-B".into()));
            let pe = PendingEffect {
                display_grant: None,
                processing: None,
                prior_position: None,
                origin: None,
                sequence: 0,
                iid: Some(1),
                source: AUTO.number.into(),
                effect_idx: 0,
                controller: 0,
                event: crate::LiveEvent::InvokedOnPlay { iid: 1 },
                generation: 0,
                owned_scan: false,
                added_timing: None,
                granter: None,
                granted_source: None,
                anchor: None,
                kind: PendingKind::Effect,
            };
            if which == 1 {
                *game.players[0].battle[0].stack_mut() = vec![MANDATORY.number.into()];
                game.players[0]
                    .battle
                    .push(Instance::new(3, vec![AUTO.number.into()]));
                game.pending.push(PendingEffect {
                    display_grant: None,
                    processing: None,
                    prior_position: None,
                    origin: None,
                    source: MANDATORY.number.into(),
                    ..pe.clone()
                });
                game.pending.push(PendingEffect {
                    display_grant: None,
                    processing: None,
                    prior_position: None,
                    origin: None,
                    iid: Some(3),
                    ..pe.clone()
                });
            } else if which == 2 {
                *game.players[1].battle[0].stack_mut() = vec![COUNTER.number.into()];
            }
            let mut sim = Sim::new(&mut game, &registry, &[]);
            sim.used = 2;
            if armed {
                sim.probe = Some(ProbeRun::new(0, 1));
            }
            IDENTITIES.store(0, Ordering::SeqCst);
            let result = match which {
                0 => sim.run_effect(&pe),
                1 => sim.settle(),
                _ => sim
                    .attack(1, crate::AttackTargetData::Player, AttackFlags::NORMAL, 0)
                    .map(|_| ()),
            };
            if which == 1 {
                assert_eq!(
                    IDENTITIES.load(Ordering::SeqCst),
                    0,
                    "ordering never runs handlers"
                );
                assert_eq!(sim.used, 2);
                assert!(matches!(
                    result.unwrap_err().0.kind,
                    DecisionKind::ChoosePendingEffect { .. }
                ));
                if let Some(probe) = &sim.probe {
                    assert!(!probe.hidden_exit && !probe.stopped_before_answer);
                }
                continue;
            }
            if armed {
                assert_eq!(IDENTITIES.load(Ordering::SeqCst), 0, "consumer {which}");
                assert_eq!(sim.used, 2, "synthetic tape never changes real used");
                let p = sim.probe.as_ref().unwrap();
                assert!(p.hidden_exit && !p.stopped_before_answer);
                assert_eq!(
                    result.unwrap_err().0.prompt.label.as_ref().unwrap().en,
                    PROBE_UNKNOWN.en.as_ref()
                );
                assert!(sim.refusals.is_empty() && sim.notes.is_empty());
            } else {
                if which == 2 {
                    assert_eq!(
                        IDENTITIES.load(Ordering::SeqCst),
                        0,
                        "Counter assessment cannot read unknown slots"
                    );
                } else {
                    assert!(
                        IDENTITIES.load(Ordering::SeqCst) > 0,
                        "actual execution control {which}"
                    );
                }
                assert!(sim.probe.is_none());
            }
        }
    }
}

#[test]
fn cost_query_does_not_arm_a_completed_nested_child() {
    use std::sync::atomic::{AtomicUsize, Ordering};
    static FIRST: AtomicUsize = AtomicUsize::new(0);
    static LAST: AtomicUsize = AtomicUsize::new(0);
    const ONE: &[DigivolveReq] = &[DigivolveReq {
        cost: 1,
        ..DigivolveReq::EMPTY
    }];
    const TWO: &[DigivolveReq] = &[
        DigivolveReq {
            cost: 1,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            cost: 3,
            ..DigivolveReq::EMPTY
        },
    ];
    static EARLY: CardDef = CardDef {
        number: "T-QUERY-EARLY",
        dp: CardNumber::new(10000),
        digivolve: ONE,
        dynamic_line_cost: Some(|_, c| {
            for _ in c.game.own_security_matching(c.registry, CardFilter::any()) {
                FIRST.fetch_add(1, Ordering::SeqCst);
            }
            None
        }),
        ..A_DEF
    };
    static LATE: CardDef = CardDef {
        number: "T-QUERY-LATE",
        digivolve: TWO,
        dynamic_line_cost: Some(|_, c| {
            for _ in c.game.own_security_matching(c.registry, CardFilter::any()) {
                LAST.fetch_add(1, Ordering::SeqCst);
            }
            None
        }),
        ..A_DEF
    };
    static EARLY_PUBLIC: CardDef = CardDef {
        number: "T-QUERY-EARLY-PUBLIC",
        dp: CardNumber::new(10000),
        digivolve: ONE,
        ..A_DEF
    };
    static LATE_PUBLIC: CardDef = CardDef {
        number: "T-QUERY-LATE-PUBLIC",
        digivolve: TWO,
        ..A_DEF
    };
    static ATTACKER: CardDef = CardDef {
        number: "T-QUERY-ATTACKER",
        dp: CardNumber::new(10000),
        effects: &[Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::EffectDigivolveFromHand {
                            controller: 0,
                            hand_index: 0,
                            target: ctx.game.test_reference(1),
                            payment: Payment::FULL,
                            requirements: RequirementMode::RESPECT,
                            lines: LineScope::StandardActionRoutes,
                            line_cost_cap: None,
                        },
                    ]))
                },
            },
        )],
        ..A_DEF
    };
    static PARENT: Effect = Effect::new(
        When::OnPlay,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::ActivateEffectBox {
                        target_iid: ctx.game.test_reference(1),
                        when: When::WhenAttacking,
                        include_under: false,
                        only_bottom: false,
                        only_top_under: false,
                        invocation: crate::EffectInvocationData::default(),
                    },
                    crate::OpData::EffectDigivolveFromHand {
                        controller: 0,
                        hand_index: 0,
                        target: ctx.game.test_reference(4),
                        payment: Payment::FULL,
                        requirements: RequirementMode::RESPECT,
                        lines: LineScope::StandardActionRoutes,
                        line_cost_cap: None,
                    },
                ]))
            },
        },
    );
    let registry = Registry::new(vec![
        &A,
        &B,
        &EARLY,
        &LATE,
        &EARLY_PUBLIC,
        &LATE_PUBLIC,
        &ATTACKER,
    ]);
    for current_hidden in [false, true] {
        let (early, late) = if current_hidden {
            (&EARLY_PUBLIC, &LATE)
        } else {
            (&EARLY, &LATE_PUBLIC)
        };
        let mut base = board("T-READ-A");
        base.players[0].hand = vec![early.number.into(), late.number.into()];
        *base.players[0].battle[0].stack_mut() = vec![ATTACKER.number.into()];
        base.players[0]
            .battle
            .push(Instance::new(4, vec![A.number.into()]));
        base.players[1].battle[0].suspended = true;
        let mut actual_board = base.clone();
        let mut actual = Sim::new(&mut actual_board, &registry, &[]);
        let root = site(&PARENT);
        let outcome = actual.run_at(&root).unwrap();
        let ask = actual
            .resolve_and_apply(outcome, &root, |sim, ops| {
                sim.apply_sequence(ops, None, 0, 0)
            })
            .unwrap_err();
        assert_eq!(ask.0.prompt.intent, PickIntent::DigivolveCost);
        let scope = actual.asking_read_scope;
        FIRST.store(0, Ordering::SeqCst);
        LAST.store(0, Ordering::SeqCst);
        let answers = [Answer::Number(0)];
        let mut sim = Sim::new(&mut base, &registry, &answers);
        let mut probe = ProbeRun::new(0, 0);
        probe.asking_read_scope = scope;
        sim.probe = Some(probe);
        let root = site(&PARENT);
        let outcome = sim.run_at(&root).unwrap();
        let _ = sim.resolve_and_apply(outcome, &root, |sim, ops| {
            sim.apply_sequence(ops, None, 0, 0)
        });
        assert_eq!(
            sim.game.players[0].battle[0].stack_top().unwrap(),
            early.number,
            "the earlier child must complete on replay"
        );
        assert_eq!(sim.probe.as_ref().unwrap().hidden_exit, current_hidden);
        if current_hidden {
            assert_eq!(LAST.load(Ordering::SeqCst), 0);
            assert_eq!(sim.used, 0);
            assert_eq!(sim.game.players[0].hand, [late.number]);
        } else {
            assert!(
                FIRST.load(Ordering::SeqCst) > 0,
                "historical query stays unarmed"
            );
            assert_eq!(sim.used, 1);
            assert!(sim.game.players[0].hand.is_empty());
        }
    }
}

#[test]
fn reaction_query_excludes_the_completed_nested_child() {
    use std::sync::atomic::{AtomicUsize, Ordering};
    static EARLY_READS: AtomicUsize = AtomicUsize::new(0);
    static LATE_READS: AtomicUsize = AtomicUsize::new(0);
    const REACTION: Effect = Effect::new(
        When::WouldBeDeleted,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |_| {
                Ok(crate::OutcomeData::Prevent(crate::PendingReplacementData {
                    cost_sequence: vec![],
                    replace: crate::ReplaceData::PreventLeave,
                }))
            },
        },
    );
    static EARLY: CardDef = CardDef {
        number: "T-REACTION-EARLY",
        effects: &[Effect::new(
            (REACTION).timing(),
            EffectBox {
                turn: TurnScope::Unmarked,
                condition: Some(EffectCondition::AtActivation(|c| {
                    if c.game.turn_count() == 0 {
                        for _ in c.game.own_security_matching(c.registry, CardFilter::any()) {
                            EARLY_READS.fetch_add(1, Ordering::SeqCst);
                        }
                    }
                    true
                })),
                ..(REACTION).definition()
            },
        )],
        ..A_DEF
    };
    static LATE: CardDef = CardDef {
        number: "T-REACTION-LATE",
        effects: &[
            Effect::new(
                (REACTION).timing(),
                EffectBox {
                    turn: TurnScope::Unmarked,
                    condition: Some(EffectCondition::AtActivation(|c| {
                        if c.game.turn_count() == 1 {
                            for _ in c.game.own_security_matching(c.registry, CardFilter::any()) {
                                LATE_READS.fetch_add(1, Ordering::SeqCst);
                            }
                        }
                        true
                    })),
                    ..(REACTION).definition()
                },
            ),
            REACTION,
        ],
        ..A_DEF
    };
    static ATTACKER: CardDef = CardDef {
        number: "T-REACTION-ATTACKER",
        dp: CardNumber::new(10000),
        effects: &[Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                        iid: ctx.game.test_reference(5),
                    }]))
                },
            },
        )],
        ..A_DEF
    };
    static PARENT: Effect = Effect::new(
        When::OnPlay,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::ActivateEffectBox {
                        target_iid: ctx.game.test_reference(1),
                        when: When::WhenAttacking,
                        include_under: false,
                        only_bottom: false,
                        only_top_under: false,
                        invocation: crate::EffectInvocationData::default(),
                    },
                    crate::OpData::Suspend {
                        iid: ctx.game.test_reference(1),
                    },
                    crate::OpData::BattleByEffect {
                        attacker: ctx.game.test_reference(1),
                        target: ctx.game.test_reference(2),
                        comparison: BattleComparison::Rules,
                    },
                    crate::OpData::Delete {
                        iid: ctx.game.test_reference(3),
                    },
                ]))
            },
        },
    );
    let registry = Registry::new(vec![&A, &B, &EARLY, &LATE, &ATTACKER]);
    for current_hidden in [false, true] {
        let mut base = board("T-READ-A");
        base.turn_count = usize::from(current_hidden) as u32;
        *base.players[0].battle[0].stack_mut() = vec![ATTACKER.number.into()];
        base.players[1].battle[0].suspended = true;
        base.players[1]
            .battle
            .push(Instance::new(3, vec![LATE.number.into()]));
        base.players[1]
            .battle
            .push(Instance::new(5, vec![EARLY.number.into()]));
        base.players[1]
            .security
            .push(SecCard::down("T-READ-B".into()));
        let mut actual_board = base.clone();
        let mut actual = Sim::new(&mut actual_board, &registry, &[]);
        let root = site(&PARENT);
        let outcome = actual.run_at(&root).unwrap();
        let ask = actual
            .resolve_and_apply(outcome, &root, |sim, ops| {
                sim.apply_sequence(ops, None, 0, 0)
            })
            .unwrap_err();
        assert!(
            matches!(ask.0.kind, DecisionKind::ChooseReaction { ref options } if options.len() == 2)
        );
        let scope = actual.asking_read_scope;
        EARLY_READS.store(0, Ordering::SeqCst);
        LATE_READS.store(0, Ordering::SeqCst);
        let answers = [Answer::Number(0)];
        let mut sim = Sim::new(&mut base, &registry, &answers);
        let mut probe = ProbeRun::new(1, 0);
        probe.asking_read_scope = scope;
        sim.probe = Some(probe);
        let root = site(&PARENT);
        let outcome = sim.run_at(&root).unwrap();
        let _ = sim.resolve_and_apply(outcome, &root, |sim, ops| {
            sim.apply_sequence(ops, None, 0, 0)
        });
        assert!(sim.game.players[0].battle[0].suspended);
        assert!(
            !sim.game.players[1].battle.iter().any(|i| i.iid == 2),
            "completed battle prefix remains"
        );
        assert_eq!(sim.probe.as_ref().unwrap().hidden_exit, current_hidden);
        if current_hidden {
            assert_eq!(LATE_READS.load(Ordering::SeqCst), 0);
            assert_eq!(sim.used, 0);
        } else {
            assert!(EARLY_READS.load(Ordering::SeqCst) > 0);
            assert_eq!(sim.used, 1);
        }
    }
}

#[test]
fn reaction_query_survives_a_paid_batch_prevention_and_child_question() {
    use std::sync::atomic::{AtomicUsize, Ordering};
    static IDENTITIES: AtomicUsize = AtomicUsize::new(0);
    static COVERED: AtomicUsize = AtomicUsize::new(0);
    const REACTION: Effect = Effect::new(
        When::WouldBeDeleted,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |_| {
                Ok(crate::OutcomeData::Prevent(crate::PendingReplacementData {
                    cost_sequence: vec![],
                    replace: crate::ReplaceData::PreventLeave,
                }))
            },
        },
    );
    static SECOND: CardDef = CardDef {
        number: "T-SHIELD-SECOND",
        effects: &[
            Effect::new(
                (REACTION).timing(),
                EffectBox {
                    turn: TurnScope::Unmarked,
                    condition: Some(EffectCondition::AtActivation(|c| {
                        if c.game.turn_count() == 0
                            && c.game
                                .instance(&c.game.test_reference(4))
                                .is_some_and(|i| i.suspended())
                        {
                            for _ in c.game.own_security_matching(c.registry, CardFilter::any()) {
                                IDENTITIES.fetch_add(1, Ordering::SeqCst);
                            }
                        }
                        true
                    })),
                    ..(REACTION).definition()
                },
            ),
            REACTION,
        ],
        ..A_DEF
    };
    static SHIELD: CardDef = CardDef {
        number: "T-QUERY-SHIELD",
        effects: &[Effect::new(
            When::WouldLeaveBoard,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |c| {
                    let crate::LiveEvent::WouldLeaveBoard { members } = &c.event else {
                        return Ok(crate::OutcomeData::Nothing);
                    };
                    if !members.iter().any(|m| m.iid == c.game.test_reference(2)) {
                        return Ok(crate::OutcomeData::Nothing);
                    }
                    Ok(crate::OutcomeData::paid_sequence(
                        vec![crate::OpData::Suspend {
                            iid: c.game.test_reference(4),
                        }],
                        |c, _| {
                            COVERED.fetch_add(1, Ordering::SeqCst);
                            if c.game.turn_count() == 1 {
                                let _ = c.pick_yesno_prompt(&PICK)?;
                            }
                            Ok(crate::OutcomeData::Prevent(crate::PendingReplacementData {
                                cost_sequence: vec![],
                                replace: crate::ReplaceData::PreventLeaves {
                                    targets: vec![c.game.test_reference(2)],
                                },
                            }))
                        },
                    ))
                },
            },
        )],
        ..A_DEF
    };
    static PARENT: Effect = Effect::new(
        When::OnPlay,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![
                    gain(1),
                    crate::OpData::Simultaneous(crate::SimultaneousData::Delete {
                        targets: vec![ctx.game.test_reference(2), ctx.game.test_reference(3)],
                    }),
                    gain(2),
                ]))
            },
        },
    );
    let registry = Registry::new(vec![&A, &B, &SECOND, &SHIELD]);
    for child_question in [false, true] {
        let mut base = board("T-READ-A");
        base.turn_count = u32::from(child_question);
        base.players[1]
            .battle
            .push(Instance::new(3, vec![SECOND.number.into()]));
        base.players[1]
            .battle
            .push(Instance::new(4, vec![SHIELD.number.into()]));
        base.players[1]
            .security
            .push(SecCard::down("T-READ-B".into()));
        let mut actual_board = base.clone();
        let mut actual = Sim::new(&mut actual_board, &registry, &[Answer::Number(0)]);
        let root = site(&PARENT);
        let outcome = actual.run_at(&root).unwrap();
        let parent_id = actual.read_invocations;
        COVERED.store(0, Ordering::SeqCst);
        let ask = actual
            .resolve_and_apply(outcome, &root, |sim, ops| {
                sim.apply_sequence(ops, None, 0, 0)
            })
            .unwrap_err();
        assert!(COVERED.load(Ordering::SeqCst) > 0);
        let scope = actual.asking_read_scope.unwrap();
        if child_question {
            assert_ne!(
                scope.0, parent_id,
                "the child question owns its observation scope"
            );
            assert!(matches!(ask.0.kind, DecisionKind::YesNo));
        } else {
            assert_eq!(scope.0, parent_id);
            assert!(
                matches!(ask.0.kind, DecisionKind::ChooseReaction { ref options } if options.len() == 2)
            );
        }
        IDENTITIES.store(0, Ordering::SeqCst);
        let answers = [
            Answer::Number(0),
            if child_question {
                Answer::Bool(true)
            } else {
                Answer::Number(0)
            },
        ];
        let mut sim = Sim::new(&mut base, &registry, &answers);
        let mut probe = ProbeRun::new(1, 1);
        probe.asking_read_scope = Some(scope);
        sim.probe = Some(probe);
        let root = site(&PARENT);
        let outcome = sim.run_at(&root).unwrap();
        let result = sim.resolve_and_apply(outcome, &root, |sim, ops| {
            sim.apply_sequence(ops, None, 0, 0)
        });
        assert_eq!(IDENTITIES.load(Ordering::SeqCst), 0);
        assert_eq!(sim.used, 1 + usize::from(child_question));
        assert_eq!(sim.game.memory, 7);
        assert!(
            sim.game.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 4)
                .unwrap()
                .suspended
        );
        assert_eq!(sim.probe.as_ref().unwrap().hidden_exit, !child_question);
        assert_eq!(
            result.unwrap_err().0.prompt.label.as_ref().unwrap().en,
            if child_question {
                PROBE_EFFECT.en.as_ref()
            } else {
                PROBE_UNKNOWN.en.as_ref()
            }
        );
    }
}

#[test]
fn historical_pending_menu_neither_runs_handlers_nor_fakes_answers() {
    use std::sync::atomic::{AtomicUsize, Ordering};
    static IDENTITIES: AtomicUsize = AtomicUsize::new(0);
    static SOURCE: CardDef = CardDef {
        number: "T-FAKE-HISTORY",
        effects: &[Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |c| {
                    for _ in 0..3 {
                        let _ = c.pick_yesno_prompt(&PICK)?;
                    }
                    for _ in c.game.own_security_matching(c.registry, CardFilter::any()) {
                        IDENTITIES.fetch_add(1, Ordering::SeqCst);
                    }
                    Ok(crate::OutcomeData::Nothing)
                },
            },
        )],
        ..A_DEF
    };
    let registry = Registry::new(vec![&A, &B, &SOURCE]);
    let mut game = board("T-READ-A");
    *game.players[0].battle[0].stack_mut() = vec![SOURCE.number.into()];
    game.players[0]
        .battle
        .push(Instance::new(3, vec![SOURCE.number.into()]));
    for iid in [1, 3] {
        game.pending.push(PendingEffect {
            display_grant: None,
            processing: None,
            prior_position: None,
            origin: None,
            sequence: 0,
            iid: Some(iid),
            source: SOURCE.number.into(),
            effect_idx: 0,
            controller: 0,
            event: crate::LiveEvent::InvokedOnPlay { iid },
            generation: 0,
            owned_scan: false,
            added_timing: None,
            granter: None,
            granted_source: None,
            anchor: None,
            kind: PendingKind::Effect,
        });
    }
    IDENTITIES.store(0, Ordering::SeqCst);
    let mut sim = Sim::new(&mut game, &registry, &[]);
    sim.probe = Some(ProbeRun::new(0, 1));
    let result = sim.settle();
    assert_eq!(
        IDENTITIES.load(Ordering::SeqCst),
        0,
        "ordering no longer classifies handlers with fabricated answers"
    );
    assert_eq!(sim.used, 0);
    let probe = sim.probe.as_ref().unwrap();
    assert!(!probe.hidden_exit && !probe.stopped_before_answer);
    assert!(matches!(
        result.unwrap_err().0.kind,
        DecisionKind::ChoosePendingEffect { .. }
    ));
}

#[test]
fn reaction_collector_checks_before_zero_one_or_many_candidates() {
    use std::sync::atomic::{AtomicUsize, Ordering};
    static IDS: AtomicUsize = AtomicUsize::new(0);
    const PUBLIC: Effect = Effect::new(
        When::WouldBeDeleted,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |_| {
                Ok(crate::OutcomeData::Prevent(crate::PendingReplacementData {
                    cost_sequence: vec![gain(1)],
                    replace: crate::ReplaceData::PreventLeave,
                }))
            },
        },
    );
    const HIDDEN: Effect = Effect::new(
        (PUBLIC).timing(),
        EffectBox {
            turn: TurnScope::Unmarked,
            condition: Some(EffectCondition::AtActivation(|c| {
                for _ in c.game.own_security_matching(c.registry, CardFilter::any()) {
                    IDS.fetch_add(1, Ordering::SeqCst);
                }
                false
            })),
            ..(PUBLIC).definition()
        },
    );
    static ZERO: CardDef = CardDef {
        number: "T-REACTION-ZERO",
        effects: &[HIDDEN],
        ..A_DEF
    };
    static ONE: CardDef = CardDef {
        number: "T-REACTION-ONE",
        effects: &[HIDDEN, PUBLIC],
        ..A_DEF
    };
    static TWO: CardDef = CardDef {
        number: "T-REACTION-TWO",
        effects: &[HIDDEN, PUBLIC, PUBLIC],
        ..A_DEF
    };
    let registry = Registry::new(vec![&A, &B, &ZERO, &ONE, &TWO]);
    for source in [&ZERO, &ONE, &TWO] {
        for preview in [false, true] {
            let mut game = board("T-READ-A");
            *game.players[1].battle[0].stack_mut() = vec![source.number.into()];
            game.players[1]
                .security
                .push(SecCard::down(B.number.into()));
            let mut sim = Sim::new(&mut game, &registry, &[]);
            sim.used = 2;
            if preview {
                sim.probe = Some(ProbeRun::new(1, 1));
            }
            IDS.store(0, Ordering::SeqCst);
            let result = sim.apply_sequence(
                vec![gain(1), crate::OpData::Delete { iid: 2 }, gain(2)],
                None,
                0,
                0,
            );
            if preview {
                assert_eq!(IDS.load(Ordering::SeqCst), 0, "{}", source.number);
                assert_eq!(sim.used, 2);
                assert_eq!(sim.game.memory, 7);
                assert!(sim.game.players[1].battle.iter().any(|i| i.iid == 2));
                assert!(sim.refusals.is_empty() && sim.notes.is_empty());
                assert_eq!(
                    result.unwrap_err().0.prompt.label.as_ref().unwrap().en,
                    PROBE_UNKNOWN.en
                );
            } else {
                if source.number == ZERO.number {
                    // A sole candidate is executed serially and checks its real condition.
                    assert!(IDS.load(Ordering::SeqCst) > 0);
                    assert!(result.is_ok());
                } else {
                    assert_eq!(
                        IDS.load(Ordering::SeqCst),
                        0,
                        "unknown remains a menu candidate without reading its slots"
                    );
                    assert!(matches!(
                        result.unwrap_err().0.kind,
                        DecisionKind::ChooseReaction { ref options } if options.len() == source.effects.len()
                    ));
                }
            }
        }
    }
}

#[test]
fn row_shallow_uses_the_chooser_before_adopting_nothing() {
    use std::sync::atomic::{AtomicUsize, Ordering};
    static IDS: AtomicUsize = AtomicUsize::new(0);
    static SOURCE: CardDef = CardDef {
        number: "T-ROW-SHALLOW",
        effects: &[Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |c| {
                    for _ in c.game.own_hand() {
                        IDS.fetch_add(1, Ordering::SeqCst);
                    }
                    Ok(crate::OutcomeData::Nothing)
                },
            },
        )],
        ..A_DEF
    };
    let registry = Registry::new(vec![&A, &B, &SOURCE]);
    let mut game = board("T-READ-A");
    *game.players[1].battle[0].stack_mut() = vec![SOURCE.number.into()];
    game.players[1].hand.push(A.number.into());
    let pe = PendingEffect {
        display_grant: None,
        processing: None,
        prior_position: None,
        origin: None,
        sequence: 0,
        iid: Some(2),
        source: SOURCE.number.into(),
        effect_idx: 0,
        controller: 1,
        event: crate::LiveEvent::InvokedOnPlay { iid: 2 },
        generation: 0,
        owned_scan: false,
        added_timing: None,
        granter: None,
        granted_source: None,
        anchor: None,
        kind: PendingKind::Effect,
    };
    game.pending.push(pe.clone());
    let sim = Sim::new(&mut game, &registry, &[]);
    IDS.store(0, Ordering::SeqCst);
    let reason = sim.probe_row_no_effect(0, &pe, 0);
    assert_eq!(IDS.load(Ordering::SeqCst), 0);
    assert_eq!(reason, None);
    assert!(sim.probe.is_none());
    IDS.store(0, Ordering::SeqCst);
    assert_eq!(
        sim.probe_row_no_effect(0, &pe, 1),
        Some(NoEffectReason::ResolvesToNothing)
    );
    assert_eq!(
        IDS.load(Ordering::SeqCst),
        1,
        "the actual chooser knows their own hand"
    );
}

#[test]
fn row_deep_stops_unknown_attack_tail_but_keeps_paid_body() {
    use std::sync::atomic::{AtomicUsize, Ordering};
    static AFTER: AtomicUsize = AtomicUsize::new(0);
    static SOURCE: CardDef = CardDef {
        number: "T-ROW-DEEP",
        effects: &[Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::paid_sequence(
                        vec![crate::OpData::ForceAttack {
                            attacker: ctx.game.test_reference(1),
                            end_of_turn: false,
                            suspend: true,
                            digimon_only: false,
                        }],
                        |_, _| {
                            AFTER.fetch_add(1, Ordering::SeqCst);
                            Ok(crate::OutcomeData::Nothing)
                        },
                    ))
                },
            },
        )],
        ..A_DEF
    };
    let registry = Registry::new(vec![&A, &B, &SOURCE]);
    for public in [false, true] {
        let mut game = board("T-READ-A");
        *game.players[0].battle[0].stack_mut() = vec![SOURCE.number.into()];
        game.players[1].battle.clear();
        game.players[1].security = vec![SecCard {
            card: B.number.into(),
            faceup: public,
        }];
        let pe = PendingEffect {
            display_grant: None,
            processing: None,
            prior_position: None,
            origin: None,
            sequence: 0,
            iid: Some(1),
            source: SOURCE.number.into(),
            effect_idx: 0,
            controller: 0,
            event: crate::LiveEvent::InvokedOnPlay { iid: 1 },
            generation: 0,
            owned_scan: false,
            added_timing: None,
            granter: None,
            granted_source: None,
            anchor: None,
            kind: PendingKind::Effect,
        };
        game.pending.push(pe.clone());
        let sim = Sim::new(&mut game, &registry, &[]);
        AFTER.store(0, Ordering::SeqCst);
        let reason = sim.probe_row_no_effect(0, &pe, 0);
        assert_eq!(
            AFTER.load(Ordering::SeqCst),
            1,
            "the attack declaration paid the cost before security is read"
        );
        assert_eq!(
            reason,
            Some(NoEffectReason::PaidForNothing),
            "a completed known Paid note survives a later unknown attack tail"
        );
        let mut draft = game.clone();
        draft.pending.clear();
        let mut probe = Sim::new(&mut draft, &registry, &[]);
        let mut run = ProbeRun::new(0, 0);
        run.deep = true;
        probe.probe = Some(run);
        let _ = probe.run_effect(&pe);
        assert_eq!(probe.probe.as_ref().unwrap().hidden_exit, !public);
        assert_eq!(probe.game.players[1].security.len(), usize::from(!public));
    }
}

#[test]
fn row_deep_finishes_selected_root_and_parks_old_siblings() {
    use std::sync::atomic::{AtomicUsize, Ordering};
    static CHILDREN: AtomicUsize = AtomicUsize::new(0);
    static SIBLINGS: AtomicUsize = AtomicUsize::new(0);
    static SOURCE: CardDef = CardDef {
        number: "T-ROW-ROOT",
        effects: &[Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::paid_sequence(
                        vec![crate::OpData::Suspend {
                            iid: ctx.game.test_reference(1),
                        }],
                        |_, _| Ok(crate::OutcomeData::Nothing),
                    ))
                },
            },
        )],
        ..A_DEF
    };
    static CHILD: CardDef = CardDef {
        number: "T-ROW-CHILD",
        effects: &[Effect::new(
            When::WhenSuspended,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |_| {
                    CHILDREN.fetch_add(1, Ordering::SeqCst);
                    Ok(crate::OutcomeData::Sequence(vec![gain(1)]))
                },
            },
        )],
        ..A_DEF
    };
    static SIBLING: CardDef = CardDef {
        number: "T-ROW-SIBLING",
        effects: &[Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |_| {
                    SIBLINGS.fetch_add(1, Ordering::SeqCst);
                    Ok(crate::OutcomeData::Sequence(vec![gain(1)]))
                },
            },
        )],
        ..A_DEF
    };
    let registry = Registry::new(vec![&A, &B, &SOURCE, &CHILD, &SIBLING]);
    for children in [1, 2] {
        let mut game = board("T-READ-A");
        *game.players[0].battle[0].stack_mut() = vec![SOURCE.number.into()];
        game.players[0]
            .battle
            .push(Instance::new(5, vec![SIBLING.number.into()]));
        for n in 0..children {
            game.players[0]
                .battle
                .push(Instance::new(3 + n, vec![CHILD.number.into()]));
        }
        let pe = PendingEffect {
            display_grant: None,
            processing: None,
            prior_position: None,
            origin: None,
            sequence: 1,
            iid: Some(1),
            source: SOURCE.number.into(),
            effect_idx: 0,
            controller: 0,
            event: crate::LiveEvent::InvokedOnPlay { iid: 1 },
            generation: 0,
            owned_scan: false,
            added_timing: None,
            granter: None,
            granted_source: None,
            anchor: None,
            kind: PendingKind::Effect,
        };
        game.pending.push(pe.clone());
        game.pending.push(PendingEffect {
            display_grant: None,
            processing: None,
            prior_position: None,
            origin: None,
            sequence: 2,
            iid: Some(5),
            source: SIBLING.number.into(),
            ..pe.clone()
        });
        game.next_pending_sequence = 2;
        game.ensure_card_ids();
        let before = serde_json::to_value(&game).unwrap();
        let sim = Sim::new(&mut game, &registry, &[]);
        CHILDREN.store(0, Ordering::SeqCst);
        SIBLINGS.store(0, Ordering::SeqCst);
        let reason = sim.probe_row_no_effect(0, &pe, 0);
        assert_eq!(SIBLINGS.load(Ordering::SeqCst), 0);
        assert_eq!(serde_json::to_value(&*sim.game).unwrap(), before);
        if children == 1 {
            assert!(
                CHILDREN.load(Ordering::SeqCst) > 0,
                "complete this row's causal child"
            );
            assert_eq!(reason, Some(NoEffectReason::PaidForNothing));
        } else {
            assert_eq!(
                CHILDREN.load(Ordering::SeqCst),
                0,
                "never choose a causal order"
            );
            assert_eq!(
                reason, None,
                "ordering silence wins over the already completed note"
            );
        }
    }
}

#[test]
fn rows_hide_unknown_verdicts_and_keep_other_public_rows() {
    use std::sync::atomic::{AtomicUsize, Ordering};
    static IDS: AtomicUsize = AtomicUsize::new(0);
    fn hidden(c: &Ctx) {
        for _ in c.game.own_security_matching(c.registry, CardFilter::any()) {
            IDS.fetch_add(1, Ordering::SeqCst);
        }
    }
    static SOURCE: CardDef = CardDef {
        number: "T-ROW-VERDICTS",
        effects: &[Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: Some(EffectCondition::AtActivation(|c| {
                    if c.game.turn_count() == 0 {
                        hidden(c);
                        false
                    } else {
                        true
                    }
                })),
                run: |c| {
                    if !c.activation_gate(&PICK)? {
                        return Ok(crate::OutcomeData::Nothing);
                    }
                    hidden(c);
                    if c.game.turn_count() == 2 {
                        c.pick_yesno_prompt(&PICK)?;
                    }
                    Ok(crate::OutcomeData::Nothing)
                },
            },
        )],
        ..A_DEF
    };
    static PUBLIC: CardDef = CardDef {
        number: "T-ROW-PUBLIC",
        effects: &[Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |c| {
                    c.activation_gate(&PICK)?;
                    Ok(crate::OutcomeData::Nothing)
                },
            },
        )],
        ..A_DEF
    };
    let registry = Registry::new(vec![&A, &B, &SOURCE, &PUBLIC]);
    for shape in 0..3 {
        for public in [false, true] {
            let mut game = board(A.number);
            game.turn_count = shape;
            *game.players[0].battle[0].stack_mut() = vec![SOURCE.number.into()];
            game.players[0]
                .battle
                .push(Instance::new(3, vec![PUBLIC.number.into()]));
            for sec in &mut game.players[0].security {
                sec.faceup = public;
            }
            let pe = PendingEffect {
                display_grant: None,
                processing: None,
                prior_position: None,
                origin: None,
                sequence: 1,
                iid: Some(1),
                source: SOURCE.number.into(),
                effect_idx: 0,
                controller: 0,
                event: crate::LiveEvent::InvokedOnPlay { iid: 1 },
                generation: 0,
                owned_scan: false,
                added_timing: None,
                granter: None,
                granted_source: None,
                anchor: None,
                kind: PendingKind::Effect,
            };
            let other = PendingEffect {
                display_grant: None,
                processing: None,
                prior_position: None,
                origin: None,
                sequence: 2,
                iid: Some(3),
                source: PUBLIC.number.into(),
                ..pe.clone()
            };
            game.pending = vec![pe.clone(), other.clone()];
            let sim = Sim::new(&mut game, &registry, &[]);
            IDS.store(0, Ordering::SeqCst);
            let reason = sim.probe_row_no_effect(0, &pe, 0);
            assert_eq!(IDS.load(Ordering::SeqCst), if public { 2 } else { 0 });
            assert_eq!(
                reason,
                (public && shape != 2).then_some(NoEffectReason::ResolvesToNothing)
            );
            assert_eq!(
                sim.probe_row_no_effect(1, &other, 0),
                Some(NoEffectReason::ResolvesToNothing)
            );
            assert!(sim.probe.is_none());
        }
    }
}

#[test]
fn row_deep_continuation_poison_never_becomes_paid_note() {
    use std::sync::atomic::{AtomicUsize, Ordering};
    static IDS: AtomicUsize = AtomicUsize::new(0);
    static SOURCE: CardDef = CardDef {
        number: "T-ROW-CONTINUATION",
        effects: &[Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |_| {
                    Ok(crate::OutcomeData::paid_sequence(vec![gain(1)], |c, _| {
                        for _ in c.game.own_security_matching(c.registry, CardFilter::any()) {
                            IDS.fetch_add(1, Ordering::SeqCst);
                        }
                        if c.game.turn_count() == 1 {
                            c.pick_yesno_prompt(&PICK)?;
                        }
                        Ok(crate::OutcomeData::Nothing)
                    }))
                },
            },
        )],
        ..A_DEF
    };
    let registry = Registry::new(vec![&A, &B, &SOURCE]);
    for shape in 0..2 {
        for public in [false, true] {
            let mut game = board(A.number);
            game.turn_count = shape;
            *game.players[0].battle[0].stack_mut() = vec![SOURCE.number.into()];
            for sec in &mut game.players[0].security {
                sec.faceup = public;
            }
            let pe = PendingEffect {
                display_grant: None,
                processing: None,
                prior_position: None,
                origin: None,
                sequence: 1,
                iid: Some(1),
                source: SOURCE.number.into(),
                effect_idx: 0,
                controller: 0,
                event: crate::LiveEvent::InvokedOnPlay { iid: 1 },
                generation: 0,
                owned_scan: false,
                added_timing: None,
                granter: None,
                granted_source: None,
                anchor: None,
                kind: PendingKind::Effect,
            };
            game.pending = vec![pe.clone()];
            game.next_pending_sequence = 1;
            game.ensure_card_ids();
            let before = serde_json::to_value(&game).unwrap();
            let sim = Sim::new(&mut game, &registry, &[]);
            IDS.store(0, Ordering::SeqCst);
            let reason = sim.probe_row_no_effect(0, &pe, 0);
            assert_eq!(IDS.load(Ordering::SeqCst), if public { 2 } else { 0 });
            assert_eq!(
                reason,
                (public && shape == 0).then_some(NoEffectReason::PaidForNothing)
            );
            assert_eq!(serde_json::to_value(&*sim.game).unwrap(), before);
        }
    }
}

#[test]
fn row_keeps_completed_paid_note_before_unknown_child() {
    use std::sync::atomic::{AtomicUsize, Ordering};
    static IDS: AtomicUsize = AtomicUsize::new(0);
    static SOURCE: CardDef = CardDef {
        number: "T-ROW-PREFIX",
        effects: &[Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::paid_sequence(
                        vec![crate::OpData::Suspend {
                            iid: ctx.game.test_reference(1),
                        }],
                        |_, _| Ok(crate::OutcomeData::Nothing),
                    ))
                },
            },
        )],
        ..A_DEF
    };
    static CHILD: CardDef = CardDef {
        number: "T-ROW-UNKNOWN-CHILD",
        effects: &[Effect::new(
            When::WhenSuspended,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |c| {
                    for _ in c.game.own_security_matching(c.registry, CardFilter::any()) {
                        IDS.fetch_add(1, Ordering::SeqCst);
                    }
                    Ok(crate::OutcomeData::Nothing)
                },
            },
        )],
        ..A_DEF
    };
    let registry = Registry::new(vec![&A, &B, &SOURCE, &CHILD]);
    let mut game = board(A.number);
    *game.players[0].battle[0].stack_mut() = vec![SOURCE.number.into()];
    game.players[0]
        .battle
        .push(Instance::new(3, vec![CHILD.number.into()]));
    let pe = PendingEffect {
        display_grant: None,
        processing: None,
        prior_position: None,
        origin: None,
        sequence: 1,
        iid: Some(1),
        source: SOURCE.number.into(),
        effect_idx: 0,
        controller: 0,
        event: crate::LiveEvent::InvokedOnPlay { iid: 1 },
        generation: 0,
        owned_scan: false,
        added_timing: None,
        granter: None,
        granted_source: None,
        anchor: None,
        kind: PendingKind::Effect,
    };
    game.pending = vec![pe.clone()];
    game.next_pending_sequence = 1;
    game.ensure_card_ids();
    let before = serde_json::to_value(&game).unwrap();
    let sim = Sim::new(&mut game, &registry, &[]);
    IDS.store(0, Ordering::SeqCst);
    assert_eq!(
        sim.probe_row_no_effect(0, &pe, 0),
        Some(NoEffectReason::PaidForNothing)
    );
    assert_eq!(IDS.load(Ordering::SeqCst), 0);
    assert_eq!(serde_json::to_value(&*sim.game).unwrap(), before);
}

#[test]
fn private_top_look_stops_before_hidden_identity() {
    for hidden in ["T-READ-A", "T-READ-B"] {
        for zone in [CardZone::Deck, CardZone::EggDeck, CardZone::Security] {
            let mut game = board(hidden);
            game.players[0].deck = vec![hidden.into()];
            assert_op_boundary(
                crate::OpData::InspectOwnTop {
                    zone,
                    prompt: PICK.clone(),
                },
                game,
                0,
            );
        }
        assert_op_boundary(
            crate::OpData::RevealSecurityCard {
                player: 0,
                index: 1,
            },
            board(hidden),
            0,
        );
        let mut hand_game = board(hidden);
        hand_game.players[0].hand = vec![hidden.into()];
        assert_op_boundary(
            crate::OpData::RevealHandCard {
                player: 0,
                index: 0,
            },
            hand_game,
            1,
        );

        // The owner already knows this hand; publishing it must not pause their preview.
        let registry = Registry::new(vec![&A, &B]);
        let mut game = board(hidden);
        game.ensure_card_ids();
        let hand = game.players[0].hand.clone();
        let mut sim = Sim::new(&mut game, &registry, &[]);
        sim.used = 1;
        sim.probe = Some(ProbeRun::new(0, 0));
        let applied = sim
            .apply_sequence(
                vec![crate::OpData::RevealHandCard {
                    player: 0,
                    index: 0,
                }],
                None,
                0,
                0,
            )
            .unwrap();
        assert!(applied.took_effect(0));
        assert_eq!(sim.game.players[0].hand, hand);
        assert!(matches!(sim.events.as_slice(),
            [ClientEvent::Revealed { player: 0, cards }] if cards == &hand));
    }
}

#[test]
fn owned_hand_reveal_stops_before_unknown_content_but_owner_can_pay_and_route() {
    for hidden in [A.number, B.number] {
        assert_op_boundary(
            crate::OpData::BeginHandReveal {
                player: 0,
                index: 0,
            },
            board(hidden),
            1,
        );
        let registry = Registry::new(vec![&A, &B]);
        let mut game = board(hidden);
        let mut sim = Sim::new(&mut game, &registry, &[]);
        sim.used = 1;
        sim.probe = Some(ProbeRun::new(0, 0));
        let paid = sim
            .apply_sequence(
                vec![crate::OpData::BeginHandReveal {
                    player: 0,
                    index: 0,
                }],
                None,
                0,
                0,
            )
            .unwrap();
        assert!(paid.cost_paid());
        let card = paid.revealed_hand_card(0).unwrap();
        assert!(sim.game.players[0].hand.is_empty());
        assert_eq!(sim.game.hand_count(0), 1);
        assert!(matches!(sim.events.as_slice(),
            [ClientEvent::Revealed { player: 0, cards }] if cards == &[hidden]));
        let placed = sim
            .apply_sequence(
                vec![crate::OpData::PlaceRevealedHandOnSecurity { card }],
                None,
                0,
                0,
            )
            .unwrap();
        assert!(placed.took_effect(0));
        assert_eq!(sim.game.players[0].security.last().unwrap().card, hidden);
        assert!(sim.game.owned_reveals.is_empty());
    }
}

#[test]
fn private_top_look_does_not_read_hidden_bottom_or_move_cards() {
    let registry = Registry::new(vec![&A, &B]);
    let mut game = board("T-READ-A");
    game.players[0].security[1] = SecCard::up("T-READ-B".into());
    game.ensure_card_ids();
    let before = game.players[0].security.clone();
    let answers = [Answer::Bool(false), Answer::Indices(vec![])];
    let mut sim = Sim::new(&mut game, &registry, &answers);
    sim.used = 1;
    sim.probe = Some(ProbeRun::new(0, 0));
    sim.apply_sequence(
        vec![
            crate::OpData::InspectOwnTop {
                zone: CardZone::Security,
                prompt: PICK.clone(),
            },
            gain(1),
        ],
        None,
        0,
        0,
    )
    .unwrap();
    assert_eq!(sim.used, 2);
    assert_eq!(sim.game.players[0].security, before);
    assert_eq!(sim.game.memory, 7);
    assert_eq!(
        sim.events.len(),
        2,
        "the count-only inspection followed by memory gain"
    );
    assert!(
        matches!(&sim.events[0], ClientEvent::CardsInspected { cards, .. } if cards == &vec![None])
    );
}

#[test]
fn empty_private_top_look_needs_no_answer() {
    let registry = Registry::new(vec![&A, &B]);
    for zone in [CardZone::Deck, CardZone::EggDeck, CardZone::Security] {
        let mut game = Game::new();
        let mut sim = Sim::new(&mut game, &registry, &[]);
        sim.apply_sequence(
            vec![crate::OpData::InspectOwnTop {
                zone,
                prompt: PICK.clone(),
            }],
            None,
            0,
            0,
        )
        .unwrap();
        assert_eq!(sim.used, 0);
        assert!(sim.events.is_empty());
    }
}

#[test]
fn private_egg_top_ack_keeps_cards_hidden_and_in_place() {
    let registry = Registry::new(vec![&A, &B]);
    for hidden in [A.number, B.number] {
        let mut game = board(hidden);
        game.players[0].egg_deck.insert(0, A.number.into());
        game.ensure_card_ids();
        game.next_iid = 3;
        let before = game.players[0].egg_deck.clone();
        let mut sim = Sim::new(&mut game, &registry, &[]);
        let decision = sim
            .inspect_own_top(CardZone::EggDeck, &PICK, 0, None)
            .unwrap_err()
            .0;
        assert_eq!(decision.chooser, 0);
        assert!(
            matches!(decision.kind, DecisionKind::ChooseCards { min: 0, max: 0, ref options, .. } if options.is_empty())
        );
        let inspection = decision.prompt.inspection.unwrap();
        assert_eq!(inspection.zone, CardZone::EggDeck);
        assert_eq!(inspection.cards.len(), 1);
        assert_eq!(inspection.cards[0].card, hidden);
        assert_eq!(sim.game.players[0].egg_deck, before);
        assert!(
            sim.events.iter().all(|event| matches!(event, ClientEvent::CardsInspected { cards, .. } if cards == &vec![None])),
            "looking records a count without publicly revealing the egg"
        );
        drop(sim);
        let answers = [Answer::Indices(vec![])];
        let mut sim = Sim::new(&mut game, &registry, &answers);
        let applied = sim
            .apply_sequence(
                vec![
                    crate::OpData::InspectOwnTop {
                        zone: CardZone::EggDeck,
                        prompt: PICK.clone(),
                    },
                    gain(1),
                ],
                None,
                0,
                0,
            )
            .unwrap();
        assert!(applied.took_effect(0));
        assert_eq!(sim.used, 1);
        assert_eq!(sim.game.players[0].egg_deck, before);
        assert_eq!(sim.game.memory, 7);
        assert_eq!(
            sim.events.len(),
            2,
            "the count-only inspection followed by memory gain"
        );
        assert!(
            matches!(&sim.events[0], ClientEvent::CardsInspected { cards, .. } if cards == &vec![None])
        );
        let egg = applied.inspected_egg(0).expect("inspection receipt");
        assert_eq!(egg.current_top(sim.game, 0).unwrap().number(), hidden);
        let mut next_action = sim.game.clone();
        let mut later = Sim::new(&mut next_action, &registry, &[]);
        let stale = later
            .apply_sequence(
                vec![Op::PlaceEggDeckTopAsTopDigivolution {
                    host: 1,
                    egg: egg.clone(),
                }],
                None,
                0,
                0,
            )
            .unwrap();
        assert!(!stale.took_effect(0));
        assert_eq!(later.game.players[0].egg_deck, before);
        let hatched = sim
            .apply_sequence(vec![Op::HatchDigiEgg { player: 0 }], None, 0, 0)
            .unwrap();
        assert!(hatched.took_effect(0));
        let stale = sim
            .apply_sequence(
                vec![Op::PlaceEggDeckTopAsTopDigivolution { host: 1, egg }],
                None,
                0,
                0,
            )
            .unwrap();
        assert!(!stale.took_effect(0));
        assert_eq!(sim.game.players[0].egg_deck, before[..1]);
        assert_eq!(sim.game.players[0].battle[0].stack.len(), 1);
    }
}

#[test]
fn deletion_facts_unknown_retains_only_the_completed_public_prefix() {
    static TARGET: CardDef = CardDef {
        number: "T-DELETE-FACT-TARGET",
        play_cost: CardNumber::new(2),
        persistent: &[Persistent {
            active_at: ActiveAt::Top,
            scope: Scope::This,
            turn: TurnScope::Always,
            apply: PersistentApply::DpAndKeyword(|ctx| {
                vec![Modifier::PlayCost(
                    if ctx.game.own_hand().first().is_some_and(|c| c == A.number) {
                        1
                    } else {
                        2
                    },
                )]
            }),
        }],
        ..A_DEF
    };
    fn outcome(op: Op) -> Outcome {
        crate::OutcomeData::then_sequence(vec![gain(1), op], |_, applied| {
            let Some(cost) = applied.deleted_play_cost(2).raw() else {
                return Ok(crate::OutcomeData::Sequence(vec![gain(8)]));
            };
            Ok(crate::OutcomeData::Sequence(vec![gain(cost)]))
        })
    }
    static ACTOR: CardDef = CardDef {
        number: "T-DELETE-FACT-ACTOR",
        card_type: CardType::Tamer,
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(
                        ctx.test_expose_outcome(outcome(crate::OpData::DeleteWithFacts {
                            iid: 2,
                            read: DeletedFactKind::PlayCost,
                        })),
                    )
                },
            },
        )],
        ..CardDef::EMPTY
    };
    let registry = Registry::new(vec![&A, &B, &TARGET, &ACTOR]);
    for (hidden, cost) in [(A.number, 3), (B.number, 4)] {
        let mut game = Game::new();
        game.phase = Phase::Main;
        game.turn_count = 3;
        game.next_iid = 10;
        game.players[0]
            .battle
            .push(Instance::new(1, vec![ACTOR.number.into()]));
        game.players[1]
            .battle
            .push(Instance::new(2, vec![TARGET.number.into()]));
        game.players[1].hand.push(hidden.into());
        game.ensure_card_ids();
        let before = serde_json::to_value(&game).unwrap();
        let mut preview = game.clone();
        let mut sim = Sim::new(&mut preview, &registry, &[]);
        sim.used = 1;
        sim.probe = Some(ProbeRun::new(0, 0));
        let result = sim.resolve_and_apply(
            outcome(crate::OpData::DeleteWithFacts {
                iid: 2,
                read: DeletedFactKind::PlayCost,
            }),
            &site(&READ),
            |sim, ops| sim.apply_sequence(ops, None, 0, 0),
        );
        assert_eq!(
            result.unwrap_err().0.prompt.label.as_ref().unwrap().en,
            PROBE_UNKNOWN.en
        );
        assert!(sim.probe.as_ref().unwrap().hidden_exit);
        assert_eq!(sim.game.memory, 1);
        assert_eq!(
            sim.events.len(),
            1,
            "no deletion event or continuation benefit"
        );
        assert!(matches!(sim.events[0], ClientEvent::MemoryChanged { .. }));
        assert!(sim.refusals.is_empty() && sim.notes.is_empty());
        assert!(sim.apply_frames.is_empty());
        sim.game.memory = 0;
        assert_eq!(serde_json::to_value(&*sim.game).unwrap(), before);

        // This synthetic boundary control is not evidence about a real card's hidden information.
        let mut engine = Engine::new(game.clone(), &registry);
        assert_eq!(
            engine.act(Action::ActivateMain { iid: 1 }),
            StepResult::Idle
        );
        assert_eq!(engine.committed().memory, 1 + cost);
        assert!(engine.committed().players[1].battle.is_empty());
        assert_eq!(
            engine.committed().players[1].trash,
            vec![TARGET.number.to_string()]
        );

        for op in [
            crate::OpData::Delete { iid: 2 },
            crate::OpData::DeleteWithFacts {
                iid: 2,
                read: DeletedFactKind::Level,
            },
        ] {
            let legacy = matches!(op, crate::OpData::Delete { .. });
            let mut control = game.clone();
            let mut sim = Sim::new(&mut control, &registry, &[]);
            sim.used = 1;
            sim.probe = Some(ProbeRun::new(0, 0));
            // Every deletion now preserves effective event facts. Their modifier fold
            // reaches this synthetic hidden condition even when the requested receipt is Level.
            assert!(sim.apply_sequence(vec![op.clone()], None, 0, 0).is_err());
            assert!(sim.probe.as_ref().unwrap().hidden_exit);
            assert!(sim.events.is_empty());
            assert!(sim.game.players[1].battle.iter().any(|i| i.iid == 2));
            sim.probe = None;
            let applied = sim.apply_sequence(vec![op], None, 0, 0).unwrap();
            assert!(applied.deleted(2) && applied.cost_paid());
            assert!(!(applied.deleted_play_cost(2)).exists());
            if legacy {
                assert_eq!(applied.reports(), &[crate::OpReportData::Deleted(2)]);
                assert!(applied.deleted_facts(2).is_none());
            } else {
                assert_eq!(applied.deleted_level(2), 3);
            }
        }
    }
}
