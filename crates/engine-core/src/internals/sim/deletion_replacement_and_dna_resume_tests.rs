//! (BT17) — engine-mechanism tests. Each drives the REAL engine path and FAILS if the
//! mechanism is reverted (no fixture masks the logic). Throwaway `CardDef` statics + the public
//! `Engine`/`Sim` surface, inspecting `pub(crate)` state.

use crate::*;

// ───────────────────────────── shared test-card builders ─────────────────────────────

const fn dgm(number: &'static str, colors: &'static [Color], level: u8, dp: i32) -> CardDef {
    CardDef {
        number,
        name: number,
        card_type: CardType::Digimon,
        colors,
        level: CardNumber::new(level),
        dp: CardNumber::new(dp),
        play_cost: CardNumber::new(level as i32),
        ..CardDef::EMPTY
    }
}

const fn tamer(number: &'static str, colors: &'static [Color]) -> CardDef {
    CardDef {
        number,
        name: number,
        card_type: CardType::Tamer,
        colors,
        ..CardDef::EMPTY
    }
}

fn on_field(iid: Iid, cards: &[&str]) -> Instance {
    Instance {
        iid,
        stack: cards
            .iter()
            .map(|c| StackCard::up((c.to_string()).into()))
            .collect(),
        links: Vec::new(),
        suspended: false,
        installed: Vec::new(),
        buffs: Vec::new(),
        played_this_turn: false,
        entered_turn: 0,
        entered_by_effect: false,
        digivolved_by_effect: false,
    }
}

fn main_game() -> Game {
    let mut g = Game::new();
    g.turn = 0;
    g.phase = Phase::Main;
    g.turn_count = 2;
    g.memory = 10;
    g.next_iid = 50;
    g
}

fn events_of(g: &mut Game, reg: &Registry, ops: Vec<Op>) -> Vec<ClientEvent> {
    let answers = [Answer::Indices(vec![0, 1])];
    let mut sim = crate::sim::Sim::new(g, reg, &answers);
    sim.apply_sequence(ops, None, 0, 0).expect("no pause");
    sim.take_events().to_vec()
}

// ════════════════════════════════ N1 — trash-zone WouldBeDeleted prevent ════════════════════════════════

// The leaving Digimon — a Lv4 [DexDorugamon]-shape on player 0's board.
static N1_LEAVER: CardDef = dgm("N1LEAVER", &[Color::Purple], 4, 4000);
// The Lv5 evolution that the trash card digivolves the leaver INTO (a valid digivolve line from N1LEAVER).
static N1_EVO: CardDef = CardDef {
    digivolve: &[DigivolveReq {
        name: Some("N1LEAVER"),
        cost: 2,
        level: Some(4),
        ..DigivolveReq::EMPTY
    }],
    effects: &[Effect::new(
        When::WouldLeaveBoard,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Trash,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                let crate::LiveEvent::WouldLeaveBoard { members } = &ctx.event else {
                    return Ok(crate::OutcomeData::Nothing);
                };
                let Some(iid) = members.first().map(|member| member.iid.clone()) else {
                    return Ok(crate::OutcomeData::Nothing);
                };
                // Confirm this copy still sits in the controller's trash (Q2246-style), find its index.
                let Some(trash_index) = ctx
                    .game
                    .trash(ctx.controller)
                    .iter()
                    .position(|c| c == "N1EVO")
                else {
                    return Ok(crate::OutcomeData::Nothing);
                };
                Ok(crate::OutcomeData::Prevent(crate::PendingReplacementData {
                    cost_sequence: vec![crate::OpData::EffectDigivolveFromTrash {
                        target: iid.clone(),
                        trash_index,
                        payment: Payment::Specified(0),
                        controller: 0,
                        requirements: RequirementMode::IGNORE_ALL,
                        lines: LineScope::PrintedRequirements,
                        line_cost_cap: None,
                    }],
                    replace: crate::ReplaceData::PreventLeaves { targets: vec![iid] },
                }))
            },
        },
    )],
    ..dgm("N1EVO", &[Color::Purple], 5, 6000)
};

#[test]
fn n1_trash_card_prevents_deletion_by_digivolving_leaver_into_itself() {
    let reg = Registry::new(vec![&N1_LEAVER, &N1_EVO]);
    let mut g = main_game();
    g.players[0].battle.push(on_field(9, &["N1LEAVER"])); // the leaver
    g.players[0].trash = vec!["N1EVO".into()]; // the [Trash] responder sits in the trash
    g.players[0].deck = vec!["N1LEAVER".into(); 3]; // §8-1-3 digivolve draw source
    {
        let mut sim = crate::sim::Sim::new(&mut g, &reg, &[]);
        // An EFFECT deletion of the leaver — the trash responder must PREVENT it (returns false).
        let deleted = sim
            .delete(9, Cause::Effect, Some(1), None, 0)
            .expect("delete");
        assert!(
            !deleted,
            "the trash WouldBeDeleted responder prevented the deletion"
        );
    }
    // The leaver SURVIVES, now digivolved into N1EVO (top), and the trash card left the trash.
    let (p, ix) = crate::find_instance(&g, 9).expect("leaver still on the board");
    assert_eq!(
        g.players[p].battle[ix].stack_top().map(String::as_str),
        Some("N1EVO"),
        "the leaver digivolved into the trash card"
    );
    assert!(
        !g.players[0]
            .trash
            .iter()
            .any(|card| card.number() == &"N1EVO".to_string()),
        "the trash card was consumed by the prevent"
    );
}

#[test]
fn n1_no_trash_responder_lets_the_deletion_through() {
    // REVERT-PROOF: without the trash card present, the same delete succeeds — so the 4th scan is
    // what saves the leaver above (not some unrelated immunity).
    let reg = Registry::new(vec![&N1_LEAVER, &N1_EVO]);
    let mut g = main_game();
    g.players[0].battle.push(on_field(9, &["N1LEAVER"]));
    g.players[0].trash = Vec::new(); // no responder in the trash
    let mut sim = crate::sim::Sim::new(&mut g, &reg, &[]);
    let deleted = sim
        .delete(9, Cause::Effect, Some(1), None, 0)
        .expect("delete");
    assert!(deleted, "no trash responder → the deletion goes through");
}

// ════════════════════════════════ N1-ext — Op::DnaDigivolveFromTrash ════════════════════════════════

static N1X_SRC_A: CardDef = dgm("N1XA", &[Color::Purple], 6, 11000);
static N1X_SRC_B: CardDef = dgm("N1XB", &[Color::Yellow], 6, 11000);
// The DNA card sitting in the trash (its DNA req accepts the two Lv6 sources, cost 0).
static N1X_DNA: CardDef = CardDef {
    dna: &[DnaReq {
        left: DnaSourceSpec {
            level: Some(6),
            color: None,
        },
        right: DnaSourceSpec {
            level: Some(6),
            color: None,
        },
        cost: 0,
    }],
    ..dgm("N1XDNA", &[Color::Purple], 7, 15000)
};

#[test]
fn n1ext_dna_digivolve_from_trash_merges_two_sources_under_the_trash_card() {
    let reg = Registry::new(vec![&N1X_SRC_A, &N1X_SRC_B, &N1X_DNA]);
    let mut g = main_game();
    g.players[0].battle.push(on_field(1, &["N1XA"]));
    g.players[0].battle.push(on_field(2, &["N1XB"]));
    g.players[0].trash = vec!["N1XDNA".into()];
    g.players[0].deck = vec!["N1XA".into(); 3];
    let evs = events_of(
        &mut g,
        &reg,
        vec![crate::OpData::DnaDigivolveFromTrash {
            trash_idx: 0,
            sources: [1, 2],
        }],
    );
    // The DNA card left the trash and is now the top of a merged battle instance.
    assert!(
        !g.players[0]
            .trash
            .iter()
            .any(|card| card.number() == &"N1XDNA".to_string()),
        "DNA card left the trash"
    );
    let merged = g.players[0]
        .battle
        .iter()
        .find(|i| i.stack_top().map(String::as_str) == Some("N1XDNA"))
        .expect("merged DNA instance exists");
    assert!(
        merged.stack().len() >= 3,
        "two sources merged under the DNA card"
    );
    assert!(
        evs.iter()
            .any(|e| matches!(e, ClientEvent::Digivolved { .. })),
        "a Digivolved fact was emitted"
    );
}

static N1X_SRC_LV5: CardDef = dgm("N1XB5", &[Color::Yellow], 5, 6000);

#[test]
fn n1ext_dna_from_trash_noop_when_req_does_not_match() {
    // REVERT-PROOF: a source whose level doesn't satisfy the req → no merge (the cost isn't wasted).
    let reg = Registry::new(vec![&N1X_SRC_A, &N1X_SRC_LV5, &N1X_DNA]);
    let mut g = main_game();
    g.players[0].battle.push(on_field(1, &["N1XA"])); // Lv6 (ok)
    g.players[0].battle.push(on_field(2, &["N1XB5"])); // Lv5 (fails the Lv6/Lv6 req both ways)
    g.players[0].trash = vec!["N1XDNA".into()];
    let evs = events_of(
        &mut g,
        &reg,
        vec![crate::OpData::DnaDigivolveFromTrash {
            trash_idx: 0,
            sources: [1, 2],
        }],
    );
    assert!(
        g.players[0]
            .trash
            .iter()
            .any(|card| card.number() == &"N1XDNA".to_string()),
        "no matching req → the DNA card stays in the trash"
    );
    assert!(
        !evs.iter()
            .any(|e| matches!(e, ClientEvent::Digivolved { .. })),
        "no Digivolved fact when the req fails"
    );
}

// ════════════════════════════════ N2 — Event::AnyPlayed.from_digivolution ════════════════════════════════

// A board observer that reacts to `When::WhenPlayed` and gains 1 memory ONLY when the play was
// `from_digivolution`. If the flag were ignored, it would fire on every play.
static N2_OBSERVER: CardDef = CardDef {
    effects: &[Effect::new(
        When::WhenPlayed,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                let from_digivolution = ctx
                    .event
                    .digimon_plays()
                    .any(crate::CardPlayData::from_digivolution);
                if from_digivolution {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::GainMemory {
                            player: ctx.controller,
                            delta: 1,
                        },
                    ]))
                } else {
                    Ok(crate::OutcomeData::Nothing)
                }
            },
        },
    )],
    ..dgm("N2OBS", &[Color::Blue], 5, 7000)
};
// The card that gets played out from under a host's digivolution cards.
static N2_UNDER: CardDef = dgm("N2UNDER", &[Color::Blue], 3, 3000);
// A host carrying N2UNDER as a digivolution card.
static N2_HOST: CardDef = dgm("N2HOST", &[Color::Blue], 4, 5000);

#[test]
fn n2_play_from_digivolution_cards_sets_the_flag() {
    let reg = Registry::new(vec![&N2_OBSERVER, &N2_UNDER, &N2_HOST]);
    let mut g = main_game();
    g.players[0].battle.push(on_field(1, &["N2OBS"])); // the observer
    g.players[0]
        .battle
        .push(on_field(2, &["N2UNDER", "N2HOST"])); // host with N2UNDER underneath (idx 0)
    g.players[0].deck = vec!["N2OBS".into(); 3];
    g.memory = 0; // below the §1-4-2 cap so the observer's gain is observable
    let before = g.memory;
    // Play the under-card (stack_index 0) out as a Digimon → `from_digivolution: true`.
    let mut sim = crate::sim::Sim::new(&mut g, &reg, &[]);
    sim.play_under_card_as_digimon(2, 0, Payment::WithoutPaying, true, None, false, 0)
        .expect("play under");
    sim.settle().expect("settle");
    drop(sim);
    assert!(
        g.memory > before,
        "the observer gained memory (from_digivolution play)"
    );
}

#[test]
fn n2_normal_play_from_hand_does_not_set_the_flag() {
    // REVERT-PROOF: a hard play from hand of the SAME card must NOT fire the observer.
    let reg = Registry::new(vec![&N2_OBSERVER, &N2_UNDER]);
    let mut g = main_game();
    g.players[0].battle.push(on_field(1, &["N2OBS"]));
    g.players[0].hand = vec!["N2UNDER".into()];
    g.players[0].deck = vec!["N2OBS".into(); 3];
    g.memory = 0; // below the §1-4-2 cap: a clamped-away gain must not fake observer silence
    let before = g.memory;
    let mut e = Engine::new(g, &reg);
    let _ = e.act(Action::PlayFromHand { player: 0, idx: 0 });
    assert_eq!(
        e.committed().memory,
        before - 3, // only the play cost was paid; the observer did NOT gain memory
        "a normal play-from-hand leaves from_digivolution false (observer silent)"
    );
}

// ════════════════════════════════ N3 — Event::UnderPlaced.tamer + When::TamerUnderPlaced ════════════════════════════════

static N3_TAMER_CARD: CardDef = tamer("N3TAMER", &[Color::Purple]);
// The host Digimon whose own `When::WhenUnderPlaced` reacts ONLY when a TAMER was placed under it.
static N3_HOST: CardDef = CardDef {
    effects: &[Effect::new(
        When::WhenUnderPlaced,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                let crate::LiveEvent::UnderPlaced { tamer, .. } = ctx.event else {
                    return Ok(crate::OutcomeData::Nothing);
                };
                if tamer {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::GainMemory {
                            player: ctx.controller,
                            delta: 1,
                        },
                    ]))
                } else {
                    Ok(crate::OutcomeData::Nothing)
                }
            },
        },
    )],
    ..dgm("N3HOST", &[Color::Purple], 4, 5000)
};
// A SEPARATE board observer (a Tamer) reacting to `When::TamerUnderPlaced` (BT17-090 shape).
static N3_OBSERVER: CardDef = CardDef {
    effects: &[Effect::new(
        When::TamerUnderPlaced,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::GainMemory {
                        player: ctx.controller,
                        delta: 1,
                    },
                ]))
            },
        },
    )],
    ..tamer("N3OBS", &[Color::Purple])
};

#[test]
fn n3_tamer_placed_under_digimon_fires_self_and_board_observer() {
    let reg = Registry::new(vec![&N3_TAMER_CARD, &N3_HOST, &N3_OBSERVER]);
    let mut g = main_game();
    g.players[0].battle.push(on_field(1, &["N3HOST"])); // host with the self-trigger
    g.players[0].battle.push(on_field(2, &["N3TAMER"])); // the Tamer to place under the host
    g.players[0].battle.push(on_field(3, &["N3OBS"])); // the board observer Tamer
    g.memory = 0; // below the §1-4-2 cap so both +1 gains are observable
    let before = g.memory;
    // The two distinct reactors raise the pending picker — pre-answer "ask each"
    // (the len sentinel) so the drain keeps the pre-picker default order.
    let answers = [Answer::Number(2)];
    let mut sim = crate::sim::Sim::new(&mut g, &reg, &answers);
    // Place the Tamer (iid 2) under the host (iid 1) via Mind Link (Tamer → Digimon's bottom).
    sim.apply_sequence(
        vec![crate::OpData::MindLink { tamer: 2, host: 1 }],
        None,
        0,
        0,
    )
    .expect("mind link");
    sim.settle().expect("settle");
    drop(sim);
    // BOTH reactors fired (host self-trigger +1, board observer +1) → +2 memory total.
    assert_eq!(
        g.memory - before,
        2,
        "host self-trigger AND board observer both fired for the Tamer placement"
    );
}

#[test]
fn n3_digimon_under_card_does_not_fire_the_tamer_reactors() {
    // REVERT-PROOF: placing a DIGIMON under the host (not a Tamer) must NOT fire either reactor.
    let reg = Registry::new(vec![&N3_HOST, &N3_OBSERVER, &N2_UNDER]);
    let mut g = main_game();
    g.players[0].battle.push(on_field(1, &["N3HOST"]));
    g.players[0].battle.push(on_field(3, &["N3OBS"]));
    g.players[0].trash = vec!["N2UNDER".into()]; // a Digimon to place under
    let before = g.memory;
    let mut sim = crate::sim::Sim::new(&mut g, &reg, &[]);
    sim.apply_sequence(
        vec![crate::OpData::PlaceTrashCardsUnder {
            order: PlacementOrder::Choose,
            player: 0,
            host: 1,
            indices: vec![0],
            below_top: false,
        }],
        None,
        0,
        0,
    )
    .expect("place under");
    sim.settle().expect("settle");
    drop(sim);
    assert_eq!(
        g.memory, before,
        "a Digimon under-card fires neither Tamer reactor"
    );
}

// ════════════════════════════════ N4 — SumAxis::Level ════════════════════════════════

// A `[Main]` card that deletes opponent Digimon up to 4 LEVELS' total worth.
static N4_DELETER: CardDef = CardDef {
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                static P: PromptRef = PromptRef::new("level-delete", "", "", "");
                let chosen =
                    ctx.pick_sum_capped_level_prompt(crate::FilterData::opponent_digimon(), 4, &P)?;
                Ok(crate::OutcomeData::Sequence(
                    chosen
                        .into_iter()
                        .map(|iid| crate::OpData::Delete { iid })
                        .collect(),
                ))
            },
        },
    )],
    ..dgm("N4DEL", &[Color::Red], 5, 7000)
};
static N4_LV3: CardDef = dgm("N4LV3", &[Color::Blue], 3, 3000);
static N4_LV4: CardDef = dgm("N4LV4", &[Color::Blue], 4, 5000);
// A level-less Digimon (a Tamer treated as a Digimon would be level-less; model via `level: None`).
static N4_LVLESS: CardDef = CardDef {
    level: CardNumber::ABSENT,
    ..dgm("N4LVLESS", &[Color::Blue], 0, 1000)
};

#[test]
fn n4_level_axis_caps_on_summed_levels_and_excludes_level_less() {
    let reg = Registry::new(vec![&N4_DELETER, &N4_LV3, &N4_LV4, &N4_LVLESS]);
    let mut g = main_game();
    g.players[0].battle.push(on_field(1, &["N4DEL"]));
    g.players[1].battle.push(on_field(10, &["N4LV3"])); // level 3
    g.players[1].battle.push(on_field(11, &["N4LVLESS"])); // level-less (Q2807 — can't be chosen)
    g.players[0].deck = vec!["N4DEL".into(); 3];
    let mut e = Engine::new(g, &reg);
    let r = e.act(Action::ActivateMain { iid: 1 });
    // The pick must be raised on the LEVEL axis, and the level-less option must be EXCLUDED.
    assert_eq!(r, StepResult::AwaitDecision);
    let d = e.decision().expect("decision");
    match d.kind.selection_kind() {
        DecisionKind::ChooseDigimonSumCapped {
            options,
            dp_cap,
            axis,
            ..
        } => {
            assert_eq!(*axis, SumAxis::Level, "the LEVEL axis (N4)");
            assert_eq!(*dp_cap, 4, "cap is 4 levels");
            assert!(options.contains(&10), "the Lv3 is selectable");
            assert!(
                !options.contains(&11),
                "the level-less Digimon is EXCLUDED (Q2807)"
            );
        }
        other => panic!("expected ChooseDigimonSumCapped, got {other:?}"),
    }
    // Choose the Lv3 (sum 3 ≤ 4) → it is deleted.
    let r = e.answer_choice(Answer::Iids(vec![10]));
    assert_eq!(r, StepResult::Idle);
    assert!(
        !e.committed().players[1].battle.iter().any(|i| i.iid == 10),
        "Lv3 deleted"
    );
}

// ════════════════════════════════ N5 — Op::WinGame ════════════════════════════════

#[test]
fn n5_win_game_sets_the_winner() {
    let reg = Registry::new(vec![]);
    let mut g = main_game();
    assert!(g.winner().is_none(), "no winner yet");
    let _ = events_of(&mut g, &reg, vec![crate::OpData::WinGame { player: 0 }]);
    assert_eq!(g.winner(), Some(0), "WinGame declared player 0 the winner");
    // An already-decided game is not overwritten.
    let _ = events_of(&mut g, &reg, vec![crate::OpData::WinGame { player: 1 }]);
    assert_eq!(g.winner(), Some(0), "the first declared win sticks");
}

// ════════════════════════════════ N6 — Op::TopCardToSecurity ════════════════════════════════

static N6_TOP: CardDef = dgm("N6TOP", &[Color::Yellow], 4, 5000);
static N6_UNDER: CardDef = dgm("N6UNDER", &[Color::Yellow], 3, 3000);

#[test]
fn n6_top_card_to_security_peels_top_keeps_under_cards() {
    let reg = Registry::new(vec![&N6_TOP, &N6_UNDER]);
    let mut g = main_game();
    g.players[0].battle.push(on_field(1, &["N6UNDER", "N6TOP"])); // under (idx0) + top
    let before_sec = g.players[0].security.len();
    let evs = events_of(
        &mut g,
        &reg,
        vec![crate::OpData::TopCardToSecurity { iid: 1 }],
    );
    // The instance SURVIVES, de-formed to the under-card; the top went to security (face down).
    let inst = g.players[0]
        .battle
        .iter()
        .find(|i| i.iid == 1)
        .expect("instance survives");
    assert_eq!(
        inst.stack(),
        vec!["N6UNDER".to_string()],
        "under-card remains as the new top"
    );
    assert_eq!(
        g.players[0].security.len(),
        before_sec + 1,
        "the top entered security"
    );
    assert!(
        evs.iter().any(|e| matches!(
            e,
            ClientEvent::Moved {
                to: Zone::Security,
                ..
            }
        )),
        "a Moved→Security fact was emitted"
    );
}

#[test]
fn n6_lone_card_is_not_a_stacked_top_and_stays_on_the_field() {
    // §4-7-1/2, Q1840: a lone card is not stacked, so nothing moves.
    let reg = Registry::new(vec![&N6_TOP]);
    let mut g = main_game();
    g.players[0].battle.push(on_field(1, &["N6TOP"]));
    g.players[0].deck = vec!["N6TOP".into(); 3];
    let _ = events_of(
        &mut g,
        &reg,
        vec![crate::OpData::TopCardToSecurity { iid: 1 }],
    );
    let (player, index) = crate::find_instance(&g, 1).expect("the lone-card Digimon stays");
    assert_eq!(g.players[player].battle[index].stack(), &["N6TOP"]);
    assert!(g.players[0].security.is_empty());
    assert!(g.players[0].trash.is_empty());
}

// ════════════════════════════════ — stack-name aggregation ════════════════════════════════

// A Lv3 under-card whose name the host gains.
static S32_LV3_NAME: CardDef = dgm("S32KOROMON", &[Color::White], 3, 2000);
// A Lv5 under-card whose name the host does NOT gain (> Lv3).
static S32_LV5_NAME: CardDef = dgm("S32BIG", &[Color::White], 5, 8000);
// The host that "gains all the names of level 3 or lower cards in its digivolution cards".
static S32_HOST: CardDef = CardDef {
    gains_low_level_stack_names: Some(TurnScope::Always),
    ..dgm("S32HOST", &[Color::White], 4, 5000)
};

#[test]
fn s32_host_gains_low_level_stack_names_only() {
    let reg = Registry::new(vec![&S32_LV3_NAME, &S32_LV5_NAME, &S32_HOST]);
    let mut g = main_game();
    // Stack: [Lv3, Lv5, host] — the host gains the Lv3 name but NOT the Lv5 one.
    g.players[0]
        .battle
        .push(on_field(1, &["S32KOROMON", "S32BIG", "S32HOST"]));
    assert!(
        crate::name_matches_is(&g, &reg, 1, "S32KOROMON"),
        "the host gains the Lv3 under-card's name"
    );
    assert!(
        !crate::name_matches_is(&g, &reg, 1, "S32BIG"),
        "the host does NOT gain the Lv5 under-card's name (> Lv3)"
    );
    // The host's own printed name still matches.
    assert!(
        crate::name_matches_is(&g, &reg, 1, "S32HOST"),
        "own name still matches"
    );
}

#[test]
fn s32_without_the_flag_no_name_aggregation() {
    // REVERT-PROOF: a host WITHOUT the flag does not gain its under-cards' names.
    static PLAIN_HOST: CardDef = dgm("S32PLAIN", &[Color::White], 4, 5000);
    let reg = Registry::new(vec![&S32_LV3_NAME, &PLAIN_HOST]);
    let mut g = main_game();
    g.players[0]
        .battle
        .push(on_field(1, &["S32KOROMON", "S32PLAIN"]));
    assert!(
        !crate::name_matches_is(&g, &reg, 1, "S32KOROMON"),
        "no flag → no under-card name aggregation"
    );
}

// ════════════════════════════════ — RuleLock::OpponentTamerOnPlay ════════════════════════════════

// A Tamer whose `[On Play]` gains its controller 5 memory — used to detect whether `[On Play]` fired.
static S33_OPP_TAMER: CardDef = CardDef {
    effects: &[Effect::new(
        When::OnPlay,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::GainMemory {
                        player: ctx.controller,
                        delta: 5,
                    },
                ]))
            },
        },
    )],
    ..tamer("S33OPPTAMER", &[Color::White])
};
// The [Eosmon]-shaped lock holder: while it is live, the OPPONENT's Tamers' `[On Play]` don't activate.
static S33_EOSMON: CardDef = dgm("エオスモン", &[Color::White], 5, 7000);
static S33_LOCK: CardDef = CardDef {
    rules: &[RuleEffect {
        active_at: ActiveAt::Top,
        turn: TurnScope::Always,
        lock: RuleLock::OpponentTamerOnPlay,
        // Live only while the holder controls an [Eosmon] (the printed "while you have [Eosmon]").
        condition: Some(|ctx| {
            ctx.game.battle(ctx.controller).any(|i| {
                i.stack()
                    .last()
                    .and_then(StackCard::face_up)
                    .map(String::as_str)
                    == Some("エオスモン")
            })
        }),
    }],
    ..dgm("S33LOCK", &[Color::White], 4, 5000)
};

#[test]
fn s33_opponent_tamer_on_play_suppressed_while_eosmon_present() {
    let reg = Registry::new(vec![&S33_OPP_TAMER, &S33_EOSMON, &S33_LOCK]);
    let mut g = main_game();
    g.turn = 1; // player 1 is the turn player (the one playing the Tamer)
    g.memory = -5; // player 1's side (may act), below the cap so a clamped gain can't fake it
    // Player 0 holds the lock + an [Eosmon] → player 1's Tamer `[On Play]` is suppressed.
    g.players[0].battle.push(on_field(1, &["S33LOCK"]));
    g.players[0].battle.push(on_field(2, &["エオスモン"]));
    g.players[1].hand = vec!["S33OPPTAMER".into()];
    let before_p1 = crate::memory_from(&g, 1);
    let mut e = Engine::new(g, &reg);
    let _ = e.act(Action::PlayFromHand { player: 1, idx: 0 });
    let after_p1 = crate::memory_from(e.committed(), 1);
    // The Tamer's `[On Play]` (+5 to player 1) did NOT fire while the [Eosmon] lock is live.
    assert_ne!(
        after_p1 - before_p1,
        5,
        "the opponent Tamer's [On Play] was suppressed (no +5 memory)"
    );
}

#[test]
fn s33_without_eosmon_the_tamer_on_play_fires() {
    // REVERT-PROOF: remove the [Eosmon] → the condition is false → the Tamer's [On Play] fires (+5).
    let reg = Registry::new(vec![&S33_OPP_TAMER, &S33_EOSMON, &S33_LOCK]);
    let mut g = main_game();
    g.turn = 1;
    g.memory = -5;
    g.players[0].battle.push(on_field(1, &["S33LOCK"])); // lock present but no [Eosmon]
    g.players[1].hand = vec!["S33OPPTAMER".into()];
    let before_p1 = crate::memory_from(&g, 1);
    let mut e = Engine::new(g, &reg);
    let _ = e.act(Action::PlayFromHand { player: 1, idx: 0 });
    let after_p1 = crate::memory_from(e.committed(), 1);
    assert_eq!(
        after_p1 - before_p1,
        5,
        "with no [エオスモン], the Tamer's [On Play] fires for +5"
    );
}

// ════════════════════════════════ — When::WhenHatched ════════════════════════════════

// A Tamer reacting to "[All Turns] when your breeding area is hatched in" → +1 memory.
static S34_HATCH_OBS: CardDef = CardDef {
    effects: &[Effect::new(
        When::WhenHatched,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                let crate::LiveEvent::Hatched { player } = ctx.event else {
                    return Ok(crate::OutcomeData::Nothing);
                };
                if player == ctx.controller {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::GainMemory {
                            player: ctx.controller,
                            delta: 1,
                        },
                    ]))
                } else {
                    Ok(crate::OutcomeData::Nothing)
                }
            },
        },
    )],
    ..tamer("S34OBS", &[Color::White])
};
static S34_EGG: CardDef = CardDef {
    card_type: CardType::DigiEgg,
    level: CardNumber::new(2),
    ..dgm("S34EGG", &[Color::White], 2, 0)
};

#[test]
fn s34_hatch_fires_the_when_hatched_trigger() {
    let reg = Registry::new(vec![&S34_HATCH_OBS, &S34_EGG]);
    let mut g = main_game();
    g.players[0].battle.push(on_field(1, &["S34OBS"]));
    g.players[0].egg_deck = vec!["S34EGG".into()];
    g.players[0].breeding = Vec::new(); // empty → hatchable
    g.memory = 0; // below the §1-4-2 cap so the observer's gain is observable
    let before = g.memory;
    let mut sim = crate::sim::Sim::new(&mut g, &reg, &[]);
    assert!(sim.try_hatch(0).unwrap().is_some(), "hatch happened");
    sim.settle().expect("settle");
    drop(sim);
    assert!(g.memory > before, "the WhenHatched observer gained memory");
    assert_eq!(
        g.players[0].breeding.len(),
        1,
        "egg is in the breeding area"
    );
}

// ════════════════════════════════ — Op::BlastDnaDigivolve ════════════════════════════════

static S36_FIELD_SRC: CardDef = dgm("S36WGREY", &[Color::White], 6, 11000);
static S36_HAND_SRC: CardDef = dgm("S36MGARU", &[Color::White], 6, 11000);
// The ACE in hand whose DnaReq accepts one Lv6 + one Lv6 (cost 0).
static S36_ACE: CardDef = CardDef {
    blast_dna: Some(["S36WGREY", "S36MGARU"]),
    dna: &[DnaReq {
        left: DnaSourceSpec {
            level: Some(6),
            color: None,
        },
        right: DnaSourceSpec {
            level: Some(6),
            color: None,
        },
        cost: 0,
    }],
    ..dgm("S36ACE", &[Color::White], 7, 15000)
};

#[test]
fn s36_blast_dna_digivolve_fuses_field_and_hand_source_into_ace() {
    let reg = Registry::new(vec![&S36_FIELD_SRC, &S36_HAND_SRC, &S36_ACE]);
    let mut g = main_game();
    g.turn = 1; // a COUNTER window fires during the OPPONENT's turn (player 0 is the counter activator)
    g.players[0].battle.push(on_field(1, &["S36WGREY"])); // the field DNA source
    g.players[0].hand = vec!["S36ACE".into(), "S36MGARU".into()]; // the ACE + the hand DNA source
    g.players[0].deck = vec!["S36WGREY".into(); 3];
    let answers = [Answer::Indices(vec![0, 1])];
    let mut sim = crate::sim::Sim::new(&mut g, &reg, &answers);
    // Controller 0 activates the blast DNA (note: bypasses the turn/Main `dna_cost` gate).
    sim.apply_sequence(
        vec![crate::OpData::BlastDnaDigivolve {
            hand_index: 0,
            field_source: 1,
            hand_source: 1,
        }],
        None,
        0,
        0,
    )
    .expect("blast dna");
    sim.settle().expect("settle");
    drop(sim);
    // The ACE is now a battle instance whose stack has the field source + hand source under it.
    let ace = g.players[0]
        .battle
        .iter()
        .find(|i| i.stack_top().map(String::as_str) == Some("S36ACE"))
        .expect("ACE on the board");
    assert_eq!(
        ace.stack().len(),
        3,
        "field source + hand source merged under the ACE"
    );
    assert!(
        !g.players[0]
            .hand
            .iter()
            .any(|card| card.number() == &"S36ACE".to_string()),
        "ACE left the hand"
    );
    assert!(
        !g.players[0]
            .hand
            .iter()
            .any(|card| card.number() == &"S36MGARU".to_string()),
        "the hand DNA source left the hand"
    );
}

#[test]
fn s36_blast_dna_noop_when_req_does_not_accept_the_sources() {
    // REVERT-PROOF: a Lv5 field source doesn't satisfy the Lv6 req → no fuse, nothing leaves hand.
    static LV5: CardDef = CardDef {
        name: "S36WGREY",
        ..dgm("S36LV5", &[Color::White], 5, 6000)
    };
    let reg = Registry::new(vec![&LV5, &S36_HAND_SRC, &S36_ACE]);
    let mut g = main_game();
    g.players[0].battle.push(on_field(1, &["S36LV5"]));
    g.players[0].hand = vec!["S36ACE".into(), "S36MGARU".into()];
    let mut sim = crate::sim::Sim::new(&mut g, &reg, &[]);
    sim.apply_sequence(
        vec![crate::OpData::BlastDnaDigivolve {
            hand_index: 0,
            field_source: 1,
            hand_source: 1,
        }],
        None,
        0,
        0,
    )
    .expect("blast dna noop");
    drop(sim);
    assert!(
        g.players[0]
            .hand
            .iter()
            .any(|card| card.number() == &"S36ACE".to_string()),
        "ACE stays in hand (req unmet)"
    );
}

#[test]
fn blast_dna_runs_original_field_would_before_merging() {
    static SOURCE: CardDef = CardDef {
        effects: &[Effect::new(
            When::WouldDigivolve,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    let crate::LiveEvent::WouldDigivolve {
                        iid, sources, dna, ..
                    } = &ctx.event
                    else {
                        panic!("Would source event");
                    };
                    assert_eq!(*iid, ctx.game.test_reference(1));
                    assert_eq!(sources, &[ctx.game.test_reference(1)]);
                    assert!(*dna);
                    assert!(ctx.game.instance(&ctx.game.test_reference(1)).is_some());
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::GainMemory {
                            player: ctx.controller,
                            delta: 1,
                        },
                    ]))
                },
            },
        )],
        name: "S36WGREY",
        ..dgm("S36-WOULD", &[Color::White], 6, 11000)
    };
    let reg = Registry::new(vec![&SOURCE, &S36_HAND_SRC, &S36_ACE]);
    let mut g = main_game();
    g.turn = 1;
    g.memory = 0;
    g.players[0].battle.push(on_field(1, &["S36-WOULD"]));
    g.players[0].hand = vec!["S36ACE".into(), "S36MGARU".into()];
    g.players[0].deck = vec!["S36MGARU".into(); 3];
    let answers = [Answer::Indices(vec![0, 1])];
    let mut sim = crate::sim::Sim::new(&mut g, &reg, &answers);
    sim.apply_sequence(
        vec![crate::OpData::BlastDnaDigivolve {
            hand_index: 0,
            field_source: 1,
            hand_source: 1,
        }],
        None,
        0,
        0,
    )
    .expect("DNA");
    drop(sim);
    assert_eq!(
        g.memory, 1,
        "original field source performs Would before merge"
    );
    assert_eq!(
        g.players[0].battle[0].stack(),
        vec!["S36-WOULD", "S36MGARU", "S36ACE"]
    );
    assert_eq!(g.players[0].deck.len(), 2);
}

#[test]
fn normal_mixed_hand_dna_pays_its_printed_cost() {
    static BLUE: CardDef = dgm("S36-BLUE", &[Color::Blue], 6, 11000);
    static RED: CardDef = dgm("S36-RED", &[Color::Red], 6, 11000);
    static PAID: CardDef = CardDef {
        dna: &[DnaReq {
            left: DnaSourceSpec {
                level: Some(6),
                color: Some(Color::Red),
            },
            right: DnaSourceSpec {
                level: Some(6),
                color: Some(Color::Blue),
            },
            cost: 3,
        }],
        ..dgm("S36PAID", &[Color::White], 7, 15000)
    };
    let reg = Registry::new(vec![&BLUE, &RED, &PAID]);
    let mut g = main_game();
    g.memory = 5;
    g.players[0].battle.push(on_field(1, &["S36-BLUE"]));
    g.players[0].hand = vec!["S36PAID".into(), "S36-RED".into()];
    g.players[0].deck = vec!["S36-BLUE".into(); 3];
    let mut sim = crate::sim::Sim::new(&mut g, &reg, &[]);
    sim.apply_sequence(
        vec![crate::OpData::DnaDigivolveMixedZone {
            hand_index: 0,
            sources: [
                crate::DnaSourceData::Field(1),
                crate::DnaSourceData::Hand(1),
            ],
        }],
        None,
        0,
        0,
    )
    .expect("normal mixed DNA");
    drop(sim);
    assert_eq!(g.memory, 2);
    assert_eq!(
        g.players[0].battle[0].stack(),
        vec!["S36-BLUE", "S36-RED", "S36PAID"]
    );
    assert_eq!(g.players[0].deck.len(), 2);
}

#[test]
fn mixed_dna_does_not_replace_a_consumed_hand_material_with_a_new_copy() {
    static SOURCE: CardDef = CardDef {
        effects: &[Effect::new(
            When::WouldDigivolve,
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
                        crate::OpData::Draw {
                            player: ctx.controller,
                            n: 1,
                        },
                    ]))
                },
            },
        )],
        ..dgm("S36-REPLACE", &[Color::White], 6, 11000)
    };
    let reg = Registry::new(vec![&SOURCE, &S36_HAND_SRC, &S36_ACE]);
    let mut g = main_game();
    g.memory = 5;
    g.players[0].battle.push(on_field(1, &["S36-REPLACE"]));
    g.players[0].hand = vec!["S36ACE".into(), "S36MGARU".into()];
    g.players[0].deck = vec!["S36MGARU".into(); 3];
    let events = events_of(
        &mut g,
        &reg,
        vec![crate::OpData::DnaDigivolveMixedZone {
            hand_index: 0,
            sources: [
                crate::DnaSourceData::Field(1),
                crate::DnaSourceData::Hand(1),
            ],
        }],
    );
    assert_eq!(g.players[0].hand, ["S36ACE", "S36MGARU"]);
    assert_eq!(g.players[0].trash, ["S36MGARU"]);
    assert_eq!(
        g.players[0].deck.len(),
        2,
        "Would draw stands, no DNA bonus draw"
    );
    assert_eq!(g.players[0].battle[0].stack(), ["S36-REPLACE"]);
    assert_eq!(g.memory, 5);
    assert!(
        !events
            .iter()
            .any(|event| matches!(event, ClientEvent::Digivolved { .. }))
    );
}

#[test]
fn mixed_dna_source_loss_keeps_would_and_returns_only_the_incoming_card() {
    static SOURCE: CardDef = CardDef {
        effects: &[Effect::new(
            When::WouldDigivolve,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::GainMemory {
                            player: ctx.controller,
                            delta: 1,
                        },
                        crate::OpData::Delete {
                            iid: ctx.self_iid.clone().expect("field source"),
                        },
                    ]))
                },
            },
        )],
        ..dgm("S36-LEAVES", &[Color::White], 6, 11000)
    };
    let reg = Registry::new(vec![&SOURCE, &S36_HAND_SRC, &S36_ACE]);
    let mut g = main_game();
    g.memory = 5;
    g.players[0].battle.push(on_field(1, &["S36-LEAVES"]));
    g.players[0].hand = vec!["S36ACE".into(), "S36MGARU".into()];
    g.players[0].deck = vec!["S36MGARU".into(); 3];
    let events = events_of(
        &mut g,
        &reg,
        vec![crate::OpData::DnaDigivolveMixedZone {
            hand_index: 0,
            sources: [
                crate::DnaSourceData::Field(1),
                crate::DnaSourceData::Hand(1),
            ],
        }],
    );
    assert_eq!(g.players[0].hand, ["S36ACE", "S36MGARU"]);
    assert_eq!(g.players[0].trash, ["S36-LEAVES"]);
    assert_eq!(g.players[0].deck.len(), 3);
    assert!(g.players[0].battle.is_empty());
    assert_eq!(g.memory, 6);
    assert!(
        !events
            .iter()
            .any(|event| matches!(event, ClientEvent::Digivolved { .. }))
    );
}

#[test]
fn mixed_dna_restores_nested_would_without_repaying_or_rebinding_material() {
    static PICK: PromptRef = PromptRef::new("Trash one hand material", "", "", "");
    static SOURCE: CardDef = CardDef {
        effects: &[Effect::new(
            When::WouldDigivolve,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::then_sequence(
                        vec![crate::OpData::GainMemory {
                            player: ctx.controller,
                            delta: 1,
                        }],
                        |ctx, _| {
                            let indices = ctx.pick_zone_cards_prompt(
                                ctx.controller,
                                CardZone::Hand,
                                CardFilter::any().min_level(6).max_level(6),
                                1,
                                1,
                                &PICK,
                            )?;
                            Ok(crate::OutcomeData::Sequence(vec![
                                crate::OpData::TrashFromHand {
                                    player: ctx.controller,
                                    indices,
                                },
                                crate::OpData::Draw {
                                    player: ctx.controller,
                                    n: 1,
                                },
                            ]))
                        },
                    ))
                },
            },
        )],
        ..dgm("S36-NESTED", &[Color::White], 6, 11000)
    };
    static INVOKER: CardDef = CardDef {
        number: "S36-INVOKER",
        name: "DNA Invoker",
        card_type: CardType::Option,
        colors: &[Color::White],
        play_cost: CardNumber::new(0),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::DnaDigivolveMixedZone {
                        hand_index: 0,
                        sources: [
                            crate::DnaSourceData::Field(ctx.game.test_reference(1)),
                            crate::DnaSourceData::Hand(1),
                        ],
                    },
                ]))
            },
        })],
        ..CardDef::EMPTY
    };
    let reg = Registry::new(vec![&SOURCE, &INVOKER, &S36_HAND_SRC, &S36_ACE]);
    for removed in [0, 1] {
        let mut g = main_game();
        g.memory = 5;
        g.players[0].battle.push(on_field(1, &["S36-NESTED"]));
        g.players[0].hand = vec![
            "S36-INVOKER".into(),
            "S36ACE".into(),
            "S36MGARU".into(),
            "S36MGARU".into(),
        ];
        g.players[0].deck = vec!["S36MGARU".into(); 4];
        let action = Action::UseOption {
            player: 0,
            hand_idx: 0,
        };
        assert!(
            crate::legal_actions(&g, &reg)
                .expect("board query settles")
                .contains(&action)
        );
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(action), StepResult::AwaitDecision);
        assert!(matches!(&e.decision().expect("Would question").kind,
            DecisionKind::ChooseCards { options, min: 1, max: 1, .. }
                if options == &["S36MGARU", "S36MGARU"]));
        assert_eq!(e.game().memory, 6);
        assert_eq!(e.game().players[0].hand, ["S36MGARU", "S36MGARU"]);
        assert_eq!(e.game().players[0].battle[0].stack(), ["S36-NESTED"]);
        let state = serde_json::to_value(e.game()).expect("preview");
        let decision = e.decision().cloned();
        let events = e.events().to_vec();
        let saved = serde_json::to_string(&e.snapshot()).expect("serialize");
        let mut e = Engine::restore(serde_json::from_str(&saved).expect("deserialize"), &reg);
        assert_eq!(
            serde_json::to_value(e.game()).expect("restored preview"),
            state
        );
        assert_eq!(e.decision(), decision.as_ref());
        assert_eq!(e.events(), &events);
        assert_eq!(
            e.answer_choice(Answer::Indices(vec![999])),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.decision(),
            decision.as_ref(),
            "illegal answer isn't a payment refusal"
        );
        assert_eq!(
            serde_json::to_value(e.game()).expect("unchanged preview"),
            state
        );
        assert_eq!(
            serde_json::to_value(e.snapshot()).expect("unchanged tape"),
            serde_json::from_str::<serde_json::Value>(&saved).expect("saved tape")
        );
        let result = e.answer_choice(Answer::Indices(vec![removed]));
        if removed == 0 {
            assert_eq!(result, StepResult::Idle);
        } else {
            assert_eq!(result, StepResult::AwaitDecision);
            assert!(matches!(
                e.decision().unwrap().kind,
                DecisionKind::OrderCards { .. }
            ));
            e = Engine::restore(e.snapshot(), &reg);
            assert_eq!(
                e.answer_choice(Answer::Indices(vec![0, 1])),
                StepResult::Idle
            );
        }
        assert_eq!(e.committed().memory, 6, "Would prefix runs exactly once");
        assert_eq!(
            e.events()
                .iter()
                .filter(|event| matches!(event, ClientEvent::MemoryChanged { to: 6 }))
                .count(),
            1
        );
        let g = e.committed();
        assert_eq!(
            g.players[0]
                .trash
                .iter()
                .filter(|c| *c == "S36MGARU")
                .count(),
            1
        );
        if removed == 0 {
            assert_eq!(g.players[0].battle[0].stack(), ["S36-NESTED"]);
            assert_eq!(g.players[0].hand, ["S36ACE", "S36MGARU", "S36MGARU"]);
            assert_eq!(g.players[0].deck.len(), 3);
        } else {
            assert_eq!(
                g.players[0].battle[0].stack(),
                ["S36MGARU", "S36-NESTED", "S36ACE"]
            );
            assert_eq!(g.players[0].hand, ["S36MGARU", "S36MGARU"]);
            assert_eq!(g.players[0].deck.len(), 2);
        }
    }
}
