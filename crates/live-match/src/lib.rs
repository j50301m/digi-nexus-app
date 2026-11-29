//! Live-match subsystem: the DB-free, transport-free engine-driving core shared by the
//! hotseat HTTP server and the online WebSocket server.
//!
//! It owns three things: the resumable [`MatchRecord`] (continuation + game log + replay
//! tape), the engine-stepping core ([`run_step`] / [`advance_record`] and the per-seat
//! projection [`step_output`] / [`seat_view`]), and the [`MatchStore`] storage abstraction
//! (an in-memory [`MemStore`] here; adds a Redis-backed impl behind the same trait).
//!
//! Every rule decision still comes from `engine-core`; this crate re-derives no rules. All
//! engine calls run under `catch_unwind` so a buggy card can never take the server down.

mod board_delta;
mod bus;
#[cfg(test)]
mod declaration_tests;
mod engine_step;
mod protocol;
mod record;
mod recording;
mod replay;
mod room;
mod scenario;
mod service;
mod store;
/// Fixtures that make the engine ABANDON a step. Needed on BOTH sides of the delivery seam —
/// this crate's record bookkeeping and `api`'s hotseat reply are assembled from a real fault, and
/// only a synthetic card produces one — so they sit behind a feature a dev-dependency can turn
/// on. No normal build enables it, and nothing in the shipped registry refers to them.
#[cfg(any(test, feature = "test-fixtures"))]
pub mod test_cards;
#[cfg(any(test, feature = "test-fixtures"))]
pub mod test_rooms;

pub use board_delta::{BoardDelta, JsonDelta, apply, board_hash, diff};
pub use bus::{MatchBus, MemBus, RedisBus, SubscriptionState};
pub use engine_step::{
    CompletedStep, EngineInput, FrameProjection, SeatView, StepError, StepOp, StepOutput,
    StepProjection, advance_record, append_completed_entries, collect_event_ids,
    construction_violation, entries_since, record_opening, run_step, run_step_with, seat_view,
    step_output, to_engine_deck, unsupported_cards,
};
pub use protocol::{
    BusEvent, ClientMsg, ErrorCode, OppSeatView, RoomSummary, RoomView, YourSeatView,
};
pub use record::{
    BotSeat, LogEntry, MatchInput, MatchOrigin, MatchRecord, RecordDefect, VisibleLogEntry,
};
pub use recording::{
    ConfirmedRecording, Recording, RecordingArchive, RecordingBatch, RecordingCancellation,
    RecordingMode, RecordingPhase, RecordingReceipt, RecordingRetirement, RecordingRetirementProof,
};
pub use replay::{
    FinishedReplay, Replay, ReplayBoard, ReplayError, ReplayFrame, ReplaySink, SeatIdentity,
    materialize_replay,
};
pub use room::{
    MemRoomStore, PresenceBinding, RedisRoomStore, Room, RoomPhase, RoomSeat, RoomStore, epoch_ms,
};
pub use scenario::{
    PLAYGROUND_FILLER_CARD, PLAYGROUND_FILLER_DECK_SIZE, Scenario, ScenarioError, ScenarioInstance,
    ScenarioSide, scenario_record,
};
pub use service::{
    ENGINE_STEP_FAILED, GRACE_SECS, GameResync, LiveError, LiveService, Rehydrated, STALE_ANSWER,
};
pub use store::{
    MatchStore, MemStore, RecordingStatus, RedisStore, StoreError, Version, WriteFence,
};

#[cfg(test)]
fn edit_players(game: &mut engine_core::Game, edit: impl FnOnce(&mut [engine_core::Player; 2])) {
    let mut players = game.players.clone();
    edit(&mut players);
    *game = std::mem::take(game).with_players(players);
}
