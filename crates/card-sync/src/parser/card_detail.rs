//! `card_detail` parser — `hk.digimoncard.com` (Traditional Chinese).
//!
//! Layout differs from `popupCol`: `ul.cardinfo_head` (no/`cardno`/`cardtype`/
//! `cardlv` `<li>`), `div.card_name`, and `<dl><dt>中文標籤</dt><dd>…</dd>`.
//! Colors still use the language-neutral `cardColor_<x>` class.

use super::{
    colors_in, direct_text, errata_marked, fix_card_number, non_empty, normalize,
    option_trait_is_not_an_attribute, parse_digivolve, parse_int, print_identity, sel,
    split_traits, text_of,
};
use domain::{CardCore, CardLocalization, CardType, ParsedCard};
use scraper::{ElementRef, Html};

pub fn parse_cards(html: &str, lang: &str, source_url: Option<&str>) -> Vec<ParsedCard> {
    let doc = Html::parse_document(html);
    let card = sel("div.card_detail");
    doc.select(&card)
        .filter_map(|el| parse_card(el, lang, source_url))
        .collect()
}

fn parse_card(card: ElementRef, lang: &str, source_url: Option<&str>) -> Option<ParsedCard> {
    let head_li = sel("ul.cardinfo_head li");
    let li_no = sel("li.cardno");
    let li_type = sel("li.cardtype");
    let li_lv = sel("li.cardlv");
    let name_sel = sel("div.card_name");
    let img = sel("div.card_img img");
    let dl = sel("dl");
    let dt = sel("dt");
    let dd = sel("dd");

    let card_number = card
        .select(&li_no)
        .next()
        .map(text_of)
        .map(|s| fix_card_number(&s))?;
    if card_number.is_empty() {
        return None;
    }

    let image_src = card
        .select(&img)
        .next()
        .and_then(|e| e.value().attr("src"))
        .map(|s| s.to_string());
    // A missing image src is no evidence of which face this is, so it must NOT collapse to
    // "the unmarked face" the way `unwrap_or(0)` did.
    let print = print_identity(image_src.as_deref());
    let errata_marked = errata_marked(card);

    let name = card
        .select(&name_sel)
        .next()
        .map(text_of)
        .unwrap_or_default();
    let card_type = card
        .select(&li_type)
        .next()
        .and_then(|e| CardType::from_source(&text_of(e)))
        .unwrap_or(CardType::Digimon);
    let level = card
        .select(&li_lv)
        .next()
        .and_then(|e| parse_int(&text_of(e)));
    // Rarity is the head <li> without a class.
    let rarity = card
        .select(&head_li)
        .find(|li| li.value().classes().next().is_none())
        .map(text_of)
        .filter(|s| !s.is_empty());

    let mut colors = Vec::new();
    let mut dp = None;
    let mut play_cost = None;
    let mut attribute = None;
    let mut form = None;
    let mut digi_types = Vec::new();
    let mut digivolve = Vec::new();
    let mut effect = None;
    let mut inherited_effect = None;
    let mut securities: Vec<String> = Vec::new();

    for dl_el in card.select(&dl) {
        let Some(dt_el) = dl_el.select(&dt).next() else {
            continue;
        };
        let Some(v) = dl_el.select(&dd).next() else {
            continue;
        };
        match text_of(dt_el).as_str() {
            "顏色" => colors = colors_in(v),
            "型態" => form = non_empty(direct_text(v)),
            "屬性" => attribute = non_empty(text_of(v)),
            "類型" => digi_types = split_traits(&text_of(v)),
            "DP" => dp = parse_int(&text_of(v)),
            "消耗值" => play_cost = parse_int(&text_of(v)),
            l if l.starts_with("進化消耗") => {
                if let Some(req) = parse_digivolve(v) {
                    digivolve.push(req);
                }
            }
            "上方效果" => {
                let (main, sec) = split_security(v);
                effect = main;
                securities.extend(sec);
            }
            "下方效果" => {
                let (inh, sec) = split_security(v);
                inherited_effect = inh;
                securities.extend(sec);
            }
            _ => {} // 獲取方法 etc.
        }
    }

    let mut parsed = ParsedCard {
        core: CardCore {
            card_number,
            colors,
            card_type,
            level,
            dp,
            play_cost,
            attribute,
            form,
            digivolve_requirements: digivolve,
        },
        print,
        errata_marked,
        localization: CardLocalization {
            language: lang.to_string(),
            parallel_id: print.parallel_index(),
            rarity,
            name,
            effect,
            inherited_effect,
            security_effect: (!securities.is_empty()).then(|| securities.join("\n")),
            digi_types,
            image_path: None,
            source_url: source_url.map(|s| s.to_string()),
        },
        image_src,
    };
    option_trait_is_not_an_attribute(&mut parsed);
    Some(parsed)
}

/// The zh-Hant security-effect marker (bracketed). The bare term `安全區`
/// (no brackets) is just the security-stack zone reference and must NOT match.
const SECURITY_MARK: &str = "【安全區】";

/// A top-level effect section starts at a `<br>` OR — when hk. runs several sections together in
/// ONE `<br>`-segment — right after a full-stop `。` immediately followed by the section bracket
/// `【`. So the `【安全區】` section ends at the first such `。【` inside its segment: the `。`-closed
/// sentence before it is security, what follows is the next (main) section.
///
/// The leading `。` is load-bearing: it tells a real section start apart from a mid-sentence
/// REFERENCE to a marker (BT1-094 "發揮此張卡片的【主要】效果" — `【主要】` follows `的`, never `。`, so
/// it is not cut). Validated corpus-wide: every `。【…】` inside a zh-Hant `security_effect` is a
/// genuine bundled main/trigger section (incl. Tamer `【我方回合】`/`【對方回合】` continuous effects),
/// never an in-section continuation.
///
/// Assumption (keyed to hk.'s print convention): a standalone `【…】` bracket after `。` is always a
/// NEW section header. A one-shot [Security] effect phrases any lasting grant inline (`直到回合結束`/
/// `本回合中`), not as a standalone `【雙方回合】`-style header — so it has no in-section `。【`. If a
/// future card ever grants a continuous clause via a standalone `。【turn-scope】` *inside* its
/// security effect, that clause would be mis-cut to main; re-validate the corpus when adding sets.
const SECTION_BREAK: &str = "。【";

/// Split an effect cell into `(main, security)` by the card's printed section structure, which hk.
/// expresses two ways (sometimes mixed on one card): `<br>` between sections, and — within a single
/// `<br>`-segment — `。【` (a `。`-closed sentence then the next section bracket). The section
/// CARRYING `【安全區】` (up to its first `。【`) is the security effect; everything else is main. This
/// is reliable where the old "from `【安全區】` to end-of-string" marker scan was not:
/// - a `【安全區】` effect that merely REFERENCES another marker mid-text stays whole (BT1-094
///   "【安全區】發揮此張卡片的【主要】效果" — `的【主要】` is not `。【`, so it is not cut);
/// - a non-security section printed AFTER `【安全區】` (a `【主要】`/`【登場時】`/… following it — the
///   238-card bug, incl. ST22-08) stays in the MAIN effect, whether hk. separated it with a `<br>`
///   or ran it together as `…。【主要】…`. (`text_of` strips `<br>`, which is why the marker-to-EOS
///   scan over-captured both layouts.)
fn split_security(el: ElementRef) -> (Option<String>, Option<String>) {
    split_security_segments(&br_segments(el))
}

/// The element's text split at each `<br>` boundary (raw, un-normalized — the caller normalizes).
/// Walks descendants so nested `<span>` text is kept; `<br>` between sections starts a new segment.
fn br_segments(el: ElementRef) -> Vec<String> {
    let mut segs = Vec::new();
    let mut cur = String::new();
    for n in el.descendants() {
        let v = n.value();
        if let Some(t) = v.as_text() {
            cur.push_str(t);
        } else if v.as_element().is_some_and(|e| e.name() == "br") {
            segs.push(std::mem::take(&mut cur));
        }
    }
    segs.push(cur);
    segs
}

/// Partition `<br>` sections into `(main, security)`. A section counts as security from its
/// `【安全區】` marker up to the first `。【` boundary (the next section start when hk. runs sections
/// together in one `<br>`-segment — see `SECTION_BREAK`); the rest of that segment is main. Text
/// printed BEFORE `【安全區】` (rare) also stays main — the safety net for a `【安全區】` mid-segment.
fn split_security_segments(segments: &[String]) -> (Option<String>, Option<String>) {
    let mut main = String::new();
    let mut sec = String::new();
    for seg in segments {
        let Some(p) = seg.find(SECURITY_MARK) else {
            main.push_str(seg);
            continue;
        };
        main.push_str(&seg[..p]);
        let tail = &seg[p..];
        match tail.find(SECTION_BREAK) {
            // Keep the closing `。` in the security sentence; the next section (`【…`) is main.
            Some(q) => {
                let cut = q + "。".len();
                sec.push_str(&tail[..cut]);
                main.push_str(&tail[cut..]);
            }
            None => sec.push_str(tail),
        }
    }
    (
        none_if_blank(&normalize(&main)),
        none_if_blank(&normalize(&sec)),
    )
}

fn none_if_blank(s: &str) -> Option<String> {
    let t = s.trim();
    (!t.is_empty()).then(|| t.to_string())
}

#[cfg(test)]
mod tests {
    use super::{split_security, split_security_segments};
    use scraper::Html;

    /// Parse an effect-cell HTML fragment (text + `<br>` section breaks) and run the split.
    fn split(html: &str) -> (Option<String>, Option<String>) {
        let frag = Html::parse_fragment(html);
        split_security(frag.root_element())
    }

    #[test]
    fn security_only_section_is_all_security() {
        let (main, sec) = split("【安全區】不需耗費消耗值即可登場。");
        assert!(main.is_none());
        assert_eq!(sec.as_deref(), Some("【安全區】不需耗費消耗值即可登場。"));
    }

    #[test]
    fn bare_zone_reference_is_not_security() {
        // `安全區` without 【】 is the zone reference, not the security marker → all main.
        let (main, sec) = split("【攻擊時】從我方安全區最上面廢除1張卡片。");
        assert_eq!(
            main.as_deref(),
            Some("【攻擊時】從我方安全區最上面廢除1張卡片。")
        );
        assert!(sec.is_none());
    }

    #[test]
    fn main_br_then_security() {
        let (main, sec) = split("【登場時】抽1張卡。<br>【安全區】登場此卡。");
        assert_eq!(main.as_deref(), Some("【登場時】抽1張卡。"));
        assert_eq!(sec.as_deref(), Some("【安全區】登場此卡。"));
    }

    // The 238-card bug (ST22-08 shape): a 【主要】 section printed AFTER 【安全區】 must stay in the
    // MAIN effect, not be swallowed into security. Reverting to the marker-to-end-of-string scan
    // fails this (it would put both 【安全區】 AND 【主要】 in security_effect).
    #[test]
    fn security_then_main_keeps_main_out_of_security() {
        let (main, sec) = split(
            "場上存在我方馴獸師時，這張卡片可無視顏色條件。<br>\
             【安全區】消滅對方1隻DP值最低的數碼寶貝。之後，將這張卡片加入手牌。<br>\
             【主要】這張卡片不需耗費消耗值即可與我方1隻數碼寶貝連線。",
        );
        assert_eq!(
            sec.as_deref(),
            Some("【安全區】消滅對方1隻DP值最低的數碼寶貝。之後，將這張卡片加入手牌。"),
            "security is ONLY the 【安全區】 section"
        );
        let m = main.expect("a main effect");
        assert!(
            m.contains("【主要】"),
            "the 【主要】 section stays in the main effect"
        );
        assert!(
            m.contains("無視顏色條件"),
            "the colour-waiver stays in the main effect"
        );
        assert!(
            !m.contains("【安全區】"),
            "the security section is removed from the main effect"
        );
    }

    // BT1-094: a 【安全區】 effect that REFERENCES 【主要】 mid-text is ONE section → all security.
    // The inner 【主要】 follows 的 (not 。【), so neither the <br> split nor the 。【 cut touches it —
    // this is the false-positive guard for the within-segment cut.
    #[test]
    fn security_referencing_main_marker_stays_whole() {
        let (main, sec) = split("【安全區】發揮此張卡片的【主要】效果。");
        assert!(main.is_none(), "no separate main section");
        assert_eq!(
            sec.as_deref(),
            Some("【安全區】發揮此張卡片的【主要】效果。")
        );
    }

    // The same-segment 238-card variant (ST7-06 shape): hk. runs 【安全區】 and the next section
    // together in ONE <br>-segment as "…。【登場時】…". The 。【 cut must still pull the 【登場時】
    // section into MAIN. Reverting the cut (security = 【安全區】-to-end) fails this — the 【登場時】
    // section lands in security.
    #[test]
    fn same_segment_security_then_main_is_split() {
        let (main, sec) = split(
            "【安全區】對戰結束時，不需耗費消耗值即可登場。【登場時】消滅對方1隻DP值4000以下的數碼寶貝。",
        );
        assert_eq!(
            sec.as_deref(),
            Some("【安全區】對戰結束時，不需耗費消耗值即可登場。"),
            "security stops at the first 。【 boundary"
        );
        let m = main.expect("a main effect");
        assert!(
            m.starts_with("【登場時】"),
            "the 【登場時】 section moves to main"
        );
        assert!(!m.contains("【安全區】"));
    }

    // BT7-089 (Tamer): the section after 【安全區】 is a turn-scope continuous effect 【我方回合】.
    // It is the Tamer's MAIN effect, NOT an in-section continuation of security, so the 。【 cut
    // must move it to main. (Corpus check confirmed every 。【turn-scope】 in security is this case.)
    #[test]
    fn same_segment_security_then_turn_section_is_split() {
        let (main, sec) = split(
            "【安全區】不需耗費消耗值即可登場。【我方回合】將此馴獸師進化成綠色數碼寶貝時，耗費進化消耗值-1。",
        );
        assert_eq!(sec.as_deref(), Some("【安全區】不需耗費消耗值即可登場。"),);
        let m = main.expect("a main effect");
        assert!(
            m.contains("【我方回合】"),
            "the 【我方回合】 section moves to main"
        );
    }

    // EX2-054 shape: three sections in one segment (【安全區】…。【登場時】…。【對方回合】…). The cut is at
    // the FIRST 。【 only — security is the 【安全區】 sentence; both later sections concatenate to main.
    #[test]
    fn same_segment_cuts_only_at_first_boundary() {
        let (main, sec) = split(
            "【安全區】不進行戰鬥，此卡不需耗費消耗值即可登場。【登場時】《復活+1》。【對方回合】《安全區攻擊-1》。",
        );
        assert_eq!(
            sec.as_deref(),
            Some("【安全區】不進行戰鬥，此卡不需耗費消耗值即可登場。"),
        );
        let m = main.expect("a main effect");
        assert!(m.contains("【登場時】") && m.contains("【對方回合】"));
        assert!(!m.contains("【安全區】"));
    }

    // Same segment, main printed BEFORE security (no <br>): the text before 【安全區】 (p > 0) stays
    // in main, and the 【安全區】 section (no trailing 。【) is all security. Exercises the
    // pre-marker safety net in one unbroken cell.
    #[test]
    fn same_segment_main_then_security_keeps_prefix_in_main() {
        let (main, sec) = split("【登場時】抽1張卡。【安全區】不需耗費消耗值即可登場。");
        assert_eq!(main.as_deref(), Some("【登場時】抽1張卡。"));
        assert_eq!(sec.as_deref(), Some("【安全區】不需耗費消耗值即可登場。"));
    }

    // The partition core (no HTML): a security section in the MIDDLE is pulled out; the other
    // sections concatenate into the main effect.
    #[test]
    fn segments_partition_extracts_middle_security() {
        let segs = vec![
            "色條件。".to_string(),
            "【安全區】消滅。".to_string(),
            "【主要】連線。".to_string(),
        ];
        let (main, sec) = split_security_segments(&segs);
        assert_eq!(sec.as_deref(), Some("【安全區】消滅。"));
        assert_eq!(main.as_deref(), Some("色條件。【主要】連線。"));
    }
}
