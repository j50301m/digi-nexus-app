//! Online-play orchestration: the transport-free service behind the api WS
//! handler. Owns the room handshake (create → join → pick decks → ready → begin) and the
//! authorized engine stepping for online matches; every outcome is published on the
//! [`MatchBus`] so any instance holding a member's socket can deliver it.
//!
//! Rules stay in engine-core: deck validation reuses [`unsupported_cards`], authorization
//! asks the engine's own projection (`to_act` / `decision.chooser` / `legal_actions`), and a
//! step is [`advance_record`] + a CAS store — this module re-derives no game rules.

use std::sync::Arc;

use engine_core::{Action, Answer, Pid, Registry};
use uuid::Uuid;

use crate::bus::MatchBus;
use crate::engine_step::{
    EngineInput, StepError, StepOp, StepProjection, advance_record, construction_violation,
    run_step, to_engine_deck, unsupported_cards,
};
use crate::protocol::{BusEvent, ErrorCode, RoomSummary, StepBroadcast};
use crate::record::LogEntry;
use crate::record::{MatchOrigin, MatchRecord};
use crate::replay::{FinishedReplay, ReplaySink, SeatIdentity, materialize_replay};
use crate::room::{Room, RoomPhase, RoomStore, epoch_ms};
use crate::store::{MatchStore, StoreError};

/// A client-attributable failure: a machine code (mapped to i18n client-side) + an English
/// detail for logs/fallback.
#[derive(Debug)]
pub struct LiveError {
    pub code: ErrorCode,
    pub message: String,
    /// Structured deck-restriction details (only on `DeckRestricted`) — the wire
    /// layer forwards them so the client can render per-card lines instead of one blob.
    pub violations: Vec<restriction::Violation>,
}

impl LiveError {
    pub fn new(code: ErrorCode, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
            violations: Vec::new(),
        }
    }

    pub fn restricted(violations: Vec<restriction::Violation>) -> Self {
        Self {
            code: ErrorCode::DeckRestricted,
            message: format!(
                "deck violates the official restriction list ({} issue(s))",
                violations.len()
            ),
            violations,
        }
    }
}

pub const STALE_ANSWER: &str = "match state changed";

impl From<StoreError> for LiveError {
    fn from(e: StoreError) -> Self {
        match e {
            StoreError::RecordingUnavailable => {
                LiveError::new(ErrorCode::ProtectionUnavailable, "resource_busy")
            }
            StoreError::PublicationUncertain => {
                LiveError::new(ErrorCode::Internal, "recording_commit_uncertain")
            }
            StoreError::Conflict { .. } => LiveError::new(
                ErrorCode::Conflict,
                "the match advanced concurrently; reload and retry",
            ),
            StoreError::Backend(msg) => LiveError::new(ErrorCode::Internal, msg),
            // Normally mapped at the join call site; kept here for exhaustiveness.
            StoreError::PasswordMismatch => {
                LiveError::new(ErrorCode::RoomPasswordWrong, "wrong room password")
            }
        }
    }
}

impl From<StepError> for LiveError {
    fn from(e: StepError) -> Self {
        match e {
            StepError::Recording(error) => {
                tracing::warn!(%error, "replay capture unavailable");
                LiveError::new(ErrorCode::ProtectionUnavailable, "resource_busy")
            }
            StepError::Faulted(fault) => {
                tracing::warn!(?fault, "engine step abandoned");
                LiveError::new(ErrorCode::Internal, ENGINE_STEP_FAILED)
            }
            StepError::Panicked => LiveError::new(ErrorCode::Internal, e.to_string()),
        }
    }
}

/// The stable marker a step the engine could not resolve sends back, which the client localizes
/// into a sentence written for the table. A marker rather than a message because the client
/// renders an error body verbatim, and a server-side English sentence is not a thing four locales
/// can show. Shared with the hot-seat transport (`api`'s `ApiError`) so a player reads the same
/// text whichever way they are playing.
pub const ENGINE_STEP_FAILED: &str = "engine step failed";

/// Seconds an offline seat may reconnect before forfeiting the match (decision).
pub const GRACE_SECS: u32 = 90;

/// Where a (re)connecting token belongs: its room, plus a match snapshot when one is live.
pub struct Rehydrated {
    pub room: Room,
    pub game: Option<GameResync>,
}

/// A DB-free snapshot of a running match for ONE seat's reconnect: the api enriches
/// `proj.views[seat]` and replays `log` to the socket.
pub struct GameResync {
    pub room_id: String,
    pub match_id: String,
    pub seat: Pid,
    /// The current store version (the client's animation nonce baseline).
    pub nonce: u64,
    pub proj: StepProjection,
    pub log: Vec<LogEntry>,
}

/// The orchestrator. Stores + bus are trait objects so production (Redis) and tests
/// (in-memory) wire the same service.
pub struct LiveService {
    rooms: Arc<dyn RoomStore>,
    matches: Arc<dyn MatchStore>,
    bus: Arc<dyn MatchBus>,
    registry: Arc<Registry>,
    /// Where finished online matches are frozen + persisted. `None` ⇒ no replay
    /// persistence (tests, or a deployment without it). Set via [`Self::with_replay_sink`] so
    /// existing `new` callers/tests are unchanged.
    replay_sink: Option<Arc<dyn ReplaySink>>,
}

impl LiveService {
    pub fn new(
        rooms: Arc<dyn RoomStore>,
        matches: Arc<dyn MatchStore>,
        bus: Arc<dyn MatchBus>,
        registry: Arc<Registry>,
    ) -> Self {
        Self {
            rooms,
            matches,
            bus,
            registry,
            replay_sink: None,
        }
    }

    /// Attach the durable replay sink. Builder-style so `new` stays unchanged.
    pub fn with_replay_sink(mut self, sink: Arc<dyn ReplaySink>) -> Self {
        self.replay_sink = Some(sink);
        self
    }

    /// Materialize the finished match's full-information replay and hand it to the sink (best
    /// effort — a failure here must NEVER break match finalization, so it only logs). Called on
    /// the exactly-once finish funnel (after a successful `mark_finished`). Materialization
    /// re-runs the tape under the CURRENT engine while the version still matches it.
    async fn persist_finished_replay(
        &self,
        record: &MatchRecord,
        room: &Room,
        result: engine_core::GameResult,
    ) {
        if record.recording.is_some() {
            return;
        }
        let Some(sink) = self.replay_sink.clone() else {
            return;
        };
        // A playground record has no deck codes / no `Begin` on its tape, so it can never be
        // materialized. Unreachable via rooms today — defence-in-depth against a leaked id.
        if record.origin.playground {
            return;
        }
        // Belt-and-suspenders: the engine steps inside `materialize_replay` are already
        // panic-guarded, but a stray panic here must not unwind the finish path either.
        let materialized = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            materialize_replay(&self.registry, record, Some(result))
        }));
        let replay = match materialized {
            Ok(Ok(r)) => r,
            Ok(Err(e)) => {
                tracing::warn!("replay materialize failed: {e}");
                return;
            }
            Err(_) => {
                tracing::warn!("replay materialize panicked");
                return;
            }
        };
        // Nothing to watch ⇒ nothing to store (shared with the hotseat funnel).
        if !replay.is_watchable() {
            tracing::info!("skipping replay persist: no frames (match ended before its opening)");
            return;
        }
        let seat = |i: usize| {
            let s = room.seats.get(i).and_then(|s| s.as_ref());
            SeatIdentity {
                token: s.map(|s| s.token.clone()).unwrap_or_default(),
                display_name: s.map(|s| s.display_name.clone()).unwrap_or_default(),
            }
        };
        sink.persist(FinishedReplay {
            replay,
            seats: [seat(0), seat(1)],
        })
        .await;
    }

    pub async fn release_unrecorded_preparations(
        &self,
        recorded: &[String],
    ) -> Result<(), LiveError> {
        Ok(self.rooms.release_unrecorded_preparations(recorded).await?)
    }

    pub async fn account_blocked(&self, token: &str) -> Result<bool, LiveError> {
        Ok(self.rooms.account_blocked(token).await?)
    }

    pub async fn begin_account_erasure(&self, token: &str) -> Result<bool, LiveError> {
        Ok(self.rooms.begin_account_erasure(token).await?)
    }

    pub async fn release_account_erasure(&self, token: &str) -> Result<(), LiveError> {
        Ok(self.rooms.release_account_erasure(token).await?)
    }

    pub async fn erase_account_data(&self, token: &str) -> Result<(), LiveError> {
        let removed = self.rooms.erase_account_data(token).await?;
        self.matches.erase_owner(token).await?;
        for room in removed {
            self.publish(BusEvent::RoomClosed { room }).await?;
        }
        self.publish(BusEvent::AccountErased {
            token: token.to_string(),
        })
        .await?;
        Ok(())
    }

    pub async fn count_in_game(&self) -> Result<u64, LiveError> {
        Ok(self.rooms.count_in_game().await?)
    }

    /// One page of open rooms for the lobby (oldest first) + the total count after the
    /// optional name/host search filter.
    pub async fn list_open_page(
        &self,
        q: Option<&str>,
        offset: usize,
        limit: usize,
    ) -> Result<(Vec<RoomSummary>, usize), LiveError> {
        let (rooms, total) = self.rooms.list_open_page(q, offset, limit).await?;
        Ok((rooms.iter().map(Room::summary).collect(), total))
    }

    pub async fn get_room(&self, room_id: &str) -> Result<Option<Room>, LiveError> {
        Ok(self.rooms.get_room(room_id).await?)
    }

    pub async fn recover_recording_delivery(
        &self,
        room_id: &str,
        match_id: &str,
        terminal: bool,
    ) -> Result<(), LiveError> {
        let Some(room) = self.rooms.get_room(room_id).await? else {
            return Ok(());
        };
        if room.match_id.as_deref() != Some(match_id) {
            return Ok(());
        }
        if terminal
            && room.phase == RoomPhase::InGame
            && let Some(finished) = self.rooms.mark_finished(room_id).await?
        {
            self.publish(BusEvent::RoomChanged { room: finished })
                .await?;
        }
        self.publish(BusEvent::MatchResyncRequired {
            room_id: room_id.to_owned(),
            match_id: match_id.to_owned(),
        })
        .await?;
        if terminal {
            self.rooms.complete_finish(&room).await?;
        }
        Ok(())
    }

    pub async fn presence_binding(&self, token: &str) -> Result<crate::PresenceBinding, LiveError> {
        Ok(self.rooms.presence_binding(token).await?)
    }

    pub async fn resume_recovering(&self, room: &Room) -> Result<(), LiveError> {
        if let Some(room) = self.rooms.resume_recovering(room).await? {
            self.publish(BusEvent::RoomChanged { room }).await?;
        }
        Ok(())
    }

    pub async fn due_service_interruptions(&self, now: u64) -> Result<Vec<Room>, LiveError> {
        Ok(self.rooms.due_interruptions(now).await?)
    }

    pub async fn finish_service_interruption(&self, room: Room) -> Result<(), LiveError> {
        self.publish(BusEvent::RoomChanged { room: room.clone() })
            .await?;
        self.rooms.finish_interruption(&room.id).await?;
        Ok(())
    }

    pub async fn create_room(
        &self,
        token: &str,
        display_name: &str,
        name: &str,
        password: Option<&str>,
    ) -> Result<Room, LiveError> {
        let name = if name.trim().is_empty() {
            // Default room title; the lobby row also shows the host handle.
            "Battle room".to_string()
        } else {
            name.trim().chars().take(40).collect()
        };
        // Optional room password — 4-12 alphanumerics, stored as plaintext
        // so the host can read it back in-room (see `Room::password` for the rationale).
        let password = check_room_password(password)?;
        let room = self
            .rooms
            .create_room(token, display_name, &name, password)
            .await?;
        let version = room.binding_version(token).ok_or_else(|| {
            LiveError::new(ErrorCode::Internal, "room is missing its member binding")
        })?;
        self.rooms.bind_presence(token, &room.id, version).await?;
        self.publish(BusEvent::RoomChanged { room: room.clone() })
            .await?;
        Ok(room)
    }

    pub async fn join_room(
        &self,
        token: &str,
        display_name: &str,
        room_id: &str,
        password: Option<&str>,
    ) -> Result<Room, LiveError> {
        let password = password.map(str::trim).filter(|p| !p.is_empty());
        let joined = self
            .rooms
            .join_room(room_id, token, display_name, password)
            .await;
        let room = match joined {
            Ok(Some(room)) => room,
            Ok(None) => return Err(LiveError::new(ErrorCode::RoomNotFound, "room not found")),
            Err(StoreError::Conflict { .. }) => {
                return Err(LiveError::new(ErrorCode::RoomFull, "room is not joinable"));
            }
            Err(StoreError::PasswordMismatch) => {
                return Err(LiveError::new(
                    ErrorCode::RoomPasswordWrong,
                    "wrong room password",
                ));
            }
            Err(e) => return Err(e.into()),
        };
        let version = room.binding_version(token).ok_or_else(|| {
            LiveError::new(ErrorCode::Internal, "room is missing its member binding")
        })?;
        self.rooms.bind_presence(token, &room.id, version).await?;
        self.publish(BusEvent::RoomChanged { room: room.clone() })
            .await?;
        Ok(room)
    }

    /// A member leaves a pre-game room → the room closes for everyone (v1; in-game leaving
    /// is forfeit).
    pub async fn leave_room(&self, token: &str, room_id: &str) -> Result<(), LiveError> {
        let room = self.member_room(token, room_id).await?;
        match room.phase {
            RoomPhase::Waiting | RoomPhase::Selecting => {
                if let Some(closed) = self.rooms.close_room(room_id).await? {
                    for member in closed.member_tokens() {
                        self.rooms.clear_presence(&member, room_id).await?;
                    }
                    self.publish(BusEvent::RoomClosed { room: closed }).await?;
                }
            }
            // A finished room: unbind ONLY the leaver, or the next Hello would rehydrate
            // it straight back into the dead match (issue 6 — the back-to-lobby
            // bounce). The opponent may still be looking at the result board.
            RoomPhase::Finished | RoomPhase::Closed | RoomPhase::Interrupted => {
                self.rooms.clear_presence(token, room_id).await?;
            }
            // Mid-game leaving is concede (explicit) or disconnect (grace) — not this.
            RoomPhase::Starting | RoomPhase::InGame | RoomPhase::Recovering => {}
        }
        Ok(())
    }

    /// Host-only, pre-game — set, change, or (None/empty) remove the room
    /// password. The store re-verifies both guards atomically; the pre-check here only
    /// picks the precise error for the non-racy cases.
    pub async fn set_room_password(
        &self,
        token: &str,
        room_id: &str,
        password: Option<&str>,
    ) -> Result<(), LiveError> {
        let room = self.member_room(token, room_id).await?;
        if seat_of(&room, token)? != 0 {
            return Err(LiveError::new(
                ErrorCode::Conflict,
                "only the host can change the room password",
            ));
        }
        let password = check_room_password(password)?;
        let updated = self
            .rooms
            .set_room_password(room_id, token, password)
            .await
            .map_err(room_locked)?
            .ok_or_else(|| LiveError::new(ErrorCode::RoomNotFound, "room not found"))?;
        self.publish(BusEvent::RoomChanged { room: updated })
            .await?;
        Ok(())
    }

    /// Pick (or clear) the SENDER'S own deck. Validated immediately (decode + every card
    /// known to the engine) so the picker gets instant feedback; re-validated at begin.
    pub async fn pick_deck(
        &self,
        token: &str,
        room_id: &str,
        deck_code: Option<String>,
    ) -> Result<(), LiveError> {
        let room = self.member_room(token, room_id).await?;
        let seat = seat_of(&room, token)?;
        if let Some(code) = &deck_code
            && let Err(e) = validate_deck(&self.registry, code)
        {
            // A pick attempt is the intent to REPLACE — a rejected pick must
            // not leave the previously accepted deck silently in force (the seat clears,
            // ready re-arms via set_deck). Best-effort: the pick error is what the
            // player must see even if the clear itself hits a locked room.
            if let Ok(Some(room)) = self.rooms.set_deck(room_id, seat, None).await {
                self.publish(BusEvent::RoomChanged { room }).await?;
            }
            return Err(e);
        }
        let updated = self
            .rooms
            .set_deck(room_id, seat, deck_code)
            .await
            .map_err(room_locked)?;
        if let Some(room) = updated {
            self.publish(BusEvent::RoomChanged { room }).await?;
        }
        Ok(())
    }

    /// Toggle ready. When this makes both seats decked + ready, the store transitions to
    /// `Starting` exactly once and THIS call starts the engine.
    pub async fn set_ready(
        &self,
        token: &str,
        room_id: &str,
        ready: bool,
    ) -> Result<(), LiveError> {
        let room = self.member_room(token, room_id).await?;
        let seat = seat_of(&room, token)?;
        let outcome = self
            .rooms
            .set_ready(room_id, seat, ready)
            .await
            .map_err(room_locked)?;
        let Some(outcome) = outcome else {
            return Err(LiveError::new(ErrorCode::RoomNotFound, "room not found"));
        };
        self.publish(BusEvent::RoomChanged {
            room: outcome.room.clone(),
        })
        .await?;
        if outcome.begin
            && let Err(e) = self.begin(outcome.room.clone()).await
        {
            // Recovery: a failed begin (bad deck at the final gate, engine panic, store
            // outage) must not wedge the room in `Starting` — re-open it for another try
            // with both ready flags cleared, then surface the error to the toggler.
            if let Ok(Some(room)) = self.rooms.reopen_selecting(&outcome.room.id).await {
                let _ = self.publish(BusEvent::RoomChanged { room }).await;
            }
            return Err(e);
        }
        Ok(())
    }

    /// Apply a top-level action for `token`'s seat in its room's match.
    pub async fn act(&self, token: &str, room_id: &str, action: Action) -> Result<(), LiveError> {
        self.step(token, room_id, StepOp::Act(action), None).await
    }

    /// Answer the pending decision for `token`'s seat in its room's match.
    pub async fn answer(
        &self,
        token: &str,
        room_id: &str,
        answer: Answer,
    ) -> Result<(), LiveError> {
        self.answer_at_revision(token, room_id, answer, None).await
    }

    pub async fn answer_at_revision(
        &self,
        token: &str,
        room_id: &str,
        answer: Answer,
        match_nonce: Option<u64>,
    ) -> Result<(), LiveError> {
        self.step(token, room_id, StepOp::Resume(answer), match_nonce)
            .await
    }

    // ── reconnect / disconnect / forfeit ───────────────────────────

    /// Where `token` belongs right now, for a (re)connecting socket: its room, and — when a
    /// match is running — a fresh DB-free snapshot of that match for ITS seat. Side effect:
    /// if the seat was marked offline, the mark is cleared and the opponent is told it's back.
    pub async fn rehydrate(&self, token: &str) -> Result<Option<Rehydrated>, LiveError> {
        let Some(room_id) = self.rooms.lookup_presence(token).await? else {
            return Ok(None);
        };
        let Some(room) = self.rooms.get_room(&room_id).await? else {
            self.rooms.clear_presence(token, &room_id).await?;
            return Ok(None);
        };
        let Some(seat) = room.seat_of(token) else {
            self.rooms.clear_presence(token, &room_id).await?;
            return Ok(None);
        };
        match room.phase {
            RoomPhase::Waiting | RoomPhase::Selecting | RoomPhase::Starting => {
                Ok(Some(Rehydrated { room, game: None }))
            }
            RoomPhase::InGame => {
                // Coming back within the grace: clear the forfeit mark + notify the opponent.
                if room.dc_deadlines.get(seat).copied().flatten().is_some()
                    && let Some(updated) = self.rooms.clear_disconnected(&room.id, seat).await?
                {
                    self.publish(seat_presence(&updated, seat)?).await?;
                }
                let game = self.game_snapshot(&room, seat).await?;
                Ok(Some(Rehydrated {
                    room,
                    game: Some(game),
                }))
            }
            RoomPhase::Recovering => {
                let game = self.game_snapshot(&room, seat).await?;
                Ok(Some(Rehydrated {
                    room,
                    game: Some(game),
                }))
            }
            RoomPhase::Interrupted => Ok(Some(Rehydrated { room, game: None })),
            RoomPhase::Finished if room.pending_winner.is_some() => {
                let game = self.game_snapshot(&room, seat).await?;
                Ok(Some(Rehydrated {
                    room,
                    game: Some(game),
                }))
            }
            RoomPhase::Finished | RoomPhase::Closed => {
                self.rooms.clear_presence(token, &room_id).await?;
                Ok(None)
            }
        }
    }

    /// Refresh an existing socket without replaying any game input.
    pub async fn synchronize(
        &self,
        token: &str,
        previous_room: Option<&str>,
    ) -> Result<(crate::PresenceBinding, Option<Rehydrated>), LiveError> {
        let mut current = self.rehydrate(token).await?;
        let binding = self.rooms.presence_binding(token).await?;
        if current.as_ref().map(|value| value.room.id.as_str()) != binding.room_id.as_deref() {
            return Err(LiveError::new(
                ErrorCode::Internal,
                "live synchronization changed",
            ));
        }
        // A connected player must still see a verdict missed during the notification gap.
        if current.is_none()
            && let Some(room_id) = previous_room
            && let Some(room) = self.rooms.get_room(room_id).await?
            && room.phase == RoomPhase::Finished
            && let Some(seat) = room.seat_of(token)
        {
            let game = self.game_snapshot(&room, seat).await?;
            current = Some(Rehydrated {
                room,
                game: Some(game),
            });
        }
        let after = self.rooms.presence_binding(token).await?;
        if binding.version != after.version || binding.room_id != after.room_id {
            return Err(LiveError::new(
                ErrorCode::Internal,
                "live synchronization changed",
            ));
        }
        Ok((binding, current))
    }

    async fn game_snapshot(&self, room: &Room, seat: Pid) -> Result<GameResync, LiveError> {
        let match_id = room
            .match_id
            .clone()
            .ok_or_else(|| LiveError::new(ErrorCode::MatchNotFound, "in-game room has no match"))?;
        let (record, nonce) = self
            .matches
            .load_match(&match_id)
            .await?
            .ok_or_else(|| LiveError::new(ErrorCode::MatchNotFound, "match not found"))?;
        let log = record.log.clone();
        let board_seq = record.board_seq;
        let (_cont, mut proj) =
            run_step(&self.registry, EngineInput::step(record.cont, StepOp::Read))?;
        if room.phase == RoomPhase::Finished && proj.output.result.is_none() {
            return Err(LiveError::new(
                ErrorCode::Internal,
                "match verdict is not committed",
            ));
        }
        proj.as_snapshot(board_seq);
        Ok(GameResync {
            room_id: room.id.clone(),
            match_id,
            seat,
            nonce,
            proj,
            log,
        })
    }

    /// `token`'s last socket on this instance closed. Pre-game: the room closes (existing
    /// leave semantics). Mid-game: arm the forfeit grace and tell the opponent.
    pub async fn handle_disconnect(&self, token: &str, room_id: &str) -> Result<(), LiveError> {
        let Some(room) = self.rooms.get_room(room_id).await? else {
            return Ok(());
        };
        let Some(seat) = room.seat_of(token) else {
            return Ok(());
        };
        match room.phase {
            RoomPhase::Waiting | RoomPhase::Selecting => self.leave_room(token, room_id).await,
            RoomPhase::InGame => {
                let deadline = epoch_ms().saturating_add(u64::from(GRACE_SECS) * 1000);
                if let Some(updated) = self
                    .rooms
                    .mark_disconnected(room_id, seat, deadline)
                    .await?
                {
                    self.publish(seat_presence(&updated, seat)?).await?;
                }
                Ok(())
            }
            _ => Ok(()),
        }
    }

    /// Concede the running match: the OTHER seat wins immediately (same terminal path as a
    /// grace-expired forfeit).
    pub async fn concede(&self, token: &str, room_id: &str) -> Result<(), LiveError> {
        let room = self.member_room(token, room_id).await?;
        let seat = seat_of(&room, token)?;
        if room.phase != RoomPhase::InGame {
            return Err(LiveError::new(
                ErrorCode::MatchNotFound,
                "no running match to concede",
            ));
        }
        // Atomic in the store: if an engine winner / the reaper / another concede finished
        // the room first, this returns None and we push no second terminal state.
        let Some(finished) =
            self.rooms
                .request_finish(room_id, 1 - seat)
                .await
                .map_err(|error| {
                    tracing::warn!(%error,"finish claim reply unavailable");
                    LiveError::from(StoreError::PublicationUncertain)
                })?
        else {
            return Ok(());
        };
        let accepted = finished.pending_winner.is_some();
        match self.finish_with_winner(finished, 1 - seat).await {
            Err(error) if accepted => {
                tracing::warn!(message=%error.message,"accepted finish pending");
                Err(StoreError::PublicationUncertain.into())
            }
            result => result,
        }
    }

    /// One reaper tick: claim every due forfeit (atomically, exactly once across instances)
    /// and push the terminal state to whoever is still there. Returns how many were claimed.
    pub async fn forfeit_due(&self, now_ms: u64) -> Result<usize, LiveError> {
        let mut claimed = self.rooms.claim_due_forfeits(now_ms).await?;
        let n = claimed.len();
        for pending in self.rooms.pending_finishes().await? {
            if !claimed.iter().any(|(room, _)| room.id == pending.0.id) {
                claimed.push(pending);
            }
        }
        for (room, winner) in claimed {
            // Best-effort per room: one bad room must not stall the others.
            if let Err(e) = self.finish_with_winner(room, winner).await {
                tracing::warn!("forfeit finish failed: {}", e.message);
            }
        }
        Ok(n)
    }

    /// Commit the terminal verdict with the same CAS used by actions, then publish it.
    pub async fn finish_with_winner(&self, room: Room, winner: Pid) -> Result<(), LiveError> {
        let Some(match_id) = room.match_id.clone() else {
            return Ok(());
        };
        let (record, ver, result) = loop {
            let Some((mut record, ver)) = self.matches.load_match(&match_id).await? else {
                return Ok(());
            };
            if let Some(result) = record.cont.committed.result {
                break (record, ver, result);
            }
            let result = record
                .cont
                .committed
                .result
                .unwrap_or(engine_core::GameResult::Win { player: winner });
            record.cont.committed.result = Some(result);
            // §1-2-5: forfeiting runs no effects and abandons the unresolved action.
            record.cont.in_flight = None;
            record.cont.answers.clear();
            record.cont.pregame = None;
            match self
                .matches
                .store_match(&match_id, record.clone(), ver)
                .await
            {
                Ok(ver) => break (record, ver, result),
                Err(StoreError::Conflict { .. }) => continue,
                Err(error) => return Err(error.into()),
            }
        };
        // Legacy finishes still use the existing best-effort sink.
        self.persist_finished_replay(&record, &room, result).await;
        if record.recording.is_none()
            && self
                .matches
                .complete_legacy_finalization(&match_id, ver)
                .await
                .is_err()
        {
            tracing::warn!("legacy replay completion acknowledgement pending");
        }
        let recording_id = record.recording.as_ref().map(|recording| recording.id);
        let board_seq = record.board_seq;
        let (_cont, mut proj) =
            run_step(&self.registry, EngineInput::step(record.cont, StepOp::Read))?;
        // A terminal snapshot must not replay previously delivered events.
        proj.as_snapshot(board_seq);
        for member in room.member_tokens() {
            self.rooms.clear_presence(&member, &room.id).await?;
        }
        self.publish(BusEvent::RoomChanged { room: room.clone() })
            .await?;
        self.publish(BusEvent::MatchStepped(Box::new(StepBroadcast {
            room_id: room.id.clone(),
            match_id: match_id.clone(),
            seat_tokens: seat_tokens(&room)?,
            nonce: ver,
            started: false,
            output: proj.output,
            views: proj.views,
            new_entries: Vec::new(),
            fault_seat: None,
        })))
        .await?;
        self.rooms.complete_finish(&room).await?;
        if let Some(recording_id) = recording_id
            && self
                .matches
                .complete_recording_delivery(&match_id, recording_id, ver)
                .await
                .is_err()
        {
            tracing::warn!("recording delivery acknowledgement pending");
        }
        Ok(())
    }

    // ── internals ────────────────────────────────────────────────────────────

    async fn publish(&self, ev: BusEvent) -> Result<(), LiveError> {
        self.bus.publish(&ev).await?;
        Ok(())
    }

    /// The room, requiring `token` to be a member.
    async fn member_room(&self, token: &str, room_id: &str) -> Result<Room, LiveError> {
        let room = self
            .rooms
            .get_room(room_id)
            .await?
            .ok_or_else(|| LiveError::new(ErrorCode::RoomNotFound, "room not found"))?;
        if room.seat_of(token).is_none() {
            return Err(LiveError::new(
                ErrorCode::NotInRoom,
                "you are not a member of this room",
            ));
        }
        Ok(room)
    }

    /// Both ready → decode + validate both decks, coin-flip first, run `Engine::begin`,
    /// persist, flip the room to `InGame`, and push each seat its own initial view.
    async fn begin(&self, room: Room) -> Result<(), LiveError> {
        let mode = self.matches.recording_mode().await?;
        if mode == crate::RecordingMode::Paused {
            return Err(LiveError::new(
                ErrorCode::ProtectionUnavailable,
                "resource_busy",
            ));
        }
        let recording = if mode == crate::RecordingMode::Recorded {
            let tokens = seat_tokens(&room)?;
            let seats = std::array::from_fn(|index| crate::SeatIdentity {
                token: tokens[index].clone(),
                display_name: room
                    .seats
                    .get(index)
                    .and_then(Option::as_ref)
                    .map(|seat| seat.display_name.clone())
                    .unwrap_or_default(),
            });
            let mut cursor = crate::Recording::new(seats);
            cursor.room_id = Some(room.id.clone());
            Some(cursor)
        } else {
            None
        };
        let frames = if recording.is_some() {
            crate::FrameProjection::Recorded
        } else {
            crate::FrameProjection::PerSeat
        };
        let take_deck = |seat: usize| -> Result<String, LiveError> {
            room.seats
                .get(seat)
                .and_then(|s| s.as_ref())
                .and_then(|s| s.deck_code.clone())
                .ok_or_else(|| LiveError::new(ErrorCode::Internal, "starting room missing a deck"))
        };
        let (code_a, code_b) = (take_deck(0)?, take_deck(1)?);
        let d0 = validate_deck(&self.registry, &code_a)?;
        let d1 = validate_deck(&self.registry, &code_b)?;

        // Server coin flip + shuffle seed, both from one CSPRNG draw (uuid v4 = 122 random
        // bits). The seed is recorded in MatchOrigin, so the match stays replayable.
        let rand = Uuid::new_v4().into_bytes();
        let first: Pid = (rand[15] & 1) as Pid;
        let seed = u64::from_le_bytes([
            rand[0], rand[1], rand[2], rand[3], rand[4], rand[5], rand[6], rand[7],
        ]);

        let (cont, mut proj) = crate::run_step_with(
            &self.registry,
            EngineInput::Begin {
                d0,
                d1,
                first,
                seed,
            },
            frames,
        )?;
        let origin = MatchOrigin {
            deck_a: code_a,
            deck_b: code_b,
            first,
            seed,
            // Online rooms are human-vs-human; the bot opponent is the hotseat
            // path only.
            bot: None,
            // A real match stops at every breeding phase for a manual skip;
            // `advance_record` re-asserts it onto the engine each step.
            manual_breeding_skip: true,
            playground: false,
            // Online access control lives in the WS session (Hello JWT), not here.
            owner: None,
        };
        let rec = crate::record_opening(&self.registry, cont, &mut proj, origin, recording)?;
        let recording_id = rec.recording.as_ref().map(|recording| recording.id);
        let new_entries = rec.log.clone();
        let (match_id, ver) = self.matches.new_match(rec).await?;
        let updated = self
            .rooms
            .mark_in_game(&room.id, &match_id)
            .await?
            .unwrap_or(room);
        self.publish(BusEvent::RoomChanged {
            room: updated.clone(),
        })
        .await?;
        self.publish(BusEvent::MatchStepped(Box::new(StepBroadcast {
            room_id: updated.id.clone(),
            match_id: match_id.clone(),
            seat_tokens: seat_tokens(&updated)?,
            nonce: ver,
            started: true,
            output: proj.output,
            views: proj.views,
            new_entries,
            fault_seat: None,
        })))
        .await?;
        if let Some(recording_id) = recording_id
            && self
                .matches
                .complete_recording_delivery(&match_id, recording_id, ver)
                .await
                .is_err()
        {
            tracing::warn!("recording delivery acknowledgement pending");
        }
        Ok(())
    }

    /// Authorize + apply one engine input, CAS-store, publish per-seat projections.
    async fn step(
        &self,
        token: &str,
        room_id: &str,
        op: StepOp,
        match_nonce: Option<u64>,
    ) -> Result<(), LiveError> {
        let room = self.member_room(token, room_id).await?;
        if room.phase != RoomPhase::InGame {
            return Err(LiveError::new(ErrorCode::MatchNotFound, "no running match"));
        }
        let seat = seat_of(&room, token)?;
        let match_id = room
            .match_id
            .clone()
            .ok_or_else(|| LiveError::new(ErrorCode::MatchNotFound, "the room has no match"))?;
        tracing::Span::current().record("match_id", match_id.as_str());
        let (record, ver) = self
            .matches
            .load_match(&match_id)
            .await?
            .ok_or_else(|| LiveError::new(ErrorCode::MatchNotFound, "match not found"))?;

        if match_nonce.is_some_and(|expected| expected != ver) {
            return Err(LiveError::new(ErrorCode::Conflict, STALE_ANSWER));
        }

        // Authorize against the engine's own projection of the current state: an Answer must
        // come from the decision's chooser; an Act must come from the acting seat and be one
        // of the engine-enumerated legal actions (the server re-derives no rules).
        let (_cont, now) = run_step(
            &self.registry,
            EngineInput::step(record.cont.clone(), StepOp::Read),
        )?;
        match &op {
            StepOp::Resume(_) => {
                let chooser = now.output.decision.as_ref().map(|d| d.chooser);
                if chooser != Some(seat) {
                    return Err(LiveError::new(
                        ErrorCode::NotYourDecision,
                        "no pending decision for your seat",
                    ));
                }
            }
            StepOp::Act(action) => {
                if now.output.decision.is_some() || now.output.to_act != seat {
                    return Err(LiveError::new(ErrorCode::NotYourTurn, "not your turn"));
                }
                if !now.output.legal_actions.contains(action) {
                    return Err(LiveError::new(
                        ErrorCode::IllegalAction,
                        "action is not currently legal",
                    ));
                }
            }
            StepOp::Read => {}
        }

        let had_question = now.output.decision.is_some();
        let prev_log_len = record.log.len();
        let (record, mut proj) = advance_record(&self.registry, record, op)?;
        // An abandoned step arrives as a FACT on the projection, not as an `Err`: the record it
        // comes back with holds the RECOVERED continuation (the action and its answers dropped),
        // and storing that is what lets the seat act again. Take the fault here so the store and
        // the publish below still run, and the notice goes out last.
        let fault = proj.fault.take();
        let new_entries = record.log.get(prev_log_len..).unwrap_or(&[]).to_vec();
        let result = proj.output.result;
        let recording_id = record.recording.as_ref().map(|recording| recording.id);
        // Capture the record for replay materialization before it is moved into the
        // store (only when this step ended the game).
        let finished_record = result.is_some().then(|| record.clone());
        let new_ver = self.matches.store_match(&match_id, record, ver).await?;

        if let (Some(result), Some(rec)) = (result, finished_record) {
            // `mark_finished` is the atomic exactly-once guard — only the node that wins it
            // freezes + persists the replay and pushes the terminal room state.
            if let Some(finished) = self.rooms.mark_finished(&room.id).await? {
                self.persist_finished_replay(&rec, &finished, result).await;
                if rec.recording.is_none()
                    && self
                        .matches
                        .complete_legacy_finalization(&match_id, new_ver)
                        .await
                        .is_err()
                {
                    tracing::warn!("legacy replay completion acknowledgement pending");
                }
                self.publish(BusEvent::RoomChanged { room: finished })
                    .await?;
            }
        }
        // A cancelled question needs a snapshot even when no action committed.
        if fault.is_none() || proj.output.steps_committed > 0 || had_question {
            self.publish(BusEvent::MatchStepped(Box::new(StepBroadcast {
                room_id: room.id.clone(),
                match_id: match_id.clone(),
                seat_tokens: seat_tokens(&room)?,
                nonce: new_ver,
                started: false,
                output: proj.output,
                views: proj.views,
                new_entries,
                fault_seat: fault.is_some().then_some(seat),
            })))
            .await?;
        }
        if let Some(recording_id) = recording_id
            && self
                .matches
                .complete_recording_delivery(&match_id, recording_id, new_ver)
                .await
                .is_err()
        {
            tracing::warn!("recording delivery acknowledgement pending");
        }
        // The failure notice is the acting seat's alone — it answers the input that seat sent,
        // and the opponent has nothing to retry. The WS layer replies on the sending socket.
        match fault {
            Some(f) => {
                tracing::error!(ops_event = "online_step_failed", match_id = %match_id, ?f);
                Err(LiveError::new(ErrorCode::Internal, ENGINE_STEP_FAILED))
            }
            None => Ok(()),
        }
    }
}

/// The seat `token` holds in `room`, as a protocol error if absent.
fn seat_of(room: &Room, token: &str) -> Result<Pid, LiveError> {
    room.seat_of(token)
        .ok_or_else(|| LiveError::new(ErrorCode::NotInRoom, "you are not seated in this room"))
}

/// Seat-indexed member tokens of a fully-seated room.
fn seat_presence(room: &Room, seat: Pid) -> Result<BusEvent, LiveError> {
    // Redis may coalesce a later mutation before returning its complete room snapshot.
    let grace = room.disconnect_grace_secs(seat, epoch_ms());
    Ok(BusEvent::SeatPresence {
        room_id: room.id.clone(),
        revision: room.revision,
        seat_tokens: seat_tokens(room)?,
        seat,
        online: grace.is_none(),
        grace_secs: grace.unwrap_or(0),
    })
}

fn seat_tokens(room: &Room) -> Result<[String; 2], LiveError> {
    match (&room.seats[0], &room.seats[1]) {
        (Some(a), Some(b)) => Ok([a.token.clone(), b.token.clone()]),
        _ => Err(LiveError::new(
            ErrorCode::Internal,
            "match room is missing a seat",
        )),
    }
}

/// Map a store conflict on a room mutation to "the room is locked" (it already started).
fn room_locked(e: StoreError) -> LiveError {
    match e {
        StoreError::Conflict { .. } => LiveError::new(
            ErrorCode::RoomLocked,
            "the room is locked (already starting or started)",
        ),
        other => other.into(),
    }
}

/// Construction legality — the rule itself lives in
/// [`engine_step::construction_violation`] so the api hot-seat create path shares it;
/// this wrapper only maps a violation onto the online protocol's error code. The `registry` is
/// what lets a card print its own copy cap (Deck-copy Rule).
fn check_construction(registry: &Registry, deck: &engine_core::Deck) -> Result<(), LiveError> {
    match construction_violation(registry, deck) {
        Some(msg) => Err(LiveError::new(ErrorCode::DeckIllegal, msg)),
        None => Ok(()),
    }
}

/// Room-password rule: 4-12 ASCII letters/digits.
fn valid_room_password(p: &str) -> bool {
    (4..=12).contains(&p.chars().count()) && p.chars().all(|c| c.is_ascii_alphanumeric())
}

/// Normalize + validate an optional room password: trimmed-empty → `None` (public room),
/// otherwise it must pass [`valid_room_password`].
fn check_room_password(password: Option<&str>) -> Result<Option<&str>, LiveError> {
    match password.map(str::trim).filter(|p| !p.is_empty()) {
        None => Ok(None),
        Some(p) if valid_room_password(p) => Ok(Some(p)),
        Some(_) => Err(LiveError::new(
            ErrorCode::RoomPasswordInvalid,
            "room password must be 4-12 letters or digits",
        )),
    }
}

/// Decode a DCG deck code and require every card to be engine-implemented AND legal under
/// the official restriction list (online play enforces the list — hot-seat only
/// warns, so this gate lives here and NOT in the api hot-seat create path).
#[tracing::instrument(skip_all, name = "deck.validate")]
fn validate_deck(registry: &Registry, code: &str) -> Result<engine_core::Deck, LiveError> {
    let decoded = deck_codec::decode(code)
        .map_err(|e| LiveError::new(ErrorCode::DeckInvalid, e.to_string()))?;
    let deck = to_engine_deck(&decoded);
    check_construction(registry, &deck)?;
    let unsupported = unsupported_cards(registry, &[&deck]);
    if !unsupported.is_empty() {
        return Err(LiveError::new(
            ErrorCode::DeckUnsupported,
            format!(
                "deck contains {} card(s) the engine doesn't support yet: {}",
                unsupported.len(),
                unsupported.join(", ")
            ),
        ));
    }
    let counts =
        registry.rule_number_counts(deck.main.iter().chain(&deck.eggs).map(String::as_str));
    let violations = restriction::check_counts(&counts);
    if !violations.is_empty() {
        return Err(LiveError::restricted(violations));
    }
    Ok(deck)
}

#[cfg(test)]
mod tests {
    //! Drive the whole online handshake + authorization against the in-memory stores + bus —
    //! no Redis, no sockets. These pin the contracts: the room state machine, the
    //! exactly-once begin, deck secrecy of the projections, per-seat delivery payloads, and
    //! out-of-turn rejection.

    use super::*;
    use crate::bus::MemBus;
    use crate::room::MemRoomStore;
    use crate::store::MemStore;
    use engine_core::{DecisionKind, HandView, card_registry};
    use tokio::sync::broadcast::Receiver;

    #[test]
    fn persistent_dependency_fault_uses_the_existing_delivery_marker() {
        let error = LiveError::from(StepError::Faulted(
            engine_core::EngineFault::PersistentReadDidNotSettle { iid: 80 },
        ));
        assert_eq!(error.code, ErrorCode::Internal);
        assert_eq!(error.message, ENGINE_STEP_FAILED);
    }

    /// A small real deck code (engine-known ST1 cards), produced by `deck-codec` itself so the
    /// validate→decode path in `pick_deck`/`begin` runs the genuine codec.
    fn st1_code() -> String {
        // Construction-legal : exactly 50 main cards (ST1-02..ST1-13 x4 +
        // ST1-14 x2), 4 eggs — all engine-known ST1 cards.
        let mut main: Vec<deck_codec::Card> = (2..=13)
            .map(|n| deck_codec::Card {
                number: format!("ST1-{n:02}"),
                count: 4,
                parallel_id: 0,
            })
            .collect();
        main.push(deck_codec::Card {
            number: "ST1-14".into(),
            count: 2,
            parallel_id: 0,
        });
        deck_codec::encode(&deck_codec::Deck {
            name: "T".into(),
            language: "en".into(),
            icon: None,
            digi_eggs: vec![deck_codec::Card {
                number: "ST1-01".into(),
                count: 4,
                parallel_id: 0,
            }],
            deck: main,
            sideboard: vec![],
        })
        .expect("encode test deck")
    }

    fn service() -> (LiveService, Receiver<BusEvent>) {
        service_with(card_registry())
    }

    #[tokio::test]
    async fn a_delayed_terminal_room_notice_keeps_its_retired_binding() {
        struct PausedBus {
            inner: MemBus,
            armed: std::sync::atomic::AtomicBool,
            entered: tokio::sync::Notify,
            release: tokio::sync::Notify,
        }
        #[async_trait::async_trait]
        impl MatchBus for PausedBus {
            async fn publish(&self, event: &BusEvent) -> Result<(), StoreError> {
                if matches!(event, BusEvent::RoomChanged { room } if room.phase == RoomPhase::Finished)
                    && self.armed.swap(false, std::sync::atomic::Ordering::SeqCst)
                {
                    self.entered.notify_one();
                    self.release.notified().await;
                }
                self.inner.publish(event).await
            }
            fn subscribe(&self) -> Receiver<BusEvent> {
                self.inner.subscribe()
            }
            fn subscription(&self) -> tokio::sync::watch::Receiver<crate::SubscriptionState> {
                self.inner.subscription()
            }
        }
        let bus = Arc::new(PausedBus {
            inner: MemBus::new(),
            armed: std::sync::atomic::AtomicBool::new(false),
            entered: tokio::sync::Notify::new(),
            release: tokio::sync::Notify::new(),
        });
        let rooms = Arc::new(MemRoomStore::new());
        let svc = Arc::new(LiveService::new(
            rooms.clone(),
            Arc::new(MemStore::new()),
            bus.clone(),
            Arc::new(card_registry()),
        ));
        let mut rx = bus.subscribe();
        let (old_id, _) = start_game(&svc, &mut rx).await;
        let old_room = svc.get_room(&old_id).await.unwrap().unwrap();
        bus.armed.store(true, std::sync::atomic::Ordering::SeqCst);
        let finisher = {
            let svc = svc.clone();
            let id = old_id.clone();
            tokio::spawn(async move { svc.concede("guest-token", &id).await })
        };
        tokio::time::timeout(std::time::Duration::from_secs(5), bus.entered.notified())
            .await
            .unwrap();
        let (new_id, new_events) = start_game(&svc, &mut rx).await;
        let new_room = svc.get_room(&new_id).await.unwrap().unwrap();
        assert!(
            new_events
                .iter()
                .any(|e| matches!(e, BusEvent::MatchStepped(step) if step.started))
        );
        for token in ["host-token", "guest-token"] {
            assert!(
                new_room.binding_version(token).unwrap() > old_room.binding_version(token).unwrap()
            );
            assert_eq!(svc.rehydrate(token).await.unwrap().unwrap().room.id, new_id);
        }
        bus.release.notify_one();
        finisher.await.unwrap().unwrap();
        let delayed = drain(&mut rx);
        let retired = delayed
            .iter()
            .find_map(|event| match event {
                BusEvent::RoomChanged { room } if room.id == old_id => Some(room),
                _ => None,
            })
            .unwrap();
        assert_eq!(retired.phase, RoomPhase::Finished);
        for token in ["host-token", "guest-token"] {
            assert_eq!(
                retired.view_for(token).unwrap().binding_version,
                old_room.binding_version(token).unwrap().to_string()
            );
            assert_eq!(
                svc.presence_binding(token).await.unwrap().room_id,
                Some(new_id.clone())
            );
            svc.leave_room(token, &old_id).await.unwrap();
            assert_eq!(svc.rehydrate(token).await.unwrap().unwrap().room.id, new_id);
        }
        assert_eq!(
            svc.act("host-token", &old_id, Action::AdvancePhase)
                .await
                .unwrap_err()
                .code,
            ErrorCode::MatchNotFound
        );
        let chooser = svc
            .rehydrate("host-token")
            .await
            .unwrap()
            .unwrap()
            .game
            .unwrap()
            .proj
            .output
            .decision
            .unwrap()
            .chooser;
        let token = if chooser == 0 {
            "host-token"
        } else {
            "guest-token"
        };
        svc.answer(token, &new_id, Answer::Bool(false))
            .await
            .unwrap();
    }

    /// [`service`] on a chosen card pool — the seam the abandoned-step test needs, since no real
    /// card can be made to overflow the engine's chain bound.
    fn service_with(registry: Registry) -> (LiveService, Receiver<BusEvent>) {
        let bus = Arc::new(MemBus::new());
        let rx = bus.subscribe();
        let svc = LiveService::new(
            Arc::new(MemRoomStore::new()),
            Arc::new(MemStore::new()),
            bus,
            Arc::new(registry),
        );
        (svc, rx)
    }

    /// Drain the receiver and return every event seen so far.
    fn drain(rx: &mut Receiver<BusEvent>) -> Vec<BusEvent> {
        let mut out = Vec::new();
        while let Ok(ev) = rx.try_recv() {
            out.push(ev);
        }
        out
    }

    /// Room password — create-side validation, join-side gate, and the
    /// has_password projection (the password itself never appears in a summary).
    #[tokio::test]
    async fn room_password_gates_join_and_projects_only_a_flag() {
        let (svc, mut rx) = service();
        // Invalid formats are refused at create.
        for bad in ["abc", "abcdefghijklm", "pw 1234", "密碼密碼"] {
            let err = svc
                .create_room("host-token", "Host", "locked", Some(bad))
                .await
                .unwrap_err();
            assert_eq!(err.code, ErrorCode::RoomPasswordInvalid, "{bad}");
        }
        // A valid password locks the room.
        let room = svc
            .create_room("host-token", "Host", "locked", Some("Abc123"))
            .await
            .unwrap();
        assert!(room.summary().has_password);
        // Wrong / missing password → RoomPasswordWrong; correct one joins.
        let err = svc
            .join_room("guest-token", "Guest", &room.id, Some("nope42"))
            .await
            .unwrap_err();
        assert_eq!(err.code, ErrorCode::RoomPasswordWrong);
        let err = svc
            .join_room("guest-token", "Guest", &room.id, None)
            .await
            .unwrap_err();
        assert_eq!(err.code, ErrorCode::RoomPasswordWrong);
        svc.join_room("guest-token", "Guest", &room.id, Some("Abc123"))
            .await
            .expect("correct password joins");
        // Public rooms keep joining without a password (regression).
        let open = svc
            .create_room("host2-token", "Host2", "open", None)
            .await
            .unwrap();
        assert!(!open.summary().has_password);
        svc.join_room("guest2-token", "Guest2", &open.id, None)
            .await
            .expect("public join");
        drain(&mut rx);
    }

    /// In-room password management — the host can view (host-only projection),
    /// change, remove, and late-lock; the guest can do none of it; a started room refuses.
    #[tokio::test]
    async fn set_room_password_is_host_only_and_pre_game() {
        let (svc, mut rx) = service();
        let room = svc
            .create_room("host-token", "Host", "locked", Some("Abc123"))
            .await
            .unwrap();
        // The password is echoed to the host's view only.
        let host_view = room.view_for("host-token").expect("host view");
        assert_eq!(host_view.you.room_password.as_deref(), Some("Abc123"));
        svc.join_room("guest-token", "Guest", &room.id, Some("Abc123"))
            .await
            .unwrap();
        let joined = svc.get_room(&room.id).await.unwrap().expect("room");
        assert_eq!(
            joined
                .view_for("guest-token")
                .expect("guest view")
                .you
                .room_password,
            None
        );
        // Guest may not touch the password.
        let err = svc
            .set_room_password("guest-token", &room.id, Some("Hijack99"))
            .await
            .unwrap_err();
        assert_eq!(err.code, ErrorCode::Conflict);
        // Host changes it: the old password stops working, the new one joins... and the
        // change is visible in the host's view.
        svc.set_room_password("host-token", &room.id, Some("Xyz789"))
            .await
            .unwrap();
        let changed = svc.get_room(&room.id).await.unwrap().expect("room");
        assert_eq!(
            changed
                .view_for("host-token")
                .expect("host view")
                .you
                .room_password
                .as_deref(),
            Some("Xyz789")
        );
        // Format rule still applies on change.
        let err = svc
            .set_room_password("host-token", &room.id, Some("ab"))
            .await
            .unwrap_err();
        assert_eq!(err.code, ErrorCode::RoomPasswordInvalid);
        // Host removes it (empty = remove) → the room reads as public again.
        svc.set_room_password("host-token", &room.id, Some("  "))
            .await
            .unwrap();
        assert!(
            !svc.get_room(&room.id)
                .await
                .unwrap()
                .expect("room")
                .summary()
                .has_password
        );
        // Late-lock: a public room can gain a password after creation. New joins are
        // gated, but the seated guest is unaffected (the password only gates join).
        svc.set_room_password("host-token", &room.id, Some("Late001"))
            .await
            .unwrap();
        assert!(
            svc.get_room(&room.id)
                .await
                .unwrap()
                .expect("room")
                .summary()
                .has_password
        );
        drain(&mut rx);
    }

    /// Once the match starts, the password can no longer be changed.
    #[tokio::test]
    async fn set_room_password_refuses_after_start() {
        let (svc, mut rx) = service();
        let (room_id, _) = start_game(&svc, &mut rx).await;
        let err = svc
            .set_room_password("host-token", &room_id, Some("TooLate1"))
            .await
            .unwrap_err();
        assert_eq!(err.code, ErrorCode::RoomLocked);
    }

    /// create → join → both decks → both ready, returning the started room + match events.
    async fn start_game(svc: &LiveService, rx: &mut Receiver<BusEvent>) -> (String, Vec<BusEvent>) {
        let room = svc
            .create_room("host-token", "Host", "test", None)
            .await
            .unwrap();
        svc.join_room("guest-token", "Guest", &room.id, None)
            .await
            .unwrap();
        svc.pick_deck("host-token", &room.id, Some(st1_code()))
            .await
            .unwrap();
        svc.pick_deck("guest-token", &room.id, Some(st1_code()))
            .await
            .unwrap();
        svc.set_ready("host-token", &room.id, true).await.unwrap();
        svc.set_ready("guest-token", &room.id, true).await.unwrap();
        (room.id.clone(), drain(rx))
    }

    #[tokio::test]
    async fn synchronization_waits_for_the_finished_record_verdict() {
        let (service, mut events) = service();
        let (room_id, _) = start_game(&service, &mut events).await;
        let room = service.get_room(&room_id).await.unwrap().unwrap();
        let match_id = room.match_id.unwrap();
        let (_, version) = service
            .matches
            .load_match(&match_id)
            .await
            .unwrap()
            .unwrap();
        service
            .rooms
            .mark_finished(&room_id)
            .await
            .unwrap()
            .unwrap();
        assert!(
            service
                .synchronize("host-token", Some(&room_id))
                .await
                .is_err(),
            "a Finished room alone is not a committed verdict"
        );
        let (mut record, current) = service
            .matches
            .load_match(&match_id)
            .await
            .unwrap()
            .unwrap();
        assert_eq!(version, current);
        record.cont.committed.result = Some(engine_core::GameResult::Win { player: 1 });
        record.cont.in_flight = None;
        record.cont.answers.clear();
        record.cont.pregame = None;
        let committed = service
            .matches
            .store_match(&match_id, record, current)
            .await
            .unwrap();
        let (_, snapshot) = service
            .synchronize("host-token", Some(&room_id))
            .await
            .unwrap();
        let game = snapshot.unwrap().game.unwrap();
        assert_eq!(game.nonce, committed);
        assert_eq!(
            game.proj.output.result,
            Some(engine_core::GameResult::Win { player: 1 })
        );
        assert_eq!(
            service
                .matches
                .load_match(&match_id)
                .await
                .unwrap()
                .unwrap()
                .1,
            committed
        );
        let (_, foreign) = service
            .synchronize("not-a-member", Some(&room_id))
            .await
            .unwrap();
        assert!(foreign.is_none());
    }

    #[tokio::test]
    async fn handshake_starts_exactly_one_match() {
        let (svc, mut rx) = service();
        let (room_id, events) = start_game(&svc, &mut rx).await;

        let started: Vec<_> = events
            .iter()
            .filter_map(|e| match e {
                BusEvent::MatchStepped(step) if step.started => Some(step),
                _ => None,
            })
            .collect();
        assert_eq!(started.len(), 1, "both-ready begins exactly one match");
        let step = started[0];
        assert_eq!(step.seat_tokens[0], "host-token");
        assert_eq!(step.seat_tokens[1], "guest-token");
        assert_eq!(
            step.nonce, 1,
            "initial push carries the fresh store version"
        );
        // The opening pauses on the first player's mulligan; both seats get a view.
        assert!(matches!(
            step.output.decision.as_ref().map(|d| &d.kind),
            Some(DecisionKind::YesNo)
        ));
        assert_eq!(step.views.len(), 2);

        let room = svc.get_room(&room_id).await.unwrap().unwrap();
        assert_eq!(room.phase, RoomPhase::InGame);
        assert!(room.match_id.is_some());
        for token in ["host-token", "guest-token"] {
            assert_eq!(room.view_for(token).unwrap().match_id, room.match_id);
        }
    }

    #[tokio::test]
    async fn room_views_carry_the_display_name_snapshots() {
        // The names shown to players come from the create/join SNAPSHOT, not a
        // token-derived hash. (Revert the propagation in new_room/join → this fails.)
        let (svc, _rx) = service();
        let room = svc
            .create_room("host-token", "Host", "named", None)
            .await
            .unwrap();
        svc.join_room("guest-token", "Guest", &room.id, None)
            .await
            .unwrap();
        let room = svc.rooms.get_room(&room.id).await.unwrap().unwrap();
        let host_view = room.view_for("host-token").unwrap();
        assert_eq!(host_view.you.display_name, "Host");
        assert_eq!(host_view.opponent.unwrap().display_name, "Guest");
        let summary = room.summary();
        assert_eq!(summary.host_name, "Host");
    }

    #[tokio::test]
    async fn room_views_never_leak_the_opponent_deck() {
        let (svc, mut rx) = service();
        let room = svc
            .create_room("host-token", "Host", "secret", None)
            .await
            .unwrap();
        svc.join_room("guest-token", "Guest", &room.id, None)
            .await
            .unwrap();
        svc.pick_deck("host-token", &room.id, Some(st1_code()))
            .await
            .unwrap();
        let room = svc.get_room(&room.id).await.unwrap().unwrap();

        // The guest's projection: it sees only the boolean that the host picked a deck.
        let guest_view = room.view_for("guest-token").unwrap();
        assert!(guest_view.opponent.as_ref().unwrap().deck_chosen);
        assert_eq!(guest_view.you.deck_code, None);
        // Serialize the guest's view and the lobby row: the deck code must appear nowhere.
        let json = serde_json::to_string(&guest_view).unwrap();
        assert!(!json.contains(&st1_code()), "RoomView leaked a deck code");
        let lobby = serde_json::to_string(&room.summary()).unwrap();
        assert!(!lobby.contains(&st1_code()), "RoomSummary leaked a deck");
        // The host still sees its OWN code echoed back.
        let host_view = room.view_for("host-token").unwrap();
        assert_eq!(host_view.you.deck_code, Some(st1_code()));
        drain(&mut rx);
    }

    /// Online play ENFORCES the official restriction list at deck pick — a deck
    /// with a limited card over its copy cap is refused with structured violations.
    /// The construction gate — sizes and per-number copy limits.
    #[test]
    fn construction_gate_rules() {
        fn deck(main: usize, eggs: usize) -> engine_core::Deck {
            engine_core::Deck {
                // Unique fake numbers per slot: sizes are what's under test here.
                main: (0..main).map(|i| format!("X-{i:03}")).collect(),
                eggs: (0..eggs).map(|i| format!("E-{i:03}")).collect(),
            }
        }
        let registry = card_registry();
        let illegal = |d: &engine_core::Deck| check_construction(&registry, d).unwrap_err().code;
        assert_eq!(illegal(&deck(0, 0)), ErrorCode::DeckIllegal);
        assert_eq!(illegal(&deck(49, 4)), ErrorCode::DeckIllegal);
        assert_eq!(illegal(&deck(51, 4)), ErrorCode::DeckIllegal);
        assert_eq!(illegal(&deck(50, 6)), ErrorCode::DeckIllegal);
        assert!(check_construction(&registry, &deck(50, 5)).is_ok());
        assert!(check_construction(&registry, &deck(50, 0)).is_ok());
        // 5 copies of one number inside a 50-card main deck.
        let mut five = deck(45, 0);
        five.main
            .extend(std::iter::repeat_n("X-000".to_string(), 5));
        assert_eq!(illegal(&five), ErrorCode::DeckIllegal);
    }

    /// End-to-end: the user-reported repro — an EMPTY deck code must be refused
    /// at pick time, not start a match.
    #[tokio::test]
    async fn pick_deck_rejects_empty_deck() {
        let (svc, mut rx) = service();
        let room = svc
            .create_room("host-token", "Host", "", None)
            .await
            .unwrap();
        let empty = deck_codec::encode(&deck_codec::Deck {
            name: "New Deck".into(),
            language: "en".into(),
            icon: None,
            digi_eggs: vec![],
            deck: vec![],
            sideboard: vec![],
        })
        .expect("encode empty deck");
        let err = svc
            .pick_deck("host-token", &room.id, Some(empty))
            .await
            .unwrap_err();
        assert_eq!(err.code, ErrorCode::DeckIllegal);
        drain(&mut rx);
    }

    #[tokio::test]
    async fn pick_deck_rejects_restricted_deck_online() {
        let (svc, mut rx) = service();
        let room = svc
            .create_room("host-token", "Host", "", None)
            .await
            .unwrap();
        // st1_code() with 4x ST2-13 Hammer Spark spliced into the main deck (limited to 1).
        let mut deck = deck_codec::decode(&st1_code()).unwrap();
        // Swap, don't append: the deck must stay construction-legal (50 cards) so the
        // restriction gate — not the size gate — is what fires.
        deck.deck.retain(|c| c.number != "ST1-13");
        deck.deck.push(deck_codec::Card {
            number: "ST2-13".into(),
            count: 4,
            parallel_id: 0,
        });
        let code = deck_codec::encode(&deck).unwrap();
        let err = svc
            .pick_deck("host-token", &room.id, Some(code))
            .await
            .unwrap_err();
        assert_eq!(err.code, ErrorCode::DeckRestricted);
        assert_eq!(
            err.violations,
            vec![restriction::Violation::OverLimit {
                number: "ST2-13".into(),
                limit: 1,
                count: 4
            }]
        );
        // A clean deck on the same seat is still accepted (the gate is the list, not the seat).
        svc.pick_deck("host-token", &room.id, Some(st1_code()))
            .await
            .unwrap();
        drain(&mut rx);
    }

    /// Boundary 3 — the Deck-copy Rule raises the §1-4-1-2 comprehensive-rules copy cap
    /// and NOTHING else: it never buys a card off the official restriction list. The two gates are
    /// independent and both must pass, so the STRICTER one wins. Pinned end-to-end (not as a note)
    /// so that a future 50-copy card landing on the list cannot slip through the widened
    /// construction gate — today the widening and the list touch no card in common.
    #[tokio::test]
    async fn deck_copy_rule_does_not_bypass_the_restriction_list() {
        let (svc, mut rx) = service();
        let room = svc
            .create_room("host-token", "Host", "", None)
            .await
            .unwrap();
        // st1_code() minus ST1-12/ST1-13 (8 cards) plus 6x BT6-085 Eosmon — a count only the
        // Deck-copy Rule makes legal — and 2x ST2-13 Hammer Spark, which the list limits to 1.
        let mut decoded = deck_codec::decode(&st1_code()).unwrap();
        decoded
            .deck
            .retain(|c| c.number != "ST1-12" && c.number != "ST1-13");
        let with = |extra: &[(&str, u32)]| {
            let mut d = decoded.clone();
            for (number, count) in extra {
                d.deck.push(deck_codec::Card {
                    number: (*number).into(),
                    count: *count,
                    parallel_id: 0,
                });
            }
            deck_codec::encode(&d).unwrap()
        };
        let err = svc
            .pick_deck(
                "host-token",
                &room.id,
                Some(with(&[("BT6-085", 6), ("ST2-13", 2)])),
            )
            .await
            .unwrap_err();
        assert_eq!(err.code, ErrorCode::DeckRestricted);
        assert_eq!(
            err.violations,
            vec![restriction::Violation::OverLimit {
                number: "ST2-13".into(),
                limit: 1,
                count: 2
            }]
        );
        // Same deck with the limited card swapped for 2 more Eosmon (8 copies of one number) is
        // ACCEPTED — proving the construction gate really did admit the 6/8 copies above, so the
        // rejection came from the restriction list alone.
        svc.pick_deck("host-token", &room.id, Some(with(&[("BT6-085", 8)])))
            .await
            .unwrap();
        drain(&mut rx);
    }

    /// A rejected pick CLEARS the previously accepted deck (and un-readies) —
    /// there is no "old deck silently still in force" state.
    #[tokio::test]
    async fn rejected_pick_clears_previously_accepted_deck() {
        let (svc, mut rx) = service();
        let room = svc
            .create_room("host-token", "Host", "", None)
            .await
            .unwrap();
        svc.pick_deck("host-token", &room.id, Some(st1_code()))
            .await
            .unwrap();
        svc.set_ready("host-token", &room.id, true).await.unwrap();

        let mut deck = deck_codec::decode(&st1_code()).unwrap();
        // Swap, don't append (keep 50 cards — see pick_deck_rejects_restricted_deck_online).
        deck.deck.retain(|c| c.number != "ST1-14");
        deck.deck.push(deck_codec::Card {
            number: "ST1-14".into(),
            count: 1,
            parallel_id: 0,
        });
        deck.deck.push(deck_codec::Card {
            number: "BT5-109".into(),
            count: 1,
            parallel_id: 0,
        });
        let code = deck_codec::encode(&deck).unwrap();
        let err = svc
            .pick_deck("host-token", &room.id, Some(code))
            .await
            .unwrap_err();
        assert_eq!(err.code, ErrorCode::DeckRestricted);

        let r = svc.get_room(&room.id).await.unwrap().unwrap();
        let seat = r.seats[0].as_ref().unwrap();
        assert!(
            seat.deck_code.is_none(),
            "rejected pick clears the seat's deck"
        );
        assert!(!seat.ready, "clearing the deck re-arms ready");
        // Ready is now impossible until a valid deck is picked again.
        let err = svc
            .set_ready("host-token", &room.id, true)
            .await
            .unwrap_err();
        assert_eq!(err.code, ErrorCode::RoomLocked);
        drain(&mut rx);
    }

    #[tokio::test]
    async fn ready_requires_a_deck_and_deck_change_rearms() {
        let (svc, mut rx) = service();
        let room = svc
            .create_room("host-token", "Host", "", None)
            .await
            .unwrap();
        svc.join_room("guest-token", "Guest", &room.id, None)
            .await
            .unwrap();
        // Ready without a deck is rejected.
        let err = svc
            .set_ready("host-token", &room.id, true)
            .await
            .unwrap_err();
        assert_eq!(err.code, ErrorCode::RoomLocked);
        // Pick → ready → re-pick clears ready (the handshake re-arms).
        svc.pick_deck("host-token", &room.id, Some(st1_code()))
            .await
            .unwrap();
        svc.set_ready("host-token", &room.id, true).await.unwrap();
        svc.pick_deck("host-token", &room.id, Some(st1_code()))
            .await
            .unwrap();
        let r = svc.get_room(&room.id).await.unwrap().unwrap();
        assert!(!r.seats[0].as_ref().unwrap().ready, "re-pick re-arms ready");
        drain(&mut rx);
    }

    #[tokio::test]
    async fn join_rejections_and_leave_closes() {
        let (svc, mut rx) = service();
        let room = svc
            .create_room("host-token", "Host", "x", None)
            .await
            .unwrap();
        // The host can't take its own guest seat (one identity, one seat).
        let err = svc
            .join_room("host-token", "Guest", &room.id, None)
            .await
            .unwrap_err();
        assert_eq!(err.code, ErrorCode::RoomFull);
        svc.join_room("guest-token", "Guest", &room.id, None)
            .await
            .unwrap();
        // A third player can't take a seat.
        let err = svc
            .join_room("third-token", "Guest", &room.id, None)
            .await
            .unwrap_err();
        assert_eq!(err.code, ErrorCode::RoomFull);
        // A member leaving pre-game closes the room (and tells everyone).
        svc.leave_room("guest-token", &room.id).await.unwrap();
        let room = svc.get_room(&room.id).await.unwrap().unwrap();
        assert_eq!(room.phase, RoomPhase::Closed);
        assert!(
            drain(&mut rx)
                .iter()
                .any(|e| matches!(e, BusEvent::RoomClosed { .. }))
        );
        // Non-members can't mutate someone else's room.
        let err = svc
            .pick_deck("stranger", &room.id, Some(st1_code()))
            .await
            .unwrap_err();
        assert_eq!(err.code, ErrorCode::NotInRoom);
    }

    #[tokio::test]
    async fn leave_after_start_never_closes_a_live_game() {
        // Service path: an in-game leave is a no-op (pre-checked phase).
        let (svc, mut rx) = service();
        let (room_id, _) = start_game(&svc, &mut rx).await;
        svc.leave_room("guest-token", &room_id).await.unwrap();
        let room = svc.get_room(&room_id).await.unwrap().unwrap();
        assert_eq!(
            room.phase,
            RoomPhase::InGame,
            "the live game survives a leave"
        );

        // The TOCTOU guard proper: a racing leave that already PASSED the service's stale
        // phase check ends up calling the store directly — the store's own atomic pre-game
        // guard must refuse to close a started room. (Revert close_room's phase guard in
        // MemRoomStore → this fails.)
        let refused = svc.rooms.close_room(&room_id).await.unwrap();
        assert!(refused.is_none(), "the store refuses to close a live game");
        let room = svc.get_room(&room_id).await.unwrap().unwrap();
        assert_eq!(room.phase, RoomPhase::InGame);
        assert!(
            !drain(&mut rx)
                .iter()
                .any(|e| matches!(e, BusEvent::RoomClosed { .. })),
            "no RoomClosed for an in-game leave"
        );
    }

    #[tokio::test]
    async fn failed_begin_reopens_the_room_for_another_try() {
        // A deck that passes pick-time validation can still fail at the begin gate (here:
        // planted directly in the store, bypassing pick_deck). The room must come back to
        // Selecting with ready flags cleared — never wedged in Starting. (Revert the
        // reopen_selecting recovery in set_ready → this fails.)
        let (svc, mut rx) = service();
        let room = svc
            .create_room("host-token", "Host", "x", None)
            .await
            .unwrap();
        svc.join_room("guest-token", "Guest", &room.id, None)
            .await
            .unwrap();
        svc.pick_deck("host-token", &room.id, Some(st1_code()))
            .await
            .unwrap();
        // Plant an undecodable deck for the guest straight into the store.
        svc.rooms
            .set_deck(&room.id, 1, Some("not-a-deck-code".into()))
            .await
            .unwrap();
        svc.set_ready("host-token", &room.id, true).await.unwrap();
        let err = svc
            .set_ready("guest-token", &room.id, true)
            .await
            .unwrap_err();
        assert_eq!(
            err.code,
            ErrorCode::DeckInvalid,
            "begin surfaced the bad deck"
        );
        let r = svc.get_room(&room.id).await.unwrap().unwrap();
        assert_eq!(r.phase, RoomPhase::Selecting, "room reopened, not wedged");
        assert!(
            r.seats.iter().flatten().all(|s| !s.ready),
            "ready flags re-armed"
        );
        drain(&mut rx);
    }

    #[tokio::test]
    async fn rehydrate_restores_room_and_match_for_a_reconnecting_token() {
        // Pre-game: presence → the room view. In-game: presence → a full per-seat snapshot
        // (current projection + whole log + the store version as nonce).
        let (svc, mut rx) = service();
        let room = svc
            .create_room("host-token", "Host", "x", None)
            .await
            .unwrap();
        let re = svc.rehydrate("host-token").await.unwrap().unwrap();
        assert_eq!(re.room.id, room.id);
        assert!(re.game.is_none(), "no match yet");
        // An unknown token has nowhere to go.
        assert!(svc.rehydrate("nobody").await.unwrap().is_none());

        svc.join_room("guest-token", "Guest", &room.id, None)
            .await
            .unwrap();
        svc.pick_deck("host-token", &room.id, Some(st1_code()))
            .await
            .unwrap();
        svc.pick_deck("guest-token", &room.id, Some(st1_code()))
            .await
            .unwrap();
        svc.set_ready("host-token", &room.id, true).await.unwrap();
        svc.set_ready("guest-token", &room.id, true).await.unwrap();
        drain(&mut rx);

        // Mid-game reconnect for the GUEST: its own seat's masked snapshot.
        let re = svc.rehydrate("guest-token").await.unwrap().unwrap();
        let game = re.game.expect("a running match snapshot");
        assert_eq!(game.seat, 1);
        assert_eq!(game.nonce, 1, "nonce = current store version");
        // Own hand visible, opponent's count-only — the snapshot is per-seat masked.
        assert!(matches!(
            game.proj.views[1].view.players[1].hand,
            HandView::Owned(_)
        ));
        assert!(matches!(
            game.proj.views[1].view.players[0].hand,
            HandView::Hidden { .. }
        ));
    }

    #[tokio::test]
    async fn presence_notices_and_views_describe_the_returned_snapshot() {
        let (svc, mut rx) = service();
        let (room_id, _) = start_game(&svc, &mut rx).await;
        let offline = svc
            .rooms
            .mark_disconnected(&room_id, 1, epoch_ms() + 60_000)
            .await
            .unwrap()
            .unwrap();
        let back = svc
            .rooms
            .clear_disconnected(&room_id, 1)
            .await
            .unwrap()
            .unwrap();
        assert!(back.revision > offline.revision);
        // A Redis mutation may return the later snapshot after its own Lua write.
        for snapshot in [&back, &offline] {
            let BusEvent::SeatPresence {
                online,
                revision,
                grace_secs,
                ..
            } = seat_presence(snapshot, 1).unwrap()
            else {
                panic!("presence event")
            };
            assert_eq!(revision, snapshot.revision);
            assert_eq!(online, snapshot.dc_deadlines[1].is_none());
            let view = snapshot.view_for("host-token").unwrap();
            let projected = view.opponent.unwrap().grace_secs;
            if online {
                assert_eq!(grace_secs, 0);
                assert_eq!(projected, None);
            } else {
                assert!((1..=60).contains(&grace_secs));
                assert!(projected.is_some_and(|secs| (1..=60).contains(&secs)));
            }
        }
        assert_eq!(offline.disconnect_grace_secs(1, u64::MAX), Some(0));
    }

    #[tokio::test]
    async fn disconnect_grace_forfeits_and_reconnect_cancels() {
        // Disconnect arms the deadline + tells the opponent; reconnect clears it; a deadline
        // left to expire is claimed by the reaper EXACTLY once, the present seat wins, and
        // the terminal match version rejects any earlier pending action.
        let (svc, mut rx) = service();
        let (room_id, _) = start_game(&svc, &mut rx).await;

        // Guest drops: deadline armed, opponent notified.
        svc.handle_disconnect("guest-token", &room_id)
            .await
            .unwrap();
        let room = svc.get_room(&room_id).await.unwrap().unwrap();
        let deadline = room.dc_deadlines[1].expect("guest deadline armed");
        assert!(drain(&mut rx).iter().any(|e| matches!(
            e,
            BusEvent::SeatPresence {
                seat: 1,
                online: false,
                ..
            }
        )));

        // Reconnect within the grace: deadline cleared, opponent told it's back.
        svc.rehydrate("guest-token").await.unwrap().unwrap();
        let room = svc.get_room(&room_id).await.unwrap().unwrap();
        assert!(room.dc_deadlines[1].is_none(), "reconnect cleared the mark");
        assert!(drain(&mut rx).iter().any(|e| matches!(
            e,
            BusEvent::SeatPresence {
                seat: 1,
                online: true,
                ..
            }
        )));
        // Nothing is due — the reaper claims nothing.
        assert_eq!(svc.forfeit_due(deadline + 1).await.unwrap(), 0);

        // Drop again and let the grace expire: the reaper forfeits — host wins.
        svc.handle_disconnect("guest-token", &room_id)
            .await
            .unwrap();
        let room = svc.get_room(&room_id).await.unwrap().unwrap();
        let deadline = room.dc_deadlines[1].unwrap();
        assert_eq!(svc.forfeit_due(deadline + 1).await.unwrap(), 1);
        assert_eq!(
            svc.forfeit_due(deadline + 2).await.unwrap(),
            0,
            "a forfeit is claimed exactly once"
        );
        let room = svc.get_room(&room_id).await.unwrap().unwrap();
        assert_eq!(room.phase, RoomPhase::Finished);

        // The terminal push and authoritative board carry the same verdict.
        let evs = drain(&mut rx);
        let won = evs.iter().any(|e| {
            matches!(
                e,
                BusEvent::MatchStepped(step) if step.output.winner() == Some(0) && !step.started
            )
        });
        assert!(won, "host (seat 0) wins the forfeit push");
        let match_id = room.match_id.unwrap();
        let (rec, _) = svc.matches.load_match(&match_id).await.unwrap().unwrap();
        assert_eq!(
            rec.cont.committed.winner(),
            Some(0),
            "forfeit commits a terminal version without running effects"
        );
    }

    #[derive(Default)]
    struct PausedStore {
        inner: MemStore,
        pause: std::sync::atomic::AtomicU8,
        entered: tokio::sync::Notify,
        release: tokio::sync::Notify,
    }

    #[async_trait::async_trait]
    impl MatchStore for PausedStore {
        async fn new_match(&self, record: MatchRecord) -> Result<(String, u64), StoreError> {
            self.inner.new_match(record).await
        }
        async fn load_match(&self, id: &str) -> Result<Option<(MatchRecord, u64)>, StoreError> {
            self.inner.load_match(id).await
        }
        async fn store_match(
            &self,
            id: &str,
            record: MatchRecord,
            version: u64,
        ) -> Result<u64, StoreError> {
            let kind = if record.cont.committed.result.is_some() {
                2
            } else {
                1
            };
            if self
                .pause
                .compare_exchange(
                    kind,
                    0,
                    std::sync::atomic::Ordering::SeqCst,
                    std::sync::atomic::Ordering::SeqCst,
                )
                .is_ok()
            {
                self.entered.notify_one();
                self.release.notified().await;
            }
            let version = self.inner.store_match(id, record, version).await?;
            if kind == 1
                && self
                    .pause
                    .compare_exchange(
                        3,
                        0,
                        std::sync::atomic::Ordering::SeqCst,
                        std::sync::atomic::Ordering::SeqCst,
                    )
                    .is_ok()
            {
                self.entered.notify_one();
                self.release.notified().await;
            }
            Ok(version)
        }
    }

    #[tokio::test]
    async fn forfeits_arbitrate_with_pending_actions_and_reject_late_inputs() {
        // Pause 1: before action CAS, 2: before terminal CAS, 3: after action CAS.
        for (timeout, pause) in [(false, 1), (true, 1), (false, 2), (false, 3)] {
            let pause_terminal = pause == 2;
            let action_committed = pause == 3;
            let bus = Arc::new(MemBus::new());
            let mut rx = bus.subscribe();
            let store = Arc::new(PausedStore::default());
            let sink = Arc::new(CountingSink::default());
            let svc = Arc::new(
                LiveService::new(
                    Arc::new(MemRoomStore::new()),
                    store.clone(),
                    bus,
                    Arc::new(card_registry()),
                )
                .with_replay_sink(sink.clone()),
            );
            let (room_id, _) = start_game(&svc, &mut rx).await;
            let match_id = svc
                .get_room(&room_id)
                .await
                .unwrap()
                .unwrap()
                .match_id
                .unwrap();
            loop {
                let (record, _) = store.load_match(&match_id).await.unwrap().unwrap();
                let (_, projection) =
                    run_step(&svc.registry, EngineInput::step(record.cont, StepOp::Read)).unwrap();
                let Some(decision) = projection.output.decision else {
                    break;
                };
                let answer = match decision.kind {
                    DecisionKind::YesNo => Answer::Bool(false),
                    DecisionKind::ChooseMode { .. } => Answer::Number(0),
                    other => panic!("unexpected opening decision: {other:?}"),
                };
                let token = if decision.chooser == 0 {
                    "host-token"
                } else {
                    "guest-token"
                };
                svc.answer(token, &room_id, answer).await.unwrap();
            }
            let (record, version) = store.load_match(&match_id).await.unwrap().unwrap();
            let (_, projection) = run_step(
                &svc.registry,
                EngineInput::step(record.cont.clone(), StepOp::Read),
            )
            .unwrap();
            let actor = projection.output.to_act;
            let action = projection.output.legal_actions.first().unwrap().clone();
            let token = if actor == 0 {
                "host-token"
            } else {
                "guest-token"
            };
            let (advanced, _) =
                advance_record(&svc.registry, record, StepOp::Act(action.clone())).unwrap();
            assert!(advanced.cont.committed.result.is_none());
            let deadline = if timeout {
                svc.handle_disconnect("guest-token", &room_id)
                    .await
                    .unwrap();
                svc.get_room(&room_id).await.unwrap().unwrap().dc_deadlines[1].unwrap()
            } else {
                0
            };
            drain(&mut rx);
            store
                .pause
                .store(pause, std::sync::atomic::Ordering::SeqCst);
            let task_svc = svc.clone();
            let task_room = room_id.clone();
            let task_action = action.clone();
            let task = tokio::spawn(async move {
                if pause_terminal {
                    task_svc.concede("guest-token", &task_room).await
                } else {
                    task_svc.act(token, &task_room, task_action).await
                }
            });
            tokio::time::timeout(std::time::Duration::from_secs(5), store.entered.notified())
                .await
                .unwrap();
            if pause_terminal {
                // An input authorized before the room claim wins the match CAS first.
                store
                    .store_match(&match_id, advanced.clone(), version)
                    .await
                    .unwrap();
            } else if timeout {
                assert_eq!(svc.forfeit_due(deadline).await.unwrap(), 1);
            } else {
                svc.concede("guest-token", &room_id).await.unwrap();
            }
            store.release.notify_one();
            let result = tokio::time::timeout(std::time::Duration::from_secs(5), task)
                .await
                .unwrap()
                .unwrap();
            if pause_terminal || action_committed {
                result.unwrap();
            } else {
                assert_eq!(result.unwrap_err().code, ErrorCode::Conflict);
            }
            let (terminal, terminal_version) = store.load_match(&match_id).await.unwrap().unwrap();
            let expected = Some(engine_core::GameResult::Win { player: 0 });
            assert_eq!(terminal.cont.committed.result, expected);
            assert_eq!(
                terminal_version,
                version
                    + if pause_terminal || action_committed {
                        2
                    } else {
                        1
                    }
            );
            if pause_terminal || action_committed {
                assert_eq!(
                    serde_json::to_value(&terminal.inputs).unwrap(),
                    serde_json::to_value(&advanced.inputs).unwrap()
                );
                assert_eq!(
                    serde_json::to_value(&terminal.log).unwrap(),
                    serde_json::to_value(&advanced.log).unwrap()
                );
            }
            let events = drain(&mut rx);
            let steps: Vec<_> = events
                .iter()
                .filter_map(|e| {
                    if let BusEvent::MatchStepped(step) = e {
                        Some(step)
                    } else {
                        None
                    }
                })
                .collect();
            assert_eq!(steps.len(), if action_committed { 2 } else { 1 });
            if action_committed {
                assert_eq!(steps[1].nonce, terminal_version - 1);
                assert_eq!(steps[1].output.result, None);
                assert!(!steps[1].new_entries.is_empty());
            }
            assert_eq!(steps[0].nonce, terminal_version);
            assert_eq!(steps[0].output.result, expected);
            for seat in [0, 1] {
                assert_eq!(steps[0].views[seat].view.result, expected);
            }
            assert!(steps[0].new_entries.is_empty());
            assert!(steps[0].output.events.is_empty());
            assert!(steps[0].output.decision.is_none());
            assert!(steps[0].output.legal_actions.is_empty());
            assert_eq!(sink.count(), 1);
            let frozen = serde_json::to_value(&terminal).unwrap();
            for op in [
                StepOp::Act(action),
                StepOp::Resume(Answer::Bool(false)),
                StepOp::Read,
            ] {
                assert_eq!(
                    svc.step(token, &room_id, op, None).await.unwrap_err().code,
                    ErrorCode::MatchNotFound
                );
            }
            let (unchanged, unchanged_version) =
                store.load_match(&match_id).await.unwrap().unwrap();
            assert_eq!(serde_json::to_value(unchanged).unwrap(), frozen);
            assert_eq!(unchanged_version, terminal_version);
            assert!(drain(&mut rx).is_empty());
            assert_eq!(sink.count(), 1);
        }
    }

    #[tokio::test]
    async fn finish_is_exactly_once_across_racing_paths() {
        // The store's atomic InGame→Finished guard: whoever finishes second (a concede
        // racing the engine-winner step, or the reaper) gets None and must not publish a
        // second terminal state. (Revert the mark_finished phase guard → this fails.)
        let (svc, mut rx) = service();
        let (room_id, _) = start_game(&svc, &mut rx).await;
        let first = svc.rooms.mark_finished(&room_id).await.unwrap();
        assert!(first.is_some(), "the first finisher wins the transition");
        let second = svc.rooms.mark_finished(&room_id).await.unwrap();
        assert!(second.is_none(), "the second finisher must do nothing");
        drain(&mut rx);
    }

    #[tokio::test]
    async fn concede_ends_the_match_for_the_opponent() {
        let (svc, mut rx) = service();
        let (room_id, _) = start_game(&svc, &mut rx).await;
        svc.concede("host-token", &room_id).await.unwrap();
        let room = svc.get_room(&room_id).await.unwrap().unwrap();
        assert_eq!(room.phase, RoomPhase::Finished);
        assert!(drain(&mut rx).iter().any(|e| matches!(
            e,
            BusEvent::MatchStepped(step) if step.output.winner() == Some(1)
        )));
        // The finished room no longer rehydrates anyone.
        assert!(svc.rehydrate("host-token").await.unwrap().is_none());
    }

    #[tokio::test]
    async fn a_terminal_verdict_discards_pending_private_history() {
        for disconnected in [false, true] {
            let (svc, mut rx) = service();
            let (room_id, _) = start_game(&svc, &mut rx).await;
            let room = svc.get_room(&room_id).await.unwrap().unwrap();
            let match_id = room.match_id.unwrap();
            let (_, version) = svc.matches.load_match(&match_id).await.unwrap().unwrap();
            let scenario = serde_json::from_value(serde_json::json!({
                "memory": 10, "players": [{"hand": ["BT1-087"], "security": ["ST2-03", "ST1-03"]}, {}]
            })).unwrap();
            let record = crate::scenario_record(&svc.registry, &scenario).unwrap();
            let (record, paused) = advance_record(
                &svc.registry,
                record,
                StepOp::Act(Action::PlayFromHand { player: 0, idx: 0 }),
            )
            .unwrap();
            assert!(!paused.output.in_flight_events.is_empty());
            svc.matches
                .store_match(&match_id, record, version)
                .await
                .unwrap();
            drain(&mut rx);
            if disconnected {
                svc.handle_disconnect("host-token", &room_id).await.unwrap();
                let deadline =
                    svc.get_room(&room_id).await.unwrap().unwrap().dc_deadlines[0].unwrap();
                assert_eq!(svc.forfeit_due(deadline).await.unwrap(), 1);
            } else {
                svc.concede("host-token", &room_id).await.unwrap();
            }
            let terminal = drain(&mut rx)
                .into_iter()
                .find_map(|event| match event {
                    BusEvent::MatchStepped(step) => Some(step),
                    _ => None,
                })
                .unwrap();
            assert_eq!(terminal.output.winner(), Some(1));
            assert!(terminal.output.decision.is_none());
            assert!(terminal.output.events.is_empty());
            assert!(terminal.output.in_flight_events.is_empty());
        }
    }

    #[tokio::test]
    async fn a_restored_draw_finishes_once_and_survives_late_forfeits() {
        #[derive(Default)]
        struct ResultSink(std::sync::Mutex<Vec<engine_core::GameResult>>);
        #[async_trait::async_trait]
        impl ReplaySink for ResultSink {
            async fn persist(&self, finished: FinishedReplay) {
                assert!(finished.replay.is_watchable());
                self.0.lock().unwrap().push(finished.replay.result.unwrap());
            }
        }
        for path in ["read", "concede", "timeout"] {
            let bus = Arc::new(MemBus::new());
            let mut rx = bus.subscribe();
            let sink = Arc::new(ResultSink::default());
            let svc = LiveService::new(
                Arc::new(MemRoomStore::new()),
                Arc::new(MemStore::new()),
                bus,
                Arc::new(card_registry()),
            )
            .with_replay_sink(sink.clone());
            let (room_id, _) = start_game(&svc, &mut rx).await;
            let room = svc.get_room(&room_id).await.unwrap().unwrap();
            let match_id = room.match_id.unwrap();
            loop {
                let (record, _) = svc.matches.load_match(&match_id).await.unwrap().unwrap();
                if record.cont.pregame.is_none() {
                    break;
                }
                let (_, projection) =
                    run_step(&svc.registry, EngineInput::step(record.cont, StepOp::Read)).unwrap();
                let chooser = projection.output.decision.unwrap().chooser;
                let token = if chooser == 0 {
                    "host-token"
                } else {
                    "guest-token"
                };
                svc.step(token, &room_id, StepOp::Resume(Answer::Bool(false)), None)
                    .await
                    .unwrap();
            }
            let (mut record, version) = svc.matches.load_match(&match_id).await.unwrap().unwrap();
            assert!(!record.log.is_empty());
            record.cont.committed.result = Some(engine_core::GameResult::Draw);
            record.cont.in_flight = None;
            record.cont.answers.clear();
            svc.matches
                .store_match(&match_id, record, version)
                .await
                .unwrap();
            drain(&mut rx);
            match path {
                "read" => svc
                    .step("host-token", &room_id, StepOp::Read, None)
                    .await
                    .unwrap(),
                "concede" => svc.concede("host-token", &room_id).await.unwrap(),
                _ => {
                    svc.handle_disconnect("host-token", &room_id).await.unwrap();
                    let deadline =
                        svc.get_room(&room_id).await.unwrap().unwrap().dc_deadlines[0].unwrap();
                    assert_eq!(svc.forfeit_due(deadline).await.unwrap(), 1);
                }
            }
            let events = drain(&mut rx);
            assert_eq!(events.iter().filter(|e| matches!(e, BusEvent::RoomChanged { room } if room.phase == RoomPhase::Finished)).count(), 1);
            let terminal = events
                .into_iter()
                .find_map(|e| match e {
                    BusEvent::MatchStepped(s) => Some(s),
                    _ => None,
                })
                .unwrap();
            assert_eq!(terminal.output.result, Some(engine_core::GameResult::Draw));
            assert_eq!(terminal.output.winner(), None);
            for seat in [0, 1] {
                assert_eq!(
                    terminal.views[seat].view.result,
                    Some(engine_core::GameResult::Draw)
                );
                assert!(terminal.output.actions_for_seat(seat).0.is_empty());
            }
            assert_eq!(
                svc.get_room(&room_id).await.unwrap().unwrap().phase,
                RoomPhase::Finished
            );
            assert!(svc.rehydrate("host-token").await.unwrap().is_none());
            assert!(svc.concede("host-token", &room_id).await.is_err());
            assert_eq!(svc.forfeit_due(u64::MAX).await.unwrap(), 0);
            assert_eq!(*sink.0.lock().unwrap(), vec![engine_core::GameResult::Draw]);
        }
    }

    /// A `ReplaySink` that only records whether it was asked to persist anything.
    #[derive(Default)]
    struct CountingSink {
        persisted: std::sync::atomic::AtomicUsize,
    }

    impl CountingSink {
        fn count(&self) -> usize {
            self.persisted.load(std::sync::atomic::Ordering::Relaxed)
        }
    }

    #[async_trait::async_trait]
    impl ReplaySink for CountingSink {
        async fn persist(&self, _finished: FinishedReplay) {
            self.persisted
                .fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        }
    }

    /// Conceding while the §5-2 opening is still in flight (both seats sit on the
    /// mulligan) has nothing to play back — the tape is empty, so materialization yields zero
    /// frames. Persisting that leaves a permanent row the viewer can only render as an error and
    /// which pollutes the owner's replay list. Remove the `frames.is_empty()` guard in
    /// `persist_finished_replay` → the sink is called → this fails.
    #[tokio::test]
    async fn a_pre_start_concede_persists_no_replay() {
        let bus = Arc::new(MemBus::new());
        let mut rx = bus.subscribe();
        let sink = Arc::new(CountingSink::default());
        let svc = LiveService::new(
            Arc::new(MemRoomStore::new()),
            Arc::new(MemStore::new()),
            bus,
            Arc::new(card_registry()),
        )
        .with_replay_sink(sink.clone());
        // `start_game` drains the bus itself, so read the handshake's events from its return.
        let (room_id, handshake) = start_game(&svc, &mut rx).await;
        // Precondition: the match is live but its opening has NOT committed (the mulligan is the
        // pending decision), so there is no board and no tape yet.
        let stepped = handshake
            .into_iter()
            .filter_map(|e| match e {
                BusEvent::MatchStepped(s) => Some(s),
                _ => None,
            })
            .next_back()
            .expect("the handshake must have pushed the opening step");
        assert!(
            !stepped.output.opening_committed,
            "precondition: the opening must still be in flight"
        );

        svc.concede("host-token", &room_id).await.unwrap();
        assert_eq!(
            svc.get_room(&room_id).await.unwrap().unwrap().phase,
            RoomPhase::Finished,
            "the concede must still end the room"
        );
        assert_eq!(sink.count(), 0, "a frameless replay must not be persisted");
    }

    /// The control for the test above: a match that DID commit its opening still persists its
    /// replay on a concede, so the empty-frame guard can't be over-broad.
    #[tokio::test]
    async fn a_concede_after_the_opening_persists_its_replay() {
        let bus = Arc::new(MemBus::new());
        let mut rx = bus.subscribe();
        let sink = Arc::new(CountingSink::default());
        let svc = LiveService::new(
            Arc::new(MemRoomStore::new()),
            Arc::new(MemStore::new()),
            bus,
            Arc::new(card_registry()),
        )
        .with_replay_sink(sink.clone());
        let (room_id, handshake) = start_game(&svc, &mut rx).await;
        let last_step = |events: Vec<BusEvent>| {
            events
                .into_iter()
                .filter_map(|e| match e {
                    BusEvent::MatchStepped(s) => Some(s),
                    _ => None,
                })
                .next_back()
        };
        // Decline the mulligan for whichever seat is being asked — `begin` coin-flips the first
        // player (`service.rs`: `rand[15] & 1`), so a hard-coded seat order is a flaky test.
        let mut latest = last_step(handshake).expect("the handshake pushes the opening step");
        for _ in 0..4 {
            if latest.output.opening_committed {
                break;
            }
            let token = if latest.output.to_act == 0 {
                "host-token"
            } else {
                "guest-token"
            };
            svc.step(token, &room_id, StepOp::Resume(Answer::Bool(false)), None)
                .await
                .unwrap();
            latest = last_step(drain(&mut rx)).expect("each answer pushes a step");
        }
        assert!(
            latest.output.opening_committed,
            "precondition: the opening must have committed"
        );

        svc.concede("host-token", &room_id).await.unwrap();
        assert_eq!(sink.count(), 1, "a playable match must persist its replay");
    }

    #[tokio::test]
    async fn stale_answer_does_not_apply_to_a_newer_version_of_a_legal_decision() {
        let (svc, mut rx) = service();
        let (room_id, _) = start_game(&svc, &mut rx).await;
        let match_id = svc
            .get_room(&room_id)
            .await
            .unwrap()
            .unwrap()
            .match_id
            .unwrap();
        let (record, old) = svc.matches.load_match(&match_id).await.unwrap().unwrap();
        let (_, projection) = run_step(
            &svc.registry,
            EngineInput::step(record.cont.clone(), StepOp::Read),
        )
        .unwrap();
        let token = if projection.output.to_act == 0 {
            "host-token"
        } else {
            "guest-token"
        };
        // A newer match version still accepts matching answer shapes from this seat.
        let current = svc
            .matches
            .store_match(&match_id, record, old)
            .await
            .unwrap();
        drain(&mut rx);
        let error = svc
            .answer_at_revision(token, &room_id, Answer::Bool(false), Some(old))
            .await
            .unwrap_err();
        assert_eq!(error.code, ErrorCode::Conflict);
        assert_eq!(
            svc.matches.load_match(&match_id).await.unwrap().unwrap().1,
            current
        );
        assert!(drain(&mut rx).is_empty());
        svc.answer_at_revision(token, &room_id, Answer::Bool(false), Some(current))
            .await
            .unwrap();
    }

    #[tokio::test]
    async fn out_of_turn_inputs_are_rejected() {
        let (svc, mut rx) = service();
        let (room_id, _) = start_game(&svc, &mut rx).await;

        // The opening pauses on the FIRST player's mulligan. Identify the chooser seat and
        // have the OTHER token try to answer — must be rejected.
        let room = svc.get_room(&room_id).await.unwrap().unwrap();
        let started = svc.get_room(&room_id).await.unwrap().unwrap();
        let match_id = started.match_id.clone().unwrap();
        let (rec, _) = svc.matches.load_match(&match_id).await.unwrap().unwrap();
        let (_c, now) = run_step(
            &svc.registry,
            EngineInput::step(rec.cont.clone(), StepOp::Read),
        )
        .unwrap();
        let chooser = now.output.decision.unwrap().chooser;
        let wrong_token = if chooser == 0 {
            "guest-token"
        } else {
            "host-token"
        };
        let right_token = if chooser == 0 {
            "host-token"
        } else {
            "guest-token"
        };

        let err = svc
            .answer(wrong_token, &room.id, Answer::Bool(false))
            .await
            .unwrap_err();
        assert_eq!(err.code, ErrorCode::NotYourDecision);

        // A top-level Act while a decision is pending is rejected even for the chooser.
        let err = svc
            .act(right_token, &room.id, Action::Pass)
            .await
            .unwrap_err();
        assert_eq!(err.code, ErrorCode::NotYourTurn);

        // The rightful chooser CAN answer, and the step is published with a bumped nonce.
        svc.answer(right_token, &room.id, Answer::Bool(false))
            .await
            .unwrap();
        let evs = drain(&mut rx);
        assert!(evs.iter().any(
            |e| matches!(e, BusEvent::MatchStepped(step) if step.nonce == 2 && !step.started)
        ));
    }

    /// Put the running match on a hand-built board so a synthetic faulting card can be reached
    /// through the real online path (authorization, store, publish all untouched). Returns the
    /// match id and the store version the swap wrote.
    async fn swap_board(
        svc: &LiveService,
        room_id: &str,
        board: engine_core::Game,
    ) -> (String, crate::store::Version) {
        let match_id = svc
            .get_room(room_id)
            .await
            .unwrap()
            .unwrap()
            .match_id
            .unwrap();
        let (mut rec, ver) = svc.matches.load_match(&match_id).await.unwrap().unwrap();
        rec.cont = engine_core::Continuation {
            committed: board,
            in_flight: None,
            answers: vec![],
            pregame: None,
        };
        let ver = svc.matches.store_match(&match_id, rec, ver).await.unwrap();
        (match_id, ver)
    }

    /// A Main-phase board for seat 0 with `hand` in hand and enough deck to draw through.
    fn main_phase_board() -> engine_core::Game {
        let mut g = engine_core::Game::new();
        g.turn = 0;
        g.phase = engine_core::Phase::Main;
        g.turn_count = 5;
        g.memory = 3;
        g
    }

    #[tokio::test]
    async fn persistent_dependency_online_cancellation_updates_both_seats() {
        let (svc, mut rx) = service_with(crate::test_cards::registry_with_fault_cards());
        let (room_id, _) = start_game(&svc, &mut rx).await;
        let board =
            engine_core::Engine::new(crate::test_cards::query_cycle_board(0), &svc.registry)
                .snapshot()
                .committed;
        let (match_id, _) = swap_board(&svc, &room_id, board).await;
        svc.act("host-token", &room_id, Action::ActivateMain { iid: 81 })
            .await
            .unwrap();
        let (paused, paused_version) = svc.matches.load_match(&match_id).await.unwrap().unwrap();
        let before = serde_json::to_value(&paused.cont.committed).unwrap();
        assert!(paused.cont.in_flight.is_some());
        drain(&mut rx);

        let error = svc
            .answer("host-token", &room_id, Answer::Bool(true))
            .await
            .unwrap_err();
        assert_eq!(error.message, ENGINE_STEP_FAILED);
        let (saved, version) = svc.matches.load_match(&match_id).await.unwrap().unwrap();
        assert!(version > paused_version);
        assert!(saved.cont.in_flight.is_none());
        assert!(saved.cont.answers.is_empty());
        assert_eq!(serde_json::to_value(&saved.cont.committed).unwrap(), before);
        let events = drain(&mut rx);
        assert_eq!(
            events.len(),
            1,
            "both seats must clear the cancelled question"
        );
        let BusEvent::MatchStepped(step) = &events[0] else {
            panic!("expected the recovery snapshot");
        };
        assert_eq!(step.nonce, version);
        assert_eq!(step.fault_seat, Some(0));
        assert!(step.output.decision.is_none());
        assert!(step.output.events.is_empty());
        assert!(step.output.completed.is_empty());
        assert!(step.new_entries.is_empty());
        assert_eq!(step.output.board_seq, paused.board_seq);
        assert_eq!(step.output.board_base_seq, 0);
        for (seat, view) in step.views.iter().enumerate() {
            assert!(view.deltas.is_empty());
            assert_eq!(
                serde_json::to_value(&view.view).unwrap(),
                serde_json::to_value(
                    engine_core::player_view(&saved.cont.committed, seat, &svc.registry).unwrap()
                )
                .unwrap()
            );
        }
    }

    /// An abandoned ONLINE step must reach the seat that sent it. `advance_record` reports a
    /// fault as a FACT on the projection, so a `step` that only looked at its `Ok` stored the
    /// recovery, published a "nothing happened" push and told nobody — the acting player saw an
    /// unchanged board and no error at all.
    ///
    /// REVERT-PROOF: stop taking `proj.fault` in `step` (publish and return `Ok` as before) and
    /// the `unwrap_err` fails — the step reports success.
    #[tokio::test]
    async fn an_abandoned_online_step_reports_to_the_acting_seat_only() {
        let (svc, mut rx) = service_with(crate::test_cards::registry_with_fault_cards());
        let (room_id, _) = start_game(&svc, &mut rx).await;
        let mut g = main_phase_board();
        crate::edit_players(&mut g, |players| {
            players[0].hand = vec!["T-LMFAULT".into()];
        });
        crate::edit_players(&mut g, |players| {
            players[0].deck = vec!["T-LMPLAIN".into(); 200];
        });
        let (match_id, ver) = swap_board(&svc, &room_id, g).await;
        drain(&mut rx);

        let err = svc
            .act(
                "host-token",
                &room_id,
                Action::PlayFromHand { player: 0, idx: 0 },
            )
            .await
            .unwrap_err();
        assert_eq!(err.code, ErrorCode::Internal);
        assert_eq!(
            err.message, ENGINE_STEP_FAILED,
            "the client localizes the marker, not a server-side English sentence"
        );

        // The recovery was STORED before the notice went out: the abandoned run is gone from the
        // continuation, so the same seat can act again.
        let (after, after_ver) = svc.matches.load_match(&match_id).await.unwrap().unwrap();
        assert!(after_ver > ver, "the recovered record was written back");
        assert!(after.cont.in_flight.is_none() && after.cont.answers.is_empty());
        assert_eq!(
            after.cont.committed.players[0].hand.len(),
            1,
            "nothing the abandoned run did committed"
        );

        // The bus is the opponent's only channel, and this step moved no board: nothing to
        // animate, and a failure notice travels back on the acting socket, never through the bus.
        assert!(
            drain(&mut rx).is_empty(),
            "a step that committed nothing publishes nothing"
        );
    }

    /// The other half of the same rule: an abandoned step that COMMITTED first (a pass commits,
    /// the chained system `OpenTurn` then overflows a `[Start of Your Turn]` box) really did move
    /// the board, so both seats are sent that part — and only the acting seat is told the rest
    /// never resolved.
    ///
    /// REVERT-PROOF: drop the `&& proj.output.completed.is_empty()` guard on `advance_record`'s
    /// fault exit and nothing is published at all — the committed pass reaches neither seat.
    #[tokio::test]
    async fn an_abandoned_online_step_still_publishes_what_it_committed() {
        let (svc, mut rx) = service_with(crate::test_cards::registry_with_fault_cards());
        let (room_id, _) = start_game(&svc, &mut rx).await;
        let mut g = main_phase_board();
        // Seat 1 — the seat the pass hands the turn to — holds the box that overflows at the
        // start of its turn, with deck enough for the chain to draw through.
        crate::edit_players(&mut g, |players| {
            players[1].deck = vec!["T-LMPLAIN".into(); 200];
        });
        crate::edit_players(&mut g, |players| {
            players[1].battle.push(engine_core::Instance::new(
                7,
                vec!["T-LMTURNFAULT".to_string()],
            ));
        });
        let (match_id, _) = swap_board(&svc, &room_id, g).await;
        drain(&mut rx);

        let err = svc
            .act("host-token", &room_id, Action::Pass)
            .await
            .unwrap_err();
        assert_eq!(err.message, ENGINE_STEP_FAILED);
        let (after, _) = svc.matches.load_match(&match_id).await.unwrap().unwrap();
        assert_eq!(after.cont.committed.turn, 1, "the pass itself committed");

        let evs = drain(&mut rx);
        assert_eq!(evs.len(), 1, "one push, and no event of the fault's own");
        assert!(
            matches!(&evs[0], BusEvent::MatchStepped(step)
                if !step.started && step.new_entries.len() == 1),
            "both seats are sent the action that DID commit"
        );
    }

    /// The failure has to ride the push that carries the board it belongs to. Both reach the same
    /// socket — the push through the bus, the notice as the reply to the input — and nothing
    /// orders them; the push then clears whatever error it lands on, so a notice sent alone is
    /// erased about as often as it is seen, and the player is left with a moved board and no sign
    /// their action never resolved. `fault_seat` names the seat that sent the abandoned input, so
    /// the delivering instance can put the failure in that seat's frame and only that one.
    ///
    /// REVERT-PROOF: publish `fault_seat: None` and the assertion fails.
    #[tokio::test]
    async fn an_abandoned_online_step_carries_its_failure_on_the_push() {
        let (svc, mut rx) = service_with(crate::test_cards::registry_with_fault_cards());
        let (room_id, opening) = start_game(&svc, &mut rx).await;
        // An ordinary push names no fault — otherwise every step would show the table an error.
        assert!(
            opening
                .iter()
                .all(|e| !matches!(e, BusEvent::MatchStepped(s) if s.fault_seat.is_some())),
            "a step that resolves carries no fault"
        );
        let mut g = main_phase_board();
        crate::edit_players(&mut g, |players| {
            players[1].deck = vec!["T-LMPLAIN".into(); 200];
        });
        crate::edit_players(&mut g, |players| {
            players[1].battle.push(engine_core::Instance::new(
                7,
                vec!["T-LMTURNFAULT".to_string()],
            ));
        });
        swap_board(&svc, &room_id, g).await;
        drain(&mut rx);

        // Seat 0 (the host) sends the pass; the pass commits and the chained opening faults.
        svc.act("host-token", &room_id, Action::Pass)
            .await
            .expect_err("the step is abandoned");

        let evs = drain(&mut rx);
        let Some(BusEvent::MatchStepped(step)) = evs.first() else {
            panic!("the committed half is published: {evs:?}");
        };
        assert_eq!(
            step.fault_seat,
            Some(0),
            "the push names the seat whose input was abandoned"
        );
    }
}
