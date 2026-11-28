//! Payment bypass, specified payments and missing play costs remain distinct.
//!
//! The three things the old `free: bool` + `discount: i32` pair could not keep apart, now
//! [`Payment`]:
//!
//! * [`Payment::WithoutPaying`] — §16-26 / "without paying the cost". **Q779** (ST13-08) and
//!   **Q1755** (BT8-071) say outright that this SKIPS the payment step rather than setting the cost
//!   to 0, which is why a "players can't reduce play costs" lock does not stop it. Here that shows
//!   up as no payment amount. The play still opens `WouldBePlayed` (§7-1-2-2);
//!   processing-condition costs remain independent of whether a reduction can apply (§15-7-5).
//! * [`Payment::Specified`] — BT17-074 / **Q2840**: "play … for a play cost of 2" charges 2 even
//!   for a Tamer whose own play cost is 4. It used to be a synthesized discount off the printed
//!   cost, whose `printed.unwrap_or(2)` defaulted a MISSING printed cost to the very number it
//!   wanted to charge — right only because 2 == 2.
//! * [`Payment::PrintedCost`] — §7-1-3. Ruling 57 invariant A: a card with NO play cost has no
//!   amount to reduce or hand over, so nothing is paid; invariant B (§1-4-4-5) keeps the play
//!   itself legal — a Token has no play cost in its card information and is still played.

use crate::sim::Sim;
use crate::*;

/// A Digimon card with a real printed play cost.
static COST4: CardDef = CardDef {
    number: "T-57-C4",
    name: "Fourmon",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    ..CardDef::EMPTY
};

/// A TOKEN: a Digimon card with NO play cost in its card information (§1-4-4-5).
static TOKEN: CardDef = CardDef {
    number: "T-57-TOK",
    name: "Costless Token",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    dp: CardNumber::new(3000),
    token: true,
    ..CardDef::EMPTY
};

/// A WHITE Tamer with play cost 4 — BT17-074's "for a play cost of 2" charges 2 for it (Q2840).
static TAMER4: CardDef = CardDef {
    number: "T-57-TM4",
    name: "Tamer Four",
    card_type: CardType::Tamer,
    colors: &[Color::White],
    play_cost: CardNumber::new(4),
    ..CardDef::EMPTY
};

/// A Tamer with NO printed play cost at all — the shape BT17-074's old
/// `play_cost.unwrap_or(2)` would have silently played for 0.
static TAMER_NOCOST: CardDef = CardDef {
    number: "T-57-TMN",
    name: "Tamer Costless",
    card_type: CardType::Tamer,
    colors: &[Color::White],
    ..CardDef::EMPTY
};

/// A board Tamer whose §15-8-5 `WouldBePlayed` reducer pays a cost (suspending itself) to take 1
/// off the play — the ST20-12 shape. Whether it SUSPENDS is the observable that says whether the
/// window opened at all.
static REDUCER: CardDef = CardDef {
    number: "T-57-RED",
    name: "Reducer",
    card_type: CardType::Tamer,
    colors: &[Color::White],
    play_cost: CardNumber::new(3),
    effects: &[Effect::new(
        When::WouldBePlayed,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                let Some(me) = ctx.self_iid.clone() else {
                    return Ok(crate::OutcomeData::Nothing);
                };
                Ok(crate::OutcomeData::Prevent(crate::PendingReplacementData {
                    cost_sequence: vec![crate::OpData::Suspend { iid: me }],
                    replace: crate::ReplaceData::ReducePlayCost(1),
                }))
            },
        },
    )],
    ..CardDef::EMPTY
};

fn registry() -> Registry {
    Registry::new(vec![&COST4, &TOKEN, &TAMER4, &TAMER_NOCOST, &REDUCER])
}

/// A board with `hand` in p0's hand and, optionally, the `WouldBePlayed` reducer Tamer in play.
fn game(hand: &[&str], with_reducer: bool) -> Game {
    let mut g = Game::new();
    g.turn = 0;
    g.phase = Phase::Main;
    g.turn_count = 3;
    g.memory = 0;
    g.next_iid = 100;
    g.players[0].hand = hand
        .iter()
        .map(|c| (*c).to_string())
        .map(Into::into)
        .collect();
    if with_reducer {
        g.players[0]
            .battle
            .push(crate::sim::under_cards::bare_inst(1, &["T-57-RED"]));
    }
    g
}

/// Apply one op and hand back the committed game.
fn apply(g: &mut Game, reg: &Registry, op: Op) {
    let mut sim = Sim::new(g, reg, &[]);
    sim.apply_sequence(vec![op], None, 0, 0).expect("no pause");
}

fn play_from_hand(payment: Payment) -> Op {
    crate::OpData::PlayCardFromZone {
        player: 0,
        zone: Zone::Hand,
        index: 0,
        payment,
        trigger_on_play: true,
        then_grant: None,
        enters_suspended: false,
    }
}

// ─────────────────────────── `Payment::Specified` (Q2840) ───────────────────────────

/// "for a play cost of 2" charges 2 for a Tamer whose OWN play cost is 4 (Q2840).
#[test]
fn a_specified_amount_ignores_the_printed_cost() {
    let reg = registry();
    let mut g = game(&["T-57-TM4"], false);
    apply(&mut g, &reg, play_from_hand(Payment::Specified(2)));
    assert_eq!(g.memory, -2, "paid the SPECIFIED 2, not the printed 4");
    assert_eq!(g.players[0].battle.len(), 1, "the Tamer entered");
}

/// The bug the variant exists for: with NO printed play cost, "pay 2" must still pay 2. The old
/// spelling read the printed cost as `unwrap_or(2)` and subtracted `printed - 2`, so a cost-less
/// card was played for 0.
///
/// REVERT-PROOF: put BT17-074's synthesized discount back
/// (`let printed = …play_cost.unwrap_or(2); let discount = (printed - 2).max(0);` +
/// `Payment::PrintedCost { discount }`) and this reads 0 instead of −2.
#[test]
fn a_specified_amount_is_paid_even_when_the_card_prints_no_cost() {
    let reg = registry();
    let mut g = game(&["T-57-TMN"], false);
    apply(&mut g, &reg, play_from_hand(Payment::Specified(2)));
    assert_eq!(
        g.memory, -2,
        "the effect NAMES the amount — a missing printed cost cannot reduce it to 0"
    );
    assert_eq!(g.players[0].battle.len(), 1, "and it is still played");
}

// ─────────────────── `Payment::WithoutPaying` skips, it does not pay 0 ───────────────────

/// A paying play opens Would: the reducer suspends and reduces the printed amount by 1.
#[test]
fn a_paying_play_opens_the_would_be_played_window() {
    let reg = registry();
    let mut g = game(&["T-57-C4"], true);
    apply(&mut g, &reg, play_from_hand(Payment::FULL));
    assert!(
        g.players[0].battle[0].suspended,
        "the reducer paid its `by suspending this Tamer` cost"
    );
    assert_eq!(g.memory, -3, "printed 4 − the window's 1 = 3 paid");
}

/// Waiving payment preserves Would and its processing-condition cost (§7-1-2-2 / §15-7-5).
/// Q779 / Q1755 distinguish payment from reduction; the window follows the general rules.
/// REVERT-PROOF: gating preparation on `payment.pays()` leaves the reducer active.
#[test]
fn without_paying_keeps_would_but_skips_payment() {
    let reg = registry();
    let mut g = game(&["T-57-C4"], true);
    assert_eq!(Payment::WithoutPaying.amount(Some(4), 1), None);
    apply(&mut g, &reg, play_from_hand(Payment::WithoutPaying));
    assert!(
        g.players[0].battle[0].suspended,
        "Would still pays the reducer cost even though no play payment follows"
    );
    assert_eq!(g.memory, 0, "nothing was paid at all");
    assert_eq!(g.players[0].battle.len(), 2, "the card still entered play");
}

// ─────────────── `Payment::PrintedCost` over a card that HAS no play cost ───────────────

/// §1-4-4-5: a Token has no play cost in its card information and is STILL played (invariant B).
/// Nothing is paid — and that is "no amount", not "an amount of 0": the difference is visible one
/// layer up, where `Payment::amount` returns `None` and the pay step is skipped.
///
/// REVERT-PROOF: treating the missing printed amount as zero fails the explicit None control.
#[test]
fn a_token_with_no_play_cost_is_still_played_and_pays_nothing() {
    let reg = registry();
    let mut g = game(&["T-57-TOK"], false);
    assert_eq!(Payment::FULL.amount(TOKEN.play_cost.raw(), 0), None);
    apply(&mut g, &reg, play_from_hand(Payment::FULL));
    assert_eq!(g.players[0].battle.len(), 1, "§1-4-4-5: it is played");
    assert_eq!(g.memory, 0, "there was no cost to pay");
}

/// A missing printed amount stays None, but does not suppress the play's Would effects.
/// REVERT-PROOF: gating preparation on `payment.amount(..).is_some()` leaves the reducer active;
/// substituting zero for the absent amount fails the explicit None control.
#[test]
fn a_cost_less_card_keeps_would_without_inventing_a_payment() {
    let reg = registry();
    let mut g = game(&["T-57-TOK"], true);
    assert_eq!(Payment::FULL.amount(TOKEN.play_cost.raw(), 1), None);
    apply(&mut g, &reg, play_from_hand(Payment::FULL));
    assert_eq!(g.memory, 0, "nothing paid");
    assert!(
        g.players[0].battle[0].suspended,
        "no printed amount does not suppress the reducer processing-condition cost"
    );
    assert_eq!(g.players[0].battle.len(), 2, "the token still entered");
}
