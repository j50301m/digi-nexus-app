//! Password hashing — argon2id with per-password random salt (PHC string format, so the
//! parameters travel with the hash and can be upgraded later without a migration).

use argon2::Argon2;
use argon2::password_hash::{PasswordHasher, PasswordVerifier, phc::PasswordHash};

#[derive(Debug, thiserror::Error)]
pub enum PasswordError {
    /// The password fails the minimum policy (currently: at least 8 chars).
    #[error("password too short (minimum 8 characters)")]
    TooShort,
    /// Hashing or entropy generation failed.
    #[error("hashing failed")]
    Hash,
}

/// Minimum accepted password length (chars).
pub const MIN_PASSWORD_LEN: usize = 8;

/// Hash a new password (argon2id, default params, random salt). Enforces the length policy
/// here so every call site (register / reset / change) shares one rule.
pub fn hash_password(password: &str) -> Result<String, PasswordError> {
    if password.chars().count() < MIN_PASSWORD_LEN {
        return Err(PasswordError::TooShort);
    }
    Argon2::default()
        .hash_password(password.as_bytes())
        .map(|h| h.to_string())
        .map_err(|_| PasswordError::Hash)
}

/// Verify a stored PHC hash; malformed or unsupported values return false.
pub fn verify_password(stored_hash: &str, password: &str) -> bool {
    let Ok(parsed) = PasswordHash::new(stored_hash) else {
        return false;
    };
    Argon2::default()
        .verify_password(password.as_bytes(), &parsed)
        .is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip_and_reject_wrong_password() {
        let h = hash_password("correct horse").expect("hash");
        assert!(verify_password(&h, "correct horse"));
        assert!(!verify_password(&h, "wrong horse"));
    }

    #[test]
    fn two_hashes_of_the_same_password_differ() {
        // Per-password random salt — equal hashes would leak password reuse.
        let a = hash_password("correct horse").expect("hash");
        let b = hash_password("correct horse").expect("hash");
        assert_ne!(a, b);
        assert!(verify_password(&a, "correct horse") && verify_password(&b, "correct horse"));
    }

    #[test]
    fn short_password_rejected_and_corrupt_hash_verifies_false() {
        assert!(matches!(
            hash_password("short"),
            Err(PasswordError::TooShort)
        ));
        assert!(!verify_password("not-a-phc-hash", "anything"));
    }

    #[test]
    fn legacy_phc_hashes_verify_without_rehashing() {
        let fixture: serde_json::Value =
            serde_json::from_str(include_str!("../tests/fixtures/legacy_auth.json")).unwrap();
        let hashes = fixture["passwords"].as_array().unwrap();
        assert_eq!(hashes.len(), 4);
        for row in hashes {
            let hash = row["phc"].as_str().unwrap();
            assert!(verify_password(hash, row["password"].as_str().unwrap()));
            assert!(!verify_password(hash, "wrong legacy password"));
        }
    }

    #[test]
    fn new_hashes_keep_the_existing_policy() {
        let password = "八個繁體中文字密碼";
        let text = hash_password(password).unwrap();
        assert!(text.starts_with("$argon2id$v=19$m=19456,t=2,p=1$"));
        let fields: Vec<_> = text.split('$').collect();
        assert_eq!(fields.len(), 6);
        assert_eq!(fields[4].len(), 22);
        assert_eq!(fields[5].len(), 43);
        assert!(verify_password(&text, password));
        assert!(matches!(
            hash_password("字".repeat(7).as_str()),
            Err(PasswordError::TooShort)
        ));
        assert!(hash_password("字".repeat(8).as_str()).is_ok());
    }

    #[test]
    fn corrupt_phc_costs_are_rejected_without_panicking() {
        let fixture: serde_json::Value =
            serde_json::from_str(include_str!("../tests/fixtures/legacy_auth.json")).unwrap();
        let hash = fixture["passwords"][0]["phc"].as_str().unwrap();
        for params in [
            "m=19456,t=2,p=4294967295",
            "m=19456,t=2,p=536870912",
            "m=19456,t=2,p=0",
            "m=1,t=2,p=1",
            "m=19456,t=0,p=1",
        ] {
            let corrupt = hash.replace("m=19456,t=2,p=1", params);
            assert!(!verify_password(&corrupt, "anything"));
        }
    }
}
