//! Online play over WebSocket. Thin delivery: the socket loop parses
//! [`ClientMsg`] frames and delegates every decision to [`live_match::LiveService`]; outcomes
//! come back through the live bus (even for sockets on this instance) and are delivered by
//! [`spawn_deliverer`], which enriches card display in each socket's own language.
//!
//! A live socket is an OS fd — it lives on exactly one instance and is registered in this
//! instance's [`LocalSockets`] (in-process by nature; the durable state — rooms, matches —
//! lives in Redis via `live-match`).

use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, RwLock};

use crate::rate_limit::{Budget, require};
use crate::socket_lease::{AccountGate, SocketLease};
#[cfg(test)]
use crate::socket_queue::SocketReceiver;
use crate::socket_queue::{self, CloseReason, SocketSender};
use axum::Json;
use axum::extract::ws::{Message, WebSocket, WebSocketUpgrade};
use axum::extract::{Query, State};
use axum::response::IntoResponse;
use opentelemetry::KeyValue;
use serde::{Deserialize, Serialize};
use std::time::{Duration, Instant};
use tracing::Instrument;

use engine_core::Pid;
use live_match::{
    BusEvent, ClientMsg, ErrorCode, GameResync, LiveError, LogEntry, Room, RoomSummary, RoomView,
    SeatView, StepOutput,
};

use super::auth::AuthUser;
use super::display::{CardDisplay, MatchState, enrich};
use crate::error::ApiError;
use crate::state::AppState;
use axum::http::StatusCode;

/// Room titles are server-capped (the lobby list is a server projection; clients mirror
/// this limit for UX only).
const ROOM_NAME_MAX_CHARS: usize = 30;

// ── wire: server → client ─────────────────────────────────────────────────────

/// One outbound WebSocket frame. Internally tagged like [`ClientMsg`]; the embedded
/// [`MatchState`] is the same shape the hotseat HTTP endpoints serve.
#[derive(Debug, Serialize)]
#[serde(tag = "type")]
pub(crate) enum ServerMsg {
    SyncStatus {
        state: SyncState,
    },
    Synchronized {
        #[serde(skip_serializing_if = "Option::is_none")]
        service_epoch: Option<uuid::Uuid>,
        room_binding_version: String,
        room_id: Option<String>,
        sync_token: String,
    },
    /// `Hello` accepted: the session is authenticated.
    Hello {
        display_name: String,
        room_binding_version: String,
        room_id: Option<String>,
    },
    RoomState {
        room: RoomView,
    },
    /// The room closed before its match started (a member left); return to the lobby.
    RoomClosed {
        room_id: String,
    },
    /// The match just started; `state` is YOUR seat's masked initial board. `nonce` is the
    /// starting step counter (the store version) — the client must not assume a constant.
    MatchStarted {
        room_id: String,
        match_id: String,
        your_seat: Pid,
        state: MatchState,
        nonce: u64,
        #[serde(skip_serializing_if = "is_false")]
        text_review_required: bool,
    },
    /// A step committed (or paused on a decision); `state` is YOUR seat's masked board.
    /// `fault` is present only for the seat whose input the engine abandoned, on the push
    /// carrying the part of that step which committed anyway — the board and the failure are
    /// one frame so the client cannot apply one without the other.
    State {
        room_id: String,
        state: MatchState,
        nonce: u64,
        #[serde(skip_serializing_if = "Option::is_none")]
        fault: Option<StepFault>,
        #[serde(skip_serializing_if = "is_false")]
        text_review_required: bool,
    },
    /// Log entries appended by the last committed step (same incremental contract as the
    /// hotseat `/log?since=` endpoint).
    LogDelta {
        room_id: String,
        match_id: String,
        entries: Vec<live_match::VisibleLogEntry>,
        cards: HashMap<String, CardDisplay>,
        #[serde(skip_serializing_if = "is_false")]
        text_review_required: bool,
    },
    /// The opponent's connection dropped mid-game; they forfeit in `grace_secs` unless back.
    OpponentLeft {
        room_id: String,
        revision: String,
        grace_secs: u32,
    },
    /// The opponent reconnected within the grace.
    OpponentBack {
        room_id: String,
        revision: String,
    },
    Error {
        code: ErrorCode,
        message: String,
        /// Structured deck-restriction details (present only on `DeckRestricted`).
        #[serde(skip_serializing_if = "Vec::is_empty")]
        violations: Vec<restriction::Violation>,
    },
    Pong,
}

#[derive(Clone, Copy, Debug, Serialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum SyncState {
    Reconnecting,
    Synchronizing,
    Failed,
}

fn is_false(value: &bool) -> bool {
    !value
}

impl ServerMsg {
    fn with_text_review_required(mut self, required: bool) -> Self {
        match &mut self {
            Self::MatchStarted {
                text_review_required,
                ..
            }
            | Self::State {
                text_review_required,
                ..
            }
            | Self::LogDelta {
                text_review_required,
                ..
            } => *text_review_required = required,
            _ => {}
        }
        self
    }
}

fn live_cards(
    result: Result<HashMap<String, CardDisplay>, ApiError>,
) -> (HashMap<String, CardDisplay>, bool) {
    match super::display::recover_card_delivery(result) {
        Ok(delivery) => delivery,
        Err(error) => {
            tracing::warn!(status = %error.0, message = %error.1, "live card display unavailable");
            (HashMap::new(), false)
        }
    }
}

/// The failure that travels WITH a board: the seat's step was abandoned, and the push it rides on
/// is the half of that step which committed. Same `code`/`message` pair an `Error` frame carries,
/// so the client keeps one error shape however the news arrives.
#[derive(Debug, Serialize)]
pub(crate) struct StepFault {
    code: ErrorCode,
    message: String,
}

// ── this instance's live sockets ──────────────────────────────────────────────

type SocketLifecycle = tokio::sync::Mutex<()>;

/// One registered socket's identity, delivery language, and writer channel.
pub(crate) struct SocketEntry {
    recovery_ready: std::sync::atomic::AtomicBool,
    recovery_room: RwLock<Option<String>>,
    lifecycle: Arc<SocketLifecycle>,
    synced_generation: AtomicU64,
    sync_token: RwLock<Option<String>>,
    /// The member's user id (uuid string) — presence/seats/reconnect key on it, so the same
    /// account resumes its game from ANY device.
    pub(crate) token: String,
    closed: Arc<tokio::sync::Notify>,
    /// Display-name snapshot at connect time (DB truth; a rename applies on reconnect).
    pub(crate) display_name: String,
    pub(crate) lang: RwLock<String>,
    pub(crate) tx: SocketSender,
}

/// The sockets physically connected to THIS instance, keyed by an instance-local id. The
/// same token may appear under several ids (multiple tabs) — deliveries fan out to all.
#[derive(Default)]
pub(crate) struct LocalSockets {
    recovery_gate: tokio::sync::Mutex<()>,
    map: RwLock<HashMap<u64, Arc<SocketEntry>>>,
    next_id: AtomicU64,
    // A pre-deletion Hello can finish attaching after its other sockets are revoked.
    revoked: RwLock<HashSet<String>>,
    lifecycles: RwLock<HashMap<String, std::sync::Weak<SocketLifecycle>>>,
}

impl LocalSockets {
    pub(crate) fn new() -> Self {
        Self::default()
    }

    fn lifecycle(&self, token: &str) -> Arc<SocketLifecycle> {
        let mut lifecycles = self.lifecycles.write().unwrap_or_else(|e| e.into_inner());
        lifecycles.retain(|_, gate| gate.strong_count() > 0);
        if let Some(gate) = lifecycles.get(token).and_then(std::sync::Weak::upgrade) {
            return gate;
        }
        let gate = Arc::new(SocketLifecycle::new(()));
        lifecycles.insert(token.to_owned(), Arc::downgrade(&gate));
        gate
    }

    pub(crate) async fn revoke(&self, token: &str) {
        let mut revoked = self.revoked.write().unwrap_or_else(|e| e.into_inner());
        revoked.insert(token.to_owned());
        let mut sockets = self.map.write().unwrap_or_else(|e| e.into_inner());
        sockets.retain(|_, socket| {
            if socket.token == token {
                socket.closed.notify_one();
                false
            } else {
                true
            }
        });
    }

    fn register(&self, entry: Arc<SocketEntry>) -> u64 {
        let id = self.next_id.fetch_add(1, Ordering::Relaxed);
        let revoked = self.revoked.read().unwrap_or_else(|e| e.into_inner());
        if revoked.contains(&entry.token) {
            entry.closed.notify_one();
            return id;
        }

        self.map
            .write()
            .unwrap_or_else(|e| e.into_inner())
            .insert(id, entry);
        id
    }

    fn unregister(&self, id: u64) {
        self.map
            .write()
            .unwrap_or_else(|e| e.into_inner())
            .remove(&id);
    }

    /// Whether ANY socket for `token` is still connected to this instance (multi-tab).
    fn has_token(&self, token: &str) -> bool {
        self.map
            .read()
            .unwrap_or_else(|e| e.into_inner())
            .values()
            .any(|e| e.token == token)
    }

    /// Snapshot the current entries (cheap Arc clones) for a delivery pass.
    fn snapshot(&self) -> Vec<Arc<SocketEntry>> {
        self.map
            .read()
            .unwrap_or_else(|e| e.into_inner())
            .values()
            .cloned()
            .collect()
    }
}

#[derive(Default)]
struct SocketConnection {
    entry: Option<Arc<SocketEntry>>,
    reg_id: Option<u64>,
    room_id: Option<String>,
    account_lease: Option<SocketLease>,
}

impl SocketConnection {
    async fn attach(&mut self, s: &AppState, sock: Arc<SocketEntry>) -> Result<(), LiveError> {
        let _lifecycle = sock.lifecycle.clone().lock_owned().await;
        let _shared = AccountGate::acquire(&s.rate_limiter, &sock.token)
            .await
            .map_err(|e| LiveError::new(ErrorCode::ProtectionUnavailable, e.1))?;
        tokio::time::timeout(Duration::from_secs(10), self.attach_guarded(s, sock))
            .await
            .map_err(|_| {
                LiveError::new(ErrorCode::ProtectionUnavailable, "protection_unavailable")
            })?
    }

    async fn attach_guarded(
        &mut self,
        s: &AppState,
        sock: Arc<SocketEntry>,
    ) -> Result<(), LiveError> {
        self.entry = Some(sock.clone());
        self.account_lease = Some(SocketLease::pending(
            s.rate_limiter.clone(),
            vec![Budget::new("connections-account", &sock.token, 4, 30)],
        ));
        self.account_lease
            .as_mut()
            .expect("pending lease")
            .activate(sock.closed.clone())
            .await
            .map_err(|e| {
                LiveError::new(
                    if e.0 == StatusCode::TOO_MANY_REQUESTS {
                        ErrorCode::RateLimited
                    } else {
                        ErrorCode::ProtectionUnavailable
                    },
                    e.1,
                )
            })?;
        let binding = s.live.presence_binding(&sock.token).await?;
        let _ = sock.tx.send(ServerMsg::Hello {
            display_name: sock.display_name.clone(),
            room_binding_version: binding.version.to_string(),
            room_id: binding.room_id,
        });
        if s.live.account_blocked(&sock.token).await? {
            return Err(LiveError::new(ErrorCode::Unauthorized, "account deleted"));
        }
        self.reg_id = Some(s.local_sockets.register(sock.clone()));
        s.metrics.ws_connections.add(1, &[]);
        synchronize_socket(s, &sock, &mut self.room_id).await;
        Ok(())
    }

    async fn close(mut self, s: &AppState) -> Result<(), LiveError> {
        let _lifecycle = match &self.entry {
            Some(sock) => Some(sock.lifecycle.clone().lock_owned().await),
            None => None,
        };
        if let Some(id) = self.reg_id {
            let _recovery = s.local_sockets.recovery_gate.lock().await;
            s.local_sockets.unregister(id);
            s.metrics.ws_connections.add(-1, &[]);
        }
        if let Some(sock) = &self.entry {
            loop {
                let result = async {
                    let _shared = AccountGate::acquire(&s.rate_limiter, &sock.token)
                        .await
                        .map_err(|e| LiveError::new(ErrorCode::ProtectionUnavailable, e.1))?;
                    if let Some(lease) = self.account_lease.as_mut() {
                        lease
                            .release()
                            .await
                            .map_err(|e| LiveError::new(ErrorCode::ProtectionUnavailable, e.1))?;
                    }
                    self.account_lease = None;
                    tokio::time::timeout(Duration::from_secs(10), async {
                        if !s.local_sockets.has_token(&sock.token)
                            && !s
                                .rate_limiter
                                .connected_elsewhere(&sock.token)
                                .await
                                .map_err(|e| {
                                    LiveError::new(ErrorCode::ProtectionUnavailable, e.1)
                                })?
                            && let Some(rid) = s.live.presence_binding(&sock.token).await?.room_id
                        {
                            s.live.handle_disconnect(&sock.token, &rid).await?;
                        }
                        Ok::<_, LiveError>(())
                    })
                    .await
                    .map_err(|_| {
                        LiveError::new(ErrorCode::ProtectionUnavailable, "protection_unavailable")
                    })?
                }
                .await;
                if result.is_ok() {
                    break;
                }
                // Retain the admitted connection's slot until its cleanup succeeds.
                tokio::time::sleep(Duration::from_secs(1)).await;
            }
        }
        Ok(())
    }
}

// ── the WS endpoint ───────────────────────────────────────────────────────────

/// GET `/v1/ws` — upgrade and run the connection.
pub(crate) async fn ws(
    State(s): State<AppState>,
    axum::extract::ConnectInfo(addr): axum::extract::ConnectInfo<std::net::SocketAddr>,
    ws: WebSocketUpgrade,
) -> Result<impl IntoResponse, ApiError> {
    let permit = s
        .rate_limiter
        .sockets
        .clone()
        .try_acquire_owned()
        .map_err(|_| crate::rate_limit::busy())?;
    let (tx, rx) = socket_queue::channel();
    let ip = addr.ip().to_string();
    let lease = SocketLease::acquire(
        s.rate_limiter.clone(),
        vec![
            Budget::new("connections-service", "all", 256, 30),
            Budget::new("connections-ip", &ip, 128, 30),
        ],
        tx.closed.clone(),
    )
    .await?;
    Ok(ws
        .read_buffer_size(8192)
        .write_buffer_size(0)
        .max_frame_size(65536)
        .max_message_size(65536)
        .max_write_buffer_size(8 * 1024 * 1024)
        .on_upgrade(move |socket| async move {
            let (_permit, _lease) = (permit, lease);
            handle_socket(s, socket, tx, rx, ip).await;
        }))
}

async fn handle_socket(
    s: AppState,
    socket: WebSocket,
    tx: SocketSender,
    rx: crate::socket_queue::SocketReceiver,
    ip: String,
) {
    let (sink, mut stream) = futures_util::StreamExt::split(socket);
    let mut writer = tokio::spawn(rx.write_to(sink));
    let mut writer_done = false;
    let auth_deadline = tokio::time::Instant::now() + Duration::from_secs(10);
    let mut received = std::collections::VecDeque::new();
    let mut connection = SocketConnection::default();

    loop {
        let frame = tokio::select! {
            incoming = futures_util::StreamExt::next(&mut stream) => incoming,
            _ = &mut writer => { writer_done = true; break; },
            _ = tx.closed.notified() => break,
            _ = tokio::time::sleep_until(auth_deadline), if connection.entry.is_none() => break,
        };
        let Some(Ok(frame)) = frame else {
            break;
        };
        if tx.terminating() || matches!(frame, Message::Close(_)) {
            break;
        }
        let now = Instant::now();
        while received
            .front()
            .is_some_and(|t| now.duration_since(*t) >= Duration::from_secs(60))
        {
            received.pop_front();
        }
        if received.len() >= 120 {
            tx.terminate(CloseReason::Limited);
            break;
        }
        received.push_back(now);
        if let Err(e) = require(
            &s.rate_limiter,
            &[
                Budget::new("ws-message-service", "all", 12000, 60),
                Budget::new("ws-message-ip", &ip, 6000, 60),
            ],
        )
        .await
        {
            if e.0.is_server_error() {
                mark_ws_error(
                    &tracing::info_span!("ws.message", r#type = "Admission"),
                    ErrorCode::ProtectionUnavailable,
                );
            }
            tx.terminate(CloseReason::from_status(e.0));
            break;
        }
        let text = match frame {
            Message::Text(t) => t,
            Message::Close(_) => break,
            _ => continue, // binary/ping/pong frames are not part of the protocol
        };
        let envelope = match serde_json::from_str::<ClientEnvelope>(&text) {
            Ok(m) => m,
            Err(e) => {
                let _ = tx.send(ServerMsg::Error {
                    code: ErrorCode::BadMessage,
                    message: format!("undecodable message: {e}"),
                    violations: Vec::new(),
                });
                continue;
            }
        };

        let msg = envelope.message;
        let span = tracing::info_span!(
            "ws.message",
            r#type = msg_type(&msg),
            match_id = tracing::field::Empty
        );

        // Count EVERY inbound message (incl. the pre-auth Hello below, which never
        // reaches the instrumented dispatch).
        s.metrics
            .ws_messages
            .add(1, &[KeyValue::new("type", msg_type(&msg))]);

        // First frame must be Hello; afterwards Hello is a no-op re-auth.
        let Some(sock) = &connection.entry else {
            if let ClientMsg::Hello { token, lang } = msg {
                let authenticated = tokio::time::timeout_at(
                    auth_deadline,
                    async {
                        let user = authenticate_hello(&s, &token).await?;
                        let sock = Arc::new(SocketEntry {
                            recovery_ready: std::sync::atomic::AtomicBool::new(false),
                            recovery_room: RwLock::new(None),
                            synced_generation: AtomicU64::new(0),
                            sync_token: RwLock::new(None),
                            token: user.id.to_string(),
                            closed: tx.closed.clone(),
                            lifecycle: s.local_sockets.lifecycle(&user.id.to_string()),
                            display_name: user.display_name,
                            lang: RwLock::new(lang),
                            tx: tx.clone(),
                        });
                        connection.attach(&s, sock).await
                    }
                    .instrument(span.clone()),
                )
                .await;
                match authenticated {
                    Err(_) => {
                        mark_ws_error(&span, ErrorCode::ProtectionUnavailable);
                        break;
                    }
                    Ok(Err(e)) => {
                        mark_ws_error(&span, e.code);
                        if connection.entry.is_some()
                            || matches!(
                                e.code,
                                ErrorCode::RateLimited | ErrorCode::ProtectionUnavailable
                            )
                        {
                            tx.terminate(if matches!(e.code, ErrorCode::RateLimited) {
                                CloseReason::Limited
                            } else if matches!(e.code, ErrorCode::Unauthorized) {
                                CloseReason::AuthRequired
                            } else {
                                CloseReason::Unavailable
                            });
                            break;
                        }
                        let _ = tx.send(ServerMsg::Error {
                            code: e.code,
                            message: e.message,
                            violations: e.violations,
                        });
                    }
                    Ok(Ok(())) => {}
                }
            } else {
                let _ = tx.send(ServerMsg::Error {
                    code: ErrorCode::NotAuthed,
                    message: "send Hello first".into(),
                    violations: Vec::new(),
                });
            }
            continue;
        };

        let admitted = require(
            &s.rate_limiter,
            &[Budget::new("ws-account", &sock.token, 360, 60)],
        )
        .await;
        let admitted = match admitted {
            Ok(())
                if matches!(
                    msg,
                    ClientMsg::Act { .. } | ClientMsg::Answer { .. } | ClientMsg::LeaveMatch { .. }
                ) =>
            {
                require(
                    &s.rate_limiter,
                    &[Budget::new(
                        "ws-match-account",
                        &format!(
                            "{}:{}",
                            sock.token,
                            connection.room_id.as_deref().unwrap_or("none")
                        ),
                        180,
                        60,
                    )],
                )
                .await
            }
            other => other,
        };
        if let Err(e) = admitted {
            if matches!(msg, ClientMsg::RecoveryReady { .. } | ClientMsg::Resync) {
                let _ = tx.send(ServerMsg::SyncStatus {
                    state: SyncState::Failed,
                });
            }
            let code = if e.0 == StatusCode::TOO_MANY_REQUESTS {
                ErrorCode::RateLimited
            } else {
                ErrorCode::ProtectionUnavailable
            };
            mark_ws_error(&span, code);
            let _ = tx.send(ServerMsg::Error {
                code,
                message: e.1,
                violations: vec![],
            });
            continue;
        }
        // One span per inbound message (a connection-long span would be
        // useless); engine/store work becomes child spans of this one.
        handle_msg(
            &s,
            sock,
            &mut connection.room_id,
            msg,
            envelope.sync_token.as_deref(),
        )
        .instrument(span)
        .await;
    }

    if let Some(socket) = &connection.entry {
        socket.recovery_ready.store(false, Ordering::Release);
    }
    if tx.terminating() && !writer_done {
        let _ = tokio::time::timeout(Duration::from_secs(11), &mut writer).await;
    }
    writer.abort();
    if let Err(error) = connection.close(&s).await {
        tracing::warn!(code = ?error.code, "failed to finish socket disconnect");
    }
}

#[derive(Deserialize)]
struct ClientEnvelope {
    #[serde(flatten)]
    message: ClientMsg,
    #[serde(default)]
    sync_token: Option<String>,
}

/// Resolve a Hello JWT into a verified member row. Two gates, both fatal for
/// the connection attempt: a bad/expired session → `Unauthorized`; an unverified email →
/// `EmailUnverified` (the hard PvP gate — resend from account settings).
async fn authenticate_hello(s: &AppState, jwt: &str) -> Result<entity::users::Model, LiveError> {
    let claims = auth::verify_session(&s.jwt_keys, jwt)
        .map_err(|_| LiveError::new(ErrorCode::Unauthorized, "log in to play online"))?;
    let id = uuid::Uuid::parse_str(&claims.sub)
        .map_err(|_| LiveError::new(ErrorCode::Unauthorized, "log in to play online"))?;
    let user = s
        .uow
        .user_repo()
        .find_by_id(id)
        .await
        .map_err(|_| LiveError::new(ErrorCode::Internal, "account lookup failed"))?
        .ok_or_else(|| LiveError::new(ErrorCode::Unauthorized, "log in to play online"))?;
    if !user.email_verified {
        return Err(LiveError::new(
            ErrorCode::EmailUnverified,
            "verify your email to play online",
        ));
    }
    Ok(user)
}

/// Caller holds the socket lifecycle lock so recovery notices cannot overtake completion.
async fn synchronize_socket(s: &AppState, sock: &Arc<SocketEntry>, room_id: &mut Option<String>) {
    {
        let _recovery = s.local_sockets.recovery_gate.lock().await;
        sock.recovery_ready.store(false, Ordering::Release);
        sock.synced_generation.store(0, Ordering::Release);
        *sock.sync_token.write().unwrap_or_else(|e| e.into_inner()) = None;
        *sock
            .recovery_room
            .write()
            .unwrap_or_else(|e| e.into_inner()) = None;
    }
    let subscription = *s.live_bus.subscription().borrow();
    if !subscription.connected {
        mark_ws_error(&tracing::Span::current(), ErrorCode::ProtectionUnavailable);
        let _ = sock.tx.send(ServerMsg::SyncStatus {
            state: SyncState::Reconnecting,
        });
        return;
    }
    let result = tokio::time::timeout(std::time::Duration::from_secs(10), async {
        let (binding, current) = s.live.synchronize(&sock.token, room_id.as_deref()).await?;
        let recovering = current.as_ref().and_then(|current| {
            (current.room.phase == live_match::RoomPhase::Recovering)
                .then(|| current.room.id.clone())
        });
        if let Some(current) = current {
            *room_id = Some(current.room.id.clone());
            if let Some(room) = current.room.view_for(&sock.token) {
                sock.tx
                    .send_snapshot(ServerMsg::RoomState { room })
                    .await
                    .map_err(|_| {
                        LiveError::new(ErrorCode::ProtectionUnavailable, "resource_busy")
                    })?;
            }
            if let Some(game) = current.game {
                tracing::Span::current().record("match_id", game.match_id.as_str());
                send_match_snapshot(s, sock, &game).await.map_err(|_| {
                    LiveError::new(ErrorCode::ProtectionUnavailable, "resource_busy")
                })?;
            }
        } else {
            *room_id = None;
        }
        let after = s.live.presence_binding(&sock.token).await?;
        if after.version != binding.version || after.room_id != binding.room_id {
            return Err(LiveError::new(
                ErrorCode::Internal,
                "live synchronization changed",
            ));
        }
        Ok((binding, recovering))
    })
    .await;
    let current = *s.live_bus.subscription().borrow();
    if current != subscription {
        if !current.connected {
            mark_ws_error(&tracing::Span::current(), ErrorCode::ProtectionUnavailable);
        }
        let _ = sock.tx.send(ServerMsg::SyncStatus {
            state: if current.connected {
                SyncState::Failed
            } else {
                SyncState::Reconnecting
            },
        });
        return;
    }
    match result {
        Ok(Ok((binding, recovering))) => {
            let token = uuid::Uuid::new_v4().to_string();
            if sock
                .tx
                .send_snapshot(ServerMsg::Synchronized {
                    service_epoch: s.service_epoch,
                    room_binding_version: binding.version.to_string(),
                    room_id: binding.room_id,
                    sync_token: token.clone(),
                })
                .await
                .is_ok()
            {
                {
                    let _recovery = s.local_sockets.recovery_gate.lock().await;
                    *sock.sync_token.write().unwrap_or_else(|e| e.into_inner()) = Some(token);
                    sock.synced_generation
                        .store(subscription.generation, Ordering::Release);
                    *sock
                        .recovery_room
                        .write()
                        .unwrap_or_else(|e| e.into_inner()) = recovering;
                }
            }
        }
        failure => {
            use tracing_opentelemetry::OpenTelemetrySpanExt;
            tracing::Span::current()
                .set_status(opentelemetry::trace::Status::error("ws_sync_failed"));
            tracing::warn!(ops_event = "ws_sync_failed", ?failure);
            let _ = sock.tx.send(ServerMsg::SyncStatus {
                state: SyncState::Failed,
            });
        }
    }
}

async fn advance_service_recovery(s: &AppState) {
    let result = tokio::time::timeout(Duration::from_secs(2), async {
        let _gate = s.local_sockets.recovery_gate.lock().await;
        let subscription = *s.live_bus.subscription().borrow();
        if !subscription.connected {
            return Ok(());
        }
        let sockets = s.local_sockets.snapshot();
        let room_ids: HashSet<_> = sockets
            .iter()
            .filter_map(|socket| {
                socket
                    .recovery_room
                    .read()
                    .unwrap_or_else(|e| e.into_inner())
                    .clone()
            })
            .collect();
        for room_id in room_ids {
            let room = s.live.get_room(&room_id).await?;
            if *s.live_bus.subscription().borrow() != subscription {
                return Ok(());
            }
            if let Some(room) = &room
                && room.phase == live_match::RoomPhase::Recovering
            {
                let both = room.seats.iter().all(|seat| {
                    seat.as_ref().is_some_and(|seat| {
                        sockets.iter().any(|socket| {
                            socket.token == seat.token
                                && !socket.tx.terminating()
                                && socket.recovery_ready.load(Ordering::Acquire)
                                && socket.synced_generation.load(Ordering::Acquire)
                                    == subscription.generation
                                && socket
                                    .recovery_room
                                    .read()
                                    .unwrap_or_else(|e| e.into_inner())
                                    .as_deref()
                                    == Some(&room_id)
                        })
                    })
                });
                if both {
                    s.live.resume_recovering(room).await?;
                }
                continue;
            }
            if let Some(room) = room {
                deliver_room_views(s, &room).await;
            }
            for socket in &sockets {
                let mut observed = socket
                    .recovery_room
                    .write()
                    .unwrap_or_else(|e| e.into_inner());
                if observed.as_deref() == Some(&room_id) {
                    *observed = None;
                }
            }
        }
        Ok::<(), LiveError>(())
    })
    .await;
    if !matches!(result, Ok(Ok(()))) {
        tracing::warn!("room recovery resume pending");
    }
}

/// Push one seat's full match snapshot (MatchStarted + the whole log) to a single socket —
/// the reconnect/resync path. Same per-seat gating as the live deliverer.
async fn send_match_snapshot(
    s: &AppState,
    sock: &Arc<SocketEntry>,
    game: &GameResync,
) -> Result<(), ()> {
    let lang = sock.lang.read().unwrap_or_else(|e| e.into_inner()).clone();
    let seat = game.seat;
    let view = &game.proj.views[seat];
    let (cards, required) = live_cards(enrich(s, &view.card_ids, &lang).await);
    if sock
        .tx
        .send_snapshot(snapshot_frame(game, cards).with_text_review_required(required))
        .await
        .is_err()
    {
        return Err(());
    }
    for chunk in game.log.chunks(32) {
        let mut ids = std::collections::HashSet::new();
        for e in chunk {
            live_match::collect_event_ids(
                &e.events.project(engine_core::EventViewer::Seat(seat)),
                &mut ids,
            );
        }
        let (cards, text_review_required) = live_cards(enrich(s, &ids, &lang).await);
        if sock
            .tx
            .send_snapshot(ServerMsg::LogDelta {
                room_id: game.room_id.clone(),
                match_id: game.match_id.clone(),
                entries: chunk
                    .iter()
                    .map(|entry| entry.project(engine_core::EventViewer::Seat(seat)))
                    .collect(),
                cards,
                text_review_required,
            })
            .await
            .is_err()
        {
            return Err(());
        }
    }
    Ok(())
}

/// Build the reconnect frame from the same seat projection used for enrichment.
fn snapshot_frame(game: &GameResync, cards: HashMap<String, CardDisplay>) -> ServerMsg {
    let seat = game.seat;
    let view = &game.proj.views[seat];
    let output = &game.proj.output;
    let (decision, legal_actions, action_costs) = output.gate_for_seat(seat);
    let pending_chooser = output.decision.as_ref().map(|d| d.chooser);
    let pending_intent = output.pending_intent_for_seat(seat);
    let state = MatchState {
        revision: None,
        text_review_required: false,
        match_id: game.match_id.clone(),
        to_act: output.to_act,
        view: view.view.clone(),
        // A snapshot RE-BASES the client: it claims no predecessor, so whatever board cursor
        // the client had is replaced by this one and its stale queue is dropped.
        board_seq: output.board_seq,
        board_base_seq: 0,
        board_deltas: Vec::new(),
        handover: None,
        decision,
        pending_chooser,
        pending_attack: output
            .decision
            .as_ref()
            .is_some_and(|d| d.prompt.attack.is_some()),
        pending_intent,
        legal_actions,
        action_costs,
        winner: output.winner(),
        result: output.result,
        cards,
        events: Vec::new(), // a snapshot has no step to animate
        in_flight_events: output
            .in_flight_events
            .project(engine_core::EventViewer::Seat(seat)),
        in_flight_from: 0,
        steps_committed: 0,
        bot_steps: Vec::new(), // online play has no bot (hotseat only)
        replay_id: None,       // online replays are reached via "my replays", not inline
        opening_committed: output.opening_committed,
        // Online reports an abandoned step on the ENVELOPE (`ServerMsg::State`'s `fault`); a
        // snapshot is not a step and never carries one.
        fault: None,
    };
    ServerMsg::MatchStarted {
        room_id: game.room_id.clone(),
        match_id: game.match_id.clone(),
        your_seat: seat,
        state,
        nonce: game.nonce,
        text_review_required: false,
    }
}

/// Dispatch one authenticated client message. Errors go straight back on THIS socket;
/// successful outcomes arrive via the bus → deliverer (uniform for both seats).
async fn handle_msg(
    s: &AppState,
    sock: &Arc<SocketEntry>,
    room_id: &mut Option<String>,
    msg: ClientMsg,
    sync_token: Option<&str>,
) {
    if let Ok(id) = uuid::Uuid::parse_str(&sock.token) {
        match s.uow.user_repo().find_by_id(id).await {
            Ok(None) => {
                sock.closed.notify_one();
                return;
            }
            Err(_) => {
                mark_ws_error(&tracing::Span::current(), ErrorCode::Internal);
                let _ = sock.tx.send(ServerMsg::SyncStatus {
                    state: SyncState::Failed,
                });
                return;
            }
            Ok(Some(_)) => {}
        }
    }
    match s.live.account_blocked(&sock.token).await {
        Ok(false) => {}
        blocked => {
            if blocked.is_err() {
                mark_ws_error(&tracing::Span::current(), ErrorCode::ProtectionUnavailable);
            }
            sock.closed.notify_one();
            return;
        }
    }
    if !matches!(
        msg,
        ClientMsg::Hello { .. }
            | ClientMsg::SetLang { .. }
            | ClientMsg::Ping
            | ClientMsg::Resync
            | ClientMsg::RecoveryReady { .. }
    ) {
        let subscription = *s.live_bus.subscription().borrow();
        if !subscription.connected
            || sock.synced_generation.load(Ordering::Acquire) != subscription.generation
        {
            if !subscription.connected {
                mark_ws_error(&tracing::Span::current(), ErrorCode::ProtectionUnavailable);
            }
            let _ = sock.tx.send(ServerMsg::SyncStatus {
                state: if subscription.connected {
                    SyncState::Synchronizing
                } else {
                    SyncState::Reconnecting
                },
            });
            return;
        }
        let valid_token = matches!((sync_token, sock.sync_token.read()
            .unwrap_or_else(|e| e.into_inner()).as_deref()),
            (Some(incoming), Some(current)) if incoming == current);
        if !valid_token {
            let _recovery = s.local_sockets.recovery_gate.lock().await;
            sock.synced_generation.store(0, Ordering::Release);
            *sock.sync_token.write().unwrap_or_else(|e| e.into_inner()) = None;
            let _ = sock.tx.send(ServerMsg::Error {
                code: ErrorCode::Conflict,
                message: "synchronize before sending another input".into(),
                violations: Vec::new(),
            });
            let _ = sock.tx.send(ServerMsg::SyncStatus {
                state: SyncState::Synchronizing,
            });
            return;
        }
    }
    let requested_room = msg
        .bound_room_id()
        .map(str::to_owned)
        .or_else(|| room_id.clone());
    let send_err = |e: LiveError| {
        mark_ws_error(&tracing::Span::current(), e.code);
        let _ = sock.tx.send(ServerMsg::Error {
            code: e.code,
            message: e.message,
            violations: e.violations,
        });
    };
    match msg {
        ClientMsg::Hello { lang, .. } => {
            // Re-auth on an open connection: just refresh the language.
            *sock.lang.write().unwrap_or_else(|e| e.into_inner()) = lang;
        }
        ClientMsg::SetLang { lang } => {
            *sock.lang.write().unwrap_or_else(|e| e.into_inner()) = lang;
            // Re-push the current room view / match snapshot re-enriched in the new
            // language — without this the client keeps the old-language card display
            // until the next engine step (issue 1). Same path as Resync, so
            // the per-seat gating / nonce guard already hold.
            let _guard = sock.lifecycle.lock().await;
            synchronize_socket(s, sock, room_id).await;
        }
        ClientMsg::Ping => {
            let _ = sock.tx.send(ServerMsg::Pong);
        }
        ClientMsg::Resync => {
            let _guard = sock.lifecycle.lock().await;
            synchronize_socket(s, sock, room_id).await;
        }
        ClientMsg::RecoveryReady {
            room_id: acknowledged,
        } => {
            {
                let _lifecycle = sock.lifecycle.lock().await;
                let _recovery = s.local_sockets.recovery_gate.lock().await;
                let subscription = *s.live_bus.subscription().borrow();
                let token = sock.sync_token.read().unwrap_or_else(|e| e.into_inner());
                if !subscription.connected
                    || sync_token.is_none()
                    || sync_token != token.as_deref()
                    || sock.synced_generation.load(Ordering::Acquire) != subscription.generation
                    || sock
                        .recovery_room
                        .read()
                        .unwrap_or_else(|e| e.into_inner())
                        .as_deref()
                        != Some(&acknowledged)
                {
                    if !subscription.connected {
                        mark_ws_error(&tracing::Span::current(), ErrorCode::ProtectionUnavailable);
                    }
                    return;
                }
                sock.recovery_ready.store(true, Ordering::Release);
            }
            advance_service_recovery(s).await;
        }
        ClientMsg::LeaveMatch { .. } => {
            with_room(sock, room_id, &requested_room, |rid| async {
                s.live.concede(&sock.token, rid).await
            })
            .await;
        }
        ClientMsg::CreateRoom { name, password } => {
            // Server-authoritative room title: trim, cap the length (chars, not bytes —
            // truncation must not split a multi-byte character), and fall back to a
            // host-derived default so the lobby never shows a blank room name.
            let trimmed = name.as_deref().unwrap_or("").trim().to_string();
            let room_name = if trimmed.is_empty() {
                format!("{}'s room", sock.display_name)
            } else {
                trimmed.chars().take(ROOM_NAME_MAX_CHARS).collect()
            };
            match s
                .live
                .create_room(
                    &sock.token,
                    &sock.display_name,
                    &room_name,
                    password.as_deref(),
                )
                .await
            {
                Ok(room) => *room_id = Some(room.id),
                Err(e) => send_err(e),
            }
        }
        ClientMsg::JoinRoom {
            room_id: rid,
            password,
        } => match s
            .live
            .join_room(&sock.token, &sock.display_name, &rid, password.as_deref())
            .await
        {
            Ok(room) => *room_id = Some(room.id),
            Err(e) => send_err(e),
        },
        ClientMsg::LeaveRoom { .. } => {
            if let Some(rid) = requested_room.as_deref() {
                match s.live.leave_room(&sock.token, rid).await {
                    Ok(()) => match s.live.presence_binding(&sock.token).await {
                        Ok(binding) => *room_id = binding.room_id,
                        Err(error) => send_err(error),
                    },
                    Err(error) => send_err(error),
                }
            }
        }
        ClientMsg::SetRoomPassword { password, .. } => {
            with_room(sock, room_id, &requested_room, |rid| async {
                s.live
                    .set_room_password(&sock.token, rid, password.as_deref())
                    .await
            })
            .await;
        }
        ClientMsg::PickDeck { deck_code, .. } => {
            with_room(sock, room_id, &requested_room, |rid| async {
                s.live.pick_deck(&sock.token, rid, Some(deck_code)).await
            })
            .await;
        }
        ClientMsg::ClearDeck { .. } => {
            with_room(sock, room_id, &requested_room, |rid| async {
                s.live.pick_deck(&sock.token, rid, None).await
            })
            .await;
        }
        ClientMsg::Ready { .. } => {
            with_room(sock, room_id, &requested_room, |rid| async {
                s.live.set_ready(&sock.token, rid, true).await
            })
            .await;
        }
        ClientMsg::Unready { .. } => {
            with_room(sock, room_id, &requested_room, |rid| async {
                s.live.set_ready(&sock.token, rid, false).await
            })
            .await;
        }
        ClientMsg::Act { action, .. } => {
            with_room(sock, room_id, &requested_room, |rid| async {
                // Successful steps only: a rejected input (NotYourTurn…) returns after
                // an authorization peek and would poison the latency distribution.
                let start = std::time::Instant::now();
                let out = s.live.act(&sock.token, rid, action).await;
                if out.is_ok() {
                    s.metrics.ws_step.record(start.elapsed().as_secs_f64(), &[]);
                }
                out
            })
            .await;
        }
        ClientMsg::Answer {
            answer,
            match_nonce,
            ..
        } => {
            with_room(sock, room_id, &requested_room, |rid| async {
                let start = std::time::Instant::now();
                let out = s
                    .live
                    .answer_at_revision(&sock.token, rid, answer, match_nonce)
                    .await;
                if out.is_ok() {
                    s.metrics.ws_step.record(start.elapsed().as_secs_f64(), &[]);
                }
                out
            })
            .await;
        }
    }
}

fn mark_ws_error(span: &tracing::Span, code: ErrorCode) {
    if matches!(code, ErrorCode::Internal | ErrorCode::ProtectionUnavailable) {
        use tracing_opentelemetry::OpenTelemetrySpanExt;
        span.set_status(opentelemetry::trace::Status::error("ws_server_error"));
    }
}

/// The ClientMsg variant name, for the per-message span + the `ws.messages` metric.
fn msg_type(msg: &ClientMsg) -> &'static str {
    match msg {
        ClientMsg::Hello { .. } => "Hello",
        ClientMsg::SetLang { .. } => "SetLang",
        ClientMsg::CreateRoom { .. } => "CreateRoom",
        ClientMsg::JoinRoom { .. } => "JoinRoom",
        ClientMsg::LeaveRoom { .. } => "LeaveRoom",
        ClientMsg::SetRoomPassword { .. } => "SetRoomPassword",
        ClientMsg::PickDeck { .. } => "PickDeck",
        ClientMsg::ClearDeck { .. } => "ClearDeck",
        ClientMsg::Ready { .. } => "Ready",
        ClientMsg::Unready { .. } => "Unready",
        ClientMsg::Act { .. } => "Act",
        ClientMsg::Answer { .. } => "Answer",
        ClientMsg::Resync => "Resync",
        ClientMsg::RecoveryReady { .. } => "RecoveryReady",
        ClientMsg::LeaveMatch { .. } => "LeaveMatch",
        ClientMsg::Ping => "Ping",
    }
}

/// Run a room-scoped command, mapping "not in a room" and command errors onto the socket.
async fn with_room<'a, F, Fut>(
    sock: &Arc<SocketEntry>,
    room_id: &mut Option<String>,
    requested_room: &'a Option<String>,
    f: F,
) where
    F: FnOnce(&'a str) -> Fut,
    Fut: std::future::Future<Output = Result<(), LiveError>>,
{
    let result = match requested_room.as_deref() {
        None => Err(LiveError::new(
            ErrorCode::NotInRoom,
            "join or create a room first",
        )),
        Some(rid) => f(rid).await,
    };
    if let Err(e) = result {
        if matches!(
            e.code,
            ErrorCode::Internal | ErrorCode::ProtectionUnavailable
        ) {
            use tracing_opentelemetry::OpenTelemetrySpanExt;
            tracing::Span::current()
                .set_status(opentelemetry::trace::Status::error("ws_server_error"));
        }
        if e.message == "recording_commit_uncertain" || e.message == live_match::STALE_ANSWER {
            sock.synced_generation.store(0, Ordering::Release);
            *sock
                .sync_token
                .write()
                .unwrap_or_else(|error| error.into_inner()) = None;
            let _ = sock.tx.send(ServerMsg::SyncStatus {
                state: SyncState::Synchronizing,
            });
        }
        let _ = sock.tx.send(ServerMsg::Error {
            code: e.code,
            message: e.message,
            violations: e.violations,
        });
    } else {
        *room_id = requested_room.clone();
    }
}

// ── bus → local sockets deliverer ─────────────────────────────────────────────

/// Spawn the per-instance delivery task: consume [`BusEvent`]s (from every instance,
/// including this one) and translate each into per-socket [`ServerMsg`]s, enriching card
/// display in each socket's own language.
pub(crate) fn spawn_deliverer(s: AppState) {
    let mut rx = s.live_bus.subscribe();
    let mut subscription = s.live_bus.subscription();
    tokio::spawn(async move {
        loop {
            tokio::select! {
                biased;
                changed = subscription.changed() => {
                    if changed.is_err() {
                        request_synchronization(&s, SyncState::Reconnecting).await;
                        break;
                    }
                    let state = *subscription.borrow_and_update();
                    // Old queued deltas cannot stand in for the snapshot after a gap.
                    rx = s.live_bus.subscribe();
                    request_synchronization(&s, if state.connected { SyncState::Synchronizing } else { SyncState::Reconnecting }).await;
                }
                message = rx.recv() => match message {
                    Ok(event) => {
                        deliver(&s, event).await;
                    }
                    Err(tokio::sync::broadcast::error::RecvError::Lagged(_)) => {
                        rx = s.live_bus.subscribe();
                        request_synchronization(&s, SyncState::Synchronizing).await;
                    }
                    Err(tokio::sync::broadcast::error::RecvError::Closed) => break,
                }
            }
        }
        tracing::warn!("live deliverer stopped");
    });
}

async fn request_synchronization(s: &AppState, state: SyncState) {
    for sock in s.local_sockets.snapshot() {
        let _guard = sock.lifecycle.lock().await;
        let _recovery = s.local_sockets.recovery_gate.lock().await;
        sock.synced_generation.store(0, Ordering::Release);
        *sock.sync_token.write().unwrap_or_else(|e| e.into_inner()) = None;
        let _ = sock.tx.send(ServerMsg::SyncStatus { state });
    }
}

async fn deliver(s: &AppState, ev: BusEvent) {
    match ev {
        BusEvent::MatchResyncRequired { room_id, match_id } => {
            if let Ok(Some(room)) = s.live.get_room(&room_id).await {
                if room.match_id.as_deref() != Some(&match_id) {
                    return;
                }
                let members = room.member_tokens();
                for sock in s.local_sockets.snapshot() {
                    if !members.contains(&sock.token) {
                        continue;
                    }
                    let _guard = sock.lifecycle.lock().await;
                    if let Ok(binding) = s.live.presence_binding(&sock.token).await {
                        if binding.room_id.is_some() && binding.room_id.as_deref() != Some(&room_id)
                        {
                            continue;
                        }
                        let _recovery = s.local_sockets.recovery_gate.lock().await;
                        sock.synced_generation.store(0, Ordering::Release);
                        *sock
                            .sync_token
                            .write()
                            .unwrap_or_else(|error| error.into_inner()) = None;
                        let _ = sock.tx.send(ServerMsg::SyncStatus {
                            state: SyncState::Synchronizing,
                        });
                    }
                }
            }
        }
        BusEvent::AccountErased { token } => s.local_sockets.revoke(&token).await,
        BusEvent::RoomChanged { room } => {
            if let Ok(Some(current)) = s.live.get_room(&room.id).await {
                deliver_room_views(s, &current).await;
            }
        }
        BusEvent::RoomClosed { room } => {
            let members = room.member_tokens();
            for sock in s.local_sockets.snapshot() {
                if members.contains(&sock.token) {
                    let _ = sock.tx.send(ServerMsg::RoomClosed {
                        room_id: room.id.clone(),
                    });
                }
            }
        }
        BusEvent::SeatPresence {
            room_id,
            revision,
            seat_tokens,
            seat,
            online,
            grace_secs,
            ..
        } => {
            // Tell the OTHER seat's local sockets (the offline seat obviously can't hear).
            let other = &seat_tokens[1 - seat];
            for sock in s.local_sockets.snapshot() {
                if sock.token == *other {
                    let _ = sock.tx.send(if online {
                        ServerMsg::OpponentBack {
                            room_id: room_id.clone(),
                            revision: revision.to_string(),
                        }
                    } else {
                        ServerMsg::OpponentLeft {
                            room_id: room_id.clone(),
                            revision: revision.to_string(),
                            grace_secs,
                        }
                    });
                }
            }
        }
        BusEvent::MatchStepped(step) => {
            let step = StepDelivery {
                room_id: &step.room_id,
                match_id: &step.match_id,
                seat_tokens: &step.seat_tokens,
                nonce: step.nonce,
                started: step.started,
                output: &step.output,
                views: &step.views,
                new_entries: &step.new_entries,
                fault_seat: step.fault_seat,
            };
            deliver_step(s, step).await;
        }
    }
}

/// Send each local member of `room` its own masked `RoomView`.
async fn deliver_room_views(s: &AppState, room: &Room) {
    for sock in s.local_sockets.snapshot() {
        if let Some(view) = room.view_for(&sock.token) {
            let _ = sock.tx.send(ServerMsg::RoomState { room: view });
        }
    }
}

/// One step's delivery payload (borrowed straight from the bus event).
struct StepDelivery<'a> {
    room_id: &'a str,
    match_id: &'a str,
    seat_tokens: &'a [String; 2],
    nonce: u64,
    started: bool,
    output: &'a StepOutput,
    views: &'a [SeatView; 2],
    new_entries: &'a [LogEntry],
    /// The seat whose input was abandoned (see [`ServerMsg::State`]'s `fault`).
    fault_seat: Option<Pid>,
}

/// The frame one seated socket receives for a step: `MatchStarted` on the push that opens the
/// match, `State` after. Pure — `cards` comes in already enriched — so the per-seat gating, and
/// above all WHICH seat is told the step was abandoned, is testable without a socket.
fn seat_frame(
    step: &StepDelivery<'_>,
    seat: Pid,
    cards: HashMap<String, CardDisplay>,
) -> ServerMsg {
    let view = &step.views[seat];
    let output = step.output;
    let (decision, legal_actions, action_costs) = output.gate_for_seat(seat);
    // Chooser IDENTITY is not hidden info — it powers the watcher's "deciding…" hint.
    let pending_chooser = output.decision.as_ref().map(|d| d.chooser);
    let pending_intent = output.pending_intent_for_seat(seat);
    let state = MatchState {
        revision: None,
        text_review_required: false,
        match_id: step.match_id.to_string(),
        to_act: output.to_act,
        view: view.view.clone(),
        board_seq: output.board_seq,
        board_base_seq: output.board_base_seq,
        board_deltas: view.deltas.clone(),
        handover: None,
        decision,
        pending_chooser,
        pending_attack: output
            .decision
            .as_ref()
            .is_some_and(|d| d.prompt.attack.is_some()),
        pending_intent,
        legal_actions,
        action_costs,
        winner: output.winner(),
        result: output.result,
        cards,
        events: output.events.project(engine_core::EventViewer::Seat(seat)),
        in_flight_events: output
            .in_flight_events
            .project(engine_core::EventViewer::Seat(seat)),
        in_flight_from: output.in_flight_from,
        steps_committed: output.steps_committed,
        opening_committed: output.opening_committed,
        bot_steps: Vec::new(), // online play has no bot (hotseat only)
        replay_id: None,       // online replays are reached via "my replays", not inline
        // Online reports an abandoned step on the ENVELOPE (`ServerMsg::State`'s `fault`), so
        // the failure and the board it left behind arrive as one frame.
        fault: None,
    };
    // Only the seat that sent the abandoned input is told; the opponent has nothing to retry.
    let fault = (step.fault_seat == Some(seat)).then(|| StepFault {
        code: ErrorCode::Internal,
        message: live_match::ENGINE_STEP_FAILED.to_string(),
    });
    if step.started {
        ServerMsg::MatchStarted {
            room_id: step.room_id.to_string(),
            match_id: step.match_id.to_string(),
            your_seat: seat,
            state,
            nonce: step.nonce,
            text_review_required: false,
        }
    } else {
        ServerMsg::State {
            room_id: step.room_id.to_string(),
            state,
            nonce: step.nonce,
            fault,
            text_review_required: false,
        }
    }
}

/// Deliver one committed step to every local socket seated in the match: the seat's masked
/// `MatchState` (enriched in that socket's language) + the log delta. `legal_actions` go only
/// to the acting seat and the `decision` only to its chooser — the other seat's payload
/// simply doesn't contain them.
async fn deliver_step(s: &AppState, step: StepDelivery<'_>) {
    for sock in s.local_sockets.snapshot() {
        let Some(seat) = step.seat_tokens.iter().position(|t| *t == sock.token) else {
            continue;
        };
        let lang = sock.lang.read().unwrap_or_else(|e| e.into_inner()).clone();
        // Display-only: an enrich failure degrades to bare card numbers, never drops the step.
        let (cards, required) = live_cards(enrich(s, &step.views[seat].card_ids, &lang).await);
        let _ = sock
            .tx
            .send(seat_frame(&step, seat, cards).with_text_review_required(required));

        // Project before enrichment; hidden identities must not enter the card map.
        // Send after the state push so the client appends onto the new board.
        if !step.new_entries.is_empty() {
            let mut ids = std::collections::HashSet::new();
            for e in step.new_entries {
                live_match::collect_event_ids(
                    &e.events.project(engine_core::EventViewer::Seat(seat)),
                    &mut ids,
                );
            }
            let (cards, text_review_required) = live_cards(enrich(s, &ids, &lang).await);
            let _ = sock.tx.send(ServerMsg::LogDelta {
                room_id: step.room_id.to_string(),
                match_id: step.match_id.to_string(),
                entries: step
                    .new_entries
                    .iter()
                    .map(|entry| entry.project(engine_core::EventViewer::Seat(seat)))
                    .collect(),
                cards,
                text_review_required,
            });
        }
    }
}

// ── the forfeit reaper ─────────────────────────────────────────────

/// Spawn the per-instance reaper: every few seconds, claim due forfeits (atomic per room
/// across instances — double-claiming is impossible) and push the terminal states.
pub(crate) fn spawn_reaper(s: AppState) {
    const TICK: std::time::Duration = std::time::Duration::from_secs(5);
    tokio::spawn(async move {
        let mut tick = tokio::time::interval(TICK);
        tick.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
        loop {
            tick.tick().await;
            if let Err(e) = s.live.forfeit_due(live_match::epoch_ms()).await {
                tracing::warn!("forfeit reaper tick failed: {}", e.message);
            }
            advance_service_recovery(&s).await;
            if let Err(error) = crate::service_recovery::expire(&s, live_match::epoch_ms()).await {
                tracing::warn!(%error, "service interruption finalization pending");
            }
        }
    });
}

// ── : the lobby room list is a POLLED, paginated HTTP projection ─────────────
// The old LobbySubscribe push fanned the FULL list to every subscriber on every room
// event — O(rooms x subscribers). The client now polls the page it is viewing; staleness
// resolves through the existing join error paths (RoomFull / RoomNotFound).

const LOBBY_PAGE_DEFAULT: usize = 20;
const LOBBY_PAGE_MAX: usize = 50;
/// Caps a hostile `offset` — far beyond any real lobby, tiny enough to bound ZRANGE.
const LOBBY_OFFSET_MAX: usize = 100_000;
const LOBBY_QUERY_MAX_CHARS: usize = 60;

#[derive(Deserialize)]
pub(crate) struct LobbyRoomsQuery {
    #[serde(default)]
    offset: usize,
    limit: Option<usize>,
    q: Option<String>,
}

#[derive(Serialize)]
pub(crate) struct LobbyRoomsResponse {
    rooms: Vec<RoomSummary>,
    total: usize,
}

/// GET `/v1/lobby/rooms` — member-gated like the WS lobby it replaces.
pub(crate) async fn lobby_rooms(
    State(s): State<AppState>,
    _user: AuthUser,
    Query(query): Query<LobbyRoomsQuery>,
) -> Result<Json<LobbyRoomsResponse>, ApiError> {
    let limit = query
        .limit
        .unwrap_or(LOBBY_PAGE_DEFAULT)
        .clamp(1, LOBBY_PAGE_MAX);
    let offset = query.offset.min(LOBBY_OFFSET_MAX);
    let q: Option<String> = query
        .q
        .map(|v| {
            v.trim()
                .chars()
                .take(LOBBY_QUERY_MAX_CHARS)
                .collect::<String>()
        })
        .filter(|v| !v.is_empty());
    let (rooms, total) = s
        .live
        .list_open_page(q.as_deref(), offset, limit)
        .await
        .map_err(|e| ApiError(StatusCode::INTERNAL_SERVER_ERROR, e.message))?;
    Ok(Json(LobbyRoomsResponse { rooms, total }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use engine_core::{Deck, card_registry};
    use live_match::{EngineInput, RoomPhase, StepProjection, run_step};

    #[test]
    fn room_commands_use_the_room_named_on_the_client_screen() {
        let messages = [
            serde_json::json!({"type":"LeaveRoom"}),
            serde_json::json!({"type":"SetRoomPassword", "password":null}),
            serde_json::json!({"type":"PickDeck", "deck_code":"deck"}),
            serde_json::json!({"type":"ClearDeck"}),
            serde_json::json!({"type":"Ready"}),
            serde_json::json!({"type":"Unready"}),
            serde_json::json!({"type":"Act", "action": engine_core::Action::AdvancePhase}),
            serde_json::json!({"type":"Answer", "answer": engine_core::Answer::Bool(false)}),
            serde_json::json!({"type":"LeaveMatch"}),
        ];
        for mut frame in messages {
            let legacy: ClientMsg = serde_json::from_value(frame.clone()).unwrap();
            assert!(legacy.bound_room_id().is_none());
            frame["room_id"] = serde_json::json!("new-room");
            let current: ClientMsg = serde_json::from_value(frame).unwrap();
            assert_eq!(current.bound_room_id(), Some("new-room"));
        }
        let join: ClientMsg = serde_json::from_value(serde_json::json!({
            "type":"JoinRoom", "room_id":"target-room", "password":null,
        }))
        .unwrap();
        assert!(join.bound_room_id().is_none());
    }

    #[test]
    fn socket_envelopes_keep_sync_tokens_out_of_game_inputs() {
        let envelope: ClientEnvelope = serde_json::from_value(serde_json::json!({
            "type": "ClearDeck", "room_id": "room", "sync_token": "fresh",
        }))
        .unwrap();
        assert_eq!(envelope.sync_token.as_deref(), Some("fresh"));
        assert_eq!(envelope.message.bound_room_id(), Some("room"));
        let legacy: ClientEnvelope =
            serde_json::from_value(serde_json::json!({"type": "Resync"})).unwrap();
        assert!(legacy.sync_token.is_none());
        assert!(matches!(legacy.message, ClientMsg::Resync));
    }

    async fn socket_test_state() -> (AppState, Arc<live_match::MemRoomStore>) {
        let rooms = Arc::new(live_match::MemRoomStore::new());
        (socket_test_state_with(rooms.clone()).await, rooms)
    }

    async fn socket_test_state_with(rooms: Arc<dyn live_match::RoomStore>) -> AppState {
        let redis_url = std::env::var("REDIS_URL").expect("dedicated REDIS_URL");
        let registry = Arc::new(card_registry());
        let match_store: Arc<dyn live_match::MatchStore> = Arc::new(live_match::MemStore::new());
        let live_bus: Arc<dyn live_match::MatchBus> = Arc::new(live_match::MemBus::new());
        let live = Arc::new(live_match::LiveService::new(
            rooms.clone(),
            match_store.clone(),
            live_bus.clone(),
            registry.clone(),
        ));
        let cfg = config::AppConfig::init();
        let request_policy = crate::security::RequestPolicy::from_config(&cfg).unwrap();
        let turnstile =
            crate::turnstile::Turnstile::from_config(&cfg, request_policy.hostname.clone())
                .unwrap();
        AppState {
            service_epoch: None,
            ai_work: Arc::new(
                crate::ai_work::AiWork::connect(&redis_url, 2, 1)
                    .await
                    .unwrap(),
            ),
            request_policy: Arc::new(request_policy),
            turnstile: Arc::new(turnstile),
            erasure_journal: Arc::new(crate::account_erasure::ErasureJournal::new(
                crate::state::test_erasure_journal().into(),
            )),
            uow: repo::UnitOfWork::new(sea_orm::DatabaseConnection::default()),
            search: search::SearchClient::connect("http://127.0.0.1:9", None).unwrap(),
            storage_dir: std::path::PathBuf::new(),
            registry,
            match_store,
            live,
            live_bus,
            local_sockets: Arc::new(LocalSockets::new()),
            jwt_keys: Arc::new(auth::JwtKeys::new("socket-regression-only")),
            mailer: Arc::new(
                crate::mailer::Mailer::from_config(
                    "",
                    "test@example.test",
                    "http://127.0.0.1",
                    false,
                    4,
                )
                .unwrap(),
            ),
            rate_limiter: Arc::new(crate::rate_limit::RateLimiter::new()),
            metrics: Arc::new(crate::telemetry::Metrics::new()),
            card_display: Arc::new(
                crate::handlers::display::CardDisplayCache::connect(&redis_url)
                    .await
                    .unwrap(),
            ),
        }
    }

    async fn socket_test_room(
        s: &AppState,
        rooms: &dyn live_match::RoomStore,
        token: &str,
    ) -> Room {
        let room = s
            .live
            .create_room(token, "Host", "Socket test", None)
            .await
            .unwrap();
        rooms
            .join_room(&room.id, &format!("{token}-guest"), "Guest", None)
            .await
            .unwrap()
            .unwrap();
        for seat in 0..2 {
            rooms
                .set_deck(&room.id, seat, Some("fixture".into()))
                .await
                .unwrap();
            rooms.set_ready(&room.id, seat, true).await.unwrap();
        }
        let scenario = serde_json::from_value(serde_json::json!({"players": [{}, {}]})).unwrap();
        let record = live_match::scenario_record(&s.registry, &scenario).unwrap();
        let (match_id, _) = s.match_store.new_match(record).await.unwrap();
        rooms
            .mark_in_game(&room.id, &match_id)
            .await
            .unwrap()
            .unwrap()
    }

    fn socket_test_connection(
        s: &AppState,
        token: &str,
        room_id: Option<String>,
    ) -> (SocketConnection, SocketReceiver) {
        let (tx, rx) = socket_queue::channel();
        let sock = Arc::new(SocketEntry {
            recovery_ready: std::sync::atomic::AtomicBool::new(false),
            recovery_room: RwLock::new(None),
            synced_generation: AtomicU64::new(1),
            sync_token: RwLock::new(Some("fixture".into())),
            token: token.into(),
            closed: tx.closed.clone(),
            lifecycle: s.local_sockets.lifecycle(token),
            display_name: "Host".into(),
            lang: RwLock::new("en".into()),
            tx,
        });
        let reg_id = s.local_sockets.register(sock.clone());
        s.metrics.ws_connections.add(1, &[]);
        (
            SocketConnection {
                entry: Some(sock),
                reg_id: Some(reg_id),
                room_id,
                account_lease: None,
            },
            rx,
        )
    }

    #[tokio::test]
    #[ignore = "requires dedicated REDIS_URL for the API display cache"]
    async fn terminal_resync_reaches_original_members_but_preserves_a_new_room() {
        use live_match::RoomStore;
        assert!(
            std::env::var("TEST_REPLAY_PROJECT").is_ok(),
            "isolated fixture required"
        );
        for transferred in [false, true] {
            let (state, rooms) = socket_test_state().await;
            let host = format!("terminal-host-{}", uuid::Uuid::new_v4());
            let guest = format!("{host}-guest");
            let room = socket_test_room(&state, rooms.as_ref(), &host).await;
            let (_host, mut host_messages) =
                socket_test_connection(&state, &host, Some(room.id.clone()));
            let (_guest, mut guest_messages) =
                socket_test_connection(&state, &guest, Some(room.id.clone()));
            let mid = room.match_id.as_ref().unwrap();
            let (mut record, version) = state.match_store.load_match(mid).await.unwrap().unwrap();
            record.cont.committed.result = Some(engine_core::GameResult::Win { player: 1 });
            state
                .match_store
                .store_match(mid, record, version)
                .await
                .unwrap();
            rooms.mark_finished(&room.id).await.unwrap();
            for member in [&host, &guest] {
                rooms.clear_presence(member, &room.id).await.unwrap();
            }
            if transferred {
                state
                    .live
                    .create_room(&host, "Host", "New room", None)
                    .await
                    .unwrap();
            }
            deliver(
                &state,
                BusEvent::MatchResyncRequired {
                    room_id: room.id.clone(),
                    match_id: mid.clone(),
                },
            )
            .await;
            assert!(matches!(
                guest_messages.recv().await,
                Some(ServerMsg::SyncStatus {
                    state: SyncState::Synchronizing
                })
            ));
            if transferred {
                assert!(
                    tokio::time::timeout(Duration::from_millis(20), host_messages.recv())
                        .await
                        .is_err()
                );
            } else {
                assert!(matches!(
                    host_messages.recv().await,
                    Some(ServerMsg::SyncStatus {
                        state: SyncState::Synchronizing
                    })
                ));
                let (_, recovered) = state.live.synchronize(&host, Some(&room.id)).await.unwrap();
                let game = recovered.unwrap().game.unwrap();
                assert_eq!(
                    game.proj.output.result,
                    Some(engine_core::GameResult::Win { player: 1 })
                );
                assert!(game.proj.output.events.is_empty());
            }
        }
    }

    #[tokio::test]
    #[ignore = "requires dedicated REDIS_URL for the API display cache"]
    async fn lagged_delivery_does_not_drift_authoritative_active_count() {
        use live_match::RoomStore;
        use opentelemetry::metrics::MeterProvider;
        use opentelemetry_sdk::{
            error::OTelSdkResult,
            metrics::{
                PeriodicReader, SdkMeterProvider, Temporality,
                data::{AggregatedMetrics, MetricData, ResourceMetrics},
                exporter::PushMetricExporter,
            },
        };
        use std::{sync::atomic::AtomicI64, time::Duration};

        struct Capture(Arc<AtomicI64>);
        impl PushMetricExporter for Capture {
            async fn export(&self, metrics: &ResourceMetrics) -> OTelSdkResult {
                for metric in metrics.scope_metrics().flat_map(|s| s.metrics()) {
                    if let AggregatedMetrics::I64(MetricData::Sum(sum)) = metric.data() {
                        for point in sum.data_points() {
                            self.0.store(point.value(), Ordering::Release);
                        }
                    }
                }
                Ok(())
            }
            fn force_flush(&self) -> OTelSdkResult {
                Ok(())
            }
            fn shutdown_with_timeout(&self, _: Duration) -> OTelSdkResult {
                Ok(())
            }
            fn temporality(&self) -> Temporality {
                Temporality::Cumulative
            }
        }
        async fn expect(value: &AtomicI64, expected: i64) {
            tokio::time::timeout(Duration::from_secs(12), async {
                while value.load(Ordering::Acquire) != expected {
                    tokio::time::sleep(Duration::from_millis(20)).await;
                }
            })
            .await
            .expect("authoritative count must converge despite a lagged deliverer");
        }

        let value = Arc::new(AtomicI64::new(-1));
        let provider = SdkMeterProvider::builder()
            .with_reader(
                PeriodicReader::builder(Capture(value.clone()))
                    .with_interval(Duration::from_millis(100))
                    .build(),
            )
            .build();
        let counter = provider
            .meter("lag-control")
            .i64_up_down_counter("matches.active")
            .build();
        let (mut state, rooms) = socket_test_state().await;
        Arc::get_mut(&mut state.metrics).unwrap().matches_active = counter.clone();
        let room = socket_test_room(&state, rooms.as_ref(), "lag-host").await;
        let (_connection, mut messages) =
            socket_test_connection(&state, "lag-host", Some(room.id.clone()));
        let sampler = crate::active_match_metrics::spawn(
            state.live.clone(),
            counter,
            opentelemetry::global::meter("test")
                .u64_gauge("matches.sample.time")
                .build(),
        );
        expect(&value, 1).await;
        rooms.mark_finished(&room.id).await.unwrap();
        spawn_deliverer(state.clone());
        // This single-threaded burst cannot yield to the newly subscribed deliverer.
        for _ in 0..1024 {
            state
                .live_bus
                .publish(&BusEvent::RoomChanged { room: room.clone() })
                .await
                .unwrap();
        }
        assert!(matches!(
            tokio::time::timeout(Duration::from_secs(2), messages.recv())
                .await
                .unwrap(),
            Some(ServerMsg::SyncStatus {
                state: SyncState::Synchronizing
            })
        ));
        expect(&value, 0).await;
        sampler.abort();
        provider.shutdown().unwrap();
    }

    #[tokio::test]
    #[ignore = "requires dedicated REDIS_URL for the API display cache"]
    async fn synchronization_never_accepts_missing_or_retired_input_tokens() {
        use live_match::RoomStore;
        let (state, rooms) = socket_test_state().await;
        let room = state
            .live
            .create_room("host", "Host", "Sync guard", None)
            .await
            .unwrap();
        rooms
            .set_deck(&room.id, 0, Some("fixture".into()))
            .await
            .unwrap();
        let (mut connection, mut frames) =
            socket_test_connection(&state, "host", Some(room.id.clone()));
        let socket = connection.entry.as_ref().unwrap().clone();
        // This is the revocation window after the generation read but before the token read.
        *socket.sync_token.write().unwrap() = None;
        handle_msg(
            &state,
            &socket,
            &mut connection.room_id,
            ClientMsg::ClearDeck {
                room_id: Some(room.id.clone()),
            },
            None,
        )
        .await;
        assert!(matches!(
            frames.try_recv().unwrap(),
            ServerMsg::Error {
                code: ErrorCode::Conflict,
                ..
            }
        ));
        assert_eq!(
            rooms.get_room(&room.id).await.unwrap().unwrap().seats[0]
                .as_ref()
                .unwrap()
                .deck_code
                .as_deref(),
            Some("fixture")
        );
        handle_msg(
            &state,
            &socket,
            &mut connection.room_id,
            ClientMsg::Resync,
            None,
        )
        .await;
        let token = socket.sync_token.read().unwrap().clone().unwrap();
        assert_ne!(token, "fixture");
        while frames.try_recv().is_ok() {}
        handle_msg(
            &state,
            &socket,
            &mut connection.room_id,
            ClientMsg::ClearDeck {
                room_id: Some(room.id.clone()),
            },
            Some("fixture"),
        )
        .await;
        assert!(matches!(
            frames.try_recv().unwrap(),
            ServerMsg::Error {
                code: ErrorCode::Conflict,
                ..
            }
        ));
        assert_eq!(
            rooms.get_room(&room.id).await.unwrap().unwrap().seats[0]
                .as_ref()
                .unwrap()
                .deck_code
                .as_deref(),
            Some("fixture")
        );
        handle_msg(
            &state,
            &socket,
            &mut connection.room_id,
            ClientMsg::Resync,
            None,
        )
        .await;
        let token = socket.sync_token.read().unwrap().clone().unwrap();
        handle_msg(
            &state,
            &socket,
            &mut connection.room_id,
            ClientMsg::ClearDeck {
                room_id: Some(room.id.clone()),
            },
            Some(&token),
        )
        .await;
        assert!(
            rooms.get_room(&room.id).await.unwrap().unwrap().seats[0]
                .as_ref()
                .unwrap()
                .deck_code
                .is_none()
        );
    }

    #[tokio::test]
    #[ignore = "requires dedicated REDIS_URL for the API display cache"]
    async fn rejected_room_commands_cannot_disable_the_disconnect_deadline() {
        use live_match::RoomStore;
        let (s, rooms) = socket_test_state().await;
        for scenario in 0..3 {
            let token = format!("socket-host-{scenario}");
            let room = socket_test_room(&s, rooms.as_ref(), &token).await;
            let (mut connection, mut rx) =
                socket_test_connection(&s, &token, Some(room.id.clone()));
            let target = if scenario == 1 {
                s.live
                    .create_room("stranger", "Stranger", "Other room", None)
                    .await
                    .unwrap()
                    .id
            } else {
                "does-not-exist".into()
            };
            let msg = if scenario == 2 {
                ClientMsg::LeaveRoom {
                    room_id: Some(room.id.clone()),
                }
            } else {
                ClientMsg::Act {
                    room_id: Some(target),
                    action: engine_core::Action::AdvancePhase,
                }
            };
            let sock = connection.entry.as_ref().unwrap().clone();
            let token = sock.sync_token.read().unwrap().clone();
            handle_msg(&s, &sock, &mut connection.room_id, msg, token.as_deref()).await;
            if scenario != 2 {
                assert!(matches!(rx.try_recv(), Ok(ServerMsg::Error { .. })));
            }
            let cached = connection.room_id.clone();
            connection.close(&s).await.unwrap();
            let stopped = rooms.get_room(&room.id).await.unwrap().unwrap();
            assert!(stopped.dc_deadlines[0].is_some(), "scenario {scenario}");
            assert_eq!(
                cached,
                Some(room.id.clone()),
                "rejected or ineffective commands cannot change the admitted room"
            );
            let forfeits = rooms.claim_due_forfeits(u64::MAX).await.unwrap();
            assert!(
                forfeits
                    .iter()
                    .any(|(claimed, winner)| claimed.id == room.id && *winner == 1)
            );
        }
    }

    #[tokio::test]
    #[ignore = "requires dedicated REDIS_URL for the API display cache"]
    async fn last_socket_disconnect_uses_presence_and_keeps_other_tabs_alive() {
        use live_match::RoomStore;
        let (s, rooms) = socket_test_state().await;
        let room = socket_test_room(&s, rooms.as_ref(), "multi-tab").await;
        let (first, _rx1) = socket_test_connection(&s, "multi-tab", Some(room.id.clone()));
        let (last, _rx2) = socket_test_connection(&s, "multi-tab", None);
        first.close(&s).await.unwrap();
        assert_eq!(
            rooms
                .get_room(&room.id)
                .await
                .unwrap()
                .unwrap()
                .dc_deadlines[0],
            None
        );
        last.close(&s).await.unwrap();
        assert!(
            rooms
                .get_room(&room.id)
                .await
                .unwrap()
                .unwrap()
                .dc_deadlines[0]
                .is_some()
        );
        let waiting = s
            .live
            .create_room("waiting-host", "Host", "Waiting", None)
            .await
            .unwrap();
        let (mut connection, mut rx) = socket_test_connection(&s, "waiting-host", None);
        let sock = connection.entry.as_ref().unwrap().clone();
        handle_msg(
            &s,
            &sock,
            &mut connection.room_id,
            ClientMsg::ClearDeck {
                room_id: Some(waiting.id.clone()),
            },
            Some("fixture"),
        )
        .await;
        assert_eq!(connection.room_id, Some(waiting.id.clone()));
        assert!(rx.try_recv().is_err());
        connection.close(&s).await.unwrap();
        assert_eq!(
            rooms.get_room(&waiting.id).await.unwrap().unwrap().phase,
            RoomPhase::Closed
        );
    }

    #[tokio::test]
    #[ignore = "requires dedicated REDIS_URL for the API display cache"]
    async fn reconnect_and_last_disconnect_keep_the_restored_seat_online() {
        use live_match::RoomStore;
        use live_match::test_rooms::{PausedRoomStore, SocketPause};
        for (point, in_game) in [
            (SocketPause::Presence, true),
            (SocketPause::Disconnect, true),
            (SocketPause::Presence, false),
        ] {
            let rooms = Arc::new(PausedRoomStore::default());
            let s = socket_test_state_with(rooms.clone()).await;
            let room = if in_game {
                socket_test_room(&s, rooms.as_ref(), "racing-host").await
            } else {
                s.live
                    .create_room("racing-host", "Host", "Waiting", None)
                    .await
                    .unwrap()
            };
            let (old, _old_rx) = socket_test_connection(&s, "racing-host", Some(room.id.clone()));
            let (tx, mut new_rx) = socket_queue::channel();
            let sock = Arc::new(SocketEntry {
                recovery_ready: std::sync::atomic::AtomicBool::new(false),
                recovery_room: RwLock::new(None),
                synced_generation: AtomicU64::new(1),
                sync_token: RwLock::new(Some("fixture".into())),
                token: "racing-host".into(),
                closed: tx.closed.clone(),
                lifecycle: s.local_sockets.lifecycle("racing-host"),
                display_name: "Host".into(),
                lang: RwLock::new("en".into()),
                tx,
            });
            rooms.arm(point);
            let closing_state = s.clone();
            let closing = tokio::spawn(async move { old.close(&closing_state).await.unwrap() });
            rooms.wait_paused().await;
            tokio::time::timeout(std::time::Duration::from_secs(5), async {
                let (tx, _rx) = socket_queue::channel();
                let peer = Arc::new(SocketEntry {
                    recovery_ready: std::sync::atomic::AtomicBool::new(false),
                    recovery_room: RwLock::new(None),
                    synced_generation: AtomicU64::new(1),
                    sync_token: RwLock::new(Some("fixture".into())),
                    token: "unrelated-host".into(),
                    closed: tx.closed.clone(),
                    display_name: "Other".into(),
                    lang: RwLock::new("en".into()),
                    tx,
                    lifecycle: s.local_sockets.lifecycle("unrelated-host"),
                });
                let mut connection = SocketConnection::default();
                connection.attach(&s, peer).await.unwrap();
                connection.close(&s).await.unwrap();
            })
            .await
            .expect("another account must not wait for this account's lifecycle");
            let starting = Arc::new(tokio::sync::Notify::new());
            let signal = starting.clone();
            let attaching_state = s.clone();
            let mut attaching = tokio::spawn(async move {
                signal.notify_one();
                let mut new = SocketConnection::default();
                new.attach(&attaching_state, sock).await.unwrap();
                new
            });
            starting.notified().await;
            tokio::task::yield_now().await;
            let mut restored = if s.local_sockets.has_token("racing-host") {
                Some((&mut attaching).await.unwrap())
            } else {
                None
            };
            rooms.resume();
            closing.await.unwrap();
            let new = match restored.take() {
                Some(new) => new,
                None => attaching.await.unwrap(),
            };
            let restored_room = rooms.get_room(&room.id).await.unwrap().unwrap();
            if in_game {
                assert_eq!(new.room_id, Some(room.id.clone()));
                assert!(
                    std::iter::from_fn(|| new_rx.try_recv().ok())
                        .any(|msg| matches!(msg, ServerMsg::MatchStarted { .. }))
                );
                assert_eq!(restored_room.dc_deadlines[0], None, "{point:?}");
            } else {
                assert_eq!(restored_room.phase, RoomPhase::Closed);
                assert_eq!(new.room_id, None);
            }
            assert!(rooms.claim_due_forfeits(u64::MAX).await.unwrap().is_empty());
            new.close(&s).await.unwrap();
        }
        for in_game in [true, false] {
            let (s, rooms) = socket_test_state().await;
            let room = if in_game {
                socket_test_room(&s, rooms.as_ref(), "attach-first").await
            } else {
                s.live
                    .create_room("attach-first", "Host", "Waiting", None)
                    .await
                    .unwrap()
            };
            let (old, _old_rx) = socket_test_connection(&s, "attach-first", Some(room.id.clone()));
            let (tx, _new_rx) = socket_queue::channel();
            let sock = Arc::new(SocketEntry {
                recovery_ready: std::sync::atomic::AtomicBool::new(false),
                recovery_room: RwLock::new(None),
                synced_generation: AtomicU64::new(1),
                sync_token: RwLock::new(Some("fixture".into())),
                token: "attach-first".into(),
                closed: tx.closed.clone(),
                lifecycle: s.local_sockets.lifecycle("attach-first"),
                display_name: "Host".into(),
                lang: RwLock::new("en".into()),
                tx,
            });
            let mut new = SocketConnection::default();
            new.attach(&s, sock).await.unwrap();
            old.close(&s).await.unwrap();
            assert_eq!(new.room_id, Some(room.id.clone()));
            assert_eq!(
                rooms.get_room(&room.id).await.unwrap().unwrap().phase,
                room.phase
            );
            assert_eq!(
                rooms
                    .get_room(&room.id)
                    .await
                    .unwrap()
                    .unwrap()
                    .dc_deadlines[0],
                None
            );
            new.close(&s).await.unwrap();
        }
    }

    fn deck() -> Deck {
        Deck {
            main: vec!["ST1-03".to_string(); 50],
            eggs: vec!["ST1-01".to_string(); 5],
        }
    }

    /// A real step (the opening deal, paused on seat 0's mulligan) — the output and the two
    /// masked seat views a delivery is assembled from.
    fn projection() -> StepProjection {
        let reg = card_registry();
        let (_c, proj) = run_step(
            &reg,
            EngineInput::Begin {
                d0: deck(),
                d1: deck(),
                first: 0,
                seed: 9,
            },
        )
        .expect("begin");
        proj
    }

    /// Synthetic transport pair: all-miss acknowledgment versus optional private evolution.
    fn intent_projection(intent: engine_core::PickIntent) -> StepProjection {
        use engine_core::{
            CardZone, Decision, DecisionKind, DecisionPrompt, PickIntent, PrivateInspection,
            RevealedView,
        };
        let mut proj = projection();
        let mut prompt = DecisionPrompt::system(intent);
        if intent != PickIntent::Mulligan {
            prompt.inspection = Some(PrivateInspection {
                zone: CardZone::Security,
                cards: vec![RevealedView {
                    ordinal: None,
                    card: "PRIVATE-473-SOCKET".into(),
                    option_index: None,
                    taken: false,
                    unavailable: true,
                    also_level: None,
                    also_named: vec![],
                }],
            });
        }
        let kind = if intent == PickIntent::Search(CardZone::Security) {
            DecisionKind::ChooseCards {
                locations: Vec::new(),
                hidden: Vec::new(),
                piles: Vec::new(),
                positions: Vec::new(),
                options: vec![],
                min: 0,
                max: 0,
                zones: vec![],
                name_keys: vec![],
                allow_none: false,
            }
        } else {
            DecisionKind::YesNo
        };
        proj.output.decision = Some(Decision {
            chooser: 1,
            kind,
            prompt,
        });
        proj
    }

    fn assert_intent_wire(wire: &serde_json::Value, seat: Pid, intent: engine_core::PickIntent) {
        use engine_core::PickIntent;
        assert_eq!(wire["room_id"], "room");
        assert_eq!(wire["state"]["pending_chooser"], 1);
        let expected = if seat == 1 || intent == PickIntent::Mulligan {
            serde_json::to_value(intent).unwrap()
        } else {
            serde_json::Value::Null
        };
        assert_eq!(wire["state"]["pending_intent"], expected);
        assert_eq!(wire["state"]["decision"].is_null(), seat == 0);
        assert_eq!(
            wire.to_string().contains("PRIVATE-473-SOCKET"),
            seat == 1 && intent != PickIntent::Mulligan
        );
    }

    #[test]
    fn source_review_failure_keeps_the_board_and_marks_the_frame() {
        let (cards, required) = live_cards(Err(crate::error::unreviewed_card_text()));
        assert!(cards.is_empty());
        assert!(required);
        let game = GameResync {
            room_id: "room".into(),
            match_id: "m1".into(),
            seat: 0,
            nonce: 8,
            proj: projection(),
            log: vec![],
        };
        let wire =
            serde_json::to_value(snapshot_frame(&game, cards).with_text_review_required(required))
                .unwrap();
        assert_eq!(wire["text_review_required"], true);
        assert_eq!(wire["room_id"], "room");
        assert_eq!(wire["state"]["match_id"], "m1");
        assert_eq!(wire["nonce"], 8);
        assert!(wire["state"]["cards"].as_object().unwrap().is_empty());
    }

    #[test]
    fn attack_pause_is_public_without_exposing_the_opponents_question() {
        let tokens = ["seat-0".to_string(), "seat-1".to_string()];
        for pending in [false, true] {
            for seat in 0..2 {
                let mut proj = intent_projection(engine_core::PickIntent::OptionalStep);
                proj.output.decision.as_mut().unwrap().prompt.attack = pending.then(|| {
                    serde_json::from_value(serde_json::json!({"attacker": 1, "target": "Player"}))
                        .unwrap()
                });
                let step = StepDelivery {
                    room_id: "room",
                    match_id: "attack",
                    seat_tokens: &tokens,
                    nonce: 4,
                    started: true,
                    output: &proj.output,
                    views: &proj.views,
                    new_entries: &[],
                    fault_seat: None,
                };
                let pushed = serde_json::to_value(seat_frame(&step, seat, HashMap::new())).unwrap();
                let game = GameResync {
                    room_id: "room".into(),
                    match_id: "attack".into(),
                    seat,
                    nonce: 4,
                    proj,
                    log: vec![],
                };
                let snapshot = serde_json::to_value(snapshot_frame(&game, HashMap::new())).unwrap();
                for wire in [pushed, snapshot] {
                    assert_eq!(wire["state"]["pending_attack"], pending);
                    assert_eq!(wire["state"]["decision"].is_null(), seat == 0);
                    assert_eq!(wire.to_string().contains("PRIVATE-473-SOCKET"), seat == 1);
                    assert!(wire["state"]["handover"].is_null());
                }
            }
        }
    }

    #[test]
    fn socket_frames_gate_private_inspection_by_chooser() {
        use engine_core::{CardZone, PickIntent};
        let tokens = ["seat-0".to_string(), "seat-1".to_string()];
        for started in [false, true] {
            let mut foreign = Vec::new();
            for intent in [
                PickIntent::Search(CardZone::Security),
                PickIntent::OptionalStep,
                PickIntent::Mulligan,
            ] {
                let proj = intent_projection(intent);
                let step = StepDelivery {
                    room_id: "room",
                    match_id: "private",
                    seat_tokens: &tokens,
                    nonce: 4,
                    started,
                    output: &proj.output,
                    views: &proj.views,
                    new_entries: &[],
                    fault_seat: None,
                };
                for seat in 0..2 {
                    let wire =
                        serde_json::to_value(seat_frame(&step, seat, HashMap::new())).unwrap();
                    assert_intent_wire(&wire, seat, intent);
                    if seat == 0 && intent != PickIntent::Mulligan {
                        foreign.push(wire);
                    }
                }
            }
            assert_eq!(
                foreign[0], foreign[1],
                "eligibility must not change the foreign frame"
            );
        }
    }

    #[test]
    fn socket_reconnect_masks_private_intent_and_preserves_mulligan() {
        use engine_core::{CardZone, PickIntent};
        let mut foreign = Vec::new();
        for intent in [
            PickIntent::Search(CardZone::Security),
            PickIntent::OptionalStep,
            PickIntent::Mulligan,
        ] {
            for seat in 0..2 {
                let game = GameResync {
                    room_id: "room".into(),
                    match_id: "private".into(),
                    seat,
                    nonce: 4,
                    proj: intent_projection(intent),
                    log: vec![],
                };
                let wire = serde_json::to_value(snapshot_frame(&game, HashMap::new())).unwrap();
                assert_intent_wire(&wire, seat, intent);
                assert_eq!(wire["state"]["board_base_seq"], 0);
                if seat == 0 && intent != PickIntent::Mulligan {
                    foreign.push(wire);
                }
            }
        }
        assert_eq!(
            foreign[0], foreign[1],
            "eligibility must not change the foreign reconnect"
        );
    }

    #[test]
    fn socket_private_events_and_reconnect_history_use_the_seat_authority() {
        let reg = card_registry();
        let scenario = serde_json::from_value(serde_json::json!({
            "memory": 10, "players": [{"hand": ["BT1-087"], "security": ["ST2-03", "ST1-03"]}, {}]
        }))
        .unwrap();
        let record = live_match::scenario_record(&reg, &scenario).unwrap();
        let (record, paused) = live_match::advance_record(
            &reg,
            record,
            live_match::StepOp::Act(engine_core::Action::PlayFromHand { player: 0, idx: 0 }),
        )
        .unwrap();
        let tokens = ["a".into(), "b".into()];
        let step = StepDelivery {
            room_id: "room",
            match_id: "privacy",
            seat_tokens: &tokens,
            nonce: 1,
            started: false,
            output: &paused.output,
            views: &paused.views,
            new_entries: &[],
            fault_seat: None,
        };
        for seat in 0..2 {
            let wire = serde_json::to_string(&seat_frame(&step, seat, HashMap::new())).unwrap();
            assert_eq!(wire.contains("ST2-03"), seat == 0);
            assert_eq!(paused.views[seat].card_ids.contains("ST2-03"), seat == 0);
        }
        let restored: live_match::MatchRecord =
            serde_json::from_slice(&serde_json::to_vec(&record).unwrap()).unwrap();
        for seat in 0..2 {
            let (_, mut snapshot) = run_step(
                &reg,
                EngineInput::step(restored.cont.clone(), live_match::StepOp::Read),
            )
            .unwrap();
            snapshot.as_snapshot(restored.board_seq);
            let game = GameResync {
                room_id: "room".into(),
                match_id: "privacy".into(),
                seat,
                nonce: 1,
                proj: snapshot,
                log: restored.log.clone(),
            };
            let wire = serde_json::to_value(snapshot_frame(&game, HashMap::new())).unwrap();
            assert_eq!(wire.to_string().contains("ST2-03"), seat == 0);
            assert!(
                !wire["state"]["in_flight_events"]
                    .as_array()
                    .unwrap()
                    .is_empty()
            );
            assert!(
                wire["state"]
                    .get("events")
                    .is_none_or(|events| events.as_array().unwrap().is_empty())
            );
        }
        let (record, _) = live_match::advance_record(
            &reg,
            record,
            live_match::StepOp::Resume(engine_core::Answer::Indices(vec![1])),
        )
        .unwrap();
        let record = serde_json::from_slice::<live_match::MatchRecord>(
            &serde_json::to_vec(&record).unwrap(),
        )
        .unwrap();
        for seat in 0..2 {
            let entries: Vec<_> = record
                .log
                .iter()
                .map(|entry| entry.project(engine_core::EventViewer::Seat(seat)))
                .collect();
            let mut ids = std::collections::HashSet::new();
            for entry in &entries {
                live_match::collect_event_ids(&entry.events, &mut ids);
            }
            let wire = serde_json::to_string(&ServerMsg::LogDelta {
                room_id: "room".into(),
                match_id: "m1".into(),
                entries,
                cards: HashMap::new(),
                text_review_required: false,
            })
            .unwrap();
            assert_eq!(wire.contains("ST2-03"), seat == 0);
            assert_eq!(ids.contains("ST2-03"), seat == 0);
            assert!(wire.contains("ST1-03"));
        }
    }

    #[test]
    fn only_the_seat_whose_step_was_abandoned_is_told_it_failed() {
        // The failure rides on the board of the seat that SENT the abandoned input; the opponent
        // gets the same board with nothing to retry, so a `fault` on their frame would show them
        // an error for a step they never took.
        //
        // REVERT-PROOF: widen the condition to `step.fault_seat.is_some()` and seat 1's frame
        // carries the fault too → the second assertion fails.
        let proj = projection();
        let tokens = ["seat-0".to_string(), "seat-1".to_string()];
        let step = StepDelivery {
            room_id: "room",
            match_id: "m1",
            seat_tokens: &tokens,
            nonce: 4,
            started: false,
            output: &proj.output,
            views: &proj.views,
            new_entries: &[],
            fault_seat: Some(0),
        };
        let ServerMsg::State { fault: faulted, .. } = seat_frame(&step, 0, HashMap::new()) else {
            panic!("a step that is not the opening pushes `State`");
        };
        assert!(
            faulted.is_some(),
            "the seat whose input was abandoned must be told so"
        );
        let ServerMsg::State { fault: other, .. } = seat_frame(&step, 1, HashMap::new()) else {
            panic!("a step that is not the opening pushes `State`");
        };
        assert!(
            other.is_none(),
            "the opponent has nothing to retry and must not be shown a failure"
        );
    }

    #[test]
    fn a_step_that_resolved_carries_no_failure_to_either_seat() {
        // The other half of the contract: with no abandoned seat, `fault`'s presence is the
        // failure itself, so an ordinary push must not carry the key at all.
        let proj = projection();
        let tokens = ["seat-0".to_string(), "seat-1".to_string()];
        let step = StepDelivery {
            room_id: "room",
            match_id: "m1",
            seat_tokens: &tokens,
            nonce: 4,
            started: false,
            output: &proj.output,
            views: &proj.views,
            new_entries: &[],
            fault_seat: None,
        };
        for seat in [0, 1] {
            let wire = serde_json::to_value(seat_frame(&step, seat, HashMap::new()))
                .expect("the frame serializes");
            assert!(
                wire.get("fault").is_none(),
                "seat {seat} must receive no failure marker: {wire}"
            );
        }
    }
    #[tokio::test]
    #[ignore = "requires dedicated REDIS_URL and ABUSE_TEST_REDIS_URL"]
    async fn last_disconnect_retries_a_busy_shared_lifecycle_instead_of_losing_grace() {
        use live_match::RoomStore;
        let (mut s, rooms) = socket_test_state().await;
        s.rate_limiter = Arc::new(
            crate::rate_limit::RateLimiter::connect(
                &std::env::var("ABUSE_TEST_REDIS_URL").unwrap(),
            )
            .await
            .unwrap(),
        );
        let token = format!("retry-{}", uuid::Uuid::new_v4());
        let room = socket_test_room(&s, rooms.as_ref(), &token).await;
        let (connection, _frames) = socket_test_connection(&s, &token, Some(room.id.clone()));
        let gate = AccountGate::acquire(&s.rate_limiter, &token).await.unwrap();
        let closing_state = s.clone();
        let closing = tokio::spawn(async move { connection.close(&closing_state).await.unwrap() });
        tokio::time::sleep(Duration::from_millis(2200)).await;
        assert!(
            !closing.is_finished(),
            "a busy gate must retain cleanup work"
        );
        assert_eq!(
            rooms
                .get_room(&room.id)
                .await
                .unwrap()
                .unwrap()
                .dc_deadlines[0],
            None
        );
        drop(gate);
        tokio::time::timeout(Duration::from_secs(4), closing)
            .await
            .unwrap()
            .unwrap();
        assert!(
            rooms
                .get_room(&room.id)
                .await
                .unwrap()
                .unwrap()
                .dc_deadlines[0]
                .is_some()
        );
    }

    #[tokio::test]
    #[ignore = "requires dedicated REDIS_URL and ABUSE_TEST_REDIS_URL"]
    async fn cancelled_partial_attach_retains_its_identity_for_final_disconnect() {
        use live_match::{
            RoomStore,
            test_rooms::{PausedRoomStore, SocketPause},
        };
        let rooms = Arc::new(PausedRoomStore::default());
        let mut s = socket_test_state_with(rooms.clone()).await;
        s.rate_limiter = Arc::new(
            crate::rate_limit::RateLimiter::connect(
                &std::env::var("ABUSE_TEST_REDIS_URL").unwrap(),
            )
            .await
            .unwrap(),
        );
        let token = format!("partial-{}", uuid::Uuid::new_v4());
        let room = socket_test_room(&s, rooms.as_ref(), &token).await;
        let (existing, _old_frames) = socket_test_connection(&s, &token, Some(room.id.clone()));
        let sock = existing.entry.as_ref().unwrap().clone();
        s.local_sockets.unregister(existing.reg_id.unwrap());
        let mut connection = SocketConnection::default();
        rooms.arm(SocketPause::Presence);
        let mut attaching = Box::pin(connection.attach(&s, sock));
        tokio::select! {
            _ = rooms.wait_paused() => {},
            result = &mut attaching => panic!("attach should pause: {result:?}"),
        }
        drop(attaching);
        assert!(connection.entry.is_some());
        assert!(connection.account_lease.is_some());
        rooms.resume();
        connection.close(&s).await.unwrap();
        assert!(!s.rate_limiter.connected_elsewhere(&token).await.unwrap());
        assert!(
            rooms
                .get_room(&room.id)
                .await
                .unwrap()
                .unwrap()
                .dc_deadlines[0]
                .is_some()
        );
    }

    #[tokio::test]
    #[ignore = "requires dedicated REDIS_URL"]
    async fn failed_snapshot_never_authorizes_a_partially_synchronized_socket() {
        let (s, _) = socket_test_state().await;
        let token = "oversized-snapshot";
        let room = s
            .live
            .create_room(token, &"x".repeat(4 * 1024 * 1024), "Snapshot", None)
            .await
            .unwrap();
        let (mut connection, mut frames) = socket_test_connection(&s, token, Some(room.id));
        let sock = connection.entry.as_ref().unwrap();
        synchronize_socket(&s, sock, &mut connection.room_id).await;
        assert_eq!(sock.synced_generation.load(Ordering::Acquire), 0);
        assert!(sock.sync_token.read().unwrap().is_none());
        while let Ok(frame) = frames.try_recv() {
            assert!(!matches!(frame, ServerMsg::Synchronized { .. }));
        }
    }
    #[tokio::test]
    #[ignore = "requires dedicated REDIS_URL"]
    async fn long_snapshot_waits_for_a_healthy_writer_and_delivers_every_log_before_ready() {
        let (s, rooms) = socket_test_state().await;
        let room = socket_test_room(&s, rooms.as_ref(), "long-snapshot").await;
        let id = room.match_id.as_ref().unwrap();
        let (mut record, version) = s.match_store.load_match(id).await.unwrap().unwrap();
        record.log = (0..1500)
            .map(|seq| LogEntry {
                seq,
                turn_count: 1,
                actor: 0,
                action: None,
                events: Default::default(),
            })
            .collect();
        record.next_seq = 1500;
        s.match_store
            .store_match(id, record, version)
            .await
            .unwrap();
        let (mut connection, mut receiver) =
            socket_test_connection(&s, "long-snapshot", Some(room.id));
        let reader = tokio::spawn(async move {
            let mut seqs = Vec::new();
            loop {
                let frame = receiver.recv().await.unwrap();
                match frame {
                    ServerMsg::LogDelta { entries, .. } => {
                        seqs.extend(entries.into_iter().map(|e| e.seq))
                    }
                    ServerMsg::Synchronized { .. } => return seqs,
                    _ => {}
                }
                tokio::time::sleep(Duration::from_millis(1)).await;
            }
        });
        let sock = connection.entry.as_ref().unwrap();
        synchronize_socket(&s, sock, &mut connection.room_id).await;
        let seqs = tokio::time::timeout(Duration::from_secs(3), reader)
            .await
            .unwrap()
            .unwrap();
        assert_eq!(seqs, (0..1500).collect::<Vec<_>>());
        assert!(!sock.tx.terminating());
        assert!(sock.sync_token.read().unwrap().is_some());
        assert_eq!(sock.synced_generation.load(Ordering::Acquire), 1);
    }
    #[tokio::test]
    #[ignore = "requires dedicated REDIS_URL"]
    async fn failed_presence_publication_does_not_extend_the_committed_grace() {
        use live_match::{MatchBus, RoomStore, StoreError, SubscriptionState};
        use std::sync::atomic::AtomicBool;
        struct ToggleBus {
            blocked: AtomicBool,
            inner: live_match::MemBus,
        }
        #[async_trait::async_trait]
        impl MatchBus for ToggleBus {
            async fn publish(&self, event: &BusEvent) -> Result<(), StoreError> {
                if self.blocked.load(Ordering::Acquire) {
                    Err(StoreError::Backend("controlled publication outage".into()))
                } else {
                    self.inner.publish(event).await
                }
            }
            fn subscribe(&self) -> tokio::sync::broadcast::Receiver<BusEvent> {
                self.inner.subscribe()
            }
            fn subscription(&self) -> tokio::sync::watch::Receiver<SubscriptionState> {
                self.inner.subscription()
            }
        }
        let (mut s, rooms) = socket_test_state().await;
        let room = socket_test_room(&s, rooms.as_ref(), "publish-retry").await;
        let bus = Arc::new(ToggleBus {
            blocked: AtomicBool::new(true),
            inner: live_match::MemBus::new(),
        });
        s.live = Arc::new(live_match::LiveService::new(
            rooms.clone(),
            s.match_store.clone(),
            bus.clone(),
            s.registry.clone(),
        ));
        let (connection, _frames) =
            socket_test_connection(&s, "publish-retry", Some(room.id.clone()));
        let closing = tokio::spawn(async move { connection.close(&s).await.unwrap() });
        let deadline = tokio::time::timeout(Duration::from_secs(2), async {
            loop {
                if let Some(deadline) = rooms
                    .get_room(&room.id)
                    .await
                    .unwrap()
                    .unwrap()
                    .dc_deadlines[0]
                {
                    break deadline;
                }
                tokio::task::yield_now().await;
            }
        })
        .await
        .unwrap();
        tokio::time::sleep(Duration::from_millis(2200)).await;
        assert!(!closing.is_finished());
        assert_eq!(
            rooms
                .get_room(&room.id)
                .await
                .unwrap()
                .unwrap()
                .dc_deadlines[0],
            Some(deadline)
        );
        bus.blocked.store(false, Ordering::Release);
        tokio::time::timeout(Duration::from_secs(3), closing)
            .await
            .unwrap()
            .unwrap();
        assert_eq!(
            rooms
                .get_room(&room.id)
                .await
                .unwrap()
                .unwrap()
                .dc_deadlines[0],
            Some(deadline)
        );
    }
    #[tokio::test]
    #[ignore = "requires dedicated REDIS_URL and isolated ABUSE_TEST_REDIS_URL with ACL administration"]
    async fn failed_lease_release_cannot_masquerade_as_a_healthy_remote_socket() {
        use live_match::RoomStore;
        let url = std::env::var("ABUSE_TEST_REDIS_URL").unwrap();
        let mut admin = redis::Client::open(url.clone())
            .unwrap()
            .get_multiplexed_async_connection()
            .await
            .unwrap();
        let username = format!("abuse_test_{}", uuid::Uuid::new_v4().simple());
        let _: () = redis::cmd("ACL")
            .arg("SETUSER")
            .arg(&username)
            .arg("on")
            .arg(">public-test-password")
            .arg("~diginexus:*")
            .arg("+@all")
            .arg("-zrem")
            .query_async(&mut admin)
            .await
            .unwrap();
        let restricted = url.replacen(
            "redis://",
            &format!("redis://{username}:public-test-password@"),
            1,
        );
        let (mut s, rooms) = socket_test_state().await;
        s.rate_limiter = Arc::new(
            crate::rate_limit::RateLimiter::connect(&restricted)
                .await
                .unwrap(),
        );
        let token = format!("release-{}", uuid::Uuid::new_v4());
        let room = socket_test_room(&s, rooms.as_ref(), &token).await;
        let (mut connection, _frames) = socket_test_connection(&s, &token, Some(room.id.clone()));
        connection.account_lease = Some(SocketLease::pending(
            s.rate_limiter.clone(),
            vec![Budget::new("connections-account", &token, 4, 30)],
        ));
        connection
            .account_lease
            .as_mut()
            .unwrap()
            .activate(Arc::new(tokio::sync::Notify::new()))
            .await
            .unwrap();
        let closing = tokio::spawn(async move { connection.close(&s).await.unwrap() });
        tokio::time::sleep(Duration::from_millis(1200)).await;
        assert!(
            !closing.is_finished(),
            "failed release must retain cleanup responsibility"
        );
        assert_eq!(
            rooms
                .get_room(&room.id)
                .await
                .unwrap()
                .unwrap()
                .dc_deadlines[0],
            None
        );
        let _: () = redis::cmd("ACL")
            .arg("SETUSER")
            .arg(&username)
            .arg("+zrem")
            .query_async(&mut admin)
            .await
            .unwrap();
        tokio::time::timeout(Duration::from_secs(4), closing)
            .await
            .unwrap()
            .unwrap();
        assert!(
            rooms
                .get_room(&room.id)
                .await
                .unwrap()
                .unwrap()
                .dc_deadlines[0]
                .is_some()
        );
        let _: usize = redis::cmd("ACL")
            .arg("DELUSER")
            .arg(username)
            .query_async(&mut admin)
            .await
            .unwrap();
    }
}
