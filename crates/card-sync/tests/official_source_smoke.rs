//! Explicit, bounded official-source validation. All captures and parsed output stay in the
//! caller's temporary directory; this test never invokes synchronization, a DB or an index.

use std::{
    path::{Path, PathBuf},
    time::Duration,
};

use anyhow::{Context, Result, bail};
use card_sync::{
    cn_api,
    errata::ErrataIndex,
    fetch::Fetcher,
    parser::{self, ParserKind},
    site::Site,
};
use domain::Language;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

fn records(name: &str, body: &str, url: &str) -> Result<Value> {
    if name == "errata" {
        let index = ErrataIndex::parse(body);
        if index.is_empty() {
            bail!("empty errata index");
        }
        return Ok(json!(index.numbers().collect::<Vec<_>>()));
    }
    if name == "zh-Hans" {
        let (cards, pages) = cn_api::parse_page(body)?;
        if cards.is_empty() {
            bail!("empty first CN page");
        }
        return Ok(json!({"pages": pages, "cards": cards}));
    }
    let kind = match name {
        "en" => ParserKind::PopupCol(parser::EN),
        "ja" => ParserKind::PopupCol(parser::JA),
        "zh-Hant" => ParserKind::CardDetail,
        _ => bail!("unknown fixed source"),
    };
    let cards = parser::parse_cards(body, &kind, name, Some(url));
    if cards.is_empty() {
        bail!("no card faces in current source");
    }
    Ok(serde_json::to_value(cards)?)
}

fn write_json(path: &Path, value: &Value) {
    std::fs::write(path, serde_json::to_vec_pretty(value).unwrap()).unwrap();
}

#[tokio::test]
#[ignore = "bounded live official GETs; requires explicit DTCG_HTTP_SMOKE_OUT temporary directory"]
async fn capture_bounded_official_sources() {
    let out =
        PathBuf::from(std::env::var_os("DTCG_HTTP_SMOKE_OUT").expect("temporary output directory"));
    std::fs::create_dir_all(&out).unwrap();
    let fetcher = Fetcher::new(Duration::from_secs(1)).unwrap();
    let sources = [
        ("en", Site::for_lang(Language::En).set_url(522025)),
        ("ja", Site::for_lang(Language::Ja).set_url(503038)),
        ("zh-Hant", Site::for_lang(Language::ZhHant).set_url(507038)),
        ("zh-Hans", cn_api::page_url(1, 1)),
        ("errata", card_sync::errata::INDEX_URL.into()),
    ];
    let mut manifest = Vec::new();
    let mut image = None;
    for (name, url) in sources {
        let fetched = tokio::time::timeout(Duration::from_secs(60), fetcher.get_text(&url)).await;
        let result = async {
            let body = fetched.context("source validation deadline")??;
            std::fs::write(out.join(format!("{name}.body")), &body)?;
            let parsed = records(name, &body, &url)?;
            if name == "en" {
                image = parsed.as_array().and_then(|cards| cards.first()).and_then(|card| card["image_src"].as_str()).map(|src| Site::for_lang(Language::En).resolve_image(src));
            }
            write_json(&out.join(format!("{name}.parsed.json")), &parsed);
            Ok::<_, anyhow::Error>(json!({"name": name, "url": url, "ok": true, "decoded_body_sha256": hex::encode(Sha256::digest(body.as_bytes()))}))
        }.await;
        manifest.push(match result {
            Ok(row) => row,
            Err(error) => {
                json!({"name": name, "url": url, "ok": false, "error": format!("{error:#}")})
            }
        });
        write_json(&out.join("manifest.json"), &json!(manifest));
    }
    if let Some(url) = image {
        let result = tokio::time::timeout(Duration::from_secs(60), fetcher.get_bytes(&url)).await;
        match result {
            Ok(Ok(bytes)) if !bytes.is_empty() => {
                std::fs::write(out.join("image.bin"), &bytes).unwrap();
                manifest.push(json!({"name": "image", "url": url, "ok": true, "bytes": bytes.len(), "sha256": hex::encode(Sha256::digest(&bytes))}));
            }
            other => manifest.push(
                json!({"name": "image", "url": url, "ok": false, "error": format!("{other:?}")}),
            ),
        }
    } else {
        manifest
            .push(json!({"name": "image", "ok": false, "error": "no image in the English source"}));
    }
    write_json(&out.join("manifest.json"), &json!(manifest));
    assert!(
        manifest.iter().all(|row| row["ok"] == true),
        "official-source failures are recorded in {}",
        out.display()
    );
}

#[test]
#[ignore = "requires original client captures in DTCG_HTTP_SMOKE_BASELINE; no network requests"]
fn captured_live_bodies_keep_their_original_parsed_records() {
    let out = PathBuf::from(
        std::env::var_os("DTCG_HTTP_SMOKE_BASELINE").expect("old client capture directory"),
    );
    let manifest: Vec<Value> =
        serde_json::from_slice(&std::fs::read(out.join("manifest.json")).unwrap()).unwrap();
    let mut checked = 0;
    for row in manifest {
        if row["name"] == "image" {
            continue;
        }
        assert_eq!(
            row["ok"], true,
            "a failed original capture cannot be treated as a positive control"
        );
        let name = row["name"].as_str().unwrap();
        let body = std::fs::read_to_string(out.join(format!("{name}.body"))).unwrap();
        assert_eq!(
            hex::encode(Sha256::digest(body.as_bytes())),
            row["decoded_body_sha256"]
        );
        let expected: Value = serde_json::from_slice(
            &std::fs::read(out.join(format!("{name}.parsed.json"))).unwrap(),
        )
        .unwrap();
        assert_eq!(
            records(name, &body, row["url"].as_str().unwrap()).unwrap(),
            expected,
            "{name}: all ordered fields from the original live body"
        );
        checked += 1;
    }
    assert_eq!(
        checked, 5,
        "every required language and errata source must be compared"
    );
}
