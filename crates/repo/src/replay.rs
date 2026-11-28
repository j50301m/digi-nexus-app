//! Replay persistence. One finished match → one `replays` row.
//!
//! [`insert`] is called once per finished match (the finish funnel is exactly-once). [`get`] is
//! a public read by id (replays are shareable). [`list_by_participant`] powers "my replays": it
//! is owner-scoped (player0 OR player1 = the member) and returns a lightweight [`ReplaySummary`]
//! via a PARTIAL select — never the heavy `data` blob, so a 50-game list stays cheap.

use chrono::{DateTime, Utc};
use entity::replays;
use sea_orm::{
    ActiveModelTrait, ActiveValue::Set, ConnectionTrait, EntityTrait, FromQueryResult,
    TransactionSession, TransactionTrait,
};
use uuid::Uuid;

use crate::RepoError;

/// The insert payload for a finished match's replay (built by the api finish hook).
pub struct NewReplay {
    pub id: Uuid,
    pub player0_user_id: Option<Uuid>,
    pub player1_user_id: Option<Uuid>,
    pub player0_name: String,
    pub player1_name: String,
    pub player0_deleted: bool,
    pub player1_deleted: bool,
    pub winner: Option<i16>,
    pub result: Option<serde_json::Value>,
    pub turn_count: i32,
    /// The serialized `live_match::Replay`.
    pub data: serde_json::Value,
}

/// One row of the history list — every summary column EXCEPT the `data` blob.
#[derive(Debug, Clone, FromQueryResult)]
pub struct ReplaySummary {
    pub id: Uuid,
    pub match_id: Option<String>,
    pub player0_user_id: Option<Uuid>,
    pub player1_user_id: Option<Uuid>,
    pub player0_name: String,
    pub player1_name: String,
    pub winner: Option<i16>,
    pub result: Option<serde_json::Value>,
    pub turn_count: i32,
    pub player0_deleted: bool,
    pub player1_deleted: bool,
    pub created_at: DateTime<Utc>,
    pub status: String,
}

pub async fn insert(
    conn: &(impl ConnectionTrait + TransactionTrait),
    new: NewReplay,
) -> Result<replays::Model, RepoError> {
    insert_at(conn, new, Utc::now()).await
}

pub async fn insert_at(
    conn: &(impl ConnectionTrait + TransactionTrait),
    mut new: NewReplay,
    created_at: DateTime<Utc>,
) -> Result<replays::Model, RepoError> {
    let txn = conn.begin().await?;
    crate::erasure::lock(&txn).await?;
    let owners = [new.player0_user_id, new.player1_user_id];
    let mut deleted = [new.player0_deleted, new.player1_deleted];
    for (seat, owner) in owners.into_iter().enumerate() {
        if let Some(id) = owner {
            deleted[seat] |= crate::user::find_by_id(&txn, id).await?.is_none();
        }
    }
    if crate::erasure::is_local(&new.data, owners) && deleted.into_iter().any(|v| v) {
        return Err(RepoError::NotFound);
    }
    // An origin can outlive a failed display-name lookup in legacy finish jobs.
    if crate::erasure::is_local(&new.data, owners)
        && let Some(owner) = new.data["origin"]["owner"].as_str()
        && let Ok(id) = Uuid::parse_str(owner)
        && crate::user::find_by_id(&txn, id).await?.is_none()
    {
        return Err(RepoError::NotFound);
    }
    crate::erasure::clear_origin_owner(&mut new.data);
    for (seat, erased) in deleted.into_iter().enumerate() {
        if erased {
            crate::erasure::clear_deck_metadata(&mut new.data, seat)?;
        }
    }
    let row = replays::ActiveModel {
        id: Set(new.id),
        player0_user_id: Set(if deleted[0] {
            None
        } else {
            new.player0_user_id
        }),
        player1_user_id: Set(if deleted[1] {
            None
        } else {
            new.player1_user_id
        }),
        player0_name: Set(if deleted[0] {
            String::new()
        } else {
            new.player0_name
        }),
        player1_name: Set(if deleted[1] {
            String::new()
        } else {
            new.player1_name
        }),
        player0_deleted: Set(deleted[0]),
        player1_deleted: Set(deleted[1]),
        winner: Set(new.winner),
        result: Set(new.result),
        turn_count: Set(new.turn_count),
        data: Set(new.data),
        created_at: Set(created_at),
    }
    .insert(&txn)
    .await?;
    txn.commit().await?;
    Ok(row)
}

/// A single replay by id (public — replays are shareable by link).
pub async fn get(
    conn: &impl ConnectionTrait,
    id: Uuid,
) -> Result<Option<replays::Model>, RepoError> {
    replays::Entity::find_by_id(id)
        .one(conn)
        .await
        .map_err(RepoError::Db)
}

/// The member's replays (either seat), newest first; `before` is an exclusive `created_at`
/// cursor for pagination (return only rows older than it).
pub async fn list_by_participant(
    conn: &impl ConnectionTrait,
    user_id: Uuid,
    limit: u64,
    before: Option<DateTime<Utc>>,
) -> Result<Vec<ReplaySummary>, RepoError> {
    let limit = i64::try_from(limit)
        .map_err(|_| crate::RepoError::InvalidReplay("invalid history limit"))?;
    let query = r"
SELECT * FROM (
 SELECT p.id,p.player0_user_id,p.player1_user_id,p.player0_name,p.player1_name,p.winner,p.result,p.turn_count,
        p.player0_deleted,p.player1_deleted,p.created_at,'ready'::text AS status,r.match_id
 FROM replays p LEFT JOIN replay_recordings r ON r.id=p.id WHERE p.player0_user_id=$1 OR p.player1_user_id=$1
 UNION ALL
 SELECT id,player0_user_id,player1_user_id,player0_name,player1_name,NULL::smallint AS winner,result,turn_count,
        player0_deleted,player1_deleted,finished_at AS created_at,
        CASE WHEN state IN ('pending','interrupted') THEN state ELSE 'unavailable' END AS status,match_id
 FROM replay_recordings r
 WHERE (player0_user_id=$1 OR player1_user_id=$1) AND finished_at IS NOT NULL
   AND (state='interrupted' OR (state IN ('pending','unavailable','ready') AND result IS NOT NULL AND next_seq>0))
   AND NOT EXISTS (SELECT 1 FROM replays p WHERE p.id=r.id)
) history
WHERE $3::timestamptz IS NULL OR created_at<$3
ORDER BY created_at DESC,id DESC LIMIT $2
";
    conn.query_all_raw(sea_orm::Statement::from_sql_and_values(
        sea_orm::DatabaseBackend::Postgres,
        query,
        vec![user_id.into(), limit.into(), before.into()],
    ))
    .await?
    .iter()
    .map(|row| ReplaySummary::from_query_result(row, "").map_err(RepoError::Db))
    .collect()
}
