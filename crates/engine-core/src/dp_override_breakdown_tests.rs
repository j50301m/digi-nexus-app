//! The inspector lists every §15-12 contribution, so it must also say which one is in
//! force. `not_in_force` marks the losers of each competition and `player_view` wraps them
//! in `ModifierView::Superseded`; the client cannot work this out for itself, because `InfoOrigin`
//! never crosses the wire.
//!
//! The ranking itself is and is tested there. What is tested here is that the display
//! half says the same thing: exactly one survivor per competition, and it is the one
//! `winning_card_info`'s consumers already read.

use crate::*;

/// The recipient: a printed-DP Digimon, standing in for the level-4 that BT3-014 Silphymon and
/// BT1-105 Blast Fire both "change the original DP" of in one turn.
static DIGI: CardDef = CardDef {
    number: "T412-D",
    name: "Digimon A",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(4),
    ..CardDef::EMPTY
};

/// A DP-less top — what a "also treated as a Digimon with N DP" grant lands on (BT12-092).
static TAMER: CardDef = CardDef {
    number: "T412-T",
    name: "Tamermon",
    card_type: CardType::Tamer,
    colors: &[Color::Blue],
    play_cost: CardNumber::new(3),
    ..CardDef::EMPTY
};

fn inst(iid: Iid, card: &str) -> Instance {
    Instance::new(iid, vec![card.to_string()])
}

/// A `Modifier` as the PERSISTENT half of the fold would hand it over.
fn from_persistent(mut m: Modifier) -> Modifier {
    m.stamp_persistent();
    m
}

/// The `BaseDp` values the projection still shows as IN FORCE, in list order.
fn live_base_dps(mods: &[ModifierView]) -> Vec<i32> {
    mods.iter()
        .filter_map(|m| match m {
            ModifierView::BaseDp(v) => Some(*v),
            _ => None,
        })
        .collect()
}

/// The `BaseDp` values the projection struck out, in list order.
fn struck_base_dps(mods: &[ModifierView]) -> Vec<i32> {
    mods.iter()
        .filter_map(|m| match m {
            ModifierView::Superseded(inner) => match inner.as_ref() {
                ModifierView::BaseDp(v) => Some(*v),
                _ => None,
            },
            _ => None,
        })
        .collect()
}

/// Every card-info chip the projection produced, as `(tag, struck)` — `Superseded` unwrapped one
/// level, since that is exactly the distinction under test.
fn tagged(mods: &[ModifierView]) -> Vec<(String, bool)> {
    fn tag(m: &ModifierView) -> String {
        match m {
            ModifierView::BaseDp(v) => format!("BaseDp({v})"),
            // Gave these three their values; keeping them in the label makes this test say
            // WHICH contribution was struck, not merely that one of a pair was.
            ModifierView::OverrideColors(c) => format!("OverrideColors({})", c.join("/")),
            ModifierView::NameOverride(n) => format!("NameOverride({n})"),
            ModifierView::TreatedAsDigimon(dp) => format!("TreatedAsDigimon({dp})"),
            ModifierView::Restrict(r) => r.clone(),
            other => format!("{other:?}"),
        }
    }
    mods.iter()
        .map(|m| match m {
            ModifierView::Superseded(inner) => (tag(inner), true),
            m => (tag(m), false),
        })
        .collect()
}

// ── the reported board ────────────────────────────────────────────────────────────────────────

// BT3-014 Silphymon changes the original DP to 1000 for the turn, then BT1-105 Blast Fire changes
// it to 3000 — same class, so §15-12-2-3 falls back to recency and 3000 governs. The DP field says
// 3000; the modifier list must not offer 1000 as an equal alternative.
// REVERT-PROOF: make `not_in_force` return all-false and 1000 comes back un-struck.
#[test]
fn the_losing_original_dp_change_is_struck_out() {
    let mut g = Game::new();
    g.turn = 0;
    g.phase = Phase::Main;
    g.next_iid = 100;
    let reg = Registry::new(vec![&DIGI]);
    g.players[1].battle.push(inst(1, "T412-D"));
    for dp in [1000, 3000] {
        g.players[1].battle[0].buffs_mut().push(Buff::rule(
            BuffKind::SetBaseDp(dp),
            crate::DurationData::ThisTurn,
        ));
    }

    let v = player_view(&g, 0, &reg).expect("board query settles");
    let mods = &v.players[1].battle[0].modifiers;
    assert_eq!(
        v.players[1].battle[0].effective_dp,
        Some(3000),
        "the engine's answer, unchanged"
    );
    assert_eq!(
        live_base_dps(mods),
        vec![3000],
        "only the governing change reads as in force"
    );
    assert_eq!(
        struck_base_dps(mods),
        vec![1000],
        "the earlier change is listed, but struck"
    );
}

// The survivor is not "the last one": a persistent change outranks a timed one that came after it
// (§15-12-2-3), and the display must strike the LATER one then.
#[test]
fn the_survivor_is_the_ranked_winner_not_the_last_entry() {
    let persistent = from_persistent(Modifier::base_dp(1000));
    let timed = Modifier::base_dp(3000);
    assert_eq!(
        not_in_force(Some(5000), &[persistent, timed]),
        vec![false, true],
        "the timed change loses even though it came last"
    );
    assert_eq!(
        not_in_force(Some(5000), &[timed, persistent]),
        vec![true, false],
        "not positional — the same answer either way round"
    );
    assert_eq!(
        not_in_force(
            Some(5000),
            &[Modifier::base_dp(1000), Modifier::base_dp(3000)]
        ),
        vec![true, false],
        "two of one class still resolve by recency"
    );
}

// Whatever survives is what the engine reads. Stated as a property so the two halves cannot drift:
// for every ordering of these contributions, the one un-struck `BaseDp` IS `base_dp_from`'s answer.
#[test]
fn the_survivor_is_the_value_the_engine_uses() {
    // The raw payload is unreadable outside `view` (`DisplayOnly` fence), so each
    // contribution is carried next to the value it was built from.
    let pool = [
        (Modifier::base_dp(1000), 1000),
        (Modifier::base_dp(3000), 3000),
        (from_persistent(Modifier::base_dp(2000)), 2000),
    ];
    for a in 0..3 {
        for b in 0..3 {
            for c in 0..3 {
                if a == b || b == c || a == c {
                    continue;
                }
                let order = [pool[a], pool[b], pool[c]];
                let mods: Vec<Modifier> = order.iter().map(|(m, _)| *m).collect();
                let lost = not_in_force(Some(5000), &mods);
                let survivors: Vec<i32> = order
                    .iter()
                    .zip(&lost)
                    .filter(|(_, l)| !**l)
                    .map(|((_, v), _)| *v)
                    .collect();
                assert_eq!(
                    survivors,
                    vec![base_dp_from(Some(5000), &mods).unwrap_or_default()],
                    "one survivor, and it is the engine's base DP (order {a}{b}{c})"
                );
            }
        }
    }
}

// §15-12-1-3 ranks added info against added info and §15-12-2-3 changes against changes; Q4865 keeps
// the two RANKINGS apart. What it does not do is make both numbers the base at once: the change
// replaces whatever base applied, so the add's number governs nothing once a change is present
// The lanes stay separate in the direction that matters — a treat-as never strikes a
// `BaseDp`, whichever order they arrive in, because a change is never replaced by an add.
#[test]
fn a_change_replaces_the_add_but_is_never_replaced_by_one() {
    for (mods, why) in [
        (
            [Modifier::treated_as_digimon(3000), Modifier::base_dp(1000)],
            "add first",
        ),
        (
            [Modifier::base_dp(1000), Modifier::treated_as_digimon(3000)],
            "change first",
        ),
    ] {
        let lost = not_in_force(None, &mods);
        assert_eq!(
            mods.iter()
                .zip(&lost)
                .filter(|(m, l)| matches!(m, Modifier::TreatedAsDigimon(_)) && **l)
                .count(),
            1,
            "the treat-as is struck ({why})"
        );
        assert!(
            !mods
                .iter()
                .zip(&lost)
                .any(|(m, l)| matches!(m, Modifier::BaseDp(_)) && *l),
            "the change is never struck by the add ({why})"
        );
        assert_eq!(
            base_dp_from(None, &mods),
            Some(1000),
            "and the un-struck one is the base the engine uses ({why})"
        );
    }
}

// A modifier that carries no §15-12 card info (a DP delta, a granted keyword, a DP floor) never
// COMPETES: deltas sum and floors take the highest, so none of them overwrites another. Read on a
// card that HAS a DP (judges the same modifiers differently on a card with none — not by
// competition, but because there is nothing for them to apply to).
#[test]
fn non_card_info_modifiers_never_compete() {
    assert_eq!(
        not_in_force(
            Some(5000),
            &[
                Modifier::Dp(1000),
                Modifier::Dp(2000),
                Modifier::Keyword(Property::Blocker),
                Modifier::MinDp(1000),
                Modifier::MinDp(2000),
            ]
        ),
        vec![false; 5],
    );
}

// Covers all FOUR §15-12 axes, not just the original DP. Colour and name overrides ride
// the same ranking, and BT11-043 KingSukamon-style effects can land twice on one Digimon
// (`BuffKind::OverrideCardInfo` pushes both halves), so the loser of each must strike out too.
// REVERT-PROOF: un-rank `OverrideColors`/`NameOverride` in `card_info_origin` (return `None` for
// them) and this reads all-false — a gap the whole 15k-test suite otherwise misses.
#[test]
fn a_losing_colour_and_name_override_is_struck_out_too() {
    let mut g = Game::new();
    g.turn = 0;
    g.phase = Phase::Main;
    g.next_iid = 100;
    let reg = Registry::new(vec![&DIGI]);
    g.players[0].battle.push(inst(1, "T412-D"));
    for (name, color) in [("スカモン", Color::White), ("ヌメモン", Color::Purple)] {
        g.players[0].battle[0].buffs_mut().push(Buff::rule(
            BuffKind::OverrideCardInfo {
                name: Some(name.to_string()),
                colors: vec![color],
                base_dp: None,
            },
            crate::DurationData::ThisTurn,
        ));
    }

    let v = player_view(&g, 0, &reg).expect("board query settles");
    assert_eq!(
        tagged(&v.players[0].battle[0].modifiers),
        vec![
            ("OverrideColors(White)".to_string(), true),
            ("NameOverride(スカモン)".to_string(), true),
            ("OverrideColors(Purple)".to_string(), false),
            ("NameOverride(ヌメモン)".to_string(), false),
        ],
        "each override competes with its own kind; the earlier pair is struck"
    );
    assert_eq!(
        crate::effective_colors(&g, &reg, 1),
        vec![Color::Purple],
        "the un-struck colour override is the one the engine reads"
    );
    assert_eq!(
        crate::state::name_override(&g, &reg, 1),
        Some("ヌメモン"),
        "and likewise the un-struck rename"
    );
}

// The §15-12-1 ADD lane needs the same positive coverage: two "also treated as a Digimon with N DP"
// grants on one DP-less card, where only the later supplies the base DP (Q6503).
// REVERT-PROOF: un-rank `TreatedAsDigimon` in `card_info_origin` and this reads all-false.
#[test]
fn a_losing_treat_as_grant_is_struck_out_too() {
    let mods = [
        Modifier::treated_as_digimon(3000),
        Modifier::treated_as_digimon(9000),
    ];
    assert_eq!(not_in_force(None, &mods), vec![true, false]);
    assert_eq!(
        base_dp_from(None, &mods),
        Some(9000),
        "the un-struck grant is the base the engine uses"
    );

    // …and the same through the projection, where value and strike-out
    // combine: this is the one axis whose two halves were only tested apart (review Lens 2).
    let mut g = Game::new();
    g.turn = 0;
    g.phase = Phase::Main;
    g.next_iid = 100;
    let reg = Registry::new(vec![&TAMER]);
    g.players[0].battle.push(inst(1, "T412-T"));
    for dp in [3000, 9000] {
        g.players[0].battle[0].buffs_mut().push(Buff::rule(
            BuffKind::TreatTamerAsDigimon { dp },
            crate::DurationData::ThisTurn,
        ));
    }

    let v = player_view(&g, 0, &reg).expect("board query settles");
    assert_eq!(
        tagged(&v.players[0].battle[0].modifiers),
        vec![
            ("TreatedAsDigimon(3000)".to_string(), true),
            ("TreatedAsDigimon(9000)".to_string(), false),
        ],
        "the struck chip still names the DP it granted; the live one is the engine's base"
    );
    assert_eq!(v.players[0].battle[0].effective_dp, Some(9000));
}
