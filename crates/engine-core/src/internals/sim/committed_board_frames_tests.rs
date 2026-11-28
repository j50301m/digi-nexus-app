//! Part 1 — the engine produces intermediate settled boards ([`BoardFrame`])
//! while resolving an action, purely additively: resolution, events, and committed
//! results are bit-identical with recording on or off.
//!
//! What the frames promise (each test pins one clause):
//! - a committed step's frames end at the committed board, with monotone `events_len`;
//! - every frame is a LEGAL board — no card is ever "in flight" (card conservation);
//! - simultaneous rule deletions (§15-8 / §17-1-3-1) share ONE frame, even when one of them
//!   runs a nested op batch INSIDE `delete` (a `When::WouldBeDeletedSelf` reaction —
//!   round 3: ＜Ascension＞ now queues into the §15-4-3 batch instead of running inline, so the
//!   immediate self-reaction is the shape that still exercises the sweep hold);
//! - a §14-2-2 mutual battle destruction shares ONE frame (the observation-only hold), with the
//!   same in-`delete` reaction batch between the two battler deletions;
//! - an action resolving several batches settles several DISTINCT boards;
//! - the §6-6 turn handover gets a frame of its own (it emits no event);
//! - recording frames changes nothing observable (the double-run proof);
//! - a paused run's frames are a stable prefix of the committed run's.

use crate::*;

const fn dgm(number: &'static str) -> CardDef {
    CardDef {
        number,
        name: number,
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    }
}

static A: CardDef = dgm("T364A");
static B: CardDef = dgm("T364B");

/// A `When::WouldBeDeletedSelf` reaction (the ＜Material Save＞ family) runs INSIDE
/// `delete` with a nested op batch (here: draw 1): the batch boundary that would otherwise
/// split a simultaneous deletion pair across two frames. (＜Ascension＞ used to be this
/// fixture, but round 2 moved it into the §15-4-3 pending batch — it no longer
/// runs anything inside `delete`, so it can no longer exercise the holds.)
static WBD: CardDef = CardDef {
    effects: &[Effect::new(
        When::WouldBeDeletedSelf,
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
    ..dgm("T364WBD")
};

/// Two `[On Play]` boxes = two separate effect resolutions = two op batches in ONE action.
static TWO_STEP: CardDef = CardDef {
    effects: &[
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |_| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::GainMemory {
                            player: 0,
                            delta: 1,
                        },
                    ]))
                },
            },
        ),
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |_| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::GainMemory {
                            player: 0,
                            delta: 1,
                        },
                    ]))
                },
            },
        ),
    ],
    ..dgm("T364TWO")
};

fn inst(iid: Iid, cards: &[&str]) -> Instance {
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

fn registry() -> Registry {
    Registry::new(vec![&A, &B, &WBD, &TWO_STEP])
}

/// Drive to a stable state, taking the default answer at every pause (yes to every gate,
/// default order at the §15-4-3 pending picker).
fn drive(e: &mut Engine, mut r: StepResult) -> StepResult {
    while r == StepResult::AwaitDecision {
        let kind = e
            .decision()
            .expect("decision")
            .kind
            .selection_kind()
            .clone();
        r = match kind {
            DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
            DecisionKind::ChoosePendingEffect { options } => {
                e.answer_choice(Answer::Number(options.len() as i32))
            }
            _ => e.answer_choice(Answer::Iids(vec![])),
        };
    }
    r
}

fn indices_of(events: &[ClientEvent], pred: fn(&ClientEvent) -> bool) -> Vec<usize> {
    events
        .iter()
        .enumerate()
        .filter_map(|(i, ev)| pred(ev).then_some(i))
        .collect()
}

/// Assert no frame boundary falls strictly inside `first..=last` — those events settle on
/// ONE board, which is what "at the same time" has to look like to a player.
#[track_caller]
fn assert_one_frame(frames: &[BoardFrame], first: usize, last: usize, what: &str) {
    assert!(
        !frames
            .iter()
            .any(|f| first < f.events_len && f.events_len <= last),
        "{what}: a frame boundary splits events {first}..={last}: {frames:?}"
    );
}

/// A mid-game Main-phase board: P0 holds one playable card, both decks stocked.
fn board() -> Game {
    let mut g = Game::new();
    g.turn = 0;
    g.phase = Phase::Main;
    g.turn_count = 2;
    g.memory = 5;
    g.next_iid = 50;
    g.players[0].hand = vec!["T364A".into()];
    g.players[0].deck = vec!["T364B".into(), "T364B".into(), "T364B".into()];
    g.players[1].deck = vec!["T364B".into(), "T364B".into(), "T364B".into()];
    g
}

/// Total cards a player owns across every zone of `g` — the conservation invariant every
/// settled board must satisfy (a frame captured mid-mutation would break it).
fn cards_owned(g: &Game, p: Pid) -> usize {
    let pl = &g.players[p];
    let inst_cards = |i: &Instance| {
        i.stack().len()
            + i.links.len()
            + i.stored_facedown().len()
            + i.facedown_digivolution().len()
    };
    pl.hand.len()
        + pl.deck.len()
        + pl.egg_deck.len()
        + pl.trash.len()
        + pl.security.len()
        + pl.hidden.len()
        + pl.battle.iter().map(inst_cards).sum::<usize>()
        + pl.breeding.iter().map(inst_cards).sum::<usize>()
}

fn game_json(g: &Game) -> String {
    serde_json::to_string(g).expect("Game serializes")
}

#[test]
fn committed_step_frames_end_at_the_committed_board() {
    let reg = registry();
    let mut e = Engine::new(board(), &reg);
    assert_eq!(
        e.act(Action::PlayFromHand { player: 0, idx: 0 }),
        StepResult::Idle
    );
    let steps = e.completed_steps();
    assert_eq!(steps.len(), 1, "one commit, no chained turn opening");
    let step = &steps[0];
    assert!(
        !step.events.is_empty(),
        "the play produced events: {:?}",
        step.events
    );
    let frames = &step.frames;
    assert!(!frames.is_empty(), "recording is on by default");
    // Monotone strictly increasing indices, each within the event list.
    for w in frames.windows(2) {
        assert!(
            w[0].events_len < w[1].events_len || w[1].kind == FrameKind::TurnHandover,
            "frame indices are monotone: {frames:?}"
        );
    }
    let last = frames.last().expect("non-empty");
    assert_eq!(
        last.events_len,
        step.events.len(),
        "every event of a committed run has a settled board"
    );
    assert_eq!(
        game_json(&last.board),
        game_json(e.committed()),
        "the final frame IS the committed board"
    );
    assert!(
        e.frames().is_empty(),
        "run-so-far frames empty once committed (they live on the CompletedAction)"
    );
}

#[test]
fn every_frame_is_a_legal_board() {
    let reg = registry();
    let start = board();
    let owned = [cards_owned(&start, 0), cards_owned(&start, 1)];
    let mut e = Engine::new(start, &reg);
    e.act(Action::PlayFromHand { player: 0, idx: 0 });
    let step = &e.completed_steps()[0];
    assert!(!step.frames.is_empty());
    for (i, f) in step.frames.iter().enumerate() {
        for (p, &want) in owned.iter().enumerate() {
            assert_eq!(
                cards_owned(&f.board, p),
                want,
                "frame {i} conserves player {p}'s cards (no in-flight card is ever shown)"
            );
        }
    }
}

#[test]
fn simultaneous_rule_deletions_share_one_frame() {
    let reg = registry();
    let mut g = board();
    // Two P0 Digimon at effective 0 DP: the first §17-1-3-1 sweep of the action deletes
    // both in ONE §15-8 simultaneity batch.
    for iid in [60, 61] {
        let mut i = inst(iid, &["T364A"]);
        i.buffs.push(Buff::rule(
            BuffKind::Dp(-4000),
            crate::DurationData::Permanent,
        ));
        g.players[0].battle.push(i);
    }
    let mut e = Engine::new(g, &reg);
    e.act(Action::Pass);
    let step = &e.completed_steps()[0];
    let deleted: Vec<usize> = step
        .events
        .iter()
        .enumerate()
        .filter_map(|(i, ev)| matches!(ev, ClientEvent::Deleted { .. }).then_some(i))
        .collect();
    assert_eq!(deleted.len(), 2, "both died: {:?}", step.events);
    let (i, j) = (deleted[0], deleted[1]);
    assert!(
        !step
            .frames
            .iter()
            .any(|f| i < f.events_len && f.events_len <= j),
        "no frame boundary splits the simultaneous deletions (events {i}..{j}): {:?}",
        step.frames
    );
    // And the batch's frame really exists (a SETTLED one, not just the handover riding
    // behind) and shows both gone.
    let batch_frame = step
        .frames
        .iter()
        .find(|f| f.events_len > j)
        .expect("a frame settles the sweep");
    assert_eq!(
        batch_frame.kind,
        FrameKind::Settled,
        "the sweep gets a settled frame of its own"
    );
    assert!(
        batch_frame.board.players[0].battle.is_empty(),
        "the sweep's frame shows the post-deletion board"
    );
}

#[test]
fn turn_handover_gets_its_own_frame() {
    let reg = registry();
    let mut e = Engine::new(board(), &reg);
    e.act(Action::Pass);
    // Pass ends the turn inside its own commit; the chained OpenTurn is a separate step.
    let step = &e.completed_steps()[0];
    let handover = step
        .frames
        .iter()
        .find(|f| f.kind == FrameKind::TurnHandover)
        .expect("the handover is a frame of its own");
    assert_eq!(handover.board.turn, 1, "captured AFTER the flip");
    assert_eq!(handover.board.phase, Phase::Unsuspend);
}

/// The zero-behaviour-change proof: two engines on identical boards, one recording frames
/// and one not, resolve identically — same step results, same events, same committed
/// state, bit for bit. Frames are the ONLY difference.
#[test]
fn frame_recording_never_changes_resolution() {
    let reg = registry();
    let mut g = board();
    for iid in [60, 61] {
        let mut i = inst(iid, &["T364A"]);
        i.buffs.push(Buff::rule(
            BuffKind::Dp(-4000),
            crate::DurationData::Permanent,
        ));
        g.players[0].battle.push(i);
    }
    let mut on = Engine::new(g.clone(), &reg);
    let mut off = Engine::new(g, &reg);
    off.set_record_frames(false);
    for action in [Action::PlayFromHand { player: 0, idx: 0 }, Action::Pass] {
        let (ra, rb) = (on.act(action.clone()), off.act(action));
        assert_eq!(ra, rb, "step results agree");
        assert_eq!(on.events(), off.events(), "event lists are identical");
        assert_eq!(
            game_json(on.committed()),
            game_json(off.committed()),
            "committed boards are bit-identical"
        );
    }
    assert!(
        on.completed_steps().iter().any(|c| !c.frames.is_empty()),
        "the recording engine captured frames"
    );
    assert!(
        off.completed_steps().iter().all(|c| c.frames.is_empty()),
        "the non-recording engine captured none"
    );
}

/// §14-2-2: both deletion preparations finish before either battler leaves.
/// The frame must still show the pair together rather than an intermediate one-sided loss.
#[test]
fn a_mutual_battle_destruction_settles_as_one_frame() {
    let reg = registry();
    let mut g = board();
    g.players[0].battle.push(inst(60, &["T364A"])); // 4000 attacker
    let mut defender = inst(70, &["T364WBD"]); // 4000, in-delete draw reaction
    defender.suspended = true; // §11-2-7: only a suspended Digimon is an attackable target
    g.players[1].battle.push(defender);
    let mut e = Engine::new(g, &reg);
    let r = e.act(Action::Attack {
        attacker: 60,
        target: crate::AttackTargetData::Digimon(70),
    });
    assert_eq!(drive(&mut e, r), StepResult::Idle);
    let step = &e.completed_steps()[0];
    let deleted = indices_of(&step.events, |ev| matches!(ev, ClientEvent::Deleted { .. }));
    assert_eq!(
        deleted.len(),
        2,
        "equal DP ⇒ both battlers died: {:?}",
        step.events
    );
    let drew = indices_of(&step.events, |ev| matches!(ev, ClientEvent::Drew { .. }))
        .last()
        .copied()
        .expect("the defender's WouldBeDeletedSelf reaction drew inside its delete");
    assert!(
        drew < deleted[0],
        "the leave reaction finishes before either simultaneous deletion: {:?}",
        step.events
    );
    assert_one_frame(
        &step.frames,
        deleted[0],
        deleted[1],
        "§14-2-2 mutual destruction (with the in-delete reaction batch inside it)",
    );
    let after = step
        .frames
        .iter()
        .find(|f| f.events_len > deleted[1])
        .expect("a frame settles the destruction");
    assert!(
        after.board.players[0].battle.is_empty() && after.board.players[1].battle.is_empty(),
        "that frame shows BOTH gone, never one before the other"
    );
}

/// The op-batch mark earns its keep: an action resolving two effect batches shows the player
/// two different boards, not one jump at the end. Asserts distinct BOARDS, not just a count —
/// frames that merely repeat the previous board would satisfy a count-only check.
#[test]
fn a_multi_batch_action_settles_several_distinct_frames() {
    let reg = registry();
    let mut g = board();
    g.players[0].hand = vec!["T364TWO".into()]; // two `[On Play]` boxes = two batches
    let mut e = Engine::new(g, &reg);
    let r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
    assert_eq!(drive(&mut e, r), StepResult::Idle);
    let step = &e.completed_steps()[0];
    let settled: Vec<&BoardFrame> = step
        .frames
        .iter()
        .filter(|f| f.kind == FrameKind::Settled)
        .collect();
    assert!(
        settled.len() >= 2,
        "each resolved batch settles its own board: {:?}",
        step.frames
    );
    let lens: Vec<usize> = settled.iter().map(|f| f.events_len).collect();
    assert!(
        lens.windows(2).all(|w| w[0] < w[1]),
        "each frame settles events the previous had not: {lens:?}"
    );
    let boards: Vec<String> = settled.iter().map(|f| game_json(&f.board)).collect();
    assert!(
        boards.windows(2).all(|w| w[0] != w[1]),
        "each frame shows a board the previous one did not"
    );
}

// Immediate reactions resolve before any member of the simultaneous rule sweep leaves.
#[test]
fn an_in_delete_reaction_stays_in_the_sweeps_frame() {
    let reg = registry();
    let mut g = board();
    for (iid, card) in [(60, "T364A"), (61, "T364WBD")] {
        let mut i = inst(iid, &[card]);
        i.buffs.push(Buff::rule(
            BuffKind::Dp(-4000),
            crate::DurationData::Permanent,
        ));
        g.players[0].battle.push(i);
    }
    let mut e = Engine::new(g, &reg);
    let r = e.act(Action::Pass);
    assert_eq!(drive(&mut e, r), StepResult::Idle);
    let step = &e.completed_steps()[0];
    let deleted = indices_of(&step.events, |ev| matches!(ev, ClientEvent::Deleted { .. }));
    assert_eq!(
        deleted.len(),
        2,
        "the sweep deleted both: {:?}",
        step.events
    );
    let drew = indices_of(&step.events, |ev| matches!(ev, ClientEvent::Drew { .. }))
        .last()
        .copied()
        .expect("the second victim's WouldBeDeletedSelf reaction drew inside its delete");
    assert!(
        drew < deleted[0] && deleted[0] < deleted[1],
        "the reaction draws before both swept deletions: {:?}",
        step.events
    );
    assert_one_frame(
        &step.frames,
        deleted[0],
        deleted[1],
        "§17-1-3-1 sweep with a nested in-delete reaction batch",
    );
}

/// `events_slice` hands a consumer exactly the events a frame settles beyond the previous
/// one — and, per the no-panic policy, clamps instead of slicing out of range (a delivery
/// layer pairing frames with a TRUNCATED event list must not blow up).
#[test]
fn events_slice_yields_the_frames_own_events_and_never_panics() {
    let reg = registry();
    let mut e = Engine::new(board(), &reg);
    e.act(Action::PlayFromHand { player: 0, idx: 0 });
    let step = &e.completed_steps()[0];
    let events = &step.events;
    let mut prev = 0;
    let mut seen = 0;
    for f in &step.frames {
        let slice = f.events_slice(prev, events);
        assert_eq!(
            slice,
            &events[prev..f.events_len],
            "a frame's slice is exactly the events it settles"
        );
        seen += slice.len();
        prev = f.events_len;
    }
    assert_eq!(
        seen,
        events.len(),
        "the frames' slices partition the whole event list"
    );
    let last = step.frames.last().expect("frames recorded");
    assert!(
        last.events_slice(usize::MAX, events).is_empty(),
        "a prev past the end clamps to empty"
    );
    assert!(
        last.events_slice(0, &events[..0]).is_empty(),
        "a truncated event list clamps to empty"
    );
}

/// Replay determinism extends to frames: the frames visible at a pause are a stable
/// prefix of the frames the eventual commit delivers (same indices, same kinds, same
/// boards) — so a delivery layer may stream them incrementally, exactly like events.
#[test]
fn paused_run_frames_are_a_stable_prefix() {
    let reg = registry();
    let mut g = board();
    g.phase = Phase::Unsuspend;
    g.turn_count = 1;
    g.turn = 0;
    g.players[0].egg_deck = vec!["T364B".into()];
    let mut e = Engine::new(g, &reg);
    // Opening the turn draws, then pauses on the §6-4 breeding hatch choice.
    assert_eq!(e.act(Action::OpenTurn), StepResult::AwaitDecision);
    let paused: Vec<(usize, FrameKind, String)> = e
        .frames()
        .iter()
        .map(|f| (f.events_len, f.kind, game_json(&f.board)))
        .collect();
    assert!(
        !paused.is_empty(),
        "the run-so-far (the opening draw) already has a settled frame"
    );
    assert!(
        paused
            .last()
            .is_none_or(|(len, _, _)| *len <= e.events().len()),
        "paused frames never index past the run-so-far events"
    );
    assert_eq!(e.answer_choice(Answer::Number(0)), StepResult::Idle);
    let committed: Vec<(usize, FrameKind, String)> = e.completed_steps()[0]
        .frames
        .iter()
        .map(|f| (f.events_len, f.kind, game_json(&f.board)))
        .collect();
    assert!(
        committed.len() >= paused.len() && committed[..paused.len()] == paused[..],
        "paused frames are a stable prefix of the committed run's\npaused: {:?}\ncommitted: {:?}",
        paused.iter().map(|(l, k, _)| (*l, *k)).collect::<Vec<_>>(),
        committed
            .iter()
            .map(|(l, k, _)| (*l, *k))
            .collect::<Vec<_>>()
    );
}
