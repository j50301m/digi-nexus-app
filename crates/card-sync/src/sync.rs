//! Orchestration: discover sets / pages → fetch → parse → upsert via the repo.
//!
//! All DB access goes through `repo::UnitOfWork`; each card's core + localization
//! upsert runs in one transaction. Upserts only (keyed on unique indexes), so a
//! failed run leaves existing data intact.

use crate::disagreement::{self, Disagreement};
use crate::errata::{self, ErrataIndex};
use crate::parser::{ParserKind, SetRef};
use crate::print_override::{Overrides, PrintOverride};
use crate::site::{Site, Source};
use crate::{cn_api, fetch::Fetcher, image, parser, print_override};
use anyhow::{Context, Result};
use domain::{CardCore, CardLocalization, CardType, Language, ParsedCard};
use repo::UnitOfWork;
use sea_orm::Database;
use std::collections::BTreeSet;
use std::path::PathBuf;
use std::time::Duration;

pub struct SyncOptions {
    pub database_url: String,
    pub storage_dir: PathBuf,
    pub language: Language,
    /// Restrict to these sets (empty = all): each entry is a raw category id (`503038`) or
    /// a set code (`BT14`) matched against the site's set names. HTML sources only.
    pub only_sets: Vec<String>,
    /// Cap the number of sets (HTML) / pages (cn) processed.
    pub limit_sets: Option<usize>,
    pub skip_images: bool,
    /// Cap total image downloads across the run.
    pub max_images: Option<usize>,
    pub delay: Duration,
}

#[derive(Debug, Default)]
pub struct Summary {
    pub sets: usize,
    pub cards: usize,
    pub images: usize,
    pub failures: usize,
    /// Distinct card numbers whose language-neutral row was written by a positively unmarked
    /// face — the count the anti-vacuity floor reads.
    pub defined_by_unmarked: BTreeSet<String>,
    /// Card numbers the crawl saw ONLY as tagged or unidentifiable faces. There is no `cards`
    /// row to hang a localization off, so nothing at all was written for them.
    pub skipped_no_core: BTreeSet<String>,
    /// Faces of one number that disagree on a language-neutral field — for a human to rule on.
    pub disagreements: Vec<Disagreement>,
    /// Keys (`NUMBER field`) of the rulings in `data/print_overrides.json` this run applied —
    /// what the end-of-run check subtracts to name the ones that never fired.
    pub overrides_applied: BTreeSet<String>,
    /// Rulings whose premise the site no longer supports, already rendered for the operator.
    pub overrides_in_doubt: BTreeSet<String>,
}

/// A full crawl that defines fewer cards than this from unmarked faces has stopped recognising
/// which face is which: the write gate would be refusing everything and reporting success
/// instead of protecting anything. The pool is 4289 cards; `engine-core`'s dump audit uses the
/// same floor against the same pool.
const MIN_CARDS_DEFINED_ON_A_FULL_RUN: usize = 3000;

pub async fn run(opts: SyncOptions) -> Result<Summary> {
    let db = Database::connect(&opts.database_url)
        .await
        .context("connecting to Postgres")?;
    let uow = UnitOfWork::new(db);
    let fetcher = Fetcher::new(opts.delay)?;
    let site = Site::for_lang(opts.language);

    // Loaded before the first request: a crawl that cannot read the rulings would put values a
    // human has already corrected back in front of players, and it would do it silently.
    let overrides = print_override::committed().map_err(|e| {
        anyhow::anyhow!("crates/card-sync/data/print_overrides.json is unreadable: {e}")
    })?;

    let mut summary = Summary::default();
    match &site.source {
        Source::Html(kind) => {
            run_html(&uow, &fetcher, &site, kind, &opts, overrides, &mut summary).await?
        }
        Source::CnApi => run_cn_api(&uow, &fetcher, &site, &opts, overrides, &mut summary).await?,
    }
    report(
        &summary,
        opts.language,
        &errata_index(&fetcher, &summary).await,
    );
    let stale = stale_overrides(&summary, &opts);
    let unused = unused_overrides(&summary, overrides, &opts);
    report_overrides(&stale, &unused);

    // Reported before the floor is checked, so a failing run still hands over its findings.
    if is_vacuous_full_run(&summary, &opts) {
        anyhow::bail!(
            "{} full crawl defined only {} card(s) from an unmarked face (floor {}): the site's \
             markup no longer identifies which face is which, so the neutral columns were left \
             untouched rather than overwritten from a tagged face",
            opts.language.code(),
            summary.defined_by_unmarked.len(),
            MIN_CARDS_DEFINED_ON_A_FULL_RUN,
        );
    }
    // Checked after the floor: when the write gate stops recognising faces every ruling goes
    // unused too, and the floor is the diagnosis worth reading first.
    if overrides_need_a_human(&stale, &unused) {
        anyhow::bail!(
            "{} print override(s) no longer hold and {} matched no card: the rulings in \
             crates/card-sync/data/print_overrides.json have to be re-checked or deleted (see \
             the lines above)",
            stale.len(),
            unused.len(),
        );
    }
    Ok(summary)
}

/// Did a whole-pool crawl come back having defined almost nothing?
///
/// Every refusal in the write gate is silent by design, so a site redesign that stops the
/// `_Pn` suffix being readable turns the gate into a no-op that skips every card and reports
/// success. Only a full run can be judged this way — a `--set` / `--limit` run legitimately
/// sees a handful of cards.
fn is_vacuous_full_run(summary: &Summary, opts: &SyncOptions) -> bool {
    is_full_run(opts) && summary.defined_by_unmarked.len() < MIN_CARDS_DEFINED_ON_A_FULL_RUN
}

/// Is this run meant to see the whole pool? Only such a run can be judged on what it did NOT
/// find.
fn is_full_run(opts: &SyncOptions) -> bool {
    opts.only_sets.is_empty() && opts.limit_sets.is_none()
}

/// May this run be used to judge whether the override file still describes reality?
///
/// The file has no language column, and it does not need one: an override states what the card
/// PRINTS, and only an unmarked EN face ever writes a language-neutral column (`ADR-0006 in docs/architecture.md`).
/// So what a ja / zh-Hant / zh-Hans page shows is not evidence about an entry either way. It
/// looked like evidence once: those three sites already print Lv.7 on the untagged faces of
/// BT10-086 and BT10-112, so each localization run saw "the site agrees now", called both
/// rulings stale and exited 1 — after correctly writing every row it was asked to write.
///
/// A scoped run is excluded for the reason the pool-wide checks all share: it sees a slice, and
/// the file is maintained against the whole pool.
fn judges_the_override_file(opts: &SyncOptions) -> bool {
    is_full_run(opts) && opts.language == Language::En
}

/// May THIS run judge THIS entry? A neutral-column ruling is judged by a full EN crawl, for the
/// reason above. A `digi_types` ruling names its own language and is judged by a full crawl of
/// that language — an EN run has no business calling a ja ruling stale, and vice versa.
fn judges_entry(entry: &PrintOverride, opts: &SyncOptions) -> bool {
    match entry.language() {
        None => judges_the_override_file(opts),
        Some(lang) => is_full_run(opts) && lang == opts.language.code(),
    }
}

/// Rulings the committed file holds that this run never applied.
///
/// An entry that never fires is how a hand-maintained list rots: a card number that stopped
/// existing, or one whose only face the write gate now refuses.
fn unused_overrides(summary: &Summary, overrides: &Overrides, opts: &SyncOptions) -> Vec<String> {
    overrides
        .entries()
        .iter()
        .filter(|e| judges_entry(e, opts))
        .map(PrintOverride::key)
        .filter(|key| !summary.overrides_applied.contains(key))
        .collect()
}

/// Rulings whose premise the pages this run read no longer support.
///
/// The findings are collected wherever a ruling meets a face, so that a scoped run can still be
/// read by a human looking at its log; they only become the run's VERDICT on a run entitled to
/// give one.
fn stale_overrides(summary: &Summary, opts: &SyncOptions) -> Vec<String> {
    if !judges_the_override_file(opts) {
        return Vec::new();
    }
    summary.overrides_in_doubt.iter().cloned().collect()
}

/// Has the override file stopped describing the site the crawl just read?
///
/// Either half is a human's job, not the crawler's: it cannot tell a ruling that Bandai has
/// caught up with from one that was always wrong.
fn overrides_need_a_human(stale: &[String], unused: &[String]) -> bool {
    !stale.is_empty() || !unused.is_empty()
}

/// What the override file owes its operator: the rulings that stopped describing the site, and
/// the ones this run never reached.
fn report_overrides(stale: &[String], unused: &[String]) {
    for line in stale {
        tracing::warn!("print override needs a human: {line}");
    }
    if !unused.is_empty() {
        tracing::warn!(
            "{} print override(s) matched no card in this run: {}",
            unused.len(),
            unused.join(", ")
        );
    }
}

/// The errata index, fetched at most once per run and only when there is a list to annotate.
///
/// Never fatal: a crawl that got its card data must not fail because a secondary page was
/// unreachable, and an unannotated list is still the finding the operator needs.
async fn errata_index(fetcher: &Fetcher, summary: &Summary) -> ErrataIndex {
    if summary.disagreements.is_empty() {
        return ErrataIndex::default();
    }
    ErrataIndex::load(fetcher, &errata::default_cache_path())
        .await
        .unwrap_or_else(|e| {
            tracing::warn!(
                "errata index unavailable ({e}); the disagreement list below is unannotated, so \
                 every line reads as a typo on the tagged face"
            );
            ErrataIndex::default()
        })
}

/// Log the two findings a crawl owes its operator: the numbers it could not write at all, and
/// the faces that contradict each other.
fn report(summary: &Summary, language: Language, errata: &ErrataIndex) {
    let lang = language.code();
    if !summary.skipped_no_core.is_empty() {
        // On a full crawl this list answers a question nobody has measured: does any card exist
        // ONLY as a face the site tags? On a `--set` run it also picks up cards from other sets
        // that this set reprints as alt-art, whose unmarked face is on a page the run never
        // fetched — expected there, and not the same finding.
        tracing::warn!(
            "{lang}: {} card(s) had no unmarked face in this run, so nothing was written for \
             them: {}",
            summary.skipped_no_core.len(),
            summary
                .skipped_no_core
                .iter()
                .cloned()
                .collect::<Vec<_>>()
                .join(", ")
        );
    }
    if summary.disagreements.is_empty() {
        return;
    }
    // Both faces are the same card, so each line below is an error on the official site. Which
    // face carries it is a human's call — this only says where to look.
    tracing::warn!(
        "{lang}: {} field(s) where a card's own faces contradict each other (errata index: {} \
         card(s) known):",
        summary.disagreements.len(),
        errata.len()
    );
    for line in errata::annotate(&summary.disagreements, errata) {
        tracing::warn!("  {line}");
    }
}

/// HTML sources (en / ja / zh-Hant): discover sets, fetch each, parse, upsert.
async fn run_html(
    uow: &UnitOfWork,
    fetcher: &Fetcher,
    site: &Site,
    kind: &ParserKind,
    opts: &SyncOptions,
    overrides: &Overrides,
    summary: &mut Summary,
) -> Result<()> {
    let list_html = fetcher
        .get_text(&site.set_list_url())
        .await
        .context("fetching set list")?;
    let mut sets = parser::parse_set_list(&list_html);
    if !opts.only_sets.is_empty() {
        let all = sets.clone();
        sets.retain(|s| opts.only_sets.iter().any(|spec| set_matches(spec, s)));
        // A spec matching nothing is a typo or an unlisted set — fail loudly instead of
        // silently syncing 0 sets.
        for spec in &opts.only_sets {
            if !all.iter().any(|s| set_matches(spec, s)) {
                anyhow::bail!(
                    "--set {spec:?} matched no {} set; available: {}",
                    opts.language.code(),
                    all.iter()
                        .map(|s| format!("{} [{}]", s.category, s.name))
                        .collect::<Vec<_>>()
                        .join(", ")
                );
            }
        }
    }
    if let Some(n) = opts.limit_sets {
        sets.truncate(n);
    }
    tracing::info!("syncing {} set(s)", sets.len());

    // Collect every set's cards BEFORE writing any of them. A number's unmarked face and its
    // tagged faces sit on DIFFERENT set pages (the site files promos in their own categories),
    // so a writer that finishes each page as it arrives never holds two faces of one card at
    // once and cannot compare them. `run_cn_api` collects first for its own reason.
    let mut all: Vec<ParsedCard> = Vec::new();
    for set in &sets {
        match fetch_set(fetcher, site, kind, set).await {
            Ok(cards) => {
                summary.sets += 1;
                summary.cards += cards.len();
                all.extend(cards);
            }
            Err(e) => {
                summary.failures += 1;
                tracing::error!("set {} ({}) failed: {e:#}", set.category, set.name);
            }
        }
    }
    write_all(uow, fetcher, site, opts, overrides, &all, summary).await
}

/// Does `spec` select this set? A numeric spec is the raw site category id; anything else is
/// a set CODE (`BT14` / `bt-14` / `EX3`) matched against the set's display name, which embeds
/// it in site-specific dress (`[BT14]`, 【BT-14】, `BT-14 …`). The number must end at a
/// non-digit so `BT1` never selects `BT10`.
fn set_matches(spec: &str, set: &SetRef) -> bool {
    if let Ok(id) = spec.parse::<i64>() {
        return set.category == id;
    }
    let norm = spec.to_ascii_uppercase().replace('-', "");
    let Some(split) = norm.find(|c: char| c.is_ascii_digit()) else {
        // A code with no number (unusual) — plain substring on the normalized name.
        return set
            .name
            .to_ascii_uppercase()
            .replace('-', "")
            .contains(&norm);
    };
    let (alpha, num) = norm.split_at(split);
    if alpha.is_empty() || !num.chars().all(|c| c.is_ascii_digit()) {
        return false;
    }
    let name = set.name.to_ascii_uppercase().replace('-', "");
    let mut from = 0;
    while let Some(i) = name[from..].find(alpha) {
        let at = from + i;
        let rest = &name[at + alpha.len()..];
        let digits: String = rest.chars().take_while(|c| c.is_ascii_digit()).collect();
        // Strip leading zeros so `BT01` and `BT1` both select the same set.
        if !digits.is_empty()
            && digits.trim_start_matches('0') == num.trim_start_matches('0')
            && (at == 0 || !name.as_bytes()[at - 1].is_ascii_alphanumeric())
        {
            return true;
        }
        from = at + 1;
    }
    false
}

/// Fetch and parse one set page. No writes — the caller writes once every page is in.
async fn fetch_set(
    fetcher: &Fetcher,
    site: &Site,
    kind: &ParserKind,
    set: &SetRef,
) -> Result<Vec<ParsedCard>> {
    let url = site.set_url(set.category);
    let html = fetcher
        .get_text(&url)
        .await
        .with_context(|| format!("fetching set {}", set.category))?;
    let cards = parser::parse_cards(&html, kind, site.lang_code(), Some(&url));
    tracing::info!("set {} [{}]: {} cards", set.category, set.name, cards.len());
    Ok(cards)
}

/// Compare the faces of each number, then write every card.
async fn write_all(
    uow: &UnitOfWork,
    fetcher: &Fetcher,
    site: &Site,
    opts: &SyncOptions,
    overrides: &Overrides,
    cards: &[ParsedCard],
    summary: &mut Summary,
) -> Result<()> {
    // Computed from what the site printed, before any ruling rewrites it: a card a human has
    // already ruled on must keep showing up on the list until the site itself is fixed.
    summary
        .disagreements
        .extend(disagreement::disagreements(cards));
    for card in unmarked_first(cards) {
        upsert_with_image(uow, fetcher, site, opts, overrides, card, summary).await?;
    }
    Ok(())
}

/// The unmarked faces first, then the rest, each group in encounter order.
///
/// Only an unmarked face creates the `cards` row, and a tagged face's localization needs that
/// row to exist (foreign key). The site does not order its pages — or even one page — unmarked
/// face first, so writing in document order would drop alt-art localizations for any card whose
/// tagged face happens to come first.
fn unmarked_first(cards: &[ParsedCard]) -> Vec<&ParsedCard> {
    let (defining, rest): (Vec<_>, Vec<_>) = cards.iter().partition(|c| c.print.defines_the_card());
    defining.into_iter().chain(rest).collect()
}

/// zh-Hans: paginate the digimoncard.cn JSON API.
async fn run_cn_api(
    uow: &UnitOfWork,
    fetcher: &Fetcher,
    site: &Site,
    opts: &SyncOptions,
    overrides: &Overrides,
    summary: &mut Summary,
) -> Result<()> {
    const LIMIT: u32 = 100;
    let mut page = 1u32;
    // Collect every page first: the per-card `parallel_id` sequence needs the
    // whole set, since a card's prints can straddle a page boundary.
    let mut all: Vec<ParsedCard> = Vec::new();
    loop {
        let url = cn_api::page_url(page, LIMIT);
        let json = fetcher
            .get_text(&url)
            .await
            .with_context(|| format!("fetching cn page {page}"))?;
        let (cards, total_pages) =
            cn_api::parse_page(&json).with_context(|| format!("parsing cn page {page}"))?;
        if cards.is_empty() {
            break;
        }
        tracing::info!("cn page {page}/{total_pages}: {} cards", cards.len());
        all.extend(cards);
        summary.sets += 1; // count pages

        let reached_cap = opts.limit_sets.map(|m| page as usize >= m).unwrap_or(false);
        if page as i64 >= total_pages || reached_cap {
            break;
        }
        page += 1;
    }

    cn_api::assign_parallel_ids(&mut all);
    summary.cards += all.len();
    write_all(uow, fetcher, site, opts, overrides, &all, summary).await
}

/// Download the card's image (outside any transaction), then upsert its core +
/// localization atomically in one transaction.
async fn upsert_with_image(
    uow: &UnitOfWork,
    fetcher: &Fetcher,
    site: &Site,
    opts: &SyncOptions,
    overrides: &Overrides,
    card: &ParsedCard,
    summary: &mut Summary,
) -> Result<()> {
    let budget_left = opts.max_images.map(|m| summary.images < m).unwrap_or(true);
    let mut image_path = None;
    if !opts.skip_images
        && budget_left
        && let Some(src) = &card.image_src
    {
        match image::download(fetcher, site, &opts.storage_dir, src).await {
            Ok(Some(p)) => {
                image_path = Some(p);
                summary.images += 1;
            }
            Ok(None) => {}
            Err(e) => tracing::warn!("image for {} failed: {e}", card.core.card_number),
        }
    }
    let (core, loc) = corrected(overrides, card, summary);
    record(
        summary,
        card,
        write_card(uow, card, &core, loc, image_path).await?,
    );
    Ok(())
}

/// The core about to be written, with every human ruling for this card applied.
///
/// Only a face that may define the card is corrected. A tagged face writes no neutral column, so
/// "applying" a ruling to it would book the entry as having fired on a write that never happened
/// — and the end-of-run check reads exactly that bookkeeping to find entries that fired nowhere.
fn corrected(
    overrides: &Overrides,
    card: &ParsedCard,
    summary: &mut Summary,
) -> (CardCore, domain::CardLocalization) {
    let mut core = card.core.clone();
    let mut loc = card.localization.clone();
    let number = core.card_number.clone();
    // The two halves are gated differently, because the rows they write are keyed differently.
    //
    // `CardCore` is ONE row per card number, and only the unmarked face may define it (`ADR-0006 in docs/architecture.md`)
    // — so a tagged face's correction would book a ruling as having fired on a write that never
    // happens. A localization is a row per (number, LANGUAGE, parallel_id): `upsert_localization`
    // writes one for EVERY face. A site that swapped two cells on the unmarked face usually swapped
    // them on the alt-art page too, so the ruling has to reach every face or the database ends up
    // with one corrected row and N uncorrected ones — and `PrintIdentity`'s own doc warns against
    // exactly this conflation ("which artwork" is not "may this face define the card").
    let mut applied = overrides.apply_localization(&number, &mut loc);
    if card.print.defines_the_card() {
        applied.extend(overrides.apply(&mut core));
    }
    for applied in applied {
        summary.overrides_applied.insert(applied.entry.key());
        if applied.in_doubt() {
            // WARN, not just bookkeeping: the summary this feeds is only rendered by a run
            // entitled to judge the ruling file (a full English crawl). Without this line a
            // scoped run — `--set BT10 --lang zh-Hant`, say — swallows a stale ruling in
            // silence, which is the opposite of what the doc comment above promises.
            tracing::warn!("print override may be stale: {applied}");
            summary.overrides_in_doubt.insert(applied.to_string());
        } else {
            tracing::info!("print override applied: {applied}");
        }
    }
    (core, loc)
}

/// Book one card's write into the summary: whether an unmarked face defined it, or whether the
/// card was skipped for want of any row to write.
fn record(summary: &mut Summary, card: &ParsedCard, wrote: bool) {
    let number = &card.core.card_number;
    if !wrote {
        summary.skipped_no_core.insert(number.clone());
        return;
    }
    if card.print.defines_the_card() {
        summary.defined_by_unmarked.insert(number.clone());
    }
}

/// Upsert already-parsed cards (no network, no images), returning the same summary a crawl
/// keeps. Used by integration tests and for re-indexing from captured pages.
pub async fn upsert_cards(
    uow: &UnitOfWork,
    cards: &[ParsedCard],
    overrides: &Overrides,
) -> Result<Summary> {
    let mut summary = Summary {
        cards: cards.len(),
        disagreements: disagreement::disagreements(cards),
        ..Summary::default()
    };
    for card in unmarked_first(cards) {
        let (core, loc) = corrected(overrides, card, &mut summary);
        let wrote = write_card(uow, card, &core, loc, None).await?;
        record(&mut summary, card, wrote);
    }
    Ok(summary)
}

/// The one Digi-Egg with PRINTED effect boxes (every site stores them in `effect`,
/// agreeing) — every other egg's text is its inherited box.
const EGG_EFFECT_EXCEPTIONS: &[&str] = &["EX2-007"];

/// Cross-site field-layout normalization, applied to every card before upsert. The four
/// official sites disagree on which field holds three kinds of text; unify so the same box
/// lands in the same field in every language:
/// - Digi-Egg: its only printed box is the INHERITED one; en/ja embed it in `effect` while
///   the zh sites use `inherited_effect`. Unify on `inherited_effect` (skip the printed-
///   effect exception above, and any egg that already has both fields).
/// - The ＜Link＞ block and the DUAL second face are NOT inherited effects, but the zh sites
///   (and en's ＜Link＞ cards) park them in `inherited_effect`; en/ja embed them in `effect`.
///   Unify on `effect`. Only a block at the very START of the field moves — a genuine
///   inherited box followed by a Link block (BT22-050) is left untouched rather than split.
fn normalize_localization(loc: &mut CardLocalization, core: &domain::CardCore) {
    if core.card_type == CardType::DigiEgg {
        if !EGG_EFFECT_EXCEPTIONS.contains(&core.card_number.as_str())
            && loc.inherited_effect.is_none()
        {
            loc.inherited_effect = loc.effect.take();
        }
        return;
    }
    let starts_block = loc.inherited_effect.as_deref().is_some_and(|inh| {
        let t = inh.trim_start();
        t.starts_with('〈')                       // 〈連線〉 / 〈リンク〉 / 〈链接〉
            || t.starts_with("<链接>")
            || t.starts_with("＜Link＞")
            || t.starts_with("[DUAL")             // zh-Hant DUAL face
            || t.starts_with("选项：")            // zh-Hans DUAL face ("Option: <name>")
            || (t.starts_with("DP+") && t.contains('〈')) // zh-Hant link-DP-first variant
    });
    if starts_block && let Some(block) = loc.inherited_effect.take() {
        loc.effect = Some(match loc.effect.take() {
            Some(e) => format!("{e}\n{block}"),
            None => block,
        });
    }
}

/// One card's core + localization, atomically. Returns whether a `cards` row exists for this
/// number afterwards.
///
/// When it does not — every face the crawl saw was tagged or unidentifiable, so nothing was
/// allowed to define the card — the localization is rolled back with the transaction rather
/// than sent into the foreign key that would reject it. The caller collects the number.
async fn write_card(
    uow: &UnitOfWork,
    card: &ParsedCard,
    core: &CardCore,
    mut loc: domain::CardLocalization,
    image_path: Option<String>,
) -> Result<bool> {
    let is_primary = card.localization.language == Language::En.code();
    let tx = uow.begin().await?;
    if !tx
        .card_repo()
        .upsert_core(core, is_primary, card.print)
        .await?
    {
        tx.rollback().await?;
        return Ok(false);
    }
    loc.image_path = image_path;
    normalize_localization(&mut loc, core);
    tx.card_repo()
        .upsert_localization(&core.card_number, &loc)
        .await?;
    tx.commit().await?;
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn set(category: i64, name: &str) -> SetRef {
        SetRef {
            category,
            name: name.to_string(),
        }
    }

    #[test]
    fn set_spec_matches_ids_and_codes() {
        let bt14 = set(522041, "BOOSTER PACK BLAST ACE [BT-14]");
        let bt1 = set(508101, "BOOSTER NEW EVOLUTION [BT-01]");
        let bt10 = set(503038, "ブースター XROS ENCOUNTER【BT-10】");
        let ex3 = set(511021, "テーマブースター ドラゴンズロア【EX-03】");
        // raw category id
        assert!(set_matches("503038", &bt10));
        assert!(!set_matches("503038", &bt14));
        // code, case/hyphen-insensitive, leading zeros ignored
        assert!(set_matches("BT14", &bt14));
        assert!(set_matches("bt-14", &bt14));
        assert!(set_matches("BT1", &bt1));
        assert!(set_matches("BT01", &bt1));
        assert!(set_matches("EX3", &ex3));
        // number boundary: BT1 must not select BT10 / BT14
        assert!(!set_matches("BT1", &bt10));
        assert!(!set_matches("BT1", &bt14));
        assert!(!set_matches("BT10", &bt1));
    }

    fn parsed(number: &str, print: domain::PrintIdentity) -> ParsedCard {
        let (localization, core) = fixture(number, CardType::Digimon, None, None);
        ParsedCard {
            core,
            print,
            errata_marked: false,
            localization,
            image_src: None,
        }
    }

    fn options(only_sets: Vec<String>, limit_sets: Option<usize>) -> SyncOptions {
        SyncOptions {
            database_url: String::new(),
            storage_dir: PathBuf::new(),
            language: Language::En,
            only_sets,
            limit_sets,
            skip_images: true,
            max_images: None,
            delay: Duration::ZERO,
        }
    }

    /// A tagged face written before the unmarked one would find no `cards` row to hang its
    /// localization off and lose it for the whole run. The site orders neither its pages nor
    /// one page unmarked-face-first, so the writer has to.
    #[test]
    fn the_unmarked_face_is_written_before_the_faces_that_depend_on_it() {
        use domain::PrintIdentity::{Tagged, Unknown, Unmarked};
        let cards = vec![
            parsed("BT18-040_P2", Tagged(2)),
            parsed("BT18-040_P1", Tagged(1)),
            parsed("BT18-040", Unmarked),
            parsed("BT18-041", Unknown),
            parsed("BT18-041", Unmarked),
        ];
        let order: Vec<&str> = unmarked_first(&cards)
            .iter()
            .map(|c| c.localization.name.as_str())
            .collect();
        assert_eq!(
            order,
            vec![
                "BT18-040",
                "BT18-041",
                "BT18-040_P2",
                "BT18-040_P1",
                "BT18-041"
            ],
            "unmarked faces first, encounter order preserved inside each group"
        );
    }

    /// What the run learns per card: an unmarked face defines it; a face that found no row to
    /// write is a card that exists ONLY as a tagged or unreadable face, which nobody has
    /// measured yet and which the run must therefore name.
    #[test]
    fn the_summary_separates_a_defined_card_from_one_with_no_row_at_all() {
        use domain::PrintIdentity::{Tagged, Unknown, Unmarked};
        let mut s = Summary::default();
        record(&mut s, &parsed("BT18-040", Unmarked), true);
        record(&mut s, &parsed("BT18-040", Tagged(1)), true); // row was already there
        record(&mut s, &parsed("P-101", Tagged(1)), false);
        record(&mut s, &parsed("P-102", Unknown), false);
        assert_eq!(
            s.defined_by_unmarked.iter().cloned().collect::<Vec<_>>(),
            vec!["BT18-040"]
        );
        assert_eq!(
            s.skipped_no_core.iter().cloned().collect::<Vec<_>>(),
            vec!["P-101", "P-102"]
        );
    }

    /// The floor exists because every refusal in the write gate is silent: a markup change
    /// makes the gate skip everything and the run would otherwise report success.
    #[test]
    fn a_full_run_that_defined_almost_nothing_is_a_failed_run() {
        let full = options(vec![], None);
        let mut collapsed = Summary::default();
        collapsed
            .defined_by_unmarked
            .extend((0..12).map(|i| format!("BT1-{i:03}")));
        assert!(is_vacuous_full_run(&collapsed, &full));

        let mut healthy = Summary::default();
        healthy
            .defined_by_unmarked
            .extend((0..MIN_CARDS_DEFINED_ON_A_FULL_RUN).map(|i| format!("BT1-{i:05}")));
        assert!(!is_vacuous_full_run(&healthy, &full));

        // A scoped run legitimately sees a handful of cards and must not be judged this way.
        assert!(!is_vacuous_full_run(
            &collapsed,
            &options(vec!["BT14".to_string()], None)
        ));
        assert!(!is_vacuous_full_run(&collapsed, &options(vec![], Some(2))));
    }

    fn ruling(number: &str, value: i32, site_value: i32) -> PrintOverride {
        PrintOverride {
            card_number: number.to_string(),
            ruled: "2026-08-21".to_string(),
            source: "https://world.digimoncard.com/cards/detail/x".to_string(),
            why: "the unmarked face carries the error".to_string(),
            correction: crate::print_override::Correction::Level {
                value: Some(value),
                site_value: Some(site_value),
            },
        }
    }

    fn face_at_level(number: &str, print: domain::PrintIdentity, level: i32) -> ParsedCard {
        let mut card = parsed(number, print);
        card.core.level = Some(level);
        card
    }

    /// A ruling reaches the row that is about to be written — which is what puts it in front of
    /// the player, since the card detail page and the search index read the database.
    #[test]
    fn a_ruling_corrects_the_core_the_run_is_about_to_write() {
        let overrides = Overrides::from_entries(vec![ruling("BT10-112", 7, 6)]);
        let mut summary = Summary::default();
        let (core, _loc) = corrected(
            &overrides,
            &face_at_level("BT10-112", domain::PrintIdentity::Unmarked, 6),
            &mut summary,
        );
        assert_eq!(core.level, Some(7));
        assert!(summary.overrides_in_doubt.is_empty());
        assert_eq!(
            summary
                .overrides_applied
                .iter()
                .cloned()
                .collect::<Vec<_>>(),
            vec!["BT10-112 level"]
        );
    }

    /// The site fixing its own page is how this list decays: the entry stops correcting anything
    /// and would sit there unread. The run has to end loudly instead.
    #[test]
    fn a_ruling_the_site_caught_up_with_fails_the_run() {
        let overrides = Overrides::from_entries(vec![ruling("BT10-112", 7, 6)]);
        let mut summary = Summary::default();
        // The site now prints Lv.7 itself.
        corrected(
            &overrides,
            &face_at_level("BT10-112", domain::PrintIdentity::Unmarked, 7),
            &mut summary,
        );
        assert_eq!(summary.overrides_in_doubt.len(), 1);
        let full_en = options(vec![], None);
        let stale = stale_overrides(&summary, &full_en);
        assert!(overrides_need_a_human(&stale, &[]));
        assert!(
            stale.iter().all(|l| l.contains("must be deleted")),
            "{stale:?}"
        );
    }

    /// The other three sites print their own values on their own untagged faces — and on
    /// BT10-086 / BT10-112 they already print the ruled Lv.7. Judging the rulings against them
    /// failed all three localization runs while every row they wrote was correct: only the
    /// unmarked EN face writes the column an override corrects.
    #[test]
    fn a_localization_run_does_not_judge_the_rulings() {
        let overrides = Overrides::from_entries(vec![ruling("BT10-112", 7, 6)]);
        let mut summary = Summary::default();
        // The ja page prints Lv.7 on its untagged face, exactly as ruled.
        corrected(
            &overrides,
            &face_at_level("BT10-112", domain::PrintIdentity::Unmarked, 7),
            &mut summary,
        );
        assert_eq!(
            summary.overrides_in_doubt.len(),
            1,
            "the finding is still recorded for whoever reads the log"
        );
        for lang in [Language::Ja, Language::ZhHant, Language::ZhHans] {
            let mut full = options(vec![], None);
            full.language = lang;
            assert!(
                stale_overrides(&summary, &full).is_empty(),
                "{} judged an EN ruling",
                lang.code()
            );
            assert!(!overrides_need_a_human(
                &stale_overrides(&summary, &full),
                &unused_overrides(&summary, &overrides, &full)
            ));
        }
        // A scoped EN run sees a slice of the pool and is judged the same way its sibling is.
        let scoped_en = options(vec!["BT10".to_string()], None);
        assert!(stale_overrides(&summary, &scoped_en).is_empty());
        // The full EN run is the one that still says so.
        assert_eq!(stale_overrides(&summary, &options(vec![], None)).len(), 1);
    }

    /// Only the face that may define the card is corrected. Booking a ruling as applied on a
    /// tagged face — whose neutral columns are discarded — would hide an entry that in truth
    /// fired nowhere.
    /// The other half of the write gate, and the reason `corrected` gates its two halves
    /// separately. A `CardCore` is ONE row per card number, so only the unmarked face may define
    /// it — that is the test above. A localization is a row per `(number, LANGUAGE, parallel_id)`,
    /// and the crawl writes one for EVERY face, so a tagged face repeating the same site error has
    /// to be corrected too. Gating both halves on `defines_the_card()` (which is what this code
    /// used to do) leaves that face wrong forever AND never reports the ruling unused.
    ///
    /// Put the single `defines_the_card()` gate back around both halves and this goes red.
    #[test]
    fn a_tagged_face_still_gets_the_localized_correction() {
        let overrides = Overrides::from_entries(vec![digi_types_ruling("BT12-057")]);
        let mut summary = Summary::default();
        let mut card = parsed("BT12-057", domain::PrintIdentity::Tagged(2));
        card.localization.digi_types = vec!["Unidentified".to_string()];

        let (core, loc) = corrected(&overrides, &card, &mut summary);

        assert_eq!(
            loc.digi_types,
            vec!["Unknown".to_string()],
            "the localized cell is corrected on every face, tagged or not"
        );
        assert!(
            summary
                .overrides_applied
                .contains("BT12-057 digi_types(en)"),
            "and the ruling is booked, so it is not reported unused: {:?}",
            summary.overrides_applied
        );
        assert_eq!(
            core.level, None,
            "the CORE half stays gated — a tagged face still writes no neutral column"
        );
    }

    fn structured_field_sources() -> Vec<ParsedCard> {
        let mut cards = parser::parse_cards(
            include_str!("../tests/fixtures/en_bt26_option_types.html"),
            &ParserKind::PopupCol(parser::EN),
            "en",
            None,
        );
        let (mut cn, pages) =
            cn_api::parse_page(include_str!("../tests/fixtures/cn_p_009_type.json")).unwrap();
        assert_eq!(pages, 1);
        cn_api::assign_parallel_ids(&mut cn);
        cards.extend(cn);
        cards
    }

    #[test]
    fn structured_field_corrections_match_current_official_source_fields() {
        let cards = structured_field_sources();
        assert_eq!(cards.len(), 8);
        let overrides = print_override::committed().unwrap();
        for card in cards {
            let mut summary = Summary::default();
            let (core, loc) = corrected(overrides, &card, &mut summary);
            let mut expected_core = card.core.clone();
            let mut expected_loc = card.localization.clone();
            if card.core.card_number == "P-009" {
                assert_eq!(card.localization.digi_types, ["哺乳类型"]);
                expected_loc.digi_types = vec!["爬虫类型".into()];
                assert_eq!(
                    summary.overrides_applied,
                    BTreeSet::from(["P-009 digi_types(zh-Hans)".into()])
                );
            } else {
                expected_core.card_type = CardType::Option;
                if card.print.defines_the_card() {
                    assert_eq!(card.core.card_type, CardType::Tamer);
                    assert_eq!(
                        summary.overrides_applied,
                        BTreeSet::from([format!("{} card_type", card.core.card_number)])
                    );
                } else {
                    assert_eq!(card.core.card_type, CardType::Option);
                    assert!(summary.overrides_applied.is_empty());
                }
            }
            assert_eq!(core, expected_core);
            assert_eq!(loc, expected_loc);
            assert!(summary.overrides_in_doubt.is_empty());
        }
    }

    #[test]
    fn structured_field_corrections_report_changed_sources_and_respect_scope() {
        let overrides = print_override::committed().unwrap();
        for card in structured_field_sources()
            .into_iter()
            .filter(|c| c.print.defines_the_card())
        {
            for fixed in [true, false] {
                let mut changed = card.clone();
                if card.core.card_number == "P-009" {
                    changed.localization.digi_types = vec![
                        if fixed {
                            "爬虫类型"
                        } else {
                            "未知类型"
                        }
                        .into(),
                    ];
                } else {
                    changed.core.card_type = if fixed {
                        CardType::Option
                    } else {
                        CardType::Digimon
                    };
                }
                let mut summary = Summary::default();
                corrected(overrides, &changed, &mut summary);
                assert_eq!(summary.overrides_in_doubt.len(), 1);
                assert!(
                    summary
                        .overrides_in_doubt
                        .iter()
                        .next()
                        .unwrap()
                        .contains(if fixed {
                            "the site now prints"
                        } else {
                            "recheck"
                        })
                );
            }
        }
        let cn = structured_field_sources()
            .into_iter()
            .find(|c| c.core.card_number == "P-009")
            .unwrap();
        for (number, language, id) in [
            ("P-001", "zh-Hans", 0),
            ("P-009", "zh-Hant", 0),
            ("P-009", "zh-Hans", 1),
        ] {
            let mut other = cn.clone();
            other.core.card_number = number.into();
            other.localization.language = language.into();
            other.localization.parallel_id = id;
            let mut summary = Summary::default();
            let (core, loc) = corrected(overrides, &other, &mut summary);
            assert_eq!(core, other.core);
            assert_eq!(loc, other.localization);
            assert!(summary.overrides_applied.is_empty());
        }
    }

    fn attribute_type_faces(number: &str) -> Vec<ParsedCard> {
        parser::parse_cards(
            include_str!("../tests/fixtures/en_attribute_type_columns.html"),
            &ParserKind::PopupCol(parser::EN),
            "en",
            None,
        )
        .into_iter()
        .filter(|face| face.core.card_number == number)
        .collect()
    }

    #[test]
    fn bt12_057_keeps_correct_prints_and_corrects_only_misprinted_types() {
        let overrides = print_override::committed().unwrap();
        let faces = attribute_type_faces("BT12-057");
        assert_eq!(faces.len(), 4);
        for (id, face) in faces.iter().enumerate() {
            assert_eq!(face.localization.parallel_id, id as i32);
            let mut summary = Summary::default();
            let (core, loc) = corrected(overrides, face, &mut summary);
            assert_eq!(core, face.core);
            assert_eq!(loc.digi_types, ["Unknown"]);
            assert!(summary.overrides_in_doubt.is_empty());
            let mut expected = face.localization.clone();
            if id < 2 {
                assert_eq!(core.attribute.as_deref(), Some("Unidentified"));
                assert!(summary.overrides_applied.is_empty());
            } else {
                assert_eq!(face.localization.digi_types, ["Unidentified"]);
                expected.digi_types = vec!["Unknown".into()];
                assert_eq!(
                    summary.overrides_applied,
                    BTreeSet::from(["BT12-057 digi_types(en)".into()])
                );
            }
            assert_eq!(loc, expected);
        }
    }

    #[test]
    fn p_016_preserves_the_existing_correct_type_on_every_printing() {
        let overrides = print_override::committed().unwrap();
        let faces = attribute_type_faces("P-016");
        assert_eq!(faces.len(), 6);
        for face in faces {
            let mut summary = Summary::default();
            let (core, loc) = corrected(overrides, &face, &mut summary);
            assert_eq!(core, face.core);
            assert_eq!(loc.digi_types, ["Unidentified"]);
            assert!(summary.overrides_in_doubt.is_empty());
            let mut expected = face.localization.clone();
            if face.localization.parallel_id == 2 {
                assert_eq!(face.localization.digi_types, ["Unknown"]);
                expected.digi_types = vec!["Unidentified".into()];
                assert_eq!(
                    summary.overrides_applied,
                    BTreeSet::from(["P-016 digi_types(en)".into()])
                );
            } else {
                assert_eq!(core.attribute.as_deref(), Some("Unknown"));
                assert!(summary.overrides_applied.is_empty());
            }
            assert_eq!(loc, expected);
        }
    }

    #[test]
    fn bt12_057_type_correction_reports_fixed_or_changed_source_values() {
        let overrides = print_override::committed().unwrap();
        for face in attribute_type_faces("BT12-057")
            .into_iter()
            .filter(|f| f.localization.parallel_id >= 2)
        {
            for (raw, outcome) in [("Unknown", "the site now prints"), ("Machine", "recheck")] {
                let mut changed = face.clone();
                changed.localization.digi_types = vec![raw.into()];
                let mut summary = Summary::default();
                let (_, loc) = corrected(overrides, &changed, &mut summary);
                assert_eq!(loc.digi_types, ["Unknown"]);
                assert_eq!(summary.overrides_in_doubt.len(), 1);
                assert!(
                    summary
                        .overrides_in_doubt
                        .iter()
                        .next()
                        .unwrap()
                        .contains(outcome)
                );
            }
        }
    }

    fn bt9_109_faces() -> Vec<ParsedCard> {
        parser::parse_cards(
            include_str!("../tests/fixtures/zh_hant_bt9_109.html"),
            &ParserKind::CardDetail,
            "zh-Hant",
            Some("https://hk.digimoncard.com/cardlist/?search=true&card_no=BT9-109"),
        )
    }

    const BT9_109_INHERITED: &str = "【雙方回合】無法使用效果廢除此數碼寶貝的進化元的「X抗體」。\
        【攻擊時】此數碼寶貝，可以耗費消耗值進化為手牌中1張擁有「X抗體」特徵的數碼寶貝卡。";

    #[test]
    fn bt9_109_inherited_correction_reaches_only_the_two_misprinted_faces() {
        let overrides = print_override::committed().unwrap();
        let faces = bt9_109_faces();
        assert_eq!(faces.len(), 4);
        let mut summary = Summary::default();
        for face in &faces {
            let (core, loc) = corrected(overrides, face, &mut summary);
            assert_eq!(core, face.core);
            let mut expected = face.localization.clone();
            if matches!(face.localization.parallel_id, 0 | 2) {
                assert_eq!(
                    face.localization.inherited_effect.as_deref(),
                    Some(format!("{BT9_109_INHERITED} {BT9_109_INHERITED}").as_str()),
                    "the raw page, not the parser, repeats the entire inherited effect"
                );
                expected.inherited_effect = Some(BT9_109_INHERITED.into());
            }
            assert_eq!(loc, expected, "print {:?}", face.print);
        }
        assert_eq!(
            summary.overrides_applied,
            BTreeSet::from(["BT9-109 inherited_effect(zh-Hant)".into()])
        );
        assert!(summary.overrides_in_doubt.is_empty());
    }

    #[test]
    fn bt9_109_inherited_correction_preserves_other_cards_languages_and_columns() {
        let overrides = print_override::committed().unwrap();
        let face = bt9_109_faces()
            .into_iter()
            .find(|face| face.print.defines_the_card())
            .unwrap();
        let repeated = face.localization.inherited_effect.clone();
        for language in ["en", "ja", "zh-Hans"] {
            let mut other = face.clone();
            other.localization.language = language.into();
            let mut summary = Summary::default();
            let (_, loc) = corrected(overrides, &other, &mut summary);
            assert_eq!(loc.inherited_effect, other.localization.inherited_effect);
            assert_eq!(loc.effect, other.localization.effect);
            assert!(
                !summary
                    .overrides_applied
                    .contains("BT9-109 inherited_effect(zh-Hant)")
            );
        }
        let mut other = face.clone();
        other.core.card_number = "BT9-108".into();
        let mut summary = Summary::default();
        let (_, loc) = corrected(overrides, &other, &mut summary);
        assert_eq!(
            loc.inherited_effect, repeated,
            "unruled repetition is preserved"
        );
        assert!(summary.overrides_applied.is_empty());

        let mut repeated_main = face;
        repeated_main.localization.effect = repeated.clone();
        repeated_main.localization.security_effect = repeated.clone();
        let (_, loc) = corrected(overrides, &repeated_main, &mut Summary::default());
        assert_eq!(loc.effect, repeated);
        assert_eq!(loc.security_effect, repeated);
        assert_eq!(loc.inherited_effect.as_deref(), Some(BT9_109_INHERITED));
    }

    #[test]
    fn bt9_109_inherited_correction_still_reports_changed_or_fixed_source_text() {
        let overrides = print_override::committed().unwrap();
        for mut face in bt9_109_faces()
            .into_iter()
            .filter(|face| matches!(face.localization.parallel_id, 0 | 2))
        {
            for (site_text, report) in [
                (Some(BT9_109_INHERITED), "must be deleted"),
                (Some("【攻擊時】抽1張卡。"), "recheck it"),
                (None, "recheck it"),
            ] {
                face.localization.inherited_effect = site_text.map(str::to_string);
                let mut summary = Summary::default();
                let (_, loc) = corrected(overrides, &face, &mut summary);
                assert_eq!(loc.inherited_effect.as_deref(), Some(BT9_109_INHERITED));
                assert_eq!(summary.overrides_in_doubt.len(), 1);
                assert!(
                    summary
                        .overrides_in_doubt
                        .iter()
                        .next()
                        .unwrap()
                        .contains(report)
                );
            }
        }
    }

    #[test]
    fn bt9_109_security_correction_removes_only_the_english_misfiled_copy() {
        let overrides = print_override::committed().unwrap();
        let faces = parser::parse_cards(
            include_str!("../tests/fixtures/en_bt9_109.html"),
            &ParserKind::PopupCol(parser::EN),
            "en",
            None,
        );
        assert_eq!(faces.len(), 4);
        let mut summary = Summary::default();
        for face in faces {
            let (_, loc) = corrected(overrides, &face, &mut summary);
            let mut expected = face.localization.clone();
            if face.print.defines_the_card() {
                assert!(face.localization.security_effect.is_some());
                assert_eq!(
                    face.localization.security_effect, face.localization.inherited_effect,
                    "the raw English page files the same inherited text in two columns"
                );
                expected.security_effect = None;
                assert!(
                    loc.effect
                        .as_deref()
                        .unwrap()
                        .contains("[Security] Gain 1 memory")
                );
            }
            assert_eq!(loc, expected, "print {:?}", face.print);
        }
        assert_eq!(
            summary.overrides_applied,
            BTreeSet::from(["BT9-109 security_effect(en)".into()])
        );
        assert!(summary.overrides_in_doubt.is_empty());
    }

    #[test]
    fn bt25_061_link_correction_survives_field_normalization_on_both_faces() {
        let overrides = print_override::committed().unwrap();
        let faces = parser::parse_cards(
            include_str!("../tests/fixtures/zh_hant_bt25_061.html"),
            &ParserKind::CardDetail,
            "zh-Hant",
            None,
        );
        assert_eq!(faces.len(), 2);
        let mut summary = Summary::default();
        for face in faces {
            assert!(
                face.localization
                    .inherited_effect
                    .as_deref()
                    .unwrap()
                    .contains("指定的數碼【連線時】")
            );
            let (core, mut loc) = corrected(overrides, &face, &mut summary);
            assert_eq!(loc.effect, face.localization.effect);
            normalize_localization(&mut loc, &core);
            assert!(loc.inherited_effect.is_none());
            assert_eq!(
                loc.effect.as_deref(),
                Some(
                    "〔進化〕擁有「APP獸」特徵Lv.2:消耗值0【我方主要階段開始時】從我方手牌中，廢除1張擁有「APP獸」特徵的卡片，《1抽》、記憶體+1。\n\
                 DP+2000〈連線〉特徴「APP獸」:消耗值1（從手牌/戰鬥區，將這張卡片以橫向插入戰鬥區指定的數碼寶貝）\n\
                 【連線時】在對方回合結束前，對方1隻數碼寶貝無法為活動狀態。"
                )
            );
        }
        assert_eq!(
            summary.overrides_applied,
            BTreeSet::from(["BT25-061 inherited_effect(zh-Hant)".into()])
        );
        assert!(summary.overrides_in_doubt.is_empty());
    }

    fn digi_types_ruling(number: &str) -> PrintOverride {
        PrintOverride {
            card_number: number.to_string(),
            ruled: "2026-08-22".to_string(),
            source: "https://world.digimoncard.com/cards/detail/x".to_string(),
            why: "the EN page swapped the attribute and type cells".to_string(),
            correction: crate::print_override::Correction::DigiTypes {
                parallel_ids: None,
                language: "en".to_string(),
                value: vec!["Unknown".to_string()],
                site_value: vec!["Unidentified".to_string()],
            },
        }
    }

    #[test]
    fn a_tagged_face_is_neither_corrected_nor_counted() {
        let overrides = Overrides::from_entries(vec![ruling("BT10-112", 7, 6)]);
        let mut summary = Summary::default();
        let (core, _loc) = corrected(
            &overrides,
            &face_at_level("BT10-112", domain::PrintIdentity::Tagged(2), 6),
            &mut summary,
        );
        assert_eq!(
            core.level,
            Some(6),
            "a tagged face writes no neutral column"
        );
        assert!(summary.overrides_applied.is_empty());
    }

    /// A ruling for a card no full crawl reaches is as dead as a stale one, and just as quiet —
    /// but only a full EN run may say so. A scoped run sees a handful of sets, and a lagging
    /// localization has not published every card at all.
    #[test]
    fn a_ruling_that_matched_no_card_is_named_on_a_full_en_run_only() {
        let overrides = Overrides::from_entries(vec![ruling("BT10-112", 7, 6)]);
        let summary = Summary::default();
        let full_en = options(vec![], None);
        assert_eq!(
            unused_overrides(&summary, &overrides, &full_en),
            vec!["BT10-112 level".to_string()]
        );
        assert!(overrides_need_a_human(
            &[],
            &unused_overrides(&summary, &overrides, &full_en)
        ));

        assert!(
            unused_overrides(
                &summary,
                &overrides,
                &options(vec!["BT10".to_string()], None)
            )
            .is_empty()
        );
        assert!(unused_overrides(&summary, &overrides, &options(vec![], Some(2))).is_empty());
        let mut full_ja = options(vec![], None);
        full_ja.language = Language::Ja;
        assert!(unused_overrides(&summary, &overrides, &full_ja).is_empty());

        // Applied on a full EN run, it is not reported.
        let mut applied = Summary::default();
        applied
            .overrides_applied
            .insert("BT10-112 level".to_string());
        assert!(unused_overrides(&applied, &overrides, &full_en).is_empty());
        assert!(!overrides_need_a_human(
            &stale_overrides(&applied, &full_en),
            &[]
        ));
    }

    fn fixture(
        number: &str,
        card_type: CardType,
        eff: Option<&str>,
        inh: Option<&str>,
    ) -> (CardLocalization, domain::CardCore) {
        let core = domain::CardCore {
            card_number: number.to_string(),
            colors: vec![],
            card_type,
            level: None,
            dp: None,
            play_cost: None,
            attribute: None,
            form: None,
            digivolve_requirements: vec![],
        };
        let loc = CardLocalization {
            language: "en".into(),
            parallel_id: 0,
            rarity: None,
            name: number.to_string(),
            effect: eff.map(str::to_string),
            inherited_effect: inh.map(str::to_string),
            security_effect: None,
            digi_types: vec![],
            image_path: None,
            source_url: None,
        };
        (loc, core)
    }

    #[test]
    fn normalize_moves_egg_effect_to_inherited() {
        let (mut loc, core) = fixture(
            "BT4-001",
            CardType::DigiEgg,
            Some("[When Attacking] X."),
            None,
        );
        normalize_localization(&mut loc, &core);
        assert_eq!(loc.effect, None);
        assert_eq!(loc.inherited_effect.as_deref(), Some("[When Attacking] X."));
        // The printed-effect egg keeps its layout.
        let (mut loc, core) = fixture(
            "EX2-007",
            CardType::DigiEgg,
            Some("[All Turns] Can't attack."),
            None,
        );
        normalize_localization(&mut loc, &core);
        assert_eq!(loc.effect.as_deref(), Some("[All Turns] Can't attack."));
        // An egg with BOTH fields (breeding-active eggs) is untouched.
        let (mut loc, core) = fixture(
            "BT13-007",
            CardType::DigiEgg,
            Some("{Breeding} A."),
            Some("{Breeding} B."),
        );
        normalize_localization(&mut loc, &core);
        assert_eq!(loc.effect.as_deref(), Some("{Breeding} A."));
        assert_eq!(loc.inherited_effect.as_deref(), Some("{Breeding} B."));
    }

    #[test]
    fn normalize_moves_link_and_dual_blocks_into_effect() {
        // zh link block appended after the printed boxes.
        let (mut loc, core) = fixture(
            "BT24-036",
            CardType::Digimon,
            Some("【登場時】A。"),
            Some("〈連線〉B。"),
        );
        normalize_localization(&mut loc, &core);
        assert_eq!(loc.effect.as_deref(), Some("【登場時】A。\n〈連線〉B。"));
        assert_eq!(loc.inherited_effect, None);
        // zh-Hant DUAL face / zh-Hans DUAL face / en Link / zh link-DP-first.
        for head in [
            "[DUAL 顔色]黃…",
            "选项：羽羽斩…",
            "＜Link＞ [Appmon]…",
            "DP+2000〈連線〉…",
        ] {
            let (mut loc, core) = fixture("X-1", CardType::Digimon, None, Some(head));
            normalize_localization(&mut loc, &core);
            assert_eq!(loc.effect.as_deref(), Some(head), "moved: {head}");
            assert_eq!(loc.inherited_effect, None);
        }
        // A genuine inherited box FIRST (BT22-050) stays put — never split.
        let (mut loc, core) = fixture(
            "BT22-050",
            CardType::Digimon,
            None,
            Some("【連線時】A。〈連線〉B。"),
        );
        normalize_localization(&mut loc, &core);
        assert_eq!(
            loc.inherited_effect.as_deref(),
            Some("【連線時】A。〈連線〉B。")
        );
        // A genuine inherited KEYWORD (en fullwidth ＜…＞) stays put.
        let (mut loc, core) = fixture("X-2", CardType::Digimon, None, Some("＜Blocker＞"));
        normalize_localization(&mut loc, &core);
        assert_eq!(loc.inherited_effect.as_deref(), Some("＜Blocker＞"));
    }
}
