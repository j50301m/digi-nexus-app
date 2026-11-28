//! The in-memory record for one match: the resumable engine state plus the accumulated game
//! log and the deterministic replay tape. All serializable end-to-end (dumps these
//! straight to Redis; a future game-end hook can `serde_json`-dump to a `game_logs` table).

use engine_core::{Action, Answer, ClientEvent, Continuation, EventLog, EventViewer, Pid};
use serde::{Deserialize, Serialize};

/// One raw engine input, in the order the client sent it. The ordered tape
/// `[MatchInput]` + [`MatchOrigin`] deterministically reproduces the whole match
/// (the engine is a deterministic replay machine), so it is the compact, faithful
/// source for the future "replay a finished match" feature. Recorded for EVERY step
/// (including the intermediate answers of a multi-answer action), unlike the human
/// [`MatchRecord::log`] which records only committing steps.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum MatchInput {
    Act(Action),
    Resume(Answer),
}

/// Which seat (if any) a bot plays, and at what difficulty. `difficulty` is an
/// OPAQUE byte here — `live-match` never interprets it; only `api` maps it to a brain (via
/// `match-ai`), keeping this crate free of any strategy dependency.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct BotSeat {
    pub seat: Pid,
    pub difficulty: u8,
}

/// What a fresh match was started from — enough to re-run it from turn zero with
/// [`MatchInput`]s replayed on top. Stored as the original deck codes (not the engine
/// `Deck`) so it is fully serializable without touching engine-core, and replay reuses
/// the exact `create` decode path.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct MatchOrigin {
    pub deck_a: String,
    pub deck_b: String,
    pub first: Pid,
    pub seed: u64,
    /// `Some` ⇒ this match has a bot opponent on `BotSeat::seat`. `None` ⇒ a plain
    /// human-vs-human match (the unchanged default). `#[serde(default)]` keeps legacy
    /// stored records loadable (they have no `bot` field → `None`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bot: Option<BotSeat>,
    /// A real (production) match stops at every breeding phase so the player skips it
    /// manually (vs the engine default that auto-resolves an empty breeding). Carried HERE — the
    /// durable match config — because the pregame commit rebuilds the `Game` fresh (dropping any
    /// per-`Game` flag); `advance_record` re-asserts it onto `committed` from the origin each step,
    /// so it survives the rebuild and a tape replay reproduces the same pauses. `#[serde(default)]`
    /// keeps legacy stored records loadable (→ false → old auto-skip flow).
    #[serde(default)]
    pub manual_breeding_skip: bool,
    /// This match was started from a hand-authored playground scenario, NOT deck
    /// codes — `deck_a`/`deck_b` are empty and the tape has no `Begin`, so replay
    /// materialization is impossible and must be skipped (not attempted-and-failed).
    /// `#[serde(default)]` keeps older stored records loadable (→ false).
    #[serde(default)]
    pub playground: bool,
    /// The member (user id) who created — and may operate — this match. Hotseat/bot
    /// creation is member-gated, and the finished replay is filed under this account.
    /// `None` = a legacy anonymous record, an internal playground match, or an online
    /// match (whose access control lives in the WS session instead). An opaque string:
    /// `live-match` never interprets it — only `api` mints and compares it.
    /// `#[serde(default)]` keeps older stored records loadable (→ `None`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub owner: Option<String>,
}

/// One entry of the accumulated, human-facing game log: a single committing engine step
/// (a top-level action that resolved, or the game opening) and the public facts it
/// produced. Appended once per commit (never on a paused/intermediate step), so a
/// multi-answer action contributes exactly one entry attributed to the original action.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct LogEntry {
    /// 0-based, monotonic within the match (gap-free; the client passes the highest it
    /// holds as `?since=` to fetch only newer entries).
    pub seq: u32,
    /// The elapsed-turn counter of the board BEFORE this step ran — a stable timeline
    /// marker for grouping ("Turn N"). Not a [`Pid`].
    pub turn_count: u32,
    /// Who took the action: the turn player of the board BEFORE the step. Read pre-step
    /// because a turn-ending action flips `game.turn` within its own commit.
    pub actor: Pid,
    /// The top-level action that resolved, or `None` for the game-opening entry.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub action: Option<Action>,
    /// Server-side facts in resolution order. Call `project` before client delivery.
    pub events: EventLog,
}

/// A viewer-authorized log entry. This is the only log type sent to clients.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct VisibleLogEntry {
    pub seq: u32,
    pub turn_count: u32,
    pub actor: Pid,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub action: Option<Action>,
    pub events: Vec<ClientEvent>,
}
impl LogEntry {
    pub fn project(&self, viewer: EventViewer) -> VisibleLogEntry {
        VisibleLogEntry {
            seq: self.seq,
            turn_count: self.turn_count,
            actor: self.actor,
            action: self.action.clone(),
            events: self.events.project(viewer),
        }
    }
}

/// The full record for one match: the resumable engine state plus the accumulated game log
/// and the replay tape. Serializable end-to-end. (No `Debug`: the embedded [`Continuation`]
/// is intentionally not `Debug`.)
#[derive(Clone, Serialize, Deserialize)]
pub struct MatchRecord {
    /// The resumable pause state — exactly what the store held before the log feature.
    pub cont: Continuation,
    /// The accumulated game log, oldest first.
    pub log: Vec<LogEntry>,
    /// Next [`LogEntry::seq`] to assign.
    pub next_seq: u32,
    /// The ordered raw-input replay tape (every Act/Resume, including intermediate ones).
    pub inputs: Vec<MatchInput>,
    /// What the match was started from (for future replay-from-scratch).
    pub origin: MatchOrigin,
    /// Private recording cursor; historical payloads live outside the match blob.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub recording: Option<crate::Recording>,
    /// The persisted replay's id, written back once the finished match is
    /// materialized — so a later state read (page reload, the bot-replay refetch) still
    /// offers the watch-replay link instead of losing it with the finishing response.
    /// `default` keeps pre-field stored records loadable.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub replay_id: Option<String>,
    /// How many of the in-flight action's events have already been delivered to clients.
    /// The engine's paused event list is a stable prefix of every later run of the same
    /// action (replay determinism), so each step pushes only `events[delivered..]` and the
    /// UI animates every decision point as it happens. Reset to 0 on commit /
    /// new action. `default` keeps legacy stored records loadable (0 = nothing
    /// delivered yet, worst case a one-time re-animation).
    #[serde(default)]
    pub events_delivered: usize,
    /// The seq of the LAST board delivered to clients — the match's monotone
    /// board-stream cursor. Each push advances it by one per board it delivers (its
    /// intermediate settled boards plus its final one), and stamps the before/after values on
    /// the push so a client can tell "I am continuing from the board I hold" from "I missed a
    /// push". `default` = 0 keeps pre-field stored records loadable; a client re-basing off a
    /// snapshot (which claims no base) then simply starts counting from wherever this is.
    #[serde(default)]
    pub board_seq: u64,
}

/// A stored record that violates [`MatchRecord::validate`]'s invariant — it is neither a match
/// waiting on its opening nor a match that has played a step, so there is nothing coherent to
/// serve. Its own error type (not [`crate::StepError`]) because nothing stepped: the defect is
/// in the data at rest.
#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum RecordDefect {
    #[error("the §5-2 opening never committed and no pregame is in flight (empty board, no log)")]
    OpeningLost,
}

impl MatchRecord {
    pub(crate) fn capture_commits(
        &mut self,
        registry: &engine_core::Registry,
        projection: &mut crate::StepProjection,
        first_entry: usize,
    ) -> Result<(), crate::StepError> {
        if self.recording.is_none() {
            return Ok(());
        }
        let frames = crate::replay::freeze_commits(registry, self, projection, first_entry, true)
            .map_err(|error| crate::StepError::Recording(Box::new(error)))?;
        if let Some(recording) = self.recording.as_mut() {
            recording
                .append(frames)
                .map_err(|error| crate::StepError::Recording(Box::new(error)))?;
        }
        projection.replay_frames.clear();
        Ok(())
    }

    /// Reject a record whose opening is unaccounted for: with no pregame in flight the §5-2
    /// opening must already have committed, which always leaves at least one log entry (the
    /// mulligan answer commits the opening; the degenerate no-decision opening commits inside
    /// `create`). A record with neither is a zombie — `cont.committed` is still the empty
    /// placeholder the pregame was holding the real deal for, so serving it shows a board with
    /// no cards, and stamping a winner on it (the old pre-start concede) records a
    /// result for a game that never dealt.
    ///
    /// Checked at load rather than trusted at write, because the loss can come from anywhere:
    /// `pregame` carries `#[serde(default)]` (a missing field reads as `None`), a future shape
    /// change could silently drop it, and Redis is editable out-of-band. Cheap — two field reads.
    pub fn validate(&self) -> Result<(), RecordDefect> {
        if self.cont.pregame.is_none() && self.log.is_empty() {
            return Err(RecordDefect::OpeningLost);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn origin(bot: Option<BotSeat>) -> MatchOrigin {
        MatchOrigin {
            deck_a: "a".into(),
            deck_b: "b".into(),
            first: 0,
            seed: 7,
            bot,
            manual_breeding_skip: false,
            playground: false,
            owner: None,
        }
    }

    #[test]
    fn bot_seat_round_trips_some_and_none() {
        for bot in [
            None,
            Some(BotSeat {
                seat: 1,
                difficulty: 1,
            }),
        ] {
            let json = serde_json::to_string(&origin(bot)).expect("serialize");
            let back: MatchOrigin = serde_json::from_str(&json).expect("deserialize");
            assert_eq!(back.bot, bot);
        }
    }

    // A pre-member-gating record has no `owner` field; it must load as `None` (legacy
    // anonymous matches stay operable) and a `None` owner must not appear on the wire.
    #[test]
    fn legacy_origin_without_owner_field_loads_as_none() {
        let json = r#"{"deck_a":"a","deck_b":"b","first":0,"seed":7}"#;
        let o: MatchOrigin = serde_json::from_str(json).expect("legacy origin must load");
        assert_eq!(o.owner, None);
        let out = serde_json::to_string(&o).expect("serialize");
        assert!(!out.contains("owner"), "None owner must not appear: {out}");
        let mut owned = o;
        owned.owner = Some("u-1".into());
        let out = serde_json::to_string(&owned).expect("serialize");
        let back: MatchOrigin = serde_json::from_str(&out).expect("round-trip");
        assert_eq!(back.owner.as_deref(), Some("u-1"));
    }

    #[test]
    fn legacy_origin_without_bot_field_loads_as_none() {
        // A legacy record has no `bot` field; #[serde(default)] must load it as None.
        let json = r#"{"deck_a":"a","deck_b":"b","first":0,"seed":7}"#;
        let o: MatchOrigin = serde_json::from_str(json).expect("legacy origin must load");
        assert_eq!(o.bot, None);
    }

    #[test]
    fn none_bot_is_omitted_from_serialized_form() {
        // skip_serializing_if keeps the human-vs-human wire shape byte-identical to pre-221.
        let json = serde_json::to_string(&origin(None)).expect("serialize");
        assert!(!json.contains("bot"), "None bot must not appear: {json}");
    }

    /// `pregame` in flight (fresh match, nothing committed yet) and "opening committed, log has
    /// entries" are the only two coherent shapes; the record that has neither is
    /// zombie. Uses the real engine so the shapes are the ones production actually stores.
    #[test]
    fn validate_accepts_the_two_coherent_shapes_and_rejects_the_zombie() {
        let reg = engine_core::card_registry();
        let deck = engine_core::Deck {
            main: vec!["ST1-03".to_string(); 50],
            eggs: vec!["ST1-01".to_string(); 5],
        };
        let (engine, _) = engine_core::Engine::begin(deck.clone(), deck, 0, 7, &reg);
        let fresh = engine.snapshot();
        assert!(
            fresh.pregame.is_some(),
            "precondition: begin pauses with the pregame in flight"
        );
        let rec = |cont: Continuation, log: Vec<LogEntry>| MatchRecord {
            cont,
            log,
            next_seq: 0,
            inputs: Vec::new(),
            origin: origin(None),
            replay_id: None,
            recording: None,
            events_delivered: 0,
            board_seq: 0,
        };
        assert_eq!(
            rec(fresh.clone(), Vec::new()).validate(),
            Ok(()),
            "a match awaiting its opening is coherent"
        );

        let mut committed = fresh.clone();
        committed.pregame = None;
        let entry = LogEntry {
            seq: 0,
            turn_count: 0,
            actor: 0,
            action: None,
            events: Default::default(),
        };
        assert_eq!(
            rec(committed.clone(), vec![entry]).validate(),
            Ok(()),
            "a match that committed its opening is coherent"
        );
        assert_eq!(
            rec(committed, Vec::new()).validate(),
            Err(RecordDefect::OpeningLost),
            "no pregame AND no committed step is the zombie shape"
        );
    }
}
