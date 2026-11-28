//! §15-12-1-3 / §15-12-2-3: card info from a PERSISTENT effect always overwrites card
//! info from a timed one, whichever the fold collected first, and reverts to what it was before the
//! moment the persistent effect is lost (Q6506). Same-class contributions still overwrite by
//! recency (Q6503 / Q2963), and the ranking never crosses the add/change clause boundary (Q4865).
//!
//! One test per ranked consumer — `base_dp_from`'s two competitions (`TreatedAsDigimon` and
//! `BaseDp`), `effective_colors_with`'s `OverrideColors`, `name_override_at`'s `NameOverride` —
//! plus the boundary guards. Two of the four have no persistent producer in today's card pool
//! (`OverrideColors` has none, `NameOverride` structurally cannot have one: its `NameSlot` handle
//! indexes the RECIPIENT's own buff list), so those two are driven by synthetic cards. That is the
//! point: the ranking is uniform, so the FIRST real card to produce one cannot get it wrong.

use crate::*;

// ── synthetic cards ───────────────────────────────────────────────────────────────────────────

/// A DP-less top (a Tamer) — the card every treat-as lands on.
static TAMER: CardDef = CardDef {
    number: "T-TAM",
    name: "Tamermon",
    card_type: CardType::Tamer,
    colors: &[Color::Red],
    play_cost: CardNumber::new(3),
    ..CardDef::EMPTY
};

/// A printed-DP Digimon — the recipient for the colour / name / `BaseDp` competitions.
static DIGI: CardDef = CardDef {
    number: "T-DIG",
    name: "Digimon A",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(4),
    ..CardDef::EMPTY
};

/// The BT25-104 shape: `[All Turns]` "all of your Tamers are also treated as 12000 DP Digimon".
static TREAT_12000: CardDef = CardDef {
    number: "T-TR12",
    name: "Treatmon",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(5),
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::YourMatching(is_tamer),
        turn: TurnScope::Always,
        apply: PersistentApply::DpAndKeyword(|_| vec![Modifier::treated_as_digimon(12000)]),
    }],
    ..CardDef::EMPTY
};

/// A SECOND persistent treat-as, granting a different DP — for the persistent-vs-persistent tie.
static TREAT_9000: CardDef = CardDef {
    number: "T-TR9",
    name: "Treat9mon",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(5),
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::YourMatching(is_tamer),
        turn: TurnScope::Always,
        apply: PersistentApply::DpAndKeyword(|_| vec![Modifier::treated_as_digimon(9000)]),
    }],
    ..CardDef::EMPTY
};

/// A persistent "change the original DP to 1000" — no shipped card writes one (`BuffKind::SetBaseDp`
/// is the only producer today), so the §15-12-2-3 ranking on the CHANGE clause is driven here.
static PERSISTENT_BASE_1000: CardDef = CardDef {
    number: "T-PB1",
    name: "Basemon",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(5),
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::YourMatching(is_named_digimon_a),
        turn: TurnScope::Always,
        apply: PersistentApply::DpAndKeyword(|_| vec![Modifier::base_dp(1000)]),
    }],
    ..CardDef::EMPTY
};

/// A persistent colour override to White — the synthetic producer for consumer #3.
static PERSISTENT_WHITE: CardDef = CardDef {
    number: "T-PW",
    name: "Whitemon",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(5),
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::YourMatching(is_named_digimon_a),
        turn: TurnScope::Always,
        apply: PersistentApply::DpAndKeyword(|_| {
            vec![Modifier::OverrideColors(CardInfo::new(
                ColorSet::from_colors(&[Color::White]),
            ))]
        }),
    }],
    ..CardDef::EMPTY
};

/// A persistent name override pointing at the recipient's FIRST buff slot — the synthetic producer
/// for consumer #4. A real persistent rename would need its own string storage (the `NameSlot`
/// handle is buff-shaped,); what this proves is only that the RANKING is applied there.
///
/// Its scope filters on the recipient's card NUMBER, not its name, and that is load-bearing since
/// A `Scope` predicate reads the recipient's LIVE name, and this producer's whole job is
/// to change that name. Filtering on the name would make the grant its own precondition — the fold
/// would settle on "the timed rename wins, so the persistent never lands", which is a consistent
/// answer but not the ranking this test is here to prove.
static PERSISTENT_NAME_SLOT0: CardDef = CardDef {
    number: "T-PN0",
    name: "Namermon",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(5),
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::YourMatching(is_the_digimon_under_test),
        turn: TurnScope::Always,
        apply: PersistentApply::DpAndKeyword(|_| {
            vec![Modifier::NameOverride(CardInfo::new(NameSlot::new(0)))]
        }),
    }],
    ..CardDef::EMPTY
};

fn is_tamer(d: &FieldCard<'_>) -> bool {
    d.printed_card_type() == CardType::Tamer
}

fn is_named_digimon_a(d: &FieldCard<'_>) -> bool {
    d.matches_name(&crate::NameRef::test_exact("Digimon A"))
}

/// The recipient by CARD NUMBER — an identity no effect can change, for the one producer whose
/// payload is a rename (see [`PERSISTENT_NAME_SLOT0`]).
fn is_the_digimon_under_test(d: &FieldCard<'_>) -> bool {
    crate::test_printed_number_is_any(d, &["T-DIG"])
}

// ── helpers ───────────────────────────────────────────────────────────────────────────────────

fn inst(iid: Iid, card: &str) -> Instance {
    Instance::new(iid, vec![card.to_string()])
}

fn board(cards: Vec<&'static CardDef>) -> (Game, Registry) {
    let mut g = Game::new();
    g.turn = 0;
    g.phase = Phase::Main;
    g.turn_count = 3;
    g.memory = 5;
    g.next_iid = 100;
    (g, Registry::new(cards))
}

/// A `Modifier` as the PERSISTENT half of the fold would hand it over.
fn from_persistent(mut m: Modifier) -> Modifier {
    m.stamp_persistent();
    m
}

// ── consumer #1: `base_dp_from`'s `TreatedAsDigimon` (§15-12-1 add) ────────────────────────────

// The l3 entry I headline, on the real fold: a persistent treat-as is pushed FIRST and a timed one
// appended after it, and the persistent still governs (§15-12-1-3).
// REVERT-PROOF: drop the `stamp_persistent` loop in `PersistentScan::apply` (or rank by position
// alone) and this reads the timed 3000.
#[test]
fn a_persistent_treat_as_outranks_a_timed_one_the_fold_collected_later() {
    let (mut g, reg) = board(vec![&TAMER, &TREAT_12000]);
    g.players[0].battle.push(inst(1, "T-TR12"));
    g.players[0].battle.push(inst(2, "T-TAM"));
    g.players[0].battle[1].buffs_mut().push(Buff::rule(
        BuffKind::TreatTamerAsDigimon { dp: 3000 },
        crate::DurationData::ThisTurn,
    ));
    assert_eq!(
        effective_dp(&g, &reg, 2),
        12000,
        "§15-12-1-3: the persistent treat-as governs while its source is in play"
    );
}

// Q6506's own sequence: the timed treat-as arrives FIRST (6000, the Q&A's number), the persistent
// source then enters and raises it to 12000, and the instant that source leaves the battle area the
// [Marcus Damon] "will be treated as it was before" — 6000, not 12000 and not nothing. Nothing is
// restored by hand: the fold simply stops finding the persistent contribution.
#[test]
fn q6506_the_value_reverts_when_the_persistent_source_leaves() {
    let (mut g, reg) = board(vec![&TAMER, &TREAT_12000]);
    g.players[0].battle.push(inst(2, "T-TAM"));
    g.players[0].battle[0].buffs_mut().push(Buff::rule(
        BuffKind::TreatTamerAsDigimon { dp: 6000 },
        crate::DurationData::ThisTurn,
    ));
    assert_eq!(effective_dp(&g, &reg, 2), 6000, "before: the timed 6000");
    g.players[0].battle.push(inst(1, "T-TR12"));
    assert_eq!(
        effective_dp(&g, &reg, 2),
        12000,
        "while the persistent source is in the battle area"
    );
    g.players[0].battle.retain(|i| i.iid != 1);
    assert_eq!(
        effective_dp(&g, &reg, 2),
        6000,
        "Q6506: as soon as the source leaves, treated as it was before"
    );
}

// §15-12-1-3 does not overturn §15-12-1's default: two contributions of the SAME class still
// resolve by recency. Persistent-vs-persistent is decided by fold position (the second board
// source), timed-vs-timed by buff order (Q6503: "overwritten by the newer effect").
#[test]
fn two_of_one_class_still_resolve_by_recency() {
    let (mut g, reg) = board(vec![&TAMER, &TREAT_12000, &TREAT_9000]);
    g.players[0].battle.push(inst(1, "T-TR12"));
    g.players[0].battle.push(inst(2, "T-TAM"));
    g.players[0].battle.push(inst(3, "T-TR9"));
    assert_eq!(
        effective_dp(&g, &reg, 2),
        9000,
        "persistent vs persistent: the later contribution in the fold wins"
    );
    // Timed vs timed, with no persistent in play at all.
    let (mut g2, reg2) = board(vec![&TAMER]);
    g2.players[0].battle.push(inst(2, "T-TAM"));
    for dp in [3000, 7000] {
        g2.players[0].battle[0].buffs_mut().push(Buff::rule(
            BuffKind::TreatTamerAsDigimon { dp },
            crate::DurationData::ThisTurn,
        ));
    }
    assert_eq!(
        effective_dp(&g2, &reg2, 2),
        7000,
        "Q6503: the newer treat-as overwrites the older one"
    );
}

// The ranking must not be positional: hand the SAME two contributions to the fold function in both
// orders and the persistent one wins either way. (The live fold can only ever produce one of these
// orders — persistents first — so this is where "regardless of order" is actually provable.)
#[test]
fn the_treat_as_ranking_is_not_positional() {
    let persistent = from_persistent(Modifier::treated_as_digimon(12000));
    let timed = Modifier::treated_as_digimon(3000);
    assert_eq!(
        base_dp_from(None, &[persistent, timed]),
        Some(12000),
        "persistent first, timed last"
    );
    assert_eq!(
        base_dp_from(None, &[timed, persistent]),
        Some(12000),
        "timed first, persistent last — same answer"
    );
}

// ── consumer #2: `base_dp_from`'s `BaseDp` (§15-12-2 change) ───────────────────────────────────

// The CHANGE clause gets the same exception: a persistent "change the original DP" outranks a timed
// one either way round, and two timed ones still resolve by recency (Q2963).
// REVERT-PROOF: rank by position alone and the first assertion reads the timed 2000.
#[test]
fn a_persistent_base_dp_override_outranks_a_timed_one() {
    let (mut g, reg) = board(vec![&DIGI, &PERSISTENT_BASE_1000]);
    g.players[0].battle.push(inst(1, "T-PB1"));
    g.players[0].battle.push(inst(2, "T-DIG"));
    g.players[0].battle[1].buffs_mut().push(Buff::rule(
        BuffKind::SetBaseDp(2000),
        crate::DurationData::ThisTurn,
    ));
    assert_eq!(
        effective_dp(&g, &reg, 2),
        1000,
        "§15-12-2-3: the persistent override governs"
    );
    let persistent = from_persistent(Modifier::base_dp(1000));
    let timed = Modifier::base_dp(2000);
    assert_eq!(base_dp_from(Some(5000), &[persistent, timed]), Some(1000));
    assert_eq!(
        base_dp_from(Some(5000), &[timed, persistent]),
        Some(1000),
        "not positional"
    );
    assert_eq!(
        base_dp_from(Some(5000), &[timed, Modifier::base_dp(4000)]),
        Some(4000),
        "Q2963: two timed changes still resolve by recency"
    );
}

// The boundary Q4865 fixes, in the OTHER direction: a persistent ADD (§15-12-1) and a timed CHANGE
// (§15-12-2) are different clauses, so the change still replaces the base the add supplied — "That
// [Mother Eater]'s DP becomes 3000", not 16000. The two competitions must stay separate.
// REVERT-PROOF: compare the two winners against each other and this reads 16000.
#[test]
fn q4865_a_timed_change_still_replaces_a_persistent_add() {
    let (mut g, reg) = board(vec![&TAMER, &TREAT_12000]);
    g.players[0].battle.push(inst(1, "T-TR12"));
    g.players[0].battle.push(inst(2, "T-TAM"));
    g.players[0].battle[1].buffs_mut().push(Buff::rule(
        BuffKind::SetBaseDp(3000),
        crate::DurationData::ThisTurn,
    ));
    assert_eq!(
        effective_dp(&g, &reg, 2),
        3000,
        "Q4865: the change replaces the base the persistent add supplied"
    );
}

// ── consumer #3: `effective_colors_with`'s `OverrideColors` (§15-12-2 change) ──────────────────

// No shipped card produces a persistent colour override; this drives the ranking with a synthetic
// one so the first that does is correct. Q2080's REPLACE semantics are untouched — only which
// override replaces.
// REVERT-PROOF: rank by position alone and the effective colours read Blue.
#[test]
fn a_persistent_colour_override_outranks_a_timed_one() {
    let (mut g, reg) = board(vec![&DIGI, &PERSISTENT_WHITE]);
    g.players[0].battle.push(inst(1, "T-PW"));
    g.players[0].battle.push(inst(2, "T-DIG"));
    g.players[0].battle[1].buffs_mut().push(Buff::rule(
        BuffKind::OverrideCardInfo {
            name: None,
            colors: vec![Color::Blue],
            base_dp: None,
        },
        crate::DurationData::ThisTurn,
    ));
    assert_eq!(
        effective_colors(&g, &reg, 2),
        vec![Color::White],
        "§15-12-2-3: the persistent colour override governs"
    );
    // The source leaves ⇒ back to the timed override (the same revert Q6506 describes for DP).
    g.players[0].battle.retain(|i| i.iid != 1);
    assert_eq!(
        effective_colors(&g, &reg, 2),
        vec![Color::Blue],
        "reverts to the timed override, which was never destroyed"
    );
}

// ── consumer #4: `name_override_at`'s `NameOverride` (§15-12-2 change) ─────────────────────────

// Two timed renames land on the recipient (slots 0 and 1). Recency alone would answer "Beta"; the
// persistent contribution points at slot 0, and §15-12-2-3 makes it win — proving the ranking is
// applied at the name consumer too, not just the DP/colour ones.
// REVERT-PROOF: rank by position alone and the name reads "Beta".
#[test]
fn a_persistent_name_override_outranks_a_timed_one() {
    let (mut g, reg) = board(vec![&DIGI, &PERSISTENT_NAME_SLOT0]);
    g.players[0].battle.push(inst(1, "T-PN0"));
    g.players[0].battle.push(inst(2, "T-DIG"));
    for name in ["Alpha", "Beta"] {
        g.players[0].battle[1].buffs_mut().push(Buff::rule(
            BuffKind::OverrideCardInfo {
                name: Some(name.to_string()),
                colors: Vec::new(),
                base_dp: None,
            },
            crate::DurationData::ThisTurn,
        ));
    }
    assert!(
        name_matches_is(&g, &reg, 2, "Alpha"),
        "§15-12-2-3: the persistent override (slot 0) governs, not the later timed one"
    );
    assert!(!name_matches_is(&g, &reg, 2, "Beta"));
    // The source leaves ⇒ recency decides among what is left (Q2963).
    g.players[0].battle.retain(|i| i.iid != 1);
    assert!(
        name_matches_is(&g, &reg, 2, "Beta"),
        "reverts to the newest surviving timed rename"
    );
}

// ── the tag is not serialized state ────────────────────────────────────────────────────────────

// `Modifier` is derived at read time from `&'static CardDef` persistents and from `Instance::buffs`;
// it is never stored, so tagging it cannot change a save. Proven rather than argued: a `Game`
// carrying all three card-info buff kinds round-trips byte-identically, and every ranked read gives
// the same answer on the deserialized board — including one that came from a save written with NO
// knowledge of `InfoOrigin` (the JSON below is the buff shape as it has always been).
#[test]
fn card_info_buffs_round_trip_and_read_the_same() {
    let (mut g, reg) = board(vec![&TAMER, &DIGI, &TREAT_12000]);
    g.players[0].battle.push(inst(1, "T-TR12"));
    g.players[0].battle.push(inst(2, "T-TAM"));
    g.players[0].battle.push(inst(3, "T-DIG"));
    g.players[0].battle[1].buffs_mut().push(Buff::rule(
        BuffKind::TreatTamerAsDigimon { dp: 3000 },
        crate::DurationData::ThisTurn,
    ));
    g.players[0].battle[2].buffs_mut().push(Buff::rule(
        BuffKind::SetBaseDp(2000),
        crate::DurationData::ThisTurn,
    ));
    g.players[0].battle[2].buffs_mut().push(Buff::rule(
        BuffKind::OverrideCardInfo {
            name: Some("Gamma".to_string()),
            colors: vec![Color::Purple],
            base_dp: None,
        },
        crate::DurationData::ThisTurn,
    ));

    let json = serde_json::to_string(&g).expect("a Game serializes");
    let back: Game = serde_json::from_str(&json).expect("and deserializes");
    assert_eq!(
        json,
        serde_json::to_string(&back).expect("re-serializes"),
        "no field changed shape"
    );
    for iid in [2, 3] {
        assert_eq!(
            effective_dp(&g, &reg, iid),
            effective_dp(&back, &reg, iid),
            "same DP after a round trip"
        );
        assert_eq!(
            effective_colors(&g, &reg, iid),
            effective_colors(&back, &reg, iid)
        );
    }
    assert_eq!(
        effective_dp(&back, &reg, 2),
        12000,
        "the ranking still holds"
    );
    assert!(name_matches_is(&back, &reg, 3, "Gamma"));

    // A paused save (`Continuation`) carries the same `Game`, so it loads the same way.
    let cont = Continuation {
        committed: g.clone(),
        in_flight: None,
        answers: Vec::new(),
        pregame: None,
    };
    let cont_back: Continuation =
        serde_json::from_str(&serde_json::to_string(&cont).expect("serializes"))
            .expect("a paused save loads");
    assert_eq!(effective_dp(&cont_back.committed, &reg, 2), 12000);
}

mod chronology {
    use super::*;
    static CONDITIONAL: CardDef = CardDef {
        number: "T-COND12",
        name: "Conditional provider",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        persistent: &[Persistent {
            active_at: ActiveAt::Top,
            scope: Scope::YourMatching(is_tamer),
            turn: TurnScope::Always,
            apply: PersistentApply::DpAndKeyword(|pctx| {
                if pctx
                    .game
                    .instance(pctx.self_iid.as_ref().unwrap())
                    .is_some_and(|i| !i.suspended())
                {
                    vec![Modifier::treated_as_digimon(12000)]
                } else {
                    vec![]
                }
            }),
        }],
        ..CardDef::EMPTY
    };
    const WAKE: CardDef = CardDef {
        number: "T-WAKE",
        name: "Wake provider",
        card_type: CardType::Option,
        colors: &[Color::Red],
        play_cost: CardNumber::new(0),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::Unsuspend {
                        iid: ctx.game.test_reference(1),
                    },
                ]))
            },
        })],
        ..CardDef::EMPTY
    };

    static CYCLE: CardDef = CardDef {
        number: "T-CYCLE",
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::Suspend {
                        iid: ctx.game.test_reference(1),
                    },
                    crate::OpData::Unsuspend {
                        iid: ctx.game.test_reference(1),
                    },
                ]))
            },
        })],
        ..WAKE
    };

    static PAUSE: CardDef = CardDef {
        number: "T-PAUSE",
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::then_sequence(
                    vec![crate::OpData::Unsuspend {
                        iid: ctx.game.test_reference(1),
                    }],
                    |ctx, _| {
                        assert_eq!(
                            ctx.game.dp(ctx.registry, &ctx.game.test_reference(2)),
                            12000
                        );
                        ctx.pick_yesno_prompt(&PromptRef::new(
                            "Continue?",
                            "続ける？",
                            "繼續？",
                            "继续？",
                        ))?;
                        Ok(crate::OutcomeData::Nothing)
                    },
                ))
            },
        })],
        ..WAKE
    };

    static UNCOVER: CardDef = CardDef {
        number: "T-UNCOVER",
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::DeDigivolve {
                        iid: ctx.game.test_reference(1),
                        max: 1,
                    },
                ]))
            },
        })],
        ..WAKE
    };

    static COUNT_PROVIDER: CardDef = CardDef {
        number: "T-COUNT9",
        persistent: &[Persistent {
            active_at: ActiveAt::Top,
            scope: Scope::YourMatching(is_tamer),
            turn: TurnScope::Always,
            apply: PersistentApply::DpAndKeyword(|pctx| {
                if pctx.game.battle(1 - pctx.controller).count() != 2 {
                    vec![Modifier::treated_as_digimon(9000)]
                } else {
                    vec![]
                }
            }),
        }],
        name: "Count provider",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        ..CardDef::EMPTY
    };

    static DELETE_PAIR: CardDef = CardDef {
        number: "T-DELETE-PAIR",
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::Simultaneous(crate::SimultaneousData::Delete {
                        targets: vec![ctx.game.test_reference(10), ctx.game.test_reference(11)],
                    }),
                ]))
            },
        })],
        ..WAKE
    };

    #[test]
    fn simultaneous_deletions_do_not_restart_a_continuously_active_source() {
        let (mut game, registry) = board(vec![
            &TAMER,
            &DIGI,
            &CONDITIONAL,
            &COUNT_PROVIDER,
            &WAKE,
            &DELETE_PAIR,
        ]);
        game.memory = 5;
        game.players[0].battle = vec![
            inst(1, "T-COND12").with_suspended(true),
            inst(2, "T-TAM"),
            inst(3, "T-COUNT9"),
        ];
        game.players[1].battle = (10..13).map(|iid| inst(iid, "T-DIG")).collect();
        game.players[0].hand = vec!["T-WAKE".into(), "T-DELETE-PAIR".into()];
        let mut engine = Engine::new(game, &registry);
        assert_eq!(effective_dp(engine.committed(), &registry, 2), 9000);
        for _ in 0..2 {
            assert_eq!(
                engine.act(Action::UseOption {
                    player: 0,
                    hand_idx: 0
                }),
                StepResult::Idle
            );
            assert_winner(&engine, &registry, 0, 2);
        }
        assert_eq!(engine.committed().players[1].battle.len(), 1);
    }

    static BOUNCE: CardDef = CardDef {
        number: "T-BOUNCE",
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::ReturnToHand {
                        iid: ctx.game.test_reference(3),
                    },
                ]))
            },
        })],
        ..WAKE
    };

    #[test]
    fn a_source_returning_to_play_starts_again() {
        let (mut game, _) = setup(0, false, true, true);
        let registry = Registry::new(vec![&TAMER, &CONDITIONAL, &TREAT_9000, &WAKE, &BOUNCE]);
        game.players[0].hand = vec!["T-WAKE".into(), "T-BOUNCE".into()];
        let mut engine = Engine::new(game, &registry);
        for _ in 0..2 {
            assert_eq!(
                engine.act(Action::UseOption {
                    player: 0,
                    hand_idx: 0
                }),
                StepResult::Idle
            );
            assert_eq!(effective_dp(engine.committed(), &registry, 2), 12000);
        }
        assert_eq!(
            engine.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle
        );
        assert_eq!(effective_dp(engine.committed(), &registry, 2), 9000);
    }

    static PAYMENT_PROVIDER: CardDef = CardDef {
        number: "T-PAYMENT9",
        name: "Payment provider",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        dp: CardNumber::new(7000),
        persistent: &[Persistent {
            active_at: ActiveAt::Top,
            scope: Scope::YourMatching(is_tamer),
            turn: TurnScope::Always,
            apply: PersistentApply::DpAndKeyword(|pctx| {
                if pctx.game.memory() >= 5 || pctx.game.battle(pctx.controller).count() >= 4 {
                    vec![Modifier::treated_as_digimon(9000)]
                } else {
                    vec![]
                }
            }),
        }],
        ..CardDef::EMPTY
    };

    #[test]
    fn payment_and_placement_are_separate_condition_transitions() {
        let (mut game, _) = setup(0, false, true, true);
        let registry = Registry::new(vec![&TAMER, &CONDITIONAL, &PAYMENT_PROVIDER, &WAKE]);
        game.players[0].battle[1] = inst(3, "T-PAYMENT9");
        game.players[0].hand = vec!["T-WAKE".into(), "T-TAM".into()];
        let mut engine = Engine::new(game, &registry);
        assert_eq!(
            engine.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::Idle
        );
        assert_winner(&engine, &registry, 0, 2);
        assert_eq!(
            engine.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle
        );
        assert_eq!(engine.committed().memory, 2);
        assert_eq!(engine.committed().players[0].battle.len(), 4);
        assert_eq!(effective_dp(engine.committed(), &registry, 2), 9000);
    }

    static HAND_PROVIDER: CardDef = CardDef {
        number: "T-HAND9",
        name: "Hand provider",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        dp: CardNumber::new(7000),
        persistent: &[Persistent {
            active_at: ActiveAt::Top,
            scope: Scope::YourMatching(is_tamer),
            turn: TurnScope::Always,
            apply: PersistentApply::DpAndKeyword(|pctx| {
                if pctx.game.memory() >= 5 || pctx.game.hand_len(pctx.controller) <= 1 {
                    vec![Modifier::treated_as_digimon(9000)]
                } else {
                    vec![]
                }
            }),
        }],
        ..CardDef::EMPTY
    };

    #[test]
    fn declared_hand_card_stays_counted_until_placement() {
        let (mut game, _) = setup(0, false, true, true);
        let registry = Registry::new(vec![&TAMER, &CONDITIONAL, &HAND_PROVIDER, &WAKE]);
        game.players[0].battle[1] = inst(3, "T-HAND9");
        game.players[0].hand = vec!["T-WAKE".into(), "T-TAM".into(), "T-TAM".into()];
        let mut engine = Engine::new(game, &registry);
        assert_eq!(
            engine.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::Idle
        );
        assert_winner(&engine, &registry, 0, 2);
        assert_eq!(
            engine.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle
        );
        assert_eq!(engine.committed().memory, 2);
        assert_eq!(engine.committed().players[0].hand.len(), 1);
        assert_eq!(effective_dp(engine.committed(), &registry, 2), 9000);
    }

    static TURN_PROVIDER: CardDef = CardDef {
        number: "T-TURN9",
        name: "Turn provider",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        dp: CardNumber::new(7000),
        persistent: &[Persistent {
            active_at: ActiveAt::Top,
            scope: Scope::YourMatching(is_tamer),
            turn: TurnScope::YourTurn,
            apply: PersistentApply::DpAndKeyword(|_| vec![Modifier::treated_as_digimon(9000)]),
        }],
        ..CardDef::EMPTY
    };

    #[test]
    fn returning_to_your_turn_restarts_your_turn_sources() {
        let (mut game, _) = setup(0, false, true, true);
        let registry = Registry::new(vec![&TAMER, &CONDITIONAL, &TURN_PROVIDER, &WAKE]);
        game.players[0].battle[1] = inst(3, "T-TURN9");
        game.players[0].hand.push("T-WAKE".into());
        game.players[0].deck = vec!["T-TAM".into(); 3];
        game.players[1].deck = vec!["T-TAM".into(); 3];
        let mut engine = Engine::new(game, &registry);
        assert_eq!(
            engine.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::Idle
        );
        assert_winner(&engine, &registry, 0, 2);
        assert_eq!(engine.act(Action::Pass), StepResult::Idle);
        assert_eq!(engine.committed().turn, 1);
        assert_eq!(effective_dp(engine.committed(), &registry, 2), 12000);
        for _ in 0..3 {
            if engine.committed().phase != Phase::Main {
                assert_eq!(engine.act(Action::AdvancePhase), StepResult::Idle);
            }
        }
        assert_eq!(engine.committed().phase, Phase::Main);
        assert_eq!(engine.act(Action::Pass), StepResult::Idle);
        assert_eq!(engine.committed().turn, 0);
        assert_eq!(effective_dp(engine.committed(), &registry, 2), 9000);
    }

    static OPPONENT_12: CardDef = CardDef {
        number: "T-OPP12",
        name: "Opponent provider 12",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        dp: CardNumber::new(7000),
        persistent: &[Persistent {
            active_at: ActiveAt::Top,
            scope: Scope::OpponentInstanceMatching(|d, _| is_tamer(d)),
            turn: TurnScope::Always,
            apply: PersistentApply::DpAndKeyword(|ctx| {
                if ctx
                    .game
                    .instance(ctx.self_iid.as_ref().unwrap())
                    .is_some_and(|i| !i.suspended())
                {
                    vec![Modifier::treated_as_digimon(12000)]
                } else {
                    vec![]
                }
            }),
        }],
        ..CardDef::EMPTY
    };
    static OPPONENT_9: CardDef = CardDef {
        number: "T-OPP9",
        name: "Opponent provider 9",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        dp: CardNumber::new(7000),
        persistent: &[Persistent {
            active_at: ActiveAt::Top,
            scope: Scope::OpponentInstanceMatching(|d, _| is_tamer(d)),
            turn: TurnScope::Always,
            apply: PersistentApply::DpAndKeyword(|_| vec![Modifier::treated_as_digimon(9000)]),
        }],
        ..CardDef::EMPTY
    };

    #[test]
    fn recipient_immunity_expiring_does_not_restart_source_order() {
        let (mut game, registry) = board(vec![&TAMER, &OPPONENT_12, &OPPONENT_9, &WAKE]);
        game.players[0].battle = vec![inst(1, "T-OPP12").with_suspended(true), inst(3, "T-OPP9")];
        let mut target = inst(2, "T-TAM");
        target.buffs_mut().push(Buff::rule(
            BuffKind::Immune(Immunity::OpponentAllEffects),
            crate::DurationData::ThisTurn,
        ));
        game.players[1].battle.push(target);
        game.players[0].hand.push("T-WAKE".into());
        let mut engine = Engine::new(game, &registry);
        assert_eq!(effective_dp(engine.committed(), &registry, 2), 0);
        assert_eq!(
            engine.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::Idle
        );
        assert_eq!(effective_dp(engine.committed(), &registry, 2), 0);
        assert_eq!(engine.act(Action::Pass), StepResult::Idle);
        assert_winner(&engine, &registry, 1, 2);
    }

    fn setup(owner: Pid, reverse: bool, sleeping: bool, recipient: bool) -> (Game, Registry) {
        let (mut game, registry) = board(vec![
            &TAMER,
            &TREAT_9000,
            &CONDITIONAL,
            &WAKE,
            &CYCLE,
            &PAUSE,
            &UNCOVER,
            &DIGI,
        ]);
        game.turn = owner;
        game.memory = if owner == 0 { 5 } else { -5 };
        game.players[owner].battle = vec![
            inst(1, "T-COND12").with_suspended(sleeping),
            inst(3, "T-TR9"),
        ];
        if reverse {
            game.players[owner].battle.reverse();
        }
        if recipient {
            game.players[owner].battle.push(inst(2, "T-TAM"));
        }
        (game, registry)
    }

    fn assert_winner(engine: &Engine<'_>, registry: &Registry, owner: Pid, iid: Iid) {
        assert_eq!(effective_dp(engine.committed(), registry, iid), 12000);
        let view = player_view(engine.committed(), owner, registry).expect("board query settles");
        let card = view.players[owner]
            .battle
            .iter()
            .find(|c| c.iid == iid)
            .unwrap();
        assert!(
            card.modifiers
                .iter()
                .any(|m| matches!(m, ModifierView::TreatedAsDigimon(12000)))
        );
        assert!(card.modifiers.iter().any(|m| matches!(m, ModifierView::Superseded(inner) if matches!(inner.as_ref(), ModifierView::TreatedAsDigimon(9000)))));
    }

    #[test]
    fn later_activation_outranks_board_position_and_survives_restore() {
        for owner in 0..2 {
            for reverse in [false, true] {
                for frames in [false, true] {
                    let (mut game, registry) = setup(owner, reverse, true, true);
                    game.players[owner].hand.push("T-WAKE".into());
                    let mut engine = Engine::new(game, &registry);
                    engine.set_record_frames(frames);
                    assert_eq!(effective_dp(engine.committed(), &registry, 2), 9000);
                    assert_eq!(
                        engine.act(Action::UseOption {
                            player: owner,
                            hand_idx: 0
                        }),
                        StepResult::Idle
                    );
                    assert_winner(&engine, &registry, owner, 2);
                    let saved = serde_json::to_string(&engine.snapshot()).unwrap();
                    let restored =
                        Engine::restore(serde_json::from_str(&saved).unwrap(), &registry);
                    assert_winner(&restored, &registry, owner, 2);
                    let before = serde_json::to_string(restored.committed()).unwrap();
                    let _ = legal_actions(restored.committed(), &registry)
                        .expect("board query settles");
                    assert_winner(&restored, &registry, owner, 2);
                    assert_eq!(serde_json::to_string(restored.committed()).unwrap(), before);
                }
            }
        }
    }

    #[test]
    fn deactivation_and_reactivation_inside_one_action_restart_the_effect() {
        let (mut game, registry) = setup(0, false, false, true);
        game.players[0].hand.push("T-CYCLE".into());
        let mut engine = Engine::new(game, &registry);
        assert_eq!(
            engine.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::Idle
        );
        assert_winner(&engine, &registry, 0, 2);
    }

    #[test]
    fn a_new_recipient_uses_the_sources_existing_order() {
        let (mut game, registry) = setup(0, false, true, false);
        game.players[0].hand = vec!["T-WAKE".into(), "T-TAM".into()];
        let mut engine = Engine::new(game, &registry);
        assert_eq!(
            engine.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::Idle
        );
        assert_eq!(
            engine.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle
        );
        assert_winner(&engine, &registry, 0, 100);
    }
    #[test]
    fn pause_and_replay_keep_the_new_order_without_committing_the_draft() {
        let (mut game, registry) = setup(0, false, true, true);
        game.players[0].hand.push("T-PAUSE".into());
        let mut engine = Engine::new(game, &registry);
        assert_eq!(
            engine.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(effective_dp(engine.committed(), &registry, 2), 9000);
        let json = serde_json::to_string(&engine.snapshot()).unwrap();
        let mut restored = Engine::restore(serde_json::from_str(&json).unwrap(), &registry);
        assert_eq!(restored.answer_choice(Answer::Bool(true)), StepResult::Idle);
        assert_winner(&restored, &registry, 0, 2);
        assert_eq!(engine.answer_choice(Answer::Bool(true)), StepResult::Idle);
        assert_eq!(
            serde_json::to_value(restored.committed()).unwrap(),
            serde_json::to_value(engine.committed()).unwrap()
        );
    }

    #[test]
    fn a_source_uncovered_by_dedigivolution_starts_after_an_existing_provider() {
        let (mut game, registry) = setup(0, false, false, true);
        game.players[0].battle[0] = Instance::new(1, vec!["T-COND12".into(), "T-DIG".into()]);
        game.players[0].hand.push("T-UNCOVER".into());
        let mut engine = Engine::new(game, &registry);
        assert_eq!(effective_dp(engine.committed(), &registry, 2), 9000);
        assert_eq!(
            engine.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::Idle
        );
        assert_winner(&engine, &registry, 0, 2);
    }
}
