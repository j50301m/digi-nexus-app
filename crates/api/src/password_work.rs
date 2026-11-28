//! Keep Argon2 off async workers without an unbounded blocking queue.

use std::sync::Arc;
use tokio::sync::Semaphore;

use crate::error::{ApiError, internal};
use crate::rate_limit::busy;

pub(crate) async fn run<T: Send + 'static>(
    slots: &Arc<Semaphore>,
    work: impl FnOnce() -> T + Send + 'static,
) -> Result<T, ApiError> {
    let permit = slots.clone().try_acquire_owned().map_err(|_| busy())?;
    tokio::task::spawn_blocking(move || {
        // Cancellation of the request must not release a still-running CPU slot.
        let _permit = permit;
        work()
    })
    .await
    .map_err(internal)
}

pub(crate) async fn hash(s: &crate::state::AppState, password: &str) -> Result<String, ApiError> {
    let password = password.to_owned();
    run(&s.rate_limiter.passwords, move || {
        auth::hash_password(&password)
    })
    .await?
    .map_err(|e| ApiError(axum::http::StatusCode::BAD_REQUEST, e.to_string()))
}

pub(crate) async fn verify(
    s: &crate::state::AppState,
    stored: Option<String>,
    password: &str,
) -> Result<bool, ApiError> {
    let password = password.to_owned();
    run(&s.rate_limiter.passwords, move || {
        static DUMMY: std::sync::LazyLock<String> = std::sync::LazyLock::new(|| {
            auth::hash_password("dummy-timing-equalizer").expect("valid fixed dummy password")
        });
        auth::verify_password(stored.as_deref().unwrap_or(&DUMMY), &password)
    })
    .await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn cancelled_request_keeps_its_running_password_slot() {
        let slots = Arc::new(Semaphore::new(1));
        let worker_slots = slots.clone();
        let (started, running) = tokio::sync::oneshot::channel();
        let (finish, wait) = std::sync::mpsc::channel();
        let request = tokio::spawn(async move {
            run(&worker_slots, move || {
                started.send(()).unwrap();
                wait.recv().unwrap();
            })
            .await
        });
        running.await.unwrap();
        request.abort();
        let _ = request.await;
        assert_eq!(run(&slots, || ()).await.unwrap_err().1, "resource_busy");
        finish.send(()).unwrap();
        tokio::time::timeout(std::time::Duration::from_secs(2), async {
            while slots.available_permits() == 0 {
                tokio::task::yield_now().await;
            }
        })
        .await
        .unwrap();
        run(&slots, || ()).await.unwrap();
    }
}
