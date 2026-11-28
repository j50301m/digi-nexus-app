//! Public rooms: the server-side room record, its state machine, and the
//! [`RoomStore`] abstraction (Redis for production — rooms must survive instance restarts
//! and be visible to every node — plus an in-memory impl for tests / Redis-less dev).
//!
//! State machine (server-authoritative):
//! `Waiting`(host only) → join → `Selecting`(both pick decks + ready) → both-ready →
//! `Starting` → `Engine::begin` ok → `InGame` → winner → `Finished`. A member leaving before
//! `InGame` moves the room to `Closed`. The `Selecting`→`Starting` transition fires **exactly
//! once** (atomically, on the second Ready) — that caller starts the engine.

use std::collections::{HashMap, HashSet};
use std::sync::{
    Mutex,
    atomic::{AtomicU64, Ordering},
};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use async_trait::async_trait;
use engine_core::Pid;
use redis::IntoConnectionInfo;
use redis::aio::{ConnectionManager, ConnectionManagerConfig};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::store::{SERVICE_EPOCH_KEY, StoreError};

mod recovery;

/// Sliding lifetime of a pre-game room (abandoned rooms self-clean).
const ROOM_TTL: Duration = Duration::from_secs(60 * 60);
/// Lifetime once a match is running (covers a long session; owns end-of-life).
const IN_GAME_TTL: Duration = Duration::from_secs(12 * 60 * 60);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum RoomPhase {
    Waiting,
    Selecting,
    Starting,
    InGame,
    Recovering,
    Interrupted,
    Finished,
    Closed,
}

impl RoomPhase {
    fn as_str(self) -> &'static str {
        match self {
            RoomPhase::Waiting => "waiting",
            RoomPhase::Selecting => "selecting",
            RoomPhase::Starting => "starting",
            RoomPhase::InGame => "in_game",
            RoomPhase::Recovering => "recovering",
            RoomPhase::Interrupted => "interrupted",
            RoomPhase::Finished => "finished",
            RoomPhase::Closed => "closed",
        }
    }
    fn parse(s: &str) -> Self {
        match s {
            "waiting" => RoomPhase::Waiting,
            "selecting" => RoomPhase::Selecting,
            "starting" => RoomPhase::Starting,
            "in_game" => RoomPhase::InGame,
            "recovering" => RoomPhase::Recovering,
            "interrupted" => RoomPhase::Interrupted,
            "finished" => RoomPhase::Finished,
            _ => RoomPhase::Closed,
        }
    }
}

/// One claimed seat: the member's session token + its (server-only) deck choice + ready flag.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RoomSeat {
    pub token: String,
    #[serde(default)]
    pub binding_version: u64,
    /// Display name SNAPSHOT taken when the seat was claimed — a mid-game rename
    /// applies from the next room. `default` keeps older serialized rooms loadable.
    #[serde(default)]
    pub display_name: String,
    pub deck_code: Option<String>,
    pub ready: bool,
}

/// The server-side room record. Deck codes live ONLY here (and on the server-internal bus);
/// client-facing projections are [`crate::RoomView`] / [`crate::RoomSummary`].
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Room {
    pub id: String,
    #[serde(default)]
    pub revision: u64,
    pub name: String,
    pub phase: RoomPhase,
    /// Seat-indexed members; seat 0 is the host.
    pub seats: [Option<RoomSeat>; 2],
    pub match_id: Option<String>,
    pub created_ms: u64,
    /// Per-seat disconnect deadline (epoch ms): set while that seat is offline mid-game;
    /// the reaper forfeits the match when it passes. `serde(default)` keeps
    /// older serialized rooms (bus events) loadable.
    #[serde(default)]
    pub dc_deadlines: [Option<u64>; 2],
    #[serde(default)]
    pub pending_winner: Option<Pid>,
    /// Room password; `None` = public room. Stored as PLAINTEXT: the host must
    /// be able to read it back in-room, and this is a casual short-lived PIN, not a
    /// credential — hashing would only forbid the read-back. Lobby projections still carry
    /// only `has_password`; the value itself reaches the HOST's `YourSeatView` alone.
    /// `alias`: legacy instances serialize this field as `password_hash` on the
    /// live bus — accept both during a rolling deploy so `has_password` stays truthful.
    #[serde(default, alias = "password_hash")]
    pub password: Option<String>,
}

impl Room {
    pub fn binding_version(&self, token: &str) -> Option<u64> {
        self.seats
            .iter()
            .flatten()
            .find(|seat| seat.token == token)
            .map(|seat| seat.binding_version)
    }

    pub(crate) fn disconnect_grace_secs(&self, seat: Pid, now: u64) -> Option<u32> {
        self.dc_deadlines
            .get(seat)
            .copied()
            .flatten()
            .map(|deadline| {
                deadline
                    .saturating_sub(now)
                    .div_ceil(1000)
                    .min(u64::from(u32::MAX)) as u32
            })
    }

    /// Which seat `token` holds, if any.
    pub fn seat_of(&self, token: &str) -> Option<Pid> {
        self.seats
            .iter()
            .position(|s| s.as_ref().is_some_and(|s| s.token == token))
    }

    /// The member tokens currently seated (for delivery fan-out).
    pub fn member_tokens(&self) -> Vec<String> {
        self.seats
            .iter()
            .flatten()
            .map(|s| s.token.clone())
            .collect()
    }
}

/// Outcome of a `set_ready` that may atomically fire the game start.
#[derive(Debug)]
pub struct ReadyOutcome {
    pub room: Room,
    /// True exactly once: this call performed the `Selecting`→`Starting` transition, so this
    /// caller (and only this caller) must run `Engine::begin`.
    pub begin: bool,
}

#[derive(Debug, Default)]
pub struct PresenceBinding {
    pub version: u64,
    pub room_id: Option<String>,
}

/// Room storage. Mutations that race (two joins, two readies) are atomic in each impl.
#[async_trait]
pub trait RoomStore: Send + Sync {
    async fn resume_recovering(&self, _room: &Room) -> Result<Option<Room>, StoreError> {
        Ok(None)
    }
    async fn due_interruptions(&self, _now: u64) -> Result<Vec<Room>, StoreError> {
        Ok(Vec::new())
    }
    async fn finish_interruption(&self, _id: &str) -> Result<(), StoreError> {
        Ok(())
    }

    async fn release_unrecorded_preparations(
        &self,
        _recorded: &[String],
    ) -> Result<(), StoreError> {
        Ok(())
    }

    async fn account_blocked(&self, _token: &str) -> Result<bool, StoreError> {
        Ok(false)
    }
    async fn begin_account_erasure(&self, _token: &str) -> Result<bool, StoreError> {
        Err(StoreError::Backend("account erasure unavailable".into()))
    }
    async fn release_account_erasure(&self, _token: &str) -> Result<(), StoreError> {
        Err(StoreError::Backend("account erasure unavailable".into()))
    }
    async fn erase_account_data(&self, _token: &str) -> Result<Vec<Room>, StoreError> {
        Err(StoreError::Backend("account erasure unavailable".into()))
    }

    async fn create_room(
        &self,
        host_token: &str,
        host_name: &str,
        name: &str,
        password: Option<&str>,
    ) -> Result<Room, StoreError>;
    async fn get_room(&self, id: &str) -> Result<Option<Room>, StoreError>;
    /// Claim seat 1. `Ok(None)` = room missing; `Err(Conflict)` = already full / not joinable.
    /// `password` = the JOINER's supplied password; a locked room rejects a
    /// missing/mismatching one with [`StoreError::PasswordMismatch`].
    async fn join_room(
        &self,
        id: &str,
        guest_token: &str,
        guest_name: &str,
        password: Option<&str>,
    ) -> Result<Option<Room>, StoreError>;
    /// Set, change, or (`None`) remove the room password. Host-only and pre-game
    /// (`Waiting`/`Selecting`) — both guards are atomic INSIDE the store. `Ok(None)` = room
    /// missing; `Err(Conflict)` = caller isn't the host / room already started.
    async fn set_room_password(
        &self,
        id: &str,
        host_token: &str,
        password: Option<&str>,
    ) -> Result<Option<Room>, StoreError>;
    /// Set (or clear) a seat's deck. Allowed pre-game only; resets that seat's ready flag.
    async fn set_deck(
        &self,
        id: &str,
        seat: Pid,
        deck_code: Option<String>,
    ) -> Result<Option<Room>, StoreError>;
    /// Toggle a seat's ready flag. Fires `begin: true` exactly once when both seats are
    /// seated + decked + ready (the `Selecting`→`Starting` transition).
    async fn set_ready(
        &self,
        id: &str,
        seat: Pid,
        ready: bool,
    ) -> Result<Option<ReadyOutcome>, StoreError>;
    /// Close a PRE-GAME room (a member left). The phase guard is atomic INSIDE the store —
    /// a leave racing the second Ready can never close a room that just started (TOCTOU).
    /// `Ok(None)` = missing OR already past pre-game (nothing closed).
    async fn close_room(&self, id: &str) -> Result<Option<Room>, StoreError>;
    /// `Starting` → back to `Selecting` with both ready flags cleared — the recovery path
    /// when `Engine::begin` fails after the atomic start transition (else the room would be
    /// wedged in `Starting` forever).
    async fn reopen_selecting(&self, id: &str) -> Result<Option<Room>, StoreError>;
    /// `Starting` → `InGame` with the freshly-created match id.
    async fn mark_in_game(&self, id: &str, match_id: &str) -> Result<Option<Room>, StoreError>;
    /// `InGame` → `Finished` (the match produced a winner / a concede). The phase guard is
    /// atomic INSIDE the store: a concede racing the engine-winner step finishes the room
    /// exactly once — the loser of the race gets `Ok(None)` and must not push a second
    /// terminal state.
    async fn mark_finished(&self, id: &str) -> Result<Option<Room>, StoreError>;
    async fn request_finish(&self, id: &str, _winner: Pid) -> Result<Option<Room>, StoreError> {
        self.mark_finished(id).await
    }
    async fn pending_finishes(&self) -> Result<Vec<(Room, Pid)>, StoreError> {
        Ok(Vec::new())
    }
    async fn complete_finish(&self, _room: &Room) -> Result<(), StoreError> {
        Ok(())
    }

    /// Complete read-only observation of rooms currently in game.
    async fn count_in_game(&self) -> Result<u64, StoreError>;
    /// One page of open (joinable) rooms for the lobby, oldest first, plus the TOTAL
    /// count of open rooms matching `q`. `q` = case-insensitive substring
    /// match on the room name and the host's display name; `None`/empty = no filter.
    async fn list_open_page(
        &self,
        q: Option<&str>,
        offset: usize,
        limit: usize,
    ) -> Result<(Vec<Room>, usize), StoreError>;

    // ── presence + disconnect/forfeit ─────────────────────────────

    /// Bind only a newer seat claim; delayed claims cannot restore a retired binding.
    async fn bind_presence(
        &self,
        token: &str,
        room_id: &str,
        version: u64,
    ) -> Result<(), StoreError>;
    /// The room `token` was last seated in, if any.
    async fn lookup_presence(&self, token: &str) -> Result<Option<String>, StoreError> {
        Ok(self.presence_binding(token).await?.room_id)
    }
    async fn presence_binding(&self, token: &str) -> Result<PresenceBinding, StoreError>;
    /// Retire only the named room, preserving the version and any newer room binding.
    async fn clear_presence(&self, token: &str, room_id: &str) -> Result<(), StoreError>;

    /// Mark a seat offline mid-game with a forfeit deadline (epoch ms) and index it for the
    /// reaper. No-op unless the room is `InGame`.
    async fn mark_disconnected(
        &self,
        id: &str,
        seat: Pid,
        deadline_ms: u64,
    ) -> Result<Option<Room>, StoreError>;
    /// The seat came back: clear its deadline (and the reaper index entry when no seat is
    /// offline any more). Returns the room iff a deadline was actually cleared.
    async fn clear_disconnected(&self, id: &str, seat: Pid) -> Result<Option<Room>, StoreError>;
    /// Claim one scan page of due forfeits (deadline <= `now_ms`, room still `InGame`):
    /// each claimed room transitions to `Finished` exactly once — across every instance's
    /// reaper — and is returned with the WINNING seat (the one still present).
    async fn claim_due_forfeits(&self, now_ms: u64) -> Result<Vec<(Room, Pid)>, StoreError>;
}

/// Epoch ms now — server infra time (never engine state; replay stays deterministic).
pub fn epoch_ms() -> u64 {
    now_ms()
}

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

fn new_room(
    host_token: &str,
    host_name: &str,
    name: &str,
    password: Option<&str>,
    binding_version: u64,
) -> Room {
    Room {
        id: Uuid::new_v4().simple().to_string(),
        revision: 1,
        name: name.to_string(),
        password: password.map(str::to_string),
        phase: RoomPhase::Waiting,
        seats: [
            Some(RoomSeat {
                token: host_token.to_string(),
                binding_version,
                display_name: host_name.to_string(),
                deck_code: None,
                ready: false,
            }),
            None,
        ],
        match_id: None,
        created_ms: now_ms(),
        dc_deadlines: [None, None],
        pending_winner: None,
    }
}

/// Lobby search: case-insensitive substring match on room name + host name.
fn room_matches(room: &Room, needle: Option<&str>) -> bool {
    let Some(n) = needle else { return true };
    if n.is_empty() {
        return true;
    }
    let host = room.seats[0]
        .as_ref()
        .map(|s| s.display_name.as_str())
        .unwrap_or("");
    room.name.to_lowercase().contains(n) || host.to_lowercase().contains(n)
}

/// Both seats seated, decked, and ready — the start condition.
fn all_ready(room: &Room) -> bool {
    room.seats
        .iter()
        .all(|s| s.as_ref().is_some_and(|s| s.deck_code.is_some() && s.ready))
}

// ── In-memory impl (tests / Redis-less dev; single mutex = every mutation atomic) ──

#[derive(Default)]
pub struct MemRoomStore {
    rooms: Mutex<HashMap<String, Room>>,
    next_binding: AtomicU64,
    /// Retired bindings keep their version so a delayed bind cannot resurrect them.
    presence: Mutex<HashMap<String, (u64, Option<String>)>>,
}

impl MemRoomStore {
    pub fn new() -> Self {
        Self::default()
    }

    fn next_binding(&self) -> Result<u64, StoreError> {
        self.next_binding
            .fetch_update(Ordering::Relaxed, Ordering::Relaxed, |v| v.checked_add(1))
            .map(|v| v + 1)
            .map_err(|_| StoreError::Backend("room binding version exhausted".into()))
    }

    /// Run `f` on the room under the store lock (atomic read-modify-write), returning its
    /// result, or `None` if the room is missing.
    fn mutate<T>(&self, id: &str, f: impl FnOnce(&mut Room) -> T) -> Option<T> {
        let mut rooms = self.rooms.lock().unwrap_or_else(|e| e.into_inner());
        rooms.get_mut(id).map(|room| {
            room.revision = room.revision.saturating_add(1);
            f(room)
        })
    }
}

#[async_trait]
impl RoomStore for MemRoomStore {
    async fn create_room(
        &self,
        host_token: &str,
        host_name: &str,
        name: &str,
        password: Option<&str>,
    ) -> Result<Room, StoreError> {
        let room = new_room(host_token, host_name, name, password, self.next_binding()?);
        self.rooms
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .insert(room.id.clone(), room.clone());
        Ok(room)
    }

    async fn get_room(&self, id: &str) -> Result<Option<Room>, StoreError> {
        Ok(self
            .rooms
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .get(id)
            .cloned())
    }

    async fn join_room(
        &self,
        id: &str,
        guest_token: &str,
        guest_name: &str,
        password: Option<&str>,
    ) -> Result<Option<Room>, StoreError> {
        let out = self.mutate(id, |room| {
            // Joinable = still waiting, seat 1 empty, and NOT the host's own token (one
            // identity can't hold both seats — seat_of would alias both sockets to seat 0).
            let is_host = room.seats[0]
                .as_ref()
                .is_some_and(|s| s.token == guest_token);
            if room.phase != RoomPhase::Waiting || room.seats[1].is_some() || is_host {
                return Err(StoreError::Conflict {
                    expected: 0,
                    found: 0,
                });
            }
            // A locked room admits only a matching password.
            if let Some(stored) = &room.password
                && password != Some(stored.as_str())
            {
                return Err(StoreError::PasswordMismatch);
            }
            room.seats[1] = Some(RoomSeat {
                token: guest_token.to_string(),
                binding_version: self.next_binding()?,
                display_name: guest_name.to_string(),
                deck_code: None,
                ready: false,
            });
            room.phase = RoomPhase::Selecting;
            Ok(room.clone())
        });
        out.transpose()
    }

    async fn set_deck(
        &self,
        id: &str,
        seat: Pid,
        deck_code: Option<String>,
    ) -> Result<Option<Room>, StoreError> {
        let out = self.mutate(id, |room| {
            if !matches!(room.phase, RoomPhase::Waiting | RoomPhase::Selecting) {
                return Err(StoreError::Conflict {
                    expected: 0,
                    found: 0,
                });
            }
            if let Some(Some(s)) = room.seats.get_mut(seat) {
                s.deck_code = deck_code;
                s.ready = false; // changing the deck always re-arms the ready handshake
            }
            Ok(room.clone())
        });
        out.transpose()
    }

    async fn set_room_password(
        &self,
        id: &str,
        host_token: &str,
        password: Option<&str>,
    ) -> Result<Option<Room>, StoreError> {
        let out = self.mutate(id, |room| {
            let is_host = room.seats[0]
                .as_ref()
                .is_some_and(|s| s.token == host_token);
            if !is_host || !matches!(room.phase, RoomPhase::Waiting | RoomPhase::Selecting) {
                return Err(StoreError::Conflict {
                    expected: 0,
                    found: 0,
                });
            }
            room.password = password.map(str::to_string);
            Ok(room.clone())
        });
        out.transpose()
    }

    async fn set_ready(
        &self,
        id: &str,
        seat: Pid,
        ready: bool,
    ) -> Result<Option<ReadyOutcome>, StoreError> {
        let out = self.mutate(id, |room| {
            if !matches!(room.phase, RoomPhase::Waiting | RoomPhase::Selecting) {
                return Err(StoreError::Conflict {
                    expected: 0,
                    found: 0,
                });
            }
            if let Some(Some(s)) = room.seats.get_mut(seat) {
                // Ready requires a deck (the UI disables the button, the server enforces).
                if ready && s.deck_code.is_none() {
                    return Err(StoreError::Conflict {
                        expected: 0,
                        found: 0,
                    });
                }
                s.ready = ready;
            }
            let begin = room.phase == RoomPhase::Selecting && all_ready(room);
            if begin {
                room.phase = RoomPhase::Starting;
            }
            Ok(ReadyOutcome {
                room: room.clone(),
                begin,
            })
        });
        out.transpose()
    }

    async fn close_room(&self, id: &str) -> Result<Option<Room>, StoreError> {
        // The pre-game guard lives INSIDE the lock: a leave racing the second Ready observes
        // the post-transition phase and becomes a no-op instead of closing a live game.
        Ok(self
            .mutate(id, |room| {
                if !matches!(room.phase, RoomPhase::Waiting | RoomPhase::Selecting) {
                    return None;
                }
                room.phase = RoomPhase::Closed;
                Some(room.clone())
            })
            .flatten())
    }

    async fn reopen_selecting(&self, id: &str) -> Result<Option<Room>, StoreError> {
        Ok(self
            .mutate(id, |room| {
                if room.phase != RoomPhase::Starting {
                    return None;
                }
                room.phase = RoomPhase::Selecting;
                for seat in room.seats.iter_mut().flatten() {
                    seat.ready = false;
                }
                Some(room.clone())
            })
            .flatten())
    }

    async fn mark_in_game(&self, id: &str, match_id: &str) -> Result<Option<Room>, StoreError> {
        Ok(self.mutate(id, |room| {
            room.phase = RoomPhase::InGame;
            room.match_id = Some(match_id.to_string());
            room.clone()
        }))
    }

    async fn mark_finished(&self, id: &str) -> Result<Option<Room>, StoreError> {
        Ok(self
            .mutate(id, |room| {
                if room.phase != RoomPhase::InGame {
                    return None;
                }
                room.phase = RoomPhase::Finished;
                Some(room.clone())
            })
            .flatten())
    }

    async fn count_in_game(&self) -> Result<u64, StoreError> {
        let rooms = self.rooms.lock().unwrap_or_else(|e| e.into_inner());
        u64::try_from(
            rooms
                .values()
                .filter(|room| room.phase == RoomPhase::InGame)
                .count(),
        )
        .map_err(be)
    }

    async fn list_open_page(
        &self,
        q: Option<&str>,
        offset: usize,
        limit: usize,
    ) -> Result<(Vec<Room>, usize), StoreError> {
        let needle = q.map(str::to_lowercase);
        let rooms = self.rooms.lock().unwrap_or_else(|e| e.into_inner());
        let mut open: Vec<Room> = rooms
            .values()
            .filter(|r| r.phase == RoomPhase::Waiting)
            .filter(|r| room_matches(r, needle.as_deref()))
            .cloned()
            .collect();
        open.sort_by_key(|r| r.created_ms);
        let total = open.len();
        let page = open.into_iter().skip(offset).take(limit).collect();
        Ok((page, total))
    }

    async fn bind_presence(
        &self,
        token: &str,
        room_id: &str,
        version: u64,
    ) -> Result<(), StoreError> {
        let mut presence = self.presence.lock().unwrap_or_else(|e| e.into_inner());
        if presence
            .get(token)
            .is_none_or(|(current, _)| version > *current)
        {
            presence.insert(token.to_string(), (version, Some(room_id.to_string())));
        }
        Ok(())
    }

    async fn presence_binding(&self, token: &str) -> Result<PresenceBinding, StoreError> {
        Ok(self
            .presence
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .get(token)
            .map_or_else(PresenceBinding::default, |(version, room)| {
                PresenceBinding {
                    version: *version,
                    room_id: room.clone(),
                }
            }))
    }

    async fn clear_presence(&self, token: &str, room_id: &str) -> Result<(), StoreError> {
        if let Some((_, room)) = self
            .presence
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .get_mut(token)
            && room.as_deref() == Some(room_id)
        {
            *room = None;
        }
        Ok(())
    }

    async fn mark_disconnected(
        &self,
        id: &str,
        seat: Pid,
        deadline_ms: u64,
    ) -> Result<Option<Room>, StoreError> {
        let mut rooms = self.rooms.lock().unwrap_or_else(|e| e.into_inner());
        let Some(room) = rooms.get_mut(id) else {
            return Ok(None);
        };
        if room.phase != RoomPhase::InGame {
            return Ok(None);
        }
        let Some(slot) = room.dc_deadlines.get_mut(seat) else {
            return Ok(None);
        };
        if slot.is_none() {
            *slot = Some(deadline_ms);
            room.revision = room.revision.saturating_add(1);
        }
        Ok(Some(room.clone()))
    }

    async fn clear_disconnected(&self, id: &str, seat: Pid) -> Result<Option<Room>, StoreError> {
        let mut rooms = self.rooms.lock().unwrap_or_else(|e| e.into_inner());
        let Some(room) = rooms.get_mut(id) else {
            return Ok(None);
        };
        let Some(slot @ Some(_)) = room.dc_deadlines.get_mut(seat) else {
            return Ok(None);
        };
        *slot = None;
        room.revision = room.revision.saturating_add(1);
        Ok(Some(room.clone()))
    }

    async fn claim_due_forfeits(&self, now_ms: u64) -> Result<Vec<(Room, Pid)>, StoreError> {
        let mut rooms = self.rooms.lock().unwrap_or_else(|e| e.into_inner());
        let mut out = Vec::new();
        for room in rooms.values_mut() {
            if room.phase != RoomPhase::InGame {
                continue;
            }
            // The seat whose deadline has passed loses; the other (present) seat wins.
            let due = room
                .dc_deadlines
                .iter()
                .position(|d| d.is_some_and(|t| t <= now_ms));
            if let Some(loser) = due {
                room.revision = room.revision.saturating_add(1);
                room.phase = RoomPhase::Finished;
                room.dc_deadlines = [None, None];
                out.push((room.clone(), 1 - loser));
            }
        }
        Ok(out)
    }
}

// ── Redis impl (production: rooms live in Redis, visible to every node) ──────

/// Hash `dm:room:{id}` + open-room index zset `dm:rooms:open` (score = created_ms).
/// Racy transitions (join, the second Ready) run as Lua scripts, so they are atomic
/// across instances.
pub struct RedisRoomStore {
    conn: ConnectionManager,
    client: redis::Client,
    finish_cursor: std::sync::atomic::AtomicU64,
    forfeit_cursor: std::sync::atomic::AtomicU64,
    service_epoch: String,
}

fn service_fenced(script: &str) -> redis::Script {
    redis::Script::new(&format!(
        "if (redis.call('GET',KEYS[#KEYS]) or '')~=ARGV[#ARGV] then return redis.error_reply('stale service epoch') end\n{script}"
    ))
}

fn room_key(id: &str) -> String {
    format!("dm:room:{id}")
}
const OPEN_KEY: &str = "dm:rooms:open";
/// Lobby search index: HASH `room_id -> "<name>\u{1f}<host name>"`. Maintained in
/// lock-step with OPEN_KEY (created / joined-full / closed / lazily-dropped). The unit
/// separator keeps a needle from matching across the name/host boundary.
const NAMES_KEY: &str = "dm:rooms:names";
const NAME_SEP: char = '\u{1f}';

fn be(e: impl std::fmt::Display) -> StoreError {
    StoreError::Backend(e.to_string())
}

fn conflict() -> StoreError {
    StoreError::Conflict {
        expected: 0,
        found: 0,
    }
}

/// Claim seat 1 iff the room is still `waiting`, seat 1 is empty, and the joiner is not the
/// host (one identity can't hold both seats); drop it from the open index.
/// Returns `missing` / `full` / `ok`.
const JOIN_LUA: &str = r"
if redis.call('EXISTS', 'dm:account-erasure:' .. ARGV[1]) == 1 then return 'locked' end
if redis.call('EXISTS', KEYS[1]) == 0 then return 'missing' end
local st = redis.call('HGET', KEYS[1], 'status')
local s0 = redis.call('HGET', KEYS[1], 'seat0_token')
local s1 = redis.call('HGET', KEYS[1], 'seat1_token')
if st ~= 'waiting' or (s1 and s1 ~= '') or s0 == ARGV[1] then return 'full' end
local pw = redis.call('HGET', KEYS[1], 'password')
if pw and pw ~= '' and pw ~= ARGV[5] then return 'badpass' end
redis.call('INCR', KEYS[4])
redis.call('HSET', KEYS[1], 'seat1_token', ARGV[1], 'seat1_name', ARGV[4], 'status', 'selecting', 'seat1_binding_version', redis.call('GET', KEYS[4]))
redis.call('ZREM', KEYS[2], ARGV[2])
redis.call('HDEL', KEYS[3], ARGV[2])
redis.call('EXPIRE', KEYS[1], ARGV[3])
redis.call('HINCRBY', KEYS[1], 'revision', 1)
return 'ok'
";

/// Close a room iff it is still pre-game (`waiting`/`selecting`) — atomic, so a leave racing
/// the second Ready can never close a started game. Returns `missing` / `locked` / `ok`.
const CLOSE_LUA: &str = r"
if redis.call('EXISTS', KEYS[1]) == 0 then return 'missing' end
local st = redis.call('HGET', KEYS[1], 'status')
if st ~= 'waiting' and st ~= 'selecting' then return 'locked' end
redis.call('HSET', KEYS[1], 'status', 'closed')
redis.call('ZREM', KEYS[2], ARGV[1])
redis.call('HDEL', KEYS[3], ARGV[1])
redis.call('HINCRBY', KEYS[1], 'revision', 1)
return 'ok'
";

/// `starting` → back to `selecting` with both ready flags cleared (Engine::begin failed).
const REOPEN_LUA: &str = r"
if redis.call('EXISTS', KEYS[1]) == 0 then return 'missing' end
if redis.call('HGET', KEYS[1], 'status') ~= 'starting' then return 'locked' end
redis.call('HSET', KEYS[1], 'status', 'selecting', 'seat0_ready', '0', 'seat1_ready', '0')
redis.call('HINCRBY', KEYS[1], 'revision', 1)
return 'ok'
";

/// `in_game` → `finished`, atomically: a concede racing the engine-winner step (or the
/// reaper) finishes the room exactly once.
const FINISH_LUA: &str = r"
if redis.call('EXISTS', KEYS[1]) == 0 then return nil end
if redis.call('HGET', KEYS[1], 'status') ~= 'in_game' then return nil end
redis.call('HSET', KEYS[1], 'status', 'finished')
redis.call('HINCRBY', KEYS[1], 'revision', 1)
return redis.call('HGETALL', KEYS[1])
";

/// Mark a seat offline mid-game: set its deadline and index the room for the reaper.
/// KEYS[1]=room, KEYS[2]=deadlines zset; ARGV[1]=seat, ARGV[2]=deadline_ms, ARGV[3]=room_id.
const MARK_DC_LUA: &str = r"
if redis.call('EXISTS', KEYS[1]) == 0 then return 'missing' end
if redis.call('HGET', KEYS[1], 'status') ~= 'in_game' then return 'locked' end
local field = 'seat' .. ARGV[1] .. '_dc_deadline'
local had = redis.call('HGET', KEYS[1], field)
local deadline = tonumber(had and had ~= '' and had or ARGV[2])
local other = redis.call('HGET', KEYS[1], 'seat' .. (1 - tonumber(ARGV[1])) .. '_dc_deadline')
local earliest = deadline
if other and other ~= '' then earliest = math.min(earliest, tonumber(other)) end
local kind = redis.call('TYPE', KEYS[2]).ok
if kind ~= 'none' and kind ~= 'zset' then return redis.error_reply('invalid deadline index') end
if not redis.acl_check_cmd('ZADD', KEYS[2], earliest, ARGV[3]) then return redis.error_reply('deadline index unavailable') end
if not had or had == '' then
    if not redis.acl_check_cmd('HINCRBY', KEYS[1], 'revision', 1) or not redis.acl_check_cmd('HSET', KEYS[1], field, ARGV[2]) then return redis.error_reply('deadline state unavailable') end
    redis.call('HINCRBY', KEYS[1], 'revision', 1)
    redis.call('HSET', KEYS[1], field, ARGV[2])
end
redis.call('ZADD', KEYS[2], earliest, ARGV[3])
return 'ok'
";

/// The seat came back: clear its deadline; drop the reaper index entry when no seat is
/// offline any more. Returns `ok` iff a deadline was actually cleared.
const CLEAR_DC_LUA: &str = r"
if redis.call('EXISTS', KEYS[1]) == 0 then return 'missing' end
local field = 'seat' .. ARGV[1] .. '_dc_deadline'
local had = redis.call('HGET', KEYS[1], field)
local other = redis.call('HGET', KEYS[1], 'seat' .. (1 - tonumber(ARGV[1])) .. '_dc_deadline')
local kind = redis.call('TYPE', KEYS[2]).ok
if kind ~= 'none' and kind ~= 'zset' then return redis.error_reply('invalid deadline index') end
if other and other ~= '' then
    if not redis.acl_check_cmd('ZADD', KEYS[2], other, ARGV[2]) then return redis.error_reply('deadline index unavailable') end
else
    if not redis.acl_check_cmd('ZREM', KEYS[2], ARGV[2]) then return redis.error_reply('deadline index unavailable') end
end
if had and had ~= '' then
    if not redis.acl_check_cmd('HINCRBY', KEYS[1], 'revision', 1) or not redis.acl_check_cmd('HSET', KEYS[1], field, '') then return redis.error_reply('deadline state unavailable') end
    redis.call('HINCRBY', KEYS[1], 'revision', 1)
end
if other and other ~= '' then redis.call('ZADD', KEYS[2], other, ARGV[2])
else redis.call('ZREM', KEYS[2], ARGV[2]) end
if not had or had == '' then return 'locked' end
redis.call('HSET', KEYS[1], field, '')
return 'ok'
";

/// A recorded finish retains its winner and inputs until result delivery completes.
const CLAIM_FORFEIT_LUA: &str = r"
if redis.call('EXISTS', KEYS[1]) == 0 then
 redis.call('ZREM', KEYS[2], ARGV[2]); return nil
end
if redis.call('HGET', KEYS[1], 'status') ~= 'in_game' then
 if not redis.call('HGET', KEYS[1], 'pending_winner') then redis.call('ZREM', KEYS[2], ARGV[2]) end
 return nil
end
local winner=tonumber(ARGV[3])
if not winner then
 for seat=0,1 do
  local d=redis.call('HGET',KEYS[1],'seat'..seat..'_dc_deadline')
  if d and d~='' and tonumber(d)<=tonumber(ARGV[1]) then winner=1-seat; break end
 end
end
if not winner then return nil end
if winner~=0 and winner~=1 then return redis.error_reply('invalid finish winner') end
local mid=redis.call('HGET',KEYS[1],'match_id')
local blob=mid and 'dm:match:'..mid
local raw=blob and redis.call('GET',blob)
if not raw then return redis.error_reply('missing finish match') end
local data=raw and cjson.decode(raw)
if type(data)~='table' or type(data.cont)~='table' or type(data.cont.committed)~='table' then return redis.error_reply('invalid finish match') end
local recorded=data and data.recording and data.recording~=cjson.null
local revision=redis.call('HGET',KEYS[1],'revision') or '0'
if not string.match(revision,'^%d+$') or tonumber(revision)>=9007199254740991 then return redis.error_reply('invalid room revision') end
local kind=redis.call('TYPE',KEYS[2]).ok
if kind~='none' and kind~='zset' then return redis.error_reply('invalid deadline index') end
if not redis.acl_check_cmd('HSET',KEYS[1],'status','finished') or not redis.acl_check_cmd('HINCRBY',KEYS[1],'revision',1) then return redis.error_reply('finish state unavailable') end
if recorded then
 if not redis.call('GET',blob..':ver') then return redis.error_reply('missing finish version') end
 for _,key in ipairs({KEYS[1],blob,blob..':ver'}) do
  if not redis.acl_check_cmd('PERSIST',key) then return redis.error_reply('finish retention unavailable') end
 end
 if not redis.acl_check_cmd('ZADD',KEYS[2],0,ARGV[2]) then return redis.error_reply('finish index unavailable') end
 for _,key in ipairs({KEYS[1],blob,blob..':ver'}) do redis.call('PERSIST',key) end
 redis.call('ZADD',KEYS[2],0,ARGV[2])
 redis.call('HSET',KEYS[1],'pending_winner',winner)
else
 if not redis.acl_check_cmd('ZREM',KEYS[2],ARGV[2]) then return redis.error_reply('finish index unavailable') end
 redis.call('ZREM',KEYS[2],ARGV[2])
end
redis.call('HSET',KEYS[1],'status','finished','seat0_dc_deadline','','seat1_dc_deadline','')
redis.call('HINCRBY',KEYS[1],'revision',1)
return {tostring(winner),redis.call('HGETALL',KEYS[1])}
";

const COMPLETE_FINISH_LUA: &str = r"
if redis.call('HGET',KEYS[1],'match_id')~=ARGV[2] or redis.call('HGET',KEYS[1],'pending_winner')~=ARGV[3] then return 0 end
local kind=redis.call('TYPE',KEYS[2]).ok
if kind~='none' and kind~='zset' then return redis.error_reply('invalid finish index') end
local receipt=redis.call('EXISTS',KEYS[5])
if not redis.acl_check_cmd('HDEL',KEYS[1],'pending_winner') or not redis.acl_check_cmd('ZREM',KEYS[2],ARGV[1]) then return redis.error_reply('finish cleanup unavailable') end
for _,key in ipairs({KEYS[1],KEYS[3],KEYS[4]}) do
 if not redis.acl_check_cmd('EXPIRE',key,ARGV[4]) then return redis.error_reply('finish retention unavailable') end
end
redis.call('EXPIRE',KEYS[1],ARGV[4])
if receipt==0 then
 redis.call('EXPIRE',KEYS[3],ARGV[4]); redis.call('EXPIRE',KEYS[4],ARGV[4])
end
redis.call('HDEL',KEYS[1],'pending_winner')
redis.call('ZREM',KEYS[2],ARGV[1])
return 1
";

const DEADLINES_KEY: &str = "dm:forfeit:deadlines";
const BINDING_VERSION_KEY: &str = "dm:room:binding-version";

const BIND_PRESENCE_LUA: &str = r"
if redis.call('EXISTS', KEYS[2]) == 1 then return 0 end
local previous = redis.call('GET', KEYS[1])
if previous then
  local version = string.match(previous, '^(%d+):') or '0'
  if #version > #ARGV[2] or (#version == #ARGV[2] and version >= ARGV[2]) then return 0 end
end
redis.call('SET', KEYS[1], ARGV[2] .. ':' .. ARGV[1], 'EX', ARGV[3])
return 1
";

const CLEAR_PRESENCE_LUA: &str = r"
local previous = redis.call('GET', KEYS[1])
if not previous then return 0 end
local version, room = string.match(previous, '^(%d+):(.*)$')
if not version then version, room = '0', previous end
if room ~= ARGV[1] then return 0 end
redis.call('SET', KEYS[1], version .. ':', 'EX', ARGV[2])
return 1
";

fn presence_key(token: &str) -> String {
    format!("dm:presence:{token}")
}

/// Reconnect-anchor lifetime (matches the session token's practical lifetime).
const PRESENCE_TTL: Duration = Duration::from_secs(24 * 60 * 60);

/// Set / change / clear the room password — only for the HOST (seat 0) and only
/// pre-game, both verified atomically. ARGV[1]=host token, ARGV[2]=password ('' = clear).
const SET_PASSWORD_LUA: &str = r"
if redis.call('EXISTS', KEYS[1]) == 0 then return 'missing' end
local st = redis.call('HGET', KEYS[1], 'status')
if st ~= 'waiting' and st ~= 'selecting' then return 'locked' end
if redis.call('HGET', KEYS[1], 'seat0_token') ~= ARGV[1] then return 'nothost' end
redis.call('HSET', KEYS[1], 'password', ARGV[2])
redis.call('EXPIRE', KEYS[1], ARGV[3])
redis.call('HINCRBY', KEYS[1], 'revision', 1)
return 'ok'
";

/// Set (or clear) a seat's deck pre-game; always re-arm that seat's ready flag.
const SET_DECK_LUA: &str = r"
if redis.call('EXISTS', KEYS[1]) == 0 then return 'missing' end
local st = redis.call('HGET', KEYS[1], 'status')
if st ~= 'waiting' and st ~= 'selecting' then return 'locked' end
redis.call('HSET', KEYS[1], 'seat' .. ARGV[1] .. '_deck', ARGV[2], 'seat' .. ARGV[1] .. '_ready', '0')
redis.call('EXPIRE', KEYS[1], ARGV[3])
redis.call('HINCRBY', KEYS[1], 'revision', 1)
return 'ok'
";

/// Toggle a seat's ready flag; when this makes both seats decked + ready in `selecting`,
/// transition to `starting` and return `begin` — exactly one caller ever sees it.
const SET_READY_LUA: &str = r"
for i = 0, 1 do
 local token = redis.call('HGET', KEYS[1], 'seat' .. i .. '_token')
 if token and redis.call('EXISTS', 'dm:account-erasure:' .. token) == 1 then return 'locked' end
end
if redis.call('EXISTS', KEYS[1]) == 0 then return 'missing' end
local st = redis.call('HGET', KEYS[1], 'status')
if st ~= 'waiting' and st ~= 'selecting' then return 'locked' end
local deck = redis.call('HGET', KEYS[1], 'seat' .. ARGV[1] .. '_deck')
if ARGV[2] == '1' and (not deck or deck == '') then return 'nodeck' end
redis.call('HSET', KEYS[1], 'seat' .. ARGV[1] .. '_ready', ARGV[2])
redis.call('HINCRBY', KEYS[1], 'revision', 1)
redis.call('EXPIRE', KEYS[1], ARGV[3])
if ARGV[2] == '1' and st == 'selecting' then
  local s1 = redis.call('HGET', KEYS[1], 'seat1_token')
  local r0 = redis.call('HGET', KEYS[1], 'seat0_ready')
  local r1 = redis.call('HGET', KEYS[1], 'seat1_ready')
  local d0 = redis.call('HGET', KEYS[1], 'seat0_deck')
  local d1 = redis.call('HGET', KEYS[1], 'seat1_deck')
  -- Explicit nil guards: an uninitialised deck field must read as 'no deck', never start.
  if s1 and s1 ~= '' and r0 == '1' and r1 == '1' and d0 and d0 ~= '' and d1 and d1 ~= '' then
    redis.call('HSET', KEYS[1], 'status', 'starting')
    return 'begin'
  end
end
return 'ok'
";

impl RedisRoomStore {
    pub async fn connect(url: &str) -> Result<Self, StoreError> {
        let info = url.into_connection_info().map_err(be)?.set_tcp_settings(
            redis::io::tcp::TcpSettings::default()
                .set_keepalive(redis::io::tcp::socket2::TcpKeepalive::new()),
        );
        let client = redis::Client::open(info).map_err(be)?;
        let config = ConnectionManagerConfig::new()
            // Preserve the old client's effective backoff and unbounded command responses.
            .set_exponent_base(100.0)
            .set_min_delay(Duration::from_secs(1))
            .set_max_delay(Duration::from_secs(60))
            .set_response_timeout(None)
            .set_connection_timeout(Some(Duration::from_secs(5)))
            .set_number_of_retries(3);
        let conn = ConnectionManager::new_with_config(client.clone(), config)
            .await
            .map_err(be)?;
        Ok(Self {
            conn,
            client,
            finish_cursor: std::sync::atomic::AtomicU64::new(0),
            forfeit_cursor: std::sync::atomic::AtomicU64::new(0),
            service_epoch: String::new(),
        })
    }

    pub fn with_service_epoch(mut self, epoch: Option<Uuid>) -> Self {
        self.service_epoch = epoch.map_or_else(String::new, |value| value.to_string());
        self
    }

    async fn read_room(&self, id: &str) -> Result<Option<Room>, StoreError> {
        let mut conn = self.conn.clone();
        let hash: HashMap<String, String> = redis::cmd("HGETALL")
            .arg(room_key(id))
            .query_async(&mut conn)
            .await
            .map_err(be)?;
        if hash.is_empty() {
            return Ok(None);
        }
        Ok(Some(room_from_hash(id, &hash)))
    }
}

/// Translate a mutation Lua's status-string reply: `ok`/`begin` → proceed, `missing` → absent
/// room, anything else (`full`/`locked`/`nodeck`) → conflict.
fn lua_status(status: &str) -> Result<Option<()>, StoreError> {
    match status {
        "ok" | "begin" => Ok(Some(())),
        "missing" => Ok(None),
        _ => Err(conflict()),
    }
}

/// Decode the Redis hash into a [`Room`]. Tolerant of absent fields (empty string = unset).
fn room_from_hash(id: &str, h: &HashMap<String, String>) -> Room {
    let seat = |n: usize| -> Option<RoomSeat> {
        let token = h.get(&format!("seat{n}_token")).cloned()?;
        if token.is_empty() {
            return None;
        }
        let deck = h
            .get(&format!("seat{n}_deck"))
            .filter(|d| !d.is_empty())
            .cloned();
        let ready = h.get(&format!("seat{n}_ready")).map(String::as_str) == Some("1");
        let display_name = h.get(&format!("seat{n}_name")).cloned().unwrap_or_default();
        Some(RoomSeat {
            token,
            binding_version: h
                .get(&format!("seat{n}_binding_version"))
                .and_then(|v| v.parse().ok())
                .unwrap_or(0),
            display_name,
            deck_code: deck,
            ready,
        })
    };
    let deadline = |n: usize| -> Option<u64> {
        h.get(&format!("seat{n}_dc_deadline"))
            .filter(|v| !v.is_empty())
            .and_then(|v| v.parse().ok())
    };
    Room {
        id: id.to_string(),
        revision: h.get("revision").and_then(|v| v.parse().ok()).unwrap_or(0),
        name: h.get("name").cloned().unwrap_or_default(),
        password: h.get("password").filter(|p| !p.is_empty()).cloned(),
        phase: RoomPhase::parse(h.get("status").map(String::as_str).unwrap_or("closed")),
        seats: [seat(0), seat(1)],
        match_id: h.get("match_id").filter(|m| !m.is_empty()).cloned(),
        created_ms: h
            .get("created_ms")
            .and_then(|v| v.parse().ok())
            .unwrap_or(0),
        dc_deadlines: [deadline(0), deadline(1)],
        pending_winner: h.get("pending_winner").and_then(|value| value.parse().ok()),
    }
}

#[async_trait]
impl RoomStore for RedisRoomStore {
    async fn resume_recovering(&self, room: &Room) -> Result<Option<Room>, StoreError> {
        self.resume_recovery_window(room).await
    }

    async fn due_interruptions(&self, now: u64) -> Result<Vec<Room>, StoreError> {
        self.claim_recovery_expiry(now).await
    }

    async fn finish_interruption(&self, id: &str) -> Result<(), StoreError> {
        self.acknowledge_interruption(id).await
    }

    async fn release_unrecorded_preparations(&self, recorded: &[String]) -> Result<(), StoreError> {
        let mut conn = self.conn.clone();
        let mut cursor = 0u64;
        loop {
            let (next, keys): (u64, Vec<String>) = redis::cmd("SCAN")
                .arg(cursor)
                .arg("MATCH")
                .arg("dm:account-erasure:*")
                .arg("COUNT")
                .arg(100)
                .query_async(&mut conn)
                .await
                .map_err(be)?;
            for key in keys {
                let token = key
                    .strip_prefix("dm:account-erasure:")
                    .ok_or_else(|| be("invalid erasure key"))?;
                if !recorded.iter().any(|id| id == token) {
                    let _: i64 = redis::Script::new(
                        r"
if redis.call('GET', KEYS[1]) == 'preparing' then return redis.call('DEL', KEYS[1]) end
return 0
",
                    )
                    .key(&key)
                    .invoke_async(&mut conn)
                    .await
                    .map_err(be)?;
                }
            }
            cursor = next;
            if cursor == 0 {
                break;
            }
        }
        Ok(())
    }

    async fn account_blocked(&self, token: &str) -> Result<bool, StoreError> {
        redis::cmd("EXISTS")
            .arg(format!("dm:account-erasure:{token}"))
            .query_async(&mut self.conn.clone())
            .await
            .map_err(be)
    }

    async fn begin_account_erasure(&self, token: &str) -> Result<bool, StoreError> {
        redis::Script::new(
            r"
local cursor = '0'
repeat
 local page = redis.call('SCAN', cursor, 'MATCH', 'dm:room:*', 'COUNT', 100)
 cursor = page[1]
 for _, key in ipairs(page[2]) do
  if redis.call('TYPE', key).ok == 'hash' then
   local a = redis.call('HGET', key, 'seat0_token')
   local b = redis.call('HGET', key, 'seat1_token')
   local phase = redis.call('HGET', key, 'status')
   if a == ARGV[1] or b == ARGV[1] then
    if phase == 'starting' or phase == 'in_game' or phase == 'recovering' then return 0 end
    if phase == 'finished' then
     local mid = redis.call('HGET', key, 'match_id')
     local raw = mid and redis.call('GET', 'dm:match:' .. mid)
     if raw then
      local data = cjson.decode(raw)
      local result = data.cont and data.cont.committed and data.cont.committed.result
      local winner = data.cont and data.cont.committed and data.cont.committed.winner
      local legacy_result = result == nil and (winner == 0 or winner == 1)
      if (not result or result == cjson.null) and not legacy_result then return 0 end
     end
    end
   end
  end
 end
until cursor == '0'
redis.call('SET', KEYS[1], 'preparing')
return 1
",
        )
        .key(format!("dm:account-erasure:{token}"))
        .arg(token)
        .invoke_async(&mut self.conn.clone())
        .await
        .map_err(be)
    }

    async fn release_account_erasure(&self, token: &str) -> Result<(), StoreError> {
        redis::cmd("DEL")
            .arg(format!("dm:account-erasure:{token}"))
            .query_async(&mut self.conn.clone())
            .await
            .map_err(be)
    }

    async fn erase_account_data(&self, token: &str) -> Result<Vec<Room>, StoreError> {
        let mut conn = self.conn.clone();
        let _: () = redis::cmd("SET")
            .arg(format!("dm:account-erasure:{token}"))
            .arg("1")
            .query_async(&mut conn)
            .await
            .map_err(be)?;
        let mut removed = Vec::new();
        let mut cursor = 0u64;
        loop {
            let (next, keys): (u64, Vec<String>) = redis::cmd("SCAN")
                .arg(cursor)
                .arg("MATCH")
                .arg("dm:room:*")
                .arg("COUNT")
                .arg(100)
                .query_async(&mut conn)
                .await
                .map_err(be)?;
            for key in keys {
                if key == BINDING_VERSION_KEY {
                    continue;
                }
                let id = key
                    .strip_prefix("dm:room:")
                    .ok_or_else(|| be("invalid room key"))?;
                if let Some(room) = self.read_room(id).await?
                    && room.seat_of(token).is_some()
                {
                    let mut pipe = redis::pipe();
                    pipe.atomic()
                        .del(&key)
                        .ignore()
                        .cmd("ZREM")
                        .arg(OPEN_KEY)
                        .arg(id)
                        .ignore()
                        .cmd("HDEL")
                        .arg(NAMES_KEY)
                        .arg(id)
                        .ignore()
                        .cmd("ZREM")
                        .arg(DEADLINES_KEY)
                        .arg(id)
                        .ignore();
                    if let Some(mid) = &room.match_id {
                        let raw: Option<String> = redis::cmd("GET")
                            .arg(format!("dm:match:{mid}"))
                            .query_async(&mut conn)
                            .await
                            .map_err(be)?;
                        let recorded = raw
                            .as_deref()
                            .map(serde_json::from_str::<crate::MatchRecord>)
                            .transpose()
                            .map_err(be)?
                            .is_some_and(|record| record.recording.is_some());
                        if !recorded {
                            pipe.del(format!("dm:match:{mid}"))
                                .ignore()
                                .del(format!("dm:match:{mid}:ver"))
                                .ignore();
                        }
                    }
                    for member in room.member_tokens() {
                        // Offline erasure also runs against backups bearing the source epoch.
                        pipe.cmd("EVAL")
                            .arg(CLEAR_PRESENCE_LUA)
                            .arg(1)
                            .arg(presence_key(&member))
                            .arg(id)
                            .arg(PRESENCE_TTL.as_secs())
                            .ignore();
                    }
                    let _: () = pipe.query_async(&mut conn).await.map_err(be)?;
                    removed.push(room);
                }
            }
            cursor = next;
            if cursor == 0 {
                break;
            }
        }
        let _: () = redis::cmd("DEL")
            .arg(presence_key(token))
            .query_async(&mut conn)
            .await
            .map_err(be)?;
        Ok(removed)
    }

    async fn create_room(
        &self,
        host_token: &str,
        host_name: &str,
        name: &str,
        password: Option<&str>,
    ) -> Result<Room, StoreError> {
        let mut conn = self.conn.clone();
        let version: u64 = redis::cmd("INCR")
            .arg(BINDING_VERSION_KEY)
            .query_async(&mut conn)
            .await
            .map_err(be)?;
        let room = new_room(host_token, host_name, name, password, version);
        let key = room_key(&room.id);
        let allowed: bool = redis::Script::new(
            r"
if redis.call('EXISTS', 'dm:account-erasure:' .. ARGV[1]) == 1 then return 0 end
redis.call('HSET', KEYS[1], 'revision', 1, 'seat0_binding_version', ARGV[2],
'name', ARGV[3], 'password', ARGV[4], 'status', ARGV[10], 'seat0_token', ARGV[1],
'seat0_name', ARGV[5], 'seat0_deck', '', 'seat0_ready', '0', 'seat1_token', '',
'seat1_deck', '', 'seat1_ready', '0', 'match_id', '', 'created_ms', ARGV[6])
redis.call('EXPIRE', KEYS[1], ARGV[7])
redis.call('ZADD', KEYS[2], ARGV[6], ARGV[8])
redis.call('HSET', KEYS[3], ARGV[8], ARGV[9])
return 1
",
        )
        .key(&key)
        .key(OPEN_KEY)
        .key(NAMES_KEY)
        .arg(host_token)
        .arg(version)
        .arg(&room.name)
        .arg(password.unwrap_or(""))
        .arg(host_name)
        .arg(room.created_ms)
        .arg(ROOM_TTL.as_secs())
        .arg(&room.id)
        .arg(format!("{}{NAME_SEP}{}", room.name, host_name))
        .arg(room.phase.as_str())
        .invoke_async(&mut conn)
        .await
        .map_err(be)?;
        if !allowed {
            return Err(conflict());
        }
        Ok(room)
    }

    async fn get_room(&self, id: &str) -> Result<Option<Room>, StoreError> {
        self.read_room(id).await
    }

    async fn join_room(
        &self,
        id: &str,
        guest_token: &str,
        guest_name: &str,
        password: Option<&str>,
    ) -> Result<Option<Room>, StoreError> {
        let mut conn = self.conn.clone();
        let script = redis::Script::new(JOIN_LUA);
        let mut inv = script.key(room_key(id));
        inv.key(OPEN_KEY)
            .key(NAMES_KEY)
            .key(BINDING_VERSION_KEY)
            .arg(guest_token)
            .arg(id)
            .arg(ROOM_TTL.as_secs())
            .arg(guest_name)
            .arg(password.unwrap_or(""));
        let status: String = inv.invoke_async(&mut conn).await.map_err(be)?;
        if status == "badpass" {
            return Err(StoreError::PasswordMismatch);
        }
        match lua_status(&status)? {
            None => Ok(None),
            Some(()) => self.read_room(id).await,
        }
    }

    async fn set_deck(
        &self,
        id: &str,
        seat: Pid,
        deck_code: Option<String>,
    ) -> Result<Option<Room>, StoreError> {
        let mut conn = self.conn.clone();
        let script = redis::Script::new(SET_DECK_LUA);
        let mut inv = script.key(room_key(id));
        inv.arg(seat)
            .arg(deck_code.unwrap_or_default())
            .arg(ROOM_TTL.as_secs());
        let status: String = inv.invoke_async(&mut conn).await.map_err(be)?;
        match lua_status(&status)? {
            None => Ok(None),
            Some(()) => self.read_room(id).await,
        }
    }

    async fn set_room_password(
        &self,
        id: &str,
        host_token: &str,
        password: Option<&str>,
    ) -> Result<Option<Room>, StoreError> {
        let mut conn = self.conn.clone();
        let status: String = redis::Script::new(SET_PASSWORD_LUA)
            .key(room_key(id))
            .arg(host_token)
            .arg(password.unwrap_or(""))
            .arg(ROOM_TTL.as_secs())
            .invoke_async(&mut conn)
            .await
            .map_err(be)?;
        match lua_status(&status)? {
            None => Ok(None),
            Some(()) => self.read_room(id).await,
        }
    }

    async fn set_ready(
        &self,
        id: &str,
        seat: Pid,
        ready: bool,
    ) -> Result<Option<ReadyOutcome>, StoreError> {
        let mut conn = self.conn.clone();
        let status: String = redis::Script::new(SET_READY_LUA)
            .key(room_key(id))
            .arg(seat.to_string())
            .arg(if ready { "1" } else { "0" })
            .arg(ROOM_TTL.as_secs().to_string())
            .invoke_async(&mut conn)
            .await
            .map_err(be)?;
        let begin = match status.as_str() {
            "begin" => true,
            "ok" => false,
            "missing" => return Ok(None),
            _ => return Err(conflict()), // locked / nodeck
        };
        match self.read_room(id).await? {
            None => Ok(None),
            Some(room) => Ok(Some(ReadyOutcome { room, begin })),
        }
    }

    async fn close_room(&self, id: &str) -> Result<Option<Room>, StoreError> {
        let mut conn = self.conn.clone();
        let script = redis::Script::new(CLOSE_LUA);
        let mut inv = script.key(room_key(id));
        inv.key(OPEN_KEY).key(NAMES_KEY).arg(id);
        let status: String = inv.invoke_async(&mut conn).await.map_err(be)?;
        match status.as_str() {
            "ok" => self.read_room(id).await,
            // Missing OR already started — nothing was closed.
            _ => Ok(None),
        }
    }

    async fn reopen_selecting(&self, id: &str) -> Result<Option<Room>, StoreError> {
        let mut conn = self.conn.clone();
        let script = redis::Script::new(REOPEN_LUA);
        let inv = script.key(room_key(id));
        let status: String = inv.invoke_async(&mut conn).await.map_err(be)?;
        match status.as_str() {
            "ok" => self.read_room(id).await,
            _ => Ok(None),
        }
    }

    async fn mark_in_game(&self, id: &str, match_id: &str) -> Result<Option<Room>, StoreError> {
        let start = r"
if ARGV[4]~='' and redis.call('HGET',KEYS[1],'status')~='starting' then return 0 end
redis.call('HINCRBY',KEYS[1],'revision',1)
redis.call('HSET',KEYS[1],'status','in_game','match_id',ARGV[2])
redis.call('EXPIRE',KEYS[1],ARGV[3])
redis.call('ZREM',KEYS[2],ARGV[1])
redis.call('HDEL',KEYS[3],ARGV[1])
return 1
";
        let started: i64 = service_fenced(start)
            .key(room_key(id))
            .key(OPEN_KEY)
            .key(NAMES_KEY)
            .key(SERVICE_EPOCH_KEY)
            .arg(id)
            .arg(match_id)
            .arg(IN_GAME_TTL.as_secs())
            .arg(&self.service_epoch)
            .invoke_async(&mut self.conn.clone())
            .await
            .map_err(be)?;
        if started == 1 {
            self.read_room(id).await
        } else {
            Ok(None)
        }
    }

    async fn mark_finished(&self, id: &str) -> Result<Option<Room>, StoreError> {
        let mut conn = self.conn.clone();
        let fields: Option<HashMap<String, String>> = service_fenced(FINISH_LUA)
            .key(room_key(id))
            .key(SERVICE_EPOCH_KEY)
            .arg(&self.service_epoch)
            .invoke_async(&mut conn)
            .await
            .map_err(be)?;
        Ok(fields.map(|hash| room_from_hash(id, &hash)))
    }

    async fn request_finish(&self, id: &str, winner: Pid) -> Result<Option<Room>, StoreError> {
        let claimed: Option<(String, HashMap<String, String>)> = service_fenced(CLAIM_FORFEIT_LUA)
            .key(room_key(id))
            .key(DEADLINES_KEY)
            .key(SERVICE_EPOCH_KEY)
            .arg(now_ms())
            .arg(id)
            .arg(winner)
            .arg(&self.service_epoch)
            .invoke_async(&mut self.conn.clone())
            .await
            .map_err(be)?;
        Ok(claimed.map(|(_, fields)| room_from_hash(id, &fields)))
    }

    async fn pending_finishes(&self) -> Result<Vec<(Room, Pid)>, StoreError> {
        let (next, ids): (u64, Vec<(String, f64)>) = redis::cmd("ZSCAN")
            .arg(DEADLINES_KEY)
            .arg(
                self.finish_cursor
                    .load(std::sync::atomic::Ordering::Relaxed),
            )
            .arg("COUNT")
            .arg(64)
            .query_async(&mut self.conn.clone())
            .await
            .map_err(be)?;
        self.finish_cursor
            .store(next, std::sync::atomic::Ordering::Relaxed);
        let mut pending = Vec::new();
        for (id, _) in ids {
            if let Ok(Some(room)) = self.read_room(&id).await
                && let Some(winner) = room.pending_winner
            {
                if winner >= 2 {
                    tracing::warn!("invalid pending finish winner");
                    continue;
                }
                pending.push((room, winner));
            }
        }
        Ok(pending)
    }

    async fn complete_finish(&self, room: &Room) -> Result<(), StoreError> {
        if let (Some(mid), Some(winner)) = (&room.match_id, room.pending_winner) {
            let _: i64 = service_fenced(COMPLETE_FINISH_LUA)
                .key(room_key(&room.id))
                .key(DEADLINES_KEY)
                .key(format!("dm:match:{mid}"))
                .key(format!("dm:match:{mid}:ver"))
                .key(format!("dm:replay:receipt:{mid}"))
                .key(SERVICE_EPOCH_KEY)
                .arg(&room.id)
                .arg(mid)
                .arg(winner)
                .arg(IN_GAME_TTL.as_secs())
                .arg(&self.service_epoch)
                .invoke_async(&mut self.conn.clone())
                .await
                .map_err(be)?;
        }
        Ok(())
    }

    async fn count_in_game(&self) -> Result<u64, StoreError> {
        tokio::time::timeout(Duration::from_secs(2), async {
            // A cancelled observation closes its own socket, never the players' manager.
            let config = redis::AsyncConnectionConfig::new()
                .set_response_timeout(None)
                .set_connection_timeout(None);
            let mut conn = self
                .client
                .get_multiplexed_async_connection_with_config(&config)
                .await
                .map_err(be)?;
            let mut cursor = 0_u64;
            let mut seen = HashSet::new();
            let mut total = 0_u64;
            loop {
                let (next, keys): (u64, Vec<String>) = redis::cmd("SCAN")
                    .arg(cursor)
                    .arg("MATCH")
                    .arg("dm:room:*")
                    .arg("TYPE")
                    .arg("hash")
                    .arg("COUNT")
                    .arg(256)
                    .query_async(&mut conn)
                    .await
                    .map_err(be)?;
                let unique: Vec<_> = keys
                    .into_iter()
                    .filter(|key| seen.insert(key.clone()))
                    .collect();
                for batch in unique.chunks(256) {
                    let mut pipeline = redis::pipe();
                    for key in batch {
                        pipeline.cmd("HGET").arg(key).arg("status");
                    }
                    let phases: Vec<Option<String>> =
                        pipeline.query_async(&mut conn).await.map_err(be)?;
                    let count = u64::try_from(
                        phases
                            .iter()
                            .filter(|phase| phase.as_deref() == Some("in_game"))
                            .count(),
                    )
                    .map_err(be)?;
                    total = total
                        .checked_add(count)
                        .ok_or_else(|| StoreError::Backend("room count overflow".into()))?;
                }
                if next == 0 {
                    return Ok(total);
                }
                cursor = next;
            }
        })
        .await
        .map_err(|_| StoreError::Backend("active-room sample deadline exceeded".into()))?
    }

    async fn list_open_page(
        &self,
        q: Option<&str>,
        offset: usize,
        limit: usize,
    ) -> Result<(Vec<Room>, usize), StoreError> {
        let mut conn = self.conn.clone();
        let needle = q.map(str::to_lowercase).filter(|n| !n.is_empty());
        // Page ids + total. Without a needle this touches Redis O(page); with one it reads
        // the id list (ids only) and the small name-index hash — one round trip each, no
        // per-room reads outside the requested page.
        let (page_ids, total): (Vec<String>, usize) = match &needle {
            None => {
                let total: usize = redis::cmd("ZCARD")
                    .arg(OPEN_KEY)
                    .query_async(&mut conn)
                    .await
                    .map_err(be)?;
                let end = offset.saturating_add(limit).saturating_sub(1);
                let ids: Vec<String> = redis::cmd("ZRANGE")
                    .arg(OPEN_KEY)
                    .arg(offset as isize)
                    .arg(end as isize)
                    .query_async(&mut conn)
                    .await
                    .map_err(be)?;
                (ids, total)
            }
            Some(n) => {
                let ids: Vec<String> = redis::cmd("ZRANGE")
                    .arg(OPEN_KEY)
                    .arg(0)
                    .arg(-1)
                    .query_async(&mut conn)
                    .await
                    .map_err(be)?;
                let names: HashMap<String, String> = redis::cmd("HGETALL")
                    .arg(NAMES_KEY)
                    .query_async(&mut conn)
                    .await
                    .map_err(be)?;
                let matched: Vec<String> = ids
                    .into_iter()
                    .filter(|id| {
                        names
                            .get(id)
                            .is_some_and(|payload| payload.to_lowercase().contains(n))
                    })
                    .collect();
                let total = matched.len();
                let page = matched.into_iter().skip(offset).take(limit).collect();
                (page, total)
            }
        };
        let mut out = Vec::with_capacity(page_ids.len());
        for id in page_ids {
            // Deliberate ceiling: <= `limit` sequential reads per page; pipeline them
            // if lobby polling ever shows up hot in tracing.
            // A TTL-expired room may linger in the indexes; skip (and lazily drop) it.
            // `total` may transiently overcount those strays — the next poll self-heals.
            match self.read_room(&id).await? {
                Some(room) if room.phase == RoomPhase::Waiting => out.push(room),
                _ => {
                    let _: Result<i64, _> = redis::cmd("ZREM")
                        .arg(OPEN_KEY)
                        .arg(&id)
                        .query_async(&mut conn)
                        .await;
                    let _: Result<i64, _> = redis::cmd("HDEL")
                        .arg(NAMES_KEY)
                        .arg(&id)
                        .query_async(&mut conn)
                        .await;
                }
            }
        }
        Ok((out, total))
    }

    async fn bind_presence(
        &self,
        token: &str,
        room_id: &str,
        version: u64,
    ) -> Result<(), StoreError> {
        let mut conn = self.conn.clone();
        let _: i64 = service_fenced(BIND_PRESENCE_LUA)
            .key(presence_key(token))
            .key(format!("dm:account-erasure:{token}"))
            .key(SERVICE_EPOCH_KEY)
            .arg(room_id)
            .arg(version.to_string())
            .arg(PRESENCE_TTL.as_secs())
            .arg(&self.service_epoch)
            .invoke_async(&mut conn)
            .await
            .map_err(be)?;
        Ok(())
    }

    async fn presence_binding(&self, token: &str) -> Result<PresenceBinding, StoreError> {
        let mut conn = self.conn.clone();
        let room: Option<String> = redis::cmd("GET")
            .arg(presence_key(token))
            .query_async(&mut conn)
            .await
            .map_err(be)?;
        let Some(raw) = room else {
            return Ok(PresenceBinding::default());
        };
        let (version, id) = match raw.split_once(':') {
            Some((version, id)) => (version.parse().map_err(be)?, id),
            None => (0, raw.as_str()),
        };
        Ok(PresenceBinding {
            version,
            room_id: (!id.is_empty()).then(|| id.to_string()),
        })
    }

    async fn clear_presence(&self, token: &str, room_id: &str) -> Result<(), StoreError> {
        let mut conn = self.conn.clone();
        let _: i64 = service_fenced(CLEAR_PRESENCE_LUA)
            .key(presence_key(token))
            .key(SERVICE_EPOCH_KEY)
            .arg(room_id)
            .arg(PRESENCE_TTL.as_secs())
            .arg(&self.service_epoch)
            .invoke_async(&mut conn)
            .await
            .map_err(be)?;
        Ok(())
    }

    async fn mark_disconnected(
        &self,
        id: &str,
        seat: Pid,
        deadline_ms: u64,
    ) -> Result<Option<Room>, StoreError> {
        let mut conn = self.conn.clone();
        let script = service_fenced(MARK_DC_LUA);
        let mut inv = script.key(room_key(id));
        inv.key(DEADLINES_KEY)
            .key(SERVICE_EPOCH_KEY)
            .arg(seat)
            .arg(deadline_ms)
            .arg(id)
            .arg(&self.service_epoch);
        let status: String = inv.invoke_async(&mut conn).await.map_err(be)?;
        match status.as_str() {
            "ok" => self.read_room(id).await,
            _ => Ok(None), // missing OR not in-game — nothing to mark
        }
    }

    async fn clear_disconnected(&self, id: &str, seat: Pid) -> Result<Option<Room>, StoreError> {
        let mut conn = self.conn.clone();
        let script = service_fenced(CLEAR_DC_LUA);
        let mut inv = script.key(room_key(id));
        inv.key(DEADLINES_KEY)
            .key(SERVICE_EPOCH_KEY)
            .arg(seat)
            .arg(id)
            .arg(&self.service_epoch);
        let status: String = inv.invoke_async(&mut conn).await.map_err(be)?;
        match status.as_str() {
            "ok" => self.read_room(id).await,
            _ => Ok(None), // missing OR no deadline was set
        }
    }

    async fn claim_due_forfeits(&self, now_ms: u64) -> Result<Vec<(Room, Pid)>, StoreError> {
        let mut conn = self.conn.clone();
        let (next, due): (u64, Vec<(String, f64)>) = redis::cmd("ZSCAN")
            .arg(DEADLINES_KEY)
            .arg(
                self.forfeit_cursor
                    .load(std::sync::atomic::Ordering::Relaxed),
            )
            .arg("COUNT")
            .arg(64)
            .query_async(&mut conn)
            .await
            .map_err(be)?;
        self.forfeit_cursor
            .store(next, std::sync::atomic::Ordering::Relaxed);
        let mut out = Vec::new();
        for (id, deadline) in due {
            if deadline > now_ms as f64 {
                continue;
            }
            // Per-room atomic claim: only one reaper (across all instances) wins each room.
            let script = service_fenced(CLAIM_FORFEIT_LUA);
            let mut inv = script.key(room_key(&id));
            inv.key(DEADLINES_KEY)
                .key(SERVICE_EPOCH_KEY)
                .arg(now_ms)
                .arg(&id)
                .arg("due")
                .arg(&self.service_epoch);
            let claimed: Option<(String, HashMap<String, String>)> =
                match inv.invoke_async(&mut conn).await {
                    Ok(claimed) => claimed,
                    Err(_) => {
                        tracing::warn!("forfeit claim pending");
                        continue;
                    }
                };
            if let Some((winner, fields)) = claimed {
                let winner = winner.parse::<usize>().map_err(be)?;
                if winner >= 2 {
                    return Err(be("invalid forfeit winner"));
                }
                out.push((room_from_hash(&id, &fields), winner));
            }
        }
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    #[tokio::test]
    async fn retired_presence_cannot_replace_or_clear_a_new_binding() {
        let store = MemRoomStore::new();
        let old = store
            .create_room("member", "Member", "old", None)
            .await
            .unwrap();
        let new = store
            .create_room("member", "Member", "new", None)
            .await
            .unwrap();
        let old_version = old.binding_version("member").unwrap();
        let new_version = new.binding_version("member").unwrap();
        assert!(new_version > old_version);
        store
            .bind_presence("member", &new.id, new_version)
            .await
            .unwrap();
        store
            .bind_presence("member", &old.id, old_version)
            .await
            .unwrap();
        store.clear_presence("member", &old.id).await.unwrap();
        assert_eq!(
            store.lookup_presence("member").await.unwrap(),
            Some(new.id.clone())
        );
        store.clear_presence("member", &new.id).await.unwrap();
        assert_eq!(
            store.presence_binding("member").await.unwrap().version,
            new_version
        );
        store
            .bind_presence("member", &old.id, old_version)
            .await
            .unwrap();
        store
            .bind_presence("member", &new.id, new_version)
            .await
            .unwrap();
        assert!(store.lookup_presence("member").await.unwrap().is_none());
        let joined = store
            .join_room(&old.id, "guest", "Guest", None)
            .await
            .unwrap()
            .unwrap();
        assert!(joined.binding_version("guest").unwrap() > new_version);
        assert!(joined.revision > old.revision);
        let closed = store.close_room(&old.id).await.unwrap().unwrap();
        assert!(closed.revision > joined.revision);
        assert_eq!(
            closed.view_for("member").unwrap().binding_version,
            old_version.to_string()
        );
        assert_eq!(
            closed.view_for("member").unwrap().revision,
            closed.revision.to_string()
        );
    }
    use super::*;

    fn seed(store: &MemRoomStore, n: usize) -> Vec<String> {
        let mut ids = Vec::new();
        for i in 0..n {
            let name = if i % 10 == 0 {
                format!("tournament-{i:04}")
            } else {
                format!("room-{i:04}")
            };
            let mut room = new_room(
                &format!("host-{i}"),
                &format!("Player{i:04}"),
                &name,
                None,
                0,
            );
            // Deterministic, strictly increasing order for pagination assertions.
            room.created_ms = i as u64;
            room.id = format!("id-{i:04}");
            store
                .rooms
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .insert(room.id.clone(), room);
            ids.push(format!("id-{i:04}"));
        }
        ids
    }

    /// Pagination boundaries + search over a 1000-room lobby.
    #[tokio::test]
    async fn list_open_page_paginates_a_thousand_rooms() {
        let store = MemRoomStore::new();
        seed(&store, 1000);
        let (p1, total) = store.list_open_page(None, 0, 20).await.expect("p1");
        assert_eq!(total, 1000);
        assert_eq!(p1.len(), 20);
        // Oldest first.
        assert_eq!(p1.first().map(|r| r.id.clone()), Some("id-0000".into()));
        // Middle page is contiguous.
        let (p2, _) = store.list_open_page(None, 20, 20).await.expect("p2");
        assert_eq!(p2.first().map(|r| r.id.clone()), Some("id-0020".into()));
        // Last partial page + out-of-range page.
        let (last, _) = store.list_open_page(None, 990, 20).await.expect("last");
        assert_eq!(last.len(), 10);
        let (past, _) = store.list_open_page(None, 2000, 20).await.expect("past");
        assert!(past.is_empty());
    }

    /// MemStore's OWN host + phase guards, hit directly (bypassing the service
    /// pre-check that normally shadows them) — the twin of redis_room's Lua-guard test.
    #[tokio::test]
    async fn mem_set_room_password_guards_host_and_phase() {
        let store = MemRoomStore::new();
        let room = store
            .create_room("host-t", "Host", "guarded", Some("Abc123"))
            .await
            .expect("create");
        assert!(matches!(
            store
                .set_room_password(&room.id, "intruder-t", Some("Hij4ck"))
                .await,
            Err(StoreError::Conflict { .. })
        ));
        let updated = store
            .set_room_password(&room.id, "host-t", Some("Xyz789"))
            .await
            .expect("set")
            .expect("room");
        assert_eq!(updated.password.as_deref(), Some("Xyz789"));
        store.close_room(&room.id).await.expect("close");
        assert!(matches!(
            store.set_room_password(&room.id, "host-t", None).await,
            Err(StoreError::Conflict { .. })
        ));
    }

    /// `q` matches room name AND host display name, case-insensitively; total
    /// counts the filtered set, not the whole lobby.
    #[tokio::test]
    async fn list_open_page_searches_name_and_host() {
        let store = MemRoomStore::new();
        seed(&store, 100);
        let (hits, total) = store
            .list_open_page(Some("TOURNAMENT"), 0, 50)
            .await
            .expect("search");
        assert_eq!(total, 10);
        assert!(hits.iter().all(|r| r.name.starts_with("tournament-")));
        // Host-name match.
        let (host_hits, host_total) = store
            .list_open_page(Some("player0042"), 0, 50)
            .await
            .expect("host");
        assert_eq!(host_total, 1);
        assert_eq!(host_hits[0].id, "id-0042");
        // Search paginates too.
        let (page2, t2) = store
            .list_open_page(Some("tournament"), 5, 5)
            .await
            .expect("page2");
        assert_eq!(t2, 10);
        assert_eq!(page2.len(), 5);
        // Non-Waiting rooms never appear.
        if let Some(r) = store
            .rooms
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .get_mut("id-0000")
        {
            r.phase = RoomPhase::Selecting;
        }
        let (_, after) = store.list_open_page(None, 0, 1).await.expect("after");
        assert_eq!(after, 99);
    }
    #[tokio::test]
    async fn active_count_reads_authoritative_phases_without_mutating_rooms() {
        let store = MemRoomStore::new();
        let closed = store
            .create_room("closed", "Host", "Closed", None)
            .await
            .unwrap();
        store.close_room(&closed.id).await.unwrap();
        let room = store
            .create_room("host", "Host", "Active", None)
            .await
            .unwrap();
        store
            .join_room(&room.id, "guest", "Guest", None)
            .await
            .unwrap();
        for seat in 0..2 {
            store
                .set_deck(&room.id, seat, Some("fixture".into()))
                .await
                .unwrap();
            store.set_ready(&room.id, seat, true).await.unwrap();
        }
        assert_eq!(store.count_in_game().await.unwrap(), 0);
        store.mark_in_game(&room.id, "match").await.unwrap();
        let before = serde_json::to_value(store.get_room(&room.id).await.unwrap()).unwrap();
        assert_eq!(store.count_in_game().await.unwrap(), 1);
        assert_eq!(store.count_in_game().await.unwrap(), 1);
        assert_eq!(
            serde_json::to_value(store.get_room(&room.id).await.unwrap()).unwrap(),
            before
        );
        store.mark_finished(&room.id).await.unwrap();
        assert_eq!(store.count_in_game().await.unwrap(), 0);
    }
}
