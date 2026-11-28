//! Coordinate private replay persistence through the shared match-store seam.

#[cfg(test)]
mod tests;

use live_match::{
    ConfirmedRecording, RecordingArchive, RecordingBatch, RecordingPhase, RecordingReceipt,
    StoreError,
};
use repo::UnitOfWork;
use uuid::Uuid;

pub(crate) struct PgArchive {
    pub uow: UnitOfWork,
}

#[derive(Default)]
pub(crate) struct WorkerCursor {
    receipts: u64,
    prepared: i64,
    sampled: Option<tokio::time::Instant>,
    maintenance: Option<tokio::time::Instant>,
    recording: Option<Uuid>,
}

pub(crate) fn spawn(state: crate::state::AppState) -> tokio::task::JoinHandle<()> {
    tokio::spawn(async move {
        let mut interval = tokio::time::interval(std::time::Duration::from_secs(2));
        interval.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
        let mut cursor = WorkerCursor::default();
        loop {
            interval.tick().await;
            let started = tokio::time::Instant::now();
            if tokio::time::timeout(
                std::time::Duration::from_secs(30),
                process_once(&state, &mut cursor),
            )
            .await
            .is_err()
            {
                tracing::warn!(
                    phase = "worker",
                    kind = "timeout",
                    "recording recovery pending"
                );
            }
            state
                .metrics
                .recording_worker
                .record(started.elapsed().as_secs_f64(), &[]);
        }
    })
}

async fn recover_receipt(
    state: &crate::state::AppState,
    receipt: &RecordingReceipt,
) -> Result<(), StoreError> {
    let Some((record, version)) = state.match_store.load_match(&receipt.match_id).await? else {
        return Err(StoreError::RecordingUnavailable);
    };
    if version != receipt.version {
        return Ok(());
    }
    if let Some(room_id) = receipt.room_id.as_deref() {
        state
            .live
            .recover_recording_delivery(
                room_id,
                &receipt.match_id,
                record.cont.committed.result.is_some(),
            )
            .await
            .map_err(|_| StoreError::RecordingUnavailable)?;
    }
    state
        .match_store
        .complete_recording_delivery(&receipt.match_id, receipt.recording_id, receipt.version)
        .await
}

pub(crate) async fn maintain_recording(
    state: &crate::state::AppState,
    row: repo::recording::Recording,
) -> Result<(), StoreError> {
    if row.result.is_none() && state.match_store.load_match(&row.match_id).await?.is_some() {
        if row.state == "retiring" {
            repo::recording::finish_retirement(state.uow.db(), row.id, row.head, row.version, None)
                .await
                .map_err(unavailable)?;
        }
        return Ok(());
    }
    let head = if let Some(id) = row.head {
        let commit = repo::recording::get_commit(state.uow.db(), id)
            .await
            .map_err(unavailable)?
            .ok_or(StoreError::RecordingUnavailable)?;
        if commit.state != "confirmed"
            || commit.recording_id != row.id
            || commit.expected_version + 1 != row.version
            || commit.next_seq != row.next_seq
            || commit.result != row.result
        {
            return Err(StoreError::RecordingUnavailable);
        }
        Some(commit)
    } else {
        None
    };
    let Some(through) =
        repo::recording::freeze_retirement(state.uow.db(), row.id, row.head, row.version)
            .await
            .map_err(unavailable)?
    else {
        return Ok(());
    };
    let request = live_match::RecordingRetirement {
        match_id: row.match_id,
        room_id: row.room_id,
        generation: row.id,
        head: row.head,
        version: u64::try_from(row.version).map_err(|_| StoreError::RecordingUnavailable)?,
        next_seq: u32::try_from(row.next_seq).map_err(|_| StoreError::RecordingUnavailable)?,
        result: row
            .result
            .map(serde_json::from_value)
            .transpose()
            .map_err(|_| StoreError::RecordingUnavailable)?,
        through,
        head_ticket: head.as_ref().map(|commit| commit.ticket),
        head_hash: head.map(|commit| commit.payload_hash),
    };
    let proof = state.match_store.retire_recording(&request).await?;
    repo::recording::finish_retirement(
        state.uow.db(),
        row.id,
        row.head,
        row.version,
        proof.map(|proof| (proof.through, proof.keep_head)),
    )
    .await
    .map_err(unavailable)
}

pub(crate) async fn process_once(state: &crate::state::AppState, cursor: &mut WorkerCursor) {
    if cursor
        .sampled
        .is_none_or(|last| last.elapsed() >= std::time::Duration::from_secs(10))
        && let Ok(backlog) = repo::recording::backlog(state.uow.db()).await
    {
        state.metrics.recording_pending.record(backlog.pending, &[]);
        state
            .metrics
            .recording_prepared
            .record(backlog.prepared, &[]);
        state.metrics.recording_bytes.record(backlog.bytes, &[]);
        state
            .metrics
            .recording_oldest
            .record(backlog.oldest_seconds, &[]);
        cursor.sampled = Some(tokio::time::Instant::now());
    }
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis();
    match state.match_store.recording_receipts(cursor.receipts).await {
        Ok((next, receipts)) => {
            cursor.receipts = next;
            for receipt in receipts {
                if !receipt.recovery_needed
                    && now.saturating_sub(receipt.created_at_ms as u128) < 30_000
                {
                    continue;
                }
                if recover_receipt(state, &receipt).await.is_err() {
                    tracing::warn!(
                        phase = "confirm",
                        kind = "storage",
                        "recording recovery pending"
                    );
                    continue;
                }
            }
        }
        Err(_) => tracing::warn!(
            phase = "scan",
            kind = "storage",
            "recording recovery pending"
        ),
    }
    if let Ok(Ok(attempts)) = tokio::time::timeout(
        std::time::Duration::from_secs(5),
        repo::recording::prepared_attempts(state.uow.db(), cursor.prepared),
    )
    .await
    {
        if attempts.is_empty() {
            cursor.prepared = 0;
        }
        for attempt in attempts {
            cursor.prepared = attempt.ticket;
            match state
                .match_store
                .cancel_recording_attempt(&attempt.match_id, attempt.id, attempt.ticket)
                .await
            {
                Ok(live_match::RecordingCancellation::Published(receipt)) => {
                    if recover_receipt(state, &receipt).await.is_err() {
                        tracing::warn!(
                            phase = "confirm",
                            kind = "storage",
                            "recording recovery pending"
                        );
                        continue;
                    }
                }
                Ok(live_match::RecordingCancellation::Retired { through }) => {
                    if repo::recording::retire_attempt(state.uow.db(), attempt.id, through)
                        .await
                        .is_err()
                    {
                        tracing::warn!(
                            phase = "retire",
                            kind = "storage",
                            "recording retirement pending"
                        );
                        continue;
                    }
                }
                Err(_) => {
                    tracing::warn!(
                        phase = "retire",
                        kind = "storage",
                        "recording retirement pending"
                    );
                    continue;
                }
            }
        }
    }
    if cursor
        .maintenance
        .is_none_or(|last| last.elapsed() >= std::time::Duration::from_secs(30))
    {
        cursor.maintenance = Some(tokio::time::Instant::now());
        if let Ok(rows) = repo::recording::maintenance_rows(state.uow.db(), cursor.recording).await
        {
            if rows.is_empty() {
                cursor.recording = None;
            }
            for row in rows {
                cursor.recording = Some(row.id);
                if maintain_recording(state, row).await.is_err() {
                    tracing::warn!(
                        phase = "retire",
                        kind = "storage",
                        "recording maintenance pending"
                    );
                }
            }
        }
    }
    let rows = match tokio::time::timeout(
        std::time::Duration::from_secs(5),
        repo::recording::pending_terminals(state.uow.db()),
    )
    .await
    {
        Ok(Ok(rows)) => rows,
        _ => {
            tracing::warn!(
                phase = "publish",
                kind = "storage",
                "recording publication pending"
            );
            return;
        }
    };
    for row in rows {
        let captured = match repo::recording::captured_terminal(state.uow.db(), row.id).await {
            Ok(captured) => captured,
            Err(repo::RepoError::InvalidReplay(_)) => {
                let _ = repo::recording::mark_unavailable(
                    state.uow.db(),
                    row.id,
                    row.head,
                    row.version,
                )
                .await;
                tracing::warn!(
                    phase = "assemble",
                    kind = "integrity",
                    "recording unavailable"
                );
                continue;
            }
            Err(repo::RepoError::NotFound) => continue,
            Err(_) => {
                tracing::warn!(
                    phase = "assemble",
                    kind = "storage",
                    "recording publication pending"
                );
                break;
            }
        };
        let payload = match crate::ai_work::cpu(state, move || assemble_captured(captured)).await {
            Ok(Ok(payload)) => payload,
            Ok(Err(_)) => {
                let _ = repo::recording::mark_unavailable(
                    state.uow.db(),
                    row.id,
                    row.head,
                    row.version,
                )
                .await;
                tracing::warn!(
                    phase = "assemble",
                    kind = "serialization",
                    "recording unavailable"
                );
                continue;
            }
            Err(_) => {
                tracing::debug!(
                    phase = "assemble",
                    kind = "capacity",
                    "recording publication pending"
                );
                break;
            }
        };
        match repo::recording::publish(state.uow.db(), row.id, row.head, row.version, payload).await
        {
            Ok(_) => {}
            Err(repo::RepoError::NotFound) => {}
            Err(_) => {
                tracing::warn!(
                    phase = "publish",
                    kind = "storage",
                    "recording publication pending"
                );
                break;
            }
        }
    }
}

pub(crate) async fn operator(cfg: &config::AppConfig, args: &[String]) -> anyhow::Result<()> {
    use live_match::{MatchStore, RecordingMode, RedisStore};
    anyhow::ensure!(
        args.len() == 1,
        "usage: api replay-recording [status|drain|enable]"
    );
    let database = sea_orm::Database::connect(&cfg.database_url).await?;
    let uow = UnitOfWork::new(database);
    let url = cfg
        .redis_url()
        .ok_or_else(|| anyhow::anyhow!("REDIS_URL is required"))?;
    let store = RedisStore::connect(url)
        .await?
        .with_recordings(std::sync::Arc::new(PgArchive { uow: uow.clone() }));
    match args[0].as_str() {
        "drain" => {
            store.pause_recording_admission().await?;
        }
        "enable" => {
            if store.recording_mode().await? != RecordingMode::Recorded {
                let gate = store.pause_recording_admission().await?;
                let floor = repo::recording::retired_through(uow.db()).await?;
                store.enable_recording(&gate, floor).await?;
            }
        }
        "status" => {}
        _ => anyhow::bail!("usage: api replay-recording [status|drain|enable]"),
    }
    let status = store.recording_status().await?;
    let rooms = live_match::RedisRoomStore::connect(url).await?;
    let active_rooms = tokio::time::timeout(
        std::time::Duration::from_secs(10),
        rooms.rooms_for_recovery(),
    )
    .await??
    .len();
    let mode = match status.mode {
        RecordingMode::Legacy => "legacy",
        RecordingMode::Recorded => "recorded",
        RecordingMode::Paused => "paused",
    };
    println!(
        "{}",
        serde_json::json!({"mode":mode,"legacy_running":status.legacy_running,
        "pending_receipts":status.pending_receipts,"legacy_finalizing":status.legacy_finalizing,"active_ai":status.active_ai,"active_rooms":active_rooms})
    );
    Ok(())
}

fn unavailable(error: repo::RepoError) -> StoreError {
    match error {
        repo::RepoError::InvalidReplay(reason) => tracing::warn!(reason, "recording data rejected"),
        repo::RepoError::NotFound => tracing::warn!("recording ownership unavailable"),
        _ => tracing::warn!("recording database unavailable"),
    }
    StoreError::RecordingUnavailable
}

fn confirmed(row: repo::recording::Recording) -> Result<ConfirmedRecording, StoreError> {
    let phase = match row.state.as_str() {
        "active" | "retiring" => RecordingPhase::Active,
        "pending" => RecordingPhase::Pending,
        "ready" => RecordingPhase::Ready,
        "unavailable" => RecordingPhase::Unavailable,
        "erased" => RecordingPhase::Erased,
        "interrupted" => RecordingPhase::Interrupted,
        _ => return Err(StoreError::RecordingUnavailable),
    };
    Ok(ConfirmedRecording {
        id: row.id,
        match_id: row.match_id,
        head: row.head,
        version: u64::try_from(row.version).map_err(|_| StoreError::RecordingUnavailable)?,
        next_seq: u32::try_from(row.next_seq).map_err(|_| StoreError::RecordingUnavailable)?,
        phase,
    })
}

pub(crate) fn assemble_captured(
    captured: repo::recording::CapturedTerminal,
) -> Result<repo::replay::NewReplay, live_match::ReplayError> {
    let header = captured.recording;
    let result = serde_json::from_value::<engine_core::GameResult>(header.result.clone().ok_or(
        live_match::ReplayError::InvalidCapture("missing terminal result"),
    )?)?;
    let origin = serde_json::from_value::<live_match::MatchOrigin>(header.origin)?;
    deck_codec::decode(&origin.deck_a)
        .map_err(|_| live_match::ReplayError::InvalidCapture("invalid origin deck"))?;
    deck_codec::decode(&origin.deck_b)
        .map_err(|_| live_match::ReplayError::InvalidCapture("invalid origin deck"))?;
    let frames = serde_json::from_value(serde_json::Value::Array(captured.frames))?;
    let count = u32::try_from(header.next_seq)
        .map_err(|_| live_match::ReplayError::InvalidCapture("invalid terminal frame count"))?;
    let replay = live_match::Replay::from_recorded(origin, result, frames, count)?;
    let data = serde_json::to_value(&replay)?;
    Ok(repo::replay::NewReplay {
        id: header.id,
        player0_user_id: header.player0_user_id,
        player1_user_id: header.player1_user_id,
        player0_name: header.player0_name,
        player1_name: header.player1_name,
        player0_deleted: header.player0_deleted,
        player1_deleted: header.player1_deleted,
        winner: replay.winner().map(|player| player as i16),
        result: Some(serde_json::to_value(result)?),
        turn_count: header.turn_count,
        data,
    })
}

#[async_trait::async_trait]
impl RecordingArchive for PgArchive {
    async fn may_cancel(&self, id: Uuid, ticket: i64) -> Result<bool, StoreError> {
        repo::recording::may_cancel(self.uow.db(), id, ticket)
            .await
            .map_err(unavailable)
    }
    async fn prepare(&self, batch: RecordingBatch) -> Result<RecordingReceipt, StoreError> {
        let descriptor = if let Some(seats) = batch.seats {
            let mut owners = [None; 2];
            let mut names = [String::new(), String::new()];
            for (index, seat) in seats.into_iter().enumerate() {
                if !seat.token.is_empty() {
                    owners[index] = Some(
                        Uuid::parse_str(&seat.token)
                            .map_err(|_| StoreError::RecordingUnavailable)?,
                    );
                }
                names[index] = seat.display_name;
            }
            Some(repo::recording::NewRecording {
                id: batch.recording_id,
                match_id: batch.match_id.clone(),
                room_id: batch.room_id.clone(),
                origin: serde_json::to_value(&batch.origin)
                    .map_err(|_| StoreError::RecordingUnavailable)?,
                owners,
                names,
            })
        } else {
            None
        };
        let prepared = repo::recording::prepare(
            self.uow.db(),
            descriptor,
            repo::recording::NewCommit {
                blob_sha256: Some(batch.blob_sha256),
                id: batch.id,
                recording_id: batch.recording_id,
                expected_version: i64::try_from(batch.expected_version)
                    .map_err(|_| StoreError::RecordingUnavailable)?,
                parent_id: batch.parent,
                from_seq: i32::try_from(batch.from_seq)
                    .map_err(|_| StoreError::RecordingUnavailable)?,
                next_seq: i32::try_from(batch.next_seq)
                    .map_err(|_| StoreError::RecordingUnavailable)?,
                frames: serde_json::to_value(batch.frames)
                    .map_err(|_| StoreError::RecordingUnavailable)?,
                result: batch
                    .result
                    .map(serde_json::to_value)
                    .transpose()
                    .map_err(|_| StoreError::RecordingUnavailable)?,
                turn_count: i32::try_from(batch.turn_count)
                    .map_err(|_| StoreError::RecordingUnavailable)?,
            },
        )
        .await
        .map_err(unavailable)?;
        Ok(RecordingReceipt {
            recording_id: prepared.recording_id,
            commit_id: prepared.id,
            match_id: batch.match_id,
            room_id: None,
            version: batch
                .expected_version
                .checked_add(1)
                .ok_or(StoreError::RecordingUnavailable)?,
            ticket: prepared.ticket,
            next_seq: batch.next_seq,
            payload_hash: prepared.payload_hash,
            recovery_needed: false,
            created_at_ms: u64::try_from(prepared.created_at.timestamp_millis())
                .map_err(|_| StoreError::RecordingUnavailable)?,
        })
    }

    async fn confirm(&self, receipt: &RecordingReceipt) -> Result<ConfirmedRecording, StoreError> {
        confirmed(
            repo::recording::confirm(
                self.uow.db(),
                receipt.commit_id,
                receipt.recording_id,
                receipt.ticket,
                &receipt.payload_hash,
            )
            .await
            .map_err(unavailable)?,
        )
    }

    async fn current(&self, id: Uuid) -> Result<Option<ConfirmedRecording>, StoreError> {
        repo::recording::get(self.uow.db(), id)
            .await
            .map_err(unavailable)?
            .map(confirmed)
            .transpose()
    }
}
