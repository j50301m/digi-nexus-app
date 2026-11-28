//! A requirement/grant asks "is this the card named X" of the CARD ON THE BOARD, not of
//! the printed `CardDef` its top happens to be.
//!
//! §2-3-1-2 / §2-3-1-3 say what a name reference matches; §15-12-2 says an effect can change that
//! name (Q2080: "This effect changes 1 of your opponent's Digimon into a Digimon whose original
//! name is [Sukamon], its original color is white, and its original DP is 3000"). Q3237 says what
//! "the same name as this Digimon" refers to on an inherited grant: "It's not referring to this
//! card's name, but the name of the Digimon that has this card in its digivolution cards."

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

/// The §15-12-2 change BT11-043 / BT14-097 apply: original name [Sukamon], original colour white,
/// original DP 3000 (Q2080). `Buff::rule` so no §15-15-5 gate is in play — the gate is
/// subject, and mixing it in here would let a green test hide behind the wrong reason.
fn rename_to_sukamon(g: &mut Game, p: Pid, iid: Iid) {
    let i = g.players[p]
        .battle
        .iter_mut()
        .find(|i| i.iid == iid)
        .expect("the instance is on the board");
    i.buffs.push(Buff::rule(
        BuffKind::OverrideCardInfo {
            name: Some("スカモン".to_string()),
            colors: vec![Color::White],
            base_dp: Some(3000),
        },
        crate::DurationData::ThisTurn,
    ));
}

// ══════════════════ 1. Q3237 — the same-name grant reads the HOST, live ══════════════════

/// EX1-051's own inherited box, on the board Q3237 describes: the Infermon CARD is a digivolution
/// card under a Digimon named [Hostmon].
///
///
/// NOT the "printed TOP name of the source instance" mutation: on THIS board the host's top IS the
/// [Hostmon] card, so that read agrees here and only the renamed-host test below catches it.
#[test]
fn q3237_same_name_grant_reads_the_host_not_the_printed_card() {
    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(6),
        dp: CardNumber::new(9000),
        ..CardDef::EMPTY
    };
    /// A second Digimon named [Hostmon] — same name as the HOST, so Q3237 says it is a recipient.
    static HOST2: CardDef = CardDef {
        number: "T-HOST2",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(5000),
        ..CardDef::EMPTY
    };
    /// A Digimon named [Infermon] — the PRINTED name of the card carrying the box. Q3237 says
    /// explicitly that this is NOT what the box refers to.
    static INF2: CardDef = CardDef {
        number: "T-INF2",
        name: "インフェルモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(5000),
        ..CardDef::EMPTY
    };

    let reg = Registry::new(vec![
        &crate::cards::card_ex1_051::CARD,
        &HOST,
        &HOST2,
        &INF2,
    ]);
    let mut g = Game::new();
    g.turn = 0; // `[All Turns]`
    g.next_iid = 40;
    g.players[0].battle.push(inst(1, &["EX1-051", "T-HOST"])); // the carrier: Infermon under Hostmon
    g.players[0].battle.push(inst(2, &["T-HOST2"])); // same name as the HOST → +2000
    g.players[0].battle.push(inst(3, &["T-INF2"])); // named [Infermon] → NOT a recipient

    assert_eq!(
        crate::effective_dp(&g, &reg, 2),
        5000 + 2000,
        "Q3237: the grant names the HOST ([Hostmon]), so the other [Hostmon] takes it"
    );
    assert_eq!(
        crate::effective_dp(&g, &reg, 3),
        5000,
        "Q3237: [Infermon] is this CARD's name, not this Digimon's — no grant"
    );
    assert_eq!(
        crate::effective_dp(&g, &reg, 1),
        9000,
        "\"other\" (§1) still excludes the source itself"
    );
}

/// The rename half of #8: once the host is renamed, the grant follows the NEW name (§15-12-2 /
/// Q2080), because both sides of the comparison are read off the board.
///
#[test]
fn q3237_same_name_grant_follows_a_renamed_host() {
    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(6),
        dp: CardNumber::new(9000),
        ..CardDef::EMPTY
    };
    static HOST2: CardDef = CardDef {
        number: "T-HOST2",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(5000),
        ..CardDef::EMPTY
    };
    static SUKA: CardDef = CardDef {
        number: "T-SUKA",
        name: "スカモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        ..CardDef::EMPTY
    };

    let reg = Registry::new(vec![
        &crate::cards::card_ex1_051::CARD,
        &HOST,
        &HOST2,
        &SUKA,
    ]);
    let mut g = Game::new();
    g.turn = 0;
    g.next_iid = 40;
    g.players[0].battle.push(inst(1, &["EX1-051", "T-HOST"]));
    g.players[0].battle.push(inst(2, &["T-HOST2"]));
    g.players[0].battle.push(inst(3, &["T-SUKA"]));

    assert_eq!(crate::effective_dp(&g, &reg, 2), 7000, "before the rename");
    assert_eq!(crate::effective_dp(&g, &reg, 3), 4000, "before the rename");

    // §15-12-2 renames the HOST to [Sukamon] (its DP becomes 3000 by the same change, Q2080).
    rename_to_sukamon(&mut g, 0, 1);

    assert_eq!(
        crate::effective_dp(&g, &reg, 3),
        4000 + 2000,
        "the grant follows the host's NEW name (§15-12-2 / Q2080)"
    );
    assert_eq!(
        crate::effective_dp(&g, &reg, 2),
        5000,
        "the old name stopped matching the moment the host stopped having it"
    );
}

// ══════════ 2. §8-1-2-1 — a digivolution line's name and colour read the source live ══════════

/// BT11-043 KingSukamon's special line, "[Digivolve]
/// 3 from Lv.4 w/[Sukamon] in name", tried on a Lv.4 that an effect renamed to [Sukamon].
///
/// This is the INFERENCE the ledger flagged (Q2080 "changes … the original name" + §2-3-1-3 "with
/// [XX] in its name references names containing that text"), not a verbatim ruling: no Q&A decides
/// "does a Digimon renamed by this effect satisfy another card's digivolution name requirement"
/// outright.
///
#[test]
fn digivolve_line_name_reads_the_renamed_source() {
    static LV4: CardDef = CardDef {
        number: "T-LV4",
        name: "Base4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        ..CardDef::EMPTY
    };
    /// The BT11-043 line shape: "3 from Lv.4 w/[Sukamon] in name" (§2-3-1-3 contains).
    static KING: CardDef = CardDef {
        number: "T-KING",
        name: "スカモン大王",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(6),
        dp: CardNumber::new(6000),
        digivolve: &[DigivolveReq {
            level: Some(4),
            name: Some("スカモン"),
            cost: 3,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };

    let reg = Registry::new(vec![&LV4, &KING]);
    let mut g = Game::new();
    g.turn = 0;
    g.phase = Phase::Main;
    g.next_iid = 40;
    g.players[0].battle.push(inst(1, &["T-LV4"]));
    g.players[0].hand = vec!["T-KING".into()];

    assert!(
        !crate::sim::digivolve_line_accepts(crate::Board::full(&g, g.turn), &reg, 1, "T-KING"),
        "[Base4mon] does not have [Sukamon] in its name"
    );

    rename_to_sukamon(&mut g, 0, 1);

    assert!(
        crate::sim::digivolve_line_accepts(crate::Board::full(&g, g.turn), &reg, 1, "T-KING"),
        "§2-3-1-3 reads the name it HAS now (Q2080), so the renamed Lv.4 is a legal source"
    );
    assert_eq!(
        crate::sim::digivolve_line_cost(crate::Board::full(&g, g.turn), &reg, 1, "T-KING"),
        Some(3),
        "and the line it accepts is the one that prices the digivolution"
    );
}

/// The colour half of the SAME sentence: BT11-043 changes the target's ORIGINAL COLOUR to white
/// (Q2080, verbatim). A line requiring the printed colour must stop accepting it, and a white line
/// must start.
///
/// This is the hole the previous `printed ∪ added_colors` read could not see at all: `added_colors`
/// carries only `AddColor` grants, never a §15-12-2 `OverrideColors` change.
///
#[test]
fn digivolve_line_colour_reads_the_overridden_colour() {
    static LV4: CardDef = CardDef {
        number: "T-LV4",
        name: "Base4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        ..CardDef::EMPTY
    };
    static YELLOW_LINE: CardDef = CardDef {
        number: "T-YEL",
        name: "Yellowmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        digivolve: &[DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    static WHITE_LINE: CardDef = CardDef {
        number: "T-WHT",
        name: "Whitemon",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        digivolve: &[DigivolveReq {
            colors: &[Color::White],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };

    let reg = Registry::new(vec![&LV4, &YELLOW_LINE, &WHITE_LINE]);
    let mut g = Game::new();
    g.turn = 0;
    g.phase = Phase::Main;
    g.next_iid = 40;
    g.players[0].battle.push(inst(1, &["T-LV4"]));

    assert!(crate::sim::digivolve_line_accepts(
        crate::Board::full(&g, g.turn),
        &reg,
        1,
        "T-YEL"
    ));
    assert!(!crate::sim::digivolve_line_accepts(
        crate::Board::full(&g, g.turn),
        &reg,
        1,
        "T-WHT"
    ));

    rename_to_sukamon(&mut g, 0, 1); // …and recolours it white, Q2080

    assert!(
        !crate::sim::digivolve_line_accepts(crate::Board::full(&g, g.turn), &reg, 1, "T-YEL"),
        "its ORIGINAL colour is white now — the yellow line no longer accepts it"
    );
    assert!(
        crate::sim::digivolve_line_accepts(crate::Board::full(&g, g.turn), &reg, 1, "T-WHT"),
        "…and the white line does"
    );
}

// ══════════════════ 3. §8-2 — a DNA side's name slot reads the source live ══════════════════

/// The `dna_source_ok` row of the migration backlog. `CardDef::dna_card_reqs` carries the per-side
/// §2-3-1-2/-3 name requirement; the side match used to run it against the source's printed top.
///
/// Driven through `dna_cost` — the single legality/pricing source every DNA path (`Action::
/// DnaDigivolve`, the Blast window, the per-card planners) routes through — so this is the real
/// path, not the matcher in isolation.
///
#[test]
fn dna_side_name_reads_the_renamed_source() {
    static LEFT: CardDef = CardDef {
        number: "T-DNA-L",
        name: "Leftmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        ..CardDef::EMPTY
    };
    static RIGHT: CardDef = CardDef {
        number: "T-DNA-R",
        name: "Rightmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        ..CardDef::EMPTY
    };
    /// "[DNA Digivolution] Lv.5 + Lv.5 w/[Sukamon] in name" — a NAME-keyed right side.
    static FUSION: CardDef = CardDef {
        number: "T-DNA-INTO",
        name: "Fusionmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        dna: &[DnaReq {
            left: DnaSourceSpec {
                color: Some(Color::Yellow),
                level: Some(5),
            },
            right: DnaSourceSpec {
                color: Some(Color::Yellow),
                level: Some(5),
            },
            cost: 4,
        }],
        dna_card_reqs: &[[None, Some(DnaCardReq::Contains("スカモン"))]],
        ..CardDef::EMPTY
    };

    let reg = Registry::new(vec![&LEFT, &RIGHT, &FUSION]);
    let mut g = Game::new();
    g.turn = 0;
    g.phase = Phase::Main;
    g.turn_count = 4;
    g.memory = 10;
    g.next_iid = 40;
    g.players[0].battle.push(inst(1, &["T-DNA-L"]));
    g.players[0].battle.push(inst(2, &["T-DNA-R"]));
    g.players[0].hand = vec!["T-DNA-INTO".into()];

    let dna_offered = |g: &Game| {
        crate::legal_actions(g, &reg)
            .expect("board query settles")
            .into_iter()
            .any(|a| {
                matches!(
                    a,
                    Action::DnaDigivolve {
                        player: 0,
                        hand_idx: 0,
                        sources: [1, 2],
                    }
                )
            })
    };

    assert!(
        !dna_offered(&g),
        "neither Lv.5 has [Sukamon] in its name — the right side is unfilled"
    );

    // §15-12-2 renames one of them. Yellow is gone with the colour half, so re-grant it: the point
    // here is the NAME slot, and leaving the source colourless would fail the test for the colour
    // reason instead (the colour half has its own test above).
    rename_to_sukamon(&mut g, 0, 2);
    g.players[0].battle[1].buffs.push(Buff::rule(
        BuffKind::AddColor(Color::Yellow),
        crate::DurationData::ThisTurn,
    ));

    assert!(
        dna_offered(&g),
        "§8-2 with a §2-3-1-3 name side reads the name the source HAS (Q2080)"
    );
}

// ══════════ 4. §8-3 / §8-4 — the burst and app-fusion source names read the board ══════════

/// §8-3 Burst Digivolve names its source ("[Burst Digivolve] … from [X]"). The name is asked of a
/// Digimon standing in the battle area, so §15-12-2 can change it under the requirement.
///
#[test]
fn burst_source_name_reads_the_renamed_target() {
    static BASE4: CardDef = CardDef {
        number: "T-B4",
        name: "Base4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        ..CardDef::EMPTY
    };
    static TAMER: CardDef = CardDef {
        number: "T-BTAM",
        name: "Tamermon",
        card_type: CardType::Tamer,
        colors: &[Color::Yellow],
        ..CardDef::EMPTY
    };
    /// "[Burst Digivolve] from [Sukamon], by returning 1 [Tamermon] to the hand" (§8-3-1).
    static BURST: CardDef = CardDef {
        number: "T-BURST",
        name: "Burstmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        burst: Some(BurstReq {
            return_tamer: "Tamermon",
            from_name: "スカモン",
            cost: 2,
        }),
        ..CardDef::EMPTY
    };

    let reg = Registry::new(vec![&BASE4, &TAMER, &BURST]);
    let mut g = Game::new();
    g.turn = 0;
    g.phase = Phase::Main;
    g.turn_count = 4;
    g.next_iid = 40;
    g.players[0].battle.push(inst(1, &["T-B4"]));
    g.players[0].battle.push(inst(2, &["T-BTAM"]));
    g.players[0].hand = vec!["T-BURST".into()];

    let burst_offered = |g: &Game| {
        crate::legal_actions(g, &reg)
            .expect("board query settles")
            .into_iter()
            .any(|a| {
                matches!(
                    a,
                    Action::BurstDigivolve {
                        player: 0,
                        hand_idx: 0,
                        target: 1,
                        tamer: 2,
                    }
                )
            })
    };

    assert!(
        !burst_offered(&g),
        "[Base4mon] is not the [Sukamon] the §8-3 line names"
    );

    rename_to_sukamon(&mut g, 0, 1);

    assert!(
        burst_offered(&g),
        "§8-3 reads the name the source HAS (§15-12-2 / Q2080)"
    );
}

/// §8-4 App Fusion names its source the same way ("[App Fusion] … from [X] w/[Y] linked"). The
/// linked card is matched by its own print (a link card carries no instance) — only the HOST's
/// name is a board read.
///
#[test]
fn app_fusion_source_name_reads_the_renamed_target() {
    static BASE4: CardDef = CardDef {
        number: "T-AB4",
        name: "Base4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        ..CardDef::EMPTY
    };
    static ALINK: CardDef = CardDef {
        number: "T-ALNK",
        name: "Alinkmon",
        card_type: CardType::Tamer,
        colors: &[Color::Yellow],
        ..CardDef::EMPTY
    };
    /// "[App Fusion] from [Sukamon] w/[Alinkmon] linked, cost 2" (§8-4-1).
    static AFUSE: CardDef = CardDef {
        number: "T-AFUSE",
        name: "Appfusemon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        app_fusion: &[AppFusionReq {
            link_card: "Alinkmon",
            from_name: "スカモン",
            cost: 2,
        }],
        ..CardDef::EMPTY
    };

    let reg = Registry::new(vec![&BASE4, &ALINK, &AFUSE]);
    let mut g = Game::new();
    g.turn = 0;
    g.phase = Phase::Main;
    g.turn_count = 4;
    g.next_iid = 40;
    let mut host = inst(1, &["T-AB4"]);
    host.links.push("T-ALNK".into());
    g.players[0].battle.push(host);
    g.players[0].hand = vec!["T-AFUSE".into()];

    // §8-4: "if 2 such cards are linked together" — the host carries the link card itself, so
    // `target == link_from` is the real board shape here (BT21-101 / AD1-005).
    let fusion_offered = |g: &Game| {
        crate::legal_actions(g, &reg)
            .expect("board query settles")
            .into_iter()
            .any(|a| {
                matches!(
                    a,
                    Action::AppFusion {
                        player: 0,
                        hand_idx: 0,
                        target: 1,
                        link_from: 1,
                    }
                )
            })
    };

    assert!(
        !fusion_offered(&g),
        "[Base4mon] is not the [Sukamon] the §8-4 line names"
    );

    rename_to_sukamon(&mut g, 0, 1);

    assert!(
        fusion_offered(&g),
        "§8-4 reads the name the source HAS (§15-12-2 / Q2080)"
    );
}

// ══════════ 5. §10-1 / §17-1-3-2-6 — a `[Link Condition]` reads the host, twice ══════════

/// The Lv.4 the link cards below are aimed at.
static LHOST: CardDef = CardDef {
    number: "T-LH4",
    name: "Base4mon",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    ..CardDef::EMPTY
};

/// "[Link Condition] a Digimon w/[Sukamon] in its name" (§10-1, §2-3-1-3 contains).
static LINKER: CardDef = CardDef {
    number: "T-LNK",
    name: "Linkermon",
    card_type: CardType::Tamer,
    colors: &[Color::Yellow],
    link: Some(LinkReq {
        min_level: None,
        traits: &[],
        name: Some("スカモン"),
        cost: 0,
        name_exact: None,
        in_text: None,
    }),
    ..CardDef::EMPTY
};

/// The §10-1 player action: the `[Link Condition]`'s name is asked of the Digimon being linked TO,
/// which is standing in the battle area and can have been renamed under it.
///
#[test]
fn link_condition_name_reads_the_renamed_host() {
    let reg = Registry::new(vec![&LHOST, &LINKER]);
    let mut g = Game::new();
    g.turn = 0;
    g.phase = Phase::Main;
    g.turn_count = 4;
    g.next_iid = 40;
    g.players[0].battle.push(inst(1, &["T-LH4"]));
    g.players[0].hand = vec!["T-LNK".into()];

    let link_offered = |g: &Game| {
        crate::legal_actions(g, &reg)
            .expect("board query settles")
            .into_iter()
            .any(|a| {
                matches!(
                    a,
                    Action::Link {
                        player: 0,
                        source: LinkSource::Hand(0),
                        target: 1,
                    }
                )
            })
    };

    assert!(
        !link_offered(&g),
        "[Base4mon] has no [Sukamon] in its name — the §10-1 condition rejects it"
    );

    rename_to_sukamon(&mut g, 0, 1);

    assert!(
        link_offered(&g),
        "§10-1 reads the name the host HAS (§15-12-2 / Q2080)"
    );
}

/// The §17-1-3-2-6 re-check asks the SAME question after the fact: a link card whose condition the
/// host's current top no longer meets is trashed. A host renamed INTO the required name therefore
/// keeps its link card — the mirror of the ＜De-Digivolve＞ case the L1-8 test in `deletion.rs`
/// covers, and the half a printed read gets wrong.
///
#[test]
fn rule_check_link_recheck_reads_the_renamed_host() {
    let reg = Registry::new(vec![&LHOST, &LINKER]);
    let links_after_settle = |rename: bool| -> Vec<CardId> {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.next_iid = 40;
        let mut host = inst(1, &["T-LH4"]);
        host.links.push("T-LNK".into());
        g.players[0].battle.push(host);
        if rename {
            rename_to_sukamon(&mut g, 0, 1);
        }
        let mut sim = crate::sim::Sim::new(&mut g, &reg, &[]);
        sim.settle().expect("no pause");
        drop(sim);
        g.players[0]
            .battle
            .first()
            .map(|i| card_numbers(&i.links))
            .unwrap_or_default()
    };

    assert!(
        links_after_settle(false).is_empty(),
        "§17-1-3-2-6: [Base4mon] never met the condition, so the link card is trashed"
    );
    assert_eq!(
        links_after_settle(true),
        vec!["T-LNK".to_string()],
        "the renamed host DOES meet it — the re-check reads the board, not the print"
    );
}

// ══════════ 6. §8-1 — the spirit line and the conditional line read the source live ══════════

/// M2 §8-1 Spirit Evolution onto a NAMED Tamer ("digivolve onto 1 of your [Sukamon]s"). The Tamer
/// is a battle-area instance, so §15-12-2 can rename it under the line.
///
#[test]
fn spirit_line_name_reads_the_renamed_tamer() {
    static TAMER: CardDef = CardDef {
        number: "T-STAM",
        name: "Basetamermon",
        card_type: CardType::Tamer,
        colors: &[Color::Yellow],
        ..CardDef::EMPTY
    };
    /// A ＜Hybrid＞-shaped hand card: "digivolve onto 1 of your [Sukamon]s for a memory cost of 2".
    static SPIRIT: CardDef = CardDef {
        number: "T-SPIRIT",
        name: "Spiritmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        digivolve_onto_tamer: &[SpiritEvolution {
            method: TamerEvolutionMethod::Requirement {
                printed_cost_level: 3,
            },
            names: &["スカモン"],
            cost: SpiritCost::Memory(2),
            ..SpiritEvolution::EMPTY
        }],
        ..CardDef::EMPTY
    };

    let reg = Registry::new(vec![&TAMER, &SPIRIT]);
    let mut g = Game::new();
    g.turn = 0;
    g.phase = Phase::Main;
    g.turn_count = 4;
    g.next_iid = 40;
    g.players[0].battle.push(inst(1, &["T-STAM"]));
    g.players[0].hand = vec!["T-SPIRIT".into()];

    let spirit_offered = |g: &Game| {
        crate::legal_actions(g, &reg)
            .expect("board query settles")
            .into_iter()
            .any(|a| {
                matches!(
                    a,
                    Action::Digivolve {
                        player: 0,
                        hand_idx: 0,
                        target: 1,
                    }
                )
            })
    };

    assert!(
        !spirit_offered(&g),
        "[Basetamermon] is not one of your [Sukamon]s"
    );

    rename_to_sukamon(&mut g, 0, 1);

    assert!(
        spirit_offered(&g),
        "the spirit line reads the name the Tamer HAS (§15-12-2 / Q2080)"
    );
}

/// N6 §8-1 conditional alternate line printed on the IN-HAND target ("while <condition>, your
/// [Sukamon] can digivolve into this card for cost 1, ignoring this card's requirements"). The
/// `from_name` half names a Digimon on the board.
///
#[test]
fn conditional_line_name_reads_the_renamed_source() {
    static BASE4: CardDef = CardDef {
        number: "T-CB4",
        name: "Base4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        ..CardDef::EMPTY
    };
    /// No printed `digivolve` lines at all, so the conditional line is the ONLY way in — a green
    /// assertion cannot be a printed line answering instead.
    static CONDINTO: CardDef = CardDef {
        number: "T-CINTO",
        name: "Condmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        conditional_digivolve_from: &[ConditionalDigivolveFrom {
            kind: DigivolveLineKind::EffectBox,
            from_name: Some("スカモン"),
            from_name_contains: None,
            from_pred: None,
            cost: 1,
            condition: |_| true,
        }],
        ..CardDef::EMPTY
    };

    let reg = Registry::new(vec![&BASE4, &CONDINTO]);
    let mut g = Game::new();
    g.turn = 0;
    g.phase = Phase::Main;
    g.turn_count = 4;
    g.next_iid = 40;
    g.players[0].battle.push(inst(1, &["T-CB4"]));
    g.players[0].hand = vec!["T-CINTO".into()];

    let offered = |g: &Game| {
        crate::legal_actions(g, &reg)
            .expect("board query settles")
            .into_iter()
            .any(|a| {
                matches!(
                    a,
                    Action::Digivolve {
                        player: 0,
                        hand_idx: 0,
                        target: 1,
                    }
                )
            })
    };

    assert!(
        !offered(&g),
        "[Base4mon] is not the [Sukamon] the conditional line names"
    );

    rename_to_sukamon(&mut g, 0, 1);

    assert!(
        offered(&g),
        "the conditional line reads the name the source HAS (§15-12-2 / Q2080)"
    );
}

// ══════════ 7. G — the stored discount condition's colour half ══════════

/// `DigivolveDiscountCond::matches`'s colour half is asked of the digivolve SOURCE, which is on the
/// board — so BT11-043's §15-12-2 recolour (Q2080: "its original color is white") decides whether
/// the stored one-shot discount fires. Driven through the real `Sim::digivolve`, so the memory paid
/// is the observation.
///
#[test]
fn discount_cond_colour_reads_the_recoloured_source() {
    static YEL4: CardDef = CardDef {
        number: "T-DY4",
        name: "Base4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        ..CardDef::EMPTY
    };
    /// Its line constrains LEVEL only, so the §15-12-2 recolour cannot make the digivolution
    /// itself illegal — the only thing the recolour decides here is the discount.
    static INTO5: CardDef = CardDef {
        number: "T-DI5",
        name: "Into5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        digivolve: &[DigivolveReq {
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };

    let reg = Registry::new(vec![&YEL4, &INTO5]);
    // "the next time you digivolve a WHITE Lv.4 into a Lv.5 this turn, reduce the cost by 2."
    let cond = DigivolveDiscountCond {
        color: Some(Color::White),
        from_level: Some(4),
        to_level: Some(5),
        to_traits: Vec::new(),
        delta: 2,
        return_at_eot: false,
    };
    let memory_after_digivolve = |rename: bool| -> i32 {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 0;
        g.next_iid = 40;
        g.players[0].deck = vec!["T-DY4".into()];
        g.players[0].battle.push(inst(1, &["T-DY4"]));
        g.players[0].hand = vec!["T-DI5".into()];
        g.next_digivolve_discount_cond = Some(cond.clone());
        if rename {
            rename_to_sukamon(&mut g, 0, 1);
        }
        let mut sim = crate::sim::Sim::new(&mut g, &reg, &[]);
        sim.digivolve(0, 0, 1, false).expect("no pause");
        drop(sim);
        assert_eq!(g.players[0].battle[0].stack().len(), 2, "digivolved");
        g.memory
    };

    assert_eq!(
        memory_after_digivolve(false),
        -3,
        "a YELLOW source does not match a white condition — the full cost 3 is paid"
    );
    assert_eq!(
        memory_after_digivolve(true),
        -1,
        "its original colour is white now (Q2080), so the stored −2 fires"
    );
}
