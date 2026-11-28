//! Reveal routing regression tests.

#[cfg(test)]
mod tests {
    use crate::sim::Sim;
    use crate::sim::ops::{events_of, events_of_with_answers};
    use crate::sim::under_cards::bare_inst;
    use crate::*;

    #[test]
    fn ordered_reveal_return_preserves_both_player_orders_without_another_decision() {
        let reg = Registry::new(vec![]);
        let mut g = Game::new();
        g.players[0].deck = ["BASE", "A", "B", "C", "D", "E"]
            .into_iter()
            .map(Into::into)
            .collect();
        g.ensure_card_ids();
        let ids: Vec<_> = g.players[0].deck.iter().map(|c| c.identity.cid).collect();
        let mut sim = Sim::new(&mut g, &reg, &[]);
        let revealed = sim
            .apply_sequence(
                vec![crate::OpData::BeginReveal { player: 0, n: 5 }],
                None,
                0,
                0,
            )
            .unwrap();
        let batch = revealed.reveal_batch(0).expect("owned reveal");
        sim.apply_sequence(
            vec![crate::OpData::AddRevealedToHand {
                batch,
                offsets: vec![DeckOffset(2)],
            }],
            None,
            0,
            0,
        )
        .unwrap();
        let returned = sim
            .apply_sequence(
                vec![crate::OpData::ReturnRevealedOrdered {
                    batch,
                    to_top_offsets: vec![DeckOffset(3), DeckOffset(0)],
                    to_bottom_offsets: vec![DeckOffset(4), DeckOffset(1)],
                }],
                None,
                0,
                0,
            )
            .expect("both destination orders are already chosen; no extra window");
        assert!(returned.took_effect(0));
        assert_eq!(sim.game.players[0].deck, ["D", "A", "BASE", "E", "B"]);
        assert_eq!(
            sim.game.players[0]
                .deck
                .iter()
                .map(|c| c.identity.cid)
                .collect::<Vec<_>>(),
            [ids[4], ids[1], ids[0], ids[5], ids[2]]
        );
        assert_eq!(sim.game.players[0].hand, ["C"]);
        assert_eq!(sim.game.players[0].hand[0].identity.cid, ids[3]);
        assert!(sim.game.owned_deck_reveal(batch.0).is_none());
        assert_eq!(
            sim.used, 0,
            "returning a recorded partition consumes no extra answer"
        );
    }

    #[test]
    fn malformed_ordered_return_leaves_every_remaining_slot_and_deck_unchanged() {
        let reg = Registry::new(vec![]);
        let mut g = Game::new();
        g.players[0].deck = ["BASE", "A", "B", "C", "D", "E"]
            .into_iter()
            .map(Into::into)
            .collect();
        let mut sim = Sim::new(&mut g, &reg, &[]);
        let revealed = sim
            .apply_sequence(
                vec![crate::OpData::BeginReveal { player: 0, n: 5 }],
                None,
                0,
                0,
            )
            .unwrap();
        let batch = revealed.reveal_batch(0).expect("owned reveal");
        sim.apply_sequence(
            vec![crate::OpData::AddRevealedToHand {
                batch,
                offsets: vec![DeckOffset(2)],
            }],
            None,
            0,
            0,
        )
        .unwrap();
        let deck_before = sim.game.players[0].deck.clone();
        let hand_before = sim.game.players[0].hand.clone();
        let slots_before = sim.game.owned_deck_reveal(batch.0).unwrap().slots.clone();
        for (top, bottom) in [
            (vec![3, 0], vec![4]),    // missing a remaining slot
            (vec![3, 0], vec![4, 0]), // reused across destinations
            (vec![3, 0], vec![4, 9]), // foreign offset
            (vec![3, 0], vec![4, 2]), // slot already consumed by the hand add
        ] {
            let events_before = sim.events.len();
            let applied = sim
                .apply_sequence(
                    vec![crate::OpData::ReturnRevealedOrdered {
                        batch,
                        to_top_offsets: top.into_iter().map(DeckOffset).collect(),
                        to_bottom_offsets: bottom.into_iter().map(DeckOffset).collect(),
                    }],
                    None,
                    0,
                    0,
                )
                .expect("malformed partitions fail without a decision");
            assert!(!applied.took_effect(0));
            assert_eq!(sim.game.players[0].deck, deck_before);
            assert_eq!(sim.game.players[0].hand, hand_before);
            assert_eq!(
                sim.game.owned_deck_reveal(batch.0).unwrap().slots,
                slots_before
            );
            assert!(
                !sim.events[events_before..]
                    .iter()
                    .any(|event| matches!(event, ClientEvent::Moved { .. }))
            );
        }
        // Rejected submissions keep the batch usable by the eventual valid answer.
        assert!(
            sim.apply_sequence(
                vec![crate::OpData::ReturnRevealedOrdered {
                    batch,
                    to_top_offsets: vec![DeckOffset(3), DeckOffset(0)],
                    to_bottom_offsets: vec![DeckOffset(4), DeckOffset(1)],
                }],
                None,
                0,
                0
            )
            .unwrap()
            .took_effect(0)
        );
        assert_eq!(sim.game.players[0].deck, ["D", "A", "BASE", "E", "B"]);
    }

    #[test]
    fn reveal_top_n_logs_every_destination() {
        // Revealed cards are public — the log must say where EACH went (hand vs bottom).
        // (Revert the destination Moved emissions → fails.)
        let reg = Registry::new(vec![]);
        let mut g = Game::new();
        // deck top = last: reveal 3 → [T-C, T-B, T-A] (top→bottom)
        g.players[0].deck = vec!["T-A".into(), "T-B".into(), "T-C".into()];
        let evs = events_of_with_answers(
            &mut g,
            &reg,
            vec![
                crate::OpData::BeginReveal { player: 0, n: 3 },
                crate::OpData::RouteRevealed {
                    batch: RevealBatch::new(0),
                    routes: vec![crate::RevealRouteData::Hand(vec![DeckOffset(1)])],
                    rest: RevealRemainder::DeckBottom,
                },
            ],
            &[Answer::Indices(vec![0, 1])],
        );
        assert!(
            evs.iter().any(|e| matches!(
                e,
                ClientEvent::Moved { from: Zone::DeckTop, to: Zone::Hand, cards, .. }
                    if cards == &vec![Some("T-B".to_string())]
            )),
            "the taken card's destination is logged: {evs:?}"
        );
        assert!(
            evs.iter().any(|e| matches!(
                e,
                ClientEvent::Moved { from: Zone::DeckTop, to: Zone::DeckBottom, cards, .. }
                    if cards.len() == 2 && cards.iter().all(|c| c.is_some())
            )),
            "the rest's return to the deck bottom is logged (named — already revealed): {evs:?}"
        );
    }

    #[test]
    fn reveal_to_trash_logs_the_trash_destination() {
        // The rest_to_trash branch (owned reveal routing) — untested by the bottom-branch test.
        let reg = Registry::new(vec![]);
        let mut g = Game::new();
        g.players[0].deck = vec!["T-A".into(), "T-B".into()];
        let evs = events_of(
            &mut g,
            &reg,
            vec![
                crate::OpData::BeginReveal { player: 0, n: 2 },
                crate::OpData::RouteRevealed {
                    batch: RevealBatch::new(0),
                    routes: vec![crate::RevealRouteData::Hand(vec![DeckOffset(0)])],
                    rest: RevealRemainder::Trash,
                },
            ],
        );
        assert!(
            evs.iter().any(|e| matches!(
                e,
                ClientEvent::Moved { from: Zone::DeckTop, to: Zone::Trash, cards, .. }
                    if cards.len() == 1 && cards[0].is_some()
            )),
            "the trashed rest is logged, named: {evs:?}"
        );
    }

    #[test]
    fn play_from_revealed_logs_the_rest_to_hand() {
        // The rest_to_hand branch of owned reveal routing (named — post-reveal public).
        let reg = crate::card_registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.memory = 10;
        // deck top = last: reveal 2 → offsets [0]=ST1-03(top), [1]=ST1-02
        g.players[0].deck = vec!["ST1-02".into(), "ST1-03".into()];
        let evs = events_of(
            &mut g,
            &reg,
            vec![
                crate::OpData::BeginReveal { player: 0, n: 2 },
                crate::OpData::Simultaneous(crate::SimultaneousData::PlayWithoutPaying {
                    sources: vec![DeckOffset(0)]
                        .into_iter()
                        .map(|offset| crate::PlaySourceData::Revealed {
                            batch: RevealBatch::new(0),
                            offset,
                        })
                        .collect(),
                    trigger_on_play: true,
                    enters_suspended: false,
                    then_grant: None,
                }),
                crate::OpData::RouteRevealed {
                    batch: RevealBatch::new(0),
                    routes: vec![],
                    rest: RevealRemainder::Hand,
                },
            ],
        );
        assert!(
            evs.iter().any(|e| matches!(
                e,
                ClientEvent::Moved { from: Zone::DeckTop, to: Zone::Hand, cards, .. }
                    if cards == &vec![Some("ST1-02".to_string())]
            )),
            "the unchosen revealed card's trip to the hand is logged: {evs:?}"
        );
    }

    static LV5_GREEN: CardDef = CardDef {
        number: "T-LV5G",
        name: "Fivemon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        ..CardDef::EMPTY
    };
    static LV6_GREEN: CardDef = CardDef {
        number: "T-LV6G",
        name: "Sixmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        // accepts a green Lv.5 source.
        digivolve: &[DigivolveReq {
            colors: &[Color::Green],
            level: Some(5),
            cost: 4,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        }],
        ..CardDef::EMPTY
    };

    // E: the owned reveal batch reveals N, digivolves the target into the chosen
    // revealed Lv.6 green (free), and sends the rest to the deck bottom. Revert the
    // `digivolve_line_ok` re-validation (or the digivolve call) and the target isn't digivolved.
    #[test]
    fn digivolve_from_revealed_digivolves_chosen_rest_to_bottom() {
        let reg = Registry::new(vec![&LV5_GREEN, &LV6_GREEN]);
        let mut g = Game::new();
        g.players[0].battle.push(bare_inst(1, &["T-LV5G"]));
        // deck bottom→top = [T-FILL, T-Y(offset2), T-X(offset1), T-LV6G(offset0)] (Vec tail = top).
        // T-FILL sits below the revealed 3 so the §8-1-3 bonus draw (after the digivolve) consumes
        // it, leaving the "rest to bottom" ordering check undisturbed by the draw.
        g.players[0].deck = vec!["T-FILL".into(), "T-Y".into(), "T-X".into(), "T-LV6G".into()];
        let evs = events_of_with_answers(
            &mut g,
            &reg,
            vec![
                crate::OpData::BeginReveal { player: 0, n: 3 },
                crate::OpData::DigivolveRevealed {
                    batch: RevealBatch::new(0),
                    offset: DeckOffset(0),
                    target: 1,
                },
                crate::OpData::RouteRevealed {
                    batch: RevealBatch::new(0),
                    routes: vec![],
                    rest: RevealRemainder::DeckBottom,
                },
            ],
            &[Answer::Indices(vec![0, 1])],
        );
        assert_eq!(
            g.players[0].battle[0].stack(),
            vec!["T-LV5G".to_string(), "T-LV6G".to_string()],
            "target digivolved into the revealed Lv.6"
        );
        assert!(
            evs.iter()
                .any(|e| matches!(e, ClientEvent::Revealed { player: 0, .. })),
            "revealed fact: {evs:?}"
        );
        assert!(
            evs.iter()
                .any(|e| matches!(e, ClientEvent::Digivolved { .. })),
            "digivolved fact: {evs:?}"
        );
        // The bonus draw takes the only unrevealed card, T-FILL, before X/Y return to the bottom.
        assert_eq!(
            g.players[0].deck,
            vec!["T-Y".to_string(), "T-X".to_string()],
            "rest at deck bottom in revealed top→bottom order; §8-1-3 draw consumed T-FILL"
        );
        // A None offset digivolves nothing; all revealed go to the bottom.
        let mut g2 = Game::new();
        g2.players[0].battle.push(bare_inst(1, &["T-LV5G"]));
        g2.players[0].deck = vec!["T-LV6G".into()];
        events_of(
            &mut g2,
            &reg,
            vec![
                crate::OpData::BeginReveal { player: 0, n: 1 },
                crate::OpData::ReturnRevealed {
                    batch: RevealBatch::new(0),
                    to_top_offsets: vec![],
                },
            ],
        );
        assert_eq!(g2.players[0].battle[0].stack().len(), 1, "no digivolve");
        assert_eq!(
            g2.players[0].deck,
            vec!["T-LV6G".to_string()],
            "back to deck"
        );
    }

    // Review (BUG 2 follow-up): `play_from_revealed` routing the unchosen revealed cards to
    // the hand is an EFFECT-driven hand-add (§M8 / Q1658), so it must enqueue the
    // `When::CardAddedToHand` observers like every other effect hand-add choke. A field instance
    // carrying that observer must get a PendingEffect. Revert the `if added_to_hand` enqueue in
    // `play_from_revealed` and `pending` stays empty here → this fails.
    #[test]
    fn selected_play_enters_before_the_rest_is_routed_and_hand_adds_once() {
        static CARD: CardDef = CardDef {
            number: "T-REVEAL-PAY",
            name: "Played",
            card_type: CardType::Digimon,
            play_cost: CardNumber::new(4),
            ..CardDef::EMPTY
        };
        static OBS: CardDef = CardDef {
            number: "T-REVEAL-OBS",
            name: "Observer",
            card_type: CardType::Tamer,
            effects: &[
                Effect::new(
                    When::CardAddedToHand,
                    EffectBox {
                        turn: TurnScope::Unmarked,
                        active_at: EffectLocation::Top,
                        uses_per_turn: 0,
                        condition: None,
                        run: |_| Ok(crate::OutcomeData::Nothing),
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
                            // The play is processed before the rest is routed (§15-1-2): the
                            // Would window still sees an empty hand.
                            assert_eq!(ctx.game.hand_len(ctx.controller), 0);
                            assert_eq!(ctx.game.trash(ctx.controller).len(), 0);
                            Ok(crate::OutcomeData::Nothing)
                        },
                    },
                ),
            ],
            ..CardDef::EMPTY
        };
        let registry = Registry::new(vec![&CARD, &OBS]);
        let mut game = Game::new();
        game.memory = 4;
        game.next_iid = 2;
        game.players[0].battle = vec![Instance::new(1, vec![OBS.number.into()])];
        game.players[0].deck = vec![OBS.number.into(), CARD.number.into(), CARD.number.into()];
        let mut sim = Sim::new(&mut game, &registry, &[]);
        let report = (|| -> Result<OpReport, NeedDecision> {
            let batch = RevealBatch::new(sim.begin_owned_deck_reveal(0, 3)?);
            let report = sim.play_owned_card(batch, 0, Payment::FULL, false, true, false, 0)?;
            sim.route_owned_revealed(batch, vec![], None, RevealRemainder::Hand, 0, 0)?;
            Ok(report)
        })()
        .unwrap();
        assert_eq!(report.new_instance(), Some(2));
        assert_eq!(sim.game.memory, 0);
        assert_eq!(sim.game.players[0].hand, [CARD.number, OBS.number]);
        let counts: Vec<_> = sim
            .game
            .pending
            .iter()
            .filter_map(|pe| {
                if let crate::LiveEvent::CardAddedToHand { count, .. } = pe.event {
                    Some(count)
                } else {
                    None
                }
            })
            .collect();
        assert_eq!(counts, [2]);
        assert!(sim.game.owned_reveals.iter().all(Option::is_none));
    }

    #[test]
    fn reveal_rest_to_hand_enqueues_card_added_to_hand_observer() {
        static OBS: CardDef = CardDef {
            number: "T-CAH-OBS",
            name: "HandObserver",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(4),
            dp: CardNumber::new(4000),
            effects: &[Effect::new(
                When::CardAddedToHand,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Draw {
                            player: ctx.controller,
                            n: 1,
                        }]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&OBS]);
        let mut g = Game::new();
        // Two cards on top of the deck → both revealed, both routed to hand (play_offset None).
        g.players[0].deck = vec!["T-A".into(), "T-B".into()];
        g.players[0].battle.push(Instance {
            iid: 1,
            stack: vec!["T-CAH-OBS".into()],
            links: Vec::new(),
            suspended: false,
            installed: Vec::new(),
            buffs: Vec::new(),
            played_this_turn: false,
            entered_turn: 0,
            entered_by_effect: false,
            digivolved_by_effect: false,
        });
        let mut sim = Sim::new(&mut g, &reg, &[]);
        // M7: nothing played (empty offsets), the rest revealed cards routed to
        // the hand (M12 routing struct).
        (|| -> Result<OpReport, NeedDecision> {
            let batch = RevealBatch::new(sim.begin_owned_deck_reveal(0, 2)?);
            let report = crate::OpReportData::Failed;
            sim.route_owned_revealed(batch, vec![], None, RevealRemainder::Hand, 0, 1)?;
            Ok(report)
        })()
        .expect("enqueue-only, no decision");
        assert!(
            sim.game.pending.iter().any(|pe| pe.source == "T-CAH-OBS"),
            "When::CardAddedToHand observer must be enqueued when revealed cards go to the hand"
        );
    }

    // A reveal-then-play plays its chosen card FROM THE DECK — the broadcast
    // `Event::PlayedByEffect` this producer enqueues must carry `from_zone:
    // Some(PlayedFrom::Deck)`, so a "from your trash"-scoped reactor stays closed for it while
    // the provenance stays readable. Mutate the site's threaded source to `None` → this fails.
    #[test]
    fn reveal_then_play_broadcast_carries_deck_source() {
        static PBE_OBS: CardDef = CardDef {
            number: "T-PBE-OBS",
            name: "PlayObserver",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(4),
            dp: CardNumber::new(4000),
            effects: &[Effect::new(
                When::WhenPlayedByEffect,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |_| Ok(crate::OutcomeData::Nothing),
                },
            )],
            ..CardDef::EMPTY
        };
        static PLAYED: CardDef = CardDef {
            number: "T-PLAYED",
            name: "Playedmon",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(3),
            dp: CardNumber::new(3000),
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&PBE_OBS, &PLAYED]);
        let mut g = Game::new();
        g.next_iid = 10;
        // Deck top = Vec tail: reveal 2 → revealed[0] = "T-PLAYED", played via offset 0.
        g.players[0].deck = vec!["T-A".into(), "T-PLAYED".into()];
        g.players[0]
            .battle
            .push(crate::sim::under_cards::bare_inst(1, &["T-PBE-OBS"]));
        let mut sim = Sim::new(&mut g, &reg, &[]);
        (|| -> Result<OpReport, NeedDecision> {
            let batch = RevealBatch::new(sim.begin_owned_deck_reveal(0, 2)?);
            let report =
                sim.play_owned_card(batch, 0, Payment::WithoutPaying, false, true, false, 1)?;
            sim.route_owned_revealed(batch, vec![], None, RevealRemainder::DeckBottom, 0, 1)?;
            Ok(report)
        })()
        .expect("a free reveal-play pauses nothing");
        assert!(
            sim.game.pending.iter().any(|pe| pe
                .event
                .effect_plays()
                .any(|play| play.from_zone == Some(PlayedFrom::Deck))),
            "the reveal-play broadcast must carry the Deck source"
        );
    }
}
