//! Bound queued delivery by count and serialized bytes; close instead of dropping state.

use crate::handlers::live::ServerMsg;
use std::sync::{Arc, LazyLock};
use tokio::sync::{Notify, OwnedSemaphorePermit, Semaphore, mpsc, watch};

const MAX_FRAME: usize = 4 * 1024 * 1024;
const SOCKET_BYTES: usize = 8 * 1024 * 1024;
static PROCESS_BYTES: LazyLock<Arc<Semaphore>> =
    LazyLock::new(|| Arc::new(Semaphore::new(64 * 1024 * 1024)));

#[derive(Clone, Copy)]
pub(crate) enum CloseReason {
    Limited,
    Unavailable,
    SlowConsumer,
    AuthRequired,
}
impl CloseReason {
    pub(crate) fn from_status(status: axum::http::StatusCode) -> Self {
        if status == axum::http::StatusCode::TOO_MANY_REQUESTS {
            Self::Limited
        } else {
            Self::Unavailable
        }
    }
    fn reason(self) -> &'static str {
        match self {
            Self::Limited => "rate_limited",
            Self::Unavailable => "protection_unavailable",
            Self::SlowConsumer => "slow_consumer",
            Self::AuthRequired => "unauthorized",
        }
    }
    fn frame(self) -> ServerMsg {
        ServerMsg::Error {
            code: if matches!(self, Self::Limited) {
                live_match::ErrorCode::RateLimited
            } else if matches!(self, Self::AuthRequired) {
                live_match::ErrorCode::Unauthorized
            } else {
                live_match::ErrorCode::ProtectionUnavailable
            },
            message: if matches!(self, Self::Limited) {
                "too many requests"
            } else if matches!(self, Self::AuthRequired) {
                "unauthorized"
            } else {
                "resource_busy"
            }
            .into(),
            violations: vec![],
        }
    }
}

struct Envelope {
    message: ServerMsg,
    _local: OwnedSemaphorePermit,
    _process: OwnedSemaphorePermit,
}

#[derive(Clone)]
pub(crate) struct SocketSender {
    sender: mpsc::Sender<Envelope>,
    shutdown: watch::Sender<Option<CloseReason>>,
    bytes: Arc<Semaphore>,
    process_bytes: Arc<Semaphore>,
    pub(crate) closed: Arc<Notify>,
}

pub(crate) struct SocketReceiver(
    mpsc::Receiver<Envelope>,
    watch::Receiver<Option<CloseReason>>,
);

pub(crate) fn channel() -> (SocketSender, SocketReceiver) {
    channel_with_bytes(PROCESS_BYTES.clone())
}

fn channel_with_bytes(process_bytes: Arc<Semaphore>) -> (SocketSender, SocketReceiver) {
    let (sender, receiver) = mpsc::channel(32);
    let (shutdown, signal) = watch::channel(None);
    (
        SocketSender {
            sender,
            shutdown,
            process_bytes,
            bytes: Arc::new(Semaphore::new(SOCKET_BYTES)),
            closed: Arc::new(Notify::new()),
        },
        SocketReceiver(receiver, signal),
    )
}

struct Counter(usize);
impl std::io::Write for Counter {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        self.0 += bytes.len();
        if self.0 > MAX_FRAME {
            return Err(std::io::Error::other("frame too large"));
        }
        Ok(bytes.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

impl SocketSender {
    pub(crate) fn terminate(&self, reason: CloseReason) {
        self.shutdown.send_if_modified(|current| {
            if current.is_some() {
                return false;
            }
            *current = Some(reason);
            true
        });
        self.closed.notify_one();
    }
    pub(crate) fn terminating(&self) -> bool {
        self.shutdown.borrow().is_some()
    }

    fn envelope(&self, message: ServerMsg) -> Result<Envelope, ()> {
        if self.terminating() {
            return Err(());
        }
        let mut count = Counter(0);
        serde_json::to_writer(&mut count, &message).map_err(|_| ())?;
        let size = count.0.max(1) as u32;
        let local = self
            .bytes
            .clone()
            .try_acquire_many_owned(size)
            .map_err(|_| ())?;
        let process = self
            .process_bytes
            .clone()
            .try_acquire_many_owned(size)
            .map_err(|_| ())?;
        Ok(Envelope {
            message,
            _local: local,
            _process: process,
        })
    }

    pub(crate) fn send(&self, message: ServerMsg) -> Result<(), ()> {
        let result = self
            .envelope(message)
            .and_then(|e| self.sender.try_send(e).map_err(|_| ()));
        if result.is_err() {
            self.terminate(CloseReason::SlowConsumer);
        }
        result
    }

    pub(crate) async fn send_snapshot(&self, message: ServerMsg) -> Result<(), ()> {
        // Only the connection's own synchronization task may wait on its writer.
        let result = async {
            if self.terminating() {
                return Err(());
            }
            let slot = self.sender.reserve().await.map_err(|_| ())?;
            let mut count = Counter(0);
            serde_json::to_writer(&mut count, &message).map_err(|_| ())?;
            let size = count.0.max(1) as u32;
            let local = self
                .bytes
                .clone()
                .acquire_many_owned(size)
                .await
                .map_err(|_| ())?;
            let process = self
                .process_bytes
                .clone()
                .acquire_many_owned(size)
                .await
                .map_err(|_| ())?;
            if self.terminating() {
                return Err(());
            }
            slot.send(Envelope {
                message,
                _local: local,
                _process: process,
            });
            Ok(())
        };
        let result = tokio::time::timeout(std::time::Duration::from_secs(5), result)
            .await
            .unwrap_or(Err(()));
        if result.is_err() {
            self.terminate(CloseReason::SlowConsumer);
        }
        result
    }
}

impl SocketReceiver {
    pub(crate) async fn write_to(
        mut self,
        mut sink: impl futures_util::Sink<axum::extract::ws::Message> + Unpin,
    ) {
        use futures_util::SinkExt;
        loop {
            let envelope = tokio::select! {
                biased;
                changed = self.1.changed() => {
                    if changed.is_err() { break; }
                    let reason = *self.1.borrow_and_update();
                    if let Some(reason) = reason {
                        if let Ok(json) = serde_json::to_string(&reason.frame()) {
                            let _ = tokio::time::timeout(std::time::Duration::from_secs(5), sink.send(axum::extract::ws::Message::Text(json.into()))).await;
                        }
                        let close = axum::extract::ws::Message::Close(Some(axum::extract::ws::CloseFrame { code: if matches!(reason, CloseReason::AuthRequired) { 1008 } else { 1013 }, reason: reason.reason().into() }));
                        let _ = tokio::time::timeout(std::time::Duration::from_millis(100), sink.send(close)).await;
                        break;
                    }
                    continue;
                }
                envelope = self.0.recv() => match envelope { Some(e) => e, None => break },
            };
            let Ok(json) = serde_json::to_string(&envelope.message) else {
                break;
            };
            if !matches!(
                tokio::time::timeout(
                    std::time::Duration::from_secs(5),
                    sink.send(axum::extract::ws::Message::Text(json.into()))
                )
                .await,
                Ok(Ok(()))
            ) {
                break;
            }
        }
    }

    #[cfg(test)]
    pub(crate) async fn recv(&mut self) -> Option<ServerMsg> {
        self.0.recv().await.map(|e| e.message)
    }

    #[cfg(test)]
    pub(crate) fn try_recv(&mut self) -> Result<ServerMsg, mpsc::error::TryRecvError> {
        self.0.try_recv().map(|e| e.message)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn full_queue_closes_only_its_connection_and_releases_bytes() {
        let (sender, mut receiver) = channel();
        let (healthy, mut healthy_receiver) = channel();
        for _ in 0..32 {
            assert!(sender.send(ServerMsg::Pong).is_ok());
        }
        assert!(sender.send(ServerMsg::Pong).is_err());
        tokio::time::timeout(
            std::time::Duration::from_millis(50),
            sender.closed.notified(),
        )
        .await
        .unwrap();
        assert!(healthy.send(ServerMsg::Pong).is_ok());
        assert!(matches!(healthy_receiver.try_recv(), Ok(ServerMsg::Pong)));
        for _ in 0..32 {
            assert!(receiver.try_recv().is_ok());
        }
        assert_eq!(sender.bytes.available_permits(), SOCKET_BYTES);
    }

    #[test]
    fn oversized_frame_cannot_allocate_queue_storage() {
        let (sender, mut receiver) = channel();
        assert!(
            sender
                .send(ServerMsg::Hello {
                    display_name: "x".repeat(MAX_FRAME + 1),
                    room_binding_version: "1".into(),
                    room_id: None
                })
                .is_err()
        );
        assert!(receiver.try_recv().is_err());
        assert_eq!(sender.bytes.available_permits(), SOCKET_BYTES);
    }
    #[tokio::test]
    async fn blocked_writer_exits_and_releases_the_queue() {
        use std::pin::Pin;
        use std::task::{Context, Poll};
        struct Blocked;
        impl futures_util::Sink<axum::extract::ws::Message> for Blocked {
            type Error = ();
            fn poll_ready(self: Pin<&mut Self>, _: &mut Context<'_>) -> Poll<Result<(), ()>> {
                Poll::Pending
            }
            fn start_send(self: Pin<&mut Self>, _: axum::extract::ws::Message) -> Result<(), ()> {
                unreachable!()
            }
            fn poll_flush(self: Pin<&mut Self>, _: &mut Context<'_>) -> Poll<Result<(), ()>> {
                Poll::Pending
            }
            fn poll_close(self: Pin<&mut Self>, _: &mut Context<'_>) -> Poll<Result<(), ()>> {
                Poll::Pending
            }
        }
        let (sender, receiver) = channel();
        sender.send(ServerMsg::Pong).unwrap();
        tokio::time::timeout(
            std::time::Duration::from_secs(6),
            receiver.write_to(Blocked),
        )
        .await
        .unwrap();
        assert!(sender.sender.is_closed());
        assert_eq!(sender.bytes.available_permits(), SOCKET_BYTES);
    }
    fn large_message(size: usize) -> ServerMsg {
        ServerMsg::Hello {
            display_name: "x".repeat(size),
            room_binding_version: "1".into(),
            room_id: None,
        }
    }

    #[test]
    fn legal_frames_exhaust_socket_bytes_before_the_count_limit() {
        let pool = Arc::new(Semaphore::new(64 * 1024 * 1024));
        let (sender, receiver) = channel_with_bytes(pool.clone());
        for _ in 0..2 {
            assert!(sender.send(large_message(3 * 1024 * 1024)).is_ok());
        }
        assert!(sender.send(large_message(3 * 1024 * 1024)).is_err());
        drop(receiver);
        assert_eq!(sender.bytes.available_permits(), SOCKET_BYTES);
        assert_eq!(pool.available_permits(), 64 * 1024 * 1024);
    }

    #[test]
    fn legal_frames_across_sockets_exhaust_and_release_process_bytes() {
        let pool = Arc::new(Semaphore::new(64 * 1024 * 1024));
        let mut receivers = Vec::new();
        for _ in 0..31 {
            let (sender, receiver) = channel_with_bytes(pool.clone());
            assert!(sender.send(large_message(2 * 1024 * 1024)).is_ok());
            receivers.push(receiver);
        }
        let (sender, receiver) = channel_with_bytes(pool.clone());
        assert!(sender.send(large_message(2 * 1024 * 1024)).is_err());
        drop(receivers);
        drop(receiver);
        assert_eq!(pool.available_permits(), 64 * 1024 * 1024);
    }
    #[tokio::test]
    async fn the_first_terminal_reason_survives_later_delivery_failures() {
        let (sender, receiver) = channel();
        sender.terminate(CloseReason::Limited);
        assert!(sender.send(ServerMsg::Pong).is_err());
        let reason = *receiver.1.borrow();
        assert!(matches!(reason, Some(CloseReason::Limited)));
        assert!(matches!(
            reason.unwrap().frame(),
            ServerMsg::Error {
                code: live_match::ErrorCode::RateLimited,
                ..
            }
        ));
        assert_eq!(reason.unwrap().reason(), "rate_limited");
    }
}
