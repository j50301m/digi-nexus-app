use super::*;

impl CostPart {
    pub(super) fn hand_play_candidates(&self, ctx: &Ctx) -> Vec<usize> {
        let Self::PlayHandFree { accept, .. } = self else {
            return Vec::new();
        };
        let reader = crate::sim::Reader::on(ctx.runtime_board(), ctx.registry.raw());
        ctx.game
            .own_hand()
            .iter()
            .enumerate()
            .filter(|(_, id)| {
                ctx.registry.raw().get(id).is_some_and(|card| {
                    matches!(card.card_type, CardType::Digimon | CardType::Tamer)
                        && accept(LiveCard::loose(card))
                        && !reader.cant_effect_play_card(ctx.controller, id, Zone::Hand)
                })
            })
            .map(|(index, _)| index)
            .collect()
    }

    pub(super) fn select_hand_play(
        &self,
        ctx: &Ctx,
        prompt: &PromptRef,
    ) -> Result<Vec<Op>, NeedDecision> {
        let candidates = self.hand_play_candidates(ctx);
        let options = candidates
            .iter()
            .filter_map(|&index| ctx.game.own_hand().get(index).cloned())
            .collect();
        let selected = ctx.for_play(
            ctx.controller,
            CardZone::Hand,
            ctx.pick_from_cards_zoned_prompt(
                options,
                vec![CardZone::Hand; candidates.len()],
                1,
                1,
                prompt,
            ),
        )?;
        Ok(selected
            .first()
            .and_then(|&position| candidates.get(position))
            .map(|&index| Op::PlayCardFromZone {
                player: ctx.controller,
                zone: Zone::Hand,
                index,
                payment: Payment::WithoutPaying,
                trigger_on_play: true,
                then_grant: None,
                enters_suspended: false,
            })
            .into_iter()
            .collect())
    }

    pub(super) fn card_set_roles(
        ctx: &Ctx,
        sources: &CostCardSources,
        roles: &[CostCardRole],
    ) -> Vec<Vec<usize>> {
        let pool: Vec<_> = sources.cards(ctx).collect();
        roles
            .iter()
            .map(|role| {
                pool.iter()
                    .enumerate()
                    .filter(|(_, (_, _, card))| {
                        ctx.registry
                            .raw()
                            .get(card)
                            .is_some_and(|card| (role.accept)(LiveCard::loose(card)))
                    })
                    .map(|(position, _)| position)
                    .collect()
            })
            .collect()
    }

    pub(super) fn select_card_set_return(
        ctx: &Ctx,
        sources: &CostCardSources,
        roles: &[CostCardRole],
        bottom: bool,
    ) -> Result<Vec<Op>, NeedDecision> {
        let Some(first) = roles.first() else {
            return Ok(Vec::new());
        };
        let pool: Vec<_> = sources.cards(ctx).collect();
        let groups = roles
            .iter()
            .zip(Self::card_set_roles(ctx, sources, roles))
            .map(|(role, eligible)| PromptGroup::selection(role.prompt, eligible, (1, 1)))
            .collect();
        let selected = ctx.pick_grouped_total_prompt(
            pool.iter().map(|(_, _, card)| (*card).clone()).collect(),
            groups,
            pool.iter().map(|(zone, _, _)| *zone).collect(),
            0,
            Vec::new(),
            first.prompt,
        )?;
        if selected.len() != roles.len() {
            return Ok(Vec::new());
        }
        if matches!(sources, CostCardSources::Trash) {
            return Ok(vec![Op::Simultaneous(Simultaneous::ReturnTrashToDeck {
                order: PlacementOrder::Selected,
                selections: vec![(ctx.controller, selected)],
                bottom,
            })]);
        }
        let slots: Vec<_> = selected
            .into_iter()
            .filter_map(|position| pool.get(position))
            .map(|(zone, index, _)| (*zone, *index))
            .collect();
        if bottom {
            Ok(vec![Op::PlaceCardsOnDeckBottom {
                order: PlacementOrder::Selected,
                player: ctx.controller,
                cards: slots
                    .into_iter()
                    .map(|(zone, index)| {
                        (
                            if zone == CardZone::Hand {
                                Zone::Hand
                            } else {
                                Zone::Trash
                            },
                            index,
                        )
                    })
                    .collect(),
            }])
        } else {
            Ok(Simultaneous::ReturnCardsToDeckTop {
                order: PlacementOrder::Selected,
                player: ctx.controller,
                cards: slots
                    .into_iter()
                    .map(|(zone, index)| {
                        if zone == CardZone::Hand {
                            crate::op::DeckReturnSource::RevealedHand(index)
                        } else {
                            crate::op::DeckReturnSource::Trash(index)
                        }
                    })
                    .collect(),
            }
            .into_ops())
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::*;

    static PLAY_PROMPT: PromptRef = PromptRef::new(
        "Play a blue card from your hand",
        "手札から青のカードを登場させる",
        "從手牌登場藍色卡片",
        "从手牌登场蓝色卡牌",
    );
    static FIRST: PromptRef = PromptRef::new("Blue card", "青のカード", "藍色卡片", "蓝色卡牌");
    static SECOND: PromptRef = PromptRef::new("Green card", "緑のカード", "綠色卡片", "绿色卡牌");
    static A: CardDef = CardDef {
        number: "T-HAND-PAY-A",
        name: "Blue",
        colors: &[Color::Blue],
        card_type: CardType::Digimon,
        level: CardNumber::new(4),
        play_cost: CardNumber::new(11),
        dp: CardNumber::new(4000),
        ..CardDef::EMPTY
    };
    static B: CardDef = CardDef {
        number: "T-HAND-PAY-B",
        name: "Green",
        colors: &[Color::Green],
        card_type: CardType::Digimon,
        dp: CardNumber::new(4000),
        ..CardDef::EMPTY
    };
    static BOTH: CardDef = CardDef {
        number: "T-HAND-PAY-BOTH",
        name: "Blue and Green",
        colors: &[Color::Blue, Color::Green],
        card_type: CardType::Digimon,
        dp: CardNumber::new(4000),
        ..CardDef::EMPTY
    };
    static ROLES: [CostCardRole; 2] = [
        CostCardRole {
            accept: |d| d.printed_colors().contains(&Color::Blue),
            prompt: &FIRST,
        },
        CostCardRole {
            accept: |d| d.printed_colors().contains(&Color::Green),
            prompt: &SECOND,
        },
    ];
    static MIXED_EGG_ROLES: [CostCardRole; 3] = [
        CostCardRole {
            accept: |d| d.printed_card_type() == CardType::DigiEgg,
            prompt: &FIRST,
        },
        CostCardRole {
            accept: |d| d.printed_card_type() == CardType::DigiEgg,
            prompt: &FIRST,
        },
        CostCardRole {
            accept: |d| d.printed_colors().contains(&Color::Green),
            prompt: &SECOND,
        },
    ];
    static PLAY_STAGE: EffectStage = EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&PLAY_PROMPT),
        payment: CostPlan::One(CostPart::PlayHandFree {
            accept: |d| d.printed_colors().contains(&Color::Blue),
            prompt: &PLAY_PROMPT,
        }),
        benefit: &EffectStage::Process(|ctx, input| {
            assert_eq!(input.paid().unwrap().applied().played().len(), 1);
            Ok(crate::OutcomeData::Sequence(vec![
                crate::OpData::GainMemory {
                    player: ctx.controller,
                    delta: 1,
                },
            ]))
        }),
    });
    static PLAY: CardDef = CardDef {
        number: "T-HAND-PAY-PLAY",
        card_type: CardType::Tamer,
        effects: &[Effect::staged(
            When::Main,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &PLAY_STAGE,
            },
        )],
        ..CardDef::EMPTY
    };
    static TAMER: CardDef = CardDef {
        number: "T-HAND-PAY-TAMER",
        colors: &[Color::Blue],
        card_type: CardType::Tamer,
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static EGG: CardDef = CardDef {
        number: "T-HAND-PAY-EGG",
        colors: &[Color::Blue],
        card_type: CardType::DigiEgg,
        ..CardDef::EMPTY
    };
    static OPTION: CardDef = CardDef {
        number: "T-HAND-PAY-OPTION",
        colors: &[Color::Blue],
        card_type: CardType::Option,
        ..CardDef::EMPTY
    };
    static LOCK: CardDef = CardDef {
        number: "T-HAND-PAY-LOCK",
        card_type: CardType::Tamer,
        rules: &[RuleEffect {
            active_at: ActiveAt::Top,
            turn: TurnScope::Always,
            lock: RuleLock::NoEffectDigimonPlays,
            condition: RuleEffect::UNCONDITIONAL,
        }],
        ..CardDef::EMPTY
    };
    // Synthetic immediate processing makes the play legal to select, then blocks its entry.
    static LATE_LOCK: CardDef = CardDef {
        number: "T-HAND-PAY-LATE-LOCK",
        card_type: CardType::Tamer,
        effects: &[
            Effect::staged(
                When::Main,
                StagedEffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    stages: &PLAY_STAGE,
                },
            ),
            Effect::new(
                When::WouldBePlayed,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        let CardEvent::WouldBePlayed { members } = &ctx.event else {
                            return Ok(crate::OutcomeData::Nothing);
                        };
                        if !members.iter().any(|member| {
                            ctx.registry
                                .get(&member.card)
                                .is_some_and(|card| card.printed_card_type() == CardType::Digimon)
                        }) {
                            return Ok(crate::OutcomeData::Nothing);
                        }
                        Ok(crate::OutcomeData::Prevent(crate::PendingReplacementData {
                            cost_sequence: vec![crate::OpData::PlayCardFromZone {
                                player: ctx.controller,
                                zone: Zone::Hand,
                                index: 0,
                                payment: Payment::WithoutPaying,
                                trigger_on_play: true,
                                then_grant: None,
                                enters_suspended: false,
                            }],
                            replace: crate::ReplaceData::ReducePlayCost(0),
                        }))
                    },
                },
            ),
        ],
        ..CardDef::EMPTY
    };
    macro_rules! return_holder {
        ($name:ident, $sources:expr, $bottom:expr) => {
            return_holder!($name, $sources, $bottom, &ROLES);
        };
        ($name:ident, $sources:expr, $bottom:expr, $roles:expr) => {
            static $name: CardDef = CardDef {
                number: concat!("T-HAND-PAY-", stringify!($name)),
                card_type: CardType::Tamer,
                effects: &[Effect::staged(
                    When::Main,
                    StagedEffectBox {
                        turn: TurnScope::Unmarked,
                        active_at: EffectLocation::Top,
                        uses_per_turn: 0,
                        condition: None,
                        stages: &EffectStage::By(CostClause {
                            clause: CostClauseId::By(0),
                            offer: CostOffer::Optional(&FIRST),
                            payment: CostPlan::One(CostPart::ReturnCardSetToDeck {
                                sources: $sources,
                                cards: $roles,
                                bottom: $bottom,
                            }),
                            benefit: &EffectStage::Process(|ctx, input| {
                                assert_eq!(
                                    input.paid().unwrap().applied().count(0),
                                    ($roles).len()
                                );
                                Ok(crate::OutcomeData::Sequence(vec![
                                    crate::OpData::GainMemory {
                                        player: ctx.controller,
                                        delta: 1,
                                    },
                                ]))
                            }),
                        }),
                    },
                )],
                ..CardDef::EMPTY
            };
        };
    }
    return_holder!(HAND, CostCardSources::Hand, true);
    return_holder!(TRASH, CostCardSources::Trash, true);
    return_holder!(MIXED, CostCardSources::HandOrTrash, true);
    return_holder!(HAND_TOP, CostCardSources::Hand, false);
    return_holder!(TRASH_TOP, CostCardSources::Trash, false);
    return_holder!(
        MIXED_EGGS_BOTTOM,
        CostCardSources::HandOrTrash,
        true,
        &MIXED_EGG_ROLES
    );
    return_holder!(
        MIXED_EGGS_TOP,
        CostCardSources::HandOrTrash,
        false,
        &MIXED_EGG_ROLES
    );

    fn registry() -> Registry {
        Registry::new(vec![
            &A,
            &B,
            &BOTH,
            &PLAY,
            &HAND,
            &TRASH,
            &MIXED,
            &HAND_TOP,
            &TRASH_TOP,
            &TAMER,
            &EGG,
            &OPTION,
            &LOCK,
            &LATE_LOCK,
            &MIXED_EGGS_BOTTOM,
            &MIXED_EGGS_TOP,
            &crate::cards::card_st2_01::CARD,
        ])
    }

    fn game(holder: &'static CardDef, player: Pid, hand: &[&str]) -> Game {
        let mut game = Game::new();
        game.phase = Phase::Main;
        game.turn = player;
        game.turn_count = 2;
        game.memory = if player == 0 { 3 } else { -3 };
        game.next_iid = 2;
        game.players[player]
            .battle
            .push(Instance::new(1, vec![holder.number.into()]));
        game.players[player].hand = hand.iter().map(|id| (*id).into()).collect();
        for side in &mut game.players {
            side.deck = vec![B.number.into(); 4];
        }
        game
    }

    fn activate(engine: &mut Engine<'_>, registry: &Registry) -> StepResult {
        let action = Action::ActivateMain { iid: 1 };
        assert!(
            legal_actions(engine.committed(), registry)
                .unwrap()
                .contains(&action)
        );
        engine.act(action)
    }

    fn attempt_unoffered(engine: &mut Engine<'_>, registry: &Registry) -> StepResult {
        let action = Action::ActivateMain { iid: 1 };
        assert!(
            !legal_actions(engine.committed(), registry)
                .unwrap()
                .contains(&action)
        );
        engine.act(action)
    }

    fn card_cid(card: &serde_json::Value) -> u64 {
        card["identity"]["cid"].as_u64().unwrap()
    }

    fn game_value(engine: &Engine<'_>) -> serde_json::Value {
        serde_json::to_value(engine.committed()).unwrap()
    }

    fn deck_cids(engine: &Engine<'_>, player: Pid) -> Vec<u64> {
        game_value(engine)["players"][player]["deck"]
            .as_array()
            .unwrap()
            .iter()
            .map(card_cid)
            .collect()
    }

    fn restored<'a>(engine: &Engine<'a>, registry: &'a Registry) -> Engine<'a> {
        let wire = serde_json::to_string(&engine.snapshot()).unwrap();
        Engine::restore(serde_json::from_str(&wire).unwrap(), registry)
    }

    #[test]
    fn hand_play_pays_only_the_chosen_physical_copy_and_restores_the_pending_selection() {
        let registry = registry();
        for player in [0, 1] {
            let mut engine = Engine::new(game(&PLAY, player, &[A.number, A.number]), &registry);
            let before = game_value(&engine);
            let original = before["players"][player]["hand"].as_array().unwrap();
            assert_eq!(activate(&mut engine, &registry), StepResult::AwaitDecision);
            let mut restored = restored(&engine, &registry);
            for e in [&mut engine, &mut restored] {
                assert_eq!(e.answer_choice(Answer::Indices(vec![1])), StepResult::Idle);
                let after = game_value(e);
                assert_eq!(after["players"][player]["hand"][0], original[0]);
                assert_eq!(e.committed().players[player].battle.len(), 2);
                assert_eq!(
                    card_cid(&after["players"][player]["battle"][1]["stack"][0]["card"]),
                    card_cid(&original[1])
                );
                assert_eq!(e.committed().memory, if player == 0 { 4 } else { -4 });
                assert_eq!(
                    e.events()
                        .iter()
                        .filter(|event| matches!(event,
                            ClientEvent::Played { player: actor, card }
                            if *actor == player && card.card.as_deref() == Some(A.number)
                        ))
                        .count(),
                    1
                );
            }
            assert_eq!(
                serde_json::to_value(engine.committed()).unwrap(),
                serde_json::to_value(restored.committed()).unwrap()
            );
        }
    }

    #[test]
    fn hand_play_cannot_be_offered_under_effect_play_lock_and_declining_preserves_hand() {
        let registry = registry();
        for player in [0, 1] {
            let mut blocked = game(&PLAY, player, &[A.number]);
            blocked.cant_play_digimon_by_effect = Some(player);
            let mut engine = Engine::new(blocked, &registry);
            let before = engine.committed().players[player].hand.clone();
            assert_eq!(attempt_unoffered(&mut engine, &registry), StepResult::Idle);
            assert_eq!(engine.committed().players[player].hand, before);
            assert_eq!(engine.committed().memory, if player == 0 { 3 } else { -3 });
            let mut engine = Engine::new(game(&PLAY, player, &[A.number]), &registry);
            assert_eq!(activate(&mut engine, &registry), StepResult::AwaitDecision);
            assert_eq!(engine.answer_choice(Answer::Bool(false)), StepResult::Idle);
            assert_eq!(engine.committed().players[player].hand.len(), 1);
            assert_eq!(engine.committed().players[player].battle.len(), 1);
        }
    }

    #[test]
    fn role_return_requires_a_complete_distinct_assignment_before_any_card_moves() {
        let registry = registry();
        for hand in [vec![A.number], vec![A.number, A.number], vec![BOTH.number]] {
            let mut engine = Engine::new(game(&HAND, 0, &hand), &registry);
            let before = engine.committed().players[0].hand.clone();
            assert_eq!(attempt_unoffered(&mut engine, &registry), StepResult::Idle);
            assert_eq!(engine.committed().players[0].hand, before);
            assert_eq!(engine.committed().players[0].deck.len(), 4);
            assert_eq!(engine.committed().memory, 3);
        }
        let mut engine = Engine::new(game(&HAND, 0, &[BOTH.number, A.number]), &registry);
        let before = game_value(&engine);
        let hand = before["players"][0]["hand"].as_array().unwrap();
        assert_eq!(activate(&mut engine, &registry), StepResult::AwaitDecision);
        for invalid in [vec![0], vec![0, 0], vec![0, 2]] {
            assert_eq!(
                engine.answer_choice(Answer::Indices(invalid)),
                StepResult::AwaitDecision
            );
            assert_eq!(
                game_value(&engine)["players"][0]["hand"],
                before["players"][0]["hand"]
            );
            assert_eq!(engine.committed().players[0].deck.len(), 4);
        }
        assert_eq!(
            engine.answer_choice(Answer::Indices(vec![0, 1])),
            StepResult::Idle
        );
        assert!(engine.committed().players[0].hand.is_empty());
        assert_eq!(
            deck_cids(&engine, 0)[..2],
            [card_cid(&hand[1]), card_cid(&hand[0])]
        );
        assert_eq!(engine.committed().memory, 4);
    }

    #[test]
    fn role_return_keeps_identical_copies_distinct_and_preserves_selected_order_on_restore() {
        let registry = registry();
        for player in [0, 1] {
            let mut engine = Engine::new(
                game(&HAND, player, &[BOTH.number, BOTH.number, BOTH.number]),
                &registry,
            );
            let before = game_value(&engine);
            let original = before["players"][player]["hand"].as_array().unwrap();
            assert_ne!(card_cid(&original[0]), card_cid(&original[1]));
            assert_eq!(activate(&mut engine, &registry), StepResult::AwaitDecision);
            let mut restored = restored(&engine, &registry);
            for e in [&mut engine, &mut restored] {
                assert_eq!(
                    e.answer_choice(Answer::Indices(vec![2, 0])),
                    StepResult::Idle
                );
                let after = game_value(e);
                assert_eq!(after["players"][player]["hand"][0], original[1]);
                assert_eq!(
                    deck_cids(e, player)[..2],
                    [card_cid(&original[0]), card_cid(&original[2])]
                );
                assert_eq!(e.committed().memory, if player == 0 { 4 } else { -4 });
                for viewer in [
                    EventViewer::Seat(0),
                    EventViewer::Seat(1),
                    EventViewer::Public,
                ] {
                    let events = e.event_log().project(viewer);
                    assert_eq!(events.iter().filter(|event| matches!(event,
                        ClientEvent::Moved { player: actor, from: Zone::Hand, to: Zone::DeckBottom, cards, .. }
                        if *actor == player && cards == &vec![Some(BOTH.number.into())]
                    )).count(), 2);
                }
            }
        }
    }

    #[test]
    fn role_return_reuses_trash_mixed_and_top_destinations() {
        let registry = registry();
        for holder in [&TRASH, &MIXED, &HAND_TOP] {
            let mut g = game(holder, 0, &[]);
            match holder.number {
                "T-HAND-PAY-TRASH" => g.players[0].trash = vec![A.number.into(), B.number.into()],
                "T-HAND-PAY-MIXED" => {
                    g.players[0].hand = vec![A.number.into()];
                    g.players[0].trash = vec![B.number.into()];
                }
                _ => g.players[0].hand = vec![A.number.into(), B.number.into()],
            }
            let mut engine = Engine::new(g, &registry);
            let before = game_value(&engine);
            let sources: Vec<_> = before["players"][0]["hand"]
                .as_array()
                .unwrap()
                .iter()
                .chain(before["players"][0]["trash"].as_array().unwrap())
                .map(card_cid)
                .collect();
            assert_eq!(activate(&mut engine, &registry), StepResult::AwaitDecision);
            engine = restored(&engine, &registry);
            assert_eq!(
                engine.answer_choice(Answer::Indices(vec![1, 0])),
                StepResult::Idle
            );
            assert!(engine.committed().players[0].hand.is_empty());
            assert!(engine.committed().players[0].trash.is_empty());
            if holder.number == HAND_TOP.number {
                assert_eq!(deck_cids(&engine, 0)[4..], [sources[0], sources[1]]);
            } else {
                assert_eq!(deck_cids(&engine, 0)[..2], [sources[0], sources[1]]);
            }
            assert_eq!(engine.committed().memory, 4);
            if holder.number == MIXED.number {
                let moved: Vec<_> = engine
                    .event_log()
                    .project(EventViewer::Public)
                    .into_iter()
                    .filter_map(|event| match event {
                        ClientEvent::Moved {
                            from,
                            to: Zone::DeckBottom,
                            cards,
                            ..
                        } => Some((from, cards)),
                        _ => None,
                    })
                    .collect();
                assert_eq!(
                    moved,
                    vec![
                        (Zone::Trash, vec![Some(B.number.into())]),
                        (Zone::Hand, vec![Some(A.number.into())]),
                    ]
                );
            }
        }
    }

    #[test]
    fn hand_play_filters_unplayable_card_types_and_honors_tamer_play_locks() {
        let registry = registry();
        for player in [0, 1] {
            for hand in [vec![], vec![B.number], vec![EGG.number, OPTION.number]] {
                let mut engine = Engine::new(game(&PLAY, player, &hand), &registry);
                let before = game_value(&engine);
                assert_eq!(attempt_unoffered(&mut engine, &registry), StepResult::Idle);
                assert_eq!(game_value(&engine)["players"], before["players"]);
                assert_eq!(engine.committed().memory, if player == 0 { 3 } else { -3 });
                assert!(
                    !engine
                        .events()
                        .iter()
                        .any(|event| matches!(event, ClientEvent::Played { .. }))
                );
            }
            let mut blocked = game(&PLAY, player, &[TAMER.number]);
            blocked.cant_play_tamer_by_effect = Some(player);
            let mut engine = Engine::new(blocked, &registry);
            assert_eq!(attempt_unoffered(&mut engine, &registry), StepResult::Idle);
            assert_eq!(engine.committed().players[player].hand.len(), 1);
            assert_eq!(engine.committed().players[player].battle.len(), 1);
            let mut engine = Engine::new(game(&PLAY, player, &[TAMER.number]), &registry);
            assert_eq!(activate(&mut engine, &registry), StepResult::AwaitDecision);
            assert_eq!(
                engine.answer_choice(Answer::Indices(vec![0])),
                StepResult::Idle
            );
            assert!(engine.committed().players[player].hand.is_empty());
            assert_eq!(
                engine.committed().players[player].battle[1]
                    .stack_top()
                    .map(String::as_str),
                Some(TAMER.number)
            );
            assert_eq!(engine.committed().memory, if player == 0 { 4 } else { -4 });
        }
    }

    #[test]
    fn hand_play_receipt_does_not_grant_the_benefit_when_an_immediate_lock_blocks_entry() {
        let registry = registry();
        for player in [0, 1] {
            let mut engine = Engine::new(
                game(&LATE_LOCK, player, &[LOCK.number, A.number]),
                &registry,
            );
            let before = game_value(&engine);
            let source = before["players"][player]["hand"][1].clone();
            assert_eq!(activate(&mut engine, &registry), StepResult::AwaitDecision);
            let mut step = engine.answer_choice(Answer::Indices(vec![0]));
            for _ in 0..8 {
                if step != StepResult::AwaitDecision {
                    break;
                }
                engine = restored(&engine, &registry);
                let answer = match engine.decision().unwrap().kind.selection_kind() {
                    DecisionKind::YesNo | DecisionKind::Confirm => Answer::Bool(true),
                    DecisionKind::ChoosePendingEffect { .. } => Answer::Number(0),
                    other => panic!("unexpected immediate choice {other:?}"),
                };
                step = engine.answer_choice(answer);
            }
            assert_eq!(step, StepResult::Idle);
            assert_eq!(engine.committed().memory, if player == 0 { 3 } else { -3 });
            assert_eq!(engine.committed().players[player].battle.len(), 2);
            assert_eq!(
                engine.committed().players[player].battle[1]
                    .stack_top()
                    .map(String::as_str),
                Some(LOCK.number)
            );
            assert_eq!(
                card_cid(&game_value(&engine)["players"][player]["hand"][0]),
                card_cid(&source)
            );
            assert!(!engine.events().iter().any(|event| matches!(event,
                ClientEvent::Played { card, .. } if card.card.as_deref() == Some(A.number)
            )));
        }
    }

    #[test]
    fn role_return_declining_keeps_all_private_sources_unmoved_and_unrevealed() {
        let registry = registry();
        for player in [0, 1] {
            let mut engine = Engine::new(game(&HAND, player, &[A.number, B.number]), &registry);
            let before = game_value(&engine);
            assert_eq!(activate(&mut engine, &registry), StepResult::AwaitDecision);
            engine = restored(&engine, &registry);
            assert_eq!(engine.answer_choice(Answer::Bool(false)), StepResult::Idle);
            assert_eq!(game_value(&engine)["players"], before["players"]);
            assert_eq!(engine.committed().memory, if player == 0 { 3 } else { -3 });
            assert!(!engine.events().iter().any(|event| matches!(
                event,
                ClientEvent::Moved { .. } | ClientEvent::Revealed { .. }
            )));
        }
    }

    #[test]
    fn trash_role_return_keeps_digi_eggs_routed_to_the_matching_egg_deck_end() {
        let registry = registry();
        for holder in [&TRASH, &TRASH_TOP] {
            let mut g = game(holder, 0, &[]);
            g.players[0].trash = vec![EGG.number.into(), B.number.into()];
            g.players[0].egg_deck = vec![EGG.number.into(); 2];
            let mut engine = Engine::new(g, &registry);
            let before = game_value(&engine);
            let source_cid = card_cid(&before["players"][0]["trash"][0]);
            assert_eq!(activate(&mut engine, &registry), StepResult::AwaitDecision);
            assert_eq!(
                engine.answer_choice(Answer::Indices(vec![1, 0])),
                StepResult::Idle
            );
            let after = game_value(&engine);
            let egg_index = if holder.number == TRASH.number { 0 } else { 2 };
            assert_eq!(
                card_cid(&after["players"][0]["egg_deck"][egg_index]),
                source_cid
            );
            assert_eq!(engine.committed().players[0].deck.len(), 5);
            assert_eq!(engine.committed().players[0].egg_deck.len(), 3);
            assert!(engine.committed().players[0].trash.is_empty());
            assert_eq!(engine.committed().memory, 4);
            assert!(engine.events().iter().any(|event| matches!(event,
                ClientEvent::Moved { from: Zone::Trash, to: Zone::EggDeck, cards, .. }
                if cards.len() == 1
            )));
        }
    }

    #[test]
    fn mixed_role_return_routes_formal_eggs_without_losing_copy_order_or_payment() {
        let registry = registry();
        for player in [0, 1] {
            for (holder, bottom) in [(&MIXED_EGGS_BOTTOM, true), (&MIXED_EGGS_TOP, false)] {
                // The printed cards are formal; the three-role By clause is a mechanism fixture.
                let mut g = game(holder, player, &[B.number, B.number]);
                g.players[player].trash = vec!["ST2-01".into(); 3];
                g.players[player].egg_deck = vec!["ST2-01".into(); 2];
                let mut engine = Engine::new(g, &registry);
                let before = game_value(&engine);
                let own = &before["players"][player];
                let eggs = [card_cid(&own["trash"][0]), card_cid(&own["trash"][2])];
                let green = card_cid(&own["hand"][1]);
                assert_eq!(activate(&mut engine, &registry), StepResult::AwaitDecision);
                assert!(engine.decision().unwrap().prompt.selection_order.len() >= 3);
                let offered = game_value(&engine);
                for invalid in [vec![4, 1], vec![4, 1, 4]] {
                    assert_eq!(
                        engine.answer_choice(Answer::Indices(invalid)),
                        StepResult::AwaitDecision
                    );
                    assert_eq!(game_value(&engine), offered);
                }
                let mut replay = restored(&engine, &registry);
                for current in [&mut engine, &mut replay] {
                    // Sources are hand[0..2], then trash[0..3]; selected order is top to bottom.
                    assert_eq!(
                        current.answer_choice(Answer::Indices(vec![4, 1, 2])),
                        StepResult::Idle
                    );
                    let after = game_value(current);
                    let own_after = &after["players"][player];
                    assert_eq!(own_after["egg_deck"].as_array().unwrap().len(), 4);
                    let egg_cids: Vec<_> = own_after["egg_deck"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .map(card_cid)
                        .collect();
                    assert_eq!(
                        if bottom {
                            &egg_cids[..2]
                        } else {
                            &egg_cids[2..]
                        },
                        &eggs
                    );
                    assert_eq!(own_after["trash"][0], own["trash"][1]);
                    assert_eq!(own_after["hand"][0], own["hand"][0]);
                    let deck = deck_cids(current, player);
                    assert_eq!(deck.len(), 5);
                    assert_eq!(deck[if bottom { 0 } else { 4 }], green);
                    assert_eq!(current.committed().memory, if player == 0 { 4 } else { -4 });
                    for viewer in [
                        EventViewer::Seat(0),
                        EventViewer::Seat(1),
                        EventViewer::Public,
                    ] {
                        let events = current.event_log().project(viewer);
                        let routed: usize = events
                            .iter()
                            .filter_map(|event| match event {
                                ClientEvent::Moved {
                                    player: actor,
                                    from: Zone::Trash,
                                    to: Zone::EggDeck,
                                    cards,
                                    ..
                                } if *actor == player => Some(cards.len()),
                                _ => None,
                            })
                            .sum();
                        assert_eq!(routed, 2);
                        assert!(!events.iter().any(|event| matches!(
                            event,
                            ClientEvent::ProcessingConditionUnmet { .. }
                        )));
                    }
                }
                assert_eq!(game_value(&engine), game_value(&replay));
                assert_eq!(engine.events(), replay.events());
                for viewer in [0, 1] {
                    assert_eq!(
                        serde_json::to_value(
                            player_view(engine.game(), viewer, &registry).unwrap()
                        )
                        .unwrap(),
                        serde_json::to_value(
                            player_view(replay.game(), viewer, &registry).unwrap()
                        )
                        .unwrap()
                    );
                }
            }
        }
    }
}
