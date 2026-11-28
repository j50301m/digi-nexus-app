//! Polite HTTP client for the official sites: fixed UA, retry with backoff,
//! a small inter-request delay, and transparent `cupid` challenge solving.

use crate::cupid;
use anyhow::{Context, Result, anyhow, bail};
use std::sync::Mutex;
use std::time::Duration;

const USER_AGENT: &str = "Mozilla/5.0 (Windows NT 6.1;) Gecko/20100101 Firefox/13.0.1";
// The zh-Hans JSON API drops response bodies fairly often; retry generously.
const MAX_RETRIES: u32 = 5;

fn tls_config(roots: rustls::RootCertStore) -> Result<rustls::ClientConfig> {
    let mut tls = rustls::ClientConfig::builder_with_provider(std::sync::Arc::new(
        rustls::crypto::ring::default_provider(),
    ))
    .with_safe_default_protocol_versions()
    .context("configuring HTTP TLS versions")?
    .with_root_certificates(roots)
    .with_no_client_auth();
    // Preconfigured TLS bypasses reqwest's automatic ALPN setup.
    tls.alpn_protocols = vec![b"h2".to_vec(), b"http/1.1".to_vec()];
    Ok(tls)
}

/// Shared transport policy for the crawler and restriction command; each caller owns its UA
/// and timeout. Keep Mozilla roots/ring rather than adopting the new platform/AWS-LC defaults.
pub fn client_builder() -> Result<reqwest::ClientBuilder> {
    let roots = rustls::RootCertStore {
        roots: webpki_roots::TLS_SERVER_ROOTS.to_vec(),
    };
    Ok(reqwest::Client::builder().tls_backend_preconfigured(tls_config(roots)?))
}

pub struct Fetcher {
    client: reqwest::Client,
    /// Delay before each request, to stay polite.
    delay: Duration,
    /// Solved `CUPID` cookie value, reused once obtained.
    cupid: Mutex<Option<String>>,
}

impl Fetcher {
    pub fn new(delay: Duration) -> Result<Self> {
        let client = client_builder()?
            .user_agent(USER_AGENT)
            .timeout(Duration::from_secs(30))
            .build()
            .context("building http client")?;
        Ok(Self {
            client,
            delay,
            cupid: Mutex::new(None),
        })
    }

    fn cupid_cookie(&self) -> Option<String> {
        self.cupid.lock().unwrap().clone()
    }

    async fn request_raw(&self, url: &str) -> Result<reqwest::Response> {
        tokio::time::sleep(self.delay).await;
        let mut req = self.client.get(url);
        if let Some(c) = self.cupid_cookie() {
            req = req.header(reqwest::header::COOKIE, format!("CUPID={c}"));
        }
        Ok(req.send().await?.error_for_status()?)
    }

    /// GET a page as text, solving the cupid challenge if it appears.
    pub async fn get_text(&self, url: &str) -> Result<String> {
        let mut last_err = None;
        for attempt in 1..=MAX_RETRIES {
            // Body decode (`.text()`) is inside the retry loop on purpose:
            // it fails transiently (truncated/gzip) and must be retried.
            let body = match self.request_raw(url).await {
                Ok(resp) => resp.text().await.map_err(anyhow::Error::from),
                Err(e) => Err(e),
            };
            match body {
                Ok(body) => {
                    if cupid::is_challenge(&body) {
                        match cupid::solve(&body) {
                            Some(c) => {
                                tracing::info!("solved cupid challenge for {url}");
                                *self.cupid.lock().unwrap() = Some(c);
                                last_err =
                                    Some(anyhow!("cupid challenge persisted without content"));
                                continue;
                            }
                            None => bail!("cupid challenge present but unsolved: {url}"),
                        }
                    }
                    return Ok(body);
                }
                Err(e) => {
                    tracing::warn!("GET {url} attempt {attempt} failed: {e}");
                    last_err = Some(e);
                    backoff(attempt).await;
                }
            }
        }
        Err(last_err
            .unwrap_or_else(|| anyhow!("request exhausted without content"))
            .context(format!("GET {url} failed after {MAX_RETRIES} attempts")))
    }

    /// GET binary content (e.g. images). If an HTML cupid page comes back,
    /// solve it and retry.
    pub async fn get_bytes(&self, url: &str) -> Result<Vec<u8>> {
        let mut last_err = None;
        for attempt in 1..=MAX_RETRIES {
            let fetched = match self.request_raw(url).await {
                Ok(resp) => {
                    let is_html = resp
                        .headers()
                        .get(reqwest::header::CONTENT_TYPE)
                        .and_then(|v| v.to_str().ok())
                        .map(|t| t.contains("text/html"))
                        .unwrap_or(false);
                    resp.bytes()
                        .await
                        .map(|b| (is_html, b))
                        .map_err(anyhow::Error::from)
                }
                Err(e) => Err(e),
            };
            match fetched {
                Ok((is_html, bytes)) => {
                    if is_html {
                        let body = String::from_utf8_lossy(&bytes);
                        if cupid::is_challenge(&body)
                            && let Some(c) = cupid::solve(&body)
                        {
                            *self.cupid.lock().unwrap() = Some(c);
                            last_err =
                                Some(anyhow!("cupid challenge persisted without binary content"));
                            continue;
                        }
                        bail!("expected binary but got HTML from {url}");
                    }
                    return Ok(bytes.to_vec());
                }
                Err(e) => {
                    tracing::warn!("GET(bytes) {url} attempt {attempt} failed: {e}");
                    last_err = Some(e);
                    backoff(attempt).await;
                }
            }
        }
        Err(last_err
            .unwrap_or_else(|| anyhow!("request exhausted without binary content"))
            .context(format!("GET {url} failed after {MAX_RETRIES} attempts")))
    }
}

async fn backoff(attempt: u32) {
    // 2s, 4s, 8s, capped at 8s.
    let secs = 2u64.pow(attempt).min(8);
    tokio::time::sleep(Duration::from_secs(secs)).await;
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::{
        io::{AsyncReadExt, AsyncWriteExt},
        net::TcpListener,
        task::JoinHandle,
    };

    const CHALLENGE: &str = r#"<script src="/cupid.js"></script><script>
        a = toNumbers("2b7e151628aed2a6abf7158809cf4f3c");
        b = toNumbers("000102030405060708090a0b0c0d0e0f");
        c = toNumbers("7649abac8119b246cee98e9b12e9197d");</script>"#;
    const COOKIE: &str = "cookie: cupid=6bc1bee22e409f96e93d7e117393172a\r\n";

    fn response(status: u16, headers: &[(&str, &str)], body: &[u8]) -> Vec<u8> {
        let mut text = format!(
            "HTTP/1.1 {status} Test\r\nContent-Length: {}\r\nConnection: close\r\n",
            body.len()
        );
        for (name, value) in headers {
            text.push_str(&format!("{name}: {value}\r\n"));
        }
        let mut bytes = format!("{text}\r\n").into_bytes();
        bytes.extend(body);
        bytes
    }

    async fn server(replies: Vec<Vec<u8>>) -> (String, JoinHandle<Vec<String>>) {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        serve(listener, replies)
    }

    fn serve(listener: TcpListener, replies: Vec<Vec<u8>>) -> (String, JoinHandle<Vec<String>>) {
        let url = format!("http://{}/fixture", listener.local_addr().unwrap());
        let task = tokio::spawn(async move {
            let mut requests = Vec::new();
            for reply in replies {
                let (mut socket, _) = listener.accept().await.unwrap();
                let mut request = Vec::new();
                while !request.ends_with(b"\r\n\r\n") {
                    let byte = socket.read_u8().await.unwrap();
                    request.push(byte);
                    assert!(request.len() < 16384);
                }
                requests.push(String::from_utf8(request).unwrap());
                socket.write_all(&reply).await.unwrap();
                socket.shutdown().await.unwrap();
            }
            requests
        });
        (url, task)
    }

    #[tokio::test]
    async fn challenge_cookie_and_utf8_text_survive_the_retry() {
        let (url, task) = server(vec![
            response(200, &[("Content-Type", "text/html")], CHALLENGE.as_bytes()),
            response(302, &[("Location", "/final")], &[]),
            response(
                200,
                &[("Content-Type", "text/plain; charset=iso-8859-1")],
                "卡片 Card".as_bytes(),
            ),
        ])
        .await;
        let fetcher = Fetcher::new(Duration::ZERO).unwrap();
        assert_eq!(fetcher.get_text(&url).await.unwrap(), "卡片 Card");
        let requests = task.await.unwrap();
        assert_eq!(requests.len(), 3);
        assert!(requests[0].contains(USER_AGENT));
        assert!(
            requests[0]
                .to_ascii_lowercase()
                .contains("accept-encoding: gzip\r\n")
        );
        assert!(!requests[0].to_ascii_lowercase().contains("cookie:"));
        assert!(requests[1].to_ascii_lowercase().contains(COOKIE));
        assert!(requests[2].starts_with("GET /final "));
        assert!(requests[2].to_ascii_lowercase().contains(COOKIE));
    }

    #[tokio::test]
    async fn binary_challenge_returns_the_exact_unmodified_bytes() {
        let bytes = [0, 255, 13, 10, 32];
        let (url, task) = server(vec![
            response(200, &[("Content-Type", "text/html")], CHALLENGE.as_bytes()),
            response(200, &[("Content-Type", "image/png")], &bytes),
        ])
        .await;
        assert_eq!(
            Fetcher::new(Duration::ZERO)
                .unwrap()
                .get_bytes(&url)
                .await
                .unwrap(),
            bytes
        );
        let requests = task.await.unwrap();
        assert_eq!(requests.len(), 2);
        assert!(requests[1].to_ascii_lowercase().contains(COOKIE));
    }

    #[tokio::test]
    async fn repeated_text_challenges_return_an_error_after_five_requests() {
        let reply = response(200, &[("Content-Type", "text/html")], CHALLENGE.as_bytes());
        let (url, task) = server(vec![reply; MAX_RETRIES as usize]).await;
        let result = Fetcher::new(Duration::ZERO).unwrap().get_text(&url).await;
        assert_eq!(task.await.unwrap().len(), 5);
        assert!(
            result.is_err(),
            "challenge exhaustion must not panic or return challenge HTML"
        );
    }

    #[tokio::test]
    async fn repeated_binary_challenges_return_an_error_after_five_requests() {
        let reply = response(200, &[("Content-Type", "text/html")], CHALLENGE.as_bytes());
        let (url, task) = server(vec![reply; MAX_RETRIES as usize]).await;
        let result = Fetcher::new(Duration::ZERO).unwrap().get_bytes(&url).await;
        assert_eq!(task.await.unwrap().len(), 5);
        assert!(
            result.is_err(),
            "challenge exhaustion must not panic or return challenge HTML"
        );
    }

    #[tokio::test]
    async fn unsolved_html_stops_both_methods_without_retrying() {
        for binary in [false, true] {
            let (url, task) = server(vec![response(
                200,
                &[("Content-Type", "text/html")],
                b"<script src='/cupid.js'>toNumbers(</script>",
            )])
            .await;
            let fetcher = Fetcher::new(Duration::ZERO).unwrap();
            let failed = if binary {
                fetcher.get_bytes(&url).await.is_err()
            } else {
                fetcher.get_text(&url).await.is_err()
            };
            assert!(failed);
            assert_eq!(task.await.unwrap().len(), 1);
        }
    }

    #[tokio::test]
    async fn redirect_limit_is_enforced() {
        let (url, task) = server(vec![response(302, &[("Location", "/fixture")], &[]); 20]).await;
        let error = tokio::time::timeout(
            Duration::from_secs(5),
            Fetcher::new(Duration::ZERO).unwrap().request_raw(&url),
        )
        .await
        .unwrap()
        .unwrap_err();
        assert!(
            error
                .downcast_ref::<reqwest::Error>()
                .unwrap()
                .is_redirect()
        );
        task.abort();
    }

    #[tokio::test]
    async fn gzip_body_failures_and_http_statuses_retry_before_returning_text() {
        let gzip = include_bytes!("../tests/fixtures/transport_utf8.txt.gz");
        let (url, task) = server(vec![
            response(503, &[], &[]),
            response(200, &[("Content-Encoding", "gzip")], b"not gzip"),
            response(200, &[("Content-Encoding", "gzip")], gzip),
        ])
        .await;
        assert_eq!(
            Fetcher::new(Duration::ZERO)
                .unwrap()
                .get_text(&url)
                .await
                .unwrap(),
            "卡片 Card\n"
        );
        assert_eq!(task.await.unwrap().len(), 3);
        let (url, task) = server(vec![response(200, &[("Content-Encoding", "gzip")], gzip)]).await;
        assert_eq!(
            Fetcher::new(Duration::ZERO)
                .unwrap()
                .get_bytes(&url)
                .await
                .unwrap(),
            "卡片 Card\n".as_bytes()
        );
        assert_eq!(task.await.unwrap().len(), 1);
    }

    #[tokio::test]
    async fn a_redirect_to_a_different_host_removes_the_challenge_cookie() {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let next = format!(
            "http://localhost:{}/final",
            listener.local_addr().unwrap().port()
        );
        let (url, task) = serve(
            listener,
            vec![
                response(200, &[("Content-Type", "text/html")], CHALLENGE.as_bytes()),
                response(302, &[("Location", &next)], &[]),
                response(200, &[], b"redirected"),
            ],
        );
        assert_eq!(
            Fetcher::new(Duration::ZERO)
                .unwrap()
                .get_text(&url)
                .await
                .unwrap(),
            "redirected"
        );
        let requests = task.await.unwrap();
        assert_eq!(requests.len(), 3);
        assert!(requests[1].to_ascii_lowercase().contains(COOKIE));
        assert!(!requests[2].to_ascii_lowercase().contains("cookie:"));
    }

    #[tokio::test]
    async fn environment_proxy_and_no_proxy_keep_their_existing_meaning() {
        // Each child owns its proxy environment; parallel tests never mutate process globals.
        if let Ok(url) = std::env::var("DTCG_PROXY_CHILD_URL") {
            let body = Fetcher::new(Duration::ZERO)
                .unwrap()
                .get_text(&url)
                .await
                .unwrap();
            assert_eq!(body, std::env::var("DTCG_PROXY_CHILD_BODY").unwrap());
            return;
        }
        for bypass in [false, true] {
            let (proxy, proxy_task) = server(vec![response(200, &[], b"proxy reached")]).await;
            let (origin, origin_task) = server(vec![response(200, &[], b"origin reached")]).await;
            let mut child = tokio::process::Command::new(std::env::current_exe().unwrap());
            child.args([
                "--exact",
                "fetch::tests::environment_proxy_and_no_proxy_keep_their_existing_meaning",
            ]);
            for name in [
                "HTTP_PROXY",
                "http_proxy",
                "HTTPS_PROXY",
                "https_proxy",
                "ALL_PROXY",
                "all_proxy",
                "NO_PROXY",
                "no_proxy",
            ] {
                child.env_remove(name);
            }
            child
                .env("http_proxy", &proxy)
                .env("NO_PROXY", if bypass { "127.0.0.1" } else { "" })
                .env(
                    "DTCG_PROXY_CHILD_URL",
                    if bypass {
                        &origin
                    } else {
                        "http://origin.invalid/card"
                    },
                )
                .env(
                    "DTCG_PROXY_CHILD_BODY",
                    if bypass {
                        "origin reached"
                    } else {
                        "proxy reached"
                    },
                )
                .kill_on_drop(true);
            let result = tokio::time::timeout(Duration::from_secs(10), child.output())
                .await
                .unwrap()
                .unwrap();
            assert!(
                result.status.success(),
                "child output: {} {}",
                String::from_utf8_lossy(&result.stdout),
                String::from_utf8_lossy(&result.stderr)
            );
            if bypass {
                assert_eq!(origin_task.await.unwrap().len(), 1);
                assert!(!proxy_task.is_finished());
                proxy_task.abort();
            } else {
                let requests = proxy_task.await.unwrap();
                assert_eq!(requests.len(), 1);
                assert!(requests[0].starts_with("GET http://origin.invalid/card "));
                origin_task.abort();
            }
        }
    }

    #[tokio::test]
    async fn the_production_request_timeout_is_retained() {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let url = format!("http://{}/slow", listener.local_addr().unwrap());
        let task = tokio::spawn(async move {
            let (_socket, _) = listener.accept().await.unwrap();
            tokio::time::sleep(Duration::from_secs(40)).await;
        });
        let start = std::time::Instant::now();
        let error = tokio::time::timeout(
            Duration::from_secs(35),
            Fetcher::new(Duration::ZERO).unwrap().request_raw(&url),
        )
        .await
        .unwrap()
        .unwrap_err();
        assert!(error.downcast_ref::<reqwest::Error>().unwrap().is_timeout());
        assert!(start.elapsed() >= Duration::from_secs(29));
        task.abort();
    }

    fn trusted_client() -> reqwest::ClientBuilder {
        use rustls::pki_types::{CertificateDer, pem::PemObject};
        let mut roots = rustls::RootCertStore::empty();
        roots
            .add(
                CertificateDer::from_pem_slice(include_bytes!(
                    "../tests/fixtures/transport_tls_cert.pem"
                ))
                .unwrap(),
            )
            .unwrap();
        reqwest::Client::builder()
            .tls_backend_preconfigured(tls_config(roots).unwrap())
            .no_proxy()
    }

    async fn tls_server() -> (std::net::SocketAddr, JoinHandle<Result<Vec<u8>>>) {
        use rustls::pki_types::{CertificateDer, PrivateKeyDer, pem::PemObject};
        let cert = CertificateDer::from_pem_slice(include_bytes!(
            "../tests/fixtures/transport_tls_cert.pem"
        ))
        .unwrap();
        let key = PrivateKeyDer::from_pem_slice(include_bytes!(
            "../tests/fixtures/transport_tls_key.pem"
        ))
        .unwrap();
        let mut config = rustls::ServerConfig::builder_with_provider(std::sync::Arc::new(
            rustls::crypto::ring::default_provider(),
        ))
        .with_safe_default_protocol_versions()
        .unwrap()
        .with_no_client_auth()
        .with_single_cert(vec![cert], key)
        .unwrap();
        config.alpn_protocols = vec![b"h2".to_vec()];
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap();
        let task = tokio::spawn(async move {
            let (socket, _) = listener.accept().await?;
            let tls = tokio_rustls::TlsAcceptor::from(std::sync::Arc::new(config))
                .accept(socket)
                .await?;
            let alpn = tls.get_ref().1.alpn_protocol().unwrap_or_default().to_vec();
            let mut connection = h2::server::handshake(tls).await?;
            let (request, mut response) = connection.accept().await.context("HTTP2 request")??;
            assert_eq!(request.uri().path(), "/tls");
            response.send_response(http::Response::builder().status(200).body(())?, true)?;
            // Poll the connection to flush the response until the client's pool is dropped.
            while connection.accept().await.is_some() {}
            Ok(alpn)
        });
        (address, task)
    }

    #[tokio::test]
    async fn tls_negotiates_http2_with_a_valid_explicit_test_root() {
        let (address, task) = tls_server().await;
        let client = trusted_client().build().unwrap();
        let reply = tokio::time::timeout(
            Duration::from_secs(5),
            client.get(format!("https://{address}/tls")).send(),
        )
        .await
        .unwrap()
        .unwrap();
        assert_eq!(reply.version(), reqwest::Version::HTTP_2);
        assert_eq!(reply.status(), 200);
        assert_eq!(reply.text().await.unwrap(), "");
        drop(client);
        assert_eq!(
            tokio::time::timeout(Duration::from_secs(5), task)
                .await
                .unwrap()
                .unwrap()
                .unwrap(),
            b"h2"
        );
    }

    #[tokio::test]
    async fn the_production_tls_policy_rejects_untrusted_certificates() {
        let (address, task) = tls_server().await;
        let failure = tokio::time::timeout(
            Duration::from_secs(5),
            Fetcher::new(Duration::ZERO)
                .unwrap()
                .request_raw(&format!("https://{address}/tls")),
        )
        .await
        .unwrap()
        .unwrap_err();
        assert!(
            format!("{failure:#}")
                .to_ascii_lowercase()
                .contains("certificate")
        );
        assert!(task.await.unwrap().is_err());
    }

    #[tokio::test]
    async fn a_trusted_certificate_does_not_bypass_hostname_validation() {
        let (address, task) = tls_server().await;
        let client = trusted_client()
            .resolve("wrong.invalid", address)
            .build()
            .unwrap();
        let failure = tokio::time::timeout(
            Duration::from_secs(5),
            client
                .get(format!("https://wrong.invalid:{}/tls", address.port()))
                .send(),
        )
        .await
        .unwrap()
        .unwrap_err();
        assert!(format!("{failure:?}").to_ascii_lowercase().contains("cert"));
        assert!(task.await.unwrap().is_err());
    }

    #[tokio::test]
    async fn authenticated_proxy_connect_preserves_verified_tls_and_http2() {
        let (origin, origin_task) = tls_server().await;
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let proxy_url = format!("http://{}", listener.local_addr().unwrap());
        let proxy_task = tokio::spawn(async move {
            let (mut socket, _) = listener.accept().await.unwrap();
            let mut request = Vec::new();
            while !request.ends_with(b"\r\n\r\n") {
                request.push(socket.read_u8().await.unwrap());
                assert!(request.len() < 16384);
            }
            let mut upstream = tokio::net::TcpStream::connect(origin).await.unwrap();
            socket
                .write_all(b"HTTP/1.1 200 Connection Established\r\n\r\n")
                .await
                .unwrap();
            tokio::io::copy_bidirectional(&mut socket, &mut upstream)
                .await
                .unwrap();
            String::from_utf8(request).unwrap()
        });
        let proxy = reqwest::Proxy::all(proxy_url)
            .unwrap()
            .basic_auth("fixture", "pass");
        let client = trusted_client().proxy(proxy).build().unwrap();
        let response = tokio::time::timeout(
            Duration::from_secs(5),
            client.get(format!("https://{origin}/tls")).send(),
        )
        .await
        .unwrap()
        .unwrap();
        assert_eq!(response.version(), reqwest::Version::HTTP_2);
        assert_eq!(response.status(), 200);
        assert_eq!(response.text().await.unwrap(), "");
        drop(client);
        assert_eq!(
            tokio::time::timeout(Duration::from_secs(5), origin_task)
                .await
                .unwrap()
                .unwrap()
                .unwrap(),
            b"h2"
        );
        let request = tokio::time::timeout(Duration::from_secs(5), proxy_task)
            .await
            .unwrap()
            .unwrap();
        assert!(request.starts_with(&format!("CONNECT {origin} HTTP/1.1\r\n")));
        assert!(
            request
                .to_ascii_lowercase()
                .contains("proxy-authorization: basic zml4dhvyztpwyxnz\r\n")
        );
    }
}
