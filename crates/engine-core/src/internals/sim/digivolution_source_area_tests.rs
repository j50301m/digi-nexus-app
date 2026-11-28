//! (§3-4-7-3) — the breeding area does not participate in digivolution PRICING.
//!
//! Seven pricing inputs used to read a breeding-area source exactly like a battle-area one. Each
//! gate below gets a POSITIVE case (still works in the battle area) and a NEGATIVE one (does not
//! in breeding) — the negative alone would pass against a gate that simply broke the feature.
//!
//! G1  `digivolve_cost_mods` — the source stack's own reduction box (nine rulings, incl. Q5215).
//! G2  `digivolve_grants` — a granted ignore-requirements line on the source (Q6388).
//! G3  `When::WouldDigivolve` — the §15-8-5 reduction window: all three responder pools plus the
//!     pool-4 BT3-103 ＜Digisorption＞ window, which is also left unconsumed (Q1038).
//! G4  `opponent_digivolve_surcharge` — the opponent's cost INCREASE.
//! G5  the ＜Delay＞ one-shot discount: not applied in breeding, and NOT consumed (Q979 / Q3259).
//! G6  `conditional_digivolve_from` — only `EffectBox` lines are gated; `Condition` lines (the
//!     `[Special Digivolution Condition]` text half) still apply.
//! G7  `dynamic_digivolve_cost` — an `[Effect]`-box cost override (BT7-040). Its sibling `dynamic_line_cost`
//!     prices a `[Special Digivolution Condition]` line (BT24-101) and is deliberately NOT gated.
//!
//! The `Condition`/`dynamic_line_cost` halves above, plus the printed line cost, the §8-1-3 draw
//! and effects that NAME the breeding area, are the "gate is not too wide" guards — a gate that
//! over-fires is a worse regression than the bug it fixes.

use super::Reader;
use crate::*;

// ───────────────────────────── shared test-card builders ─────────────────────────────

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

/// A Lv.4 hand target reachable from a Lv.3 red source for 4 memory.
const fn target_lv4(number: &'static str) -> CardDef {
    CardDef {
        digivolve: &[DigivolveReq {
            colors: &[Color::Red],
            level: Some(3),
            cost: 4,
            ..DigivolveReq::EMPTY
        }],
        ..dgm(number, 4)
    }
}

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

fn main_game() -> Game {
    let mut g = Game::new();
    g.turn = 0;
    g.phase = Phase::Main;
    g.turn_count = 2;
    g.memory = 10;
    g.next_iid = 50;
    g
}

/// The digivolve line costs for `hand` (index 0 of the controller's hand) onto source iid 1,
/// with that source placed in `zone`. One helper so the positive and negative case of every
/// gate differ ONLY in the zone.
fn costs_with_source_in(
    reg: &Registry,
    zone: FieldZone,
    source: &[&str],
    hand: &[&str],
    setup: impl FnOnce(&mut Game),
) -> Vec<i32> {
    let mut g = main_game();
    let holder = match zone {
        FieldZone::Battle => &mut g.players[0].battle,
        FieldZone::Breeding => &mut g.players[0].breeding,
    };
    holder.push(inst(1, source));
    g.players[0].hand = hand.iter().map(|c| c.to_string()).map(Into::into).collect();
    setup(&mut g);
    let r = Reader::new(&g, reg);
    r.digivolve_costs(0, 0, 1, crate::sim::LineQuery::PLAIN)
        .iter()
        .map(|l| l.cost)
        .collect()
}

// ════════════════════════════════════ G1 ════════════════════════════════════
// `digivolve_cost_mods`: the source's own "[Your Turn] … reduce the digivolution cost by N" box.

static G1_SOURCE: CardDef = CardDef {
    digivolve_cost_mods: &[DigivolveCostMod {
        subject: DigivolveCostSubject::Digimon,
        origin: None,
        active_at: ActiveAt::Top,
        turn: TurnScope::YourTurn,
        delta: 2,
        applies: |_| true,
    }],
    ..dgm("S361-G1SRC", 3)
};

static G1_TARGET: CardDef = target_lv4("S361-G1TGT");

#[test]
fn g1_cost_mod_discounts_a_battle_area_source() {
    let reg = Registry::new(vec![&G1_SOURCE, &G1_TARGET]);
    let costs = costs_with_source_in(
        &reg,
        FieldZone::Battle,
        &["S361-G1SRC"],
        &["S361-G1TGT"],
        |_| {},
    );
    assert_eq!(costs, vec![2], "printed 4 minus the source's own -2");
}

#[test]
fn g1_cost_mod_does_not_discount_a_breeding_area_source() {
    let reg = Registry::new(vec![&G1_SOURCE, &G1_TARGET]);
    let costs = costs_with_source_in(
        &reg,
        FieldZone::Breeding,
        &["S361-G1SRC"],
        &["S361-G1TGT"],
        |_| {},
    );
    assert_eq!(
        costs,
        vec![4],
        "§3-4-7-3 / Q5215: the reduction box does not activate in the breeding area"
    );
}

// ════════════════════════════════════ G2 ════════════════════════════════════
// `digivolve_grants`: "[Your Turn] this Digimon may digivolve into [X] for cost N, ignoring
// digivolution requirements". The target is Lv.6, so the ONLY line that can exist is the grant.

static G2_SOURCE: CardDef = CardDef {
    digivolve_grants: &[DigivolveGrant {
        active_at: ActiveAt::Top,
        turn: TurnScope::YourTurn,
        into_name: "S361-G2BIG",
        into_pred: None,
        cost: 1,
        condition: |_| true,
    }],
    ..dgm("S361-G2SRC", 3)
};

static G2_TARGET: CardDef = CardDef {
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
        level: Some(5),
        cost: 4,
        ..DigivolveReq::EMPTY
    }],
    ..dgm("S361-G2BIG", 6)
};

#[test]
fn g2_grant_line_is_offered_to_a_battle_area_source() {
    let reg = Registry::new(vec![&G2_SOURCE, &G2_TARGET]);
    let costs = costs_with_source_in(
        &reg,
        FieldZone::Battle,
        &["S361-G2SRC"],
        &["S361-G2BIG"],
        |_| {},
    );
    assert_eq!(
        costs,
        vec![1],
        "only the granted ignore-reqs line qualifies"
    );
}

#[test]
fn g2_grant_line_is_not_offered_to_a_breeding_area_source() {
    let reg = Registry::new(vec![&G2_SOURCE, &G2_TARGET]);
    let costs = costs_with_source_in(
        &reg,
        FieldZone::Breeding,
        &["S361-G2SRC"],
        &["S361-G2BIG"],
        |_| {},
    );
    assert!(
        costs.is_empty(),
        "Q6388: the grant does not work in the breeding area, and the printed Lv.5 line \
         never accepted this Lv.3 source — so there is no legal line at all"
    );
}

// ════════════════════════════════════ G3 ════════════════════════════════════
// The §15-8-5 `When::WouldDigivolve` reduction window. The reducer below is a SEPARATE battle-area
// instance, i.e. pool-2 — the pool BT2-088 Taiga lives in, and the one Q1038 rules on. Only an
// executed digivolution opens the window, so this asserts the memory actually paid.

static G3_REDUCER: CardDef = CardDef {
    effects: &[Effect::new(
        When::WouldDigivolve,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |_| {
                Ok(crate::OutcomeData::Prevent(crate::PendingReplacementData {
                    cost_sequence: Vec::new(),
                    replace: crate::ReplaceData::ReduceDigivolveCost(1),
                }))
            },
        },
    )],
    ..dgm("S361-G3RED", 4)
};

static G3_SOURCE: CardDef = dgm("S361-G3SRC", 3);
static G3_TARGET: CardDef = target_lv4("S361-G3TGT");

/// Execute the digivolve of hand card 0 onto source iid 1 (placed in `zone`) and return the
/// committed game. Memory starts at 10 and the deck is stocked so the §8-1-3 draw is a no-op.
fn digivolve_with_source_in(
    reg: &Registry,
    zone: FieldZone,
    source: &[&str],
    hand: &[&str],
    setup: impl FnOnce(&mut Game),
) -> Game {
    let mut g = main_game();
    match zone {
        FieldZone::Battle => g.players[0].battle.push(inst(1, source)),
        FieldZone::Breeding => g.players[0].breeding.push(inst(1, source)),
    }
    g.players[0].hand = hand.iter().map(|c| c.to_string()).map(Into::into).collect();
    g.players[0].deck = vec![(source[0].to_string()).into(); 5];
    setup(&mut g);
    let mut e = Engine::new(g, reg);
    let mut r = e.act(Action::Digivolve {
        player: 0,
        hand_idx: 0,
        target: 1,
    });
    // A single distinct line still prompts a (forced) mode pick.
    while r == StepResult::AwaitDecision {
        r = e.answer_choice(Answer::Number(0));
    }
    assert_eq!(r, StepResult::Idle, "the digivolution resolved");
    e.committed().clone()
}

#[test]
fn g3_would_digivolve_reducer_applies_to_a_battle_area_source() {
    let reg = Registry::new(vec![&G3_REDUCER, &G3_SOURCE, &G3_TARGET]);
    let g = digivolve_with_source_in(
        &reg,
        FieldZone::Battle,
        &["S361-G3SRC"],
        &["S361-G3TGT"],
        |g| g.players[0].battle.push(inst(2, &["S361-G3RED"])),
    );
    assert_eq!(
        crate::memory_from(&g, 0),
        7,
        "10 memory − (printed 4 − the other Digimon's -1)"
    );
}

#[test]
fn g3_would_digivolve_reducer_does_not_apply_to_a_breeding_area_source() {
    let reg = Registry::new(vec![&G3_REDUCER, &G3_SOURCE, &G3_TARGET]);
    let g = digivolve_with_source_in(
        &reg,
        FieldZone::Breeding,
        &["S361-G3SRC"],
        &["S361-G3TGT"],
        |g| g.players[0].battle.push(inst(2, &["S361-G3RED"])),
    );
    assert_eq!(
        crate::memory_from(&g, 0),
        6,
        "Q1038: a breeding digivolution does not activate the reduction — full 4 paid"
    );
}

/// The BT3-103 ＜Digisorption＞ window is a FOURTH pool inside `poll_would_digivolve` — a
/// board-level "the next time you digivolve this turn, reduce by N" registered by an Option card,
/// not printed on any of the three responder pools. The early return covers it because it sits at
/// the top of the shared function, and like the ＜Delay＞ one-shot it must be left UNCONSUMED
/// (§3-4-7-4: the breeding digivolve never met the window's condition).
#[test]
fn g3_digisorption_window_neither_applies_to_nor_is_consumed_by_a_breeding_digivolve() {
    let reg = Registry::new(vec![&G3_SOURCE, &G3_TARGET]);
    let window = || DigisorptionWindow {
        color: Some(Color::Red),
        from_level: None,
        to_level: None,
        reduce: 2,
        source: "S361-G3SRC".to_string(),
        gate: PromptText::new("gate", "gate", "gate", "gate"),
        pick: PromptText::new("pick", "pick", "pick", "pick"),
        cost: DigisorptionCost::SuspendDigimon,
    };
    let breeding = digivolve_with_source_in(
        &reg,
        FieldZone::Breeding,
        &["S361-G3SRC"],
        &["S361-G3TGT"],
        |g| g.next_digisorption_window = Some(window()),
    );
    assert_eq!(crate::memory_from(&breeding, 0), 6, "full 4 paid");
    assert!(
        breeding.next_digisorption_window.is_some(),
        "the window is still waiting for a battle-area digivolution this turn"
    );
}

// ════════════════════════════════════ G7 ════════════════════════════════════
// `dynamic_digivolve_cost` (BT7-040 Rasenmon): "When digivolving into this card from your hand, the memory
// cost of the digivolution is equal to the number of cards in your security stack." Printed under
// `[Effect]`, and it OVERRIDES every printed line's cost — so it is an effect that prices the
// digivolution, and §3-4-7-3 keeps it away from a breeding-area source.
//
// Its sibling `dynamic_line_cost` (BT24-101 Jupitermon) is deliberately NOT gated: that one prices
// ONE requirement line ("[Special Digivolution Condition] [Digivolve] Lv.5 w/[Aegiochusmon] in
// name: Cost 1 for each of your security cards"), which is a digivolution CONDITION. The split is
// structural, not incidental — `dynamic_line_cost` takes a `&DigivolveReq` because it prices that
// line, while `dynamic_digivolve_cost` overrides the whole digivolution's price from outside. A future card
// printing a per-line cost in its EFFECT box would need the `DigivolveLineKind` treatment.

static G7_SOURCE: CardDef = dgm("S361-G7SRC", 3);

/// The Rasenmon shape: the cost becomes the controller's security count.
static G7_DYNAMIC_TARGET: CardDef = CardDef {
    dynamic_digivolve_cost: Some(|ctx| ctx.game.security_len(ctx.controller) as i32),
    ..target_lv4("S361-G7DYN")
};

/// The Jupitermon shape: a per-`DigivolveReq` cost, i.e. a priced CONDITION line.
static G7_LINE_TARGET: CardDef = CardDef {
    dynamic_line_cost: Some(|_req, ctx| Some(ctx.game.security_len(ctx.controller) as i32)),
    ..target_lv4("S361-G7LINE")
};

fn with_two_security(g: &mut Game) {
    g.players[0].security = vec![
        SecCard::down(("S361-G7SRC".to_string()).into()),
        SecCard::down(("S361-G7SRC".to_string()).into()),
    ];
}

#[test]
fn g7_dynamic_digivolve_cost_prices_a_battle_area_source() {
    let reg = Registry::new(vec![&G7_SOURCE, &G7_DYNAMIC_TARGET]);
    let costs = costs_with_source_in(
        &reg,
        FieldZone::Battle,
        &["S361-G7SRC"],
        &["S361-G7DYN"],
        with_two_security,
    );
    assert_eq!(
        costs,
        vec![2],
        "the effect overrides printed 4 with security=2"
    );
}

#[test]
fn g7_dynamic_digivolve_cost_does_not_price_a_breeding_area_source() {
    let reg = Registry::new(vec![&G7_SOURCE, &G7_DYNAMIC_TARGET]);
    let costs = costs_with_source_in(
        &reg,
        FieldZone::Breeding,
        &["S361-G7SRC"],
        &["S361-G7DYN"],
        with_two_security,
    );
    assert_eq!(
        costs,
        vec![4],
        "§3-4-7-3: an `[Effect]`-box cost override can't price a breeding digivolution — \
         the printed line's own 4 stands"
    );
}

#[test]
fn g7_dynamic_line_cost_still_prices_a_breeding_area_source() {
    // The guard for the other half of the split: a priced `[Special Digivolution Condition]` line
    // is a CONDITION, so the breeding area honours it exactly like a flat printed cost.
    let reg = Registry::new(vec![&G7_SOURCE, &G7_LINE_TARGET]);
    let battle = costs_with_source_in(
        &reg,
        FieldZone::Battle,
        &["S361-G7SRC"],
        &["S361-G7LINE"],
        with_two_security,
    );
    let breeding = costs_with_source_in(
        &reg,
        FieldZone::Breeding,
        &["S361-G7SRC"],
        &["S361-G7LINE"],
        with_two_security,
    );
    assert_eq!(battle, vec![2]);
    assert_eq!(breeding, battle, "a priced CONDITION line is not an effect");
}

// ════════════════════════════════════ G4 ════════════════════════════════════
// `opponent_digivolve_surcharge`: the opponent's under-card raises the price of a digivolution by
// a source with no digivolution cards. Its SOURCE is in the opponent's battle area, but what it
// AFFECTS is our digivolving Digimon — which §3-4-7-3 protects while it sits in breeding.

static G4_SURCHARGER: CardDef = CardDef {
    opponent_digivolve_surcharge: 1,
    ..dgm("S361-G4SUR", 3)
};

static G4_OPP_TOP: CardDef = dgm("S361-G4TOP", 4);
static G4_SOURCE: CardDef = dgm("S361-G4SRC", 3);
static G4_TARGET: CardDef = target_lv4("S361-G4TGT");

fn g4_registry() -> Registry {
    Registry::new(vec![&G4_SURCHARGER, &G4_OPP_TOP, &G4_SOURCE, &G4_TARGET])
}

/// The opponent holds the surcharge card as a digivolution card under a battle-area top.
fn g4_setup(g: &mut Game) {
    g.players[1]
        .battle
        .push(inst(9, &["S361-G4SUR", "S361-G4TOP"]));
}

#[test]
fn g4_surcharge_raises_the_price_for_a_battle_area_source() {
    let reg = g4_registry();
    let costs = costs_with_source_in(
        &reg,
        FieldZone::Battle,
        &["S361-G4SRC"],
        &["S361-G4TGT"],
        g4_setup,
    );
    assert_eq!(costs, vec![5], "printed 4 plus the opponent's +1");
}

#[test]
fn g4_surcharge_does_not_raise_the_price_for_a_breeding_area_source() {
    let reg = g4_registry();
    let costs = costs_with_source_in(
        &reg,
        FieldZone::Breeding,
        &["S361-G4SRC"],
        &["S361-G4TGT"],
        g4_setup,
    );
    assert_eq!(
        costs,
        vec![4],
        "§3-4-7-3: the breeding Digimon can't be affected by the opponent's effect either — \
         the gate cuts BOTH directions, not only the ones that favour the player"
    );
}

// ════════════════════════════════════ G5 ════════════════════════════════════
// The ＜Delay＞ one-shot ("the next time one of your Digimon would digivolve this turn, reduce the
// cost by N"). In breeding it is neither applied NOR consumed: §3-4-7-4 says a breeding card can't
// meet a trigger condition, so that "next time" has not happened yet.

static G5_SOURCE: CardDef = dgm("S361-G5SRC", 3);
static G5_TARGET: CardDef = target_lv4("S361-G5TGT");

#[test]
fn g5_one_shot_discount_applies_to_a_battle_area_source() {
    let reg = Registry::new(vec![&G5_SOURCE, &G5_TARGET]);
    let costs = costs_with_source_in(
        &reg,
        FieldZone::Battle,
        &["S361-G5SRC"],
        &["S361-G5TGT"],
        |g| g.next_digivolve_discount = 1,
    );
    assert_eq!(costs, vec![3], "printed 4 minus the pending one-shot");
}

#[test]
fn g5_one_shot_discount_does_not_apply_to_a_breeding_area_source() {
    let reg = Registry::new(vec![&G5_SOURCE, &G5_TARGET]);
    let costs = costs_with_source_in(
        &reg,
        FieldZone::Breeding,
        &["S361-G5SRC"],
        &["S361-G5TGT"],
        |g| g.next_digivolve_discount = 1,
    );
    assert_eq!(
        costs,
        vec![4],
        "the one-shot does not price a breeding digivolution"
    );
}

#[test]
fn g5_one_shot_discount_is_consumed_by_a_battle_area_digivolve() {
    let reg = Registry::new(vec![&G5_SOURCE, &G5_TARGET]);
    let g = digivolve_with_source_in(
        &reg,
        FieldZone::Battle,
        &["S361-G5SRC"],
        &["S361-G5TGT"],
        |g| g.next_digivolve_discount = 1,
    );
    assert_eq!(crate::memory_from(&g, 0), 7, "10 − (4 − 1)");
    assert_eq!(g.next_digivolve_discount, 0, "\"the next time\" happened");
}

#[test]
fn g5_one_shot_discount_survives_a_breeding_area_digivolve() {
    let reg = Registry::new(vec![&G5_SOURCE, &G5_TARGET]);
    let g = digivolve_with_source_in(
        &reg,
        FieldZone::Breeding,
        &["S361-G5SRC"],
        &["S361-G5TGT"],
        |g| g.next_digivolve_discount = 1,
    );
    assert_eq!(crate::memory_from(&g, 0), 6, "full 4 paid");
    assert_eq!(
        g.next_digivolve_discount, 1,
        "§3-4-7-4: the breeding digivolve never met the trigger condition, so the one-shot is \
         still waiting for a battle-area digivolution this turn"
    );
}

/// The CONDITIONAL one-shot (G, BT1-109 Smashed Potatoes / EX1-033 Tentomon) — "the next
/// time you digivolve a [matching] Digimon this turn, reduce the cost by N". Same rule and same
/// two halves as the flat one-shot above, but a separate piece of state with its own consumption
/// branch, so it needs its own pair: Q979 answers this shape of card by name.
fn g5_cond() -> DigivolveDiscountCond {
    DigivolveDiscountCond {
        color: None,
        from_level: None,
        to_level: None,
        to_traits: Vec::new(),
        delta: 1,
        return_at_eot: false,
    }
}

#[test]
fn g5_conditional_one_shot_applies_to_a_battle_area_source() {
    let reg = Registry::new(vec![&G5_SOURCE, &G5_TARGET]);
    let costs = costs_with_source_in(
        &reg,
        FieldZone::Battle,
        &["S361-G5SRC"],
        &["S361-G5TGT"],
        |g| g.next_digivolve_discount_cond = Some(g5_cond()),
    );
    assert_eq!(
        costs,
        vec![3],
        "printed 4 minus the pending conditional one-shot"
    );
}

#[test]
fn g5_conditional_one_shot_does_not_apply_to_a_breeding_area_source() {
    let reg = Registry::new(vec![&G5_SOURCE, &G5_TARGET]);
    let costs = costs_with_source_in(
        &reg,
        FieldZone::Breeding,
        &["S361-G5SRC"],
        &["S361-G5TGT"],
        |g| g.next_digivolve_discount_cond = Some(g5_cond()),
    );
    assert_eq!(
        costs,
        vec![4],
        "Q979: it does not price a breeding digivolution"
    );
}

#[test]
fn g5_conditional_one_shot_is_consumed_by_a_battle_area_digivolve() {
    let reg = Registry::new(vec![&G5_SOURCE, &G5_TARGET]);
    let g = digivolve_with_source_in(
        &reg,
        FieldZone::Battle,
        &["S361-G5SRC"],
        &["S361-G5TGT"],
        |g| g.next_digivolve_discount_cond = Some(g5_cond()),
    );
    assert_eq!(crate::memory_from(&g, 0), 7, "10 − (4 − 1)");
    assert!(
        g.next_digivolve_discount_cond.is_none(),
        "matched, so spent"
    );
}

#[test]
fn g5_conditional_one_shot_survives_a_breeding_area_digivolve() {
    let reg = Registry::new(vec![&G5_SOURCE, &G5_TARGET]);
    let g = digivolve_with_source_in(
        &reg,
        FieldZone::Breeding,
        &["S361-G5SRC"],
        &["S361-G5TGT"],
        |g| g.next_digivolve_discount_cond = Some(g5_cond()),
    );
    assert_eq!(crate::memory_from(&g, 0), 6, "full 4 paid");
    assert!(
        g.next_digivolve_discount_cond.is_some(),
        "§3-4-7-4: the breeding digivolve never met the condition, so the one-shot still stands"
    );
}

// ════════════════════════════════════ G6 ════════════════════════════════════
// `conditional_digivolve_from` carries BOTH rules statuses, so this is the one gate that reads a
// per-line discriminator. The `EffectBox` line must vanish in breeding (Q1042/Q1291) and the
// `Condition` line must not — the second half is the guard against a gate that is too wide.

static G6_SOURCE: CardDef = dgm("S361-G6SRC", 3);

/// The BT2-111 idiom: an effect-box line on the IN-HAND card, naming the source.
static G6_EFFECT_BOX_TARGET: CardDef = CardDef {
    conditional_digivolve_from: &[ConditionalDigivolveFrom {
        kind: DigivolveLineKind::EffectBox,
        from_name: Some("S361-G6SRC"),
        from_name_contains: None,
        from_pred: None,
        cost: 2,
        condition: |_| true,
    }],
    ..dgm("S361-G6EFF", 6)
};

/// The EX5-043 idiom: the text half of a `[Special Digivolution Condition]`, same engine field.
static G6_CONDITION_TARGET: CardDef = CardDef {
    conditional_digivolve_from: &[ConditionalDigivolveFrom {
        kind: DigivolveLineKind::Condition,
        from_name: Some("S361-G6SRC"),
        from_name_contains: None,
        from_pred: None,
        cost: 2,
        condition: |_| true,
    }],
    ..dgm("S361-G6CND", 6)
};

#[test]
fn g6_effect_box_line_is_offered_to_a_battle_area_source() {
    let reg = Registry::new(vec![&G6_SOURCE, &G6_EFFECT_BOX_TARGET]);
    let costs = costs_with_source_in(
        &reg,
        FieldZone::Battle,
        &["S361-G6SRC"],
        &["S361-G6EFF"],
        |_| {},
    );
    assert_eq!(costs, vec![2]);
}

#[test]
fn g6_effect_box_line_is_not_offered_to_a_breeding_area_source() {
    let reg = Registry::new(vec![&G6_SOURCE, &G6_EFFECT_BOX_TARGET]);
    let costs = costs_with_source_in(
        &reg,
        FieldZone::Breeding,
        &["S361-G6SRC"],
        &["S361-G6EFF"],
        |_| {},
    );
    assert!(
        costs.is_empty(),
        "Q1042/Q1291: the in-hand card's effect can't reach a breeding-area source"
    );
}

#[test]
fn g6_condition_line_is_offered_to_a_breeding_area_source() {
    // The guard against a gate that is too wide: 41 of the 50 lines carrying this field are the
    // text half of a `[Special Digivolution Condition]`, and the breeding area honours those.
    let reg = Registry::new(vec![&G6_SOURCE, &G6_CONDITION_TARGET]);
    let battle = costs_with_source_in(
        &reg,
        FieldZone::Battle,
        &["S361-G6SRC"],
        &["S361-G6CND"],
        |_| {},
    );
    let breeding = costs_with_source_in(
        &reg,
        FieldZone::Breeding,
        &["S361-G6SRC"],
        &["S361-G6CND"],
        |_| {},
    );
    assert_eq!(battle, vec![2]);
    assert_eq!(
        breeding, battle,
        "a digivolution CONDITION is not an effect — §3-4-7-3 does not reach it"
    );
}

#[test]
fn g6_one_card_can_print_both_kinds_and_only_the_effect_box_half_is_gated() {
    // BT14-101 / BT15-101 print an SDC *and* a separate effect-box line. The gate has to be
    // per-LINE (`continue`), not per-card (`break`) — a `break` here would silently drop the
    // condition line that follows the effect-box one.
    static BOTH: CardDef = CardDef {
        conditional_digivolve_from: &[
            ConditionalDigivolveFrom {
                kind: DigivolveLineKind::EffectBox,
                from_name: Some("S361-G6SRC"),
                from_name_contains: None,
                from_pred: None,
                cost: 2,
                condition: |_| true,
            },
            ConditionalDigivolveFrom {
                kind: DigivolveLineKind::Condition,
                from_name: Some("S361-G6SRC"),
                from_name_contains: None,
                from_pred: None,
                cost: 5,
                condition: |_| true,
            },
        ],
        ..dgm("S361-G6BOTH", 6)
    };
    let reg = Registry::new(vec![&G6_SOURCE, &BOTH]);
    let battle = costs_with_source_in(
        &reg,
        FieldZone::Battle,
        &["S361-G6SRC"],
        &["S361-G6BOTH"],
        |_| {},
    );
    let breeding = costs_with_source_in(
        &reg,
        FieldZone::Breeding,
        &["S361-G6SRC"],
        &["S361-G6BOTH"],
        |_| {},
    );
    assert_eq!(battle, vec![2, 5], "both lines in the battle area");
    assert_eq!(
        breeding,
        vec![5],
        "only the condition line survives in the breeding area"
    );
}

// ═══════════════════════════════ guards: not too wide ═══════════════════════════════

static GUARD_PRINTED_SOURCE: CardDef = dgm("S361-PSRC", 3);

#[test]
fn guard_printed_line_cost_is_unchanged_in_breeding() {
    // `DigivolveReq.cost` is a digivolution CONDITION, not an effect — §3-4-7-3 does not reach it.
    let reg = Registry::new(vec![&GUARD_PRINTED_SOURCE, &G1_TARGET]);
    let battle = costs_with_source_in(
        &reg,
        FieldZone::Battle,
        &["S361-PSRC"],
        &["S361-G1TGT"],
        |_| {},
    );
    let breeding = costs_with_source_in(
        &reg,
        FieldZone::Breeding,
        &["S361-PSRC"],
        &["S361-G1TGT"],
        |_| {},
    );
    assert_eq!(battle, vec![4]);
    assert_eq!(
        breeding, battle,
        "the printed line prices the same in both zones"
    );
}

#[test]
fn guard_the_digivolution_bonus_draw_still_happens_in_breeding() {
    // §8-1-3 is a RULE, not an effect — the gate must not reach it.
    let reg = Registry::new(vec![&GUARD_PRINTED_SOURCE, &G1_TARGET]);
    let g = digivolve_with_source_in(
        &reg,
        FieldZone::Breeding,
        &["S361-PSRC"],
        &["S361-G1TGT"],
        |_| {},
    );
    assert_eq!(g.players[0].hand.len(), 1, "the §8-1-3 bonus draw happened");
    assert_eq!(g.players[0].deck.len(), 4, "…from the deck");
}

/// BT18-100's shape: an effect that NAMES the breeding area ("your breeding Digimon may digivolve
/// into a card in the trash without paying the cost"). §3-4-7-3's own exception clause — the gate
/// must leave it alone.
static GUARD_BREEDING_ACTOR: CardDef = CardDef {
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::EffectDigivolveFromTrash {
                        target: ctx.game.test_reference(1),
                        trash_index: 0,
                        payment: Payment::Specified(0),
                        controller: 0,
                        requirements: RequirementMode::IGNORE_ALL,
                        lines: LineScope::PrintedRequirements,
                        line_cost_cap: None,
                    },
                ]))
            },
        },
    )],
    ..CardDef {
        card_type: CardType::Tamer,
        ..dgm("S361-BRACT", 3)
    }
};

#[test]
fn guard_an_effect_that_names_the_breeding_area_still_digivolves_there() {
    let reg = Registry::new(vec![
        &GUARD_BREEDING_ACTOR,
        &GUARD_PRINTED_SOURCE,
        &G1_TARGET,
    ]);
    let mut g = main_game();
    g.players[0].breeding.push(inst(1, &["S361-PSRC"]));
    g.players[0].battle.push(inst(2, &["S361-BRACT"]));
    g.players[0].trash = vec![("S361-G1TGT".to_string()).into()];
    g.players[0].deck = vec![("S361-PSRC".to_string()).into(); 5];
    let mut e = Engine::new(g, &reg);
    let mut r = e.act(Action::ActivateMain { iid: 2 });
    while r == StepResult::AwaitDecision {
        r = e.answer_choice(Answer::Number(0));
    }
    assert_eq!(r, StepResult::Idle);
    let c = e.committed();
    let host = c.players[0].breeding.iter().find(|i| i.iid == 1).unwrap();
    assert_eq!(
        host.stack(),
        vec!["S361-PSRC".to_string(), "S361-G1TGT".to_string()],
        "the breeding-area digivolution the effect explicitly authorised still happened — \
         §3-4-7-3 excepts effects that name the breeding area, and this gate prices effects, \
         it does not forbid breeding digivolutions"
    );
    assert_eq!(crate::memory_from(c, 0), 10, "cost waived, nothing paid");
}
