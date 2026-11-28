//! End-to-end tests for the engine: each builds throwaway `CardDef` statics and
//! drives them through the public [`Engine`] API (acting, pausing on decisions,
//! resuming, snapshotting). Moved out of the crate per separation-of-concerns.

use crate::*;

mod opaque_foreign_board_query_tests {
    use super::*;

    static CARD: CardDef = CardDef {
        number: "T-FOREIGN-QUERY",
        name: "Querymon",
        card_type: CardType::Digimon,
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(0),
        effects: &[Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    let other = Game::new();
                    let foreign = CardBoard::test_full(&other, 0).test_reference(1);
                    match ctx.game.memory() {
                        0 => {
                            let _ = ctx.game.instance(&foreign);
                        }
                        1 => {
                            let _ = ScopedBoardRead::live_top(ctx.game, ctx.registry, &foreign);
                        }
                        2 => {
                            let _ = ctx.game.legal(
                                ctx.registry,
                                &InstanceFilter::your_digimon().exclude(Some(foreign)),
                                0,
                            );
                        }
                        3 => {
                            let _ = ctx.game.matching(
                                ctx.registry,
                                InstanceFilter::your_digimon().exclude(Some(foreign)),
                                0,
                            );
                        }
                        _ => {
                            let _ = BoardRead::instance(ctx.game, &foreign);
                            let _ = ctx.pick_yesno_prompt(&PromptRef::position(0))?;
                        }
                    }
                    Ok(CardOutcome::Sequence(vec![OpData::GainMemory {
                        player: 0,
                        delta: 1,
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    #[test]
    fn foreign_queries_discard_following_effects_questions_and_draft() {
        let registry = Registry::new(vec![&CARD]);
        for query in 0..5 {
            let mut game = Game::new();
            game.memory = query;
            game.players[0].hand.push(CARD.number.into());
            let mut engine = Engine::new(game, &registry);
            let before = serde_json::to_value(engine.committed()).unwrap();
            assert_eq!(
                engine.act(Action::PlayFromHand { player: 0, idx: 0 }),
                StepResult::Failed(EngineFault::InvalidCardIdentity),
                "query {query}"
            );
            assert_eq!(serde_json::to_value(engine.committed()).unwrap(), before);
            assert!(engine.events().is_empty());
            assert!(engine.decision().is_none());
            assert!(engine.snapshot().in_flight.is_none());
            assert!(engine.snapshot().answers.is_empty());
        }
    }
}

// [On Play] Draw 1.
static DRAW_ON_PLAY: CardDef = CardDef {
    number: "EX-001",
    name: "Drawmon",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    level: CardNumber::new(3),
    dp: CardNumber::new(3000),
    play_cost: CardNumber::new(3),
    effects: &[Effect::new(
        When::OnPlay,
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

// [All Turns] When this would be deleted, by suspending it, prevent it.
static EVADE: CardDef = CardDef {
    number: "EX-002",
    name: "Evademon",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    effects: &[Effect::new(
        When::WouldBeDeleted,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Prevent(crate::PendingReplacementData {
                    cost_sequence: vec![crate::OpData::Suspend {
                        iid: ctx.self_iid.clone().unwrap_or(ctx.game.test_reference(0)),
                    }],
                    replace: crate::ReplaceData::PreventLeave,
                }))
            },
        },
    )],
    ..CardDef::EMPTY
};

// [On Play] Delete 1 of your opponent's Digimon — the proof card for the
// decision mechanism: `pick_digimon(…)?` asks the player which one.
static DELETER: CardDef = CardDef {
    number: "T-DEL1",
    name: "Deletemon",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    effects: &[Effect::new(
        When::OnPlay,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                let target = ctx.pick_digimon(crate::FilterData::opponent_digimon(), false)?;
                Ok(crate::OutcomeData::Sequence(
                    target
                        .into_iter()
                        .map(|iid| crate::OpData::Delete {
                            iid: ctx.game.test_reference(iid),
                        })
                        .collect(),
                ))
            },
        },
    )],
    ..CardDef::EMPTY
};

static VANILLA: CardDef = CardDef {
    number: "T-VAN",
    name: "Vanmon",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(3),
    dp: CardNumber::new(3000),
    play_cost: CardNumber::new(3),
    ..CardDef::EMPTY
};

// A non-Digimon (Option) card — a security card that does NOT become a Security
// Digimon, so revealing it never causes a §13-1-8-3 battle (just trashed).
static SECOPT: CardDef = CardDef {
    number: "T-OPT",
    name: "Optmon",
    card_type: CardType::Option,
    colors: &[Color::Red],
    play_cost: CardNumber::new(1),
    ..CardDef::EMPTY
};

// [On Deletion] Draw 1.
static ONDEL_DRAW: CardDef = CardDef {
    number: "T-DEL",
    name: "Delmon",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    effects: &[Effect::new(
        When::OnDeletion,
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

fn on_field(iid: Iid, card: &str) -> Instance {
    // pre-placed → no summoning sickness, may attack
    Instance::new(iid, vec![card.to_string()])
}

/// A suspended on-field Digimon — a legal **attack target** (§11-2-7-1: only the
/// opponent's *suspended* Digimon can be attacked).
fn suspended_on_field(iid: Iid, card: &str) -> Instance {
    let mut i = on_field(iid, card);
    i.suspended = true;
    i
}

fn setup(cards: Vec<&'static CardDef>) -> (Registry, Game) {
    (Registry::new(cards), Game::new())
}

#[test]
fn play_triggers_on_play_draw_e2e() {
    // Trigger path through the replay engine: play DRAW_ON_PLAY, [On Play] draws.
    let (reg, mut g) = setup(vec![&DRAW_ON_PLAY, &VANILLA]);
    g.players[0].hand = vec!["EX-001".into()];
    g.players[0].deck = vec!["T-VAN".into()];
    let mut e = Engine::new(g, &reg);
    assert_eq!(
        e.act(Action::PlayFromHand { player: 0, idx: 0 }),
        StepResult::Idle
    );
    assert_eq!(e.committed().players[0].battle.len(), 1);
    assert_eq!(e.committed().players[0].hand, vec!["T-VAN".to_string()]);
    assert!(e.committed().players[0].deck.is_empty());
}

#[test]
fn delete_chosen_opponent_decision_e2e() {
    // DECISION: DELETER's [On Play] asks which opponent Digimon. Two legal →
    // pause; resume(11) → 11 deleted, 10 stays. Nothing commits until resume.
    let (reg, mut g) = setup(vec![&DELETER, &VANILLA]);
    g.players[0].hand = vec!["T-DEL1".into()];
    g.players[1].battle.push(on_field(10, "T-VAN"));
    g.players[1].battle.push(on_field(11, "T-VAN"));
    let mut e = Engine::new(g, &reg);

    assert_eq!(
        e.act(Action::PlayFromHand { player: 0, idx: 0 }),
        StepResult::AwaitDecision
    );
    // committed is UNCHANGED while paused (the card hasn't been played for real).
    assert_eq!(e.committed().players[1].battle.len(), 2);
    assert!(e.committed().players[0].battle.is_empty());
    // the question offers both opponent Digimon.
    match e.decision().unwrap().kind.selection_kind() {
        DecisionKind::ChooseDigimon {
            options, min, max, ..
        } => {
            assert_eq!(options, &vec![10, 11]);
            assert_eq!((*min, *max), (1, 1));
        }
        other => panic!("expected ChooseDigimon, got {other:?}"),
    }

    assert_eq!(e.answer_choice(Answer::Iids(vec![11])), StepResult::Idle);
    assert_eq!(e.committed().players[1].battle.len(), 1); // 11 deleted
    assert_eq!(e.committed().players[1].battle[0].iid, 10); // 10 stays
    assert_eq!(e.committed().players[0].battle.len(), 1); // DELETER now in play
}

#[test]
fn serde_roundtrip_at_decision() {
    // Save/load AT the pause: serialize the continuation, restore into a fresh
    // engine, answer there → identical result. Proves the pause is pure data.
    let (reg, mut g) = setup(vec![&DELETER, &VANILLA]);
    g.players[0].hand = vec!["T-DEL1".into()];
    g.players[1].battle.push(on_field(10, "T-VAN"));
    g.players[1].battle.push(on_field(11, "T-VAN"));
    let mut e = Engine::new(g, &reg);
    assert_eq!(
        e.act(Action::PlayFromHand { player: 0, idx: 0 }),
        StepResult::AwaitDecision
    );

    let json = serde_json::to_string(&e.snapshot()).unwrap();
    let cont: Continuation = serde_json::from_str(&json).unwrap();
    let mut e2 = Engine::restore(cont, &reg);
    // the restored engine re-derived the SAME decision by replaying.
    assert_eq!(
        e2.decision().unwrap().kind,
        DecisionKind::ChooseDigimon {
            options: vec![10, 11],
            min: 1,
            max: 1,
            allow_none: false,
        }
    );
    assert_eq!(e2.answer_choice(Answer::Iids(vec![11])), StepResult::Idle);
    assert_eq!(e2.committed().players[1].battle.len(), 1);
    assert_eq!(e2.committed().players[1].battle[0].iid, 10);
}

#[test]
fn auto_resolve_single_target_then_evade_prevents() {
    // AUTO-RESOLVE + IMMEDIATE: only one legal target (an EVADE) → no question is
    // asked; the deletion is then prevented synchronously (Evade pays + stays).
    let (reg, mut g) = setup(vec![&DELETER, &EVADE]);
    g.players[0].hand = vec!["T-DEL1".into()];
    g.players[1].battle.push(on_field(11, "EX-002")); // the only opponent Digimon
    g.memory = 10; // economy: keep memory on p0's side so paying the play cost doesn't end the turn mid-test
    let mut e = Engine::new(g, &reg);
    // The delete target pick is forced (sole opponent, iid 11); the Evade prevention then
    // resolves synchronously (this EVADE card has no optional cost question).
    assert_eq!(
        e.act(Action::PlayFromHand { player: 0, idx: 0 }),
        StepResult::AwaitDecision
    );
    assert_eq!(e.answer_choice(Answer::Iids(vec![11])), StepResult::Idle); // delete target → Evade prevents
    let opp = &e.committed().players[1].battle;
    assert_eq!(opp.len(), 1); // Evade prevented the deletion
    assert!(opp[0].suspended); // paid the cost
}

#[test]
fn delete_chosen_fires_on_deletion_e2e() {
    // DERIVED TRIGGER: deleting an ONDEL_DRAW fires its [On Deletion] (owner = p1).
    let (reg, mut g) = setup(vec![&DELETER, &ONDEL_DRAW, &VANILLA]);
    g.players[0].hand = vec!["T-DEL1".into()];
    g.players[1].battle.push(on_field(11, "T-DEL")); // only opp Digimon → forced
    g.players[1].deck = vec!["T-VAN".into()];
    let mut e = Engine::new(g, &reg);
    assert_eq!(
        e.act(Action::PlayFromHand { player: 0, idx: 0 }),
        StepResult::AwaitDecision
    );
    // Sole opponent Digimon (iid 11) is the forced delete target.
    assert_eq!(e.answer_choice(Answer::Iids(vec![11])), StepResult::Idle);
    assert_eq!(e.committed().players[1].battle.len(), 0); // deleted
    assert_eq!(e.committed().players[1].trash, vec!["T-DEL".to_string()]);
    assert_eq!(e.committed().players[1].hand, vec!["T-VAN".to_string()]); // [On Deletion] drew
}

// [Start of Your Turn] Gain 1 memory.
static START_MEM: CardDef = CardDef {
    number: "T-SOT",
    name: "Startmon",
    card_type: CardType::Digimon,
    colors: &[Color::White],
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    effects: &[Effect::new(
        When::StartOf(Phase::Unsuspend),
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
    ..CardDef::EMPTY
};

#[test]
fn unsuspend_phase_fires_start_of_turn_then_unsuspends() {
    // §6-2: [Start of Your Turn] fires (before unsuspending), then the turn
    // player's cards unsuspend, then phase → Draw.
    let (reg, mut g) = setup(vec![&START_MEM]);
    g.turn = 0;
    g.phase = Phase::Unsuspend;
    g.turn_count = 1; // not the very first turn
    let mut inst = on_field(1, "T-SOT");
    inst.suspended = true;
    g.players[0].battle.push(inst);
    let mut e = Engine::new(g, &reg);
    assert_eq!(e.act(Action::AdvancePhase), StepResult::Idle);
    assert_eq!(e.committed().memory, 1); // start-of-turn gained 1 memory
    assert!(!e.committed().players[0].battle[0].suspended); // unsuspended
    assert_eq!(e.committed().phase, Phase::Draw);
}

#[test]
fn first_turn_skips_draw_later_turns_draw() {
    // §6-3-1-1: first player draws 0 on their first turn (turn_count == 0).
    let (reg, mut g) = setup(vec![&VANILLA]);
    g.turn = 0;
    g.phase = Phase::Draw;
    g.turn_count = 0;
    g.players[0].deck = vec!["T-VAN".into()];
    let mut e = Engine::new(g, &reg);
    assert_eq!(e.act(Action::AdvancePhase), StepResult::Idle);
    assert!(e.committed().players[0].hand.is_empty()); // no draw
    assert_eq!(e.committed().players[0].deck.len(), 1);
    assert_eq!(e.committed().phase, Phase::Breeding);

    // a later Draw phase DOES draw.
    let mut g2 = Game::new();
    g2.turn = 0;
    g2.phase = Phase::Draw;
    g2.turn_count = 2;
    g2.players[0].deck = vec!["T-VAN".into()];
    let mut e2 = Engine::new(g2, &reg);
    assert_eq!(e2.act(Action::AdvancePhase), StepResult::Idle);
    assert_eq!(e2.committed().players[0].hand, vec!["T-VAN".to_string()]); // drew
}

#[test]
fn main_phase_advance_ends_turn_and_switches_player() {
    // §6-6: advancing past Main ends the turn and hands over, incrementing turn_count.
    // B4 §6-6-4: the turn only ends when the turn-end condition holds (memory on the
    // opponent's side), so set memory to p1's side first. the handover COMMITS
    // and the chained OpenTurn opens the opponent's turn to their Main — AdvancePhase now
    // lands where Pass always did (previously it stranded the opponent at their Unsuspend).
    let (reg, mut g) = setup(vec![&VANILLA]);
    g.turn = 0;
    g.phase = Phase::Main;
    g.turn_count = 1;
    g.memory = -1; // §6-1-4: memory on the opponent's (p1's) side → turn-end condition met
    g.players[1].deck = vec!["T-VAN".into()]; // p1's draw on their opened turn
    let mut e = Engine::new(g, &reg);
    assert_eq!(e.act(Action::AdvancePhase), StepResult::Idle);
    assert_eq!(e.committed().turn, 1); // switched to the opponent
    assert_eq!(e.committed().phase, Phase::Main); // their turn opened through OpenTurn
    assert_eq!(e.committed().turn_count, 2);
    assert_eq!(e.committed().players[1].hand, vec!["T-VAN".to_string()]); // p1 drew
}

#[test]
fn external_open_turn_is_a_noop_outside_unsuspend() {
    // `Action::OpenTurn` is engine-chained at the handover (`Unsuspend`) only.
    // A crafted external submission during any other phase must be a TOTAL no-op — at
    // Draw/Breeding the opening loop would otherwise skip the player's breeding choice,
    // and at Main the epilogue would act as a free Pass. The api never gates on
    // legal_actions, so this guard is the only defense.
    let (reg, mut g) = setup(vec![&VANILLA]);
    g.turn = 0;
    g.phase = Phase::Draw;
    g.turn_count = 1;
    g.memory = 5;
    g.players[0].deck = vec!["T-VAN".into()];
    let mut e = Engine::new(g, &reg);
    assert_eq!(e.act(Action::OpenTurn), StepResult::Idle);
    let c = e.committed();
    assert_eq!(c.phase, Phase::Draw, "no phase was consumed");
    assert!(
        c.players[0].deck.len() == 1 && c.players[0].hand.is_empty(),
        "no draw ran"
    );

    // At the legitimate spot (a handed-over Unsuspend) it opens the turn to Main.
    let (reg, mut g) = setup(vec![&VANILLA]);
    g.turn = 0;
    g.phase = Phase::Unsuspend;
    g.turn_count = 1;
    g.memory = 5;
    g.players[0].deck = vec!["T-VAN".into()];
    let mut e = Engine::new(g, &reg);
    assert_eq!(e.act(Action::OpenTurn), StepResult::Idle);
    assert_eq!(e.committed().phase, Phase::Main);
    assert_eq!(e.committed().players[0].hand.len(), 1, "the draw phase ran");
}

#[test]
fn pass_ends_turn_and_opens_opponent_main() {
    // §6-5-1 / §6-6 closure: p0 passes in Main → memory to opp +3, p0's turn
    // ends, and p1's turn runs Unsuspend→Draw→Breeding to Main automatically
    // (p1 draws on their turn) — all in one engine step, no manual phase-poking.
    let (reg, mut g) = setup(vec![&VANILLA]);
    g.turn = 0;
    g.phase = Phase::Main;
    g.turn_count = 1;
    g.players[1].deck = vec!["T-VAN".into()];
    let mut e = Engine::new(g, &reg);
    assert_eq!(e.act(Action::Pass), StepResult::Idle);
    assert_eq!(e.committed().turn, 1); // opponent's turn now
    assert_eq!(e.committed().phase, Phase::Main); // advanced to their Main
    assert_eq!(e.committed().memory, -3); // 3 on p1's side
    assert_eq!(e.committed().turn_count, 2);
    assert_eq!(e.committed().players[1].hand, vec!["T-VAN".to_string()]); // p1 drew
}

#[test]
fn commit_stamps_whether_the_final_frame_is_the_committed_board() {
    // A run can keep resolving past its last settle point — `OpenTurn`'s last frame
    // is the post-draw board, and walking on to Main emits no event and marks no frame. The
    // commit must stamp that verdict, or a delivery layer drops a real intermediate board as
    // "the committed board again" (the falsified legacy assumption).
    let (reg, mut g) = setup(vec![&VANILLA]);
    g.turn = 0;
    g.phase = Phase::Main;
    g.turn_count = 1;
    g.players[1].deck = vec!["T-VAN".into()];
    let mut e = Engine::new(g, &reg);
    assert_eq!(e.act(Action::Pass), StepResult::Idle);
    // The pass itself commits AT its last settle point (the §6-6 handover frame).
    let pass = e.completed_steps().first().expect("the pass commit");
    assert_eq!(pass.action, Some(Action::Pass));
    assert!(
        pass.final_frame_is_committed,
        "the pass settled exactly where it committed (the handover board)"
    );
    // The chained opening did not: its last settle is the Draw phase, its commit is Main.
    let open = e.completed_steps().last().expect("the chained OpenTurn");
    assert_eq!(open.action, Some(Action::OpenTurn));
    let last = open
        .frames
        .last()
        .expect("the opening settled at least once");
    assert!(
        !open.final_frame_is_committed,
        "the opening's last settle point is not the board it committed"
    );
    assert_ne!(
        last.board.phase,
        e.committed().phase,
        "…and the two boards really differ (Draw vs Main)"
    );
}

#[test]
fn a_battle_settling_at_its_end_counts_as_the_committed_board() {
    // An attack's last frame is photographed while `current_attack` is still open —
    // in-flight bookkeeping the commit clears and no view projects. `Game::board_equals` must
    // ignore it, or every attack push re-sends its final board as a do-nothing patch.
    let (reg, mut g) = setup(vec![&VANILLA, &SMALL]);
    g.players[0].battle.push(on_field(1, "T-VAN")); // DP 3000
    g.players[1].battle.push(suspended_on_field(2, "T-SML")); // DP 1000, suspended target
    let mut e = Engine::new(g, &reg);
    assert_eq!(
        e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(2)
        }),
        StepResult::Idle
    );
    let c = e.completed_steps().last().expect("the attack commit");
    let last = c.frames.last().expect("the battle settled at least once");
    assert!(
        last.board.current_attack.is_some(),
        "precondition: the last settle was photographed inside the attack transaction"
    );
    assert!(e.committed().current_attack.is_none());
    assert!(
        c.final_frame_is_committed,
        "the transaction bookkeeping is not the board — the frame IS the committed result"
    );
}

static SMALL: CardDef = CardDef {
    number: "T-SML",
    name: "Smolmon",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(2),
    ..CardDef::EMPTY
};

// [When Attacking] Draw 1.
static ATK_DRAW: CardDef = CardDef {
    number: "T-ATK",
    name: "Atkmon",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(4),
    effects: &[Effect::new(
        When::WhenAttacking,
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

#[test]
fn attack_player_checks_one_security() {
    // §11-5-1-1 / §13: attacking a player with security → one security card is
    // checked (revealed + trashed); the attacker is suspended (§11-2-1).
    let (reg, mut g) = setup(vec![&VANILLA, &SECOPT]);
    g.players[0].battle.push(on_field(1, "T-VAN"));
    g.players[1].security = vec!["T-OPT".into(), "T-OPT".into()]; // non-Digimon: no battle
    let mut e = Engine::new(g, &reg);
    assert_eq!(
        e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player
        }),
        StepResult::Idle
    );
    assert_eq!(e.committed().players[1].security.len(), 1); // 1 checked
    assert_eq!(e.committed().players[1].trash.len(), 1); // → trash
    assert!(e.committed().players[0].battle[0].suspended); // attacker suspended
    assert_eq!(e.committed().winner(), None);
}

#[test]
fn attack_player_with_no_security_wins() {
    // §11-5-1-2: attacking a player with 0 security → the attacker's player wins.
    let (reg, mut g) = setup(vec![&VANILLA]);
    g.players[0].battle.push(on_field(1, "T-VAN"));
    // p1 security empty
    let mut e = Engine::new(g, &reg);
    assert_eq!(
        e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player
        }),
        StepResult::Idle
    );
    assert_eq!(e.committed().winner(), Some(0));
}

#[test]
fn attack_digimon_deletes_the_loser() {
    // §11-5-1-3 / §14: 3000 attacks 1000 → the 1000 (lower DP) is deleted, the
    // attacker survives.
    let (reg, mut g) = setup(vec![&VANILLA, &SMALL]);
    g.players[0].battle.push(on_field(1, "T-VAN")); // DP 3000
    g.players[1].battle.push(suspended_on_field(2, "T-SML")); // DP 1000, suspended target
    let mut e = Engine::new(g, &reg);
    assert_eq!(
        e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(2)
        }),
        StepResult::Idle
    );
    assert_eq!(e.committed().players[1].battle.len(), 0); // 1000 deleted
    assert_eq!(e.committed().players[0].battle.len(), 1); // 3000 survives
    assert_eq!(e.committed().players[1].trash, vec!["T-SML".to_string()]);
}

#[test]
fn when_attacking_effect_fires_on_attack() {
    // §11-2 / [When Attacking]: declaring an attack fires the attacker's
    // [When Attacking] effect (ATK_DRAW draws 1).
    let (reg, mut g) = setup(vec![&ATK_DRAW]);
    g.players[0].battle.push(on_field(1, "T-ATK"));
    g.players[0].deck = vec!["T-ATK".into()];
    g.players[1].security = vec!["T-ATK".into()]; // so the attack doesn't end the game
    let mut e = Engine::new(g, &reg);
    assert_eq!(
        e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player
        }),
        StepResult::Idle
    );
    assert_eq!(e.committed().players[0].hand, vec!["T-ATK".to_string()]); // [When Attacking] drew
}

// ── decision-primitive proof cards ──

// [On Play] Delete up to 2 of your opponent's Digimon.  (pick_digimons 0..=2)
static MULTI_DELETE: CardDef = CardDef {
    number: "T-MUL",
    name: "Multimon",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    level: CardNumber::new(5),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(6),
    effects: &[Effect::new(
        When::OnPlay,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                let targets = ctx.pick_digimons(crate::FilterData::opponent_digimon(), 0, 2)?;
                Ok(crate::OutcomeData::Sequence(
                    targets
                        .into_iter()
                        .map(|iid| crate::OpData::Delete {
                            iid: ctx.game.test_reference(iid),
                        })
                        .collect(),
                ))
            },
        },
    )],
    ..CardDef::EMPTY
};

// [On Play] Declare a number 1-3; gain that much memory.  (pick_number)
static NUMBER_MEM: CardDef = CardDef {
    number: "T-NUM",
    name: "Nummon",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    level: CardNumber::new(3),
    dp: CardNumber::new(3000),
    play_cost: CardNumber::new(3),
    effects: &[Effect::new(
        When::OnPlay,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                let n = ctx.pick_number(1, 3, NumberSense::AgainstOpponent)?;
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::GainMemory {
                        player: ctx.controller,
                        delta: n,
                    },
                ]))
            },
        },
    )],
    ..CardDef::EMPTY
};

// [On Play] You may draw 1.  (pick_yesno)
static MAY_DRAW: CardDef = CardDef {
    number: "T-MAY",
    name: "Maymon",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    level: CardNumber::new(3),
    dp: CardNumber::new(3000),
    play_cost: CardNumber::new(3),
    effects: &[Effect::new(
        When::OnPlay,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                if ctx.pick_yesno()? {
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Draw {
                        player: ctx.controller,
                        n: 1,
                    }]))
                } else {
                    Ok(crate::OutcomeData::Nothing)
                }
            },
        },
    )],
    ..CardDef::EMPTY
};

// [On Play] Trash 1 card from your hand.  (pick_cards)
static HAND_TRASH: CardDef = CardDef {
    number: "T-HND",
    name: "Handmon",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    level: CardNumber::new(3),
    dp: CardNumber::new(3000),
    play_cost: CardNumber::new(3),
    effects: &[Effect::new(
        When::OnPlay,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                let ix = ctx.pick_cards(ctx.controller, CardZone::Hand, 1, 1)?;
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::TrashFromHand {
                        player: ctx.controller,
                        indices: ix,
                    },
                ]))
            },
        },
    )],
    ..CardDef::EMPTY
};

#[test]
fn pick_digimons_up_to_two() {
    let (reg, mut g) = setup(vec![&MULTI_DELETE, &VANILLA]);
    g.players[0].hand = vec!["T-MUL".into()];
    g.players[1].battle.push(on_field(10, "T-VAN"));
    g.players[1].battle.push(on_field(11, "T-VAN"));
    let mut e = Engine::new(g, &reg);
    assert_eq!(
        e.act(Action::PlayFromHand { player: 0, idx: 0 }),
        StepResult::AwaitDecision
    );
    match e.decision().unwrap().kind.selection_kind() {
        DecisionKind::ChooseDigimon {
            options, min, max, ..
        } => {
            assert_eq!(options, &vec![10, 11]);
            assert_eq!((*min, *max), (0, 2));
        }
        o => panic!("expected ChooseDigimon: {o:?}"),
    }
    assert_eq!(
        e.answer_choice(Answer::Iids(vec![10, 11])),
        StepResult::Idle
    );
    assert_eq!(e.committed().players[1].battle.len(), 0); // both deleted
}

#[test]
fn pick_digimons_decline_deletes_none() {
    let (reg, mut g) = setup(vec![&MULTI_DELETE, &VANILLA]);
    g.players[0].hand = vec!["T-MUL".into()];
    g.players[1].battle.push(on_field(10, "T-VAN"));
    g.players[1].battle.push(on_field(11, "T-VAN"));
    let mut e = Engine::new(g, &reg);
    e.act(Action::PlayFromHand { player: 0, idx: 0 });
    assert_eq!(e.answer_choice(Answer::Iids(vec![])), StepResult::Idle); // min 0 → may decline
    assert_eq!(e.committed().players[1].battle.len(), 2); // none deleted
}

#[test]
fn pick_number_gains_declared_memory() {
    let (reg, mut g) = setup(vec![&NUMBER_MEM]);
    g.players[0].hand = vec!["T-NUM".into()];
    g.memory = 3; // economy: pre-fund NUMBER_MEM's play cost (3) so the gained-memory assertion is unchanged
    let mut e = Engine::new(g, &reg);
    assert_eq!(
        e.act(Action::PlayFromHand { player: 0, idx: 0 }),
        StepResult::AwaitDecision
    );
    assert_eq!(
        e.decision().unwrap().kind,
        DecisionKind::ChooseNumber {
            min: 1,
            max: 3,
            sense: NumberSense::AgainstOpponent
        }
    );
    assert_eq!(e.answer_choice(Answer::Number(2)), StepResult::Idle);
    assert_eq!(e.committed().memory, 2);
}

#[test]
fn pick_yesno_you_may_draw() {
    let (reg, mut g) = setup(vec![&MAY_DRAW, &VANILLA]);
    g.players[0].hand = vec!["T-MAY".into()];
    g.players[0].deck = vec!["T-VAN".into()];
    let mut e = Engine::new(g, &reg);
    assert_eq!(
        e.act(Action::PlayFromHand { player: 0, idx: 0 }),
        StepResult::AwaitDecision
    );
    assert_eq!(e.decision().unwrap().kind, DecisionKind::YesNo);
    assert_eq!(e.answer_choice(Answer::Bool(true)), StepResult::Idle);
    assert_eq!(e.committed().players[0].hand, vec!["T-VAN".to_string()]); // drew
}

#[test]
fn pick_cards_trashes_chosen_hand_card() {
    let (reg, mut g) = setup(vec![&HAND_TRASH, &VANILLA, &SMALL]);
    g.players[0].hand = vec!["T-HND".into(), "T-VAN".into(), "T-SML".into()];
    let mut e = Engine::new(g, &reg);
    // play HAND_TRASH (idx 0) → removed from hand → [On Play] picks 1 of [VAN, SML].
    assert_eq!(
        e.act(Action::PlayFromHand { player: 0, idx: 0 }),
        StepResult::AwaitDecision
    );
    match e.decision().unwrap().kind.selection_kind() {
        DecisionKind::ChooseCards {
            options, min, max, ..
        } => {
            assert_eq!(options, &vec!["T-VAN".to_string(), "T-SML".to_string()]);
            assert_eq!((*min, *max), (1, 1));
        }
        o => panic!("expected ChooseCards: {o:?}"),
    }
    assert_eq!(e.answer_choice(Answer::Indices(vec![0])), StepResult::Idle); // trash T-VAN
    assert_eq!(e.committed().players[0].hand, vec!["T-SML".to_string()]);
    assert_eq!(e.committed().players[0].trash, vec!["T-VAN".to_string()]);
}

// ── persistent / keyword proof cards ──

// [All Turns] (inherited) This Digimon gets +2000 DP.  (persistent self-DP)
static BOOST: CardDef = CardDef {
    number: "T-BST",
    name: "Boostmon",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(2),
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::DpAndKeyword(|_| vec![Modifier::Dp(2000)]),
    }],
    ..CardDef::EMPTY
};

// <Security A. +1> (printed property).
static SECA: CardDef = CardDef {
    number: "T-SEC",
    name: "Secamon",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    properties: &[Property::SecurityAttack(1)],
    ..CardDef::EMPTY
};

#[test]
fn persistent_dp_boost_wins_battle() {
    // §15-8-2: an inherited [All Turns] +2000 DP makes a 3000 top effectively
    // 5000, so it WINS vs 4000 (without the boost, 3000 < 4000 → it would lose).
    let (reg, mut g) = setup(vec![&BOOST, &VANILLA, &DELETER]);
    g.players[0]
        .battle
        .push(Instance::new(1, vec!["T-BST".into(), "T-VAN".into()]));
    g.players[1].battle.push(suspended_on_field(2, "T-DEL1")); // DELETER, DP 4000, suspended
    let mut e = Engine::new(g, &reg);
    assert_eq!(
        e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(2)
        }),
        StepResult::Idle
    );
    assert_eq!(e.committed().players[1].battle.len(), 0); // 4000 deleted (5000 won)
    assert_eq!(e.committed().players[0].battle.len(), 1); // attacker survives
}

#[test]
fn security_attack_checks_extra_card() {
    // §16-4: a <Security A. +1> attacker checks 2 security cards in one attack.
    let (reg, mut g) = setup(vec![&SECA, &VANILLA]);
    g.players[0].battle.push(on_field(1, "T-SEC"));
    g.players[1].security = vec!["T-VAN".into(), "T-VAN".into(), "T-VAN".into()];
    let mut e = Engine::new(g, &reg);
    assert_eq!(
        e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player
        }),
        StepResult::Idle
    );
    assert_eq!(e.committed().players[1].security.len(), 1); // 2 checked (1 + <Sec A.+1>)
    assert_eq!(e.committed().players[1].trash.len(), 2);
}

// ── block / keyword-property proof cards ──

// <Blocker>, DP 5000 (printed property).
static BLOCKER: CardDef = CardDef {
    number: "T-BLK",
    name: "Blockmon",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    level: CardNumber::new(5),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    properties: &[Property::Blocker],
    ..CardDef::EMPTY
};

#[test]
fn block_switches_target_and_battles_blocker() {
    // §11-4 / §12: p0's 3000 attacks the player; p1 declares a block with their
    // unsuspended <Blocker> (5000) → the target switches to the blocker, it
    // suspends (§12-1-7), a battle occurs → the 3000 attacker loses & is deleted,
    // and NO security is checked (the attack hit the Digimon, not the player).
    let (reg, mut g) = setup(vec![&VANILLA, &BLOCKER]);
    g.players[0].battle.push(on_field(1, "T-VAN")); // attacker DP 3000
    g.players[1].battle.push(on_field(2, "T-BLK")); // <Blocker> DP 5000, unsuspended
    g.players[1].security = vec!["T-VAN".into()];
    let mut e = Engine::new(g, &reg);
    assert_eq!(
        e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player
        }),
        StepResult::AwaitDecision
    );
    // the DEFENDER (p1) is asked whether to block, with their blocker as option.
    let d = e.decision().unwrap();
    assert_eq!(d.chooser, 1);
    assert_eq!(
        d.kind,
        DecisionKind::ChooseDigimon {
            options: vec![2],
            min: 0,
            max: 1,
            allow_none: false,
        }
    );
    assert_eq!(e.answer_choice(Answer::Iids(vec![2])), StepResult::Idle);
    assert_eq!(e.committed().players[0].battle.len(), 0); // 3000 attacker deleted
    assert!(e.committed().players[1].battle[0].suspended); // blocker suspended (cost)
    assert_eq!(e.committed().players[1].security.len(), 1); // security untouched
}

#[test]
fn decline_block_lets_attack_through() {
    // §12: the defender may decline even with an eligible blocker → the attack
    // proceeds to the player and checks one security card.
    let (reg, mut g) = setup(vec![&VANILLA, &BLOCKER, &SECOPT]);
    g.players[0].battle.push(on_field(1, "T-VAN"));
    g.players[1].battle.push(on_field(2, "T-BLK"));
    g.players[1].security = vec!["T-OPT".into()];
    let mut e = Engine::new(g, &reg);
    e.act(Action::Attack {
        attacker: 1,
        target: crate::AttackTargetData::Player,
    });
    assert_eq!(e.answer_choice(Answer::Iids(vec![])), StepResult::Idle); // decline
    assert_eq!(e.committed().players[1].security.len(), 0); // 1 checked → trashed
    assert_eq!(e.committed().players[0].battle.len(), 1); // attacker survives
    assert!(!e.committed().players[1].battle[0].suspended); // blocker NOT suspended
}

#[test]
fn suspended_blocker_cannot_block() {
    // §12-1-4 / §12-1-7: a blocking Digimon must suspend as the cost, so an
    // already-suspended <Blocker> is ineligible → no block question is asked and
    // the attack reaches the player.
    let (reg, mut g) = setup(vec![&VANILLA, &BLOCKER, &SECOPT]);
    g.players[0].battle.push(on_field(1, "T-VAN"));
    let mut blk = on_field(2, "T-BLK");
    blk.suspended = true; // already suspended → can't block
    g.players[1].battle.push(blk);
    g.players[1].security = vec!["T-OPT".into()];
    let mut e = Engine::new(g, &reg);
    assert_eq!(
        e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player
        }),
        StepResult::Idle // no block decision — auto-through
    );
    assert_eq!(e.committed().players[1].security.len(), 0); // checked
    assert_eq!(e.committed().players[0].battle.len(), 1); // attacker survives
}

// ── §17 rule-check / effect-DP-modifier proof cards ──

// [On Play] 1 of your opponent's Digimon gets -3000 DP until end of turn.
static DEBUFF: CardDef = CardDef {
    number: "T-DBF",
    name: "Debuffmon",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    level: CardNumber::new(4),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(4),
    effects: &[Effect::new(
        When::OnPlay,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                let t = ctx.pick_digimon(crate::FilterData::opponent_digimon(), false)?;
                Ok(crate::OutcomeData::Sequence(
                    t.into_iter()
                        .map(|iid| crate::OpData::ModifyDp {
                            iid: ctx.game.test_reference(iid),
                            delta: -3000,
                            duration: crate::DurationData::ThisTurn,
                        })
                        .collect(),
                ))
            },
        },
    )],
    ..CardDef::EMPTY
};

// [All Turns] (inherited) This Digimon gets -3000 DP.  (persistent self-debuff)
static NERF: CardDef = CardDef {
    number: "T-NRF",
    name: "Nerfmon",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(2),
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::DpAndKeyword(|_| vec![Modifier::Dp(-3000)]),
    }],
    ..CardDef::EMPTY
};

#[test]
fn debuff_to_zero_deletes_via_rule_check() {
    // §15-12 + §17-1-3-1: -3000 DP on a 3000 Digimon → effective 0 → the rule
    // check (folded into settle) deletes it.
    let (reg, mut g) = setup(vec![&DEBUFF, &VANILLA]);
    g.players[0].hand = vec!["T-DBF".into()];
    g.players[1].battle.push(on_field(10, "T-VAN")); // only target → forced
    let mut e = Engine::new(g, &reg);
    assert_eq!(
        e.act(Action::PlayFromHand { player: 0, idx: 0 }),
        StepResult::AwaitDecision
    );
    assert_eq!(e.answer_choice(Answer::Iids(vec![10])), StepResult::Idle); // forced -3000 target
    assert_eq!(e.committed().players[1].battle.len(), 0); // deleted at 0 DP
    assert_eq!(e.committed().players[1].trash, vec!["T-VAN".to_string()]);
}

#[test]
fn debuff_above_zero_survives_with_reduced_dp() {
    // §2-5: -3000 on a 5000 Digimon → 2000, still > 0 → survives (buff retained).
    let (reg, mut g) = setup(vec![&DEBUFF, &BLOCKER]);
    g.players[0].hand = vec!["T-DBF".into()];
    g.players[1].battle.push(on_field(10, "T-BLK")); // 5000
    g.memory = 10; // economy: keep memory on p0's side so paying the play cost doesn't end the turn mid-test
    let mut e = Engine::new(g, &reg);
    assert_eq!(
        e.act(Action::PlayFromHand { player: 0, idx: 0 }),
        StepResult::AwaitDecision
    );
    assert_eq!(e.answer_choice(Answer::Iids(vec![10])), StepResult::Idle); // forced -3000 target
    assert_eq!(e.committed().players[1].battle.len(), 1); // survives
    assert_eq!(e.committed().players[1].battle[0].buffs().len(), 1); // buff applied
}

#[test]
fn buff_expiry_triggers_rule_check_deletion() {
    // Recurring bug §6: a Digimon kept alive only by an "until end of turn" +DP
    // buff must be §17-deleted once the buff expires. Stack = [NERF (-3000
    // inherited), VANILLA (3000 top)] with a +3000 ThisTurn buff ⇒ effective 3000
    // during the turn (alive); at end of turn the +3000 expires ⇒ 0 ⇒ deleted.
    let (reg, mut g) = setup(vec![&NERF, &VANILLA]);
    g.turn = 0;
    g.phase = Phase::Main;
    g.turn_count = 1;
    g.memory = -1; // §6-1-4 (B4): turn-end condition met (memory on p1's side) → turn ends
    g.players[0].battle.push(
        Instance::new(1, vec!["T-NRF".into(), "T-VAN".into()]).with_buffs(vec![Buff::rule(
            BuffKind::Dp(3000),
            crate::DurationData::ThisTurn,
        )]),
    );
    let mut e = Engine::new(g, &reg);
    assert_eq!(e.act(Action::AdvancePhase), StepResult::Idle); // end p0's turn
    assert_eq!(e.committed().players[0].battle.len(), 0); // buff gone → 0 → deleted
    assert_eq!(
        e.committed().players[0].trash,
        vec!["T-NRF".to_string(), "T-VAN".to_string()]
    );
}

// ── battle-keyword proof cards ──

// <Piercing>, DP 5000.
static PIERCER: CardDef = CardDef {
    number: "T-PRC",
    name: "Piercemon",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(5),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    properties: &[Property::Piercing],
    ..CardDef::EMPTY
};

// <Retaliation>, DP 3000.
static RETALIATOR: CardDef = CardDef {
    number: "T-RTL",
    name: "Retalmon",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    level: CardNumber::new(4),
    dp: CardNumber::new(3000),
    play_cost: CardNumber::new(4),
    properties: &[Property::Retaliation],
    ..CardDef::EMPTY
};

#[test]
fn piercing_checks_security_after_deleting_target() {
    // §16-7: a <Piercing> 5000 attacks a 3000 Digimon → deletes it, then checks
    // the defending player's security (1 card) right before end of attack.
    let (reg, mut g) = setup(vec![&PIERCER, &VANILLA, &SMALL]);
    g.players[0].battle.push(on_field(1, "T-PRC")); // attacker, <Piercing>
    g.players[1].battle.push(suspended_on_field(2, "T-VAN")); // target, 3000, suspended
    g.players[1].security = vec!["T-SML".into()];
    let mut e = Engine::new(g, &reg);
    assert_eq!(
        e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(2)
        }),
        StepResult::Idle
    );
    assert_eq!(e.committed().players[1].battle.len(), 0); // target deleted in battle
    assert_eq!(e.committed().players[0].battle.len(), 1); // attacker survives
    assert!(e.committed().players[1].security.is_empty()); // <Piercing> checked it
    assert_eq!(
        e.committed().players[1].trash,
        vec!["T-VAN".to_string(), "T-SML".to_string()] // battle delete, then security
    );
}

#[test]
fn retaliation_deletes_battle_opponent() {
    // §16-13: a <Retaliation> 3000 loses to a 5000 attacker → it's deleted, and
    // it drags the attacker down with it regardless of the attacker's higher DP.
    let (reg, mut g) = setup(vec![&BLOCKER, &RETALIATOR]);
    g.players[0].battle.push(on_field(1, "T-BLK")); // attacker, 5000 (no retaliation)
    g.players[1].battle.push(suspended_on_field(2, "T-RTL")); // defender, 3000, <Retaliation>, suspended
    let mut e = Engine::new(g, &reg);
    assert_eq!(
        e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(2)
        }),
        StepResult::Idle
    );
    assert_eq!(e.committed().players[1].battle.len(), 0); // defender deleted (lost)
    assert_eq!(e.committed().players[0].battle.len(), 0); // attacker dragged down
}

// ── summoning-sickness / Rush / Reboot proof cards ──

// <Rush>, DP 4000.
static RUSH: CardDef = CardDef {
    number: "T-RSH",
    name: "Rushmon",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    properties: &[Property::Rush],
    ..CardDef::EMPTY
};

// <Reboot>, DP 4000.
static REBOOT: CardDef = CardDef {
    number: "T-RBT",
    name: "リブートモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    properties: &[Property::Reboot],
    ..CardDef::EMPTY
};

#[test]
fn summoning_sickness_blocks_attack() {
    // §7-1-2-1: a Digimon can't attack the turn it was played → declaring an attack
    // with a just-played Digimon is a no-op (security untouched, never suspended).
    let (reg, mut g) = setup(vec![&VANILLA]);
    g.players[0].hand = vec!["T-VAN".into()];
    g.players[1].security = vec!["T-VAN".into()];
    let mut e = Engine::new(g, &reg);
    e.act(Action::PlayFromHand { player: 0, idx: 0 });
    let iid = e.committed().players[0].battle[0].iid;
    e.act(Action::Attack {
        attacker: iid,
        target: crate::AttackTargetData::Player,
    });
    assert_eq!(e.committed().players[1].security.len(), 1); // no attack happened
    assert!(!e.committed().players[0].battle[0].suspended); // never declared
}

#[test]
fn rush_can_attack_the_turn_played() {
    // §16-15 / §1-3-1: <Rush> overrides the no-attack-when-played rule → a freshly
    // played <Rush> Digimon attacks this turn and checks security.
    let (reg, mut g) = setup(vec![&RUSH, &SECOPT]);
    g.players[0].hand = vec!["T-RSH".into()];
    g.players[1].security = vec!["T-OPT".into()];
    g.memory = 10; // economy: keep memory on p0's side so the play doesn't end the turn before the attack
    let mut e = Engine::new(g, &reg);
    e.act(Action::PlayFromHand { player: 0, idx: 0 });
    let iid = e.committed().players[0].battle[0].iid;
    assert_eq!(
        e.act(Action::Attack {
            attacker: iid,
            target: crate::AttackTargetData::Player
        }),
        StepResult::Idle
    );
    assert!(e.committed().players[1].security.is_empty()); // <Rush> attacked
    assert!(e.committed().players[0].battle[0].suspended); // attacker declared (suspended)
}

#[test]
fn reboot_unsuspends_on_opponents_unsuspend() {
    // §16-11: p1's <Reboot> Digimon also unsuspends during p0's unsuspend phase; a
    // plain Digimon of p1 stays suspended.
    let (reg, mut g) = setup(vec![&REBOOT, &VANILLA]);
    g.turn = 0;
    g.phase = Phase::Unsuspend;
    g.turn_count = 1;
    let mut rb = on_field(1, "T-RBT");
    rb.suspended = true;
    g.players[1].battle.push(rb); // p1's <Reboot>, suspended
    let mut va = on_field(2, "T-VAN");
    va.suspended = true;
    g.players[1].battle.push(va); // p1's plain Digimon, suspended
    let mut e = Engine::new(g, &reg);
    assert_eq!(e.act(Action::AdvancePhase), StepResult::Idle); // p0's unsuspend phase
    assert!(!e.committed().players[1].battle[0].suspended); // <Reboot> unsuspended
    assert!(e.committed().players[1].battle[1].suspended); // plain one stays suspended
}

// ── digivolution (§8) proof cards ──

// A Lv.3 red base to digivolve from.
static BASE: CardDef = CardDef {
    number: "T-BAS",
    name: "Basemon",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(3),
    dp: CardNumber::new(3000),
    play_cost: CardNumber::new(3),
    ..CardDef::EMPTY
};

// Lv.4 red; [Digivolve] from a red Lv.3 (cost 3). [When Digivolving] gain 1 memory.
static EVO: CardDef = CardDef {
    number: "T-EVO",
    name: "Evomon",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
        level: Some(3),
        cost: 3,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    effects: &[Effect::new(
        When::WhenDigivolving,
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
    ..CardDef::EMPTY
};

#[test]
fn digivolve_stacks_draws_and_triggers() {
    // §8-1: EVO digivolves from the Lv.3 BASE → it's stacked on top, the §8-1-3
    // draw-1 bonus (engine RULE) draws a card, and EVO's [When Digivolving] (card
    // DATA) gains 1 memory.
    let (reg, mut g) = setup(vec![&BASE, &EVO, &VANILLA]);
    g.players[0].battle.push(on_field(1, "T-BAS"));
    g.players[0].hand = vec!["T-EVO".into()];
    g.players[0].deck = vec!["T-VAN".into()];
    g.memory = 3; // economy: pre-fund EVO's digivolve cost (3) so the gained-memory assertion is unchanged
    let mut e = Engine::new(g, &reg);
    assert_eq!(
        e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1
        }),
        StepResult::Idle
    );
    assert_eq!(
        e.committed().players[0].battle[0].stack(),
        vec!["T-BAS".to_string(), "T-EVO".to_string()] // EVO stacked on top
    );
    assert_eq!(e.committed().players[0].hand, vec!["T-VAN".to_string()]); // §8-1-3 drew 1
    assert!(e.committed().players[0].deck.is_empty());
    assert_eq!(e.committed().memory, 1); // [When Digivolving] gained 1 memory
}

#[test]
fn digivolve_requirement_mismatch_is_noop() {
    // §8-1-2-1: EVO needs a red Lv.3 source; a Lv.4 black DELETER doesn't qualify →
    // the digivolution is illegal and a no-op (no stack change, no draw, card stays).
    let (reg, mut g) = setup(vec![&DELETER, &EVO]);
    g.players[0].battle.push(on_field(1, "T-DEL1")); // Lv.4 black
    g.players[0].hand = vec!["T-EVO".into()];
    g.players[0].deck = vec!["T-DEL1".into()];
    let mut e = Engine::new(g, &reg);
    assert_eq!(
        e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1
        }),
        StepResult::Idle
    );
    assert_eq!(
        e.committed().players[0].battle[0].stack(),
        vec!["T-DEL1".to_string()] // unchanged
    );
    assert_eq!(e.committed().players[0].hand, vec!["T-EVO".to_string()]); // still in hand
    assert_eq!(e.committed().players[0].deck.len(), 1); // no bonus draw
}

// ── Security-Digimon battle (§13-1-8-3) proof cards ──

// <Jamming>, DP 1000 (weak, to lose a Security-Digimon battle on DP).
static JAM: CardDef = CardDef {
    number: "T-JAM",
    name: "Jammon",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(2),
    properties: &[Property::Jamming],
    ..CardDef::EMPTY
};

#[test]
fn security_digimon_deletes_weak_checker() {
    // §13-1-8-3 / §14: a 1000 checker attacks into a 3000 Digimon security card →
    // the revealed card is a Security Digimon, a battle occurs, the checker loses and
    // is deleted; the Security Digimon is then trashed by the check (§13-1-8-4).
    let (reg, mut g) = setup(vec![&SMALL, &VANILLA]);
    g.players[0].battle.push(on_field(1, "T-SML")); // checker, 1000
    g.players[1].security = vec!["T-VAN".into()]; // Security Digimon, 3000
    let mut e = Engine::new(g, &reg);
    assert_eq!(
        e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player
        }),
        StepResult::Idle
    );
    assert_eq!(e.committed().players[0].battle.len(), 0); // checker deleted by the battle
    assert!(e.committed().players[1].security.is_empty()); // 1 checked
    assert_eq!(e.committed().players[1].trash, vec!["T-VAN".to_string()]); // → trash
    assert_eq!(e.committed().players[0].trash, vec!["T-SML".to_string()]); // checker → trash
    assert_eq!(e.committed().winner(), None);
}

#[test]
fn jamming_survives_security_digimon_battle() {
    // §16-9: a <Jamming> 1000 checker isn't deleted by a battle vs a Security Digimon,
    // even though it loses on DP (3000) — it survives and the card is still trashed.
    let (reg, mut g) = setup(vec![&JAM, &VANILLA]);
    g.players[0].battle.push(on_field(1, "T-JAM")); // <Jamming>, 1000
    g.players[1].security = vec!["T-VAN".into()]; // Security Digimon, 3000
    let mut e = Engine::new(g, &reg);
    assert_eq!(
        e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player
        }),
        StepResult::Idle
    );
    assert_eq!(e.committed().players[0].battle.len(), 1); // <Jamming> survives
    assert!(e.committed().players[1].security.is_empty()); // still checked + trashed
    assert_eq!(e.committed().players[1].trash, vec!["T-VAN".to_string()]);
}

#[test]
fn losing_security_digimon_is_not_deleted_no_on_deletion() {
    // §14-2-3: a Security Digimon that LOSES the battle is not "deleted" (only trashed
    // by the check), so its [On Deletion] does NOT fire. A 5000 checker beats the 4000
    // ONDEL_DRAW security Digimon, yet p1 does not draw.
    let (reg, mut g) = setup(vec![&BLOCKER, &ONDEL_DRAW, &VANILLA]);
    g.players[0].battle.push(on_field(1, "T-BLK")); // checker, 5000
    g.players[1].security = vec!["T-DEL".into()]; // ONDEL_DRAW, 4000, [On Deletion] draw 1
    g.players[1].deck = vec!["T-VAN".into()]; // would be drawn IF [On Deletion] fired
    let mut e = Engine::new(g, &reg);
    assert_eq!(
        e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player
        }),
        StepResult::Idle
    );
    assert_eq!(e.committed().players[0].battle.len(), 1); // checker wins, survives
    assert!(e.committed().players[1].security.is_empty());
    assert_eq!(e.committed().players[1].deck.len(), 1); // §14-2-3: NOT deleted → no draw
    assert_eq!(e.committed().players[1].trash, vec!["T-DEL".to_string()]); // just trashed
}

// ── Use Option (§9) / DUAL proof cards ──

// A plain Option card: [Main] Draw 1.
static OPT_DRAW: CardDef = CardDef {
    number: "T-OPTD",
    name: "Drawption",
    card_type: CardType::Option,
    colors: &[Color::Blue],
    play_cost: CardNumber::new(2),
    effects: &[Effect::option_use(EffectProgram {
        turn: TurnScope::Unmarked,
        uses_per_turn: 0,
        condition: None,
        run: |ctx| {
            Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Draw {
                player: ctx.controller,
                n: 1,
            }]))
        },
    })],
    ..CardDef::EMPTY
};

// A DUAL card (a Digimon usable as an Option). On the field it is a plain 4000
// Digimon (its `effects` are empty); USED as an Option it runs the Option side's
// [Main] (gain 1 memory). Which side is chosen by the action, not the card.
static DUAL: CardDef = CardDef {
    number: "T-DUAL",
    name: "Dualmon",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    dual: Some(DualSide {
        name: "Test Option",
        colors: &[Color::Yellow],
        use_cost: CardNumber::new(2),
        option_effect: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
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
        })],
    }),
    ..CardDef::EMPTY
};

#[test]
fn use_plain_option_runs_main_and_trashes() {
    // §9-1: using OPT_DRAW runs its [Main] (draw 1) then trashes the card (§9-1-5).
    // §4-22 (B2): a Blue Option needs a Blue field card → place a Blue DRAW_ON_PLAY (it
    // is pre-placed, so its [On Play] does NOT fire — only the color requirement matters).
    let (reg, mut g) = setup(vec![&OPT_DRAW, &VANILLA, &DRAW_ON_PLAY]);
    g.players[0].hand = vec!["T-OPTD".into()];
    g.players[0].deck = vec!["T-VAN".into()];
    g.players[0].battle.push(on_field(9, "EX-001")); // Blue field card (color req)
    let mut e = Engine::new(g, &reg);
    assert_eq!(
        e.act(Action::UseOption {
            player: 0,
            hand_idx: 0
        }),
        StepResult::Idle
    );
    assert_eq!(e.committed().players[0].hand, vec!["T-VAN".to_string()]); // [Main] drew
    assert_eq!(e.committed().players[0].trash, vec!["T-OPTD".to_string()]); // used → trash
    assert!(e.committed().players[0].deck.is_empty());
}

#[test]
fn dual_card_used_as_option_runs_option_side() {
    // §4-6 / §9-1: USING the DUAL card runs its Option-side [Main] (gain 1 memory) and
    // trashes it — it does NOT enter the battle area. §4-22 (B2): a Yellow DUAL/Option
    // needs a Yellow field card → place a Yellow TUTOR (pre-placed, no [On Play]).
    let (reg, mut g) = setup(vec![&DUAL, &TUTOR]);
    g.players[0].hand = vec!["T-DUAL".into()];
    g.players[0].battle.push(on_field(9, "T-TUT")); // Yellow field card (color req)
    g.memory = 2; // economy: pre-fund the DUAL Option-side use cost (2) so the gained-memory assertion is unchanged
    let mut e = Engine::new(g, &reg);
    assert_eq!(
        e.act(Action::UseOption {
            player: 0,
            hand_idx: 0
        }),
        StepResult::Idle
    );
    assert_eq!(e.committed().memory, 1); // Option-side [Main] gained memory
    assert_eq!(e.committed().players[0].battle.len(), 1); // only the Yellow color-req card
    assert_eq!(e.committed().players[0].trash, vec!["T-DUAL".to_string()]); // trashed
}

#[test]
fn a_dual_card_cannot_be_played_to_the_field() {
    // §4-6-2 names the two ways to USE a DUAL card — digivolving with the Digimon information, or
    // using the Option information — and every printed DUAL card says the same thing in its own
    // words: `Can't play to the field.` above its cost circle. §4-6-3 ("a DUAL card placed on the
    // field is a Digimon") is about a card that already REACHED the field, which this one never
    // does; it used to be read here as a licence to play it.
    let (reg, mut g) = setup(vec![&DUAL]);
    g.players[0].hand = vec!["T-DUAL".into()];
    g.memory = 4;
    assert!(
        !legal_actions(&g, &reg)
            .expect("board query settles")
            .iter()
            .any(|a| matches!(a, Action::PlayFromHand { player: 0, idx: 0 })),
        "no play is offered for the DUAL card"
    );
    let mut e = Engine::new(g, &reg);
    assert_eq!(
        e.act(Action::PlayFromHand { player: 0, idx: 0 }),
        StepResult::Idle
    );
    let c = e.committed();
    assert!(c.players[0].battle.is_empty(), "it never reached the field");
    assert_eq!(c.players[0].hand, vec!["T-DUAL".to_string()]);
    assert_eq!(c.memory, 4, "and nothing was paid");
}

// ── <Raid> (§16-23) proof card ──

// <Raid>, DP 6000.
static RAID: CardDef = CardDef {
    number: "T-RAID",
    name: "Raidmon",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    level: CardNumber::new(6),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(7),
    properties: &[Property::Raid],
    ..CardDef::EMPTY
};

#[test]
fn raid_switches_to_highest_dp_unsuspended() {
    // §16-23: attacking the player, <Raid> lets the attacker switch to the opponent's
    // highest-DP unsuspended Digimon (DELETER 4000 over VANILLA 3000) → a battle with
    // it instead; the 6000 attacker deletes it.
    let (reg, mut g) = setup(vec![&RAID, &VANILLA, &DELETER]);
    g.players[0].battle.push(on_field(1, "T-RAID")); // <Raid>, 6000
    g.players[1].battle.push(on_field(10, "T-VAN")); // 3000 unsuspended
    g.players[1].battle.push(on_field(11, "T-DEL1")); // 4000 unsuspended (highest)
    let mut e = Engine::new(g, &reg);
    assert_eq!(
        e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player
        }),
        StepResult::AwaitDecision
    );
    let d = e.decision().unwrap();
    assert_eq!(d.chooser, 0); // the ATTACKER chooses the Raid target
    assert_eq!(
        d.kind,
        DecisionKind::ChooseDigimon {
            options: vec![11], // only the highest-DP unsuspended (DELETER)
            min: 0,
            max: 1,
            allow_none: false,
        }
    );
    assert_eq!(e.answer_choice(Answer::Iids(vec![11])), StepResult::Idle);
    assert_eq!(e.committed().players[1].battle.len(), 1); // DELETER deleted in battle
    assert_eq!(e.committed().players[1].battle[0].iid, 10); // VANILLA stays
    assert_eq!(e.committed().players[0].battle.len(), 1); // attacker survives
}

#[test]
fn raid_reannounce_is_marked_switched() {
    // §11-2-7-2/3: the declaration emits AttackDeclared{switched:false}; the ＜Raid＞ target
    // switch RE-announces with switched:true — the client renders that as a target update,
    // not a second attack (the double-cut-in bug).
    let (reg, mut g) = setup(vec![&RAID, &VANILLA, &DELETER]);
    g.players[0].battle.push(on_field(1, "T-RAID"));
    g.players[1].battle.push(on_field(10, "T-VAN"));
    g.players[1].battle.push(on_field(11, "T-DEL1"));
    let mut e = Engine::new(g, &reg);
    e.act(Action::Attack {
        attacker: 1,
        target: crate::AttackTargetData::Player,
    });
    assert_eq!(e.answer_choice(Answer::Iids(vec![11])), StepResult::Idle);
    let flags: Vec<bool> = e
        .events()
        .iter()
        .filter_map(|x| match x {
            ClientEvent::AttackDeclared { switched, .. } => Some(*switched),
            _ => None,
        })
        .collect();
    assert_eq!(
        flags,
        vec![false, true],
        "expected one declaration then one switched re-announce; got {:?}",
        e.events()
    );
}

#[test]
fn raid_declined_keeps_declared_player_target() {
    // §16-23 is optional: declining the switch keeps the declared player target → a
    // normal security check (the opponent's Digimon are untouched).
    let (reg, mut g) = setup(vec![&RAID, &VANILLA, &DELETER, &SECOPT]);
    g.players[0].battle.push(on_field(1, "T-RAID"));
    g.players[1].battle.push(on_field(10, "T-VAN"));
    g.players[1].battle.push(on_field(11, "T-DEL1"));
    g.players[1].security = vec!["T-OPT".into()];
    let mut e = Engine::new(g, &reg);
    e.act(Action::Attack {
        attacker: 1,
        target: crate::AttackTargetData::Player,
    });
    assert_eq!(e.answer_choice(Answer::Iids(vec![])), StepResult::Idle); // decline the switch
    assert!(e.committed().players[1].security.is_empty()); // player target → 1 checked
    assert_eq!(e.committed().players[1].battle.len(), 2); // both opp Digimon untouched
    assert_eq!(e.committed().players[0].battle.len(), 1); // attacker survives
}

// ── immediate-keyword auto-expansion (Property → fixed behaviour) proof cards ──

// <Evade>, DP 1000 — declared as a Property, NOT a hand-written Effect.
static KW_EVADE: CardDef = CardDef {
    number: "T-KEV",
    name: "Kevmon",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(2),
    properties: &[Property::Evade],
    ..CardDef::EMPTY
};

// <Barrier>, DP 1000.
static KW_BARRIER: CardDef = CardDef {
    number: "T-KBR",
    name: "Kbrmon",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(2),
    properties: &[Property::Barrier],
    ..CardDef::EMPTY
};

#[test]
fn keyword_evade_prevents_by_suspending() {
    // §16-22 auto-expanded from Property::Evade: DELETER would delete the <Evade>
    // Digimon → its controller is asked, says yes → it suspends and is NOT deleted.
    let (reg, mut g) = setup(vec![&DELETER, &KW_EVADE]);
    g.players[0].hand = vec!["T-DEL1".into()];
    g.players[1].battle.push(on_field(11, "T-KEV")); // only target → forced
    g.memory = 10; // economy: keep memory on p0's side so paying the play cost doesn't end the turn mid-test
    let mut e = Engine::new(g, &reg);
    // The delete target pick is forced (sole opponent, iid 11) and asked first.
    assert_eq!(
        e.act(Action::PlayFromHand { player: 0, idx: 0 }),
        StepResult::AwaitDecision
    );
    assert_eq!(
        e.answer_choice(Answer::Iids(vec![11])),
        StepResult::AwaitDecision
    ); // delete target
    let d = e.decision().unwrap();
    assert_eq!(d.chooser, 1); // the <Evade> Digimon's controller decides
    assert_eq!(d.kind, DecisionKind::YesNo);
    // The decision pauses inside the DELETER's op chain — the prompt names it as
    // the cause (engine-stamped in `apply_sequence` as the pause unwinds, replacing the frontend
    // event-order guess that mislabelled unrelated decisions). Revert the stamp -> None -> fails.
    assert_eq!(
        d.prompt.cause.as_deref(),
        Some("T-DEL1"),
        "the opponent effect that provoked the <Evade> ask is the decision's cause"
    );
    assert_eq!(e.answer_choice(Answer::Bool(true)), StepResult::Idle);
    assert_eq!(e.committed().players[1].battle.len(), 1); // NOT deleted
    assert!(e.committed().players[1].battle[0].suspended); // paid: suspended
    // An ACCEPTED prevent must announce itself — the counter narrative was
    // otherwise invisible in the log (only the cost's board facts appeared). Reverting the
    // `push_prevent_activated` emit in `keyword_prevent_leave` fails this.
    assert!(
        e.events().iter().any(|ev| matches!(
            ev,
            ClientEvent::EffectActivated {
                source,
                owner: 1,
                timing: Some(EffectTiming::Prevent),
                prevent_kw: Some(kw),
                ..
            } if source.card.as_deref() == Some("T-KEV") && kw == "Evade"
        )),
        "an accepted <Evade> logs an EffectActivated tagged prevent_kw = \"Evade\"; got {:?}",
        e.events()
    );
}

#[test]
fn keyword_evade_declined_allows_deletion() {
    // Declining the optional <Evade> cost lets the deletion through.
    let (reg, mut g) = setup(vec![&DELETER, &KW_EVADE]);
    g.players[0].hand = vec!["T-DEL1".into()];
    g.players[1].battle.push(on_field(11, "T-KEV"));
    let mut e = Engine::new(g, &reg);
    e.act(Action::PlayFromHand { player: 0, idx: 0 });
    assert_eq!(
        e.answer_choice(Answer::Iids(vec![11])),
        StepResult::AwaitDecision
    ); // forced delete target
    assert_eq!(e.answer_choice(Answer::Bool(false)), StepResult::Idle); // decline evade
    assert_eq!(e.committed().players[1].battle.len(), 0); // deleted
    assert_eq!(e.committed().players[1].trash, vec!["T-KEV".to_string()]);
    // A DECLINED prevent stays silent — no phantom "activated" line.
    assert!(
        !e.events().iter().any(|ev| matches!(
            ev,
            ClientEvent::EffectActivated {
                timing: Some(EffectTiming::Prevent),
                ..
            }
        )),
        "a declined <Evade> must not log a Prevent activation"
    );
}

#[test]
fn keyword_barrier_prevents_in_battle_by_trashing_security() {
    // §16-25 auto-expanded: a 1000 <Barrier> Digimon would lose a battle vs a 3000
    // attacker → its controller trashes the top of their security to prevent it.
    let (reg, mut g) = setup(vec![&VANILLA, &KW_BARRIER, &SECOPT]);
    g.players[0].battle.push(on_field(1, "T-VAN")); // attacker, 3000
    g.players[1].battle.push(suspended_on_field(2, "T-KBR")); // <Barrier>, 1000, target
    g.players[1].security = vec!["T-OPT".into()];
    let mut e = Engine::new(g, &reg);
    assert_eq!(
        e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(2)
        }),
        StepResult::AwaitDecision
    );
    assert_eq!(e.decision().unwrap().chooser, 1); // <Barrier> controller decides
    assert_eq!(e.answer_choice(Answer::Bool(true)), StepResult::Idle);
    assert_eq!(e.committed().players[1].battle.len(), 1); // <Barrier> survived
    assert!(e.committed().players[1].security.is_empty()); // paid: top security trashed
    assert_eq!(e.committed().players[0].battle.len(), 1); // attacker survives
    // The activation is tagged with the keyword so the UI names it (mirrors the <Evade> test).
    assert!(
        e.events().iter().any(|ev| matches!(
            ev,
            ClientEvent::EffectActivated { timing: Some(EffectTiming::Prevent), prevent_kw: Some(kw), .. }
            if kw == "Barrier"
        )),
        "an accepted <Barrier> logs an EffectActivated tagged prevent_kw = \"Barrier\"; got {:?}",
        e.events()
    );
}

// ── board-wide persistent scope (§15-8-2) proof card ──

// [All Turns] Your OTHER Digimon get +2000 DP. (board-wide persistent, DP 2000)
static LEADER: CardDef = CardDef {
    number: "T-LEAD",
    name: "Leadermon",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(4),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(4),
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::YourOther,
        turn: TurnScope::Always,
        apply: PersistentApply::DpAndKeyword(|_| vec![Modifier::Dp(2000)]),
    }],
    ..CardDef::EMPTY
};

#[test]
fn board_wide_persistent_buffs_your_other_digimon() {
    // §15-8-2: LEADER gives your OTHER Digimon +2000 DP → VANILLA fights at 3000+2000
    // = 5000 and beats a 4000 opponent (it would LOSE at its printed 3000). The buff
    // does not reach the opponent's 4000, nor (being "other") LEADER itself.
    let (reg, mut g) = setup(vec![&LEADER, &VANILLA, &DELETER]);
    g.players[0].battle.push(on_field(1, "T-LEAD")); // board-wide source
    g.players[0].battle.push(on_field(2, "T-VAN")); // 3000 → 5000 with LEADER
    g.players[1].battle.push(suspended_on_field(3, "T-DEL1")); // 4000 target
    let mut e = Engine::new(g, &reg);
    assert_eq!(
        e.act(Action::Attack {
            attacker: 2,
            target: crate::AttackTargetData::Digimon(3)
        }),
        StepResult::Idle
    );
    assert_eq!(e.committed().players[1].battle.len(), 0); // 4000 opponent deleted (lost to 5000)
    assert_eq!(e.committed().players[0].battle.len(), 2); // LEADER + VANILLA both survive
}

// ── [Once Per Turn] (§15-14-1) proof card ──

// [Main] (Once Per Turn) Gain 1 memory.
static ONCE_MAIN: CardDef = CardDef {
    number: "T-ONCE",
    name: "Oncemon",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(4),
    dp: CardNumber::new(3000),
    play_cost: CardNumber::new(4),
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 1,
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
    ..CardDef::EMPTY
};

#[test]
fn once_per_turn_blocks_second_use_and_resets_next_turn() {
    // §15-14-1: a [Once Per Turn] [Main] gains memory on the first activation, is
    // blocked on the second the same turn, and works again after the turn resets.
    let (reg, mut g) = setup(vec![&ONCE_MAIN, &VANILLA]);
    g.turn = 0;
    g.turn_count = 1;
    g.players[0].battle.push(on_field(1, "T-ONCE"));
    g.players[1].deck = vec!["T-VAN".into()]; // p1 draws when its turn opens
    g.players[0].deck = vec!["T-VAN".into()]; // p0 draws when its turn re-opens
    let mut e = Engine::new(g, &reg);
    assert_eq!(e.act(Action::ActivateMain { iid: 1 }), StepResult::Idle);
    assert_eq!(e.committed().memory, 1); // first use gained 1
    assert_eq!(e.act(Action::ActivateMain { iid: 1 }), StepResult::Idle);
    assert_eq!(e.committed().memory, 1); // second use this turn is blocked → no gain
    // p0 passes → turn ends (used_once resets), p1's turn opens.
    assert_eq!(e.act(Action::Pass), StepResult::Idle);
    assert_eq!(e.committed().memory, -3); // 3 on p1's side
    // p1 passes back → p0's turn re-opens (a [Main] is the turn player's
    // Main-phase action, so the reset can only be observed on p0's turn).
    assert_eq!(e.act(Action::Pass), StepResult::Idle);
    assert_eq!(e.committed().memory, 3); // p1 passed → 3 on p0's side, p0's turn again
    // the [Main] is usable again after the reset (gains 1 more).
    assert_eq!(e.act(Action::ActivateMain { iid: 1 }), StepResult::Idle);
    assert_eq!(e.committed().memory, 4); // 3 + 1 → reset worked
}

// ── breeding phase (§6-4) proof card ──

// A Digi-Egg (Lv.2, no DP).
static EGG: CardDef = CardDef {
    number: "T-EGG",
    name: "Eggmon",
    card_type: CardType::DigiEgg,
    colors: &[Color::Red],
    level: CardNumber::new(2),
    ..CardDef::EMPTY
};

#[test]
fn breeding_hatch_places_egg() {
    // §6-4: with an empty breeding area and an egg deck, the turn player may hatch →
    // the Digi-Egg enters the breeding area.
    let (reg, mut g) = setup(vec![&EGG]);
    g.turn = 0;
    g.phase = Phase::Breeding;
    g.turn_count = 1;
    g.players[0].egg_deck = vec!["T-EGG".into()];
    let mut e = Engine::new(g, &reg);
    assert_eq!(e.act(Action::AdvancePhase), StepResult::AwaitDecision);
    let d = e.decision().unwrap();
    assert_eq!(d.chooser, 0);
    assert_eq!(
        d.kind,
        DecisionKind::ChooseMode {
            labels: ["nothing", "hatch"].map(PromptText::uniform).to_vec(),
            target_iids: Vec::new(),
            decline: None,
        }
    );
    assert_eq!(e.answer_choice(Answer::Number(1)), StepResult::Idle); // hatch
    assert_eq!(e.committed().players[0].breeding.len(), 1); // egg hatched
    assert!(e.committed().players[0].egg_deck.is_empty());
    assert_eq!(e.committed().phase, Phase::Main);
}

#[test]
fn breeding_move_promotes_lv3_to_battle() {
    // §6-4: a Lv.3+ Digimon in the breeding area may be moved to the battle area.
    let (reg, mut g) = setup(vec![&VANILLA]);
    g.turn = 0;
    g.phase = Phase::Breeding;
    g.turn_count = 1;
    g.players[0].breeding.push(on_field(1, "T-VAN")); // Lv.3 in breeding
    let mut e = Engine::new(g, &reg);
    assert_eq!(e.act(Action::AdvancePhase), StepResult::AwaitDecision);
    assert_eq!(
        e.decision().unwrap().kind,
        DecisionKind::ChooseMode {
            labels: ["nothing", "move"].map(PromptText::uniform).to_vec(),
            target_iids: Vec::new(),
            decline: None,
        } // nothing / move
    );
    assert_eq!(e.answer_choice(Answer::Number(1)), StepResult::Idle); // move
    assert_eq!(e.committed().players[0].battle.len(), 1); // promoted to battle
    assert!(e.committed().players[0].breeding.is_empty());
}

#[test]
fn breeding_area_digivolution() {
    // §3-4-6 / §8-1: a breeding-area Digimon may be digivolved (raising the egg up its
    // line). The card stacks IN the breeding area; the §8-1-3 draw bonus still applies.
    let reg = card_registry();
    let mut g = Game::new();
    g.turn = 0;
    g.phase = Phase::Main;
    g.turn_count = 1;
    g.memory = 3;
    g.players[0].breeding.push(on_field(1, "ST1-03")); // Lv.3 base in the breeding area
    g.players[0].hand.push("ST1-06".into()); // Lv.4, digivolves from Lv.3 for cost 2
    let mut e = Engine::new(g, &reg);
    // The breeding-area digivolve is offered (the bug: it used to be battle-area only).
    assert!(
        legal_actions(e.committed(), &reg)
            .expect("board query settles")
            .contains(&Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            })
    );
    assert_eq!(
        e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1
        }),
        StepResult::Idle
    );
    let c = e.committed();
    assert_eq!(c.players[0].breeding[0].stack(), vec!["ST1-03", "ST1-06"]); // stacked in breeding
    assert!(c.players[0].battle.is_empty()); // NOT placed into the battle area
    assert_eq!(c.players[0].hand.len(), 0);
    assert_eq!(c.memory, 1); // §8-1-3: cost 2 paid from 3
}

// ── [Counter] (§11-3) proof card ──

// [Counter] Draw 1.
static COUNTER: CardDef = CardDef {
    number: "T-CTR",
    name: "Countermon",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    level: CardNumber::new(4),
    dp: CardNumber::new(3000),
    play_cost: CardNumber::new(4),
    effects: &[Effect::new(
        When::Counter,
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

#[test]
fn counter_timing_activates_defenders_counter() {
    // §11-3: after the attack is declared, the non-turn player may activate one
    // [Counter] effect (here, draw 1), then the attack proceeds (security check).
    let (reg, mut g) = setup(vec![&VANILLA, &COUNTER, &SECOPT]);
    g.players[0].battle.push(on_field(1, "T-VAN")); // attacker
    g.players[1].battle.push(on_field(2, "T-CTR")); // has a [Counter]
    g.players[1].deck = vec!["T-VAN".into()];
    g.players[1].security = vec!["T-OPT".into()];
    let mut e = Engine::new(g, &reg);
    assert_eq!(
        e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player
        }),
        StepResult::AwaitDecision
    );
    let d = e.decision().unwrap();
    assert_eq!(d.chooser, 1); // the NON-turn (defending) player chooses
    // A3 (ST15): the counter window is a unified `ChooseCards` over the counter SOURCE cards
    // (a field `[Counter]` named by its top card, or a `{Hand}[Counter]` named by the hand card),
    // since a hand card has no field iid. Here the single option is the field Countermon (T-CTR).
    assert_eq!(
        d.kind,
        DecisionKind::ChooseCards {
            locations: Vec::new(),
            hidden: Vec::new(),
            piles: Vec::new(),
            positions: Vec::new(),
            options: vec!["T-CTR".to_string()],
            min: 0,
            max: 1,
            // Counter options are zone-tagged (field [Counter] vs hand ＜Blast＞).
            zones: vec![CardZone::Battle],
            name_keys: Vec::new(),
            allow_none: false,
        }
    );
    // Answer = the chosen index into the offered list (0 = the Countermon), `Indices(vec![])` declines.
    assert_eq!(e.answer_choice(Answer::Indices(vec![0])), StepResult::Idle);
    assert_eq!(e.committed().players[1].hand, vec!["T-VAN".to_string()]); // [Counter] drew
    assert!(e.committed().players[1].security.is_empty()); // attack still checked 1
    assert_eq!(e.committed().players[0].battle.len(), 1); // attacker survives
}

#[test]
fn link_requires_a_link_ability() {
    // §10-1-1: only a card that declares a `[Link]` requirement can be linked. A vanilla
    // Digimon (no `link`) must be neither offered as a Link nor applied if forced.
    // (Valid linking is covered by `b3_link_pays_cost_and_plugs_in`.)
    let (reg, mut g) = setup(vec![&VANILLA, &SMALL]);
    g.players[0].battle.push(on_field(1, "T-VAN"));
    g.players[0].hand = vec!["T-SML".into()]; // a vanilla card — no `[Link]`
    let mut e = Engine::new(g, &reg);
    assert!(
        !legal_actions(e.committed(), &reg)
            .expect("board query settles")
            .iter()
            .any(|a| matches!(a, Action::Link { .. })),
        "a card with no [Link] requirement must not be offered as a Link"
    );
    assert_eq!(
        e.act(Action::Link {
            player: 0,
            source: LinkSource::Hand(0),
            target: 1
        }),
        StepResult::Idle
    );
    assert!(e.committed().players[0].battle[0].links().is_empty()); // nothing linked
    assert_eq!(e.committed().players[0].hand, vec!["T-SML".to_string()]); // card stays in hand
}

// ── richer Filter (targeting criteria) proof card ──

// [On Play] Delete 1 of your opponent's Digimon with 3000 DP or less.
static DELETE_WEAK: CardDef = CardDef {
    number: "T-DWK",
    name: "Weakdelmon",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    effects: &[Effect::new(
        When::OnPlay,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                let t =
                    ctx.pick_digimon(crate::FilterData::opponent_digimon().max_dp(3000), false)?;
                Ok(crate::OutcomeData::Sequence(
                    t.into_iter()
                        .map(|iid| crate::OpData::Delete {
                            iid: ctx.game.test_reference(iid),
                        })
                        .collect(),
                ))
            },
        },
    )],
    ..CardDef::EMPTY
};

#[test]
fn filter_max_dp_only_targets_eligible() {
    // The criteria filter restricts targets: with a 3000 VANILLA and a 5000 BLOCKER,
    // "delete a Digimon with ≤3000 DP" can only hit the VANILLA → forced, no choice.
    let (reg, mut g) = setup(vec![&DELETE_WEAK, &VANILLA, &BLOCKER]);
    g.players[0].hand = vec!["T-DWK".into()];
    g.players[1].battle.push(on_field(10, "T-VAN")); // 3000 → eligible
    g.players[1].battle.push(on_field(11, "T-BLK")); // 5000 → NOT eligible
    let mut e = Engine::new(g, &reg);
    assert_eq!(
        e.act(Action::PlayFromHand { player: 0, idx: 0 }),
        StepResult::AwaitDecision
    );
    // Only the ≤3000 VANILLA (iid 10) is eligible ⇒ forced delete target.
    assert_eq!(e.answer_choice(Answer::Iids(vec![10])), StepResult::Idle);
    assert_eq!(e.committed().players[1].battle.len(), 1); // VANILLA deleted
    assert_eq!(e.committed().players[1].battle[0].iid, 11); // 5000 BLOCKER survives
}

// ── keyword/stat grants with duration (§15-12 / §15-13) proof card ──

// [On Play] This Digimon gains <Rush> until end of turn.
static GRANT_RUSH: CardDef = CardDef {
    number: "T-GRSH",
    name: "Grantmon",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    effects: &[Effect::new(
        When::OnPlay,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::GrantKeyword {
                        targets: ctx.self_iid.clone().into_iter().collect(),
                        keyword: Kw::Rush,
                        duration: crate::DurationData::ThisTurn,
                    },
                ]))
            },
        },
    )],
    ..CardDef::EMPTY
};

#[test]
fn granted_rush_lets_played_digimon_attack() {
    // §15-13: a granted <Rush> flows through has_keyword → the just-played Digimon may
    // attack the same turn (vs `summoning_sickness_blocks_attack` without the grant).
    let (reg, mut g) = setup(vec![&GRANT_RUSH, &SECOPT]);
    g.players[0].hand = vec!["T-GRSH".into()];
    g.players[1].security = vec!["T-OPT".into()];
    g.memory = 10; // economy: keep memory on p0's side so the play doesn't end the turn before the attack
    let mut e = Engine::new(g, &reg);
    e.act(Action::PlayFromHand { player: 0, idx: 0 }); // grants itself <Rush>
    let iid = e.committed().players[0].battle[0].iid;
    assert_eq!(
        e.act(Action::Attack {
            attacker: iid,
            target: crate::AttackTargetData::Player
        }),
        StepResult::Idle
    );
    assert!(e.committed().players[1].security.is_empty()); // attacked via granted <Rush>
}

#[test]
fn granted_blocker_participates_in_block_timing() {
    // §15-13: a Digimon with a granted <Blocker> buff can block — it shows up in block
    // timing exactly like a printed <Blocker>.
    let (reg, mut g) = setup(vec![&VANILLA]);
    g.turn = 1; // p1's turn — p1 attacks, p0 may block
    g.players[1].battle.push(on_field(1, "T-VAN")); // attacker, 3000
    let mut blk = on_field(2, "T-VAN"); // defender, 3000, granted <Blocker>
    blk.buffs_mut().push(Buff::rule(
        BuffKind::Keyword(Kw::Blocker),
        crate::DurationData::ThisTurn,
    ));
    g.players[0].battle.push(blk);
    g.players[0].security = vec!["T-VAN".into()];
    let mut e = Engine::new(g, &reg);
    assert_eq!(
        e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player
        }),
        StepResult::AwaitDecision // p0 offered the granted-blocker
    );
    let d = e.decision().unwrap();
    assert_eq!(d.chooser, 0);
    assert_eq!(
        d.kind,
        DecisionKind::ChooseDigimon {
            options: vec![2],
            min: 0,
            max: 1,
            allow_none: false,
        }
    );
    assert_eq!(e.answer_choice(Answer::Iids(vec![2])), StepResult::Idle); // block → 3000 vs 3000
    assert_eq!(e.committed().players[1].battle.len(), 0); // attacker deleted
    assert_eq!(e.committed().players[0].battle.len(), 0); // blocker deleted
    assert_eq!(e.committed().players[0].security.len(), 1); // security untouched (blocked)
}

// ── card-movement op proof cards (§4-7-8 / §16-6) ──

// [On Play] Return 1 of your opponent's Digimon to the hand.
static BOUNCER: CardDef = CardDef {
    number: "T-BNC",
    name: "Bouncemon",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    effects: &[Effect::new(
        When::OnPlay,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                let t = ctx.pick_digimon(crate::FilterData::opponent_digimon(), false)?;
                Ok(crate::OutcomeData::Sequence(
                    t.into_iter()
                        .map(|iid| crate::OpData::ReturnToHand {
                            iid: ctx.game.test_reference(iid),
                        })
                        .collect(),
                ))
            },
        },
    )],
    ..CardDef::EMPTY
};

// [On Play] Place the top card of your deck on top of your security stack.
static RECOVERY: CardDef = CardDef {
    number: "T-RCV",
    name: "Recovmon",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    effects: &[Effect::new(
        When::OnPlay,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::ToSecurityFromDeck {
                        player: ctx.controller,
                        n: 1,
                    },
                ]))
            },
        },
    )],
    ..CardDef::EMPTY
};

#[test]
fn return_to_hand_bounces_top_and_trashes_under() {
    // §4-7-8: bouncing a digivolved Digimon returns its TOP card to the owner's hand
    // and trashes the digivolution card(s) under it.
    let (reg, mut g) = setup(vec![&BOUNCER, &BASE, &EVO]);
    g.players[0].hand = vec!["T-BNC".into()];
    g.players[1]
        .battle
        .push(Instance::new(10, vec!["T-BAS".into(), "T-EVO".into()]));
    let mut e = Engine::new(g, &reg);
    assert_eq!(
        e.act(Action::PlayFromHand { player: 0, idx: 0 }),
        StepResult::AwaitDecision
    );
    // Sole opponent Digimon (iid 10) is the forced bounce target.
    assert_eq!(e.answer_choice(Answer::Iids(vec![10])), StepResult::Idle);
    assert!(e.committed().players[1].battle.is_empty());
    assert_eq!(e.committed().players[1].hand, vec!["T-EVO".to_string()]); // top → hand
    assert_eq!(e.committed().players[1].trash, vec!["T-BAS".to_string()]); // under → trash
}

#[test]
fn recovery_places_deck_top_on_security() {
    // §16-6: <Recovery> places the top of the deck onto the security stack.
    let (reg, mut g) = setup(vec![&RECOVERY, &VANILLA]);
    g.players[0].hand = vec!["T-RCV".into()];
    g.players[0].deck = vec!["T-VAN".into()];
    let mut e = Engine::new(g, &reg);
    assert_eq!(
        e.act(Action::PlayFromHand { player: 0, idx: 0 }),
        StepResult::Idle
    );
    assert_eq!(e.committed().players[0].security, vec!["T-VAN".to_string()]);
    assert!(e.committed().players[0].deck.is_empty());
}

// ── tutor / search-to-hand (CardFilter) proof cards ──

static TAMER: CardDef = CardDef {
    number: "T-TMR",
    name: "Tamermon",
    card_type: CardType::Tamer,
    colors: &[Color::Red],
    play_cost: CardNumber::new(2),
    ..CardDef::EMPTY
};

// [On Play] Add 1 Tamer card from your trash to your hand.
static TUTOR: CardDef = CardDef {
    number: "T-TUT",
    name: "Tutormon",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    effects: &[Effect::new(
        When::OnPlay,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                let picks = ctx.pick_zone_cards(
                    ctx.controller,
                    CardZone::Trash,
                    CardFilter::any().card_type(CardType::Tamer),
                    1,
                    1,
                )?;
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::MoveToHand {
                        player: ctx.controller,
                        zone: CardZone::Trash,
                        indices: picks,
                    },
                ]))
            },
        },
    )],
    ..CardDef::EMPTY
};

#[test]
fn tutor_adds_matching_card_from_trash() {
    // CardFilter search: the only Tamer in the trash is taken (forced) to the hand;
    // the non-Tamer cards are left where they were.
    let (reg, mut g) = setup(vec![&TUTOR, &TAMER, &VANILLA, &SMALL]);
    g.players[0].hand = vec!["T-TUT".into()];
    g.players[0].trash = vec!["T-VAN".into(), "T-TMR".into(), "T-SML".into()];
    let mut e = Engine::new(g, &reg);
    assert_eq!(
        e.act(Action::PlayFromHand { player: 0, idx: 0 }),
        StepResult::AwaitDecision
    );
    // Exactly one Tamer matches (index 0 of the matching list) ⇒ forced search pick.
    assert_eq!(e.answer_choice(Answer::Indices(vec![0])), StepResult::Idle);
    assert!(
        e.committed().players[0]
            .hand
            .iter()
            .any(|card| card.number() == &"T-TMR".to_string())
    ); // tutored
    let trash = &e.committed().players[0].trash;
    assert_eq!(trash, &vec!["T-VAN".to_string(), "T-SML".to_string()]);
}

// [On Play] "search your deck" — the shape §3-1-2-2-1 forbids, kept here as the negative control.
static DECK_PEEKER: CardDef = CardDef {
    number: "T-PEEK",
    name: "Peekmon",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    effects: &[Effect::new(
        When::OnPlay,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                let picks = ctx.pick_zone_cards(
                    ctx.controller,
                    CardZone::Deck,
                    CardFilter::any().card_type(CardType::Tamer),
                    0,
                    1,
                )?;
                if picks.is_empty() {
                    return Ok(crate::OutcomeData::Nothing); // nothing presented ⇒ nothing moved, deck unshuffled
                }
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::MoveToHand {
                        player: ctx.controller,
                        zone: CardZone::Deck,
                        indices: picks,
                    },
                ]))
            },
        },
    )],
    ..CardDef::EMPTY
};

// §3-1-2-2-1: neither player may look at a deck's content or order, so a pick has nothing to
// present from one — it auto-resolves to "nothing eligible" instead of listing the deck.
#[test]
fn a_pick_can_never_present_the_deck() {
    let (reg, mut g) = setup(vec![&DECK_PEEKER, &TAMER, &VANILLA]);
    g.players[0].hand = vec!["T-PEEK".into()];
    g.players[0].deck = vec!["T-VAN".into(), "T-TMR".into()];
    let mut e = Engine::new(g, &reg);
    assert_eq!(
        e.act(Action::PlayFromHand { player: 0, idx: 0 }),
        StepResult::Idle,
        "the deck was listed to a pick"
    );
    let c = e.committed();
    assert_eq!(
        c.players[0].deck,
        vec!["T-VAN".to_string(), "T-TMR".to_string()],
        "the deck is untouched — and unshuffled, so nothing was searched"
    );
    assert!(
        !c.players[0]
            .hand
            .iter()
            .any(|card| card.number() == &"T-TMR".to_string())
    );
}

#[test]
fn tutor_pauses_and_presents_only_matching() {
    // With two Tamers in the trash, the search presents ONLY the Tamers as options.
    let (reg, mut g) = setup(vec![&TUTOR, &TAMER, &VANILLA]);
    g.players[0].hand = vec!["T-TUT".into()];
    g.players[0].trash = vec!["T-TMR".into(), "T-VAN".into(), "T-TMR".into()];
    let mut e = Engine::new(g, &reg);
    assert_eq!(
        e.act(Action::PlayFromHand { player: 0, idx: 0 }),
        StepResult::AwaitDecision
    );
    match e.decision().unwrap().kind.selection_kind() {
        DecisionKind::ChooseCards {
            options, min, max, ..
        } => {
            assert_eq!(options, &vec!["T-TMR".to_string(), "T-TMR".to_string()]); // only Tamers
            assert_eq!((*min, *max), (1, 1));
        }
        o => panic!("expected ChooseCards, got {o:?}"),
    }
    assert_eq!(e.answer_choice(Answer::Indices(vec![0])), StepResult::Idle);
    assert!(
        e.committed().players[0]
            .hand
            .iter()
            .any(|card| card.number() == &"T-TMR".to_string())
    );
}

// ── [Security] effect (§13-1-8-2) proof card ──

// A Tamer with: [Security] Delete the attacking Digimon.
static SEC_EFFECT: CardDef = CardDef {
    number: "T-SEF",
    name: "Secefmon",
    card_type: CardType::Tamer,
    colors: &[Color::Purple],
    play_cost: CardNumber::new(3),
    effects: &[Effect::new(
        When::Security,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                // the event carries the attacking Digimon (§13-1-8-2 run).
                if let crate::LiveEvent::Attacking { iid, .. } = ctx.event.clone() {
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                        iid,
                    }]))
                } else {
                    Ok(crate::OutcomeData::Nothing)
                }
            },
        },
    )],
    ..CardDef::EMPTY
};

#[test]
fn security_effect_deletes_the_attacker() {
    // §13-1-8-2 / §15-16: checking a card with a [Security] effect activates it
    // immediately — here it deletes the attacking Digimon, ending the attack.
    let (reg, mut g) = setup(vec![&VANILLA, &SEC_EFFECT]);
    g.players[0].battle.push(on_field(1, "T-VAN")); // attacker
    g.players[1].security = vec!["T-SEF".into()]; // [Security] delete the attacker
    let mut e = Engine::new(g, &reg);
    assert_eq!(
        e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player
        }),
        StepResult::Idle
    );
    assert!(e.committed().players[0].battle.is_empty()); // attacker deleted by [Security]
    assert!(e.committed().players[1].security.is_empty()); // card checked
    assert_eq!(e.committed().players[1].trash, vec!["T-SEF".to_string()]); // → trash
    assert_eq!(e.committed().winner(), None);
}

#[test]
fn security_effect_emits_effect_activated_for_the_spotlight() {
    // A revealed [Security] effect must surface like any triggered effect: the committed step
    // that fires it carries EffectActivated{source = the security card, timing = Security} so
    // the UI can spotlight it even though it auto-resolves with no decision. Previously the
    // player saw nothing but the SecurityChecked line. (Revert the emit → no EffectActivated.)
    // `owner` must be the DEFENDER (player 1, whose security this is) — NOT the attacking turn
    // player (0); this is what lets the UI tint an off-board security effect by the right side.
    let (reg, mut g) = setup(vec![&VANILLA, &SEC_EFFECT]);
    g.players[0].battle.push(on_field(1, "T-VAN"));
    g.players[1].security = vec!["T-SEF".into()];
    let mut e = Engine::new(g, &reg);
    assert_eq!(
        e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player
        }),
        StepResult::Idle
    );
    let evs = e.events();
    assert!(
        evs.iter().any(|x| matches!(
            x,
            ClientEvent::EffectActivated { source, owner, timing, .. }
                if source.card.as_deref() == Some("T-SEF") && *owner == 1 && *timing == Some(EffectTiming::Security)
        )),
        "the security effect must emit EffectActivated(T-SEF, owner=1 defender, Security); got {evs:?}"
    );
}

// A Tamer with: [Security] Choose 1 of your opponent's Digimon. Raises a real decision when
// the opponent has >= 2 Digimon — used to prove the prompt names the security card as source.
static SEC_PICK: CardDef = CardDef {
    number: "T-SPK",
    name: "Secpickmon",
    card_type: CardType::Tamer,
    colors: &[Color::Purple],
    play_cost: CardNumber::new(3),
    effects: &[Effect::new(
        When::Security,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                ctx.pick_digimon(crate::FilterData::opponent_digimon(), false)?;
                Ok(crate::OutcomeData::Nothing)
            },
        },
    )],
    ..CardDef::EMPTY
};

#[test]
fn security_decision_carries_its_card_as_source() {
    // Regression (effect-trigger UX, see the "選擇目標" screenshot): a paused decision raised
    // by a [Security] effect must name the security card as `prompt.source` (+ timing =
    // Security) so the decision modal shows WHICH card's effect is asking — like any on-field
    // effect. Before the fix the security run passed self_iid=None and no source, so the modal
    // showed a bare target picker with no card/effect. (Revert the source_card thread → None.)
    let (reg, mut g) = setup(vec![&VANILLA, &SEC_PICK]);
    // Attacker side (p0) has TWO Digimon so the pick can't auto-resolve → a real decision.
    g.players[0].battle.push(on_field(1, "T-VAN"));
    g.players[0].battle.push(on_field(2, "T-VAN"));
    g.players[1].security = vec!["T-SPK".into()];
    let mut e = Engine::new(g, &reg);
    assert_eq!(
        e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player
        }),
        StepResult::AwaitDecision
    );
    let d = e.decision().expect("a [Security]-raised target choice");
    assert!(matches!(d.kind, DecisionKind::ChooseDigimon { .. }));
    assert_eq!(d.prompt.source.as_deref(), Some("T-SPK")); // names the security card
    assert_eq!(d.prompt.timing, Some(EffectTiming::Security));
}

// ── [Your Turn] persistent scope proof card ──

// [Your Turn] This Digimon gets +2000 DP. (DP 3000 printed)
static YOUR_BUFF: CardDef = CardDef {
    number: "T-YTB",
    name: "Yourbuffmon",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(4),
    dp: CardNumber::new(3000),
    play_cost: CardNumber::new(4),
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::DpAndKeyword(|_| vec![Modifier::Dp(2000)]),
    }],
    ..CardDef::EMPTY
};

#[test]
fn your_turn_buff_active_on_your_turn() {
    // [Your Turn] +2000 → on p0's turn the 3000 Digimon fights at 5000 and beats 4000.
    let (reg, mut g) = setup(vec![&YOUR_BUFF, &DELETER]);
    g.turn = 0; // p0's turn → buff active
    g.players[0].battle.push(on_field(1, "T-YTB")); // 3000 + 2000 = 5000
    g.players[1].battle.push(suspended_on_field(2, "T-DEL1")); // 4000
    let mut e = Engine::new(g, &reg);
    assert_eq!(
        e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(2)
        }),
        StepResult::Idle
    );
    assert_eq!(e.committed().players[1].battle.len(), 0); // 4000 deleted (lost to 5000)
    assert_eq!(e.committed().players[0].battle.len(), 1); // buffed attacker survives
}

#[test]
fn your_turn_buff_inactive_on_opponents_turn() {
    // On the OPPONENT's turn the [Your Turn] +2000 is inactive → the 3000 Digimon is
    // deleted by a 5000 attacker (were the buff active, both would die at 5000).
    let (reg, mut g) = setup(vec![&YOUR_BUFF, &BLOCKER]);
    g.turn = 1; // p1's turn → p0's [Your Turn] buff is INACTIVE
    g.players[1].battle.push(on_field(1, "T-BLK")); // attacker, 5000
    g.players[0].battle.push(suspended_on_field(2, "T-YTB")); // 3000 (buff off)
    let mut e = Engine::new(g, &reg);
    assert_eq!(
        e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(2)
        }),
        StepResult::Idle
    );
    assert_eq!(e.committed().players[0].battle.len(), 0); // YOUR_BUFF deleted (3000 < 5000)
    assert_eq!(e.committed().players[1].battle.len(), 1); // attacker survives (buff was off)
}

// ── <De-Digivolve> (§16-12) proof card ──

// [On Play] De-Digivolve 2 of your opponent's Digimon.
static DEDIGI: CardDef = CardDef {
    number: "T-DDG",
    name: "Dedigimon",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    effects: &[Effect::new(
        When::OnPlay,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                let t = ctx.pick_digimon(crate::FilterData::opponent_digimon(), false)?;
                Ok(crate::OutcomeData::Sequence(
                    t.into_iter()
                        .map(|iid| crate::OpData::DeDigivolve {
                            iid: ctx.game.test_reference(iid),
                            max: 2,
                        })
                        .collect(),
                ))
            },
        },
    )],
    ..CardDef::EMPTY
};

#[test]
fn dedigivolve_trashes_top_and_stops_at_lv3() {
    // §16-12: De-Digivolve 2 on a [Lv3, Lv4] stack trashes the Lv4 top, then stops at
    // the Lv3 (can't reduce below level 3).
    let (reg, mut g) = setup(vec![&DEDIGI, &BASE, &EVO]);
    g.players[0].hand = vec!["T-DDG".into()];
    g.players[1]
        .battle
        .push(Instance::new(10, vec!["T-BAS".into(), "T-EVO".into()]));
    let mut e = Engine::new(g, &reg);
    assert_eq!(
        e.act(Action::PlayFromHand { player: 0, idx: 0 }),
        StepResult::AwaitDecision
    );
    // Sole opponent Digimon (iid 10) is the forced De-Digivolve target.
    assert_eq!(e.answer_choice(Answer::Iids(vec![10])), StepResult::Idle);
    assert_eq!(
        e.committed().players[1].battle[0].stack(),
        vec!["T-BAS".to_string()]
    );
    assert_eq!(e.committed().players[1].trash, vec!["T-EVO".to_string()]); // Lv4 trashed
}

#[test]
fn dedigivolve_cannot_reduce_a_lv3() {
    // §16-12: a lone Lv3 Digimon has no digivolution cards → De-Digivolve does nothing.
    let (reg, mut g) = setup(vec![&DEDIGI, &VANILLA]);
    g.players[0].hand = vec!["T-DDG".into()];
    g.players[1].battle.push(on_field(10, "T-VAN")); // lone Lv3
    let mut e = Engine::new(g, &reg);
    assert_eq!(
        e.act(Action::PlayFromHand { player: 0, idx: 0 }),
        StepResult::AwaitDecision
    );
    // Sole opponent Digimon (iid 10) is the forced target; it has no digivolution cards so
    // De-Digivolve no-ops.
    assert_eq!(e.answer_choice(Answer::Iids(vec![10])), StepResult::Idle);
    assert_eq!(
        e.committed().players[1].battle[0].stack(),
        vec!["T-VAN".to_string()]
    );
    assert!(e.committed().players[1].trash.is_empty());
}

// ── protection (immunity) proof cards (§15-1-3) ──

// [All Turns] This Digimon can't be deleted.
static IMMORTAL: CardDef = CardDef {
    number: "T-IMM",
    name: "Immortmon",
    card_type: CardType::Digimon,
    colors: &[Color::White],
    level: CardNumber::new(4),
    dp: CardNumber::new(3000),
    play_cost: CardNumber::new(4),
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::DpAndKeyword(|_| vec![Modifier::Immune(Immunity::Deletion)]),
    }],
    ..CardDef::EMPTY
};

// [All Turns] This Digimon can't be attacked.
static UNTOUCHABLE: CardDef = CardDef {
    number: "T-UNT",
    name: "Untouchmon",
    card_type: CardType::Digimon,
    colors: &[Color::White],
    level: CardNumber::new(4),
    dp: CardNumber::new(3000),
    play_cost: CardNumber::new(4),
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::DpAndKeyword(|_| vec![Modifier::Immune(Immunity::BeingAttacked)]),
    }],
    ..CardDef::EMPTY
};

#[test]
fn immune_to_deletion_survives_a_delete_effect() {
    // §15-1-3: a "can't be deleted" effect prevents a delete effect from removing it.
    let (reg, mut g) = setup(vec![&DELETER, &IMMORTAL]);
    g.players[0].hand = vec!["T-DEL1".into()];
    g.players[1].battle.push(on_field(10, "T-IMM")); // only target → forced delete
    let mut e = Engine::new(g, &reg);
    assert_eq!(
        e.act(Action::PlayFromHand { player: 0, idx: 0 }),
        StepResult::AwaitDecision
    );
    // Sole opponent Digimon (iid 10) is the forced delete target; immunity then prevents it.
    assert_eq!(e.answer_choice(Answer::Iids(vec![10])), StepResult::Idle);
    assert_eq!(e.committed().players[1].battle.len(), 1); // NOT deleted
}

#[test]
fn cannot_be_attacked_makes_attack_illegal() {
    // §11-2-7: a "can't be attacked" Digimon is not a legal target → the declaration
    // is a no-op (no battle, the attacker never even suspends).
    let (reg, mut g) = setup(vec![&VANILLA, &UNTOUCHABLE]);
    g.players[0].battle.push(on_field(1, "T-VAN")); // attacker
    g.players[1].battle.push(suspended_on_field(2, "T-UNT")); // can't be attacked
    let mut e = Engine::new(g, &reg);
    assert_eq!(
        e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(2)
        }),
        StepResult::Idle
    );
    assert_eq!(e.committed().players[1].battle.len(), 1); // untouched
    assert!(!e.committed().players[0].battle[0].suspended); // attacker never declared
}

// ── Op::GrantEffect (installed effect §15-13) proof card ──

// effects[0]: [On Play] grant effects[1] to 1 of your Digimon until end of turn.
// effects[1]: [When Attacking] Draw 1. (the granted body)
static GRANTER: CardDef = CardDef {
    number: "T-GRT",
    name: "Grantermon",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    level: CardNumber::new(4),
    dp: CardNumber::new(3000),
    play_cost: CardNumber::new(4),
    effects: &[
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    let t = ctx.pick_digimon_prompt(
                        crate::FilterData::your_digimon(),
                        false,
                        &PromptRef::position(0),
                    )?;
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::GrantEffect {
                            targets: t.into_iter().collect(),
                            source: "T-GRT".to_string(),
                            effect_idx: 1, // the [When Attacking] Draw 1 body below
                            expires: crate::DurationData::ThisTurn,
                        },
                    ]))
                },
            },
        ),
        Effect::new(
            When::WhenAttacking,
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
        ),
    ],
    ..CardDef::EMPTY
};

#[test]
fn grant_effect_installs_and_fires() {
    // §15-13: GRANTER installs its [When Attacking] Draw onto a chosen Digimon; that
    // Digimon then draws when it attacks.
    let (reg, mut g) = setup(vec![&GRANTER, &VANILLA, &SECOPT]);
    g.players[0].battle.push(on_field(2, "T-VAN")); // the recipient
    g.players[0].hand = vec!["T-GRT".into()];
    g.players[0].deck = vec!["T-VAN".into()];
    g.players[1].security = vec!["T-OPT".into()];
    g.memory = 10; // economy: keep memory on p0's side so the play doesn't end the turn before the attack
    let mut e = Engine::new(g, &reg);
    // play GRANTER → [On Play] chooses which of your Digimon (GRANTER iid 1 / VANILLA 2).
    assert_eq!(
        e.act(Action::PlayFromHand { player: 0, idx: 0 }),
        StepResult::AwaitDecision
    );
    assert_eq!(e.answer_choice(Answer::Iids(vec![2])), StepResult::Idle); // grant to VANILLA
    assert_eq!(
        e.committed().players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .unwrap()
            .installed()
            .len(),
        1
    );
    // now VANILLA attacks → the installed [When Attacking] draws 1.
    assert_eq!(
        e.act(Action::Attack {
            attacker: 2,
            target: crate::AttackTargetData::Player
        }),
        StepResult::Idle
    );
    assert_eq!(e.committed().players[0].hand, vec!["T-VAN".to_string()]); // granted effect drew
}

#[test]
fn grant_effect_expires_at_end_of_turn() {
    // §15-13: an installed effect with ThisTurn duration is cleared at the turn
    // transition (it must NOT leak into later turns).
    let (reg, mut g) = setup(vec![&GRANTER, &VANILLA]);
    g.turn = 0;
    g.phase = Phase::Main;
    g.turn_count = 1;
    g.memory = -1; // §6-1-4 (B4): turn-end condition met → the turn actually ends now
    let mut inst = on_field(2, "T-VAN");
    inst.installed_mut().push(Installed {
        display_origin: None,
        id: 0,
        granter: None,
        granted_source: None,
        source: "T-GRT".to_string(),
        effect_idx: 1,
        expires: crate::DurationData::ThisTurn,
    });
    g.players[0].battle.push(inst);
    let mut e = Engine::new(g, &reg);
    assert!(!e.committed().players[0].battle[0].installed().is_empty()); // present before
    assert_eq!(e.act(Action::AdvancePhase), StepResult::Idle); // end p0's turn
    assert!(e.committed().players[0].battle[0].installed().is_empty()); // expired
}

// ── review-triage regression cards ──

// <Security A. -1> — nets a base attacker's security-check count to 0.
static NEG_SEC: CardDef = CardDef {
    number: "T-NSEC",
    name: "Negsecmon",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    properties: &[Property::SecurityAttack(-1)],
    ..CardDef::EMPTY
};

#[test]
fn tamer_is_not_a_legal_attack_target() {
    // §11-2-7-1 (review fix): a suspended Tamer is NOT a Digimon → not attackable;
    // the declaration is a no-op (no 0-DP battle dragging the Tamer in).
    let (reg, mut g) = setup(vec![&VANILLA, &TAMER]);
    g.players[0].battle.push(on_field(1, "T-VAN"));
    g.players[1].battle.push(suspended_on_field(2, "T-TMR")); // suspended Tamer
    let mut e = Engine::new(g, &reg);
    assert_eq!(
        e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(2)
        }),
        StepResult::Idle
    );
    assert_eq!(e.committed().players[1].battle.len(), 1); // Tamer untouched
    assert!(!e.committed().players[0].battle[0].suspended); // attacker never declared
}

#[test]
fn no_win_when_security_check_count_is_zero() {
    // §11-5-1-2 / §1-2-3-1 (review fix): an attacker that can perform NO security
    // checks (<Security A. -1> → count 0) does NOT win against an empty security stack.
    let (reg, mut g) = setup(vec![&NEG_SEC]);
    g.players[0].battle.push(on_field(1, "T-NSEC"));
    // p1 security empty
    let mut e = Engine::new(g, &reg);
    assert_eq!(
        e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player
        }),
        StepResult::Idle
    );
    assert_eq!(e.committed().winner(), None); // no win (0 checks)
    assert!(e.committed().players[0].battle[0].suspended); // attacker still declared
}

#[test]
fn bad_player_action_is_a_noop() {
    // B1 no-panic (review fix): an out-of-range player id must not index-panic.
    let (reg, g) = setup(vec![&VANILLA]);
    let mut e = Engine::new(g, &reg);
    assert_eq!(
        e.act(Action::PlayFromHand { player: 5, idx: 0 }),
        StepResult::Idle // rejected as a no-op, no panic
    );
}
