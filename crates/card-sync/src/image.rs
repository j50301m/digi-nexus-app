//! Download official card images to local storage.
//!
//! Stored at `<storage>/cards/<lang>/<filename>`; the DB keeps the path
//! relative to the storage dir (e.g. `cards/en/BT18-001.png`). Existing files
//! are not re-downloaded, which keeps reruns fast and polite.

use crate::{fetch::Fetcher, site, site::Site};
use anyhow::{Result, anyhow};
use std::path::Path;

/// Download the image for `image_src` (a relative src from the page) and
/// return its storage-relative path, or `None` if there is no usable src.
pub async fn download(
    fetcher: &Fetcher,
    site: &Site,
    storage_dir: &Path,
    image_src: &str,
) -> Result<Option<String>> {
    let abs = site.resolve_image(image_src);
    let Some(filename) = site::image_filename(&abs) else {
        return Ok(None);
    };
    if filename.starts_with("noimage") {
        return Ok(None);
    }

    let rel = format!("cards/{}/{}", site.lang_code(), filename);
    let dest = storage_dir.join(&rel);
    if dest.exists() {
        return Ok(Some(rel));
    }

    let bytes = fetcher.get_bytes(&abs).await?;
    let parent = dest
        .parent()
        .ok_or_else(|| anyhow!("no parent dir for {}", dest.display()))?;
    tokio::fs::create_dir_all(parent).await?;
    tokio::fs::write(&dest, &bytes).await?;
    Ok(Some(rel))
}
