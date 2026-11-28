//! Display-only resolution facts. Refusals describe individual rejected operations;
//! these notes describe the processing authorized by one choice.
//!
//! PaidForNothing is recorded during resolution and preview. ChoiceDidNothing is
//! preview-only. Neither changes rules state or persists in a Continuation;
//! consumers match execution roots and answers instead of source-card identity.

use crate::{CardId, Iid};
use serde::{Deserialize, Serialize};

/// Display-only resolution result. `iid` and `card` name its source;
/// `origin` distinguishes executions and choices even when their sources match.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ResolutionNote {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub blocked: Option<crate::BlockedProcessing>,
    pub iid: Option<Iid>,
    /// The run's display source AS OF THE START OF THE RUN — the acting instance's top face
    /// then, or the off-field card the run is printed on. The same value the paused prompt shows,
    /// which is the point: a cost that removes its own source ("by returning this Tamer to the
    /// hand, …") changes that answer while the gate is still open, and a note filed under the
    /// after-picture would no longer name the card the player is looking at.
    pub card: Option<CardId>,
    pub kind: NoteKind,
    /// Replay-local run and the answer that authorized this processing; never persisted.
    #[serde(skip)]
    pub(crate) origin: Option<(usize, Option<usize>)>,
}

impl ResolutionNote {
    pub fn new(iid: Option<Iid>, card: Option<CardId>, kind: NoteKind) -> Self {
        ResolutionNote {
            blocked: None,
            iid,
            card,
            kind,
            origin: None,
        }
    }
}

/// Which fact a [`ResolutionNote`] carries.
///
/// Closed and without a catch-all, like [`crate::FailReason`]: a fact nobody can name is a reason
/// to add a variant, never to reach for a spare.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum NoteKind {
    /// Preview-only evidence about a denied operation within one execution root.
    ProcessingBlocked,
    /// §15-7-5: the optional processing condition ("by X") of a "by X, Y" was executed IN FULL,
    /// and the processing after it then did nothing — Y ended with no op at all, or with ops that
    /// every one of them accomplished nothing.
    ///
    /// The rule is why this has to be said out loud rather than avoided: §15-7-5 lets the player
    /// choose to execute X whether or not Y can be executed, so the engine must keep offering the
    /// choice even when it already knows Y buys nothing. The board after such a run shows the cost
    /// gone and nothing gained, which is indistinguishable from a cost that bought something
    /// invisible; this note is the only place the difference exists.
    PaidForNothing,
    /// All processing belonging to the selected card accomplished nothing.
    ChoiceDidNothing,
}
