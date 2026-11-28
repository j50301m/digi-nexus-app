//! `restriction-sync` — regenerate the checked-in official restriction snapshot
//! (`crates/restriction/data/restriction_list.json`) from the official JP page.
//!
//! Run from the repo root when the official list changes (the `/update-game-rule` skill
//! drives this): `cargo run -p card-sync --bin restriction-sync` — then review the JSON
//! diff with git and commit. Fail-closed: any parse anomaly aborts without writing.
//!
//! Source of truth: the 「現在適用されているカード一覧」 (currently applied) section of
//! <https://digimoncard.com/rule/restriction_card/> — three categories:
//! 禁止カード (banned) / 制限カード（１） (limited to 1) / 禁止ペア (banned pairs).

use std::collections::BTreeMap;

use anyhow::{Context, bail};
use regex::Regex;
use restriction::{BannedPair, RestrictionList};

const SOURCE: &str = "https://digimoncard.com/rule/restriction_card/";
const DEFAULT_OUT: &str = "crates/restriction/data/restriction_list.json";

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let out_path = std::env::args()
        .nth(1)
        .unwrap_or_else(|| DEFAULT_OUT.to_string());

    let html = card_sync::fetch::client_builder()?
        .build()
        .context("building restriction HTTP client")?
        .get(SOURCE)
        .header(
            "User-Agent",
            "Mozilla/5.0 (dtcg-simulator restriction-sync)",
        )
        .send()
        .await
        .context("fetch restriction page")?
        .error_for_status()
        .context("restriction page status")?
        .text()
        .await
        .context("read restriction page body")?;

    let list = parse(&html).context("parse restriction page")?;

    let json = serde_json::to_string_pretty(&list).context("serialize snapshot")?;
    std::fs::write(&out_path, format!("{json}\n")).with_context(|| format!("write {out_path}"))?;
    println!(
        "wrote {out_path}: {} banned, {} limited, {} pairs (effective {})",
        list.banned.len(),
        list.limited.len(),
        list.banned_pairs.len(),
        list.effective,
    );
    println!("review the diff (git diff {out_path}) before committing.");
    Ok(())
}

/// Parse the currently-applied section into a snapshot. Pure — unit-tested against a saved
/// copy of the real page so official markup drift fails the build loudly, not silently.
fn parse(html: &str) -> anyhow::Result<RestrictionList> {
    // The currently-applied list is the LAST 「現在適用されているカード一覧」 heading;
    // everything above it is the chronological announcement history.
    let cur = html
        .rfind("現在適用されているカード一覧")
        .context("「現在適用されているカード一覧」section not found — page layout changed?")?;
    let seg = &html[cur..];
    let seg = &seg[..seg.find("お問い合わせ").unwrap_or(seg.len())];

    let heading = Regex::new(r"<h5[^>]*>(?s)(.*?)</h5>").context("heading regex")?;
    let card_num = Regex::new(r#"<span class="num">([^<]+)</span>"#).context("num regex")?;
    let number_token = Regex::new(r"\b[A-Z]+[0-9]*-[0-9]{1,3}\b").context("token regex")?;

    // Locate each category's block: from its heading to the next h5 (or segment end).
    let mut blocks: Vec<(String, &str)> = Vec::new();
    let marks: Vec<(usize, usize, String)> = heading
        .captures_iter(seg)
        .filter_map(|c| {
            let m = c.get(0)?;
            let title = strip_tags(c.get(1)?.as_str());
            Some((m.start(), m.end(), title))
        })
        .collect();
    for (i, (_, end, title)) in marks.iter().enumerate() {
        let stop = marks.get(i + 1).map_or(seg.len(), |n| n.0);
        blocks.push((title.clone(), &seg[*end..stop]));
    }

    let mut banned: Vec<String> = Vec::new();
    let mut limited: BTreeMap<String, u32> = BTreeMap::new();
    let mut banned_pairs: Vec<BannedPair> = Vec::new();

    for (title, block) in &blocks {
        if title.starts_with("禁止ペア") {
            banned_pairs.extend(parse_pairs(block, &number_token)?);
        } else if title.starts_with("禁止カード") {
            banned.extend(card_num.captures_iter(block).map(|c| c[1].to_string()));
        } else if title.starts_with("制限カード") {
            // Only the （１） category exists today; a new limit value would change the
            // heading and must be looked at by a human — fail loudly instead of guessing.
            if !title.contains("（１）") {
                bail!("unknown 制限カード heading variant: {title}");
            }
            for c in card_num.captures_iter(block) {
                limited.insert(c[1].to_string(), 1);
            }
        } else {
            // Fail-closed: a NEW category in the currently-applied section must abort —
            // silently skipping it would ship an incomplete snapshot that still passes
            // the count floors below.
            bail!("unrecognized restriction category heading: {title}");
        }
    }

    // Fail-closed sanity: an official redesign must abort, not produce an empty allowlist.
    if banned.is_empty() || limited.len() < 30 || banned_pairs.is_empty() {
        bail!(
            "suspicious parse: {} banned / {} limited / {} pairs — page layout changed?",
            banned.len(),
            limited.len(),
            banned_pairs.len()
        );
    }
    for n in banned.iter().chain(limited.keys()) {
        if !number_token.is_match(n) {
            bail!("malformed card number {n:?}");
        }
    }
    banned.sort();
    banned.dedup();

    Ok(RestrictionList {
        source: SOURCE.to_string(),
        region: "jp".to_string(),
        effective: latest_effective(html)?,
        fetched: today(),
        banned,
        limited,
        banned_pairs,
    })
}

/// Pairs render as plain text: `A：対象カード ・NUM name … B：対象カード ・NUM …`,
/// repeated once per pair. Split on the `A` markers, then within each chunk on the `B` marker.
fn parse_pairs(block: &str, number_token: &Regex) -> anyhow::Result<Vec<BannedPair>> {
    let text = strip_tags(block);
    let a_marker = Regex::new(r"[AＡ]\s*[:：]").context("A marker regex")?;
    let b_marker = Regex::new(r"[BＢ]\s*[:：]").context("B marker regex")?;
    let mut out = Vec::new();
    let starts: Vec<usize> = a_marker.find_iter(&text).map(|m| m.start()).collect();
    for (i, &s) in starts.iter().enumerate() {
        let chunk = &text[s..*starts.get(i + 1).unwrap_or(&text.len())];
        let Some(b) = b_marker.find(chunk) else {
            bail!("banned-pair chunk without a B side: {chunk:.80}");
        };
        let side = |s: &str| -> Vec<String> {
            number_token
                .find_iter(s)
                .map(|m| m.as_str().to_string())
                .collect()
        };
        let (a_nums, b_nums) = (side(&chunk[..b.start()]), side(&chunk[b.end()..]));
        if a_nums.is_empty() || b_nums.is_empty() {
            bail!("banned-pair chunk with an empty side: {chunk:.120}");
        }
        out.push(BannedPair {
            a: a_nums,
            b: b_nums,
        });
    }
    Ok(out)
}

/// The date the currently-applied list last changed: the newest announcement-heading date
/// on the page that is not in the future (upcoming announcements are listed before they
/// apply). Scoped to <h4> headings so a stray dated string elsewhere (footer, ad copy on a
/// future redesign) can never silently become the reported effective date.
fn latest_effective(html: &str) -> anyhow::Result<String> {
    let h4 = Regex::new(r"<h4[^>]*>(?s)(.*?)</h4>").context("h4 regex")?;
    let headings: String = h4
        .captures_iter(html)
        .filter_map(|c| c.get(1).map(|m| m.as_str()))
        .collect::<Vec<_>>()
        .join("\n");
    let date = Regex::new(r"(\d{4})年(\d{1,2})月(\d{1,2})日").context("date regex")?;
    let today = today();
    let mut best: Option<String> = None;
    for c in date.captures_iter(&headings) {
        let (y, m, d) = (&c[1], &c[2], &c[3]);
        let (Ok(m), Ok(d)) = (m.parse::<u32>(), d.parse::<u32>()) else {
            continue;
        };
        let iso = format!("{y}-{m:02}-{d:02}");
        if iso <= today && best.as_deref().is_none_or(|b| iso.as_str() > b) {
            best = Some(iso);
        }
    }
    best.context("no effective date found on the page")
}

fn today() -> String {
    chrono::Local::now().format("%Y-%m-%d").to_string()
}

fn strip_tags(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut in_tag = false;
    for ch in s.chars() {
        match ch {
            '<' => in_tag = true,
            '>' => in_tag = false,
            c if !in_tag => out.push(c),
            _ => {}
        }
    }
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    // A structural miniature of the real page (headings + card markup verbatim).
    const SAMPLE: &str = r#"
      <h4>2026年4月4日 ～ 禁止・制限となるカード</h4>
      <h2>現在適用されているカード一覧</h2>
      <h5 class="minTit">禁止ペア：Aが入っているデッキには、Bのカードを組み合わせてデッキを構築できない。</h5>
      <p>A：対象カード</p><ul><li>・EX2-007 マザー デ・リーパー</li></ul>
      <p>B：対象カード</p><ul><li>・EX7-064 風真照人</li></ul>
      <p>A：対象カード</p><ul><li>・BT20-037 カオスモン：ヴァロドゥルアーム</li></ul>
      <p>B：対象カード</p><ul><li>・BT17-035 タオモン</li><li>・EX8-037 サクヤモンX抗体</li></ul>
      <h5 class="minTit">禁止カード：デッキに入れられないカード</h5>
      <dl><dd class="cardName"><span class="num">BT5-109</span>究極合体デジモンへの融合！</dd></dl>
      <h5 class="minTit">制限カード（１）：デッキに一枚しか入れることができないカード</h5>
      LIMITED_CARDS
      <h4>お問い合わせ先</h4>
    "#;

    fn sample() -> String {
        // 30+ limited entries so the fail-closed floor passes.
        let cards: String = (1..=32)
            .map(|i| format!(r#"<dd class="cardName"><span class="num">BT1-{i:03}</span>x</dd>"#))
            .collect();
        SAMPLE.replace("LIMITED_CARDS", &cards)
    }

    #[test]
    fn parses_all_three_categories() {
        let list = parse(&sample())
            .map_err(|e| e.to_string())
            .unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(list.banned, vec!["BT5-109"]);
        assert_eq!(list.limited.len(), 32);
        assert_eq!(list.limited.get("BT1-001"), Some(&1));
        assert_eq!(
            list.banned_pairs,
            vec![
                BannedPair {
                    a: vec!["EX2-007".into()],
                    b: vec!["EX7-064".into()]
                },
                BannedPair {
                    a: vec!["BT20-037".into()],
                    b: vec!["BT17-035".into(), "EX8-037".into()]
                },
            ]
        );
        assert_eq!(list.effective, "2026-04-04");
    }

    #[test]
    fn empty_page_fails_closed() {
        assert!(parse("<h2>現在適用されているカード一覧</h2>").is_err());
        assert!(parse("<p>nothing</p>").is_err());
    }
}
