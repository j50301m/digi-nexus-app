//! Replay endpoints + persistence.
//!
//! `api` stays a pure delivery layer: the frozen [`Replay`] is built by `live-match`
//! ([`live_match::materialize_replay`], re-running the tape under the current engine at
//! game-end); this module only persists it and serves it back, enriched with card display data
//! exactly like the game-log endpoint.
//!
//! Two finish funnels feed persistence:
//! - HOTSEAT (`matches::action` / `answer`) calls [`store_replay`] directly (it holds the
//!   `MatchRecord` and `AppState`).
//! - ONLINE finishes happen inside `live-match`'s exactly-once funnel, which calls back through
//!   the [`DbReplaySink`] (the DB-free [`live_match::ReplaySink`] seam).

use std::collections::{HashMap, HashSet};

use axum::Json;
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use chrono::DateTime;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use engine_core::Pid;
use live_match::{
    FinishedReplay, MatchRecord, Replay, ReplaySink, SeatIdentity, collect_event_ids,
    materialize_replay,
};

use super::auth::AuthUser;
use super::display::{CardDisplay, enrich_committed};
use crate::error::ApiError;
use crate::state::AppState;

// ── Persistence (shared by the hotseat hook + the online sink) ────────────────

/// Insert a finished match's frozen replay; returns the new replay id (or `None` on failure).
/// BEST-EFFORT by contract: it logs and swallows every error so a failed persist never breaks
/// match finalization. `players` is each seat's resolved `(owner user id, display-name
/// snapshot)` — `None` owner = an anonymous (hotseat) seat.
pub(crate) async fn store_replay(
    uow: &repo::UnitOfWork,
    replay: &Replay,
    players: [(Option<Uuid>, String); 2],
) -> Option<Uuid> {
    replay.result?;
    let data = match serde_json::to_value(replay) {
        Ok(v) => v,
        Err(e) => {
            tracing::warn!("replay serialize failed: {e}");
            return None;
        }
    };
    insert_replay(uow, replay, players, data).await
}

async fn insert_replay(
    uow: &repo::UnitOfWork,
    replay: &Replay,
    players: [(Option<Uuid>, String); 2],
    data: serde_json::Value,
) -> Option<Uuid> {
    let [(p0, n0), (p1, n1)] = players;
    let id = Uuid::new_v4();
    let new = repo::replay::NewReplay {
        player0_deleted: false,
        player1_deleted: false,
        id,
        player0_user_id: p0,
        player1_user_id: p1,
        player0_name: n0,
        player1_name: n1,
        winner: replay.winner().map(|p| p as i16),
        result: replay.result.map(serde_json::to_value).transpose().ok()?,
        turn_count: replay
            .frames
            .last()
            .map(|f| f.turn_count as i32)
            .unwrap_or(0),
        data,
    };
    match uow.replay_repo().insert(new).await {
        Ok(_) => Some(id),
        Err(e) => {
            tracing::warn!("replay persist failed: {e}");
            None
        }
    }
}

/// HOTSEAT finish hook: freeze + persist a just-finished hotseat/bot match's replay.
/// Creation is member-gated, so the replay is filed under the creating member (`origin.owner`)
/// — it lands in their `GET /v1/replays` history. A bot seat stays anonymous under its bot
/// name; a legacy ownerless record keeps the old fully-anonymous shape (shareable by id,
/// listed nowhere). Best-effort: materialization is panic-guarded (the engine steps inside
/// already are; this is belt-and-suspenders) and a failure only logs, so the match result
/// still returns. Caller invokes it ONCE — on the step a match first reaches a verdict.
pub(crate) async fn persist_hotseat(
    s: &AppState,
    record: &MatchRecord,
    result: engine_core::GameResult,
) -> Option<Uuid> {
    if record.recording.is_some() {
        return None;
    }
    let registry = s.registry.clone();
    let owned_record = record.clone();
    let materialized = crate::ai_work::cpu(s, move || {
        let replay = materialize_replay(&registry, &owned_record, Some(result))
            .map_err(|e| e.to_string())?;
        let data = serde_json::to_value(&replay).map_err(|e| e.to_string())?;
        Ok::<_, String>((replay, data))
    })
    .await;
    let (replay, data) = match materialized {
        Ok(Ok(output)) => output,
        _ => {
            tracing::warn!("hotseat replay finalization failed");
            return None;
        }
    };
    // Nothing to watch ⇒ nothing to store (shared with the online funnel).
    if !replay.is_watchable() {
        tracing::info!(
            "skipping hotseat replay persist: no frames (match ended before its opening)"
        );
        return None;
    }
    // Resolve the owner's display name once (best-effort — a failed read falls back to the
    // generic seat names rather than blocking the persist).
    let owner = record
        .origin
        .owner
        .as_deref()
        .and_then(|o| Uuid::parse_str(o).ok());
    let name = match owner {
        Some(uid) => match s.uow.user_repo().find_by_id(uid).await {
            Ok(Some(user)) => Some(user.display_name),
            _ => return None,
        },
        None => None,
    };
    let seats = hotseat_seats(owner.zip(name), record.origin.bot.map(|b| b.seat));
    insert_replay(&s.uow, &replay, seats, data).await
}

/// Seat identities for a hotseat/bot finish. Owned seats carry the creating member: in
/// hotseat BOTH seats are that member (local play, one person); with a bot, the bot's seat
/// stays anonymous under "Bot". No owner resolved (legacy record / failed name read) keeps
/// the fully-anonymous generic names.
pub(crate) fn hotseat_seats(
    owner: Option<(Uuid, String)>,
    bot_seat: Option<Pid>,
) -> [(Option<Uuid>, String); 2] {
    let Some((uid, name)) = owner else {
        return [(None, "Player 1".into()), (None, "Player 2".into())];
    };
    let seat = |p: Pid| -> (Option<Uuid>, String) {
        if bot_seat == Some(p) {
            (None, "Bot".into())
        } else {
            (Some(uid), name.clone())
        }
    };
    [seat(0), seat(1)]
}

/// The DB-backed [`ReplaySink`] for ONLINE finishes. `live-match` hands it the frozen
/// replay + per-seat identities; for online PvP each seat's `token` IS the member's user id
/// string (set at WS Hello), so it resolves cleanly to the owner.
pub(crate) struct DbReplaySink {
    pub(crate) uow: repo::UnitOfWork,
}

#[async_trait::async_trait]
impl ReplaySink for DbReplaySink {
    async fn persist(&self, finished: FinishedReplay) {
        let resolve = |s: &SeatIdentity, default_name: &str| {
            let id = Uuid::parse_str(&s.token).ok();
            let name = if s.display_name.trim().is_empty() {
                default_name.to_string()
            } else {
                s.display_name.clone()
            };
            (id, name)
        };
        let [s0, s1] = &finished.seats;
        store_replay(
            &self.uow,
            &finished.replay,
            [resolve(s0, "Player 1"), resolve(s1, "Player 2")],
        )
        .await;
    }
}

// ── Endpoints ─────────────────────────────────────────────────────────────────

#[derive(Debug, Default, Deserialize)]
pub(crate) struct ListQuery {
    /// Max rows (default 50, capped at 100).
    limit: Option<u64>,
    /// Exclusive `created_at` cursor in epoch millis (return only older rows) — for paging.
    before: Option<i64>,
}

/// One row of the history list (no `data` blob).
#[derive(Serialize)]
pub(crate) struct ReplayListItem {
    id: Uuid,
    match_id: Option<String>,
    player0_name: String,
    player1_name: String,
    player0_deleted: bool,
    player1_deleted: bool,
    winner: Option<i16>,
    result: Option<engine_core::GameResult>,
    turn_count: i32,
    created_at: i64,
    status: String,
}

/// GET `/v1/replays` (auth) — the member's replays (either seat), newest first.
pub(crate) async fn list(
    State(s): State<AppState>,
    user: AuthUser,
    Query(q): Query<ListQuery>,
) -> Result<Json<Vec<ReplayListItem>>, ApiError> {
    let limit = q.limit.unwrap_or(50).clamp(1, 100);
    let before = q.before.and_then(DateTime::from_timestamp_millis);
    let rows = s
        .uow
        .replay_repo()
        .list_by_participant(user.id, limit, before)
        .await?;
    Ok(Json(
        rows.into_iter()
            .map(|r| {
                let mut status = r.status;
                let parsed = r
                    .result
                    .map(serde_json::from_value::<engine_core::GameResult>)
                    .transpose()
                    .map_err(|e| {
                        ApiError(
                            StatusCode::INTERNAL_SERVER_ERROR,
                            format!("stored replay result is corrupt: {e}"),
                        )
                    });
                let result = match parsed {
                    Ok(result) => result,
                    Err(error) if status == "ready" => return Err(error),
                    Err(_) => {
                        status = "unavailable".into();
                        None
                    }
                };
                Ok(ReplayListItem {
                    id: r.id,
                    match_id: r.match_id,
                    player0_name: r.player0_name,
                    player1_name: r.player1_name,
                    player0_deleted: r.player0_deleted,
                    player1_deleted: r.player1_deleted,
                    winner: result
                        .and_then(engine_core::GameResult::winner)
                        .map(|p| p as i16),
                    result,
                    turn_count: r.turn_count,
                    created_at: r.created_at.timestamp_millis(),
                    status,
                })
            })
            .collect::<Result<Vec<_>, ApiError>>()?,
    ))
}

#[derive(Debug, Default, Deserialize)]
pub(crate) struct LangQuery {
    lang: Option<String>,
}

/// Full replay payload: metadata + the frozen frames + display data for every card they name.
#[derive(Serialize)]
pub(crate) struct ReplayDetail {
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    text_review_required: bool,
    id: Uuid,
    player0_name: String,
    player1_name: String,
    player0_deleted: bool,
    player1_deleted: bool,
    winner: Option<i16>,
    result: Option<engine_core::GameResult>,
    created_at: i64,
    /// The first player (`origin.first`) — the viewer's default board orientation hint.
    first: Pid,
    frames: Vec<serde_json::Value>,
    cards: HashMap<String, CardDisplay>,
}

/// GET `/v1/replays/{id}` — a single replay (public; replays are shareable by link). Returns the
/// full-information frame stream plus card display data for every card it can show.
pub(crate) async fn get(
    State(s): State<AppState>,
    Path(id): Path<Uuid>,
    Query(q): Query<LangQuery>,
) -> Result<Json<ReplayDetail>, ApiError> {
    let row = s
        .uow
        .replay_repo()
        .get(id)
        .await?
        .ok_or_else(|| ApiError(StatusCode::NOT_FOUND, "replay not found".into()))?;
    let (replay, frames) = decode_replay(row.data).map_err(|e| {
        ApiError(
            StatusCode::INTERNAL_SERVER_ERROR,
            format!("stored replay is corrupt: {e}"),
        )
    })?;

    // Every card either player can have is in their deck list; effect-created tokens and
    // publicly-revealed cards are named in the frame events. Together that covers every id the
    // viewer can render (enrich ignores any it can't resolve).
    let mut ids: HashSet<String> = HashSet::new();
    for code in [&replay.origin.deck_a, &replay.origin.deck_b] {
        if let Ok(d) = deck_codec::decode(code) {
            for c in d.deck.iter().chain(&d.digi_eggs).chain(&d.sideboard) {
                ids.insert(c.number.clone());
            }
        }
    }
    for f in &replay.frames {
        collect_event_ids(&f.events, &mut ids);
    }
    let (cards, text_review_required) =
        enrich_committed(&s, &ids, q.lang.as_deref().unwrap_or("en")).await?;

    Ok(Json(ReplayDetail {
        text_review_required,
        id: row.id,
        player0_name: row.player0_name,
        player1_name: row.player1_name,
        player0_deleted: row.player0_deleted,
        player1_deleted: row.player1_deleted,
        winner: replay.winner().map(|p| p as i16),
        result: replay.result,
        created_at: row.created_at.timestamp_millis(),
        first: replay.origin.first,
        frames,
        cards,
    }))
}

fn decode_replay(
    mut data: serde_json::Value,
) -> Result<(Replay, Vec<serde_json::Value>), serde_json::Error> {
    let replay = Replay::deserialize(&data)?;
    // Frozen patches and hashes refer to the original board schema, including legacy keys.
    let frames = serde_json::from_value(
        data.get_mut("frames")
            .map(serde_json::Value::take)
            .unwrap_or_default(),
    )?;
    Ok((replay, frames))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn legacy_frozen_boards_keep_their_patch_hashes() {
        use live_match::{ReplayBoard, ReplayFrame, apply, board_hash, diff};
        let registry = engine_core::card_registry();
        let board = engine_core::omniscient_view(&engine_core::Game::new(), 0, &registry)
            .expect("board query settles");
        let origin = live_match::MatchOrigin {
            deck_a: String::new(),
            deck_b: String::new(),
            first: 0,
            seed: 0,
            bot: None,
            manual_breeding_skip: false,
            playground: false,
            owner: None,
        };
        let frame = ReplayFrame {
            seq: 0,
            turn_count: 0,
            actor: 0,
            action: None,
            board,
            events: vec![],
            boards: vec![],
        };
        let template = serde_json::to_value(Replay {
            origin,
            result: None,
            frames: vec![frame],
        })
        .unwrap();
        for winner in [None, Some(0)] {
            let mut data = template.clone();
            data.as_object_mut().unwrap().remove("result");
            data["winner"] = serde_json::json!(winner);
            let base = &mut data["frames"][0]["board"];
            base.as_object_mut().unwrap().remove("result");
            base["winner"] = serde_json::json!(winner);
            let mut changed = base.clone();
            changed["memory"] = serde_json::json!(4);
            let boards: Vec<_> = [base.clone(), changed]
                .into_iter()
                .map(|target| ReplayBoard {
                    events_len: 0,
                    kind: engine_core::FrameKind::Settled,
                    patch: diff(base, &target)
                        .unwrap_or_else(|| live_match::JsonDelta::Obj(Default::default())),
                    board_hash: board_hash(&target),
                })
                .collect();
            data["frames"][0]["boards"] = serde_json::to_value(boards).unwrap();
            let original_frames = data["frames"].clone();
            let (replay, served) = decode_replay(data).unwrap();
            assert_eq!(replay.winner(), winner);
            assert_eq!(serde_json::to_value(&served).unwrap(), original_frames);
            for frozen in &served {
                let boards: Vec<ReplayBoard> =
                    serde_json::from_value(frozen["boards"].clone()).unwrap();
                for intermediate in boards {
                    let mut rebuilt = frozen["board"].clone();
                    apply(&mut rebuilt, &intermediate.patch);
                    assert_eq!(board_hash(&rebuilt), intermediate.board_hash);
                }
            }
        }
    }

    #[test]
    fn translated_representatives_materialize_from_normal_deck_origins() {
        use live_match::{
            EngineInput, MatchOrigin, MatchRecord, StepOp, advance_record, run_step, to_engine_deck,
        };
        let registry = engine_core::card_registry();
        let deck = deck_codec::Deck {
            name: "Text delivery fixture".into(),
            icon: None,
            language: "en".into(),
            digi_eggs: vec![],
            sideboard: vec![],
            deck: [
                ("P-009", 4),
                ("P-010", 4),
                ("P-058", 4),
                ("ST1-02", 4),
                ("ST1-03", 4),
                ("ST1-04", 4),
                ("ST1-05", 4),
                ("ST1-06", 4),
                ("ST1-07", 4),
                ("ST1-08", 4),
                ("ST1-09", 4),
                ("ST1-10", 4),
                ("ST1-11", 2),
            ]
            .into_iter()
            .map(|(number, count)| deck_codec::Card {
                number: number.into(),
                count,
                parallel_id: 0,
            })
            .collect(),
        };
        let code = deck_codec::encode(&deck).unwrap();
        let d = to_engine_deck(&deck);
        let (cont, _) = run_step(
            &registry,
            EngineInput::Begin {
                d0: d.clone(),
                d1: d,
                first: 0,
                seed: 12,
            },
        )
        .unwrap();
        let mut record = MatchRecord {
            cont,
            log: vec![],
            next_seq: 0,
            inputs: vec![],
            origin: MatchOrigin {
                deck_a: code.clone(),
                deck_b: code,
                first: 0,
                seed: 12,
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
            record = advance_record(
                &registry,
                record,
                StepOp::Resume(engine_core::Answer::Bool(false)),
            )
            .unwrap()
            .0;
        }
        let replay = materialize_replay(
            &registry,
            &record,
            Some(engine_core::GameResult::Win { player: 0 }),
        )
        .unwrap();
        assert!(replay.is_watchable());
        assert_eq!(replay.frames.len(), record.log.len());
        let restored: Replay =
            serde_json::from_value(serde_json::to_value(&replay).unwrap()).unwrap();
        assert!(!restored.origin.playground);
        for number in ["P-009", "P-010", "P-058"] {
            assert!(
                deck_codec::decode(&restored.origin.deck_a)
                    .unwrap()
                    .deck
                    .iter()
                    .any(|card| card.number == number)
            );
        }
        if let Ok(path) = std::env::var("REPLAY_DELIVERY_FIXTURE_PATH") {
            std::fs::write(path, serde_json::to_vec(&replay).unwrap()).unwrap();
        }
    }

    // Seat identity mapping for the member-gated finish: hotseat files BOTH seats under
    // the member; a bot seat stays anonymous under "Bot"; no owner keeps the legacy
    // fully-anonymous names. Revert `hotseat_seats`'s owner handling → these fail.
    #[test]
    fn hotseat_seats_files_both_under_owner() {
        let uid = Uuid::new_v4();
        let seats = hotseat_seats(Some((uid, "jason".into())), None);
        assert_eq!(seats[0], (Some(uid), "jason".to_string()));
        assert_eq!(seats[1], (Some(uid), "jason".to_string()));
    }

    #[test]
    fn bot_seat_stays_anonymous() {
        let uid = Uuid::new_v4();
        let seats = hotseat_seats(Some((uid, "jason".into())), Some(1));
        assert_eq!(seats[0], (Some(uid), "jason".to_string()));
        assert_eq!(seats[1], (None, "Bot".to_string()));
    }

    #[test]
    fn no_owner_keeps_legacy_anonymous_names() {
        let seats = hotseat_seats(None, Some(0));
        assert_eq!(seats[0], (None, "Player 1".to_string()));
        assert_eq!(seats[1], (None, "Player 2".to_string()));
    }
}
