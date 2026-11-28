//! Hotseat match server. HTTP delivery over the `live-match` subsystem
//! a match is a serialized [`engine_core::Continuation`] held by the
//! [`MatchStore`](live_match::MatchStore); each request loads it, runs one engine step via
//! `live_match`, enriches the visible cards with DB display data, and stores it back. The
//! client renders the per-seat `PlayerView` + the engine's `legal_actions` and echoes a chosen
//! [`Action`] back.
//!
//! `api` stays a pure delivery layer: every rule decision comes from `engine-core` (through
//! `live-match`); this module re-derives no rules, and adds only card-display enrichment (the
//! one DB-touching concern, shared in [`super::display`]) + the HTTP wire shape.

use std::collections::{HashMap, HashSet};

use axum::Json;
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use serde::{Deserialize, Serialize};

use engine_core::{Action, Answer, Continuation, Pid};
use live_match::{
    BotSeat, EngineInput, MatchOrigin, MatchRecord, Scenario, StepOp, StepProjection,
    advance_record, collect_event_ids, construction_violation, entries_since, run_step,
    scenario_record, to_engine_deck, unsupported_cards,
};
use match_ai::Difficulty;

use super::auth::AuthUser;
use super::bot_drive::{BotDriveOut, auto_drive_bot};
use super::display::{BotStep, CardDisplay, HandoverView, MatchState, enrich, enrich_committed};
use super::replays;
use crate::error::{ApiError, bad_request};
use crate::state::AppState;
use crate::telemetry::Metrics;

// ── Request / response DTOs ──────────────────────────────────────────────────

/// Optional bot opponent. `seat` is which seat the bot plays (0 or 1); `difficulty`
/// is the wire name (`"easy"` / `"medium"` / `"hard"` / `"expert"`) parsed by
/// [`match_ai::Difficulty`].
#[derive(Debug, Deserialize)]
pub(crate) struct BotConfigBody {
    seat: Pid,
    difficulty: String,
}

#[derive(Debug, Deserialize)]
pub(crate) struct CreateBody {
    /// Player 0's deck as a DCG deck code.
    deck_a: String,
    /// Player 1's deck as a DCG deck code.
    deck_b: String,
    /// Who takes the first turn (0 or 1). Out-of-range / absent → 0.
    #[serde(default)]
    first: Option<Pid>,
    /// Shuffle seed; absent → a wall-clock seed (a fresh game each time).
    #[serde(default)]
    seed: Option<u64>,
    /// When present, the named seat is played by a server-auto-driven bot.
    #[serde(default)]
    bot: Option<BotConfigBody>,
}

#[derive(Debug, Deserialize)]
pub(crate) struct ActionBody {
    action: Action,
    presentation_viewer: Option<Pid>,
}

#[derive(Debug, Deserialize)]
pub(crate) struct AnswerBody {
    answer: Answer,
    presentation_viewer: Option<Pid>,
}

/// Which seat is conceding (the OTHER seat wins). Hotseat/bot only.
#[derive(Debug, Deserialize)]
pub(crate) struct ConcedeBody {
    seat: Pid,
}

#[derive(Debug, Default, Deserialize)]
pub(crate) struct LangQuery {
    lang: Option<String>,
}

// ── Helpers ──────────────────────────────────────────────────────────────────

/// A wall-clock shuffle seed for a fresh game (no determinism needed — tests pass an
/// explicit seed instead). Stays in `api` (delivery): the engine-driving core is
/// deterministic and never reads the wall clock.
fn default_seed() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(0)
}

fn lang(q: &LangQuery) -> &str {
    q.lang.as_deref().unwrap_or("en")
}

/// Validate the wire bot config into the stored [`BotSeat`], or a 400. `difficulty` is mapped
/// to its opaque byte here so `live-match` never sees `match-ai`'s `Difficulty`.
fn validate_bot(b: &BotConfigBody) -> Result<BotSeat, ApiError> {
    if b.seat >= 2 {
        return Err(bad_request("bot seat must be 0 or 1"));
    }
    let difficulty = Difficulty::parse(&b.difficulty)
        .ok_or_else(|| bad_request(format!("unknown bot difficulty: {}", b.difficulty)))?;
    Ok(BotSeat {
        seat: b.seat,
        difficulty: difficulty.as_u8(),
    })
}

/// The seat the hotseat client watches. A human-vs-human hotseat client follows the acting seat
/// (one person controls both). A BOT match has a FIXED human seat — it must NEVER be shown the
/// bot's view, or the board flips to the bot's perspective on the bot's turn (e.g. on reload while
/// the bot is still to act, or if the bot's drive stalled).
fn client_viewer(bot: Option<BotSeat>, to_act: Pid) -> Pid {
    match bot {
        Some(b) => 1 - b.seat,
        None => to_act,
    }
}

fn handover_view(
    proj: &StepProjection,
    viewer: Pid,
    previous_viewer: Option<Pid>,
) -> Option<&live_match::SeatView> {
    previous_viewer
        .filter(|previous| *previous != viewer)
        .and_then(|previous| proj.views.get(previous))
}

fn presentation_viewer(viewer: Option<Pid>, origin: &MatchOrigin) -> Result<Option<Pid>, ApiError> {
    if viewer.is_some_and(|seat| seat > 1) {
        return Err(bad_request("presentation_viewer must be 0 or 1"));
    }
    // Ownerless non-playground records may belong to an online room.
    Ok(viewer.filter(|_| origin.bot.is_none() && (origin.owner.is_some() || origin.playground)))
}

/// Include only the outgoing boards needed by the existing local handover animation.
fn presentation_ids(
    proj: &StepProjection,
    viewer: Pid,
    previous_viewer: Option<Pid>,
) -> HashSet<String> {
    let mut ids = proj.views[viewer].card_ids.clone();
    if let Some(outgoing) = handover_view(proj, viewer, previous_viewer) {
        ids.extend(outgoing.board_card_ids.iter().cloned());
    }
    ids
}

/// Assemble the wire `MatchState` from a step projection + enriched card display, from `viewer`'s
/// masked seat view (see [`client_viewer`]). The online path routes each seat its own
/// `views[seat]` separately.
fn assemble(
    match_id: String,
    proj: StepProjection,
    cards: HashMap<String, CardDisplay>,
    bot_steps: Vec<BotStep>,
    replay_id: Option<String>,
    viewer: Pid,
    previous_viewer: Option<Pid>,
) -> MatchState {
    let handover = handover_view(&proj, viewer, previous_viewer).map(|v| HandoverView {
        view: v.view.clone(),
        board_deltas: v.deltas.clone(),
    });
    let StepProjection { output, views, .. } = proj;
    let [v0, v1] = views;
    let seat_view = if viewer == 1 { v1 } else { v0 };
    let view = seat_view.view;
    let pending_chooser = output.decision.as_ref().map(|d| d.chooser);
    let pending_intent = output.pending_intent_for_seat(viewer);
    // The fixed human viewer may observe a stalled bot. Public pending metadata supports
    // heal; the chooser's private decision and action payload stay behind the shared gate.
    let (decision, legal_actions, action_costs) = output.gate_for_seat(viewer);
    MatchState {
        revision: None,
        text_review_required: false,
        match_id,
        to_act: output.to_act,
        view,
        board_seq: output.board_seq,
        board_base_seq: output.board_base_seq,
        board_deltas: seat_view.deltas,
        handover,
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
        events: output
            .events
            .project(engine_core::EventViewer::Seat(viewer)),
        in_flight_events: output
            .in_flight_events
            .project(engine_core::EventViewer::Seat(viewer)),
        in_flight_from: output.in_flight_from,
        steps_committed: output.steps_committed,
        bot_steps,
        replay_id,
        opening_committed: output.opening_committed,
        // The paths that can answer 2xx while a step was abandoned — match creation and the
        // GET heal — add theirs afterwards (`MatchState::with_fault`). An action or an answer
        // reports one by FAILING (500) instead, because there the abandoned step IS the reply.
        fault: None,
    }
}

/// The body a match CREATION answers with. Separate from [`assemble`] because a creation is the
/// one success that may also be reporting a failure: the opening bot drive can be abandoned, and
/// the marker for that is read off the SAME projection the board comes from — so no call site can
/// assemble a created state and forget to look.
fn created_reply(
    match_id: String,
    proj: StepProjection,
    cards: HashMap<String, CardDisplay>,
    bot_steps: Vec<BotStep>,
    viewer: Pid,
) -> MatchState {
    let fault = proj.fault;
    assemble(match_id, proj, cards, bot_steps, None, viewer, None).with_fault(fault)
}

/// The body a match READ answers with. The heal it may run is a bot drive like any other, so it
/// can end on an abandoned step — and a read is not the player's move: failing it would deny them
/// the board the heal just recovered, and every later reload would fail the same way. So the
/// marker rides in the body, and (as in [`created_reply`]) it is read off the SAME projection the
/// board comes from, so no call site can render a healed state and forget to look.
fn read_reply(
    match_id: String,
    proj: StepProjection,
    cards: HashMap<String, CardDisplay>,
    replay_id: Option<String>,
    viewer: Pid,
) -> MatchState {
    let fault = proj.fault;
    // A read never drives the bot on its own, so it has no bot steps to replay.
    assemble(match_id, proj, cards, Vec::new(), replay_id, viewer, None).with_fault(fault)
}

/// Look up a match record or return a 404.
async fn load_or_404(
    s: &AppState,
    id: &str,
) -> Result<(MatchRecord, live_match::Version), ApiError> {
    s.match_store
        .load_match(id)
        .await?
        .ok_or_else(|| ApiError(StatusCode::NOT_FOUND, "match not found".into()))
}

/// The one entry point every match-operating endpoint uses: load, then gate on OWNERSHIP, then
/// refuse a defective record — in that order, in one place, so no call site can reorder them.
///
/// The order matters: `require_owner` deliberately answers 404 for someone else's match so an id
/// never leaks its existence, and a defect check running first would leak it right back (a
/// stranger probing a broken id would get 500 where every other id gives 404).
pub(crate) async fn load_for(
    s: &AppState,
    id: &str,
    user: Option<&AuthUser>,
) -> Result<(MatchRecord, live_match::Version), ApiError> {
    let (record, ver) = match load_or_404(s, id).await {
        Err(error) if error.0 == StatusCode::NOT_FOUND && uuid::Uuid::parse_str(id).is_ok() => {
            if let Some(user) = user
                && let Some(row) = repo::recording::by_match(s.uow.db(), id).await?
                && row.state == "interrupted"
                && [row.player0_user_id, row.player1_user_id].contains(&Some(user.id))
            {
                return Err(ApiError(StatusCode::GONE, "service_interrupted".into()));
            }
            return Err(error);
        }
        result => result?,
    };
    gate_record(id, &record, user)?;
    Ok((record, ver))
}

/// The gate every match-operating endpoint applies to a loaded record: OWNERSHIP first, then
/// integrity. Pure (and therefore tested) because the ORDER is the load-bearing part — see
/// [`require_owner`] on why a stranger must not be able to tell a broken id from a missing one.
pub(crate) fn gate_record(
    id: &str,
    record: &MatchRecord,
    user: Option<&AuthUser>,
) -> Result<(), ApiError> {
    require_owner(&record.origin, user)?;
    tracing::Span::current().record("match_id", id);
    reject_defective(id, record)
}

/// Refuse a record whose §5-2 opening is unaccounted for (see
/// [`MatchRecord::validate`]). A 500, not a 404: the id exists and the data behind it is broken,
/// so it must be loud in the logs instead of reading like a mistyped URL.
fn reject_defective(id: &str, record: &MatchRecord) -> Result<(), ApiError> {
    match record.validate() {
        Ok(()) => Ok(()),
        Err(defect) => {
            tracing::error!(ops_event = "match_record_damaged", match_id = id, %defect);
            Err(ApiError(
                StatusCode::INTERNAL_SERVER_ERROR,
                "match record is damaged".into(),
            ))
        }
    }
}

/// Gate the operations that only make sense on a match that has actually begun.
/// While the §5-2 opening is in flight `committed` is the empty placeholder holding the deal, so
/// conceding would stamp a result onto a board with no cards (and persist a frameless replay).
fn require_started(cont: &Continuation) -> Result<(), ApiError> {
    if cont.pregame.is_some() {
        return Err(ApiError(
            StatusCode::CONFLICT,
            "match has not started yet".into(),
        ));
    }
    Ok(())
}

/// HTTP serves local owners and explicit anonymous playgrounds. Other ownerless records may
/// be online matches; their seat authorization belongs to WebSocket. Reject before projection
/// or mutation, using the same 404 as a missing id.
fn require_owner(origin: &MatchOrigin, user: Option<&AuthUser>) -> Result<(), ApiError> {
    match &origin.owner {
        None if origin.playground => Ok(()),
        Some(o) if user.is_some_and(|u| u.id.to_string() == *o) => Ok(()),
        _ => Err(ApiError(StatusCode::NOT_FOUND, "match not found".into())),
    }
}

// ── Handlers ─────────────────────────────────────────────────────────────────

/// POST `/v1/matches` — start a game from two deck codes; returns the initial state
/// (paused on the first player's mulligan decision).
///
/// 201 even when the bot's opening drive is ABANDONED: the match exists, so the body carries the
/// failure (`fault`) rather than a status that would deny it — see [`MatchState::with_fault`].
pub(crate) async fn create(
    State(s): State<AppState>,
    fence: Option<axum::Extension<live_match::WriteFence>>,
    user: AuthUser,
    Query(q): Query<LangQuery>,
    Json(body): Json<CreateBody>,
) -> Result<(StatusCode, Json<MatchState>), ApiError> {
    let s = crate::ai_work::guarded(s, fence);
    // Member-gated, same bar as the PvP Hello gate: a match creates durable server
    // state (Redis record + a permanent replay), so it belongs to a VERIFIED account.
    let row = s
        .uow
        .user_repo()
        .find_by_id(user.id)
        .await?
        .ok_or_else(|| ApiError(StatusCode::UNAUTHORIZED, "unauthorized".into()))?;
    if !row.email_verified {
        return Err(ApiError(StatusCode::FORBIDDEN, "email unverified".into()));
    }
    let deck_a = deck_codec::decode(&body.deck_a).map_err(bad_request)?;
    let deck_b = deck_codec::decode(&body.deck_b).map_err(bad_request)?;
    let d0 = to_engine_deck(&deck_a);
    let d1 = to_engine_deck(&deck_b);

    check_deck_construction(&s.registry, &d0, &d1)?;

    // Reject decks containing cards the engine doesn't implement yet (an unknown card would
    // silently play as a cost-0, effect-less placeholder) — fail loudly with the offenders.
    let unsupported = unsupported_cards(&s.registry, &[&d0, &d1]);
    if !unsupported.is_empty() {
        tracing::warn!("create rejected: unsupported cards {unsupported:?}");
        return Err(bad_request(format!(
            "deck contains {} card(s) the engine doesn't support yet: {}",
            unsupported.len(),
            unsupported.join(", ")
        )));
    }

    let first = body.first.filter(|p| *p < 2).unwrap_or(0);
    let seed = body.seed.unwrap_or_else(default_seed);
    // An optional bot opponent on one seat (validated → opaque stored form).
    let bot = body.bot.as_ref().map(validate_bot).transpose()?;

    let mode = s.match_store.recording_mode().await?;
    if mode == live_match::RecordingMode::Paused {
        return Err(crate::rate_limit::busy());
    }
    let recording = if mode == live_match::RecordingMode::Recorded {
        let seats = replays::hotseat_seats(
            Some((user.id, user.display_name.clone())),
            bot.map(|b| b.seat),
        );
        Some(live_match::Recording::new(seats.map(
            |(owner, display_name)| live_match::SeatIdentity {
                token: owner.map(|id| id.to_string()).unwrap_or_default(),
                display_name,
            },
        )))
    } else {
        None
    };
    let frames = if recording.is_some() {
        live_match::FrameProjection::Recorded
    } else {
        live_match::FrameProjection::PerSeat
    };

    let registry = s.registry.clone();
    let BotDriveOut {
        record: rec,
        proj,
        steps: bot_steps,
        card_ids: bot_ids,
    } = crate::ai_work::cpu(&s, move || {
        let (cont, mut proj) = live_match::run_step_with(
            &registry,
            EngineInput::Begin {
                d0,
                d1,
                first,
                seed,
            },
            frames,
        )?;
        let origin = MatchOrigin {
            deck_a: body.deck_a.clone(),
            deck_b: body.deck_b.clone(),
            first,
            seed,
            bot,
            // A real match (hotseat / vs bot) stops at every breeding phase for a manual skip;
            // `advance_record` re-asserts this onto the engine each step (survives the pregame rebuild).
            manual_breeding_skip: true,
            playground: false,
            owner: Some(user.id.to_string()),
        };
        let rec = live_match::record_opening(&registry, cont, &mut proj, origin, recording)?;
        // If the bot is the first player, drive its opening (mulligan / breeding) before
        // the initial response, so the client always opens on the human's own turn. B2: the per-step
        // snapshots let the client replay the bot's opening one step at a time.
        auto_drive_bot(&registry, rec, proj).map_err(ApiError::from)
    })
    .await??;

    // Enrich (DB read) before persisting: a failed enrich returns 500 without storing a match the
    // client believes never started. Enrich the final view AND every bot replay step's cards.
    // Enrich + render the HUMAN seat (a bot match must not show the bot's view).
    let viewer = client_viewer(bot, proj.output.to_act);
    let mut ids = proj.views[viewer].card_ids.clone();
    ids.extend(bot_ids);
    let cards = enrich(&s, &ids, lang(&q)).await?;
    let (match_id, revision) = s.match_store.new_match(rec).await?;
    Ok((
        StatusCode::CREATED,
        Json(created_reply(match_id, proj, cards, bot_steps, viewer).with_revision(revision)),
    ))
}

/// POST `/internal/playground/matches` — battle playground: start a match from a
/// hand-authored board scenario instead of deck codes (a dev/debug tool — the `/internal/*`
/// prefix keeps it operator-only behind the reverse proxy). The created match then plays
/// through the ordinary state/action/answer/log endpoints like any hotseat game.
pub(crate) async fn playground_create(
    State(s): State<AppState>,
    fence: Option<axum::Extension<live_match::WriteFence>>,
    Query(q): Query<LangQuery>,
    Json(sc): Json<Scenario>,
) -> Result<(StatusCode, Json<MatchState>), ApiError> {
    let s = crate::ai_work::guarded(s, fence);
    let registry = s.registry.clone();
    let (
        bot,
        BotDriveOut {
            record: rec,
            proj,
            steps: bot_steps,
            card_ids: bot_ids,
        },
    ) = crate::ai_work::cpu(&s, move || {
        let rec = scenario_record(&registry, &sc).map_err(bad_request)?;
        let bot = rec.origin.bot;
        // Project the initial board read-only (nothing is in flight on a fresh scenario).
        let (_cont, mut proj) =
            run_step(&registry, EngineInput::step(rec.cont.clone(), StepOp::Read))?;
        proj.as_snapshot(rec.board_seq);
        // A bot-seated scenario whose bot moves first (or must answer first) is driven at
        // creation, exactly like the deck-code create path — the client always opens on the
        // human's own turn, with the bot's steps replayable.
        Ok::<_, ApiError>((bot, auto_drive_bot(&registry, rec, proj)?))
    })
    .await??;
    let viewer = client_viewer(bot, proj.output.to_act);
    let mut ids = proj.views[viewer].card_ids.clone();
    ids.extend(bot_ids);
    let cards = enrich(&s, &ids, lang(&q)).await?;
    let (match_id, revision) = s.match_store.new_match(rec).await?;
    Ok((
        StatusCode::CREATED,
        Json(created_reply(match_id, proj, cards, bot_steps, viewer).with_revision(revision)),
    ))
}

/// GET `/v1/matches/{id}` — the current state for the seat that must act.
pub(crate) async fn get_state(
    State(s): State<AppState>,
    fence: Option<axum::Extension<live_match::WriteFence>>,
    user: Option<AuthUser>,
    Path(id): Path<String>,
    Query(q): Query<LangQuery>,
) -> Result<Json<MatchState>, ApiError> {
    let admitted = fence.is_some();
    let s = crate::ai_work::guarded(s, fence);
    let (record, ver) = load_for(&s, &id, user.as_ref()).await?;
    let mut revision = ver;
    let bot = record.origin.bot;
    let replay_id = if let Some(recording) = &record.recording {
        repo::recording::published_id(s.uow.db(), recording.id)
            .await?
            .map(|id| id.to_string())
    } else {
        record.replay_id.clone()
    };
    // Read-only in the common case: restore re-derives the pending decision; nothing is
    // committed, so the record is left untouched (no write-back, no logging).
    let registry = s.registry.clone();
    let cont = record.cont.clone();
    let (_cont, mut proj) = crate::ai_work::cpu(&s, move || {
        run_step(&registry, EngineInput::step(cont, StepOp::Read))
    })
    .await??;
    // A read is not a step: blank the engine's current-run event list (and its board stream)
    // so a page (re)load never re-animates facts the action pushes already delivered
    // and re-base the client's board cursor on where the stream actually stands.
    proj.as_snapshot(record.board_seq);
    // Heal only an admitted BOT choice and return the board that was actually saved.
    let mut healed_ids: Vec<String> = Vec::new();
    let proj = if super::bot_drive::stranded_on_bot(bot, &proj.output) {
        if !admitted {
            return Err(crate::rate_limit::busy());
        }
        tracing::warn!(id = %id, "healing a record stranded on the bot's own decision");
        let registry = s.registry.clone();
        let out =
            crate::ai_work::cpu(&s, move || auto_drive_bot(&registry, record, proj)).await??;
        healed_ids.extend(out.card_ids);
        let healed_board_seq = out.record.board_seq;
        revision = s.match_store.store_match(&id, out.record, ver).await?;
        let mut p = out.proj;
        p.as_snapshot(healed_board_seq);
        p
    } else {
        proj
    };
    // A bot match always shows the HUMAN seat (never the bot's view, even when it is the
    // bot's turn on reload). Enrich + render from that same seat.
    let viewer = client_viewer(bot, proj.output.to_act);
    let mut ids = proj.views[viewer].card_ids.clone();
    ids.extend(healed_ids);
    let (cards, required) = enrich_committed(&s, &ids, lang(&q)).await?;
    // A read never drives the bot → no bot steps; the stored replay id (if any) rides along.
    Ok(Json(
        read_reply(id, proj, cards, replay_id, viewer)
            .with_revision(revision)
            .with_text_review_required(required),
    ))
}

/// One step's answer to the client: the new state, or an abandoned step's marker WITH the board
/// that step left behind.
///
/// Two shapes rather than one because the second is a failure and must read as one: it answers
/// 500 (the engine gave up mid-step — the same verdict the online transport reports), so no
/// client can mistake it for a resolved action. What it adds over the bare `{ "error": … }` every
/// other failure sends is `state`, in the exact shape a successful step returns.
pub(crate) enum StepReply {
    State(Box<MatchState>),
    /// The status is the one [`ApiError`] would have answered with, kept beside the body so both
    /// shapes of this failure cannot drift apart.
    Abandoned(StatusCode, Box<StepFailed>),
}

/// The body of an abandoned step: `{ "error": "engine step failed", "state": { … } }`. `error` is
/// byte-for-byte the marker the bare failure sends, so a client that only knows the old shape
/// still reads it and localizes it the same way.
#[derive(Debug, Serialize)]
pub(crate) struct StepFailed {
    error: String,
    state: MatchState,
}

impl StepReply {
    fn with_revision(mut self, revision: u64) -> Self {
        match &mut self {
            Self::State(state) => state.revision = Some(revision),
            Self::Abandoned(_, body) => body.state.revision = Some(revision),
        };
        self
    }

    fn with_text_review_required(mut self, required: bool) -> Self {
        match &mut self {
            Self::State(state) => state.text_review_required = required,
            Self::Abandoned(_, body) => body.state.text_review_required = required,
        }
        self
    }
}

impl axum::response::IntoResponse for StepReply {
    fn into_response(self) -> axum::response::Response {
        match self {
            StepReply::State(state) => Json(state).into_response(),
            StepReply::Abandoned(status, body) => (status, Json(body)).into_response(),
        }
    }
}

/// Assemble the abandoned-step body from the projection the recovery left behind. Pure (no store,
/// no database), so a test can drive a real fault through it.
fn abandoned_reply(
    id: String,
    proj: StepProjection,
    cards: HashMap<String, CardDisplay>,
    bot_steps: Vec<BotStep>,
    replay_id: Option<String>,
    viewer: Pid,
    fault: engine_core::EngineFault,
) -> StepReply {
    // Status and marker both come from the error this reply stands in for — one source, so the
    // two shapes of the same failure cannot say different things. Building it here is also what
    // logs the fault for the operator.
    let ApiError(status, error) = ApiError::from(live_match::StepError::Faulted(fault));
    StepReply::Abandoned(
        status,
        Box::new(StepFailed {
            error,
            state: assemble(id, proj, cards, bot_steps, replay_id, viewer, None),
        }),
    )
}

/// An abandoned engine step, told in the right order: STORE the recovery first, then report it.
///
/// [`advance_record`] hands back the board the action never touched, with the action and its
/// answers dropped. Storing that is what makes the match playable again — a store left at the
/// pre-step record still holds the in-flight action, so the player's next answer re-runs the same
/// chain into the same fault, forever. The error is only the notification.
///
/// The notification carries that board. An abandoned step is not always an empty one: a
/// turn-ending action can commit and only then fault inside the chained turn opening, so the
/// stored match has moved while the client still holds the pre-step board. Reporting the failure
/// alone left the table showing a board the server no longer has — playable only after a reload.
async fn abandoned_step(
    s: &AppState,
    id: &str,
    q: &LangQuery,
    a: Abandoned,
) -> Result<StepReply, ApiError> {
    let Abandoned {
        record,
        ver,
        proj,
        fault,
        bot_steps,
        extra_ids,
    } = a;
    let bot = record.origin.bot;
    // The finished-match watch link survives the failure: the record keeps it, so the reply must.
    let replay_id = record.replay_id.clone();
    let revision = s.match_store.store_match(id, record, ver).await?;
    let viewer = client_viewer(bot, proj.output.to_act);
    let mut ids = proj.views[viewer].card_ids.clone();
    ids.extend(extra_ids);
    // Enrichment is a database read, and its failure is no reason to withhold the report: answer
    // the bare marker, which a client recovers from by re-fetching.
    let Ok((cards, required)) = enrich_committed(s, &ids, lang(q)).await else {
        return Err(ApiError::from(live_match::StepError::Faulted(fault)));
    };
    Ok(abandoned_reply(
        id.to_string(),
        proj,
        cards,
        bot_steps,
        replay_id,
        viewer,
        fault,
    )
    .with_revision(revision)
    .with_text_review_required(required))
}

/// What an abandoned step hands [`abandoned_step`]: the recovery to store, the board to report,
/// and — when the BOT drive is the half that gave up — the steps it DID run first, which the
/// client still has to animate.
struct Abandoned {
    record: MatchRecord,
    ver: live_match::Version,
    proj: StepProjection,
    fault: engine_core::EngineFault,
    bot_steps: Vec<BotStep>,
    /// Card ids those bot steps reference, enriched alongside the board's own.
    extra_ids: HashSet<String>,
}

/// A step that resolved: the board to answer 200 with, plus the bot replies to animate on the
/// way there.
struct Resolved {
    record: MatchRecord,
    proj: StepProjection,
    bot_steps: Vec<BotStep>,
    bot_ids: HashSet<String>,
}

/// How a step ended. Boxed either way — both halves embed a full projection.
enum StepOutcome {
    Resolved(Box<Resolved>),
    Abandoned(Box<Abandoned>),
}

/// The engine half of one step: apply the player's input, then (on a bot match) drive the bot's
/// reply chain until it is the human's turn again. No store, no database, no HTTP — so the
/// branch below is testable, and `action` and `answer` cannot get it right on one path and wrong
/// on the other.
///
/// EITHER half can be abandoned: the input's own run, or any step of the bot's reply. To the
/// player they are one failure — the action they sent did not resolve — so both leave by the same
/// door. A bot-side fault answered as a success (200, no error) left the human looking at the
/// bot's seat to act with no decision to answer: a table that cannot be played and never says
/// why, which not even the `get_state` heal reaches (it looks for a pending decision, and a fault
/// leaves none).
fn step_and_drive(
    registry: &engine_core::Registry,
    metrics: &Metrics,
    record: MatchRecord,
    ver: live_match::Version,
    op: StepOp,
) -> Result<StepOutcome, live_match::StepError> {
    let bot = record.origin.bot;
    let step_start = std::time::Instant::now();
    let (record, proj) = advance_record(registry, record, op)?;
    if let Some(fault) = proj.fault {
        return Ok(StepOutcome::Abandoned(Box::new(Abandoned {
            record,
            ver,
            proj,
            fault,
            bot_steps: Vec::new(),
            extra_ids: HashSet::new(),
        })));
    }
    metrics.record_engine_step("hotseat", step_start.elapsed().as_secs_f64());
    // Drive the bot seat (if any) until it is the human's turn again; B2 collects each
    // bot step for the client to replay.
    let bot_start = std::time::Instant::now();
    let BotDriveOut {
        record,
        proj,
        steps: bot_steps,
        card_ids: bot_ids,
    } = auto_drive_bot(registry, record, proj)?;
    if bot.is_some() {
        metrics.record_engine_step("bot", bot_start.elapsed().as_secs_f64());
    }
    if let Some(fault) = proj.fault {
        // The bot steps that DID run travel with the failure, so the board the reply carries is
        // one the client can animate its way to.
        return Ok(StepOutcome::Abandoned(Box::new(Abandoned {
            record,
            ver,
            proj,
            fault,
            bot_steps,
            extra_ids: bot_ids,
        })));
    }
    Ok(StepOutcome::Resolved(Box::new(Resolved {
        record,
        proj,
        bot_steps,
        bot_ids,
    })))
}

/// POST `/v1/matches/{id}/action` — apply a top-level action.
///
/// 200 + [`MatchState`] when the step resolves. When the engine ABANDONS a step it answers
/// 500 + `{ "error": "engine step failed", "state": <MatchState> }` — a failure, but one that
/// hands back the board the recovery stored, because an abandoned step may have committed part
/// of itself first (see [`abandoned_step`]). That covers the player's own step AND any step of
/// the bot's reply chain. Same for `/answer`.
pub(crate) async fn action(
    State(s): State<AppState>,
    fence: Option<axum::Extension<live_match::WriteFence>>,
    user: Option<AuthUser>,
    Path(id): Path<String>,
    Query(q): Query<LangQuery>,
    Json(body): Json<ActionBody>,
) -> Result<StepReply, ApiError> {
    let s = crate::ai_work::guarded(s, fence);
    local_step(
        s,
        user,
        id,
        q,
        body.presentation_viewer,
        StepOp::Act(body.action),
    )
    .await
}

/// POST `/v1/matches/{id}/answer` — answer the pending decision.
pub(crate) async fn answer(
    State(s): State<AppState>,
    fence: Option<axum::Extension<live_match::WriteFence>>,
    user: Option<AuthUser>,
    Path(id): Path<String>,
    Query(q): Query<LangQuery>,
    Json(body): Json<AnswerBody>,
) -> Result<StepReply, ApiError> {
    let s = crate::ai_work::guarded(s, fence);
    local_step(
        s,
        user,
        id,
        q,
        body.presentation_viewer,
        StepOp::Resume(body.answer),
    )
    .await
}

async fn local_step(
    s: AppState,
    user: Option<AuthUser>,
    id: String,
    q: LangQuery,
    requested_viewer: Option<Pid>,
    op: StepOp,
) -> Result<StepReply, ApiError> {
    let (record, ver) = load_for(&s, &id, user.as_ref()).await?;
    let bot = record.origin.bot;
    let previous_viewer = presentation_viewer(requested_viewer, &record.origin)?;
    let had_result = record.cont.committed.result.is_some();
    // The debug span ties every per-step engine log line to this match.
    let span = tracing::debug_span!("match_step");
    let registry = s.registry.clone();
    let metrics = s.metrics.clone();
    let outcome = crate::ai_work::cpu(&s, move || {
        span.in_scope(|| step_and_drive(&registry, &metrics, record, ver, op))
    })
    .await??;
    let Resolved {
        record,
        proj,
        bot_steps,
        bot_ids,
    } = match outcome {
        // An abandoned step — the player's own or one of the bot's — leaves by the failure door.
        StepOutcome::Abandoned(a) => return abandoned_step(&s, &id, &q, *a).await,
        StepOutcome::Resolved(r) => *r,
    };
    // Capture the final record for replay materialization BEFORE the store moves it
    // (only on the step that first reaches a winner). The actual persist runs AFTER `store_match`
    // commits the winning state — so a failed enrich/store (→ 500 → client retry) can't
    // double-insert: the retry re-loads the still-winner-less record and would otherwise persist
    // again. Once the win IS committed, the `had_result` load guard makes any later retry a no-op.
    let finished_record =
        (!had_result && proj.output.result.is_some() && record.recording.is_none())
            .then(|| record.clone());
    let legacy_finished = finished_record.is_some();
    // Enrich (DB read) before persisting the advanced state: a failed enrich returns 500
    // without mutating the store, so a client retry re-applies the action exactly once.
    // a bot match always renders/enriches the HUMAN seat (never the bot's).
    let viewer = client_viewer(bot, proj.output.to_act);
    let mut ids = presentation_ids(&proj, viewer, previous_viewer);
    ids.extend(bot_ids);
    let cards = enrich(&s, &ids, lang(&q)).await?;
    let revision = s.match_store.store_match(&id, record, ver).await?;
    let mut replay_id = None;
    if let (Some(rec), Some(w)) = (finished_record, proj.output.result) {
        // A playground match has no deck codes / no `Begin` on its tape — replay
        // materialization is impossible, so skip it instead of attempting-and-failing.
        if !rec.origin.playground {
            replay_id = replays::persist_hotseat(&s, &rec, w)
                .await
                .map(|id| id.to_string());
        }
    }
    backfill_replay_id(&s, &id, replay_id.as_deref()).await;
    if legacy_finished
        && s.match_store
            .complete_legacy_finalization(&id, revision)
            .await
            .is_err()
    {
        tracing::warn!("legacy replay completion acknowledgement pending");
    }
    Ok(StepReply::State(Box::new(
        assemble(
            id,
            proj,
            cards,
            bot_steps,
            replay_id,
            viewer,
            previous_viewer,
        )
        .with_revision(revision),
    )))
}

// Use the fresh record/version; metadata failure must not discard the reply's watch link.
async fn backfill_replay_id(s: &AppState, id: &str, replay_id: Option<&str>) {
    if let Some(rid) = replay_id
        && let Ok(Some((mut record, version))) = s.match_store.load_match(id).await
        && record.recording.is_none()
    {
        record.replay_id = Some(rid.to_owned());
        let _ = s.match_store.store_match(id, record, version).await;
    }
}

/// POST `/v1/matches/{id}/concede` — the named `seat` forfeits; the opponent wins.
/// Hotseat/bot only (online has its own WS concede). Records the verdict on the committed game
/// so every later read shows "game over" (the same stored shape a natural finish produces;
/// hotseat has no room to mark Finished), then persists the replay via the finish hook
/// (winner passed explicitly — the engine never set it). Idempotent: conceding an already-decided
/// match is a no-op (no second replay row).
pub(crate) async fn concede(
    State(s): State<AppState>,
    fence: Option<axum::Extension<live_match::WriteFence>>,
    user: Option<AuthUser>,
    Path(id): Path<String>,
    Query(q): Query<LangQuery>,
    Json(body): Json<ConcedeBody>,
) -> Result<Json<MatchState>, ApiError> {
    let s = crate::ai_work::guarded(s, fence);
    if body.seat >= 2 {
        return Err(bad_request("seat must be 0 or 1"));
    }
    let (mut record, ver) = load_for(&s, &id, user.as_ref()).await?;
    // Before the §5-2 opening commits there is no game to lose — `committed` is still
    // the empty placeholder the pregame holds the real deal for, so stamping a winner here left a
    // permanent "bot won" record over a board with no cards (plus a frameless replay). A match
    // that hasn't started is LEFT for the client to walk away from; the record expires on its own.
    require_started(&record.cont)?;
    let bot = record.origin.bot;
    let mut replay_id = record.replay_id.clone();
    let changed = record.cont.committed.result.is_none();
    if changed {
        record.cont.in_flight = None;
        record.cont.answers.clear();
        record.cont.pregame = None;
        record.cont.committed.result = Some(engine_core::GameResult::Win {
            player: 1 - body.seat,
        });
    }
    // Complete necessary CPU work before committing a concession.
    let board_seq = record.board_seq;
    let registry = s.registry.clone();
    let cont = record.cont.clone();
    let (_c, mut proj) = crate::ai_work::cpu(&s, move || {
        run_step(&registry, EngineInput::step(cont, StepOp::Read))
    })
    .await??;
    let mut revision = ver;
    if changed {
        let finished_record = record.clone();
        revision = s.match_store.store_match(&id, record, ver).await?;
        if !finished_record.origin.playground {
            replay_id = replays::persist_hotseat(
                &s,
                &finished_record,
                engine_core::GameResult::Win {
                    player: 1 - body.seat,
                },
            )
            .await
            .map(|id| id.to_string());
        }
        backfill_replay_id(&s, &id, replay_id.as_deref()).await;
        if finished_record.recording.is_none()
            && s.match_store
                .complete_legacy_finalization(&id, revision)
                .await
                .is_err()
        {
            tracing::warn!("legacy replay completion acknowledgement pending");
        }
    }
    proj.output.decision = None;
    proj.output.legal_actions = Vec::new();
    proj.output.action_costs = Vec::new();
    proj.as_snapshot(board_seq);
    // Render/enrich the human seat (a bot match must not show the bot's view).
    let viewer = client_viewer(bot, proj.output.to_act);
    let (cards, required) = enrich_committed(&s, &proj.views[viewer].card_ids, lang(&q)).await?;
    Ok(Json(
        assemble(id, proj, cards, Vec::new(), replay_id, viewer, None)
            .with_revision(revision)
            .with_text_review_required(required),
    ))
}

/// Query for the game-log endpoint: optional language + an exclusive `since` cursor.
#[derive(Debug, Default, Deserialize)]
pub(crate) struct LogQuery {
    lang: Option<String>,
    /// Return only entries with `seq > since` (the highest `seq` the client already holds).
    /// Absent → the whole log. A client holding NO entries must OMIT this (not pass `0`),
    /// else it would miss the opening entry at `seq == 0`.
    since: Option<u32>,
}

/// The game-log response: the requested entries plus display data for every card they name.
#[derive(Debug, Serialize)]
pub(crate) struct MatchLog {
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    text_review_required: bool,
    viewer: Pid,
    entries: Vec<live_match::VisibleLogEntry>,
    cards: HashMap<String, CardDisplay>,
}

/// GET `/v1/matches/{id}/log` — the accumulated running history (the whole battle so far),
/// or just the entries newer than `?since=`. Read-only: it never drives the engine, it just
/// serves what the action/answer steps accumulated. Card display data covers only the public
/// ids the entries' events name (same enrichment as the board view).
pub(crate) async fn log(
    State(s): State<AppState>,
    user: Option<AuthUser>,
    Path(id): Path<String>,
    Query(q): Query<LogQuery>,
) -> Result<Json<MatchLog>, ApiError> {
    let (record, _ver) = load_for(&s, &id, user.as_ref()).await?;
    let viewer = client_viewer(
        record.origin.bot,
        run_step(
            &s.registry,
            EngineInput::step(record.cont.clone(), StepOp::Read),
        )?
        .1
        .output
        .to_act,
    );
    let entries: Vec<_> = entries_since(&record.log, q.since)
        .iter()
        .map(|entry| entry.project(engine_core::EventViewer::Seat(viewer)))
        .collect();
    let mut ids = HashSet::new();
    for e in &entries {
        collect_event_ids(&e.events, &mut ids);
    }
    let (cards, text_review_required) =
        enrich_committed(&s, &ids, q.lang.as_deref().unwrap_or("en")).await?;
    Ok(Json(MatchLog {
        text_review_required,
        viewer,
        entries,
        cards,
    }))
}

/// Internal acceptance tool: separate seat payloads for a hand-authored playground only.
#[derive(Deserialize)]
pub(crate) struct PlaygroundReviewQuery {
    seat: Pid,
    lang: Option<String>,
}
#[derive(Serialize)]
pub(crate) struct PlaygroundReview {
    state: MatchState,
    log: MatchLog,
}

pub(crate) async fn playground_review(
    State(s): State<AppState>,
    Path(id): Path<String>,
    Query(q): Query<PlaygroundReviewQuery>,
) -> Result<Json<PlaygroundReview>, ApiError> {
    if q.seat > 1 {
        return Err(bad_request("seat must be 0 or 1"));
    }
    let (record, _) = load_or_404(&s, &id).await?;
    if !record.origin.playground {
        return Err(ApiError(StatusCode::NOT_FOUND, "match not found".into()));
    }
    let (_, proj) = run_step(
        &s.registry,
        EngineInput::step(record.cont.clone(), StepOp::Read),
    )?;
    let entries: Vec<_> = record
        .log
        .iter()
        .map(|entry| entry.project(engine_core::EventViewer::Seat(q.seat)))
        .collect();
    let mut ids = proj.views[q.seat].card_ids.clone();
    for entry in &entries {
        collect_event_ids(&entry.events, &mut ids);
    }
    let (cards, required) = enrich_committed(&s, &ids, q.lang.as_deref().unwrap_or("en")).await?;
    let state = assemble(id, proj, cards.clone(), Vec::new(), None, q.seat, None)
        .with_text_review_required(required);
    Ok(Json(PlaygroundReview {
        state,
        log: MatchLog {
            text_review_required: required,
            viewer: q.seat,
            entries,
            cards,
        },
    }))
}

/// Construction legality (50-card main / 0-5 eggs / max 4 copies per card number,
/// Unless the card prints its own higher cap — hence the `registry`) is a hard gate in
/// EVERY mode — unlike the restriction list, which hot-seat only warns about.
/// The rule itself is live-match's `construction_violation`; this maps it onto a 400.
fn check_deck_construction(
    registry: &engine_core::Registry,
    d0: &engine_core::Deck,
    d1: &engine_core::Deck,
) -> Result<(), ApiError> {
    for (label, deck) in [("deck_a", d0), ("deck_b", d1)] {
        if let Some(violation) = construction_violation(registry, deck) {
            tracing::warn!("create rejected: {label} illegal — {violation}");
            return Err(bad_request(format!("{label}: {violation}")));
        }
    }
    Ok(())
}

#[cfg(test)]
mod construction_gate_tests {
    use super::*;

    fn deck(main: usize, eggs: usize) -> engine_core::Deck {
        engine_core::Deck {
            main: (0..main).map(|i| format!("X-{i:03}")).collect(),
            eggs: (0..eggs).map(|i| format!("E-{i:03}")).collect(),
        }
    }

    fn reg() -> engine_core::Registry {
        engine_core::card_registry()
    }

    // The hot-seat create gate (user repro: a 0-card deck started a match). Revert the
    // `check_deck_construction` call in `create` / this helper → these fail.
    #[test]
    fn empty_deck_rejected_with_seat_label() {
        let err = check_deck_construction(&reg(), &deck(0, 0), &deck(50, 4)).unwrap_err();
        assert_eq!(err.0, StatusCode::BAD_REQUEST);
        assert!(
            err.1.contains("deck_a"),
            "labels the offending seat: {}",
            err.1
        );
        let err = check_deck_construction(&reg(), &deck(50, 4), &deck(0, 0)).unwrap_err();
        assert!(
            err.1.contains("deck_b"),
            "labels the offending seat: {}",
            err.1
        );
    }

    #[test]
    fn legal_decks_pass() {
        assert!(check_deck_construction(&reg(), &deck(50, 5), &deck(50, 0)).is_ok());
    }

    /// The HOT-SEAT gate honours the Deck-copy Rule too — before the fix this path
    /// (like the online one) refused a legal deck holding 5+ BT6-085 Eosmon, whose `(Rule)` line
    /// raises its own card number's cap to 50. An ordinary card is still capped at 4 here.
    #[test]
    fn deck_copy_rule_passes_the_hotseat_gate() {
        let of = |number: &str, copies: usize| engine_core::Deck {
            main: std::iter::repeat_n(number.to_string(), copies)
                .chain((copies..50).map(|i| format!("X-{i:03}")))
                .collect(),
            eggs: Vec::new(),
        };
        assert!(check_deck_construction(&reg(), &of("BT6-085", 5), &deck(50, 0)).is_ok());
        let err = check_deck_construction(&reg(), &of("ST1-03", 5), &deck(50, 0)).unwrap_err();
        assert!(
            err.1.contains("deck_a") && err.1.contains("ST1-03"),
            "{}",
            err.1
        );
    }
}

#[cfg(test)]
mod ownership_tests {
    use super::*;
    use uuid::Uuid;

    fn origin(owner: Option<String>) -> MatchOrigin {
        MatchOrigin {
            deck_a: "a".into(),
            deck_b: "b".into(),
            first: 0,
            seed: 1,
            bot: None,
            manual_breeding_skip: true,
            playground: false,
            owner,
        }
    }

    fn user(id: Uuid) -> AuthUser {
        AuthUser {
            id,
            display_name: "n".into(),
        }
    }

    #[test]
    fn http_access_requires_an_owner_or_an_explicit_playground() {
        let owner = user(Uuid::new_v4());
        let stranger = user(Uuid::new_v4());
        for playground in [false, true] {
            for bot in [
                None,
                Some(BotSeat {
                    seat: 1,
                    difficulty: 0,
                }),
            ] {
                for owned in [false, true] {
                    let mut o = origin(owned.then(|| owner.id.to_string()));
                    o.playground = playground;
                    o.bot = bot;
                    for (who, is_owner) in [
                        (None, false),
                        (Some(&owner), true),
                        (Some(&stranger), false),
                    ] {
                        let allowed = if owned { is_owner } else { playground };
                        let result = require_owner(&o, who);
                        if allowed {
                            result.expect("authorized local access");
                        } else {
                            let error = result
                                .expect_err("unknown and online origins are not HTTP-accessible");
                            assert_eq!(error.0, StatusCode::NOT_FOUND);
                            assert_eq!(error.1, "match not found");
                        }
                    }
                }
            }
        }
    }

    // The two gates that keep a not-yet-started match out of the terminal paths.
    #[test]
    fn concede_is_refused_while_the_opening_is_in_flight() {
        let reg = engine_core::card_registry();
        let deck = engine_core::Deck {
            main: vec!["ST1-03".to_string(); 50],
            eggs: vec!["ST1-01".to_string(); 5],
        };
        let (engine, _) = engine_core::Engine::begin(deck.clone(), deck, 0, 3, &reg);
        let pending = engine.snapshot();
        assert!(
            pending.pregame.is_some(),
            "precondition: begin pauses on the mulligan"
        );
        let e = require_started(&pending).expect_err("a match that hasn't dealt cannot be lost");
        assert_eq!(e.0, StatusCode::CONFLICT);

        let mut opened = pending;
        opened.pregame = None;
        assert!(
            require_started(&opened).is_ok(),
            "once the opening committed, conceding is a normal loss"
        );
    }

    #[test]
    fn a_defective_record_is_a_500_not_a_404() {
        let reg = engine_core::card_registry();
        let deck = engine_core::Deck {
            main: vec!["ST1-03".to_string(); 50],
            eggs: vec!["ST1-01".to_string(); 5],
        };
        let (engine, _) = engine_core::Engine::begin(deck.clone(), deck, 0, 3, &reg);
        let mut cont = engine.snapshot();
        let healthy = MatchRecord {
            cont: cont.clone(),
            log: Vec::new(),
            next_seq: 0,
            inputs: Vec::new(),
            origin: origin(None),
            replay_id: None,
            recording: None,
            events_delivered: 0,
            board_seq: 0,
        };
        assert!(reject_defective("m1", &healthy).is_ok());

        // The real-world shape this fixes: the old pre-start concede cleared the pregame and
        // stamped a winner onto the never-dealt placeholder board.
        cont.pregame = None;
        cont.committed.result = Some(engine_core::GameResult::Win { player: 1 });
        let zombie = MatchRecord { cont, ..healthy };
        let e = reject_defective("m1", &zombie).expect_err("a zombie must not be served");
        assert_eq!(e.0, StatusCode::INTERNAL_SERVER_ERROR);
    }

    /// The wire contract the client reads by NAME (`state.opening_committed` in `PlayTable`): a
    /// Rust-side rename would compile and silently re-enable the pre-start concede button, so pin
    /// the serialized key AND that it flips once the opening commits.
    /// Review finding: the defect check must run AFTER the ownership gate. `require_owner`
    /// answers 404 for someone else's match precisely so an id never leaks its existence — a
    /// defect check running first hands a stranger a 500 for a broken id while every other id
    /// gives 404, which is exactly the leak the 404 was chosen to avoid. Swap the two lines in
    /// `load_for` → this fails.
    #[test]
    fn a_strangers_probe_of_a_damaged_match_still_reads_as_not_found() {
        let owner = Uuid::new_v4();
        let reg = engine_core::card_registry();
        let deck = engine_core::Deck {
            main: vec!["ST1-03".to_string(); 50],
            eggs: vec!["ST1-01".to_string(); 5],
        };
        let (engine, _) = engine_core::Engine::begin(deck.clone(), deck, 0, 3, &reg);
        let mut cont = engine.snapshot();
        cont.pregame = None;
        cont.committed.result = Some(engine_core::GameResult::Win { player: 1 });
        let zombie = MatchRecord {
            cont,
            log: Vec::new(),
            next_seq: 0,
            inputs: Vec::new(),
            origin: origin(Some(owner.to_string())),
            replay_id: None,
            recording: None,
            events_delivered: 0,
            board_seq: 0,
        };
        assert!(
            zombie.validate().is_err(),
            "precondition: the record IS defective"
        );
        // A stranger: the ownership gate speaks first, so the answer is indistinguishable from
        // "no such match" — the defect stays invisible to them.
        let stranger = user(Uuid::new_v4());
        let e = gate_record("m1", &zombie, Some(&stranger)).expect_err("stranger rejected");
        assert_eq!(
            e.0,
            StatusCode::NOT_FOUND,
            "a stranger must not be able to tell a damaged match from a missing one"
        );
        // The OWNER gets the truthful 500.
        let e = gate_record("m1", &zombie, Some(&user(owner))).expect_err("owner sees the defect");
        assert_eq!(e.0, StatusCode::INTERNAL_SERVER_ERROR);
    }

    #[test]
    fn the_wire_state_carries_the_opening_flag() {
        let reg = engine_core::card_registry();
        let code = {
            let main = vec![deck_codec::Card {
                number: "ST1-03".into(),
                count: 50,
                parallel_id: 0,
            }];
            deck_codec::encode(&deck_codec::Deck {
                name: "t".into(),
                language: "en".into(),
                icon: None,
                digi_eggs: vec![deck_codec::Card {
                    number: "ST1-01".into(),
                    count: 5,
                    parallel_id: 0,
                }],
                deck: main,
                sideboard: Vec::new(),
            })
            .expect("encode")
        };
        let decoded = deck_codec::decode(&code).expect("decode");
        let d = to_engine_deck(&decoded);
        let (cont, proj) = run_step(
            &reg,
            EngineInput::Begin {
                d0: d.clone(),
                d1: d,
                first: 0,
                seed: 5,
            },
        )
        .expect("begin");
        let flag = |proj: StepProjection| {
            let st = assemble("m".into(), proj, HashMap::new(), Vec::new(), None, 0, None);
            serde_json::to_value(&st).expect("serialize")["opening_committed"].clone()
        };
        assert_eq!(
            flag(proj),
            serde_json::json!(false),
            "the mulligan pause must report an uncommitted opening"
        );

        let mut rec = MatchRecord {
            cont,
            log: Vec::new(),
            next_seq: 0,
            inputs: Vec::new(),
            origin: MatchOrigin {
                deck_a: code.clone(),
                deck_b: code,
                first: 0,
                seed: 5,
                bot: None,
                manual_breeding_skip: true,
                playground: false,
                owner: None,
            },
            replay_id: None,
            recording: None,
            events_delivered: 0,
            board_seq: 0,
        };
        // Both seats decline their mulligan; the second answer commits the opening.
        let mut last = None;
        for _ in 0..2 {
            let (next, proj) = advance_record(&reg, rec, StepOp::Resume(Answer::Bool(false)))
                .expect("answer the mulligan");
            rec = next;
            last = Some(proj);
        }
        assert!(
            rec.cont.pregame.is_none(),
            "precondition: the opening committed"
        );
        assert_eq!(
            flag(last.expect("a projection")),
            serde_json::json!(true),
            "once dealt, the flag must report a committed opening"
        );
    }

    #[test]
    fn owned_record_admits_only_its_creator() {
        let uid = Uuid::new_v4();
        let o = origin(Some(uid.to_string()));
        assert!(require_owner(&o, Some(&user(uid))).is_ok());
        let e = require_owner(&o, None).expect_err("anonymous must be rejected");
        assert_eq!(e.0, StatusCode::NOT_FOUND);
        let e =
            require_owner(&o, Some(&user(Uuid::new_v4()))).expect_err("stranger must be rejected");
        assert_eq!(e.0, StatusCode::NOT_FOUND);
    }
}

#[cfg(test)]
mod abandoned_step_tests {
    use super::*;
    use engine_core::{
        CardDef, CardIdentities, CardOutcome as Outcome, CardType, Color, Effect, EffectBox,
        EffectLocation, OpData, When,
    };
    use live_match::test_cards::{
        CHAIN_FAULT_ON_END, CHAIN_FAULT_ON_TURN, CHAIN_PLAIN, registry_with_fault_cards,
    };
    use live_match::{ScenarioInstance, ScenarioSide, scenario_record};

    /// A side whose deck is deep enough for a faulting chain to keep drawing until it hits the
    /// engine's bound, with security to survive whatever the bot does on its turn.
    pub(super) fn deep_side() -> ScenarioSide {
        ScenarioSide {
            deck: vec![CHAIN_PLAIN.number.to_string(); 200],
            security: vec![CHAIN_PLAIN.number.to_string(); 5],
            ..ScenarioSide::default()
        }
    }

    /// A board where the turn-ending action COMMITS and only then faults: the seat about to
    /// receive the turn holds a `[Start of Your Turn]` box that runs past the engine's chain
    /// bound, so the pass is on the board while the chained opening is abandoned.
    pub(super) fn board_that_faults_after_committing() -> Scenario {
        let receiving = ScenarioSide {
            // Deck enough for the chain to keep drawing until it reaches the bound.
            deck: vec![CHAIN_PLAIN.number.to_string(); 200],
            battle: vec![ScenarioInstance {
                stack: vec![CHAIN_FAULT_ON_TURN.number.to_string()],
                ..ScenarioInstance::default()
            }],
            ..ScenarioSide::default()
        };
        Scenario {
            turn: 0,
            phase: engine_core::Phase::Main,
            memory: 3,
            turn_count: 5,
            bot: None,
            seed: 0,
            players: [ScenarioSide::default(), receiving],
        }
    }

    /// The hot-seat answer to an abandoned step carries the board that step left behind. Without
    /// it the client held the PRE-step board — one the server no longer has, since the pass had
    /// already committed — and only a page reload put the table back in sync.
    ///
    /// REVERT-PROOF: mark `StepFailed::state` `#[serde(skip)]` (the old marker-only body) and the
    /// two `state` assertions fail.
    #[test]
    fn an_abandoned_step_answers_with_the_half_it_committed() {
        let reg = registry_with_fault_cards();
        let record = scenario_record(&reg, &board_that_faults_after_committing())
            .expect("the scenario is legal");
        assert_eq!(
            record.cont.committed.turn, 0,
            "precondition: player 0's turn"
        );
        let (record, proj) = advance_record(&reg, record, StepOp::Act(Action::Pass))
            .expect("an abandoned step is projected, not raised");
        let fault = proj.fault.expect("the chained turn opening faulted");
        assert_eq!(
            proj.output.steps_committed, 1,
            "precondition: the pass committed before the fault"
        );
        assert_eq!(
            record.cont.committed.turn, 1,
            "precondition: the stored match has moved on"
        );

        let viewer = client_viewer(None, proj.output.to_act);
        let (cards, required) =
            super::super::display::recover_card_delivery(Err(crate::error::unreviewed_card_text()))
                .unwrap();
        let reply = abandoned_reply(
            "m1".to_string(),
            proj,
            cards,
            Vec::new(),
            record.replay_id.clone(),
            viewer,
            fault,
        )
        .with_text_review_required(required);
        let StepReply::Abandoned(status, body) = reply else {
            panic!("a fault answers with the abandoned shape");
        };
        // A failure, and it says so — no client may read this as a resolved action.
        assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR);
        let wire = serde_json::to_value(&*body).expect("the body serializes");
        assert_eq!(wire["state"]["text_review_required"], true);
        assert!(wire["state"]["cards"].as_object().unwrap().is_empty());
        assert_eq!(
            wire["error"],
            serde_json::json!(crate::error::ENGINE_STEP_FAILED),
            "the marker every client already localizes: {wire}"
        );
        assert_eq!(
            wire["state"]["match_id"],
            serde_json::json!("m1"),
            "the state is the ordinary MatchState shape: {wire}"
        );
        assert_eq!(
            wire["state"]["view"]["turn"],
            serde_json::json!(1),
            "and it shows the turn the pass committed, not the pre-step board: {wire}"
        );
    }

    /// A `Then` chain deep enough to run past the engine's bound, so the step is abandoned.
    type Op = OpData<CardIdentities>;

    fn deep_chain(player: Pid, depth: usize) -> Outcome {
        let ops = vec![Op::Draw { player, n: 1 }];
        if depth == 0 {
            return Outcome::Sequence(ops);
        }
        Outcome::then_sequence(ops, move |_ctx, _applied| Ok(deep_chain(player, depth - 1)))
    }

    /// A `[Main]` that asks the OPPONENT a yes/no and then overflows — so the step the engine
    /// abandons is the answer the OTHER seat sent, on a turn that is not theirs.
    static ASK_OPPONENT_THEN_FAULT: CardDef = CardDef {
        number: "T-ASKOPP",
        name: "Askoppmon",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: engine_core::TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    let opp = if ctx.controller == 0 { 1 } else { 0 };
                    ctx.pick_yesno_for_prompt(opp, &engine_core::PromptRef::position(1))?;
                    Ok(deep_chain(ctx.controller, 500))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    pub(super) fn registry_with_cross_seat_fault() -> engine_core::Registry {
        let base = registry_with_fault_cards();
        let mut cards = base.all().to_vec();
        cards.push(&ASK_OPPONENT_THEN_FAULT);
        engine_core::Registry::new(cards)
    }

    /// The bot's turn, with a `[Main]` on its field that hands the human a yes/no and then
    /// overflows on the way back.
    pub(super) fn cross_seat_ask_board() -> Scenario {
        let bot = ScenarioSide {
            battle: vec![ScenarioInstance {
                stack: vec![ASK_OPPONENT_THEN_FAULT.number.to_string()],
                ..ScenarioInstance::default()
            }],
            ..deep_side()
        };
        Scenario {
            turn: 1,
            phase: engine_core::Phase::Main,
            memory: -10, // on the bot's (seat 1) side, so its turn doesn't end at once
            turn_count: 5,
            bot: Some(BotSeat {
                seat: 1,
                difficulty: 0,
            }),
            seed: 5,
            players: [deep_side(), bot],
        }
    }

    /// The player's OWN step is the abandoned one here — an answer they were asked on the BOT's
    /// turn — and it leaves by the door BEFORE the drive. Handing that projection on would drive
    /// the bot from a board the engine has just given up on: the reply then carries invented bot
    /// steps, and a drive that hands the turn back reports no failure at all.
    ///
    /// REVERT-PROOF: make the pre-drive branch unreachable (`proj.fault.filter(|_| false)`) and
    /// the bot plays on from the abandoned board — the outcome is `Resolved`, a plain 200.
    #[test]
    fn a_human_answer_that_faults_never_drives_the_bot_on() {
        let reg = registry_with_cross_seat_fault();
        let rec = scenario_record(&reg, &cross_seat_ask_board()).expect("the scenario is legal");
        let (_c, proj) =
            run_step(&reg, EngineInput::step(rec.cont.clone(), StepOp::Read)).expect("read");
        let main = proj
            .output
            .legal_actions
            .iter()
            .find(|a| matches!(a, Action::ActivateMain { .. }))
            .cloned()
            .expect("precondition: the [Main] is offered to the bot");
        let (rec, proj) = advance_record(&reg, rec, StepOp::Act(main)).expect("activate");
        assert_eq!(
            proj.output.decision.as_ref().map(|d| d.chooser),
            Some(0),
            "precondition: the human is the chooser, on the bot's turn"
        );
        let outcome = step_and_drive(
            &reg,
            &Metrics::new(),
            rec,
            3,
            StepOp::Resume(Answer::Bool(true)),
        )
        .expect("an abandoned step is projected, not raised");
        let StepOutcome::Abandoned(a) = outcome else {
            panic!("the human's answer ran into the overflow, so the step was abandoned");
        };
        assert_eq!(a.ver, 3, "the store version to write the recovery back at");
        assert!(
            a.bot_steps.is_empty() && a.extra_ids.is_empty(),
            "the drive never ran, so the reply has nothing of the bot's to animate"
        );
    }

    /// The same failure reached through the BOT: the human's action resolves, the bot's reply
    /// chain ends its turn, and the chained opening of the human's next turn is abandoned. The
    /// drive adopts the recovery and stops (guard ②), so the projection the handler is holding
    /// carries a fault — and answering it as a success left the human with a board they could not
    /// play and no word of why.
    ///
    /// REVERT-PROOF: drop the post-drive fault branch from [`step_and_drive`] and the outcome is
    /// `Resolved` — the reply the handler then sends is a plain 200 with no error at all.
    #[test]
    fn an_abandoned_bot_step_answers_the_human_the_same_failure() {
        let reg = registry_with_fault_cards();
        // Seat 0 is the human and holds the box that overflows when its turn opens; seat 1 is
        // the bot, which reaches that opening by ending its own turn.
        let human = ScenarioSide {
            battle: vec![ScenarioInstance {
                stack: vec![CHAIN_FAULT_ON_TURN.number.to_string()],
                ..ScenarioInstance::default()
            }],
            ..deep_side()
        };
        let sc = Scenario {
            turn: 0,
            phase: engine_core::Phase::Main,
            memory: 3,
            turn_count: 5,
            bot: Some(BotSeat {
                seat: 1,
                difficulty: 0,
            }),
            seed: 7,
            players: [human, deep_side()],
        };
        let record = scenario_record(&reg, &sc).expect("the scenario is legal");
        let outcome = step_and_drive(&reg, &Metrics::new(), record, 7, StepOp::Act(Action::Pass))
            .expect("an abandoned step is projected, not raised");
        let StepOutcome::Abandoned(a) = outcome else {
            panic!("the bot's turn-ending step chained into the faulting opening");
        };
        assert_eq!(a.ver, 7, "the store version to write the recovery back at");
        // The recovery is what the human plays on next, and it is THEIR seat's turn with moves
        // offered — the reply hands back a table that can be played, not one waiting on the bot.
        assert_eq!(a.proj.output.to_act, 0, "the human is to act");
        assert!(
            a.proj.output.decision.is_none(),
            "and nothing is pending on the bot's seat"
        );
        assert!(
            !a.proj.output.legal_actions.is_empty(),
            "with at least one move offered"
        );

        let viewer = client_viewer(sc.bot, a.proj.output.to_act);
        assert_eq!(viewer, 0, "a bot match always renders the human seat");
        let reply = abandoned_reply(
            "m1".to_string(),
            a.proj,
            HashMap::new(),
            a.bot_steps,
            a.record.replay_id.clone(),
            viewer,
            a.fault,
        );
        let StepReply::Abandoned(status, body) = reply else {
            panic!("a bot-step fault answers with the abandoned shape");
        };
        assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR);
        let wire = serde_json::to_value(&*body).expect("the body serializes");
        assert_eq!(
            wire["error"],
            serde_json::json!(crate::error::ENGINE_STEP_FAILED),
            "the same marker the hot-seat and online paths send: {wire}"
        );
        assert_eq!(
            wire["state"]["to_act"],
            serde_json::json!(0),
            "and the board it carries is the human's own to act on: {wire}"
        );
    }

    /// A board whose bot seat has exactly ONE move — ending its turn — and that move is
    /// abandoned (`CHAIN_FAULT_ON_END` overflows inside the turn-end processing a pass runs
    /// through), so the opening drive at creation gives up having committed nothing.
    fn opening_drive_that_faults() -> Scenario {
        let bot = ScenarioSide {
            battle: vec![ScenarioInstance {
                stack: vec![CHAIN_FAULT_ON_END.number.to_string()],
                suspended: true, // a rested Digimon cannot attack, so Pass is all that is left
                ..ScenarioInstance::default()
            }],
            ..deep_side()
        };
        Scenario {
            turn: 1,
            phase: engine_core::Phase::Main,
            memory: -10, // on the bot's (seat 1) side, so its turn doesn't end at once
            turn_count: 5,
            bot: Some(BotSeat {
                seat: 1,
                difficulty: 0,
            }),
            seed: 3,
            players: [deep_side(), bot],
        }
    }

    /// Creating a match drives the bot's opening, and that drive can be abandoned. The answer
    /// stays 201 — the match really was created and its record holds the recovery — so the
    /// failure has to travel INSIDE the body, or the player opens a table that cannot be played
    /// and is told nothing. Covers both creation paths: they share this assembly.
    ///
    /// REVERT-PROOF: drop `.with_fault(fault)` from [`created_reply`] — the one assembly both
    /// creation paths answer through — and the body has no `fault` key at all.
    #[test]
    fn a_create_time_bot_fault_is_reported_inside_the_created_state() {
        let reg = registry_with_fault_cards();
        let rec =
            scenario_record(&reg, &opening_drive_that_faults()).expect("the scenario is legal");
        let bot = rec.origin.bot;
        let board_seq = rec.board_seq;
        let (_c, mut proj) =
            run_step(&reg, EngineInput::step(rec.cont.clone(), StepOp::Read)).expect("read");
        proj.as_snapshot(board_seq);
        let BotDriveOut {
            proj,
            steps: bot_steps,
            ..
        } = auto_drive_bot(&reg, rec, proj).unwrap();
        let fault = proj.fault;
        assert!(
            fault.is_some(),
            "precondition: the opening drive was abandoned"
        );

        let viewer = client_viewer(bot, proj.output.to_act);
        assert_eq!(viewer, 0, "a bot match always renders the human seat");
        let state = created_reply("m1".to_string(), proj, HashMap::new(), bot_steps, viewer);
        let wire = serde_json::to_value(&state).expect("the body serializes");
        assert_eq!(
            wire["fault"]["error"],
            serde_json::json!(crate::error::ENGINE_STEP_FAILED),
            "the same marker the action/answer and online paths send: {wire}"
        );
        assert_eq!(
            wire["view"]["viewer"],
            serde_json::json!(0),
            "and the board beside it is the human's own: {wire}"
        );
    }

    /// A `[Main]` that asks the OPPONENT a yes/no and then stops — the clean twin of
    /// [`ASK_OPPONENT_THEN_FAULT`], so a heal that goes fine can be told apart from one that does
    /// not by the marker alone.
    pub(super) static ASK_OPPONENT_THEN_STOP: CardDef = CardDef {
        number: "T-ASKOK",
        name: "Askokmon",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: engine_core::TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    let opp = if ctx.controller == 0 { 1 } else { 0 };
                    ctx.pick_yesno_for_prompt(opp, &engine_core::PromptRef::position(1))?;
                    Ok(Outcome::Nothing)
                },
            },
        )],
        ..CardDef::EMPTY
    };

    pub(super) fn registry_with_both_ask_cards() -> engine_core::Registry {
        let base = registry_with_fault_cards();
        let mut cards = base.all().to_vec();
        cards.push(&ASK_OPPONENT_THEN_FAULT);
        cards.push(&ASK_OPPONENT_THEN_STOP);
        engine_core::Registry::new(cards)
    }

    /// The HUMAN's turn (seat 0), with a `[Main]` on their field that hands the yes/no to the BOT
    /// — the shape that strands a record on the bot's own decision once it is stored.
    fn human_asks_the_bot_board(card: &str) -> Scenario {
        let human = ScenarioSide {
            battle: vec![ScenarioInstance {
                stack: vec![card.to_string()],
                ..ScenarioInstance::default()
            }],
            ..deep_side()
        };
        Scenario {
            turn: 0,
            phase: engine_core::Phase::Main,
            memory: 3,
            turn_count: 5,
            bot: Some(BotSeat {
                seat: 1,
                difficulty: 0,
            }),
            seed: 11,
            players: [human, deep_side()],
        }
    }

    /// Strand a record on the bot's own pending decision, then heal it the way `get_state` does.
    /// Returns what the handler would render from.
    fn heal_like_get_state(
        reg: &engine_core::Registry,
        sc: &Scenario,
    ) -> (Option<BotSeat>, StepProjection) {
        let rec = scenario_record(reg, sc).expect("the scenario is legal");
        let (_c, proj) =
            run_step(reg, EngineInput::step(rec.cont.clone(), StepOp::Read)).expect("read");
        let main = proj
            .output
            .legal_actions
            .iter()
            .find(|a| matches!(a, Action::ActivateMain { .. }))
            .cloned()
            .expect("precondition: the [Main] is offered to the human");
        let (rec, mut proj) = advance_record(reg, rec, StepOp::Act(main)).expect("activate");
        let bot = rec.origin.bot;
        assert!(
            crate::handlers::bot_drive::stranded_on_bot(bot, &proj.output),
            "precondition: the record is stranded on the BOT's own decision"
        );
        proj.as_snapshot(rec.board_seq);
        let out = auto_drive_bot(reg, rec, proj).unwrap();
        let healed_board_seq = out.record.board_seq;
        let mut proj = out.proj;
        proj.as_snapshot(healed_board_seq);
        (bot, proj)
    }

    /// A GET is a READ, and the heal it runs is a bot drive like any other — so it can end on an
    /// abandoned step. Failing the read would deny the player the board the heal just recovered,
    /// and every later reload would fail the same way; answering a silent 200 opens the table on
    /// a step nobody was told was dropped. So the read answers 200 with the marker in the body.
    ///
    /// REVERT-PROOF: drop `.with_fault(fault)` from [`read_reply`] and the body has no `fault`
    /// key at all.
    #[test]
    fn a_heal_that_ends_on_an_abandoned_step_reports_it_inside_the_read_state() {
        let reg = registry_with_both_ask_cards();
        let (bot, proj) = heal_like_get_state(
            &reg,
            &human_asks_the_bot_board(ASK_OPPONENT_THEN_FAULT.number),
        );
        assert!(
            proj.fault.is_some(),
            "precondition: the bot's answer ran into the overflow"
        );
        let viewer = client_viewer(bot, proj.output.to_act);
        assert_eq!(viewer, 0, "a bot match always renders the human seat");
        let state = read_reply("m1".to_string(), proj, HashMap::new(), None, viewer);
        let wire = serde_json::to_value(&state).expect("the body serializes");
        assert_eq!(
            wire["fault"]["error"],
            serde_json::json!(crate::error::ENGINE_STEP_FAILED),
            "the same marker the creation and action paths send: {wire}"
        );
        assert_eq!(
            wire["view"]["viewer"],
            serde_json::json!(0),
            "and the board beside it is the human's own: {wire}"
        );
    }

    /// The other half: a heal that resolves sends NO `fault` key, so a client can read its
    /// presence as the failure itself rather than as "this response came from a heal".
    #[test]
    fn a_heal_that_resolves_carries_no_fault_marker() {
        let reg = registry_with_both_ask_cards();
        let (bot, proj) = heal_like_get_state(
            &reg,
            &human_asks_the_bot_board(ASK_OPPONENT_THEN_STOP.number),
        );
        assert!(
            proj.fault.is_none(),
            "precondition: the bot answered and nothing was abandoned"
        );
        assert_eq!(
            proj.output.to_act, 0,
            "and the heal handed the table back to the human"
        );
        let viewer = client_viewer(bot, proj.output.to_act);
        let state = read_reply("m1".to_string(), proj, HashMap::new(), None, viewer);
        let wire = serde_json::to_value(&state).expect("the body serializes");
        assert!(
            wire.get("fault").is_none(),
            "a healed-and-playable table must not carry the marker: {wire}"
        );
    }

    /// The other half of the contract: a creation that went fine sends NO `fault` key, so a
    /// client can read its presence as the failure itself.
    #[test]
    fn an_ordinary_creation_carries_no_fault_marker() {
        let reg = registry_with_fault_cards();
        let sc = Scenario {
            bot: None,
            ..opening_drive_that_faults()
        };
        let rec = scenario_record(&reg, &sc).expect("the scenario is legal");
        let (_c, proj) =
            run_step(&reg, EngineInput::step(rec.cont.clone(), StepOp::Read)).expect("read");
        assert!(proj.fault.is_none(), "precondition: a read never faults");
        let state = created_reply("m1".to_string(), proj, HashMap::new(), Vec::new(), 0);
        let wire = serde_json::to_value(&state).expect("the body serializes");
        assert!(
            wire.get("fault").is_none(),
            "a clean creation must not carry the marker: {wire}"
        );
    }
}

#[cfg(test)]
mod http_step_tests {
    use super::abandoned_step_tests::{
        ASK_OPPONENT_THEN_STOP, board_that_faults_after_committing, cross_seat_ask_board,
        deep_side, registry_with_both_ask_cards, registry_with_cross_seat_fault,
    };
    use super::*;
    use axum::body::Body;
    use axum::http::Request;
    use live_match::{MatchStore, ScenarioInstance, StoreError, Version};
    use sea_orm::{ConnectionTrait, Database, EntityTrait};
    use serde_json::{Value, json};
    use std::sync::Arc;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use tower::ServiceExt;
    use uuid::Uuid;

    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    enum StoreFault {
        None,
        PrimaryConflict,
        BackfillMissing,
        BackfillLoad,
        BackfillConflict,
        BackfillWrite,
        ConcurrentMetadata,
    }

    // Fault only the existing store Interface; successful operations still use real Redis CAS.
    struct ObservedStore {
        inner: Arc<dyn MatchStore>,
        fault: StoreFault,
        loads: AtomicUsize,
        writes: AtomicUsize,
    }

    impl ObservedStore {
        fn new(state: &mut AppState, fault: StoreFault) -> Arc<Self> {
            let store = Arc::new(Self {
                inner: state.match_store.clone(),
                fault,
                loads: AtomicUsize::new(0),
                writes: AtomicUsize::new(0),
            });
            state.match_store = store.clone();
            store
        }

        async fn race(&self, id: &str) {
            let (mut record, version) = self.inner.load_match(id).await.unwrap().unwrap();
            record.events_delivered = 17;
            self.inner.store_match(id, record, version).await.unwrap();
        }
    }

    #[async_trait::async_trait]
    impl MatchStore for ObservedStore {
        async fn new_match(&self, record: MatchRecord) -> Result<(String, Version), StoreError> {
            self.inner.new_match(record).await
        }

        async fn load_match(&self, id: &str) -> Result<Option<(MatchRecord, Version)>, StoreError> {
            let nth = self.loads.fetch_add(1, Ordering::SeqCst) + 1;
            if nth == 2 {
                match self.fault {
                    StoreFault::BackfillMissing => return Ok(None),
                    StoreFault::BackfillLoad => {
                        return Err(StoreError::Backend("load control".into()));
                    }
                    StoreFault::ConcurrentMetadata => self.race(id).await,
                    _ => {}
                }
            }
            self.inner.load_match(id).await
        }

        async fn store_match(
            &self,
            id: &str,
            record: MatchRecord,
            expected: Version,
        ) -> Result<Version, StoreError> {
            let nth = self.writes.fetch_add(1, Ordering::SeqCst) + 1;
            if (nth == 1 && self.fault == StoreFault::PrimaryConflict)
                || (nth == 2 && self.fault == StoreFault::BackfillConflict)
            {
                self.race(id).await;
            }
            if nth == 2 && self.fault == StoreFault::BackfillWrite {
                return Err(StoreError::Backend("write control".into()));
            }
            self.inner.store_match(id, record, expected).await
        }
    }

    async fn state() -> AppState {
        let database =
            std::env::var("REPLAY_HTTP_TEST_DATABASE_URL").expect("dedicated migrated database");
        assert!(
            database
                .rsplit('/')
                .next()
                .unwrap()
                .starts_with("replay_http_test_")
        );
        let mut cfg = config::AppConfig::init();
        cfg.erasure_journal_dir = crate::state::test_erasure_journal();
        cfg.database_url = database;
        cfg.redis_url = std::env::var("REPLAY_HTTP_TEST_REDIS_URL").expect("disposable Redis");
        cfg.smtp_url.clear();
        let mut state = AppState::from_config(&cfg).await.unwrap();
        state.jwt_keys = Arc::new(::auth::JwtKeys::new("replay-http-test-http-only"));
        state.registry = Arc::new(registry_with_both_ask_cards());
        state
    }

    async fn without_display_database(state: &AppState) -> AppState {
        let url = std::env::var("REPLAY_HTTP_TEST_EMPTY_DATABASE_URL")
            .expect("dedicated unmigrated database");
        assert!(
            url.rsplit('/')
                .next()
                .unwrap()
                .starts_with("replay_http_test_empty_")
        );
        let mut state = state.clone();
        state.uow = repo::UnitOfWork::new(Database::connect(url).await.unwrap());
        let mut users = sea_orm::Schema::new(sea_orm::DatabaseBackend::Postgres)
            .create_table_from_entity(entity::users::Entity);
        users.if_not_exists();
        sea_orm::ConnectionTrait::execute(state.uow.db(), &users)
            .await
            .unwrap();
        state
    }

    async fn post(
        state: &AppState,
        id: &str,
        route: &str,
        body: Value,
        owner: Option<Uuid>,
    ) -> (StatusCode, Value) {
        let mut request = Request::builder()
            .method("POST")
            .uri(format!("/v1/matches/{id}/{route}?lang=en"))
            .header("content-type", "application/json");
        if let Some(owner) = owner {
            if state
                .uow
                .user_repo()
                .find_by_id(owner)
                .await
                .unwrap()
                .is_none()
            {
                use sea_orm::{ActiveModelTrait, ActiveValue::Set};
                let now = chrono::Utc::now();
                entity::users::ActiveModel {
                    id: Set(owner),
                    email: Set(format!("{owner}@fixture.test")),
                    password_hash: Set(String::new()),
                    display_name: Set("HTTP test".into()),
                    email_verified: Set(true),
                    created_at: Set(now),
                    updated_at: Set(now),
                }
                .insert(state.uow.db())
                .await
                .unwrap();
            }
            let now = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_secs();
            let token =
                ::auth::issue_session(&state.jwt_keys, &owner.to_string(), "HTTP test", now, 300)
                    .unwrap();
            request = request.header("authorization", format!("Bearer {token}"));
        }
        let response = crate::router::router(state.clone())
            .oneshot(request.body(Body::from(body.to_string())).unwrap())
            .await
            .unwrap();
        let status = response.status();
        let bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
            .await
            .unwrap();
        (status, serde_json::from_slice(&bytes).unwrap())
    }

    fn input_body(op: &StepOp, viewer: Option<Pid>) -> (&'static str, Value) {
        match op {
            StepOp::Act(action) => (
                "action",
                json!({"action":action,"presentation_viewer":viewer}),
            ),
            StepOp::Resume(answer) => (
                "answer",
                json!({"answer":answer,"presentation_viewer":viewer}),
            ),
            StepOp::Read => panic!("the HTTP step routes accept input"),
        }
    }

    fn local_input(reg: &engine_core::Registry, seat: Pid, answer: bool) -> (MatchRecord, StepOp) {
        let mut players = [deep_side(), deep_side()];
        players[seat].hand = vec![live_match::test_cards::CHAIN_PLAIN.number.into(); 2];
        players[seat].battle = vec![ScenarioInstance {
            stack: vec![ASK_OPPONENT_THEN_STOP.number.into()],
            ..Default::default()
        }];
        let scenario = Scenario {
            turn: seat,
            phase: engine_core::Phase::Main,
            memory: if seat == 0 { 5 } else { -5 },
            turn_count: 5,
            bot: None,
            seed: 9,
            players,
        };
        let record = scenario_record(reg, &scenario).unwrap();
        if answer {
            let (_, proj) =
                run_step(reg, EngineInput::step(record.cont.clone(), StepOp::Read)).unwrap();
            let activate = proj
                .output
                .legal_actions
                .iter()
                .find(|a| matches!(a, Action::ActivateMain { .. }))
                .unwrap()
                .clone();
            let (record, proj) = advance_record(reg, record, StepOp::Act(activate)).unwrap();
            assert_eq!(proj.output.decision.as_ref().unwrap().chooser, 1 - seat);
            (record, StepOp::Resume(Answer::Bool(true)))
        } else {
            (
                record,
                StepOp::Act(Action::PlayFromHand {
                    player: seat,
                    idx: 0,
                }),
            )
        }
    }

    async fn replay_count(state: &AppState) -> u64 {
        use sea_orm::PaginatorTrait;
        entity::replays::Entity::find()
            .count(state.uow.db())
            .await
            .unwrap()
    }

    fn optional_array(wire: &Value, key: &str, expected: Value) {
        if expected == json!([]) {
            assert!(wire.get(key).is_none(), "{key}: {wire}");
        } else {
            assert_eq!(wire[key], expected, "{key}");
        }
    }

    #[tokio::test]
    #[ignore = "requires REPLAY_HTTP_TEST_DATABASE_URL, REPLAY_HTTP_TEST_EMPTY_DATABASE_URL and disposable REPLAY_HTTP_TEST_REDIS_URL"]
    async fn both_http_inputs_preserve_authority_and_paid_actions_for_each_seat() {
        let mut state = state().await;
        let store = ObservedStore::new(&mut state, StoreFault::None);
        for seat in 0..2 {
            for answer in [false, true] {
                let (record, op) = local_input(&state.registry, seat, answer);
                let (expected, projection) =
                    advance_record(&state.registry, record.clone(), op.clone()).unwrap();
                let (id, version) = store.inner.new_match(record).await.unwrap();
                let (route, body) = input_body(&op, Some(1 - seat));
                let (status, wire) = post(&state, &id, route, body, None).await;
                assert_eq!(status, StatusCode::OK, "{wire}");
                let (decision, actions, costs) = projection.output.gate_for_seat(seat);
                assert!(!actions.is_empty() && costs.iter().any(Option::is_some));
                assert_eq!(
                    wire["view"],
                    serde_json::to_value(&projection.views[seat].view).unwrap()
                );
                assert_eq!(
                    wire["legal_actions"],
                    serde_json::to_value(actions).unwrap()
                );
                assert_eq!(wire["action_costs"], serde_json::to_value(costs).unwrap());
                assert_eq!(wire["decision"], serde_json::to_value(decision).unwrap());
                assert_eq!(wire["board_seq"], json!(projection.output.board_seq));
                assert_eq!(
                    wire["board_base_seq"],
                    json!(projection.output.board_base_seq)
                );
                optional_array(
                    &wire,
                    "board_deltas",
                    serde_json::to_value(&projection.views[seat].deltas).unwrap(),
                );
                optional_array(
                    &wire,
                    "events",
                    serde_json::to_value(
                        projection
                            .output
                            .events
                            .project(engine_core::EventViewer::Seat(seat)),
                    )
                    .unwrap(),
                );
                assert_eq!(
                    wire["handover"]["view"],
                    serde_json::to_value(&projection.views[1 - seat].view).unwrap()
                );
                assert_eq!(
                    wire["steps_committed"],
                    json!(projection.output.steps_committed)
                );
                let (saved, saved_version) = store.inner.load_match(&id).await.unwrap().unwrap();
                assert_eq!(saved_version, version + 1);
                assert_eq!(
                    serde_json::to_value(saved).unwrap(),
                    serde_json::to_value(expected).unwrap()
                );
            }
        }
    }

    #[tokio::test]
    #[ignore = "requires REPLAY_HTTP_TEST_DATABASE_URL and disposable REPLAY_HTTP_TEST_REDIS_URL"]
    async fn ownership_precedes_integrity_and_viewer_validation_at_both_http_inputs() {
        let mut state = state().await;
        let store = ObservedStore::new(&mut state, StoreFault::None);
        let owner = Uuid::new_v4();
        for answer in [false, true] {
            for online in [false, true] {
                for damaged in [false, true] {
                    let (mut record, op) = local_input(&state.registry, 0, answer);
                    record.origin.playground = false;
                    record.origin.owner = (!online).then(|| owner.to_string());
                    if damaged {
                        record.cont.pregame = None;
                        record.log.clear();
                    }
                    let before = serde_json::to_value(&record).unwrap();
                    let (id, version) = store.inner.new_match(record).await.unwrap();
                    let (route, body) = input_body(&op, Some(9));
                    for who in [None, Some(Uuid::new_v4())] {
                        let reply = post(&state, &id, route, body.clone(), who).await;
                        assert_eq!(
                            reply,
                            (StatusCode::NOT_FOUND, json!({"error":"match not found"}))
                        );
                    }
                    let (status, _) = post(&state, &id, route, body, Some(owner)).await;
                    assert_eq!(
                        status,
                        if online {
                            StatusCode::NOT_FOUND
                        } else if damaged {
                            StatusCode::INTERNAL_SERVER_ERROR
                        } else {
                            StatusCode::BAD_REQUEST
                        }
                    );
                    let (saved, after_version) =
                        store.inner.load_match(&id).await.unwrap().unwrap();
                    assert_eq!(after_version, version);
                    assert_eq!(serde_json::to_value(saved).unwrap(), before);
                }
            }
        }
        assert_eq!(store.writes.load(Ordering::SeqCst), 0);
    }

    #[tokio::test]
    #[ignore = "requires REPLAY_HTTP_TEST_DATABASE_URL, REPLAY_HTTP_TEST_EMPTY_DATABASE_URL and disposable REPLAY_HTTP_TEST_REDIS_URL"]
    async fn successful_steps_enrich_before_saving_and_can_retry_after_display_failure() {
        for answer in [false, true] {
            let mut state = state().await;
            let store = ObservedStore::new(&mut state, StoreFault::None);
            let (record, op) = local_input(&state.registry, 0, answer);
            let before = serde_json::to_value(&record).unwrap();
            let (id, version) = store.inner.new_match(record).await.unwrap();
            let (route, body) = input_body(&op, None);
            let failed = post(
                &without_display_database(&state).await,
                &id,
                route,
                body.clone(),
                None,
            )
            .await;
            assert_eq!(failed.0, StatusCode::INTERNAL_SERVER_ERROR, "{failed:?}");
            assert_eq!(store.writes.load(Ordering::SeqCst), 0);
            let (saved, after_version) = store.inner.load_match(&id).await.unwrap().unwrap();
            assert_eq!(after_version, version);
            assert_eq!(serde_json::to_value(saved).unwrap(), before);
            assert_eq!(post(&state, &id, route, body, None).await.0, StatusCode::OK);
            assert_eq!(store.writes.load(Ordering::SeqCst), 1);
        }
    }

    #[tokio::test]
    #[ignore = "requires REPLAY_HTTP_TEST_DATABASE_URL and disposable REPLAY_HTTP_TEST_REDIS_URL"]
    async fn private_inspection_rejection_and_handover_keep_the_original_http_visibility() {
        use sea_orm::{ActiveModelTrait, Set};
        let state = state().await;
        for number in ["BT1-087", "ST1-03", "ST2-03"] {
            assert!(engine_core::reviewed_card_texts(number).unwrap().is_empty());
            if entity::cards::Entity::find_by_id(number)
                .one(state.uow.db())
                .await
                .unwrap()
                .is_none()
            {
                entity::cards::ActiveModel {
                    card_number: Set(number.into()),
                    colors: Set(json!(["red"])),
                    card_type: Set("digimon".into()),
                    digivolve_requirements: Set(json!([])),
                    ..Default::default()
                }
                .insert(state.uow.db())
                .await
                .unwrap();
            }
        }
        let scenario = serde_json::from_value(json!({
            "memory":3, "players":[
                {"hand":["BT1-087"],"security":["ST2-03","ST1-03"]}, {}
            ]
        }))
        .unwrap();
        let record = scenario_record(&state.registry, &scenario).unwrap();
        let (id, version) = state.match_store.new_match(record).await.unwrap();
        let (status, first) = post(
            &state,
            &id,
            "action",
            json!({
                "action":{"PlayFromHand":{"player":0,"idx":0}}, "presentation_viewer":0
            }),
            None,
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{first}");
        assert_eq!(first["decision"]["chooser"], 0);
        assert!(first["cards"].get("ST2-03").is_some());
        assert!(first["decision"].to_string().contains("ST2-03"));
        let (pending, pending_version) = state.match_store.load_match(&id).await.unwrap().unwrap();
        assert_eq!(pending_version, version + 1);
        let (expected, projection) = advance_record(
            &state.registry,
            pending.clone(),
            StepOp::Resume(Answer::Indices(vec![999])),
        )
        .unwrap();
        let (status, rejected) = post(
            &state,
            &id,
            "answer",
            json!({
                "answer":{"Indices":[999]}, "presentation_viewer":0
            }),
            None,
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{rejected}");
        assert_eq!(rejected["decision"], first["decision"]);
        optional_array(&rejected, "events", json!([]));
        assert_eq!(rejected["board_seq"], json!(projection.output.board_seq));
        let (rejected_record, rejected_version) =
            state.match_store.load_match(&id).await.unwrap().unwrap();
        assert_eq!(rejected_version, pending_version + 1);
        assert_eq!(rejected_record.events_delivered, pending.events_delivered);
        assert_eq!(
            serde_json::to_value(&rejected_record).unwrap(),
            serde_json::to_value(expected).unwrap()
        );
        let (_, expected_handover) = advance_record(
            &state.registry,
            rejected_record,
            StepOp::Resume(Answer::Indices(vec![1])),
        )
        .unwrap();
        let (status, handover) = post(
            &state,
            &id,
            "answer",
            json!({
                "answer":{"Indices":[1]}, "presentation_viewer":0
            }),
            None,
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{handover}");
        assert_eq!(handover["view"]["viewer"], 1);
        let (decision, actions, costs) = expected_handover.output.gate_for_seat(1);
        assert_eq!(
            handover["decision"],
            serde_json::to_value(decision).unwrap()
        );
        assert_eq!(
            handover["legal_actions"],
            serde_json::to_value(actions).unwrap()
        );
        optional_array(
            &handover,
            "action_costs",
            serde_json::to_value(costs).unwrap(),
        );
        assert!(handover.get("handover").is_some());
        assert!(handover["cards"].get("ST2-03").is_none());
        assert!(handover["cards"].get("BT1-087").is_some());
        assert!(handover["cards"].get("ST1-03").is_some());
    }

    #[tokio::test]
    #[ignore = "requires REPLAY_HTTP_TEST_DATABASE_URL, REPLAY_HTTP_TEST_EMPTY_DATABASE_URL and disposable REPLAY_HTTP_TEST_REDIS_URL"]
    async fn abandoned_http_inputs_save_recovery_before_display_and_preserve_fallbacks() {
        use sea_orm::{ActiveModelTrait, Set};
        let initial = state().await;
        assert!(
            !engine_core::reviewed_card_texts("P-009")
                .unwrap()
                .is_empty()
        );
        if entity::cards::Entity::find_by_id("P-009")
            .one(initial.uow.db())
            .await
            .unwrap()
            .is_none()
        {
            entity::cards::ActiveModel {
                card_number: Set("P-009".into()),
                colors: Set(json!(["red"])),
                card_type: Set("digimon".into()),
                digivolve_requirements: Set(json!([])),
                ..Default::default()
            }
            .insert(initial.uow.db())
            .await
            .unwrap();
        }
        for answer in [false, true] {
            // Normal display, card-source review, general DB failure, and a losing primary CAS.
            for mode in 0..4 {
                let mut state = initial.clone();
                state.registry = Arc::new(registry_with_cross_seat_fault());
                let store = ObservedStore::new(
                    &mut state,
                    if mode == 3 {
                        StoreFault::PrimaryConflict
                    } else {
                        StoreFault::None
                    },
                );
                let mut scenario = if answer {
                    cross_seat_ask_board()
                } else {
                    board_that_faults_after_committing()
                };
                if mode == 1 {
                    let viewer = if answer { 0 } else { 1 };
                    scenario.players[viewer].hand.push("P-009".into());
                }
                let mut record = scenario_record(&state.registry, &scenario).unwrap();
                let op = if answer {
                    let (_, projection) = run_step(
                        &state.registry,
                        EngineInput::step(record.cont.clone(), StepOp::Read),
                    )
                    .unwrap();
                    let action = projection
                        .output
                        .legal_actions
                        .iter()
                        .find(|a| matches!(a, Action::ActivateMain { .. }))
                        .unwrap()
                        .clone();
                    (record, _) =
                        advance_record(&state.registry, record, StepOp::Act(action)).unwrap();
                    StepOp::Resume(Answer::Bool(true))
                } else {
                    StepOp::Act(Action::Pass)
                };
                let original = record.clone();
                let (expected, projection) =
                    advance_record(&state.registry, record.clone(), op.clone()).unwrap();
                assert!(projection.fault.is_some(), "the input must really fault");
                let (id, version) = store.inner.new_match(record).await.unwrap();
                let (route, body) = input_body(&op, None);
                let delivery = if mode >= 2 {
                    without_display_database(&state).await
                } else {
                    state.clone()
                };
                let (status, wire) = post(&delivery, &id, route, body, None).await;
                let (saved, after_version) = store.inner.load_match(&id).await.unwrap().unwrap();
                assert_eq!(store.writes.load(Ordering::SeqCst), 1);
                assert_eq!(after_version, version + 1);
                if mode == 3 {
                    assert_eq!(status, StatusCode::CONFLICT, "{wire}");
                    assert_eq!(
                        serde_json::to_value(&saved.cont).unwrap(),
                        serde_json::to_value(&original.cont).unwrap()
                    );
                    assert_eq!(
                        serde_json::to_value(&saved.inputs).unwrap(),
                        serde_json::to_value(&original.inputs).unwrap()
                    );
                    continue;
                }
                assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR, "{wire}");
                assert_eq!(wire["error"], json!(crate::error::ENGINE_STEP_FAILED));
                assert_eq!(
                    serde_json::to_value(&saved).unwrap(),
                    serde_json::to_value(&expected).unwrap()
                );
                if mode == 2 {
                    assert!(wire.get("state").is_none(), "{wire}");
                } else {
                    let viewer = client_viewer(scenario.bot, projection.output.to_act);
                    assert_eq!(
                        wire["state"]["view"],
                        serde_json::to_value(&projection.views[viewer].view).unwrap()
                    );
                    if mode == 1 {
                        assert_eq!(wire["state"]["text_review_required"], true);
                    } else {
                        assert!(wire["state"].get("text_review_required").is_none());
                    }
                    assert_eq!(wire["state"]["board_seq"], json!(expected.board_seq));
                    if mode == 1 {
                        assert!(wire["state"]["cards"].as_object().unwrap().is_empty());
                    }
                }
            }
        }
    }

    #[tokio::test]
    #[ignore = "requires REPLAY_HTTP_TEST_DATABASE_URL and disposable REPLAY_HTTP_TEST_REDIS_URL"]
    async fn a_post_drive_fault_returns_the_human_board_and_committed_bot_steps() {
        let mut state = state().await;
        let store = ObservedStore::new(&mut state, StoreFault::None);
        let mut human = deep_side();
        human.battle = vec![ScenarioInstance {
            stack: vec![live_match::test_cards::CHAIN_FAULT_ON_TURN.number.into()],
            ..Default::default()
        }];
        let scenario = Scenario {
            turn: 0,
            phase: engine_core::Phase::Main,
            memory: 3,
            turn_count: 5,
            bot: Some(BotSeat {
                seat: 1,
                difficulty: 0,
            }),
            seed: 7,
            players: [human, deep_side()],
        };
        let record = scenario_record(&state.registry, &scenario).unwrap();
        let (id, version) = store.inner.new_match(record).await.unwrap();
        let (status, wire) = post(&state, &id, "action", json!({"action":"Pass"}), None).await;
        assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR, "{wire}");
        assert_eq!(wire["error"], json!(crate::error::ENGINE_STEP_FAILED));
        assert_eq!(wire["state"]["view"]["viewer"], 0);
        assert_eq!(wire["state"]["to_act"], 0);
        assert!(!wire["state"]["bot_steps"].as_array().unwrap().is_empty());
        assert!(
            !wire["state"]["legal_actions"]
                .as_array()
                .unwrap()
                .is_empty()
        );
        let (saved, after_version) = store.inner.load_match(&id).await.unwrap().unwrap();
        assert_eq!(saved.cont.committed.turn, 0);
        assert_eq!(after_version, version + 1);
    }

    static ASK_THEN_WIN: engine_core::CardDef = engine_core::CardDef {
        number: "T-626",
        name: "HTTP finish fixture",
        card_type: engine_core::CardType::Tamer,
        colors: &[engine_core::Color::Red],
        play_cost: engine_core::CardNumber::new(0),
        effects: &[engine_core::Effect::new(
            engine_core::When::Main,
            engine_core::EffectBox {
                turn: engine_core::TurnScope::Unmarked,
                active_at: engine_core::EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    ctx.pick_yesno_for_prompt(
                        ctx.controller,
                        &engine_core::PromptRef::position(1),
                    )?;
                    Ok(engine_core::CardOutcome::Sequence(vec![
                        engine_core::OpData::WinGame {
                            player: ctx.controller,
                        },
                    ]))
                },
            },
        )],
        ..engine_core::CardDef::EMPTY
    };

    fn replayable_finish(
        registry: &engine_core::Registry,
        owner: Uuid,
        answer: bool,
    ) -> (MatchRecord, StepOp) {
        let mut cards: Vec<_> = (2..=12)
            .map(|n| deck_codec::Card {
                number: format!("ST1-{n:02}"),
                count: 4,
                parallel_id: 0,
            })
            .collect();
        cards.push(deck_codec::Card {
            number: "ST1-13".into(),
            count: 2,
            parallel_id: 0,
        });
        cards.push(deck_codec::Card {
            number: ASK_THEN_WIN.number.into(),
            count: 4,
            parallel_id: 0,
        });
        let code = deck_codec::encode(&deck_codec::Deck {
            name: "HTTP replay contract".into(),
            language: "en".into(),
            icon: None,
            digi_eggs: vec![],
            deck: cards,
            sideboard: vec![],
        })
        .unwrap();
        let deck = to_engine_deck(&deck_codec::decode(&code).unwrap());
        assert!(construction_violation(registry, &deck).is_none());
        for seed in 0..128 {
            let (cont, _) = run_step(
                registry,
                EngineInput::Begin {
                    d0: deck.clone(),
                    d1: deck.clone(),
                    first: 0,
                    seed,
                },
            )
            .unwrap();
            let mut record = MatchRecord {
                cont,
                log: vec![],
                next_seq: 0,
                inputs: vec![],
                events_delivered: 0,
                board_seq: 0,
                origin: MatchOrigin {
                    deck_a: code.clone(),
                    deck_b: code.clone(),
                    first: 0,
                    seed,
                    bot: None,
                    manual_breeding_skip: false,
                    playground: false,
                    owner: Some(owner.to_string()),
                },
                replay_id: None,
                recording: None,
            };
            for _ in 0..2 {
                (record, _) =
                    advance_record(registry, record, StepOp::Resume(Answer::Bool(false))).unwrap();
            }
            if answer {
                let Some(idx) = record.cont.committed.players[0]
                    .hand
                    .iter()
                    .position(|card| card == ASK_THEN_WIN.number)
                else {
                    continue;
                };
                (record, _) = advance_record(
                    registry,
                    record,
                    StepOp::Act(Action::PlayFromHand { player: 0, idx }),
                )
                .unwrap();
                let (_, projection) = run_step(
                    registry,
                    EngineInput::step(record.cont.clone(), StepOp::Read),
                )
                .unwrap();
                let action = projection
                    .output
                    .legal_actions
                    .iter()
                    .find(|a| matches!(a, Action::ActivateMain { .. }))
                    .unwrap()
                    .clone();
                (record, _) = advance_record(registry, record, StepOp::Act(action)).unwrap();
                let op = StepOp::Resume(Answer::Bool(true));
                let (finished, projection) =
                    advance_record(registry, record.clone(), op.clone()).unwrap();
                assert!(projection.output.result.is_some());
                assert!(
                    live_match::materialize_replay(registry, &finished, projection.output.result)
                        .unwrap()
                        .is_watchable()
                );
                return (record, op);
            }
            for _ in 0..100 {
                let op = StepOp::Act(Action::Pass);
                let (next, projection) =
                    advance_record(registry, record.clone(), op.clone()).unwrap();
                if projection.output.result.is_some() {
                    assert!(
                        live_match::materialize_replay(registry, &next, projection.output.result)
                            .unwrap()
                            .is_watchable()
                    );
                    return (record, op);
                }
                record = next;
            }
            panic!("the pass-only match must finish by deck-out");
        }
        panic!("a seeded starting hand must contain the finish fixture");
    }

    fn add_finish_fixture(state: &mut AppState) {
        let mut cards = state.registry.all().to_vec();
        cards.push(&ASK_THEN_WIN);
        state.registry = Arc::new(engine_core::Registry::new(cards));
    }

    #[tokio::test]
    #[ignore = "requires REPLAY_HTTP_TEST_DATABASE_URL and disposable REPLAY_HTTP_TEST_REDIS_URL"]
    async fn winning_inputs_commit_before_replay_and_ignore_backfill_failures() {
        let initial = state().await;
        let owner = Uuid::new_v4();
        for entry in 0..3 {
            let mut prepared = initial.clone();
            add_finish_fixture(&mut prepared);
            let (record, op) = replayable_finish(&prepared.registry, owner, entry == 1);
            for fault in [
                StoreFault::None,
                StoreFault::BackfillMissing,
                StoreFault::BackfillLoad,
                StoreFault::BackfillConflict,
                StoreFault::BackfillWrite,
                StoreFault::ConcurrentMetadata,
                StoreFault::PrimaryConflict,
            ] {
                let mut state = prepared.clone();
                let store = ObservedStore::new(&mut state, fault);
                let (id, version) = store.inner.new_match(record.clone()).await.unwrap();
                let count = replay_count(&state).await;
                let (route, body) = if entry == 2 {
                    ("concede", json!({"seat": 0}))
                } else {
                    input_body(&op, None)
                };
                let (status, wire) = post(&state, &id, route, body.clone(), Some(owner)).await;
                let (saved, saved_version) = store.inner.load_match(&id).await.unwrap().unwrap();
                if fault == StoreFault::PrimaryConflict {
                    assert_eq!(status, StatusCode::CONFLICT, "{wire}");
                    assert!(saved.cont.committed.result.is_none());
                    assert_eq!(replay_count(&state).await, count);
                    assert_eq!(store.loads.load(Ordering::SeqCst), 1);
                    continue;
                }
                assert_eq!(status, StatusCode::OK, "{wire}");
                assert!(saved.cont.committed.result.is_some());
                let rid = wire["replay_id"]
                    .as_str()
                    .expect("the positive replay must really persist");
                let replay = state
                    .uow
                    .replay_repo()
                    .get(Uuid::parse_str(rid).unwrap())
                    .await
                    .unwrap()
                    .unwrap();
                let replay: live_match::Replay = serde_json::from_value(replay.data).unwrap();
                assert!(replay.is_watchable());
                assert_eq!(serde_json::to_value(replay.result).unwrap(), wire["result"]);
                assert_eq!(replay_count(&state).await, count + 1);
                if matches!(fault, StoreFault::None | StoreFault::ConcurrentMetadata) {
                    assert_eq!(saved.replay_id.as_deref(), Some(rid));
                    assert_eq!(
                        saved_version,
                        version + if fault == StoreFault::None { 2 } else { 3 }
                    );
                } else {
                    assert!(saved.replay_id.is_none());
                    assert_eq!(
                        saved_version,
                        version
                            + if fault == StoreFault::BackfillConflict {
                                2
                            } else {
                                1
                            }
                    );
                }
                if fault == StoreFault::ConcurrentMetadata {
                    assert_eq!(
                        saved.events_delivered, 17,
                        "backfill keeps the freshly loaded record"
                    );
                }
                assert_eq!(store.loads.load(Ordering::SeqCst), 2);
                let (retry_status, retry) = post(&state, &id, route, body, Some(owner)).await;
                assert_eq!(retry_status, StatusCode::OK, "{retry}");
                assert_eq!(replay_count(&state).await, count + 1);
                assert!(
                    retry.get("replay_id").is_none_or(Value::is_null),
                    "the original step retry does not re-deliver the saved link"
                );
            }
        }
    }

    #[tokio::test]
    #[ignore = "requires REPLAY_HTTP_TEST_DATABASE_URL and disposable REPLAY_HTTP_TEST_REDIS_URL; injects an insert failure in that owned database"]
    async fn replay_insert_failure_and_playground_skip_do_not_change_winning_delivery() {
        let mut initial = state().await;
        add_finish_fixture(&mut initial);
        let owner = Uuid::new_v4();
        for answer in [false, true] {
            let (record, op) = replayable_finish(&initial.registry, owner, answer);
            for playground in [false, true] {
                let mut state = initial.clone();
                let store = ObservedStore::new(&mut state, StoreFault::None);
                let mut record = record.clone();
                record.origin.playground = playground;
                let (id, version) = store.inner.new_match(record).await.unwrap();
                let count = replay_count(&state).await;
                if !playground {
                    state.uow.db().execute_unprepared(
                        "ALTER TABLE replays ADD CONSTRAINT replay_http_test_reject_insert CHECK (false) NOT VALID"
                    ).await.unwrap();
                }
                let (route, body) = input_body(&op, None);
                let (status, wire) = post(&state, &id, route, body, Some(owner)).await;
                if !playground {
                    state
                        .uow
                        .db()
                        .execute_unprepared(
                            "ALTER TABLE replays DROP CONSTRAINT replay_http_test_reject_insert",
                        )
                        .await
                        .unwrap();
                }
                assert_eq!(status, StatusCode::OK, "{wire}");
                assert!(wire.get("replay_id").is_none_or(Value::is_null));
                let (saved, saved_version) = store.inner.load_match(&id).await.unwrap().unwrap();
                assert!(saved.cont.committed.result.is_some());
                assert_eq!(saved_version, version + 1);
                assert_eq!(replay_count(&state).await, count);
                assert_eq!(store.loads.load(Ordering::SeqCst), 1);
                assert_eq!(store.writes.load(Ordering::SeqCst), 1);
            }
        }
    }
}

#[cfg(test)]
mod viewer_actions_tests {
    use super::*;
    use engine_core::Action;

    /// A projection shaped like a bot table's dead-ended drive: the BOT (seat 1) is to act with
    /// no decision pending, and `legal_actions` is the bot's.
    fn bot_to_act_projection() -> StepProjection {
        let reg = engine_core::card_registry();
        let code = {
            let card = |number: &str, count: u32| deck_codec::Card {
                number: number.into(),
                count,
                parallel_id: 0,
            };
            deck_codec::encode(&deck_codec::Deck {
                name: "t".into(),
                language: "en".into(),
                icon: None,
                digi_eggs: vec![card("ST1-01", 5)],
                deck: vec![card("ST1-03", 50)],
                sideboard: Vec::new(),
            })
            .expect("encode")
        };
        let d = to_engine_deck(&deck_codec::decode(&code).expect("decode"));
        let (_, mut proj) = run_step(
            &reg,
            EngineInput::Begin {
                d0: d.clone(),
                d1: d,
                first: 0,
                seed: 5,
            },
        )
        .expect("begin");
        proj.output.decision = None;
        proj.output.to_act = 1;
        proj.output.legal_actions = vec![Action::AdvancePhase];
        proj.output.action_costs = vec![None];
        proj
    }

    /// Synthetic transport pair: a stalled bot's private eligibility must stay private.
    #[test]
    fn assemble_private_inspection_only_reaches_chooser() {
        use engine_core::{
            CardZone, Decision, DecisionKind, DecisionPrompt, PickIntent, PrivateInspection,
            RevealedView,
        };
        let mut foreign = Vec::new();
        for intent in [
            PickIntent::Search(CardZone::Security),
            PickIntent::OptionalStep,
            PickIntent::MayActivate,
            PickIntent::Mulligan,
        ] {
            for viewer in 0..2 {
                let mut proj = bot_to_act_projection();
                let mut prompt = DecisionPrompt::system(intent);
                if intent != PickIntent::Mulligan {
                    prompt.inspection = Some(PrivateInspection {
                        zone: CardZone::Security,
                        cards: vec![RevealedView {
                            ordinal: None,
                            card: "PRIVATE-473-SENTINEL".into(),
                            option_index: None,
                            taken: false,
                            unavailable: true,
                            also_level: None,
                            also_named: Vec::new(),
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
                let state = assemble(
                    "m".into(),
                    proj,
                    HashMap::new(),
                    Vec::new(),
                    None,
                    viewer,
                    None,
                );
                assert_eq!(
                    state.pending_chooser,
                    Some(1),
                    "chooser identity remains public for heal"
                );
                // Foreign effect intent is private; only the public pregame status is shared.
                assert_eq!(
                    state.pending_intent,
                    (viewer == 1 || intent == PickIntent::Mulligan).then_some(intent)
                );
                assert!(state.legal_actions.is_empty());
                let wire = serde_json::to_value(&state).expect("serialize");
                assert_eq!(
                    wire.to_string().contains("PRIVATE-473-SENTINEL"),
                    viewer == 1 && intent != PickIntent::Mulligan
                );
                assert_eq!(state.decision.is_some(), viewer == 1);
                if viewer == 0 && matches!(intent, PickIntent::Search(_) | PickIntent::OptionalStep)
                {
                    foreign.push(wire);
                }
            }
        }
        assert_eq!(
            foreign[0], foreign[1],
            "eligibility must not change the foreign HTTP state"
        );
    }

    // REVERT-PROOF: copy `output.legal_actions` straight into the wire state again and the
    // human viewer is handed the bot's `AdvancePhase` — the phase button that posted the bot's
    // move as the human's.
    #[test]
    fn handover_enrichment_excludes_outgoing_private_inspection() {
        let reg = engine_core::card_registry();
        let scenario = serde_json::from_value(serde_json::json!({
            "memory": 3, "players": [{"hand": ["BT1-087"], "security": ["ST2-03", "ST1-03"]}, {}]
        }))
        .unwrap();
        let record = live_match::scenario_record(&reg, &scenario).unwrap();
        let (record, _) = live_match::advance_record(
            &reg,
            record,
            StepOp::Act(Action::PlayFromHand { player: 0, idx: 0 }),
        )
        .unwrap();
        let (_, proj) =
            live_match::advance_record(&reg, record, StepOp::Resume(Answer::Indices(vec![1])))
                .unwrap();
        assert_eq!(proj.output.to_act, 1);
        assert!(proj.views[0].card_ids.contains("ST2-03"));
        let ids = presentation_ids(&proj, 1, Some(0));
        assert!(!ids.contains("ST2-03"));
        assert!(ids.contains("BT1-087"));
        assert!(
            ids.contains("ST1-03"),
            "public selected card remains available for animation"
        );
    }

    #[test]
    fn handover_is_only_available_to_known_local_human_matches() {
        for owner in [None, Some("member".to_string())] {
            for playground in [false, true] {
                for bot in [
                    None,
                    Some(BotSeat {
                        seat: 1,
                        difficulty: 0,
                    }),
                ] {
                    let origin = MatchOrigin {
                        deck_a: String::new(),
                        deck_b: String::new(),
                        first: 0,
                        seed: 0,
                        bot,
                        manual_breeding_skip: true,
                        playground,
                        owner: owner.clone(),
                    };
                    assert!(presentation_viewer(Some(2), &origin).is_err());
                    assert_eq!(presentation_viewer(None, &origin).unwrap(), None);
                    let previous = presentation_viewer(Some(0), &origin).unwrap();
                    let allowed = bot.is_none() && (owner.is_some() || playground);
                    let state = assemble(
                        "m".into(),
                        bot_to_act_projection(),
                        HashMap::new(),
                        vec![],
                        None,
                        1,
                        previous,
                    );
                    assert_eq!(state.handover.is_some(), allowed, "{origin:?}");
                }
            }
        }
    }

    #[test]
    fn handover_carries_exact_outgoing_boards_without_requiring_a_turn_marker() {
        for hotseat in [false, true] {
            let mut proj = bot_to_act_projection();
            let outgoing = proj.views[0].view.clone();
            let board = serde_json::to_value(&outgoing).unwrap();
            let delta = live_match::BoardDelta {
                seq: 2,
                base_seq: 3,
                events_len: 1,
                kind: engine_core::FrameKind::Settled,
                patch: live_match::JsonDelta::Set(board.clone()),
                board_hash: live_match::board_hash(&board),
            };
            proj.views[0].deltas.push(delta.clone());
            proj.views[1].deltas.push(delta);
            let state = assemble(
                "m".into(),
                proj,
                HashMap::new(),
                vec![],
                None,
                1,
                hotseat.then_some(0),
            );
            assert_eq!(state.handover.is_some(), hotseat);
            if let Some(handover) = state.handover {
                assert_eq!(serde_json::to_value(handover.view).unwrap(), board);
                let mut rebuilt = board.clone();
                live_match::apply(&mut rebuilt, &handover.board_deltas[0].patch);
                assert_eq!(
                    live_match::board_hash(&rebuilt),
                    handover.board_deltas[0].board_hash
                );
            }
        }
    }

    #[test]
    fn http_attack_pause_does_not_depend_on_decision_visibility() {
        for viewer in 0..2 {
            for pending in [false, true] {
                let mut proj = bot_to_act_projection();
                let mut prompt =
                    engine_core::DecisionPrompt::system(engine_core::PickIntent::Choose);
                prompt.attack = pending.then(|| {
                    serde_json::from_value(serde_json::json!({"attacker": 1, "target": "Player"}))
                        .unwrap()
                });
                proj.output.decision = Some(engine_core::Decision {
                    chooser: 1,
                    kind: engine_core::DecisionKind::YesNo,
                    prompt,
                });
                let state = assemble("m".into(), proj, HashMap::new(), vec![], None, viewer, None);
                assert_eq!(state.pending_attack, pending);
                assert_eq!(state.decision.is_some(), viewer == 1);
                assert!(state.handover.is_none());
            }
        }
    }

    #[test]
    fn the_human_viewer_is_not_handed_the_bots_actions() {
        let st = assemble(
            "m".into(),
            bot_to_act_projection(),
            HashMap::new(),
            Vec::new(),
            None,
            0,
            None,
        );
        assert_eq!(st.to_act, 1, "precondition: the bot is to act");
        assert!(st.legal_actions.is_empty(), "got {:?}", st.legal_actions);
        assert!(st.action_costs.is_empty());
    }

    #[test]
    fn the_acting_seat_keeps_its_actions() {
        let st = assemble(
            "m".into(),
            bot_to_act_projection(),
            HashMap::new(),
            Vec::new(),
            None,
            1,
            None,
        );
        assert_eq!(st.legal_actions, vec![Action::AdvancePhase]);
        assert_eq!(st.action_costs.len(), 1);
    }
}
