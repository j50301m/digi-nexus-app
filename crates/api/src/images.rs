//! Serve card images without exposing the rest of working storage.

use std::path::PathBuf;

use axum::Router;
use axum::body::Body;
use axum::extract::{Path, Request, State};
use axum::http::StatusCode;
use axum::response::Response;
use axum::routing::get;
use tower_http::services::ServeFile;

pub(crate) fn routes<S: Clone + Send + Sync + 'static>(storage_dir: PathBuf) -> Router<S> {
    Router::new()
        .route("/images/cards/{language}/{filename}", get(image))
        .with_state(storage_dir.join("cards"))
}

fn image_extension(path: &std::path::Path) -> bool {
    path.extension()
        .and_then(|ext| ext.to_str())
        .is_some_and(|ext| {
            matches!(
                ext.to_ascii_lowercase().as_str(),
                "png" | "jpg" | "jpeg" | "webp" | "gif"
            )
        })
}

async fn image(
    State(root): State<PathBuf>,
    Path((language, filename)): Path<(String, String)>,
    request: Request,
) -> Result<Response, StatusCode> {
    let missing = StatusCode::NOT_FOUND;
    if !matches!(language.as_str(), "en" | "ja" | "zh-Hant" | "zh-Hans")
        || filename.is_empty()
        || filename
            .chars()
            .any(|c| c == '/' || c == '\\' || c.is_control())
        || !image_extension(std::path::Path::new(&filename))
    {
        return Err(missing);
    }
    let root = tokio::fs::canonicalize(root).await.map_err(|_| missing)?;
    let path = tokio::fs::canonicalize(root.join(language).join(filename))
        .await
        .map_err(|_| missing)?;
    if !path.starts_with(&root) || !image_extension(&path) {
        return Err(missing);
    }
    let response = ServeFile::new(path)
        .try_call(request)
        .await
        .map_err(|_| missing)?;
    Ok(response.map(Body::new))
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::http::{Method, Request};
    use tower::ServiceExt;
    use tower_http::services::ServeDir;

    async fn request(app: &Router, method: Method, path: &str) -> Response {
        app.clone()
            .oneshot(
                Request::builder()
                    .method(method)
                    .uri(path)
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap()
    }

    #[tokio::test]
    async fn image_routes_preserve_files_and_reject_storage_data() {
        let root = std::env::temp_dir().join(format!("card-images-{}", uuid::Uuid::new_v4()));
        let private = b"PRIVATE-SYNTHETIC-CORPUS";
        let bytes = b"\x89PNG\r\n\x1a\nsynthetic-image";
        for language in ["en", "ja", "zh-Hant", "zh-Hans"] {
            tokio::fs::create_dir_all(root.join("cards").join(language))
                .await
                .unwrap();
            tokio::fs::write(
                root.join("cards").join(language).join("TEST-001.png"),
                bytes,
            )
            .await
            .unwrap();
        }
        tokio::fs::write(root.join("cards.jsonl"), private)
            .await
            .unwrap();
        tokio::fs::create_dir(root.join("account-erasures"))
            .await
            .unwrap();
        tokio::fs::write(root.join("account-erasures/record.json"), private)
            .await
            .unwrap();
        tokio::fs::write(root.join("cards/en/corpus.json"), private)
            .await
            .unwrap();
        tokio::fs::write(root.join("cards/zh-Hans/stc4-02_D%E6%BA%90.png"), bytes)
            .await
            .unwrap();
        tokio::fs::write(root.join("cards/ja/テスト.png"), bytes)
            .await
            .unwrap();

        let previous = Router::new().nest_service("/images", ServeDir::new(&root));
        let leaked = request(&previous, Method::GET, "/images/cards.jsonl").await;
        assert_eq!(leaked.status(), StatusCode::OK);
        assert_eq!(
            &axum::body::to_bytes(leaked.into_body(), 1024)
                .await
                .unwrap()[..],
            private
        );

        let app: Router = routes(root.clone());
        assert_eq!(
            request(
                &previous,
                Method::GET,
                "/images/account-erasures/record.json"
            )
            .await
            .status(),
            StatusCode::OK
        );
        for path in [
            "/images/cards/en/TEST-001.png",
            "/images/cards/ja/TEST-001.png",
            "/images/cards/zh-Hant/TEST-001.png",
            "/images/cards/zh-Hans/TEST-001.png",
            "/images/cards/zh-Hans/stc4-02_D%25E6%25BA%2590.png",
            "/images/cards/ja/%E3%83%86%E3%82%B9%E3%83%88.png",
        ] {
            assert_eq!(
                request(&previous, Method::GET, path).await.status(),
                StatusCode::OK
            );
            let displayed = request(&app, Method::GET, path).await;
            assert_eq!(displayed.status(), StatusCode::OK, "{path}");
            assert_eq!(displayed.headers()["content-type"], "image/png");
            assert_eq!(
                &axum::body::to_bytes(displayed.into_body(), 1024)
                    .await
                    .unwrap()[..],
                bytes
            );
        }
        let head = request(&app, Method::HEAD, "/images/cards/en/TEST-001.png").await;
        assert_eq!(head.status(), StatusCode::OK);
        assert!(
            axum::body::to_bytes(head.into_body(), 1024)
                .await
                .unwrap()
                .is_empty()
        );
        let range = app
            .clone()
            .oneshot(
                Request::get("/images/cards/en/TEST-001.png")
                    .header("range", "bytes=0-7")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(range.status(), StatusCode::PARTIAL_CONTENT);
        assert_eq!(
            &axum::body::to_bytes(range.into_body(), 1024).await.unwrap()[..],
            &bytes[..8]
        );
        for path in [
            "/images/cards.jsonl",
            "/images/account-erasures/record.json",
            "/images/cards/en/%2e%2e%2f%2e%2e%2faccount-erasures%2frecord.json",
            "/images/cards/en/corpus.json",
            "/images/cards/en/%2e%2e%2fcards.jsonl",
            "/images/cards/en/TEST-001.png/extra",
            "/images/cards/en/missing.png",
            "/images/cards/en/x.svg",
            "/images/cards/en",
            "/images/cards/en/%5csecret.png",
        ] {
            assert!(
                !request(&app, Method::GET, path).await.status().is_success(),
                "{path}"
            );
        }
        #[cfg(unix)]
        {
            std::os::unix::fs::symlink(root.join("cards.jsonl"), root.join("cards/en/escape.png"))
                .unwrap();
            std::os::unix::fs::symlink(
                root.join("cards/en/corpus.json"),
                root.join("cards/en/corpus.png"),
            )
            .unwrap();
            tokio::fs::write(root.join("outside.png"), bytes)
                .await
                .unwrap();
            std::os::unix::fs::symlink(root.join("outside.png"), root.join("cards/en/outside.png"))
                .unwrap();
            std::os::unix::fs::symlink(
                root.join("account-erasures/record.json"),
                root.join("cards/en/erasure.png"),
            )
            .unwrap();
            for file in ["escape.png", "corpus.png", "outside.png", "erasure.png"] {
                assert_eq!(
                    request(&app, Method::GET, &format!("/images/cards/en/{file}"))
                        .await
                        .status(),
                    StatusCode::NOT_FOUND
                );
            }
        }
        tokio::fs::remove_dir_all(root).await.unwrap();
        assert_eq!(
            request(&app, Method::GET, "/images/cards/en/TEST-001.png")
                .await
                .status(),
            StatusCode::NOT_FOUND
        );
    }
}
