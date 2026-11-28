//! [`BoardFrame`] — an intermediate settled board captured while one action resolves,
//! binding a prefix of the action's [`ClientEvent`] list to the board state those events
//! have fully landed on.
//!
//! ## Why frames exist
//! The event list alone tells the UI *what* happened, but the board it can show is only
//! the last committed state — every number (memory, DP, zone counts) jumps once at the
//! end of the whole action. Frames give the delivery layer a sequence of true boards to
//! step through instead, produced by the engine itself (the single rules authority — the
//! client never applies events to a board).
//!
//! ## Capture discipline (why frames are trustworthy)
//! Events are pushed mid-mutation throughout the simulation (a card can be off its source
//! zone but not yet in its destination at the emit point), so a frame is NEVER captured at
//! an emit site. Instead the simulation marks a frame only at *settle points* — closed
//! boundaries where every mutation of the batch has landed:
//! - after an op batch ([`ClientEvent`]s of one effect resolution) fully applies,
//! - after a §17 rule-check sweep (its deletions are one §15-8 simultaneity batch),
//! - after a [`crate::Sim`]-level settle (pending triggers drained + rule check stable),
//! - after an attack declaration completes, and
//! - at the turn handover (a forced [`FrameKind::TurnHandover`] frame — the handover
//!   itself emits no event, so without this the turn flip has no frame of its own).
//!
//! Marks are suppressed inside any open simultaneity grouping, so what the rules call
//! simultaneous shares one frame (players see "they left together", not one-by-one). The
//! grouping is the §15-8 rules batch (`Sim::apply_frames`): a 0-DP sweep, an effect's op
//! batch, and §14-2-2's mutual battle destruction each push their own frame, so capture is
//! suppressed until the batch closes.
//!
//! Frames are a pure observation: recording them never mutates the game, feeds back into
//! resolution, or enters the serialized [`crate::Continuation`] — replay compatibility is
//! untouched. They are re-derived on every replay pass exactly like the event list.

use crate::{ClientEvent, Game};
use serde::{Deserialize, Serialize};

/// What a frame marks — almost always a settled batch boundary; `TurnHandover` is the one
/// synthetic frame pushed even when no event accompanies it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum FrameKind {
    /// A settled batch boundary: every event in `events[..events_len]` has fully landed.
    Settled,
    /// The §6-6 turn handover completed (turn flipped, phase reset to Unsuspend). The
    /// handover mutates turn/phase/locks without emitting any event, so this frame is
    /// pushed unconditionally to give the flip a board of its own.
    TurnHandover,
}

/// One intermediate board: the first `events_len` events of the action's [`ClientEvent`]
/// list have fully landed on `board`. `events_len` is monotone across an action's frames;
/// the final frame is the last SETTLE POINT, which is not always the committed result: a
/// run can keep going without settling again, so a consumer that needs the committed board
/// must take it from the commit itself. Events past the last frame's
/// `events_len` (possible only on a paused run) have no settled board yet — consumers
/// fall back to the pause preview for those.
#[derive(Clone, Serialize, Deserialize)]
pub struct BoardFrame {
    /// How many leading events of the run's event list had landed when this frame was
    /// captured. An index into the SAME list the frame rides next to ([`crate::Engine::events`]
    /// for [`crate::Engine::frames`]; [`crate::CompletedAction::events`] for its `frames`).
    pub events_len: usize,
    pub kind: FrameKind,
    /// The full settled game at this point (per-seat masking is the delivery layer's job,
    /// exactly as for the committed board).
    pub board: Game,
}

// Manual: `Game` has no `Debug`; the board is deliberately omitted from the output.
impl std::fmt::Debug for BoardFrame {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("BoardFrame")
            .field("events_len", &self.events_len)
            .field("kind", &self.kind)
            .finish_non_exhaustive()
    }
}

impl BoardFrame {
    /// The events this frame settles beyond `prev` (the preceding frame's `events_len`,
    /// 0 for the first frame) — a convenience for consumers stepping frame by frame.
    pub fn events_slice<'e>(&self, prev: usize, events: &'e [ClientEvent]) -> &'e [ClientEvent] {
        events.get(prev..self.events_len).unwrap_or(&[])
    }
}
