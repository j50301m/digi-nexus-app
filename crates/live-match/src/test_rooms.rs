//! Room storage with controllable await points for connection lifecycle tests.

use crate::StoreError;
use crate::room::*;
use engine_core::Pid;
use std::sync::atomic::{AtomicU8, Ordering};
use tokio::sync::Notify;

#[derive(Clone, Copy, Debug)]
#[repr(u8)]
pub enum SocketPause {
    Presence = 1,
    Disconnect = 2,
}

#[derive(Default)]
pub struct PausedRoomStore {
    inner: MemRoomStore,
    pause: AtomicU8,
    entered: Notify,
    release: Notify,
}
impl PausedRoomStore {
    pub fn arm(&self, point: SocketPause) {
        self.pause.store(point as u8, Ordering::SeqCst);
    }
    pub async fn wait_paused(&self) {
        self.entered.notified().await;
    }
    pub fn resume(&self) {
        self.release.notify_one();
    }
    async fn pause_at(&self, point: SocketPause) {
        if self
            .pause
            .compare_exchange(point as u8, 0, Ordering::SeqCst, Ordering::SeqCst)
            .is_ok()
        {
            self.entered.notify_one();
            self.release.notified().await;
        }
    }
}

#[async_trait::async_trait]
impl RoomStore for PausedRoomStore {
    async fn create_room(
        &self,
        host_token: &str,
        host_name: &str,
        name: &str,
        password: Option<&str>,
    ) -> Result<Room, StoreError> {
        self.inner
            .create_room(host_token, host_name, name, password)
            .await
    }
    async fn get_room(&self, id: &str) -> Result<Option<Room>, StoreError> {
        self.inner.get_room(id).await
    }
    async fn join_room(
        &self,
        id: &str,
        guest_token: &str,
        guest_name: &str,
        password: Option<&str>,
    ) -> Result<Option<Room>, StoreError> {
        self.inner
            .join_room(id, guest_token, guest_name, password)
            .await
    }
    async fn set_room_password(
        &self,
        id: &str,
        host_token: &str,
        password: Option<&str>,
    ) -> Result<Option<Room>, StoreError> {
        self.inner.set_room_password(id, host_token, password).await
    }
    async fn set_deck(
        &self,
        id: &str,
        seat: Pid,
        deck_code: Option<String>,
    ) -> Result<Option<Room>, StoreError> {
        self.inner.set_deck(id, seat, deck_code).await
    }
    async fn set_ready(
        &self,
        id: &str,
        seat: Pid,
        ready: bool,
    ) -> Result<Option<ReadyOutcome>, StoreError> {
        self.inner.set_ready(id, seat, ready).await
    }
    async fn close_room(&self, id: &str) -> Result<Option<Room>, StoreError> {
        self.inner.close_room(id).await
    }
    async fn reopen_selecting(&self, id: &str) -> Result<Option<Room>, StoreError> {
        self.inner.reopen_selecting(id).await
    }
    async fn mark_in_game(&self, id: &str, match_id: &str) -> Result<Option<Room>, StoreError> {
        self.inner.mark_in_game(id, match_id).await
    }
    async fn mark_finished(&self, id: &str) -> Result<Option<Room>, StoreError> {
        self.inner.mark_finished(id).await
    }
    async fn count_in_game(&self) -> Result<u64, StoreError> {
        self.inner.count_in_game().await
    }
    async fn list_open_page(
        &self,
        q: Option<&str>,
        offset: usize,
        limit: usize,
    ) -> Result<(Vec<Room>, usize), StoreError> {
        self.inner.list_open_page(q, offset, limit).await
    }
    async fn bind_presence(
        &self,
        token: &str,
        room_id: &str,
        version: u64,
    ) -> Result<(), StoreError> {
        self.inner.bind_presence(token, room_id, version).await
    }
    async fn presence_binding(&self, token: &str) -> Result<PresenceBinding, StoreError> {
        self.pause_at(SocketPause::Presence).await;
        self.inner.presence_binding(token).await
    }
    async fn clear_presence(&self, token: &str, room_id: &str) -> Result<(), StoreError> {
        self.inner.clear_presence(token, room_id).await
    }
    async fn mark_disconnected(
        &self,
        id: &str,
        seat: Pid,
        deadline_ms: u64,
    ) -> Result<Option<Room>, StoreError> {
        self.pause_at(SocketPause::Disconnect).await;
        self.inner.mark_disconnected(id, seat, deadline_ms).await
    }
    async fn clear_disconnected(&self, id: &str, seat: Pid) -> Result<Option<Room>, StoreError> {
        self.inner.clear_disconnected(id, seat).await
    }
    async fn claim_due_forfeits(&self, now_ms: u64) -> Result<Vec<(Room, Pid)>, StoreError> {
        self.inner.claim_due_forfeits(now_ms).await
    }
}
