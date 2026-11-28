//! (l3 H6 + H6a + H7) — the DP-reduction family, asked at the READ, not only at the op.
//!
//! H6  a PERSISTENT board grant pushing a negative `Modifier::Dp` now passes the same immunity
//!     question the one-shot `Op::ModifyDp` has always passed. Evidence pair: BT16-101 Rapidmon
//!     (X Antibody)'s `[All Turns]` "all of your opponent's suspended Digimon get -4000 DP"
//!     against EX1-073 Machinedramon's `[All Turns]` "this Digimon's DP can't be reduced" and
//!     BT10-068 Gankoomon (X Antibody)'s scoped grant (Q1990's own precedent card).
//! Attribution uses the effect controller, including cross-side granted effects.
//! H7  a persistent immunity window that OPENS silences a reduction that landed outside it.
//!     Evidence pair: BT6-053 Eldradimon's `[Opponent's Turn]` "your opponent's effects can't
//!     reduce this Digimon's DP" against BT13-099 Spencer Damon's -1000 `Duration::UntilNextTurn`.
//!
//! Every immunity assertion is BIDIRECTIONAL: the barred direction and the direction that must
//! keep working are separate tests, so disabling the criterion reddens exactly one of each pair.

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

fn suspended(iid: Iid, stack: &[&str]) -> Instance {
    let mut i = inst(iid, stack);
    i.suspended = true;
    i
}

/// A board on p0's turn. `next_iid` is set so anything the engine creates cannot collide with the
/// hand-placed instances.
fn board() -> Game {
    let mut g = Game::new();
    g.turn = 0;
    g.phase = Phase::Main;
    g.turn_count = 1;
    g.memory = 5;
    g.next_iid = 100;
    g
}

fn src(number: &'static str) -> Option<crate::sim::EffectSource<'static>> {
    Some(crate::sim::EffectSource::effect(
        number,
        crate::sim::BoxIdx::Effect(0),
    ))
}

/// Run one op as `controller`'s effect, exactly the way the engine would.
fn run_op(g: &mut Game, reg: &Registry, op: Op, number: &'static str, controller: Pid) {
    let mut sim = crate::sim::Sim::new(g, reg, &[]);
    sim.apply_op(op, src(number), controller, 0).expect("op");
}

// ═══════════════════════ H6 — the persistent scan's negative DP ═══════════════════════

/// The real evidence board: p1's BT16-101 Rapidmon (X Antibody) with BT9-109 [X Antibody] among its
/// digivolution cards, reducing p0's SUSPENDED Digimon by 4000. `p0_extra` is appended to p0's
/// battle area so each test can pick who is standing there.
fn rapidmon_board(p0: Vec<Instance>) -> Game {
    let mut g = board();
    g.players[0].battle = p0;
    g.players[1].battle.push(inst(50, &["BT9-109", "BT16-101"]));
    g
}

fn rapidmon_registry(extra: &[&'static CardDef]) -> Registry {
    let mut cards: Vec<&'static CardDef> = vec![
        &crate::cards::card_bt16_101::CARD,
        &crate::cards::card_bt9_109::CARD,
        &crate::cards::card_ex1_073::CARD,
    ];
    cards.extend_from_slice(extra);
    Registry::new(cards)
}

static H6_PLAIN: CardDef = dgm("S397-PLAIN", 9000);

/// H6, the direction that must KEEP WORKING: Rapidmon's persistent -4000 still lands on a suspended
/// opponent Digimon with no immunity. Without this, the "blocked" test below could pass because the
/// source never contributed at all.
#[test]
fn h6_persistent_reduction_applies_to_a_non_immune_suspended_digimon() {
    let reg = rapidmon_registry(&[&H6_PLAIN]);
    let g = rapidmon_board(vec![suspended(1, &["S397-PLAIN"])]);
    assert_eq!(
        crate::effective_dp(&g, &reg, 1),
        5000,
        "9000 - 4000: BT16-101's [All Turns] persistent reduces a suspended opponent Digimon"
    );
}

/// H6, the BARRED direction: EX1-073 Machinedramon prints "[All Turns] This Digimon's DP can't be
/// reduced" as a `Scope::This` persistent `Immunity::DpReduction`. the persistent
/// contributions sat in front of the read-time gate, so the -4000 applied anyway.
#[test]
fn h6_persistent_reduction_barred_by_machinedramons_unscoped_immunity() {
    let reg = rapidmon_registry(&[&H6_PLAIN]);
    let g = rapidmon_board(vec![
        suspended(1, &["EX1-073"]),
        suspended(2, &["S397-PLAIN"]),
    ]);
    assert_eq!(
        crate::effective_dp(&g, &reg, 1),
        11000,
        "EX1-073's DP can't be reduced — BT16-101's persistent -4000 is barred"
    );
    // Same board, same source, same turn: the neighbour without the immunity still takes it, so the
    // assertion above is about the immunity and not about the source having gone quiet.
    assert_eq!(
        crate::effective_dp(&g, &reg, 2),
        5000,
        "the neighbour without the immunity still takes the -4000"
    );
}

/// H6 with Q1990's own precedent card: BT10-068 Gankoomon (X Antibody) grants
/// `DpReductionByOpponentEffects` ("your opponent's effects can't … reduce their DP"). The grant is
/// a timed buff, but what it has to bar here is a PERSISTENT reduction, which no restore can drop.
#[test]
fn h6_persistent_reduction_barred_by_gankoomons_scoped_grant() {
    let reg = rapidmon_registry(&[&H6_PLAIN]);
    let mut g = rapidmon_board(vec![suspended(1, &["S397-PLAIN"])]);
    assert_eq!(
        crate::effective_dp(&g, &reg, 1),
        5000,
        "reduced before the grant"
    );
    run_op(
        &mut g,
        &reg,
        crate::OpData::GrantImmunity {
            targets: vec![1],
            immunity: Immunity::DpReductionByOpponentEffects,
            duration: crate::DurationData::UntilNextTurn,
        },
        "BT10-068",
        0,
    );
    assert_eq!(
        crate::effective_dp(&g, &reg, 1),
        9000,
        "BT10-068's scoped grant bars the opponent's PERSISTENT -4000 too, not just one-shot ops"
    );
}

/// A p0-side persistent handing p0's own Digimon -2000 — the complement the pool has no printed
/// card for (both shipped negative persistents point at the opponent).
static H6_OWN_SIDE_REDUCER: CardDef = CardDef {
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::YourOther,
        turn: TurnScope::Always,
        apply: PersistentApply::DpAndKeyword(|_| vec![Modifier::Dp(-2000)]),
    }],
    ..dgm("S397-OWNRED", 3000)
};

/// H6 scoping, the direction that must KEEP WORKING: `DpReductionByOpponentEffects` prohibits the
/// OPPONENT's effects only, so an own-side persistent reduction still applies. Widening the gate to
/// "any negative persistent DP" would break exactly this.
#[test]
fn h6_scoped_immunity_does_not_bar_an_own_side_persistent_reduction() {
    let reg = Registry::new(vec![&H6_PLAIN, &H6_OWN_SIDE_REDUCER]);
    let mut g = board();
    g.players[0].battle.push(inst(1, &["S397-PLAIN"]));
    g.players[0].battle.push(inst(2, &["S397-OWNRED"]));
    run_op(
        &mut g,
        &reg,
        crate::OpData::GrantImmunity {
            targets: vec![1],
            immunity: Immunity::DpReductionByOpponentEffects,
            duration: crate::DurationData::UntilNextTurn,
        },
        "BT10-068",
        0,
    );
    assert_eq!(
        crate::effective_dp(&g, &reg, 1),
        7000,
        "9000 - 2000: an OWN-side persistent reduction is not prohibited by the scoped immunity"
    );
}

/// One persistent entry, two payloads: -3000 DP and ＜Blocker＞ from the opponent's card.
static H6_MIXED_PAYLOAD: CardDef = CardDef {
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::OpponentInstanceMatching(|_, _| true),
        turn: TurnScope::Always,
        apply: PersistentApply::DpAndKeyword(|_| {
            vec![
                Modifier::Dp(-3000),
                Modifier::Dp(1000),
                Modifier::Keyword(Property::Blocker),
                Modifier::AddColor(Color::Blue),
            ]
        }),
    }],
    ..dgm("S397-MIXED", 3000)
};

/// H6 cross-cutting guard: the persistent scan also produces keywords and colours. The printed
/// prohibition bars the DP REDUCTION, not the effect — only the negative `Modifier::Dp` is silenced.
#[test]
fn h6_only_the_negative_dp_of_a_mixed_persistent_entry_is_silenced() {
    let reg = Registry::new(vec![
        &H6_PLAIN,
        &H6_MIXED_PAYLOAD,
        &crate::cards::card_ex1_073::CARD,
    ]);
    let mut g = board();
    g.players[0].battle.push(inst(1, &["EX1-073"]));
    g.players[1].battle.push(inst(2, &["S397-MIXED"]));
    assert_eq!(
        crate::effective_dp(&g, &reg, 1),
        12000,
        "11000 + 1000: the -3000 is barred, the +1000 from the SAME entry is not"
    );
    assert!(
        crate::has_keyword(&g, &reg, 1, Property::Blocker),
        "the SAME entry's ＜Blocker＞ grant is untouched — the DP prohibition is not a blanket one"
    );
    assert!(
        crate::effective_colors(&g, &reg, 1).contains(&Color::Blue),
        "the SAME entry's colour grant is untouched"
    );
}

/// A p1-side persistent handing the opponent +2000.
static H6_POSITIVE: CardDef = CardDef {
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::OpponentInstanceMatching(|_, _| true),
        turn: TurnScope::Always,
        apply: PersistentApply::DpAndKeyword(|_| vec![Modifier::Dp(2000)]),
    }],
    ..dgm("S397-POS", 3000)
};

/// H6, the direction that must KEEP WORKING: "DP can't be REDUCED" says nothing about a DP gain, so
/// a positive persistent contribution from the same opponent still lands.
#[test]
fn h6_dp_immunity_does_not_bar_a_positive_persistent_contribution() {
    let reg = Registry::new(vec![&H6_POSITIVE, &crate::cards::card_ex1_073::CARD]);
    let mut g = board();
    g.players[0].battle.push(inst(1, &["EX1-073"]));
    g.players[1].battle.push(inst(2, &["S397-POS"]));
    assert_eq!(
        crate::effective_dp(&g, &reg, 1),
        13000,
        "11000 + 2000: the immunity bars reductions only"
    );
}

// ═══════════════════ H7 — a persistent immunity window that OPENS ═══════════════════

/// The real evidence board: p0's BT6-053 Eldradimon (`[Opponent's Turn]` "your opponent's effects
/// can't reduce this Digimon's DP") and p1's BT13-099 Spencer Damon. Returns the game with Spencer's
/// -1000 already applied through the engine's own `Op::ModifyDp` — landed on p0's turn, when
/// Eldradimon's window is SHUT, exactly as the l3 H7 note describes (a yellow Digimon blocks, so it
/// suspends on the opponent's turn = p0's turn).
fn eldradimon_board() -> (Game, Registry) {
    let reg = Registry::new(vec![
        &crate::cards::card_bt6_053::CARD,
        &crate::cards::card_bt13_099::CARD,
    ]);
    let mut g = board();
    g.players[0].battle.push(inst(1, &["BT6-053"]));
    g.players[1].battle.push(inst(2, &["BT13-099"]));
    run_op(
        &mut g,
        &reg,
        crate::OpData::ModifyDp {
            iid: 1,
            delta: -1000,
            duration: crate::DurationData::UntilNextTurn,
        },
        "BT13-099",
        1,
    );
    (g, reg)
}

/// H7, the direction that must KEEP WORKING: while the `[Opponent's Turn]` window is SHUT (it is
/// Eldradimon's controller's own turn) the reduction applies normally.
#[test]
fn h7_reduction_applies_while_the_persistent_window_is_shut() {
    let (g, reg) = eldradimon_board();
    assert_eq!(
        g.turn, 0,
        "p0's turn — BT6-053's [Opponent's Turn] box is inactive"
    );
    assert_eq!(
        crate::effective_dp(&g, &reg, 1),
        11000,
        "12000 - 1000: BT13-099's reduction lands and applies outside the window"
    );
}

/// H7, the BARRED direction: the turn passes, the `[Opponent's Turn]` window OPENS, and the buff —
/// still live, `Duration::UntilNextTurn` against its p1 controller — goes dormant. Q1990's restore
/// cannot reach this: there is no grant moment, the window simply opened.
#[test]
fn h7_reduction_goes_dormant_when_the_persistent_window_opens() {
    let (mut g, reg) = eldradimon_board();
    g.turn = 1;
    g.turn_count = 2;
    // The buff is still on the instance — §15-15-5 dormancy is a read, not a removal (Q6276: it
    // starts applying again the moment the immunity lapses).
    assert!(
        g.players[0].battle[0]
            .buffs
            .iter()
            .any(|b| matches!(b.kind, BuffKind::Dp(-1000))),
        "the reduction buff is still present — it is silenced, not deleted"
    );
    assert_eq!(
        crate::effective_dp(&g, &reg, 1),
        12000,
        "inside the [Opponent's Turn] window the opponent's reduction contributes nothing"
    );
}

/// H7 display half: a reduction the board no longer applies cannot be the answer to
/// "why did my Digimon die". Both directions in one test — shut window names BT13-099, open window
/// names nobody.
#[test]
fn h7_dormant_reduction_is_not_blamed_for_the_death() {
    let (mut g, reg) = eldradimon_board();
    assert_eq!(
        crate::state::dp_reducers(&g, &reg, 1),
        vec!["BT13-099".to_string()],
        "window shut: the reduction is live and is the cause on display"
    );
    g.turn = 1;
    assert!(
        crate::state::dp_reducers(&g, &reg, 1).is_empty(),
        "window open: a barred reduction is not a cause"
    );
}

static H7_OWN_SOURCE: CardDef = dgm("S397-OWNSRC", 3000);

/// H7 scoping, the direction that must KEEP WORKING: BT6-053 prints "your OPPONENT's effects", so a
/// reduction from the holder's OWN side keeps applying inside the window.
#[test]
fn h7_own_side_reduction_still_applies_inside_the_window() {
    let reg = Registry::new(vec![&crate::cards::card_bt6_053::CARD, &H7_OWN_SOURCE]);
    let mut g = board();
    g.players[0].battle.push(inst(1, &["BT6-053"]));
    g.players[0].battle.push(inst(2, &["S397-OWNSRC"]));
    run_op(
        &mut g,
        &reg,
        crate::OpData::ModifyDp {
            iid: 1,
            delta: -1000,
            duration: crate::DurationData::UntilNextTurn,
        },
        "S397-OWNSRC",
        0,
    );
    g.turn = 1;
    assert_eq!(
        crate::effective_dp(&g, &reg, 1),
        11000,
        "an own-side reduction is not prohibited by the opponent-scoped window"
    );
}

// ═══════════ H6a — the Q1990 restore's two reads on a cross-side GRANTED box ═══════════

static H6A_TARGET: CardDef = dgm("S397-H6AT", 9000);

fn prov(granter: Pid) -> EffectProvenance {
    EffectProvenance {
        source_iid: None,
        granter,
        source_types: EffectTypeSet::of(EffectType::Digimon),
    }
}

/// Two reductions distinguish the effect controller from the displayed source owner.
fn h6a_board(granter: Pid, source_owner: Pid) -> Game {
    let mut g = board();
    let mut i = inst(1, &["S397-H6AT"]);
    i.buffs.push(Buff::from_effect(
        BuffKind::Dp(-2000),
        crate::DurationData::ThisTurn,
        Some(prov(granter)),
    ));
    i.buffs.push(Buff::from_effect(
        BuffKind::Dp(-1000),
        crate::DurationData::ThisTurn,
        Some(prov(1)),
    ));
    g.players[0].battle.push(i);
    for (source, source_owner, delta, granter) in [
        ("S397-DONOR", source_owner, -2000, granter),
        ("S397-OPP", 1, -1000, 1),
    ] {
        g.dp_attribution.push(DpAttribution {
            granted: false,
            effect_ref: None,
            iid: 1,
            source: source.to_string(),
            invoked_from: None,
            source_owner,
            delta,
            expires: crate::DurationData::ThisTurn,
            when: Some(When::Main),
            inherited: false,
            link: false,
            by_effect: Some(prov(granter)),
        });
    }
    g
}

fn h6a_grant_scoped_immunity(g: &mut Game, reg: &Registry) {
    run_op(
        g,
        reg,
        crate::OpData::GrantImmunity {
            targets: vec![1],
            immunity: Immunity::DpReductionByOpponentEffects,
            duration: crate::DurationData::UntilNextTurn,
        },
        "BT10-068",
        0,
    );
}

fn h6a_registry() -> Registry {
    Registry::new(vec![&H6A_TARGET, &crate::cards::card_bt10_068::CARD])
}

fn negative_buffs(g: &Game) -> Vec<i32> {
    g.players[0].battle[0]
        .buffs
        .iter()
        .filter_map(|b| match b.kind {
            BuffKind::Dp(d) if d < 0 => Some(d),
            _ => None,
        })
        .collect()
}

fn negative_attributions(g: &Game) -> Vec<&str> {
    g.dp_attribution
        .iter()
        .filter(|a| a.delta < 0)
        .map(|a| a.source.as_str())
        .collect()
}

/// Attribution follows the effect controller even when its displayed donor is on the other side.
#[test]
fn h6a_cross_side_granted_reduction_suppresses_buff_and_attribution_together() {
    let reg = h6a_registry();
    let mut g = h6a_board(1, 0);
    h6a_grant_scoped_immunity(&mut g, &reg);
    assert_eq!(negative_buffs(&g), vec![-2000, -1000]);
    assert_eq!(negative_attributions(&g).len(), 2);
    assert_eq!(crate::effective_dp(&g, &reg, 1), 9000);
}

/// Opponent-only protection leaves the holder's own reduction effective.
#[test]
fn h6a_own_side_granted_reduction_keeps_buff_and_attribution_together() {
    let reg = h6a_registry();
    let mut g = h6a_board(0, 1);
    h6a_grant_scoped_immunity(&mut g, &reg);
    assert_eq!(negative_buffs(&g), vec![-2000, -1000]);
    assert_eq!(negative_attributions(&g).len(), 2);
    assert_eq!(crate::effective_dp(&g, &reg, 1), 7000);
}
