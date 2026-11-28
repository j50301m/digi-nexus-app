//! Decision prompts + the `ClientEvent` log. Drives throwaway `CardDef`s
//! through the public `Engine` to assert that a paused decision carries the right prompt
//! context, that the event log is delivered on commit and empty while paused, and that
//! none of this display metadata changes resolution (the deletion still happens and the
//! offered option set is unchanged).

use crate::*;

const fn dgm(number: &'static str, level: u8) -> CardDef {
    CardDef {
        number,
        name: number,
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(level),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(level as i32),
        ..CardDef::EMPTY
    }
}

// A Lv4 with a `[Main]` effect that deletes 1 opponent Digimon (the player picks it,
// tagged with the Delete intent).
static DELETER: CardDef = CardDef {
    number: "DEL",
    name: "Deleter",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(4),
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| match ctx.pick_digimon(crate::FilterData::opponent_digimon(), false)? {
                Some(iid) => Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                    iid: ctx.game.test_reference(iid),
                }])),
                None => Ok(crate::OutcomeData::Nothing),
            },
        },
    )],
    ..CardDef::EMPTY
};

// A Lv4 with a `[Main]` effect that just gains 2 memory (no choice → commits at once).
static GAINER: CardDef = CardDef {
    number: "GAIN",
    name: "Gainer",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |_ctx| {
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::GainMemory {
                        player: 0,
                        delta: 2,
                    },
                ]))
            },
        },
    )],
    ..CardDef::EMPTY
};

static DUMMY: CardDef = dgm("DUM", 3);

// A Lv4 that digivolves from any Red Lv3 (e.g. DUM) for free — a single line, so no mode
// decision: the digivolve commits at once.
static EVO: CardDef = CardDef {
    number: "EVO",
    name: "EVO",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(4),
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
        level: Some(3),
        cost: 0,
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

// A Lv4 whose `[Main]` plays the card UNDER host iid 1 as a Digimon (M-C, ST2-15/ST9-06).
static PLAY_UNDER: CardDef = CardDef {
    number: "PUC",
    name: "PUC",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |_ctx| {
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::PlayUnderCardAsDigimon {
                        card: crate::SelectedUnderCardData::test_selected(
                            _ctx.game.test_reference(1),
                            0,
                        ),
                        payment: Payment::WithoutPaying,
                        trigger_on_play: true,
                        then_grant: None,
                    },
                ]))
            },
        },
    )],
    ..CardDef::EMPTY
};

// A Lv4 whose `[Main]` places field Digimon iid 2 under host iid 1 as a digivolution source.
static PLACE_UNDER: CardDef = CardDef {
    number: "PLC",
    name: "PLC",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |_ctx| {
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::PlaceUnderAsDigivolution {
                        source: _ctx.game.test_reference(2),
                        host: _ctx.game.test_reference(1),
                    },
                ]))
            },
        },
    )],
    ..CardDef::EMPTY
};

// A <Blocker> (DP 5000) — the defender redirects an attack onto it.
static BLOCKER: CardDef = CardDef {
    number: "BLK",
    name: "BLK",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    level: CardNumber::new(5),
    dp: CardNumber::new(5000),
    properties: &[Property::Blocker],
    ..CardDef::EMPTY
};

// A Lv4 whose `[Main]` modifies + suspends field Digimon iid 2 (to prove those events name it).
static EFFECTOR: CardDef = CardDef {
    number: "EFX",
    name: "EFX",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |_ctx| {
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::ModifyDp {
                        iid: _ctx.game.test_reference(2),
                        delta: 1000,
                        duration: crate::DurationData::ThisTurn,
                    },
                    crate::OpData::Suspend {
                        iid: _ctx.game.test_reference(2),
                    },
                ]))
            },
        },
    )],
    ..CardDef::EMPTY
};

fn on_field(iid: Iid, card: &str) -> Instance {
    Instance::new(iid, vec![card.to_string()])
}

fn main_game() -> Game {
    let mut g = Game::new();
    g.turn = 0;
    g.phase = Phase::Main;
    g.turn_count = 1;
    g.memory = 3;
    g
}

#[test]
fn delete_decision_carries_prompt_and_event_log() {
    let reg = Registry::new(vec![&DELETER, &DUMMY]);
    let mut g = main_game();
    g.players[0].battle.push(on_field(1, "DEL"));
    g.players[1].battle.push(on_field(10, "DUM"));
    g.players[1].battle.push(on_field(11, "DUM"));

    let mut e = Engine::new(g, &reg);
    let r = e.act(Action::ActivateMain { iid: 1 });
    assert_eq!(r, StepResult::AwaitDecision);

    // The prompt names the asking card (DEL) and the `[Main]` timing (both auto-derived
    // from Ctx, no per-card label); the intent is the generic field-pick category. The
    // offered options are exactly the two opponent Digimon (the prompt did NOT filter the
    // legal set) — the player reads DEL's effect text for the "delete" verb.
    let d = e.decision().expect("paused on a decision");
    assert_eq!(d.prompt.source.as_deref(), Some("DEL"));
    assert_eq!(d.prompt.timing, Some(EffectTiming::Main));
    assert_eq!(d.prompt.intent, PickIntent::Choose);
    match d.kind.selection_kind() {
        DecisionKind::ChooseDigimon {
            options, min, max, ..
        } => {
            assert_eq!((*min, *max), (1, 1));
            let mut opts = options.clone();
            opts.sort_unstable();
            assert_eq!(opts, vec![10, 11]);
        }
        other => panic!("expected ChooseDigimon, got {other:?}"),
    }
    // While paused, `events` is the run-so-far prefix. Nothing has resolved
    // before this pick, so the prefix is empty here.
    assert!(e.events().is_empty(), "nothing resolved before the pick");

    // Resolve: delete iid 10.
    let r = e.answer_choice(Answer::Iids(vec![10]));
    assert_eq!(r, StepResult::Idle);

    // The deletion actually happened — display metadata never altered resolution.
    let p1 = &e.committed().players[1].battle;
    assert_eq!(p1.len(), 1);
    assert_eq!(p1[0].iid, 11);

    // The committed step's event log: the effect activated (accurately tagged Main, NOT
    // the placeholder OnPlay event a `[Main]` activation carries), then the deletion.
    let evs = e.events();
    assert!(
        evs.iter().any(|x| matches!(
            x,
            ClientEvent::EffectActivated { source, owner, timing, .. }
                if source.card.as_deref() == Some("DEL") && *owner == 0 && *timing == Some(EffectTiming::Main)
        )),
        "expected EffectActivated(DEL, owner=0, Main); got {evs:?}"
    );
    assert!(
        evs.iter().any(|x| matches!(
            x,
            ClientEvent::Deleted { card: CardRef { iid: Some(10), card: Some(c) }, cause: Cause::Effect, by: Some(b), .. } if c == "DUM" && b == "DEL"
        )),
        "expected Deleted(10, DUM, Effect, by DEL); got {evs:?}"
    );
}

#[test]
fn committing_main_effect_logs_events_without_a_decision() {
    let reg = Registry::new(vec![&GAINER]);
    let mut g = main_game();
    g.players[0].battle.push(on_field(1, "GAIN"));

    let mut e = Engine::new(g, &reg);
    let r = e.act(Action::ActivateMain { iid: 1 });
    assert_eq!(r, StepResult::Idle);

    let evs = e.events();
    assert!(
        evs.iter().any(|x| matches!(
            x,
            ClientEvent::EffectActivated { source, owner, timing, .. }
                if source.card.as_deref() == Some("GAIN") && *owner == 0 && *timing == Some(EffectTiming::Main)
        )),
        "expected EffectActivated(GAIN, owner=0, Main); got {evs:?}"
    );
    assert!(
        evs.iter()
            .any(|x| matches!(x, ClientEvent::MemoryChanged { .. })),
        "expected MemoryChanged; got {evs:?}"
    );
}

#[test]
fn playing_a_card_logs_the_memory_cost() {
    // The most common memory swing is paying a play cost (handled by `pay_cost`, not
    // `Op::GainMemory`) — the feed must still show it. p0 plays a 3-cost card from
    // memory 3, so the marker settles at 0.
    let reg = Registry::new(vec![&DUMMY]);
    let mut g = main_game();
    g.players[0].hand = vec!["DUM".into()];

    let mut e = Engine::new(g, &reg);
    let r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
    assert_eq!(r, StepResult::Idle);

    let evs = e.events();
    assert!(
        evs.iter()
            .any(|x| matches!(x, ClientEvent::MemoryChanged { to: 0 })),
        "expected MemoryChanged to 0 after paying a 3 cost; got {evs:?}"
    );
}

#[test]
fn playing_a_card_logs_a_named_played_event() {
    // The log/replay must name the played card without re-deriving it from a later board.
    let reg = Registry::new(vec![&DUMMY]);
    let mut g = main_game();
    g.players[0].hand = vec!["DUM".into()];

    let mut e = Engine::new(g, &reg);
    assert_eq!(
        e.act(Action::PlayFromHand { player: 0, idx: 0 }),
        StepResult::Idle
    );

    let evs = e.events();
    assert!(
        evs.iter().any(|x| matches!(
            x,
            ClientEvent::Played { player: 0, card } if card.card.as_deref() == Some("DUM")
        )),
        "expected Played(DUM) by player 0; got {evs:?}"
    );
}

#[test]
fn digivolving_logs_a_named_digivolved_event() {
    // A single-line digivolve commits at once (`ask_mode` forces one option). The event
    // names the card digivolved INTO (the new top), keyed by the digivolved instance's iid.
    let reg = Registry::new(vec![&DUMMY, &EVO]);
    let mut g = main_game();
    g.players[0].battle.push(on_field(1, "DUM"));
    g.players[0].hand = vec!["EVO".into()];

    let mut e = Engine::new(g, &reg);
    assert_eq!(
        e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        }),
        StepResult::Idle
    );

    let evs = e.events();
    assert!(
        evs.iter().any(|x| matches!(
            x,
            ClientEvent::Digivolved { card: CardRef { iid: Some(1), card: Some(c) }, .. } if c == "EVO"
        )),
        "expected Digivolved(1, EVO); got {evs:?}"
    );
    // Display metadata never altered resolution — EVO really is the new top of iid 1.
    assert_eq!(
        e.committed().players[0].battle[0]
            .stack()
            .last()
            .map(String::as_str),
        Some("EVO")
    );
}

#[test]
fn playing_under_card_as_digimon_logs_a_played_event() {
    // M-C (ST2-15/ST9-06): a [Main] effect plays the card UNDER the host as a fresh Digimon.
    // That play is effect-driven (not a top-level play action) but must still name the card.
    let reg = Registry::new(vec![&PLAY_UNDER, &DUMMY]);
    let mut g = main_game();
    // Host iid 1: DUM underneath, PUC on top (PUC carries the [Main]).
    g.players[0]
        .battle
        .push(Instance::new(1, vec!["DUM".into(), "PUC".into()]));

    let mut e = Engine::new(g, &reg);
    assert_eq!(e.act(Action::ActivateMain { iid: 1 }), StepResult::Idle);

    let evs = e.events();
    assert!(
        evs.iter().any(
            |x| matches!(x, ClientEvent::Played { card, .. } if card.card.as_deref() == Some("DUM"))
        ),
        "expected Played(DUM) from the under-card play; got {evs:?}"
    );
}

#[test]
fn placing_under_as_digivolution_logs_a_digivolution_added_event() {
    // A [Main] effect places field Digimon iid 2 under host iid 1 as a digivolution source.
    // The host does NOT digivolve (its top is unchanged) → a distinct DigivolutionAdded event,
    // naming the added card (known, since the source was face-up).
    let reg = Registry::new(vec![&PLACE_UNDER, &DUMMY]);
    let mut g = main_game();
    g.players[0].battle.push(on_field(1, "PLC")); // host
    g.players[0].battle.push(on_field(2, "DUM")); // source absorbed under the host

    let mut e = Engine::new(g, &reg);
    assert_eq!(e.act(Action::ActivateMain { iid: 1 }), StepResult::Idle);

    let evs = e.events();
    assert!(
        evs.iter().any(|x| matches!(
            x,
            ClientEvent::DigivolutionAdded { host: CardRef { iid: Some(1), .. }, card: CardRef { card: Some(c), .. }, .. } if c == "DUM"
        )),
        "expected DigivolutionAdded(host 1, DUM); got {evs:?}"
    );
    // Resolution: the source (iid 2) is consumed and DUM sits under host iid 1, top unchanged.
    let p0 = &e.committed().players[0].battle;
    assert!(p0.iter().all(|i| i.iid != 2), "source instance consumed");
    let host = p0.iter().find(|i| i.iid == 1).expect("host present");
    assert_eq!(host.stack_bottom().map(String::as_str), Some("DUM"));
    assert_eq!(host.stack_top().map(String::as_str), Some("PLC"));
}

#[test]
fn attack_declared_names_attacker_and_target() {
    let reg = Registry::new(vec![&DUMMY]);
    let mut g = main_game();
    g.players[0].battle.push(on_field(1, "DUM")); // attacker (unsuspended)
    let mut target = on_field(2, "DUM");
    target.suspended = true; // §11-2-7-1: a Digimon target must be suspended
    g.players[1].battle.push(target);

    let mut e = Engine::new(g, &reg);
    assert_eq!(
        e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(2),
        }),
        StepResult::Idle
    );

    let evs = e.events();
    assert!(
        evs.iter().any(|x| matches!(
            x,
            ClientEvent::AttackDeclared {
                attacker: CardRef { card: Some(a), .. },
                target: Some(CardRef { card: Some(b), .. }),
                switched: false,
                ..
            } if a == "DUM" && b == "DUM"
        )),
        "expected AttackDeclared naming both sides; got {evs:?}"
    );
}

#[test]
fn blocked_event_names_attacker_and_blocker() {
    let reg = Registry::new(vec![&DUMMY, &BLOCKER]);
    let mut g = main_game();
    g.players[0].battle.push(on_field(1, "DUM")); // attacker DP 3000
    g.players[1].battle.push(on_field(2, "BLK")); // <Blocker> DP 5000, unsuspended
    g.players[1].security = vec!["DUM".into()];

    let mut e = Engine::new(g, &reg);
    assert_eq!(
        e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        }),
        StepResult::AwaitDecision // the defender is asked whether to block
    );
    assert_eq!(e.answer_choice(Answer::Iids(vec![2])), StepResult::Idle);

    let evs = e.events();
    assert!(
        evs.iter().any(|x| matches!(
            x,
            ClientEvent::Blocked {
                attacker: CardRef { card: Some(a), .. },
                blocker: CardRef { card: Some(b), .. },
                ..
            } if a == "DUM" && b == "BLK"
        )),
        "expected Blocked naming attacker + blocker; got {evs:?}"
    );
}

#[test]
fn effect_dp_and_suspend_events_name_the_card() {
    let reg = Registry::new(vec![&EFFECTOR, &DUMMY]);
    let mut g = main_game();
    g.players[0].battle.push(on_field(1, "EFX")); // effect source
    g.players[0].battle.push(on_field(2, "DUM")); // the Digimon it modifies + suspends

    let mut e = Engine::new(g, &reg);
    assert_eq!(e.act(Action::ActivateMain { iid: 1 }), StepResult::Idle);

    let evs = e.events();
    assert!(
        evs.iter()
            .any(|x| matches!(x, ClientEvent::DpChanged { card: CardRef { card: Some(c), .. }, .. } if c == "DUM")),
        "expected DpChanged naming DUM; got {evs:?}"
    );
    assert!(
        evs.iter().any(|x| matches!(
            x,
            ClientEvent::SuspendChanged { card: CardRef { card: Some(c), .. }, suspended: true } if c == "DUM"
        )),
        "expected SuspendChanged naming DUM; got {evs:?}"
    );
}
