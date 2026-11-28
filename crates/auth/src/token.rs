//! Session JWTs + single-purpose email tokens (verify / password-reset).
//!
//! Purpose tokens are stateless one-time-ish links: each purpose signs with a key DERIVED
//! from `secret ‖ purpose ‖ salt`, where the salt is a value that CHANGES when the action
//! completes (password reset salts with the current `password_hash`, email verification
//! with the current `email`). Completing the action rotates the salt, so every previously
//! issued link for it stops verifying — no token table, no revocation list.
//!
//! The session claims deliberately carry NO `email_verified` flag: it would go stale the
//! moment the user changes their email. Gates that care (PvP,) read the DB.

use jsonwebtoken::{Algorithm, DecodingKey, EncodingKey, Header, Validation, decode, encode};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum TokenError {
    #[error("invalid or expired token")]
    Invalid,
}

/// Signing material, built once from the configured secret and shared (cheap to clone the
/// derived keys is NOT — hold this in app state).
pub struct JwtKeys {
    secret: Vec<u8>,
    enc: EncodingKey,
    dec: DecodingKey,
}

impl JwtKeys {
    pub fn new(secret: &str) -> Self {
        Self {
            secret: secret.as_bytes().to_vec(),
            enc: EncodingKey::from_secret(secret.as_bytes()),
            dec: DecodingKey::from_secret(secret.as_bytes()),
        }
    }
}

/// The session token's claims (HS256). `sub` is the user's uuid; `name` is a display
/// convenience that may go stale after a rename (the client refreshes via `/v1/me`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SessionClaims {
    pub sub: String,
    pub name: String,
    pub exp: u64,
}

/// Issue a session JWT expiring `ttl_secs` from `now_secs` (unix seconds — passed in, not
/// read from the clock, so expiry logic is deterministic under test).
pub fn issue_session(
    keys: &JwtKeys,
    user_id: &str,
    display_name: &str,
    now_secs: u64,
    ttl_secs: u64,
) -> Result<String, TokenError> {
    let claims = SessionClaims {
        sub: user_id.to_string(),
        name: display_name.to_string(),
        exp: now_secs.saturating_add(ttl_secs),
    };
    encode(&Header::new(Algorithm::HS256), &claims, &keys.enc).map_err(|_| TokenError::Invalid)
}

/// Verify a session JWT (signature + expiry against the real clock).
pub fn verify_session(keys: &JwtKeys, token: &str) -> Result<SessionClaims, TokenError> {
    decode::<SessionClaims>(token, &keys.dec, &Validation::new(Algorithm::HS256))
        .map(|d| d.claims)
        .map_err(|_| TokenError::Invalid)
}

/// What a single-purpose token authorizes. The enum (not free strings) makes cross-purpose
/// confusion impossible — a reset token can never pass as a verify token.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Purpose {
    /// Prove ownership of the email on file. Salted with the CURRENT email — changing the
    /// address invalidates older links.
    VerifyEmail,
    /// Authorize setting a new password. Salted with the CURRENT password hash — completing
    /// a reset (or any password change) invalidates every outstanding link.
    ResetPassword,
}

impl Purpose {
    fn tag(self) -> &'static str {
        match self {
            Purpose::VerifyEmail => "verify-email",
            Purpose::ResetPassword => "reset-password",
        }
    }
}

#[derive(Debug, Serialize, Deserialize)]
struct PurposeClaims {
    sub: String,
    exp: u64,
}

/// Key derivation: HS256 over `Sha256(secret ‖ purpose-tag ‖ salt)`. The salt binds the
/// token to a piece of state that rotates when the action lands.
fn derived_secret(keys: &JwtKeys, purpose: Purpose, salt: &str) -> [u8; 32] {
    let mut h = Sha256::new();
    h.update(&keys.secret);
    h.update(purpose.tag().as_bytes());
    h.update(salt.as_bytes());
    h.finalize().into()
}

/// Issue a purpose token for `user_id`, valid `ttl_secs` from `now_secs`.
pub fn issue_purpose_token(
    keys: &JwtKeys,
    purpose: Purpose,
    salt: &str,
    user_id: &str,
    now_secs: u64,
    ttl_secs: u64,
) -> Result<String, TokenError> {
    let claims = PurposeClaims {
        sub: user_id.to_string(),
        exp: now_secs.saturating_add(ttl_secs),
    };
    let key = EncodingKey::from_secret(&derived_secret(keys, purpose, salt));
    encode(&Header::new(Algorithm::HS256), &claims, &key).map_err(|_| TokenError::Invalid)
}

/// Verify a purpose token against the CURRENT salt value; returns the user id. Fails on
/// expiry, bad signature, wrong purpose, or a rotated salt (action already completed).
pub fn verify_purpose_token(
    keys: &JwtKeys,
    purpose: Purpose,
    salt: &str,
    token: &str,
) -> Result<String, TokenError> {
    let key = DecodingKey::from_secret(&derived_secret(keys, purpose, salt));
    decode::<PurposeClaims>(token, &key, &Validation::new(Algorithm::HS256))
        .map(|d| d.claims.sub)
        .map_err(|_| TokenError::Invalid)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn legacy_tokens_keep_their_bytes_and_rejection_boundaries() {
        let fixture: serde_json::Value =
            serde_json::from_str(include_str!("../tests/fixtures/legacy_auth.json")).unwrap();
        let text = |key: &str| fixture[key].as_str().unwrap();
        let keys = JwtKeys::new(text("secret"));
        let session = verify_session(&keys, text("session")).unwrap();
        assert_eq!(session.sub, text("user_id"));
        assert_eq!(session.name, text("display_name"));
        assert_eq!(session.exp, fixture["exp"].as_u64().unwrap());
        assert_eq!(
            issue_session(&keys, &session.sub, &session.name, 0, session.exp).unwrap(),
            text("session")
        );
        assert!(verify_session(&JwtKeys::new("s"), text("short_secret_session")).is_ok());
        for (purpose, salt, field) in [
            (Purpose::VerifyEmail, text("email"), "verify_email"),
            (
                Purpose::ResetPassword,
                fixture["passwords"][0]["phc"].as_str().unwrap(),
                "reset_password",
            ),
        ] {
            let token = text(field);
            assert_eq!(
                verify_purpose_token(&keys, purpose, salt, token).unwrap(),
                session.sub
            );
            assert_eq!(
                issue_purpose_token(&keys, purpose, salt, &session.sub, 0, session.exp).unwrap(),
                token
            );
            assert_eq!(
                verify_purpose_token(&keys, purpose, "rotated salt", token),
                Err(TokenError::Invalid)
            );
            let other = match purpose {
                Purpose::VerifyEmail => Purpose::ResetPassword,
                Purpose::ResetPassword => Purpose::VerifyEmail,
            };
            assert_eq!(
                verify_purpose_token(&keys, other, salt, token),
                Err(TokenError::Invalid)
            );
            assert_eq!(verify_session(&keys, token), Err(TokenError::Invalid));
        }
        assert_eq!(
            verify_session(&JwtKeys::new("different key"), text("session")),
            Err(TokenError::Invalid)
        );
        for field in [
            "expired_session",
            "wrong_algorithm_session",
            "missing_exp_session",
        ] {
            assert_eq!(verify_session(&keys, text(field)), Err(TokenError::Invalid));
        }
        let mut tampered = text("session").as_bytes().to_vec();
        let signature = text("session").rfind('.').unwrap() + 1;
        tampered[signature] = if tampered[signature] == b'A' {
            b'B'
        } else {
            b'A'
        };
        assert_eq!(
            verify_session(&keys, std::str::from_utf8(&tampered).unwrap()),
            Err(TokenError::Invalid)
        );
        assert_eq!(
            verify_purpose_token(
                &keys,
                Purpose::ResetPassword,
                fixture["passwords"][0]["phc"].as_str().unwrap(),
                text("expired_reset")
            ),
            Err(TokenError::Invalid)
        );
    }

    fn now() -> u64 {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0)
    }

    #[test]
    fn session_roundtrip_and_bad_signature() {
        let keys = JwtKeys::new("secret-a");
        let t = issue_session(&keys, "u1", "Tai", now(), 3600).expect("issue");
        let c = verify_session(&keys, &t).expect("verify");
        assert_eq!((c.sub.as_str(), c.name.as_str()), ("u1", "Tai"));
        let other = JwtKeys::new("secret-b");
        assert_eq!(verify_session(&other, &t), Err(TokenError::Invalid));
    }

    #[test]
    fn expired_session_rejected() {
        let keys = JwtKeys::new("s");
        // Issued far in the past with a 1s ttl — already expired (incl. default leeway).
        let t = issue_session(&keys, "u1", "Tai", now().saturating_sub(7200), 1).expect("issue");
        assert_eq!(verify_session(&keys, &t), Err(TokenError::Invalid));
    }

    #[test]
    fn purpose_token_roundtrip_and_salt_rotation_invalidates() {
        let keys = JwtKeys::new("s");
        let t = issue_purpose_token(&keys, Purpose::ResetPassword, "old-hash", "u1", now(), 1800)
            .expect("issue");
        assert_eq!(
            verify_purpose_token(&keys, Purpose::ResetPassword, "old-hash", &t).as_deref(),
            Ok("u1")
        );
        // The password changed → hash (the salt) rotated → every outstanding link dies.
        assert_eq!(
            verify_purpose_token(&keys, Purpose::ResetPassword, "new-hash", &t),
            Err(TokenError::Invalid)
        );
    }

    #[test]
    fn purpose_tokens_do_not_cross() {
        // A reset token must never validate as an email-verify token, even with equal salts.
        let keys = JwtKeys::new("s");
        let t = issue_purpose_token(&keys, Purpose::ResetPassword, "salt", "u1", now(), 1800)
            .expect("issue");
        assert_eq!(
            verify_purpose_token(&keys, Purpose::VerifyEmail, "salt", &t),
            Err(TokenError::Invalid)
        );
    }

    #[test]
    fn purpose_token_is_not_a_session() {
        // Different key derivation — a leaked email link can never act as a login session.
        let keys = JwtKeys::new("s");
        let t = issue_purpose_token(&keys, Purpose::VerifyEmail, "a@b.c", "u1", now(), 1800)
            .expect("issue");
        assert_eq!(verify_session(&keys, &t), Err(TokenError::Invalid));
    }
}
