//! Online-play protocol: the client→server message set, the client-facing room
//! projections, the error vocabulary, and the server-internal bus event.
//!
//! The wire envelope is internally tagged (`{"type": "..."}`), so the embedded engine
//! `Action`/`Answer` keep their existing externally-tagged JSON — byte-identical to the
//! hotseat HTTP bodies.
//!
//! **Deck secrecy is type-enforced**: the opponent-facing projection [`OppSeatView`] has no
//! deck field at all, and [`RoomSummary`] (the lobby row) never carries deck data. The only
//! outbound field that can hold a deck code is [`YourSeatView::deck_code`] — populated solely
//! from the recipient's own `PickDeck`.

use engine_core::{Action, Answer, Pid};
use serde::{Deserialize, Serialize};

use crate::engine_step::{SeatView, StepOutput};
use crate::record::LogEntry;
use crate::room::{Room, RoomPhase};

// ── client → server ──────────────────────────────────────────────────────────

/// One inbound WebSocket frame. The first frame on a connection must be `Hello`; everything
/// else is rejected until the connection is authenticated.
#[derive(Debug, Clone, Deserialize)]
#[serde(tag = "type")]
pub enum ClientMsg {
    /// Authenticate: the anonymous session token (localStorage) + the UI language.
    Hello {
        token: String,
        lang: String,
    },
    /// The global locale changed; subsequent pushes enrich card display in this language.
    SetLang {
        lang: String,
    },
    CreateRoom {
        name: Option<String>,
        /// Optional room password (4-12 alphanumerics). None/absent = public.
        #[serde(default)]
        password: Option<String>,
    },
    JoinRoom {
        room_id: String,
        /// Required (and checked server-side) when the room has a password.
        #[serde(default)]
        password: Option<String>,
    },
    LeaveRoom {
        room_id: Option<String>,
    },
    /// Host-only, pre-game — set, change, or (None/empty) remove the room
    /// password. Same 4-12 alphanumeric rule as `CreateRoom`.
    SetRoomPassword {
        room_id: Option<String>,
        #[serde(default)]
        password: Option<String>,
    },
    /// The SENDER'S own deck (never echoed to the opponent).
    PickDeck {
        room_id: Option<String>,
        deck_code: String,
    },
    ClearDeck {
        room_id: Option<String>,
    },
    Ready {
        room_id: Option<String>,
    },
    Unready {
        room_id: Option<String>,
    },
    /// A top-level engine action, echoed from `legal_actions`.
    Act {
        room_id: Option<String>,
        action: Action,
    },
    /// An engine answer to the pending decision.
    Answer {
        room_id: Option<String>,
        answer: Answer,
        /// The match version that presented this decision.
        #[serde(default)]
        match_nonce: Option<u64>,
    },
    /// Ask for a fresh full snapshot of the current room/match (e.g. after a reconnect).
    Resync,
    RecoveryReady {
        room_id: String,
    },
    /// Concede the running match (= immediate forfeit; the opponent wins).
    LeaveMatch {
        room_id: Option<String>,
    },
    Ping,
}

impl ClientMsg {
    /// Old clients use their socket's room; current clients name the room on their screen.
    pub fn bound_room_id(&self) -> Option<&str> {
        match self {
            Self::LeaveRoom { room_id }
            | Self::SetRoomPassword { room_id, .. }
            | Self::PickDeck { room_id, .. }
            | Self::ClearDeck { room_id }
            | Self::Ready { room_id }
            | Self::Unready { room_id }
            | Self::Act { room_id, .. }
            | Self::Answer { room_id, .. }
            | Self::LeaveMatch { room_id } => room_id.as_deref(),
            Self::RecoveryReady { room_id } => Some(room_id),
            _ => None,
        }
    }
}

// ── client-facing projections (DB-free; api wraps them into the wire ServerMsg) ──

/// One lobby row. Carries no deck data and no tokens.
#[derive(Debug, Clone, Serialize)]
pub struct RoomSummary {
    pub room_id: String,
    pub name: String,
    pub host_name: String,
    pub phase: RoomPhase,
    pub seats_filled: u8,
    /// The room is password-locked (the password itself never appears in a
    /// lobby row — it is echoed only to the host, via `YourSeatView`).
    #[serde(default)]
    pub has_password: bool,
}

/// The room as ONE member sees it. `you` echoes the recipient's own choices; `opponent`
/// exposes presence/readiness booleans only (no deck field exists — compile-time secrecy).
#[derive(Debug, Clone, Serialize)]
pub struct RoomView {
    pub room_id: String,
    pub binding_version: String,
    pub revision: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub match_id: Option<String>,
    pub name: String,
    pub phase: RoomPhase,
    pub your_seat: Pid,
    pub you: YourSeatView,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub opponent: Option<OppSeatView>,
}

#[derive(Debug, Clone, Serialize)]
pub struct YourSeatView {
    pub display_name: String,
    /// Your own deck code, echoed back so a reconnecting tab can re-render its choice.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub deck_code: Option<String>,
    pub ready: bool,
    /// The room password, echoed to the HOST (seat 0) only — the projection
    /// itself withholds it from the guest, not just the UI.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub room_password: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct OppSeatView {
    pub display_name: String,
    /// Whether the opponent has picked a deck — a boolean, never the deck itself.
    pub deck_chosen: bool,
    pub ready: bool,
    pub grace_secs: Option<u32>,
}

impl Room {
    /// Project this room for the member holding `token`, or `None` if it isn't a member.
    pub fn view_for(&self, token: &str) -> Option<RoomView> {
        let your_seat = self.seat_of(token)?;
        let you = self.seats[your_seat].as_ref().map(|s| YourSeatView {
            display_name: s.display_name.clone(),
            deck_code: s.deck_code.clone(),
            ready: s.ready,
            // Host-only echo; the guest's view never carries the password.
            room_password: if your_seat == 0 {
                self.password.clone()
            } else {
                None
            },
        })?;
        let opponent = self.seats[1 - your_seat].as_ref().map(|s| OppSeatView {
            display_name: s.display_name.clone(),
            deck_chosen: s.deck_code.is_some(),
            ready: s.ready,
            grace_secs: self.disconnect_grace_secs(1 - your_seat, crate::room::epoch_ms()),
        });
        Some(RoomView {
            room_id: self.id.clone(),
            binding_version: self.binding_version(token)?.to_string(),
            revision: self.revision.to_string(),
            match_id: self.match_id.clone(),
            name: self.name.clone(),
            phase: self.phase,
            your_seat,
            you,
            opponent,
        })
    }

    /// Project this room as a lobby row.
    pub fn summary(&self) -> RoomSummary {
        let host_name = self.seats[0]
            .as_ref()
            .map(|s| s.display_name.clone())
            .unwrap_or_default();
        RoomSummary {
            room_id: self.id.clone(),
            name: self.name.clone(),
            host_name,
            phase: self.phase,
            seats_filled: self.seats.iter().flatten().count() as u8,
            has_password: self.password.is_some(),
        }
    }
}

// ── error vocabulary (machine codes; the client maps them to i18n strings) ──

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum ErrorCode {
    NotAuthed,
    RateLimited,
    ProtectionUnavailable,
    /// The Hello token is not a valid member session (PvP requires login).
    Unauthorized,
    /// The member's email is not verified yet (hard PvP gate).
    EmailUnverified,
    BadMessage,
    RoomNotFound,
    RoomFull,
    /// The room password on create doesn't meet the 4-12 alphanumeric rule.
    RoomPasswordInvalid,
    /// Joining a locked room with a missing or wrong password.
    RoomPasswordWrong,
    NotInRoom,
    RoomLocked,
    DeckInvalid,
    /// The deck breaks construction rules — main deck must be exactly 50 cards,
    /// Digi-Egg deck 0-5, and at most 4 copies per card number in each pile (Comprehensive Rules
    /// section 1-4-1-2 / 1-4-1-3), unless that card prints the section 1-4-1-2 exemption
    /// (`CardDef::deck_copy_limit`, the "up to 50 copies" (Rule)).
    DeckIllegal,
    DeckUnsupported,
    /// The deck violates the official restriction list (banned / over-limit /
    /// banned pair). Online play enforces the list; hot-seat only warns (frontend precheck).
    DeckRestricted,
    NotYourTurn,
    NotYourDecision,
    IllegalAction,
    MatchNotFound,
    Conflict,
    Internal,
}

// ── server-internal bus event (cross-instance; never sent to a client verbatim) ──

/// One event on the global live bus (`dm:ch:live`). Every api instance subscribes once at
/// startup; events carry the member/seat tokens so the receiving instance can deliver to
/// whichever of those sockets it holds locally. Payloads are DB-free engine projections —
/// the delivering instance enriches card display in each socket's own language.
///
/// `Room` here is the SERVER-side record (it contains both deck codes); it crosses the bus
/// but is always projected through [`Room::view_for`] / [`Room::summary`] before reaching a
/// client, so the type system still guarantees deck secrecy outward.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum BusEvent {
    MatchResyncRequired {
        room_id: String,
        match_id: String,
    },
    AccountErased {
        token: String,
    },
    /// A room changed (created / joined / deck picked / ready toggled / phase moved).
    /// Deliverers send each local member its own `RoomView`, and refresh local lobby
    /// subscribers with a fresh open-room list.
    RoomChanged {
        room: Room,
    },
    /// A room closed before its match started (a member left). Members are told and kicked.
    RoomClosed {
        room: Room,
    },
    /// A match step committed (or the match just started): per-seat masked projections.
    /// Boxed — the payload embeds two full board views, far larger than the room variants.
    MatchStepped(Box<StepBroadcast>),
    /// A seat went offline / came back mid-game. Deliverers notify the OTHER
    /// seat's sockets (OpponentLeft with the grace, or OpponentBack).
    SeatPresence {
        room_id: String,
        #[serde(default)]
        revision: u64,
        seat_tokens: [String; 2],
        /// The seat whose connection state changed.
        seat: Pid,
        online: bool,
        /// Seconds left before the offline seat forfeits (when `online == false`).
        grace_secs: u32,
    },
}

/// One committed step (or the match start), as broadcast to every instance.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StepBroadcast {
    pub room_id: String,
    pub match_id: String,
    /// Seat-indexed session tokens (`seat_tokens[0]` = seat 0).
    pub seat_tokens: [String; 2],
    /// Monotonic per-match step counter (= the store's CAS version) — the client's
    /// animation nonce.
    pub nonce: u64,
    /// True only for the initial push right after `Engine::begin`.
    pub started: bool,
    pub output: StepOutput,
    pub views: [SeatView; 2],
    /// Log entries appended by THIS step (empty while paused mid-decision).
    pub new_entries: Vec<LogEntry>,
    /// The seat whose input the engine ABANDONED, on the push that carries what that step
    /// committed before it faulted. The failure has to ride the board it belongs to: a notice
    /// sent as its own frame races this push, and the push — which clears the table's error —
    /// wins often enough that the player is left believing the action resolved.
    ///
    /// `default`: an older instance's bus payload has no such key, and an abandoned step is not
    /// the case to fail deserialization on.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fault_seat: Option<Pid>,
}
