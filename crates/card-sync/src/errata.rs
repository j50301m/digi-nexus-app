//! The official errata index, and the annotation it adds to the disagreement report.
//!
//! Two faces of one number that disagree on a language-neutral field always mean the site has a
//! data-entry error, and the report exists because only a human can say which face carries it.
//! There are two causes and they point opposite ways: a typo on the newer printing (the common
//! one, so the unmarked face is right), or an errata that the newer printing carries and the
//! older page was never updated to reflect (the tagged face is right). This module supplies the
//! evidence that tells those apart, so a human is not left guessing. See `ADR-0006 in docs/architecture.md`.

use crate::disagreement::Disagreement;
use crate::fetch::Fetcher;
use anyhow::{Context, Result};
use regex::Regex;
use scraper::{ElementRef, Html};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

pub const INDEX_URL: &str = "https://world.digimoncard.com/rule/errata_card/index.php";

/// How long a cached copy is trusted, matching `tools/dtcg-card-qa.py`'s own page cache. The
/// index gains an entry a few times a year, and a crawl must not turn into a second request to
/// a page that has not moved.
const CACHE_TTL: Duration = Duration::from_secs(7 * 24 * 3600);

/// Every card number the official errata index names.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ErrataIndex {
    numbers: BTreeSet<String>,
}

impl ErrataIndex {
    /// Build from a known list — the injection point for tests, which must never reach the
    /// network to decide what the index says.
    pub fn from_numbers<I, S>(numbers: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        Self {
            numbers: numbers.into_iter().map(Into::into).collect(),
        }
    }

    pub fn contains(&self, card_number: &str) -> bool {
        self.numbers.contains(card_number)
    }

    pub fn len(&self) -> usize {
        self.numbers.len()
    }

    pub fn is_empty(&self) -> bool {
        self.numbers.is_empty()
    }

    pub fn numbers(&self) -> impl Iterator<Item = &str> {
        self.numbers.iter().map(String::as_str)
    }

    /// Read the index page.
    ///
    /// The card numbers come from each entry's HEADING TEXT, never from its `id` attribute,
    /// and both halves of that matter (measured against the live page on 2026-08-21):
    ///
    ///   * One heading is an id-less group listing six cards at once (`EX3-069`, `EX4-058`,
    ///     `EX4-063`, `EX4-071`, `BT13-089`, `LM-013` under `id="Errata-01"`). Reading ids finds
    ///     none of them and invents a card called `Errata-01`.
    ///   * One id is zero-padded where the site's own heading and the card itself are not
    ///     (`id="EX02-053"` over the text `EX2-053`), so an id-keyed set never matches the card.
    ///
    /// Only the FIRST token of each `<br>`-separated line is read, because a card's NAME can be
    /// number-shaped too — `EX2-053 ADR-08 Optimizer` would otherwise add a card `ADR-08`.
    pub fn parse(html: &str) -> Self {
        let doc = Html::parse_document(html);
        let Ok(heading) = scraper::Selector::parse("h4.subTit_rule") else {
            return Self::default();
        };
        let shape = Regex::new(r"^[A-Z][A-Z0-9]*-\d+$").expect("static regex");
        let mut numbers = BTreeSet::new();
        for h in doc.select(&heading) {
            for line in text_lines(h) {
                let Some(first) = line.split_whitespace().next() else {
                    continue;
                };
                if shape.is_match(first) {
                    numbers.insert(first.to_string());
                }
            }
        }
        Self { numbers }
    }

    /// The index, from the on-disk cache when it is fresh and from one request otherwise.
    ///
    /// A failure to reach the site is NOT fatal: the disagreement report is still worth printing
    /// without its annotation, and a crawl that got its card data must not be failed by the
    /// state of a secondary page. The caller sees an empty index and says so.
    pub async fn load(fetcher: &Fetcher, cache: &Path) -> Result<Self> {
        if let Some(cached) = read_if_fresh(cache) {
            return Ok(Self::parse(&cached));
        }
        let html = fetcher
            .get_text(INDEX_URL)
            .await
            .with_context(|| format!("fetching the errata index {INDEX_URL}"))?;
        if let Some(dir) = cache.parent() {
            // A cache that cannot be written is not a reason to fail the run; the next run
            // simply fetches again.
            let _ = std::fs::create_dir_all(dir);
        }
        let _ = std::fs::write(cache, &html);
        Ok(Self::parse(&html))
    }
}

/// Where `load` caches the page: alongside the scrape cache `tools/dtcg-card-qa.py` already
/// keeps, which is git-ignored. Resolved from the crate's own directory rather than the working
/// directory so the cache lands in one place no matter where the binary is invoked from.
pub fn default_cache_path() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../tools/.cache/dtcg")
        .join("errata_index.html")
}

fn read_if_fresh(path: &Path) -> Option<String> {
    let age = std::fs::metadata(path)
        .and_then(|m| m.modified())
        .ok()
        .and_then(|t| SystemTime::now().duration_since(t).ok())?;
    if age > CACHE_TTL {
        return None;
    }
    std::fs::read_to_string(path).ok()
}

/// One string per `<br>`-separated line of an element, tags stripped. The ideographic space some
/// entries use between number and name (`P-115　SkullKnightmon`) is whitespace to
/// `split_whitespace`, so no separate handling is needed.
fn text_lines(el: ElementRef) -> Vec<String> {
    let mut lines = vec![String::new()];
    for node in el.descendants() {
        if let Some(text) = node.value().as_text() {
            if let Some(last) = lines.last_mut() {
                last.push_str(text);
            }
        } else if node.value().as_element().is_some_and(|e| e.name() == "br") {
            lines.push(String::new());
        }
    }
    lines
}

/// One report line per disagreement, carrying whatever the two errata sources say about it.
///
/// The annotation is the part a human acts on: without it every line looks like a typo on the
/// tagged face, which is what it usually is — and `BT10-086`, where the tagged face is the
/// corrected printing, would be ruled the wrong way by a reader working through the list.
pub fn annotate(disagreements: &[Disagreement], index: &ErrataIndex) -> Vec<String> {
    disagreements
        .iter()
        .map(|d| {
            let mut notes = Vec::new();
            if index.contains(&d.card_number) {
                notes.push("ON THE OFFICIAL ERRATA INDEX".to_string());
            }
            for (marked, which) in [(d.baseline_errata, d.baseline), (d.other_errata, d.other)] {
                if marked {
                    notes.push(format!("the site's Notes cell marks the {}", which.label()));
                }
            }
            if notes.is_empty() {
                d.to_string()
            } else {
                format!("{d}   [{}]", notes.join("; "))
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use domain::PrintIdentity;

    /// The committed copy of the live page, so the two shapes below are the site's, not a
    /// hand-written approximation of it.
    fn live_index() -> ErrataIndex {
        ErrataIndex::parse(include_str!("../tests/fixtures/errata_index.html"))
    }

    /// The three facts this cross-reference exists to get right, checked against the real page.
    /// `BT10-086` is the card whose tagged face is the correct one, `EX7-030` is the single
    /// errata'd card among those already known to disagree, and `BT10-112` is the card an
    /// earlier write-up claimed was errata'd when it is not.
    #[test]
    fn the_index_names_the_cards_a_ruling_depends_on() {
        let index = live_index();
        assert!(index.contains("BT10-086"));
        assert!(index.contains("EX7-030"));
        assert!(
            !index.contains("BT10-112"),
            "BT10-112 is not on the official index; its Lv.7 needs a different source"
        );
        // Anti-vacuity: a parse that stopped matching the page's markup returns an empty set,
        // and every `contains` above would then be trivially satisfiable by inverting them.
        assert!(index.len() > 80, "only {} entries parsed", index.len());
    }

    /// The id-keyed reading this parser deliberately does not use loses six cards to one grouped
    /// heading and mis-spells a seventh. Named individually so a future change that quietly
    /// reverts to ids fails here rather than in a ruling months later.
    #[test]
    fn a_grouped_heading_and_a_zero_padded_id_are_both_read_from_the_text() {
        let index = live_index();
        for n in [
            "EX3-069", "EX4-058", "EX4-063", "EX4-071", "BT13-089", "LM-013",
        ] {
            assert!(index.contains(n), "{n} is listed under a grouped heading");
        }
        assert!(index.contains("EX2-053"), "the site's id says EX02-053");
        assert!(!index.contains("EX02-053"));
        assert!(!index.contains("Errata-01"), "not a card number");
        // A card NAME that is number-shaped must not become an entry.
        assert!(!index.contains("ADR-08"), "that is EX2-053's name");
    }

    fn disagreement(number: &str, other_errata: bool) -> Disagreement {
        Disagreement {
            card_number: number.to_string(),
            field: "level",
            baseline: PrintIdentity::Unmarked,
            baseline_value: "6".to_string(),
            baseline_errata: false,
            other: PrintIdentity::Tagged(1),
            other_value: "7".to_string(),
            other_errata,
        }
    }

    /// The cross-reference has to BITE and has to stay quiet, and the difference is what decides
    /// which face a human rules for. An index injected by hand, never fetched.
    #[test]
    fn the_report_separates_an_errata_from_a_typo() {
        let index = ErrataIndex::from_numbers(["BT10-086"]);
        let lines = annotate(
            &[
                disagreement("BT10-086", false),
                disagreement("EX4-050", false),
            ],
            &index,
        );
        assert!(
            lines[0].ends_with("[ON THE OFFICIAL ERRATA INDEX]"),
            "{}",
            lines[0]
        );
        assert!(
            !lines[1].contains("ERRATA"),
            "a card the index does not name must carry no errata note: {}",
            lines[1]
        );
        // The disagreement itself still reads the same either way.
        assert!(
            lines[1].starts_with("EX4-050 level: unmarked face = \"6\""),
            "{}",
            lines[1]
        );
    }

    /// The site's per-face marker is the second source, and it names WHICH face carries the
    /// correction — the index alone cannot say that.
    #[test]
    fn the_per_face_marker_names_the_face_that_carries_it() {
        let lines = annotate(
            &[disagreement("BT10-086", true)],
            &ErrataIndex::from_numbers(["BT10-086"]),
        );
        assert!(
            lines[0].contains("ON THE OFFICIAL ERRATA INDEX"),
            "{}",
            lines[0]
        );
        assert!(
            lines[0].contains("Notes cell marks the tagged face _P1"),
            "{}",
            lines[0]
        );
    }

    /// A page whose markup no longer matches yields nothing rather than nonsense — and the
    /// anti-vacuity assertion above is what turns that into a visible failure.
    #[test]
    fn an_unrecognised_page_yields_no_entries() {
        assert!(ErrataIndex::parse("<html><body><p>BT10-086</p></body></html>").is_empty());
    }

    /// A fresh cache is served without a request. The stub below holds ONE card the real page
    /// does not, so a run that reached the network would come back with the live 90-odd entries
    /// and fail here — which is how this test also enforces "no network in a unit test".
    #[tokio::test]
    async fn a_fresh_cache_is_served_without_a_request() {
        let dir = std::env::temp_dir().join(format!("errata-cache-{}", std::process::id()));
        let _ = std::fs::create_dir_all(&dir);
        let cache = dir.join("errata_index.html");
        std::fs::write(
            &cache,
            r#"<h4 class="subTit_rule" id="x">Jan. 1, 2026<br>ZZ9-999 Not A Real Card</h4>"#,
        )
        .expect("writing the stub cache");

        let fetcher = Fetcher::new(Duration::ZERO).expect("building a fetcher");
        let index = ErrataIndex::load(&fetcher, &cache)
            .await
            .expect("the cache is readable");
        assert_eq!(index.numbers().collect::<Vec<_>>(), vec!["ZZ9-999"]);

        let _ = std::fs::remove_dir_all(&dir);
    }
}
