//! Bounded SMTP delivery for account verification and password reset.

use anyhow::{Context, Result, ensure};
use domain::Language;
use lettre::message::Mailbox;
use lettre::message::header::ContentType;
use lettre::transport::smtp::authentication::Credentials;
use lettre::{AsyncSmtpTransport, AsyncTransport, Message, Tokio1Executor};
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::Semaphore;

/// What an auth mail is for — drives subject/body copy.
#[derive(Debug, Clone, Copy)]
pub(crate) enum MailKind {
    VerifyEmail,
    ResetPassword,
}

fn language_for_mail(lang: &str) -> Language {
    let primary = lang.split('-').next().unwrap_or_default();
    if primary.eq_ignore_ascii_case("ja") {
        Language::Ja
    } else if lang.eq_ignore_ascii_case("zh-Hans") || lang.eq_ignore_ascii_case("zh-CN") {
        Language::ZhHans
    } else if primary.eq_ignore_ascii_case("zh") {
        Language::ZhHant
    } else {
        Language::En
    }
}

impl MailKind {
    fn render(self, language: Language, base: &str, token: &str) -> (&'static str, String) {
        use Language::{En, Ja, ZhHans, ZhHant};
        let path = match self {
            Self::VerifyEmail => "/auth/verify",
            Self::ResetPassword => "/auth/reset",
        };
        let (subject, instruction, notice) = match (self, language) {
            (Self::VerifyEmail, En) => (
                "Verify your email",
                "Click the link below to verify your email address:",
                "This link is valid for 30 minutes. If you did not request this, you can ignore this email.",
            ),
            (Self::ResetPassword, En) => (
                "Reset your password",
                "Click the link below to set a new password:",
                "This link is valid for 30 minutes and expires when you change your password. If you did not request this, you can ignore this email.",
            ),
            (Self::VerifyEmail, Ja) => (
                "メールアドレスの確認",
                "以下のリンクを開いてメールアドレスを確認してください。",
                "リンクの有効期限は30分です。このメールに心当たりがない場合は、破棄してください。",
            ),
            (Self::ResetPassword, Ja) => (
                "パスワードの再設定",
                "以下のリンクを開いて新しいパスワードを設定してください。",
                "リンクの有効期限は30分です。パスワードを変更すると無効になります。このメールに心当たりがない場合は、破棄してください。",
            ),
            (Self::VerifyEmail, ZhHant) => (
                "驗證你的信箱",
                "點擊以下連結驗證你的信箱：",
                "連結 30 分鐘內有效。若非你本人操作，請忽略此信。",
            ),
            (Self::ResetPassword, ZhHant) => (
                "重設你的密碼",
                "點擊以下連結設定新密碼：",
                "連結 30 分鐘內有效，密碼變更後即失效。若非你本人操作，請忽略此信。",
            ),
            (Self::VerifyEmail, ZhHans) => (
                "验证你的邮箱",
                "点击以下链接验证你的邮箱：",
                "链接在 30 分钟内有效。如果不是你本人操作，请忽略此邮件。",
            ),
            (Self::ResetPassword, ZhHans) => (
                "重置你的密码",
                "点击以下链接设置新密码：",
                "链接在 30 分钟内有效，密码修改后即失效。如果不是你本人操作，请忽略此邮件。",
            ),
        };
        (
            subject,
            format!("{instruction}\n\n{base}{path}?token={token}\n\n{notice}"),
        )
    }
}

pub(crate) struct Mailer {
    slots: Arc<Semaphore>,
    outcomes: opentelemetry::metrics::Counter<u64>,
    last_failure: opentelemetry::metrics::Gauge<u64>,
    transport: Option<AsyncSmtpTransport<Tokio1Executor>>,
    from: Mailbox,
    /// Frontend base url for building the link target (`/auth/verify?token=…`).
    app_base: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum MailError {
    Disabled,
    InvalidRecipient,
    Rejected,
    TimedOut,
    Busy,
}

impl Mailer {
    pub(crate) fn from_config(
        smtp_url: &str,
        from: &str,
        app_base: &str,
        production: bool,
        max_in_flight: usize,
    ) -> Result<Self> {
        ensure!(
            (1..=64).contains(&max_in_flight),
            "SMTP_MAX_IN_FLIGHT must be between 1 and 64"
        );
        let from: Mailbox = from
            .parse()
            .map_err(|_| anyhow::anyhow!("SMTP_FROM must be a valid mailbox"))?;
        let base = reqwest::Url::parse(app_base)
            .map_err(|_| anyhow::anyhow!("APP_BASE_URL is invalid"))?;
        ensure!(
            matches!(base.scheme(), "http" | "https")
                && base.host_str().is_some()
                && base.username().is_empty()
                && base.password().is_none()
                && base.path() == "/"
                && base.query().is_none()
                && base.fragment().is_none(),
            "APP_BASE_URL must be an HTTP origin"
        );
        let transport = if smtp_url.is_empty() {
            ensure!(!production, "SMTP_URL is required in production");
            tracing::warn!("SMTP is disabled; auth mail will not be sent");
            None
        } else {
            let parsed = parse_smtp_url(smtp_url)?;
            if production {
                ensure!(
                    parsed.tls
                        && parsed
                            .creds
                            .as_ref()
                            .is_some_and(|(user, pass)| !user.is_empty() && !pass.is_empty()),
                    "production SMTP requires TLS and credentials"
                );
                ensure!(
                    base.scheme() == "https",
                    "production APP_BASE_URL requires HTTPS"
                );
                ensure!(
                    !["localhost", "dtcg.local"].contains(&from.email.domain()),
                    "SMTP_FROM must use the production sender identity"
                );
            }
            Some(build_transport(parsed)?)
        };
        Ok(Self {
            slots: Arc::new(Semaphore::new(max_in_flight)),
            outcomes: opentelemetry::global::meter("digimon-api")
                .u64_counter("mail.submissions")
                .with_description("SMTP submission attempts by outcome")
                .build(),
            last_failure: opentelemetry::global::meter("digimon-api")
                .u64_gauge("mail.last.failure.time")
                .with_description("Last SMTP rejection or timeout since Unix epoch")
                .build(),
            transport,
            from,
            app_base: base.origin().ascii_serialization(),
        })
    }

    /// Return only sanitized outcomes; SMTP replies may contain recipient information.
    pub(crate) async fn send(
        &self,
        kind: MailKind,
        to: &str,
        token: &str,
        lang: &str,
    ) -> Result<(), MailError> {
        let _permit = self.slots.clone().try_acquire_owned().map_err(|_| {
            self.observe(kind, Err(MailError::Busy));
            MailError::Busy
        })?;
        let result = self.deliver(kind, to, token, language_for_mail(lang)).await;
        self.observe(kind, result);
        result
    }

    /// Reserve capacity before spawning; reset requests do not wait on SMTP or reveal accounts.
    pub(crate) fn queue(
        self: &Arc<Self>,
        kind: MailKind,
        to: String,
        token: String,
        lang: &str,
    ) -> Result<(), MailError> {
        let permit = self.slots.clone().try_acquire_owned().map_err(|_| {
            self.observe(kind, Err(MailError::Busy));
            MailError::Busy
        })?;
        let mailer = self.clone();
        let lang = language_for_mail(lang);
        tokio::spawn(async move {
            let _permit = permit;
            let result = mailer.deliver(kind, &to, &token, lang).await;
            mailer.observe(kind, result);
        });
        Ok(())
    }

    fn observe(&self, kind: MailKind, result: Result<(), MailError>) {
        let kind = match kind {
            MailKind::VerifyEmail => "verify",
            MailKind::ResetPassword => "reset",
        };
        let outcome = match result {
            Ok(()) => "smtp_accepted",
            Err(MailError::Disabled) => "disabled",
            Err(MailError::InvalidRecipient) => "invalid_recipient",
            Err(MailError::Rejected) => "rejected",
            Err(MailError::TimedOut) => "timeout",
            Err(MailError::Busy) => "busy",
        };
        self.outcomes.add(
            1,
            &[
                opentelemetry::KeyValue::new("kind", kind),
                opentelemetry::KeyValue::new("outcome", outcome),
            ],
        );
        if matches!(result, Err(MailError::Rejected | MailError::TimedOut)) {
            self.last_failure.record(crate::telemetry::unix_time(), &[]);
        }
        if result.is_err() {
            tracing::warn!(ops_event = "mail_submission_failed", kind, outcome);
        }
    }

    async fn deliver(
        &self,
        kind: MailKind,
        to: &str,
        token: &str,
        lang: Language,
    ) -> Result<(), MailError> {
        let Some(transport) = &self.transport else {
            return Err(MailError::Disabled);
        };
        let (subject, body) = kind.render(lang, &self.app_base, token);
        let msg = Message::builder()
            .from(self.from.clone())
            .to(to.parse().map_err(|_| MailError::InvalidRecipient)?)
            .subject(subject)
            .header(ContentType::TEXT_PLAIN)
            .body(body)
            .map_err(|_| MailError::InvalidRecipient)?;
        match tokio::time::timeout(Duration::from_secs(10), transport.send(msg)).await {
            Ok(Ok(_)) => {}
            Ok(Err(_)) => return Err(MailError::Rejected),
            Err(_) => return Err(MailError::TimedOut),
        }
        Ok(())
    }
}

/// The parsed pieces of an `SMTP_URL` — split out as a pure function so the parsing is
/// unit-testable without touching lettre builders.
#[derive(PartialEq, Eq)]
struct SmtpUrl {
    tls: bool,
    host: String,
    port: u16,
    /// `user:pass`. The password may contain ':' (first colon splits) and '@' (last '@'
    /// splits userinfo from host).
    creds: Option<(String, String)>,
}

fn parse_smtp_url(url: &str) -> Result<SmtpUrl> {
    let (tls, rest) = if let Some(r) = url.strip_prefix("smtps://") {
        (true, r)
    } else if let Some(r) = url.strip_prefix("smtp://") {
        (false, r)
    } else {
        anyhow::bail!("SMTP_URL must start with smtp:// or smtps://");
    };
    let (creds, hostport) = match rest.rsplit_once('@') {
        Some((userinfo, hp)) => {
            let (user, pass) = userinfo
                .split_once(':')
                .context("smtp credentials must be user:pass")?;
            (Some((user.to_string(), pass.to_string())), hp)
        }
        None => (None, rest),
    };
    let authority: axum::http::uri::Authority = hostport
        .parse()
        .map_err(|_| anyhow::anyhow!("SMTP_URL host or port is invalid"))?;
    ensure!(
        !authority.host().is_empty() && !authority.host().contains('@'),
        "SMTP_URL host is invalid"
    );
    let host = authority
        .host()
        .trim_start_matches('[')
        .trim_end_matches(']')
        .to_string();
    let suffix = &hostport[authority.host().len()..];
    let port = if suffix.is_empty() {
        if tls { 465 } else { 25 }
    } else {
        suffix
            .strip_prefix(':')
            .and_then(|port| port.parse::<u16>().ok())
            .ok_or_else(|| anyhow::anyhow!("SMTP_URL port is invalid"))?
    };
    ensure!(port > 0, "SMTP_URL port must be nonzero");
    Ok(SmtpUrl {
        tls,
        host,
        port,
        creds,
    })
}

/// `smtp://[user:pass@]host[:port]` → plain (dev/Mailpit); `smtps://…` → TLS wrapper.
fn build_transport(u: SmtpUrl) -> Result<AsyncSmtpTransport<Tokio1Executor>> {
    let mut builder = if u.tls {
        AsyncSmtpTransport::<Tokio1Executor>::relay(&u.host)
            .context("building TLS smtp transport")?
    } else {
        // Plain SMTP — local dev (Mailpit) only.
        AsyncSmtpTransport::<Tokio1Executor>::builder_dangerous(&u.host)
    };
    builder = builder.port(u.port).timeout(Some(Duration::from_secs(10)));
    if let Some((user, pass)) = u.creds {
        builder = builder.credentials(Credentials::new(user, pass));
    }
    Ok(builder.build())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_plain_dev_url() {
        let u = parse_smtp_url("smtp://localhost:1025").expect("parse");
        assert!(!u.tls);
        assert_eq!(u.host, "localhost");
        assert_eq!(u.port, 1025);
        assert!(u.creds.is_none());
    }

    #[test]
    fn parses_tls_with_credentials_and_defaults() {
        let u = parse_smtp_url("smtps://user:pa:ss@w0rd@mail.example.com").expect("parse");
        assert!(u.tls);
        assert_eq!((u.host.as_str(), u.port), ("mail.example.com", 465));
        // ':' inside the password and '@' inside the password both survive: first ':'
        // splits user from pass, LAST '@' splits userinfo from host.
        assert_eq!(u.creds, Some(("user".into(), "pa:ss@w0rd".into())));
    }

    #[test]
    fn preserves_raw_smtp_credentials() {
        for password in [
            "credential/with+padding=",
            "pa:ss@word",
            "literal%2Fpassword",
        ] {
            let parsed = parse_smtp_url(&format!(
                "smtps://fixture:{password}@email-smtp.ap-northeast-1.amazonaws.com:465"
            ))
            .expect("raw SMTP credentials");
            assert_eq!(parsed.creds, Some(("fixture".into(), password.into())));
        }
    }

    #[test]
    fn rejects_smtp_authority_suffixes() {
        for suffix in ["/path", "?query", "#fragment"] {
            assert!(
                parse_smtp_url(&format!(
                    "smtps://fixture:credential@email-smtp.ap-northeast-1.amazonaws.com:465{suffix}"
                ))
                .is_err()
            );
        }
    }

    #[test]
    fn rejects_unknown_scheme_and_bad_port() {
        assert!(parse_smtp_url("http://x").is_err());
        assert!(parse_smtp_url("smtp://host:notaport").is_err());
    }

    #[test]
    fn account_mail_uses_the_requested_language_and_one_purpose_link() {
        for (lang, verify, reset, reminder) in [
            (
                "en",
                "Verify your email",
                "Reset your password",
                "30 minutes",
            ),
            (
                "ja-JP",
                "メールアドレスの確認",
                "パスワードの再設定",
                "30分",
            ),
            ("zh-Hant", "驗證你的信箱", "重設你的密碼", "30 分鐘"),
            ("zh-Hans", "验证你的邮箱", "重置你的密码", "30 分钟"),
            ("", "Verify your email", "Reset your password", "30 minutes"),
            (
                "fr",
                "Verify your email",
                "Reset your password",
                "30 minutes",
            ),
        ] {
            for (kind, expected, path) in [
                (MailKind::VerifyEmail, verify, "verify"),
                (MailKind::ResetPassword, reset, "reset"),
            ] {
                let (subject, body) = kind.render(
                    language_for_mail(lang),
                    "https://game.example.test",
                    "test-token",
                );
                let link = format!("https://game.example.test/auth/{path}?token=test-token");
                let parts: Vec<_> = body.split("\n\n").collect();
                assert_eq!(subject, expected, "{lang} {kind:?}");
                assert_eq!(parts.len(), 3);
                assert_eq!(parts[1], link);
                assert!(parts[2].contains(reminder));
                assert_eq!(body.matches("https://").count(), 1);
            }
        }
    }

    #[tokio::test]
    async fn queued_japanese_reset_preserves_language_on_smtp_wire() {
        use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let smtp = format!("smtp://{}", listener.local_addr().unwrap());
        let server = tokio::spawn(async move {
            let (sock, _) = listener.accept().await.unwrap();
            let (read, mut write) = sock.into_split();
            let mut lines = BufReader::new(read).lines();
            write.write_all(b"220 localhost ready\r\n").await.unwrap();
            while let Some(line) = lines.next_line().await.unwrap() {
                if line != "DATA" {
                    write.write_all(b"250 OK\r\n").await.unwrap();
                    continue;
                }
                write.write_all(b"354 send mail\r\n").await.unwrap();
                let mut message = String::new();
                while let Some(line) = lines.next_line().await.unwrap() {
                    if line == "." {
                        write.write_all(b"250 accepted\r\n").await.unwrap();
                        return message;
                    }
                    message.push_str(&line);
                    message.push('\n');
                }
            }
            panic!("no complete SMTP message");
        });
        let from = "sender@example.test";
        let to = "reader@example.test";
        let mailer =
            Arc::new(Mailer::from_config(&smtp, from, "http://localhost", false, 1).unwrap());
        mailer
            .queue(
                MailKind::ResetPassword,
                to.into(),
                "test-token".into(),
                "ja",
            )
            .unwrap();
        let wire = tokio::time::timeout(Duration::from_secs(3), server)
            .await
            .expect("queued reset did not reach SMTP")
            .unwrap();
        let expected = Message::builder()
            .from(from.parse().unwrap())
            .to(to.parse().unwrap())
            .subject("パスワードの再設定")
            .body("fixture".to_owned())
            .unwrap();
        let expected_wire = String::from_utf8(expected.formatted()).unwrap();
        let subject = |s: &str| {
            s.lines()
                .find(|l| l.starts_with("Subject:"))
                .unwrap()
                .to_owned()
        };
        assert_eq!(subject(&wire), subject(&expected_wire));
    }
}

#[cfg(test)]
mod safety_tests {
    use super::*;
    use std::io::Write;
    use std::sync::{Arc, Mutex};

    #[derive(Clone)]
    struct LogBuffer(Arc<Mutex<Vec<u8>>>);
    impl Write for LogBuffer {
        fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
            self.0.lock().unwrap().extend_from_slice(bytes);
            Ok(bytes.len())
        }
        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }
    impl<'a> tracing_subscriber::fmt::MakeWriter<'a> for LogBuffer {
        type Writer = Self;
        fn make_writer(&'a self) -> Self {
            self.clone()
        }
    }

    #[test]
    fn disabled_mail_never_reports_delivery_or_logs_private_links() {
        let logs = LogBuffer(Arc::new(Mutex::new(Vec::new())));
        let subscriber = tracing_subscriber::fmt()
            .with_writer(logs.clone())
            .without_time()
            .finish();
        tracing::subscriber::with_default(subscriber, || {
            let mailer =
                Mailer::from_config("", "sender@example.test", "http://localhost", false, 4)
                    .unwrap();
            let runtime = tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
                .unwrap();
            assert_eq!(
                runtime.block_on(mailer.send(
                    MailKind::VerifyEmail,
                    "private-canary@example.test",
                    "private-token-canary",
                    "en"
                )),
                Err(MailError::Disabled)
            );
        });
        let text = String::from_utf8(logs.0.lock().unwrap().clone()).unwrap();
        assert!(!text.contains("private-canary"));
        assert!(!text.contains("private-token-canary"));
        assert!(!text.contains("?token="));
    }

    #[tokio::test]
    async fn background_mail_reserves_a_bounded_slot_before_spawning() {
        let mailer = Arc::new(
            Mailer::from_config("", "sender@example.test", "http://localhost", false, 1).unwrap(),
        );
        assert!(
            mailer
                .queue(
                    MailKind::ResetPassword,
                    "a@example.test".into(),
                    "test-token".into(),
                    "en"
                )
                .is_ok()
        );
        assert_eq!(
            mailer.queue(
                MailKind::ResetPassword,
                "b@example.test".into(),
                "test-token".into(),
                "en"
            ),
            Err(MailError::Busy)
        );
        tokio::task::yield_now().await;
        assert!(
            mailer
                .queue(
                    MailKind::ResetPassword,
                    "b@example.test".into(),
                    "test-token".into(),
                    "en"
                )
                .is_ok()
        );
    }

    #[test]
    fn invalid_production_mail_settings_fail_without_opening_a_connection() {
        for (url, sender, origin) in [
            ("", "sender@example.com", "https://game.example.com"),
            (
                "smtp://user:secret@localhost:1025",
                "sender@example.com",
                "https://game.example.com",
            ),
            (
                "smtps://localhost:465",
                "sender@example.com",
                "https://game.example.com",
            ),
            (
                "smtps://user:secret@localhost:465",
                "invalid-private-sender",
                "https://game.example.com",
            ),
            (
                "smtps://user:secret@localhost:465",
                "sender@example.com",
                "http://game.example.com",
            ),
            (
                "smtps://user:secret@localhost:465",
                "sender@example.com",
                "https://private:secret@game.example.com",
            ),
        ] {
            let error = Mailer::from_config(url, sender, origin, true, 4)
                .err()
                .expect("invalid config")
                .to_string();
            assert!(!error.contains("secret"));
            assert!(!error.contains("invalid-private-sender"));
        }
        assert!(
            Mailer::from_config(
                "smtps://test:public-test-password@localhost:9",
                "sender@example.com",
                "https://game.example.com",
                true,
                4
            )
            .is_ok()
        );
    }

    #[tokio::test]
    #[ignore = "requires dedicated local Mailpit TLS port and fixture certificate"]
    async fn controlled_tls_mail_validates_server_and_delivers() {
        use lettre::transport::smtp::client::{Certificate, Tls, TlsParameters};
        let port: u16 = std::env::var("PRODUCTION_SAFETY_TEST_MAIL_TLS_PORT")
            .unwrap()
            .parse()
            .unwrap();
        let cert =
            std::fs::read(std::env::var("PRODUCTION_SAFETY_TEST_MAIL_TLS_CERT").unwrap()).unwrap();
        let uri = format!("smtps://test:public-test-password@localhost:{port}");
        let mut mailer = Mailer::from_config(
            &uri,
            "DigiNexus <sender@example.com>",
            "https://game.example.com",
            true,
            4,
        )
        .unwrap();
        assert_eq!(
            mailer
                .send(
                    MailKind::VerifyEmail,
                    "tls-fixture@example.test",
                    "fixture-token",
                    "en"
                )
                .await,
            Err(MailError::Rejected)
        );
        let transport = |hostname: &str| {
            let tls = TlsParameters::builder(hostname.to_owned())
                .add_root_certificate(Certificate::from_pem(&cert).unwrap())
                .build()
                .unwrap();
            AsyncSmtpTransport::<Tokio1Executor>::relay("localhost")
                .unwrap()
                .port(port)
                .tls(Tls::Wrapper(tls))
                .credentials(Credentials::new(
                    "test".into(),
                    "public-test-password".into(),
                ))
                .timeout(Some(Duration::from_secs(2)))
                .build()
        };
        mailer.transport = Some(transport("wrong.example.com"));
        assert_eq!(
            mailer
                .send(
                    MailKind::VerifyEmail,
                    "tls-fixture@example.test",
                    "fixture-token",
                    "en"
                )
                .await,
            Err(MailError::Rejected)
        );
        mailer.transport = Some(transport("localhost"));
        mailer
            .send(
                MailKind::VerifyEmail,
                "tls-fixture@example.test",
                "fixture-token",
                "en",
            )
            .await
            .unwrap();
        mailer
            .send(
                MailKind::ResetPassword,
                "tls-fixture@example.test",
                "fixture-reset-token",
                "zh-Hant",
            )
            .await
            .unwrap();
    }
}

#[cfg(test)]
mod timeout_tests {
    use super::*;

    #[tokio::test]
    #[ignore = "controlled SMTP stall takes the full ten-second delivery timeout"]
    async fn stalled_smtp_is_bounded_and_releases_capacity() {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap();
        let (accepted, connected) = tokio::sync::oneshot::channel();
        let server = tokio::spawn(async move {
            let (_socket, _) = listener.accept().await.unwrap();
            let _ = accepted.send(());
            tokio::time::sleep(Duration::from_secs(15)).await;
        });
        let mailer = Arc::new(
            Mailer::from_config(
                &format!("smtp://{address}"),
                "sender@example.test",
                "http://localhost",
                false,
                1,
            )
            .unwrap(),
        );
        let started = std::time::Instant::now();
        let work = mailer.clone();
        let delivery = tokio::spawn(async move {
            work.send(
                MailKind::VerifyEmail,
                "receiver@example.test",
                "fixture-token",
                "en",
            )
            .await
        });
        tokio::time::timeout(Duration::from_secs(2), connected)
            .await
            .unwrap()
            .unwrap();
        assert_eq!(
            mailer
                .send(
                    MailKind::VerifyEmail,
                    "other@example.test",
                    "fixture-token",
                    "en"
                )
                .await,
            Err(MailError::Busy)
        );
        assert!(matches!(
            delivery.await.unwrap(),
            Err(MailError::TimedOut | MailError::Rejected)
        ));
        assert!(started.elapsed() >= Duration::from_secs(9));
        assert!(started.elapsed() < Duration::from_secs(12));
        assert_eq!(mailer.slots.available_permits(), 1);
        server.abort();
    }
}
