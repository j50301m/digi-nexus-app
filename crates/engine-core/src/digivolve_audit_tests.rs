//! Printed evolution evidence is checked at two different strengths.
//!
//! Structured cost-area rows and retained Appmon grade evidence are compared with authored routes.
//! The older special-condition count is only an omission detector: it cannot establish that a
//! name, trait, cost, DNA pair, or effect restriction is correct. Those require the per-card
//! census and behavior regressions documented alongside the spec.

use crate::card_source_test_support::printed_corpus_at;
use std::collections::HashMap;
use std::path::Path;

/// One card's printed digivolution shape, from `storage/cards.jsonl`.
struct Printed {
    /// The structured cost-area lines the crawler captured.
    cost_area: usize,
    /// `: Cost N` clauses inside the card's `[Special Digivolution Condition]` segment.
    special: usize,
}

/// The `[Special Digivolution Condition]` segment of an English effect text, and how many priced
/// lines it holds.
///
/// The segment ends at the next bracketed TIMING label. `[Digivolve]` is NOT a terminator: it is
/// what OPENS most special conditions, and treating it as one is precisely the bug that made the
/// first version of this detector return an empty segment for every card it was built to catch.
fn special_lines(effect: &str) -> usize {
    const MARKER: &str = "[Special Digivolution Condition]";
    // Any bracketed label that ENDS the condition box. `[Link …]` and `[Special Rule]` matter as
    // much as the timings: a `[Link Condition] ＜Link＞ [Appmon] trait: Cost 1` sitting below the
    // condition is a LINK price, and letting the segment run into it counted it as a second
    // digivolution line on BT24-053 and BT21-071.
    const TERMINATORS: [&str; 19] = [
        "[On Play]",
        "[When ",
        "[Security]",
        "[Main]",
        "[All Turns]",
        "[Your Turn]",
        "[Opponent",
        "[Start of",
        "[End of",
        "[Counter]",
        "[Rule]",
        "[Delay]",
        "[DNA Digivolve]",
        "[Burst Digivolve]",
        "[Special Rule]",
        "[Link DP]",
        "[Link Condition]",
        "[Link Effect]",
        "[Inherited",
    ];
    let mut total = 0;
    let mut rest = effect;
    while let Some(at) = rest.find(MARKER) {
        let body = &rest[at + MARKER.len()..];
        let end = TERMINATORS
            .iter()
            .filter_map(|t| body.find(t))
            .min()
            .unwrap_or(body.len());
        total += count_priced_lines(&body[..end]);
        rest = &body[end..];
    }
    total
}

/// Priced lines that are DIGIVOLUTION lines, i.e. `": Cost 3"` occurrences that follow a
/// `[Digivolve]` opener within the segment.
///
/// The `[Special Digivolution Condition]` box is shared real estate: `[DNA Digivolution]` and
/// `[App Fusion]` conditions print in it too, and those are carried by their own `CardDef` fields,
/// not by `digivolve`. Counting every priced line in the box reported nine DNA/App-Fusion cards as
/// missing digivolution lines they never printed.
fn count_priced_lines(segment: &str) -> usize {
    let mut total = 0;
    for chunk in segment.split("[Digivolve]").skip(1) {
        // Stop at the next non-Digivolve opener so a following DNA/App-Fusion line is not counted.
        let end = ["[DNA Digivolution]", "[App Fusion]"]
            .iter()
            .filter_map(|t| chunk.find(t))
            .min()
            .unwrap_or(chunk.len());
        total += priced(&chunk[..end]);
    }
    total
}

/// Priced lines in one `[Digivolve]` chunk. TWO printings exist and both are digivolution lines:
///
///   * BT14 and later: `Lv.3 w/[Agumon] in name: Cost 2` — the price trails after a colon.
///   * BT8–BT13 / EX3 / EX4 / RB1: `0 from Lv.2 w/[Xros Heart] in traits` — the price LEADS, and
///     there is no "Cost" at all. 186 cards print this way; a detector that only knows the newer
///     form examines none of them and reports green, which is how this one shipped.
fn priced(segment: &str) -> usize {
    let trailing = segment
        .match_indices(':')
        .filter(|(i, _)| {
            let after = segment[i + 1..].trim_start();
            after
                .strip_prefix("Cost")
                .is_some_and(|r| r.trim_start().starts_with(|c: char| c.is_ascii_digit()))
        })
        .count();
    if trailing > 0 {
        return trailing;
    }
    // Leading-price form: the chunk opens with the digits, then "from".
    let head = segment.trim_start();
    let digits = head.chars().take_while(char::is_ascii_digit).count();
    usize::from(digits > 0 && head[digits..].trim_start().starts_with("from"))
}

/// Parse the dump. A malformed line is skipped; an unreadable file is fatal, per the sibling gates
/// in `cards/mod.rs` — a gate that cannot load its evidence must not report green.
fn printed_from(jsonl: &str) -> HashMap<String, Printed> {
    #[derive(serde::Deserialize)]
    struct Loc {
        effect: Option<String>,
    }
    #[derive(serde::Deserialize)]
    struct Req {
        /// This older count covers numeric levels only. The exact circle audit below also
        /// validates ordinary Tamer and Appmon grade requirements.
        level: Option<u8>,
    }
    #[derive(serde::Deserialize)]
    struct Card {
        card_number: String,
        #[serde(default)]
        digivolve_requirements: Vec<Req>,
        localizations: HashMap<String, Loc>,
    }
    let mut out = HashMap::new();
    for line in jsonl.lines().filter(|l| !l.trim().is_empty()) {
        let Ok(card) = serde_json::from_str::<Card>(line) else {
            continue;
        };
        let effect = card
            .localizations
            .get("en")
            .and_then(|l| l.effect.as_deref())
            .unwrap_or_default();
        out.insert(
            card.card_number,
            Printed {
                cost_area: card
                    .digivolve_requirements
                    .iter()
                    .filter(|r| r.level.is_some())
                    .count(),
                special: special_lines(effect),
            },
        );
    }
    out
}

#[test]
fn the_segment_parser_sees_what_the_card_prints() {
    // The exact ST16-08 shape the first detector went blind on: `[Digivolve]` opens the condition
    // and `[Security]` ends it.
    assert_eq!(
        special_lines(
            "[Special Digivolution Condition] [Digivolve] Lv.3 w/[Gabumon] in name: Cost 2\n\
             [Security] You may play 1 [Gabumon] or 1 Tamer card"
        ),
        1,
        "a `[Digivolve]`-opened condition must not be read as terminated by its own opener"
    );
    // Two priced lines in one segment.
    assert_eq!(
        special_lines(
            "[Special Digivolution Condition] [Digivolve] Lv.4 w/[X] trait: Cost 3 [Digivolve] \
             [Y]: Cost 0\n[On Play] draw 1"
        ),
        2
    );
    // No special condition at all, and "Cost" in prose without a number.
    assert_eq!(
        special_lines("[On Play] reduce the play Cost of 1 Digimon"),
        0
    );
    assert_eq!(special_lines(""), 0);
    // The box is shared: DNA and App Fusion conditions live here too and are carried by other
    // CardDef fields. Counting them reported cards as missing a digivolution line they never print.
    assert_eq!(
        special_lines(
            "[Special Digivolution Condition] [DNA Digivolution] Red Lv.4 + yellow Lv.4: Cost 0"
        ),
        0
    );
    assert_eq!(
        special_lines(
            "[Special Digivolution Condition] [App Fusion] [Gatchmon] & [Navimon]: Cost 0"
        ),
        0
    );
    // A link price below the condition is not a digivolution line (BT24-053's shape).
    assert_eq!(
        special_lines(
            "[Special Digivolution Condition] [Digivolve] Lv.2 w/[Appmon] trait: Cost 0\n\
             ＜Blocker＞\n[Link Condition] ＜Link＞ [Appmon] trait: Cost 1"
        ),
        1
    );
    // The pre-BT14 printing: the price LEADS and there is no "Cost". 186 cards print this way.
    assert_eq!(
        special_lines(
            "[Special Digivolution Condition] [Digivolve] 0 from Lv.2 w/[Xros Heart] in traits"
        ),
        1
    );
    // `[Burst Digivolve]` (5 cards) ends the box; `[Blast Digivolve]` never appears in the corpus
    // at all — it prints as ＜Blast Digivolve＞ — so the old terminator list guarded nothing.
    assert_eq!(
        special_lines(
            "[Special Digivolution Condition] [Digivolve] [ShineGreymon]: Cost 0\n\
             [Burst Digivolve] Lv.5 w/[X] trait: Cost 4"
        ),
        1
    );
    // A real digivolve line followed by a DNA line counts once.
    assert_eq!(
        special_lines(
            "[Special Digivolution Condition] [Digivolve] Lv.3 w/[X] in name: Cost 2 \
             [DNA Digivolution] Red Lv.4 + yellow Lv.4: Cost 0"
        ),
        1
    );
}

#[test]
fn a_printed_special_digivolution_condition_has_a_line_in_the_engine() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../storage/cards.jsonl")
        .canonicalize()
        .expect("storage/cards.jsonl must exist — this gate's oracle");
    let jsonl = printed_corpus_at(&path);
    let printed = printed_from(&jsonl);

    // Cards whose DUMP entry is wrong, not whose CardDef is short. An entry needs a reason, and
    // the reason has to be checkable — "the crawler wrote a line the card does not print".
    //
    // EMPTY as of 2026-08-22, and emptied on evidence rather than on faith: every entry it held
    // was re-checked against the card's own printed image after the re-crawl, and each
    // one had become a claim about a dump that no longer says that. BT18-018 / BT18-042 went in
    // 2026-08-20 (their tri-colour cost line is real, printed in EN as "Digivolve Cost 1:
    // RedGreenBlue 5 from Lv.5" and JA as 「進化条件1 → 赤緑青 Lv.5から5」); the remaining eleven
    // and then BT13-088 went with the re-crawl that made the dump right. BT13-088's removal was
    // proven, not assumed: with the list emptied this gate still passes.
    //
    // Before adding an entry: check the card's IMAGE first. Every entry this list ever held was
    // a transcription bug that a re-crawl later fixed — none was a card the dump could never get
    // right. An entry nobody re-checks becomes a decoration that hides the defect it names.
    const DUMP_IS_WRONG: [(&str, &str); 0] = [];

    let mut short = Vec::new();
    let mut examined = 0usize;
    for def in crate::cards::all_cards() {
        if DUMP_IS_WRONG.iter().any(|(n, _)| *n == def.number) {
            continue;
        }
        let Some(p) = printed.get(def.number) else {
            continue; // absent from the dump: the prompt-name gate already fails those loudly
        };
        if p.special == 0 {
            continue;
        }
        examined += 1;
        let carried = def.digivolve.len()
            + def.conditional_digivolve_from.len()
            + def.digivolve_onto_tamer.len();
        if carried < p.cost_area + p.special {
            short.push(format!(
                "{}: prints {} cost-area + {} special = {}, engine carries {}",
                def.number,
                p.cost_area,
                p.special,
                p.cost_area + p.special,
                carried
            ));
        }
    }
    // Anti-vacuity, the shape `card_text.rs` and the prompt gate already use: every `continue`
    // above is a silent pass, so a moved dump or a renamed JSON field would examine nothing and
    // report success in 0.00s. Floors are set well under the 2026-08-20 readings (3970 cards in
    // the registry, 923 of them printing a priced special condition).
    assert!(
        printed.len() > 3000,
        "only {} cards parsed out of storage/cards.jsonl — the dump's shape changed and this gate \
         examined almost nothing",
        printed.len()
    );
    assert!(
        examined > 800,
        "only {examined} cards reached the comparison — the condition parser stopped matching and \
         this gate is passing vacuously"
    );

    short.sort();
    assert!(
        short.is_empty(),
        "{} card(s) print a [Special Digivolution Condition] the engine has no line for — a \
         digivolution the card face allows and the engine refuses:\n{}",
        short.len(),
        short.join("\n")
    );
}

/// A colour list inside ONE digivolution requirement slot is an OR, not an AND — Q2965
/// (BT18-041, 2024-06-21) reads a printed multi-colour requirement as "a level 5 blue OR yellow
/// Digimon". `docs/rulings/evolution-and-movement.md` applies the OR reading to every such slot,
/// including BT4-090/091 and BT15-102 where the requirement differs from the card's colours.
///
/// `digivolve_line_ok` (`sim/mod.rs`) ANDs `req.colors` — that capability itself is NOT removed
/// (deliberately keeps `DigivolveReq.colors` semantics unchanged), but no in-set card may
/// use it for more than one colour: an OR requirement is authored as MULTIPLE single-colour lines
/// (the BT3-027 / ST9-06 / BT18-018 / BT18-042 convention). This gate is the backstop — the next
/// multi-colour card that gets authored as one AND line turns this red instead of shipping silent.
#[test]
fn no_digivolve_requirement_lists_more_than_one_colour() {
    let mut offenders = Vec::new();
    let mut examined = 0usize;
    for def in crate::cards::all_cards() {
        examined += 1;
        for (i, req) in def.digivolve.iter().enumerate() {
            if req.colors.len() > 1 {
                offenders.push(format!(
                    "{} ({}) digivolve[{i}]: colors={:?}",
                    def.number, def.name, req.colors
                ));
            }
        }
    }
    // Anti-vacuity, the shape the sibling gates in this file already use: if `all_cards()` ever
    // returned an empty registry (a build-script regression, a bad filter), this loop finds zero
    // offenders and reports green having examined nothing — the same silent-pass failure mode the
    // other two gates in this file guard against.
    assert!(
        examined > 3000,
        "only {examined} cards were examined via all_cards() — the registry is empty or far \
         smaller than expected, and this gate would pass vacuously"
    );
    offenders.sort();
    assert!(
        offenders.is_empty(),
        "{} DigivolveReq line(s) carry more than one colour in a SINGLE requirement slot — a \
         colour list in one slot is an OR (Q2965), so each of these must be split into \
         single-colour lines, not encoded as `colors: &[A, B, ...]` AND. Zero named exceptions:\n{}",
        offenders.len(),
        offenders.join("\n")
    );
}

fn dump_color_to_engine(s: &str) -> Option<crate::Color> {
    use crate::Color;
    match s {
        "red" => Some(Color::Red),
        "blue" => Some(Color::Blue),
        "yellow" => Some(Color::Yellow),
        "green" => Some(Color::Green),
        "black" => Some(Color::Black),
        "purple" => Some(Color::Purple),
        "white" => Some(Color::White),
        _ => None,
    }
}

/// Structured cost-area data can be compared without parsing effect text. This checks every
/// field of the compiled requirement, so an extra name/trait/cost bound cannot narrow a circle.
/// Special conditions are reviewed separately; they need not look like a cost-area circle.
#[test]
fn every_printed_cost_area_line_has_an_exact_engine_requirement() {
    #[derive(serde::Deserialize)]
    struct PrintedReq {
        colors: Vec<String>,
        level: Option<u8>,
        cost: Option<i32>,
    }
    #[derive(serde::Deserialize)]
    struct PrintedCard {
        card_number: String,
        digivolve_requirements: Vec<PrintedReq>,
    }
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../storage/cards.jsonl");
    let jsonl = printed_corpus_at(&path);
    let mut by_number = HashMap::new();
    for (index, line) in jsonl
        .lines()
        .enumerate()
        .filter(|(_, l)| !l.trim().is_empty())
    {
        let card: PrintedCard = serde_json::from_str(line)
            .unwrap_or_else(|error| panic!("invalid card data at line {}: {error}", index + 1));
        assert!(
            by_number
                .insert(card.card_number, card.digivolve_requirements)
                .is_none(),
            "duplicate card number at line {}",
            index + 1,
        );
    }

    #[derive(serde::Deserialize)]
    struct FormCircle {
        card: String,
        grade: String,
        cost: i32,
    }
    #[derive(serde::Deserialize)]
    struct FormEvidence {
        cards: Vec<FormCircle>,
    }
    let evidence: FormEvidence =
        serde_json::from_str(include_str!("fixtures/appmon-ordinary-form-routes.json"))
            .expect("official form-circle evidence");
    let mut form_rows = 0;
    let mut official_form_cards = 0;
    let mut tamer_rows = 0;
    let mut missing = Vec::new();
    let mut examined = 0;
    for def in crate::cards::all_cards()
        .into_iter()
        .filter(|card| !card.token)
    {
        let reqs = by_number
            .get(def.number)
            .unwrap_or_else(|| panic!("{}: missing official card data", def.number));
        // Some official circles are absent from the crawler output (EX10-017). Retained
        // per-card evidence is independently binding, even when no null-level row was captured.
        if let Some(row) = evidence.cards.iter().find(|row| row.card == def.number) {
            official_form_cards += 1;
            assert!(
                def.digivolve.iter().any(|actual| {
                    actual.traits == [row.grade.as_str()]
                        && *actual
                            == crate::DigivolveReq {
                                traits: actual.traits,
                                cost: row.cost,
                                ..crate::DigivolveReq::EMPTY
                            }
                }),
                "{}: missing unconstrained-colour {} circle at cost {}",
                def.number,
                row.grade,
                row.cost
            );
        }
        for req in reqs {
            let cost = req
                .cost
                .unwrap_or_else(|| panic!("{}: unreadable cost", def.number));
            let Some(level) = req.level else {
                if let Some(row) = evidence.cards.iter().find(|row| row.card == def.number) {
                    form_rows += 1;
                    assert!(
                        req.colors.is_empty(),
                        "{}: form circle colour data changed",
                        def.number
                    );
                    assert_eq!(row.cost, cost, "{}: official form circle cost", def.number);
                } else {
                    assert!(
                        !req.colors.is_empty(),
                        "{}: unclassified nonnumeric circle",
                        def.number
                    );
                    tamer_rows += 1;
                    for color in &req.colors {
                        let color = dump_color_to_engine(color).expect("known Tamer colour");
                        assert!(
                            def.digivolve_onto_tamer.iter().any(|route| {
                                if route.method.treats_as_digimon()
                                    || route.color != Some(color)
                                    || !route.names.is_empty()
                                    || route.min_under_cards != 0
                                    || route.under_pred.is_some()
                                {
                                    return false;
                                }
                                match route.cost {
                                    crate::SpiritCost::Memory(amount) => amount == cost,
                                    crate::SpiritCost::PrintedLine => {
                                        def.digivolve.iter().any(|actual| {
                                            actual.colors == [color]
                                                && *actual
                                                    == crate::DigivolveReq {
                                                        colors: actual.colors,
                                                        level: Some(
                                                            route.method.printed_cost_level(),
                                                        ),
                                                        cost,
                                                        ..crate::DigivolveReq::EMPTY
                                                    }
                                        })
                                    }
                                    crate::SpiritCost::PlaceCards { .. } => false,
                                }
                            }),
                            "{}: missing plain {color:?} Tamer circle at cost {cost}",
                            def.number
                        );
                    }
                }
                continue;
            };
            let alternatives =
                if req.colors.is_empty() {
                    vec![None]
                } else {
                    req.colors
                        .iter()
                        .map(|color| {
                            Some(dump_color_to_engine(color).unwrap_or_else(|| {
                                panic!("{}: unknown colour {color}", def.number)
                            }))
                        })
                        .collect()
                };
            for color in alternatives {
                examined += 1;
                // A printed colour list is OR (Q2965), represented by one line per colour.
                if !def.digivolve.iter().any(|actual| {
                    actual.colors == color.as_slice()
                        && *actual
                            == crate::DigivolveReq {
                                colors: actual.colors,
                                level: Some(level),
                                cost,
                                ..crate::DigivolveReq::EMPTY
                            }
                }) {
                    missing.push(format!("{}: {color:?} Lv.{level} cost {cost}", def.number));
                }
            }
        }
    }
    assert!(
        examined > 3000,
        "only {examined} numeric circle alternatives examined"
    );
    assert_eq!(
        official_form_cards,
        evidence.cards.len(),
        "every official form-circle evidence row was used"
    );
    assert!(form_rows >= 44, "captured form circles were skipped");
    assert!(tamer_rows >= 22, "nonnumeric Tamer circles were skipped");
    missing.sort();
    assert!(
        missing.is_empty(),
        "printed circles without an exact requirement:\n{}",
        missing.join("\n")
    );
}

/// A digivolve cost the dump could not read is a defect someone has to look at, not a value.
///
/// Only the face the official site leaves untagged writes these columns (`ADR-0006 in docs/architecture.md`), so a
/// `null` here means the card's own primary page printed a cost cell with no readable number —
/// unlike the tagged promo faces, whose blank cells were the ordinary cause before. Zero is a
/// legal cost, which is why the crawler no longer substitutes one: the substitution is what let
/// `ST20-11_P1`'s empty cell pass as a printed free digivolution through four specs.
///
/// This gate holds no exception list on purpose. An entry here would be a claim that a card the
/// dump cannot read is fine, and the only honest resolutions are a re-crawl or a print override.
#[test]
fn an_unreadable_digivolve_cost_in_the_dump_is_named() {
    #[derive(serde::Deserialize)]
    struct Req {
        cost: Option<i32>,
        level: Option<u8>,
    }
    #[derive(serde::Deserialize)]
    struct Card {
        card_number: String,
        #[serde(default)]
        digivolve_requirements: Vec<Req>,
    }
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../storage/cards.jsonl")
        .canonicalize()
        .expect("storage/cards.jsonl must exist — this gate's oracle");
    let jsonl = printed_corpus_at(&path);

    let mut unreadable = Vec::new();
    let mut lines_seen = 0usize;
    for line in jsonl.lines().filter(|l| !l.trim().is_empty()) {
        let Ok(card) = serde_json::from_str::<Card>(line) else {
            continue;
        };
        for (i, req) in card.digivolve_requirements.iter().enumerate() {
            lines_seen += 1;
            if req.cost.is_none() {
                unreadable.push(format!(
                    "{} line {i}: cost is null (level {:?})",
                    card.card_number, req.level
                ));
            }
        }
    }

    // Anti-vacuity: the same floor family as the sibling gates. If the field were renamed away,
    // serde's `Option` would deserialize every entry to `None`-free silence — but the line count
    // going to zero would not.
    assert!(
        lines_seen > 3000,
        "only {lines_seen} digivolve lines were read from the dump — the field was renamed or the \
         oracle shrank, and this gate is passing vacuously"
    );
    unreadable.sort();
    assert!(
        unreadable.is_empty(),
        "{} digivolve cost(s) in the dump are unreadable. Each one is a cost cell the official \
         page left blank on the face that defines the card, so it needs a ruling (a re-crawl, or \
         an entry in `crates/card-sync/data/print_overrides.json`) — NOT a substituted 0, which \
         is a legal cost and would hide it again:\n{}",
        unreadable.len(),
        unreadable.join("\n")
    );
}

/// A card's ATTRIBUTE cell is typed exactly as the official face prints it, and every word it
/// prints is reachable as a trait.
///
/// §2-3-2: "Traits: Includes form, attribute, type". 60 cards reference 「フリー」/「ワクチン種」/
/// 「データ種」/「ウィルス種」 as traits, and 57 more the App attributes 「ツール」/「システム」/
/// 「ソーシャル」/「ゲーム」/「エンタメ」/「ナビ」/「ライフ」 the same way; [`crate::Attribute`] has
/// a variant for every word the pool prints, so the cell never spills into `traits`.
///
/// The split this enforces is the one [`crate::Attribute`] was cut into: a cell that prints
/// nothing is `Absent` and offers no trait; a cell that prints the WORD `Unknown` (ja 「不明」 —
/// Calumon among them) is `Attribute::Unknown` and offers 「不明」. Before the split both were the
/// same variant, so those cards could not answer a read for a word printed on them.
///
/// The dump stores the cell in English (the English site's word); the variant's own trait word is
/// the Japanese the face prints, so the compare goes through the closed English → variant table
/// and the variants' words, never through a translation of the dump.
#[test]
fn a_cards_attribute_cell_is_reachable_as_a_trait() {
    #[derive(serde::Deserialize)]
    struct AttrCard {
        card_number: String,
        attribute: Option<String>,
    }
    fn typed(word: &str) -> Option<crate::Attribute> {
        use crate::Attribute;
        Some(match word {
            "Vaccine" => Attribute::Vaccine,
            "Virus" => Attribute::Virus,
            "Data" => Attribute::Data,
            "Free" => Attribute::Free,
            "Unknown" => Attribute::Unknown,
            "Variable" => Attribute::Variable,
            "Social" => Attribute::Social,
            "Tool" => Attribute::Tool,
            "System" => Attribute::System,
            "Game" => Attribute::Game,
            "Entertainment" => Attribute::Entertainment,
            "Navi" => Attribute::Navi,
            "Life" => Attribute::Life,
            "God" => Attribute::God,
            "Unidentified" => Attribute::Unidentified,
            "NO DATA" => Attribute::NoData,
            _ => return None,
        })
    }
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../storage/cards.jsonl")
        .canonicalize()
        .expect("storage/cards.jsonl must exist — this gate's oracle");
    let jsonl = printed_corpus_at(&path);
    let mut by_number: HashMap<String, Option<String>> = HashMap::new();
    for line in jsonl.lines().filter(|l| !l.trim().is_empty()) {
        if let Ok(c) = serde_json::from_str::<AttrCard>(line) {
            by_number.insert(c.card_number, c.attribute);
        }
    }

    /// The cards whose JAPANESE face prints an attribute the dump does not: the dump's cell is
    /// the English site's, and the source order takes the Japanese print. Recorded in
    /// `docs/official-card-text-overrides.md` so the next sweep does not read it as a new defect.
    /// All four entries are シスタモン ノワール, printing ウィルス種 with the 〈ルール〉 granting
    /// データ種 — the EN print is the mirror, and both end at the same pair (Q760). ST12-13 and
    /// BT23-077 print both halves in Japanese; BT6-084 and BT7-083 print the box only on the
    /// zh-Hans face, which grants 「数据种」 and so names the printed half by elimination (A−).
    const ATTRIBUTE_OVERRIDES: &[(&str, &str)] = &[
        ("ST12-13", "Virus"),
        ("BT23-077", "Virus"),
        ("BT6-084", "Virus"),
        ("BT7-083", "Virus"),
    ];

    let mut wrong = Vec::new();
    let mut compared = 0usize;
    let mut overridden = 0usize;
    for def in crate::cards::all_cards() {
        let Some(site) = by_number.get(def.number) else {
            continue;
        };
        compared += 1;
        let word = match ATTRIBUTE_OVERRIDES.iter().find(|(n, _)| *n == def.number) {
            Some((_, ja)) => {
                overridden += 1;
                Some(*ja)
            }
            None => site.as_deref().filter(|w| !w.is_empty()),
        };
        let Some(word) = word else {
            if !def.attribute.as_trait().is_empty() {
                wrong.push(format!(
                    "{} ({}): the official face prints NO attribute, the card file says {:?}",
                    def.number, def.name, def.attribute
                ));
            }
            continue;
        };
        match typed(word) {
            // `typed` is the exact inverse of `as_trait`, so comparing the WORDS says the same
            // thing as comparing the variants — and the enums do not carry `PartialEq`.
            Some(want) if def.attribute.as_trait() != want.as_trait() => wrong.push(format!(
                "{} ({}) attribute: the card file says {:?}, the official face prints {word:?}",
                def.number, def.name, def.attribute
            )),
            Some(_) => {}
            None => wrong.push(format!(
                "{} ({}): the attribute cell prints {word:?}, which no `Attribute` variant types",
                def.number, def.name
            )),
        }
    }
    assert!(
        compared > 3000,
        "only {compared} cards were compared against the dump — the join broke and this gate is \
         passing vacuously"
    );
    assert_eq!(
        overridden,
        ATTRIBUTE_OVERRIDES.len(),
        "an override row names a card this pool no longer holds"
    );
    wrong.sort();
    assert!(
        wrong.is_empty(),
        "{} card file(s) cannot answer a trait read for their own printed attribute (§2-3-2):\n{}",
        wrong.len(),
        wrong.join("\n")
    );
}

/// A card's FORM cell is typed exactly as the official face prints it, and every word it prints
/// is reachable as a trait.
///
/// §2-3-2 makes this load-bearing rather than cosmetic: "Traits: Includes form, attribute, type",
/// so the form cell is a TRAIT, read through `base_traits`. 85 cards reference
/// 「ハイブリッド体」 that way, 13 「アーマー体」, 7 「イーター」, 6 「デ・リーパー」, 1 「究極体」, and
/// 57 「アプモン」 — the second word of an Appmon grade's cell (「超/アプモン」; §2-3-2's slash puts
/// two traits in one cell, and the variant hands both back). A card whose form went missing
/// silently stops answering those — which is how 621 cards came to hold `Form::Unknown` while the
/// official list had their stage all along.
///
/// [`crate::Form`] has a variant for every cell the pool prints, so the cell never spills into
/// `traits`; an empty cell means the engine must not have invented a form either. The dump stores
/// the cell in English, so the compare goes through the closed English → variant table and the
/// variants' own Japanese words.
#[test]
fn every_word_in_a_cards_form_cell_is_reachable_as_a_trait() {
    #[derive(serde::Deserialize)]
    struct FormCard {
        card_number: String,
        form: Option<String>,
    }
    /// The printed cell → the [`crate::Form`] variant that types it.
    fn typed(cell: &str) -> Option<crate::Form> {
        use crate::Form;
        Some(match cell {
            "In-Training" => Form::InTraining,
            "Rookie" => Form::Rookie,
            "Champion" => Form::Champion,
            "Ultimate" => Form::Ultimate,
            "Mega" => Form::Mega,
            "Hybrid" => Form::Hybrid,
            "Armor Form" => Form::Armor,
            "D-Reaper" => Form::DReaper,
            "Eater" => Form::Eater,
            "Unknown" => Form::Unknown,
            "Stnd./Appmon" => Form::AppStandard,
            "Sup./Appmon" => Form::AppSuper,
            "Ult./Appmon" => Form::AppUltimate,
            "God/Appmon" => Form::AppGod,
            "Unknown/Appmon" => Form::AppUnknown,
            "Appmon" => Form::Appmon,
            _ => return None,
        })
    }
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../storage/cards.jsonl")
        .canonicalize()
        .expect("storage/cards.jsonl must exist — this gate's oracle");
    let jsonl = printed_corpus_at(&path);
    let mut by_number: HashMap<String, Option<String>> = HashMap::new();
    for line in jsonl.lines().filter(|l| !l.trim().is_empty()) {
        if let Ok(c) = serde_json::from_str::<FormCard>(line) {
            by_number.insert(c.card_number, c.form);
        }
    }

    let mut wrong = Vec::new();
    let mut compared = 0usize;
    for def in crate::cards::all_cards() {
        let Some(site) = by_number.get(def.number) else {
            continue; // a token has no card-list entry
        };
        compared += 1;
        let cell = site.as_deref().map(str::trim).filter(|w| !w.is_empty());
        let Some(cell) = cell else {
            if !def.form.as_trait().is_empty() {
                wrong.push(format!(
                    "{} ({}): the official face prints NO form, the card file says {:?}",
                    def.number, def.name, def.form
                ));
            }
            continue;
        };
        match typed(cell) {
            Some(want) if def.form.as_trait() != want.as_trait() => wrong.push(format!(
                "{} ({}) form: the card file says {:?}, the official face prints {cell:?}",
                def.number, def.name, def.form
            )),
            Some(_) => {}
            None => wrong.push(format!(
                "{} ({}): the form cell prints {cell:?}, which no `Form` variant types",
                def.number, def.name
            )),
        }
        for word in def.form.as_trait() {
            if !crate::test_base_traits(def).any(|t| t == *word) {
                wrong.push(format!(
                    "{} ({}): the form word {word:?} is not reachable as a trait",
                    def.number, def.name
                ));
            }
        }
    }
    assert!(
        compared > 3000,
        "only {compared} cards were compared against the dump — the join broke and this gate is \
         passing vacuously"
    );
    wrong.sort();
    assert!(
        wrong.is_empty(),
        "{} card file(s) cannot answer a trait read for their own printed form (§2-3-2):\n{}",
        wrong.len(),
        wrong.join("\n")
    );
}

/// A card's own `level`, `dp` and `play_cost` match the official untagged face.
///
/// The colours gate below has covered one neutral column; these three had none, and
/// a one-off sweep is not a gate — it only knows about the day it ran. What it missed on the day
/// after: `BT13-007` King Drasil_7D6 carried `level: Some(2)` while its printed name row reads
/// **`Lv. -`**, a dash where every other card prints a number. Nothing noticed, because a card's
/// own level is the kind of fact every other test takes as given.
///
/// Like the colours gate, this carries NO exception list and must not grow one. A disagreement is
/// a defect on one side or the other, and if it is the site's, the resolution is a print override
/// (`crates/card-sync/data/print_overrides.json`), which corrects the dump this gate reads.
#[test]
fn a_cards_own_level_dp_and_play_cost_match_the_official_untagged_face() {
    #[derive(serde::Deserialize)]
    struct StatCard {
        card_number: String,
        level: Option<u8>,
        dp: Option<i32>,
        play_cost: Option<i32>,
    }
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../storage/cards.jsonl")
        .canonicalize()
        .expect("storage/cards.jsonl must exist — this gate's oracle");
    let jsonl = printed_corpus_at(&path);
    let mut by_number: HashMap<String, StatCard> = HashMap::new();
    for line in jsonl.lines().filter(|l| !l.trim().is_empty()) {
        let Ok(card) = serde_json::from_str::<StatCard>(line) else {
            continue;
        };
        by_number.insert(card.card_number.clone(), card);
    }

    let mut wrong = Vec::new();
    let mut compared = 0usize;
    for def in crate::cards::all_cards() {
        // A token has no card-list entry at all, so there is nothing to compare it against.
        let Some(official) = by_number.get(def.number) else {
            continue;
        };
        compared += 1;
        if !official
            .level
            .map_or(!def.level.exists(), |value| def.level.equal_to(value))
        {
            wrong.push(format!(
                "{} ({}) level: the card file says {:?}, the official untagged face says {:?}",
                def.number, def.name, def.level, official.level
            ));
        }
        if !official
            .dp
            .map_or(!def.dp.exists(), |value| def.dp.equal_to(value))
        {
            wrong.push(format!(
                "{} ({}) dp: the card file says {:?}, the official untagged face says {:?}",
                def.number, def.name, def.dp, official.dp
            ));
        }
        if !official.play_cost.map_or(!def.play_cost.exists(), |value| {
            def.play_cost.equal_to(value)
        }) {
            wrong.push(format!(
                "{} ({}) play_cost: the card file says {:?}, the official untagged face says {:?}",
                def.number, def.name, def.play_cost, official.play_cost
            ));
        }
    }

    // Anti-vacuity: the join is by card number against a dump that also holds unimplemented sets,
    // so a renamed field or a broken join would leave this loop comparing nothing at all.
    assert!(
        compared > 3000,
        "only {compared} cards were compared against the dump — the join broke and this gate is \
         passing vacuously"
    );
    wrong.sort();
    assert!(
        wrong.is_empty(),
        "{} card file(s) disagree with the official untagged face about the card's OWN level / DP \
         / play cost:\n{}",
        wrong.len(),
        wrong.join("\n")
    );
}

/// A card's own colours are not its digivolve requirement's colours.
///
/// Six card files had folded the requirement's colour list into `colors` — `BT3-027` Paildramon
/// carried Blue+Green because it digivolves from a blue OR a green Lv.4, while the printed card is
/// mono-blue with a solid blue name band. A two-colour card splits that band down the middle, so
/// the two are never hard to tell apart on the card; they are impossible to tell apart in a
/// `CardDef` once merged, because the requirement lines sit right underneath and read the same.
///
/// The cost of the merge is not cosmetic. `colors` answers "is this one of your GREEN Digimon",
/// deck-colour legality, and every colour-matching effect in the pool, so a card with one colour
/// too many says yes to reads it should refuse. Nothing caught it: 15703 tests passed with all six
/// wrong, because a card's own colour is the kind of fact every test takes as given.
///
/// This gate carries NO exception list and must not grow one. The official site's untagged face and
/// the engine agree on this column for every implemented card, so a disagreement is a defect on one
/// side or the other — and if it is the site's, the resolution is a print override
/// (`crates/card-sync/data/print_overrides.json`), which corrects the dump this gate reads.
#[test]
fn a_cards_own_colours_match_the_official_untagged_face() {
    #[derive(serde::Deserialize)]
    struct ColorCard {
        card_number: String,
        #[serde(default)]
        colors: Vec<String>,
    }
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../storage/cards.jsonl")
        .canonicalize()
        .expect("storage/cards.jsonl must exist — this gate's oracle");
    let jsonl = printed_corpus_at(&path);
    let mut by_number: HashMap<String, Vec<crate::Color>> = HashMap::new();
    for line in jsonl.lines().filter(|l| !l.trim().is_empty()) {
        let Ok(card) = serde_json::from_str::<ColorCard>(line) else {
            continue;
        };
        let Some(colors) = card
            .colors
            .iter()
            .map(|c| dump_color_to_engine(c))
            .collect::<Option<Vec<_>>>()
        else {
            continue; // a colour name this engine does not know is the other gates' business
        };
        by_number.insert(card.card_number, colors);
    }

    let mut wrong = Vec::new();
    let mut compared = 0usize;
    for def in crate::cards::all_cards() {
        let Some(official) = by_number.get(def.number) else {
            continue;
        };
        compared += 1;
        if def.colors != official.as_slice() {
            wrong.push(format!(
                "{} ({}): the card file says {:?}, the official untagged face says {:?}",
                def.number, def.name, def.colors, official
            ));
        }
    }

    // Anti-vacuity: the join is by card number against a dump that also holds unimplemented sets,
    // so a renamed field or a broken join would leave this loop comparing nothing at all.
    assert!(
        compared > 3000,
        "only {compared} cards were compared against the dump — the join broke and this gate is \
         passing vacuously"
    );
    wrong.sort();
    assert!(
        wrong.is_empty(),
        "{} card file(s) disagree with the official untagged face about the card's OWN colours. \
         The usual cause is folding the digivolve requirement's colour list into `colors` — that \
         list is a CHOICE of source colour, not part of this card's identity:\n{}",
        wrong.len(),
        wrong.join("\n")
    );
}

/// The thirteen digivolve lines confirmation crawl caught, checked against the
/// PRINTED CIRCLE rather than against the dump.
///
/// The dump is the transcription under suspicion, so it cannot be this test's oracle: every value
/// below was read off the card's own image at
/// `https://world.digimoncard.com/images/cardlist/card/<NUMBER>.png`, where the Digivolve Cost
/// circle carries all three facts at once — its FILL is the required source colour, `Lv.N` is the
/// required level and the numeral is the cost.
///
/// Three shapes were wrong, and each had been invisible for a different reason:
/// * ten cards (`BT1-064` … `ST3-07`) held `colors: &[]`, which is "from ANY colour" — the engine
///   let a blue Lv.2 digivolve into a red `ST1-02` Biyomon for 0. Their own file headers said
///   "(any color)" / "no color requirement", so the header agreed with the bug;
/// * `BT1-036` Garurumon had NO digivolve line at all, so nothing could ever digivolve into it;
/// * `BT13-033` (cost 1, printed 5) and `BT13-040` (from Lv.4, printed Lv.3) held a wrong number
///   while their OWN headers already quoted the right one — the header was right and unread.
#[test]
fn the_thirteen_corrected_digivolve_lines_still_match_their_printed_circles() {
    use crate::Color::*;
    // (card number, source colour, source level, cost) — read off the printed Digivolve Cost circle.
    const PRINTED: &[(&str, crate::Color, u8, i32)] = &[
        ("BT1-036", Blue, 3, 2),
        ("BT1-064", Green, 2, 0),
        ("BT1-072", Green, 3, 2),
        ("BT3-059", Black, 2, 0),
        ("BT3-076", Purple, 2, 0),
        ("BT13-033", Blue, 6, 5),
        ("BT13-040", Yellow, 3, 4),
        ("ST1-02", Red, 2, 0),
        ("ST1-06", Red, 3, 2),
        ("ST2-02", Blue, 2, 0),
        ("ST2-07", Blue, 3, 2),
        ("ST3-02", Yellow, 2, 0),
        ("ST3-07", Yellow, 3, 2),
    ];
    let by_number: HashMap<&str, &crate::CardDef> = crate::cards::all_cards()
        .into_iter()
        .map(|d| (d.number, d))
        .collect();
    let mut wrong = Vec::new();
    for (number, colour, level, cost) in PRINTED {
        let Some(def) = by_number.get(number) else {
            wrong.push(format!("{number}: no card file"));
            continue;
        };
        // The ORDINARY printed line: no trait / name / stack / ＜Save＞ rider, which is what a
        // `[Special Digivolution Condition]` line carries (BT13-040 also prints one of those).
        let ordinary: Vec<_> = def
            .digivolve
            .iter()
            .filter(|r| {
                r.traits.is_empty()
                    && r.name.is_none()
                    && r.name_exact.is_none()
                    && r.in_text.is_none()
                    && r.under_name.is_none()
                    && !r.prints_save
            })
            .collect();
        let matches = ordinary
            .iter()
            .any(|r| r.colors == [*colour] && r.level == Some(*level) && r.cost == *cost);
        if !matches {
            wrong.push(format!(
                "{number} ({}): the printed circle reads {colour:?} Lv.{level} cost {cost}; the \
                 card file's unconditional line(s) read {:?}",
                def.name,
                ordinary
                    .iter()
                    .map(|r| (r.colors, r.level, r.cost))
                    .collect::<Vec<_>>()
            ));
        }
    }
    assert!(
        wrong.is_empty(),
        "{} of the thirteen corrected digivolve lines no longer match the printed card:\n{}",
        wrong.len(),
        wrong.join("\n")
    );
}
