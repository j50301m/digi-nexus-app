use anyhow::{Result, ensure};
use axum::extract::{ConnectInfo, Request, State};
use axum::http::{HeaderValue, StatusCode, header};
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};
use config::AppConfig;
use std::net::{IpAddr, SocketAddr};

#[derive(Clone)]
pub(crate) struct RequestPolicy {
    pub production: bool,
    pub origin: HeaderValue,
    pub hostname: String,
    pub(crate) site_status_enabled: bool,
    trusted_proxies: Vec<IpAddr>,
}

impl RequestPolicy {
    pub fn from_config(cfg: &AppConfig) -> Result<Self> {
        ensure!(
            matches!(cfg.app_env.as_str(), "development" | "production"),
            "APP_ENV must be development or production"
        );
        let production = cfg.app_env == "production";
        let base = reqwest::Url::parse(&cfg.app_base_url)
            .map_err(|_| anyhow::anyhow!("APP_BASE_URL is invalid"))?;
        ensure!(
            matches!(base.scheme(), "http" | "https")
                && base.host_str().is_some()
                && base.username().is_empty()
                && base.password().is_none()
                && base.query().is_none()
                && base.fragment().is_none()
                && base.path() == "/",
            "APP_BASE_URL must be an HTTP origin without credentials, path, query or fragment"
        );
        let hostname = base.host_str().unwrap().to_string();
        if production {
            ensure!(
                base.scheme() == "https",
                "APP_BASE_URL must use HTTPS in production"
            );
            ensure!(
                cfg.jwt_secret.len() >= 32
                    && cfg.jwt_secret.trim() == cfg.jwt_secret
                    && cfg
                        .jwt_secret
                        .bytes()
                        .any(|b| b != cfg.jwt_secret.as_bytes()[0]),
                "JWT_SECRET must be a private random secret of at least 32 bytes"
            );
            ensure!(
                !cfg.smtp_url.is_empty(),
                "SMTP_URL is required in production"
            );
            ensure!(
                cfg.smtp_url.starts_with("smtps://"),
                "SMTP_URL must use smtps:// in production"
            );
            ensure!(
                !cfg.turnstile_site_key.trim().is_empty()
                    && !cfg.turnstile_secret_key.trim().is_empty(),
                "TURNSTILE_SITE_KEY and TURNSTILE_SECRET_KEY are required in production"
            );
            ensure!(
                cfg.meili_master_key.len() >= 16 && cfg.meili_master_key != "digimon_dev_key",
                "MEILI_MASTER_KEY must be a private key in production"
            );
            let meili = reqwest::Url::parse(&cfg.meili_url)
                .map_err(|_| anyhow::anyhow!("MEILI_URL is invalid"))?;
            ensure!(
                matches!(meili.scheme(), "http" | "https")
                    && meili.host_str().is_some()
                    && meili.username().is_empty()
                    && meili.password().is_none()
                    && meili.query().is_none()
                    && meili.fragment().is_none()
                    && meili.path() == "/",
                "MEILI_URL must be an HTTP origin; use MEILI_MASTER_KEY for credentials"
            );
            for (name, raw, schemes, default_password) in [
                (
                    "DATABASE_URL",
                    &cfg.database_url,
                    &["postgres", "postgresql"][..],
                    "digimon",
                ),
                ("REDIS_URL", &cfg.redis_url, &["redis", "rediss"][..], ""),
            ] {
                let url =
                    reqwest::Url::parse(raw).map_err(|_| anyhow::anyhow!("{name} is invalid"))?;
                ensure!(
                    schemes.contains(&url.scheme())
                        && url.host_str().is_some()
                        && url.password().is_some_and(
                            |password| !password.is_empty() && password != default_password
                        ),
                    "{name} requires a valid endpoint and private password in production"
                );
            }
        }
        ensure!(
            cfg.turnstile_site_key.is_empty() == cfg.turnstile_secret_key.is_empty(),
            "Turnstile requires both site and secret keys"
        );
        let trusted_proxies = cfg
            .trusted_proxy_ips
            .split(',')
            .filter(|part| !part.trim().is_empty())
            .map(|part| {
                part.trim().parse::<IpAddr>().map_err(|_| {
                    anyhow::anyhow!("TRUSTED_PROXY_IPS must contain exact IP addresses")
                })
            })
            .collect::<Result<Vec<_>>>()?;
        Ok(Self {
            production,
            origin: HeaderValue::from_str(&base.origin().ascii_serialization())
                .map_err(|_| anyhow::anyhow!("APP_BASE_URL is not a valid origin"))?,
            hostname,
            site_status_enabled: cfg.otel_endpoint().is_some(),
            trusted_proxies,
        })
    }

    fn client_address(
        &self,
        peer: SocketAddr,
        forwarded: Option<&HeaderValue>,
    ) -> Result<SocketAddr, StatusCode> {
        if !self.trusted_proxies.contains(&peer.ip()) {
            return Ok(peer);
        }
        let Some(value) = forwarded else {
            return Ok(peer);
        };
        let ip = value
            .to_str()
            .ok()
            .and_then(|value| value.parse::<IpAddr>().ok())
            .ok_or(StatusCode::BAD_REQUEST)?;
        Ok(SocketAddr::new(ip, peer.port()))
    }
}

pub(crate) async fn request_boundary(
    State(state): State<crate::state::AppState>,
    mut request: Request,
    next: Next,
) -> Response {
    if state.request_policy.production
        && request.uri().path() == "/v1/ws"
        && request
            .headers()
            .get(header::ORIGIN)
            .is_some_and(|origin| origin != state.request_policy.origin)
    {
        return StatusCode::FORBIDDEN.into_response();
    }
    if let Some(ConnectInfo(peer)) = request
        .extensions()
        .get::<ConnectInfo<SocketAddr>>()
        .copied()
    {
        if state.request_policy.production
            && request.uri().path() == "/v1/site/visit"
            && state.request_policy.trusted_proxies.contains(&peer.ip())
            && let Some(region) = request
                .headers()
                .get("cf-ipcountry")
                .and_then(|value| value.to_str().ok())
                .and_then(crate::website_status::VisitorRegion::from_edge)
        {
            request.extensions_mut().insert(region);
        }
        match state
            .request_policy
            .client_address(peer, request.headers().get("x-forwarded-for"))
        {
            Ok(address) => {
                request.extensions_mut().insert(ConnectInfo(address));
            }
            Err(status) => return status.into_response(),
        }
    }
    next.run(request).await
}

#[cfg(test)]
mod tests {
    use super::*;

    pub(crate) fn production_config() -> AppConfig {
        let mut cfg = AppConfig::init();
        cfg.app_env = "production".into();
        cfg.app_base_url = "https://game.example.com".into();
        cfg.jwt_secret = "public-test-signing-secret-with-32-bytes".into();
        cfg.smtp_url = "smtps://test:public-test-password@localhost:465".into();
        cfg.meili_master_key = "public-test-meilisearch-key".into();
        cfg.database_url = "postgres://test:public-test-password@localhost/database".into();
        cfg.redis_url = "redis://:public-test-password@localhost/0".into();
        cfg.turnstile_site_key = "test-site".into();
        cfg.turnstile_secret_key = "test-secret".into();
        cfg.trusted_proxy_ips = "127.0.0.1,::1".into();
        cfg
    }

    #[test]
    fn production_validation_never_connects_to_mail_or_leaks_values() {
        let cfg = production_config();
        assert!(RequestPolicy::from_config(&cfg).is_ok());
        for field in [
            "jwt",
            "smtp",
            "turnstile",
            "database",
            "redis",
            "meili",
            "origin",
            "proxy",
            "mode",
        ] {
            let mut invalid = cfg.clone();
            match field {
                "jwt" => invalid.jwt_secret = "private-value".into(),
                "smtp" => invalid.smtp_url = "smtp://private-value@localhost".into(),
                "turnstile" => invalid.turnstile_secret_key.clear(),
                "database" => invalid.database_url = "private-value".into(),
                "redis" => invalid.redis_url = "private-value".into(),
                "meili" => invalid.meili_master_key = "private-value".into(),
                "origin" => invalid.app_base_url = "https://user:private-value@example.com".into(),
                "proxy" => invalid.trusted_proxy_ips = "private-value".into(),
                _ => invalid.app_env = "private-value".into(),
            }
            let error = RequestPolicy::from_config(&invalid)
                .err()
                .expect(field)
                .to_string();
            assert!(!error.contains("private-value"), "{field}: {error}");
        }
    }

    #[test]
    fn only_known_proxies_can_supply_a_single_client_ip() {
        let policy = RequestPolicy::from_config(&production_config()).unwrap();
        let proxy = "127.0.0.1:1234".parse().unwrap();
        let direct = "192.0.2.10:1234".parse().unwrap();
        let client = HeaderValue::from_static("198.51.100.2");
        assert_eq!(
            policy
                .client_address(proxy, Some(&client))
                .unwrap()
                .ip()
                .to_string(),
            "198.51.100.2"
        );
        assert_eq!(
            policy.client_address(direct, Some(&client)).unwrap(),
            direct
        );
        assert!(
            policy
                .client_address(
                    proxy,
                    Some(&HeaderValue::from_static("198.51.100.2, 192.0.2.1"))
                )
                .is_err()
        );
    }
}
