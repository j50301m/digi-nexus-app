//! A board grant asks "is this recipient named X / coloured X" of the DIGIMON STANDING
//! THERE, not of the card printed on top of it.
//!
//! §15-12-2 lets an effect change a Digimon's name and colour (Q2080: "This effect changes 1 of
//! your opponent's Digimon into a Digimon whose original name is [Sukamon], its original color is
//! white, and its original DP is 3000"), and §15-11-2 says a continuous overall processing "stops
//! affecting a target as soon as it stops qualifying, and starts affecting one as soon as it
//! begins qualifying". A `Scope` predicate that reads the printed `CardDef` can see neither edge.
//!
use crate::*;

fn inst(iid: Iid, stack: &[&str]) -> Instance {
    Instance {
        iid,
        stack: stack
            .iter()
            .map(|c| StackCard::up((c.to_string()).into()))
            .collect(),
        links: Vec::new(),
        suspended: false,
        installed: Vec::new(),
        buffs: Vec::new(),
        played_this_turn: false,
        entered_turn: 0,
        entered_by_effect: false,
        digivolved_by_effect: false,
    }
}

fn buff(g: &mut Game, p: Pid, iid: Iid, kind: BuffKind) {
    let Some(i) = g.players[p].battle.iter_mut().find(|i| i.iid == iid) else {
        panic!("the instance is on the board");
    };
    i.buffs
        .push(Buff::rule(kind, crate::DurationData::ThisTurn));
}

/// A §15-12-2 rename with no colour/DP payload — the `Op::OverrideCardInfo` shape BT18-078 already
/// ships for colour, with the name slot filled instead. Only the STRING is synthetic: see
/// `a_knightmon_in_text_grant_follows_the_recipients_current_name` for why.
fn change_name_to(g: &mut Game, p: Pid, iid: Iid, name: &str) {
    buff(
        g,
        p,
        iid,
        BuffKind::OverrideCardInfo {
            name: Some(name.to_string()),
            colors: Vec::new(),
            base_dp: None,
        },
    );
}

/// The §15-12-2 change BT11-043 KingSukamon / BT14-097 「大便的詛咒」 apply to ONE OF THE
/// OPPONENT'S Digimon: original name [Sukamon], original colour white, original DP 3000 (Q2080).
fn change_into_a_sukamon(g: &mut Game, p: Pid, iid: Iid) {
    buff(
        g,
        p,
        iid,
        BuffKind::OverrideCardInfo {
            name: Some("スカモン".to_string()),
            colors: vec![Color::White],
            base_dp: Some(3000),
        },
    );
}

// ══════════ 1. the reachable one: BT13-076's grant picks up the renamed Digimon ══════════

/// BT13-076 KingEtemon: "[Opponent's Turn] All of your Digimon with [Etemon] or [Sukamon] in their
/// names gain ＜Blocker＞ and can't be returned to hands or decks."
///
/// The board: on player A's turn, A resolves BT11-043 / BT14-097 and changes one of B's Digimon
/// into a [Sukamon] (Q2080). B controls KingEtemon, whose grant is `[Opponent's Turn]` — i.e. LIVE
/// on A's turn, the very turn the rename lands, and the turn ＜Blocker＞ matters on.
///
#[test]
fn bt13_076_blocker_reaches_a_digimon_renamed_into_a_sukamon() {
    /// A Digimon whose printed name matches NEITHER [Etemon] NOR [Sukamon].
    static PLAIN: CardDef = CardDef {
        number: "T-PLAIN",
        name: "Vanillamon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        ..CardDef::EMPTY
    };

    let reg = Registry::new(vec![&crate::cards::card_bt13_076::CARD, &PLAIN]);
    let mut g = Game::new();
    g.turn = 0; // player A's turn ⇒ `[Opponent's Turn]` from B's point of view
    g.next_iid = 40;
    g.players[1].battle.push(inst(1, &["BT13-076"])); // B's KingEtemon
    g.players[1].battle.push(inst(2, &["T-PLAIN"])); // B's ordinary Digimon

    assert!(
        !crate::has_keyword(&g, &reg, 2, Property::Blocker),
        "before the rename it is [Vanillamon] — outside the grant"
    );
    change_into_a_sukamon(&mut g, 1, 2);
    assert!(
        crate::has_keyword(&g, &reg, 2, Property::Blocker),
        "Q2080: its original name IS [Sukamon] now, so §15-11-2 starts the grant affecting it"
    );
}

/// The same edge in the other direction (§15-11-2 "stops affecting a target as soon as it stops
/// qualifying"): BT5-093 Tai & Matt grants ＜Security Attack +1＞ to "your Digimon with [Omnimon]
/// in its name". A [Omnimon] of the opponent's that BT11-043 turns into a [Sukamon] no longer has
/// [Omnimon] in its name (Q2080 REPLACES the original name), so its own controller's grant drops.
///
#[test]
fn bt5_093_grant_drops_a_digimon_renamed_away_from_omnimon() {
    static OMNI: CardDef = CardDef {
        number: "T-OMNI",
        name: "オメガモン ズワルト",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(6),
        dp: CardNumber::new(13000),
        ..CardDef::EMPTY
    };

    let reg = Registry::new(vec![&crate::cards::card_bt5_093::CARD, &OMNI]);
    let mut g = Game::new();
    g.turn = 0; // the Tamer's controller's turn ⇒ `[Your Turn]` live
    g.next_iid = 40;
    g.players[0].battle.push(inst(1, &["BT5-093"]));
    g.players[0].battle.push(inst(2, &["T-OMNI"]));

    assert!(
        crate::has_keyword(&g, &reg, 2, Property::SecurityAttack(1)),
        "[Omnimon] in its name ⇒ inside the grant"
    );
    change_into_a_sukamon(&mut g, 0, 2);
    assert!(
        !crate::has_keyword(&g, &reg, 2, Property::SecurityAttack(1)),
        "Q2080: the original name is now [Sukamon]; §15-11-2 stops the grant affecting it"
    );
}

// ══════════ 1b. review triage: the two name-readers the inventory classified as static ══════════

/// BT18-069 Knightmon and BT19-073 LordKnightmon (X Antibody) both scope their board grant with
/// `knightmon_text_digimon`, which calls [`crate::card_text::has_knightmon_in_text`] — and that
/// helper OPENS on `def.name_contains("ナイトモン")`. So both are name-reading recipient
/// predicates: they changed answer with this spec exactly like BT13-076 and BT5-093 did, but the
/// inventory read them as "[Knightmon] in its TEXT" and filed them under the 111 static sites, so
/// neither got a note nor a test. This is that test; the spec's table is corrected to 28/109.
///
/// Board (all one player's): BT19-073 sitting on a [LordKnightmon] (its `[All Turns]` under-card
/// gate live ⇒ ＜Alliance＞ + 3000 DP), and BT18-069 sitting UNDER a Digimon (its `[Inherited]`
/// `[All Turns]` +2000 DP live). Both grants read the recipient through the same predicate, so one
/// board pins both sites.
///
/// REACHABILITY, stated rather than implied: the §15-12-2 rename MECHANISM is shipped and
/// reachable (`Op::OverrideCardInfo`, BT11-043 / BT14-097 / BT18-078), but no card in the pool
/// today writes a [Knightmon] NAME with it — [Sukamon] is the only shipped name payload. So the
/// first half hand-stamps the buff the way `Op::OverrideCardInfo` lands it (the same discipline
/// `state.rs`'s override tests use) and only the string is synthetic. The second half needs
/// nothing synthetic at all: A's BT11-043 renames one of B's Digimon into a [Sukamon], and B's own
/// [Knightmon] stops qualifying for B's own grant.
///
#[test]
fn a_knightmon_in_text_grant_follows_the_recipients_current_name() {
    /// The top card BT18-069 sits under — nothing to do with [Knightmon].
    static CARRIER: CardDef = CardDef {
        number: "T-CARRY",
        name: "Carriermon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(6),
        dp: CardNumber::new(9000),
        ..CardDef::EMPTY
    };
    /// The recipient of the first half: neither its name nor its number is in [Knightmon] territory.
    static PLAIN: CardDef = CardDef {
        number: "T-PLAIN3",
        name: "Vanillamon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        ..CardDef::EMPTY
    };

    let reg = Registry::new(vec![
        &crate::cards::card_bt19_073::CARD,
        &crate::cards::card_bt19_072::CARD,
        &crate::cards::card_bt18_069::CARD,
        &CARRIER,
        &PLAIN,
    ]);
    // Both grantors, on every board below.
    let grantors = |g: &mut Game| {
        // BT19-073 on top of a [LordKnightmon] — its `[All Turns]` under-card gate is live.
        g.players[0].battle.push(inst(1, &["BT19-072", "BT19-073"]));
        // BT18-069 as a digivolution card — its `[Inherited]` `[All Turns]` grant is live.
        g.players[0].battle.push(inst(2, &["BT18-069", "T-CARRY"]));
    };

    // ── picked up: a Digimon renamed INTO a [Knightmon] name joins both grants (§15-11-2
    //    "starts affecting one as soon as it begins qualifying").
    {
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 40;
        grantors(&mut g);
        g.players[0].battle.push(inst(3, &["T-PLAIN3"]));

        assert_eq!(
            crate::effective_dp(&g, &reg, 3),
            6000,
            "[Vanillamon] is neither a name- nor a number-member of [ナイトモン]-in-text"
        );
        assert!(!crate::has_keyword(&g, &reg, 3, Property::Alliance));

        change_name_to(&mut g, 0, 3, "ダークナイトモン");
        assert_eq!(
            crate::effective_dp(&g, &reg, 3),
            11000,
            "its name now CONTAINS [Knightmon] (§2-3-1-3), so both grants land: 6000 + 3000 \
             (BT19-073) + 2000 (BT18-069 inherited)"
        );
        assert!(
            crate::has_keyword(&g, &reg, 3, Property::Alliance),
            "BT19-073's ＜Alliance＞ rides the same predicate as its DP"
        );
    }

    // ── dropped: the fully reachable direction — a real [Knightmon] that A's BT11-043 turns into a
    //    [Sukamon] leaves B's own grants (§15-11-2 "stops affecting a target as soon as it stops
    //    qualifying"; Q2080 REPLACES the original name).
    {
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 40;
        grantors(&mut g);
        g.players[0].battle.push(inst(3, &["BT18-069"])); // a printed [Knightmon], DP 7000

        assert_eq!(
            crate::effective_dp(&g, &reg, 3),
            12000,
            "printed [ナイトモン]: 7000 + 3000 + 2000"
        );
        assert!(crate::has_keyword(&g, &reg, 3, Property::Alliance));

        change_into_a_sukamon(&mut g, 0, 3);
        assert_eq!(
            crate::effective_dp(&g, &reg, 3),
            3000,
            "Q2080: original name [Sukamon] and original DP 3000 — both grants stop affecting it"
        );
        assert!(
            !crate::has_keyword(&g, &reg, 3, Property::Alliance),
            "it is no longer a Digimon with [ナイトモン] in its text"
        );
    }
}

// ══════════ 2. the colour half ══════════

/// BT1-085 Tai Kamiya: "[Your Turn] All of your RED Digimon with 4 or more digivolution cards gain
/// ＜Security Attack +1＞" — a `Scope::YourInstanceMatching`, because the colour filter has to be
/// combined with an instance-state one and `Scope::YourColor` carries no instance predicate.
///
/// A green Digimon "also treated as red" (`Modifier::AddColor`, the BT3-014/040 grant family) IS a
/// red Digimon for §2-2 purposes. The printed read cannot see that — and this variant's own doc
/// used to SAY so ("COLOUR PREDICATES MUST USE `Scope::YourColor`"), which was not an option here.
///
#[test]
fn bt1_085_red_grant_reaches_a_digimon_treated_as_red() {
    static GREENSTACK: CardDef = CardDef {
        number: "T-GRN",
        name: "Greenmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        ..CardDef::EMPTY
    };

    let reg = Registry::new(vec![&crate::cards::card_bt1_085::CARD, &GREENSTACK]);
    let mut g = Game::new();
    g.turn = 0;
    g.next_iid = 40;
    g.players[0].battle.push(inst(1, &["BT1-085"]));
    // 5 cards in the stack = 4 digivolution cards + the top (the printed "4 or more" gate).
    g.players[0]
        .battle
        .push(inst(2, &["T-GRN", "T-GRN", "T-GRN", "T-GRN", "T-GRN"]));

    assert!(
        !crate::has_keyword(&g, &reg, 2, Property::SecurityAttack(1)),
        "printed green, no colour grant yet"
    );
    buff(&mut g, 0, 2, BuffKind::AddColor(Color::Red));
    assert!(
        crate::has_keyword(&g, &reg, 2, Property::SecurityAttack(1)),
        "§2-2: it is a red Digimon while treated as red, so the red board grant covers it"
    );
}

/// The §15-12-2 REPLACEMENT direction on colour, on the same grant: Q2080's change makes the
/// original colour WHITE, which REPLACES the printed colour rather than adding to it — so a red
/// Digimon turned into a [Sukamon] leaves the "all of your red Digimon" grant.
///
#[test]
fn bt1_085_red_grant_drops_a_digimon_recoloured_white() {
    static REDSTACK: CardDef = CardDef {
        number: "T-RED",
        name: "Redmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        ..CardDef::EMPTY
    };

    let reg = Registry::new(vec![&crate::cards::card_bt1_085::CARD, &REDSTACK]);
    let mut g = Game::new();
    g.turn = 0;
    g.next_iid = 40;
    g.players[0].battle.push(inst(1, &["BT1-085"]));
    g.players[0]
        .battle
        .push(inst(2, &["T-RED", "T-RED", "T-RED", "T-RED", "T-RED"]));

    assert!(
        crate::has_keyword(&g, &reg, 2, Property::SecurityAttack(1)),
        "printed red with 4 digivolution cards ⇒ inside the grant"
    );
    change_into_a_sukamon(&mut g, 0, 2);
    assert_eq!(
        crate::effective_colors(&g, &reg, 2),
        vec![Color::White],
        "Q2080: white REPLACES the printed colour"
    );
    assert!(
        !crate::has_keyword(&g, &reg, 2, Property::SecurityAttack(1)),
        "§15-11-2: it stopped qualifying, so the grant stopped affecting it"
    );
}

// ══════════ 3. the budget: a predicate that reads what another grant is changing ══════════

/// The pathological board `ReadDepth` exists for, now reachable through a `Scope`
/// PREDICATE rather than only through `Scope::YourColor`: a chain in which each grant's recipient
/// test depends on a fact the previous grant produces, seeded by a §15-12-2 rename.
///
/// `NAMEKEY` grants red to whatever is named [Sukamon]; `REDKEY` grants blue to whatever is red;
/// `BLUEKEY` grants ＜Blocker＞ to whatever is blue. The recipient is a printed-black
/// [Vanillamon] that a rename turned into a [Sukamon]. Every link is answered one `ReadDepth`
/// level down, so the whole chain has to fit inside the budget — three links, and `ReadDepth::FULL`
/// is 6.
///
/// What this pins: (a) it TERMINATES — a predicate reading `name_is` / `has_color` cannot restart
/// the fold, so there is no unbounded recursion; (b) it produces the settled answer rather than a
/// one-level-deep one.
#[test]
fn a_predicate_may_read_what_another_grant_is_changing_and_still_settle() {
    static NAMEKEY: CardDef = CardDef {
        number: "T-NAMEKEY",
        name: "Namekeymon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        persistent: &[Persistent {
            active_at: ActiveAt::Top,
            scope: Scope::YourMatching(|d| d.matches_name(&crate::NameRef::test_exact("スカモン"))),
            turn: TurnScope::Always,
            apply: PersistentApply::DpAndKeyword(|_| vec![Modifier::AddColor(Color::Red)]),
        }],
        ..CardDef::EMPTY
    };
    static REDKEY: CardDef = CardDef {
        number: "T-REDKEY",
        name: "Redkeymon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        persistent: &[Persistent {
            active_at: ActiveAt::Top,
            scope: Scope::YourMatching(|d| d.has_color(Color::Red)),
            turn: TurnScope::Always,
            apply: PersistentApply::DpAndKeyword(|_| vec![Modifier::AddColor(Color::Blue)]),
        }],
        ..CardDef::EMPTY
    };
    static BLUEKEY: CardDef = CardDef {
        number: "T-BLUEKEY",
        name: "Bluekeymon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        persistent: &[Persistent {
            active_at: ActiveAt::Top,
            scope: Scope::YourMatching(|d| d.has_color(Color::Blue)),
            turn: TurnScope::Always,
            apply: PersistentApply::DpAndKeyword(|_| vec![Modifier::Keyword(Property::Blocker)]),
        }],
        ..CardDef::EMPTY
    };
    static PLAIN: CardDef = CardDef {
        number: "T-PLAIN2",
        name: "Vanillamon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        ..CardDef::EMPTY
    };

    let reg = Registry::new(vec![&NAMEKEY, &REDKEY, &BLUEKEY, &PLAIN]);
    let mut g = Game::new();
    g.turn = 0;
    g.next_iid = 40;
    g.players[0].battle.push(inst(1, &["T-NAMEKEY"]));
    g.players[0].battle.push(inst(2, &["T-REDKEY"]));
    g.players[0].battle.push(inst(3, &["T-BLUEKEY"]));
    g.players[0].battle.push(inst(4, &["T-PLAIN2"]));

    assert_eq!(
        crate::effective_colors(&g, &reg, 4),
        vec![Color::Black],
        "un-renamed, the chain never starts"
    );
    assert!(!crate::has_keyword(&g, &reg, 4, Property::Blocker));

    change_into_a_sukamon(&mut g, 0, 4);
    let colors = crate::effective_colors(&g, &reg, 4);
    assert!(
        colors.contains(&Color::White) && colors.contains(&Color::Red),
        "link 1: the rename makes it [Sukamon] (white), which NAMEKEY reads ⇒ also red — got {colors:?}"
    );
    assert!(
        colors.contains(&Color::Blue),
        "link 2: REDKEY reads the granted red ⇒ also blue — got {colors:?}"
    );
    assert!(
        crate::has_keyword(&g, &reg, 4, Property::Blocker),
        "link 3: BLUEKEY reads the granted blue ⇒ ＜Blocker＞; three links fit inside ReadDepth::FULL"
    );
}
