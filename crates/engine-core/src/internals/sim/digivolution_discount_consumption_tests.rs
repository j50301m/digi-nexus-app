//! A declarative digivolve-cost reduction reaches EVERY paid digivolve path.
//!
//! The reductions used to be applied only where the standard §8-1 line was priced, so an
//! effect-driven digivolve (`Op::DigivolveFrom{Hand,Trash,UnderTamer}`, DNA, burst, app fusion,
//! from-security, the paid arm of ＜Blast Digivolve＞) silently charged full price. Q5586 rules
//! directly on the from-hand case: BT24-016's fixed "cost 3" combined with BT23-005's own −1 is
//! **2**, not 3.
//!
//! Every test here compares two runs that differ ONLY in whether the source carries the reduction
//! box. Asserting an absolute memory figure would pass against a build that broke pricing outright;
//! asserting the DIFFERENCE is what pins the reduction itself.

use crate::*;

const fn dgm(number: &'static str, level: u8) -> CardDef {
    CardDef {
        number,
        name: number,
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(level),
        dp: CardNumber::new(1000 * level as i32),
        play_cost: CardNumber::new(level as i32),
        ..CardDef::EMPTY
    }
}

/// The digivolve SOURCE, with the "[Your Turn] reduce the digivolution cost by 2" box (ST10-04's
/// shape). `applies: |_| true` keeps the predicate out of what these tests measure.
static SRC_WITH_MOD: CardDef = CardDef {
    digivolve_cost_mods: &[DigivolveCostMod {
        subject: DigivolveCostSubject::Digimon,
        origin: None,
        active_at: ActiveAt::Top,
        turn: TurnScope::YourTurn,
        delta: 2,
        applies: |_| true,
    }],
    ..dgm("S365-SRC-MOD", 3)
};

/// The control: identical, minus the reduction box.
static SRC_PLAIN: CardDef = dgm("S365-SRC-PLAIN", 3);

static TARGET: CardDef = CardDef {
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
        level: Some(3),
        cost: 4,
        ..DigivolveReq::EMPTY
    }],
    ..dgm("S365-TGT", 4)
};

fn inst(iid: Iid, cards: &[&str]) -> Instance {
    Instance {
        iid,
        stack: cards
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

/// Run `ops` with `source` in player 0's battle area and `TARGET` as their only hand card, and
/// return the memory marker afterwards. `start` is the memory the player begins with: it is a
/// parameter rather than a constant because `clamp_memory` bounds the marker at ±10, so a test
/// starting at 10 cannot tell a cost of 0 apart from a NEGATIVE cost — both land back on 10.
fn memory_after_from(start: i32, source: &'static CardDef, ops: Vec<Op>) -> i32 {
    let reg = Registry::new(vec![source, &TARGET]);
    let mut g = Game::new();
    g.turn = 0;
    g.phase = Phase::Main;
    g.turn_count = 2;
    g.memory = start;
    g.next_iid = 50;
    g.players[0].battle.push(inst(1, &[source.number]));
    g.players[0].hand = vec![(TARGET.number.to_string()).into()];
    let mut sim = crate::sim::Sim::new(&mut g, &reg, &[]);
    sim.apply_sequence(ops, None, 0, 0).expect("no pause");
    g.memory
}

fn memory_after(source: &'static CardDef, ops: Vec<Op>) -> i32 {
    memory_after_from(10, source, ops)
}

/// How much cheaper the digivolution got because the source carried the reduction box.
fn discount_from_mod(ops: impl Fn() -> Vec<Op>) -> i32 {
    (memory_after(&SRC_WITH_MOD, ops()) - memory_after(&SRC_PLAIN, ops())).abs()
}

// ─────────────────────────────────────────────────────────────────────────────
// M5 (ST20-07 Tentomon): "your opponent can't reduce digivolution costs". The lock was written
// against the standard §8-1 line and had tests only there, so widening the reductions to ten more
// executors widened what the lock has to deny — the "擴張既有路徑沒重套規則" shape exactly. The
// asymmetry it guards is deliberate and neither half survives a plain reading: under the lock the
// flat ＜Delay＞ one-shot is still SPENT (the trigger happened; the lock denied the discount, it did
// not un-happen the trigger) while the conditional one is NOT (its match gate is never consulted).
// ─────────────────────────────────────────────────────────────────────────────

/// The M5 lock carrier, on the side of whoever wants to deny the OTHER player's reductions.
static LOCKER: CardDef = CardDef {
    rules: &[RuleEffect {
        active_at: ActiveAt::Top,
        turn: TurnScope::Always,
        lock: RuleLock::OpponentDigivolveCostReduction,
        condition: RuleEffect::UNCONDITIONAL,
    }],
    ..dgm("S365-LOCK", 3)
};

/// (memory afterwards, flat one-shot left, conditional one-shot left) for a from-hand digivolve
/// with the reduction box, `delay` pending, a matching conditional pending, and — when `locked` —
/// an M5 carrier on the OPPONENT's board.
fn from_hand_under_lock(locked: bool) -> (i32, i32, bool) {
    let reg = Registry::new(vec![&SRC_WITH_MOD, &TARGET, &LOCKER]);
    let mut g = base_game();
    g.next_digivolve_discount = 1;
    g.next_digivolve_discount_cond = Some(cond(1));
    g.players[0].battle.push(inst(1, &[SRC_WITH_MOD.number]));
    if locked {
        g.players[1].battle.push(inst(2, &[LOCKER.number]));
    }
    g.players[0].hand = vec![(TARGET.number.to_string()).into()];
    let mut sim = crate::sim::Sim::new(&mut g, &reg, &[]);
    sim.apply_sequence(from_hand_op(4), None, 0, 0)
        .expect("no pause");
    (
        g.memory,
        g.next_digivolve_discount,
        g.next_digivolve_discount_cond.is_some(),
    )
}

#[test]
fn the_m5_lock_denies_every_reduction_on_a_widened_path() {
    // Unlocked: 4 − 2 (the box) − 1 (＜Delay＞) − 1 (conditional) = 0. Locked: the full 4.
    let (unlocked, _, _) = from_hand_under_lock(false);
    let (under_lock, _, _) = from_hand_under_lock(true);
    assert_eq!(
        base_game().memory - unlocked,
        0,
        "unlocked, the three reductions cover the whole cost"
    );
    assert_eq!(
        base_game().memory - under_lock,
        4,
        "M5: an effect-driven digivolve pays full price too, not just the §8-1 line"
    );
}

#[test]
fn the_m5_lock_spends_the_flat_one_shot_but_not_the_conditional_one() {
    let (_, flat_left, cond_left) = from_hand_under_lock(true);
    assert_eq!(flat_left, 0, "the ＜Delay＞ trigger fired and is spent");
    assert!(
        cond_left,
        "the conditional one's match gate was never consulted, so it still waits"
    );
}

// ─────────────────────────────────────────────────────────────────────────────
// The Q5586 shape: an effect-driven digivolve at a FIXED cost the effect names.
// ─────────────────────────────────────────────────────────────────────────────

#[test]
fn declarative_reduction_reaches_an_effect_driven_from_hand_digivolve() {
    // Q5586 (BT24-016 × BT23-005): "cost 3" combined with the source's own −1 is 2. Same shape
    // here with cost 4 and −2. this path never consulted `digivolve_cost_mods`,
    // so both runs paid 4 and this difference was 0.
    let d = discount_from_mod(|| {
        vec![crate::OpData::EffectDigivolveFromHand {
            target: 1,
            hand_index: 0,
            payment: Payment::Specified(4),
            controller: 0,
            requirements: RequirementMode::IGNORE_ALL,
            lines: LineScope::PrintedRequirements,
            line_cost_cap: None,
        }]
    });
    assert_eq!(
        d, 2,
        "the source's own -2 must price an Op::EffectDigivolveFromHand, not just the standard §8-1 line"
    );
}

#[test]
fn declarative_reduction_floors_the_effect_driven_cost_at_zero() {
    // §1-3-9: a reduction bigger than the fixed cost pays 0, never negative. With cost 1 and a -2
    // box, only 1 memory of discount is available — proving the floor lives inside the shared
    // pricing answer rather than at each executor.
    //
    // Starting at 3, not the usual 10, and that is the whole test: `pay_cost` runs the result
    // through `clamp_memory` (±10), so from 10 an unfloored cost of -1 GAINS a memory back up to
    // 11 and clamps to 10 — the same number the floored version produces. This test read as
    // passing while the floor was removed until the start moved off the ceiling.
    let ops = || {
        vec![crate::OpData::EffectDigivolveFromHand {
            target: 1,
            hand_index: 0,
            payment: Payment::Specified(1),
            controller: 0,
            requirements: RequirementMode::IGNORE_ALL,
            lines: LineScope::PrintedRequirements,
            line_cost_cap: None,
        }]
    };
    let with_mod = memory_after_from(3, &SRC_WITH_MOD, ops());
    let plain = memory_after_from(3, &SRC_PLAIN, ops());
    assert_eq!(
        with_mod, 3,
        "cost 1 minus 2 pays 0, so the marker does not move"
    );
    assert_eq!(plain, 2, "the control pays its full cost of 1");
}

// ─────────────────────────────────────────────────────────────────────────────
// The other paid paths. `Op::EffectDigivolveFromTrash` shares the from-hand shape; DNA is the one that
// had to answer a rules question of its own (below).
// ─────────────────────────────────────────────────────────────────────────────

/// As [`memory_after`], but the digivolve target sits in the TRASH rather than the hand.
fn memory_after_from_trash(source: &'static CardDef, cost: i32) -> i32 {
    let reg = Registry::new(vec![source, &TARGET]);
    let mut g = Game::new();
    g.turn = 0;
    g.phase = Phase::Main;
    g.turn_count = 2;
    g.memory = 10;
    g.next_iid = 50;
    g.players[0].battle.push(inst(1, &[source.number]));
    g.players[0].trash = vec![(TARGET.number.to_string()).into()];
    let mut sim = crate::sim::Sim::new(&mut g, &reg, &[]);
    sim.apply_sequence(
        vec![crate::OpData::EffectDigivolveFromTrash {
            target: 1,
            trash_index: 0,
            payment: Payment::Specified(cost),
            controller: 0,
            requirements: RequirementMode::IGNORE_ALL,
            lines: LineScope::PrintedRequirements,
            line_cost_cap: None,
        }],
        None,
        0,
        0,
    )
    .expect("no pause");
    g.memory
}

#[test]
fn declarative_reduction_reaches_an_effect_driven_from_trash_digivolve() {
    let d =
        (memory_after_from_trash(&SRC_WITH_MOD, 4) - memory_after_from_trash(&SRC_PLAIN, 4)).abs();
    assert_eq!(
        d, 2,
        "the source's own -2 must price an Op::EffectDigivolveFromTrash too"
    );
}

// ─────────────────────────────────────────────────────────────────────────────
// §8-2 DNA: TWO sources are digivolving, so BOTH contribute their own box.
//
// No ruling names this case. The reason to sum is that each material carries its OWN printed
// ability, exactly like several `digivolve_cost_mods` entries down one source's stack, which
// already sum — §8-2-2-5 gives no basis for one material's printed line going quiet because a
// second material is present. The ONE-SHOTS are the half that follows the M3 surcharge
// (Q3379/Q3380/Q3381): one event, one quantity, applied once.
// ─────────────────────────────────────────────────────────────────────────────

static DNA_TARGET: CardDef = CardDef {
    dna: &[DnaReq {
        left: DnaSourceSpec {
            color: Some(Color::Red),
            level: Some(3),
        },
        right: DnaSourceSpec {
            color: Some(Color::Red),
            level: Some(3),
        },
        cost: 6,
    }],
    ..dgm("S365-DNATGT", 4)
};

/// Memory after a DNA digivolve fusing iid 1 and iid 2, each carrying `left` / `right`.
fn memory_after_dna(left: &'static CardDef, right: &'static CardDef) -> i32 {
    let reg = Registry::new(vec![left, right, &DNA_TARGET]);
    let mut g = Game::new();
    g.turn = 0;
    g.phase = Phase::Main;
    g.turn_count = 2;
    g.memory = 10;
    g.next_iid = 50;
    g.players[0].battle.push(inst(1, &[left.number]));
    g.players[0].battle.push(inst(2, &[right.number]));
    g.players[0].hand = vec![(DNA_TARGET.number.to_string()).into()];
    let answers = [Answer::Indices(vec![0, 1])];
    let mut sim = crate::sim::Sim::new(&mut g, &reg, &answers);
    sim.apply_sequence(
        vec![crate::OpData::DnaDigivolve {
            hand_idx: 0,
            sources: [1, 2],
            then: None,
        }],
        None,
        0,
        0,
    )
    .expect("no pause");
    g.memory
}

#[test]
fn dna_digivolve_sums_the_cost_mod_of_both_sources() {
    let none = memory_after_dna(&SRC_PLAIN, &SRC_PLAIN);
    let one = memory_after_dna(&SRC_WITH_MOD, &SRC_PLAIN);
    let both = memory_after_dna(&SRC_WITH_MOD, &SRC_WITH_MOD);
    assert_eq!((one - none).abs(), 2, "one source carrying -2 discounts 2");
    assert_eq!(
        (both - none).abs(),
        4,
        "BOTH sources are digivolving, so both boxes fire — 6 - 2 - 2 = 2"
    );
}

#[test]
fn dna_digivolve_takes_the_cost_mod_from_the_right_source_too() {
    // Guards against a fix that only ever reads `sources[0]`: swapping which side carries the box
    // must not change the price.
    let left_only = memory_after_dna(&SRC_WITH_MOD, &SRC_PLAIN);
    let right_only = memory_after_dna(&SRC_PLAIN, &SRC_WITH_MOD);
    assert_eq!(
        left_only, right_only,
        "the box prices the digivolution from either DNA slot"
    );
}

/// Memory after a from-TRASH DNA digivolve (`Op::DnaDigivolveFromTrash`, BT17-101's `[Trash]`
/// reactor) fusing iid 1 and iid 2. The trash-zone mirror of [`memory_after_dna`].
fn memory_after_dna_from_trash(left: &'static CardDef, right: &'static CardDef) -> i32 {
    let reg = Registry::new(vec![left, right, &DNA_TARGET]);
    let mut g = Game::new();
    g.turn = 0;
    g.phase = Phase::Main;
    g.turn_count = 2;
    g.memory = 10;
    g.next_iid = 50;
    g.players[0].deck = vec![(DNA_TARGET.number.to_string()).into(); 4]; // §8-2-3 draw-1 bonus
    g.players[0].battle.push(inst(1, &[left.number]));
    g.players[0].battle.push(inst(2, &[right.number]));
    g.players[0].trash = vec![(DNA_TARGET.number.to_string()).into()];
    let answers = [Answer::Indices(vec![0, 1])];
    let mut sim = crate::sim::Sim::new(&mut g, &reg, &answers);
    sim.apply_sequence(
        vec![crate::OpData::DnaDigivolveFromTrash {
            trash_idx: 0,
            sources: [1, 2],
        }],
        None,
        0,
        0,
    )
    .expect("no pause");
    g.memory
}

#[test]
fn dna_from_trash_sums_the_cost_mod_of_both_sources() {
    // The eleventh paid path. It is a §8-2 DNA digivolution that differs from `Op::DnaDigivolve`
    // only in WHERE the DNA card sits, so the same "when THIS Digimon would digivolve" boxes fire —
    // there is no reading of §8-2 under which the trash-zone mirror prices differently.
    let none = memory_after_dna_from_trash(&SRC_PLAIN, &SRC_PLAIN);
    let one = memory_after_dna_from_trash(&SRC_WITH_MOD, &SRC_PLAIN);
    let both = memory_after_dna_from_trash(&SRC_WITH_MOD, &SRC_WITH_MOD);
    assert_eq!((one - none).abs(), 2, "one source carrying -2 discounts 2");
    assert_eq!(
        (both - none).abs(),
        4,
        "both sources are digivolving here too — 6 - 2 - 2 = 2"
    );
}

// ─────────────────────────────────────────────────────────────────────────────
// §3-4-7-3 — breeding exclusion, now on EVERY path.
//
// Gated the seven pricing inputs the standard §8-1 line consulted. Widening the
// declarative reductions to ten more executors is exactly the "擴張既有路徑沒重套規則" shape, so
// each widened path needs its own proof that a breeding-area source still takes nothing. Nine
// rulings back the gate (Q3239/Q3246/Q3845/Q3881/Q4521/Q4573/Q4873/Q5215/Q5630); Q979 and Q3259
// add that the one-shot is not even consumed.
// ─────────────────────────────────────────────────────────────────────────────

/// [`memory_after`] with the source placed in `zone` instead of always the battle area.
fn memory_after_in(zone: FieldZone, source: &'static CardDef, ops: Vec<Op>) -> i32 {
    let reg = Registry::new(vec![source, &TARGET]);
    let mut g = Game::new();
    g.turn = 0;
    g.phase = Phase::Main;
    g.turn_count = 2;
    g.memory = 10;
    g.next_iid = 50;
    let holder = match zone {
        FieldZone::Battle => &mut g.players[0].battle,
        FieldZone::Breeding => &mut g.players[0].breeding,
    };
    holder.push(inst(1, &[source.number]));
    g.players[0].hand = vec![(TARGET.number.to_string()).into()];
    let mut sim = crate::sim::Sim::new(&mut g, &reg, &[]);
    sim.apply_sequence(ops, None, 0, 0).expect("no pause");
    g.memory
}

fn from_hand_op(cost: i32) -> Vec<Op> {
    vec![crate::OpData::EffectDigivolveFromHand {
        target: 1,
        hand_index: 0,
        payment: Payment::Specified(cost),
        controller: 0,
        requirements: RequirementMode::IGNORE_ALL,
        lines: LineScope::PrintedRequirements,
        line_cost_cap: None,
    }]
}

#[test]
fn breeding_source_takes_no_cost_mod_on_the_from_hand_path() {
    // The positive half is `declarative_reduction_reaches_an_effect_driven_from_hand_digivolve`
    // above; without it, a gate that simply broke from-hand pricing would pass this test too.
    //
    // WHICH gate this pins: NEITHER on its own. There are two §3-4-7-3 gates and for PRICING they
    // are in series — `Reader::digivolve_price` returns before `for_each_digivolve_cost_mod` is
    // ever reached — so removing either one alone leaves this test GREEN. Measured, not assumed.
    // Do not read that as "one of them is redundant": gate inside
    // `for_each_digivolve_cost_mod` is the only one the attribution passes through (it
    // calls that scan directly), and `digivolve_price`'s also covers the two ONE-SHOTS, which the
    // sibling test below pins. What this test pins is the OUTCOME — a breeding source is charged
    // full price — which is the thing a player would notice.
    let with_mod = memory_after_in(FieldZone::Breeding, &SRC_WITH_MOD, from_hand_op(4));
    let plain = memory_after_in(FieldZone::Breeding, &SRC_PLAIN, from_hand_op(4));
    assert_eq!(
        with_mod, plain,
        "§3-4-7-3: a breeding-area source cannot be affected by its own reduction box"
    );
}

/// A source in the breeding area, with a live flat ＜Delay＞ one-shot on the board.
fn breeding_from_hand_leaves_one_shot(delay: i32) -> i32 {
    let reg = Registry::new(vec![&SRC_PLAIN, &TARGET]);
    let mut g = Game::new();
    g.turn = 0;
    g.phase = Phase::Main;
    g.turn_count = 2;
    g.memory = 10;
    g.next_iid = 50;
    g.next_digivolve_discount = delay;
    g.players[0].breeding.push(inst(1, &[SRC_PLAIN.number]));
    g.players[0].hand = vec![(TARGET.number.to_string()).into()];
    let mut sim = crate::sim::Sim::new(&mut g, &reg, &[]);
    sim.apply_sequence(from_hand_op(4), None, 0, 0)
        .expect("no pause");
    g.next_digivolve_discount
}

#[test]
fn a_breeding_digivolve_does_not_burn_the_delay_one_shot_on_the_from_hand_path() {
    // Q979 / Q3259: the one-shot "does not activate" for a breeding digivolve — it is still
    // waiting for a battle-area digivolution this turn. proved this for the standard
    // line; widening the reductions must not quietly start burning it elsewhere.
    assert_eq!(
        breeding_from_hand_leaves_one_shot(2),
        2,
        "the ＜Delay＞ one-shot survives a breeding-area digivolution"
    );
}

// ─────────────────────────────────────────────────────────────────────────────
// The one-shots on a widened path. `Op::EffectDigivolveFromHand` never touched the flat
// ＜Delay＞ discount: it neither applied nor spent it. Both halves change here, and the SPEND is
// the player-visible one — their ST12-15 discount is now used up by an effect-driven digivolve.
// That is what "the NEXT time one of your Digimon would digivolve" says; a digivolution the engine
// performed on the player's behalf is still a digivolution.
// ─────────────────────────────────────────────────────────────────────────────

/// (memory afterwards, one-shot left standing) for a battle-area from-hand digivolve at `cost`
/// with a live flat ＜Delay＞ of `delay`.
fn from_hand_with_delay(delay: i32, cost: i32) -> (i32, i32) {
    let reg = Registry::new(vec![&SRC_PLAIN, &TARGET]);
    let mut g = Game::new();
    g.turn = 0;
    g.phase = Phase::Main;
    g.turn_count = 2;
    g.memory = 10;
    g.next_iid = 50;
    g.next_digivolve_discount = delay;
    g.players[0].battle.push(inst(1, &[SRC_PLAIN.number]));
    g.players[0].hand = vec![(TARGET.number.to_string()).into()];
    let mut sim = crate::sim::Sim::new(&mut g, &reg, &[]);
    sim.apply_sequence(from_hand_op(cost), None, 0, 0)
        .expect("no pause");
    (g.memory, g.next_digivolve_discount)
}

#[test]
fn the_delay_one_shot_prices_an_effect_driven_from_hand_digivolve() {
    let (with_delay, _) = from_hand_with_delay(2, 4);
    let (without, _) = from_hand_with_delay(0, 4);
    assert_eq!(
        (with_delay - without).abs(),
        2,
        "the flat ＜Delay＞ discount reaches Op::EffectDigivolveFromHand, not just the §8-1 line"
    );
}

#[test]
fn an_effect_driven_from_hand_digivolve_spends_the_delay_one_shot() {
    // The half that changes what the player has left. Applying without spending would hand them a
    // discount that never runs out.
    let (_, left) = from_hand_with_delay(2, 4);
    assert_eq!(
        left, 0,
        "the one-shot is spent by the digivolution it priced"
    );
}

// ─────────────────────────────────────────────────────────────────────────────
// G — the CONDITIONAL one-shot (BT1-109 Smashed Potatoes). The third declarative
// reduction, and the one nothing measured: before this, no test anywhere set
// `next_digivolve_discount_cond`, so its widening to the effect-driven paths, its match gate, its
// spend and the §3-4-7-3 exclusion of all three were asserted only by reading the code.
// ─────────────────────────────────────────────────────────────────────────────

/// A pending conditional discount of `delta` for digivolving INTO a level-4 card.
fn cond(delta: i32) -> DigivolveDiscountCond {
    DigivolveDiscountCond {
        color: None,
        from_level: None,
        to_level: Some(4),
        to_traits: Vec::new(),
        delta,
        return_at_eot: false,
    }
}

/// (memory afterwards, whether the conditional one-shot is still pending) after a from-hand
/// digivolve at `cost` with `pending` standing, from `zone`.
fn from_hand_with_cond(
    zone: FieldZone,
    pending: Option<DigivolveDiscountCond>,
    cost: i32,
) -> (i32, bool) {
    let reg = Registry::new(vec![&SRC_PLAIN, &TARGET]);
    let mut g = base_game();
    g.next_digivolve_discount_cond = pending;
    let holder = match zone {
        FieldZone::Battle => &mut g.players[0].battle,
        FieldZone::Breeding => &mut g.players[0].breeding,
    };
    holder.push(inst(1, &[SRC_PLAIN.number]));
    g.players[0].hand = vec![(TARGET.number.to_string()).into()];
    let mut sim = crate::sim::Sim::new(&mut g, &reg, &[]);
    sim.apply_sequence(from_hand_op(cost), None, 0, 0)
        .expect("no pause");
    (g.memory, g.next_digivolve_discount_cond.is_some())
}

#[test]
fn the_conditional_one_shot_prices_and_is_spent_by_an_effect_driven_digivolve() {
    let (with_cond, left) = from_hand_with_cond(FieldZone::Battle, Some(cond(2)), 4);
    let (without, _) = from_hand_with_cond(FieldZone::Battle, None, 4);
    assert_eq!(
        (with_cond - without).abs(),
        2,
        "the area-scoped discount reaches Op::EffectDigivolveFromHand, not just the §8-1 line"
    );
    assert!(!left, "a matching digivolution spends it");
}

#[test]
fn a_conditional_one_shot_that_does_not_match_neither_prices_nor_burns() {
    // The match gate is the trigger: `TARGET` is level 4, so a condition demanding level 5 must
    // leave both the price and the pending discount untouched.
    let mut miss = cond(2);
    miss.to_level = Some(5);
    let (unmatched, left) = from_hand_with_cond(FieldZone::Battle, Some(miss), 4);
    let (without, _) = from_hand_with_cond(FieldZone::Battle, None, 4);
    assert_eq!(
        unmatched, without,
        "a non-matching condition changes nothing"
    );
    assert!(left, "and is still waiting for a digivolution that matches");
}

#[test]
fn a_breeding_digivolve_neither_takes_nor_burns_the_conditional_one_shot() {
    // §3-4-7-3, both halves at once — the property the flat one-shot's pair of tests only ever
    // checked one at a time. Q979/Q3259: it "does not activate", so it is still pending.
    let (with_cond, left) = from_hand_with_cond(FieldZone::Breeding, Some(cond(2)), 4);
    let (without, _) = from_hand_with_cond(FieldZone::Breeding, None, 4);
    assert_eq!(
        with_cond, without,
        "a breeding-area source takes no conditional discount"
    );
    assert!(left, "and does not spend it either");
}

// ─────────────────────────────────────────────────────────────────────────────
// The remaining paid paths. Each is priced by the same shared answer, so each needs its own proof:
// "the executors share a function" is a claim about the code, not about what a player is charged,
// and it is exactly the claim that was false for the from-trash DNA path until a test asked.
// ─────────────────────────────────────────────────────────────────────────────

fn base_game() -> Game {
    let mut g = Game::new();
    g.turn = 0;
    g.phase = Phase::Main;
    g.turn_count = 2;
    g.memory = 10;
    g.next_iid = 50;
    g.players[0].deck = vec![(TARGET.number.to_string()).into(); 4];
    g.players[1].deck = vec![(TARGET.number.to_string()).into(); 4];
    g
}

/// Memory after running `ops` on a board `setup` builds, with `defs` registered.
fn memory_after_setup(
    defs: Vec<&'static CardDef>,
    setup: impl FnOnce(&mut Game),
    ops: Vec<Op>,
) -> i32 {
    let reg = Registry::new(defs);
    let mut g = base_game();
    setup(&mut g);
    let mut sim = crate::sim::Sim::new(&mut g, &reg, &[]);
    sim.apply_sequence(ops, None, 0, 0).expect("no pause");
    g.memory
}

/// How much cheaper `ops` got because the source at iid 1 carried the reduction box. `place` puts
/// the into-card wherever the path sources it from.
fn discount_on_path(place: impl Fn(&mut Game) + Copy, ops: impl Fn() -> Vec<Op>) -> i32 {
    let run = |src: &'static CardDef| {
        memory_after_setup(
            vec![src, &TARGET],
            |g| {
                g.players[0].battle.push(inst(1, &[src.number]));
                place(g);
            },
            ops(),
        )
    };
    (run(&SRC_WITH_MOD) - run(&SRC_PLAIN)).abs()
}

#[test]
fn the_cost_mod_prices_a_from_trash_normal_cost_digivolve() {
    // M3: requirement-RESPECTING trash-source digivolve. Its base is the printed LINE
    // cost minus the op's own `discount`, so the declarative box has to reach a base the executor
    // computed itself rather than one an effect named.
    let d = discount_on_path(
        |g| g.players[0].trash = vec![(TARGET.number.to_string()).into()],
        || {
            vec![crate::OpData::EffectDigivolveFromTrash {
                controller: 0,
                target: 1,
                trash_index: 0,
                payment: Payment::PrintedCost { discount: 0 },
                requirements: RequirementMode::RESPECT,
                lines: LineScope::PrintedRequirements,
                line_cost_cap: None,
            }]
        },
    );
    assert_eq!(d, 2, "printed line 4 − the source's own -2");
}

#[test]
fn the_cost_mod_prices_a_from_security_digivolve() {
    // A3b (BT16-024 MagnaAngemon): the PAID arm (`Payment::FULL`). The bypassed arm has no
    // cost to reduce and is out of scope (§16-26).
    let d = discount_on_path(
        |g| g.players[0].security = vec![SecCard::down((TARGET.number.to_string()).into())],
        || {
            vec![crate::OpData::DigivolveFromSecurity {
                target: 1,
                sec_index: 0,
                payment: Payment::FULL,
            }]
        },
    );
    assert_eq!(d, 2, "printed line 4 − the source's own -2");
}

#[test]
fn the_cost_mod_prices_a_blast_digivolve_that_actually_pays() {
    // §16-26 / N11: only the DISCOUNTED arm pays anything. `discount: Some(1)` prices at line 4 − 1,
    // and the source's own -2 comes off that.
    let d = discount_on_path(
        |g| g.players[0].hand = vec![(TARGET.number.to_string()).into()],
        || {
            vec![crate::OpData::BlastDigivolve {
                target: 1,
                hand_index: 0,
                payment: Payment::PrintedCost { discount: 1 },
            }]
        },
    );
    assert_eq!(d, 2, "line 4 − blast discount 1 − the source's own -2");
}

/// A Tamer whose stack stores [`TARGET`] underneath it (§8-1 G3, BT12-081).
static TAMER: CardDef = CardDef {
    number: "S365-TAMER",
    name: "S365-TAMER",
    card_type: CardType::Tamer,
    colors: &[Color::Red],
    play_cost: CardNumber::new(3),
    ..CardDef::EMPTY
};

#[test]
fn the_cost_mod_prices_a_from_under_tamer_digivolve() {
    // G3 (BT12-081): a FIXED-cost effect digivolve whose into-card sits under a Tamer.
    let run = |src: &'static CardDef| {
        memory_after_setup(
            vec![src, &TARGET, &TAMER],
            |g| {
                g.players[0].battle.push(inst(1, &[src.number]));
                g.players[0]
                    .battle
                    .push(inst(2, &[TARGET.number, TAMER.number]));
            },
            vec![crate::OpData::DigivolveFromUnderTamer {
                target: 1,
                card: crate::SelectedUnderCardData::test_selected(2, 0),
                payment: Payment::Specified(4),
            }],
        )
    };
    assert_eq!(
        (run(&SRC_WITH_MOD) - run(&SRC_PLAIN)).abs(),
        2,
        "the effect's fixed cost 4 − the source's own -2"
    );
}

// ─────────────────────────────────────────────────────────────────────────────
// §8-3 burst and §8-4 app fusion are player ACTIONS, so each is pinned the way the standard §8-1
// arm already is: preview and execution compared in one test. Both requirements match their source
// BY NAME, so the two source variants below share a name and differ only in the reduction box.
// ─────────────────────────────────────────────────────────────────────────────

const NAMED: &str = "S365-NAMED";

static NAMED_SRC_MOD: CardDef = CardDef {
    name: NAMED,
    digivolve_cost_mods: &[DigivolveCostMod {
        subject: DigivolveCostSubject::Digimon,
        origin: None,
        active_at: ActiveAt::Top,
        turn: TurnScope::YourTurn,
        delta: 2,
        applies: |_| true,
    }],
    ..dgm("S365-NSRC-MOD", 3)
};

static NAMED_SRC_PLAIN: CardDef = CardDef {
    name: NAMED,
    ..dgm("S365-NSRC-PLAIN", 3)
};

static BURST_TARGET: CardDef = CardDef {
    burst: Some(BurstReq {
        return_tamer: "S365-TAMER",
        from_name: NAMED,
        cost: 5,
    }),
    ..dgm("S365-BURST", 4)
};

static LINK_CARD: CardDef = CardDef {
    number: "S365-LINK",
    name: "S365-LINK",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    ..CardDef::EMPTY
};

static FUSION_TARGET: CardDef = CardDef {
    app_fusion: &[AppFusionReq {
        link_card: "S365-LINK",
        from_name: NAMED,
        cost: 5,
    }],
    ..dgm("S365-FUSE", 4)
};

/// (previewed cost, memory actually charged) for one player action. The preview is read BEFORE the
/// game is moved into the engine, which is exactly when a player sees it.
fn preview_and_charge(reg: &Registry, g: Game, action: Action) -> (Option<ActionCost>, i32) {
    let previewed = crate::action_costs(&g, reg, std::slice::from_ref(&action))
        .expect("board query settles")
        .first()
        .copied()
        .flatten();
    let before = g.memory;
    let mut e = Engine::new(g, reg);
    assert_eq!(e.act(action), StepResult::Idle);
    (previewed, before - e.committed().memory)
}

#[test]
fn the_cost_mod_prices_a_burst_digivolve_and_its_preview() {
    let reg = Registry::new(vec![
        &NAMED_SRC_MOD,
        &NAMED_SRC_PLAIN,
        &TAMER,
        &BURST_TARGET,
        &TARGET,
    ]);
    let build = |src: &'static CardDef| {
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &[src.number]));
        g.players[0].battle.push(inst(2, &[TAMER.number]));
        g.players[0].hand = vec![(BURST_TARGET.number.to_string()).into()];
        g
    };
    let action = || Action::BurstDigivolve {
        player: 0,
        hand_idx: 0,
        target: 1,
        tamer: 2,
    };
    let (p_mod, c_mod) = preview_and_charge(&reg, build(&NAMED_SRC_MOD), action());
    let (p_plain, c_plain) = preview_and_charge(&reg, build(&NAMED_SRC_PLAIN), action());
    assert_eq!(c_plain - c_mod, 2, "BurstReq cost 5 − the source's own -2");
    assert_eq!(p_mod, Some(ActionCost::exact(c_mod)), "quote == charge");
    assert_eq!(p_plain, Some(ActionCost::exact(c_plain)), "quote == charge");
}

#[test]
fn the_cost_mod_prices_an_app_fusion_and_its_preview() {
    let reg = Registry::new(vec![
        &NAMED_SRC_MOD,
        &NAMED_SRC_PLAIN,
        &LINK_CARD,
        &FUSION_TARGET,
        &TARGET,
    ]);
    let build = |src: &'static CardDef| {
        let mut g = base_game();
        let mut host = inst(1, &[src.number]);
        host.links = vec![(LINK_CARD.number.to_string()).into()];
        g.players[0].battle.push(host);
        g.players[0].hand = vec![(FUSION_TARGET.number.to_string()).into()];
        g
    };
    let action = || Action::AppFusion {
        player: 0,
        hand_idx: 0,
        target: 1,
        link_from: 1,
    };
    let (p_mod, c_mod) = preview_and_charge(&reg, build(&NAMED_SRC_MOD), action());
    let (p_plain, c_plain) = preview_and_charge(&reg, build(&NAMED_SRC_PLAIN), action());
    assert_eq!(
        c_plain - c_mod,
        2,
        "AppFusionReq cost 5 − the source's own -2"
    );
    assert_eq!(p_mod, Some(ActionCost::exact(c_mod)), "quote == charge");
    assert_eq!(p_plain, Some(ActionCost::exact(c_plain)), "quote == charge");
}

// ─────────────────────────────────────────────────────────────────────────────
// The drag preview must ask the SAME question the executor answers. Widening the executors without
// widening `Reader::action_cost` is how a discount becomes invisible in the other direction: the
// player is quoted the undiscounted price and then charged less. `preview.rs` pins the flat
// ＜Delay＞ one-shot for these actions, but nothing pinned the per-source Σ, and nothing compared
// the DNA / burst / app-fusion preview against an actual execution at all.
// ─────────────────────────────────────────────────────────────────────────────

/// A board where iid 1 (`left`) and iid 2 carry the DNA sources and the DNA card is in hand.
fn dna_board(left: &'static CardDef) -> Game {
    let mut g = Game::new();
    g.turn = 0;
    g.phase = Phase::Main;
    g.turn_count = 2;
    g.memory = 10;
    g.next_iid = 50;
    g.players[0].deck = vec![(DNA_TARGET.number.to_string()).into(); 4];
    g.players[1].deck = vec![(DNA_TARGET.number.to_string()).into(); 4];
    g.players[0].battle.push(inst(1, &[left.number]));
    g.players[0].battle.push(inst(2, &[SRC_PLAIN.number]));
    g.players[0].hand = vec![(DNA_TARGET.number.to_string()).into()];
    g
}

#[test]
fn the_dna_preview_matches_what_the_dna_executor_charges() {
    let reg = Registry::new(vec![&SRC_WITH_MOD, &SRC_PLAIN, &DNA_TARGET]);
    let g = dna_board(&SRC_WITH_MOD);
    let action = Action::DnaDigivolve {
        player: 0,
        hand_idx: 0,
        sources: [1, 2],
    };
    let previewed = crate::action_costs(&g, &reg, std::slice::from_ref(&action))
        .expect("board query settles")
        .first()
        .copied()
        .flatten()
        .expect("a DNA digivolve has a previewable cost");
    let before = g.memory;
    let mut e = Engine::new(g, &reg);
    assert_eq!(e.act(action), StepResult::AwaitDecision);
    assert!(matches!(
        e.decision().unwrap().kind,
        DecisionKind::OrderCards { .. }
    ));
    assert_eq!(
        e.answer_choice(Answer::Indices(vec![0, 1])),
        StepResult::Idle
    );
    let charged = before - e.committed().memory;
    // What this pins is PARITY, not the discount: disabling the Σ leaves it green, because both
    // sides then ask the same weakened question. `dna_digivolve_sums_the_cost_mod_of_both_sources`
    // is the one that measures the discount. Together they say "the right number, quoted honestly".
    assert_eq!(
        previewed,
        ActionCost::exact(charged),
        "DnaReq cost 6 − the source's own -2: the quote and the charge are one answer"
    );
}

// ─────────────────────────────────────────────────────────────────────────────
// 「コストを支払わずに」 on the fixed-cost (requirement-ignoring) executors: nothing is paid and a
// parked one-shot reduction is left for the next digivolution that really pays (§2-3-5-2, Q4452).
// `Specified(0)` is a price of zero and still spends the reduction.
// ─────────────────────────────────────────────────────────────────────────────

fn parked_reduction_after_fixed_digivolve(
    from_trash: bool,
    payment: DigivolvePayment,
) -> (i32, i32) {
    let reg = Registry::new(vec![&SRC_PLAIN, &TARGET]);
    let mut g = Game::new();
    g.turn = 0;
    g.phase = Phase::Main;
    g.turn_count = 2;
    g.memory = 10;
    g.next_iid = 50;
    g.next_digivolve_discount = 1;
    g.players[0].battle.push(inst(1, &[SRC_PLAIN.number]));
    g.players[0].hand = vec![(TARGET.number.to_string()).into()];
    g.players[0].trash = vec![(TARGET.number.to_string()).into()];
    g.players[0].deck = vec![(SRC_PLAIN.number.to_string()).into(); 2];
    let op = if from_trash {
        crate::OpData::EffectDigivolveFromTrash {
            target: 1,
            trash_index: 0,
            payment,
            controller: 0,
            requirements: RequirementMode::IGNORE_ALL,
            lines: LineScope::PrintedRequirements,
            line_cost_cap: None,
        }
    } else {
        crate::OpData::EffectDigivolveFromHand {
            target: 1,
            hand_index: 0,
            payment,
            controller: 0,
            requirements: RequirementMode::IGNORE_ALL,
            lines: LineScope::PrintedRequirements,
            line_cost_cap: None,
        }
    };
    let mut sim = crate::sim::Sim::new(&mut g, &reg, &[]);
    sim.apply_sequence(vec![op], None, 0, 0).expect("no pause");
    drop(sim);
    assert_eq!(
        g.players[0].battle[0].stack().len(),
        2,
        "control: the digivolution happened"
    );
    (g.memory, g.next_digivolve_discount)
}

// 「支払う進化コスト+1」 on the opponent's side reaches a specified price too (§2-3-5-2), and
// a waiver still pays nothing.
static SURCHARGE: CardDef = CardDef {
    opponent_digivolve_surcharge: 1,
    ..dgm("S365-SURCHARGE", 3)
};

fn memory_after_fixed_digivolve_under_surcharge(payment: DigivolvePayment) -> i32 {
    let reg = Registry::new(vec![&SRC_PLAIN, &TARGET, &SURCHARGE]);
    let mut g = Game::new();
    g.turn = 0;
    g.phase = Phase::Main;
    g.turn_count = 2;
    g.memory = 10;
    g.next_iid = 50;
    g.players[0].battle.push(inst(1, &[SRC_PLAIN.number]));
    g.players[0].hand = vec![(TARGET.number.to_string()).into()];
    g.players[0].deck = vec![(SRC_PLAIN.number.to_string()).into(); 2];
    // The surcharge is an inherited box: it must sit UNDER the opponent's top card.
    g.players[1]
        .battle
        .push(inst(2, &[SURCHARGE.number, SRC_PLAIN.number]));
    let mut sim = crate::sim::Sim::new(&mut g, &reg, &[]);
    sim.apply_sequence(
        vec![crate::OpData::EffectDigivolveFromHand {
            target: 1,
            hand_index: 0,
            payment,
            controller: 0,
            requirements: RequirementMode::IGNORE_ALL,
            lines: LineScope::PrintedRequirements,
            line_cost_cap: None,
        }],
        None,
        0,
        0,
    )
    .expect("no pause");
    drop(sim);
    assert_eq!(
        g.players[0].battle[0].stack().len(),
        2,
        "control: it digivolved"
    );
    g.memory
}

#[test]
fn a_specified_fixed_price_carries_the_opponents_surcharge() {
    assert_eq!(
        memory_after_fixed_digivolve_under_surcharge(Payment::Specified(2)),
        10 - 3,
        "2 specified + 1 surcharge"
    );
}

#[test]
fn a_waived_fixed_price_ignores_the_opponents_surcharge() {
    assert_eq!(
        memory_after_fixed_digivolve_under_surcharge(Payment::WithoutPaying),
        10,
        "nothing is paid, so there is nothing to add to"
    );
}

#[test]
fn a_waived_fixed_cost_digivolve_pays_nothing_and_keeps_the_parked_reduction() {
    for from_trash in [false, true] {
        let (memory, left) =
            parked_reduction_after_fixed_digivolve(from_trash, Payment::WithoutPaying);
        assert_eq!(
            memory, 10,
            "without paying: no memory moves (from_trash={from_trash})"
        );
        assert_eq!(
            left, 1,
            "the parked −1 waits for a digivolution that really pays (from_trash={from_trash})"
        );
    }
}

#[test]
fn a_specified_zero_fixed_cost_digivolve_still_spends_the_parked_reduction() {
    for from_trash in [false, true] {
        let (memory, left) =
            parked_reduction_after_fixed_digivolve(from_trash, Payment::Specified(0));
        assert_eq!(
            memory, 10,
            "a price of zero moves no memory either (from_trash={from_trash})"
        );
        assert_eq!(
            left, 0,
            "but it is a payment, so the parked reduction is spent (from_trash={from_trash})"
        );
    }
}

// The same waiver-vs-zero split on the requirement-respecting hand executor and on the
// printed-source hand executor.
fn parked_reduction_after_hand_digivolve(printed: bool, payment: DigivolvePayment) -> (i32, i32) {
    let reg = Registry::new(vec![&SRC_PLAIN, &TARGET]);
    let mut g = Game::new();
    g.turn = 0;
    g.phase = Phase::Main;
    g.turn_count = 2;
    g.memory = 10;
    g.next_iid = 50;
    g.next_digivolve_discount = 1;
    g.players[0].battle.push(inst(1, &[SRC_PLAIN.number]));
    g.players[0].hand = vec![(TARGET.number.to_string()).into()];
    g.players[0].deck = vec![(SRC_PLAIN.number.to_string()).into(); 2];
    let op = if printed {
        crate::OpData::EffectDigivolveFromHand {
            controller: 0,
            target: 1,
            hand_index: 0,
            payment,
            requirements: RequirementMode::RESPECT,
            lines: LineScope::PrintedRequirements,
            line_cost_cap: None,
        }
    } else {
        crate::OpData::EffectDigivolveFromHand {
            controller: 0,
            target: 1,
            hand_index: 0,
            payment,
            requirements: RequirementMode::RESPECT,
            lines: LineScope::StandardActionRoutes,
            line_cost_cap: None,
        }
    };
    let mut sim = crate::sim::Sim::new(&mut g, &reg, &[]);
    sim.apply_sequence(vec![op], None, 0, 0).expect("no pause");
    drop(sim);
    assert!(
        g.players[0].battle[0].stack().len() == 2,
        "control: the digivolution happened"
    );
    (g.memory, g.next_digivolve_discount)
}

#[test]
fn a_waived_hand_digivolve_pays_nothing_and_keeps_the_parked_reduction() {
    for printed in [false, true] {
        let (memory, left) = parked_reduction_after_hand_digivolve(printed, Payment::WithoutPaying);
        assert_eq!(
            memory, 10,
            "printed={printed}: without paying, no memory moves"
        );
        assert_eq!(
            left, 1,
            "printed={printed}: the parked −1 is not spent by a waiver"
        );
    }
}

#[test]
fn a_specified_zero_hand_digivolve_spends_the_parked_reduction() {
    for printed in [false, true] {
        let (memory, left) = parked_reduction_after_hand_digivolve(printed, Payment::Specified(0));
        assert_eq!(
            memory, 10,
            "printed={printed}: a price of zero moves no memory"
        );
        assert_eq!(
            left, 0,
            "printed={printed}: but it is a payment, so the reduction is spent"
        );
    }
}
