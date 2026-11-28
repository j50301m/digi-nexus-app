//! Frozen, full-information replay data and legacy tape materialization.
//!
//! Recorded matches assemble captured frames; legacy matches use
//! [`materialize_replay`]. Playback reads frozen boards and events without
//! executing the engine or depending on later card changes.

use engine_core::{
    Action, ClientEvent, EventViewer, FrameKind, Pid, PlayerView, Registry, omniscient_view,
};
use serde::{Deserialize, Serialize};

use crate::board_delta::{JsonDelta, board_hash, diff};
use crate::engine_step::{
    EngineInput, FrameProjection, FrameView, StepError, StepOp, advance_record_with, run_step_with,
    to_engine_deck,
};
use crate::record::{MatchInput, MatchOrigin, MatchRecord};

/// The board orientation a materialized frame is projected with. Fixed (not per-actor) so the
/// board never flips mid-replay; both sides are fully revealed regardless, so a viewer can flip
/// perspective client-side without re-fetching.
const REPLAY_PERSPECTIVE: Pid = 0;

/// One board the step passed THROUGH, frozen as a patch on its frame's `board`.
///
/// Same idea as the live [`crate::BoardDelta`] and the same codec, with the transport fields
/// dropped: a frozen frame is self-contained, so there is no match-wide sequence to chain (the
/// viewer numbers these itself) and no missed-push to detect.
///
/// The patch is computed against the FULL-INFORMATION frame — a replay is finished, public data
/// so it deliberately does not go through the live per-seat masking pipeline. That
/// boundary must hold in both directions: never mask a replay board (there is no seat to mask it
/// for), never diff an unmasked board on the live path (the patch's shape leaks).
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ReplayBoard {
    /// How many of the frame's OWN `events` had fully landed on this board.
    pub events_len: usize,
    pub kind: FrameKind,
    /// The patch turning the frame's `board` into this one.
    pub patch: JsonDelta,
    /// Hash of the board AFTER applying — the viewer's proof it rebuilt what was frozen.
    pub board_hash: String,
}

/// One frozen, self-contained step of a finished match's full-information replay. Pure data:
/// replaying these never touches the engine. Aligned 1:1 with the match's game-log entries
/// (`LogEntry`) — one frame per committing step (a top-level action that resolved, or the game
/// opening) — but additionally carries the full-information board AFTER that step.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ReplayFrame {
    /// 0-based, monotonic, gap-free — the same `seq` the live game log used.
    pub seq: u32,
    /// The elapsed-turn counter for grouping ("Turn N"); same attribution as `LogEntry`.
    pub turn_count: u32,
    /// Who took the action (the turn player before the step; the opening is the first player).
    pub actor: Pid,
    /// The top-level action that resolved, or `None` for the game-opening frame.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub action: Option<Action>,
    /// The full-information board AFTER **this** step committed (both sides revealed — the match
    /// is over). A replay viewer renders this directly; seeking to any frame is instant.
    ///
    /// Per COMMIT, not per push: one input can commit an action and its chained `OpenTurn`
    /// and each gets the board it actually committed on — otherwise the earlier frame
    /// would show a board from the later one's future, and its own intermediates would then run
    /// backwards through it.
    pub board: PlayerView,
    /// The public facts this step produced, in resolution order — the same un-masked event
    /// stream the live log carried (events only ever name public cards), for animating the
    /// transition into this frame.
    pub events: Vec<ClientEvent>,
    /// The boards this step settled on along the way, oldest first — the same
    /// intermediate boards the live game stepped through, frozen in the SAME re-run that produced
    /// `board`. Empty when the step settled only once (then `board` is the only board there was).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub boards: Vec<ReplayBoard>,
}

/// Per-seat identity snapshot for a persisted replay: the identity token + display-name. For
/// online PvP the token is the member's user id string (set at WS Hello — see `api` live.rs);
/// the api resolves it to an owner. A hotseat match does not go through the sink.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SeatIdentity {
    pub token: String,
    pub display_name: String,
}

/// A finished match handed to a [`ReplaySink`]: the frozen replay + per-seat identities.
pub struct FinishedReplay {
    pub replay: Replay,
    pub seats: [SeatIdentity; 2],
}

/// Durable sink for finished-match replays — the DB-free seam (DIP) that keeps `live-match`
/// storage-agnostic. [`crate::LiveService`] calls it on the exactly-once finish funnel; the api
/// supplies a Postgres-backed impl. Best-effort by contract: the impl MUST log and swallow its
/// own errors so a failed persist never breaks match finalization.
#[async_trait::async_trait]
pub trait ReplaySink: Send + Sync {
    async fn persist(&self, finished: FinishedReplay);
}

/// The complete frozen artifact for one finished match: enough to play the whole game back with
/// no engine involvement. Serializable end-to-end (the persisted blob).
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Replay {
    /// Provenance: what the match was started from (decks / first / seed / bot).
    pub origin: MatchOrigin,
    /// Includes delivery-layer forfeits, which the engine tape cannot reproduce.
    #[serde(default, alias = "winner")]
    pub result: Option<engine_core::GameResult>,
    /// One frame per committing step, oldest first.
    pub frames: Vec<ReplayFrame>,
}

impl Replay {
    pub fn from_recorded(
        origin: MatchOrigin,
        result: engine_core::GameResult,
        frames: Vec<ReplayFrame>,
        expected_frames: u32,
    ) -> Result<Self, ReplayError> {
        if matches!(result,engine_core::GameResult::Win {player} if player>=2) {
            return Err(ReplayError::InvalidCapture("invalid terminal player"));
        }
        if frames.is_empty() || frames.len() != expected_frames as usize {
            return Err(ReplayError::InvalidCapture("incomplete frame sequence"));
        }
        for (index, frame) in frames.iter().enumerate() {
            if frame.seq as usize != index {
                return Err(ReplayError::InvalidCapture("noncontiguous frame sequence"));
            }
            if frame.board.players.iter().any(|side| {
                !matches!(side.hand, engine_core::HandView::Owned(_)) || side.deck.is_none()
            }) {
                return Err(ReplayError::InvalidCapture("masked archive board"));
            }
            let base = serde_json::to_value(&frame.board)?;
            let mut previous = 0;
            for board in &frame.boards {
                if board.events_len < previous || board.events_len > frame.events.len() {
                    return Err(ReplayError::InvalidCapture("invalid event boundary"));
                }
                let mut rebuilt = base.clone();
                crate::board_delta::apply(&mut rebuilt, &board.patch);
                if board_hash(&rebuilt) != board.board_hash {
                    return Err(ReplayError::InvalidCapture("invalid intermediate board"));
                }
                previous = board.events_len;
            }
        }
        if frames
            .last()
            .and_then(|frame| frame.board.result)
            .is_some_and(|recorded| recorded != result)
        {
            return Err(ReplayError::InvalidCapture("conflicting terminal result"));
        }
        Ok(Self {
            origin,
            result: Some(result),
            frames,
        })
    }

    pub fn winner(&self) -> Option<Pid> {
        self.result.and_then(engine_core::GameResult::winner)
    }

    /// Whether this replay is worth storing. A match that ended before its §5-2 opening
    /// committed (a concede or forfeit at the mulligan) has an empty tape, so materialization
    /// yields no frames — a stored row would be permanent junk in the owner's replay list that
    /// the viewer can only render as "nothing to play back". Both finish funnels (hotseat inline,
    /// online via the sink) consult THIS, so the two can't drift.
    ///
    /// `frames` is the judgement rather than the record's `inputs`, because it is directly "is
    /// there anything to watch" and stays right if tape→frame conversion ever changes.
    pub fn is_watchable(&self) -> bool {
        !self.frames.is_empty()
    }
}

/// Materializing a replay failed. The engine steps are panic-guarded inside [`run_step`] /
/// [`advance_record`]; this surfaces a decode failure, a guarded engine error, or a re-run that
/// did not reproduce the recorded log (a divergence that must not be frozen as a corrupt replay).
#[derive(Debug, thiserror::Error)]
pub enum ReplayError {
    #[error("replay origin deck code failed to decode: {0}")]
    Decode(String),
    #[error("engine step failed while materializing replay: {0}")]
    Step(#[from] StepError),
    #[error("replay re-run diverged from the recorded log (got {got} frames, expected {want})")]
    Diverged { got: usize, want: usize },
    #[error("replay serialization failed: {0}")]
    Serialize(#[from] serde_json::Error),
    #[error("invalid recorded replay: {0}")]
    InvalidCapture(&'static str),
}

/// The board one commit of an input ended on.
///
/// The input's own `committed` game is authoritative and is used for the LAST commit. An earlier
/// commit (an action chaining into `OpenTurn`) has no stored board of its own, so it
/// takes its final settle point — the closest true board there is, and the same one the live push
/// streams at that position.
///
/// It is deliberately NOT "the last frame is the committed board": that holds for a run that
/// settles at its end, but not for one that keeps going without settling again — an `OpenTurn`
/// commit's last frame is the Draw phase, and stepping on to Main emits no event and marks no
/// frame. Using the last frame for the final commit would freeze a board the log entry does not
/// describe (the turn opened, but the board still says Draw).
///
/// For a NON-final commit, trusting its last frame is an invariant, not a hope. A
/// non-final commit exists only by chaining into `OpenTurn`, i.e. it committed at
/// `Phase::Unsuspend` — and the one write that parks a mid-run board there is the §6-6 handover,
/// which is immediately tailed by `mark_turn_handover` — so such a commit's last frame IS the
/// board it committed (its own `final_frame_is_committed` is necessarily true today). That
/// per-commit verdict is not threaded into the projection (`StepProjection` carries only the
/// FINAL commit's, which is all the drop logic needs), so the invariant is recorded here rather
/// than debug-asserted.
fn commit_board(
    settled: &[FrameView],
    committed: &engine_core::Game,
    is_last: bool,
    has_action: bool,
    registry: &Registry,
) -> Result<PlayerView, StepError> {
    // The invariant that keeps this total: an earlier commit falling through to the step's
    // committed game would freeze a board from the NEXT commit's future onto this frame —
    // precisely the bug removed. The one commit that legitimately records no frames is
    // the §5-2 set-up (`action: None`): its game is built outside the sim, so no settle point
    // exists anywhere, and when it chains straight into `OpenTurn` (a deck with no Digi-Eggs
    // never pauses at Breeding) it is not the last commit either. Live has no board for it
    // either — the opening push delivers one board — so the fallback matches live rather than
    // inventing one. Anything ELSE taking this path is the bug class coming back.
    debug_assert!(
        !settled.is_empty() || is_last || !has_action,
        "a non-final commit with an action recorded no frames — its board would come from a later commit"
    );
    match settled.last() {
        Some(f) if !is_last => Ok(f.view.clone()),
        _ => omniscient_view(committed, REPLAY_PERSPECTIVE, registry).map_err(StepError::Faulted),
    }
}

/// Freeze one commit's intermediate boards as patches on `board`.
///
/// `drop_last` says whether the commit's last settle point IS `board` itself (a patch on itself
/// would say nothing): for an earlier commit that holds by construction — [`commit_board`] MADE
/// the last frame the board — and for the final commit it is the engine's commit-time verdict
/// (`StepProjection::final_frame_is_committed`), the SAME rule the live push applies
/// in `engine_step::intermediate_frames`, so frozen and live keep or drop the same boards. A
/// `false` keeps the frame: the run resolved past its last settle point (`OpenTurn` walking
/// Draw→Main), so that board is a real intermediate the viewer must step through. A
/// serialization failure degrades to "no intermediate boards" — the replay still plays, one
/// board per step, exactly as it did.
fn freeze_boards(settled: &[FrameView], board: &PlayerView, drop_last: bool) -> Vec<ReplayBoard> {
    // Legacy finalization retains its soft intermediate-board fallback.
    try_freeze_boards(settled, board, drop_last).unwrap_or_default()
}

fn try_freeze_boards(
    settled: &[FrameView],
    board: &PlayerView,
    drop_last: bool,
) -> Result<Vec<ReplayBoard>, serde_json::Error> {
    let target = serde_json::to_value(board)?;
    let cut = if drop_last {
        settled.len().saturating_sub(1)
    } else {
        settled.len()
    };
    let mut out = Vec::new();
    for f in settled.iter().take(cut) {
        let value = serde_json::to_value(&f.view)?;
        // An empty `Obj` is the "nothing changed" patch: two settle points can share a board
        // (a batch that emitted events without moving anything the view shows).
        let patch = diff(&target, &value).unwrap_or_else(|| JsonDelta::Obj(Default::default()));
        out.push(ReplayBoard {
            events_len: f.events_len,
            kind: f.kind,
            patch,
            board_hash: board_hash(&value),
        });
    }
    Ok(out)
}

pub(crate) fn freeze_commits(
    registry: &Registry,
    record: &MatchRecord,
    projection: &crate::StepProjection,
    first_entry: usize,
    strict: bool,
) -> Result<Vec<ReplayFrame>, ReplayError> {
    let entries = record
        .log
        .get(first_entry..)
        .ok_or(ReplayError::InvalidCapture("invalid committed log range"))?;
    if entries.len() != projection.output.completed.len()
        || entries.len() != projection.replay_frames.len()
    {
        return Err(ReplayError::InvalidCapture(
            "missing committed frame groups",
        ));
    }
    let mut frames = Vec::with_capacity(entries.len());
    for (index, (entry, settled)) in entries.iter().zip(&projection.replay_frames).enumerate() {
        let last = index + 1 == entries.len();
        if strict && !last && entry.action.is_some() && settled.is_empty() {
            return Err(ReplayError::InvalidCapture("missing earlier commit board"));
        }
        let board = commit_board(
            settled,
            &record.cont.committed,
            last,
            entry.action.is_some(),
            registry,
        )?;
        let drop_last = !last || projection.final_frame_is_committed;
        let boards = if strict {
            try_freeze_boards(settled, &board, drop_last)?
        } else {
            freeze_boards(settled, &board, drop_last)
        };
        frames.push(ReplayFrame {
            seq: entry.seq,
            turn_count: entry.turn_count,
            actor: entry.actor,
            action: entry.action.clone(),
            board,
            boards,
            events: entry.events.project(EventViewer::FinishedReplay),
        });
    }
    Ok(frames)
}

/// Re-run `record`'s `origin + inputs` ONCE under the CURRENT engine and freeze the
/// full-information frame stream. The caller MUST invoke this immediately at
/// game-end, so the engine version still matches the tape, and SHOULD wrap it in
/// `catch_unwind` (belt-and-suspenders; the engine steps are already panic-guarded).
///
/// `result` is the authoritative verdict from the finishing path.
/// Returns [`ReplayError::Diverged`] if the re-run does not reproduce the live log's entry
/// count, rather than persisting a corrupt artifact.
#[tracing::instrument(skip_all, name = "replay.materialize")]
pub fn materialize_replay(
    registry: &Registry,
    record: &MatchRecord,
    result: Option<engine_core::GameResult>,
) -> Result<Replay, ReplayError> {
    if record.recording.is_some() {
        return Err(ReplayError::InvalidCapture(
            "recorded matches cannot rerun their input tape",
        ));
    }
    let origin = &record.origin;
    let deck_a =
        deck_codec::decode(&origin.deck_a).map_err(|e| ReplayError::Decode(e.to_string()))?;
    let deck_b =
        deck_codec::decode(&origin.deck_b).map_err(|e| ReplayError::Decode(e.to_string()))?;
    let (cont, proj) = run_step_with(
        registry,
        EngineInput::Begin {
            d0: to_engine_deck(&deck_a),
            d1: to_engine_deck(&deck_b),
            first: origin.first,
            seed: origin.seed,
        },
        FrameProjection::Omniscient(REPLAY_PERSPECTIVE),
    )?;

    // A fresh working record to replay the tape against — mirrors `api::create`'s opening
    // handling so the re-run reproduces the SAME log the live match accumulated.
    let mut work = MatchRecord {
        cont,
        log: Vec::new(),
        next_seq: 0,
        inputs: Vec::new(),
        origin: origin.clone(),
        events_delivered: 0,
        board_seq: 0,
        replay_id: None,
        recording: None,
    };
    let mut frames: Vec<ReplayFrame> = Vec::new();

    // The degenerate no-decision opening (begin commits straight to Main): `create` logs the
    // completed steps directly (the set-up entry plus the chained OpenTurn,), so
    // capture one frame per completed step here, mirroring `append_completed_entries`. The
    // normal path pauses on the mulligan and the entries land via the resume inputs below.
    if proj.output.decision.is_none() {
        work.next_seq = crate::append_completed_entries(&proj.output, &mut work.log, 0);
        frames.extend(freeze_commits(registry, &work, &proj, 0, false)?);
    }

    // Replay every recorded input through the SAME `advance_record` the live path used; capture
    // an omniscient board frame whenever it appends a log entry (i.e. a committing step).
    for input in &record.inputs {
        let op = match input {
            MatchInput::Act(a) => StepOp::Act(a.clone()),
            MatchInput::Resume(a) => StepOp::Resume(a.clone()),
        };
        let prev_len = work.log.len();
        let (next, proj) = advance_record_with(
            registry,
            work,
            op,
            FrameProjection::Omniscient(REPLAY_PERSPECTIVE),
        )?;
        work = next;
        // One frame per entry this input appended — : a turn-ending input can commit
        // its own action AND the chained OpenTurn in one step. `replay_frames` is grouped the
        // same way, so each entry takes ITS commit's boards (never the next commit's).
        frames.extend(freeze_commits(registry, &work, &proj, prev_len, false)?);
    }

    // The re-run must reproduce the live log entry-for-entry; a mismatch signals a divergence
    // (an engine non-determinism bug) and we refuse to freeze a corrupt replay.
    if frames.len() != record.log.len() {
        return Err(ReplayError::Diverged {
            got: frames.len(),
            want: record.log.len(),
        });
    }

    Ok(Replay {
        origin: origin.clone(),
        result,
        frames,
    })
}

#[cfg(test)]
mod tests {
    #[test]
    fn frozen_replays_preserve_draws_and_restore_legacy_verdicts() {
        let mut saved = serde_json::json!({
            "origin": { "deck_a": "", "deck_b": "", "first": 0, "seed": 0, "bot": null, "playground": false, "owner": null },
            "result": { "kind": "draw" }, "frames": []
        });
        let replay: Replay = serde_json::from_value(saved.clone()).unwrap();
        assert_eq!(replay.result, Some(engine_core::GameResult::Draw));
        assert_eq!(replay.winner(), None);
        let restored: Replay =
            serde_json::from_value(serde_json::to_value(replay).unwrap()).unwrap();
        assert_eq!(restored.result, Some(engine_core::GameResult::Draw));
        let object = saved.as_object_mut().unwrap();
        object.remove("result");
        object.insert("winner".into(), serde_json::json!(1));
        let legacy: Replay = serde_json::from_value(saved).unwrap();
        assert_eq!(
            legacy.result,
            Some(engine_core::GameResult::Win { player: 1 })
        );
    }

    use super::*;
    use crate::engine_step::{advance_record, run_step};
    use engine_core::{Answer, HandView, card_registry};

    #[test]
    fn recorded_live_step_keeps_masked_delivery_and_full_commit_frames() {
        let registry = card_registry();
        let code = eggless_deck_code();
        let before = played(&registry, &code, false, Vec::new());
        let op = StepOp::Act(Action::Pass);
        let (_, live) = advance_record(&registry, before.clone(), op.clone()).unwrap();
        let (record, recorded) =
            advance_record_with(&registry, before, op, FrameProjection::Recorded).unwrap();

        assert_eq!(
            serde_json::to_value(&recorded.views).unwrap(),
            serde_json::to_value(&live.views).unwrap(),
            "recording must preserve the masked live boards and deltas"
        );
        assert_eq!(
            serde_json::to_value(&recorded.output).unwrap(),
            serde_json::to_value(&live.output).unwrap()
        );
        assert!(recorded.output.completed.len() >= 2);
        assert_eq!(
            recorded.replay_frames.len(),
            recorded.output.completed.len(),
            "each commit needs its own private boards from this execution"
        );
        let frozen = materialize_replay(&registry, &record, None).unwrap();
        let captured = record.log.len() - recorded.output.completed.len();
        let frames = freeze_commits(&registry, &record, &recorded, captured, true).unwrap();
        assert_eq!(
            serde_json::to_value(frames).unwrap(),
            serde_json::to_value(&frozen.frames[captured..]).unwrap()
        );
    }

    #[test]
    fn recorded_replay_assembles_without_execution_and_rejects_incomplete_history() {
        let registry = card_registry();
        let code = eggless_deck_code();
        let record = played(&registry, &code, false, vec![StepOp::Act(Action::Pass)]);
        let result = engine_core::GameResult::Win { player: 0 };
        let frozen = materialize_replay(&registry, &record, Some(result)).unwrap();
        let expected = record.next_seq;
        drop(record);
        drop(registry);
        let assembled = Replay::from_recorded(
            frozen.origin.clone(),
            result,
            frozen.frames.clone(),
            expected,
        )
        .unwrap();
        assert_eq!(
            serde_json::to_value(assembled).unwrap(),
            serde_json::to_value(&frozen).unwrap()
        );
        let mut missing = frozen.frames.clone();
        missing.remove(1);
        assert!(Replay::from_recorded(frozen.origin.clone(), result, missing, expected).is_err());
        let mut reordered = frozen.frames.clone();
        reordered.swap(0, 1);
        assert!(Replay::from_recorded(frozen.origin.clone(), result, reordered, expected).is_err());
        let mut corrupted = frozen.frames.clone();
        let intermediate = corrupted
            .iter_mut()
            .find_map(|frame| frame.boards.first_mut())
            .expect("the real turn transition has intermediate boards");
        intermediate.board_hash.push('0');
        assert!(Replay::from_recorded(frozen.origin.clone(), result, corrupted, expected).is_err());
        let mut masked = frozen.frames.clone();
        masked[0].board.players[1].hand = HandView::Hidden { count: 5 };
        assert!(Replay::from_recorded(frozen.origin, result, masked, expected).is_err());
    }

    /// Build a real match, play it forward through `advance_record`, then materialize it and
    /// check the frozen replay reproduces the live log AND reveals full information.
    #[test]
    fn materialize_reproduces_log_and_reveals_both_hands() {
        let reg = card_registry();
        // A real 50+5 deck of implemented cards, encoded so `materialize` can decode the origin.
        let code = sample_deck_code();
        let deck = deck_codec::decode(&code).expect("decode sample deck");
        let d = to_engine_deck(&deck);

        // Drive a short live match: begin → both mulligans (keep) → opening breeding choice.
        let (cont, proj) = run_step(
            &reg,
            EngineInput::Begin {
                d0: d.clone(),
                d1: d.clone(),
                first: 0,
                seed: 123,
            },
        )
        .expect("begin");
        assert!(proj.output.decision.is_some(), "pauses on p0 mulligan");
        let mut rec = MatchRecord {
            cont,
            log: Vec::new(),
            next_seq: 0,
            inputs: Vec::new(),
            origin: MatchOrigin {
                deck_a: code.clone(),
                deck_b: code.clone(),
                first: 0,
                seed: 123,
                bot: None,
                manual_breeding_skip: false,
                playground: false,
                owner: None,
            },
            events_delivered: 0,
            board_seq: 0,
            replay_id: None,
            recording: None,
        };
        // p0 keep, p1 keep, p0 breeding choice (hatch slot 0) → opening commits to Main.
        for ans in [Answer::Bool(false), Answer::Bool(false), Answer::Number(0)] {
            let (next, _p) = advance_record(&reg, rec, StepOp::Resume(ans)).expect("resume");
            rec = next;
        }
        assert!(
            !rec.log.is_empty(),
            "the opening committed at least one log entry"
        );

        // Materialize and verify.
        let replay =
            materialize_replay(&reg, &rec, Some(engine_core::GameResult::Win { player: 0 }))
                .expect("materialize");
        assert_eq!(
            replay.winner(),
            Some(0),
            "winner is passed through verbatim"
        );
        assert_eq!(
            replay.frames.len(),
            rec.log.len(),
            "one frame per committing log entry"
        );
        // Frames carry the same seq / action as the live log (faithful re-run).
        for (f, e) in replay.frames.iter().zip(&rec.log) {
            assert_eq!(f.seq, e.seq);
            assert_eq!(f.action, e.action);
            assert_eq!(f.events, e.events.project(EventViewer::FinishedReplay));
        }
        // Full information: the last frame reveals BOTH players' hands (not count-only).
        let last = replay.frames.last().expect("a frame");
        for side in &last.board.players {
            assert!(
                matches!(&side.hand, HandView::Owned(_)),
                "omniscient replay reveals both hands"
            );
            assert!(side.deck.is_some(), "and the full deck order");
        }
    }

    #[test]
    fn private_search_tape_materializes_from_normal_deck_origin() {
        let registry = card_registry();
        // Synthetic 25+25 deck ignores construction copy limits. Begin/origin, shuffle,
        // and legal action execution exercise the normal replay mechanism.
        let code = deck_codec::encode(&deck_codec::Deck {
            name: "private search replay".into(),
            language: "en".into(),
            icon: None,
            digi_eggs: vec![],
            sideboard: vec![],
            deck: vec![
                deck_codec::Card {
                    number: "ST3-04".into(),
                    count: 25,
                    parallel_id: 0,
                },
                deck_codec::Card {
                    number: "BT18-037".into(),
                    count: 25,
                    parallel_id: 0,
                },
            ],
        })
        .unwrap();
        for take in [false, true] {
            let mut record = played(&registry, &code, false, vec![]);
            let base_index = record.cont.committed.players[0]
                .hand
                .iter()
                .position(|c| c == "ST3-04")
                .expect("seeded base in opening hand");
            (record, _) = advance_record(
                &registry,
                record,
                StepOp::Act(Action::PlayFromHand {
                    player: 0,
                    idx: base_index,
                }),
            )
            .unwrap();
            // Paying the opening play cost can already hand over the turn.
            if record.cont.committed.turn == 1 {
                (record, _) = advance_record(&registry, record, StepOp::Act(Action::Pass)).unwrap();
            }
            assert_eq!(record.cont.committed.turn, 0);
            let target = record.cont.committed.players[0].battle[0].iid;
            let hand_idx = record.cont.committed.players[0]
                .hand
                .iter()
                .position(|c| c == "BT18-037")
                .expect("seeded evolution in hand");
            let action = Action::Digivolve {
                player: 0,
                hand_idx,
                target,
            };
            assert!(
                engine_core::legal_actions(&record.cont.committed, &registry)
                    .expect("board query settles")
                    .contains(&action)
            );
            let (paused, projection) =
                advance_record(&registry, record, StepOp::Act(action)).unwrap();
            let decision = projection
                .output
                .decision
                .as_ref()
                .expect("mandatory inspection");
            assert!(decision.prompt.inspection.is_some());
            assert!(
                matches!(&decision.kind, engine_core::DecisionKind::ChooseCards { options, min: 0, max: 1, .. } if !options.is_empty())
            );
            // Storage round trip rebuilds the same private decision before the answer is applied.
            let stored = serde_json::to_vec(&paused).unwrap();
            let loaded: MatchRecord = serde_json::from_slice(&stored).unwrap();
            let (_, mut rebuilt) = run_step(
                &registry,
                EngineInput::step(loaded.cont.clone(), StepOp::Read),
            )
            .unwrap();
            assert_eq!(rebuilt.output.decision, projection.output.decision);
            // Same resync boundary used by LiveService::rehydrate.
            rebuilt.as_snapshot(loaded.board_seq);
            assert!(rebuilt.output.events.is_empty());
            assert!(rebuilt.views.iter().all(|view| view.deltas.is_empty()));
            let (record, final_projection) = advance_record(
                &registry,
                loaded,
                StepOp::Resume(Answer::Indices(if take { vec![0] } else { vec![] })),
            )
            .unwrap();
            assert!(final_projection.output.decision.is_none());
            let replay = materialize_replay(&registry, &record, None).unwrap();
            assert_eq!(replay.frames.len(), record.log.len());
            for (frame, entry) in replay.frames.iter().zip(&record.log) {
                assert_eq!(
                    frame.events,
                    entry.events.project(EventViewer::FinishedReplay)
                );
                assert_eq!(frame.action, entry.action);
            }
            // Finished replay deliberately remains omniscient.
            assert!(
                replay
                    .frames
                    .last()
                    .unwrap()
                    .board
                    .players
                    .iter()
                    .all(|p| matches!(&p.hand, HandView::Owned(_)))
            );
        }
    }

    #[test]
    fn revealed_routing_records_answers_and_reproduces_the_frozen_replay() {
        let registry = card_registry();
        let code = deck_codec::encode(&deck_codec::Deck {
            name: "Reveal routing".into(),
            icon: None,
            language: "en".into(),
            digi_eggs: vec![],
            sideboard: vec![],
            deck: [("BT8-072", 20), ("BT2-090", 20), ("ST6-03", 10)]
                .into_iter()
                .map(|(number, count)| deck_codec::Card {
                    number: number.into(),
                    count,
                    parallel_id: 0,
                })
                .collect(),
        })
        .unwrap();
        let mut record = played(&registry, &code, false, vec![]);
        let idx = record.cont.committed.players[0]
            .hand
            .iter()
            .position(|c| c == "BT8-072")
            .expect("seeded reveal card");
        let mut projection;
        (record, projection) = advance_record(
            &registry,
            record,
            StepOp::Act(Action::PlayFromHand { player: 0, idx }),
        )
        .unwrap();
        let mut asked = 0;
        while let Some(decision) = projection.output.decision.clone() {
            asked += 1;
            assert!(asked <= 4, "routing must terminate");
            let answer = match &decision.kind {
                engine_core::DecisionKind::ChooseRevealedRoles { roles, .. } => {
                    let mut taken = Vec::new();
                    let mut selected = Vec::new();
                    for role in roles {
                        let mut indices = Vec::new();
                        for group in &role.groups {
                            let available = group
                                .eligible
                                .iter()
                                .copied()
                                .filter(|i| !taken.contains(i))
                                .take(usize::from(group.min))
                                .collect::<Vec<_>>();
                            taken.extend(&available);
                            indices.extend(available);
                        }
                        selected.push(indices);
                    }
                    Answer::RoleIndices(selected)
                }
                engine_core::DecisionKind::OrderCards { selected, .. } => {
                    Answer::Indices(selected.iter().copied().rev().collect())
                }
                other => panic!("unexpected reveal decision: {other:?}"),
            };
            let loaded: MatchRecord =
                serde_json::from_slice(&serde_json::to_vec(&record).unwrap()).unwrap();
            let (_, rebuilt) = run_step(
                &registry,
                EngineInput::step(loaded.cont.clone(), StepOp::Read),
            )
            .unwrap();
            assert_eq!(rebuilt.output.decision, Some(decision));
            (record, projection) =
                advance_record(&registry, loaded, StepOp::Resume(answer)).unwrap();
        }
        assert!(asked > 0);
        let replay = materialize_replay(&registry, &record, None).unwrap();
        assert_eq!(replay.frames.len(), record.log.len());
        for (frame, entry) in replay.frames.iter().zip(&record.log) {
            assert_eq!(
                frame.events,
                entry.events.project(EventViewer::FinishedReplay)
            );
            assert_eq!(frame.action, entry.action);
        }
        let final_frame = replay.frames.last().unwrap();
        assert_eq!(
            serde_json::to_value(&final_frame.board.players[0].hand).unwrap(),
            serde_json::to_value(HandView::Owned(
                record.cont.committed.players[0]
                    .hand
                    .iter()
                    .map(|c| c.number().clone())
                    .collect()
            ))
            .unwrap()
        );
    }

    // ── : the frozen board stream ────────────────────────────────────

    /// A record for a real match played from the opening: `Begin` + the mulligans (+ the hatch
    /// choice when the deck has eggs) + `ops`, driven through the SAME `advance_record` the live
    /// server uses, so `materialize_replay` re-runs a tape a real game could have produced.
    fn played(reg: &Registry, code: &str, eggs: bool, ops: Vec<StepOp>) -> MatchRecord {
        played_with_recording(reg, code, eggs, ops, None)
    }

    fn played_with_recording(
        reg: &Registry,
        code: &str,
        eggs: bool,
        ops: Vec<StepOp>,
        recording: Option<crate::Recording>,
    ) -> MatchRecord {
        let deck = deck_codec::decode(code).expect("decode");
        let d = to_engine_deck(&deck);
        let mode = if recording.is_some() {
            FrameProjection::Recorded
        } else {
            FrameProjection::PerSeat
        };
        let (cont, mut projection) = run_step_with(
            reg,
            EngineInput::Begin {
                d0: d.clone(),
                d1: d,
                first: 0,
                seed: 123,
            },
            mode,
        )
        .expect("begin");
        let mut rec = crate::record_opening(
            reg,
            cont,
            &mut projection,
            MatchOrigin {
                deck_a: code.to_string(),
                deck_b: code.to_string(),
                first: 0,
                seed: 123,
                bot: None,
                manual_breeding_skip: false,
                playground: false,
                owner: None,
            },
            recording,
        )
        .unwrap();
        let opening = if eggs {
            // p0 keep, p1 keep, p0 hatches — the first turn then opens at Main.
            vec![
                StepOp::Resume(Answer::Bool(false)),
                StepOp::Resume(Answer::Bool(false)),
                StepOp::Resume(Answer::Number(0)),
            ]
        } else {
            vec![
                StepOp::Resume(Answer::Bool(false)),
                StepOp::Resume(Answer::Bool(false)),
            ]
        };
        for op in opening.into_iter().chain(ops) {
            let (next, _) = advance_record(reg, rec, op).expect("step");
            rec = next;
        }
        rec
    }

    fn recording() -> crate::Recording {
        crate::Recording::new([
            SeatIdentity {
                token: "first".into(),
                display_name: "First".into(),
            },
            SeatIdentity {
                token: "second".into(),
                display_name: "Second".into(),
            },
        ])
    }

    #[test]
    fn recording_accumulates_all_commits_and_full_events_across_answers() {
        let registry = card_registry();
        let code = sample_deck_code();
        let mut record =
            played_with_recording(&registry, &code, true, Vec::new(), Some(recording()));
        assert!(!record.log.is_empty());
        assert_eq!(
            record.recording.as_ref().unwrap().pending.len(),
            record.log.len()
        );
        for _ in 0..3 {
            let (next, paused) =
                advance_record(&registry, record, StepOp::Act(Action::Pass)).unwrap();
            record = next;
            assert!(paused.output.decision.is_some());
            assert!(paused.replay_frames.is_empty());
            let retained = record.recording.as_ref().unwrap().pending.len();
            assert_eq!(retained, record.log.len());
            let (_, mut snapshot) = run_step(
                &registry,
                EngineInput::step(record.cont.clone(), StepOp::Read),
            )
            .unwrap();
            snapshot.as_snapshot(record.board_seq);
            assert!(snapshot.replay_frames.is_empty());
            assert_eq!(record.recording.as_ref().unwrap().pending.len(), retained);
            let (next, resumed) =
                advance_record(&registry, record, StepOp::Resume(Answer::Number(0))).unwrap();
            record = next;
            assert!(resumed.output.decision.is_none());
            assert!(resumed.replay_frames.is_empty());
            assert_eq!(
                record.recording.as_ref().unwrap().pending.len(),
                record.log.len()
            );
        }
        assert!(matches!(
            materialize_replay(&registry, &record, None),
            Err(ReplayError::InvalidCapture(_))
        ));
        let mut reference = record.clone();
        reference.recording = None;
        let expected = materialize_replay(&registry, &reference, None).unwrap();
        assert_eq!(
            serde_json::to_value(&record.recording.as_ref().unwrap().pending).unwrap(),
            serde_json::to_value(expected.frames).unwrap()
        );
    }

    #[test]
    fn recording_cursor_is_versioned_and_does_not_serialize_pending_payloads() {
        let registry = card_registry();
        let code = eggless_deck_code();
        let record = played_with_recording(&registry, &code, false, Vec::new(), Some(recording()));
        assert!(!record.recording.as_ref().unwrap().pending.is_empty());
        let mut saved = serde_json::to_value(&record).unwrap();
        assert_eq!(saved["recording"]["format"], "v1");
        assert!(saved["recording"].get("pending").is_none());
        assert!(saved["recording"].get("seats").is_none());
        let restored: MatchRecord = serde_json::from_value(saved.clone()).unwrap();
        assert!(restored.recording.as_ref().unwrap().pending.is_empty());
        assert!(restored.recording.as_ref().unwrap().seats.is_none());
        saved["recording"]["format"] = "unknown".into();
        assert!(serde_json::from_value::<MatchRecord>(saved.clone()).is_err());
        saved.as_object_mut().unwrap().remove("recording");
        assert!(
            serde_json::from_value::<MatchRecord>(saved)
                .unwrap()
                .recording
                .is_none()
        );
    }

    /// Rebuild the board a frozen patch describes — exactly what the viewer does.
    fn rebuilt(frame: &ReplayFrame, board: &ReplayBoard) -> serde_json::Value {
        let mut value = serde_json::to_value(&frame.board).expect("board serializes");
        crate::board_delta::apply(&mut value, &board.patch);
        value
    }

    /// Every frozen intermediate board must reproduce, byte for byte, the board that was hashed
    /// when it was frozen — the viewer refuses a board it cannot verify, so a producer that
    /// hashes something else makes every replay fall back to one jump per step.
    #[test]
    fn every_frozen_board_rebuilds_to_the_hash_it_was_frozen_with() {
        let reg = card_registry();
        let code = sample_deck_code();
        // A turn handover settles several times (handover, the new turn's draw), so this match
        // has frames with intermediate boards without needing a combat board.
        let rec = played(
            &reg,
            &code,
            true,
            vec![StepOp::Act(Action::Pass), StepOp::Resume(Answer::Number(0))],
        );
        let replay =
            materialize_replay(&reg, &rec, Some(engine_core::GameResult::Win { player: 0 }))
                .expect("materialize");
        let total: usize = replay.frames.iter().map(|f| f.boards.len()).sum();
        assert!(
            total > 0,
            "a match with a turn handover settles more than once — the boards between are the point"
        );
        for frame in &replay.frames {
            let mut prev = 0usize;
            for board in &frame.boards {
                assert_eq!(
                    board_hash(&rebuilt(frame, board)),
                    board.board_hash,
                    "frame {} board did not rebuild what was frozen",
                    frame.seq
                );
                assert!(
                    board.events_len >= prev,
                    "a frame's boards must be ordered by the events that landed on them"
                );
                assert!(
                    board.events_len <= frame.events.len(),
                    "a board cannot claim more events than its own frame carries"
                );
                prev = board.events_len;
            }
        }
    }

    /// One input can commit an action and the chained `OpenTurn`. Each frame
    /// carries its own committed board. The pass frame shows the handover
    /// before the new turn draws.
    #[test]
    fn each_commit_of_one_input_freezes_its_own_board() {
        let reg = card_registry();
        // No Digi-Eggs ⇒ no breeding pause ⇒ the pass and the opening commit in ONE input.
        let code = eggless_deck_code();
        let rec = played(&reg, &code, false, vec![StepOp::Act(Action::Pass)]);
        let replay =
            materialize_replay(&reg, &rec, Some(engine_core::GameResult::Win { player: 0 }))
                .expect("materialize");
        let at = replay
            .frames
            .iter()
            .position(|f| f.action == Some(Action::Pass))
            .expect("a Pass frame");
        let pass = replay.frames.get(at).expect("a Pass frame");
        // The frame right after it: the opening the SAME input chained (the match's own first
        // opening is an earlier `OpenTurn` frame — searching by action alone finds that one).
        let opened = replay.frames.get(at + 1).expect("the chained opening");
        assert_eq!(
            opened.action,
            Some(Action::OpenTurn),
            "the pass chains straight into the opponent's opening"
        );
        // The opening's own draw is the discriminator: on the pass's board the new turn player
        // has NOT drawn yet.
        let deck_of = |f: &ReplayFrame| f.board.players[1].deck.as_ref().map(|d| d.len());
        assert_ne!(
            deck_of(pass),
            deck_of(opened),
            "the pass frame must not show the board the opening left behind"
        );
        // The LAST commit's board is still the step's committed game — the fallback and the
        // frame contract agree.
        let final_board =
            serde_json::to_value(&replay.frames.last().expect("frames").board).expect("serialize");
        assert_eq!(
            final_board,
            serde_json::to_value(
                omniscient_view(&rec.cont.committed, REPLAY_PERSPECTIVE, &reg)
                    .expect("board query settles")
            )
            .expect("serialize"),
            "the last frame is the match's committed board"
        );
    }

    /// The acceptance criterion, as arithmetic: watching a replay steps through the SAME boards,
    /// in the same order, at the same points in the event stream, as playing it did.
    ///
    /// Live delivers one push per input (its intermediate boards plus the push's own board);
    /// the replay splits the same input across one frame per COMMIT. Re-based into the push's own
    /// event numbering, the two sequences must be identical — if the replay showed one board fewer
    /// (or one more, or at a different point in the story) it would be playing a different game
    /// than the one that happened.
    #[test]
    fn a_frozen_step_steps_through_the_same_boards_the_live_push_did() {
        let reg = card_registry();
        let code = eggless_deck_code();
        // The same position, reached the same way, twice: once played on, once frozen.
        let opened = played(&reg, &code, false, Vec::new());
        let logged_before = opened.log.len();
        let (_after, live) =
            advance_record(&reg, opened, StepOp::Act(Action::Pass)).expect("the live push");
        // What the player stepped through: each intermediate board, then the push's own board.
        let live_boards: Vec<usize> = live.views[0]
            .deltas
            .iter()
            .map(|d| d.events_len)
            .chain(std::iter::once(live.output.events.len()))
            .collect();
        assert!(
            live_boards.len() > 1,
            "this action must settle more than once, or the comparison proves nothing"
        );

        let rec = played(&reg, &code, false, vec![StepOp::Act(Action::Pass)]);
        let replay =
            materialize_replay(&reg, &rec, Some(engine_core::GameResult::Win { player: 0 }))
                .expect("materialize");
        let appended = replay
            .frames
            .get(logged_before..)
            .expect("the frames this input appended");
        let mut frozen: Vec<usize> = Vec::new();
        let mut offset = 0usize;
        for f in appended {
            // A frame's boards are numbered within its OWN event run; the push numbered them
            // across the whole input.
            for b in &f.boards {
                frozen.push(offset + b.events_len);
            }
            offset += f.events.len();
            frozen.push(offset); // the frame's own board
        }
        assert_eq!(
            frozen, live_boards,
            "the replay must step through the same boards, at the same points in the story"
        );
    }

    /// The same comparison for the shape the single-push test cannot reach: an action that PAUSES
    /// for an answer and finishes in a second push.
    ///
    /// Live splits those boards across two deliveries (the second one re-based past everything the
    /// pause already streamed —), while the replay has no pause at all: it freezes one
    /// frame per commit. Re-based into one "this input's events" numbering the two must still
    /// describe the same walk, minus the live pause preview — a mid-action board that only exists
    /// because someone was being asked a question, and that a viewer never stops on.
    ///
    /// The walks now match EXACTLY. The final commit keeps resolving past its last
    /// settle point (the post-draw board; the hatch itself emits no event and Breeding→Main marks
    /// no frame), so that settle point is a real intermediate board: the paused push streams it
    /// (it keeps every frame it holds), and the freeze — told by the engine's commit-time verdict
    /// that the frame is NOT the committed board — now keeps it too, at the same coordinate.
    /// Pre- the freeze dropped it unconditionally and this test asserted the walks
    /// differed by exactly that board.
    #[test]
    fn a_frozen_step_matches_two_live_pushes_when_the_action_paused_for_an_answer() {
        let reg = card_registry();
        // With Digi-Eggs the handover pauses on the opponent's breeding choice, so the pass
        // commits in push one and the chained opening commits in push two.
        let code = sample_deck_code();
        let opened = played(&reg, &code, true, Vec::new());
        let logged_before = opened.log.len();
        let (rec, first) =
            advance_record(&reg, opened, StepOp::Act(Action::Pass)).expect("the pass pauses");
        assert!(
            first.output.decision.is_some(),
            "precondition: the chained opening pauses on the breeding choice"
        );
        let pass_events = rec
            .log
            .last()
            .expect("the pass committed its entry")
            .events
            .len();
        // What the pause already streamed of the in-flight opening; the second push starts there.
        let streamed = rec.events_delivered;
        let (_rec, second) = advance_record(&reg, rec, StepOp::Resume(Answer::Number(0)))
            .expect("the answer commits the opening");
        assert!(second.output.decision.is_none());

        // `first`'s own board is the pause preview — a mid-action board that exists only because
        // someone was being asked a question, and that the replay (which has no pause) never has —
        // so it is the one board deliberately absent from `live`.
        let mut live: Vec<usize> = first.views[0].deltas.iter().map(|d| d.events_len).collect();
        assert!(
            live.len() > 1,
            "the paused push must carry boards, or the comparison proves nothing"
        );
        live.extend(
            second.views[0]
                .deltas
                .iter()
                .map(|d| pass_events + streamed + d.events_len),
        );
        live.push(pass_events + streamed + second.output.events.len());

        let rec = played(
            &reg,
            &code,
            true,
            vec![StepOp::Act(Action::Pass), StepOp::Resume(Answer::Number(0))],
        );
        let replay =
            materialize_replay(&reg, &rec, Some(engine_core::GameResult::Win { player: 0 }))
                .expect("materialize");
        let appended = replay
            .frames
            .get(logged_before..)
            .expect("the frames these two inputs appended");
        assert_eq!(
            appended.len(),
            2,
            "one frame per commit: the pass, then the opening"
        );
        // The board the pre-fix freeze threw away is retained, at its true coordinate —
        // the final commit's last settle point sits at that commit's very last event boundary
        // (everything after it resolved without settling again).
        let opening = appended.last().expect("the opening frame");
        let kept = opening
            .boards
            .last()
            .expect("the frozen opening keeps the settle point the run resolved past");
        assert_eq!(
            kept.events_len,
            opening.events.len(),
            "the retained board is the final commit's last settle point"
        );
        let mut frozen: Vec<usize> = Vec::new();
        let mut offset = 0usize;
        for f in appended {
            for b in &f.boards {
                frozen.push(offset + b.events_len);
            }
            offset += f.events.len();
            frozen.push(offset);
        }
        assert_eq!(
            frozen, live,
            "a paused action must freeze the same walk its two live pushes drew"
        );
    }

    /// A replay is public, finished data: its boards — including the intermediate ones — reveal
    /// both hands. This is what proves the frozen stream is NOT built through the live per-seat
    /// masking pipeline (which would hide one side and make the replay unwatchable from the
    /// other seat).
    #[test]
    fn frozen_intermediate_boards_are_full_information() {
        let reg = card_registry();
        let code = sample_deck_code();
        let rec = played(
            &reg,
            &code,
            true,
            vec![StepOp::Act(Action::Pass), StepOp::Resume(Answer::Number(0))],
        );
        let replay =
            materialize_replay(&reg, &rec, Some(engine_core::GameResult::Win { player: 0 }))
                .expect("materialize");
        let mut checked = 0;
        for frame in &replay.frames {
            for board in &frame.boards {
                let view: PlayerView =
                    serde_json::from_value(rebuilt(frame, board)).expect("a board view");
                for side in &view.players {
                    assert!(
                        matches!(side.hand, HandView::Owned(_)),
                        "an intermediate replay board must reveal both hands"
                    );
                    assert!(side.deck.is_some(), "and both decks");
                }
                checked += 1;
            }
        }
        assert!(
            checked > 0,
            "nothing was checked — the match froze no boards"
        );
    }

    /// The empty case: a step that settled once has no board to send but the one the frame
    /// already carries in full.
    #[test]
    fn a_step_that_settled_once_freezes_no_intermediate_boards() {
        let reg = card_registry();
        let code = sample_deck_code();
        // An out-of-range activation is a no-op: it commits (and logs) without moving anything.
        let rec = played(
            &reg,
            &code,
            true,
            vec![StepOp::Act(Action::ActivateMain { iid: 9999 })],
        );
        let replay =
            materialize_replay(&reg, &rec, Some(engine_core::GameResult::Win { player: 0 }))
                .expect("materialize");
        let noop = replay
            .frames
            .last()
            .expect("the no-op committed a frame of its own");
        assert_eq!(noop.action, Some(Action::ActivateMain { iid: 9999 }));
        assert!(
            noop.boards.is_empty(),
            "a single-settle step has no intermediate board to freeze"
        );
    }

    /// A 50-main + 5-egg deck of implemented ST1 cards, DCG-encoded — small but real.
    fn sample_deck_code() -> String {
        let main: Vec<deck_codec::Card> = vec![deck_codec::Card {
            number: "ST1-03".into(),
            count: 50,
            parallel_id: 0,
        }];
        let eggs: Vec<deck_codec::Card> = vec![deck_codec::Card {
            number: "ST1-01".into(),
            count: 5,
            parallel_id: 0,
        }];
        let deck = deck_codec::Deck {
            name: "rep".into(),
            language: "en".into(),
            icon: None,
            digi_eggs: eggs,
            deck: main,
            sideboard: Vec::new(),
        };
        deck_codec::encode(&deck).expect("encode sample deck")
    }

    /// The same deck with NO Digi-Eggs: the Breeding phase then has nothing to offer, so a turn
    /// handover never pauses and one input commits both the action and the chained opening.
    fn eggless_deck_code() -> String {
        let deck = deck_codec::Deck {
            name: "rep".into(),
            language: "en".into(),
            icon: None,
            digi_eggs: Vec::new(),
            deck: vec![deck_codec::Card {
                number: "ST1-03".into(),
                count: 50,
                parallel_id: 0,
            }],
            sideboard: Vec::new(),
        };
        deck_codec::encode(&deck).expect("encode eggless deck")
    }

    /// The judgement both finish funnels share. Two frames-worth of shapes, so a
    /// future "skip unless N frames" or an inverted condition is caught here rather than in one
    /// funnel's integration test.
    #[test]
    fn only_a_framed_replay_is_watchable() {
        let bare = Replay {
            origin: MatchOrigin {
                deck_a: String::new(),
                deck_b: String::new(),
                first: 0,
                seed: 0,
                bot: None,
                manual_breeding_skip: false,
                playground: false,
                owner: None,
            },
            result: Some(engine_core::GameResult::Win { player: 1 }),
            frames: Vec::new(),
        };
        assert!(!bare.is_watchable(), "no frames ⇒ nothing to store");
        let reg = card_registry();
        let code = sample_deck_code();
        let deck = deck_codec::decode(&code).expect("decode");
        let d = to_engine_deck(&deck);
        let (cont, _) = run_step(
            &reg,
            EngineInput::Begin {
                d0: d.clone(),
                d1: d,
                first: 0,
                seed: 4,
            },
        )
        .expect("begin");
        let mut rec = MatchRecord {
            cont,
            log: Vec::new(),
            next_seq: 0,
            inputs: Vec::new(),
            origin: MatchOrigin {
                deck_a: code.clone(),
                deck_b: code,
                first: 0,
                seed: 4,
                bot: None,
                manual_breeding_skip: false,
                playground: false,
                owner: None,
            },
            events_delivered: 0,
            board_seq: 0,
            replay_id: None,
            recording: None,
        };
        for _ in 0..2 {
            let (next, _) = advance_record(&reg, rec, StepOp::Resume(Answer::Bool(false)))
                .expect("answer the mulligan");
            rec = next;
        }
        let played =
            materialize_replay(&reg, &rec, Some(engine_core::GameResult::Win { player: 0 }))
                .expect("materialize");
        assert!(
            played.is_watchable(),
            "a match that dealt and committed its opening IS watchable"
        );
    }

    /// The precondition both replay-persistence guards rely on — a match whose §5-2
    /// opening never committed has an EMPTY tape, so materialization yields zero frames. That is
    /// why "skip the persist when `frames.is_empty()`" is the right judgement: there is genuinely
    /// nothing to play back, and a stored row could only render as an error.
    #[test]
    fn a_match_that_never_opened_materializes_no_frames() {
        let reg = card_registry();
        let code = sample_deck_code();
        let deck = deck_codec::decode(&code).expect("decode sample deck");
        let d = to_engine_deck(&deck);
        let (cont, _) = run_step(
            &reg,
            EngineInput::Begin {
                d0: d.clone(),
                d1: d,
                first: 0,
                seed: 9,
            },
        )
        .expect("begin");
        assert!(
            cont.pregame.is_some(),
            "precondition: the opening is still in flight"
        );
        let rec = MatchRecord {
            cont,
            log: Vec::new(),
            next_seq: 0,
            inputs: Vec::new(),
            origin: MatchOrigin {
                deck_a: code.clone(),
                deck_b: code,
                first: 0,
                seed: 9,
                bot: None,
                manual_breeding_skip: false,
                playground: false,
                owner: None,
            },
            events_delivered: 0,
            board_seq: 0,
            replay_id: None,
            recording: None,
        };
        let replay =
            materialize_replay(&reg, &rec, Some(engine_core::GameResult::Win { player: 1 }))
                .expect("materialize");
        assert!(
            replay.frames.is_empty(),
            "an unplayed match has nothing to freeze, got {} frames",
            replay.frames.len()
        );
        assert_eq!(replay.winner(), Some(1), "the verdict still rides along");
    }
}
