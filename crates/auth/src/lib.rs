//! The auth ALGORITHM layer: password hashing, session JWTs, and single-purpose
//! email tokens. Pure functions over plain values — this crate knows nothing about the
//! database (persistence is `repo`) or HTTP (wiring is `api`), so the whole failure matrix
//! (expiry, bad signature, salt invalidation) is unit-testable with zero infrastructure.

pub mod password;
pub mod token;

pub use password::{PasswordError, hash_password, verify_password};
pub use token::{
    JwtKeys, Purpose, SessionClaims, TokenError, issue_purpose_token, issue_session,
    verify_purpose_token, verify_session,
};
