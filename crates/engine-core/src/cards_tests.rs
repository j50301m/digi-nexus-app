//! The real-card registry (auto-discovered from `src/cards/` by build.rs) plays
//! through the public [`Engine`] — end-to-end proof of the "one file = one card,
//! stats inline + effects, zero central edits" pipeline with real card data.

use crate::*;

fn suspended(iid: Iid, number: &str) -> Instance {
    Instance::new(iid, vec![number.to_string()]).with_suspended(true)
}

/// A box worded "when one of your Digimon would digivolve" is a pool-2 bystander and carries no
/// identity gate — safe only while its card can never BE an `into` target. Every such box today is
/// printed on a Tamer, and a Tamer is into-eligible exactly when it prints its own digivolve lines
/// (N6/). NO Tamer in the pool does — the subject count below measures zero, and that is
/// a FACT about the printed cards, not a card file waiting to be built. This doc used to name
/// `BT20-088` and `BT21-081` as two that did; both are plain cost-3 Tamers whose card faces carry
/// no Digivolve line at all, and the `digivolve` arrays that claim rested on were crawler
/// fabrication that / deleted. The two sets not overlapping is what makes the
/// ungated boxes correct — an invariant nothing enforces, so enforce it here.
///
/// Re-keyed pool-3 to `ActiveAt::Hand`, so the collision this was written against is now
/// structurally impossible: an ungated `Top` box cannot reach pool-3 at all. Kept as the statement
/// of intent for the `Top` side — the mirror claim, that a `Hand`-keyed box really is an "into THIS
/// card" one, is `cards::guard::an_into_this_card_reducer_is_keyed_to_the_hand`. A legitimate
/// `Top`-keyed bystander printed on an into-eligible Tamer would now trip this wrongly; that is the
/// moment to retire it, not to gate the box.
#[test]
fn no_into_eligible_tamer_carries_an_ungated_would_digivolve_box() {
    // Anti-vacuity: these three registry guards read `all_cards` and report
    // "no offenders" over an EMPTY registry just as happily as over a healthy one — a build.rs
    // that stops discovering cards would take all three green with it. Floors, not tokens: the
    // pool and the subject count are both measured. Sibling shape: `digivolve_audit_tests.rs`.
    let all = cards::all_cards();
    assert!(
        all.len() > 3000,
        "only {} cards in the registry — build.rs has stopped discovering the pool, and this \
         guard is passing over nothing",
        all.len()
    );
    // MEASURED, and the measurement is the point: ZERO Tamers in the pool print their own
    // digivolve lines today, so this guard's subject set is empty and it can only ever pass.
    // That is not a bug to paper over with a floor — it is what the doc above already says
    // (made the collision structurally impossible; this is kept as the statement of
    // intent for the `Top` side). Recorded here so the next reader knows the guard is currently
    // vacuous BY MEASUREMENT rather than assuming it is watching something. The registry floor
    // above is the anti-vacuity that still means something: it fails if `all_cards()` empties.
    let subjects = all
        .iter()
        .filter(|d| d.card_type == CardType::Tamer && !d.digivolve.is_empty())
        .count();
    assert_eq!(
        subjects, 0,
        "an into-eligible Tamer now exists ({subjects}), so this guard has subjects for the first \
         time — check that a legitimate `Top`-keyed bystander on it is not being flagged wrongly \
         (the doc above calls that the moment to retire this test), then update this count"
    );
    let offenders: Vec<&str> = all
        .into_iter()
        .filter(|d| d.card_type == CardType::Tamer && !d.digivolve.is_empty())
        .filter(|d| {
            d.effects
                .iter()
                .any(|e| e.when == When::WouldDigivolve && e.active_at == ActiveAt::Top)
        })
        .map(|d| d.number)
        .collect();
    assert!(
        offenders.is_empty(),
        "{offenders:?} can be digivolved INTO, so pool-3 collects their When::WouldDigivolve box \
         off-field as well as pool-2 on-field. Gate the handler on which pool it came from \
         (Ctx::digivolving_into_this_card for \"into THIS card\", ctx.self_iid.clone() == Some(iid) for \
         \"this Digimon\") and then add it here, or the effect fires twice for one digivolution."
    );
}

/// `Op::GrantEffect` refuses an off-field-scoped box because every `Instance::installed` scan
/// fires it by membership without re-checking `active_at` ([`ActiveAt::live_in_battle_area`]).
/// `CardDef::granted_board_effects` reaches those same scans by a different road — the two
/// board-grant sweeps in `sim/triggers.rs` check the GRANT's own `active_at` and the granted
/// effect's `when`, but never the granted EFFECT's `active_at` — and being static card data it has
/// no runtime write site to refuse at. So refuse it here, against the one predicate, rather than
/// teaching each sweep the rule.
#[test]
fn no_board_grant_points_at_an_off_field_box() {
    let mut offenders: Vec<String> = Vec::new();
    let all = cards::all_cards();
    assert!(
        all.len() > 3000,
        "only {} cards in the registry — this guard is passing over nothing",
        all.len()
    );
    let mut grants = 0usize;
    for d in &all {
        for g in d.granted_board_effects {
            grants += 1;
            match d.effects.get(g.grant_effect_idx) {
                // A dangling index makes the whole grant a silent no-op: both sweeps `continue`.
                None => offenders.push(format!(
                    "{} -> effect[{}] missing",
                    d.number, g.grant_effect_idx
                )),
                Some(e) if !e.active_at.live_in_battle_area() => offenders.push(format!(
                    "{} -> effect[{}] is {:?}",
                    d.number, g.grant_effect_idx, e.active_at
                )),
                Some(_) => {}
            }
        }
    }
    // The inner loop is the whole gate: no board grants anywhere means nothing was checked. Pinned
    // BY NAME rather than by a floor (r5 P2-5) — the pool holds exactly three board
    // grants, so `grants >= 3` had ZERO headroom: one legal rewrite of any of these three cards
    // and the floor fails for a reason that has nothing to do with what it guards, and the next
    // author lowers the number instead of asking which card left. A named pin asks that question
    // for them.
    for must in ["BT5-091", "BT8-031", "BT10-056"] {
        let carries = all
            .iter()
            .any(|d| d.number == must && !d.granted_board_effects.is_empty());
        assert!(
            carries,
            "`{must}` no longer carries a board grant — this guard reads \
             `granted_board_effects`, and if the last of them leaves the pool it examines \
             nothing while staying green. Re-point this pin at whatever carries one now"
        );
    }
    assert!(
        grants >= 3,
        "only {grants} board grant(s) examined — the three pinned cards above should each have \
         contributed at least one"
    );
    assert!(
        offenders.is_empty(),
        "{offenders:?}: a board grant hands its effect to a recipient IN THE BATTLE AREA, so the \
         granted box must be one that is live there. An off-field scope would let a hand-only \
         window be answered from the field — the leak ActiveAt::live_in_battle_area exists to stop."
    );
}

/// [X Antibody] is a keyword TRAIT (§16), canonically spelled with a HYPHEN — every
/// `base_traits()` consumer across the pool (223 files at last count) compares against the
/// literal `"X-Antibody"`. A card whose `traits` (or `rule_traits` — the A7 "(Rule) Trait" grant,
/// the OTHER field [`base_traits`] folds in, e.g. BT20-028's `["水棲型"]`) instead declares
/// the SPACE spelling `"X Antibody"` is invisible to every one of those reads: a silent no-op, not
/// a compile error, and not caught by any test elsewhere (target 2 — 14 such cards
/// existed before this test; the existing PER-CARD `x_antibody_trait_is_hyphenated` tests, e.g.
/// on BT15-005/BT24-075, obviously missed all 14 since each only checks its own card).
///
/// Bypass scenarios considered and excluded from this guard:
/// - `also_named` / `also_having` / `revealed_also_named`: these CAN legitimately hold the
///   literal string "X Antibody" with a space — that is a §2-3-1-4 NAME, not the trait. Either
///   the card's own printed name is literally "X Antibody" (BT9-109 Option; every
///   `name_is(d, "X抗体")` call across the pool reads this), or it is a
///   `(Rule) Name: Also treated as [X Antibody]` alias (EX5-070/EX11-053/BT20-083 — the three cards
///   that actually print that line; Q3679/Q5907) — again a name, spelled with a space on the card
///   face. A printed "(X Antibody)" NAME SUFFIX is not such an alias. Flagging those fields
///   would be a false positive against real, correctly-authored cards, so this guard is scoped
///   to the two fields `base_traits()` actually reads (`traits`, `rule_traits`) and nothing
///   else.
#[test]
fn no_card_declares_the_space_spelled_x_antibody_trait() {
    let all = cards::all_cards();
    assert!(
        all.len() > 3000,
        "only {} cards in the registry — this guard is passing over nothing",
        all.len()
    );
    // The hyphen spelling is what the pool actually uses; if it vanishes, the two fields this
    // guard reads have stopped carrying traits at all and the scan below cannot fire.
    let hyphenated = all
        .iter()
        .filter(|d| {
            d.traits
                .iter()
                .copied()
                .map(crate::TypeTrait::as_str)
                .collect::<Vec<_>>()
                .contains(&"X抗体")
                || d.rule_traits.contains(&"X抗体")
        })
        .count();
    // 221 cards declare the canonical spelling today.
    assert!(
        hyphenated >= 150,
        "only {hyphenated} card(s) declare the canonical [X-Antibody] trait — `traits` / \
         `rule_traits` are no longer being read, so the space-spelled scan proves nothing"
    );
    let offenders: Vec<String> = all
        .into_iter()
        .filter(|d| {
            ["X-Antibody", "X Antibody"].iter().any(|en| {
                d.traits
                    .iter()
                    .copied()
                    .map(crate::TypeTrait::as_str)
                    .collect::<Vec<_>>()
                    .contains(en)
                    || d.rule_traits.contains(en)
            })
        })
        .map(|d| format!("{} {}", d.number, d.name))
        .collect();
    assert!(
        offenders.is_empty(),
        "{offenders:?} declare the [X Antibody] trait as \"X Antibody\" (space) instead of the \
         canonical \"X-Antibody\" (hyphen) in traits/rule_traits — every base_traits() \
         reader in the pool compares against the hyphen, so these cards are invisible to their \
         own [X Antibody] triggers/persistents/filters. Fix the traits/rule_traits literal, not \
         the reader."
    );
}

#[test]
fn registry_discovers_real_cards() {
    let reg = card_registry();
    assert_eq!(reg.get("BT11-049").map(|c| c.name), Some("ベジーモン"));
    assert_eq!(reg.get("BT1-036").map(|c| c.name), Some("ガルルモン"));
    // the generated lookup + list agree.
    assert_eq!(
        cards::card("BT1-036").map(|c| c.dp),
        Some(crate::CardNumber::new(5000))
    );
    assert!(cards::all_cards().len() >= 2);
}

#[test]
fn play_real_garurumon_unsuspends_your_digimon() {
    // BT1-036 Garurumon: [On Play] Unsuspend 1 of your Digimon. Play it with a
    // suspended Vegiemon on the field → choose to unsuspend the Vegiemon.
    let reg = card_registry();
    let mut g = Game::new();
    g.players[0].battle.push(suspended(10, "BT11-049")); // suspended Vegiemon
    g.players[0].hand = vec!["BT1-036".into()];
    let mut e = Engine::new(g, &reg);
    assert_eq!(
        e.act(Action::PlayFromHand { player: 0, idx: 0 }),
        StepResult::AwaitDecision // choose which of your Digimon to unsuspend
    );
    // Garurumon entered play (iid 1); options are it + the Vegiemon (iid 10).
    match e.decision().unwrap().kind.selection_kind() {
        DecisionKind::ChooseDigimon { options, .. } => {
            assert!(options.contains(&10) && options.contains(&1));
        }
        other => panic!("expected ChooseDigimon, got {other:?}"),
    }
    assert_eq!(e.answer_choice(Answer::Iids(vec![10])), StepResult::Idle);
    let vegiemon = e.committed().players[0]
        .battle
        .iter()
        .find(|i| i.iid == 10)
        .unwrap();
    assert!(!vegiemon.suspended); // [On Play] unsuspended it
}

/// The cards that PRINT an explicit `(Rule) Name: Also treated as [X]` line (JA 〈ルール〉名称:
/// 「X」としても扱う / the pre-4.1 「このカード/デジモンの名称は「X」としても扱う」), with the EXACT
/// aliases that line grants them. That printed line is the ONLY thing besides an `ACE` suffix
/// (§2-3-1-4) that legitimately puts a name in `also_named`. Verified card by card against
/// `storage/cards.jsonl` (/394); the two entries whose face does NOT print it carry an
/// official Q&A saying the (Rule) was added by errata, quoted on the row.
///
/// Alias LISTS, not card numbers: an exemption keyed to the card would wave through everything else
/// in that card's `also_named`, which is a hole, not an allowlist.
///
/// A card whose printed rule SCOPES the alias ("… for DigiXros" / "When you would DigiXros, …")
/// does not belong here at all: those live in [`CardDef::xros_also_named`], guarded by the
/// symmetric [`XROS_NAME_ALIAS_PRINTERS`] below.
const RULE_NAME_ALIAS_PRINTERS: &[(&str, &[&str])] = &[
    ("EX13-029", &["ウィザーモン"]),
    ("AD1-020", &["氷見友樹", "神原拓也", "織本泉"]),
    ("AD1-021", &["大門大"]),
    ("AD1-023", &["柴山純平", "源輝二", "木村輝一"]),
    ("BT10-061", &["スカルナイトモン", "デッドリーアックスモン"]),
    ("BT10-111", &["シャウトモン"]),
    ("BT11-009", &["シャウトモン", "スターモンズ"]),
    ("BT11-018", &["オメガシャウトモン", "ジークグレイモン"]),
    ("BT11-030", &["メタルグレイモン", "サイバードラモン"]),
    ("BT11-063", &["ヌメモン"]),
    ("BT11-071", &["ダークナイトモン", "ツワーモン"]),
    ("BT14-060", &["コマンドラモン"]),
    ("BT15-012", &["シャウトモン", "バリスタモン"]),
    ("BT15-035", &["ヌメモン"]),
    ("BT16-086", &["レオン アレクサンダー"]),
    ("BT17-091", &["永住瑛士"]),
    ("BT18-088", &["神原拓也", "源輝二"]),
    ("BT20-083", &["X抗体"]),
    ("BT20-087", &["堂本コータ", "武者ユージ"]),
    ("BT20-089", &["永住瑛士", "レオン アレクサンダー"]),
    ("BT21-016", &["シャウトモン"]),
    ("BT21-079", &["カオスデュークモン"]),
    ("BT23-077", &["シスタモン シエル"]),
    ("BT24-080", &["カオスデュークモン"]),
    ("BT24-086", &["徐月鈴"]),
    // ERRATA, not the printed face: the card ships without a (Rule) box, and Q1470 (Aug. 1 2024)
    // states it — "This is a special rule for this card that always treats it as if it also has the
    // name [Sistermon Noir] and the [Virus] trait" — while noting the wording was changed to the
    // 4.1 `(Rule)` form. Its earlier printing ST12-13 does print the line, and its later one
    // BT23-077 prints the 4.1 form, so all three of this card's faces agree.
    ("BT6-084", &["シスタモン シエル"]),
    // ERRATA, same shape: Q1650 (Aug. 1 2024) for the Awakened form.
    ("BT7-083", &["シスタモン シエル（覚醒）"]),
    ("BT8-061", &["マメモン"]),
    ("BT8-062", &["スカルナイトモン", "デッドリーアックスモン"]),
    ("EX10-064", &["天野ユウ", "天野ネネ"]),
    ("EX10-068", &["一乗寺賢"]),
    ("EX11-053", &["X抗体"]),
    ("EX11-066", &["ゼニス"]),
    ("EX2-012", &["カオスデュークモン"]),
    ("EX3-064", &["カオスデュークモン"]),
    ("EX13-066", &["シスタモン シエル（覚醒）"]), // Printed Rule name.
    ("EX4-026", &["キュウビモン"]),
    ("EX4-028", &["タオモン"]),
    ("EX4-033", &["テリアモン"]),
    ("EX4-062", &["蒼沼キリハ", "天野ネネ"]),
    ("EX5-070", &["X抗体"]),
    ("LM-026", &["カオスデュークモン"]),
    ("P-072", &["メタルグレイモン"]), // Q4173: printed Rule name.
    ("P-073", &["ワーガルルモン"]),   // Q4175: printed Rule name.
    ("P-147", &["パルスモン"]),
    ("P-152", &["シャウトモン", "ドルルモン"]),
    ("P-223", &["サクヤモン"]), // Printed Rule name: also treated as Sakuyamon.
    ("ST12-13", &["シスタモン シエル"]),
    ("ST24-13", &["大門大", "トーマ・H・ノルシュタイン"]),
    ("ST24-14", &["藤枝淑乃", "イクト"]),
];

/// The aliases `d` is allowed to declare: the `ACE`-stripped base (§2-3-1-4) and/or whatever its
/// printed `(Rule) Name` line grants. Empty for every other card.
fn allowed_aliases(d: &CardDef) -> Vec<&'static str> {
    // §2-3-1-4: the printed Japanese name writes the suffix flush (「ワーガルルモンACE」); the
    // English print spaces it.
    let base = crate::base_name(d.name);
    let mut allowed: Vec<&'static str> = (base != d.name).then_some(base).into_iter().collect();
    if let Some((_, aliases)) = RULE_NAME_ALIAS_PRINTERS
        .iter()
        .find(|(n, _)| *n == d.number)
    {
        allowed.extend_from_slice(aliases);
    }
    allowed
}

/// Every `also_named` entry must trace to something PRINTED. Two sources, and no third:
///
/// - the printed name ends in `ACE` (§2-3-1-4: `ACE` is not part of the card name — the
///   Japanese face prints it flush, 「ワーガルルモンACE」), or
/// - the card prints a `(Rule) Name: Also treated as [X]` line ([`RULE_NAME_ALIAS_PRINTERS`]).
///
/// Everything else is fabricated. Two bug classes have already grown here:
///
/// - SELF-SHORTENING (/393): 12 `X (X Antibody)` cards were given `also_named: ["X"]` on the
///   theory that "(X Antibody)" is an ACE-like suffix. It is not — §2-3-1-4 names `ACE` and nothing
///   else, and the JA face prints one unbracketed name (「シャコモンX抗体」), so there is no
///   bracketed suffix to strip. A fabricated alias silently COLLAPSES two reads the printed cards
///   keep apart: §2-3-1-2 `name_is` (exact) and §2-3-1-3 `name_contains` ("with [X] in its name").
///   BT15-057/BT23-070 are the proof they must stay apart — their name-CONTAINS digivolution lines
///   carry an explicit "w/o the [X Antibody] trait" exclusion, pointless if the X form were not
///   caught by the contains read.
/// - ANOTHER CARD'S NAME: the self-shortening guard could not see `BT6-084`'s alias at all — the
///   card is 「シスタモン ノワール」 and its (Rule) alias is 「シスタモン シエル」, neither a
///   substring of the other. Those had to be adjudicated by hand. Now they cannot accumulate: the
///   check covers EVERY alias, so a new one is a deliberate table entry with the printed line as
///   evidence.
///
/// Fail-closed on purpose, and per ALIAS rather than per card: an exemption granted to the card
/// would let a fabricated alias ride along beside a legitimate one (`BT19-038` could gain "Jaeger"
/// next to its real "Dorulumon"; any ACE card could gain anything).
///
/// NOT in scope, deliberately: [`CardDef::xros_also_named`] (the DigiXros-scoped alias) and
/// [`CardDef::revealed_also_named`] (the reveal-scoped one). They are different fields precisely
/// because their printed clauses are scoped, and each is read by exactly one site.
#[test]
fn every_name_alias_has_a_printed_source() {
    let offenders: Vec<String> = cards::all_cards()
        .into_iter()
        .flat_map(|d| {
            let allowed = allowed_aliases(d);
            d.also_named
                .iter()
                .filter(move |a| !allowed.contains(a))
                .map(move |a| format!("{} {:?} also_named {a:?}", d.number, d.name))
        })
        .collect();
    assert!(
        offenders.is_empty(),
        "{offenders:?}: an `also_named` entry with no printed source. §2-3-4-3 is granted by a \
         printed `(Rule) Name` line and §2-3-1-4 by an `ACE` suffix; nothing else makes a card \
         answer to another name. Add the card to RULE_NAME_ALIAS_PRINTERS with the printed line as \
         evidence, or drop the alias."
    );
}

/// The allowlist rots the moment a card it names changes: a stale entry silently keeps granting an
/// exemption nothing uses. Every listed alias must still be declared by the card it is listed for.
#[test]
fn rule_name_alias_allowlist_has_no_stale_entries() {
    let stale: Vec<String> = RULE_NAME_ALIAS_PRINTERS
        .iter()
        .flat_map(|(number, aliases)| {
            let def = cards::card(number);
            aliases.iter().filter_map(move |a| match def {
                None => Some(format!("{number}: no such card")),
                Some(d) if !d.also_named.contains(a) => {
                    Some(format!("{number}: no longer declares also_named {a:?}"))
                }
                Some(_) => None,
            })
        })
        .collect();
    assert!(
        stale.is_empty(),
        "{stale:?}: RULE_NAME_ALIAS_PRINTERS entries that grant an exemption nothing uses. Drop \
         them — a stale allowlist row is a hole waiting for the next card to fall into."
    );
}

/// The DigiXros-scoped mirror of [`RULE_NAME_ALIAS_PRINTERS`]: the cards that print "This card is
/// also treated as [X] **for DigiXros**" / "**When you would DigiXros**, the name of this
/// card/Digimon is also treated as [X]" (JA 「(自分が)**デジクロス(するとき/で)**…「X」としても扱う」), with the
/// exact aliases that line grants. Established by a JA ∪ EN sweep of `storage/cards.jsonl`
/// eight printings carry a DigiXros-scoped name alias and no others. The five
/// same-shaped Q&A — Q3068 (BT19-012), Q3089 (BT19-035), Q3094 (BT19-038), Q3105 (BT19-051),
/// Q3119 (BT19-061) — all answer the same way: "This card is only treated as [X] for a DigiXros."
///
/// Deliberately NOT merged with [`RULE_NAME_ALIAS_PRINTERS`]: the two tables authorise different
/// fields, and a shared table would let a scoped printing authorise an UNSCOPED alias (exactly the
/// bug fixed on these five cards).
const XROS_NAME_ALIAS_PRINTERS: &[(&str, &[&str])] = &[
    ("BT11-015", &["シャウトモン"]),
    ("BT19-012", &["シャウトモン"]),
    ("BT19-035", &["スターモンズ"]),
    ("BT19-038", &["ドルルモン"]),
    ("BT19-051", &["バリスタモン"]),
    ("BT19-061", &["スパロウモン"]),
    ("BT21-021", &["シャウトモン"]),
    ("BT21-027", &["オメガシャウトモン", "ジークグレイモン"]),
];

/// [`every_name_alias_has_a_printed_source`] for the scoped field. Without it `xros_also_named` was
/// wide open: review put `xros_also_named: &["スカモン"]` on an unrelated card and the
/// whole suite stayed green, because the field's only reader is a §7-2 material slot that no card
/// test happens to exercise. A fabricated scoped alias is quieter than a fabricated unscoped one,
/// not louder — it only misfires inside DigiXros, where nothing else would notice.
///
/// Per ALIAS, not per card, for the same reason as the unscoped guard: a card-keyed exemption would
/// wave through a second, invented alias sitting beside the legitimate one.
///
/// No `ACE` escape hatch here: §2-3-1-4 strips `ACE` from the card's NAME everywhere, which is the
/// unscoped [`CardDef::also_named`] read — it never justifies a DigiXros-only alias.
#[test]
fn every_xros_alias_has_a_printed_source() {
    let offenders: Vec<String> = cards::all_cards()
        .into_iter()
        .flat_map(|d| {
            let allowed: &[&str] = XROS_NAME_ALIAS_PRINTERS
                .iter()
                .find(|(n, _)| *n == d.number)
                .map_or(&[], |(_, aliases)| *aliases);
            d.xros_also_named
                .iter()
                .filter(move |a| !allowed.contains(a))
                .map(move |a| format!("{} {:?} xros_also_named {a:?}", d.number, d.name))
        })
        .collect();
    assert!(
        offenders.is_empty(),
        "{offenders:?}: an `xros_also_named` entry with no printed source. Only a printed \
         DigiXros-scoped treat-as line grants one. Add the card to XROS_NAME_ALIAS_PRINTERS with \
         the printed line as evidence, or drop the alias."
    );
}

/// The staleness mirror: every listed scoped alias must still be declared by the card it is listed
/// for — and must NOT have drifted back into the unscoped [`CardDef::also_named`], which is the
/// direction this whole family regressed in (five cards shipped scoped printings as unscoped
/// aliases until review).
#[test]
fn xros_name_alias_allowlist_has_no_stale_entries() {
    let stale: Vec<String> = XROS_NAME_ALIAS_PRINTERS
        .iter()
        .flat_map(|(number, aliases)| {
            let def = cards::card(number);
            aliases.iter().filter_map(move |a| match def {
                None => Some(format!("{number}: no such card")),
                Some(d) if d.also_named.contains(a) => Some(format!(
                    "{number}: declares {a:?} as an UNSCOPED also_named — its printed line scopes \
                     the alias to DigiXros"
                )),
                Some(d) if !d.xros_also_named.contains(a) => Some(format!(
                    "{number}: no longer declares xros_also_named {a:?}"
                )),
                Some(_) => None,
            })
        })
        .collect();
    assert!(
        stale.is_empty(),
        "{stale:?}: XROS_NAME_ALIAS_PRINTERS entries that no longer match the card they name."
    );
}

// ════════════════ 言語統一ルール — the official 「XXを含む」 table ════════════════

/// The whole 「XXを含む」の参照一覧 of the official 言語統一ルール, transcribed row by row:
/// `(token as the Japanese faces write it, the card's JAPANESE name, whether that language's
/// print is treated as CONTAINING the token, the language the row is about, the 該当例 the page
/// prints beside it)`.
///
/// Source: <https://digimoncard.com/rule/lang-standardization-rules/> (2026/05/29), PDF
/// `lang-standardization-01.pdf`, 13 pages. Evidence grade A — an explicit printed rule:
/// 「『名称に「XX」を含む』や『「XX」を含む』による差異を無くすため、以下のカードには元々の名称に
/// 『「XX」を含む』または『「XX」を含まない』の言語統一ルールが適用されます。」
///
/// Kept WHOLE rather than reduced to the rows that bite, so a future edition of the page is a
/// visible diff instead of a silent one. One transcription note: 「メタルグレイモン+サイバー
/// ランチャー」 (BT11-030) is the printed name — the PDF's text layer renders that `+` as `：`,
/// and this guard's "names a card this pool does not hold" line is what caught it. Almost every row aligns another language with the
/// Japanese substring; the four `"ja"` rows are the ones where the Japanese name itself is
/// overridden, and they are the table in `card_def::OFFICIAL_NOT_NAME_CONTAINING`.
const OFFICIAL_NAME_CONTAINS_TABLE: &[(&str, &str, bool, &str, &str)] = &[
    ("アグモン", "パグモン", false, "en", "BT1-011 アグモン博士"),
    (
        "ティラノモン",
        "マメティラモン",
        false,
        "zh-Hans",
        "BT2-088 タイガ",
    ),
    ("ブイ", "チビモン", false, "en", "BT2-086 四ノ宮リナ"),
    (
        "ブイ",
        "ルミナモン ネネVer.",
        false,
        "zh-Hans",
        "BT2-086 四ノ宮リナ",
    ),
    (
        "ブイ",
        "シャウトモン キングVer.",
        false,
        "zh-Hans",
        "BT2-086 四ノ宮リナ",
    ),
    ("ガルルモン", "ガルムモン", false, "en", "P-007 ガルルモン"),
    (
        "エテモン",
        "キングエテモン",
        true,
        "zh-Hans",
        "BT3-070 エテモン",
    ),
    (
        "ガオ",
        "ガオスモン",
        true,
        "zh-Hans",
        "BT4-093 トーマ・H・ノルシュタイン",
    ),
    (
        "ガオ",
        "マンタレイモン",
        false,
        "ko",
        "BT4-093 トーマ・H・ノルシュタイン",
    ),
    ("グレイモン", "ヴリトラモン", false, "en", "P-009 アグモン"),
    ("グレイモン", "ドルグレモン", false, "en", "P-009 アグモン"),
    (
        "グレイモン",
        "デクスドルグレモン",
        false,
        "en",
        "P-009 アグモン",
    ),
    (
        "グレイモン",
        "ドルグレモン",
        false,
        "zh-Hans",
        "P-009 アグモン",
    ),
    (
        "グレイモン",
        "デクスドルグレモン",
        false,
        "zh-Hans",
        "P-009 アグモン",
    ),
    (
        "デクス",
        "デクスリューション！！",
        true,
        "zh-Hans",
        "BT9-075 デクスドルガモン",
    ),
    (
        "ドラモン",
        "インダラモン",
        false,
        "en",
        "BT4-099 竜の力を継ぐもの",
    ),
    (
        "ドラモン",
        "バードラモン",
        true,
        "zh-Hans",
        "BT4-099 竜の力を継ぐもの",
    ),
    (
        "ドラモン",
        "ヒュドラモン",
        true,
        "zh-Hans",
        "BT4-099 竜の力を継ぐもの",
    ),
    (
        "ドラモン",
        "インペリアルドラモン：ドラゴンモード",
        true,
        "zh-Hans",
        "BT4-099 竜の力を継ぐもの",
    ),
    (
        "ドラモン",
        "インペリアルドラモン：ファイターモード",
        true,
        "zh-Hans",
        "BT4-099 竜の力を継ぐもの",
    ),
    (
        "ドラモン",
        "インペリアルドラモン：パラディンモード",
        true,
        "zh-Hans",
        "BT4-099 竜の力を継ぐもの",
    ),
    (
        "ドラモン",
        "シンドゥーラモン",
        false,
        "ko",
        "BT4-099 竜の力を継ぐもの",
    ),
    (
        "ドラモン",
        "アルティメットブラキモン",
        false,
        "zh-Hans",
        "BT4-099 竜の力を継ぐもの",
    ),
    (
        "ドラモン",
        "アンキロモン",
        false,
        "zh-Hans",
        "BT4-099 竜の力を継ぐもの",
    ),
    (
        "ドラモン",
        "ウォーグレイモン",
        false,
        "zh-Hans",
        "BT4-099 竜の力を継ぐもの",
    ),
    (
        "ドラモン",
        "ウォーグレイモンX抗体",
        false,
        "zh-Hans",
        "BT4-099 竜の力を継ぐもの",
    ),
    (
        "ドラモン",
        "ヴリトラモン",
        false,
        "zh-Hans",
        "BT4-099 竜の力を継ぐもの",
    ),
    (
        "ドラモン",
        "エクスティラノモン",
        false,
        "zh-Hans",
        "BT4-099 竜の力を継ぐもの",
    ),
    (
        "ドラモン",
        "エンシェントグレイモン",
        false,
        "zh-Hans",
        "BT4-099 竜の力を継ぐもの",
    ),
    (
        "ドラモン",
        "オウリュウモン",
        false,
        "zh-Hans",
        "BT4-099 竜の力を継ぐもの",
    ),
    (
        "ドラモン",
        "カイゼルグレイモン",
        false,
        "zh-Hans",
        "BT4-099 竜の力を継ぐもの",
    ),
    (
        "ドラモン",
        "ガオスモン",
        false,
        "zh-Hans",
        "BT4-099 竜の力を継ぐもの",
    ),
    (
        "ドラモン",
        "ギンリュウモン",
        false,
        "zh-Hans",
        "BT4-099 竜の力を継ぐもの",
    ),
    (
        "ドラモン",
        "グレイモン",
        false,
        "zh-Hans",
        "BT4-099 竜の力を継ぐもの",
    ),
    (
        "ドラモン",
        "グレイモンX抗体",
        false,
        "zh-Hans",
        "BT4-099 竜の力を継ぐもの",
    ),
    (
        "ドラモン",
        "サイクロモン",
        false,
        "zh-Hans",
        "BT4-099 竜の力を継ぐもの",
    ),
    (
        "ドラモン",
        "ジークグレイモン",
        false,
        "zh-Hans",
        "BT4-099 竜の力を継ぐもの",
    ),
    (
        "ドラモン",
        "ジオグレイモン",
        false,
        "zh-Hans",
        "BT4-099 竜の力を継ぐもの",
    ),
    (
        "ドラモン",
        "シャイングレイモン",
        false,
        "zh-Hans",
        "BT4-099 竜の力を継ぐもの",
    ),
    (
        "ドラモン",
        "シャイングレイモン：バーストモード",
        false,
        "zh-Hans",
        "BT4-099 竜の力を継ぐもの",
    ),
    (
        "ドラモン",
        "シャイングレイモン：ルインモード",
        false,
        "zh-Hans",
        "BT4-099 竜の力を継ぐもの",
    ),
    (
        "ドラモン",
        "ジャザードモン",
        false,
        "zh-Hans",
        "BT4-099 竜の力を継ぐもの",
    ),
    (
        "ドラモン",
        "ジャザリッヒモン",
        false,
        "zh-Hans",
        "BT4-099 竜の力を継ぐもの",
    ),
    (
        "ドラモン",
        "スカルグレイモン",
        false,
        "zh-Hans",
        "BT4-099 竜の力を継ぐもの",
    ),
    (
        "ドラモン",
        "スピノモン",
        false,
        "zh-Hans",
        "BT4-099 竜の力を継ぐもの",
    ),
    (
        "ドラモン",
        "ダークティラノモン",
        false,
        "zh-Hans",
        "BT4-099 竜の力を継ぐもの",
    ),
    (
        "ドラモン",
        "ダークティラノモンX抗体",
        false,
        "zh-Hans",
        "BT4-099 竜の力を継ぐもの",
    ),
    (
        "ドラモン",
        "チンロンモン",
        false,
        "zh-Hans",
        "BT4-099 竜の力を継ぐもの",
    ),
    (
        "ドラモン",
        "ティラノモン",
        false,
        "zh-Hans",
        "BT4-099 竜の力を継ぐもの",
    ),
    (
        "ドラモン",
        "ティラノモンX抗体",
        false,
        "zh-Hans",
        "BT4-099 竜の力を継ぐもの",
    ),
    (
        "ドラモン",
        "デクスドルグレモン",
        false,
        "zh-Hans",
        "BT4-099 竜の力を継ぐもの",
    ),
    (
        "ドラモン",
        "デクスドルゴラモン",
        false,
        "zh-Hans",
        "BT4-099 竜の力を継ぐもの",
    ),
    (
        "ドラモン",
        "デッカーグレイモン",
        false,
        "zh-Hans",
        "BT4-099 竜の力を継ぐもの",
    ),
    (
        "ドラモン",
        "トリケラモン",
        false,
        "zh-Hans",
        "BT4-099 竜の力を継ぐもの",
    ),
    (
        "ドラモン",
        "ドルグレモン",
        false,
        "zh-Hans",
        "BT4-099 竜の力を継ぐもの",
    ),
    (
        "ドラモン",
        "ドルゴラモン",
        false,
        "zh-Hans",
        "BT4-099 竜の力を継ぐもの",
    ),
    (
        "ドラモン",
        "パラサウモン",
        false,
        "zh-Hans",
        "BT4-099 竜の力を継ぐもの",
    ),
    (
        "ドラモン",
        "ビクトリーグレイモン",
        false,
        "zh-Hans",
        "BT4-099 竜の力を継ぐもの",
    ),
    (
        "ドラモン",
        "ヒシャリュウモン",
        false,
        "zh-Hans",
        "BT4-099 竜の力を継ぐもの",
    ),
    (
        "ドラモン",
        "ファンロンモン",
        false,
        "zh-Hans",
        "BT4-099 竜の力を継ぐもの",
    ),
    (
        "ドラモン",
        "ブラキモン",
        false,
        "zh-Hans",
        "BT4-099 竜の力を継ぐもの",
    ),
    (
        "ドラモン",
        "ブラックウォーグレイモン",
        false,
        "zh-Hans",
        "BT4-099 竜の力を継ぐもの",
    ),
    (
        "ドラモン",
        "ブラックウォーグレイモンX抗体",
        false,
        "zh-Hans",
        "BT4-099 竜の力を継ぐもの",
    ),
    (
        "ドラモン",
        "ブリッツグレイモン",
        false,
        "zh-Hans",
        "BT4-099 竜の力を継ぐもの",
    ),
    (
        "ドラモン",
        "ブルコモン",
        false,
        "zh-Hans",
        "BT4-099 竜の力を継ぐもの",
    ),
    (
        "ドラモン",
        "プレシオモン",
        false,
        "zh-Hans",
        "BT4-099 竜の力を継ぐもの",
    ),
    (
        "ドラモン",
        "プレシオモンX抗体",
        false,
        "zh-Hans",
        "BT4-099 竜の力を継ぐもの",
    ),
    (
        "ドラモン",
        "ベビドモン",
        false,
        "zh-Hans",
        "BT4-099 竜の力を継ぐもの",
    ),
    (
        "ドラモン",
        "マグナモン",
        false,
        "zh-Hans",
        "BT4-099 竜の力を継ぐもの",
    ),
    (
        "ドラモン",
        "マグナモンX抗体",
        false,
        "zh-Hans",
        "BT4-099 竜の力を継ぐもの",
    ),
    (
        "ドラモン",
        "マスターティラノモン",
        false,
        "zh-Hans",
        "BT4-099 竜の力を継ぐもの",
    ),
    (
        "ドラモン",
        "マメティラモン",
        false,
        "zh-Hans",
        "BT4-099 竜の力を継ぐもの",
    ),
    (
        "ドラモン",
        "メタルグレイモン",
        false,
        "zh-Hans",
        "BT4-099 竜の力を継ぐもの",
    ),
    (
        "ドラモン",
        "メタルグレイモンX抗体",
        false,
        "zh-Hans",
        "BT4-099 竜の力を継ぐもの",
    ),
    (
        "ドラモン",
        "メタルグレイモン：アルタラウスモード",
        false,
        "zh-Hans",
        "BT4-099 竜の力を継ぐもの",
    ),
    (
        "ドラモン",
        "メタルグレイモン+サイバーランチャー",
        false,
        "zh-Hans",
        "BT4-099 竜の力を継ぐもの",
    ),
    (
        "ドラモン",
        "メタルティラノモン",
        false,
        "zh-Hans",
        "BT4-099 竜の力を継ぐもの",
    ),
    (
        "ドラモン",
        "メタルティラノモンX抗体",
        false,
        "zh-Hans",
        "BT4-099 竜の力を継ぐもの",
    ),
    (
        "ドラモン",
        "モノクロモン",
        false,
        "zh-Hans",
        "BT4-099 竜の力を継ぐもの",
    ),
    (
        "ドラモン",
        "ライズグレイモン",
        false,
        "zh-Hans",
        "BT4-099 竜の力を継ぐもの",
    ),
    (
        "ドラモン",
        "ライズグレイモンX抗体",
        false,
        "zh-Hans",
        "BT4-099 竜の力を継ぐもの",
    ),
    (
        "ドラモン",
        "ラストティラノモン",
        false,
        "zh-Hans",
        "BT4-099 竜の力を継ぐもの",
    ),
    (
        "ナイトモン",
        "グレイナイツモン",
        false,
        "zh-Hans",
        "BT7-057 モニタモン",
    ),
    (
        "マメモン",
        "サンダーボールモン",
        false,
        "ko",
        "BT8-065 キャッチマメモン",
    ),
    (
        "スターモン",
        "ベルスターモン",
        false,
        "ja",
        "BT5-098 メテオスコール",
    ),
    (
        "スターモン",
        "ベルスターモンX抗体",
        false,
        "ja",
        "BT5-098 メテオスコール",
    ),
    (
        "スターモン",
        "ベルスターモン",
        false,
        "en",
        "BT5-098 メテオスコール",
    ),
    (
        "スターモン",
        "ベルスターモンX抗体",
        false,
        "en",
        "BT5-098 メテオスコール",
    ),
    (
        "スターモン",
        "アルクトゥルスモン",
        false,
        "zh-Hans",
        "BT5-098 メテオスコール",
    ),
    (
        "スターモン",
        "イーバモン",
        false,
        "zh-Hans",
        "BT5-098 メテオスコール",
    ),
    (
        "スターモン",
        "グレイスノヴァモン",
        false,
        "zh-Hans",
        "BT5-098 メテオスコール",
    ),
    (
        "スターモン",
        "コメットモン",
        false,
        "zh-Hans",
        "BT5-098 メテオスコール",
    ),
    (
        "スターモン",
        "サテラモン",
        false,
        "zh-Hans",
        "BT5-098 メテオスコール",
    ),
    (
        "スターモン",
        "シリウスモン",
        false,
        "zh-Hans",
        "BT5-098 メテオスコール",
    ),
    (
        "スターモン",
        "プロキシマモン",
        false,
        "zh-Hans",
        "BT5-098 メテオスコール",
    ),
    (
        "スターモン",
        "アスタモン",
        false,
        "ko",
        "BT5-098 メテオスコール",
    ),
    (
        "スターモン",
        "アトラーバリスタモン",
        false,
        "ko",
        "BT5-098 メテオスコール",
    ),
    (
        "スターモン",
        "バリスタモン",
        false,
        "ko",
        "BT5-098 メテオスコール",
    ),
    (
        "スターモン",
        "ベルスターモン",
        false,
        "ko",
        "BT5-098 メテオスコール",
    ),
    (
        "スターモン",
        "ベルスターモンX抗体",
        false,
        "ko",
        "BT5-098 メテオスコール",
    ),
    (
        "デビモン",
        "ディアボロモン",
        false,
        "zh-Hans",
        "P-034 ピコデビモン",
    ),
    (
        "デビモン",
        "ディアボロモンX抗体",
        false,
        "zh-Hans",
        "P-034 ピコデビモン",
    ),
    (
        "レオモン",
        "サーベルレオモン",
        true,
        "zh-Hans",
        "EX2-069 獣王拳",
    ),
    ("レオモン", "パンジャモン", false, "ko", "EX2-069 獣王拳"),
    (
        "レオモン",
        "パンジャモンX抗体",
        false,
        "ko",
        "EX2-069 獣王拳",
    ),
    (
        "チューモン",
        "シーチューモン",
        false,
        "ja",
        "BT11-040 スカモン",
    ),
    (
        "チューモン",
        "チューチューモン",
        true,
        "zh-Hans",
        "BT11-040 スカモン",
    ),
    (
        "ブイモン",
        "エクスブイモン",
        true,
        "zh-Hans",
        "BT11-112 四ノ宮リナ",
    ),
    ("ブイモン", "チビモン", false, "en", "BT11-112 四ノ宮リナ"),
    (
        "インプモン",
        "ブリンプモン",
        false,
        "en",
        "BT12-085 ベルゼブモンX抗体",
    ),
    (
        "インプモン",
        "マスターブリンプモン",
        false,
        "en",
        "BT12-085 ベルゼブモンX抗体",
    ),
    (
        "レアモン",
        "フレアモン",
        false,
        "ja",
        "ST19-10 エクスティラノモン",
    ),
    (
        "レアモン",
        "フレアモン",
        false,
        "ko",
        "ST19-10 エクスティラノモン",
    ),
    ("ヌメモン", "ゲレモン", false, "ko", "BT11-063 ゲレモン"),
    (
        "キメラモン",
        "マリンキメラモン",
        true,
        "en",
        "P-205 狂気の合成魔獣",
    ),
];

/// Every row of the official table, read against the engine — the 完整核對 the four-row exclusion
/// list is derived from. A row is about ONE language's print, and the verdict it states is the
/// answer the Japanese name must give too: that is what the page is for.
///
/// Compared against the PRINTED-name primitive, not the alias-aware read, because the page puts a
/// printed 〈ルール〉 grant ABOVE the table — BT9-051 パンジャモンX抗体 answers to [Leomon] by its
/// own Rule line while the table says its printed name does not hold it.
#[test]
fn the_official_name_contains_table_agrees_with_the_engine() {
    let all = cards::all_cards();
    assert!(
        all.len() > 3000,
        "only {} cards in the registry — this guard would pass over nothing",
        all.len()
    );
    assert!(
        OFFICIAL_NAME_CONTAINS_TABLE.len() > 100,
        "the transcribed table has only {} row(s)",
        OFFICIAL_NAME_CONTAINS_TABLE.len()
    );
    let (mut in_pool, mut offenders) = (0usize, Vec::new());
    let mut absent: Vec<&str> = Vec::new();
    for (token, name, contains, language, example) in OFFICIAL_NAME_CONTAINS_TABLE {
        let Some(def) = all.iter().find(|d| d.name == *name) else {
            if !absent.contains(name) {
                absent.push(name);
            }
            continue;
        };
        in_pool += 1;
        let engine = crate::printed_name_contains(def.name, token);
        if engine != *contains {
            offenders.push(format!(
                "「{token}」/{language} ({example}): the official table treats 「{name}」 as \
                 {}containing it, the engine answers {engine}",
                if *contains { "" } else { "NOT " }
            ));
        }
    }
    assert!(
        offenders.is_empty(),
        "{} row(s) of the official 言語統一ルール table disagree with the engine: {offenders:#?}",
        offenders.len()
    );
    println!(
        "{} official table row(s): {in_pool} name a pool card, {} row(s) name {} card(s) this \
         pool does not hold ({absent:?})",
        OFFICIAL_NAME_CONTAINS_TABLE.len(),
        OFFICIAL_NAME_CONTAINS_TABLE.len() - in_pool,
        absent.len()
    );
}

/// The four Japanese rows, as the engine answers them — and the two halves the page separates:
/// the printed name loses the token, a printed 〈ルール〉 grant still gives it.
#[test]
fn the_official_exclusions_apply_to_the_print_and_not_to_a_rule_grant() {
    assert!(!crate::printed_name_contains(
        "ベルスターモン",
        "スターモン"
    ));
    assert!(!crate::printed_name_contains(
        "ベルスターモンX抗体",
        "スターモン"
    ));
    assert!(!crate::printed_name_contains(
        "シーチューモン",
        "チューモン"
    ));
    assert!(!crate::printed_name_contains("フレアモン", "レアモン"));
    // The names the same tokens still reach.
    assert!(crate::printed_name_contains(
        "チューチューモン",
        "チューモン"
    ));
    assert!(crate::printed_name_contains("スターモン", "スターモン"));
    // §2-3-4-4: the Rule line wins over the table.
    static RULED: CardDef = CardDef {
        number: "T-483RULE",
        name: "フレアモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        also_having: &["レアモン"],
        ..CardDef::EMPTY
    };
    // …and a §2-3-4-3 `also_named` alias is a NAME, so the table applies to it as it does to the
    // print: the alias 「シーチューモン」 does not hand the card 「チューモン」.
    static ALIASED: CardDef = CardDef {
        number: "T-483ALIAS",
        name: "テストモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        also_named: &["シーチューモン"],
        ..CardDef::EMPTY
    };
    assert!(
        !crate::test_name_contains(&ALIASED, "チューモン"),
        "an alias is a name, and the official table excludes this one"
    );
    assert!(
        crate::test_name_contains(&ALIASED, "シーチューモン"),
        "the alias itself is still the name it is"
    );
    assert!(
        crate::test_name_contains(&RULED, "レアモン"),
        "a printed 〈ルール〉 grant is checked separately and still counts"
    );
}
