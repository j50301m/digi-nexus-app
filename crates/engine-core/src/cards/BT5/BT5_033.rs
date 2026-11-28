//! BT5-033 Cutemon（キュートモン） — Yellow Digimon, Lv.3, DP 3000, play cost 3, Rookie, [Fairy], Vaccine.
//! Digivolve: Yellow Lv.2: Cost 0.
//! Effect: [Opponent's Turn] Your opponent can't reduce digivolution costs.
//! Inherited: (none)
//! Security: (none)
//!
//! M5 (ST20-07 Tentomon mirror): the declarative `RuleLock::OpponentDigivolveCostReduction` (`rules`
//! family). While Cutemon is an active battle-area top card and its controller's `[Opponent's Turn]`
//! window is live (exactly when the opponent is the turn player — i.e. when THEY digivolve), the
//! OPPONENT's digivolve-cost REDUCTIONS are suppressed (the `DigivolveCostMod` Σ + the ＜Digisorption＞
//! / ＜Delay＞ one-shot — Q1314: a ＜Digisorption＞ in your hand won't reduce cost while opponent has
//! Cutemon). Cost waivers and cheaper alternative requirement LINES are NOT reductions (§1-3-9
//! boundary, Q1315) and survive. Fully declarative — no `effects` entry, no decisions.

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT5-033",
    name: "キュートモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    attribute: Attribute::Vaccine,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(3000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Yellow],
        level: Some(2),
        cost: 0,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[crate::TypeTrait::FAIRY],
    rules: &[RuleEffect {
        active_at: ActiveAt::Top,
        turn: TurnScope::OpponentTurn,
        lock: RuleLock::OpponentDigivolveCostReduction,
        condition: RuleEffect::UNCONDITIONAL,
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A Lv.4 with a flat ＜Digisorption -2＞ window (reduces a digivolve INTO it by 2, no cost). The
    // §16-10 reducer is a `When::WouldDigivolve` immediate returning `Replace::ReduceDigivolveCost`;
    // under Cutemon `poll_would_digivolve` must suppress it for the opponent.
    static DIGISORP_L4: CardDef = CardDef {
        number: "T-DS",
        name: "Digisorpmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        properties: &[Property::Digisorption(-2)],
        digivolve: &[DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(3),
            cost: 3,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        }],
        effects: &[Effect::hand_digivolution(IncomingDigivolutionBox {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |_| {
                Ok(crate::OutcomeData::Prevent(crate::PendingReplacementData {
                    cost_sequence: vec![],
                    replace: crate::ReplaceData::ReduceDigivolveCost(2),
                }))
            },
        })],
        ..CardDef::EMPTY
    };
    static L3_BASE: CardDef = CardDef {
        number: "T-L3",
        name: "Lv3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    // Player 1 (opponent of Cutemon's controller p0) digivolves on THEIR turn with a ＜Digisorption -2＞
    // card. Cutemon suppresses the reduction → the opponent pays the FULL cost 3 (no -2 window).
    #[test]
    fn opponent_digisorption_suppressed_under_cutemon() {
        let reg = Registry::new(vec![&CARD, &DIGISORP_L4, &L3_BASE]);
        let mut g = Game::new();
        g.turn = 1; // opponent (p1)'s turn — Cutemon (p0)'s [Opponent's Turn] window is live
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 0; // p1 has 0 memory; full cost 3 → memory −3
        g.players[0].battle.push(inst(1, "BT5-033")); // p0's Cutemon
        g.players[1].battle.push(inst(2, "T-L3")); // p1's Lv.3 base
        g.players[1].hand = vec!["T-DS".into()];
        g.players[1].deck = vec!["T-L3".into()]; // §8-1-3 draw-1
        let mut e = Engine::new(g, &reg);
        // Suppressed → no reduction window pauses; the digivolve resolves at full cost.
        assert_eq!(
            e.act(Action::Digivolve {
                player: 1,
                hand_idx: 0,
                target: 2,
            }),
            StepResult::Idle
        );
        // p1's memory view: full cost 3 paid → −3 on p1's side. (Suppressed: no −2.)
        assert_eq!(
            crate::memory_from(e.committed(), 1),
            -3,
            "the opponent's ＜Digisorption＞ reduction was suppressed (full cost 3 paid)"
        );
    }

    // Without Cutemon, the SAME digivolve gets the −2 reduction → pays only 1.
    #[test]
    fn digisorption_works_without_cutemon() {
        let reg = Registry::new(vec![&DIGISORP_L4, &L3_BASE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 0;
        g.players[0].battle.push(inst(2, "T-L3"));
        g.players[0].hand = vec!["T-DS".into()];
        g.players[0].deck = vec!["T-L3".into()];
        let mut e = Engine::new(g, &reg);
        // No suppression → the flat −2 reduction applies (no cost, so no pause).
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 2,
            }),
            StepResult::Idle
        );
        assert_eq!(
            crate::memory_from(e.committed(), 0),
            -1,
            "−2 reduction applied (cost 3 → 1 paid)"
        );
    }
}
