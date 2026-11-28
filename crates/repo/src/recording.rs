//! Private replay batches and their confirmed prefix.

use chrono::{DateTime, Utc};
use sea_orm::{
    ConnectionTrait, DatabaseBackend, FromQueryResult, Statement, TransactionSession,
    TransactionTrait,
};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use uuid::Uuid;

use crate::RepoError;

const MAX_PENDING_BYTES: i64 = 512 * 1024 * 1024;
const MAX_REPLAY_BYTES: i64 = 32 * 1024 * 1024;
const MAX_PREPARED: i64 = 64;
const MAX_OPEN_RECORDINGS: i64 = 2048;
const MAX_OPEN_COMMITS: i64 = 262_144;
const MAX_RECORDING_COMMITS: i64 = 65_536;

pub struct NewRecording {
    pub id: Uuid,
    pub match_id: String,
    pub room_id: Option<String>,
    pub origin: Value,
    pub owners: [Option<Uuid>; 2],
    pub names: [String; 2],
}

pub struct NewCommit {
    pub blob_sha256: Option<String>,
    pub id: Uuid,
    pub recording_id: Uuid,
    pub expected_version: i64,
    pub parent_id: Option<Uuid>,
    pub from_seq: i32,
    pub next_seq: i32,
    pub frames: Value,
    pub result: Option<Value>,
    pub turn_count: i32,
}

#[derive(Clone, FromQueryResult)]
pub struct Recording {
    pub id: Uuid,
    pub match_id: String,
    pub room_id: Option<String>,
    pub format: i16,
    pub origin: Value,
    pub player0_user_id: Option<Uuid>,
    pub player1_user_id: Option<Uuid>,
    pub player0_name: String,
    pub player1_name: String,
    pub player0_deleted: bool,
    pub player1_deleted: bool,
    pub version: i64,
    pub head: Option<Uuid>,
    pub next_seq: i32,
    pub turn_count: i32,
    pub result: Option<Value>,
    pub state: String,
    pub created_at: DateTime<Utc>,
    pub finished_at: Option<DateTime<Utc>>,
}

#[derive(Clone, FromQueryResult)]
pub struct Commit {
    pub blob_sha256: Option<String>,
    pub id: Uuid,
    pub recording_id: Uuid,
    pub ticket: i64,
    pub expected_version: i64,
    pub parent_id: Option<Uuid>,
    pub from_seq: i32,
    pub next_seq: i32,
    pub payload_hash: String,
    pub frames: Option<Value>,
    pub payload_bytes: i64,
    pub result: Option<Value>,
    pub turn_count: i32,
    pub state: String,
    pub created_at: DateTime<Utc>,
}

#[derive(Clone, FromQueryResult)]
pub struct PreparedAttempt {
    pub id: Uuid,
    pub recording_id: Uuid,
    pub match_id: String,
    pub ticket: i64,
    pub created_at: DateTime<Utc>,
}

pub struct CapturedTerminal {
    pub recording: Recording,
    pub frames: Vec<Value>,
}

#[derive(FromQueryResult)]
pub struct RecordingBacklog {
    pub pending: i64,
    pub prepared: i64,
    pub bytes: i64,
    pub oldest_seconds: f64,
}

pub async fn backlog(conn: &impl ConnectionTrait) -> Result<RecordingBacklog, RepoError> {
    let row=conn.query_one_raw(sql(
        "SELECT (SELECT count(*) FROM replay_recordings WHERE state='pending')::bigint AS pending,(SELECT count(*) FROM replay_recording_commits WHERE state='prepared')::bigint AS prepared,(SELECT COALESCE(sum(payload_bytes),0) FROM replay_recording_commits WHERE frames IS NOT NULL)::bigint AS bytes,(SELECT COALESCE(GREATEST(EXTRACT(EPOCH FROM CURRENT_TIMESTAMP-min(finished_at)),0),0) FROM replay_recordings WHERE state='pending')::double precision AS oldest_seconds",
        vec![],
    )).await?.ok_or_else(||invalid("missing recording backlog"))?;
    Ok(RecordingBacklog::from_query_result(&row, "")?)
}

fn sql(text: &str, values: Vec<sea_orm::Value>) -> Statement {
    Statement::from_sql_and_values(DatabaseBackend::Postgres, text, values)
}

fn invalid(reason: &'static str) -> RepoError {
    RepoError::InvalidReplay(reason)
}

fn check_commit_capacity(total: i64, per_game: i64, terminal: bool) -> Result<(), RepoError> {
    let reserve = if terminal { MAX_PREPARED } else { 0 };
    if total >= MAX_OPEN_COMMITS + reserve * MAX_OPEN_RECORDINGS
        || per_game >= MAX_RECORDING_COMMITS + reserve
    {
        return Err(invalid("recording metadata backlog full"));
    }
    Ok(())
}

pub async fn retired_through(conn: &impl ConnectionTrait) -> Result<i64, RepoError> {
    let row = conn
        .query_one_raw(sql(
            "SELECT retired_through FROM replay_recording_control WHERE id=1",
            vec![],
        ))
        .await?
        .ok_or_else(|| invalid("missing recording control"))?;
    Ok(row.try_get("", "retired_through")?)
}

pub async fn prepared_attempts(
    conn: &impl ConnectionTrait,
    after: i64,
) -> Result<Vec<PreparedAttempt>, RepoError> {
    conn.query_all_raw(sql(
        "SELECT c.id,c.recording_id,r.match_id,c.ticket,c.created_at FROM replay_recording_commits c JOIN replay_recordings r ON r.id=c.recording_id WHERE c.state='prepared' AND c.ticket>$1 AND c.created_at<CURRENT_TIMESTAMP-INTERVAL '30 seconds' ORDER BY c.ticket LIMIT 16",
        vec![after.into()],
    )).await?.iter().map(|row|PreparedAttempt::from_query_result(row,"").map_err(RepoError::Db)).collect()
}

pub async fn may_cancel(
    conn: &(impl ConnectionTrait + TransactionTrait),
    id: Uuid,
    ticket: i64,
) -> Result<bool, RepoError> {
    let txn = conn.begin().await?;
    crate::erasure::lock(&txn).await?;
    let row=txn.query_one_raw(sql(
        "SELECT EXISTS(SELECT 1 FROM replay_recording_commits WHERE id=$1 AND ticket=$2) AND NOT EXISTS(SELECT 1 FROM replay_recording_commits WHERE state='prepared' AND ticket<$2) AS safe",
        vec![id.into(),ticket.into()],
    )).await?.ok_or_else(||invalid("missing cancellation guard"))?;
    let safe = row.try_get("", "safe")?;
    txn.commit().await?;
    Ok(safe)
}

pub async fn maintenance_rows(
    conn: &impl ConnectionTrait,
    after: Option<Uuid>,
) -> Result<Vec<Recording>, RepoError> {
    conn.query_all_raw(sql(
        "SELECT r.* FROM replay_recordings r WHERE ($1::uuid IS NULL OR r.id>$1) AND ((r.state IN ('active','retiring') AND r.created_at<CURRENT_TIMESTAMP-INTERVAL '30 seconds') OR (r.state IN ('ready','unavailable') AND r.result IS NOT NULL AND EXISTS(SELECT 1 FROM replay_recording_commits c WHERE c.recording_id=r.id))) ORDER BY r.id LIMIT 8",
        vec![after.into()],
    )).await?.iter().map(|row|Recording::from_query_result(row,"").map_err(RepoError::Db)).collect()
}

pub async fn freeze_retirement(
    conn: &(impl ConnectionTrait + TransactionTrait),
    id: Uuid,
    head: Option<Uuid>,
    version: i64,
) -> Result<Option<i64>, RepoError> {
    let txn = conn.begin().await?;
    crate::erasure::lock(&txn).await?;
    let row = find_recording(&txn, id, true)
        .await?
        .ok_or(RepoError::NotFound)?;
    let abandoned = matches!(row.state.as_str(), "active" | "retiring") && row.result.is_none();
    let terminal = matches!(row.state.as_str(), "ready" | "unavailable") && row.result.is_some();
    if (!abandoned && !terminal) || row.head != head || row.version != version {
        return Ok(None);
    }
    if row.state == "ready" && crate::replay::get(&txn, id).await?.is_none() {
        return Ok(None);
    }
    let ticket=txn.query_one_raw(sql(
        "SELECT COALESCE(max(ticket),0)::bigint AS ticket FROM replay_recording_commits WHERE recording_id=$1",vec![id.into()],
    )).await?.ok_or_else(||invalid("missing retirement ticket"))?.try_get::<i64>("","ticket")?;
    let blocked=txn.query_one_raw(sql(
        "SELECT EXISTS(SELECT 1 FROM replay_recording_commits WHERE state='prepared' AND recording_id<>$1 AND ticket<=$2) AS blocked",
        vec![id.into(),ticket.into()],
    )).await?.ok_or_else(||invalid("missing retirement guard"))?.try_get::<bool>("","blocked")?;
    if blocked {
        return Ok(None);
    }
    if abandoned {
        txn.execute_raw(sql(
            "UPDATE replay_recordings SET state='retiring' WHERE id=$1",
            vec![id.into()],
        ))
        .await?;
    }
    txn.commit().await?;
    Ok(Some(ticket))
}

pub async fn finish_retirement(
    conn: &(impl ConnectionTrait + TransactionTrait),
    id: Uuid,
    head: Option<Uuid>,
    version: i64,
    proof: Option<(i64, bool)>,
) -> Result<(), RepoError> {
    let txn = conn.begin().await?;
    crate::erasure::lock(&txn).await?;
    let row = find_recording(&txn, id, true)
        .await?
        .ok_or(RepoError::NotFound)?;
    let Some((through, keep_head)) = proof else {
        if row.state == "retiring" && row.head == head && row.version == version {
            txn.execute_raw(sql(
                "UPDATE replay_recordings SET state='active' WHERE id=$1",
                vec![id.into()],
            ))
            .await?;
        }
        txn.commit().await?;
        return Ok(());
    };
    if through < 0 {
        return Err(invalid("invalid retirement fence"));
    }
    txn.execute_raw(sql("UPDATE replay_recording_control SET retired_through=GREATEST(retired_through,$1) WHERE id=1",vec![through.into()])).await?;
    if row.head != head || row.version != version {
        txn.commit().await?;
        return Ok(());
    }
    let last=txn.query_one_raw(sql("SELECT COALESCE(max(ticket),0)::bigint AS ticket FROM replay_recording_commits WHERE recording_id=$1",vec![id.into()]))
        .await?.ok_or_else(||invalid("missing retirement ticket"))?.try_get::<i64>("","ticket")?;
    if last > through {
        return Err(invalid("recording is not fenced"));
    }
    if row.state == "retiring" && row.result.is_none() {
        txn.execute_raw(sql(
            "DELETE FROM replay_recording_commits WHERE recording_id=$1",
            vec![id.into()],
        ))
        .await?;
        txn.execute_raw(sql("UPDATE replay_recordings SET state='unavailable',room_id=NULL,origin='{}'::jsonb,player0_user_id=NULL,player1_user_id=NULL,player0_name='',player1_name='' WHERE id=$1",vec![id.into()])).await?;
    } else if matches!(row.state.as_str(), "ready" | "unavailable") && row.result.is_some() {
        // The current receipt can still need its hash and confirmed head for ACK.
        txn.execute_raw(sql("UPDATE replay_recording_commits SET frames=NULL WHERE recording_id=$1 AND id IS NOT DISTINCT FROM $2 AND state='confirmed'",vec![id.into(),head.into()])).await?;
        txn.execute_raw(sql("DELETE FROM replay_recording_commits WHERE recording_id=$1 AND (NOT $3 OR id IS DISTINCT FROM $2)",vec![id.into(),head.into(),keep_head.into()])).await?;
    }
    txn.commit().await?;
    Ok(())
}

pub async fn retire_attempt(
    conn: &(impl ConnectionTrait + TransactionTrait),
    id: Uuid,
    through: i64,
) -> Result<bool, RepoError> {
    if through < 0 {
        return Err(invalid("invalid recording cancellation fence"));
    }
    let txn = conn.begin().await?;
    crate::erasure::lock(&txn).await?;
    let candidate = get_commit(&txn, id).await?.ok_or(RepoError::NotFound)?;
    if candidate.ticket > through {
        return Err(invalid("recording attempt is not fenced"));
    }
    txn.execute_raw(sql(
        "UPDATE replay_recording_control SET retired_through=GREATEST(retired_through,$1) WHERE id=1",
        vec![through.into()],
    )).await?;
    let retired = if candidate.state == "prepared" {
        txn.execute_raw(sql(
            "UPDATE replay_recording_commits SET state='retired',frames=NULL WHERE id=$1",
            vec![id.into()],
        ))
        .await?;
        txn.execute_raw(sql(
            "DELETE FROM replay_recording_commits c USING replay_recordings r WHERE c.id=$1 AND c.recording_id=r.id AND c.expected_version<r.version AND c.id IS DISTINCT FROM r.head",
            vec![id.into()],
        )).await?;
        true
    } else {
        false
    };
    txn.commit().await?;
    Ok(retired)
}

pub async fn pending_terminals(conn: &impl ConnectionTrait) -> Result<Vec<Recording>, RepoError> {
    conn.query_all_raw(sql(
        "SELECT * FROM replay_recordings WHERE state='pending' ORDER BY finished_at LIMIT 8",
        vec![],
    ))
    .await?
    .iter()
    .map(|row| Recording::from_query_result(row, "").map_err(RepoError::Db))
    .collect()
}

pub async fn published_id(
    conn: &impl ConnectionTrait,
    id: Uuid,
) -> Result<Option<Uuid>, RepoError> {
    conn.query_one_raw(sql(
        "SELECT r.id FROM replay_recordings r JOIN replays p ON p.id=r.id WHERE r.id=$1 AND r.state='ready'",
        vec![id.into()],
    )).await?.map(|row| row.try_get("", "id").map_err(RepoError::Db)).transpose()
}

pub async fn captured_terminal(
    conn: &(impl ConnectionTrait + TransactionTrait),
    id: Uuid,
) -> Result<CapturedTerminal, RepoError> {
    let txn = conn.begin().await?;
    crate::erasure::lock(&txn).await?;
    let recording = find_recording(&txn, id, true)
        .await?
        .ok_or(RepoError::NotFound)?;
    if recording.state != "pending" || recording.result.is_none() || recording.finished_at.is_none()
    {
        return Err(invalid("recording is not terminal"));
    }
    let rows=txn.query_all_raw(sql(
        "SELECT * FROM replay_recording_commits WHERE recording_id=$1 AND state='confirmed' ORDER BY expected_version",
        vec![id.into()],
    )).await?;
    let mut frames = Vec::new();
    let mut terminal_result = None;
    let mut turn_count = 0;
    let mut version = 0i64;
    let mut seq = 0i32;
    let mut head = None;
    for row in rows {
        let commit = Commit::from_query_result(&row, "")?;
        if commit.expected_version != version || commit.parent_id != head || commit.from_seq != seq
        {
            return Err(invalid("noncontiguous recording commits"));
        }
        let payload = NewCommit {
            blob_sha256: commit.blob_sha256,
            id: commit.id,
            recording_id: id,
            expected_version: version,
            parent_id: head,
            from_seq: seq,
            next_seq: commit.next_seq,
            frames: commit
                .frames
                .ok_or_else(|| invalid("missing captured frames"))?,
            result: commit.result,
            turn_count: commit.turn_count,
        };
        if digest(&payload)? != commit.payload_hash {
            return Err(invalid("captured payload integrity mismatch"));
        }
        let values = payload
            .frames
            .as_array()
            .ok_or_else(|| invalid("invalid captured frames"))?;
        if values.len() != (payload.next_seq - payload.from_seq) as usize {
            return Err(invalid("invalid captured range"));
        }
        frames.extend(values.iter().cloned());
        terminal_result = payload.result.clone();
        turn_count = payload.turn_count;
        version = version
            .checked_add(1)
            .ok_or_else(|| invalid("recording version overflow"))?;
        seq = payload.next_seq;
        head = Some(payload.id);
    }
    if version != recording.version
        || seq != recording.next_seq
        || head != recording.head
        || terminal_result != recording.result
        || turn_count != recording.turn_count
    {
        return Err(invalid("incomplete recorded prefix"));
    }
    txn.commit().await?;
    Ok(CapturedTerminal { recording, frames })
}

pub async fn publish(
    conn: &(impl ConnectionTrait + TransactionTrait),
    id: Uuid,
    expected_head: Option<Uuid>,
    expected_version: i64,
    mut replay: crate::replay::NewReplay,
) -> Result<Uuid, RepoError> {
    let txn = conn.begin().await?;
    crate::erasure::lock(&txn).await?;
    let row = find_recording(&txn, id, true)
        .await?
        .ok_or(RepoError::NotFound)?;
    if row.state == "erased" {
        return Err(RepoError::NotFound);
    }
    if row.state == "ready" {
        if crate::replay::get(&txn, id).await?.is_none() {
            return Err(invalid("published recording is missing"));
        }
        txn.commit().await?;
        return Ok(id);
    }
    if row.state != "pending"
        || row.head != expected_head
        || row.version != expected_version
        || replay.id != id
        || replay.result != row.result
        || replay.turn_count != row.turn_count
    {
        return Err(invalid("recording publication changed"));
    }
    let object = replay
        .data
        .as_object_mut()
        .ok_or_else(|| invalid("invalid frozen recording"))?;
    let count = object.get("frames").and_then(Value::as_array).map(Vec::len);
    if count != Some(row.next_seq as usize) || row.next_seq == 0 {
        return Err(invalid("incomplete frozen recording"));
    }
    object.insert("origin".into(), row.origin);
    replay.player0_user_id = row.player0_user_id;
    replay.player1_user_id = row.player1_user_id;
    replay.player0_name = row.player0_name;
    replay.player1_name = row.player1_name;
    replay.player0_deleted = row.player0_deleted;
    replay.player1_deleted = row.player1_deleted;
    let finished = row
        .finished_at
        .ok_or_else(|| invalid("missing recording finish time"))?;
    crate::replay::insert_at(&txn, replay, finished).await?;
    txn.execute_raw(sql(
        "UPDATE replay_recordings SET state='ready' WHERE id=$1",
        vec![id.into()],
    ))
    .await?;
    txn.execute_raw(sql("UPDATE replay_recording_commits SET frames=NULL WHERE recording_id=$1 AND state='confirmed'",vec![id.into()])).await?;
    txn.commit().await?;
    Ok(id)
}

pub async fn mark_unavailable(
    conn: &(impl ConnectionTrait + TransactionTrait),
    id: Uuid,
    head: Option<Uuid>,
    version: i64,
) -> Result<(), RepoError> {
    let txn = conn.begin().await?;
    crate::erasure::lock(&txn).await?;
    txn.execute_raw(sql(
        "UPDATE replay_recordings SET state='unavailable' WHERE id=$1 AND head IS NOT DISTINCT FROM $2 AND version=$3 AND state='pending'",
        vec![id.into(),head.into(),version.into()],
    )).await?;
    txn.commit().await?;
    Ok(())
}

fn digest(commit: &NewCommit) -> Result<String, RepoError> {
    let mut value = json!({
        "id": commit.id.to_string(),
        "recording_id": commit.recording_id.to_string(),
        "expected_version": commit.expected_version,
        "parent_id": commit.parent_id.map(|id| id.to_string()),
        "from_seq": commit.from_seq,
        "next_seq": commit.next_seq,
        "frames": commit.frames,
        "result": commit.result,
        "turn_count": commit.turn_count,
    });
    if let Some(hash) = &commit.blob_sha256 {
        value["blob_sha256"] = json!(hash);
    }
    let bytes = serde_json::to_vec(&value).map_err(|_| invalid("invalid recording payload"))?;
    Ok(format!("{:x}", Sha256::digest(bytes)))
}

pub async fn get(conn: &impl ConnectionTrait, id: Uuid) -> Result<Option<Recording>, RepoError> {
    find_recording(conn, id, false).await
}

pub async fn active_match_ids(conn: &impl ConnectionTrait) -> Result<Vec<String>, RepoError> {
    conn.query_all_raw(sql(
        "SELECT match_id FROM replay_recordings WHERE state IN ('active','retiring') AND result IS NULL AND version>0",
        vec![],
    ))
    .await?
    .iter()
    .map(|row| row.try_get("", "match_id").map_err(RepoError::Db))
    .collect()
}

pub async fn by_match(
    conn: &impl ConnectionTrait,
    match_id: &str,
) -> Result<Option<Recording>, RepoError> {
    conn.query_one_raw(sql(
        "SELECT * FROM replay_recordings WHERE match_id=$1",
        vec![match_id.into()],
    ))
    .await?
    .map(|row| Recording::from_query_result(&row, "").map_err(RepoError::Db))
    .transpose()
}

pub async fn interrupt(
    conn: &(impl ConnectionTrait + TransactionTrait),
    match_id: &str,
    participants: [Option<Uuid>; 2],
) -> Result<(), RepoError> {
    let txn = conn.begin().await?;
    crate::erasure::lock(&txn).await?;
    let updated = txn
        .execute_raw(sql(
            "UPDATE replay_recordings
         SET state='interrupted',finished_at=CURRENT_TIMESTAMP,
             origin=CASE WHEN room_id IS NULL THEN jsonb_strip_nulls(jsonb_build_object(
               'owner',COALESCE(player0_user_id,player1_user_id))) ELSE '{}'::jsonb END
         WHERE match_id=$1 AND state IN ('active','retiring') AND result IS NULL
           AND NOT EXISTS (SELECT 1 FROM replays WHERE id=replay_recordings.id)",
            vec![match_id.into()],
        ))
        .await?;
    if updated.rows_affected() != 0 {
        txn.execute_raw(sql(
            "DELETE FROM replay_recording_commits WHERE recording_id IN
             (SELECT id FROM replay_recordings WHERE match_id=$1 AND state='interrupted')",
            vec![match_id.into()],
        ))
        .await?;
    } else if participants.iter().any(Option::is_some) {
        // Resolve legacy participants against the current account table under the privacy lock.
        txn.execute_raw(sql(
            "INSERT INTO replay_recordings
             (id,match_id,origin,player0_user_id,player1_user_id,player0_name,player1_name,state,finished_at)
             SELECT $1,$2,'{}'::jsonb,a.id,b.id,COALESCE(a.display_name,''),COALESCE(b.display_name,''),
                    'interrupted',CURRENT_TIMESTAMP
             FROM (SELECT 1) seed LEFT JOIN users a ON a.id=$3 LEFT JOIN users b ON b.id=$4
             WHERE a.id IS NOT NULL OR b.id IS NOT NULL
             ON CONFLICT (match_id) DO NOTHING",
            vec![Uuid::new_v4().into(), match_id.into(), participants[0].into(), participants[1].into()],
        )).await?;
    }
    txn.commit().await?;
    Ok(())
}

async fn find_recording(
    conn: &impl ConnectionTrait,
    id: Uuid,
    locked: bool,
) -> Result<Option<Recording>, RepoError> {
    let query = if locked {
        "SELECT * FROM replay_recordings WHERE id = $1 FOR UPDATE"
    } else {
        "SELECT * FROM replay_recordings WHERE id = $1"
    };
    conn.query_one_raw(sql(query, vec![id.into()]))
        .await?
        .map(|row| Recording::from_query_result(&row, "").map_err(RepoError::Db))
        .transpose()
}

pub async fn get_commit(
    conn: &impl ConnectionTrait,
    id: Uuid,
) -> Result<Option<Commit>, RepoError> {
    conn.query_one_raw(sql(
        "SELECT * FROM replay_recording_commits WHERE id = $1",
        vec![id.into()],
    ))
    .await?
    .map(|row| Commit::from_query_result(&row, "").map_err(RepoError::Db))
    .transpose()
}

pub async fn prepare(
    conn: &(impl ConnectionTrait + TransactionTrait),
    descriptor: Option<NewRecording>,
    commit: NewCommit,
) -> Result<Commit, RepoError> {
    let frames = commit
        .frames
        .as_array()
        .ok_or_else(|| invalid("recording frames are not an array"))?;
    if commit.expected_version < 0
        || commit.from_seq < 0
        || commit.next_seq < commit.from_seq
        || commit.turn_count < 0
        || frames.len() != (commit.next_seq - commit.from_seq) as usize
        || frames.iter().enumerate().any(|(index, frame)| {
            frame["seq"].as_u64() != Some(commit.from_seq as u64 + index as u64)
        })
    {
        return Err(invalid("invalid recording range"));
    }
    let encoded =
        serde_json::to_vec(&commit.frames).map_err(|_| invalid("invalid recording frames"))?;
    let bytes = if frames.is_empty() {
        0
    } else {
        i64::try_from(encoded.len()).map_err(|_| invalid("recording batch too large"))?
    };
    if bytes > 8 * 1024 * 1024 || frames.len() > 4096 {
        return Err(invalid("recording batch too large"));
    }
    let hash = digest(&commit)?;
    let txn = conn.begin().await?;
    crate::erasure::lock(&txn).await?;
    if let Some(new) = descriptor {
        if new.id != commit.recording_id || new.owners.iter().all(Option::is_none) {
            return Err(invalid("invalid recording ownership"));
        }
        for owner in new.owners.into_iter().flatten() {
            if crate::user::find_by_id(&txn, owner).await?.is_none() {
                return Err(RepoError::NotFound);
            }
        }
        let existing = find_recording(&txn, new.id, false).await?;
        if existing
            .as_ref()
            .is_some_and(|row| row.match_id != new.match_id || row.room_id != new.room_id)
        {
            return Err(invalid("conflicting recording identity"));
        }
        if existing.is_none() {
            let open=txn.query_one_raw(sql("SELECT count(*)::bigint AS count FROM replay_recordings WHERE state IN ('active','retiring','pending')",vec![]))
                .await?.ok_or_else(||invalid("missing recording budget"))?.try_get::<i64>("","count")?;
            if open >= MAX_OPEN_RECORDINGS {
                return Err(invalid("recording admission full"));
            }
        }
        txn.execute_raw(sql(
            "INSERT INTO replay_recordings (id,match_id,origin,player0_user_id,player1_user_id,player0_name,player1_name,room_id) VALUES ($1,$2,$3,$4,$5,$6,$7,$8) ON CONFLICT (id) DO NOTHING",
            vec![new.id.into(),new.match_id.into(),new.origin.into(),new.owners[0].into(),new.owners[1].into(),new.names[0].clone().into(),new.names[1].clone().into(),new.room_id.into()],
        )).await?;
    }
    let recording = find_recording(&txn, commit.recording_id, true)
        .await?
        .ok_or(RepoError::NotFound)?;
    if matches!(recording.state.as_str(), "erased" | "interrupted") {
        return Err(RepoError::NotFound);
    }
    if let Some(existing) = get_commit(&txn, commit.id).await? {
        if existing.recording_id != commit.recording_id
            || existing.payload_hash != hash
            || existing.state == "retired"
            || existing
                .frames
                .as_ref()
                .is_some_and(|value| value != &commit.frames)
        {
            return Err(invalid("conflicting recording attempt"));
        }
        txn.commit().await?;
        return Ok(existing);
    }
    if recording.state != "active"
        || recording.version != commit.expected_version
        || recording.head != commit.parent_id
        || recording.next_seq != commit.from_seq
    {
        return Err(invalid("recording prefix changed"));
    }
    txn.execute_raw(sql(
        "DELETE FROM replay_recording_commits WHERE recording_id=$1 AND state='retired' AND expected_version<$2 AND ticket<=(SELECT retired_through FROM replay_recording_control WHERE id=1)",
        vec![commit.recording_id.into(),recording.version.into()],
    )).await?;
    let counts=txn.query_one_raw(sql(
        "SELECT count(*)::bigint AS total,count(*) FILTER(WHERE recording_id=$1)::bigint AS per_game FROM replay_recording_commits",
        vec![commit.recording_id.into()],
    )).await?.ok_or_else(||invalid("missing recording budget"))?;
    check_commit_capacity(
        counts.try_get("", "total")?,
        counts.try_get("", "per_game")?,
        commit.result.is_some() && commit.expected_version > 0,
    )?;
    let budget = txn.query_one_raw(sql(
        "SELECT COALESCE(sum(payload_bytes),0)::bigint AS bytes FROM replay_recording_commits WHERE frames IS NOT NULL", vec![],
    )).await?.ok_or_else(|| invalid("missing recording budget"))?;
    let pending_bytes: i64 = budget.try_get("", "bytes")?;
    if pending_bytes > MAX_PENDING_BYTES - bytes {
        return Err(invalid("recording backlog full"));
    }
    let replay_budget=txn.query_one_raw(sql(
        "SELECT COALESCE(sum(payload_bytes),0)::bigint AS bytes FROM replay_recording_commits WHERE recording_id=$1 AND frames IS NOT NULL",
        vec![commit.recording_id.into()],
    )).await?.ok_or_else(||invalid("missing recording budget"))?;
    let replay_bytes: i64 = replay_budget.try_get("", "bytes")?;
    if replay_bytes > MAX_REPLAY_BYTES - bytes {
        return Err(invalid("recording replay budget full"));
    }
    let prepared = txn.query_one_raw(sql(
        "SELECT count(*)::bigint AS count FROM replay_recording_commits WHERE recording_id=$1 AND state='prepared'",vec![commit.recording_id.into()],
    )).await?.ok_or_else(|| invalid("missing recording backlog"))?;
    let count: i64 = prepared.try_get("", "count")?;
    if count >= MAX_PREPARED {
        return Err(invalid("recording candidate backlog full"));
    }
    txn.execute_raw(sql(
        "INSERT INTO replay_recording_commits (id,recording_id,expected_version,parent_id,from_seq,next_seq,payload_hash,frames,payload_bytes,result,turn_count,blob_sha256) VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$11,$12)",
        vec![commit.id.into(),commit.recording_id.into(),commit.expected_version.into(),commit.parent_id.into(),commit.from_seq.into(),commit.next_seq.into(),hash.into(),commit.frames.into(),bytes.into(),commit.result.into(),commit.turn_count.into(),commit.blob_sha256.into()],
    )).await?;
    let saved = get_commit(&txn, commit.id)
        .await?
        .ok_or_else(|| invalid("prepared recording disappeared"))?;
    txn.commit().await?;
    Ok(saved)
}

pub async fn confirm(
    conn: &(impl ConnectionTrait + TransactionTrait),
    id: Uuid,
    recording_id: Uuid,
    ticket: i64,
    payload_hash: &str,
) -> Result<Recording, RepoError> {
    let txn = conn.begin().await?;
    crate::erasure::lock(&txn).await?;
    let recording = find_recording(&txn, recording_id, true)
        .await?
        .ok_or(RepoError::NotFound)?;
    if recording.state == "erased" {
        return Err(RepoError::NotFound);
    }
    let candidate = get_commit(&txn, id).await?.ok_or(RepoError::NotFound)?;
    if candidate.recording_id != recording_id
        || candidate.ticket != ticket
        || candidate.payload_hash != payload_hash
        || candidate.state == "retired"
    {
        return Err(invalid("conflicting recording receipt"));
    }
    let next_version = candidate
        .expected_version
        .checked_add(1)
        .ok_or_else(|| invalid("recording version overflow"))?;
    if candidate.state == "confirmed" {
        if recording.version < next_version || recording.next_seq < candidate.next_seq {
            return Err(invalid("confirmed recording prefix regressed"));
        }
        txn.commit().await?;
        return Ok(recording);
    }
    if !matches!(recording.state.as_str(), "active" | "retiring")
        || recording.version != candidate.expected_version
        || recording.head != candidate.parent_id
        || recording.next_seq != candidate.from_seq
    {
        return Err(invalid("recording receipt does not extend the prefix"));
    }
    let payload = NewCommit {
        blob_sha256: candidate.blob_sha256,
        id,
        recording_id,
        expected_version: candidate.expected_version,
        parent_id: candidate.parent_id,
        from_seq: candidate.from_seq,
        next_seq: candidate.next_seq,
        frames: candidate
            .frames
            .ok_or_else(|| invalid("missing captured payload"))?,
        result: candidate.result.clone(),
        turn_count: candidate.turn_count,
    };
    if digest(&payload)? != candidate.payload_hash {
        return Err(invalid("captured payload integrity mismatch"));
    }
    txn.execute_raw(sql(
        "UPDATE replay_recording_commits SET state='confirmed' WHERE id=$1",
        vec![id.into()],
    ))
    .await?;
    txn.execute_raw(sql(
        "UPDATE replay_recordings SET version=$2,head=$3,next_seq=$4,turn_count=$5,result=$6,state=CASE WHEN $6::jsonb IS NULL THEN 'active' ELSE 'pending' END,finished_at=CASE WHEN $6::jsonb IS NULL THEN finished_at ELSE COALESCE(finished_at,CURRENT_TIMESTAMP) END WHERE id=$1",
        vec![recording_id.into(),next_version.into(),id.into(),candidate.next_seq.into(),candidate.turn_count.into(),candidate.result.into()],
    )).await?;
    let saved = find_recording(&txn, recording_id, false)
        .await?
        .ok_or(RepoError::NotFound)?;
    txn.commit().await?;
    Ok(saved)
}

pub(crate) async fn erase_user(conn: &impl ConnectionTrait, user: Uuid) -> Result<(), RepoError> {
    loop {
        let rows = conn.query_all_raw(sql(
            "SELECT * FROM replay_recordings WHERE player0_user_id=$1 OR player1_user_id=$1 OR origin->>'owner'=$2 LIMIT 64 FOR UPDATE",
            vec![user.into(),user.to_string().into()],
        )).await?;
        if rows.is_empty() {
            break;
        }
        for row in rows {
            let row = Recording::from_query_result(&row, "")?;
            let owners = [row.player0_user_id, row.player1_user_id];
            let mut data = json!({"origin": row.origin});
            if crate::erasure::is_local(&data, owners) {
                conn.execute_raw(sql(
                    "DELETE FROM replay_recording_commits WHERE recording_id=$1",
                    vec![row.id.into()],
                ))
                .await?;
                conn.execute_raw(sql(
                    "UPDATE replay_recordings SET room_id=NULL,origin='{}'::jsonb,player0_user_id=NULL,player1_user_id=NULL,player0_name='',player1_name='',player0_deleted=true,player1_deleted=true,version=0,head=NULL,next_seq=0,turn_count=0,result=NULL,state='erased',finished_at=NULL WHERE id=$1",
                    vec![row.id.into()],
                )).await?;
            } else {
                crate::erasure::clear_origin_owner(&mut data);
                let erased = [owners[0] == Some(user), owners[1] == Some(user)];
                for (seat, removed) in erased.into_iter().enumerate() {
                    if removed {
                        crate::erasure::clear_deck_metadata(&mut data, seat)?;
                    }
                }
                conn.execute_raw(sql(
                    "UPDATE replay_recordings SET origin=$2,player0_user_id=CASE WHEN $3 THEN NULL ELSE player0_user_id END,player1_user_id=CASE WHEN $4 THEN NULL ELSE player1_user_id END,player0_name=CASE WHEN $3 THEN '' ELSE player0_name END,player1_name=CASE WHEN $4 THEN '' ELSE player1_name END,player0_deleted=player0_deleted OR $3,player1_deleted=player1_deleted OR $4 WHERE id=$1",
                    vec![row.id.into(),data["origin"].clone().into(),erased[0].into(),erased[1].into()],
                )).await?;
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod capacity_tests {
    use super::*;
    #[test]
    fn metadata_limits_include_closed_backlog_and_have_only_a_finite_finish_reserve() {
        assert!(check_commit_capacity(MAX_OPEN_COMMITS, 0, false).is_err());
        assert!(check_commit_capacity(MAX_OPEN_COMMITS, 0, true).is_ok());
        assert!(
            check_commit_capacity(
                MAX_OPEN_COMMITS + MAX_PREPARED * MAX_OPEN_RECORDINGS,
                0,
                true
            )
            .is_err()
        );
        assert!(check_commit_capacity(0, MAX_RECORDING_COMMITS, false).is_err());
        assert!(check_commit_capacity(0, MAX_RECORDING_COMMITS, true).is_ok());
        assert!(check_commit_capacity(0, MAX_RECORDING_COMMITS + MAX_PREPARED, true).is_err());
    }
}
