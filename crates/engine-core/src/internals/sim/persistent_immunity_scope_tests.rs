//! (l3 H11) — the general §15-15-5 immunity now reaches PERSISTENT board grants.
//!
//! §15-15-5: "Not affected by processing caused by effects"; "Even if it 'gains' an effect, it
//! isn't considered to **have** that effect." gave the read-time dormancy gate two
//! producers (per-instance buffs, timed auras); added the persistent scan but recorded
//! only a SIDE, and only for its negative-DP slices — so everything else an opponent's persistent
//! grants (`Restrict`, keywords, `UnsuspendTax`) reached a Digimon whose card says it "isn't
//! affected by your opponent's effects".
//!
//! Evidence pair (both real, one board): p1's BT5-032 Hexeblaumon `[All Turns]` "Your opponent's
//! Digimon with no digivolution cards can't attack or block" against p0's EX2-007 Mother D-Reaper
//! `[All Turns]` "This Digimon can't attack and isn't affected by your opponent's effects" and
//! BT19-101 ZeedMillenniummon `[All Turns]` "This Digimon with no digivolution cards can't suspend
//! and isn't affected by your opponent's effects". `Restrict(Block)` is the discriminator: neither
//! recipient prints it, so its presence can only come from Hexeblaumon.
//!
//! SCOPE. The immunity bars only what affects THIS DIGIMON; three classes stay outside it —
//! PLAYER-subject (Q2320), TIMING changes (Q2628) and effects on their own HOLDER (Q3278) — while
//! anything landing on the Digimon is barred (Q3286). The gate cannot over-reach into those three
//! by construction: it silences `Modifier`s, and every `Modifier` is by definition a per-instance
//! fact about the Digimon it lands on. §16-30 ＜Collision＞ is where both sides meet in one
//! keyword, and the rule text splits them itself — "gain ＜Blocker＞" affects Digimon (so
//! bars it, including the engine-level grant in `state::has_keyword`), "forced to block" affects
//! the opponent player (untouched). The last two sections pin all of it.
//!
//! Every immunity assertion is BIDIRECTIONAL and, wherever possible, both directions sit on the
//! SAME board — the gate is per-recipient, so an immune Digimon losing a grant while its
//! non-immune neighbour keeps it is one fact, not two.

use crate::*;

// ───────────────────────────── shared fixtures ─────────────────────────────

const fn dgm(number: &'static str, dp: i32) -> CardDef {
    CardDef {
        number,
        name: number,
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(dp),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    }
}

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

/// A board on p0's turn with p0-side memory, so §16-16 never ends the turn under an attack test.
/// `next_iid` is set so nothing the engine creates can collide with the hand-placed instances.
fn board() -> Game {
    let mut g = Game::new();
    g.turn = 0;
    g.phase = Phase::Main;
    g.turn_count = 3;
    g.memory = 3;
    g.next_iid = 100;
    g
}

static PLAIN: CardDef = dgm("S400-PLAIN", 8000);

// ═════════ the real evidence board: BT5-032 vs EX2-007 / BT19-101 vs a plain neighbour ═════════

/// p1 plays Hexeblaumon; p0 fields the two shipped "isn't affected by your opponent's effects"
/// Digimon that have no digivolution cards (so Hexeblaumon's `[All Turns]` names them) plus one
/// plain Digimon that also has none.
fn hexeblaumon_board() -> (Registry, Game) {
    let reg = Registry::new(vec![
        &crate::cards::card_bt5_032::CARD,
        &crate::cards::card_ex2_007::CARD,
        &crate::cards::card_bt19_101::CARD,
        &PLAIN,
    ]);
    let mut g = board();
    g.players[0].battle.push(inst(1, &["EX2-007"]));
    g.players[0].battle.push(inst(2, &["BT19-101"]));
    g.players[0].battle.push(inst(3, &["S400-PLAIN"]));
    g.players[1].battle.push(inst(50, &["BT5-032"]));
    (reg, g)
}

/// BARRED direction. EX2-007 "isn't affected by your opponent's effects", so Hexeblaumon's whole
/// persistent entry is silenced — and the exact-equality form also pins the other half: the only
/// modifiers left are EX2-007's own `Scope::This` grants, so its own effect survived untouched.
///  this read `[Restrict(Attack), Immune(…), Restrict(Attack), Restrict(Block)]`.
#[test]
fn general_immunity_bars_an_opponent_persistent_whole() {
    let (reg, g) = hexeblaumon_board();
    assert_eq!(
        crate::collect_modifiers(&g, &reg, 1),
        vec![
            Modifier::Restrict(Restriction::Attack),
            Modifier::Immune(Immunity::OpponentAllEffects),
        ],
        "EX2-007 keeps its own [All Turns] self-grant and takes nothing from BT5-032"
    );
}

/// The same fact on the second shipped card, whose immunity is CONDITIONAL on the very thing
/// Hexeblaumon keys off (no digivolution cards) — so this also pins that the gate reads the
/// finished fold rather than a partial one taken mid-scan.
#[test]
fn general_immunity_bars_an_opponent_persistent_on_a_conditional_holder() {
    let (reg, g) = hexeblaumon_board();
    assert_eq!(
        crate::collect_modifiers(&g, &reg, 2),
        vec![
            Modifier::Restrict(Restriction::Suspend),
            Modifier::Immune(Immunity::OpponentAllEffects),
        ],
        "BT19-101 with no digivolution cards keeps its own can't-suspend, takes nothing from BT5-032"
    );
}

/// MUST-KEEP-WORKING direction, on the SAME board: the non-immune neighbour still can't attack or
/// block. Without this, the two tests above could pass because Hexeblaumon never contributed.
#[test]
fn the_opponent_persistent_still_lands_on_a_non_immune_neighbour() {
    let (reg, g) = hexeblaumon_board();
    assert_eq!(
        crate::collect_modifiers(&g, &reg, 3),
        vec![
            Modifier::Restrict(Restriction::Attack),
            Modifier::Restrict(Restriction::Block),
        ],
        "BT5-032 restricts a plain opponent Digimon with no digivolution cards"
    );
}

// ═════════════════ the friendly half: your OWN persistents are never barred ═════════════════

/// A board-wide friendly grant. `Scope::YourAll` is `friendly` by construction, so
/// `granted_by_opponent` short-circuits the dormancy question — pinned here rather than trusted.
static ALLY_AURA: CardDef = CardDef {
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::YourAll,
        turn: TurnScope::Always,
        apply: PersistentApply::DpAndKeyword(|_| {
            vec![Modifier::Dp(3000), Modifier::Keyword(Property::Blocker)]
        }),
    }],
    ..dgm("S400-ALLY", 5000)
};

/// MUST-KEEP-WORKING direction for the friendly scopes: an "isn't affected by your OPPONENT's
/// effects" Digimon still receives its own controller's board grant — DP and keyword both — on a
/// board where an opponent's persistent is being silenced at the same time.
#[test]
fn a_friendly_board_persistent_still_reaches_the_immune_digimon() {
    let reg = Registry::new(vec![
        &crate::cards::card_bt5_032::CARD,
        &crate::cards::card_ex2_007::CARD,
        &ALLY_AURA,
    ]);
    let mut g = board();
    g.players[0].battle.push(inst(1, &["EX2-007"]));
    g.players[0].battle.push(inst(2, &["S400-ALLY"]));
    g.players[1].battle.push(inst(50, &["BT5-032"]));
    let mods = crate::collect_modifiers(&g, &reg, 1);
    assert!(
        mods.contains(&Modifier::Dp(3000)),
        "your own board grant reaches it: {mods:?}"
    );
    assert!(
        crate::has_keyword(&g, &reg, 1, Property::Blocker),
        "and so does the keyword half"
    );
    assert_eq!(
        crate::effective_dp(&g, &reg, 1),
        18000,
        "15000 printed + your own +3000"
    );
    assert!(
        !mods.contains(&Modifier::Restrict(Restriction::Block)),
        "while the opponent's persistent stays silenced on the same board: {mods:?}"
    );
}

// ═════════════════ §15-1-3's card-type half: which SOURCE the immunity names ═════════════════

/// "isn't affected by the effects of your opponent's DIGIMON" — the narrower immunity, so the
/// recorded `source_type` has to be consulted, not just the side.
static IMMUNE_TO_DIGIMON: CardDef = CardDef {
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::DpAndKeyword(|_| {
            vec![Modifier::Immune(Immunity::OpponentDigimonEffects)]
        }),
    }],
    ..dgm("S400-IMM-DGM", 8000)
};

static OPP_DIGIMON_SRC: CardDef = CardDef {
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::OpponentInstanceMatching(|_, _| true),
        turn: TurnScope::Always,
        apply: PersistentApply::DpAndKeyword(|_| vec![Modifier::Keyword(Property::Blocker)]),
    }],
    ..dgm("S400-SRC-DGM", 7000)
};

static OPP_TAMER_SRC: CardDef = CardDef {
    card_type: CardType::Tamer,
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::OpponentInstanceMatching(|_, _| true),
        turn: TurnScope::Always,
        apply: PersistentApply::DpAndKeyword(|_| vec![Modifier::Restrict(Restriction::Attack)]),
    }],
    ..dgm("S400-SRC-TMR", 7000)
};

/// Both sources on one board. No shipped pair exercises this: the two cards granting a
/// card-type-scoped immunity persistently grant it to their OWN side, and the pool's only
/// non-Digimon opponent-scoped persistents (BT6-092 Tamer, BT19-100 Option) name recipient classes
/// those immunities never sit on — so the discrimination is pinned with fixtures rather than left
/// untested.
fn card_type_board() -> (Registry, Game) {
    let reg = Registry::new(vec![&IMMUNE_TO_DIGIMON, &OPP_DIGIMON_SRC, &OPP_TAMER_SRC]);
    let mut g = board();
    g.players[0].battle.push(inst(1, &["S400-IMM-DGM"]));
    g.players[1].battle.push(inst(50, &["S400-SRC-DGM"]));
    g.players[1].battle.push(inst(51, &["S400-SRC-TMR"]));
    (reg, g)
}

/// BARRED direction: the opponent's DIGIMON persistent is silenced.
#[test]
fn digimon_effects_immunity_bars_a_digimon_sourced_persistent() {
    let (reg, g) = card_type_board();
    assert!(
        !crate::has_keyword(&g, &reg, 1, Property::Blocker),
        "an opponent Digimon's persistent can't grant to a Digimon-effects-immune recipient"
    );
}

/// MUST-KEEP-WORKING direction, same board: the opponent's TAMER persistent still applies — the
/// printed wording names Digimon effects only.
#[test]
fn digimon_effects_immunity_lets_a_tamer_sourced_persistent_through() {
    let (reg, g) = card_type_board();
    assert!(
        crate::collect_modifiers(&g, &reg, 1).contains(&Modifier::Restrict(Restriction::Attack)),
        "a Tamer's persistent is not a Digimon effect"
    );
}

// Q4011: friendly persistent protection sleeps along with its other payloads.
static GIFTED_IMMUNITY: CardDef = CardDef {
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::OpponentInstanceMatching(|_, _| true),
        turn: TurnScope::Always,
        apply: PersistentApply::DpAndKeyword(|_| {
            vec![
                Modifier::Immune(Immunity::ReturnByOpponentEffects),
                Modifier::Restrict(Restriction::Attack),
            ]
        }),
    }],
    ..dgm("S400-GIFT", 7000)
};

#[test]
fn a_barred_persistent_protection_sleeps_and_recovers() {
    let reg = Registry::new(vec![&GIFTED_IMMUNITY, &PLAIN]);
    let mut g = board();
    g.players[0].battle.push(inst(1, &["S400-PLAIN"]));
    g.players[1].battle.push(inst(50, &["S400-GIFT"]));
    let expected = vec![
        Modifier::Immune(Immunity::ReturnByOpponentEffects),
        Modifier::Restrict(Restriction::Attack),
    ];
    assert_eq!(crate::collect_modifiers(&g, &reg, 1), expected);
    g.players[0].battle[0].buffs.push(Buff::rule(
        BuffKind::Immune(Immunity::OpponentAllEffects),
        crate::DurationData::ThisTurn,
    ));
    assert_eq!(
        crate::collect_modifiers(&g, &reg, 1),
        vec![Modifier::Immune(Immunity::OpponentAllEffects)]
    );
    g.players[0].battle[0].buffs.clear();
    assert_eq!(crate::collect_modifiers(&g, &reg, 1), expected);
}

// ═════════════════ the two bar strengths on one entry (§15-15-5 vs the DP family) ═════════════════

/// One opponent persistent whose entry carries BOTH a reduction and a keyword — the payload that
/// tells the two `RangeBar` strengths apart.
static MIXED_SRC: CardDef = CardDef {
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::OpponentInstanceMatching(|_, _| true),
        turn: TurnScope::Always,
        apply: PersistentApply::DpAndKeyword(|_| {
            vec![Modifier::Dp(-3000), Modifier::Keyword(Property::Blocker)]
        }),
    }],
    ..dgm("S400-MIX", 7000)
};

static IMMUNE_BOTH: CardDef = CardDef {
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::DpAndKeyword(|_| {
            vec![
                Modifier::Immune(Immunity::OpponentAllEffects),
                Modifier::Immune(Immunity::DpReduction),
            ]
        }),
    }],
    ..dgm("S400-IMM-BOTH", 8000)
};

static IMMUNE_DP_ONLY: CardDef = CardDef {
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::DpAndKeyword(|_| vec![Modifier::Immune(Immunity::DpReduction)]),
    }],
    ..dgm("S400-IMM-DP", 8000)
};

/// Three recipients of the SAME entry: one watched by both immunity families, one by the DP family
/// alone, one by neither.
fn mixed_board() -> (Registry, Game) {
    let reg = Registry::new(vec![&MIXED_SRC, &IMMUNE_BOTH, &IMMUNE_DP_ONLY, &PLAIN]);
    let mut g = board();
    g.players[0].battle.push(inst(1, &["S400-IMM-BOTH"]));
    g.players[0].battle.push(inst(2, &["S400-IMM-DP"]));
    g.players[0].battle.push(inst(3, &["S400-PLAIN"]));
    g.players[1].battle.push(inst(50, &["S400-MIX"]));
    (reg, g)
}

/// Priority: the general §15-15-5 question is asked FIRST, so a recipient watched by both families
/// loses the WHOLE range — the keyword too, not only the reduction the DP family would have taken.
#[test]
fn general_immunity_takes_the_whole_entry_not_only_its_dp() {
    let (reg, g) = mixed_board();
    assert_eq!(
        crate::effective_dp(&g, &reg, 1),
        8000,
        "the -3000 is silenced"
    );
    assert!(
        !crate::has_keyword(&g, &reg, 1, Property::Blocker),
        "and so is the keyword riding the same entry"
    );
}

/// The behaviour that must NOT regress: with only the DP-family immunity, "can't reduce
/// this Digimon's DP" prohibits one processing — the keyword from the same entry still applies.
#[test]
fn the_dp_family_alone_keeps_the_keyword_of_the_same_entry() {
    let (reg, g) = mixed_board();
    assert_eq!(
        crate::effective_dp(&g, &reg, 2),
        8000,
        "the -3000 is silenced"
    );
    assert!(
        crate::has_keyword(&g, &reg, 2, Property::Blocker),
        "but the rest of the entry is not prohibited"
    );
}

/// MUST-KEEP-WORKING direction for the mixed entry: the non-immune neighbour takes all of it.
#[test]
fn the_mixed_entry_fully_applies_to_a_non_immune_neighbour() {
    let (reg, g) = mixed_board();
    assert_eq!(crate::effective_dp(&g, &reg, 3), 5000, "8000 - 3000");
    assert!(crate::has_keyword(&g, &reg, 3, Property::Blocker));
}

// ═════════════════ end to end: the restriction the player actually feels ═════════════════

/// The immunity EX2-007 and BT19-101 print, WITHOUT the self-restriction each pairs it with — both
/// shipped holders forbid their own attack (EX2-007) or their own suspend (BT19-101), which masks
/// the player-visible consequence of the fix. This fixture isolates it.
static IMMUNE_ATTACKER: CardDef = CardDef {
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::DpAndKeyword(|_| {
            vec![Modifier::Immune(Immunity::OpponentAllEffects)]
        }),
    }],
    ..dgm("S400-IMM-ATK", 6000)
};

fn attack_board() -> (Registry, Game) {
    let reg = Registry::new(vec![
        &crate::cards::card_bt5_032::CARD,
        &IMMUNE_ATTACKER,
        &PLAIN,
    ]);
    let mut g = board();
    g.players[0].battle.push(inst(1, &["S400-IMM-ATK"]));
    g.players[0].battle.push(inst(2, &["S400-PLAIN"]));
    g.players[1].battle.push(inst(50, &["BT5-032"]));
    (reg, g)
}

fn can_attack_player(g: &Game, reg: &Registry, iid: Iid) -> bool {
    crate::legal_actions(g, reg)
        .expect("board query settles")
        .iter()
        .any(|a| {
            matches!(
                a,
                Action::Attack {
                    attacker,
                    target: crate::AttackTargetData::Player
                } if *attacker == iid
            )
        })
}

/// BARRED direction, read through the public action projection: Hexeblaumon's "can't attack" no
/// longer reaches the immune Digimon, so the player is offered the attack.
#[test]
fn the_immune_digimon_can_still_declare_an_attack() {
    let (reg, g) = attack_board();
    assert!(
        can_attack_player(&g, &reg, 1),
        "an opponent persistent can't restrict a Digimon it doesn't affect"
    );
}

/// MUST-KEEP-WORKING direction, same board: the non-immune neighbour is still barred.
#[test]
fn the_non_immune_neighbour_still_cannot_declare_an_attack() {
    let (reg, g) = attack_board();
    assert!(
        !can_attack_player(&g, &reg, 2),
        "BT5-032 still stops a Digimon with no digivolution cards from attacking"
    );
}

// ═══════════ the over-correction gatekeeper: what the immunity does NOT bar ═══════════
//
// Three classes of effect are outside "isn't affected by your opponent's effects":
//   * PLAYER-subject — Q2320 (BT13-077): "'your opponent attacks with the chosen Digimon' …
//     affects a PLAYER, therefore your opponent must attack with the chosen Digimon if it can";
//   * TIMING/flow changes — Q2628 (BT16-032): "'End the attack' effects are effects that CHANGE
//     THE TIMING, they don't affect an attacking Digimon";
//   * effects on their own HOLDER — Q3278 (EX2-007): "'can also attack unsuspended Digimon' … only
//     affects the Digimon that has it".
//
// None of the three can enter this gate, and the reason is structural rather than a special case:
// the gate silences `Modifier`s, and a `Modifier` in `collect_modifiers(iid)` is by construction a
// per-instance fact about `iid`. A player obligation is computed elsewhere (＜Collision＞ half (b)
// is `has_keyword(attacker, Collision) && !blockers.is_empty()` inside `Sim::run_attack`), a timing
// change is an op with no target (`Op::EndTheAttack` just sets `AttackState::ended`), and a
// holder-only effect lands on the holder, i.e. `friendly`, which `granted_by_opponent` refuses
// before any immunity is read. The tests below pin all three.

// §16-30 (`docs/rules/comprehensive-rules-ja.txt`): "While this Digimon is attacking, all the opponent's Digimon
// gain `<Blocker>` and the opponent is forced to block whenever possible during block timing.
// **'Gain `<Blocker>`' affects Digimon; 'forced to block' affects the opponent player.**" The rule
// text splits the halves itself, so the three rows below are the whole matrix:
//
//   immune, no ＜Blocker＞ of its own → does NOT gain it (half (a) is barred) → not "able"
//   immune, ＜Blocker＞ PRINTED or granted by its OWN side → still force-blocked (half (b) is not
//     barred, and its ＜Blocker＞ never came from the opponent)
//   not immune → gains it and is force-blocked as normal

/// An immune Digimon that prints ＜Blocker＞ itself — the over-correction discriminator.
static IMMUNE_BLOCKER: CardDef = CardDef {
    properties: &[Property::Blocker],
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::DpAndKeyword(|_| {
            vec![Modifier::Immune(Immunity::OpponentAllEffects)]
        }),
    }],
    ..dgm("S400-IMM-BLK", 5000)
};

/// p0 attacks with BT16-032 Sheepmon (printed ＜Collision＞). p1 fields one immune Digimon with no
/// ＜Blocker＞ of its own (EX2-007), one immune Digimon that PRINTS ＜Blocker＞, and one ordinary one.
fn collision_board() -> (Registry, Game) {
    let reg = Registry::new(vec![
        &crate::cards::card_bt16_032::CARD,
        &crate::cards::card_ex2_007::CARD,
        &IMMUNE_BLOCKER,
        &PLAIN,
    ]);
    let mut g = board();
    g.players[0].battle.push(inst(1, &["BT16-032"]));
    g.players[1].battle.push(inst(10, &["EX2-007"])); // immune, no ＜Blocker＞ of its own
    g.players[1].battle.push(inst(11, &["S400-IMM-BLK"])); // immune, PRINTS ＜Blocker＞
    g.players[1].battle.push(inst(12, &["S400-PLAIN"])); // ordinary
    g.players[1].security = vec!["BT16-032".into(), "BT16-032".into()];
    (reg, g)
}

/// Row 1 — BARRED: the immune Digimon with no ＜Blocker＞ of its own does not gain §16-30's, so it
/// is not "able" and never enters the forced-block candidates.
/// Row 2 — NOT BARRED (the over-correction gatekeeper): the immune Digimon whose ＜Blocker＞ is
/// PRINTED is still forced to block. Its ＜Blocker＞ did not come from the opponent, and the
/// obligation itself is player-subject.
/// Row 3 — the ordinary Digimon is offered as always.
#[test]
fn collisions_forced_block_covers_exactly_the_able_blockers() {
    let (reg, g) = collision_board();
    let mut e = Engine::new(g, &reg);
    let r = e.act(Action::Attack {
        attacker: 1,
        target: crate::AttackTargetData::Player,
    });
    assert_eq!(
        r,
        StepResult::AwaitDecision,
        "the §12 block decision must still be offered"
    );
    let d = e.decision().expect("block pick");
    match d.kind.selection_kind() {
        DecisionKind::ChooseDigimon { options, min, .. } => {
            assert!(
                !options.contains(&10),
                "row 1: an immune Digimon doesn't GAIN ＜Blocker＞, so it isn't able: {options:?}"
            );
            assert!(
                options.contains(&11),
                "row 2: an immune Digimon with its OWN printed ＜Blocker＞ is still forced: {options:?}"
            );
            assert!(
                options.contains(&12),
                "row 3: the ordinary Digimon gains ＜Blocker＞ as always: {options:?}"
            );
            assert_eq!(
                *min, 1,
                "§16-30 half (b) still forces the block — it affects a PLAYER, not a Digimon"
            );
        }
        other => panic!("expected the block ChooseDigimon, got {other:?}"),
    }
}

/// The same three rows read directly off the keyword query on a hand-built mid-attack board, so a
/// regression shows up as a keyword fact rather than only as a decision shape.
#[test]
fn collisions_blocker_grant_is_barred_only_where_it_is_the_opponents_grant() {
    let (reg, mut g) = collision_board();
    g.current_attack = Some(crate::AttackStateData {
        attack_id: 1,
        attacker: 1,
        target: crate::AttackTargetData::Player,
        attacker_card: None,
        target_card: None,
        declared_target: Some(crate::AttackTargetData::Player),
        declared_target_card: None,
        ended: false,
        piercing_pending: false,
        by_execute: false,
    });
    assert!(
        !crate::has_keyword(&g, &reg, 10, Property::Blocker),
        "row 1: §16-30's grant is the opponent's effect landing on an immune Digimon"
    );
    assert!(
        crate::has_keyword(&g, &reg, 11, Property::Blocker),
        "row 2: a PRINTED ＜Blocker＞ is nobody's grant, so no immunity touches it"
    );
    assert!(
        crate::has_keyword(&g, &reg, 12, Property::Blocker),
        "row 3: an ordinary defender gains it"
    );
}

/// TIMING-subject (Q2628). No opponent-scoped persistent expresses a timing change — a `Modifier`
/// cannot — so the nearest reachable path is the op itself: a defender's `[When Opponent Attacks]`
/// reactor ending the attack of a Digimon that "isn't affected by your opponent's effects". The
/// attack ends, so the player's security is never checked.
static IMMUNE_ATTACKER_BODY: CardDef = CardDef {
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::DpAndKeyword(|_| {
            vec![Modifier::Immune(Immunity::OpponentAllEffects)]
        }),
    }],
    ..dgm("S400-IMM-BODY", 5000)
};

static ATTACK_ENDER: CardDef = CardDef {
    effects: &[Effect::new(
        When::WhenOpponentAttacks,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |_| {
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::EndTheAttack,
                ]))
            },
        },
    )],
    ..dgm("S400-ENDER", 9000)
};

/// p1 is the turn player (memory on p1's side, or §16-16 ends the turn before the attack lands).
fn end_the_attack_board(with_ender: bool) -> (Registry, Game) {
    let reg = Registry::new(vec![&IMMUNE_ATTACKER_BODY, &ATTACK_ENDER, &PLAIN]);
    let mut g = Game::new();
    g.turn = 1;
    g.phase = Phase::Main;
    g.turn_count = 4;
    g.memory = -3;
    g.next_iid = 100;
    g.players[0].battle.push(inst(
        1,
        &[if with_ender {
            "S400-ENDER"
        } else {
            "S400-PLAIN"
        }],
    ));
    g.players[0].security = vec!["S400-PLAIN".into(), "S400-PLAIN".into()];
    g.players[1].battle.push(inst(10, &["S400-IMM-BODY"]));
    (reg, g)
}

#[test]
fn a_timing_change_still_ends_an_immune_digimons_attack() {
    let (reg, g) = end_the_attack_board(true);
    let mut e = Engine::new(g, &reg);
    let r = e.act(Action::Attack {
        attacker: 10,
        target: crate::AttackTargetData::Player,
    });
    assert_eq!(r, StepResult::Idle, "no decision is pending");
    assert_eq!(
        e.committed().players[0].security.len(),
        2,
        "Q2628: 'end the attack' changes the timing, so immunity doesn't stop it"
    );
}

/// MUST-KEEP-WORKING control: without the ender the same immune attacker checks security, so the
/// test above is not passing because the attack never happened.
#[test]
fn without_the_ender_the_immune_digimons_attack_checks_security() {
    let (reg, g) = end_the_attack_board(false);
    let mut e = Engine::new(g, &reg);
    let r = e.act(Action::Attack {
        attacker: 10,
        target: crate::AttackTargetData::Player,
    });
    assert_eq!(r, StepResult::Idle, "no decision is pending");
    assert_eq!(
        e.committed().players[0].security.len(),
        1,
        "the attack resolved and checked 1 security card"
    );
}
