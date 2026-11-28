//! Centralized backend configuration, loaded once from env / `.env`.
//!
//! Uses `cfgloader_rs` (`#[derive(FromEnv)]`) so every environment variable is
//! declared in one place with a default and a parsed type — no scattered
//! `std::env::var`. DigiNexus binaries share this configuration.

use cfgloader_rs::*;
use std::path::PathBuf;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum JournalDurability {
    Filesystem,
    ObjectMount,
}

impl std::str::FromStr for JournalDurability {
    type Err = std::io::Error;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "filesystem" => Ok(Self::Filesystem),
            "object-mount" => Ok(Self::ObjectMount),
            _ => Err(std::io::Error::new(
                std::io::ErrorKind::InvalidInput,
                "expected filesystem or object-mount",
            )),
        }
    }
}

/// Backend configuration. Fields are read from env vars (overriding `.env`),
/// each with a development-friendly default.
#[derive(FromEnv, Clone)]
pub struct AppConfig {
    /// development or production.
    #[env("APP_ENV", default = "development")]
    pub app_env: String,

    /// Exact reverse-proxy peer IPs; forwarded headers from other peers are ignored.
    #[env("TRUSTED_PROXY_IPS", default = "")]
    pub trusted_proxy_ips: String,

    #[env("TURNSTILE_SITE_KEY", default = "")]
    pub turnstile_site_key: String,

    #[env("TURNSTILE_SECRET_KEY", default = "")]
    pub turnstile_secret_key: String,

    /// Postgres connection URL.
    #[env(
        "DATABASE_URL",
        default = "postgres://digimon:digimon@localhost:5434/digimon"
    )]
    pub database_url: String,

    /// Meilisearch base URL.
    #[env("MEILI_URL", default = "http://localhost:7700")]
    pub meili_url: String,

    /// Meilisearch master key (empty = no key).
    #[env("MEILI_MASTER_KEY", default = "digimon_dev_key")]
    pub meili_master_key: String,

    /// Directory where card images are stored / served from.
    #[env("STORAGE_DIR", default = "./storage")]
    pub storage_dir: String,

    /// Optional journal override; empty follows STORAGE_DIR.
    #[env("ACCOUNT_ERASURE_JOURNAL_DIR", default = "")]
    pub erasure_journal_dir: String,

    /// Publication guarantees supplied by the journal filesystem.
    #[env("ACCOUNT_ERASURE_JOURNAL_DURABILITY", default = "filesystem")]
    pub erasure_journal_durability: JournalDurability,

    /// `api` server bind address.
    #[env("API_ADDR", default = "0.0.0.0:8080")]
    pub api_addr: String,

    /// OTLP endpoint for telemetry export, e.g. `http://localhost:4317`
    /// (the docker-compose `otel-lgtm` container). EMPTY = telemetry export is OFF —
    /// stdout logging only, zero overhead, so tests and collector-less runs stay silent.
    #[env("OTEL_EXPORTER_OTLP_ENDPOINT", default = "")]
    pub otel_endpoint: String,

    /// JWT signing secret for member sessions. The default is a DEV-ONLY value
    /// (api logs a warning when it is in use) — production deployments must override it.
    #[env("JWT_SECRET", default = "digimon_dev_jwt_secret")]
    pub jwt_secret: String,

    /// SMTP endpoint for auth mail (verification / password reset), e.g.
    /// `smtp://localhost:1025` (plain, the docker-compose Mailpit) or
    /// `smtps://user:pass@smtp.example.com:465` (TLS). EMPTY = mail sending is a no-op
    /// (logged) — dev keeps working without any mail infra.
    #[env("SMTP_URL", default = "")]
    pub smtp_url: String,

    /// Maximum simultaneous SMTP deliveries.
    #[env("SMTP_MAX_IN_FLIGHT", default = "4")]
    pub smtp_max_in_flight: usize,

    /// From address on auth mail.
    #[env("SMTP_FROM", default = "DigiNexus <noreply@dtcg.local>")]
    pub smtp_from: String,

    /// Public base URL of the FRONTEND, used to build email links (verify / reset pages).
    #[env("APP_BASE_URL", default = "http://localhost:5173")]
    pub app_base_url: String,

    /// Shared and per-instance AI execution ceilings.
    #[env("AI_MAX_IN_FLIGHT", default = "2")]
    pub ai_max_in_flight: usize,
    #[env("AI_MAX_PER_INSTANCE", default = "1")]
    pub ai_max_per_instance: usize,

    /// Redis connection URL. REQUIRED: match/room state, the live event bus and the card-display
    /// cache all live in Redis, and there is deliberately no in-memory mode — a silent local
    /// fallback would make a multi-pod deployment look healthy while every pod kept its own
    /// divergent state. Unset ⇒ the server refuses to start (see `AppState::from_config`).
    #[env("REDIS_URL", default = "")]
    pub redis_url: String,
}

impl AppConfig {
    /// Load from `.env` (if present) + environment variables (env wins),
    /// falling back to the field defaults. Panics on a malformed value — a
    /// startup misconfiguration should fail loudly.
    pub fn init() -> Self {
        Self::load(std::path::Path::new(".env"))
            .unwrap_or_else(|_| panic!("invalid environment configuration; check variable formats"))
    }

    pub fn erasure_journal_path(&self) -> PathBuf {
        if self.erasure_journal_dir.is_empty() {
            PathBuf::from(&self.storage_dir).join("account-erasures")
        } else {
            PathBuf::from(&self.erasure_journal_dir)
        }
    }

    /// Meilisearch master key as `Some(&str)`, or `None` when unset.
    pub fn meili_key(&self) -> Option<&str> {
        if self.meili_master_key.is_empty() {
            None
        } else {
            Some(&self.meili_master_key)
        }
    }

    /// OTLP endpoint as `Some(&str)`, or `None` when telemetry export is off.
    pub fn otel_endpoint(&self) -> Option<&str> {
        if self.otel_endpoint.is_empty() {
            None
        } else {
            Some(&self.otel_endpoint)
        }
    }

    /// Redis URL as `Some(&str)`, or `None` when unset — callers must treat `None` as fatal.
    pub fn redis_url(&self) -> Option<&str> {
        if self.redis_url.is_empty() {
            None
        } else {
            Some(&self.redis_url)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn config(storage: &str, journal: &str) -> AppConfig {
        AppConfig {
            app_env: "development".into(),
            trusted_proxy_ips: String::new(),
            turnstile_site_key: String::new(),
            turnstile_secret_key: String::new(),
            database_url: String::new(),
            meili_url: String::new(),
            meili_master_key: String::new(),
            storage_dir: storage.into(),
            erasure_journal_dir: journal.into(),
            erasure_journal_durability: JournalDurability::Filesystem,
            api_addr: String::new(),
            otel_endpoint: String::new(),
            jwt_secret: String::new(),
            smtp_url: String::new(),
            smtp_max_in_flight: 4,
            smtp_from: String::new(),
            app_base_url: String::new(),
            redis_url: String::new(),
            ai_max_in_flight: 2,
            ai_max_per_instance: 1,
        }
    }

    #[test]
    fn erasure_journal_follows_storage_and_preserves_explicit_overrides() {
        assert_eq!(
            config("./storage", "").erasure_journal_path(),
            PathBuf::from("./storage/account-erasures")
        );
        assert_eq!(
            config("/mounted/private storage", "").erasure_journal_path(),
            PathBuf::from("/mounted/private storage/account-erasures")
        );
        for path in ["./.account-erasures", "/separate/private-journal"] {
            assert_eq!(
                config("/mounted", path).erasure_journal_path(),
                PathBuf::from(path)
            );
        }
    }

    #[test]
    fn journal_durability_rejects_unknown_or_misspelled_contracts() {
        assert_eq!(
            "filesystem".parse::<JournalDurability>().unwrap(),
            JournalDurability::Filesystem
        );
        assert_eq!(
            "object-mount".parse::<JournalDurability>().unwrap(),
            JournalDurability::ObjectMount
        );
        assert!("object_mount".parse::<JournalDurability>().is_err());
        assert!("".parse::<JournalDurability>().is_err());
    }
}
