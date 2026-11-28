//! Member auth endpoints: register / login / email verification / password
//! reset / profile. Thin delivery: password+token algebra lives in the `auth` crate,
//! persistence in `repo`; this file only orchestrates and maps errors.
//!
//! Enumeration discipline: `login` and `request_reset` never reveal whether an email is
//! registered (same response either way).

use axum::Json;
use axum::extract::{ConnectInfo, FromRequestParts, OptionalFromRequestParts, Query, State};
use axum::http::StatusCode;
use axum::http::request::Parts;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::net::SocketAddr;
use uuid::Uuid;

use auth::{Purpose, TokenError};
use repo::RepoError;

use crate::error::ApiError;
use crate::mailer::MailKind;
use crate::rate_limit::policy;
use crate::state::AppState;

/// Session lifetime: 7 days (no refresh token in v1 — re-login on expiry).
const SESSION_TTL_SECS: u64 = 7 * 24 * 3600;
/// Email link lifetime (verify / reset): 30 minutes.
const LINK_TTL_SECS: u64 = 30 * 60;

fn now_secs() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

// ── the authenticated-user extractor ─────────────────────────────────────────

/// The verified bearer identity. Handlers that take this ARE auth-gated: a missing /
/// malformed / expired token never reaches them (401 from the extractor). Carries only
/// what the JWT proves — `email_verified` is deliberately NOT here (it would go stale);
/// gates that need it read the DB.
pub(crate) struct AuthUser {
    pub(crate) id: Uuid,
    pub(crate) display_name: String,
}

impl FromRequestParts<AppState> for AuthUser {
    type Rejection = ApiError;

    async fn from_request_parts(parts: &mut Parts, s: &AppState) -> Result<Self, ApiError> {
        let unauthorized = || ApiError(StatusCode::UNAUTHORIZED, "unauthorized".into());
        let header = parts
            .headers
            .get(axum::http::header::AUTHORIZATION)
            .and_then(|v| v.to_str().ok())
            .ok_or_else(unauthorized)?;
        let token = header.strip_prefix("Bearer ").ok_or_else(unauthorized)?;
        let claims = auth::verify_session(&s.jwt_keys, token).map_err(|_| unauthorized())?;
        let id = Uuid::parse_str(&claims.sub).map_err(|_| unauthorized())?;
        if s.live
            .account_blocked(&id.to_string())
            .await
            .map_err(|e| crate::error::internal(e.message))?
        {
            return Err(unauthorized());
        }
        let row = s
            .uow
            .user_repo()
            .find_by_id(id)
            .await?
            .ok_or_else(unauthorized)?;
        Ok(AuthUser {
            id,
            display_name: row.display_name,
        })
    }
}

/// The OPTIONAL bearer identity, for endpoints that serve both member-owned and
/// anonymous playgrounds (the match endpoints): NO Authorization header ⇒
/// `None` (the ownership check then only admits explicit playgrounds), while a
/// PRESENT-but-invalid/expired token still rejects with 401 — so an expired session
/// reads as "log in again", never as a phantom 404 on the player's own match.
impl OptionalFromRequestParts<AppState> for AuthUser {
    type Rejection = ApiError;

    async fn from_request_parts(parts: &mut Parts, s: &AppState) -> Result<Option<Self>, ApiError> {
        if !parts
            .headers
            .contains_key(axum::http::header::AUTHORIZATION)
        {
            return Ok(None);
        }
        <AuthUser as FromRequestParts<AppState>>::from_request_parts(parts, s)
            .await
            .map(Some)
    }
}

// ── shared bits ───────────────────────────────────────────────────────────────

/// Language for mail copy, from the optional `lang` query (same param the rest of the api
/// uses).
#[derive(Debug, Default, Deserialize)]
pub(crate) struct LangQuery {
    lang: Option<String>,
}

fn lang(q: &LangQuery) -> &str {
    q.lang.as_deref().unwrap_or("en")
}

/// Minimal email shape check — real ownership proof is the verification mail itself.
fn validate_email(email: &str) -> Result<(), ApiError> {
    let e = email.trim();
    let ok = e.len() >= 5
        && e.len() <= 254
        && e.split_once('@')
            .is_some_and(|(l, d)| !l.is_empty() && d.contains('.') && !d.starts_with('.'));
    if ok {
        Ok(())
    } else {
        Err(ApiError(StatusCode::BAD_REQUEST, "invalid email".into()))
    }
}

fn validate_display_name(name: &str) -> Result<(), ApiError> {
    let n = name.trim().chars().count();
    if (2..=20).contains(&n) {
        Ok(())
    } else {
        Err(ApiError(
            StatusCode::BAD_REQUEST,
            "display name must be 2-20 characters".into(),
        ))
    }
}

fn too_many() -> ApiError {
    ApiError(StatusCode::TOO_MANY_REQUESTS, "too many requests".into())
}

/// One generic 401 for every bad-credential path — indistinguishable on purpose.
fn bad_credentials() -> ApiError {
    ApiError(StatusCode::UNAUTHORIZED, "invalid email or password".into())
}

/// Issue the session JWT for a user row.
fn session_for(s: &AppState, user: &entity::users::Model) -> Result<String, ApiError> {
    auth::issue_session(
        &s.jwt_keys,
        &user.id.to_string(),
        &user.display_name,
        now_secs(),
        SESSION_TTL_SECS,
    )
    .map_err(|_| crate::error::internal("token signing failed"))
}

#[derive(Debug, Clone, Copy, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub(crate) enum MailOutcome {
    Sent,
    RateLimited,
    Unavailable,
}

async fn send_auth_mail(
    s: &AppState,
    kind: MailKind,
    user: &entity::users::Model,
    ip: &str,
    lang: &str,
) -> Result<MailOutcome, ApiError> {
    let admitted = match policy::mail(&s.rate_limiter, &user.id.to_string(), ip).await {
        Ok(admitted) => admitted,
        Err(_) => return Ok(MailOutcome::Unavailable),
    };
    if !admitted {
        tracing::warn!(?kind, "auth mail skipped: rate limit");
        return Ok(MailOutcome::RateLimited);
    }
    let (purpose, salt) = match kind {
        MailKind::VerifyEmail => (Purpose::VerifyEmail, user.email.clone()),
        MailKind::ResetPassword => (Purpose::ResetPassword, user.password_hash.clone()),
    };
    let token = auth::issue_purpose_token(
        &s.jwt_keys,
        purpose,
        &salt,
        &user.id.to_string(),
        now_secs(),
        LINK_TTL_SECS,
    )
    .map_err(|_| crate::error::internal("token signing failed"))?;
    if let Err(e) = s.mailer.send(kind, &user.email, &token, lang).await {
        tracing::warn!(error = ?e, ?kind, "auth mail send failed");
        return Ok(MailOutcome::Unavailable);
    }
    Ok(MailOutcome::Sent)
}

/// Resolve a purpose token back to its user row: parse the uuid, load the row, then verify
/// against the CURRENT salt (so completed actions invalidate outstanding links).
async fn user_for_purpose_token(
    s: &AppState,
    purpose: Purpose,
    token: &str,
) -> Result<entity::users::Model, ApiError> {
    let invalid = || ApiError(StatusCode::BAD_REQUEST, "invalid or expired link".into());
    // The sub is INSIDE the signed token; we must load the row to know the salt. Decoding
    // without verification is unacceptable, so the token carries the uuid in a separate
    // unsigned-safe way? No — we verify twice: parse claims insecurely is avoided by
    // verifying against the salt of the user the token CLAIMS, after loading that row.
    // Extract the claimed sub without trusting it yet:
    let claimed = claimed_sub(token).ok_or_else(invalid)?;
    let id = Uuid::parse_str(&claimed).map_err(|_| invalid())?;
    let user = s
        .uow
        .user_repo()
        .find_by_id(id)
        .await?
        .ok_or_else(invalid)?;
    if s.live
        .account_blocked(&id.to_string())
        .await
        .map_err(|e| crate::error::internal(e.message))?
    {
        return Err(invalid());
    }
    let salt = match purpose {
        Purpose::VerifyEmail => user.email.clone(),
        Purpose::ResetPassword => user.password_hash.clone(),
    };
    // The REAL check: signature over the derived (purpose, salt) key + expiry.
    let sub = auth::verify_purpose_token(&s.jwt_keys, purpose, &salt, token)
        .map_err(|_: TokenError| invalid())?;
    if sub != claimed {
        return Err(invalid());
    }
    Ok(user)
}

/// The unverified `sub` claim of a JWT-shaped token (base64 payload peek). Only used to
/// pick WHICH row's salt to verify against — the signature check above is authoritative.
fn claimed_sub(token: &str) -> Option<String> {
    use base64::Engine;
    let payload = token.split('.').nth(1)?;
    let bytes = base64::engine::general_purpose::URL_SAFE_NO_PAD
        .decode(payload)
        .ok()?;
    let v: Value = serde_json::from_slice(&bytes).ok()?;
    v.get("sub").and_then(|s| s.as_str()).map(str::to_string)
}

// ── endpoints ─────────────────────────────────────────────────────────────────

#[derive(Deserialize)]
pub(crate) struct RegisterBody {
    turnstile_token: Option<String>,
    email: String,
    password: String,
    display_name: String,
}

#[derive(Serialize)]
pub(crate) struct SessionResponse {
    token: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    verification_mail: Option<MailOutcome>,
}

/// POST `/v1/auth/register`
pub(crate) async fn register(
    State(s): State<AppState>,
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    Query(q): Query<LangQuery>,
    Json(body): Json<RegisterBody>,
) -> Result<(StatusCode, Json<SessionResponse>), ApiError> {
    // Before any argon2 work: registration costs ~100ms of CPU per call (review P2).
    if !policy::register(&s.rate_limiter, &addr.ip().to_string()).await? {
        return Err(too_many());
    }
    validate_email(&body.email)?;
    validate_display_name(&body.display_name)?;
    s.turnstile.verify(body.turnstile_token.as_deref()).await?;
    let hash = crate::password_work::hash(&s, &body.password).await?;
    let user = s
        .uow
        .user_repo()
        .insert(body.email.trim(), &hash, body.display_name.trim())
        .await
        .map_err(|e| match e {
            RepoError::Conflict => {
                ApiError(StatusCode::CONFLICT, "email already registered".into())
            }
            other => other.into(),
        })?;
    let verification_mail = send_auth_mail(
        &s,
        MailKind::VerifyEmail,
        &user,
        &addr.ip().to_string(),
        lang(&q),
    )
    .await?;
    Ok((
        StatusCode::CREATED,
        Json(SessionResponse {
            token: session_for(&s, &user)?,
            verification_mail: Some(verification_mail),
        }),
    ))
}

#[derive(Deserialize)]
pub(crate) struct LoginBody {
    email: String,
    password: String,
}

/// POST `/v1/auth/login`
pub(crate) async fn login(
    State(s): State<AppState>,
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    Json(body): Json<LoginBody>,
) -> Result<Json<SessionResponse>, ApiError> {
    let email = body.email.trim().to_lowercase();
    if !policy::login(&s.rate_limiter, &email, &addr.ip().to_string()).await? {
        return Err(too_many());
    }
    let user = s.uow.user_repo().find_by_email(&email).await?;
    let stored = user.as_ref().map(|u| u.password_hash.clone());
    let ok = crate::password_work::verify(&s, stored, &body.password).await?;
    if ok
        && let Some(user) = &user
        && s.live
            .account_blocked(&user.id.to_string())
            .await
            .map_err(|e| crate::error::internal(e.message))?
    {
        s.erasure_journal
            .recover_pending(&s)
            .await
            .map_err(crate::error::internal)?;
    }

    match (ok, user) {
        (true, Some(u))
            if !s
                .live
                .account_blocked(&u.id.to_string())
                .await
                .map_err(|e| crate::error::internal(e.message))? =>
        {
            Ok(Json(SessionResponse {
                token: session_for(&s, &u)?,
                verification_mail: None,
            }))
        }
        _ => Err(bad_credentials()),
    }
}

#[derive(Deserialize)]
pub(crate) struct TokenBody {
    token: String,
}

/// POST `/v1/auth/verify` — flip `email_verified` from the mailed link.
pub(crate) async fn verify_email(
    State(s): State<AppState>,
    Json(body): Json<TokenBody>,
) -> Result<Json<Value>, ApiError> {
    let user = user_for_purpose_token(&s, Purpose::VerifyEmail, &body.token).await?;
    s.uow.user_repo().set_email_verified(user.id).await?;
    Ok(Json(json!({ "verified": true })))
}

/// POST `/v1/auth/resend-verify` (auth) — re-mail the verification link.
pub(crate) async fn resend_verify(
    State(s): State<AppState>,
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    Query(q): Query<LangQuery>,
    user: AuthUser,
) -> Result<Json<Value>, ApiError> {
    let row = s
        .uow
        .user_repo()
        .find_by_id(user.id)
        .await?
        .ok_or_else(|| ApiError(StatusCode::UNAUTHORIZED, "unauthorized".into()))?;
    if row.email_verified {
        return Ok(Json(json!({ "sent": false, "already_verified": true })));
    }
    match send_auth_mail(
        &s,
        MailKind::VerifyEmail,
        &row,
        &addr.ip().to_string(),
        lang(&q),
    )
    .await?
    {
        MailOutcome::Sent => {}
        MailOutcome::RateLimited => return Err(too_many()),
        MailOutcome::Unavailable => {
            return Err(ApiError(
                StatusCode::SERVICE_UNAVAILABLE,
                "mail_unavailable".into(),
            ));
        }
    }
    Ok(Json(json!({ "sent": true })))
}

#[derive(Deserialize)]
pub(crate) struct RequestResetBody {
    email: String,
}

/// POST `/v1/auth/request-reset` — mail a password-reset link. 200 whether or not the
/// email exists (enumeration discipline); rate limited per address either way.
pub(crate) async fn request_reset(
    State(s): State<AppState>,
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    Query(q): Query<LangQuery>,
    Json(body): Json<RequestResetBody>,
) -> Result<Json<Value>, ApiError> {
    let email = body.email.trim().to_lowercase();
    let ip = addr.ip().to_string();
    // Limit by the REQUESTED address (not the account id) so unknown emails consume the
    // same budget — response and side-channel stay uniform.
    if !policy::mail_request(&s.rate_limiter, &email, &ip).await? {
        return Err(too_many());
    }
    if let Some(user) = s.uow.user_repo().find_by_email(&email).await? {
        // Same uuid bucket as register/resend/update — a separate email-keyed budget would
        // double the effective per-account daily cap (review P2). Quietly drop on exceed:
        // the response must stay uniform with the unknown-email branch.
        if !matches!(
            policy::mail_account(&s.rate_limiter, &user.id.to_string()).await,
            Ok(true)
        ) {
            return Ok(Json(json!({ "accepted": true })));
        }
        let token = auth::issue_purpose_token(
            &s.jwt_keys,
            Purpose::ResetPassword,
            &user.password_hash,
            &user.id.to_string(),
            now_secs(),
            LINK_TTL_SECS,
        )
        .map_err(|_| crate::error::internal("token signing failed"))?;
        if let Err(e) = s
            .mailer
            .queue(MailKind::ResetPassword, user.email, token, lang(&q))
        {
            tracing::warn!(error = ?e, "reset mail send failed");
        }
    }
    Ok(Json(json!({ "accepted": true })))
}

#[derive(Deserialize)]
pub(crate) struct ResetBody {
    token: String,
    new_password: String,
}

/// POST `/v1/auth/reset` — set a new password from the mailed link.
pub(crate) async fn reset_password(
    State(s): State<AppState>,
    Json(body): Json<ResetBody>,
) -> Result<Json<Value>, ApiError> {
    let user = user_for_purpose_token(&s, Purpose::ResetPassword, &body.token).await?;
    let hash = crate::password_work::hash(&s, &body.new_password).await?;
    // Rotates the salt: every other outstanding reset link dies here.
    s.uow.user_repo().set_password_hash(user.id, &hash).await?;
    Ok(Json(json!({ "reset": true })))
}

#[derive(Serialize)]
pub(crate) struct MeResponse {
    email: String,
    display_name: String,
    email_verified: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    verification_mail: Option<MailOutcome>,
}

/// GET `/v1/me`
pub(crate) async fn me(
    State(s): State<AppState>,
    user: AuthUser,
) -> Result<Json<MeResponse>, ApiError> {
    let row = s
        .uow
        .user_repo()
        .find_by_id(user.id)
        .await?
        .ok_or_else(|| ApiError(StatusCode::UNAUTHORIZED, "unauthorized".into()))?;
    Ok(Json(MeResponse {
        email: row.email,
        display_name: row.display_name,
        email_verified: row.email_verified,
        verification_mail: None,
    }))
}

/// PUT `/v1/me` — exactly one change per request keeps each precondition explicit.
#[derive(Deserialize)]
#[serde(rename_all = "snake_case", tag = "change")]
pub(crate) enum UpdateMeBody {
    DisplayName {
        display_name: String,
    },
    Password {
        current_password: String,
        new_password: String,
    },
    /// Changing the login email resets `email_verified` and re-mails the link — PvP locks
    /// until the NEW address is proven.
    Email {
        current_password: String,
        email: String,
    },
}

pub(crate) async fn update_me(
    State(s): State<AppState>,
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    Query(q): Query<LangQuery>,
    user: AuthUser,
    Json(body): Json<UpdateMeBody>,
) -> Result<Json<MeResponse>, ApiError> {
    let repo = s.uow.user_repo();
    let mut verification_mail = None;
    let row = repo
        .find_by_id(user.id)
        .await?
        .ok_or_else(|| ApiError(StatusCode::UNAUTHORIZED, "unauthorized".into()))?;
    match body {
        UpdateMeBody::DisplayName { display_name } => {
            validate_display_name(&display_name)?;
            repo.set_display_name(user.id, display_name.trim()).await?;
        }
        UpdateMeBody::Password {
            current_password,
            new_password,
        } => {
            if !crate::password_work::verify(&s, Some(row.password_hash.clone()), &current_password)
                .await?
            {
                return Err(bad_credentials());
            }
            let hash = crate::password_work::hash(&s, &new_password).await?;
            repo.set_password_hash(user.id, &hash).await?;
        }
        UpdateMeBody::Email {
            current_password,
            email,
        } => {
            if !crate::password_work::verify(&s, Some(row.password_hash.clone()), &current_password)
                .await?
            {
                return Err(bad_credentials());
            }
            validate_email(&email)?;
            repo.set_email(user.id, email.trim())
                .await
                .map_err(|e| match e {
                    RepoError::Conflict => {
                        ApiError(StatusCode::CONFLICT, "email already registered".into())
                    }
                    other => other.into(),
                })?;
            // Ownership of the new address is unproven: re-mail the verification link.
            let updated = repo
                .find_by_id(user.id)
                .await?
                .ok_or_else(|| crate::error::internal("user vanished mid-update"))?;
            verification_mail = Some(
                send_auth_mail(
                    &s,
                    MailKind::VerifyEmail,
                    &updated,
                    &addr.ip().to_string(),
                    lang(&q),
                )
                .await?,
            );
        }
    }
    let row = repo
        .find_by_id(user.id)
        .await?
        .ok_or_else(|| crate::error::internal("user vanished mid-update"))?;
    Ok(Json(MeResponse {
        email: row.email,
        display_name: row.display_name,
        email_verified: row.email_verified,
        verification_mail,
    }))
}
