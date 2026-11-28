use crate::{error::ApiError, state::AppState};
use anyhow::{Result, ensure};
use axum::{Json, extract::State, http::StatusCode};
use serde::Deserialize;
use std::time::Duration;

pub(crate) struct Turnstile {
    pub site_key: String,
    secret: String,
    hostname: String,
    endpoint: String,
    client: reqwest::Client,
}

#[derive(Deserialize)]
struct Verification {
    success: bool,
    #[serde(default)]
    hostname: String,
    #[serde(default)]
    action: String,
    #[serde(default)]
    challenge_ts: String,
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) enum VerificationError {
    Invalid,
    Unavailable,
}
impl From<VerificationError> for ApiError {
    fn from(error: VerificationError) -> Self {
        match error {
            VerificationError::Invalid => {
                ApiError(StatusCode::BAD_REQUEST, "verification_failed".into())
            }
            VerificationError::Unavailable => ApiError(
                StatusCode::SERVICE_UNAVAILABLE,
                "verification_unavailable".into(),
            ),
        }
    }
}

impl Turnstile {
    pub fn from_config(cfg: &config::AppConfig, hostname: String) -> Result<Self> {
        if cfg.app_env == "production" {
            ensure!(
                ![
                    "1x00000000000000000000AA",
                    "2x00000000000000000000AB",
                    "1x00000000000000000000BB",
                    "2x00000000000000000000BB",
                    "3x00000000000000000000FF"
                ]
                .contains(&cfg.turnstile_site_key.as_str()),
                "Turnstile test site keys are forbidden in production"
            );
            ensure!(
                ![
                    "1x0000000000000000000000000000000AA",
                    "2x0000000000000000000000000000000AA",
                    "3x0000000000000000000000000000000AA"
                ]
                .contains(&cfg.turnstile_secret_key.as_str()),
                "Turnstile test secret keys are forbidden in production"
            );
        }
        let mut tls = rustls::ClientConfig::builder_with_provider(std::sync::Arc::new(
            rustls::crypto::ring::default_provider(),
        ))
        .with_safe_default_protocol_versions()
        .map_err(|_| anyhow::anyhow!("configuring verification TLS"))?
        .with_root_certificates(rustls::RootCertStore {
            roots: webpki_roots::TLS_SERVER_ROOTS.to_vec(),
        })
        .with_no_client_auth();
        tls.alpn_protocols = vec![b"h2".to_vec(), b"http/1.1".to_vec()];
        Ok(Self {
            site_key: cfg.turnstile_site_key.clone(),
            secret: cfg.turnstile_secret_key.clone(),
            hostname,
            endpoint: "https://challenges.cloudflare.com/turnstile/v0/siteverify".into(),
            client: reqwest::Client::builder()
                .tls_backend_preconfigured(tls)
                .connect_timeout(Duration::from_secs(2))
                .timeout(Duration::from_secs(5))
                .redirect(reqwest::redirect::Policy::none())
                .build()
                .map_err(|_| anyhow::anyhow!("building verification client"))?,
        })
    }

    pub async fn verify(&self, token: Option<&str>) -> Result<(), VerificationError> {
        if self.site_key.is_empty() {
            return Ok(());
        }
        let token = token
            .filter(|token| !token.trim().is_empty() && token.len() <= 2048)
            .ok_or(VerificationError::Invalid)?;
        let mut response = self
            .client
            .post(&self.endpoint)
            .header("content-type", "application/json")
            .body(serde_json::json!({"secret": self.secret, "response": token}).to_string())
            .send()
            .await
            .map_err(|_| VerificationError::Unavailable)?;
        if !response.status().is_success() {
            return Err(VerificationError::Unavailable);
        }
        let mut body = Vec::new();
        while let Some(chunk) = response
            .chunk()
            .await
            .map_err(|_| VerificationError::Unavailable)?
        {
            if body.len() + chunk.len() > 16 * 1024 {
                return Err(VerificationError::Unavailable);
            }
            body.extend_from_slice(&chunk);
        }
        let verified: Verification =
            serde_json::from_slice(&body).map_err(|_| VerificationError::Unavailable)?;
        self.validate(verified, chrono::Utc::now())
    }

    fn validate(
        &self,
        verified: Verification,
        now: chrono::DateTime<chrono::Utc>,
    ) -> Result<(), VerificationError> {
        let age = chrono::DateTime::parse_from_rfc3339(&verified.challenge_ts)
            .ok()
            .map(|created| now.signed_duration_since(created).num_seconds());
        if verified.success
            && verified.hostname == self.hostname
            && verified.action == "register"
            && age.is_some_and(|seconds| (0..=300).contains(&seconds))
        {
            Ok(())
        } else {
            Err(VerificationError::Invalid)
        }
    }
}

pub(crate) async fn public_config(State(state): State<AppState>) -> Json<serde_json::Value> {
    Json(serde_json::json!({"turnstile_site_key": state.turnstile.site_key}))
}

#[cfg(test)]
mod tests {
    use super::*;
    fn verifier() -> Turnstile {
        let mut cfg = config::AppConfig::init();
        cfg.app_env = "development".into();
        cfg.turnstile_site_key = "public-test-site".into();
        cfg.turnstile_secret_key = "private-test-secret".into();
        Turnstile::from_config(&cfg, "game.example.com".into()).unwrap()
    }
    #[test]
    fn successful_verification_requires_site_action_and_fresh_timestamp() {
        let verifier = verifier();
        let now = chrono::Utc::now();
        for case in [
            "valid",
            "hostname",
            "action",
            "expired",
            "future",
            "invalid",
            "timestamp",
        ] {
            let mut response = Verification {
                success: true,
                hostname: "game.example.com".into(),
                action: "register".into(),
                challenge_ts: now.to_rfc3339(),
            };
            match case {
                "hostname" => response.hostname = "attacker.example.com".into(),
                "action" => response.action = "login".into(),
                "expired" => {
                    response.challenge_ts = (now - chrono::Duration::seconds(301)).to_rfc3339()
                }
                "future" => {
                    response.challenge_ts = (now + chrono::Duration::seconds(5)).to_rfc3339()
                }
                "invalid" => response.success = false,
                "timestamp" => response.challenge_ts.clear(),
                _ => {}
            }
            assert_eq!(
                verifier.validate(response, now).is_ok(),
                case == "valid",
                "{case}"
            );
        }
    }
    #[tokio::test]
    async fn missing_or_oversized_token_is_rejected_without_network() {
        let mut verifier = verifier();
        verifier.endpoint = "http://127.0.0.1:9".into();
        for token in [None, Some(""), Some(" "), Some("x".repeat(2049).as_str())] {
            assert_eq!(
                verifier.verify(token).await,
                Err(VerificationError::Invalid)
            );
        }
        assert_eq!(
            verifier.verify(Some("opaque-token")).await,
            Err(VerificationError::Unavailable)
        );
    }
}

#[cfg(test)]
mod transport_tests {
    use super::*;
    use axum::{Router, routing::post};
    use std::sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    };

    #[tokio::test]
    async fn validates_once_and_rejects_reuse_or_unavailable_verifier() {
        let calls = Arc::new(AtomicUsize::new(0));
        let count = calls.clone();
        let app = Router::new().route("/verify", post(move |Json(body): Json<serde_json::Value>| {
            let count = count.clone();
            async move {
                assert_eq!(body["secret"], "private-test-secret");
                assert_eq!(body["response"], "opaque-token");
                let number = count.fetch_add(1, Ordering::SeqCst);
                Json(if number == 0 {
                    serde_json::json!({"success":true,"hostname":"game.example.com","action":"register","challenge_ts":chrono::Utc::now().to_rfc3339()})
                } else { serde_json::json!({"success":false,"error-codes":["timeout-or-duplicate"]}) })
            }
        }));
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap();
        let server = tokio::spawn(async move {
            axum::serve(listener, app).await.unwrap();
        });
        let mut cfg = config::AppConfig::init();
        cfg.app_env = "development".into();
        cfg.turnstile_site_key = "public-site".into();
        cfg.turnstile_secret_key = "private-test-secret".into();
        let mut verifier = Turnstile::from_config(&cfg, "game.example.com".into()).unwrap();
        verifier.endpoint = format!("http://{address}/verify");
        assert_eq!(verifier.verify(None).await, Err(VerificationError::Invalid));
        assert_eq!(calls.load(Ordering::SeqCst), 0);
        assert_eq!(verifier.verify(Some("opaque-token")).await, Ok(()));
        assert_eq!(
            verifier.verify(Some("opaque-token")).await,
            Err(VerificationError::Invalid)
        );
        assert_eq!(calls.load(Ordering::SeqCst), 2);
        verifier.endpoint = format!("http://{address}/missing");
        assert_eq!(
            verifier.verify(Some("opaque-token")).await,
            Err(VerificationError::Unavailable)
        );
        server.abort();
    }
}
