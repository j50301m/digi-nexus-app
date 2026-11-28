use std::collections::{HashMap, HashSet};
use std::fs::File;
use std::io::Read;
use std::path::PathBuf;

use anyhow::{Context, Result, ensure};
use config::AppConfig;
use live_match::{MatchRecord, MatchStore, RedisRoomStore, RedisStore, Room, RoomPhase, RoomStore};
use repo::recording::Recording;
use uuid::Uuid;

use crate::state::AppState;

pub(crate) struct OwnerLock {
    _file: File,
    path: PathBuf,
    id: Uuid,
    pub(crate) epoch: Uuid,
}

impl OwnerLock {
    pub(crate) fn configured() -> Result<Option<Self>> {
        let Some(path) = std::env::var_os("SERVICE_RECOVERY_LOCK") else {
            return Ok(None);
        };
        Self::acquire(PathBuf::from(path)).map(Some)
    }

    pub(crate) fn acquire(path: PathBuf) -> Result<Self> {
        ensure!(
            path.symlink_metadata()?.is_file(),
            "invalid service owner lock"
        );
        let mut file = File::open(&path)?;
        file.try_lock()
            .context("previous service owner is still running")?;
        let mut id = String::new();
        (&mut file).take(80).read_to_string(&mut id)?;
        let id = Uuid::parse_str(id.trim()).context("invalid service owner identity")?;
        Ok(Self {
            _file: file,
            path,
            id,
            epoch: Uuid::new_v4(),
        })
    }

    pub(crate) fn id(&self) -> Uuid {
        self.id
    }

    pub(crate) fn owns(&self, token: &str) -> bool {
        token.split_once('/').is_some_and(|(owner, nonce)| {
            Uuid::parse_str(owner) == Ok(self.id) && Uuid::parse_str(nonce).is_ok()
        })
    }

    fn quarantined(&self) -> Result<bool> {
        match self.path.with_file_name("pending.json").symlink_metadata() {
            Ok(metadata) => {
                ensure!(metadata.is_file(), "invalid restore quarantine marker");
                Ok(true)
            }
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(false),
            Err(error) => Err(error.into()),
        }
    }
}

pub(crate) async fn restore(cfg: &AppConfig, owner: Option<&OwnerLock>) -> Result<()> {
    let owner = owner.context("restore requires the service owner lock")?;
    ensure!(
        owner.quarantined()?,
        "restore requires a quarantined target"
    );
    let state = AppState::from_config_with_epoch(cfg, Some(owner.epoch)).await?;
    reconcile(cfg, &state, owner, true).await?;
    Ok(())
}

fn participants(room: Option<&Room>, record: Option<&MatchRecord>) -> [Option<Uuid>; 2] {
    if let Some(room) = room {
        room.seats.each_ref().map(|seat| {
            seat.as_ref()
                .and_then(|seat| Uuid::parse_str(&seat.token).ok())
        })
    } else {
        let owner = record
            .and_then(|r| r.origin.owner.as_deref())
            .and_then(|id| Uuid::parse_str(id).ok());
        [owner, owner]
    }
}

fn confirms_board(row: &Recording, record: &MatchRecord, version: u64) -> bool {
    let Some(cursor) = &record.recording else {
        return false;
    };
    let result = row.result.clone().map(serde_json::from_value).transpose();
    cursor.id == row.id
        && cursor.room_id == row.room_id
        && row.head == cursor.head
        && cursor.head.is_some()
        && u64::try_from(row.version) == Ok(version)
        && u32::try_from(row.next_seq) == Ok(record.next_seq)
        && result.is_ok_and(|result| result == record.cont.committed.result)
}

fn same_room_seats(room: &Room, row: &Recording) -> bool {
    row.room_id.as_deref() == Some(&room.id)
        && participants(Some(room), None) == [row.player0_user_id, row.player1_user_id]
}

async fn bound_seats(rooms: &RedisRoomStore, room: &Room) -> Result<bool> {
    for seat in &room.seats {
        let Some(seat) = seat else { return Ok(false) };
        let binding = rooms.presence_binding(&seat.token).await?;
        if binding.room_id.as_deref() != Some(&room.id) || binding.version != seat.binding_version {
            return Ok(false);
        }
    }
    Ok(true)
}

pub(crate) async fn reconcile(
    cfg: &AppConfig,
    state: &AppState,
    owner: &OwnerLock,
    restored: bool,
) -> Result<RedisRoomStore> {
    ensure!(
        owner.quarantined()? == restored,
        "restore quarantine requires operator takeover"
    );
    let url = cfg.redis_url().context("recovery requires Redis")?;
    let store = RedisStore::connect(url).await?;
    let rooms = RedisRoomStore::connect(url).await?;
    store.validate_recording_durability().await?;
    ensure!(
        state.service_epoch == Some(owner.epoch),
        "mismatched service epoch"
    );
    store.start_service_epoch(owner.epoch).await?;
    state
        .ai_work
        .recover_stopped(owner)
        .await
        .map_err(|error| anyhow::anyhow!(error.1))?;

    let all_rooms = rooms.rooms_for_recovery().await?;
    let mut by_match = HashMap::new();
    for room in all_rooms {
        if let Some(id) = &room.match_id {
            ensure!(
                by_match.insert(id.clone(), room).is_none(),
                "duplicate room match binding"
            );
        } else {
            rooms
                .stage_service_recovery(&room, RoomPhase::Interrupted)
                .await?;
        }
    }
    let db = state.uow.db();
    let mut ids: HashSet<_> = store.match_ids_for_recovery().await?.into_iter().collect();
    ids.extend(repo::recording::active_match_ids(db).await?);
    ids.extend(by_match.keys().cloned());
    for id in ids {
        let room = by_match.get(&id);
        let evidence = store.recovery_evidence(&id).await?;
        let mut row = repo::recording::by_match(db, &id).await?;
        let mut receipt_confirmed = evidence
            .as_ref()
            .is_some_and(|saved| saved.receipt.is_none());
        if !restored
            && let Some(saved) = &evidence
            && let Some(receipt) = &saved.receipt
            && let (Some(cursor), Some(current)) = (&saved.record.recording, &row)
            && receipt.match_id == id
            && receipt.recording_id == cursor.id
            && current.id == cursor.id
            && Some(receipt.commit_id) == cursor.head
            && receipt.version == saved.version
            && receipt.next_seq == saved.record.next_seq
            && repo::recording::get_commit(db, receipt.commit_id)
                .await?
                .is_some_and(|commit| {
                    commit.blob_sha256.as_ref() == Some(&saved.blob_sha256)
                        || (commit.blob_sha256.is_none() && commit.result.is_some())
                })
        {
            match repo::recording::confirm(
                db,
                receipt.commit_id,
                receipt.recording_id,
                receipt.ticket,
                &receipt.payload_hash,
            )
            .await
            {
                Ok(confirmed) => {
                    receipt_confirmed = true;
                    row = Some(confirmed);
                }
                Err(repo::RepoError::NotFound | repo::RepoError::InvalidReplay(_)) => {}
                Err(error) => return Err(error.into()),
            }
        }

        let verified = if let (Some(saved), Some(row)) = (&evidence, &row) {
            !restored
                && receipt_confirmed
                && confirms_board(row, &saved.record, saved.version)
                && repo::recording::get_commit(db, row.head.expect("verified head"))
                    .await?
                    .is_some_and(|commit| {
                        commit.recording_id == row.id
                            && commit.state == "confirmed"
                            && commit.blob_sha256.as_ref() == Some(&saved.blob_sha256)
                    })
                && live_match::run_step(
                    &state.registry,
                    live_match::EngineInput::step(
                        saved.record.cont.clone(),
                        live_match::StepOp::Read,
                    ),
                )
                .is_ok()
        } else {
            false
        };
        // The new service provides a complete snapshot in place of the dead connection's delivery.
        if verified
            && row.as_ref().is_some_and(|row| row.result.is_none())
            && let Some(receipt) = evidence.as_ref().and_then(|saved| saved.receipt.as_ref())
        {
            state
                .match_store
                .complete_recording_delivery(&id, receipt.recording_id, receipt.version)
                .await?;
        }
        if row.as_ref().is_some_and(|r| r.result.is_some()) {
            if let Some(room) = room {
                rooms
                    .stage_service_recovery(room, RoomPhase::Finished)
                    .await?;
            }
            // The PostgreSQL outcome is already committed. A stale Redis copy is disposable.
            if !verified {
                store.discard_interrupted(&id).await?;
            } else if let Some(receipt) = evidence.as_ref().and_then(|saved| saved.receipt.as_ref())
            {
                state
                    .match_store
                    .complete_recording_delivery(&id, receipt.recording_id, receipt.version)
                    .await?;
            }
            continue;
        }
        if row.is_none()
            && let Some(saved) = &evidence
            && saved.record.recording.is_none()
            && saved.record.cont.committed.result.is_some()
        {
            let persisted = if let Some(replay_id) = saved
                .record
                .replay_id
                .as_deref()
                .and_then(|id| Uuid::parse_str(id).ok())
            {
                state.uow.replay_repo().get(replay_id).await?.is_some()
            } else {
                false
            };
            if persisted {
                if let Some(room) = room {
                    rooms
                        .stage_service_recovery(room, RoomPhase::Finished)
                        .await?;
                }
                store.discard_interrupted(&id).await?;
                continue;
            }
            if room.is_none() && saved.legacy_version == Some(saved.version) {
                // A legacy replay may already exist without its Redis backlink.
                store.discard_interrupted(&id).await?;
                continue;
            }
        }

        if verified
            && let Some(row) = &row
            && row.state == "active"
        {
            match room {
                Some(room) if same_room_seats(room, row) => {
                    if let Some(winner) = room.pending_winner.filter(|winner| *winner < 2) {
                        state
                            .live
                            .finish_with_winner(room.clone(), winner)
                            .await
                            .map_err(|error| anyhow::anyhow!(error.message))?;
                        continue;
                    }
                    if matches!(room.phase, RoomPhase::InGame | RoomPhase::Recovering)
                        && bound_seats(&rooms, room).await?
                    {
                        store.retain_recovered_match(&id).await?;
                        rooms
                            .stage_service_recovery(room, RoomPhase::Recovering)
                            .await?;
                        continue;
                    }
                }
                None if row.room_id.is_none() && row.player0_user_id.is_some() => {
                    store.retain_recovered_match(&id).await?;
                    continue;
                }
                _ => {}
            }
        }

        if let Some(room) = room {
            rooms
                .stage_service_recovery(room, RoomPhase::Interrupted)
                .await?;
        }
        let record = evidence.as_ref().map(|saved| &saved.record);
        let published_opening = if let Some(row) = &row
            && row.version == 0
            && let Some(receipt) = store.recovery_receipt(&id).await?
            && receipt.match_id == id
            && receipt.recording_id == row.id
            && receipt.version == 1
        {
            repo::recording::get_commit(db, receipt.commit_id)
                .await?
                .is_some_and(|commit| {
                    commit.recording_id == row.id
                        && commit.expected_version == 0
                        && commit.ticket == receipt.ticket
                        && commit.payload_hash == receipt.payload_hash
                        && u32::try_from(commit.next_seq) == Ok(receipt.next_seq)
                        && commit.state == "prepared"
                })
        } else {
            false
        };
        if room.is_some()
            || record.is_some()
            || published_opening
            || row.as_ref().is_some_and(|row| row.version > 0)
        {
            repo::recording::interrupt(db, &id, participants(room, record)).await?;
        }
        store.discard_interrupted(&id).await?;
        if let Some(room) = room {
            rooms.finish_interruption(&room.id).await?;
        }
    }
    // Starting rooms without an attached match still need a terminal room notice.
    expire(state, 0).await?;
    Ok(rooms)
}

pub(crate) async fn expire(state: &AppState, now: u64) -> Result<()> {
    let rooms = state
        .live
        .due_service_interruptions(now)
        .await
        .map_err(|error| anyhow::anyhow!(error.message))?;
    for room in rooms {
        if let Some(id) = &room.match_id {
            repo::recording::interrupt(state.uow.db(), id, participants(Some(&room), None)).await?;
            state.match_store.discard_interrupted(id).await?;
        }
        state
            .live
            .finish_service_interruption(room)
            .await
            .map_err(|error| anyhow::anyhow!(error.message))?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn retained_owner_lock_excludes_a_live_owner_and_scopes_old_tokens() {
        let dir = std::env::temp_dir().join(format!("service-owner-{}", Uuid::new_v4()));
        std::fs::create_dir(&dir).unwrap();
        let path = dir.join("api.lock");
        let owner = Uuid::new_v4();
        std::fs::write(&path, owner.to_string()).unwrap();
        let first = OwnerLock::acquire(path.clone()).unwrap();
        assert!(OwnerLock::acquire(path.clone()).is_err());
        drop(first);
        let replacement = OwnerLock::acquire(path).unwrap();
        assert!(replacement.owns(&format!("{owner}/{}", Uuid::new_v4())));
        assert!(!replacement.owns(&Uuid::new_v4().to_string()));
        assert!(!replacement.owns(&format!("{}/{}", Uuid::new_v4(), Uuid::new_v4())));
        drop(replacement);
        std::fs::remove_dir_all(dir).unwrap();
    }
}
