//! Two chips that still misled /414 gave the others their values and their
//! strike-outs: a DP floor that would not say what the floor was, and a treat-as marker that read as
//! the answer on a card whose DP never came from it.

use crate::*;

/// The EX11-070 shape: a printed-DP Digimon carrying its own "can't have less than 1000 DP".
static FLOOR_1000: CardDef = CardDef {
    number: "T416-F1",
    name: "Floormon",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(4),
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::DpAndKeyword(|_| vec![Modifier::MinDp(1000)]),
    }],
    ..CardDef::EMPTY
};

/// Two floors at once — the engine takes the highest, and neither is superseded by the other.
static FLOOR_1000_AND_2000: CardDef = CardDef {
    number: "T416-F2",
    name: "Floor2mon",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(4),
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::DpAndKeyword(|_| {
            vec![Modifier::MinDp(1000), Modifier::MinDp(2000)]
        }),
    }],
    ..CardDef::EMPTY
};

/// SYNTHETIC ON PURPOSE: a card that PRINTS DP and still carries a treat-as marker. No card in
/// today's pool can be in this state (`op_treat_tamer_as_digimon` admits only Tamers; the two
/// persistent granters name a Digi-Egg and Tamers) — but a `DpAndKeyword` closure structurally
/// returns any `Modifier`, so the display must not depend on the card pool to stay honest.
static TREAT_AS_ON_PRINTED_DP: CardDef = CardDef {
    number: "T416-TP",
    name: "Confusedmon",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(4),
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::DpAndKeyword(|_| vec![Modifier::treated_as_digimon(3000)]),
    }],
    ..CardDef::EMPTY
};

/// A DP-less top, for the half of the treat-as rule that IS consulted.
static TAMER: CardDef = CardDef {
    number: "T416-T",
    name: "Tamermon",
    card_type: CardType::Tamer,
    colors: &[Color::Blue],
    play_cost: CardNumber::new(3),
    ..CardDef::EMPTY
};

fn inst(iid: Iid, card: &str) -> Instance {
    Instance::new(iid, vec![card.to_string()])
}

fn board() -> Game {
    let mut g = Game::new();
    g.turn = 0;
    g.phase = Phase::Main;
    g.next_iid = 100;
    g
}

// ── the floor that would not name itself ──────────────────────────────────────────────────────

// EX11-070 Unchained inherited: "This Digimon … can't have less than 1000 DP" (Q5941). The chip used
// to read "DP floor" — true, and useless: the player could not tell whether the clamp was above or
// below the number they were about to trade into.
// REVERT-PROOF: project `MinDp` back to its bare `Restrict` tag and this reads the tag.
#[test]
fn a_dp_floor_names_the_floor() {
    let mut g = board();
    let reg = Registry::new(vec![&FLOOR_1000]);
    g.players[0].battle.push(inst(1, "T416-F1"));
    g.players[0].battle[0].buffs_mut().push(Buff::rule(
        BuffKind::Dp(-9000),
        crate::DurationData::ThisTurn,
    ));

    let v = player_view(&g, 0, &reg).expect("board query settles");
    let side = &v.players[0].battle[0];
    assert_eq!(
        side.effective_dp,
        Some(1000),
        "5000 − 9000 floors at 0, then the clamp lifts it to 1000"
    );
    assert!(
        side.modifiers
            .iter()
            .any(|m| matches!(m, ModifierView::MinDp(1000))),
        "the chip carries the floor, got {:?}",
        side.modifiers
    );
}

// Several floors coexist and the HIGHEST binds — but the lower one is not superseded. It is still in
// force; it simply is not the one being reached, and a player reading two numbers can see which
// binds. Striking it would claim an override that §15-12 never granted (a floor is not card info).
#[test]
fn a_lower_floor_is_not_struck_out() {
    let mut g = board();
    let reg = Registry::new(vec![&FLOOR_1000_AND_2000]);
    g.players[0].battle.push(inst(1, "T416-F2"));
    g.players[0].battle[0].buffs_mut().push(Buff::rule(
        BuffKind::Dp(-9000),
        crate::DurationData::ThisTurn,
    ));

    let v = player_view(&g, 0, &reg).expect("board query settles");
    let side = &v.players[0].battle[0];
    assert_eq!(side.effective_dp, Some(2000), "the highest floor binds");
    // Assert the exact multiset, not per-element membership: `all(|m| m == 1000 || m == 2000)`
    // is satisfied by TWO chips both reading 1000, so it would miss a projection that collapsed
    // the floors — and telling a player the binding floor is 1000 when it is 2000 is the whole
    // defect this chip exists to prevent.
    let mut floors: Vec<i32> = side
        .modifiers
        .iter()
        .filter_map(|m| match m {
            ModifierView::MinDp(v) => Some(*v),
            _ => None,
        })
        .collect();
    floors.sort_unstable();
    assert_eq!(
        floors,
        vec![1000, 2000],
        "both floors, each with its own value"
    );
    assert!(
        !side
            .modifiers
            .iter()
            .any(|m| matches!(m, ModifierView::Superseded(_))),
        "neither floor is struck: a floor that is not binding is still in force"
    );
}

// ── the marker that was never consulted ───────────────────────────────────────────────────────

// §15-12-1 grants an original DP to a card that HAS no DP, so `base_dp_from` reads a treat-as marker
// only when the top prints nothing. On a printed-DP card the marker contributes nothing at all — and
//  its chip carries a DP number, so leaving it un-struck puts a second, wrong candidate
// next to the DP the field actually shows.
// REVERT-PROOF: drop `printed` from `not_in_force`'s judgement and this reads un-struck.
#[test]
fn a_treat_as_marker_on_a_printed_dp_card_is_struck_out() {
    let mut g = board();
    let reg = Registry::new(vec![&TREAT_AS_ON_PRINTED_DP]);
    g.players[0].battle.push(inst(1, "T416-TP"));

    let v = player_view(&g, 0, &reg).expect("board query settles");
    let side = &v.players[0].battle[0];
    assert_eq!(side.effective_dp, Some(5000), "the printed DP governs");
    assert!(
        side.modifiers.iter().any(|m| matches!(
            m,
            ModifierView::Superseded(inner) if matches!(**inner, ModifierView::TreatedAsDigimon(3000))
        )),
        "the marker is listed but struck, got {:?}",
        side.modifiers
    );
}

// Q4865, on the board: [Mother Eater] prints no DP and BT22-007 treats it as 16000, then a timed
// "change the original DP to 3000" lands. The official answer is 3000 — so the 16000 chip is showing
// a number that governs nothing, exactly the defect the printed-DP case had. The marker is still
// load-bearing (without it §2-5-3 leaves the card with no DP to change at all), which is why only
// its VALUE is struck and the tooltip says so.
// REVERT-PROOF: drop the `BaseDp`-present half of the guard and the 16000 reads un-struck.
#[test]
fn a_treat_as_whose_number_a_change_replaced_is_struck_out() {
    let mut g = board();
    let reg = Registry::new(vec![&TAMER]);
    g.players[0].battle.push(inst(1, "T416-T"));
    g.players[0].battle[0].buffs_mut().push(Buff::rule(
        BuffKind::TreatTamerAsDigimon { dp: 16000 },
        crate::DurationData::ThisTurn,
    ));
    g.players[0].battle[0].buffs_mut().push(Buff::rule(
        BuffKind::SetBaseDp(3000),
        crate::DurationData::ThisTurn,
    ));

    let v = player_view(&g, 0, &reg).expect("board query settles");
    let side = &v.players[0].battle[0];
    assert_eq!(side.effective_dp, Some(3000), "Q4865: the change governs");
    assert!(
        side.modifiers.iter().any(|m| matches!(
            m,
            ModifierView::Superseded(inner) if matches!(**inner, ModifierView::TreatedAsDigimon(16000))
        )),
        "the add's number is struck, got {:?}",
        side.modifiers
    );
    assert!(
        side.modifiers
            .iter()
            .any(|m| matches!(m, ModifierView::BaseDp(3000))),
        "the change itself stands, got {:?}",
        side.modifiers
    );
}

// The other side of the same rule: with no printed DP and no change, the marker IS the base, so it
// must NOT be struck. Guards against "strike every treat-as" as a lazy reading of the fix.
#[test]
fn a_treat_as_marker_on_a_dp_less_card_still_counts() {
    let mut g = board();
    let reg = Registry::new(vec![&TAMER]);
    g.players[0].battle.push(inst(1, "T416-T"));
    g.players[0].battle[0].buffs_mut().push(Buff::rule(
        BuffKind::TreatTamerAsDigimon { dp: 3000 },
        crate::DurationData::ThisTurn,
    ));

    let v = player_view(&g, 0, &reg).expect("board query settles");
    let side = &v.players[0].battle[0];
    assert_eq!(side.effective_dp, Some(3000));
    assert!(
        side.modifiers
            .iter()
            .any(|m| matches!(m, ModifierView::TreatedAsDigimon(3000))),
        "un-struck: this marker IS the base (§15-12-1), got {:?}",
        side.modifiers
    );
}
